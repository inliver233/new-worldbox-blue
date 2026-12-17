# 第 05 册：架构范式、性能、并发与 GPU

> 分册定位：把专题 04（架构范式）、05（模拟循环与调度）、11（性能、并行与 GPU）、14（联机与网络同步）的结论，连同专题 03（CPU/GPU 边界）与 12（确定性分级）的相关裁决，融合成一册“架构师 + 性能工程师”可直接开工的手册：回答内核长什么样、crate 怎么切、线程怎么摆、内存怎么算、基准怎么跑、GPU 放在哪、联机接口预留什么。
>
> 证据口径：本册遵循 `CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、D-01/D-02/D-03/D-04/D-09/D-10、C-03）与 DR-04 数字状态戳。正文中的数字按以下带戳方式标注：`【代码事实】`＝来自被调研项目源码常量/结构；`【实测·sim-core】`＝来自 `synthesis/blueprint/prototype-results.md` 中 `prototype/sim-core` 在 i7-12700H/20T·Win11 上的真实运行（3 次取中位，测试期间约 50% 背景负载）；`【报告估算】`＝报告作者的算术估算；`【推算】`＝本册基于已核验数据的推算；`【设计】`＝尚无外部实测、按裁决拟定的初始值。蓝图 D-10 指定的唯一性能数字来源 `synthesis/blueprint/PERF_BUDGET.md` 在本册写作时尚未产出，凡预算数字一律视为初始值，待回填（见 §11.2）。
>
> 术语：统一使用 `synthesis/TERMINOLOGY_GLOSSARY.md`——逻辑刻（tick）、渲染帧（frame）、固定步长、双时钟、倍速、分频更新、错峰、时间轮、命令队列、定向事件、活跃集、帧预算、工作（Job）/任务（Task）/预留（Reservation）、流场（FlowField）、影响图（InfluenceMap）、L1/L2/L3 确定性等级、主机排序锁步、Epoch 等。

## 本册导读

**先读哪几节。** 只想拿结论开写代码的读者：读 §1（十条铁律）、§3.5（crate 表）、§4.1（双时钟与倍速）、§6.1（线程模型总图）、§5.5（内存预算表）、§10.4（CI 门禁清单）即可落地。要做性能调优或基准的读者：读 §6.2–§6.4（并行形态）、§7（SIMD 与数值）、§10（可观测性与回归）。要关心 GPU 与联机接口的读者：读 §8（GPU 仅视觉层）与 §9（锁步接口要求）。

**本册与其它册的分工。** 第 02 册讲“世界是什么”（网格、CA、气候、元素层参数）；第 03 册讲“时间、实体、AI 与寻路”（业务规则、Job、A*、流场算法细节）；第 06 册讲“数据、存档、Mod、工具链”。本册只回答横切问题：**内核骨架与存储布局、线程与并行、预算与基准、确定性在并发下的边界、GPU 的职责边界、联机对内核的接口约束**。凡涉及具体玩法公式，一律引专题/其它册，不在本册重复。

**证据地图。** 本册的主干证据来自六条线：① `14-space-station-14`（SS14）的 ECS + 定向事件 + 毫秒预算状态机（反面与正面同源）；② `06-rim-rs` 的“零引擎依赖模拟 crate + 固定 tick 顺序 + 哈希错峰”；③ `02-gaia-maker`/`01-ashfolk`/`17-project-alice` 的 SoA + 阶段函数 + 只读并行；④ `13-widelands`/`19-citybound` 的命令队列/时间轮/睡眠者表；⑤ `20-powder-toy`/`21-sandspiel`/`22-sands-of-rust`/`24-alien` 的 CPU CA 与 GPU 计算边界；⑥ `prototype/sim-core` 的实测微基准（CA、脏块、并行、空间哈希、A*、流场、RNG、存档、调度）。每条结论都尽量给两个以上独立来源，反例同样给锚点。

**阅读约定。** 文中的“专题 NN §X”指 `synthesis/themes/NN-<slug>.md` 的对应小节；“研究稿”指 `synthesis/blueprint/research-sim-ai-pathfinding-perf.md`；“草案 02/13”指 `从零开始的全新worldbox文档大全（也是最初的草案）/` 下的只读草案；“问题锚点”写作 `project_id:path:line`。所有“未实测/推断/待验证”均显式标出，不作为验收依据。

---

## 执行摘要（≤800 字）

本册给出《新世界盒》模拟内核与性能体系的最终施工口径：**内核是单线程、固定 10 刻/秒、显式 SoA + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列的数据导向体**；不用 ECS 当数据库（ECS 只在 `wb_app` 管可见精灵与 UI），Actor 只作未来联机/跨进程的外围服务。对外契约收敛到纯类型 crate `wb_api`（`Command/Intent/Event/Observation/SnapshotView/Delta/PowerOp` 等），`wb_sim` 不依赖 Bevy、IO、存档实现与脚本 VM。

时间上采用双时钟（世界钟 `tick: u64` 与世界秒/年；墙钟只归 `wb_app` 插值），倍速只增加每帧逻辑刻数、绝不放大 dt，批上限 40 刻/0.25 秒、欠账钳 1 刻并如实显示实测倍率。重系统用“分频注册表 + 哈希错峰 + 时间轮 + 同线程跨帧可续状态机”；**可续切片的完成 tick 必须由固定工作量决定，而不是墙钟毫秒**，否则回放与联机会分叉。允许的并行只有：阶段 2/3/4 的固定分区只读并行写私有缓冲、按序合并；后台只读发布副本（流场）；与模拟无关的视图/资源慢作业。阶段 5–8 与一切裁决严格串行。

性能目标是 1024² 默认档单步 P95 ≤ 4 ms、稳态内存 ≤ 512 MiB、零分配门禁 `alloc_per_step.p95 == 0`；`prototype/sim-core` 已给出量级证据：1024² 全图 CA 1.79 ms、2048² 7.74 ms（接近 8 ms 预算的 96%，故必须活跃块精算 + 远区积分）、脏块跳过最高 57×、8 线程 4.7–5.3× 且与串行逐字节一致、流场建场 1.96 ms、A* 384 节点预算只适合短途。

GPU 仅做视觉层（渲染合批、光照、烟雾/水面/热浪、覆盖层）；CPU CA 与元素覆盖层是唯一权威，GPU 不得回写、不得承载存档状态。联机 P0–P1 只做单机确定性；P2 默认“主机排序的确定性合作锁步”（`commit_tick = host_tick + D`，D=2），断线/中途加入走 `wb_save` 快照 + 切换标记 + 缓冲重放 + `Epoch: u64` 门控；不做 P2P 与预测回滚。

---

## 1. 结论先行：十二条架构与性能铁律

下表是全册的“可执行宪法”。每条铁律都对应一个或多个裁决编号；违反应视为架构返工级缺陷，而不是优化项。

| # | 铁律 | 裁决/依据 | 违反后的典型症状 |
|---|---|---|---|
| R1 | **模拟内核零引擎、可无头**：`wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_save/wb_headless` 不得依赖 Bevy；CI `cargo tree` 门禁 | D-03；专题 04 C04-1；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` | 无头测试/回放/服务器复用得重写；帧率进入规则 |
| R2 | **不用 ECS 当数据库**：内核显式 SoA 列 + 世代槽位 + 稳定 u64 ID；ECS 只在 `wb_app` | D-03；专题 04 冲突 1；`02-gaia-maker:src/planet/mod.rs:135`、`01-ashfolk:docs/plan.md:685` | 迭代顺序随版本变；序列化与迁移无统一路径 |
| R3 | **单线程固定步长内核**：10 刻/秒、`dt` 恒定；模拟线程独占 `World` | 专题 05 冲突 05-5/05-8；`06-rim-rs:crates/rimworld_sim/src/sim.rs:729` | 回放分叉、竞态、锁不可证 |
| R4 | **双时钟 + 倍速只多跑刻**：墙钟只做插值/UI；倍速 = 每帧多跑整数刻，批上限 40、墙钟 0.25 s、欠账钳 1 刻、如实显示实测倍率 | 专题 05 冲突 05-4、§P1；`01-ashfolk:src/simulation/simulation.ts:45-46` | 概率门/冷却/寻路阈值失真，高倍速穿墙 |
| R5 | **固定阶段管线 + `SystemId` 单一总表**：8 阶段顺序显式，阶段声明 `reads/writes/budget/due()`，启动期校验 | D-03；专题 04 C04-3；专题 05 冲突 05-7；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` | “碰巧的顺序”成为维护雷区 |
| R6 | **四类队列各司其职**：`Command`（外部输入，可校验/回放）、`Intent`（内部提案，裁决提交）、`Job`（NPC 派活+预留）、`ScheduledEvent`（时间轮定时）；不得混用 | 专题 04 §P2；专题 05 §P3；`13-widelands:src/logic/game.cc:850`、`:1039` | 命令与工作混在一起，回放/审计/限速全乱 |
| R7 | **定向事件优先、广播最后**：内部离散变化按收件人分发；结构修改走 `DeferredOps`（spawn/kill 队列）；事件处理器缓存到处理器数 >30 再上分发表 | 专题 04 C04-4/§P3；`14-space-station-14:.../EntityEventBus.Directed.cs:533`、`:562`；`23-thrive:src/general/base_stage/WorldSimulation.cs:447` | 更新中增删实体、迭代器失效、不可确定顺序 |
| R8 | **只读阶段固定分区并行 + 按序合并**：并行仅限阶段 2（按 chunk）/3/4（按 `id % PARTS`，PARTS=16）；写目标固定分区、读旧/只读输入、合并按分区升序再 `OrderKey` 全序；禁 `&mut World`、禁并行浮点归约 | 专题 11 C6/§P3；`17-project-alice:src/gamestate/system_state.cpp:4957`、`:5135` | 写-写竞争、结果随线程数变化、偶发错误结果 |
| R9 | **工作量预算而非墙钟**：进入裁决/哈希/回放的系统，其完成 tick 由固定节点数/条数/瓦片数决定；墙钟只做遥测与展示层守卫 | 裁决 D-10 扩展；专题 11 冲突 5；`16-veloren:common/src/astar.rs:53`（固定迭代） | 同一存档在快/慢机不同 tick 完成 → 回放/联机分叉 |
| R10 | **零分配门禁**：`step()` 路径禁堆分配、禁 `String/format!/HashMap 新建/Box<dyn>`；`Scratch` 随 `World` 预分配；debug 计数分配器断言 `alloc_per_step.p95 == 0` | 专题 11 C9/§P8；草案 13 §6.3；`20-powder-toy:src/simulation/Simulation.cpp:1995` | 帧时间尖峰、缓存局部性崩坏 |
| R11 | **GPU 仅视觉层、CPU 权威**：权威 CA/元素层/实体状态只在 CPU，可序列化、可回放；GPU 只做渲染、光照、视觉粒子/水面/烟/热浪与覆盖层，派生表示必须能从 CPU 状态重建 | A-02；专题 03 冲突 1；专题 11 C8；`22-sands-of-rust:shaders/compute.frag:72`（反面）、`21-sandspiel:js/fluid.js:802` | 存档/回放/查询不可得；跨 GPU 浮点不一致 |
| R12 | **LOD 只看持久模拟状态、不看镜头**：`Loaded/Settled/Periphery/Background`（或 L0–L3）由模拟状态决定并随存档保存；回放/联机锁定同一档位；渲染 LOD 另有一套，只影响画面 | C-03；D-02；专题 05 冲突 05-2；`06-rim-rs:crates/rimworld_sim/src/camera.rs:84`（反例） | 镜头一挪结果就变，无法回放 |

> 说明：R9 与 D-10 “性能数字以 PERF_BUDGET 为唯一来源”不冲突——D-10 管数字来源与状态戳，R9 管预算的语义单位（工作量 vs 墙钟）。两者合并表述为：**逻辑预算用工作量单位，墙钟只做 trace 遥测与 UI 守卫；所有预算数字必须带状态戳并回引 PERF_BUDGET/EV-P**。

---

## 2. 架构范式选型：ECS / Actor / 数据驱动 / OOP 的落地对比

### 2.1 六种骨架在真实模拟游戏里的落地形态

先厘清两个都叫“数据驱动”的概念（专题 04 开篇的区分必须保留）：**内容数据驱动**＝内容由外部数据声明、代码只解释；**数据导向（SoA）**＝内存按列连续、循环按列批处理。二者正交，本文写“数据驱动”一律指前者，写“SoA/列式”指后者。

**(1) 运行时 ECS：SS14 与 Thrive。** SS14 把 ECS 当“事件路由骨架”而非内存布局：实体是 `EntityUid` 句柄，组件是纯数据类，系统是单例；它真正值钱的是按 `(CompIdx, EventIdx)` 索引、首次在某构件型（Archetype）触发时缓存处理器数组的定向事件分发表（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`），撑起了 316 Server / 776 Shared / 79 Client 个系统与 11,537 个原型。但它的查询仍是按组件字典枚举（`EntityManager.Components.cs:2698`），`PowerNetSystem` 还留着“别每 tick 查询所有电力组件”的 TODO（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292`），系统—系统之间仍有 2,233 个 `[Dependency]` 字段。结论：**ECS 的收益在解耦与按组合分发，不在自动带来缓存友好**。Thrive 走的是另一条：纯模拟 ECS + 属性声明 `[RunsAfter]/[ReadsComponent]/[WritesToComponent]` 由工具生成 `SimpleBarrier(2)` 时间槽（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`:183`），并用 `CommandBuffer`/删除队列禁止更新期 `Create/Destroy`（`WorldSimulation.cs:447`、`:822`）。

**(2) 纯 Actor：Citybound（kay）。** 43 个项目中唯一全量 Actor：`Temporal::tick` + 全局广播 + 消息发送；`Temporal`/`Sleeper` 时间系统短到可逐行讲清（`19-citybound:cb_time/src/actors/mod.rs:9`、`:37`）。但它自己的证据划出了 Actor 的边界：单线程（`cb_server/main.rs:79`、`:100`）、浏览器侧 `static mut SYSTEM` 注释 “not thread safe for now”（`cb_browser_ui/src/lib.rs:37`）、车流被塞回 `Lane.microtraffic.cars` 值数组（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:248`）并否决“每车道一线程分片”；`wake_up_in(Ticks(k))` 实际 k+1 tick 唤醒；`add_car` 线性插入、`SwitchLane` O(n²)。**结论：Actor 适合低速、强一致、可持久化的外部事务对象（规划、家庭、市场、联机会话），不适合每实体一邮箱的海量个体。**

