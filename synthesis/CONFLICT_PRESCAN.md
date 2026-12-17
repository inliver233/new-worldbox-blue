# 跨项目分歧预扫描清单（CONFLICT_PRESCAN）

> 用途：供 20 个专题子智能体与主进程冲突裁决（`synthesis/CONFLICT_ADJUDICATION.md`）直接引用。
> 证据范围：`reports/*/SUMMARY.md` 已读 42 份（`w04-widelands-site` 截至本稿尚无 SUMMARY，不纳入）；抽查 `ESSENCE.md`/`APPENDIX.md` 片段、`synthesis/MASTER_OUTLINE.md`、`workspace/state/themes.json`（20 个专题 slug）。术语编号 `Txx` 引用 `synthesis/TERMINOLOGY_GLOSSARY.md`。
> 置信度约定：**高**＝双方均有 SUMMARY 原文锚点且论据直接；**中高**＝一方锚点完整、另一方为归纳/ESSENCE 单句；**中**＝仅一方明确表态，另一方由范式反推；**低**＝依赖推断或覆盖薄弱，需要源码级核验。
> 专题编号：T01=worldgen-terrain，T02=ecology-biomes，T03=cellular-automata-grid-physics，T04=architecture-paradigms，T05=simulation-loop-scheduling，T06=agent-ai-jobs，T07=pathfinding-spatial-index，T08=civilization-politics，T09=economy-trade-production，T10=evolution-artificial-life，T11=performance-parallel-gpu，T12=save-determinism-replay，T13=data-driven-modding-reverse，T14=multiplayer-networking，T15=combat-health-items-building，T16=social-simulation-narrative，T17=llm-agent-world-sim，T18=map-generators-editors，T19=rendering-ui-god-tools，T20=engineering-pitfalls-community。

---

## 一、跨项目分歧/对立做法（22 组）

### G01 架构范式：ECS vs 非 ECS（纯 ECS 是否值得）

| 字段 | 内容 |
|---|---|
| **议题** | 世界模拟内核应采用 ECS，还是"单一世界状态 + 阶段函数/对象 OOP"？ |
| **正方（ECS）** | `14-space-station-14`：定向事件 + 原型分发表 + 组件生命周期支撑 1,100+ 内容系统与上万个原型，"数百系统不互相调用"（`EntityEventBus.Directed.cs:533,562`、`Archetype.cs:9`）；`23-thrive`：`WorldSimulation` 纯模拟 ECS + 属性声明式系统生成时间表（`WorldSimulation.cs:36,183-233`、`MicrobeWorldSimulation.generated.cs:11-37,675-702`）；`16-veloren`：在场实体用 specs ECS；`06-rim-rs`：Bevy ECS 只用于前端（注意：模拟核心**不是** ECS）；`12-mindustry`：编译期组件拼装（**非运行时 ECS**）。 |
| **反方（非 ECS）** | `02-gaia-maker`：单个大 `Planet` Resource + 过程式流水线，ECS 只做壳/渲染/UI，"不要逐 tile ECS"（`planet/mod.rs:118-167`，被否方案 `notes/rejected/...per-tile-ecs-entities-and-individual-ai.md`）；`01-ashfolk`：明确 No ECS、No event bus（`docs/plan.md:685-694`），"普通对象实体 + 固定顺序系统"；`04-songs-of-foss`：Lua 表 OOP + RAWS 注册表；`18-cataclysm-dda`/`07-keeperrl`/`08-dwarfcorp`：OOP/组件树；`13-widelands`：对象式模拟 + 时间轮；`17-project-alice`：DataContainer schema SoA（数据导向，不是 ECS）；`19-citybound`：纯 Actor。 |
| **中间派/折中** | `16-veloren`：rtsim 离屏表 + 在场 ECS 双模式；`23-thrive`：局内 ECS + 生态/物种 OOP 领域对象；`12-mindustry`：编译期组件拼装 + OOP 内容对象；`06-rim-rs`：引擎无关 `Sim` + Bevy 前端；`03-worlds`：事件驱动 + 格级聚合 + JSON 表达式 DSL；`14-space-station-14` 自身只在实体/组件层解耦，系统间仍有 2,233 个 `[Dependency] System` 字段（反身提醒）。 |
| **初步适用边界** | ECS 的收益在"数百内容系统、上万原型、多人在场实体"（SS14/Thrive 规模）才兑现；上帝模拟的宏观层是"每格一个值/每格一个聚合格"，用 SoA 场 + 阶段函数（`02`/`01`/`04`/`17`）成本低 10 倍。`14` 的查询仍是组件字典枚举（作者注释"将来用 Arch"，`EntityManager.Components.cs:2698`），ECS 本身不自动带来性能。 |
| **建议裁决专题** | T04 architecture-paradigms；联动 T11 performance-parallel-gpu、T05 |
| **置信度** | 高（双方均有锚点与"被否方案"记录） |

### G02 模拟时间模型：固定步长全量 tick vs 事件驱动/月步进/日期跳跃

| 字段 | 内容 |
|---|---|
| **议题** | 世界是否每刻全量推进所有格与所有实体？ |
| **正方（固定 tick 全量/分频）** | `06-rim-rs`：`Time::<Fixed>::from_hz(60)` + `Sim::tick` 顺序写死（`app/main.rs:116,235-241`、`sim.rs:729-882`）；`14-space-station-14`：`GameLoop.cs:140` 固定步长；`23-thrive`：固定 1/60 步（`WorldSimulation.cs:183-233`）；`01-ashfolk`：tick=0.1s、每批≤40 刻（`simulation.ts:45-46,578-659`）；`20-powder-toy`/`13-widelands`/`09-goblin-camp`/`10-project-porcupine`：定频 tick。 |
| **反方（事件驱动/跳日期/月步进）** | `03-worlds`：只存 `CurrentDate`，所有未来工作排入 `BinaryTree<long, WorldEvent>`，无事件跳日期（`World.cs:290,1347-1694`），`CalculateNextUpdateDate` 使更新跨度在 5 年～约 16 万年间自适应（`CellGroup.cs:2265-2391`）；`27-neighborly`：月度步进、无坐标、无日程（`datetime.py:16-125`、`docs/source/location-preferences.rst:49-52`）；`25-fantasy-map-generator`：46 步生成管线一次算完，唯一 tick 只在战斗模拟器（`generation-pipeline.ts:38-85`、`battle.ts:863`）；`26-worldengine`：离线顺序管线无运行时模拟。 |
| **中间派/折中** | `16-veloren`：rtsim 每 tick 驱动但错峰跳帧 + 累计 dt（`npc_ai/mod.rs:97,111-190`）；`04-songs-of-foss`：120 刻/小时、86,400 刻/月 + 经度错峰槽（`world.lua:137-148,772-773`）；`13-widelands`：唯一时间轮命令队列，全部延迟工作收敛为命令；`12-mindustry`：宏观 2 分钟回合 + 微观实时分层（`Universe.java:151-267`）；`33-zhulu-rebuild`：年 `updateAge` 只做 O(1) 入队 + 每帧 4ms 分帧（`ZhuluYearDriverPatch.cs:19-149`）；`03-worlds` 自述启示：事件驱动/解析层 + 可选固定步长微观层双轨。 |
| **初步适用边界** | 选固定 tick：在场实体、物理/CA、需要逐刻回放与多人的场景；选事件驱动/月步进：玩家不可见的离屏人口、文化、经济、历史（年/月粒度）；二者可双轨：宏观事件驱动 + 微观固定 tick，用稳定 ID 连接（`16` 的 ActorId、`03` 的格 id）。`28-cultivation-world-sim` 的 29 相位月度管线（`phase_registry.py:135-165`）是月度粒度的 LLM 变体。 |
| **建议裁决专题** | T05 simulation-loop-scheduling；联动 T08、T16、T17 |
| **置信度** | 高 |

### G03 确定性/多人：锁步确定性 vs 服务端权威状态同步 vs 权威主机镜像 vs 预测回滚

| 字段 | 内容 |
|---|---|
| **议题** | 多人/回放应靠"各端重算（锁步）"还是"权威端发状态"？ |
| **正方 A（锁步）** | `13-widelands`：逻辑线程 + `logic_rand()` 写同步流 + MD5 摘要比对 + 失步写 `.wse`（`gamehost.cc:2105-2180`、`game.h:67-107`、`replay.cc:53-268`）；`17-project-alice`：命令总线 lockstep + 每 tick checksum + 失配写 OOS 报告（`commands.cpp:6120-6165`、`network.cpp:1583`）；`12-mindustry` 早期尝试"同步随机种子"被作者否（`NetClient.java:630-633`，被否方案 `notes/rejected/...lockstep-random-seed-sync.md`）。 |
| **反方（状态同步/权威主机）** | `12-mindustry`：服务端权威校验移动/建造 + ≤800 字节 `entitySnapshot` + 字段插值（`NetServer.java:754-903,1310-1423`、`NetClient.java:523-655,760-790`）；`34-worldbox-multiplayer`：King 单权威 + Server 只路由 + Follower 只镜像（`docs/ARCHITECTURE.md:23-32`、`GameServer.cs:327-349`），明确"不是确定性帧同步"；`19-citybound`：服务端权威 + `KnownState` 增量 + WASM 节点（`cb_browser_ui/src/lib.rs:66-160`）；`16-veloren`：服务器权威 + QUIC + `RegionMap` 距离降频。 |
| **中间派/折中** | `14-space-station-14`：Shared 逻辑两端跑 + 客户端预测 + 回滚重放（`ClientGameStateManager.cs:637,704`）+ PVS；`15-ss14-docs`：预测作为一等约束（`prediction-guide.md:15-50,292-387,433-570`、`conventions.md:632-684,797-832`）；`01-ashfolk`：仅同 V8 内确定（`docs/plan.md:126-148`）；`04-songs-of-foss`：README 声称多人/失步检测在代码中未找到（SUMMARY 局限）。 |
| **初步适用边界** | 锁步适合"输入少、模拟确定、对带宽敏感、单机回放同构"（Widelands/Vic2；自研若回放/调试优先可先做锁步）；权威主机/状态同步适合"闭源/复杂模拟、不想保证确定性、要防作弊"（34）；预测回滚是"多人动作游戏级"复杂度，仅当延迟敏感且模拟完全共享逻辑时值得（SS14）。`34` 自述启示：上帝模拟"单权威模拟端 + 事件镜像 + 按需增量快照"是更稳的第一阶段。 |
| **建议裁决专题** | T14 multiplayer-networking；联动 T12 save-determinism-replay |
| **置信度** | 高 |

### G04 架构范式：ECS vs Actor（消息传递）vs 数据驱动 OOP

| 字段 | 内容 |
|---|---|
| **议题** | 模拟并发的骨架用 ECS、Actor、还是 OOP 数据驱动？ |
| **正方（Actor）** | `19-citybound`：kay Actor 运行时，Lane/Household/Trip 是 Actor，`global_broadcast` 语义事件下行，浏览器 WASM 节点是 Actor（`cb_browser_ui/src/lib.rs:40-160`、`cb_time/src/actors/mod.rs:17-67`）；优点：服务端权威、增量 `KnownState`、纯函数规划 diff。 |
| **反方（Actor 不可扩）** | `19-citybound` 自身局限即反方证据：单线程 `cb_server/main.rs:36-108`、`MEMOIZED_BANDS_OUTLINES`/`OCC_VEG_CELLS`/`static mut SYSTEM` 等不可线程安全静态、`global_broadcast` 无空间过滤、`add_car` 线性插入、`SwitchLane` O(n²)、无并行（SUMMARY 避坑 1）；"每车道/每出行一个 Actor"被否（`notes/rejected/...per-lane-thread-sharding.md`）；车辆实际聚合在 `Lane.microtraffic.cars` 值数组（`microtraffic/mod.rs:19-105`）。`17-project-alice`：单线程固定 tick 表 + 块内并行（`system_state.cpp:4937-5570`）；`02-gaia-maker` 单 Resource。 |
| **中间派/折中** | `14-space-station-14` ECS + 定向事件（事件是"方法调用解耦"不是消息队列）；`16-veloren` rtsim 规则绑定 `bind::<Rule,Event>`（`rtsim/src/lib.rs:162,199-209`）；`23-thrive` 属性生成的 `SimpleBarrier(2)` 时间槽（`MicrobeWorldSimulation.generated.cs:11-37`）；`27-neighborly` 自研 ECS + 同步事件；`12-mindustry` 编译期组件拼装 + 注解生成。 |
| **初步适用边界** | Actor 适合"低速、强一致、可持久化的外部交互面"（计划、家庭、路网），不适合"每实体一 Actor 的海量个体"；主进程可裁为：内核模拟 = 固定阶段/ECS，海量个体 = 容器内值数组 + 相位错峰（`19` 自己车流就是这么做的），Actor 仅作可选的外围服务层。 |
| **建议裁决专题** | T04 architecture-paradigms；联动 T11、T14 |
| **置信度** | 高 |

### G05 网格物理：CPU 元胞自动机 vs GPU 块元胞/粒子 vs 混合

