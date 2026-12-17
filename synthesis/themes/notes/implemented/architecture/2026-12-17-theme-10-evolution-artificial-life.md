# Agent Note: 专题 10 推荐技术路线：三层生态（预设目录 + 演替场 + Auto-Evo-lite）与确定性随机

Status: implemented

## Problem

《新世界盒》承诺三件事同时成立：① “数百种生物”在数据驱动内容下可维护、可 Mod、可点开查图鉴；② 生态会随时间演替（火后恢复、群系变迁、物种扩散与灭绝）；③ 有“演化” —— 物种能随环境改变，而不是永远一张静态表。同时已锁定的工程约束是：Rust 引擎无关内核、确定性、存档版本迁移、可无头测试；地图目标 512²–2048²，逻辑刻约 10Hz。

直接照搬现有项目会撞上三堵墙：
- 23-thrive 的 Miche Auto-Evo 完整、可解释，但压力/权重/突变策略硬编码在 C#、树按“Patch（生态区）”建、默认不保证确定性（`23-thrive:src/auto-evo/AutoEvoRun.cs:53-60`、`25`），且需要器官/细胞器/内共生等完整微观模型；
- 24-alien 的 GPU 开放式演化表达力最强，但没有适应度函数、随机来自原子游标（`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:130`、`resources/docs/evolution.md:50`），状态难存档、难回放、每 tick 至少 3 次同步（DEEP_DIVE §4.3），不能作为权威生态；
- 01-ashfolk / 04-songs-of-foss / 02-gaia-maker 的演替与承载力便宜、可读，但前者基本是“植被恢复 + 固定植物种”，后者有“预设物种 + 加权演化 DAG”（`02-gaia-maker:src/planet/animal.rs:120-158`、`src/planet/sim.rs:198-240`）却没有可解释的竞争/灭绝原因，且随机/存档不完整。

需要一个既不重造 Thrive 全套、又能真正演化且可复现的方案。

## Decision

采用**三层生态模型**，全部随机走显式派生哈希，CPU 为权威、GPU 只做可选视觉物理层（详见 [主文](../../../10-evolution-artificial-life.md) 与 [附录](../../../10-evolution-artificial-life.appendix.md)）：

