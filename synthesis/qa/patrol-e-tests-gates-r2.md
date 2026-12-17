# patrol-e-tests-gates-r2 — 测试与门禁第二轮只读巡检

> 任务：`patrol-e-tests-gates-r2`（常设巡检 E 线：测试与门禁，第二轮复检 + 新问题发现）。
> 仓库：`E:/新worldbox项目调查/game`（**只读**，未改任何文件/未 commit/未 push；测试与构建均在 `git archive` 导出的仓库外快照 `E:/rust/patrol-e2-out/snap53/` 上执行，`CARGO_TARGET_DIR=E:\rust\target-patrol-e2`）；文档仓 `E:/新worldbox项目调查/参考项目`（仅写本报告、`-SUMMARY.md` 与可选的 `INBOX.md` 条目）。
> 工具链：rustc/cargo 1.100.1、node v24.11.1（Windows 11 + Git Bash）。**未联网**，GitHub Actions 在线状态不可直接查看，CI 结论来自 workflow 静态检查 + 本地等价复跑。
> 快照口径（**巡检期间 main 被并发推进 2 次，必须分开读**）：
> - **S1 `53b5d43`**（2026-12-17 23:23:34，merge feat/arch-sim-composition-root）——进入巡检时的 main HEAD；
> - **S2 `1f5be7e`**（23:39 前后，merge `fix/patrol-e-ci`，见 `synthesis/ops/merge-fix-patrol-e-ci-2026-12-17.md`）——**最后一个通过全部门禁的绿色快照**；
> - **S3 `96a9a4a`**（23:47 前后，merge `feat/i6-powers-handlers`）——截稿时（23:55）的 main HEAD，**编译失败（新 P0）**。
> - 巡检窗口内另观测到：23:38 左右 main 工作区曾处于 `fix/patrol-e-ci` 的合并中态（`crates/wb_path/src/flow.rs` 出现 `UU` 冲突标记，我的一次编译因 `encountered diff marker` 失败）；`v0-05-session-bootstrap` 曾试合 `4a61c4c` 后 `reset --hard 53b5d43` 撤回（与 `merge-fix-patrol-e-ci-2026-12-17.md` §6 及 A 线 INBOX 记录一致）。因此本轮所有测试数字均以 `git archive` 干净快照为准，不引用工作区瞬态结果。

## 0. 结论速览

1. **首轮 P0×3 复核**：**已修 1（P0-E1 CI dependency-gate 红）／部分修 1（P0-E2 端到端与真实驱动）／仍开 1（P0-E3 verify_all 不检 game、SKIP 不阻断）**。
2. **首轮 P1×4 复核**：**基本关闭 1（P1-E1 TESTING 漂移，v1.2 已入 main，残留 2 处小过时）／部分修 1（P1-E4 gen_golden + 真实续跑已补，1T vs 8T 与跨平台 L2 仍缺）／仍开 2（P1-E2 性能回归 harness 未合、P1-E3 合并 runbook 门禁矩阵未更新）**。
3. **首轮 P2×9 复核**：已修 3（慢测 t22 拆分、allow reason 批补、bench.exe 重名——均已随 `1f5be7e` 入 main）；部分 1（CI 治理：trigger/schedule/concurrency/nightly-ignored 已加，跨平台/nextest 转正/deny/machete 未做）；仍在 5（命名前缀、TODO、测试 helper 重复、panic 基线、verify_all WARN 积压/状态报告过时）；其中 **allow reason 出现回退**：新合入代码又带进 9 处无 reason 的 `#[allow]`。
4. **新发现：P0×1 / P1×6 / P2×10**。
   - **P0-R2-1**：main `96a9a4a`（merge feat/i6-powers-handlers）**无法编译**——`wb_sim` 6 个编译错误（`crates/wb_sim/src/session/host.rs` 的 `impl PowerHandler for SimSession` 仍按旧 `wb_api::power` 签名，`Resolution`/`PowerEffects` 被当单元值用、`apply` 签名不匹配、`SimSession` 不 `Sync`、`PowerPreview` 缺字段；`session/tick.rs:350` 同因）。`cargo test` 与 `cargo clippy -D warnings` 均 exit 101（fmt exit 0）。这是**语义合并冲突**（powers 分支改 `wb_api::power`，arch-sim 分支在 `host.rs` 实现旧 trait；两分支文本不冲突、git 自动合并后无人跑合并后编译/测试）。合并报告目录 `synthesis/ops/` 也尚无 `merge-i6-powers-handlers-*.md`。
   - **P1-R2-1**：**D44（wb_app 可依赖下层 wb_world/wb_sim/wb_save/wb_data/wb_path/wb_api/wb_core/wb_render/wb_headless）未同步进三套门禁配置**——`game/scripts/check_deps_gate.sh`（`A["wb_app"]` 仍为旧 R0 8 项）、`参考项目/workspace/scripts/check_layering.mjs`（`ALLOWED_INTERNAL.wb_app` 同缺 4 项，且 `FORBIDDEN_TRANSITIVE.wb_app` 正则禁止 `wb_headless`）、`i0-verify-entry` 的 `scripts/verify.config.json`（同缺）。`feat/i5-first-screen @ e41b7fb` 已给 `wb_app` 增加 `wb_world/wb_sim/wb_save` 直接依赖，**一旦合并：CI dependency-gate 与 check_layering LAY-DEP-01（P0）会再次变红**。
   - **P1-R2-2**：`feat/i0-verify-entry @ a4889f6`（`scripts/verify.mjs` 1288 行 + `verify.config.json`，未合 main）存在重定基/语义缺口：其重写的 `ci.yml` stage-02 只跑 `cargo test --workspace --locked`，**会丢掉当前 ci.yml 的 `full_stack -- --ignored` 重活步骤**；fast 模式 7 阶段里 3 个自动 SKIP 仍 exit 0（PASS=4/SKIP=3）；`docs` 阶段基线 FAIL（见 P1-R2-5）；GATE-02 由 verify.mjs 与 `check_deps_gate.sh` 两套实现维护（漂移风险）；`perf-regress` 阶段只探测 `scripts/perf_regress.*` / `tools/perf_regress.*`，**不识别 `crates/wb_headless/tests/perf_regression.rs`**。
   - **P1-R2-3**：`feat/i6-perf-regress @ 036b4bd`（`perf_regression.rs` 15 个测试 / 3 ignored、`docs/benchmarks/thresholds.json` 32 指标）仍未合 main；main 无 `docs/benchmarks/`、无 perf CI job；首轮 P1-E2 原样未闭。
   - **P1-R2-4**：确定性/金值余项：真实内核 **1T vs 8T 线程确定性测试仍缺失**（`threads` 相关断言只在 ToyDriver 的 CLI 测试 `cli_scenario_threads_accepted_and_do_not_change_hash`）；CI 仍仅 ubuntu（L2 跨平台缺）；`wb_headless` 仍无 `replay`/`validate-content`/`gen`/`longrun`/`fault`（只有 `scenario/bench/gen-progress/list/version/help`）；`bench` 固定 `run_bench::<ToyDriver>`。
   - **P1-R2-5**：`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` 在 `1f5be7e` **exit 101**（`crates/wb_core/src/sys.rs:211` `rustdoc::redundant-explicit-links`："[`mix64`](crate::hash::mix64)" → remove explicit link target）→ `verify_all --with-cargo` 的 `cargo.doc` 必 FAIL；`i0 verify.mjs` 的 `docs` 阶段同样。
   - **P1-R2-6**：合并制度仍缺硬门禁：`synthesis/ops/game_merge_runbook.md` 搜索不到 `check_deps_gate` / `check_unsafe_scan` / 门禁矩阵要求（P1-E3 未改）；`merge-fix-patrol-e-ci-2026-12-17.md` 虽记录了 fmt/clippy/test/deps/unsafe，但没有 CI run 状态，且随后 `96a9a4a` 在 main 编译红的状态下进入 main 并（按报告口径）已推送——说明「合并后、推送前必须跑通 cargo test/clippy」尚未成为自动/强制步骤。