**(3) OOP 对象图 + 数据工厂：KeeperRL / CDDA / DwarfCorp / Widelands / Porcupine。** 这五个项目“没有 ECS 也活了很多年”，共同处方是“固定 tick 边界 + 数据工厂 + 惰性/事件钩子”：`07-keeperrl` 的约 40 个 `ContentFactory` 表与 `TimeQueue`（`07-keeperrl:time_queue.h:35`）；`18-cataclysm-dda` 的 `generic_factory`（`18-cataclysm-dda:src/generic_factory.h:139`、`:245`）与多代 revision 的 `level_cache`（`src/level_cache.h:135`）；`08-dwarfcorp` 的 `GameComponent` 组合树 + `Act` 协程行为树 + `Service<TReq,TRes>`；`13-widelands` 的 OOP 对象图 + 时间轮命令队列 + `GameController` 策略；`10/11-porcupine` 的 XML/JSON 原型 + 家具级迷你组件 + 字符串函数钩子。共同债是全局单例（`09-goblin-camp` 7 个 `Inst()`、唯一单测只测 `Coordinate`）、巨类（`creature.cpp` 3,061 行、`player_control.cpp` 4,033 行）与引擎类型泄漏（Porcupine 模型层仍依赖 Unity `Vector2/3`）。

**(4) 数据驱动阶段管线：Gaia Maker / Ashfolk / Worlds / Alice。** `02-gaia-maker` 把世界做成单个 `Planet` Resource + `Planet::advance` 固定 12 阶段 + `Sim` 双缓冲 SoA（`02-gaia-maker:src/planet/mod.rs:135`、`src/planet/heat_transfer.rs:54`），明确否决“逐格 ECS 实体 + 个体智能体”；`01-ashfolk` 是 typed-array 网格 + 普通对象实体 + 固定顺序系统，作者明写 “No ECS library and no full rewrite... we take the ideas and keep our stores”（`01-ashfolk:docs/plan.md:685`）且 worker 内无事件总线；`17-project-alice` 是 schema 生成的 SoA + 命名空间阶段函数 + 命令总线 + 字节码/JIT（`17-project-alice:src/gamestate/system_state.cpp:4937`、`:5135`、`:5592`）；`03-worlds` 是 OOP + 事件树 + 自适应更新跨度（`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347`）。这条线的代价是“新增行为常需改阶段表/枚举/多处 `match`”（Gaia 的 `BuildingEffect` 四处匹配、Ashfolk 新增火山改 35 个文件）。

