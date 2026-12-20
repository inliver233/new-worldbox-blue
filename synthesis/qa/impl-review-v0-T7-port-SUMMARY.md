# V0-T7 真实场景驱动移植（`RealDriver`/`real_scenario` → main）· 独立审校摘要（任务 `review-t7port`）

**结论：修后可合（Conditional Pass）｜总评 7.2/10（分支自身 8.2 / 合并就绪 6.0）｜P0×1 / P1×5 / P2×10。** 详版 `synthesis/qa/impl-review-v0-T7-port.md`。

**对象**：`feat/v0-T7-port`；审校期间分支 tip 三次推进 `e3b588d` → `96a2af8`（含 `6a8d828`）→ **终审 `39bceea`**；main `01bda43` → 终审对照 **`ecfd0ba`**（已合 T3/T4 `db43093`、16E `fauna/powers` `3932014`、validate-content、perf-regression）。分支相对 `01bda43` 12 文件 +3198/−174（`real_driver.rs` +1548、新 `real_scenario.rs` +1102、新 `tests/real_scenario.rs` +338、`cli.rs` +107、`scenario_runner.rs` +89、`wb_scenario_check.rs` +82、`wb_api/session.rs` +11、`wb_sim/ports.rs` +8、agent note +61）；零新依赖；`#![forbid(unsafe_code)]`，库路径无 `unwrap/expect/panic!`。

**实跑（独立 target `E:\rust\target-review-t7port`，临时 worktree 已清理）**
- `39bceea` 单独态：`fmt --check`、`clippy -p wb_headless --all-targets --locked -- -D warnings` 均 exit 0；`cargo test -p wb_headless --locked --no-fail-fast` → lib **90**、cli **33**、full_stack 16+2i、longrun **8**、patrol 1、powers_world_hash 2、real_scenario **5**、sim_driver **8**、v0_scenarios **12**、doctest 1 全绿；仅 `session_codec_roundtrip` 2 项 FAIL（`E-SAVE-SIM-SYSTEM-UNKNOWN`）——**main@`01bda43` 基线复现同 2 项 FAIL，属 main T2 遗留非 T7 回归**（main `3932014` 已修）。
- **`v0_slice`（1024²/seed 3271/240 tick/`--driver sim`/`--json`）：exit 0，19 PASS / 0 FAIL / 0 PENDING**（墙钟 28 s；`hash=0xa6d50e562dccfde4`、`population=136`、`events=844`、`commands_applied=7`、`save_bytes=5,672,892`、trace 94、四类产物+`save/v0_slice_120.wbs` 齐全）；`--strict` 同 19/19 exit 0。
- **`first-minute`（512²/120 tick）：exit 0，13/13 PASS**（3.0 s，`hash=0x41840bef00be8b2f`）；跨进程双跑 hash/断言/save_load 细节一致；`--strict` exit 0。
- 起点 `e3b588d`：v0_slice 18/1（`powers_used` 0，神力编号用 `ContentBundle.power_id` 错位）、real_scenario 3/5 失败，已由 `6a8d828`（`builtin_id`+`PARAM_USE_DEFAULT`）修复；`96a2af8`：v0_slice 17/2（replay 人口含动物 137≠24），已由 `ded2607` 改比 `life.roster.alive_count()` 修复。
- 探针：`--strict`+未声明能力 pending → exit 2 但 `metrics.status` 仍 `"pass"`；非 Bootstrap 会话 Save/Load → **`mode=session_driver` 3/3 PASS**（T2 主路径本身可用）。

**冲突（`git merge-tree`）**
- 对 `main@01bda43`：0 冲突。对 **`main@ecfd0ba`：2 文件 3 hunk**——`crates/wb_headless/src/lib.rs`×1（`real_driver_from_bundle` 导出 vs `real_scenario` 导出，并集）；`crates/wb_headless/src/real_driver.rs`×2（imports 并集；main 新单测 `real_driver_from_bundle_bootstraps_with_content_hashes` 与分支新单测相邻）。另 main 的 `real_driver_from_bundle` 用旧结构体字面量构造，需改 `RealDriver::from_session(Box::new(sim), None)`。
- 机械解冲突后试合树：`cargo check -p wb_headless --all-targets --locked` 通过；`cargo test -p wb_headless` → **lib 96 passed / 1 failed**（`bootstrap_command_rebuilds_session_with_population_and_fauna`：`total=12, humans=12`），其余 cli 33 / real_scenario 5 / session_codec_roundtrip 3 / sim_driver 8 / v0_scenarios 12 / validate_content 8 / perf_regression 15+1i 等全过。

**P0×1**
- **P0-1 与最新 main 试合后 lib 失败：T7 `Bootstrap` 适配过期**（`real_driver.rs:280-327,1153-1156`；单测 `:1713-1734`）：main `db43093` 后 `from_bootstrapped` 自带 `FaunaSystem` 注册（`host.rs:726-738`），T7 仍 `SessionBuilder::new(bcfg, BootstrapContent::default())` → 初始动物 0、`sim.population()==humans`；且 bootstrap `meta.content_hash`（生成头）≠`bundle.data_hash` → `restore_from_loaded` 返回 `E-SAVE-META-MISMATCH`（`v0_save.rs:936-945`），Load 永远落 `replay_bootstrap_to` 回退。修：改用 main 已有 `SimSessionDriver::build_session_with_bundle` / `SimSession::new_from_bundle_with` + `BootstrapConfig::from_session_config` + `BootstrapContent::from_bundle` + `cfg.with_content_hash(bundle.data_hash)`。

