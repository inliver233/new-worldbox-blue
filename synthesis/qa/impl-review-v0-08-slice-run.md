# V0-08 真实驱动可跑 `v0_slice`（`feat/v0-08-slice-run`）独立审校报告

> 审校任务：`review-v0-08-slice-run`（独立只读审校子进程）｜日期：2026-12-18
> 对象：`feat/v0-08-slice-run @ c9acc18`（worktree `E:/新worldbox项目调查/game-worktrees/v0-08-slice-run`，基线 `53b5d43`；1 ahead）
> 审校时 main 快照：`4f5525d → 9933317 → ed70654`（审校期间 main 前移；试合先在 `9933317` 做，复验时并入 `ed70654`）
> 审校方式：只读源码 + 独立 release 构建复跑（`CARGO_TARGET_DIR=E:\rust\target-review-v008`）+ 临时 detached worktree 试合（已清理）；**未改分支/worktree/main 任何跟踪文件，未合并、未推送**。
> 对照：`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` T7/W6、`V0_PLAYABLE_SLICE.md` V0-08/V0-P、分支 `docs/V0_08_SLICE_RUN_REPORT.md`。

---

## 0. 结论

**有条件通过（Conditional Pass，作为 T7 蓝本/原型）｜总评 7.8/10（分支自身 8.5 / 合并就绪 6.5）｜P0×0 / P1×5 / P2×11。**

- **分支自身范围内实现真实、诚实、可复现**：`wb_headless scenario v0_slice --driver sim` 实跑 **15 PASS / 0 FAIL / 4 PENDING**（+1 截图 pending 行）、`first-minute` **11 PASS / 0 FAIL / 2 PENDING**；PASS 全部来自真实 `SimSession` 生成/推进、命令回执、越界拒绝、真实 WBSV 存档（4,829,437 B / 1,347,024 B）、DA-06 存读续跑 vs 不中断连续跑 32 字节 `world_hash` 逐字节一致、双实例逐 tick 对照；**无打桩/软通过**。PENDING 项与报告声明逐条一致且原因如实（缺 `bootstrap`/`content` 能力）。
- **独立复现与提交报告完全一致**：终态 `hash`、`world_hash`、断言计数、事件计数、存档字节数逐项吻合；`fmt`/`clippy -p wb_headless -D warnings`/`cargo test --release -p wb_headless --locked` 全绿（lib 70 / cli 33 / full_stack 16+2 ignored / real_scenario 4 / sim_driver 6 / v0_scenarios 12 / doctest 1）。耗时因主机负载显著高于报告（见 §1.3），结构一致。
- **不可按现状直接合并**：分支 1 ahead / 116 behind。试合当前 main：**2 文件 9 处冲突 hunk**（`cli.rs`×1、`real_driver.rs`×8）+ 合并后 8 处 `Command → ScenarioCommand` 重命名 + `commands_total` 死字段告警；已实测按"机械解冲突"可在当前 main 上编译通过并通过 `real_scenario 4/4`、`sim_driver 8/8`、`v0_scenarios 12/12`。但 T7 的功能接线（`GameSession`/`SimSessionDriver`、`Bootstrap`/`Spawn`、`WbsvCodec`、content/chronicle、PowerId 映射、`--strict`、dual 性能）尚未做，4+2 条 PENDING 需 T7 转 PASS。
- **建议**：不合独立态；作为 **T7 蓝本**，在最新 main 上 rebase 并完成 P1 清单后复审/合并（`V0_INTEGRATION_WIRING_PLAN.md` §T7 已如此规划）。

---

## 1. 独立复核实跑

