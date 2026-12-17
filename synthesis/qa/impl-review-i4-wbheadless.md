# I4 `wb_headless` 无头运行器实现审校报告（task `i4-wbheadless`，commit `4f05154`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i4-wbheadless`，分支 `feat/i4-wbheadless`，commit `4f05154`（父 `9d94a75`；`main` 为 `b210788`）。`git diff --stat 9d94a75..4f05154`：15 文件 / +8042 −10 —— `crates/wb_headless/src/{lib,main,cli,bench,driver,json,report,runner,scenario_file,toy}.rs`、`tests/cli.rs`、`results/run{1,2,3}.txt`、`docs/I4_WBHEADLESS_REPORT.md`；未改根 `Cargo.toml`/`Cargo.lock`、其他 crate 或 CI。
> 权威依据：`CONTRACTS-R0.md` v0.3（`C-03/CRATE-14` §3.1、`C-04/GATE-*`、§4.7 可观测指标）、蓝图 R1 稿 `14-测试与验证策略.md` §2.3/§4.3/§4.4/§9/§10.1（`FirstDivergence`、`ScenarioFile`、`MetricsReport`/`TraceEvent`、`deny_unknown_fields`、`T-14-09`、退出码 0 判据）、`13-性能工程与基准.md` §8.1–§8.3（`bench` 命令、`BenchReport` 契约）、`26-Demo与逻辑验证用例集.md` §1.1/§2/§8 与 fusion-notes §6/§7、`DEMO_VALIDATION_PLAN.md` §8.2、`game/docs/{DEV_STANDARDS,TESTING}.md`（worktree 版本）。
> 审校方式：只读审查全部源码/测试/报告/结果文件；在 worktree 内独立运行 fmt/clippy/test；用构建产物做 CLI 边界探测（临时目录位于 `E:/rust/target-review-wbhl/tmp-review`，已删除）；用 `git merge-tree --write-tree main 4f05154` 与“`git archive main` 快照 + 分支 `wb_headless`/报告覆盖到仓库外临时目录”做合并编译测试（临时目录已删除）。未修改游戏仓库任何文件，未做 git 写操作（复核前后 worktree 与 main `git status --short` 为空），未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbhl`（不写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 8.2 / 10｜P0×0、P1×4、P2×15。**

骨架质量好、范围克制、诚实度高：`scenario`/`bench`/`version`/`list`/`help` 与退出码 0/1/2 主干可用；`ScenarioFile` 零依赖 RON/JSON/平铺键值解析能直接解析 14 §4.3 样例；`SimDriver` trait 解耦清楚；`ToyDriver` 纯整数确定性（10k tick 双跑同哈希 `0x635f3c9c14eefac2`、trace 逐字节一致）；`MetricsReport` 覆盖 14 §4.4 全部必填字段、`BenchReport` 几乎覆盖 13 §8.3 全部字段；`--json` stdout 纯 JSON（成功/断言失败/错误三种情形均成立）；62 测试全过；`#![forbid(unsafe_code)]`、零第三方依赖、非测试代码无 `unwrap/expect/panic`；报告 O-1…O-14 对占位/玩具驱动/未接入项基本诚实；与 main `b210788` 无冲突，临时合并后 workspace 全测通过。

**4 条 P1**（均为契约级偏差，修复量小或需主进程裁决）：

1. **P1-1 `--json <file>` 文档用法不被接受**：13 §8.1（`... --json bench.json`）与 26 §2 CI（`bench --profile small --ticks 2000 --json bench.json`）把 `--json` 当“可选路径”；实现把它当布尔、用 `--out <file>` 写文件（`cli.rs:364,734`）。实测 `bench --profile small --ticks 5 --warmup 0 --json bench.json` → `error: unexpected positional argument 'bench.json'`，exit 1。所有照文档抄的基准/CI 命令都会失败。
2. **P1-2 `--scenario <name>` 语义冲突**：14 §10.1 与 26 §1.1 明确 `--scenario <name>` / `--run <name>` 为场景名别名；实现把 `--scenario` 用作 `ScenarioFile` 文件路径（`cli.rs:265-268,571-576`；报告 `docs/I4_WBHEADLESS_REPORT.md:268` O-9 已登记）。实测 `wb_headless scenario --scenario ignite_to_realm --out ...` → `error: missing scenario name`，exit 1。需主进程裁决（建议路径改 `--scenario-file`，`--scenario` 回归别名；或修订 14/26 文档）。
3. **P1-3 `BenchReport.host` 缺 `power_mode`**：13 §8.3 契约（`13-性能工程与基准.md:629`）的 `host` 含 `power_mode`；`HostInfo`（`report.rs:18-31,51-66`）只有 `renderer/gpu/cpu/ram_gib/os/software_renderer`，报告 §6.3（`I4_WBHEADLESS_REPORT.md:202`）亦漏列。26 章 PF-14 规定“`BenchReport` 字段见 13 §8.3；缺一视为无效报告，不得登记 EV-P”。
4. **P1-4 退出码 0 判据未完整执行（截图缺失 / 具名断言未求值仍 pass）**：14 §4.4 与 26 §1.1 规定“退出码 0 ⇔ 全部断言通过、四类产物齐全、`metrics.json` 必填字段齐全、截图在容差内；任一缺失视为未通过”。实现中 `ScenarioFile.screenshots[]` 仅登记（`runner.rs:367`、`runner.rs:591-605`），实测带 `ShotSpec` 的场景仍 `status=pass`、exit 0，且 `screenshots/` 目录不存在；具名断言（26 用例 ID）一律 `skipped` 且不计失败（`runner.rs:106-115,300-301`），仅含具名断言时仍 pass/exit 0。O-5 已诚实说明“不伪造 PNG”，但未在退出码/状态上体现“未完成”。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. CLI 子命令/参数与 13 §8/14/26 对齐 | 7.0 | 5 子命令与 `scenario`/`bench` 参数覆盖度高、缺参/未知参/非法值/`..` 逃逸/退出码主干正确；`--json <file>`、`--scenario <name>` 两处文档形状冲突；`--batch`/`--dual` 及 14/26 其他子命令未做（O-2 已声明本任务范围）；路径安全仅拒 `..`。 |
| 2. `ScenarioFile` / `SimDriver` / `ToyDriver` / JSON schema | 8.3 | 14 §4.3 RON 样例/JSON/平铺/注释均可解析；`SimDriver` 清晰；`ToyDriver` 10k 双跑同哈希（实测）；`--json` 纯 JSON；`MetricsReport` 必填字段齐全；`BenchReport` 仅缺 `power_mode` 且 `build.target` 恒 `unknown`；`FirstDivergence` 8 字段 vs 14 五项待裁决；未知字段不拒绝、具名断言不校验。 |
| 3. 测试（62）/安全/零依赖/无 panic/诚实度 | 8.5 | 40 lib + 21 集成 + 1 doctest = 62 全过；fmt/clippy -D warnings 全绿；零第三方依赖（cargo tree 仅 7 个 workspace crate）、`#![forbid(unsafe_code)]`、main CI unsafe 文本扫描干净；非测试代码无 unwrap/expect/panic；`--ticks` 无上限可触发大分配 abort；open 表总体诚实但漏登 8 项。 |
| 4. 可合并性 | 9.3 | 与 main `b210788` 零冲突文件（分支仅动 `crates/wb_headless/**` + `docs/I4_WBHEADLESS_REPORT.md`）；`merge-tree` 干净；临时合并后 `cargo test --workspace` 退出 0（含 wb_headless 62 项与 main 的 wb_sim 70 等）；合并顺序建议见 §6。 |
| **总评** | **8.2 / 10** | 可合并（建议先修 P1-1/P1-3/P1-4 或明确改文档，P1-2 由主进程裁决）；真实驱动适配待 wb_sim/wb_save 合并后另起任务。 |