5. **最后绿色快照 `1f5be7e` 实测**：`cargo test --workspace --locked --no-fail-fast` = **1701 passed / 0 failed / 12 ignored**（57 个 result 行，增量 71 s）；`cargo fmt --all -- --check` exit 0；`cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0（0 warning、0 collision）；`bash scripts/check_deps_gate.sh` exit 0（1 s）；`bash scripts/check_unsafe_scan.sh` exit 0；`cargo test -p wb_headless --test full_stack --locked -- --ignored` = 2 passed / 1.27 s（t15/t16 本地很快）；`node workspace/scripts/verify_all.mjs --fast --no-write --json` = total 36 / PASS 25 / FAIL 0 / WARN 1 / SKIP 10 → gate PASS；`node workspace/scripts/check_layering.mjs --json` = P0 0 / WARN 71。

---

## 1. 首轮问题复核（P0×3 / P1×4 / P2×9 逐条）

### 1.1 P0

| 首轮编号 | 问题 | 现状 | 证据（本机实测/文件） | 残余 |
|---|---|---|---|---|
| P0-E1 | CI `dependency-gate` 连续 14 次红（forbid 误伤合法链 + `--offline` 无缓存） | **已修（main `1f5be7e`）** | `.github/workflows/ci.yml` deps job 现有 `Swatinem/rust-cache@v2`、改调 `bash scripts/check_deps_gate.sh` 与 `bash scripts/check_unsafe_scan.sh`、`cargo tree --locked` 去 `--offline`；`wb_net`/`wb_narrative` 不再 forbid `wb_world`。`bash scripts/check_deps_gate.sh` 实测 **exit 0，1 s**："依赖门禁通过：13 active + wb_script 保留未创建；normal 白名单 19 包、dev 空"。`merge-fix-patrol-e-ci-2026-12-17.md` §4 记录 push `1f5be7e` + tag `impl-fix-patrol-e-ci-v1` + 远端一致 | 在线 Actions run 未验（无网）；**D44 漂移（P1-R2-1）可能让依赖门禁再次变红** |
| P0-E2 | `gen→sim→save→replay→load` 端到端 0 自动化测试（唯一 SimDriver=ToyDriver） | **部分已修** | `53b5d43`：`wb_api::sim::SimDriver` 上移 + `wb_headless::RealDriver`（`real_driver.rs:109`）+ CLI `--driver toy|sim|real`（`real` 归一为 `sim`）；`wb_headless/tests/`：`full_stack.rs` 16+2 ignored（PipelineSim 真实链路，t01–t18：worldgen→save roundtrip、2000 tick 双实例、400+400 存读续跑、NWRP 1000 tick replay verify、篡改检测、hash cadence…）、`sim_driver.rs` 6（`SimSession` 保存/恢复续跑、损坏拒载、真实驱动确定性、CLI 512²×2tick `--driver sim`）、`v0_scenarios.rs` 12、`powers_world_hash.rs`（96a9a4a 新增 2）；`wb_sim/tests/session_root.rs` 21（`SimSession` 是 composition root、`save_restore_continue_matches_continuous_run` 等）；`wb_world/tests/gen_golden.rs` 2+1 ignored | CLI 仍无 `replay`/`validate-content`/`gen`/`longrun`/`fault`（HB-067）；`bench` 仍 `run_bench::<ToyDriver>`（cli.rs:958），version 固定打印 `ToyDriver::driver_name()`；`full_stack` 仍自建 `PipelineSim`（与本尊 `SimSession` 并行两套链路）；`feat/i6-realdriver` 分支仍列未合（其能力已被 arch-sim 覆盖一部分） |
| P0-E3 | `verify_all.mjs` 对 game 仓 0 检查且 SKIP 不阻断 | **仍 OPEN（部分缓解）** | `workspace/scripts/verify_all.mjs`：check 总数 36；gate = `totals.fail === 0 ? "PASS" : "FAIL"`、`process.exit(totals.fail > 0 ? 1 : 0)`（WARN/SKIP 永不阻断）；`cargo.fmt/clippy/test/doc` 默认 SKIP（仅 `--with-cargo` 开）；无 `game.deps_gate`/`game.unsafe`/`game.ci_status`/`game.perf_regress_ready`/`game.golden` 检查。本轮实跑 `--fast --no-write --json`：**PASS 25 / FAIL 0 / WARN 1 / SKIP 10 → gate PASS**（SKIP 含 3 notes archived、audit.reports、audit.deep、links_spotcheck、cargo×4） | H-16 仍 FIXING；HB-059（必需项 SKIP→FAIL/`PASS_WITH_SKIP`/WARN 预算）与 HB-065（ci_status/perf/golden 检查）未做；`--with-cargo` 因 rustdoc 红无法过（P1-R2-5） |

### 1.2 P1

| 首轮编号 | 问题 | 现状 | 证据 |
|---|---|---|---|
| P1-E1 | `docs/TESTING.md` v1.1 漂移 | **基本关闭** | main 已为 **v1.2**（`1f5be7e`）：顶部"实现现状"改写（serde/ron/blake3、bevy_view optional、约 1280+ 测试）、§5.3 `[现行]/[规划]` 标注、§7.1「现行门禁实况」（CI jobs/触发/并发/本地合并门禁/已知缺口）。**残留 P2**：§7.1 已知缺口仍写"wb_headless 目前仅 `scenario|bench|list|version|help`（驱动为 ToyDriver 占位）"——现已含 `gen-progress` 与 `RealDriver/--driver sim`；测试数 1701 远超"约 1280+" |
| P1-E2 | 性能回归 harness 未合并/未接 CI | **仍 OPEN** | main 无 `crates/wb_headless/tests/perf_regression.rs`、无 `docs/benchmarks/thresholds.json`；`git show 036b4bd:...` 显示 15 `#[test]` / 3 `#[ignore]`、32 个 `"name"` 指标；`feat/i6-perf-regress @ 036b4bd` 在 `git branch --no-merged main` 中；ci.yml 无 perf job；`check_layering`/`verify_all` 不检查；i0 verify.mjs 的 perf-regress 阶段探测路径不匹配（P1-R2-2） |
| P1-E3 | 合并 runbook/报告门禁缺 deps/unsafe/CI/bench | **仍 OPEN** | `synthesis/ops/game_merge_runbook.md` grep `check_deps_gate|check_unsafe_scan|门禁矩阵|CI 最新` 无命中；`merge-m1-gen-spinup-preview`/`merge-v0-slice-scenarios` 报告无 deps/unsafe/CI 字段；`merge-fix-patrol-e-ci` 报告有 fmt/clippy/test/deps/unsafe，但无 CI 最新 run 状态；**`96a9a4a` 编译红仍进 main 说明合并后编译/测试闸门未强制** |
| P1-E4 | 确定性/金值缺口（1T vs 8T、跨平台 L2、worldgen 金值、真实续跑） | **部分已修** | 已补：`crates/wb_world/tests/gen_golden.rs` 钉 3 组 `content_hash`/`world_hash_draft`/`step_hashes[0|16]`/`header`/`content_hash_world` 复算（512/135、1024/3271 默认；2048/8191 `#[ignore]`，实测默认 2 passed 0.90 s）；真实续跑：`session_root::save_restore_continue_matches_continuous_run`、`sim_driver::save_load_bytes_roundtrip_and_continue`、`real_driver_session_can_be_saved_and_restored`。**仍缺**：真实内核 1T vs 8T（grep `threads` 于 `full_stack.rs`/`sim_driver.rs`/`wb_sim/tests` 0 命中；`cli.rs:437` 用默认 toy 驱动）；CI 仅 ubuntu；`wb_headless replay` 不存在 |

### 1.3 P2（9 项）

| 首轮编号/项 | 现状 | 证据 |
|---|---|---|
| P2-E1 命名前缀 ~45% | **仍在，略升** | 静态统计 `#[test]` 函数 1728 个，带 `tN_`/`cli_`/`real_driver_`/`save_load_`/`session_`/`simulation_`/`power_` 前缀 923 = **53.4%** |
| P2-E2 慢测 `t22` 8.7–11.7 s | **已修** | `wb_world/src/gen/tests.rs:1181` `t22b_invariants_2048_seed` `#[ignore = "slow: 2048x2048 seed 8191 (~6 s); …"]`；`1f5be7e` wb_world lib 254 passed / 2 ignored，**4.83 s**（S1 `53b5d43` 为 8.10 s） |
| P2-E3 `#[allow]` 缺 reason | **批补已入 main，但新代码回退 9 处** | `check_layering`：allow_attr=42（生产 41）；脚本检查 42 处中 **9 处近邻无 reason**：`wb_api/src/sim.rs:200`、`wb_headless/src/gen_progress.rs:368`、`wb_net/src/wire.rs:222`、`wb_render/src/atlas/palette.rs:111`、`wb_sim/src/session/host.rs:1198`、`wb_sim/src/wx/hazard.rs:651`、`wb_sim/src/wx/weather.rs:349,1630`、`wb_world/src/gen/bench.rs:508`（fix/patrol-e-ci 当时 25 处全补，但后续合入未执行「新增零容忍」） |
| P2-E4 TODO 71 | **仍在（73）** | `check_layering` todo_comments=73，todo_v03=41 |
| P2-E5 `bench.exe` 重名 | **已修** | S1 `53b5d43` 有 3 方 collision（wb_sim/wb_narrative/wb_net 均 `examples/bench.rs`）；S2 `1f5be7e` 重命名 `bench_sim.rs`/`bench_narrative.rs` 后 clippy 日志 `output filename collision` = **0**；注意 `crates/wb_net/examples/bench.rs` 仍在（现在是唯一 `bench` target，未再冲突） |
| P2-E6 生产 panic-prone 基线 | **仍在且上涨** | `check_layering`（`1f5be7e`）：unwrap=10 / expect=80 / panic=2 / unreachable=5（`1f5be7e` 与 `53b5d43` 同为 10/80；早先 `46f4fda` 健康巡检记 2/18）。按 crate：wb_world 8 unwrap+62 expect（含 `_tests.rs` 误计，见 A 线「check_layering 误计 `*_tests.rs` 致 wb_world panic 面 6→75 假涨」）、wb_mod 5 expect、wb_narrative 4 expect、wb_sim 2 expect+1 panic（`ai/step.rs:331`）、wb_data 1 unwrap+2 expect、wb_path 1 unwrap+1 expect、wb_save 2 expect、wb_core 1 expect `blake3.rs:303`、wb_render 1 expect `atlas/palette.rs:745`。**H-11 仍 OPEN**，且新模块（atlas/wx/session）继续带进 expect/unwrap |
| P2-E7 测试 helper 重复 | **仍在** | `wb_data/tests/{hash_and_dsl,index_match,patch_and_content,pipeline}.rs` 各复制 `data_dir()`+`load_main()`（4 份）；`wb_headless/tests/{cli,sim_driver}.rs` 各复制 `tmp_dir` 逻辑；无 `tests/common`/`wb_testkit`（HB-060 OPEN） |
| P2-E8 CI 治理 | **部分已修** | 新 ci.yml：`on: push[main]/pull_request/workflow_dispatch/schedule(0 19 * * * UTC)`、`concurrency`（PR cancel-in-progress）、2 个 nightly job（`nightly-ignored`）。**仍缺**：只 ubuntu、nextest-optional `continue-on-error: true`、无 deny/audit/machete、无 bevy_view 编译 job、无 cargo doc job、无 perf job、无 windows matrix（i0 分支的 stage-09 matrix 未合且 `continue-on-error: true`） |
| P2-E9 verify_all WARN 积压/状态文件过时 | **仍在** | `--fast` 唯一 WARN：`arch.layering`「P0=0 WARN=71」（WARN 从 r1/健康巡检的 65 升到 71）；`synthesis/qa/VERIFY_ALL_STATUS.md` 仍为 `2026-12-17T14:50Z` 的 full 快照（36 total/29 PASS/3 WARN/4 SKIP），未随 main 刷新；`synthesis/ops/game_merge_status.md` 最新仍记 `3d59423`（落后 3 次合并） |

