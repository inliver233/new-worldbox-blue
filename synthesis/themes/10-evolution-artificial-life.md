# 专题 10：生态进化与人工生命（Auto-Evo、进化算法、GPU 生命）

> 专题定位：回答“《新世界盒》的数百种生物、生态演替与演化该怎么落地——哪些用预设物种+行为参数变异，哪些用真实进化，CPU/GPU 怎么分工，如何保证可复现”——以 23-thrive 的 Miche Auto-Evo、24-alien 的 GPU 开放式演化、01-ashfolk/04-songs-of-foss/02-gaia-maker 的演替与承载力、26-worldengine/05-stella-dei/22-sands-of-rust/21-sandspiel 的气候与 GPU 元胞为骨架，给出可执行路线 | 核心相关项目：23-thrive、24-alien、05-stella-dei、01-ashfolk、04-songs-of-foss、26-worldengine、22-sands-of-rust、21-sandspiel、02-gaia-maker、16-veloren、27-neighborly、07-keeperrl（旁证：03-worlds、20-powder-toy、12-mindustry、17-project-alice、14-space-station-14、06-rim-rs、36-df-structures、37-procgen-links、w01-gleba-itch、25-fantasy-map-generator、28-cultivation-world-sim） | 置信度：高（核心机制源码级核验；对《新世界盒》的落点为综合推断，已逐条标注）

## 一句话结论

自研采用“三层生态”：预设物种目录 + 可遗传表型参数变异撑起数百物种，月度演替场给承载力，只对离屏区域做年度/代际批处理的 Auto-Evo-lite（生态位树 + 能量预算 + 定向小预算突变）；随机一律按 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生，GPU 仅做视觉物理层。

## 执行摘要（≤600 字）

**共识**：项目群没有任何一个“实时逐个体完整演化”的成功样本；成熟做法全都把演化/生态推演与实时局内模拟**分成两本账**，用离线、低速、批量、可剪枝的近似求解器推进——23-thrive 的 Auto-Evo 是“生态位树（Miche）+ 选择压力 + 能量→人口 + 挂在压力上的定向小预算突变”，一次运行是 `GatheringInfo→Stepping→Ended` 的后台步骤状态机（`23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`）；02-gaia-maker 用“每格物种存量 n + 加权 `evolve_from` 演化表”以极低成本实现可解释的预设物种演化（`02-gaia-maker:src/planet/animal.rs:44-158`）；01-ashfolk/04-songs-of-foss/02-gaia-maker 则用“顶极群落哈希 + 月度弛豫 + 迟滞相变”处理演替，植被/承载力量级远低于个体 AI。

**最佳实践**：① 环境产能（NPP/承载力）是种群硬上限，能量守恒式人口 `pop = energy / individualCost`；② 变异是“压力定向策略 + 小预算（每物种约 20 候选、最多 3 层递归）+ 按压力栈剪枝”，不是盲搜；③ 物种形成要防爆炸：突变体默认“就地继承父种身份”，只有跨阶段/填新生态位才新建物种，或用谱系累计突变阈值（0.25）切新 `lineageId`；④ 局内击杀/繁殖/神力写入 `ExternalEffect`，下一轮 Auto-Evo 合并；⑤ 所有随机显式派生种子。

**最大分歧与裁决**：生态演化范式（G18：Miche 适应度 vs 24-alien 无适应度开放式 vs 植被功能型/群系弛豫）→ 采用“预设目录 + 演替场 + Auto-Evo-lite”的混合；CPU vs GPU（G05/G16）→ 生态权威状态留 CPU，GPU 只做视觉物理场；批处理 vs 每刻（G14/C23）→ 分层分频；确定性（Q4）→ 自研必须修掉 Thrive 的非确定点并用固定归约顺序。