---

## 1. 独立复核结果（实跑）

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | 通过（exit 0，无输出） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过（全 workspace 0 warning） |
| `cargo test --workspace` | 通过（exit 0） |
| `cargo test -p wb_headless` | **40 lib + 21 集成 + 1 doctest = 62 passed, 0 failed**（与报告 §7.1 一致） |
| `cargo tree -p wb_headless --edges normal` | 仅 `wb_api/wb_core/wb_data/wb_path/wb_save/wb_sim/wb_world`（7 个 workspace crate；无 bevy/wb_render/wb_app/第三方） |
| main CI 等价检查（`git show main:.github/workflows/ci.yml`） | `check_direct_deps wb_headless` 允许列表包含全部 7 依赖；unsafe 文本扫描本地实跑干净（`UNSAFE_SCAN_CLEAN`） |
| 10k tick 确定性（debug 构建 CLI 双跑） | 同哈希 `0x635f3c9c14eefac2`（与 `results/run*.txt` 一致）；`trace.jsonl` 逐字节相同；`metrics.json` 43 顶层键，14 §4.4 必填字段自检全为真 |
| `git merge-tree --write-tree main 4f05154` | 干净（仅返回 tree hash，无冲突，exit 0） |
| 临时合并验证（`git archive main` + 分支 `wb_headless`/报告 → `E:/rust/mergecheck-i4-wbhl`） | `cargo test --workspace` exit 0（wb_headless 40+21+1、wb_sim 70、wb_data 98 等全过）；临时目录已删除 |

---

## 2. 检查项逐条结论（PASS / FAIL / PARTIAL）

### 检查项 1：CLI 子命令/参数与 13 §8 / 14 / 26 约定；缺参/未知参/路径逃逸/退出码

**结论：PARTIAL**（主干 PASS；P1-1、P1-2、P2-6、P2-8、P2-9、P1-4）

