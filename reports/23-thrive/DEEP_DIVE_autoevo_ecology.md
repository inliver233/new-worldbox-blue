# Thrive 专项深挖：Auto-Evo 自动生态、物种演化与微生物模拟

> 定位：本文件是 `reports/23-thrive/REPORT.md` 的独立专项补充文档（不改动主报告），面向自研 WorldBox-like 世界模拟的"自动生态 / 物种演化"子系统做源码级深挖。
> 源码基线：`repos/23-thrive/`（2026-12-17 工作树）。文中源码路径均相对 `repos/23-thrive/`；`[推断]`/`[归纳]` 标出非源码直述的判断；未构建、未运行、未实测，凡性能数字若来自代码注释均标明"作者注释"。
> 与主报告的关系：主报告 §5/§6.2 给出 Auto-Evo 的鸟瞰与索引；本文件不复述鸟瞰，而是逐文件拆解**状态机、算法、公式、参数、缓存键、随机性审计、ECS/数据驱动边界、可迁移模式与避坑证据**。全文拆分为本文件（§0–§6）与 `DEEP_DIVE_autoevo_ecology_part2.md`（§7–§12）。

---

## 0. 范围、方法与模块规模

### 0.1 本专项精读的核心文件

| 文件 | 行数 | 阅读方式 | 覆盖内容 |
|---|---:|---|---|
| `src/auto-evo/AutoEvoRun.cs` | 810 | 全文 | 运行生命周期、状态机、并发、外部效果、结果应用 |
| `src/auto-evo/AutoEvo.cs` | 19 | 全文 | 入口工厂 |
| `src/auto-evo/Miche.cs` | 407 | 全文 | 生态位树节点、插入算法、锁与只读、哈希 |
| `src/auto-evo/selection_pressure/SelectionPressure.cs` | 107 | 全文 | 压力基类、相对分 `WeightedComparedScores` |
| `src/auto-evo/AutoEvoGlobalCache.cs` | 110 | 全文 | 所有压力实例与权重表 |
| `src/auto-evo/steps/GenerateMiche.cs` | 257 | 全文 | 每 Patch 动态建树 |
| `src/auto-evo/simulation/MichePopulation.cs` | 461 | 全文 | 能量→人口模拟、个体成本、灭绝判定 |
| `src/auto-evo/steps/ModifyExistingSpecies.cs` | 802 | 全文 | 突变生成、递归、剪枝、四阶段提交 |
| `src/auto-evo/simulation/SimulationCache.cs` | 2572 | 分段 + 全量符号扫描 | 缓存键、能量平衡、捕食评分管线、工具分 |
| `src/auto-evo/RunResults.cs` | 1954 | 分段 + 全量符号扫描 | 结果容器、应用顺序、迁移/分裂、时间线、汇总 |
| `src/auto-evo/mutations/CommonMutationFunctions.cs` | 750 | 全文 | 器官放置算法、岛屿附着、抽样 |
| `src/auto-evo/mutations/MutationLogicFunctions.cs` | 194 | 全文 | 命名/着色/属级分裂 |
| `src/auto-evo/steps/MigrateSpecies.cs` / `RegisterNewSpecies.cs` / `CalculatePopulation.cs` / `RemoveInvalidMigrations.cs` / `LambdaStep.cs` | 157 / 138 / 73 / 27 / 31 | 全文 | 迁移、新种登记、人口步、清理、一次性步骤 |
| `src/auto-evo/selection_pressure/*.cs` | 18 个文件 | 全文（逐文件通读） | 全部选择压力公式与突变列表 |
| `src/auto-evo/mutation_strategy/*.cs` | 13 个文件 | 全文/分段 | 全部突变策略 |
| `src/general/Species.cs` | 566 | 全文 | 物种基类、缓存号、世代、复制语义 |
| `src/microbe_stage/MicrobeSpecies.cs` | 约 600 | 全文 | 细胞物种字段、初始化合物、繁殖成本、多细胞化 |
| `src/multicellular_stage/MulticellularSpecies.cs` | 约 480 | 分段 | 多细胞物种、体型惩罚、捕食目标因子 |
| `src/macroscopic_stage/MacroscopicSpecies.cs` | 约 300 | 分段 | 宏观物种、脑力/肌肉、元球布局 |
| `src/general/GameWorld.cs` | 1253 | 分段 1–720 / 880–1253 | 世界聚合根、外部效果、阶段推进、存档钩子 |
| `src/general/WorldGenerationSettings.cs` | 变量 | 全文 | 世界种子、难度、Auto-Evo 配置 |">
| `src/microbe_stage/systems/ProcessSystem.cs` | 1616 | 分段 | 代谢过程系统、能量平衡、实时 RunProcess |
| `src/microbe_stage/SelfSupplySolver.cs` | 777 | 全文 | 自供给迭代求解（#4646） |
| `src/microbe_stage/Patch.cs` / `PatchMap.cs` / `PatchMapGenerator.cs` | 约 700 / 约 500 / 约 700 | 全文/分段 | 生态块、地图、程序化生成 |
| `src/general/TimedWorldOperations.cs` + `world_effects/*.cs` + `patch_events/*.cs` | 约 180 + 16 个效果 | 全文 | 长期世界效果与周期事件 |
| `src/general/DayNightCycle.cs` | 约 90 | 全文 | 昼夜光照曲线 |
| `src/general/base_stage/WorldSimulation.cs` | 约 600 | 分段 | Arch 世界双时钟、命令缓冲 |
| `src/microbe_stage/MicrobeWorldSimulation.cs` + `.generated.cs` | 约 500 + 生成 | 分段/头 | 微生物模拟时间表、系统并行 |
| `src/engine/TaskExecutor.cs` | 约 320 | 全文 | 并行任务执行器 |
| `src/engine/ThriveWorld.cs` | 约 80 | 全文 | Arch World 配置 |
| `simulation_parameters/SimulationParameters.cs` + JSON | 约 300 + 多份 | 分段 | 数据驱动加载 |
| `src/general/utils/WorldSeed.cs` | 约 70 | 全文 | 确定性种子派生 |
| `src/general/base_stage/EditorBase.cs`、`src/auto-evo/EditorAutoEvoRun.cs`、`src/microbe_stage/editor/EditorAutoEvoPrediction.cs` | 约 1200 / 68 / 约 300 | 分段/全文 | 编辑器与 Auto-Evo 衔接、预测 |
| `test/auto_evo.tests/` | 16 个 `.cs`，5330 行 | 列表 + 样本 | 测试覆盖边界 |

### 0.2 规模 [归纳]

- `src/auto-evo/` 下 C# 文件 73 个；其中 18 个选择压力文件、13 个突变策略文件，其余为步骤、结果、模拟缓存与配置。
- 典型一次 Auto-Evo 运行的复杂度由三部分主导：每 Patch 一次 `GenerateMiche`（建树，不可并发）、每 Patch 一次 `ModifyExistingSpecies`（最重，`TotalSteps=4+物种数`）、每细胞物种一次 `MigrateSpecies`（只读树试插）。`CalculatePopulation`、`RegisterNewSpecies`、玩家钳制步与 `RemoveInvalidMigrations` 为顺序步骤。
- 结论先行：Thrive 的 Auto-Evo 是"**离线近似求解器**"——把生态压缩成每 Patch 一棵"适应度+生态位"打分树（Miche），用能量预算换算人口，用"压力定向采样→缓存打分→剪枝提交"近似演化。它不追求与局内微观物理逐帧一致，而追求可并行、可解释、可在数秒到数十秒内跑完一局的生态推演。

### 0.3 方法

- 核心结论均以 `路径:行号` 锚定；公式在源码含注释时优先引注释，否则按代码直译（`[直译]`）。
- 对"是否被使用/是否有 bug/性能建议"类判断，用全仓库 grep 交叉验证引用点，并标注 `[归纳]`/`[推断]`。
- 不重复主报告已有叙述；凡主报告已列出的目录，本文件只给行号与增量细节。

---

## 1. Auto-Evo 架构

### 1.1 入口与对象关系

调用入口是静态工厂 `AutoEvo.CreateRun(GameWorld, AutoEvoGlobalCache)`（`src/auto-evo/AutoEvo.cs:8-18`）：`new AutoEvoRun(world, globalCache)`；若设置 `Settings.Instance.RunAutoEvoDuringGamePlay` 为真则在返回前 `result.Start()`（即在后台立即开跑）。`AutoEvoRun` 有两个构造器（`src/auto-evo/AutoEvoRun.cs:49-70`）：`(world, globalCache)` 委托给 `(world, globalCache, new XoShiRo256starstar().Next64())`——**默认随机种子**；带显式 `long seed` 的构造器只固定变异与迁移的随机流（注释 57-60 明确"这不能让整个 Auto-Evo 结果确定"）。构造器 `Parameters = new RunParameters(world)`（`RunParameters.cs` 仅含 `World` 字段），`Configuration = world.WorldSettings.AutoEvoConfiguration`，`GlobalCache = globalCache`，`runSeed = seed`。

参与对象：

| 对象 | 位置 | 角色 |
|---|---|---|
| `GameWorld` | `src/general/GameWorld.cs` | 聚合根：`Map`（PatchMap）、`worldSpecies`（按 ID 的物种字典）、`PlayerSpecies`、`WorldSettings`、`TimedEffects`（TimedWorldOperations）、`GenerationHistory`、`CurrentExternalEffects`（转发当前 `autoEvo.ExternalEffects`）、`TotalPassedTime`、`autoEvo`（当前 `AutoEvoRun`）与 `CreateRunIfMissing`/`IsAutoEvoFinished`/`GetAutoEvoRun`/`FinishAutoEvoRunAtFullSpeed`/`ResetAutoEvoRun` 等方法 |
| `PatchMap` / `Patch` | `src/microbe_stage/PatchMap.cs`、`Patch.cs` | 生态块图、每块的环境条件与"模拟人口账本"`SpeciesInPatch` |
| `AutoEvoRun` | `src/auto-evo/AutoEvoRun.cs` | 一次运行的调度器与结果提交者 |
| `IRunStep`（`TotalSteps`/`CanRunConcurrently`/`RunStep`） | `src/auto-evo/IRunStep.cs:24-52` | 队列步骤接口；注释列出会修改 Miche 树的步骤：`GenerateMiche`、`ModifyExistingSpecies`、`CalculatePopulation`（仅有替换种时）、`RegisterNewSpecies`；`RunStep(results)` 返回 true 表示该步完成、可出队 |
| `Miche` | `src/auto-evo/Miche.cs` | 每个 Patch 的生态位树（根） |
| `SelectionPressure` | `src/auto-evo/selection_pressure/` | 树节点的打分规则与"可能突变"列表 |
| `AutoEvoGlobalCache` | `src/auto-evo/AutoEvoGlobalCache.cs` | 所有压力对象实例与权重（每次 `UpdateGameData` 重建） |
| `SimulationCache` | `src/auto-evo/simulation/SimulationCache.cs` | 单次运行内的能量平衡/过程速度/捕食分缓存，避免重复计算 |
| `RunResults` | `src/auto-evo/RunResults.cs` | 并发收集每物种每 Patch 的结果、汇总、应用到世界 |
| `WorldSeed` | `src/general/utils/WorldSeed.cs` | 确定性种子派生（xxHash64） |
| `TaskExecutor` | `src/engine/TaskExecutor.cs` | 并行任务池；Auto-Evo 通过它跑并发步骤 |

### 1.2 状态机与步进

`RunStage` 枚举为 `GatheringInfo`、`Stepping`、`Ended`（`AutoEvoRun.cs:72-89`）。关键字段（`AutoEvoRun.cs:17-47`、`96-205`）：`results`（`RunResults`，private readonly）、`runSteps`（`Queue<IRunStep>`）、`concurrentStepTasks`（`List<Task>`）、`runSeed`、`state`、`started`、`running`、`finished`、`completionCommitted`、`aborted`、`totalSteps`（初始 -1）、`completeSteps`；公开属性 `Running`、`Finished`、`Aborted`、`RunDuration`、`PeakMemoryUsage`、`CompletionFraction`、`CompleteSteps`、`WasSuccessful`、`FullSpeed`、`TrackMemoryInfo`、`Status`、`Results`（未 Finished 访问抛异常，Aborted 时返回 null）。外部效果列表 `ExternalEffects`（`94`）。

- `Start()`（`AutoEvoRun.cs:220-230`）：若 `started || completionCommitted` 直接返回；否则 `started = true; Running = true; TaskExecutor.Instance.AddTask(new Task(Run))`，由线程池跑 `Run()`。
- `Step()`（`AutoEvoRun.cs:643-723`，返回 bool=是否结束）：`GatheringInfo` 分支调用 `GatherInfo(runSteps, runSeed)`，设 `totalSteps = runSteps.Sum(s => s.TotalSteps) + 2`，`completeSteps++`，切到 `Stepping`，返回 false。
  - `Stepping` 分支：若队列空则 `state = Ended`；否则若 `FullSpeed`：`maxTasksAtOnce = 1000`（`673`），从队首连续出队 `CanRunConcurrently` 的步骤（每个包成 `new Task(() => RunSingleStepToCompletion(step))`），再 `TaskExecutor.Instance.RunTasks(concurrentStepTasks, true)`（调用线程也参与消费队列）；若没有可并发步骤则退回 `NormalRunPartOfNextStep()`（`689`）；`finally` 清空任务列表（`697-701`）。非 `FullSpeed` 时直接 `NormalRunPartOfNextStep()`。
  - `Ended` 分支：`completeSteps++`，返回 true。
- `NormalRunPartOfNextStep()`（`725-731`）：对队首步骤执行 `RunSingleStep(runSteps.Peek(), results)`；返回 true（该步完成）则出队；`completeSteps++`。
- `RunSingleStep`（`558-582`）：调用 `step.RunStep(results)`；若 `Constants.AUTO_EVO_TRACK_STEP_TIME`（false）为真则计时，超过 `AUTO_EVO_SINGLE_STEP_WARNING_TIME(0.4s)` 打印慢步警告。`RunSingleStepToCompletion`（`733-748`）循环 `RunSingleStep` 直到 Aborted 或完成，并用 `Interlocked.Add` 一次累加步数。
- `OneStep()`（`232-276`，void）：手动步进接口——若 `Running || completionCommitted` 返回；置 `started/Running` 后调一次 `Step()`，异常则 `Aborted = true` 并打印；`complete || Aborted` 时 `PublishCompletion()`，否则 `Running = false`。当前仅 `AutoEvoExploringTool.cs:673` 调用。
- `Continue()`（`278-289`）：若 `Running || completionCommitted` 返回；置 `started/Running` 后 `TaskExecutor.Instance.AddTask(new Task(Run))`。
- `Run()`（`587-618`）：后台线程循环 `while (!Aborted && !complete) complete = Step();`；异常 → `Aborted = true` 并打印 "Auto-evo failed with an exception"；结束后 `RunDuration += timer.Elapsed` 并 `PublishCompletion()`（`630-636`：`completionCommitted = true; Running = false; Finished = true`）。
- 结束处理（`AutoEvoRun.cs:587-618`、`643-723`）：所有步骤完成后 `state = Ended`；`Finished` 由 `PublishCompletion()` 提交（`AutoEvoRun.cs:630-636`）。结果不是自动应用，而是由调用方（`EditorBase.OnEditorReady`，`EditorBase.cs:915`、`1179`）在完成回调里先调 `CalculateAndApplyFinalExternalEffectSizes()`，再调 `ApplyAllResults(playerCantGoExtinct)`（`AutoEvoRun.cs:319-329`）。`ApplyAllResults` 内部先 `results.ApplyResults(Parameters.World, false)`（跳过突变应用参数为 false 意味着会应用物种突变）再 `UpdateMap(playerCantGoExtinct)`（`AutoEvoRun.cs:750-770`：刷新全局时间段、全局人口、逐 Patch `RecordSnapshot(true)`、`RemoveExtinctSpecies(playerCantGoExtinct)`，并从世界移除灭绝物种）。
- `Abort()`（`AutoEvoRun.cs:291-294`）置 `aborted` 并取消；`RunTasks` 的任务里会检查 `Aborted` 提前退出（`AutoEvoRun.cs:680-684`）。
- 运行器自身由 `GameWorld`/阶段驱动：`Start()` 把 `new Task(Run)` 交给 `TaskExecutor.Instance.AddTask` 后台执行（`AutoEvoRun.cs:220-230`）；`GameWorld.IsAutoEvoFinished(autostart=true)` 在 `autoEvo` 存在但未运行且未完成时再次 `Start()`（`GameWorld.cs:584-596`），阶段在进入编辑器/加载界面时调用它。`OneStep()`（手动步进）当前只被研究工具 `AutoEvoExploringTool` 调用（`AutoEvoExploringTool.cs:673`），常规游玩不走逐帧 `OneStep`。

[归纳] 设计要点：**步骤级粒度而非"跑完整个模拟"**——`IRunStep.TotalSteps` 让 UI 能按 `CompleteSteps/CompletionFraction/Status` 显示进度（`AutoEvoRun.cs:128-185`），并发步骤与顺序步骤混排，且 `FullSpeed` 直接绕过步进预算一次并发最多 1000 个可并行步骤（编辑器进入时用来"跑完再进"）。

### 1.3 GatherInfo：步骤队列如何搭建

`GatherInfo()`（`AutoEvoRun.cs:449-503`）按固定顺序添加步骤：

1. `generateMicheCache = new SimulationCache(worldSettings)`（`AutoEvoRun.cs:458`）与每 Patch 的 `GenerateMiche(patch, generateMicheCache, GlobalCache)`（`AutoEvoRun.cs:460-468`）：所有 `GenerateMiche` 共享同一缓存，且 `CanRunConcurrently = false`（`GenerateMiche.cs:31-41` 说明共享缓存非线程安全）。
2. 每 Patch 一个 `ModifyExistingSpecies(patch, new SimulationCache(worldSettings), worldSettings, WorldSeed.Derive(seed, Domain.AutoEvoModifySpecies, patch.ID))`（`AutoEvoRun.cs:474-478`）：`TotalSteps = 4 + patch.SpeciesInPatch.Count`，`CanRunConcurrently = true`（`ModifyExistingSpecies.cs:82-117`）。
3. 每细胞物种一个 `MigrateSpecies(species, map, worldSettings, new SimulationCache(worldSettings), WorldSeed.Derive(seed, Domain.AutoEvoMigrateSpecies, species.ID))`（`AutoEvoRun.cs:480-487`）：仅 `MicrobeSpecies`/`MulticellularSpecies`；`CanRunConcurrently = true`；随机源为 `XoShiRo128starstar`（`MigrateSpecies.cs:26-35`）。
4. 顺序步骤（`AutoEvoRun.cs:494-502`）：
   - `new CalculatePopulation(autoEvoConfiguration, worldSettings, map, null, true)`（`replaceSpecies=null`、`collectEnergyInfo=true`，`CalculatePopulation.cs:25-33`）；
   - `new RegisterNewSpecies(Parameters.World, allSpecies)`（传 GameWorld 与旧物种全集，`RegisterNewSpecies.cs:22-26`）；
   - 玩家钳制 `LambdaStep`（`AddPlayerSpeciesPopulationChangeClampStep`，`AutoEvoRun.cs:516-551`）；
   - `new RemoveInvalidMigrations(allSpecies)`。

[归纳] 并发契约：`GenerateMiche` 串行（只读输入、写共享缓存）；`ModifyExistingSpecies` 每 Patch 独立缓存、可并发；`MigrateSpecies` 只读只拷贝的 Miche 树（`InsertSpecies(..., dry: true)`）可并发；`CalculatePopulation`/`RegisterNewSpecies`/`RemoveInvalidMigrations` 顺序执行，因为它们读写 `RunResults` 或世界物种集合。

### 1.4 结果容器 RunResults

字段（`RunResults.cs:33-61` 等）：

