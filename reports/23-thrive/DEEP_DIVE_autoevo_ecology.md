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
| `src/microbe_stage/SelfSupplySolver.cs` | 约 300 | 全文 | 自供给迭代求解（#4646） |
| `src/microbe_stage/Patch.cs` / `PatchMap.cs` / `PatchMapGenerator.cs` | 约 700 / 约 500 / 约 700 | 全文/分段 | 生态块、地图、程序化生成 |
| `src/general/TimedWorldOperations.cs` + `world_effects/*.cs` + `patch_events/*.cs` | 约 180 + 16 个效果 | 全文 | 长期世界效果与周期事件 |
| `src/general/DayNightCycle.cs` | 约 90 | 全文 | 昼夜光照曲线 |
| `src/general/base_stage/WorldSimulation.cs` | 约 600 | 分段 | Arch 世界双时钟、命令缓冲 |
| `src/microbe_stage/MicrobeWorldSimulation.cs` + `.generated.cs` | 约 500 + 生成 | 分段/头 | 微生物模拟时间表、系统并行 |
| `src/engine/TaskExecutor.cs` | 约 320 | 全文 | 并行任务执行器 |
| `src/engine/ThriveWorld.cs` | 约 80 | 全文 | Arch World 配置 |
| `simulation_parameters/SimulationParameters.cs` + JSON | 约 300 + 多份 | 分段 | 数据驱动加载 |
| `src/general/utils/WorldSeed.cs` | 约 70 | 全文 | 确定性种子派生 |
| `src/general/base_stage/EditorBase.cs`、`EditorAutoEvoRun.cs`、`EditorAutoEvoPrediction.cs` | 约 900 / 170 / 300 | 分段/全文 | 编辑器与 Auto-Evo 衔接、预测 |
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

调用入口是静态工厂 `AutoEvo.CreateRun(GameWorld, RunParameters)`（`src/auto-evo/AutoEvo.cs:8-18`）：若 `worldSettings.AutoEvoConfiguration == null` 直接返回 null；否则 `new AutoEvoRun(world, worldSettings, parameters)`。`AutoEvoRun` 构造器（`src/auto-evo/AutoEvoRun.cs:54-70`）保存 `world`、`worldSettings`、`configuration`，创建 `results = new RunResults()`，并设 `runSeed = parameters.Seed ?? new XoShiRo256starstar().Next64()`（`AutoEvoRun.cs:57-60`，旁边 TODO 注明"整个运行无法保证确定性"）。

参与对象：

| 对象 | 位置 | 角色 |
|---|---|---|
| `GameWorld` | `src/general/GameWorld.cs` | 聚合根：`Map`（PatchMap）、`Species` 集合、`TimedWorldOperations`、`WorldSettings`、`ExternalEffects`、`GenerationHistory`、`OnAutoEvoRunStarted/Finished` 事件、`IsAutoEvoRunActive` 标志 |
| `PatchMap` / `Patch` | `src/microbe_stage/PatchMap.cs`、`Patch.cs` | 生态块图、每块的环境条件与"模拟人口账本"`SpeciesInPatch` |
| `AutoEvoRun` | `src/auto-evo/AutoEvoRun.cs` | 一次运行的调度器与结果提交者 |
| `IRunStep`（`GatherInfo`/`OneStep`/`Continue`/`Abort`） | `src/auto-evo/IRunStep.cs` | 队列步骤接口：`TotalSteps`、`CanRunConcurrently`、`RunStep/Step/Continue/Abort` |
| `Miche` | `src/auto-evo/Miche.cs` | 每个 Patch 的生态位树（根） |
| `SelectionPressure` | `src/auto-evo/selection_pressure/` | 树节点的打分规则与"可能突变"列表 |
| `AutoEvoGlobalCache` | `src/auto-evo/AutoEvoGlobalCache.cs` | 所有压力对象实例与权重（每次 `UpdateGameData` 重建） |
| `SimulationCache` | `src/auto-evo/simulation/SimulationCache.cs` | 单次运行内的能量平衡/过程速度/捕食分缓存，避免重复计算 |
| `RunResults` | `src/auto-evo/RunResults.cs` | 并发收集每物种每 Patch 的结果、汇总、应用到世界 |
| `WorldSeed` | `src/general/utils/WorldSeed.cs` | 确定性种子派生（xxHash64） |
| `TaskExecutor` | `src/engine/TaskExecutor.cs` | 并行任务池；Auto-Evo 通过它跑并发步骤 |