| 子项 | 证据 | 结果 |
|---|---|---|
| 子命令 `scenario`/`bench`/`version`/`list`/`help`/`--version`/`-V`/`--help`/`-h` 与子命令内 `--help` | `cli.rs:479-509,529-560`；`tests/cli.rs:76-124` | PASS |
| 未知子命令/无子命令 → stderr + exit 1、stdout 空 | `cli.rs:505-508,521-525`；`tests/cli.rs:115-124` | PASS |
| `scenario` 位置名/`--run` 别名/重复报错/空名报错 | `cli.rs:300-306,321-333` | PASS（但 `--scenario` 语义见 P1-2） |
| `scenario` 参数：`--seed`（含 0x）、`--ticks`、`--out`、`--scenario`、`--commands`、`--asserts`、`--threads`、`--content`、`--size`、`--style`、`--map`、`--json`、`--flag=value` | `cli.rs:112-220,223-350`；`tests/cli.rs:127-519,693-792` | PASS（`--batch`/`--dual` 缺：P2-9） |
| 缺参（缺 name/缺 `--out`/缺值/下一 token 以 `--` 开头） | `cli.rs:178-200,328-334`；`tests/cli.rs:794-885`；单测 `cli.rs:850-871` | PASS |
| 未知参数（`--bogus`、`-z`、第二个位置参数、bench 位置参数） | `cli.rs:307-323,457-474`；`tests/cli.rs:805-809,1116-1133` | PASS |
| 非法值（`--seed abc`、`--ticks -1`、`--threads 0`、`--content C9`、`--size 100`、`--profile huge`、`--speed 0`） | `cli.rs:112-169,277-288,381-447`；`tests/cli.rs:460-462,816-822,1116-1133` | PASS |
| 路径逃逸（`--out ../x`、`--out a/../../b`、`--out ""`、bench `--out ../x.json`） | `runner.rs:67-80`；`cli.rs:259-264,451-456,723-733`；`tests/cli.rs:824-827,1124`；实测 `--out ""` → exit 1 | PASS（仅 `..`，见 P2-6） |
| 退出码 0/1/2（观测脚本 0；参数/解析/IO 1；断言/`expect_events` 失败 2；失败时 stdout 仍纯 JSON） | `runner.rs:60-64,378-382`；`cli.rs:701-710`；`tests/cli.rs:521-568,887-916,1135-1170`；实测 | PASS（退出码 0 完整判据见 P1-4） |
| `--json` stdout 纯 JSON（scenario 成功/失败、bench；错误 stdout 空；JSON == `metrics.json`） | `cli.rs:664-665,734-736`；`tests/cli.rs:337-364,888-916,919-991`；实测 | PASS |
| 13 §8.1 `bench` 参数：`--profile`（small/default/large/stress/all）、`--size`（512/1024/2048/full）、`--persons/--groups/--abstract/--animals`、`--threads/--ticks/--warmup/--seed`、`--content/--species/--rules`、`--tier-bench/--path-bench/--trace/--mem-sample-ms/--profile-paths`、`--speed/--wallclock`、`--json`、`--out` | `cli.rs:353-476`；`bench.rs:16-226`；`tests/cli.rs:919-1133` | PASS（`--json <file>` 见 P1-1；`--speed/--wallclock` 仅登记符合 O-6） |
| 13 §8.1/26 §2 文档命令形状 `bench ... --json bench.json` | `13-性能工程与基准.md:582,586,587,613`；`26-Demo与逻辑验证用例集.md:393`；`cli.rs:364,734` | **FAIL → P1-1**（实测 exit 1） |
| 14 §10.1/26 §1.1 `--scenario <name>` 为场景名别名 | `14-测试与验证策略.md:662`；`26-Demo与逻辑验证用例集.md:17`；`cli.rs:265-268,571-576` | **FAIL → P1-2**（O-9 已登记） |
| 14/26 其余子命令（`replay`/`longrun`/`fault`/`chaos`/`validate-content`/`gen`/`net-loopback`/`narrative-dry-run`/`bench-gen`/`bench render`/`--eco-run`/`--smoke` 等） | 报告 `I4_WBHEADLESS_REPORT.md:7,261`（O-2 声明本任务只交付 scenario/bench） | PARTIAL（范围延后，已登记） |
| 26 §1.1 scenario 可选 `--batch <n>`/`--dual` | `26-Demo与逻辑验证用例集.md:17`；`runner.rs:348`（`batch: 1` 硬编码） | **未实现 → P2-9** |

### 检查项 2：`ScenarioFile` 解析、`SimDriver` trait、`ToyDriver` 确定性、JSON 字段、`--json` 纯 JSON、`BenchReport`

**结论：PARTIAL**（确定性/解析/`MetricsReport`/纯 JSON PASS；未知字段、`FirstDivergence`、`BenchReport.host.power_mode`/`build.target` 与 14/26 文档冲突 PARTIAL）

