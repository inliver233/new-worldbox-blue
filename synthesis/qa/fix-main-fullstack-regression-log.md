# fix-main-fullstack-regression — 调查日志（已停止，无代码改动）

- 日期：2026-12-17
- 触发：`v0-14-input-script` 报告 main `8b3d26e` 上 `wb_headless::full_stack` 有 2 项失败。
- 只读复核（worktree `fix-main-fullstack-regression` @ `8b3d26e`，无任何改动/提交）：
  - `git diff 46f4fda..main --stat -- crates/wb_headless crates/wb_sim crates/wb_save crates/wb_api crates/wb_world` 为空；自 `46f4fda` 起 main 仅新增 `wb_net`（b574f0c）与 `wb_render::atlas`（8b3d26e），未触碰 headless/sim/save/api/world。
  - 本地 `cargo test -p wb_headless --test full_stack --locked`：16 passed / 0 failed / 2 ignored（t15/t16 heavy），全部通过。
- 协调者（merge runner）复核：main `8b3d26e` `cargo test --workspace --locked` = 1629 passed / 0 failed / 10 ignored。
- 根因：**非 main 回归**。`v0-14-input-script` 子进程误留了旧 `f5fba43` 的 WBH1 旧金值（`T07=154080b6…` / `T09=0x82b3_faca…`），与 main 的 WBH2 新金值（如 `T07=701087d2…`、`T09 chain=0x89d9143b58628d9d`）不一致导致其本地失败。
- 结论：**main green, no code change needed.** 未提交、未推送；临时 worktree/分支 `fix/main-fullstack-regression` 与临时 target 目录已清理。