- `results: ConcurrentDictionary<Species, SpeciesResult>`（`RunResults.cs:33`）。
- `micheByPatch: Dictionary<Patch, Miche>`（可写树，部分存档以支持读档后查看食物链）与 `readonlyMicheByPatch: Dictionary<Patch, Miche>`（只读副本，不存档），见 `RunResults.cs:40-51`；`modifiedSpecies: List<PossibleSpecies>` 是运行期临时列表（不存档）。`results` 是 `ConcurrentDictionary<Species, SpeciesResult>`（`33`）。
- `NewSpeciesType`：`FillNiche`、`SplitDueToMutation`（`RunResults.cs:50-61`）。
- 物种结果：`SpeciesResult`（`RunResults.cs:1689-1838`），字段见表 §8。

关键方法：

- `AddNewMicheForPatch(patch, miche)`（`RunResults.cs:118-134`）：把 `miche` 加入 `micheByPatch` 并 `miche.Lock()`（锁住"加子节点"），再 `DeepCopy()` 一份并 `SetReadOnly()` 存入 `readonlyMicheByPatch`（供并发 dry 插入）。之后可写树允许改叶 `Occupant`，但树结构不可变。
- `AddMutationResultForSpecies(species, mutated, populationBoostInPatches)`（`RunResults.cs:136-157`）：设 `MutatedProperties = mutated`，把 `mutated.Generation` 设为 `species.Generation + 1`，并在 `NewPopulationInPatches[patch]` 上累加人口增量。
- `AddPopulationResultForSpecies` / `AddMigrationResultForSpecies`（`RunResults.cs:159-174`）。
- `AddNewSpecies(species, initialPopulation, addType, parentSpecies, inheritingPopulation)`（`RunResults.cs:264-312`）：登记新种；`inheritingPopulation=true` 时转移父种在相关 Patch 的迁移（`TransferMigrationsBetween`，`RunResults.cs:786-797`）。
- `NewSpeciesType.FillNiche`：新种填入空生态位，按本次能量结算给出初始人口；`SplitDueToMutation`：从父种分裂（`RunResults.cs:50-61` 和 `RegisterNewSpecies` 调用处）。
- 迁移与分裂的清理/合并：`RemoveMigrationsForSpecies`、`RemoveMigrationsToSpecies`、`RemoveMigrationsFromPatches`（`RunResults.cs:180-239`）、`RemoveInvalidMigrations` 步骤。
- `GetSpeciesPopulationsByPatch`（`RunResults.cs:677-742`）：把"已有源人口+迁移（`Math.Max(Math.Min(migration.Population, populationsFrom), 0)`，`RunResults.cs:723`）−迁出"折算为最终每 Patch 人口；分裂时把父种在 `SplitOffPatches` 的人口按比例/一次性转移（`ApplySpeciesSplit`，`RunResults.cs:1551-1583`）。
- `ApplyResults(world, skipMutations)`（`RunResults.cs:458-508`）：遍历 `results` 中每个 `(species, SpeciesResult)`，**逐物种**按序执行：
  1. 若 `NewlyCreated != null`：`world.RegisterAutoEvoCreatedSpeciesIfNotAlready(species)`（确保新种入库、拿到最终 ID；`462-466`）；
  2. 若 `!skipMutations && MutatedProperties != null`：`species.ApplyMutation(MutatedProperties)`，并 `species.Generation = MutatedProperties.Generation`（`468-472`；`ApplyAllResults` 传 `skipMutations=false`）；
  3. `ApplyBasePopulations`（`1585-1619`）：`NewlyCreated` 且非"被父种 split 转移"的新种用 `patch.AddSpecies(species, pop)`；其余（含既有种与 split-off 种）用 `patch.UpdateSpeciesSimulationPopulation(species, pop)` 写 `SpeciesInPatch`；
  4. `ApplyMigrations`（`1527-1549`）：按 `SpeciesMigration.From/To` 读 `GetSpeciesSimulationPopulation` 做加减并写回（目标可能需 `AddSpecies`）；
  5. `ApplySpeciesSplit`（`1551-1583`）：`SplitOff` 非空时，把 `SplitOffPatches` 中父种人口清零并把该人口转给 `SplitOff` 新种（`patch.AddSpecies(result.SplitOff, population)`）；
  6. 循环结束后 `world.Map.DiscardGameplayPopulations()`（`507`）：**把旧 Patch 的 `gameplayPopulations` 全部丢弃**，等下一模拟周期从 `SpeciesInPatch` 重建——这是"模拟账本→表现账本"的硬切换点。DEBUG 下还校验所有 Miche 占用者/结果物种的 ID 唯一且已注册（`479-505`）。
- `EnsureIsNotExtinct`（`RunResults.cs:411-456`）：玩家物种若在所有 Patch 的结果人口都≤0，人为保留 1 个（`EnsurePopulation`）——避免玩家因 Auto-Evo 灭绝；非玩家则允许灭绝。`LogResultsToTimeline`（`RunResults.cs:1374-1503`）按灭绝/新种/迁移/人口变化写入时间线；`MakeSummary`/`MakeGraphicalSummary`（`RunResults.cs:904-1185`）生成 UI 摘要与食物网展示。

### 1.5 ExternalEffect 双账本

Thrive 的 Patch 有两套人口：`gameplayPopulations`（局内实体/生成预算用）与 `SpeciesInPatch`（Auto-Evo 模拟账本）[`Patch.cs` 相关成员；主报告已述]。外部效果用来把"局内真实事件"反馈进 Auto-Evo 模拟：

- 记录入口：`GameWorld.AlterSpeciesPopulation(Species species, int constant, string description, Patch patch, bool immediate = false, float coefficient = 1)`（`GameWorld.cs:642-674`；便利重载 `AlterSpeciesPopulationInCurrentPatch`，`712-719`）。先校验 `constant==0 && coefficient==1` 直接返回、`coefficient<0` 抛错；若 `immediate`（注释/校验："只允许玩家物种死亡用"），调用 `species.ApplyImmediatePopulationChange(constant, coefficient, patch)` 立刻改表现账本；然后 `CreateRunIfMissing()` 并 `autoEvo.AddExternalPopulationEffect(species, constant, coefficient, description, patch, immediate)`（`AutoEvoRun.cs:393-403`）把 `new ExternalEffect(species, constant, coefficient, eventType, patch){ Immediate = markImmediate }` 加入当前 run 的 `ExternalEffects`（`GameWorld.CurrentExternalEffects` 就是 `autoEvo.ExternalEffects`，`GameWorld.cs:208-215`）。`ExternalEffect` 字段：`Species/Constant(int)/Coefficient(float)/EventType(string)/Patch/Immediate(bool)`（`src/auto-evo/ExternalEffect.cs`）。
- `ExternalEffect`（`src/auto-evo/ExternalEffect.cs`）：`Species`、`Patch`、`Reason`、`Coefficient`（float）与 `Constant`（int），表示 `newPop = pop * Coefficient + Constant`。
- 合并与折算：`AutoEvoRun.CalculateAndApplyFinalExternalEffectSizes()`（`AutoEvoRun.cs:336-379`）遍历 `ExternalEffects`，用 `adjustedPopulations` 记录链式调整后的当前人口：若该物种在本次运行无结果（`!results.SpeciesHasResults(effect.Species)`），设 `Coefficient = 1` 后跳过；否则 `newPopulation = (long)(population * effect.Coefficient) + effect.Constant`，`change = newPopulation - population`，按 int 上限截断（`int.MaxValue`），再把效果归一化为 `Coefficient = 1, Constant = change`，更新 `adjustedPopulations[(species, patch)]`。
- 应用：`AutoEvoRun.ApplyExternalEffects`（`AutoEvoRun.cs:772-809`）：若 `effect.Coefficient != 1` 抛异常（说明未归一化）；跳过"非玩家且无结果"的物种；用 `patch.GetSpeciesSimulationPopulation` 读当前模拟账本人口，写回 `AddPopulationResultForSpecies(current + Constant)`。
- 玩家钳制步 `AddPlayerSpeciesPopulationChangeClampStep`（`AutoEvoRun.cs:516-551`）：`results.AddPlayerSpeciesBlankResult` 后，对玩家物种每个 Patch 取 `result.NewPopulationInPatches[patch]` 与 `previousPopulation`（`patch.GetSpeciesSimulationPopulation(playerSpecies)`）之差 `change`，再 `change = (int)Math.Round(change * worldSettings.PlayerAutoEvoStrength)`（难度预设中 Normal=0.8、Hard=0.9、Easy/VeryEasy=0.7），写 `previous + change`。这就是"玩家在局内的行为对 Auto-Evo 预测的修正幅度"。
- 阶段/编辑器挂钩：`EditorBase.OnEditorReady` → `ElapseEditorEntryTime`（`OnTimePassed(1)`，`TotalPassedTime += 1 * 50 * 1e6` 年）→ `CalculateAndApplyFinalExternalEffectSizes` → `EnsureIsNotExtinct` → `RegisterNewSpeciesForSummary` → `StorePreviousPopulations` → `MakeSummaryOfExternalEffects` → `LogResultsToTimeline` → `ApplyAutoEvoResults`（`ApplyAllResults(FreeBuilding)` → `AddCurrentGenerationToHistory` → `ResetAutoEvoRun`），见 `EditorBase.cs:896-966`、`1175-1186` 与 `AutoEvoRun.cs:319-329`。

[归纳] 双账本+外部效果的实质：**回合制生态推演**与**实时局内表现**解耦。外部效果是一串"人口修正指令"，每轮 Auto-Evo 前合并为整数增量，再叠加到模拟账本上；`DiscardGameplayPopulations` 保证下一轮开局时表现账本从模拟账本重新派生，从而避免两本账漂移。

### 1.6 线程与 TaskExecutor

- `TaskExecutor`（`src/engine/TaskExecutor.cs`）：单例；`MinimumThreadCount = Settings.Instance.RunAutoEvoDuringGamePlay.Value ? 2 : 1`（`75`）、`MaximumThreadCount = CPUCount`（`76`）；`GetWantedThreadCount(hyperthreading, autoEvoDuringGameplay)`（`123-143`）按 CPU/超线程折算，若游戏中跑 Auto-Evo 则至少 2；`RunTasks(List<Task> tasks, bool runExtraTasksOnCallingThread = false, bool catchErrors = false)`（`197` 起）把任务列表排入执行器并等待：第 0 个任务在**调用线程**上同步执行，其余入队交给工作线程；`runExtraTasksOnCallingThread=true` 时调用线程持续消费队列直到全部完成（Auto-Evo `FullSpeed` 用）；调度失败/错误会传播或捕获（`catchErrors`）；`AddTask`（`172-178`）单任务入队并唤醒线程。Arch 的 `JobScheduler` 在构造器中按 `Math.Clamp(ParallelTasks - 2, 2, 4)` 配置（`60-68`）。
- 系统并行时间表见 §7.3；`MicrobeWorldSimulation.OnProcessFixedLogic` 中在 `settings.RunAutoEvoDuringGamePlay` 时 `availableThreads--`（为 Auto-Evo 留 1 线程，`MicrobeWorldSimulation.cs:419-446`），仅当 `availableThreads > TargetThreadCount(2) + 1` 时走多线程路径。
- 并发安全：`AutoEvoRun` 用 `TaskExecutor` 跑并发步骤、用 `RunResults` 的 `ConcurrentDictionary` 收集结果；`Miche` 通过 `Lock()`/`SetReadOnly()`/`DeepCopy()` 保证并发只读（`Miche.cs:311-355`）；`SimulationCache` 是普通 `Dictionary` + `CollectionsMarshal`，必须按 §1.3 的"共享缓存只给串行 GenerateMiche、每 Patch 独立缓存给并发 ModifyExistingSpecies"分配，不能跨线程共享（`GenerateMiche` 的 `CanRunConcurrently=false` 注释即为此，`GenerateMiche.cs:10-11`）。

### 1.7 随机数与种子审计

- `WorldSeed`（`src/general/utils/WorldSeed.cs`）：`Derive(long seed, Domain domain, long ownerId = 0)`，用 xxHash64 哈希 12 字节（种子 8 字节 LE + 枚举 4 字节 LE）或 20 字节（再加 ownerId 8 字节）；`Domain`：`WorldEvents = 1`、`NitrogenControl = 2`、`AutoEvoModifySpecies = 3`、`AutoEvoMigrateSpecies = 4`。
- `WorldEvents` 流由 `GameWorld` 派生并喂给 `TimedWorldOperations`/补丁事件；`NitrogenControl` 目前未被引用（全仓 grep 仅见枚举声明与 `WorldSeed.cs`）[归纳：历史遗留，氮控制效果改用自身随机调用]。
- 非确定性点清单（详见 §11）：
  1. `AutoEvoRun` 默认 `runSeed` 为 `new XoShiRo256starstar().Next64()`（`AutoEvoRun.cs:52-55`），即每轮随机；世界种子只锁定地图与 `WorldEvents`，不锁定 Auto-Evo——构造器注释（`AutoEvoRun.cs:57-60`）自认"显式种子也不能让整个 Auto-Evo 结果确定"。
  2. `CalculatePopulation` 内部 `new XoShiRo256starstar()` 未显式设种子（`CalculatePopulation.cs:67-69` 附近 TODO），虽然当前 `MichePopulation` 模拟路径几乎不消费随机（见下）。
  3. `MichePopulation.Simulate` 里创建了 `randomSource` 并派生 `random`，但 `SimulatePatchStep` 中写 `_ = random;`（`MichePopulation.cs:207-234`，211 行），即**实际未使用随机数**（作者用占位避免参数未使用警告；可能为将来随机扰动预留）。
  4. 各 `ModifyExistingSpecies`、`MigrateSpecies` 用上述派生种子；`GenerateMiche` 无随机。
  5. `GameWorld` 旧存档升级（v<2/v<3）与 `GameProperties.OxygenateWorld` 使用未设种子的 `XoShiRo256starstar` [归纳：老代码遗留]。
- 结论：想复现 Thrive 的某个生态结果，需要同时固定"地图种子 + 时间推进 + Auto-Evo 种子（外部注入）"；默认游玩下 Auto-Evo 结果是随机的（每次进入编辑器都不同）。

### 1.8 编辑器预测与探索工具

- `EditorAutoEvoRun`（`src/auto-evo/EditorAutoEvoRun.cs:7-68`）：继承 `AutoEvoRun`，在编辑器内由 `EditorAutoEvoPrediction` 创建（构造参数 `world, globalCache, originalEditedSpecies, modifiedProperties, editorTargetPatch`）。覆盖 `GatherInfo`：用 `replacements = { OriginalEditedSpecies → ModifiedProperties }` 建立 `generateMicheCache`（`SetSpeciesReplacements`），对所有 Patch 建 Miche；只跑一个 `CalculatePopulation(..., replacements, CollectEnergyInfo)` 步骤（`EditorTargetPatch != null` 时用 `EnsurePatchesHaveSpecies` 把修改后的物种"确保"在目标 Patch，初始人口至少 `AUTO_EVO_PREDICTION_MOVE_EMPTY_EXTRA_POPULATION=50`）；可选 `ApplyPlayerPopulationChangeClamp`（默认 true）走玩家钳制步；不跑 `ModifyExistingSpecies`/`MigrateSpecies`，所以预测只是"若玩家把当前改动带进下一轮，物种人口会怎样"。
- `EditorAutoEvoPrediction`（`src/microbe_stage/editor/EditorAutoEvoPrediction.cs:9-130`）：监听编辑器改动，`autoEvoPredictionDirty=true`；`_Process` 中当 `autoEvoPredictionStartTimer >= AUTO_EVO_PREDICTION_UPDATE_INTERVAL(0.95)`（初始计时 5s，`15`）时才启动；启动前若旧预测还在跑则 `CancelPreviousAutoEvoPrediction()`；`Stop()` 在主线程用 `while (!CancelPreviousAutoEvoPrediction()) Thread.Sleep(1);` 忙等（`43-48`）[详见 §11 性能坑]；结果通过回调 `UpdateAutoEvoPrediction`/`DisplayCompletedPrediction` 送到 `EditorAutoEvoPredictionPanel`。预测 `run.Start()` 后由后台线程跑，编辑器主线程不阻塞。
- `AutoEvoExploringTool`（研究用工具）：对 `selectedWorlds` 循环 `run.FullSpeed = true`、`run.TrackMemoryInfo = true`，并导出 CSV；主线程阻塞跑完后更新 UI。
- UI 侧查看 Miche：`PopupMicheViewer.cs` 显示每 Patch 树与各节点分数；`FoodChainDisplay.cs` 从 Miche 摘食物链。

### 1.9 端到端调用链（两条主线）

**A. 局内游玩 → 进入编辑器（Auto-Evo 提交）**

1. 局内死亡/繁殖：`MicrobeDeathSystem.cs:385-395` 对非玩家死亡调用 `AlterSpeciesPopulationInCurrentPatch(species, CREATURE_DEATH_POPULATION_LOSS=-30, "DEATH")`；玩家物种死亡按 `difficulty.PlayerSpeciesAIPopulationStrength` 缩放后同样调用（mortality 反馈到 Auto-Evo）。繁殖：`MicrobeReproductionSystem.cs:587-601` 非玩家每次分裂 `+CREATURE_REPRODUCE_POPULATION_GAIN(50)`；玩家物种的非玩家个体繁殖在 `PlayerSpeciesAIPopulationStrength > 0` 时按比例计入。多细胞/宏观阶段在 `CreatureStageBase` 子类中有类似的人口反馈。
2. 玩家进入编辑器：`EditorBase.InitEditor(fresh:true)`（`EditorBase.cs:707-747`）在 `SetupEditedSpecies()` 后若 `!IsAutoEvoFinished()` 则显示加载界面并 `FinishAutoEvoRunAtFullSpeed()`（把 `FullSpeed=true`，让后台 run 以全速继续）；加载完成后 `OnEditorReady` → `ElapseEditorEntryTime` → `GameWorld.OnTimePassed(1)` → `TimedEffects.OnTimePassed`（世界效果推进 50 百万年）→ 外部效果/摘要/时间线 → `ApplyAutoEvoResults`。
3. 编辑器就绪：`EditorBase.OnEditorReady`（§1.5 流程）→ `ApplyAutoEvoResults` → `ResetAutoEvoRun`。
4. 下一次运行准备：`GenerateMiche`→`ModifyExistingSpecies`→`MigrateSpecies`→`CalculatePopulation`→`RegisterNewSpecies`→玩家钳制→`RemoveInvalidMigrations`→`ApplyAllResults`。

**B. 局内 Population 实时变更 → 外部效果**

1. 任意系统调用 `world.AlterSpeciesPopulation(...)`，非 immediate 时 `CreateRunIfMissing()` 后把效果追加到当前 `autoEvo.ExternalEffects`（`world.CurrentExternalEffects`）。
2. 下次 `AutoEvoRun` 创建时，`AutoEvoRun` 构造器接收 `externalEffects`（从 `GameWorld.ExternalEffects` 传入并清空）[`AutoEvoRun.cs:52-70` 构造参数；`GameWorld.cs` 相关段]。
3. `CalculateAndApplyFinalExternalEffectSizes` → `ApplyExternalEffects` 合并入 `RunResults`，随后统一 `ApplyResults` 写入模拟账本与时间线。


---

## 2. 生态位树（Miche）与选择压力

### 2.1 节点结构与不变式

`Miche`（`src/auto-evo/Miche.cs`）字段（`Miche.cs:28-53` 附近）：

| 成员 | 类型 | 含义 |
|---|---|---|
| `Pressure` | `SelectionPressure` | 本节点要满足的选择压力；`Score<=0` 即整条分支剪掉 |
| `Children` | `List<Miche>` | 子节点；空即叶 |
| `Parent` | `Miche?` | 父节点，`AddChild` 时设置（`Miche.cs:180-189`） |
| `Occupant` | `Species?` | 仅叶节点有意义：占据该生态位的物种 |
| `locked` | `bool` | 调 `Lock()` 后禁止 `AddChild`（`Miche.cs:334-355`） |
| `Readonly` | `bool` | `SetReadOnly()` 后递归置只读；只读树不允许 `InsertSpecies(..., dry:false)` |