| 子项 | 证据 | 结果 |
|---|---|---|
| 14 §4.3 RON 样例（`ScenarioFile(...)`、`CommandSeq`、裸标识符 `C1/Scenario/Watershed/ZoomTier::Mid`、嵌套 `params`、`EventPattern`、`ShotSpec`、`checkpoints`、尾逗号、注释） | `scenario_file.rs:1416-1486`；`tests/cli.rs:699-792` | PASS |
| JSON 子集 / 平铺 `key: value` / `#`、`//`、`/* */` 注释 / BOM / `0x`、下划线数字 / `\uXXXX`、`\u{...}` | `scenario_file.rs:344-648,691-951`；单测 `1488-1571` | PASS |
| 错误路径（空文件、缺值、缺逗号、未知 assertion kind、非法 content_tier、未闭合注释、尾随 token、坏命令文件） | `scenario_file.rs:1573-1588`；`tests/cli.rs:794-885` | PASS |
| 字段覆盖 `name/rng_seed/scenario_salt/size/style/content_tier/commands/ticks/assertions/expect_events/metrics/screenshots/checkpoints`（+ 别名 `seed/salt/map_size/content`、`map` 简写） | `scenario_file.rs:1285-1330` | PASS |
| 未知字段按 `deny_unknown_fields` 拒绝（T-14-09）与断言引用不存在用例 ID 报错 | `scenario_file.rs:1326,1333-1337,1640-1646`（仅 warning 且被丢弃）；`runner.rs:106-115`；`14 §9` L1 行 593、`T-14-09` 行 871 | **FAIL → P2-1 / P2-2**（实测 `mystery_field` + `"NO-SUCH-CASE-999"` → exit 0） |
| `ScenarioFile` RON 往返逐字段一致（T-14-09） | 全仓无序列化器（仅解析） | PARTIAL（未实现 → P2-1） |
| `SimDriver` trait（`init/step/state_hash/metrics/driver_name`）、`SimParams`、`StepReport`、`TraceEvent` | `driver.rs:12-191`；报告 §4 | PASS（骨架设计清晰；适配器 O-1） |
| `ToyDriver` 确定性：10k tick 双跑同哈希、同 trace、不同种子不同哈希、命令改变哈希/指标、越界命令不生效、每 100 tick 事件 | `toy.rs:126-218,238-320`；`tests/cli.rs:366-421`；**本次实测**：debug CLI 10k 双跑 hash 均 `0x635f3c9c14eefac2`，`trace.jsonl` 逐字节相同 | PASS |
| `TraceEvent` 14 §4.4 全字段（tick/phase/seq/kind/actor/target/reason/candidates[]/denied_reason/parent_event_id/cause_event_id）+ `detail` | `driver.rs:64-166`；`tests/cli.rs:279-298` | PASS（26 FN §6 的 `is_fact/is_narrative` 与整数 `phase` 见 P2-4） |
| `MetricsReport` 14 §4.4 必填字段：schema_version/git_sha/data_hash/content_hash/rule_hash/seed/map/ticks/mode/content_tier/step_ms{p50,p95,p99,max}/throughput_sps/speed_requested/speed_achieved/peak_mib/save_bytes/host{renderer,gpu,cpu}/software_renderer/warmup/batch/threads/fixture_path/fixture_sha256/test_name/process{…17 项}/invariants{7+details}/audit_violations | `report.rs:464-715,131-278,281-338`；`tests/cli.rs:157-276`；**本次实测**顶层 43 键、必填全为真 | PASS（占位哈希/0 值已在 `notes` 与 O-3/O-4 诚实标注） |
| `FirstDivergence` JSON：14 §2.3 五项 `observer/tick/action/event/resource_delta` | `report.rs:378-460`；`tests/cli.rs:550-560`；`14 §2.3` 行 99-121；`26 FN §6` 行 732 | PARTIAL：五项存在，但额外输出 `kind/expected/actual`（共 8 字段），`to_line` 只含四字段 → **P2-3**（O-12 已登记，待 12/14 裁决 O-14-04） |
| `--json` stdout 纯 JSON 且等于 `metrics.json` | 见检查项 1 | PASS |
| `BenchReport` 13 §8.3 顶层/`build`/`toolchain`/`step_ms`/`phase_ms_p95`(12 键)/`mem_mib`(11 键)/`speed`/`metrics`(20 键)/`alloc_per_step`/`invariants`/`audit_violations` | `report.rs:1090-1318,723-1088`；`bench.rs:350-483`；`tests/cli.rs:919-991` | PASS（字段名与顺序对齐；`entities_by_tier` 在 bench 用小写 `l0..l3` 与 13 一致，在 scenario 用 `L0..L3` 与 14 一致） |
| `BenchReport.host.power_mode` | `13-性能工程与基准.md:629`；`report.rs:18-31,51-66` | **FAIL → P1-3** |
| `BenchReport.build` 元数据：`rustc`/`target`/`lto`/`codegen_units` | `report.rs:742-757,783-790`；实测输出 `"rustc":"rustc 1.100","target":"unknown","lto":"thin","codegen_units":1`（debug 构建也如此）；`option_env!("TARGET")` 在普通 crate 编译期不会被 cargo 设置，恒 `unknown` | PARTIAL → **P2-5**（O-8 仅提 rustc/cpu/ram，未提 target） |
| `--profile all` 多档 JSON 形状 / `--size full`→stress | `bench.rs:183-226`；`report.rs:1305-1317`；`tests/cli.rs:1052-1113` | PARTIAL：13 §8.3 只定义单份 `BenchReport`；wrapper 与 `full` 为自定义扩展，O-11 已登记 → **P2-13** |
| 数值 `is_finite`/NaN 处理 | `json.rs:149-156`；`report.rs` 各统计来自整数纳秒；`json_nonfinite_sanitized_to_null` | PASS（非有限降级 `null` 而非 NaN；实际路径不产生 NaN） |

### 检查项 3：62 测试质量/边界；`#![forbid(unsafe_code)]`、零外部依赖、无 panic 路径；报告 open 诚实

**结论：PARTIAL**（硬指标 PASS；覆盖缺口与 open 漏项 P2）

| 子项 | 证据 | 结果 |
|---|---|---|
| 测试计数 62（40 lib：json 4 + scenario_file 9 + toy 4 + runner 4 + report 5 + bench 5 + cli 9；集成 21；doctest 1） | `tests/cli.rs:1-1170`；各模块 `#[cfg(test)]`；实跑 40+21+1 | PASS |
| 边界覆盖：缺参/未知参/缺值/非法值/路径 `..`/断言 pass/fail/`expect_events` 越界/`hash_equals` pass+fail/exit 1+2/坏文件/引号与 UTF-8/转义/非有限浮点/百分位/注释/`--profile all`/`--size full`/10k 确定性 | 见 `tests/cli.rs` 与各单测 | PASS（覆盖面好） |
| 测试缺口 | 无 `--json <file>`（13 文档形状）、无 `--scenario` 语义、无 `deny_unknown_fields`/未登记用例 ID 反例、无 `ticks=0`/checkpoint>ticks/`--out` 为已有文件或不可写/`--map`/`--style` 集成测试、无属性或模糊测试、无畸形输入不 panic 系统测试 | PARTIAL → **P2-13** |
| `#![forbid(unsafe_code)]` | `lib.rs:52`、`main.rs:3`；workspace lints `unsafe_code="forbid"`；main CI unsafe 文本扫描本地实跑 0 命中 | PASS |
| 零外部依赖 | `crates/wb_headless/Cargo.toml` 仅 7 个 path 依赖；`cargo tree` 无第三方；main CI normal/dev 白名单均空 | PASS |
| 无 panic 路径 | 非测试代码无 `unwrap/expect/panic!/unreachable!/todo!`；`report.rs:128` `sorted[idx]` 由 `clamp(1,n)-1` 守护；`runner.rs:269` 由 `cmd_idx < len` 守护；lexer 逐字节边界检查；JSON 解析器无索引越界 | PASS（例外：`Vec::with_capacity(params.ticks as usize)` / `bench` 同型，在 `--ticks u32::MAX` 时尝试 ~34 GiB 分配可能 abort → **P2-7**） |
| 报告 open 诚实 | O-1…O-14（`I4_WBHEADLESS_REPORT.md:256-273`）列明玩具驱动、占位哈希/指标、未接入截图、`--scenario` 语义冲突、`--profile all` 形状、真实性能未测；`metrics.json.notes` 与 `results/run*.txt` 均标“玩具占位”；`run*.txt` 三次哈希一致且与本次复跑一致 | PASS（漏登：`--json <file>` 冲突、`--batch/--dual`、未知字段不拒绝、具名断言跳过、`BenchReport` 缺 `power_mode`、`build.target` 恒 unknown、截图缺仍 exit 0、trace 无逐 tick 阶段 → 已在 P1/P2 合并列出） |