### 1.1 环境与命令

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
CARGO_TARGET_DIR='E:\rust\target-review-v008'
cd "E:/新worldbox项目调查/game-worktrees/v0-08-slice-run"   # HEAD = c9acc18，git status 干净
cargo fmt --all -- --check
cargo test --release -p wb_headless --locked
cargo clippy -p wb_headless --all-targets --locked -- -D warnings
# 产物目录在仓库外：E:/rust/target-review-v008/out-review/{v0_slice,first-minute,fm_check}
wb_headless scenario v0_slice --seed 3271 --size 1024 --driver sim --out <out>/v0_slice --json
wb_headless scenario first-minute --seed 3271 --size 512 --driver sim --out <out>/first-minute --json
wb_scenario_check --driver sim --out <out>/fm_check --json crates/wb_headless/scenarios/first-minute.ron
wb_scenario_check --json crates/wb_headless/scenarios/v0_slice.ron crates/wb_headless/scenarios/first-minute.ron  # toy 回归
```

### 1.2 门禁与测试

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **通过**（exit 0） |
| `cargo clippy -p wb_headless --all-targets --locked -- -D warnings` | **通过**（exit 0，0 warning；审校只跑 `-p wb_headless` 子集，未复跑全 workspace clippy） |
| `cargo test --release -p wb_headless --locked` | **全绿**：lib 70 / `tests/cli.rs` 33 / `tests/full_stack.rs` 16 passed 2 ignored / `tests/real_scenario.rs` 4 / `tests/sim_driver.rs` 6 / `tests/v0_scenarios.rs` 12 / doctest 1（与报告 §8 计数一致） |
| toy 干跑回归（无 `--out`） | `v0_slice` 5 pass / 0 fail / 14 pending（与报告 §3 一致） |

### 1.3 场景实跑（独立复现）

| 场景 | 断言 | PASS/FAIL/PENDING | 退出码 | 终态 `hash` | 终态 `world_hash` | 存档 |
|---|---|---:|---:|---|---|---|
| `v0_slice`（1024² Watershed seed 3271，240 tick） | 19 | **15 / 0 / 4** | 0 | `0x12904c659626b525` | `25b52696654c9012071489bd0c1f6940b77693824a1410acadb63d7a88c1fb45` | `save/v0_slice_120.wbs` **4,829,437 B**（magic `WBSV`） |
| `first-minute`（512² Watershed seed 3271，120 tick） | 13 | **11 / 0 / 2** | 0 | `0xff53173b965fb0d0` | `d0b05f963b1753ffb9d80eee66de0ef0269be8c44579923c26565650e109dc56` | `save/first-minute_60.wbs` **1,347,024 B** |
| `wb_scenario_check --driver sim`（first-minute） | 13 | **11 / 0 / 2**，`driver=real`，exit 0 | 0 | `0xff53173b965fb0d0` | 同上 | 同上（`--out` 下） |

与报告逐项吻合：`v0_slice` trace 事件 **28** 条（`Keyframe×1, CommandIgnored×2, SessionControl×1, TickMilestone×3, CommandQueued×6, Receipt×6, PowerUsed×6, PowerRefused×1, SaveWritten×1, SaveLoaded×1`）；`commands_applied=6`、`population=0`、`events=0`、`due_systems=13733`、`deferred=0`、`budget_used=62/512`、`world_hash_count=1`、`tick=239`、`next_tick=240`；`first-minute` trace **13** 条（`TickMilestone×2 + PowerUsed×2 + CommandQueued×2 + Receipt×2 + Keyframe + SaveWritten + SaveLoaded + CommandIgnored×2`），`population=64`、`commands_applied=2`。`events.jsonl` 另含 `AssertionPassed/AssertionPending`（v0_slice 47 行、first-minute 26 行）。`manifest.json`：`driver=sim`、`capability_driver=real`、`dual_checked=true`、`status=pass`、`exit_code=0`、`files=7`。

**PENDING 明细（如实，与报告 §2/§3/§4 一致）**

- `v0_slice`：`bootstrap_population`（缺 `bootstrap`）、`births_observed`（缺 `bootstrap`+`content`）、`deaths_observed`（缺 `bootstrap`+`content`）、`powers_used`（缺 `content`；实际已产出 6 条真实 `PowerUsed` 事件，但因未声明 `content` 不越权判 PASS，报告明确说明）。
- `first-minute`：`bootstrap_population`（缺 `bootstrap`）、`powers_used`（缺 `content`；实际 2 条 `PowerUsed`）。
- 截图：`v0_slice` 1 条 `screenshot@120:zoom=Near:period=Day:quality=High` 以 `# [PENDING]` 行登记在 `asserts.txt` 与 `report.screenshots_pending`，不计入断言汇总、不判失败（符合设计；V0-P18 待 `wb_app`）。

**耗时（本次实测 vs 报告，受主机负载影响，非缺陷）**