- `IsLeafNode()`：`Children.Count == 0`（`Miche.cs:97-100`）。
- `GetOccupants(HashSet)`（`Miche.cs:156-168`）：有 `Occupant` 就加它并返回；否则递归子节点。
- `BackTraversal(List)`（`Miche.cs:170-178`）：把自身插入 list 头部再递归父节点——返回从根到本节点的路径；叶能量分配时沿这条路径逐层取 `Pressure.Score`。
- `DeepCopy()`（`Miche.cs:311-329`）：只复制 `Pressure` 与叶 `Occupant`，不复制 `Parent`、不复制压力状态；每次 `RunResults.AddNewMicheForPatch` 都会深拷贝一份（`RunResults.cs:118-134`），因为 `GenerateMiche` 生成的树是"模板"，而 `ModifyExistingSpecies` 要往结果树里插突变体。
- `Lock()`/`SetReadOnly()` 与 `DeepCopy` 组合出两类树：**可写树**（`GetModifiableMicheForPatch`，供本 Patch 的 `ModifyExistingSpecies` 与后续顺序步骤使用）与**只读树**（`GetReadOnlyMicheForPatch`，供并发的 `MigrateSpecies` 做 dry 插入）。`InsertSpecies` 在 `Readonly && !dry` 时直接抛异常（`Miche.cs:216-217`）。
- `GetHashCode()`/`Equals`（`Miche.cs:357-373`）把 `Occupant` 等可变字段哈希进去，源码留有 TODO（`Miche.cs:370`）：`Occupant` 改变后哈希会变。因此 `ModifyExistingSpecies` 在测试突变前专门"先快照叶的 `(Leaf, Occupant)` 再改"，并在注释里强调"因为 `Occupant` 参与哈希，必须保留叶引用"（`ModifyExistingSpecies.cs:224-226`、`347-359`），且 `DeepCopy` 后不再用旧树做哈希集合。

### 2.2 每 Patch 动态建树（GenerateMiche）

`GenerateMiche.GenerateMicheTree`（`GenerateMiche.cs:43-73`）固定骨架如下（括号内为权重；权重表见 `AutoEvoGlobalCache.cs:48-109`）：

```
Root(1)
└─ MetabolicStability(10)
   └─ GeneralAvoidPredation(1)
      └─ EnergyConsumption(0.4)
         └─ EnvironmentalTolerance(3)
            ├─ Phosphate(0.03)
            │  └─ Ammonia(0.03)
            │     ├─ [Glucose] GlucoseConversionEfficiency(1.5) → GlucoseCloud(1.0)
            │     ├─ [Iron 块] IronConversionEfficiency(1.5) → SmallIronChunk(2.0) / BigIronChunk(2.0)
            │     ├─ [H2S/硫块] H2SConversionEfficiency(1.5) → MinorGlucoseConversionEfficiency(0.45)
            │     │                  → MaintainGlucose(1.5) → [云/块] H2SCloud(1.0) / Small|Medium|LargeSulfurChunk(2.0)
            │     ├─ [辐射块] RadiationConversionEfficiency(1.0) → RadioactiveChunk(1.0)
            │     ├─ [光照 Ambient≥0.25] SunlightConversionEfficiency(1.5) → MinorGlucoseConversionEfficiency(0.45)
            │     │                  → MaintainGlucose(1.5) → SunlightCompound(2.0)
            │     └─ [温度 Ambient>60 且 !LAWK] TemperatureConversionEfficiency(1.5) → MinorGlucoseConversionEfficiency(0.45)
            │                        → MaintainGlucose(1.5) → TemperatureSessility(1.0) → TemperatureCompound(2.0)
            ├─ [每个玩家正在内共生的宿主] EndosymbiosisPressure(1.0) → 叶
            └─ PredatorRoot(2.0)
               └─ [若本 Patch 细胞物种数>1] MinorGlucoseConversionEfficiency(0.45)
                  └─ [每猎物] PredationEffectiveness(prey, 8.0) → 叶
```

细节：

- 各化合物分支的**根**是"转化效率"压力（`CompoundConversionEfficiencyPressure`），保证只有能把该化合物转成 ATP/葡萄糖的物种才能进分支；云/块/环境复合压力才是给能量的叶（`GetEnergy` 非零者）。
- 建树时按 `patch.Biome` 检查：葡萄糖分支要求环境平均化合物里 `Glucose` 的 `Amount>0`（`GenerateMiche.cs:95-105`）；铁/硫/辐射分支要求对应 `Chunks` 的 `Density>0`（`107-129`、`131-167`、`169-182`）；光照分支要求 `Ambient >= 0.25`（`184-200`，注释 TODO：阈值应动态）；温度分支要求 `Ambient > 60` 且 `globalCache.HasTemperature = !worldSettings.LAWK`（`202-221`、`AutoEvoGlobalCache.cs:104`）。
- 捕食分支：`supportedSpeciesCount` 是本 Patch 中 `MicrobeSpecies`/`MulticellularSpecies` 的数量；只有 `>1` 才把 `predationGlucose` 挂到 `PredatorRoot` 下（`GenerateMiche.cs:223-256`）。每个猎物挂一个 `PredationEffectivenessPressure(targetSpecies, 8.0)`；若目标物种是玩家且正在内共生（`targetSpecies.Endosymbiosis.StartedEndosymbiosis` 非空），则在 `EnvironmentalTolerance` 节点下直接挂一个 `EndosymbiosisPressure(endosymbiont, targetSpecies, 1.0)`（`243-249`）——注意这允许内共生体物种通过"作为内共生体"获得生态位，而不是靠捕食。
- `PopulateMiche`（`GenerateMiche.cs:75-93`）：按 `patch.SpeciesInPatch.Keys` 逐个 `cache.ResolveSpecies`，非细胞物种跳过，逐个 `InsertSpecies(..., dry:false)` 填叶。空 Patch 直接返回空树。
- 因此**树形随环境与在场物种变化**：例如没有光照的海底没有 Sunlight 分支；没有捕食者与猎物的单物种 Patch 没有 Predation 分支；玩家内共生会动态多出一个叶。

### 2.3 插入算法（InsertSpecies）与相对分

`InsertSpecies(species, patch, scoresSoFar, cache, dry, workingMemory, depth)`（`Miche.cs:213-309`）是 Miche 的核心：把物种插到"它能赢过的所有叶"，返回是否插入至少一个叶（dry 模式只回答"能否插入"）。

逐行逻辑：

1. 顶层（`depth==0`）若 `species` 不是 `MicrobeSpecies`/`MulticellularSpecies` 抛 `ArgumentException`（`Miche.cs:219-224`）——这是 `MacroscopicSpecies` 与 Miche 不兼容的硬边界（测试见 `test/auto_evo.tests/MacroscopicSpeciesCompatibilityTests.cs`）。
2. `myScore = Pressure.Score(species, patch, cache)`；`myScore <= 0` 立即 `return false`（`Miche.cs:226-230`）——**硬约束剪枝**：只要任何一个祖先节点压力打分为 0/负，整条分支不可入。
3. 若当前就是空叶（`IsLeafNode() && Occupant == null`）：非 dry 则 `Occupant = species`，`return true`（`232-238`）。
4. 取当前深度的工作字典 `newScores = workingMemory.GetScoresAtDepth(depth)`；收集本子树所有现有占用者 `GetOccupants(workingMemory.WorkingHashSet)`（`240-243`）。
5. 对每个现有占用者 `currentSpecies`，计算"新物种相对旧物种的分差"：
   `added = Pressure.WeightedComparedScores(myScore, Pressure.Score(currentSpecies, patch, cache))`；
   首次调用（`scoresSoFar == null`）直接 `newScores[old] = added`；递归时 `newScores[old] = (scoresSoFar 里已有分数) + added`（`246-273`）。注意 `newScores` 是**新草稿**，每层重新加和，不污染父层的 `scoresSoFar`。
6. 若当前是叶且已有占用者：看 `newScores[Occupant]`，`>0` 则新物种胜出（非 dry 时替换 `Occupant`）返回 true；`<=0` 则不胜出（继续尝试子节点——但叶没有子节点，最终返回 false）。若字典里找不到占用者分数则打印错误（`Miche.cs:277-294`，TODO 承认这是已知问题）。
7. 对每个子节点递归 `child.InsertSpecies(..., newScores, dry, workingMemory, depth+1)`；`dry` 时任一成功立即返回 true；否则遍历全部子节点，只要有一个插入即返回 true（`296-308`）。

`WeightedComparedScores(newScore, oldScore)`（`SelectionPressure.cs:50-73`）：

| 条件 | 返回值 |
|---|---|
| `newScore <= 0` | `-1`（硬失败） |
| `oldScore == 0` 且 `newScore > 0` | `Weight` |
| `newScore > oldScore` | `newScore / oldScore * Weight` |
| `oldScore > newScore`（均>0） | `-(oldScore / newScore) * Weight` |
| 相等 | `0` |

[直译] 相对分是**乘法比值 + 符号**：超过旧物种给正分、不及给负分，权重是幅度系数；`new<=0` 直接 -1 保证整条路径被剪。`scoresSoFar` 把整条根→叶路径的相对分累加，只有总和 `>0` 才替换叶占用者。`Miche.cs` 的注释明确 `WeightedComparedScores` 不能被 `MichePopulation` 直接复用，因为"负数会破坏一切"（`MichePopulation.cs:360-361`）。

### 2.4 全部选择压力（18 个文件）

`src/auto-evo/selection_pressure/` 下共 18 个 `.cs`（含基类与两个非活跃类）。权重与实例化见 `AutoEvoGlobalCache.cs:48-109`。下表按"是否被 `GenerateMiche` 真正挂树"分类：

| 压力类 | 权重 | 节点类型/能量 | 是否在树中 | 备注 |
|---|---:|---|---|---|
| `RootPressure` | 1（忽略） | 恒 1 / 能量 0 | 根 | `RootPressure.cs:43-51` |
| `MetabolicStabilityPressure` | 10 | 阈值压力 / 能量 0 | 有 | 稳定代谢前置筛选 |
| `GeneralAvoidPredationSelectionPressure` | 1 | 非阈值 / 能量 0 | 有 | 按全 Patch 捕食者算躲避分 |
| `EnergyConsumptionPressure` | 0.4 | 非阈值 / 能量 0 | 有 | 单位能耗反比 |
| `EnvironmentalTolerancePressure` | 3 | 非阈值 / 能量 0 | 有 | 总耐受分 |
| `ReproductionCompoundPressure` | 0.03（磷、氨各一） | 非阈值 / 能量 0 | 有 | 繁殖原料获取分 |
| `CompoundCloudPressure` | 1.0 | 叶 / 能量=云密度×量×2400 | 有 | 葡萄糖、硫化氢云 |
| `ChunkCompoundPressure` | 2.0（多数）、1.0（辐射） | 叶 / 能量=pow(量,0.01)×密度×9e7 | 有 | 铁/硫/辐射块 |
| `CompoundConversionEfficiencyPressure` | 1.5（多数）、0.45（次级）、1.0（辐射） | 非阈值 / 能量 0 | 有 | 转化效率 |
| `EnvironmentalCompoundPressure` | 2.0 | 叶 / 能量=Ambient×乘数 | 有 | 光照(20000)、温度(100) |
| `MaintainCompoundPressure` | 1.5 | 阈值 / 能量 0 | 有 | 维持化合物自给 |
| `PredatorRoot` | 2.0 | 阈值 / 能量 0 | 条件 | 捕食资格 |
| `PredationEffectivenessPressure` | 8.0 | 叶 / 能量=猎物人口×目标因子×0.1 | 条件 | 每猎物一个 |
| `EndosymbiosisPressure` | 1.0 | 叶 / 能量=宿主人口×内共生体目标因子 | 条件 | 仅玩家内共生 |
| `TemperatureSessilityPressure` | 1.0 | 阈值 / 能量 0 | 条件（温度分支） | 高温喜动 |
| `AvoidPredationSelectionPressure` | — | 非阈值 / 能量 0 | **未实例化** | 仅存档反序列化与 UI 引用 |
| `NoOpPressure` | 1 | 恒 1 / 能量 0 | **未实例化** | UI 占位（`NoOpPressure.cs:18` 构造 `base(1, [])`，`Score` 恒 1，`GetEnergy` 0，`44-52`） |

[归纳] `AvoidPredationSelectionPressure` 全仓库只有存档注册与 `FoodChainDisplay.cs:470` 等显示代码引用，`GenerateMiche` 从未创建它；对比 `GeneralAvoidPredationSelectionPressure` 才是现行实现（两者公式差异：前者单个捕食者 `2-p`/`1/p`，后者对全 Patch 捕食者求和）。`NoOpPressure` 同理由 UI 占位保留。

### 2.5 逐压力公式

以下均以 `Score(species, patch, cache)` 为单位（除注明外，符号 `be` = `cache.GetEnergyBalanceForSpecies(species, patch.Biome)`；`MAX_*` 为 `Constants` 中行为上限 400）。

1. **RootPressure**：恒 `1`（`RootPressure.cs:43-46`）。
2. **MetabolicStabilityPressure**（`MetabolicStabilityPressure.cs:46-99`）：
   - `GetSpeedForSpecies(species) == 0` → 0；
   - 单细胞：`be.FinalBalance > 0` → 1；否则若 `be.FinalBalanceStationary > 0` → `1 - Activity / MAX_SPECIES_ACTIVITY`；否则 0；
   - 多细胞：按 `CellTypes` 逐细胞类型取 `GetEnergyBalanceForCellType`，任一 `FinalBalance < 0` 时：若该细胞 `FinalBalanceStationary > 0` 返回 `1 - Activity/MAX`，否则返回 0；全部非负返回 1（注释解释"ATP 是逐细胞的，且取细胞类型比逐个细胞快，与玩家看到的警告一致"）。
   - `IsThresholdPressure = true`（`MetabolicStabilityPressure.cs:29`），阈值由 `AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE` 控制。
3. **GeneralAvoidPredationSelectionPressure**（`GeneralAvoidPredationSelectionPressure.cs:75-110`）：
   ```
   score = 1
   for predator in patch.SpeciesInPatch (跳过同 ID、跳过非细胞):
       p = cache.GetPredationScore(predator, species, biome)
       if p <= 1: score += 3 - p
       else:      score += 1 / p
   ```
   注意分数越高越好（越安全），且遍历"完整 Patch 物种集合"而不是 Miche 占用者（注释明示 `GeneralAvoidPredationSelectionPressure.cs:94`）。
4. **EnergyConsumptionPressure**（`EnergyConsumptionPressure.cs:44-92`）：
   - `bindingModifier`（`EnergyConsumptionPressure.cs:46-67`）：单细胞若含 Binding Agent，`×= 1 - AUTO_EVO_COLONY_OSMOREGULATION_BONUS`；若同时含 Signalling Agent，则改为 `×= 1 - AUTO_EVO_COLONY_OSMOREGULATION_BONUS * AUTO_EVO_SIGNALLING_BONUS`（单次表达式，不是两次相乘）；多细胞为 1。
   - 行为权重：`inactivity = 1 - (Activity/MAX)^1.2`；`focus = (Focus/MAX)^1.2`；`fear = (Fear/MAX)^1.5`；`aggression = (Aggression/MAX)^1.5`；`inactivity *= 1 - focus`；`inactivity *= 1 - aggression * AUTO_EVO_MAX_AGGRESSION_ENERGY_PENALTY`；`inactivity *= 1 - fear * AUTO_EVO_MAX_FEAR_ENERGY_PENALTY`。
   - `consumption = inactivity * be.TotalConsumptionStationary + (1 - inactivity) * (be.TotalConsumption + be.BaseMovement * AUTO_EVO_SPRINTING_CONSUMPTION * focus * aggression)`。
   - `Score = 1 / (consumption * bindingModifier)`。
5. **EnvironmentalTolerancePressure**（`EnvironmentalTolerancePressure.cs:41-58`）：直接 `CalculateTotalToleranceScore(species, biome)`（多细胞多传 `worldSettings`），即四项耐受分（温度、压力、氧气、盐度）的平均（详见 §4.5）。
6. **ReproductionCompoundPressure**（`ReproductionCompoundPressure.cs:69-244`，磷/氨共用）：
   - 取 `nominalStorageCapacity`（单细胞字段；多细胞 `GetStorageCapacities(worldSettings).Nominal`）、`speed`；
   - `compoundAmount = 1 + AverageCompounds[compound].Density * Amount`（0 也留 1 让函数可用）；
   - `score = speed^0.6 + (pow(nominalStorage+1, 0.8) - 1) * 1.25`；
   - `chemoreceptorScore = cache.GetChemoreceptorCloudScore(species, compoundDef, biome)`；
   - 行为惩罚：`aggressionPenalty = 1 - Aggression/MAX * AUTO_EVO_MAX_AGGRESSION_GATHERING_PENALTY`；`fearPenalty = 1 - Fear/MAX * AUTO_EVO_MAX_FEAR_GATHERING_PENALTY`；`score *= aggressionPenalty * fearPenalty`；`chemoreceptorScore *= 同二者`；再各乘 `compoundAmount`；
   - `speedScore = speed^0.4`；`opportunismFraction = (Opportunism / MAX_SPECIES_ACTIVITY)^0.5`（注意用的是 ACTIVITY 上限，见 §11）；
   - 对 `patch.Biome.Chunks.Values` 每个含该化合物的块：计算 `canEngulfChunk`（单细胞：`CanEngulf && baseHexSize >= chunk.Size * ENGULF_SIZE_RATIO_REQ`；多细胞：任一能吞噬的细胞类型 `BaseHexSize >= chunk.Size * ratio` 且该细胞类型实际存在于 `EditorCells`）；`chunkScore = 1 + speedScore + capacitiesScore`；`chunkScore *= fearPenalty`；`* chemoreceptor chunk`；若不能吞噬：`chunkScore *= AUTO_EVO_CHUNK_LEAK_MULTIPLIER(0.2)`、`chunkChemo *= 0.2`、再各乘 `aggressionPenalty`；若**能吞噬**：`score *= 1 + opportunismFraction * AUTO_EVO_MAX_OPPORTUNISM_BONUS`（**改的是全局 score 而非 chunkScore，见 §11 疑似 bug**）；`vented = pow(chunkCompoundAmount.Amount, AUTO_EVO_CHUNK_AMOUNT_NERF)`；`chemoreceptorScore += chunkChemo * vented`；`score += chunkScore * vented`；
   - 昼夜修正：若 `isDayNightCycleEnabled && GetUsesVaryingCompoundsForSpecies`，`multiplier = max(activity / AI_ACTIVITY_TO_BE_FULLY_ACTIVE_DURING_NIGHT, AUTO_EVO_MAX_NIGHT_SESSILITY_COLLECTING_PENALTY)`，若 `<=1` 则 `activity *= multiplier`；
   - `activityScore = (activity/MAX)^0.4`；`focusScore = (Focus/MAX)^0.4`；
   - `finalScore = 0.1 + (score + chemoreceptorScore) * activityScore * focusScore + score * (1 - activityScore*focusScore) * AUTO_EVO_PASSIVE_COMPOUND_COLLECTION_FRACTION`；
   - 对每个活跃过程输出该化合物：`finalScore += 输出量 * AUTO_EVO_REPRODUCTION_COMPOUND_PRODUCTION_SCORE`；
   - `finalScore /= species.TotalReproductionCost[compound] * AUTO_EVO_REPRODUCTION_COMPOUND_COST_WEAKENING_MODIFIER`；
   - `GetEnergy` 为 0（不产能量，只是前置门槛/排名）。