**首要行动**：先定义 `SpeciesPrototype / SpeciesVariant / RegionEcology / NicheNode / ExternalEffect` 五个数据结构与确定性 RNG 规范，再做“年度/代际 Auto-Evo 批处理 Job + 承载力/演替慢层”，最后才考虑表型变异与（可选）GPU 物理层。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 23-thrive | Miche 生态位树、18 种选择压力、能量→人口、定向突变、后台 Auto-Evo、ExternalEffect 双账本 | 强（另有 DEEP_DIVE §0–§3） | `src/auto-evo/Miche.cs:213-309`；`src/auto-evo/steps/GenerateMiche.cs:43-73`；`src/auto-evo/simulation/MichePopulation.cs:399-447`；`src/auto-evo/steps/ModifyExistingSpecies.cs:82-117`；`src/auto-evo/AutoEvoRun.cs:336-379` | 最完整、最可解释的生态位+适应度 Auto-Evo 参考；但不保证确定性 |
| 24-alien | GPU 对象/细胞、基因组图、构造器/变异/元突变、12×16 神经网络、谱系阈值、CUDA Graph、RNG | 强（另有 DEEP_DIVE） | `source/Data/EngineConstants.h:7-29`；`source/Engine/Impl/Kernels/Genome.cuh:312-343`；`source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-175`；`source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599`；`source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-130` | 无适应度的开放式能量竞争；GPU 数据布局/分频/GC 教科书；随机不可复现 |
| 05-stella-dei | icosphere 网格、SoA 双缓冲、热传导/温室/Tetens/降水/风、植被 CO₂/O₂、兔子 FSM | 强（另有 DEEP_DIVE 摘要与源码） | `src/utils.zig:66-110`；`src/simulation/planet.zig:702-712`；`planet.zig:786-796`；`planet.zig:1402-1452`；`planet.zig:1454-1528` | 最小行星气候/生态耦合样本；并发写-写竞争与量纲事故是反例 |
| 01-ashfolk | 顶极群落 `climaxOf` 哈希、72 天恢复上限、CellSet 活跃集、演替预算、不做 GPU compute | 强 | `src/simulation/nature/succession.ts:25-34`；`succession.ts:72`；`succession.ts:185-193`；`docs/plan.md:685-694` | “顶极状态按格哈希重算、不存储”的零内存演替；数据表物种（catalog 非模块） |
| 04-songs-of-foss | 四类植被功能型、月度弛豫 0.005、群系有序表（最后匹配覆盖）、NPP/饮食广度/承载力、86,400 错峰月槽 | 强（另有 DEEP_DIVE 摘要） | `sote/game/ecology/plant-simulation.lua:38-60`；`sote/game/entities/world.lua:772-773`；`world.lua:137-148`；`world.lua:412-415`；`sote/game/raws/biomes-loader.lua:429-472`；`sote/game/economy/diet-breadth-model.lua:79-113` | 把植被→NPP→8 类觅食资源→省承载力连成一条链；运行期只做线性弛豫 |
| 26-worldengine | 9 阶段生成管线 + 100 子种子、Holdridge 7×8 生命带、分位阈值、河蚀/雨滴水文 | 强（另有 DEEP_DIVE 摘要） | `worldengine/generation.py:218-233`；`worldengine/simulations/biome.py:10-116`；`worldengine/biome.py:13-38` | 生成期一次性“科学化”群系/水文；无运行时模拟，可作离线生态底图生成器 |
| 22-sands-of-rust | 块元胞自动机、2×2 块、四相位步进网格、规则纹理、CPU 参考实现 | 中（原型、未运行） | `src/rules.rs:14-62`；`shaders/compute.frag:46-122` | GPU BCA 只适合视觉物理层；CPU/GPU 两份实现已漂移 |
| 21-sandspiel | 4B Cell、写戳+奇偶扫描、`Species::update` 分派、CPU CA + GPU 流体、PNG 存档 | 强 | `crate/src/lib.rs:28-36`；`crate/src/lib.rs:180-232`；`crate/src/species.rs:39-67` | 最小格内生命（Mite/Seed/Plant）与 GPU 风场的接口范式；随机用 `Math.random` 是反例 |
| 02-gaia-maker | 每格动物存量 Logistic、5×5 拥挤核、梯形适宜度、`evolve_from` 演化表、群系迟滞相变、碳循环 | 强 | `src/planet/animal.rs:44-120`；`animal.rs:120-158`；`src/planet/sim.rs:198-240`；`src/planet/biome.rs:194-265`；`assets/planet.params.ron:200-217` | “预设物种 + 加权演化 DAG”的最低成本真实演化；确定性薄弱 |
| 16-veloren | rtsim 离屏表、Loaded/Simulated 双模式、10 tick 错峰+累计 dt、`Architect` 32 tick 补员 | 强 | `rtsim/src/rule/npc_ai/mod.rs:97,129`；`rtsim/src/data/actor.rs:38-52`；`rtsim/src/rule/architect.rs:20-40` | 离屏生态/补员的 LOD 与错峰范式；补员是配额而非食物链 |
| 27-neighborly | `LifeEvent` 概率考虑式、带否决算术平均 ≥0.5 加权抽签、月步进 | 强 | `src/neighborly/systems.py:782-835`；`src/neighborly/life_event.py:223-270` | 宏观角色“事件即行为”的可迁移范式；无真实生态/食物链 |
| 07-keeperrl | 效用行为栈、TaskMap、村庄触发器、无食物链的薄生态（野怪上限刷新、加权移民） | 中（DEEP_DIVE 摘要） | `monster_ai.cpp:1224-1262`；`village_behaviour.cpp:73-256` | 生态很薄：仅“固定刷新+移民吸引”；可借鉴触发器+闸门治理 |
| 03-worlds | 格级聚合人口 `ExactPopulation`、承载力 `EstimatePopulationCapacity`、自适应更新跨度 5 年–16 万年、局部哈希 RNG | 强 | `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451`；`TerrainCell.cs:961-980`；`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300` | 聚合代理 + 自适应时间跨度 + 位置/日期哈希随机；可作宏观层样板 |
| 20-powder-toy | 双网格（612×384 像素 + 153×96 粗格）、RNG 入快照、快照差分、三阶段粒子 | 强 | `src/SimulationConfig.h:10-23`；`src/common/tpt-rand.cpp:10-24`；`src/simulation/SnapshotDelta.cpp:5-40` | 确定性粒子沙盒的“RNG 状态入档 + 差分撤销”范式 |
| 12-mindustry | 宏观回合 2 分钟结算扇区、流场后台 12ms 预算、服务端权威 | 强 | `core/src/mindustry/game/Universe.java:151-200`；`core/src/mindustry/ai/Pathfinder.java:78-95` | 宏观回合 + 微观实时分层；后台预算发布式结果 |
| 17-project-alice | SoA schema、固定顺序 tick、三套 checksum、hash(seed,key) 随机、预模拟 730 天 | 强 | `src/gamestate/system_state.cpp:5592-5627`；`src/economy/economy.cpp:1051-1070` | 确定性/无头回归/预模拟的地基样板 |
| 14-space-station-14 | 大气跨帧预算状态机（3ms/帧）、LINDA 顺序无关 | 强 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` | 大场扩散的“慢频+预算+游标”治理 |
| 06-rim-rs | 相机分频 LOD `update_rate`（视野内 1–5 tick，视野外 15 tick） | 强 | `crates/rimworld_sim/src/camera.rs:84-90` | 逻辑 LOD 与关注度分频的简洁实现 |
| 36-df-structures / 37-procgen-links | DF 的 16×16 块位域、ID 体系、历史事件模型；外部 Lotka–Volterra 扩散公式 | 中（二手/外部） | `37-procgen-links:reports/37-procgen-links/external/_extracted/50.md:140-152` | LV 扩散便于 GPU/网格实现，但参数难解释、易振荡 |
| w01-gleba-itch / 25-fantasy-map-generator | 地转风 + 12 采样/年气候；群系矩阵 | 中（闭源/外部自述） | `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:62-78` | 轻量季节气候链；不宜用纯纬度带替代风带 |

## 共识与最佳实践

> 以下条目统一按“机制名 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”书写。术语采用统一词：自动演化（AutoEvo）、适应度（Fitness）、生态位（Niche）、生态演替（Succession）、逻辑刻（tick）、模拟 LOD。

### 共识 1：演化是“离线近似求解器”，必须与实时局内模拟分账

- **机制**：23-thrive 把生态推演实现为步骤队列状态机：`GatheringInfo` 建树与收集物种 → `Stepping` 并发/串行混排推进 → `Ended` 由调用方显式 `ApplyAllResults`；局内死亡/繁殖写 `ExternalEffects`，下一轮运行前折算成整数人口修正（`23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`、`src/auto-evo/AutoEvoRun.cs:336-379`）。`ApplyResults` 最后一步 `DiscardGameplayPopulations()`，让表现账本下轮从模拟账本重新派生。
- **为什么**：实时个体模拟（位置、碰撞、玩家行为）与代际生态推演的目标函数不同：前者追求反馈与确定性，后者追求覆盖率、可解释性与数秒内完成。混在一起会导致每次击杀都触发全图重评，或演化结果与局内数值互相漂移。04-songs-of-foss 同理：环境只在生成期一次性求解，运行期只保留 `v += (ideal - v)*0.005` 的慢弛豫（`04-songs-of-foss:sote/game/entities/world.lua:412-415`）。
- **代价**：需要维护两套人口表示与合并规则；外部效果必须幂等且有上限；玩家可能观察到“账本与眼前实体数量不一致”，要用 UI 解释。
- **适用条件**：世界有“代际/区域”尺度变量，且玩家能看到大量非聚焦区域时（《新世界盒》正是如此）。

### 共识 2：生态位树（Miche）是“硬约束剪枝 + 相对分累计 + 叶能量分配”的可解释适应度模型

- **机制**：每个区域（Thrive 的 Patch）每代建一棵树，骨架为 `Root(1) → MetabolicStability(10) → GeneralAvoidPredation(1) → EnergyConsumption(0.4) → EnvironmentalTolerance(3) → Phosphate/Ammonia(0.03)`，再按该区域实际资源挂上 Glucose/Iron/H₂S/Radiation/Sunlight(≥0.25)/Temperature(>60 且非 LAWK) 分支，以及每猎物一个 `PredationEffectiveness(8.0)`、玩家内共生时一个 `Endosymbiosis(1.0)`（`23-thrive:src/auto-evo/steps/GenerateMiche.cs:43-73`、`src/auto-evo/AutoEvoGlobalCache.cs:48-109`）。插入时任一节点 `Score <= 0` 立即裁掉整条分支；否则按 `WeightedComparedScores` 把新种相对旧占用者的分差沿路径累加，累计 `> 0` 才替换叶占用者（`23-thrive:src/auto-evo/Miche.cs:213-309`、`src/auto-evo/selection_pressure/SelectionPressure.cs:50-73`）。
- **为什么**：它把“能活吗（硬门槛）”“比别人强吗（相对分）”“这块地能养多少（叶能量）”分开，既避免绝对适应度难标定，又能逐层向玩家解释“你为什么输了”。相对分形式见 §算法 10.1。
- **代价**：树结构、压力权重、突变策略目前硬编码在 C#（`AutoEvoGlobalCache`、`GenerateMiche`），加维度要改代码；`StrictNicheCompetition=true` 时每级得分平方，形成赢家通吃，对共享生态位物种偏严苛；压力公式多（18 个文件），调参成本高。
- **适用条件**：区域数中等（Thrive 是 Patch 级）、物种数在几十到几百；若要迁移到《新世界盒》，应把压力类型压到 5–8 种并数据化权重。

### 共识 3：人口 = 叶能量按适应度份额分配 ÷ 单个体成本，并用最小可存活种群判灭绝

- **机制**：`MichePopulation.SimulatePatchStep` 先按叶把 `availableEnergy` 按物种在该叶的路径得分占比分配，`newPopulation = (long)(energy / individualCost)`，其中 `individualCost = TotalConsumptionStationary + TotalMovement * Activity / MAX_SPECIES_ACTIVITY`；不在任何叶占位的非玩家物种清零；`newPopulation < AUTO_EVO_MINIMUM_VIABLE_POPULATION(5)` 清零（`23-thrive:src/auto-evo/simulation/MichePopulation.cs:399-447`、`simulation_parameters/Constants.cs:1576`）。叶能量来源：云 `Density*Amount*2400`、块 `pow(Amount,0.01)*Density*9e7`、环境光 `Ambient*20000`、温度 `Ambient*100`、捕食 `猎物人口*目标因子*0.1`（`Constants.cs:1603-1604`、`AutoEvoGlobalCache.cs`）。
- **为什么**：种群没有显式的出生率/死亡率参数，能量守恒自动给出“越贵越少、越适应越多”；灭绝阈值避免 1–4 只的“僵尸物种”长期占叶；`isOccupantSomewhere` 剪枝带来大幅加速（源码注释原话）。
- **代价**：人口对单个成本参数敏感；`StrictNicheCompetition` 平方后物种对共享生态位不稳定；Thrive 默认每代只跑 `StepsLeft=1`，多轮迭代需显式配置。
- **适用条件**：以“区域承载 + 能量预算”为纲的物种层；个体层无需按此公式结算。

### 共识 4：突变必须“压力定向 + 小预算 + 剪枝 + top/随机混合”，不是盲搜也不是梯度

- **机制**：`ModifyExistingSpecies` 对单区域四阶段：`Mutations`（每物种一步 + 收尾，沿压力树深度优先递归）→ `MutationFilter`（去重、洗牌、截断到 `TotalMutationsToTry=20`）→ `MutationTest`（插入可写 Miche）→ `FinalApply`（保留仍在叶中且人口 >5 的突变体；命名/着色只在确认保留后做）。预算 `BASE_MUTATION_POINTS(100) * AIMutationMultiplier`（普通 1.0），递归上限 `AUTO_EVO_MAX_MUTATION_RECURSIONS=3`，多细胞超过 `AUTO_EVO_CUTOFF_CELL_COUNT(25)` 个细胞直接跳过（`23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117`、`simulation_parameters/Constants.cs:1331,1637,1661`）。剪枝规则：新突变触犯原本满足的硬门槛 → `-1` 淘汰；填补原本不满足的门槛 → `+1` 保留；否则累加 `WeightedComparedScores`，`combined >= 0` 保留（DEEP_DIVE 对 `ModifyExistingSpecies.cs:361-400` 的逐行转写）。
- **为什么**：在几十个可突变维度上随机盲搜命中率极低；对全部性状求梯度又贵且忽略生态位饱和。把“变异策略挂在压力上”（如吃云压力附带给“加用该化合物的器官/改行为 ±150/升级化学感受器”）可把搜索集中到当前生态位相关维度。
- **代价**：策略库需要持续维护；`ChangeBehaviorScore` 0 MP 但不可重复以防刷点；新增压力必须同时写 `GenerateMiche` 分支与突变列表，漏写则“能打分但不会进化”。
- **适用条件**：有明确生态位/资源类型分层的物种演化；若物种只是装饰性变体，用“表型参数变异”即可。

### 共识 5：物种形成要防“物种爆炸”：就地继承 + 阈值切谱系

- **机制**：23-thrive 的 `RegisterNewSpecies` 把灭绝物种的最佳同阶段突变体**就地**作为原物种的变异结果（`AddMutationResultForSpecies`，保留原 Species 对象与 ID、`Generation+1`），跨阶段才 `AddNewSpecies(..., inheritingPopulation: true)`；其余突变体才作为分裂新种（DEEP_DIVE 对 `RegisterNewSpecies.cs:31-137` 的转写；`ModifyExistingSpecies` 的 `AddType = SplitDueToMutation / FillNiche`）。24-alien 不用物种概念，而是把累计突变超过 `newLineageThreshold=0.25`（按节点数归一）的谱系切成新 `lineageId`，且 `entityId/lineageId` 由设备原子计数器单调发放、GC 搬家不变（`24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599`、`source/Data/SimulationParameters.h:133`、`source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104`）。02-gaia-maker 更进一步：新物种必须命中 `evolve_from: [(parent, weight)]` 的加权表才会出现（`02-gaia-maker:src/planet/sim.rs:198-240`、`assets/animals/allosaurus.animal.ron:9`）。
- **为什么**：每个突变体都开新物种会让图鉴/存档/寻路缓存/UI 爆炸，且“物种”失去可辨识性。就地继承保留玩家认识的物种名，只在统计与颜色上体现“代”；谱系阈值把“微进化”累积成“大进化”的切点。
- **代价**：若就地突变过快，物种原型会漂移到玩家认不出；需要为“标志性特征”（体型/食性/颜色）设阈值触发新种。谱系阈值是启发式，不保证与表型距离一致。
- **适用条件**：所有需要长期演化的项目；“数百物种”目标下必须给物种总数设上限并支持灭绝后回收槽位或合并。

### 共识 6：物种目录与“可遗传表型参数变异”是满足“数百物种”的最低成本路线

- **机制**：02-gaia-maker 的动物是每格每体型三槽的“物种存量 `n∈0..1`”，物种本身是 RON 数据表（`evolve_from`、栖息地、存活温度区间、`settlement_effect`、`civ_prob` 等）；`animal.evo_exp += n`，累计 ≥`needed_evo_exp_to_evolve(100)` 清零并按 `base_evolution_prob(0.01) × animal_evolution/100` 概率从演化表抽后代，在自身及 Chebyshev 半径 1–2 内找承载力 >0 的格放 `n=1.0` 并写 `EventAnimalBorn` 报告（`02-gaia-maker:src/planet/animal.rs:120-158`、`assets/planet.params.ron:200-217`）。01-ashfolk 的内容目录把“植物种/建筑种类”明确写成“一行属性，不是一个模块”（`01-ashfolk:docs/plan.md:685-694`）。w01-gleba 同样以 define 数据文件承载世界定义。
- **为什么**：数百物种 × 每物种几十参数，用代码类实现成本高、Mod 难做；数据表 + 运行时实例 + 表格化演化规则（父子 DAG）即可在低成本下呈现“物种从海洋爬上岸、巨型动物只出现在高生物量区”的叙事。
- **代价**：演化是“预设路径上的随机跳转”，不是开放搜索；表内每个目标物种都需预先定义（美术/文案）；确定性依赖随机源是否显式种子化（02-gaia-maker `Sim.rng` 不入档，是反例）。
- **适用条件**：以内容规模与可读性为先、演化预算有限的游戏（与《新世界盒》“数百种生物+可点击查一生”的定位直接匹配）。

### 共识 7：植被演替用“慢变量 + 顶极/理想态 + 迟滞相变”，不要逐刻重建群落

- **机制**：三种代表实现：① 01-ashfolk 的 `climaxOf(world, cell)` 用与生成时相同的 `PLANTING_SLOTS[biome] + hashToUnit(col,row,salt)` 确定性地算出顶极群落（灌木列表 + 树列表），演替只需记 `disturbedDay`，超过 `LONGEST_RECOVERY_DAYS=72` 天视为恢复；每帧预算 `visitBudget += days*recovering.size*2*pace` 随机访问 `recovering` 的 `CellSet`（`01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193`）。② 04-songs-of-foss 四类植被功能型（草/灌木/针叶/阔叶）由水/养分/光/土层/温度分段乘子算 `ideal_*`，运行期定居省份每月 `v = v*(1-0.005) + ideal*0.005`（e 折约 200 个月 ≈16.7 年）（`04-songs-of-foss:sote/game/entities/world.lua:412-415`、`sote/game/ecology/plant-simulation.lua:38-60`）。③ 02-gaia-maker 群系相变：阈值（requirements）+ 优先级（取满足条件的最高优先级群系）+ 平均转移时间 `1/mean_transition_time` 的每周期概率；火/核爆格强制 `probability=1`（`02-gaia-maker:src/planet/biome.rs:194-265`）。
- **为什么**：演替是几十年到几百年的过程，每刻重算既浪费又抖动；把“目标态”参数化（哈希/理想值）后，状态可压缩到“当前覆盖 + 扰动年龄”，存档小、可复现、可解释。
- **代价**：顶极哈希依赖生成器与盐值，改生成器即改顶极（01-ashfolk 用生成指纹守卫）；月度弛豫对玩家神力的即时反馈慢，需要“立即刷新/过渡动画”层；迟滞相变参数（平均转移时间）不当会形成几百年不变的“僵尸群系”。
- **适用条件**：所有以植被/土壤/群系为底层的上帝模拟；频度取“月/季”或“每 tick 少量行”的帧预算分片。

### 共识 8：承载力（NPP）与食物网是连接环境与人口的“唯一货币”

- **机制**：04-songs-of-foss 用 Holdridge 式生物温度 `Te=(18*warmest-10*coldest)/(warmest-coldest+8)` 与 `temperature_weighting=1/(1+exp(-0.2*(Te-10)))`，由四类植被加权得初级生产 `primary = w*(0.5*grass+0.4*shrub+0.3*broadleaf+0.2*conifer)`、木材 `wood`、海洋产出 `marine=0.5*has_marsh+0.5*has_river+0.25*每海洋邻居`，再拆成 8 类觅食资源、写 `province.foragers_limit = net_pp`（`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-113`）；`foraging_efficiency(CC, foragers)` 在高于承载力时 `CC/foragers`，低于时 `2-exp(-0.7*(CC-foragers)/CC)`（同文件 `65-73`）。03-worlds 的 `EstimatePopulationCapacity` 把觅食/农耕/渔业贡献 × 存活率因子 × 可达性因子作为格承载（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451`）。02-gaia-maker 用 `biomass/animal_cap_max_biomass` 与温度/氧气梯形适宜度做 `calc_cap`（`02-gaia-maker:src/planet/animal.rs:212-260`）。
- **为什么**：捕食-被捕食若用逐对规则（Lotka–Volterra 的连续形式）在每个 4m 瓦片上跑，参数极难调、易振荡成“周期波”；改写为“区域 NPP → 植被/食草/食肉三层配额 → 物种按食性分配”的能量账本，稳定、可解释、与植被演替天然耦合。
- **代价**：食物链只有层级与食性掩码，没有“某物种专吃某物种”的细节；需要为“专性捕食/寄生”保留可选的配对压力（类似 Thrive 的 `PredationEffectiveness`）。
- **适用条件**：《新世界盒》默认生态；可在离屏“深度时间”模式加扩散 LV 场做观赏。

