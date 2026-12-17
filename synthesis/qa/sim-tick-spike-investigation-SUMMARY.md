# `sim-tick-spike-investigate` 摘要（V0-18 soak tick 尖峰定位与最小优化）

**结论**：V0-18 实测 512²/2000t p99 44.15 ms 的尖峰 **100% 来自生产 `SimSession::step()` 每 50 tick 的 StateHash（`refresh_cadence → compute_state_hash → terrain_digest`）全图重算**（512² 34–38 ms / 1024² 138 ms，逐格 12 次 blake3 小 update）；**不是**基准/soak 额外开销（`longrun` 不每 tick hash，progress metrics/eprintln 在样本计时之外，仅终态 hash 一次）。2000 tick 中恰 40 个 >2 ms tick 全在 `k≡49 (mod 50)`，正常 tick p50 0.015–0.018 ms；实体 300 tick 已全灭而尖峰持续 → 与实体/AI 无关。该行为违反 R0 M-08-2（`C-02/SYS-0086`/`C-03/TYPE-17`：StateHash@50 应轻量增量、禁每 50 tick 全图）。详版 `synthesis/qa/sim-tick-spike-investigation.md`。

**最小优化（已落本地分支 `perf/sim-tick-spike` @ `f9b6eb1`，基于 `3debb34`，未 push/merge）**：`host.rs` 新增按逐块 `revision` 精确失效的 `TerrainDigestCache`（`C-01/INV-05` 保证热层写必 bump revision；`clear_dirty/wake` 不改），摘要字节与金值逐位不变（512² hash `0x6094ad35a6b073aa`、1024² `0x788e900a3121604e` 前后一致）；新增 cache hit/invalidation 测试；`session_root` 22 tests、fmt、`clippy -p wb_sim -D warnings` 全过。diff 2 文件 +74/−1。

**前后对比（release，3 次中位，`longrun --seed 3271 --ticks 2000 --driver auto`）**

| 尺寸 | 项 | 基线 3debb34 | 优化 f9b6eb1 |
|---|---|---|---|
| 512² | p50 / p95 / p99 / max (ms) | 0.0178 / 0.0399 / **58.36** / 100.33 | 0.0152 / 0.0342 / **0.937** / 18.58 |
| 512² | >2ms ticks / wall / verdict | 40 / 2468 ms / FAIL exit 2 | 4（共享机噪声）/ 143 ms / **PASS exit 0** |
| 1024² | p50 / p95 / p99 / max (ms) | 0.0188 / 0.0366 / **230.21** / 348.39 | 0.0176 / 0.0441 / **0.946** / 11.45 |
| 1024² | >2ms ticks / wall / verdict | 40 / 9557 ms / FAIL exit 2 | 3（噪声）/ 110 ms / **PASS exit 0** |

单轮另测：基线 p99 44.6–105 ms（512）/ 205–242 ms（1024）；`soak.mjs --quick --driver auto` 基线 FAIL（p99 47.5 ms）→ 优化 PASS（p99 0.96 ms / max 2.28 ms）。

**Top 来源**：① P0 每 50 tick 全图 `terrain_digest`（尖峰成本 ~97%，34.1/137.6 ms 中位；违反 M-08-2，阻塞 V0-18/V0-P15）；② P1 `MacroLife::state_hash`（20,000 群体串行 FNV ≈0.87–0.99 ms，占优化后哈希 tick ~95%，超 STG-8 0.10/0.15 ms 约 6×，但低于 TIER P95/P99 门禁，不阻塞；且 512² TIER-01 为 5,000 统计单位而实现恒 20,000）；③ P2 启动期双 gen（外层 `prepare_gen` + `SimSession::new` 内部生成）与 init 冷 hash（37.9/139 ms，不进 `step_ms`/`gen.ms`）；④ P3 忙机调度噪声（残余 2–5 个超预算 tick 在 trace 中为 `sched` 段 6–9 ms 而系统仅 0.01 ms，无规律）；⑤ 排除：dirty 扫描 0.4 µs、系统步进 ~15 µs、周期系统、GC/Vec 重分配、soak 开销。

**是否重裁预算**：**否**（`C-04/TIER-01/02`、`GATE-09` 数值合理，修复后 p99≈0.94 ms 余量 >2×）。仅建议 R0 v0.4 候选口径（非改数字）：`V04-CAND-H1` StateHash@50 必须增量/缓存、禁全图重扫 + STG-8 验收；`V04-CAND-H2` soak 门禁按 GATE-09 3 次取中位/空闲机复测；`V04-CAND-H3` 全图 `world_hash`（400 tick/存档/检查点）不计入单步 GATE-09 P99。

**残余风险（P1 后续）**：缓存仅在地形未变时生效；神力/脚本写地形（bump revision）后下一次 50 tick 仍冷算 34/138 ms → 需把全图地形摘要移出 50 tick 节奏或改增量/分块（会改哈希值需升版重录金值）；`MacroLife` state hash 需按 STG-8 优化；`longrun` 双 gen 应去重并单列 `init_ms`。数据/追踪在 `E:/rust/spike-out/`；优化 worktree `game-worktrees/sim-tick-spike-investigate`（分支 `perf/sim-tick-spike`）保留供主进程审阅合并（合 main 时需在 `from_bootstrapped` 补 `terrain_cache` 初始化）；临时基线 worktree/target 已清理。
