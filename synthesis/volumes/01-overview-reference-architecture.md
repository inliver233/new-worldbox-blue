# 第 01 册：总论与参考架构

> 分册定位：作为《世界模拟与上帝模拟架构与经验大全》的**第一册与入口**，本册回答“我们要造的是什么、由哪些支柱构成、整体如何分层与分 crate、按什么路线与验收门推进、技术栈为何是 Rust 内核 + Bevy 视图层 + RON 数据、经验与证据如何追溯”。它不重复各专题的算法细节，而是把专题 01–20、蓝图研究与主进程裁决（`CONFLICT_ADJUDICATION.md` 的 A-01…A-03、B 组 DR-01…DR-08、C-01…C-04、D-01…D-10）焊接成一张可开工的“总图”。
>
> 来源边界：本册基于 20 个专题主报告（重点通读专题 04/05/11/20，其余读取一句话结论、执行摘要与行动项）、蓝图研究（`research-sim-ai-pathfinding-perf.md`、`ext-research-sim-foundations.md`、`ext-research-rendering-animation.md`、`research-prior-lessons.md`、`research-multiplayer-mod-llm.md`、`prototype-results.md`、`evidence-ledger.md`、`00-baseline-review.md`、`R1_CHAPTER_BRIEFS.md`）、只读草案 `00-总纲要.md` / `02-技术栈与架构.md` / `16-里程碑路线图.md`、IDEAS LAB 登记表与 I-01 探索摘要，以及同批分册 `02-world-grid-physics-climate.md` 的已落盘章节。所有结论与最新裁决一致；新冲突只写入 §11 供主进程裁决。
>
> 状态戳约定（DR-04 / DR-02）：前作数字使用六档主戳 `【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`（旧规则叠加 `·旧规则`）；本工程原型实测写 `【原型实测·sim-core 2026-12-17】` 并带硬件/负载注记；未实测的预算写 `[推断]`/`[待验证]`；蓝图/设计建议写 `[设计]`。锚点格式统一为 `project_id:path:line` 或“专题 NN §节”。

## 本册导读

全册围绕十个问题展开，读者可按需跳读：

1. **我们在造什么？** 产品定义、三条参照系（WorldBox / 矮人要塞 / 雨世界）与十条铁律的架构含义（§1）。
2. **一个世界模拟器要解决哪些问题？** 五大支柱、十二个问题域、三条不可违背的架构不变量与反模式（§1）。
3. **说同一套话**：最易混的术语、词对、常量与状态戳（§2）。
4. **整体长什么样？** 六层参考架构总图、十个主 crate + 可选外围 crate、一次 tick 的八阶段数据流、接口契约草图（§3）。
5. **不同规模该长成什么样？** 轻量 2D 瓦片、中型殖民地、行星宏观三种规模原型的参数、技术选型与迁移条件（§4）。
6. **先做什么、后做什么？** MVP 路线 P0–P3 的阶段目标、必做内容、参考项目、验收指标与常见坑（§5）。
7. **为什么选 Rust + Bevy + RON？** 与 C#/Unity、C++、TS/WASM、Java 的逐维对比与重访触发（§6）。
8. **怎么证明做对了？** 质量门 `verify`、测试金字塔、里程碑门禁、避坑红宝书 Top 16 与证据戳纪律（§7）。
9. **大胆设想怎么收编？** IDEAS LAB 的 I-01 / I-02 / I-03 当前状态、边界与晋升门槛（§8）。
10. **这套书怎么用？** 七册地图、按角色/按问题的阅读路径、贡献与更新方式、本册验收清单（§9–§10）。

**最短路径**：若你只关心“现在能不能开工”，读 §1.4 → §3.2 → §3.4 → §5.6 → §7.4 → §10.1。若你是 P0 内核实现者，追加 §3.3、§3.5、§4.3、§7.2–§7.3。若你是美术/渲染/Mod 方向，追加 §4、§6.4、§8。若你是主进程裁决者，读 §11 与 `## 本册决策记录建议`。

**与其它分册的衔接**：世界底层（网格/元素/地形/水文/气候/生态底座）见第 02 册；时间、实体、AI、工作与寻路见第 03 册；文明、经济、生态演化与叙事见第 04 册；架构范式、性能、并发与 GPU 的展开论证见第 05 册；数据、存档、Mod 与工具链见第 06 册；工程化、红宝书与 43 项目评测矩阵见第 07 册。本册只在需要定契约时给出最小必要的细节。

## 执行摘要（≤800 字）

**一句话结论**：把《新世界盒》建成“**一个确定性、零引擎依赖的 Rust 模拟内核 + 六层单向依赖架构 + 单一命令写入口 + 只读帧契约 + Bevy 0.20.1 纯视图 + RON 强类型内容 + 一条机器 `verify` 门禁**”，用 P0–P3 四个阶段从垂直切片走到规模、生态、叙事与可选联机，任何外围能力（脚本、Mod、联机、LLM、小模型）都不得侵入内核的确定性与 4 ms 级热路径。

**核心判断（均有专题或裁决支撑）**：

1. **内核不用 ECS 当数据库**（D-03、专题 04）：采用三层混合——场层 32×32 分块 SoA（16 B/格热层，D-01）+ 实体层分域列式表/世代槽位/稳定 u64 ID/稀有组件旁表 + 视图层 Bevy ECS；固定阶段管线（8 阶段）与定向事件/命令队列；Actor 仅作未来联机/跨进程外围服务。
2. **时间即契约**（专题 05、D-02）：10 tick/s 固定步、400 tick = 1 年、`DAY_TICKS=240`；倍速只多跑 tick 不放大 dt；分频 + 哈希错峰 + 时间轮 + 同线程跨帧“固定工作量”预算；模拟 LOD 由持久状态分区决定，绝不看镜头。
3. **确定性分级**（D-02）：首版硬门禁是 L1“同构建×同平台×同种子×同命令→逐字节一致”；L2 跨平台靠查表/自研数学逼近；L3 全定点只对锁步热点启用。
4. **性能的唯一真源是实测**（D-10）：`prototype-results.md` 已测 1024² 全图 CA 1.79 ms/tick、2048² 7.74 ms/tick（占 8 ms 整步预算 96%）、脏块跳过 0.08–0.98 ms、8 线程 4.6–5.3×、空间查询 1.0–1.1 µs、短 A* 8.6 µs/长 A* 381 µs、流场建场 1.96 ms、分频分组调度 0.103 ms（`【原型实测·sim-core 2026-12-17】`，i7-12700H/20T·Win11，约 50% 背景负载，`PERF_BUDGET.md` 尚待落盘）。结论：全图精算不可行，必须活跃块精算 + 远区积分。
5. **参考架构六层**：数据定义层（`wb_data`）→ 模拟内核（`wb_world`/`wb_path`/`wb_sim`/`wb_core`）← 契约层（`wb_api`）→ 调度层（阶段表/分频/时间轮/预算/LOD，内嵌于 `wb_sim` 与 `wb_data` 配置）→ 表现与交互层（`wb_render`/`wb_app`）→ 持久化层（`wb_save`）与工具与 Mod 层（`wb_headless`/`wb_script`/`wb_mod`/`wb_net`/`wb_narrative`）。`wb_sim` 不依赖 Bevy/IO/脚本/网络；`wb_save`、`wb_render` 只依赖 `wb_api`。
6. **MVP 路线 P0–P3**：P0 原型闭环（骨架 + 1024² 生成 + 元素/火水 + 一个可解释个体 + 确定性三件套）→ P1 最小可玩（关系/家庭/劳动链/聚落/存档迁移 + 垂直切片门 V0）→ P2 规模与生态（1024² 默认档 4 ms P95、2048² 压力档、LOD/并行/Auto-Evo-lite）→ P3 历史叙事、Mod 生态、主机锁步联机（D-04）、可选 LLM 叙事层与脚本沙箱。
7. **IDEAS LAB 三项均为 open/exploring，不进入内核主路径**：I-01 脚本 API 冻结五条硬约束（C-04），建议“L0 数据 DSL 优先 → C-lite 沙箱原型 → D 独立竞技场后置”；I-02 小模型只作离线训练、固定权重、可复现的可选“直觉层”；I-03 内容 API 以 RON + 版本化 schema + 校验 + 文档生成为先。
8. **首要动作**：冻结 crate 依赖门禁与 `wb_api` 版本号；落盘 `data/` 配置与分频注册表；建 `verify` + `wb_headless` 三入口 + 证据台账；按 P0 的“同种子 2000 tick 哈希一致”锁死内核。6 项开放事项见 §11（`PERF_BUDGET.md` 缺位、crate 命名合并、`state` 高 4 位、I-01/I-02/I-03 状态、`wb_engine` 是否单列、蓝图 16 章的 P0–P3 映射）。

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
| **P-II 时间与调度** | 世界怎样推进、各系统何时运行、如何加速/暂停/离屏？ | 固定 10 Hz 逻辑刻、双时钟、8 阶段管线、分频注册表 + 哈希错峰、时间轮、同线程预算状态机、LOD 四档、离屏表/聚合 | 05、04（调度面）、11、14 | 第 03 册（前半）、第 05 册 | D-02、D-04、D-10 |
| **P-III 实体、智能体与工作** | 谁存在、怎么感知/决策/干活/走路、身份如何贯穿一生？ | 名册 `Roster`/`Fauna`、`Table<T>` 世代槽位、稳定 u64 ID、需求/情绪/特质/技能、效用 + `Job` 阶段机 + 预留、`PassGrid`/空间桶/A*/流场 | 06、07、15 | 第 03 册 | C-01–C-04、D-06 |
| **P-IV 宏观系统** | 聚落/政体/经济/生态演化/社会关系如何涌现，如何留下可读历史？ | 聚落与政体、T0–T3 经济与市场、生态承载力与 Auto-Evo-lite、有向关系边表、LifeEvent、只追加事件账本、分层编年史、故事筛选（自建） | 08、09、10、16、17 | 第 04 册 | D-05、D-07、C-01（宏观层）、theme-17 |
| **P-V 表现、工具与工程** | 玩家如何看见与操作、内容如何扩展、如何存取与验证？ | 只读帧契约、分块瓦片/精灵/光照、神力 `PowerOp`、调试面、RON 原型库、Mod overlay、分区存档/迁移/回放、`verify` 门禁与基准 | 19、13、12、14、20、11 | 第 05/06/07 册 | D-03、D-04、D-09 |

