# I3 `wb_path` 寻路与空间索引实现审校报告（task `i3-wbpath`，commit `a452847`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbpath`，分支 `feat/i3-wbpath`，commit `a452847`（父 `393da1a`，即旧 main）。
> 变更范围（`git show --stat a452847`）：12 文件 / +6591 −10 —— `crates/wb_path/{Cargo.toml,src/{lib,types,grid,spatial,region,astar,flow,queue}.rs,benches/path_bench.rs,results/run1.txt}`、`docs/I3_WBPATH_REPORT.md`；未触碰 `wb_core`/`wb_api`/`wb_world`/根 `Cargo.toml`/`Cargo.lock` 及任何其他 crate。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md` **v0.3**（`C-02/SYS-0032/008E`、`C-03/CRATE-04`、`C-04/STG-4P`、`C-04/PATH-01`、`C-04/DEG-03/04`、`C-04/GATE-08`、`C-04/BUD-PATH`）；草案 `从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md` **v0.3（R1 初融 + path-bench 回改）**（§1–§11、§MUST-09-01…16）；`synthesis/blueprint/prototype-results.md` §「path-bench 寻路原型」与 `prototype/path-bench/results/run*.txt`；`game/docs/DEV_STANDARDS.md`、`docs/TESTING.md`；`synthesis/qa/impl-review-i3-wbsim.md` 体例。
> 审校方式：只读审查全部源码/测试/基准/报告与 diff；在 worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_path`、`cargo bench -p wb_path --bench path_bench`（release）。未修改 game 仓库任何文件（复核后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1 (20ddd0171 2026-11-25)`，`CARGO_TARGET_DIR=E:\rust\target-review-wbpath`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 实现质量扎实、功能最小闭环完整：`PassGrid` 只读契约与 09 章 §3.2 对齐且不依赖 `wb_world`；8×8 CSR + 覆盖层 + `BlockPresence`（`bx/4 = bx>>2`）+ `Occupancy` 查询与穷举对拍通过且**避免了** `moved` 旧桶重复/`remove` 幽灵条目（`spatial.rs:413-454` + 动态测试）；`RegionIndex` 32×32 分量/Portal≤4/粗图连通/位图/3×3 标脏刷新结构正确；A* 全序 `Node`、`Found/No/Unknown` 三态、分片==整次、取消、`can_reach` 三态、路径合法性复核均成立；流场反向松弛方向正确（`nb = cur + DIR8[k]`、`next[nb] = (k+4)%8`）、`dist` 与 Dijkstra 逐格一致、分片==整建、`FlowKey` 五要素 + 区域确定性、`FlowCache` 发布式只读 `Arc`/阈值 5/LRU 8/失效剪枝、512 源上限均实现；`PathQueue` 全序、每实体在途 ≤1、退避/黑名单、欠账不丢、双实例一致；`#![forbid(unsafe_code)]`、零第三方依赖、库代码无 `HashMap`/浮点（`f64` 仅 bench 统计）、无 `unsafe`。
独立复核：`cargo fmt --all -- --check` **通过**；`cargo clippy --workspace --all-targets -- -D warnings` **通过**；`cargo test --workspace` **通过**，`wb_path` **52 passed / 0 failed**；release 基准复跑与 `results/run1.txt` 同量级（见 §6.5）。

**无 P0。** 但实现与报告以 **R0 v0.2 / 09 章 v0.2** 为基线（报告 `:5`、`:55`、`:59`、`:65`），而审校时点权威已是 **v0.3（path-bench 回改）**，且有几处直接关系到确定性/预算/续扩语义的硬缺口。需处理 **5 条 P1**：

1. **P1-1（v0.3 契约与参数漂移）**：`PATH_EXPANSIONS_PER_TICK=4096`（`queue.rs:39`）≠ v0.3 的 **2048**（32 片×64）且无 `PATH_SLICES_PER_TICK`；缺 `ASTAR_BUDGET_GENERAL=512` 与短距续扩 512–768；覆盖层阈值仍 `overlay > live/4`（`spatial.rs:457-462`，测试 `:920-939` 固化旧口径）≠ v0.3 `max(live/4, REBUILD_MIN=2048)`；`SpatialBuckets.starts` 仍按 6 层全量（`:330,381-396`）未只维护活跃层（§2.2/§2.5）；报告参数表/对照表未声明基线过期。
2. **P1-2（`Unknown` 续扩丢节点 + 全量重搜）**：`AStar::poll` 预算耗尽时直接置 `Done` 返回 `Unknown`、**弹出节点丢失**（`astar.rs:283-286`）；`AStarState::restart_with_budget`（`astar.rs:428-437`）与队列 `allow_extend`（`queue.rs:703-716`）把 `expanded` 清零、从 `New` 重跑 2048。违 09 v0.3 §4.2/D-09-12/MUST-09-04/P-04「节点弹回开表、保留 `state=Open`、提高 budget 续跑不丢节点、结果与一次大预算一致」；每次续扩浪费已做的 384 扩展，测试 `t0_astar_budget_exhausted_is_unknown_not_no`（`astar.rs:643-670`）只断言 `restart_with_budget` 返回 true。
3. **P1-3（缺 `SparseJob`/多 job 交错轮转）**：队列 job 为共享单套密集 `AStar` scratch 的 `AStarJob`（`queue.rs:198-205`），用「单活跃 Running 作业直至终态」规避 `epoch/stamp` 互踩（`queue.rs:576-588`），且**同一请求在同一 tick 内连续吃多片**直到终态/预算尽（`queue.rs:607-655`），高优先级新请求不能抢占 Running 作业。与 v0.3 §4.1/§6.2、P-25、MUST-09-16 的「每 job `SparseJob`（P50 52 KiB）、每 tick 每请求 ≤1 片、优先级轮转」不符（报告 O-8 只承认「单活跃、无抢占」，未指出「同 tick 多片」与 `SparseJob` 缺失）。
4. **P1-4（`PathQueue::new()` 默认由墙钟软预算决定完成量）**：默认 `respect_wall_budget=true`、`soft_budget_us=300`，`tick` 在分片循环里按 `Instant` 截断调度（`queue.rs:317-319,608-618`），本 tick 推进多少扩展/完成多少请求随机器速度与负载变化；违 R0 v0.3 `C-04/PATH-01` / D-09-05 / C-06「逻辑调度一律用固定工作量配额，墙钟不进入完成量判定，仅验收/降级触发/遥测」。`deterministic()` 关守卫（`:331-335`）但非默认，且 300 µs 也不是 R0 的降级阈值（0.40/0.50/1.00 ms）。
5. **P1-5（`FlowCache::advance` 默认 4 片/tick 超预算）**：`FLOW_SLICES_PER_TICK_MAX = 4`（`flow.rs:39-40`）且 `advance` 无配置、固定循环至多 4 片×4096 pop（`flow.rs:582-595`）；复跑单片 0.706–0.742 ms → 4 片 ≈ **2.8–3.0 ms/tick**，超 0.50 ms 规划峰值子预算与 1.0 ms 峰值上限（§5.4/MUST-09-11）。09 v0.3 默认 **1 片/tick = `FLOW_NODES_PER_TICK=4096`**；报告 §6.3/O-3 自承「实际每 tick 只宜推进 1 片（0.74 ms）」但代码默认仍是 4。

---

## 1. PassGrid 契约（检查项 1）— **PASS（P2-7/P2-8 附注）**