### 1.2 状态机与步进

`RunStage` 枚举为 `GatheringInfo`、`Stepping`、`Ended`（`AutoEvoRun.cs:72-89`）。关键字段：`runSteps`（`List<IRunStep>`）、`totalSteps`、`completeSteps`、`step`（`GatherInfo` 或 `RunStep` 步骤对象）、`results`、`runSeed`、`state`、`aborted`、`externalEffects`（`List<ExternalEffect>`，`AutoEvoRun.cs:94`）、`FullSpeed`（`AutoEvoRun.cs:148`）等。

- `Start()`（`AutoEvoRun.cs:220-230`）：若 `state != GatheringInfo` 抛 `InvalidOperationException`；设置 `wasStarted = true`、`state = Stepping`，然后 `Step()`。
- `Step()`（`AutoEvoRun.cs:643-723`）：当 `state == Stepping` 且 `!ProcessUntilFull()` 时循环执行一个步骤——并发步骤通过 `TaskExecutor` 批量执行，顺序步骤直接调用；每一步完成即 `completeSteps += step.TotalSteps`，并把 `step` 写回当前步对象。
  - `GatheringInfo` 分支（`AutoEvoRun.cs:645-666`）先调用 `GatherInfo()`（`AutoEvoRun.cs:449-503`），完成后 `totalSteps = runSteps.Sum(s => s.TotalSteps) + 2`（`AutoEvoRun.cs:652`），切到 `Stepping`。
  - `FullSpeed` 分支（`AutoEvoRun.cs:668-702`）：`maxTasksAtOnce = 1000`（`AutoEvoRun.cs:673`）；把 `runSteps.Where(s => s.CanRunConcurrently && !s.IsFinished)` 全部丢给 `TaskExecutor.Instance.RunTasks(concurrentStepTasks, true)`，每个任务循环 `while (step.Continue())`；`step = runSteps.FirstOrDefault(s => !s.IsFinished)`；没有剩余步骤即结束。
  - 普通分支：`NormalRunPartOfNextStep`（`AutoEvoRun.cs:725-731`）只推进"下一个未完成步骤"；若其并发则放入 `TaskExecutor.Instance.RunTasks(parallelTasks, false)` 跑一次 `Continue()`，否则执行一次 `OneStep()`。
- `OneStep()`（`AutoEvoRun.cs:232-276`）：`FullSpeed` 时返回 0；否则返回 `RunSingleStep()`（`AutoEvoRun.cs:558-582`）。`RunSingleStep` 会处理 `step == null` 的情况（先 GatherInfo，再排队），并用 `Stopwatch` 计时：若单步耗时超过 `Constants.AUTO_EVO_STEP_WARNING_TIME`（默认 0.4s，`Constants.cs` 中 `AUTO_EVO_SINGLE_STEP_WARNING_TIME`）且 `Constants.AUTO_EVO_TRACK_STEP_TIME` 为真则打印警告（`AutoEvoRun.cs:566-577`）。
- `Continue()`（`AutoEvoRun.cs:278-289`）与 `Run()`（`AutoEvoRun.cs:587-618`）：`Run()` 循环 `while (OneStep() > 0) { }` 直到 `state == Ended`。
- 结束处理（`AutoEvoRun.cs:587-618`、`643-723`）：所有步骤完成后 `state = Ended`；`Finished` 由 `PublishCompletion()` 提交（`AutoEvoRun.cs:630-636`）。结果不是自动应用，而是由调用方（`EditorBase.OnEditorReady`，`EditorBase.cs:915`、`1179`）在完成回调里先调 `CalculateAndApplyFinalExternalEffectSizes()`，再调 `ApplyAllResults(playerCantGoExtinct)`（`AutoEvoRun.cs:319-329`）。`ApplyAllResults` 内部先 `results.ApplyResults(Parameters.World, false)`（跳过突变应用参数为 false 意味着会应用物种突变）再 `UpdateMap(playerCantGoExtinct)`（`AutoEvoRun.cs:750-770`：刷新全局时间段、全局人口、逐 Patch `RecordSnapshot(true)`、`RemoveExtinctSpecies(playerCantGoExtinct)`，并从世界移除灭绝物种）。
- `Abort()`（`AutoEvoRun.cs:291-294`）置 `aborted` 并取消；`RunTasks` 的任务里会检查 `Aborted` 提前退出（`AutoEvoRun.cs:680-684`）。
- 运行器自身由 `GameWorld`/阶段驱动：`GameWorld.IsAutoEvoRunActive`、`GameWorld.OnAutoEvoRunStarted/Finished`（`GameWorld.cs` 相关段），阶段（MicrobeStage 等）在 `_Process` 里推进 `world.RunningAutoEvo` 的 `OneStep()`/完成回调。

