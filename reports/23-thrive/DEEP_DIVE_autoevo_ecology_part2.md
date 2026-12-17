# Thrive 专项深挖（续）：ECS、数据结构、可迁移算法与避坑清单

> 本文件接 `DEEP_DIVE_autoevo_ecology.md`（§0–§6）。所有路径相对 `repos/23-thrive/`；`[推断]`/`[归纳]` 标注非源码直述判断；未构建、未运行、未实测。

---

## 7. ECS（Arch）、模拟-表现分离与数据驱动

### 7.1 Arch 接入与组件注册

- 引用方式（`Thrive.csproj:104-106`）：`third_party/Arch/src/Arch/Arch.csproj` 直接作为源码项目引用；`third_party/Arch.Extended/Arch.System` 与源生成器 `Arch.System.SourceGenerator` 作为 analyzer 引入。Arch 是纯 C# ECS（`World`、`Entity`、`ComponentType`、`Query`、`CommandBuffer`），不是第三方 NuGet 包，版本随仓库内置源码。
- 创建入口 `ThriveWorld.Create(chunkSizeInBytes = 16_384, minimumAmountOfEntitiesPerChunk = 100, archetypeCapacity = 2, entityCapacity = 64)`（`src/engine/ThriveWorld.cs:19-25`）：**禁止直接 `World.Create`**，必须走它。内部 `EnsureComponentTypesInitialized()`（`27-56`）用静态 `Lock` 串行化：用反射扫描 `IArchivableComponent` 接口实现与带 `[ComponentIsReadByDefault]` 的类型，若 `ComponentRegistry.Has(type)` 为假则 `ComponentRegistry.Add(type)`；最终检查初始化数量 `< 75` 就抛 `"Thrive ECS component types were not detected"`。注释解释原因：Arch 组件注册表非线程安全写，必须"在任何世界创建前一次性注册所有组件"，之后并行世界只做查表。
- `WorldSimulation` 构造器接收 `World entities`（由具体子类创建后传入，`WorldSimulation.cs` 头）；`DummyWorldSimulation`（宏观阶段）仍 `ThriveWorld.Create()` 但不跑系统（`DummyWorldSimulation.cs:9-30`）。
- 系统为 `Arch.System` 的类，由源生成器注入 `BeforeUpdate/Update/AfterUpdate` 与查询；`GenerateThreadedSystems` 工具（`src/tools/GenerateThreadedSystems.cs:25-33`）读取系统上的依赖/读写属性（`RunsAfter/RunsBefore/ReadsComponent` 等），按"组件读写冲突"把系统排进时间槽（`GenerateThreadedSystems.cs:475` 的组件读写冲突检查），生成 `MicrobeWorldSimulation.generated.cs`（"Automatically generated file. DO NOT EDIT!"，第 1 行）。

### 7.2 WorldSimulation 双时钟与结构修改纪律

`WorldSimulation`（`src/general/base_stage/WorldSimulation.cs`）是所有阶段模拟的基类，核心约定：

- **逻辑时钟与帧时钟分离**：`ProcessAll(delta)` = `ProcessLogic(delta)` 后 `ProcessFrameLogic(delta)`（`154-163`）。`ProcessLogic` 累积 `accumulatedLogicTime += delta * WorldTimeScale`，未达 `minimumTimeBetweenLogicUpdates`（默认 `1/60` 秒，`36`，可由 `SetMaximumRate`/逻辑 FPS 调整，`568-577`）直接返回 false（`183-200`）；若累积超过 `Constants.SIMULATION_MAX_DELTA_TIME(0.2f)` 则截断到 0.2 并记一次 `missedUpdates`，高时间倍率下会打印"World time scale is higher than we have processing power for"（`201-224`，`Constants.cs:20`）。即**逻辑步长封顶 0.2s，低帧率时游戏进入慢动作而非大跳步**。
- `ProcessLogic` 的严格顺序（`227-325`）：
  1. `CheckWorldConsistency("start of logic update")`（DEBUG 检查外部是否偷改世界）；
  2. `Processing = true`；
  3. `ApplyRecordedCommands()`（先冲刷别人在两次更新间录的命令）；
  4. `ProcessDestroyQueue()`；
  5. 若非调试组件检查模式，`WaitForStartedPhysicsRun()`（**物理不能与系统并行**）；
  6. `OnProcessFixedLogic(accumulatedLogicTime)`（子类跑固定逻辑系统）；
  7. `ApplyRecordedCommands()` → `ProcessDestroyQueue()`；
  8. 执行 `queuedInvokes` 队列（`Invoke(Action)` 的结果回主线程/逻辑线程，异常被捕获打印）；
  9. 若有 invoke 又产生命令，则再 `ApplyRecordedCommands()` + `ProcessDestroyQueue()`；
  10. `OnProcessPhysics(accumulatedLogicTime)`（物理步进）；
  11. `accumulatedLogicTime = 0; Processing = false;`。
- **结构修改纪律**：`CreateEmptyEntity(types)` 在 `Processing == true` 时抛 `InvalidOperationException("Can't use entity create at this time, use deferred create")`（`358-367`）；系统内只能用 `CreateEntityDeferred(CommandBuffer, componentTypes)`（`369-372`）记录到 `CommandBuffer`，由 `ApplyRecordedCommands` 在系统前后统一应用。`DestroyEntity` 只入 `QueuedForDelete` 队列（`374-388`），`ProcessDestroyQueue` 批量销毁并回调 `OnEntityDestroyed`。`DestroyAllEntities` 在 `Processing` 时直接抛异常（`390-393`）。`CommandBuffer` 是池化的（`availableRecorders`/`nonEmptyRecorders`，`46-49`、`447-477`）。
- `ProcessFrameLogic(delta)`（`340-353`）用于"对精度敏感的表现"（如 GUI 动画插值），不跑逻辑系统；`Processing` 同样置位。
- `CheckWorldConsistency`、`ComponentAccessChecks.ReportSimulationActive`、`QueueDestroy` 等 DEBUG 设施在架构层面帮助发现"系统里直接建/删实体"或"未声明组件访问"的问题。

[归纳] Thrive 把"**每帧结构变更**"完全收束到 `CommandBuffer` + 销毁队列 + `Invoke` 三步，并用 `Processing` 守卫直接 `CreateEmptyEntity`/`DestroyAllEntities` 的误用。这是自研 ECS 世界模拟最值得抄的一条硬纪律：**逻辑更新期间只允许延迟命令，不允许即时结构修改**。

### 7.3 微生物模拟的并行时间表与线程预算

- 线程预算（`MicrobeWorldSimulation.OnProcessFixedLogic`，`src/microbe_stage/MicrobeWorldSimulation.cs:419-446`）：
  ```
  availableThreads = TaskExecutor.Instance.ParallelTasks
  if Settings.RunAutoEvoDuringGamePlay: availableThreads -= 1      // 为 Auto-Evo 留线程
  if !RunGameSimulationMultithreaded || GenerateThreadedSystems.UseCheckedComponentAccess: availableThreads = 1
  if availableThreads > TargetThreadCount(2) + 1: OnProcessFixedWithThreads(delta)
  else: OnProcessFixedWithoutThreads(delta)
  ```
  即**至少 4 个可用线程**才启用多线程路径；作者注释（`435-438`）说明"因为系统内部目前并不再自行开线程，不存在与 Arch 死锁风险，但仍 +1，因为线程版本收益不明显"。
- 生成的时间表（`src/microbe_stage/MicrobeWorldSimulation.generated.cs`）：
  - `private readonly SimpleBarrier barrier1 = new(2);`（`11`）——主线程 + 一个后台 `Task` 在屏障处同步（`OnProcessFixedWithThreads` 内 `new Task(() => {...})` 跑"thread 2"，主线程跑"thread 1"）；
  - 文件里共 **40 次** `barrier1.SignalAndWait()`（主线程 20 次 + 后台任务 20 次）；主线程槽编号 1..20，后台线程槽编号 1..9、11、13、15..19（16 个）；主线程独占 10/12/14 槽时，后台线程在跳过处连续调用两次 `SignalAndWait()` 以对齐屏障（见 `MicrobeWorldSimulation.generated.cs` 第 9 槽后的双等待）；每个槽内是若干系统的 `BeforeUpdate/Update/AfterUpdate` 连续调用（如后台槽 1：`MicrobeTerrainSystem`、`entitySignalingSystem`、`countLimitedDespawnSystem`、`damageCooldownSystem`；槽 2：`strainSystem`、`microbeDivisionClippingSystem`、`microbePhysicsCreationAndSizeSystem`；主线程槽 1：`collisionShapeLoaderSystem`、`mucocystSystem`、`endosymbiontOrganelleSystem`、`microbeVisualsSystem`）；
  - 生成器常量：`TargetThreadCount = 2`、`UseCheckedComponentAccess = false`、`MeasureThreadWaits = false`、`PrintThreadWaits = true`、`AddSimulationExceptionCatches = true`、`DebugGuardComponentWrites = false`、`ForceUseSystemBarrier = false`（`GenerateThreadedSystems.cs:25-55`）；实际生成时用 `TargetThreadCount - 1` 个后台线程（`332`）与 `TaskExecutor.Instance.ParallelTasks - 1`（`367`）。
- `TaskExecutor`（`src/engine/TaskExecutor.cs`）：
  - `CPUCount = max(ProcessorCount, 1)`；`MinimumThreadCount = RunAutoEvoDuringGamePlay ? 2 : 1`；`MaximumThreadCount = CPUCount`（`74-76`）；
  - `GetWantedThreadCount(hyperthreading, autoEvoDuringGameplay)`（`123-143`）：超线程且核心数为偶数时 `/= 2`；若 `autoEvoDuringGameplay` 则至少 2（注释："Auto-Evo 跑的时候会独占一个线程"）；
  - 构造器为 Arch 配 `JobScheduler(Math.Clamp(ParallelTasks - 2, 2, 4), null)` 并赋给 `World.SharedJobScheduler`（`60-68`）；`CalculateNativeThreadCountFromManagedThreads`（`145-166`）把托管线程数折算给 native 物理线程（<=3→1、<=4→2、<=6→3、否则一半，封顶 8）；
  - `RunTasks(List<Task> tasks, bool runExtraTasksOnCallingThread = false, bool catchErrors = false)`（`197` 起）：第一个任务在调用线程同步执行，其余入队由工作线程跑；`runExtraTasksOnCallingThread=true` 时调用线程会持续消费队列直到全部完成（Auto-Evo `FullSpeed` 正是这样把 1000 个并发步骤跑满）；`NativeTasks` 属性改变时通知 native 的 `NotifyWantedThreadCountChanged`（`100-112`）。

