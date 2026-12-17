# hardening-s-batch-2 日志（docs 仓侧，未 commit；供 steward 回填 HARDENING_BACKLOG.md）

- 任务：`hardening-s-batch-2`（承接 `hardening-s-batch-1` @ `455ef23`、`fix/patrol-c-r2`、`fix/patrol-d-r2`、`fix/patrol-e-r2` 之后剩余 S 级低风险条目）
- 日期：2026-12-18
- game 分支：`chore/hardening-s-batch-2`（worktree `E:/新worldbox项目调查/game-worktrees/hardening-s-batch-2`，基线 `main@b26aa54`）
- 报告：`game-worktrees/hardening-s-batch-2/docs/HARDENING_S_BATCH2_REPORT.md`
- 约束：只在 worktree 改 game 仓；未改 `workspace/scripts/verify_all.mjs` / `check_layering.mjs`、`game/scripts/verify.*`；零新外部依赖；未 push/merge。

## 条目状态（供回填 HARDENING_BACKLOG.md 状态列）

| HB | 状态 | 证据 / 备注 |
|---|---|---|
| HB-045 | DONE | `crates/wb_path/src/types.rs`：`Cell::at` 饱和 `sat_u16` + 新增 `Cell::try_at -> Option`；单测 `cell_at_saturates_and_try_at_rejects_out_of_range`。`crates/wb_world/src/gen/noise.rs`：`bilinear_i16` 对 `l==0`/`l*l` 溢出/`grid.len()<l*l` 返回 0；`gen/tests.rs::t05_bilinear_i16` 增边界断言。 |
| HB-046 | DONE | `crates/wb_world/src/elem/step.rs`：17 处 `let _ = elem.set_cell/set_temp_cx10/set_aux/mark_moved` → `invariant_write`（始终求值；debug `debug_assert!(res.is_ok())`）。`crates/wb_app/src/main.rs`：`create_dir_all`/`remove_file` 失败 `eprintln!` + `AppExit::error()`（`remove_file` 仅忽略 NotFound）。 |
| HB-047 | DONE | `crates/wb_headless/src/report.rs`：删除死代码 `unix_millis_now` 与 `std::time::{SystemTime, UNIX_EPOCH}` 导入；`Parser::expect → expect_byte` 已在 main（`wb_narrative/src/value.rs`）无需改。 |
| HB-003 | DONE | 时间常量改 `wb_core::TimeConsts` 单一真源：`wb_sim/{phase.rs, life/roster.rs, life/mod.rs, life/mood.rs, story/importance.rs, story/mod.rs, session/bootstrap.rs, wx/params.rs}`、`wb_render/lighting.rs`、`wb_save/replay.rs`；`CHUNK*` 已由 `wb_core::grid` 单源（`wb_render`/`wb_world` 重导出）。 |
| HB-012 | DONE | `crates/wb_api/src/lib.rs`：6 条 `pub use module::*` → 显式清单（command 17 / content 15 / ids 24 / power 8 / ui 14 / view 65，脚本核对无遗漏）；`WB_API_VERSION` 数值编码仍待主进程裁决。 |
| HB-016 | DONE | `docs/DEV_STANDARDS.md` §7 改为现行零依赖阶段豁免（库 crate 禁 println/dbg/log；诊断走值对象/错误/`--json`；CLI/宿主边界输出；`--log-level` 规划项）+ 规划口径。 |
| HB-079 | DONE（TESTING.md 除外） | `README.md` 状态/crate 表/CLI/CI/目录更新；`docs/ARCHITECTURE.md` 头状态 + §2 表 13 crate 状态/职责刷新 + §5/§6 标 I0 历史快照；`wb_narrative`/`wb_headless`/`wb_render`/`wb_app` Cargo description 更新。`docs/TESTING.md` 留 `fix/patrol-e-r2`（v1.3）合入，避免冲突。 |
| HB-060 | DONE（wb_headless 部分） | 新增 `crates/wb_headless/tests/common/mod.rs::tmp_dir(ns,name)`；`tests/sim_driver.rs`（4 处）与 `tests/v0_scenarios.rs`（8 处）去重。`wb_data/tests` `data_dir` 去重由 e-r2 分支覆盖（未合 main），不重复。 |
| HB-039 | SKIP（batch-1 PARTIAL） | `hardening-s-batch-1 @ 455ef23` 已做 `.gitignore crates/*/results/` + bench 输出路径；未删 76 个已入库 results（证据引用 + 与 batch-1 冲突风险），建议 batch-1 合入后专项 `git rm --cached` 并同步引用报告。 |
| HB-058 | PARTIAL（已覆盖大部分） | `gen_golden.rs` 已钉 3 组 `content_hash`（512/1024/2048）；真实续跑测试已存在（`session_root::save_restore_continue_matches_continuous_run`、`sim_driver::real_driver_session_can_be_saved_and_restored`）；CI windows+ubuntu 矩阵未加（`ci.yml` 在飞 e-r2 改过）。 |
| HB-028/033/055/063/043/044/014a | COVERED | c-r2 已合 main / batch-1 分支含 033/063/043/044/014a；allow 46/46 有 reason；overflow-checks wb_mod/wb_net 已在 main。 |
| HB-069 | COVERED | `[workspace.dependencies]` 已集中（serde/ron/bevy），成员已 `workspace = true`。 |
| HB-040 | SKIP | 许可证待主进程裁决。 |
| HB-038 | SKIP（记录） | TODO/FIXME/HACK 70（TODO(merge) 24、TODO(v0.3) 39、其他 7），无新增；清理需主进程裁决。 |
| HB-036/037/023/019/021/022 | SKIP | 非低风险 S 或需跨 crate 改名/裁决，留后续专项。 |