- **`PassGrid`**（`crates/wb_path/src/grid.rs:127-154`）：`size/profile/stand/step/occludes/chunk_revision(u64 全量)/revision` 与 09 §3.2 逐项一致；只读 `&self`，未出现 `Chunk`/`WorldMap` 符号；`wb_path` 仅依赖 `wb_core`（`Cargo.toml:12-13`）。额外提供 `fn adjacency(&self) -> Adjacency`（默认 `Eight`），用于 4/8 邻接配置，与 09 §4.1 P-13「4/8 邻接」相容，属合理扩展。
- **不依赖 `wb_world`**：PASS；`wb_path` 不含 `wb_world`/`wb_sim`/`wb_api` 依赖边（`Cargo.toml`）。
- **`Reach`**（`grid.rs:320-329`）：`Found(u32)/No/Unknown`，与 09 §3.5 一致；`Unknown` 在 `can_reach`（`astar.rs:475-500`）与 `AStarState::fail_reason`（`astar.rs:103-112,405-417`）中均与 `No` 区分。
- **`Mode`/`Profile`**（`grid.rs:10-88`）：5 变体 `Walk/Swim/Sail/Fly/Burrow` 与字段表一致；默认值（climb 20、wade 8、swim_max 40 等）与 §3.1 注释一致。
- **`Wake`**：未在 `wb_path` 重定义——符合 09 D-09-10 / O-09-01（`Wake` owner 为 07，`wb_path` 只产出 `PathDone`）。**`BlockedReason` 未定义**（`lib.rs:6` 文档声称拥有其语义但全 crate 无类型；09 §1.1 表把 `BlockedReason` 列为 09 owner）；报告 §8.1 只把 `Wake::Path`/`Receipt`/`BlockedReason` 一并标「待 wb_sim/wb_api 定稿」，未指出 09 把该类型划给 `wb_path`（P2-7）。
- **4/8 邻接代价模型**（`grid.rs:242-318`，`types.rs:28-35,217-251`）：`C_STRAIGHT=10/C_DIAG=14/MIN_STEP_COST=10`；`stand` 对 `<10` 代价钳到 10 保证 `octile` 可采纳；`step` 正交步 `(a+b)/2`、对角 `(a+b)/2*14/10`；`Adjacency::Four` 禁用对角且 `heuristic` 切 `manhattan`（`astar.rs:349-354`），A*/流场均从 `grid.adjacency()` 取方向表，模型自洽、可采纳。`test_grid` 的 `step` 穿角检查两条正交路径的两个侧格 `stand`（`grid.rs:279-293`），在无高差/代价分段的 `TestGrid` 上等价于「两条正交路径每一段可走」；注释已注明 TestGrid 无高差，但因此 **不能直接充当 P-05 远端高差回归夹具**（P2 附注）。
- **测试用网格**：`TestGrid`（`grid.rs:156-318`）基于 `Vec<u8>`、4/8 可配、`set_mode`/`bump_revision`/`chunk_revision` 共享单一修订号、`occludes` 恒 false；与报告 §8.1-4 披露一致，不依赖 `wb_world`。
- `can_sense` 夜间视野 `div_ceil(255)`（`grid.rs:346`）与 §3.5 的 `(sight*night_sight+254)/255` 等价 ✓；`visible` 角点两侧列检查（`grid.rs:367-412`）、`raycast_clear`/`smooth_path`/`path_is_legal`/`path_cost` 实现与测试一致。

## 2. 空间桶 / 分区（检查项 2）— **PARTIAL（P1-1 阈值/starts；P2-2/P2-9/P2-10/P2-12/P2-13）**

### 2.1 8×8 CSR 位图构建/查询/增删（`spatial.rs`）
- **构建**（`spatial.rs:369-410`）：计数排序 O(n)，按 `(layer, by, bx)` 行主序（`bucket_of:33-35`），`starts` 前缀和、`ids` 桶内有序（依赖调用方升序，已有注释）；`rebuild` 清空覆盖层与 `needs_rebuild`。✓
- **`insert/remove/moved` 的旧桶重复/幽灵 bug 是否避免**：**是**。`remove`（`:434-446`）从 `delta_bucket` 与 `delta[b]` 向量同时摘除并写 `gone`；`insert`（`:413-431`）先在 `delta_bucket` 换桶、摘旧 delta 向量，空桶删除，再 `gone.remove` 并追加到新桶；`moved`（`:449-454`）仅跨桶时 `remove+insert`。与 v0.3 §2.3 文本的差别是：本实现 `insert` **会** `gone.remove(&id)`（`:429`），而查询时只要 `delta_bucket.contains_key(&id)` 就跳过 CSR 旧条目（`:509-512`）——即用「`delta_bucket` 全局遮蔽 CSR」替代「保留墓碑」，推演各种序列（A→B→C、A→B→A、remove→insert 新桶、同桶重复 insert）均无重复/无漏；动态随机对拍测试（`:848-917`）通过。**建议**加注释说明等价性并在 `insert` 处保留 tombstone 语义（或按 v0.3 原文不清 `gone`）以防后续照蓝图回改时引入回归（P2-10）。
- **`BlockPresence` 块坐标 `bx>>2`**：PASS。`BlockPresenceSet::any_in_block(l, bx, by)` 入参为 32×32 块坐标（`spatial.rs:164-171`），`for_each_in_rect` 传 `bx / block_shift`（`block_shift = BLOCK/BUCKET = 4`，`:501,505`），等价 `bx>>2`；位图 `bits: [u64;16]`、`count: u16`、`set/clear/test/any` 正确（`:38-93`），空块仅跳过 CSR 扫描、delta 始终检查（`:506-530`）。✓
- **覆盖层重建阈值**：**FAIL（P1-1）**。实现为 `overlay > live / REBUILD_DIV`（`spatial.rs:457-462`），**缺 `REBUILD_MIN = 2048` 下限**；09 v0.3 §1.2/§2.3/D-09-15 与 path-bench 实测要求 `overlay > max(live/4, 2048)`（N=2k 时 200k 次操作重建 757 次→约 49 次，2048² 摊薄 3.82 µs/op）。测试 `t0_spatial_overlay_rebuild_threshold`（`:920-939`）断言 live=3、1 次 remove 即 `needs_rebuild=true`，把旧口径固化。
- **`starts` 只维护活跃层**：未实现（`spatial.rs:330,381-396` 固定 `Layer::COUNT=6` 层；1024² `starts` 384 KiB/2048² 1.5 MiB，v0.3 §2.2/§2.5 要求默认仅 Ground 64/256 KiB；N=2k 重建主要耗时即 6 层前缀和）。归入 P1-1。
- **矩形越界裁剪**：`for_each_in_rect` 把 `x0/y0` 用 `min(w-1)` **钳入**地图（`spatial.rs:492-497`），完全在地图外的矩形（如 1×1 地图查询 `[5,9]×[5,9]`）会返回边界格实体（测试 `:1027-1029` 固化该行为）。语义上越界矩形应与地图求交、无交集应返回空（半径/环查询有精确距离过滤不受影响，仅直接 `for_each_in_rect`/`rect_sorted` 受影响）→ P2-2。
- **查询输出确定性**：`rect_sorted`/`radius_sorted` 排序去重（`:537-552,583-596`）；`nearest` 同距取最小 `PermId`、停止条件 `(r+1)² > best_d2`（`:625-656`）与 §2.4 修正一致 ✓。桶/覆盖层遍历用 `BTreeMap/BTreeSet`，无哈希序 ✓。
- **`Occupancy`**（`:197-290`）：同层同格唯一、Ground 常驻、其余 5 层按 32×32 块懒分配、`get/set/clear` 正确；`ground: Vec<PermId>` 为 `u64` → 8 B/格（1024² 8 MiB / 2048² 32 MiB），是 §2.5 估算（u32 4 B/格）的 2 倍；报告 §8.1-3 已披露，当前可直接存 `u32::raw` 减半（P2-11）。位图/占用均派生、不入档 ✓。

