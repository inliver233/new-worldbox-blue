# 合并报告 · `v0-T1-seg-encoding`（wb_api::save::seg 段记录类型下沉）

- 日期：2026-12-18（merge runner）
- 分支：`feat/v0-T1-seg-encoding` @ `f47f063`（worktree `../game-worktrees/v0-T1-seg-encoding`）
- 合并提交：**`cc376d6c`**（`--no-ff`，**0 冲突**）
- 后续修复提交：**`d12b3fdd9388747804e027815cf8a106712dd436`**（`docs(rustdoc): T1 seg.rs LoadError link → plain code (restore G8)`）
- 最终 main：**`d12b3fdd9388747804e027815cf8a106712dd436`**
- 前一个 main：`86c07c4`（`impl-fix-patrol-e-r2-v1`）
- tag：`impl-v0-T1-seg-encoding-v1` → `d12b3fd`

## 1. 合并顺序与冲突

- 主进程要求本分支排在 `simroot-p1-fix` 与 `v0-T3` 之前合入。先将本地未推送的 `simroot-p1-fix` 试合 commit 撤回（`git reset --hard 86c07c4`），先合本分支。
- `git merge --no-ff feat/v0-T1-seg-encoding`：ort 自动合并，**0 冲突**。
- 第二次合 `simroot-p1-fix` 时已在 T1 之上重做（见 `merge-fix-simroot-p1-fix-2026-12-18.md`）。

## 2. 门禁（G1–G10）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：73 bins，**2148 passed / 0 failed / 16 ignored** |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（t15/t16） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0** |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 首次 **exit 101**：`crates/wb_api/src/save/seg.rs:209` 文档链接 `[`LoadError`]` 不在作用域 → 改普通反引号后 **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

G8 修复仅 1 行注释文字（`d12b3fd`），`cargo fmt --check` exit 0。

## 3. 推送与 tag（U35/D35）

- `cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`86c07c4..d12b3fd  HEAD -> main`、`* [new tag] impl-v0-T1-seg-encoding-v1 -> impl-v0-T1-seg-encoding-v1`、`[push-game] d12b3fd -> inliver233/new-worldbox-game main`，exit 0。
- 远端核对（`git ls-remote`）：main = `d12b3fdd9388747804e027815cf8a106712dd436` ✓；tag ✓。

## 4. 清理

- `git worktree remove ../game-worktrees/v0-T1-seg-encoding` ✓；`git branch -d feat/v0-T1-seg-encoding` ✓（was `f47f063`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 d12b3fdd9388747804e027815cf8a106712dd436`（或先 revert doc-fix）。
- 本地历史锚点：`git -C game reset --hard 86c07c4f8e670624dd44a3c27d54c9ef8bb60f4c`。
