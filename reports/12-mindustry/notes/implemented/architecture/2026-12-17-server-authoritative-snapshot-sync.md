# Agent Note: 服务端权威快照 + 输入合并上报 + 字段级插值（非锁步同步）

Status: implemented

## Problem

多人联机下，客户端必须看到平滑的单位/建筑/子弹状态，同时不能让客户端直接决定位置与建造结果（防作弊、防不同步崩溃）。Mindustry 的模拟包含大量浮点物理、AI 寻路、随机波次与全局 `Mathf.rand`，如果采用“所有客户端跑同一确定性模拟、只同步命令”的锁步方案，需要保证浮点运算、系统迭代顺序、随机数消费次数在所有机器上完全一致——源码本身已经证明这一点做不到（`core/src/mindustry/core/NetClient.java:630-633` 注释：种子同步“far from a guarantee … tiny changes in delta and ping can throw everything off again”）。

## Decision

项目采用**服务端权威模拟 + 高频不可靠 UDP 快照 + 客户端字段级插值 + 输入合并在客户端快照里上报**：

- **客户端上报**：`NetClient.sync()` 每 66ms 调一次 `Call.clientSnapshot(lastSent++, unitId, dead, x, y, aimX, aimY, rotation, baseRotation, velX, velY, mineTile, boosting, shooting, chatting, building, selectedBlock, selectedRotation, plans, camera.x, y, w, h)`（`core/src/mindustry/core/NetClient.java:42, 760-790`）。
- **服务端校验**：`NetServer.clientSnapshot` 是 `@Remote(targets = Loc.client, unreliable = true, priority = PacketPriority.high)`（`core/src/mindustry/core/NetServer.java:754-768`）。它丢弃 `snapshotID < con.lastReceivedClientSnapshot` 的乱序包（`770`），把 NaN/Inf 归零（`773-780`），逐条 `admins.allowAction` 校验 `BuildPlan`（通过入 `player.unit().plans()`，失败 `Call.removeQueueBlock` 并记 `rejectedRequests`，`810-841`），按 `maxMove = min(elapsed,1500ms)/1000*60*maxSpeed*1.1` 限制位移并在 `admins.isStrict() && headless` 时对偏离超过 `correctDist = tilesize * 14f` 的玩家发 `Call.setPosition` 纠偏（`848-880`），最后把 `rotation(+baseRotation)/newx/newy` 写入复用 `FloatBuffer fbuffer(20)` 并 `unit.readSyncManual(fbuffer)`（`882-895`）。
- **服务端广播**：`NetServer.sync()`（`NetServer.java:1310-1423`）按 `snapshotInterval` 发：
  - `writeStateSnapshot()`：`wavetime, wave, enemies, paused, gameOver, universe.seconds(), tps, rand.seed0, rand.seed1, 每队核心物品模块`（`1130-1150`）；
  - `writeEntitySnapshotsAll()`：遍历 `Groups.sync`，每实体写 `id(int) + classId&0xFF(byte) + beforeWrite() + writeSync(...)`，累计超过 `maxSnapshotSize = 800` 字节即切包（`40, 1153-1176, 1254-1259`）；开迷雾时改按队 `writeEntitySnapshotsTeam` 并回发 `HiddenSnapshotCallPacket`（`1179-1219`）；玩家私有实体另发（`1228-1252`）；
  - 每 6 秒 `writeBlockSnapshots()`（`BlockFlag.synced` 方块，`1103-1128`），每 0.5 秒批量血量（`1351-1377`），每 0.5 秒计划预览（`1379-1419`）。