| 字段 | 内容 |
|---|---|
| **议题** | 落沙/流体底层跑 CPU 顺序 CA，还是 GPU 并行内核？ |
| **正方（CPU 顺序 CA）** | `20-powder-toy`：单线程确定顺序 + 定长 56B Particle AoS + 侵入式空闲链表 + `pmap` 打包（`Particle.h:5-22`、`Simulation.h:38-84`、`Simulation.cpp:1785-1790,1995-2010,3347-3441`），可撤销、可回放、RNG 入快照（`SnapshotDelta.cpp:5-75`、`tpt-rand.cpp:10-24`）；`21-sandspiel`：Rust→WASM CPU CA 约 1,790 行 + 写戳 + 奇偶交替扫描（`lib.rs:180-231,104-107`）。 |
| **反方（GPU）** | `22-sands-of-rust`：块 CA + 4 相位步进网格在 WebGL1 片元着色器并行（`compute.frag:46-122,124-226`）；`24-alien`：CUDA Graph 整步缓存 + 指针数组 + 堆 GC + CUDA-Vulkan 外部内存零拷贝（`SimulationKernelsService.cu:83-233`、`GarbageCollectorKernels.cu:15-57,186-322`、`CudaGeometryBuffers.cu:45-73`）；局限：WebGL1 规则约 255 条上限、浮点相等匹配、CPU/GPU 参考实现已漂移（`compute.frag:194-226`、`rules.rs:87-118`、`field.rs:40-61`）；`24-alien` 随机不可复现（`CudaNumberGenerator.cuh:114-130`）。 |
| **中间派/折中** | `21-sandspiel`：CPU CA + GPU 流体分流，只交换每格 4 字节 `Wind` 接口（`fluid.js:595-619,787-851`、`velocityOut.glsl:8-15`、`gradientSubtract.glsl:24-38`）；`20-powder-toy`：渲染线程只读副本 + FFT 引力延迟容忍（`Fft.cpp:102-251`、`SimulationData.h:136-143`）；`gaia-maker` 启发：`22` 结论"GPU BCA 只适合做视觉物理层，核心瓦片/生物/国家/历史留在 CPU 权威层"（SUMMARY 启示 1）。 |
| **初步适用边界** | CPU CA：目标 200×200～612×384 像素、需确定性/撤销/回放/存档；GPU：目标 "百万级粒子/软体细胞"、可容忍非确定/纹理状态难存档；自研首版建议 CPU CA + 粗格场（`20` 双网格），GPU 作为视觉增强（`21` 接口模式），不把国家/AI 放到 GPU。 |
| **建议裁决专题** | T03 cellular-automata-grid-physics；联动 T11、T10 |
| **置信度** | 高 |

### G06 世界生成哲学：物理科学模型 vs 程序化噪声 + Voronoi + 管线步骤表

| 字段 | 内容 |
|---|---|
| **议题** | 世界生成该追求"物理/地质正确"，还是"可玩性/可控性优先"？ |
| **正方（科学模型）** | `04-songs-of-foss`：板块→岩性→气候→水文→冰川→土壤→植被→群系，约 100 万格球面（`libsote/world-generator.lua:171-227`、`world.lua:38-111`）；`02-gaia-maker`：EBM 能量平衡 + 碳循环 + 6 时代文明（`heat_transfer.rs:48-102,183-222`、`biome.rs:43-186,284-325`）；`26-worldengine`：板块→温度→降水→河流侵蚀→雨滴→Holdridge（`generation.py:218-268`）；`05-stella-dei`：有量纲热传导/水汽/风/降水（`planet.zig:702-1184`）；`w01-gleba-itch`：地转风近似 + 12 采样/年 + 雨影/洋流（`page-12.txt:62-78`）。 |
| **反方（程序化/可玩性）** | `25-fantasy-map-generator`：规则点阵 + 抖动 → Voronoi → 46 步 `{id,run}` 管线，不追物理、重语义与命名（`grid-generator.ts:31-48`、`generation-pipeline.ts:38-85`）；`03-worlds`：15 大陆椭圆 + 9 层 Perlin + 正弦温度 + 上风高度差雨影 + 排水/填洼/侵蚀 + biome 软混合（`World.cs:2551-2646`）；`01-ashfolk`：simplex 种子生成 + 河湖 0.7s 静默重算；`37-procgen-links`：保守规则+温度权重（`external/_extracted/15.md:7-28`）、Voronoi 多边形 CPU 太慢。 |
| **中间派/折中** | `02-gaia-maker` 自述"量纲真实、查表近似"，README 的 real physics 只是量纲级近似（SUMMARY 局限）；`26-worldengine` 文档称雨影实际未实现——科学叙事易超卖；`04-songs-of-foss` 自述"生成期一次性求解 + 运行期只读"，粗格气候 256×256 上采样降 15 倍成本（`utils.lua:124-196`）；`w01-gleba-itch` 三条互斥导入工作流（随机 / crustmap+platemap / heightmap 只出气候）（`thread-15.body.txt:5-17`、`thread-17.body.txt:28-32`）。 |
| **初步适用边界** | 科学模型适合细粒度气候/生态/文明耦合的"硬核上帝模拟"且接受生成耗时与调试成本；程序化适合快速可玩、地图工具、社区分享；共同最佳实践 = 阶段管线 + 子种子冻结 + 分位阈值 + 群系表（见共识 C05/C06/C07）。`37-procgen-links` 提醒"加物理/加多边形不等于更好"（`external/_extracted/49.md:29-81`、`45.md:66`）。 |
| **建议裁决专题** | T01 worldgen-terrain；联动 T18 map-generators-editors、T02 |
| **置信度** | 高 |

### G07 AI 范式：效用/权重/ThinkTree/行为树/HTN/GOAP/考虑式事件，各执一词

| 字段 | 内容 |
|---|---|
| **议题** | 个体 AI 用什么范式、在什么规模用？ |
| **正方 A（数据化树 + 优先级）** | `06-rim-rs`：ThinkTree 解释器按 `class` 求值、未知节点安全降级（`think.rs:222-575`）+ `WorkGiver` 契约公式（`work.rs:129-173`）+ `ReservationManager`（`reservation.rs:84-320`）；`08-dwarfcorp`：`Task`（全局可比较）+ `Act` 协程行为树（`Task.cs:9-55`、`Act.cs:20-70`、`CreatureAI.cs:673-693`）；`18-cataclysm-dda`：行为树 + utility + oracle 混合"比纯 BT 或纯 GOAP 更贴近实际"（`ESSENCE.md:178`）；`14-space-station-14`：HTN 异步规划器 4ms 队列/128 NPC 配额（`HTNPlanJob.cs:39`、`HTNSystem.cs:26,178,342`）。 |
| **反方（不要行为树/GOAP）** | `07-keeperrl`：效用行为栈权重降序支配剪枝 + 惰性 `TaskMap` 任务池（`monster_ai.cpp:1224-1262`、`task_map.cpp:64-123`），"比行为树/GOAP 规划器省配置且可序列化"（SUMMARY 启示）；`01-ashfolk`：权重工作选择 13 项 + 可序列化 Job 状态机（`work-planner.ts:38`、`job.ts`），"无需行为树/GOAP 就能产生合理分工"（`ESSENCE.md:70`）；`27-neighborly`：`LifeEventSystem` 每月枚举已注册事件、带否决算术平均打分、≥0.5 加权抽 1 个（`systems.py:782-835`、`life_event.py:223-348`）；`20-powder-toy`：火柴人 4 相步态状态机 + 13 个经验 PD 参数，小规模无需行为树/寻路（`STKM.cpp:527-1262`、SUMMARY 启示 5）；`16-veloren`：`Action` 组合子 `then/choose/repeat/stop_if/interrupt_with`（`rtsim/src/ai/mod.rs:150,177-408,764`）。 |
| **中间派/折中** | `13-widelands`：任务栈 `Bob::Task` + `signal` 异步事件（`bob.h:77-211`）；`15-ss14-docs` 自述启示：只给少量关键个体上 HTN/规划，规划作业必须可挂起；`14` 的启示 3 同；`09-goblin-camp`：`NPC::Think()` 约 1,000 行状态机 + 小队订单轮转（`NPC.cpp:655-1654,1895-2014`）；**GOAP 在 42 份 SUMMARY 中无实现案例**（仅 `01`/`27` ESSENCE 提"无需 GOAP"），JPS 仅 `06` ESSENCE 一句建议。 |
| **初步适用边界** | 规模决定范式：逐刻每实体重评（`01`/`07` 效用）适合 ≤10³ 在场个体；数据化树（`06`）适合"要复刻/Mod 挂点"；HTN（`14`）适合"少量 NPC 多步任务 + 可中断"；考虑式事件（`27`）适合月步进宏观角色；FSM + 指令位（`20`）适合像素小人。自研 WorldBox-like：宏观角色用考虑式 LifeEvent + 权重表，在场个体用效用 + Job 状态机，少量英雄/将领可上 HTN；**不推荐纯 GOAP**（无证据案例）。 |
| **建议裁决专题** | T06 agent-ai-jobs；联动 T04、T16 |
| **置信度** | 高 |

### G08 寻路与空间索引：A* 精确 vs 分层/流场/区域图近似 vs 分帧预算

| 字段 | 内容 |
|---|---|
| **议题** | 大地图寻路与查询用"精确短路径"还是"近似/分层/预算化"？ |
| **正方（精确 A* + 固定邻居序）** | `06-rim-rs`：自写 4 叉堆 + 固定邻居序 + octile 启发式 + 重开余量（`path.rs:218-266,332-420`），"可复刻原游戏"；`13-widelands`：节点内嵌寻路状态 + cycle/cookie + 多源 RouteAStar（`routeastar.h:30-197`、`map.cc:2027-2079`）；`08-dwarfcorp`：能力表驱动的加权 A*（`f=g'+w*(h+100)`，`AStarPlanner.cs:343,713-719`）+ 可取消 + `PlanService` 2 线程池（`PlanService.cs:73-109`）；`18-cataclysm-dda`：A*（但包围盒太小被作者自嘲，`pathfinding.cpp:503-740`）。 |
| **反方（近似/分层/流场）** | `12-mindustry`：流场每场 12ms 后台预算 + `completeWeights` 发布（`Pathfinder.java:82,284-355,610-640`）+ 12×12 HPA* + raycast 快路径（`ControlPathfinder.java:88,1130-1212`）；`01-ashfolk`：40m 区域图 CSR 邻接 + 区域 A* → 格 A* → LOS 拉直 + 放弃上限；`07-keeperrl`：误差启发式 + 反向 15 步 + 15 格裁剪（`shortest_path.cpp:283-300`）；`14-space-station-14`：网格 4×4 面包屑合并多边形 A*+BFS + 0.45s 图刷新（`npcs.md:3-147`）；`10-project-porcupine`/`11-porcupine-fork`：房间图 + 单格 A* 两层；`19-citybound`：landmark 路由 3 跳传播（`pathfinding/mod.rs:13-265`）；`16-veloren`：分帧可中断 `Astar::poll` 返回 Pending/Path/Exhausted + 站点内/站间两级（`common/src/astar.rs:101,158`、`npc_ai/movement.rs:3,75`）。 |
| **中间派/折中** | `12-mindustry` 自身两套并存（流场给单位群、HPA* 给玩家控制单位）；`25-fantasy-map-generator` 五类生长共用一份 FlatQueue Dijkstra + 预算（`flat-queue.ts:2`、`states-generator.ts:456-522`）；`15-ss14-docs`：Context Steering 12 方向避障 + 多边形图寻路（`npcs.md:3-147`）。 |
| **初步适用边界** | `06`/`13` 的"精确+复刻"只在目标为逐位兼容时值得；自研大规模（数千单位）默认：多源流场（同目标群）+ 区域图 A*（跨区）+ 分帧/预算（`16` 的 `poll()` 模式），并给失败/放弃上限（`01`）；空间索引用网格桶/四叉树/位图分层（`12` 三件套、`24` 三网格），不要全表线性扫描（`06` 反例）。JPS 无实现案例，不要引用为证据。 |
| **建议裁决专题** | T07 pathfinding-spatial-index；联动 T11 |
| **置信度** | 高（JPS/影响图部分中低） |

### G09 数据/Mod 格式与脚本：XML/JSON/YAML/文本 DSL vs Lua 运行时脚本 vs 反射 API

| 字段 | 内容 |
|---|---|
| **议题** | 内容与扩展以什么载体声明、脚本绑定放到哪一层？ |
| **正方（声明式数据 + 编译/校验）** | `14-space-station-14`：YAML 多父继承 + partial 覆盖 `!Remove/!Clear/!Index` + `Content.YAMLLinter` 校验门禁（`yaml-inheritance-guide.md:116-293`、`partial-prototypes.md:59-316`、`Content.YAMLLinter/Program.cs:81`）；`06-rim-rs`：XML Def 继承 + `DefId<T>` 句柄（`defs/inherit.rs:39-131`、`typed.rs:3362-3396`）；`11-porcupine-fork`：`BuildableComponent` + `[BuildableComponentName]` + JSON 组件（`Furniture.json:267-363,426-526`、`BuildableComponent.cs:306-327,393-437`）；`12-mindustry`：revision JSON 字段级迁移 + 注解生成（`EntityIO.java:47-123`）；`18-cataclysm-dda`：`generic_factory` + 未读字段审计（`generic_factory.h:139-584`、`init.cpp:955`）；`27-neighborly`：Pydantic `ContentDefinition` + 定义编译器（`definition_compiler.py:26-118`）。 |
| **反方（运行时脚本/反射）** | `13-widelands`：Lua 描述两阶段懒加载 + 生产程序 DSL（`description_manager.cc:74-280`、`production_program.cc:1231-1410`）+ Add-on `preload/postload`；`10-project-porcupine`/`11-porcupine-fork`：MoonSharp Lua + Mono.CSharp 运行时编译 + 字符串回调（`ModsManager.cs:204-221`、`CSharpFunctions.cs:63-114`）；`12-mindustry`：Rhino JS + `LExecutor` 单步 VM 按块计费（`LogicBlock.java:45-48,556-571`）；`20-powder-toy`：Lua 覆盖元素属性与钩子（`LuaElements.cpp:403-470`）；`31-neomodloader`：Roslyn 运行时编译 + Harmony 补丁 + publicized 私有成员（`ModCompileLoadService.cs:1051-1071`、`NeoModLoader.csproj:73-75`、`ModDeclare.cs:256-257`）；`32-worldbox-mcp`/`34-worldbox-multiplayer`：纯反射驱动闭源对象；`35-dfhack`：XML 结构 IDL + Lua 5.3 + C++ 插件 + vtable 拦截。 |
| **中间派/折中** | `07-keeperrl`：文本 DSL 与二进制存档同构的同一 `serialize()` + `inherit/append` + `KeyVerifier`（`pretty_archive.cpp:130-290,378-436`、`content_factory.cpp:329-470`）；`17-project-alice`：DataContainer schema + FIF + 可选 LLVM JIT 对照解释器（`fif.hpp:13-22`、`demographics.cpp:2441-2456`）；`13-widelands`：内容 Lua / 行为 C++ `Action` / 任务栈分离，热点不进 VM（`bob.h:77-211`）；`31` 启发：插件系统先立"资产注册表 + 稳定字符串 ID + 事件枢纽"；`w06-modloader-wiki`：Listener/Handler 单注入点多处理器。 |
| **初步适用边界** | 自研（Unity/C#）：首版 = 强类型 schema 原型（数据）+ 加载期校验 + 少量角色/事件钩子；脚本 VM（Lua）放低频逻辑与内容扩展，热点留 C#（`13` 反例 `11`）。反射 API 仅适合闭源宿主移植，不做长期契约（`31` 自述）。`11` 的 `Parameter.ToJson` 只写首键（`Parameter.cs:242-255`）与 `04` 的 DLL 固定地址 `VirtualAlloc(0x8000000000,...)`（`libsote/libsote.lua:125-185`）是两条不要照抄的实锤。 |
| **建议裁决专题** | T13 data-driven-modding-reverse；联动 T12、T20 |
| **置信度** | 高 |

