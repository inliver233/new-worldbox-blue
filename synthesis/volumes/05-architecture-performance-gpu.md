# 第 05 册：架构范式、性能、并发与 GPU

> 分册定位：把专题 04（架构范式）、05（模拟循环与调度）、11（性能、并行与 GPU）、14（联机与网络同步）的结论，连同专题 03（CPU/GPU 边界）与 12（确定性分级）的相关裁决，融合成一册“架构师 + 性能工程师”可直接开工的手册：回答内核长什么样、crate 怎么切、线程怎么摆、内存怎么算、基准怎么跑、GPU 放在哪、联机接口预留什么。
>
> 证据口径：本册以 **`CONTRACTS-R0.md` v0.3.1（2026-12-18，M-09 批量裁决勘误）为唯一权威**，字段/`SystemId`/阶段/分频/crate/预算/类型一律写 `〔R0:…〕` 引用（如 〔R0:C-01/H-03〕、〔R0:C-02/SYS-0010〕、〔R0:C-03/TYPE-15〕、〔R0:C-04/STG-4P〕），不另起偏移/编号/数值；v0.3 要点：`FreqSpec` 补 `sym`/`enabled`（`INTEGRATE`/`EVO` 默认 `enabled=false`）、`C-04/PATH-01` 路径固定工作量配额、`C-03/NET-01` 锁步门控/按档快照上限、`C-01/INV-09` 懒分配层哈希规范化、确定性分级统一写 `DetL1/DetL2/DetL3`（模拟档位 `LOD0–LOD3`、测试层 `T0–T9`）、`R0-DEC-14…21`。其余裁决见 `CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、D-01/D-02/D-03/D-04/D-09/D-10、C-03、R0-DEC-01…21）与 DR-04 数字状态戳。正文数字带戳：`【代码事实】`＝被调研项目源码常量/结构；`【原型实测·开发机】`＝`synthesis/blueprint/prototype-results.md` 的 sim-core（EV-P01…P16）/render-demo（EV-P17…P24）/script-bench（EV-P25…P28）等原型（i7-12700H/20T·Win11 或 RTX 3060 Laptop，3 次取中位；`[原型未迁移]` 表示未附 fixture+test+差异说明，不作验收阈值）；`【报告估算】`＝报告作者算术估算；`【推算】`＝本册基于已核验数据的推算；`【设计/推算】`＝按〔R0:C-04〕冻结但尚未实测的设计目标。三层数字来源（〔R0:C-04 引言〕）：预算数字与分配唯一权威＝R0 `C-04`；实测数字与口径唯一来源＝`PERF_BUDGET.md`（现行 v1.1，已落盘）；`evidence-ledger.md` 现行 v1.2（§7.2 已登记 EV-P01…P35）是唯一实测台账，13 章为基准执行/引用 owner。
>
> 术语：统一使用 `synthesis/TERMINOLOGY_GLOSSARY.md`——逻辑刻（tick）、渲染帧（frame）、固定步长、双时钟、倍速、分频更新、错峰、时间轮、命令队列、定向事件、活跃集、帧预算、工作（Job）/任务（Task）/预留（Reservation）、流场（FlowField）、影响图（InfluenceMap）、`DetL1–3`（旧称 L1/L2/L3）确定性等级、主机排序锁步、Epoch 等。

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
| R6 | **四类队列各司其职**：`Command`（外部输入，`Issuer` 承载来源，可校验/回放）、`Intent`（实体级白名单提案，裁决提交）、`Job`（NPC 派活+预留）、`ScheduledOp`（时间轮定时）；不得混用 | 专题 04 §P2；专题 05 §P3；`13-widelands:src/logic/game.cc:850`、`:1039` | 命令与工作混在一起，回放/审计/限速全乱 |
| R7 | **定向事件优先、广播最后**：内部离散变化按收件人分发；结构修改走 `DeferredOps`（spawn/kill 队列）；事件处理器缓存到处理器数 >30 再上分发表 | 专题 04 C04-4/§P3；`14-space-station-14:.../EntityEventBus.Directed.cs:533`、`:562`；`23-thrive:src/general/base_stage/WorldSimulation.cs:447` | 更新中增删实体、迭代器失效、不可确定顺序 |
| R8 | **只读阶段固定分区并行 + 按序合并**：并行仅限阶段 2（按 chunk）/3/4（按 `id % PARTS`，PARTS=16）；写目标固定分区、读旧/只读输入、合并按分区升序再 `OrderKey` 全序；禁 `&mut World`、禁并行浮点归约 | 专题 11 C6/§P3；`17-project-alice:src/gamestate/system_state.cpp:4957`、`:5135` | 写-写竞争、结果随线程数变化、偶发错误结果 |
| R9 | **工作量预算而非墙钟**：进入裁决/哈希/回放的系统，其完成 tick 由固定节点数/条数/瓦片数决定；墙钟只做遥测与展示层守卫 | 裁决 D-10 扩展；专题 11 冲突 5；`16-veloren:common/src/astar.rs:53`（固定迭代） | 同一存档在快/慢机不同 tick 完成 → 回放/联机分叉 |
| R10 | **零分配门禁**：`step()` 路径禁堆分配、禁 `String/format!/HashMap 新建/Box<dyn>`；`Scratch` 随 `World` 预分配；debug 计数分配器断言 `alloc_per_step.p95 == 0` | 专题 11 C9/§P8；草案 13 §6.3；`20-powder-toy:src/simulation/Simulation.cpp:1995` | 帧时间尖峰、缓存局部性崩坏 |
| R11 | **GPU 仅视觉层、CPU 权威**：权威 CA/元素层/实体状态只在 CPU，可序列化、可回放；GPU 只做渲染、光照、视觉粒子/水面/烟/热浪与覆盖层，派生表示必须能从 CPU 状态重建 | A-02；专题 03 冲突 1；专题 11 C8；`22-sands-of-rust:shaders/compute.frag:72`（反面）、`21-sandspiel:js/fluid.js:802` | 存档/回放/查询不可得；跨 GPU 浮点不一致 |
| R12 | **LOD 只看持久模拟状态、不看镜头**：模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3；旧称 L0–L3）由模拟状态决定并随存档保存；回放/联机锁定同一档位；渲染 LOD 另有一套（仅渲染 LOD 可随镜头），只影响画面 | C-03；D-02；专题 05 冲突 05-2；`06-rim-rs:crates/rimworld_sim/src/camera.rs:84`（反例） | 镜头一挪结果就变，无法回放 |

> 说明：R9 与 D-10 “性能数字以 PERF_BUDGET 为唯一来源”不冲突——D-10 管数字来源与状态戳，R9 管预算的语义单位（工作量 vs 墙钟）。两者合并表述为：**逻辑预算用工作量单位，墙钟只做 trace 遥测与 UI 守卫；墙钟毫秒只是验收目标/降级触发阈值（〔R0:R0-DEC-13〕、〔R0:C-04 引言〕），所有预算数字必须带状态戳并回引 PERF_BUDGET/EV-P**。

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

## 3. 模拟内核结构：显式 SoA + 世代槽位 + 固定阶段 + 定向事件/命令队列

### 3.1 三层混合存储与类型登记簿

内核存储分三层（研究稿 §1.1；专题 11 §C1）：

1. **场层**（`wb_world`）：分块 SoA 数组，块边长 `CHUNK = 32`（每块 1024 格；热层块 `ChunkHot`＝16 KiB；1024² = 1,024 块；2048² = 4,096 块）（〔R0:C-01/K-01〕）。每格热层 `TerrainBase` 固定 16 B、零填充、无隐式 padding（〔R0:C-01/K-04〕、〔R0:C-01/H-01…H-12〕）：`biome u8 @0, resource u8 @1, elev i16 @2..3, water u8 @4, moist u8 @5, temp i8 @6, veg u8 @7, tree u8 @8, flags u8 @9, flow_dir u8 @10, state u8 @11, owner u32 @12..15`，编译期断言 `size_of::<TerrainBase>() == 16` 且 `align_of == 4`（〔R0:C-01/INV-01〕、〔R0:C-04/GATE-01〕）。`state` 位 1:0 火（0 无/1 燃烧/2 焦土）、位 3:2 冰（0/1 薄/2 厚）、位 7:4 演替阶段 `stage`，为火/冰唯一权威（〔R0:C-01/STATE-01…03〕）；`flags` 位 0 FRESH、1 BRACKISH、2 SNOW、3 BRIDGE、4 SPARE4、5 ROAD、6 LAKE_OUTLET、7 SPARE7，不再放火/冰位（〔R0:C-01/FLAG-*〕）；`flow_dir` 位 4..0 为河流等级 `flow_level`（0 表示无下游、方向位清零），位 7..5 为下游方向（0–7），禁止 `8<<5` 溢出写法（〔R0:C-01/H-10〕、〔R0:C-01/H-10A〕）；`river_flow` 已删除、由 `flow_dir`+`RiverClass` 派生（〔R0:C-01/D-02〕）。暖层：`EcoDynamic` 64×64 懒分配、基础 2 B/格（`grazed`+`recover`；可选第三字节 `aux` 默认不分配），最坏 3 B/格（〔R0:C-01/W-01〕）；`Burns`、`HeatSources` 为稀疏表（〔R0:C-01/W-04/W-05〕）。元素层 `ElemChunk` 32×32 懒分配、4 B/格持久（`kind u8 + aux u8 + temp_cx10 i16`，4 KiB/块）＋瞬态 `moved [u64;16]`＝128 B/块（不入档、不入每格预算）（〔R0:C-01/W-02〕）。`shadow`（1 B/格派生）、有效温度/季节项、`corner_elev`、`NPP`、`territory.dist` 均为派生不入热层（〔R0:C-01/D-01…D-06〕）。新增每格字段必须先改 R0 §1 并递增版本、过 `size_of`/`offset_of` 断言。
2. **实体层**（`wb_sim`）：**分域列式表**——`Roster`（人）、`Fauna`（动物）、`Items`、`Jobs`、`BuildSites`、`Vessels`、`Sites`、`Squads` 等，每表是并列的 `Vec<T>` 列；**稀有组件放旁表**（`MythState`、`BeliefStore`、`Wound`、`Inventory`、`Pregnancy`），用“槽位→稠密行”的稀疏映射 + 存在位图。热字段列式，冷/稀有组件按需挂载，避免“给每只鹿背上 `MythState`”。
3. **视图层**（`wb_app`/`wb_render`）：Bevy ECS 只做可见精灵、UI、输入、相机与插值，从只读快照/差量同步；`wb_app` 维护 `EntityId(u64) → bevy::Entity` 映射，不可见即 despawn。表现层不能存权威玩法状态。

**类型登记簿（Type Registry）是唯一真源**（研究稿 SA-04；回应 baseline C-07/C-08）：所有内容/结构类型、SoA 列、事件、`SystemId`、RNG 用途（salt）在一处登记，字段含“结构名 / owner 文档 / 字段 / 类型 / 位宽 / 引入版本 / 是否入档 / 是否入哈希”。`SystemId(pub u16)` 全表共 74 行（核心 73 + Mod 区间 `0x8000–0xFFFF`）见 〔R0:C-02/SYS-*〕：`0x0000` 保留非法、核心 `0x0001..=0x7FFF`、Mod `0x8000..=0xFFFF`（按 `(topo_layer, mod_id)` 分配并随存档段 17 `mods` 与 `content_hash` 保存）；`BATTLE` 已拆为 `COMBAT`（0x0052，阶段 6）＋`WAR`（0x006B，阶段 7），旧名映射见 〔R0:C-02/ALIAS〕；`WIND`（0x008B）、`IGNITE`（0x008C）、`SPAWN`（0x008D）、`PATH_TIE`（0x008E）、`RUMOR`（0x008F）、`CONTENT_GEN`（0x0090）、`DOOM`（0x0091）、`RELATION`（0x0092）、`MOOD`（0x0093）、`REPRO`（0x0094）为 v0.2 补登；`SCRIPT`（0x0004）为**保留未启用**（`wb_script` 保留名、不创建，只留 `wb_api` 端口）。`freq.ron` 与总表的一致性（`sys` 存在、`phase` 等于归属阶段 1..=8、周期系统至少 1 条 `FreqSpec`、`budget` 指向 `BUD-*`、无重复）由加载期与 CI 双重校验（〔R0:C-02/SYNC〕）。登记簿驱动三件产物：列访问器/默认值/文档（可手写或宏生成）、加载期引用校验、存档字段清单。

### 3.2 `Table<T>`、`Handle`、`PermId` 与槽位策略

**双轨身份**：对外（事件、档案、存档引用、跨 LOD 档、跨模式）永远用**单调发放的 `u64` 永久 ID**（0 保留；`PersonId/AgentId/ItemId/JobId/BuildId/EventId`）；对内热循环用 **`Handle { idx: u32, gen: u32 }`（8 B）**或 `u32` 槽位 + 校验世代。永久 ID 永不复用；槽位复用时 `gen + 1`，旧句柄 `get()` 返回 `None`。`gen` 理论回绕（2³² 次复用）写入类型文档并在 debug 断言检查。

```rust
// wb_core/src/handle.rs（研究稿 §2.1）
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct Handle { pub idx: u32, pub gen: u32 }
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct PermId(pub u64); // 0 保留

// wb_sim/src/table.rs：分域列式表的公共骨架
pub struct Table {
    alive: BitSet,          // 每槽 1 bit
    gen: Vec<u32>,          // 槽位世代
    perm: Vec<u64>,         // 槽 → 永久 ID（0 = 空）
    free: Vec<u32>,         // 空闲槽栈（LIFO，确定顺序）
    id_to_slot: FxHashMap<u64, u32>, // 只按 key 查，绝不迭代进入裁决顺序
    hot_cols: Columns,      // 位置/需求/动作/意图/工单/标志…（并列 Vec<T>）
    side: RareSideTables,   // 稀有组件旁表
}
```

**删除策略的两案**：草案 02 §3.2 采用“末槽填洞 + 同函数同步 `id_to_slot`/空间桶链/调度队列/脏标志”。研究稿 §2.1 推荐**热表不搬移槽位**：删除只清 `alive` 位并进 `free` 栈，槽位不动；`alive` 比例低于 50% 时在阶段 8 做一次**压实（compaction）**并重建 `id_to_slot` 与所有引用；外部引用一律永久 ID。本册采用后者（延迟压实），原因是：① 同 tick 内任何句柄保持稳定，便于并行与调试；② 避免“漏同步某一处索引”这类前作 P03/P04 教训；③ 代价（压实成本与槽位空隙）由阶段 8 分摊且可测。压实顺序固定（按永久 ID 升序重排），并写入存档字段 `next_perm_id` 与 `alive` 位图。

**删除唯一入口 `kill_entity`**（研究稿 §2.6）：① 死亡事务（一具尸体一次，持有物走 `custody::transfer`）；② 释放所有 Job/目的地/在途预留；③ 从空间桶覆盖层移除、清活跃位、把时间轮中旧到期项标失效；④ 记 `Event::Death` 与账本、写个人史冷页；⑤ 清 `alive`、入 `free` 栈。出生/投放走 `DeferredOps::spawn`，在阶段 6 末或阶段 8 分配槽位并广播 `Spawn` 事实。

### 3.3 固定阶段管线与四类队列

**8 阶段管线 + `Publish` I/O 子步**（〔R0:C-02/STAGE-01…08、STAGE-IO〕；阶段数一律按 R0 口径）：

| # | 阶段枚举（R0 §2.1） | 名称 | 并行 | 允许工作与写入者 | 主要输出 |
|---|---|---|---|---|---|
| 1 | `Phase::Command` | 命令 | 否（按 `seq` 串行） | 命令去重/epoch 作废、神力/编辑命令、时间轮 `pop_due`、延迟命令入队 | 命令日志、回执队、待应用命令 |
| 2 | `Phase::Environment` | 环境 | 按空间块（rayon，各写各的脏格）；2b 独立子步 | 2a 火/水/气候/天气/灾害/植被/生态地表；2b 元素与粗格空气/热场；非活跃块积分 | 热层/暖层脏格、元素层、`Burns`、气候场、`dirty` |
| 3 | `Phase::Perception` | 感知 | 是（按分区，只读→分区缓冲） | 空间桶/视线/听觉/事件线索→`Cue/Observation`；Belief 更新 | 分区 `Cue/Observation` 缓冲 |
| 4 | `Phase::Planning` | 规划 | 是（按分区，只读→分区缓冲） | 效用/Job 选择、转向、路径请求消费（预算内）、脚本决策边界（端口预留，`wb_script` 保留不建） | 分区 `Intent` 缓冲、路径请求进度 |
| 5 | `Phase::Adjudicate` | 裁决 | 否（串行，`OrderKey` 全序） | 可行性/冲突/抢占/目标占用检查；`OrderKey(tick, phase, priority, id)` | 裁决后的 `Intent`/命令队列 |
| 6 | `Phase::Move` | 移动/保管/战斗 | 否（串行） | 位置提交、`custody::transfer`、工单执行提交、战斗与死亡事务、`DeferredOps` 应用 | 已提交事实、回执、实体表变更 |
| 7 | `Phase::Cycle` | 周期 | 否（内部可按分区/聚落并行，写者唯一或分区隔离） | 分频系统：生态 4/植被 10/家庭 8/聚落 16/经济与政权 40/季节 100/年 400 等 | 派生量、议案、市场、外交/战争、忠诚、结算事实 |
| 8 | `Phase::Event` | 事件 | 否 | 事实归档、编年史、统计、哈希、快照差量编码；末尾 I/O 子步 `Publish` | 事件日志、`FrameDelta`、存档触发、发布快照 |
| — | `Publish`（I/O 子步 `C-02/STAGE-IO`） | 发布 | 主线程/视图线程读 | 只发脏 ID/三缓冲差量；可并行于下一 tick 的模拟（只读快照） | 视图快照、`FrameDelta` |

**阶段边界规则**（〔R0:C-02/STAGE 边界规则〕）：① 阶段 3/4/6 禁止增删实体，派生/销毁写 `DeferredOps`，阶段 6 末或阶段 8 统一应用；② 阶段 6 的提交在阶段 7 可见，阶段 7 只读“本步已提交事实”；③ 阶段 2 并行为块级“只读上一 tick 完整状态→写本块新值”，块间不共享写目标；阶段 3/4 按固定分区并集合并；④ 任何阶段不得读渲染镜头；⑤ `Publish` 不是第 9 个模拟阶段，`FreqSpec.phase_in_step` 只取 1..=8。

> **预算口径（〔R0:C-04/STG-*〕、〔R0:R0-DEC-09〕；旧 PB 九行 deprecated）**：1024² 默认档单步上限 4.00 ms（P95，P99≤8 ms）；“常规负载”各阶段典型之和 **2.32 ms**（留约 1.68 ms 给同 tick 峰值/抖动），“峰值负载”之和 **4.00 ms**。8 阶段（+Publish）：1 Command 0.02/0.05；2 Environment 0.55/1.10（其中 2a 0.30/0.60、2b 0.25/0.50）；3 Perception 0.40/0.70；4 Planning 0.50/0.80（`4u` 0.20/0.30 ＋ `4p` 0.30/0.50）；5 Adjudicate 0.15/0.25；6 Move 0.25/0.40；7 Cycle 0.20/0.30；8 Event 0.10/0.15；Publish 子步 0.15/0.25（常规/峰值，单位 ms）。**PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫，常规按 0.20–0.40 ms 摊销；规划峰值 0.80＝0.30+0.50、常规 0.50＝0.20+0.30；2b 0.50 已纳入 2a+2b＝1.10（峰值）**；CA 全图扫描最坏 1.79 ms（EV-P01）/2048² 7.74 ms（EV-P02）**禁止作为常态**。旧 PB §3.3/草案 13 §1.4 的九行（含 planning 1.00、commit 0.60、cycles 0.40、publish 0.40 等）仅作历史对照，不再引用。512²/2048² 峰值分别为 2.00/8.00 ms（〔R0:C-04/STG-SUM〕）。

**四类队列的类型边界**（专题 04 §P2；术语 T10/T33/T90/T11）：

```rust
// TYPE-15 Command / Issuer（〔R0:C-03/TYPE-15〕；唯一世界写入口；来源由 Issuer 承载）
pub struct Command { pub seq: u64, pub commit_tick: Tick, pub issuer: Issuer, pub kind: CommandKind }
pub enum Issuer { Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay }
// TYPE-14 Intent（〔R0:C-03/TYPE-14〕；实体级内部提案，只在阶段 5 提交；白名单）
pub struct Intent { pub actor: PermId, pub kind: IntentKind, pub target: Option<TargetRef>,
                    pub priority_class: u8, pub deadline_tick: Tick }
pub enum IntentKind { Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal }
// TYPE-16 CommandBatch（〔R0:C-03/TYPE-16〕；主机排序后广播，也是回放日志素材）
pub struct CommandBatch { pub head: BatchHeader, pub commit_tick: Tick, pub cmds: Vec<Command> }
pub struct BatchHeader { pub world_id: u128, pub epoch: u64, pub seq: u64, pub prev_seq: u64,
                         pub from_tick: Tick, pub to_tick: Tick, pub data_hash: [u8; 32] }
// Job / 预留（owner 07；〔R0:C-03/TYPE-31〕）与时间轮 ScheduledOp（〔R0:C-02/WHEEL-01〕）
pub struct Job { pub id: JobId, pub actor: PermId, pub kind: JobKind, pub stage: Stage,
                 pub reserves: SmallVec<[ResId; 4]> }
pub struct ScheduledOp { pub due_tick: u64, pub category: u8, pub serial: u64, pub kind: TimedKind }
```

约束：`Command` 只由 `wb_sim` 的 `Phase::Command`（阶段 1）按 `seq` 去重、按 `epoch` 作废后消费，是唯一世界写入口；单机 `Issuer::Local`、`commit_tick = 当前 tick`，联机 `Issuer::Player(peer)`/`Mod`/`Narrative`、`commit_tick = host_tick + D`（`D` 可配 1–4、默认 2；〔R0:C-03/NET-01〕）；**来源（Local/Player/Mod/Narrative/Replay）只由 `Issuer` 承载，`CommandKind` 只表示动作/负载种类，不得再用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源**（〔R0:C-03/TYPE-15 注〕；23 章 §2.2 现行写法：`Player(..)`/`Mod(..)`/`Narrative(..)`/`Net(..)` 是负载类而非第二套来源）；不得新增 `Issuer::Host`——排序者的会话控制命令（`Pause/Step/Speed/SetReplayMarker`）由排序者以 `Issuer::Player(host_peer)` 产生并广播（23 章 §2.2）。`Intent` 是实体级白名单提案（与原生 AI 走同一 `can_*` 与 `OrderKey` 裁决），只在阶段 5 提交，规划阶段可并行写入分区私有缓冲；客户端会话层的 `IntentEnvelope` 是 `wb_net` 内部消息（23 章 §2.2），不要与实体级 `Intent` 混淆。`Job` 由调度员发布并由预留表互斥（`RESERVE_TTL=400`、16 tick 巡检、`(owner, job_id)` 对称释放；〔R0:C-03/TYPE-31〕）；“到期触发”只表达为 `ScheduledOp`（4096 桶时间轮，段 16C 重建），不是事件总线；四者各有独立 ID 命名空间，不混用（专题 04 §P2；术语 T10/T33/T90/T11）。

**所有外部输入单一入口**：UI、网络、脚本、AI 外部工具、LLM 提案都只能构造 `Command`，经 `can_*` 校验后由模拟执行；非法只记账不崩世界。依据：`13-widelands:src/logic/game.cc:850`、`:1039`；`17-project-alice:src/gamestate/commands_containers.hpp:11`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`。