## 扫描证据（未改代码）

- allow：crates/*/src 共 46 处 `#[allow]`，全部带 `reason =` 或前置 `// reason:`。
- 生产 println：库 crate 业务路径 0；仅 `wb_headless/gen_progress.rs`（CLI 输出模块）、各 `*/bench.rs`/`seedshare_bench.rs`（基准入口）、`wb_app/src/main.rs`、`wb_headless/{cli.rs,bin/*}`（CLI 边界）；建议 GR-21 白名单补 `wb_headless/gen_progress.rs` 与 `*/bench.rs`（属门禁脚本 owner，本批未动）。
- 测试卫生：无裸 `#[ignore]`；无 `assert!(true)`/空断言。
- 硬编码文案：`wb_app/src` 仅窗口标题 1 处中文面字面量（`main.rs:85`）。
- `cargo doc -D warnings`：main 仍 65 处既有断链（e-r2 @ `1f7891b` 已修未合）；本批未新增。

## 门禁

- `cargo fmt --all -- --check`：PASS
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`：PASS（0 warning）
- `cargo test --workspace --locked --offline --no-fail-fast`：PASS（**60 suites / 1,796 passed / 0 failed / 14 ignored**；日志 `/e/rust/hsb2-test.log`）
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --offline`：FAIL（既有 65 断链，待 e-r2 合入；本批未新增）

## docs 仓待改清单（HB-072/074/080；本子进程只读不改，供后续 docs 任务）

- HB-072：`synthesis/blueprint/CONTRACTS-R0.md` 头「19→20 专题」；`SHARED_CONTEXT.md` 日期/M-12/M-13/§4/§5；`GAME_DEV_REQUIREMENTS.md` 权威版本 v0.3.2/§8；`PERF_BUDGET.md` 头三层分工与 GATE-09/10/11 措辞。
- HB-074：`workspace/state/directives.csv` 21 行补 `implementation` 列 + 状态 CSV 结构校验（D20–D40 5 列 → 6 列）。
- HB-080：`workspace/state/queue.md` 旧队列段（Wave-1/队列 A/B/第三/第四段）折叠到 `queue-archive.md`。
- HB-039 后续：删除 `crates/*/results/*` 已入库文件前，先更新 `docs/I6_WORLDGEN_REPORT.md`/`docs/benchmarks`/`scripts` 中对 `results/gen_*.txt` 等路径的引用（本批未删）。

## 合并提示

- 与 `hardening-s-batch-1`（`.gitignore`/`bench_save.rs`/`wb_save/terrain.rs`/`wb_world/gen/bench.rs`/`fuzz_style.rs`）、`fix/patrol-d-r2`（`wb_sim/session/*`、`wb_narrative/value.rs`、`wb_headless/scenario_file.rs`、`wb_sim/ai/*`、`wb_world/elem/layer.rs`、`wb_world/eco.rs`）、`fix/patrol-e-r2`（`docs/TESTING.md`、`scripts/verify.*`、`ci.yml`、`wb_data/tests/common`、rustdoc 断链）均无同文件同 hunk 冲突；本批未触碰 `verify_all.mjs`/`check_layering.mjs`/`game/scripts/verify.*`。

- game 提交：`f8c8c7d`（`chore/hardening-s-batch-2`，基于 `b26aa54`；未 push/未 merge）。