### G10 宏观模拟抽象层级：个体代理 vs 格级聚合 vs 混合 LOD/离屏

| 字段 | 内容 |
|---|---|
| **议题** | 文明/人口层用"每个个体一个对象"还是"每格/每省一个统计量"？ |
| **正方（个体/聚合高保真）** | `01-ashfolk`：最多 10 个部落 × 个体成员 Job 状态机（SUMMARY 一句话定位；640×640 网格，成员为普通对象实体）；`08-dwarfcorp`：矮人个体需求/工资/想法；`06-rim-rs`：pawn 个体；`19-citybound`：家庭/出行/车辆个体（但值数组聚合）；`13-widelands`：工人/士兵个体；`09-goblin-camp`：NPC 个体 + 岗位。 |
| **反方（格级聚合/月步进）** | `03-worlds`：`CellGroup` 每格人口群 + `ExactPopulation` 闭式几何增长/指数衰减（`TerrainCell.cs:390-451`、`CellGroup.cs:2393-2476`），无个体对象；`02-gaia-maker`：每格动物存量 n∈0..1（Logistic + 5×5 拥挤核 + 梯形适宜度）+ 6 时代文明引擎（`animal.rs:44-260`、`civ_energy.rs:114-303`）；`27-neighborly`：单聚落月度步进、无坐标无日程、非活跃实体仅 `deactivate`（`dt` 无）；`25-fantasy-map-generator`：无实时模拟，一日冻结经济 + 战斗模拟；`17-project-alice`：POP 量化字段（`demographics.hpp:15-59`）；`04-songs-of-foss`：省份承载量 + 月度弛豫。 |
| **中间派/折中** | `16-veloren`：rtsim 离屏表 + 在场 ECS 提升/降级（`server/src/rtsim/tick.rs:653-670`、`src/lib.rs:979-1042`）；`18-cataclysm-dda`：离屏怪物代理 + 进入气泡才物化（`horde_entity.h:18-45`、`overmap.cpp:1559-1658`）+ 三层空间切片；`12-mindustry`：宏观回合 + 微观实时；`36-df-structures`：`entity_population` 4 向量 + `unit_chunk` 分块换出；`27-neighborly` 启示：双层 LOD（离屏月步进 + 近场高保真）；`06-rim-rs`：视野内 1–5 tick/视野外 15 tick（`camera.rs:30-42,72-89`）；`34-worldbox-multiplayer`：Follower 被动模拟子集。 |
| **初步适用边界** | 以"玩家能否看到该个体"划分：可见 = 个体模拟；不可见 = 格级聚合/统计/离屏表（`16`/`18`/`03`）；中间用 LOD 分频。`02` 自述 128×64 网格可先拿 80% 叙事密度再加个体；纯个体（`19`）在百万级成本不可控。 |
| **建议裁决专题** | T05 simulation-loop-scheduling；联动 T08、T04 |
| **置信度** | 高 |

### G11 LLM 在世界模拟中的定位：提案/叙事层 vs 确定性规则裁决；LLM 是否直接写状态

| 字段 | 内容 |
|---|---|
| **议题** | LLM 是"直接生成/替换世界状态"，还是只做"从合法选项中提案 + 事后叙事"？ |
| **正方（LLM 直接写状态 / 纯提示驱动）** | `30-worldbox-llm`：后端拼"当前世界状态 JSON + 神谕"交 LLM，LLM 输出新两层数值 JSON 作为下一状态，双端 `sanitizeState` 规范化（`server.js:12-26,228-272,286-390`），无规则引擎；`29-phos` 部分状态由 LLM 裁定（但解析层+引擎层双 clamp，`ai_service.py:622-701`、`game_engine.py:212-318`）。 |
| **反方（规则裁决、LLM 只提案）** | `28-cultivation-world-sim`：每个空闲角色每轮一次 prompt 返回动作与参数，先 `can_possibly_start()` 剔除 + `param_options` ≤20 + `commit_next_plan` 再 `can_start` 校验，"LLM 只做从合法选项中选和事后写故事"（`ai.py:50-120`、`actions.py:22-58`、`param_options.py:12-40`、`action_mixin.py:74-124`）；`33-zhulu-rebuild`：LLM 史官异步、可熔断、结果必落档、本地模板兜底（`LlmEmperorService.cs:70-260`、`LlmPromptBuilder.cs:22-124`）；`30-worldbox-llm` 自身局限即反方论据：无持久化/刷新归零、无超时/`max_tokens`/鉴权、`sanitizeState` 双份漂移（`server.js:257` vs `index.html:576`）。 |
| **中间派/折中** | `29-phos`：LLM 出结构化增量 + `_parse_action_json` clamp + `apply_action_result_to_session` 再 clamp + 失败静默归零 + `PendingConsequence` 延迟队列（`game_engine.py:745-771`）+ `nation_brief/dynamic_brief` 记忆前缀（`ai_service.py:48-64,924-957`）；`30-worldbox-llm` 亮点：双 System 消息内容/格式隔离 + 钳制→继承旧值→0（`server.js:202-219,333-344`）；`28` 的 `RunConfig.test_mode` 确定性 fallback 整局可跑（`client.py:281-496`、`test_mode_fallbacks.py:35-77`）；`28` 的"世界观文本 → 分块重写"把叙事自由度限制在展示层（`world_lore_rewrite/runner.py:31-148`、`validation.py:73-115`）。 |
| **初步适用边界** | 规则层必须确定性、可测试、可回放；LLM 用在三类低频高价值点：决策提案（从候选集选）、事件叙事扩写、开局设定重写；高频路人不调 LLM（`28` 背景板 NPC：`background_npc/service.py:30-99`）。成本治理内置网关（信号量/重试/超时/fallback），LLM IO 不持世界锁（`28` `runtime_capabilities.py:50-79`、`roleplay_service.py:293-413,644-712`）。`29` 的教训：规则写了但无写入入口（战争 `at_war_with` 无入口，`game_engine.py:852-856`）等于没做；`30` 的"全量替换状态"应改为 prev 键并集合并 + delta 钳制。 |
| **建议裁决专题** | T17 llm-agent-world-sim；联动 T16、T06 |
| **置信度** | 高 |

### G12 存档策略：种子+差分+指纹 vs 全量快照+版本迁移 vs "不做迁移"

| 字段 | 内容 |
|---|---|
| **议题** | 存档是"只存种子和差值"还是"全量权威状态 + 版本迁移链"？ |
| **正方（种子+差分）** | `01-ashfolk`：种子 + 相对生成结果的稀疏差异 + 32 位 `generationFingerprint` 不一致弹 `LandChangedDialog`（`world-state.ts:150-331`、`generation-fingerprint.ts:45-111`、`land-changed-dialog.tsx:35-59`）；`14-space-station-14`：地图只写与原型差异字段 + `migration.yml` 迁旧 ID（`EntitySerializer.cs:43,102`、`EntityPrototype.cs:145,255`）；`19-citybound`：`KnownState` 增量（`cb_planning/src/lib.rs:146-228`）；`02-gaia-maker`：仅 `Planet` 进档、`Sim` 读档重建（`saveload.rs:57-189`）；`34-worldbox-multiplayer`：字段级 patch + 30 秒对账（`MirrorManager.cs:2310-2448,2453-2517`）；`05-stella-dei`：seed + 网格参数重建几何、只存动态数组（`play.zig:1073-1137`）。 |
| **反方（全量权威状态 + 显式迁移链）** | `33-zhulu-rebuild`：全量快照 v5 + 25 个分区注册表 + `world_id` 防串档 + `.tmp`+`File.Replace` + 3 代备份（`ZhuluSaveSchema.cs:25-132`、`ZhuluSaveCore.cs:55-242,271-369,407-444`）；`09-goblin-camp`：Boost 二进制 + 魔术字 `0x47434d50` + 版本 `0x01` + `BOOST_CLASS_VERSION` + 读档重连（`Serialization.cpp:45-97,148-262`）；`18-cataclysm-dda`：版本号 + 有限旧版读取分支 + 数据编号迁移表 + 旧档金样测试（`savegame.cpp:84-160`）；`12-mindustry`：revision JSON 字段级迁移构建期自动产物（`EntityIO.java:47-123`）；`16-veloren`：rtsim `CURRENT_VERSION=11`（但升级即清空全部 NPC/关系，`rtsim/src/data/mod.rs:37`）；`06-rim-rs`：`SAVE_VERSION=1` 无迁移代码（`sim/save.rs:40-124`，反例）；`01-ashfolk` 自己明说 No per-version save migrations（`docs/plan.md:685-694`）。 |
| **中间派/折中** | `20-powder-toy`：全量 `Snapshot`（含 RNG 状态与 `frameCount`）+ `SnapshotDelta` 连续差异段撤销 + OPS1 版本化头（`SnapshotDelta.cpp:5-75,182-293`、`GameSave.cpp:466-606,2732-2777`）；`07-keeperrl`：`save_version=8104` + 内容 schema 版本窗口；`03-worlds`：`Synchronize/FinalizeLoad` + 瞬态事件重建（`World.cs:618-723,2350-2514`）；`08-dwarfcorp`：区块存 5 字节数组 + ID→名映射表按名重映射（`ChunkFile.cs:17-97`）；`36-df-structures`：`write_file/read_file(loadversion)` + CI 尺寸 diff。 |
| **初步适用边界** | 种子+差分体积小、适合大世界地形，但**必须**自带生成指纹守卫与玩家知情 UI（`01` 已证明改一次河道算法就坏旧档），且要存 RNG 状态（`04`/`21` 反面教材）；全量快照权威源适合复杂 Mod 状态（`33`）。自研默认：全量分区快照 + 版本迁移 + 内容/生成指纹 + 原子写多代备份；地形层可单独用种子+差分压缩。 |
| **建议裁决专题** | T12 save-determinism-replay；联动 T04、T13 |
| **置信度** | 高 |

### G13 渲染与模拟解耦 / 表现层：模拟内嵌渲染 vs 引擎无关核心 + 只读投影 vs 语义下行本地生成

| 字段 | 内容 |
|---|---|
| **议题** | 模拟核心是否依赖渲染/引擎节点？表现层传状态还是传语义？ |
| **正方（引擎无关核心 + 只读投影）** | `06-rim-rs`：`rimworld_sim` 不依赖 Bevy（`crates/rimworld_sim/Cargo.toml:9-14`），前端只经 `apply/tick/save/load`，渲染只读 `visual_position()`（`sim.rs:654,729`、`pawn.rs:171-184`、`app/view.rs:141-152`）；`23-thrive`：纯模拟 ECS + 表现投影，Godot 节点不承载玩法状态（`WorldSimulation.cs:36,183-233,340-356`、`doc/architecture.md:108-120`、`MicrobeVisualOnlySimulation.cs:12-14`）；`02-gaia-maker`：Bevy 只做壳/渲染/UI；`01-ashfolk`：Worker 内模拟 + 主线程 `WorldMirror` 镜像 + 增量帧（`simulation-worker-api.ts:20-25`、`world-mirror.ts:114`、`frame-builder.ts:28-125`）；`20-powder-toy`：渲染线程基于只读 `RenderableSimulation` 副本（`SimulationData.h:136-143`）。 |
| **反方（模拟内嵌渲染/引擎节点）** | `05-stella-dei`：模拟代码内嵌 GL 调用导致无法无头运行；分块并行无同步；`w02-stella-dei-itch` 同（`planet.zig:468-470`、`life.zig:73`）；`23-thrive` 明确被否方案 `notes/rejected/...godot-scene-tree-as-gameplay-simulation.md`；`08-dwarfcorp`：后台线程直接创建/销毁 GPU 网格仅靠 `PrimitiveMutex`（`ChunkManager.cs:178`、`VoxelChunk.cs:105-127`，反例）；`10-project-porcupine`：每瓦片一个 GameObject（`TileSpriteController.cs:42-61`，反例）；`09-goblin-camp`：模拟与 SDL/GL 混在旧 OOP 中。 |
| **中间派/折中** | `19-citybound`：服务端权威 + 语义下行（`Lot+BuildingStyle` 由客户端共享规则树现场生成几何）+ `KnownState` 增量（`cb_browser_ui/src/lib.rs:66-160`、`land_use/buildings/architecture/language.rs:13-78`）；`14-space-station-14`：服务端只发 `Appearance` 键值 + 客户端 `VisualizerSystem<T>`（w05 page-47）；`12-mindustry`：`@SyncField` 生成 `_TARGET_/_LAST_` 与 `interpolate()` + 30×30 分块渲染缓存（`EntityIO.java:131-231`、`FloorRenderer.java:35-58`）；`24-alien`：CUDA-Vulkan 外部内存零拷贝特例（`CudaGeometryBuffers.cu:45-73`、`VulkanContext.cpp:36-40,847`）；`04-songs-of-foss`：CPU 写 `tile.real_r/g/b` 颜色缓存 + GPU 图集采样（`planet-shader.lua:48-184`、`game.lua:2332-2694`）。 |
| **初步适用边界** | 自研硬规则：模拟核心必须可无头运行、可单测、可回放；表现层只在模拟完成的快照/事件上工作。对上帝模拟（模拟发事件少、表现复杂）推荐"语义下行 + 本地程序化"（`19`/`12`）或至少"帧增量 + 镜像"（`01`）；不要把模拟代码写成 Godot/Unity Node/GameObject 树（`23` 被否方案）。 |
| **建议裁决专题** | T19 rendering-ui-god-tools；联动 T04、T11 |
| **置信度** | 高 |

