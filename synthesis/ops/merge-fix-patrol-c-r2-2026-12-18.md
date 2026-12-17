# 合并报告：fix/patrol-c-r2 → main（2026-12-18）

- 指令来源：主进程 SendMessage（`fix/patrol-c-r2` @ `abcab95`，基于 `9a12f0e`；P0 2/2：`wb_data pairs.rs` expect/unreachable 重写 + 3 测试；`#[allow]` 补 reason 9/9（全仓 49/49）；P1 处理 7 项；另修 main 合并遗留 GEN_VERSION=3 金值测试 4 处；门禁 1749 passed/0 failed/12 ignored；可合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea`（`195a3c5`，m14 合并 + GEN_VERSION=3 金值适配） |
| 分支 commit（fix/patrol-c-r2） | `abcab95`（`fix(quality): patrol-C r2 P0 (pairs.rs expect) + allow reasons + P1 quick fixes`，父 `9a12f0e`） |
| 合并提交（merge，--no-ff） | `a84e2613b6558435fd64b6852f47ebb617c990e4`（`a84e261`） |
| 合并后 main | `a84e2613b6558435fd64b6852f47ebb617c990e4`（`a84e261`） |
| 远端 main（`git ls-remote` 核对） | `a84e2613b6558435fd64b6852f47ebb617c990e4` ✓ 一致 |
| tag | `impl-fix-patrol-c-r2-v1` → `a84e261`（轻量 tag，已推送） |

合并提交信息：`fix(quality): patrol-C r2 P0 (pairs.rs expect) + allow reasons + P1 quick fixes`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/fix-patrol-c-r2` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `abcab95`（基于旧 `9a12f0e`；本 main 在 `195a3c5` 上已做同类 GEN_VERSION=3 金值适配） |
| 主进程批准 | ✓ SendMessage 明文 |

- 预览冲突：`git merge-tree` → 仅 `crates/wb_headless/tests/full_stack.rs` 1 处（分支与 `195a3c5` 都把 goldens 更新为相同 GEN_VERSION=3 数值，仅注释措辞不同）；`wb_world/src/gen/progress_tests.rs`、`wb_world/tests/gen_golden.rs` 自动合并（同为相同 GEN_VERSION=3 值）。
- 冲突解决：`full_stack.rs` 取 main 侧（`195a3c5` 已实测通过的金值 + 注释），完全一致数值。
- 变更统计（分支相对 `9a12f0e`）：33 files / +410 −276：`wb_world/src/gen/seed_share/pairs.rs`（+95）、`wb_data` 相关、`wb_net`/`wb_sim::session`/`wx`/`wb_save::timeline`/`wb_render::atlas`/`wb_world::elem` 等 `#[allow(..., reason = "...")]` 补齐、`gen/progress_tests.rs`、`gen/seed_share/tests.rs`、`gen_golden.rs`、`full_stack.rs`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 2m 28s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：58 个测试二进制合计 **1749 passed / 0 failed / 12 ignored** |

- 与指令预期 1749/0/12 一致；无既有回归。
- 备注：测试首跑遇 `io error when listing tests: Os { code: 112 }`（E 盘满），清理过期 `/e/rust/target-*` 缓存释放空间后重跑全绿。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`195a3c5..a84e261  HEAD -> main`、`* [new tag]  impl-fix-patrol-c-r2-v1 -> impl-fix-patrol-c-r2-v1`、`[push-game] a84e261 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `a84e2613b6558435fd64b6852f47ebb617c990e4` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/fix-patrol-c-r2` ✓；`git branch -d fix/patrol-c-r2` ✓（was abcab95）；`git worktree prune` ✓。

## 6. 回滚

- 已推送回退：`git -C game revert -m 1 a84e2613b6558435fd64b6852f47ebb617c990e4`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 195a3c5e8c16ca93675c2fa8aa477bdf87f4b4ea`。
