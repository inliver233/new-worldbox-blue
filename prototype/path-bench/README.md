# path-bench — 寻路原型微基准（《新世界盒》）

> 状态戳：`[原型实测·开发机]` `[原型未迁移]`（数字只回答“量级是否可信”，不是验收阈值；见 `synthesis/blueprint/PERF_BUDGET.md` §0.2/§6.4 与 `CONTRACTS-R0.md` `C-04/BUD-PATH`、`GATE-08`）。
> 对应蓝图：`CONTRACTS-R0.md` v0.2（`C-02/SYS-0032 PATH`、`C-03/CRATE-04 wb_path`、`C-04/STG-4P`、`C-04/BUD-PATH`、`GATE-08`、`D-06/D-10`）、`PERF_BUDGET.md` §3.3–§3.4、R-SA（`research-sim-ai-pathfinding-perf.md`）§4.1–§4.9、草案 09 章 §2–§6。
> 依赖：**纯 std，无外部 crate**（自实现 SplitMix64、FNV-1a、稀疏开放寻址表、二叉堆用 `std::collections::BinaryHeap`）。

## 1. 运行方式

```bash
export PATH="/e/rust/cargo/bin:$PATH"
export CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-pathbench'
cd prototype/path-bench
cargo test --release                  # 15 项单测/集成测试（~0.1 s）
cargo run --release                   # 全量约 11–14 s，stdout 即结果
cargo run --release -- --seed 0x5EED20261217 --only astar   # 单项：all|spatial|astar|flow|queue|det
```

- 默认种子 `0x5EED_20261217`；同种子输出确定性哈希（`[det]` 行）跨运行逐字节一致。
- 3 次完整运行的原始 stdout：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（3 次取中位的结果表见 `synthesis/blueprint/prototype-results.md`「path-bench 寻路原型」一节）。
- 硬件：12th Gen Intel Core i7-12700H（6P+8E，14 核/20 线程，24 MiB L3）/ 15.8 GiB / Windows 11 Home China 10.0.26100 / rustc 1.100.1 (`x86_64-pc-windows-msvc`) / `[profile.release] opt-level=3, lto="thin", codegen-units=1`；单线程；计时 `std::time::Instant`；每项先预热再多次取中位，P50/P95/P99 为最近秩。测试期间机器有后台负载（其他子进程），部分项三次波动 >20% 已在结果表标 `[波动]`。
- 夹具：`RectGrid`（1024²/2048²/256²/512²，20% 障碍，可站格地形代价 10–22：道路 10/草甸 12/森林 14/荒漠 16/沼泽 22；`step` 含对角穿角检查——两条正交路径每一段都可走）。**不是生产 `WorldMap`**：不含高程/水域/火/冰/门/净空（由 `wb_world` 的 `PassGrid` 实现消化）。

## 2. 模块与蓝图契约映射

| 模块 | 内容 | 蓝图对应 |
|---|---|---|
| `src/grid.rs` | `Cell{x,y,layer}`、`Layer`（6 层）、`Mode`/`Profile`（与 09 §3.1 字段一一对应）、`DIR8`/`DIR4`、`octile(10/14)`、**`PassGrid` trait**、`RectGrid` 夹具、`components_4` | 09 §3.2 `PassGrid` 契约：`size/profile/stand/step/occludes/chunk_revision/revision` 全部实现；`wb_path` 不出现 `Chunk`/`WorldMap` 符号（`C-03/CRATE-04`） |
| `src/spatial.rs` | `SpatialIndex`（8×8 桶 CSR、按层、计数排序构建、`delta`/`gone` 覆盖层、`note_overlay` live/4 阈值）、`BlockPresenceSet`（32×32 块×层 1024 位 + count）、`Occupancy`（Ground `u32`/格）、`query_radius`/`query_rect`（输出按 id 升序） | 09 §2.1–§2.5 / R-SA §4.1 / D-06；`BUCKET=8`、`REBUILD_DIV=4` |
| `src/astar.rs` | `Node{score,cost,cell}` 全序（score 升→cost 降→cell 升）、`AStarJob{budget=384, expanded, state, mode}`、`Poll{Pending,Found,No,Unknown,Cancelled}`；`DenseAStar`（单 job 密集 scratch：`g/parent/stamp` × w×h + 堆）；`SparseJob`（每 job 稀疏表 + 自有堆） | 09 §4.1–§4.3 / R-SA §4.2；`C_STRAIGHT=10, C_DIAG=14`；`octile` 启发；`ASTAR_BUDGET_DEFAULT/MAX = 384/2048`；相邻直连快路径；`Unknown ≠ No` |
| `src/flow.rs` | `Rect` 区域、`FlowField{dist:Vec<u32>, next:Vec<u8>}`、`FlowBuild`（分片 `advance(max_pops)`）、`build_flow`（多源 Dijkstra 10/14，8 邻域不穿角）、`next_step`（返回前复核 `grid.step`）、`retrace`/`retrace_raw` | 09 §5.1–§5.4 / R-SA §4.5；`next[k]` 方向码 0–7，255=目标/不可达；`FLOW_SLICE_NODES=4096`、`FLOW_POPS_PER_TICK=16384`（4 片）在基准中按此口径 |
| `src/queue.rs` | `PathQueue{cfg, buckets[4], in_flight:BTreeMap, order:BTreeSet<(priority,issued,id,entity)>}`、`PathReq`、`ReqOutcome`、`ReqDone`、`tick()`（受理 ≤256/tick、每请求单片 `SLICE_EXPANSIONS=64`、每 tick `PATH_EXPANSIONS_PER_TICK=4096`、墙钟守卫 `slice_us`、`MAX_PENDING_REQUESTS=4096`、每实体在途 ≤1、Unknown 且 `allow_extend` 时 budget 384→2048 续跑） | 09 §6.1–§6.2 / R-SA §4.9 / `C-04/BUD-PATH`、`SYS-0032 PATH` |
| `src/util.rs` / `src/rng.rs` | 统计/格式化、FNV-1a（仅原型校验，非生产）、SplitMix64 | — |
| `src/main.rs` | 5 组基准 + 确定性指纹 + 15 项测试 | — |