**横切面：数据与确定性**。它不是第六根支柱，而是每根支柱都必须满足的契约：所有系统从 `wb_data` 读配置与原型，所有随机来自 `hash(world_seed, system_id, entity_id, tick, salt)` 或入档 `RngStream`（专题 12 C12-02），所有排序用显式全序 `OrderKey`（C12-03），所有时长为逻辑刻而非墙钟（C12-09）。

### 1.3 十二个问题域（每个问题域在本册或他册的落点）

1. **确定性与并行性能的矛盾**：逐字节一致要求单写者串行裁决，而 1024²×百系统需要并行。落点：只读阶段固定分区并行 + 串行 `OrderKey` 裁决（专题 11 P3、draft 02 §5）；原型实测 8 线程 4.65–5.25× 且逐字节一致（`prototype-results.md` 表 2）。
2. **规模与分辨率**：512²/1024²/2048² 三档地图 × 人口档 × 内容档三维预算；不是“512² 能跑就能跑 2048²”（专题 11 避坑 19）。
3. **时间尺度混杂**：逐 tick（移动/火）、每 10/40/120/400 tick（植被/经济/聚落/年）、每代/年（Auto-Evo）、月/年批处理（离屏）；必须一张分频注册表，禁止散落魔法数（专题 05 避坑 10、基线 C-11）。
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
| 3 | 每 tick 全图/全表扫描、热路径分配 | `01-ashfolk:docs/plan.md:48-79`；`20-powder-toy:src/simulation/Simulation.cpp:3132-3136`；`10-project-porcupine` 每瓦片 GameObject | 活跃集/脏块 + 分频 + 错峰 + 池化/`Scratch` + 零分配门 |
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

**常量（唯一来源，进 `00` 常量表并写入 `data_hash`；与第 02 册 §1.1 一致）**：

| 常量 | 值 | 备注 |
|---|---|---|
| 格距 | 1 格 = 4 米 | DR-05 沿用；1 格/tick = 40 m/s，是扩散概率换算分母（A-03：`p = v(m/s)/40`） |
| 逻辑刻率 | 10 tick/s（1×），1 tick = 0.1 s | 倍速档 `[1,2,4,8,16]`，每帧最多追赶 40 刻、墙钟 0.25 s 上限（`01-ashfolk:src/simulation/simulation.ts:45-46`） |
| 年与日 | 400 tick = 1 年；`DAY_TICKS = 240` | 两者不要求整除；HUD 分别显示日/年 |
| 默认地图 | 1024²（4096 m 边长）；可选 512² / 2048²（压力档） | 地图大小与开局人数独立 |
| 区块 / 逻辑区 / 粗格气候 | 32×32 / 64×64 / 256²（`C = clamp(size/4,128,256)`） | A-01、D-01、第 02 册 §1.1 |
| 热层字节 | 16 B/格（1024² = 16 MiB，2048² = 64 MiB） | `state` 为火/冰唯一权威；`flags` 去火/冰位；`size_of` 断言（A-01/D-01） |
| 对照种子 | 135 / 136 / 3271（1024²） | 仅复现命名，不作验收阈值（DR-05） |

**证据戳（DR-04）六档主戳**：`【前作实测·现行】`（有构建/规则/种子/步数/口径）、`【旧构建】`（可叠 `·旧规则`）、`【推算】`（明确公式与假设，未运行）、`【代码事实】`（源码/文档可确认，不是性能结果）、`【复盘记录·待复现】`（只有会话记录）、`【未找到依据】`（禁用，只能标 `[待验证]` 或删除）。本工程新增 `【原型实测·sim-core 2026-12-17】`（来自 `prototype-results.md`），须同时注明硬件（i7-12700H/20T·Win11）、负载（约 50% 背景 CPU）、口径（取中位数，3 次运行取中位）。**任何无戳数字视为未验证**（DR-04，R2/R3 审校脚本化检查）。

**证据等级（DR-07）**：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断。闭源商业游戏（WorldBox）只能写“公开声称/第三方观察”，不得写“内部实现是……”。研究原型迁移门（DR-06）：蓝图正文引用原型结论须附 fixture + test + 差异说明，或标 `[原型未迁移]`。

## 3. 参考架构总图

### 3.1 六层架构总图

《新世界盒》的参考架构由**六个逻辑层**组成：数据定义层、模拟内核（含调度层）、契约层 `wb_api`、表现与交互层、持久化层、工具与 Mod 层。它们不是运行时进程，而是**依赖方向与职责边界**；一个 crate 可以横跨两层（如 `wb_data` 同时承载内容原型与调度配置），但任一层的写权限是单向的：只有模拟内核在命令边界内改世界，其余层只读或只发命令。

```text
┌──────────────────────────── 工具与 Mod 层（外部输入/扩展，均为可选外围）────────────────────────────┐
│  wb_headless（无头 CLI：scenario/longrun/bench/replay/dump）  wb_mod（RON overlay/事务启用/钩子表）        │
│  wb_script（沙箱 VM：Observation→Intent，fuel/预算/回退）      wb_net（P2 主机排序锁步/快照 cut-over/Epoch）│
│  wb_narrative（默认关闭：模板/LLM 叙事、外交表演、低频提案；只读 EventLog，永不回写）                      │
└───────────────┬─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ 只读查询/ContentQuery/Observation/EventLog      │ 外部输入一律降为 Command（seq 单调）
                ▼                                                 ▼
┌──────────────────────────── 表现与交互层（Bevy 0.20.1，表现线程）────────────────────────────────────┐
│  wb_app：窗口/输入/相机/UI/音频/暂停倍速；Input→CommandBuilder→CommandQueue（有界）；SnapshotSync         │
│  wb_render：分块瓦片（32×32）+ 精灵合批 + 2D 光照 + 覆盖层 LUT + 像素完美相机 + 插值（只读帧，无游戏逻辑）  │
└───────────────▲─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ PublishedFrame{tick,epoch,Snapshot(基准),Delta,Events}（ArcSwap 三缓冲，不可变）             │
┌───────────────┴─────────────────────── 契约层 wb_api（纯类型 + 校验，只增不改，API_VERSION）──────────────┐
│  Command / Intent / Event / Observation / SnapshotView / Delta / PowerOp / Receipt / RefuseReason            │
│  FrameContract / ViewSource / OverlayLayer / Tool / Pickable / DebugPanel / ScriptDescriptor / ApiVersion     │
└───────────────▲─────────────────────────────────────────────▲──────────────────────────────────────────────┘
                │ 实现/消费帧类型                                 │ 快照/增量视图（不依赖 wb_sim 内部）
┌───────────────┴──────────────────── 模拟内核 + 调度层（wb_sim，单模拟线程，固定 10 tick/s）────────────────┐
│  wb_sim：名册/动物/物品/工单/建筑/聚落/政体/关系/事件史；8 阶段管线（§3.3）；定向事件总线；时间轮；        │
│          分频注册表 + 哈希错峰；预算状态机；LOD 分区；CommandBuffer；LifeEvent/效用/AI；ScriptHost 调用点   │
│  wb_world：Chunk 场（16 B/格 TerrainBase + 稀疏暖层 EcoDynamic/ElemChunk）、生成管线、语言层、河流、气候/群系  │
│  wb_path：PassGrid 契约、8×8 空间桶 CSR、分区连通、A*::poll、流场发布器、PathQueue、BlockedReason            │
└───────────────┬─────────────────────────────────────────────┬──────────────────────────────────────────────┘
                │ 内容/配置/规则原语（启动期加载、只读、内容指纹）│ 权威分区 → 段编码/迁移/校验
                ▼                                                 ▼
┌──────────────────────────── 数据定义层 wb_data ────────────┐  ┌──────────── 持久化层 wb_save ─────────────┐
│  RON 原型库（物种/群系/物品/建筑/配方/神力/关系/事件/      │  │  版本头 + 段目录 + 分段 blake3 + zstd/lz4    │
│  特质/反应/规则 DSL 原语）；继承/标签/变体；延迟解析；      │  │  权威分区全量；派生物重建；旧档迁移链；       │
│  加载期校验 + 未读字段审计 + data_hash；tick_schedule.ron    │  │  原子写 + 3 代备份；回放日志（命令+外部输入） │
└───────────────┬─────────────────────────────────────────────┘  └──────────────┬──────────────────────────────┘
                ▼                                                               ▼
         wb_core（零业务依赖：EntityId(u64) / Table<T> 世代槽位 / OrderKey / SystemId / Tick / Cell /
                  RngStream(SplitMix64 无状态 hash) / Q12 定点与查表数学 / blake3 / 错误类型）
```

