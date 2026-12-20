# 合并报告 · `fix/bevy-default-gate`（D49：wb_app default features 为空）

- 日期：2026-12-21（train-driver-wave1）
- 分支：`fix/bevy-default-gate` @ `201ecf5` + `15332f8`（agent note）
- 合并提交：**`785dd4d`**（D49 主体，`--no-ff`，零冲突）+ **`968c43b`**（docs agent note，`--no-ff`）
- 前一个 main：`9dc0e00`（`impl-i6-evo-observatory-p0-v1`）
- tag：`impl-fix-bevy-default-v1` → `785dd4d`

## 1. 内容

- `crates/wb_app/Cargo.toml`：`default = []`，`bevy_view = ["dep:bevy"]` 改为显式 opt-in；可玩构建 `cargo run -p wb_app --features bevy_view` 或 `bash scripts/build_playable.sh`。
- 同步：`.github/workflows/ci.yml`、`Cargo.toml`、`README.md`、`docs/{ARCHITECTURE,DECISIONS,DEV_STANDARDS,TESTING}.md`、`scripts/{build_playable.sh,check_deps_gate.sh,verify.mjs,verify_v0.mjs}`。
- `15332f8`：`docs/agent-notes/implemented/architecture/2026-12-21-bevy-view-default-off-d49.md`（仅文档）。

## 2. 门禁（785dd4d）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（1m40s，不再编译 bevy） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2262 passed / 0 failed / 15 ignored**（日志 `tmp/recovery/train-w1-test-bevy.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

968c43b 仅新增 1 个 docs md：fmt/deps/unsafe 复跑 exit 0；测试结果承继 785dd4d。

## 3. 推送与 tag

- `env -u GH_TOKEN bash workspace/scripts/push_game_github.sh --tags`（注意：环境里预置的 `GH_TOKEN` 为失效值，必须 `env -u GH_TOKEN` 让脚本读 `.secrets/gh_token.txt`）。
- 输出：`9dc0e00..785dd4d HEAD -> main`、`[new tag] impl-fix-bevy-default-v1`；随后 `785dd4d..968c43b HEAD -> main`。
- 远端核对：main = `968c43b`（含 785dd4d + tag `impl-fix-bevy-default-v1`）。

## 4. 清理

- `git worktree remove ../game-worktrees/fix-bevy-default --force` ✓；`git branch -d fix/bevy-default-gate` ✓（was `15332f8`）。

## 5. 回滚

- `git -C game revert -m 1 968c43b` + `git -C game revert -m 1 785dd4d`；本地锚点 `9dc0e00`。