[归纳] 并行模型是"**粗粒度时间槽 + 屏障**"而非细粒度依赖图：生成器在离线阶段把互不冲突的系统排进同一槽，运行时两个线程用 `SimpleBarrier(2)` 按槽同步。好处是可预测、无锁；代价是生成文件巨大且调整系统后需重跑生成器。线程数需要给 Auto-Evo 预留 1，且运行时并行度低了就退回单线程。

### 7.4 物理性能自适应降级

`WorldSimulationWithPhysics`（`src/general/base_stage/WorldSimulationWithPhysics.cs`）：

- `PhysicsSteppingState` 五档（`55-62`）：`FullSpeed`、`ThirtyUpdatesPerSecond`、`TenUpdatesPerSecond`、`HalfSimulationTime`、`QuarterSimulationTime`。
- 物理时间步（`ApplyPhysicsSteppingState`，`265-280`）：FullSpeed→`1/60`；Thirty→`1/30`；Ten/Half/Quarter→统一 `1/10`（注释：后三档不进一步降低步长以免物理精度过差，改为缩小每步模拟时间）。
- `OnStartPhysicsRunIfTime`（`129-158`）：`HalfSimulationTime` 用 `delta*0.5`、`QuarterSimulationTime` 用 `delta*0.25` 作为物理 delta；若设置允许主线程物理则 `Physics.ProcessPhysics(physicsDelta)`，否则 `ProcessPhysicsOnBackgroundThread(physicsDelta)`。
- `RecordPhysicsPerformance`（`206-263`）：以 `PhysicsEvaluationPeriod` 窗口累计"物理耗时 / 物理经过时间"，若 `physicsEvaluationDuration > physicsEvaluationTime` 则降一档（到 Quarter 封顶）并通过 `MessageReceiver.ShowMessage("GAME_PHYSICS_PERFORMANCE_LOW_WARNING")` 提示；恢复逻辑：若当前比 Thirty 更慢且 `physicsTimeSinceStateChange > 0.2s` 且 `GetGameFPS() >= 60` 则升一档；否则每过 `PhysicsRecoveryInterval` 试探性升一档。
- `WorldSimulation.ProcessLogic` 在系统执行前 `WaitForStartedPhysicsRun()`、在最后 `OnProcessPhysics`；`Dispose` 时也等待物理完成（`165-188`），防止 native 物理线程访问已销毁实体。

[归纳] 这是"**过载时降模拟精度而不是降帧率/崩溃**"的工程范式：先保 60 FPS 渲染，再逐档降低物理速率；对有物理的 WorldBox-like 模拟可直接类比为"降 tick 率/降寻路频率/降 AI 更新频率"。

### 7.5 Auto-Evo 不在 ECS 内

- Auto-Evo 全部用普通 C# 对象（`AutoEvoRun`、`Miche`、`SelectionPressure`、`Species`、`Patch`、`RunResults`）与 `TaskExecutor` 任务并行，不创建 ECS 实体、不跑 `Arch.System`。
- 与 ECS 的数据交换面：`Patch.SpeciesInPatch`（模拟账本）与 `Patch.gameplayPopulations`（表现账本）都是普通 `Dictionary<Species,long>`；`Species` 是领域对象，由 ECS 组件 `SpeciesMember`（`src/engine/common_components/SpeciesMember.cs:9-29`，含 `Species Species` 与优化用 `uint ID`）和 `MicrobeSpeciesMember`（`src/microbe_stage/components/MicrobeSpeciesMember.cs:10-17`）直接持有，与 Auto-Evo 共享同一对象引用；外部效果是唯一的"局内→Auto-Evo"反馈通道（§1.5、§5.6）。
- 好处：Auto-Evo 可在后台线程长时间运行而不占用/暂停 ECS 世界；坏处：`Species`/`Patch` 不是不可变 DTO，必须靠"运行期间不改物种实例""只读树 + dry 插入""每 Patch 独立缓存"等手写约定来避免数据竞争（§11 有风险点）。
- [推断] 若要在自研 ECS 引擎里复刻：可保留"领域对象层做慢速宏观推演（Auto-Evo 式）+ ECS 层做实时实体模拟"，两者只通过"人口/资源账本 + 延迟事件队列"通信，而不是让 ECS 系统直接跑生态环境树。

### 7.6 数据驱动配置边界

`SimulationParameters._Ready`（`simulation_parameters/SimulationParameters.cs:109-226`）的加载顺序与依赖：

1. `compounds.json`（先加载并 `PostProcessCompounds`，因为被其他 JSON 的 `Compound` 枚举键引用；`130-133`）；
2. `enzymes.json`、`biomes.json`（`DirectTypeLoadOverride` 让 `CompoundDefinition`/`Enzyme`/`Biome` 直接按对象加载，`123-128`、`135-136`）；
3. 换一组 `DirectTypeLoadOverride(typeof(OrganelleDefinition))` 再加载 `organelles.json`（器官定义引用 `Biome`/`Process` 等，`140-147`）；
4. `membranes.json`、`backgrounds.json`、`bio_processes.json`、`meteors.json`（`149-152`）；
5. `species_names.json`（`NameGenerator` 直接对象，`154`）；`patch_syllables.json`（`PatchMapNameGenerator`，`186-187`）；
6. `auto-evo_parameters.json`（`LoadDirectObject<PredefinedAutoEvoConfiguration>`，`162-164`）——只有 3 个字段：`MutationsPerSpecies`、`MoveAttemptsPerSpecies`、`StrictNicheCompetition`（默认 5 / 8 / true，`simulation_parameters/common/auto-evo_parameters.json`）；
7. `day_night_cycle.json` → `DayNightConfiguration`（默认白昼比例等，`177-178`）；`difficulty_presets.json`（5 个预设：very_easy/easy/normal/hard/custom，`180-181`；Auto-Evo 相关值：`AIMutationMultiplier` 0.8/0.9/1/1.5、`PlayerAutoEvoStrength` 0.7/0.7/0.8/0.9、`CompoundDensity` 1.5/1.5/1/0.7、`SizeCostMultiplier` 0.3/0.5/1/1.25、`PlayerSpeciesAIPopulationStrength` 0.05/0.1/0.2/0.5、`EnergyCostMultiplier` 0.7/0.9/1/1.1；`custom` 无固定值）；
8. 之后是 awakening/industrial/space 阶段注册表：`world_resources.json`、`equipment.json`、`crafting_recipes.json`、`structures.json`（3 条）、`units.json`（2 条）、`space_structures.json`（2 条）、`technologies.json`（6 条）（`195-219`）——数据量很小，说明后期阶段仍是原型；
9. 其余 `common/*.json`（music、help_texts、gallery、credits、wiki、screen_effects、visual_resources、stage_resources 等）。

**数据驱动 vs 硬编码边界**：

- **数据驱动（JSON 可改）**：化合物定义（颜色、Volume、CanBeDistributed、CanBeInitialCompound、是否气体/环境）、器官（成本、初始组成、Hexes、Processes、FeatureTags、升级、UnlockConditions）、生物群系（光照、颜色、水流、化合物/块模板、压力）、过程（输入输出、是否代谢）、膜（渗透/运动/HP/细胞壁）、酶、陨石、物种命名音节、难度预设、Auto-Evo 的 3 个顶层参数（突变数/迁移尝试数/严格生态位竞争）、昼夜配置。
- **硬编码（C# 常量/逻辑）**：Miche 树形与权重（`GenerateMiche.cs`、`AutoEvoGlobalCache.cs`）；每个选择压力的 Score/GetEnergy 公式与它携带的突变策略列表（18 个压力文件）；突变策略集合与 MP 成本（`mutation_strategy/*.cs`、`Constants.cs`）；所有平衡常量（`Constants.cs` 约 2600 行，如 `BASE_MUTATION_POINTS=100`、`ORGANELLE_REMOVE_COST=10`、`ENGULF_SIZE_RATIO_REQ=1.5`、`AUTO_EVO_COMPOUND_ENERGY_AMOUNT=2400`、`AUTO_EVO_MINIMUM_VIABLE_POPULATION=5`、`AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE=1`）；世界效果参数（如光合 `0.000012`、`1.2/0.8`）；`WorldSeed.Domain` 枚举值；`ThriveWorld.Create` 的 chunk/entity 容量默认值。
- [归纳] 这是"**内容数据驱动、规则代码驱动**"的典型取舍：可被设计师调的数值在白名单式 JSON，算法结构与公式留在代码里并由测试护航。对自研项目的建议：把"压力权重/树结构/突变策略开关/常量"也做成 JSON 或配置资源（至少可热调），否则每改一次平衡都要重编译，且 mod 无法扩展生态规则。

---

## 8. 关键数据结构字段表（速查）

### 8.1 Auto-Evo 核心

**Miche**（`src/auto-evo/Miche.cs:28-53`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `Pressure` | `SelectionPressure` | 该节点要求的压力（根为 `RootPressure`） |
| `Children` | `List<Miche>` | 子节点；空表示叶 |
| `Parent` | `Miche?` | 父指针，`AddChild` 时写入（`180-189`） |
| `Occupant` | `Species?` | 叶的占用物种（叶才有效） |
| `locked` / `Readonly` | `bool` | 锁住子节点修改 / 整树只读（`311-355`） |

**SelectionPressure**（`src/auto-evo/selection_pressure/SelectionPressure.cs:10-45`）

| 字段/属性 | 类型 | 说明 |
|---|---|---|
| `Weight` | `readonly float` | 权重（相对分乘数，也用于人口得分份额） |
| `Mutations` | `readonly List<IMutationStrategy<Species>>` | 该压力相关的突变策略（`ChangeBehaviorScore` 等） |
| `IsThresholdPressure` | `virtual bool` | 是否阈值压力（满分后停止生成突变） |
| `Name` | `abstract LocalizedString` | UI 显示名 |
| `Score(...)` / `GetEnergy(...)` | 方法 | 适应度 / 该生态位可分配能量；`GetEnergy(patch, cache)` 默认转发（`42-45`） |

**ExternalEffect**（`src/auto-evo/ExternalEffect.cs`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `Species` | `Species` | 受影响物种 |
| `Constant` | `int` | 人口增量（归并后） |
| `Coefficient` | `float` | 人口乘数（归并后恒为 1） |
| `EventType` | `string` | 事件描述（死亡/繁殖/玩家死亡等本地化 key 或字符串） |
| `Patch` | `Patch` | 所在 Patch |
| `Immediate` | `bool` | 是否为已立即应用的效果（仅玩家死亡） |

**SpeciesMigration**（`src/auto-evo/SpeciesMigration.cs`）：`From`（Patch）、`To`（Patch）、`Population`（long）。

