# 23-thrive 精炼摘要

- 项目：Thrive（开源《孢子》精神续作，Revolutionary Games Studio） | 来源：https://github.com/Revolutionary-Games/Thrive | commit：`7e87227`（2026-12-17） | 许可证：GPLv3
- 技术栈：C#（net11.0 / LangVersion 15，Godot.NET.Sdk 4.8）+ Godot 4 + Arch ECS（本地 fork，源码生成时间表）+ 原生 C++（Jolt、GDExtension、TaskSystem）+ JSON 数据驱动注册表 | 规模：约 8789 个文件（不含 .git），`.cs` 1803 个，`src/` 代码集中在 `microbe_stage`、`engine`、`general`、`auto-evo`
- 架构范式：混合——局内实体用 ECS + 属性声明式系统生成，生态/物种/历史用 OOP 领域对象，场景/UI 用 Godot 节点，规则数据用 JSON 注册表
- 一句话定位：把“单细胞代谢→多细胞→宏观→文明→太空”做进同一套物种/世界数据模型的演化模拟；目前最成熟、最可借鉴的是微生物阶段的 **ECS 实时模拟 + Miche 生态位 Auto-Evo + 化合物云/流场**
- 成熟度：活跃（`Thrive.csproj:2-5` 用 net11/Godot 4.8，`doc/` 与代码同步维护；但宏观/文明阶段多为原型：`MacroscopicStage.cs:11` 用 `DummyWorldSimulation`）

## 五大精华

1. **纯模拟 ECS + 表现投影**：`WorldSimulation` 用固定 1/60 步长跑逻辑，帧级 `ProcessFrameLogic` 只允许颜色/着色器类系统（`WorldSimulation.cs:36`, `183-233`, `340-356`；`doc/architecture.md:108-120`）；Godot 节点、物理体、膜网格只是投影，同一物种定义还能用 `MicrobeVisualOnlySimulation` 做编辑器预览（`MicrobeVisualOnlySimulation.cs:12-14`）。
2. **属性声明 + 代码生成的系统时间表**：`[RunsAfter]/[ReadsComponent]/[WritesToComponent]/[RunsOnMainThread]/[RuntimeCost]` 由 `GenerateThreadedSystems`（`src/tools/GenerateThreadedSystems.cs`）拓扑排序成 `SimpleBarrier(2)` 时间槽与 Before/Update/After 三元组（`MicrobeWorldSimulation.generated.cs:11-37`, `675-702`），更新期禁止 `Create`，改用 CommandBuffer/删除队列（`WorldSimulation.cs:374-388`, `447-486`, `822-893`, `711-740`）。
3. **Miche 生态位树 + 选择压力 + 定向突变**：每 Patch 的树由生存硬约束到资源、捕食逐级展开（权重 10/3/2/0.4/0.03 等，`GenerateMiche.cs:43-73`、`AutoEvoGlobalCache.cs:48-109`）；插入用 `Score<=0` 剪枝与 `WeightedComparedScores` 相对分（`Miche.cs:213-309`、`SelectionPressure.cs:50-73`）；评分是速度/容量/行为/ATP 的多因子乘积（`CompoundCloudPressure.cs:103-179`）；突变策略挂在压力上、每代仅 ~20 个候选并剪枝（`ModifyExistingSpecies.cs:30`, `361-400`）。
4. **能量守恒式人口**：每 Patch 叶节点 `GetEnergy` 按适应度份额分给物种，`newPop = energy / (静止消耗 + 运动消耗×活动度)`，无叶占位或 `<5` 即灭绝（`MichePopulation.cs:289-447`；`Constants.cs:1576`）；生态位能量：云 `Density*Amount*2400`、块 `Amount^0.01*Density*9e7`（`Constants.cs:1603-1605`）。
5. **后台每代 Auto-Evo + 双账本**：`AutoEvoRun` 是 `GatheringInfo→Stepping→Ended` 状态机，跑在后台 Task，单步目标 5–20ms、`FullSpeed` 并发最多 1000 步（`AutoEvoRun.cs:72-89`, `587-702`）；局内死亡/繁殖写 `gameplayPopulations` 与 `ExternalEffects`，应用结果时合并（`Patch.cs:431-460`、`AutoEvoRun.cs:336-379`）；编辑器预测用同一套代码 0.95s 防抖（`EditorAutoEvoPrediction.cs:9-140`）。

## 可复用设计 Top 5（Must/Should）

- [Must] 双时钟（固定逻辑步 + 可变表现帧）：`WorldSimulation.cs:183-233`，`Constants.cs:20`（0.2s 截断）。
- [Must] 更新期禁结构修改 + CommandBuffer/删除队列：`WorldSimulation.cs:374-388`, `447-486`, `822-893`, `711-740`。
- [Must] 生态位树 + 相对分 + 硬约束剪枝：`Miche.cs:213-309`、`SelectionPressure.cs:50-73`。
- [Should] 定向突变策略（挂在压力上）+ 预算/剪枝/人口门槛：`SelectionPressure.cs:14-22`、`ModifyExistingSpecies.cs:254-400`。
- [Should] 显式版本化存档 + 实体引用重映射：`IArchivable`（`doc/saving_system.md:16-160`）、`EntityWorldSerializers.cs:27-120`。

