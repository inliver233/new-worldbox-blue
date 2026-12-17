# 合并报告：feat/v0-17-chronicle-feed（修复版 c09b025）→ main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-17-chronicle-feed` 修复完成：分支 `feat/v0-17-chronicle-feed` @ `c09b025`，含 merge main `9c4cd16`；P0×1（根重导出 `HazardKind`/`WeatherKind` 去重）、P1×2（wx 类型统一重导出；内容 8 模板并入内置表 67 条 + 占位符/真实 RON 包裹解析）、P2×7；`chronicle_feed` 25 测试；可合并）。
- 按 runbook（含 U35/D35）。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev） | `a07459314f87ecd4778d78b4bbbe5803de346359`（`a074593`，merge feat/i5-first-screen） |
| 分支 commit | `c09b025`（`fix(v0-17): chronicle feed P0×1/P1×2 ... + merge main`） |
| 合并提交（--no-ff） | `dbcdf0e041b21d2b57474eea2ffec7703411e999`（`dbcdf0e`） |
| 合并后 main / 远端核对 | `dbcdf0e041b21d2b57474eea2ffec7703411e999` ✓ |
| tag | `impl-v0-17-chronicle-feed-v2` → `dbcdf0e`（v1 已用于首版合并 b26aa54，修复版顺延为 v2） |

## 2. 冲突与解决

- `wb_sim/src/lib.rs` 1 处（V0-17 修复版自带 `chronicle::recorder` 去重后的导出表，含新 `hazard_kind_label_zh`/`weather_kind_label_zh`；main 侧为先前合并时的手写注释适配）→ 取修复版（theirs）导出表；`WeatherKind`/`HazardKind` 根级仍由 `wx` 统一提供。
- 其余自动合并（含 `docs`、`chronicle.rs`、`tests/chronicle_feed.rs`、`wb_sim/src/story/*` 等）。

## 3. 门禁（合并后、推送前）

环境：`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 25.25s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：62 个二进制 **1858 passed / 0 failed / 15 ignored** |

- 较合并前（1855 passed / 15 ignored）新增 3 passed（t24–t26 等）；无既有回归。

## 4. 推送 / tag（U35/D35）

- `bash workspace/scripts/push_game_github.sh --tags`：`a074593..dbcdf0e HEAD -> main`、`* [new tag] impl-v0-17-chronicle-feed-v2`；exit 0；远端 main = `dbcdf0e` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/v0-17-chronicle-feed` ✓（修复提交后 worktree 已 clean，先前 WIP 即 c09b025 内容）；`git branch -d feat/v0-17-chronicle-feed` ✓（was c09b025）。

## 6. 回滚

- `git -C game revert -m 1 dbcdf0e041b21d2b57474eea2ffec7703411e999`；本地锚点 `a07459314f87ecd4778d78b4bbbe5803de346359`。
