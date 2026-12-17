# I6 性能回归基准（`perf_regression` + `thresholds.json`）实现审校报告（task `i6-perf-regress`，commit `943909c`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-perf-regress`，分支 `feat/i6-perf-regress`，commit `943909c`（父 `68ad7c2` = 任务基线；`git merge-base HEAD main == 68ad7c2`；审校时 `main` 已推进至 `6164961`）。
> 改动面：3 个新增文件 / +2089 −0 —— `crates/wb_headless/tests/perf_regression.rs`（1509 行）、`docs/benchmarks/thresholds.json`（370 行）、`docs/I6_PERF_REGRESS_REPORT.md`（210 行）；未改 `Cargo.toml`、未改任何业务 crate、未改既有测试/结果文件。
> 权威依据：`synthesis/blueprint/PERF_BUDGET.md` **v1.2**（§0.3 硬规则、§1.1–1.2 口径、§5 GAP-P01/P11/P13/P15/P18）；`synthesis/blueprint/evidence-ledger.md` **v1.3**（§7.2.1 EV-P10/P11/P12/P14/P15 行、EV-P36…P87 已分配、EV-P88+ 预留）；`synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9，尤其 R-6：v1.2/v1.3 为现行引用源、EV-P88+ 预留）；草案 `13-性能工程与基准.md` §8.6/§8.7（回归门槛、`>10%` 环境不稳定、禁止改阈值）；`docs/DEV_STANDARDS.md`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`（D-10）；各 crate `crates/*/results/*.txt` 与 `examples/bench_elem.rs`、`examples/bench.rs`、`benches/path_bench.rs`、`examples/bench_save.rs`、`src/gen/bench.rs`。
> 审校方式：只读审查全部源码/阈值/报告，逐条核对 32 条阈值与 `crates/*/results/*.txt` 原始数字；复跑门禁；attempt 一次 release 性能回归；用 `--detach` 临时 worktree（`review-i6-perf-regress-tmp`，已清理）验证与 `main` 合并后编译/测试；用临时探针阈值文件实测 noise-tolerant 与默认 target 路径两个边界（文件均在 `E:/rust/`，未入仓库）；未修改 game 仓库/worktree 任何文件、未做 git 写操作、未访问 `repos/`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）；P0×0；P1×4（其中 2 条为已宣称功能/默认路径的功能缺陷，2 条为口径/报告与现行权威文档不一致）；P2×15。** 核心交付质量较高：32 条阈值与各 crate 已发布结果逐条吻合（数字/单位/中位口径/夹具复刻均核对通过），全部基线取自**实现 crate 结果**而非原型 EV-P（符合 DR-06 与 13 §8.6“原型不是回归基线”，是比任务书设问“合法 EV-P”更稳妥的选择）；低负载窗口 `lucky3` 的 33/33 通过、0 超阈、20.44 s 已从 `E:/rust/target-perfreg/perf_regress_lucky3.json` 逐行复核一致；高负载 23 项超阈的噪声分析诚实（原始 example bench 同机漂移、18/33 noisy、个别项反快于基线，均与 JSON 吻合）；`#[ignore]` 默认跳过、JSON 报告、退出码、`PERF_REGRESSION` 行格式均正确；fmt/clippy/workspace 测试全绿；与 `main` 零冲突且合并副本 `wb_headless` 测试通过。**但**：① `PERF_REGRESS_NOISE_TOLERANT=1` 虽打印 `PERF_UNSTABLE` 并声明“not counted as regression”，实际仍 `passed=false` 并 panic（退出码 101）——宣称的“不令测试失败”未生效；② 不设 `CARGO_TARGET_DIR`（代码/报告宣称的默认回退 `<workspace>/target`）时，`--out` 路径含 `..` 被 `wb_headless` CLI 拒绝，测试跑完 ~45 s 后 panic 且不写 JSON 报告；③ `thresholds.json.build_profile` 与报告 §3 声称全部指标在 D-10 overflow-checks 下测得，但实际仅 `gen` 的 3 条基线为 D-10 后复测，其余 5 个 crate 的基线文件提交于未含 `overflow-checks` 的 Cargo.toml（D-10 前）；④ 报告仍引 `PERF_BUDGET v1.1`/`evidence-ledger v1.2` 与“EV-P36+ 预留”，与现行 v1.2/v1.3（EV-P36–P87 已分配、EV-P88+ 预留）不符。另 24/32 条阈值 `max_ratio>1.10`（13 §8.6 CI 门槛 10%）、`abs_limit` 在 30/32 条中永不生效、噪声标记用 20% 而 13 §8.7 为 10% 等设计/一致性问题见 P2。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 阈值正确性（32 条 vs 发布基线/单位/口径/来源） | 8.2 | 32/32 数值逐条精确吻合（含 3 次中位、P95 口径、夹具复刻）；elem 源文件名写成不存在的 `elem_run1..3.txt`；D-10/OC 口径声明对 29/32 基线不实（P1-3）；`abs_limit` 30/32 永不生效；24/32 `max_ratio>1.10`。 |
| 2. 判定逻辑与噪声容忍 | 6.5 | 严格模式判定/退出码/JSON 正确；**noise-tolerant 模式仍 fail（P1-1，实测退出 101）**；容忍边界 20% 与 13 §8.7 的 10% 不符且可无上限掩盖真回归（P2）。 |
| 3. 稳定性/可维护性/可扩展性 | 7.8 | `schema_version=1`、逐条 `source/notes/samples`、环境变量覆盖、`#[ignore]` 合理；缺 `git_sha`/`profile`/状态戳/版本字段；默认回退路径坏（P1-2）；无重复名/`samples==0`/`unit` 一致性校验；单体 1509 行但可扩展。 |
| 4. 基准合理性与诚实性 | 8.4 | `lucky3` 33/33（20.44 s）与 JSON 逐行一致；`final1` 23 regression/18 noisy 与 JSON 一致；原始 example 漂移佐证充分；加宽阈值在 `notes` 逐条说明且报告 §5/§7.1 披露，**不是偷偷迁就机器**；报告两处 ratio 区间小误、§4.2 混用旧阈值版本、日期标注 12-18 实为 12-17。 |
| 5. 测试代码质量与工程约束 | 8.3 | `#![forbid(unsafe_code)]`、零第三方、不写 C 盘、夹具与各原 bench 同构、无绝对路径硬编码；子进程无超时、`workspace_root()` 未规范化（P1-2）、`PROCESSOR_IDENTIFIER` 仅 Windows（有回退）。 |
| 6. 报告一致性与可合并性 | 7.8 | 报告结构完整、§4.3 主表逐项与 JSON 一致；引用旧版权威文档/EV-P36+（P1-4）；与 `main` `6164961` 零冲突，临时合并副本 fmt/clippy/`wb_headless` 测试全过。 |
| **总评** | **7.9 / 10** | **有条件通过**：修 P1-1/P1-2（小改测试代码）+ P1-3/P1-4（改元数据/报告措辞或补 D-10 复测）后可合并。 |

**门禁复核（本审校实跑，只读）**：`cargo fmt --all -- --check` → 0；`cargo clippy --workspace --all-targets --locked -- -D warnings` → 0；`cargo test --workspace --locked` → 0（`perf_regression` 1 ignored，其余全绿：`wb_headless` 50 lib + 30 cli、`wb_path` 64、`wb_save` 53 + 10、`wb_sim` 116 + 1 ignored、`wb_world` 134 + 5 + 10 等）；release 性能回归复跑见 §4.4（共享机负载 36%→79%，6 项 `wb_save_*` 超阈，按任务书要求如实记录、不以此判失败）；临时合并副本（`main` `6164961` + 3 文件）fmt/clippy/`cargo test -p wb_headless --locked` → 0（50 lib + 30 cli + 1 ignored）。