---

## 2. 当前测试盘点

### 2.1 三个快照的实测总表

| 快照 | 命令 | 结果 | 耗时 | 说明 |
|---|---|---|---|---|
| S1 `53b5d43` | `cargo test --workspace --locked --no-fail-fast` | **1699 passed / 0 failed / 10 ignored**（56 result 行） | 132 s（冷编译后首跑） | 干净 archive 快照；含 doctests 21 |
| S2 `1f5be7e` | 同上 | **1701 passed / 0 failed / 12 ignored**（57 result 行） | 71 s 增量（约 37 s 编译 + 34 s 运行） | +2 passed（gen_golden 512/1024）、+2 ignored（gen_golden 2048、t22b 拆分后的 2048 不变量）；与 `merge-fix-patrol-e-ci` 报告 1701/0/12 口径一致 |
| S2 `1f5be7e` | `cargo fmt --all -- --check` | exit 0 | 4 s | — |
| S2 `1f5be7e` | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0，0 warning，0 collision | 13 s | — |
| S2 `1f5be7e` | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 101**，1 error（`wb_core/src/sys.rs:211`），1 crate 文档未生成 | 1 s | 见 P1-R2-5 |
| S2 `1f5be7e` | `cargo test -p wb_headless --test full_stack --locked -- --ignored --nocapture` | **2 passed / 0 failed**（t15/t16） | 1.27 s | t15：1024² seed 3271 gen 885.8 ms / save 4,828,954 B 53.2 ms / load 185.1 ms；t16：2×10,000 tick 785.4 ms（0.0393 ms/tick/instance） |
| S2 `1f5be7e` | `bash scripts/check_deps_gate.sh` / `check_unsafe_scan.sh` | exit 0（1 s）/ exit 0 | — | 依赖门禁脚本未带 `--offline`，依赖本机已热 registry 缓存，1 s 通过 |
| S3 `96a9a4a` | `cargo test --workspace --locked` / `cargo clippy … -D warnings` / `cargo fmt --check` | **exit 101（编译失败）** / **exit 101** / exit 0 | 37 s / 22 s / 11 s | `wb_sim` 6 个错误，见 P0-R2-1 |
| 文档仓 `1f5be7e` | `node workspace/scripts/verify_all.mjs --fast --no-write --json` | total 36 / PASS 25 / FAIL 0 / WARN 1 / SKIP 10 → **gate PASS**，exit 0 | ~30 s | WARN=`arch.layering`（P0=0 WARN=71）；SKIP 10 |
| 文档仓 `1f5be7e` | `node workspace/scripts/check_layering.mjs --json` | P0=0 WARN=71 exit 0；unsafe=0；unwrap=10 expect=80 panic=2；allow=42；todo=73；dupTypes=36(watchlist 29)；oversized=89(hard 35)；hollow=8；pub_lines=10642；files=261；loc=201,273 / prod 166,674；static tests=1366 / ignored=14 | ~35 s | `game_head=1f5be7e`、`game_dirty=false`；注意这是 `check_layering.mjs` 静态扫描口径（含 `*_tests.rs` 误计风险），与 cargo 运行口径不同 |

### 2.2 每 crate 测试数 / ignored / 慢测 / 覆盖率估算（S2 `1f5be7e`）

> "运行时"列为 `cargo test` 实际结果（passed + ignored，含 doctest）；"prod LOC"取 `check_layering.mjs --json` 的 `metrics.crates[*].prod_loc`（静态口径）；"密度"= 运行时测试总数 /（prod_loc/1000），仅作为覆盖率的粗略代理（仓库无 cargo-llvm-cov 基线，HB-068）。

| crate | 运行时 passed | ignored | 运行时测试总数 | prod LOC | 密度(测试/千行) | 慢测/备注（本机） |
|---|---:|---:|---:|---:|---:|---|
| wb_core | 148 + 8 doc = 156 | 1 | 157 | 7,813 | 20.1 | lib 0.01 s；ignored=`blake3::tests::bench_blake3_throughput`（手写 bench） |
| wb_api | 15 + 1 = 16 | 0 | 16 | 2,394 | 6.7 | 含 `size_report` 1；无行为测试（类型/契约层） |
| wb_data | 75 + 1 doc = 76 | 0 | 76 | 12,477 | 6.1 | lib 19 / content_pack 3（101 物种）/ pipeline 20 / index_match 12 / hash_and_dsl 9 / patch_and_content 8 / registry_auras 4 |
| wb_world | 278（254 lib+5 property+10 terrain+2 gen_golden+7 doc） | 3 | 281 | 24,788 | 11.3 | lib **4.83 s**（t22 十种子等）；ignored：`t22b` 2048²、`gen_golden` 2048²、`edit::bench`；gen_golden 默认 0.90 s |
| wb_path | 67 | 0 | 67 | 7,184 | 9.3 | <1 s |
| wb_mod | 73（21+13+9+30） | 0 | 73 | 7,879 | 9.3 | overlay_pipeline 0.84 s |
| wb_render | 185 + 1 doc = 186 | 1 | 187 | 23,986 | 7.8 | lib 0.01 s；atlas 106 个测试；ignored=`audio::bench`（唯一 audio 基准） |
| wb_sim | 393（371 lib+1 smoke+21 session_root） | 4 | 397 | 42,858 | 9.3 | lib **3.27 s**；wx 内 39 个测试；ignored=econ/poli/story/wx 4 个手写 bench；`session_root` 21（SimSession 组合根）；`bootstrap.rs` 当前不在 main（v0-05 未合） |
| wb_save | 128（115 lib+10 save_contract+3 doc） | 1 | 129 | 10,615 | 12.2 | save_contract 0.88 s；ignored=`timeline::bench` |
| wb_net | 99（76+13 lockstep+10 wire） | 0 | 99 | 9,385 | 10.5 | — |
| wb_narrative | 89（28+61） | 0 | 89 | 5,775 | 15.4 | narrative.rs 2,156 行 |
| wb_headless | 134（66 lib+33 cli+16 full_stack+6 sim_driver+12 v0+1 doc） | 2 | 136 | 10,656 | 12.8 | full_stack 0.94 s、cli 2.49 s；ignored=t15/t16 heavy（CI 显式跑） |
| wb_app | 6（lib） | 0（默认） | 6 | 864 | 6.9 | `screenshot_regression.rs` 整文件 `#[cfg(feature="bevy_view")]`，默认 **0 tests**（含 1 个 `#[ignore]` GPU 测试）；仅 DemoWorld/smoke，无真实装配测试 |
| **合计** | **1701** | **12** | **1713** | **166,674** | **10.3** | 另 doctest 21 个（8+1+1+1+3+7） |

> 与 r1（`a74f142`，1051 tests / 1048 passed / 3 ignored）相比：测试数 +65%、ignore 3→12（全是 bench/heavy/GPU 且全部带理由）；慢测 t22 拆分后默认套件在 S2 增量运行 71 s（其中编译 ~37 s）。

### 2.3 `#[ignore]` 清单与理由核对（12 条运行态 + 1 条 cfg-gated）

| # | 位置 | 测试 | 理由（原文要点） | 是否被 CI 执行 |
|---:|---|---|---|---|
| 1 | `wb_core/src/blake3.rs:1317` | `bench_blake3_throughput` | 性能基准：`--release --lib bench_blake3 -- --ignored` | ❌ 无（nightly-ignored 只跑 wb_world） |
| 2 | `wb_render/src/audio/bench.rs:324` | audio bench | 手动 microbench | ❌ 无 |
| 3 | `wb_save/src/timeline/bench.rs:420` | `bench_timeline_run` | benchmark；`--exact` | ❌ 无 |
| 4–7 | `wb_sim/src/{econ,poli,story,wx}/bench.rs` | 4 个 bench | 手动 release bench（poli 需 `POLI_BENCH_RUN=1..3`） | ❌ 无 |
| 8 | `wb_world/src/edit/bench.rs:288` | `bench_edit_suite` | benchmark | ✅ nightly-ignored（`cargo test -p wb_world -- --ignored`） |
| 9 | `wb_world/src/gen/tests.rs:1181` | `t22b_invariants_2048_seed` | slow: 2048² seed 8191 (~6 s) | ✅ nightly-ignored |
| 10 | `wb_world/tests/gen_golden.rs:80` | `t3_gen_golden_2048_continent_seed_8191` | slow: 2048² worldgen (~6 s) | ✅ nightly-ignored |
| 11–12 | `wb_headless/tests/full_stack.rs:1959,2010` | `t15_heavy_1024_worldgen_save_roundtrip`、`t16_heavy_10000_ticks_dual_instance` | heavy | ✅ CI `test` job 第二步 `-- --ignored`（本地 1.27 s） |
| 13（cfg-gated） | `wb_app/tests/screenshot_regression.rs:16` | `t0_app_screenshot_matches_committed_baseline` | requires GPU/window（bevy_view） | ❌ 无（连编译都不进默认 feature） |

**结论**：所有 `#[ignore]` 都带 reason（12/12 + 1 cfg-gated），符合 GR-44 的"理由"部分；**但 10 个 bench/microbench 类 ignored 在 CI（含 nightly）没有任何执行入口**——nightly-ignored 仅覆盖 `wb_world` 的 3 条。`#[test]` 静态计数 1693（与运行时 1692 非 doctest 测试基本吻合，差 1 为 cfg-gated screenshot）；`#[ignore =` 属性 13 个，与运行态 12 + cfg-gated 1 一致。

### 2.4 e2e / 确定性 / 边界覆盖现状（按新合入模块）