### 检查项 4：可合并性（main `b210788`，本分支基于 `9d94a75`）

**结论：PASS**

- 自 `9d94a75` 起 main 改动文件：`.github/workflows/ci.yml`、`Cargo.toml`、`README.md`、`crates/wb_sim/{Cargo.toml, src/lib.rs, src/{budget,command,freq,phase,schedule,timewheel}.rs, examples/bench.rs, results/run1.txt, tests/pipeline_smoke.rs}`、`docs/{DEV_STANDARDS,TESTING,I3_WBSIM_REPORT,TOOLCHAIN_COMPLIANCE_REPORT}.md`。本分支只新增/修改 `crates/wb_headless/**`（含 `lib.rs`、`results/run*.txt`）与 `docs/I4_WBHEADLESS_REPORT.md`——**无共同修改文件，无文本冲突**。
- `git merge-tree --write-tree main 4f05154` → 干净（无冲突）。
- 临时合并快照实跑 `cargo test --workspace` → exit 0（wb_headless 40+21+1 全过；main 侧 wb_sim 70、wb_data 98 等全过）。语义上 `wb_headless` 目前仅 `use wb_sim/wb_save/... as _;`，未调用它们的 API，不受 main 的 `wb_sim` 新实现影响；根 `Cargo.toml` 在 main 新增的 release profile 不影响本分支。
- main CI 门禁兼容：`check_direct_deps wb_headless` 允许集包含 7 个依赖；unsafe 文本扫描干净；零第三方符合 normal/dev 白名单为空口径。
- **合并顺序建议**：
  1. 先合 `feat/i4-wbheadless`（`4f05154`）到当前 main `b210788`（`--no-ff`；建议合并前先由主进程裁决/修 P1-1/P1-2/P1-3/P1-4，或接受为已知 O 项）；合并后重跑 fmt/clippy/test。
  2. 再合 `feat/i4-wbsave`（与 main 冲突面在 `Cargo.lock`/`wb_save/Cargo.toml`，与本分支零重叠；两者无编译耦合，可互换顺序）。
  3. 之后 `i5-wbrender`、`i2-wbdata`/`i2-wbmod` 等触及根 `Cargo.toml`/`Cargo.lock` 的分支先 rebase 到最新 main 再合（它们的冲突不来自本分支）。
  4. 真实 `SimDriver` 适配器（`wb_sim::Simulation` → `SimDriver`、`wb_api::Command`、`wb_save` 检查点/回放）应基于合并后的 main（含 `wb_sim` + `wb_save`）另起任务，并顺带替换 FNV 占位哈希、接入 `process/invariants/phase_ms_p95/mem_mib`、`--batch`/`--dual`、以及按裁决修正 `FirstDivergence` 与 `--json`/`--scenario` 形状。

---

## 3. CLI 实测探针（debug 构建 `wb_headless.exe`，临时目录已删）

| 命令/场景 | 观察 | 判定 |
|---|---|---|
| `scenario x --out ""` | `error: path must not be empty`，exit 1，stdout 空 | PASS |
| `scenario z --ticks 0 --out <abs> --json` | exit 0；JSON 顶层 43 键；`ticks=0`、`hash` 为初态 | PASS（`ticks=0` 无测试：P2-13） |
| `bench --ticks 0 --warmup 0 --json` | exit 0；`step_ms` 全 0、`throughput_sps=0`、`events_per_tick=0` | PASS |
| `bench --mem-sample-ms abc --ticks 1 --warmup 0 --json` | exit 0（值未校验） | 瑕疵 → P2-8 |
| `scenario abs --ticks 1 --out E:/.../absout`；`--out .` | exit 0，7 文件写入绝对路径/cwd | 仅拒 `..` → P2-6 |
| `bench --profile small --ticks 5 --warmup 0 --json bench.json` | exit 1，`error: unexpected positional argument 'bench.json'` | **P1-1** |
| `scenario --scenario ignite_to_realm --out ...` | exit 1，`error: missing scenario name` | **P1-2** |
| `ScenarioFile(name:"unk", ticks:5, mystery_field:42, assertions:["NO-SUCH-CASE-999"], screenshots:[ShotSpec(...)])` | exit 0；`mystery_field` 静默忽略；断言 `skipped`；`screenshots_planned=1` 但输出无 `screenshots/` | **P2-1/P2-2/P1-4** |
| 10k tick 双跑 `--seed 3271 --json` | 哈希相同 `0x635f3c9c14eefac2`；`trace.jsonl` 逐字节相同；`trace_events=100` | PASS |
| `bench --size full --content C2 --ticks 20 --warmup 0 --json` | `profile=stress`、`size=2048`、`size_label=full`、`content_tier=C2`、`abstract_pop=200000` | PASS（扩展，P2-13） |

---

## 4. 问题清单（按严重度）

### P0（0）
无。

### P1（4）