1. **预设物种目录（覆盖“数百种”）**：`SpeciesPrototype` 为 RON/TOML 数据表，含食性掩码、栖息地/温度带、体型/行为参数、`evolve_from` 加权 DAG、可变异带 `variant_bands`。内容作者定义“有哪些物种”，运行时由表驱动生成实体图鉴与行为参数；与 01-ashfolk “catalogs stay catalogs”（`01-ashfolk:docs/plan.md:685-694`）和 02-gaia-maker RON 动物表一致。
2. **环境产能与演替慢层（覆盖“生态演替”）**：生成期求粗格气候 + 4 类植被功能型 + 群系有序表（显式 break 的第一匹配，修正 04 的隐式最后匹配覆盖）+ 区域 NPP/承载力；运行期只做慢弛豫（月度 `v += (ideal - v)*0.005`，参考 `04-songs-of-foss:sote/game/entities/world.lua:412-415`）、顶极哈希恢复（参考 `01-ashfolk:src/simulation/nature/succession.ts:72,185-193`）或迟滞相变（阈值+优先级+平均转移时间，参考 `02-gaia-maker:src/planet/biome.rs:194-265`）。植被→NPP→8 类资源→`foragers_limit` 的链条与 `foraging_efficiency` 曲线直接照 04（`04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:65-113`）。
3. **Auto-Evo-lite 代际批处理（覆盖“真实演化”但受控）**：每个生态区每 1–5 游戏年（或进入纪元/编辑器）跑一次后台 Job：建 5–8 个压力的生态位树（硬约束剪枝 + `WeightedComparedScores` 相对分 + 叶能量按分占比分配 + `pop = energy / individualCost` + 灭绝阈值 5），参考 `23-thrive:src/auto-evo/Miche.cs:213-309`、`src/auto-evo/selection_pressure/SelectionPressure.cs:50-73`、`src/auto-evo/simulation/MichePopulation.cs:399-447`、`simulation_parameters/Constants.cs:1576,1603-1604`；突变用“压力定向策略 + 每物种 ≤20 候选 + 递归 ≤3 + 压力栈剪枝”（`23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117`），默认 **就地继承父 SpeciesId**、只产生 `VariantId` 变体；仅食性/栖息地/体型跨档或累计进化分超阈值才新建 `SpeciesId`（借鉴 Thrive `RegisterNewSpecies` 与 24-alien 谱系阈值 0.25，`24-alien:source/Engine/Impl/Kernels/MutationProcessor.cuh:2576-2599`）。
4. **双账本与外部效果**：局内击杀/繁殖/神力不直接改模拟账本，而写 `ExternalEffect{coeff=1, constant=±N, reason}`，下次 Auto-Evo 前按 `(variant, region)` 合并，应用后重建表现账本（`23-thrive:src/auto-evo/AutoEvoRun.cs:336-379`）。玩家物种有保护系数与不灭绝兜底。
5. **确定性随机与固定归约**：`hash(worldSeed, purpose, generation, regionId, speciesId, sub)`（xxHash64；参考 `23-thrive:src/general/utils/WorldSeed.cs:33,46` 与 `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:961-980`）；并行只读、结果按 `variantId` 排序归约；禁用 `thread_rng()`/`rand()`/`Math.random`（反例：`21-sandspiel:crate/src/lib.rs:41-48`、`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:130`）。Auto-Evo 的 `generation`、派生表版本、变体表与 ExternalEffect 队列入档，并做“金种子 100 代状态哈希”CI。
6. **粒度与 LOD（§C-03/D-02）**：按持久模拟状态分区 `Loaded/Settled/Periphery/Background` 分档（由逻辑规则从实体位置/聚落/活跃状态推导或随存档保存，回放/联机锁定同档位，**不得由渲染相机临时决定**；相机/视口只影响渲染 LOD 与插值）。`Background`（历史/聚合层）用聚合存量（`RegionEcology.stocks`，带 VariantId/人口/最近统计）；`Loaded`/`Settled` 及被点选/编队/英雄持久标记的精英个体用轻量个体对象（借鉴 16-veloren `Simulated/Loaded` 双模式，`16-veloren:rtsim/src/data/actor.rs:38-52`），出生/死亡/迁徙写回聚合层与事件史；个体 AI 频率 = 档位基础周期 × 派生种子相位（16-veloren 10 tick 错峰，`rtsim/src/rule/npc_ai/mod.rs:97,129`；概率门配累计 dt）。06-rim-rs 的相机分频（`camera.rs:84-90`）仅作反例、不照搬。
7. **三层不混**：每 6 逻辑刻或更低频的小神经控制器（24-alien 12×16 int8，`source/Engine/Impl/Kernels/NeuronProcessor.cuh:143-175`）只作 P2“神赐物种”实验；GPU 元胞（22-sands-of-rust BCA 四相位、`shaders/compute.frag:46-122`；21-sandspiel 4B Cell）只做渲染侧视觉物理层，不进权威生态与主存档。

**适用边界**：这是单人/小团队、确定性优先、内容规模优先的路线；若产品目标改为“开放生命沙盒、可以接受不可复现”，再考虑 ALIEN 式 GPU 神经演化作为独立模式。若物种数 < 50 且不需要真演化，可把第 3 层退回 02-gaia-maker 的“加权演化 DAG + 每格存量”最小实现。若地图 ≤64² 且为纯原型，Auto-Evo 可直接同步跑。

## Alternatives considered