### 共识 9：随机必须显式派生种子；并发归约必须固定顺序

- **机制**：23-thrive 的 `WorldSeed.Derive(seed, Domain, ownerId)` 用 xxHash64 把 8 字节种子 + 4 字节域 + 8 字节 ownerId 派生为子种子；域分 `WorldEvents / NitrogenControl / AutoEvoModifySpecies / AutoEvoMigrateSpecies`，Modify/Migrate 按 patch.ID / species.ID 派生（`23-thrive:src/general/utils/WorldSeed.cs:33,46`，DEEP_DIVE §1.7）。03-worlds 用 `GetLocalRandomInt(date, queryOffset, maxValue)` 以 `(Seed+Longitude+offset, Seed+Latitude+offset, Seed+dateFactor+offset)` 喂 Perlin 置换表，与遍历顺序、存读档无关（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:961-980`）。反面：24-alien 用 128MiB 随机表 + `atomicAdd` 全局游标，消费顺序由线程调度决定（`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:130`、`resources/docs/evolution.md:50`）；21-sandspiel 的 `Cell::new` 调 `js_sys::Math::random()` 破坏固定种子（`21-sandspiel:crate/src/lib.rs:41-48`）；04-songs-of-foss 运行期混用 `love.math.random` 且存档不含 RNG 状态。Thrive 自己也留有 `CalculatePopulation` 未设种子的 TODO（`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`），默认构造器用 `new XoShiRo256starstar().Next64()` 选 `runSeed`（`AutoEvoRun.cs:53-60`）。
- **为什么**：回放、存档一致、多端、调试与平衡实验都要求同种子同结果；线程调度/原子计数器/全局随机都无法满足。
- **代价**：派生哈希每次都算（廉价）；需要为每个随机用途登记唯一 `purpose` 枚举，防止“加一行随机调用改变后续全部结果”（25-fantasy-map-generator 全局替换 `Math.random` 的教训）。
- **适用条件**：自研必须从 P0 执行；GPU 内核同理，用 `hash(seed, tick, entityId, counter)` 代替原子游标。

### 共识 10：LOD、分频、错峰是让“成千上万物种/个体”活下来的唯一手段

- **机制**：16-veloren 离屏 NPC 按 `(actor.seed + tick) % 10` 错峰、累计 10 tick 的 dt 后并行思考，`Architect` 每 32 tick 补员（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,129`、`rtsim/src/rule/architect.rs:20-40`）；06-rim-rs 的 `update_rate` 视野内 1–5 tick、视野外 15 tick（`06-rim-rs:crates/rimworld_sim/src/camera.rs:84-90`）；04-songs-of-foss 把省份按经度登记到 86,400 个 tick 槽，每 tick 只结算当前槽（`04-songs-of-foss:sote/game/entities/world.lua:137-148`，`ticks_per_hour=120, ticks_per_month=86400` 见 `772-773`）；03-worlds 用 `CalculateNextUpdateDate` 把格级人口的更新跨度拉到 5 年～约 16 万年自适应（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2300`）；23-thrive Auto-Evo 单步目标 5–20ms，单步 >0.4s 告警，`FullSpeed` 并发上限 1000 步（`23-thrive:src/auto-evo/AutoEvoRun.cs:673`，`AutoEvoRun.cs:566-577`）；24-alien 以 `timestep %3 / %6 / %10 / %100` 分相（`source/Data/EngineConstants.h:7-29`）。
- **为什么**：生态/人口/演化各变量的时间尺度相差 3–6 个数量级（tick ↔ 年 ↔ 千年），等频更新必然浪费；错峰避免同刻尖峰。
- **代价**：跳帧更新必须配“累计 dt/离散概率”或“按相位推进整步”，否则会改变行为速率（16-veloren 用 `last_ticks` 累计，`npc_ai/mod.rs:106-150`）；错峰用运行期 `rand()%N` 会破坏确定性。
- **适用条件**：所有系统；建议自研在 P0 就有一张“频率表”（见 §算法 10.10）。

### 共识 11：地图衍生场（风/温/水/生态）优先“生成期求解 + 粗格/双层”，运行期只采样与弛豫

- **机制**：04-songs-of-foss 用 256×256 粗格（tile 数 1/15）跑气候，tile 双线性插值 + 4.3℃/km 递减，运行期气候/水文/侵蚀不重算（DEEP_DIVE 摘要；`04-songs-of-foss:sote/game/climate/utils.lua:124-196` 见报告）。26-worldengine 9 阶段管线 + 100 个冻结子种子（`26-worldengine:worldengine/generation.py:218-233`），Holdridge 7 温度带 × 8 湿度级嵌套分类 39 个陆地群系（`worldengine/simulations/biome.py:10-116`）。20-powder-toy 双网格 `CELL=4`、`CELLS=153×96`、`RES=612×384`（`20-powder-toy:src/SimulationConfig.h:10-23`）。05-stella-dei 用 icosphere + SoA 对齐 + 双缓冲每步 `swap`（`05-stella-dei:src/utils.zig:66-110`、`src/simulation/planet.zig:1454-1528`）。
- **为什么**：精细气候/水文求解在生成期只跑一次，可以承受 100 轮扩散；运行期每 tick 跑必然卡。（04 的基岩缓冲 100 轮全图扩散也是“生成期可承受、运行期不可”的例子。）
- **代价**：运行期不能响应玩家改地形→气候的全局变化（04 选择放弃；01-ashfolk 用 0.7s 静默去抖重跑水文折中）；世界生成时间增长。
- **适用条件**：离线/半离线世界生成；若玩家神力能大范围改地形，需“局部重算 + 区域缓存 + 版本号失效”。

### 共识 12：数据驱动 + 稳定 ID + 无头基准，是演化系统可维护的底线

- **机制**：23-thrive 的 JSON 注册表 + `IArchivable` 版本化存档 + 实体引用重映射 + 双测试栈与游戏内基准；24-alien 三层数据模型 Desc/TO/GPU 运行时，外部工具/存档只碰 `*Desc`，`Object::id` 由设备原子计数器发、GC 搬移不改（`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104`）；GAIA-maker 物种/群系/参数全在 RON 并由 `SimParams` 强类型加载（`02-gaia-maker:assets/planet.params.ron:200-217`）。反面：06-rim-rs 把 `DefId` 序列化为表下标、`serde(default)` 当迁移（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10` 等，见 SUMMARY）；02-gaia-maker RON 冗余项被 serde 静默忽略；24-alien README 写 15 种细胞类型而枚举 `CellType_Count` 为 14（`24-alien:README.md:50`、`source/Data/CellTypeConstants.h:46-63`）。
- **为什么**：演化的物种/变体/基因是最容易膨胀且跨版本引用的数据；没有稳定 ID 与版本迁移，一次内容更新就坏档。
- **代价**：前期样板代码（存档分区、ID 表、加载校验）多；每加字段要写迁移。
- **适用条件**：自研 P0 即做；Mod 生态越开放越必要。

