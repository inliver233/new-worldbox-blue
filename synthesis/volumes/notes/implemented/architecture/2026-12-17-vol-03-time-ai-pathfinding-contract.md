# Agent Note: 第 03 册契约——时间、AI 与寻路的首选路线

Status: implemented

## Problem

《新世界盒》要在 1024² 瓦片、32×32 分块 SoA、10 tick/s、单步 P95 ≤4 ms、2,000 具名个体 + 2 万统计群体的目标档上，同时满足：① 规则层同构建×同平台×同种子×同命令可逐字节复现（回放、校验和、状态哈希、为 P2 锁步预留）；② 玩家用神力实时改地形、火、水、建筑时不卡帧；③ 千级可见个体的决策、干活、抢资源不出现“摸鱼/丢活/死锁”；④ 离屏与宏观层用低成本继续演化且不产生“一个图标代表两千人”的假数量；⑤ 寻路不能因每候选 A*、整图重建或后台线程写共享 Map 而拖垮单步；⑥ 脚本/Mod 扩展不破坏确定性、性能与公平。专题 05/06/07 与项目群证据（`01-ashfolk`、`06-rim-rs`、`07-keeperrl`、`09-goblin-camp`、`12-mindustry`、`13-widelands`、`14-space-station-14`、`16-veloren`、`27-neighborly`）给出的范式互相冲突：固定 tick vs 事件驱动、效用 vs 思考树 vs 行为树 vs HTN vs GOAP、全图 A* vs 分层/流场、后台线程 vs 同线程分帧。主进程裁决（A-03、C-01…C-03、D-02、D-03、D-06、D-10）已给出方向，但缺少一份可直接开工、与伪代码/参数/预算/验收绑定的总契约。

## Decision

**时间与调度**（详见第 03 册 §1）：

1. 内核单线程固定 10 Hz（`TICK_MS=100`），`DAY_TICKS=240`、`YEAR_TICKS=400`；双时钟（世界钟 `Tick(u64)` 与墙钟分离），倍速=每帧多跑整数逻辑刻（批上限 40、墙钟上限 250 ms、欠账钳到 1 刻、如实输出 `achieved_speed`），绝不放大 dt。依据：`01-ashfolk:src/simulation/simulation.ts:45-46,578-659`、`06-rim-rs:crates/rimworld_app/src/main.rs:147-152,235-241`、`14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140,213`。
2. 八阶段固定管线：Command → Environment（按块并行）→ Perception（按分区并行）→ Planning（按分区并行）→ Adjudicate（串行全序）→ Move → Cycle → Event + Publish（I/O 子步）；阶段声明 `reads/writes/budget_ms/due()`，DEBUG 断言越权写；迭代中禁止结构修改（`DeferredOps` 阶段末应用）。依据：`06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882`、`14-space-station-14:…/EntityManager.cs:272-297`、`23-thrive:src/general/base_stage/WorldSimulation.cs:447,822`。
3. 分频注册表 `FreqSpec{sys, period, stagger: None|IdMod|Hash, phase_in_step}`，相位为 `(seed, system, stable_id)` 纯函数；所有周期集中 `wb_data/frequencies.ron` 并进 `data_hash`；禁止 `if tick % N == 0` 散落。依据：`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`、`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`、`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254-255`。
4. 4096 桶时间轮（`WHEEL_BUCKETS=4096`，覆盖 10.24 年），溢出表 `BTreeMap<u64, Vec<TimedCmd>>`，同刻 `(due, category, seq)` 稳定序，取消用墓碑代号，同键合并；桶宽/溢出/序列号入档；自动存档作为固定世界刻的定时事件。依据：`13-widelands:src/commands/cmd_queue.h:28-73`、`cmd_queue.cc:73-129`、`07-keeperrl:time_queue.h:49-74`；反例 `13-widelands:src/logic/game.cc:883-886`。
5. 重系统用 `Budgeted/Resumable` 跨 tick 续跑；**规则相关的切片按固定工作量（节点数/分区/扩展数）决定完成 tick**，墙钟预算只作保护上限；流场分帧按固定节点（如 4096 节点/tick）；周期 StateHash 与双实例/多线程/分批/跨进程回归为硬门禁。依据：`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620,682,700`、`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149`、`17-project-alice:tests/determinism_tests.cpp:95-119`。