- **端到端链路**：`full_stack.rs`（16 默认 + 2 heavy）用 `PipelineSim` 覆盖 gen→world→save→load→replay→hash（t01–t18，含 NWRP 回放哈希链、单字节篡改拒载、400+400 续跑、M-08-2 hash cadence）；`wb_sim/tests/session_root.rs` 21 个用**真实组合根 `wb_sim::session::SimSession`**（`new/step/apply_command/power_handler/view_source/hook_host/save_section_provider/save_restore_continue/budget_exhaustion` 等）；`wb_headless/tests/sim_driver.rs` 6 个覆盖 `RealDriver` 与 `SimSession` 存档往返、CLI `--driver sim|real` 512²×2tick 确定性与 `toy` 兼容；`powers_world_hash.rs`（`96a9a4a` 新增，2 个，当前因编译红无法运行）；`v0_scenarios.rs` 12 个覆盖 ScenarioFile 严格解析/往返/断言求值：dry-run on toy 诚实报 pending。**注意仍存在两套链路**：`full_stack` 的 `PipelineSim` 与 `SimSession` 并行（H-07/架构债），新增 `SimSession` 行为未全部纳入 full_stack 的 gen/replay 级 e2e。
- **确定性**：双实例逐 tick 一致（`full_stack::t05`、`t16` heavy、`session_root::step_advances_and_is_deterministic_across_two_instances/deterministic_400_ticks_with_cadence`、`real_driver_deterministic_two_instances`）；gen_golden 3 个 content_hash 钉值；`save_restore_continue_matches_continuous_run`；篡改/损坏：`t08`、`t10`、`save_load_file_roundtrip_and_corrupt_rejection`、`corrupt_or_empty_payload_is_rejected`。**缺**：真实内核线程数 1 vs 8（GATE-03）、`wb_headless replay --compare-threads/--compare-batch`、跨平台 L2。
- **内容/新模块**：`wb_data` content_pack 3（101 物种零错误、Q12 原值、prey_of 逆向无环）+ registry_auras 4；`wb_sim::wx` 39 个单测 + 1 ignored bench；`wb_render::atlas` 106 个单测；`wb_net` 99；`wb_save` 126（含 115 lib + 10 save_contract + 1 ignored bench，含 timeline/Keyframe/Scrubber）；`wb_mod` 73；`wb_world::gen` 37 个 mod 测试 + gen_golden + property 5 + terrain_contract 10；`gen_progress` 6。
- **边界/健壮性**：`wb_save` 的 fuzz 式变异/截断（HB-044）未见新增文件名（save_contract 10 个，未见 `fuzz_style.rs`）；`wb_headless` 解析器深度上限（D-01 回归 `cli_deep_nested_scenario_file_exits_1_without_stack_overflow`、`cli_oversized_scenario_file_is_rejected`）已覆盖；`--threads/--batch` 上界（D-09）已覆盖。
- **flaky 风险（低）**：
  - 含 `Instant::now()` 的行为测试只有 `full_stack.rs`（t01/t04/t15/t16 等）与 `wb_world/src/gen/progress.rs` 单测——检查 t01/t04/t15/t16 仅**记录**耗时并打印，不见基于墙钟的阈值断言（t16 只断言哈希/不变量），对慢机低风险；但 `t22_invariants_ten_seeds`（2048² 已移出，默认仅 512/1024×10 种子）在 ubuntu runner 上可能 8–12 s，尚可接受。
  - 文件系统：`wb_headless` 测试用 `CARGO_TARGET_TMPDIR`（或 `../../target/tmp-wb-headless`）按测试名分目录，测试内先删后建，无并发同名冲突；`wb_data/content_pack` 依赖仓库根 `content/`（150 文件已入 main，路径用 `CARGO_MANIFEST_DIR/../../content`，稳定）。
  - 截图基线 `tests/screenshots/i5_wbrender.png` 逐字节比对依赖 GPU/驱动（文件头已说明），当前 cfg-gated 不进默认/CI，不会 flaky，但也意味着**截图门禁实际是关闭的**。
  - `poli::bench` ignored 测试需环境变量 `POLI_BENCH_RUN=1..3`，若被 `--ignored` 批量运行可能内部 skip/早退（不影响默认套件）。
  - 测试间共享全局状态：未发现 env 写/全局单例；`wb_data::Index` 的 `pair_cache` 并发测试已在 D-02 修复后稳定。

### 2.5 覆盖率与质量缺口小结

- 测试密度整体约 10.3 tests/千 prod 行，但**结构性缺口**明显：`wb_app` 仅 6 个 lib 测试（真实 UI/装配 0）；`wb_data`（12.5k prod LOC）仅 76 测试（lib 19）；`wb_render`（24k prod LOC）185 测试且 audio 11k 行只有一个 ignored bench；`wb_api` 16 测试全为类型/尺寸；`wb_headless` 的 e2e 多走 `PipelineSim` 而非 `SimSession`。
- 无 cargo-llvm-cov / 变异测试基线（HB-068），无法给出真实行覆盖率；建议先出"0% 模块清单"。

---

## 3. 门禁有效性评估

### 3.1 仓库内门禁脚本（main `1f5be7e` 起）

- **`scripts/check_deps_gate.sh`（225 行）**：一次 `cargo tree --locked --workspace -e normal --prefix depth` 建图 + 一次 `-e all --prefix none` 白名单；在 awk 中检查 ① normal/dev 第三方白名单（19 包/0）、② `wb_script` 保留名（目录 + 依赖树）、③ 直接依赖白名单、④ 传递闭包禁止边（引擎 `^(bevy|wgpu|winit|kira)(_|$)` + 越层 crate）。
  - 实测 exit 0、1 s（热缓存；报告称冷缓存 13.6 s）。逻辑正确，消除了 r1 的 forbid 误伤与 `--offline` 缺包。
  - **缺陷（P1-R2-1）**：`A["wb_app"] = "wb_core wb_api wb_sim wb_save wb_render wb_mod wb_net wb_narrative"` 未包含 D44 允许的 `wb_world wb_data wb_path wb_headless`；`F["wb_app"] = ENG|wb_script` 虽未禁止下层，但直接白名单会先报错。`feat/i5-first-screen` 合并 `wb_app → wb_world` 后即 FAIL。
  - 小隐患：不再 `--offline` 后，全新 runner 依赖网络/索引；已由 `rust-cache` + 正常联网缓解；脚本还需 `bash`/`awk`（ubuntu 与 Git Bash 均可）。
  - 与 `check_layering.mjs` 的一致性：除 D44 外基本一致；但两套独立实现（awk vs JS）仍可能漂移；建议 `verify_all` 直接调用该脚本或共享同一 JSON 配置。
- **`scripts/check_unsafe_scan.sh`（18 行）**：与旧 ci.yml 内联逻辑一致（grep 独立词 `unsafe`，排除 `(forbid|deny|allow)(unsafe_code)` 与 `//` 行注释）；实测 exit 0。i0 `verify.mjs` 的 deps 阶段用 Node 重写了等价扫描（本轮实跑：307 个 `.rs`，0 命中）。
- **`verify_v0`（V0-16）**：仅存在于 `E:/新worldbox项目调查/game-worktrees/v0-16-verify-scaffold/scripts/` 的 **staged 未提交文件**（`verify_v0.mjs` 3,239 行、`verify_v0.test.mjs` 727 行、README 229 行、`verify_v0` 封装、`tests/screenshots/v0/README.md`、`docs/V0_16_VERIFY_V0_REPORT.md`、`.gitignore` 改动）；`git status --short` 显示全部 `A `（staged），分支 `feat/v0-16-verify-scaffold` 实际仍指向 `3d59423`（= main 的旧合并提交）。**未进入 main、未进入任何分支历史、未接 CI/verify_all**；本轮只做静态清点，未运行（避免触碰在飞 worktree）。

### 3.2 GitHub Actions `ci.yml` 静态检查（main `1f5be7e`/`96a9a4a`）

| 维度 | 现状 | 评价 |
|---|---|---|
| 触发 | `push [main]`、`pull_request`、`workflow_dispatch`、`schedule(0 19 * * * UTC → 本地 03:00)` | ✅ 已补 dispatch/schedule（r1 P2-E8 部分） |
| 并发 | `concurrency: ci-${{ github.workflow }}-${{ github.ref }}`，仅 PR `cancel-in-progress`，main push 不取消 | ✅ |
| 缓存 | 6 个 job 全部 `Swatinem/rust-cache@v2`（`save-if: main`），含 deps job | ✅ 修复 P0-E1 根因 2 |
| fmt / clippy / test | `cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked` + `cargo test -p wb_headless --test full_stack --locked -- --ignored` | ✅ 本地等价全部通过（S2）；**注意 test job 对真实内核 512²×100t/线程确定性、scenario --driver sim 冒烟无独立步骤** |
| deps | `bash scripts/check_deps_gate.sh` + `bash scripts/check_unsafe_scan.sh` | ✅ 本地通过；D44 漂移见 P1-R2-1；在线 run 未验 |
| nextest-optional | `continue-on-error: true`，nextest + doctest | 🟡 永久非阻断；nextest 未在本地安装，无法核对 harness=false bench 行为（TESTING 已记 Q-DT-09） |
| nightly-ignored | `if: schedule || workflow_dispatch`，`cargo test -p wb_world --locked -- --ignored --nocapture`（覆盖 `t22b`、`gen_golden` 2048、`edit::bench`） | ✅ 新；但只覆盖 wb_world，10 个 bench 类 ignored 仍无 CI 入口 |
| 缺失项 | 无 `perf-regression` job、无 `cargo doc -D warnings` job、无 `wb_app --features bevy_view` 编译 job、无 windows-latest matrix、无 cargo-deny/cargo-audit/cargo-machete、无 `check_layering.mjs` 调用（文档仓侧才有） | ❌/🟡 |
| 在线可行性 | 无法联网查看 Actions run；`merge-fix-patrol-e-ci` 报告记录 push `1f5be7e` 时 `dependency-gate` 修复后的在线验证被列为"待办" | 需主进程/联网子进程确认最新 run 的 dependency-gate = success |
| **合并纪律风险** | `96a9a4a`（powers-handlers）在无 merge 报告的情况下进入 main 并编译红，说明合并 runner 可能只跑了分支侧检查或漏跑合并后 `cargo test/clippy`；CI 对 main push 的红色信号没有阻断后续合并 | **高（P0-R2-1 根因）** |