7. **CompoundCloudPressure**（`CompoundCloudPressure.cs:103-179`）：
   - `score = speed^0.6 + (pow(nominalStorage+1, 0.8) - 1) / 0.8`；
   - 同款昼夜 `activity` 修正；
   - `activityScore = (activity/MAX)^0.4`；`focusScore = 1 + (Focus/MAX)^0.4 * AUTO_EVO_MAX_FOCUS_CLOUD_BONUS`；
   - `chemoreceptorScore = GetChemoreceptorCloudScore(...)`；
   - `score = (score + chemo) * activityScore * focusScore + score * (1 - activityScore*focusScore) * AUTO_EVO_PASSIVE_COMPOUND_COLLECTION_FRACTION`；
   - 行为：`score *= (1 - Aggression/MAX * MAX_AGGRESSION_GATHERING_PENALTY) * (1 - Fear/MAX * MAX_FEAR_GATHERING_PENALTY) * (1 - Opportunism/MAX_OPPORTUNISM * MAX_OPPORTUNISM_PENALTY)`；
   - ATP 自足因子：若 `compoundOut != ATP` 则 `compoundATP = GetCompoundConversionScoreForSpecies(compoundOut, ATP) * GetCompoundGeneratedFrom(compound, compoundOut, species)`；否则 `compoundATP = GetCompoundGeneratedFrom(compound, ATP, species)`；`score *= min(compoundATP / be.TotalConsumption, 1)`；
   - `GetEnergy(patch) = AverageCompounds[compound].Density * Amount * AUTO_EVO_COMPOUND_ENERGY_AMOUNT`（注释常量 2400，见 §9）。
8. **ChunkCompoundPressure**（`ChunkCompoundPressure.cs:107-148`）：
   - 若 Patch 无该块抛异常；`canEngulf` 由 `GetEngulfingCapability`（`165-212`）判断；`score = CalculateCollectionScore(...)`（`214-272`：基础 1 + `speed^0.4` + 储存分，再乘活性/专注因子与化学感受器；乘恐惧采集惩罚；不能吞噬再乘 `CHUNK_LEAK_MULTIPLIER` 与攻击采集惩罚，能吞噬则乘机会主义加成）；再 `score *= min(CalculateChunkATP(...) / be.TotalConsumption, 1)`；
   - `GetEnergy = pow(compoundAmount, AUTO_EVO_CHUNK_AMOUNT_NERF) * chunk.Density * AUTO_EVO_CHUNK_ENERGY_AMOUNT`（`144-147`），注释说明这是"让大块在能量账本上不再超模"的 nerf（9e7）。
9. **CompoundConversionEfficiencyPressure**（`CompoundConversionEfficiencyPressure.cs:65-71`）：`GetCompoundConversionScoreForSpecies(From, To, species)`；用于分支准入与捕食链能量折算。
10. **EnvironmentalCompoundPressure**（`EnvironmentalCompoundPressure.cs:83-103`）：`amountCreated = GetCompoundGeneratedFrom(compound, createdCompound, species)`；若产出葡萄糖再乘它转 ATP 的效率；`Score = min(amountCreated / be.TotalConsumption, 1)`；`GetEnergy = AverageCompounds[compound].Ambient * energyMultiplier`（光照 20000、温度 100）。
11. **MaintainCompoundPressure**（`MaintainCompoundPressure.cs:54-94`）：统计所有活跃过程对该化合物的输入总量 `compoundUsed` 与输出总量 `compoundCreated`；若 `supplyLimits` 给出了该化合物的自供给需求（`TryGetCompoundSupply`），用 `Demand` 替代 `compoundUsed`（注释：Patch 中没有该化合物时自产自用会让 used==created，所以用需求）；若 created<=0 或 used<=0 返回 0；否则 `min(created / used, 1)`。`IsThresholdPressure = true`。
12. **PredatorRoot**（`PredatorRoot.cs:50-77`）：
    - 非细胞类型抛错；
    - `Aggression == 0` → 0（"至少稍微愿意捕猎"阈值）；
    - `atpFromGlucose = GetCompoundGeneratedFrom(Glucose, ATP, species, biome)`；`be` 取能量平衡；
    - `atpFromGlucose >= be.TotalConsumption` → 1；`>= be.TotalConsumptionStationary` → 0.5；否则 0（"严格禁止需要其他食物才能活的捕食者"）。`IsThresholdPressure = true`。
13. **PredationEffectivenessPressure**（`PredationEffectivenessPressure.cs:106-158`）：
    - 同 ID 返回 0（"按 ID 比较避免临时变体自相捕食"）；
    - `predatorScore = GetPredationScore(species, Prey, biome)`；`reverse = GetPredationScore(Prey, species, biome)`；若 `reverse > predatorScore` 返回 0（**显式禁止循环捕食**）；否则返回 `predatorScore`；
    - `GetEnergy = 猎物人口 * prey.GetPredationTargetSizeFactor() * AUTO_EVO_PREDATION_ENERGY_MULTIPLIER`（默认 0.1，即 `population * sizeFactor * 0.1`）；`GetEnergy(patch, cache)` 用 `cache.GetSpeciesPopulation` 解析替换物种，`GetEnergy(patch)` 用 `patch.SpeciesInPatch` 兜底按 ID 匹配。
14. **EndosymbiosisPressure**（`EndosymbiosisPressure.cs:54-80`）：只有 `species.ID == Endosymbiont.ID` 得 1，其余 0；`GetEnergy = 宿主人口 * 内共生体.GetPredationTargetSizeFactor()`（不加 0.1 系数）。
15. **TemperatureSessilityPressure**（`TemperatureSessilityPressure.cs:51-70`）：`Temperature` 不存在或 `<=60` → 0；否则 `Activity / MAX_SPECIES_ACTIVITY`。`IsThresholdPressure = true`。
16. **AvoidPredationSelectionPressure**（`AvoidPredationSelectionPressure.cs:71-86`，未实例化）：`p = GetPredationScore(Predator, species, biome)`；`p<=1 → 2 - p`；否则 `1/p`。
17. **NoOpPressure**（`NoOpPressure.cs:44-52`）：`Score=1`、`GetEnergy=0`，仅 UI 显示占位（构造 `base(1, [])`，`18`）。

[归纳] 压力公式的共同套路：**先硬门槛（分数≤0 剪枝）→ 速度/储存/化学感受器/行为修正 → 与总消耗做 `min(...,1)` 归一 → 最后除以成本**。所有"行为"参数（5 维 0–400）不是直接加进适应度，而是以幂次（0.4/0.5/1.2/1.5）或线性分数映射到"采集效率 / 能耗 / 捕食意愿"上。


### 2.6 捕食评分管线（SimulationCache）

`GetPredationScore(predator, prey, biome)`（`SimulationCache.cs:632-662`）先判"同种/无捕食能力"等短路，再按 `(predator, prey, biome)` 元组缓存调 `CalculatePredationScore`（`1502-1694`）。总体管线：

1. **能力检查**：`TryGetPredatorCapabilities`（`1981` 起）采集捕食者工具原始分。若没有 pilus/injectisome/任何毒素且不能吞噬，直接返回 0；若只有吞噬能力（`engulfOnly`），还需 `enzymesScore > 0`（能消化）才继续（`1519-1568`）。
2. **工具原始分**（`CalculateMicrobePredationToolsRawScores`，`1227-1335`）：
   - pilus/injectisome：按朝向前端 `CalculateAngleMultiplier(organelle, true)` 计（朝后算防御性 `false`）；`CalculatePilusToolScores`（`1103-1136`）再对数量取 `sqrt` 型递减；
   - 粘液喷射（slime jet）：每器官 `AUTO_EVO_SLIME_JET_SCORE=30`，乘后向角度系数，再乘特化度；
   - 粘液囊（mucocyst）：每器官 `40`，总数取 `sqrt`；
   - 拉拽纤毛：`1 + sqrt(数量) * AUTO_EVO_PULL_CILIA_MODIFIER(0.8)`，再乘特化度；
   - 毒素：按过程产出 `oxytoxy` 量 × `AUTO_EVO_TOXIN_PREDATION_SCORE=90000` 求和，再按"毒素种类数"均分（`1305-1309`），并区分 Oxytoxy/Cytotoxin/OxygenMetabolismInhibitor/ChannelInhibitor/Macrolide（`CalculateToxinToolScores`）；无氧气时通过 `WithoutOxygenDependentToxins()` 去掉需氧毒素（`1594-1599`）；
   - 特化度（`CellTypeSpecializationBonus`）乘到毒素/粘液喷射/拉拽纤毛上（`1324-1331`）。
3. **速度/闪避/命中**（`1536-1667`）：
   - 猎物速度先乘 `preyFearScore * (1 - preyAggressionScore)`（"越怕、越不好斗越会跑"）；
   - 冲刺：`sprintSpeed = speed * SPRINTING_FORCE_MULTIPLIER`；`sprintConsumption = SPRINTING_STRAIN_INCREASE_PER_SECOND/5 + hexSize * SPRINTING_STRAIN_INCREASE_PER_HEX/5`；`sprintTime = max(FinalBalance / sprintConsumption, 0)`；
   - 转向修正：`rotationModifier = min(1, 1.5 - rotationSpeed * 1.45)`（注释：编辑器转向值约 300 以下时此项为 1，不造成差异）；
   - 粘液推进速度估计：`speed + slimeJetScore / (hexSize * 11)`；
   - 毒素命中率 `hitProportion = 1 - 0.5/sqrt(targetHexSize) - toxicity/4`（`CalculateToxinHitProportion`，`1138-1143`）；
   - 通道抑制剂/大环内酯会降低猎物产能与速度（`1636-1661`）；
   - `CalculateCatchScores`（`1895-1979`）：
     `catch += SpeedAdvantage(predSpeed, preySpeed) * (1-slowed) + SpeedAdvantage(predSpeed, slowedPrey)*slowed + 冲刺项（捕食者追杀 − 猎物逃跑）+ 粘液喷射追击项 − 猎物粘液喷射逃脱项`；取 `max(catch,0)`，再乘 `predatorRotationModifier * pullingCiliaModifier * activityScore * (1+focusScore)`；有化学感受器时乘 `CHEMORECEPTOR_PREDATION_BASE` 与 `1 + VARIABLE * sqrt(猎物个体成本)`；另行计算 `accidentalCatch = AUTO_EVO_ENGULF_LUCKY_CATCH_PROBABILITY(0.1) * (pullingCiliaModifier^2) * preyRotationModifier`（"猎物自己撞上来"的意外捕获），最后捕食者与猎物行为（opportunism/focus）会让捕获分略增（`1969-1975`）。
4. **物理捕食分**（`CalculatePhysicalPredationScores`，`1804-1893`）：
   - `pilusScore /= preyHP * preyPhysicalResistance`；`injectisomeScore /= preyHP * preyToxinResistance`；合并为 `pilusScore`；防御性 pilus 乘 `preyRotationModifier * preyFearScore * (1 - preyAggressionScore)`；有信号剂时乘 `signallingBonus`；
   - 进攻 pilus 最终 `pilusScore /= max(1, defensivePilusScore)`，再 `*= catchScore + accidentalCatchScore`；
   - 吞噬：若 `canDigestPrey`，计算 `totalPreyToxinContent = preyToxins.Total * ... * AUTO_EVO_TOXIN_ENGULFMENT_DEFENSE_MODIFIER(0.007) / (predatorHP * preyToxinResistance)`；`engulfmentScore = (catchScore + accidentalCatchScore * predatorHexSize) * (AUTO_EVO_ENGULF_PREDATION_SCORE(150) / max(1, defensivePilusScore + totalPreyToxinContent)) * enzymesScore`。
5. **毒素分**（`CalculateToxinScores`，`1724-1802`）：按命中比例、行为、旋转修正、猎物个体成本、抑制产能/渗透调节等组合毒害分（详见源码；公式较长，未逐系数抄录）。
6. **合并**（`CombinePredationScores`，`1696-1722`）：
   ```
   mult = canEngulf ? 1.0 : AUTO_EVO_CHUNK_LEAK_MULTIPLIER(0.2)
   preySlimeDefense = predatorSlimeJetScore > 0 ? 0 : sqrt(preySlimeJetScore)
   combined = mult * aggression^0.5 * (1 + opportunism^(0.5 * AUTO_EVO_MAX_OPPORTUNISM_BONUS))
              * (predPilus + predEngulf + predToxin)
              / max(1, preySlimeDefense + preyMucocysts + preyPilus + preyToxin)
   combined = max(combined, 0)
   ```
   注释要点：不能吞噬者只能吃泄漏碎屑，故乘 0.2；自身有粘液喷射的捕食者无视猎物粘液喷射的定身；防御项取 `max(1, ...)` 防止除零。

[归纳] 这条管线把"实时战斗"压缩成一次解析评分，复用同一批 `MicrobeInternalCalculations` 概念（HP、抗性、酶、速度、转向、特化度）。每次 `GetPredationScore` 都有缓存，`GeneralAvoidPredation` 与 `PredatorRoot` 会反复调用它，因此缓存命中率决定 Auto-Evo 性能上限（见 §11 缓存键风险）。

### 2.7 能量与人口模型（MichePopulation）

`CalculatePopulation` 步骤调用 `MichePopulation.Simulate(config, null, new XoShiRo256starstar())`（`CalculatePopulation.cs:69`）。`SimulationConfiguration`（`src/auto-evo/simulation/SimulationConfiguration.cs:9-80`）携带 `AutoEvoConfiguration`、`OriginalMap`、`WorldSettings`、`StepsLeft`（构造参数 `steps` 默认 1，`Math.Max(1, steps)`，`11-18`）、`Results`、`ReplacedSpecies`、`Migrations`、`PatchesToRun`、`CollectEnergyInformation`、`EnsurePatchesHaveSpecies` 等字段。

`MichePopulation.Simulate`（`MichePopulation.cs:15-48`）：

1. 校验 `existingCache.MatchesSettings`；否则抛异常；本调用传 `existingCache=null`，所以每次新建 `SimulationCache(worldSettings)`，并 `SetSpeciesReplacements(parameters.ReplacedSpecies)`。
2. 生成 `random = new XoShiRo256starstar(randomSource.NextInt64())`（`29`），但后续 `SimulatePatchStep` 首行 `_ = random;`（`211`）——**当前随机未使用**。
3. `CopyInitialPopulationsToResults`（`88-189`）：对 `OriginalMap.FindAllSpeciesWithPopulation()` 中每个物种：如被 `ReplacedSpecies` 替换则用替换种；写入 `NewPopulationInPatches[patch] = 当前模拟人口 ± 迁移（`From` 减、`To` 加）`；`EnsurePatchesHaveSpecies` 会把该物种在该 Patch 的人口抬到 `AUTO_EVO_PREDICTION_MOVE_EMPTY_EXTRA_POPULATION`；替换种在自身人口为 0 时继承原种人口（`137-154`）。
4. `while (parameters.StepsLeft > 0)`：`RunSimulationStep`（`191-202`）对每个待模拟 Patch，取 `results.GetPopulationInPatch(s, patch) > 0` 的物种，调 `SimulatePatchStep`，`--StepsLeft`。
5. `StepsLeft` 的语义：对同一批物种在更新的 Miche 树上重复模拟多轮（`results` 中的 `NewPopulationInPatches` 会被下一轮 `CopyInitial` 读回）；`AutoEvoRun` 的 `CalculatePopulation` 构造 `SimulationConfiguration(configuration, map, worldSettings)` 未传 `steps`，因此取默认值 **1**（`SimulationConfiguration.cs:11-18`）。

`SimulatePatchStep`（`207-234`）：

- `TryPreparePatchStep`（`240-283`）：取**可修改**的 Miche 树（`GetModifiableMicheForPatch`），清空工作物种表；对每个传入物种，如果 `ReplacedSpecies` 有替换则把替换种 `InsertSpecies(..., dry:false)` 插进树（这解释了 `CalculatePopulation` 不能并发的注释：会改树）；收集叶节点；初始化每物种能量 0；无物种则返回 false。
- 对每个叶节点 `CalculateLeafSpeciesScores`（`289-374`）：
  - 对每物种沿 `BackTraversal` 路径（根→叶）累加 `rawScore / occupantScore * Weight`；路径上任意一层 `rawScore <= 0` 则整条路径分归 0 并 break；
  - `occupantScore` 是叶占用者在该层压力的原始分，按层懒加载并缓存（`occupantScores` 列表，只对该物种到达过的前缀有效，注释 `341-343`）；
  - 若 `occupantScore <= 0`，该层给 `2 * Weight`（"比当前占用者更好"的占位分），`continue`；
  - 否则 `score = rawScore / occupantScore * Weight`；若 `AutoEvoConfiguration.StrictNicheCompetition` 为真（默认 true，`auto-evo_parameters.json:5`）则 `score *= score`（平方，**放大强者的相对优势**）；`traversalScore += score`；
  - 所有叶累加得物种 `totalScore`，同时写入 `scoresDictionary[species] += traversalScore`（**注意**：`scoresDictionary` 在进入每个叶时清空，所以这里是"该叶内的分"；叶间总能量另行按叶分配）。
- 若叶 `totalScore > 0`：`AccumulateLeafEnergy`（`376-397`）：
  - `availableEnergy = node.Pressure.GetEnergy(patch, cache)`（只有叶压力有非零能量：云/块/环境/捕食/内共生）；
  - 每物种 `micheEnergy = availableEnergy * (scoresDictionary[s] / totalScore)`；`energyDictionary[s] += micheEnergy`；若开启能量追踪，记录到 `RunResults.AddTrackedEnergyForSpecies(species, patch, node.Pressure, speciesScore, totalScore, micheEnergy, availableEnergy)`。
- `WritePatchPopulationResults`（`399-447`）：
  - 非细胞物种（宏观）直接保留原人口（`GetPopulationInPatch`），不参与能量→人口换算；
  - `individualCost = CalculateIndividualCost`（`71-83`：`be.TotalConsumptionStationary + be.TotalMovement * Activity / MAX_SPECIES_ACTIVITY`）；
  - `newPopulation = (long)(energy / individualCost)`；
  - 检查 `isOccupantSomewhere`（是否仍是某个叶的 Occupant）：**不在任何叶且非玩家 → 人口清零**（注释：这带来很大加速）；
  - `newPopulation < AUTO_EVO_MINIMUM_VIABLE_POPULATION(5)` → 0；
  - 写 `AddPopulationResultForSpecies`；追踪模式下记录 `AddTrackedEnergyConsumptionForSpecies`（能量、个体成本）。

`CalculatePopulationInPatch(species, miche, patch, cache)`（`53-64`）：对"占用者=该物种"的叶求和 `Pressure.GetEnergy(patch, cache)`，除以 `individualCost`，得到初始人口估计。`ModifyExistingSpecies` 在提交突变时正是用它估算突变体人口（`ModifyExistingSpecies.cs:268-270`）。

`CalculateIndividualCost` 与 `EnergyBalance` 字段：`TotalConsumptionStationary`、`TotalMovement`、`Activity` 三者决定一个个体值多少能量；因此**降低静止能耗**（少渗透调节/少活性器官）或**提高活动度换更高采集效率**是两条主要策略，而 `StrictNicheCompetition` 对"更适应者的分"平方会让 niche 抢占呈非线性。

[归纳] 人口不是"上一代人口 + 增长率"的递推，而是**每轮按能量预算重新求解**：`energy = Σ_叶(该叶总能量 × 物种在该叶得分占比)`，`population = energy / individualCost`。只有迁移与外部效果/玩家钳制会带入历史人口，其它情况下历史人口仅用于决定"谁还在场（population>0 才参与模拟）"与"是否灭绝"。这使 Auto-Evo 没有显式的"繁殖率/死亡率"参数，全部隐含在能量与成本里。

### 2.8 迁移与物种形成

**迁移（MigrateSpecies）**（`MigrateSpecies.cs:41-156`）：

- 玩家物种直接跳过（`species.PlayerSpecies → return true`，`44-45`）：玩家在 GUI 里手动迁移。
- `attemptsLeft = AutoEvoConfiguration.MoveAttemptsPerSpecies`（默认 8）；源 Patch 为"当前 `SpeciesInPatch` 含该物种"的所有 Patch，按 `XoShiRo128starstar` 打乱（`58-66`）。
- 对每个源 Patch（尝试数未耗尽）：
  - 源人口 `< AUTO_EVO_MINIMUM_MOVE_POPULATION(50)` 跳过；
  - 先试"空邻居"（`adjacent.SpeciesInPatch.Count < 1`），打乱后逐个尝试；
  - 若空邻居成功则 `continue`；否则再试"非空且不含本物种的邻居"；
  - 目标 Patch 用 `usedTargets` 去重（"同一目标 Patch 一次只能收到来自一个源 Patch 的迁移"——数据模型限制，`53-56`）；
  - `moveAmount = random.Next(population * 0.1, population * 0.4)`（`137-139`；`0.1/0.4` 是 `AUTO_EVO_MINIMUM/MAXIMUM_MOVE_POPULATION_FRACTION`）；`moveAmount>0` 且目标只读 Miche 的 `InsertSpecies(dry:true)` 返回 true，则 `AddMigrationResultForSpecies(species, new SpeciesMigration(from, to, moveAmount))`，`usedTargets.Add(target)`，一个源 Patch 只生成一个迁移就返回 true（`141-149`）。