| 场景 | gen ms（本次 / 报告） | 单步 P50 / P95 µs（本次 / 报告） | loop_ms（本次 / 报告） | total_ms（本次 / 报告） |
|---|---|---|---|---|
| `v0_slice` | 1916 / 655 | 63.9 / 318.6（报告 40.7 / 80.3） | 98,796 / 28,839 | 183,872 / 60,204 |
| `first-minute` | 483 / 290 | 50.0 / 90.5（报告 51.3 / 94.2） | 9,706 / 6,413 | 19,509 / 15,655 |

同一命令在本机高负载下约 3× 慢（报告 §5 已注明 host 负载波动），事件/哈希/字节数完全一致。`loop_ms` 主体仍是 `dual_run_eq` 逐 tick 全量 `compute_world_hash`（240×2 次 1024² 全图哈希，见 P1-3）。

---

## 2. 审校要点①：断言真执行 / PENDING 如实性

**结论：全部断言均真实执行求值，无打桩、无软通过；PENDING 如实。**

1. **真执行证据**
   - 生成/推进：`run_driver_once`（`real_scenario.rs:177`）用 `RealDriver::init` → `SimSession::new` 真实 17 步生成 + 逐 tick `driver.step`（`sim.step_one()`）；无 mock/fixture 结果注入。
   - 神力：`map_power_command` 解析 `center: [x,y]`（越界坐标保留 `u16::MAX`）→ `sim.apply_command` 真实校验；合法 6 次 → 6 条 `Receipt::Applied` → `PowerUsed`；越界 `lightning@112 [5000,5000]` → `SimError::PowerRefused(OutOfBounds)` → `PowerRefused`（`asserts.txt`：`power refused: OutOfBounds`）。
   - 存档：`Save@120` 在 tick 120 step 完成后经 `sim_save::save_session_file` 写 `<out>/save/v0_slice_120.wbs`（4,829,437 B，magic `WBSV`）；`Load@121` 在 tick 121 step 前经 `load_session_file` 恢复（`sim_tick=121`）；实测文件存在、字节数与报告一致。
   - DA-06：`real_scenario.rs:870-903` 另跑一条过滤 Save/Load 的不中断连续跑（`run_c`），比较 `final_world_hash`（32 B，现算 `compute_world_hash`）、`final_tick`、`final_hash` 与 `save_written && save_loaded && !save_error && !load_error`。两跑终态 `world_hash` 逐字节相同（`25b52696…c1fb45` / `d0b05f96…09dc56`），`save_load.equal=true`。**不是只比自报布尔值**：`save_load_equal` 由真实终态比较计算，`SaveLoadHashEq` 求值器按 `Some(true)→Pass / Some(false)→Fail / None→Pending`（`scenario_runner.rs:901`）。
   - 双实例：`dual_run_eq` 触发 `run_b`，逐 tick 比较 `state_hash`（`compute_world_hash` 前 8 B 现算）、`metrics`、`events`、`checkpoints`、`final_world_hash`、`final_tick`、`initial_hash`（`real_scenario.rs:852-862`），实测一致。
   - `file_exists`：两阶段写出（`real_scenario.rs:932-1015`）——先写真实产物（不含断言），再求值断言，再以最终断言结果重写；实测 5 个文件存在断言均指向本次运行产物。
   - `no_error`：`ERROR_EVENT_KINDS = CommandRejected/Error/Panic/InvariantViolation/AssertionFailed`；`PowerRefused`/`CommandIgnored` 不计错误（与场景说明一致）。
   - `tick_reached`：`tick` 口径为最近执行 tick 索引（0 基，`last_tick=239`），`next_tick` 为 `SimSession::tick()`（240）；与场景 `value: 239` 一致；单测同步更新。