### 3.4 定向事件、广播与结构修改

**分层规则**：① 模块间离散变化用**定向事件**（明确收件人/组件组合），如 `RaiseLocalEvent<T>`；② 一对多通知（统计、成就、UI、日志、叙事）才用广播/订阅；③ 本 tick 内不应立即触发的副作用（可能重入的）走 `QueueLocal` 延迟到 tick 末；④ 外部可见的事实用 `EventLog/Fact`（只追加、可进编年史与回放），与内部事件分开，避免内部事件泄漏为公共 API。

**实现路径（先简后繁）**：系统数 <30、组合少时，直接按阶段调函数或 `match` 分发；当“处理器 × 组件组合”增长到需要缓存时，再引入 SS14 式分发表：启动期注册 `subs[(comp_idx, event_idx)]` 并按 `Order` 稳定排序 + 拓扑校验（冲突/环启动期抛错）；首次对某 `(archetype, event)` 触发时收集该组合的处理器并按 `Order` 稳定排序缓存到不可变表，分发时逐条现取组件并跳过已删除者（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；`EntityEventBus.Ordering.cs:14`）。复杂度的含义是：首次 `O(|comp|·k·log k)`，之后每次 `O(k')`；内存 `O(A·Et)` 随构件型与事件种类稀疏增长。事件顺序的声明式拓扑（`UpdatesAfter/Before`，`EntitySystemManager.cs:244`）我们只在“Mod 需要插入系统”时启用；内部阶段表固定，`reads/writes` 在 debug 构建断言冲突（专题 05 冲突 05-7）。

**更新期禁结构修改**：阶段 3/4/6 需要派生/销毁实体时写入 `DeferredOps { spawns, kills }`，在阶段 6 末或阶段 8 统一按永久 ID 排序应用（`23-thrive:src/general/base_stage/WorldSimulation.cs:447`、`:822`；专题 04 C04-7）。`Spawn`/`Death` 事实在应用后同 tick 可见（下一阶段可读），但渲染快照在 tick 边界发布。

### 3.5 可施工的 crate / 模块结构与依赖边界

依赖模型不是草案 02 §2 的单链箭头（`wb_app → wb_render → wb_save → wb_sim → …` 暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`，已被 D-03/C-06 否决），而是**分层表 + 一个纯类型契约 crate `wb_api`**：

**crate 计数口径（〔R0:C-03/CRATE-*〕、〔R0:R0-DEC-03/04〕）**：**13 个 active crate**（`CRATE-01..05`、`CRATE-07..14`）＋**1 个保留名**（`CRATE-06 wb_script`，不创建）＝14 个编号；**无 `wb_engine`/`wb_replay`/`wb_testkit` 独立 crate**；`wb_ui` 不是独立 crate（UI 在 `wb_render::ui`/`wb_app` 插件）；`wb_data` 名称冻结（不采用 `wb_content`）。

| 编号 | crate | 层 | 职责 | 允许依赖（直接） | 禁止依赖/边界 | 关键契约/内容 |
|---|---|---|---:|---|---|---|
| `CRATE-01` | `wb_core` | L0 | `Tick`/`Handle`/`PermId`/`SystemId`、`splitmix64`/PCG32/xoshiro、`derive_seed`、整数定点、`blake3` 包装、`OrderKey`、固定大小容器 | 仅 `std`/`core`（+哈希/序列化基础库，不含引擎） | 任何领域 crate、引擎、网络、存储、IO | 无全局可变状态；`SystemId` 总表；`derive_seed(seed, sys, entity, tick, salt)` / `stream(seed, sys, entity, tick, salt)`（salt 固定标签、非计数器；〔R0:C-02/HASH-01〕） |
| `CRATE-02` | `wb_api` | L1 | 稳定纯类型契约：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent`、`Command`/`CommandBatch`、`StateHash`、`SnapshotSource`、`SaveSectionProvider`、`HookHost` | `wb_core` | 一切引擎/网络/存储/模拟实现 crate；不得出现 `bevy_*`、`wb_sim` 类型或可变世界引用 | `WB_API_VERSION` 只增不改；`C-03/TYPE-01…22`；无 `serde` 直接依赖要求（由实现侧兼容） |
| `CRATE-03` | `wb_data` | L1 | 内容 schema/注册表（`CreatureDef`/`SpeciesPrototype`/`RuleDef`/`Reaction`/`PowerDef`/`BiomeDef`/`good`/`recipe` 等）、`validate()`、`data_hash`、`freq.ron` 解析、原型库；**I-02 B0 数据机制**：离线工具（数据表/脚本/可选回归或进化调参）优化 5–32 维线性权重/参数向量后**固化为可读 RON 表**（`weights.ron`/`RuleDef` 扩展；每条权重对应命名考虑项并可输出“理由”，可解释），运行期由**纯 Rust 确定性函数**求值（整数/Q12 或受控浮点＋派生种子），无推理框架/神经网络运行时、无新 crate；失败/缺省回退规则 AI；B1/C deferred、D rejected；与 I-01 数据 DSL 共用加载/校验/`content_hash`（〔R0:C-03 §3.1.1 I-02〕；〔R0:C-02/HASH-01〕）；I-03 P0/P1 内容诊断/未读字段审计/稳定内容 ID/`content_hash` 分层/闭集 Patch | `wb_core`、`wb_api` | 不依赖 `wb_world`/`wb_sim`/`wb_render`；加载期不持世界；名称冻结 `wb_data` | `PrototypeId`（namespace:name/内容哈希）；`schema_version`；加载阶段 0–5 |
| `CRATE-04` | `wb_path` | L2 | A* poll、流场、8×8 CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存 | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_world`**（以 `PassGrid` 只读适配解耦）；不直接写世界；不依赖渲染/模拟 | `PathQueue`（固定工作量配额见 `C-04/PATH-01`）；`Unknown ≠ No`（未知不是不可达，失败也进冷却）；请求调度与退避 |
| `CRATE-05` | `wb_world` | L2 | `TerrainBase`/`ChunkHot`/`ChunkWarm`/`EcoDynamic`/`ElemChunk`、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`shadow`、`wb_world::elem`（19 元素层） | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim`、`wb_path`、`wb_save`、`wb_render`、`bevy_*`；不读镜头；不得反向依赖实体表 | 〔R0:C-01〕字段注册表；每格 16 B 与 `size_of` 断言；`Chunk.revision`、`SimMode`、`last_tick` |
| `CRATE-06` | `wb_script`（**保留名，不创建**） | — | 保留名；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/事件订阅点 H01–H19）；I-01 B adopted，C-lite/D deferred | 若未来重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | **当前不存在该 crate**；不得出现在 `wb_sim`/`wb_app`/`wb_headless` 依赖；不直接改世界、不持实体引用、不进每 tick 核心循环 | 端口语义仅保留 `Observation`/`Intent`/`HookHost`（I-01 B adopted、C-lite deferred），非现行接口 |
| `CRATE-07` | `wb_mod` | L2 | Mod 清单/依赖图、内容 overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data` 编解码、SystemId 分配表、事务式启用 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim` 内部、`bevy_*`；不改世界 | 内容/规则哈希握手；冲突报告补丁 |
| `CRATE-08` | `wb_render` | L2 | Bevy 视图层：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染（`wb_render::ui`）、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（Bevy `=0.20.1`，〔R0:C-03/BEVY-01〕） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 无游戏逻辑；只读视图；`wb_ui` 非独立 crate |
| `CRATE-09` | `wb_sim` | L3 | 八阶段模拟内核：命令处理、环境/CA/元素、感知、规划、裁决、移动/保管/战斗、周期系统、事件；显式 SoA 列＋世代槽位＋稳定 ID；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data`（+`rayon`/`serde`/`thiserror` 经批准） | **不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；不直接做磁盘 IO/网络/LLM | `World`/`Sim` 显式参数；`step(&mut World, &mut Scratch, &Rules, &mut CommandQueue)`；永不持有全局 |
| `CRATE-10` | `wb_save` | L3 | 段 0–22 编解码、TOC/校验、压缩、迁移、`world_hash`/`PartsHash`/`StateHash`（经 `wb_api::SaveSectionProvider` 取段） | `wb_core`、`wb_api`、`wb_world`、`wb_data`（+`postcard`/`zstd`/`lz4_flex`/`blake3`） | **不依赖 `wb_sim` 实现**；不依赖 `bevy_*`；不调用模拟可变接口 | `saveVersion` + `migrate()`；段目录 0–22；不引入 bincode（墓碑版） |
| `CRATE-11` | `wb_net` | L3 | 传输抽象、会话、`CommandSequencer`、`SnapshotService`、消息编解码、Epoch 门控、重连 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部（快照经 `wb_api` trait）；**不得被 `wb_sim` 依赖**；不依赖 `bevy_*` | 只传 `Command`/`Delta`/`Event`/快照字节；`Epoch: u64` |
| `CRATE-12` | `wb_narrative` | L3 | 叙述层：`TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、`NarrativeScheduler`、模板 fallback；默认 feature 关闭 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部、`bevy_*`；只经 `wb_api` 通道与模拟交互；不持世界锁 | 永不回写世界；`Narrative` 进存档不进 `world_hash` |
| `CRATE-13` | `wb_app` | L4 | Bevy 应用装配：窗口、输入、UI、渲染装配、音频、线程桥、把可见档位实体映射为 Bevy 实体（ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`（启动/驱动单模拟线程）、`wb_save`、`wb_render`；按 feature：`wb_mod`/`wb_net`/`wb_narrative`（**不含 `wb_script`**） | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟 | `FixedUpdate` 驱动 `step`；`Update` 只做表现；`PermId → bevy::Entity`；暂停/倍速 |
| `CRATE-14` | `wb_headless` | L4 | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/生成与存档校验；`wb_headless bench` 唯一验收入口 | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`/`wb_narrative`/`wb_mod`（**不含 `wb_script`**） | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | 场景、金种子回放、`StateHash`、基准、差分对拍、`replay --compare-threads 1,8` |

**允许依赖图（箭头＝依赖，向下不可回指；〔R0:C-03/CRATE-15〕）**：

```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_* =0.20.1）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/mod）
（保留名 wb_script：不创建、不在依赖图中；未来重访通过后仅 wb_core+wb_api，由 wb_app/wb_headless 以 feature 注入）
```

**CI 禁止依赖门禁（`C-03/CRATE-15`、〔R0:C-04/GATE-02〕）**：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL；`cargo tree -p wb_render` 出现 `wb_sim`/`wb_save` 即 FAIL；`wb_script` 当前不得出现在任何 crate 的依赖（保留名门禁）；若未来创建，`cargo tree -p wb_script` 出现 `wb_sim`/`wb_world`/`wb_data` 即 FAIL。扩展能力（Mod/网络/叙事/钩子）由 `wb_app`/`wb_headless` 在启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入，`wb_sim` 不直接依赖它们。

**`wb_render` 内部模块草图**（专题 19/11）：`camera.rs`（自研像素相机 ~150 行，整数缩放 + 吸附）、`chunk_tiles.rs`（32×32 分块合并 mesh，共享角点，dirty mesh 重建）、`sprites.rs`（紧凑 `SpriteInstance` 48 B/实例与 y 行带排序）、`lighting.rs`（单 pass 2D 光照，1/4 分辨率累加）、`ui.rs`（`bevy_ui`）、`fx.rs`（模拟 `FxEvent` → 本地视觉粒子，不反写世界）。

### 3.6 单步骨架与 `wb_api` 契约草案

```rust
// wb_sim::step —— 单线程、固定 dt = 1/10 s（概念骨架，融合 06/02/17/23/14）
pub fn step(w: &mut World, sc: &mut Scratch, rules: &Rules, cmds: &mut CommandQueue) {
    let tick = w.tick;
    // Phase 1 Command：去重 seq / 校验 epoch → 应用玩家命令 → 时间轮到期项 → 延迟结构修改队列检查
    for c in cmds.drain_due(tick) {
        match w.api.validate_command(&c, rules) {
            Ok(intent) => w.intents.push(intent),
            Err(reason) => w.diag.reject(c, reason),       // 只记账，不崩世界
        }
    }
    w.timewheel.pop_due(tick, &mut sc.timed);              // 冷却/超时/自动存档/生长事件（绝对到期 tick）
    // Phase 2 Environment：活跃块精算（按块并行，读旧写新 swap）；非活跃块按相位积分；预算状态机切片
    environment::run(w, sc, rules);
    // Phase 3 Perception：只读世界+空间桶 → 各分区 Cue/Observation 缓冲（rayon 分区并行）
    perception::run_parts(w, sc, rules);
    // Phase 4 Planning：分区并行 效用/FSM/Job + 路径请求（只入队，不改世界；无脚本调用，wb_script 保留不建）
    planning::run_parts(w, sc, rules);
    // Phase 5 Adjudicate：按 (priority, kind_rank, target_id, actor_id) 全序串行合并 Intent → 写裁决队列
    adjudicate::commit(w, sc, rules);
    // Phase 6 Move：按裁决序提交移动/保管/战斗/死亡事务 → 应用 DeferredOps(spawn/kill)
    movement::commit(w, sc, rules);
    w.deferred.apply(w, sc);
    // Phase 7 Cycle：分频系统（生态4/植被10/家庭8/聚落16/经济与政权40/季节100/年400）只读本步已提交事实
    cycles::run_due(w, sc, rules, tick);
    // Phase 8 Event：事实归档、账本、Delta 脏 ID、StateHash、压实；（I/O 子步 Publish）发布只读帧
    events::archive(w, sc, rules);
    w.finish_tick();          // tick += 1，脏位清理，发布三缓冲句柄（Publish 为 I/O 子步，非模拟阶段）
}
```

- 来源：`06-rim-rs:crates/rimworld_sim/src/sim.rs:729`（固定顺序 `tick`）、`02-gaia-maker:src/planet/mod.rs:135`（唯一编排点）、`17-project-alice:src/gamestate/system_state.cpp:4937`（`single_game_tick`）、`23-thrive:src/general/base_stage/WorldSimulation.cs:447`、`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156`（`QueueLocalEvent`）；阶段名与边界见 〔R0:C-02/STAGE-01…08、STAGE-IO〕。
- 复杂度：`O(Σ_p (N_p·c_p) + I·log I)`，`I` 为本刻 Intent 数；`I log I` 用预分配缓冲与计数/基数排序压在裁决阶段峰值 0.25 ms 预算内（〔R0:C-04/STG-5〕）。
- 注意：并行只出现在阶段 2/3/4（及阶段 7 分区隔离内部）；阶段 1/5/6/7/8 串行唯一写者；发布快照必须在 tick 边界（`finish_tick` 后），`wb_save`/`wb_app` 只在锁外读取发布帧；`wb_script` 保留不建，阶段 4 的脚本入口只是 `wb_api` 端口预留。

**`wb_api` 的最小类型面（按〔R0:C-03/TYPE-01…22〕，示意）**：

```rust
pub const WB_API_VERSION: u32 = 1;               // 只增不改；公共字段只做加法
pub struct FrameDelta { pub epoch: u64, pub seq: u64, pub prev_seq: u64,
                        pub from_tick: Tick, pub to_tick: Tick,
                        pub dirty_chunks: Vec<ChunkDelta>, pub entity_changes: Vec<EntityDelta>,
                        pub fx: Vec<FxEvent> }   // TYPE-01/32/33；只含脏 ID
pub trait ViewSource {                           // TYPE-02：模拟→视图唯一只读入口
    fn snapshot(&self, tick: Tick) -> Arc<WorldView>;
    fn frame_delta(&self, since_seq: u64) -> Option<FrameDelta>;
    fn epoch(&self) -> u64;
}
pub struct PowerOp { pub power: PowerId, pub center: Cell, pub radius: u16,
                     pub target: Option<TargetRef>, pub strength: u16, pub aim: Aim,
                     pub params: [i32; 4] }      // TYPE-04；命令化、可预览/回滚
pub enum RefuseReason { OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown{ until: Tick },
                        TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges,
                        InvalidParams(&'static str), NotAllowedInState } // TYPE-07 封闭枚举
pub struct Command { pub seq: u64, pub commit_tick: Tick, pub issuer: Issuer, pub kind: CommandKind } // TYPE-15
pub enum Issuer { Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay } // 来源由 Issuer 承载
pub struct CommandBatch { pub head: BatchHeader, pub commit_tick: Tick, pub cmds: Vec<Command> } // TYPE-16
pub struct BatchHeader { pub world_id: u128, pub epoch: u64, pub seq: u64, pub prev_seq: u64,
                         pub from_tick: Tick, pub to_tick: Tick, pub data_hash: [u8; 32] }
pub struct Intent { pub actor: PermId, pub kind: IntentKind, pub target: Option<TargetRef>,
                    pub priority_class: u8, pub deadline_tick: Tick } // TYPE-14
pub enum IntentKind { Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal } // 白名单
pub struct Observation { pub self_view: EntityView, pub cues: SmallVec<[Cue; 8]>,
                         pub settlement: SettlementSummary, pub events: SmallVec<[EventRef; 4]>,
                         pub tick: Tick }        // TYPE-13 只读输入（端口预留）
pub struct StateHash { pub tick: Tick, pub world_hash: [u8; 32], pub parts: PartsHash } // TYPE-17
```

契约纪律（D-09/D-03；〔R0:C-03/TYPE-*〕）：`PowerOp` 命令化、可预览、可回滚（`PowerHandler::{preview,resolve,apply}` 共用纯 `resolve`）；`wb_api` 只依赖 `wb_core`、不依赖实现 crate；`CommandKind` 只表示动作类型，来源由 `Issuer` 承载（不得用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源）；`Intent` 白名单与原生 AI 走同一 `can_*` 与 `OrderKey` 裁决；`Observation`/`Intent`/`HookHost`/H01–H19 为 `wb_script` 保留端口（I-01 B adopted，C-lite deferred）；`wb_app` 只经 `ViewSource`/`Command` 拿帧与发命令；新增字段走版本化与 `wb_api` 兼容测试。

---

## 4. 时间与调度：10Hz 单线程确定性 + 双时钟 + 倍速

### 4.1 双时钟与倍速：只多跑 tick，绝不放大 dt

**固定常量**（裁决 DR-05 + 专题 05）：`TICK_HZ = 10`、`TICK_MS = 100`、`DAY_TICKS = 240`（仅光照/HUD 日）、`YEAR_TICKS = 400`（季节/生日/收成，1 年 = 400 刻 = 40 世界秒）、`DAY_TICKS` 与 `YEAR_TICKS` 不挂钩，月结可按 `slot = hash(region_id) % 40` 摊到 40 刻。

**双时钟**：世界钟 `tick: u64`（唯一规则时间轴）与世界秒/年由整数派生；墙钟只在 `wb_app` 用于输入采样、插值、动画与“本帧最多跑几步”的门控。倍速实现按专题 05 §P1 的融合方案：

```rust
pub const MAX_TICKS_PER_ADVANCE: u32 = 40;      // 01 的批上限
pub const MAX_WALL_MS_PER_ADVANCE: u32 = 250;   // 01 的墙钟上限
pub const BACKLOG_CLAMP_TICKS: u32 = 1;         // 余量最多留 1 刻，防雪崩

pub fn advance(sim: &mut Sim, wall_ms: u32, cmds: &[TimedCmd]) -> AdvanceReport {
    let mut wall_left = wall_ms.min(MAX_WALL_MS_PER_ADVANCE);
    let mut game_left = if sim.paused { 0 } else { wall_left };
    let mut ran = 0u32;
    for seg in split_by_command_times(cmds, sim.wall_ms, wall_left) {
        for c in seg.cmds { sim.apply_command(c); }       // 校验失败仅入日志
        if sim.paused { game_left = 0; }
        let w = seg.ms.min(wall_left);
        let g = if sim.paused { 0 } else { seg.ms.min(game_left) };
        sim.wall_tasks.run(w);                            // 墙钟：光标/笔刷预览/音量（不改权威世界）
        sim.tick_backlog_ns += g as u64 * TICK_MS as u64 * 1_000_000 * sim.speed as u64;
        while sim.tick_backlog_ns >= TICK_MS as u64 * 1_000_000
              && ran < MAX_TICKS_PER_ADVANCE && sim.wall_spent_ms() < MAX_WALL_MS_PER_ADVANCE {
            sim.step(); ran += 1;
            sim.tick_backlog_ns -= TICK_MS as u64 * 1_000_000;
        }
        wall_left -= w; game_left -= g;
    }
    sim.tick_backlog_ns = sim.tick_backlog_ns.min(TICK_MS as u64 * 1_000_000 * BACKLOG_CLAMP_TICKS as u64);
    AdvanceReport { ticks: ran, achieved_speed: ran as f32 / (wall_ms as f32 / 1000.0) }
}
```

要点：`speed`（1/2/4/8/16）只乘进 `tick_backlog`；`dt` 永远是 `TICK_MS`；暂停不累加世界钟但保留渲染与交互；HUD 显示“已提交步数”与 `achieved_speed`（实测倍率），高倍速跑不满时如实显示落后 N 步。**四条补丁（专题 12 D12-04）**：① 倍速以 tick 计，状态只由 `tick` 定义；② 一切自动存档/哈希采样/冷却/定时事件按 `tick` 计；③ 输入带目标 tick 入队；④ 倍速/暂停切换作为 `Command` 记录（单机可回放）。反例：`02-gaia-maker` 在 `FixedUpdate` 用 `Time<Real>` 自门控（`02-gaia-maker:src/manage_planet.rs:79`）；`08-dwarfcorp` 用 `ElapsedGameTime.Milliseconds` 只取毫秒余数（`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`）；`13-widelands` 自动保存受 fps 影响（`13-widelands:src/logic/game.cc:878-881` TODO）；`23-thrive` 用 `WorldTimeScale` 放大步长、`16-veloren` 用 `TimeScale` 缩放 DeltaTime（仅可作纯表现参考，代价是高速时 `missedUpdates` 与分频不受 TimeScale 影响，见专题 05 冲突 05-4）。

### 4.2 分频注册表与哈希错峰

周期与相位必须是 `(SystemId, tick, id)` 的纯函数，集中在 `wb_data` 的 `freq.ron`（v0.3 `version: 3`；`FreqSpec` 含 `sym: &'static str`、`phase_in_step`、`period`、`stagger`、`budget_key`、`enabled: bool`，RON 键 `sym/phase/budget`；加载期校验 `sys` 唯一 `(sys, variant)`、`phase` 等于归属阶段 1..=8、周期属允许表、`budget` 指向 `BUD-*`、`freq.ron` 与 `SystemId` 总表双向完整；〔R0:C-02/FREQ、SYNC〕），**禁止在代码里散落 `if tick % 8 == 0`**（解决 baseline C-11）。`SystemId` 全表 74 行见 〔R0:C-02/SYS-*〕；周期只取冻结允许表 1/2/3/4/8/10/16/40/50/100/400（事件驱动 `period=0`，仅视图 25 帧），`phase_in_step` 只取 1..=8。**`INTEGRATE` 与 `EVO` 在 `freq.ron` 中 `enabled=false`（默认关闭）**。要点摘录（默认周期/错峰，以 R0 总表与 `freq.ron` 为准）：