- 迁移最终在 `RunResults.GetSpeciesPopulationsByPatch`/`ApplyMigrations` 里结算：`From` 减 `moveAmount`、`To` 加 `moveAmount`（`RunResults.cs:723`、`1527-1549`）。

**物种形成（RegisterNewSpecies）**（`RegisterNewSpecies.cs:31-137`）：

1. 汇总本次运行全部可修改 Miche 的当前占用者 `currentSpecies`；`oldSpecies`（`GatherInfo` 时收集的全 Patch 物种）中不在 `currentSpecies` 的判为 `extinctSpecies`。
2. 对每个灭绝种（玩家除外）：在 `PossibleSpecies` 里找 `ParentSpecies == extinct` 且初始人口最高者 `bestSpecies`：
   - 若 `bestSpecies.Species.GetType() == extinct.GetType()`（同阶段）：`results.AddMutationResultForSpecies(extinct, bestSpecies.Species, InitialPopulationInPatches)`——**把突变体"就地"作为原物种的变异结果**（原物种 ID 保留、`Generation+1`），并把 `(突变体 → 原种)` 记入 `selectedParentMutations`；
   - 否则（跨阶段，如单细胞→多细胞）：`results.AddNewSpecies(bestSpecies.Species, ..., extinct, true)`——新物种继承父种人口，父种灭绝。
3. 其余 `PossibleSpecies`（非最佳、或父种仍存活的突变体）：`results.AddNewSpecies(species, initialPopulation, addType, parent, false)` — 作为**从父种分裂出的新种**（`SplitDueToMutation` 或 `FillNiche`）。
4. 最后对每个 Patch 的树执行 `ApplySelectedParentMutations`：把叶里占用者属于 `selectedParentMutations` 的键（突变体）换回父种（`123-137`），保证后续步骤与人口模拟看到的是"父种占据该叶"。

[归纳] Thrive 的"物种形成"是**表格驱动的**：所有突变体先在 `RunResults.PossibleSpecies` 排队，再由 `RegisterNewSpecies` 结合"Miche 占用者变化"决定谁是原种延续、谁是新分裂种、谁灭绝。`AddMutationResultForSpecies` 的语义是关键：**保留父种对象/ID，把最佳突变体的数据通过 `ApplyMutation` 写入父种（父种"进化成"该变体），`Generation+1`**；而 `AddNewSpecies` 才创建新物种。这避免了"每轮都把变体当新种"的物种爆炸。

---


## 3. 突变系统（ModifyExistingSpecies 与 13 种策略）

### 3.1 四阶段状态机与预算

`ModifyExistingSpecies`（`src/auto-evo/steps/ModifyExistingSpecies.cs`）对**单个 Patch** 运作，`TotalSteps = 4 + patch.SpeciesInPatch.Count`（`ModifyExistingSpecies.cs:82-96`、`112-115`），内部四阶段 `Step` 枚举（`98-110`）：

| 阶段 | 执行次数 | 做什么 |
|---|---:|---|
| `Mutations` | 每物种 1 步 + 1 步收尾 | 枚举 `patch.SpeciesInPatch`，对每个 `MicrobeSpecies`/`MulticellularSpecies` 调 `GetMutationsForSpecies(species, patch.SpeciesInPatch.Count)`；若为 `MicrobeSpecies` 且 `AttemptBecomingMulticellular` 返回非空，再对多细胞基种调用一次（`ModifyExistingSpecies.cs:142-193`） |
| `MutationFilter` | 1 步 | 去掉 `ParentSpecies == MutatedSpecies` 的无效项；`mutationsToTry.Shuffle(random)`；截断到 `TotalMutationsToTry = 20`（`30`、`195-218`） |
| `MutationTest` | 1 步 | 快照叶占用者；对每个候选 `UpdateInitialCompounds()` 后 `miche.InsertSpecies(mutant, ..., dry:false)` 插入可写树（`220-252`） |
| `FinalApply` | 1 步 | 仅保留仍在树中（未被更优突变挤出）且未处理的突变体；`CalculatePopulationInPatch` 估算人口；`>5` 则 `OnEdited()`、命名/着色、`results.AddPossibleMutation(...)`；否则记入 `rejectedMutations`；最后把被拒突变占据的叶恢复为原占用者（`254-337`） |

关键点：

- 每个物种的"突变预算"：`totalMP = BASE_MUTATION_POINTS(100) * worldSettings.AIMutationMultiplier`（`436-451`、`Constants.cs:1331`）；`AIMutationMultiplier` 来自难度预设（Normal 1、Hard 1.5、Easy 0.9、Very Easy 0.8，见 `difficulty_presets.json`）。
- `AUTO_EVO_CUTOFF_CELL_COUNT = 25`：`GameplayCells.Count > 25` 的多细胞物种直接跳过突变（`436-440`），防止超大物种拖慢 Auto-Evo。
- `Mutant` 是 `(Species, double MP)` 对（`CommonMutationFunctions.cs:749` 附近）；MP 是"剩余突变点数"，策略按成本扣减。
- `OnAttemptedInAutoEvo(true, false)` 在突变体进入树前调用，分配 `AutoEvoAttemptCache` 编号（`ModifyExistingSpecies.cs:556`）；`OnEdited()` 很昂贵，只在 `FinalApply` 确认会保留时才调用（`289-300`），且多细胞要先把 gameplay 布局重排一遍（作者注释称此为"temporary hack"，重复计算一次布局）。
- 被拒突变恢复占用者时按引用比较（`rejectedMutations` 用 `ReferenceEqualityComparer`，`ModifyExistingSpecies.cs:69`），因为不同突变体可能 ID 相同但实例不同。

### 3.2 GenerateMutations 递归算法

`GetMutationsForSpecies`（`436-451`）→ `GenerateMutations(baseSpecies, currentMiche, depth=1, lastChild=false, speciesInPatch, trueParent)`（`486-669`）。理解算法要抓住"**沿 Miche 树逐层生成，每层的压力决定候选与裁剪**"：

```
function GenerateMutations(baseSpecies, micheNode, depth, lastChild, speciesInPatch, trueParent):
  input = 上一层保留的候选 (depth-1) ∪ {baseSpecies 本身(满 MP)}
  pressureStack.push(micheNode.Pressure)
  mutationSorter.Setup(baseSpecies, pressureStack)
  mutations = shuffle(micheNode.Pressure.Mutations)
  maxVariants = 25; 若压力是 PredationEffectiveness → max(25/speciesInPatch, 5)
  half = maxVariants / 2

  for strategy in mutations:
      variants = output (本层已有候选) ∪ {baseSpeciesMutant}
      for recursion in 0..AUTO_EVO_MAX_MUTATION_RECURSIONS(3)-1:
          produced = []
          for each (species, mp) in variants:
              if 压力.IsThresholdPressure && 压力.Score(species) >= AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE(1):
                  continue                      // 已满分不再突变
              mutated = strategy.MutationsOf(species, mp, lawk, random, biome, cache)
              对每个 mutated: OnAttemptedInAutoEvo(true,false)
              PruneMutations(produced, species, mutated)   // 用整条压力栈
          合并 produced 与 base 的已有候选并再剪枝
          if 总数 > maxVariants:
              取 top half + 随机补足；若不够再取 half/2 + 随机 half/2
          else 直接并入
          if 本轮无新增: break
          if !strategy.Repeatable: break
  若当前是叶:
      取 top MutationsPerSpecies(5) → 变体加入 mutationsToTry
      AddType = (叶.Occupant == baseSpecies) ? SplitDueToMutation : FillNiche
      若 trueParent != null → ParentSpecies 用 trueParent
      pressureStack.pop()
  否则:
      对候选再剪枝；若非空则对每个子节点递归 depth+1（lastChild 控制工作内存清理）
      pressureStack.pop()
```

要点：

- **递归是沿压力栈的深度优先**：根节点（MetabolicStability）生成变体 → 子节点（AvoidPredation）再基于上层变体继续突变 → …直到叶。因此一个最终变体通常同时"改善"了整条路径上多个压力。
- `Repeatable`：策略可在同一层连续迭代多轮（最多 `AUTO_EVO_MAX_MUTATION_RECURSIONS=3` 轮），非可重复策略只跑一轮（`608-609`）。
- `PredationEffectivenessPressure` 的 `maxVariants` 除以 `speciesInPatch` 再下限 5（`510-511`），避免捕食叶在物种多的 Patch 生成过多相似突变。
- 叶的类型判定：`SplitDueToMutation`（叶原本被 `baseSpecies` 占据）vs `FillNiche`（叶原本是空的/别人的，突变体"填新生态位"）（`627-629`）。
- `trueParent` 用于多细胞化突变：`AttemptBecomingMulticellular` 在 `Mutations` 阶段生成一个多细胞基种，然后以 `trueParent = 原单细胞物种` 再次 `GetMutationsForSpecies`；这样所有多细胞变体的 `ParentSpecies` 是单细胞原种，`AddType` 固定为 `SplitDueToMutation`（`157-163`、`631-642`）。

### 3.3 剪枝与排序

`PruneMutations(addTo, baseSpecies, mutated, patch, cache, pressureStack)`（`361-399`）：

- 对每个候选，遍历压力栈中所有压力（当前节点及祖先）：
  - `newScore = pressure.Score(候选)`，`oldScore = cache.GetPressureScore(pressure, patch, baseSpecies)`；
  - `newScore <= 0 && oldScore > 0` → `combined = -1` 并 break（**新突变触犯了原本满足的硬门槛，直接淘汰**）；
  - `newScore > 0 && oldScore <= 0` → `combined = 1` 并 break（**填补了新生态位，直接保留**）；
  - 否则 `combined += WeightedComparedScores(newScore, oldScore)`；
- `combined >= 0` 才保留（"不劣于父种"即可，源码注释：即使分数不变也保留以增加多样性）。

`MutationSorter`（`735-801`）：

- `Compare(x, y)`：先比 `strength`（降序），再比剩余 `MP`（降序）；
- `strength = Σ_{pressure∈栈} GetPressureScore(pressure, 候选) / GetPressureScore(pressure, baseSpecies) * pressure.Weight`；基准分按索引懒缓存、候选强度按引用缓存（`ReferenceEqualityComparer`）。
- `GetTopMutations`（`401-421`）排序后取前 N 并 `sorter.Clear()`；`AddRandomMutations`（`423-434`）在随机洗牌后补足 N。混合截断保证"既留最优、又留随机探索"。

### 3.4 十三种突变策略

`src/auto-evo/mutation_strategy/` 共 13 个 `.cs`（1 个接口 `IMutationStrategy.cs`、1 个抽象基类 `ModifyOrganelleBase.cs`、11 个具体策略类；其中 `UpgradeOrganelle`/`UpgradeToxinOrganelle` 继承基类）。

| 策略 | Repeatable | 成本/门槛 | 关键行为 |
|---|---|---|---|
| `AddOrganelleAnywhere` | 是 | `mp >= ORGANELLE_CHEAPEST_COST(20)`；候选数 `min(全部器官, AUTO_EVO_ORGANELLE_ADD_ATTEMPTS=15)`；花费 `organelle.MPCost` | 随机选候选器官类型，`CommonMutationFunctions.AddOrganelle`（Realistic 放置）加入；支持 `ThatUseCompound`/`ThatCreateCompound`/`ThatConvertBetweenCompounds` 等静态工厂过滤（`AddOrganelleAnywhere.cs:78-131`） |
| `AddCellWithOrganelle` | 是 | 多细胞；加新细胞花 `CELL_ADD_COST=15`，器官成本 `MPCost * MULTICELLULAR_EDITOR_COST_FACTOR(0.5)`；门槛同时看 `ORGANELLE_CHEAPEST_COST * 0.5` 与 `CELL_ADD_COST` | 给已有细胞类型加细胞，或新建细胞类型并挂到边缘（`AddCellWithOrganelle.cs:76-188`） |
| `RemoveOrganelle` | 是 | `mp >= ORGANELLE_REMOVE_COST(10)` | 用 `AUTO_EVO_ORGANELLE_REMOVE_ATTEMPTS=10` 的无分配抽样选候选，克隆后删除；支持按谓词过滤（`RemoveOrganelle.cs:49-234`） |
| `MoveOrganelleBack` | 是 | `mp >= ORGANELLE_MOVE_COST(5)` | 把符合谓词的器官挪到细胞后端并旋转到合适朝向（`MoveOrganelleBack.cs:19-53`） |
| `UpgradeOrganelle` | 取决于升级是否花 MP（`ExpectedToCostMP => Repeatable`） | 升级条目 `MPCost`；尝试 `AUTO_EVO_ORGANELLE_UPGRADE_ATTEMPTS=5` | 应用器官 `AvailableUpgrades`（如菌毛→注射器、粘液喷射→粘液囊、纤毛→拉拽纤毛）（`UpgradeOrganelle.cs`） |
| `UpgradeToxinOrganelle` | 是（`Repeatable=true` 由基类构造 `true`） | 升级 `MPCost` | 给毒素器官切换/升级毒素类型，并按 `Increase/Decrease/Both` 随机调 `Toxicity ± AUTO_EVO_MUTATION_TOXICITY_STEP(0.2)`，clamp 到 [-1,1]（`UpgradeToxinOrganelle.cs:25-136`） |
| `ChangeBehaviorScore` | 否 | 0 MP | 令 `change = random.NextDouble() * maxChange`（`maxChange` 可为负，如 -150），把 5 维行为之一 clamp 到 [0, 上限]（`ChangeBehaviorScore.cs:30-77`） |
| `ChangeMembraneType` | 否 | `membraneType.EditorCost` | 换成另一种膜（LAWK/膜兼容性由候选列表过滤）（`ChangeMembraneType.cs:18-43`） |
| `ChangeMembraneRigidity` | 是 | `change * 10 * 2 = 0.35*20 = 7` MP（`AUTO_EVO_MUTATION_RIGIDITY_STEP=0.35`） | 刚性的 ±0.35 步进，clamp [-1,1]；方向由构造参数 `lower` 决定（`ChangeMembraneRigidity.cs:18-49`） |
| `ModifyEnvironmentalTolerance` | 否 | 按种类：温度 1 MP/单位、温度耐受 4 MP/单位、氧气 150 MP/单位、压力 2e-6/1e-5 MP/单位（`TOLERANCE_CHANGE_MP_PER_*`，`Constants.cs:2348-2368`） | 用尽可能多的 MP 把各项耐受推到当前 Patch 的目标；有 `AUTO_EVO_TOLERANCE_PERFECT_CHANCE_*` 概率直接"完美适配"（`ModifyEnvironmentalTolerance.cs:17-164`） |
| `RepairAtpDeficit` | 否 | 复制已有 ATP 产出器官的 `MPCost` | 仅当父种 `FinalBalance <= 0` 时触发；按 `GetAllOrganelles()` 稳定顺序枚举父种已拥有的 ATP 产出器官，逐个克隆并反复 `AddOrganelle` 直到能量转正或 MP 用尽；选择"最先转正"或"最优平局"布局（`RepairAtpDeficit.cs:16-110`） |
| `ModifyOrganelleBase`（抽象） | 视子类 | — | 提供"按谓词筛选器官 → 尝试 `ApplyOrganelleUpgrade`"的公共循环与内存复用（`ModifyOrganelleBase.cs:12-119`） |
| `IMutationStrategy<Species>` | — | — | 接口：`bool Repeatable`、`MutationsOf(baseSpecies, mp, lawk, random, biome, cache)`（`IMutationStrategy.cs:12-32`） |

[归纳] 策略库的小设计：**没有"大突变/小突变"概率，而是"候选数量 + 剪枝 + top/随机混合"**；所有策略都接受 `SimulationCache` 以便快速自评（如 `RepairAtpDeficit` 直接算能量平衡）；`ChangeBehaviorScore` 用 0 MP 但非 Repeatable，防止无限刷行为点。

### 3.5 器官放置与抽样算法（CommonMutationFunctions）

- `AddOrganelle`（`CommonMutationFunctions.cs:120-176`）→ `GetOrganellePosition` 按 `OrganelleAddStrategy` 分派：`Realistic`（默认）、`Spiral`、`Front`、`Back`（`460-473`）。
- `GetRealisticPosition`（`475-570`）：
  - 先 `ComputeHexCache` 缓存已占 hex；
  - 现有器官索引随机洗牌（`random.Shuffle(span)`，超过栈阈值则堆分配）；
  - 对每个现有器官、每个旋转后 hex、按方向遍历相邻边（`SideTraversalOrder(hex, direction, random)`，朝前略偏置）；
  - 对 `radius = 1..3` 逐圈向外找空位；若器官有运动组件则优先朝前（`orientation=3`）放置；否则尝试 `rotation 0..5`；
  - 返回第一个合法位置；放置失败返回 null（不视为致命错误，`141-143`）。
- `AttachIslandHexes`（`204-276` 附近）：若多细胞编辑后出现与主体不连通的"岛屿" hex，反复计算"主 hex 集合到岛屿 hex 的最小六边形距离"，把岛屿平移/附着到最近处，直到没有孤岛（每轮 `minDistance==2` 可提前退出）。
- `SelectCandidateIndices(candidateCount, Span<int> candidates, random)`（`402-437`）：从 `[0, candidateCount)` 无放回抽 `k` 个索引；用排序数组 `selected` 做 rank 映射，`O(k^2)` 时间、`O(k)` 栈空间、**抽样过程零堆分配**——`RemoveOrganelle` 用它选要删的器官（`RemoveOrganelle.cs:139`、`178`）。
- `AddCellsAdjacent`（`281-369` 附近）：为多细胞新增细胞寻找相邻位置并校验 MP；`AddCellCenterline`（`178-202`）把新细胞放在前端/后端中心线。
- `GenerateRandomMicrobeSpecies`（`84-117`）：生成随机基础物种（测定用）；`CanPlaceInMicrobeStage`（`374-379`）过滤只能在宏观阶段摆放的器官。

### 3.6 命名、着色与属级划分

`MutationLogicFunctions`（`src/auto-evo/mutations/MutationLogicFunctions.cs`）：

- `NameNewSpecies(random, newSpecies, parentSpecies)`（`14-42`）：若新种与父种"器官集合对称差 < `DIFFERENCES_FOR_GENUS_SPLIT`(1)"则沿用父属名（`keepGenus`），否则用 `NameGenerator.GenerateNameSection(random)` 生成新属名；种加词始终重新生成（`GenerateNameSection(random, true)`）。`MicrobeSpeciesIsNewGenus`（`136-144`）计算两物种 `OrganelleDefinition` 集合的 `|并| - |交| >= 1` 即新属——即**只要器官种类有哪怕一个不同就换属名**（因此"属"的粒度非常细）。
- `ColourNewMicrobeSpecies`（`44-76`）：若父种是玩家物种，颜色偏移 `random.Next(0.25, 0.75)` 取模；否则每通道偏移 `(rand-0.5) * AUTO_EVO_COLOR_CHANGE_MAX_STEP` 并 clamp [0,1]。
- `ColourNewMulticellularSpecies`（`78-134`）：在物种色基础上，第一个细胞类型沿用物种色，其余细胞类型各加 `±0.25..0.75` 的通道偏移（乘颜色变化最大步长），保证多细胞不同细胞类型肉眼可区分。
- 命名/着色只发生在 `FinalApply` 确认保留后（`ModifyExistingSpecies.cs:302-317`），所以被剪枝的突变体不会浪费随机流与内存。

### 3.7 多细胞化与跨阶段物种形成

