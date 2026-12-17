# 第 01 册：总论与参考架构

> 分册定位：作为《世界模拟与上帝模拟架构与经验大全》的**第一册与入口**，本册回答“我们要造的是什么、由哪些支柱构成、整体如何分层与分 crate、按什么路线与验收门推进、技术栈为何是 Rust 内核 + Bevy 视图层 + RON 数据、经验与证据如何追溯”。它不重复各专题的算法细节，而是把专题 01–20、蓝图研究与主进程裁决（`CONFLICT_ADJUDICATION.md` 的 A-01…A-03、B 组 DR-01…DR-08、C-01…C-04、D-01…D-10）焊接成一张可开工的“总图”。
>
> 来源边界：本册基于 20 个专题主报告（重点通读专题 04/05/11/20，其余读取一句话结论、执行摘要与行动项）、蓝图研究（`research-sim-ai-pathfinding-perf.md`、`ext-research-sim-foundations.md`、`ext-research-rendering-animation.md`、`research-prior-lessons.md`、`research-multiplayer-mod-llm.md`、`prototype-results.md`、`evidence-ledger.md`、`00-baseline-review.md`、`R1_CHAPTER_BRIEFS.md`）、只读草案 `00-总纲要.md` / `02-技术栈与架构.md` / `16-里程碑路线图.md`、IDEAS LAB 登记表与 I-01 探索摘要，以及同批分册 `02-world-grid-physics-climate.md` 的已落盘章节。所有结论与最新裁决一致；新冲突只写入 §11 供主进程裁决。
>
> 状态戳约定（DR-04 / DR-02）：前作数字使用六档主戳 `【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`（旧规则叠加 `·旧规则`）；本工程原型实测写 `【原型实测·开发机】` 并带硬件/负载注记；未实测的预算写 `[推断]`/`[待验证]`；蓝图/设计建议写 `[设计]`。锚点格式统一为 `project_id:path:line` 或“专题 NN §节”。
>
> **权威契约（R0 v0.3.1）**：字段 / `SystemId` / 阶段 / 分频 / crate / 存档段号 / 预算一律以 `synthesis/blueprint/CONTRACTS-R0.md`（2026-12-18；本册按 **v0.3.1** 对齐，含 v0.2→v0.3→v0.3.1 的核验澄清与 M-09 批量裁决勘误 `R0-DEC-14…21`）为唯一权威，正文用 `〔R0:C-0x/…〕`（示例/范围写法：实际写 `C-01…C-04` 与具体行号）引用；`DECISIONS-BASELINE.md` §4 仅为历史索引（`R0-DEC-01`）。本册已按分册审校 Round 1（VR-01…VR-25）与主进程 §F 裁决对齐；与 R0 冲突时以 R0 为准。

## 本册导读

全册围绕十个问题展开，读者可按需跳读：

1. **我们在造什么？** 产品定义、三条参照系（WorldBox / 矮人要塞 / 雨世界）与十条铁律的架构含义（§1）。
2. **一个世界模拟器要解决哪些问题？** 五大支柱、十二个问题域、三条不可违背的架构不变量与反模式（§1）。
3. **说同一套话**：最易混的术语、词对、常量与状态戳（§2）。
4. **整体长什么样？** 六层参考架构总图、13 active + 1 reserved crate（`wb_script` 保留不创建）、一次 tick 的八阶段（+`Publish` I/O 子步）数据流、接口契约草图（§3）。
5. **不同规模该长成什么样？** 轻量 2D 瓦片、中型殖民地、行星宏观三种规模原型的参数、技术选型与迁移条件（§4）。
6. **先做什么、后做什么？** MVP 路线 P0–P3 的阶段目标、必做内容、参考项目、验收指标与常见坑（§5）。
7. **为什么选 Rust + Bevy + RON？** 与 C#/Unity、C++、TS/WASM、Java 的逐维对比与重访触发（§6）。
8. **怎么证明做对了？** 质量门 `verify`、测试金字塔、里程碑门禁、避坑红宝书 Top 16 与证据戳纪律（§7）。
9. **大胆设想怎么收编？** IDEAS LAB 的 I-01 / I-02 / I-03 当前状态、边界与晋升门槛（§8）。
10. **这套书怎么用？** 七册地图、按角色/按问题的阅读路径、贡献与更新方式、本册验收清单（§9–§10）。

**最短路径**：若你只关心“现在能不能开工”，读 §1.4 → §3.2 → §3.4 → §5.6 → §7.4 → §10.1。若你是 P0 内核实现者，追加 §3.3、§3.5、§4.3、§7.2–§7.3。若你是美术/渲染/Mod 方向，追加 §4、§6.4、§8。若你是主进程裁决者，读 §11 与 `## 本册决策记录建议`。

**与其它分册的衔接**：世界底层（网格/元素/地形/水文/气候/生态底座）见第 02 册；时间、实体、AI、工作与寻路见第 03 册；文明、经济、生态演化与叙事见第 04 册；架构范式、性能、并发与 GPU 的展开论证见第 05 册；数据、存档、Mod 与工具链见第 06 册；工程化、红宝书与 43 项目评测矩阵见第 07 册。本册只在需要定契约时给出最小必要的细节。

## 执行摘要（≤800 字）

**一句话结论**：把《新世界盒》建成“**确定性、零引擎依赖的 Rust 模拟内核 + 六层单向依赖架构 + 单一命令写入口 + 只读视图契约 + Bevy 0.20.1 纯视图 + RON 强类型内容 + 一条机器 `verify` 门禁**”，用 P0–P3 从垂直切片走到规模、生态、叙事与可选联机；任何外围能力（数据 DSL/Mod/联机/LLM）都不得侵入内核确定性与 4 ms 级热路径。

**核心判断（均以 `CONTRACTS-R0.md` v0.3.1 为唯一权威，行内以 `〔R0:…〕` 引用）**：

1. **内核不用 ECS 当数据库**（D-03）：三层混合——场层 32×32 分块 SoA（16 B 热层 `TerrainBase` 12 字段零填充；`state[1:0]` 火、`state[3:2]` 冰、`state[7:4]=stage`；`ElemChunk` 4 B/格仅活跃块，〔R0:C-01/H-*、W-02〕）+ 实体层分域列式表/世代槽位/稳定 `PermId`/稀有旁表 + 视图层 Bevy ECS；固定 8 阶段（Command→Environment→Perception→Planning→Adjudicate→Move→Cycle→Event，+ `Publish` I/O 子步）与定向事件/命令队列〔R0:C-02/STAGE-*〕。
2. **时间即契约**（D-02）：10 tick/s 固定步、400 tick=1 年、季=100、账期月=40、`DAY_TICKS=240` 仅昼夜相位；倍速只多跑 tick；分频+哈希错峰+时间轮 4096 桶+同线程固定工作量预算；模拟 LOD 由持久状态决定，不看镜头（〔R0:C-02/WHEEL-01、HASH-01〕）。
3. **确定性**：`DetL1`（旧称 L1；确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名）=同构建×同平台×同种子×同命令×同 `data_hash`×同线程数逐字节一致；1T vs 8T 同哈希为门禁子项（GATE-03）；`DetL2` 靠查表/自研数学；`DetL3` 全定点仅锁步热点〔R0:C-04/GATE-03〕。
4. **性能唯一真源**：`PERF_BUDGET.md` v1.1（EV-P01…P35，已并入 `evidence-ledger` v1.2 §7.2）；1024² 默认档常规 2.32 ms/峰值 4.00 ms；PathQueue 1.0 ms 为峰值上限/硬守卫、常规 0.20–0.40 ms 摊销；Planning 峰值 0.80=4u 0.30+4p 0.50（常规 0.50=0.20+0.30），GAP-P17 已关闭；CA 全图 1.79 ms 禁常态〔R0:C-04/STG-*、§4.2.1〕；render-demo EV-P17–P24、script-bench EV-P25–P28 已实测登记（`[原型未迁移]`）；仅 `wb_headless bench`/GAP-P18 仍待实测。
5. **参考架构**：数据定义层 `wb_data`→内核 `wb_core/wb_api/wb_world/wb_path/wb_sim`；`wb_save/wb_render` 只依赖 `wb_api`；`wb_sim` 零引擎/零 IO；13 个 active crate + 1 个保留名 `wb_script`（不创建）；无 `wb_engine`/`wb_replay`/`wb_testkit`〔R0:C-03/CRATE-01…14〕。
6. **MVP P0–P3**：P0 原型闭环→P1 最小可玩（含战斗/健康/物品/建造，详见主题 15 与 02/06/15 章）→P2 规模与生态（Auto-Evo 默认关，〔R0:C-02/SYS-0076〕）→P3 历史叙事、Mod、P2 主机排序锁步（D-04）、可选 LLM 叙事层。
7. **IDEAS LAB 已裁决**：I-01 B（数据 DSL、Mod overlay、端口预留；不建 wb_script；C-lite/D deferred）；I-02 B0（可读权重表 RON+纯 Rust 确定性求值，无新 crate）；I-03 B 分阶段（P0–P3；WASM 运行时 deferred）〔R0:§3.1.1〕。
8. **首要动作**：冻结 `wb_api` 与 R0 引用；落盘 `freq.ron/weights.ron`；建 `verify`+`wb_headless` 三入口；按 P0“同种子 2000 tick 哈希一致+1T/8T 一致”锁死内核。

## 1. 世界模拟的五大支柱与问题域

### 1.1 产品定义与十条铁律的架构含义

《新世界盒》的定位是“**2D 俯视像素风、单机离线、桌面优先的上帝沙盒**”：玩家是上帝，在世界里投放火种与神力，观察生物狩猎、成家、建屋、结盟、开战、兴亡；核心卖点是“**每个生物/人都有自己的理由，可点开查一生**”（`00-总纲要.md:10-20`）。它同时借鉴三个参照系且各取所需：WorldBox 的上帝视角/笔刷/大地图缩放/文明兴衰可见；矮人要塞的个体姓名、亲属、经历与可追溯故事；雨世界的物种独立行为逻辑与耦合生态，但明确不做落沙像素主玩法、不做极端复杂的材质物理（A-02）。

草案 `00-总纲要.md:24-35` 的十条铁律不是口号，每条都对应可检查的架构约束，本册把它们压缩为**三条架构不变量**（后文 §1.4 与 §3.6 反复引用）：

- **I-1 单一写入口**：所有外部输入（玩家神力、UI、网络、脚本、LLM 提案）只能作为带 `seq` 的 `Command` 进入内核，经校验后成为 `Intent` 并裁决提交；没有任何旁路能直接写世界列（`13-widelands:src/logic/game.cc:850`、`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`、`17-project-alice:src/gamestate/commands_containers.hpp:11`；D-03、D-09）。
- **I-2 内核零引擎**：`wb_core / wb_data / wb_world / wb_path / wb_api / wb_sim / wb_save / wb_headless` 不得依赖 Bevy/winit/wgpu，也不得在裁决路径使用 `std::time`；渲染、UI、帧率、镜头永远不改变模拟结果、不消耗模拟随机数（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`；D-03）。
- **I-3 真相唯一、派生可重建**：权威状态只有一份（列 + 段），缓存/派生（`shadow`、`river_flow`、路径缓存、覆盖层纹理）不入档或读档重建且重建幂等；内容用稳定名称/内容哈希引用，不用数组下标（专题 12 共识 C12-04/C12-06）。

### 1.2 五大支柱（Pillars）

本《大全》把“世界模拟器”拆成五个支柱与一个横切面。每根支柱对应一组可独立验收的能力、若干专题与一册分册，避免“一口气重建整套文明”（铁律 8）：

| 支柱 | 回答的问题 | 核心产物/对象 | 主要专题 | 分册 | 关键裁决 |
|---|---|---|---|---|---|
| **P-I 世界底层** | 世界长什么样、如何生成与改造、环境如何慢演化？ | 1024² 分块网格、16 B 热层 `TerrainBase`、稀疏暖层/元素层、地形/水文/气候/群系、演替场 | 01、02、03、18、10、19（部分） | 第 02 册 | A-01/A-02/A-03、D-01、D-07、D-08 |
| **P-II 时间与调度** | 世界怎样推进、各系统何时运行、如何加速/暂停/离屏？ | 固定 10 Hz 逻辑刻、双时钟、8 阶段管线 + `Publish` I/O 子步、分频注册表 + 哈希错峰、时间轮 4096 桶、固定工作量预算状态机、LOD 四档、离屏表/聚合 | 05、04（调度面）、11、14 | 第 03 册（前半）、第 05 册 | D-02、D-04、D-10 |
| **P-III 实体、智能体与工作** | 谁存在、怎么感知/决策/干活/走路、身份如何贯穿一生？ | 名册 `Roster`/`Fauna`、`Table<T>` 世代槽位、稳定 `PermId`、需求/情绪/特质/技能、效用 + `Job` 阶段机 + 预留、`PassGrid`/空间桶/A*/流场；战斗/健康/物品/建造见主题 15 与 02/06/15 章 | 06、07、15 | 第 03 册 | C-01–C-04、D-06 |
| **P-IV 宏观系统** | 聚落/政体/经济/生态演化/社会关系如何涌现，如何留下可读历史？ | 聚落与政体、T0–T3 经济与市场、生态承载力与 Auto-Evo-lite（默认关，`SYS-0076`）、有向关系边表、LifeEvent、只追加事件账本、分层编年史、故事筛选（自建） | 08、09、10、16、17 | 第 04 册 | D-05、D-07、C-01（宏观层）、theme-17 |
| **P-V 表现、工具与工程** | 玩家如何看见与操作、内容如何扩展、如何存取与验证？ | 只读帧契约、分块瓦片/精灵/光照、神力 `PowerOp`、调试面、RON 原型库、Mod overlay、分区存档/迁移/回放、`verify` 门禁与基准 | 19、13、12、14、20、11 | 第 05/06/07 册 | D-03、D-04、D-09 |

**横切面：数据与确定性**。它不是第六根支柱，而是每根支柱都必须满足的契约：所有系统从 `wb_data` 读配置与原型，所有随机来自 `hash(world_seed, system_id, entity_id, tick, salt)` 或入档 `RngStream`（专题 12 C12-02），所有排序用显式全序 `OrderKey`（C12-03），所有时长为逻辑刻而非墙钟（C12-09）。

### 1.3 十二个问题域（每个问题域在本册或他册的落点）

1. **确定性与并行性能的矛盾**：逐字节一致要求单写者串行裁决，而 1024²×百系统需要并行。落点：只读阶段固定分区并行 + 串行 `OrderKey` 裁决（专题 11 P3、draft 02 §5）；原型实测 8 线程 4.65–5.25× 且逐字节一致（`prototype-results.md` 表 2）。
2. **规模与分辨率**：512²/1024²/2048² 三档地图 × 人口档 × 内容档三维预算；不是“512² 能跑就能跑 2048²”（专题 11 避坑 19）。
3. **时间尺度混杂**：逐 tick（移动/火）、每 10/40/100/400 tick（植被/经济与政权/季/年；120 仅为 3×40 的议案等周期）、每代/年（Auto-Evo）、月/年批处理（离屏）；必须一张分频注册表，禁止散落魔法数（专题 05 避坑 10、基线 C-11）。
4. **内容爆炸**：数百物种 × 万级规则的数据如何不变成万行 `match`：RON 原型 + 继承/标签/变体 + 加载期校验 + 规则原语（专题 13、研究 `research-content-creature-rules.md`）。
5. **个体的可解释性**：每个数字要能说清“为什么”（需求/心情/Thought 列表、`MainReason/DetailedFormula` 单一数值管道，T155、theme-15）。
6. **身份与生命周期**：`PersonId` 永久编号、死亡归档、关系图/事件史长跑不线性膨胀（前作 L-03；专题 16、20 R-12）。
7. **存档与迁移**：版本头 + 段目录 + 迁移链 + 旧档金样；`serde(default)` 不是迁移（专题 12 C12-05、T47）。
8. **Mod 与脚本边界**：数据 overlay 优先，脚本只读观察、只发意图、带预算与沙箱（D-09、C-04、I-01）。
9. **联机同步**：P0–P1 单机确定性；P2 主机排序的确定性合作锁步 + 快照 cut-over + Epoch 门控（D-04）。
10. **LLM 与不可信输入**：只有提案与叙事，规则层独享写权；录制回放、熔断、模板兜底（theme-17、INBOX 2026-12-17T20:45）。
11. **世界生成与编辑的统一**：生成期固定管线 + 运行期只读弛豫 + 有界 `rehydro`；编辑经命令与脏区（专题 01/18、第 02 册）。
12. **验证与证据**：测试数量不等于正确；所有数字带来源戳，所有结论可下钻到源码或实测（专题 20、DR-04、DR-06）。

### 1.4 必避反模式（架构级，10 条）

以下 10 条是跨 43 个被调研项目与两轮前作复盘（18 条根因 `L-01…L-18`）反复出现的系统级失败，违反任意一条都会导致返工：

| # | 反模式 | 典型证据 | 正确做法 |
|---|---|---|---|
| 1 | 把 ECS 当模拟数据库，迭代顺序进裁决 | `14-space-station-14` 查询仍是组件字典枚举；`bevy_ecs` 多线程执行器允许乱序 | 显式 SoA + 稳定 ID + `OrderKey`；ECS 只在视图层（D-03） |
| 2 | 用帧间隔/墙钟驱动规则、自动保存或倍速 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71`；`02-gaia-maker:src/manage_planet.rs:79`；`13-widelands:src/logic/game.cc:883-886` | 固定 tick + 世界钟；倍速 = 每帧多跑 tick；自动存档排进时间轮 |
| 3 | 每 tick 全图/全表扫描、热路径分配 | `01-ashfolk:docs/plan.md:48-79`；`20-powder-toy:src/simulation/Simulation.cpp:700-702`；`10-project-porcupine` 每瓦片 GameObject | 活跃集/脏块 + 分频 + 错峰 + 池化/`Scratch` + 零分配门 |
| 4 | 后台线程写共享 Map、主线程裸读 | `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126-130`；`05-stella-dei:src/simulation/planet.zig:1458-1528` | 只读→分区私有缓冲→按全序串行提交；或发布式只读副本 |
| 5 | 全局可变单例/静态服务定位 | `09-goblin-camp` 7 个 `Inst()`；`07-keeperrl` 全局随机 `Random.init(time(nullptr))`（`main.cpp:354`） | `World/Sim` 显式上下文注入；`wb_core` 禁可变全局 |
| 6 | 更新/遍历期间直接增删实体或重排容器 | `23-thrive:src/general/base_stage/WorldSimulation.cs:447` 强制 `CommandBuffer` | 结构修改进 `spawn/destroy_queue`，阶段末按稳定 ID 应用 |
| 7 | 系统顺序靠“碰巧的注册顺序”、冲突不报错 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` 做拓扑校验正因隐式顺序会出事 | 阶段表写死或声明式拓扑 + 启动期冲突抛错 + CI 快照钉顺序 |
| 8 | 声明了字段/配置但不接线、加载失败仍注册 | `10-project-porcupine` 原型失败仍 `Set`；`27-neighborly` `requirements=[]`；`02-gaia-maker` 空瘟疫函数 | 字段唯一写入口 + 加载期严格校验 + 配置键↔调用点双向核对 |
| 9 | 用字符串函数名/数组下标/运行时反射作长期契约 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`（DefId 存下标）；`10-project-porcupine` `functionName`；`33-zhulu-rebuild` 字符串类型名补丁 | 稳定字符串/内容哈希 ID + 读档按名重映射 + 启动期存在性校验 |
| 10 | 把 LLM/脚本输出直接当状态转移 | `30-worldbox-llm` 全量替换状态致键丢失；`29-phos` 枚举漂移 | 提案→规则裁决→事实/叙事日志；双层钳制；失败回退 |

## 2. 统一术语与口径

### 2.1 必背 24 个术语

《新世界盒》统一用词以 `synthesis/TERMINOLOGY_GLOSSARY.md`（T01–T158）为唯一来源。下表挑选最易混、在本册与他册高频出现的 24 条，写“首次出现可写统一词（别名）一次，之后不再混用”：

| 编号 | 统一用词 | 一句话定义 | 易混/反例 |
|---|---|---|---|
| T01/T02 | 渲染帧 / 逻辑刻（tick） | 帧只出图；逻辑刻是世界推进一次的最小单位，固定 0.1 s | `02-gaia-maker` 在 `FixedUpdate` 用 `Time<Real>` 自门控无效；不得把 tick 叫“帧” |
| T05/T06 | 世界钟 / 墙钟；倍速 | 世界时间与真实时间分账；倍速只增加每真实秒的逻辑刻数 | 倍速 ≠ 把 dt 乘倍率 |
| T07/T08 | 分频更新 / 错峰 | 每 N 刻才更新；用稳定 ID 哈希把同周期任务摊到不同刻 | 相位不得用运行时 `rand()%N`；跳帧须配累计 dt 或离散概率 |
| T09/T11 | 时间轮（TimeWheel）/ 定时事件（ScheduledEvent） | 按到期时刻分桶的数据结构；带到期 tick 的延迟后果 | 延迟不得用 `sleep` 协程；桶宽/回绕进存档 |
| T10/T33 | 命令队列（CommandQueue）/ 命令·意图（Command/Intent） | 外部输入与 AI 意图的显式对象，经校验后由模拟裁决 | 命令队列 ≠ 工作队列（JobQueue）；意图 ≠ 结果 |
| T12/T13 | 系统阶段（Phase）/ 帧预算（FrameBudget） | 每刻固定/声明式顺序；重系统的工作量上限与可续状态机 | 影响裁决的预算必须固定工作量（节点数/条数），墙钟只做遥测 |
| T17/T18/T19 | 实体 / 组件 / 系统 | 稳定身份的数据对象；纯数据组件；每刻处理一组数据的逻辑单元 | 并发模型 Actor 与 WorldBox 单位 Actor 是两回事 |
| T25/T27 | 原型（Prototype/Def）/ 原型数据库（PrototypeDB） | 外部数据声明的游戏内容；统一注册 + 继承解析 + 延迟解析 + 启动校验 | 原型 ≠ 构件型（Archetype）；Def/RAWS 只作别名 |
| T28/T29 | 定向事件 / 事件总线（广播事件） | 发给特定实体按组件表分发；全局频道订阅 | 定向按收件人、广播按频道；“系统互调”不是解耦 |
| T31/T51 | 实体引用（EntityRef）/ 网络实体 ID（NetEntity）+ Epoch | 序列化为稳定 ID 的引用；跨端身份与世界代际 | 不用数组下标；`string.GetHashCode()` 不能当跨端指纹 |
| T36/T37/T38 | 确定性 / 锁步（Lockstep）/ 状态同步（StateSync） | 同输入同状态序列；只交换命令各端重算；权威端发状态/增量 | Mindustry 不是锁步；`02-gaia-maker` 并行闭包 `get_rng()` 破坏确定性 |
| T41/T42 | 快照（Snapshot）/ 增量（Delta） | 完整权威状态副本；相对基准的差异 | 种子+差分只作带指纹守卫的地形压缩；玩法层全量分区 |
| T45/T46 | 回放（Replay）/ 状态校验和（StateHash） | 初始快照 + 命令日志 + 周期哈希重现整局；周期哈希发现分叉 | 回放前提：固定步长、命令入日志、随机显式 |
| T56/T65 | 区块（Chunk）/ 区域（Region） | 空间分块（本作 32×32 瓦片）；瓦片之上的中级容器（本作 64×64 逻辑区） | 07/12 的 `Sector` 按原项目专名写并带 `project_id` |
| T59/T61 | LOD（模拟 LOD / 渲染 LOD）/ 离屏模拟（rtsim 层） | 按关注度降精度/降频；不在场区域仍按规则演化 | 模拟 LOD 不得由相机决定（C-03/D-02） |
| T70/T71 | 寻路（A*/HPA*/流场）/ 流场（FlowField） | 网格/区域图路径搜索；共享目标的反向方向场 | 流场只服务同目标群体；影响图只做打分不进寻路代价 |
| T77/T86 | 活跃集（ActiveSet）/ 保守账本（Ledger） | 只遍历有变化的格/块；质量/能量/物质四本账与外部池 | 活跃块 + 积分两态必须配补结等价测试（D-02） |
| T87/T89/T90 | 效用评分 / 思考树（ThinkTree）/ 工作·任务·预留 | 打分选一；RimWorld 式只读优先级选择器；Job 是执行单元、Task 是其步骤、Reservation 是锁 | GOAP 零实现；效用 AI 不叫 GOAP；三者不可混为“任务队列” |
| T92/T94/T95 | HTN / 需求（Need）/ 心情·想法（Mood/Thought） | 分层任务网络（仅关键个体可选）；可消耗状态量；可累加的可读事件条目 | 行为树是局部动作序列；`27-neighborly` 可逆规则漏洞要按 `source` 撤销 |
| T101/T102/T103 | 人生事件（LifeEvent）/ 事件史（EventLog）/ 编年史（Chronicle） | 行为+角色+单句；只追加结构化事件账本；分层持久历史 | 故事筛选（T103）为全项目零实现、自建模块，勿与叙事扩写混 |
| T107/T108 | 市场（Market）/ 生产链·配方（Recipe） | 聚落 16 商品 `GoodMap` + 供需反馈价；建筑按输入→加工→输出 | 不做一般均衡；运行期经济必须 tick（D-05） |
| T113/T114 | 群系（Biome）/ 气候模型（Climate） | 数据表分类；温度/风带/雨影/湿度场 | 群系是分类、演替是慢过程、承载力是账本、事件是稀疏异常 |
| T121/T123/T124 | 模组（Mod）/ 脚本绑定（ScriptBinding）/ 规则 DSL（RuleDSL） | 运行期外部内容与代码宿主；宿主暴露 API；数据化条件/权重/效果 | 热点不进脚本 VM；字符串函数名必须加载期校验 |
| T139/T140/T141 | 神力（GodPower）/ 覆盖层（Overlay）/ 调试面板（DebugPanel） | 玩家改世界的命令化工具（含预览与回执）；每格函数→调色板 LUT 烘焙；运行时查看/修改与类型化命令 | 神力与 UI 解耦；覆盖层不是每帧重画 |
| T147/T156 | LLM 提案（LLMProposal）+ 规则裁决（RuleAdjudication）/ 叙事层（NarrativeLayer） | LLM 只从合法候选集选，合法性/数值由确定性代码裁决；异步、可熔断、结果落档的叙事外挂 | 默认关闭、模板兜底、录制回放；LLM 不写世界 |

### 2.2 禁止混用的词对（本册与蓝图评审高频 12 对）

| # | 词对 | 为什么不能混 | 正确写法 |
|---|---|---|---|
| 1 | 帧 ↔ 逻辑刻 | 渲染帧频率可变，逻辑刻固定 | “渲染帧”只指表现；“逻辑刻（tick）”指规则 |
| 2 | 原型（Prototype）↔ 构件型（Archetype） | 英文近形，SS14 `Archetype.cs` 是 ECS 构件型 | 内容写“原型（Prototype）”；ECS 写“构件型（Archetype）” |
| 3 | 定向事件 ↔ 广播事件 | 收件人机制不同 | 写“定向事件（RaiseLocalEvent）”或“广播事件” |
| 4 | 命令队列 ↔ 工作队列（JobQueue） | 前者收外部输入，后者给 NPC 派活 | CommandQueue / JobQueue |
| 5 | Job ↔ Task ↔ Reservation | 执行单元 / 内部步骤 / 锁 | 写全“工作（Job）/任务（Task）/预留（Reservation）” |
| 6 | 锁步 ↔ 状态同步 | 只交换命令 = 锁步；传快照/增量 = 状态同步 | 按实现二选一，不混 |
| 7 | 确定性 ↔ 并行安全 | 确定性=同输入同输出；并行安全=无竞争 | 两者分开表述，并配确定性并行协议 |
| 8 | 快照 ↔ 增量 ↔ 镜像 | 全量副本 / 相对差异 / 只读投影 | 写明“快照/增量/镜像” |
| 9 | 流场 ↔ 影响图 ↔ 势场 | 下一步方向 / AI 打分 / 物理或避让场 | 流场只指寻路；AI 打分写“影响图” |
| 10 | 区域（Region）↔ 扇区（Sector）↔ 省份（Province） | 07/12 的 `Sector` 语义不同；省份是行政语境 | 保留原项目专名并加 `project_id` |
| 11 | 人生事件 ↔ 定时事件 ↔ 世界事件 | 行为记录 / 计时器 / `03-worlds` 排程事件 | 加限定词写全称 |
| 12 | 资源（Resource）↔ 资产（Asset） | ECS 单例资源 vs 图片音频素材 | “资源（单例）” / “资产/素材” |

### 2.3 全项目常量与证据戳

**常量（唯一来源：`〔R0:C-01/K-*、C-02/STAGE、C-04/TIME/TIER〕` 与 `00` 常量表；全部写入 `data_hash`）**：

| 常量 | 值（R0 v0.3.1 口径） | 备注与 R0 行号 |
|---|---|---|
| 格距 | 1 格 = 4 米 | DR-05；`elev`/`water` 单位分米（dm）；1 格/tick = 40 m/s 是扩散概率分母（A-03：`p = v(m/s)/40`）〔R0:C-01/K-07〕 |
| 逻辑刻率 | 10 tick/s（1×），1 tick = 100 ms 墙钟 | 倍速 = 每帧多跑整数 tick，不改 dt；墙钟 ms 仅验收目标/降级触发，逻辑调度用固定工作量〔R0:C-02/STAGE、C-04/TIME-01、R0-DEC-13〕 |
| 历法 | 1 年 = 400 tick；1 季 = 100 tick；账期月 = 40 tick（仅账期，用于经济/聚落/政权等 40 tick 周期）；`DAY_TICKS = 240`（仅昼夜相位）；1 刻在 UI 可作 10 份显示细分（仅表现层，不进模拟） | 「季 = 120」作废：120 tick 仅是议案/聚落等周期，不是历法季〔R0:C-02/STAGE、C-02/SYS-0074/0075〕 |
| 默认地图 | 1024²（4096 m 边长）；可选 512²（小档）/ 2048²（大档与压力档） | 地图大小与开局人数独立；三档人口与内容档见 §4.5、〔R0:C-04/TIER-01…05〕 |
| 区块 / 逻辑区 / 元素块 / 粗格气候 | 32×32（热层块 `ChunkHot` = 16 KiB）/ 64×64 `EcoDynamic` / 32×32 `ElemChunk`（4 B/格仅活跃块）/ 256²（`C = clamp(size/4,128,256)`） | 〔R0:C-01/K-01…K-03、W-02、D-05〕；热层 16 B/格 × 1024 格 = 16 KiB/块 |
| 热层字节 | 16 B/格，零填充（1024² = 16 MiB，2048² = 64 MiB），`size_of::<TerrainBase>() == 16`、`align == 4` | 12 字段：`biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner`；`state[1:0]` 火/冰、`state[3:2]` 冰、`state[7:4]=stage`；`flags` 去火/冰位〔R0:C-01/H-01…H-12、STATE-*、FLAG-*、K-04〕 |
| 层扩展 | 暖层 `EcoDynamic` 2 B/格（可选 `aux` 第 3 B）+ `ElemChunk` 4 B/格（`kind u8 + aux u8 + temp_cx10 i16`，另 128 B/块瞬态 `moved` 不入档不入预算）+ `TerritoryChunk` 5 B/格仅聚落块；`shadow`/`river_flow` 派生删 | A-01/A-02/D-01；`ElemChunk` 独立子区 18C〔R0:C-01/W-01…W-06、C-03/SAVE-18〕 |
| 时间轮 | 4096 桶（覆盖 4096 tick = 10.24 年）+ 溢出表；到期在阶段 1 `pop_due` | `ScheduledOp` 随段 16C 入档/重建〔R0:C-02/WHEEL-01、C-03/SAVE-16、R0-DEC-11〕 |
| 对照种子 | 135 / 136 / 3271（1024²） | 仅复现命名，不作验收阈值（DR-05） |