### 2.2 32×32 `RegionIndex` 最小实现（`region.rs`）
- **分量**（`compute_partition:397-455`）：每分区 32×32 四邻接 BFS（不用对角避免跨区穿角），`NO_COMP=u16::MAX` 表不可站，`next_comp.saturating_add`；边界分区只扫 `x<w && y<h` ✓。
- **Portal**（`compute_portals:211-258`）：仅相邻分区对的 32 对边界格，要求两侧可站且 `grid.step(a,b)` 可走，按 `(cost, a.y, a.x, b.y, b.x)` 升序截断 ≤4 ✓；`MAX_PORTALS_PER_PAIR=4` ✓。
- **刷新与 3×3 标脏**（`mark_dirty_cell:113-132`，`refresh:140-199`）：标脏本分区 + 8 邻分区并 bump 完整 `u64` 修订号；`refresh` 重算所有脏分区，并对「与任一重算分区相邻（含自身）」的 4 邻对重算 Portal（按分区 id 升序、`pairs.sort_unstable/dedup`），空 Portal 删除键 ✓。`connected`（`:290-325`）用 `BTreeMap` visited + `VecDeque` 在 `(分区,分量)` 粗图上 BFS，正确校验 portal 端点分量；`reachable_partition_bitset`（`:348-383`）同构 ✓。
- **局限**：单一 `(profile, layer)`；无粗路线 / 段内细化 / 误差界 / `CACHE_COMPS` LRU；`refresh` 依赖调用方标脏（不自动比对 chunk revision）；首建 19.3 ms@1024²、77.2 ms@2048²（复跑）不宜入 tick。报告 O-4/O-12 已列，但 §9 结论「覆盖任务书 9 项交付」未明确标注 **MUST-09-09（误差 ≤1.5×、95% ≤1.2%、P-10）未达**（P2-12）。测试仅 3 个手写用例（同区多分量、门封刷新、3×3 标脏/Portal 上限），缺与全图 BFS/分量的随机对拍、非 32 整除/非方地图边界用例（P2-13）。

## 3. A* `poll`（检查项 3）— **PARTIAL（P1-1 预算分层；P1-2 续扩丢节点；P2-4/P2-7/P2-13）**

- **算法与确定性**：整数代价 10/14、`Node` 全序 `(score 升, cost 降, cell 行主序升)`（`astar.rs:36-59`，测试 `:771-798`）、`BinaryHeap<Reverse<Node>>` + 懒删除（`stamp!=ep || cost!=g`）+ `epoch/stamp` 懒清除、epoch 回绕清零（`:244-248`）。无随机数、无哈希序；双实例含 scratch 复用逐项一致（测试 `:752-769`）✓。`t0_astar_shortest_cost_matches_dijkstra` 在 64² 随机网格 40 对（>10 对可达）对拍 `dijkstra_distances` 代价相等、路径合法（`:583-614`）✓。
- **三态语义**：`Unreachable`（开表耗尽/端点不可站/层不匹配）↔ `Reach::No`；`BudgetExhausted` ↔ `Reach::Unknown`；`Cancelled`；`InvalidEndpoint` 枚举存在但未从 `poll` 路径产生（端点不可站/层不匹配当前归 `No/Unreachable`，`astar.rs:226-235,405-417`；`FailReason::InvalidEndpoint` 实际不可达，报告未提）→ P2 附注（并入 P2-4/P2-7）。`PollResult::Failed` 必须读 `fail_reason`，测试覆盖 `Unreachable`/`BudgetExhausted`/`Cancelled` ✓。
- **分片等价**：`Pending` 时恰好消耗 `slice` 个扩展（懒删除不计数、预算检查先于展开）；切片 64 与一次跑完路径/扩展数完全相同（测试 `:672-690`）✓。测试只测 slice=64，未覆盖 1/7/128/256/384（P2-13）。
- **预算 384/512/768/2048 语义**：**FAIL（P1-1）**。常量仅 `ASTAR_BUDGET_DEFAULT=384`、`ASTAR_BUDGET_MAX=2048`、`ASTAR_BUDGET_REGION=2048`（`astar.rs:20-27`）；**缺 `ASTAR_BUDGET_GENERAL=512` 与 `ASTAR_SHORT_EXTEND_MAX=512–768`**；`ASTAR_SHORT_HOP_MAX=48` 只导出未参与路由（报告 §4 已说明「本版仅导出常量」）；`allow_extend` 一步从 384 跳到 2048 全量重搜。
- **`Unknown` 续扩丢节点**：**FAIL（P1-2）**。`astar.rs:283-286` 弹出节点后若 `expanded >= budget` 直接 `job.state = Done; return Poll::Unknown`，**未把 `node` 压回开表**、`state` 置 `Done` 而非保持 `Open`；`restart_with_budget`（`:428-437`）把 `expanded` 清零、`state=New` 重新从起点搜。与 v0.3 §4.2 代码注释与 D-09-12「弹回开表、保留 `state=Open`、续跑不丢节点」及 MUST-09-04/P-04 不符；结果虽等价（确定性重跑）但浪费已花扩展，队列 `allow_extend` 实际成本 ≈384+2048，放大 §6.5 的 Unknown 率代价。测试 `:643-670` 仅验证 `restart_with_budget` 返回 true。
- **长距 100% 未完成是否如实**：**PASS（如实）**。报告 §6.2 明列 1024²/2048² 长距 2048 预算 100% `Unknown`，§7 表写「与预期一致，验证走流场/分层」，未称达标；与 09 v0.3 §4.3/path-bench（长距 2048 仍 999/1000 Unknown、~200 格需 ~15k 扩展）口径一致。注意因 O-2（队列未接流场/分层）实际混合负载中长距请求会经 384→2048 重启→退避→黑名单，报告 §6.5 已如实给出 10% 长距场景完成 557/2000、剩余在途 1442。
- **可见的 `AStar` 其他问题**：对已 `Done` job 再次 `poll` 返回 `Poll::No`（`astar.rs:223-225`），语义误导（如外部误用会把已 Found 的 job 当 No）；`verify_path`（`:555-571`）未校验路径格 `layer` 字段（`path_is_legal` 有 `grid.rs:497`），TestGrid 的 `stand/step` 不校验 `cell.layer == layer`，因此带错 layer 字段但同层一致的路径可能通过；`AStarState::step` 把 `Poll::No` 与 `Unknown` 都归 `Failed` 符合任务接口，但 `InvalidEndpoint` 无来源（P2-4/P2-7）。

## 4. 流场（检查项 4）— **PARTIAL（P1-5 默认 4 片/tick；P1-1 v0.3 口径；P2-5 归因；P2-9 panic 面）**

