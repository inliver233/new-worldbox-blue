# Agent Note: 用“纯模拟 ECS + 声明式调度生成 + 表现分离”承载可暂停/可并行的细胞模拟

Status: implemented

## Problem

微生物阶段每帧要驱动成百上千个细胞实体，并且同时存在三类互相拉扯的需求：

1. **可确定性推进**：代谢、AI、运动、分裂、死亡、云扩散必须按稳定的时间步结算，低帧率不能把模拟积分拖炸，暂停/快进/编辑器回合切换都要成立。
2. **可并行但可验证**：系统之间有明显的数据依赖（先运动后吞噬、先代谢后繁殖），又希望多线程提速；顺序不能靠“代码在列表中的位置”隐式决定，否则任何插入/重排都可能悄悄改语义。
3. **表现与逻辑解耦**：同一套物种定义要同时驱动完整模拟、编辑器里的静态预览、图鉴/照片与无头测试；逻辑不能在遍历中途随意增删实体或读写 Godot 节点。

不做这样的拆分，最直接的表现是：帧率变化改变模拟结果、加系统就产生随机读脏数据、读档/重开编辑器后视觉对象与逻辑实体失配。

## Decision

### 1) 双时钟：固定步长逻辑 + 可变步长纯表现

- 逻辑以固定步长推进：`minimumTimeBetweenLogicUpdates = 1/60`（默认值，可通过 `SetLogicMaxUpdateRate` 调整（`WorldSimulation.cs:572-575`，注释推荐 60）），阶段节点 `_Process(delta)` 调用 `WorldSimulation.ProcessAll(delta)`，后者调用 `ProcessLogic(delta)`：`accumulatedLogicTime += delta * WorldTimeScale`，不足 `minimumTimeBetweenLogicUpdates` 则直接返回；单次累积被 `SIMULATION_MAX_DELTA_TIME = 0.2f` 截断，慢于阈值时进入慢动作而不是丢步。实现见 `src/general/base_stage/WorldSimulation.cs:36`、`154-176`、`183-214`、`271-326` 与 `simulation_parameters/Constants.cs:20`。
- 每帧路径 `ProcessFrameLogic` 只执行注册为 `[RunsOnFrame]` 的系统，被限制为颜色/着色器/染色等无状态表现（`src/general/base_stage/WorldSimulation.cs:340-356`；`src/microbe_stage/MicrobeWorldSimulation.cs:468-478`；`doc/architecture.md:108-120`）。
- 物理在后台按 5 档 `PhysicsSteppingState` 异步推进并在主线程同步结果（`src/general/base_stage/WorldSimulationWithPhysics.cs:181-263`）；评估期 `PhysicsEvaluationPeriod=1` 秒、恢复期 `PhysicsRecoveryInterval=90` 秒（同文件 `27-33`）。物理体由 `PhysicsBodyCreationSystem`（`src/engine/common_systems/PhysicsBodyCreationSystem.cs:21`）在主线程按需为带 `PhysicsShapeHolder` 的实体创建 Jolt body，并在 `AfterUpdate` 删除未标记的 body；Godot 节点由 `SpatialAttachSystem` 以同样的“标记-清扫”方式挂到场景树/回收（`src/engine/common_systems/SpatialAttachSystem.cs:25-100`）。

### 2) 系统顺序与并发由属性声明 + 代码生成求解

- 系统类声明 `[RunsAfter]`/`[RunsBefore]`/`[ReadsComponent]`/`[WritesToComponent]`/`[RunsOnMainThread]`/`[RuntimeCost]`/`[RunsWithCustomCode]`/`[RunsOnFrame]` 等属性；工具 `GenerateThreadedSystems`（`src/tools/GenerateThreadedSystems.cs`）与 `SystemToSchedule`（`src/tools/SystemToSchedule.cs`）拓扑排序后生成 `MicrobeWorldSimulation.generated.cs` 中的时间槽、`SimpleBarrier(2)` 与 Before/Update/After 三元组（`src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37`、`675-702`）。
- 运行时只有在 `availableThreads > TargetThreadCount + 1` 时才启用多线程时间槽，否则全部同步执行（`src/microbe_stage/MicrobeWorldSimulation.cs:333-346`；`doc/architecture.md:126-144`）。实体级 `[Query(Parallel = true)]` 受 Arch 限制仍标 `[RunsOnMainThread]`（`src/microbe_stage/systems/ProcessSystem.cs:28-38`）。
- 线程预算集中在 `TaskExecutor`：自动演化开启时为它预留线程，Arch 的 `JobScheduler` 线程数被钳制在 2–4，并通过 `NativeInterop` 通知原生线程系统（`src/engine/TaskExecutor.cs:66-76`、`100-110`；`src/microbe_stage/MicrobeWorldSimulation.cs:419-426`）。

### 3) 结构修改必须延迟：CommandBuffer 与删除队列

- `WorldSimulation.CreateEmptyEntity` 在 `Processing == true`（逻辑/帧更新期间）时直接抛 `InvalidOperationException("Can't use entity create at this time, use deferred create")`（`src/general/base_stage/WorldSimulation.cs:711-740`）。
- 系统通过 `StartRecordingEntityCommands`/`FinishRecordingEntityCommands`/`ApplyRecordedCommands` 的 `CommandBuffer` 池提交增删，删除走 `DestroyEntity` 入队的 `QueuedForDelete` 队列（`WorldSimulation.cs:374-388`）；`UnsavedEntities` 在读档时跳过这些实体（`WorldSimulation.cs:21-50`、`447-486`）。
- 实体的实际生成由专职系统限额驱动（`SpawnSystem` 每帧最多 `MAX_SPAWNS_PER_FRAME=1` 个，反生成按 `DESPAWN_INTERVAL=0.08f` 检查；`src/microbe_stage/systems/SpawnSystem.cs:140-182`；`Constants.cs:1818`、`1839`）。