**证据戳（DR-04）六档主戳**：`【前作实测·现行】`（有构建/规则/种子/步数/口径）、`【旧构建】`（可叠 `·旧规则`）、`【推算】`（明确公式与假设，未运行）、`【代码事实】`（源码/文档可确认，不是性能结果）、`【复盘记录·待复现】`（只有会话记录）、`【未找到依据】`（禁用，只能标 `[待验证]` 或删除）。本工程原型实测统一戳 `【原型实测·开发机】`（对应 `evidence-ledger.md` v1.2 §7.2 的 EV-P01…P35，表源 `PERF_BUDGET.md` v1.1 §2.1；`prototype-results.md` 为底稿），引用须带 EV-P 编号并注明硬件（i7-12700H/20T·Win11）、负载（约 50% 背景 CPU）、口径（每项多轮取中位，再 3 次运行取中位）；带 `[波动]` 的项只按量级用，不得写进验收阈值（`PERF_BUDGET.md` §0.3）。`PERF_BUDGET.md` §3.3 的旧 9 行阶段预算（含 2b 单列 0.5–0.6、总 4.5–4.6、planning 路径 ≤0.50 等）与 `DECISIONS-BASELINE.md` §4 旧编号已 deprecated，预算以 `〔R0:C-04/STG-*〕` 为准（`R0-DEC-09`）。

**证据等级（DR-07）**：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断。闭源商业游戏（WorldBox）只能写“公开声称/第三方观察”，不得写“内部实现是……”。研究原型迁移门（DR-06）：蓝图正文引用原型结论须附 fixture + test + 差异说明，或标 `[原型未迁移]`。

## 3. 参考架构总图

### 3.1 六层架构总图

《新世界盒》的参考架构由**六个逻辑层**组成：数据定义层、模拟内核（含调度层）、契约层 `wb_api`、表现与交互层、持久化层、工具与 Mod 层。它们不是运行时进程，而是**依赖方向与职责边界**；一个 crate 可以横跨两层（如 `wb_data` 同时承载内容原型与调度配置），但任一层的写权限是单向的：只有模拟内核在命令边界内改世界，其余层只读或只发命令。

```text
┌──────────────────────────── 工具与 Mod 层（外部输入/扩展，均为可选外围）────────────────────────────┐
│  wb_headless（无头 CLI：bench/replay/net-loopback/serve/校验）  wb_mod（overlay 五阶段/事务启用/钩子表）   │
│  wb_script（保留名，不创建；仅 wb_api 端口：Observation/Intent/HookHost/H01–H19）  wb_net（锁步/快照/Epoch）│
│  wb_narrative（默认关闭：模板/LLM 叙事、低频提案；只读 EventLog，永不回写）                                │
└───────────────┬─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ 只读查询/ContentQuery/Observation/EventLog      │ 外部输入一律降为 Command（seq 单调）
                ▼                                                 ▼
┌──────────────────────────── 表现与交互层（Bevy 0.20.1，表现线程）────────────────────────────────────┐
│  wb_app：Bevy 0.20.1 窗口/输入/相机/UI/音频/暂停倍速；Input→Command；SnapshotSync；映射可见档位实体       │
│  wb_render：分块瓦片（32×32）+ 精灵合批 + 2D 光照 + 覆盖层 LUT + 像素完美相机 + 插值（只读帧，无游戏逻辑）  │
└───────────────▲─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ WorldView 快照（基准）+ FrameDelta 增量 + FxEvent（三缓冲/ArcSwap，不可变；〔R0:C-03/TYPE-01…03〕）│
┌───────────────┴─────────────────────── 契约层 wb_api（纯类型 + 校验，只增不改，API_VERSION）──────────────┐
│  Command / Issuer / Intent / Observation / FrameDelta / ViewSource / WorldView / StateHash / CommandBatch    │
│  PowerOp / PowerHandler / Receipt / RefuseReason / FxEvent / OverlayLayer / Tool / Pickable / DebugPanel     │
│  HookHost / HookId / SnapshotSource / SaveSectionProvider / EntityView / Cue / Cell / TargetRef（〔R0:C-03/TYPE-*〕）│
└───────────────▲─────────────────────────────────────────────▲──────────────────────────────────────────────┘
                │ 实现/消费帧类型                                 │ 快照/增量视图（不依赖 wb_sim 内部）
┌───────────────┴──────────────────── 模拟内核 + 调度层（wb_sim，单模拟线程，固定 10 tick/s）────────────────┐
│  wb_sim：名册/动物/物品/工单/建筑/聚落/政体/关系/事件史；8 阶段管线（§3.3）+ Publish I/O 子步；事件；      │
│          分频注册表 + 哈希错峰；时间轮 4096 桶；固定工作量预算；LOD 四档；DeferredOps；HookHost 注入点     │
│  wb_world：Chunk 场（16 B/格 TerrainBase + 暖层 EcoDynamic/TerritoryChunk + 元素层 wb_world::elem）、     │
│  wb_path：PassGrid 契约、8×8 空间桶 CSR、分区连通、A*::poll、流场发布器、PathQueue、Reach（不依赖 wb_world）│
└───────────────┬─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ 内容/配置/规则原语（启动期加载、只读、内容指纹）│ 权威分区 → 段编码/迁移/校验
                ▼                                                 ▼
┌──────────────────────────── 数据定义层 wb_data ────────────┐  ┌──────────── 持久化层 wb_save ─────────────┐
│  RON 原型库（物种/群系/物品/建筑/配方/神力/关系/事件/      │  │  版本头 + 段目录 + 分段 blake3 + zstd/lz4    │
│  特质/反应/规则 DSL 原语）；继承/标签/变体；延迟解析；      │  │  权威分区全量；派生物重建；旧档迁移链；       │
│  加载期校验 + 未读字段审计 + data_hash；freq.ron/weights.ron  │  │  原子写 + 3 代备份；回放日志（命令+外部输入） │
└───────────────┬─────────────────────────────────────────────┘  └──────────────┬──────────────────────────────┘
                ▼                                                               ▼
         wb_core（零业务依赖：PermId(u64) / Table<T> 世代槽位 / OrderKey(tick,phase,priority,id) / SystemId / Tick / Cell /
                  RngStream(SplitMix64 无状态 hash) / Q12 定点与查表数学 / blake3 / 错误类型）
```

用 mermaid 表达同一事实（读方向：命令上行、帧下行、数据只读）：

```mermaid
flowchart TD
  subgraph EXT[工具与 Mod 层（可选外围）]
    HEADLESS[wb_headless]
    MOD[wb_mod]
    SCRIPT[wb_script<br/>保留名·不创建·仅端口预留]
    NET[wb_net]
    NARR[wb_narrative]
  end
  subgraph VIEW[表现与交互层]
    APP[wb_app<br/>输入/相机/UI/暂停倍速]
    RENDER[wb_render<br/>分块瓦片/精灵/光照/覆盖层]
  end
  API[wb_api 契约层<br/>Command / Intent / FrameDelta / WorldView / PowerOp]
  subgraph CORE[模拟内核 + 调度层]
    SIM[wb_sim<br/>8 阶段 / 定向事件 / 时间轮 / LOD]
    WORLD[wb_world<br/>Chunk 场 / 生成 / 气候]
    PATH[wb_path<br/>PassGrid / 空间桶 / A* / 流场]
  end
  DATA[wb_data 数据定义层<br/>RON 原型库 / 校验 / data_hash]
  SAVE[wb_save 持久化层<br/>段快照 / 迁移 / 回放]
  CORE0[wb_core<br/>ID / Table / OrderKey / RNG / 数学]

  APP -->|Command| API
  API --> SIM
  SIM -->|WorldView/FrameDelta 只读| API
  API --> RENDER --> APP
  SIM --- WORLD
  SIM --- PATH
  WORLD --> CORE0
  PATH --> CORE0
  SIM --> CORE0
  DATA --> CORE0
  SAVE --> API
  API --> SAVE
  HEADLESS --> SIM
  HEADLESS --> SAVE
  MOD --> DATA
  SCRIPT -.->|端口预留 Observation/Intent| API
  NET -->|CommandBatch/FrameDelta/FxEvent| API
  NARR -->|只读 EventLog| API
```

> 依赖方向与数据流必须分开画（基线审查 C-06/C-07 的教训）。草案 02 §2 的单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_data → wb_core` 有两处问题：`wb_render` 不该依赖 `wb_save`，且把编译依赖与数据流混为一谈。正确写法是**分层表 + 一个纯类型契约 crate `wb_api`**（专题 04 §7.2、`research-sim-ai-pathfinding-perf.md` §1.2）：`wb_sim` 依赖 `wb_core/wb_api/wb_world/wb_path/wb_data`（不依赖 `wb_net`/`wb_script`/`wb_mod`/`wb_narrative`）；`wb_save` 依赖 `wb_core/wb_api/wb_world/wb_data`（不依赖 `wb_sim` 实现，经 `wb_api::SaveSectionProvider` 取段）；`wb_render` 依赖 `wb_core/wb_api` + Bevy（不依赖 `wb_save`/`wb_sim`）；`wb_app` 依赖 `wb_sim`（启动/驱动单模拟线程）+ `wb_save` + `wb_render` + `wb_api`，经 `wb_api::ViewSource` 拿 `WorldView`/`FrameDelta`；**不设 `wb_engine` 独立 crate**（装配在 `wb_app`，〔R0:C-03/CRATE-13〕）。

### 3.2 crate 划分与依赖边界

`CONTRACTS-R0.md` v0.3.1 §3.1 是 crate 名单与允许依赖的**唯一权威**：**13 个 active crate + 1 个保留名**（`wb_script` 不创建）＝ 14 个编号 `C-03/CRATE-01…14`。`wb_ui` 不是独立 crate（UI 在 `wb_render::ui`/`wb_app` 插件）；`wb_data` 名称冻结（不采用 `wb_content`，`R0-DEC-04`）；**没有 `wb_engine`、`wb_replay`、`wb_testkit` 独立 crate**（装配在 `wb_app`；回放归 `wb_save`/`wb_headless`；测试夹具 dev-only）。下表逐行引 `〔R0:C-03/CRATE-xx〕`（`xx` 为范围占位 01…14，实际逐行写具体编号）：

| 编号 | crate | 层 | 职责（权威口径） | 允许依赖（直接） | 禁止依赖/边界 | owner |
|---|---|---|---|---:|---|---|
| `C-03/CRATE-01` | `wb_core` | L0 | `Tick`、`Handle`、`PermId`、`SystemId`、`splitmix64`/PCG32/xoshiro、`derive_seed`、整数定点、`blake3` 包装、`OrderKey`、固定大小容器 | 仅 `std`/`core`（+哈希/序列化基础库，不含引擎） | 任何领域 crate、引擎、网络、存储、IO | 内核 |
| `C-03/CRATE-02` | `wb_api` | L1 | 稳定纯类型契约：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent`、`Command`/`CommandBatch`、`StateHash`、`SnapshotSource`、`SaveSectionProvider`、`HookHost`/`HookId` | `wb_core` | 一切引擎/网络/存储/模拟实现 crate；不得出现 `bevy_*`、`wb_sim` 类型或可变世界引用 | 02/内核 |
| `C-03/CRATE-03` | `wb_data` | L1 | 内容 schema 与原型库（`CreatureDef`、`SpeciesPrototype`、`RuleDef`、`Reaction`、`PowerDef`、`BiomeDef`、`good/recipe` 等）、`validate()`、`data_hash`、`freq.ron` 解析、`ContentDiagnostic`+未读字段审计、稳定内容 ID、`schema_version`、`content_hash` 分层、闭集 Patch、加载阶段 0–5；**I-02 B0 权重/效用/参数表**（`weights.ron`）；**I-03 P0/P1** | `wb_core`、`wb_api` | 不依赖 `wb_world`、`wb_sim`、`wb_render`；加载期不持世界；不用 `bevy_asset` 作内容主加载器；不实现脚本层 | 内容 |
| `C-03/CRATE-04` | `wb_path` | L2 | A* `poll`、流场、8×8 CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存 | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_world`**（以 `PassGrid` 只读适配解耦）；不直接写世界；不依赖渲染/模拟 | 09 |
| `C-03/CRATE-05` | `wb_world` | L2 | 世界地图与字段（`TerrainBase`/`ChunkHot`/`ChunkWarm`/`EcoDynamic`/`ElemChunk`）、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`shadow`、`wb_world::elem` | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_sim`、`wb_path`、`wb_save`、`wb_render`、`bevy_*`**；不读镜头；不得反向依赖实体表 | 03/04/19 |
| `C-03/CRATE-06` | `wb_script`（**保留名，不创建**） | —（保留） | **保留名、不创建**；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/订阅点 H01–H19）；I-01 裁决 B adopted、C-lite/D deferred；不公开 ABI、不承诺兼容；重访条件见 I-01 verdict | 若未来重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | **当前不存在该 crate**；不得出现在 `wb_sim`/`wb_app`/`wb_headless` 依赖；不直接改世界、不持实体引用、不进每 tick 核心循环（D-09/C-04） | 23/20（保留） |
| `C-03/CRATE-07` | `wb_mod` | L2 | Mod 清单/依赖图、内容 overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data` 编解码、SystemId 分配表（0x8000–0xFFFF）、事务式启用 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim` 内部、`bevy_*`；不改世界 | 23 |
| `C-03/CRATE-08` | `wb_render` | L2 | Bevy 视图层：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染（`wb_render::ui`）、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（Bevy 版本见 `C-03/BEVY-01`） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 10/11/25 |
| `C-03/CRATE-09` | `wb_sim` | L3 | 八阶段模拟内核：命令、环境/CA/元素、感知、规划、裁决、移动/保管/战斗、周期、事件；显式 SoA 列+世代槽位+稳定 ID；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | **不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；不做磁盘 IO/网络/LLM | 02/内核 |
| `C-03/CRATE-10` | `wb_save` | L3 | 段 0–22 编解码、TOC/校验、压缩、迁移、`world_hash`/`PartsHash`/`StateHash` 实现（经 `wb_api::SaveSectionProvider` 取段） | `wb_core`、`wb_api`、`wb_world`、`wb_data` | **不依赖 `wb_sim` 实现**；不依赖 `bevy_*`；不调用模拟可变接口 | 12 |
| `C-03/CRATE-11` | `wb_net` | L3 | 传输抽象、会话、`CommandSequencer`、`SnapshotService`、消息编解码、Epoch 门控、重连 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部（快照经 `wb_api` trait）；不得被 `wb_sim` 依赖；不依赖 `bevy_*` | 23 |
| `C-03/CRATE-12` | `wb_narrative` | L3 | 叙述层：`TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、`NarrativeScheduler`、模板 fallback；默认 feature 关闭 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部、`bevy_*`；只经 `wb_api` 交互；不持世界锁 | 24 |
| `C-03/CRATE-13` | `wb_app` | L4 | Bevy 应用：窗口、输入、UI、渲染装配、音频、线程桥、可见档位实体→Bevy 实体映射（ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`（启动/驱动单模拟线程）、`wb_save`、`wb_render`；按 feature：`wb_mod`、`wb_net`、`wb_narrative`（**不含 `wb_script`**） | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟 | 02/10/11 |
| `C-03/CRATE-14` | `wb_headless` | L4 | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/生成与存档校验；`wb_headless bench` 是唯一验收入口 | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`、`wb_narrative`、`wb_mod`（**不含 `wb_script`**） | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | 13/14 |

**允许依赖图（`〔R0:C-03/CRATE-* 允许依赖图〕`；箭头＝依赖，向下不可回指，CI `cargo tree` 双向门禁）**：

```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_* =0.20.1）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（实现方 wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/mod）
（保留名 wb_script：不创建、不在依赖图内；若未来重访通过，仅 wb_core+wb_api，由 wb_app/wb_headless 以 feature 注入）
```

**依赖与版本门禁（写进 CI 与 `verify`；`C-03/CRATE-15`、`C-03/BEVY-01`、`C-03/ENV-01`）**：

```bash
# 1) 内核零引擎/零扩展：下列 grep 必须为空
cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu|wb_net|wb_script|wb_mod|wb_narrative' && exit 1
# 2) 视图/存档不依赖模拟实现
cargo tree -p wb_render -e normal | grep -E 'wb_sim|wb_save|wb_world' && exit 1
cargo tree -p wb_save -e normal | grep -E 'wb_sim' && exit 1
# 3) wb_script 为保留名：不得出现在任何 crate 的依赖中
cargo tree --workspace -e normal | grep -E 'wb_script' && exit 1
# 4) 上述门禁任一失败即 FAIL（GATE-02）
```

- **Bevy 版本**：精确锁 `bevy = "=0.20.1"` 并提交 `Cargo.lock`；仅当已有按 0.18 动工的代码、或 0.20.1 API/生态出现阻塞（如 `bevy_ui`/子 crate 拆分实测失败）时，精确锁 `=0.18.1` 并在蓝图 02/10/11/17/25 章标注（`C-03/BEVY-01`、`R0-DEC-02`）。**新仓库尚未动工，视觉层 crate 目前为占位**。
- **工具链与构建**：Rust **1.100.1**、edition **2024**、`rust-version = "1.100"`、`resolver = "3"`；release `lto=thin`、`codegen-units=1`、`panic=unwind`、核心 crate `overflow-checks=true`；`#![forbid(unsafe_code)]`（计数分配器仅 dev harness）；禁用 `-C target-cpu=native`；`bincode`、`rand` 不进内核（`C-03/ENV-01`）。
- **依赖门禁随 R0 冻结**：`wb_world` **不再依赖 `wb_path`**（VR-22）——`PassGrid` trait 定义在 `wb_path` 侧，`wb_world` 只提供 `PassGrid` 实现所需的只读适配；`wb_save` 新增对 `wb_world`/`wb_data` 的依赖（段 18 写 `ChunkHot`/`ElemChunk`）；`wb_net`/`wb_narrative` 依赖 `wb_save`；`wb_api` 只依赖 `wb_core`；`wb_data` 依赖 `wb_core + wb_api`。

### 3.3 一次 tick 的八阶段数据流

`〔R0:C-02/STAGE-01…08、STAGE-IO〕`：单步固定 **8 个模拟阶段**（`Phase::Command → Environment → Perception → Planning → Adjudicate → Move → Cycle → Event`）＋末尾 **`Publish` I/O 子步**（不是第 9 个模拟阶段；PB §3.3/旧 02 §4/13 §1.4 的 9 行只是预算行/子步映射，不得写成“9 阶段”）。阶段 1/5/6/7/8 串行唯一写者；阶段 2/3/4 可分区并行但必须“只读输入→分区私有缓冲→固定顺序合并”。模拟线程独占 `World`，`wb_app` 以 `FixedUpdate` 累积固定步（最多追赶 `MAX_TICKS=40`，`MAX_REAL=0.25 s`，`01-ashfolk:src/simulation/simulation.ts:45-46`）。

| # | 阶段（R0 v0.3.1 名称） | 并行性 | 允许工作与写入者（权威口径） | 主要输出 |
|---|---|---|---|---|
| 1 | `Phase::Command` 命令 | 否（按 `seq` 串行） | 命令去重/`epoch` 作废、神力/编辑命令、时间轮 `pop_due`、延迟命令入队 | 命令日志、回执队、待应用命令 |
| 2 | `Phase::Environment` 环境 | 按空间块（rayon）；2b 独立子步 | 2a：火/水/气候/天气/灾害/植被/生态地表/风场（`WIND`）/积分；2b：元素与粗格空气/热场；非活跃块积分 | 热层/暖层脏格、元素层、`Burns`、气候场、`dirty` |
| 3 | `Phase::Perception` 感知 | 是（按分区，只读→分区缓冲） | 空间桶/视线/听觉/事件线索→`Cue`/`Observation`；Belief 更新 | 分区 `Cue`/`Observation` 缓冲 |
| 4 | `Phase::Planning` 规划 | 是（按分区，只读→分区缓冲） | 效用/Job 选择、转向、路径请求消费（预算内）、决策边界端口（保留） | 分区 `Intent` 缓冲、路径请求进度 |
| 5 | `Phase::Adjudicate` 裁决 | 否（串行，`OrderKey` 全序） | 可行性/冲突/抢占/目标占用检查；`OrderKey(tick, phase, priority, id)` | 裁决后的 `Intent`/命令队列 |
| 6 | `Phase::Move` 移动/保管/战斗 | 否（串行） | 位置提交、`custody::transfer`、工单执行提交、战斗与死亡事务、`DeferredOps` 应用 | 已提交事实、回执、实体表变更 |
| 7 | `Phase::Cycle` 周期 | 否（内部可按分区/聚落并行，写者唯一或分区隔离） | 分频系统：生态 4/植被 10/家庭 8/聚落 16/经济与政权 40/季节 100/年 400 等；`EVO` 默认关 | 派生量、议案、市场、外交/战争、结算事实 |
| 8 | `Phase::Event` 事件 | 否 | 事实归档、编年史、统计、哈希、快照差量编码；末尾 I/O 子步 `Publish` | 事件日志、`FrameDelta`、存档触发、发布快照 |
| — | `Publish`（I/O 子步，`STAGE-IO`） | 主线程/视图线程读 | 只发脏 ID/三缓冲差量；可并行于下一 tick 模拟（只读快照） | 视图快照、`FrameDelta` |

**阶段边界规则（R0 §2.1）**：① 阶段 3/4/6 禁止增删实体，派生/销毁写 `DeferredOps`，阶段 6 末或阶段 8 统一应用；② 阶段 6 的提交在阶段 7 可见，跨阶段传递只能在阶段边界；③ 阶段 2 并行是块级“只读上一 tick 完整状态→写本块新值”；阶段 3/4 并行按固定分区合并（`PARTS=16` 不随线程数变）；④ 任何阶段不得读渲染镜头决定模拟；⑤ 发布不是第 9 个模拟阶段。`SystemId` 名称/数值只认 `〔R0:C-02/SYS-*〕` 全表（如 `FIRE`=0x0010、`WIND`=0x008B、`WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM/RELATION/MOOD/REPRO` 为 v0.2 补登；`BATTLE` 已拆为 `COMBAT` 0x0052 阶段 6＋`WAR` 0x006B 阶段 7），不得自造 `WorldGen/Elem/BATTLE/LIFE/Rule` 等名（VR-07）。

**单步预算（1024² 默认档，`〔R0:C-04/STG-*〕`，v0.3.1 “常规/峰值”两列；`[设计冻结]` 非达标实测；GAP-P17 已按 `§4.2.1` 关闭）**：

| 编号 | 阶段/子项 | 512² 峰值 | 1024² 常规 | 1024² 峰值 | 2048² 峰值 | 状态/依据 |
|---|---|---:|---:|---:|---:|---|
| `C-04/STG-1` | 1 Command | 0.02 | 0.02 | 0.05 | 0.10 | 引用 PB §3.3＋比例外推 `【推算】` |
| `C-04/STG-2A` | 2a Environment（火/水/天气/灾害/气候/积分/风场） | 0.15 | 0.30 | 0.60 | 0.60 | 常规活跃块 0.3–0.6 ms（EV-P03 动态 0.408、EV-P05 8T 全图 0.404、笔刷 0.080）；**全图 1.79 ms（EV-P01）禁止常态**；>0.60 触发 `DEG-01` |
| `C-04/STG-2B` | 2b Environment（元素层＋粗格空气/热场） | 0.25 | 0.25 | 0.50 | 1.50 | `[推算，待实测 GAP-P15]`；活跃元素格 ≤64k/tick、粗格 ≤16k/tick（`ENV-02`） |
| `C-04/STG-2` | 2 Environment 合计 | 0.40 | 0.55 | 1.10 | 2.10 | 2a+2b |
| `C-04/STG-3` | 3 Perception | 0.35 | 0.40 | 0.70 | 1.50 | 须感知分频 2–4、每 tick 查询 ≤1,500 次、CSR 桶；EV-P08 1.03–1.11 µs/次；`[推算]` |
| `C-04/STG-4` | 4 Planning（AI/规则/路径共享） | 0.50 | 0.50 | 0.80 | 1.80 | `=4u+4p`；峰值 0.80＝规则/效用 ≤0.30＋路径峰值 0.50；常规 0.50＝0.20＋0.30 |
| `C-04/STG-4U` | 其中 4u 效用/规则/Job 选择 | 0.15 | 0.20 | 0.30 | 0.40 | `[待实测 GAP-P09]` |
| `C-04/STG-4P` | 其中 4p 路径（`PATH`/`PATH_TIE`） | 0.35 | 0.30（摊销 0.20–0.40） | 0.50（峰值上限/硬守卫 ≤1.00 ms P95） | 1.40 | **PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫**；常规 0.20–0.40 摊销；>0.40/0.50 节流分帧，>1.00 熔断（`DEG-03/04`） |
| `C-04/STG-5` | 5 Adjudicate | 0.10 | 0.15 | 0.25 | 0.40 | 2,000 意图稳定排序 <0.05 ms `【推算】` |
| `C-04/STG-6` | 6 Move（移动/保管/战斗/Deferred） | 0.20 | 0.25 | 0.40 | 0.70 | EV-P09 46.6 ns/op → 2,000 移动 ≈0.093 ms、10,000 ≈0.47 ms（实测外推） |
| `C-04/STG-7` | 7 Cycle | 0.18 | 0.20 | 0.30 | 0.70 | EV-P15 调度 0.103 ms/百万到期；实体工作量 `[待实测 GAP-P09]` |
| `C-04/STG-8` | 8 Event（归档/哈希/存档编码，不含磁盘） | 0.10 | 0.10 | 0.15 | 0.30 | `[待实测 GAP-P18]` |
| `C-04/STG-PUB` | Publish I/O 子步 | 0.15 | 0.15 | 0.25 | 0.40 | 主线程快照同步 ≤1.5 ms 另计 |
| `C-04/STG-SUM` | **单步合计** | **2.00 ms** | **2.32 ms** | **4.00 ms** | **8.00 ms** | 峰值＝P95 目标（1024² P99 ≤8 ms）；常规留约 1.68 ms 余量；验收只认 `wb_headless bench`（GAP-P18） |

> 旧口径（PB §3.3 原 9 行：0.30/1.00/0.80/0.25/0.60/0.40/0.20/0.40、2b 单列 0.5–0.6、总 4.5–4.6、planning“路径 ≤0.50”旧写法）**已 deprecated**；本册不再复述旧分配。降级触发见 `〔R0:C-04/DEG-01…07〕`：2a>0.60 或活跃块 >10% → 脏块跳过→8T 并行→分帧；2b>0.50 或元素格 >64k → 按块轮转欠账 `elem_backlog`；路径 >0.40/0.50 节流、>1.00 熔断；4U>0.30 或 4U+4P>0.80 或评估 >20k/tick → 低优先级 deferred（可见）；整步滚动 120 帧 P95 >4.00×1.25 持续 3 s → 质量档位降一档。任何降级不静默丢步，未完成写 `deferred/backlog` 计数（墙钟不决定单步结果，`R0-DEC-13`）。

### 3.4 接口契约草图（`wb_core` / `wb_api` / `wb_sim` 门面）

以下按 `〔R0:C-03/TYPE-01…22、C-02/HASH-01〕` 给出**接口草图**（公共字段以 R0 为准，可加私有辅助，不得改公共字段含义；旧名如 `SnapshotView`/`Delta`→`WorldView`/`FrameDelta`、`GameCommand`→`Command`、`ScriptHost`→`HookHost`（脚本端口保留）标 deprecated 别名，走 `WB_API_VERSION`）：