[归纳] 设计要点：**步骤级粒度而非"跑完整个模拟"**——`IRunStep.TotalSteps` 让 UI 能按"总步数/已完成步数"显示进度条（`AutoEvoRun.GetProgress`），并发步骤与顺序步骤混排，且 `FullSpeed` 直接绕过步进预算一次并发全部可并行步骤（编辑器进入时用来"跑完再进"）。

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
- `miches`/`newMiches` 字典：`Dictionary<Patch, Miche>` 与 `Dictionary<Patch, List<Miche>>`（`RunResults.cs:43/48`），保存本次运行每 Patch 的树副本与新叶（`RegisterNewSpecies` 写入）。
- `NewSpeciesType`：`FillNiche`、`SplitDueToMutation`（`RunResults.cs:50-61`）。
- 物种结果：`SpeciesResult`（`RunResults.cs:1689-1838`），字段见表 §8。

关键方法：

- `AddNewMicheForPatch(patch, miche)`（`RunResults.cs:118-134`）：`miche.DeepCopy()` 后加锁（只读），随后并发步骤只读访问它。
- `AddMutationResultForSpecies(species, mutatedProperties, patch, newPopulation)`（`RunResults.cs:136-157`）：追加变异属性、记该 Patch 新人口、`Generation = species.Generation + 1`（`RunResults.cs:145`）。
- `AddPopulationResultForSpecies` / `AddMigrationResultForSpecies`（`RunResults.cs:159-174`）。
- `AddNewSpecies(species, initialPopulation, addType, parentSpecies, inheritingPopulation)`（`RunResults.cs:264-312`）：登记新种；`inheritingPopulation=true` 时转移父种在相关 Patch 的迁移（`TransferMigrationsBetween`，`RunResults.cs:786-797`）。
- `NewSpeciesType.FillNiche`：新种填入空生态位，按本次能量结算给出初始人口；`SplitDueToMutation`：从父种分裂（`RunResults.cs:50-61` 和 `RegisterNewSpecies` 调用处）。
- 迁移与分裂的清理/合并：`RemoveMigrationsForSpecies`、`RemoveMigrationsToSpecies`、`RemoveMigrationsFromPatches`（`RunResults.cs:180-239`）、`RemoveInvalidMigrations` 步骤。
- `GetSpeciesPopulationsByPatch`（`RunResults.cs:677-742`）：把"已有源人口+迁移（`Math.Max(Math.Min(migration.Population, populationsFrom), 0)`，`RunResults.cs:723`）−迁出"折算为最终每 Patch 人口；分裂时把父种在 `SplitOffPatches` 的人口按比例/一次性转移（`ApplySpeciesSplit`，`RunResults.cs:1551-1583`）。
- `ApplyResults`（`RunResults.cs:458-508`）顺序：
  1. 新建种：`RegisterAutoEvoCreatedSpeciesIfNotAlready`（`RunResults.cs:474-476`）；
  2. 突变：`if (!skipMutations && result.MutatedProperties != null) species.ApplyMutation(...)` 并更新 Generation（`RunResults.cs:477-486` 附近）；
  3. `ApplyBasePopulations`（`RunResults.cs:1585-1619`）：新种用 `AddSpecies`（携带初始人口与 `EnsuredPopulations`），既有种用 `UpdateSpeciesSimulationPopulation` 写 `SpeciesInPatch`；
  4. `ApplyMigrations`（`RunResults.cs:1527-1549`）：按 `Migration.Patch` 更新 `SpeciesInPatch` 人口；
  5. `ApplySpeciesSplit`（`RunResults.cs:1551-1583`）；
  6. `world.Map.DiscardGameplayPopulations()`（`RunResults.cs:507`）：**把旧 Patch 的 `gameplayPopulations` 全部丢弃**，等 `EnsurePatchesHaveSpecies`/`CreateGameplayPopulations` 在下一个模拟周期重建——这是"模拟账本→表现账本"的硬切换点。