`PassGrid` 与蓝图 09 §3.2 的逐方法对应：

```rust
pub trait PassGrid {
    fn size(&self) -> (u32, u32);
    fn profile(&self, id: u8) -> Profile;
    fn stand(&self, c: Cell, layer: Layer, p: &Profile) -> Option<u32>;   // None=不可站；Some(基础代价≥10)
    fn step(&self, from: Cell, to: Cell, layer: Layer, p: &Profile) -> Option<u32>; // 含穿角检查
    fn occludes(&self, c: Cell, layer: Layer, from: Cell, to: Cell) -> bool;
    fn chunk_revision(&self, cx: u32, cy: u32) -> u64;                    // 完整 u64
    fn revision(&self) -> u64;
}
```

- `wb_path` 侧（A*/流场/队列）只依赖该 trait；`RectGrid` 是原型夹具实现（Ground/Walk），生产由 `wb_world::WorldMap` 按 09 §3.3 规则表实现同一 trait。`occludes/chunk_revision/revision` 在本原型中实现并参与测试，但不参与寻路基准。

## 3. 基准内容

1. **空间桶 CSR**（1024² N=2k/20k/100k；2048² N=2k/20k）：计数排序构建（复用 scratch）、`BlockPresenceSet` 构建、`Occupancy` 构建、20,000 次半径查询（r∈[4,24]，闭区间欧氏 d²，结果排序）、朴素 O(N²) 对照（200 次样本）、动态 200,000 次（50% move 随机重定位 / 25% remove / 25% insert）的原始覆盖层与阈值重建（`overlay > live/4` 时重建，重建成本计入）两种口径、邻近移动（±1 格，多数桶内移动=空操作）、动态后与朴素对拍。
2. **A* poll**（1024² 主夹具，2048² 抽样）：短距（octile 8–32 格 ≈ 20 格，1000 对，budget 384→2048）、长距（octile 160–240 格 ≈ 200 格，1000 对）budget 384 / 2048 / 32768（成功预算，超出 2048 硬上限，仅用于测成功路径成本）、封闭小室真 `No`（1200 对，expanded=81）、4 邻接 vs 8 邻接（300 对同批）、`SparseJob`（slice=64 逐 job）与 `DenseAStar` 对拍、每 tick 请求容量（0.70 ms / 1.0 ms）、固定工作量 4096 扩展的耗时与预算占比。
3. **流场**（256² 默认区域 + 1024²/2048² 全图）：单目标、多源 512 目标、整行墙多连通域（可达集==分量并集）、与 A* 对拍代价、回溯（复核/原始指针）、单次 `next_step`、固定工作量分片（4096 pops/片，4 片/tick）与墙钟 1 ms/tick 分片的帧数/单片耗时。
4. **PathQueue**（1024²，2000 实体，200 ticks）：`mixed`（40 req/tick：70% 短/20% 中/10% 长；优先级 10/20/40/30%）、`short_only`（60 req/tick）在 700 µs 与 1000 µs 墙钟守卫下；`light mixed`（2 req/tick）；固定工作量（4096 扩展/tick，无墙钟）；切片无关性（300 唯一实体各 1 请求，slice 64/128/256 结果哈希一致）。每实体在途 ≤1：已有在途请求的实体不再重复提交（`skipped_busy` 计数）。
5. **确定性**：同种子双实例（grid+spatial+astar dense/sparse+flow+queue）指纹逐字节一致；固定工作量队列结果哈希跨 3 次运行一致；不同切片参数下 A*/流场/固定工作量队列最终结果相同（测试）。