```rust
// ── wb_core（C-03/CRATE-01；C-02/HASH-01）────────────────────────────────
pub struct Tick(pub u64);
pub struct PermId(pub u64);             // 永久稳定 ID（实体/人/物），进 OrderKey 兜底与随机 entity 键
pub struct SystemId(pub u16);           // 全项目只在 wb_core::sys 定义一次（〔R0:C-02/SYS-*〕）
pub struct OrderKey { pub tick: u64, pub phase: u8, pub priority: u16, pub id: u64 } // 全序（tick, phase, priority, id；〔R0:C-03/ID-04〕）

/// 唯一派生入口：salt 是固定标签（SaltTag as u64），不是计数器；同次调用多次抽样由 Rng 内部状态推进。
pub fn derive_seed(seed: u64, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64 { /* splitmix64 四次 */ }
pub fn stream(seed: u64, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> Rng { /* Rng { s: derive_seed(..) } */ }

// ── wb_api（C-03/CRATE-02；TYPE-01…22）──────────────────────────────────
pub const WB_API_VERSION: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Issuer { Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay }
pub struct Command { pub seq: u64, pub commit_tick: Tick, pub issuer: Issuer, pub kind: CommandKind }
pub struct CommandBatch { pub head: BatchHeader, pub commit_tick: Tick, pub cmds: Vec<Command> }

pub struct Intent {
  pub actor: PermId, pub kind: IntentKind, pub target: Option<TargetRef>,
  pub priority_class: u8, pub deadline_tick: Tick,
}
pub enum IntentKind { Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal } // 白名单

pub struct FrameDelta {
  pub epoch: u64, pub seq: u64, pub prev_seq: u64,
  pub from_tick: Tick, pub to_tick: Tick,
  pub dirty_chunks: Vec<ChunkDelta>, pub entity_changes: Vec<EntityDelta>, pub fx: Vec<FxEvent>,
}

pub trait ViewSource {                    // 模拟→视图/存档/网络的唯一只读入口
  fn snapshot(&self, tick: Tick) -> Arc<WorldView>;
  fn frame_delta(&self, since_seq: u64) -> Option<FrameDelta>;
  fn epoch(&self) -> u64;
}
// WorldView：只读分页查询 tile(cell)/entity(id,kind)/in_rect/in_radius/settlement_summary/visible_chunks；
// 不返回内部容器引用，禁止 &mut。
pub struct Observation {                  // 脚本/AI 决策输入（只读快照；D-09）
  pub self_view: EntityView, pub cues: SmallVec<[Cue; 8]>,
  pub settlement: SettlementSummary, pub events: SmallVec<[EventRef; 4]>, pub tick: Tick,
}
pub struct PowerOp { pub power: PowerId, pub center: Cell, pub radius: u16,
  pub target: Option<TargetRef>, pub strength: u16, pub aim: Aim, pub params: [i32; 4] }
pub enum RefuseReason { OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown{until: Tick},
  TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges, InvalidParams(&'static str), NotAllowedInState }

pub trait HookHost {                      // Mod/脚本经 &WorldView + CommandOutbox + emit_intent；写世界必须走命令
  fn emit_intent(&mut self, i: Intent);
  fn emit_command(&mut self, c: Command);
  fn rng(&mut self, purpose: u32) -> Rng;
}
pub trait SnapshotSource { fn encode_snapshot(&self, tick: Tick) -> Result<Vec<u8>, SaveError>;
  fn content_hash(&self) -> [u8; 32]; fn rule_hash(&self) -> [u8; 32]; }
pub trait SaveSectionProvider { fn write_sections(&self, tick: Tick, out: &mut SectionWriter) -> Result<(), SaveError>;
  fn read_section(&mut self, id: u8, bytes: &[u8]) -> Result<(), SaveError>; }

// ── wb_path（C-03/CRATE-04）：不认 Chunk，只认 PassGrid ──────────────────
pub trait PassGrid { fn dims(&self) -> (u32, u32); fn cost(&self, cell: Cell, layer: Layer, team: TeamId) -> Option<u16>;
  fn revision(&self) -> u64; }

// ── wb_sim（C-03/CRATE-09 门面，供 wb_app / wb_headless 调用）────────────
impl World {
  pub fn step(&mut self, cmds: &mut CommandSink) -> FrameHandle { /* 8 阶段 + Publish */ }
  pub fn state_hash(&self) -> StateHash { /* world_hash + PartsHash；白名单，浮点量化 */ }
  pub fn world_view(&self, tick: Tick) -> Arc<WorldView> { /* 只读分页 */ }
}
```

**接口契约的七条纪律（R0 对齐）**：

1. **`Command` 是不可信输入**：`Command { seq, commit_tick, issuer, kind }` 是唯一世界写入口；`Issuer` 承载来源（`CommandKind` 只表示动作类型，不得用 `CommandKind{Player, Mod, Narrative, Net}` 复制来源）；单机 `commit_tick = current tick`，联机 `host_tick + D`（D=2）；重复 `seq` 丢弃并回 `Receipt::Duplicate`，非法命令回 `Refused { reason }` 并限频告警（T33、`〔R0:C-03/TYPE-06/07/15〕`）。
2. **`Intent` 是白名单**：`Intent { actor, kind, target, priority_class, deadline_tick }`；AI、Mod/脚本端口、联机意图共享同一枚举与同一 `can_*` 复核；`priority_class/deadline_tick` 供阶段 5 抢占（`〔R0:C-03/TYPE-14〕`）。
3. **`Observation`/`WorldView` 只读且带视野**：`ViewSource` 是模拟→视图/存档/网络的唯一只读入口，不暴露 `&mut World`；`WorldView` 不返回内部容器引用；`Observation` 只给自身视图、半径内线索、聚落摘要、订阅事件（`〔R0:TYPE-02/03/13〕`）。
4. **`FrameDelta` 不可变、只含脏 ID**：`prev_seq != applied` 触发完整 `WorldView` 快照（三缓冲/`ArcSwap`）；稳态走差量；`FrameDelta` 字段表单一数据源（`〔R0:C-03/TYPE-01〕`）。
5. **随机只走 `derive_seed`/`stream`**：`salt: u64` 是固定 `SaltTag` 而非计数器；`entity` 用 `PermId`，批次/全局动作（如 `WEATHER`/`WIND`）用 0；`world_hash` 只吃热层、已分配暖层、稳定 ID 与定点化字段（`〔R0:C-02/HASH-01〕`）。
6. **存档经 `SaveSectionProvider`/`SnapshotSource`**：`wb_save` 只依赖 `wb_api` trait 取段，不依赖 `wb_sim` 实现（`〔R0:TYPE-18/20、SAVE-00…22〕`）。
7. **`HookHost`/`HookId` 为扩展唯一端口**：Mod/脚本只能经 `&WorldView` + `CommandOutbox` + `emit_intent`/`emit_command` 交互，写世界必须走命令；`wb_script` 保留名、不创建，H01–H19 订阅点与 `SYS-0004`/`BUD-SCRIPT`/`GATE-13` 均标保留（`〔R0:TYPE-19、CRATE-06、C-04/GATE-13〕`）。

### 3.5 六层职责边界速查

| 层 | 负责 | 不负责 | 失败模式 | 首要验收（R0 门禁） |
|---|---|---|---|---|
| 数据定义层 `wb_data`（CRATE-03） | 内容与配置的唯一声明处；加载阶段 0–5 解析/继承/校验/指纹；`freq.ron`/`weights.ron`；`ContentDiagnostic`+未读字段审计 | 不执行规则；不读渲染状态；不用 `bevy_asset` | 原型失败仍注册；未读字段静默忽略；`serde(default)` 当迁移 | `validate-content --strict`；未读字段 0；坏原型带行号拒绝 |
| 模拟内核 `wb_core`+`wb_api`+`wb_world`+`wb_path`+`wb_sim` | 唯一权威状态与全部规则裁决；无头可跑；`wb_api` 纯类型契约 | 不依赖引擎/UI/文件系统；不显示；不持可变世界引用 | 每 tick 全量扫描；顺序隐式；全局可变单例；越权写列 | `cargo tree` 门禁（GATE-02）；`size_of` 断言（GATE-01）；同种子 2000 tick 哈希一致+1T/8T 一致（GATE-03）；单步 P95 ≤4 ms 峰值（GATE-09） |
| 调度层（内嵌于 `wb_sim` + `wb_data` 配置） | 8 阶段+`Publish`；分频注册表；哈希错峰；时间轮 4096 桶；固定工作量预算状态机；LOD 四档；暂停/倍速语义 | 不按墙钟决定结果；不按相机决定模拟档位；不自造 `SystemId`/周期 | 同时刻尖峰；相位 `rand()%N`；倍速放大 dt；`sleep` 延迟 | 倍速 1/2/4/8 同终态；暂停/恢复 tick 计数不丢；固定工作量完成条件（预算=验收目标，`R0-DEC-13`） |
| 表现与交互层 `wb_render`+`wb_app`（CRATE-08/13） | 输入→命令、`ViewSource`→画面、插值、相机、UI（`wb_render::ui`）、调试面板（egui 仅 debug） | 不写世界列；不消耗模拟随机；不创建游戏逻辑；不把镜头送入模拟 | 渲染字段与模拟脱节；后台线程建 GPU 资源；暂停丢输入 | headless 与 app 同种子哈希一致；帧时间不随模拟倍速波动；截图/像素相机测试（GATE-12 待激活） |
| 持久化层 `wb_save`（CRATE-10） | 段 0–22 编解码、TOC/`section_hash`/footer `file_hash`、压缩、迁移、`StateHash` 实现；回放日志 | 不依赖 `wb_sim` 实现；不重算历史评语；段 0–22 之外不自造段号（23–28 作废） | 全量重载周期快照；`serde(default)`；无版本号；读档半状态覆盖原档 | 中点存读等价（GATE-05）；旧档金样升级；8 种损坏变体拒绝且原档不变；存档体积（GATE-11） |
| 工具与 Mod 层 `wb_headless`/`wb_mod`/`wb_net`/`wb_narrative`（+保留 `wb_script`） | 无头 CI/基准/`bench` 唯一验收入口；overlay 五阶段与事务启用；锁步与快照交接；叙事外挂（默认关） | 不绕过 `Command`/`Intent`；不改内核列；默认关闭；`wb_script` 不创建 | 脚本直写世界（重访前不应存在）；Mod 半加载；网络周期性全量快照；LLM 直接写状态 | 无 `wb_script` 依赖（GATE-02/GATE-13 保留门禁）；Mod 冲突启动失败；锁步 2 实例失步定位；LLM 录制回放 strict（GATE-15） |

### 3.6 从架构图到代码结构的映射

```text
newworldbox/
├─ Cargo.toml                  [workspace] members = crates/*（13 active + reserved 1）
├─ rust-toolchain.toml         Rust 1.100.1、edition 2024、resolver = "3"（〔R0:C-03/ENV-01〕）
├─ crates/
│  ├─ wb_core/                 Tick/Handle/PermId/SystemId / OrderKey / splitmix64/derive_seed / 定点 / 错误
│  ├─ wb_api/                  纯类型契约：Command/Intent/Observation/FrameDelta/ViewSource/WorldView/PowerOp/HookHost…
│  ├─ wb_data/                 RON 原型库 + validate + ContentDiagnostic + data_hash + freq.ron + weights.ron
│  ├─ wb_world/                ChunkHot(16 B/格 TerrainBase) + EcoDynamic/TerritoryChunk + elem + 生成管线 + 气候
│  ├─ wb_path/                 PassGrid trait + 8×8 CSR 桶 + 分区连通 + A*::poll + 流场 + PathQueue
│  ├─ wb_sim/                  phases/ · roster/ · ai/ · jobs/ · events/ · macro/ · rtsim/ · lods/ · hooks/
│  ├─ wb_save/                 段 0–22 编解码 + TOC/footer + migrate + replay + StateHash
│  ├─ wb_mod/                  overlay 五阶段 / ModEnablePlan / 钩子登记表 / SystemId 分配
│  ├─ wb_net/                  CommandSequencer / SnapshotService / Epoch / 重连（P2）
│  ├─ wb_narrative/            模板叙事 / LLMGateway / NarrativeRecord / ExternalInput（默认关）
│  ├─ wb_render/               分块瓦片 / sprites / lighting.wgsl / pixel camera / overlays / ui
│  ├─ wb_app/                  Bevy 0.20.1 App / Input→Command / SnapshotSync / 音频 / egui(debug)
│  ├─ wb_headless/             CLI: bench / replay / net-loopback / serve / validate-content / migrate-samples
│  └─ wb_script/               （保留名，不创建；仅 wb_api 端口预留）
├─ assets/                     PNG/图集/字体/音频 + data/*.ron + data_hash
├─ tools/                      图标烘焙、图集打包、地图预览、调色板检查、gen-docs、离线权重调参（I-02 B0）
├─ docs/                       蓝图 28 章 + R0 契约 + 证据台账 + 经验大全
└─ .agents/notes/              决策笔记（write-notes-like-deepseek）
```

新增系统时的**准入清单**：先在 `〔R0:C-02/SYS-*〕` 取未用号（不得自造名/号）；在 `wb_data` 的 `freq.ron` 加 `FreqSpec`（周期/相位/依赖阶段/预算键）；声明读写列与唯一 `owner`（`〔R0:C-01/H-*〕`）；写三组测试（触发/阻止/边界，铁律 6）；补性能预算与基准档；若新增每格字段，先走 R0 变更流程（§5.3）+ 改 `FieldDef` 注册表与 `size_of` 断言（A-01）。

## 4. 三种规模原型

### 4.1 为什么用三种规模原型而不是一种

“原型”在这里指**规模画像（archetype / profile）**——不同地图、人口、内容与部署目标下的推荐配置与取舍。项目群证明：同一种架构在不同规模下的瓶颈完全不同，拿小规模替大规模说话是 43 个项目中最常见的误判（专题 11 避坑 19；“前作 512² 能跑、2048² 崩”）。本册定义三种规模原型，并约定：**任何实现先声明自己当前处于哪一档**；蓝图性能数字必须带“地图档 × 人口档 × 内容档”三维（研究 `research-sim-ai-pathfinding-perf.md` §0）。

内容档（用于预算与基准，专题 11 S4）：**C0** 40 物种 / 1k 规则；**C1** 150 物种 / 5k 规则；**C2** 300 物种 / 10k 规则。地图档：**S** 512²、**M** 1024²（默认）、**L** 2048²（压力档）。内容规模化门槛（M-01）：物种 40 → ≥120 → 300–500；规则 20k–50k。人口档（`〔R0:C-04/TIER-01…05〕`）：小档 512² ≤500 具名 + 5,000 统计群体；默认档 1024² ≤2,000 具名 + 20,000 统计群体；大档 2048² ≤8,000 具名 + 80,000 统计群体；压力档 2048² ≤20,000 具名 + 200,000 抽象人口（仅本档显式标注）。默认档称为“统计群体（单位）”，不用“抽象乡民”。

### 4.2 轻量 2D 瓦片原型（Light 2D Tile）

- **定位**：原型验证、浏览器/低配机可运行、单机小图；用于验证“生成—渲染—输入—一个可解释个体”的垂直闭环，不追求文明与规模。
- **规模**：512² 及以下（或 256² 快速迭代）；≤500 具名 + 5,000 统计群体单位；内容档 C0；地图全量常驻内存。
- **数据与时间**：场层 32×32 分块 SoA（16 B/格；512² = 4 MiB）；简单实体层（百级实体可按域列式表或普通 SoA）；固定 10 Hz 单线程，**不上 rayon**、不上预算状态机（工作量 <0.3 ms 时并行不划算——原型实测雨天 300 活跃块 8 线程仅 1.9×，`prototype-results.md` 结论 2）；火/水用活跃集 + 双缓冲即可。
- **AI 与寻路**：可见个体 ≤500，效用评分 + `Job` 状态机；空间索引用固定 8×8 桶；寻路只做短距 A*（原型实测 256² 短距 median 8.6 µs、p95 27.8 µs；长距 median 381 µs 仍可接受但不上共享流场），无分区粗图。
- **表现**：Bevy 内置 `Sprite`/`TilemapChunk` 起步；自研像素相机（约 150 行）；单 pass 光照可后置；无 LOD（或仅渲染 LOD）。
- **参考项目**：`01-ashfolk`（640²、10 Hz、Worker 隔离、typed-array SoA、`CellSet` 活跃集、每刻 32 行地表，`src/world/cell-set.ts:3`、`src/simulation/tick.ts:1-3`）；`02-gaia-maker`（128×64、单 `Planet` 资源 + 阶段函数 + 双缓冲，`src/planet/mod.rs:135`、`src/planet/heat_transfer.rs:53-102`）；`21-sandspiel`/`22-sands-of-rust` 作为“像素格 CA 的极简边界”参照（4 B/单元、写戳/BCA 四相位），但**不作为主要架构**（A-02）；`05-stella-dei` 作反面：模拟内嵌 GL 调用导致无法无头（专题 19 T135）。
- **明确不做**：城市经济、政体、Auto-Evo、离屏 rtsim、Mod 脚本 VM、联机；不做落沙像素主玩法。
- **验收（建议）**：生成 512² 结果同种子逐字节一致；固定种子 2000 tick 两次运行 `world_hash` 一致；按 `PERF_BUDGET.md` §3.7 小档：512² / 500 具名 / 5,000 群体单位，单步 P95 ≤2 ms（P99 ≤4 ms）、稳态内存上限 ≤192 MiB（实际地形 5–6 MiB）、存档 ≤2 MiB、内容档 C0；单文件可离线运行（若走 Web 则 Worker 单在途背压，`01-ashfolk:src/workers/simulation-worker-api.ts:20-25`）。
- **常见坑**：把 512² 的全量扫描习惯带进 1024²；在 `FixedUpdate` 用 `Time<Real>` 自门控（`02-gaia-maker:src/manage_planet.rs:79`）；每瓦片一个 GameObject（`10-project-porcupine`）；把“每 tick 扩散一格”直接写进 CA 而不做尺度换算（A-03）。

### 4.3 中型殖民地原型（Medium Colony，本作默认档）

- **定位**：《新世界盒》的**默认目标档**——单机、桌面、可回放、可存档、可扩展到内容爆炸的正式形态。
- **规模**：1024²（1,048,576 格；16 B/格 = 16 MiB 热层）；2,000 具名（`PermId` 永久编号）+ 20,000 统计群体（GroupAgent/LOD2 单位）；内容档 C1（150 物种/5k 规则）；默认 `P0–P1` 阶段目标。
- **数据与内存**：三层混合（`research-sim-ai-pathfinding-perf.md` §1.1）：场层 32×32 分块 SoA（`TerrainBase` 16 B + 按 64×64 懒分配的 `EcoDynamic` 2–3 B/格 + 按活跃 32×32 块分配的 `ElemChunk` 4 B/格）；实体层分域列式表（`Roster`、`Fauna`、`Items`、`Jobs`、`BuildSites`、`Settlements`、`Realms`…）+ 稀有组件旁表（`MythState`、`Inventory`、`BeliefStore`、`Wound`、`Pregnancy`）；视图层 Bevy ECS 仅映射可见/近景实体。
- **时间与调度**：10 Hz 固定步、8 阶段；阶段 2/3/4 用 rayon 固定分区 `PARTS=16`；分频注册表 `freq.ron`（`FreqSpec`：系统/周期/相位盐/依赖阶段/预算键；〔R0:C-02/FREQ〕）；时间轮 4096 桶＋溢出表（覆盖 10.24 年；〔R0:C-02/WHEEL-01〕）；重系统（流场、寻路、年度结算）走同线程固定工作量预算状态机；LOD 四档 `Loaded / Settled / Periphery / Background`（D-02），由逻辑状态决定、随存档保存，跨档保持稳定 ID 与守恒闸门（流入/流出/补算，专题 05 避坑 9）。
- **AI 与寻路**：可见个体 ≤2,000：效用/权重选择 + 纯数据 `Job`（阶段枚举）+ 按 `JobKind` 分桶 driver + 声明式预留三件套（`item/spot/in-transit`，TTL，先匹配后移除）；宏观/离屏角色：考虑式人生事件（带冷却/互斥/候选索引/`parent_seq`，否决算术平均 + ≥0.5 阈值 + 加权抽 1）；寻路：8×8 空间桶 CSR + 32×32 分区连通 + Portal 粗图 + 分帧 A*（384/2048 扩展预算）+ 共享目标流场（`PathQueue` 1.0 ms/tick P95 为峰值上限/硬守卫，常规 0.20–0.40 ms 摊销，`GATE-08`；D-06）；影响图只做打分与 12 向 steering，不进寻路代价。
- **性能预算（默认档，`〔R0:C-04/STG-*〕` v0.3.1 常规/峰值两列，`[设计冻结]` 非实测）**：1024² 单步常规 2.32 ms / 峰值 4.00 ms（P99 ≤8 ms）；2a Environment 0.30/0.60 + 2b 元素层 0.25/0.50（合计 0.55/1.10；2a 全图 CA 1.79 ms 禁常态，EV-P01）；Perception 0.40/0.70；Planning 0.50/0.80（常规 4u 0.20+4p 0.30；峰值 4u 0.30+4p 0.50）；Adjudicate 0.15/0.25；Move 0.25/0.40；Cycle 0.20/0.30；Event 0.10/0.15；Publish I/O 子步 0.15/0.25。`alloc_per_step.p95 == 0`；稳态内存上限 ≤512 MiB（实际地形 18–22 MiB，内存不是瓶颈，`PERF_BUDGET.md` §3.1）；默认档存档 ≤8 MiB（须先对 16 MiB 热层做 RLE/分块压缩，GAP-P13）；存档 10 万实体列编码 1.22 ms / 解码 1.38 ms（EV-P14，手写列式 vs serde+bincode 1.54/2.32 ms）；并行 8 线程对全量 CA 4.65–5.25× 且与串行逐字节一致（EV-P05）；工作量 <0.3 ms 的阶段不上 rayon（EV-P06）。旧 PB §3.3 九行（0.30/1.00/0.80/0.25/0.60/0.40/0.20/0.40、2b 0.50–0.60 单列、总 4.5–4.6、感知 1.00 等）**已 deprecated（R0 v0.2/v0.3/v0.3.1）**，本册不再使用。
- **参考项目**：`06-rim-rs`（引擎无关 `Sim` + 固定阶段 + XML Def/ThinkTree + Bevy 前端只读，`crates/rimworld_sim/Cargo.toml:9-14`、`sim.rs:729`）；`14-space-station-14`（定向事件 + 分发表 + 原型库 + 同线程 3 ms 预算状态机，`EntityEventBus.Directed.cs:533`、`AtmosphereSystem.Processing.cs:620`）；`16-veloren`（在场 ECS + 离屏 rtsim 双轨、稳定 `ActorId`、`(seed+tick)%10` 错峰，`rtsim/src/lib.rs:56-65`、`rule/npc_ai/mod.rs:97`）；`23-thrive`（纯模拟 ECS + 仅视觉投影“同一定义复用三态模拟”，`WorldSimulation.cs:36`、`MicrobeVisualOnlySimulation.cs:12`）；`13-widelands`（时间轮命令队列 65536 桶、`src/commands/cmd_queue.h:28`）；`17-project-alice`（schema SoA + 月度交错摊日，`src/gamestate/system_state.cpp:4957`）；原型 `prototype/sim-core`（CA/空间哈希/A*/流场/存档/调度微基准）。
- **常见坑**：全图每 tick 扫描（1024² 全量 CA 1.79 ms 已占 4 ms 预算 45%，实测见 `prototype-results.md` 结论 1）；用相机决定 `update_rate`（`06-rim-rs:crates/rimworld_app/src/camera.rs:30-42` 是反例，违反 C-03）；“原槽位 SoA + 到期桶下标列表”（实测 3.09 ms/100 万，比按 `(period, phase)` 分组顺序遍历 0.103 ms 慢约 30×）；并行闭包内 `get_rng()` 或共享写（`02-gaia-maker` 反例）；把 manifest/内容原型做成数组下标引用（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`）。
- **验收**：`--threads 1/8` 与分批 1/2/5 终态 `world_hash` 一致；镜头移动/渲染开关/UI 查询不改变哈希（D9 不变量）；中点存读续跑逐字段一致；10 Hz 默认档单步 P95 ≤4 ms 且 `alloc_per_step.p95 == 0`；P0–P1 阶段核心循环无占位（V0 门）。

### 4.4 行星宏观原型（Planetary Macro）

- **定位**：大世界与长时段；用于 2048² 大档/压力档、20,000 具名 / 200,000 抽象人口（仅压力档显式标注）、代际/年度生态演化与历史叙事；不追求每实体每刻精算，而是“**具名层精算 + 离屏层聚合/积分 + 宏观批处理**”。
- **规模**：2048²（4,194,304 格；热层 64 MiB；全图 CA 单线程实测 7.74 ms/tick = 8 ms 整步预算的 96%，必须活跃块精算 + 远区积分，`prototype-results.md` 结论 1）；大档 8,000 具名 + 80,000 统计群体；压力档 20,000 具名 + 200,000 抽象人口（仅压力档显式标注）；内容档 C2（300 物种 / 10k 规则）；多聚落、多政体、跨代历史（`〔R0:C-04/TIER-03/04〕`）。
- **宏观时间**：账期月/季/年（40/100/400 tick；120 仅为 3×40 的议案类周期）批处理与入队分帧；生态用三层（D-07）：预设物种目录 + 可遗传表型变异；植被功能型 + 月度弛豫（`04-songs-of-foss` 0.005/月，约 16.7 年 e 折）+ 迟滞相变；仅离屏生态区做年度/代际 Auto-Evo-lite（Miche 生态位树硬约束剪枝 + 相对分 + 叶能量→人口；**默认关闭、零随机零副作用**（`〔R0:C-02/SYS-0076〕`），启用须入档 PRNG 子流与 `data_hash`；参考 `23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`，必须自修其非确定随机）。可选的宏观“无事件跳期”默认关闭，只对 `Background` 区域启用并带 `TICK_TRIGGERS` 保护与 `deficit` 误差补偿（专题 05 P7、`35-dfhack` 思路；草案未实测，`[推断]`）。
- **离屏与聚合**：离屏表 + 事件驱动（`16-veloren` rtsim 的 `bind::<Rule,Event>`），稳定 ID 跨档；聚合代理只作**展示与摘要**，保留成员 ID 可展开（铁律 2）；不建 `03-worlds` 式每格 `CellGroup`，不把未加载 NPC 常驻为休眠 ECS 实体（`16-veloren` 被否方案；INBOX theme-08 finding）。
- **技术要点**：冷档案分页/位压缩（`18-cataclysm-dda` `level_cache` 分层与 uniform 子地图思想）；生成期粗格气候 256²（`04-songs-of-foss` 1:15 量级降本）；世界生成固定管线 + 每步子种子（`26-worldengine` 9 阶段 100 子种子、`25-fantasy-map-generator` 46 步 `{id,run}`）；若做联机则默认主机排序锁步（D-04），`commit_tick = host_tick + D`（D=2）。
- **参考项目**：`03-worlds`（400×200 球面经纬格 + 全局事件 + 跳日期，注意其“1000 年/秒”未实测、不可作性能依据）；`04-songs-of-foss`（256² 粗格气候 + 月度植被弛豫 + 省份经度错峰槽，`sote/game/entities/world.lua:137-148`）；`16-veloren`（1024×1024 chunk、rtsim 离屏表）；`17-project-alice`（POP 数据导向 + SIMD + 730 天预模拟，`#ifdef NDEBUG` 下才是 730 天，debug 为 2 天，专题 09 纠错）；`26-worldengine`（9 阶段 + 100 子种子，`worldengine/generation.py:218-233`）；`23-thrive`（Miche Auto-Evo 与双账本）；`24-alien`（GPU 大规模生命但随机不可复现，只作对照）。
- **性能与容量（`PERF_BUDGET.md` §3.5/§3.7）**：2048² 大档（8,000 具名 + 80,000 统计群体）单步 P95 ≤8 ms（P99 ≤16 ms）、稳态内存上限 ≤1 GiB（实际地形 72–90 MiB，全暖层最坏 ≈101 MiB）、存档 ≤32 MiB；压力档（20,000 具名 + 200,000 抽象人口，显式标注）P95 ≤12 ms 尽力（P99 ≤24 ms）、内存上限 ≤2 GiB、存档 ≤64 MiB。2048² 全图 CA 7.74 ms 已占大档 8 ms 预算的 96.8%（EV-P02），必须把活跃块压到约 ≤1.3%（局部笔刷 1.3% → 0.124 ms，EV-P04）或远区积分，8 线程全量/脏块（1.38/0.982 ms）才有余量；默认档存档 ≤8 MiB 约容纳 14 万同规模实体 `[推断]`，但 1024² 热层 16 MiB 未压缩即超 8 MiB 上限，热层压缩耗时/体积未实测（GAP-P13）；压力档 20 万必须冷热分离/分页/压缩（EV-P14 结论）。
- **常见坑**：以“高 FPS”冒充倍率达标；用 512² 结果替 2048² 说话；把 Auto-Evo 非确定随机带进核心（`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`）；跳过期不补偿累计量；离屏→加载不做守恒闸门（专题 05 避坑 9）；生成期一次性算完后运行期“冻结价/冻结生态”被当成永久方案（`16-veloren` 经济运行期不 tick 是反例，D-05）。
- **验收**：2048² 压力档不崩且 `bench` 报告齐全（step_ms/phase_ms/throughput/active_chunks/alloc/mem/save）；长跑 400 步审计四账 `audit_violations=0`；离屏↔加载切换后名册/账本守恒；年度批处理不阻塞主循环（固定工作量分片）；联机若启用则两端失步可定位到“首分歧 tick + 阶段 + 实体”。

### 4.5 三档对照矩阵与选档决策树

| 维度 | 轻量 2D 瓦片 | 中型殖民地（默认档） | 行星宏观 |
|---|---|---|---|
| 地图 / 热层（16 B/格） | ≤512² / ≤4 MiB（实际地形 5–6 MiB） | 1024² / 16 MiB（实际地形 18–22 MiB，全暖层最坏 ≈25.8 MiB） | 2048² / 64 MiB（实际 72–90 MiB，全暖层最坏 ≈101 MiB；+冷分页/压缩） |
| 具名 + 统计群体 | 500 + 5,000 群体单位 | 2,000 + 20,000 统计群体 | 大档 8,000 + 80,000 统计群体；压力档 20,000 + 200,000 抽象人口（显式标注） |
| 内容档 | C0（40 种/1k 规则） | C1（150/5k） | C2（300/10k） |
| 核心循环 | 10 Hz 单线程；简单分频 | 10 Hz 8 阶段 + 固定分区 rayon（PARTS=16） | 同左 + 离屏表/积分/年度批处理/可选跳期 |
| 并行 | 不上（或仅渲染） | 阶段 2/3/4 只读并行 + 串行裁决 | 同左 + 慢作业池（可取消） |
| 寻路 | 短距 A* + 8×8 桶 | + 分区粗图 + 流场 + PathQueue | + 分层缓存/降级梯/跨档路径迁移 |
| AI | 效用 + Job + 小 FSM | + 离屏人生事件、LOD 思考频率 | + 宏观事件史 + Auto-Evo-lite + 可选 HTN 关键个体 |
| 经济/生态 | 可无经济；简单捕食/火水 | T0→T1（库存池/配方/市场），三层生态 | T2–T3（商队/税/国库），Auto-Evo-lite 可选 |
| 存档 | 简单快照 | 段目录 + 迁移链 + 备份 + 回放 | + 冷热分离/分页/压缩 + 快照 cut-over |
| 单步预算（P95） | ≤2 ms（P99 ≤4） | ≤4 ms（P99 ≤8，硬门） | 大档 ≤8 ms（P99 ≤16）；压力档 ≤12 ms 尽力（P99 ≤24） |
| 代表项目 | 01-ashfolk、02-gaia-maker | 06-rim-rs、14-space-station-14、13-widelands、23-thrive | 16-veloren、03-worlds、04-songs-of-foss、17-project-alice、26-worldengine |

**选档决策树**（按问题顺序回答）：

