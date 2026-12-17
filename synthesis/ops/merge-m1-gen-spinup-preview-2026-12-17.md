# 合并报告：feat/m1-gen-spinup-preview → main（2026-12-17）

- 指令来源：主进程 SendMessage（`m1-gen-spinup-preview` @ `d65dca8`；`wb_world::gen::progress`：GenerationJob/GenStep/JobOptions/StepReport/ChunkOutcome/StageSnapshot/PreviewFrame/preview_frame/capture_snapshot、64 色盘 P01–P64、`GenError::Cancelled`；`wb_headless gen-progress` + `bench --spinup`；512² 阶段耗时约 230ms；分步与一次性逐字节一致；新增 22 测试全过；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `8b3d26e963975bae7a643ee9f55a888c417e3a07`（`8b3d26e`，merge feat/i5-atlas） |
| 分支 commit（feat/m1-gen-spinup-preview） | `d65dca8`（`feat(gen): incremental worldgen job with progress, stage snapshots, cancellable preview image + headless gen-progress + tests/benches`） |
| 合并提交（merge commit，--no-ff） | `6e43b77e17fc5d6914db6c796af4aa299aa7b089`（`6e43b77`） |
| 合并后本地 main | `6e43b77e17fc5d6914db6c796af4aa299aa7b089`（`6e43b77`） |
| 远端 main（`git ls-remote` 核对） | `6e43b77e17fc5d6914db6c796af4aa299aa7b089` ✓ 一致 |
| tag | `impl-m1-gen-spinup-preview-v1` → `6e43b77`（轻量 tag，已推送） |

合并提交信息：`merge(gen): incremental worldgen job with progress, stage snapshots, cancellable preview image + headless gen-progress + tests/benches (feat/m1-gen-spinup-preview)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/m1-gen-spinup-preview` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `d65dca8`（基线 `6164961`） |
| 审校/批准 | 主进程 SendMessage 明确可合并（「队列中已明确可合的」）；分支报告 `docs/M1_GEN_SPINUP_PREVIEW_REPORT.md`（22 新增测试）。 |
| 预览冲突 | `git merge-tree --write-tree main(8b3d26e) feat/m1-gen-spinup-preview` exit 0 零冲突（`wb_headless/src/cli.rs`、`wb_world/src/gen/mod.rs`、`wb_world/src/lib.rs` 自动并集） |

- `git merge --no-ff feat/m1-gen-spinup-preview`：**ort 自动合并成功，零冲突**。
- 变更统计：14 files / +4587 −5：`wb_world/src/gen/progress.rs`（1115）、`gen/progress_tests.rs`（701）、`gen/bench.rs`（`--spinup`）、`gen/mod.rs`（`pub mod progress;` + 再导出 + `GenError::Cancelled`）、`wb_world/src/lib.rs`（根级再导出 8 新类型）、`wb_headless/src/gen_progress.rs`（780）+ `cli.rs`/`lib.rs`（`gen-progress` 子命令）、`wb_world/results/gen_spinup_run1..3.txt`、`gen_progress_512/1024.json`、`docs/M1_GEN_SPINUP_PREVIEW_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 44.85s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：52 个测试二进制合计 **1652 passed / 0 failed / 10 ignored** |

- 较合并前（1629 passed / 10 ignored）新增 23 passed；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`8b3d26e..6e43b77  HEAD -> main`、`* [new tag]  impl-m1-gen-spinup-preview-v1 -> impl-m1-gen-spinup-preview-v1`、`[push-game] 6e43b77 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `6e43b77e17fc5d6914db6c796af4aa299aa7b089` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/m1-gen-spinup-preview` ✓；`git branch -d feat/m1-gen-spinup-preview` ✓（was d65dca8）；`git worktree prune` ✓。

## 6. open（记账）

- 阶段原子最大约 50 ms@512²（报告 open）；`Instant` 仅在 `gen::progress`/`gen/bench.rs`（不进规则与哈希路径）；`gen-progress` 子命令与后续 `v0-slice-scenarios`/`i6-realdriver` 的 `wb_headless` 改动按并集处理。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 6e43b77e17fc5d6914db6c796af4aa299aa7b089`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 8b3d26e963975bae7a643ee9f55a888c417e3a07`。