**(5) 编译期组件拼装：Mindustry。** 48 个 `@Component` 经 `@EntityDef` 拼成实体类，`EntityProcess` 生成实体/池化/分组/`EntityMapping`（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60`、`:346`），`@SyncField` 生成 `_TARGET_/_LAST_` 与插值、`revisions/<Entity>/<n>.json` 做字段级迁移（`EntityIO.java:47`、`:131`）。它是“封闭实体种类 + 强横切代码生成”的极致：运行时 AoS，表达力与内存/序列化最简单，代价是运行时不能动态增删组件、新增类型要重编译、生成物不可读。

**(6) 混合与分层：成熟项目的共同答案。** 没有一个大项目是“纯”的：`06-rim-rs` 的 `rimworld_sim` 只依赖 `thiserror/serde/serde_json`（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`），约 50 个 `sim/*.rs` 过程式 driver + 写死的 `Sim::tick` 顺序，Bevy 只在 `rimworld_app`；`16-veloren` 把在场实体交给 specs ECS、把全图 NPC 交给非 ECS 的 `rtsim` 表（`16-veloren:rtsim/src/lib.rs:56`、`:162`）；`23-thrive` 局内 ECS、物种/生态 OOP、编辑器 Command 模式四层各用所长。**范式选择是按子系统，不是按项目。**

