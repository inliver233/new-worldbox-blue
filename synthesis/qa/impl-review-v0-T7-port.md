# V0-T7 真实场景驱动（`RealDriver`/`real_scenario` 移植 main）· 独立审校报告（任务 `review-t7port`）

> 审校：review-t7port（只读分支 + 临时 detached worktree，未 commit；报告写 `参考项目/synthesis/qa/`）
> 被审分支：`feat/v0-T7-port`；审校期间分支 tip 由主进程推进三次：`e3b588d` → `96a2af8`（含 `6a8d828`）→ **`39bceea`（终审对象）**；main 由 `01bda43` → `c36aebb` → **`ecfd0ba`（终审对照）**
> 独立 target：`E:\rust\target-review-t7port`（用后已删）；临时 worktree：`review-t7port`/`review-t7port-mainbase`/`review-t7port-merge`/`review-t7port-merge2`（均已删）
> 实跑产物与日志：`E:/新worldbox项目调查/tmp/recovery/review-t7*`

---

## 0. 结论摘要

**结论：修后可合（Conditional Pass）｜评分 7.2/10（分支自身 8.2 / 合并就绪 6.0）｜P0×1 / P1×5 / P2×10。**

- 分支 `39bceea` 单独态：**`v0_slice` 19/19 PASS、0 FAIL、0 PENDING（exit 0，1024²/seed 3271/240 tick/`--driver sim`，墙钟 28 s dev）**；**`first-minute` 13/13 PASS（exit 0，3.0 s）**；`--strict` 下 `v0_slice` 仍 exit 0（19/19）；`cargo test -p wb_headless --locked`：lib 90 / cli 33 / full_stack 16+2i / longrun 8 / patrol 1 / powers_world_hash 2 / **real_scenario 5** / sim_driver 8 / v0_scenarios 12 / doctest 1 全绿；仅 `session_codec_roundtrip` 2 项 FAIL（`E-SAVE-SIM-SYSTEM-UNKNOWN`）——**在 main@`01bda43` 基线复现同 2 项 FAIL，属 main 侧 T2 遗留缺陷（16E 解码缺 `fauna`/`powers` 臂），非 T7 回归**（main 已由 `3932014` 修复）。`fmt --check`、`clippy -p wb_headless --all-targets --locked -- -D warnings` 均 exit 0。
- **但对照最新 main `ecfd0ba`（已合 T3/T4 `db43093`、validate-content、perf-regression）**：`git merge-tree` 报 **2 文件 3 hunk 冲突**（`crates/wb_headless/src/lib.rs`×1、`crates/wb_headless/src/real_driver.rs`×2）；机械解冲突后可编译，但试合树 `cargo test -p wb_headless --lib` **96 passed / 1 failed**（`real_driver::tests::bootstrap_command_rebuilds_session_with_population_and_fauna`：`total=12, humans=12`）——main 的 T3 已让 `from_bootstrapped` 自动注册 `FaunaSystem`，而 T7 的 `Bootstrap` 仍用 `BootstrapContent::default()`（不消费 `ContentBundle`），新 main 下初始动物数为 0，T7 适配过期。这是**合并阻断 P0**。
- 断言求值真实、无伪造：`powers_used=6`（Spawn + fire/rain/lightning_storm/spawn_person/bless 全部经 `GameSession::submit` → `PowerRuntime` 真 handler → `SessionEvent::PowerUsed`）、`powers_refused=2`（heal radius 6 被 handler 拒 + 越界 lightning OutOfBounds）、`births_observed=60`/`deaths_observed=10` 来自 `FaunaSystem::last_events()` 真实 `Born/Died/Predation`（trace 标 `source=fauna`；人类 `LifeState.events` 0 条）、双实例逐 tick 对照、`file_exists` 两阶段写出后实查、跨进程双跑 `hash`/断言/save_load 细节完全一致（`0x41840bef00be8b2f`，first-minute）。
- 核心遗留：**Load 在 T2 已合 main 的今天仍 100% 走 `bootstrap_replay` 回退**（`primary_err: E-SAVE-META-MISMATCH`），真实 `restore_from_loaded` 主路径从未被场景走到（P1）；**DA-06 终态/检查点哈希取的是 `StateHash@50` 节奏缓存**——v0_slice 终态 `world_hash=9af9a3…` 实为 **tick 200** 的快照（已验证 `0xa6d50e562dccfde4 = 9af9a3… ⊕ rotl(200·0x9E3779B97F4A7C15,17) ⊕ 240·0xD1B54A32D192ED03`），201..239 段未入哈希（P1）。

---

## 1. 被审对象与 git 事实