## 避坑与不要照抄 Top 3

- 不要在系统更新中 `Create`/删除实体，也不要让 Godot 场景节点承载玩法状态（`WorldSimulation.cs:358-367`, `447-486`, `711-740`；`doc/architecture.md:26-29`）。
- 不要把 Auto-Evo 当确定性系统：显式种子不保证整体结果一致，`CalculatePopulation` 仍 `new XoShiRo256starstar()`（`AutoEvoRun.cs:57-60`；`CalculatePopulation.cs:67-69`）。
- 不要照搬 `SimulationCache` 的 `ulong` 哈希键与硬编码在 C# 的 `AutoEvoGlobalCache`/`GenerateMiche` 压力表（加维度/加压力要改代码且易错）。

## 独特亮点（其他项目没有的）

- `AutoEvoGlobalCache` 共享无状态 `SelectionPressure`，每条压力自带 `Mutations` 策略与 `GetEnergy`——把“生态位 + 适应度 + 变异算子”合成一个可组合对象。
- 代谢、云、流场、昼夜四者对同一组公式/常量的复用（如云评分读取玩法行为上限 400、昼夜修正共用 `DayNightCycle` 曲线）。
- 5 档后台物理降级状态机（`WorldSimulationWithPhysics.cs:181-263`）与 `ThreadLocal` 零分配工作集（`MicrobeReproductionSystem.cs:57-61`）。
- 游戏内可运行的性能基准（150 细胞/10 物种、压力至 2500 实体、60 FPS 目标，`MicrobeBenchmark.cs:19-44`）与双测试栈（xUnit 22 文件 + gdUnit4 44 文件，`doc/testing.md:12-21`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 先做“固定 tick + 纯数据世界 + 无渲染可跑 + 存档版本化”，再考虑表现与 ECS 框架。
- 生态演化做成“每季/每代批量评估”：环境产能 → 强制约束 → 资源/天敌竞争 → 人口 = 能量/成本 → 灭绝阈值。
- 性状变异用定向策略 + 小预算（每代 10–20 个候选），避免盲搜与指数爆炸。
- 玩家干预先落“外部效果”，由下一轮演化合并；编辑器预测跑同一套算法的无副作用副本。
- 从第一天加一个基准（N 实体 × M 系统）和“无头集成测试”，否则性能与回归不可控。
- 把“局内即时反馈”和“每代批量评估”当成两本账，用外部效果合并，避免玩家行为直接打乱后台演化计算。

## 局限与未验证项

- 未运行游戏/测试/构建：性能数字（5–20ms/步、60 FPS、2500 实体）均为代码目标值而非实测；测试用例数（约 347）按文件计数估算。
- 宏观/文明阶段（觉醒、社会、工业、太空）为原型或数据定义，不能视为已完成模拟。
- `StrictNicheCompetition` 平方的设计动机、`AUTO_EVO_CHUNK_AMOUNT_NERF` 的数学自洽性均无文档，报告相应解读标 `[推断]`。
- 本地 `.git` 浅克隆仅 1 条提交，无法分析演进史；`doc/profiling.md` 的 Mono/gprof 工具链是否仍适用未验证。

## 关键源码路径

- `src/general/base_stage/WorldSimulation.cs:36,183-214,358-367,447-486,711-740` — 双时钟、命令缓冲、更新期禁令
- `src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37,675-702` — 生成的时间槽
- `src/auto-evo/AutoEvoRun.cs:72-89,449-503,587-702` — Auto-Evo 调度与并发
- `src/auto-evo/Miche.cs:213-309`、`src/auto-evo/simulation/MichePopulation.cs:289-447` — 生态位插入与人口模拟
- `src/auto-evo/selection_pressure/CompoundCloudPressure.cs:103-189`、`ChunkCompoundPressure.cs:107-272` — 压力评分
- `src/auto-evo/steps/GenerateMiche.cs:43-73,95-256`、`AutoEvoGlobalCache.cs:48-109` — 树结构与权重
- `src/microbe_stage/systems/ProcessSystem.cs:1412-1616` — 代谢结算
- `src/microbe_stage/CompoundCloudPlane.cs:916-981,1156-1316` — 云扩散/平流
- `src/general/DayNightCycle.cs:54-58,149-153` — 昼夜公式
- `src/saving/serializers/EntityWorldSerializers.cs:27-120` — ECS 存档与重映射

## 置信度与推荐精读指数

- 置信度：高（35 个核心文件 Read 全文精读 + 70 个文件分段检索，115 条锚点核对；未运行代码） | 精读指数：★★★★★（5/5） | 原文报告：`reports/23-thrive/REPORT.md`（总字符 110,046，中文字符 22,900；另有 `APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/`）