### G14 降频/预算策略：统一"每 tick 全量更新" vs 领域时间片预算 + 活跃集 + 跨帧状态机

| 字段 | 内容 |
|---|---|
| **议题** | 重系统（大气、寻路、人口、AI）是每刻全量算，还是慢频 + 毫秒预算 + 活跃集合 + 可续状态机？ |
| **正方（每 tick 全量/固定顺序）** | `06-rim-rs`：`Sim::tick` 顺序写死（`sim.rs:729-882`），但在实体内做哈希错峰 60/150/200/250/600 周期（`sim.rs:1356-1460`）；`10-project-porcupine`/`11-porcupine-fork`：`TimeManager` 5 相位事件 + 定频 tick + 10 桶慢速更新（`TimeManager.cs:175-250`）；`09-goblin-camp`：`UPDATES_PER_SECOND=25`、水 1/50 抽样、NPC 思考 5Hz（`GCamp.hpp:18`、`Game.cpp:1079-1347`）；`01-ashfolk`：每系统全图扫描被作者自述痛批但已改为活跃集（`docs/plan.md:48-79`）。 |
| **反方（预算+活跃+跨帧）** | `14-space-station-14`：大气 15 TPS + 3ms/帧预算，每 30 瓦片检查耗时，超时保存游标下帧续跑（`AtmosphereSystem.Processing.cs:620,682,700`、`CCVars.Atmos.cs:123,129`）+ 爆炸/寻路/HTN 同治理（`ExplosionSystem.Processing.cs:77`、`PathfindingSystem.cs:71,78`、`HTNSystem.cs:26`）；`12-mindustry`：寻路流场 12ms 后台预算（`Pathfinder.java:82,284-355`）；`03-worlds`：每帧 0.02s 预算（`GuiManagerScript.cs:24,685-747`）；`04-songs-of-foss`：每帧 1/30 秒、单帧最多 1/120（`game.lua:421-491`）+ 经度错峰槽（`world.lua:137-148`）；`33-zhulu-rebuild`：每帧 4ms + 8 国双停止（`ZhuluYearDriverPatch.cs:19-149`）；`16-veloren`：错峰跳帧 + 累计 dt + `par_iter_mut`（`npc_ai/mod.rs:97,111-190`）+ `SlowJobPool`（`common/src/slowjob.rs:48`）；`23-thrive`：后台每代 Auto-Evo 5–20ms/步（`AutoEvoRun.cs:72-89,587-702`）；`30-...` 无。 |
| **中间派/折中** | `07-keeperrl`：按行动时刻分桶的整数时间队列 + 整 tick 边界慢系统（`time_queue.h:35-76`、`model.cpp:143-163`）；`01-ashfolk`：地表每刻只算 32 行且时间量 ×20，段内无变化即跳过（`surface.ts:8-24`）；`18-cataclysm-dda`：活动物品按处理速度分桶轮转 + 逐层多代版本号缓存（`active_item_cache.h:53-100`、`level_cache.h:135-165`）；`13-widelands`：时间轮命令队列 65536 桶 + 延迟分裂 + 200ms 后 balance（`cmd_queue.h:28-46`、`economy.cc:127-220,1370-1390`）；`24-alien`：`tick%3/%6/%100` 分频 + CUDA Graph 缓存（`EngineConstants.h:21`、`SimulationKernelsService.cu:83-233`）。 |
| **初步适用边界** | 所有可行方案都是"不全量"：最简是分频 + 错峰（`06`/`24`）；当单系统耗时随地图线性且不可拆时，需要预算 + 跨帧状态机（`14`）；外部可干预的延迟工作收敛到时间轮命令队列（`13`）。`14` 的实行纪律：每帧预算 + 活跃集合 + 可续状态机 + 算子化配置（`CCVars.Atmos.cs:123,129`）。 |
| **建议裁决专题** | T05 simulation-loop-scheduling；联动 T11、T14 |
| **置信度** | 高 |

### G15 元胞物理更新顺序：顺序确定型（读写相邻）vs 顺序无关（LINDA 归档 / 双缓冲 / 块 CA）

| 字段 | 内容 |
|---|---|
| **议题** | 粒子/气体/温度扩散是否允许"读旧写新"且在格间顺序依赖？ |
| **正方（顺序确定型）** | `20-powder-toy`：固定顺序单线程步进 + RNG 状态入快照（`tpt-rand.cpp:10-24`、`Editing.cpp:14-86`）；`21-sandspiel`：写戳 + 奇偶交替扫描（`lib.rs:104-107,203-207,433-439`）；`01-ashfolk`：活跃集 `retain` 原地压缩 + 行位图（`cell-set.ts:1-87`）；`04-songs-of-foss`：单趟高程式汇流 `calculate-waterflow.lua:51-367`；`25-fantasy-map-generator`：规则点阵按行扫掠（grid-generator.ts）。 |
| **反方（顺序无关/对称并行）** | `14-space-station-14`：LINDA 先把空气归档到 `AirArchived` 再扩散，使结果与瓦片处理顺序无关（`TileAtmosphere.cs:154`、`AtmosphereSystem.LINDA.cs:11,117`）+ 兴奋组聚合 + Monstermos 固定上限 BFS 区域均衡（`AtmosphereSystem.Monstermos.cs:29`）；`02-gaia-maker`：读旧写新 + `swap` 双缓冲供 rayon 并行（`heat_transfer.rs:53-102`、`water.rs:74-112`）；`22-sands-of-rust`：块 CA 2×2 整体变换、块间不重叠、无写冲突（`rules.rs:14-61`、`compute.frag:124-175`）。 |
| **中间派/折中** | `05-stella-dei`：双缓冲但 `newTemperature[邻居]` 读-改-写无同步、写-写竞争非确定（`planet.zig:791,1373,1434`）；`21-sandspiel`：CPU 单线程 + GPU 流体并行（两套不同语义）；`23-thrive`：双缓冲累计器 + 属性声明式系统（`WorldSimulation.cs:183-233`）；`14-space-station-14` 启示：全地图世界必须用列式/原型迭代与脏列表；`15-ss14-docs` 启示：模拟规则（温度/传播/反应/更新顺序）要可查询、避免黑箱与顺序依赖。 |
| **初步适用边界** | 自研 CPU CA 首版用顺序确定型（`20`/`21`）换确定性；让温度/压力/风等扩散场走"读旧写新 + 双缓冲"（`02`）以并行为目的；若要求结果与并行度无关，采纳 LINDA 归档/块 CA 的"顺序无关"设计（`14`/`22`）并付内存/规则表达力代价。GPS 位置/伪随机门必须用位置哈希而非遍历序号（`03-worlds` 局部确定性 RNG 是参考）。 |
| **建议裁决专题** | T03 cellular-automata-grid-physics；联动 T11、T02 |
| **置信度** | 高 |

### G16 性能并行模型：单线程确定性优先 vs 多线程/块并行 vs GPU 卸载与异步

| 字段 | 内容 |
|---|---|
| **议题** | 何时并行、如何保住确定性？ |
| **正方（单线程确定性优先）** | `20-powder-toy`：单线程固定顺序 + FFT 引力在工作线程算、结果延迟一帧（`Fft.cpp:102-251`、`GameView.cpp:2735-2837`）；`17-project-alice`：单线程固定顺序 tick + 块内数据并行 + 按 id 块 SIMD（`system_state.cpp:4937-5570`、`demographics.cpp:2113-2137`）；`06-rim-rs`：模拟核心单线程确定性（`sim.rs`）；`03-worlds`：模拟单线程；`13-widelands`：逻辑线程 + 同步流 + 全局 `kPathfinding` 锁（`map.cc:2294`）。 |
| **反方（多线程/块并行）** | `02-gaia-maker`：`Sim` SoA 双缓冲 + rayon 并行（`sim.rs:11-76`、`heat_transfer.rs:54-101`）；`17-project-alice`：`execute_parallel_over_*` + TBB + `parallel_invoke`；`05-stella-dei`：自研线程池按点分块（`loop.zig:12-204`）；`12-mindustry`：`AsyncCore` 固定线程池 2（`PhysicsProcess`/`AvoidanceProcess`）+ 四层碰撞并行（`AsyncCore.java:12-91`、`PhysicsProcess.java:19-31,186-251`）；`24-alien`：全 GPU 内核 + CUDA Graph；`16-veloren`：`par_iter_mut` + rayon；`23-thrive`：`SimpleBarrier(2)` 时间槽 + 后台任务；`01-ashfolk`：Web Worker 模拟线程（非并行内核，隔离主线程）；`14-space-station-14`：每系统预算分帧（不是多线程模拟）。 |
| **中间派/折中** | `17-project-alice`：先串行固定顺序，再在"只读阶段→并行块→串行提交"两阶段中并行（`system_state.cpp:4957-5118`）；`13-widelands`：双线程粗锁 + 单机/主机/客户端/回放统一控制器，但自承 `kObjects` 锁过宽（`panel.cc:427-432`）；`12-mindustry`：主线程 begin→并行→end 回写（`PhysicsProcess.java:52-120`）；`24-alien`：固定步长 + 离散配置作 CUDA Graph 缓存键（`SimulationKernelsService.cuh:14-24,176-233`），GC 因主机同步不能入图（`SimulationKernelsService.cu:231`）；`01-ashfolk` 启示：Worker 隔离 + 单在途背压。 |
| **初步适用边界** | 规则：先串行确定性基线 + 双实例/黄金回放测试（`17`），再做"只读计算→私有缓冲→串行提交"的块内并行；任何需要主线程读回的动态分支（`24` GC）不要放进热路径；取舍细节见共识 C11–C14。自研 Unity/C# 首版建议：模拟主线程单线程 + 分帧预算，渲染/寻路/流场放后台预算线程（`12`），GPU 只做视觉层（`22`）。 |
| **建议裁决专题** | T11 performance-parallel-gpu；联动 T04、T05、T14 |
| **置信度** | 高 |

### G17 经济模型：市场调节/可随交易变化的动态价格 vs 生成期一次算完的冻结经济 vs 库存阈值驱动无价经济

| 字段 | 内容 |
|---|---|
| **议题** | 价格是否随玩家/事件动态变化？经济粒度是 POP/市场/生产链/库存驱动？ |
| **正方（动态市场/价格反馈）** | `17-project-alice`：每州 `market`+`local_market` 1:1，价格由截断泰勒近似的供需反馈环更新（商品速度 0.02/平滑 0.0075，`price.hpp:13-51`、`economy.cpp:5776-5787`）+ 劳动力 5 档 + `presimulate` 730 天（`economy.cpp:1051-1070`、`defines.hpp:773`）+ 劳动力/雇佣按期望利润梯度调整（`economy_production.cpp:2059+`）；`19-citybound`：家庭按需求找报价并开车采购，`deal_usefulness=Σ(delta·graveness)/duration`（`households/mod.rs:219-752`、`market/mod.rs:10-233`）；`07-keeperrl` 经济（家具/工坊）；`13-widelands` 区域经济 Request/Supply/Transfer 动态匹配（但无价格）。 |
| **反方（冻结价/无价库存驱动）** | `16-veloren`：世界生成期用 2000 步（每步 3 个月，共 500 年）算价格/劳动力/人口/站间贸易，在线路径不 tick，价格不随玩家交易变化（`world/src/sim2.rs:4`、`site/economy/context.rs:37-38`、`site/economy/mod.rs:793,899-900`）；`25-fantasy-map-generator`："一日冻结"市场经济，无随机、按轮转结算订单（`markets-generator.ts`、`docs/domain/economy.md`）；`09-goblin-camp`：最低库存自动派单，无价格（`StockManager.cpp:62-128,130-322`）；`10-project-porcupine`/`11-porcupine-fork`：`Workshop` 输入槽→时间→输出槽 + `UtilityGrid`，无市场；`12-mindustry`：配方 + 电力，无价格。 |
| **中间派/折中** | `29-phos`：经济复利、外交 `economy_delta` clamp [-0.02,0.03]（`game_engine.py:580-639`）；`02-gaia-maker`：6 能源×6 时代人均能耗（10→420 GJ），按效率降序贪心求加权效率（`civ_energy.rs:114-303`）；`13-widelands`：优先级公式 `weighting×max(1,等待)×max(1,30000-cost)` + 拥堵惩罚 + 18s 黑名单（`request.cc:282-350`、`flag.cc:282-320,443-479`）；`16-veloren` 自承在线经济未接事件（`world/src/lib.rs:169-171` 空 tick）；`25` 启示：`pack.deals` 记录交易。 |
| **初步适用边界** | 叙事向上帝模拟（WorldBox-like）无需逐商品一般均衡：先用"库存阈值 + 生产链"（`09`/`13`）或"冻结价/区域价格缓存"（`16`/`25`）就能撑起贸易；当玩家干预要求"囤货涨价"再上动态价格平滑反馈（`17`：供需比→小幅价格调整 + 置信度；月更交错摊日）。自研若做动态价，从单商品单区域练手，避免 `17` 的 6913 行 `economy.cpp` 级复杂度。 |
| **建议裁决专题** | T09 economy-trade-production；联动 T08、T12 |
| **置信度** | 高 |