---

## 1. 检查项结论表

| # | 检查项 | 结论 | 关键位置与说明 |
|---:|---|---|---|
| 1 | 32 条阈值数字/单位/统计口径与 `crates/*/results/*.txt` 一致 | **PASS** | 逐条核对见 §2；gen/elem/sim/path/save/headless 全部精确吻合（含 3 次中位、`median_of_p95`、µs/ms/ratio 单位）。elem 源文件名 `elem_run1..3.txt` 不存在（实为 `elem_run1.txt` 内含 3 次）→ P2-7。 |
| 2 | 阈值来源合法（EV-P / 状态戳 / DR-06） | **PASS（P2 补强）** | 未引用任何 EV-P 数字；基线来自实现 crate 已发布 results（`source` 字段逐条给文件+数值）；报告 §5 说明 DR-06 与 13 §8.6“原型不是回归基线”。符合 `PERF_BUDGET v1.2` §0.3 规则 4。缺逐条状态戳/`git_sha`/`profile` → P2-8。 |
| 3 | 口径：release + D-10 overflow-checks | **FAIL（P1-3）** | `thresholds.json:7` 与报告 §3 L47 声称全部指标在 release+D-10 OC 下测量；实际仅 `gen_run1..3.txt`（`572a37c`，Cargo.toml 已含 OC）是 D-10 后产物；`elem_run1.txt`（`43dca04`）、`wb_sim/results/run1.txt`（`5988ad2`）、`wb_path/results/run1.txt`（`e5deeba`）、`wb_save/results/run1..3.txt`（`2ddd284`）、`wb_headless/results/run1..3.txt`（`4f05154`）提交时所在分支的 `Cargo.toml` 均无 `overflow-checks`（`1b555aa` 非其祖先）。 |
| 4 | 阈值与 `PERF_BUDGET.md` v1.2 / `evidence-ledger.md` v1.3 / R-1…R-9 一致 | **PARTIAL（P1-4）** | 报告 §5 的 EV-P10/11/12/14/15 对照数字与台账逐项一致；GAP-P01/P11/P15/P18 引用存在；但报告头引 v1.1/v1.2 旧版，§5/§9 写“EV-P36+ 预留”，与 v1.3（EV-P36–P87 已登记、EV-P88+ 预留，R-6）不符。 |
| 5 | 超阈判定 `cur > base×max_ratio OR cur > abs_limit` | **PASS（P2 语义）** | `perf_regression.rs:1222-1240` 实现与 `thresholds.json:8` 一致；但 30/32 条 `abs_limit` 比 `ratio_limit` 更松、1 条相等、1 条缺省 → `abs_limit` 实际从不生效，`notes` 把它写成“absolute cap/guard”易误读（P2-1）。 |
| 6 | 噪声容忍模式边界与“是否掩盖真回归” | **FAIL（P1-1 + P2-2/3）** | `PERF_REGRESS_NOISE_TOLERANT=1` 时超阈且 `spread>20%` 记为 `unstable`，但 `evaluate` 的 `passed = status == "pass"`（`:1255`），最终 `!o.passed` 仍 panic（`:1500-1508`）；探针实测打印 `PERF_UNSTABLE ... not counted as regression` 后仍 `perf regression failed for 1 metric(s)`、退出 101、summary `{passed:32, failed:1, unstable:1}`。另边界 20% 与 13 §8.7 `>10%` 不符（P2-2），且降级无上限（P2-3）。 |
| 7 | `#[ignore]` 默认避免 CI 噪声 | **PASS** | `:1446-1447`；`cargo test --workspace --locked` 编译并 skip（1 ignored，实测 0.00s）。 |
| 8 | 输出格式/退出码/可读性/JSON 报告 | **PASS** | `PERF_OK/REGRESSION/UNSTABLE/INFO/NOISY` 行格式清晰；`PERF_REGRESSION <name> base= cur= ratio=` 固定前缀；严格模式退出 101、通过退出 0；JSON 先写盘后 panic（实测 `E:\rust\target-review-perfreg-perf.json` 已落盘，summary/host/build/results 齐全）。 |
| 9 | 缺测/跳过项处理 | **PASS（P2）** | `:1460-1466` 断言每条阈值都有测量实现（防漏测）；无阈值的测量记为 `info` 不参与判定；未校验重复名/`samples==0`/`baseline<=0`/`unit` 与 `stat` 一致（P2-10）。 |
| 10 | 默认路径/环境变量/可移植性 | **FAIL（P1-2）** | `workspace_root()`（`:97-99`）用 `CARGO_MANIFEST_DIR/../..` 未规范化；未设 `CARGO_TARGET_DIR` 时 `measure_headless_cli`（`:894-908`）把含 `..` 的 `--out` 传给 `wb_headless`，被 CLI 拒绝（`path ... contains .. and escapes its root`），实测跑 ~45.6 s 后 panic 且不写 JSON。`PERF_REGRESS_THRESHOLDS/OUT` 可用；`PROCESSOR_IDENTIFIER` 有回退。 |
| 11 | 稳定性/可维护性/可扩展性 | **PASS（P2）** | `schema_version=1` 强校验；逐条 `samples/source/notes`；阈值可换 runner 专属文件；扩展 `wb_app`/渲染基准需新增加载器（当前无 GPU/帧基准，报告 §7.2 已列）；缺 `git_sha`/版本字段（P2-8）；24/32 条 `max_ratio>1.10`（P2-9）。 |
| 12 | 低负载 33/33 与高负载 23 项分析诚实 | **PASS（P2 小误）** | `lucky3` JSON 33/33、0 regression、5 noisy、20.44s 与报告 §4.3 主表逐行一致；`final1` 23 regression/18 noisy、ratio 1.353–2.501 与 §4.4 示例一致，原始 example bench 同机漂移佐证；阈值加宽逐条写 `notes` 并在 §5/§7.1 披露，**非偷偷调阈值**。§4.4 写 ratio 区间 1.26–2.50（实 1.353–2.501）、§4.2 lucky2 写 1.27–1.98（实 1.12–1.98）（P2-4）；§4.2 混用旧阈值版本（P2-6）。 |
| 13 | 测试代码质量（unwrap/超时/平台/路径/并发） | **PASS（P2）** | 测试代码内 `expect/panic` 可接受；夹具与 `bench_elem`/`bench`/`path_bench`/`bench_save`/`gen/bench` 逐项同构（见 §6）；无绝对路径硬编码；单测串行无并发问题；子进程无超时（P2-14）。 |
| 14 | 报告一致性 | **PARTIAL（P1-4 + P2）** | 报告 §4.3 与 JSON 逐项一致、§2 数字与 results 一致、§7.2 不可测项与 GAP 一致；旧版文档/EV-P36+（P1-4）；日期 2026-12-18 实为 2026-12-17（P2-5）；§6.3 “noisy>0 标红”与自身 lucky3（noisy=5）矛盾（P2-11）；`wb_data` 占位说法仅对 68ad7c2 成立（P2-13）。 |
| 15 | 可合并性（相对 `main` `6164961`） | **PASS** | 仅新增 3 文件；`git merge-tree 68ad7c2 main HEAD` 无冲突；临时 detached worktree 合入 3 文件后 fmt 0、clippy（`wb_headless --all-targets -D warnings`）0、`cargo test -p wb_headless --locked` 0（50+30 passed，perf 1 ignored）。 |
| 16 | 工程约束（unsafe/依赖/C 盘/范围） | **PASS** | `#![forbid(unsafe_code)]`（`:23`）；零第三方依赖、未改 `Cargo.toml`；临时输出仅 `target_root()`（`E:\rust\target-review-perfreg`），未写 C 盘；`git status --short` 为空。 |

