# Agent Note: 被否路线：以“同步随机种子 + 各端重跑模拟”实现确定性锁步

Status: rejected — 源码注释已自认随机种子同步无法保证端间一致，项目实际依赖服务端权威快照，不以此作同步基础

## Problem

多人即时要节省带宽并支持回放，一种常见愿望是：客户端与服务端跑完全相同的模拟，只同步玩家输入（锁步），最多在状态快照里同步全局随机数种子来把随机事件“对齐”。Mindustry 的代码里确实保留了这样的痕迹：`stateSnapshot` 每次广播 `GlobalVars.rand.seed0/seed1`，客户端收到后直接覆盖本地种子（`core/src/mindustry/core/NetServer.java:1148-1149`，`core/src/mindustry/core/NetClient.java:630-633`）。问题在于：这种“种子对齐”到底能不能支撑确定性同步？如果采用，模拟必须满足哪些前提？

## Proposal

（曾拟议/残留的路线，冻结保留）让两端运行同一份 `Logic` 模拟，客户端通过 `stateSnapshot` 覆盖 `GlobalVars.rand.seed0/seed1` 来对齐随机状态，并以 `EntityGroup.fixedUpdate(targetUps, maxUpdatesPerFrame)`（`core/src/mindustry/entities/EntityGroup.java:101-145`）按固定步长驱动实体组，从而让客户端与服务端在相同输入下产生相同的单位/建筑/波次状态，只把快照当纠偏手段而非主数据源。

## Alternatives considered

- **服务端权威快照 + 客户端插值（最终采用）**：最强理由是它彻底绕开确定性前提——世界状态由服务端决定，客户端只读快照并做 `_LAST_→_TARGET_` 插值（`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:207-231`、`core/src/mindustry/entities/comp/SyncComp.java:34-41`）；代价是带宽随实体数增长、需要为每个 `Syncc` 实体写同步字段。项目选择了它，并把高频同步拆成 800 字节切包/6 秒方块对齐/0.5 秒血量批量。
- **固定步长锁步 + 每系统独立确定性 RNG（提议的补救）**：最强理由是只要每个系统用 `hash(seed, entityId, tick, system)` 之类独立随机流，就不依赖全局调用顺序，理论上可行。当时未落地（`fixedUpdate` 全仓无调用者），因为 `Logic.update` 全部以变步长 `Time.delta` 驱动（`core/src/mindustry/ClientLauncher.java:84-87`），且浮点运算、集合遍历顺序（`Seq` 交换删除导致的顺序差异）、AI 定时器随机重置（`AIController` 构造时 `timer.reset(timerTarget, Mathf.random(40f))`）等大量隐性依赖无法短期厘清。
- **记录输入流 + 服务端录快照供回放**：最强理由是不需要客户端一致，只要服务端自己可重放。项目没有提供完整回放系统，说明该需求优先级低于联机稳定性。

## Risks

- 其核心假设“随机调用位置与次数在两端完全一致”不成立：`NetClient.java:630-633` 注释明确写道“note that this is far from a guarantee that random state is synced - tiny changes in delta and ping can throw everything off again … syncing will only make much of a difference when rand() is called infrequently”。
- 全局随机数的调用次数本身已成脆弱的隐式契约：`Team` 静态块为抵消新增队伍 `neoplastic` 造成的随机序列偏移，专门 `Mathf.rand.setSeed(8)` 后手动调用 3 次 `Mathf.random()` 再恢复种子（`core/src/mindustry/game/Team.java:49-59`），任何新增 `Mathf.rand` 调用都会改变后续所有世界生成结果。
- 变步长模拟下同一秒内不同帧率/卡顿会产生不同 `delta`，直接导致 `moveAt`、传送带槽位、进度累积（`edelta()`，`core/src/mindustry/entities/comp/BuildingComp.java:1933-1935`）等结果分叉。
- 若后人要重提该路线，至少需满足：主循环固定步长并显式调用 `fixedUpdate` 类机制；所有模拟随机改用按（世界种子、实体 ID、tick、系统 ID）派生的命名随机流；禁止 `Mathf.rand/Time.delta` 在模拟热路径中隐式参与；建立“同输入双端哈希比对”的回归测试。