### G18 生态演化：Auto-Evo 代际适应度算法 vs 开放式能量竞争（无适应度）vs 植被功能型/群系弛豫

| 字段 | 内容 |
|---|---|
| **议题** | 物种演化用"显式适应度 + 生态位树 + 定向突变"，还是"无适应度的能量+空间竞争"，还是静态表？ |
| **正方（Auto-Evo 适应度/生态位）** | `23-thrive`：Miche 生态位树权重 10/3/2/0.4/0.03、插入 `Score<=0` 剪枝 + `WeightedComparedScores`（`GenerateMiche.cs:43-73`、`AutoEvoGlobalCache.cs:48-109`、`Miche.cs:213-309`、`SelectionPressure.cs:50-73`）、评分多因子乘积（`CompoundCloudPressure.cs:103-179`）、能量守恒式人口 `newPop=energy/(静止+运动×活动度)`（`MichePopulation.cs:289-447`）、突变每代约 20 候选剪枝（`ModifyExistingSpecies.cs:30,361-400`）、`AutoEvoRun` `GatheringInfo→Stepping→Ended` 后台任务 5–20ms/步、并发 ≤1000 步（`AutoEvoRun.cs:72-89,587-702`）、双账本 `gameplayPopulations`+`ExternalEffects`（`Patch.cs:431-460`、`AutoEvoRun.cs:336-379`）。 |
| **反方（无适应度开放式演化）** | `24-alien`：无适应度函数、靠能量与空间竞争开放式演化；基因组图 `Genome→Gene→Node`、8 种形状 `ShapeGenerator`、构造器逐细胞造身体、`GeneGraphProcessor` 可达/去环、十余类突变 + 元突变、累计变异 >0.25 开新 `lineageId`、12×16 神经网络 int8 权重（`Genome.cuh:312-496`、`ConstructorProcessor.cuh:121-428,525-665`、`GeneGraphProcessor.cuh:34-530`、`MutationProcessor.cuh:111-203,2430-2599`、`NeuronProcessor.cuh:143-259`）；局限：随机不可复现、无适应度导致难平衡。 |
| **中间派/折中** | `01-ashfolk`：顶极群落 `climaxOf` 哈希 + 72 天上限（几乎零内存）+ 火后残冠/种子库约束（`succession.ts:31,72,185-193`）；`04-songs-of-foss`：植被功能型 + 月度弛豫 `v+=(ideal-v)*0.005` + 饮食广度模型 NPP（`plant-simulation.lua:38-500`、`diet-breadth-model.lua:65-392`）；`02-gaia-maker`：81 群系迟滞相变（阈值+优先级+平均转移时间）+ Logistic 动物（`biome.rs:194-265`、`animal.rs:44-260`）；`26-worldengine`：静态 Holdridge 39 群系（无演化）；`05-stella-dei`：植被扩散 + 全局 CO2/O2 闭环（`planet.zig:1402-1452`）；`23-thrive` 自身局限：Auto-Evo 非确定（`CalculatePopulation` 仍 `new XoShiRo256starstar()`，`AutoEvoRun.cs:57-60`、`CalculatePopulation.cs:67-69`）。 |
| **初步适用边界** | 自研上帝模拟：生态首版 = 群系表 + 植被演替（`01`/`04`/`02`），物种演化需求出现时用 `23` 的"环境产能→硬约束→资源/天敌竞争→人口=能量/成本→灭绝阈值"离线代际评估 + 定向小预算突变；不做 `24` 级 GPU 神经网络演化（目标不同、成本与不可复现是坑）；Auto-Evo 默认不保证确定性，若需回放要显式种子并改造。 |
| **建议裁决专题** | T10 evolution-artificial-life；联动 T02 ecology-biomes |
| **置信度** | 高 |

### G19 社会/叙事模拟：关系图 + 事件史 + Story Sifting（自建）vs 全局事件集合（DF 式）vs 无持久历史

| 字段 | 内容 |
|---|---|
| **议题** | 涌现叙事的数据底座如何建？是否需要 Story Sifting？ |
| **正方（关系图 + 人生事件 + 事件史 + SQL 导出）** | `27-neighborly`：`LifeEvent` 三件套 + 带否决算术平均 + ≥0.5 加权抽签（`systems.py:782-835`、`life_event.py:223-348`）、有向关系实体 + 可逆特质 + 数据化社会规则（`relationship.py:20-328`、`traits.py:87-107,148-202`、`effects.py:27-249`）、事件先写 `PersonalEventHistory`+`GlobalEventHistory` 再 `execute()`（`life_event.py:320-331,351-473`）、`to_json()`+`create_sql_db()`（`simulation.py:516-546`、`data_analysis.py:128-170,558-634`）；但**没有 Story Sifting 模块**（SUMMARY 五大精华 3）。 |
| **反方（无持久历史 / 单纯文本叙事）** | `03-worlds`：语言只生成一次整格传播，事件消息 10 秒淡出且不入档（`EventMessagePanelScript.cs:15-47`、`World.cs:2272-2285`），"历史事实必须持久化"（SUMMARY 启示 4）；`30-worldbox-llm`：无持久历史、刷新归 `INITIAL_STATE`、仅最后一条响应（`index.html:395,648,661-664,830-834`）；`29-phos`：数据质量 1544 关系 714 不对称 + 38 悬空（SUMMARY 局限）；`28-cultivation-world-sim`：事件 finalize 才入库 + 传播仅 1 跳 + 无种子/回放。 |
| **中间派/折中** | `36-df-structures`：`history_event` 134 类子事件 + `world_history` 多个 `hf_*` 角色索引 + `history_event_collection` 战争/战斗/演出集合（`df.history_event.xml:153-292`、`df.history.xml:233-312`、`df.history_collection.xml:28-286`）；`25-fantasy-map-generator`：`pack.events` 五类事件二分插入 + `followRelations/remapStates/repair`（`events.ts:248-427`）；`28-cultivation-world-sim`：SQLite 四表 + 观察者视角重写 + `StoryEventService` 概率扩写（`event_storage.py:91-150,178-263`、`story_event_service.py:16-152`、`event_renderer.py:10-42`）；`33-zhulu-rebuild`：断代史/评语进快照（`LlmCommentStore.cs:25-44`）；`29-phos`：`PendingConsequence` + `dynamic_brief` 记忆压缩（`game_engine.py:745-771`、`ai_service.py:924-957`）；`37-procgen-links`：Story Sifting 检索命中 0（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）。 |
| **初步适用边界** | 自研要涌现叙事，地基 = 稳定 ID + append-only 事件表（ID/时间/角色绑定/单句文本/因果 `parent_event_id`）+ 观察者投影（`28`）+ 事件模式 DSL（角色约束/时间窗/事件序列/因果链）+ 重要性评分（稀有度/中心度/后果/波及数）+ 模板/LLM 叙事保留事件 ID 引用——全部要自建，42 份材料中无现成 Story Sifting 实现。`27` 的纯概率阈值缺冷却/互斥（`GetDivorced`/`BreakUp` 恒 ≥0.5，`plugins/default_events.py:408-417,619-629,696-706`）是反例。 |
| **建议裁决专题** | T16 social-simulation-narrative；联动 T17、T08 |
| **置信度** | 高（Story Sifting 部分为中，因所有材料均无实现，属空白） |

### G20 数字/关键状态承载处：存档即权威快照 vs 宿主 `custom_data` / 旁路文件 vs 仅内存

| 字段 | 内容 |
|---|---|
| **议题** | 复杂 Mod/插件状态放哪：自有快照、宿主 `custom_data`、旁路文件，还是不入档？ |
| **正方（自有快照为权威）** | `33-zhulu-rebuild`：全量快照 v5 + 25 分区注册表 + `world_id` 双写 `MapStats.custom_data` 防串档 + 原子写/3 代备份 + gzip 魔数 + v<5 硬切（`ZhuluSaveSchema.cs:25-132`、`ZhuluSaveCore.cs:55-242,271-369,407-444`）；"不要把宿主 `custom_data` 当复杂状态权威源"（`ZhuluSnapshot.cs:13-16`、`ZhuluSaveCore.cs:10-14`）；`31-neomodloader`：`SerializedCustomData{ModId,DataVersion,Data}` 嵌入 `BaseSystemData.custom_data_string`（`DataExtension.cs:18-103`）；`27-neighborly`：`to_json()` 全量导出但**不读档**（SUMMARY 避坑 4）。 |
| **反方（宿主容器/旁路/只读内存）** | `35-dfhack`：存档时另写 `save/current/dfhack-*.dat` JSON + `WORLD_ENTITY_ID=-30000` 与 `-101` 起负数伪 ID 借位（`Persistence.cpp:57,202`、`Persistence.h:194`），无版本字段；`11-porcupine-fork`：`World.cs:350-404` 全状态含静态原型（PrototypeManager 的 `isInitialized` 守卫导致重返 `_World` 不刷新，`PrototypeManager.cs:137-142`）；`10-project-porcupine`：`Parameter.ToJson` 首键即返回（`Parameter.cs:242-255`）、`Character.ToJSon` stats 写进 needs 读档不恢复（`Character.cs:371-408`、`CharacterManager.cs:119-160`）；`30-worldbox-llm`：无持久化；`01-ashfolk`：种子+差分。 |
| **中间派/折中** | `02-gaia-maker`：仅 `Planet` 进档（rmp+自描述头+zstd/gzip）、`SaveState` 目录化多存档 + 保留数（`saveload.rs:57-189,284-315`）；`12-mindustry`：分区段存档 + 长度校验 + 备份回退 + `content header` 写名字重映射（`SaveIO.java:39-52`、`SaveVersion.java:64-88,627-676`）；`03-worlds`：`Synchronize/FinalizeLoad` 契约 + 瞬态事件重建（`World.cs:618-723,2350-2514`）；`08-dwarfcorp`：区块存 5 字节 + ID→名映射按名重映射（`ChunkFile.cs:17-97`）；`35-dfhack` 教训：旁路数据带 schema 版本与迁移函数。 |
| **初步适用边界** | 权威在自有快照/分区（`33`/`12`/`02`）；宿主 `custom_data` 只作指针/元数据（`33` 用 `world_id` 校验）；旁路文件（`35`）在不能改存档格式时可用但必须有版本；任何"存对象图/字符串参数树"都要防 `11`/`10` 的序列化实锤。 |
| **建议裁决专题** | T12 save-determinism-replay；联动 T13 data-driven-modding-reverse |
| **置信度** | 高 |

### G21 数据驱动的"校验与加载"：严格门禁+构建期 lint vs 宽松默认+容错（缺失字段补默认）

| 字段 | 内容 |
|---|---|
| **议题** | 数据定义加载该严格报错还是宽松容错？ |
| **正方（严格校验/lint）** | `14-space-station-14`：`Content.YAMLLinter` 起真实 server/client 校验全部原型 + 310 个集成测试（`Content.YAMLLinter/Program.cs:81`、`build-test-debug.yml:53-61`）；`18-cataclysm-dda`：启动期报告未读字段并做一致性检查（`flexbuffer_json.cpp:249-285`、`init.cpp:955`）；`36-df-structures`：CI 类型尺寸 PR diff（`check-type-sizes.yml`、`tools/compare-sizes.py`）；`27-neighborly`：Pydantic 校验 + 加载错误附原始 JSON（`libraries.py:107-117`、`definition_compiler.py:26-118`）；`07-keeperrl`：`KeyVerifier` + `PrettyInputArchive` + `check_serial.sh`（但只比字段名集合，不能防顺序/条件漂移，SUMMARY 避坑 3）；`33-zhulu-rebuild`：`ModifierPipelineEquivalenceTests`、`PatchRegistryTests`、`SchemaV5Tests`、`InteropContractTests`（SUMMARY 五大精华 5）；`25-fantasy-map-generator`：Vitest 245 文件 + `auto-update.ts` 版本分诊。 |
| **反方（宽松默认/静默忽略）** | `02-gaia-maker`：RON 存在 `SimParams` 无对应字段的冗余项被 serde 静默忽略（`sim.rs:97`、`biome.rs:196`、`map_generator.rs:21`）+ CI 跑 `cargo test` 但源码 0 测试（`.github/workflows/ci.yml:23-25`）；`06-rim-rs`：`serde(default)` 不是迁移（`sim/save.rs:92-124`）+ 308 处 `COMPATIBILITY TODO`；`10-project-porcupine`：原型失败仍注册 + `ModsManager.cs:127` 文件名拼写错 + 需求驱动死分支；`11-porcupine-fork`：`Random.Range(0, Count-1)` 多处（`TradeController.cs:51,144`）；`26-worldengine`：`is_applicable()` 从未调用、`"bare rock"` 无注册类（`simulations/biome.py:111`）；`32-worldbox-mcp`：`GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`。 |
| **中间派/折中** | `w01-gleba-itch`：define 世界定义文件带 schema 容错：旧版缺失字段用默认值补全（`page-8.txt:28,36`）；`23-thrive`：JSON 数据注册表 + 双测试栈（xUnit 22 文件 + gdUnit4 44 文件，`doc/testing.md:12-21`）；`04-songs-of-foss`：RAWS 注册表加载顺序即优先级（`raws.lua:5-69`），无 CI；`12-mindustry`：`@Remote` 注解校验代码与业务方法同址（`Build.java:70-160,183-273`）；`22-sands-of-rust`：CPU 参考实现 + 5 单测（但漂移）。 |
| **初步适用边界** | 自研：内容加载期强校验（字段/枚举/引用完整性）+ 未读字段报告 + 构建期/CI lint + 版本化迁移（`14`/`18`/`36` 证据）；对"玩家手写 Mod"给出的 `define` 可宽松补默认但必须告警（`w01`）；`02` 的静默忽略与 `10` 的"失败仍注册"列为禁抄。 |
| **建议裁决专题** | T13 data-driven-modding-reverse；联动 T20 engineering-pitfalls-community、T12 |
| **置信度** | 高 |