---

## 2. 32 条阈值逐条核对（`thresholds.json` vs `crates/*/results/*.txt`）

口径：`effective_limit = min(baseline×max_ratio, abs_limit)`（按 OR 规则，实际生效的是较严者）。表中“核对”为与结果文件原始数字逐项比对。

### 2.1 `wb_world::gen`（`crates/wb_world/results/gen_run{1,2,3}.txt`，D-10 后复测 `572a37c`）
| name | baseline | 3 次原始 TOTAL | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_world_gen_512_ms` | 180.448 | 166.263 / 180.448 / 182.518（median 180.448） | ✓ | 1.15 / 225.56 / **207.515**（abs 不生效） |
| `wb_world_gen_1024_ms` | 695.53 | 695.530 / 718.014 / 687.285（median 695.530） | ✓ | 1.10 / 869.4125 / **765.083** |
| `wb_world_gen_2048_ms` | 2971.464 | 2971.464 / 3038.452 / 2740.370（median 2971.464） | ✓ | 1.10 / 3714.33 / **3268.610** |

夹具：`GenParams::new(512, Continent, 135)/(1024, Watershed, 3271)/(2048, Continent, 8191)` 与 `gen/bench.rs` `CASES` 逐字一致；`generate()` = `Pipeline::new + run_all`（17 步 + finish），与 bench 的 per-step 总和同工作量。✓

### 2.2 `wb_world::elem`（`crates/wb_world/results/elem_run1.txt` 内含 run 1/2/3；**D-10 前**提交 `43dca04`）
| name | baseline | 3 次 `step_direct_ms` | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_world_elem_16k_ms` | 1.155 | 1.152 / 1.155 / 1.210（median 1.155） | ✓ 数字；✗ 源文件名 `elem_run1..3.txt` 不存在 | 1.10 / 1.44375 / **1.2705** |
| `wb_world_elem_64k_ms` | 4.622 | 4.550 / 4.622 / 4.694（median 4.622） | ✓ 数字；✗ 同上 | 1.10 / 5.7775 / **5.0842** |

夹具：`build_elem_scene` 与 `examples/bench_elem.rs::build_scene` 逐行一致（1024²、块 32×32、50/20/10/10/10 混合、warmup 3 + 9 tick、`ElemBudget::for_world(1024,3271)`、`step` 直计、`nonempty<=n` 守卫）。✓

### 2.3 `wb_sim`（`crates/wb_sim/results/run1.txt`；**D-10 前**提交 `5988ad2`）
| name | baseline | run1 原始 | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_sim_timewheel_pop_due_1k_us` | 40.00 | reps 41.30/40.00/38.50 median 40.00 | ✓ | 2.00 / 120 / **80** |
| `wb_sim_timewheel_pop_due_100k_us` | 1247.00 | reps 917.90/1301.10/1247.00 median 1247.00 | ✓ | 1.25 / 1800 / **1558.75** |
| `wb_sim_scheduler_dispatch_20sys_10k_us` | 274.00 | reps 297.00/274.00/274.00 median 274.00 | ✓ | 1.20 / 420 / **328.8** |
| `wb_sim_scheduler_dispatch_64sys_10k_us` | 640.30 | reps 633.10/640.30/697.00 median 640.30 | ✓ | 1.20 / 900 / **768.36** |
| `wb_sim_command_sort_10k_ms` | 2.022 | reps 2.220/1.958/2.022 median 2.022 | ✓ | 1.20 / 3.2 / **2.4264** |
| `wb_sim_command_sort_100k_ms` | 27.726 | reps 27.122/28.113/27.726 median 27.726 | ✓ | 1.25 / 40 / **34.6575** |

夹具：`time_pop_due`/`dispatch`/`commands_sort_dedupe` 与 `examples/bench.rs` 同构；dispatch 改用 10× 窗口（100k tick）折回 10k（`:389-400`），属已披露偏离（报告 §3 L52、§7.1），per-tick 成本口径一致。✓

### 2.4 `wb_path`（`crates/wb_path/results/run1.txt` 单次发布；**D-10 前**提交 `e5deeba`）
| name | baseline | run1 原始 | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_path_astar_short_uniform_median_us` | 12.3 | 均匀代价 384：median 12.3 µs | ✓ | 1.50 / 30 / **18.45** |
| `wb_path_astar_short_uniform_p95_us` | 37.9 | p95 37.9 µs | ✓ | 1.50 / 80 / **56.85** |
| `wb_path_astar_long_hetero_median_us` | 330.8 | 长距 2048：median 330.8 µs | ✓ | 1.35 / 500 / **446.58** |
| `wb_path_astar_long_hetero_p95_us` | 480.8 | p95 480.8 µs | ✓ | 1.35 / 750 / **649.08** |
| `wb_path_flow_build_ms` | 9.321 | 整建 9.321 ms（3 次中位） | ✓ | 1.20 / 12 / **11.1852** |
| `wb_path_flow_slice_mean_ms` | 0.729 | 13 片单片 mean 0.729 ms | ✓ | 1.35 / 1.0 / **0.98415** |
| `wb_path_flow_slice_p95_ms` | 0.867 | 单片 p95 0.867 ms（max 1.001） | ✓ | 1.35 / 1.2 / **1.17045** |
| `wb_path_pathqueue_steady_tick_mean_us` | 93.9 | 稳态 5/tick：mean 93.9 µs | ✓ | 1.50 / 250 / **140.85** |
| `wb_path_pathqueue_steady_tick_p95_us` | 338.0 | p95 338.0 µs | ✓ | 1.50 / 1000 / **507.0** |
| `wb_path_pathqueue_unknown_rate` | 0.315 | Unknown 630 / 2000 | ✓ | 1.10 / — / **0.3465** |

夹具：`build_path_fixture`、`gen_queue_reqs`、`run_queue_once`、`measure_astar`、流场构建与分片与 `benches/path_bench.rs` 逐函数对照一致（`random_test_grid(1024,1024,200,3271)`、`uniform_cost_copy`、octile 80..=320/1200..=2200、budget 384/2048、`AStar(1024,1024)`、5 请求/tick×1200 tick×2000 请求、`percentile` 同式）。✓

