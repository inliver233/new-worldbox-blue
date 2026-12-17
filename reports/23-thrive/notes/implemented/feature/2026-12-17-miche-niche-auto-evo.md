# Agent Note: 用 Miche 生态位树 + 定向突变 + 后台每代评估实现 Auto-Evo

Status: implemented

## Problem

每次进入编辑器（一代，推进 5000 万年）都要回答同一个问题：“在上千个地块里，各物种的种群如何随环境、竞争、捕食与突变变化？”要求：

1. 结果看起来像自然选择：资源多的地方物种多；适应环境的物种扩张；不能长期违背“能量守恒”；不应无脑对所有属性求梯度。
2. 可扩展：每加一种资源、环境因子或捕食关系，不需要重写人口算法。
3. 在玩家机器上实时跑得动：不能卡住主线程，最好在玩家还在局内/编辑器里时就已在后台开算；并且能中途取消。
4. 结果可解释（编辑器里能看到“为什么我的物种能/不能活”），并能批量用于自动探索工具与编辑器预测。

朴素做法（每个物种维护每个性状的适应度梯度或固定系数的 Lotka-Volterra）要么难以解释、要么难以应对“多资源 + 多物种 + 捕食链 + 迁移”的组合，而且只能体现单峰适应。

## Decision

### 1) 把生态位写成可插入的竞争树（Miche）

- `Miche` 节点持有 `SelectionPressure Pressure`、子节点、父指针与 `Occupant`；叶节点只能被一个物种占据（`src/auto-evo/Miche.cs:28-53`）。每个 Patch 每代由 `GenerateMiche` 重建一棵树：`Root(1) → MetabolicStability(10) → GeneralAvoidPredation(1) → EnergyConsumption(0.4) → EnvironmentalTolerance(3) → Phosphate(0.03) → Ammonia(0.03)`，再按该 Patch 实际拥有的资源挂上 Glucose / Iron / HydrogenSulfide / Radiation / Sunlight（光照 ≥ 0.25）/ Temperature（>60 且非 LAWK）分支；另挂 `PredatorRoot(2.0)`，为每个猎物物种一个 `PredationEffectivenessPressure(8.0)`，并在玩家内共生时加 `EndosymbiosisPressure(1.0)`（`src/auto-evo/steps/GenerateMiche.cs:43-73`、`95-256`；`src/auto-evo/AutoEvoGlobalCache.cs:48-109`）。
- 插入算法 `Miche.InsertSpecies`：先对每个节点做 `Score <= 0` 的硬约束剪枝；叶为空即占据；否则把沿路径的“相对分”累加起来，累计 `> 0` 才替换现任占用者（`src/auto-evo/Miche.cs:213-309`）。相对分由 `WeightedComparedScores` 定义：新种失败得 `-1`，旧种分数为 0 得 `Weight`，新 > 旧得 `new/old*Weight`，新 < 旧得 `-(old/new)*Weight`（`src/auto-evo/selection_pressure/SelectionPressure.cs:50-73`）。

### 2) 评分是“硬约束 × 行为 × 能量”的乘积，且与玩法参数同源

- 以 `CompoundCloudPressure.Score` 为例：`speed^0.6 + (pow(storage+1,0.8)-1)/0.8`，乘昼夜活动修正、`activityScore=(activity/400)^0.4`、`focusScore=1+(focus/400)^0.4*0.5`、化学感受器得分、机会成本（侵略/恐惧/机会主义）以及 `min(compoundATP/TotalConsumption, 1)`（`src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-179`）。行为上限 `MAX_SPECIES_*` 与 AI 的 400 同源（`simulation_parameters/Constants.cs:1498-1502`）。
- `GetEnergy` 给出生态位可分配总能量：云 `Density * Amount * AUTO_EVO_COMPOUND_ENERGY_AMOUNT(2400)`；块 `pow(Amount, AUTO_EVO_CHUNK_AMOUNT_NERF=0.01) * Density * AUTO_EVO_CHUNK_ENERGY_AMOUNT(9e7)`（`CompoundCloudPressure.cs:181-189`；`ChunkCompoundPressure.cs:130-148`；`Constants.cs:1603-1605`）。
- 所有 `(pressure, species, patch)` 评分/能量平衡/速度进入 `SimulationCache`（`ulong` 哈希键，`CollectionsMarshal` 查找；`src/auto-evo/simulation/SimulationCache.cs:147-177`），压力本身保持无状态并被所有 run 共享（`AutoEvoGlobalCache.cs:48-109`；`Miche.cs:311-329` 注释）。