**PossibleSpecies / Mutation**（`RunResults.cs:1686-1687`、`ModifyExistingSpecies.cs:702`）：`PossibleSpecies(Species, KeyValuePair<Patch,long> InitialPopulationInPatches, NewSpeciesType AddType, Species ParentSpecies)`；`Mutation(Species ParentSpecies, Species MutatedSpecies, NewSpeciesType AddType)`。

**SimulationConfiguration**（`SimulationConfiguration.cs:9-80`）：`AutoEvoConfiguration`、`OriginalMap`、`WorldSettings`、`StepsLeft`（默认 1）、`Results`、`ReplacedSpecies`、`Migrations`、`PatchesToRun`、`CollectEnergyInformation`、`EnsurePatchesHaveSpecies`。

**AutoEvoConfiguration / PredefinedAutoEvoConfiguration**：`MutationsPerSpecies`（5）、`MoveAttemptsPerSpecies`（8）、`StrictNicheCompetition`（true）。

### 8.2 物种与生态

**Species**（`src/general/Species.cs:23-170`）：`ID/Genus/Epithet`、`InitialCompounds`、`BaseReproductionCost`、`TotalReproductionCost`、`AutoEvoAttemptCache`、`SpeciesColour`、`Obsolete`、`Behaviour/ModifiableBehaviour`、`Population`、`Generation`、`PlayerSpecies`、`PlayerGamete`、`Endosymbiosis`、`Tolerances/ModifiableTolerances`、`StageForDisplay`、`IsExtinct`。

**MicrobeSpecies**（`src/microbe_stage/MicrobeSpecies.cs`）：`Organelles`（`OrganelleLayout<OrganelleTemplate>`）、`MembraneType`、`MembraneRigidity`、`IsBacteria`、`BaseSpeed`、`BaseRotationSpeed`、`BaseHexSize`、`NominalStorageCapacity`、`StorageCapacities`、`CanEngulf`、`CellTypeSpecializationBonus`。

**MulticellularSpecies**（`src/multicellular_stage/MulticellularSpecies.cs`）：`CellTypes/ModifiableCellTypes`、`GameplayCells/EditorCells`、`ReproductionMethod`、`MassBuddingCellCount`（及孢子/配子细胞类型）、`CalculateSizePenaltyMultiplier()`、`GetStorageCapacities()`、`GetPredationTargetSizeFactor()`（总器官数）。

**MacroscopicSpecies**（`src/macroscopic_stage/MacroscopicSpecies.cs`）：`ModifiableCellTypes`、`ModifiableBodyLayout`（`MacroscopicMetaballLayout`）、`Scale`、`BrainPower`、`MuscularPower`、`MacroscopicType`（`Macroscopic/Aware/Awakened`）。

**BehaviourDictionary**（`src/general/BehaviourDictionary.cs:15-42`）：`Aggression`、`Opportunism`、`Fear`、`Activity`、`Focus`，默认均 `DEFAULT_BEHAVIOUR_VALUE=100`，上限 400。

**EnvironmentalTolerances**（`src/general/EnvironmentalTolerances.cs:23-46`）：`PreferredTemperature=15`、`TemperatureTolerance=21`、`PressureMinimum=71325`、`PressureTolerance=2000000`、`UVResistance`、`OxygenResistance`。

### 8.3 结果与能量追踪

**SpeciesResult**（`RunResults.cs:1689-1757`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `Species` | `Species` | 本结果所属物种 |
| `NewPopulationInPatches` | `Dictionary<Patch,long>` | 新人口（只含自然增减与新生，不含迁移/分裂，`1695-1704`） |
| `OldPopulationInPatches` | `Dictionary<Patch,long>` | 旧人口（对比用） |
| `MutatedProperties` | `Species?` | 非空表示该物种发生了变异（就地 `ApplyMutation`） |
| `SpreadToPatches` | `List<SpeciesMigration>` | 迁出记录 |
| `NewlyCreated` | `NewSpeciesType?` | 新种类型（`FillNiche`/`SplitDueToMutation`） |
| `SplitOff` / `SplitOffPatches` / `SplitFrom` | `Species?` / `List<Patch>?` / `Species?` | 分裂关系与转移 Patch（注释 TODO：自动演化新结构待完全接入，`1726`） |
| `EnergyResults` | `Dictionary<Patch, SpeciesPatchEnergyResults>` | 每 Patch 能量来源/个体成本追踪 |

**SpeciesPatchEnergyResults**（`RunResults.cs:1843-1867`）：`PerNicheEnergy: Dictionary<LocalizedString, NicheInfo>`、`TotalEnergyGathered: float`、`IndividualCost: float`、`UnadjustedPopulation => floor(TotalEnergyGathered / IndividualCost)`。
**NicheInfo**（`1905-1952`）：`CurrentSpeciesFitness`、`CurrentSpeciesEnergy`、`TotalFitness`、`TotalAvailableEnergy`。

### 8.4 环境与微生物

**PatchSnapshot**（`src/microbe_stage/Patch.cs:812-832`）：`TimePeriod(double)`、`SpeciesInPatch(Dictionary<Species,long>)`、`RecordedSpeciesInfo(Dictionary<Species,SpeciesInfo>)`、`Biome(BiomeConditions)`、`Background(string?)`、`EventsLog(List<GameEventDescription>)`、`ActivePatchEvents(Dictionary<PatchEventTypes,PatchEventProperties>)`。`Patch.history` 是 `Deque<PatchSnapshot>`，`RecordSnapshot` 维持上限 `PATCH_HISTORY_RANGE=10`（`Patch.cs:551`、`Constants.cs:1981`）。

**BiomeConditions**（`src/microbe_stage/BiomeConditions.cs:49-136`）：`CurrentCompoundAmounts/AverageCompounds/MaximumCompounds/MinimumCompounds`（`DictionaryWithFallback<Compound,BiomeCompoundProperties>`）、`Compounds/ChangeableCompounds`、`CombinedCompounds`、`Chunks(Dictionary<string,ChunkConfiguration>)`、`Pressure(float=101325)`、`StartingTemperatureValue/StartingSunlightValue`。
**BiomeCompoundProperties**：`Density`、`Amount`、`Ambient`（以及块/云相关派生属性）。
**ChunkConfiguration**（`src/microbe_stage/ChunkConfiguration.cs:14-72`）：`Name`、`Meshes(List<ChunkScene>)`、`Density`、`DespawnMode`、`Radius`、`ChunkScale`、`PhysicsDensity`、`Size`、`VentAmount`、`Damages`、`DeleteOnTouch`、`DamageType`、`Compounds(Dictionary<Compound,ChunkCompound>?)`、`EasterEgg`、`DissolverEnzyme`、`LifetimeOverride`；`ChunkCompound.Amount`（`236`）。

**BioProcess**（`src/microbe_stage/BioProcess.cs:12-33`）：`Name`、`Inputs/Outputs(Dictionary<CompoundDefinition,float>)`、`IsMetabolismProcess(bool)`、`ProcessId(ushort，运行时分配)`。
**ProcessSpeedInformation**（`src/microbe_stage/ProcessSpeedInformation.cs`）：`Process`、`CurrentSpeed`、`Efficiency`、`WritableInputs/WritableOutputs`、`AvailableAmounts/AvailableRates`、`WritableLimitingCompounds`、`WritableFullSpeedRequiredEnvironmentalInputs`、`ATPConsumption/ATPProduction` 等。
**EnergyBalanceInfoSimple**（`src/microbe_stage/EnergyBalanceInfoSimple.cs:12-74`）：`BaseMovement`、`Flagella`、`Actomyosin`、`Cilia`、`Axon`、`TotalMovement`、`Osmoregulation`、`TotalProduction`、`TotalConsumption`、`TotalConsumptionStationary`、`FinalBalance`、`FinalBalanceStationary`。
**SelfSupplyLimits**（`src/microbe_stage/SelfSupplyLimits.cs`）：`AmountType(CompoundAmountType)`、`CompoundSupplies`、`TryGetProcessLimit/TryGetCompoundSupply`、`ProcessLimit(Limit, LimitingCompound)`、`CompoundSupply(Production, Demand, StorageBuffer, Shared)`。

### 8.5 世界与设置

**WorldGenerationSettings**（`src/general/WorldGenerationSettings.cs`）：`Seed`、`WorldSize(Small/Medium/Large)`、`Origin(LifeOrigin: Vent/Pond/Panspermia)`、`Difficulty/DifficultyPreset`、`LAWK`、`DayNightCycleEnabled`、`DayLength`（默认 180）、`DaytimeFraction`、`AutoEvoConfiguration`、`CompoundDensity`、各 `*Level`（HydrogenSulfide/Glucose/Iron/Ammonia/Phosphates/Radiation）、`EasterEggs`；派生属性 `AIMutationMultiplier`、`PlayerAutoEvoStrength`、`SizeCostMultiplier`、`EnergyCostMultiplier`、`GetSizeCostMultiplier(isPlayer)`（`276-296`、`457-459`）。

---


## 9. 参数与常量速查（`simulation_parameters/Constants.cs` 未另注者）

### 9.1 Auto-Evo 运行 / 种群

| 常量 | 值 | 含义 | 行号 |
|---|---:|---|---|
| `AUTO_EVO_MINIMUM_VIABLE_POPULATION` | 5 | 人口低于此值清零 | 1576 |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION` | 50 | 可发起迁移的最低源人口 | 1580 |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION_FRACTION` | 0.1 | 迁移量下限比例 | 1581 |
| `AUTO_EVO_MAXIMUM_MOVE_POPULATION_FRACTION` | 0.4 | 迁移量上限比例 | 1582 |
| `AUTO_EVO_CHUNK_LEAK_MULTIPLIER` | 0.2 | 不能吞噬/吞噬块时的泄漏系数；也是捕食合并中"不能吞噬"乘数 | 1601 |
| `AUTO_EVO_PREDATION_ENERGY_MULTIPLIER` | 0.1 | 捕食能量 `pop × 目标因子 × 0.1` | 1602 |
| `AUTO_EVO_COMPOUND_ENERGY_AMOUNT` | 2400 | 云能量系数 | 1603 |
| `AUTO_EVO_CHUNK_ENERGY_AMOUNT` | 90,000,000 | 块能量系数 | 1604 |
| `AUTO_EVO_CHUNK_AMOUNT_NERF` | 0.01 | 块含量指数（`pow(amount, 0.01)`） | 1605 |
| `AUTO_EVO_CUTOFF_CELL_COUNT` | 25 | 超过该细胞数的多细胞物种跳过突变 | 1637 |
| `AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE` | 1 | 阈值压力"已满分"标准 | 1659 |
| `AUTO_EVO_MAX_MUTATION_RECURSIONS` | 3 | 同一策略最大递归轮数 | 1661 |
| `AUTO_EVO_SINGLE_STEP_WARNING_TIME` | 0.4s | 单步慢警告阈值（需 `AUTO_EVO_TRACK_STEP_TIME`） | 1690 / 1688 |
| `AUTO_EVO_PREDICTION_UPDATE_INTERVAL` | 0.95s | 编辑器预测防抖 | 1679 |
| `AUTO_EVO_PREDICTION_MOVE_EMPTY_EXTRA_POPULATION` | 50 | 预测中"确保在目标 Patch"的初始人口 | 1686 |
| `AUTO_EVO_TRACK_STEP_TIME` | false | 是否记录单步耗时 | 1688 |

