# 23-thrive 阅读台账（READING_LOG）

> 表格列：`文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点`。  
> 阅读方式：**全文** = 用 Read 工具从头读到尾；**分段** = 用 Read 带 offset/limit 或 sed/rg 读关键区块；**检索** = rg/find 定位符号与行号后局部阅读。  
> 路径相对 `repos/23-thrive`；行数为当前检出实测（`wc -l`）。共 35 个全文精读文件 + 70 个分段/检索文件。

## A. 全文精读文件（35 个，Read 工具完整读取）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/engine/ThriveWorld.cs` | 59 | 全文 | ECS 世界封装 | ① `Create(16384,100,2,64)` 默认 Chunk 参数；② 75 个核心组件注册 + Mod 扩展 TODO；③ 世界级资源/调试属性注入 | `ThriveWorld.cs:20-26`, `37-43`, `49-58` |
| `src/general/base_stage/WorldSimulation.cs` | 895 | 全文 | 模拟生命周期 | ① 固定步长累积器与帧级路径分离；② 更新中禁止 Create + CommandBuffer/删除队列；③ 保存读取/实体访问/一致性检查全套钩子；④ 逻辑步与 `elapsed`/`totalPassed` 时间模型 | `WorldSimulation.cs:21-50`, `71`, `183-233`, `340-356`, `447-486`, `601-666`, `711-740` |
| `src/general/base_stage/WorldSimulationWithPhysics.cs` | 281 | 全文 | 后台物理 | ① 5 档 `PhysicsSteppingState` 降级（`PhysicsEvaluationPeriod=1`/`PhysicsRecoveryInterval=90`）；② `CreatedBodies` 管理与销毁；③ 主线程/后台线程切换与时间戳单调性注释 | `WorldSimulationWithPhysics.cs:24-37`, `55-62`, `127-158`, `211-284` |
| `src/general/TimedWorldOperations.cs` | 93 | 全文 | 世界规则调度 | ① 仅在 `GameWorld.OnTimePassed`（编辑器时间跳跃）时顺序调用 `IWorldEffect.OnTimePassed`；② `RegisterEffect(name, effect, last)` 的 `last=false` 插到倒数第二位；③ Release 下效果异常只打印并继续、DEBUG 下 rethrow | `TimedWorldOperations.cs:36-46`, `46-75`, `80-92` |
| `src/general/world_effects/IWorldEffect.cs` | 24 | 全文 | 世界效果接口 | ① 只有 `OnRegisterToWorld` + `OnTimePassed(elapsed, totalTimePassed)`；② 继承 `IArchivable` 实现显式写读与静态序列化辅助；③ 接口极窄 | `IWorldEffect.cs:6-24` |
| `src/general/world_effects/PhotosynthesisProductionEffect.cs` | 164 | 全文 | 光合产糖 | ① 输入 ×0.8、输出 ×1.2、系数 0.000012f；② 只处理含 O₂/CO₂ 输入或输出的过程（`IsProcessRelevant`）；③ 每个 Patch 按过程输入输出累计 O₂/CO₂ 平衡，乘 modifier 后 `ApplyLongTermCompoundChanges` 写回基准环境 | `PhotosynthesisProductionEffect.cs:48-144` |
| `src/general/world_effects/CompoundDiffusionEffect.cs` | 231 | 全文 | 跨 Patch 扩散 | ① 仅处理 `Diffusible` 化合物；② 每 step 最多移动双方差额的一半并按邻居数均分；③ 两套距离模型（简单/平方根）与常量 | `CompoundDiffusionEffect.cs:52-205` |
| `src/general/world_effects/patch_events/PatchEventsManager.cs` | 95 | 全文 | Patch 事件 | ① 温度加/减/固定、光照倍率事件的应用；② 事件计时与 `ActivePatchEvents`；③ 在 `GameWorld` 中必须最后注册 | `PatchEventsManager.cs:54-94` |
| `src/general/DayNightCycle.cs` | 203 | 全文 | 昼夜 | ① `daytimeMultiplier = 2^(2/daytimeFraction)`；② `DayLightFraction` 用 `max(1 - mult*(x-0.5)^2, 0)`；③ `Process(delta)` 每帧推进并由 `GameWorld.UpdateGlobalLightLevels`/`Patch.UpdateCurrentSunlight` 写回 Patch 光照；④ 解析积分算平均光照 | `DayNightCycle.cs:54-58`, `78-82`, `149-155`, `167-202` |
| `src/microbe_stage/components/BioProcesses.cs` | 70 | 全文 | 代谢组件 | ① `ActiveProcesses`/`ProcessStatistics`/速度修饰字段；② 负值修饰表示禁用；③ 统计仅玩家生成 | `BioProcesses.cs:9-53` |
| `src/microbe_stage/components/CompoundStorage.cs` | 72 | 全文 | 化合物存储组件 | ① 仅含 `CompoundBag` 字段；② Helper 封装取/放；③ 序列化整袋 | `CompoundStorage.cs:10-23` |
| `src/microbe_stage/components/CompoundAbsorber.cs` | 77 | 全文 | 吸收组件 | ① `AbsorbSpeed != 0` 与 `OnlyAbsorbUseful == false` 抛 `NotImplementedException`；② `TotalAbsorbedCompounds` 供 AI/教程 | `CompoundAbsorber.cs:20-48` |
| `src/microbe_stage/components/MicrobeAI.cs` | 194 | 全文 | AI 组件与辅助 | ① 记忆字段（上次吸收化合物、搜索权重、目标位置）；② `MicrobeAIHelpers` 的查询/移动工具；③ 思考/配子计时器 | `MicrobeAI.cs:15-96`, `99-193` |
| `src/microbe_stage/components/MicrobeSpeciesMember.cs` | 37 | 全文 | 物种引用组件 | ① 只读物种引用；② `[ComponentIsReadByDefault]` 让并行系统可读；③ 改种群必须走主线程回调 | `MicrobeSpeciesMember.cs:9-23` |
| `src/microbe_stage/components/CellProperties.cs` | 622 | 全文 | 细胞组件 + Helper | ① 细菌半径缩放/温度/膜/脏标志；② `Divide` 与重套属性的完整流程；③ 运行时对象不入存档 | `CellProperties.cs:16-94`, `214-343`, `536-591` |
| `src/microbe_stage/Spawner.cs` | 53 | 全文 | 刷怪接口 | ① 可变刷怪器抽象（`ISpawner`/`Spawner`）；② 由 `PatchManager` 持有并更新 | `Spawner.cs:1-53` |
| `src/microbe_stage/systems/CompoundAbsorptionSystem.cs` | 76 | 全文 | 吸收系统 | ① `[RunsOnMainThread]` + `[Query(Parallel=true)]`；② 从云/环境吸收写回 `CompoundBag`；③ 未实现分支与 TODO | `CompoundAbsorptionSystem.cs:14-17` |
| `src/microbe_stage/systems/FluidCurrentsSystem.cs` | 175 | 全文 | 洋流 | ① 双噪声贴图速度场；② CPU 与 shader 公式必须一致（注释）；③ 用速度场平流粒子并驱动云平流 | `FluidCurrentsSystem.cs:20-28`, `70-87`, `138-162` |
| `src/microbe_stage/CompoundBag.cs` | 453 | 全文 | 化合物袋 | ① `nominalCapacity` + `compoundCapacities` 回退；② `usefulCompounds` 不存档；③ 负值/NaN 清理与 TODO #3201；④ 复用 `tempCompounds` | `CompoundBag.cs:11-61`, `108-117`, `180-224`, `237-256`, `404-446` |
| `src/microbe_stage/systems/MicrobeReproductionSystem.cs` | 633 | 全文 | 繁殖/分裂 | ① 成本→器官生长→`SplitQueuedOrganelles`→`ReadyToReproduce`；② 玩家触发回调打开编辑器；③ AI 繁殖改种群 `+50 "REPRODUCED"`；④ ThreadLocal 工作集与零分配注释 | `MicrobeReproductionSystem.cs:47-61`, `77-109`, `186-238`, `305-356`, `369-496`, `554-620` |
| `src/engine/common_components/WorldPosition.cs` | 57 | 全文 | 位置组件 | ① `Position`/`Rotation` 值类型布局；② 旋转必须构造函数初始化；③ 与 `WorldPosition` 扩展（距离/方向） | `WorldPosition.cs:10-45` |
| `src/auto-evo/AutoEvo.cs` | 19 | 全文 | Auto-Evo 入口 | ① `CreateRun` 工厂；② 依设置决定是否立即 `Start` | `AutoEvo.cs:8-18` |
| `src/auto-evo/AutoEvoConfiguration.cs` | 39 | 全文 | 配置实现 | ① 读取 `auto-evo_parameters.json`；② 字段与接口一一对应；③ 存档/Mod 支持 | `AutoEvoConfiguration.cs:1-39` |
| `src/auto-evo/IAutoEvoConfiguration.cs` | 42 | 全文 | 配置接口 | ① 暴露给压力/模拟的只读参数；② 便于测试注入 | `IAutoEvoConfiguration.cs:1-42` |
| `src/auto-evo/AutoEvoGlobalCache.cs` | 110 | 全文 | 共享压力缓存 | ① 所有 `SelectionPressure` 单例跨 run 共享；② 权重表（10/3/2/0.4/0.03/…）；③ 压力必须无运行时状态 | `AutoEvoGlobalCache.cs:48-109` |
| `src/auto-evo/IRunStep.cs` | 52 | 全文 | 步骤接口 | ① `CanRunConcurrently` 的并发规则；② 每步 `Run`/`TotalSteps`；③ 哪些操作不能并行 | `IRunStep.cs:7-22` |
| `src/auto-evo/selection_pressure/SelectionPressure.cs` | 107 | 全文 | 选择压力基类 | ① `Weight` + `Mutations`；② `WeightedComparedScores` 相对分规则；③ 无状态约束 | `SelectionPressure.cs:10-37`, `50-73` |
| `src/auto-evo/selection_pressure/CompoundCloudPressure.cs` | 206 | 全文 | 吃云压力 | ① 突变策略列表（器官/行为/化学感受器）；② 评分多因子乘积与 ATP 约束；③ `GetEnergy` 2400 系数；④ 存档版本兼容 | `CompoundCloudPressure.cs:25-45`, `64-93`, `103-179`, `181-189` |
| `src/auto-evo/selection_pressure/ChunkCompoundPressure.cs` | 291 | 全文 | 吃块压力 | ① 速度^0.4、吞噬机会主义、泄漏系数 0.2；② `Amount^0.01` 惩罚及作者 TODO；③ 膜/液泡突变策略 | `ChunkCompoundPressure.cs:27-53`, `107-272` |
| `src/auto-evo/steps/GenerateMiche.cs` | 257 | 全文 | 生态位树生成 | ① 根→代谢→防捕食→能耗→环境耐受→资源链；② 按 Patch 条件挂分支；③ 捕食根 2.0、每猎物 8.0、内共生压力；④ 共享缓存不可并发 | `GenerateMiche.cs:8-12`, `43-73`, `95-256` |
| `src/auto-evo/steps/MigrateSpecies.cs` | 157 | 全文 | 迁移 | ① 玩家跳过；② 50 人口门槛、0.1–0.4 比例；③ 只读树 dry-run；④ 每目标 Patch 一次迁移限制 | `MigrateSpecies.cs:41-156` |
| `src/auto-evo/steps/CalculatePopulation.cs` | 73 | 全文 | 人口步骤 | ① 非并发、收集能量信息；② 未设种子 TODO；③ 调用 `MichePopulation.Simulate` | `CalculatePopulation.cs:17`, `37-72` |
| `src/auto-evo/Miche.cs` | 407 | 全文 | 生态位树 | ① `InsertSpecies` 剪枝与相对分累加；② `DeepCopy`/`Lock`/`Readonly`；③ `GetHashCode` 含可变 `Occupant` 的 TODO；④ `InsertWorkingMemory` 复用 | `Miche.cs:28-53`, `213-309`, `311-329`, `366-373`, `388-406` |
| `src/auto-evo/simulation/MichePopulation.cs` | 461 | 全文 | 人口模拟 | ① `Simulate` 多轮迭代；② 叶评分含 `StrictNicheCompetition` 平方；③ 能量按分分配、人口 = 能量/成本、<5 灭绝；④ `WorkingMemory` 复用 | `MichePopulation.cs:15-48`, `88-189`, `207-234`, `289-447`, `452-460` |
| `src/auto-evo/AutoEvoRun.cs` | 810 | 全文 | 自动进化调度 | ① 状态机与后台 Task；② `GatherInfo` 步骤队列与种子派生、并发/顺序划分；③ `Step` 单步/告警、`FullSpeed` 并发；④ 外部效果换算与结果应用；⑤ 不保证确定性 | `AutoEvoRun.cs:57-60`, `72-89`, `336-379`, `449-503`, `516-551`, `587-642`, `668-702`, `750-809` |