2. **PENDING 门控诚实**：`REAL_CAPABILITIES = ["powers","save","entities","life","hash_cadence"]`（`scenario_runner.rs:59`）；`missing_dependencies` 先检查 `requires_driver` 与 `requires`，缺失即 `Pending(reason)` 并写入 `detail`；`bootstrap/content/fauna/screenshots` 未声明 → 对应断言 pending。`toy` 驱动能力为空 → 所有 `requires_driver: real` 断言 pending（toy 回归不退化）。
3. **保留意见（P2-5 / P2-10）**
   - `world_hash_count` 指标由公式 `1 + sim.tick()/400`（`real_driver.rs:107`）得出，而非统计实际 `Keyframe` 事件数；与 `SimSession` cadence（tick 0 + 400 倍数）当前一致，但属自指派生，cadence 语义变更时可能漂移。`world_hash_cadence` 断言 `min:1` 仅靠 tick 0 一条即满足（场景文件口径，非分支缺陷）。
   - `save_file_written` 仅查文件存在；若复用旧 `--out` 目录且 Save 失败，旧档可能使其单独 PASS（但 `save_load_roundtrip` 会因 `save_written=false` 失败，整体不会假绿）。

---

## 3. 审校要点②：scenario runner / driver 选择 / CLI / 断言语义 / 输出 JSON

1. **driver 选择**：`parse_driver`（`cli.rs:197`）接受 `toy|sim|real`，`real` 归一化为 `sim`；`cli.rs:919` `if args.driver == "sim"` 走 `real_scenario::run_real_scenario`，`toy` 走旧 `execute_scenario::<ToyDriver>`（旧路径零改动；旧 `execute_scenario::<RealDriver>` 分支被移除）。`wb_scenario_check` 新增 `--driver toy|sim|real`（默认 toy；sim/real 归一为 `real` 能力标签），支持 `--out/--strict/--json`，退出码 0/1/2 正确（实测非法 driver=1、strict pending=2）。
2. **内置场景与参数**：`builtin_scenario`（`cli.rs:772`）以 `include_str!` 内嵌 `v0_slice`（别名 `v0-slice`）/`first-minute`（别名 `first_minute`），无 cwd 依赖；`--scenario-file` 优先；CLI 覆盖 seed/ticks/size/style/content 在解析后生效；`sf.validate()` 先于运行。实测 V0-P17 命令无需 `--scenario-file` 直接可跑。
3. **断言语义**：`evaluate_check` 门控 + 求值实现与 README 一致；`SaveLoadHashEq` 新增真实分支；`DualRunEq` 真实比较；`no_error`/`metric_*`/`event_count_*`/`file_exists`/`hash_ne` 均按语义执行；`CheckObservation` 新增 `save_load_equal/save_load_detail`，toy `observe_toy` 置 `None`（toy 下 `save_load_hash_eq` 保持 pending）。
4. **输出 JSON**：`metrics.json` 为 `MetricsReport` 形状并通过 `check_required_report_fields`，追加 `assertion_summary`/`timings`/`save_load`/`pending_assertions`（只增不改）；`manifest.json` 含 `driver=sim`、`capability_driver=real`、`dual_checked`、`exit_code`、`files`、`save_files`、`screenshots_planned`、`checkpoints`；`--json` stdout 仅 JSON（实测可被严格解析）；`--driver real` 别名报告 `driver=sim`（文档已说明）。
5. **发现**
   - **P1-2**：`wb_headless scenario` **无 `--strict` 选项**（parse loop 对未知 `--strict` 报错 exit 1）；`RealRunSpec.strict_pending` 已存在但 `cli.rs:927` 恒 `false`。T7 验收明确要求 `wb_headless scenario v0_slice … --strict` exit 0，rebase 时必须补 `--strict` 并接线。
   - **P2-1**：`--driver sim` 遇到 `validate_scenario_file` 错误时（如重复断言 ID），`--json` stdout 为空，stderr 误报 `did not pass all evaluated assertions (pending=0, failed=0); see …/asserts.txt`，而 `asserts.txt` 并未写出（实测复现）。应打印 `validation_errors` 并输出 JSON 报告或明确错误。
   - **P2-2**：`--dual` 若场景未声明 `dual_run_eq` 断言，双实例分歧只记录在 `manifest.dual_checked=false`，不影响退出码；旧 runner 会追加 `dual:two_instances` 断言并 fail（exit 2）。V0 场景均声明 `dual_run_eq`，实际未触发，但语义不等价。
   - **P2-3**：`Load` 未校验恢复后 `loaded.tick() == 当前 step tick`；错位 Load（如 Save@120、Load@130）会静默回卷到 121 并继续按循环 tick 推进，只在 trace 记 `sim_tick=`。建议不匹配时记 `Error`/拒载（V0 场景 120→121 对齐，未触发）。
   - **P2-4**：分支 `RealDriver::session_mut()` 未失效 `cached_world_hash`（main 版本会失效其 `cached_hash`）；外部改会话后 `state_hash()/world_hash()` 可能返回旧值直至下一次 `step`。当前测试未命中。
   - **P2-11**：`wb_scenario_check --driver sim` 生成的 `command_line`/`manifest.command` 固定写 `--driver real`（与用户输入 sim 不一致，外观问题）。

