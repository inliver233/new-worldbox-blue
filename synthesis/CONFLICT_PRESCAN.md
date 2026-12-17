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
| **反方（Actor 不可扩）** | `19-citybound` 自身局限即反方证据：单线程 `cb_server/main.rs:36-108`、47 个 `static mut`、`global_broadcast` 无空间过滤、`add_car` 线性插入、`SwitchLane` O(n²)、无并行（SUMMARY 避坑 1）；"每车道/每出行一个 Actor"被否（`notes/rejected/...per-lane-thread-sharding.md`）；车辆实际聚合在 `Lane.microtraffic.cars` 值数组（`microtraffic/mod.rs:19-105`）。`17-project-alice`：单线程固定 tick 表 + 块内并行（`system_state.cpp:4937-5570`）；`02-gaia-maker` 单 Resource。 |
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
| **正方（个体/聚合高保真）** | `01-ashfolk`：最多 10 部落 × 最多 10 代理（SUMMARY 一句话定位）+ 640×640 网格，个体 Job 状态机；`08-dwarfcorp`：矮人个体需求/工资/想法；`06-rim-rs`：pawn 个体；`19-citybound`：家庭/出行/车辆个体（但值数组聚合）；`13-widelands`：工人/士兵个体；`09-goblin-camp`：NPC 个体 + 岗位。 |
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

<!-- CONTINUE_PRESCAN_2 -->