## 分歧、冲突与裁决建议

> 本节逐条回应 `synthesis/CONFLICT_PRESCAN.md` 中与本专题相关的预扫描议题（G18、G05/G16、G14/C23、G10、Q4、Q12、术语缺口“24-alien 15 vs 14 cell types”），并补充 3 组新发现的分歧。每条：正方最强论据 + 反方最强论据 + 适用边界 + 裁决建议 + 核验状态。

### 冲突 1（预扫描 G18）：物种演化用“显式适应度 + 生态位树 + 定向突变”，还是“无适应度的能量/空间竞争”，还是“植被功能型 + 群系弛豫”？

- **正方 A（23-thrive：Auto-Evo + Miche 适应度）**：每区域一棵压力树，硬约束（代谢稳定、耐受、能量收支）、资源叶、捕食叶均可打分；相对分 + 能量分配把“为什么输/赢”逐层暴露给玩家（`23-thrive:src/auto-evo/Miche.cs:213-309`、`src/auto-evo/simulation/MichePopulation.cs:399-447`），且选择压力自带定向突变策略，每代 20 候选即可推进演化（`src/auto-evo/steps/ModifyExistingSpecies.cs:30`）；编辑器预测复用同一套代码。代价是压力/策略/权重硬编码、非确定（见冲突 5）、树结构对“每格一个生态区”的上帝模拟偏重。
- **正方 B（24-alien：无适应度，纯能量+空间+捕食的开放式演化）**：没有目标函数，选择由能量收支（usable/raw/reserved/Depot 四账）、死亡概率（`cellDeathProbability=0.001`、`minCellEnergy=50`、`normalCellEnergy=100`）、捕食（颜色食物链矩阵）、辐射与构造失败隐式完成（`24-alien:source/Data/SimulationParameters.h:121-123`、`source/Engine/Impl/Kernels/AttackerProcessor.cuh:105-108`、`source/Engine/Impl/Kernels/Entities.cuh:567-568`）；基因组图 + 构造器能造出任意身体，神经网 12×16 int8 权重仅约 300B/细胞（`source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-175`），表达力与涌现性最强。代价：百万对象级 GPU 全内核（每 tick 至少 3 次同步）、结果不可复现、没有“适应度”可供 UI 解释与关卡调参；官方文档也承认两次运行结果可不同（`resources/docs/evolution.md:50`）。
- **正方 C（01-ashfolk / 04-songs-of-foss / 02-gaia-maker：环境优先）**：植被顶极哈希 + 72 天恢复预算几乎零内存（`01-ashfolk:succession.ts:72,185-193`）；四类植被功能型 + 月度 0.005 弛豫 + NPP/承载力把生态压成 O(1) 采样（`04-songs-of-foss:world.lua:412-415`、`diet-breadth-model.lua:79-113`）；群系迟滞相变 + 每格物种存量 Logistic + `evolve_from` 加权表，成本最低且结果可读（`02-gaia-maker:animal.rs:44-158`、`biome.rs:194-265`）。
- **适用边界**：G18 预扫描已指出——上帝模拟首版 = 群系表 + 植被演替，物种演化需求出现时用 Thrive 式“环境产能→硬约束→竞争→能量/成本→灭绝阈值”+ 定向小预算突变；不做 ALIEN 级 GPU 神经演化。
- **裁决建议（已核验，维持并细化）**：采用**三层混合**：底层“植被功能型 + 顶极/迟滞演替 + NPP 承载力”（C）；中层“预设物种目录 + 加权 `evolve_from` DAG + 表型参数变异”（C 的 gaia-maker 版本，覆盖 90% 的“数百物种”）；上层“Auto-Evo-lite”（A 的裁剪版：5–8 个压力、区域级、年度/代际批处理）。B 仅作为远期“实验室模式/深度时间沙盒”，不进权威存档。**不选**“纯 LV 连续方程”作为运行期生态（见冲突 6）。
- **核验**：已源码核验（23-thrive、24-alien、01-ashfolk、04-songs-of-foss、02-gaia-maker）。