### 2.2 三个必须分开回答的问题

项目群中关于“ECS 还是 Actor 还是 OOP”的争论，大半源于把三个正交问题混成一个：

1. **存储问题**：状态放哪、怎么迭代、怎么序列化？→ 自研 SoA 列 + 分域列式表 + 世代句柄；还是 ECS 构件型；还是对象图。
2. **调度问题**：每刻按什么顺序执行、读写依赖怎么声明、何时分频/并行？→ 固定阶段表 + 启动期断言；还是声明式拓扑；还是 ECS 系统集。
3. **解耦问题**：模块之间怎么通信、外部输入怎么进来？→ 命令/意图队列 + 定向事件；还是直接互调；还是全局事件总线。

SS14 在问题 3 用事件做到极致，在问题 1 的查询上并没有赢；`06-rim-rs` 在问题 2 用写死顺序换来逐 tick 可对照；`02-gaia-maker`/`01-ashfolk` 在问题 1 用 SoA 换来缓存与可序列化。**《新世界盒》的裁决（D-03）：问题 1 选显式 SoA + 世代槽位 + 稳定 u64 ID；问题 2 选固定阶段管线 + `SystemId` 总表 + 启动期依赖断言；问题 3 选命令/意图队列 + 定向事件 + 延迟结构修改。** ECS 只作为问题 1 在表现层的实现（`wb_app` 的可见精灵/UI 实体）；Actor 只作为未来问题 3 在跨进程外围服务层的可选实现。

