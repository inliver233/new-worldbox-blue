# 合并报告 · `feat/i6-perf-regress-port`（I6 性能回归 harness + thresholds.json 移植到 main）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`feat/i6-perf-regress-port` @ `6a0d3ea`（`55dedbe` 移植 + `6a0d3ea` 验证记录；4 文件 +3071，纯新增测试/文档/阈值 JSON；零业务 crate 改动）
- 合并提交：**`ecfd0ba`**（`--no-ff`，零冲突）
- 前一个 main：`d2f0531`（`impl-verify-v0-calibration-v1`）
- tag：`impl-i6-perf-regress-port-v1` → `ecfd0ba`
- 依据：`tmp/recovery/PORT-perf-regress.md`（无独立 impl-review；原 `feat/i6-perf-regress` 审校 `impl-review-i6-perf-regress-SUMMARY.md` 有条件通过 P1×4 已在此分支适配）

## 1. 内容

- `crates/wb_headless/tests/perf_regression.rs`（1917 行：15 单测 + 1 `#[ignore]` release harness；顶层 JSON 键 `outcomes` 对齐 `scripts/verify_v0.mjs::evaluatePerfThresholds`）；`docs/benchmarks/thresholds.json`（32 项 metrics，`source` 文件全部存在，`port_notes` 记录漂移）；`docs/I6_PERF_REGRESS_REPORT.md` + §11；Agent Note。
- **裁决记录（主进程 04:0x）**：合工具 + thresholds；`perf_regress` 当前 FAIL 为主要因旧基线（D-10 overflow-checks / CommandKind 15 变体 / GEN_VERSION=3）与共享机高负载（Load 80–100%），**不要求 `G.perf_regress` 绿**；基线等空载重测后刷新，不阻塞 V0。合并后 `verify_v0` 阶段 G `G.thresholds` 转 PASS，`G.perf_regress` 将如实显示 FAIL 直至空载重测/刷新基线（或 `fix/perf-spike` 降耗后按新口径）。

## 2. 门禁（ecfd0ba）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2364 passed / 0 failed / 16 ignored**（84 suites；日志 `tmp/recovery/train-w2-test-perfreg.log`；较上一合并 2349 → 2364 = +15 单测；ignored +1 = 需 release 的 `perf_regression_vs_thresholds`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

## 3. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`：`d2f0531..ecfd0ba HEAD -> main`、`[new tag] impl-i6-perf-regress-port-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `ecfd0ba41a209ff5ef54815abbc46ea06037d3b2` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/perf-regress-port` 已移除；分支 `feat/i6-perf-regress-port` 已 `branch -d`（was `6a0d3ea`）。
- 源分支 `feat/i6-perf-regress @ 036b4bd` 保留（branch-triage B：已被本分支取代）——待批清理。

## 5. 遗留

- 合并后 `verify_v0` 的 `G.perf_regress` 为 FAIL（旧基线+共享机负载）；需空载 release 重测并授权刷新 `thresholds.json` baseline/baseline_commit/profile/source（报告 §3 方案 a/b）。
- 合 `fix/perf-spike`（longrun 尖峰修复，release 512² p99 1.04 ms / 1024² 1.24 ms）后 `F.longrun` 可转 PASS。

## 6. 回滚

- `git -C game revert -m 1 ecfd0ba`；本地锚点 `d2f0531`。
