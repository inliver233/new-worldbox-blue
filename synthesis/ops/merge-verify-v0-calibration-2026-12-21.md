# 合并报告 · `fix/verify-v0-calibration`（verify_v0 阶段 E/F/G 校准）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`fix/verify-v0-calibration` @ `c643064`（基于 `9dc0e00`；1 提交 4 文件 +861/−144）
- 合并提交：**`d2f0531`**（`--no-ff`，零冲突）
- 前一个 main：`db43093`（`impl-v0-integ-t34-r2-v1`）
- tag：`impl-verify-v0-calibration-v1` → `d2f0531`
- 依据：`tmp/recovery/VERIFY-v0-calib.md`（无独立 impl-review；报告自测 `node --test scripts/verify_v0.test.mjs` 38/38 pass、未改 `LIMITS` 阈值、未改业务代码）

## 1. 内容（仅脚本/测试/README/Agent Note；未改业务代码与门槛阈值）

- 阶段 E：`--screenshot-script`/`--shot-set` 能力探测与拒绝自适应（`parseFlagChoices`/`parseChoiceError`/`resolveCapturePlan`），规范基线 `tests/screenshots/v0/` 缺失时 E 三项 PENDING 不伪造 PASS/FAIL。
- 阶段 F：`wb_app --soak` 缺失时按裁决接受 `wb_headless longrun --driver auto --size 512 --ticks 2000` 作替代证据（`SOAK_SUBSTITUTE` 注明 `[替代口径]`，阈值不变）。
- 阶段 G：`thresholds.json` 缺失或 `feat/i6-perf-regress` 未合入 → PENDING；合入后按 `outcomes` 判 `perf_regress`。
- `scripts/verify_v0.test.mjs` 29 → 38 条；`scripts/verify_v0.README.md` §11；Agent Note。

## 2. 门禁（d2f0531）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2349 passed / 0 failed / 15 ignored**（83 suites；日志 `tmp/recovery/train-w2-test-v0calib.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| 脚本 | `node --test scripts/verify_v0.test.mjs` | **38/38 pass**；`node scripts/verify_v0.mjs --help` exit 0 |

## 3. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`：`db43093..d2f0531 HEAD -> main`、`[new tag] impl-verify-v0-calibration-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `d2f053144b06f0e5b02d552aed93ed4a56a96116` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/verify-v0-calib` 已移除；分支 `fix/verify-v0-calibration` 已 `branch -d`（was `c643064`）。

## 5. 说明 / 遗留

- 报告遗留：规范基线 `tests/screenshots/v0/` 入仓前 E 仍 PENDING（`feat/shots-baseline-v0` / app 栈合入后自动按 `v0` 脚本采集）；`F.longrun` 真实 p99 尖峰（59.4 ms > 4 ms）导致 FAIL（需 T9 修尖峰；本校准不放宽）；`G.perf_regress` 在 `feat/i6-perf-regress-port` 合入后按 `outcomes` 如实判 FAIL（旧基线+共享机负载，见下一合入报告）。

## 6. 回滚

- `git -C game revert -m 1 d2f0531`；本地锚点 `db43093`。
