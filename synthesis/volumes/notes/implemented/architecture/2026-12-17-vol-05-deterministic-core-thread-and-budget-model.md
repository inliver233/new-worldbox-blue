# Agent Note: 第 05 册：单线程 10Hz 确定性内核、只读固定分区并行与固定工作量预算

Status: implemented

## Problem

《新世界盒》计划以 10 逻辑刻/秒、1024² 默认档、单步 P95 ≤ 4 ms 的预算承载“网格 + 元素 + 具名个体 + 文明”；同时保留存档、回放、无头测试与 P2 主机排序锁步联机。项目群在四个相互牵连的维度上给出冲突证据：

- **时间与倍速**：`06-rim-rs` 用固定步 + 同一步多跑 1/3/6/15 刻实现倍速（`06-rim-rs:crates/rimworld_app/src/main.rs:235-241`），`01-ashfolk` 用 10 Hz + 每批 ≤40 刻 + 墙钟 0.25 s 上限（`01-ashfolk:src/simulation/simulation.ts:45-46`）；而 `23-thrive` 用 `WorldTimeScale` 放大步长、`16-veloren` 用 `TimeScale` 缩放 DeltaTime、`12-mindustry` 直接用渲染帧 delta。后者实现简单，但会让概率门、冷却、寻路阈值与分频失真。
- **单线程 vs 并行**：`17-project-alice`、`06-rim-rs`、`20-powder-toy`、`13-widelands` 的模拟核心都是单线程固定顺序；`02-gaia-maker`、`23-thrive`、`16-veloren` 用并行换吞吐；但 `05-stella-dei`（`src/simulation/planet.zig:791`、`:1373` 的邻居读改写无同步）与 `12-mindustry`（`ControlPathfinder.java:126-130` 主线程读、后台写同一 Map）给出了半吊子并行翻车的实锤。
- **预算语义**：`14-space-station-14` 大气用 15 TPS、3 ms/帧墙钟预算 + 每 30 瓦片查时钟 + 游标续跑（`AtmosphereSystem.Processing.cs:620`、`:682`、`:700`），`12-mindustry` 流场 `maxUpdate = 8 ms`（`Pathfinder.java:26`），`33-zhulu-rebuild` 每帧 4 ms 双停止；但这些按墙钟切片的进度会让不同机器在同一 tick 完成不同工作，回放与联机会分叉。
- **LOD 判定**：`06-rim-rs` 由相机缩放决定视野内 1–5 tick、视野外 15 tick（`src/camera.rs:84`），而“视图不得改变模拟结果”是产品铁律；`16-veloren` 的规则层按 Loaded/Simulated 状态、`19-citybound` 按 `instance_id` 相位。

不冻结这些选择，后续的存档格式、回放、联机协议与基准口径都会返工。

## Decision

内核采用**单线程、固定 10 刻/秒、固定 8 阶段、只读阶段固定分区并行、固定工作量预算、零分配**的时间与并发模型。该决定与 `CONTRACTS-R0.md` v0.3.1（唯一权威；下称〔R0:…〕）、`CONFLICT_ADJUDICATION.md` 的 D-02/D-03、C-03 与 R0-DEC-09/11/13 一致，并在第 05 册 §1、§4、§6 展开。