| 项 | 值 |
|---|---|
| 分支 | `feat/v0-T7-port`（worktree `game-worktrees/v0-T7-port`） |
| 审校起点 tip | `e3b588d`（Merge main `e8ee520`；含 `dc9c27e` WIP + `4b2915a` 移植） |
| 审校中推进 | `6a8d828`（神力编号 `builtin_id`/参数默认值/惰性 content/agent note）、`96a2af8`（merge main `01bda43`）、`ded2607`（replay 人口改比 `life.roster.alive_count()`）、`39bceea`（note 追加） |
| 终审 tip | **`39bceea3ec93cb2004df30058112cb029a523dbd`** |
| main 起点 | `01bda43`（merge T2 `feat/v0-integ-t2`） |
| main 终审对照 | **`ecfd0ba41a209ff5ef54815abbc46ea06037d3b2`**（已合 `3932014` 16E fauna/powers、`db43093` T3+T4、`fe52f15` validate-content、`ecfd0ba` perf-regression、CI 等） |
| merge-base | `01bda43`（T2 合入后分支已 merge main 一次） |
| `main..feat/v0-T7-port` | 7 提交：`dc9c27e`、`4b2915a`、`e3b588d`、`6a8d828`、`96a2af8`、`ded2607`、`39bceea` |
| 分支相对 main 改动（`01bda43..39bceea`） | 12 文件 +3198/−174：`wb_api/src/session.rs`(+11)、`wb_sim/src/session/ports.rs`(+8)、`wb_headless/src/{real_driver.rs(+1548),real_scenario.rs(+1102 新),cli.rs(+107),scenario_runner.rs(+89),lib.rs(+7),bin/wb_scenario_check.rs(+82)}`、`tests/{real_scenario.rs(+338 新),longrun.rs(+11),v0_scenarios.rs(+8)}`、`docs/agent-notes/.../2026-12-21-v0-t7-headless-real-scenario-port.md`(+61) |
| 零新依赖 | 是（无 Cargo.toml 改动；`wb_headless` 不依赖 `wb_app`） |
| 红线 | `#![forbid(unsafe_code)]`；新增库路径无 `unsafe`/`unwrap()`/`expect()`/`panic!()`（仅 `#[cfg(test)]` 内有 `unwrap/expect`）；无 `todo!()`/`unimplemented!()` |

### 1.1 冲突（`git merge-tree --write-tree`）

- 对 `main@01bda43`（`e3b588d`/`96a2af8` 时）：exit 0，**0 冲突**。
- 对 `main@ecfd0ba`（`39bceea`）：exit 1，**2 文件 3 hunk**：
  - `crates/wb_headless/src/lib.rs`（1 hunk）：main 新增 `pub use real_driver::{RealDriver, real_driver_from_bundle};` vs 分支 `pub use real_scenario::{...}` → 并集（保留 `real_driver_from_bundle` + 追加 `real_scenario` 导出）。
  - `crates/wb_headless/src/real_driver.rs`（2 hunk）：① imports（main 的 `SessionConfig/SessionError/ContentBundle` + 分支的 `GameSession/ContentSource/...` 并集）；② `mod tests` 末尾 main 新增 `real_driver_from_bundle_bootstraps_with_content_hashes` 与分支新增 `bootstrap_command_rebuilds_session_with_population_and_fauna`/`out_of_bounds_power_is_refused_and_reported` 相邻 → 两者都保留。
  - 另：main 的 `real_driver_from_bundle`（`main:crates/wb_headless/src/real_driver.rs:356-367`）用旧结构体字面量 `RealDriver { sim: Some(sim), init_error, steps, cached_hash }` 构造，与分支新结构（`session/driver/content/...`）不兼容——**编译器会报错**（`git merge` 文本不冲突），须改为 `RealDriver::from_session(Box::new(sim), None)`。试合时按此机械解决后 `cargo check -p wb_headless --all-targets --locked` 通过。

---

## 2. 门禁复跑（独立 target `E:\rust\target-review-t7port`，dev profile）

### 2.1 分支 `39bceea` 单独态

