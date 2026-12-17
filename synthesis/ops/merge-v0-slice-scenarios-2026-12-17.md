# 合并报告：feat/v0-slice-scenarios → main（2026-12-17）

- 指令来源：主进程 SendMessage（`v0-slice-scenarios` @ `6016367`；场景 `v0_slice.ron`（1024²/3271/240t/19 断言）、`first-minute.ron`（512²/120t/13 断言）；`AssertionKind` 13 种；新增 `scenario_runner.rs`、`wb_scenario_check` bin、`scenarios/README.md`、报告；干跑 v0_slice 10 pass/0 fail/9 pending、first-minute 9/0/4；12 测试；`wb_headless` 93 全过；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `6e43b77e17fc5d6914db6c796af4aa299aa7b089`（`6e43b77`，merge feat/m1-gen-spinup-preview） |
| 分支 commit（feat/v0-slice-scenarios） | `6016367`（`feat(headless): V0 slice scenario files (v0_slice, first-minute) + assertion runner + tests + report`） |
| 合并提交（merge commit，--no-ff） | `3d59423e46b6879af6e0b86d5f95b368a6aa0ab6`（`3d59423`） |
| 合并后本地 main | `3d59423e46b6879af6e0b86d5f95b368a6aa0ab6`（`3d59423`） |
| 远端 main（`git ls-remote` 核对） | `3d59423e46b6879af6e0b86d5f95b368a6aa0ab6` ✓ 一致 |
| tag | `impl-v0-slice-scenarios-v1` → `3d59423`（轻量 tag，已推送） |

合并提交信息：`merge(v0): V0 slice scenario files (v0_slice, first-minute) + AssertionKind/assertion runner + wb_scenario_check bin + tests (feat/v0-slice-scenarios)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/v0-slice-scenarios` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `6016367`（基线 `f888a23`） |
| 审校/批准 | 主进程 SendMessage 明确可合并；分支报告 `docs/V0_SLICE_SCENARIOS_REPORT.md`。 |
| 预览冲突 | `git merge-tree --write-tree main(6e43b77) feat/v0-slice-scenarios` exit 0 零冲突（`wb_headless/src/lib.rs`、`scenario_file.rs` 自动并集） |

- `git merge --no-ff feat/v0-slice-scenarios`：**ort 自动合并成功，零冲突**。
- 变更统计：10 files / +3869 −14：`wb_headless/{scenarios/{README.md,v0_slice.ron,first-minute.ron}}`、`src/bin/wb_scenario_check.rs`、`src/lib.rs`（+10）、`src/runner.rs`（+120）、`src/scenario_file.rs`（+715）、`src/scenario_runner.rs`（1204）、`tests/v0_scenarios.rs`（1107）、`docs/V0_SLICE_SCENARIOS_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 7.37s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：54 个测试二进制合计 **1664 passed / 0 failed / 10 ignored** |

- 较合并前（1652 passed / 10 ignored）新增 12 passed +2 测试二进制（= 指令「12 测试」），无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`6e43b77..3d59423  HEAD -> main`、`* [new tag]  impl-v0-slice-scenarios-v1 -> impl-v0-slice-scenarios-v1`、`[push-game] 3d59423 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `3d59423e46b6879af6e0b86d5f95b368a6aa0ab6` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/v0-slice-scenarios` ✓；`git branch -d feat/v0-slice-scenarios` ✓（was 6016367）；`git worktree prune` ✓。

## 6. open（记账）

- 干跑 v0_slice 10 pass/0 fail/9 pending、first-minute 9 pass/0 fail/4 pending（pending 断言待后续系统接入，报告已记）。
- 后续 `v0-14-input-script`、`i6-realdriver` 等改 `wb_headless` 时与 `scenario_file.rs`/`runner.rs`/`lib.rs` 按并集保留。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 3d59423e46b6879af6e0b86d5f95b368a6aa0ab6`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 6e43b77e17fc5d6914db6c796af4aa299aa7b089`。