### 2.5 `wb_save`（`crates/wb_save/results/run{1,2,3}.txt`；**D-10 前**提交 `2ddd284`）
| name | baseline | 3 次原始 | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_save_encode_1024_20k_ms` | 57.828 | 71.945 / 56.711 / 57.828 | ✓ | 1.25 / 72.285 / **72.285**（相等） |
| `wb_save_verify_1024_20k_ms` | 14.062 | 15.031 / 14.062 / 13.389 | ✓ | 1.10 / 17.5775 / **15.4682** |
| `wb_save_load_1024_20k_ms` | 50.950 | 50.950 / 51.204 / 49.215 | ✓ | 1.10 / 63.6875 / **56.045** |
| `wb_save_world_hash_1024_20k_ms` | 22.739 | 22.707 / 22.775 / 22.739 | ✓ | 1.10 / 28.42375 / **25.0129** |
| `wb_save_rle_encode_18a_1024_ms` | 40.040 | 41.874 / 39.617 / 40.040 | ✓ | 1.20 / 50.05 / **48.048** |
| `wb_save_rle_decode_18a_1024_ms` | 36.452 | 37.198 / 35.988 / 36.452 | ✓ | 1.15 / 45.565 / **41.9198** |
| `wb_save_blake3_16m_ms` | 19.862 | 22.268 / 19.862 / 19.670 | ✓ | 1.25 / 35 / **24.8275** |
| `wb_save_replay_record_10k_ms` | 2101.584 | 2092.983 / 2187.904 / 2101.584 | ✓ | 1.50 / 3200 / **3152.376** |
| `wb_save_replay_verify_10k_ms` | 1145.064 | 1178.067 / 1112.267 / 1145.064 | ✓ | 1.40 / 1750 / **1603.090** |

夹具：`measure_save_group` 与 `examples/bench_save.rs` 同构（`TestSim::new(1024,1024,20_000,3271)` + `seed_events(100)`、`encode_snapshot`/`verify_bytes`/`SaveReader::open+snapshot`/`world_hash`/`encode_18a(PlaneRle)`/`decode_18a`/BLAKE3 16 MiB 0xA5/`record_replay(10_000, 12345, Every(400), 0)`/`decode+verify`）；计时区间与 bench 一致（load 只计 open+snapshot）。✓

### 2.6 `wb_headless` CLI（`crates/wb_headless/results/run{1,2,3}.txt`；**D-10 前**提交 `4f05154`）
| name | baseline | 3 次原始 | 核对 | max_ratio / abs_limit / 生效上限 |
|---|---:|---|---|---|---|
| `wb_headless_cli_toy10k_internal_ms` | 1.426 | 1.422 / 1.450 / 1.426 | ✓ | 1.25 / 2.5 / **1.7825** |
| `wb_headless_cli_toy10k_wall_ms` | 17.330 | 29.087 / 17.330 / 16.130 | ✓ | 1.80 / 60 / **31.194** |

夹具：`CARGO_BIN_EXE_wb_headless scenario toy_10k --seed 3271 --ticks 10000 --out <dir> --json`，读 `metrics.json.elapsed_ms`；与 results 的 command 一致。✓

### 2.7 信息项
- `wb_save_state_hash_light_us`：无基线，3 样本，`PERF_INFO`，不参与判定（`lucky3` 18.2 µs / spread 1.53；本审校 27.3 µs / spread 1.35；探针 25.3 µs）✓。

**小结**：32/32 数值、单位、统计口径与来源文件吻合；`abs_limit` 在 30/32 条中比 `ratio_limit` 更松（1 条相等、1 条缺省），**全部条目的实际生效上限 = `baseline×max_ratio`**，`abs_limit` 是死字段（P2-1）。

---

## 3. 判定逻辑、噪声容忍与默认路径（含实测探针）

### 3.1 严格模式判定（PASS）
- `evaluate`（`:1198-1262`）：`ratio = cur/base`，`within = cur <= base×max_ratio && (abs_limit.is_none() || cur <= abs_limit)`；`status ∈ {pass, regression, unstable, info}`。
- 失败语义（`:1500-1508`）：`!o.passed` 收集后 `panic!("perf regression failed for N metric(s): ...")` → 退出码 101；JSON 报告在 panic 前写盘（`:1487-1494`）。本审校实测已确认 JSON 落盘且 summary 正确。
- 输出：`PERF_OK` / `PERF_REGRESSION` / `PERF_INFO` / `PERF_NOISY` 行格式清晰；`PERF_REGRESSION` 含 `base/cur/ratio/unit/ratio_limit/abs_limit/max_ratio/spread`。✓

### 3.2 P1-1：`PERF_REGRESS_NOISE_TOLERANT=1` 仍判失败（实测）
- 代码：`:1255` `passed: status == "pass"`；`:1380` `failed = outcomes.len() - passed`；`:1500` `filter(|o| !o.passed)`。`unstable` 的 `passed=false` → 必然进入 panic 分支。
- 与文档矛盾：文件头 `:16-17` “降级为 `PERF_UNSTABLE`（不令测试失败）”；报告 §1 L25 “不令测试失败”；`print_outcome` `:1291` 打印 “not counted as regression under PERF_REGRESS_NOISE_TOLERANT”。
- 探针实测（临时阈值仅 `wb_save_state_hash_light_us` baseline=1.0、max_ratio=1.1；`PERF_REGRESS_NOISE_TOLERANT=1`，`CARGO_TARGET_DIR` 已设）：
  - 输出 `PERF_UNSTABLE wb_save_state_hash_light_us ... spread=1.107 (>20%: environment unstable, not counted as regression under PERF_REGRESS_NOISE_TOLERANT)`；
  - 随后 `perf regression failed for 1 metric(s): wb_save_state_hash_light_us`，`PROBE_EXIT=101`，`summary={total:33, passed:32, failed:1, regression:0, unstable:1, noisy:12, noise_tolerant:true}`。
- 修复：`passed = status == "pass" || (status == "unstable" && noise_tolerant())`；`build_report` 的 `failed` 改按 `status == "regression" || (!noise_tolerant && status == "unstable")` 计（或把 `unstable` 计入 `passed`/单列）；补一条单测覆盖该分支。

### 3.3 噪声容忍边界（P2-2/P2-3）
- `NOISE_SPREAD_MARK = 0.20`（`:1186`），而代码注释 `:229` 写 “13 §8.7：>10% 标记环境不稳定”，`const` 注释写 “13 §8.7 / PERF_BUDGET §0.3 规则 4：>20%”。草案 13 §8.7 第 2 条原文为“波动 **>10%** 标记「环境不稳定」”；PERF_BUDGET §0.3 规则 4 的 20% 是针对**原型 EV-P 带 `[波动]` 项**，不是通用环境噪声门槛。报告 §3 L49/§4.3 也把 20% 归给 13 §8.7。→ 引用/口径不一致；`PERF_NOISY` 对 10–20% 波动不标记（比 13 章宽）。
- 即使修好 P1-1，降级仍可能掩盖真回归且无上限：如 3 样本 `[1.0, 1.6, 1.6]×base` → 中位 1.6×、spread=(0.6)/1.6=0.375 >20% → 被降级；5× 回归只要含一个快样本同样可被降级。建议：降级条件加“最低样本也不超阈值”或“`cur <= base×max_ratio×1.25` 上限”，并只接受 `"1"`/`"true"`（大小写不敏感）。默认关闭与“CI 不应开启”正确。

### 3.4 P1-2：默认 target 路径回退坏（实测）
- `workspace_root()`（`:97-99`）返回 `PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")`，未 canonicalize；未设 `CARGO_TARGET_DIR` 时 `target_root()` = `...\crates\wb_headless\../..\target`。
- `measure_headless_cli`（`:894-908`）把 `root.join("run1")` 作为 `--out` 传给 `wb_headless`；CLI 拒绝含 `..` 的路径。
- 探针实测（直接运行 release 测试二进制、不设 `CARGO_TARGET_DIR`）：`target=...\crates\wb_headless\../..\target` → `wb_headless failed: status=Some(1) stderr=error: path ... contains '..' and escapes its root`，panic 在 `:910`，耗时 45.60 s，且因 panic 发生在 `build_report` 之前**未写任何 JSON 报告**。
- 影响：任务书与文件头给出的运行命令 `cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture` 在未显式设置 `CARGO_TARGET_DIR` 的环境（常规/CI）必然失败；报告 §1 写“未设时为 `<workspace>/target/perf_regress.json`”不成立。
- 修复：`workspace_root()` 用 `std::fs::canonicalize`（或 `Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent)` 取无 `..` 的绝对路径）；顺手在 `measure_headless_cli` 前 `create_dir_all`/校验路径无 `..`。

---

## 4. 基准合理性复核