### 2.3 决策矩阵与《新世界盒》裁决

| 范式 | 小原型（<100 实体/20 系统） | 中等单机（WorldBox-like，1024²/数千具名） | 大规模/多人（万级在场/多端） | Web/WASM | 内容爆炸+Mod 任意组合 | 离线世界生成 |
|---|---|---|---|---|---|---|
| 显式 SoA 列 + 固定阶段 | ⚠️ 略重但可直接长成内核 | ✓ 首选 | ✓ 配分频/有序并行 | ✓ 线性内存友好 | ⚠️ 需类型登记簿/宏 | ✓ |
| 运行时 ECS（hecs/bevy_ecs） | ✓ 上手快 | ⚠️ 仅在场实体可选子域；内核不用 | ✓ 若组件组合爆炸 | ⚠️ 包体/迭代序 | ✓ 首选 | ✗ 不必要 |
| Actor（消息邮箱） | ⚠️ 概念先行 | ✗ 每实体 Actor 成本不可控 | ✓ 仅外围服务/联机会话 | ⚠️ 单线程可用 | ⚠️ 需 trait 插件化 | ✗ |
| OOP 对象图 + 工厂 | ✓ 最快 | ⚠️ 需无全局单例 + 显式 World 上下文 | ⚠️ 并行与测试是债 | ✗ 引擎类型泄漏 | ⚠️ 靠数据工厂 | ⚠️ 可 |
| 组件组合树（DwarfCorp/DF 式） | ✓ | ⚠️ 查找靠遍历 | ✗ | ⚠️ | ⚠️ | ✗ |
| 编译期组件拼装 + 代码生成（12 式） | ⚠️ 构建复杂度高 | ✓ 封闭实体种类 + 多横切表示时划算 | ✓ 协议/IO/迁移自动生成 | ⚠️ | ✗ Mod 不能运行时加组件 | ⚠️ |
| 数据驱动管线（内容 + 查表） | ✓ | ✓ 必配 | ✓ 必配 | ✓ | ✓ 必配 | ✓ 必配 |
| 沙箱脚本 VM（Lua/WASM） | ✗ 过早 | ⚠️ 可选，仅低频决策点 | ⚠️ 需 fuel/确定性/版本 | ⚠️ WASM-in-WASM 成本高 | ✓ 数据之上的一层 | ✗ |