**AI 分层**（详见第 03 册 §4–§7）：

6. 可见个体（≤约 2,000）采用“`AgentFacts` 只读快照 → 效用/权重选择（Q12 定点，`score` + 硬约束抢占 0–4 + `commit_bias` + 冷却）→ 纯数据 `Job`（`JobKind` 稳定枚举 + `stage` 阶段枚举 + 状态机）→ 按 `JobKind` 分桶 driver → 声明式预留三件套 `Reservation/Destination/Enroute`（键 `(owner, job_id)`，死亡级联释放，Destination 行比 job 活得久）”。工作供给（建筑/库存阈值/事件/玩家）与领取解耦；先匹配后移除；每 16 tick 对每桶最多 20 个 Job 与 20 个工人做确定性匈牙利匹配（超限退化代价堆贪心）；失败退避 5–8 tick（指数上限 60）、同目标 3 次失败黑名单 180 tick。依据：`06-rim-rs:crates/rimworld_sim/src/work.rs:129-173`、`reservation.rs:48-62,251-348`、`07-keeperrl:monster_ai.cpp:1224-1262`、`09-goblin-camp:Source/Task/JobManager.cpp:376-518`、`01-ashfolk:src/simulation/society/jobs/job.ts:77-84`；反例 `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153`。
7. 宏观/离屏角色用注册式人生事件：`P=(base+Σs_c)/(1+#{s_c>0})`，`s_c==0` 否决，≥0.5 阈值，按 P 加权抽 1，每角色每周期至多 1 事；必须补冷却、互斥标签、每周期上限、按组件/标签的候选索引、派发时分配 `event_id`、`parent_event_id`、事件史先写后执行且保留 `_data`。依据：`27-neighborly:src/neighborly/life_event.py:288-331`、`systems.py:782-835`；反例 `plugins/default_events.py:607-725`。
8. HTN 仅对英雄/将领/使节/工程队作为 P2 可选模块（显式栈回滚 + 黑板入档 + 计划/黑板可序列化 + 4 ms 队列/≤128/tick 配额）；行为树只作局部动作序列壳且执行状态落 `Job.stage`；思考树（`06-rim-rs`）定义为只读选择器（无跨 tick 状态），只抄权重排序/WorkGiver 优先级/声明式预留三点，不引入树解释器；**GOAP 零实现、不采用**；`07-keeperrl` 效用栈不得称 GOAP。依据：`14-space-station-14:Content.Server/NPC/HTN/HTNPlanJob.cs:39-60`、`HTNSystem.cs:26,178,342`、`06-rim-rs:crates/rimworld_sim/src/think.rs:222-575,288-314`。
9. 脚本层只依赖 `wb_core + wb_api`，在 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 接收只读 `Observation`，只产出白名单 `Intent`；仅扩展四类（纯函数考虑项/条件、权重数据、可按 source 回滚的事务 Effect、注册表元数据）；每 tick 核心循环不调脚本；宿主提供派生 RNG、限时限调用沙箱与失败回退原生 AI。依据：裁决 D-09/C-04；`research-content-creature-rules.md` §3.2。

**寻路与空间索引**（详见第 03 册 §8）：