### G22 工程治理/测试文化：重型 CI + 机器门禁 + 无头回归 vs 只读静态/手测/原型优先

| 字段 | 内容 |
|---|---|
| **议题** | 小团队/原型期是否值得投入无头测试、数据 lint、确定性对拍等工程设施？ |
| **正方（重型工程文化）** | `14-space-station-14`：20+ CI、310 集成测试、YAML Linter、`[AutoGenerateComponentState]` 778 文件、`CONTRIBUTING` 2025-12 更新（SUMMARY 成熟度）；`13-widelands`：13 个 CI workflow + `regression_test.py` 无头跑 `test/maps` + 随机 homedir + 存档-重启读档循环 + 周期确定性哈希（`regression_test.py:169-378`）；`17-project-alice`：592 行确定性测试矩阵 + 双实例逐 tick checksum + 1826 天存读等价 + `--headless --years N --dump DIR`（`tests/determinism_tests.cpp:95-119,240-405`、`headless_run.hpp:62-116`）；`23-thrive`：xUnit 22 + gdUnit4 44 文件 + 游戏内基准 `MicrobeBenchmark.cs:19-44`；`24-alien`：659 测试 + GPU 套件约 150s；`33-zhulu-rebuild`：零 NuGet 控制台测试运行器 41 套件（`Tests/TestRunner.cs:38-90`）；`18-cataclysm-dda`：Catch2 + 数据一致性门禁；`25-fantasy-map-generator`：245 测试文件 + Playwright。 |
| **反方（原型优先 / 无测试）** | `02-gaia-maker`：CI 跑 `cargo test` 但源码 0 测试、无提交历史、`todo!()` 两处（`resources.rs:48`、`help.rs:229`）；`05-stella-dei`：107 处 TODO、无测试；`04-songs-of-foss`：无 CI，仅 1 个单格水文黄金值；`07-keeperrl`：`check_serial.sh` 只比字段名集合、`testTimeQueue` 被注释（`test.cpp:59-82`）；`09-goblin-camp`：唯一单测只测 `Coordinate`；`19-citybound`：无测试 + 多处 `unreachable!()`；`30-worldbox-llm`：只有后端 52 单测、无双端一致性；`21-sandspiel`：测试仅 `1+1=2` 占位（`crate/tests/web.rs:11-13`）；`22-sands-of-rust`：CPU/GPU 两份实现漂移。 |
| **中间派/折中** | `01-ashfolk`：Vitest+Playwright（370 测试文件、2089 个 it）+ zod 边界校验 + `biome.jsonc` `noRestrictedImports` 强制分层（`biome.jsonc:44-104`）；`10-project-porcupine`：17 个 NUnit 测试文件但 5 个核心缺陷实锤（`Parameter.ToJson`、`Character.ToJSon` 等）；`08-dwarfcorp`：面宽但 207 TODO；`11-porcupine-fork`：22 个单测文件但 67 TODO/22 FIXME/3 HACK；`29-phos`：无测试无 CI；`12-mindustry`：PR/push/deploy 流水线；`27-neighborly`：1020 行 tests。 |
| **初步适用边界** | 面越宽、玩家可 Mod、要联机，工程设施收益越高（`14`/`13`/`17`）；原型/实验不必全套，但自研《新世界盒》建议：从 P0 就有"固定种子 + 命令日志 + 周期哈希"回放测试、无头模式、数据 lint、双端契约测试（`33` 的 PatchRegistry 式"每个补丁必须登记"）；`10`/`11` 是"有测试文件但核心缺陷仍在"的教训：测试要盯关键契约而非数量。 |
| **建议裁决专题** | T20 engineering-pitfalls-community；联动 T12、T13 |
| **置信度** | 高 |

---

## 二、高置信共识清单（28 条）

> 多条项目在 SUMMARY/ESSENCE 中独立得出同一做法，且在 3 个以上不相关项目出现。

| 编号 | 共识 / 最佳实践 | 代表性项目（project_id） | 锚点/证据（取 1–2 个代表） | 关联专题 |
|---|---|---|---|---|
| C01 | 模拟与渲染分离：核心可无头/无引擎运行，表现层只读投影 | 23-thrive、06-rim-rs、02-gaia-maker、01-ashfolk、20-powder-toy、14-space-station-14 | `06` `crates/rimworld_sim/Cargo.toml:9-14`；`23` `WorldSimulation.cs:36,183-233` | T04、T19 |
| C02 | 固定步长 + 倍速 = 每帧多跑 tick，不改 dt | 06-rim-rs、23-thrive、14-space-station-14、20-powder-toy、17-project-alice | `06` `app/main.rs:116,235-241`；`14` `GameLoop.cs:140` | T05 |
| C03 | 双时钟：世界钟与墙钟分离，表现插值用可变 dt | 01-ashfolk、23-thrive、w02-stella-dei-itch、03-worlds | `01` `simulation-worker-api.ts:20-25`、`simulation.ts:45-46,578-659` | T05 |
| C04 | 所有外部输入走命令对象/命令队列，经校验后由模拟执行 | 06-rim-rs、17-project-alice、13-widelands、01-ashfolk、02-gaia-maker、12-mindustry | `06` `sim.rs:654`；`17` `commands_containers.hpp:10-178` | T05、T14 |
| C05 | 世界生成是分阶段管线，每阶段固定顺序/可单独重跑 | 04-songs-of-foss、26-worldengine、25-fantasy-map-generator、03-worlds、01-ashfolk、02-gaia-maker | `04` `world-generator.lua:171-227`；`25` `generation-pipeline.ts:38-85` | T01、T18 |
| C06 | 每阶段冻结子种子 / 按位置与用途派生稳定随机 | 26-worldengine、03-worlds、17-project-alice、33-zhulu-rebuild、01-ashfolk、04-songs-of-foss | `26` `generation.py:218-233`；`03` `TerrainCell.cs:960-991`、`RngOffsets.cs:1-48` | T01、T12 |
| C07 | 群系/等级用数据表（有序范围表 / Holdridge 表 / 温度×降水矩阵），加载顺序即优先级 | 04-songs-of-foss、26-worldengine、25-fantasy-map-generator、02-gaia-maker、01-ashfolk | `04` `biomes-loader.lua:429-472`；`26` `simulations/biome.py:10-116` | T02、T18 |
| C08 | 偏微分场/温度/水扩散用读旧写新 + 双缓冲（`swap`） | 02-gaia-maker、05-stella-dei、w02-stella-dei-itch、14-space-station-14、24-alien | `02` `heat_transfer.rs:53-102`、`water.rs:74-112`；`05` `planet.zig:1454-1528` | T03、T11 |
| C09 | 长尾/噪声/环境更新用粗格/分层场摊成本：双网格（像素+粗格） | 20-powder-toy、21-sandspiel、24-alien、04-songs-of-foss、02-gaia-maker | `20` `SimulationConfig.h:10-41`；`04` `utils.lua:124-196` | T03、T11 |
| C10 | 按事件分桶/时间轮/有序定时器调度延迟工作，代替扫描 | 13-widelands、07-keeperrl、19-citybound、11-porcupine-fork、18-cataclysm-dda、12-mindustry | `13` `cmd_queue.h:28-46`、`cmd_queue.cc:73-129`；`07` `time_queue.h:35-76` | T05、T15 |
| C11 | 慢系统/重系统一律"分频 + 错峰相位 + 预算上限" | 06-rim-rs、14-space-station-14、16-veloren、12-mindustry、04-songs-of-foss、03-worlds、33-zhulu-rebuild、24-alien、09-goblin-camp | `06` `sim.rs:1356-1460`；`16` `npc_ai/mod.rs:97,111-190` | T05、T11 |
| C12 | 只遍历活跃集/脏区，禁止每刻全图全表扫描 | 01-ashfolk、14-space-station-14、12-mindustry、07-keeperrl、18-cataclysm-dda、09-goblin-camp、08-dwarfcorp | `01` `cell-set.ts:1-87`、`surface.ts:8-24`；`14` `AtmosphereSystem.Processing.cs:620` | T03、T11 |
| C13 | 不改已加载数据：更新期禁 Create/Delete，用 CommandBuffer/删除队列/延迟池回收 | 23-thrive、12-mindustry、14-space-station-14、19-citybound、20-powder-toy | `23` `WorldSimulation.cs:374-388,447-486,822-893`；`12` `EntityGroup.java` 延迟池回收 | T04、T06 |
| C14 | 确定性三件套：固定步长 + 显式/纯函数 RNG + 状态校验和（失配要可观测） | 17-project-alice、13-widelands、20-powder-toy、03-worlds、33-zhulu-rebuild、06-rim-rs | `17` `system_state.cpp:5592-5627`；`13` `gamehost.cc:2105-2180`、`game.h:67-107` | T12、T11 |
| C15 | 存档必须：版本号 + 显式迁移 + 内容/生成指纹 + 原子写 + 无易失缓存 | 33-zhulu-rebuild、12-mindustry、09-goblin-camp、18-cataclysm-dda、01-ashfolk、06-rim-rs、02-gaia-maker | `33` `ZhuluSaveCore.cs:55-242,271-369,407-444`；`12` `EntityIO.java:47-123` | T12 |
| C16 | 引用用稳定 ID（名字/字符串/单调 ID），不用数组下标/序号；读档后重建派生与引用 | 14-space-station-14、12-mindustry、24-alien、06-rim-rs、08-dwarfcorp、09-goblin-camp、03-worlds | `14` `EntityPrototype.cs:145,255`；`08` `ChunkFile.cs:17-97` 按名重映射 | T04、T12、T13 |
| C17 | 组件纯数据 / 系统纯逻辑 / 用事件解耦；分层与单一写入入口（setter 置脏） | 14-space-station-14、15-ss14-docs、w05-ss14-docs-site、23-thrive、12-mindustry、33-zhulu-rebuild | `14` `ecs.md:119-142`；`12` `Tile.java:240-299,609-705` 双事件 | T04、T13 |
| C18 | 内容数据驱动 + 继承/抽象（overrides 单一真源）+ 加载期门禁校验 | 14-space-station-14、06-rim-rs、18-cataclysm-dda、07-keeperrl、12-mindustry、27-neighborly、02-gaia-maker | `14` `Content.YAMLLinter/Program.cs:81`；`18` `generic_factory.h:139-584` | T13 |
| C19 | 行为/调度数据化 + 权重/效用/状态机优先于大型树；决策要可序列化 | 01-ashfolk、07-keeperrl、06-rim-rs、09-goblin-camp、16-veloren、18-cataclysm-dda | `07` `monster_ai.cpp:1224-1262`；`01` `work-planner.ts:38`、`job.ts` | T06 |
| C20 | 工作分配三件套：优先级 + 距离/代价 + 预留（Reservation），并防抢占死锁 | 06-rim-rs、09-goblin-camp、10-project-porcupine、11-porcupine-fork、07-keeperrl、13-widelands、08-dwarfcorp | `06` `reservation.rs:84-320`；`09` `Job.hpp:45-160`、`JobManager.cpp:376-518` | T06、T15 |
| C21 | 寻路分层 + 预算/分帧可取消 + 失败/重规划上限；后台预算不得被主线程裸读 | 01-ashfolk、12-mindustry、16-veloren、08-dwarfcorp、06-rim-rs、10-project-porcupine、11-porcupine-fork、14-space-station-14 | `01` 区域图→格 A*→LOS；`12` `Pathfinder.java:82,284-355`；`16` `common/src/astar.rs:101,158` | T07 |
| C22 | 空间索引按"网格桶/四叉树/位图"分层，查询分点查/范围扫/粗筛 | 12-mindustry、24-alien、07-keeperrl、06-rim-rs、36-df-structures、25-fantasy-map-generator | `12` `EntityGroup.java:46-145,258-327`；`24` `ObjectGrid.cuh`、`OccupancyGrid.cuh` | T07、T11 |
| C23 | 突变/演化类计算放到后台代际批量 + 小候选 + 剪枝 + 人口门槛 | 23-thrive、24-alien、01-ashfolk、04-songs-of-foss、02-gaia-maker、25-fantasy-map-generator | `23` `AutoEvoRun.cs:72-89,587-702`；`ModifyExistingSpecies.cs:30,361-400` | T10、T02 |
| C24 | 事件史/历史事实持久化、可查询（append-only + 稳定 ID + 时间/角色） | 27-neighborly、28-cultivation-world-sim、36-df-structures、25-fantasy-map-generator、33-zhulu-rebuild、35-dfhack | `27` `life_event.py:320-331,351-473`；`28` `event_storage.py:91-150,178-263` | T16 |
| C25 | LLM 不直接写状态：只给合法候选集 + 结构化提议 + 解析层/引擎层双层钳制 + fallback | 28-cultivation-world-sim、29-phos、33-zhulu-rebuild、30-worldbox-llm | `28` `actions.py:22-58`、`action_mixin.py:74-124`；`29` `ai_service.py:622-701`、`game_engine.py:212-318` | T17 |
| C26 | 可观测/可解释 UI：告警 + 原始输出 + 解释文本/理由、错误带建议 | 30-worldbox-llm、33-zhulu-rebuild、32-worldbox-mcp、30/29/28 | `30` `server.js:380-421`；`33` `KingdomStateVm.cs:46-177`；`32` `AssetSuggester.cs:12-78` | T17、T19 |
| C27 | 渲染/资产：工作线程只产 CPU 数据、主线程上传；分块渲染缓存 + 视口物化 + 图层注册表 | 08-dwarfcorp、12-mindustry、25-fantasy-map-generator、02-gaia-maker、01-ashfolk、05-stella-dei | `25` `layers.ts:141-148,264-411`；`12` `FloorRenderer.java:35-58` | T19 |
| C28 | Mod/插件治理：依赖求解 + 事务式启用/失败回滚 + 确定性排序 + 新下载默认禁用 + 稳定公开 API | 31-neomodloader、w06-modloader-wiki、13-widelands、12-mindustry、10-project-porcupine、33-zhulu-rebuild | `31` `ModEnablePlan.cs:5-20`、`ModDepenSolveService.cs:144-259`、`ModDownloadService.cs:204-227` | T13、T20 |