### 9.2 突变 / 生态位压力

| 常量 | 值 | 含义 |
|---|---:|---|
| `BASE_MUTATION_POINTS` | 100 | 每物种基础 MP |
| `MAX_VARIANTS_IN_MUTATIONS` | 25 | 每层最大候选变体数 |
| `ORGANELLE_CHEAPEST_COST` | 20 | 最便宜器官成本（加器官门槛） |
| `ORGANELLE_REMOVE_COST` | 10 | 移除器官 MP 成本 |
| `ORGANELLE_MOVE_COST` | 5 | 移动器官 MP 成本 |
| `CELL_ADD_COST` | 15 | 多细胞加一个细胞成本 |
| `MULTICELLULAR_EDITOR_COST_FACTOR` | 0.5 | 多细胞器官 MP 成本折算 |
| `AUTO_EVO_ORGANELLE_ADD_ATTEMPTS` / `REMOVE_ATTEMPTS` / `UPGRADE_ATTEMPTS` | 15 / 10 / 5 | 各类突变候选尝试数 |
| `AUTO_EVO_MUTATION_RIGIDITY_STEP` | 0.35 | 膜刚性步长（MP 成本 `step*20=7`） |
| `AUTO_EVO_MUTATION_TOXICITY_STEP` | 0.2 | 毒素毒性步长 |
| `TOLERANCE_CHANGE_MP_PER_TEMPERATURE` / `_TOLERANCE` | 1 / 4 | 温度 / 温度耐受每单位 MP |
| `TOLERANCE_CHANGE_MP_PER_OXYGEN` | 150 | 氧气抗性每单位 MP |
| `TOLERANCE_CHANGE_MP_PER_PRESSURE_MINIMUM` / `_TOLERANCE` | 2e-6 / 1e-5 | 压力 / 压力耐受每单位 MP |
| `AUTO_EVO_TOLERANCE_PERFECT_CHANCE_IF_ADAPTED` / `_OTHER` | 0.001 / 0.01 | 直接完美适应概率 |
| `MAX_SPECIES_ACTIVITY/AGGRESSION/OPPORTUNISM/FOCUS/FEAR` | 400 | 行为上限 |
| `DEFAULT_BEHAVIOUR_VALUE` | 100 | 行为默认值 |
| `SESSILE_ACTIVITY_THRESHOLD` | 40（=400/10） | 判断"会移动"的活动度阈值 |
| `AI_ACTIVITY_TO_BE_FULLY_ACTIVE_DURING_NIGHT` | 340 | 夜间活跃度基准 |
| `AUTO_EVO_MAX_NIGHT_SESSILITY_COLLECTING_PENALTY` | 0.7 | 夜行采集惩罚下限 |
| `AUTO_EVO_PASSIVE_COMPOUND_COLLECTION_FRACTION` | 0.1 | 被动采集占比 |
| `AUTO_EVO_MAX_AGGRESSION_ENERGY_PENALTY` | 0.8 | 攻击性带来的能耗系数 |
| `AUTO_EVO_MAX_AGGRESSION_GATHERING_PENALTY` | 0.1 | 攻击性采集惩罚 |
| `AUTO_EVO_MAX_FEAR_ENERGY_PENALTY` | 0.005 | 恐惧能耗 |
| `AUTO_EVO_MAX_FEAR_GATHERING_PENALTY` | 0.0 | 恐惧采集惩罚（当前为 0） |
| `AUTO_EVO_MAX_OPPORTUNISM_BONUS` / `_PENALTY` | 0.4 / 0.05 | 机会主义加成 / 采集惩罚 |
| `AUTO_EVO_SPRINTING_CONSUMPTION` | 0.1 | 冲刺能耗系数 |
| `AUTO_EVO_REPRODUCTION_COMPOUND_PRODUCTION_SCORE` | 3000 | 繁殖原料生产加分 |
| `AUTO_EVO_REPRODUCTION_COMPOUND_COST_WEAKENING_MODIFIER` | 0.2 | 繁殖成本除数弱化 |
| `DIFFERENCES_FOR_GENUS_SPLIT` | 1 | 器官种类差异 ≥ 该值即新属 |
| `AUTO_EVO_COLOR_CHANGE_MAX_STEP` | 0.5 | 颜色变化最大步长 |
| `ENGULF_SIZE_RATIO_REQ` | 1.5 | 吞噬所需 `baseHexSize >= chunk.Size*1.5` |
| `AUTO_EVO_ENGULF_PREDATION_SCORE` | 150 | 吞噬分系数 |
| `AUTO_EVO_TOXIN_PREDATION_SCORE` | 90,000 | 毒素工具原始分系数 |
| `AUTO_EVO_TOXIN_ENGULFMENT_DEFENSE_MODIFIER` | 0.007 | 毒素抗吞噬防御折算 |
| `AUTO_EVO_SLIME_JET_SCORE` / `AUTO_EVO_MUCOCYST_SCORE` | 30 / 40 | 粘液喷射 / 粘液囊分 |
| `AUTO_EVO_PULL_CILIA_MODIFIER` | 0.8 | 拉拽纤毛修正 |
| `AUTO_EVO_ENGULF_LUCKY_CATCH_PROBABILITY` | 0.1 | 意外捕捉概率基数 |
| `AUTO_EVO_PREDATION_DEFENSE_SCORE_MODIFIER` | 0.5 | 猎物反击防御修正 |

### 9.3 物种能量、繁殖与体型

| 常量 | 值 | 含义 |
|---|---:|---|
| `BASE_MOVEMENT_ATP_COST` | 1.0 | 每 hex 基础移动 ATP |
| `ATP_COST_FOR_OSMOREGULATION` | 1.0 | 每 hex 渗透调节 ATP（× 膜因子 × 耐受修正） |
| `BASE_MOVEMENT_FORCE` | 900 | 基础推力 |
| `BASE_MOVEMENT_PER_HEX` | 130 | 2..40 hex 每 hex 额外推力 |
| `BASE_MOVEMENT_EXTRA_HEX_START/END` | 2 / 40 | 额外推力区间 |
| `EUKARYOTIC_MOVEMENT_FORCE_MULTIPLIER` | 2.5 | 真核推力倍率 |
| `FLAGELLA_ENERGY_COST` / `ACTOMYOSIN_ENERGY_COST` / `AXON_ENERGY_COST` / `CILIA_ENERGY_COST` | 6 / 12 / 12 / 2 | 运动器官 ATP 耗 |
| `MEMBRANE_RIGIDITY_BASE_MOBILITY_MODIFIER` | 0.1 | 刚性对膜运动因子的扣减 |
| `INITIAL_COMPOUND_TIME` | 40 | 初始化合物按消耗量 ×40 配给 |
| `FULL_INITIAL_GLUCOSE_SMALL_SIZE_LIMIT` | 3 | 小型细菌给满葡萄糖的器官数阈值 |
| `BACTERIA_CELL_SCALE` | 0.5 | 细菌 BaseHexSize 缩放 |
| `MICROBE_POPULATION_MULTIPLIER` | 1e12 | 显示人口缩放 |
| `MICROBE_REPRODUCTION_COST_BASE_AMMONIA/PHOSPHATES` | 16 / 16 | 基础繁殖成本 |
| `MULTICELLULAR_BASE_REPRODUCTION_COST_MULTIPLIER` | 1.6 | 多细胞基础繁殖成本倍率 |
| `MULTICELLULAR_BASE_REPRODUCTION_COST_MULTIPLIER_PER_CELL` | 0.08 | 每细胞额外倍率 |
| `ORGANISM_SIZE_PENALTY_FREE_HEXES` / `_PER_HEX` / `_EXPONENTIAL_SCALE` / `_MIN_MULTIPLIER` | 50 / 0.0003 / 1500 / 0.01 | 体型惩罚公式参数 |
| `CELL_SPECIALIZATION_STRENGTH_MULTIPLIER` / `_NUCLEUS_MULTIPLIER` / `_FULL_AT` | 0.5 / 2.0 / 10 | 特化（Simpson）参数 |
| `CELL_ADJACENCY_SPECIALIZATION_BONUS` | 0.05 | 多细胞相邻特化加成 |
| `SPECIALIZATION_REQUIRED_FOR_MACROSCOPIC` | 0.4 | 宏观化门槛（平均特化） |
| `BRAIN_POWER_REQUIRED_FOR_AWARE` / `_AWAKENING` | 0.5 / 5 | 宏观物种脑力阈值 |

### 9.4 世界 / 模拟 / 阶段

| 常量 | 值 | 含义 |
|---|---:|---|
| `INITIAL_SPECIES_POPULATION` | 100 | 起始 Patch 初始人口 |
| `CREATURE_DEATH_POPULATION_LOSS` | -30 | 每次死亡人口变化 |
| `CREATURE_REPRODUCE_POPULATION_GAIN` | 50 | 每次繁殖人口变化 |
| `CREATURE_REPRODUCE_SEXUAL_POPULATION_GAIN` | 150 | 有性繁殖变化 |
| `EDITOR_TIME_JUMP_MILLION_YEARS` | 50 | 每次进编辑器推进 50 百万年 |
| `SIMULATION_MAX_DELTA_TIME` | 0.2s | 逻辑单步最大 delta |
| `DEFAULT_DAY_LENGTH` | 180s | 默认一昼夜实时秒数 |
| `PATCH_HISTORY_RANGE` | 10 | 每 Patch 快照历史上限 |
| `PATCH_GENERATION_MAX_RETRIES` | 100 | 区域坐标最大重试 |
| `PATCH_GENERATION_CHANCE_BANANA_BIOME` | 0.03 | 彩蛋香蕉群系概率 |
| `TOLERANCE_PERFECT_THRESHOLD_TEMPERATURE` / `MAX_SURVIVABLE_TEMP_DIFF` | 2 / 40 | 温度完美带 / 最大可存活差 |
| `TOLERANCE_PERFECT_THRESHOLD_PRESSURE` / `MAX_SURVIVABLE_PRESSURE_DIFF` | 350000 / 4000000 | 压力阈值 |
| `TOLERANCE_PERFECT_TEMPERATURE_SCORE` / `_PRESSURE_SCORE` | 0.1 / 0.1 | 完美适应额外分 |
| `TOLERANCE_TEMPERATURE_SPEED_MODIFIER_MIN` | 0.8 | 温度不足时过程速度下限 |

