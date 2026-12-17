# I3 wb_path 审校摘要（a452847）

结论：**有条件通过**；7.6/10；**P0×0、P1×5、P2×14**。详版 `synthesis/qa/impl-review-i3-wbpath.md`。

复核：fmt/clippy/test 全绿（52 测）；bench 同量级（流场 9.38–10.26 ms、单片 0.71 ms、Region 19.3/77.2 ms、稳态 P95 3 tick/p95 305 µs）；零依赖、无 unsafe/HashMap/浮点；PassGrid/Reach、CSR 覆盖层、位图、RegionIndex、A* 三态/确定性、流场 Arc/512 源、队列排序/欠账不丢均通过；长距 100% Unknown 如实。

P1：① R0 v0.2 基线——PATH_EXPANSIONS_PER_TICK=4096（v0.3 2048）、缺 REBUILD_MIN=2048、starts 6 层、缺 512/768；② Unknown 续扩丢节点、重启全搜（astar.rs:283,428；queue.rs:703）；③ 缺 SparseJob，单活跃 Running、同 tick 多片、无抢占（queue.rs:576-655）；④ 默认 300 µs 墙钟决定完成量（queue.rs:608）；⑤ FlowCache::advance 默认 4 片/tick≈2.8 ms 超预算（flow.rs:582）。

P2 重点：队列满回 No、rect 越界钳边、退避 20/40/60 不可达、verify 失败回 No、流场归因误比 BFS（应 6.08 ms）、§7 旧目标、缺 BlockedReason/Stale、wb_api::Layer 仅 3 变体、panic 面、Occupancy 8 B/格、MUST-09-09 未明说、测试/bench 口径。

可合并性 PASS；建议先修 P1-4/5/2 及报告再合，P1-3 另立 v03 任务；已追加 INBOX。