```text
Q1 当前阶段是否只需验证“生成→渲染→一个可解释个体”的闭环？
├─ 是 → 轻量 2D 瓦片（512²、单线程、C0）；V0 垂直切片通过后再升档
└─ 否 → Q2 是否要求 10 Hz 逐刻回放、2000 具名可点开查一生、单机桌面？
        ├─ 是 → 中型殖民地（1024²、8 阶段、PARTS=16、C1）——本作默认
        └─ 否 → Q3 是否以 2048²/200k 抽象/跨代历史/联机为主要卖点？
                ├─ 是 → 行星宏观（离屏表 + 批处理 + Auto-Evo-lite + 锁步）
                └─ 否 → 回到中型殖民地，先做内容与可玩性
Q4 某一档实测超预算时怎么办？
① 活跃集/脏块 → ② 分频 + 哈希错峰 → ③ 固定工作量预算状态机 → ④ 只读并行提交 →
⑤ 发布式流场/慢作业池 → ⑥ 才考虑 GPU 视觉层；禁止先换技术栈或砍确定性
```

### 4.6 迁移路径与重访信号

- **轻量 → 中型**：当出现“全图扫描进入热路径（单步 > 2 ms）”“需要 2000 具名可追溯”“内容 > 60 物种”任一信号，即迁移：先上活跃块 + 分频注册表，再上分区 rayon，最后上流场/分区粗图。迁移期间保留“迁移对照测试”：同种子同命令在旧/新实现下终态一致（若规则未变），否则写差异说明（DR-06）。
- **中型 → 宏观**：当 1024² 默认档稳定达标（P95 ≤4 ms）且内容档 ≥ C1，再按 §4.4 加离屏表、批处理与可选 Auto-Evo-lite；**禁止在 V0 前做 2048² 优化**（专题 20 风险 R-03：范围膨胀）。
- **降档规则**：连续两个里程碑未过规模基线门 → 先缩范围/砍内容/降低人口档，不换技术栈；换栈须提交证据笔记（性能/美术成本/迁移代价）并经 1–2 周对照原型（专题 20 里程碑门禁）。
- **重访触发**：若 1024² 实测中 ≥30% 时间耗在“多列满载 SoA 的无效读写”，或内容包要求运行时动态增删组件/系统，则重新评估在场实体子域的 ECS 方案（`hecs 0.11.4`，2 周对照原型；见专题 04 重访触发）。

## 5. MVP 路线 P0–P3

### 5.1 划分原则与与草案 M0–M14 的映射

路线分四个阶段 **P0 原型闭环 → P1 最小可玩 → P2 规模与生态 → P3 历史叙事 / Mod / 联机 / LLM**。原则来自草案 16 与前作复盘（PL-11…PL-15）：**一次只做一个里程碑；每个里程碑可玩、可测、可存档、可回退；先让一条关系完整跑通再扩内容（铁律 6）；V0 垂直切片门通过前禁止扩内容与规模**。P 阶段与草案 M 里程碑的对照：

| 阶段 | 对应草案 M | 核心新增能力 | 进入下一阶段的硬门 |
|---|---|---|---|
| **P0 原型闭环** | M0 骨架、M1 看得见的世界、M2 一个人、M3 一条关系（+M6 最小火/水/植被） | 工作区/门禁/无头；1024² 生成与渲染；名册与点选；一个可解释关系（狼追鹿/人避险）；元素稀疏层最小版 | M0 门 + V0 垂直切片门（三剧本：first-minute / first-accident / first-year，可先最小化） |
| **P1 最小可玩** | M4 一家人、M5 一条劳动链、M7 一座房、M8 走得远、M9 聚落、M10 神力与灾害（基础） | 需求/婚配/生育/死亡/迁居；工单/保管/建造/搬运；船与水域；聚落派生；神力命令化与回放；存档迁移链 | 内容门 + 存档门 + V0 完整版（无占位） |
| **P2 规模与生态** | M11 贸易与交通、M12 政权、M13 规模、M6 全面生态 | T0→T1 经济与商队；政体/外交/战争；LOD/离屏/并行/预算；Auto-Evo-lite（默认关）；2048² 压力档 | M3 规模基线门 + 性能门 |
| **P3 历史叙事 / Mod / 联机 / LLM** | M14 打磨与发布 + 新增 22/23/24/25/26/27 章内容 | 编年史/故事筛选；Mod overlay 与启用事务；I-01 B 数据 DSL/端口预留（`wb_script` 保留不建，C-lite/D deferred）；P2 主机排序锁步（默认 `net.enabled=false` 直到启用）；可选 LLM 叙事层 `wb_narrative` | 发布门（干净机/无网启动、真机冒烟、许可证/CHANGELOG、兼容矩阵） |

### 5.2 P0 原型闭环（原型闭环，1–2 个月量级 `[推断]`）

- **阶段目标**：一个可无头、可回放、可存档的最小世界闭环——**看得见 1024² 生成地形；点得中一个人；一条关系完整跑通；同种子同命令逐字节一致**。它对应专题 04 §7.6 的 P0–P1 与研究 `research-sim-ai-pathfinding-perf.md` §0。
- **必做内容**：
  1. 工作区与依赖门禁：`wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_save/wb_headless/wb_render/wb_app` 空壳 + `cargo tree` 禁令 + `unsafe` 白名单（专题 20 MUST-1）。
  2. `wb_core`：`PermId`、`Table<T>` 世代槽位、`OrderKey(tick,phase,priority,id)`、`SystemId` 总表（只在 `wb_core::sys` 定义一次）、`derive_seed`/`stream()`、Q12 定点与查表数学；`size_of::<TerrainBase>() == 16`/`align == 4` 断言。
  3. 固定 10 Hz 时钟 + 带 `seq` 命令队列 + 8 阶段骨架 + 暂停/倍速/单步语义表（专题 05 Must P0 六项）。
  4. `wb_data`：RON 加载器 + `validate()`/`ContentDiagnostic` + 3 个示例物种/5 个生境 + `freq.ron`/`weights.ron` + `data_hash`（I-03 P0 最小版，专题 20 MUST-5）。
  5. `wb_world`：1024² 固定步表生成管线 + 阶段子种子 + 256² 粗格气候 + 数据表群系（第 02 册 §3–§6）；稀疏元素覆盖层最小版（火/水/温度，经 `Burns`/`water`/`HeatSources` 三接口，A-02）。
  6. `wb_sim`：名册 + 移动 + 感知/规划/裁决三件套（效用 + `Job` 阶段枚举）+ 一条关系（狼追鹿或人避险）；定向事件总线（先 `match` 分发）。
  7. `wb_path`：8×8 空间桶 + 短距分帧 A*（384/2048）。
  8. `wb_headless`：`scenario / longrun / bench` 三入口 + 周期 `StateHash` + 命令日志；`wb_app`：Bevy 0.20.1 空白窗口 + 只读帧 + 分块瓦片 + 像素相机 + 输入→命令 + 选中/跟随 + F3 面板。
  9. `wb_save`：版本头 + 原子写 + 读取校验（最小迁移链先留接口），读档失败不覆盖当前世界与原档。
  10. `verify` 一条命令：fmt → clippy → test → content lint → determinism → save roundtrip → notes verify。
- **参考项目**：`06-rim-rs` 的 `rimworld_sim` 零 Bevy 边界与 `Sim::tick` 写死顺序；`02-gaia-maker` 的单 `Planet` 资源 + SoA 双缓冲与 RON 查表；`01-ashfolk` 的固定步双时钟、命令批与活跃集；`14-space-station-14` 的定向事件与预算状态机（P0 只学契约不学规模）；`17-project-alice` 的双实例逐 tick 校验和测试（`tests/determinism_tests.cpp:95-119`）；`20-powder-toy` 的 `SnapshotDelta`（RNG 入快照）。
- **验收指标**：
  - M0 门：`verify` 从干净 checkout 通过；`wb_headless` 三入口；样例 Agent Note 通过 `verify-agent-note-*`（专题 20 里程碑门禁）。
  - V0 门：`first-minute`（开局 1 分钟可点选一个个体并看懂它在做什么）、`first-accident`（火/狼/饥饿等一次可解释意外）、`first-year`（400 tick 年结可读）三剧本通过；同种子 headless 与 app 哈希一致；核心循环无占位。
  - 确定性：同种子 2000 tick 两次运行 `world_hash` 一致；`--threads 1 vs 8` 一致；中点存读续跑逐字段一致；镜头移动/渲染开关不改哈希。
  - 性能：轻量档单步 P95 ≤2 ms `[推断]`；P0 的 1024² 无实体基准单步可跑（全图 CA 1.79 ms 已知量级）；`alloc_per_step.p95` 记录（不要求 0，但必须可测）。
- **常见坑**：过早拆过多 crate 造成样板/跨 crate 改字段（专题 20 MUST-1 风险）；`wb_headless` 与正式入口分叉（用“同种子 2000 tick 哈希一致”锁死）；过早扩内容/做 2048²（R-03）；把生成期噪声用 `std` 超越函数（Rust `f32::sin/cos/exp/powf` 精度跨平台不确定，必须查表或 `libm` 钉版，ext-research-sim-foundations §1.3 第 5 点）；把前端 `Sprite` 与模拟帧混在同一个 `FixedUpdate`。

### 5.3 P1 最小可玩（最小可玩，2–4 个月量级 `[推断]`）

- **阶段目标**：把“一个人”扩成“一家人—一条劳动链—一座聚落”，让世界在不靠玩家干预的情况下能跑满 1 年并留下可查的个人史；同时让存档/迁移/回放达到可交付质量。
- **必做内容**：
  1. `wb_sim` 个体层：需求（饥饿/口渴/疲劳/社交）、Thought 列表式心情、特质/状态效果可逆束（按 `source` 撤销）、技能/职业；婚配/生育/死亡/迁居；`LifeEvent` 最小版（冷却/互斥/索引/`parent_seq`）。
  2. 工作与物流：`Job` 阶段枚举驱动器、`Reservation` 三件套（物品/站位/在途材料）、工单状态机、保管事务 `accepted = min(request, held, free)`、分阶段建造（3–4 阶段工地与一次性扣费二选一，theme-15）；T0 库存池 + 数据配方 + 最低库存派单（40 tick，`floor/target/ceiling/custody`，D-05）。
  3. 战斗/健康/物品/建造：按主题 15 的 LOD 分层 + 双轨（个体实时 vs 军团回合；资源账本 vs 实体物品）、四段语义伤害 + 8 通道 Q12 枚举数组 + EffectQueue；详见主题 15 与蓝图 02/06/15 章（本册不展开）。
4. 聚落派生：聚落/住区/仓库/田地/道路；聚落级人口、粮食、库存摘要；`SettlementId/RealmId` 稳定 ID；基础神力（地形/投放/火/水/生命/灾害各至少 1 个）命令化 `PowerOp`（预览/回执/拒绝原因/回滚）。
  5. 寻路与移动：船/水域（`Vessel`、`PassGrid` 水域层）、分区粗图最小版、路径失效（地图 revision + 临时阻断 + 个人知识三类分离，D-06）。
  6. 存档：段目录（R0 `SAVE-00…22` + footer）+ 迁移链 + 旧档金样 + 8 种损坏变体测试；回放：初始快照 + 命令日志 + 每 40/400 tick `StateHash`；`--replay --verify`。
  7. 渲染与 UI：分块瓦片缓存（可见区）+ 精灵合批 + y 排序 + 对象池 + 中文像素字体 + 观察器面板（点开查一生）+ 覆盖层注册表（政治/温度/粮食等至少 3 层）+ 基础音频。
  8. 生态最小闭环：植被演替月度弛豫 + 火蔓延概率门（`p = 0.08·fuel^1.5·wind_f…`，A-03 范本）+ 捕食/被捕食物种账本（对账）。
- **参考项目**：`08-dwarfcorp`（Thought 列表 `Happiness=50+ΣThought`、Task/Act 两层的可解释性）；`09-goblin-camp`（`Job` 有序 Task + 预留、有界匈牙利匹配 ≤20、最低库存自动派单；注意其 7 个单例是反例）；`11-porcupine-fork`（`Inventory.Claim` 120 s TTL 软预留）；`13-widelands`（Request/Supply/Transfer + 旗路网思想，但只取“合并即时、分裂延迟、周期结算”）；`10-project-porcupine`/`08-dwarfcorp` 的反面教训（先删后判丢任务、空 catch）；`16-veloren` 的 `rtsim` 只借“离屏表待 P2”；`01-ashfolk` 的观察器与图标唯一性；`33-zhulu-rebuild` 的 `ChronicleManager` 分级编年史（永久/重要/琐事、25 年桶、软上限 600/国）留到 P2。
- **验收指标**：1 年（400 tick）长跑可解释、`audit_violations=0`（名册/四账/工单龄/死因）；`first-year` 剧本通过；存档门（中点往返 + 旧档金样 + 损坏变体拒绝且原档不变）；内容门（新增内容三组测试 + 图标唯一 + 无死配置）；女性/男性/儿童/老人至少 4 类生命周期样本可查；回放与实时同终态。
- **常见坑**：先把“文明/政权/战争”做出来而个体仍是随机游走（前作 L-07/L-18 广度先于深度）；把预留做成中央队列（专题 06 K2 裁决：声明式预留 + 按 `(owner, job_id)` 释放）；`JobQueue.GetJob` 先 `RemoveAt` 再判断（`10-project-porcupine` 丢任务反例）；需求声明了不接线（`11-porcupine-fork` `NeedState` 死分支、`27-neighborly` `requirements=[]`）；`serde(default)` 当迁移；图标/画笔复用同一像素图（前作 71 支画笔仅 55 种结果，规避=注册表自动生成 + RGBA/轮廓唯一性检查）。

### 5.4 P2 规模与生态（规模与生态，3–6 个月量级 `[推断]`）

- **阶段目标**：在 1024² 默认档稳定 10 Hz × 2,000 具名 + 20,000 统计群体、单步峰值 P95 ≤4 ms（常规 2.32 ms）的前提下，加入贸易、政体、全面生态与离屏模拟；让 2048² 压力档“不崩且有数”。
- **必做内容**：
  1. 经济 T1→T3（D-05）：聚落 `Market`（16 商品定长 `GoodMap`）+ 供需反馈价（Q12 定点，alice 速度 0.02、平滑 0.0075、置信度 +410 Q12/经济周期（`R0-DEC-05`：40 tick/周期，10 周期回满 4096）、期望/实际双概率）；Coin 即普通商品 + 价差商队；税—国库—稳定度；不做一般均衡；运行期必须 tick。
  2. 政体与文明（专题 08）：具名名册 + 整数距离桶疆域 + 40/100/400 tick（经济/政权 40、季 100、年 400；120 仅议案类）+ `ScheduledEvent` 排程到期复验；稳定度惯性滑动（0.80/0.20）+ 管道化修正；外交/战争分数/白和/求和意愿；附庸防链式；编年史分级与 25 年桶压缩（软上限 600/国）；语义命名 `Meaning→NameBase` + 盐值重抽。
  3. 生态与演化（D-07）：三层生态落地；区域 NPP/承载力慢层；离屏 Auto-Evo-lite（年度批处理，固定工作量 5–20 ms/步，显式种子，`ExternalEffect` 双账本；**默认关闭**，`〔R0:C-02/SYS-0076〕`）；群系采用“后者覆盖”（最后匹配者生效；`rocky-wasteland` 必须首位，M-02/D-07），配显式 `priority` 序号与兜底并测可达性/遮蔽；冲突/捕食/疾病/蝗灾事件（蝗灾全库零实现，自建为可选）。
  4. LOD 与离屏模拟：`Loaded/Settled/Periphery/Background` 分区、提升/降级三闸门（流入/流出/补算）、离屏表 + 规则事件；宏观“无事件跳期”仅实验开关（默认关，需“跳过 vs 逐刻”等价测试）。
  5. 性能工程：活跃块 + `freq.ron` 分频注册表全覆盖（环境/火/水/元素/感知/家庭/聚落/政权）；同线程预算状态机（流场/寻路/年度结算）；阶段 2/3/4 固定分区 rayon + 串行提交；`wb_headless bench --profile all` JSON 报告、四档预算（512²/1024²/2048²/压力档）、`alloc_per_step.p95==0`、相对基线 P95 退化 >10% 即失败（专题 11 M1）；render-demo（EV-P17–P24）与 script-bench（EV-P25–P28）已实测登记（`[原型未迁移]`），仅补齐 `wb_headless bench` 实测（GAP-P18；`wb_headless bench` 尚未建成）。
  6. 叙事底座：只追加结构化事件账本 `EventRecord{seq, tick, kind, roles, payload, parent_seq, template}` + 分层编年史（`ChronicleEntry`）+ 轻量 salience 标注；故事筛选模式 DSL 的自建最小版（离线/按需查询）；个人史 `LifeArchive.milestones`（只留里程碑与因果链，读取时按观察者投影）。
  7. 渲染增强：光照 1/4 分辨率 + 昼夜/季节色表（单 pass）、渲染 LOD 三档、实例化与动态画质（自动降档只改视觉项）、调试面板（阶段 P95/活跃块/draw call/内存/RSS）。
- **参考项目**：`17-project-alice`（供需反馈价格环、POP 月度交错、SIMD/双缓冲、`presimulate` 注意 `NDEBUG` 语义——release 730 天 / debug 2 天，专题 09 纠错）；`16-veloren`（rtsim 离屏表、错峰累计 dt、慢作业池）；`23-thrive`（Miche 生态位树与能量守恒式人口、`AutoEvoRun` 状态机、`gameplayPopulations` 与 `ExternalEffects` 双账本；须自修 `new XoShiRo256starstar()` 非确定随机）；`01-ashfolk`（哈希顶极 + 恢复预算 + 种子库）；`04-songs-of-foss`（月度弛豫 0.005/月、粗格气候）；`25-fantasy-map-generator`（统一堆 + 成本表扩张内核、语义命名两步法）；`33-zhulu-rebuild`（编年史分级裁剪、稳定度滑动）；`27-neighborly`（LifeEvent 带否决均值公式）；`36-df-structures`（多态历史事件 134 类、个人史）；`03-worlds` 只作“每格 `CellGroup`/跳日期”反例。
- **验收指标**：M3 规模基线门（1024² 默认档生成/步耗时 P95/内存/存档字节基线入账；2048² 压力档不崩）；性能门（P95 不回退超过阈值；无每 tick 全量扫描告警）；长跑 400 步四账审计 0 违例；1 年/10 年长跑无幽灵人口/工单龄超限；离线 Auto-Evo 不阻塞主循环且结果可复现；10 万实体存档往返 < 2 ms 量级（`【原型实测·开发机】` 手写列式 1.22/1.38 ms）。
- **常见坑**：把经济与生态做成“生成期冻结一次”（`16-veloren` 运行期 `World::tick` 为空、`25-fantasy-map-generator` 一日冻结经济是反例；D-05 明确运行期必须 tick）；价格做成均衡解（alice 是平滑反馈环不是一般均衡）；用 `Vec`/`HashMap` 迭代顺序做经济结算；Auto-Evo 随机不入档；跳过期的 `deficit` 补偿不做；预算按墙钟（必须固定工作量，专题 11 冲突 5）；让相机驱动模拟 LOD（`06-rim-rs:crates/rimworld_app/src/camera.rs:30-42` 反例）。

### 5.5 P3 历史叙事 / Mod / 联机 / LLM（生态与发布，3–6 个月量级 `[推断]`）

- **阶段目标**：把世界从“能玩”做到“值得讲、能扩展、能和朋友一起玩、可发布”；所有外围能力**默认关闭、可选启用、失败可回退**。
- **必做内容**：
  1. 历史叙事（专题 16、22 章方向）：完整 `EventLog` + 编年史 + 故事筛选（规则模式 DSL：角色约束/时间窗/序列/因果链/聚合 + 重要性评分：稀有度/中心度/后果/波及数）+ 模板叙事（零 LLM 基线）；观察者视角传播（读取时投影，不复制记忆数组）；命名/传说与级联改名。
  2. Mod 生态（专题 13）：RON overlay 五阶段 `register → load(inherit+deferred) → patch(Replace/Merge/Append/Remove/Relative) → finalize(validate) → hash`；`ModEnablePlan` 事务启用（依赖图 + 三色 DFS + 版本约束 + Commit/Rollback）；内建钩子表（ID/触发点/覆盖测试 + 启动自检）；Mod 数据独立段（`mod_data`，带 `schema_version`）；新下载默认禁用；不支持运行期卸载写进契约。
  3. 规则 DSL 与扩展端口（I-01 B adopted，见 §8.2）：RON `RuleDef`（trigger→when→then：条件/权重/效果/元数据）+ Mod 数据 overlay（append/override/inherit，校验+版本化）+ `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/订阅点 H01–H19）；**`wb_script` 保留名、不创建**，不公开 ABI；C-lite/D deferred（重访条件见 §8.2）。
  4. 联机（D-04）：默认 `net.enabled=false`；启用后“主机排序的确定性合作锁步”（2–8 人；客户端只发 `IntentEnvelope`，排序者赋 `seq/commit_tick = host_tick + D`，D=2，广播 `CommandBatch`，各端同 `step_world` 重算）；断线/中途加入用 `wb_save` 全量快照 cut-over（`SnapshotBegin` → 分块 → 缓冲实时命令 → 加载后重放 → `Epoch` 门控）；分部件 `world_hash` + `SyncRing` + `.wbd` 证据包；只重同步失步端；不做 P2P 与预测回滚；状态同步/权威主机镜像只作备选与观战。
  5. LLM 叙事层（theme-17，`wb_narrative` feature=`narrative`）：`Proposal → Adjudication → Fact/NarrativeLog`；`TaskSpec/ProposalEnvelope/Adjudication/Fact/NarrativeRecord/ExternalInput`；默认走零 LLM 模板事件层；硬预算熔断（每世界日 `max_calls=400`、`max_tokens=300k`，单任务超时 20 s，解析重试 2，并发 4——均为 `[设计]` 起始值）；LLM IO 全后台、只在 `Phase::Command` 收割、带 `generation=(world_id, epoch)` 取消旧结果；录制回放 `ReplayPolicy::Strict` 进 CI；`NarrativeLog` 不进 `world_hash` 但进存档段。
  6. 发布工程（专题 20 MUST/SHOULD）：LICENSE（代码与素材分开）、CONTRIBUTING（PR 模板、AI 分级政策、测试要求）、CHANGELOG、兼容矩阵；干净机/无网启动；真机 GPU 冒烟；存档迁移样本；性能看板与历史趋势；故障注入（磁盘满/损坏档/超时/并发命令/Mod 半加载）。
  7. 美术与内容量产（第 25/26 章方向）：像素字体（Fusion Pixel / Ark Pixel，OFL）、Atlas 烘焙、Aseprite 管线、图标/资产唯一性检查、内容卡片 + 三组测试自动骨架；`first-minute/first-accident/first-year` 三剧本进 `verify`；`wb_headless arena` 仅作可选实验（I-01 的 D 阶段）。
- **参考项目**：`33-zhulu-rebuild`（AI 史官后台队列 + 主线程落库 + 401/403 熔断不重试；`LlmCommentStore` 进快照；快照分区自检）；`28-cultivation-world-sim`（单次 JSON 提案 + 规则裁决、闭集候选、`test_mode` 失败封闭、零 LLM 背景板 NPC、事实/故事双层）；`29-phos`（双层钳制、记忆前缀 `nation_brief + dynamic_brief`、外交表演/裁判双调用）；`30-worldbox-llm`（反例：LLM 直接写状态、无超时/持久化/鉴权）；`34-worldbox-multiplayer`（King 单权威、Follower 逐写入口拦截、`SnapshotMark` + 缓冲 + 重放 + `Epoch` 门控；注意其周期性全量快照是反例）；`13-widelands`（`SyncWrapper` 32 段 MD5、失配写 `.wse`、回放 `.wry`）；`17-project-alice`（命令总线 lockstep、失配 dump）；`31-neomodloader`（事务式启用计划、两段式加载、资源覆盖；注意其反射/补丁与无 ABI 的教训）；`13-widelands`（Add-on + Lua 两阶段懒加载 + 生产 DSL，但热点不进 VM）；`16-veloren`（WASM/WIT 约束 Mod 能力）；`14-space-station-14`（YAML Linter、`FrozenDictionary`、Toolshed）。
- **验收指标**：发布门（干净机/无网启动、真机冒烟、依赖锁定、许可证与 CHANGELOG 完整、兼容矩阵标未验证项）；Mod 合约测试（依赖求解/失败回滚/热重载边界）；锁步 2 实例 1 万 tick 无失步且失步注入可定位到 tick/阶段/实体；脚本超时/超预算回退原生且 hash 可复现；LLM-T01…T16 测试矩阵（解析向量/回放 strict/超时/401 熔断/预算耗尽/候选外 ID/读档不重调/注入/代际取消，INBOX theme-17 建议）；三剧本 + 夜跑长跑全绿。
- **常见坑**：Mod 启用半加载（失败仍注册）；脚本进每 tick 热路径或直写世界（违反 C-04）；LLM 直接改状态或读档后重调（评语翻变比没有评语更糟）；联机里用 `string.GetHashCode()` 或帧率相关随机做指纹；周期性全量快照当兜底（`34` 把 `PeriodicSnapshotSeconds` 设为 0）；只关 Follower AI 不封写入口；发布前不跑真机 GPU 冒烟（`32-worldbox-mcp` 0.3.0–0.3.3 因 HarmonyX 传递依赖冲突根本不加载）。

### 5.6 P0–P3 总表

| 阶段 | 目标（一句话） | 必做内容（摘要） | 参考项目 | 验收指标（硬门） | 常见坑 |
|---|---|---|---|---|---|
| **P0 原型闭环** | 可无头、可回放、可存档的最小世界闭环 | workspace + 依赖门禁；`wb_core` 类型/`Table`/RNG/定点；10 Hz + 命令 + 8 阶段；RON 加载校验；1024² 生成 + 元素最小层；名册 + 效用/Job + 一条关系；短距 A*；`wb_headless` 三入口 + 哈希；Bevy 只读帧 + 瓦片 + 相机；`verify` | 06-rim-rs、02-gaia-maker、01-ashfolk、14-space-station-14（契约）、17-project-alice（确定性测试）、20-powder-toy（RNG 入快照） | M0 门；V0 三剧本；2000 tick 同种子哈希一致；`--threads 1 vs 8` 一致；中点存读一致；镜头/渲染不改哈希 | 过早拆 crate；headless 分叉；过早扩内容/2048²；生成期用 std 超越函数；前后端同帧混跑 |
| **P1 最小可玩** | 从一个人到一家人、一条劳动链、一座聚落 | 需求/Thought/特质/技能；婚配生育死亡迁居；Job+预留+保管事务；T0 库存/配方/派单；聚落派生；基础神力命令化；水域/船；分区粗图；存档迁移链 + 回放；分块渲染/中文 UI/观察器/覆盖层；生态最小闭环 | 08-dwarfcorp、09-goblin-camp、11-porcupine-fork、13-widelands、01-ashfolk、33-zhulu-rebuild（编年史原型） | V0 完整版；1 年长跑 `audit_violations=0`；存档门（往返/旧档金样/损坏变体）；内容门（三组测试/图标唯一/无死配置） | 文明先于个体；中央队列/先删后判；需求不接线；`serde(default)` 当迁移；图标复用 |
| **P2 规模与生态** | 1024² 默认档稳定 4 ms + 贸易/政体/全面生态/离屏 | T1–T3 经济与市场；政体/外交/战争/编年史分级；三层生态 + Auto-Evo-lite；LOD 四档 + 离屏表 + 闸门；活跃块/分频/预算状态机/只读并行；`bench` 四档 + `PERF_BUDGET.md`；`EventLog` + 编年史 + 轻量 salience；光照/渲染 LOD/调试面板 | 17-project-alice、16-veloren、23-thrive、01-ashfolk、04-songs-of-foss、25-fantasy-map-generator、33-zhulu-rebuild、27-neighborly、36-df-structures | M3 规模基线门；性能门（P95 不回退 >10%，`alloc_per_step.p95==0`）；2048² 不崩；长跑四账 0 违例；Auto-Evo 可复现且不阻塞 | 经济/生态冻结；均衡解；离屏无守恒闸门；Auto-Evo 非确定；墙钟预算；相机驱动 LOD |
| **P3 叙事/Mod/联机/LLM** | 值得讲、能扩展、能联机、可发布 | 故事筛选（自建）+ 模板叙事 + 观察者投影；Mod overlay + 事务启用 + 钩子表 + `mod_data`（段 20）；I-01 B 数据 DSL/端口预留（`wb_script` 保留不建）；主机排序锁步 + 快照 cut-over + Epoch + `.wbd`；可选 `wb_narrative` + 录制回放 + 预算熔断；发布工程/兼容矩阵/故障注入；美术与内容量产 | 33-zhulu-rebuild、28-cultivation-world-sim、29-phos、34-worldbox-multiplayer、13-widelands、17-project-alice、31-neomodloader、16-veloren、14-space-station-14 | 发布门；Mod 合约测试；锁步 1 万 tick 无失步 + 失步注入可定位；脚本回退 hash 可复现；LLM-T01…T16；三剧本 + 夜跑全绿 | Mod 半加载/热重载引用失效；脚本进热路径；LLM 直写/读档重调；周期性全量快照；只关 AI 不封写入口；不做真机冒烟 |

### 5.7 停止/回退规则

- **停止规则**：连续两个里程碑未过 V0 或规模基线门 → 先缩范围、砍内容、降人口档；**不换技术栈**；换栈须提交证据笔记（性能/美术成本/迁移代价）并经 1–2 周对照原型（专题 20 里程碑门禁“停止/回退规则”，前作 PL-14、L-18）。
- **每阶段提交基线**：小步提交、每阶段打 tag/记录构建哈希；禁止单提交压缩快照与浅克隆（前作/项目复盘教训，专题 20 避坑 45）。
- **反馈回路**：每里程碑一个可玩 demo 剧本 + 每两个 M 一次真实试玩；反馈进场景库，避免由实现者自评（专题 20 R-14）。
- **范围闸门**：V0 前禁止扩内容（R-03）；已裁决采纳的路线（I-01 B 数据 DSL、I-02 B0 权重表、I-03 分阶段 B）按 §8 执行；其 deferred/rejected 子项（I-01 C-lite/D、I-02 B1/C/D、I-03 P2/P3、WASM 运行时/编辑器）在重访门槛满足前不得进入主路径（§8）。

## 6. 技术栈选型对比与结论

### 6.1 结论先行

**选定技术栈**：**Rust 1.100.1 / edition 2024 内核（独立 crate、零引擎依赖、确定性自研，`#![forbid(unsafe_code)]`）+ Bevy `=0.20.1` 纯视图层 + RON 强类型内容数据 + 自研 SoA/阶段/RNG/存档/寻路内核**，配 `rayon 1.12.0`（只读并行）、`serde 1.0.230` + `ron 0.12.3`、`blake3 1.8.9`、`zstd 0.14.5` / `lz4_flex 0.14.2`、`postcard 1.2.0`（可选段编码）、`postcard`/`rmp-serde` 二选一、`smallvec 1.16.6`、`rustc-hash 2.1.5`（固定种子）、`libm 0.2.16`（钉版）或自研定点查表、`tracing 0.1.45`、`criterion 0.8.2` / `divan 0.1.21` / `proptest 1.12.0` / `insta 1.49.0`。**明确不采用**：内核里的 `bevy_ecs`、`rand` 的 `SmallRng/StdRng`、`bincode`（3.0.0 墓碑版、2.0.1 起无人维护）、`ahash`/`foldhash` 默认态做顺序敏感哈希、`rapier2d`、`f32::sin/cos/exp/powf` 进入裁决、`-C target-cpu=native` 发布构建（ext-research-sim-foundations §1.2/§1.3；`〔R0:C-03/ENV-01〕`）。**版本/依赖以 `〔R0:C-03/CRATE-01…14、BEVY-01、ENV-01〕` 为准：13 active + 1 reserved（`wb_script` 不创建）**；`wb_data` 名称冻结，不采用 `wb_content`。