### 3.3 `feat/i0-verify-entry`（`a4889f6`，未合 main）评估

- 内容：`scripts/verify.mjs`（1288 行）+ `verify.config.json`（75 行）+ `verify.sh/.ps1` + 重写 `ci.yml`（10 阶段）+ `docs/I0_VERIFY_ENTRY_REPORT.md`（180 行）。
- 模式：`--quick` = fmt+deps；`--fast`（默认）= fmt→clippy→test→deps→validate-content→replay→scenario；`--full` = 再加 gen-golden→bench→perf-regress→longrun→fault→screenshots→verify-notes；退出码 `0 = 无 FAIL（WARN/SKIP 不阻断）、1 = FAIL、2 = 用法/配置/致命`。输出 `summary.json`、`logs/<stage>.log`、`evidence/`。
- 优点：零 npm 依赖；`wb_headless --help` 能力探测，未实现子命令自动 SKIP 并给原因（不伪造通过）；deps 用 `cargo metadata --format-version 1 --locked --filter-platform <host>` 一次建图（失败回退逐 crate `cargo tree`），先在 Node 内算 normal/all 闭包、直接依赖、禁止边；unsafe 属性/文本扫描；支持 `--offline`、`--keep-going`、`--timeout`、`--json`。
- 本轮实测 `--only deps`（把 `a4889f6` 的 `scripts/verify.mjs`+`verify.config.json` 放进 `96a9a4a` 快照运行）：**PASS，715 ms**，日志：normal 28 包 / all 32 包 / normal 第三方白名单 19 项 / dev 0 项 / 13 crate 依赖方向通过 / unsafe 扫描 307 个 `.rs` 0 命中。
- **问题清单**：
  1. **D44 未同步**：`verify.config.json` 的 `directDeps.wb_app` 仍是旧 8 项（缺 `wb_world/wb_data/wb_path/wb_headless`），`forbiddenEdges` 无 `wb_app` 条目（传递不拦，直接白名单拦）→ 与 P1-R2-1 同源。
  2. **CI 重写丢能力**：其 `ci.yml` stage-02 只 `verify.mjs --only test` → 内部仅 `cargo test --workspace --locked`（无 `--no-fail-fast`），**不会跑当前 main ci.yml test job 的 `full_stack -- --ignored`（t15/t16 heavy）**；且会删掉现有 `nightly-ignored` job（改为 stage-09 nightly `--full --release`，`continue-on-error: true` + ubuntu/windows matrix，大多数未实现阶段 SKIP）。合并时必须按 `merge-fix-patrol-e-ci-2026-12-17.md` §6 取并集（保留 rust-cache/nightly-ignored/concurrency/重活步骤 + 新增 10 阶段骨架）。
  3. **SKIP 语义**：fast 模式下 `validate-content`/`replay`/`scenario` 全部自动 SKIP 仍 exit 0，PASS=4/SKIP=3；`scenario` 阶段探测 `demos/first-minute|first-accident|first-year.{ron,json,txt}`，而仓库根本无 `demos/` 目录（V0 slice 场景在 `crates/wb_headless/...` 或 `v0_scenarios.rs` 内嵌）→ 该阶段长期 SKIP；`docs` 阶段（`--docs`）因 rustdoc 错误基线 FAIL，未纳入默认。
  4. **perf-regress 探测不匹配**：只找 `scripts/perf_regress.{mjs,sh,ps1}` / `tools/perf_regress.*` / `WB_PERF_REGRESS_CMD`；而 `feat/i6-perf-regress` 的 harness 是 `crates/wb_headless/tests/perf_regression.rs`（`cargo test --release --test perf_regression -- --ignored`）→ 即使合并 perf 分支，该阶段仍 SKIP；需把 harness 封装成脚本或让 verify 识别测试目标。
  5. **两套 GATE-02 实现**：verify.mjs 内部 Node 版依赖检查 vs `scripts/check_deps_gate.sh` awk 版（1f5be7e 已合入）→ 两种白名单/禁止边口径并存，已有漂移风险（如 D44 要改两处，且 `check_layering.mjs` 是第三处）；建议 verify.mjs 的 deps 阶段直接 `bash scripts/check_deps_gate.sh` 或与 `verify.config.json` 作为单一来源、`check_deps_gate.sh` 读取同一 JSON（或 CI/verify_all 只调用其中一个）。
  6. 重定基成本：基线 `d7f7d78`，落后 main 许多合并（`53b5d43`/`1f5be7e`/`96a9a4a`…），`ci.yml` 与 main 改动重叠；尚未覆盖 `gen-progress` 子命令与 `RealDriver`（其探测用 `--help`，会自动看到 `gen-progress` 但 MODE_STAGES 无对应阶段）。
- 结论：骨架可用、方向正确，但**合并前必须重定基 + 并集保留当前 CI 能力 + 同步 D44 + 解决双 GATE-02 与 SKIP 策略**，否则会把 P0-E1/P2-E8 的已修成果回退。

### 3.4 文档仓统一门禁 `verify_all.mjs` 与 `check_layering.mjs`（`1f5be7e`）

- 实跑：`node workspace/scripts/verify_all.mjs --fast --no-write --json` → total 36 / PASS 25 / FAIL 0 / WARN 1 / SKIP 10 / gate PASS（exit 0）。默认（full）会额外跑 `audit.reports`（WARN 37/43）、`audit.deep`（WARN 35/43）、`archived` ×3、links_spotcheck；仍无 FAIL → 同样 gate PASS。
- SKIP 不阻断：`gate = totals.fail === 0 ? "PASS" : "FAIL"`，退出码 `fail>0?1:0`；`cargo×4`（`fmt/clippy/test/doc`）仅 `--with-cargo` 开，默认 SKIP；**HB-059 的「必需项 SKIP→FAIL / PASS_WITH_SKIP / WARN 预算」与 HB-065 的 `game.deps_gate`/`game.unsafe`/`game.ci_status`/`game.perf_regress_ready`/`game.golden` 检查项均未实现**。
- 即使开 `--with-cargo`：`cargo.doc` 会因 `sys.rs:211` 冗余显式链接（`-D warnings` → 错误）**FAIL**，导致 gate FAIL；`cargo.test` 只跑默认 `cargo test --workspace --locked`（不含 heavy ignored）；`cargo` 子命令环境继承 `process.env` + 强制 `CARGO_HOME/RUSTUP_HOME/PATH`（`E:\rust\...`），Windows 可用。
- `check_layering.mjs`（mtime 22:22，早于 D44 裁决日期）：19 类规则；本轮 `--json` 结果：P0=0、WARN=71（LAY-HOLLOW-01×8、LAY-PUB-01×11、LAY-SIZE-01×1、LAY-TYPE-01×29+7、LAY-ALLOW-01×1、LAY-CLK-01×2、LAY-DEP-02×1、LAY-IO-01×1、LAY-PANIC-01×9、LAY-TODO-01×1）。规则常量硬编码 `ALLOWED_INTERNAL`/`FORBIDDEN_TRANSITIVE`，**未反映 D44**（`wb_app` 直接允许列缺 4 项；`FORBIDDEN_TRANSITIVE.wb_app` 仍禁止 `wb_headless`）。`LAY-ALLOW-01` 只计数不校验 reason（GR-16 缺）。`check_layering` 误计 `*_tests.rs` 的问题未见修复（patrol-A r2 已报）。
- 状态文件：`synthesis/qa/VERIFY_ALL_STATUS.md` 仍为 14:50Z full 快照；`synthesis/ops/game_merge_status.md` 停在 `3d59423`；`ARCH_HEALTH_PATROL_LEDGER.md` 最新观测 `53b5d43`（steward 刷新）；均滞后于 1f5be7e/96a9a4a。

### 3.5 性能回归 harness 与金值跨平台

- `feat/i6-perf-regress @ 036b4bd`：`crates/wb_headless/tests/perf_regression.rs`（15 tests / 3 ignored）、`docs/benchmarks/thresholds.json`（`thresholds_version 1.1`，32 个 metrics，`default_max_ratio 1.1`、`default_samples 3`、`host` 为共享开发机 i7-12700H、`rule:` FAIL when current > baseline*max_ratio）。**未合 main、未进 CI**；`verify_all` 不感知；i0 `verify.mjs` 探测不到。基线多数是 D-10 之前的 release 结果（阈值文件自述"legacy baselines are a conservative guard"），GAP-P01 空闲机复测未做（HB-087）。
- 金值：`gen_golden.rs` 已钉 3 组（512/135、1024/3271、2048/8191 ignored）多字段 64-hex；这是目前唯一被默认测试执行的"生成算法金值"。`wb_save` 有 `save_contract` 10 个（含 golden snapshot? 见 full_stack `golden_snapshot`）；`wb_net` 有 wire codec 金值（10 wire_codec + 13 lockstep）。跨平台：CI 仅 ubuntu；无 windows job；`gen_golden` 预期在跨平台一致（纯整数/固定点），但从未在 CI windows 上验证。

---

## 4. 缺的检查项建议（结合 HARDENING_BACKLOG 防复发门禁 14 项）

r1 已列 14 项防复发缺失（见 `HARDENING_BACKLOG.md` §4 的 GR-16/21/23/26/31/32/33/34/35/36/37/38/39/40/42/43/44/45 中"❌/🟡"项）。本轮对照现状，优先级排序如下：