---

## 三、高频避坑 Top 30（来自各项目避坑小节，带 project_id）

> 排序 = 跨项目出现频率与实锤程度；每条附"建议专题"。

| # | 坑（反例） | 出处 project_id | 锚点/证据 | 规避要点 | 建议专题 |
|---|---|---|---|---|---|
| 1 | 用 `serde(default)`/缺字段静默忽略当迁移；`DefId` 序列化为表下标 | 06-rim-rs、02-gaia-maker | `sim/save.rs:8-10,92-124`；`sim.rs:97` | 版本号 + 显式迁移 + 稳定内容 ID | T12、T13 |
| 2 | 声明字段/配置但不接线（死字段、死配置、空壳函数） | 27-neighborly、11-porcupine-fork、10-project-porcupine、28-cultivation-world-sim、09-goblin-camp、02-gaia-maker、29-phos、26-worldengine | `defs/defaults.py:760`、`business.py:308-310`；`NeedState.cs:19-47`；`game_engine.py:852-856` | 字段唯一写入口 + 端到端测试 + 加载期校验 | T20、T13 |
| 3 | 每 tick 全量扫描 / 每瓦片分配对象（热路径上） | 01-ashfolk、14-space-station-14、06-rim-rs、09-goblin-camp、10-project-porcupine、20-powder-toy | `docs/plan.md:48-79`；`EntityManager.Components.cs:2698`；`PowerNetSystem.cs:292`；`Simulation.cpp:3132-3136,700-702` | 活跃集 + 脏列表 + 分桶 + 复用缓冲 | T11、T03 |
| 4 | 并行/后台线程共享可变数据（写-写竞争、主线程读/后台写、每 tick 读回） | 05-stella-dei、12-mindustry、24-alien、26-worldengine、11-porcupine-fork | `planet.zig:791,1373,1434`；`ControlPathfinder.java:126-130,1205-1210`；`GarbageCollectorKernelsService.cu:27-29` | 发布式只读副本/双缓冲/每块私有累加器 | T11 |
| 5 | 不确定性混入核心：全局 `rand()`/`Math.random`/`thread_rng`/未种子化随机 | 07-keeperrl、19-citybound、04-songs-of-foss、21-sandspiel、24-alien、25-fantasy-map-generator、23-thrive | `main.cpp:354`、`util.h:888`；`cb_util/src/random.rs:42-44`；`lib.rs:42`、`species.rs:905,1024,1158`；`CalculatePopulation.cs:67-69`；`grid-generator.ts:32` | 显式种子 PRNG 或 `hash(seed,key)`；入档 | T12、T11 |
| 6 | 存档/读档因手写序列化缺陷丢数据或不恢复 | 10-project-porcupine、11-porcupine-fork | `Parameter.cs:242-255`；`Character.cs:371-408`；`CharacterManager.cs:119-160` | 单一序列化通道 + 读档回归测试 | T12 |
| 7 | 生成器/内容变更导致旧档损坏、版本不符直接清空 | 01-ashfolk、16-veloren、04-songs-of-foss | `docs/plan.md:80-101`、`generation-fingerprint.ts:45-111`；`rtsim/src/data/mod.rs:37` | 生成指纹守卫 + 知情 UI + 迁移链 | T12、T01 |
| 8 | 文档/README 与代码不一致，引用前未回代码 | 04-songs-of-foss、26-worldengine、17-project-alice、35-dfhack、25-fantasy-map-generator、06-rim-rs、09-goblin-camp | `precipitation.py:31-109`（无雨影）；`docs/save_file_formats.md`（zlib 实为 Zstd）；`performance-plan.rst:101-102` | 以代码为准；文档标版本/审计状态 | T20、T01 |
| 9 | 行为树/大对象/巨型类不可序列化或难调试（state 散落全局） | 01-ashfolk、07-keeperrl、09-goblin-camp、05-stella-dei | `monster_ai.cpp`；`NPC.cpp:655-1654`；`planet.zig` | 可序列化小对象/状态机 + 显式上下文注入 | T04、T06 |
| 10 | 用帧间隔/实际耗时驱动规则或自动保存 | 08-dwarfcorp、02-gaia-maker、w02-stella-dei-itch、13-widelands、15-ss14-docs | `WorldTime.cs:71`（ElapsedGameTime.Milliseconds）；`manage_planet.rs:79,160-245`；`play.zig:696`；`src/logic/game.cc:878-881` | 固定步 + 世界钟；自动保存排入固定 gametime 命令 | T05 |
| 11 | 预留/共享资源无协议：抢物抢格、双占用、丢任务、无超时 | 10-project-porcupine、06-rim-rs、08-dwarfcorp、28-cultivation-world-sim | `JobQueue.cs:114-153`（先删后判）；`PrioritizeJob` 双重占用；`AsyncCounter` 无超时 | 先匹配后移除 + 显式预留状态机 + TTL | T06、T15 |
| 12 | 寻路每候选全量 A* / 线性扫描 / 立即重寻路 / 无上限 | 06-rim-rs、08-dwarfcorp、18-cataclysm-dda、16-veloren、05-stella-dei | `work.rs:211-233,562-569`；`AStarPlanner.cs:168-360`（MaxExpansions=10000）；`sim.rs:4205-4208` | 分层/缓存/预算/取消/重规划上限 | T07 |
| 13 | 后台线程创建/销毁 GPU 资源 | 08-dwarfcorp | `ChunkManager.cs:178`、`VoxelChunk.cs:105-127`、`PrimitiveMutex` | 工作线程只产 CPU 顶点数组，主线程上传 | T19 |
| 14 | `catch (Exception) {}` / 570 处空 catch / 静默失败吞异常 | 08-dwarfcorp、33-zhulu-rebuild、12-mindustry、24-alien | `WorldManager.cs:225-232`；`ZhuluGuard.cs:7`；`ControlPathfinder.java:1205-1210`；`ObjectConnectionProcessor.cuh:74-114` | 限频告警 + 关键路径守护 + 失败可观测 | T20 |
| 15 | 主机/平台 API 误用与依赖升级破坏 DLL 加载（.NET/Mono/Unity） | 32-worldbox-mcp、31-neomodloader、33-zhulu-rebuild、34-worldbox-multiplayer | `game-api-notes.md:276-306,326-336`（HttpListener→TcpListener、AmbiguousMatchException）；`MonoMod.Backports` 致 0.3.0–0.3.3 不可加载 | 钉死宿主版本 + lockfile + 真机冒烟 | T13、T20 |
| 16 | 字符串类型名/只按方法名找 Harmony 签名导致补丁静默空枪 | 33-zhulu-rebuild | `DegenerateCityGuardPatch.cs:9-16`；`ZhuluChineseNamePatches.cs:22-34` | `typeof` + 精确签名 + 启动回查 | T20、T13 |
| 17 | 反射/补丁代码热路径无缓存（FieldInfo/`GetMethod` 每次查找） | 33-zhulu-rebuild、32-worldbox-mcp | `OfficialRatingManager.cs:41-75`；`GetMethod(name,flags)` | 反射结果全缓存 | T11、T13 |
| 18 | 闭源宿主内存补丁无 ABI：publicized 程序集、私有成员、`VTableInterpose`、进程内断言 | 31-neomodloader、35-dfhack、34-worldbox-multiplayer | `NeoModLoader.csproj:73-75`；`ModDeclare.cs:256-257`；`InstalledMod.cs:80-84`（不可卸载）；`Maps.cpp:690` | 只做移植期；长期用版本化公开 API/一等事件 | T13、T20 |
| 19 | 欲覆盖整库/全量快照/主线程阻塞 I/O | 34-worldbox-multiplayer、32-worldbox-mcp、30-worldbox-llm、21-sandspiel | `MirrorManager.cs:155-159`（PeriodicSnapshotSeconds=0）；`MainThreadDispatcher.cs:30-35`；`index.html:702` | 增量 + 快照切换四件套 + 阻塞 I/O 离帧 + 超时取消 | T14、T13 |
| 20 | Follower/被动端只关 AI 不封全部写入口 | 34-worldbox-multiplayer | `GameHooks.cs:618-625,687-702`；`MirrorManager.cs:1171-1175` | 逐写入口 Prefix 拦截 + 写权限表 | T14 |
| 21 | 周期性整世界快照/全量 Actor JSON 打满通道 | 34-worldbox-multiplayer | `MirrorManager.cs:2240-2245,2310-2448` | 事件 + 分档差分 + 轮转 patch（每 30s 全量滚动/每秒 ≤60 actor） | T14 |
| 22 | LLM 直接写状态 / 全量替换 / 无超时无持久化 | 30-worldbox-llm、29-phos | `server.js:286-390`；`ai_service.py:704-758`（忽略 world_state）；`docs/game-api-notes` 无 | 合法候选 + 结构化提议 + 双层 clamp + fallback + 超时 | T17 |
| 23 | 静态全局单例 + 厚实体 + 静态暂存表（不可并行/多实例/单测） | 09-goblin-camp、07-keeperrl、08-dwarfcorp、30-worldbox-llm、28-cultivation-world-sim、17-project-alice | `Game.cpp` 3004 行、`NPC.cpp` 3634 行；`Library/GameSettings.Current`；`world_lore_rewrite/apply.py:15-60` | 显式 `World` 上下文注入 + 无全局 inc 测试 | T04、T20 |
| 24 | 每瓦片一个 GameObject / 每格重容器（`std::set`×2、每对象数组分配） | 10-project-porcupine、09-goblin-camp、11-porcupine-fork | `TileSpriteController.cs:42-61`；`Tile.hpp:62-63`；`WorldGenerator.cs:116` | 分块 + 稀疏层 + 事件驱动合批渲染 | T11、T19 |
| 25 | 半成品/被注释/双轨实现长期拖累（legacy 双轨、新旧网格器、死代码） | 20-powder-toy、08-dwarfcorp、09-goblin-camp、07-keeperrl、05-stella-dei、11-porcupine-fork | `FIRE.cpp:326-403`（legacyUpdate）；`Debugger.cs:37`；`GCamp.cpp:78`（Script 注释）；`test.cpp:59-82` | 规则版本迁移代替双轨；功能要么接入要么删除 | T20 |
| 26 | 存档/自动保存/全局数据放宿主不可靠容器；静态原型被实例直引 | 33-zhulu-rebuild、31-neomodloader、11-porcupine-fork、w06-modloader-wiki | `ZhuluSnapshot.cs:13-16`；`PrototypeManager.cs:137-142`；`Mod进阶教程8-模组重载.md:21` | 自有分区快照 + 句柄间接引用 + 读档重建 | T12、T13 |
| 27 | 配置/枚举/阈值多处硬编码或重复漂移（前后端双份/枚举不同名） | 30-worldbox-llm、29-phos、07-keeperrl、02-gaia-maker、26-worldengine | `server.js:257` vs `index.html:576`；`ai_service.py:868` vs `game_engine.py:624-625`；`misc.rs:118-121` | 单一契约/共享模块/代码常量生成 prompt | T17、T20 |
| 28 | 用意志力/文档约定代替机器门禁（`check_serial.sh` 只比字段名、无 lint） | 07-keeperrl、02-gaia-maker、12-mindustry | `check_serial.sh`；`ci.yml:23-25`（跑 cargo test 但 0 测试）；`BuildingComp.writeBase/readBase` "legacy mess" | 真实集成测试 + 数据 lint + 契约测试 | T20、T12 |
| 29 | 复合逻辑内嵌：跨元素硬编码反应网 / 长 if/else 版本分支 / 巨函数 | 20-powder-toy、12-mindustry、17-project-alice、05-stella-dei | `FIRE.cpp:165-320`、`SPRK.cpp:56-150`、`Simulation.cpp:1190-1502`；`TypeIO.writeController` type 4/6/7/8/9 分支 | 数据表/按元素注册处理器/TLV 版本化 | T03、T12 |
| 30 | 物理/随机公式陷阱：`rand_int(1)==0` 恒真、条件写反、u8 回绕、优先级 `&&/||`、`Time.Milliseconds` 只取余数 | 21-sandspiel、09-goblin-camp、08-dwarfcorp、06-rim-rs | `species.rs:136,762,1179-1183`；`NPC.cpp:2409`；`CreatureAI.Chat:787`；`sim/combat.rs:177-180` | 单测覆盖边界值/属性测试 + 编译警告 | T20 |

---

## 四、高置信共识清单（补充观察）与术语缺口

### 4.1 额外共识（未进上表主编号，3 条）