**为什么会这样选**（三条硬约束的交集）：① **确定性**需要全序裁决、显式随机、可独立无头测试——Rust 的 `enum`+`match` 状态机、借用检查阻止“两个写入者”、`serde` 与零 GC 天然贴合；② **性能**需要热列连续 SoA、零分配热路径、只读并行与可控内存——Rust 无 GC 停顿、`rayon` 与 `&mut` 分区模型直接表达“只读→私有缓冲→串行提交”；③ **长期可维护/可扩展**需要独立内核 crate、数据驱动内容与稳定 API——Bevy 只做视图、数据格式 RON、Mod 走 overlay 与钩子而非反射补丁。

### 6.2 五套候选技术栈对比矩阵

| 维度 | **A. Rust 内核 + Bevy 视图（选定）** | B. C# + Unity / Godot | C. C++ 自研 / 商用引擎 | D. TypeScript + WASM/Web Worker | E. Java/JVM |
|---|---|---|---|---|---|
| 确定性/数值控制 | 强：整数/定点/Q12 + 查表；无 GC；借用检查阻止多写者；`std` 超越函数仍需规避（查表/`libm` 钉版） | 中：可控但 GC 与浮点是默认；NativeAOT 仍在成熟；Thrive 证明纯模拟 ECS + 投影可行（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`） | 强（同 Rust 级）但 UB/未初始化/别名靠纪律；构建差异易引入 | 弱：JS 仅 f64、V8 版本绑定；`01-ashfolk` 仅“同一 V8 内”确定（`docs/plan.md:126-148`） | 中：JVM 浮点可复现性有限；GC 停顿；`12-mindustry` 用服务端权威而非确定性锁步 |
| 内存/分配 | 无 GC；显式 `Scratch`/池化/`SmallVec`；`alloc_per_step` 可计数断言 | GC 停顿与分配压力对 100× 倍速不友好；`10/11-porcupine` 每帧 `CopyTo` 新数组、每瓦片 GameObject（反例） | 手动控制最强；泄漏/悬垂靠工具与纪律 | GC + 大 ArrayBuffer；Worker 边界需手工同步（`01-ashfolk` 帧字段三处同步反例） | 对象头/GC 压力；`Mindustry` 可用但内存布局不透明 |
| 热路径性能/并行 | 强：分块 SoA、`rayon` 固定分区、SIMD 可后续；原型 8 线程 4.65–5.25× 且与串行逐字节一致 | 中–强：Burst/Jobs（Unity）或 .NET 线程可快；但引擎 ECS/Job 绑定与确定性冲突需绕行 | 最强；但本作瓶颈是规则组织与数据布局而非语言上限 | 中：V8 JIT 快；大世界 40 万格每刻全扫不可行（`01-ashfolk:docs/plan.md:48-79`）；WASM-in-WASM 脚本成本高 | 强：JIT 成熟；`Mindustry` 撑起 200 ms 快照与流场；GC 与对象模型是长期成本 |
| 视图层/美术/UI | Bevy 0.20.1：内置 `Sprite`/`TilemapChunk`/`bevy_ui` + egui；版本每 ~3–4 月破坏性变更；像素相机/光照需自研或借参考实现 | Unity：编辑器/资产管线最成熟、中文生态好；Godot：开源轻量、Thrive 在用；但引擎节点/类型易泄漏进模拟（`10-project-porcupine` 模型层仍用 Unity `Vector2/3`、`Time.realtimeSinceStartup`） | 可上 UE/自研；2D 像素管线成本高；工具链碎片化 | PixiJS 8.23 / Phaser 4.3 迭代最快，适合美术与交互原型（`ext-research-rendering-animation.md` §0.10），不作最终视图层 | 2D 库与工具链弱（LibGDX 等），美术生态不如前四者 |
| 构建/依赖/工具链 | Cargo + `rust-toolchain.toml` + `Cargo.lock`；编译较慢；`cargo tree` 可机械门禁依赖方向 | Unity/Godot 一键构建；但版本锁定、插件兼容、第三方 DLL 传递依赖事故（`32-worldbox-mcp` 0.3.0–0.3.3 不加载） | CMake/Bazel/包管理负担最大；跨平台构建矩阵复杂 | npm 生态大但更新快、锁版本与类型漂移；构建简单 | Gradle/Maven 成熟；打包体积与启动成本 |
| 数据/Mod/脚本 | RON + 校验 + overlay + 钩子 + 可选 WASM/Rhai/Luau 沙箱；无运行时反射/字节码补丁 | 反射/运行时编译容易但无 ABI（`11-porcupine-fork` MoonSharp + Mono.CSharp、`31-neomodloader` Roslyn + Harmony 的教训） | 数据工厂强（`18-cataclysm-dda` `generic_factory`、`13-widelands` Lua 懒加载 + 生产 DSL），但绑定层成本高 | JSON/TS 表达力强、运行时热改方便；Mod 即 JS 但安全与确定性最弱 | Rhino JS 沙箱 + 逻辑块单 VM（`12-mindustry`）可借鉴；生态偏服务器 |
| 跨平台/Web/WASM | 原生强；`wasm32` 可跑（rayon 退化顺序）；Web 端可作实验/工具，不作主战场 | 桌面/主机强；Web 需 Unity WebGL（重）或 Godot Web（受限） | 原生强；WASM 需 Emscripten，工具链复杂 | 浏览器即原生产品；离线单文件可分发；桌面需打包壳 | JVM 跨平台；Web 需 TeaVM/CheerpJ（不成熟） |
| 可测试/无头 | 强：`cargo test` + `wb_headless` + 同库双实例；`06-rim-rs` 模拟 crate 零 Bevy 是范本 | 可做（`23-thrive` 纯模拟 ECS 可无头测试），但需刻意阻断引擎 API | 强（`18-cataclysm-dda` 测试体系）；构建慢 | 可在 Node 跑纯模拟；Worker 与主线程契约需测试 | 强（JUnit）；`Mindustry` 服务端逻辑可测 |
| 团队上手/迭代速度 | 中：借用检查/生命周期学习曲线；但一旦立好 crate 边界迭代稳定 | 最快：编辑器与热重载、C# 语言友好 | 慢：构建/调试/内存问题拖慢小团队 | 最快：前端玩家熟悉；但到中后期性能与确定性返工 | 中 |
| 代表项目（本项目群） | `06-rim-rs`、`02-gaia-maker`、`23-thrive`（Rust 不适用，但其“模拟 ECS + 投影”思想可借）、`22-sands-of-rust`、`16-veloren`（Rust）、`19-citybound`（Rust 纯 Actor 正反例）、`21-sandspiel`（Rust/WASM） | `10/11-porcupine`、`08-dwarfcorp`、`33-zhulu-rebuild`、`14-space-station-14`（C# Robust）、`23-thrive`（C#/Godot）、`31/32/34`（WorldBox C# 生态） | `07-keeperrl`、`18-cataclysm-dda`、`13-widelands`、`20-powder-toy`、`05-stella-dei`、`35-dfhack` | `01-ashfolk`（TS Worker）、`25-fantasy-map-generator`（TS） | `12-mindustry`（Java） |
| 本作结论 | **✓ 选定**：确定性、性能、可测试与数据驱动的最佳交集；代价是 Bevy API 漂移与 Rust 学习曲线，用锁版本与只读帧边界隔离 | ⚠️ 可用但需严格纪律：GC、引擎耦合与运行时编译风险；不作为首版 | ⚠️ 性能上限高但工程负担大；本作不需要 C++ 级极限 | ⚠️ 原型/工具/美术验证用；不作主内核（确定性仅同 V8） | ⚠️ 参考其代码生成与沙箱，不作为首版栈 |

### 6.3 内核语言：Rust 的取舍与护栏

**对照**（草案 02 §1.1 的扩展）：C++ 生态最大、性能同级，但内存安全靠纪律、构建/依赖负担大、多人协作易引入 UB；C#/Unity 开发效率高、编辑器强，但 GC 停顿与分配压力对 100× 倍速不友好、NativeAOT 仍在成熟；Go 简单并发好（前作 strata 验证模拟核可行），但渲染/UI 生态弱、GC、表达状态机不如 `enum`；Zig 工具链与生态未成熟；TypeScript 适合前端与原型，但数值与确定性受限。

**Rust 的四条护栏（必须写进工程规范）**：

1. **锁版本与构建口径**：`rust-toolchain.toml` 固定 Rust **1.100.1**、edition **2024**、`rust-version = "1.100"`、`resolver = "3"`；`Cargo.lock` 入库；release `lto=thin`、`codegen-units=1`、`panic=unwind`、核心 crate `overflow-checks=true`（`〔R0:C-03/ENV-01〕`；Bevy 0.20.1 MSRV 1.97.1）；依赖升级单独 PR + 冒烟；`dev` profile 给重依赖开 `opt-level`（`06-rim-rs` 经验）。
2. **禁 `unsafe` 与 `std` 浮点裁决**：`wb_core/wb_sim/wb_world/wb_path` 默认 `unsafe_code = "forbid"` 或集中白名单；裁决链路整数/Q12 + 查表三角/幂，必须的超越函数用 `libm` 钉版；发布构建禁 `-C target-cpu=native`。
3. **禁隐式顺序**：所有 `HashMap`/`HashSet` 迭代不得进入裁决；需要有序时用排序数组/`BTreeMap`/`indexmap`（插入序）或显式排序；`OrderKey(tick, phase, priority, id)` 全序以稳定 `PermId` 兜底。
4. **禁“引擎进内核”**：`cargo tree` 门禁 + 每个 crate 的 README 写职责/不变量 + 代码审查清单（是否新增全局可变状态、未登记随机、改了遍历/阶段顺序、新增字段未进 schema/存档/迁移、新增配置键无调用点、空 catch/静默降级、无性能预算评估）。

**代价与已知上限**：编译时间与代码样板高于 TS/C#（用宏 `#[derive(Validate/ContentHash)]`、`#[serde(deny_unknown_fields)]` 缓解，但“生成器与手写并存漂移”是风险，见专题 04 避坑 11）；借用检查使“双向引用/共享可变状态”必须显式设计（实体引用 `EntityRef`/稳定 ID、列所有权）；Rust 游戏生态与美术工具链弱于 Unity（用 Bevy + 自研管线 + Aseprite/PNG 图集补足）。

### 6.4 视图层：Bevy 版本、渲染路径与 UI

**版本基线（2026-12-17 实测，`ext-research-rendering-animation.md` §0–§1）**：Bevy 0.18.0 发布于 2026-01-13、0.18.1 于 2026-03-04；0.19.0（2026-06-19）、0.20.0（2026-10-08）、**0.20.1（2026-10-28，当前最新稳定，MSRV 1.97.1）**。草案 02 写的“Bevy 0.18（2026 年 3 月）”已落后两个 minor，且生态 crate 的“最新版”多已迁到 0.20。**结论（`〔R0:C-03/BEVY-01、R0-DEC-02〕`）：新开工程直接锁 `bevy = "=0.20.1"`；仅当已有按 0.18 动工的代码、或 0.20.1 API/生态出现阻塞（如 `bevy_ui`/子 crate 拆分实测失败）时锁 `=0.18.1` 并按下表配套**（`bevy_framepace 0.23.0` / `bevy_pancam 0.22.0` / `bevy_egui 0.43.2` 为 0.20 配套；0.18 配套另见原报告 §1.2）。注意 0.20 把“缓冲事件”改名为 `Message`（`MessageWriter`/`MessageReader`/`#[derive(Message)]`），`Event` 专指 `Observer` 即时触发；UI 样例中的 `UiImage`/`ButtonNode`/`TextUiWriter` 等旧 API 已不存在（`ImageNode`/`Button`/`TextReader`/`Node` 字段）。

**渲染路径对比**：

| 方案 | 强项 | 代价/风险 | 结论 |
|---|---|---|---|
| Bevy 内置 `Sprite` 渲染器 | 0.18/0.20 已“像自研”：每帧重建实例缓冲，`SpriteInstance` 80 B/实例，按 `z` 稳定排序，同图集相邻合批，一次 `draw_indexed` 画完一批（`bevy-0.18.1:crates/bevy_sprite_render/src/render/mod.rs:188,414,542,622`）；20k 精灵约 1.6 MB/帧 `[推断]` | 20k 可见精灵帧时间未实测 `[待验证]`；实例 80 B 比自研 48 B 略大 | **首选**：先用内置，原型实测 20k 不达标再写自研实例批次（专题 11 N3） |
| 自研分块瓦片 mesh（32×32 共享角点） | 与草案“地面/水面共用顶点缓冲、角点平均消棋盘格”兼容；可按可见区块重建 | 需要自己写增量重建与材质 | **保留为瓦片层主路线**；与 Bevy 0.17+ 内置 `TilemapChunk`（`texture_2d_array` + 每格数据纹理）和 `bevy_ecs_tilemap 0.20.0` 在原型中 A/B（专题 19） |
| `bevy_light_2d 0.11.0`（SDF 光照参考） | 全屏 SDF + light map（`Rgba16Float`）+ 合成；`MAX_POINT_LIGHTS=82`、`MAX_OCCLUDERS=128`；点光衰减 `intensity·(1−s²)²/(1+falloff·s²)` | 不支持法线贴图光照、昼夜色表、季节色调；WebGL2 有 4 KB UBO 限制 | 借其 SDF 软阴影与衰减公式，**自研 `lighting.wgsl`**（法线 + 点光 + 昼夜 + 季节单 pass） |
| 纯 `wgpu + winit` 自研 | 控制力最强（Veloren `voxygen` 已验证） | UI/文本/拾取全自写，前期成本高 | 仅 M14 之后可选优化 |
| PixiJS 8.23 / Phaser 4.3 | 浏览器美术与交互验证最快 | 不是最终视图层 | 仅作原型/美术验证 |
| Godot 4 + C# | 编辑器好、上手快 | GC 与确定性控制弱；内核独立 crate 困难 | 不采用 |

**UI 与中文**：HUD/正式 UI 用 `wb_render::ui`（`bevy_ui`，非独立 `wb_ui` crate，`〔R0:C-03/CRATE-08〕`），调试面板用 `egui`（仅 debug，`bevy_egui 0.43.2`）。中文像素字体首选 **Fusion Pixel Font（OFL-1.1，8/10/12 px）** 或 **Ark Pixel Font（OFL-1.1+MIT，10/12 px；16 px 已废弃且字符缺失）**；正文/标题用 Noto Sans SC / Noto Serif SC（OFL）；**Zpix 商用需 USD 1000 授权，不采用**。注意 Bevy 字体按（字体, 字号）各建一张图集，像素字体用 `FontSmoothing::None`（nearest）并限制字号种类。

**像素完美相机**：`bevy_pixel_camera 0.13.0` 只支持 Bevy 0.13 且停更，不能作首选；用 Bevy 内置 `OrthographicProjection`/`ScalingMode` + 约 150 行自研整数缩放/视口系统（可移植其 `pixel_zoom.rs` 算法，MIT/Apache），或评估 `bevy_modern_pixel_camera` 0.6.0（0.20）。两条路线（逐精灵整数缩放 vs 低分辨率离屏纹理整数放大）在 Bevy 官方 `examples/2d/pixel_grid_snap.rs` 都有范例。

**动画**：`aseprite-loader 0.4.2`（MIT/Apache，无 Bevy 依赖）零拷贝解析 `.aseprite`（tags/slices 含 pivot 与 nine-patch/layers/逐帧合成），比“PIVOT 图层 + 手写导出 JSON”完整；Bevy 侧可用 `bevy_aseprite_ultra 0.10.0`（0.20）或继续走 PNG 图集 + RON 自建管线。骨骼动画（Spine）生态不成熟且有许可问题，不采用。音频用内置 `bevy_audio`（0.20 用 rodio 0.22）或 `bevy_kira_audio 0.27.1`（须关闭 Bevy 默认 `audio` feature 以免冲突）。

### 6.5 数据格式：RON 为主 + 二进制缓存

| 格式 | 强项 | 弱项 | 在本作中的位置 |
|---|---|---|---|
| **RON（选定）** | Rust 原生、强类型、允许注释与尾逗号、`serde` 直接反序列化、`deny_unknown_fields` + 未读字段审计可做 | 跨语言工具少；需自己写校验/编辑器 | **内容原型主格式**（物种/群系/建筑/配方/神力/关系/事件/规则；`wb_data`） |
| YAML | `14-space-station-14` 用 11,537 个 YAML 原型 + Linter + partial 覆盖 | Rust 生态与强类型弱；列表继承语义易踩坑 | 不采用（可借鉴其继承/partial 语义与 Linter 思想） |
| JSON | `03-worlds` 表达式 DSL；通用、工具多 | 无注释、schema 弱、键易漂移（`30-worldbox-llm` 键膨胀反例） | 仅外部工具/导出 |
| TOML | 配置友好 | 不适合深层嵌套内容 | `scenario.toml` 等小配置（内容/调度/权重一律 RON：`freq.ron`/`weights.ron`） |
| 二进制缓存（postcard/rmp-serde/自定义） | 启动快（`18-cataclysm-dda` flexbuffer 缓存思想）；定长布局 | 需按内容哈希/`mtime` 失效；不可手改 | 启动加速缓存（派生，不权威），按 `data_hash` 失效 |
| Lua/RAWS 脚本式内容 | `04-songs-of-foss` RAWS、`13-widelands` 生产 DSL 表达力强 | 确定性/性能/校验难；热点进 VM 是性能陷阱 | 不用于主内容；只作可选脚本层（I-01）与离线评估 |

**原型加载管线（`wb_data`，阶段 0–5）**：① 扫描/解析（`deny_unknown_fields`，错误带文件与行号）；② 注册（`PrototypeId` = 稳定字符串 + 命名空间；冲突报错）；③ 继承/变体/延迟解析（单父默认，多父显式顺序；列表整体替换规则写死；未知引用进延迟重试队列，最终仍缺则报错）；④ Mod patch（`Replace/Merge/Append/Remove/Relative`，按依赖拓扑序）；⑤ 校验（必填字段、引用完整性、枚举处理器覆盖、图标存在、范围/循环检查、未读字段审计、配置键↔调用点双向核对）；⑥ 定稿与指纹（`data_hash = blake3(规范化内容)`，写入存档头与 `StateHash`）。内建内容**严格失败**；外部 Mod 宽松但告警并禁用该 Mod（专题 13 F2、专题 20 P4）。

### 6.6 关键依赖与替代品总表（2026-12-17 版本）

| 领域 | 首选 | 备选/对照 | 不采用（理由） | 进入 crate |
|---|---|---|---|---|
| 实体存储 | 自研 SoA + `Table<T>`（idx+version 键；稳定 u64 ID 另置） | `hecs 0.11.4`（仅“若必须 ECS”的在场子域备选） | `bevy_ecs` 进内核（版本耦合、执行器非全序、无统一序列化/迁移）；`shipyard`/`legion` | `wb_core`/`wb_sim` |
| 并行 | `rayon 1.12.0`（`par_iter_mut` + 双缓冲/固定分区） | `std::thread` 独占模拟线程 + `crossbeam-channel 0.5.17` | `bevy_tasks` 进内核（与 Bevy 同步升级）；自建线程池 | `wb_sim`/`wb_app` |
| 寻路 | 自研预算化 A* + 反向 Dijkstra 流场 + 32×32 分区粗图 | `pathfinding 4.17.0`（dev-dependency 对拍）；`kuhn_munkres` 有界指派 | `pathfinding` 放热路径（无预算/无 `Unknown`/每次分配）；`hierarchical_pathfinding`（停更）；JPS crate（变代价不适用）；`bevy_flowfield_tiles_plugin` | `wb_path`（dev: `pathfinding`） |
| 空间索引 | 自研 8×8 桶 CSR + delta/gone 覆盖层 | `rstar 0.14.0`（非均匀大对象二级索引）；`kiddo 6.4.0`（离线分析） | `spatial 1.0.1`（维护弱）、`bvh`（3D）、`quadtree 0.5.0`（低使用） | `wb_path`/`wb_world` |
| 噪声/生成 | `noise 0.9.0`（生成期离线，钉版本）；Voronoi `spade 2.15.1` | `delaunator 1.1.0` + `voronoice 0.2.0`；`fast_poisson 1.0.2` | `simdnoise`（停更）、`libnoise`；运行期 `wb_sim` 用噪声 | `wb_world`（生成期）/`tools` |
| 随机 | 自研 SplitMix64 无状态流 | `rand_pcg 0.10.3`/`rand_chacha 0.10.0`/`rand_xoshiro 0.8.2`（dev 向量） | `rand` 的 `SmallRng/StdRng` 进内核（non-portable）；浮点分布 | `wb_core` |
| 浮点确定性 | 整数/定点/查表；`libm 0.2.16` 钉版 | 256–1024 项定点查表（sin/cos/exp） | `f32::sin/cos/exp/powf/atan2` 进裁决；`-C target-cpu=native`；`ahash` 随机态 | `wb_core`/`wb_sim`/`wb_world` |
| 序列化/存档 | 自研二进制容器 + `serde 1.0.230` + `ron 0.12.3` + `blake3 1.8.9` + `zstd 0.14.5` / `lz4_flex 0.14.2` | `postcard 1.2.0`、`rmp-serde 1.3.1`、`bitcode 0.6.9`、`wincode 0.6.3` | `bincode`（墓碑版/无人维护）；`rkyv`（复杂度高，读档成瓶颈再评估）；`savefile`/`speedy` | `wb_save`/`wb_data` |
| 通用数据结构 | `smallvec 1.16.6`、`arrayvec 0.7.9`、`fixedbitset 0.5.9`、`indexmap 2.15.0`、`rustc-hash 2.1.5`、`bumpalo 3.20.4` | `slotmap 1.1.1`、`bitflags 2.13.2`、`bytemuck 1.25.2`、`rust-lapper 2.0.1` | `generational-arena`/`typed-arena`（停更）；`ahash`/`foldhash` 默认态用于顺序敏感处 | `wb_core`/`wb_sim`/`wb_save` |
| 2D 物理 | 不引入（网格离散规则内置） | `parry2d 0.31.1` + `enhanced-determinism`（仅未来碰撞检测） | `rapier2d 0.36.1` 进主循环（确定性与存档复杂度） | — |
| 基准/测试 | `criterion 0.8.2` + `divan 0.1.21` + `proptest 1.12.0` + `insta 1.49.0` + `tracing 0.1.45` + `tracing-chrome 0.7.2` | `iai-callgrind`（Linux CI）、`dhat`、`memory-stats`、`cargo-nextest 0.9.154`、`sccache 0.21.0` | `loom` 用于整模拟；`quickcheck` | dev-dependencies / CI |
| 视图层（仅 `wb_app`/`wb_render`） | `bevy = "=0.20.1"`；`bevy_egui 0.43.2`；`bevy_pancam 0.22.0`；`bevy_framepace 0.23.0` | `bevy_ecs_tilemap 0.20.0`；`bevy_aseprite_ultra 0.10.0`；`bevy_kira_audio 0.27.1` | `bevy_pixel_camera`（停更）；`bevy_light_2d` 只作参考不自研替代 | `wb_app`/`wb_render` |

> 注：依赖方向与“进入哪个 crate”一律以 `〔R0:C-03/CRATE-01…14〕` 为准（§3.2）：`wb_sim` 不依赖 `wb_net/wb_script/wb_mod/wb_narrative`；`wb_render`/`wb_save` 不依赖 `wb_sim` 实现；`wb_world` 不依赖 `wb_path`；`wb_net`/`wb_narrative` 依赖 `wb_save`。`ext-research-sim-foundations.md` §1.2 的原始选型表基于 2026-12-17 的 crates.io 实测；本表只摘与本作直接相关项，版本号以该表为准。Bevy 子 crate（`bevy_render`/`bevy_sprite` 等）能否被 `wb_render` 单独依赖、以及 0.20 的 feature 名变化标 `[待验证]`；若拆分失败，把 `wb_render` 合并进 `wb_app` 不把拆分当硬约束。

### 6.7 选型结论的边界与重访触发

- **适用边界**：单机优先、弱联机（P2 锁步）、实体种类封闭但内容量大（数百物种/万级规则）、确定性/回放是硬要求、小团队（1–3 人）长期迭代、2D 俯视像素。
- **不适用/需重评**：若产品转向 3D/大规模实时物理或需要“Mod 以新组件 + 新系统运行时任意挂接”，Rust+SoA+Bevy 视图可能不再是性价比最优——但按专题 04 的重访流程，先做 2 周 `hecs` 在场子域对照原型，而非直接换栈。
- **重访信号**：① Bevy 0.20.1 与生态 crate（如 `bevy_egui`）出现无法绕过的安全/性能缺陷；② 原型实测 20k 可见精灵在 Bevy 内置渲染下超 8 ms 且自研批次收益显著；③ I-01 重访触发条件成立（核心闭环稳定、DSL v1 冻结、≥5 真实用例、`script-bench` 证明 0.2–0.4 ms/4 ms 内且可验证、6–9 人周独立排期；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`）；④ 编译时间或样板导致迭代速度低于前作 JS 版（需量化）；⑤ 跨平台（Web）从“可选”升为“主战场”。重访需记录证据（基准/对比原型）并写入决策笔记，不直接推翻。

## 7. 质量门与证据戳体系

### 7.1 证据分级、状态戳与数字纪律

**四档证据等级（DR-07 + 基线 §6.2）**：A 源码/官方文档/配置（带路径或符号）；B 多处合理归纳，标 `[归纳]`；C 推断/二手（README 自述、第三方观察），标 `[推断]`/`[自述]`/`[第三方观察]`，进入未验证项。**闭源商业游戏（WorldBox）只能写“公开声称/第三方观察”**，不得写“内部实现是……”。**六档状态戳（DR-04）**见 §2.3；本工程原型结果以 `【原型实测·开发机】` 标注并必须带硬件、负载、样本数与口径。**数字纪律**：① 无戳数字视为未验证（R2/R3 脚本化检查）；② 数字唯一来源为 `evidence-ledger.md` v1.2（EV-01…EV-30、§7.2 已合入 EV-P01…P35）与 `PERF_BUDGET.md` v1.1（由 `prototype-results.md` 派生；引用须写 `见 PERF_BUDGET.md §x / EV-Pxx` 并保留“开发机 + 3 次中位 + 后台负载”限制）；**预算数值的唯一权威是 `〔R0:C-04/STG-*、BUD-*、TIER-*、GATE-*〕`**（旧 PB §3.3 九行与 `DECISIONS-BASELINE.md` §4 旧编号 deprecated）；原型数字回答“量级是否可信”，不是验收阈值（DR-06）；③ 旧构建/旧规则数字只作历史下限或案例，不进验收阈值（DR-02：蓝图 13/14 的“前作基线”只引 V2 20,000 步 EV-05）；④ 未找到依据的条目（如 EV-21/EV-27/EV-30 外部 WorldBox 数字）只能标 `[待验证]` 或删除；GAP-P17 已由 `〔R0:C-04/§4.2.1〕` 关闭（PathQueue 1.0 ms 峰值上限/硬守卫、常规 0.20–0.40 ms 摊销、Planning 峰值 0.80=4u 0.30+4p 0.50）；GAP-P15/P18 待实测；⑤ 原型结论引用须附 fixture + test + 差异说明或标 `[原型未迁移]`（DR-06）；⑥ 两套 `bench` 表不得混引（EV-01 与 EV-02）。

**反例警示（前作数字失守，研究 `research-prior-lessons.md` §0）**：两轮前作停在半路的主因不是技术栈，而是四类根因——多真源/“注册了没接线”（L-01/L-02/L-14）；身份、显示与账本脱节（L-03/L-17）；广度先于深度、核心承诺没有做成垂直切片（L-07/L-18）；验证与数字口径失守（L-10/L-11/L-12）。本册的 §5 垂直切片门、§7.2 `verify` 与 §7.3 测试金字塔就是针对这四类根因的机器化回应。

### 7.2 一条 `verify` 门禁流水线

来自专题 20 P1（可直接转为 CI 脚本），任何一步失败即阻断并落盘证据包 `{git_sha, data_hash, rustc, host, results}`：

```text
fn verify(mode = "ci" | "nightly"):
    step("fmt")        : cargo fmt --all -- --check
    step("clippy")     : cargo clippy --workspace --all-targets -- -D warnings
    step("deps")       : cargo tree -p wb_sim | grep -E "bevy|wgpu|winit" == empty   # 内核零引擎依赖
    step("unit")       : cargo test -p wb_core -p wb_data -p wb_world -p wb_save    # 纯函数/契约
    step("content")    : wb_headless validate-content --strict --report out/content.json
    step("determinism"): wb_headless scenario --seed 135 --ticks 2000 --compare-threads 1,8 --hash out/det.json
    step("save")       : wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000 --compare out/save.json
    step("golden")     : wb_headless scenario --script first-minute,first-accident,first-year --json out/demo.json
    step("notes")      : verify-agent-note-tree && verify-agent-note-format
    step("docs")       : gen-docs --check && check-anchors --ledger evidence-ledger.md
    if mode == "nightly":
        step("longrun")   : wb_headless longrun --seed 135,136,3271 --ticks 20000 --audit-vars 400 --json out/long.json
        step("bench")     : wb_headless bench --seed 3271 --map 1024x1024 --speed 100 --wallclock 60 --json out/bench.json
        step("migrate")   : wb_headless migrate-samples --dir samples/saves --json out/migrate.json
    assert all steps passed; write evidence bundle