10. 主索引 8×8 空间桶 CSR（按层，`starts + ids`，桶内永久 ID 升序）+ 覆盖层（`BTreeMap delta / BTreeSet gone`，超 `live/4` 重建）+ 每 32×32 块每层 16×u64 存在位图 + 每格占用表；查询输出按 ID 升序进裁决；四叉树/BVH 只用于物理宽相位/抛射物/多边形。依据：`24-alien:source/Engine/Impl/Kernels/ObjectGrid.cuh:62-63`、`OccupancyGrid.cuh:11,24-29`、`prototype/sim-core/src/spatial.rs:24`。
11. 寻路默认“同模拟线程跨 tick 分帧 + 发布式只读”：直连/LOS 快路径 → 路线缓存 → 局部 A* `poll(block=64)`（`C_STRAIGHT=10/C_DIAG=14`、octile 可采纳、`Node{f,g,cell}` 全序、固定 `DIR8`、穿角检查、`stamp/epoch` 懒删除、预算 384/硬上限 2048、`Poll::{Pending,Found,No,Unknown,Cancelled}`，`Unknown ≠ No`）→ 共享目标反向流场（`FlowKey=hash(goal_set_hash,profile,layer,blockers_hash,region,min_chunk_rev)`，`Arc<FlowField>` 发布，`FLOW_CACHE_MAX=8`，查询每步复核 `grid.step`）→ 32×32 分区连通分量 + Portal 粗图（每对邻区每 profile/layer ≤4 条最小代价 Portal，段内预算 256，分区 `rev` 懒重算）→ 退避/黑名单/局部避障。依据：`06-rim-rs:crates/rimworld_sim/src/path.rs:14,71,218,350-355`、`16-veloren:common/src/astar.rs:47,158`、`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28,111,217,545`、`ControlPathfinder.java:82,84,85,88`、`01-ashfolk:src/simulation/agents/land-areas.ts:499`。
12. `PathQueue` 4 优先级桶（紧急/工单/常规/闲逛），每 tick 预算 1000 µs（P95 ≤1.0 ms），每实体在途 ≤1，`MAX_PENDING=4096`；失败降级梯与 `BlockedReason{Unreachable,Unknown,Stale,Cooldown,NoStep}` 进决策解释；三类失效源分离（`Chunk.rev:u64` 地图修订、`Blockers.hash:u64` 火/敌对/施工区、`RouteKnowledge.v:u32` 个人知识）；`RouteCache` 每 K=8 步 `validate_remaining`、每步 `can_contact`；派生缓存不入档、读档按 rev 懒重建。依据：`14-space-station-14:Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71,78,118-123,227`、`35-dfhack:library/include/modules/MapCache.h:332-336`、`36-df-structures:df.world.xml:717`。
13. 影响图（粗格 i16 双缓冲）只服务效用 `exposure`、Context Steering 12 方向 `Danger`、宏观粗格读数，**不进入 `PassGrid`/A* 代价/流场权重**；JPS/D* Lite 不采用（42 份材料零实现；JPS 与变权地形不兼容）；多 Z 层用 `Layer{Ground,Water,Bed,Air,Cave,Sky}` + 显式 `Transfer`，Cave/Sky 按 32×32 块位图 + 稀疏格懒分配。依据：`15-ss14-docs:src/en/space-station-14/core-tech/npcs.md:113-114`、`12-mindustry` `AvoidanceProcess` 双缓冲、`18-cataclysm-dda:src/scent_map.cpp:59,81`；影响图参数为 `[设计]` 低置信。

**适用边界**：以上为确定性单机内核的默认路线（256²–2048² 规则瓦片、少量语义层、实时地形编辑）；小于 128² 且 <50 实体时单层 A* 足够；纯均匀代价 profile 若实测 A* 为热点再单列评估 JPS+；真正 3D 体素殖民地改用体素分块 + 3D `poll` 并保留能力表与站点图分层。配套的实体表示、LOD 持久分区与脚本边界见同目录 [实体、LOD 与脚本边界](2026-12-17-vol-03-entity-lod-and-script-boundary.md)。

## Alternatives considered

