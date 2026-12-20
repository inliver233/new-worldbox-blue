# 合并报告 · `feat/content-registry-addendum`（内容注册表增补）

- 日期：2026-12-21（train-driver-wave1）
- 分支：`feat/content-registry-addendum` @ `13b9df9`（`c5ac439` 增补 + `13b9df9` 审校修复）
- 合并提交：**`cd4809f`**（`--no-ff`，零冲突）
- 前一个 main：`968c43b`（含 `785dd4d` D49 bevy 默认关）
- tag：`impl-content-registry-addendum-v1` → `cd4809f`

## 1. 内容

- `content/registry.ron` / `jobs.ron` / `buildings.ron` / 物种与规则增补；`manifest.ron` 重生成（141 文件真 sha256）；`check_content.mjs` 取 main + 20/13；`README.md` 合 D-22..D-25。
- `crates/wb_sim/tests/content_bundle.rs` 计数改 20/13；`crates/wb_data/tests/lang_pack.rs` t03 20/13；`content/lang/{zh_cn,en}.ron` 补 8 建筑 + `job.healer` 9 键×2。
- 审校修复（R-08 / `impl-review-content-registry-addendum-SUMMARY.md`）：P0×2 + P1×1 已修；扩展域运行时接线延后 V1。

## 2. 门禁（cd4809f）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2263 passed / 0 failed / 15 ignored**（日志 `tmp/recovery/train-w1-test-content.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

## 3. 推送与 tag

- `env -u GH_TOKEN bash workspace/scripts/push_game_github.sh --tags`：`968c43b..cd4809f HEAD -> main`、`[new tag] impl-content-registry-addendum-v1`，exit 0。

## 4. 清理

- `git worktree remove ../game-worktrees/content-registry-addendum --force` ✓；`git branch -d feat/content-registry-addendum` ✓（was `13b9df9`）。

## 5. 回滚

- `git -C game revert -m 1 cd4809f`；本地锚点 `968c43b`。
