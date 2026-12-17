# hardening-s-batch-1 日志（docs 仓侧，未 commit；供 steward 回填 HARDENING_BACKLOG.md）

- 任务：`hardening-s-batch-1`（§3.1 可立即并行派发且不与 V0 冲突的低风险条目）
- 日期：2026-12-18
- game 分支：`chore/hardening-s-batch-1`（worktree `E:/新worldbox项目调查/game-worktrees/hardening-s-batch-1`，基线 `main@b0eeaf6`）
- 报告：`game-worktrees/hardening-s-batch-1/docs/HARDENING_S_BATCH1_REPORT.md`
- 约束：只在 worktree 改 game 仓；未改 `workspace/scripts/verify_all.mjs` / `check_layering.mjs`；未改 `Cargo.toml`；零新外部依赖；未 push/merge。

## 条目状态（供回填 HARDENING_BACKLOG.md 状态列）

| HB | 状态 | 证据 / 备注 |
|---|---|---|
| HB-043 | DONE | `crates/wb_save/src/terrain.rs`：`decode_18a` 在 `WorldMap::new` 前检查 `rd.remaining() >= chunk_count × TERRAIN_PLANES × 3`，否则 `Invalid(Truncated)`；新增 `t0_decode_18a_rejects_truncated_payload_before_allocation`（14 B 载荷声明 4096² 直接 `Truncated` + 边界 ±1 B）；既有 `evil2` 非法 plane mode 用例补齐下界后仍断言 `BadRle`。 |
| HB-044 | DONE | 新增 `crates/wb_save/tests/fuzz_style.rs`：`t0_container_fuzz_style_mutations_never_panic` 覆盖容器/TOC/meta/实体段 7/事件段 14/18A/18B/18D/回放/旧档迁移（500 次确定性变异 + 逐长度截断；段载荷/18A 三编码器/旧档/NWRP 均覆盖），全 `Result` 不 panic；debug 6.00 s / release 5.15 s。 |
| HB-014a | COVERED（跳过） | 在飞 `fix-m14-hash-patrol-c`（`c2c985b`，执行时正合入 main）已补 `StampError` Display+Error（`wb_world/src/edit/op.rs` 含单测）与 `LifeAuditError` Error（`wb_sim/src/life/mod.rs`）；避免冲突不重复改。合入后复核即关闭。 |
| HB-063 | COVERED（跳过） | 已在 `main@1f5be7e`（PATROL_E_CI_FIX_REPORT.md P2-E5）完成：`bench_sim.rs` / `bench_narrative.rs` 重命名并同步 docs；clippy 无 filename collision。 |
| HB-033 | COVERED（跳过） | 在飞 `fix-m14-hash-patrol-c`（`c2c985b`）已做 `wb_data::index::mix64 → pub use wb_core::hash::mix64_gamma`、`wb_core::hash` 新增 `GOLDEN_GAMMA`/`mix64_gamma` + 金值单测、generator 改用 `mix64_gamma` 并标注「生成期专用 RNG（非模拟 RNG）」；避免冲突不重复改。 |
| HB-039 | PARTIAL | `.gitignore` 增 `crates/*/results/`（插入顶部避开 `fix-patrol-c-r2` EOF 追加）；`bench_save` 临时文件与 `poli` bench 输出改 `WB_BENCH_OUT` > `CARGO_TARGET_DIR/bench-results` > `<repo>/target/bench-results` 并同步文件头命令；**未删** 73 个已入库 results（docs 大量证据引用，按任务指示留后续专项）。 |
| HB-011 | DONE（不改 check_layering） | 新增 `docs/HOLLOW_EDGES.md` 登记 8 条（7 条 `use-as-underscore` 行加 `// PLACEHOLDER-EDGE(HB-011)`，1 条 `wb_app→wb_core` declared-unused 登记）；`check_layering --path <wt> --json --no-baseline`：P0=0、hollow_edges=8、全部命中；另注明 3 处非空壳冗余 `use as _` 别名。 |

## 门禁

- `cargo fmt --all -- --check`：PASS
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：PASS（0 warning）
- `cargo test --workspace --locked`：PASS（1727 passed / 0 failed / 12 ignored，59 result 行）
- `cargo test -p wb_save --release --locked`：PASS（131 passed / 0 failed / 1 ignored）
- `check_layering.mjs --path <worktree> --json --no-baseline`：P0=0，hollow_edges=8

## 合并提示

- 与 `v0-03-save-roundtrip`（terrain.rs 18D gen_meta / wb_save/src/lib.rs）、`fix-m14-hash-patrol-c` / `fix-patrol-c-r2`（bench_save.rs、.gitignore、wb_headless/wb_net/wb_sim lib.rs）、`content-alignment-fix`（wb_render/wb_sim lib.rs）存在同文件不同 hunk 改动，预计可自动合并；若冲突按本批改动语义（下界检查 / 输出目录 / 注释 / .gitignore 行）保留双方。