| # | 建议检查项 | 现状 | 落点 | 阈值/语义 |
|---:|---|---|---|---|
| C1 | **合并后、推送前强制门禁**：merge runner 在合并结果上跑 `cargo fmt --check && cargo clippy -D warnings && cargo test --workspace --locked --no-fail-fast && bash scripts/check_deps_gate.sh && bash scripts/check_unsafe_scan.sh`，任一非 0 则 `reset --hard` 回滚锚点不推送 | ❌（96a9a4a 反例） | `synthesis/ops/game_merge_runbook.md` §5 + merge 报告模板「门禁矩阵」+ merge runner 脚本 | 硬阻断；报告内含 CI 最新 run 状态或"离线未验"声明 |
| C2 | **语义合并检查**：当两分支同时改 `wb_api` trait 与其实现（或同 crate 公共签名）时，合并后必须 `cargo check --workspace --all-targets`；建议合并前 `git merge-tree` 结果 + cargo check 在 worktree 预跑 | ❌ | merge runner 预检 | 硬阻断；本次 host.rs/wb_api::power 属此类 |
| C3 | **三套门禁配置单一来源 / D44 同步校验**：`check_deps_gate.sh`、`check_layering.mjs`、`verify.config.json` 的 allowed/direct/forbidden 三处应读取同一 JSON 或由一个脚本生成；并加 `verify_all game.gate_config_consistency` 断言三者 + CONTRACTS-R0 §8.5 D44 一致 | ❌ | game/scripts + docs `check_layering.mjs` + `verify_all.mjs` | 0 漂移；D44 的 wb_app→{core,api,data,world,path,sim,save,render,headless} 全部列入、wb_headless→wb_app 保持禁止 |
| C4 | **`verify_all` 对 game 的检查项**（HB-065）：新增 `game.deps_gate`（调 `bash scripts/check_deps_gate.sh`）、`game.unsafe_scan`、`game.ci_status`（联网时查最新 run / 离线时读本地 `ci-status.json` 或记 SKIP→FAIL 策略）、`game.perf_regress_ready`（存在 `perf_regression.rs`+`thresholds.json`）、`game.golden`（`cargo test -p wb_world --test gen_golden --locked`）、`game.e2e_real_driver`（`cargo test -p wb_headless --test sim_driver --locked`） | ❌/🟡 | `workspace/scripts/verify_all.mjs` | 必需项 SKIP→FAIL（HB-059）；`--fast` 时至少 `PASS_WITH_SKIP` 而非纯 PASS |
| C5 | **`#[ignore]` 与测试卫生门禁**（GR-44）：脚本扫描所有 `#[ignore]` 必须带 `= "reason"`（当前已满足 13/13）；统计每 crate `#[test]` 数并 ratchet（不降）；`assert!(true)`/注释断言/`#[allow]` 缺 reason（GR-16，当前 9 处）计 0 | 🟡 理由满足；allow reason 回退 9 处 | `check_layering.mjs` 扩 LAY-ALLOW-02 / LAY-TEST-01 + `verify_all` | allow 无 reason = 0（或新增阻断）；ignore 无 reason = 0；测试计数只增 |
| C6 | **`cargo doc -D warnings`**（HB-017/GR-22）：先修 `crates/wb_core/src/sys.rs:211` 冗余显式链接，再把 `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps --locked` 加入 CI（独立 job）+ `verify_all --with-cargo` 必须可过 | ❌（1 error） | `wb_core/src/sys.rs:211` + ci.yml + verify_all | exit 0；`verify_all --with-cargo` 4/4 PASS |
| C7 | **真实内核线程确定性（GATE-03）**：给 `wb_sim`/`wb_headless` 增加 `--threads 1` vs `--threads 8` 的比较测试（例如 `wb_headless scenario --driver sim --size 512 --ticks 200 --threads 1|8` 断言 world_hash/StateHash 一致），或在 `wb_headless replay` 未实现前先加 `wb_sim` 单测 | ❌ | `crates/wb_headless/tests/sim_driver.rs` 或新 `determinism.rs` | 1T==8T 逐字节一致；进默认测试（≤1 s） |
| C8 | **跨平台 L2 矩阵**：ci.yml 增加 `windows-latest` 的 `cargo test --workspace --locked`（可先 nightly schedule 观察，绿后转 PR/main 阻断）；至少跑 `wb_core`/`wb_world::gen_golden`/`wb_save`/`wb_headless` 快集 | ❌ | `.github/workflows/ci.yml` | windows job success；gen 金值跨平台一致 |
| C9 | **perf harness 进 CI**（HB-056）：合并 `feat/i6-perf-regress`，先把 32 项在 main 重跑（修 P1×4），加 `schedule`（或 `workflow_dispatch`）job：`cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture`，产物入 artifact；先 `continue-on-error: true` 观察 1–2 轮再转阻断；同步 `verify.mjs` 的 perf-regress 探测 `/crates/wb_headless/tests/perf_regression.rs` | ❌ | ci.yml + `docs/benchmarks/thresholds.json` + verify.mjs | 0 regression；报告 JSON/终端留痕 |
| C10 | **nightly-ignored 扩面**：`cargo test --workspace --locked --release -- --ignored`（或按 crate 白名单）在 nightly 跑全部 12 条 ignored（含 10 个 bench），避免 bench 代码腐化；heavy(`full_stack` t15/t16) 保持提交级 | 🟡 仅 wb_world | ci.yml `nightly-ignored` | 12/12 执行；失败通报但不阻断（先观察） |
| C11 | **`verify_v0.mjs` 落地与接线**：`v0-16-verify-scaffold` staged 文件提交到分支 → 合并 → 在 `verify_all` 增 `game.verify_v0`（或 `scripts/verify_v0.mjs --skip-cargo --json`），并让 CI stage 引用；先自测 `node --test scripts/verify_v0.test.mjs` | ❌（仅 staged） | `feat/v0-16-verify-scaffold` + verify_all | 自检通过、JSON 输出可被 verify_all 消费 |
| C12 | **`bevy_view` 编译 job + 截图门禁可见化**（HB-064）：CI 增 `cargo check -p wb_app --features bevy_view --locked`（不跑 GPU）；截图回归留手动/自托管 runner，并在门禁报告中显式列出"默认跳过原因" | ❌ | ci.yml + 报告模板 | 0 warning 可编译；跳过原因可见 |
| C13 | **文档命令存在性检查（GR-34）+ TESTING 同步**：`docs/TESTING.md` §5.3/§7.1 的 `wb_headless <cmd>` 对照 `--help` 输出；修 line 273 的"仅 scenario|bench|list|version|help / ToyDriver"过时句与"约 1280+"；把 `gen-progress`、`--driver sim` 写入文档 | ❌（2 处过时） | TESTING.md + 新脚本/verify_all | 0 漂移 |
| C14 | **测试组织（HB-060）**：`wb_testkit`/`tests/common` 收敛 `wb_data` 4 份 `data_dir/load_main` 与 `wb_headless` 2 份 `tmp_dir`；同时消除 `PipelineSim` 与 `SimSession` 双链路（让 full_stack 改用 SimSession 或标为兼容测试） | ❌ | 各 crate tests | helper 重复 0；e2e 单入口 |

---

## 5. 问题清单

### 5.1 P0（新 1 条 + 首轮遗留 1 条）

| ID | 级别 | 问题 | 证据 | 建议处置 |
|---|---|---|---|---|
| **P0-R2-1** | 新 P0 | **main `96a9a4a` 编译失败（wb_sim lib 6 errors）**：`host.rs:1126 impl PowerHandler for SimSession`（不满足 `PowerHandler: Send+Sync`，因 `SimSession.systems: Vec<Box<dyn SimSystem>>` 非 Sync）；`host.rs:1140` `Resolution`、`host.rs:1152` 与 `session/tick.rs:350` `PowerEffects` 被当单元值；`host.rs:1143` `apply` 签名不兼容；`host.rs:1128` `PowerPreview` 缺 `affected_est/bbox/hit_circle` 等 6 字段。`cargo test`/`clippy -D warnings` exit 101；`fmt` exit 0 | 快照 `git archive 96a9a4a` 的 `cargo test --workspace --locked` 输出（6 errors，`could not compile wb_sim (lib)`）；`synthesis/ops/` 无对应 merge 报告 | **立即**：revert `96a9a4a` 或提交 fix（把 `SimSession`/`tick.rs` 的 PowerHandler 适配到新 `wb_api::power` 的 `PowerEffects/Resolution/PowerPreview/PowerHost` 形状；最简先 `git revert -m 1 96a9a4a` 保 main 绿，再在分支重做并跑合并后 clippy/test）；并把 C1/C2 写入 merge runner |
| P0-E3（首轮遗留） | 首轮 P0 未闭 | `verify_all.mjs` 对 game 检查仅 `arch.layering`+可选 cargo×4；gate 仅按 FAIL；SKIP 不阻断；缺 deps/unsafe/ci/perf/golden | 见 §1.1 / §3.4；`--fast` 25 PASS/0 FAIL/1 WARN/10 SKIP gate PASS | 按 C3/C4 落实 HB-059/HB-065 |