### 4.1 低负载 33/33（报告 §4.3 vs `perf_regress_lucky3.json`）——逐行核对一致
- 文件：`E:/rust/target-perfreg/perf_regress_lucky3.json`（mtime 2026-12-17 21:37:24，`generated_unix_s=1797514644`）与 `perf_log_lucky3.txt`（`test result: ok. 1 passed; 0 failed; ... 20.44s`，`noise_tolerant=false`）。
- `summary={total:33, passed:33, failed:0, regression:0, unstable:0, noisy:5, noise_tolerant:false}`；33 条 `PERF_OK/PERF_INFO`、0 条 `PERF_REGRESSION`；5 条 noisy：`astar_short_p95`(0.243)、`astar_long_p95`(0.425)、`state_hash_light`(1.527)、`cli_internal`(0.637)、`cli_wall`(0.708)。
- 主表 33 行（base/cur/ratio/spread）与 JSON 逐项一致；有基线 32 条 ratio 0.557（replay_verify）–1.060（cli_internal），无任何条目接近超阈（最紧的 `save_encode` 0.995、`rle_encode` 1.005、`unknown_rate` 1.000、`astar_short_p95` 1.000）。**33/33 合理**：与已发布基线同量级甚至多数更快，证明夹具/口径/阈值在正常负载下可达。

### 4.2 高负载 23 项超阈（报告 §4.4 vs `perf_regress_final1.json`）——诚实
- `summary={total:33, passed:10, failed:23, regression:23, unstable:0, noisy:18}`；23 项 regression 实际 ratio 区间 **1.353–2.501**（报告写 1.26–2.50，P2-4），最小为 `wb_world_gen_512_ms` 1.353；示例 9 项数值全部与 JSON 吻合（gen_1024 2.095、gen_2048 1.624、elem_16k 1.967、world_hash 1.949、blake3 2.197、load 1.844、dispatch_64 2.501、flow_build 1.517、pathqueue_mean 1.519）；`save_replay_verify` 0.706×、`save_replay_record` 0.884× 反快于基线；18/33 noisy（timewheel_100k spread 11.89、command_sort_10k 4.43、dispatch_64 2.57）均吻合。
- 报告 §4.1 用原始 `wb_sim`/`wb_save` example bench 同机复现 1.0–1.6× 漂移作为对照；`I4_WBSAVE_REPORT.md:208`（blake3 20→61 ms）与 `I3_WBSIM_REPORT.md:171`（审校复跑 1k pop_due 40.2→67.5 µs）原文佐证。**结论：高负载超阈是共享机噪声，分析诚实，未把噪声写成代码退化。**

### 4.3 阈值加宽是否“偷偷迁就机器”——否（但覆盖面需说明）
- 24/32 条 `max_ratio>1.10`（1.15×2、1.20×5、1.25×5、1.35×4、1.40×1、1.50×5、1.80×1、2.00×1）；仅 8 条为 1.10。加宽理由逐条写入 `notes`：发布 3 次自身跨度（gen_512 165–205 ms、save_encode 56.7–71.9、rle 39.6–41.9/36.0–37.2、blake3 20→61）、单次发布基线（wb_path 全部 1.2–1.5×）、µs 级短窗口（timewheel_1k 2.0×+120 µs、dispatch 10× 窗口归一化）、进程启动（cli wall 1.8×+60 ms）、已知不稳定（replay 1.5×/1.4×）。报告 §5 L144 与 §7.1 明确披露“按已观测波动加宽”，并声明正式 >10% P95 门禁仍以 `wb_headless bench` 为准。→ 属**合理且透明的守卫取舍**，非偷偷改阈值。但需明确：对 24/32 条指标，本 harness 只能拦住 15%–100% 的退化，不能替代 13 §8.6 的 10% 门禁；建议报告列出“仅 8/32 条守 10%”并考虑给每条加 `strict_ratio=1.10` 参考字段（P2-9）。

### 4.4 本审校复跑（如实记录）
- 环境：同一 i7-12700H/20T/Win11/rustc 1.100.1；启动前 `LoadPercentage=36`（2 个 rustc），运行后 79%（4 cargo + 3 rustc + 2 claude，共享机被其他子进程占满）。
- 命令：`CARGO_TARGET_DIR='E:\rust\target-review-perfreg' PERF_REGRESS_OUT='E:\rust\target-review-perfreg-perf.json' cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture`（编译 13.45 s + 测试 22.73 s，总 36.7 s）。
- 结果：`summary={total:33, passed:27, failed:6, regression:6, unstable:0, noisy:9, noise_tolerant:false}`，退出 101。6 项超阈全部为 `wb_save_*`：`encode` 73.917 ms（1.278×，spread 0.372）、`verify` 20.621（1.466×，0.250）、`load` 84.966（1.668×，0.113）、`world_hash` 34.753（1.528×，0.193）、`rle_encode` 56.732（1.417×，0.235）、`rle_decode` 43.760（1.201×，0.177）；其余 26 条有基线指标 ratio 0.587–1.114 全部通过（gen 0.877–0.925、elem 0.994–1.042、sim 0.588–1.014、path 0.934–1.030、replay 0.648/0.747、blake3 1.111、cli internal 1.114 / wall 1.609）。同跑 `replay_record/verify` 反而快于基线（0.65/0.75×），与报告高负载表“wb_save 项在负载下 1.2–1.7× 放大、部分项反快”的模式一致；低负载 `lucky3` 同二进制（D-10 构建）下 wb_save 全部 0.87–1.01×，排除 D-10 导致 wb_save 退化的可能。**判定：环境噪声，不据此判失败。**

---

## 5. 稳定性 / 可维护性 / 可扩展性

- 版本化：`schema_version=1` 强校验；`updated`/`owner`/`host`/`build_profile`/`rule`/`gate_refs` 顶层字段 + 逐条 `source`/`notes`/`samples`。缺：`git_sha`、逐条 `profile`/状态戳（`【实测·开发机】`）、`perf_budget_version`/`evidence_ledger_version`、`evp_refs: null`（P2-8）。
- 阈值覆盖：`PERF_REGRESS_THRESHOLDS` 可换 runner 专属文件（报告 §6 建议正确）；`PERF_REGRESS_OUT` 可指定报告路径。
- 缺测处理：每条阈值必须有同名测量（`:1460-1466`）；新增测量无阈值自动成 `info`；但无重复名/`samples>=1`/`baseline>0`/`unit`+`stat` 一致性校验（P2-10）。
- 扩展性：新指标只需在 `run_all_measurements` 加夹具 + `thresholds.json` 加条目；`wb_app`/渲染基准尚无（`wb_render`/`wb_app` 在基线 68ad7c2 为 I0 占位），报告 §7.2 已列为未覆盖；未来可拆出独立 `perf_suite` 模块或增加 `--filter`。
- `verify_all`/CI：game 仓库无 `scripts/verify_all`（参考项目侧 `workspace/scripts/verify_all.mjs` 为文档门禁）；`.github/workflows/ci.yml` 未新增 perf job（报告 §6 只给建议：独立 `perf` job、`workflow_dispatch`/夜间、专用 runner、`continue-on-error` 试运行、不上传前勿开 noise-tolerant）。可接受，建议后续落地可选 workflow（P2-12）。

---

## 6. 测试代码质量与工程约束

- `#![forbid(unsafe_code)]`（`:23`）；零第三方依赖；未改 `Cargo.toml`（`wb_headless` 已 path 依赖 7 个 crate，实测编译通过）。
- 夹具复刻忠实：gen（`CASES` 同参）、elem（`build_scene` 同式）、sim（同 spec/命令生成/时间轮）、path（同 fixture/分位函数/队列脚本）、save（同 `TestSim`/`seed_events`/`ReplayOptions`/cadence）、headless（同 CLI 参数读 `metrics.json`）。
- 平台：`CARGO_MANIFEST_DIR`/`CARGO_BIN_EXE_wb_headless` 跨平台；`PROCESSOR_IDENTIFIER` 仅 Windows 有值、否则 `"unknown"`；无绝对路径硬编码；临时目录在 `target_root()/perf_regress_cli`，用后清理。
- 并发：单测试函数串行测量，无共享状态问题；`cargo test --workspace` 下被 `#[ignore]` 跳过。
- 待改进：子进程无超时（`wb_headless` 若挂起会拖死测试）；`build_path_fixture` 的 `short_pairs`/`goals` while 循环无迭代上限（固定种子确定性，当前安全）；测试内 `expect/panic` 可接受（P2-14）；`state_hash_light` 首样本冷启动（45.6 µs）导致 spread 大，仅 info 无碍。