```

**`DetL1` 口径（旧称 L1；确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名；`〔R0:C-04/GATE-03〕`）**：`DetL1`＝同构建 × 同平台 × 同种子 × 同命令 × 同 `data_hash` × 同线程数 → 每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图）；**1T vs 8T 同哈希作为 `DetL1` 门禁子项**（GAP-P04，待激活；原型仅证明局部 CA/跳过/并行一致 EV-P16）；`DetL2` 跨平台/跨构建靠查表/自研数学；`DetL3` 全定点仅锁步热点（D-02）。

**确定性双实例对拍（专题 20 P2）**：`a = World::new(seed, data_hash, threads=1)`、`b = World::new(seed, data_hash, threads=8)`（或 `threads=1` 两次独立进程），逐 tick 应用同一命令日志，每 60 刻（或每 40/400 刻）比较 `state_hash = blake3(world_seed || tick || data_hash || hash(terrain_chunks) || hash(entities_sorted_by_perm_id) || hash(event_log_tail) || hash(rng_streams) || hash(per_system_state))`；失配即返回 `FirstDivergence(t, ha, hb, diff(a, b))`，记录首分歧 tick + 阶段 + 实体 + 双份状态（`17-project-alice:tests/determinism_tests.cpp:95-119`；`13-widelands:src/logic/game.h:67-107` 的 32 段 MD5 思想）。哈希输入必须排序（按稳定 ID）且浮点量化；排除“表现/缓存/临时”字段时必须在清单显式声明（见 §3.4 纪律 6）。

**基准回归门（专题 11 M1）**：`wb_headless bench --profile all` 输出 JSON（`step_ms`、`phase_ms_p95`、`throughput_sps`、`active_chunks_p50`、`alloc_per_step`、`mem_mib`、`save_bytes`、`speed`）；CI 相对基线 P95 退化 >10% 或 `alloc_per_step.p95` 从 0 变非 0 即失败；每档三次取 P95 中位并记 host；软件渲染结果单列（`software_renderer` 字段）；`speed_requested != speed_achieved` 时报告差距而非静默（`01-ashfolk` 的 `secondsSinceTick` 如实上报）。

### 7.3 测试金字塔 L0–L9（专题 20 P3 口径）

| 层 | 职责 | 工具/入口 | 进 `verify` | 预算 | 参考 |
|---|---|---|---|---|---|
| L0 单元/属性 | 纯函数、公式、边界值、不变量 | `cargo test`、`proptest` | 是 | 秒级 | `17-project-alice` PRNG/数学；`23-thrive` xUnit |
| L1 契约 | 序列化往返、队列不丢任务、规则撤销、schema 等价 | `cargo test` + 契约清单 | 是 | 秒级 | `33-zhulu-rebuild` `ModifierPipelineEquivalence`；`27-neighborly` 可逆规则 |
| L2 内容校验 | 字段/引用/枚举处理器/图标/未读字段/死配置 | `wb_headless validate-content` | 是 | 秒级 | `14-space-station-14` YAML Linter；`18-cataclysm-dda` `report_unvisited` |
| `DetL3` 确定性 | 双实例逐 tick；`DetL1` 同构建/平台/种子/命令/data_hash/线程数逐字节一致（每 50 tick `StateHash`；全图 `world_hash` 每 400 tick/检查点）；1T vs 8T 同哈希为门禁子项（`C-04/GATE-03`）；镜头/渲染无关 | `wb_headless scenario --compare-threads` | 是 | 分钟级 | `17-project-alice:tests/determinism_tests.cpp:95-119`；〔R0:C-04/GATE-03〕 |
| L4 存档往返/迁移 | 中点存读续跑、旧档金样、8 种损坏变体 | `--save/--load`、`migrate-samples` | 是（样例）/夜跑 | 分钟级 | `33-zhulu-rebuild` `ZhuluSaveCore.cs:55-70`；`18` 旧档金样 |
| L5 长跑守恒 | 人口/物料/物种/营养四账、工单龄、幽灵人口 | `wb_headless longrun --audit-vars 400` | 夜跑 | 分钟–小时 | 前作 K-03；`research-prior-lessons` PL-22 |
| L6 官方入口剧本 | `first-minute` / `first-accident` / `first-year` | `wb_headless scenario --script` | 是（V0 后） | 分钟级 | 前作 K-15、PL-18 |
| L7 基准回归 | 步耗时 P50/P95/P99、吞吐、峰值内存、存档字节 | `wb_headless bench` + 阈值 | 夜跑/门禁 | 分钟级 | `14` Benchmarks；`23` MicrobeBenchmark |
| L8 混沌/故障注入 | 磁盘满/损坏档/断点/超时/并发命令/Mod 半加载 | 测试夹具 + fault injection | 夜跑 | 分钟级 | 前作 14 L7；`32` 依赖事故 |
| L9 发布/真机冒烟 | 干净机器、无网启动、真实 GPU、版本矩阵 | `cargo build --release` + 冒烟脚本 | 发布门 | 分钟级 | `13` 无头回归；`32` `/capabilities`；`14` MapRenderer |

### 7.4 里程碑门禁（二值，未过不得进入下一步）

| 门 | 条件 | 证据 | 参考 |
|---|---|---|---|
| **M0 门** | workspace 空壳 + `verify` 从干净 checkout 通过 + `wb_headless` 三入口 + `evidence-ledger` 样例 + 样例 Agent Note 通过校验 | CI 日志、证据包、note verify ok | 前作 PL-11、K-13 |
| **V0 垂直切片门** | `first-minute`/`first-accident`/`first-year` 三剧本通过；同种子 headless 与 app 哈希一致；核心循环无占位 | `wb_headless scenario --json`、截图、差异报告 | 前作 PL-12、K-15 |
| **M3 规模基线门** | 1024² 默认档生成/步耗时 P95/内存/存档字节基线入账；2048² 压力档不崩 | bench 报告（四口径/PL-17 字段） | 前作 PL-13 |
| **内容门** | 内容卡片 + RON + 三组测试 + 图标唯一 + 加载校验通过；无死配置 | `validate-content --strict` 报告 | 前作 PL-19、GAP-15 |
| **存档门** | 中点存读等价、旧档金样迁移、8 种损坏变体拒绝且原档不变 | `migrate-samples` 报告 | 前作 K-04、PL-22 |
| **性能门** | 同机同构建 P95 不回退超过阈值；活跃集/分频预算达标；无每 tick 全量扫描告警 | bench 对比报告 | 前作 L-10、`research-sim-ai-pathfinding-perf` |
| **发布门** | 干净机器/无网启动、真机冒烟、依赖锁定、许可证与 CHANGELOG 完整 | 发布清单、兼容矩阵 | `32`、`13`、`14` |
| **停止/回退规则** | 连续两个里程碑未过 V0 或规模基线：先缩范围/砍内容，不换技术栈；换栈须提交证据笔记 | 决策笔记、审查报告 | 前作 PL-14、L-18 |

> 上表是里程碑编排映射；**阈值与判据以 `〔R0:C-04/GATE-01…15〕` 为准**（GATE-01 热层尺寸、GATE-02 crate 依赖、GATE-03 L1、GATE-04 局部/并行等价、GATE-05 存档往返、GATE-06 `world_hash` 范围、GATE-07 零分配、GATE-08 PathQueue 守卫、GATE-09 单步性能档、GATE-10 内存、GATE-11 存档体积、GATE-12 渲染退出基准、GATE-13 脚本隔离保留门禁、GATE-14 裁决无浮点/无哈希序、GATE-15 确定性回放）。"已激活/待激活"状态见 R0 表，不得把 `[待实测]` 写成已达标。

### 7.5 避坑红宝书 Top 16（48 条的架构/工程精华）

专题 20 汇总 48 条（A 性能 1–8、B 正确性 9–17、C 架构 18–24、D 数据 25–30、E 多人 31–35、F LLM 36–40、G 工程 41–45、H 美术 46–48），附录另补条目。下表选与架构选型最相关的 16 条：

| # | 坑 | 代表锚点 | 规避 |
|---|---|---|---|
| 1 | 每 tick 全量扫描/每系统全图遍历 | `01-ashfolk:docs/plan.md:48-79`；`14-space-station-14` `PowerNetSystem.cs:290-294` TODO | 活跃集/脏列表/时间轮/分桶 + 分频错峰 |
| 2 | 热路径分配大缓冲/每瓦片 `new` 对象 | `20-powder-toy:src/simulation/Simulation.cpp:700-702`；`10-project-porcupine` 每瓦片 GameObject | 池化/复用缓冲/值类型 + `alloc_per_step` 门 |
| 3 | 未度量先并行、并行后主线程裸读 | `12-mindustry` `ControlPathfinder.java:124-131`；`05-stella-dei` `planet.zig:1458-1528` | 先串行基线再“只读→私有缓冲→串行提交”；发布式只读副本 |
| 4 | 自动保存/计时依赖帧率与机器速度 | `13-widelands:src/logic/game.cc:883-886`；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71` | 固定世界钟 + 命令化自动保存 |
| 5 | 声明字段/配置但不接线、空壳函数 | `27-neighborly` `requirements=[]`；`10-project-porcupine` `needPercent`；`28-cultivation-world-sim` 空相位 | 字段唯一写入口 + 端到端测试 + 配置键↔调用点双向核对 |
| 6 | 预留/共享资源无协议：先删后判、双重占用、无超时 | `10-project-porcupine` `JobQueue.GetJob` 先 `RemoveAt` 再判；`19-citybound` `AsyncCounter` 无超时 | 先匹配后移除 + 显式预留状态机 + TTL |
| 7 | 存档/读档丢字段、双份逻辑/枚举漂移 | `10/11-porcupine` `Parameter.ToJson` 只写首键；`29-phos` 枚举 `trade|military|diplomatic` vs `commercial/diplomatique/militaire` | 单一序列化通道 + 全字段往返 + 共享枚举/常量表 + 契约测试 |
| 8 | 全局单例/上帝类/扁平根目录 | `09-goblin-camp` `Game.cpp` 3,004 行、`NPC.cpp` 3,634 行；`07-keeperrl` 248 个 `.cpp` 在根目录 | 按领域分 crate/模块；显式 `World` 上下文；禁止可变全局 |
| 9 | 多入口手工同步（加字段改多处） | `01-ashfolk` 帧字段三处同步（`docs/plan.md:67-68`）；`12-mindustry` 注解生成前的手工同步 | schema/宏/代码生成 + CI 脏 diff 检查 |
| 10 | 双轨规则/legacy 分支长期留主路径 | `20-powder-toy` `legacy_enable`；`12-mindustry` `BuildingComp.writeBase/readBase` 自认 legacy mess | 一个构建一套规则语义；旧规则只经存档迁移；feature flag 设到期日 |
| 11 | 把宿主容器/反射当长期契约 | `33-zhulu-rebuild` 字符串类型名补丁致 5 守卫空枪；`31-neomodloader` publicized 不可卸载 | 公开稳定 API + 版本号 + 登记/回查；反射仅移植期 |
| 12 | 数据驱动缺加载期校验、字符串弱类型参数树 | `10-project-porcupine` 原型失败仍注册、`Parameter` 全字符串字典；`27-neighborly` `"type"` 拼错运行时才报 | 严格 schema + 引用完整性 + 强类型 RON + 加载失败即停指出 ID |
| 13 | 用数组下标/字符串哈希当稳定 ID 或跨端指纹 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`；`34-worldbox-multiplayer` `string.GetHashCode()` | 稳定字符串/单调 ID + 读档重映射；稳定哈希（FNV-1a/SHA-256/blake3） |
| 14 | `serde(default)`/缺字段静默忽略当迁移；未读字段不审计 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100`；`02-gaia-maker` RON 冗余项被忽略 | `saveVersion` + 显式迁移链 + 未读字段报告（正面：`18` `report_unvisited`） |
| 15 | 用意志力/文档约定代替机器门禁；空 catch 吞异常 | `07-keeperrl` `check_serial.sh` 只比字段名；`08-dwarfcorp` `catch (Exception) { }`；`02-gaia-maker` CI 0 测试 | 真实集成/契约测试 + 数据 lint + 门禁二值化 + 限频告警 |
| 16 | LLM 直接写状态、无超时/无持久化/无鉴权 | `30-worldbox-llm` 全量替换状态、无 `AbortController`、`DEFAULT_API_KEY` 回退 | 提案+规则裁决+双钳制+fallback；统一 LLM 网关；录制回放与预算熔断 |

> 完整 48 条 + 附录补充条目见 `synthesis/themes/20-engineering-pitfalls-community.md` 与 `20-engineering-pitfalls-community.appendix.md`（第 07 册将逐条展开并映射到 43 项目评测矩阵）。

### 7.6 证据戳落盘位置（与蓝图/总纲的衔接）

- **证据台账** `synthesis/blueprint/evidence-ledger.md`：EV-01…EV-30 为前作/代码事实/推算，EV-P01…为原型实测；每行 7 列（编号、核心值、来源:行号、状态戳、口径、允许使用的章节、备注）。新增条目走 §5 流程（提交 `evidence-request` 到 INBOX）。
- **原型结果** `synthesis/blueprint/prototype-results.md`：每个原型一节（构建/命令/硬件/口径 → 结果表 → 对预算的结论与 `[待验证]`）；`prototype/sim-core`（EV-P01–P16）、`prototype/render-demo`（EV-P17–P24）、`prototype/script-bench`（EV-P25–P28）、`prototype/content-schema`（EV-P29–P32）、`prototype/pixelfx`（EV-P33–P35）均已落盘并登记（`[原型未迁移]`）。
- **数字引用检查**：证据台账 §6 给出正则检查建议（六档戳、EV 引用、行内依据锚点、黑名单；同一段混引 EV-01 与 EV-02 的启发式）。R2/R3 审校执行；`check-anchors --ledger` 进 `verify` 的 `docs` 步。
- **未验证项**：每章须有“开放问题/待验证”小节（R1 章节模板 N+4），并在总纲集中登记；本册的开放项见 §11。

## 8. IDEAS LAB 采纳状态

### 8.1 机制与已生效裁决

IDEAS LAB（`synthesis/ideas/`，登记表 `IDEAS_REGISTRY.md`）的通道是“立项 → 探索 → 正反辩论 → 主进程裁决 → 决策笔记/蓝图回填”。截至 2026-12-17，三项首批议题**均已裁决**（`CONFLICT_ADJUDICATION.md` §E 更新、各议题 `verdict.md`、`R0-DEC-03/04/05/12`、`〔R0:§3.1.1〕`）；裁决原则仍是“**核心模拟内核不依赖脚本/模型运行时；外围能力默认关闭、只读观察、只产 `Intent`/数据、失败回退规则 AI**”。

| 编号 | 裁决状态 | 一句话结论 | 主要落点 |
|---|---|---|---|
| I-01 生物行为脚本/可编程 API | **B `adopted`；C-lite `deferred`；D `deferred`** | 生物/规则行为以内置**数据 DSL**（RON `RuleDef`：`trigger → when → then`）＋ Mod 数据 overlay 承载；`wb_api` 预留 `AgentFacts/Observation/Intent/Effect` 与 H01–H19 订阅点；**不建 `wb_script`、不公开 ABI、不实现脚本 VM** | 05/13/23 章、R0 `CRATE-06`/`SYS-0004`/`BUD-SCRIPT`/`GATE-13` |
| I-02 极小快速决策模型 | **B0 `adopted`；B1/C `deferred`；D `rejected`** | 离线调参/训练 → 固化为**可读 RON 权重/参数表**（5–32 维线性权重/参数向量，`wb_data` 的 `weights.ron`/`RuleDef` 扩展）→ 运行时**纯 Rust 确定性求值**（整数/Q12 或受控浮点＋派生种子）＋**可解释理由输出**（每条权重对应命名考虑项）；**不引入推理框架/神经网络运行时、不建 `wb_intuition` crate**；AI 主路径仍为规则/效用 | 05/10/13/20 章、`〔R0:C-03/CRATE-03〕` |
| I-03 完备内容 API 体系 | **B 分阶段 `adopted`；C `rejected`；D 仅吸收编辑体验** | `wb_data` 不改名、不建 `wb_content`；**P0**＝Rust 类型 SSOT + RON + `ContentDiagnostic` + 未读字段审计 + 稳定内容 ID + `schema_version` + `content_hash` 分层 + 闭集 Patch + 加载阶段 0–5；**P1**＝生成派生物（ID 常量/JSON Schema/文档/测试注册表）+ Mod overlay 校验 + `mod_data`（段 20）+ H01–H19；**P2**＝lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型；**P3**＝可视化编辑器后置；不用 `bevy_asset` 作内容主加载器，不实现脚本层 | 02/13/20/23/26/27 章、`〔R0:C-03/CRATE-03〕` |

### 8.2 I-01：数据 DSL 正式路线与 C-lite/D 的重访门槛

- **已采纳的 B（立即执行）**：① 生物/规则行为用 RON `RuleDef`（`trigger → when → then`，条件/权重/效果/元数据 schema 化）＋ Mod 数据 overlay（追加/覆盖/继承/闭集 Patch，校验＋版本化）承载；② 类型与文档层面预留扩展端口（`wb_api` 的 `Observation`/`Intent`/`HookHost`/`Hierarchy` 相关类型与 H01–H19 订阅点），**R1 蓝图 05/13/23 章写明端口但不实现脚本 VM**；③ 所有规则求值遵循 C-04 五条硬约束（只扩展四类——考虑项/条件纯函数、权重/效用曲线数据、事务内可按 `source` 回滚的 Effect/完成回调、自定义工作/事件/节点元数据注册；不进每 tick 核心循环；不直接改世界/不持实体引用；只读快照＋`derive_seed` 派生 RNG＋限时/限调用沙箱＋错误告警降级；VM 选型只做离线评估）；④ 失败/缺省回退原生规则 AI。
- **暂缓的 C-lite（可选沙箱脚本层 Rhai/Luau/WASM）**：蓝图只写“触发条件＋设计草案（附录）”，**不创建 `wb_script` crate、不公开 ABI、不承诺兼容**；`SYS-0004 SCRIPT`、`BUD-SCRIPT`（当前恒为 0；若重访通过起点 0.10–0.20 ms 全脚本合计）、`GATE-13` 均为保留项。**重访条件（全部满足才评估，见 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`）**：核心玩法闭环（P1）稳定、数据 DSL schema v1 冻结；内容/Mod 作者出现 DSL 无法表达的真实需求清单（≥5 个具体用例）；原型 `prototype/script-bench` 已实测登记 EV-P25–P28（`[原型未迁移]`，GAP-P03 关闭；0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）显示脚本调用可控制在 0.2–0.4 ms / 4 ms 预算内且确定性/回放可验证；具备 6–9 人周的独立排期。
- **后置的 D（开放编程竞技场：WASM ABI＋ELO＋幽灵回放）**：仅在 C-lite 落地并验证后作为独立外围模式，不与核心模拟耦合。
- **探索结论留档**（`exploration.md`/`exploration-SUMMARY.md`/`debate.md`）：编程对抗游戏共同骨架＝只读视图→每刻意图/命令→刻末统一裁决、下一拍生效→显式 Memory/实例状态→每刻硬预算→超限中止/禁用→回放靠确定性；无案例允许脚本直写世界。日志：预算紧张（4 ms 步内 CA 全图 1.79 ms、规则/效用 ≤0.30 ms 子预算、脚本运行起点 0.1–0.2 ms、硬上限 0.4 ms）、C-lite 6–9 人周/D 8–16 人周成本被低估、与数据 DSL 能力高度重叠，故按“合理最优、不为小部件牺牲整体”先做 B。

### 8.3 I-02：B0 权重表机制（无新 crate）

- **已采纳的 B0（立即执行，作为数据/调参机制，不是新运行时）**：离线工具（数据表/脚本/可选回归或进化调参）优化行为权重、效用曲线、参数系数后，固化为**可读的 RON 数据表**（5–32 维线性权重/参数向量，归 `wb_data` 的 `weights.ron`/`RuleDef` 扩展）；运行时由**纯 Rust 确定性函数**求值（整数/Q12 或受控浮点＋派生种子）；**可解释**：每条权重对应命名考虑项并可输出“理由”（支撑“每个生物都有理由”卖点）；失败/缺省回退规则 AI；与 I-01 数据 DSL 共用加载/校验/`content_hash`。AI 主路径仍是规则/效用（C-01），权重表只是其数据化参数来源。
- **暂缓的 B1（小 MLP 权重表＋手写内核）与 C（可选 tract/ONNX 模块）**：只保留“可选直觉层”端口与重访触发条件，不建 crate、不承诺 ONNX 兼容。**重访条件（全部满足再评估 2 周 spike）**：核心闭环稳定、数据 DSL 冻结、出现规则/线性权重无法覆盖的真实行为需求 ≥5 例、`prototype/script-bench` 实测显示推理/调用开销可控（≤0.1–0.2 ms/tick 总量级）、有独立排期（5–12 人周）。
- **拒绝的 D（GPU 批量每生物推理）**：与“GPU 仅视觉层、不承载权威”的裁决冲突（A-02/专题 11），且吞吐瓶颈与收益不匹配。探索结论：小模型作为可见个体默认决策器会破坏可解释性、确定性与 4 ms 预算；故仅保留外围端口。

### 8.4 I-03：内容 API 分阶段路线（`wb_data` 不改名）

- **P0（立即，I2 实现阶段首个 `wb_data` 里程碑）**：① Rust 类型 SSOT（`CreatureDef`、`RuleDef`、`BiomeDef`、`PowerDef`、`ItemDef` 等强类型定义）+ RON 序列化；② 加载期校验 + `ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）+ 未读字段审计（未知字段拒绝/告警分级）+ 稳定内容 ID + `schema_version` + `content_hash`（source/data/rule_hash 分层）+ 闭集 Patch（append/override/remove）；③ 内容加载阶段 0–5（读入→解析→校验→继承/补丁解析→索引构建→冻结哈希），确定性内容哈希，热重载默认关闭。
- **P1**：生成派生物（ID 常量、JSON Schema、文档/图鉴 Markdown、测试注册表）；Mod overlay 校验与 `mod_data`（R0 段 20，〔R0:C-03/SAVE-20〕）；H01–H19 钩子点与 `wb_api` 四件套；未读字段/版本兼容诊断。
- **P2**：内容 lint、单向 CSV 导入/导出、AST 迁移链（四轴版本化：schema/内容/存档/规则）、`SafeFields` 热重载离线原型（仅编辑器模式）。
- **P3**：可视化编辑器后置（仅借鉴 LDtk/Tiled/Aseprite/JSON Schema 的编辑体验）；**C（一步到位完整内容平台）rejected**；不把 `bevy_asset` 当内容主加载器；不实现脚本层。
- **硬约束**：schema 版本号必填；稳定内容 ID 不得复用/改名；确定性 `content_hash`；运行期不执行任意代码；校验错误统一 `ContentDiagnostic`；热重载默认关闭且在非确定性编辑模式；source/data/rule_hash 三者分离并进存档/回放校验；“600 物种 × 2–5 万规则”须给出索引与求值预算（与 PERF_BUDGET/GAP-P17 对齐）。
- **重访触发**：内容制作规模超出 RON＋代码生成能力（如非程序人员实时编辑/复杂图形化逻辑编排）→ 评估 P3 编辑器；需要运行期动态脚本 → 回到 I-01 C-lite 触发条件。

### 8.5 统一治理门槛（保留供未来议题使用）

任何新设想或重访（I-01 C-lite、I-02 B1/C、I-03 P3 等）仍须满足：① 有探索报告与正反辩论记录；② 不破坏零依赖内核与单步预算（有原型实测或有界预算）；③ 确定性可复现（进 `world_hash` 或显式排除并录制回放）；④ 失败可回退规则/原生 AI；⑤ 有明确成本上限与退出条件；⑥ 裁决写入决策笔记并回填相关章节。

## 9. 《经验大全》使用指南与各册地图

### 9.1 文档体系与阅读顺序

本《大全》的层次（也是“任何结论可从总纲下钻到源码锚点”的追溯链）：

```text
证据层   reports/<id>/SUMMARY.md（速览）→ REPORT.md / ESSENCE.md / APPENDIX.md / DEEP_DIVE_*.md / EXTRA_INDEX.md
   │         └─ 源码锚点 project_id:path:line（43 个目标：37 仓库 + 1 wiki + 5 网页）
   ▼
专题层   synthesis/themes/NN-<slug>.md（20 个专题，每个含：一句话结论 / 执行摘要 / 共识 / 冲突 / 算法速查 / 决策树 / 避坑 / 行动项 / 锚点汇总 / 覆盖缺口）
   │         └─ 专题决策笔记 synthesis/themes/notes/...；附录 NN-*.appendix.md
   ▼
裁决层   synthesis/CONFLICT_ADJUDICATION.md（A-01…A-03、DR-01…DR-08、C-01…C-04、D-01…D-10）+ TERMINOLOGY_GLOSSARY.md
   ▼
分册层   synthesis/volumes/01…07（教材化：总论 → 底层 → 时间/实体/AI → 宏观 → 蓝图专题 → 数据/工程 → 红宝书与矩阵）
   │         └─ 分册决策笔记 synthesis/volumes/notes/...（择优晋升 .agents/notes/）
   ▼
总纲层   synthesis/MASTER_ARCHITECTURE_BIBLE.md（故事、全景图、术语、决策矩阵、路线图、索引）
   │
蓝图层   草案 00–18（19 份，只读基线）+ 新增 19–27 章（元素物理、生物图鉴、天气灾害与神力、宏观历史、联机/Mod、LLM、美术规格、Demo 用例、术语索引）
   │
台账层   synthesis/blueprint/evidence-ledger.md（数字唯一来源）+ prototype-results.md（实测）+ PROTOTYPE/IDEAS
```

**推荐阅读顺序**：① 先读总纲与本册（01）；② 按角色读 02–07（见 §9.3）；③ 需要某个机制细节时回查对应专题（见 §9.4）；④ 引用数字前查 `evidence-ledger.md` 与 `prototype-results.md`；⑤ 需要源码证据时沿 `project_id:path:line` 回读 `repos/<id>/`（只读，行号随上游版本可能漂移，检索时以“路径 + 符号名”为准）。

### 9.2 七册地图

| 册 | 标题 | 核心问题 | 主要来源专题 | 何时读 |
|---|---|---|---|---|
| **01**（本册） | 总论与参考架构 | 造什么、五大支柱、六层架构与 crate、三档规模、P0–P3、技术栈、质量门、IDEAS LAB、怎么用这套书 | 04、05、11、20 + 各册摘要 | 所有人第一本 |
| **02** | 底层世界：网格、元胞物理、地形、水文与气候 | 16 B 注册表、生成管线、水文气候、群系演替、元素覆盖层、CPU/GPU 边界、参数与预算 | 01、02、03、18、10、19 | P0 内核/世界生成/渲染；修订草案 03/04/13 |
| **03** | 时间、实体、AI 与寻路 | tick 模型/分频/LOD/离屏；实体生命周期；需求情绪技能；FSM/BT/效用/HTN/ThinkTree/LifeEvent；Job/预留；寻路与空间索引；AI 预算 | 05、06、07 | P0–P2 内核/个体 AI/调度 |
| **04** | 宏观模拟：文明、经济、生态演化与叙事 | 聚落/国家/外交/战争；文化/宗教/语言；人口迁徙；T0–T3 经济；生态与 Auto-Evo；关系/事件史/故事筛选/涌现叙事；LLM 定位 | 08、09、10、16、17 | P1–P3 宏观系统/叙事 |
| **05** | 架构范式、性能、并发与 GPU | ECS vs Actor vs 数据驱动 vs OOP 的论证；定向事件与解耦；数据布局；多线程与预算；SIMD/缓存；GPU；确定性；网络同步 | 04、05、11、14 | 架构评审/性能优化/联机预研 |
| **06** | 数据、存档、Mod、工具链与逆向工程 | 原型/继承/校验/热重载；脚本绑定；Mod 加载器/钩子/反射；WorldBox 内部对象模型与 Mod 生态；DF 逆向；存档/迁移/回放/调试；编辑器 | 12、13、14、17、18 | P1–P3 数据/Mod/工具链 |
| **07** | 工程化、避坑红宝书与项目评测矩阵 | 构建/测试/CI/基准/数据校验/文档；43 目标评测矩阵；分阶段学习路径；避坑红宝书 48+ 条；失败项目复盘；未解问题 | 20 + 全部 | 开工前通读红宝书；选型/学习路线 |

### 9.3 按角色的阅读路径

- **P0 内核实现者（Rust）**：本册 §1.4、§2、§3、§4.3、§5.2、§7.2–§7.3 → 第 02 册 §1–§4、§9 → 第 03 册 tick/实体/调度 → 第 05 册数据布局与并行 → 专题 04/05/11/12。
- **世界生成/生态/气候**：本册 §4–§5 → 第 02 册全文 → 第 04 册生态/演化 → 专题 01/02/03/10/18。
- **个体 AI/工作/寻路**：本册 §3.3–§3.4、§4.3 → 第 03 册全文 → 专题 06/07。
- **文明/经济/叙事**：本册 §5.3–§5.5 → 第 04 册全文 → 专题 08/09/16/17。
- **渲染/美术/UI/工具**：本册 §4、§6.4、§8 → 第 02 册 §8 → 第 06 册工具链 → 专题 18/19 + `ext-research-rendering-animation.md` + `art-baseline-research.md`。
- **数据/Mod/脚本**：本册 §6.5、§8 → 第 06 册 → 专题 13 + `research-multiplayer-mod-llm.md` §3 + IDEAS I-01/I-03。
- **联机/LLM（P3）**：本册 §5.5、§8 → 第 04 册叙事 → 第 06 册 → 专题 14/17 + `research-multiplayer-mod-llm.md` §2/§4。
- **主进程/评审/审校**：本册 §7、§10、§11 → `CONFLICT_ADJUDICATION.md` → `evidence-ledger.md` → 专题 20 → 各册“开放冲突/待裁决”。
- **项目负责人/排期**：本册 §4、§5、§7.4 → 草案 `16-里程碑路线图.md` → 第 07 册失败复盘。

### 9.4 按问题的检索表