---

## 4. 审校要点③：测试有效性（+8）

**8 个新增测试全部存在、有效、实跑通过**（`cargo test --release -p wb_headless`）：

| 测试 | 位置 | 有效性评估 |
|---|---|---|
| `real_driver_parses_center_and_refuses_out_of_bounds_power` | `real_driver.rs` 单测 | 真实验证 `center:[10,10]`→`PowerUsed`、`[5000,5000]`→`PowerRefused(OutOfBounds)`、`Spawn`→`CommandIgnored` 且 `commands_applied` 不增；有效 |
| `real_driver_save_post_step_load_pre_step_matches_continuous` | 同上 | 真实跑 10 tick、Save@2/Load@3，断言 `SaveWritten/SaveLoaded`、文件存在、`last_save_bytes>0`、与连续跑 `world_hash`/tick 相等；有效（覆盖 DA-06 核心语义） |
| `real_driver_emits_keyframe_and_world_hash_count_metric` | 同上 | 断言 tick 0 `Keyframe`、`keyframes()==1`、跑 400 tick 后 `keyframes()==2` 与指标；有效（未断言 tick 400 的 `Keyframe` 事件本身，小缺口） |
| `cli_builtin_v0_scenarios_are_embedded_and_parse` | `cli.rs` 单测 | 断言内嵌场景标签/名称/尺寸/seed/ticks/断言数（19/13）与别名；有效 |
| `real_scenario_core_passes_and_reports_honest_pending` | `tests/real_scenario.rs` | 4 tick 小场景：13 pass/0 fail/2 pending、事件计数、pending 原因含 `bootstrap`/`content`、7 产物、metrics JSON 扩展字段、manifest `dual_checked=true`；有效 |
| `real_scenario_save_load_roundtrip_da06` | 同上 | 6 tick：5/5 pass、`save_load_equal=Some(true)`、存档文件、`metrics.tick/next_tick/world_hash_count`；有效 |
| `real_scenario_without_out_dir_keeps_file_assertions_pending` | 同上 | 无 out：1 pass/1 pending，`--strict` 等价 exit 2；有效 |
| `wb_scenario_check_cli_driver_sim_runs_real_driver` | 同上 | 子进程实测 `--driver sim --out --json`：driver=real、2/0/1、产物与 asserts 文本、`--strict` exit 2、非法 driver exit 1；有效 |

**缺口（P2-7）**：无负例测试（篡改/损坏存档导致 `save_load_equal=false`、双实例分歧导致 `dual_run_eq=false`）；无 `Load` tick 错位测试；无 `wb_headless scenario … --driver sim` 大场景/`--strict` CLI 测试（`tests/sim_driver.rs` 的 `cli_driver_sim_runs_and_is_deterministic` 用 2 tick 内联场景覆盖了新路由，但无断言/严格模式）；3 个新增单测使用 `Command::new` 别名（main 规范名为 `ScenarioCommand`，rebase 后需改名）。

---

## 5. 审校要点④：与 main 现状的兼容冲突与 rebase 需求

### 5.1 试合结果（临时 detached worktree，已清理）

- 分支基线 `53b5d43`；审校时 main `9933317`（后 `ed70654`）；**1 ahead / 116 behind**。
- 在 `main@9933317` 上 `git merge --no-commit --no-ff feat/v0-08-slice-run`：
  - **冲突**：`crates/wb_headless/src/cli.rs`（1 hunk，imports：main 的 `longrun` 导入 + `real_driver::RealDriver` vs 分支的 `real_scenario::RealRunSpec`）；`crates/wb_headless/src/real_driver.rs`（8 hunks：imports、struct 字段、`session_mut`、`map_power_command`、`init`、`power_id` 日志格式、`state_hash`、`real_driver_from_config`）。
  - **自动合并**：`lib.rs`、`scenario_runner.rs`、`bin/wb_scenario_check.rs`、`tests/v0_scenarios.rs`；新增 `real_scenario.rs`、`tests/real_scenario.rs`、`docs/V0_08_SLICE_RUN_REPORT.md` 直接加入。
