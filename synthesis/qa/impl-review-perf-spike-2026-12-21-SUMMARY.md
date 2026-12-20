# perf-spike 审校摘要（`review-fixes-a`，2026-12-21）

**结论：可合（Pass），8.6/10，P0×0 / P1×0 / P2×5。** 被审 tip：`fix/perf-spike @ b8005e5`。**注意 tip 在审校期间演进**：开工时 `bbc5347` → `2b9dbc0` → `920df95/e05830e` → `37ce2eb`（合 main@`01bda43`）→ `3152c16` → `843de17`（合 main）→ `a287336` → `0ea1362` → `b8005e5`；本摘要针对最终 tip `b8005e5`，并记录中间 tip 两处已被作者自行修复的问题（见「审校期间发现并已闭环」）。对 main@`ecfd0ba` `merge-tree` **0 冲突**（tree `4aaf460`）；`git diff --stat main b8005e5` 仅 4 文件：`crates/wb_core/src/blake3.rs`（+165）、`crates/wb_sim/src/session/host.rs`（+548/−）、`crates/wb_sim/src/ai/life.rs`（+51/−）、`docs/agent-notes/.../2026-12-21-longrun-p99-state-hash-light-cadence.md`。详版 `synthesis/qa/impl-review-perf-spike-2026-12-21.md`；参考 `tmp/recovery/PERF-spike.md`。

**实测**（临时 worktree `wt-BM3` = main@`ecfd0ba` × `b8005e5`，独立 target）：`wb_core --lib blake3` 13 passed/1 ignored（含新 `incremental_leaf_merkle_matches_streaming_hash`）；`wb_sim --lib terrain_cache_tests` 3 passed（`incremental_terrain_digest_matches_full_recompute`、`session_terrain_cache_matches_reference_after_steps`、`cadence_light_state_hash_at_50_and_full_wbh2_at_400`）；`wb_sim --lib ai::life` 13 passed（含 `t0_life_macro_state_hash_cache_matches_recompute_after_every_step`）；`wb_sim --test session_root` 47 passed；`wb_sim --test save_v0_roundtrip` 12 passed；`wb_headless --test session_codec_roundtrip` 3 passed。全部 0 failed。未改 `PERF_BUDGET`/`thresholds.json`/预算常量。

**修复内容核实（PASS）**：
- **增量地形摘要**（`wb_core::blake3` 新增 `ChainingValue`/`leaf_chaining_value`/`parent_chaining_value`/`hash_from_leaves`/`hash_from_block_cvs`；`host.rs::TerrainDigestCache` 分段树）：字节流 `WB-SIM-TERRAIN-v1‖w‖h‖逐格16B`（行主序）按 1024 B 叶切分，满叶存 CV 于 2 的幂分段树（非 2 的幂叶数按二进制分解取块 CV），末块存字节（1..=1024）；只重算 revision 变化块覆盖的叶，脏位图/脏叶表/逐层缓冲复用。`fill_terrain_stream` 的局部下标 `(y&31)<<5 | (x&31)` 与 `ChunkHot` 布局一致，按块行连续段读；热层无 `hot_mut`、所有写经 `Chunk::touch` bump revision（`clear_dirty`/`wake` 不改数据不 bump），缓存不会陈旧。`terrain_digest` 参照实现保留 `#[cfg(test)]`，测试对 64×64/96×64/128×128 的初建、命中、跨块边界写入、`write_cell`（负 elev/temp）、同尺寸重建、尺寸变化与 120 tick 真实会话逐一比对通过。
- **`@50` 轻量 / `@400` 全量**：`refresh_cadence` 在 `tick%400==0` 走 `compute_state_hash`（WBH2 `compose_world_hash`+parts，同时刷新 `last_state_hash`/`last_world_hash`）；其余 `tick%50==0` 走 `compute_light_state_hash`（域标签 `WB-SIM-STATE-v1`，增量地形 + 仅 `PartsHash` 有槽位的 7 个系统指纹，不调 `canon_world_hash`、不覆盖 `last_world_hash`）。与 `wb_api::GameSession` 契约（`state_hash` 轻量 @50、`world_hash` 全图 @400、检查点处相等）一致；`cadence_light_state_hash_at_50_and_full_wbh2_at_400` 断言 450 tick 内每个 @400 与 `snapshot_state_hash`/`world_hash` 相等、每个 @50 轻量不等且 `parts.terrain` 与全量参照一致。
- **`MacroLife::state_hash` 缓存**：`cached_hash` 在 `new()`/`Dec::dec()`/`step()` 末尾重算，`state_hash()` O(1)，`compute_state_hash()` 保留参照；`groups` 私有，唯一 `&mut self` 方法是 `step`。
- **性能证据**（来自 `tmp/recovery/perf-512-fix{1,2,3}.stdout.json`、`perf-1024-fix{1,2}.stdout.json`，未在本次重跑 longrun）：512² p99 33.01 ms（FAIL）→ 1.07–1.32 ms（PASS，max 2.1–2.76）；1024² p99 137.11 ms（FAIL）→ 1.13–1.29 ms（PASS）；同基线前后 `final_state_hash` 逐字节一致（512² `0x316dfc120085e488`、1024² `0x9701315f5e314059`）。