- **反向 Dijkstra 正确性**（`flow.rs:325-479`）：多源入堆；弹出 `cur`，对 `DIR8`（或 Four 用 `DIR4`）邻居 `nb = cur + d`，条件 `grid.step(nb, cur)`（反向松弛方向正确），`nd = cost + step` 饱和加，`nd < dist[ni]` 才更新并写 `next[ni] = (dir_index(dx,dy)+4)%8`（`DIR8` 对向码；Four 时 `dir_index` 返回 DIR8 下标 0/2/4/6，+4 后仍正交）✓；目标格 `next=255`；不可达格 `dist=u32::MAX, next=255`；`saturating_add` 防溢出；懒删除 `cost != dist[c]` ✓。测试 `t0_flow_dist_matches_dijkstra_and_trace_reaches_goal`（`:689-740`）逐格对拍 `dijkstra_distances` 并回溯 30 条、`t0_flow_unreachable_next_all_255` 验证隔离分量 ✓。
- **分片与整建一致**：`FlowBuilder::step(grid, slice_us, tick)` 的 pop 预算 = `slice_us * 4096 / 1000`（至少 1；`u32::MAX` 整建），**不读墙钟**（`flow.rs:405-414`）✓；`t0_flow_sliced_build_equals_whole_build`（`:779-815`）验证 128² 上 13 片级别 `dist/next/built_tick/pops` 与整建一致 ✓（报告 256² 实为 13 片）。`pops` 只计结算节点（懒删除不计），测试与可达格数一致 ✓。
- **失效通知/发布式只读**：`FlowCache`（`:490-672`）`published: BTreeMap<FlowKey, Arc<FlowField>>`、`lru: VecDeque`、`building: Option<FlowBuilder>`、`queries: BTreeMap`；`note_query` 达 `FLOW_BALANCE_MIN_QUERIES=5` 才 `should_build`；`start_build` 拒绝异键/已有构建；`advance` 完成后整场发布新 `Arc`、旧 `Arc` 不变（测试 `:945-948`）；`get` 克隆 `Arc` 共享（`Arc::ptr_eq` + `strong_count==3` 测试 `:938-941`）✓；`invalidate(key)`/`prune_before_revision(rev)`/`prune_blockers(hash)`/`invalidate_all` 接口齐全 ✓（构建中旧场读取未单独测试，仅 invalidate 后旧 `Arc` 可读，P2-13）。
- **512 源上限**：`sources` 过滤（层/区域/阻断/可站）→ 按 `(y,x)` 排序去重 → `truncate(512)`（`flow.rs:344-356`）✓；测试 600 源只留 512 个 `dist==0`（`:852-866`）✓（报告 O-11 已说明无告警计数）。
- **`FlowKey`**（`:64-92`）：`StateHasher::with_seed("FLOW_KEY") + write_u32 域标签`，吸收升序去重目标集、profile、layer、blockers_hash、region、min_chunk_rev；五要素敏感性+顺序无关+双实例一致测试 ✓（`:869-892`）。`Blockers` 为 `BTreeSet<(layer,x,y)>` 确定性哈希 ✓。
- **默认 4 片/tick 超预算**：**FAIL（P1-5）**。`FLOW_SLICES_PER_TICK_MAX = 4`（`flow.rs:39-40`），`advance` 固定循环至多 4 片（`:582-595`）且无配置项；复跑单片 mean 0.706 ms/p95 0.749/max 0.843 → 4 片 ≈ 2.8 ms/tick，超 0.50 ms 峰值子预算、也超 1.0 ms 峰值上限；09 v0.3 §5.4/D-09-04 默认 **1 片/tick（4096 pops，≈13 tick）**，4 片/tick 需 R0 单列预算（O-09-05）。报告 §6.3/O-3 已如实指出但未改默认。
- **10.26 ms / 13 片与原型 6.08 ms 差异是否说明**：**部分——归因错误（P2-5）**。报告 §6.3 只对照 EV-P12 BFS 原型 1.96 ms，并把差距归为「生产版 10/14 Dijkstra vs 原型均匀 BFS 队列」；但 09 v0.3 的权威对照是 `prototype/path-bench` **Dijkstra 10/14** 6.08 ms（256² 单目标，P95 6.77 ms，52,308 pops），本实现 9.38–10.26 ms（1024² 世界中的 256² 区域、16 源、52,481 可达、~181–195 ns/pop）≈ **1.5–1.7×** 原型（~116 ns/pop），不能归为「BFS vs Dijkstra」。真实差异主要来自 `TestGrid::step` 每次 2 格 `stand`+穿角检查、16 源/代价 10–24 差异与实现常数；且原型 Dijkstra 6.08 ms 已满足「≤8 ms 量级」，本实现未达是常数问题而非算法口径问题。报告 §7 结论「未达整场目标（O-3）」本身如实（不称达标），但归因必须改写，并按 v0.3 口径对比 6.08 ms。
- 4 邻接整建 6.11–6.29 ms ✓；场内存 320 KiB/场、8 场 ≤2.5 MiB ✓；`FlowField::step` 复核 `grid.step`（`:201-214`），`trace` 校验 `dist` 递减防环并受 `max_steps` 限制 ✓；测试 `t0_flow_stale_step_detected_and_cache_invalidation` 覆盖复核失败 → None ✓。

## 5. `PathQueue`（检查项 5）— **PARTIAL（P1-1/P1-3/P1-4；P2-1/P2-3/P2-4）**

- **预算与单片**：每请求单片 64（`SLICE_EXPANSIONS`，`astar.rs:30`；`queue.rs:622`）；每 tick 逻辑扩展预算、受理 256、挂起 4096、单片 64 均可配（`queue.rs:33-45,317-365`）✓。**但**默认 `PATH_EXPANSIONS_PER_TICK = 4096`（`:39`）≠ v0.3 的 **2048**（32 片×64），无 `PATH_SLICES_PER_TICK`；且同一请求可在同 tick 连吃多片（P1-3/P1-1）。
- **调度/确定性排序**：`order_key = (priority, goal 行主序 y<<16|x, octile, issued, req_id)`（`:443-447`）与报告/蓝图一致；`slots: BTreeMap<PermId,_>`、`queued: BTreeMap<key, entity>`、`incoming: VecDeque` 固定遍历序；`t0_queue_deterministic_order_by_priority_goal_distance_id` 验证完成顺序 `[4,3,2,5,1]` ✓；`t0_queue_dual_instance_same_seed_identical` 在 `deterministic()` 下双实例 trace 完全一致 ✓。
- **每实体在途 ≤1**：`admit_new` 替换旧 slot、旧 Queued 摘除队列键、旧 Running 清 `running`、推 `Cancelled` 回执并计 `cancelled`（`:462-477`）；测试 `t0_queue_per_entity_in_flight_one_replaces_old` ✓。`cancel_entity` 同步清 `queued`/`running`/`incoming` ✓。
- **欠账不丢**：`soft/hard` 截断或逻辑预算耗尽时未完成请求保留在 `slots`，`deferred = slots.len()`、`debt = queued.len()+running`（`:737-738`）；`t0_queue_over_budget_debt_not_lost_and_paths_legal`（128 扩展/tick、24 请求）全部完成且路径合法 ✓；`t0_queue_wall_budget_guard_defers_without_loss` ✓；`t0_queue_stats_cover_all_requests` 守恒 ✓；`Found` 前 `verify_path` 复核（`:656-679`）✓。
- **退避/黑名单状态机**：`Unknown`（非续扩或已达 2048）→ `retries+1`；`retries>=3` → `Blacklisted{now+180}`，否则 `RetryWait{now+backoff}`，`backoff = min(5<<(retries-1),60)`（`:449-452,718-733`）；到期 `wake_due` 回到 `Queued`（黑名单到期清 `retries`，`:552-574`）；测试断言 `retry@5`、`retry@15`、`black@195` ✓。注意 3 次即拉黑使 20/40/60 三段不可达，而 docstring/报告 §3.12 仍写「5/10/20/40/60」→ P2-3（与 09 §6.1「RetryWait 3 次仍失败→黑名单」一致，只是措辞）。
- **稳态数字复跑**（`PathQueue::new()` 墙钟模式、1024²、2000 请求）：稳态 5/tick：tick mean 95.7 µs / p95 **305.1 µs** / max 379.6 µs；Found 1961 / No 2 / Unknown 620（累计回执）/ Cancelled 0，剩余在途 37；有进展 tick 完成 mean **5.2**、max 13；延迟 P50 0、P95 **3** tick、max 25 tick；峰值 deferred 51；欠账 tick 213 —— 与报告 §6.5（5.2、P95=3、p95 303.7 µs）一致 ✓。
- **与 R0 预算/`GATE-08` 对照**：tick p95 305–308 µs 落在常规 0.20–0.40 ms 与规划峰值子预算 0.50 ms 内，远低于 1.0 ms 硬守卫；但 **p95≈软预算 300 µs 是「被软预算截断」的直接结果**，不是独立性能结论（`over_soft_budget` 大量触发、欠账 213/1200 tick）；且固定工作量模式（`deterministic()`，4096 扩展/tick）未被基准测量（原型 4096 稀疏交错 1.35–1.63 ms 超 1 ms）。验收表述应改为「墙钟软预算模式下 p95 ≤0.50 ms 达标；固定工作量模式待测；默认模式违反 C-06」→ P1-4/P2-6。
- **同 tick 多片 / 无抢占 / 缺 SparseJob**：**FAIL（P1-3）**。`pick_next` 优先返回 `running` 实体（`:576-588`），`tick` 循环每次给当前 Running 作业一片，`Pending` 后 `running` 保持、下一轮又选它，可在一个 tick 内连做至多 64 片直至终态；高优先级请求无法打断 Running；所有请求共享单个 `AStar` scratch（12/48 MiB），不能交错多 job。与 v0.3 §4.1/§6.2（每 job `SparseJob`、每 tick 每请求 ≤1 片、优先级轮转）及 MUST-09-16/P-25 不符。
- **队列满语义**：满时按全序淘汰 `worst > new` 的挂起项（`:480-519`），淘汰不了则对**新请求**回 `PathDone::No` 并记 `rejected_queue_full`（`:521-529`）；09 §6.2 要求「满时拒优先级 3 并记 `BlockedReason::QueueFull`，优先级 1/0 可抢占低优先级」，`No` 语义是「不可达」，会误导 07 换目标/黑名单；且当前优先级 3 的新请求也能按全序淘汰同样优先级 3 但排序更差的老请求 → P2-1。
- **`allow_extend` 重启**：见 P1-2（`queue.rs:703-716` 重新 `AStarJob::new(..., 2048)` 全量重跑并 `break` 放弃本 tick 剩余预算）。
- **`verify_path` 失败处理**：`PathDone::No`（`:674-679`）而非 `Stale`/`Cancelled`；`PathDone` 缺 `Stale` 变体，`approximate` 恒 false → P2-4/P2-7。
- **`PathQueue::new()` 默认墙钟**：**FAIL（P1-4）**。`respect_wall_budget=true`、soft 300 µs / hard 1000 µs（`:317-319`）；分片循环开头检查 `start.elapsed()`，超 300 µs 即 `break`（`:608-618`），完成量随机器速度/负载变化；违 C-06/D-09-05/PATH-01（墙钟只作验收/降级触发/遥测，不进入完成量判定）。报告 §3.10/O-8 提到「确定性回放应使用 `deterministic()`」，但默认仍非固定工作量，生产接入风险高。

