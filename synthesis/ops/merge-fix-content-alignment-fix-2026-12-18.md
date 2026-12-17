# 合并报告 · `fix/content-alignment-fix`（内容对齐 P0×4/P1×5/P2 修复 r2）

- 日期：2026-12-18（merge runner）
- 分支：`fix/content-alignment-fix` @ `5cb57a0`（worktree `../game-worktrees/content-alignment-fix`）
- 合并提交：**`b364a6eebb69b117a286b14e3b9474d48110d9e8`**（`--no-ff`，ort 自动合并，**0 冲突**）
- 前一个 main：`8ac356d`（`impl-perf-sim-tick-spike-v1`）
- tag：`impl-fix-content-alignment-fix-v1` → `b364a6e`

## 1. 合并

- `git merge --no-ff fix/content-alignment-fix` → `Merge made by the 'ort' strategy.`，无冲突（分支已 rebase 到 main，保留只读 `PowerHandler` 口径、去掉 `content/lang` 冲突项、并集解决过冲突）。
- 规模：42 files changed, +5806 / -2350；新增 `.gitattributes`、`content/state_tables/sm_dragon.ron`、`crates/wb_app/src/content_hud.rs`、`crates/wb_core/src/biome.rs`、`crates/wb_data/src/onboarding.rs`、`crates/wb_data/src/projection.rs`、`crates/wb_sim/tests/content_alignment.rs`、`docs/CONTENT_ALIGNMENT_FIX_REPORT.md`。

## 2. 门禁

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（0 warning） |
| `cargo test --workspace --locked` | **exit 0**：71 个测试二进制合计 **2132 passed / 0 failed / 16 ignored** |

较合并前（2111 passed / 16 ignored / 70 bins）合计 +21 passed、+1 bin；无既有回归。

## 3. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`8ac356d..b364a6e  HEAD -> main`、`* [new tag] impl-fix-content-alignment-fix-v1 -> impl-fix-content-alignment-fix-v1`、`[push-game] b364a6e -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `b364a6eebb69b117a286b14e3b9474d48110d9e8` ✓；tag `impl-fix-content-alignment-fix-v1` → `b364a6e` ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/content-alignment-fix` ✓；`git branch -d fix/content-alignment-fix` ✓（was `5cb57a0`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 b364a6eebb69b117a286b14e3b9474d48110d9e8`（保留历史）。
- 本地历史锚点：`git -C game reset --hard 8ac356df75c0334eae708cf8215d2af5af32b80f`。
