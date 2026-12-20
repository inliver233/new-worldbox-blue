# 合并报告 · `feat/ci-workflow`（CI 接线 fmt/clippy/test/deps/unsafe/verify_v0 + 本地 runner）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`feat/ci-workflow` @ `8926384`（基于 main `785dd4d`；1 提交 + 4 文件 +469/−322）
- 合并提交：**`81a9918`**（`--no-ff`，零冲突）
- 前一个 main：`d259265`（T2 16E 修复 + Agent Note）
- tag：`impl-ci-workflow-v1` → `81a9918`

## 1. 内容

- `.github/workflows/ci.yml` 重写（9 jobs：pin-toolchain / fmt / clippy / test / deps / unsafe / rustdoc / verify-v0 / bevy-view-check 仅 workflow_dispatch 可选）；`scripts/verify_ci_local.sh`（本地复跑，230 行）；`README.md` CI 说明；Agent Note。
- 依据：`tmp/recovery/CI-workflow.md`（无独立 impl-review；自报本地 `scripts/verify_ci_local.sh` 7/7 PASS、workspace 2262 passed、rustdoc -D warnings 0，YAML 解析 jobs=9）。本次合并后全门禁实跑复核。

## 2. 门禁（81a9918）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2308 passed / 0 failed / 15 ignored**（80 suites；日志 `tmp/recovery/train-w2-test-ci.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

与基线 `d259265` 同数（2308；基线日志多 1 条来自 fix-t2-16e 期间临时文件 `zz_scratch_16e_check.rs`，已删除）。

## 3. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`（GH_TOKEN 从 `.secrets/gh_token.txt` 注入）：`d259265..81a9918 HEAD -> main`、`[new tag] impl-ci-workflow-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `81a9918ee09dddd9ea5ddfcaee694b7d4d8d953f`、`refs/tags/impl-ci-workflow-v1` 同 → MATCH。

## 4. 清理

- worktree `game-worktrees/ci-workflow` 已移除（仅 CRLF 文档噪声）；分支 `feat/ci-workflow` 已 `branch -d`（was `8926384`）。

## 5. 回滚

- `git -C game revert -m 1 81a9918`；本地锚点 `d259265`。
