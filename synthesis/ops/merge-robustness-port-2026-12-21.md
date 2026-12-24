# 合并报告 · `feat/robustness-port`（robustness 26 测试 + 9 处修复移植到 main）

- 日期：2026-12-21（train-driver-wave4）
- 分支：`feat/robustness-port` @ `ada5aad8e99e178e10cc9ec15cd7584aa0bd0a75`（`fe2e36f` 移植 + `400624a` 对齐 main WSIM v3 / fauna dim 上界 + `ada5aad` agent note；13 文件 +2170 −26）
- 合并提交：**`790bd4c0af599661459a474ce811527c734992df`**（`--no-ff`，零冲突；`git merge-tree` 树 `22cc361b`）
- 前一个 main：`6ce60fb`（`impl-v0-T6b-powers-v1`）
- tag：`impl-robustness-port-v1` → `790bd4c`
- 依据：`tmp/recovery/ROBUSTNESS-port.md`；源分支 `feat/robustness-tests @3079fc0` 保留未删

## 1. 内容

- 新增 4 个测试文件 26 个测试函数：`crates/wb_save/tests/fuzz_decode.rs` 7、`crates/wb_sim/tests/decode_robustness.rs` 8、`crates/wb_data/tests/malformed_content.rs` 7、`crates/wb_mod/tests/malformed_mod.rs` 4（`^-.*#\[test\]` = 0）。
- 生产/文档：`wb_mod/src/{version,deps,diag,sysid}.rs`、`wb_data/src/validate.rs`、`wb_api/src/save/seg.rs`（households 预检）、`wb_sim/src/fauna/snapshot.rs`（`remaining()` 硬拒 + 钳制并集 + `MAX_SPATIAL_BUCKETS=1<<20`）、2 篇 Agent Note。
- `wb_sim/src/powers/shape.rs`、`wb_save/src/session_io/state.rs` 相对 main 零差异（取 main `hardening-r3` 更严版）。
- 9 处修复现状：#1 version、#2 deps/diag、#3 sysid、#4 snapshot 计数预检、#5 空间桶兜底、#7 seg households、#8 validate nearest 为本次带入；#6 shape D-37、#9 session state 为 main 已有且更严。

## 2. 门禁（790bd4c）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w4-clippy-rob.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2576 passed / 0 failed / 16 ignored**（96 suites；`tmp/recovery/train-w4-test-rob.log`；6ce60fb 2550 → +26） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w4-deps-rob.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w4-unsafe-rob.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`6ce60fb..790bd4c HEAD -> main`、`[new tag] impl-robustness-port-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `790bd4c0af599661459a474ce811527c734992df` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/robustness-port` 已 `remove --force`（干净）；分支 `feat/robustness-port` 已 `branch -d`（was `ada5aad`）。源分支 `feat/robustness-tests @3079fc0` 与 `feat/robustness-tests` 旧 worktree 保留待批清理。

## 5. 遗留（追踪）

- `fauna/snapshot.rs` 公开构造器 `FaunaState::new/with_builtin` 仍不限 width/height（解码入口 `MAX_DIM=2048` 已拦）。
- `wb_mod` `parse_manifest`/`parse_patch_list` 无字节上限（patrol-d D-30）；`wb_headless` 场景/CLI 无新增测试：留 backlog。

## 6. 回滚

- `git -C game revert -m 1 790bd4c`；本地锚点 `6ce60fb`。
