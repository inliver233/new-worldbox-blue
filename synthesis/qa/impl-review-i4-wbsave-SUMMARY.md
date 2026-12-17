# I4 wb_save 审校摘要（77c7fb7）

结论：**有条件通过**，8.3/10；**P0×0、P1×3、P2×15**。详版 `synthesis/qa/impl-review-i4-wbsave.md`。

复核全绿：fmt/clippy/test（43+9+2=54）；基准复跑与报告一致（1024² 5.47 MiB，写 57.3/读 52.0/校验 13.3/hash 22.3 ms；2048² 239.9/205.3/55.4/90.2 ms；回放 0.0687 ms/tick；迁移 0.100 ms）；零依赖、无 unsafe；段表/子区对齐 R0 §3.4。

P1：① `terrain.rs:339` RLE `pos+len` 溢出 panic；② `decode_18a` 宽高无上限，160 MiB 档可致 32 GiB 分配；③ 缺 `HashCadence`，文档称 StateHash 每 50 tick 且 `compute` 为全图哈希，有违 M-08-2 风险。

主要 P2：`in_world_hash` 标记与 R0/实现不符；仍引 R0 v0.2；段 version 不校验；`PartsHash` 与 main `wb_api`（8×32 B）冲突；21/22 标 Real 实为透传；replay 不验 build_hash、大 tick 可挂起；大图往返无事件；缺 golden；open#1 与零依赖门禁不符。

可合并性 PASS：仅动 wb_save/**＋报告＋Cargo.lock 1 行；临时合并 main 后 54 测全过；合并后需统一 StateHash/PartsHash/Command 到 wb_api 并修 P1。已追加 INBOX 1 条。

---

## 复验（`2ddd284` / `main 1736fc8`）：**通过**，8.9/10；P0×0、P1×0、P2×0 阻塞（余 P3 观察×4）

独立复核 `main`：fmt/clippy 绿；`cargo test -p wb_save --locked` = **53 lib + 10 集成 + 2 doctest = 65 passed**；零第三方依赖、无 unsafe。

- **P1-1 闭合**：`terrain.rs:356-362` 改 `len > CHUNK_CELLS - pos`（无溢出）；`t0_rle_plane_rejects_huge_run_length_without_panic` + fuzz 变异/截断回归通过。
- **P1-2 闭合**：`MAX_TERRAIN_EDGE=4096`/`MAX_TERRAIN_CHUNKS=16384`（=256 MiB=MAX_SECTION_RAW），`WorldMap::new` 前校验 → `DecodeLimit`；单测 + 容器端到端恶意档测试通过。
- **P1-3 闭合**：`HashCadence::{Every(400) 默认, OnSave, OnCommand, OnCheckpoint}` 入 NWRP 头；`state_hash_light`/`parts_hash_light`（7 锚点+64 采样格+32 实体+4 事件尾+≤8 暖层块，`WBL1`）不扫全图；NWRP kind 8 每 50 tick 轻量、kind 2 按 cadence 全图；测试断言默认 400 仅 1 次全图 + 8 次轻量。文档已区分轻量/全图。
- **P2×15 抽查落实**：`wb_api::{StateHash,PartsHash}` 8×32、`SnapshotSource`、`Digest32`、`WorldMap`、`BuildError`、段 version/flags 校验、21/22 PassThrough、`expected_build_hash`/`max_tick_gap`/`End` 末条、100 事件大图往返、金样测试（34,265 B/`world_hash`/`file_hash`）、短旧档 Truncated。

P3 观察（不阻塞）：① NWRP 头插入 `hash_cadence` 5 B 但 `NWRP_VERSION` 仍 1（与旧 77c7fb7 录制不兼容，预发布可接受，建议报告/12 章注明）；② `ReplaySim::state_hash_light` 默认回退全图（TestSim 已覆盖，后续 `wb_sim` 须覆盖）；③ `max_tick_gap` 默认 1,000,000 会拒超稀疏合法录制（可调）；④ `OnCommand` 命令密集时每命令 tick 全图（契约使然非默认）；`HashCadence` 待上移 `wb_core`。

结论：修复真实闭合、无回归/新增风险，**复验通过**（已并入 main `1736fc8`）。详版见 `impl-review-i4-wbsave.md` §「复验（2ddd284 / main 1736fc8）」。
