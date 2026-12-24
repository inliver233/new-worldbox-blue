# Agent Note: verify_v0 复测（game main `6ce60fb`）—— FAIL 组成换置：2 假 FAIL/假 PENDING + 1 真 FAIL（wb_app --soak）

Status: implemented

## Problem

`verify_v0` 基线 @`9dc0e00` 为 `overall=FAIL`（`F.longrun` p99 67.96 ms、`E.capture_compare` `--screenshot-script v0` 被拒、B/C/D/G 因 V0-08 未接线 PENDING）。合并 perf-spike / app-stack / T7 / T6b / app-soak / `fix/verify-v0-calibration` 后 main 到 `6ce60fb`（2550 passed），需重新实测：各检查是否转 PASS，剩余 FAIL/PENDING 哪些是真实缺口、哪些是 `verify_v0` 校准失配。

## Decision

在 detached worktree `verify-rerun @ 6ce60fb`（`CARGO_TARGET_DIR=E:\rust\target-verify-rerun`，release 二进制 2m13s；用后清理）实跑 `--skip-cargo`（run1）与全量含 cargo（run2），并做独立 release 探针（longrun ×3、soak 30/90 s、`perf_regression` harness）。结论：**`overall=FAIL`、exit 1 不变；run1 检查 PASS 8 / FAIL 3 / WARN 1 / PENDING 5 / SKIP 3；run2 PASS 11 / FAIL 3 / WARN 1 / PENDING 5**（A：fmt/clippy 0 warning/test 2550 passed）。核心判定：

- **实质 PENDING→PASS**：`B.scenario_run`（exit 0，19/19 断言 pass，hash `0x7bbc75138b2e4c94`，pop 35、births 63、deaths 14、powers 6/refused 2）、`B.first_minute`（13/13，hash `0x4c05532461850d52`）、`D.da06_assertion`/`D.save_artifact`（3 个 WBSV，5,739,189/5,739,189/2,206,658 B）/`D.preserved_state`（pop 35、events 905）、`E.baselines_present`/`E.baseline_validation`（10/10 规范基线）、`G.thresholds`（32 项 source 全在）、`F.longrun` FAIL→WARN（release 并发 p99 2.0122；独立空闲 release 3/3 **PASS** p99 0.82–0.91、p95 0.31–0.35、over 5、hash `0x22bce22297f4b708`）。
- **假 PENDING（B/G）**：`verify_v0.mjs:905-908` 运行期用 `/built-in scenario files/.test(help)` 覆盖静态 `real_scenario=true`；T7 port `4b2915a` 重写 `crates/wb_headless/src/cli.rs` USAGE 丢了该字样（`cli.rs:19/1142` 仍走 `run_real_scenario`）→ `scenario_runner_wired=false` → `detectLegacyRunner`（`verify_v0.mjs:1164`）直接 legacy；metrics 实据计数全 0（`detectLegacyRunner(...,{scenarioRunnerWired:true}).legacy=false`）。`G.budget` 随之为假 PENDING（反事实 FAIL：step p99 138 ms，含 bootstrap/存档/并发负载）。
- **假 FAIL（C.dual_run，新）**：hash/hash_raw/checkpoints/trace sha 一致，唯 events.jsonl sha 不同——6 条 `file_exists` 断言 detail 写入了各自 `--out` 路径 `…/run1/…` vs `…/run2/…`（`crates/wb_headless/src/scenario_runner.rs:909` `candidate.display()`）；归一后逐字节相等。
- **真 FAIL（E.capture_compare）**：`--screenshot-script v0` 已接受并成功采 10 张（release≡debug 逐字节一致），但入仓 `tests/screenshots/v0/` 仍是 `8190d5b` 旧渲染基线，`7ad0725` app-stack（真实资产+daynight 光照）后 10/10 超容差（03–10 changed 93.8–95.1%）；需重录（`feat/shots-rebaseline` worktree 在 6ce60fb 已就位，`INTEG-app-stack.md` §63/§83 已自注）。
- **真 FAIL（F.app_soak，新）**：`wb_app --soak 600` 已实现并实跑：release step p95 18.61 > 4、RSS 增长 144.3 > 128 MiB、fps p95 96.46、ticks 6086/6000、story_events 425,310；debug step p95 10.80、growth 86.2 WARN、ticks 5237/6000；独立 release 30/90 s 探针 step p95 4.28/4.95 随 story_events（6.6k→30k）增长 → `tick_story` 日志/调度线性增长（`wb_sim/src/story/mod.rs:474`）。
- **G.perf_regress**：`PERF_REGRESS_BRANCH='feat/i6-perf-regress'` 非 HEAD 祖先（实际并入的是 `feat/i6-perf-regress-port`：`55dedbe`/`ecfd0ba` 在祖先）→ 永久 PENDING；6ce60fb release harness 实跑 33 outcomes **31 pass / 2 regression / 11 noisy**（`wb_sim_command_sort_10k_ms` 1.25×、`wb_headless_cli_toy10k_wall_ms` 2.18×）。