## 4. 与蓝图伪代码的差异 / 原型发现的问题（供 09/13 章修订）

1. **单个 `AStar` 密集 scratch 无法交错多个在途 `poll` job**（09 §4.1/§6.2）：`g/parent/stamp/heap` 是共享的，`PathQueue` 同时挂起多个 job 按 64 扩展/片轮转时，后一个 job 的 `epoch` 会覆盖前一个 job 的 `stamp`/`parent`，`heap.clear()` 会清掉开表。本原型用 **`SparseJob`（每 job 自有稀疏表+堆）** 解决：每 job 内存 P50 52,224 B / max 71,680 B（1024² 下 `DenseAStar` 单 job scratch = 12 MiB）；代价是每扩展 211–307 ns vs 密集 131–160 ns（约 1.5–2.2×）。**建议 09/13 明确「队列内多 job 交错用每 job 稀疏状态（或按 job 槽位分配窗口化密集 scratch）」，并据此重算 `PATH_EXPANSIONS_PER_TICK`。**
2. **覆盖层 `insert`/`remove` 伪代码缺陷**（09 §2.3）：`insert` 里 `gone.remove(&id)` 会把刚 `moved` 进 `gone` 的 id 重新可见 → 旧 CSR 桶与新 delta 桶各返回一次（重复）；`remove` 只把 id 放进 `gone`/`delta_bucket`，不从未 `delta` 向量中摘除 → 已删除实体仍从 delta 返回。本原型修正为「`insert` 不清 `gone`；`remove` 同时从 `delta[b]` 摘除」，并用「动态操作后与朴素逐查询对拍 + 无重复」回归测试覆盖。
3. **`BlockPresence` 查询的坐标口径**：`for_each_in_rect/radius` 伪代码把桶坐标 `bx,by` 直接传给 `any_in_block`；`BlockPresence` 是 32×32 块粒度（桶 8×8 → `bx/4, by/4`）。本原型按 `bx/4, by/4` 实现（否则只查每 4 个桶里的第 0 个桶对应块，会漏空块判断或越界）。
4. **`Unknown` 续扩丢节点**（09 §4.2）：伪代码在弹出节点后检查 `expanded >= budget` 并 `state=Done` 返回 `Unknown`，该节点被丢弃；把 `budget` 提到 2048 续跑会丢开表节点、可能非最优/误判。本原型在返回 `Unknown` 前把节点压回开表并保留 `state=Open`，调度器提高 `budget` 后直接续跑。
5. **`rebuild` 的固定开销与 `starts` 口径**：`starts` 长度 `6×bw×bh+1`（1024² 98,305×4 B=384 KiB；2048² 1.5 MiB），每次重建都要清零+前缀和全部行。N=2k 时 1024² 重建 0.21 ms、2048² 0.92 ms（主要是 393k 行的前缀和，而非实体计数）；N=20k 时 1024² 0.30 ms、2048² 1.04 ms。**建议**：只维护实际使用的层（Ground 单层 `starts` 仅 64 KiB@1024² / 256 KiB@2048²），或对小 N 提高覆盖层重建阈值（见第 6 条）。
6. **覆盖层用 `BTreeMap/BTreeSet` 的代价**：原始覆盖层操作 357–451 ns/op（对比 EV-P09 FxHashMap 46.6 ns/op，约 8–10×）；邻近移动（±1 格，多数桶内移动=空操作）192–255 ns/op。阈值 `overlay > live/4` 下：N=20k 摊薄 0.38–0.68 µs/op（可接受），但 **N=2k 时每 ~500 次操作就重建一次**（200k 次触发 757 次重建）→ 1024² 摊薄 1.09 µs/op、2048² 3.82 µs/op（重建成本/实体数被放大）。**建议 09 §2.3**：阈值加下限（如 `overlay > max(live/4, 2048)`）或按层/按块增量重建；并明确 `moved` 只在跨桶时写覆盖层。
7. **流场反向松弛方向**：09 §5.3 伪代码写 `nb = offset_checked(cur, *d)` 与注释「`nb = cur − DIR8[k]`，`next[nb]=k`」矛盾；本原型按注释实现（`nb = cur − DIR8[k]`，`grid.step(nb, cur)`，`next[nb]=k`），并用「沿 `next` 回溯代价 == `dist` == A* 代价」对拍验证。
8. **地形代价 10–22 削弱 octile 启发**：EV-P10 的 256² 均匀代价（10）短距扩展 P50=72；本原型 1024² 含地形代价（均值 ≈13.5）后短距扩展 P50=214 / P95=459，**超 384 预算 124/1000（12.4%）**（EV-P10 为 0.5%），P50 时间 28 µs（含 `grid.step` 契约调用）。说明 09 §4.3 的「384 默认预算适用短距」只在均匀/近均匀代价下成立；**建议**：把短距默认预算提到 512–768，或按区域最小地形代价调整启发（仍须保持可采纳），或接受 `allow_extend`（本原型短距 1000 条中 0 条最终 Unknown，全部续扩后 Found）。
9. **2048 硬上限对 ~200 格长距远远不够**：长距（160–240 格）1000 条在 budget 384 时 999 Unknown；budget 2048 时仍 999 Unknown（全部耗尽 2048）；扩到 32768 才 498/500 Found，扩展 P50=14,870 / P95=21,427、时间 P50=2.31 ms / P95=3.56 ms（3 次中位）。**2048 硬上限不是「长距兜底」，长距必须走流场/分层长途（R-SA §4.2 的 `octile > 48 格` 分流规则被本实测支持）；中距（48–96 格）也有部分超 2048（light mixed 400 条中 105 条 Unknown=26%，含 10% 长距 + 部分中距）。**
10. **流场 Dijkstra 比 BFS 慢约 3×**：256² 单目标 6.08 ms（EV-P12 BFS 1.96 ms）；1024² 全图 113.1 ms（836k pops）；2048² 全图 603.6 ms（3.35M pops）。1 ms/tick 墙钟分片：256² 需 7 帧（EV-P12 2–3 帧）、1024² 112 帧、2048² 664 帧；固定工作量 4096 pops/片：256² 13 片=4 tick、1024² 205 片=52 tick、2048² 818 片=205 tick（4 片/tick），单片 P50 0.49/0.54/0.87 ms。**结论：`FLOW_REGION=256×256` 区域场必须坚持，1024²/2048² 全图场不可行；生产 10/14 Dijkstra 的分片预算需按 0.49–0.87 ms/4096 pops 重估（GAP-P10）。**
11. **`PathQueue` 固定工作量 4096 扩展/tick 在交错稀疏后端下≈1.3–1.6 ms，超过 0.70/1.0 ms 预算**（09 §6.2 的 0.49–0.52 ms 推算基于密集后端 0.119 µs/扩展）。实测：密集单 job 4096 扩展 × 143–146 ns ≈ 0.59–0.60 ms（0.70 ms 的 84–85%）；队列内稀疏后端 4096 扩展 × 330–397 ns ≈ 1.35–1.63 ms（固定工作量实测 tick P50 1.32–1.62 ms / P95 1.74–1.93 ms）。**建议 09/13 二选一**：① `PATH_EXPANSIONS_PER_TICK` 降到 ~2000–2500（按 0.30–0.37 µs/扩展 ≈ 0.6–0.9 ms），或 ② 调度器改为「短请求整次跑完（密集 scratch）+ 仅长请求分片（稀疏/可抢占）」，并重测 P95。
12. **64 扩展/片 + 4096/tick 的轮转语义与等待延迟**：`pick_next_round_robin` 在本原型实现为「按 `(priority, issued, id, entity)` 全序 + 本 tick 内 `served` 集合，每请求每轮 ≤1 片」——即**优先级 FIFO 而非跨 tick 公平轮转**；当 1800+ 请求在途时每 tick 只服务前 64 个（4096/64），短请求 4 片需排队数十 tick：mixed 700 µs 实测等待 P95=128 ticks（90.8 ms 墙钟）、吞吐 4,344 req/s（完成 622/200 tick）；short_only 700 µs 完成 2,151/200 tick（10.8/tick、14,991 req/s）、等待 P95=126 ticks（89.1 ms）；轻载（2 req/tick）等待 P95≈1 tick。若要求等待 P95 低，需要「完成优先/多片同 tick」的调度策略，或按优先级限制在途短请求数。墙钟守卫本身达标：mixed 700 µs tick P95=0.725 ms、1000 µs P95=1.022 ms（单片 overshoot ~10–25 µs）。
13. **确定性**：固定工作量模式下同种子双实例指纹一致（`0x0416164B69D0A862`，spatial/astar/flow/queue 四个子哈希全等）、跨 3 次运行一致；固定工作量队列结果哈希 `0x7F4BFEC4D81BEA0B` 3 次一致；切片 64/128/256 结果哈希 `0xC1A260AA1F1F287A` 一致（300 唯一实体）；A* `DenseAStar` 与 `SparseJob` 在 60+100 条查询上路径/代价/扩展数/结果逐字段一致；A* 切片 1/7/64/384/100000 路径/代价/扩展数一致。**墙钟模式（`wall_clock=true`）完成量依赖机器速度/负载，不纳入确定性哈希**（与 09 §6.2「完成量只由固定工作量决定」一致：墙钟只做守卫/遥测）。

