# 合并报告 · `fix/verify-v0-fix`（verify_v0 假 FAIL/过时判据修复 + scenario_runner file_exists detail）

- 日期：2026-12-21（train-driver-wave4 续 / Wave-5 首合）
- 分支：`fix/verify-v0-fix` @ `e7391ce8e531964f79b9827359febadfd5d4a774`（基于 `790bd4c`，5 commits：`5c91a42` headless file_exists detail + help/list 措辞 → `89fc421` verify_v0 探测/legacy/perf_regress 文件判据 → `cba1fe3` 测试+README §12 → `72ff562` C.save_resume_hash 场景内 DA-06 → `e7391ce` agent note；8 文件 +571 −71）
- 合并提交：**`b1728a588b114a90391151bf33d33b5136ff6a3b`**（`--no-ff`，零冲突；`git merge-tree` 树 `f8533583`）
- 前一个 main：`1f0f62d`（`impl-i3-m5-custody-r2-v1`）
- tag：`impl-verify-v0-fix-v1` → `b1728a5`
- 依据：`tmp/recovery/VERIFY-v0-fix.md`、`tmp/recovery/VERIFY-rerun-6ce60fb.md`

## 1. 内容

1. **C.dual_run 假 FAIL**（`crates/wb_headless/src/scenario_runner.rs`）：`AssertionKind::FileExists` detail 改场景声明 `path` + `relative to --out|absolute`，不再嵌解析后的绝对 out 目录；新测试 `cli_file_exists_detail_is_independent_of_out_dir`（两次 run `events.jsonl` 逐字节相等）。
2. **B/G 假 PENDING**（`crates/wb_headless/src/cli.rs` + `scripts/verify_v0.mjs`）：`USAGE`/`list` 恢复 `built-in scenario files: v0_slice, first-minute` 与 `scenario_runner/real_scenario` 措辞；`detectCapabilities` 合并 `--help`+`list`；`detectLegacyRunner` 现实证据优先（`real_driver_evidence`）；`evaluateInScenarioSaveResume` 接受场景内 DA-06 save_load_roundtrip 证据（`C.save_resume_hash` PASS）。
3. **G.perf_regress 文件判据**：删 `PERF_REGRESS_BRANCH`/`git merge-base` 判定；改 `probePerfRegressHarness`（`crates/wb_headless/tests/perf_regression.rs` + `docs/benchmarks/thresholds.json` + `perf_regress.json` 报告候选路径）；缺报告 → PENDING，有报告 → 如实 PASS/FAIL。
4. `scripts/verify_v0.test.mjs` 38 → 42 条；README §12；Agent Note `docs/agent-notes/implemented/process/2026-12-21-verify-v0-false-fail-fixes.md`。

## 2. 门禁（b1728a5）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w4-clippy-vvf.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2627 passed / 0 failed / 17 ignored**（96 suites；`train-w4-test-vvf.log`；1f0f62d 2625 → +2 新测试） |
| G4 | `node --test scripts/verify_v0.test.mjs` / `--self-test` | **42 tests / 42 pass / 0 fail**（`train-w4-vvf-node.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w4-deps-vvf.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w4-unsafe-vvf.log`） |

作者侧实测（`--skip-cargo`、debug、`--soak-ticks 1`）：PASS 13 / FAIL 1（`G.budget` 真数值 P99 120ms>8ms）/ PENDING 3 / SKIP 3；`WB_PERF_REGRESS_REPORT` 指向旧报告时 `G.perf_regress=FAIL`（2 项 regression）。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`1f0f62d..b1728a5 HEAD -> main`、`[new tag] impl-verify-v0-fix-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `b1728a588b114a90391151bf33d33b5136ff6a3b` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/verify-v0-fix` 已 `remove --force`（干净）；分支 `fix/verify-v0-fix` 已 `branch -d`（was `e7391ce`）。

## 5. 遗留（待裁决 / 下一波）

- `G.budget` 真实 P99 120ms > 8ms（debug/非稳态口径，`peak_mib=null`）——口径或真实性能问题，未放宽阈值。
- `G.perf_regress` 2 项 regression 真实性（`wb_sim_command_sort_10k_ms` 1.25×、`wb_headless_cli_toy10k_wall_ms` 2.18×）待另派裁决；本轮未跑 release harness。
- `E.capture_compare`（待 `shots-rebaseline`）、`F.app_soak`（`fix/soak-perf-fix` 在研）。

## 6. 回滚

- `git -C game revert -m 1 b1728a5`；本地锚点 `1f0f62d`。