### 5.2 P1（新 6 条）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-R2-1** | D44 未同步三套门禁配置；`i5-first-screen` 合并即触发 `check_deps_gate` FAIL 与 `check_layering` LAY-DEP-01 P0 | `check_deps_gate.sh:117 A["wb_app"]=…`；`check_layering.mjs:71 ALLOWED_INTERNAL.wb_app`、`:105 FORBIDDEN_TRANSITIVE.wb_app`；`verify.config.json directDeps.wb_app`；`git show e41b7fb:crates/wb_app/Cargo.toml` 增 `wb_world/wb_sim/wb_save` | 按 D44/CONTRACTS-R0 §8.5 更新三处允许列（`wb_world/wb_data/wb_path/wb_headless`），`wb_headless→wb_app` 保持禁止；按 C3 加一致性检查；`feat/i5-first-screen` 需 rebase（它也不含 53b5d43 的 SimSession） |
| **P1-R2-2** | `feat/i0-verify-entry` 未重定基、重写 CI 会回退当前能力（吞 full_stack `--ignored` 重活步骤/去 nightly-ignored）、SKIP 仍 exit 0、两套 GATE-02、perf-regress 探测不到真实 harness、config 无 D44 | `verify.mjs` 1288 行（本地运行 `--only deps` 715 ms PASS）；`MODE_STAGES`/`stage-02` 仅 `cargo test --workspace --locked`；`perf-regress` 探测 `scripts/perf_regress.*`/`tools/`；`ci.yml` 重写 | 合前 rebase 到 96a9a4a/fix；ci.yml 取并集（保留 rust-cache/nightly-ignored/concurrency/重活步骤）；deps 复用 `scripts/check_deps_gate.sh`（或共享 JSON 单一来源）；fast 模式必需阶段 SKIP→非 0 或显式 `PASS_WITH_SKIP`；修正 perf 探测；把 `docs` 阶段与 rustdoc 修复一起启用 |
| **P1-R2-3** | 性能回归 harness 仍未合/未进 CI（首轮 P1-E2） | `feat/i6-perf-regress @ 036b4bd`：`perf_regression.rs` 15 tests/3 ignored、`thresholds.json` 32 指标；main 无 `docs/benchmarks/`；ci.yml 无 perf job | 合 `feat/i6-perf-regress`，main profile 重跑 32 项，加 nightly perf job（先非阻断），HB-056/087 |
| **P1-R2-4** | 确定性余项：真实内核 1T vs 8T 缺失、无跨平台 L2、CLI 子命令 `replay/validate-content/gen/longrun/fault` 缺失、bench 仅 ToyDriver | `grep threads` 仅 `cli.rs`（toy）；ci.yml 仅 ubuntu；`wb_headless --help` 仅 `scenario, bench, gen-progress, list, version, help`；`cli.rs:958 run_bench::<ToyDriver>` | 按 C7/C8/C9；HB-058/067/052 |
| **P1-R2-5** | `cargo doc -D warnings` 失败（wb_core sys.rs:211 冗余显式链接），阻断 `verify_all --with-cargo` 与 i0 `docs` 阶段 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` exit 101；`wb_core/src/sys.rs:211` | 改 ``/// [`mix64`]（…）；重跑确认零告警后加入 CI 与 verify_all（C6）；HB-017 |
| **P1-R2-6** | 合并门禁制度未闭环：runbook §5/模板缺 deps/unsafe/CI/bench 矩阵；合并报告无 CI 状态；`96a9a4a` 编译红进 main 说明闸门未阻断 | `grep` runbook 无命中；`merge-fix-patrol-e-ci` 报告无 CI run 状态且在线验证列待办；`96a9a4a` 无 merge 报告 | 按 C1/C2 更新 `game_merge_runbook.md`、merge 报告模板并让 merge runner 强制；HB-057 |

### 5.3 P2（新 10 条）

| ID | 问题 | 证据 |
|---|---|---|
| P2-R2-1 | `#[allow]` 缺 reason 回退 9 处（新合入模块），"新增零容忍"未执行 | §1.3 P2-E3 列表（`wb_sim/wx/weather.rs:349,1630` 等） |
| P2-R2-2 | 同名类型 36（watchlist 29）+ 生产 panic 面 10 unwrap/80 expect（含 `_tests.rs` 误计）；新模块（atlas/wx/session/net）引入新 expect/unwrap；H-11 仍 OPEN | `check_layering.mjs --json` metrics |
| P2-R2-3 | 测试命名前缀 53.4%（923/1728）——首轮 P2-E1 未改善 | 静态统计（`#[test]` fn 名） |
| P2-R2-4 | TODO 73（TODO(v0.3) 41）未降 | `check_layering.mjs --json` |
| P2-R2-5 | `wb_data` 测试 helper 4 份重复、`wb_headless` 2 份 tmp_dir；无 `wb_testkit`/`tests/common`（HB-060） | §2.4；`grep data_dir/load_main` |
| P2-R2-6 | TESTING v1.2 §7.1 line 273 过时（"仅 scenario|bench|list|version|help / ToyDriver 占位"）、"约 1280+" 与实际 1701+/gen-progress/RealDriver 不符 | `docs/TESTING.md:6,273` |
| P2-R2-7 | `verify_v0.mjs`（3,239 行 + 727 行自测）仅 staged 在 `game-worktrees/v0-16-verify-scaffold/scripts/`，未提交任何分支/main/CI/verify_all | `git status --short` in worktree；`git ls-tree` 分支 |
| P2-R2-8 | CI 治理余项：仅 ubuntu、nextest 永久非阻断、无 deny/audit/machete、无 bevy_view 编译、无 doc job、无 perf job；10 个 bench 类 ignored 无 CI 入口（nightly-ignored 只跑 wb_world） | ci.yml 静态 + ignored 清单 |
| P2-R2-9 | `wb_headless` `bench`/`version` 仍固定 ToyDriver（`run_bench::<ToyDriver>`、version 打印 `ToyDriver::driver_name()`）；`scenario` 默认 driver 仍 `toy`（`--driver sim` 才走 RealDriver） | `cli.rs:72-73,719-724,903-906,958` |
| P2-R2-10 | 文档台账滞后：`VERIFY_ALL_STATUS.md` 14:50Z；`game_merge_status.md` 停 `3d59423`；`ARCH_HEALTH_PATROL_LEDGER.md` 观测 `53b5d43`；`synthesis/ops/` 缺 `merge-i6-powers-handlers-*.md`；同时 `01bcad4`/`9820324` 重复 patch 仍在历史 | 文件头时间/`ls -t synthesis/ops` |

### 5.4 Top 5 立即补项

1. **恢复 main 绿色（P0-R2-1）**：立即 revert `96a9a4a` 或在合并后修复 `wb_sim/src/session/host.rs`/`tick.rs` 的 `PowerHandler for SimSession` 至新 `wb_api::power` 形状；在合并结果上跑 `cargo test --workspace --locked --no-fail-fast && cargo clippy --workspace --all-targets --locked -- -D warnings` 通过后才能推送；把该步骤写入 merge runner（C1/C2）。
2. **同步 D44 到三套门禁（P1-R2-1）**：改 `game/scripts/check_deps_gate.sh` 的 `A["wb_app"]`、`workspace/scripts/check_layering.mjs` 的 `ALLOWED_INTERNAL.wb_app`/`FORBIDDEN_TRANSITIVE.wb_app`、i0 `verify.config.json` 的 `directDeps.wb_app`，并加「配置一致性」检查（C3）；在 `i5-first-screen` 合并前跑 `check_layering --strict` 断言 P0=0。
3. **收口 `verify_all`（P0-E3 / HB-059/065）**：实现必需项 SKIP→FAIL / `PASS_WITH_SKIP`；新增 `game.deps_gate`/`game.unsafe_scan`/`game.ci_status`/`game.perf_regress_ready`/`game.golden`/`game.verify_v0`；修 `wb_core/src/sys.rs:211` 后把 `cargo.doc` 纳入并让 `--with-cargo` 实跑 PASS（C4/C6）。
4. **合并 perf 回归与补确定性（P1-R2-3/4）**：合 `feat/i6-perf-regress @ 036b4bd` 到 main 并在 main 重跑 32 项阈值，加 nightly perf job（先观察），让 `verify.mjs` 识别 `crates/wb_headless/tests/perf_regression.rs`；新增真实内核 1T vs 8T 测试和 windows-latest 快集 job（C7/C8/C9）。
5. **重定基 i0-verify-entry 并补齐制度与门禁回退项（P1-R2-2/6、P2-R2-1）**：ci.yml 并集保留 rust-cache/nightly-ignored/concurrency/full_stack 重活步骤；GATE-02 单一来源；SKIP 语义收紧；修 9 处 allow reason 并把 LAY-ALLOW-02/GR-44 测试卫生、GR-16、GR-34（TESTING CLI 漂移）纳入 `check_layering`/`verify_all`（C5/C13）。

### 5.5 复检指标表（待下一轮/合并前后核对）