## 5. 测试（`cargo test --release`，15 项全过）

- `grid::tests::passgrid_rules`：`stand/step` 代价与穿角规则、越界/非邻接/错误层、octile 可采纳。
- `grid::tests::sealed_room_is_unreachable`：封闭小室分量隔离。
- `spatial::tests::csr_matches_bruteforce_with_overlay`：CSR + 覆盖层（move/remove/insert）后 200 次随机半径查询与朴素一致、结果无重复（回归 `insert` 清 `gone` 的重复 bug）、`Occupancy` 点查。
- `spatial::tests::overlay_rebuild_threshold`：`overlay > live/4` 置位与重建清理。
- `astar::tests::astar_slice_invariance_and_optimality`：60 对随机查询 × slice∈{1,7,64,384,100000} 路径/代价/扩展数一致；稀疏==密集；路径合法且代价==独立 Dijkstra 最优。
- `astar::tests::astar_budget_unknown_then_extend`：384 耗尽→Unknown（expanded=384）→提到 2048 续跑→Found。
- `astar::tests::astar_four_neighbor_legal_and_not_cheaper`：4 邻接路径仅正交步、合法、代价 ≥ 8 邻接。
- `flow::tests::flow_matches_components_and_astar`：整行墙多连通域可达集==分量；30 格与 A* 代价一致；回溯合法且累加代价==dist；多源并集。
- `flow::tests::flow_sliced_equals_unsliced`：切片 1/17/256/4096 与整场 `dist`/`next` 逐字节一致。
- `flow::tests::flow_region_subrect`：子区域 `Rect` 越界返回 `u32::MAX`。
- `queue::tests::fixed_work_slice_invariance`：固定工作量 slice 64/128/256 结果哈希与 outcome 计数一致；同参数双实例一致。
- `queue::tests::in_flight_limit_pending_cap_and_replace`：pending 满拒闲逛、高优先级抢占、每实体在途 ≤1、同实体替换旧请求取消。
- `queue::tests::wall_clock_guard_defers_without_illegal_state`：极小墙钟守卫（100 µs）下 deferred 计数 >0、每 tick 扩展 ≤4096、请求守恒（results+pending+in_flight==提交数）。
- `tests::determinism_two_instances_identical`：同种子双实例全链指纹一致。
- `tests::passgrid_adapter_costs_are_admissible`：所有可站邻接步代价 ≥ octile 增量（启发可采纳）。