| 检查 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p wb_headless --all-targets --locked -- -D warnings` | exit 0（0 warning） |
| `cargo test -p wb_headless --locked --no-fail-fast` | exit 101（1 target failed）：lib **90**、cli **33**、full_stack **16**+2 ignored、longrun **8**、patrol_d_r2_cli **1**、powers_world_hash **2**、real_scenario **5**、sim_driver **8**、v0_scenarios **12**、doctest **1** 全过；`session_codec_roundtrip` **1 passed / 2 failed**（`sim_session_encodes_and_restores_through_wbsv_codec`、`sim_session_1024_save_bytes_within_8_mib_through_wbsv_codec`，均 `Save(SaveError("E-SAVE-SIM-SYSTEM-UNKNOWN"))`） |
| 基线归因 | 在 main@`01bda43` 独立 worktree 复跑：`session_codec_roundtrip` **同样 2 failed**（1 passed）；`sim_driver` 8/8、`v0_scenarios` 12/12。→ 2 项 FAIL 为 main 侧 T2 遗留（`v0_save.rs:590` 只认 6 系统名），**非 T7 回归**；main 后续 `3932014` 已补 `fauna`/`powers` 臂 |
| 审校起点 `e3b588d` 对照 | lib 89/1 failed（`real_driver_maps_power_command_to_world_change`：`PowerUsed` 缺失——`ContentBundle.power_id`（按 id 升序）与 `POWER_DEFS` 下标错位，6 个合法神力全被拒）；real_scenario 2/3 failed；`6a8d828` 改 `builtin_id` + `PARAM_USE_DEFAULT` 后全绿 |

### 2.2 试合最新 main `ecfd0ba`（临时 detached worktree，机械解冲突，已删）

| 检查 | 结果 |
|---|---|
| `cargo check -p wb_headless --all-targets --locked` | 通过 |
| `cargo test -p wb_headless --locked --no-fail-fast` | exit 101（1 target failed）：lib **96 passed / 1 failed**（`bootstrap_command_rebuilds_session_with_population_and_fauna`：`initial fauna registered and counted (total=12, humans=12)`）；cli 33、full_stack 16+2i、longrun 8、patrol 1、perf_regression 15+1i、powers_world_hash 2、real_scenario **5**、session_codec_roundtrip **3**、sim_driver 8、v0_scenarios 12、validate_content 8、doctest 1 全过 |
| 失败根因 | main `db43093`（T3）已让 `SimSession::from_bootstrapped` 自动注册 `FaunaSystem`（`main:crates/wb_sim/src/session/host.rs:726-738`，从 `BootstrappedState.fauna` 取动物）；T7 的 `build_bootstrapped_session` 仍用 `SessionBuilder::new(bcfg, BootstrapContent::default())`（`real_driver.rs:280-327`），新 main 下 `BootstrapContent::default()` 不再产出初始动物 → fauna 0 只，T7 单测 `sim.population() > humans` 失败。T7 的 `TODO(T3)` 适配点已过期 |
| 试合树 v0_slice | 未在试合树重跑（审校预算截止）；在 `main@c36aebb` 的试合树跑过：19/19 PASS，`mode=bootstrap_replay`、`primary_err=E-SAVE-META-MISMATCH` |

---

## 3. 实跑结果

### 3.1 `v0_slice`（`39bceea`，1024² / seed 3271 / 240 tick / `--driver sim` / `--json`）

```
wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out E:/新worldbox项目调查/tmp/recovery/review-t7-out-39bceea --json
```
- **exit 0**；墙钟 28 s（metrics `total_ms` 26969：gen 1709 / dual gen 3332 / reference gen 2114 / loop 9196；单步 p50 46.0 µs、p95 2578.9 µs、max 4866.1 µs（tick 0 bootstrap+内容加载）；26.1 tick/s）。
- **19 PASS / 0 FAIL / 0 PENDING**（另 asserts.txt 尾注 1 条 screenshot pending，非断言）：`no_error`、`tick_reached`(239)、`state_hash_changed`、`tick_milestones`(3)、`artifacts_metrics/trace/events/asserts/manifest`、`dual_deterministic`、`bootstrap_population`(136)、`births_observed`(60)、`deaths_observed`(10)、`powers_used`(6)、`powers_refused`(2)、`world_hash_cadence`(1)、`world_hash_count_metric`(1)、`save_load_roundtrip`(`equal=true`，`mode=bootstrap_replay`)、`save_file_written`。
- 关键值：`hash=0xa6d50e562dccfde4`、`world_hash=9af9a3b4…8714c7`（=连续跑终值，但见 §4 P1-2：实为 @200 节奏快照）、`population=136`、`events=844`、`commands_applied=7`、`duplicates=0`、`due_systems=13733`、`deferred=0`、`budget 65/512`、`save_bytes=5,672,892`（5.41 MiB，`WBSV`）、trace 94 事件、checkpoints `0xda632b738acf38b0 / 0xf089181e4ef7cddb / 0xa6d50e562dccfde4`。
- 产物：`metrics.json`、`trace.jsonl`、`events.jsonl`、`events.log`、`summary.txt`、`asserts.txt`、`manifest.json`、`save/v0_slice_120.wbs`（四类产物齐全）。
- `--strict` 复跑：**exit 0**，19/19（19 s）。
- trace 关键事件：tick 0 `Bootstrap mode=normal sites=3 households=12 adults=24 named=24 animals=57 population=81 content=true systems=weather,ai,econ,life,poli,fauna,powers,story`；`PowerUsed` power_id=29(Spawn)/16(fire)/6(rain)/10(lightning_storm)/29(spawn_person)/41(bless)；tick 104 `PowerRefused power_id=37 reason=InvalidParams(radius)`（heal radius 6 < handler 最小 15）；tick 112 `PowerRefused power_id=10 reason=OutOfBounds`；tick 120 `SaveWritten … bytes=5672892 sim_tick=121`；tick 121 `SaveLoaded … mode=bootstrap_replay verified=meta(seed,size,hashes,tick,population) primary_err=save error: E-SAVE-META-MISMATCH`。
- `Birth` 60 条全部 `source=fauna`（tick 0:53、7:2、14:1、15:1、151:2、219:1）；`Death` 10 条全部 `source=fauna`（predation/died，tick 105/131/203/221/231 各 2）；无重复事件。

### 3.2 `first-minute`（`39bceea`，512² / seed 3271 / 120 tick / `--driver sim`）

- **exit 0**；**13 PASS / 0 FAIL / 0 PENDING**；`hash=0x41840bef00be8b2f`、`population=88`、`events=387`、`commands_applied=3`、`save_load.equal=true`（`bootstrap_replay`）；`total_ms` 3006（gen 304 / loop 972；p50 16.7 µs / p95 301.0 µs）；产物 7 件 + `save/first-minute_60.wbs`。
- 跨进程双跑：`hash`、`assertion_summary`、`save_load.detail` 完全一致。
- `--strict`：exit 0（13/13）。

### 3.3 审校起点 `e3b588d` 实跑（留档对照）

- `v0_slice`：**18 PASS / 1 FAIL**（`powers_used` 0 —— 神力编号错位，6 个合法神力全部 `InvalidParams`，`powers_refused=8`）；`first-minute`：11/2（`powers_used`、`powers_not_refused` 失败）；`real_scenario` 3/5 失败。均由 `6a8d828` 修复。
- 中间 tip `96a2af8`：`v0_slice` 17/2（`no_error`+`save_load_roundtrip` 失败，`replay population 137 != saved population 24`——段 7 人口只计人类，`sim.population()` 含动物），由 `ded2607` 改为比 `life.roster.alive_count()` 修复。

### 3.4 探针（`tmp/recovery/review-t7-scratch/`）

- `--strict` + 未声明能力 pending（自定义场景 `requires: ["screenshots"]`）：不带 `--strict` exit 0（1 pass/1 pending）；带 `--strict` **exit 2**（1 pass/1 pending），但 `metrics.json.status` 仍为 `"pass"`（见 P1-3）。
- 非 Bootstrap 会话（默认 `SimSession::new` 64 人 fixture）+ `rain@1` + `Save@4/Load@5`：**exit 0，3/3 PASS，`mode=session_driver`**——证明 T2 真实 `restore_from_loaded` 主路径本身可用，bootstrap 会话之所以走回退是 `meta.content_hash` 口径问题（见 P1-1）。

---

## 4. 发现清单

### P0（1 项，合并阻断）

- **P0-1 与最新 main（`ecfd0ba`，T3/T4 已合）试合后 `wb_headless --lib` 失败：T7 的 `Bootstrap` 适配已过期，未消费 `ContentBundle`/T3 构造路径。**
  - 位置：`crates/wb_headless/src/real_driver.rs:280-327`（`build_bootstrapped_session`：`SessionBuilder::new(bcfg, BootstrapContent::default())`，`SimConfig { seed, size, style, persons: named.min(4096), settlements: 1, … }` → `SimSession::from_bootstrapped`）；`real_driver.rs:1153-1156`（`Bootstrap` 分支）；单测 `real_driver.rs:1713-1734`（`bootstrap_command_rebuilds_session_with_population_and_fauna`，`assert!(sim.population() > humans)`）。
  - 事实：main `db43093` 后 `from_bootstrapped` 自带 `FaunaSystem` 注册（`host.rs:726-738`），T7 的 `if !sim.system_names().contains(&"fauna")` 去重分支不再触发；`BootstrapContent::default()` 在新 main 下初始动物为 0 → 试合树 lib 96/1（`total=12, humans=12`）。
  - 连带：bootstrap 会话 `meta.content_hash = header.content_hash`（世界生成指纹）≠ `bundle.data_hash`（内容包哈希），`SimSession::restore_from_loaded`（`v0_save.rs:936-945`）返回 `E-SAVE-META-MISMATCH` → `RealDriver::handle_load` 永远落到 `replay_bootstrap_to` 回退（`real_driver.rs:815-875`），`mode=session_driver` 主路径在场景中从未生效（探针 3.4 已证主路径本身可用）。
  - 修：`Bootstrap` 改用 main 已有 `SimSessionDriver::build_session_with_bundle` / `SimSession::new_from_bundle_with`（`main:crates/wb_sim/src/session/ports.rs:71,85,441`）+ `BootstrapConfig::from_session_config`（`bootstrap.rs:231`）+ `BootstrapContent::from_bundle`（`bootstrap.rs:454`），`cfg = SessionConfig::new(seed, size, style_u8, StartMode::Fireseed).with_content_hash(bundle.data_hash)`；`meta.content_hash/rule_hash` 随之来自 bundle，`restore_session` 即走主路径；删/改过期 TODO(T3) 与 `FaunaSystem` 手工注册兜底；单测断言随新口径更新（人口含 fauna，动物数 > 0 或按新 bootstrap 默认值）。
  - 另需在合入提交中解决 2 文件 3 hunk 冲突，并把 main 的 `real_driver_from_bundle` 构造改为 `RealDriver::from_session(Box::new(sim), None)`。

### P1（5 项）

- **P1-1 `Load` 在 T2/T3 已合 main 的今天仍走确定性重放回退，DA-06 断言未验证真实存档内容恢复。**
  - 位置：`crates/wb_headless/src/real_driver.rs:752-876`（`handle_load`：先 `self.driver.restore_session(loaded, content)`，失败则 `replay_bootstrap_to`）；`real_driver.rs:689-745`（回退只校验 meta：seed/size/content_hash/rule_hash/tick/`life.roster.alive_count()`，再以 `BootstrapSpec` 重建 + 重放 `history`）；`crates/wb_headless/tests/real_scenario.rs:197` 断言 `mode == "bootstrap_replay"`。
  - 证据：v0_slice/first-minute trace 均为 `mode=bootstrap_replay … primary_err=save error: E-SAVE-META-MISMATCH`；`save_load.equal=true` 的终值来自重放而非存档字节。回退期间存档的 `life/econ/story/poli/ai/weather/fauna` 状态完全未读（`restore_session` 在 `E-SAVE-META-MISMATCH` 就返回，未进入 `restore_from_loaded_inner`）。
  - 修：按 P0-1 接入 `new_from_bundle_with` 后主路径即通；回退路径保留为显式降级（trace 已如实标注），但场景断言与测试应要求 `mode == "session_driver"`；`real_scenario.rs` 增 `mode` 不得为 `bootstrap_replay` 的验收断言（T2/T3 已合 main）。

- **P1-2 终态/检查点 `world_hash` 取的是 `StateHash@50` 节奏缓存（v0_slice 终态实为 tick 200 的快照），DA-06 对照与 checkpoints 不是 tick 240 的全量哈希；`state_hash()` 逐 tick 投影含 tick 项，`dual_run_eq`/`state_hash_changed` 偏弱。**
  - 位置：`crates/wb_headless/src/real_driver.rs:649-659`（`world_hash()` = `s.state_hash().world_hash`）；`real_driver.rs:1504-1516`（`state_hash_projection` = `world_hash[..8] ⊕ rotl(sh.tick·0x9E37…,17) ⊕ s.tick·0xD1B5…`）；`real_scenario.rs:219-235`（检查点与 `final_hash`/`final_world_hash` 都用 `driver.state_hash()/world_hash()`）；`wb_sim/src/session/host.rs:1128-1143,1178-1185`（`state_hash()` 返回 `cadence.last_state_hash`，仅 `tick % 50 == 0` 刷新；`last_world_hash` 仅 tick 0/400 刷新）。
  - 验证：v0_slice 终态 `hash=0xa6d50e562dccfde4` = `0x9af9a3b49365f60e…`（`world_hash`）`⊕ rotl(200·0x9E3779B97F4A7C15,17) ⊕ 240·0xD1B54A32D192ED03`（sh.tick=200、s.tick=240 精确吻合）→ `final_world_hash` 是 **tick 200** 的 WBH2 快照；DA-06 的 `equal` 比较的是两跑在 @200 的快照，**121..200 已覆盖、201..239 未入哈希**；`checkpoints` 的 tick 0/120/240 为 64 位投影（非 32B `world_hash`）；`dual_run_eq` 逐 tick 比对值含 `s.tick` 线性项，即使世界状态不变也会"不等"式变化，且 `@50` 之间世界变化不可见（tick 0→1 的 `pop=134` 等变化在投影里主要靠 tick 项体现）。
  - 修：检查点与终态改用 `session.snapshot_state_hash()`（现算全量 32B `world_hash`，`host.rs:1146-1148`）或 `compute_world_hash()`；`dual_run_eq` 逐 tick 用轻量投影 + 检查点全量 32B；`state_hash_changed` 应比较 `snapshot_state_hash().world_hash` 或 parts；`world_hash_count`/`Keyframe` 语义随之对齐。

- **P1-3 `--strict` 未写入 `wb_headless scenario --help`；strict 下 `metrics.json.status` 仍为 `"pass"`（与 exit 2 / manifest `status=pass, exit_code=2` 不一致）；toy 路径不处理 strict。**
  - 位置：`crates/wb_headless/src/cli.rs:112-124`（SCENARIO OPTIONS 无 `--strict`）；`cli.rs:392`（解析已实现）；`crates/wb_headless/src/real_scenario.rs:1016-1024`（`status` 只看 `summary.failed > 0`，未看 `strict_pending && pending > 0`）；`cli.rs:1171-1230`（toy 分支 `execute_scenario::<ToyDriver>` 无 strict 入参）。
  - 证据：探针 `strict_pending_probe`（1 pass/1 pending）`--strict` → exit 2、stderr 写明 `strict=true`，但 stdout JSON `status:"pass"`；`--help` 实测无 `--strict` 行。
  - 修：USAGE 增 `--strict`；`status` 在 strict+pending 时为 `"fail"`（或新增 `strict_fail`）；toy 路径明确拒绝或实现 strict（当前 `ScenarioArgs.strict` 注释写"真实驱动路径"，可接受但需在 USAGE 注明）。

- **P1-4 场景神力参数与 T6a handler 校验不匹配：`heal@104 radius 6` 被拒（`InvalidParams(radius)`，handler 最小 15），`powers_refused=2` 含此条。**
  - 位置：`crates/wb_headless/scenarios/v0_slice.ron`（`heal@104 center [520,520] radius 6`）；`crates/wb_sim/src/powers/handlers.rs:707-709`（`if radius < 15 || radius > meta.max_radius { InvalidParams("radius") }`）；`real_driver.rs:339-390`（显式 radius 原样传递，符合 T6a 契约）。
  - 影响：v0_slice 6 个"合法"神力实为 5 生效 + 1 被拒；`powers_used` 6≥5 与 `powers_refused` 2≥1 仍过，但场景语义与断言说明（"6 次合法施放均生效"）不符，掩盖了真实拒绝。
  - 修：`v0_slice.ron` heal 半径改 ≥15（如 radius 16）或把该条明确记为预期拒绝；同步断言 explanation。

- **P1-5 `births_observed`/`deaths_observed` 仅由动物事件满足（人类 0 出生/0 死亡），断言口径需登记为事件源校准。**
  - 位置：`crates/wb_headless/src/real_driver.rs:962-1071`（`emit_creature_events`：`FaunaSystem::last_events()` 的 `Born/Died/Predation` → `Birth/Death`，`LifeState.events` 的 `Birth/Death` 同源）；实测 v0_slice Birth 60/Death 10 全部 `source=fauna`，`LifeState.events` 贡献 0。
  - 事实：`FaunaState::spawn_child` 在 tick 0 即产 53 条 `Born`（成年动物初始能量满足繁殖条件，`fauna/state.rs:1890-1905`），属真实模型行为非伪造；人类 `LifeConfig.pregnancy_ticks=300 > 240`，240 tick 内无人类出生/死亡。
  - 修/登记：按 W6 R5 在验收记录登记"birth/death 事件源 = FaunaSystem 真实事件，人类 LifeEvent 待 T4 ChronicleBridge/更长时间窗"；若要求人类事件，需场景校准（延长 tick 或火种配孕，需主进程批准），不得伪造。

### P2（10 项）

1. **过期说明文本**：`crates/wb_headless/src/real_scenario.rs:352` 的 `notes` 写 "powers apply path on main is placeholder moisture write (T6 pending)"——main 已合 T6a（`PowerRuntime` 真 handler），实测 `PowerUsed` 6 条；`real_driver.rs:41-44` 模块注释仍称 main `save_bytes` 是回放载荷（T2 已合）。改为 T2/T3/T6 现状或删除。
2. **未知神力回退到 `ContentBundle.power_id` 编号错位**：`real_driver.rs:358-361` `builtin_id(&power_name).or_else(|| meta.map(|p| p.power_id))`——`bundle.power_id` 按 id 升序（`content/bundle.rs:260`），与 `POWER_DEFS` 下标（handler 表）不是同一套；内置名之外的 fallback 会指向错误 handler。建议 `builtin_id` 失败直接 `InvalidParams("unknown power")`，`meta` 仅取默认值/诊断。
3. **Save/Load 绝对路径直通**：`real_driver.rs:145-152` `resolve_save_path` 对绝对路径原样使用（`validate_safe_path` 只禁 `..`/根，`runner.rs:75-99`），场景可写/读 out 目录之外任意路径；建议限制在 `save_root` 之下（拒绝绝对路径或 `strip_prefix` 校验）。
4. **`wb_scenario_check --driver sim|real` 的 `command_line` 不含 `--out`**：`crates/wb_headless/src/bin/wb_scenario_check.rs:133-137`，复现命令缺输出目录（`metrics.json`/`manifest.json` 的 `command` 字段）；`run_real_scenario` 的 `spec.out_dir` 仍生效，仅复现文本不全。
5. **`driver` 标签两套**：`metrics.driver = "sim"`（`real_scenario.rs:433`）、`driver_label()` 恒 `"sim"`（`:148-150`）、manifest `capability_driver = "real"`、`scenario_runner` 的 `obs.driver = "real"`；verify_v0/报告读 `driver` 时需知晓。属口径说明，建议 `driver: "sim (real)"` 或在 notes 明确（已有 notes）。
6. **`commands_total` 死字段**：`real_driver.rs:553,575,1119` 只自增从不读取（clippy 不报写未读字段）；删或并入 `metrics().commands_total`。
7. **阶段一产物以 `status:"pass"` 写出**：`real_scenario.rs:973-1004` 在求值前先写 `status=pass` 的 metrics/manifest，若进程在求值/重写前崩溃会残留"pass"报告；建议阶段一写 `status:"running"`/`"pending"` 或只在终版写 status。
8. **`--dual` 无 `dual_run_eq` 断言时分歧不 fail**：`real_scenario.rs:888-907` 计算 `dual_equal` 但仅在场景存在 `DualRunEq` 断言时被 `evaluate_check` 消费；`--dual` 单独使用出现分歧时 exit 0（v0-08 审校 P2 遗留）。建议 `force_dual && dual_equal == Some(false)` 时强制 exit 2。
9. **`tick` 指标语义变更**：`real_driver.rs:1469-1471` `tick = last_tick`（N 步后 N−1），新增 `next_tick = session.tick()`（N）；main 旧 `RealDriver` 为 `sim.tick()`（N）。`tests/longrun.rs:493,499` 已同步（tick=2/next_tick=3），但 longrun 报告/verify_v0 读 `tick` 的下游需知悉；`tick_reached` 场景断言依赖新语义。
10. **测试覆盖缺口**：`tests/real_scenario.rs` 仅断言 `mode == "bootstrap_replay"`（`:197`），无 `session_driver` 主路径/双跑分歧负例/`--dual` 无断言分歧/绝对路径拒绝/`--strict` status 断言；`real_scenario.rs` 无 `wb_scenario_check --driver real` 别名测试；`real_driver.rs` 单测 `real_driver_maps_power_command_to_world_change` 只测 `PowerUsed` 存在，未校验 `power_id` 与 `POWER_DEFS` 对齐（本次错位靠手工实跑才发现）。

---

## 5. 实现核查（通过项）

- **结构**：`RealDriver` 持 `Box<dyn GameSession>`（`real_driver.rs:535-565`）+ `SimSessionDriver` + `Arc<ContentBundle>` + `WbsvCodec`；`wb_api::GameSession` 增默认 `as_any/as_any_mut`（`wb_api/src/session.rs:396-406`，默认 `None` 不破坏实现），`SimSession` 覆写 `Some(self)`（`wb_sim/src/session/ports.rs:229-235`）——`wb_api`/`wb_sim` 改动仅 +19 行，无行为变更。
- **命令路径真实**：`Bootstrap` → `SessionBuilder::build` + `SimSession::from_bootstrapped`（tick 0 限，二次/非 0 tick 记 `CommandIgnored`）；`Power/Boost/Bless/Heal/Disaster/Meteor/Cull` → `PowerOp`（`builtin_id` 为编号源、`radius/strength` 未给置 0、`params=[PARAM_USE_DEFAULT;4]`、`count→params[0]`）经 `GameSession::submit`（`next_command_seq` + `commit_tick=session.tick()`）；`Spawn(person)` → `spawn_person` 神力；`Save@N` 延迟到 step 后写（`sim.tick()==N+1`）；`Load@M` 在 step 前恢复（`sim.tick()==M`）；`Keyframe` tick 0 + 400 倍数。
- **错误处理无 panic**：`init` 失败 → `SimInitError` 事件 + `state_hash()=0`；Load 读/解码/恢复失败 → `Error` 事件不中断；Bootstrap 失败 → `Error`；`clamp/coord_u16` 饱和转换；库路径无 `unwrap/expect/panic!`。
- **确定性**：双实例逐 tick `state_hash`/metrics/events/checkpoints 一致（`dual_deterministic` PASS）；跨进程 `first-minute` hash 一致；`state_hash` 缓存每 step 失效；`session_mut/game_session_mut` 失效缓存；`replay_bootstrap_to` 后 `drain_session_events()` 防重复 `PowerUsed`；`world_hash_count = 1 + tick/400` 读档/重建口径一致（`sim_driver` 8/8）。
- **断言求值**：`scenario_runner::evaluate_check` 对 `SaveLoadHashEq` 三态（`Some(true)→Pass / Some(false)→Fail / None→Pending`）且受 `requires_driver: real` + `requires` 门控（`tests/real_scenario.rs:97-158`）；`REAL_CAPABILITIES` 8 项无 `screenshots`（`scenario_runner.rs:64-73`）；`driver_capabilities("real"|"sim")` 同集、`toy` 空；`evaluate_legacy_assertion`/`evaluate_event_pattern`/`screenshot_pending_labels` 提为 `pub` 复用，无放宽。
- **CLI**：`v0_slice`/`first-minute` 内置（`include_str!`，`cli.rs:1004-1025`，别名 `v0-slice`/`first_minute`）；`--driver sim|real` 归一为 `sim`（`parse_driver`，`cli.rs:223-231`）分派 `run_real_scenario`；`--json` 仅 stdout JSON；`--strict` 解析已实现（`cli.rs:392`）；`--dual` → `force_dual`；退出码 0/2/1 与 `run_scenario_command` 约定一致；`wb_scenario_check --driver toy|sim|real` 三态，保留 main 的 `validate_safe_path` + `MAX_INPUT_BYTES`。
- **main 加固保留**：`wb_scenario_check.rs` 保留 `--out` 预校验与 16 MiB 上限（`:94,103`）；`lib.rs` 的 `PLACEHOLDER-EDGE(HB-011)` 注释与 main 一致（分支未改该行，合并由 main 的 validate-content 接管）。
- **测试**：`tests/real_scenario.rs` 5 项（能力声明、三态+门控、内置 first-minute 13/13 端到端、自定义 Bootstrap+Power+Save/Load+`--strict`+`--driver real`、`wb_scenario_check --driver sim` 冒烟）；`v0_scenarios.rs` 仅改 pending 文案断言（`not implemented` → `save/load round-trip comparison not executed`），与实现一致；`longrun.rs` 仅同步 `tick`/`next_tick`；`tests/sim_driver.rs` 未改仍 8/8。

---

## 6. 合并前必改项（交 merge runner / T7 修）

1. **（P0-1）** `Bootstrap` 改走 `SimSessionDriver::build_session_with_bundle` / `SimSession::new_from_bundle_with`（+`BootstrapConfig::from_session_config` + `BootstrapContent::from_bundle`，`cfg.content_hash = bundle.data_hash`），去掉 `FaunaSystem` 手工注册兜底与过期 TODO(T3)；更新 `bootstrap_command_rebuilds_session_with_population_and_fauna` 断言使与最新 main 一致。
2. **（P0-1 连带 + P1-1）** 解 2 文件 3 hunk 冲突（`lib.rs` 并集导出；`real_driver.rs` imports 并集 + 两个测试都留；`real_driver_from_bundle` 改 `RealDriver::from_session(Box::new(sim), None)`）；场景 `Load` 必须走 `mode=session_driver`，`tests/real_scenario.rs:197` 改为断言 `session_driver` 并在 v0_slice 复跑确认 `primary_err` 消失。
3. **（P1-2）** 检查点/终态 `world_hash` 改用 `snapshot_state_hash().world_hash` 现算（非 `@50` 节奏缓存）；`dual_run_eq` 逐 tick 轻量 + 检查点全量 32B；重录 v0_slice/first-minute 金值（`hash`/`world_hash`/`save_bytes`/`checkpoints`）到报告/agent note。
4. **（P1-3）** `--help` 增 `--strict`；strict+pending 时 `status="fail"`；toy 路径注明或实现。
5. **（P1-4/P1-5）** `v0_slice.ron` heal 半径 ≥15（或登记为预期拒绝）；在验收记录登记 births/deaths 事件源=Fauna 真实事件（人类 LifeEvent 待 T4/更长窗口），不伪造。
6. **（P2 必做小项）** 更新 `real_scenario.rs:352`/`real_driver.rs:41-44` 过期说明；`builtin_id` 失败不回落 `bundle.power_id`；限制 Save/Load 绝对路径；`wb_scenario_check` command_line 补 `--out`；删 `commands_total`。

## 7. 证据与限制

- 日志：`tmp/recovery/review-t7port-test.log`（`e3b588d`）、`review-t7port-test-all.log`（`e3b588d --no-fail-fast`）、`review-t7port-test-tip.log`（`96a2af8`）、`review-t7port-test-39bceea.log`（终审）、`review-t7port-test-merge.log`（试合 `c36aebb`）、`review-t7port-test-merge2.log`（试合 `ecfd0ba`）、`review-t7port-clippy*.log`、`review-t7port-fmt*.log`。
- 产物：`review-t7-out`（`e3b588d`）、`review-t7-out-tip`（`96a2af8`）、`review-t7-out-39bceea`（终审 v0_slice）、`review-t7-fm-39bceea`(+`-b`)、`review-t7-out-strict`、`review-t7-out-merge`、`review-t7-fm-merge`、`review-t7-scratch/`（探针）。
- 限制：试合 `ecfd0ba` 树只跑 `cargo check` + `cargo test -p wb_headless`，未跑 v0_slice（预算截止，主进程 04:55 催办）；未跑全 workspace/`verify_v0.mjs`；`cargo test` 为 dev profile（非 release）；`clippy` 仅 `-p wb_headless`。审校期间分支 tip 三次变动（`e3b588d`→`96a2af8`→`39bceea`），结论以 `39bceea` 为准。