- **固定步时钟**：`TICK_HZ = 10`、`TICK_MS = 100`、`YEAR_TICKS = 400`、`SEASON = 100 tick`、`DAY_TICKS = 240`（仅光照/HUD）（〔R0:C-02/STAGE-01 前言〕）；`dt` 恒定；规则只由 `tick: u64` 定义。模拟线程独占 `World`，`wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_save/wb_headless` 不依赖 Bevy，CI 用 `cargo tree` 做白名单门禁（D-03；`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`）。
- **双时钟与倍速**：墙钟只归 `wb_app`（输入采样、插值、动画）；倍速 = 每帧多跑整数个逻辑刻，批上限 40 刻、墙钟上限 0.25 s、欠账钳 1 刻，HUD 显示已提交步数与实测倍率（`01-ashfolk:src/simulation/simulation.ts:45-46` 的批上限/墙钟上限；`06-rim-rs` 的 `ticks_per_step` 思路）。自动存档、哈希采样、冷却、定时事件一律按 tick 计并进时间轮（**4096 桶** + overflow，`(due_tick, category, serial)` 全序，读档由段 16C `ScheduledOp` 重建；〔R0:C-02/WHEEL-01〕、〔R0:R0-DEC-11〕；参照 `13-widelands:src/commands/cmd_queue.h:28`）。倍速/暂停作为 `Command` 入日志，不在规则层放大 `dt`。
- **8 阶段固定管线 + `Publish` I/O 子步**：`1 Command → 2 Environment（2a 火水气候天气灾害植被生态地表 + 2b 元素与粗格空气/热场）→ 3 Perception → 4 Planning → 5 Adjudicate → 6 Move → 7 Cycle → 8 Event`，末尾 I/O 子步 `Publish`（不是第 9 阶段；〔R0:C-02/STAGE-01…08、STAGE-IO〕、〔R0:R0-DEC-07〕）。`SystemId` 全表 74 行见〔R0:C-02/SYS-*〕（`0x0001..=0x7FFF` 核心、`0x8000..=0xFFFF` Mod；`BATTLE` 已拆为 `COMBAT`+`WAR`），`wb_core` 一处定义、只追加不复用；阶段 3/4/6 禁增删实体走 `DeferredOps`（阶段 6 末/8 应用）；并发 `reads/writes` 在 debug 断言；`06-rim-rs:.../sim.rs:729`、`17-project-alice:.../system_state.cpp:4937`。
- **分频与错峰**：周期/相位是 `(SystemId, tick, id)` 纯函数，集中在 `wb_data` 的 `freq.ron`（〔R0:C-02/FREQ、SYNC〕；周期只取 1/2/3/4/8/10/16/40/50/100/400；感知 2–4、生态 4、植被/采食 10、家庭 8、聚落/工单/贸易/领土 16、经济/政权/外交/战争/文化/信仰 40、rtsim/流言 10、人生事件/迁徙/季节 100、年账本/EVO 400、积分 8）；`phase_in_step` 只取 1..=8；跳帧必须配累计 dt 或离散概率换算；相位禁止运行时 `rand()%N`（`06-rim-rs:.../sim.rs:1356`、`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`）。分频实体按 `(period, phase)` 分组连续存放，避免“原槽位 SoA + 到期桶下标列表”（EV-P15：100 万实体全扫 0.705 ms、桶索引 3.09 ms、相位分组 0.103 ms，【原型实测·开发机】`[原型未迁移]`）。
- **允许的并行**：仅阶段 2（按 32×32 chunk，读旧写新 `swap`；2b 独立子步）与阶段 3/4（按 `entity_id % PARTS`，`PARTS = 16` 固定不随线程数变），阶段 7 仅允许分区隔离内部并行（〔R0:C-02/STAGE 边界规则、C-04 §4.7 第 5 条〕）。三条硬规则：不共享写（并行闭包不得持有 `&mut World`）、合并顺序固定（分区升序再 `OrderKey` 全序）、不读本步被写的数据；禁止并行浮点归约与并行新建 RNG。阶段 5–8 串行（`17-project-alice:.../system_state.cpp:4957`、`:5135`；专题 11 §P3）。EV-P05/P06/P16 显示并行 CA 在 2/4/8/20 线程下 1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89× 且与串行逐字节一致，但工作量 <约 0.3 ms 时并行不划算（【原型实测·开发机】`[原型未迁移]`）；8 线程是拐点（〔R0:C-04/§4.7 第 5 条〕）。
- **固定工作量预算**：所有进入裁决/哈希/回放/联机的跨帧可续任务，完成 tick 由固定工作量（A* 扩展节点数、元素格数、评估次数、请求条数、瓦片数、事件条数）决定，而非墙钟毫秒；墙钟毫秒只是验收目标/降级触发/遥测（〔R0:R0-DEC-13〕、〔R0:C-04 引言〕），不改变单步结果。参数按〔R0:C-04/PATH-01、BUD-PATH、STG-4U/4P、DEG-03/04、GATE-08、R0-DEC-18〕：**路径固定工作量配额是逻辑调度判据**——`PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384（局部/短途）/512（一般）/2048（硬上限）`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`、每实体在途 ≤1、重试 5–60 tick、黑名单 180 tick，`Unknown ≠ No`、失败也进冷却；长距走共享目标流场或 32×32 分区 Portal 粗图。**墙钟 `path_ms_p95 ≤ 1.0 ms` 仅作峰值上限/验收与降级触发阈值**（常规 0.20–0.40 ms 摊销、规划峰值子预算 0.50 ms@1024²），不作逻辑完成/失败判据；规划峰值 0.80＝`4u` 0.30＋`4p` 0.50（常规 0.50＝0.20+0.30）；每 tick 评估次数上限（如 20k，超限低优先级 deferred 且可见）；2b 活跃元素格 ≤64,000/tick、活跃粗格 ≤16,000/tick（1024²，`[推算，待实测 GAP-P15]`）；`16-veloren:common/src/astar.rs:53` 的固定迭代分帧是同一思想。
- **零分配门禁**：`step()` 路径禁 `String/format!/HashMap 新建/Box<dyn>/Vec 扩容`；`Scratch` 随 `World` 预分配（`SmallVec` 内联容量：手持 4、每分区意图 8、每桶线索 6）；debug 计数分配器统计 `alloc_per_step`，CI 门槛 `alloc_per_step.p95 == 0`（草案 13 §6.3；`20-powder-toy:src/simulation/Simulation.cpp:1995` 定长池 + 空闲链表）。
- **活跃块与 LOD**：活跃判定只看模拟状态（具名个体/船/战斗/灾害/未完成工单/最近 8 tick 被编辑/巨兽/相邻 1 圈），不看镜头；非活跃块积分 `INTEGRATE` v0.3 **默认 `enabled=false`**；仅 DA-11 严格等价（补结与逐步精算同 tick `world_hash` 相等）通过后启用，未通过/未实测 fallback=`DeferredSettlement`（同函数固定工作量分帧，只推迟完成不改语义）；误差界只作观测（D-02r；〔R0:C-02/SYS-0018、C-04/GATE-04、R0-DEC-15〕）；`EVO` 默认关、开启时仅 `Background/Periphery` 持久分区（〔R0:C-02/SYS-0076、R0-DEC-17〕）。模拟档位 `LOD0–LOD3`（`Loaded` 完整个体 ≤2,000–5,000 / `Settled` 简化代理 4–10 tick / `Periphery` 统计群体 8–16 tick / `Background` rtsim 表 10 tick 或季节事件）由持久模拟状态决定并随存档保存，回放/联机锁定同一档位（C-03；〔R0:C-02/HASH-01 规则⑥、C-04 §4.7 第 3–4 条、R0-DEC-19〕）；确定性分级写 `DetL1/DetL2/DetL3`，测试层写 `T0–T9`。D9 测试：同种子“全图常热”与“默认热块 + 镜头移动”同检查点 `world_hash` 必须相等。

**适用边界**：本决定针对单机/弱联机优先、确定性/回放硬要求、网格 + 具名个体的 WorldBox-like 内核。以下情形重访：① 产品要求 60 Hz 个体级动作或物理子步（则子步仍留在固定 10 Hz 规则刻内部，不提高规则频率，除非整体重评 05-5）；② 单步 >4 ms 且 profiler 显示并非可并行阶段所致（先查活跃块/分频/分配，再评估“在场实体子域”）；③ 跨平台锁步成为主线且 `DetL1` 哈希失败（升级 `DetL2` 查表/libm，必要时热点 `DetL3` 定点）；④ WASM 单线程环境（rayon 自动退化顺序，语义不变）。

## Alternatives considered

1. **可变步长 + TimeScale 放大 dt（Thrive / Veloren / Mindustry 式）** — *最强论据*：实现最简单，连续物理自然，无需追帧；`23-thrive` 用 `(WorldTimeScale)` 放大 `accumulatedLogicTime` 并只跑一次固定逻辑，`16-veloren` 用 `DeltaTime = (dt * time_scale).min(MAX_GAME_DT)`，`12-mindustry` 直接把逻辑挂在渲染帧 delta 上并钳到 4 帧。*为何不选*：dt 一旦随倍速放大，概率门、冷却、寻路阈值、离散事件速率全部失真；`16-veloren` 自身的 `tick % N` 分频不受 TimeScale 影响、`23-thrive` 承认高速时 `missedUpdates`；`12-mindustry` 的变步长 `Time.delta` 使其无法做帧同步（`NetClient.java:630-633` 自认种子同步不可靠）。B 仅允许纯表现（动画/粒子/相机）或无离散事件的独立玩具。
2. **墙钟毫秒预算 + 游标续跑（SS14 大气 3 ms / Mindustry 8 ms / zhulu 4 ms 式）** — *最强论据*：工程上直观，直接保护帧时间；`14-space-station-14` 用 15 TPS + 3 ms + 每 30 瓦片查时钟 + 游标把 9,000 行大气系统压进服务器 tick（`AtmosphereSystem.Processing.cs:620`、`:682`、`:700`、`CCVars.Atmos.cs:122`、`:128`），`33-zhulu-rebuild` 用每帧 4 ms + 8 国双停止。*为何不选*：完成于哪一 tick 随机器快慢变化 → 同一存档在快机器 3 tick 跑完、慢机器 7 tick 跑完，第 5 tick 状态不同，回放/联机必然分叉（研究稿 §3.3 的裁决）；自研保留其“同线程状态机 + 游标 + 周期检查”的形态，但把切片单位换成固定工作量。墙钟只保留为 trace 遥测与 UI 守卫。
3. **60 Hz 殖民地内核 + 相机驱动 LOD（rim-rs 式）** — *最强论据*：个体殖民地（3–10 具名）的高保真移动/近战/需求需要 60 Hz；`06-rim-rs` 用 Bevy `Time::<Fixed>::from_hz(60)` 与 `SimSpeed` 多跑刻跑通；`23-thrive` 亦固定 1/60。*为何不选*：本作是 1024² 网格 + 元素 + 大量具名单位的上帝沙盒，产品锁定 10 tick/s、1 格 = 4 m、400 刻 = 1 年（DR-05）；60 Hz 会让每 tick 成本与固定预算不可比；`06-rim-rs` 的相机 `update_rate`（`src/camera.rs:30-42`、`:72-89`）直接违反“镜头不改变模拟”。需要更细物理时用引擎内子步，而不是提高规则 tick。
4. **工作线程后台写世界 / “后台切片”另开线程** — *最强论据*：看似不占主线程时间；`12-mindustry` 后台低优先级线程用 8 ms 预算推进流场并发布完成副本确实好用。*为何不选*：后台写世界使“第 N tick 的状态”取决于线程调度与锁时序；`05-stella-dei` 的并行读改写与 `12-mindustry` `ControlPathfinder` 的主线程读/后台写都是实锤反例；裁决 C-06 禁止。后台只允许“只读输入 → 私有/完成副本 → 发布”；与规则无关的慢作业（chunk 生成、法线、缩略图）进独立慢作业池，可取消。
5. **全量每 tick + 单线程（最简模型）** — *最强论据*：顺序最易推理、最易回放、无漏活跃块风险；`20-powder-toy` 单线程固定顺序 + RNG 入快照做到 612×384 全玩法。*为何不选*：EV-P02 实测 2048² 全图 CA 单线程 7.74 ms ≈ 8 ms 大档预算的 96%，EV-P01 1024² 全图 1.79 ms 是 2a 常规 0.30 ms 预算的 6 倍（【原型实测·开发机】`[原型未迁移]`；〔R0:C-04/§4.2.1〕明令全图扫描禁止常态）——不活跃块跳过就必然爆预算。因此必须“活跃块精算 + 远区积分 + 分频/错峰”。
6. **事件驱动主循环 + 日期跳跃（Worlds 式）** — *最强论据*：`03-worlds` 只存 `CurrentDate`，未来工作排 `BinaryTree<long, WorldEvent>`，无事件直接跳到下一事件日，单格更新跨度 5 年～约 16 万年（`World.cs:1347-1496`、`CellGroup.cs:2265-2391`），对宏观历史模拟极省。*为何不选*：玩家可塑形的上帝沙盒要求逐 tick 可回放、在场景观与元素扩散；跳期只能作为 P2 可选宏层优化，且必须对整个跳过区间做补偿（参照 `35-dfhack` 的 `timestream` 缺陷补偿），并对“跳过 vs 逐刻”做等价测试。

## Consequences

- **收益**：① 确定性三件套（固定步、稳定 ID/`OrderKey`、无状态派生随机）从 P0 可落实，读档继续/回放/CI 差分/联机预留共用同一时间轴；② 预算语义与机器速度解耦，快慢机在第几 tick 完成同一任务一致，锁步与回放不分叉；③ 并行边界清晰：只有阶段 2/3/4 可按固定分区并行，测试门“1 vs 8 线程 + 逐字节一致”可机械验证；④ 零分配门禁把“无帧间毛刺”变成 CI 可检的指标；⑤ LOD 与活跃块只看模拟状态，镜头移动不再污染规则，使“世界在玩家不在场时照常演化”可证明。
- **代价与已知上限**：① 单线程上限明确：2048² 全量不可行，必须靠活跃块/积分/分频把远区成本压到接近零（`prototype-results.md` 结论 1）；② 固定工作量预算在快机器上浪费余量、在慢机器上拖慢系统节奏，需按档位调参并写进数据表（初始值均为【设计】）；③ 积分推进与 D9 等价测试尚未在 `prototype/sim-core` 覆盖，默认档若先关闭积分则 2048² 大档的“远区成本 ≈ 0”目标要等 P2；④ 墙钟只做遥测意味着单帧超时保护要靠“每帧最多跑几步”的调度器上限与活跃块设计，而不是阶段内硬截断；⑤ 分频相位存储需要跨桶迁移或周期重排，维护成本待测（`prototype-results.md` [待验证] 第 9 条）。
- **触发重访的信号**：① 默认档 `step_ms.p95` 持续 >4 ms 且阶段 2/3/4 并行收益 <1.5×；② 出现必须靠后台线程写世界才能满足的玩法（如百万级实时粒子进入规则层，则应归入独立 GPU 模式而非主内核）；③ `DetL1` 哈希在同构建内因未知因素失败（先查隐式顺序/浮点/分配，再考虑升级 `DetL2`/`DetL3`）；④ 联机从合作向转为高频竞技向（才重新评估 60 Hz 或预测回滚）。

## Verification

- `cargo tree -p wb_sim -e normal` 不含 `bevy_*`/`wb_save`/`wb_script`/`wb_net`；`wb_sim` 内 `rg` 扫描无 `thread_rng|SystemTime|Instant|HashMap::iter|sin\(|cos\(|powf\(`（白名单外）。
- R0 GATE-03（`DetL1`）：同构建×同平台×同种子×同命令×同线程数×同 `data_hash` 每 50 tick `StateHash` 逐字节一致（全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图）；**1T vs 8T 亦一致（GAP-P04）作为 `DetL1` 门禁子项**；跨平台/跨构建走 `DetL2`/`DetL3`。`wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8` 哈希一致；分批 1/2/5、逐步=成批、槽位交换、意图逆序测试全过（专题 12 M8 的 D1–D9；〔R0:C-04/GATE-03/15〕）。
- 零分配：debug 构建 `alloc_per_step.p95 == 0`（`step()` 路径）；`alloc_per_step.max` 随时间单调不增。
- 基准：`wb_headless bench --profile all --warmup 200 --ticks 20000 --out bench.json` 输出四口径与过程指标（含 `path_ms_p95`、`elem_active_cells`、`elem_backlog`、`backlog_ticks`）；R0 GATE-07/08/09/10：`alloc_per_step.p95 == 0`、`path_ms_p95 ≤ 1.0 ms`（峰值上限）、各档 P95/P99 与内存上限；相对已接受基线 `step_ms.p95` 退化 >10% 即失败（§10.3/§10.4）。
- 量级证据：EV-P01…P16（`synthesis/blueprint/prototype-results.md`；i7-12700H/20T·Win11，3 次中位，约 50% 背景负载；【原型实测·开发机】`[原型未迁移]`）：1024² 全图 CA 1.79 ms（EV-P01）、2048² 7.74 ms（EV-P02，禁止常态）、脏块跳过 0.080–1.54 ms（EV-P03/P04）、并行 8 线程 4.65–5.25× 且逐字节一致（EV-P05/P16）、调度相位分组 0.103 ms（EV-P15）。正式验收待 `wb_headless bench` 空闲机复测（GAP-P18）；预算数字与分配以〔R0:C-04〕（v0.3.1）为准；实测数字与口径以 `PERF_BUDGET.md` v1.1 与 `evidence-ledger.md` v1.2 §7.2（EV-P01…P35 已登记）为准。