| SystemId（〔R0:C-02/SYS-*〕） | 周期（tick）/错峰 | 落在阶段 | 依据/说明 |
|---|---|---|---|
| `FIRE` 0x0010、`WATER` 0x0011、`ELEM` 0x0012、`AIR` 0x0013、`HEAT` 0x0014 | 1（`ELEM/AIR/HEAT` 活跃块；全图低频 4） | 2（2a/2b） | 火/水 2a；元素与粗格空气/热 2b |
| `CLIMATE` 0x0017、`SEASON` 0x0074 | 100 / 全局 phase=0 | 2（2a）/7 | 季=100 tick；`CLIMATE` 季节边界只在 100 tick |
| `INTEGRATE` 0x0018（**`enabled=false` 默认关**） | 8 / 按块坐标错相（Hash） | 2（2a） | v0.3/D-02r：仅 DA-11 严格等价（补结与逐步精算同 tick `world_hash` 相等）通过后启用；未通过/未实测 fallback=`DeferredSettlement`（同函数固定工作量分帧，只推迟完成不改语义）；误差界只作观测；切换回精算前 `catch_up`（〔R0:C-02/SYS-0018、C-04/GATE-04、R0-DEC-15〕） |
| `WIND` 0x008B、`WEATHER` 0x0015 | 8 / Hash；40（全球态重抽与格效果） | 2（2a） | 风场只写天气/风场，不写 `temp` 基准 |
| `PERCEPTION` 0x0020、`COMMUNICATION` 0x0021 | 2–4 / Hash（按物种 `think_rate`）；4 / Hash | 3 | `06-rim-rs:.../sim.rs:1356`；`hash.rs:8-39` |
| `PLANNING` 0x0030、`STEER` 0x0031、`PATH` 0x0032、`JOB_CLAIM` 0x0034 | 1–4 / Hash；1–2 / Hash；1 / 分帧；4 / IdMod | 4 | `PATH` 每请求单片 64 扩展；`HTN` 仅关键个体 ≤128/tick |
| `MOVE` 0x0050、`CUSTODY` 0x0051、`COMBAT` 0x0052、`JOB_EXEC` 0x0053、`DEFERRED` 0x0054 | 1 | 6 | `COMBAT` 含战斗结算/死亡；`WAR` 在 7 |
| `ECOLOGY` 0x0060、`VEGETATION` 0x0061、`GRAZE` 0x0062 | 4 / IdMod(chunk/entity)；10 / IdMod(活跃块) | 7 | 进食/繁殖/生长/演替；植被再生/采食压力 |
| `NEEDS` 0x0063、`MOOD` 0x0093 | 4 / IdMod；8 / IdMod(person_id) | 7 | 需求与情绪分工 |
| `FAMILY` 0x0064、`REPRO` 0x0094、`RELATION` 0x0092 | 8 / IdMod(household_id)；40；40 | 7 | 需求/婚配/生育/照护；关系边漂移 |
| `SETTLEMENT` 0x0065、`JOB_CYCLE` 0x0066、`TRADE` 0x0067、`TERRITORY` 0x006C | 16 / IdMod(settlement_id) | 7 | 库存/工单/派工/贸易；`owner`/`settlement_owner` 更新 |
| `ECONOMY` 0x0068、`REALM` 0x0069、`DIPLOMACY` 0x006A、`WAR` 0x006B、`CULTURE` 0x006D、`FAITH` 0x006E、`TREATY` 0x006F、`REALM_JOIN` 0x0070、`TAX` 0x0071 | 40 / IdMod(realm 或 settlement) | 7 | 0.1 年；`17-project-alice:.../system_state.cpp:5274-5413` |
| `RTSIM` 0x0072、`RUMOR` 0x008F | 10 / Hash（`(seed+tick)%10` 范式） | 7 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97` |
| `LIFE_EVENT` 0x0073、`MIGRATION` 0x0077 | 100 / 事件/季节；Hash(聚落) | 7 | 人生事件/迁徙 |
| `YEAR_LEDGER` 0x0075、`EVO` 0x0076（**`enabled=false` 默认关**） | 400 / 全局 phase=0；400（可选） | 7 | `YEAR_LEDGER` 年账本；`EVO`（Auto-Evo-lite）默认关，开启时仅在 `Background/Periphery` 持久分区、400 tick 固定工作量，随机含 generation/regionId/speciesId/step/salt＋`(speciesId,variantId)` 稳定排序归约＋区域独立子种子（〔R0:C-02/SYS-0076、R0-DEC-17〕） |
| `AUTO_SAVE` 0x0078、`EVENT` 0x0080、`HASH` 0x0086、`PUBLISH` 0x0088 | 固定游戏时间 400（时间轮）；1；50；1 | 8（I/O 子步） | 自动存档不得按墙钟；`HASH`（`StateHash` 50 tick / `world_hash` 400） |
| `STATS` 0x0085、`DIAGNOSTIC` 0x008A | 25 帧 / 事件驱动 | 仅视图 | 不进模拟、不进 `world_hash` |
| `WORLDGEN` 0x0001、`CONTENT_GEN` 0x0090 | 生成期一次 / 生成期 | 非 tick | 结果固化入数据表并进 `content_hash` |

```rust
#[inline]
pub fn due(spec: &FreqSpec, tick: u64, id: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => id % p,
        Stagger::Hash  => splitmix64(seed ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % p,
    };
    tick % p == off
}
```

要点：相位不得用运行时 `rand()%N`；跳帧（周期 >1）必须配**累计 dt** 或**离散概率换算**（`p_step = 1-(1-p_s)^dt`，`16-veloren` 的 `discrete_chance`），否则改变每秒事件率；`24-alien` 的 `tick%3/6/100` 与 `19-citybound` 的 `ticks%10==instance_id%10` 是同类做法（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254`）。**存储布局警告**：`prototype-results` 实测 100 万轻量实体（18 B/实体）下，全量顺序扫描 0.705 ms，全量+错峰过滤 3.49 ms（分支误预测），预分桶索引遍历原 SoA 3.09 ms（离散访存），**按 `(period, phase)` 分组连续存放的顺序遍历 0.103 ms（较全扫 6.3×、较桶索引约 30×）**【实测·sim-core】[依据: `synthesis/blueprint/prototype-results.md` §结果表 7]。因此分频实体的存储要么按相位桶分区连续（跨桶迁移或每 80/40 刻重排），要么接受顺序全扫 + 无分支掩码；**不要**“原槽位 SoA + 到期桶下标列表”。

### 4.3 时间轮：所有延迟工作收敛为可序列化数据

冷却、超时、消息过期、生长事件、自动存档、场景定时统一进按到期 tick 分桶的时间轮：**固定 `WHEEL_BUCKETS = 4096`**（2 的幂；1 桶＝1 tick，覆盖 4096 tick＝10.24 游戏年；〔R0:C-02/WHEEL-01〕、〔R0:R0-DEC-11〕），超出窗口的进溢出表 `BTreeMap<u64, Vec<ScheduledOp>>`（或最小堆）随 `now` 推进迁回；桶内按 `(due_tick, category, serial)` 全序；到期项在阶段 1 `Command` 的 `pop_due` 取出（〔R0:C-02/STAGE-01〕）。

```rust
pub const WHEEL_BUCKETS: usize = 4096;           // 2^12；1 桶=1 tick，4096 tick=10.24 游戏年；超出进 overflow
pub struct TimeWheel { buckets: Vec<Vec<ScheduledOp>>, overflow: BTreeMap<u64, Vec<ScheduledOp>>, next_serial: u64 }
pub struct ScheduledOp { pub due_tick: u64, pub category: u8, pub serial: u64, pub kind: TimedKind }
pub enum TimedKind {
    JobTimeout { job: JobId }, CooldownEnd { entity: PermId, what: CooldownKind },
    MessageExpire { msg: u64 }, RetryPath { entity: PermId, req: u64 },
    GrowthEvent { chunk: u32, kind: u8 }, AutoSave, Scenario { id: u32 },
}
```

纪律：① **自动存档必须排进固定世界钟的时间轮**（`AUTO_SAVE`，默认每 400 tick），禁止按墙钟/帧率触发；② **时间轮桶数组不单独存档**：读档后由存档段 16C 的 `ScheduledOp` 列表按 `due_tick % 4096` 重建，`serial` 单调并入档；`WHEEL_BUCKETS` 变更须走契约变更并升 `data_hash`（〔R0:C-02/WHEEL-01〕、〔R0:C-03/SAVE-16〕）；③ 取消/合并用 `CmdId` 代号（旧代号不匹配即忽略；参照 `13-widelands:src/economy/economy.cc:1370-1375`）；④ 过期/迟到命令顺延而非丢弃（`13-widelands:src/logic/game.cc:850-868`）；⑤ 不要自研“全局 priority_queue”当唯一队列（Widelands 注释记录其在大对局成瓶颈，`13-widelands:src/commands/cmd_queue.h:28-46`、`:30-46`）；⑥ 周期定时用绝对时间戳 `NextUpdate += Interval` + 暂停偏移（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-505`），不累加 frameTime；⑦ 禁止 `sleep` 协程表达延迟后果（无法存档/倍速）。

### 4.4 跨帧可续状态机：工作量预算而非墙钟

重且不可拆的工作（大区域流场、全区域重算、长距离批量路径、生态批量评估）只能是**同一模拟线程内的跨 tick 分帧状态机**；不允许另开线程写世界（裁决 C-06/D-03）。范式来自 SS14 大气：15 TPS、3 ms/帧预算、每 30 瓦片查一次时钟、超时保存游标下帧续跑（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`、`:682`、`:700`；`CCVars.Atmos.cs:122`、`:128`）；以及 `33-zhulu-rebuild` 每帧 4 ms 双停止（`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:73`、`:99-100`）。但**《新世界盒》必须把“预算”改成工作量单位**：

| 维度 | 墙钟预算（SS14 范式） | 工作量预算（《新世界盒》裁决） |
|---|---|---|
| 预算单位 | 毫秒（Stopwatch） | 固定扩展节点数 / 瓦片数 / 请求条数 / 事件条数 |
| 完成 tick | 随机器快慢变化 | 与机器速度无关，确定性可复现 |
| 墙钟的角色 | 决定完成进度 | 仅 trace 遥测、UI 响应守卫、过载告警（不改规则） |
| 反例 | 同一存档快机 3 tick 跑完、慢机 7 tick 跑完 → 第 5 tick 状态不同 | — |

```rust
pub struct Budget { pub max_work: u32, pub done: u32 }
// 例：流场反向 Dijkstra 的分帧推进（固定扩展节点数，不依赖墙钟）
fn flow_poll(f: &mut FlowBuild, budget: u32) -> FlowResult {
    let mut n = 0;
    while n < budget {
        let Some((cell, dist)) = f.heap.pop() else { return FlowResult::Done };
        if f.stamp[cell] == f.epoch { continue; }
        f.stamp[cell] = f.epoch;
        for nb in f.neighbors(cell) {                 // 4/8 邻，固定顺序
            let nd = dist + f.cost(nb);
            if nd < f.best[nb] { f.best[nb] = nd; f.heap.push(nd, nb); }
        }
        n += 1;
    }
    FlowResult::Pending                               // 下 tick 从 f.heap 续跑；完成前读旧只读副本
}
// 路径固定工作量配额（〔R0:C-04/PATH-01〕、R0-DEC-18）：逻辑调度一律用配额，墙钟只作验收/降级触发/遥测
const PATH_REQUESTS_PER_TICK: usize = 256;       // 每 tick 新受理上限
const SLICE_EXPANSIONS: u32 = 64;                // 每请求单片扩展数
const ASTAR_BUDGET_LOCAL: u32 = 384;             // 局部/短途（超限 -> Unknown≠No，失败也进冷却）
const ASTAR_BUDGET_GENERAL: u32 = 512;           // 一般
const ASTAR_BUDGET_HARD: u32 = 2048;             // 硬上限
const MAX_PENDING_REQUESTS: usize = 4096;        // 挂起上限；超限拒绝低优先级并记 path_backlog
const FLOW_NODES_PER_TICK: usize = 4096;         // 流场建场分帧
const FLOW_CACHE_MAX: usize = 8;                 // 流场缓存场数
const RETRY_TICKS: (u32, u32) = (5, 60);         // 重试退避区间
const BLACKLIST_TICKS: u32 = 180;                // 失败黑名单
// 长距必须走共享目标流场或 32×32 分区 Portal 粗图；Unknown ≠ No；每实体在途 ≤1
```

参数口径（〔R0:C-04/PATH-01、BUD-PATH、STG-4U/4P、DEG-03/04、GATE-08〕；〔R0:R0-DEC-18〕）：**固定工作量配额是逻辑调度判据**（上述 256/64/384/512/2048/4096/8、每实体在途 ≤1、重试 5–60、黑名单 180；配额耗尽即节流/分帧、记 `path_backlog` 与 `deferred`，下一 tick 续跑，不产生非法步）；**墙钟 `path_ms_p95 ≤ 1.0 ms` 仅作峰值上限/验收与降级触发阈值**（常规摊销 0.20–0.40 ms、规划内峰值子预算 0.50 ms@1024²），**不作逻辑完成/失败判据**。规划常规 0.50＝4u 0.20＋4p 0.30、峰值 0.80＝4u 0.30＋4p 0.50；规划阶段每 tick 评估次数上限（如 20k 次/tick，超限低优先级 deferred 且可见）；2b 活跃元素格 ≤64,000/tick、活跃粗格单元 ≤16,000/tick（1024²；2048² 为 128k/32k）【设计/推算，待实测 GAP-P15】。实测支持：`prototype-results`/EV-P10 中 256² A* 短距（8–32 格）median 8.6 µs / p95 27.8 µs、扩展 P50/P95=72/220、超 384 仅 0.5%；EV-P11 长距（约 150 格）median 381 µs、中位扩展 2525，944/1000 超 384（【原型实测·开发机】`[原型未迁移]`）——**384 预算只适合短途本地 A*；长途必须走流场或分区粗图**。EV-P12 流场 256² 单次建场 1.96 ms（p95 2.40），回溯 0.5–0.8 µs/次，1 ms/tick 分片需 2–3 帧；盈亏平衡：1 次建场 ≈ 5 次长距 A* ≈ 230 次短 A*，同一目标缓存窗内 ≥5 次查询即用流场（同上）。这些属于专题 03/09 的算法细节，本册只借用其“固定工作量预算”形态。

**工作量的两层**：① **逻辑预算**（固定工作量）决定“是否完成、在第几 tick 完成”；② **墙钟兜底**（trace/告警）只保证单帧不超显示器预算，不改变规则。`bench` 同时记录“请求/完成/Unknown/挂起”与阶段 P95；墙钟超限写诊断事件（限频）、不静默。

### 4.5 活跃块、积分推进与 LOD：只看模拟状态

**活跃判定（草案 13 §4.1）**：块内有具名个体、船、进行中的战斗，或与这样的块相邻（1 圈）；块内有火、洪水、熔岩等正在扩散的灾害；块内有未完成工单的工地、地堆、靠岸的船；最近 8 tick 内被命令编辑（神力、改造）；块内有巨兽（龙、海怪、独眼巨人、鹏）。**镜头范围只影响渲染 LOD，不影响活跃判定。**

**两态块（v0.3：`INTEGRATE` 默认关闭）**：`SimMode::{Loaded, Settled, Periphery, Background}`（四档；`Periphery`/`Background` 可启用闭合积分，另由 `integrated: bool` + `last_tick` 记录积分状态；与 13 §4.2/03 对齐）。非活跃块积分（`INTEGRATE`，周期 8 按块坐标错相）在 `freq.ron` 中默认 `enabled=false`；**仅当 DA-11 严格等价（补结与逐步精算同 tick `world_hash` 相等）通过后才可启用**；未通过/未实测时 fallback=`DeferredSettlement`（每 tick 同一函数、固定工作量分帧，只推迟完成、不改变语义）；误差界只作观测、不得替代 D9 哈希相等（〔R0:C-02/SYS-0018、C-04/GATE-04、C-02/HASH-01⑦、R0-DEC-15〕）。启用后的规则：非活跃块每 8 tick（按块坐标错相）或被激活时，用闭合形式把连续量从 `last_tick` 推到现在；被激活时先 `catch_up(last_tick, now)` 补结离散事件再进精算。硬约束（D-02/D-02r + 专题 12 D12-08）：① 积分必须是 `(state_at_last_tick, last_tick, now, chunk_params)` 的纯函数并与逐步精算**严格等价**；② 激活/休眠只允许影响“何时算”，不允许影响“算什么”；③ 随机在积分点用 `derive_seed(seed, sys, chunk_id, tick, salt)` 抽取，禁止依赖激活顺序；④ **D9 镜头/热块不变性**测试（同种子“全图常热”与“默认热块 + 正常镜头移动”同检查点 `world_hash` 相等）；⑤ 存档持久化每块 `SimMode/last_tick`。`prototype-results`/EV-P03 提示：块规则若依赖 tick 奇偶，变化块必须连续重算 2 tick 且每次唤醒 3×3 邻块（“每变化 1 块 ≈ 多算 18 块”），建议改静态方向偏好或只唤醒受影响边界 `[待验证]`（【原型实测·开发机】`[原型未迁移]`）。

**模拟档位 LOD0–LOD3（〔R0:C-02/HASH-01 规则⑥、C-04 §4.7 第 3 条〕；旧称 L0–L3）**：

| 档（R0 命名） | 名称 | 谁处于此档（只看模拟状态） | 更新频率 | 行为保真 | 身份 |
|---|---|---|---|---|---|
| LOD0 / `Loaded` | 完整个体 | 活跃块内个体；或被玩家命令/事件唤醒者 | 感知/规划 1–2 tick；移动每 tick | 完整效用 + 小 FSM + 路径 + Belief | 永久 ID |
| LOD1 / `Settled` | 简化代理 | 非活跃块但有具名 ID 的居民/动物 | 4–10 tick（哈希错峰），缓存意图/直线移动 | 少量需求项、无逐候选 A* | 永久 ID |
| LOD2 / `Periphery` | 统计群体（GroupAgent） | 野生动物群/鱼群/兽群 | 8–16 tick 或事件触发 | 群体扩散/迁移/被捕食；接触时物化成员 | 成员永久 ID 可 `expand(seed, group_id, tick)` |
| LOD3 / `Background` | rtsim 表 | 远处聚落级人口、商队、流言、资源丰度；压力档“抽象人口” | 10 tick 错峰 / 季节事件 | 事件规则 + 闭合积分 | 聚落 ID / 成员可展开 |

切换带迟滞（进 2 次热、退 4 次冷）；跨档身份不变（`16-veloren:rtsim/src/data/actor.rs:43` 的 `ActorId` 跨 Loaded/Simulated 保持）；降档压成代理/统计，升档从代理/统计重建或从档案取回。**LOD 档位与 `SimMode` 都是持久模拟状态，必须随存档保存并参与回放/联机锁定同一档位**（C-03；〔R0:C-04 §4.7 第 3–4 条〕）；渲染 LOD 按距离阈值（远 `<4`、中 `4–16`、近 `≥16` px/格；滞回 4.0/3.2、16.0/12.8）只影响画面（〔R0:C-04/RENDER-05〕）。人口术语统一：小/默认/大档为**统计群体（单位）** 5,000 / 20,000 / 80,000；**仅压力档**为 200,000「抽象人口」（显式标注，不进 `LifeArchive`、只进聚落账本；〔R0:C-04/TIER-01…04〕）。默认档（1024² / 2,000 具名 + 20,000 统计群体单位）不启用“假数量”抽象人口；LOD2 统计群体必须持有成员永久 ID 列表或可确定性展开（`expand(seed, group_id, tick)`）。确定性分级统一写 `DetL1/DetL2/DetL3`（不用 L1 指 LOD；测试层写 `T0–T9`；〔R0:C-02/HASH-01 规则⑥、R0-DEC-19〕）。

**预算**：L0 实体数上限建议默认档 3,000–5,000；每 tick 感知/规划总评估次数设上限（如 20k 次/ tick），超限顺延到下一 tick 并记 `deferred` 计数，不静默丢。

---

## 5. 数据布局与内存：SoA / 句柄 / 对象池 / 分块 / 脏标记

### 5.1 热 / 温 / 冷分层与内存公式

**热**：每 tick 读写的列（位置、需求、动作、意图、工单、手持、标志）——连续 `Vec<T>`，长度 = 槽位数；**温**：`BeliefStore`/`Wound`/`Pregnancy` 等有上限、可淘汰、进稀疏旁表；**冷**：`LifeArchive` 与个人史，按页存放（`Vec<Box<[Page]>>`，每页 4 KiB 量级），存档整页写、查看器按页 seek（专题 11 C13；研究稿 §2.2）。SoA 内存公式（专题 04 §P10）：

```
SoA 总字节 ≈ Σ_col (N · size_of::<T_col>()) + N · 8（稳定 ID 映射） + N_slots · 8（槽位表/世代）
```

**数据布局的四个硬决定**：