用 mermaid 表达同一事实（读方向：命令上行、帧下行、数据只读）：

```mermaid
flowchart TD
  subgraph EXT[工具与 Mod 层（可选外围）]
    HEADLESS[wb_headless]
    MOD[wb_mod]
    SCRIPT[wb_script]
    NET[wb_net]
    NARR[wb_narrative]
  end
  subgraph VIEW[表现与交互层]
    APP[wb_app<br/>输入/相机/UI/暂停倍速]
    RENDER[wb_render<br/>分块瓦片/精灵/光照/覆盖层]
  end
  API[wb_api 契约层<br/>Command / Intent / Event / Frame]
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
  SIM -->|PublishedFrame 只读| API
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
  SCRIPT -->|Observation→Intent| API
  NET -->|Command/Delta/Event| API
  NARR -->|只读 EventLog| API
```

> 依赖方向与数据流必须分开画（基线审查 C-06/C-07 的教训）。草案 02 §2 的单链 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_data → wb_core` 有两处问题：`wb_render` 不该依赖 `wb_save`，且把编译依赖与数据流混为一谈。正确写法是**分层表 + 一个纯类型契约 crate `wb_api`**（专题 04 §7.2、`research-sim-ai-pathfinding-perf.md` §1.2）：`wb_sim` 依赖 `wb_core/wb_data/wb_world/wb_path/wb_api`；`wb_save` 与 `wb_render` 都只依赖 `wb_api`（互不依赖、不依赖 `wb_sim`）；`wb_app` 同时依赖 `wb_render/wb_api`，经薄封装（或与 `wb_headless` 共用的 `wb_engine` 装配函数）拿 `SnapshotFrame`。

### 3.2 crate 划分与依赖边界

**主 crate（任务书指定的十个）**：

| crate | 所属层 | 职责 | 允许依赖 | 禁止依赖 | 关键契约/类型 |
|---|---|---|---|---|---|
| `wb_core` | 基础 | `EntityId(u64)`、`Table<T>`（index+generation）、`OrderKey`、`SystemId` 总表、`Tick`、`Cell`、`Layer`、`RngStream`（SplitMix64 无状态 `hash(seed, system, entity, tick, salt)`）、Q12 定点与查表数学、`Validate`/`ContentHash`、错误 | `std`、`smallvec`、`thiserror`、`blake3`(可选) | 任何引擎、任何业务 crate、可变全局状态 | `hash64(seed, purpose)`、`ORDER_KEY` 全序、世代回绕写进类型文档 |
| `wb_api` | 契约 | 对外纯类型 + 校验函数：`Command`/`Intent`/`Event`/`Observation`/`SnapshotView`/`Delta`/`PowerOp`/`Receipt`/`RefuseReason`/`ScriptDescriptor`/`ApiVersion` | `wb_core`、`serde` | `wb_sim`、`wb_world`、`wb_script`、Bevy | 只增不改；serde schema；`API_VERSION: u32`；`FrameContract` 字段表单一数据源 |
| `wb_data` | 数据定义 | RON 原型（物种/群系/物品/建筑/配方/神力/关系/事件/特质/反应/规则原语）；继承/抽象/变体；延迟解析；加载期校验；未读字段审计；`data_hash`；`tick_schedule.ron`；`freq.ron`（或合并为 `schedules.ron`） | `wb_core`、`serde`、`ron` | `wb_sim`、`wb_world`、Bevy | `PrototypeId`（字符串+内容哈希）；`validate()`；`SchemaVersion` |
| `wb_world` | 内核·世界 | `WorldMap`/`Chunk`（16 B/格 `TerrainBase` + 稀疏暖层 `EcoDynamic` 64×64、`wb_world::elem` 元素覆盖层 4 B/格 × 32×32 活跃块）、生成管线、子种子表、`flow_dir`/河网、气候/群系查询、编辑 `revision`、`PassGrid` 实现 | `wb_core`、`wb_data`、`wb_path` | `wb_sim`、Bevy、`std::fs`（生成在 `wb_headless`/加载期） | 字段注册表 + `size_of::<CellFields>() == 16` 断言；`world_hash` 覆盖的权威字段白名单 |
| `wb_path` | 内核·空间 | 8×8 空间桶 CSR + delta/gone 覆盖层、32×32 分区连通 + Portal 粗图、`AStar::poll(budget)`、共享目标流场、`PathQueue`、`BlockedReason`、`Reach::{Unknown,Blocked,Reached}` | `wb_core` | `wb_world`（不认 `Chunk`，只认 `PassGrid`）、`wb_sim`、Bevy | `PassGrid` trait 解耦世界；路径缓存键 `(goal, cost_profile, team, revision)` |
| `wb_sim` | 内核·模拟 + 调度 | 名册列、阶段管线、Intent 裁决、工作/预留、定向事件总线、规则求值、AI 效用/状态机、经济/聚落/政体/关系/事件史、rtsim 层、LOD 与调度、`ScriptHost` trait 调用点 | `wb_core`、`wb_data`、`wb_world`、`wb_path`、`wb_api`、`rayon`、`serde`、`thiserror` | Bevy、`winit`、`wgpu`、`wb_render`/`wb_app`、`wb_save`（避免环）、具体脚本 VM、`wb_net`、`std::fs`/网络 | `step(&mut World, &mut CommandSink)`；`PublishedFrame`（定义在 `wb_api`）；所有列有唯一 `owner: SystemId` |
| `wb_save` | 持久化 | 权威分区快照/增量编码、段目录、分段哈希、版本头、迁移链、内容/生成指纹、原子写 + 3 代备份、zstd/lz4、回放日志（命令 + 外部输入） | `wb_core`、`wb_data`、`wb_api`、`postcard`/`rmp-serde`、`zstd`、`lz4_flex`、`blake3` | `wb_sim`（只消费 `SnapshotFrame` 视图）、Bevy | `SaveHeader{magic, format_version, world_gen_version, content_hash, data_schema_version, tick, world_seed}`；`migrate_vN_to_vN+1` 纯函数 |
| `wb_render` | 表现 | 分块瓦片（32×32/可见区块缓存）、精灵合批、2D 光照单 pass、覆盖层 LUT 烘焙、像素相机、y 行带排序；只读 `wb_api` 帧类型 | `wb_api`、`wb_core`、Bevy 渲染子 crate（或合并进 `wb_app`，见 §11） | `wb_sim`、`wb_world`、`wb_save` | 无游戏逻辑；只消费 `SnapshotView`/`Delta`；工作线程只产 CPU 顶点数组，主线程上传 |
| `wb_app` | 表现 | Bevy 应用装配：输入→`Command`、`FixedUpdate` 驱动 `step`（累积固定步）、可见/近景稳定 ID→Bevy 实体映射、插值、相机、音频、暂停/倍速、自动存档触发、调试面板（egui） | `wb_render`、`wb_api`、`wb_core`、`wb_data`；可选 `wb_script`/`wb_net`/`wb_mod` | 直接依赖 `wb_sim` 内部类型（只走 `wb_api` 或 `wb_engine` 门面） | `SnapshotSync` 映射表；不可见即 despawn；暂停只停 `step`，不丢输入 |
| `wb_script`（可选） | 工具·扩展 | `ScriptHost` 实现、沙箱 VM（WASM 或带 fuel 的 Lua/Rhai）、脚本包加载与版本、op/内存预算、脚本状态分区序列化、确定性适配；失败回退原生 AI | `wb_core`、`wb_api` | `wb_sim`、`wb_world`、Bevy、文件/网络 API（除加载期宿主读包） | `Engine::decide(&ObservationView, &mut Fuel) -> Option<Intent>`；每 tick 总脚本预算；L0 DSL 优先、L1 沙箱后置（D-09、C-04） |

**可选外围 crate（专题 04/13/14/17 与 D-03/D-04/D-09 已给出边界，命名待主进程合并，见 §11）**：

| crate | 职责 | 允许依赖 | 关键约束 |
|---|---|---|---|
| `wb_headless` | 无头运行器：`scenario / longrun / bench / replay / dump`；与 `wb_app` 共用 `wb_sim` 入口 | `wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`、`wb_core`、`wb_api` | 禁止 Bevy；同种子 2000 tick 与 `wb_app` 哈希一致 |
| `wb_mod` | 文件/VFS 资源覆盖、依赖求解、事务式启用计划、特征 DAG、Mod 数据命名空间；脚本 Mod 委托 `wb_script` | `wb_core`、`wb_data`、`wb_api`（可选 `wb_script`） | 不触 `wb_sim` 内部类型；新下载默认禁用；不可卸载写进契约 |
| `wb_net` | P2 联机会话：意图上行、`CommandBatch` 广播、`Delta`/`Event` 下行、Epoch 门控、快照 cut-over | `wb_core`、`wb_api` | 只传 `Command`/`Delta`/`Event`；不直接读 `World`；`net.enabled` 在 P0–P1 恒为 `false` |
| `wb_narrative` | 只读 `EventLog` 的模板/LLM 叙事、外交表演、低频提案、LLM 网关与预算熔断 | `wb_core`、`wb_api`、`wb_save` | 永不回写世界；默认关闭；结果作为 `NarrativeRecord` 落档段、LLM 原始响应作为 `ExternalInput` 进回放；不进 `world_hash` |
| `wb_engine`（待定，可并入 `wb_api::runner`） | 只做装配：构造 `World`、加载数据、驱动 `step` 并发布帧，供 `wb_app` 与 `wb_headless` 共用 | `wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`、`wb_core`、`wb_api` | 不含规则；是否单列见 §11 |

**依赖门禁（写进 CI 与 `verify`）**：

```bash
# 1) 内核零引擎：下面的 grep 必须为空
cargo tree -p wb_sim -e normal | grep -E 'bevy|winit|wgpu'
# 2) 依赖方向：wb_save / wb_render 不依赖 wb_sim 实现
cargo tree -p wb_save -e normal | grep -E 'wb_sim\b' && exit 1
cargo tree -p wb_render -e normal | grep -E 'wb_sim|wb_world|wb_save' && exit 1
# 3) 禁止 unsafe（或集中白名单）于 wb_core/wb_sim/wb_world/wb_path
grep -rn "unsafe" crates/wb_{core,sim,world,path}/src | grep -v "allow(unsafe_code)" && exit 1
```

### 3.3 一次 tick 的八阶段数据流

时钟：`wb_app` 用 `FixedUpdate` 以 10 Hz 累积固定步，每次最多追赶 `MAX_TICKS=40`（对应 16× 倍速下的一帧上限）；模拟线程独占 `World`，单次 `step()` 只推进 1 个逻辑刻。8 阶段对齐草案 `00-总纲要.md:46` 与 `research-sim-ai-pathfinding-perf.md` §1.3、专题 11 M3：

| # | 阶段 | 并行 | 写者/产物 | 允许的延迟工作 | 不做什么 |
|---|---|---|---|---|---|
| 1 | 命令 `Command` | 否（按 `seq` 串行） | 命令去重表、命令日志、校验（`can_*`）、`IntentQueue`、玩家神力 `PowerOp` 转命令 | 读档校验、Mod 数据已加载、自动存档命令 | 不执行游戏规则；非法命令只告警不崩 |
| 2 | 环境 `World` | 是：按 32×32 chunk 分块，读旧写新双缓冲 `swap` | 元素覆盖层（稀疏）、火/水/温度（`state` 位）、天气、河流、`ActiveSet` 更新 | 活跃块判定写入脏位图 | 不读实体列；`PARTS`/分块固定，不随线程数变 |
| 3 | 感知 `Perception` | 是：按 `id % PARTS`（`PARTS=16`）分区 | 只读感知视图（半径内实体摘要、事件订阅、所属聚落聚合） | 脚本 `Observation` 在此填充 | 不写世界列；不读未探索区域 |
| 4 | 规划 `Planning` | 是：同分区，写私有缓冲 | 原生效用/状态机/HTN + `wb_script` 产出 `Intent`；只入队路径请求（`PathQueue` 有界） | 流场/A* 在固定工作量预算内推进（`poll(4096)` 等） | 不已做裁决、不改共享列；不做全局 A* 风暴 |
| 5 | 裁决 `Adjudicate` | 否 | 按 `(phase, OrderKey, EntityId)` 全序合并 `Intent`，`can_*` 复核，冲突丢弃并记 `Refused` | 命令日志落盘（异步） | 禁浮点归约并行、禁 HashMap 迭代顺序进入裁决 |
| 6 | 提交 `Commit` | 否（领域阶段可各按自身分频） | 移动积分、保管/交易事务（`accepted = min(request, held, free)`）、建造、战斗结算、工作/预留推进 | 定时事件到期、时间轮出队、`Job` 阶段迁移 | 更新期禁结构增删：spawn/destroy 入 `CommandBuffer` |
| 7 | 周期 `Periodic` | 否（慢系统按分频注册表 `due()`） | 经济（40 tick）、聚落/政体（120/400 tick）、生态弛豫（月度）、健康/需求、年结、Auto-Evo 批处理提交 | 预算状态机继续跑；`due()` 错峰 | 不做全表扫描；不在同刻集中触发（哈希错峰） |
| 8 | 事件/发布 `Events & Publish` | 否 | 定向事件派发（`QueueLocal`）、只追加事件账本、编年史游标、`StateHash`（可按 40/400 tick）、`PublishedFrame` 三缓冲发布、`CommandBuffer` 应用 | 诊断计数、预算超限限频告警、脏列汇总 | 不阻塞等待渲染；不做墙钟 I/O |

**每阶段的时间预算示意（默认档 1024²、2000 具名 + 2 万抽象，单步 P95 ≤ 4 ms，`[推断]` 起始分配，待 `PERF_BUDGET.md` 与原型回填）**：

| 阶段 | 预算（ms/tick） | 原型实测依据（【原型实测·sim-core 2026-12-17】） |
|---|---:|---|
| 1 命令 | 0.05 | 1M 相位分组调度 0.103 ms（含全部到期桶）；命令通常 <1k 条 |
| 2 环境 | 0.30–0.60 | 1024² 全图 CA 1.79 ms（超 0.30 ms 约 6 倍，必须活跃块 ≤10%：局部笔刷 0.080 ms、动态期 0.408 ms）；8 线程全量 0.404 ms |
| 3+4 感知/规划（含 AI） | 1.5–2.0 | 无直接原型；由灵感值/思考频率与 `PARTS=16` 控制；`proto` 未覆盖 AI 工作量 `[待验证]` |
| 5 裁决 | 0.3 | 纯整数比较与有序合并；`OrderKey` 全序 `[推断]` |
| 6 提交 | 0.5–0.8 | 路径回溯 0.5–0.8 µs/次、流场 1.96 ms/场（分帧 2–3 帧） |
| 7 周期 | 0.3–0.5 | 经济 40 tick 一次、周期组存储顺序遍历 0.056 ns/到期实体 |
| 8 事件/发布/哈希 | 0.2–0.3 | 10 万实体存档列编码 1.22 ms 不在热路径；哈希按 40/400 tick 分帧 |
| **合计 P95** | **≤ 4.0** | 要求 `alloc_per_step.p95 == 0` 回归门（专题 11 M6） |

### 3.4 接口契约草图（`wb_core` / `wb_api` / `wb_sim` 门面）

以下为**接口草图**（不是最终源码；字段名以 `wb_api` 的 `API_VERSION=1` 冻结，新增只加不改）：

```rust
// ── wb_core ────────────────────────────────────────────────────────────────
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct EntityId(pub u64);            // 稳定永久编号，0 保留；对外引用永远是它
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct OrderKey { pub phase: u16, pub priority: i16, pub sub: u16, pub entity: u64 }
// 全序比较：phase → priority → sub → entity（稳定 ID 兜底，禁止未定义平局）

