# Agent Note: 三层事件差分同步与快照切换重放

Status: implemented

## Problem

在“King 权威、Follower 镜像”的模型下，世界同步要同时满足三个互相拉扯的目标：离散变化（出生、死亡、地形、建筑、城市易主）要低延迟；原地被游戏每帧改写的连续值（生命、营养、年龄、动画任务、城市人口）不能每帧全量广播；晚加入/重同步/换世界时又必须把整份世界交给 Follower，而快照序列化与多帧加载期间世界仍在变化。只靠事件会漏掉无钩子的原地变化；只靠定时全量快照会拖垮主机与客户端；快照与实时事件若不做切点协调，会出现丢更新或事件作用在旧世界。

## Decision

同步层采用“**离散事件 + 分档差分轮询 + 30 秒对账**”三层机制，并以“**SnapshotMark 切点 + 实时消息缓冲 + 加载完成重放 + Epoch 门控**”完成全量快照交接。

- **事件层**：`GameHooks` 在 King 侧用 Harmony Prefix/Postfix 捕获游戏变化并调用 `MirrorManager.OnKing*`（生成/生育、死亡、移动、地形、火、特质、状态、装备、结构对象创建/删除、成员关系、城市易主、王国属性、战争结束、掉落物、天气、弹道、日志、法律、时间、改名等）；Follower 侧 `OnMirror` 分派到对应 `Apply*`（`src/Client/Mirror/GameHooks.cs:24-391`；`src/Client/Mirror/MirrorManager.cs:912-1052`）。
- **差分轮询层**（`MirrorManager.Pump`，`src/Client/Mirror/MirrorManager.cs:2156-2246`）：
  - 100 ms：`SendAnimPoll` 只发 `ai.task.id` / `force_animation(_id)` / `timer_jump_animation` 变化者，跳跃只发上升沿（`2261-2308`）。
  - 500 ms：`SendLongPoll` 发 `age_overgrowth` 变化标量；每 2 s 扫城市/王国，每 5 s 扫其余结构对象，只发 JSON 哈希变化者；`SendWorldAge` 按哈希变化发时代状态（`2540-2633`）。
  - 1 s：`SendVitals` 发五项体征中变化的值；`SendActorResync` 环形轮转最多 `ResyncBatchSize=60` 个 actor，发字段级 Patch 或 Full 记录与 King 计算的 stats（`2335-2448,2359-2407`）。
- **对账层**：30 s 重置结构/体征/年龄基线并发 `ActorRoster`（存活 id 名单）；Follower 删除名单外 actor 并用 `ActorRequest` 请求缺失 actor，King 以 ` BroadcastSpawn` 应答（`2453-2528`）。
- **快照交接**：King 序列化游戏存档后，先在可靠镜像流发 `SnapshotMark{TransferId,TargetId4}`，再发运行中的状态（`SendLiveStatuses`），快照分块走独立 channel 1；Follower 收到 Mark 起把后续实时 `MirrorMessage` 拷贝入缓冲（上限 50,000），快照加载完成后 `ReplayPostSnapshot` 重放，期间 `_replaying=true`（`878-910,2668-2693,2762-2801`）。
- **代际门控**：所有镜像携带 `Epoch`；Follower 只接受 `msg.Epoch == CurrentEpoch` 的消息，首个快照加载完成前 `_appliedEpoch=0` 丢弃所有镜像（`src/Shared/Protocol/Packets.cs:267-279`；`MirrorManager.cs:163-174,930-937`）。
- **快照不周期性执行**：`PeriodicSnapshotSeconds = 0f`，因为整世界重载破坏性太大；只在入房、手动 Resync、King 换世界时发送（`MirrorManager.cs:155-159`；`src/Client/UI/MultiplayerWindow.cs:466-480`）。

## 边界与失败处理

- **Spawn 晚一帧**：创建钩子触发时游戏尚未写完 subspecies/city/traits，延迟到下一帧并先 `prepareForSave()` 再广播（`MirrorManager.cs:367-431`）。
- **状态/成员早到**：目标尚未存在的 status 最多缓存 5 秒、member 最多 30 秒，并在新对象落地时立即重试；Follower 每秒 `RelinkActorsFromData` 按 ActorData 重链 8 类引用并清悬空链接（`1223-1239,1333-1505,1559-1588`）。
- **Actor 记录合并**：Patch 合并必须使用 `ObjectCreationHandling.Replace + DefaultValueHandling.Include`，不能直接复用游戏的 `IgnoreAndPopulate` 设置（`1871-1893`）。
- **玩家意图**：Follower 的 GodPower 等先发往 King 执行并广播，再回显给包括发起者在内的所有 Follower，没有客户端本地预测（`MirrorManager.cs:313-353,951-954`）。