1. **场层分块 SoA**：32×32 chunk（`CHUNK = 32`，每块 1024 格；热层块 `ChunkHot`＝**16 KiB/块**，〔R0:C-01/K-01、K-04〕），每格 16 B；块元数据 **168 B/块**（D45 C-15/Q-13 已裁，v0.4 生效；旧 156 B 名义/152 B 旧实测为名义值；〔R0:C-04/MEM-01…04〕），含运行时 `revision: u64`（最后一次编辑的全局 revision）、`dirty` 位图、`sim: SimMode`、`last_tick: u64`（元数据不计入热层）。`1024²` = 1,024 块 × 16 KiB = 16 MiB；`2048²` = 4,096 块 × 16 KiB = 64 MiB。
2. **实体层分域列式表**：热列连续、稀有旁表、`BitSet` 标志、位压缩（层/性别/状态进 `flags: u16`；需求 `i16` 千分比 0..=1000；动作 `#[repr(u8)]` tag 或 `(u8,u16)`；坐标 `u16` + 子格 `u8`；`SymbolId(u32)` 驻留；事件 `EventId + 参数枚举`，文本只在视图生成）。参考 `20-powder-toy` 56 B 定长粒子 + 空闲链表（`20-powder-toy:src/simulation/Simulation.h:38`、`Simulation.cpp:1995`）、`08-dwarfcorp` 16³ 体素 5 B 位打包（`DwarfCorp/World/Voxels/VoxelData.cs:16`）、`17-project-alice` 字段 tag 控制存档/校验/并行遍历（`17-project-alice:src/economy/demographics.cpp:2116`）、`18-cataclysm-dda` 的 SoA 平面 + 可按 `memset` 清空的 `level_cache`（`18-cataclysm-dda:src/level_cache.h:110`）。
3. **不做逐格 GameObject/重容器**：`10-project-porcupine` 每瓦片一个 GameObject、`09-goblin-camp` 每格两个 `std::set`、`26-worldengine` 每格 15 次 Python 调用是万级规模即崩的反例（专题 11 避坑 10）；`01-ashfolk` 640² 用 typed array 网格 + 普通对象实体，作者自述早期每刻全扫 40 万格不可行（`01-ashfolk:docs/plan.md:48-79`）。
4. **冷数据与派生缓存分离**：寻路场、空间索引、区域/房间、候选列表、渲染缓存、统计缓存**不进档**；读档按固定顺序重建，且“重建前后状态哈希不变”是测试（专题 12 C12-04）；存档前 `forget_unsaved` 清临时缓存，读档后 `fill_unsaved` 幂等（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152`、`:199-253`）。

### 5.2 空间索引与占用

主索引：**8×8 格空间桶 CSR（按层）+ 覆盖层 `delta/gone`**；重建阈值：覆盖层 > 活跃实体 1/4 时下次提交重建；10k 实体重建目标 ≤0.3 ms（草案 09/13，待实测；`prototype-results` 的 FxHashMap 空间哈希插入 32.9 ns/点 ⇒ 10k ≈ 0.33 ms，CSR 计数排序应更快 `[待验证]`）。辅助：**`BlockPresence` 每块存在位图**（16×u64/块/层＝128 B/层，6 层＝**768 B/chunk** ⇒ 1024² = 768 KiB、2048² = 3 MiB；查询用 32×32 块坐标 `(bx>>2, by>>2)`；用于“整块跳过”；更正 PB/13 旧“96 B/chunk”口径；〔R0:C-04/MEM-05 校正；CH-09 §2〕）；**每格占用**（同层同格唯一占用表，移动裁决用）。“点查/范围扫/粗筛”三分参照 `24-alien` 的分层位图（`ObjectGrid.cuh`、`OccupancyGrid.cuh`、`DensityGrid.cuh`，注意其链上限 10 的反例）。四叉树/BVH 只作物理宽相位或非均匀对象（建筑占地、船、巨兽、疆域矩形）的二级索引，且 `rstar::locate_within_distance` 迭代序不保证 ID 序，进入裁决前必须排序（研究稿 §2.4）。

实测参考（EV-P07/P08/P09，【原型实测·开发机】`[原型未迁移]`）：10 万点 `FxHashMap<u64, Vec<u32>>` 构建 3.29 ms（32.9 ns/点）；半径查询（2 万次，平均命中 67.8）1.03–1.11 µs/次，较朴素 O(N²) 81.4 µs/次快约 74×；move/remove/insert 46.6 ns/op（每 tick 1 万次移动 ≈ 0.47 ms）。这满足“矩形查询 ≤2 µs”的预算量级，但生产版应换固定 8×8 CSR 避免每桶堆分配。

### 5.3 脏标记、revision 与缓存失效

**唯一写入口置脏**：任何 `WorldMap::edit` 必须 bump `Chunk.revision`（完整 `u64`）并入 `EditLog`（专题 04 C04-5；`14-space-station-14` 的 `Dirty(uid, comp)`：`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`）；禁止旁路写字段；派生缓存（区域连通、流场、路线缓存、光照、渲染 mesh、覆盖层）以 `revision`/`last_edited_tick` 为键失效。**缓存失效三选一**（专题 11 C14）：① 修改点能全部 hook → 显式脏位/版本号；② 不能 hook（天气、车辆、动态光源、相机）→ 输入快照 `memcmp`；③ 跨地图/跨层 → 全局单调 revision。`18-cataclysm-dda` 用 `transparency_cache_dirty` 位图 + `cached_light_sources` 的 `memcmp` + `sight_revision/lightmap_generation`（`18-cataclysm-dda:src/level_cache.h:135`）；`06-rim-rs` 用 `light_key`/`roof_revision` 做光照/房间温度缓存门控。反例：漏 `set_transparency_cache_dirty` 造成幽灵视野/幽灵墙；每 tick 无条件 `Dirty` 会毁掉预测与增量同步（`15-ss14-docs:.../prediction-guide.md:433`）。`01-ashfolk` 的 `CellSet` 紧凑活跃集（`01-ashfolk:src/world/cell-set.ts:3`，`retain` 原地压缩）与地表每刻 32 行（`src/simulation/nature/surface.ts:8`）是低成本的活跃集实现。

### 5.4 零分配契约与 `Scratch`

`step()` 路径禁止堆分配与字符串：`Scratch { cues: Vec<Vec<Cue>>, intents: Vec<Vec<Intent>>, merge: Vec<(OrderKey, Intent)>, ... }` 随 `World` 持有，容量按人口档预留；`SmallVec`（手持 4、每分区意图缓冲 8、每桶线索 6）超出内联容量才落堆并记录事件；`[u8; N]`/`ArrayVec` 替换热路径小 `Vec`；禁止函数内 `static` 可变缓冲与 `Box<dyn Trait>`（用枚举/函数指针表，`20-powder-toy` 的 `SimTool` 表是范例）；debug 构建用计数分配器断言“一步之内零堆分配”（事件文本与归档分页除外），CI 以 `alloc_per_step.p95 == 0` 与 `alloc_per_step.max` 做回归门。反例：`06-rim-rs` 的 `think_for` 每次构建多组小 `Vec`；`10-project-porcupine` 的 `TimeManager.ProcessUpdatables` 每帧 `CopyTo` 新数组；`17-project-alice` 的 `merge_sort` 每次 `new`；`05-stella-dei` 每 tick 每分块 2 次 GPA 分配（8 核约 48 次/刻，`[推断]`）；`20-powder-toy` 热路径全图 `new char[XRES*YRES]`（XRES=612/YRES=384=235,008 B，分配处 `20-powder-toy:src/simulation/Simulation.cpp:692-702`；调用点 `:3132-3136` 指向 `flood_water` 而非分配处；默认关）【代码事实】。对策的工程量级：`Scratch` 容量 ~ 人口档 × 每实体 16–32 B × 分区数；按默认档 20k 统计群体单位估算为 8–16 MiB【推算】，纳入 §5.5（未单列于 R0）。

### 5.5 内存预算表（四档 × 分项，〔R0:C-04/MEM-*、TIER-*〕）

**口径（〔R0:C-04 §4.4〕）**：16 B/格只是**热层**；块元数据（168 B/块，D45 已裁 v0.4 生效；旧 156 B 名义）、暖层（`EcoDynamic` 2 B/格最坏；`ElemChunk` 4 B/格仅分配块；领土 5 B/格仅聚落块）、元素层、冷层/粗格场（Air+Heat 双缓冲 `CELL=4`）、粗格气候 `ClimateGrid`（9 B/粗格）、实体/索引/缓存、引擎基线分别另计；`shadow` 1 B/格派生不存档；`NPP` 冷层；渲染纹理（≤128 MiB 目标）独立于 CPU RSS。**暖层最坏值不含启用 `EcoDynamic.aux` 第三字节**（若启用：512² +0.25 MiB、1024² +1 MiB、2048² +4 MiB；〔R0:C-01/W-01〕）。

**四档总表（内存/规模/档位门禁；〔R0:C-04/TIER-01…05、GATE-09/10/11〕）**：

| 档 | 地图 | 具名个体 | 统计群体（单位） | 内容档 | 单步 P95 / P99 | 稳态内存上限 | 存档大小 | 存档峰值 |
|---|---|---:|---:|---|---|---:|---:|---:|
| 小 | 512² | ≤500 | 5,000 | C0 | ≤2 ms / ≤4 ms | ≤192 MiB | ≤2 MiB | ≤256 MiB |
| 默认 | 1024² | ≤2,000 | 20,000 | C1 | ≤4 ms / ≤8 ms | ≤512 MiB | ≤8 MiB | ≤1 GiB |
| 大 | 2048² | ≤8,000 | 80,000 | C2 | ≤8 ms / ≤16 ms | ≤1 GiB | ≤32 MiB | ≤2 GiB |
| 压力 | 2048² | ≤20,000 | 200,000（压力档「抽象人口」，显式标注） | C2 | ≤12 ms（尽力）/ ≤24 ms | ≤2 GiB | ≤64 MiB | ≤4 GiB |

（1× 渲染 ≥60 FPS 独显、集显 ≥30 FPS；冷启动 ≤1/3/8/15 s 为草案目标，待 `wb_headless bench` 复核〔R0:C-04/TIER-05、GATE-09〕。）

**分层内存（〔R0:C-04/MEM-01…04〕，单位 MiB；热层/元数据/暖层/元素层/粗格场为【设计/推算】，典型合计【引用 R-WG】，全暖层最坏为本表加总【推算】）**：

| 档 | 热层 16 B/格 | 块元数据 **168 B/块**（D45 已裁，v0.4 生效；旧 156 B 名义） | 暖层 `grazed+recover` 2 B/格 | 元素层 4 B/格（仅分配块最坏） | 冷层/粗格场（Air+Heat 双缓冲 CELL=4） | 粗格气候 `ClimateGrid`（9 B/粗格） | 典型稳态合计 | 全暖层最坏合计 | 稳态内存上限 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 512² | 4 MiB | 42 KiB | 0.50 MiB | 1 MiB | 0.75 MiB | ≈144 KiB | ≈5–6 MiB | ≈6.4 MiB | ≤192 MiB |
| 1024² | 16 MiB | 168 KiB | 2 MiB | 4 MiB | 3 MiB | ≈576 KiB | ≈18–22 MiB | ≈25.8 MiB | ≤512 MiB |
| 2048² | 64 MiB | 672 KiB | 8 MiB | 16 MiB | 12 MiB | ≈576 KiB | ≈72–90 MiB | ≈101 MiB | ≤1 GiB / 压力 ≤2 GiB |

**实体、索引与缓存（〔R0:C-04/MEM-05〕；均为 PB §3.1/SA-38 推算）**：具名个体 160–240 B/人 → 2,000 人≈0.3–0.5 MiB、8,000 人≈1.3–1.9 MiB、20,000 人≈3.2–4.8 MiB；动物 64–96 B/只；规则≈64 B/条（C2 档 10,000 条≈0.6 MiB）；8×8 CSR 桶 offsets u32≈64 KiB@1024²＋members 4 B/实体；`BlockPresence` 768 B/chunk（16×u64/块/层×6 层；1024² 768 KiB、2048² 3 MiB）；流场缓存 ≤8 场×≈320 KB ≤2.6 MB；路线缓存 2,048 条/路点 524,288 上限。`Scratch` 分区缓冲（PARTS=16）按人口档预留，默认档约 8–16 MiB【推算，未单列于 R0】。引擎/运行时基线（Bevy/wgpu/字体/音频/窗口）约 80–150 MiB【推算，未单列于 R0】；内存不是三档的瓶颈，真正压力是单步算力、存档压缩峰值与渲染纹理/过绘（〔R0:C-04/MEM-* 结论〕）。

**存档体积与生成期内存（〔R0:C-04/MEM-06/07〕）**：目标 512² ≤2 MiB、1024² ≤8 MiB、2048² ≤32 MiB、压力档 ≤64 MiB；**前提**是地形热层分块 RLE/压缩（1024² 热层未压缩 16 MiB 已超 8 MiB 上限，压缩体积/耗时 `[待实测 GAP-P13]`）。EV-P14 只测内存内 10 万实体/5.34 MiB 编解码 1.22/1.38 ms（【原型实测·开发机】`[原型未迁移]`）；禁止 FNV-1a（另占 5.52 ms ≈80%），改用 CRC32/xxhash/blake3 类校验。生成期临时内存峰值 20 B/格（512²≈5 MiB、1024²≈20 MiB、2048²≈80 MiB），分阶段释放，不入稳态。

**量级对照与反例**：GPU 固定大表（`24-alien` 主随机表 128 MiB）是“每世界实例固定底座”的反例（【代码事实】）；`18-cataclysm-dda` 的 `level_cache` 约 1.5 MiB/层 ×21 层 ≈32 MiB 提醒不要照抄超大常驻缓存；渲染纹理预算 ≤128 MiB 为独立于 RSS 的 B12 退出标准（〔R0:C-04/MEM-08、RENDER-03〕，待 render-demo 结果登记为 EV-P17…P24 后引用）。

---

## 6. 并发与并行：线程模型、任务划分与确定性

### 6.1 线程模型总图

```
┌──────────── 主线程（wb_app / Bevy 表现线程）───────────────────────────┐
│ 输入采集 → CommandBuilder{seq, target_tick} ──(有界 mpsc)──▶ 模拟线程   │
│ 渲染/UI ◀── 只读帧（ViewSource::snapshot→WorldView / frame_delta→FrameDelta；三缓冲/ArcSwap）│
│ SnapshotSync：只把“可见/近景”稳定 ID 映射为 bevy::Entity，Update 插值   │
│ 相机/暂停/倍速/神力预览：只读帧 + 本地预览，不改 World                    │
└─────────────────────────────────────────────────────────────────────────┘
                 ▲ 发布只读帧（锁外读，tick 边界切换）      │ 写命令（有界队列，背压）
┌────────────────┴──────── 模拟线程（std::thread，独占 World，固定 10 Hz）────────────────┐
│ 1 Command(串行) → 2 Environment(rayon 按 chunk，读旧写新 swap)                            │
│ → 3 Perception(rayon 按分区 id%16，只读→私有缓冲) → 4 Planning(同上；路径请求入队)       │
│ → 5 Adjudicate(串行 OrderKey 全序) → 6 Move/Custody(串行 + DeferredOps)                  │
│ → 7 Cycle(分频；内部可分区后有序合并) → 8 Event(归档/账本/StateHash/压实) → (I/O) 发布     │
│ 同线程跨 tick 预算状态机（流场/区域重算/长批量路径）：固定工作量切片，在阶段 2/4/7 内推进  │
└──────────────────────────────────────────────────────────────────────────────────────────┘
      │ 只读请求（PassGrid 快照/只读世界副本）            │ 不参与裁决的慢作业
      ▼                                                   ▼
┌──────────── 工作线程池（rayon，仅阶段 2/3/4 内使用；WASM 上自动退化单线程）┐   ┌──────── 慢作业池（chunk 生成/侵蚀/法线/缩略图，可取消，结果回主线程）┐
└──────────────────────────────────────────────────────────────────────────┘   └──────────────────────────────────────────────────────────┘
可选外围（均不持有 World）：
  wb_script：保留名、不创建（I-01 B adopted，C-lite deferred）；仅 wb_api 端口预留（Observation/Intent/HookHost/H01–H19），不在依赖图内
  wb_net：网络线程收发 Command/Delta/快照字节；只在阶段 1 收割命令、阶段 8 读取发布帧
  wb_narrative：后台 LLM/模板，结果在阶段 1/8 收割，只写 NarrativeLog，永不回写世界
  wb_save：在 tick 边界复制只读帧/命令日志，编码与磁盘 I/O 留在模拟线程外
  后台发布式寻路/流场（可选）：低优先级线程读 PassGrid 快照 → 完成副本 Arc<FlowField> 原子发布
```

**谁不能做什么**（研究稿 §1.5；专题 11 冲突 1；专题 05 冲突 05-8）：

- 模拟线程独占 `World`；网络线程、渲染线程、慢作业线程、脚本 VM 不得持有 `&mut World`、不得直接改世界。
- 渲染工作线程（若把分块 mesh 构建放线程）只产 CPU 顶点/实例数组；**GPU 资源创建/上传/销毁只在主线程**（`08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:178`、`VoxelChunk.cs:105-127` 靠 `PrimitiveMutex` 的后台重建是反例）。
- 主线程阻塞 I/O 冻结游戏（`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40` 的 deadline 只在动作开始前检查）：网络/文件 I/O 留在池线程。
- 不得因镜头改模拟（`06-rim-rs:crates/rimworld_sim/src/camera.rs:84` 的相机 → `update_rate` 是反例，卡片规则 R12）。

### 6.2 允许并行的三种形态与三条硬规则

**三种形态**（专题 11 C6；研究稿 §1.5）：

1. **阶段内分区并行（唯一入裁决的并行）**：阶段 2 按 32×32 chunk（读旧场/写新场或各写各的脏格）；阶段 3/4 按固定分区 `entity_id % PARTS`（`PARTS = 16`，**固定不随线程数变**）；写目标按固定分区分配（不按线程偷工作），合并顺序固定（先分区升序再 `OrderKey` 全序）。
2. **发布式只读副本**：后台/同线程完成流场或区域图后，发布为不可变 `Arc<T>`；读者拿 `Arc` 快照；禁止“寻路线程写、主线程读同一 Map”（`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126-130`、`:1205-1210` 反例；`Pathfinder.java:610-640` 的 `completeWeights` 正例；但 `Pathfinder.java:26`、`:341` 源码实读为 `maxUpdate = 8 ms`、`updateFPS = 60`）。
3. **与模拟无关的慢作业**：chunk 生成、侵蚀、法线重算、缩略图、资源加载——放独立慢作业池，可取消，结果回主线程；与确定性无关但需限并发队列长度（`16-veloren:common/src/slowjob.rs:48`）。

**三条硬规则**（`ext-research-sim-foundations.md` §3.3；研究稿 §5.3）：

- **R-a 不共享写**：并行闭包不得持有 `&mut World`；`par_iter_mut` 只用于按 chunk 的独立列切片或分区私有缓冲。
- **R-b 固定合并**：合并顺序与线程数、任务完成先后无关——先分区索引升序，再按 `OrderKey` 全序排序。
- **R-c 不读本步被写的数据**：阶段 2 只读旧场（双缓冲 `swap`）或各写各的脏格；阶段 3/4 只读已提交世界 + 只读空间桶；**禁止并行浮点归约**（`f32` 求和不满足结合律，结果随线程数变）；账本求和用 `i64/u64` 定点或串行按 ID 累加。

### 6.3 确定性并行两阶段（伪代码）

```rust
const PARTS: u32 = 16;                       // 固定分区数，不随线程数变
// 阶段 2：按 chunk 读旧场 / 写新场（双缓冲）
fn environment_parallel(old: &[Field], new: &mut [Field]) {
    new.par_iter_mut().enumerate().for_each(|(ci, out)| {
        let (l, r, u, d) = edge_from_old(old, ci);   // 边界固定读旧场
        diffuse_chunk(&old[ci], l, r, u, d, out);    // 只写自己的 out
    });
    // 调用方：std::mem::swap(&mut old, &mut new)
}
// 阶段 3/4：按 entity_id % PARTS 分区写私有缓冲，再按 OrderKey 全排序合并
fn perception_planning(world: &World, scratch: &mut Scratch) {
    for p in scratch.parts.iter_mut() { p.clear(); }         // 复用，不新建 Vec
    scratch.parts.par_iter_mut().enumerate().for_each(|(k, buf)| {
        for &id in &world.ids_in_part[k as u32] {            // 只读世界与空间桶
            let cue = sense(&world, id); buf.push((OrderKey::of(id), cue));
            let intent = plan(&world, id, &cue); buf.push((OrderKey::of(id), intent));
        }
    });
    scratch.merge.clear();
    for buf in &scratch.parts { scratch.merge.extend_from_slice(buf); }
    scratch.merge.sort_by_key(|&(k, _)| k);                  // 分区升序 + OrderKey 全局全序
    // 阶段 5 串行：按 merge 顺序做唯一写入
}
```

复杂度：`O(N/P)` 墙钟 + `O(N log N)` 合并（可按分桶计数排序降到 `O(N)`）。来源：`17-project-alice:src/gamestate/system_state.cpp:4957`（并行算 buffer → 串行 apply）、`:5135`（`parallel_invoke` 只包只读/块内阶段）；`23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`（`SimpleBarrier(2)` 时间槽）；`02-gaia-maker:src/planet/heat_transfer.rs:101`（双缓冲 `swap`）。测试门禁：`replay --compare-threads 1,8` 同种子同命令 2,000 tick 哈希一致（草案 02 §5；专题 12 §S7）。`prototype-results` 用“并行 CA 与串行全量逐字节一致”在 2/4/8/20 线程下全部 PASS，证明该模型在纯局部规则下可行（【原型实测·开发机】`[原型未迁移]`）。

### 6.4 并行扩展实测与拐点

| 基准项 | 规模 | 实测（中位） | 加速/备注 | 戳 |
|---|---|---:|---|---|
| CA 串行·全量·动态期 | 1024² / 2048² | 1.79 / 7.74 ms/tick | 1.71 / 1.85 ns/格；2048² 约等于 8 ms 大档预算的 96% | 【原型实测·开发机】`[原型未迁移]` |
| CA 串行·脏块跳过·动态期 | 1024² / 2048² | 0.408 / 0.982 ms | 活跃块 15.7% / 8.3%；较全量 4.3× / 8.3× | 【原型实测·开发机】`[原型未迁移]` |
| CA 串行·完全静止后 | 1024² / 2048² | 2.1 / 8.1 µs | 活跃块 0；约 800×；沉降 666 / 1301 tick | 【原型实测·开发机】`[原型未迁移]` |
| CA 串行·局部笔刷 | 1024² / 2048² | 0.080 / 0.124 ms | 活跃块 3.8% / 1.3%；24.5× / 57.4× | 【原型实测·开发机】`[原型未迁移]` |
| CA 串行·顶部持续降雨 | 1024² / 2048² | 0.773 / 1.54 ms | 活跃块 29.3% / 14.6%；仅 2.6× / 4.8× | 【原型实测·开发机】`[原型未迁移]` |
| 并行 CA·全量 | 1024² / 2048² | 2/4/8/20 线程：1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89×；逐字节一致 | 8 线程是拐点；20 线程受 E 核与内存带宽限制 | 【原型实测·开发机】`[原型未迁移]` |
| 并行 CA + 脏块跳过（8 线程，降雨） | 1024² / 2048² | 0.405 / 0.752 ms | 较串行跳过仅 1.9× / 2.05×（工作量 <0.3 ms 时 rayon 调度开销占比高） | 【原型实测·开发机】`[原型未迁移]` |

**三条工程结论**：① 全图精算不可行（2048² 全图 7.74 ms 已近 8 ms 大档上限，EV-P02；〔R0:C-04/§4.2.1〕明令全图扫描禁止常态），必须“活跃块精算 + 远区积分”；1024² 2a 常规 0.30 ms / 峰值 0.60 ms 要求活跃块 ≤ ~10%（局部笔刷 39 块 → 0.080 ms；161 块 → 0.41 ms，EV-P03）（【原型实测·开发机】`[原型未迁移]`）；② **工作量 <约 0.3 ms 的阶段不要并行**，串行或合并进一个并行批次（专题 11 冲突 2；`prototype-results` 结论 2）；③ 动态负载分布（持续降雨）下脏块收益有限，需配合分频/降频与规则改写（静态方向偏好）`[待验证]`。这些数字来自有 50% 背景负载的开发机微基准，**不得直接当验收证据**；正式基线须空闲机复测（`prototype-results` [待验证] 末条）。

### 6.5 并行禁止清单与反例实录

1. **并行闭包共享可变数据（写-写竞争）**：`05-stella-dei` 的 `newTemp[neighbourIndex] += temperatureGain`、`newWaterMass[target[i]] += transmitted[i]`、`vegetation[neighbour]` 读改写无同步（`05-stella-dei:src/simulation/planet.zig:791`、`:1373`；静态确证，未运行复现）；`02-gaia-maker` 并行闭包内 `get_rng()` 导致逐格随机不可复现（`02-gaia-maker:src/planet/biome.rs:196`）。
2. **主线程读、后台线程写同一 Map**：`12-mindustry` `ControlPathfinder.fields` + `catch(Exception ignored)`（`ControlPathfinder.java:126-130`、`:1205-1210`）。
3. **把“后台切片”放工作线程写世界**：裁决 C-06 禁止；重系统一律同模拟线程跨帧状态机（`AtmosphereSystem.Processing.cs:620` 正例）。
4. **墙钟预算决定结果**（见 §4.4 表）：只能用于不参与裁决的展示/遥测（`13-性能工程与基准.md` 的 8 ms 每帧预算只用于“每帧最多跑几步”，不得决定单步内部结果）。
5. **并行浮点归约 / 并行抽全局随机 / 并行新建 RNG**：均破坏确定性；用无状态 `hash(seed, sys, id, tick, salt)` + 定点/整数账本。
6. **后台线程创建/销毁 GPU 资源**：`08-dwarfcorp` 反例；工作线程只产 CPU 数组，主线程上传（术语 T145）。
7. **`HashMap` 迭代顺序进入裁决**：`FxHashMap` 只用于“按 key 查、不迭代”；需要顺序用 `BTreeMap` 或排序 `Vec`；`ahash/foldhash` 默认种子跨版本/平台会变，不进顺序敏感处（`ext-research-sim-foundations-SUMMARY.md` 结论 7/9）。
8. **无界队列/请求风暴**：寻路/工单/网络请求全部有界：每 tick 固定请求数、每实体在途 ≤1、退避 5–60、失败也进冷却（研究稿 §4.9；`19-citybound` `AsyncCounter` 无超时、`18-cataclysm-dda` `move_hordes` 无节流为反例）。

---

## 7. SIMD、缓存与数值确定性

### 7.1 SoA 对齐与自动向量化优先

- **先让编译器自动向量化**：热列连续、对齐、简单循环（无分支、无别名）；`#[inline]` 与 `target_feature` 只在一轮 profile 之后加。参考 `05-stella-dei` 用 `VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4` + `@Vector`/`@splat`/`@select`/`@reduce`（`05-stella-dei:src/simulation/planet.zig:25`），但有“尾部标量段漏最后 2 点”“分块起点不满足 `@alignCast`”的工程坑；`23-thrive` 云扩散用 AVX2 `Vector256` 并在边缘退回标量（`23-thrive:src/microbe_stage/CompoundCloudPlane.cs:934`）；`20-powder-toy` 不写 intrinsics，靠编译选项；`17-project-alice` 用 schema 连续 id 块 + 向量宽度模板同时走标量与向量路径。
- **对齐与尾部**：SIMD 的 bug 主要在对齐与尾部处理；写黄金对拍测试（标量 vs 向量路径、逐元素比特相等）。
- **发布构建禁 `-C target-cpu=native`**：它改变代码生成并引入 CPU 特性差异；需要跨平台一致时只允许 baseline 特性集。