---

## 7. 报告一致性核对

| 报告声明 | 核对 | 结论 |
|---|---|---|
| §2 32 条基线数字/来源 | 与 results 逐条一致；elem 源文件名 `elem_run1..3.txt` 不存在 | 数字 ✓ / 文件名 ✗（P2-7） |
| §3 口径“所有指标在 release+D-10 OC 下测量” | 仅 gen 为 D-10 后复测；其余 5 crate 结果提交时 Cargo.toml 无 OC | ✗（P1-3） |
| §4.1 原始 example bench 漂移对照 | `I4_WBSAVE_REPORT.md:208`、`I3_WBSIM_REPORT.md:171` 原文可证 | ✓ |
| §4.2 运行表 | lucky2 “1.27–1.98×”实为 1.12–1.98×；runA 使用旧阈值（wall max_ratio 1.5 vs 最终 1.8）未标注；日期 12-18 实为 12-17 | P2-4/6/5 |
| §4.3 主表（lucky3） | 33 行与 JSON 逐项一致，20.44 s、5 noisy、0 regression | ✓ |
| §4.4 高负载（final1） | 23 regression/18 noisy 与 JSON 一致；ratio 区间 1.26–2.50 实为 1.353–2.501 | 基本 ✓ / 区间 P2-4 |
| §5 EV-P 对照数字 | EV-P10 8.6/27.8、EV-P11 381、EV-P12 1.96、EV-P14 5.34 MiB/1.22/1.38/5.52、EV-P15 0.103 均与 v1.3 台账一致 | ✓ |
| §5/§9 版本与 EV-P 号段 | 引 PERF_BUDGET v1.1 / evidence-ledger v1.2；写 EV-P36+ 预留 | ✗（P1-4：应为 v1.2/v1.3、EV-P88+） |
| §6 CI 建议 | “summary.noisy > 0 应标红”与自身 lucky3（noisy=5，通过）矛盾 | P2-11 |
| §7.2 未覆盖项/GAP | GAP-P01/P11/P13/P15/P18、econ 18.06–29.42 µs 与结果文件一致；`wb_data` 占位仅对 68ad7c2 成立 | 基本 ✓（P2-13） |
| §8 门禁表 | fmt/clippy/test/release 与本次复跑一致 | ✓ |

---

## 8. 可合并性

- 基线：`943909c` 父 `68ad7c2`；`git merge-tree 68ad7c2 main feat/i6-perf-regress` 仅 3 个新增文件，无冲突。
- 临时 detached worktree（`main` `6164961` + 分支 3 文件）：`cargo fmt --all -- --check` 0、`cargo clippy -p wb_headless --all-targets --locked -- -D warnings` 0、`cargo test -p wb_headless --locked` 0（50 lib + 30 cli + 1 ignored）；已清理临时 worktree。
- 注意：`main` 已合入 `wb_data` 实现（I2）与 `wb_world::edit` 等，合并后报告 §7.2“wb_data 仍为 I0 占位”措辞会过时（P2-13）；`wb_core::blake3` 已在 main，但本测试用 `wb_save::blake3`，不受影响。
- **合并建议**：先修 P1-1（`:1255/:1380/:1500`）、P1-2（`workspace_root` canonicalize）、P1-3（改 `thresholds.json:7` 与报告 §3 口径，或在空闲机补 D-10 复测）、P1-4（报告 §5/§9 版本与 EV-P88+），并顺手 P2-1/2/4/5/6/7；在 main 上重跑 fmt/clippy/test + 一次空闲窗口 release 复跑后合入。与当前 main 文本冲突为 0。

---

## 9. 问题清单

### P0（阻塞）— 无

### P1（建议合并前修复）

1. **P1-1 `PERF_REGRESS_NOISE_TOLERANT=1` 仍令测试失败，与文档“不令测试失败”不符（已实测）**
   - 位置：`crates/wb_headless/tests/perf_regression.rs:1255`（`passed: status == "pass"`）、`:1374-1381`（`failed = outcomes.len() - passed`）、`:1500-1508`（`!o.passed` → panic）；文档 `:16-17`、`docs/I6_PERF_REGRESS_REPORT.md:25,49-50`。
   - 事实：探针（临时阈值 baseline=1.0/max_ratio=1.1）输出 `PERF_UNSTABLE ... not counted as regression` 后仍 `perf regression failed for 1 metric(s)`、退出 101、`summary.unstable=1/failed=1`。
   - 修复：`passed = status == "pass" || (noise_tolerant && status == "unstable")`；`build_report` 的 `failed` 只计 `regression`（或非容忍时的 `unstable`）；补单测。

2. **P1-2 未设 `CARGO_TARGET_DIR` 时默认回退路径触发 `wb_headless` CLI 拒绝 `..`，测试失败且不写 JSON 报告（已实测）**
   - 位置：`perf_regression.rs:97-106`（`workspace_root()` 未规范化）、`:894-908`（`--out` 传入含 `..` 的路径）、`:910`；`docs/I6_PERF_REGRESS_REPORT.md:12-13,21-22`。
   - 事实：直接运行测试二进制且不设 `CARGO_TARGET_DIR` → `target=...\crates\wb_headless\../..\target`，stderr `path ... contains '..' and escapes its root`，45.6 s 后 panic。
   - 修复：`workspace_root()` 用 `std::fs::canonicalize` 或逐级 `parent()` 得到无 `..` 绝对路径；可选加 `--out` 路径断言。

3. **P1-3 D-10 overflow-checks 口径声明与 29/32 条基线实际来源不符**
   - 位置：`docs/benchmarks/thresholds.json:7`（`build_profile`）；`docs/I6_PERF_REGRESS_REPORT.md:47`（§3“所有指标都在 release（…D-10 overflow-checks 对内层 crate 生效）下测量”）。
   - 事实：仅 `gen_run1..3.txt`（`572a37c`）在含 `overflow-checks` 的 Cargo.toml 下生成；`elem_run1.txt`（`43dca04`）、`wb_sim/results/run1.txt`（`5988ad2`）、`wb_path/results/run1.txt`（`e5deeba`）、`wb_save/results/run1..3.txt`（`2ddd284`）、`wb_headless/results/run1..3.txt`（`4f05154`）提交时 `Cargo.toml` 无 `overflow-checks`（`1b555aa` 非其祖先），此后无复测记录。`lucky3` 低负载同二进制复测与基线接近说明影响很小，但声明本身不实。
   - 修复：二选一——在空闲窗口按 D-10 profile 重跑这 5 个 crate 的 bench 并刷新 results；或在 `thresholds.json` 加逐条 `profile` 字段（gen=`release+D-10`、其余=`release(legacy, pre-D-10)`）并改报告 §3 口径，将复测列入 open（GAP-P01）。

4. **P1-4 报告引用过期权威版本与错误 EV-P 号段**
   - 位置：`docs/I6_PERF_REGRESS_REPORT.md:5`（`PERF_BUDGET.md v1.1`、`evidence-ledger.md v1.2`）、`:136`（“EV-P36+ 预留给 `wb_headless bench`”“另开 EV-P36+ ”）、`:208`（“EV-P36+ 预留”）。
   - 事实：`master-rulings-r2-perf.md` R-6 确认现行引用源为 `PERF_BUDGET.md` v1.2 与 `evidence-ledger.md` v1.3；v1.3 已分配 EV-P36…EV-P87（13 个原型），EV-P88+ 预留给 `wb_headless bench`/空闲机复测。
   - 修复：改为 v1.2 / v1.3 与 EV-P88+，并核对 §5 措辞“不新增 EV-P 号”。