## 6. 局限与 `[待验证]`

- `RectGrid` 只模拟 Ground/Walk（地形代价 + 障碍 + 穿角）；水域/火/冰/桥/门/高程/净空/多 Z 层、`KnownGrid`、`Blockers` 哈希、`FlowKey`/`FlowCache` LRU、`RouteCache` 三重校验、32×32 分区连通 + Portal 分层长途、`RetryWait`/`Blacklist`/流场升级均未实现。
- `PathQueue` 未实现重试退避/黑名单/流场升级（`Unknown` 为终态）；`allow_extend` 只对优先级 ≤2 生效（闲逛长距直接 Unknown）。
- 未测 4 叉堆/桶队列、零分配计数（`alloc_per_step`）、`Instant` 分辨率对单片计时的量化影响；未做多线程/后台构建流场（C-06 要求同模拟线程分帧）。
- 未在空闲机复测（与 sim-core/script-bench 同一台开发机，后台负载约 50%，部分项三次波动 >20% 标 `[波动]`）。
- 生产 10/14 Dijkstra 换桶队列/4 叉堆后的建场耗时、流场缓存命中率、`FLOW_BALANCE_MIN_QUERIES=5` 的真实分布、`PATH_EXPANSIONS_PER_TICK` 修订值、短距预算 384→512/768 的效果、混合调度（短请求整跑+长请求分片）的等待 P95 均 `[待验证]`（建议由 `wb_path/benches` 或 `wb_headless bench --path-bench` 在 I3 阶段复测）。
