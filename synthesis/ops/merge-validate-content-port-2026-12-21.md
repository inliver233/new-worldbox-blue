# 合并报告 · `feat/validate-content-port`（`wb_headless validate-content` 子命令移植）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`feat/validate-content-port` @ `16f8242`（基于 `785dd4d`；2 提交：`12aab39` 移植 + `16f8242` Agent Note；8 文件 +1947/−13）
- 合并提交：**`fe52f15`**（`--no-ff`，零冲突）
- 审校后续修复提交：**`1eb7c13`**（review-validate-content P0-1 + P1-1 + P2-1/P2-3）
- 前一个 main：`c36aebb`（`impl-i6-art-polish-r2-v1`）
- tag：`impl-validate-content-port-v1` → `1eb7c13`
- 审校依据：`synthesis/qa/impl-review-validate-content-port-SUMMARY.md`（**7.7/10，有条件通过｜修后可合｜P0×1 / P1×2 / P2×10**）

## 1. 内容

- `crates/wb_headless/src/validate_content.rs`（1056 行，真实 `wb_data` 加载/校验 → `wb-validate-content-v1` JSON：errors/warnings/counts/hashes/pack/files/elapsed_ms，退出码 0/1/2/3）；`cli.rs` 合并 `longrun` 与 `validate-content`；`lib.rs` 激活 `wb_headless → wb_data` 实边（移除 HOLLOW_EDGES 条目）；`tests/validate_content.rs` 8 条；`Cargo.toml default-run`；报告与 Agent Note。

## 2. 审校必改项落改（`1eb7c13`，1 提交）

| 项 | 落改 |
|---|---|
| P0-1 | `crates/wb_headless/tests/validate_content.rs:166,168,219,4` 硬编码 `buildings=12/jobs=12` → **20 / 13**（`cd4809f` content-registry-addendum 后 main 内容）；8/8 集成测试通过 |
| P1-1 | `docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md`（头部重放注记、counts 表、JSON/人读样例、`bytes 738654`、三哈希 `7eef9393…`/`d11723f7…`/`2a49a7d1…`、lib 94）与 Agent Note 数字刷新到合并树实测（`validate-content --dir content --json`：status=ok、errors=0、warnings=44、buildings=20、jobs=13、bytes=738654） |
| P2-1 | 人读模式 `errors` 截断为 `take(MAX_DIAG_ITEMS)`（不再打印全部后再写 `... N more`） |
| P2-3 | `--json=` 空值报错（与 `--out=`/`--dir=` 一致）+ 单测 `parse_validate_content_args_rejects_bad_input` 增断言 |
| P1-2 | 仅追踪（扩展域坏 RON 仍 exit 0）——登记 V1/backlog，不阻塞 |
| P2 其余 | 仅记录（`--dir` 不走 `validate_safe_path` 只读无影响、`adapt_layout` 真实路径空操作、`scan_extensions` 二次读盘等） |

## 3. 门禁（1eb7c13）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2322 passed / 0 failed / 15 ignored**（81 suites；日志 `tmp/recovery/train-w2-test-vc.log`）；较上一合并 2308 → 2322（+14：validate_content 8 新集成测试 + 6 单测） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（13 active；`wb_headless→wb_data` 转实，无新第三方） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| CLI | `wb_headless validate-content --dir content --json` | **exit 0**，status=ok、errors=0、warnings=44、buildings=20、tech=12、jobs=13、bytes=738654、data_hash==content_hash=`d11723f7…` |

## 4. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`：`c36aebb..1eb7c13 HEAD -> main`、`[new tag] impl-validate-content-port-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `1eb7c13f511c25fbbab16dd29e86742e9570f941` → MATCH。

## 5. 清理

- worktree `game-worktrees/validate-content-port` 已移除（仅 CRLF 文档噪声）；分支 `feat/validate-content-port` 已 `branch -d`（was `16f8242`）。
- 旧源分支 `feat/i6-headless-validate-content @ f0ad109` 仍保留（branch-triage D：已被本分支取代）——未删，留待批清理。

## 6. 回滚

- `git -C game revert -m 1 1eb7c13`（或 revert `fe52f15` + `1eb7c13`）；本地锚点 `c36aebb`。