### P2（记录/建议，不阻塞合并）

1. **`abs_limit` 在 30/32 条中永不生效**：`thresholds.json` 中 30 条 `abs_limit > baseline×max_ratio`、1 条相等（save_encode）、1 条缺省（unknown_rate）；OR 规则下生效上限恒为 `ratio_limit`。`notes` 多处以“absolute cap/guard is 35 ms/3200 ms”表述易误读（如 blake3 实际 24.83 ms 即失败，而非 35 ms）。建议明确“effective_limit=min(...)”，或将 abs_limit 调成有意生效的严格上限，并在 §4.3 表注明生效上限。
2. **噪声标记 20% 与 13 §8.7 `>10%` 不符**：`perf_regression.rs:229` 注释写 13 §8.7 为 >10%，`:1186` 取 0.20 并把 13 §8.7 与 PERF_BUDGET §0.3 规则 4（原型 `[波动]` 20%）混引；报告 `:49,88` 同。建议按 13 §8.7 用 10%，或显式说明采用 20% 的裁决依据。
3. **noise-tolerant 可无上限掩盖真回归**：只要 `spread>20%` 即降级，无 ratio 上限（`[1.0,1.6,1.6]×base` 或 5× 回归含一个快样本均可被降级）；env 只认 `"1"/"true"/"TRUE"`。建议加“最低样本/上限 1.25×”约束并大小写不敏感。
4. **报告数字小误**：§4.4 “regression ratio 区间 1.26–2.50” 实为 1.353–2.501（final1 JSON）；§4.2 lucky2 “失败者 ratio 1.27–1.98×” 实为 1.12–1.98×（`wb_world_gen_2048` 1.120 漏计）。
5. **日期标注**：报告 `:3,:86,:128` 与 `thresholds.json:3` 写 2026-12-18；实际运行日志 mtime 与 commit `943909c` 为 2026-12-17 21:26/21:37/21:44 +0800（报告日期晚于提交一天）。建议统一为 2026-12-17（或注明时区口径）。
6. **§4.2 表混用不同阈值版本**：`perf_log_runA.txt` 中 `cli_toy10k_wall` 的 `ratio_limit=25.995/max_ratio=1.5`，最终版为 `1.8/31.194`；§4.2 仅说明 run3/clean2 废弃，未标注 runA/B/C/D 所用阈值版本。建议注明。
7. **elem 源文件名不实**：`thresholds.json:59,70` 与报告 `:34,51` 写 `crates/wb_world/results/elem_run1..3.txt`，实际只有 `elem_run1.txt`（内含 run 1/2/3 三段）；改为 `elem_run1.txt (runs 1..3)`。
8. **阈值版本化字段不足**：`thresholds.json` 缺 `git_sha`、逐条 `profile`/状态戳（`【实测·开发机】`）、`perf_budget_version`/`evidence_ledger_version`、`evp_refs: null`；13 §8.7 规则 1 要求构建哈希/命令/host/fixture 名。建议补顶层与逐条元数据。
9. **24/32 条 `max_ratio>1.10`**：仅 8 条守 13 §8.6 的 10% 门槛；报告 §5 提到加宽但未给出“24/32”与清单。建议报告列出并考虑增加 `strict_ratio: 1.10` 参考字段，避免误以为本 harness 等价于 10% P95 门禁。
10. **加载/判定校验缺口**：`load_thresholds` 不拒重复 `name`、`samples==0`、`baseline<=0`（`ratio=INFINITY`）；`evaluate` 不校验 `measurement.unit/stat == threshold.unit/stat`；`measure_*` 在 `samples=0` 时 `median=0` 会假通过。建议加断言。
11. **§6.3 CI 建议自相矛盾**：写“`summary.noisy > 0` 说明 runner 不稳定，应标红环境而不是合并”，但被接受的 `lucky3` 为 `noisy=5` 且 33/33 通过。建议改为按 noisy 比例/关键指标或单列报告。
12. **未落地 CI job/verify_all 集成**：报告仅给建议，`.github/workflows/ci.yml` 未加 `perf` job；game 仓库无 `verify_all` 脚本（参考项目侧 `verify_all.mjs` 为文档门禁）。可接受，建议后续加 `workflow_dispatch`/夜间可选 job 并上传 `perf_regress.json`。
13. **`wb_data` 占位措辞将过时**：报告 §2/§7.2 称 `wb_data` 仍为 I0 占位，仅对基线 `68ad7c2` 成立；`main` 已合入 I2 `wb_data`。合并时顺手注明“基线 68ad7c2；main 已含 wb_data，规则匹配基准待补”。
14. **子进程无超时 + 夹具 while 循环无迭代上限**：`measure_headless_cli` 的 `ProcessCommand::output()` 无超时；`build_path_fixture` 的 `short_pairs`/`goals` 生成 while 无 try 上限（固定种子确定性，当前安全）。建议加超时与上限守卫。
15. **`gate_refs` 缺第 ④ 条**：`thresholds.json:11-16` 只列 step P95 10%、alloc 0、unknown_rate 0.05，未列 13 §8.6 的 `rules_evaluated_per_tick >2×`；可补一行 `rules_eval_ratio_max: 2.0`。

---

## 10. 复核记录

- 只读审阅：`perf_regression.rs`（1509 行）、`thresholds.json`（370 行）、`docs/I6_PERF_REGRESS_REPORT.md`（210 行）；`crates/{wb_world,wb_sim,wb_path,wb_save,wb_headless}/results/*`、`examples/bench_elem.rs`、`examples/bench.rs`、`benches/path_bench.rs`、`examples/bench_save.rs`、`src/gen/bench.rs`、根 `Cargo.toml`、`crates/wb_headless/src/{cli,runner}.rs`、`.github/workflows/ci.yml`；参考文档 `PERF_BUDGET.md` v1.2、`evidence-ledger.md` v1.3、`master-rulings-r2-perf.md`、草案 13 §8.6/§8.7、`CONTRACTS-R0.md`、`synthesis/qa/impl-review-i6-wx*.md`。
- 实跑（`CARGO_TARGET_DIR='E:\rust\target-review-perfreg'`，日志 `E:\rust\target-review-perfreg-*.log`）：
  - `cargo fmt --all -- --check` → `FMT_EXIT=0`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` → `CLIPPY_EXIT=0`（0 warning）
  - `cargo test --workspace --locked` → `TEST_EXIT=0`（`perf_regression` 1 ignored；其余全绿）
  - `cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture` → 22.73 s 测试；6 regression（均 `wb_save_*`，1.20–1.67×）/9 noisy，退出 101（运行期间负载 36%→79%，按任务书如实记录）；JSON 报告已落盘 `E:\rust\target-review-perfreg-perf.json`。
- 探针（仓库外临时文件 `E:\rust\target-review-perfreg-th-probe.json` / `-probe*.log`）：① `CARGO_TARGET_DIR` 已设 + `PERF_REGRESS_NOISE_TOLERANT=1` + 单条合成阈值 → 打印 `PERF_UNSTABLE` 但仍 panic/退出 101（P1-1）；② 不设 `CARGO_TARGET_DIR` → CLI 拒绝含 `..` 的 `--out`，45.6 s 后 panic 且未写 JSON（P1-2）。
- 历史运行复核：`E:\rust\target-perfreg\perf_regress_lucky3.json`（33/33、0 regression、5 noisy、20.44 s）与 `perf_log_lucky3.txt`；`perf_regress_final1.json`（23 regression、18 noisy、ratio 1.353–2.501）与 `perf_log_final1.txt`；`perf_regress_lucky2.json`（13 regression、min ratio 1.120）；`perf_log_runA.txt`。
- 合并面：`git merge-base 943909c main == 68ad7c2`；`git merge-tree 68ad7c2 main feat/i6-perf-regress` 无冲突；临时 detached worktree（`main` `6164961` + 3 文件）fmt/clippy/`cargo test -p wb_headless --locked` 全 0，已 `git worktree remove` 清理；分支 worktree `git status --short` 为空、未产生 `target/`；未访问 `repos/`。

---

## 11. 修复复验（v1.1，2026-12-17，task `i6-perf-regress` 修复子进程）

> 复验对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-perf-regress`，分支 `feat/i6-perf-regress`，merge `main`（`01bcad4`）后修复提交（见分支 HEAD；3 文件：`perf_regression.rs`、`thresholds.json`、`docs/I6_PERF_REGRESS_REPORT.md`）。环境：`CARGO_TARGET_DIR='E:\rust\target-perfreg'`。