/// 无状态派生随机：同 (seed, system, entity, tick, salt) 必得同一 u64。
#[inline]
pub fn stream(seed: u64, system: SystemId, entity: u64, tick: u64, salt: u32) -> RngStream { /* SplitMix64 */ }

// ── wb_api（纯类型契约层）─────────────────────────────────────────────────
pub const API_VERSION: u32 = 1;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Command { pub seq: u64, pub tick: u64, pub issuer: Issuer, pub kind: CommandKind }
pub enum Issuer { Player(u16), Script(ScriptId), Net(ClientId), Narrative, System }
pub enum CommandKind {
  GodPower(PowerOp), Pause(PauseMask), Speed(SpeedReq), PlaceSpawn { species: SpeciesId, at: Cell, n: u16 },
  Order { entity: EntityId, intent: Intent }, LoadCheck, AutoSave, Debug(DebugCmd),
}
pub enum Intent { Move { to: Cell, mode: MoveMode }, Attack { target: EntityId }, Flee { from: Cell },
  Interact { target: EntityRef }, Build { site: SiteId }, Produce { recipe: RecipeId },
  Trade { other: SettlementId, good: GoodId, qty: u32 }, SetGoal { goal: GoalId }, EmitSignal { kind: SignalKind } }

pub struct PublishedFrame {
  pub tick: u64, pub epoch: Epoch,
  pub snapshot: Arc<SnapshotView>,         // 基准（首帧/读档/按需全量）
  pub delta: Arc<Delta>,                   // 自上一帧的脏 ID 增量
  pub events: Arc<[Event]>,                // 语义事件（对外事件史）
}

pub trait ScriptHost {                     // 内核不知道 VM 存在，只调它
  fn decide(&mut self, obs: &ObservationView, fuel: &mut Fuel) -> Option<Intent>;
  fn on_event(&mut self, ev: &EventView, fuel: &mut Fuel) -> Option<Intent>;
}

pub trait PassGrid {                       // wb_path 不认 Chunk，只认通行性视图
  fn dims(&self) -> (u32, u32);
  fn cost(&self, cell: Cell, layer: Layer, team: TeamId) -> Option<u16>; // None = 不可通行
  fn revision(&self) -> u64;
}

