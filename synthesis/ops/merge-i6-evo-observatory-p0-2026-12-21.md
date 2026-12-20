# 合并报告 · `feat/i6-evo-observatory-p0`（I6 演化观察台 P0：`wb_sim::observatory`）

- 日期：2026-12-21（merge runner-1）
- 分支：`feat/i6-evo-observatory-p0` @ `44bfee20799f33d55ff4fd684662446df5d284a8`（worktree `../game-worktrees/i6-evo-observatory-p0`）
- 合并提交：**`9dc0e00603a8a9a5d3dee9028d0f94ed364ab921`**（`--no-ff`，**0 冲突**）
- 前一个 main：`f67303a6d9ccd81cba6e000f8f348ad2778d2787`（`impl-hardening-s-batch-1-v1`）
- tag：`impl-i6-evo-observatory-p0-v1` → `9dc0e00`
- 审校依据：`synthesis/qa/impl-review-i6-evo-observatory-p0-SUMMARY.md`（首审「有条件通过」，2026-12-18 修复复验结论「可合并」；tip `44bfee2` = `fix(obs): observatory P1×3 … + merge main` 已含全部 P1×3 修复、P2×10 修复与 `lib.rs` 并集；详版 §12）。

## 1. 合并与冲突

- `git -C game merge --no-ff feat/i6-evo-observatory-p0 -m "merge(i6): evolution observatory P0 module with content hookup (feat/i6-evo-observatory-p0)"`：**0 冲突**（分支已含 main `f67303a` 的 merge `bb11de8`，审校时 `lib.rs` 的 `path_bridge`/`observatory` 并集冲突已在分支侧解决）。
- 合并面：16 文件 / +7,914 行（`crates/wb_sim/src/observatory/{mod,lineage,population,traits,niche,snapshot,codec,content,tests}.rs`、`examples/observatory_bench.rs`、`results/obs_run{1,2,3}.txt`、`tests/observatory_content.rs`、`lib.rs +7`、`docs/I6_EVO_OBSERVATORY_REPORT.md`）。

## 2. 门禁（G1–G9）

环境：`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge-runner`（默认 feature 含 `wb_app` 的 `bevy_view`，此分支合入时 bevy 仍默认编译）。

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（0 warning） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：77 个 test-result 组，**2262 passed / 0 failed / 16 ignored**（`wb_sim` lib 450 passed / 0 failed / 5 ignored，含 observatory 39/39；`tests/observatory_content.rs` 2/2） |
| G4 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0**：2 passed / 0 failed（16 filtered out） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| G7 | `node scripts/verify.mjs --only deps --json` | **exit 0**（PASS 1 / FAIL 0） |
| G8 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** |
| G9 | `cargo check --workspace --all-targets --locked` | **exit 0** |

日志：`tmp/recovery/merge-runner-1-clippy-A.log`、`tmp/recovery/merge-runner-1-test-A.log`。

## 3. 推送与 tag（U35/D35）

- 首次 `bash workspace/scripts/push_game_github.sh --tags` 失败：环境变量 `GH_TOKEN` 为旧值（与 `.secrets/gh_token.txt` 不一致，93 字符但 DIFF）→ `remote: Invalid username or token`。改用 `unset GH_TOKEN && export GH_TOKEN="$(cat E:/新worldbox项目调查/.secrets/gh_token.txt)"` 重跑（token 未打印）→ **exit 0**。
- 输出：`f67303a..9dc0e00  HEAD -> main`、`* [new tag] impl-i6-evo-observatory-p0-v1 -> impl-i6-evo-observatory-p0-v1`、`[push-game] 9dc0e00 -> inliver233/new-worldbox-game main`。
- 远端核对（`git ls-remote`，带代理）：main = `9dc0e00603a8a9a5d3dee9028d0f94ed364ab921` ✓；tag `impl-i6-evo-observatory-p0-v1` = `9dc0e00…` ✓。

## 4. 清理

- `git worktree remove --force ../game-worktrees/i6-evo-observatory-p0` ✓（移除前 `git diff --ignore-all-space --stat` 空、`status --porcelain` 0 行）；`git branch -d feat/i6-evo-observatory-p0` ✓（was `44bfee2`）；`git worktree prune` ✓。

## 5. 回滚

- 已推送回退：`git -C game revert -m 1 9dc0e00603a8a9a5d3dee9028d0f94ed364ab921`。
- 本地历史锚点：`git -C game reset --hard f67303a6d9ccd81cba6e000f8f348ad2778d2787`。