### 9.5 难度预设（`simulation_parameters/common/difficulty_presets.json`）

| 预设 | `AIMutationMultiplier` | `PlayerAutoEvoStrength` | `CompoundDensity` | `SizeCostMultiplier` | `PlayerSpeciesAIPopulationStrength` | `EnergyCostMultiplier` |
|---|---:|---:|---:|---:|---:|---:|
| very_easy | 0.8 | 0.7 | 1.5 | 0.3 | 0.05 | 0.7 |
| easy | 0.9 | 0.7 | 1.5 | 0.5 | 0.1 | 0.9 |
| normal | 1.0 | 0.8 | 1.0 | 1.0 | 0.2 | 1.0 |
| hard | 1.5 | 0.9 | 0.7 | 1.25 | 0.5 | 1.1 |

---


## 10. 可迁移到自研 WorldBox-like 的自动生态 / 物种演化算法

> 以下为 `[归纳]`/`[推断]` 的工程蓝图，不是 Thrive 源码直述；目标是把 Thrive 的"离线生态求解"改造成适合 2D 像素/方格 WorldBox-like 的轻量版本。迁移原则：**保留结构与约束，替换载体（hex→tile，器官→trait/建筑，Miche→生态位树，Patch→地块/生物群系，MP→演化点）**。

### 10.1 概念映射

| Thrive 概念 | Thrive 实现 | 自研 WorldBox-like 对应物 | 备注 |
|---|---|---|---|
| Patch | `Patch`（生物群系+物种账本） | `Tile/Region`（一格或一块地形） | 可把相邻同群系 tile 合并成生态块以降低算量 |
| Species | `Species` + `MicrobeSpecies` 器官布局 | `Species`：名称、类型、trait 向量、行为、人口、领地 | 不需要 hex 器官；trait 可以是 0–100 的浮点 |
| Organelle | 器官（成本、Processes、Hexes） | 基因/器官标签（如"光合""巨齿""甲壳""毒素"）或建筑模板 | 器官的"组合→特化"可映射为 trait 专精加成 |
| Compound / Process | 化合物与过程（输入→输出） | 资源类别（食物、木、矿、肉）与产出链 | 不必模拟 15 种化合物；保留 3–6 种资源即可 |
| Miche | 每 Patch 的压力树 | 每地块的"生态位树"：每个叶=一个食物源/适应位 | 树可固定模板，动态开关分支 |
| SelectionPressure | 18 个压力及权重/突变 | 可配置的「适应度因子」：食物获取、耐候、避敌、捕食、繁殖、维持 | 用 JSON/数据表定义，支持 mod |
| MP | 100 × 难度倍率 | 演化点（每代/每回合预算） | 可调为 1–10 个点数 |
| MutationStrategy | 13 种策略（加/删/改器官、改行为、改耐受） | 突变算子：调整 trait 权重、获得/失去标签、改习性 | 用数据表列可用算子与代价 |
| MigrateSpecies | 随机选邻地试插只读 Miche | 种群扩散到相邻 tile，按容量与适应度决定 | 2D 邻接 4/8 方向 |
| ExternalEffect | 玩家死亡/繁殖的人口修正 | 玩家神力/战争/灾害/建造对种群的修正 | 双账本：表现人口 + 模拟人口 |
| `PlayerAutoEvoStrength` | 难度系数 0.7–0.9 | 玩家影响系数（神明干预力度） | 世界规则可配置 |
| TimedWorldOperations | 16 个长期效果 | 气候/季节/灾变/资源再生等 tick 效果 | 每 N 回合或每代执行一次 |
| `AutoEvoRun` | 后台任务异步跑 | 每回合的轻量 deterministic 计算（可主线程） | WorldBox-like 可多世界并行，单世界回合制更简单 |

### 10.2 推荐分层

```
[世界种子] → 环境层（地块状态/气候/资源再生）
                │（每 N tick 或每代）
                ▼
[生态位层] 每地块 BuildMiche：由环境与在场物种生成"食物源叶 + 捕食叶 + 耐受/维持门槛"
                │
                ▼
[物种层] 现有物种在每地块的适应度/能量 → 新人口；灭绝判定；人口账本写回
                │
                ▼
[遗传层] 对高压力物种做"定向突变"（MP 预算 → 生成候选 → 剪枝 → topK+随机保留 → 提交）
                │
                ▼
[扩散层] 相邻地块试插（只读 Miche dry-run）→ 迁移人口
                │
                ▼
[外部效果层] 玩家/事件造成的人口修正合并 → 钳制（玩家影响系数）→ 下一轮输入
                │
                ▼
[表现层] 仅把人口/物种/领地同步给实体（单位、建筑、地格贴图）；可延迟 1 回合
```

### 10.3 核心算法伪代码（简化版）

**(A) 每个地块的生态位树（固定骨架 + 环境开关）**

```
function buildMiche(patch):
    root = Node(Root, weight=1)
    chain = root → MetabolicStability(10) → AvoidPredation(1) → EnergyConsumption(0.4)
                 → EnvironmentalTolerance(3) → Reproduction(0.03) → Reproduction2(0.03)
    # 食物叶：按地块资源动态挂载
    for each foodResource r with amount>0:
        chain.addChild(FoodSource(r, weight=w[r], energy=energyPerUnit(r)))
    # 捕食叶：仅当地块有 >=2 个可捕食物种时挂
    if countPredatable(patch) > 1:
        predRoot = Node(PredatorRoot, weight=2)
        for prey in predatable(patch):
            predRoot.addChild(PredationEffectiveness(prey, weight=8))
        chain.addChild(predRoot)
    return root
```

要点：**硬门槛链在前（不满足直接淘汰），可分配能量的叶在后**；权重决定"有限能量的分配倾向"；捕食叶依赖"有猎物"才出现；食物叶由地块资源驱动，资源空了树就收缩——这就是 Thrive 的 `GenerateMiche` 的最小可迁移版。

**(B) 物种插入与相对适应度（对应 `Miche.InsertSpecies`）**

```
function insertSpecies(node, species, pathScores, dry):
    score = node.pressure.score(species, patch)
    if score <= 0: return false                       # 硬约束剪枝
    if node is empty leaf:
        if !dry: node.occupant = species
        return true
    for old in node.subtreeOccupants():
        delta = weightedCompared(score, node.pressure.score(old, patch))  # 见下
        newScores[old] = (pathScores[old] or 0) + delta
    if node is leaf and node.occupant != null:
        if newScores[node.occupant] > 0:
            if !dry: node.occupant = species
            return true
        return false
    for child in node.children:
        if insertSpecies(child, species, newScores, dry): any = true
    return any

function weightedCompared(newS, oldS, weight):
    if newS <= 0: return -1
    if oldS == 0: return weight
    if newS > oldS: return (newS / oldS) * weight
    if oldS > newS: return -(oldS / newS) * weight
    return 0
```

自研简化：`weight` 也可是"绝对分差"而非比值，避免极端大分数；但保留"**路径累加 + 叶 >0 才替换**"和"**任何一层为 0 整支剪掉**"两条原则。

**(C) 能量→人口（对应 `MichePopulation`）**

```
function simulatePatch(patch, speciesInPatch):
    miche = patch.miche
    for each species: energy[s] = 0
    for each leaf in miche.leaves():
        path = rootPath(leaf)
        totalScore = 0; leafScore[s] = 0
        for s in speciesInPatch:
            pathScore = 0
            for node in path:
                raw = node.pressure.score(s, patch)
                if raw <= 0: pathScore = 0; break
                occ = node.pressure.score(leaf.occupant, patch)
                x = (occ <= 0) ? 2 * node.weight : (raw / occ * node.weight)
                if strictNicheCompetition: x = x * x
                pathScore += x
            leafScore[s] = pathScore; totalScore += pathScore
        if totalScore <= 0: continue
        E = leaf.energy(patch)            # 叶的总可分配能量（食物/猎物）
        for s: energy[s] += E * leafScore[s] / totalScore
    for s in speciesInPatch:
        cost = stationaryCost(s) + movementCost(s) * activity(s) / 100
        pop = floor(energy[s] / cost)
        if not isOccupantAnywhere(s) and not playerSpecies(s): pop = 0
        if pop < MIN_VIABLE: pop = 0
        patch.nextPopulation[s] = pop
```

要点：**能量按"物种在该叶的相对得分占比"分配**，不是按物种绝对适应度；`strictNicheCompetition` 的平方是一种"赢家更通吃"的开关，可在自研里作为难度/生态位宽度参数。

**(D) 定向突变（对应 `ModifyExistingSpecies`）**

```
function mutateSpecies(species, patch, budget=100):
    candidates = []
    stack = [rootNode...leafNode]  # 沿压力树逐层生成，每层只保留"相对分不劣于父代"的变体
    for each pressure in path:
        variants = candidates ∪ {species}
        for strategy in pressure.mutations:
            for round in 0..(strategy.repeatable ? 3 : 1):
                new = []
                for (v, mp) in variants:
                    if pressure.isThreshold and pressure.score(v) >= 1: continue
                    for cand in strategy.apply(v, mp):
                        if survivesAllPressures(cand, pressureStack): new.add(cand)
                variants = mergeAndPrune(variants, new, maxVariants=25,
                                         topK=mutationsPerSpecies, randomFill=true)
                if new.empty: break
    # 仅叶压力处产出最终候选
    for cand in topK(leafVariants, mutationsPerSpecies):
        if estimatedPopulation(cand, patch) > MIN_VIABLE:
            finalize(cand)  # 命名/颜色/缓存
            possibleMutations.add({parent: species, cand, type: leaf.occupiedByParent ? SPLIT : FILL_NICHE})
```

自研简化建议：**不需要真"沿树递归"**，可以只对"当前所在叶的路径"生成候选；每个压力给出 1–3 个"定向突变算子"；MP 预算可以简化为"每代 1–3 次免费改善"。

**(E) 种群登记与物种形成（对应 `RegisterNewSpecies`）**

```
for extinct in oldSpecies not in any miche occupant:
    best = highest-population possibleMutation with parent == extinct
    if best none: continue
    if sameType(best, extinct): applyInPlace(extinct, best); generation++
    else: createNewSpecies(best, inheritPopulationFrom=extinct)
for rest in possibleMutations:
    createNewSpecies(...)  # 分裂新种
```