// ── wb_sim（门面签名，供 wb_engine / wb_headless 调用）─────────────────────
impl World {
  pub fn step(&mut self, cmds: &mut CommandSink) -> FrameHandle { /* 8 阶段 */ }
  pub fn world_hash(&self) -> [u8; 32] { /* 只覆盖权威字段白名单，浮点先量化 */ }
  pub fn observation(&self, entity: EntityId, view: &ViewSource, r: u8) -> ObservationView { /* 只读 */ }
}
```

**接口契约的六条纪律**：

1. **`Command` 是不可信输入**：每个 `Command` 带单调 `seq`、`issuer`、目标 `tick`；重复 `seq` 丢弃（幂等），非法命令返回 `RefuseReason` 并限频告警，不 panic、不崩 tick（T33、`01-ashfolk` 21 种 zod 判别联合命令）。
2. **`Intent` 是白名单**：AI、脚本、联机意图共享同一枚举与同一 `can_*` 复核；新增意图 = 新枚举变体 + 校验 + 测试 + `API_VERSION` 递增（只增不改）。
3. **`Observation` 只读且带视野**：脚本/LLM 只能看到 `ViewSource` 允许的自身组件、半径内感知摘要、所属聚落聚合与订阅事件（D-09）；不得读未探索区域或他脚本私有状态。
4. **`PublishedFrame` 不可变**：三缓冲 / `ArcSwap` 发布；`wb_app` 与 `wb_save` 只拿只读句柄；`Snapshot` 仅首帧/读档/按需，稳态走 `Delta`（只读快照 + 差量按脏 ID 列表，专题 11 避坑 9）。
5. **`FrameContract` 字段表单一数据源**：帧字段、transfer 清单、序列化、文档由同一 schema/宏生成，禁止 `01-ashfolk` 式“帧字段三处手工同步”（`docs/plan.md:67-68`；专题 20 避坑 20）。
6. **`world_hash` 白名单**：只覆盖影响裁决的字段；浮点先量化；叙事日志、外部输入、脚本 op 计数不进 `world_hash`（但进存档段，见第 06 册与 `wb_narrative`）。

### 3.5 六层职责边界速查

| 层 | 负责 | 不负责 | 失败模式 | 首要验收 |
|---|---|---|---|---|
| 数据定义层 `wb_data` | 内容与配置的唯一声明处；启动期解析/继承/校验/指纹 | 不执行规则；不读渲染状态 | 原型失败仍注册；未读字段静默忽略；`serde(default)` 当迁移 | `validate-content --strict`；未读字段报告为 0；坏原型带行号拒绝加载 |
| 模拟内核 `wb_sim`+`wb_world`+`wb_path`+`wb_core` | 唯一权威状态与全部规则裁决；无头可跑 | 不依赖引擎/UI/文件系统；不显示 | 每 tick 全量扫描；顺序隐式；全局可变单例；越权写列 | `cargo tree` 门禁；同种子 2000 tick 哈希一致；单步 P95 ≤4 ms（默认档） |
| 调度层（内嵌于 `wb_sim` + `wb_data` 配置） | 阶段表、分频注册表、哈希错峰、时间轮、预算状态机、LOD 分区、暂停/倍速语义 | 不按墙钟决定结果；不按相机决定模拟档位 | 同时刻尖峰；相位 `rand()%N`；倍速放大 dt；`sleep` 延迟 | `--threads 1 vs 8`、倍速 1/2/4/8 同终态；暂停/恢复 tick 计数不丢 |
| 表现与交互层 `wb_render`+`wb_app` | 输入→命令、只读帧→画面、插值、相机、UI、调试面板 | 不写世界列；不消耗模拟随机数；不创建游戏逻辑 | 渲染字段与模拟脱节；后台线程建 GPU 资源；暂停丢输入 | headless 与 app 同种子哈希一致；帧时间不随模拟倍速波动；截图/像素相机测试 |
| 持久化层 `wb_save` | 段目录快照、增量、校验、迁移、原子写、多代备份、回放日志 | 不依赖 `wb_sim` 实现；不重算历史评语 | 全量重载周期快照；`serde(default)`；无版本号；读档半状态覆盖原档 | 中点存读等价；旧档金样升级；8 种损坏变体拒绝且原档不变 |
| 工具与 Mod 层 `wb_headless`/`wb_mod`/`wb_script`/`wb_net`/`wb_narrative` | 无头 CI/基准；overlay 与事务启用；沙箱脚本；锁步与快照交接；叙事外挂 | 不绕过 `Command`/`Intent`；不改内核列；默认关闭 | 脚本直写世界；Mod 半加载；网络周期性全量快照；LLM 直接写状态 | 脚本超时/超预算回退原生且 hash 可复现；Mod 冲突启动失败；锁步 2 实例失步定位；LLM 录制回放 strict |

### 3.6 从架构图到代码结构的映射

```text
newworldbox/
├─ Cargo.toml                  [workspace] members = crates/*
├─ rust-toolchain.toml         固定工具链（当前环境 Rust 1.100.1；Bevy 0.20.1 MSRV 1.97.1）
├─ crates/
│  ├─ wb_core/                 Id / Table<T> / OrderKey / RngStream / 定点查表 / 错误
│  ├─ wb_api/                  Command / Intent / Event / Frame / Observation / PowerOp / ScriptHost
│  ├─ wb_data/                 RON 原型库 + validate + data_hash + tick_schedule.ron
│  ├─ wb_world/                Chunk 16 B/格 + 生成管线 + elem 覆盖层 + 气候/群系
│  ├─ wb_path/                 PassGrid + 空间桶 CSR + 分区连通 + A*::poll + 流场 + PathQueue
│  ├─ wb_sim/                  phases/ · roster/ · ai/ · jobs/ · events/ · macro/ · rtsim/ · lods/
│  ├─ wb_save/                 header + manifest + segments + migrate + replay
│  ├─ wb_headless/             CLI: scenario / longrun / bench / replay / dump
│  ├─ wb_script/ (opt)         L1 沙箱（feature 默认关）
│  ├─ wb_mod/ (opt)            overlay / ModEnablePlan / hook registry
│  ├─ wb_net/ (opt)            lockstep / snapshot cut-over / epoch
│  ├─ wb_narrative/ (opt)      模板叙事 / LLM gateway / NarrativeRecord
│  ├─ wb_render/               tilemap chunks / sprites / lighting.wgsl / pixel camera / overlays
│  └─ wb_app/                  Bevy App / Input→Command / SnapshotSync / UI / egui debug
├─ assets/                     PNG/图集/字体/音频 + data/*.ron + data_hash
├─ tools/                      图标烘焙、图集打包、地图预览、调色板检查、gen-docs
├─ docs/                       蓝图 27 章 + 证据台账 + 经验大全
└─ .agents/notes/              决策笔记（write-notes-like-deepseek）
```

新增系统时的**准入清单**：先在 `wb_core::sys` 登记 `SystemId` 与阶段；在 `wb_data` 加配置条目（周期/相位/预算/依赖）；声明读写列与 `owner`；写三组测试（触发/阻止/边界，铁律 6）；补性能预算与基准档；若新增每格字段，先改 `FieldDef` 注册表与 `size_of` 断言（A-01）。

## 4. 三种规模原型

### 4.1 为什么用三种规模原型而不是一种

“原型”在这里指**规模画像（archetype / profile）**——不同地图、人口、内容与部署目标下的推荐配置与取舍。项目群证明：同一种架构在不同规模下的瓶颈完全不同，拿小规模替大规模说话是 43 个项目中最常见的误判（专题 11 避坑 19；“前作 512² 能跑、2048² 崩”）。本册定义三种规模原型，并约定：**任何实现先声明自己当前处于哪一档**；蓝图性能数字必须带“地图档 × 人口档 × 内容档”三维（研究 `research-sim-ai-pathfinding-perf.md` §0）。

内容档（用于预算与基准，专题 11 S4）：**C0** 40 物种 / 1k 规则；**C1** 150 物种 / 5k 规则；**C2** 300 物种 / 10k 规则。地图档：**S** 512²、**M** 1024²（默认）、**L** 2048²（压力档）。人口档：**P0** ≤500 具名；**P1** 2,000 具名 + 20,000 抽象 ID；**P2** 20,000 具名 + 200,000 抽象（`[推断]` 起始档，待实测）。

### 4.2 轻量 2D 瓦片原型（Light 2D Tile）

- **定位**：原型验证、浏览器/低配机可运行、单机小图；用于验证“生成—渲染—输入—一个可解释个体”的垂直闭环，不追求文明与规模。
- **规模**：512² 及以下（或 256² 快速迭代）；≤500 具名、无抽象人口；内容档 C0；地图全量常驻内存。
- **数据与时间**：场层 32×32 分块 SoA（16 B/格；512² = 4 MiB）；简单实体层（百级实体可按域列式表或普通 SoA）；固定 10 Hz 单线程，**不上 rayon**、不上预算状态机（工作量 <0.3 ms 时并行不划算——原型实测雨天 300 活跃块 8 线程仅 1.9×，`prototype-results.md` 结论 2）；火/水用活跃集 + 双缓冲即可。
- **AI 与寻路**：可见个体 ≤500，效用评分 + `Job` 状态机；空间索引用固定 8×8 桶；寻路只做短距 A*（原型实测 256² 短距 median 8.6 µs、p95 27.8 µs；长距 median 381 µs 仍可接受但不上共享流场），无分区粗图。
- **表现**：Bevy 内置 `Sprite`/`TilemapChunk` 起步；自研像素相机（约 150 行）；单 pass 光照可后置；无 LOD（或仅渲染 LOD）。
- **参考项目**：`01-ashfolk`（640²、10 Hz、Worker 隔离、typed-array SoA、`CellSet` 活跃集、每刻 32 行地表，`src/world/cell-set.ts:3`、`src/simulation/tick.ts:1-3`）；`02-gaia-maker`（128×64、单 `Planet` 资源 + 阶段函数 + 双缓冲，`src/planet/mod.rs:135`、`src/planet/heat_transfer.rs:53-102`）；`21-sandspiel`/`22-sands-of-rust` 作为“像素格 CA 的极简边界”参照（4 B/单元、写戳/BCA 四相位），但**不作为主要架构**（A-02）；`05-stella-dei` 作反面：模拟内嵌 GL 调用导致无法无头（专题 19 T135）。
- **明确不做**：城市经济、政体、Auto-Evo、离屏 rtsim、Mod 脚本 VM、联机；不做落沙像素主玩法。
- **验收（建议）**：生成 512² 结果同种子逐字节一致；固定种子 2000 tick 两次运行 `world_hash` 一致；500 具名 + 1 万格单步 P95 ≤ 2 ms `[推断]`；常驻内存 ≤ 64 MiB `[推断]`；单文件可离线运行（若走 Web 则 Worker 单在途背压，`01-ashfolk:src/workers/simulation-worker-api.ts:20-25`）。
- **常见坑**：把 512² 的全量扫描习惯带进 1024²；在 `FixedUpdate` 用 `Time<Real>` 自门控（`02-gaia-maker:src/manage_planet.rs:79`）；每瓦片一个 GameObject（`10-project-porcupine`）；把“每 tick 扩散一格”直接写进 CA 而不做尺度换算（A-03）。

### 4.3 中型殖民地原型（Medium Colony，本作默认档）

- **定位**：《新世界盒》的**默认目标档**——单机、桌面、可回放、可存档、可扩展到内容爆炸的正式形态。
- **规模**：1024²（1,048,576 格；16 B/格 = 16 MiB 热层）；2,000 具名（`PersonId` 永久编号）+ 20,000 有 ID 的抽象乡民；内容档 C1（150 物种/5k 规则）；默认 `P0–P1` 阶段目标。
- **数据与内存**：三层混合（`research-sim-ai-pathfinding-perf.md` §1.1）：场层 32×32 分块 SoA（`TerrainBase` 16 B + 按 64×64 懒分配的 `EcoDynamic` 2–3 B/格 + 按活跃 32×32 块分配的 `ElemChunk` 4 B/格）；实体层分域列式表（`Roster`、`Fauna`、`Items`、`Jobs`、`BuildSites`、`Settlements`、`Realms`…）+ 稀有组件旁表（`MythState`、`Inventory`、`BeliefStore`、`Wound`、`Pregnancy`）；视图层 Bevy ECS 仅映射可见/近景实体。
- **时间与调度**：10 Hz 固定步、8 阶段；阶段 2/3/4 用 rayon 固定分区 `PARTS=16`；分频注册表 `tick_schedule.ron`（系统/周期/相位盐/依赖阶段/预算）；时间轮 4096 桶（覆盖 10.24 年，专题 05 行动项）；重系统（流场、寻路、年度结算）走同线程固定工作量预算状态机；LOD 四档 `Loaded / Settled / Periphery / Background`（D-02），由逻辑状态决定、随存档保存，跨档保持稳定 ID 与守恒闸门（流入/流出/补算，专题 05 避坑 9）。
- **AI 与寻路**：可见个体 ≤2,000：效用/权重选择 + 纯数据 `Job`（阶段枚举）+ 按 `JobKind` 分桶 driver + 声明式预留三件套（`item/spot/in-transit`，TTL，先匹配后移除）；宏观/离屏角色：考虑式人生事件（带冷却/互斥/候选索引/`parent_seq`，否决算术平均 + ≥0.5 阈值 + 加权抽 1）；寻路：8×8 空间桶 CSR + 32×32 分区连通 + Portal 粗图 + 分帧 A*（384/2048 扩展预算）+ 共享目标流场（`PathQueue` 1 ms/tick 预算，D-06）；影响图只做打分与 12 向 steering，不进寻路代价。
- **性能预算（默认档）**：单步 P95 ≤ 4 ms；环境阶段 0.30–0.60 ms（活跃块比例目标 ≤10%，见 §3.3 注）；`alloc_per_step.p95 == 0`；稳态内存目标 ≤512 MiB `[推断]`（草案 13 口径）；存档 10 万实体列编码 1.22 ms / 解码 1.38 ms（`【原型实测·sim-core 2026-12-17】`，手写列式 vs serde+bincode 1.54/2.32 ms）；并行 8 线程对全量 CA 4.65–5.25× 且与串行逐字节一致（同前）。
- **参考项目**：`06-rim-rs`（引擎无关 `Sim` + 固定阶段 + XML Def/ThinkTree + Bevy 前端只读，`crates/rimworld_sim/Cargo.toml:9-14`、`sim.rs:729`）；`14-space-station-14`（定向事件 + 分发表 + 原型库 + 同线程 3 ms 预算状态机，`EntityEventBus.Directed.cs:533`、`AtmosphereSystem.Processing.cs:620`）；`16-veloren`（在场 ECS + 离屏 rtsim 双轨、稳定 `ActorId`、`(seed+tick)%10` 错峰，`rtsim/src/lib.rs:56-65`、`rule/npc_ai/mod.rs:97`）；`23-thrive`（纯模拟 ECS + 仅视觉投影“同一定义复用三态模拟”，`WorldSimulation.cs:36`、`MicrobeVisualOnlySimulation.cs:12`）；`13-widelands`（时间轮命令队列 65536 桶、`src/commands/cmd_queue.h:28`）；`17-project-alice`（schema SoA + 月度交错摊日，`src/gamestate/system_state.cpp:4957`）；原型 `prototype/sim-core`（CA/空间哈希/A*/流场/存档/调度微基准）。
- **常见坑**：全图每 tick 扫描（1024² 全量 CA 1.79 ms 已占 4 ms 预算 45%，实测见 `prototype-results.md` 结论 1）；用相机决定 `update_rate`（`06-rim-rs:crates/rimworld_app/src/camera.rs:30-42` 是反例，违反 C-03）；“原槽位 SoA + 到期桶下标列表”（实测 3.09 ms/100 万，比按 `(period, phase)` 分组顺序遍历 0.103 ms 慢约 30×）；并行闭包内 `get_rng()` 或共享写（`02-gaia-maker` 反例）；把 manifest/内容原型做成数组下标引用（`06-rim-rs:sim/save.rs:8-10`）。
- **验收**：`--threads 1/8` 与分批 1/2/5 终态 `world_hash` 一致；镜头移动/渲染开关/UI 查询不改变哈希（D9 不变量）；中点存读续跑逐字段一致；10 Hz 默认档单步 P95 ≤4 ms 且 `alloc_per_step.p95 == 0`；P0–P1 阶段核心循环无占位（V0 门）。