## 6. 测试 / 规范 / 报告（检查项 6）— **PASS（附 P2-11/P2-12/P2-13/P2-14/P2-6）**

### 6.1 52 测试质量
- 数量与分布核对：`types` 4、`grid` 5、`spatial` 10、`region` 3、`astar` 11、`flow` 8、`queue` 11 = **52**（与报告 §5 一致）；`cargo test -p wb_path` 52 passed / 0 failed（doc-test 0）。
- 正向：A* 最短路代价 vs Dijkstra、流场 `dist` 逐格 vs Dijkstra + 回溯合法、空间矩形/半径/最近邻 vs 穷举、分区连通/位图、队列完成顺序与守恒。
- 反向：不可达 = `Unreachable/No`、预算耗尽 = `BudgetExhausted/Unknown≠No`、`verify_path` 拒非法步、`FlowField::step` 复核失败 → `None`、无路请求 `No`、队列满拒绝/抢占。
- 边界：1×1 网格、贴边、相邻直连、四邻接正交、源上限 512、空块、LRU 淘汰、欠账 24 请求、墙钟软预算触发、黑名单到期重置。
- 确定性：A* 双实例（含 scratch 复用）、流场键顺序无关与双实例一致、队列 `deterministic()` 双实例 trace 一致。
- **缺口（P2-13）**：未覆盖 09 §10 部分用例——A* 切片参数 1/7/128/256/384/100000 等价；`Unknown` 续扩后与一次大预算结果/扩展数对拍（P-04/P-14）；空间 10k 实体 + 2000 次动态操作（现 300 实体/300 步）及 `remove` 后再 `insert` 重入；`RegionIndex::connected` 与全图 BFS 随机对拍（含多分量/非 32 整除地图）；流场「构建中旧场仍可读」（现仅失效后旧 Arc）；`PathQueue` 固定工作量 200 tick 双实例/指纹与切片 64/128/256 一致（现仅短测 256 扩展/tick）；`alloc_per_step.p95==0`（`Counting` 分配器）。测试命名 `t0_*` 无 09 P-xx 映射注释。

### 6.2 规范
- `#![forbid(unsafe_code)]`（`lib.rs:36`）+ workspace 继承 `unsafe_code="forbid"`；`Cargo.toml` 仅 `wb_core` 一个路径依赖，零第三方 → PASS。
- 库代码无 `HashMap/HashSet`（全 `BTree*`/`Vec`）、无 `f32/f64`（仅 `benches/path_bench.rs` 统计用 `f64`，合理）、无随机数（`SplitMix64` 仅测试夹具/bench 生成网格）→ PASS。
- panic 面：库代码 `unwrap/expect` 两处（`flow.rs:358` 由上方 `region.contains(g)` 过滤守卫；`queue.rs:623` 依赖 `queued↔slots` 不变量），无 `panic!/unreachable!/todo!`；但公共 API 仍有可触发 panic 的索引：`FlowField::step` 的 `DIR8[k as usize]`（`flow.rs:208`，`next` 为 pub 字段，若 k∈8..=254 越界）、`Rect::cell_at`（`types.rs:204-212`，`w==0` 除零）、`BlockPresence::{set,clear,test}`（`local>=1024` 越界，`spatial.rs:58-86`，内部调用均合法）→ P2-9。
- `missing_docs` 在 workspace 为 warn，clippy `-D warnings` 通过说明全公开项有文档 ✓。

### 6.3 报告诚实性
- **已如实披露**：异质代价 384 预算 Unknown 30% 未达（O-1）；长距 2048 100% Unknown 与 09 §4.3 一致、不称达标；流场未达 ≤8 ms（O-3）；`RegionIndex` 仅最小版/首建 23.7–81.8 ms 不宜入 tick（O-4）；零分配未测（O-5）；`RouteCache`/`KnownGrid`/`InfluenceMap` 未实现（O-6/O-7/O-12）；单活跃作业/无抢占/受理 FIFO（O-8）；BinaryHeap 未对比 4 叉/Dial（O-9）；平滑/LOS（O-10）；512 源截断（O-11）；占位类型待 wb_api 切换（§8.1）；`Occupancy` u64 8 B/格（§8.1-3）。对未做/未达项整体诚实，无「称达标」。
- **不足/不实（P2）**：
  - 基线仍是 **R0 v0.2 / 09 章 v0.2**（`:5`），未披露与现行 v0.3 的差异清单（P1-1）、未说明 `REBUILD_MIN`/`starts` 活跃层/`ASTAR_BUDGET_GENERAL=512`/短距续扩 512–768/`PATH_EXPANSIONS_PER_TICK=2048`/`SparseJob` 未实现（O-8 只提单活跃）。
  - §6.3 流场归因错误（P2-5）；§7 表格「短距 A*（均匀）量级一致（1.3–1.7×）」沿用 v0.2 的 EV-P10 8.6/27.8 µs，「异质目标 P50/P95 扩展 60/384、Unknown ≤5%」也是旧章目标（v0.3 已改为超 384 续扩 512–768 与 path-bench 实测 214/459、12.4%）（P2-6）。
  - §1 称「`cargo bench` 每项 3 次取中位」，实际 `run_queue` 4 个场景各只跑 1 次、A* 扩展统计取 rep 0；队列用墙钟模式数字受负载影响但结果未标 `[波动]` 于 run1.txt（队列段）；报告未说明 `results/run1.txt` 与报告 §6.1 个别值复跑差异（1092 vs 复跑 1596 Found 等，属墙钟模式正常波动，需注明）（P2-14）。
  - §9 结论「覆盖任务书 9 项交付」未明确标注 MUST-09-09 未达（P2-12）。
  - §8.1-1「`wb_api` 合并后改为 `pub use wb_api::{Cell, Layer, PermId}`」与 main 现状不兼容（`wb_api::Layer` 仅 `Ground=0/Sky=1/Cave=2` 三变体，9 章六层 `Cave=4/Sky=5`；`wb_api::Cell` 无 `at/idx/layer()` 且 `Ord` 行主序、本占位 `Ord` 派生列主序；`PermId` 可对齐 `wb_core::ids::PermId`）（P2-8）。

