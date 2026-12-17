# patrol-e-tests-gates-r1 摘要（E 线：测试与门禁第一轮严格巡检）

- 报告：`synthesis/qa/patrol-e-tests-gates-r1.md`（≈8,500 中文字，含全量证据/行号/命令输出）。
- 受检快照：`game` @ `a74f142`（21:25，detached worktree `game-worktrees/patrol-e`，目标目录 `E:\rust\target-patrol-e`）；巡检期间 main 被并发推进至 `6164961`，数字以快照为准并附后续合并报告。
- 结果概览：**P0×3 / P1×4 / P2×9**。测试基线：1051 tests（1036 常规 + 15 doctest），`cargo test --workspace --locked` 1048 passed / 0 failed / 3 ignored（3 个 ignored 均为手写 bench），fmt exit 0，clippy `-D warnings` 0 warning；测试/生产 LOC 52.7%（43,368 / 82,338）；unsafe 0、dbg 0、FIXME 0；unwrap 28 / expect 14 / panic 1（生产粗计）。

## P0
1. **P0-E1 GitHub Actions `dependency-gate` 连续 14 次推送全红**（自 `1736fc8` 12:27Z 起 13 completed failure + 1 in_progress；`rustfmt/clippy/test/nextest-optional` 均 success）：① `ci.yml:223-224` 的 `forbid wb_net/wb_narrative` 用传递闭包命中 `wb_save→wb_world`，与合同 CRATE-11/12（允许直连 `wb_save`）冲突，本地按 `ci.yml:123-233` 原样复跑同样 FAIL ×2；② deps job 无 cache/无 `cargo fetch`，全新 runner `cargo tree --locked --offline` 报 `no matching package named blake3 found`（exit 101）。`game_merge_runbook.md:75-100` §5 只跑 fmt/clippy/test，13 份合并报告 0 份记录 deps/unsafe/CI 状态 → 合并全程在红 CI 上进行。
2. **P0-E2 `gen→sim→save→replay→load` 端到端 0 自动化测试**：`wb_headless` 唯一 `impl SimDriver` 是 `toy.rs:126` 的 ToyDriver（`cli.rs:669`、`runner.rs:541` 自述 placeholder），CLI 无 `TESTING.md` §5.3 列的 `replay`/`validate-content`/`gen`；`wb_save` 用 `TestSim` 桩，`wb_sim/tests/pipeline_smoke.rs` 用闭包，`wb_world::worldgen` 在 wb_world 之外 0 调用者。GATE-03/05/06/15、DA-01…11 均未验证。
3. **P0-E3 `verify_all.mjs` 对 game 仓 0 检查且可静默通过**：`grep -ic game` = 0；gate 仅 `fail===0`（:1056/:1090），WARN/SKIP 不阻断，`npx/tsx` 缺失时 9 个 notes 项记 SKIP 仍可 PASS；实跑 #1（13:22Z）FAIL 2 项（impl_tasks 表头、I-09 verdict），并发修复后 #2（13:55Z）24 PASS/0 FAIL/4 WARN。

## P1
- **P1-E1** `docs/TESTING.md` v1.1 漂移（命令不存在、零依赖表述过时、tests/common|fixtures|golden 未落地、命名约定执行率 ~45%）。
- **P1-E2** 性能回归 harness（`feat/i6-perf-regress` @ `943909c`，`perf_regression.rs` 1509 行 + `thresholds.json` 32 指标）未合并、默认 `#[ignore]`、无 CI/合并门禁调用；wb_core/wb_path/wb_sim 仅单文件 3 次进程内中位；`PERF_BUDGET.md` GAP-P18「wb_headless bench 不存在」已过时（存在但为 ToyDriver 占位）。
- **P1-E3** 合并 runbook/报告门禁清单缺 deps、unsafe 扫描、CI 绿、bench 回归四项（P0-E1 的制度根因）。
- **P1-E4** 确定性/金值缺口：无真实内核 1T vs 8T、CI 仅 ubuntu（无 L2 跨平台）、`wb_world` 生成金值未钉进测试（0 个 64-hex，仅 results/*.txt）、无真实 sim 存读续跑 100 tick 等价（GATE-05）。

## P2
- 命名漂移（仅 ~45% 带 `t#_` 前缀）；慢测试 `t22_invariants_ten_seeds` 8.7–11.7 s 未 ignored；16/24 个 `#[allow]` 无 reason；TODO 71（41 个 `TODO(v0.3)` + 24 个 `TODO(merge)`）；`wb_sim`/`wb_narrative` 的 `examples/bench.rs` 重名致 `bench.exe` collision 告警；生产 panic-prone 计数基线待与 D 线对齐；测试 helper 重复（`wb_data` 的 `load_main/data_dir` 各 4 份、无 tests/common）；CI 治理（仅 ubuntu、nextest 永久非阻断、deny/audit/machete 未启用、无 schedule）；verify_all WARN 积压 4 条且磁盘状态报告过时（12:48Z）。

## Top 5 立即补项
1. 修 CI deps job（`cargo fetch`/缓存 + forbid 口径改直接依赖），并把 deps/unsafe/CI 绿写入 runbook §5 与报告模板。
2. 跨 crate e2e：`generate(512,7) → 100 tick → SaveBuilder → SaveReader → 续跑 100 tick` 断言 `world_hash` 逐字节一致；`wb_headless` 加 RealDriver 与 `replay`/`validate-content`。
3. 合并 `feat/i6-perf-regress` 并接 CI bench 回归（先非阻断观察再转阻断/nightly），同步 GAP-P18/GATE-09 文档。
4. 补 `wb_world/tests/gen_golden.rs`（≥3 个 `content_hash` 钉值）、`wb_save` 真实 sim 续跑测试、windows+ubuntu L2 矩阵。
5. `verify_all.mjs` 新增 `game.*` 检查（fmt/clippy/test/deps/unsafe/ci_status/perf_regress/bench_artifacts/golden，伪代码见报告 §7.2）并把必需项 SKIP 升级为 FAIL。

## 复检要点
- GitHub Actions `new-worldbox-game` main 最新 run success（含 dependency-gate）；runbook §2/§5/§9 与 merge 报告含门禁矩阵；`verify_all --no-write --json` gate PASS 且 SKIP=0、SKIP→FAIL 策略生效；测试数 ≥1276 且 failed=0；ignored 全在 bench/GPU 白名单；unsafe=0、dbg=0、FIXME=0、无 reason 的 allow=0；`bench.exe` collision 消失；e2e 测试与金值测试存在并绿；`TESTING.md` 与 CLI/CI 一致。