- **放大 dt 的倍速（Thrive `WorldTimeScale`、Veloren `TimeScale`、Mindustry 可变 delta）** — 最强论据：实现最简单、连续物理自然、无需追帧，多个成熟项目在“连续量为主、无强回放需求”时都这样做。否掉原因：概率门、寻路阈值、计时器速率会随 dt 失真，高倍速下实体穿墙/事件跳过；`12-mindustry` 已定义 `EntityGroup.fixedUpdate` 却全仓未调用（`EntityGroup.java:101-145`），且因变步长无法锁步（`NetClient.java:630-633`）。仅允许纯表现层使用。
- **事件驱动/月步进/跳日期作为主循环（Worlds、Neighborly、Cultivation）** — 最强论据：玩家不可见的宏观层逐刻全量推进成本与信息量不匹配，`03-worlds` 据称可到 1000 年/秒（未实测），`27-neighborly` 月步进极简。否掉原因：本作要求在场实体实时可交互且逐 tick 可回放；事件驱动只保留给 L3/rtsim 与可选宏层跳期，且须有 TICK_TRIGGERS 保护与计数器补偿（`35-dfhack:plugins/timestream.cpp:100-135,731-755`）及“跳过 vs 逐刻”等价测试。
- **可见个体用数据化思考树解释器（06-rim-rs ThinkTree 整树）** — 最强论据：XML/数据化树 + `SubtreesByTag` 是成熟的 Mod 挂点，未知节点安全降级，配合 WorkGiver 优先级公式与预留能完整复刻“工作优先级表”语义。否掉原因：每决策从根重求值，`think_for` 每次重建十余个候选 Vec 是头号热点；本作“万级规则”是数据不是系统，只需权重排序、优先级公式与声明式预留三点。保留 NodeKind 枚举 + 条件/权重表作为数据格式参考。
- **纯行为树 / GOAP 作为个体决策范式（08-dwarfcorp、01/27 的否论、18 混合）** — 最强论据：行为树可视化、子树复用、等待零成本（C# 迭代器 `Act`）；GOAP 可自动组合多步目标。否掉原因：行为树协程状态不可序列化、每 tick 重评成本高、确定性顺序需额外约束；GOAP 在 42 份材料中零实现、需要世界状态谓词与搜索、本作绝大多数目标单步。行为树只留局部动作序列壳，GOAP 明确不采用。
- **中央全局任务队列作为唯一派活机制（10/11-porcupine、09-goblin-camp 的全局列表）** — 最强论据：公平、容易做“最多 N 个搬运工”配额与全局最优匹配，三路分流（缺料/不可达/排序）直观。否掉原因：`10-project-porcupine:JobQueue.cs:114-153` 实锤“先删后判丢任务”；全局队列最坏每任务两次 A* 或 O(n³) 受 20 上限约束；声明式预留并发好但线性扫描。裁决为混合两段式（分桶 Job 池 + 声明式预留三件套 + 低频有界匹配）。
- **全图精确 A* / 后台寻路线程发布式流场（06-rim-rs 精确路线、12-mindustry 生产实现）** — 最强论据：精确 A* 与 RimWorld 逐格一致、实现直接；Mindustry 守护线程每场 8 ms/60 Hz + `completeWeights` 发布 + HPA* 12×12 簇是完整生产实现。否掉原因：`06-rim-rs` 每候选 A*、按面积分配 `Vec<Node>`、改一格重建整张 `PathGrid` 是实锤瓶颈；后台线程与确定性单线程/逐 tick 回放不相容，且 Mindustry 自身出现主线程读/寻路线程写同一 `LongMap` 的“very dangerous usage”与吞异常（`ControlPathfinder.java:126-130,1205-1210`）。同线程分帧 + 发布式只读作为默认，后台仅留给未来专用服务器。
- **JPS / D* Lite 作为加速或动态重规划** — 最强论据：JPS 在均匀代价网格可跳过对称路径通常快数倍；D* Lite 在目标/地形高频变化时增量重规划。否掉原因：42 份材料零实现无法核验；JPS 依赖均匀代价与固定转向规则，而本地形成本 10–24、涉水 ×2.5、火场/冰面/门/建筑净空均为变权；动态障碍已由三类失效源分离 + 分区懒重算 + 退避覆盖。保留为未来单列评估项并须先写基准与失败记录。
- **把影响图/势场并入寻路代价** — 最强论据：`12-mindustry` `getTargetTile` 在选下一格时叠加 `avoidance`，`15-ss14-docs` 用 Interest−Danger 做局部避障，`18-cataclysm-dda` 气味场驱赶怪物。否掉原因：任何单位/火/战斗变化都会让所有流场/路线/分区失效，缓存收益尽失；危险是主观的（物种/装备/阵营不同），同一张场无法服务所有 `Profile`；项目群无完整 AI 影响图实现。裁决为只做打分与 steering，临时阻断走 `Blockers.hash`。
- **100% 全定点 L3 作为首版默认** — 最强论据：跨平台逐字节一致、联机锁步最省心、避免浮点不确定。否掉原因：拖慢首版并增加换算 bug；裁决为 L1 同构建同平台硬门禁 + L2 查表/自研数学渐进 + L3 仅在锁步或跨平台哈希失败时对热点启用（`CONFLICT_ADJUDICATION.md` D-02）。

## Consequences

