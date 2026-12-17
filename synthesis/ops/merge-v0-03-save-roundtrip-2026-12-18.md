# 合并报告：feat/v0-03-save-roundtrip（修复版 687c0f4）→ main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-03-save-roundtrip` 修复完成：分支 @ `687c0f4`，已合并 main `6983499`；P0×1/P1×3 全闭合、P2×8；`wb_save` lib 127、`save_contract` 10、`session_roundtrip` 22、doctest 4；可合并）。
- 按 runbook（含 U35/D35）。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 说明（早前试合已撤回）

- 早前在 `6983499` 时曾本地试合（`db4e4be`，未推送）：因当时 v0-03 worktree 有未提交 WIP（正在适配 V0-01 P1-1 等），发现 4 处 V0-01 新字段编译差后按「修复中」判断 **`git reset --hard b26aa54` 撤回**，未推送、未清理 worktree。
- 修复版 `687c0f4` 到位后重新合并：`git merge --no-ff` **ort 自动合并成功，零冲突**。

## 2. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev） | `860ef8fc8e9dc3e8b6c212ff25bd9320fae73973`（`860ef8f`，merge feat/v0-04-content-bundle） |
| 分支 commit | `687c0f4`（`fix(v0-03): save roundtrip P0×1/P1×3 (rule_hash/elem, SessionSaveSource contract, SectionWriter version) + P2 + merge main`） |
| 合并提交（--no-ff） | `4cf6d20aba5418b057e012f979cfe75343e4b541`（`4cf6d20`） |
| 合并后 main / 远端核对 | `4cf6d20aba5418b057e012f979cfe75343e4b541` ✓ |
| tag | `impl-v0-03-save-roundtrip-v1` → `4cf6d20` |

## 3. 变更统计

12 files / +5920 −10：`wb_save/src/session_io.rs`（2348）、`session_io/{state.rs(762),store.rs(488)}`、`wb_save/src/{lib,terrain}.rs`、`wb_api/src/save.rs`、`wb_save/tests/session_roundtrip.rs`（1408）、`wb_save/examples/bench_session_io.rs`、`results/session_io_run{1..3}.txt`、`docs/V0_03_SESSION_SAVE_ROUNDTRIP_REPORT.md`。

## 4. 门禁

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（13.19s，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：64 个二进制 **1920 passed / 0 failed / 15 ignored** |

- 较合并前（1889 passed / 15 ignored）新增 31 passed；无既有回归；金样字节不变。

## 5. 推送 / tag

- `bash workspace/scripts/push_game_github.sh --tags`：`860ef8f..4cf6d20 HEAD -> main`、`* [new tag] impl-v0-03-save-roundtrip-v1`；exit 0；远端 main = `4cf6d20` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/v0-03-save-roundtrip` ✓；`git branch -d feat/v0-03-save-roundtrip` ✓（was 687c0f4）。

## 7. open

- P1-3 语义文档冻结待 R0 v0.4 裁决；未接 SimSession/16A/16D/16E/18C、zstd 未引入（报告 open）。

## 8. 回滚

- `git -C game revert -m 1 4cf6d20aba5418b057e012f979cfe75343e4b541`；本地锚点 `860ef8fc8e9dc3e8b6c212ff25bd9320fae73973`。