- `AttemptBecomingMulticellular(baseMicrobeSpecies)`（`ModifyExistingSpecies.cs:671-700`）：玩家物种不生成（`674-675`）；**唯一条件是拥有 Binding Feature 的器官**（注释：局内"5 个细胞殖民地"的要求可视为随时满足）；调用 `GenerateMulticellularVersion(true, ...)` 克隆出多细胞版本并 `OnAttemptedInAutoEvo(true,false)`。生成的多细胞版本之后同样走 `GenerateMutations`（`trueParent` 设为原单细胞种）。
- 跨阶段判定在 `RegisterNewSpecies`：`bestSpecies.Species.GetType() == extinct.GetType()` 才"就地变异"，否则 `AddNewSpecies(..., extinct, inheritingPopulation: true)`（`RegisterNewSpecies.cs:76-96`）——即单细胞灭绝时，其最佳多细胞突变体**继承其人口**成为新物种；`AddNewSpecies` 里通过 `TransferMigrationsBetween` 把父种的迁移记录转给新种（`RunResults.cs:264-312`、`786-797`）。
- 多细胞物种之后可进一步由 `GameWorld.ChangeSpeciesToMulticellular`（`GameWorld.cs:871` 附近）/宏观阶段的 `ChangeSpeciesToMacroscopic`（`GameWorld.cs:897` 附近）推进到宏观物种；宏观物种不再参与 Miche（见 §6.4）。

---


## 4. 物种模型：基因、行为与适应度映射

### 4.1 Species 基类（字段与生命周期）

`Species`（`src/general/Species.cs`）是 Microbe/Multicellular/Macroscopic 的共同基类（`MacroscopicSpecies` 继承链见 §6.2）。关键字段：

| 成员 | 类型 | 语义 / 锚点 |
|---|---|---|
| `ID` | `uint` | 唯一数字 ID；旧版用字符串序号，现为数值（`Species.cs:52-61`） |
| `Genus` / `Epithet` | `string` | 双名法名称（`63-64`） |
| `InitialCompounds` | `Dictionary<Compound,float>` | 出生时携带的化合物（`34-37`） |
| `BaseReproductionCost` / `TotalReproductionCost` | 只读字典 | 懒计算并缓存；基类=氨 16+磷酸 16（`MICROBE_REPRODUCTION_COST_BASE_AMMONIA/PHOSPHATES`，`Species.cs:537-553`、`Constants.cs:1026-1028`） |
| `AutoEvoAttemptCache` | `int` | Auto-Evo 专用缓存编号；每次 `OnAttemptedInAutoEvo(refreshCache:true)` 分配新值（`66-71`、`240-247`）；0 保留为"无效" |
| `SpeciesColour` | `Color` | 物种颜色；`GUIColour` 强制 alpha=1（`73-87`） |
| `Obsolete` | `bool` | 跨阶段转换后旧对象标记（`89-94`） |
| `Behaviour` / `ModifiableBehaviour` | `BehaviourDictionary` | 5 维行为，默认全 100、上限 400（`99-101`；`BehaviourDictionary.cs`） |
| `Population` | `long` | 全局人口（仅由 `SetPopulationFromPatches` 重算，`103-111`、`256` 起） |
| `Generation` | `int` | 世代；玩家在编辑器推进，Auto-Evo 在变异/分裂生效时+1，未变的 AI 种不随每轮+1（`113-118`） |
| `PlayerSpecies` | `bool` | 玩家物种标志；`BecomePlayerSpecies()`（`334-337`） |
| `PlayerGamete` | `GameteType` | 玩家"性别"设置（`128`） |
| `Endosymbiosis` | `EndosymbiosisData` | 内共生进度（`130`） |
| `Tolerances` | `EnvironmentalTolerances` | 温度、压力、氧气、UV 四项耐受（`132-137`） |
| `StageForDisplay` | `Stage` | 展示用阶段（`158-162`） |
| `IsExtinct` | `bool` | `Population <= 0`（`164`） |

核心方法：

- `OnEdited()`（`208-212`）：轻量 `OnAttemptedInAutoEvo(false)`；子类可扩展（如重算布局/特化）。
- `OnAttemptedInAutoEvo(refreshCache, updateInitialCompounds = true)`（`228-248`）：清空繁殖成本缓存；若 `updateInitialCompounds=false` 仅清空 `InitialCompounds`（Auto-Evo 内部候选省成本）；`refreshCache=true` 才换新的 `AutoEvoAttemptCache`（否则缓存号保持不变，避免复用的缓存失效）。子类覆盖：`MicrobeSpecies` 重算 `CellTypeSpecializationBonus`、初始化合物（true 时）、细菌标记、填充时间缓存（`MicrobeSpecies.cs:261-278`）；`MulticellularSpecies` 重算每个细胞类型的特化、体型惩罚缓存、初始化合物（`MulticellularSpecies.cs:507-532`）。
- `ApplyMutation(mutation)`（`301-329`）：把突变体的 `InitialCompounds`、`Behaviour`、`SpeciesColour` 就地写入本物种，**不复制名称、内共生、AutoEvoAttemptCache**；子类再复制结构（`MicrobeSpecies.cs:398-420` 替换全部器官；`MulticellularSpecies.cs:706` 起替换细胞/布局）。
- `ClonePropertiesTo`（`481-501`）用于 Auto-Evo 克隆（复制 InitialCompounds、Behaviour、Endosymbiosis、Tolerances、颜色、人口、世代、ID；**不复制 PlayerSpecies**）；`CopyDataToConvertedSpecies`（`456-476`）用于跨阶段转换（保留 PlayerSpecies、内共生对象引用、耐受度、人口、世代）。
- `ScalePopulationByType`（`172-183`）：细胞/多细胞物种的显示人口乘 `MICROBE_POPULATION_MULTIPLIER = 1e12`（`Constants.cs:1328`），即内部 1 个"人口单位"代表万亿个体——这是"人口数字"与"能量/成本"量纲的关键约定。
- `GetPredationTargetSizeFactor()`（`417`）：微生=器官数（`MicrobeSpecies.cs:422-425`）；多细胞=全部细胞器官数之和（`MulticellularSpecies.cs:825-847`）；用于捕食能量 `猎物人口 × 目标因子 × 0.1`。

### 4.2 MicrobeSpecies

字段/属性（`src/microbe_stage/MicrobeSpecies.cs`）：

| 成员 | 说明 | 锚点 |
|---|---|---|
| `Organelles` | `OrganelleLayout<OrganelleTemplate>`；`ModifiableOrganelles` 同引用 | `67-69` |
| `MembraneType` | 膜类型（细胞壁决定不可吞噬） | `MembraneType`（存档读写 `197`） |
| `MembraneRigidity` | 膜刚性 [-1,1]（影响速度/HP） | `55`、`198` |
| `IsBacteria` | 是否有细胞核；影响体型缩放与初始葡萄糖 | `48`、`229-240` |
| `BaseSpeed` | `CalculateSpeed(Organelles, MembraneType, MembraneRigidity, IsBacteria, CellTypeSpecializationBonus)` | `80-82` |
| `BaseRotationSpeed` | 由 `CalculateRotationSpeed` 缓存 | `84`、`590-594` |
| `BaseHexSize` | 所有器官 `HexCount` 之和；细菌 × `BACTERIA_CELL_SCALE(0.5)` | `92-111`、`Constants.cs:117` |
| `NominalStorageCapacity` | `GetTotalNominalCapacity(Organelles, CellTypeSpecializationBonus)` | `126-127` |
| `StorageCapacities` | `(Nominal, Specific)` 元组，每次访问重算（TODO 预计算） | `129-141` |
| `CanEngulf` | `!MembraneType.CellWall` | `143` |
| `CellTypeSpecializationBonus` | 特化倍率（≥1），由 Simpson 指数算出 | `163`、`265-266` |

`UpdateInitialCompounds()`（`287-365`）：

- 用固定 biome `"speciesInitialCompoundsBiome"`（TODO #5446：与真实 Patch 无关）和中性耐受（`Health/Osmoregulation/ProcessSpeed=1`，仅按氧气/UV 抗性算滑块渗透修正）运行 `ProcessSystem.ComputeCompoundBalance`（不启用特化、`CompoundAmountType.Biome`、`ignoreCellType=false`）。
- `giveBonusGlucose = Organelles.Count <= FULL_INITIAL_GLUCOSE_SMALL_SIZE_LIMIT(3) && IsBacteria`；小肠菌直接给满"储存容量"的葡萄糖（`317`、`338-342`）。
- 其余化合物：跳过 `!CanBeInitialCompound` 与气体（`327-332`）；容量 = 特定容量 + 名义容量；若该化合物有消耗，初始量 = `|Consumption| * INITIAL_COMPOUND_TIME(40)`，上限为容量（`351-357`）；无任何化合物时兜底 `Glucose=0`（`360-364`）。
- 目的：**保证出生时按"消耗×40 时间单位"配给**，让新个体在找不到食物时也能活过一段缓冲；同时避免光合者因"自产葡萄糖抵消"而出生零葡萄糖（注释 `289-293`）。

`CalculateTotalReproductionCost()`（`576-588`）：基类氨/磷酸成本 + 所有器官 `InitialComposition` 的 `Merge`（即器官结构所需化合物）——`ReproductionCompoundPressure` 的除数正是 `TotalReproductionCost[phosphate/ammonia] * 0.2`。

`GenerateMulticellularVersion(initialBlob, ...)`（`430-492`）：创建同 ID/属名/加词的多细胞物种；`calledFromAutoEvo=true` 用 `ClonePropertiesTo`，否则 `CopyDataToConvertedSpecies`；把原微生种转为第一个 `CellType`；`initialBlob=true` 时生成 3 细胞 L 形（`(0,0)、(-1,1)、(1,0)`）布局，Auto-Evo 调用时使用 `AlgorithmQuality.Low` 转换布局，并清空 editor 布局（注释 `477-480`）。

### 4.3 MulticellularSpecies 与宏观物种

`MulticellularSpecies`（`src/multicellular_stage/MulticellularSpecies.cs`）：

- `CellTypes`（`List<CellType>`）、`ModifiableCellTypes`；`GameplayCells`/`EditorCells` 两套 `IndividualHexLayout<CellTemplate>`；`ReproductionMethod`（`MassBudding`、`Spores`、`Gametes`、`Budding` 等枚举，见 `MulticellularReproductionMethod`）；`MassBuddingCellCount`、孢子/配子细胞类型等。
- `BaseHexSize`：按全部细胞类型/布局汇总的 hex 数（`GetPredationTargetSizeFactor` 则是全部器官数，`825-847`）。
- `CalculateBaseReproductionCost()`（`1293-1322`）：`multicellCost = 基类成本 * MULTICELLULAR_BASE_REPRODUCTION_COST_MULTIPLIER(1.6)`；`fromCellsMultiplier = cellCount * MULTICELLULAR_BASE_REPRODUCTION_COST_MULTIPLIER_PER_CELL(0.08)`；最终 `multicellCost + fromCellsMultiplier * multicellCost`，即**基础繁殖成本随细胞数线性加成 8%/细胞**。
- `CalculateTotalReproductionCost()`（`1324-1351`）：基类 + 每个细胞 `CalculateTotalComposition()` 的合并。
- `UpdateInitialCompounds()`（`567` 起）：用 `speciesInitialCompoundsBiome` 对**前 `initialCellCount` 个细胞**（MassBudding 时为 `MassBuddingCellCount`，否则 1）调用 `ComputeCompoundBalance`，`initialCellCount` 个细胞的储存容量累加作为总容量；仅编辑器布局存在时优先用 `ModifiableEditorCells`（Auto-Evo 用），否则 `GameplayCells`。
- `CalculateSizePenaltyMultiplier(worldSettings)`（`944-947`）→ `CellBodyPlanInternalCalculations.CalculateSizePenaltyMultiplier`（`src/multicellular_stage/CellBodyPlanInternalCalculations.cs:327-369`）：
  - `extraHexes = totalHexCount - ORGANISM_SIZE_PENALTY_FREE_HEXES(50)`；若 ≤0 → 倍率 1；
  - `strength = extraHexes * ORGANISM_SIZE_PENALTY_PER_HEX(0.0003) * exp(extraHexes / ORGANISM_SIZE_PENALTY_EXPONENTIAL_SCALE(1500))`；
  - `multiplier = max(exp(-strength * sizeCostMultiplier), 0.01)`；`sizeCostMultiplier` 由难度决定（玩家/ AI 可不同，`Species.GetSizeCostMultiplier`，`Species.cs:343-346`；`WorldGenerationSettings.cs:457-459` 目前玩家与 AI 相同）。
- 特化加成：`GetTotalSpecializationBonus(cellIndex, cellType, worldSettings)` = 细胞类型特化 × 相邻加成 × 体型惩罚倍率（`924-929`）；平均特化 `CalculateAverageSpecialization`（`854-869`）用于展示/宏观化门槛。
- 多细胞捕食工具原始分（`SimulationCache.CalculateMulticellularPredationToolsRawScores`，`1337` 起）：同样跨细胞累加器官工具，并乘 `sizePenalty`（`1355`）；与单细胞相比"每细胞都算"，所以体型大既带来吞吐也带来惩罚。

### 4.4 行为 5 维在评分中的映射

`BehaviourDictionary` 默认值（`src/general/BehaviourDictionary.cs`）：`Activity=100, Aggression=100, Opportunism=100, Focus=100, Fear=100`；`MAX_SPECIES_*` 均为 400（`Constants.cs` 相关行）。`ChangeBehaviorScore` 可把每维在 [0,400] 内改动。

| 行为 | 采集类压力（Cloud/Chunk/Reproduction） | 能耗压力 | 捕食评分管线 | 移动/其它 |
|---|---|---|---|---|
| `Activity` | `(Activity/400)^0.4` 活性因子；夜间活动项 `Activity/340`（`AI_ACTIVITY_TO_BE_FULLY_ACTIVE_DURING_NIGHT`） | `inactivity = 1-(A/400)^1.2`，活动越高静止能耗占比越低但活动能耗越高 | `activityScore = (A/400)^0.5`（捕食者的 chase 与毒素）；`MichePopulation` 个体成本 `TotalMovement * A/400` | `TemperatureSessility` 直接 `A/400`；`RepairAtpDeficit` 以 `A >= SESSILE_ACTIVITY_THRESHOLD` 判定是否移动 |
| `Focus` | `(Focus/400)^0.4` 乘采集；云/块有额外 `1 + focus^0.4 * MAX_FOCUS_*_BONUS` | `focusScore=(F/400)^1.2`，降低"非活跃"比例并放大冲刺能耗 | `focusScore = F/400`，`catch *= 1+focusScore`；猎物 focus 越高越易被抓 | — |
| `Aggression` | 采集惩罚 `1 - Agg/400 * MAX_AGGRESSION_GATHERING_PENALTY(0.1)` | 降低 inactivity（`1 - agg^1.5 * 0.8`），提高能耗 | `aggression^0.5` 作为综合捕食乘数；猎物 `(1 - preyAggression)` 影响逃跑速度与防御 | `PredatorRoot`：`Aggression==0` 直接 0； prey 高攻击会抵消逃跑收益 |
| `Fear` | 采集惩罚 `1 - Fear/400 * MAX_FEAR_GATHERING_PENALTY(0.0)`（常量目前为 0，即无惩罚） | `1 - fear^1.5 * AUTO_EVO_MAX_FEAR_ENERGY_PENALTY(0.005)` | 猎物速度 `× preyFearScore`（越怕跑得越快）；防御 pilus `× preyFearScore` | — |
| `Opportunism` | 采集惩罚 `1 - Opp/400 * MAX_OPPORTUNISM_PENALTY(0.05)`；能吞块时乘 `1 + (Opp/400)^0.5 * 0.4` | — | 捕食乘数 `1 + opportunism^(0.5*0.4)`；猎物 opportunism 越高越容易被抓（`claim` 惩罚） | 捕食者 `GetEngulfingCapability` 不直接依赖 |

（表中 `400` 即 `MAX_SPECIES_ACTIVITY/AGGRESSION/OPPORTUNISM/FOCUS/FEAR`；`Constants.cs:1562` 附近。）

### 4.5 环境耐受度模型

`MicrobeEnvironmentalToleranceCalculations`（`src/microbe_stage/MicrobeEnvironmentalToleranceCalculations.cs`）：

- 物种自带 `EnvironmentalTolerances`：`PreferredTemperature`、`TemperatureTolerance`、`PressureMinimum`、`PressureTolerance`、`OxygenResistance`、`UVResistance`；器官可额外修正（`ApplyOrganelleEffectsOnTolerances`，`111-211`），多细胞还按细胞布局/体型惩罚修正（`ApplyCellEffectsOnTolerances`，`327` 起）。
- `CalculateTolerancesInternal`（`484-720`）逐项算 4 个分：
  - **温度**：若 `patchTemperature` 超出 `[Preferred ± Tolerance]`，偏差 > `TOLERANCE_MAXIMUM_SURVIVABLE_TEMPERATURE_DIFFERENCE` 得 0，否则 `1 - |Δ| / maxΔ`；在范围内且耐受带 ≤ `TOLERANCE_PERFECT_THRESHOLD_TEMPERATURE` 时按"完全适应"给 `1 + PERFECT_TEMPERATURE_SCORE * (1 - 带/阈值)`（可 >1）；否则得 1；
  - **压力**：`patchPressure` 高于 `PressureMinimum+PressureTolerance` 或低于 `PressureMinimum` 同理给 `1 - 偏差/最大可存活差`；范围内且带 ≤ 完美阈值给 `1 + PERFECT_PRESSURE_SCORE*(...)`；
  - **氧气**：`OxygenResistance < requiredOxygenResistance` 时 `1 - PerfectOxygenAdjustment`，否则 1；
  - **UV**：同理 `1 - PerfectUVAdjustment`；
  - `OverallScore = (T+Pr+O+UV)/4`；若存在"略微不适"且四舍五入后仍 ≥1，则把各项 clamp 到 1 再平均，若还 ≥1 则对不满足的氧气/UV 再减调整量，确保**"未完美适应不能拿满分"**（`664-702`）。
- `ResolveToleranceValues`（`382-465`）把 `ToleranceResult` 转成实际倍率：
  - 温度 <1：`ProcessSpeedModifier *= max(TEMP_SPEED_MIN, T)`，`OsmoregulationModifier *= min(TEMP_OSM_MAX, 2-T)`，`HealthModifier *= max(TEMP_HEALTH_MIN, T)`；>1 只给速度 buff；
  - 压力同理（速度/渗透/健康）；氧气/UV <1 只影响健康与速度下限；
  - `SliderOsmoregulationAdditionalModifier = CalculateSliderOsmoregulationModifier(OxygenResistance, UVResistance)`（`363` 起）——这是玩家编辑器"渗透调节滑块"与耐受挂钩的修正项，Auto-Evo 评能量时也传 `SliderOsmoregulationAdditionalModifier`（`SimulationCache` / `ProcessSystem.ComputeEnergyBalanceSimple` 调用处）。
- `EnvironmentalTolerancePressure` 的 `Score = OverallScore`，权重 3；`ModifyEnvironmentalTolerance` 突变按各项 MP 单价（温度 1、温度耐受 4、氧气 150、压力 2e-6/1e-5，`Constants.cs:2348-2368`）把耐受推向目标，并带 `AUTO_EVO_TOLERANCE_PERFECT_CHANCE_*` 概率直接完美化（`ModifyEnvironmentalTolerance.cs`）。
- `EnvironmentalTolerancePressure` 只要求"当前 Patch 内适应"，所以自动物种会逐步适应所在 Patch 的环境（温度/压力/氧气/UV），跨 Patch 迁移后再变异；这也是为什么 `Tolerances` 是 Auto-Evo 的可遗传数值而非"免疫表"。

### 4.6 代谢与能量平衡公式

`ProcessSystem` 的简化能量平衡（`src/microbe_stage/systems/ProcessSystem.cs`）：