**重访触发条件（照抄专题 04 冲突 1 / 研究稿 §1.1 的三条，不命中不摇摆）**：① 单步 > 4 ms 且 profiler 显示 ≥30% 耗在“多列满载 SoA 的无效读写”；② 出现必须由内容包动态增删组件种类的需求（Mod 新实体类型 > 50 种且字段各异）或系统数 > 200 且查询组合爆炸；③ 需要第三方 AI 模块以内核系统方式挂接，或进入多人预测回滚需要按 tick 回滚组件集合。任一命中先做 1–2 周 `hecs`（仅“在场实体子域”）对照原型并写回决策笔记。

### 2.4 版本 A/B/C 权衡：内核骨架

| 方案 | A：显式 SoA + 阶段管线（选定） | B：运行时 ECS 作内核数据库 | C：Actor 内核 / 编译期拼装 |
|---|---|---|---|
| 最强论据 | 严格按槽位/ID 迭代、每列可独立序列化/位压缩、无宏魔法、可直接接零分配计数分配器；`02-gaia-maker`、`01-ashfolk`、`06-rim-rs` 三个独立项目验证 | 组合表达力最强：新能力 = 新组件 + 新系统；SS14 撑起 1,100+ 内容系统、11,537 原型；Thrive 用生成时间表跑出 150 细胞/10 物种 60 FPS | Actor：`19-citybound` 用 kay 交付了规划—交通—家庭完整玩法；拼装：`12-mindustry` 用 48 组件撑起 498 方块，IO/同步/迁移全生成 |
| 代价/失败条件 | 新实体类型要改列定义与登记簿；查询自己写；“注册点分散”（Ashfolk 教训）靠类型登记簿+校验门缓解 | 仲裁要求全序而 `bevy_ecs` 的 `MultiThreadedExecutor` 允许乱序、archetype 迭代不按稳定 ID；ECS 组件列无统一迁移路径；绑 Bevy 的 ~4 个月破坏节奏；SS14 查询仍是字典枚举说明不自动提速 | 每实体邮箱在万级个体下消息量爆炸；Citybound 自己把车放回值数组；拼装要求实体种类封闭、运行时不能加组件、生成物不可读 |
| 适用边界 | 实体种类封闭、以列更新与全量持久化为主、确定性/回放为硬要求 | 组件组合爆炸、第三方 Mod 以新组件+新系统挂接、在场实体高频增删且需组件级回滚 | Actor：低频事务对象/跨进程服务；拼装：核心团队封闭枚举 + 多份必须同步的表示 |
| 结论 | **选定** | 只作“在场实体子域”重访备选；`wb_app` 的视图层用 Bevy ECS | Actor 只留外围服务；拼装思想用 Rust 宏/derive 局部映射，不引入运行时 ECS |

---

<!--PART2-->
