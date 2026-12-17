# 合并报告：feat/v0-04-content-bundle → main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-04-content-bundle` 修复完成：分支 @ `6a395f0` = `9abccab` + merge main `5d1bc45`；P0×1、P1×1、P2×7 全处理；`content_bundle` 26 测试；可合并）。
- 按 runbook（含 U35/D35）。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev） | `dbcdf0e041b21d2b57474eea2ffec7703411e999`（`dbcdf0e`，merge v0-17 修复版） |
| 分支 commit | `6a395f0`（`fix(v0-04): content bundle P0×1/P1×1 ... + merge main`） |
| 合并提交（--no-ff） | `860ef8fc8e9dc3e8b6c212ff25bd9320fae73973`（`860ef8f`） |
| 合并后 main / 远端核对 | `860ef8fc8e9dc3e8b6c212ff25bd9320fae73973` ✓ |
| tag | `impl-v0-04-content-bundle-v1` → `860ef8f` |

## 2. 冲突

- `git merge-tree` exit 0 零冲突；`wb_sim/src/lib.rs`、`wb_data/src/{lib,load}.rs`、`wb_api/src/content.rs` 自动并集。
- 变更统计：20 files / +3371 −35：`wb_data/src/source.rs`（661）、`wb_sim/src/content/{mod,bundle,tables}.rs`、`wb_sim/src/lib.rs`（+9）、`wb_sim/examples/content_bench.rs`、`wb_sim/tests/content_bundle.rs`（1247）+ `fixtures/mini_content/`、`wb_data/tests/content_pack.rs`、`wb_api/src/content.rs`、`content/README.md`、`docs/V0_04_CONTENT_BUNDLE_REPORT.md`。

## 3. 门禁

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（13.76s，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：63 个二进制 **1889 passed / 0 failed / 15 ignored** |

- 较合并前（1858 passed / 15 ignored）新增 31 passed；无既有回归。
- 未复跑 `content_bench`（修复方已复跑 data_hash 逐字一致；指令未强制）。

## 4. 推送 / tag

- `bash workspace/scripts/push_game_github.sh --tags`：`dbcdf0e..860ef8f HEAD -> main`、`* [new tag] impl-v0-04-content-bundle-v1`；exit 0；远端 main = `860ef8f` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/v0-04-content-bundle` ✓；`git branch -d feat/v0-04-content-bundle` ✓（was 6a395f0）。

## 6. 回滚

- `git -C game revert -m 1 860ef8fc8e9dc3e8b6c212ff25bd9320fae73973`；本地锚点 `dbcdf0e041b21d2b57474eea2ffec7703411e999`。