- `EnsureIsNotExtinct`（`RunResults.cs:411-456`）：玩家物种若在所有 Patch 的结果人口都≤0，人为保留 1 个（`EnsurePopulation`）——避免玩家因 Auto-Evo 灭绝；非玩家则允许灭绝。`LogResultsToTimeline`（`RunResults.cs:1374-1503`）按灭绝/新种/迁移/人口变化写入时间线；`MakeSummary`/`MakeGraphicalSummary`（`RunResults.cs:904-1185`）生成 UI 摘要与食物网展示。

### 1.5 ExternalEffect 双账本

Thrive 的 Patch 有两套人口：`gameplayPopulations`（局内实体/生成预算用）与 `SpeciesInPatch`（Auto-Evo 模拟账本）[`Patch.cs` 相关成员；主报告已述]。外部效果用来把"局内真实事件"反馈进 Auto-Evo 模拟：

- 记录入口：`GameWorld.AlterSpeciesPopulation(species, patch, amount, reason, immediate, ...)`（`GameWorld.cs` 相关方法）。非 immediate 时把 `ExternalEffect(species, patch, reason, 1, amount)` 加入 `ExternalEffects`；immediate 时（仅玩家物种死亡）调用 `ApplyImmediatePopulationChange` 并同时加入 `ExternalEffects`（保证 Auto-Evo 下一轮知道）。
- `ExternalEffect`（`src/auto-evo/ExternalEffect.cs`）：`Species`、`Patch`、`Reason`、`Coefficient`（float）与 `Constant`（int），表示 `newPop = pop * Coefficient + Constant`。
- 合并与折算：`AutoEvoRun.CalculateAndApplyFinalExternalEffectSizes()`（`AutoEvoRun.cs:336-379`）遍历 `ExternalEffects`，用 `adjustedPopulations` 记录链式调整后的当前人口：若该物种在本次运行无结果（`!results.SpeciesHasResults(effect.Species)`），设 `Coefficient = 1` 后跳过；否则 `newPopulation = (long)(population * effect.Coefficient) + effect.Constant`，`change = newPopulation - population`，按 int 上限截断（`int.MaxValue`），再把效果归一化为 `Coefficient = 1, Constant = change`，更新 `adjustedPopulations[(species, patch)]`。
- 应用：`AutoEvoRun.ApplyExternalEffects`（`AutoEvoRun.cs:772-809`）：若 `effect.Coefficient != 1` 抛异常（说明未归一化）；跳过"非玩家且无结果"的物种；用 `patch.GetSpeciesSimulationPopulation` 读当前模拟账本人口，写回 `AddPopulationResultForSpecies(current + Constant)`。
- 玩家钳制步 `AddPlayerSpeciesPopulationChangeClampStep`（`AutoEvoRun.cs:516-551`）：`results.AddPlayerSpeciesBlankResult` 后，对玩家物种每个 Patch 取 `result.NewPopulationInPatches[patch]` 与 `previousPopulation`（`patch.GetSpeciesSimulationPopulation(playerSpecies)`）之差 `change`，再 `change = (int)Math.Round(change * worldSettings.PlayerAutoEvoStrength)`（难度预设中 Normal=0.8、Hard=0.9、Easy/VeryEasy=0.7），写 `previous + change`。这就是"玩家在局内的行为对 Auto-Evo 预测的修正幅度"。
- 阶段/编辑器挂钩：`EditorBase.OnEditorReady` → `ElapseEditorEntryTime`（`OnTimePassed(1)`，`TotalPassedTime += 1 * 50 * 1e6` 年）→ `CalculateAndApplyFinalExternalEffectSizes` → `EnsureIsNotExtinct` → `RegisterNewSpeciesForSummary` → `StorePreviousPopulations` → `MakeSummaryOfExternalEffects` → `LogResultsToTimeline` → `ApplyAutoEvoResults`（`ApplyAllResults(FreeBuilding)` → `AddCurrentGenerationToHistory` → `ResetAutoEvoRun`），见 `EditorBase.cs:896-966`、`1175-1186` 与 `AutoEvoRun.cs:319-329`。