- 机械解冲突（保留 main `cached_hash` + 分支 `cached_world_hash`、`ScenarioCommand`、去掉 cli 未用的 `RealDriver` 导入、`from_parts` 补 `cached_hash`）+ 将 `real_driver.rs` 中 8 处 `Command` 改为 `ScenarioCommand` 后：
  - `cargo check -p wb_headless --all-targets --locked` **通过**，仅 1 条 warning：`commands_total` never read（合并后 main 已删其自增行，需删字段或恢复自增，否则 `clippy -D warnings` 失败）。
  - 并入 `main@ed70654` 后实跑：`cargo test -p wb_headless --locked --test real_scenario --test sim_driver --test v0_scenarios` → **real_scenario 4/4、sim_driver 8/8、v0_scenarios 12/12 全过**（exit 0）。
- 插曲：首次在 `main@9933317` 上试跑时 `sim_driver` 4 个存读档测试与 `real_scenario_save_load_roundtrip_da06` 失败（`load failed … target_tick exceeds MAX_RESTORE_TICKS`）；定位为 **main@9933317 自身** `state_payload_meta` 偏移缺 `mode+content_hash` 的 bug，已被 main `ed70654`（`fix(sim): state_payload_meta reads v2 payload layout`）修复；并入后全部通过。**与本分支无关**。

### 5.2 T7 功能接线清单（rebase 时必做，非本分支缺陷）

1. **`GameSession` / `SimSessionDriver` / `ports.rs`**：main 已合 V0-01（`GameSession`/`SessionDriver`/`SimSessionDriver`、`SimSession` 实现于 `wb_sim/src/session/ports.rs`）。T7 计划要求 `RealDriver` 改持 `Box<dyn GameSession>`（或保留具体 `SimSession` + trait 转发）并经 `SimSessionDriver` 建/恢复会话；当前分支仍直接持 `SimSession` 调固有 API（`sim.apply_command`/`sim.step_one`/`sim.tick` 等，main 仍保留故可编译）。
2. **`Bootstrap` / `Spawn`**：分支把 `Bootstrap`/`Spawn` 记为 `CommandIgnored`（刻意不伪造），故 `bootstrap_population`/`births_observed`/`deaths_observed` 保持 pending。main 已合 V0-05（`SessionBuilder`/`BootstrappedState`/`SimSessionDriver::new_session` + `SessionConfig::Fireseed`）；T7 需在 tick 0 用火种重建会话、`Spawn person` 走 `spawn_person` 神力/实体投放，并声明 `bootstrap`/`content`/`fauna`/`chronicle`（按 T3/T4/T6 落地情况），才能达 19/19、13/13。
3. **Save/Load 存储层**：分支经 `wb_headless::sim_save`（段 16 回放型 WSIM + 18A；main 已加 `state_payload_meta` 头校验与 tick 一致性校验，兼容本分支 save@N→tick N+1 / load@M 语义）。T7 计划改为 `WbsvCodec` + `FsSaveStore`（T2 进行中）；注意 `sim_save` 保留薄包装或同步改 `tests/sim_driver.rs`。
4. **PowerId 映射（协调风险，P1-5）**：分支 `map_power_command` 仍用 `fnv1a_16(power_name) % 4000 + 1` 生成 `PowerId`。main 已有 `wb_sim::powers::registry::builtin_id(name)`（52 条，12 个 demo handler），且 main 的 `scenarios/v0_slice.ron` 已把 `lightning` 改为 `lightning_storm`。当前 main 的 `SimSession` 仍走旧的 `apply_world_command`（所有神力仅写湿度，不查 PowerId），所以 FNV id 暂时"能跑"；**一旦 T6 把 `PowerRuntime` 接入 `SimSession`，必须改用 `builtin_id`/内容 `PowerDef.id`**，否则神力全部无法命中 handler/被拒。`real_driver` 的 `fire/rain/lightning_storm/spawn_person/bless/heal` 需同步验证。
5. **`v0_slice.ron` 已由 main 更新**（`lightning → lightning_storm`，4 处）；分支内嵌 `include_str!` rebase 后自动取 main 版本；报告中基于旧 main 的 hash/耗时/存档字节/事件数需在 rebase 后重测更新（main 已加地形摘要缓存、哈希/生成版本可能变化）。
6. **`MetricsReport.first_divergence` 类型**：main 改名 `DivergenceReport`（保留 `FirstDivergence` 兼容别名）；分支用别名可编译，T7 应改规范名。
7. **`RealDriver::state_hash` 缓存**：main 已有 `cached_hash: StdCell<Option<u64>>`（A-P2-4 惰性缓存）；分支为 `cached_world_hash: Cell<Option<[u8;32]>>`。合并保留两者（`session_mut` 两者都清），或在 T7 中统一。
8. **`cli.rs` / `longrun.rs`**：main 新增 `longrun`（独立导入 `RealDriver`，不依赖 cli 的 `RealDriver` 导入）；分支删除 `execute_scenario::<RealDriver>` 分支，保留 ToyDriver 旧路径；合并时只需并集 imports。
9. **`verify_v0.mjs`**：阶段 B 调用 `wb_headless scenario v0_slice … --driver sim`；rebase 后需核对 `--strict`、断言期望（当前 15/0/4，T7 目标 19/19）、超时（dual 性能）与 hash 断言。

