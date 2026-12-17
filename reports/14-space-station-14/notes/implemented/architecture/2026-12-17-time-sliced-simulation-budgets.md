# Agent Note: 领域级时间片预算与跨帧状态机

Status: implemented

## Problem

大气、电力、爆炸、寻路、NPC 规划等工作量随世界规模增长，且单个大网格/大爆炸/大量 NPC 可能在任何一帧爆发。若系统在 `Update` 中直接跑完整算法，主循环 30 TPS 会被单个子系统拖垮；若粗暴拆到线程池，又会产生共享状态竞态与不可重放。需要一种可暂停、可续跑、耗时有硬上限的调度外壳，同时不破坏各模拟阶段固有的先后顺序。

## Decision

对重模拟统一采用“**慢频 tick + 每帧毫秒预算 + 跨帧状态机 + 活跃集合/限额**”的模式，具体形态按领域裁剪：

- **大气**：`AtmosphereSystem` 以 `atmos.tickrate=15`、`atmos.max_process_time=3f` 运行（`Content.Shared/CCVar/CCVars.Atmos.cs:123`、`:129`）。`UpdateProcessing`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`）给每个 `GridAtmosphereComponent` 累加 `Timer`，到点后在 `ProcessAtmosphere`（`:682` 起）中只推进 `AtmosphereProcessingState` 的一步：`Revalidate → TileEqualize → ActiveTiles → ExcitedGroups → HighPressureDelta → DeltaPressure → Hotspots → Superconductivity → PipeNet → AtmosDevices → Revalidate`（`:700` 到 `:812`）。每个阶段把活跃集合拷入 `CurrentRun*` 队列，出队处理；每 30 瓦片检查一次 `Stopwatch`（`LagCheckIterations = 30`，`:24`），超时则置 `ProcessingPaused = true` 并保留队列与下标，下帧继续（如 `ProcessActiveTiles` 的返回路径，`:330` 到 `:340`）。整个系统的顺序依赖只有 `UpdatesAfter(typeof(NodeGroupSystem))`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:60`）。
- **爆炸**：`ExplosionSystem.Processing.cs` 用 `Queue<QueuedExplosion>`（`:40`）排队，在 `Update`（`:77`）中同时受 `explosion.tiles_per_tick=100` 与 `explosion.max_tick_time=7f` 限制（`Content.Shared/CCVar/CCVars.Explosion.cs:15`、`:68`）；面积超过 `explosion.single_tick_area_limit=400`（`:100`）时主动让出 tick（`ExplosionSystem.Processing.cs:117`）；处理期间可暂停节点组与寻路重建。
- **寻路**：`PathfindingSystem.Update`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100`）每 tick 最多处理 `PathTickLimit = 256`（`:78`）个请求、总耗时上限 `PathTime = 3ms`（`:71`），用 `Parallel.For`（`:118`）并行跑 A*/BFS，未完成的请求返回 `PathResult.Continuing` 留到下一 tick；结果数组用 `ArrayPool` 复用。
- **NPC 规划**：`HTNSystem` 构造 `new JobQueue(0.004)`（`Content.Server/NPC/HTN/HTNSystem.cs:26`，即每 tick 4ms），`NPCSystem.Update` 每 tick 最多轮转 `npc.max_updates=128` 个活跃 NPC（`Content.Shared/CCVar/CCVars.NPC.cs:8`、`Content.Server/NPC/Systems/NPCSystem.cs:154`）；单个 `HTNPlanJob` 以 20ms 预算在任务边界 `await SuspendIfOutOfTime()`（`Content.Server/NPC/HTN/HTNPlanJob.cs:31`、`:39` 起）。
- **节流与活跃集合**：无需时间片的系统用时间戳节流（`RespiratorSystem.Update` 的 `NextUpdate`，`Content.Server/Body/Systems/RespiratorSystem.cs:82`；`MetabolizerSystem.Update` 同理），并用空标记组件收窄枚举范围（`ActiveNPCComponent`、`ActiveDoAfterComponent`）。
- **物理子步**：`SharedPhysicsSystem` 以 `physics.target_minimum_tickrate=60` 与 `net.tickrate=30` 计算子步数 `ceil(60/30)=2`（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:150` 到 `:155`；`RobustToolbox/Robust.Shared/CVars.cs:368`、`:1513`），每子步执行完整的预求解→碰撞→求解→后求解（`:256` 到 `:319`）。

## Alternatives considered

- **每 tick 全量执行所有模拟**：最强论据是结果即时、无跨帧状态、最易推理与存档。但大气 15 TPS 规模下每 tick 全量处理全图瓦片在大型空间站会稳定超过帧预算，且无法吸收“大爆炸/破口”带来的瞬时峰值；因此大气、爆炸、寻路、HTN 全部改为预算化。
- **全部丢给后台线程做完整模拟，再同步结果**：最强论据是主线程零阻塞。但会引入与主模拟的状态竞态、顺序不确定与回放/预测困难；SS14 只在“无共享写”的纯计算段并行（DeltaPressure 批处理、电网按层、寻路批量），且 `JobQueue` 作者注释记录过把寻路队列多线程化“效果不好”（`RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs:49` 到 `:51`）。
- **单一大状态机管理所有子系统**：最强论据是全局预算统一分配。但会让一个领域的状态与预算耦合到另一个领域，且各领域的最佳频率不同（大气 15 TPS、物理 60Hz 子步、HTN 每 tick、爆炸事件驱动）；最终每领域保留自己的状态机与 cvar，仅共享 `Stopwatch`/JobQueue 模式。

## Consequences

- **收益**：单个大网格、大爆炸或大量 NPC 的最坏帧耗时被 cvar 限制；各领域可以独立调频；超时可续跑不丢进度；`Stats/Metrics` 可定位是哪个系统耗尽预算。
- **代价与已知上限**：跨帧状态（队列、`ProcessingPaused`、`State`）是额外的运行时状态，目前不随地图存档持久化，读档后需从组件重建；预算过小会导致模拟“变慢”（大气老化、寻路延迟），过大则失去保护；并行段需额外维护批大小与“列表不可在并行中修改”的约束（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs:28`）；若未来地图规模或实体量级提高一个数量级，需要重新标定全部预算 cvar。

## Verification

- 默认值与约束见 `Content.Shared/CCVar/CCVars.Atmos.cs:123`、`:129`，`Content.Shared/CCVar/CCVars.Explosion.cs:15`、`:68`、`:100`，`Content.Shared/CCVar/CCVars.NPC.cs:8`，以及 `Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71`、`:78`。
- 跨帧续跑逻辑见 `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` 到 `:671` 与 `:700` 到 `:820`。