- **收益**：时间推进、调度与随机全部可回放；单步预算有阶段上限与可续跑机制，高倍速如实降档；可见个体 AI 与工作调度能解释“为什么选这个/为什么没干活”，预留/账目守恒可测试；离屏与宏观层成本随档位摊薄且身份与成员 ID 可追溯；寻路有预算上界、`Unknown/No` 语义清晰、共享流场把群体移动降为每步 O(8)、分区连通把跨区可达性降为粗图 O(E)、三类失效源把“改一格”的代价从整图 O(area) 降到局部微秒级；全部整数/固定序/结果排序满足确定性回放与状态哈希；脚本层与 LLM 不进入热循环，扩展不破坏公平与确定性。
- **代价与已知上限**：① 10 Hz 规则需要表现层插值/外推，输入有 1 刻左右的归属延迟；② 固定工作量切片会把重计算的完成推迟若干 tick（`Unknown`/`Deferred` 需可见）；③ 分区粗图/近似路径不保证全局最优，须标“近似”并用 Dijkstra 对拍控制误差；④ 分区连通按 `(profile, layer)` 乘算，`comp` 约 2 MB/profile（1024²），`CACHE_COMPS=1024` 与 `FLOW_CACHE_MAX=8` 必须守住；⑤ 流场约 5 B/格（1024² 约 5 MB/场），多目标集时需实测淘汰；⑥ 在途路径请求需常驻搜索状态，`MAX_PENDING=4096` 与每实体在途 ≤1 是硬护栏；⑦ 影响图参数（粗格、衰减、来源强度）为 `[设计]` 低置信，需原型调参；⑧ 原型 `prototype/sim-core` 只有 256² 二叉堆 A*、`FxHashMap` 空间哈希与 BFS 流场，尚无 8×8 CSR、32×32 分区、10/14 代价 Dijkstra 与 HPA* 的实测，本 Note 的性能判断是源码常量/报告结论/原型量级，不是验收实测；⑨ 关键个体 HTN 与 P2 锁步尚未立项，相关配额与状态哈希口径须在后续里程碑回填。
- **触发重访的信号**：① 基准显示默认档单步 P95 >4 ms 或 10× 不稳定——先查阶段分解与活跃块占比，再调分频/预算/活跃阈值；② 寻路 P95 >1.0 ms 或 `unknown_rate >5%`——先调 `SLICE_EXPANSIONS`/分区粒度/流场目标集，仍不行再评估 HPA* 粗路线或专用服务器后台发布；③ 出现大量 `Stale`/穿墙/走进火——检查三类失效源与 `Blockers` 哈希漏键；④ 玩家高频改地形卡帧——分区/流场改固定节点分片 + 脏块并按块脏位；⑤ 大量 `Unknown` 导致原地发呆——提预算/换分区粒度/补流场目标集；⑥ `data_hash`/分频表与 04/06/08/13 章周期漂移——只改 `frequencies.ron` 并 bump 版本；⑦ 若 L2 跨平台确定性立项——把需求/效用/转向全面查表化与 Q12 化并跑 libm 容差对拍；⑧ 若引入 3D 体素/洞穴核心玩法——`Layer`+稀疏层升级为体素分块 3D `poll`；⑨ 若出现 >200 个独立模拟系统或必须热插拔系统——按第 03 册 §3.1 重访“在场实体子域引入 hecs/ECS”。

## Verification

- 契约条目与锚点见 `synthesis/volumes/03-time-entities-ai-pathfinding.md` §1–§9 与 `synthesis/themes/05-simulation-loop-scheduling.md`、`06-agent-ai-jobs.md`、`07-pathfinding-spatial-index.md` 的证据锚点汇总；裁决编号见 `synthesis/CONFLICT_ADJUDICATION.md` A-03、C-01…C-04、D-02、D-03、D-06、D-09、D-10。
- 落地后应存在的门禁：`wb_headless replay --threads 1,8`、`--batch 1,2,5`、双实例逐 tick checksum；`wb_headless bench --path-bench --tier-bench --content C1`；`cargo test -p wb_path` 的属性测试（A* vs Dijkstra、流场 vs Dijkstra、空间索引 vs 穷举、缓存失效）；`wb_headless validate-content`；长跑任务账目守恒与预留/空间索引不变量审计。