### 6.4 参数表核对（报告 §4 vs 代码）
- 对齐项：`BUCKET=8`、`BLOCK=32`、`PART=32`、`PRESENCE_WORDS=16`、`C_STRAIGHT=10/C_DIAG=14/MIN_STEP_COST=10`、`ASTAR_BUDGET_DEFAULT/MAX/REGION=384/2048/2048`、`SLICE_EXPANSIONS=64`、`ASTAR_SHORT_HOP_MAX=48`、`PATH_REQ_ADMIT_PER_TICK=256`、`MAX_PENDING_REQUESTS=4096`、`RETRY=5/60`、`BLACKLIST=180/3`、`FLOW_REGION=256`、`FLOW_CACHE_MAX=8`、`FLOW_BALANCE_MIN_QUERIES=5`、`FLOW_SLICE_NODES=4096`、`MAX_FLOW_SOURCES=512`、`MAX_PORTALS_PER_PAIR=4`。
- **偏离/缺失**：`REBUILD_DIV=4` 无 `REBUILD_MIN=2048`；`PATH_EXPANSIONS_PER_TICK=4096`（v0.3=2048）；`FLOW_SLICES_PER_TICK_MAX=4`（v0.3 默认 1 片/tick）；无 `ASTAR_BUDGET_GENERAL=512`/`ASTAR_SHORT_EXTEND_MAX=512–768`；`PATH_SLICES_PER_TICK=32` 无；`PATH_TICK_BUDGET_US=300` 作软截断而非 R0 的 `0.40/0.50` 降级阈值与 `1.00 ms` 守卫。

### 6.5 独立复核结果
- `cargo fmt --all -- --check`：exit 0。
- `cargo clippy --workspace --all-targets -- -D warnings`：完成，exit 0。
- `cargo test --workspace`：exit 0；`cargo test -p wb_path`：**52 passed; 0 failed**（0.01 s）。
- release bench 复跑（`CARGO_TARGET_DIR=E:\rust\target-review-wbpath`，同一 worktree）：
  - CSR 1024² 5/15/30%：构建 0.772 / 1.901 / 3.664 ms（14.7/12.1/11.6 ns/实体）；半径查询 0.653 / 1.580 / 3.023 µs；矩形 0.540 / 1.179 / 2.164 µs；最近邻 0.197 / 0.257 / 0.336 µs；move 0.295–0.360 µs/op（与 run1 同量级）。
  - A* 1024² 短距异质 384：median 41.0 µs / p95 57.8 µs；Found 69.9% / Unknown 30.1%；扩展 mean 259 / p50 282 / p95 384（与 run1 49.0/89.5 同量级，本机负载较轻）。均匀短距 12.1/36.6 µs，Found 99.5%/Unknown 0.5%，扩展 p50 70/p95 215。长距 2048：100% Unknown，2048 扩展。
  - 流场 256²（1024² 世界内、16 源）：整建 **9.384 ms**（run1 10.262）；13 片、单片 mean 0.706 / p95 0.749 / max 0.843 ms；可达 52481；4 邻接 6.111 ms。
  - `RegionIndex` 1024² **19.310 ms**（7936 portals）、2048² **77.213 ms**（32256 portals）。
  - `PathQueue`（墙钟默认、2000 请求/1200 tick）：稳态 5/tick tick p95 305.1 µs、Found 1961、有进展 tick 完成 5.2、延迟 P50 0/P95 3 tick、欠账 213 tick；突发 200/tick 异质 Found 1596、延迟 P95 1101 tick；混合 Found 686/2000、剩余在途 1312、延迟 P95 1085 tick。与报告趋势一致；本回复跑未出现 2.78 ms 尖峰（max 542.5 µs）。

---

## 7. 可合并性（检查项 7）— **PASS**

- 分支仅改 `crates/wb_path/**` 与新增 `docs/I3_WBPATH_REPORT.md`；`main`（`9d94a75`）相对共同祖先 `393da1a` 改了 `Cargo.toml`/`Cargo.lock`、`crates/wb_core/**`、`crates/wb_api/**`、`crates/wb_world/**`、`crates/wb_{mod,narrative,net}/**`、`docs/*`、CI；**两边文件集不相交**（`main` 的 `crates/wb_path` 仍是 393da1a 的 2 文件占位，`git log main -- crates/wb_path` 仅 `393da1a`）。
- `git merge-tree --write-tree main feat/i3-wbpath` 输出单 tree 哈希、**无冲突**；分支的 `crates/wb_path/Cargo.toml` 仅追加 `[[bench]] name="path_bench", harness=false`，根 `Cargo.toml` 未被分支修改（合并保留 main 的 13-crate workspace）。
- 对 main 新 `wb_core` 的 API 静态核对：`wb_core::{SplitMix64 (new/next_u64/next_u32/below), Tick (new/raw/ZERO/saturating_add), hash::StateHasher (with_seed/write_u8/u16/u32/u64/finish)}` 签名与语义均在，`SplitMix64::next_u64/next_u32` 算法与 `StateHasher` 算法相对 393da1a 未变（main 仅新增 `Digest32` 与文档）→ 合并后随机测试网格与测试断言应不变、可编译；建议合并后仍跑一次 `cargo test --workspace` 与 bench 更新 `results/run1.txt`（新 `wb_core` 的 `missing_docs`/clippy 口径）。
- **语义重复/冲突点（合并后需处理，不阻断本分支合并）**：`wb_path::types::{Cell, Layer, PermId}` 占位 vs main 的 `wb_core::ids::PermId` 与 `wb_api::ids::{Cell, Layer}`；其中 `wb_api::Layer` 只有 3 变体（`Ground=0/Sky=1/Cave=2`），与 09 §1.2 六层（`Water=1,Bed=2,Air=3,Cave=4,Sky=5`）不一致，`wb_api::Cell::Ord` 是 `(y,x,layer)` 行主序而占位是派生 `(x,y,layer)`，`wb_api::Cell` 无 `at/idx/layer_kind->Layer` 便利方法；切换前需先修 `wb_api`（owner 02/03/09）。`wb_core::PermId` 可直接对齐（`from_raw/raw/NONE` 一致）。
- 合并顺序建议：① 先合 `main`（已是 `9d94a75`）上的 `feat/i3-wbpath` 无冲突（可 `--no-ff` 保留记录）；② 合并**前**（或 24h 内补丁）优先修 P1-2（`Unknown` 压回开表 + 续扩续跑）、P1-5（Flow 默认 1 片/tick，可配 4 片）、P1-4（`PathQueue` 默认固定工作量，墙钟仅遥测/守卫）、P1-1 中的低成本项（`REBUILD_MIN=2048` + 测试、`PATH_EXPANSIONS_PER_TICK=2048`、报告基线改 v0.3 并如实列差异）；P1-3（`SparseJob` 多 job 轮转）与 P1-1 的 `ASTAR_BUDGET_GENERAL=512`/短距续扩 512–768/`starts` 活跃层可作为紧随其后的 `fix/i3-wbpath-v03` 任务（改动集中在 `astar.rs`/`queue.rs`/`spatial.rs` 与测试）；③ 之后与 `i1-wbapi`/`i3-wbsim` 的接入任务统一 `Cell/Layer/PermId`、`BlockedReason`/`PathDone::Stale` 与 `Wake::Path`/`Receipt`、`wb_sim` 调用 `PathQueue::deterministic()`。

---

## 8. 问题清单

