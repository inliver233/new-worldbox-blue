# 合并报告 · `chore/hardening-s-batch-1`（硬化修复 S-batch-1）

- 日期：2026-12-18（merge runner）
- 分支：`chore/hardening-s-batch-1` @ `455ef23`（worktree `../game-worktrees/hardening-s-batch-1`）
- 合并提交：**`f67303a6d9ccd81cba6e000f8f348ad2778d2787`**（`--no-ff`，1 处 11 行冲突）
- 前一个 main：`ed70654`（`impl-fix-patrol-d-r2-v1`）
- tag：`impl-hardening-s-batch-1-v1` → `f67303a`

## 1. 冲突解决

`crates/wb_sim/src/lib.rs`（依赖边 `use ... as _;`）：
- HEAD：注释说明 `wb_path` 已被 `path_bridge` 真实使用、`wb_data` 待接入；`use wb_core as _; use wb_data as _;`
- 分支（HB-011）：`use wb_core as _; use wb_data as _; // PLACEHOLDER-EDGE(HB-011)` + `use wb_path as _; // PLACEHOLDER-EDGE(HB-011)`
- 解决：并集保留两段说明与三行 `use ... as _;`（含 HB-011 标记），无功能性变化。

## 2. 门禁（G1–G10）

- 首次运行因 **E 盘满**（LNK1318/`os error 112`）失败：清理 `/e/rust/target-*` 过期构建缓存（不含 `target-merge`）释放后重跑；E 可用回升至 ~100 GB+（清理前 6.7 GB）。
- 重跑结果：

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：76 bins，**2221 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

较合并前（2219 passed / 75 bins）→ 2221 passed / 76 bins（+2 passed，+1 bin）。

## 3. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`ed70654..f67303a  HEAD -> main`、`* [new tag] impl-hardening-s-batch-1-v1 -> impl-hardening-s-batch-1-v1`、`[push-game] f67303a -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `f67303a6d9ccd81cba6e000f8f348ad2778d2787` ✓；tag ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/hardening-s-batch-1` ✓；`git branch -d chore/hardening-s-batch-1` ✓（was `455ef23`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 f67303a6d9ccd81cba6e000f8f348ad2778d2787`。
- 本地历史锚点：`git -C game reset --hard ed70654ac90e3630f26f89b9a97d4230af60afb9`。
