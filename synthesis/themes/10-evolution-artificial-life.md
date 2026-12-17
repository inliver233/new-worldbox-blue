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