| 我想知道/想做…… | 先读 |
|---|---|
| 每格多少字节、字段怎么排、`state`/`flags` 谁权威 | 第 02 册 §1.2；A-01/D-01；专题 01 冲突 1 |
| 世界生成怎么保证同种子一致、编辑后如何局部重算 | 第 02 册 §3–§4；专题 01、18 |
| 火/水/元素怎么更新、为什么不是落沙 | 第 02 册 §7；A-02/A-03；专题 03 |
| 系统怎么排序、分频/错峰/时间轮/预算怎么写 | 第 03 册；专题 05；`research-sim-ai-pathfinding-perf.md` §1.3 |
| 个体 AI 选效用还是行为树、工作怎么分配 | 第 03 册；C-01；专题 06 |
| 寻路选 A* 还是流场、何时用 JPS | 第 03 册；D-06；专题 07 |
| 经济做到什么程度、价格怎么算 | 第 04 册；D-05；专题 09 |
| 生态演替与 Auto-Evo 怎么分层、要不要每 tick 跑 | 第 04 册；D-07；专题 02/10 |
| “点开任何一个人查一生”需要哪些数据结构 | 第 04 册；专题 16；T101–T103 |
| 存档格式/迁移/回放/失步诊断 | 第 06 册；专题 12；`research-multiplayer-mod-llm.md` §2 |
| Mod 怎么加载/启用/回滚、脚本怎么接 | 第 06 册；专题 13；D-09；C-04；§8 |
| 联机选锁步还是状态同步、断线重连怎么做 | 第 06 册；D-04；专题 14 |
| LLM 能做什么、绝不能做什么 | 第 04 册；theme-17；§8；INBOX 2026-12-17T20:45 |
| 天气/灾害/神力参数与预算在哪 | 21 章 + `grep` `research-weather-disaster-powers.md`；接口与预算键见 `〔R0:C-02/SYS-0015/0016/008B/0091、C-04/ENV-01〕` |
| 性能预算数字从哪来、怎么测、怎么防回归 | 本册 §7.2–§7.3；第 05 册；专题 11；`prototype-results.md` |
| 43 个参考项目各值不值得学、有哪些坑 | 第 07 册；专题 20 附录；`reports/<id>/SUMMARY.md` |
| 现在能不能开工、还缺什么决策 | 本册 §5.6、§10、§11；`SHARED_CONTEXT.md`、`INBOX.md` |

### 9.5 贡献、更新与索引维护

- **追加式文件**：`synthesis/blueprint/INBOX.md`（跨领域发现/纠错/裁决请求，格式见文件头）、`synthesis/volumes/EXTRA_INDEX.md` 与 `synthesis/themes/EXTRA_INDEX.md`（额外文档登记：`- <相对路径> — 一句话内容 — 字数 — 第 NN 册/专题 NN`）。只追加，不重写/删除他人条目。
- **决策笔记**：非平凡决定写 `.agents/notes/{proposed,implemented,rejected}/<class>/yyyy-mm-dd-topic.md`（`write-notes-like-deepseek` 格式：`# Agent Note:` / `Status:` / `## Problem` / `## Decision` / `## Alternatives considered` / `## Consequences`，简体中文，`implemented` 用现在时，禁提案态标题）；运行 `verify-agent-note-tree` 与 `verify-agent-note-format`；被新决定取代时留旧篇并互链（`implemented/` 不归档，除非用 `archive-agent-note.ts`）。
- **证据与数字**：新数字先登记 `evidence-ledger.md`（EV/EV-P，带口径与允许章节）或 `prototype-results.md`；文档中带状态戳与行内锚点；锚点须回读 `repos/` 或 `REPORT.md` 后标“已核验/仅报告”。
- **审校**：R1 融合 → R2/R3 审校（锚点存在性抽检、跨文档矛盾、遗漏与索引一致性、数字戳检查）；`verify-agent-note-*`、`check-anchors`、`gen-docs --check` 接入 CI。

### 9.6 主题覆盖矩阵与 R1 章责任（VR-19 / VR-25）

| 主题/领域 | 在《大全》的落点 | 本册处理 | R1 直接回读 |
|---|---|---|---|
| 15 战斗/健康/物品/建造 | 第 03/04 册相关节；蓝图 02/06/15 章 | 本册只在 P1 与 §4 交叉引用，不新写专节 | `synthesis/themes/15-combat-health-items-building.md`（含附录：RON Schema 草案、LOD 预算表） |
| 18 地图生成与编辑器 | 第 02 册 §3 + 第 06 册 §8.2 | §4 规模原型、§5.2 生成管线引用 | `synthesis/themes/18-map-generators-editors.md` |
| 19 渲染/UI/神力 | 第 02 册 §8、第 06 册 §8.2、第 05 册 §8、本册 §6.4 | 本册只给技术栈与边界 | `synthesis/themes/19-rendering-ui-god-tools.md` |
| 21 天气/灾害/神力 | 第 02 册 §7、第 04 册 §4.8/§8；蓝图 21 章 | 本册只引 `WeatherState` 接口与预算键（`〔R0:C-02/SYS-0015/0016/008B/0091、C-04/ENV-01〕`）；`WeatherKind` 13 种、雷暴/暴风雪/沙尘暴等时长与概率常量、`Thunderstorm`（如 240 tick）等参数与常量 owner＝21 章 + `synthesis/blueprint/research-weather-disaster-powers.md`；天气子帽 ≤0.13 ms【设计】计入 2a（`C-04/ENV-01`） | `research-weather-disaster-powers.md` + 21 章 R1 输入清单 |
| 25 美术素材规格 | 第 06 册、`ext-research-rendering-animation.md`、`art-baseline-research.md` | §6.4 视图层选型 | 同上 + 25 章 |
| 02/06/15 章（战斗/健康/物品/建造） | 见首行 | P0–P2 最小闭环不含复杂战斗；P1 起按主题 15 双轨与伤害管线接入 | 主题 15 + 第 03/04 册 |

## 10. 本册验收检查清单

### 10.1 架构自查（开工前逐条打勾；均以 `〔R0:…〕` 为准）

- [ ] 已选定规模原型（轻量 512² / 中型 1024² 默认 / 宏观 2048² 大档与压力档）并写明地图档 × 人口档 × 内容档；“统计群体（单位）”与“抽象人口（仅压力档，显式标注）”用词正确（§4.5、`〔R0:C-04/TIER-01…05〕`）。
- [ ] crate 依赖图是 `〔R0:C-03/CRATE-01…14〕` 的分层表 + `wb_api` 契约层：**13 active + 1 reserved（`wb_script` 保留不创建）**；无 `wb_engine`/`wb_replay`/`wb_testkit`；`wb_sim` 不依赖 `bevy_*`/`wb_render`/`wb_save`/`wb_net`/`wb_script`/`wb_mod`/`wb_narrative`；`wb_world` 不依赖 `wb_path`；`wb_render`/`wb_save` 不依赖 `wb_sim` 实现（§3.2）。
- [ ] 门禁命令通过：`cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu|wb_net|wb_script|wb_mod|wb_narrative'` 为空；`wb_render` 不含 `wb_sim|wb_save|wb_world`；`wb_save` 不含 `wb_sim`；workspace 任何 crate 不依赖 `wb_script`（`C-03/CRATE-15`、`GATE-02`）。
- [ ] 版本/构建：Bevy `=0.20.1`（或触发条件下 `=0.18.1`）；Rust 1.100.1、edition 2024、`resolver="3"`、`lto=thin`、`codegen-units=1`、`overflow-checks=true`（核心）、`#![forbid(unsafe_code)]`、禁 `-C target-cpu=native`、`bincode`/`rand` 不进内核（`C-03/BEVY-01`、`C-03/ENV-01`）。
- [ ] 唯一写入口：玩家/网络/Mod/脚本端口/叙事端口都只能经 `Command { seq, commit_tick, issuer, kind }`/`Intent`；`Issuer` 承载来源（不用 `CommandKind` 复制来源）；无旁路写列；重复 `seq` 幂等丢弃。
- [ ] 阶段：固定 **8 阶段**（`Phase::Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event`）+ 末尾 **`Publish` I/O 子步**，不写“9 阶段”；阶段 1/5/6/7/8 串行唯一写者；阶段 2/3/4 只读输入→分区私有缓冲（`PARTS=16`）→固定顺序合并；阶段 3/4/6 禁增删实体，走 `DeferredOps`（§3.3、`C-02/STAGE-*`）。
- [ ] `SystemId` 只取 `〔R0:C-02/SYS-*〕`（含 `WIND`=0x008B、`IGNITE`、`SPAWN`、`PATH_TIE`、`RUMOR`、`CONTENT_GEN`、`DOOM`、`RELATION`、`MOOD`、`REPRO`；`COMBAT`=0x0052 阶段 6、`WAR`=0x006B 阶段 7；无 `BATTLE` 单号）；不自造 `WorldGen/Elem/LIFE/Rule`。
- [ ] `OrderKey` 全序 `(tick, phase, priority, id)`，`id` 用稳定 `PermId` 兜底；`HashMap`/`HashSet` 迭代不进裁决；裁决路径无 `f32/f64`（`C-04/GATE-14`）。
- [ ] 随机只走 `derive_seed(seed, sys, entity, tick, salt: u64)`/`stream(...)`：`salt` 是固定 `SaltTag` 不是计数器；`entity` 用 `PermId`，全局/批次动作用 0；热路径无 `thread_rng`/`rand()`/时间种子（`C-02/HASH-01`）。
- [ ] 时钟与历法：固定 10 Hz；`MAX_TICKS=40`、`MAX_REAL=0.25 s`；1 年=400 tick、1 季=100 tick、账期月=40 tick（仅账期）、`DAY_TICKS=240` 仅昼夜相位（「季=120」作废）；倍速只多跑 tick；自动存档走时间轮 4096 桶＋溢出表（`C-02/STAGE`、`C-02/WHEEL-01`）。
- [ ] 每格字段：`TerrainBase` 12 字段、零填充、`size_of::<TerrainBase>() == 16`、`align == 4`；`state[1:0]` 火、`state[3:2]` 冰（火/冰唯一权威）、`state[7:4]=stage`；`flags` 无火/冰位；`flow_dir` 高 3 位方向/低 5 位等级、等级 0 时方向清零；`resource` 高 4 矿种/低 4 丰度（`C-01/H-*、STATE-*、FLAG-*`、`GATE-01`）。
- [ ] 层扩展：`EcoDynamic` 64×64（2 B/格 + 可选 `aux` 第 3 B）、`ElemChunk` 32×32（4 B/格：`kind+aux+temp_cx10`；另 128 B/块瞬态 `moved` 不入档不入预算）、`TerritoryChunk` 5 B/格仅聚落块；`shadow`/`river_flow` 为派生（`river_flow` 已删）；元素层独立子区 18C（`C-01/W-01…W-06`、`SAVE-18`）。
- [ ] 元素桥接：火/水仍以 `Burns`/`water` 为权威；扩散速度按 `p = v(m/s)/40`；活跃元素格 ≤64k/tick@1024²、粗格 ≤16k/tick，超限 `elem_backlog` 轮转不静默丢（`C-04/ENV-02/03`、`C-04/DEG-02`）。
- [ ] 延迟后果：定时事件/`ScheduledOp` 可序列化、带到期 tick，随段 16C 入档；不用 `sleep` 协程做延迟；时间轮桶数 4096。
- [ ] 内容：`wb_data` 不改名；加载阶段 0–5；`ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）；稳定内容 ID；`schema_version`；`content_hash` source/data/rule_hash 分层；闭集 Patch；未读字段审计；`freq.ron`/`weights.ron`；不用 `bevy_asset` 作主加载器；I-03 P0 范围（§6.5、§8.4）。
- [ ] 存档：段 **0–22 + footer `file_hash` + 子区**（`18C` 元素、`16C` 天气/灾害、`16D` 信仰/神话、`18D edit_log`、`16B` 市场/库存、段 11 `jobs_ops`、段 20 `mod_data`、21 `narrative_log`、22 `external_inputs`）；无 23–28；读档校验顺序 magic→版本→TOC→逐段 hash→`file_hash`→`rule_hash/content_hash`→段内校验→重建派生；读档失败不覆盖原档；`serde(default)` 不作迁移（`C-03/SAVE-00…22`、`GATE-05/06/11`）。
- [ ] 表现：`wb_render`/`wb_app` 只消费 `ViewSource`/`WorldView`/`FrameDelta`/`FxEvent`；`wb_render::ui` 为 UI owner（无 `wb_ui` crate）；工作线程只产 CPU 顶点、主线程上传 GPU；`SnapshotSync` 只映射可见档位实体；镜头不送入模拟；渲染降级只改视觉项（`C-03/CRATE-08/13`、`C-04/RENDER-06`）。
- [ ] 调度与 LOD：`freq.ron` 为分频唯一来源；LOD 四档由持久状态决定、入档、跨档保持 `PermId` 与守恒闸门；补结/积分须有等价测试（D12-08）；墙钟只做验收目标/降级触发/遥测，逻辑调度用固定工作量（`C-02/HASH-01` ⑥⑦、`R0-DEC-13`）。
- [ ] 性能门：`wb_headless bench` 唯一验收入口；四口径分开；1024² 常规 2.32 ms/峰值 4.00 ms（P99 ≤8 ms），512² ≤2/4、2048² ≤8/16、压力档 ≤12/24 尽力；2a 全图 1.79 ms 禁常态；路径常规 0.20–0.40、峰值子预算 0.50、1.0 ms 硬守卫；`alloc_per_step.p95==0`；无每 tick 全量扫描告警（`C-04/STG-*、GATE-07/08/09/10`）。
- [ ] 确定性门：L1＝同构建×同平台×同种子×同命令×同 `data_hash`×同线程数逐字节一致；1T vs 8T 同哈希为 GATE-03 子项；同种子 2000 tick 两次一致；镜头/渲染/UI 查询不改 `world_hash`；中点存读一致（`GATE-03`，原型 EV-P16 仅覆盖局部 CA/跳过/并行）。
- [ ] 外围层：`wb_script` 保留名、不创建、不出现在任何依赖；`wb_net` 在 P0–P1 恒 `false`；`wb_narrative` 默认 feature 关闭；`wb_mod` overlay 五阶段+事务启用+启动回查；任何失败回退原生规则（`GATE-02/13/15`、§8）。
- [ ] 扩展与战斗：新增系统走 R0 变更流程取号/登记 `freq.ron`/列 owner；战斗/健康/物品/建造按主题 15（LOD 分层+双轨、四段语义伤害 + 8 通道 Q12 枚举 + EffectQueue、`RecipeDef` 与 `Stock` 共用账本），见主题 15 与蓝图 02/06/15 章。
- [ ] 每阶段有可玩/可测/可存档/可回退交付物与停止规则；V0 三剧本（first-minute / first-accident / first-year）进 `verify`（§5.7、§7.4）。

### 10.2 文档/引用自查

- [ ] 本册所有数字带状态戳或 `[推断]`/`[待验证]`；原型数字带 `【原型实测·开发机】`、EV-P 编号（`evidence-ledger` v1.2 §7.2 / `PERF_BUDGET.md` v1.1 §2.1）与硬件/负载/口径；预算数字引 `〔R0:C-04/…〕` 并保留状态（`[设计冻结]`/`[待实测 GAP-Pxx]`）。
- [ ] 所有外部锚点格式为 `project_id:path:line` 或“专题 NN §节”；转引专题的锚点注明“转引专题 NN”；闭源 WorldBox 只写“公开观察/第三方观察”。
- [ ] 字段/`SystemId`/阶段/分频/crate/存档段/预算均以 `〔R0:C-01…C-04〕` 行号引用，未自行另起编号/偏移/段号/依赖；与 `CONFLICT_ADJUDICATION.md`（A-01…A-03、DR-01…DR-08、C-01…C-04、D-01…D-10、§E/§F）无矛盾；新冲突写入 §11 与 INBOX，不改他人文档。
- [ ] 与 `TERMINOLOGY_GLOSSARY.md` 统一用词一致；人口术语（统计群体/抽象人口）、历法（年 400/季 100/月 40 仅账期/日 240 仅昼夜相位）、群系“后者覆盖”、Auto-Evo 默认关已按裁决书写。
- [ ] 本册包含：`# 第 01 册：总论与参考架构`、`## 本册导读`、`## 执行摘要（≤800 字）`（汉字口径 ≤800）、`## 自研落地清单（Must/Should/Nice）`、`## 本册决策记录建议`、`## 参考来源索引`、`## 开放冲突与待裁决项`。
- [ ] 中文字符数 ≥12,000（统计口径 `[\u4e00-\u9fff]`），结构含表格/ASCII 图/mermaid/接口草图/检查清单。
- [ ] 额外文档（Agent Note 草稿）已由主进程登记到 `synthesis/volumes/EXTRA_INDEX.md`（本册作者不再自行追加）；跨领域发现追加 `synthesis/blueprint/INBOX.md`。
- [ ] Agent Note 草稿通过 `verify-agent-note-tree` 与 `verify-agent-note-format`（`AGENT_NOTE_ROOT=synthesis/volumes/notes`）。
- [ ] 引用的每份专题/蓝图/R0/台账文件真实存在；引用章节与专题实际标题一致；R0 行号可解析。

### 10.3 原型/代码自查（可执行）

- [ ] `cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 通过。
- [ ] `cargo test -p wb_core -p wb_api -p wb_data -p wb_world -p wb_save -p wb_path -p wb_sim` 通过（含 `size_of::<TerrainBase>()==16`/`align==4`、PRNG 向量、`Table` 世代回绕、RON 往返、`derive_seed` 固定向量）。
- [ ] `wb_headless validate-content --strict` 零错误；未读字段 0；`ContentDiagnostic` 带文件/行号/ID/字段路径。
- [ ] `wb_headless scenario --seed 135 --ticks 2000 --compare-threads 1,8 --hash` 一致；镜头/渲染开关对照一致；`--threads 1` 双实例逐 tick 一致（GATE-03）。
- [ ] `wb_headless scenario --ticks 1000 --save mid --load mid --ticks 1000 --compare` 一致；旧档金样迁移通过；8 种损坏变体拒绝且原档不变（GATE-05）。
- [ ] `wb_headless bench` 输出 JSON 并相对基线检查；`alloc_per_step.p95 == 0`（V0 后）；`path_ms_p95`、阶段 P95、`active_chunks`、`elem_backlog`、`deferred_evals` 入报告（GATE-07/08/09）。
- [ ] `verify-agent-note-tree` / `verify-agent-note-format` 输出 ok；`gen-docs --check` 与 `check-anchors --ledger evidence-ledger.md` 通过。
- [ ] `grep -rn "thread_rng\|SystemTime::now\|Instant::now" crates/wb_{sim,world,core}/src` 为零（或仅诊断遥测白名单）；`grep -rn "HashMap::iter\|f32\|f64" crates/wb_sim/src` 在裁决路径为零（GATE-14）。
- [ ] `cargo tree` 门禁命令全部为空（§3.2）；`wb_script` 不出现在任何依赖中。
- [ ] 若已接 `wb_net`/`wb_narrative`（P2/P3）：默认关闭；超时/失败回退测试通过；录制回放 strict 通过（GATE-15）；`wb_net` 在 P0–P1 恒 `false`。

## 11. 开放冲突与待裁决项（R0 v0.3.1 对齐后）

> 本节已按主进程 R0 v0.2→v0.3.1 裁决更新。Round 1 审校（VR-01…VR-25）中涉及本册的事项均已关闭（见 §11.1）；仍开放的事项如下，并写入 `synthesis/blueprint/INBOX.md` 的 vol-01 条目：

1. **未实测原型缺口（不阻塞文档，阻塞“设计冻结→实测达标”）**：render-demo EV-P17–P24（GAP-P02，`[原型未迁移]`；RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy；B4 内置 20k 未达、自研实例批次达）、script-bench EV-P25–P28（GAP-P03，`[原型未迁移]`；0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）已实测登记；`wb_headless bench` 整机基线（GAP-P18，预留 EV-P36+）、元素层 2b 与气候粗格（GAP-P15）、空闲机复测（GAP-P01）、B10/B11/集显/端到端呈现/UI 中文/真实阴影仍待实测。R0 `C-04/GATE-03…15` 多为“待激活”；本册所有预算数字均标 `[设计冻结]`/`[待实测]`，不得当已达标。
2. **P0–P3 ↔ M0–M14 阶段映射待写入蓝图 16 章**：本册 §5.1 的对照表（P0≈M0–M3+最小 M6；P1≈M4–M10；P2≈M11–M13+全面 M6；P3≈M14+新增 22–27 章）尚未由 R1 16 章 owner 落稿；`CONFLICT_ADJUDICATION.md` 旧“待裁决队列”已由 §F 标注关闭说明，`DECISIONS-BASELINE.md` §4 已改为 R0 索引，二者无需再改（仅留档）。
3. **R0 后续变更走 `[CONTRACT-CHANGE]` 流程**：本册未发现需要新增 R0 行的缺口；若 `weights.ron` schema（I-02 B0）或 `HookHost`/H01–H19 端口（I-01 B）在 R1 展开时需新增跨章类型，按 `〔R0:§5.3〕` 提 INBOX，不在分册/章内私定义。
4. **文档级提醒（非冲突）**：`PERF_BUDGET.md` §3.3 的旧 9 行阶段预算与旧“路径 ≤0.50”表述已由 `〔R0:C-04/STG-*、§4.2.1〕` 重分配/关闭（GAP-P17 关闭）；若 PB 升版，请同步保留 R0 行号引用。本册已统一改引 R0。

### 11.1 Round 1 审校（VR）修订记录（本册）

| VR | 处置 |
|---|---|
| VR-02/15/16/17 | 改为 R0 C-04/STG 常规/峰值两列（1024² 常规 2.32 ms/峰值 4.00 ms；PathQueue 1.0 峰值上限/硬守卫、常规 0.20–0.40 摊销；Planning 峰值 0.80=4u 0.30+4p 0.50；常规 0.50=0.20+0.30）；GAP-P17 关闭、旧 PB 九行标 deprecated；时间轮 4096 桶；阶段统一为 8 阶段（Command/Environment/Perception/Planning/Adjudicate/Move/Cycle/Event）+ `Publish` I/O 子步；EV-P01…P35 已并入 `evidence-ledger` v1.2 §7.2 |
| VR-03 | 16 B 热层改引 `〔R0:C-01/H-01…H-12〕`（12 字段零填充、含 `resource`；`state[1:0]` 火/冰、`state[7:4]=stage`；`flags` 去火/冰位）；`ElemChunk` 见 `C-01/W-02`（`kind+aux+temp_cx10`，另 128 B/块瞬态 `moved`）；撤销本册旧开放项 #4/#5 |
| VR-04 | 全册改用 `〔R0:…〕` 引用并在文件头声明 R0 唯一权威（当前 v0.3.1）；`DECISIONS-BASELINE.md` §4 仅索引 |
| VR-05/22 | crate 表整体重写为 `〔R0:C-03/CRATE-01…14〕`：13 active + 1 reserved（`wb_script` 不创建）；删除 `wb_engine`/`wb_replay`/`wb_testkit`；删除 `wb_world→wb_path`；对齐 `wb_save→wb_world/wb_data`、`wb_net/wb_narrative→wb_save`、`wb_api→wb_core` |
| VR-06/08 | 接口草图改用 R0 TYPE-01…22 名与字段（`FrameDelta`/`ViewSource`/`WorldView`/`Observation`/`Intent{actor,…}`/`Command{seq,commit_tick,issuer,kind}`/`Issuer`/`HookHost`/`OrderKey(tick,phase,priority,id)`/`PermId`）；`derive_seed/stream` 的 `salt: u64` 为固定标签非计数器；旧名标 deprecated 别名 |
| VR-07 | 删除自造 `WorldGen/Elem/BATTLE/LIFE/Rule` 等名；`SystemId` 只认 `〔R0:C-02/SYS-*〕`（含 `WIND` 0x008B；`BATTLE→COMBAT+WAR`） |
| VR-09/12 | §8 按裁决重写（I-01 B、I-02 B0、I-03 B 分阶段；`wb_script` 保留不建）；默认档人口改“2,000 具名 + 20,000 统计群体”，压力档才用“200,000 抽象人口（显式标注）” |
| VR-10/11 | 群系改“后者覆盖（最后匹配者生效；`rocky-wasteland` 首位，M-02）”；历法改“年 400 / 季 100 / 账期月 40 / 日 240 仅昼夜相位”；「季=120」作废 |
| VR-14 | `20-powder-toy:src/simulation/Simulation.cpp:3132-3136`→`700-702`；`23-thrive:src/auto-evo/CalculatePopulation.cs`→`steps/CalculatePopulation.cs`；`MichePopulation.cs`→`simulation/MichePopulation.cs` |
| VR-18 | L1 口径统一为“同构建×同平台×同种子×同命令×同 `data_hash`×同线程数逐字节一致；1T vs 8T 同哈希为 GATE-03 子项” |
| VR-19/25 | 新增 §9.6 主题覆盖矩阵（15/18/19/21/25）与天气/灾害/神力参数 owner（21 章 + `research-weather-disaster-powers.md`）；P1 增加主题 15 交叉引用 |
| VR-20/21 | EXTRA_INDEX 主文登记由主进程统一处理（本册不改 EXTRA_INDEX）；执行摘要按汉字口径 ≤800 |
| VR-24 | 增 Auto-Evo 默认关闭（零随机零副作用、启用需入档 PRNG 子流与 `data_hash`）；全册引 R0；Bevy 0.20.1 引 `C-03/BEVY-01` |

## 自研落地清单（Must/Should/Nice）

| 级别 | 编号 | 动作 | 技术方案/依据 | 预估工作量/风险 | 落点 |
|---|---|---|---|---|---|
| **Must** | M1 | 冻结参考架构与 crate 依赖门禁 | §3.2 分层表 + `wb_api` 契约层；`cargo tree` 门禁；`unsafe` 白名单；`rust-toolchain.toml` 固定工具链 | 1–2 人日 / 低 | P0、02 章、CI |
| **Must** | M2 | 定义 `wb_api` v1 契约与 `WB_API_VERSION` | `Command{seq,commit_tick,issuer,kind}`/`Intent{actor,…}`/`Observation`/`FrameDelta`/`ViewSource`/`WorldView`/`PowerOp`/`PowerHandler`/`Receipt`/`RefuseReason`/`HookHost`/`PassGrid`（`〔R0:C-03/TYPE-01…22〕`；§3.4）；serde schema + 契约测试 | 2–3 人日 / 中（只增不改纪律） | P0、06 册 |
| **Must** | M3 | 固定 10 Hz 双时钟 + 命令队列 + 8 阶段管线 | 阶段表写死/启动期拓扑校验；`MAX_TICKS=40`、`MAX_REAL=0.25 s`、`DAY_TICKS=240`（仅昼夜相位）、1 年 400/季 100/账期月 40；`OrderKey(tick,phase,priority,id)` 全序；8 阶段+`Publish` I/O 子步；暂停/倍速/单步语义表（`〔R0:C-02/STAGE〕`） | 3–5 人日 / 中（命令时刻切分与暂停/变速交界是测试重点） | P0、第 03 册、专题 05 |
| **Must** | M4 | 三层混合内核与字段注册表 | 场层 32×32 SoA（16 B/格 `TerrainBase` 12 字段零填充 + 暖层 `EcoDynamic`/`TerritoryChunk` + 元素层 `ElemChunk` 4 B/格）；实体层分域列式表 + `Table<T>` + 稳定 `PermId` + 稀有旁表；`size_of::<TerrainBase>()==16` 与 `offset_of!` 断言（`〔R0:C-01/H-*、W-*〕`） | 1–2 周 / 中 | P0、第 02 册、A-01/D-01 |
| **Must** | M5 | 确定性三件套与 `wb_headless` 三入口 | 无状态 `stream()`；显式 `RngStream` 入档；`state_hash` 白名单；双实例逐 tick；`scenario/longrun/bench` 与正式入口同源 | 3–5 人日 / 中 | P0、§7.2、专题 12/20 |
| **Must** | M6 | RON 内容管线与 `validate-content --strict` | 阶段 0–5 加载（解析→注册→继承/延迟→patch→校验→指纹）；`deny_unknown_fields`；未读字段；死配置双向核对；`data_hash` | 3–5 人日 / 中 | P0、§6.5、专题 13 |
| **Must** | M7 | 存档版本头 + 迁移链 + 原子写 + 3 代备份 | `SaveHeader`；`migrate_vN_to_vN+1` 纯函数；tmp+replace；旧档金样 + 8 种损坏变体；读档失败不覆盖 | 3–5 人日 / 中 | P0–P1、专题 12 |
| **Must** | M8 | 一条 `verify` 命令 + 证据包 | §7.2 流水线（fmt/clippy/deps/unit/content/determinism/save/golden/notes/docs + nightly longrun/bench/migrate） | 2–3 人日 / 低 | P0、专题 20 |
| **Must** | M9 | 只读帧契约 + 表现层分离 | `ViewSource` 发布 `WorldView`/`FrameDelta`（三缓冲/`ArcSwap`，〔R0:C-03/TYPE-01…03〕）；`SnapshotSync` 只映射可见档位实体；工作线程只产 CPU 顶点、主线程上传；镜头/渲染不改哈希 | 3–5 人日 / 中 | P0、§3.2、专题 19 |
| **Must** | M10 | 证据戳与数字纪律落地 | `evidence-ledger`（EV/EV-P，v1.2 §7.2）+ `PERF_BUDGET.md` v1.1（实测汇总，派生自 `prototype-results.md`）+ `〔R0:C-04/…〕`（预算唯一权威）为数字来源；六档戳 + `【原型实测·开发机】` + EV-P 编号；无戳数字视为未验证 | 2 人日 + 持续 / 低 | 本册 §7、DR-04/D-10 |
| **Should** | S1 | 三档规模原型与内容档基准 | 轻量/中型/宏观参数表（§4.5）；C0/C1/C2 基准档（40/150/300 物种、1k/5k/10k 规则；M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k）；四档预算（512²/1024²/2048²/压力档） | 3–5 人日 / 中 | P1–P2、专题 11 |
| **Should** | S2 | 分频注册表 + 哈希错峰 + 时间轮 | `freq.ron`（`FreqSpec`：系统/周期/相位盐/依赖阶段/预算键；`〔R0:C-02/FREQ〕`）；时间轮 4096 桶＋溢出表（`C-02/WHEEL-01`）；相位用 `derive_seed`/`Hash` 派生；写 `data_hash` | 3–5 人日 / 中 | P1–P2、专题 05 |
| **Should** | S3 | 同线程固定工作量预算状态机 + 只读并行 | 流场/寻路/年度结算 `poll(budget)`；阶段 2/3/4 `PARTS=16` 固定分区；串行 `OrderKey` 提交；墙钟只遥测 | 3–5 人日 / 中 | P2、专题 11 |
| **Should** | S4 | LOD 四档与离屏守恒闸门 | `Loaded/Settled/Periphery/Background` 持久分区；提升/降级“流入/流出/补算”；稳定 ID 跨档；聚合可展开成员 ID | 5–8 人日 / 高 | P2、D-02/D-07 |
| **Should** | S5 | 三档规模看板与回归门 | `bench --profile all` JSON；P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 失败；`speed_requested vs achieved`；软件渲染单列 | 2–3 人日 / 低 | P1–P2、§7.2 |
| **Should** | S6 | 编排文档收口 | P0–P3↔M0–M14 对照写入 16 章；R1 章 owner 按 `[CONTRACT-CHANGE]` 走 R0 变更（crate 表/脚本预算/待裁决队列关闭/EV-P 合入已由 R0 v0.2→v0.3.1 与 evidence-ledger v1.2 关闭，§11） | 1 人日 / 低 | 主进程、16 章 |
| **Should** | S7 | IDEAS LAB 裁决回填 | I-01 B（数据 DSL、Mod overlay、端口预留；不建 `wb_script`，C-lite/D deferred）；I-02 B0（`weights.ron` 可读权重表＋纯 Rust 确定性求值、可解释理由，无新 crate）；I-03 B 分阶段（P0–P3）；回填 05/10/13/20/23 章；统一晋升/重访门槛写入 00/02/13 章（§8、`〔R0:§3.1.1〕`） | 1–2 人日 / 低 | P1 起、§8 |
| **Nice** | N1 | Bevy 渲染 A/B 原型（`prototype/render-demo`） | 内置 `Sprite` vs 自研实例批次；32×32 分块瓦片 vs `TilemapChunk` vs `bevy_ecs_tilemap`；20k 可见精灵帧时间实测；像素相机 150 行 | 1–2 周 / 中 | P0–P1、`ext-research-rendering-animation.md` §9 |
| **Nice** | N2 | I-01 C-lite 重访评估（当前 deferred） | 仅当重访条件全部满足（P1 闭环稳定、DSL v1 冻结、≥5 真实用例、`script-bench` 证明 0.2–0.4 ms/4 ms 内且可验证、6–9 人周独立排期）；当前不建 `wb_script`、不公开 ABI；保留 `SYS-0004/BUD-SCRIPT/GATE-13` | 条件触发后 6–9 人周 / 高 | P3 之后、§8.2 |
| **Nice** | N3 | 平台/Web 实验（WASM） | 内核保持单线程（rayon 退化顺序）；Worker 纯数据边界；GPU 仅视觉层；不在 P0–P2 | 1 周 / 中 | P3 后 |
| **Nice** | N4 | 外部调试桥 / 协作式暂停点（装配在 `wb_app`，无 `wb_engine`） | 帧末唯一让路点 + RAII 锁；只读 `WorldView` 快照 + 有界命令 + 权限/回合门 + 主线程调度器 | 1 周 / 中 | P3 |
| **Nice** | N5 | 性能看板与历史趋势 | 基准结果入库、按 commit 画趋势；`tracing-chrome`/flamegraph/dhat 接入 | 2–3 人日 / 低 | P2 后 |

## 本册决策记录建议

以下决策建议由主进程审阅后沉淀到 `.agents/notes/implemented/architecture/`（草稿已按 `write-notes-like-deepseek` 格式写入 `synthesis/volumes/notes/implemented/architecture/`，`verify=ok`）：

1. **[已写草稿] `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-01-reference-architecture.md`** — 《新世界盒》总纲参考架构：六层边界、13 active + 1 reserved（`wb_script` 不创建）、三层混合内核、8 阶段+`Publish` I/O 子步、单一命令写入口、`ViewSource`/`WorldView`/`FrameDelta` 只读契约、三档规模原型、P0–P3 路线与技术栈锁定（Rust 1.100.1 + Bevy `=0.20.1` + RON + 自研确定性内核）；R0 v0.3.1 为字段/SystemId/阶段/分频/crate/存档段/预算唯一权威。建议晋升为 `.agents/notes/implemented/architecture/2026-12-17-reference-architecture-six-layers.md`（或保留现名）。
2. **[已写草稿] `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-01-ideas-lab-adoption-boundary.md`** — IDEAS LAB I-01/I-02/I-03 裁决落盘：I-01 B（数据 DSL + Mod overlay + 端口预留；不建 `wb_script`，C-lite/D deferred）、I-02 B0（离线调参→可读 `weights.ron`→纯 Rust 确定性求值+可解释理由；B1/C deferred、D rejected）、I-03 B 分阶段（P0–P3；WASM 运行时/编辑器 deferred）与统一重访门槛。建议晋升为 `.agents/notes/implemented/architecture/2026-12-17-ideas-lab-peripheral-boundary.md`。
3. **[建议主进程另立] 证据戳与 `verify` 门禁决策**：六档状态戳 + `【原型实测·开发机】`（EV-P）+ `evidence-ledger` v1.2 / `PERF_BUDGET.md` v1.1（实测）与 `〔R0:C-04〕`（预算权威）数字源 + 一条 `verify` 流水线（§7）——可与现有 `2026-12-17-knowledge-deliverables-schema.md` 合并或互链。
4. **[建议主进程另立] P0–P3 ↔ M0–M14 阶段映射与停止/回退规则**：V0 垂直切片门、M3 规模基线门、内容/存档/性能/发布门与“不换技术栈先缩范围”规则（§5.1、§5.7、§7.4）——写入 16 章时同步立 Note。
5. **[建议主进程另立] 技术栈版本锁定与依赖禁令**：Bevy `=0.20.1`（仅触发条件下 `=0.18.1`）、Rust 1.100.1/edition 2024、`bincode`/内核 `rand` 禁用、`bevy_ecs` 不进内核、`libm` 钉版/查表、13 active + 1 reserved crate 表（`〔R0:C-03/BEVY-01、ENV-01、CRATE-01…14〕`；§6.3–§6.6）——写入 02 章时同步立 Note。

## 参考来源索引

### A. 专题文件（20 个）

| 专题 | 文件 | 本册使用要点 | 本册章节 |
|---|---|---|---|
| 01 世界生成：地形、板块构造、水文与气候 | `synthesis/themes/01-worldgen-terrain.md`（含 `.appendix.md`） | 生成期管线 + 子种子、16 B 注册表、层流、确定性分级 | §2.3、§3.5、§4.3 |
| 02 生态、生物群系与生态演替 | `synthesis/themes/02-ecology-biomes.md` | 群系/演替/承载力/事件四分离、三层生态 | §1.2、§4.4、§5.4 |
| 03 元胞自动机与网格物理 | `synthesis/themes/03-cellular-automata-grid-physics.md` | CPU 顺序确定型 + 稀疏元素覆盖层、数据反应表、活跃块 | §1.2、§2.3、§4.3 |
| 04 架构范式对比 | `synthesis/themes/04-architecture-paradigms.md`（含 `.appendix.md`） | 六层架构、crate 表、数据流、脚本边界、决策树 | §3 全节、§6.3 |
| 05 模拟循环、系统调度与时间抽象 | `synthesis/themes/05-simulation-loop-scheduling.md` | 固定 10 Hz、倍速=多跑刻、分频/时间轮/预算、LOD、暂停语义 | §2、§3.3、§4 |
| 06 智能体 AI 与工作调度 | `synthesis/themes/06-agent-ai-jobs.md` | 效用 + Job 阶段机 + 预留、认知 LOD、HTN 仅关键个体 | §1.2、§2.1、§4.3 |
| 07 寻路、空间索引与影响图 | `synthesis/themes/07-pathfinding-spatial-index.md` | 8×8 桶 CSR + 分区 + A* poll + 流场 + PathQueue | §1.2、§3.4、§4.3 |
| 08 文明、政治与外交 | `synthesis/themes/08-civilization-politics.md` | 具名名册 + 距离桶疆域 + 40/120/400 周期 + 编年史分级 | §5.4 |
| 09 经济、贸易、市场与生产链 | `synthesis/themes/09-economy-trade-production.md` | T0–T3、价格反馈环、配方/库存、运行期必须 tick | §1.1、§5.4 |
| 10 生态进化与人工生命 | `synthesis/themes/10-evolution-artificial-life.md`（含 `.appendix.md`） | 三层生态、Auto-Evo-lite、显式种子 | §4.4、§5.4 |
| 11 性能优化、并行与 GPU | `synthesis/themes/11-performance-parallel-gpu.md` | 三层数据布局、活跃块/分频/预算、只读并行、GPU 仅视觉 | §3.3、§4.3–§4.4、§7.2 |
| 12 存档、序列化、确定性与回放 | `synthesis/themes/12-save-determinism-replay.md`（含 `.appendix.md`） | 确定性约束集、状态哈希、段快照 + 迁移链 + 回放 | §1.3、§3.4、§7.2 |
| 13 数据驱动、Mod 架构与逆向 API | `synthesis/themes/13-data-driven-modding-reverse.md` | RON 原型库 + 校验 + overlay + 事务启用 + 钩子表 | §6.5、§5.5 |
| 14 多人、联机与网络同步 | `synthesis/themes/14-multiplayer-networking.md` | 主机排序锁步 + 快照 cut-over + Epoch 门控（D-04） | §5.5、§1.2 |
| 15 战斗、健康、物品与建造 | `synthesis/themes/15-combat-health-items-building.md`（含 `.appendix.md`） | LOD 分层 + 双轨、单通道伤害管线、普查级预算 | §5.3、§5.4 |
| 16 社会关系、涌现叙事与 Story Sifting | `synthesis/themes/16-social-simulation-narrative.md` | 关系边表、LifeEvent、只追加事件账本、编年史、自建 Sifting | §1.2、§5.3–§5.5 |
| 17 LLM Agent 驱动世界模拟 | `synthesis/themes/17-llm-agent-world-sim.md` | 提案→裁决→事实/叙事、录制回放、预算熔断、默认关闭 | §8、§5.5、§11 |
| 18 世界生成器与地图工具 | `synthesis/themes/18-map-generators-editors.md` | 方形瓦片工作台、步骤表管线、两步命名、覆盖层注册表 | §4.2、§4.4、§5.2 |
| 19 渲染表现层、UI/调试/上帝工具 | `synthesis/themes/19-rendering-ui-god-tools.md` | 模拟-表现分离、Bevy 0.20.1、像素相机、覆盖层 LUT、PowerOp | §3.2、§6.4、§10 |
| 20 工程化、测试、社区治理与避坑 | `synthesis/themes/20-engineering-pitfalls-community.md`（含 `.appendix.md`） | `verify` 流水线、测试金字塔、里程碑门禁、48 条红宝书、风险清单 | §7 全节、§1.4 |

专题决策笔记：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-01…20-*.md`（与各专题同源，未在本册逐一列出）。