### 4.4 行星宏观原型（Planetary Macro）

- **定位**：大世界与长时段；用于 2048² 压力档、20k 具名 / 200k 抽象、代际/年度生态演化与历史叙事；不追求每实体每刻精算，而是“**具名层精算 + 离屏层聚合/积分 + 宏观批处理**”。
- **规模**：2048²（4,194,304 格；热层 64 MiB；全图 CA 单线程实测 7.74 ms/tick = 8 ms 整步预算的 96%，必须活跃块精算 + 远区积分，`prototype-results.md` 结论 1）；20,000 具名 + 200,000 抽象 ID；内容档 C2（300 物种 / 10k 规则）；多聚落、多政体、跨代历史。
- **宏观时间**：月/季/年（40/120/400 tick）批处理与入队分帧；生态用三层（D-07）：预设物种目录 + 可遗传表型变异；植被功能型 + 月度弛豫（`04-songs-of-foss` 0.005/月，约 16.7 年 e 折）+ 迟滞相变；仅离屏生态区做年度/代际 Auto-Evo-lite（Miche 生态位树硬约束剪枝 + 相对分 + 叶能量→人口，参考 `23-thrive:src/auto-evo/AutoEvoRun.cs:72-89`，必须自修其非确定随机）。可选的宏观“无事件跳期”默认关闭，只对 `Background` 区域启用并带 `TICK_TRIGGERS` 保护与 `deficit` 误差补偿（专题 05 P7、`35-dfhack` 思路；草案未实测，`[推断]`）。
- **离屏与聚合**：离屏表 + 事件驱动（`16-veloren` rtsim 的 `bind::<Rule,Event>`），稳定 ID 跨档；聚合代理只作**展示与摘要**，保留成员 ID 可展开（铁律 2）；不建 `03-worlds` 式每格 `CellGroup`，不把未加载 NPC 常驻为休眠 ECS 实体（`16-veloren` 被否方案；INBOX theme-08 finding）。
- **技术要点**：冷档案分页/位压缩（`18-cataclysm-dda` `level_cache` 分层与 uniform 子地图思想）；生成期粗格气候 256²（`04-songs-of-foss` 1:15 量级降本）；世界生成固定管线 + 每步子种子（`26-worldengine` 9 阶段 100 子种子、`25-fantasy-map-generator` 46 步 `{id,run}`）；若做联机则默认主机排序锁步（D-04），`commit_tick = host_tick + D`（D=2）。
- **参考项目**：`03-worlds`（400×200 球面经纬格 + 全局事件 + 跳日期，注意其“1000 年/秒”未实测、不可作性能依据）；`04-songs-of-foss`（256² 粗格气候 + 月度植被弛豫 + 省份经度错峰槽，`sote/game/entities/world.lua:137-148`）；`16-veloren`（1024×1024 chunk、rtsim 离屏表）；`17-project-alice`（POP 数据导向 + SIMD + 730 天预模拟，`#ifdef NDEBUG` 下才是 730 天，debug 为 2 天，专题 09 纠错）；`26-worldengine`（9 阶段 + 100 子种子，`worldengine/generation.py:218-233`）；`23-thrive`（Miche Auto-Evo 与双账本）；`24-alien`（GPU 大规模生命但随机不可复现，只作对照）。
- **性能与容量**：压力档目标“不崩 + 关键路径有数”：2048² 环境全量 7.74 ms 已占满 8 ms，必须把活跃块压到约 ≤1.3%（局部笔刷 1.3% → 0.124 ms，实测）或远区积分；存档 8 MiB 默认档约容纳 14 万同规模实体，压力档 20 万必须冷热分离/分页/压缩（`prototype-results.md` 结论 7）；内存按“热列连续 + 冷数据旁置”控制。
- **常见坑**：以“高 FPS”冒充倍率达标；用 512² 结果替 2048² 说话；把 Auto-Evo 非确定随机带进核心（`23-thrive:src/auto-evo/CalculatePopulation.cs:67-69`）；跳过期不补偿累计量；离屏→加载不做守恒闸门（专题 05 避坑 9）；生成期一次性算完后运行期“冻结价/冻结生态”被当成永久方案（`16-veloren` 经济运行期不 tick 是反例，D-05）。
- **验收**：2048² 压力档不崩且 `bench` 报告齐全（step_ms/phase_ms/throughput/active_chunks/alloc/mem/save）；长跑 400 步审计四账 `audit_violations=0`；离屏↔加载切换后名册/账本守恒；年度批处理不阻塞主循环（固定工作量分片）；联机若启用则两端失步可定位到“首分歧 tick + 阶段 + 实体”。