**P1×5（带 文件:行号）**
- **P1-1 `Load` 仍 100% 走确定性重放回退**（`real_driver.rs:689-745,752-876`；`tests/real_scenario.rs:197` 断言 `mode=="bootstrap_replay"`）：trace 均 `mode=bootstrap_replay primary_err=E-SAVE-META-MISMATCH`，`save_load.equal=true` 来自重建+重放而非存档字节；修 P0-1 后须改断言 `mode=="session_driver"`。
- **P1-2 终态/检查点 `world_hash` 取 `StateHash@50` 节奏缓存**（`real_driver.rs:649-659,1504-1516`；`real_scenario.rs:219-235`；`host.rs:1128-1143,1178-1185`）：v0_slice 终态 `hash=0xa6d50e562dccfde4` 经精确验证 = `world_hash 0x9af9a3b4…`（tick 200 快照）`⊕ rotl(200·0x9E37…,17) ⊕ 240·0xD1B5…` → DA-06/检查点实为 @200 快照，201..239 未入哈希；`dual_run_eq` 逐 tick 投影含 `s.tick` 项偏弱。修：检查点/终态用 `snapshot_state_hash().world_hash` 现算。
- **P1-3 `--strict` 未入 `--help`（`cli.rs:112-124`）；strict+pending 时 `metrics.status` 仍 `"pass"`（`real_scenario.rs:1016-1024`）**；toy 路径无 strict（`cli.rs:1171-1230`）。
- **P1-4 `v0_slice.ron` `heal@104 radius 6` 被 handler 拒（最小 15，`powers/handlers.rs:707-709`）**：`powers_refused=2` 含此条，"6 合法神力全生效"不成立（5 生效 1 被拒）；改半径 ≥15 或登记为预期拒绝。
- **P1-5 births/deaths 仅动物事件**（`real_driver.rs:962-1071`）：v0_slice Birth 60/Death 10 全 `source=fauna`（tick 0 即 53 条 `Born` 属模型真实行为），`LifeState.events` 贡献 0（人类孕期 300>240）；按 W6 R5 登记事件源校准，不伪造。

**P2×10 要点**：`real_scenario.rs:352` notes 仍称 powers 是占位 moisture（T6 已合，实测 6 条 PowerUsed）、`real_driver.rs:41-44` 称 save 为回放载荷（T2 已合）；未知神力回落 `bundle.power_id` 编号错位（`:358-361`）；Save/Load 绝对路径直通（`:145-152`）；`wb_scenario_check` command_line 缺 `--out`（`:133-137`）；`driver` 标签两套（metrics `"sim"` / capability `"real"`）；`commands_total` 死字段（`:553,1119`）；阶段一产物先写 `status:"pass"`（`real_scenario.rs:973-1004`）；`--dual` 无断言时分歧不 fail（`:888-907`）；`tick` 指标改 `last_tick`（N−1）+`next_tick`（`:1469-1471`，longrun 已同步）；测试缺口（无 `session_driver` 主路径/双跑负例/`--dual` 分歧/strict status 断言）。

**通过项**：`Box<dyn GameSession>`+`as_any` 默认 `None` 契约增量（+19 行）；Power 经 `builtin_id`+`PARAM_USE_DEFAULT` 走 `GameSession::submit`→`PowerRuntime` 真 handler→`SessionEvent::PowerUsed`（6 条）；越界 `OutOfBounds`；Save/Load 走 `WbsvCodec`+`SessionDriver::restore_session`；`Keyframe` tick 0/400；`scenario_runner` `SaveLoadHashEq` 三态+能力门控；`REAL_CAPABILITIES` 8 项；CLI 内置 `v0_slice`/`first-minute`、`--driver sim|real` 分派、`--json`/`--dual`；main 加固保留（`validate_safe_path`/`MAX_INPUT_BYTES`）；错误处理无 panic；双实例/跨进程确定。

**合并前必改**：① P0-1 `Bootstrap` 切 `new_from_bundle_with` + 更新单测；② 解 2 文件 3 hunk 冲突 + `real_driver_from_bundle` 改 `from_session`，Load 断言改 `session_driver` 并复跑确认 `primary_err` 消失；③ 检查点/终态改现算 `snapshot_state_hash().world_hash`，重录金值；④ `--strict` 入 help + strict 时 status=fail；⑤ heal 半径 ≥15、登记 births/deaths 事件源；⑥ 清过期说明、去 `bundle.power_id` 回落、限绝对路径、command_line 补 `--out`、删 `commands_total`。

**证据**：`synthesis/qa/impl-review-v0-T7-port.md` §0–§7；日志/产物 `tmp/recovery/review-t7*`；临时 worktree（`review-t7port`、`-mainbase`、`-merge`、`-merge2`）与 `E:\rust\target-review-t7port` 已清理；Agent Note：`synthesis/qa/agent-notes/review-t7port/implemented/testing/2026-12-21-v0-T7-review.md`。
**限制**：试合 `ecfd0ba` 树仅 `check`+`cargo test -p wb_headless`（未跑 v0_slice，主进程 04:55 催办截止）；未跑全 workspace/`verify_v0.mjs`；dev profile。