- `ComputeEnergyBalanceSimple(organelles, biome, tolerances, specializationFactor, membrane, isPlayer, worldSettings, amountType, supplyLimits, cache)`（`255` / `311` 重载）：遍历器官，`CalculateOrganelleProcessATPBalance`（`ProcessSystem.cs:630`）计算每个器官的 ATP 产/耗（受 `speedModifier = tolerances.ProcessSpeedModifier * specializationFactor` 影响）；`TryGetMovementCostForOrganelle`（`1229`）给出鞭毛 6/肌动蛋白 12/轴突 12（`Constants.cs:269/288/293`）；纤毛每根 `CILIA_ENERGY_COST=2`（`Constants.cs:350`）；hex 数累加。
- `FinalizeSimplePartOfEnergyBalance`（`1161-1222`）：
  - `baseMovement = BASE_MOVEMENT_ATP_COST(1.0) * hexCount`（`Constants.cs:240`）；
  - 若 `includeMovementCost`：`TotalMovement += movementATPConsumption + baseMovement`，否则 `TotalMovement = -1`（表示"不考虑移动"）；
  - `osmoregulation = ATP_COST_FOR_OSMOREGULATION(1.0) * hexCount * membrane.OsmoregulationFactor`（`Constants.cs:1295`）；
  - `osmoregulation *= tolerances.OsmoregulationModifier + tolerances.SliderOsmoregulationAdditionalModifier`；
  - 若玩家：`EnergyCostMultiplier` 乘到渗透、移动、BaseMovement、Flagella、Actomyosin、Cilia、Axon（`1192-1203`）；
  - `TotalProduction += processATPProduction`；`TotalConsumptionStationary += processATPConsumption + osmoregulation`；`TotalConsumption = stationary + (includeMovementCost ? TotalMovement : 0)`；`FinalBalance = production - consumption`；`FinalBalanceStationary = production - stationary`。
- `SimulationCache.GetEnergyBalanceForSpecies(species, biome)`（`SimulationCache.cs:183-270`）：单细胞直接 `ComputeEnergyBalanceSimple(..., CompoundAmountType.Average, GetSelfSupplyLimits(species, biome), this, cached)`；多细胞对每个细胞类型与 `EditorCells` 数量加权累加，`totalSpecializationBonus *= sizePenalty`；结果缓存在 `Dictionary`（键见 §11）。
- `MichePopulation.CalculateIndividualCost`（`MichePopulation.cs:71-83`）：`TotalConsumptionStationary + TotalMovement * Activity / 400`；`TotalMovement` 为 -1 时（若 `includeMovementCost=false`）不会出现在 Auto-Evo 路径（Auto-Evo 用默认 `includeMovementCost=true`）。
- **特化（Simpson 指数）**（`MicrobeInternalCalculations.cs:1067-1109`）：`concentration = Σ n_i(n_i-1) / N(N-1)`（N=非细胞核器官 hex 总数，`n_i` 同种器官 hex 数）；`bonus = 1 + concentration * 0.5`；若有细胞核则 `strength` 不按体积缩放并额外 `× CELL_SPECIALIZATION_NUCLEUS_MULTIPLIER(2)` → `1 + concentration * 0.5 * 2 = 1 + concentration`；无核时 `strength *= min((N-1)/CELL_SPECIALIZATION_STRENGTH_FULL_AT(10), 1)`。即**单一种类器官越集中，特化越高**，但需至少 2 hex；细胞核使特化上限翻倍。
- **速度**（`MicrobeInternalCalculations.cs:304-345, 1159-1240`）：`speed = force / mass`。`force = CalculateMovementForce(...)` = `CalculateBaseMovement`（基础 `BASE_MOVEMENT_FORCE=900` + `clamp(hexCount-2, 0, 38) * BASE_MOVEMENT_PER_HEX(130)`；乘 `membrane.MovementFactor - rigidity * MEMBRANE_RIGIDITY_BASE_MOBILITY_MODIFIER(0.1)`；非细菌再 `× EUKARYOTIC_MOVEMENT_FORCE_MULTIPLIER(2.5)`） + `organelleThrust`（运动器官按朝向投影到最佳方向的推力累加：鞭毛 `FLAGELLA_BASE_FORCE(20) * Movement.Momentum`，带升级再加 `FLAGELLA_MAX_UPGRADE_FORCE(15) * LengthFraction`，真核同样 ×2.5；`organelleThrust *= totalSpecializationBonus`）。`mass` 由膜形状/密度（或 `EstimateShapeMass` 近似：凸包/列扫描）。`CalculateRotationSpeed`（`374-408`）用转动惯量近似 + 纤毛因子，**数值越大转得越慢**（捕食管线里 `rotationModifier = min(1, 1.5 - speed*1.45)` 与此一致）。

### 4.7 自供给求解器 SelfSupplySolver

`SelfSupplySolver`（`src/microbe_stage/SelfSupplySolver.cs`）解决"过程输入不在环境里、但物种自己能合成"的情况（如光合作用产葡萄糖后供糖酵解）：

- 常量：`MAX_ITERATIONS = 100`、`CONVERGENCE_THRESHOLD = 0.00001f`、`SHARED_POOL_GROUP = -1`（`34-42`）。
- `Begin(biomeConditions)` 清空状态（`113-126`）；`AddOrganelles(organelles, speedModifier, group)`（`138-147`）或 `AddProcess`（`180-235`）注册过程：相同 `(Process, group)` 的条目合并 BaseSpeed；对每个非 ATP 输入，若环境不可用（`IsInputCompoundAvailableInBiome`），按 `CompoundDefinition.CanBeDistributed` 决定池分组——可分配化合物用全生物共享池 `-1`，否则只用本组（细胞类型）池（`214-229`）。
- `AddStorageBuffer(compound, ratePerSecond)`（`252-259`）：把储存缓冲按速率加入共享池；`AddStorageBuffersFromDaySurplus`（`300-349`）把"白天盈余 × 白昼秒数"截断为"容量"，再除以夜晚秒数得到夜间可用速率（白昼/夜晚由 `worldSettings.DayLength * DaytimeFraction` 得到）；`SolveCurrentWithStorage`（`411-424`）先无缓冲解一次，再加缓冲解一次。
- `Solve(amountType, result)`（`435-472`）：
  1. `UpdateEntrySpeeds`：`entry.Speed = BaseSpeed * CalculateEnvironmentalSpeedFactor(process, biome, amountType)`（温度/光照等环境输入对速度的系数，`508-518`）；
  2. `ResolveOutputsAndDemands`：清池需求/产出，按过程输出匹配池，累加 `Demand += 输入量 * Speed`（`520-568`）；
  3. 初始化：**有输入的过程 Limit=0，无输入过程 Limit=1**——注释说明"这样闭环（没有外部来源的过程互相供给）不会自持"（`446-455`）；
  4. 迭代至多 100 次：`UpdatePoolSupply`（池产出 = Σ 输出量×Speed×Limit；`SupplyFraction = min(1, (Production + StorageBuffer) / Demand)`，`474-481`、`570-604`）→ `UpdateEntryLimits`（一个过程的 Limit = 其所有输入池 SupplyFraction 的最小值；返回所有 Limit 变化最大值，`610-645`）；`< 1e-5` 则收敛；
  5. `WriteResults`（`647-724`）：写每组过程 Limit/限制化合物、每池 Production/Demand/StorageBuffer/Shared；并算生物级"速度加权平均 Limit"与最小 Limit（多细胞不同细胞类型可能有不同共享限制）。`SelfSupplyLimits` 被 `ProcessSystem.CalculateProcessMaximumSpeed` 重载（`840-857`）用来把 `speedModifier * limit.Limit` 作为过程速度上限，也被 `SimulationCache.GetSelfSupplyLimits` 缓存。
- `SolveDayAndNightDrain`（`384-393`）：白天用 `CompoundAmountType.Biome` 解，夜间用 `Minimum` + 无限储存解，用于"夜间消耗储存"的分析/UI。

[归纳] 这是 Thrive 把"细胞器过程网络"变成可判定问题的关键组件：它把"自产自销的闭环"显式判为不可持续（初始 Limit=0 再迭代抬升），而真实由环境提供输入的"开环"过程直接全速；`SelfSupplyLimits` 的 `Demand`、`Production` 又反过来被 `MaintainCompoundPressure` 用作自给分数。对自研模拟的启发是：**多资源转化系统必须防止"无中生有"的循环，并把自给率作为可评分中间量**。

---


## 5. 微生物模拟（microbe_stage）与环境

### 5.1 化合物与过程的数据驱动

- `Compound` 是 `ushort` 枚举（`simulation_parameters/microbe_stage/Compound.cs:16-60`）：`Invalid=0, ATP=1, Ammonia=2, Phosphates=3, Hydrogensulfide=4, Glucose=5, Oxytoxy=6, Mucilage=7, Iron=8, Oxygen=9, Carbondioxide=10, Nitrogen=11, Sunlight=12, Temperature=13, Radiation=14, Luciferase=15, LastInbuiltCompound=15, MaxInbuiltCompound=8096, FirstCustomCompound=8097, MaxCompoundType=65535`；注释说明"新增值只能追加、不可删除；16 位以节省大量化合物数据的空间"。
- `CompoundDefinition`（`simulation_parameters/microbe_stage/compounds.json` 加载，15 个条目：atp、ammonia、phosphates、hydrogensulfide、glucose、oxytoxy、mucilage、iron、oxygen、carbondioxide、nitrogen、sunlight、temperature、radiation、luciferase）：字段含 `Volume`、`IsCloud`、`IsAlwaysUseful`、`IsEnvironmental`、`CanBeDistributed`（决定 SelfSupply 池分组）、`CanBeInitialCompound`、`Digestible`、`Colour`/`BarColour`、`IconPath`（`compounds.json` 头部；`CompoundDefinition.cs`）。
- `BioProcess`（`src/microbe_stage/BioProcess.cs`）：`Name`、`Inputs`/`Outputs`（`CompoundDefinition → float`，JSON 临时用 `Compound` 枚举键反序列化）、`IsMetabolismProcess`、运行时分配 `ProcessId`（非持久化，`ProcessId` 注释 `28-33`）。`bio_processes.json` 共 **29** 个过程，例如 `respiration`（氧 1 + 葡萄糖 0.10 → ATP 70 + CO2 1）、`glycolysis`（葡萄糖 0.006 → ATP 2）、`photosynthesis`、各类毒素合成（cytotoxin/oxytoxy/macrolide/channelInhibitor/oxygenInhibitor + bacterial 变体）、`nitrogenFixing`/`nitrogenaseReaction`、`chemoSynthesis`、`chromatophore_photosynthesis`、`iron_chemolithoautotrophy`、`thermosynthesis`、`ferrosynthesis`、`radiosynthesis`、`luciferaseSynthesis` 等。
- `organelles.json` 共 **32** 个器官（含 pilus、flagellum、nucleus、mitochondrion、vacuole、chemosynthesizing proteins、chromatophore、thermosynthase、radiolysis 等）。字段示例（`organelles.json` 头部 pilus）：`MPCost=30`、`InitialComposition{ammonia:1, phosphates:1}`、`Hexes`（六边形坐标列表）、`Processes`、`FeatureTags`（如 `Pilus`、`Binding` 等，决定行为/耐受/基因策略过滤）、`Density`、`RelativeDensityVolume`、`UnlockConditions`、`Upgrades`、`AvailableUpgrades`（含 `MPCost`、`ToxinType` 等）。
- `biomes.json` 共 **14** 个生物群系（default/Epipelagic、aavolcanic_vent、tidepool、bathypelagic、abyssopelagic、mesopelagic 等），含 `Background`、`Sunlight`、`EnvironmentColour`、`WaterCurrents`，以及 `Conditions`（`Compounds`、`Chunks`、`Pressure` 等，对应 `Biome`/`BiomeConditions`）。
- `membranes.json` 6 种膜（single、double、cellulose、chitin、calciumCarbonate、silica），字段含 `OsmoregulationFactor`、`MovementFactor`、`Hitpoints`、`CellWall`（是否禁吞噬）等；`enzymes.json` 4 种酶（lipase、cellulase、chitinase、rusticyanin）；`meteors.json` 6 种陨石。

### 5.2 ProcessSystem 的实时与离线计算

`ProcessSystem`（`src/microbe_stage/systems/ProcessSystem.cs`，1616 行）同时承担"局内实时过程结算"与"编辑器/Auto-Evo 的静态平衡计算"：

- 系统特性（`ProcessSystem.cs:33-38`）：`[RunsAfter(typeof(CompoundAbsorptionSystem))]`、`[RunsBefore(typeof(OsmoregulationAndHealingSystem))]`、`[RunsBefore(typeof(MicrobeMovementSystem))]`、`[ReadsComponent(typeof(MicrobeEnvironmentalEffects))]`、`[RunsOnMainThread]`、`[RuntimeCost(26)]`。即每帧主线程运行、读环境效果、在吸收之后/渗透与运动之前结算。
- 静态 API：`CalculateProcessMaximumSpeed(process, speedModifier, biome, pointInTimeType, requireInputCompoundsInBiome)`（`710-827`）：
  - `speedFactor = 1`；若 `requireInputCompoundsInBiome`，任一非 ATP 输入在环境中不可用 → `speedFactor = 0`（`719-733`）；
  - 环境输入（`Compound.IsEnvironmental`，如阳光/温度）：`CalculateEnvironmentalInputRate`（`1282-1288`）：温度用 `CalculateTemperatureEffect` = `clamp(t / 100, 0, 2 - t/100)`（`1021-1026`，最适 100°C），其余用 `availableInEnvironment / inputAmount`；`efficiency *= availableInEnvironment`（记录为 Efficiency）；`speedFactor *= availableRate`；
  - `speedFactor *= process.Rate * speedModifier`；写 `WritableInputs`/`WritableOutputs`（非环境输入×speedFactor、输出×speedFactor、ATP 产耗）；返回 `ProcessSpeedInformation`（`CurrentSpeed`、`Efficiency`、`WritableLimitingCompounds`、`AvailableAmounts`、`AvailableRates`、`WritableFullSpeedRequiredEnvironmentalInputs`）。
  - 重载 `CalculateProcessMaximumSpeed(process, speedModifier, biome, pointInTimeType, SelfSupplyLimits?)`（`840-857`）：有 `SelfSupplyLimits` 时用 `speedModifier * limit.Limit * version`，把自供给限制乘进速度上限。
- 实时 `RunProcess`（`1412-1616`）：
  - 计算 `spaceConstraintModifier`：输入可用量不足时，按 `neededModifier = spaceConstraintModifier * (available / removed)` 缩小本步速度，仅当 `neededModifier > Constants.MINIMUM_RUNNABLE_PROCESS_FRACTION(1e-5)` 才接受，否则不跑；输出侧容量不足同理（`1468-1545`）；
  - `totalModifier = effectiveRate * environmentModifier * spaceConstraintModifier * process.SpeedMultiplier`（`1565`）；若 `isATPProducer` 且 `ATPProductionSpeedModifier != 0`，乘该修正（<0 时停止，`1568-1579`）——这是"缺氧/抑制"或调试开关用的系数；
  - 然后按 `Inputs` 扣化合物、`Outputs` 加化合物；失败时记录统计并返回（`1583-1616`）。
- `Update(...)` 查询（`1298` 起）：每实体的 `overallSpeedModifier` 来自 `MicrobeEnvironmentalEffects.ProcessSpeedModifier`（耐受度解析结果）；先校验 NaN/Infinity/负值兜底为 1（`1310-1317`，注释 #5928）；再对每个 `TweakedProcess` 调 `RunProcess`（带 `delta`）。
- 重要区分：**Auto-Evo 不运行 `ProcessSystem.RunProcess`**，只复用其静态 `ComputeEnergyBalanceSimple`/`ComputeCompoundBalance`/`CalculateProcessMaximumSpeed`；因此 Auto-Evo 的模型是"稳态连续流"，局内是"每帧有限库存流"。

### 5.3 环境条件与昼夜

`BiomeConditions`（`src/microbe_stage/BiomeConditions.cs`）：

- 四类化合物视图 + 基础表（`BiomeConditions.cs:43-61`、`88-124`）：`CurrentCompoundAmounts`（局内实时变化）、`AverageCompounds`（日均）、`MaximumCompounds`（长期可达到的最大值，**不是**一天内的最大）、`MinimumCompounds`（一天内的最小）各由 `DictionaryWithFallback<Compound, BiomeCompoundProperties>` 包装并回退到 `compounds`（长期基础值）；`Compounds` 是只读长期值，`ChangeableCompounds` 是它的可改视图（注释要求：改动后要同步更新 `AverageCompounds`，优先用 `ModifyLongTermCondition`/`ApplyLongTermCompoundChanges`）；`CombinedCompounds` 把环境化合物与块含化合物合并（`130` 起）；`Chunks`（`Dictionary<string, ChunkConfiguration>`）、`Pressure`（默认 101325，`75`）、`StartingTemperatureValue`/`StartingSunlightValue`（`ApplyPatchEnvironmentVariation` 记录，`1034-1035`）。
- `CompoundAmountType`（`src/general/CompoundAmountType.cs:9-43`）：`Current`、`Maximum`（跨百万年尺度，不用于局内）、`Minimum`、`Average`（日均）、`Biome`（模板/长期条件，Auto-Evo 主用）、`Template`。昼夜变化时 `Current` 随游戏内时刻插值，`Average`/`Biome` 不变——Auto-Evo 评能量用 `Average`，世界长期演化改 `Biome`。
- `BiomeCompoundProperties` 字段：`Density`、`Amount`、`Ambient`（如光照/温度是环境量，云化合物主要用 Density×Amount）；`ChunkConfiguration`：`Size`、`Density`、`Compounds`、`ChunkScale`、`Dissolves`、`VentAmount`、`Damage` 等（`ChunkConfiguration.cs`）。
- `DayNightCycle`（`src/general/DayNightCycle.cs`）：
  - `DayLightFraction = max(1 - daytimeMultiplier * (FractionOfDayElapsed - 0.5)^2, 0)`，`daytimeMultiplier = 2^(2 / daytimeFraction)`（`78-82`、`167-170`）；默认 `DaytimeFraction` 0.5、`DayLength` 180s（`Constants.DEFAULT_DAY_LENGTH=180`，`Constants.cs:34`；`WorldGenerationSettings.cs:305-316`）；
  - 平均光照为上述抛物线的定积分（解析式 `IntegratePointwiseSunlight`，`199-202`），`ApplyWorldSettings` 时缓存；`Process(delta)` 推进 `FractionOfDayElapsed = (x + delta / realTimePerDay) % 1`（`149-155`）；开局从正午（0.5）开始（`36-43`）。
  - 对 Auto-Evo 的影响：`isDayNightCycleEnabled` 时，`CompoundCloudPressure`/`ChunkCompoundPressure`/`ReproductionCompoundPressure` 使用 `GetUsesVaryingCompoundsForSpecies` 判断物种是否依赖随时间变化的化合物，并按 `Activity / AI_ACTIVITY_TO_BE_FULLY_ACTIVE_DURING_NIGHT(340)` 与 `AUTO_EVO_MAX_NIGHT_SESSILITY_COLLECTING_PENALTY(0.7)` 下调活动度；能量平衡用 `CompoundAmountType.Average`，自供给用 `SolveDayAndNightDrain`/`SolveCurrentWithStorage` 模拟"白天储存、夜间消耗"。

### 5.4 PatchMap 程序化生成

`PatchMapGenerator.Generate(settings, defaultSpecies, random)`（`src/microbe_stage/PatchMapGenerator.cs:12-229`）：