- C29 **"数据 + 脚本钩子"优于纯代码硬编码**：`07-keeperrl`（PrettyArchive）、`09-goblin-camp`（`.dat`）、`10-project-porcupine`/`11-porcupine-fork`（JSON + Lua）、`13-widelands`（Lua）、`14-space-station-14`（YAML）、`12-mindustry`（注解 + Rhino）均把新增内容从代码移出；但**只有** `10`/`11` 的 `oxygen_generator`/`fission_reactor`/`heater` 做到零 C# 组合（`Furniture.json:267-363,426-526`）。（T13）
- C30 **"可解释/可重置"的数值修正层**：`33-zhulu-rebuild` 单一数值管道 `result=(base+ΣAdd)×ΠMult` + `ModifierChannels` + 写时复制 `AggSnapshot`（`ModifierPipeline.cs:48-102,163-217`）；`17-project-alice` 修正袋 X-Macro（`modifiers.hpp:41-104,106-275`）；`07-keeperrl` 80+ Effect 组合子；`02-gaia-maker` RON 查表。（T09、T15）
- C31 **模拟只读渲染/不可变快照交付**：`20-powder-toy` `RenderableSimulation` 副本；`01-ashfolk` `WorldMirror` 镜像；`19-citybound` `KnownState` 增量；`23-thrive` 表现投影。与 C01 同源，但强调"跨线程只交只读副本"。（T19、T11）

### 4.2 术语缺口/待补（专题阶段需回查 REPORT）

| 缺口 | 现状（42 份 SUMMARY） | 回查建议 |
|---|---|---|
| 影响图（InfluenceMap）/ 势场 | 仅 `12-mindustry` `AvoidanceProcess`（`APPENDIX.md:552` 未读后半）与 `18-cataclysm-dda` 气味场（`scent_map.cpp:169-260`，无风且停更）；`36-df-structures` 情绪/需求是标量不是图 | T07 回查 `12` REPORT/APPENDIX 避让势场公式；补 `14-space-station-14` `Context Steering` 12 方向（`npcs.md:3-147`）是否算影响图 |
| GOAP | 42 SUMMARY 无实现；仅 `01`/`27` ESSENCE 提"无需 GOAP"、`18` ESSENCE 对比"比纯 GOAP 更贴近实际" | T06 写"无实现案例"，勿虚构项目；如要写参考实现可注来源缺失 |
| JPS / Jump Point Search | 仅 `06-rim-rs` ESSENCE 一句"更高性能换双向 A*/JPS/流场"（`ESSENCE.md:73`） | T07 不得写"某项目采用 JPS"；`06` REPORT 可查是否提过对照实验 |
| Story Sifting 模式/过滤器/重要性排序 | 42 SUMMARY 全零实现；`27` 明确无此模块；`37` 检索命中 0（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`） | T16 回查 `27` `DEEP_DIVE_transter_playbook.md`、`37` `resources.json` 是否含 DF 演讲；按"自建模块"写 |
| AutoTile / 3×3 角块 / 边缘过渡 | `02-gaia-maker` 3×3 角块（`draw.rs:109-220,532-544`）、`08-dwarfcorp` fringe（`VoxelListPrimitive.cs:449-459,660-842`）；`01-ashfolk` 着色器/材质细节未读 | T19 回查 `01` REPORT 的 `terrain/patch-grid`、`04` `planet-shader.lua` 混合方案 |
| 四叉树 / 空间哈希 | `12-mindustry` `QuadTree`、`25-fantasy-map-generator` 四叉树选中心、`06-rim-rs` ESSENCE 提及；`24-alien` 位图/密度槽是替代 | T07 回查 `12` `EntityGroup` 四叉树实现与 `24` `ObjectGrid.cuh` 链上限 10 |
| `rtsim` 离线规则成本 | `16-veloren` 错峰+并行（`npc_ai/mod.rs:97,111-190`）但具体 NPC 总量/`wanted_population` 未实测（SUMMARY 局限） | T05/T10 回查 `16` `rtsim` REPORT 的 `architect.rs` 补员常数 |
| 行为树 `Act` 的迭代器零成本细节 | `08-dwarfcorp` `Act.cs:20-70` 未逐行 | T06 回查 `08` `DEEP_DIVE`/`LEAFActs` |
| Widelands site（`w04-widelands-site`） | 无 SUMMARY；只有 `encyclopedia/*.md` 与 `tools/` | T20/T18 如需百科数值，仅作 13-widelands 的补充/secondary |
| `11-porcupine-fork` 分叉新增 vs 原版 | SUMMARY 明确"无法仅凭本仓库划分"（本地单提交） | T20 写"未验证"，不得归因 |
| `24-alien` "15 vs 14 cell types" 文档不一致 | README 15 vs 枚举 14 | T10/T16 引用时注代码为准 |

---

## 五、需源码级核验的疑点清单（待专题回查 REPORT）

| # | 疑点 | 涉及项目 | 为什么需回查 | 建议核验专题 |
|---|---|---|---|---|
| Q1 | "1000 年/秒"是否实测、`MaxSupportedDate=long.MaxValue` 可跑多远 | 03-worlds | SUMMARY 明确未运行，万格/世纪性能未测 | T05、T08 |
| Q2 | `05-stella-dei` 分块并行写-写竞争/死锁是否真实发生（`lifeformsLock` 递归锁推断） | 05-stella-dei | 静态推断未复现 | T11、T03 |
| Q3 | `17-project-alice` `ai_campaign.cpp:91` 宿敌条件 `min_str > self_str` 是否恒假、单人 alt 人口并行路径与主路径分叉 | 17-project-alice | 影响 AI 行为与确定性结论 | T08、T12 |
| Q4 | `23-thrive` Auto-Evo 非确定度（`new XoShiRo256starstar()`）对存档/回放的真实影响 | 23-thrive | 报告自述"显式种子不保证整体结果一致" | T10、T12 |
| Q5 | `02-gaia-maker` `civ.rs:176-197` OnceLock 双 `get_or_init`/反向选表 + 生物量下降权重死配置 + 核爆碳缺乘数 | 02-gaia-maker | 摘要称"实测缺陷"但未运行，需核 REPORT 证据等级 | T08、T01 |
| Q6 | `04-songs-of-foss` 约 10 处疑似缺陷（水文覆盖累加、neighbor 重复、`plant-simulation.lua:155-157` 条件错、`spawn-tribes.lua:142-143` 字段错位） | 04-songs-of-foss | 静态阅读未运行 | T01、T02 |
| Q7 | `12-mindustry` "帧同步确定性"表述与实际"服务端权威快照"不一致；`EntityGroup.fixedUpdate` 定义但全仓未调用 | 12-mindustry | 需在 REPORT 中确认 `fixedUpdate` 是否死代码与随机种子注释 | T14、T04 |
| Q8 | `13-widelands` `SyncEntry` 精确打包格式、`SYNCREPORT_INTERVAL` 数值、`RNG::write_state` 格式、`MapObjectSaver` 序号分配 | 13-widelands | SUMMARY 局限明列未逐行核对 | T14、T12 |
| Q9 | `16-veloren` rtsim `CURRENT_VERSION=11` 升级清空策略的精确版本窗、离线 NPC 总量/`wanted_population` 实际值 | 16-veloren | SUMMARY 局限未运行验证 | T12、T05 |
| Q10 | `16-veloren` "经济在线不 tick"是否被管理命令触发（摘要为"未完全排除"） | 16-veloren | 影响宏观模拟结论 | T09 |
| Q11 | `19-citybound` `Bakery/CowFarm/GrainFarm/Mill/VegetableFarm` `EvaluationRequester` 空实现、`Bakery::decay` `+=` 配方笔误、`CorpusRule` `ratio=n_floors/f` 笔误 | 19-citybound | 静态推断；影响"是否可复用"结论 | T09、T19 |
| Q12 | `22-sands-of-rust` CPU 参考实现与 GPU 4 相位已漂移（CPU 两相位）；`f32 timeStep` `mod 4` 失真 | 22-sands-of-rust | 摘要标 `[推断]` | T03 |
| Q13 | `21-sandspiel` `clock` 8 位写戳约 128 tick 回绕误跳、RG16F 纹理错配导致 INVALID_OPERATION | 21-sandspiel | 摘要标 `[推断]` 待验证 | T03 |
| Q14 | `26-worldengine` 宣称雨影未实现、`is_applicable()` 从未调用、`"bare rock"` 无注册类、`erosion.py:377` 打印分支 | 26-worldengine | 文档与实现不一致 | T01 |
| Q15 | `28-cultivation-world-sim` `RelationResolver` 零调用但测试 mock、`phase_handle_interactions` 空函数占相位、`MutualAction.step()` 孤儿 Task | 28-cultivation-world-sim | `rg` 验证"死代码"是静态结论 | T17、T20 |
| Q16 | `29-phos` `/game/{sid}/action` 是否真的坏（Pydantic v2 校验失败）、`economy_modifier` 不参与 tick、`at_war_with` 无写入入口 | 29-phos | 静态推断，未运行 | T17 |
| Q17 | `30-worldbox-llm` 公开部署是否真的允许借用 `DEFAULT_API_KEY`、`sanitizeState` 前后端不一致 | 30-worldbox-llm | 静态推断 | T17、T20 |
| Q18 | `06-rim-rs` "308 处 `COMPATIBILITY TODO`、6 处 `DIFFERENTIAL VERIFIED`" 与行为兼容结论；`rng.chance(0.04)` 无副作用抽签 | 06-rim-rs | SUMMARY 自述未运行差分 | T06、T12 |
| Q19 | `07-keeperrl` `check_serial.sh` 只比字段名集合是否能防顺序/条件漂移；`TribeId::switchForSerialization` 全局切换 | 07-keeperrl | 需看 REPORT 的"build-time serialization guard"细节 | T12 |
| Q20 | `08-dwarfcorp` 后台线程创建 GPU primitive 的实际风险；`WorldTime.cs:71` `ElapsedGameTime.Milliseconds` 是否真是 bug（并非 `.TotalMilliseconds`） | 08-dwarfcorp | 摘要标 `[推断]` | T05、T19 |
| Q21 | `27-neighborly` 缺陷（`remove_social_rule` 误调 `add_rule`、`DefaultBusinessDef.initialize_name` 空串、`delete_entity` 恒假）是否真实触发 | 27-neighborly | SUMMARY 自述待 `DEEP_DIVE_code_review.md` 复跑 | T16 |
| Q22 | `33-zhulu-rebuild` 快照注册 25 项 vs 自检期望 23；`Offices.json`/`UiLayout.json`/`Traits.json`/`Locales/zh.json` 零引用 | 33-zhulu-rebuild | 摘要已确认，需 REPORT 给精确行号 | T08、T13 |
| Q23 | `34-worldbox-multiplayer` 房主继承后 `_epoch` 未继承 `_appliedEpoch` 的推断；`docs/ARCHITECTURE.md` 写 net8/Mongo 实际 net10/SQLite | 34-worldbox-multiplayer | 静态推断 | T14 |
| Q24 | `35-dfhack` `EventManager.cpp:1306` `reportStr.find("severed part")` 未与 `npos` 比较（恒真） | 35-dfhack | 静态阅读 | T16 |
| Q25 | `36-df-structures` `unit_health_flags` 高位垃圾、某事件 `season` 枚举尺寸不符、`viewport_*` 占位 TODO；`symbols.xml` 覆盖 v0.53.17/0.50.01 的完整渠道 | 36-df-structures | XML 注释属实但需 REPORT 引用 | T13、T16 |
| Q26 | `31-neomodloader` `DebugService` 构造 `Transpiler` 误赋 `Postfix`、`ReconstructedVanillaTab.Init` 提前 return、`IUnloadable` 废弃 | 31-neomodloader | 摘要为未验证遗留 | T13 |
| Q27 | `32-worldbox-mcp` 真机验证只到 0.4.0，0.5.0/0.6.0 仅静态证据；`load_world`/`bytes_b64`/`IsWorldLoading` 待真机 | 32-worldbox-mcp | SUMMARY 局限明列 | T13、T19 |
| Q28 | `05-stella-dei` "seed + 网格参数重建几何、只存动态数组"存档是否含 RNG 状态与版本号（摘要说支持版本号，但无读档） | 05-stella-dei | 影响存档策略结论 | T12 |
| Q29 | `01-ashfolk` `Simulation` 969 行/新增火山改 35 文件等作者自述痛点真实性；`docs/plan.md:685-694` "No per-version save migrations" 是否为治理政策 | 01-ashfolk | 自述需 REPORT 上下文 | T20 |
| Q30 | `25-fantasy-map-generator` Vitest/Playwright 测试是否全部通过；战斗/经济文档自述性能数字（≤331ms、6 tick ≤64ms） | 25-fantasy-map-generator | SUMMARY 明确未运行 | T18、T11 |

---

## 六、主进程使用建议（冲突裁决路由）

1. 与 `MASTER_OUTLINE.md` 十项冲突的映射：
   - 架构范式 G01/G04/G16 → 裁决 1；
   - 模拟循环 G02/G10/G14/G15 → 裁决 2；
   - 确定性/多人 G03/G12 → 裁决 3；
   - 底层网格物理 G05/G15 → 裁决 4；
   - AI 与调度 G07/G08 → 裁决 5；
   - 世界生成 G06 → 裁决 6；
   - 数据/Mod/存档 G09/G12/G20/G21 → 裁决 7；
   - 抽象层级 G10 → 裁决 8；
   - LLM G11 → 裁决 9；
   - 渲染/性能 G13/G16/G17/G18/G19/G21/G22 → 裁决 10。
2. 每个专题交付时，必须在"分歧冲突与裁决建议"一节回填本清单的 `Gxx`/`Qxx` 编号并给出"已核验/仍为推断"。
3. 高置信共识 C01–C31 可直接进 `MASTER_ARCHITECTURE_BIBLE.md` 的"通用法则"；Top 30 坑建议压缩为 12–15 条"避坑红宝书"主条目，各带 2–3 个 project_id 与 1 个锚点。
4. 低置信/缺口项：影响图（T69）、GOAP/JPS（T92/T70）、Story Sifting（T103）不得在分册中写成"某项目已有实现"；只可写"项目群空白 + 自研设计建议"。
5. 本清单为预扫描：专题 REPORT 若推翻上述任何一条，以专题的源码级证据为准并在此文件顶部追加"修订记录"（由主进程维护，子智能体不直接改本文件）。