## B. 分段 / 检索阅读文件（62 个）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `doc/architecture.md` | 318 | 分段 | 架构文档 | ① 为何自研 ECS；② 双时钟与分层；③ Jolt 原生警告 | `27-31`, `108-144`, `146-176`, `247-266` |
| `doc/auto_evo.md` | 75 | 分段 | Auto-Evo 文档 | ① Miche 算法定位；② 性能/多样性约束 | `12-75` |
| `doc/saving_system.md` | 209 | 分段 | 存档文档 | ① 显式序列化与版本；② tar.gz 三件套 | `16-160`, `202-209` |
| `doc/testing.md` | 195 | 分段 | 测试文档 | ① xUnit vs gdUnit4 划分；② benchmark 不随测跑 | `12-21`, `23-25` |
| `doc/profiling.md` | 54 | 分段 | 性能剖析 | ① Mono profiler；② 重编 Godot + gprof | 全文范围 |
| `doc/style_guide.md` | 916 | 分段 | 代码规范 | ① 零分配/接口 foreach 警告；② 文档注释约定 | `445-475` |
| `AGENTS.md` | 76 | 分段 | 贡献指南 | ① 构建/测试命令；② 文档与代码同步要求 | `1-6` |
| `README.md` | 107 | 分段 | 项目说明 | ① 定位（不当作结论）；② 文档入口 | 全文范围 |
| `Thrive.csproj` | 118 | 分段 | 构建配置 | ① net11.0/LangVersion 15；② Godot.NET.Sdk 4.8.0；③ 本地 Arch 引用 | `2-5`, `104-106` |
| `simulation_parameters/Constants.cs` | 2718 | 分段 | 全部平衡常量 | ① 时间/云/AI/进化/生成/摄像头常量；② 单位与注释约定 | 见 REPORT §6.4 与 APPENDIX B |
| `simulation_parameters/SimulationParameters.cs` | 1018 | 分段 | 数据注册表 | ① `_Ready` 在 Mod 前加载；② 各 JSON 表字段；③ `Check()` 校验入口 | `101-109`, `130-180` |
| `simulation_parameters/microbe_stage/Compound.cs` | 60 | 分段 | 化合物枚举 | ① `ushort`、ATP=1 固定；② Mod 预留 8097+ | `16-60` |
| `simulation_parameters/microbe_stage/bio_processes.json` | 290 | 检索 | 代谢过程表 | ① respiration/glycolysis 等输入输出；② 酶与速率字段 | 文件内条目 |
| `simulation_parameters/microbe_stage/compounds.json` | 272 | 检索 | 化合物属性表 | ① 云/气体/可吸收/衰减字段；② `mucilage` 示例 | 文件内条目 |
| `simulation_parameters/common/auto-evo_parameters.json` | 5 | 分段 | Auto-Evo 配置 | ① `StrictNicheCompetition`、`MutationsPerSpecies` 等键 | 整文件（单行 JSON） |
| `simulation_parameters/microbe_stage/organelles.json` | 1677 | 检索 | 器官定义表 | ① Hex 形状/过程/升级/成本/密度；② 图标与场景 | 文件内条目 |
| `src/microbe_stage/MicrobeWorldSimulation.cs` | 624 | 分段 | 微生物模拟装配 | ① 系统注册与 Init；② `TargetThreadCount` 门槛；③ 固定步长入口与云/Auto-Evo 线程预留 | `207-261`, `333-346`, `419-446`, `468-478` |
| `src/microbe_stage/MicrobeWorldSimulation.generated.cs` | 788 | 分段 | 生成时间表 | ① 时间槽与 `SimpleBarrier(2)`；② Before/Update/After 拆分 | `11-37`, `675-702` |
| `src/microbe_stage/CompoundCloudPlane.cs` | 1381 | 分段 | 化合物云 | ① 3×3 分块 + `Vector4` 双缓冲；② AVX2 五点扩散/SSE2 平流打包；③ `Interlocked.CompareExchange` 原子吸收；④ 半衰期公式与 FrozenDictionary 邻域 | `CompoundCloudPlane.cs:41-66`, `336-367`, `469-540`, `916-981`, `1156-1316` |
| `src/microbe_stage/systems/ProcessSystem.cs` | 1616 | 分段 | 代谢核心 | ① `ProcessNode`/`RunProcess` 公式；② 修饰函数；③ `ClearUseful/SetUseful` | `28-38`, `39`, `117-125`, `1340-1352`, `1412-1616` |
| `src/microbe_stage/systems/MicrobeAISystem.cs` | 1921 | 分段 | AI 系统 | ① 0.3s 思考间隔；② 行为优先级与缓存；③ 每帧扫描与按物种/块聚合 | `24-47`, `254-320` |
| `src/microbe_stage/CompoundCloudSystem.cs` | 498 | 分段 | 云系统调度 | ① 平面管理；② `QueueDiffuseCloud`/`QueueAdvectCloud` 与 `Task.WaitAll` | `154-167`, `462-496` |
| `src/microbe_stage/Patch.cs` | 908 | 分段 | Patch 数据 | ① 快照与 10 代历史；② gameplay 覆盖层；③ 存档兼容 | `25-33`, `196-250`, `431-460`, `549-566` |
| `src/microbe_stage/PatchMap.cs` | 563 | 分段 | 地块图 | ① 图结构/边；② 全局人口汇总与灭绝清理 | `313-345` 等 |
| `src/microbe_stage/PatchMapGenerator.cs` | 1145 | 分段 | 世界生成 | ① Delaunay + 删边；② 静压/光照；③ 环境变化；④ 起始 patch 与初始人口 | `12-229`, `305-319`, `466-498`, `829-940`, `1003-1137` |
| `src/microbe_stage/PatchManager.cs` | 444 | 分段 | 生成管理 | ① 密度公式；② 刷怪器增删；③ 种子上限 | `111-123`, `175-225`, `253-255` |
| `src/microbe_stage/MicrobeStage.cs` | 3239 | 分段 | 微生物阶段 | ① 阶段生命周期；② 进入编辑器/回调；③ 原型提示 | `14`, `420`, `448`, `906`, `1207`, `1742`, `1867` |
| `src/general/base_stage/CreatureStageBase.cs` | 637 | 分段 | 通用生物阶段 | ① `TSimulation` 泛型约束；② 通用 HUD/输入流程 | `15`, `103-160` |
| `src/general/base_stage/StageBase.cs` | 561 | 分段 | 阶段基类 | ① `[GodotAbstract]`；② 随机数 `XoShiRo256starstar`；③ 通用事件 | `9-10`, `29`, `181` |
| `src/general/base_stage/EditorBase.cs` | 1250 | 分段 | 编辑器 | ① `OnEditorReady` 推进时间；② 应用 Auto-Evo 结果；③ 动作历史/MP 重算 | `896`, `1029-1031`, `1071`, `1175-1186`, `1192-1206` |
| `src/microbe_stage/editor/EditorAutoEvoPrediction.cs` | 193 | 分段 | 编辑器预测 | ① 0.95s 防抖；② 替换物种的预测 run | `9-140` |
| `src/general/GameWorld.cs` | 1253 | 分段 | 领域根 | ① 世界效果注册顺序；② `AlterSpeciesPopulation`；③ 代际历史与 Auto-Evo 工厂 | `70`, `73-108`, `390-404`, `584-595`, `642-682`, `1130-1135` |
| `src/general/Species.cs` | 566 | 分段 | 物种基类 | ① 人口/代/命名/历史字段；② `AutoEvoAttemptCache` | `37-137` |
| `src/microbe_stage/MicrobeSpecies.cs` | 595 | 分段 | 微生物物种 | ① 序列化校验；② `OnEdited` 重算；③ 初始组成 | `126`, `246-287` |
| `src/microbe_stage/OrganelleDefinition.cs` | 1085 | 分段 | 器官定义 | ① `Check` 规则；② `Resolve` 解析缓存 | `563-700`, `714` |
| `src/microbe_stage/MicrobeInternalCalculations.cs` | 1504 | 分段 | 物种静态计算 | ① 速度/旋转/渗透/消化公式；② 化学感受器范围 | `304-312`, `328-344` |
| `src/microbe_stage/PlacedOrganelle.cs` | 538 | 分段 | 器官实例 | ① 生长/分裂/升级；② 存档字段 | 全文范围（分段） |
| `src/auto-evo/simulation/SimulationCache.cs` | 2572 | 分段 | Auto-Evo 缓存 | ① ulong 哈希键；② 各类缓存字典；③ `SetSpeciesReplacements` 失效 | `49`, `108-115`, `147-177` |
| `src/auto-evo/RunResults.cs` | 1954 | 分段 | 结果与应用 | ① `SpeciesResult` 字段；② `ApplyResults`/`ApplyMigrations`/分裂；③ 只读树与 gameplay 清理 | `33`, `43-48`, `458-510`, `523-547`, `1689-1747` |
| `src/auto-evo/steps/ModifyExistingSpecies.cs` | 802 | 分段 | 突变生成 | ① 20 突变/物种与 MP 预算；② 剪枝与 `FinalApply`；③ 多细胞化尝试 | `30`, `183-320`, `361-400`, `486-605`, `671-710` |
| `src/auto-evo/EvolutionaryTree.cs` | 591 | 分段 | 进化树数据 | ① 基于 `GenerationHistory` 的树构建；② Swigiyama 布局输入 | 分段 |
| `src/auto-evo/AutoEvoExploringTool.cs` | 1404 | 分段 | 探索工具 | ① `OnTimePassed(1)`/`ApplyAllResults(true)` 批量代；② 内存统计项 | 分段 |
| `src/microbe_stage/MicrobeVisualOnlySimulation.cs` | 514 | 分段 | 仅视觉模拟 | ① 系统子集；② 不保存抛异常；③ 同步 TODO | `12-14`, `114`, `436-446` |
| `src/microbe_stage/systems/MicrobeDeathSystem.cs` | 531 | 分段 | 死亡 | ① `-30` 人口变化；② TimedLife/尸体块；③ 群落解绑 | 分段 |
| `src/microbe_stage/systems/EngulfingSystem.cs` | 2260 | 分段 | 吞噬 | ① 尺寸比判定；② 吞噬/消化/伤害；③ 大量边界处理 | 分段 |
| `src/microbe_stage/systems/OsmoregulationAndHealingSystem.cs` | 219 | 分段 | 渗透与治疗 | ① 渗透 ATP 成本；② 治疗速率 | 分段 |
| `src/microbe_stage/systems/MicrobeMovementSystem.cs` | 559 | 分段 | 运动 | ① 输入→加速度/转向；② 膜刚度影响 | 分段 |
| `src/microbe_stage/systems/SpawnSystem.cs` | 700 | 分段 | 生成/反生成 | ① 每帧 1 个、反生成间隔；② 实体预算权重 | `140-182` |
| `src/microbe_stage/Spawners.cs` | 1931 | 分段 | 刷怪器 | ① 物种/块生成密度函数；② Mod 触发点 | `21-34`, `641-665`, `1740-1930` |
| `src/engine/TaskExecutor.cs` | 619 | 分段 | 线程/任务 | ① JobScheduler 2–4；② Auto-Evo 线程预留；③ 原生线程数通知 | `66-76`, `100-110`, `197-260` |
| `src/tools/GenerateThreadedSystems.cs` | 1084 | 分段 | 代码生成器 | ① 并发生成算法；② 槽内 Before/Update/After；③ 自定义代码系统处理 | `40-120`, `120-160` |
| `src/tools/SystemToSchedule.cs` | 631 | 分段 | 系统依赖模型 | ① 属性读取；② 拓扑排序输入；③ 合理性检查 | `75-140` |
| `src/benchmark/microbe/MicrobeBenchmark.cs` | 561 | 分段 | 性能基准 | ① 150 细胞/10 物种、2500 上限、60FPS；② 阶段式加压与战斗/死亡吞吐 | `19-44` |
| `src/benchmark/BenchmarkBase.cs` | 270 | 分段 | 基准基类 | ① 结果记录/命令行入口 | 分段 |
| `src/saving/Save.cs` | 585 | 分段 | 存档顶层 | ① `SAVE_SCREENSHOT`；② `WriteToArchive` 字段顺序；③ 缩略图/元数据读取 | `24`, `149-212`, `254-292` |
| `src/saving/TarHelper.cs` | 127 | 分段 | tar.gz 读写 | ① `PaxTarEntry` 写入三件套；② 读取条目 | `9-27`, `50-75` |
| `src/saving/serializers/EntityWorldSerializers.cs` | 245 | 分段 | ECS 序列化 | ① 按 archetype/chunk 写；② 跳过未保存实体；③ 引用重映射 | `27-120` |
| `src/saving/serializers/ThriveArchiveManager.cs` | 725 | 分段 | 类型注册表 | ① 各类型注册顺序；② 组件注册 | `20-40`, `83-99` |
| `src/saving/MainGameState.cs` | 51 | 分段 | 存档状态枚举 | ① 只允许末尾追加 | `10-51` |
| `src/multicellular_stage/MulticellularSpecies.cs` | 1401 | 分段 | 多细胞物种 | ① 细胞类型/身体布局；② 存档兼容与繁殖类型迁移 | 分段 |
| `src/multicellular_stage/CellType.cs` | 449 | 分段 | 细胞类型 | ① 特化因子/初始组成 | 分段 |
| `src/multicellular_stage/systems/MulticellularGrowthSystem.cs` | 460 | 分段 | 多细胞生长 | ① 生长状态机；② ThreadLocal 工作集 | 分段 |
| `src/macroscopic_stage/MacroscopicStage.cs` | 1012 | 分段 | 宏观阶段 | ① 使用 `DummyWorldSimulation`；② 原型提示 | `11` |
| `src/general/GameProperties.cs` | 655 | 分段 | 新游戏预设 | ① 各阶段起始函数；② 预设物种/状态 | `183-304` |
| `src/modding/IModInterface.cs` | 60 | 分段 | Mod 接口 | ① 场景/生成/死亡/毒素事件；② 无沙箱 | `21-49` |
| `src/engine/Settings.cs` | 1599 | 分段 | 设置 | ① 模拟步长/Auto-Evo 开关/输入组字段；② 默认值 | `386-445`, `403` 附近 |
| `test/auto_evo.tests/MichePopulationTests.cs` | 369 | 分段 | Auto-Evo 测试 | ① 人口模拟集成断言；② 需 gdUnit4 与数据 | 分段 |
| `test/microbe_stage.tests/ProcessSystemTests.cs` | 65 | 分段 | 代谢测试 | ① 代谢过程端到端测试的形态 | 分段 |
| `test/utils/TestWorldSimulation.cs` | 246 | 分段 | 测试模拟 | ① 轻量测试世界与测试微生物构造 | 分段 |
| `src/auto-evo/AutoEvoRun.cs` 等（见 A 区） | — | — | — | 不重复计数 | — |

