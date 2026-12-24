# 合并报告 · `feat/v0-T7-port-fix`（T7 real driver/scenario 移植到 main T3/T4/T2 并集）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`feat/v0-T7-port-fix` @ `fd5cbda`（`7b695e7` 移植 + `fd5cbda` sync main；15 文件 +3875 −858）
- 合并提交：**`1011ab4`**（`--no-ff`，零冲突）
- 合并后落改：**`153c02d`**（REVIEW-t7port P0-1/P1-1 + T5 口径，+~40 −3，2 文件）
- 前一个 main：`78c41fb`（`impl-t2-audit-port-v1` + T2 note 更新）
- tag：`impl-v0-T7-port-fix-v1` → `153c02d`
- 依据：`tmp/recovery/REVIEW-t7port.md`（7.2/10 修后可合，P0×1/P1×5）

## 1. 合并后落改（153c02d）

- P0-1/P1-1：`crates/wb_headless/src/real_driver.rs` `build_bootstrapped_session` 在有 `content/` 时优先 `SimSession::new_from_bundle_with(&cfg, &bundle, BootstrapConfig::from_session_config(&cfg) + sites/households/adults 覆盖)`（bundle `content_hash/rule_hash`、编年史模板、`WorldCreated`、`FaunaSystem` 注册）；否则回退内置 `SessionBuilder`。
- T5① 口径：`bootstrap_command_rebuilds_session_with_population_and_fauna` 改断言 `population() == humans` 且 `animal_population() > 0`（`population()` 自 T5① 起不含 fauna）。
- P1-1：`crates/wb_headless/tests/real_scenario.rs` `cli_builtin_first_minute_real_driver_passes_all_assertions` 期望 `save_load.mode == "session_driver"`（真段读档主路径，不再 `bootstrap_replay`）。

## 2. 门禁（153c02d）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-t7.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2505 passed / 0 failed / 16 ignored**（89 suites；`tmp/recovery/train-w3-test-t7.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-t7.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-t7.log`） |

wb_headless：lib 97 / cli 33 / longrun 16+2ign / real_scenario 5 / v0_scenarios 15+1ign / session_codec_roundtrip 3 / sim_driver 8 / v0_slice 等全过。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`78c41fb..153c02d HEAD -> main`、`[new tag] impl-v0-T7-port-fix-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `153c02d2dd05794feaa14ac169111597e390d160` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/v0-T7-port-fix` 已移除；分支 `feat/v0-T7-port-fix` 已 `branch -D`（was `fd5cbda`）。

## 5. 遗留（追踪，下一波）

- P1-2：终态/检查点 `world_hash` 仍取 `StateHash@50` 节奏缓存（`real_driver.rs`/`real_scenario.rs`）→ 改 `snapshot_state_hash().world_hash` 现算并重录金值。
- P1-3：`--strict` 未入 `--help`；strict+pending 时 `metrics.status` 仍 `"pass"`。
- P1-4：`v0_slice.ron` `heal@104 radius 6` 被 handler 拒（最小 15）→ 改半径 ≥15 或登记预期拒绝。
- P1-5：births/deaths 事件源校准（W6 R5）；P2×10 见 REVIEW-t7port。
- 本合并未重跑 `wb_headless scenario v0_slice --driver sim`（金值/`--strict` 留下一波）。

## 6. 回滚

- `git -C game revert -m 1 153c02d`（或先 `git revert 153c02d` 只回退手修）；本地锚点 `78c41fb`。