### 3) 人口 = 叶能量按适应度份额分配 ÷ 单个体成本

- `MichePopulation.Simulate` 先拷贝各 Patch 初始人口（叠加迁移），迭代 `StepsLeft` 轮：每 Patch 对每个叶节点计算物种沿叶→根路径的累计相对分（`StrictNicheCompetition=true` 时把每级得分平方，形成赢家通吃；`src/auto-evo/simulation/MichePopulation.cs:289-374`，第 362-364 行），把该叶 `GetEnergy` 按分数占比分给物种（`376-397`），最后 `newPop = energy / (TotalConsumptionStationary + TotalMovement * Activity / MAX_SPECIES_ACTIVITY)`；没有任何叶占位的非玩家物种清零，低于 `AUTO_EVO_MINIMUM_VIABLE_POPULATION=5` 清零（`399-447`；`Constants.cs:1576`）。配置来自 `simulation_parameters/common/auto-evo_parameters.json` 与 `AutoEvoConfiguration`（`src/auto-evo/AutoEvoConfiguration.cs:1-39`）。

### 4) 突变是挂在选择压力上的定向策略 + 小预算 + 剪枝

- 每个 `SelectionPressure` 构造时带 `List<IMutationStrategy<Species>>`（`SelectionPressure.cs:14-22`）：例如吃云压力包含移除器官、加用该化合物的器官、行为 ±150、化学感受器升级（`CompoundCloudPressure.cs:25-45`）；吃块压力还加膜类型与液泡（`ChunkCompoundPressure.cs:27-53`）。
- `ModifyExistingSpecies` 用 `BASE_MUTATION_POINTS(100) * AIMutationMultiplier` 作预算，沿压力路径递归（最多 `AUTO_EVO_MAX_MUTATION_RECURSIONS=3`，`Constants.cs:1661`），每条策略变体上限 50、整轮候选上限 25（`Constants.cs:1487-1488`）；`PruneMutations` 按压力栈的新旧胜负剪枝（`src/auto-evo/steps/ModifyExistingSpecies.cs:361-400`）；每个物种最终只保留 `TotalMutationsToTry=20` 个去重打乱的候选（同文件 `30`、`183-218`）；`FinalApply` 只让人口 >5 且仍占据叶的突变体成为新物种（`254-320`）。多细胞化在物种拥有 Binding Agent 时自动尝试（`671-710`）。

### 5) 后台每代评估，步骤级可取消

- `AutoEvoRun` 是 `GatheringInfo → Stepping → Ended` 状态机，`Start()` 把 `Run` 投给 `TaskExecutor`（`src/auto-evo/AutoEvoRun.cs:72-89`、`220-230`）。`GatherInfo` 入队：每 Patch `GenerateMiche`（共用缓存、不可并发）→ 每 Patch `ModifyExistingSpecies`（独立 `SimulationCache`、种子 `WorldSeed.Derive(seed, Domain.AutoEvoModifySpecies, patch.ID)`）→ 每物种 `MigrateSpecies`（种子按物种派生）→ 顺序步骤 `CalculatePopulation`、`RegisterNewSpecies`、按 `PlayerAutoEvoStrength` 缩放玩家变化的 `LambdaStep`、`RemoveInvalidMigrations`（`AutoEvoRun.cs:449-503`、`516-551`；`src/auto-evo/IRunStep.cs:7-22`）。
- 常规模式 `Step()` 一次只做一个子步骤，目标 5–20ms，单步超过 `AUTO_EVO_SINGLE_STEP_WARNING_TIME(0.4f)` 告警；`FullSpeed` 时把最多 1000 个连续 `CanRunConcurrently` 步骤交给 `TaskExecutor.RunTasks` 并行（`AutoEvoRun.cs:587-642`、`668-702`；`Constants.cs:1690`）。
- 局内玩家/生物的即时种群变化不直接改物种，而是进入 `ExternalEffects`，在 `CalculateAndApplyFinalExternalEffectSizes` 换算并在应用结果时合并（`AutoEvoRun.cs:91-94`、`336-379`、`772-809`）；`RunResults.ApplyResults` 负责新种注册、就地 `ApplyMutation`、基础人口、迁移与物种分裂（`src/auto-evo/RunResults.cs:458-510`）。编辑器用 `EditorAutoEvoPrediction` 以 `AUTO_EVO_PREDICTION_UPDATE_INTERVAL=0.95s` 防抖跑同一套代码的预测副本（`src/microbe_stage/editor/EditorAutoEvoPrediction.cs:9-140`；`Constants.cs:1679`）。