### 7.2 浮点白名单与确定性分级（DetL1 / DetL2 / DetL3；旧称 L1/L2/L3）

裁决 D-02 采纳专题 12 的三级分级：

| 级别 | 承诺 | 适用 | 措施 |
|---|---|---|---|
| **DetL1（首版硬门禁；〔R0:C-04/GATE-03〕）** | 同构建 × 同平台 × 同种子 × 同命令 × 同线程数 × 同 `data_hash` → 每 50 tick `world_hash`/`StateHash` 逐字节一致；**线程无关（1T vs 8T 亦一致，GAP-P04）作为 L1 门禁子项** | 单机读档继续、同机回放、CI 回归、调试 | 固定步长、稳定 ID/`OrderKey`、无状态哈希、禁 `HashMap::iter`、禁墙钟、计数分配器；`world_hash` 只覆盖 C-01 热层/已分配暖层/元素层/实体/事件事实（不含 `narrative_log`、`shadow`、UI、槽位/容器顺序；〔R0:C-04/GATE-06〕），不对裸 `f32` 位模式哈希 |
| **DetL2（M13 选项）** | 跨平台/跨构建逻辑一致或逐字节一致 | 跨平台回放分享、跨平台联机 | 自研/钉版 `libm 0.2.16` 或查表 `sqrt/sin/cos/acos/exp/pow`；双实例夹具；`build_hash` 与 `content_hash` 入档并告警 |
| **DetL3（仅供热点）** | 全定点化（坐标子格、概率 Q12、分数千分比） | 仅当联机锁步/哈希对比失败时对概率、坐标、弹道等热点启用 | 编译期开关；表版本入 `data_hash`；对照 f64 黄金用例 |

> 命名约定（〔R0:C-02/HASH-01 规则⑥、R0-DEC-19〕）：确定性分级统一写 **`DetL1/DetL2/DetL3`**；模拟档位写 `LOD0–LOD3`（`Loaded/Settled/Periphery/Background`）；测试层写 `T0–T9`。旧文中的“L1/L2/L3”仅作别名。GATE-03 的 `DetL1` 含“同线程数”但 1T vs 8T 一致（GAP-P04）为门禁子项；跨平台/跨构建走 `DetL2`/`DetL3`（不承诺 `DetL1`）。

**浮点白名单（写进 00 总纲/12 章）**：`wb_sim/wb_path/wb_world` 的裁决与哈希路径禁止 `f32/f64` 的 `powf/exp/ln/sin/cos/atan2/normalized` 与浮点比较；允许：① `wb_app/wb_render` 的插值、相机、动画；② `wb_sim` 输出给视图的派生 `pos_f32`（由整数状态算出、不入 `world_hash`）。原因：Rust `std` 对 `sin/cos/tan/exp/ln/powf/atan2/hypot` 等逐项标注精度未指定、随平台/版本/甚至同一执行内变化（`ext-research-sim-foundations-SUMMARY.md` 结论 7）；超越函数用查表（1024 项 `i16` + 线性插值）或钉版 `libm`；CI 用 `clippy::disallowed_methods` 或 `rg` 白名单扫描。专题 12 已用 `#![deny(clippy::disallowed_methods)]` 禁 `HashMap::iter`。

**RNG（〔R0:C-02/HASH-01〕）**：唯一派生入口 `wb_core::rng`——`derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64` 与 `stream(seed, sys, entity, tick, salt) -> Rng`（全部整数；SplitMix64 链）。**`salt` 是固定标签，不是计数器**：每个调用点一个固定 `salt`（常量枚举 `SaltTag as u64`）；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**删除“各系统 salt 计数器入档”（C-09）**；同一 `(sys, entity, tick)` 有多个独立调用点时必须用不同 `SaltTag`，不得依赖调用顺序。`entity` 用永久稳定 ID（`PermId`）、不用槽位，批次/全局动作用 0（如 `WEATHER` 的实体键 0）；`tick` 显式传当前模拟 tick；`seed` 为存档保存的 `world_seed`。世界生成子种子 `StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot as u64, Tick(0), GEN_STAGE_SALT)`（槽 0–15 固定，16–31 预留，`GEN_VERSION` 入档）；脚本/Mod 用 `derive_seed(world_seed, SCRIPT/MOD(id), id, tick, purpose)`。只有需要“一局一序列”的全局事件流才用显式入档的 `RngStream`；并行闭包禁止新建 RNG；「先判条件再取随机」与「失败也进冷却」；遍历一律 `PermId` 升序、平局用全序键。实测：EV-P13 PCG32 1.12 ns/u32、xoshiro256** 0.96 ns/u32（【原型实测·开发机】`[原型未迁移]`）；无状态 SplitMix64 单次约 2–3 ns `[推断]`；2000 实体/万级事件规模可忽略。

### 7.3 状态哈希与审计

- **StateHash 折**：按规范清单对整数/定点列与事实列做 blake3/CRC（避开逐字节 FNV-1a——EV-P14 实测 5.34 MiB 存档逐字节 FNV-1a 校验单占 5.52 ms（约 80%）；纯列编码 1.22 ms、解码 1.38 ms（【原型实测·开发机】`[原型未迁移]`））。分部件哈希 `PartsHash{tick, roster, fauna, custody, jobs, realms, terrain, rng}` 用于失步定位（专题 14 M2）。
- **哈希覆盖范围显式声明**：`world_hash` 覆盖规则事实与权威状态；`NarrativeLog` 不进 `world_hash` 但进存档段；`ExternalInput`（LLM/录制）进回放包不进哈希（专题 17/14）。
- **周期采样**：`StateHash`（轻量增量）每 50 tick 或批次后；全图 `world_hash` 低频（默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图；实测 1024²≈23.2 ms、2048²≈93.7 ms，不计入 `GATE-09` P99）（〔R0:C-02/SYS-0086、C-03/TYPE-17〕）；bench 另记录 `hash_ms` 防止哈希本身超预算【设计】。

---

## 8. GPU 边界：仅视觉层，CPU 权威

### 8.1 裁决与理由

裁决 A-02 与 D-03 写明：**GPU 仅做视觉层（水波/粒子/光照），不做权威 CA**；主世界不做像素落沙，元素层是稀疏瓦片拓扑覆盖层（`wb_world::elem` 的 `ElemChunk`：32×32 懒分配、4 B/格持久＝`kind u8 + aux u8 + temp_cx10 i16`，4 KiB/块，另 128 B/块瞬态 `moved` 位图不入每格预算；〔R0:C-01/W-02〕）；CPU 顺序确定型 CA + 稀疏元素覆盖层是权威，火/水以 `state`/`water` 为权威，元素层经 `HeatSources`/`water`/`Burns` 三个受控接口与主世界交互（专题 03 冲突 1/7；专题 11 C8）。

理由（三条独立证据）：① **可存档/可回放/可查询**：GPU 纹理状态难存档、难查询、难回放；`22-sands-of-rust` 的状态只在 GPU 纹理里、无 `readPixels`、无存档（`22-sands-of-rust:shaders/compute.frag:72`），且 CPU 参考实现（`src/field.rs:40-61`，两相位）与 GPU（四相位）已漂移；② **确定性**：跨 GPU 浮点/驱动差异不可控，`24-alien` 的随机表来自主机 `rand()` 不可复现（`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-132`），每 tick ≥3 次主机同步（`SimulationKernelsService.cu:83`、`:198`）；③ **规模收益边界**：GPU 强在“每格独立/规则统一/高算术强度”，弱在主机同步墙、回读延迟、随机访问、小规模同步；《新世界盒》主世界是“网格 + 元素 + 个体 + 文明”，权威查询与历史密度优先，GPU 吞吐优势换不来确定性/存档/联机的收益。

### 8.2 GPU 能做什么 / 不能做什么

| 可以做（视觉层） | 不可以做（权威/存档/裁决） |
|---|---|
| 2D 渲染：分块瓦片 mesh、精灵实例化、图集、y 排序、相机缩放（自研像素相机 ~150 行或 `wb_render`） | 权威 CA/流体/化学反应/火蔓延/水分扩散/实体 AI/寻路 |
| 2D 光照：单 pass、1/4 分辨率累加、昼夜调色板、窗灯/火光、≤可见动态光上限（如 64/128 盏） | 决定哪一格着火/结冰/相变、决定元素守恒账本、决定掉落/伤害 |
| 视觉粒子/烟/蒸汽/水波表面/热浪/雨雪（由 CPU 权威状态推导；不参与规则） | 作为状态真源被读回进入 `world_hash` 或存档；GPU 回读结果只做视觉反馈 |
| 覆盖层/数据视图（政治、温度、湿度，烘焙调色板纹理，按需重建） | 覆盖层反写规则数据；每帧重建整张覆盖层（应节流烘焙） |
| 表现插值、动画、UI 合成 | 用 GPU 结果驱动寻路/碰撞/射程判定 |

### 8.3 视觉层架构与带宽估算

```
CPU（权威）:  chunk 热层 / 元素活跃块 / 实体位置 / 天气参数 / FxEvent
   │ 上传（仅活跃块变化或每 N tick）: 定长字节缓冲/纹理（u8/u16 或 storage buffer）
   ▼
GPU（视觉派生）: 2D 渲染 pass / 光照 1/4 分辨率 / 视觉粒子（可选 ping-pong / 四相位 BCA）
   │ 每帧至多 1 次异步回读（PBO + fenceSync / mapAsync），延迟 1 帧；回读仅视觉
   ▼
表现层（渲染 / DataView）；不进入裁决、不进 world_hash
```

- **上传路径**：CPU 每 tick/每 N tick 只上传活跃块或脏块的定长缓冲；渲染侧按 32×32（或 30×30）分块缓存合并 mesh（共享角点、不逐格四边形，`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:37` 的 30×30 `ChunkMesh` 与 `LightRenderer.scaling = 4`）；精灵用紧凑 48 B/实例（`ext-research-rendering-animation-SUMMARY.md`：Bevy 内置 `SpriteInstance` 80 B/实例、20k 精灵 1.6 MB/帧 vs 紧凑 48 B 的 0.96 MB/帧；`bevy_light_2d` 仅作参考：82 点光/128 遮挡/48 步，无法线/昼夜/季节，光照自研）。
- **回读**：若做视觉流体/粒子（如 GPU 视觉层），每帧至多 1 次异步回读，延迟 1 帧（`21-sandspiel:js/fluid.js:802` 的 PBO+fenceSync；WebGL1 退同步）；结果只做视觉反馈。**禁止**每 tick 同步等待 GPU。
- **带宽估算**：`22-sands-of-rust` 的 800×450 BCA 估算约 178 MB/帧 ≈ 10.7 GB/s@60fps【报告估算】（`reports/22-sands-of-rust/REPORT.md` 算术估算）——对桌面 GPU 属轻载，但说明 GPU 模拟的“每帧状态纹理流量”是实打实的固定成本；`24-alien` 的主随机表 128 MiB + 次表 4 MiB 是固定底座【代码事实】。“每世界实例”的 GPU 固定成本必须计入内存预算，不能按“GPU 显存大”忽略。
- **可重建性**：GPU 侧的视觉状态必须能从 CPU 权威状态在 ≤1 帧/若干净重建；存档只存 CPU 权威；测试必须包含“关闭 GPU 视觉层后仍可正确存档/回放/跑基准”。

### 8.4 渲染预算与主线程上传

渲染预算是**独立帧预算**，不与模拟步预算混写（〔R0:C-04/RENDER-01…06、GATE-12、MEM-08〕）：

| 编号 | 项 | 预算/目标 | 状态/来源 |
|---|---|---|---|
| `RENDER-01` | 帧预算 | 16.6 ms/帧 @60 FPS（1080p 独显）；集显 ≥30 FPS（33.3 ms）可玩 | 〔R0:C-04/RENDER-01〕；`[待实测 GAP-P02]` |
| `RENDER-02` | 模拟→渲染快照同步 | 主线程 ≤1.5 ms；UI ≤1 ms（仅变更时） | 〔R0:C-04/RENDER-02、BUD-VIEW〕；`[待实测]` |
| `RENDER-03` | 20k 精灵整帧 | 帧 P95 ≤8.8 ms、1% low ≥55 FPS（B4 退出标准；否则进 B5 自研批次；render-demo 已实测 EV-P17–P24，RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 Sprite 20k 未达、自研实例批次达） | 〔R0:C-04/RENDER-03、GATE-12〕；B10/B11/集显/端到端呈现/UI 中文/真实阴影仍 `[待实测 GAP-P02]` |
| `RENDER-04` | 可见上限/过绘 | 起步可见实体 **≤5,000**；**过绘分档（T-04）：low/medium ≤2.5×、high ≤10×**；可走 480×270 RT 模式 B8 对照；可见上限/过绘分档由 10 §9.4/25 定义 | 〔R0:C-04/RENDER-04/06〕；`[待实测 GAP-P02]` |
| `RENDER-05` | 渲染 LOD 阈值 | 远 `<4`、中 `4–16`、近 `≥16` px/格；滞回 4.0/3.2、16.0/12.8（仅 10 章定义，13/本册只引用）；**仅渲染 LOD 可随镜头，模拟 LOD 由持久模拟状态决定（`C-02/HASH-01` 规则⑥），10/15 章不得以“视野内/镜头内”决定模拟 LOD** | 〔R0:C-04/RENDER-05〕 |
| `RENDER-06` | 渲染降级边界 | 只能降视觉项（光照/点光/阴影/精灵 LOD/RT），**绝不改模拟精度、活跃块、分频与 LOD 成员语义**；可见实体上限/过绘分档由 10 §9.4/25 定义（R2 对齐） | 〔R0:C-04/RENDER-06〕；铁律 |
| `MEM-08` | 纹理内存 | 目标 ≤128 MiB（B12 退出标准），GPU 纹理由 wgpu 诊断单独报告、不计入 CPU RSS | 〔R0:C-04/MEM-08〕；`[待实测 GAP-P02]` |

自动降档规则（与 PB §3.6 一致）：滚动 120 帧 P95 > 预算×1.25 持续 3 s 降一档；恢复需 <预算×0.6 持续 30 s 且距上次降档 >60 s（〔R0:C-04/DEG-07〕）。网格/瓦片选型：保留自研 32×32 分块 mesh（`12-mindustry:.../FloorRenderer.java:37` 的 30×30 `ChunkMesh` 与 `LightRenderer.scaling=4` 为参照）；`bevy_ecs_tilemap`/内置 `TilemapChunk` 作对照；`bevy_pixel_camera` 停更于 0.13，改自研像素相机约 150 行；**Bevy 0.20.1 精确锁 `=0.20.1`**（新仓库尚未动工、视觉层 crate 占位；仅已有 0.18 动工代码或 0.20.1 阻塞时锁 `=0.18.1`；〔R0:C-03/BEVY-01〕、〔R0:R0-DEC-02〕）；运行环境 Rust 1.100.1、edition 2024、`resolver=3`、release `lto=thin`/`codegen-units=1`/`panic=unwind`、`overflow-checks=true`、`#![forbid(unsafe_code)]`、禁 `-C target-cpu=native`、`bincode`/`rand` 不进内核（〔R0:C-03/ENV-01〕）。`bevy_light_2d` 仅作参考（82 点光/128 遮挡/48 步）；字体首选 Fusion Pixel/Ark Pixel/Cubic 11（Zpix 商用收费不用），正文 Noto Sans/Serif SC（`ext-research-rendering-animation-SUMMARY.md`）。

### 8.5 独立 GPU 模式（落沙小游戏/微观演化盘）的准入条件

若未来做独立玩法模式（像素落沙沙盒或微观演化盘），它必须是**独立 crate、独立存档、独立确定性口径**：WebGPU/wgpu compute + 整数 ID 纹理/storage buffer（不学 `22` 的浮点相等匹配与常量 512 循环）+ 乒乓 FBO + 定长 4–16 B/格；配 CPU 参考实现与逐格黄金对拍（两份实现共享同一规则/相位表，防“CPU 两相位 vs GPU 四相位”漂移）；每 tick 至多一次异步回读。它不得污染主世界存档与主循环（A-02 重访信号；`prototype-results` 亦建议“仅视觉/演示”）。

### 8.6 反例清单

- `05-stella-dei` 模拟代码内嵌 GL 调用导致无法无头运行（专题 04 反例；另见 `src/simulation/planet.zig:468-470` 上传与模拟并发被注释合理化）。
- `22-sands-of-rust` 浮点 `timeStep mod 4` 在尾数约 2²⁴ 帧后失真 `[推断]`；CPU/GPU 相位漂移（`src/field.rs:40-61` vs `shaders/compute.frag:72-122`）。
- `21-sandspiel` 的 RG16F 按 RGBA 上传导致 `INVALID_OPERATION` 隐患；`reset()` 不重置 `sync`；存档不保存 `winds/burns/rng/generation`（`21-sandspiel:crate/src/lib.rs:28-44`、`:180-186`、`:201-208`）。
- `24-alien` 禁止把 GPU 当权威或随意重捕获：设备驻留数组描述符让扩容只改设备指针而不重捕获；GC 动态分支被排除在图外（`CudaGraphConfig` 思想可借，GPU 权威不可借）。
- `08-dwarfcorp` 后台线程直接 `Rebuild(GraphicsDevice)`（`ChunkManager.cs:178`、`VoxelChunk.cs:105-127`）。

---

## 9. 网络同步、预测与回滚的架构位置

### 9.1 路线与裁决（D-04）

- **P0–P1 单机确定性**：只做固定步长 + 命令日志 + 周期 StateHash + 回放；`net.enabled=false` 恒关。
- **P2 默认“主机排序的确定性合作锁步”**（门控见〔R0:C-03/NET-01〕、D-04r）：客户端只发**意图**（会话层 `IntentEnvelope` 是 `wb_net` 内部消息，23 章 §1–§2 已登记；不要与内核 `Intent` TYPE-14 混淆）→ 排序者（房主或 `wb_headless serve` 无头排序者）校验并赋 `seq` 与 `commit_tick = host_tick + D`（**`D` 可配 1–4、默认 2**；取 `max(host_tick + D, min_commit_tick)`）→ 广播 `CommandBatch{head: BatchHeader, commit_tick, cmds}`（TYPE-16；`BatchHeader{world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash}`）→ 各端同 `step_world` 重算。**准入门控（全部满足才可启用 Lockstep）**：各端同 `build_hash`＋同平台/架构，或确定性 `DetL2` 已通过；`data_hash`/`rule_hash` 一致；周期 `StateHash`（每 50 tick）一致；失步输出 `.wbd` 取证包；Mod 不一致/非确定性房间**自动回退权威主机状态同步**（`Authority` 可切换 `Lockstep ↔ AuthoritativeHost/StateSync`；状态同步/权威主机镜像是跨平台、非确定、Mod 房与观战的合法回退路线）。
- **断线/中途加入**（〔R0:C-03/NET-01〕）：`wb_save` 全量快照（`SnapshotSource::encode_snapshot`，TYPE-18；必含 RNG 根/子流段 5、`chunks_state` 段 10、暖层/元素层稀疏位图段 18B/18C、`ScheduledOp` 段 16C、`mod_data` 段 20；恢复后 `world_hash` 与主机一致）+ 独立快照 lane（48 KiB 分块，每 tick ≤2 块＝960 KiB/s@10 Hz）+ 加载后按序重放 + **`Epoch: u64` 门控**；快照走 `wb_save::load` 到临时 `World`，全部校验通过再 `mem::swap`。**按档 `max_snapshot_bytes` 与重连超时**：小档 512² 2 MiB/30 s；默认 1024² 8 MiB/30 s；大档 2048² 32 MiB/90 s；压力档 2048² 64 MiB/180 s；`total_bytes ≤ max_snapshot_bytes`（**不再使用 512 MiB 总上限**）。原“50,000 缓冲 / 120 s”来自 34-worldbox-multiplayer，标 `[参考 34/待实测]`，不作冻结常数。
- **状态同步/权威主机镜像**：作为跨平台、非确定、Mod 非确定房与观战的**合法回退路线**（`Authority` 角色切换 `Lockstep ↔ AuthoritativeHost/StateSync`；Mod 不一致/非确定房间自动回退）；**不做 P2P、不做客户端预测回滚**。修正：`12-mindustry` 不是锁步（服务端权威快照 + 输入校验 + 插值 + 尽力种子同步）；`34-worldbox-multiplayer` 是权威主机镜像。

### 9.2 锁步对内核的接口要求（本册关心的部分）