### 4.5 三档对照矩阵与选档决策树

| 维度 | 轻量 2D 瓦片 | 中型殖民地（默认档） | 行星宏观 |
|---|---|---|---|
| 地图 / 热层 | ≤512² / ≤4 MiB | 1024² / 16 MiB（+稀疏暖层） | 2048² / 64 MiB（+冷分页/压缩） |
| 具名 + 抽象人口 | ≤500 + 0 | 2,000 + 20,000 | 20,000 + 200,000 |
| 内容档 | C0（40 种/1k 规则） | C1（150/5k） | C2（300/10k） |
| 核心循环 | 10 Hz 单线程；简单分频 | 10 Hz 8 阶段 + 固定分区 rayon（PARTS=16） | 同左 + 离屏表/积分/年度批处理/可选跳期 |
| 并行 | 不上（或仅渲染） | 阶段 2/3/4 只读并行 + 串行裁决 | 同左 + 慢作业池（可取消） |
| 寻路 | 短距 A* + 8×8 桶 | + 分区粗图 + 流场 + PathQueue | + 分层缓存/降级梯/跨档路径迁移 |
| AI | 效用 + Job + 小 FSM | + 离屏人生事件、LOD 思考频率 | + 宏观事件史 + Auto-Evo-lite + 可选 HTT 关键个体 |
| 经济/生态 | 可无经济；简单捕食/火水 | T0→T1（库存池/配方/市场），三层生态 | T2–T3（商队/税/国库），Auto-Evo-lite 可选 |
| 存档 | 简单快照 | 段目录 + 迁移链 + 备份 + 回放 | + 冷热分离/分页/压缩 + 快照 cut-over |
| 单步预算 | P95 ≤ 2 ms `[推断]` | P95 ≤ 4 ms（硬门） | 压力档 8 ms 级 + 不崩 `[推断]` |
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
| **P2 规模与生态** | M11 贸易与交通、M12 政权、M13 规模、M6 全面生态 | T0→T1 经济与商队；政体/外交/战争；LOD/离屏/并行/预算；Auto-Evo-lite 可选；2048² 压力档 | M3 规模基线门 + 性能门 |
| **P3 历史叙事 / Mod / 联机 / LLM** | M14 打磨与发布 + 新增 22/23/24/25/26/27 章内容 | 编年史/故事筛选；Mod overlay 与启用事务；可选脚本沙箱（I-01）；P2 主机排序锁步（默认 `net.enabled=false` 直到启用）；可选 LLM 叙事层 `wb_narrative` | 发布门（干净机/无网启动、真机冒烟、许可证/CHANGELOG、兼容矩阵） |

### 5.2 P0 原型闭环（原型闭环，1–2 个月量级 `[推断]`）

- **阶段目标**：一个可无头、可回放、可存档的最小世界闭环——**看得见 1024² 生成地形；点得中一个人；一条关系完整跑通；同种子同命令逐字节一致**。它对应专题 04 §7.6 的 P0–P1 与研究 `research-sim-ai-pathfinding-perf.md` §0。
- **必做内容**：
  1. 工作区与依赖门禁：`wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_save/wb_headless/wb_render/wb_app` 空壳 + `cargo tree` 禁令 + `unsafe` 白名单（专题 20 MUST-1）。
  2. `wb_core`：`EntityId`、`Table<T>` 世代槽位、`OrderKey`、`SystemId` 总表、`stream()` 无状态随机、Q12 定点与查表数学；`size_of::<CellFields>() == 16` 断言。
  3. 固定 10 Hz 时钟 + 带 `seq` 命令队列 + 8 阶段骨架 + 暂停/倍速/单步语义表（专题 05 Must P0 六项）。
  4. `wb_data`：RON 加载器 + `validate()` + 3 个示例物种/5 个生境 + `tick_schedule.ron` + `data_hash`（专题 20 MUST-5 的最小版）。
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
  3. 聚落派生：聚落/住区/仓库/田地/道路；聚落级人口、粮食、库存摘要；`SettlementId/RealmId` 稳定 ID；基础神力（地形/投放/火/水/生命/灾害各至少 1 个）命令化 `PowerOp`（预览/回执/拒绝原因/回滚）。
  4. 寻路与移动：船/水域（`Vessel`、`PassGrid` 水域层）、分区粗图最小版、路径失效（地图 revision + 临时阻断 + 个人知识三类分离，D-06）。
  5. 存档：段目录 + 迁移链 + 旧档金样 + 8 种损坏变体测试；回放：初始快照 + 命令日志 + 每 40/400 tick `StateHash`；`--replay --verify`。
  6. 渲染与 UI：分块瓦片缓存（可见区）+ 精灵合批 + y 排序 + 对象池 + 中文像素字体 + 观察器面板（点开查一生）+ 覆盖层注册表（政治/温度/粮食等至少 3 层）+ 基础音频。
  7. 生态最小闭环：植被演替月度弛豫 + 火蔓延概率门（`p = 0.08·fuel^1.5·wind_f…`，A-03 范本）+ 捕食/被捕食物种账本（对账）。
- **参考项目**：`08-dwarfcorp`（Thought 列表 `Happiness=50+ΣThought`、Task/Act 两层的可解释性）；`09-goblin-camp`（`Job` 有序 Task + 预留、有界匈牙利匹配 ≤20、最低库存自动派单；注意其 7 个单例是反例）；`11-porcupine-fork`（`Inventory.Claim` 120 s TTL 软预留）；`13-widelands`（Request/Supply/Transfer + 旗路网思想，但只取“合并即时、分裂延迟、周期结算”）；`10-project-porcupine`/`08-dwarfcorp` 的反面教训（先删后判丢任务、空 catch）；`16-veloren` 的 `rtsim` 只借“离屏表待 P2”；`01-ashfolk` 的观察器与图标唯一性；`33-zhulu-rebuild` 的 `ChronicleManager` 分级编年史（永久/重要/琐事、25 年桶、软上限 600/国）留到 P2。
- **验收指标**：1 年（400 tick）长跑可解释、`audit_violations=0`（名册/四账/工单龄/死因）；`first-year` 剧本通过；存档门（中点往返 + 旧档金样 + 损坏变体拒绝且原档不变）；内容门（新增内容三组测试 + 图标唯一 + 无死配置）；女性/男性/儿童/老人至少 4 类生命周期样本可查；回放与实时同终态。
- **常见坑**：先把“文明/政权/战争”做出来而个体仍是随机游走（前作 L-07/L-18 广度先于深度）；把预留做成中央队列（专题 06 K2 裁决：声明式预留 + 按 `(owner, job_id)` 释放）；`JobQueue.GetJob` 先 `RemoveAt` 再判断（`10-project-porcupine` 丢任务反例）；需求声明了不接线（`11-porcupine-fork` `NeedState` 死分支、`27-neighborly` `requirements=[]`）；`serde(default)` 当迁移；图标/画笔复用同一像素图（前作 71 支画笔仅 55 种结果，规避=注册表自动生成 + RGBA/轮廓唯一性检查）。