### 冲突 2（预扫描 G05/G16）：生态/生命状态放 CPU，还是放 GPU 并行内核？

- **正方（GPU：24-alien、22-sands-of-rust、21-sandspiel 流体层）**：24-alien 用指针数组 + 32B 对齐堆 + 每 tick 指针压缩 GC（堆 >50% 才整堆压实）、设备驻留 `Array` 头（容量/长度/基址在显存使 CUDA Graph 不必重捕获）、`CudaGraphConfig{timestepMod3, executeCellFunction, hasLayers, rigidityEnabled, numBlocks}` 缓存整步（`24-alien:source/Engine/Impl/SimulationKernelsService.cuh:14-24`），单机可跑 39K–261K 对象、文档称 500 步/秒；22-sands-of-rust 用 2×2 块 CA + 四相位步进网格消除写冲突（`22-sands-of-rust:src/rules.rs:14-62`、`shaders/compute.frag:46-122`）；21-sandspiel CPU CA + GPU 稳定流体，每格只交换 4 字节 `Wind`。
- **反方（CPU：01-ashfolk、04-songs-of-foss、20-powder-toy、23-thrive）**：生态权威状态需要可查询（玩家点开某物种/区域）、可存档、可回放、可单测；GPU 纹理/指针状态难序列化、难做确定性、难做条件分支。01-ashfolk 明确写下 “No GPU compute for reactions”（`01-ashfolk:docs/plan.md:685-694`）；20-powder-toy 用单线程固定顺序 + RNG 状态入快照实现可撤销/可回放（`20-powder-toy:src/common/tpt-rand.cpp:10-24`、`src/simulation/SnapshotDelta.cpp:5-40`）；24-alien 自身的每 tick 至少 3 次同步（图启动同步、`syncAndCheck`、GC 布尔量 D2H）与无法复现的 RNG 正是反方论据（DEEP_DIVE §4.3/§3.4）。
- **适用边界**：GPU 适合“百万级粒子/软体/流体/视觉物理”，状态可丢可重建、不需要逐对象存档；CPU 适合“数千–数万物种/区域 + 需要查询与回放”的权威生态。
- **裁决建议（已核验，维持）**：**CPU 为权威**，用 SoA + 活跃集 + 分频；GPU 仅做视觉物理层（沙/水/烟/热辉）与（可选）生成期/离线大场计算（粗格气候、侵蚀、扩散）。若未来上 GPU，必须：RNG 改 `hash(seed,tick,id)`；双缓冲/owner-computes 避免写-写竞争（05-stella-dei 的反例见 `05-stella-dei:src/simulation/planet.zig:786-796`）；GC/条件分支不入 Graph；导出只读副本给渲染。菌落/细胞级沙盒若要做“GPU 生命”，作为独立模式，不写入主存档的物种/历史账本。

### 冲突 3（预扫描 G14/C23）：演化/生态是“每 tick 全量”“慢频 + 帧预算 + 跨帧游标”还是“事件驱动/批处理”？

- **正方（每 tick 全量/固定顺序）**：23-thrive 实时 ECS 用固定 1/60 步（`WorldSimulation.cs` 双时钟），20-powder-toy 单线程固定顺序保证确定性可撤销；简单、可回放、无“迟到结算”问题。但生态变量若也每 tick 全量，代价按物种×格×压力爆炸。
- **正方（预算/分片/预算帧）**：14-space-station-14 大气 3ms/帧 + 跨帧状态机（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`）；12-mindustry 流场每场 12ms 后台预算；04-songs-of-foss 每帧 1/120s 上限 + 经度错峰槽（`04-songs-of-foss:sote/game/entities/world.lua:137-148`）；01-ashfolk 地表每 tick 32 行、演替用 `visitBudget` 随机配额；03-worlds 每帧 0.02s 预算 + 跳日期。
- **正方（代际批处理/事件驱动）**：23-thrive Auto-Evo 后台每步 5–20ms、`FullSpeed` 并发 ≤1000 步（`23-thrive:src/auto-evo/AutoEvoRun.cs:673`），不阻塞主线程；03-worlds 无事件跳日期；27-neighborly 月步进（`27-neighborly:src/neighborly/systems.py:782-835`）。
- **适用边界**：见预扫描 G14——所有可行方案都是“不全量”；单系统耗时随地图线性且不可拆时用预算 + 跨帧状态机；外部可干预的延迟工作收敛到时间轮命令队列。
- **裁决建议（已核验）**：**分层四档**：① 逻辑刻（10Hz 预设）跑在场实体/CA/火/水；② 慢层（每 N 刻/每日）跑植被弛豫、承载力刷新、群系相变，用“每 tick 仅处理一个分片/预算行”；③ 代际层（每年或每进入“纪元/编辑器”时）后台跑 Auto-Evo-lite 批处理，步骤粒度 5–20ms、可取消、进度条；④ 生成期/预模拟层跑气候/水文/生态 prewarm。**不要**把 Auto-Evo 放进每 tick 主循环，**也**不要做纯事件驱动（缺省没有事件时环境不演化会失真）。

### 冲突 4（预扫描 G10）：物种/种群用“聚合存量”还是“逐个体代理”还是“神经个体”？

- **正方（聚合存量）**：02-gaia-maker 每格每体型一个 `Option<Animal{id,n,evo_exp}>`（`02-gaia-maker:src/planet/animal.rs:44-120`）；03-worlds 的 `CellGroup` 人口 + `EstimatePopulationCapacity`；04-songs-of-foss 省承载力。成本低、可跑大世界、人口=能量公式直接可算。
- **正方（逐个体）**：01-ashfolk 的 `Person/Animal` 对象 + `IdentifierSource` 单调 ID；23-thrive 微生物 ECS 个体；玩家能点开“他的一生”必须有个体与事件史（27-neighborly 的 `LifeEvent` 模型）。代价是百万级不可行（02-gaia-maker 的被否方案 `per-tile-ecs-entities-and-individual-ai`；19-citybound 每车道 Actor 被否）。
- **正方（神经个体）**：24-alien 每细胞 12×16 小网络 + 构造器造身；表达力最高但不可复现、GPU 专属、AI 不可解释。
- **裁决建议（已核验 + 综合推断）**：**双层 LOD**：离屏/历史层用聚合存量（RegionEcologicalStock，带物种变体 ID、人口、能量预算、最近统计）；玩家视野内与“精英/英雄/被点选个体”用轻量个体代理（复用 16-veloren Loaded/Simulated 双模式：`16-veloren:rtsim/src/data/actor.rs:38-52`），其出生/死亡/食性/迁徙写回聚合层与事件史；神经控制器不进主线，仅作可选“神赐物种”实验。**关键补充**：聚合层必须记“事件采样 + 精英个体指针”，否则玩家“点开查一生”落空——这是 02/03 类聚合项目与《新世界盒》卖点的最大缺口。

### 冲突 5（预扫描 Q4）：Auto-Evo 要不要保证确定性？

- **正方（接受非确定，换实现简单）**：23-thrive 源码明言“显式种子只决定突变与迁移的随机流，不保证整个 Auto-Evo 结果确定”（`23-thrive:src/auto-evo/AutoEvoRun.cs:57-60`）；`CalculatePopulation` 直接 `new XoShiRo256starstar()`（`src/auto-evo/steps/CalculatePopulation.cs:67-69`）；`FullSpeed` 并发完成顺序影响归约；24-alien 的 `atomicAdd` RNG 更彻底。生态是统计过程，单次差异无妨。
- **反方（必须确定）**：自研要存档/回放/无头回归/多人（若做）；`SaveLoadTest`、`determinism_tests`（17-project-alice 双实例逐 tick checksum；13-widelands MD5 同步流）证明确定性可工程化；Thrive 自己测试里也需可复现的用例；非确定的 Auto-Evo 使“改一个压力权重看差异”的调参不可信。
- **适用边界**：纯单人、无回放、无 Mod 兼容诉求时可放宽；《新世界盒》明确要确定性/存档兼容，属于反方。
- **裁决建议（已核验 Q4 并给方案）**：**自研 Auto-Evo-lite 必须确定**：① 只用 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step)` 无状态随机；② 所有 `ConcurrentDictionary`/并行结果按 `(speciesId, variantId)` 排序后归约；③ 每个区域独立缓存与独立子种子；④ 测试用“固定种子 → 跑 100 代 → 状态哈希/金样”。Thrive 的非确定点列为“不要照抄”。

### 冲突 6（新发现）：用 Lotka–Volterra 连续方程做生态，还是用能量账本/存量模型？