## Alternatives considered

- **周期性全量快照（每 N 秒对所有 Follower 重置世界）** — 最强论据是：能彻底消除所有漂移，实现最简单，不用维护大量事件/差分逻辑。未采用：每次快照是一次整世界重载（`SaveManager.loadMapFromBytes` 经 SmoothLoader 多帧完成），对局中周期性重载会打断操作并使 Follower 卡顿，且大世界序列化/传输昂贵；作者直接把 `PeriodicSnapshotSeconds` 置 0 并写进注释（`MirrorManager.cs:155-159`）。
- **每秒全量 Actor JSON（不轮转、不打补丁）** — 最强论据是：实现简单、每条记录自包含，不依赖基线，丢包/乱序后也能自我恢复。未采用：注释记录几百单位世界每秒数 MB、Follower 落后数分钟，表现为永久掉队；改为 60 个/秒轮转 + 字段 Patch + 30 秒滚动全量（`MirrorManager.cs:2310-2320,2359-2447`）。
- **每 tick 位置轮询（`EntityState` 批量位置）** — 最强论据是：客户端可纯按位置插值，不依赖游戏移动 API，且服务端对 `EntityState` 用 `Sequenced` 容忍丢包。未采用/已弃用：注释说 `Move` 取代旧 `EntityState`；`moveTo` 事件批让 Follower 可喂游戏 `current_path` 做连续行走，带宽更低且动画自然（`src/Shared/Protocol/Enums.cs:42-43,57-62`；`MirrorManager.cs:1131-1165`）。
- **按需只发事件、不做周期对账** — 最强论据是：带宽最省，无固定轮询开销。未采用：事件可能因时序依赖/失败/游戏更新漏发而永久漂移，因此保留了 30 秒基线重置 + Roster 对账 + 滚动全量作为收敛兜底（`MirrorManager.cs:2453-2528`）。

## Consequences

- **收益**：稳态带宽主要随“变化量”而非实体总数增长；峰值受每帧批与每秒 60 actor 轮转约束；入房/重同步/换世界都有可证明的切点协议；对应缺失/漏发的实体最终可由 30 秒对账修复。
- **代价与已知上限**：
  - 大量同步语义散落在 `GameHooks`（978 行）与 `MirrorManager`（2,847 行）中，理解与维护成本高；新增一种变化必须同时改钩子、发送、应用、回环标志。
  - 差分补丁依赖可靠有序通道；单条 Patch 丢失不会立即被检测，最坏要等该 actor 的滚动 Full（≥30 秒）才修复。
  - `SendLongPoll` 的结构 sweep 仍需先 `save()+JSON` 再比哈希；快照 `WorldSync.Save()` 在 King 主线程同步 zip；两者是大世界 CPU/卡顿热点（`MirrorManager.cs:710-718,2668-2673`）。
  - 快照缓冲上限 50,000，超过或加载超时 120 秒就丢弃缓冲并请求新快照（`MirrorManager.cs:818-830,919-927,849-856`）。
  - 权威房间主切换时 `_epoch` 未继承 `_appliedEpoch` 的风险见 rejected 笔记与报告 §12.2；若保留该架构应补主机迁移协议。
  - **重访信号**：当实体规模或带宽测试显示 30 秒窗口内的漂移可被玩家感知，或每 500ms 序列化 sweep 成为 CPU 主耗时，就应改用字段版本号/脏标记与二进制 delta 编码。

## Verification

- 三层频率与顺序：`MirrorManager.cs:2240-2245`。
- 快照切换与重放：`MirrorManager.cs:878-910,2668-2693,2762-2801`。
- 30 秒对账：`MirrorManager.cs:2453-2528`。
- 轮转与 Patch：`MirrorManager.cs:2359-2448`；合并设置陷阱：`1871-1893`。
- 文档级一致性：`docs/wiki/Extending-the-Mod.md:34-60`（其中的抽象与当前代码一致，但 `EVENTS.md` 的 `[planned]` 状态已过时）。