| 要求 | 具体口径 | 出处/锚点 |
|---|---|---|
| 命令模型（R0 类型） | `Command { seq: u64, commit_tick: Tick, issuer: Issuer, kind: CommandKind }`（TYPE-15）；来源由 `Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}` 承载，`CommandKind` 只表示动作类型（不得再用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源）；`BatchHeader { world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash }`（TYPE-16）；`Phase::Command` 只接受 `commit_tick == 当前 tick && seq == last_seq + 1`，缺口请求补发；单机 `Issuer::Local` 走同一分支 | 〔R0:C-03/TYPE-15/16〕；〔R0:C-02/STAGE-01〕；专题 14 M1；`13-widelands:src/network/gamehost.cc:706-721` |
| 确定性预算 | 一切影响状态的切片按固定工作量（路径 `C-04/PATH-01` 的 256/64/384/512/2048/4096/8；积分 `INTEGRATE` 默认关、fallback=`DeferredSettlement`；`EVO` 默认关、仅 `Background/Periphery` 持久分区），完成 tick 与机器无关（R9；〔R0:R0-DEC-13/15/17/18〕）——否则同样第 N tick 两端状态不同 | 专题 11 冲突 5；〔R0:C-04 引言、PATH-01〕 |
| LOD 锁定 | 每实体更新率/LOD 档位由逻辑规则固定或随存档保存，不从渲染相机推导；回放/联机锁定同一档位 | 裁决 C-03；〔R0:C-04 §4.7 第 3 条〕 |
| 积分等价 | 活跃块积分（`INTEGRATE`）默认关闭；仅 DA-11 严格等价（同 tick `world_hash` 相等）通过后才启用；未通过 fallback=`DeferredSettlement`；误差界只作观测 | 裁决 D-02/D-02r；〔R0:C-02/SYS-0018、C-04/GATE-04、R0-DEC-15〕 |
| 状态哈希与取证 | `StateHash { tick, world_hash: [u8;32], parts: PartsHash }`（TYPE-17）分部件 + `SyncRing`（64 tick 命令 seq/事实摘要环）+ `.wbd` 证据包（meta/save_prev/commands/hash_reports/sync_ring/perf）；失配默认只重同步失步端（`pause_on_desync=false` 仅调试/赛事开） | 〔R0:C-03/TYPE-17〕；专题 14 C5/C6/M2；`13-widelands:src/network/gamehost.cc:2105-2180` |
| 内容/规则握手 | `content_hash/rule_hash`（含影响模拟的字段值）+ `SnapshotSource::content_hash/rule_hash`（TYPE-18）+ `WB_API_VERSION`；版本不符拒绝；命令每类消息声明 min/max 长度；锁步准入门控 5 项与按档 `max_snapshot_bytes`/超时见〔R0:C-03/NET-01〕 | 〔R0:C-03/TYPE-18、NET-01〕；专题 14 M5/避坑 8 |
| 回放同源 | 回放 = 初始存档 + RNG/种子 + 命令日志 + 外部输入录制；联机 = 同一命令日志 + 周期哈希；重连 = 同一存档字节 | 专题 14 C13；`13-widelands:src/logic/replay.cc:53-56` |
| 时间控制 | 倍速/暂停/单步只有排序者能发（作为命令）；`commit_tick` 按 tick 而非墙钟定时；慢端弹性追赶/等齐不改规则与哈希 | 专题 14 C9；`17-project-alice:src/network/network_containers.hpp:53-65` |

### 9.3 为什么不做预测回滚

SS14 的预测回滚是为高频动作游戏设计：共享逻辑两端跑 + `_pendingInputs` 重放 + `ResetPredictedEntities` 回滚被预测改过的组件 + `ComponentHandleState` 幂等恢复（`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637`、`:704`）。它要求所有可预测状态可序列化且回滚幂等，成本极高；上帝模拟的操作是低频、全局、可等待的（放灾难、画地形、调时间），本地用笔刷/光标预览即可（专题 14 C11）。“同步全局随机种子当确定性”也不可靠（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633` 源码注释自认 “far from a guarantee”），内核从第一天就用无状态派生随机流。状态同步若启用，需同时具备脏组件+字段增量、PVS/距离降频与客户端插值（`14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:287-300`；`16-veloren:server/src/sys/entity_sync.rs:246-298`；`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231`），属于 P3 级工程，不提前做。

### 9.4 失步证据包与验收

- `.wbd` 证据包字段：`meta.json`（构建哈希、内容哈希、规则哈希、主机信息）、`save_prev`、`commands`（最近 N tick）、`hash_reports`（分部件哈希）、`sync_ring`、`perf`（阶段 P95/活跃块/alloc）。
- 验收门：`DetL1`（同构建×同平台×同种子×同命令×同线程数，每 50 tick `world_hash`/`StateHash` 一致；1T vs 8T 一致为门禁子项）；进程内双实例 10,000 tick 每 50 tick 哈希一致；`wb_headless replay --compare`；`--compare-threads 1,8`；D9 镜头/热块不变性；分批 1/2/5 与逐步一致；槽位交换/意图逆序不改变裁决；锁步门控检查（build/平台或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`max_snapshot_bytes`/重连超时、`D∈1..4`）纳入 GATE-15（专题 12 §M8/专题 14 M3；〔R0:C-04/GATE-15、C-03/NET-01〕）。

---

## 10. 大型工程可维护性与性能回归

### 10.1 系统爆炸与阶段表治理

**治理的元规律**（专题 04）：所有可持续的系统拆分都按“变化频率”切分——变化最快的（内容、数值、行为树、配方）外置成数据；变化中等的（系统逻辑）按领域切成小模块、用显式顺序粘合；几乎不变的（主循环、坐标系、序列化格式）固化并配迁移密码。反例是把“变化快”的东西硬编码进“变化慢”的代码：`09-goblin-camp` 规则全硬编码（`Game.cpp` 3,004 行、`NPC.cpp` 3,650 行、唯一单测只测 `Coordinate`）、`02-gaia-maker` 的 `BuildingEffect` 在四个文件各自 `match`、`10-project-porcupine` 原型失败仍注册。

**本项目的五条治理处方**：

1. **阶段表是唯一编排点**：`PHASES` 写死顺序或启动期拓扑；每阶段声明 `reads/writes/budget/due()`；`SystemId` 一处登记；CI 钉住阶段顺序快照；并列按 `SystemId` 升序。新增系统 = 在阶段表加一项 + 登记 + 测试，不允许散落在多个 `match`。
2. **规则原语化 + 单一数值出口**：数据只引用已注册原语（条件/效果/反应表）；新增机制 = 新原语 + 单点注册 + 校验 + 测试（专题 04 C04-10/C04-11；`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19`、`:48` 是单一管道正例；`02-gaia-maker` 的 `linear_interpolation` 查表是参数化正例）。
3. **失败面治理**：字符串 ID 配加载期/启动期存在性校验（`KeyVerifier` 式）或代码生成常量；加载失败拒绝注册并给行号；运行期失败带上下文与限频告警，禁止空 catch/静默丢（`33-zhulu-rebuild` 字符串类型名补丁解析到 0Harmony 使 5 个守卫空枪是实锤；`08-dwarfcorp` 570 处空 catch）。
4. **诊断可观测性是一等公民**：阶段耗时直方图、事件/队列深度、预算超限、拒绝命令原因、活跃块数、LOD 档位分布、`alloc_per_step` 全部可查（`14-space-station-14` 的 Prometheus 直方图与 `ToPrettyString` 经验：事件链隐式，调试靠指标与日志）。
5. **死代码/双轨/接口在而调度不在**是坑：`12-mindustry` 的 `EntityGroup.fixedUpdate` 定义未调用（静态结论，Q7 待复核）、`26-worldengine` 的 `is_applicable()` 从未被调用、`09-goblin-camp` 的 Python 桥调用全注释——功能要么接入并测，要么删；接口存在性由测试/CI 断言调用。

**代码生成纪律**（专题 04 C04-9/冲突 9）：重复不足 8–10 个变体、或逻辑本身是需要精细调试的规则（AI 决策、经济公式、寻路）时手写；跨切面样板多到必然漂移时才生成（网络状态、IO 迁移、池化、分组、时间表）；生成物要能用 `cargo expand` 审阅 + 金样测试；生成器与手写共用同一 schema 源；Rust 侧首版用 serde 派生 + 少量 `#[derive(Validate)]/#[derive(ContentHash)]` 宏 + 类型登记簿宏，不写独立生成器。

### 10.2 可观测性：四口径、指标与 span

**四个口径分开报，永不混用**（草案 13 §2.1；专题 11 C12）：

| 口径 | 定义 | 谁测 | 回答 |
|---|---|---|---|
| 模拟步耗时 `step_ms` | 阶段 1 开始到阶段 8（含发布）结束的墙钟时间，按步统计 P50/P95/P99/max | 模拟线程内 `Instant::now()` | 内核一次多快 |
| 渲染帧率 `fps` | 主线程每帧完成次数/秒（含快照同步、UI、GPU 提交） | `wb_app` 帧间隔 | 画面流不流畅 |
| 实测倍率 `speed_achieved` | 已提交步数 / 墙钟应完成步数 × 请求倍率；HUD 读“已提交步数” | 调度器累计 | 倍率是否兑现 |
| 吞吐 `throughput_sps` | 步/秒（或每秒有效事件/规则求值数） | 基准 | 处理能力量级 |

**过程指标（写进 bench JSON）**：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier{L0,L1,L2,L3}`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`、`alloc_per_step{p95,max}`、`mem_mib`、`save_bytes`、`hash_ms`、`snapshot_sync_ms`。历史教训：前作“绘制 FPS 198 但整世界 33 步/秒”是把四个数混为一谈（草案 13 §2.2）。

**span 与工具**：阶段/分区 `#[tracing::instrument(skip_all)]` 在 `#[cfg(feature = "trace")]` 下编译，release 常规路径零开销；`wb_headless --features trace -- bench … --trace` 输出每阶段 P95 与路径扩展直方图；`egui` 性能面板仅 debug；`tracing-chrome`/`cargo flamegraph`/VS 并发可视化/dhat；Bevy `FrameTimeDiagnosticsPlugin` 仅 debug。

### 10.3 基准方案：命令、采样、报告与门槛

**基准命令（草案 13 §8.1；研究稿 §5.6 扩展）**：

```bash
# 三档全跑、预热 200 步、测 20,000 步、输出 JSON
wb_headless bench --profile all --seed 3271 --warmup 200 --ticks 20000 --out bench.json
# 单档 + 指定人口 + 指定线程 + 内容档
wb_headless bench --size 1024 --persons 2000 --abstract 20000 --content C1 --threads 1 --out b.json
# 倍率模式：以 100× 请求跑 60 秒墙钟，报告实测倍率
wb_headless bench --size 1024 --speed 100 --seconds 60 --report-achieved
# 路径/Tier/轨迹
wb_headless bench --path-bench --tier-bench --features trace --trace
# 确定性门禁
wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8
wb_headless replay --save-every 400 --resume --compare-hash
```

**采样规则**：每档预热 ≥200 步、测 ≥20,000 步（或 ≥60 s）；每档跑 3 次取 P95 中位数并报波动（>10% 标“环境不稳定”）；报告必须带 host 元数据（CPU 型号/核数、GPU、RAM、OS、电源模式、构建哈希/命令、线程数、是否 release、`rustc` 版本、种子、内容档）；禁止拿 512² 替 2048² 说话；禁止把自述/估算冒充实测。**`prototype-results` 的实测条件**（i7-12700H/20T、Win11、约 50% 背景负载、run2 尖峰、3 次中位）必须随数字一起引用；正式基线须空闲机复测（`prototype-results` [待验证]）。

**Bench JSON 字段（最小集）**：`tier, map_size, persons, abstract_pop, content_tier, tick, step_ms{p50,p95,p99,max}, phase_ms_p95[8], throughput_sps, speed_achieved, fps, active_chunks{p50,max}, entities_by_tier, ai_evals_per_tick, rules_evaluated_per_tick, path_requests{issued,completed,unknown,pending}, path_ms_p95, flow_fields_built, alloc_per_step{p95,max}, mem_mib{peak,steady}, save_bytes, save_ms, hash_ms, snapshot_sync_ms, host{…}`。

**回归门槛（CI 失败条件）**：相对上一已接受基线，① 同档同人群的 `step_ms.p95` 退化 >10%；② `alloc_per_step.p95` 从 0 变非 0；③ `path_requests.unknown / issued > 5%`；④ `rules_evaluated_per_tick` 异常放大（>基线 ×1.2 且非内容档变化）；⑤ `active_chunks` 异常增长（>基线 ×1.2）；⑥ 确定性门禁任一失败（线程 1/8、分批 1/2/5、D9 镜头/热块不变性、存读续跑哈希一致、坏档/高版本拒绝）。确属必要的退化须同提交附决策笔记，只允许记录差距、不允许偷偷改阈值（草案 13 §12）。

**存档/读档/哈希基准**：`save_ms`、`load_ms`、`save_bytes` 随 bench 同报；存档校验用 CRC32/xxhash/blake3（避免逐字节 FNV-1a：5.34 MiB 时另占 5.52 ms ≈80%，EV-P14【原型实测·开发机】`[原型未迁移]`）；读档校验通过后才切换世界。

### 10.4 CI 门禁清单（可直接抄进仓库；对应〔R0:C-04/GATE-01…15〕）

| 门禁（〔R0:C-04/GATE-*〕） | 命令/做法 | 失败阈值 | 现状/引入阶段 |
|---|---|---|---|
| 格式/静态检查 | `cargo fmt --check && cargo clippy --workspace --all-targets -D warnings` | 任意告警 | 已可执行；P0 |
| GATE-01 热层尺寸与偏移 | `size_of::<TerrainBase>() == 16`、`align == 4`、`offset_of!` 表（C-01/INV-01） | 断言失败 | **已激活**（编译期） |
| GATE-02 crate 依赖方向 | §3.5 依赖图；`cargo tree -p wb_sim` 禁 `bevy/wb_net/wb_script/wb_mod/wb_narrative`；`wb_render` 禁 `wb_sim/wb_save`；`wb_script` 不出现在任何依赖（保留名门禁）；`wb_api` 无引擎依赖；**13 active + 1 reserved** | 出现禁止 crate | **已激活**（M0 起） |
| GATE-03 确定性 `DetL1` | 同构建×同平台×同种子×同命令×同线程数×同 `data_hash`，每 50 tick `world_hash`/`StateHash` 逐字节一致；**1T vs 8T 亦一致（GAP-P04）作为 `DetL1` 门禁子项**；跨平台/跨构建走 `DetL2`/`DetL3`（不承诺 `DetL1`） | 哈希不一致 | **待激活**（原型仅证局部 CA/跳过/并行一致：EV-P16）；P0 |
| GATE-04 局部/并行等价 | 脏块跳过==全量；按块并行==串行；**积分补结==逐步精算（DA-11/D12-08，同 tick `world_hash` 相等）——未通过则 `INTEGRATE` 默认禁用，fallback=`DeferredSettlement`（同函数固定工作量分帧）；误差界只作观测、不得替代 D9 哈希相等** | 不等 / 未过仍启用积分 | 部分已激活（sim-core 11 单测全过；生产规则待迁移；积分等价未实测 → 默认关）；P1 |
| GATE-05 存档往返 | 写→读→续跑 100 tick 的 `world_hash` 与原实例一致；TOC/`file_hash` 校验通过；无数据丢失 | 不一致/校验失败 | 待激活；P1 |
| GATE-06 `world_hash` 范围 | 覆盖 C-01 热层/已分配暖层/元素层/实体/事件事实；**不含** `narrative_log`、`shadow`、UI、槽位/容器顺序；**懒分配层按 `C-01/INV-09` 规范化：已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实后再哈希）；`SPARE4/SPARE7`/保留位恒 0；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`** | 范围不符/规范化缺失 | 待激活（随实现）；P1 |
| GATE-07 热路径零分配 | debug `Counting` 分配器断言 `alloc_per_step.p95 == 0` | 非 0 | 待激活（GAP-P11）；P0 可先作软门禁 |
| GATE-08 PathQueue 守卫 | **固定工作量配额（`C-04/PATH-01`）为逻辑调度判据**：`PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`；墙钟 `path_ms_p95 ≤ 1.0 ms` 为**峰值上限/验收与降级触发阈值**（常规 0.20–0.40 ms 摊销、规划峰值子预算 0.50 ms@1024²），**不作逻辑完成/失败判据**；超限走节流/分帧/欠账且不产生非法步 | 配额越界/非法步 | 待激活（GAP-P18）；P1 |
| GATE-09 单步性能档 | 512² P95≤2/P99≤4 ms；1024² ≤4/≤8 ms；2048² ≤8/≤16 ms；压力 ≤12/≤24 ms；3 次取 P95 中位并报波动 | 超阈值 | 待激活（`wb_headless bench` 未建；GAP-P18）；P1 |
| GATE-10 内存上限 | 稳态 RSS：512²≤192 MiB、1024²≤512 MiB、2048²≤1 GiB、压力≤2 GiB；分项 `mem_mib` 与 GPU 纹理分开 | 超上限 | 待激活（GAP-P18）；P1 |
| GATE-11 存档体积 | 512²≤2 MiB、1024²≤8 MiB、2048²≤32 MiB、压力≤64 MiB（地形压缩后）；含 mod/narrative 样例往返 | 超体积 | 待激活（GAP-P13）；P1 |
| GATE-12 渲染退出基准 | B1–B12：60 FPS 帧预算；B4 20k 精灵帧 P95≤8.8 ms 且 1% low≥55 FPS；B10 截图逐像素一致；B11 像素吸附；B12 纹理≤128 MiB；**render-demo 已实测（EV-P17–P24，RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 Sprite 20k 未达、自研实例批次达）；B10/B11/集显/端到端呈现/UI 中文/真实阴影仍 `[待实测 GAP-P02]`**；过绘分档 low/medium ≤2.5×、high ≤10×（T-04），可见上限/过绘由 10 §9.4/25 定义 | 未达 | 部分已出数、**正式门禁待 `wb_app`**；P1 |
| GATE-13 脚本隔离（保留门禁） | 当前 `wb_script` 保留未创建（I-01 B adopted，C-lite deferred）→ 校验 `wb_sim`/`wb_app`/`wb_headless` 无脚本依赖、核心每 tick 循环脚本调用计数==0、`wb_api` 仅保留端口；**script-bench 已实测（EV-P25–P28），0.4 ms 为 M-05 的 P3 条件预留、非当前契约值**；若 C-lite 重访通过再激活完整门禁（`OnThink/OnEvent/OnSpawn/OnDeath` 决策边界**超出 C-04 四类扩展，重访需新裁决**；每 tick 总预算熔断；失败回退原生 AI） | 出现脚本依赖/调用 | 已激活（保留门禁部分）；完整门禁待 C-lite 重访（GAP-P03 已有 EV-P25–P28） |
| GATE-14 裁决无浮点/无哈希序 | 模拟裁决路径 `f32/f64` 静态扫描零命中（显示/生成白名单除外）；`HashMap::iter` 不进结果；`#![deny(clippy::disallowed_methods)]` | 命中 | 已激活（代码规则可起）；P0 |
| GATE-15 确定性回放与联机门控 | `wb_headless replay` 同 seed+`rule_hash`+`data_hash`+命令日志+外部输入 → `world_hash` 与 `NarrativeLog` 哈希一致；content/rule 不一致拒载（`content_mismatch_rejected`）；双实例 loopback 每 50 tick 哈希一致（`net_two_instance_equal`）；**`C-03/NET-01` 锁步门控检查**（同 build/平台或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`max_snapshot_bytes`/重连超时、`D∈1..4`） | 不一致/未拒载/未过门控 | 待激活（CLI/网络未实现）；P1 |
| 内容 lint / 金种子 / 损坏注入 / 笔记 | 原型引用/范围/环、未读字段审计、三组测试骨架、`data_hash`/`content_hash`；`scenario.toml`+种子 135/136/3271；截断/位翻转/高版本/缺段/伪造 `total_bytes`；`verify-agent-note-*` | 任意错误 | P0–P1 |

### 10.5 实测数字台账（`prototype-results.md` / `PERF_BUDGET.md` / `evidence-ledger.md` §7.2，带状态戳）

下表只摘本册直接引用的条目，完整表见 `synthesis/blueprint/prototype-results.md` 与 `synthesis/blueprint/PERF_BUDGET.md`（v1.1）；编号/口径以 `synthesis/blueprint/evidence-ledger.md`（v1.2）§7.2 为准（EV-P01…P16＝sim-core，EV-P17…P24＝render-demo，EV-P25…P28＝script-bench 均已登记；`[原型未迁移]` 者不作验收阈值）。所有条目为【原型实测·开发机】`[原型未迁移]`（未附 fixture+test+差异说明的正文引用不写成验收阈值）：`i7-12700H/20T · Win11`、`rustc 1.100.1`、release、`opt-level=3, lto="thin", codegen-units=1`、3 次运行取中位、测试期间约 50% 背景负载；`[波动]` 项按量级使用。

| 编号 | EV-P（〔R0:C-04 锚点〕） | 基准项 | 实测 | 对架构/预算的含义 |
|---|---|---|---|---:|
| M-01 | EV-P01 / EV-P02 | CA 串行全图 1024²/2048² 动态期 | 1.79 / 7.74 ms/tick（1.71 / 1.85 ns/格） | 全图扫描最坏值**禁止作为常态**（〔R0:C-04/§4.2.1〕）；2048² 占 8 ms 大档预算 96% → 必须活跃块+积分 |
| M-02 | EV-P03 / EV-P04 | 脏块跳过（动态 / 静止 / 局部笔刷 / 降雨）1024² / 2048² | 0.408/0.982 ms；2.1/8.1 µs；0.080/0.124 ms；0.773/1.54 ms | 收益 4.3×/8.3×、≈800×/860×、24.5×/57.4×、2.6×/4.8×；2a 常规活跃块 0.30–0.60 ms，活跃块 >10% 或 2a >0.60 ms 触发 DEG-01 |
| M-03 | EV-P05 / EV-P16 | 并行 CA 2/4/8/20 线程（全量） | 1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89×；逐字节一致 | 8 线程拐点；纯局部规则+双缓冲可保确定性（GATE-04 局部已激活） |
| M-04 | EV-P06 | 并行 CA + 脏块（8 线程，降雨） | 0.405 / 0.752 ms（仅 1.9×/2.05×） | 工作量 <0.3 ms 不并行 |
| M-05 | EV-P07 / EV-P08 / EV-P09 | 空间哈希 10 万点：构建/查询/动态 | 3.29 ms（32.9 ns/点）；1.03–1.11 µs/次（朴素 81.4 µs）；46.6 ns/op | 满足矩形查询 ≤2 µs；建议换 CSR 去堆分配；10k 动态移动 ≈0.47 ms |
| M-06 | EV-P10 / EV-P11 | A* 短距（8–32 格）/长距（≈150 格） | median 8.6 µs / 381 µs；长距扩展中位 2525，944/1000 超 384 | 384 预算只配短途；长途走流场/分区粗图 |
| M-07 | EV-P12 | 流场 BFS 建场 256² / 回溯 | 1.96 ms（p95 2.40）/0.5–0.8 µs | 1 ms/tick 分片需 2–3 帧；盈亏平衡 ≈5 次长距 A* 或 230 次短 A* |
| M-08 | EV-P13 | RNG PCG32 / xoshiro256** / fBm 4 倍频 1024² | 1.12 / 0.96 ns/u32；40.5 ms（38.6 ns/格） | 随机不是瓶颈；fBm 只能生成期/缓存 |
| M-09 | EV-P14 | 存档 10 万实体 5.34 MiB：手写编/解；FNV-1a；bincode | 1.22 / 1.38 ms；FNV-1a 5.52 ms；1.54 / 2.32 ms | 校验改 CRC/xxhash/blake3；不用 bincode（3.0 墓碑版）；存档压缩/体积 GAP-P13 待实测 |
| M-10 | EV-P15 | 调度 100 万轻量实体：全扫/过滤/掩码/桶索引/相位分组 | 0.705 / 3.49 / 2.63 / 3.09 / 0.103 ms | 错峰过滤只有在相位分组连续存放时才划算；否则顺序全扫 |