### B. 蓝图研究、台账与原型

| 文件 | 用途 |
|---|---|
| `synthesis/blueprint/00-baseline-review.md` / `-SUMMARY.md` | 基线审查、27 条跨文档冲突、24 条缺口、关键数字 |
| `synthesis/blueprint/SHARED_CONTEXT.md` | 已锁定方向、裁决摘要、开放问题、环境 |
| `synthesis/CONFLICT_ADJUDICATION.md` | A-01…A-03、DR-01…DR-08、C-01…C-04、D-01…D-10 裁决 + §E（IDEAS LAB 裁决）+ §F（R0 v0.2→v0.3.1 裁决记录，含待裁决队列关闭说明） |
| `synthesis/blueprint/CONTRACTS-R0.md`（**v0.3.1，2026-12-18，唯一权威**） | C-01 每格字段注册表、C-02 SystemId/阶段/分频/时间轮/RNG、C-03 crate/类型/ID/存档段 0–22、C-04 预算/内存/渲染/硬门禁；引用格式 `〔R0:…〕`；本册字段/ID/段号/预算均以此为准 |
| `synthesis/blueprint/DECISIONS-BASELINE.md` | 语义裁决基线；其 §4 编号/偏移/段号/预算为**历史索引**（指向 R0 v0.3.1，`R0-DEC-01`），旧值 deprecated |
| `synthesis/TERMINOLOGY_GLOSSARY.md` | T01–T158 统一术语与禁止混用词对 |
| `synthesis/MASTER_OUTLINE.md` | 七册大纲、总纲结构、IDEAS LAB 原则 |
| `synthesis/blueprint/research-sim-ai-pathfinding-perf.md` | 三层混合内核、8 阶段、LOD 四档、AI/寻路/性能/测试裁决建议 |
| `synthesis/blueprint/ext-research-sim-foundations.md` | Rust 基础件选型（ECS/并行/寻路/空间索引/噪声/序列化/测试/构建）、Bevy 0.20.1、`bincode` 墓碑 |
| `synthesis/blueprint/ext-research-rendering-animation.md` | Bevy 版本基线、Sprite/Tilemap/光照参考、字体、音频、原型规格 `render-demo` |
| `synthesis/blueprint/research-prior-lessons.md` | 前作两轮复盘、根因 L-01…L-18、做法 K-01…K-16、数字审计、PL-01…PL-22 |
| `synthesis/blueprint/research-multiplayer-mod-llm.md` | 联机/Mod/LLM 结论先行、接口衔接、Phase 建议 |
| `synthesis/blueprint/PERF_BUDGET.md`（v1.1，2026-12-17；含 `PERF_BUDGET-SUMMARY.md`） | 性能实测汇总（EV-P01…P35，§2）、五条硬规则（§0.3）、三档规模表（§3.7）、GAP-P01…P23（§5）；**预算数值以 `〔R0:C-04/STG-*、§4.2.1、DEG-*、GATE-*〕` 为唯一权威**（R0 v0.2/v0.3.1 已重分配 1024² 常规 2.32 ms/峰值 4.00 ms、关闭 GAP-P17；PB §3.3 旧九行与旧“路径 ≤0.50”表述 deprecated）；未出实测项标 `[待实测]` |
| `synthesis/blueprint/prototype-results.md` | sim-core 微基准原始结果与结论（i7-12700H/20T·Win11，约 50% 背景负载；`PERF_BUDGET.md` §2 的底稿） |
| `synthesis/blueprint/evidence-ledger.md` | EV-01…EV-30 数字唯一来源、六档状态戳定义、引用检查脚本建议 |
| `synthesis/blueprint/R1_CHAPTER_BRIEFS.md` | 蓝图 27 章逐章任务书与 R1/R2/R3 流程 |
| `synthesis/blueprint/INBOX.md` | 子进程跨领域发现/纠错/裁决请求的追加式收件箱 |
| `synthesis/ideas/IDEAS_REGISTRY.md`；`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,exploration-SUMMARY.md,debate.md,verdict.md}`；`I-02-tiny-decision-models/verdict.md`；`I-03-content-api-system/verdict.md` | IDEAS LAB 三项议题的探索/辩论/裁决（I-01 B、I-02 B0、I-03 B 分阶段），本册 §8 的依据 |
| `synthesis/volumes/02-world-grid-physics-climate.md` | 同批分册：16 B 注册表、常量表、底层世界细节（本册 §2.3、§4.3 对齐其 §1） |
| 草案 `00-总纲要.md`、`02-技术栈与架构.md`、`16-里程碑路线图.md`（只读） | 十条铁律、常量、crate/Rust/Bevy 原始选型、M0–M14 里程碑 |
| 草案 `05-生物与神话生物AI.md`、`01-需求与约束.md`（只读） | I-01 中“蓝图现状”的引用（05:196-206 不用行为树/GOAP；01:113 Mod 脚本接口为 MAY） |

### C. 项目 id 与关键锚点（本册直接/转引）

> 锚点格式 `project_id:path:line`；转引专题者注明来源。行号基于 2026-12-17 仓库快照，检索以“路径 + 符号名”为准。

| project_id | 本册用到的锚点/事实 | 转引/核验 |
|---|---|---|
| `01-ashfolk` | `src/simulation/tick.ts:1-3`（`TICK_SECONDS=0.1`、速度档）；`src/simulation/simulation.ts:45-46`（`MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40`）；`src/world/cell-set.ts:3`（活跃集）；`src/workers/simulation-worker-api.ts:20-25`（Worker 帧契约）；`docs/plan.md:48-79`（全图扫描痛点）、`:67-68`（帧字段三处同步）、`:126-148`（同 V8 确定性）、`:685-694`（No ECS/No event bus） | 专题 04/05/11/19/20 |
| `02-gaia-maker` | `src/planet/mod.rs:118-132`（单 `Planet` 资源）、`:135-151`（固定阶段）；`src/planet/heat_transfer.rs:48-102`（双缓冲）；`src/manage_planet.rs:79`（`Time<Real>` 自门控反例）；`src/planet/sim.rs:95-99`（RNG 不存档反例） | 专题 01/04/05/11/20 |
| `03-worlds` | 400×200 球面经纬格 + `WorldEvent` 排程 + 跳日期（`World.cs:1347-1694`）；每格 `CellGroup`（`CellGroup.cs:2265-2476`）；`TerrainCell.cs:960-991` 位置哈希 | 专题 01/05/16/18 |
| `04-songs-of-foss` | `sote/game/entities/world.lua:95`（`climate_grid_size=256`）、`:137-148`（经度错峰槽）；月度植被弛豫 0.005/月（`world.lua:412-415`） | 专题 01/02/05/09 |
| `05-stella-dei` | `src/simulation/planet.zig:1458-1528`（分块并行写回反例）、`:791,1373`（共享写）；内嵌 GL 调用无法无头 | 专题 04/11/19 |
| `06-rim-rs` | `crates/rimworld_sim/Cargo.toml:9-14`（模拟零 Bevy）；`crates/rimworld_sim/src/sim.rs:654`（`apply(Command)`）、`:729`（tick 顺序写死）、`:1356-1460`（分频任务）；`crates/rimworld_app/src/main.rs:116,152`（Bevy 前端）；`camera.rs:30-42`（相机 LOD 反例）；`think.rs:222-575`（ThinkTree，转引专题 06）；`crates/rimworld_sim/src/sim/save.rs:8-10`（DefId 存下标反例）、`:92-100`（指纹只含 defName） | 专题 04/05/06/12/19/20 |
| `07-keeperrl` | `main.cpp:354`/`util.h:888`（全局随机按时间播种）；`monster_ai.cpp:1224-1262`（效用 AI）；`time_queue.h:35-76`（时间桶）；`shortest_path.cpp:283-300`（次优寻路） | 专题 04/05/06/12/20 |
| `08-dwarfcorp` | `DwarfCorp/World/WorldTime.cs:63-71`（`ElapsedGameTime.Milliseconds` 取余反例）；`DwarfThoughts.cs:58-66`（`Happiness=50+ΣThought`）；`WorldManager.cs:225-232`（空 catch）；`ChunkManager.cs:178`（后台线程建 GPU 资源） | 专题 04/06/19/20 |
| `09-goblin-camp` | `JobManager.cpp:172-249,376-518`（有界匈牙利匹配）；`Job.hpp:45-160`（Job/预留）；`Game.cpp` 3,004 行 / `NPC.cpp` 3,650 行（上帝类）；7 个 `Inst()` 单例 | 专题 04/06/09/20 |
| `10-project-porcupine` | `JobQueue.cs:114-153`（先删后判丢任务）；`NeedState.cs:19-47`（需求死分支）；`Parameter.cs:242-255`（ToJson 只写首键）；`TileSpriteController.cs:42-61`（每瓦片 GameObject）；原型失败仍注册 | 专题 04/06/10/11/20 |
| `11-porcupine-fork` | `Inventory.cs:102-164`（`Claim` 120 s TTL）；`OrderAction.cs:19-133`/`Job.cs:66-376`（OrderAction→Job）；`TemperatureDiffusion.cs` 重建条件恒真 | 专题 06/09/20 |
| `12-mindustry` | `core/src/mindustry/ai/Pathfinder.java:26-28,82,284-355`（流场预算 8 ms/60 FPS，源码为准）；`ControlPathfinder.java:126-130`（主线程读/寻路线程写反例）；`annotations/.../EntityProcess.java:60`、`EntityIO.java:47-123`（编译期组件拼装/revision 迁移）；`BuildingComp.java:1950`（Consume）；`NetServer.java:754-903`（快照校验）；`SaveVersion.java:64-88`（内容头重映射） | 专题 04/05/07/11/14/20 |
| `13-widelands` | `src/commands/cmd_queue.h:28`（65536 桶时间轮）；`src/logic/game.cc:850,1039`（命令入队/排空）、`:883-886`（自动保存依赖帧率反例）；`src/logic/game.h:67-107`（同步流 MD5）；`src/network/gamehost.cc:2105-2180`；`replay.cc:53-268`；`production_program.cc:1231-1410`（生产 DSL） | 专题 04/05/12/14/20 |
| `14-space-station-14` | `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244`（拓扑排序）；`EntityEventBus.Directed.cs:533,562`（定向事件）；`EntityManager.Components.cs:2698`（字典枚举查询）；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`（3 ms 预算活跃瓦片）；`PowerNetSystem.cs:290-294`（每 tick 全量 TODO）；`Content.Server` 2,233 个 `[Dependency]`；`Content.YAMLLinter/Program.cs:81-92` | 专题 04/05/11/19/20 |
| `16-veloren` | `rtsim/src/lib.rs:56-65,162-209`（rtsim 拒绝 ECS、Rule/Event 绑定）；`rtsim/src/rule/npc_ai/mod.rs:97`（`(seed+tick)%10` 错峰）；`server/src/rtsim/tick.rs:521-537,653-670`（Loaded/Simulated）；`common/src/astar.rs:53,101,158`（`Astar::poll`）；`common/src/slowjob.rs:48` | 专题 04/05/07/11/14/20 |
| `17-project-alice` | `src/gamestate/system_state.cpp:4937`（schema SoA）、`:4957`（月度交错摊日）、`:5592`（checksum）；`tests/determinism_tests.cpp:95-119`（双实例逐 tick）；`src/gamestate/commands_containers.hpp:11`（命令队列）；`src/economy/price.hpp:13-51`（价格反馈环） | 专题 04/05/09/12/20 |
| `18-cataclysm-dda` | `src/generic_factory.h:139,245`（数据工厂/延迟继承）；`src/level_cache.h:135`（多代版本号缓存）；`report_unvisited`；`mapbuffer.cpp:252-255`（保存 70% 成本在检查文件存在） | 专题 04/11/12/13/20 |
| `19-citybound` | `cb_time/src/actors/mod.rs:9,37`（kay Actor/睡眠者）；`cb_simulation/src/transport/microtraffic/mod.rs:248,254`（车流值数组）；`cb_planning/src/lib.rs:489,753`（Plan 纯函数）；`cb_util/src/random.rs:42-44`（`thread_rng` 反例） | 专题 04/05/14/20 |
| `20-powder-toy` | `src/simulation/Simulation.cpp:700-702`（热路径全图分配反例）；`src/simulation/SnapshotDelta.cpp:5-25`（RNG 入快照）；`SimulationConfig.h:10-41`（粗格场）；`Simulation.cpp:2292-3345`（三阶段粒子步进） | 专题 03/12/20 |
| `23-thrive` | `src/general/base_stage/WorldSimulation.cs:36,183,447`（纯模拟 ECS/属性时间表/CommandBuffer）；`src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`（仅视觉投影）；`src/auto-evo/AutoEvoRun.cs:72-89`（Auto-Evo 状态机）；`src/auto-evo/steps/CalculatePopulation.cs:67-69`（非确定随机反例）；`src/auto-evo/simulation/MichePopulation.cs`（生态位树/能量→人口） | 专题 04/10/12/13/20 |
| `24-alien` | GPU 开放式演化（无适应度函数）；主机 `rand()` 不可复现；固定 kernel 顺序 + 图缓存；`ObjectGrid` 链上限 10 | 专题 03/10/11/20 |
| `25-fantasy-map-generator` | 46 步 `{id,run}` 管线；两级 Voronoi；统一 FlatQueue Dijkstra 扩张；`Meaning→NameBase` 两步命名 + 盐值重抽 | 专题 18 |
| `26-worldengine` | 9 阶段生成 + 冻结 100 子种子（`worldengine/generation.py:218-233`）；无雨影（文档宣称未实现） | 专题 01/02/18 |
| `27-neighborly` | `life_event.py:288-318`（带否决均值 + 阈值 + 加权抽 1）；`relationship.py:20-328`（有向关系边）；`requirements=[]`（岗位门槛失效）；`remove_social_rule` 误调 `add_rule` | 专题 06/16/20 |
| `28-cultivation-world-sim` | 单次 JSON 提案 + 规则裁决（`ai.py:50-120`、`action_mixin.py:74-124`）；零 LLM 背景板 NPC；事件观察者投影（`event_renderer.py:10-42`）；空壳相位反例 | 专题 14/16/17/20 |
| `29-phos` | 双层钳制（`ai_service.py:622-701`、`game_engine.py:212-318`）；记忆前缀 `nation_brief + dynamic_brief`；枚举漂移反例 | 专题 17/20 |
| `30-worldbox-llm` | LLM 直接写状态/全量替换反例；无超时/无持久化/无鉴权；`sanitizeState` 双端漂移 | 专题 17/20 |
| `31-neomodloader` | `ModFeatureManager.cs:80-304`（特征 DAG）；`ModEnablePlan` 事务启用；`InstalledMod.cs:80-84`（不可卸载）；Roslyn + Harmony 反射路线教训 | 专题 13/20 |
| `32-worldbox-mcp` | `docs/game-api-notes.md:15-183`（WorldBox 对象面：Kingdom/City 等）；主线程调度器阻塞 I/O 反例；HarmonyX 传递依赖事故 | 专题 08/13/20 |
| `33-zhulu-rebuild` | `Scripts/Persistence/ZhuluSaveCore.cs:55-70`（原子写/3 代备份）；`LlmCommentStore.cs:25-44`（AI 史官进快照）；`ChronicleManager.cs:9-31,176-214`（编年史分级）；`WarScoreRules.cs:11-71`；`ModifierPipeline.cs:19,48`（单一数值管道）；字符串类型名补丁反例 | 专题 08/16/17/20 |
| `34-worldbox-multiplayer` | `src/Client/Mirror/GameHooks.cs:687-702`（Follower 逐入口拦截）；`MirrorManager.cs:155-159`（周期快照设为 0 反例）；`SnapshotMark` + 48 KiB 分块 + `Epoch` 门控；`string.GetHashCode()` 反例 | 专题 14/20 |
| `35-dfhack` | `CoreWakeup.wait`/`CoreSuspender` 协作式暂停点；`timestream` 误差补偿；MCP/工具暂停点思想 | 专题 05/13/14 |
| `36-df-structures` | 多态历史事件 134 类 + `history_event_collection`；结构 IDL 元数据驱动 codegen 思想 | 专题 13/16/20 |
| `w06-modloader-wiki` | `AssetLibrary<T>::Add` 覆写不更新既有引用；WorldBox Mod 生态的资源/本地化/配置约定 | 专题 13/20 |
| `21-sandspiel` / `22-sands-of-rust` | 4 B 单元 + 写戳；BCA 四相位 + CPU/GPU 对拍漂移；仅作像素格 CA 边界参照（A-02 不做主玩法） | 专题 03/11/20 |
| `w01-gleba-itch` / `w02-stella-dei-itch` | 闭源/自述：地转风/雨影/洋流 vs 两钟脱节教训 | 专题 01/05 |

### D. 原型与实测数字（`【原型实测·开发机】` = sim-core EV-P01…P16，来自 `PERF_BUDGET.md` §2.1 / `prototype-results.md` §sim-core）

硬件 `i7-12700H`（6 P + 8 E，14 核/20 线程，24 MiB L3）、15.8 GiB RAM、Win11；`rustc 1.100.1`、release（thin LTO、codegen-units=1）；测试期间约 50% 背景 CPU 负载，run2 有尖峰；3 次完整运行取中位。关键数字：1024² 全图 CA 1.79 ms/tick（p95 2.47–2.71）；2048² 7.74 ms/tick（1.85 ns/格）；脏块跳过 1024² 动态 0.408 ms（活跃 15.7%）、静止 2.1 µs、局部笔刷 0.080 ms；2048² 动态 0.982 ms（活跃 8.3%）、静止 8.1 µs、局部笔刷 0.124 ms；并行 2/4/8/20 线程 = 1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89×（与串行逐字节一致）；空间哈希 10 万点构建 3.29 ms、半径查询 1.03–1.11 µs、动态操作 46.6 ns/op；A* 短距 median 8.6 µs / p95 27.8 µs（超 384 仅 0.5%），长距 median 381 µs（超 384 为 944/1000）；流场建场 median 1.96 ms、回溯 0.5–0.8 µs；存档 10 万实体 56 B/行：手写列编码 1.22 ms/解码 1.38 ms（逐字节 FNV-1a 占 5.52 ms 应改用 CRC/blake3），serde+bincode 1.54/2.32 ms；调度 100 万条：全量 0.705 ms、错峰过滤 2.63–3.49 ms、预分桶 3.09 ms、分频分组顺序遍历 0.103 ms（6.3×）；RNG PCG32 1.12 ns/u32、xoshiro256** 0.96 ns/u32；fBm 4 倍频 1024² 40.5 ms（仅生成期）。来自 `synthesis/blueprint/PERF_BUDGET.md` §2.1（sim-core EV-P01…P16；全套 EV-P01…P35，已并入 `evidence-ledger.md` v1.2 §7.2）与 `prototype-results.md` §sim-core 基准。**阶段预算以 `〔R0:C-04/STG-*〕` v0.3.1 为准**：1024² 常规 2.32 ms / 峰值 4.00 ms；PathQueue 1.0 ms 峰值上限/硬守卫、常规 0.20–0.40 ms 摊销；Planning 峰值 0.80=4u 0.30+4p 0.50（常规 0.50=0.20+0.30）；旧 PB §3.3 九行 deprecated（`R0-DEC-09`）。

---

*本册完。第 02 册《底层世界：网格、元胞物理、地形、水文与气候》接续。*



> 修订记录（2026-12-18，final-signoff 机械同步）：版本引用统一 R0 v0.3.1 / PB v1.1 / ledger v1.2（EV-P01…P35）；render-demo EV-P17–P24、script-bench EV-P25–P28 更新为已实测登记（`[原型未迁移]`），仅 `wb_headless bench`/GAP-P18 待实测；`OrderKey.priority` i16→u16；`〔R0:TYPE-14/01〕` 补 `C-03/` 前缀；S1 内容档补 M-01 门槛；`DetL1–3` 别名注与 `StateHash`/`world_hash` 口径澄清。