### 5.4 P2 规模与生态（规模与生态，3–6 个月量级 `[推断]`）

- **阶段目标**：在 1024² 默认档稳定 10 Hz × 2000 具名 + 2 万抽象、单步 P95 ≤4 ms 的前提下，加入贸易、政体、全面生态与离屏模拟；让 2048² 压力档“不崩且有数”。
- **必做内容**：
  1. 经济 T1→T3（D-05）：聚落 `Market`（16 商品定长 `GoodMap`）+ 供需反馈价（Q12 定点，alice 速度 0.02、平滑 0.0075、置信度 +1/365、期望/实际双概率）；Coin 即普通商品 + 价差商队；税—国库—稳定度；不做一般均衡；运行期必须 tick。
  2. 政体与文明（专题 08）：具名名册 + 整数距离桶疆域 + 40/120/400 tick 周期 + `ScheduledEvent` 排程到期复验；稳定度惯性滑动（0.80/0.20）+ 管道化修正；外交/战争分数/白和/求和意愿；附庸防链式；编年史分级与 25 年桶压缩（软上限 600/国）；语义命名 `Meaning→NameBase` + 盐值重抽。
  3. 生态与演化（D-07）：三层生态落地；区域 NPP/承载力慢层；离屏 Auto-Evo-lite（年度批处理，固定工作量 5–20 ms/步，显式种子，`ExternalEffect` 双账本）；群系“后者覆盖”修正为显式 `priority` + `break` + 兜底；冲突/捕食/疾病/蝗灾事件（蝗灾全库零实现，自建为可选）。
  4. LOD 与离屏模拟：`Loaded/Settled/Periphery/Background` 分区、提升/降级三闸门（流入/流出/补算）、离屏表 + 规则事件；宏观“无事件跳期”仅实验开关（默认关，需“跳过 vs 逐刻”等价测试）。
  5. 性能工程：活跃块 + 分频注册表全覆盖（环境/火/水/元素/感知/家庭/聚落/政权）；同线程预算状态机（流场/寻路/年度结算）；阶段 2/3/4 固定分区 rayon + 串行提交；`wb_headless bench --profile all` JSON 报告、四档预算（512²/1024²/2048²/压力档）、`alloc_per_step.p95==0`、相对基线 P95 退化 >10% 即失败（专题 11 M1）；`PERF_BUDGET.md` 落盘。
  6. 叙事底座：只追加结构化事件账本 `EventRecord{seq, tick, kind, roles, payload, parent_seq, template}` + 分层编年史（`ChronicleEntry`）+ 轻量 salience 标注；故事筛选模式 DSL 的自建最小版（离线/按需查询）；个人史 `LifeArchive.milestones`（只留里程碑与因果链，读取时按观察者投影）。
  7. 渲染增强：光照 1/4 分辨率 + 昼夜/季节色表（单 pass）、渲染 LOD 三档、实例化与动态画质（自动降档只改视觉项）、调试面板（阶段 P95/活跃块/draw call/内存/RSS）。
- **参考项目**：`17-project-alice`（供需反馈价格环、POP 月度交错、SIMD/双缓冲、`presimulate` 注意 `NDEBUG` 语义——release 730 天 / debug 2 天，专题 09 纠错）；`16-veloren`（rtsim 离屏表、错峰累计 dt、慢作业池）；`23-thrive`（Miche 生态位树与能量守恒式人口、`AutoEvoRun` 状态机、`gameplayPopulations` 与 `ExternalEffects` 双账本；须自修 `new XoShiRo256starstar()` 非确定随机）；`01-ashfolk`（哈希顶极 + 恢复预算 + 种子库）；`04-songs-of-foss`（月度弛豫 0.005/月、粗格气候）；`25-fantasy-map-generator`（统一堆 + 成本表扩张内核、语义命名两步法）；`33-zhulu-rebuild`（编年史分级裁剪、稳定度滑动）；`27-neighborly`（LifeEvent 带否决均值公式）；`36-df-structures`（多态历史事件 134 类、个人史）；`03-worlds` 只作“每格 `CellGroup`/跳日期”反例。
- **验收指标**：M3 规模基线门（1024² 默认档生成/步耗时 P95/内存/存档字节基线入账；2048² 压力档不崩）；性能门（P95 不回退超过阈值；无每 tick 全量扫描告警）；长跑 400 步四账审计 0 违例；1 年/10 年长跑无幽灵人口/工单龄超限；离线 Auto-Evo 不阻塞主循环且结果可复现；10 万实体存档往返 < 2 ms 量级（`【原型实测·sim-core 2026-12-17】` 手写列式 1.22/1.38 ms）。
- **常见坑**：把经济与生态做成“生成期冻结一次”（`16-veloren` 运行期 `World::tick` 为空、`25-fantasy-map-generator` 一日冻结经济是反例；D-05 明确运行期必须 tick）；价格做成均衡解（alice 是平滑反馈环不是一般均衡）；用 `Vec`/`HashMap` 迭代顺序做经济结算；Auto-Evo 随机不入档；跳过期的 `deficit` 补偿不做；预算按墙钟（必须固定工作量，专题 11 冲突 5）；让相机驱动模拟 LOD（`06-rim-rs:crates/rimworld_app/src/camera.rs:30-42` 反例）。

### 5.5 P3 历史叙事 / Mod / 联机 / LLM（生态与发布，3–6 个月量级 `[推断]`）

- **阶段目标**：把世界从“能玩”做到“值得讲、能扩展、能和朋友一起玩、可发布”；所有外围能力**默认关闭、可选启用、失败可回退**。
- **必做内容**：
  1. 历史叙事（专题 16、22 章方向）：完整 `EventLog` + 编年史 + 故事筛选（规则模式 DSL：角色约束/时间窗/序列/因果链/聚合 + 重要性评分：稀有度/中心度/后果/波及数）+ 模板叙事（零 LLM 基线）；观察者视角传播（读取时投影，不复制记忆数组）；命名/传说与级联改名。
  2. Mod 生态（专题 13）：RON overlay 五阶段 `register → load(inherit+deferred) → patch(Replace/Merge/Append/Remove/Relative) → finalize(validate) → hash`；`ModEnablePlan` 事务启用（依赖图 + 三色 DFS + 版本约束 + Commit/Rollback）；内建钩子表（ID/触发点/覆盖测试 + 启动自检）；Mod 数据独立段（`mod_data`，带 `schema_version`）；新下载默认禁用；不支持运行期卸载写进契约。
  3. 脚本层（I-01 可选，见 §8）：`wb_script` 仅 L1 原型（Rhai 或 mlua+Luau，feature 默认关），只接 `OnThink(interval)`/`OnEvent`，只读 `Observation`，只出白名单 `Intent`，fuel/内存/每 tick 总预算，失败回退原生 AI。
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
| **P3 叙事/Mod/联机/LLM** | 值得讲、能扩展、能联机、可发布 | 故事筛选（自建）+ 模板叙事 + 观察者投影；Mod overlay + 事务启用 + 钩子表 + `mod_data`；可选脚本沙箱（I-01）；主机排序锁步 + 快照 cut-over + Epoch + `.wbd`；可选 `wb_narrative` + 录制回放 + 预算熔断；发布工程/兼容矩阵/故障注入；美术与内容量产 | 33-zhulu-rebuild、28-cultivation-world-sim、29-phos、34-worldbox-multiplayer、13-widelands、17-project-alice、31-neomodloader、16-veloren、14-space-station-14 | 发布门；Mod 合约测试；锁步 1 万 tick 无失步 + 失步注入可定位；脚本回退 hash 可复现；LLM-T01…T16；三剧本 + 夜跑全绿 | Mod 半加载/热重载引用失效；脚本进热路径；LLM 直写/读档重调；周期性全量快照；只关 AI 不封写入口；不做真机冒烟 |

### 5.7 停止/回退规则

- **停止规则**：连续两个里程碑未过 V0 或规模基线门 → 先缩范围、砍内容、降人口档；**不换技术栈**；换栈须提交证据笔记（性能/美术成本/迁移代价）并经 1–2 周对照原型（专题 20 里程碑门禁“停止/回退规则”，前作 PL-14、L-18）。
- **每阶段提交基线**：小步提交、每阶段打 tag/记录构建哈希；禁止单提交压缩快照与浅克隆（前作/项目复盘教训，专题 20 避坑 45）。
- **反馈回路**：每里程碑一个可玩 demo 剧本 + 每两个 M 一次真实试玩；反馈进场景库，避免由实现者自评（专题 20 R-14）。
- **范围闸门**：V0 前禁止扩内容（R-03）；`I-01/I-02/I-03` 未过辩论与裁决前不得进入主路径（§8）。

<!-- PART3 -->