- **客户端接收**：`NetClient.readSyncEntity` 用 `Groups.sync.getByID(id)` 找实体，没有则 `EntityMapping.map(typeID).get()` 新建、`id(id)`、`readSync`、`snapSync`、`add` 并登记 `addRemovedEntity(id)`（`NetClient.java:523-557`）；`stateSnapshot` 覆盖波次/暂停/种子并读回核心物品（`614-655`）；20 秒无 UDP 快照即断开（`40, 666-672`）。`SyncComp.update()` 仅在“客户端非本地实体 / 服务端远端玩家”调用生成的 `interpolate()`（`core/src/mindustry/entities/comp/SyncComp.java:34-41`），`EntityIO.writeInterpolate` 用 `alpha = min(timeSinceUpdate / updateSpacing, 2f)` 对 `_LAST_ → _TARGET_` 做 `lerp/slerp/clamp`（`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:207-231`）；`@SyncLocal` 字段（如 `PosComp.x/y`，`core/src/mindustry/entities/comp/PosComp.java:16`）对本地玩家不接受服务器覆盖。
- **控制器同步**：`TypeIO.writeController/readController` 只写控制器类型与命令态（玩家 id / 逻辑块 pos / `CommandAI` 的攻击目标、命令队列、姿态），AI 内部状态不同步（`core/src/mindustry/io/TypeIO.java:776-937`）。

## Alternatives considered

- **确定性锁步（只同步命令 + 同种子，各端跑同一模拟）** — 最强理由：带宽极低（只发命令）、天然支持回放与观战、服务端无模拟成本。被否原因：项目模拟大量依赖变步长 `Time.delta`（`core/src/mindustry/ClientLauncher.java:84-87`）与全局 `Mathf.rand`，源码已承认同步种子只对低频随机调用有效（`NetClient.java:630-633`）；`EntityGroup.fixedUpdate` 固定步长能力存在却未被主循环使用（`core/src/mindustry/entities/EntityGroup.java:101-145`）。
- **严格客户端预测 + 回滚（rollback）** — 最强理由：本地操作零延迟且理论上可同时保证权威与一致性，适合格斗/快节奏对战。被否原因：本作以建造、物流与编队为主，操作响应容忍 66ms 快照周期；回滚需要为每个系统保存/恢复完整快照（工厂上万个方块与物品模块），实现成本远高于收益；现有做法是本地玩家用 `@SyncLocal` 自权威、服务端 `setPosition` 纠偏（`NetServer.java:873-879`）。
- **每帧全量可靠 TCP 同步** — 最强理由：实现最简单、不丢包。被否原因：高频状态用可靠流会造成队头阻塞，丢一个包整条状态流卡住；因此实体/状态快照走不可靠 UDP（`unreliable = true`，丢失由下一帧覆盖），只有资产/世界/确认走可靠流（`core/src/mindustry/net/NetConnection.java:108-129`）。

## Consequences

- **收益**：服务端单点权威，客户端只需少量插值与校验，玩家进服拿到的就是完整世界；带宽被 800 字节切包、15Hz 上报、6 秒方块对齐、0.5 秒血量批量与 LZ4 压缩（≥36 字节才压，`core/src/mindustry/net/ArcNetProvider.java:570`）控制在可接受范围；`ValidateException` 统一由 `Net.handleServerReceived` 忽略，校验失败不会导致连接异常（`core/src/mindustry/net/Net.java:356-367`）。
- **代价与已知上限**：不是确定性模拟，无法直接做录像回放（需记录输入流并重放或录快照）；每个 `Syncc` 实体每快照都全量写所有同步字段，实体多时带宽线性上升（作者自己标注计划预览同步是 “big bandwidth waster”，`NetServer.java:1379`）；`alpha` 上限 2 允许丢包时外推，可能出现瞬移/抖动 `[推断]`；`writeController` 用类型码 + 历史分支（4/6/7/8/9）维持兼容，源码自注“TODO I hate this”（`TypeIO.java:929-936`）。
- **重访信号**：若需要录像回放、观战录像、或同屏实体数上升一个数量级，应改为“固定步长确定性核心 + 输入/事件日志 + 快照校验”，并把同步字段改为增量/脏位编码；若仍保留快照模型，则需为高密度实体引入兴趣管理与差量同步。