[归纳] 双账本+外部效果的实质：**回合制生态推演**与**实时局内表现**解耦。外部效果是一串"人口修正指令"，每轮 Auto-Evo 前合并为整数增量，再叠加到模拟账本上；`DiscardGameplayPopulations` 保证下一轮开局时表现账本从模拟账本重新派生，从而避免两本账漂移。

### 1.6 线程与 TaskExecutor

- `TaskExecutor`（`src/engine/TaskExecutor.cs`）：单例；`MinimumThreadCount = 2`（`TaskExecutor.cs:75` 附近）；`GetWantedThreadCount` 根据 `Settings.Instance.ThreadCount` 与 `maxCount` 决定（`TaskExecutor.cs:123-143` 附近）；`RunTasks(ICollection<Task> tasks, bool runConcurrently)`（`TaskExecutor.cs:292-306` 附近）把任务排队并唤醒工作线程；提供 `RunTask(Task)`、`AddTask`、`ActiveTaskCount` 等。`RunTasks` 带 `runConcurrently=false` 时只跑一个任务；为 `true` 时尽量多线程。
- 系统并行时间表见 §7.3；`MicrobeWorldSimulation.OnProcessFixedLogic` 中在 `RunAutoEvoDuringGamePlay` 时把可用线程数减 1（为 Auto-Evo 留出线程，`MicrobeWorldSimulation.cs:415-450` 附近），仅当 `availableThreads > TargetThreadCount + 1` 时走多线程路径（`TargetThreadCount=2`，`MicrobeWorldSimulation.cs` 相关常量）。
- 并发安全：`AutoEvoRun` 用 `ConcurrentDictionary` 收集结果；`Miche` 通过 `Lock()`/`SetReadOnly()`/`DeepCopy()` 保证并发只读（`Miche.cs:311-355`）；但 `SimulationCache` 的"全局共享"与"每 Patch 独享"必须按 §1.3 分配，否则 `Dictionary`/`CollectionsMarshal.GetValueRefOrAddDefault` 会数据竞争——源码注释明确 `GetPressureScore` 不可跨线程共享（`SimulationCache.cs:147-177` 附近，key 上加 patch.ID 的设计意图也在此）。

### 1.7 随机数与种子审计

- `WorldSeed`（`src/general/utils/WorldSeed.cs`）：`Derive(long seed, Domain domain, long ownerId = 0)`，用 xxHash64 哈希 12 字节（种子 8 字节 LE + 枚举 4 字节 LE）或 20 字节（再加 ownerId 8 字节）；`Domain`：`WorldEvents = 1`、`NitrogenControl = 2`、`AutoEvoModifySpecies = 3`、`AutoEvoMigrateSpecies = 4`。
- `WorldEvents` 流由 `GameWorld` 派生并喂给 `TimedWorldOperations`/补丁事件；`NitrogenControl` 目前未被引用（全仓 grep 仅见枚举声明与 `WorldSeed.cs`）[归纳：历史遗留，氮控制效果改用自身随机调用]。
- 非确定性点清单（详见 §11）：
  1. `AutoEvoRun` 默认 `runSeed` 为 `new XoShiRo256starstar().Next64()`（`AutoEvoRun.cs:57-60`），即每轮随机；世界种子只锁定地图与 `WorldEvents`，不锁定 Auto-Evo——源码 TODO 自认"整体不可保证确定性"。
  2. `CalculatePopulation` 内部 `new XoShiRo256starstar()` 未显式设种子（`CalculatePopulation.cs:67-69` 附近 TODO），虽然当前 `MichePopulation` 模拟路径几乎不消费随机（见下）。
  3. `MichePopulation.Simulate` 里创建了 `randomSource` 并派生 `random`，但 `SimulatePatchStep` 中写 `_ = random;`（`MichePopulation.cs:207-234`，211 行），即**实际未使用随机数**（作者用占位避免参数未使用警告；可能为将来随机扰动预留）。
  4. 各 `ModifyExistingSpecies`、`MigrateSpecies` 用上述派生种子；`GenerateMiche` 无随机。
  5. `GameWorld` 旧存档升级（v<2/v<3）与 `GameProperties.OxygenateWorld` 使用未设种子的 `XoShiRo256starstar` [归纳：老代码遗留]。