要点：**"原种最佳变体就地继承 ID"**可避免每轮改名换姓的物种爆炸；只有"同一父种产生多个变体"或"跨类型"才建新种。自研中可改为"当变体与父代差异超过阈值才建新种"。

**(F) 扩散与外部效果**

```
for s in species (not player):
    source = shuffled patches containing s (pop >= 50)
    for target in shuffled adjacent(empty first, then non-empty):
        if attempts exhausted: break
        dry = tryInsert(readonlyMiche(target), s)   # 不改对方树
        if dry: move = random(0.1..0.4) * pop; record migration
```

外部效果合并：

```
effects = collect playerDeaths, kills, births, godPower
for each (species, patch):
    pop = currentSimPop
    for e in effects[species,patch]:
        newPop = pop * e.coefficient + e.constant; change = newPop - pop; pop = newPop
        e.coefficient = 1; e.constant = clamp(change, ...)
nextRun.addExternalEffects(effects)
```

### 10.4 瘦身建议（与 Thrive 的取舍）

| 维度 | Thrive 做法 | WorldBox-like 建议 | 理由 |
|---|---|---|---|
| 基因载体 | 六边形器官布局（几何、朝向、吞噬、特化） | 连续 trait 向量 + 标签 | 2D 方块无几何器官；trait 更易平衡与数据驱动 |
| 压力数量 | 18 个压力 + 18 种叶 | 5–8 个核心压力（食物、耐候、避敌、捕食、繁殖、维持/领地） | 压力越多调参成本指数增长 |
| 树深度 | 7–8 层固定链 + 动态分支 | 3–5 层 | 人工世界不需要逐细胞代谢精度 |
| 能量模型 | 每叶能量 + 个体成本 + 自供给迭代求解 | 每叶能量 ÷ 简化成本；无自供给 | SelfSupplySolver 的迭代求解对网格自研过重 |
| 突变 | MP 预算 + 多策略 + 递归剪枝 | 每代 1–3 个定向候选 + 阈值判定 | 保持"定向改善 + 随机探索"即可 |
| 迁移 | 只读树 dry-run + 随机比例 | 邻接地块容量与适应度阈值 | 2D 地图可用邻居扩散替代 Delaunay 图 |
| 长期环境 | 16 个世界效果（光合/火山/硫/海雪…） | 2–4 个：资源再生、灾害、气候漂移 | 世界细节靠玩家交互而非全局物质循环 |
| 确定性 | Auto-Evo 默认随机种子 | 固定 `worldSeed` + 每步派生（domain, patchId, speciesId） | 自研更应保证可复现/可调试 |
| 表现同步 | 双账本 + 丢弃 gameplayPopulations | 单账本 + 区域实体上限 + 延迟同步 | 避免种群数字与实体数量打架 |

### 10.5 与 WorldBox-like 现有机制的接入点（[推断]）

- **文明/种族**：把 `Species` 的"生命阶段"与"文明阶段"分开：生物阶段用 Miche+人口；种族进入文明后，生态压力退化为"背景修正"（如粮食产量、宜居度），不再跑突变。
- **玩家神力**：任何改变种族数量/土地/灾害的神力都写 `ExternalEffect`（constant/coefficient），在下一生态 tick 合并并按 `playerInfluenceStrength` 钳制——与 Thrive 的 `PlayerAutoEvoStrength` 同构。
- **战争/捕食**：可把"物种食性"映射为 trait（草食/肉食/杂食），捕食压力叶按"可捕食物种人口 × 体型因子"给能量；战争类事件不走生态树，直接写人口修正与领地。
- **多世界/多地图**：Auto-Evo 运行是纯数据计算（不依赖 ECS），可把"每回合生态求解"放到线程池或离线生成；参考 Thrive `TaskExecutor` 的"给 Auto-Evo 留 1 线程"策略，或直接做回合制主线程批处理。

---


## 11. 证据化避坑清单

> 每条格式：**现象/风险** → 证据锚点 → 触发条件/后果 → 建议。前 6 条对自研移植最关键；其余为 Thrive 特有实现坑。

1. **Auto-Evo 默认不可复现（随机种子 + 未设种子的 RNG）**
   - 证据：`AutoEvoRun.cs:52-55` 默认 `new XoShiRo256starstar().Next64()`；`:57-60` 注释"显式种子也不保证整个 Auto-Evo 结果确定"；`CalculatePopulation.cs:67-69` 直接 `new XoShiRo256starstar()`（TODO：allow passing in a random seed）；`MichePopulation.cs:29` 生成 `random`，`211` 行 `_ = random;` 实际未使用；`WorldSeed.Domain.NitrogenControl` 全仓无引用。
   - 后果：同世界种子重玩/回归测试会得到不同 AI 物种；若依赖存档复现，需同时保存 run 种子/模态或重放结果。自研若承诺"同种子同演化"，必须把 `(worldSeed, domain, patchId, speciesId, tick)` 派生到每一次随机调用，并审计所有 `new Random()`/`new XoShiRo*()`。
2. **`ReproductionCompoundPressure` 的块循环疑似写错累加对象**
   - 证据：`ReproductionCompoundPressure.cs:194-197`：能吞噬块时写的是 `score *= 1 + opportunismFraction * AUTO_EVO_MAX_OPPORTUNISM_BONUS;`（修改的是外层总 `score`，而邻近的块分是局部 `chunkScore`）；同类压力 `ChunkCompoundPressure.cs:265-269` 写的是 `score *= ...`（该处 `score` 是块分，语义正确）。
   - 后果：多块时机会主义加成会叠加到"整化合物总分"上，而不是各块独立；机会主义高的物种在富含块的 Patch 得额外放大。自研移植时不要盲抄；若照抄需先写测试固定预期。
   - 另：`ReproductionCompoundPressure.cs:130` 用 `MAX_SPECIES_ACTIVITY` 归一化 `Opportunism`，而 `CompoundCloudPressure.cs:157` 用 `MAX_SPECIES_OPPORTUNISM`；当前两常量都是 400 所以无差异，一旦调参就会隐性偏差。
3. **`Miche.GetHashCode` 把可变 `Occupant` 纳入哈希**
   - 证据：`Miche.cs:357-373`（370 行 TODO）；`ModifyExistingSpecies.cs:224-226` 注释"Keep leaf references in a list because Occupant participates in Miche's hash code"，并在改动前抓取 `(Leaf, Occupant)` 快照（`347-359`）以便被拒突变恢复。
   - 后果：把 Miche 放进 `Dictionary`/`HashSet` 后再改 `Occupant` 会导致查不到/重复。自研若需要以树节点为键，必须用稳定 ID 或不可变键。
4. **`SimulationCache` 缓存键是手工拼哈希，存在碰撞与"忘设缓存号"坑**
   - 证据：`SimulationCache.cs:147-177`：`GetPressureScore` 在 `USE_HASHED_SCORE_KEYS` 下 `key = (ulong)(uint)pressure.GetHashCode() << 32 | (uint)GetSpeciesCacheKey(species); key *= prime; key += patch.ID; key *= prime`；`2306-2344`：`GetSpeciesCacheKey` 优先用 `AutoEvoAttemptCache`，为 0 时用 `RuntimeHelpers.GetHashCode + Epithet` 并在 `<40000` 打印 `"Got a low hash"`；`GetProcessMaximumSpeed` 的 key 拼接在 `534-552`，作者注释（`542-545`）承认 "These slightly overlap ... hopefully this doesn't lead to collisions"。
   - 后果：碰撞会让两个不同物种/压力读到对方缓存分数（"just a process or two running at the wrong speed"）；`AutoEvoAttemptCache` 未分配（0）时回退路径可能冲突。自研应使用结构化 key（record struct / 值元组）而非 `ulong` 哈希拼装，或至少保存完整 key 做二次校验。
   - 追加：`SimulationCache` 显式**非线程安全**；`GenerateMiche` 共享同一实例且 `CanRunConcurrently=false`（`GenerateMiche.cs:10-11`、`33`），`ModifyExistingSpecies` 每 Patch 新实例（`AutoEvoRun.cs:474-478`）。别把共享缓存传给并发步骤。
5. **`AutoEvoAttemptCache` 生命周期：候选突变体必须在打分前 `OnAttemptedInAutoEvo(true)`；`ApplyMutation` 故意不复制缓存号**
   - 证据：`ModifyExistingSpecies.cs:551-561`（DEBUG 下检查 `AutoEvoAttemptCache == 0` 抛异常）；`Species.cs:228-247`（`refreshCache=true` 才换号）；`Species.cs:301-329` 注释"very important to not copy AutoEvoAttemptCache as that will mess up a future auto-evo run"。
   - 后果：若克隆物种后忘调 `OnAttemptedInAutoEvo(true)`，缓存里会混用旧物种的分数（或直接 DEBUG 抛错）；若误把缓存号复制回原种，则下一次运行缓存键冲突。自研里给每个突变体分配唯一 `version/id` 或在分数里带基因哈希，而不是依赖手工生命周期。
6. **并发只读树与可写树必须严格分流；`CalculatePopulation` 会改树**
   - 证据：`Miche.cs:213-217` 只读树禁止非 dry 插入；`MichePopulation.cs:244-245` 注释 "Note that this modifies the miche tree while simulating"；`CalculatePopulation.cs:10-14` 注释其不能与其它步骤并发；`AutoEvoRun.cs:470-472` 并发约定。`MigrateSpecies` 只做 `dry:true` 只读插入（`MigrateSpecies.cs:135-142`）。
   - 后果：任何"顺手在读步骤里插入替换种"的设计都会破坏并发；`EditorAutoEvoRun` 通过 `ReplacedSpecies` 让 `CalculatePopulation` 修改树来体现玩家编辑，因此预测运行也不敢并发。自研若要多线程，建议把"只读快照树"彻底不可变化（copy-on-write），不要让读路径有写副作用。
7. **`ModifyExistingSpecies` 的 `OnEdited()` 与多细胞布局重复计算很贵；大物种会拖慢**
   - 证据：`ModifyExistingSpecies.cs:274-300`：多细胞突变体先 `RestoreGameplayCellsForAutoEvo`，估算人口后 `OnEdited()`，再 `RepositionCellTypesToOrigin` + `UpdateGameplayLayoutForAutoEvo`，作者注释"duplicates the work, but for now is required"；`436-440` 对 `GameplayCells.Count > AUTO_EVO_CUTOFF_CELL_COUNT(25)` 跳过突变；`FinalApply` 才调 `OnEdited`（`289`），`MutationTest` 只 `UpdateInitialCompounds`（`234`）。
   - 后果：多细胞物种越多/越大，Auto-Evo 越慢且内存分配多。自研应避免在"候选评估阶段"做表现布局的重算；把"布局/贴图生成"推迟到物种真正提交之后。