| ID | 问题 | 证据（文件:行） | 修法 |
|---|---|---|---|
| P1-1 | 13 §8.1/26 §2 文档命令 `wb_headless bench ... --json <file>` 被实现拒绝（`--json` 为布尔、`--out` 才收文件），照文档/CI 抄的命令 exit 1 | `crates/wb_headless/src/cli.rs:364,734,451-456`；`13-性能工程与基准.md:582,586,587,613`；`26-Demo与逻辑验证用例集.md:393`；实测 | 让 `--json` 像 `--trace` 一样接受可选文件（`cli.rs:368-380` 模式），或显式把 `--out` 作为 `--json <file>` 的别名并同步 14/26/13 与报告 USAGE；补集成测试 |
| P1-2 | `--scenario <name>` 与 14 §10.1/26 §1.1 的“场景名别名”约定冲突；实现用作 ScenarioFile 路径，`scenario --scenario <name>` 报缺 name | `cli.rs:265-268,571-576`；`14-测试与验证策略.md:662`；`26-Demo与逻辑验证用例集.md:17`；`docs/I4_WBHEADLESS_REPORT.md:268`（O-9）；实测 | 主进程裁决：建议新增 `--scenario-file <path>` 并让 `--scenario <name>` 回归名称别名（`--run` 保留）；若保留现状则修订 14/26 文档并记录决策 |
| P1-3 | `BenchReport.host` 缺 `power_mode`（13 §8.3 host 契约字段；26 PF-14“缺一视为无效报告”） | `crates/wb_headless/src/report.rs:18-31,51-66`；`13-性能工程与基准.md:629`；`26-Demo与逻辑验证用例集.md:279`；报告 `docs/I4_WBHEADLESS_REPORT.md:202` | `HostInfo` 增 `power_mode: String`（无头/零依赖下可填 `"unknown"` 或 `"headless"`），`to_json` 输出；同步 `bench_report_has_all_contract_fields` 测试与报告 §6.3 |
| P1-4 | 退出码 0 判据未按 14 §4.4/26 §1.1 执行：请求 `screenshots` 但未产 PNG 仍 `status=pass`/exit 0；具名断言一律 `skipped` 不计失败仍 pass/exit 0 | `runner.rs:106-115,300-301,367,378-382,391-435,591-605`；`14-测试与验证策略.md:344-374`；`26-Demo与逻辑验证用例集.md:17-20`；`docs/I4_WBHEADLESS_REPORT.md:264`（O-5）；实测 | 玩具阶段二选一：①若 `spec.screenshots` 非空则 exit 2 / `status="incomplete"` 并在 `asserts.txt` 写明“截图待 wb_app”；②在 `status`/`notes` 中区分 `pass` 与 `pass_with_placeholders`，并把“四类产物齐全/必填字段自检”实现为 `metrics.json` 生成前的校验函数（缺字段即 error/exit 1）；具名断言至少校验 26 用例 ID 清单或标 `not_evaluated` 而非 `pass` 口径 |

### P2（15）