### 4) 模拟源、节点是投影

- 逻辑层只持有值类型组件（`WorldPosition`、`CellProperties`、`OrganelleContainer`、`CompoundStorage`、`MicrobeAI` 等）；Godot 节点、`Membrane` 网格、物理体等只存在于 `Godot`/`PhysicsBody` 组件或运行时字段里，并标为不存档（`src/microbe_stage/components/CellProperties.cs:84-93`；`src/microbe_stage/components/OrganelleContainer.cs:19-58`）。
- 可视化预览通过 `MicrobeVisualOnlySimulation` 只挂表现系统与物理展示能力，不启动 AI/云/代谢（`src/microbe_stage/MicrobeVisualOnlySimulation.cs:12-14`、`114`）；其系统清单需与完整模拟手工对齐（同文件 `436-446` 的 TODO）。
- 未经优化的替代路线（用 Godot 场景树/内置物理承载玩法模拟）被拒绝，理由与边界见 [../../rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md](../../rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md)。

### 5) 可测试、可重现的守卫

- 一致性守卫默认开启：`EntityWorldConsistencyChecks.PerUpdateChecksEnabled`（默认 `true`，`src/engine/EntityWorldConsistencyChecks.cs:28`）使 `WorldSimulation.ProcessLogic` 在每个检查点（逻辑开始、命令回放后、销毁队列处理后、系统更新后、queued invokes 后）调用 `CheckWorldConsistency`（`src/general/base_stage/WorldSimulation.cs:711-740`），捕获更新期直接创建实体等破坏 ECS 一致性的操作。组件访问/写入守卫是 `GenerateThreadedSystems` 的编译期开关 `UseCheckedComponentAccess`/`DebugGuardComponentWrites`（`src/tools/GenerateThreadedSystems.cs:33`, `55`，当前为 `false`；开启后会禁用多线程时间槽）。
- 生成器与调度属性的断言清单由 `doc/architecture.md:108-144` 与 `src/tools/SystemToSchedule.cs` 共同维护；修改系统清单必须重新运行生成器。

## Alternatives considered

- **让系统直接在代码中按调用顺序执行（只用一个 `List<EntitySystem>`）** — 最强理由是最简单、零生成器、调试直观；但系统间依赖随功能增长变成隐式全局知识，插入/调整顺序会静默改变结果，也无法自动验证并行读写冲突，因此被否。
- **用 Godot 的 `_PhysicsProcess` 与场景树节点作为模拟主体** — 能最快起步并白嫖引擎的物理/动画/信号；但它把逻辑绑在渲染帧与节点生命周期上，无法固定步长与无头运行，实体规模大时每节点开销过高，且编辑器/图鉴无法复用，实践已证明不可行（详见 rejected 笔记）。
- **只在单线程上跑所有逻辑，不引入时间槽与代码生成** — 可省掉生成器维护成本，但当前架构从第一天就为“系统多、需要并行槽、需要读写契约校验”设计；当实体与系统数增长时再改会造成大范围重写，因此保留声明式生成，只是把多线程启用门槛放在可用线程 > 3。
- **把 `[Query(Parallel=true)]` 当成真正的并行执行** — 理论上 Arch 支持并行查询应能提速；但源码注释明确这是 Arch 的限制（并行查询被标 `RunsOnMainThread`），因此系统级并行由时间槽承担而非查询级。

## Consequences

- **收益**：逻辑推进与帧率解耦，暂停/快进/编辑器回合可精确控制；新增系统只需声明读写与先后关系，生成器负责排序并在 debug 下抓冲突；同一物种定义可在完整模拟、仅视觉模拟与编辑器预览中复用；更新期结构修改的错误在开发期即暴露。
- **代价与已知上限**：
  - 生成器与手写系统清单耦合：新增/删除系统必须重跑代码生成，生成文件在仓库中（`MicrobeWorldSimulation.generated.cs`），易出现未同步。
  - 系统拆分到多份装配类（`MicrobeVisualOnlySimulation`、`MicrobeWorldSimulation` 等），视觉系统清单需要手工同步（已有 TODO）。
  - 域外扩展受限：`ThriveWorld.cs:39` 的组件扫描只覆盖 75 个核心组件，并留 `TODO: extend this to mod components`；新组件不能在 Mod 侧注册。
  - 并行并非“免费”：`[Query(Parallel = true)]` 实际受限于主线程调度，真正的并行来自时间槽、后台物理/云与 Auto-Evo。
  - 何时重访：若引擎/ECS 支持稳定的并行查询语义，或系统数下降到个位数，可简化生成器；若实体规模突破 Arch 分块上限，需要重估 Chunk 参数与并行模型。

## Verification

- 世界创建参数与组件扫描：`src/engine/ThriveWorld.cs:20-43`（Chunk 16384 字节、100 实体/块、75 组件）。
- 时间槽与顺序代码生成：`src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37`、`675-702`；生成器 `src/tools/GenerateThreadedSystems.cs`、`src/tools/SystemToSchedule.cs`。
- 更新期创建禁令与命令缓冲：`src/general/base_stage/WorldSimulation.cs:447-486`、`711-740`。
- 文档承诺：`doc/architecture.md:27-31`、`108-176`、`225-233`；测试划分：`doc/testing.md:12-21`；基准目标：`src/benchmark/microbe/MicrobeBenchmark.cs:19-44`。