1. **照搬 23-thrive 的完整 Auto-Evo（全部压力 + 器官/细胞器 + 内共生 + 多细胞化）** — 最强理由：这是项目群中唯一端到端跑通、可解释、带编辑器预测与双账本的生态演化实现；压力/突变/能量模型经过真实玩法打磨；照搬能省掉设计风险。但：它绑定 Thrive 的细胞器/化合物/代谢过程系统（18 个压力文件、13 个突变策略、`SimulationCache` 2,572 行），且默认不确定（`AutoEvoRun.cs:53-60`）、压力权重硬编码，迁到“瓦片 + 数百预设物种 + 10Hz”的《新世界盒》需要重写全部输入层与 80% 的压力公式；因此只吸收“生态位树 + 相对分 + 叶能量 + 定向突变 + 双账本”骨架，否掉整包照搬。
2. **24-alien 式 GPU 无适应度开放式演化（对象/细胞 + 基因组图 + 构造器 + 12×16 神经网）** — 最强理由：最接近“真正的人工生命”，能涌现任意身体与行为；GPU 数据布局（指针数组 + 堆 GC + CUDA Graph 缓存）与“稳定 ID + Desc/TO/运行时分层”是顶级工程样板；文档称 39K–261K 对象、500 步/秒（自述）。但：无适应度导致难平衡、难向玩家解释“为什么灭绝”；RNG 原子游标与调度使结果不可复现（`CudaNumberGenerator.cuh:130`、`evolution.md:50`）；每 tick ≥3 次主机同步（DEEP_DIVE §4.3）；状态活在图纹理/设备指针里，难存档、难做“点开查一生”；作为主线会把项目拖进 GPU 专属与平衡黑洞。因此只作独立实验模式与设计参考，否掉作为权威生态。
3. **纯植被功能型 + 群系弛豫 + 固定物种表（不做物种演化）** — 最强理由：最简单、最快、确定性最容易保证；01-ashfolk 的顶极哈希几乎零内存（`succession.ts:72`），04-songs-of-foss 的月度 0.005 弛豫 O(1) 采样（`world.lua:412-415`），02-gaia-maker 的群系迟滞相变稳定可读（`biome.rs:194-265`）；对“几百种生物”只需把它们当装饰性图鉴。但：没有“演化”卖点 —— 玩家改气候/猎杀后物种组成不变，长期游玩缺少生态叙事；02-gaia-maker 自己仍加了 `evolve_from` 演化表（`animal.rs:120-158`）说明纯静态不够。因此作为第 2 层底座保留，否掉“完全不做演化”。
4. **把 Lotka–Volterra 连续方程（扩散版）作为运行期生态** — 最强理由：37-procgen-links 收录的 davidar 实现仅 4 行 GLSL 就能让植被/食草/食肉产生螺旋波（`37-procgen-links:external/_extracted/50.md:140-152`）；数学成熟、参数少、GPU 友好。但：参数与实体/食性/体型脱节，显式欧拉易振荡，无法表达“新生态位/灭绝后填空/突变食性”，不可解释；Thrive 的 Agent Note 已明确否掉固定系数 LV 作为主模型。因此仅留作可选深度时间可视化，否掉作为运行期生态。
5. **把 Auto-Evo 放进每 tick 主循环或做成纯事件驱动** — 最强理由：不用后台 Job/进度条/ExternalEffect 合并，结构简单；事件驱动（03-worlds）在无事件时可跳日期。但：每 tick 全量会随“区域×变体×压力”爆炸，且会卡帧；纯事件驱动在无事件时环境不演化、且“慢弛豫/季节/代际”缺触发器。因此采用“分层四档 + 后台步骤化 Job”（参考 `23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`、`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`），否掉前两者。

## Consequences

**收益**
- 内容规模与演化可同时成立：数百物种由数据表维护（新增只改 RON + 图鉴），真实演化由小预算 Auto-Evo-lite 产生变体/亚种，不会物种爆炸；玩家可在 UI 看到“新变体出现/某物种灭绝”的编年史事件。
- 确定性可控：所有随机派生自世界种子与用途/代/区域/物种；相同种子 100 代结果哈希一致，存档/回放/未来联机/无头调参都成立。
- 时间尺度解耦：植被/群系慢层与代际层按低频率运行，10Hz 主循环与 60fps 渲染不受生态计算拖累；生成期气候/土壤/水文一次求解，运行期采样。
- 与“点开查一生”兼容：聚合层外保留精英个体与事件史，避免 02/03 类聚合项目无法回答“这只生物从哪来”的缺口。
- 可渐进实现：第 1/2 层先上线就能玩；第 3 层可退回 gaia 式 `evolve_from` DAG 作为 MVP；GPU 视觉层完全可选。