- **正方（LV 扩散）**：37-procgen-links 收录的 davidar 实现用 4 行 GLSL 同时演化植被/食草/食肉：`dx=plant_growth-c.y`、`dy=reproduction*c.x-predation*c.z-1`、`dz=predation*c.y-1`、`c.xyz += 0.1*c.xyz*vec3(dx,dy,dz)`（`37-procgen-links:reports/37-procgen-links/external/_extracted/50.md:140-152`）；数学成熟、参数少、易并行、能产生螺旋波。
- **反方（能量账本/存量模型）**：LV 参数（增长率、捕食率）与游戏实体（哪只动物吃哪只、体型/饥饿/季节）脱节；显式欧拉在 `dt*c*...` 下步长稍大就振荡/负值；无法表达“某物种灭绝后被另一物种填空生态位”“突变出新的食性”；Thrive 的 Agent Note 明确否掉固定系数 LV 作为主模型（`reports/23-thrive/notes/implemented/feature/2026-12-17-miche-niche-auto-evo.md`）。02-gaia-maker 用 `dn = growth*ratio*(1-ratio)` 的 Logistic + 5×5 拥挤核 + 适宜度，更稳定可解释（`02-gaia-maker:src/planet/animal.rs:58-73`）。
- **裁决建议**：运行期主生态用**能量账本 + 存量 Logistic/承载力份额**；LV 扩散只用于“深度时间/可视化模式”或作为粗格“生物量场”的装饰层；若用，必须半隐式/钳制 `c>=0`、dt 固定小步、并只作用于景观场不作用于物种人口。

### 冲突 7（新发现 + 术语缺口）：物种是“预设数据表的演化 DAG”还是“真实基因组/器官图”？

- **正方（预设 DAG）**：02-gaia-maker `evolve_from` 权重表 + 概率跳转（`src/planet/sim.rs:198-240`），内容可写、可平衡、可画图鉴、成本低，且与“数百物种”目标合拍。
- **正方（真实基因组）**：24-alien 的 `Genome→Gene→Node` 图 + 构造器 + 13 类变异 + 元突变，能真正涌现新形态（`24-alien:source/Engine/Impl/Kernels/Genome.cuh:312-343`、`MutationProcessor.cuh:2576-2599`）；23-thrive 的细胞器/器官放置与定向突变也能“从单细胞到多细胞”。但需要基因组清理（可达性/去环/分离基因上限）、构造器、神经网等一系列重工程，且极易失衡。
- **裁决建议**：**预设目录为主，缩略基因组为辅**：每个物种带 `GenomeLite`（见 §算法 10.10：8–12 个连续性状 + 16 位离散器官/特性位）与“演化 DAG”；Auto-Evo 只允许在该物种的“可变异带”内改动有限基因位（速度/体型/食性宽度/耐温/攻击/伪装/繁殖阈值等），达到阈值后以“亚种/变体”身份出现（新 `VariantId`，沿用父 `SpeciesId`），只有跨食性/跨栖息地等大变化才写入新 `SpeciesId`。这既满足“真实进化”的可信外观与可玩的变异，又避免完整器官图/神经网的工程量与平衡风险。
- **术语缺口澄清（已核验）**：`24-alien` 的 README 写 “15 cell types”（`README.md:50`），但源码枚举 `CellType_Count` 为 14（含 `CellType_Base` 与 `CellType_Void`，实际功能类型 12 种：Depot/Sensor/Generator/Attacker/Injector/Muscle/Defender/Reconnector/Detonator/Digestor/Memory/Communicator；`source/Data/CellTypeConstants.h:46-63`）。引用时以代码为准，写“12 种功能细胞类型（枚举 14 项含 Base/Void）”。

## 算法与数据结构速查

> 以下伪代码与公式均可直接转写为 Rust/C#；标注来源项目；数值单位与稳定性注意点写在每段之后。`[综合推断]` 表示本专题面向《新世界盒》的改写建议。

### 10.1 生态位树插入与相对分（23-thrive：`Miche.InsertSpecies` / `WeightedComparedScores`）

```
// 来源：23-thrive:src/auto-evo/Miche.cs:213-309, SelectionPressure.cs:50-73
func WeightedComparedScores(newScore, oldScore, weight):
    if newScore <= 0: return -1            // 硬失败：整条路径剪掉
    if oldScore == 0: return weight        // 旧占用者不存在/0 分 → 新种直接赢
    if newScore > oldScore: return  newScore / oldScore * weight
    if oldScore > newScore: return -(oldScore / newScore) * weight
    return 0

func InsertSpecies(node, species, scoresSoFar, dry):
    if node.readonly && !dry: throw                    // 只读树只允许 dry 试探
    my = node.pressure.Score(species, patch, cache)
    if my <= 0: return false                           // 任一祖先硬门槛失败即剪枝
    if node.isLeaf() && node.occupant == null:
        if !dry: node.occupant = species
        return true
    newScores = copy(scoresSoFar or {})                // 每层是新草稿，不污染父层
    for cur in node.subtreeOccupants():
        added = WeightedComparedScores(my, node.pressure.Score(cur), node.pressure.weight)
        newScores[cur] = (scoresSoFar?[cur] ?? 0) + added
    if node.isLeaf():
        if newScores[node.occupant] > 0:
            if !dry: node.occupant = species
            return true
        return false
    inserted = false
    for child in node.children:
        if InsertSpecies(child, species, newScores, dry):
            inserted = true
            if dry: return true
    return inserted
```

- 复杂度：一次插入 O(树节点数 × 占用者数)；Thrive 每 Patch 树约 15–40 节点。`dry=true` 用于并发 `MigrateSpecies` 的“能否迁入”试探（只读树）。
- 坑：`Miche.GetHashCode` 把可变 `Occupant` 算进去（`Miche.cs:370` 有 TODO），不能把 Miche 当字典键长期缓存；`newScores` 找不到占用者分数时源码仅打印错误并继续（`Miche.cs:283-291`）。
- 稳定性：`new/old` 比值在 `old` 接近 0 时会放大，源码以 `oldScore==0 → weight` 兜底；自研建议再加 `max(old, 1e-3)` 下限并把权重限制在 [0.01, 10]。

### 10.2 叶能量分配与人口（23-thrive：`MichePopulation`）

```
// 来源：23-thrive:src/auto-evo/simulation/MichePopulation.cs:289-447
for leaf in miches[patch].leaves:
    // 1) 路径得分：沿 根→叶，累加 rawScore/occupantScore * weight
    total = 0
    for node in path(root, leaf):
        raw = node.pressure.Score(species, patch, cache)
        occ = node.pressure.Score(leaf.occupant, patch, cache)
        if raw <= 0: pathScore = 0; break
        s = (occ <= 0) ? 2 * node.pressure.weight
                       : (raw / occ) * node.pressure.weight
        if config.StrictNicheCompetition: s *= s      // 赢家通吃（默认 true）
        total += s
    score[species] += total
    // 2) 按叶内得分占比分能量
    energy = leaf.pressure.GetEnergy(patch, cache)   // 云: Density*Amount*2400; 块: pow(Amount,0.01)*Density*9e7
    for s in leaf.species: energyOf[s] += energy * (score[s] / sumScore)

for species in patch.species:
    cost = be.TotalConsumptionStationary + be.TotalMovement * activity / MAX_ACTIVITY(400)
    pop  = floor(energyOf[species] / cost)
    if !isOccupantSomewhere(species) && !species.player: pop = 0
    if pop < AUTO_EVO_MINIMUM_VIABLE_POPULATION(5):       pop = 0
```

- 单位：能量为抽象“能量点”，`2400` / `9e7` 是平衡常数；成本为每周期消耗。`StrictNicheCompetition` 平方会放大优势，可能造成生态位单一化，自研建议默认关闭或只对“资源叶”启用。
- 稳定性：`cost` 不可为 0（`total_consumption` 下限钳制）；`pop` 用 `i64` 后截断到区域上限。

### 10.3 定向突变递归、剪枝与排序（23-thrive：`ModifyExistingSpecies`）

```
// 来源：23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:361-434, 486-669；DEEP_DIVE §3.2-§3.3
func GenerateMutations(base, node, depth, pressureStack):
    pressureStack.push(node.pressure)
    variants = {base(MP=100 * AIMutationMultiplier)}
    for strategy in shuffle(node.pressure.mutations):
        repeat up to 3 times if strategy.repeatable:
            produced = []
            for v in variants:
                if node.pressure.isThreshold && node.pressure.Score(v) >= 1: continue
                for m in strategy.MutationsOf(v, v.mp, rng, biome, cache):
                    if PruneMutations(m, base, pressureStack) >= 0: produced.push(m)
            variants = topHalfRandomMix(produced ∪ variants, maxVariants)
            if no new: break
    if node.isLeaf():
        for m in top(variants, MutationsPerSpecies=5):
            mutationsToTry.push(m)     // AddType = occupant==base ? SplitDueToMutation : FillNiche
    else:
        for child in node.children: GenerateMutations(base, child, depth+1, pressureStack)
    pressureStack.pop()

func PruneMutations(cand, base, pressureStack):
    combined = 0
    for p in pressureStack:            // 当前节点 + 全部祖先
        n = p.Score(cand); o = cache.GetPressureScore(p, base)
        if n <= 0 && o > 0: return -1  // 破坏原有硬门槛 → 淘汰
        if n > 0 && o <= 0: return  1  // 填了新门槛 → 直接保留
        combined += WeightedComparedScores(n, o, p.weight)
    return combined >= 0 ? 0 : -1      // 不劣于父种即保留（含相等，保多样性）
```

