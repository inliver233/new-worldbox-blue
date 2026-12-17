# 合并报告：feat/i3-wbnarrative → main（2026-12-17）

- 指令来源：主进程 SendMessage（`wb_narrative` 修复完成，新 commit `f8c6981`，含 merge main `f37f15b`；P1×4 全闭、P2 多数已修，89 测，fmt/clippy/test --locked 全过；排在 i2-wbdata、i1-wbblake3、i5-wbrender 之后合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `4122a556e1824f4ac4f1b55b7b4505110e28785d`（`4122a55`，merge feat/i5-wbrender） |
| 分支 commit（feat/i3-wbnarrative） | `f8c6981`（`fix(I3): close wb_narrative review P1-1..4 + P2 batch (R0 SAVE-21/22 types, task discriminants, per-attempt budget, test_mode zero-provider, BLAKE3) + merge main`） |
| 合并提交（merge commit，--no-ff） | `ec15ce065d6d392a571eeb7ec6b9811a0eba54e8`（`ec15ce0`） |
| 合并后本地 main | `ec15ce065d6d392a571eeb7ec6b9811a0eba54e8`（`ec15ce0`） |
| 远端 main（`git ls-remote` 核对） | `ec15ce065d6d392a571eeb7ec6b9811a0eba54e8` ✓ 一致 |
| tag | `impl-i3-wbnarrative-v1` → `ec15ce0`（轻量 tag，已推送） |

合并提交信息：`merge(I3): wb_narrative proposal/adjudicator/log, template & stub narrators, recorded replay keys, circuit breaker + review fixes (feat/i3-wbnarrative)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净 | ✓ |
| `game-worktrees/i3-wbnarrative` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `f8c6981`（分支名 `feat/i3-wbnarrative`，非 `feat/wb-narrative`；`git branch -av` 确认无其他 narrative 分支） |
| 审校结论 | 初评（`3d7b3cf`）：有条件通过 7.5/10，P0×0、P1×4、P2×14（`synthesis/qa/impl-review-i3-wbnarrative.md` / `-SUMMARY.md`）；修复提交 `f8c6981` 含 P1-1..4（R0 SAVE-21/22 类型、任务判别值、逐次扣预算、test_mode 零 provider）+ P2 batch + BLAKE3 切换；主进程 SendMessage 确认 P1×4 全闭。**备注**：盘上 `impl-review-i3-wbnarrative*.md` 未见 f8c6981 复验追加节（仅主进程指令记录），待审校侧补记。 |
| 预览冲突 | `git merge-tree --write-tree main feat/i3-wbnarrative` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

## 3. 冲突与解决

- `git merge --no-ff feat/i3-wbnarrative`：**ort 自动合并成功，零冲突**（与 main 自 `68ad7c2` 后改动文件无重叠：分支只改 `crates/wb_narrative/**` + `docs/I3_WBNARRATIVE_REPORT.md`）。
- 变更统计：16 files changed, 8583 insertions(+), 12 deletions(-)：`crates/wb_narrative/src/{lib,types,value,schema,context,provider,gateway,recording,adjudicator,hash}.rs`、`tests/narrative.rs`、`examples/bench.rs`、`results/run1..3.txt`、`docs/I3_WBNARRATIVE_REPORT.md`。未改根 `Cargo.toml`/`Cargo.lock`。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 3.27s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：44 个测试二进制合计 **949 passed / 0 failed / 2 ignored** |

- `wb_narrative` 测试：**28 lib + 61 集成 = 89**，与主进程指令「89 测」一致。
- 较合并前（860 passed）新增 89 项，无既有测试回归。ignored 2 项 = wb_data bench + wb_core `bench_blake3_throughput`。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`4122a55..ec15ce0  HEAD -> main`、`* [new tag]  impl-i3-wbnarrative-v1 -> impl-i3-wbnarrative-v1`、`[push-game] ec15ce0 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `ec15ce065d6d392a571eeb7ec6b9811a0eba54e8` ✓；远端 tags = `impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`。

## 6. 清理

- `git worktree remove ../game-worktrees/i3-wbnarrative` ✓；`git branch -d feat/i3-wbnarrative` ✓（was f8c6981）；`git worktree prune` ✓；主仓库 `git status --short` 空。

## 7. 合并后待办

- 审校侧：`synthesis/qa/impl-review-i3-wbnarrative.md` 补记 f8c6981 复验节（P1-1..4 闭合证据）。
- 后续接线：I4 `wb_save` 段 21/22、I6 `wb_headless` CLI（`--no-llm`/`--llm-replay`）统一字段；`Cargo.toml` 的 `repository` URL 修正仍暂存于 `stash@{0}` 待主进程裁决（见 `merge-i5-wbrender-2026-12-17.md` §2）。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 ec15ce065d6d392a571eeb7ec6b9811a0eba54e8`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 4122a556e1824f4ac4f1b55b7b4505110e28785d`。
