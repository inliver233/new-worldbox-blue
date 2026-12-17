# 合并报告：feat/i6-story → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-story` 修复完成：commit `284e506`，分支 `feat/i6-story`，已 merge main `5e37b6e`，lib.rs 自动并集无手工冲突；P1 3/3 闭合：晋升 70 默认 Permanent、`append_event` 提交期 `cause.tick≤tick` 拒绝且无副作用、`WorldEvent→WorldCreation`；P2 修 4 项、9 项入 open；story 60 测 +1 ignored；排在已入队分支之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6`（`a74f142`，merge feat/i3-wbai） |
| 分支 commit（feat/i6-story） | `284e506`（`fix(I6): wb_story P1 (importance default Permanent, cause.tick check, WorldEvent->WorldCreation) + merge main`） |
| 合并提交（merge commit，--no-ff） | `4d45329d744296321b85c14fdae188c907177306`（`4d45329`） |
| 合并后本地 main | `4d45329d744296321b85c14fdae188c907177306`（`4d45329`） |
| 远端 main（`git ls-remote` 核对） | `4d45329d744296321b85c14fdae188c907177306` ✓ 一致 |
| tag | `impl-i6-story-v1` → `4d45329`（轻量 tag，已推送） |

合并提交信息：`merge(I6): wb_sim::story HistoryEvent log, chronicle tiers/trim, observer projection, importance, StoryPattern sifting + review fixes (feat/i6-story)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支 | ✓（工作区仅 stray `Cargo.toml` 改动，未纳入提交） |
| `game-worktrees/i6-story` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `284e506`（含 main `5e37b6e`、`3436acc`） |
| 审校结论 | `impl-review-i6-story.md`（P1 3/3 闭合、P2 修 4 项/9 项入 open；由主进程 SendMessage 确认，修复提交 `284e506`） |
| 预览冲突 | `git merge-tree --write-tree main feat/i6-story` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i6-story`：**ort 自动合并成功，零冲突**；`crates/wb_sim/src/lib.rs` 自动并集（`pub mod story;` + `pub use story::{StoryConfig, StoryState, StoryTickStats, tick_story};` 追加，`ai/econ/life` 等全部保留）。
- 合并后 `wb_sim/src/lib.rs` 模块：`ai; budget; command; econ; freq; life; phase; schedule; story; timewheel;`（10 个模块全部在位）。
- 变更统计：14 files / +12641（`crates/wb_sim/src/story/{mod,event,chronicle,observer,importance,causal,sift,bench,tests}.rs`、`wb_sim/src/lib.rs` +2、`results/story_run1..3.txt`、`docs/I6_STORY_REPORT.md`）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 8.41s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：44 个测试二进制合计 **1108 passed / 0 failed / 4 ignored** |

- `wb_sim` lib：**284 passed / 2 ignored**（合并前为 224 passed / 1 ignored），新增 **+60 passed / +1 ignored**（story 60 测 + bench `#[ignore]`），与指令一致；`pipeline_smoke` 1 passed。
- 较合并前（1048 passed / 3 ignored）合计 +60 passed +1 ignored；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`a74f142..4d45329  HEAD -> main`、`* [new tag]  impl-i6-story-v1 -> impl-i6-story-v1`、`[push-game] 4d45329 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `4d45329d744296321b85c14fdae188c907177306` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/i6-story` ✓；`git branch -d feat/i6-story` ✓（was 284e506）；`git worktree prune` ✓。

## 6. 后续

- 合并后 main 上 `wb_sim` 模块：`ai/econ/life/story` 均在位；后续 `i6-poli`/`i6-wx`/`i3-wbnet-fix` 等合并时 `crates/wb_sim/src/lib.rs` 按并集保留。
- `impl-review-i6-story.md` 可补记 `284e506` 复验节。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 4d45329d744296321b85c14fdae188c907177306`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6`。