- 预算：`BASE_MUTATION_POINTS=100 × AIMutationMultiplier`（Normal=1、Hard=1.5、Easy=0.9、VeryEasy=0.8）；`TotalMutationsToTry=20`；终选“top 5 + 随机补足”，既贪心又探索。
- 陷阱：递归深度沿压力栈增长（不是物种性状数）；`newSpecies` 只在实际插入并估算人口 >5 后才调用昂贵的 `OnEdited()` 与命名/着色，避免浪费。

### 10.4 预设物种存量 + 加权演化 DAG（02-gaia-maker）

```
// 来源：02-gaia-maker:src/planet/animal.rs:44-158；src/planet/sim.rs:198-240；assets/planet.params.ron:200-217
// 每格每体型 1 个槽：animal[size] = Option<Animal{ id, n∈[0,1], evo_exp }>
cap  = biomass_or_fertility * livability_trapezoid(temp_range, 5.0, T)
       * livability_trapezoid(oxygen_range[size], 5.0, pO2) * settlement_effect
ratio = n / cap
n' = clamp(n + growth_speed * ratio * (1 - ratio), 0, 1)      // Logistic
if n' < animal_extinction_threshold(0.04): slot = None; return
if rng < clamp(0.7 * (0.6*n' - congestion_5x5), 0, 1):         // 分裂
    在原格与 8 邻域里挑承载力>阈值的目标，原格 n/=2、目标格复制
evo_exp += n'
if evo_exp >= needed_evo_exp_to_evolve(100):
    evo_exp = 0
    if rng < base_evolution_prob(0.01) * animal_evolution/100:
        child = evolve_to[id].sample_weighted(rng)             // evolve_from: [(parent, weight)] 反向索引
        在自身 + Chebyshev 半径 1..2 找 cap>0 的格放 Animal{child, n=1.0, evo_exp=0}，写 EventAnimalBorn
        return
    else if rng < civ_prob(...): 若格无文明则 civilize_animal(...)
```

- 复杂度：每格每周期 O(物种槽 × 3)；与个体数无关。`evolve_to` 在 `AnimalEvolutionTable::new` 里一次性由所有动物的 `evolve_from` 反向构建 `WeightedIndex`，不可运行时热修改。
- 注意：这是“预设路径上的随机跳转”，不是开放进化；`Sim.rng` 不入档（见避坑 9），自研必须改为派生种子。

### 10.5 Lotka–Volterra 扩散（仅作参考/可选深度时间模式）

```
// 来源：37-procgen-links:external/_extracted/50.md:140-152（davidar GLSL 片元着色器）
// c.x=植被, c.y=食草, c.z=食肉；dt=0.1（固定小步）
dx = plant_growth - c.y
dy = reproduction * c.x - predation * c.z - 1.0
dz = predation * c.y - 1.0
c.xyz += dt * c.xyz * vec3(dx, dy, dz)      // 显式欧拉、乘性更新
c.xyz = max(c.xyz, 0.0)                     // 建议补：钳制非负
```

- 稳定性：显式欧拉对乘性项要求 `dt * |dx| < 1`，否则振荡/发散；必须 `clamp(c, 0, cap)` 并考虑半隐式（`c' = c * exp(dt*dx)`）。
- 适用：粗格“生物量场”的可视化/深度时间装饰；**不建议**作为物种人口与可玩生态的权威模型（无法解释、与实体/事件脱节）。

### 10.6 基因组、神经控制器与谱系阈值（24-alien）

```
// 来源：24-alien:source/Engine/Impl/Kernels/Genome.cuh:312-343；NeuronProcessor.cuh:143-175；MutationProcessor.cuh:2576-2599
struct Node { f32 referenceAngle; int color; bool restartConstruction;
              NeuralNetGenome neuralNetwork;      // 192 个 int8 权重 + 12 偏置 + 12 激活函数 + 6 连接权重
              CellType cellType; CellTypeDataGenome cellTypeData;
              bool constructorAvailable; ConstructorGenome constructor; }
struct Gene { Char64 name; ConstructorShape shape; f32 stiffness; f32 connectionDistance;
              bool homogeneousCellType; int numNodes; Node* nodes; u32 transitiveNumCells; }

// 每 6 tick（TIMESTEPS_PER_CELL_FUNCTION）：
inputs[0..7]  = Σ_j neighborSignal[connIdx][i] * connectionWeights[connIdx]   // 8 路邻接信号
inputs[8..11] = ownMemory[0..3]
inputs[12..15]= telemetry[0..3]
outputs[0..7] = f(inputs)                       // 10 标准神经元输入 + 4 记忆 + 4 遥测 → 8 信号 + 4 记忆
// 谱系切分（每次突变后，lane 0 全 block 归约）：
delta = accumulatedMutations / max(1, numNodes)
creature.accumulatedMutationsInLineage += delta
if creature.accumulatedMutationsInLineage > newLineageThreshold(0.25):
    creature.lineageId = atomicAdd(lineageId); creature.accumulatedMutationsInLineage = 0
```

- 关键参数：`NEURAL_NET_INPUTS=16`、`NEURAL_NET_OUTPUTS=12`、`TIMESTEPS_PER_CELL_FUNCTION=6`、`CELL_UPDATE_INTERVAL=100`、`MAX_LAYERS=20`、`MAX_SOURCES=40`（`source/Data/EngineConstants.h:7-29`）；`minCellEnergy=50`、`normalCellEnergy=100`、`cellDeathProbability=0.001`（`source/Data/SimulationParameters.h:121-123`）。
- 迁移建议：`[综合推断]` 自研若做“小神经控制器”，只给固定 8 输入 × 8 输出、int8 权重、每 6 逻辑刻算一次，并把权重作为 `GenomeLite` 的可遗传片段；绝不让它进存档热路径的每 tick 主循环。

### 10.7 GPU 数据布局、分相与 GC（24-alien，迁移要点）

```
// 来源：24-alien:source/Engine/Impl/SimulationKernelsService.cuh:14-24；DEEP_DIVE §1/§4
GraphKey = (tick % 3, tick % 6 == 0, hasLayers, rigidityEnabled, numBlocks)
if graphCache[GraphKey] 不存在: cudaStreamBeginCapture → 按固定顺序发射内核 → EndCapture → Instantiate
cudaGraphLaunch(graphCache[GraphKey])
// 每 tick：指针数组原地压缩 [objects = [p0, p1, null, p3...] → 去掉 null]（O(N)）
// 堆占用率 > 50% 才整堆压缩并重写所有指针（O(N+E)，排除 CUDA Graph）
// 空间索引：ObjectGrid（哈希桶+40B 镜像，链长上限 10）+ OccupancyGrid（8×8 位瓦片/32×32 粗块）
// 随机：hash(seed, timestep, entityId, purpose)  ← 自研替代 atomicAdd 表
```

- 每 tick 同步墙：图启动同步 + `syncAndCheck` + GC 布尔量 D2H ≥3 次；主机回读能批量化到每 10 tick 最好（ALIEN 容量检查/统计已如此）。
- 对自研：对象稳定 ID 用 `(index: u32, generation: u16)` 值句柄代替裸指针 + 堆压实，省去“重写所有指针”的复杂度；空间索引用“格桶 + 位图粗筛”，避免万能网格。

### 10.8 顶极演替、承载力与 NPP（01-ashfolk / 04-songs-of-foss / 03-worlds）

```
// 01-ashfolk: src/simulation/nature/succession.ts:72,185-193
climax(cell) = PLANTING_SLOTS[biome] 经 hashToUnit(col, row, salt) 采样的 (shrubs[], trees[])
age = (day - disturbedDay[cell]) * ground.regrowth
if age > LONGEST_RECOVERY_DAYS(72): recovered = true
else: 按“先灌木后树”，检查 scorch 阈值(灌木 0.55 / 树 0.25)与种子来源(4 格内 8 天前活苗 0.25 否则 0.05) 逐步补齐
每 tick 预算：visitBudget += days * recovering.size() * 2 * pace → 随机抽 recovering 格处理

// 04-songs-of-foss: sote/game/economy/diet-breadth-model.lua:79-113
Te = (18*warmest - 10*coldest) / (warmest - coldest + 8)            // ≈ Holdridge 生物温度
w  = 1 / (1 + exp(-0.2*(Te - 10)))
PP = w * (0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)     // 初级生产
wood = w * (0.3*conifer + 0.2*broadleaf + 0.1*shrub)
marine = 0.5*has_marsh + 0.5*has_river + 0.25*count_ocean_neighbors
// 8 类觅食资源（game/fruit/seeds/wood/shell/fish/fungi/...）按比例拆分；province.foragers_limit = net_pp
f(CC, foragers) = foragers > CC ? CC/foragers : 2 - exp(-0.7*(CC-foragers)/CC)

// 03-worlds: TerrainCell.cs:390-451
capacity = (foraging*PF*Area*foragingCap + farming*PFa*Area*farmingCap + fishing*PFi*Area*fishingCap)
           * clamp01((survivability - 0.25)/0.75) * (0.25 + 0.75*Accessibility)
```