---

## 6. 问题清单（P0 / P1 / P2）

### P0（0）
- 无。

### P1（5）

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| P1-1 | 分支整体 | **不可直接合并**：1 ahead / 116 behind；试合 2 文件 9 冲突 hunk + 8 处 `Command→ScenarioCommand` + `commands_total` dead warning | 不合独立态；按 T7 在最新 main rebase（机械解法见 §5.1），删 `commands_total` 或恢复自增，clippy/fmt/test 全绿后复审 |
| P1-2 | `cli.rs`（`parse_scenario` / `run_scenario_command:927`） | `wb_headless scenario` 缺 `--strict`（T7 验收命令要求 `--strict` exit 0；当前报未知选项 exit 1；`RealRunSpec.strict_pending` 恒 false） | 增加 `--strict` 参数并透传 `strict_pending: args.strict`，补 CLI 测试 |
| P1-3 | `real_scenario.rs:849-861` | `dual_run_eq` 逐 tick 全量 `compute_world_hash`（240×2 次 1024² 全图 BLAKE3；报告 57.6s/60.2s，本次高负载 loop 98.8s） | T7 改为逐 tick 比较 `StepOutcome`/metrics/events + 检查点（0/120/240）全量 `world_hash`（计划 §T7 已列，预计 3–5 s）；或接入增量哈希 |
| P1-4 | `real_driver.rs`（Bootstrap/Spawn 分支） | 合入 main 后 4+2 条 PENDING 仍为 PENDING；`Bootstrap`/`Spawn` 被 `CommandIgnored`，未接 `GameSession`/`SimSessionDriver`/content/chronicle | T7 接线（§5.2 第 1/2 条）并声明能力；目标 v0_slice 19/19、first-minute 13/13（或按 W6 登记场景校准） |
| P1-5 | `real_driver.rs:178`（`map_power_command`） | PowerId 仍用 FNV 哈希；main 已有 `builtin_id`/PowerRegistry，`v0_slice.ron` 已改 `lightning_storm`；T6 接 `PowerRuntime` 后 FNV id 会失配 | 改用 `wb_sim::powers::registry::builtin_id(name)`（或内容 `PowerDef.id`），补 `fire/rain/lightning_storm/spawn_person/bless/heal` 实测 |

### P2（11）