| ID | 问题 | 证据（文件:行） | 建议 |
|---|---|---|---|
| P2-1 | `ScenarioFile` 未知字段仅记 warning，且 `parse_scenario_text` 丢弃 warnings；与 14 §9 L1 `deny_unknown_fields`、T-14-09 不符；无 RON 往返序列化（T-14-09 未实现） | `scenario_file.rs:1285-1330`（1326）、`1333-1337`、`1640-1646`；`14-测试与验证策略.md:593,871` | 默认拒绝未知字段（`deny_unknown_fields`，可留 `--lenient`），解析结果带 warnings 供 CLI 打印；或作为 O 项登记并在 14 裁决；补往返序列化测试 |
| P2-2 | 具名断言（26 用例 ID）一律 `skipped`，不校验 ID 是否登记（14 §4.3 “未登记 ID 视为未定义”；T-14-09 “断言引用不存在的用例 ID 报错”） | `scenario_file.rs:1042-1044`；`runner.rs:106-115`；`14-测试与验证策略.md:340,871`；实测 `NO-SUCH-CASE-999` 静默 skip | 引入 26 用例 ID 注册表（或至少非空格式校验/未知 ID 报错）；未实现前在 open 表登记 |
| P2-3 | `FirstDivergence` JSON 为 8 字段（增 `kind/expected/actual`）vs 14 §2.3 五项；`to_line` 仅四字段（不含 `observer/action/event/resource_delta`）；`action` 为 `Option<String>` 而草案为 `Action` | `report.rs:378-460`；`14-测试与验证策略.md:99-121`；`O-12`（`I4_WBHEADLESS_REPORT.md:271`） | 待 12/14 对 O-14-04 裁决：要么五项+额外字段登记为 minor schema 版本并更新 `T-14-03` 快照，要么收敛为五项；`to_line` 输出五项摘要 |
| P2-4 | 14 §4.4 与 26 FN §6 样例不一致：26 FN 的 `TraceEvent` 含 `is_fact/is_narrative`、`phase` 为整数，`MetricsReport` 含 `hash_cadence`；实现按 14（无 flags、字符串 phase、无 hash_cadence） | `driver.rs:64-166`；`report.rs:555-715`；`26-Demo与逻辑验证用例集.fusion-notes.md:712-732`；`14-测试与验证策略.md:344-367` | 蓝图侧收口 14 vs 26 FN（owner 14）；实现暂按 14 合理，报告 open 表补一条“待 26 收口” |
| P2-5 | `BenchReport.build.target` 因 `option_env!("TARGET")` 在普通 crate 恒为 `"unknown"`；`build.rustc="rustc 1.100"`、`toolchain.cargo="cargo 1.100"` 占位；`lto="thin"`/`codegen_units=1` 硬编码，debug 构建下不实 | `report.rs:742-757,783-790`；实测输出 `target:"unknown"`、`profile:"debug"`；`O-8` 仅提 rustc/cpu/ram | 用 `env!("CARGO_PKG_VERSION")`/构建脚本或 `option_env!` 注入真实 target/rustc；debug 下据实填 `codegen_units`/`lto`；O-8 补 target/lto 说明 |
| P2-6 | 路径安全仅拒 `..` 组件：绝对路径/盘符/UNC/符号链接均可写；`--scenario/--commands/--asserts` 文件路径未校验；`--out .` 直接写 cwd 7 文件 | `runner.rs:67-80`；`cli.rs:259-275,451-456,571-590`；实测吸收/绝对/dot | 若“路径逃逸”仅指 `..` 可接受；建议对 `--out` 拒绝根目录/盘符根，或明确文档说明本地 CLI 不做沙箱；输出文件用 `create_new` 或先检查目录 |
| P2-7 | `--ticks`/`--warmup` 无上限：`Vec::with_capacity(params.ticks as usize)`（scenario）与 `Vec::with_capacity(args.ticks as usize)`（bench）在 `u32::MAX` 时尝试 ~34 GiB 分配可致 abort | `runner.rs:261`；`bench.rs:247`；`cli.rs:255-258,412-419` | 设合理上限（如 bench 测量 ≤ 1e8）或用 `try_reserve`/分块采样；给非法巨大值返回 exit 1 |
| P2-8 | bench 参数校验/覆盖瑕疵：`--mem-sample-ms abc` 接受不校验；`--wallclock 0` 接受；`--abstract 0`/`--animals 0` 无法覆盖 stress 默认；`--trace` 贪婪吞非 `-` 下一 token | `cli.rs:374-379,444-450`；`bench.rs:208-213` | 对 `mem-sample-ms` 用 `parse_u32`；记录 Option 以区分未给/给 0；`--trace` 仅接受显式 `=` 或下一 token 以 `.json` 结尾 |
| P2-9 | 26 §1.1 scenario 可选 `--batch <n>`/`--dual` 未实现（`batch` 恒 1）；其他 14/26 子命令未实现 | `cli.rs:223-350`；`runner.rs:348`；`26-Demo与逻辑验证用例集.md:17`；`docs/I4_WBHEADLESS_REPORT.md:261`（O-2） | 在 open 表补 `--batch`/`--dual` 条目；后续任务接 `--batch`（写入 `MetricsReport.batch`） |
| P2-10 | `manifest.json` 缺 26 §1.1 的 `build` 字段（仅 `tool/version/git_sha/...`）；`asserts.txt` 格式与 26 FN §6 建议不同；`events.log` 与 `events.jsonl` 双写 | `runner.rs:516-621`（无 `build`）；`runner.rs:478-495`；`26-Demo与逻辑验证用例集.md:19`；`O-10` | manifest 增 `build: {profile, rustc, target}`；asserts 格式可保持（文档标“建议”）；events 双写已有 O-10 |
| P2-11 | `ScenarioFile::validate` 不校验 `name` 非空、`checkpoints` 是否 ≤ `ticks`（超界 tick 静默丢弃）、`ticks=0` 语义；文件内 `name` 与位置参数不一致静默忽略；checkpoint tick 0 记录的是 `step(0)` 之后状态 | `scenario_file.rs:252-281`；`runner.rs:267-285`；`cli.rs:568-576`；`tests/cli.rs:479-510` | validate 增 `checkpoints.iter().all(|&c| c <= ticks)` 或明确截断；文件 name 不一致给 warning；12/14 明确 checkpoint tick 语义 |
| P2-12 | `json.rs` 解析器接受前导零（`01`/`-01`）与 `-0` 等非严格 RFC 8259 数字，注释却称“严格 JSON（RFC 8259 子集）” | `json.rs:248-249,442-506` | 数字扫描拒 leading zero（除单个 0）；仅影响自校验/测试，优先级低 |
| P2-13 | 测试缺口（见检查项 3）：无 `--json <file>`、`--scenario` 语义、`deny_unknown_fields`/未登记用例 ID 反例、`ticks=0`、checkpoint 越界、`--out` 为已有文件/不可写、`--map`/`--style` 集成、属性/fuzz、畸形输入不 panic 测试；`--profile all` wrapper 与 `--size full` 属自造扩展 | `tests/cli.rs:1-1170`；`bench.rs:192-195`；`report.rs:1305-1317`；`O-11` | 随 P1 修复补回归测试；可加一组基于固定种子的解析器边界用例 |
| P2-14 | `trace.jsonl` 仅含 toy 的 `TickMilestone`/命令事件（无逐 tick 阶段行），14 §4.4 要求“逐 tick 阶段与关键状态事件”；`phase` 仅 `Commit/Command/Events/Assert` | `toy.rs:161-186`；`runner.rs:403-408`；`14-测试与验证策略.md:356-367` | 在报告 open（O-1 旁）明确“逐 tick 阶段 trace 待 wb_sim 适配”，避免消费方把 toy trace 当 8 阶段 trace |
| P2-15 | 报告/文档时效：`docs/I4_WBHEADLESS_REPORT.md` 依据 worktree 旧版 `docs/{DEV_STANDARDS,TESTING}.md`（main `b210788` 已按 TOOLCHAIN_DECISIONS 更新）；`results/run*.txt` 为旧 `target-headless` release 玩具数据（已标玩具） | `docs/I4_WBHEADLESS_REPORT.md:4,242-253`；main `b210788` diff | 合并后同步报告引用的 docs 版本戳；玩具基准不必重跑（已诚实标注非生产） |

---

## 5. 契约字段核对明细

### 5.1 `MetricsReport`（14 §4.4 必填，26 FN §6 最小清单）