## Alternatives considered

### 只跑 `--skip-cargo`，不跑全量含 cargo

`--skip-cargo` 已覆盖 B–G，且并发的其它 agent 构建使全量耗时 15m8s。但任务要求补 A 阶段 `cargo test --workspace` 实测（baseline 2262 passed），且全量路径验证 `verify_v0` 自身的 `cargo build -q -p wb_headless` 探测与 debug 二进制口径，故两轮都跑（run2 结果与 run1 判定逐项一致，仅性能绝对值受 profile 影响）。

### 把 `C.dual_run` 的 events.jsonl 差异判为确定性回归（真 FAIL）

sha256 确实不同。但逐行 diff 仅 6 条 `AssertionPassed.detail` 含各自 `--out` 绝对路径（run1/run2），hash、hash_raw、checkpoints、trace.jsonl sha 均一致，归一后两个 events.jsonl 逐字节相等；这是脚本输出路径而非世界状态。故判脚本/runner 口径问题（假 FAIL），不记确定性回归。

### 把 `F.app_soak` 的 FAIL 归因于并发负载或 debug profile 放过

run1 600 s 确有并发负载，但 run2（debug、负载较低）step p95 仍 10.80、growth 86.2 WARN、ticks 5237/6000；独立低负载 release 30/90 s 探针同样 step p95 > 4 且与 story_events 增长同向。故记真 FAIL（业务侧增长问题），绝对值待空闲机复测。

### 放宽截图容差或改 `LIMITS` 让 E 通过

不允许（校准报告明言不放宽 `LIMITS`）；且新鲜采集双跑逐字节一致，说明是基线过期而非渲染不稳定，正确解法是重录基线并同步 README 数字。

## Consequences

- **收益**：把 `verify_v0` 剩余 3 FAIL / 5 PENDING 拆成「2 个脚本校准假阴性（C、B/G）+ 1 个基线过期（E）+ 1 个真实性能/内存增长（F.app_soak）+ 1 个分支判据过时（G.perf_regress）」；给出可直接派单的修复点与行号（`verify_v0.mjs:905-908/1164`、`scenario_runner.rs:909`、`cli.rs` USAGE、`wb_sim/src/story/mod.rs:474`、`PERF_REGRESS_BRANCH`）。
- **代价与边界**：性能数字（600 s soak、longrun 并发 WARN、场景 step p99 138 ms）受共享机并发负载影响，绝对值待空闲机复测；run2 B–G 用 debug 二进制；`G.budget` 反事实为脚本外手算；未评估 `6ce60fb` 之后的 `790bd4c`。
- **触发重访的信号**：`tests/screenshots/v0/` 重录并合入后重跑 verify_v0（E 应 PASS）；`verify_v0` 校准或 `cli.rs` USAGE 修复后重跑（B/G.budget/C 应转 PASS）；`wb_app --soak` 降耗后复测 600 s；`thresholds.json` 基线刷新或 `feat/i6-perf-regress` 判据更新后重跑 harness。

## Verification

- `git -C game worktree add --detach ../game-worktrees/verify-rerun 6ce60fb`（dirty_files=0）；`cargo build --release -p wb_headless -p wb_app --locked` → Finished release in 2m13s（log `tmp/recovery/verify-rerun-build.log`）。
- `node scripts/verify_v0.mjs --skip-cargo --json --out tmp/recovery/verify-rerun-out --target-dir E:\rust\target-verify-rerun` → exit 1，duration_ms 659,131，PASS 8 / FAIL 3 / WARN 1 / PENDING 5 / SKIP 3（证据 `synthesis/qa/verify-v0-rerun-2026-12-21/v0_acceptance_skip_cargo.json`）。
- `node scripts/verify_v0.mjs --json --out tmp/recovery/verify-rerun-out-full --target-dir E:\rust\target-verify-rerun --timeout 1800` → exit 1，duration_ms 907,023，A.fmt 6,358 ms / A.clippy 23,490 ms（0 warning）/ A.test 249,862 ms（2550 passed / 0 failed / 16 ignored / 92 二进制）。
- `node scripts/verify_v0.mjs --self-test` → 38/38 pass。
- 探针：`longrun-release-{1,2,3}` 3/3 PASS；`soak30-release`/`soak90-release` FAIL（step p95 4.2768/4.9528）；`soak30-debug` PASS；`cargo test -p wb_headless --release --locked --test perf_regression -- --ignored --nocapture` → 31 pass / 2 regression（`perf_regress-6ce60fb.json`）。
- 清理：`git worktree remove game-worktrees/verify-rerun`、`rm -rf E:\rust\target-verify-rerun`。