| ID | 级别 | 位置（绝对路径） | 问题 | 修法 |
|---|---|---|---|---|
| P1-1 | P1 | `E:/新worldbox项目调查/game-worktrees/i3-wbpath/crates/wb_path/src/queue.rs:39`；`.../spatial.rs:22-26,330,381-396,457-462,920-939`；`.../astar.rs:20-33`；`.../flow.rs:39-40`；`docs/I3_WBPATH_REPORT.md:5,55-65,161-166,179-190` | 仍按 R0 v0.2/09 v0.2：`PATH_EXPANSIONS_PER_TICK=4096`（v0.3 2048，无 `PATH_SLICES_PER_TICK=32`）；缺 `REBUILD_MIN=2048`（测试固化旧口径）；`starts` 6 层全量未只维护活跃层；缺 `ASTAR_BUDGET_GENERAL=512` 与短距续扩 512–768；`FLOW` 每 tick 默认 4 片（单列/并入 P1-5）；报告未声明基线过期/未列差异 | 改 `PATH_EXPANSIONS_PER_TICK=2048`+`PATH_SLICES_PER_TICK=32`；加 `REBUILD_MIN=2048` 并改阈值与测试；`starts` 加 `layer_mask`（默认 Ground）；补 512/768 常量与续扩策略；报告 §4/§7/§8 按 v0.3 逐项更新并对未实现项显式标「未对齐」 |
| P1-2 | P1 | `.../crates/wb_path/src/astar.rs:283-286,425-437`；`.../queue.rs:703-716`；`.../astar.rs:643-670` | `Unknown` 耗尽时弹出节点未压回开表、`state` 置 `Done`；续扩 `restart_with_budget`/队列 `allow_extend` 清零 `expanded` 从 `New` 全量重搜，违 09 v0.3 §4.2/D-09-12/MUST-09-04/P-04「弹回开表、保留 Open、不丢节点」，每次续扩多耗 384 扩展 | `Unknown` 分支 `heap.push(Reverse(node))`、保持 `state=Open` 并保留 `expanded`；续扩只提高 `job.budget`（384→512/768→2048）后继续 `poll`；队列 `allow_extend` 不新建 job；补「Unknown→续扩结果/扩展数 == 一次大预算」测试 |
| P1-3 | P1 | `.../crates/wb_path/src/queue.rs:198-205,576-588,607-655`；`.../astar.rs:163-172,208-322` | 无 `SparseJob`：共享单个密集 scratch（12/48 MiB），「单活跃 Running 直至终态」；同一请求同 tick 可连吃多片直到终态；高优先级不能抢占 Running；违 v0.3 §4.1/§6.2「每 job SparseJob、每 tick 每请求 ≤1 片、优先级轮转」/P-25/MUST-09-16 | 实现每 job 稀疏表 + 堆（`SparseJob`，开放寻址/条目表，与 Dense 字段一致）；`JobSlot.job` 改 `SparseJob`；`tick` 每 tick 每请求 ≤1 片 + `served` 集合按全序轮转；密集 `AStar` 只留 `can_reach`/同步查询；补多 job 交错与 Dense 对拍、内存测试 |
| P1-4 | P1 | `.../crates/wb_path/src/queue.rs:317-319,331-335,608-618`；`docs/I3_WBPATH_REPORT.md:43,142-152,165,186` | `PathQueue::new()` 默认墙钟软预算 300 µs 截断分片循环，完成量依赖机器速度/负载，违 C-06/PATH-01/D-09-05「固定工作量逻辑调度，墙钟仅验收/降级/遥测」；`deterministic()` 非默认 | 默认 `respect_wall_budget=false`（固定工作量 2048 扩展/tick）；墙钟守卫仅作 `GATE-08` 遥测/CI 标志（或显式 `bench_wall_mode` 构造器）；报告注明生产应使用固定工作量模式并补其基准 |
| P1-5 | P1 | `.../crates/wb_path/src/flow.rs:39-40,582-595`；`docs/I3_WBPATH_REPORT.md:65,122-126,181` | `FLOW_SLICES_PER_TICK_MAX=4` 且 `advance` 固定至多 4 片/tick：单片 0.71–0.74 ms → ≈2.8–3.0 ms/tick，超 0.50 峰值子预算与 1.0 ms 峰值上限；09 v0.3 默认 1 片/tick（`FLOW_NODES_PER_TICK=4096`），4 片需 R0 单列预算 | 默认每 tick 1 片（4096 pops）；`FlowCache::with_slices_per_tick(n)` 可配（默认 1，4 片仅基准/单列预算对照）；报告与基准同步 |
| P2-1 | P2 | `.../queue.rs:480-529` | 队列满拒新请求时回 `PathDone::No`（语义为不可达，应 `BlockedReason::QueueFull`/`Cancelled`）；同优先级 3 新请求也能按全序淘汰老请求，与「满时拒优先级 3、仅高优先级抢占」不完全一致 | 加 `PathDone::QueueFull`（或 `BlockedReason` 字段）或回 `Cancelled`；满时对 prio 3 直接拒绝；补测试断言回执原因 |
| P2-2 | P2 | `.../spatial.rs:489-497,1027-1029` | `for_each_in_rect` 把越界 `x0/y0` 钳到 `w-1/h-1`，图外矩形会返回边界格实体（测试 `(5,5)..(9,9)`@1×1 固化） | 改为与 `[0,w-1]×[0,h-1]` 求交，无交集直接返回；改测试期望为空；半径/环查询保持不变 |
| P2-3 | P2 | `.../queue.rs:47-54,449-452,718-733`；`docs/I3_WBPATH_REPORT.md:45` | 退避文档/报告写 5/10/20/40/60，但 3 次失败即黑名单，只用到 5/10；20/40/60 不可达 | 明确口径（3 次→黑名单，或 `BLACKLIST_FAILURES` 改 5 才用满序列）；同步 docstring 与报告 |
| P2-4 | P2 | `.../queue.rs:674-679`；`.../astar.rs:555-571`；`.../grid.rs:497` | `verify_path` 失败回 `PathDone::No`（应 `Stale`/`Cancelled`）；`verify_path` 未校验路径格 `layer == layer as u8`（`path_is_legal` 有）；`FailReason::InvalidEndpoint` 无来源 | 增 `PathDone::Stale{at}`（09 §6.4）或回 `Cancelled`；`verify_path` 检查 `path[i].layer == layer as u8`；端点不可站/层不匹配可映射 `InvalidEndpoint` 或删除该枚举 |
| P2-5 | P2 | `docs/I3_WBPATH_REPORT.md:119-127`；`.../flow.rs:405-466,468-478` | 报告将 10.26 ms 与 1.96 ms BFS 原型对比并归因「BFS vs Dijkstra」，但 09 v0.3 权威对照是 path-bench **Dijkstra 6.08 ms**；本实现 9.38–10.26 ms（~1.5–1.7×）真实差异（`TestGrid::step` 4×`stand`+穿角、16 源、代价 10–24、每 pop `blockers.blocks` 查表）未说明 | 改写 §6.3：对照 6.08 ms（P95 6.77 ms），量化 1.5–1.7× 差异来源；给出候选优化（RectGrid 对拍/缓存 `step`/空 `Blockers` 快速路径）后再评估是否达 ≤8 ms |
| P2-6 | P2 | `docs/I3_WBPATH_REPORT.md:7,154-166`；`.../queue.rs:33-36` | 报告 §7 沿用 v0.2 的 A* 目标（EV-P10 8.6/27.8 µs、P50/P95 扩展 60/384、Unknown ≤5%），未按 v0.3（path-bench 214/459、超 384 12.4%、短距续扩 512–768）更新；「PathQueue tick p95 达标」表述掩盖了其由 300 µs 软预算截断所致 | 按 v0.3 目标重写 §7 表；区分「墙钟软预算模式 p95 ≤0.50 ms」与「固定工作量模式待测」；补固定工作量模式基准 |
| P2-7 | P2 | `.../lib.rs:6`；`.../queue.rs:207-244`；`.../astar.rs:223-225` | `BlockedReason` 类型未定义（09 §1.1 划给 09，lib 文档声称其语义，§8.1 只笼统列待定稿）；`PathDone` 无 `Stale`；`approximate` 恒 false；对 `Done` job 再 `poll` 返回 `Poll::No` | 在 `wb_path` 定义 `BlockedReason`（`Unknown/Unreachable/QueueFull/Cooldown{until}/Blacklisted{until}/Stale`）并在回执携带；`Poll` 对 Done job 的返回改文档化/明确；`approximate` 留给流场/分层接入时置位 |
| P2-8 | P2 | `.../crates/wb_path/src/types.rs:37-162`；`.../lib.rs:13-16`；`docs/I3_WBPATH_REPORT.md:170-175` | 「待 wb_api 合并后 `pub use wb_api::{Cell,Layer,PermId}`」与 main 不兼容：`wb_api::Layer` 仅 3 变体（Ground=0/Sky=1/Cave=2）且与 09 六层（Water=1/Bed=2/Air=3/Cave=4/Sky=5）冲突；`wb_api::Cell` 无 `at/idx/layer()` 且 `Ord` 行主序 vs 本占位派生列主序；`PermId` 可直接用 `wb_core::ids::PermId` | 报告 §8.1 增列该阻塞点；主进程协调 02/03/09 先修 `wb_api::Layer` 六层与 `Cell` 便利方法/Ord 口径；切换时保持算法签名不变并补适配测试 |
| P2-9 | P2 | `.../flow.rs:206-209`；`.../types.rs:204-212`；`.../spatial.rs:58-86` | 公共 API panic 面：`FlowField::step` 直接 `DIR8[k as usize]`（`next` 为 pub 字段，k∈8..=254 越界 panic）；`Rect::cell_at` w=0 除零；`BlockPresence::{set,clear,test}` `local>=1024` 越界 | `step` 用 `*DIR8.get(k as usize)?` 或改 `next` 私有 + 访问器；`cell_at` 加 `if self.w==0 { return Cell::default() }` 或 Option；`BlockPresence` 用 `get/get_mut` 或 `debug_assert!(local<1024)` 后安全返回 |
| P2-10 | P2 | `.../spatial.rs:413-431,509-512`；`docs/I3_WBPATH_REPORT.md:40` | `insert` 清 `gone`（:429）并以 `delta_bucket.contains_key` 跳 CSR（:510），与 v0.3 §2.3「insert 不清 gone、gone 只过滤 CSR」文本不同；行为推演正确但依赖额外不变式；动态测试未覆盖「CSR 实体 remove 后再 insert 到新桶」 | 加注释说明「`delta_bucket` 遮蔽 CSR」等价性；或按 v0.3 改为不清 `gone` 仅靠 `gone` 过滤 CSR；补 remove→insert 重入回归测试 |
| P2-11 | P2 | `.../spatial.rs:197-204`；`docs/I3_WBPATH_REPORT.md:174` | `Occupancy.ground: Vec<PermId>`（8 B/格）= 09 §2.5 估算（4 B/格）的 2 倍：1024² 8 MiB / 2048² 32 MiB | 短期可改存 `u32`（`PermId::raw() as u32`，配合 `PermId::from_raw`），或待 `wb_api` 槽位映射后切 `u32`；报告补记账影响 |
| P2-12 | P2 | `.../region.rs:37-55,140-199,287-383`；`docs/I3_WBPATH_REPORT.md:136,182,194` | `RegionIndex` 仅分量/Portal/粗图连通/位图：无 `coarse_route`、无段内细化（256/段）、无误差界、无 `CACHE_COMPS` LRU；MUST-09-09（≤1.5×、95% ≤1.2%、P-10）未达；全量首建 19–24/77–82 ms 不宜入 tick；报告 §9「覆盖 9 项交付」未明示该 MUST 未达 | 报告结论与 §7 增「MUST-09-09 未达（最小版，仅连通性）」；后续任务实现粗路线/细化/误差 CI 与按需/分帧首建；`RegionIndex` 多 `(profile,layer)` 槽 |
| P2-13 | P2 | `.../crates/wb_path/src/{spatial,region,astar,flow,queue}.rs` 测试块 | 测试覆盖缺口（P-04/P-09/P-13/P-14/P-16/P-25/P-26/P-27 部分）：切片 1/7/128/256 等价；Unknown 续扩与一次大预算对拍；空间 10k 实体 + 2000 动态操作与 remove→insert；`RegionIndex` vs 全图 BFS 随机对拍（多分量/非 32 整除/边界）；流场构建中旧场可读；固定工作量队列 200 tick 双实例指纹与 64/128/256 切片一致；`alloc_per_step` 计数分配器 | 按 09 §10 P-xx 编号补测试（或在测试名注明映射）；优先 P-04/P-13/P-25/P-26 |
| P2-14 | P2 | `.../benches/path_bench.rs:201-352,537-648,692-710`；`crates/wb_path/results/run1.txt:22-34`；`docs/I3_WBPATH_REPORT.md:85,138` | 基准口径：报告称「每项 3 次取中位」，但队列 4 场景各 1 次、A* 扩展仅取 rep0；队列用 `PathQueue::new()` 墙钟模式，结果随负载波动；`run1.txt` 队列段未标负载/日期，与复跑（Found 1551→1596、557→686）有差异 | 队列场景 3 次取中位（或注明单次）；扩展统计三 rep 中位；`run1.txt` 头部加口径/日期；报告 §6.5 注明墙钟模式波动；补固定工作量模式基准（2048 扩展/tick） |