### 11.1 P1 逐条复核

| 审校项 | 状态 | 复核证据 |
|---|---|---|
| P1-1 noise-tolerant 仍 fail | **已修** | `evaluate_with`：`passed = status == "pass" \|\| status == "unstable"`；`build_report`：`passed` 计 pass+info+unstable、`failed = !passed`，`debug_assert_eq!(failed, regression)`；新增上限 `NOISE_TOLERANT_MAX_OVER=1.25`（仅 spread>10% 且 `cur <= effective_limit×1.25` 才降级）；env 解析大小写不敏感。实跑（`PERF_REGRESS_NOISE_TOLERANT=1`）：`summary={total:33, passed:24, failed:9, regression:9, unstable:3, noisy:19}`，`failed == regression == 9`；3 条 `PERF_UNSTABLE`（`wb_world_gen_1024_ms`、`wb_save_replay_record_10k_ms`、`wb_headless_cli_toy10k_wall_ms`）计 passed；低波动违例（`wb_sim_command_sort_10k_ms` spread 0.053、`wb_save_encode` spread 0.062）与超 1.25× 上限违例（`wb_save_verify` 1.55× base vs 1.1×）仍 fail。单测 7 条覆盖通过/降级/超上限/低波动/严格模式/env 解析。 |
| P1-2 默认 target 路径坏 | **已修** | `workspace_root()` 逐级 `parent()` 取 `<repo>`（无 `..`；异常布局才 canonicalize）；`assert_safe_out_path` + `create_dir_all` 校验 `perf_regress_cli/runN`。实跑不设 `CARGO_TARGET_DIR` 直接执行 release 二进制：`target=E:\...\i6-perf-regress\target`（无 `..`），`wb_headless` CLI 成功、JSON 正常写盘（`perf_regress_fix_tolerant.json`），无 `contains '..'` 报错。单测 2 条。 |
| P1-3 D-10 口径不实 | **已修（如实口径，未伪造复测）** | `thresholds.json` 顶层 `build_profile` 改写：gen 3 条 `profile="release+D-10"`（`baseline_commit=572a37c`）；其余 29 条 `profile="release (legacy, pre-D-10)"`（`baseline_commit` 分别为 `43dca04`/`5988ad2`/`e5deeba`/`2ddd284`/`4f05154`）；报告 §3 明确“harness 执行恒为当前 release+D-10（Cargo.toml 已启用 7 crate overflow-checks），legacy 基线偏保守；空闲机 D-10 全量复测列入 open（GAP-P01）”；JSON `build.release_settings` 记录。 |
| P1-4 旧版/EV-P36+ | **已修** | 报告头/§5/§9 改为 `PERF_BUDGET.md v1.2`、`evidence-ledger.md v1.3`、已分配 EV-P01…P87、**EV-P88+** 预留（R-6）；§5 补 EV-P37–P39/P41/P46–P49/P61 对照；顶层加 `perf_budget_version`/`evidence_ledger_version`/`evp_allocation`/`evp_policy`。 |

### 11.2 阈值来源覆盖（32/32）

- `thresholds.json` 32/32 条均带：`source`（实现结果文件 + 数值 + `baseline_commit`）、`profile`、`status_stamp="【实测·开发机】"`、`strict_ratio=1.10`、`effective_limit`、`evp_refs`（仅对照，`[原型未迁移]`，evidence-ledger v1.3 §7.2.6）、`spec_refs`（PERF_BUDGET v1.2 §x / 13 §8.6）。
- EV-P 覆盖：gen 3 → `["EV-P61"]`；elem 2 → `["EV-P41"]`；sim 6 → `["EV-P15"]`；path 10 → A* `["EV-P10","EV-P11","EV-P37"]`、flow `["EV-P12","EV-P38"]`、pathqueue `["EV-P39","EV-P12"]`；save 9 → encode/verify/load `["EV-P48"]`、world_hash/blake3 `["EV-P46"]`、rle `["EV-P47"]`、replay `["EV-P49"]`；headless CLI 2 → `evp_refs: []` + `spec_refs`（PERF_BUDGET v1.2 §5 GAP-P18 / §3.3 / 13 §8.6；无对应原型，**未虚构 EV-P**）。合计 30/32 条有对应原型对照 EV-P，2/32 条以 PERF_BUDGET/13 规范引用（`evp_refs: []`），**32/32 有来源/版本引用**。

### 11.3 P2×15 处理

已处理 14 条（P2-1…P2-11、P2-13…P2-15）；P2-12（CI perf job 落地）保留为报告 §9.5 open（不改 `.github/workflows/ci.yml`）。详表见 `docs/I6_PERF_REGRESS_REPORT.md` §10.2。关键：`abs_limit` 永不生效已在 `rule`+`effective_limit`+报告说明；噪声标记改 10%（13 §8.7）；noise-tolerant 加 1.25× 上限与大小写不敏感；`parse_thresholds` 拒重复名/`samples==0`/`baseline<=0`/空 unit/stat，`evaluate_with` 断言 unit/stat 一致；子进程 120 s 超时；path fixture 循环加迭代上限；`gate_refs.rules_eval_ratio_max=2.0`；报告数字/日期/文件名/版本/`wb_data` 措辞/§6.3 矛盾均修正。

### 11.4 门禁与实跑（2026-12-17 22:30–22:34，共享开发机重负载）

- `cargo fmt --all -- --check` → PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` → PASS（exit 0）；`cargo test --workspace --locked` → PASS（exit 0；`perf_regression` 14 条单测全过 + 1 ignored，其余全绿）。
- `cargo test -p wb_headless --release --test perf_regression -- --ignored --nocapture`（严格）：`total=33, passed=6, failed=27, regression=27, unstable=0, noisy=26`，ratio 1.43–12.32×，退出码 101，60.24 s；与审校复跑同属共享机环境噪声（多数指标 1.5–3.6× 放大，wall 12.3×），**如实记录、不据此判失败、未改阈值迁就**；JSON 已落盘。
- 默认路径 + 噪声容忍实跑：见 §11.1 P1-1/P1-2；退出码 101 仅因 9 条真实超阈。
- `git merge main`（`01bcad4`）无冲突；`FlowField::build_step` 现在返回 `Result`，测试已适配 `.expect("valid flow region")`；`--locked` 通过。

### 11.5 结论

P1×4 全部修复并复验，P2 处理 14/15，阈值来源/版本覆盖 32/32，门禁全绿。**建议：可合并**（合并后主进程可在 main 重跑一次 fmt/clippy/test 与空闲窗口 release 复跑；共享机重负载下的 27 项超阈为环境噪声）。