- 结论：想复现 Thrive 的某个生态结果，需要同时固定"地图种子 + 时间推进 + Auto-Evo 种子（外部注入）"；默认游玩下 Auto-Evo 结果是随机的（每次进入编辑器都不同）。

### 1.8 编辑器预测与探索工具

- `EditorAutoEvoRun`（`src/general/base_stage/EditorAutoEvoRun.cs`）：继承 `AutoEvoRun`，在 `EditorBase.OnEditorReady` 创建；覆盖 `GatherInfo` 使其只针对"当前物种 ASpecies/其 Patch"执行：把候选物种（`configuration` 中测试的物种）放入 `world.Species`，用 `EnsurePatchesHaveSpecies`/`CollectEnergyInfo` 等准备数据；用于编辑器右侧"Auto-Evo 预测"面板。
- `EditorAutoEvoPrediction`（`src/general/base_stage/EditorAutoEvoPrediction.cs`）：监听编辑器物种变化，防抖 0.95s（`updateTimer = 0.95`）；若正在跑则 `Stop`（取消并等任务结束），然后新建预测运行；`Stop` 在主线程用 `Thread.Sleep(1)` 忙等直到任务反映取消 [详见 §11 性能坑]；结果回调到 `EditorAutoEvoPredictionPanel` 展示"新物种/灭绝/人口变化"。
- `AutoEvoExploringTool`（`src/auto-evo/AutoEvoExploringTool.cs`，约 130 行）：研究用工具；对 `selectedWorlds` 循环 `run.FullSpeed = true`、`run.TrackMemoryInfo = true`，并导出 CSV；主线程 `foreach` 阻塞跑完后更新 UI。
- UI 侧查看 Miche：`PopupMicheViewer.cs`（`src/auto-evo/PopupMicheViewer.cs`）显示每 Patch 树与各节点分数；`FoodChainDisplay.cs` 从 Miche 摘食物链。

### 1.9 端到端调用链（两条主线）

**A. 局内游玩 → 进入编辑器（Auto-Evo 提交）**

1. 局内死亡/繁殖：`MicrobeDeathSystem.cs:387-394` 对非玩家普通死亡调用 `AlterSpeciesPopulation(species, patch, -30, "death", false, ...)`（按体型缩放：`-30 * ...`）；玩家死亡走 `immediate` 路径。繁殖：`MicrobeReproductionSystem.cs:589-600` 每次分裂 `+50`。多细胞/宏观阶段在 `CreatureStageBase` 的子类里用 `ExtraDeathPopulationDifference`、`PlayerSpeciesAIPopulationStrength` 等类似实现。
2. 玩家进入编辑器：`EditorBase._Process` 等待 `IsAutoEvoFinished()`（`EditorBase.cs:1029-1032` 附近），进入前 `FinishAutoEvoRunAtFullSpeed()`；`GameWorld` 在 `OnAutoEvoRunStarted` 时通知 `TimedWorldOperations`/`PatchEventsManager` 推进时间（`GameWorld.cs` 相关段）。
3. 编辑器就绪：`EditorBase.OnEditorReady`（§1.5 流程）→ `ApplyAutoEvoResults` → `ResetAutoEvoRun`。
4. 下一次运行准备：`GenerateMiche`→`ModifyExistingSpecies`→`MigrateSpecies`→`CalculatePopulation`→`RegisterNewSpecies`→玩家钳制→`RemoveInvalidMigrations`→`ApplyAllResults`。

**B. 局内 Population 实时变更 → 外部效果**

1. 任意系统调用 `world.AlterSpeciesPopulation(...)`，非 immediate 只入 `world.ExternalEffects` 列表。
2. 下次 `AutoEvoRun` 创建时，`AutoEvoRun` 构造器接收 `externalEffects`（从 `GameWorld.ExternalEffects` 传入并清空）[`AutoEvoRun.cs:52-70` 构造参数；`GameWorld.cs` 相关段]。
3. `CalculateAndApplyFinalExternalEffectSizes` → `ApplyExternalEffects` 合并入 `RunResults`，随后统一 `ApplyResults` 写入模拟账本与时间线。