| 字段 | 实现 | 备注 |
|---|---|---|
| schema_version / git_sha / data_hash / content_hash / rule_hash | ✓ `report.rs:560-581` | 占位 32 hex（FNV-1a 128），notes 已说明（O-3） |
| seed / map / ticks / mode / content_tier | ✓ `report.rs:582-593` | `map="<size>:<style>"` |
| step_ms{p50,p95,p99,max} / throughput_sps / speed_requested / speed_achieved / peak_mib / save_bytes | ✓ `report.rs:594-612` | 另有 `ticks_per_sec`、`step_ms.mean` |
| host{renderer,gpu,cpu} / software_renderer / warmup / batch / threads / fixture_path / fixture_sha256 / test_name | ✓ `report.rs:613-638` | `host` 多 `ram_gib/os/software_renderer`；`fixture_sha256` 为 32 hex 占位 |
| process{ai_evals_per_tick, rules_evaluated_per_tick, path_requests_issued/completed/unknown/pending, path_ms_p95, flow_fields_built, entities_by_tier{L0,L1,L2,L3}, active_chunks, spatial_rebuilds, deferred_evals, elem_active_cells, elem_backlog, weather_cover_blocked, hazard_budget_exceeded, alloc_per_step{p95,max}} | ✓ `report.rs:198-277` | 全 0 占位（O-4） |
| invariants{population,custody,species,nutrition,reservation,spatial,identity,details} | ✓ `report.rs:318-337` | 占位 true + details 说明 |
| audit_violations | ✓ `report.rs:641-644` | 0 |
| `hash_cadence`（仅 26 FN §6 样例有，14 §4.4 无） | ✗ | 14/26 文档冲突 → P2-4 |

### 5.2 `BenchReport`（13 §8.3）

| 区块 | 实现 | 备注 |
|---|---|---|
| schema_version / build{git_sha,profile,rustc,target,lto,codegen_units} / toolchain{cargo,rayon} | ✓ `report.rs:1182-1189,759-771,792-797` | `target` 恒 `"unknown"`、`rustc/cargo` 占位、`lto/codegen_units` 硬编码 → P2-5 |
| host{cpu,gpu,ram_gib,os,power_mode,renderer,software_renderer} | **缺 `power_mode`**；其余 ✓ `report.rs:51-66` | → P1-3 |
| data_hash / content_tier / rule_count / species_count / profile / size / persons / groups / abstract_pop / animals / seed / threads / mode / fixture_path / fixture_sha256 / test_name / warmup_ticks / measured_ticks / timer_enabled | ✓ `report.rs:1190-1257` | 另有 `size_label` |
| step_ms{p50,p95,p99,max,mean} / phase_ms_p95{12 键} / throughput_sps / active_chunks_p50 / alloc_per_step{p95,max} | ✓ `report.rs:1258-1274,829-857,862-867` | 阶段/分配为 0 占位（O-4/O-6） |
| mem_mib{hot,warm,cold_fields,entities,index,texture,steady_p50,steady_p95,peak,save_peak,after_save} | ✓ `report.rs:896-915,1275` | 0 占位 |
| save_bytes / save_hash / speed{requested,achieved,ticks_requested,ticks_committed,backlog_end} | ✓ `report.rs:1276-1281,932-950` | 占位 |
| metrics{21 键}（含 `path_expansions_p50/p95`、`chronicle_*`、`events_per_tick`） | ✓ `report.rs:998-1087` | `events_per_tick` 实测，其余 0 |
| 额外：invariants / audit_violations / driver / driver_metrics / status / tier_bench / path_bench / trace | ✓ `report.rs:1283-1301` | 超集，不冲突 |

### 5.3 `TraceEvent` / `FirstDivergence`

- `TraceEvent`：14 §4.4 要求的 11 字段全在 + `detail`（`driver.rs:144-165`）；26 FN §6 样例的 `is_fact`/`is_narrative` 与整数 `phase` 未实现（14 §4.4 未列）→ P2-4。
- `FirstDivergence`：14 §2.3 五项 `observer/tick/action/event/resource_delta` 均在（`report.rs:433-458`），另加 `kind/expected/actual`；`observer/action/event` 为 `null`、`resource_delta` 为 `[]` → P2-3（O-12）。

---

## 6. 可合并性细则

- **冲突文件**：无。分支文件集 = `crates/wb_headless/{Cargo.toml（未改）, src/*, tests/cli.rs, results/run1..3.txt}` + `docs/I4_WBHEADLESS_REPORT.md`；main `9d94a75..b210788` 未触碰 `crates/wb_headless/**` 与 `docs/I4_WBHEADLESS_REPORT.md`。
- **合并后需留意**：
  1. 报告引用的 `docs/DEV_STANDARDS.md`/`docs/TESTING.md` 在 main 已更新为 TOOLCHAIN_DECISIONS 版；合并后报告行号/口径（P2-15）。
  2. main 根 `Cargo.toml` 新增了 release profile（`panic="unwind"`、核心 crate `overflow-checks=true`），wb_headless 保持默认 false，符合 TOOLCHAIN 口径。
  3. `feat/i4-wbsave` 与 main 在 `Cargo.lock` 可能有冲突（它加 `wb_world` 依赖），与本分支无关；若先合 wb_save，再合 wbheadless 同样零冲突。
  4. 真实 `SimDriver` 适配任务必须等 `wb_sim`（已在 main）与 `wb_save`（待合）都进 main，且需重做 `StateHash`/`world_hash`、`data_hash` 等真实哈希与截图表。
- **结论**：可合并；建议主进程合并前处理 P1-1/P1-3/P1-4（小改）并对 P1-2 出裁决（或合并后立刻补丁），其余 P2 入 I4-fix 清单。

---

## 7. 复核命令（本次实际执行）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-review-wbhl'
cd "E:/新worldbox项目调查/game-worktrees/i4-wbheadless"
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p wb_headless
cargo tree -p wb_headless --edges normal
git -C "E:/新worldbox项目调查/game" merge-tree --write-tree main 4f05154
# 临时合并：git archive main + 覆盖 crates/wb_headless、docs/I4_WBHEADLESS_REPORT.md -> cargo test --workspace（已删除临时目录）
```