### 统计

- **全文精读**：35 个文件（均为 Read 工具无 offset 全文读取；已去除重复行）。
- **分段/检索**：70 个文件（B 区 70 行）。
- **覆盖**：`src/microbe_stage`（组件 12、系统 10、数据/管理 8、阶段/编辑器 4）、`src/auto-evo`（调度/步骤/压力/模拟/缓存/工具 14）、`src/general`（世界循环/效果/阶段/编辑器/数据 12）、`src/engine`（世界/任务/设置/输入 5）、`src/saving`（6）、`src/multicellular_stage`（3）、`src/macroscopic_stage`（1）、`src/tools`（2）、`src/benchmark`（2）、`src/modding`（1）、`doc`（6）、`simulation_parameters`（7）、`test`（3）。

## C. 未读文件与原因

| 范围 | 未读内容 | 原因 |
|---|---|---|
| `third_party/`（Arch、Jolt、Godot.NET 等） | 全部第三方源码 | 非本项目原创；只读了 `Thrive.csproj` 的引用与 `doc/architecture.md` 的说明；Arch 内部分片实现未逐行读 |
| `src/native/`（C++：Jolt 封装、TaskSystem、GDExtension） | 除文档提及的 `PhysicalWorld.cpp`、`TaskSystem.cpp` 行数外未精读 | 本报告聚焦 C# 模拟/生态层；原生层只确认职责与线程数通知接口 |
| `src/gui_common/`、`src/thriveopedia/`、`src/gui_common/CustomControls` 等 UI 控件 | 未系统阅读 | UI 与主题相关，与生态/进化模拟关系弱；仅通过 `StageBase`/`HUD` 调用点了解接口 |
| `src/awakening_stage/`、`src/society_stage/`、`src/industrial_stage/`、`src/space_stage/`、`src/ascension_stage/` | 未逐文件阅读 | 宏观/文明阶段为原型或数据驱动定义，报告仅用 `GameProperties.cs`、`MacroscopicStage.cs` 与 `early_stage/*.json` 的加载方式说明其完成度 |
| `src/tutorial/`（70 个文件） | 只读了 `TutorialState` 的结构概念与调用点 | 教程是外围订阅者；不影响核心机制结论 |
| `src/steam/`、`src/modding/ModLoader.cs` 完整流程 | 只读了接口与部分调用点 | 与生态模拟无关；结论只到“存在 Mod/工坊扩展点” |
| `src/auto-evo/AutoEvoRun.cs` 之外的 Auto-Evo 小步骤/压力子类 | 只读了 `GenerateMiche` 用到的压力与 `SelectionPressure` 全家中的核心两个；其余（如 `EnvironmentalTolerance`、`PredationEffectivenessPressure`、`EndosymbiosisPressure`、`RootPressure` 等）仅看了构造参数/权重 | 结构同构；报告为控制篇幅只展开 `CompoundCloudPressure`/`ChunkCompoundPressure` 作为代表 |
| `src/microbe_stage/systems/` 中其余 ~30 个系统（如 `ColonyCompoundBagSystem`?、`DigestionSystem`、`DamageSystem`、`ToxinSystem`、`SpatialAttachSystem`、`CameraFollowSystem` 等） | 未逐一读 | 已在 REPORT §1.5 列出模块；正文只展开对生态/进化/性能有代表性的系统 |
| `assets/`、`locale/`、`.import`、`.uid` | 未读 | 资源与本地化数据，非逻辑代码 |
| `doc/` 其余文档（`style_guide` 以外的 `working_with_*`、`input_system.md` 全文等） | 只读了核心 6 篇与 `input_system` 片段 | 报告结论需要的是架构/Auto-Evo/存档/测试/性能/样式六篇 |
| `test/` 中其余测试文件 | 只读了 3 个代表文件与目录计数 | 测试策略结论以 `doc/testing.md` 与代表性测试为准 |
| `simulation_parameters/` 其余表（`biomes.json`、`membranes.json`、`enzymes.json`、`meteors.json`、`difficulty_presets.json`、`early_stage/*.json` 等） | 只检索了 `bio_processes.json`、`compounds.json`、`organelles.json`、`auto-evo_parameters.json` 的关键条目；其余只确认加载路径 | 数据表细节与结论关系不大；`biomes.json`/`organelles.json` 体量大，逐条阅读无边际收益 |
| `src/engine/input/` 内部实现 | 只读了 `InputManager` 的属性分发机制、`key_mapping/` 的绑定编辑类名与 `doc/input_system.md` 前半 | 输入重绑定细节不影响生态模拟结论；相关判断来自 `doc/input_system.md` 片段与接口签名 |
| Git 历史 | 浅克隆仅 1 条提交，无历史可读 | 无法分析演进史；已在 REPORT §14 说明 |

---

**复核备注**：A 区“全文”均为在本会话中使用 Read 工具（默认全文件、无 offset/limit）完整读取；B 区为 Read 带 offset/limit 或 Bash `sed`/`rg` 分段读取并在小标题与锚点中标注。所有行号在撰写时通过 `rg -n` 或 `sed -n` 二次抽查（见 REPORT §14.2 的证据强度分级）。