8. **`OnAttemptedInAutoEvo(updateInitialCompounds:false)` 会清空 `InitialCompounds`，`FinalApply` 前必须补 `UpdateInitialCompounds()`**
   - 证据：`Species.cs:222-234`；`ModifyExistingSpecies.cs:230-244` 对每个进入结果树的候选显式 `UpdateInitialCompounds()` 并 DEBUG 检查非空；`RegisterNewSpecies.cs:78-95` 把突变体作为新种时要求初始化合物完整。
   - 后果：漏调会触发 DEBUG 异常，或在正式版中产生"出生零化合物"的物种。`InitialCompoundsFinalizationTests` 专门覆盖。
9. **`MichePopulation` 对"不在任何叶上的物种"清零，但玩家物种与宏观物种例外**
   - 证据：`MichePopulation.cs:408-413`（非细胞物种直接保留原人口）；`:418-437`（`!isOccupantSomewhere && !currentSpecies.PlayerSpecies → newPopulation=0`；`<5` 清零）；`RegisterNewSpecies.cs:54-55` 跳过玩家灭绝；`AutoEvoRun.cs:516-551` 玩家钳制步在结果人口 ≤0 时跳过（注释：不撤销最小可存活人口钳制）；`EditorBase.cs:922` `EnsureIsNotExtinct` 保住玩家。
   - 后果：玩家物种即使生态位全丢也可能保留人口/被编辑器保底；宏观物种人口不受 Auto-Evo 影响。自研要做"玩家/文明不可灭绝"时可在 ApplyBasePopulations 之前做保底，但别让它污染 AI 生态位。
10. **`MichePopulation.Simulate` 的 `random` 实际未用，但参数仍传入；多步 `StepsLeft` 有读回语义**
    - 证据：`MichePopulation.cs:15-48`、`207-234`（`_ = random;`）；`SimulationConfiguration.cs:11-18`（`steps` 默认 1）；`CopyInitialPopulationsToResults`（`88-189`）每轮从 `results.NewPopulationInPatches` 读上一轮结果并叠加迁移/ensure；`RunSimulationStep` 只模拟 `GetPopulationInPatch(s, patch) > 0` 的物种（`191-202`）。
    - 后果：若手滑把 `StepsLeft` 设 >1，人口会在同一轮里被"再模拟"多次（树/迁移/ensure 也被重复应用），与预期"多轮生态"不同；当前无随机探索，`random` 占位留给未来。
11. **`CalculatePopulation` 与只读树/替换种：`ReplacedSpecies` 会把替换种直接插入树**
    - 证据：`MichePopulation.cs:250-262`；`SameSettings` 校验 `15-19`；`EditorAutoEvoRun.cs:40-60` 用 replacements + `EnsurePatchesHaveSpecies`（一个 Patch 只能 ensure 一个物种，`SimulationConfiguration.cs:58-63` 是 `Dictionary<Patch, Species>`）。
    - 后果：预测/替换时树会被修改；如果同时还想跑迁移 dry-run，必须用只读树；多目标 Patch 的 ensure 能力缺失，需要扩展数据结构。
12. **`ExternalEffect` 合并顺序与未归一化异常**
    - 证据：`AutoEvoRun.cs:336-379` 按 `ExternalEffects` 顺序链式跟踪 `adjustedPopulations`，把每条折成 `Coefficient=1, Constant=delta`（`int` 上限 clamp）；`:772-787` 若 `Coefficient != 1` 抛异常；`MakeSummaryOfExternalEffects`（`415-442`）假设已先调 `CalculateAndApplyFinalExternalEffectSizes`。
    - 后果：在 `ApplyAllResults` 前没有调 `CalculateAndApplyFinalExternalEffectSizes` 会抛；多条效果对同一 `(species,patch)` 的顺序会影响结果（尤其系数≠1 时）。`EditorBase.OnEditorReady` 明确先算外部效果再做 summary（`EditorBase.cs:913-936`）。自研建议把外部效果设计成"纯常量增量"（不要系数）以消除顺序依赖，或总是按时间排序后合并。
13. **`Patch.gameplayPopulations` 在每次 `ApplyResults` 后整体丢弃**
    - 证据：`RunResults.cs:507` `world.Map.DiscardGameplayPopulations()`；`Patch.cs:25-33`、`:120-124`（`SpeciesInPatch` vs `gameplayPopulations`）；`RunResults.cs:1585-1619` `ApplyBasePopulations` 写模拟账本。
    - 后果：任何持有 `gameplayPopulations` 引用/计数的系统在 Auto-Evo 应用后会读到空；下一帧必须从 `SpeciesInPatch` 重新生成表现实体。这就是"双账本"最容易踩的刷新时序坑。
14. **`GameWorld` 的旧存档升级与 `OxygenateWorld` 使用未设种子的 RNG**
    - 证据：`GameWorld.cs:326-344`：版本 `<2` 时 `new XoShiRo256starstar()`（无种子）给 `runoff_event`/`upwelling_event`/`current_dilution_event`/`patch_events_manager` 分配随机流；版本 `<3` 时再以 `last:false` 插入 `ammonia_production`；`GameProperties.cs:420-444` `OxygenateWorld` 用 `new XoShiRo256starstar()` 随机表层氧 0.3–0.4、深层 0.05–0.15（`437`）。
    - 后果：旧存档升级后的世界事件序列不可复现；自研若做存档迁移，应把随机流状态一并迁移或派生确定性子种子。
15. **`EditorAutoEvoPrediction.Stop()` 在主线程忙等**
    - 证据：`EditorAutoEvoPrediction.cs:43-48`：`while (!CancelPreviousAutoEvoPrediction()) Thread.Sleep(1);`；更新间隔 `AUTO_EVO_PREDICTION_UPDATE_INTERVAL=0.95`（`Constants.cs:1679`），初始计时 `5`（`15`）；每次启动新预测前若旧预测未完成即取消并阻塞。
    - 后果：若预测任务正好在长计算中，编辑器主线程会以 1ms 自旋等待取消生效，造成卡顿；自研不要把"取消等待"写成主线程 `Sleep` 轮询，改用信号量/完成回调/协程。
16. **`TimedWorldOperations.RegisterEffect(last=false)` 的隐式插入位置**
    - 证据：`TimedWorldOperations.cs:80-92`：`last=false` 时 `effects.Insert(effects.Count - 2, effect)`；`GameWorld.cs:84` 注释 `PatchEventsManager HAS to be the last one`（指 patch 事件中）；但之后还有 5 个全局效果注册在它后面（`sulfide_consumption`…`reduce_glucose`，`:100-107`）。
    - 后果：注册顺序就是执行顺序；若把 `PatchEventsManager` 挪到后面/用 `last=false` 插入，事件温度/光照会与化合物扩散/消耗顺序错位。自研请给效果声明显式 `order` 字段并校验依赖（如"事件管理器必须在所有 patch event 之后、在扩散之前"）。
17. **Miche 树形/阈值/权重硬编码**
    - 证据：`GenerateMiche.cs:186-188`（太阳 `Ambient >= 0.25f`，TODO 应动态）、`:204-207`（温度 `> 60` 且 `HasTemperature`，TODO "60 here should be a constant"）、`:239`（捕食权重 `8.0f`）、`:252`（`supportedSpeciesCount > 1`）；`AutoEvoGlobalCache.cs:48-109`（全部权重）；`Constants.cs:1562-1690`。
    - 后果：平衡调整/新压力需要改 C# 并重编译；mod 不能扩展生态树。自研建议把树配置与压力权重放入数据文件，并给节点加 `enabledWhen` 表达式。
18. **`ChunkCompoundPressure` 的能量与"可访问性"不一致（作者自认）**
    - 证据：`ChunkCompoundPressure.cs:138-147` 注释："This logic doesn't match with the rest of auto-evo (which doesn't account for accessibility). TODO: extend this approach or find another nerf."；`GetEnergy` 用 `pow(amount, 0.01) * density * 9e7`，而 `Score` 里的收集效率另算。
    - 后果：大块在能量账本与得分模型里权重不一致；自研应让"能量总量"和"单位时间可采集速率"用同一套公式，避免玩家看到"大块很多但人口不涨"的困惑。
19. **捕食评分对"形状/朝向/行为"的强依赖与常量耦合**
    - 证据：`SimulationCache.cs:1625-1630`（转向修正 `min(1, 1.5 - speed*1.45)`，注释说编辑器显示约 300 以下无差异）、`1633-1634`（粘液喷射速度 `score/(hexSize*11)`）、`1966-1975`（意外捕捉与猎物 opportunity/focus 惩罚）、`1696-1722`（综合乘数）；`CalculateAngleMultiplier`（约 `2290-2303`，角度余弦 `<0.75` 即 0）。
    - 后果：小的器官朝向改变会带来非直观的捕食分跳变；自研若做简化捕食，应只保留 2–3 个可解释因子（速度差、攻防比、体型/引擎加成），并做数值回归表。
20. **`SimulationCache` 多处留有"实测不缓存更快"的注释，缓存不是越多越好**
    - 证据：`SimulationCache.cs:421-423`（`GetCompoundConversionScoreForSpecies`：缓存 3925ms/14.7 亿次 vs 无缓存 2284ms/12.9 亿次）、`:459-461`（`GetCompoundGeneratedFrom`：2408ms vs 1257ms）、`:714-715`（`:710-718` 一带，作者称 microbe 下不缓存更快 2192ms vs 762ms）、`:783-785`（`GetChemoreceptorChunkScore`：3977ms vs 916ms）、`:980-983`（`GetEnvironmentalTolerances`：1692ms vs 132ms），以及 `:21-23` 对"整个 Auto-Evo 任务缓存是否值得"的怀疑。代码里保留 `cached` 局部变量但实际直接计算。
    - 后果/启示：小函数的字典查表+哈希成本可能高于重算；自研不要"见函数就缓存"，先 profile 再决定，尤其对高频纯函数优先查表数组/结构体 key 而非 `Dictionary<ulong,...>`。
21. **`Miche.InsertSpecies` 的"缺占用者分数"分支只打印、不插入**
    - 证据：`Miche.cs:277-294`（`newScores` 里找不到 `Occupant` 时 `GD.PrintErr("Score missing in miche for occupant ...")`，随后继续子节点遍历；叶没有子节点，最终返回 false）。
    - 后果：树/集合不同步时会静默丢插入并刷错误日志；自研应把这种不一致当异常或加断言，避免生态位悄悄空掉。
