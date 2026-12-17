# 合并报告：feat/i3-wbai → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i3-wbai` 修复完成：commit `b3c929d`，含 main 合并 `04f5be4`；P1×2 闭合——`derive_seed`/`AiRng` 改调 `wb_core::rng` 并钉官方向量、OC profile 下集成 think=1 179.25µs；ai 60 测、wb_sim 130 passed；排在已入队分支之后合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `5bc164b356e6871da6bd4a56f3854aafe8815f41`（`5bc164b`，merge feat/i6-audio） |
| 分支 commit（feat/i3-wbai） | `b3c929d`（`fix(I3): close i3-wbai review P1x2 + P2 batch; rebase bench on wb_core rng + D-10 OC profile`） |
| 合并提交（merge commit，--no-ff） | `a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6`（`a74f142`） |
| 合并后本地 main | `a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6`（`a74f142`） |
| 远端 main（`git ls-remote` 核对） | `a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6` ✓ 一致 |
| tag | `impl-i3-wbai-v1` → `a74f142`（轻量 tag，已推送） |

合并提交信息：`merge(I3): wb_sim::ai utility scoring, data-driven job rules, claim/reservation, macro LifeEvent + review fixes (feat/i3-wbai)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支 | ✓（工作区仅有一处非本次合并产生的 stray `Cargo.toml` 改动，未纳入提交，见 `merge-i6-audio-2026-12-17.md` §7） |
| `game-worktrees/i3-wbai` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `b3c929d` |
| 审校结论 | 初评（`49e7f87`）：有条件通过 8.1/10，P0×0、P1×2、P2×18（`synthesis/qa/impl-review-i3-wbai.md` / `-SUMMARY.md`）；修复提交 `b3c929d` 闭合 P1-1（基准 profile/D-10 OC 复测）与 P1-2（`derive_seed`/`AiRng` 切 `wb_core::rng` 并钉官方向量）+ P2 batch；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree`：1 处冲突 `crates/wb_sim/src/lib.rs`（预期） |
| 主进程批准 | ✓ SendMessage 明文 |

## 3. 冲突与解决（`crates/wb_sim/src/lib.rs`）

- 2 处文本冲突，均按 runbook §4「取并集，保留全部模块导出」解决：
  1. 文档段：保留 HEAD 的 `[`econ`]` 说明并追加分支的 `[`ai`]` 说明（`AI` 效用打分/`RuleIndex::select_job`/`JobBoard`/`MacroLife`/`planning_phase_step`，详见 `docs/I3_WBAI_REPORT.md`）；
  2. re-export 段：`pub use life::{LifeConfig, LifeState, tick_life};` 与 `pub use ai::{AI_WORK_UNITS_PER_TICK, AiState, AiTickReport, planning_phase_step};` 并存（随后为 `budget/command/econ/freq/phase/schedule/timewheel` 原有导出）。
- 合并后 `wb_sim/src/lib.rs` 模块：`ai; budget; command; econ; freq; life; phase; schedule; timewheel;`（9 个模块全部在位）。
- 变更统计：12 files / +9862 −2（`crates/wb_sim/src/ai/{mod,utility,rules,claim,step,life}.rs`、`examples/ai_bench.rs`、`results/ai_run1..3.txt`、`wb_sim/src/lib.rs`、`docs/I3_WBAI_REPORT.md`）。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 5.74s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：44 个测试二进制合计 **1048 passed / 0 failed / 3 ignored** |

- `wb_sim` lib：**224 passed / 1 ignored**（= 225；合并前 wb_sim 为 164 passed / 1 ignored），新增 60 passed = ai 60 测，与指令一致；`pipeline_smoke` 1 passed。
- 较合并前（988 passed / 3 ignored）新增 60 passed；无既有测试回归。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`5bc164b..a74f142  HEAD -> main`、`* [new tag]  impl-i3-wbai-v1 -> impl-i3-wbai-v1`、`[push-game] a74f142 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6` ✓；远端 tags 新增 `impl-i3-wbai-v1`。

## 6. 清理

- `git worktree remove ../game-worktrees/i3-wbai` ✓；`git branch -d feat/i3-wbai` ✓（was b3c929d）；`git worktree prune` ✓。

## 7. 合并后待办

- 审校侧：`impl-review-i3-wbai.md` 可补记 `b3c929d` 复验节。
- `wb_sim` 后续合并者（`i6-story`、`i6-poli`、`i6-wx`）同样会改 `crates/wb_sim/src/lib.rs`：按并集保留 `ai/econ/life` 现有导出并追加各自模块。
- stray `Cargo.toml` `repository` URL 改动仍在工作区未提交，待主进程裁决。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 a74f142f4ebd687185bf8d5ab78f3d0df7d6fca6`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 5bc164b356e6871da6bd4a56f3854aafe8815f41`。