| ID | 位置 | 问题 | 建议 |
|---|---|---|---|
| P2-1 | `cli.rs:919-990` | `--driver sim` 校验失败时 `--json` stdout 空，stderr 误报"did not pass all evaluated assertions … see asserts.txt"（未写产物） | 打印 `validation_errors`；或输出含 `validation_errors` 的 JSON 报告 |
| P2-2 | `real_scenario.rs`（`force_dual`） | `--dual` 且无 `dual_run_eq` 断言时，分歧不导致失败（旧 runner 会加断言 fail） | `--dual` 分歧时追加失败结果或直接 exit 2 |
| P2-3 | `real_driver.rs`（Load 分支） | 未校验 `loaded.tick() == tick`；错位 Load 静默回卷 | 不匹配记 `Error` 并拒绝替换（或 `CommandSkipped`） |
| P2-4 | `real_driver.rs`（`session_mut`） | 未失效 `cached_world_hash`（main 版本会失效 `cached_hash`） | 合并时两者都清 |
| P2-5 | `real_driver.rs:107` | `world_hash_count` 由公式 `1 + tick/400` 派生而非事件计数 | 改为统计已产出 `Keyframe` 数或 cadence 计数 |
| P2-6 | `real_driver.rs:52` | `commands_total` 死字段（合并后 `dead_code` warning → `clippy -D warnings` 失败） | 删除字段或恢复自增并暴露 |
| P2-7 | 测试 | 缺 DA-06/dual 负例、Keyframe@400 事件、Load 错位、`wb_headless scenario --strict` 测试；新增单测用 `Command` 别名 | 补负例/边界测试；rebase 时改 `ScenarioCommand::new` |
| P2-8 | `real_scenario.rs:353-417,927` | `timings.total_ms` 不含最终产物写出；`peak_mib=0`/`process=default`/`invariants=placeholder`/`data_hash` 占位；`speed_achieved=ticks/sec/10` 无头无意义（继承旧 runner） | 文档注明占位；T7 统一报告口径 |
| P2-9 | `docs/V0_08_SLICE_RUN_REPORT.md` §4/§0 | 依赖表相对当前 main 过期（V0-01/03/04/05/06/17 已合 main，实际缺口是 T7 接线）；"爱一阶段/二阶段"笔误；hash/耗时基于旧 main 需重测 | rebase 时更新报告 |
| P2-10 | `real_scenario.rs` `file_exists` | 复用旧 `--out` 时 `save_file_written` 可能被残留旧档满足（`save_load_roundtrip` 会兜底失败） | 运行前清理目标存档或结合 `save_written` 事件判定 |
| P2-11 | `bin/wb_scenario_check.rs:117` | `--driver sim` 的 `command_line`/manifest 固定写 `--driver real` | 按实际参数生成 |

---

## 7. 评分与合并建议

| 维度 | 评分 | 说明 |
|---|---:|---|
| 真实执行/无造假 | 9.0 | 全部断言真执行；DA-06 32B 逐字节一致；双实例逐 tick 对照；PENDING 诚实 |
| 报告准确度 | 8.5 | 断言/事件/哈希/存档字节/门禁逐项吻合；耗时受负载影响；依赖表已过期 |
| 代码质量 | 8.0 | 模块化清晰、零新依赖、`forbid(unsafe_code)`；少量死字段/缓存失效/边界校验缺口 |
| 测试有效性 | 8.0 | +8 测试均有效；负例与 CLI 严格模式覆盖不足 |
| 兼容/rebase 就绪 | 6.5 | 116 behind；2 文件 9 冲突 + 8 处重命名 + 1 dead warning；T7 功能接线未做；dual 性能待改 |
| **总评** | **7.8/10** | **有条件通过（T7 蓝本/原型）** |

**是否可合并**：**否（不可直接合并）**；需 rebase 为 T7（机械冲突解法已验证可编译并过关键测试）并完成 P1-2…P1-5 后复审/合并。

---

## 8. 证据与产物

- 分支：`feat/v0-08-slice-run @ c9acc18`；worktree `E:/新worldbox项目调查/game-worktrees/v0-08-slice-run`（审校后 `git status` 空）。
- main 快照：`4f5525d → 9933317 → ed70654`（试合于 `9933317`，复验并入 `ed70654`）。
- 构建/测试日志与产物：`E:/rust/target-review-v008/{test-release.log, clippy.log, merge-check*.log, merge-test2.log, out-review/}`（`out-review/v0_slice/{asserts.txt,metrics.json,trace.jsonl,events.jsonl,manifest.json,summary.txt,save/v0_slice_120.wbs}`、`out-review/first-minute/…`、`out-review/fm_check/…`）。
- 临时 detached worktree `game-worktrees/_review-v008-merge` 已删除；`CARGO_TARGET_DIR=E:\rust\target-review-v008` 保留缓存。
- 未改 game 仓/worktree/分支/main 任何跟踪文件；未合并、未推送、未访问 `repos/`。