**代价与已知上限**
- Auto-Evo-lite 的 5–8 个压力与生态位树是错误的近似：只覆盖能量/耐受/资源/捕食，不覆盖疾病、共生、社会学习；若玩法需要这些，要加新压力并重新标定权重；压力权重应数据化（避免 Thrive 硬编码之痛）。
- 预设目录+变异带的“真实演化”有天花板：新物种必须存在于 `evolve_from` DAG 或跨档变异规则中，不会凭空生成全新身体形态；美术/文案仍需覆盖每个候选新种。
- 聚合存量会丢失个体差异与“个体选择”细节；精英个体层若范围失控会退化回逐个体模拟（内存/耗时上升）。需要明确“精英”准入规则（被点选/首领/神赐/濒危）。
- 确定性依赖严格的随机纪律：任何开发者随手调用线程随机/哈希迭代/并发归约顺序都会破坏金样；需 CI 自动拦截（禁用 API lint + 金种子测试）。
- Auto-Evo 的调参成本真实存在：能量系数（2400 / 9e7）、灭绝阈值 5、个体成本、繁殖成本互相耦合；建议内置无头基准与“生态位视图/能量流”调试面板，并把 `StrictNicheCompetition` 平方项默认关闭。
- 若未来上 GPU 视觉物理层：需要专门的规则单源生成与 CPU/GPU 对拍，且仍不可让 GPU 写回权威生态；否则会重演 22-sands-of-rust 的 CPU/GPU 相位漂移。

**触发重访的信号**
1. 需要“无预设的涌现新形态/开放人工生命”成为卖点，或决定做“实验室沙盒模式” → 评估 24-alien 式 GPU 内核作为独立子系统（仅导出摘要/基因组到主存档）。
2. 生态位树/压力种类 > 10 或调参频繁 → 把压力与权重迁到数据表（RON）+ 加载校验，参考 Thrive 硬编码的教训。
3. 每代 Auto-Evo 耗时超过预算（如 1024² 地图 > 50ms/代）→ 拆区域并行（每区域子种子独立）+ 活跃区域集（只算有变动/玩家附近/被标记区域）。
4. 玩家反馈“演化看不见/太慢” → 提高变体触发率、把 `evolve_from` 变成更细的 DAG、在 UI/编年史中做“新物种登场”叙事与图鉴；或引入“神赐加速演化”神力。
5. 存档/回放/联机进入主线 → 复核确定性随机与归约顺序，考虑把 Auto-Evo 结果（不只是种子）写快照，以允许后续版本调整算法时不破坏旧回放。

**验证记录**
- 锚点复核：主文“证据锚点汇总”92 条已回读 `repos/<id>/` 核验存在；附录 30 条为 DEEP_DIVE/REPORT 转引与抽样复核，已在附录标注。
- 关键核验示例：`23-thrive:src/auto-evo/Miche.cs:213-309`（硬约束剪枝 + 相对分替换）；`23-thrive:src/auto-evo/simulation/MichePopulation.cs:399-447`（`pop = energy/individualCost`、<5 灭绝）；`23-thrive:src/auto-evo/AutoEvoRun.cs:53-60`（非确定声明）；`24-alien:source/Data/CellTypeConstants.h:46-63`（枚举 14 项，修正 README “15 cell types”）；`24-alien:README.md:50`；`02-gaia-maker:src/planet/animal.rs:120-158`（`evolve_from` 概率跳转）；`01-ashfolk:src/simulation/nature/succession.ts:25-34,72,185-193`（顶极哈希 + 72 天上限）；`04-songs-of-foss:sote/game/entities/world.lua:412-415`（月度 0.005 弛豫）；`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`（最后匹配覆盖）；`05-stella-dei:src/simulation/planet.zig:786-796`（并发写-写竞争）；`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26-28`（`maxUpdate=8ms`、`updateFPS=60`，纠偏 12ms/30FPS）；`06-rim-rs:crates/rimworld_sim/src/camera.rs:84-90`（相机分频反例，违反 §C-03/D-02）。
- 未验证：所有参考项目未构建/未运行；参考项目性能数字为自述；《新世界盒》成本估算（附录 D.3）中生态位树/Auto-Evo-lite 本身仍为综合推断，需在 `wb_headless bench` 补测。自研原型已出数（`synthesis/blueprint/prototype-results.md`：sim-core CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick、流场 256² 建场 1.96 ms、调度 100 万条 0.103 ms；script-bench Rhai/wasmi/wasmtime；`PERF_BUDGET.md` EV-P01…P16 / GAP-P01…P20），附录 D.3 已据此校准。