### 6) 已知非目标：不保证整体确定性

`AutoEvoRun` 的注释说明显式种子只决定突变与迁移的随机流，不保证整个 Auto-Evo 结果确定（`AutoEvoRun.cs:57-60`）；`CalculatePopulation` 仍有“TODO: allow passing in a random seed”并直接 `new XoShiRo256starstar()`（`src/auto-evo/steps/CalculatePopulation.cs:67-69`）；`FullSpeed` 的并发完成顺序也会影响归约顺序。

## Alternatives considered

- **用固定系数的 Lotka-Volterra 方程做生态模拟** — 最强理由是数学成熟、参数少、可解析；但它只描述“已有物种的数量动态”，无法自然表达“突变出新的生态位利用方式”以及多资源/捕食/内共生的组合，且对“为什么这个物种输了”的解释力弱，被否。
- **以物种为单位的全局适应度梯度/爬山法** — 能直接指向“更适应”的性别；但难以表达生态位饱和与竞争（某一性状在空位与已占位上的价值不同），且每代对全部物种求数值梯度代价高，被否。
- **随机盲突变 + 过滤** — 实现最简单、无偏；但在几十个可突变维度上搜不到有用解（组合空间），且会大量浪费评估预算，因此改为挂在压力上的定向策略。
- **在游戏主线程中同步跑完整 Auto-Evo** — 省掉线程调度与外部效果换算；但一次 run 的步骤数随 Patch×物种增长，会阻塞帧与 UI，因此默认在后台 `Task` 中按步骤执行，只在加载/全速场景用并发批处理。
- **让 `Why my species died` 只给总分** — 实现便宜；但玩家与调试都需要分项，因此保留 `EnergyResults` 与 `SpeciesPatchEnergyResults`（`RunResults.cs:1689-1747`）。

## Consequences

- **收益**：新增资源/环境因子只需在 `GenerateMiche` 挂分支并写一个 `SelectionPressure`；人口有明确上限与灭绝阈值；每种突变都能回溯到“哪个压力推动、在哪个节点通过了相对比较”；后台加速让“进入编辑器时一代已算完”成为常态；预测与正式 run 共用同一套算法。
- **代价与已知上限**：
  - 不可复现：并发步骤完成顺序与未设种子的 `CalculatePopulation` 使两次运行结果可能不同，拖累调试与回归测试。
  - `Miche.GetHashCode` 包含可变的 `Occupant`（`Miche.cs:370` 有 TODO），Miche 不能安全地作为字典键，`ModifyExistingSpecies` 因此必须在插入前缓存叶节点引用。
  - 选择压力/突变策略/权重表是硬编码在 C#（`AutoEvoGlobalCache`、`GenerateMiche`），不是数据驱动；调参要改代码。
  - `StrictNicheCompetition` 的平方让优势者赢家通吃，对“共享生态位”的物种对可能过于严苛；其设计动机未文档化。
  - `AUTO_EVO_CHUNK_AMOUNT_NERF=0.01` 的 `amount^0.01` 是保险式亚线性惩罚，作者注释承认非严格推导。
  - 何时重访：若需要回放/多人/确定性测试，需要给所有随机点传种子并固定并发归约顺序；若压力种类显著增加，应把权重与分支表迁进配置。
- **验证**：
  - 结构：`src/auto-evo/Miche.cs:28-53`、`213-309`、`388-406`；`src/auto-evo/steps/GenerateMiche.cs:43-73`、`95-256`；`src/auto-evo/AutoEvoGlobalCache.cs:48-109`。
  - 评分/能量：`src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-189`；`ChunkCompoundPressure.cs:107-272`；`Constants.cs:1603-1605`。
  - 人口：`src/auto-evo/simulation/MichePopulation.cs:15-48`、`289-447`。
  - 突变：`src/auto-evo/steps/ModifyExistingSpecies.cs:30`、`183-320`、`361-400`；`Constants.cs:1331`、`1487-1488`、`1661`。
  - 调度与并发：`src/auto-evo/AutoEvoRun.cs:72-89`、`449-503`、`587-702`；`src/auto-evo/IRunStep.cs:7-22`。
  - 文档与测试：`doc/auto_evo.md:12-75`；`test/auto_evo.tests/MichePopulationTests.cs`；`doc/testing.md:12-21`。