22. **`MacroscopicSpecies` 与 Miche 不兼容；扩展新物种类型要改 6+ 处**
    - 证据：`Miche.cs:219-224` 顶层类型检查；`GenerateMiche.cs:86-87`、`232-234`；`MichePopulation.cs:311-321`、`408-413`；各压力 `Score` 的 `is not MicrobeSpecies and not MulticellularSpecies` 抛错（如 `EnergyConsumptionPressure.cs:68-71`）；`MacroscopicSpecies.GetPredationTargetSizeFactor` 抛 `NotImplementedException`（`MacroscopicSpecies.cs:238-241`）；`MacroscopicSpecies.WriteToArchive` 抛 `NotImplementedException`（`127-130`）。
    - 后果：新增物种类型时若漏改一处就会在运行期抛异常或得到错误人口。自研应让"生态位计算"依赖接口（如 `IEcologySpecies`），而不是具体类型 `is` 判断。
23. **`TaskExecutor.RunTasks` 对任务列表/首任务有严格契约**
    - 证据：`TaskExecutor.cs:184-219` 文档与实现：`tasks` 必须 `List`、条目互不重复且未启动；第 0 个在调用线程直接跑，其余入队；`runExtraTasksOnCallingThread=true` 会阻塞到队列清空（`FullSpeed` 的 1000 个任务正是这样跑，见 `AutoEvoRun.cs:673-695`）。
    - 后果：重复条目/已启动任务会抛/重复执行；调用线程被占用（UI 线程若直接调会卡）。自研的并行批次 API 应明确"谁执行第一个任务"和"是否等待队列"。
24. **世界效果用"每效果独立随机流"，注册顺序决定种子分配**
    - 证据：`GameWorld.cs:70-98`：`random = new XoShiRo256starstar(WorldSeed.Derive(seed, WorldEvents))`，按注册顺序对每个效果 `random.Next64()`；`:81` 注释"root only allocates seeds in registration order; each effect owns its runtime random stream"。
    - 后果：插入/调整一个新效果会改变其后所有效果的随机子种子 → 同种子世界的事件序列整体变化。自研若要兼容旧存档/旧种子，应按"效果名哈希"而非顺序分配子种子。
25. **测试/回归的定位（正面对照）**
    - 证据：`test/auto_evo.tests/` 16 个 `[TestSuite][RequireGodotRuntime]` 套件共 5330 行：`MichePopulationTests`（能量/人口/无叶/玩家/宏观兼容）、`ChunkCompoundPressureTests`、`EngulfThresholdConsistencyTests`（`1.5` 吞噬阈值与实时一致）、`InitialCompoundsFinalizationTests`、`MacroscopicSpeciesCompatibilityTests`、`RandomOrganelleRemovalTests`/`RandomOrganelleSelectionTests`（无分配抽样）、`RegisterNewSpeciesTests`、`RejectedMutationRecoveryTests`、`SimulationCachePredationScoreTests`/`...PredationToolsRawScoresTests`/`...ProcessSpeedTests`/`...SelfSupplyTests`/`...PredationRoleTests`、`AutoEvoRunCompletionTests`、`SimulationCacheTestFixtures`。
    - 启示：自研至少应给"相对分/插树/人口换算/人口最低阈值/突变剪枝恢复/外部效果合并/缓存 key"写纯函数级测试。

---


## 12. 未验证项、局限与证据索引

### 12.1 未验证 / 未读全的内容

- **未构建、未运行、未实测**：所有耗时/性能类结论均来自源码注释（作者标注的计时）或静态推算，未独立基准测试；`MicrobeWorldSimulation.generated.cs` 的时间槽数量按源码计数（主线程 20 槽、后台 16 槽、40 次 `SignalAndWait`），未实际运行验证屏障行为。
- **部分文件只做分段/符号级阅读，未逐行**：`SimulationCache.cs`（2572 行，未逐系数抄录 `CalculateToxinScores`、`TryCollectPredatorPredationData`、`TryGetPredatorCapabilities` 等细节）、`RunResults.cs`（1954 行，未逐行读 `MakeGraphicalSummary`、部分存档/时间线 helper）、`ProcessSystem.cs`（1616 行，未逐个过程结算细节；只读 `ComputeEnergyBalanceSimple`/`CalculateProcessMaximumSpeed`/`RunProcess`/`Update` 关键段）、`GameWorld.cs`（部分 700-860 与存档片段）、`PatchMapGenerator.BuildPatchesInRegion` 的完整分支、`world_effects/*` 除光合/氮控制外的具体公式、`patch_events/*` 的事件概率与持续时间参数、`AutoEvoExploringTool.cs` 全部 UI 逻辑。
- **未验证的推断**：`SimulationCache` 若干"不缓存更快"注释在 MulticellularSpecies 下是否同样成立（作者在 `GetCompoundConversionScoreForSpecies` 注释说未测多细胞；`GetEnvironmentalTolerances` 注释也说多细胞未知）；`ReproductionCompoundPressure.cs:196` 是否被上游测试/设计刻意接受（未找到对应测试或注释）；`MichePopulation` 的 `random` 未用是否为临时占位（仅见 `_ = random;` 与 TODO 风格注释，未见 issue 链接）。
- **未展开的跨模块**：`GameWorld` 存档序列化与版本迁移的完整兼容矩阵；`ThriveArchive` 的 `IArchivable` 实现细节；`ModLoader` 对 `simulation_parameters` 的覆盖机制；`EditorAutoEvoPrediction` 的 UI 面板刷新频率与线程回调细节。
- **环境/版本**：仓库为工作树快照（2026-12-17），无 git 历史对照；无法确认上述"疑似 bug/遗留"是否已在其他分支修复。

### 12.2 证据索引（本专项最关键锚点）

| 主题 | 锚点 |
|---|---|
| Auto-Evo 入口 / 状态机 | `src/auto-evo/AutoEvo.cs:8-18`；`AutoEvoRun.cs:52-70, 72-89, 220-230, 232-276, 557-618, 630-636, 643-723` |
| 步骤队列 / 并发 | `AutoEvoRun.cs:449-503`；`IRunStep.cs`；`GenerateMiche.cs:31-41`；`CalculatePopulation.cs:10-14, 37` |
| RunResults 应用顺序 | `RunResults.cs:458-508, 1527-1619, 677-742` |
| 外部效果 | `GameWorld.cs:642-674, 712-719, 208-215`；`AutoEvoRun.cs:336-379, 393-403, 772-809`；`ExternalEffect.cs` |
| 种子 / 随机 | `WorldSeed.cs`；`AutoEvoRun.cs:52-70`；`CalculatePopulation.cs:67-69`；`MichePopulation.cs:29, 211` |
| Miche 插入 / 相对分 | `Miche.cs:213-309`；`SelectionPressure.cs:50-73` |
| Miche 建树与权重 | `GenerateMiche.cs:43-73, 95-256`；`AutoEvoGlobalCache.cs:48-109` |
| 压力公式 | `selection_pressure/*.cs`（各 `Score`/`GetEnergy` 行号见 §2.4-2.5） |
| 捕食管线 | `SimulationCache.cs:1227-1335, 1502-1722, 1804-1979` |
| 人口模拟 | `MichePopulation.cs:15-48, 71-83, 207-234, 289-447`；`SimulationConfiguration.cs:9-80` |
| 迁移 / 新种 | `MigrateSpecies.cs:41-156`；`RegisterNewSpecies.cs:31-137`；`RunResults.cs:50-61, 264-312, 786-797` |
| 突变 | `ModifyExistingSpecies.cs:82-117, 126-345, 361-434, 486-669, 671-700, 735-801`；`mutation_strategy/*.cs`；`CommonMutationFunctions.cs:120-176, 204-276, 402-437, 475-570`；`MutationLogicFunctions.cs:14-144` |
| 物种 / 能量 | `Species.cs:228-248, 301-329, 537-559`；`MicrobeSpecies.cs:80-143, 261-365, 398-492, 576-588`；`MulticellularSpecies.cs:507-620, 825-929, 1293-1351`；`CellBodyPlanInternalCalculations.cs:327-369` |
| 耐受 / 特化 / 速度 | `MicrobeEnvironmentalToleranceCalculations.cs:382-465, 484-702`；`MicrobeInternalCalculations.cs:304-345, 374-408, 1067-1109` |
| 过程 / 自供给 | `ProcessSystem.cs:33-38, 255-311, 630, 710-857, 1021-1026, 1085-1222, 1282-1288, 1412-1616`；`SelfSupplySolver.cs:34-42, 113-235, 435-472` |
| 环境 / 生成 | `DayNightCycle.cs:57-58, 78-82, 141-202`；`BiomeConditions.cs:49-136, 207-228`；`PatchMapGenerator.cs:12-229, 466-498, 971-1037`；`Patch.cs:25-135, 551-575, 812-832` |
| 世界效果 | `GameWorld.cs:70-116`；`TimedWorldOperations.cs:46-92`；`world_effects/PhotosynthesisProductionEffect.cs:53-145`；`world_effects/NitrogenControlEffect.cs:62-103` |
| 编辑器 / 预测 | `EditorBase.cs:734-747, 896-966, 1029-1031, 1175-1186`；`EditorAutoEvoRun.cs:7-68`；`EditorAutoEvoPrediction.cs:9-130` |
| ECS / 线程 / 物理 | `ThriveWorld.cs:19-56`；`WorldSimulation.cs:183-326, 358-393`；`MicrobeWorldSimulation.cs:419-446`；`MicrobeWorldSimulation.generated.cs:11, 第 16-190 行后台槽`；`TaskExecutor.cs:60-76, 123-166, 197-306`；`WorldSimulationWithPhysics.cs:55-62, 129-158, 206-280` |
| 数据驱动 | `SimulationParameters.cs:109-226`；`simulation_parameters/common/auto-evo_parameters.json`；`difficulty_presets.json`；`microbe_stage/*.json` |
| 测试 | `test/auto_evo.tests/*.cs`（16 套件，5330 行） |

### 12.3 一句话结论

Thrive 的 Auto-Evo 是一套**可解释、可并行、近似化**的生态演化求解器：以每 Patch 的 Miche 压力树定义生态位，以"相对适应度 + 有限能量分配"求人口，以"MP 预算 + 定向突变 + 相对分剪枝"求演化，以"迁移/分裂/外部效果双账本"衔接孢子到文明的跨阶段世界；其工程价值不在单个公式，而在**把生态规则映射成可缓存、可测试、可并行的纯数据计算**，并用 `CommandBuffer`/屏障/生成时间表把实时 ECS 模拟与离线生态推演分开。移植到 WorldBox-like 时，建议保留"硬门槛链 + 有限能量分配 + 定向突变剪枝 + 延迟命令/外部效果"四根梁，大幅简化物种载体与资源/压力数量，并把所有随机与权重数据化、种子化。