**最严重项**：**P1-4**（`PathQueue::new()` 默认由 300 µs 墙钟软预算决定每 tick 完成量，直接破坏 C-06/关键确定性纪律）+ **P1-2**（`Unknown` 续扩丢节点/全量重搜，违 MUST-09-04/P-04 且放大预算浪费）+ **P1-5**（`FlowCache::advance` 默认 4 片/tick ≈2.8 ms/tick 超 1 ms 峰值上限）；其次是 **P1-1**（v0.3 参数/阈值漂移）与 **P1-3**（缺 `SparseJob`/轮转、同 tick 多片、无抢占）。

---

## 9. 合并建议

1. **建议合并**（可合并性 PASS：`main` 与分支文件集不相交、`merge-tree` 无冲突、零外部依赖、`fmt/clippy/test` 全绿）。合并前或合并后 24h 内优先打补丁修 **P1-4**（默认改固定工作量，局部几行）、**P1-5**（默认 1 片/tick + 配置项）、**P1-2**（`Unknown` 压回开表 + 续扩不复位 `expanded`，局部改动 + 回归测试），以及 **P1-1** 的低成本项（`REBUILD_MIN=2048` + 测试、`PATH_EXPANSIONS_PER_TICK=2048`、报告基线改 v0.3 并列差异）；每项改后重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo bench -p wb_path --bench path_bench` 并更新 `results/run1.txt`。
2. **P1-3（`SparseJob` + 多 job 交错轮转 + 每 tick 每请求 ≤1 片）与 P1-1 剩余项（`ASTAR_BUDGET_GENERAL=512`/短距续扩 512–768/`starts` 活跃层）** 建议作为紧随其后的 `fix/i3-wbpath-v03` 任务（改动集中在 `astar.rs`/`queue.rs`/`spatial.rs` + 测试），或与 `wb_sim` 的路径接入任务合并排期（必须先有 `SparseJob` 才能多请求交错与抢占）。
3. **报告修改**：`docs/I3_WBPATH_REPORT.md` 在合并前至少更新 §1 基线为 R0 v0.3/09 章 v0.3、§4 参数表与 §6–§8 的差异/归因（P1-1、P2-5、P2-6、P2-12、P2-14），避免后续读者把「v0.2 基线」当成达标；保留 §8 open 的诚实清单并将本节新增的未对齐项并入。
4. **合并顺序**：`main` 已含 `9d94a75`（`wb_core` v0.3/`wb_api`/`wb_world`），直接合并本分支无冲突；之后与 `i3-wbsim`、`i1-wbapi` 的整合任务统一 `Cell/Layer/PermId`（需先修 `wb_api::Layer` 六层，P2-8）、`BlockedReason`/`PathDone::Stale` 与 `Wake::Path`/`Receipt`（P2-7），并让 `wb_sim` 以 `PathQueue::deterministic()`/固定工作量驱动；`fetched` 分支不触碰 `Cargo.lock`/根 `Cargo.toml`，无锁冲突。
5. **后续里程碑（非本分支阻断）**：`RouteCache`（三重校验/LRU）、`KnownGrid`/`KnowledgeSync`、`InfluenceMap`、分层粗路线+细化（P2-12）、`alloc_per_step.p95==0` 计数分配器门禁（O-5）、4 叉堆/Dial 基准（O-9）；与 13 章 `wb_headless bench --path-bench` 整机复测（GAP-P17/P18）。