| 指标 | r1 快照 `a74f142` | 本轮 S1 `53b5d43` | 本轮 S2 `1f5be7e` | 本轮 S3 `96a9a4a` | 目标/阈值 |
|---|---|---|---|---|---|
| cargo test passed / failed / ignored | 1048 / 0 / 3 | 1699 / 0 / 10 | **1701 / 0 / 12** | 编译失败（exit 101） | failed=0 且 main 可编译；ignored 全带理由（12/12 ✓） |
| 测试二进制 / result 行 | — | 56 | 57 | — | 不降 |
| `cargo fmt --check` | exit 0 | （合并报告 0） | exit 0 | exit 0 | 0 |
| `cargo clippy -D warnings` | 0 warning | （合并报告 0） | exit 0 / 0 warning | **exit 101** | 0 warning/0 collision |
| `cargo doc -D warnings` | 未跑 | 未跑 | **exit 101（1 error）** | 编译失败 | exit 0（修 sys.rs:211 后） |
| `scripts/check_deps_gate.sh` | 原内联 CI 红 14 次 | — | **exit 0（1 s）** | — | exit 0；D44 同步 |
| `scripts/check_unsafe_scan.sh` | 内联通过 | — | exit 0 | — | exit 0 |
| CI 最新 run（在线） | dependency-gate 红 14 次 | 不可查 | 不可查（离线） | 不可查；本地编译红 | Actions 全绿（含 deps） |
| e2e（真实驱动） | 0（仅 ToyDriver） | RealDriver + 16+2 full_stack / 6 sim_driver / 21 session_root / 12 v0 | 同 S1 + gen_golden | （新增 powers 测试 27 个但编译不过） | 真实链路测试全过；CLI replay/validate-content/gen/longrun/fault 补齐 |
| gen_golden | 无 | 无 | **2 + 1 ignored** | 同 | 存在且通过 |
| 1T vs 8T 真实内核 | 无 | 无 | **无（仅 toy）** | 无 | 有测试且一致 |
| verify_all（docs 仓） | total 36；FAIL 0/WARN 4/SKIP（r1）；gate PASS | 同 | **25 PASS / 0 FAIL / 1 WARN / 10 SKIP → gate PASS** | — | 必需 SKIP=0；WARN 预算；含 game.* 检查 |
| verify_all `--with-cargo` | 0 检查 | — | 未跑（cargo.doc 必 FAIL） | — | 4/4 PASS 并接入 |
| check_layering | P0=0 WARN=65 | P0=0 WARN=71 | **P0=0 WARN=71**；unwrap 10/expect 80/panic 2；allow 42（9 无 reason）；dup 36；oversized 89；hollow 8；todo 73 | 未重跑 | P0=0；WARN 不增；allow reason 100% |
| 测试数量/每 crate | 1051 | 1699 | **1701**（wb_sim 393 pass/4 ign、wb_world 271/3、wb_render 185/1、wb_headless 133/2、wb_save 125/1、wb_core 148/1、wb_net 99、wb_narrative 89、wb_data 75、wb_mod 73、wb_path 67、wb_api 16、wb_app 6） | 编译失败 | 不降；新增模块带测试 |
| perf harness | 分支未合 | 分支未合 | 分支未合 | 分支未合 | main 有 `thresholds.json` + CI job |
| verify_v0 | 未实现 | 同 | 仅 worktree staged | 同 | 提交分支+main+verify_all/CI |

---

## 附录 A：复跑命令（只读/仓库外产物）

```bash
# 1) 取干净快照（避免并发合并脏树）
mkdir -p /e/rust/patrol-e2-out/snap && cd "E:/新worldbox项目调查/game" \
  && git archive <sha> | tar -x -C /e/rust/patrol-e2-out/snap
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' \
       CARGO_TARGET_DIR='E:\rust\target-patrol-e2'
cd /e/rust/patrol-e2-out/snap
cargo test --workspace --locked --no-fail-fast          # 1701/0/12 @1f5be7e
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked   # exit 101 @1f5be7e
cargo test -p wb_headless --test full_stack --locked -- --ignored --nocapture  # 2 passed
# 2) 仓库内门禁（在 game 目录）
bash scripts/check_deps_gate.sh && bash scripts/check_unsafe_scan.sh
# 3) 文档仓统一门禁（只读）
cd "E:/新worldbox项目调查/参考项目"
node workspace/scripts/verify_all.mjs --fast --no-write --json
node workspace/scripts/check_layering.mjs --json
```

## 附录 B：只读声明与清理

- 未修改 `E:/新worldbox项目调查/game` 任何文件、未 stage/commit/push、未改 `.git`；巡检中仅在仓库外 `/e/rust/patrol-e2-out/` 写快照/日志，构建产物写入 `E:/rust/target-patrol-e2`（按任务指定）。
- 未读取 `repos/`；未修改 docs 仓既有文件（仅新增本报告、`-SUMMARY.md` 与可选 `INBOX.md` 追加条目）。
- 未改 `game-worktrees/v0-16-verify-scaffold`（只读 `git status`/`ls`/`grep` 其 staged 脚本）。
- 局限：① main 高频推进（巡检窗口 53b5d43→1f5be7e→96a9a4a），`96a9a4a` 之后的提交未纳入；② 无法联网查看 GitHub Actions 最新 run，CI 绿色结论只基于本地等价复跑 + workflow 静态审查；③ 覆盖率仅为测试密度代理（无 llvm-cov 基线）；④ `check_layering` 静态口径含 `*_tests.rs` 误计，unwrap/expect 数量需以修正后的脚本复核；⑤ `perf_regression.rs`/`verify_v0.mjs` 仅做静态清点/分支 `git show`，未在 main 上运行。

> 报告生成：2026-12-17 23:55（+08:00）；生成时 main HEAD = `96a9a4a`（编译红），最后绿色快照 = `1f5be7e`。

---

## 修复复核（2026-12-18，`fix-patrol-e-r2`）

> 对照对象：本报告 P0/P1/P2。详细证据与命令见 `synthesis/qa/fix-patrol-e-r2-log.md`；game 修复分支 `fix/patrol-e-r2 @ 1f7891b`（基于 `b0eeaf6`，未 merge/push）；docs 改动已 commit 未 push。

| 报告项 | 复核状态 | 证据 / 残余 |
|---|---|---|
| P0-R2-1 main `96a9a4a` 编译红 | **已关闭（外部 `b0eeaf6`）** | 在 `b0eeaf6` 复跑：fmt exit 0、clippy exit 0、test exit 0（1725 passed / 0 failed / 12 ignored）；`03a2593` 已把 arch-sim PowerHandler 改为只读 `PowerHost::apply_power` |
| P0-E3 verify_all 不检 game / SKIP 不阻断 | **部分修复** | `verify_all` 新增 `arch.gate_config`（D44 三配置一致性）并实跑通过（worktree：total 37 PASS 26 FAIL 0 WARN 1 SKIP 10 gate PASS）；`--with-cargo` 依赖的 `cargo.doc` 已转绿；HB-059 必需项 SKIP 语义 / HB-065 game.deps/ci/perf/golden 检查仍未全部落地（留后续） |
| P1-R2-1 D44 未同步三套门禁 | **已修复** | `check_deps_gate.sh` `A["wb_app"]`、`check_layering.mjs` `ALLOWED_INTERNAL/FORBIDDEN_TRANSITIVE.wb_app`、`verify.config.json` `directDeps.wb_app`+`forbiddenEdges.wb_app` 三处一致；`wb_headless→wb_app` 仍禁止；`verify.mjs --only deps` 通过并校验两实现白名单一致；`verify_all arch.gate_config` worktree PASS diffs=0（对未合 main WARN diffs=3，合并后消失） |
| P1-R2-2 i0 verify 吞 heavy/吞错/CI 回退/双 GATE-02/perf 探测 | **已修复（分支内）** | `scripts/verify.mjs` 入 `fix/patrol-e-r2`：test 两步含 `full_stack --ignored`；超时杀进程树+强制 FAIL；`--bin wb_headless` 修 probe；`--strict-skip`；perf 识别 `perf_regression.rs`；deps 校验 config↔sh 一致；ci.yml 取并集保留全部现有 job；`--fast` 实跑 PASS_WITH_SKIP exit 0（test 1725/0/12 + heavy 2 passed） |
| P1-R2-3 perf harness 未合/未进 CI | **部分修复（hook 就绪，harness 仍待合）** | main 仍无 `perf_regression.rs`/`thresholds.json`（`feat/i6-perf-regress` 未合）；CI 新增 `perf-regression` 可选观察 job（文件不存在时 skip；`continue-on-error` + 噪声说明）；verify.mjs perf-regress 阶段已识别真实 harness（当前 SKIP 并给原因） |
| P1-R2-4 确定性余项（1T vs 8T 等） | **仍开（已登记）** | 真实内核 1T vs 8T 基准/测试仍缺；`replay/validate-content/gen/longrun/fault` 未实现；`bench`/`version` 仍 ToyDriver；CI 仍仅 ubuntu。已在 TESTING §7.1 与 ci.yml 注释登记 |
| P1-R2-5 cargo doc 红 | **已修复（100%）** | 累计 65 条 rustdoc 错误全部修复（wb_core 1、wb_world 39+、wb_render 7、wb_data 2、wb_sim 5、wb_narrative 1、wb_headless 1）；`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` **exit 0 / 0 warning**；CI 新增阻断 `docs` job；verify.mjs `--only docs` PASS |
| P1-R2-6 runbook 缺门禁矩阵/合并后编译闸门 | **已修复（文档+流程）** | `game_merge_runbook.md` §5.1 新增硬阻断矩阵 G1–G10（fmt/clippy/test/heavy/deps/unsafe/verify-config/rustdoc/G9 合并后 `cargo check --all-targets`/G10 docs verify_all），§5.2 可选观察项，§5.3 强制顺序，§9 报告模板增门禁矩阵与 CI 状态字段；merge runner 需按新模板执行 |
| P2-R2-1 allow 缺 reason | **已修** | 全仓 48 处 `#[allow]` 均带 `reason`（复扫 0 缺失）；clippy 通过 |
| P2-R2-2 同名类型/panic 面含 `_tests.rs` 误计 | **部分已修** | `check_layering` 排除 `*_tests.rs`；unwrap 10→2、expect 80→19（wb_world 假涨归零）；同名类型 37/新模块 expect 仍在 |
| P2-R2-3/4 命名前缀/TODO | 仍开 | TODO 70；未动 |
| P2-R2-5 helper 重复 | **部分已修** | `wb_data/tests/common` 收敛 4 份 helper；`wb_headless` 2 份 `tmp_dir` 未动 |
| P2-R2-6 TESTING 过时 | **已修** | TESTING v1.3（测试数 1700+、子命令/驱动、heavy、docs/perf job、已知缺口） |
| P2-R2-7 verify_v0 staged | 仍开 | 未动（不触碰 `v0-16-verify-scaffold` worktree） |
| P2-R2-8 CI 治理余项 | **部分已修** | 新增 docs 阻断 job、perf 可选 job、deps verify 步；ubuntu-only/nextest 观察/deny/bevy_view 仍缺 |
| P2-R2-9 bench/version 固定 ToyDriver | 仍开 | 未动 |
| P2-R2-10 台账滞后 | 仍开 | 未改状态文件（并发冲突风险），留 steward 刷新；且本轮运行中 E 盘曾满（已清本任务 target，提醒关注） |