1. 随机源默认 `new XoShiRo256starstar(settings.Seed)`（`14`）；世界尺寸决定区域数：Small `random.Next(4,6)`、Medium `Next(7,9)`、Large `Next(10,12)`（`25-43`）；区域间最小距离 `minDistance = 180`（`45`）。
2. 区域坐标（`GenerateCoordinates`，`466-498`）：Small 在 `[3,16)*100`、Medium `[3,20)*100`、Large `[3,24)*100` 的 2D 网格中随机取点，用 `CheckRegionDistance`/`CheckIfRegionsIntersect` 保证间距（`444-464`），最多重试 `Constants.PATCH_GENERATION_MAX_RETRIES`。
3. 区域类型（`GetRandomRegionType`，`231-268`）按 `WorldOceanicCoverage`（Small/Medium/Large）用 `random.Next(0,100)` 抽 Continent/Sea/Ocean 比例；先保证有 vents 与 tidepool 区域（`74-78`）。
4. 每个区域按 `RegionType` 生成海面到深海/海沟的 Patch 链：`Epipelagic` 等海面群系、`Tidepool`、`Estuary`、中深层（`BiomeType` 枚举到 `Abyssopelagic`）、`Seafloor`、`Vents`、`Cave`（`BuildPatchesInRegion`，`505` 起）；海床光照按深度 `0.977^depth` 计算（`572`：`MathF.Pow(0.977237220956f, seafloor.Depth[1]) * 100 / 100`）；压力由 `CalculatePressure(depth, gravity, waterDensity)` 计算（`312`）。
5. 区域图（`194-212`）：`edgeCount = random.Next(vertexCount, Math.Max(vertexCount+1, 2*vertexCount-4))`；用 Godot `Geometry2D.TriangulateDelaunay` 做 Delaunay 三角化（`342-351`），再 `SubtractEdges` 随机删边直到剩 `edgeCount` 且**保持连通**（`353-423` 用 DFS 检查连通性）；按邻接矩阵 `LinkRegions`；`ConnectPatchesBetweenRegions`（`755` 起）连接跨区域水 Patch（排除 Tidepool）；`map.CreateAdjacenciesFromPatchData()` 生成 Patch 邻接。
6. 更新各 Patch 平均光照（`219-224`：`DayNightCycle.CalculateAverageSunlight`），`ApplyPatchEnvironmentVariation`（`1003-1037`）按世界设置的 `HydrogenSulfideLevel/GlucoseLevel/IronLevel/AmmoniaLevel/PhosphatesLevel/RadiationLevel` 调各化合物（`ApplyCompoundVariation`），对表层 Patch 调温度（`ApplyTemperatureVariation`），并记录 `StartingTemperatureValue/StartingSunlightValue`。
7. 起始 Patch（`ConfigureStartingPatch`，`971-995`）：`Origin = Vent → vents`、`Pond → tidepool`、`Panspermia → randomPatch`（`randomPatch` 在此前用同一随机流选出，保证同种子与起点无关），随后 `CurrentPatch.AddSpecies(defaultSpecies, INITIAL_SPECIES_POPULATION(100))`（`Constants.cs:490`）。

`PatchMap` 维护 `Patches` 字典、`CurrentPatch`、区域 `Regions`、以及 `AddPatch/RemovePatch/LinkPatches`、`GetSpeciesGlobalSimulationPopulation`、`DiscardGameplayPopulations`、`RemoveExtinctSpecies`、`RecordSnapshot` 等（`PatchMap.cs` 与 `Patch.cs`）。`Patch` 的 `currentSnapshot` 持有 `SpeciesInPatch`（模拟账本）与 `Biome`（可变 `BiomeConditions`）；`gameplayPopulations` 是另一本表现账本（`Patch.cs:25-33`、`120-124`）；`RecordSnapshot(true)` 把当前状态压入 `history`（`Deque<PatchSnapshot>`）供历史/图表使用（`Patch.cs:33`、`107-109`；历史长度上限见 §8）。

### 5.5 TimedWorldOperations 与 16 个世界效果

`GameWorld` 构造时用 `random = new XoShiRo256starstar(WorldSeed.Derive(settings.Seed, Domain.WorldEvents))` 注册 `TimedWorldOperations`（`GameWorld.cs:70-108`）。注册顺序即执行顺序（`TimedWorldOperations.OnTimePassed` 顺序 `foreach`，`46-75`；`RegisterEffect(name, effect, last=true)`，`last=false` 时插到倒数第二，`80-92`）：

1. `photosynthesis_production`（`PhotosynthesisProductionEffect`）：对每个非空 Patch 的物种，用 `AmmoniaProductionEffect.GetSpeciesModifiersForEffect` 取过程列表与耐受/特化，对涉及 O2/CO2 的过程调 `CalculateEffectiveProcessSpeedForEffect`；`oxygenBalance += 产出 * 1.2 * speed * 人口`，输入 `input * 0.8 * speed * 人口` 反向扣减（`outputModifier=1.2, inputModifier=0.8, modifier=0.000012`，`PhotosynthesisProductionEffect.cs:55-143`），最后 `ApplyLongTermCompoundChanges` 写入 `Biome`；
2. `volcanism`：向 Patch 添加火山 CO2 等（受上限）；
3. `ammonia_production`：固氮器官产氨、按物种繁殖氨成本消耗；
4. `nitrogen_control`：`maxLevel=MAX_NITROGEN_LEVEL`、`minLevel=SOFT_MIN_NITROGEN_LEVEL`；超过上限则 `-excess - rand*0.07`，低于下限则补 `half + half*rand`（`NitrogenControlEffect.cs:62-103`）；它**不**用 `WorldSeed.Domain.NitrogenControl`，而是在注册时从 `WorldEvents` 流取一个 `random.Next64()` 并持有自己的 `XoShiRo256starstar`（`GameWorld.cs:82`、`NitrogenControlEffect.cs:19-27`）；
5. `global_glaciation_event`（`GlobalGlaciationEvent`）：全局降温/冰川期事件，持续若干代（`-1` 未开始、`0` 已结束不再发生）；
6. `meteor_impact_event`（`MeteorImpactEvent`）：陨石撞击（改变化合物/块，6 种陨石模板见 `meteors.json`）；
7. `underwater_vent_eruption`（`UnderwaterVentEruptionEvent`）：深海喷口喷发，产 H2S 与 CO2；
8. `runoff_event`（`RunoffEvent`）：陆地径流（从模板 Patch 把化合物/块按密度加到附近水域）；
9. `upwelling_event`（`UpwellingEvent`）：上升流（深层营养到表层）；
10. `current_dilution_event`（`CurrentDilutionEvent`）：洋流稀释；
11. `patch_events_manager`（`PatchEventsManager`）：必须在各 patch event 之后；按活跃事件调整 Patch 的温度/阳光（注释 `PatchEventsManager.cs:5-7`、`GlobalGlaciationEvent.cs:29`）；注释 `GameWorld.cs:84` 强烈要求它是 patch event 中的最后一个；
12. `sulfide_consumption`（`HydrogenSulfideConsumptionEffect`）：按吃硫的细胞量消耗 H2S（设下限，防止喷口无限加硫）；
13. `compound_diffusion`（`CompoundDiffusionEffect`）：在 Patch 间扩散特定标记化合物，并考虑海洋深度（注释 `7-8`）；
14. `iron_oxidation`（`IronOxidationEffect`）：氧气升高时把铁氧化减少（有下限）；
15. `marine_snow`（`MarineSnowDensityEffect`）：按物种人口调整"海雪"密度（只有出现微生物尸体后才合理）；
16. `reduce_glucose`（`GlucoseReductionEffect`）：逐代降低葡萄糖（早期更易、后期更难）。

此外 `GameWorld` 对 `HydrogenSulfide/Glucose/Iron/Ammonia/Phosphates/Radiation` 调用 `ApplyCompoundLevelToEvents`（`GameWorld.cs:110-116`）把新游戏设置里的"化合物丰度档位"写进相应效果；`PatchEventsManager` 等每个效果各持自己的 `random.Next64()` 流，注册顺序固定 → 同种子同事件序列（`GameWorld.cs:81` 注释）。

[归纳] 世界效果本质是"**长期演化层**"：它们只在 `OnTimePassed`（编辑器时间跳 50Myr）时批量跑，并**直接写 `patch.Biome`**；Auto-Evo 每轮读的是更新后的 `Biome`，所以生态与地质/大气是一个单向耦合：世界效果改环境 → Auto-Evo 重新分配生态位与人口 → 下一代世界效果再按新物种群落计算（如光合作用产氧、固氮产氨、海雪、硫消耗）。这形成负反馈闭环：光合放氧↑→铁氧化↓→铁依赖物种↓；喷口产硫↑→硫消耗↑。

### 5.6 局内模拟与 Auto-Evo 的衔接

- 人口变更入口：`GameWorld.AlterSpeciesPopulationInCurrentPatch(species, constant, description)`（转发到 `AlterSpeciesPopulation`，`GameWorld.cs:642-674`、`712-719`）：非玩家死亡每只 `CREATURE_DEATH_POPULATION_LOSS = -30`（`MicrobeDeathSystem.cs:385-395`，`Constants.cs:1302`）；非玩家繁殖每次 `CREATURE_REPRODUCE_POPULATION_GAIN = +50`（`MicrobeReproductionSystem.cs:587-601`，`Constants.cs:1303`）；有性繁殖 `×3`（`CREATURE_REPRODUCE_SEXUAL_POPULATION_GAIN = 150`，`Constants.cs:1304`）。玩家物种的死亡/繁殖按 `difficulty.PlayerSpeciesAIPopulationStrength` 缩放（`MicrobeDeathSystem.cs:390-395`、`MicrobeReproductionSystem.cs:596-600`）。
- 这些调用默认不是 immediate，只把 `ExternalEffect` 加入 `GameWorld.ExternalEffects`；玩家在局内死亡（`immediate`）才会立刻改 `gameplayPopulations` 并留下相同的外部效果记录，待下一轮 Auto-Evo 合并（`§1.5`）。`PlayerAutoEvoStrength` 再把玩家物种的 Auto-Evo 预测变化按难度系数缩放（§1.5）。
- 进入编辑器：`EditorBase.InitEditor(bool fresh)`（`EditorBase.cs:707-747`）在 `fresh` 且 `!IsAutoEvoFinished()` 时显示 `LoadingScreen` 并调 `FinishAutoEvoRunAtFullSpeed()`（`EditorBase.cs:734-743`）；后者只把 `autoEvo.FullSpeed = true`（`GameWorld.cs:602-606`），后台 `Run()` 会继续跑完。若已完成则直接 `OnEditorReady()`。`EditorBase` 的加载/`OnEditorReady` 路径还会调 `EnsureIsNotExtinct`、`RegisterNewSpeciesForSummary`、`StorePreviousPopulations`、`LogResultsToTimeline`（`EditorBase.cs:896-944`）。
- 编辑器内 Auto-Evo 结果应用于世界：`ApplyAutoEvoResults`（`EditorBase.cs:1175-1186`）：`run.ApplyAllResults(FreeBuilding)`（自由建造模式下玩家不可灭绝）→ `AddCurrentGenerationToHistory()` → `ResetAutoEvoRun()`（清空 `GameWorld.autoEvo`，使微生物阶段返回时重新开始）。
- 编辑器预测：见 §1.8 的 `EditorAutoEvoRun`/`EditorAutoEvoPrediction`；预测运行不修改世界（只构造一个 `EditorAutoEvoRun` 在副本上计算，`Replacements` 把玩家当前编辑中的物种替换进 Miche）。

### 5.7 阶段与细胞模拟的其它点（补）

- 微生物实体在 Arch ECS 中由 `MicrobeWorldSimulation` 驱动（`src/microbe_stage/MicrobeWorldSimulation.cs`）；`MicrobeStage` 在每帧推进 `ProcessSystem` 等系统，同时在 `OnProcessFixedLogic` 中视 `RunAutoEvoDuringGamePlay` 调整可用线程数（见 §7.3）。
- `MicrobeDeathSystem` 除了记人口，还处理尸体分解/吞噬；`MicrobeReproductionSystem` 除人口外还触发分裂与初始化合物填充。
- 局内化合物云/块来自 `CompoundCloudSystem`/`FloatingChunks`（表现层），与 `BiomeConditions` 的 `Average`/`Biome` 值是两套数据：Auto-Evo 不读云实体，**只读 `BiomeConditions` 的统计量**（`AverageCompounds`、`Chunks` 的 `Density`）——见 §11 的"模型-表现偏差"坑。

---


## 6. 宏演化与世界阶段

### 6.1 阶段清单

`Stage` 枚举（`ThriveScriptsShared/Stage.cs:11-39`）：`MicrobeStage=0, MulticellularStage=1, MacroscopicStage=2, AwareStage=3, AwakeningStage=4, SocietyStage=5, IndustrialStage=6, SpaceStage=7, AscensionStage=8`。对应启动器在 `src/stage_starters/`（MicrobeStageStarter、MicrobeEditorStarter、MulticellularStageStarter、MulticellularEditorStarter、MacroscopicStageStarter、MacroscopicEditorStarter、AwareStageStarter、AwakeningStageStarter、SocietyStageStarter、IndustrialStageStarter、SpaceStageStarter、AscensionStageStarter）。`GameProperties` 提供阶段启动入口（`GameProperties.cs:165` `StartNewMacroscopicGame`、`183` `StartNewAwareStageGame`、`236` `StartNewAwakeningStageGame`、`379` `EnterPrototypes`、`420` `OxygenateWorld` 等）。

### 6.2 宏观物种与宏观阶段

`MacroscopicSpecies`（`src/macroscopic_stage/MacroscopicSpecies.cs`）：

- 继承 `Species`，字段 `ModifiableCellTypes`（`List<CellType>` 或接口列表，`MacroscopicSpecies.cs:50` 附近）、`ModifiableBodyLayout`（`MacroscopicMetaballLayout`，元球布局，`19-21`）、`Scale`、`BrainPower`（`32`）、`MuscularPower`（`34`）、`MacroscopicType`（`MacroscopicSpeciesType`：`Macroscopic/Aware/Awakened`）。
- `CalculateMacroscopicTypeFromLayout(layout, scale)`（`60-76`）：`brainPower >= BRAIN_POWER_REQUIRED_FOR_AWAKENING(5)` → `Awakened`；`>= BRAIN_POWER_REQUIRED_FOR_AWARE(0.5)` → `Aware`；否则 `Macroscopic`（`Constants.cs:1935-1936`）。另有 `SPECIALIZATION_REQUIRED_FOR_MACROSCOPIC = 0.4`（`Constants.cs:1932`），宏观化前置特化门槛。
- `OnAttemptedInAutoEvo`（`154-171`）：基类之后算初始化合物（`UpdateInitialCompounds` 简化为按是否含 rusticyanin/chemoplast/chemoSynthesizingProteins 给三类初始配方，`178-204`，带 TODO 改为动态）、算 `BrainPower`/`MuscularPower`、`SetTypeFromBrainPower`（注意玩家阶段的显式转换由编辑器覆盖）。
- `GetPredationTargetSizeFactor()`（`238-241`）直接 `throw new NotImplementedException("Size factor for auto-evo not implemented for macroscopic species")`；`WriteToArchive`（`127-130`）也 `NotImplementedException`——宏观物种**不参与 Auto-Evo 与存档**（由阶段本身与玩家推进）。
- `ChangeSpeciesToMacroscopic(species)`（`GameWorld.cs:897-960+`）：仅接受 `MulticellularSpecies`；`CopyDataToConvertedSpecies`（保留 ID、颜色、行为、人口、世代、玩家标记、内共生、耐受）；复制全部细胞类型（含未使用类型，避免玩家进入宏观阶段后丢细胞类型）；把每个 gameplay 细胞位置转成一个 `MacroscopicMetaball`（`Position = Hex.AxialToCartesian(...)`, `Size=1`），取离原点最近的元球为根，其余按距离取最近元球作父节点并防止父链成环（`914-960`）。

`MacroscopicStage`（`src/macroscopic_stage/MacroscopicStage.cs:11`）：`CreatureStageBase<MacroscopicCreature, DummyWorldSimulation>`——宏观/觉醒阶段**不用真实 Arch 物理模拟**，而是 `DummyWorldSimulation`（`src/general/base_stage/DummyWorldSimulation.cs:9-30+`），几乎所有实体操作都抛 `NotSupportedException`；生物以 3D 场景/元球网格与自定义移动/捕食系统驱动。`DummyWorldSimulation` 仍持有 `EntitySystem = ThriveWorld.Create()` 以共享世界容器但不跑系统。

### 6.3 社会 / 工业 / 太空 / 升天阶段现状

- `SocietyStage`、`IndustrialStage`、`SpaceStage` 都继承 `StrategyStageBase`（`src/general/base_stage/StrategyStageBase.cs:10`）；`StrategyStageBase : StageBase, IStrategyStage`，面向"策略层"（建筑/单位/科技/资源），不是 Arch 微生物模拟。
- 数据驱动文件很少、处于早期/原型状态：`awakening_stage/structures.json` 3 条（`societyCenter`、`hunterGathererLodge`、`steamFactory`）、`awakening_stage/technologies.json` 6 条（`simpleStoneTools`、`societyCenter`、`hunterGathering`、`steamPower`、`rocketry`、`ascension`）、`awakening_stage/world_resources.json`、`equipment.json`、`crafting_recipes.json`；`industrial_stage/units.json` 2 条（`simpleSpaceRocket`、`advancedSpaceship`）；`space_stage/space_structures.json` 2 条（`dysonSwarm`、`ascensionGate`）。`stage_resources.json`/`scene_resources.json` 做阶段资源登记。
- 与 Auto-Evo 的关系：社会/工业阶段**不运行** `AutoEvoRun`（无 Miche、无 PC）；世界里的其它物种人口保留在 `SpeciesInPopulation` 与 `Patch.SpeciesInPatch` 中仅作展示/时间线；玩家的关注点从"物种演化"转为"文明/技术推进"。`GameWorld.AddCurrentGenerationToHistory` 记录每代世界摘要（人口、物种、灭绝），历史阶段仍可在百科中查看。

### 6.4 Auto-Evo 对非细胞物种的兼容边界

- `Miche.InsertSpecies` 顶层拒绝非 `MicrobeSpecies`/`MulticellularSpecies`（`Miche.cs:219-224`）；`GenerateMiche.PopulateMiche` 插入前用 `is not MicrobeSpecies and not MulticellularSpecies` 跳过（`GenerateMiche.cs:86-87`）；`AddSpeciesBranches` 也只统计/挂载细胞物种（`233-234`）。
- `MichePopulation.WritePatchPopulationResults` 对非细胞物种**直接保留原人口**（`MichePopulation.cs:408-413`）；`CalculateLeafSpeciesScores` 对非细胞物种跳过（`320-321`）。
- 测试 `test/auto_evo.tests/MacroscopicSpeciesCompatibilityTests.cs` 专门覆盖这一契约（宏观物种种群不被 Miche 模拟误删，且插入会抛 `ArgumentException`）。
- `MulticellularSpecies` 支持 picky 的捕食（用 `CellTypes`/`EditorCells` 判断哪类细胞能吞噬块，`ReproductionCompoundPressure.cs:144-167`、`ChunkCompoundPressure.GetEngulfingCapability`），但 `Miche` 的 `GetPredationScore` 对多细胞用 `CalculateMulticellularPredationToolsRawScores`（`SimulationCache.cs:1337` 起）。
- 内共生：仅玩家可发起（`EndosymbiosisData`），`GenerateMiche` 对玩家宿主挂 `EndosymbiosisPressure`；内共生完成后器官变为 `IsEndosymbiont`（`MicrobeSpecies.cs:255-259` 一段重置/更新），Auto-Evo 的普通器官计数/成本照常处理。

[归纳] 宏演化在 Thrive 中其实**不是 Auto-Evo 的延伸**，而是阶段切换后的另一套玩法：Auto-Evo 只覆盖"单细胞 + 多细胞"两个阶段；宏观阶段从"多细胞布局→元球"的转换开始，之后由玩家/脚本驱动并逐渐进入策略层（社会/工业/太空）。这对自研 WorldBox-like 的启示是：自动生态不必覆盖全部文明阶段，可在"生物阶段"用类似 Miche+能量预算的推演，在"文明阶段"转为事件/科技/人口模型，只把生物阶段的物种与地块状态作为背景输入。

---

> 续：§7 ECS(Arch)/模拟-表现分离/数据驱动、§8 关键数据结构字段表、§9 参数常量表、§10 可迁移到 WorldBox-like 的算法蓝图、§11 证据化避坑清单、§12 未验证项与测试索引，见 `DEEP_DIVE_autoevo_ecology_part2.md`。