**当前状态与未结项**：① `synthesis/blueprint/PERF_BUDGET.md` 现行 **v1.1**（已落盘，含 EV-P01…P35 与 GAP-P01…P23；预算数字与分配唯一权威仍是〔R0:C-04〕，PB 是实测数字与口径唯一来源）；② `evidence-ledger.md` 现行 **v1.2**（§7.2 已登记 EV-P01…P35：sim-core/render-demo/script-bench/content-schema/pixelfx；逐项 fixture/test 仍待绑定）；GAP-P17 已由〔R0:C-04 §4.2.1〕关闭，GAP-P21 已由 Move 口径关闭，GAP-P15（2b 元素层 0.50 ms、2048² 2b 1.50 ms）与 GAP-P18（整机基准）待实测；③ `prototype/render-demo`、`script-bench` 已实测并登记（EV-P17…P28），B4 内置 Sprite 20k 未达/自研实例批次达，B10/B11/集显/端到端/UI 中文/真实阴影仍 `[待实测 GAP-P02]`，正文不把 `[原型未迁移]` 数字当阈值；④ `prototype/sim-core` 的 `[待验证]` 清单（tick 奇偶规则、16×16 vs 32×32 块、生产物理复杂度、Dijkstra 流场、A* 堆/tie-break、分层长途、CSR 重建、CRC 实测、分组迁移成本、空闲机复测）未完成；⑤ `INTEGRATE` 与 `EVO` 在 `freq.ron` 默认 `enabled=false`（前者仅 DA-11 严格等价通过后启用、fallback=`DeferredSettlement`；后者开启时仅 `Background/Periphery` 持久分区）；⑥ `BlockPresence` 按 CH-09 校正为 768 B/chunk（1024² 768 KiB、2048² 3 MiB），PB/13 旧“96 B/chunk”待同步。

### 10.6 性能问题排查顺序

```
单步 P95 超预算？
├─ 1. 先看 active_chunks / 活跃实体 / LOD 档位分布 → 是否“该冷的块不冷”
│     ├─ 是 → 查 hot 判定、活跃集维护、最近编辑时间窗、邻块唤醒（3×3 放大）
│     └─ 否 → 继续
├─ 2. 看阶段 P95 直方图 → 定位到 8 阶段之一（只读并行阶段拆到分区）
│     ├─ 阶段 2 环境 → 活跃块数 × 每块规则成本；能否分频/降频/静态方向偏好
│     ├─ 阶段 3 感知 → 空间桶查询次数；是否每 tick 查全表；候选半径是否过大
│     ├─ 阶段 4 规划 → ai_evals_per_tick / path_requests；是否每候选 A*；是否每 tick 重建候选 Vec
│     ├─ 阶段 5 裁决 → Intent 数 × log I；是否浮点排序/稳定排序回退
│     └─ 阶段 6-8 → 保管事务/事件文本/哈希/发布差量
├─ 3. 看 alloc_per_step / 帧间抖动 → 是否热路径分配、String/format!、HashMap 新建、Vec 扩容
├─ 4. 看线程并行收益 → 分区工作量是否失衡；阶段工作量 <0.3 ms 时并行不划算
├─ 5. 看缓存命中 → revision 是否频繁全局失效；派生缓存是否每 tick 重建
├─ 6. 最后才考虑 SIMD/自定义渲染管线/GPU 视觉层（顺序：活跃集 → 分频错峰 → 预算状态机 → 只读并行 → 发布副本 → GPU）
```

（优先级顺序照抄专题 04 决策树 Q5：① 活跃集/脏标记（10×）→ ② 分频 + 哈希错峰（5–10×）→ ③ 帧预算可续状态机 → ④ 只读→私有缓冲→串行提交并行 → ⑤ 后台发布只读副本 → ⑥ GPU 视觉层。）

---

## 11. 版本 A/B/C 权衡汇总与开放冲突

### 11.1 关键议题 A/B/C 权衡表

| 议题 | A（选定） | B | C | 选择理由/重访 |
|---|---|---|---|---|
| 内核存储 | 显式 SoA + 世代槽位 + 分域列式表 + 稀有旁表 | 运行时 ECS 作数据库 | Actor 内核 / 编译期拼装 | D-03；重访三条触发见 §2.3 |
| 调度 | 8 阶段（+`Publish` I/O 子步）+ `SystemId` §2.2 总表 + 启动期依赖断言 | 声明式拓扑（SS14/Thrive 式） | 事件驱动/月步进/跳期（Worlds 式） | 阶段数 <30 固定表足够；宏观层用分频+时间轮；跳期仅宏层且须补偿（专题 05 冲突 05-1） |
| 确定性口径 | **`DetL1`** 同构建×同平台×同种子×同命令×同线程数×同 `data_hash` 逐字节一致（基线）；线程无关（1T/8T 同哈希）作为 `DetL1` 门禁子项 | `DetL2` 跨平台（查表/钉版 libm）渐进 | `DetL3` 全定点（仅热点/失败时） | D-02；〔R0:C-04/GATE-03、C-02/HASH-01 规则⑥〕；`DetL1` 是首版硬门禁，`DetL2` 不阻塞主线；模拟档位写 `LOD0–LOD3`、测试层写 `T0–T9` |
| 倍速 | 每帧多跑整数刻 + 批上限 + 欠账钳制 + 如实报告 | 放大 dt/TimeScale（Thrive/Veloren） | 跳时间/日期跳跃（Worlds/dfhack） | 规则层只允许 A；B 仅纯表现；C 仅宏层 |
| 切片预算 | 固定工作量（节点/瓦片/条数、元素格、评估次数、请求条数） | 墙钟毫秒（SS14 3 ms；仅验收目标/降级触发/遥测） | 工作线程后台切片 | 〔R0:R0-DEC-13〕；裁决 R9；墙钟不决定单步结果 |
| 并行 | 只读阶段固定分区 + 私有缓冲 + 有序合并 | 工作线程写世界 | GPU 计算权威 | 专题 11 冲突 1；前两者只留“只读→私有缓冲→发布副本” |
| 活跃/离屏 | 活跃块精算 + （`INTEGRATE` 默认关；DA-11 严格等价通过才启用，fallback=`DeferredSettlement`）+ 模拟档位 `LOD0–LOD3`（只看模拟状态） | 每 tick 全量 | 相机 LOD（rim-rs） | D-02/D-02r、C-03；〔R0:C-02/SYS-0018、C-04/GATE-04、R0-DEC-15/19〕；相机 LOD 违反铁律 R12 |
| GPU | 视觉层（渲染/光照/视觉粒子/覆盖层）+ CPU 权威 | GPU 常驻权威 + 零拷贝（ALIEN） | 混合回读（Sandspiel） | A-02/D-03；独立落沙模式可另立 crate |
| 联机 | 主机排序确定性锁步（P2；门控见 `C-03/NET-01`）+ 快照 cut-over + `Epoch: u64` + 按档 `max_snapshot_bytes` | 服务端权威状态同步/权威主机镜像（跨平台/非确定/Mod 房合法回退路线；`Authority` 可切换） | 预测回滚（SS14 式） | D-04/D-04r；〔R0:C-03/NET-01、R0-DEC-16〕；不做 P2P 与预测回滚 |

### 11.2 开放项、待验证与需主进程/R2 处理事项（R0 v0.3.1 口径）

以下条目不是“推翻裁决”，而是 R0 v0.3.1 生效后仍缺输入、待实测或需 R2 统一的事项（已同步 `INBOX.md`）：

1. **数字来源已按现行版本对齐**：R0 `CONTRACTS-R0.md` 现行 **v0.3.1**；`PERF_BUDGET.md` 现行 **v1.1**（已落盘；实测数字与口径唯一来源）；`evidence-ledger.md` 现行 **v1.2**（§7.2 已登记 EV-P01…P35：sim-core EV-P01–P16、render-demo EV-P17–P24、script-bench EV-P25–P28、content-schema EV-P29–P32、pixelfx EV-P33–P35）；GAP-P17 已由〔R0:C-04 §4.2.1〕关闭、GAP-P21（Move 0.40 ms vs 0.47 ms）已按 ≤~8,500 具名移动/tick 关闭；GAP-P15（2b 0.50 ms、2048² 2b 1.50 ms）与 GAP-P18（整机基准）待实测。需 R2 核对 13/09/11 章与 PB v1.1 口径一致（planning 0.80、PathQueue 1.0 峰值上限、2b 0.50 纳入 2a+2b）。
2. **8 阶段与旧九行预算的统一**：〔R0:C-02/STAGE〕已把 8 阶段 + `Publish` I/O 子步定为唯一口径，旧 PB §3.3/草案 13 §1.4 九行（含 planning 1.00、commit 0.60 等）deprecated 且 PB §3.3 v1.0 旧数只可引 EV-P；本册已改写，建议蓝图 02/13 在 R2 同步。
3. **草案 02 §2 依赖箭头（文档级）**：旧箭头暗示 `wb_render→wb_save→wb_sim`；〔R0:C-03/CRATE-*〕已冻结 13 active + reserved `wb_script`、无 `wb_engine`/`wb_replay`/`wb_testkit`、`wb_save` 不依赖 `wb_sim` 实现（经 `SaveSectionProvider`）；`wb_render` 是否拆 Bevy 子 crate 仍 `[待验证]`（〔R0-OPEN-12 类/Q12〕）。建议 R1/R2 同步修订草案 02 §2。
4. **积分推进（`INTEGRATE`）**：〔R0:C-02/SYS-0018、C-04/GATE-04、R0-DEC-15〕已裁决—默认 `enabled=false`；仅 **DA-11 严格等价（补结与逐步精算同 tick `world_hash` 相等）** 通过后启用；未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）；误差界只作观测、不得替代 D9 哈希相等。残余工作：实现 DA-11 与 D9（镜头/热块不变性）测试并写入 CI；R2 同步 03/13/02 章。
5. **实测数字的环境条件**：sim-core 测试机约 50% 背景负载、run2 尖峰、若干项 `[波动]`；render-demo 为 RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy（另含 Bevy 对照）；script-bench 为单机/内存实例口径。三组均已登记 EV-P，但逐项 fixture/test 与允许使用章节仍待台账绑定（`[原型未迁移]`）；空闲机按草案 13 §12 复测并形成基线 JSON 之前，表 M-01…M-10 与 EV-P17…P28 数字只作量级判断，不作验收阈值（GAP-P18）。
6. **`tick` 奇偶依赖与块尺寸的放大效应**：EV-P03 提示“每变化 1 块 ≈ 多算 18 块”；建议元素/火/水规则改静态方向偏好（按格哈希）或只唤醒受影响边界邻块，并把 16×16 vs 32×32 块纳入对比 `[待验证]`（GAP-P08）。该项影响活跃块预算与 2a 峰值 0.60 ms，排入 P1 性能专项。
7. **2b 元素/粗格场预算与 `CELL=4`**：〔R0:C-04/STG-2B〕0.50 ms 峰值、ENV-02 活跃元素格 ≤64,000/tick、粗格 ≤16,000/tick 为 `[推算，待实测 GAP-P15]`；`SYS-0013 AIR` 的粗格 `CELL=4`（1024²→256²）v0.3 冻结，16×16 瓦片粗格列为 Phase 2 重访（走变更流程）；若 19 章实测超出，走 R0 变更流程而非章内另调数。
8. **人口术语与 LOD 命名**：〔R0:C-04/TIER-*〕小/默认/大档为“统计群体（单位）”5,000/20,000/80,000，仅压力档“抽象人口”200,000（显式标注）；本册已改。v0.3 起确定性分级写 `DetL1/DetL2/DetL3`、模拟档位 `LOD0–LOD3`（`Loaded/Settled/Periphery/Background`）、测试层 `T0–T9`；建议 02/04/08/13 章同步并保留别名注。
9. **联机快照/重连口径已冻结（剩余为协议回归）**：〔R0:C-03/NET-01〕冻结按档 `max_snapshot_bytes` 与重连超时 2 MiB/30 s、8 MiB/30 s、32 MiB/90 s、64 MiB/180 s（`total_bytes ≤ max_snapshot_bytes`，**不再用 512 MiB**）；`D` 可配 1–4 默认 2；`Authority` 可在 `Lockstep ↔ AuthoritativeHost/StateSync` 切换，Mod 不一致/非确定房间自动回退；“50,000 缓冲/120 s”仅作 `[参考 34/待实测]`。`IntentEnvelope` 归 `wb_net` 内部类型（23 章 §1–§2 已登记），不占 C-03/TYPE-01…22。
10. **render-demo 已登记，剩余渲染项**：EV-P17–P24 已入 ledger v1.2 与 PB v1.1（B4 内置 Sprite 20k 未达、自研实例批次达；离屏无呈现、非 Bevy）；B10 截图逐像素/B11 像素吸附/集显/端到端呈现/UI 中文/真实阴影仍 `[待实测 GAP-P02]`，正式门禁待 `wb_app`/GATE-12。过绘分档 low/medium ≤2.5×、high ≤10×（T-04）；10/15 章“视野内/镜头内”LOD 措辞由 R2 按 `RENDER-05/06` 回改。
11. **`wb_script` 与 script-bench**：I-01 B adopted、C-lite deferred；`wb_script` 保留名不创建；script-bench 已实测（EV-P25–P28），**0.4 ms 仅为 M-05 的 P3 条件预留、非当前契约值**（当前 `BUD-SCRIPT=0`）；重访时 `OnThink/OnEvent/OnSpawn/OnDeath` 决策边界超出 C-04 四类扩展，需新裁决（〔R0:C-04/GATE-13、BUD-SCRIPT〕）。
12. **R0 `C-04` 常规/峰值两列待 `wb_headless bench` 实测验证**：GATE-09 待激活（`wb_headless bench` 未建）；M13 以空闲机复测落基线 JSON，再由主进程回填 `PERF_BUDGET.md` 与 R0 预算（不改行号）；GAP-P18 关闭前不得宣称达标。
13. **`BlockPresence` 768 B/chunk 口径待 PB/13 同步**：16×u64/块/层×6 层＝768 B/chunk ⇒ 1024² 768 KiB、2048² 3 MiB（CH-09/`prototype-results.md` 校正；旧“96 B/chunk/96 KiB”口径作废）；本册 §5.2/§5.5 已改，PB §3.1 与 13 章待同步（R2）。
14. **I-02 B0 已回填**：权重/效用/参数表作为数据机制（离线调参→可读 RON `weights.ron`→纯 Rust 确定性求值＋可解释理由；无新 crate、无推理框架；B1/C deferred、D rejected）已写入本册 §3.5 CRATE-03；03 章 §482 有完整节可互引；R2 核对模板与 `content_hash` 接入。

---

## 自研落地清单（Must / Should / Nice）

> 本清单按 P0–P3 排序，与 §10.4 的门禁一一对应。工作量为人日估算（单人、含测试），来自专题 04/05/11/12/14 的行动项并去重。

### Must（P0：决定架构是否返工）

| # | 动作 | 技术方案 | 参考锚点 | 工作量/风险 |
|---|---|---|---|---|
| M1 | 建 workspace 与依赖门禁 | `wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_save/wb_headless` 骨架；§3.5 依赖表；CI `cargo tree` 白名单；`wb_sim` 零 Bevy/零 IO/零脚本 VM | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`；`02-gaia-maker:src/planet/mod.rs:135` | 0.5–1 人日；低 |
| M2 | `wb_core::Table` + `PermId/Handle` + `OrderKey` + `SystemId` 总表 + 类型登记簿 | 分域列式表骨架、延迟压实、`id_to_slot` 只查不迭代；`size_of::<TerrainBase>() == 16`、`align_of == 4` 与 `offset_of!` 断言（〔R0:C-01/INV-01〕）；`SystemId` §2.2 总表只追加 | 研究稿 §2.1/§1.4；〔R0:C-01/K-04、C-02/SYS-*〕；`17-project-alice:.../system_state.cpp:4937` | 2–3 人日；中（列同步易错） |
| M3 | 固定 10 Hz 时钟 + 双时钟 + 命令队列 + 8 阶段骨架 + 三缓冲发布 | 按 §3.6/§4.1 骨架；`Command{seq, commit_tick, issuer, kind}`（TYPE-15；`Issuer` 承载来源）；`Intent`（TYPE-14）白名单；`advance()` 批上限/欠账钳制/实测倍率；`ArcSwap` 发布 `ViewSource` 只读帧（`WorldView`/`FrameDelta`） | `06-rim-rs:.../sim.rs:654`、`:729`；`01-ashfolk:src/simulation/simulation.ts:45-46`；`13-widelands:src/logic/game.cc:850` | 4–6 人日；中 |
| M4 | `wb_api` 纯类型契约 v1（只依赖 `wb_core`） | `FrameDelta/ViewSource/WorldView/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/Observation/Intent/Command/CommandBatch/StateHash/SnapshotSource/SaveSectionProvider/HookHost`（〔R0:C-03/TYPE-01…22〕）；`WB_API_VERSION` 兼容测试 | D-03/D-09；`19-citybound` 语义下行思路；`16-veloren:common/src/rtsim.rs:235` | 2–3 人日；低 |
| M5 | 分频注册表 + 哈希错峰 + 时间轮 | `wb_data` 的 `freq.ron`（〔R0:C-02/FREQ〕）；`due()` 纯函数；**4096 桶** + overflow + `(due_tick, category, serial)` 排序；段 16C `ScheduledOp` 重建；自动存档排时间轮 | `06-rim-rs:.../sim.rs:1356`；`13-widelands:src/commands/cmd_queue.h:28`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97` | 3–4 人日；中 |
| M6 | 活跃块 + 脏块 + 相位分组存储（先不启用积分或带等价测试） | `Chunk.dirty/revision/SimMode/last_tick`；hot 判定只看模拟状态；相位桶连续存放；D9 不变性测试 | 草案 13 §4；`prototype-results.md` 结论 1/8；`01-ashfolk:src/world/cell-set.ts:3` | 3–5 人日；中 |
| M7 | 零分配契约 + `Scratch` + 池化 | `Scratch` 预分配；`SmallVec`/`ArrayVec`；`SymbolId` 驻留；debug 计数分配器 `alloc_per_step` 统计；禁 `String/format!/HashMap 新建/Box<dyn>` | 草案 13 §6.3；`20-powder-toy:src/simulation/Simulation.cpp:1995`；专题 11 C9 | 2–3 人日；中 |
| M8 | 确定性纪律 + CI 门禁全套 | 固定步长、无状态 RNG、禁墙钟/无序容器/超越函数 lint；`replay --compare-threads 1,8`；分批 1/2/5；双实例逐 tick；`StateHash` 分部件 | 专题 12 M1–M3/M8；`17-project-alice:.../system_state.cpp:5592` | 2–4 人日；低 |
| M9 | `wb_headless` 无头 runner + 基准 JSON + 回归门槛 | `scenario.toml`、金种子、`bench --profile all`；§10.3 字段；CI 对比基线 | 草案 13 §8；研究稿 §5.6；`prototype/sim-core` | 2–4 人日；低 |
| M10 | 有界路径请求与工作量预算状态机 | PathQueue 1.0 ms 峰值上限/硬守卫、常规 0.20–0.40 ms 摊销、单请求单片 64 扩展、`MAX_PENDING_REQUESTS=4096`、A* 384/2048、流场缓存 ≤8 场（1 ms/tick 分片 2–3 帧）、`Unknown` 退避；完成前读旧只读副本 | 〔R0:C-04/BUD-PATH、GATE-08、DEG-03/04〕；`16-veloren:common/src/astar.rs:53`；`12-mindustry:.../Pathfinder.java:341` | 3–5 人日；中 |
| M11 | 主线程上传 + 渲染 LOD 与模拟 LOD 分离 | `wb_app` 只映射可见实体；工作线程只产 CPU 数组；`wb_render` 分块 mesh/48 B 实例/1/4 光照；游戏逻辑不依赖渲染 | D-03；专题 11 C11/M7；`08-dwarfcorp` 反例 | 1–2 周；中（Bevy 版本锁定） |
| M12 | `wb_save` 快照段表 + 校验 + 原子写 + 迁移链（只消费 `wb_api`） | `WBSV` 头/段目录/分段 blake3/`meta` JSON/热段二进制；`.tmp + fsync + rename`；3 代备份；`wb_save` 不依赖 `wb_sim` | 专题 12 M4–M6；`33-zhulu-rebuild` 快照设计 | 5–8 人日；中 |
| M13 | `PERF_BUDGET.md` 后续版本跟进与空闲机基线复测 | PB v1.1 已落盘、ledger v1.2 已登记 EV-P01…P35；本项为：空闲机按 §10.3 复测落基线 JSON（GAP-P18）、绑定 EV-P17…P35 fixture/test、同步 `BlockPresence` 768 B/chunk 与 `INTEGRATE`/`EVO` 默认关口径；回填 GAP-P15/P18 | D-10；〔R0:C-04、R0-DEC-15/18〕；§11.2 条 1/5/13 | 2–4 人日；低（验收前必做） |

### Should（P1–P2：体验/质量/规模）