**审校期间发现并已被作者在后续 tip 修复的问题（记录以免回归）**：
- `37ce2eb` 不编译：`impl Dec for MacroLife` 漏初始化新增字段 `cached_hash`（E0063）→ `3152c16` 补 `cached_hash=0; compute_state_hash()`。
- `3152c16` 的轻量摘要把无 `PartsHash` 槽位的 `powers` 指纹与 `self.revision` 折入，导致 `save_v0_roundtrip::save_load_continue_matches_continuous_run_with_commands` 失败（T2 恢复以空载荷重建 `PowerSystem`、revision 不还原）→ `a287336` 改为只折入 7 个有槽位系统并去掉 revision，最终 tip 该测试 12/12 通过。

**P2（5）**：
1. **`MacroLife::step` 的 `n == 0` 早退不更新缓存**（`ai/life.rs`）：`if n == 0 { self.ticks += 1; return st; }` 之后才 `cached_hash = compute_state_hash()`，故空群体实例 step 后 `state_hash() != compute_state_hash()`（陈旧）。生产默认 `MACRO_GROUPS=20_000` 不触发，但 `Dec` 可解出 0 组；一行修复：早退前重算或把赋值移到 `return` 前。
2. **轻量摘要 rustdoc 陈旧**（`host.rs:1504` 注释仍写「`weather`/`ai`/`econ`/`life`/`poli`/`powers`/`story` 的 `state_hash`」），实现已不含 `powers`；笔记正文已正确，仅注释需同步。
3. **`@50` `state_hash().world_hash` 语义变更**：非 @400 时不再是 WBH2 前缀而是 `WB-SIM-STATE-v1` 轻量摘要，且不含 `powers` 指纹与 `revision`——仅在 powers 状态变化（冷却/天气体/事实）而未改地形/其它子系统时 @50 摘要不变；依赖「任意 tick `state_hash().world_hash == world_hash()`」的消费方须改 `@400`/`snapshot_state_hash()`/`compute_world_hash()`（笔记 Consequences 已披露）。
4. **`wb_core::blake3` 新公开函数用 `assert!`**（`hash_from_leaves`/`hash_from_block_cvs` 对 `last_chunk` 长度、`blocks.len()>54` panic，`# Panics` 已文档化）；内部调用输入恒合法，但作为公开 API 属 panic 面，可改 `debug_assert!` + 文档前置条件或返回 `Option`。
5. **文档数字小不一致 + 审校未复跑 longrun**：`PERF-spike.md`/笔记里基线 `final_state_hash` 表列 `0x316dfc…`（f67303a 构建），Consequences 又写「T2 前 `0xb4285aff6a065236`」（9dc0e00 基线）；建议注明对应基线 commit。本次未重跑 `wb_headless longrun`（时间原因，沿用 recovery JSON；其中 fix1–3 同 hash 可复现）。

**合并前必改项**：无。建议合并时顺手修 P2-1（空群体缓存）与 P2-2（rustdoc）。