- 单位：`Te` 为摄氏度；`PP` 为 0..1 的归一化产量；`CC` 与 `foragers` 同单位（人口当量）。`foraging_efficiency` 在低于承载力时最高接近 2，不要超过 2。
- 注意：04 的群系判定是**按顺序遍历、后匹配覆盖前匹配且无 break**（`recalculate-biomes.lua:18-109`，第一项 `rocky-wasteland` 会被后面覆盖 → 实际语义需以最后匹配为准；DEEP_DIVE 摘要已纠正 SUMMARY 的“第一匹配胜出”说法）。自研若要“第一匹配胜出”，必须显式 `break` 并写测试。

### 10.9 关键参数速查表（来自已核验源码）

| 参数 | 值 | 来源锚点 | 说明 |
|---|---:|---|---|
| `BASE_MUTATION_POINTS` | 100 | `23-thrive:simulation_parameters/Constants.cs:1331` | 每物种每代突变预算（×AIMutationMultiplier） |
| `AUTO_EVO_MINIMUM_VIABLE_POPULATION` | 5 | `Constants.cs:1576` | 低于此人口清零（灭绝） |
| `AUTO_EVO_MINIMUM_MOVE_POPULATION` | 50 | `Constants.cs:1580` | 低于此人口不尝试迁移 |
| `AUTO_EVO_COMPOUND_ENERGY_AMOUNT` | 2400 | `Constants.cs:1603` | 云叶能量系数 `Density*Amount*2400` |
| `AUTO_EVO_CHUNK_ENERGY_AMOUNT` | 9e7 | `Constants.cs:1604` | 块叶能量系数（配合 `Amount^0.01`） |
| `AUTO_EVO_CUTOFF_CELL_COUNT` | 25 | `Constants.cs:1637` | 多细胞超过 25 细胞不参与突变 |
| `AUTO_EVO_THRESHOLD_MICHE_MAX_SCORE` | 1 | `Constants.cs:1659` | 阈值压力满分线 |
| `AUTO_EVO_MAX_MUTATION_RECURSIONS` | 3 | `Constants.cs:1661` | 同一层压力重复迭代上限 |
| `TotalMutationsToTry` | 20 | `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30` | 每物种最终候选数 |
| FullSpeed 并发步骤上限 | 1000 | `23-thrive:src/auto-evo/AutoEvoRun.cs:673` | 加载/编辑器全速 |
| `TIMESTEPS_PER_CELL_FUNCTION` | 6 | `24-alien:source/Data/EngineConstants.h:21` | 细胞函数/神经/变异分频 |
| `CELL_UPDATE_INTERVAL` | 100 | `24-alien:source/Data/EngineConstants.h:28` | 细胞头更新分频 |
| `NEURAL_NET_INPUTS / OUTPUTS` | 16 / 12 | `24-alien:source/Data/EngineConstants.h:11-13` | 8 邻接 + 4 记忆 + 4 遥测 → 8 信号 + 4 记忆 |
| `newLineageThreshold` | 0.25 | `24-alien:source/Data/SimulationParameters.h:133` | 谱系累计突变阈值 |
| `cellDeathProbability` | 0.001 | `24-alien:source/Data/SimulationParameters.h:123` | 每细胞函数步死亡概率基准 |
| `base_evolution_prob` | 0.01 | `02-gaia-maker:assets/planet.params.ron:216` | 演化触发概率（×animal_evolution/100） |
| `needed_evo_exp_to_evolve` | 100 | `02-gaia-maker:assets/planet.params.ron:215` | 需累计的 `evo_exp` |
| `animal_extinction_threshold` | 0.04 | `02-gaia-maker:assets/planet.params.ron:200` | 存量低于此清槽 |
| `VEGETATION_GROWTH` | 0.005/月 | `04-songs-of-foss:sote/game/entities/world.lua:412-415` | 月度线性弛豫，e 折≈16.7 年 |
| `LONGEST_RECOVERY_DAYS` | 72 天 | `01-ashfolk:src/simulation/nature/succession.ts:31` | 演替恢复上限 |
| `ticks_per_hour / ticks_per_month` | 120 / 86,400 | `04-songs-of-foss:sote/game/entities/world.lua:772-773` | 120 刻/小时 → 86,400 刻/月 |
| 视野内/外 AI 更新间隔 | 1–5 / 15 tick | `06-rim-rs:crates/rimworld_sim/src/camera.rs:84-90` | 逻辑 LOD（`OFFSCREEN_UPDATE_RATE`） |
| 离屏 NPC AI 跳帧 | 10 tick | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97` | `(seed+tick)%10` 错峰 + 累计 dt |
| `ARCHITECT_TICK_SKIP` | 32 tick | `16-veloren:rtsim/src/rule/architect.rs:27` | 离屏补员频率 |
| 粗格/像素比 `CELL` | 4 | `20-powder-toy:src/SimulationConfig.h:10-23` | 153×96 粗格 / 612×384 像素 |
| 单事件概率阈值 | 0.5 | `27-neighborly:src/neighborly/systems.py:791` | LifeEvent 进入候选池的阈值 |

### 10.10 面向《新世界盒》的建议数据结构与频率表 `[综合推断]`

```rust
// 所有 ID 用字符串/稳定 u32；随机一律 hash(worldSeed, purpose, generation, regionId, speciesId, sub)
pub struct SpeciesPrototype {          // 数据表：数百种生物的原型（RON/TOML）
    pub id: SpeciesId, pub name_key: LocalKey, pub archetype: ArchetypeId, // 植物/食草/食肉/杂食/分解者/寄生...
    pub diet: DietMask,                // bit: 草/叶/果/种子/肉/鱼/腐/矿物（食性宽度）
    pub habitat: BiomeMask, pub temp_range: (i8, i8), pub body: BodyParams,
    pub behavior: BehaviorParams,      // 速度/警觉/群居/领地/繁殖阈值（与实体 AI 共用同一组上限）
    pub evolve_from: SmallVec<(SpeciesId, u16)>, // 加权演化 DAG（0 表示顶端）
    pub variant_bands: VariantBands,   // 允许变异的基因带及上下限
}
pub struct SpeciesVariant {            // 运行时“亚种/变体”（由 AutoEvo 或表型变异产生）
    pub id: VariantId, pub species: SpeciesId, pub lineage: LineageId,
    pub genome: GenomeLite,            // [i8; 12] 连续性状 + u16 离散特性位
    pub traits: SmallVec<TraitId>, pub generation: u32, pub extinct: bool,
}
pub struct RegionEcology {             // 每生态区（建议 32×32~64×64 瓦片或行政省）一份
    pub region: RegionId, pub biome_blend: [(BiomeId, u8); 4],
    pub npp: [f32; 4],                 // 草/灌木/针叶/阔叶 或 草/叶/果/水生 的生产
    pub carrying_capacity: f32,
    pub stocks: SmallVec<(VariantId, f32)>,   // 存量 n 或人口
    pub niche: Vec<NicheNode>,         // 生态位树（扁平数组 + Range 子节点，紧凑可序列化）
    pub last_generation: u32, pub dirty: bool,
}
pub struct NicheNode { pub pressure: PressureKind, pub weight: f32, pub children: Range<u16>,
                       pub occupant: Option<VariantId>, pub energy: f32 }
pub struct ExternalEffect { pub variant: VariantId, pub region: RegionId, pub coeff: f32,
                            pub constant: i32, pub reason: EffectReason } // 局内事件 → 下轮合并
pub struct EvolutionJob { pub stage: JobStage, pub cursor: (u16, u16), pub steps_left: u16, pub seed: u64 }
```

| 层 | 内容 | 建议频率（默认 10 逻辑刻/秒） | 预算/游标 | 参考 |
|---|---|---|---|---|
| 逻辑刻 | 实体移动/战斗、CA、火/水、在场生物 AI | 每刻（AI 可按 LOD 每 2–10 刻） | 主线程固定步长 | 23-thrive、06-rim-rs、01-ashfolk |
| 慢层 A | 植被弛豫、地表湿度/雪、承载力刷新 | 每 1 游戏日 / 每月（分片） | 每 tick ≤1ms 或 32 行/分片 | 04-songs-of-foss、01-ashfolk、03-worlds |
| 慢层 B | 群系相变、物种存量 Logistic、分裂/死亡 | 每季/每年 | 每 tick 预算 + 错峰 | 02-gaia-maker、16-veloren |
| 代际层 | Auto-Evo-lite（Miche 建树→突变→人口→物种形成） | 每 1–5 游戏年，或玩家进入“纪元/编辑器”/时间跳跃时 | 后台 Job，5–20ms/步，可取消，≤1000 步全速 | 23-thrive、17-project-alice（预模拟） |
| 生成期 | 气候/水文/土壤/群系 + 生态预热 | 开局一次 | 无实时预算（限时/可显示进度） | 04-songs-of-foss、26-worldengine、02-gaia-maker（150 周期预热） |
| 渲染帧 | 差分/插值/动画 | 可变（60fps） | 只读快照 | 23-thrive、01-ashfolk、20-powder-toy |