| # | 动作 | 技术方案 | 参考锚点 | 工作量/风险 |
|---|---|---|---|---|
| S1 | 只读阶段固定分区并行（rayon） | 阶段 2/3/4；`PARTS=16` 固定；双缓冲 `swap`；分区私有缓冲；按序合并；禁浮点归约；1 vs 8 线程哈希一致 | 研究稿 §5.3；`17-project-alice:.../system_state.cpp:4957`、`:5135`；专题 11 §P3 | 3–5 人日；中 |
| S2 | 8×8 CSR 空间桶 + 覆盖层 + `BlockPresence` | 计数排序重建；delta/gone 覆盖层；桶内按 ID 升序；`BlockPresence` **768 B/chunk**（16×u64/块/层×6 层；1024² 768 KiB、2048² 3 MiB；查询用块坐标 `(bx>>2,by>>2)`）；`PassGrid` trait 解耦 `wb_world` | 研究稿 §2.4；`prototype-results.md` 结论 4；`12-mindustry:.../EntityGroup.java:18` | 3–5 人日；中 |
| S3 | 发布式只读副本（流场/区域图/路线） | `Arc<FlowField>` 原子发布；缓存键 `(goal, cost_profile, team)` + revision 失效；不读未完成副本 | 专题 11 冲突 1；`12-mindustry:.../Pathfinder.java:610-640`（正例）、`ControlPathfinder.java:126`（反例） | 3–5 人日；中 |
| S4 | 定向事件分发表（>30 处理器后启用） | 事件目录一处登记；`order` 启动校验；`QueueLocal` 延迟；首次按 `(archetype, event)` 缓存稳定排序处理器；处理中安全增删 | `14-space-station-14:.../EntityEventBus.Directed.cs:533`、`:562`；`EntitySystem.cs:156` | 2–3 人日；中 |
| S5 | 跨帧预算状态机（工作量版） | `Budgeted::step_slice` 固定节点数/瓦片数；阶段 2/4/7 内推进；游标/前沿入档；墙钟只遥测 | 研究稿 §1.3；`AtmosphereSystem.Processing.cs:620`；`33-zhulu-rebuild:.../ZhuluYearDriverPatch.cs:73` | 3–5 人日；中 |
| S6 | SIMD 与数值确定性策略 | SoA 对齐、自动向量化优先；`-C target-cpu=native` 禁用；超越函数查表/钉版 libm；Q12 定点；f64 黄金对照 | 专题 11 C10；`05-stella-dei:src/simulation/planet.zig:25`；`ext-research-sim-foundations-SUMMARY.md` 结论 7 | 3–5 人日；中 |
| S7 | 可观测性：span/直方图/egui 面板/诊断事件 | 阶段与分区 span（feature gate）；四口径 HUD；队列深度/拒绝命令原因/预算超限限频告警；`/diag` 快照 | 专题 11 C12/M8；`14-space-station-14` Prometheus 经验 | 2–3 人日；低 |
| S8 | 慢作业池与资源 I/O 离帧 | chunk 生成/侵蚀/法线/缩略图进独立慢作业池，可取消；网络/文件 I/O 留池线程；主线程零阻塞 | 专题 11 S6；`16-veloren:common/src/slowjob.rs:48`；`32-worldbox-mcp:.../MainThreadDispatcher.cs:25-40` | 2–3 人日；中 |
| S9 | 渲染批处理与动态画质 | 32×32 分块合并 mesh（共享角点）；紧凑实例；图集；y 行带；1/4 光照；自动降档只改视觉项；像素相机自研 | 专题 11 C11/P6；`ext-research-rendering-animation-SUMMARY.md`；`12-mindustry:.../FloorRenderer.java:37` | 1–2 周；中 |
| S10 | GPU 视觉层（可选） | CPU→GPU 活跃块定长缓冲；视觉粒子/水波/热浪/覆盖层；异步回读 ≤1/帧；关闭 GPU 仍可存档/回放测试 | 专题 11 P5；`21-sandspiel:js/fluid.js:802`；`22-sands-of-rust:shaders/compute.frag:72` | 2–4 周；中 |
| S11 | 联机接口预留（不实现网络） | `Command`/`CommandBatch`/`BatchHeader`/`Issuer`（TYPE-15/16，`Issuer` 不含 `Host`）与 `SnapshotSource`（TYPE-18）；`wb_net` 内部 `IntentEnvelope`/`Authority`/`Role` 与 `NET-01` 门控/按档 `max_snapshot_bytes`/超时/`D∈1..4`；快照 cut-over 协议类型与必含五项；`PartsHash/SyncRing/.wbd` 模板；`net.enabled=false` | 〔R0:C-03/TYPE-15/16/18、NET-01〕；23 章 §1–§2；专题 14 M1/M2/M4–M6 | 1–2 人周；中 |
| S12 | 联机 P2：主机排序锁步 | 排序者赋 `seq/commit_tick`；`CommandBatch` 广播；各端 `step_world`；快照 cut-over；`Epoch: u64` 持久化并有晋升继承 | 专题 14 C1–C9/M1–M6；`13-widelands:src/network/gamehost.cc:706-721`；`34-worldbox-multiplayer:Packets.cs:267-280` | 2–3 人周；高 |
| S13 | 主线程外的最少早退与预热 | 预热/预设（固定种子与步数入档）；活跃判定与 `due()` 在循环入口早退；空队列快速跳过 | 专题 04 C04-6；`02-gaia-maker:src/planet/new.rs:81-117` | 1–2 人日；低 |

### Nice（P2–P3：以后再做）

| # | 动作 | 说明 | 参考 |
|---|---|---|---|
| N1 | 类型登记簿宏/`build.rs` 生成列访问器与序列化 | 仅当实体类型 >50 或“内容/状态/网络/存档”出现第 3 个同步点时；生成物 `cargo expand` 可读 + 金样测试；不引入运行时 ECS | 专题 04 N1；`12-mindustry` 代码生成思想 |
| N2 | 后台寻路/流场线程（发布式只读副本） | 请求队列 + 只读 `PassGrid` 快照 + 完成副本；完成时机由工作量计数决定；与模拟线程解耦 | 专题 11 S2；`12-mindustry:.../Pathfinder.java:288` |
| N3 | 自定义 wgpu 渲染管线 | 当 Bevy 默认 sprite/瓦片在 1024² 默认档超预算时再评估；先做基准对比 | 专题 11 N3；`ext-research-rendering-animation-SUMMARY.md` |
| N4 | 协作式暂停点 / 外部工具入口 | 帧末唯一让路点 + `toolCount` 登记（RAII）；编辑器/脚本/网络请求在此串行化 | 专题 11 N4；`35-dfhack:library/Core.cpp:1660-1666` |
| N5 | 独立 GPU 落沙/微观演化盘模式 | 独立 crate、独立存档、WebGPU compute + 整数纹理/storage buffer + 乒乓 + CPU 参考对拍；不污染主世界 | A-02；专题 03 冲突 1；`22-sands-of-rust`、`21-sandspiel` |
| N6 | 内存映射内容缓存 / 启动加速 | 内容与生成产物编译为二进制缓存按内容哈希/mtime 失效；原型库按名索引 | 专题 11 N5；`18-cataclysm-dda` flexbuffer |
| N7 | 模拟 Worker / 独立进程隔离 | Worker 单向帧契约 + 带时间戳命令批 + 增量帧 typed array；帧字段表单一数据源 | 专题 11 N1；`01-ashfolk:src/workers/simulation-worker-api.ts:20-25` |
| N8 | 状态同步/观战接口（不实现预测回滚） | `Delta/Change`、`SyncObject` trait、PVS 接口、插值缓冲；仅 `state-sync only` 房间或观战启用 | 专题 14 S3；`14-space-station-14` PVS |
| N9 | 回放时间线/差分查看器 | 关键帧拖动、差分 overlay、事件标记、跳到分歧 tick | 专题 12 N3；`06-rim-rs` `--play` |

---

## 本册决策记录建议

本册已产出两篇 Agent Note 草稿（位于 `synthesis/volumes/notes/implemented/architecture/`，待主进程审阅后择优晋升到 `.agents/notes/implemented/architecture/`）：

1. **`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-deterministic-core-thread-and-budget-model.md`** —— 决定标题要点：**单线程 10 Hz 固定步内核 + 双时钟 + 倍速只多跑刻 + 8 阶段 + 只读固定分区并行 + 固定工作量预算（而非墙钟）+ 零分配门禁 + LOD 只看模拟状态**。备选对手：60 Hz 殖民地内核、可变 dt/TimeScale、墙钟毫秒预算（SS14 式）、后台线程写世界、相机驱动 LOD、事件驱动/跳期作主循环。建议晋升为“内核时间与并发模型”总决策。
2. **`synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-cpu-authoritative-gpu-visual-and-wb-api-boundary.md`** —— 决定标题要点：**三层混合存储（场层分块 SoA 16 B/格 + 实体层分域列式表/世代句柄/稳定 u64 ID/稀有旁表 + 视图层 Bevy ECS 仅 `wb_app`）+ 纯类型契约 crate `wb_api` + GPU 仅视觉层/CPU CA 权威 + 元素稀疏覆盖层 `wb_world::elem` + 四档内存预算**。备选对手：运行时 ECS 作数据库、Actor 内核、编译期组件拼装、GPU 常驻权威 + 零拷贝、单链依赖箭头。建议晋升为“内核存储、契约与 GPU 边界”总决策。

**建议主进程另立的决策笔记（不在本册草稿内，供排期）**：

- R0 v0.3.1 常规/峰值预算（2.32/4.00 ms；planning 0.80＝0.30+0.50；PathQueue 1.0 峰值上限）的 R2 跨章同步（§11.2 条 1/2）。
- `PERF_BUDGET.md` 后续版本、EV-P17…P35 fixture 绑定与空闲机基线复测（§11.2 条 1/5/10）。
- DA-11 积分严格等价 + `INTEGRATE` 默认关/`DeferredSettlement` fallback 的 CI 门禁（§11.2 条 4）。
- `BlockPresence` 768 B/chunk 与 `DetL1–3`/`LOD0–LOD3`/`T0–T9` 命名同步（§11.2 条 8/13）。
- 活跃块积分推进的等价性测试与默认档启用门槛（§11.2 条 5）。
- 联机 P2 锁步 + 快照 cut-over + `Epoch: u64` 的实现边界（D-04；专题 14 已有 Note，可互链）。

---

## 参考来源索引

**专题（主读）：**

- `synthesis/themes/04-architecture-paradigms.md`（全文 + `04-architecture-paradigms.appendix.md`）——范式解剖、解耦机制谱系 D1–D13、系统爆炸治理、冲突 1–11、算法 P1–P12、crate 划分 §7.2、避坑 1–20、行动项 M1–M10/S1–S6/N1–N4。
- `synthesis/themes/05-simulation-loop-scheduling.md` —— 六类时间模型、冲突 05-1…05-10、算法 P1–P8、关键参数对照表、避坑、行动项。
- `synthesis/themes/11-performance-parallel-gpu.md` —— 共识 C1–C15、冲突 1–8（单线程 vs 并行、全量 vs 活跃集、CPU CA vs GPU、ECS 性能面、墙钟 vs 工作量预算、RNG、概率门、GPU 常驻）、算法 P1–P8、四档预算表、避坑 1–22、行动项 M1–M8/S1–S8/N1–N6。
- `synthesis/themes/14-multiplayer-networking.md` —— 共识 C1–C13、K1–K10、命令/意图类型、锁步与快照 cut-over、避坑 1–14、行动项 M1–M6/S1–S5/N1–N6。
- `synthesis/themes/03-cellular-automata-grid-physics.md` —— CPU 顺序 CA vs GPU 块 CA、元素状态编码、热/反应、冲突 1–8、MVP 元素层（CPU/GPU 边界、A-02 来源）。
- `synthesis/themes/12-save-determinism-replay.md` —— C12-01…C12-12、D12-03（L1/L2/L3）、D12-04（倍速补丁）、D12-08（活跃块/镜头 LOD 与确定性）、A1–A9、行动项 M1–M12/S1–S12/N1–N7。

**蓝图研究与原型：**

- `synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（§1 内核/阶段/线程/确定性、§2 实体/句柄/LOD/生命周期、§5 性能工程 §5.1–§5.9、SA-01…SA-09/SA-31…SA-38）及其 SUMMARY。
- `synthesis/blueprint/ext-research-sim-foundations.md`（Rust 内核基础件、rayon/Bevy/数值/存档/storage 选型）及其 SUMMARY。
- `synthesis/blueprint/ext-research-rendering-animation.md`（Bevy 版本、像素相机、Sprite 实例 80 B vs 48 B、光照/瓦片/UI/字体、原型 B1–B12）及其 SUMMARY。
- `synthesis/blueprint/CONTRACTS-R0.md` **v0.3**（2026-12-17；**本册字段/`SystemId`/阶段/分频/crate/类型/预算/联机门控唯一权威**：§1 C-01、§2 C-02、§3 C-03、§4 C-04、§6.1 R0-DEC-01…21）及其 SUMMARY；`synthesis/blueprint/r0-v03-changes.md`（v0.3 修订清单与待 R2 回改项）。
- `synthesis/blueprint/PERF_BUDGET.md`（**现行 v1.1**；实测数字与口径唯一来源，含 EV-P01…P35 与 GAP-P01…P23）。
- `synthesis/blueprint/evidence-ledger.md`（**现行 v1.2**；§7.2 已登记 EV-P01…P35：sim-core/render-demo/script-bench/content-schema/pixelfx；逐项 fixture/test 待绑定）。
- `synthesis/blueprint/prototype-results.md`（sim-core：CA/脏块/并行/空间哈希/A*/流场/RNG/存档/调度；另含 script-bench/content-schema/render-demo/pixelfx 原型节）及其 SUMMARY。
- `synthesis/blueprint/research-prior-lessons.md`（前作根因 L-01…L-18、保留做法 K-01…K-16、数字口径教训）及其 SUMMARY。
- `synthesis/blueprint/research-multiplayer-mod-llm.md`（联机/Mod/LLM 的架构衔接、接口与预算）及其 SUMMARY。
- `synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、D-01…D-10、C-03、R0-DEC-01…13、DR-04）、`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/MASTER_OUTLINE.md`（分册 05 大纲）、`synthesis/qa/volumes-review-round1.md`（R1 审校 VR-13/14/15/17/18 修订依据）。

**只读草案：**

- `从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md`（§2 workspace、§3 数据模型、§4 线程模型、§5 确定性清单、§6 视图层）。
- `从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md`（§1 预算表/阶段分解、§4 活跃块与积分、§5 分频、§6 热点方法、§7 渲染预算、§8 基准、§10 降档、§12 规则）。
- `从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md`、`14-测试与验证策略.md`、`23-多人联机与Mod架构.md`（现行命令/意图/`Issuer` 写法与 `NET-01` 门控）、`09-寻路与空间索引.md`（`BlockPresence`/`PATH-01` 口径）按专题引用；`synthesis/blueprint/r1-changes/CH-09.md`（`BlockPresence` 768 B/chunk 校正）。

**主要项目锚点（project_id × 代表路径）：**

- `14-space-station-14`：`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；`EntityEventBus.Ordering.cs:14`；`EntitySystemManager.cs:244`；`EntityManager.cs:441`、`Components.cs:2698`；`EntitySystem.cs:156`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`、`:682`、`:700`；`Content.Shared/CCVar/CCVars.Atmos.cs:122`、`:128`；`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292`；`Content.Server/NPC/HTN/HTNSystem.cs:26`、`:178`；`RobustToolbox/Robust.Shared/CVars.cs:287-300`；`Robust.Client/GameStates/ClientGameStateManager.cs:637`、`:704`；`Content.YAMLLinter/Program.cs:81`；`RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145`、`:255`。
- `06-rim-rs`：`crates/rimworld_sim/Cargo.toml:9-14`；`src/sim.rs:654`、`:729`、`:1356`；`src/hash.rs:8-39`；`src/camera.rs:84`；`src/sim/save.rs:28`、`:40-124`、`:133-152`、`:199-253`；`crates/rimworld_app/src/main.rs:116`、`:152`、`:235-241`。
- `02-gaia-maker`：`src/planet/mod.rs:135`、`:154`；`src/planet/heat_transfer.rs:53-102`；`src/planet/sim.rs:11`；`src/planet/misc.rs:4`；`src/planet/biome.rs:196`；`src/planet/new.rs:81-117`；`src/manage_planet.rs:79`；`src/saveload.rs:57-189`。
- `01-ashfolk`：`src/simulation/simulation.ts:45-46`、`:186`、`:578-659`；`src/world/cell-set.ts:3`；`src/simulation/nature/surface.ts:8`；`src/workers/simulation-worker-api.ts:20-25`、`:131`；`src/game/world-mirror.ts:114`；`docs/plan.md:48-79`、`:67-68`、`:685-694`。
- `17-project-alice`：`src/gamestate/system_state.cpp:4937`、`:4957`、`:5135`、`:5592-5628`；`src/gamestate/commands_containers.hpp:11`；`src/gamestate/commands.cpp:6118-6166`；`src/economy/demographics.cpp:2116`；`src/network/network_containers.hpp:50-70`；`tests/determinism_tests.cpp:12-119`、`:240-276`。
- `13-widelands`：`src/commands/cmd_queue.h:28-73`；`src/commands/cmd_queue.cc:73-129`；`src/logic/game.cc:850`、`:878-886`、`:976-1015`、`:1027-1032`、`:1039`、`:1056`；`src/logic/game.h:67-107`；`src/economy/economy.cc:856-878`、`:1370-1375`；`src/network/gamehost.cc:706-721`、`:2105-2180`；`src/logic/replay.cc:53-56`、`:201-268`。
- `12-mindustry`：`core/src/mindustry/ai/Pathfinder.java:26`、`:284-355`、`:341`、`:610-640`；`core/src/mindustry/ai/ControlPathfinder.java:126-130`、`:1205-1210`；`annotations/.../entity/EntityProcess.java:60`、`:346`；`EntityIO.java:47`、`:131-231`；`core/src/mindustry/entities/comp/BuildingComp.java:655`、`:869`、`:1950`；`core/src/mindustry/graphics/FloorRenderer.java:37`；`core/src/mindustry/core/NetClient.java:630-633`；`core/src/mindustry/world/Tile.java:240`、`:609`；`core/src/mindustry/io/SaveVersion.java:64-88`、`:627-676`。
- `16-veloren`：`rtsim/src/lib.rs:56`、`:162`、`:236`、`:314-336`；`rtsim/src/rule/npc_ai/mod.rs:97`、`:111-190`；`rtsim/src/data/actor.rs:43`；`rtsim/src/data/mod.rs:37`；`common/src/rtsim.rs:235`；`common/src/astar.rs:53`、`:101`、`:158`；`common/src/slowjob.rs:48`；`server/src/sys/entity_sync.rs:246-298`。
- `19-citybound`：`cb_time/src/actors/mod.rs:9`、`:37`、`:58-67`；`cb_simulation/src/transport/microtraffic/mod.rs:248`、`:254`；`cb_planning/src/lib.rs:152`、`:489`、`:753`；`cb_browser_ui/src/lib.rs:37`；`cb_server/main.rs:79`、`:100`。
- `20-powder-toy`：`src/SimulationConfig.h:11`（`CELL=4`，`RES=612×384=235,008`）；`src/simulation/Simulation.h:38`；`src/simulation/Simulation.cpp:692-702`（`new char[XRES*YRES]` 分配处）、`:1785`、`:1995`、`:2292`、`:3423`（调用点 `:3132-3136` 为 `flood_water` 调用，非分配处）；`src/simulation/Air.cpp:260-497`。
- `21-sandspiel`：`crate/src/lib.rs:28-44`、`:31`、`:104-107`、`:180-231`；`js/fluid.js:802`；`js/glsl/velocityOut.glsl:10`。
- `22-sands-of-rust`：`shaders/compute.frag:46-122`、`:72`；`src/rules.rs:14-61`；`src/field.rs:40-61`。
- `24-alien`：`source/Engine/Impl/SimulationKernelsService.cu:83`、`:198`；`source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-132`；`source/Data/EngineConstants.h:21`。
- `05-stella-dei`：`src/simulation/planet.zig:25`、`:468-470`、`:791`、`:1373`；`src/loop.zig:12-60`。
- `23-thrive`：`src/general/base_stage/WorldSimulation.cs:36`、`:183`、`:447`、`:822`；`src/microbe_stage/MicrobeWorldSimulation.generated.cs:11`；`src/microbe_stage/CompoundCloudPlane.cs:934`；`src/auto-evo/AutoEvoRun.cs:57-62`。
- `18-cataclysm-dda`：`src/generic_factory.h:139`、`:245`；`src/level_cache.h:110`、`:135`；`src/lightmap.cpp:166`、`:864`；`src/mapbuffer.cpp:252-255`；`src/active_item_cache.h:53-100`；`src/do_turn.cpp:537-885`。
- `08-dwarfcorp`：`DwarfCorp/World/Voxels/VoxelData.cs:12-41`；`DwarfCorp/World/Voxels/ChunkManager.cs:178`；`DwarfCorp/World/Voxels/VoxelChunk.cs:105-127`；`DwarfCorp/World/WorldTime.cs:71`；`DwarfCorp/TaskManagement/Act.cs:14`。
- `07-keeperrl`：`monster_ai.cpp:1224`；`task_map.cpp:64`；`time_queue.h:35`；`main.cpp:352-356`；`content_factory.cpp:329`。
- `09-goblin-camp`：`Source/Util/Game.cpp:690-700`、`:1079-1347`；`Include/Goblin/Util/Game.hpp:43-61`；`Source/Entity/NPC.cpp:655-1654`。
- `03-worlds`：`Assets/Scripts/WorldEngine/World.cs:290`、`:1347-1496`；`Groups/CellGroup.cs:2265-2391`；`Terrain/TerrainCell.cs:960-991`；`Assets/Scripts/2D/GuiManagerScript.cs:24`、`:685-747`。
- `15-ss14-docs`：`src/en/ss14-by-example/prediction-guide.md:15-40`、`:433-505`、`:543`；`ecs.md:119-142`、`:313-440`。
- `34-worldbox-multiplayer`：`src/Server/Net/GameServer.cs:327-350`；`src/Client/Mirror/MirrorManager.cs:155-160`、`:812-830`、`:930-938`、`:2240-2246`、`:2657-2801`；`src/Shared/Protocol/Packets.cs:267-280`；`NetProtocol.cs:15-36`；`GameHooks.cs:680-704`、`:786-861`。
- `33-zhulu-rebuild`：`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149`；`Scripts/Gameplay/ModifierPipeline.cs:19`、`:48`；`Scripts/Persistence/ZhuluSaveCore.cs:55-158`、`:164-242`；`Scripts/Core/DeterministicRandom.cs:16-56`。
- `32-worldbox-mcp`：`mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40`；`docs/game-api-notes.md:15-183`。
- `35-dfhack`：`library/Core.cpp:1660-1666`；`library/include/Core.h:468-545`；`plugins/timestream.cpp:100-135`、`:731-755`。
- `10-project-porcupine` / `11-porcupine-fork`：`BuildableComponent.cs:306`；`TimeManager.cs:19-37`、`:175-250`；`TemperatureDiffusion.cs:228-253`；`JobQueue.cs:114-153`。
- `04-songs-of-foss`：`sote/game/entities/world.lua:137-148`、`:772-773`；`sote/game/scenes/game.lua:421-491`。
- `25-fantasy-map-generator`：`src/utils/flat-queue.ts:2`；`src/renderers/layers.ts:264`；`src/model/graph/grid-generator.ts:32`。
- `26-worldengine`：`worldengine/simulations/erosion.py:21`；`hydrology.py:13`；`generation.py:218-233`。
- `27-neighborly`：`src/neighborly/ecs.py:902`、`:1102`；`systems.py:782`；`life_event.py:223`。
- `28-cultivation-world-sim`：`src/sim/simulator_engine/phase_registry.py:135-165`；`simulator.py:10`。
- `29-phos` / `30-worldbox-llm` / `31-neomodloader` / `36-df-structures`：仅通过专题 04/14/17 间接引用（`ModEnablePlan.cs:5`、`StructFields.pm:667` 等）。

**本册产出物：**

- `synthesis/volumes/05-architecture-performance-gpu.md`（本文件）。
- `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-deterministic-core-thread-and-budget-model.md`（Agent Note 草稿 1）。
- `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-cpu-authoritative-gpu-visual-and-wb-api-boundary.md`（Agent Note 草稿 2）。
- 跨领域发现已追加至 `synthesis/blueprint/INBOX.md`；索引条目见 `synthesis/volumes/EXTRA_INDEX.md`。

> 版本：v1.1（2026-12-17，R2 修订：按 R0 v0.3.1 对齐 `Command/Intent/Issuer`、`salt` 固定标签、`INTEGRATE/EVO` 默认关、`PATH-01` 固定工作量配额、`DetL1–3`/`LOD0–LOD3` 命名、`NET-01` 门控与按档快照上限、`GATE-12/13`、渲染过绘分档与 `BlockPresence` 768 B/chunk；并同步 PB v1.1 / ledger v1.2）。本册与 `CONFLICT_ADJUDICATION.md` 的裁决保持一致；如后续裁决变化，以裁决为准并更新本册 §11.2。
>
> 修订记录（2026-12-18，final-signoff 机械同步）：按 CONTRACTS-R0 v0.3.1 修正 `world_hash` 采样表述（§7.3、§3 表 `HASH` 行：`StateHash` 50 tick / 全图 `world_hash` 400 tick 或 `HashCadence`，禁止每 50 tick 全图）；版本标签统一 v0.3.1。

