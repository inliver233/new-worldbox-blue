# 独立审校：`fix/simroot-p1-fix`（A）+ `fix/patrol-e-r2`（B）第二轮（task `review-simroot-e-r2`）

> **审校对象 A**：`fix/simroot-p1-fix @ 4d7bfa6`（基于 `b0eeaf6`；16 文件 / +1784 −157；`wb_sim/src/session/{ports,chronicle}.rs` 新增，`host/tick/systems/view_source/save/mod/command` + `wb_headless/{real_driver,runner,sim_save}` + `tests/session_root`/`sim_driver` + 报告）。对照 `synthesis/qa/impl-review-simroot-bootstrap.md` A 部分（P1×7 / P2×14）。
> **审校对象 B**：`fix/patrol-e-r2 @ 1f7891b`（基于 `b0eeaf6`；67 文件 / +2119 −176；`scripts/verify.mjs|verify.config.json|verify.sh|verify.ps1` 引入自 `feat/i0-verify-entry @ a4889f6` 并修，`check_deps_gate.sh` D44，ci.yml +65，rustdoc 断链修复，allow reason，wb_data tests/common，TESTING v1.3，I0 报告附录）。对照 `synthesis/qa/patrol-e-tests-gates-r2.md`（P0×1 / P1×6 / P2×10）。
> **审校方式**：只读（未合并、未改分支源码、未改 main 工作区）；构建/测试全部在 `--detach` 临时 worktree（`_review-sre2-{a,b,merge-a,merge-b,merge-b2}`，已清理）与独立 `CARGO_TARGET_DIR='E:\rust\target-review-sre2'` 执行。日志在 `E:/rust/review-sre2/`。
> **main 快照（审校期间 main 被并发推进 4 次）**：进入时 `5d1bc45` → `959afe4`（V0-17 首次合并，**wb_sim 编译红 E0252** `HazardKind/WeatherKind` 重复 re-export）→ `b26aa54`（V0-17 修复：去重 re-export；A/B 试合基线）→ `a074593`（合入 i5-first-screen：`wb_app` 默认 feature `bevy_view` 开启、ci.yml 改 `--no-default-features`、`check_deps_gate.sh` 同步 D44 + `--no-default-features`）→ `dbcdf0e`（V0-17 复核修复 `c09b025`：`wb_sim::session` 重导出 V0-17 `SimChronicle`；冲突面复核基线）。**两分支均未 rebase 到新 main**。
> **两分支关系**：A/B 均以 `b0eeaf6` 为基；A+B 互试合仅 `crates/wb_sim/src/session/host.rs` 1 处冲突（allow reason 文案）。

---

## 0. 结论速览

| 分支 | 结论 | 评分 | P0 / P1 / P2 | 是否可合并 main |
|---|---|---:|---|---|
| **A `fix/simroot-p1-fix @ 4d7bfa6`** | **有条件通过（Conditional Pass）** | **7.5 / 10** | **0 / 3 / 8** | **不可直接合并**：需 rebase 到当前 main + 集成补丁 + 修 2 个新 P1（replay 乱序 seq 恢复、SessionSaveSource↔SaveCodec 契约）后复验 |
| **B `fix/patrol-e-r2 @ 1f7891b`** | **有条件通过（Conditional Pass）** | **7.8 / 10** | **0 / 3 / 6** | **有条件可合并**：分支本身全绿；合入最新 main（`dbcdf0e`）前/随带必须 ① `verify.mjs`/ci `docs` 补 `--no-default-features`（否则新增 deps 步 266 违规、docs job 拉 Bevy）② 补 3 处 main 新增 rustdoc 错误 ③ 主进程裁决 ci 10 阶段取舍并修 I0 报告 |

**关键新发现（两分支均需主进程注意）**
1. **A-P1-R1（新，已复现）**：`SimSession::restore_from_bytes` 重放日志时用 `commands.submit(cmd)`；当存在「小 seq 未来 commit_tick + 大 seq 先应用」的合法命令序列时，重放把已应用过的水位（`applied_through`）当重复丢弃该命令 → 哈希不符、**合法存档被拒载**（`Decode("restored simulation state hash does not match saved hash")`）。根因是 A-P1-1 引入的乱序 seq 语义与 `CommandQueue::submit` 的 `seq <= applied_through → Duplicate` 不兼容；修复：重放用 `restore_pending`（或专用 replay 入队）绕过水位。
2. **A-P1-R2（合并阻断）**：A 与当前 main（`b26aa54`/`dbcdf0e`）除 2 处文本冲突外还有语义/编译冲突：`from_bootstrapped` 缺 4 字段（E0063，已实测）；`from_bootstrapped` 未注册 `WeatherSystem`；`SimChronicle` 在 `wb_sim::session`/根级重复导出（E0252）且 A 的 `session::chronicle::SimChronicle = StoryState` 占位渲染与 main V0-17 `wb_sim::chronicle::SimChronicle`（模板/ingest）语义重复；`WHEEL_KIND_AUTO_SAVE` 重复 re-export；main `tests/bootstrap.rs` 断言 `system_count()==5` 与 6 内置系统冲突。**最小集成补丁已实测**（4 字段 + 注册 weather + 测试 5→6 + 去重导出）：workspace `cargo check --all-targets` 通过，`session_root` 34/34、`bootstrap` 24/24 全绿（约 0.5 人日）。
3. **A-P1-R3**：`SessionSaveSource for SimSession` 未真正满足 `SaveCodec::encode`：只写段 16（无段 18/terrain，`terrain()` 默认 `None`），`meta().format_major = 0`；V0-03 分支的 `WbsvCodec::encode_detailed` 要求 `format_major == 1` 且必须由 `write_sections` 提供段 18 → 直接 `Input("missing required section 18")`/`UnsupportedVersion`。且 base/main 的 `wb_save` 尚无 `SaveCodec` 实现，`wb_headless::sim_save` 仍直接用 `SaveBuilder/SaveReader`，新端口未被消费。**答案：`SessionSaveSource` 不调用 `wb_save`（分层上 `wb_sim` 不应依赖 `wb_save`），只实现了端口；但端口实现不完整，V0-03 接入会失败。**
4. **B-P1-R1（最新 main 集成阻断）**：main `dbcdf0e`（i5-first-screen 合入后）`wb_app` `default = ["bevy_view"]`。B 的 `scripts/verify.mjs` 的 `cargo metadata --format-version 1 --locked --filter-platform`（:523）/ `cargo tree` 回退未带 `--no-default-features` → 在 `dbcdf0e + B` 实测 `node scripts/verify.mjs --only deps --json` **FAIL（266 项 GATE-02 违规：bevy/wgpu/winit/… 全进 normal 闭包）**；B 的 ci.yml 又把该命令加入 `deps` job → 合入即红。同时 verify.mjs 的 clippy/test/docs 与 ci.yml `docs` job 也未带 `--no-default-features`（会编译 Bevy；main ci.yml 已切 `--no-default-features`）。
5. **B-P1-R2**：main `dbcdf0e` 自身 `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps` 仍有 **3 条** main 新增（V0-05/V0-17，B 未触碰文件）rustdoc 错误：`wb_sim/src/chronicle/templates.rs:14`（私有链接 `render_template_text`）、`wb_sim/src/session/bootstrap.rs:696`（私有链接 `SITE_FALLBACK_TOP_K`）、`wb_sim/src/session/mod.rs:34`（`bootstrap` 函数/模块歧义）。B 的 "65 条全修" 只覆盖 base `b0eeaf6`；合并树实测 `doc exit 101`；临时补这 3 行后 `doc exit 0`。B 新增阻断 `docs` job → 合入后该 job 红。
6. **B-P1-R3**：B 的 `ci.yml` **未保留** `i0-verify-entry` 的 10 阶段结构（与 `synthesis/ops/merge-fix-patrol-e-ci-2026-12-17.md` §6「主进程已指示并集保留 i0 的 10 阶段 ci.yml」不符）：实际 = main 6 job（fmt/clippy/test+heavy/nextest-optional/deps/nightly-ignored）+ `docs` + `perf-regression` = **8 job**；i0 的 stage-03/04/05/06/07/09/10 未入（03/04/06 本会自动 SKIP；05 bench-smoke、09 nightly ubuntu+windows `--full`、10 weekly release 为真实能力）。`docs/I0_VERIFY_ENTRY_REPORT.md` 正文仍描述 10 阶段 CI 与 "44 rustdoc errors"，与附录/实际矛盾。
7. **main 自身曾编译红**：`959afe4`（V0-17 首次合并）`wb_sim` E0252 重复 re-export `HazardKind/WeatherKind`，`b26aa54` 已修；审校期间另见 `v0-12` 审校报告记录同一问题。当前 `dbcdf0e` 编译正常（合并树 `cargo test` 1795/0/14 佐证）。

---

## 1. 分支 A `fix/simroot-p1-fix @ 4d7bfa6`

### 1.1 分支门禁实测（detached `_review-sre2-a`）

| 检查 | 结果 | 耗时 | 备注 |
|---|---|---:|---|
| `cargo fmt --all -- --check` | **exit 0** | 18 s | — |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** | 65 s | 0 warning |
| `cargo test --workspace --locked --no-fail-fast` | **exit 0** | 221 s | **1743 passed / 0 failed / 12 ignored**（58 result 行）；对比 base 1725 → **+18** ✓ |
| `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0** | 5 s | 2 passed（t15/t16） |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 101** | 7 s | 42 条均为 base `b0eeaf6` 既有（wb_core 1 / wb_world 39 / …）；非 A 新增；A 新模块在 wb_core/wb_world 失败后未被检查；需 B 的 rustdoc 修复 + main 3 条新错误一并修后才绿 |

测试计数核实：`session_root` 21→**34**（+13，含 1 改写）、`sim_driver` 6→**8**（+2）、`command.rs` 11→**13**（+2）、`real_driver.rs` 5→**6**（+1），合计 **+18** ✓；新增测试名与报告 §12.4 一致。

### 1.2 A P1×7 逐条闭合核实

| 旧编号 | 报告状态 | 审校核实 | 结论 |
|---|---|---|---|
| A-P1-1 `commit_tick` | 已修 | `CommandQueue::drain_due_into(now_tick)` 只消费 `commit_tick <= tick`、未来命令留 pending；`restore_pending` 绕过水位；`apply_command` 拒绝过去刻；`future_commit_tick_command_waits_until_its_tick`（tick 1..4 哈希不变、tick 5 生效）、`commit_tick_equals_current_tick_applies_next_step_and_past_is_rejected` 实跑通过 | **已修，但引入新 P1（A-P1-R1）**：重放日志用 `submit`，乱序 seq 未来命令存档不可恢复（已复现） |
| A-P1-2 神力/`PowerHandler` | 部分（过渡） | main `b0eeaf6` 的 `wb_api::PowerHandler` 已只读（`preview/resolve`），A 保留过渡 `PowerHost::apply_power`（main 同形）；`save.rs` 未知 `CommandKind` 显式报 `Decode`（不再 255）；`GameSession::submit` 立即回执 + 阶段 1 `PowerUsed/PowerRefused` 事件 | **部分闭合（可接受）**：`PowerRuntime`/52 神力表仍待 `feat/i6-powers-handlers`（未合 main；main 现无 `PowerRuntime`）；`pending_powers` 过渡保留 |
| A-P1-3 `GameSession`/`SessionDriver`/`ChronicleView`/`SessionSaveSource` | 已修 | `ports.rs` 实现 `GameSession for SimSession`（config/tick/phase/step_one→TickReport/submit→Receipt/next_command_seq/view/view_source/state_hash/world_hash/chronicle/drain_session_events/save_source/set_speed/set_paused/request_step）、`SessionSaveSource`（meta+write_sections）、`SimSessionDriver: SessionDriver::{new_session,restore_session}`；`chronicle.rs` 实现 `ChronicleView for StoryState`；`Box<dyn GameSession>` 测试通过；`GameSession: Send` 满足 | **实现齐全，但两个缺口**：① `SessionSaveSource` 不满足 `SaveCodec::encode`（A-P1-R3）；② `SimChronicle = StoryState` 与 main V0-17 `SimChronicle` 重名/语义重复（A-P1-R2） |
| A-P1-4 状态注入/下钻 | 部分（待 v0-05） | `SimSystem::{as_any,as_any_mut,as_chronicle}` + `SimSession::{system_as,system_as_mut,econ_state,life_state,ai_state,story_state,poli_world,weather,hazards}`；`LifeSystem::new` 标注夹具。**main 已合 V0-05**（`from_bootstrapped`），但 A 未集成：合并 main 时 `from_bootstrapped` E0063 缺 4 字段且未注册 `WeatherSystem`（A-P1-R2） | **部分闭合**：下钻已加；与 V0-05 整合缺失，合并即编译失败 |
| A-P1-5 `wx` 接入 | 已修 | `WeatherSystem`（`Phase::Environment`，order 10）包装 `wx::Weather`+`HazardTable`，每 tick `step_weather`/`step_hazards`；`state_hash` 映射 `PartsHash.weather`；内置系统 5→6（`weather` 排首位）；`weather_system_runs_in_environment_phase_and_is_deterministic`（80 tick 双实例逐 tick 相等、`systems_run==6`、`parts.weather` 非零且变化）、`save_restore_preserves_weather_and_all_system_hashes`、`save_load_preserves_weather_and_all_system_hashes`（容器往返+续跑 10 tick）实跑通过 | **已修（确定性/8 阶段映射成立）**。**ViewSource/weather**：`wb_api::view::WorldView` 无天气字段；天气经 `set_moist`/`set_flag(Snow)` → `Chunk::touch` 置脏 → tick 末 `terrain_snap` 写时复制更新 + `FrameDelta` 脏块 Terrain → `SimView::tile()` 可见 `moist`/`flags`；`SimSession::weather()/hazards()` 提供状态访问。**无专用天气视图投影、无测试显式断言天气经 SimView 可见**（P2） |
| A-P1-6 时间轮/AUTO_SAVE | 已修 | `StepOutcome.wheel_due`/`auto_save_due`；`WHEEL_KIND_AUTO_SAVE=0x00A5` 触发 `SessionEvent::Notice{code: NOTICE_AUTO_SAVE}`；`wheel_due_events_are_exposed_and_auto_save_is_flagged` 通过；与 main V0-05 注入的 10 条 AUTO_SAVE 在合并树实测兼容（`bootstrapped_state_injects_into_sim_session` 在 5→6 修正后全绿） | **已修**（常量与 main `bootstrap.rs` 重复定义，P2） |
| A-P1-7 `SimView` 快照 | 已修 | `SimView` 改持 `Arc<Vec<TerrainBase>>`+width/height；`SimSession::terrain_snap` 构造时全量、每 tick 末仅脏块 `Arc::make_mut` COW；`tile()` 读快照越界零值；`view_is_immutable_snapshot_across_ticks` 验证旧视图跨 tick 不变、新视图 tick 前进 | **已修** |

### 1.3 A 新发现

**P1（3）**
- **A-P1-R1（新，复现）**：`host.rs:1028-1037` 重放日志用 `sim.commands.submit(cmd)`。`CommandQueue::submit`（`command.rs:284-291`）对 `seq <= applied_through` 返回 `Duplicate`。场景：tick 0 提交 `seq=1 commit_tick=5` 与 `seq=2 commit_tick=0` → tick 0 应用 seq2（`applied_through=2`），tick 5 应用 seq1（`applied_through` 保持 2）；tick 7 存档；重放到 tick 5 时 `submit(seq=1)` 被判 Duplicate → 不应用 → 哈希不符 → `restore_from_bytes` 返回 `Decode("restored simulation state hash does not match saved hash")`。已在 detached worktree 用临时测试 `crates/wb_sim/tests/review_repro.rs` 复现（FAILED；随后删除）。修复：重放日志改用 `restore_pending`（不按水位丢弃）并让 `drain_due_into` 推进水位；补测试（乱序 seq + 未来 commit_tick + 存档恢复）。
- **A-P1-R2（新，合并阻断）**：与 main（`b26aa54` 实测 / `dbcdf0e` 复核冲突面同）：
  - 文本冲突 2 文件：`crates/wb_sim/src/session/host.rs`（尾部 `_assert_sim_driver_bound`：A 删 / main 保留带 reason）、`crates/wb_sim/src/session/mod.rs`（文档注释：main V0-05 段 vs A 更新段；下方另有语义冲突）。
  - 编译/语义：① `from_bootstrapped` 缺 `terrain_snap/session_config/phase/session_events` → **E0063**（`host.rs:656`）；② `from_bootstrapped` 未注册 `WeatherSystem`（bootstrap 会话 5 系统 vs 普通 6 系统，状态哈希口径不一致）；③ `mod.rs` 同时有 A `pub use chronicle::SimChronicle;`（=StoryState 别名）与 main `pub use crate::chronicle::{… SimChronicle …}` → E0252；`lib.rs` A 把 `SimChronicle` 加入 `pub use session::{…}` 与 main `pub use chronicle::{… SimChronicle …}` 重复 → E0252；④ `WHEEL_KIND_AUTO_SAVE` 同时由 `host`（A）与 `bootstrap`（main）重导出 → E0252；⑤ main `tests/bootstrap.rs:860` `assert_eq!(sim.system_count(), 5)` 在注册 weather 后失败（实测 `left: 6, right: 5`）；⑥ 语义重复：A `session::chronicle::SimChronicle = StoryState` 用占位渲染（`事件 #N（模板 M）`），main V0-17 `wb_sim::chronicle::SimChronicle` 已有模板表/ingest/`ChronicleView`；`GameSession::chronicle()` 应返回 V0-17 `SimChronicle`（或 `SimSession` 持 `SimChronicle` 并 ingest StoryState），不应另起别名。
  - **最小补丁实测**（临时 worktree `_review-sre2-merge-a`，基于 `b26aa54`）：并集文档、去重 `SimChronicle`/`WHEEL_KIND_AUTO_SAVE` 重导出、`from_bootstrapped` 补 4 字段 + 注册 `WeatherSystem`、测试 5→6 后：`cargo check --workspace --all-targets --locked` **exit 0**；`session_root` **34/34**；`bootstrap` **24/24**。工作量为小到中等（约 0.5 人日），但必须做。
- **A-P1-R3（新）**：`SessionSaveSource for SimSession`（`ports.rs`）`meta()` 返回 `format_major: 0, format_minor: 0`，`write_sections` 只写段 16（`save_bytes`），未覆写 `terrain()`（默认 `None`）。`wb_api::save::SessionSaveSource` 契约明确「若 `write_sections` 未写段 18 且 `terrain()` 为 None，`SaveCodec::encode` 返回错误」；V0-03 分支（`feat/v0-03-save-roundtrip @ 6983499`）`WbsvCodec::encode_detailed` 实际要求 `meta.format_major == FORMAT_MAJOR (1)` 且 `provided.remove(&SEC_TERRAIN)` 否则 `Input("missing required section 18 (terrain)")` → A 的 source 与 V0-03 codec 不兼容。另：base/main `wb_save` 尚无 `SaveCodec`/`WbsvCodec` 实现，`wb_headless::sim_save` 未改用 `save_source()`；新端口未被 `wb_save` 消费（报告称"`terrain()` 由 `wb_save` codec 经 `WorldMap` 编码"与 trait 现状不符）。修复：实现 `terrain()` 返回 `TerrainPlane`（hot 行主序）或写段 18，`format_major` 取 WBSV 真实版本；或与 V0-03 对齐 codec 回退 `terrain()`。

**P2（8）**
1. `crates/wb_sim/src/session/view_source.rs` 新增 `#[allow(clippy::too_many_arguments)]` 无 `reason`（与 B/main 的"所有 allow 带 reason"规则冲突；合并后需补）。
2. `session_events` 无界增长：固有 `SimSession::step()/step_one()` 只追加不 drain；`RealDriver` 调固有 `step_one()`，长跑（10 万 tick）会累积 `Chronicle`/`Notice`/`PowerUsed` 事件（建议上限或 RealDriver 改调 trait 并 drain）。
3. 固有 `SimSession::submit() -> Result<(), SimError>` / `step_one() -> StepOutcome` 遮蔽 trait `GameSession::submit() -> Receipt` / `step_one() -> TickReport`；具体类型调用易误用（报告 §12.6 已登记；建议改名或统一）。
4. `WeatherSystem` 自带独立 `BudgetGuard(config.budget_units)`，其消耗不计入 `StepOutcome.budget_used/budget_max`（仅 `deferred` 经 `ai_deferred` 汇总）；与主预算口径不统一（可接受，需文档化）。
5. `WHEEL_KIND_AUTO_SAVE` 在 A `host.rs:73` 与 main `bootstrap.rs:100` 重复定义（同值 `0x00A5`）；合并后保留一处并从另一处 re-export。
6. 测试弱点：`session_save_source_and_restore_via_loaded_session` 在 tick 12 比较 `restored.world_hash()`/`state_hash()`——二者均为 cadence 缓存（tick 0/50 值），未验证恢复后真实状态；应比 `compute_world_hash()` 或跑若干 tick 后比 `snapshot_state_hash()`。
7. `ViewSource`/`SimView` 无天气专用投影；天气对 `tile().moist`/`flags` 的可见性无测试断言（仅神力 moist 测试）；`FrameDelta` 天气脏块间接覆盖。
8. 其他登记项：`sim_save` `highwater` 仍全零；`hook_intents` 不入存档；`restore_from_bytes` 对 `sim.epoch` 赋值两次（`host.rs:1025,1073`）；`host.rs` 仍 >800 行；`SimSystem` 15 方法；`SimSession::step_one` 对 `Preparing/Ended` 返回默认 `TickReport`（A 不产生这两个 phase）。

### 1.4 A 报告一致性

- P1 声明「闭 6 / 2 项待」：实际 **5 项闭合（其中 P1-1、P1-3 各有新缺陷）+ 2 项部分（P1-2、P1-4）**；P1-4 因 main 已合 V0-05 变为合并编译阻断。
- P2 声明「10/14 修」：实为 **9 全修 + 2 部分（P2-10 缺 hook_intents/highwater/stats；P2-12 host.rs 仍超长）+ 3 登记（P2-3 由 v0-05 覆盖、P2-5、P2-6）**；P2-10 计全修略乐观。
- 测试 +18、`session_root` 21→34、`sim_driver` 6→8 与实测一致 ✓；§12.5 对 V0-05 衔接的字段/系统清单与实际合并错误一致（作者已预见，但未实际集成）✓；§12.3 金值变化说明正确（无硬编码金值需重录）✓。

---

## 2. 分支 B `fix/patrol-e-r2 @ 1f7891b`

### 2.1 分支门禁实测（detached `_review-sre2-b`）

| 检查 | 结果 | 耗时 | 备注 |
|---|---|---:|---|
| `cargo fmt --all -- --check` | **exit 0** | 10 s | — |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** | 8 s | 0 warning |
| `cargo test --workspace --locked --no-fail-fast` | **exit 0** | 96 s | **1725 passed / 0 failed / 12 ignored**（58 result 行）✓ 与报告一致 |
| `cargo test -p wb_headless --test full_stack --locked -- --ignored` | **exit 0** | 3 s | 2 passed ✓ |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | **exit 0** | 17 s | 0 warning ✓（base 范围 65 条全修属实） |
| `bash scripts/check_deps_gate.sh` | **exit 0** | 2 s | 13 active；normal 白名单 19 包（base 口径） |
| `bash scripts/check_unsafe_scan.sh` | **exit 0** | 0 s | — |
| `node scripts/verify.mjs --only deps --json` | **PASS** | 2 s | verify.config ↔ check_deps_gate.sh 直接依赖一致（13 crate）；unsafe 303 `.rs` 0 命中 |
| `node scripts/verify.mjs --only docs --json` | **PASS** | — | — |
| `node scripts/verify.mjs --only perf-regress --json` | **PASS_WITH_SKIP exit 0** | — | SKIP 原因：harness 未合 main ✓ |
| `node scripts/verify.mjs --fast --json` | **PASS_WITH_SKIP exit 0** | 104 s | PASS 4（fmt/clippy/test 含 heavy/deps）/ FAIL 0 / SKIP 3（validate-content/replay/scenario）✓；test 阶段两步：`cargo test --workspace --locked` + `cargo test -p wb_headless --test full_stack --locked -- --ignored` ✓ |
| docs 仓 `verify_all.mjs --fast --no-write --json`（`GAME_REPO=B worktree`） | **gate PASS** | — | 37 total / PASS 26 / FAIL 0 / WARN 1（arch.layering P0=0 WARN=72）/ SKIP 10；**arch.gate_config PASS diffs=0** ✓ |
| docs 仓 `check_layering.mjs --json`（`GAME_REPO=B worktree`） | **P0=0 / WARN=72** | — | unwrap=2 expect=19 panic=2 unreachable=5 allow=42 todo=70 dupTypes=37 oversized=91 tests=1382 ✓ 与报告一致 |

### 2.2 B P1/P2 逐条核实

**P1×6**
| 旧编号 | 报告状态 | 审校核实 | 结论 |
|---|---|---|---|
| P1-R2-1 D44 三套门禁 | 已修 | `check_deps_gate.sh` `A["wb_app"]` 12 项 + `F["wb_headless"]` 禁 `wb_app`；`verify.config.json` `directDeps.wb_app` 12 项 + `forbiddenEdges.wb_app="^(wgpu\|winit\|kira\|wb_script)\b"` + `forbiddenEdges.wb_headless` 禁 `wb_app`；`check_layering.mjs` `ALLOWED_INTERNAL.wb_app` 12 项 + `FORBIDDEN_TRANSITIVE.wb_app` 允许 `wb_headless`、仍禁 `wb_script/wgpu/winit/kira`；`verify_all arch.gate_config` PASS diffs=0；`verify.mjs` deps 校验 config↔sh 一致 | **已修（分支范围）** ✓；最新 main（i5 合并）也已把 `check_deps_gate.sh` 同步 D44（顺序/注释不同 → 合并 1 处机械冲突，取 main 即可，且须保留 main 的 `--no-default-features`） |
| P1-R2-2 i0 verify 重写/吞 heavy/超时/双 GATE-02/perf 探测 | 已修复（分支内） | `runTestStage` 两步 + 二次守卫；`runStep` 超时杀进程树（win `taskkill /T /F`；POSIX 进程组）+ 8 s 强制结算 FAIL；`ensureHeadlessProbe`/`headlessArgs` 加 `--bin wb_headless`；`findPerfRegressHarness` 识别 `crates/wb_headless/tests/perf_regression.rs`+`docs/benchmarks/thresholds.json`；deps 阶段 config↔sh 一致性；`--strict-skip`；`result: PASS_WITH_SKIP`；ci.yml 保留 main 全部 job | **已修（base `b0eeaf6` 范围）** ✓；**但对最新 main 不完整**：所有 workspace cargo 命令缺 `--no-default-features`（见 B-P1-R1） |
| P1-R2-3 perf harness 进 CI | 部分 | ci.yml `perf-regression` job（schedule/dispatch、`continue-on-error`、文件存在才跑、artifact 上传）+ verify.mjs 阶段已识别；harness 本体仍不在 main（`feat/i6-perf-regress @ 036b4bd` 未合） | **部分**（hook 就绪，harness 待合） |
| P1-R2-4 确定性/CLI/跨平台余项 | 仍开 | 真实内核 1T vs 8T、`replay/validate-content/gen/longrun/fault`、`bench`/`version` ToyDriver、CI 仅 ubuntu 均未做；已写入 TESTING §7.1 与 ci.yml 注释 | **仍开（已登记）** |
| P1-R2-5 cargo doc 红 | 已修 | 分支 `doc exit 0`（65 条 100% 修复属实：wb_core 1 / wb_world 39+ / wb_render 7 / wb_data 2 / wb_sim 5 / wb_narrative 1 / wb_headless 1） | **已修（base 范围）**；合并最新 main 仍有 3 条 main 新增错误（B-P1-R2） |
| P1-R2-6 合并 runbook 门禁矩阵 | 已修（文档） | `synthesis/ops/game_merge_runbook.md` §5.1 G1–G10 硬阻断矩阵（fmt/clippy/test/heavy/deps/unsafe/verify-config/rustdoc/G9 合并后 `cargo check --all-targets`/G10 docs verify_all）、§5.2 可选观察、§5.3 强制顺序、§9 报告字段、§10 禁止跳过；docs 仓提交 `f03cbf3`（未 push） | **已修** ✓（合并报告模板已含门禁矩阵与 CI 状态字段；实际执行仍需 merge runner 遵守） |

→ **实际：4 闭 + 1 部分 + 1 开**（任务口径「修 5 / 部分 1」偏高）。

**P2×10**：全修 2（P2-R2-1 allow reason：`crates/**` 实测 49 处 `#[allow]` 全带 reason、0 缺失；P2-R2-6 TESTING v1.3 ✓）；部分 3（P2-R2-2 `check_layering` 排除 `*_tests.rs` → unwrap 10→2 / expect 80→19 实测 ✓，同名类型 37 仍在；P2-R2-5 `wb_data/tests/common` 收敛 4 份 ✓、`wb_headless` tmp_dir 未动；P2-R2-8 新增 docs 阻断 job + perf 可选 job + verify deps 步 ✓，ubuntu-only/nextest 观察/无 deny/bevy job 仍缺）；未动 5（P2-R2-3 命名前缀、P2-R2-4 TODO 70、P2-R2-7 verify_v0 staged、P2-R2-9 bench/version ToyDriver、P2-R2-10 台账）。报告称「修 4 + 部分 2」偏乐观；表格本身准确。

### 2.3 B 新发现

**P1（3）**
- **B-P1-R1（最新 main 集成阻断，实测）**：main `dbcdf0e` `wb_app` `default = ["bevy_view"]`（`crates/wb_app/Cargo.toml:48`）。B `scripts/verify.mjs:523` `cargo metadata --format-version 1 --locked --filter-platform <host>` 与 `cargo tree --locked` 回退均无 `--no-default-features`；在 `dbcdf0e + B` 临时合并树实测 `node scripts/verify.mjs --only deps --json` → **FAIL，266 项 GATE-02 违规**（bevy*/wgpu*/winit*/matchers/… 进入 normal 闭包；`normal 280 包`），B 的 ci.yml 又在 `deps` job 加了 `node scripts/verify.mjs --only deps --json` → 合并后 CI deps job 红。另：verify.mjs 的 clippy/test/docs 命令与 ci.yml 新增 `docs` job（`cargo doc --workspace --no-deps --locked`）均无 `--no-default-features` → 会编译 Bevy（main ci.yml 已切 `--no-default-features`，见 `dbcdf0e` ci.yml）。修复：verify.mjs 的 metadata/tree/clippy/test/docs（以及 release bench? wb_headless 不依赖 wb_app，可不动）统一加 `--no-default-features`；ci.yml docs job 加 `--no-default-features`；保留 main `check_deps_gate.sh` 的 `--no-default-features`。
- **B-P1-R2（合并后 docs job 红，实测）**：`dbcdf0e`（及 `b26aa54`）`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` 失败 3 条（均 main V0-05/V0-17 文件，B 未触碰）：`wb_sim/src/chronicle/templates.rs:14` `[`render_template_text`]` 私有项；`wb_sim/src/session/bootstrap.rs:696` `[`SITE_FALLBACK_TOP_K`]` 私有项；`wb_sim/src/session/mod.rs:34` `[`bootstrap`]` 函数/模块歧义。B 的 `docs` job 为阻断 job → 合入后 CI 红。临时 worktree 补 3 行（改 code span / `mod@bootstrap`）后 `cargo doc --workspace --no-deps --locked` **exit 0**。建议合并时随带 3 行修复（或紧随补丁）并复跑。
- **B-P1-R3（需求偏差 + 报告矛盾）**：B 的 ci.yml **不是 10 阶段**：= main 6 job + `docs` + `perf-regression` = 8 job。`merge-fix-patrol-e-ci-2026-12-17.md` §6 明确「主进程已指示：以本分支 rust-cache/nightly-ignored/concurrency + 新 scripts 与 i0 的 10 阶段 ci.yml 并集保留」；B 报告 §3.7 选择「未采用 i0 的 10-stage 重写」。i0 10 阶段中 stage-03 content-gate / 04 determinism-quick / 06 gen-golden 因缺子命令本会 SKIP（无实际损失），但 stage-05 bench-smoke（release bench 冒烟）、stage-07 screenshots（手动）、stage-09 nightly ubuntu+windows `--full --release` 矩阵、stage-10 weekly release `--full --release` 未保留。同时 `docs/I0_VERIFY_ENTRY_REPORT.md` 正文 §6–§8 仍写 10 阶段 job 与「44 个 rustdoc 错误」，与附录/实际 ci.yml 矛盾（P2 文档）。建议：主进程裁决——要么接受 8 job 并修 I0 报告、登记缺失阶段；要么补 stage-05/09/10 等价 job（可复用 verify.mjs `--full`）。

**P2（6）**
1. `scripts/verify.config.json` `normalThirdParty` 未随 main M-14 同步：仍 19 项（含已移除的 `blake3/cc/constant_time_eq/cpufeatures/find-msvc-tools/rustversion/shlex` 7 项）；实际 main 12 项（`check_deps_gate.sh` 已更新）。合并树实测 verify.mjs deps PASS 但日志「normal 第三方白名单 19 项」；且 verify.mjs 只对比 `directDeps↔check_deps_gate.sh`，不对比第三方白名单 → 漂移未被发现。
2. ci.yml `perf-regression` artifact `path` 写 `${CARGO_TARGET_DIR}/perf_regress.json`——`actions/upload-artifact` 的 `path` 不做 env 展开；仅 `target/perf_regress.json` 有效（`if-no-files-found: ignore` 不失败，但可能无产物）。
3. allow 计数：`crates/**` 实测 49 处 `#[allow]`（全部带 reason），报告写 48；`check_layering` 计 `allow_attr=42`（口径不同）。建议统一计数口径。
4. P1/P2 汇总口径偏乐观（见 §2.2）：P1 4 闭/1 部分/1 开；P2 2 全修/3 部分/5 未动（报告表格正确）。
5. 与 main 合并冲突（`dbcdf0e` 实测 16 文件）：15 处均为 `#[allow(..., reason=...)]` 文案差异（取 main 的更具体理由即可；其中 `wb_render/src/audio/mod.rs`、`wb_sim/src/poli/mod.rs` main 已删 allow，取 B 会重新引入不必要 allow；`wb_headless/src/gen_progress.rs` main 已重构 `ReportInputs`，取 main；`wb_api/src/sim.rs` 取 main）；第 16 处 `scripts/check_deps_gate.sh` 为 D44 白名单顺序/注释差异（取 main，保留 `--no-default-features` + D44）。ci.yml 自动合并保留 main 的 `--no-default-features` 与 B 的 verify/docs/perf。
6. 已知开放项：`--fast` 默认 SKIP 仍 exit 0（`PASS_WITH_SKIP`；`--strict-skip` 需显式开启，HB-059 未默认化）；P1-R2-4 全部余项；P2-R2-3/4/7/9/10；`wb_headless` tmp_dir 未收敛；`verify_v0.mjs` 仍 staged。

### 2.4 B 合并树实测（临时 worktree，已清理）

| 合并基线 | 冲突 | 结果 |
|---|---|---|
| `b26aa54 + B`（15 冲突取 main，重放 B 被冲掉的 2 处 doc 链接修复） | 15 文件 allow 文案（机械） | `fmt` 0；`clippy` 0；`test` **1795 passed / 0 failed / 14 ignored**（60 行）；`heavy` 2 passed；`verify.mjs --only deps` PASS（19 项旧白名单）；`check_deps_gate.sh` 0；`unsafe` 0；`doc` **exit 101**（仅 main V0-05/V0-17 的 3 条；补 3 行后 `doc exit 0`） |
| `dbcdf0e + B`（16 冲突，取 main） | + `scripts/check_deps_gate.sh`（D44 顺序/注释） | `check_deps_gate.sh` **exit 0**；`check_unsafe_scan.sh` **exit 0**；`verify.mjs --only deps` **FAIL 266 违规**（bevy 默认 feature，B-P1-R1）；ci.yml 自动合并保留 `--no-default-features` + docs/perf/verify 步；docs job 仍缺 `--no-default-features` 且 3 条 rustdoc 红 |
| `959afe4 + B`（首次） | 15 冲突 | main 自身 `wb_sim` E0252（`HazardKind/WeatherKind` 重复 re-export）→ 编译红；`b26aa54` 已修；非 B 问题 |

---

## 3. 合并建议与后续

1. **B `fix/patrol-e-r2`**：优先合入（分支本身绿，冲突机械）。合入前/随带：
   - `scripts/verify.mjs`：`cargo metadata`/`cargo tree`/`clippy`/`test`/`doc` 加 `--no-default-features`（至少 workspace 级）；`verify.config.json` `normalThirdParty` 同步 main M-14 的 12 项；`ci.yml` `docs` job 加 `--no-default-features`；
   - 3 处 main rustdoc 修复（`templates.rs:14`、`bootstrap.rs:696`、`session/mod.rs:34`）随合并补丁提交；
   - 主进程裁决 ci 10 阶段取舍；无论取舍，修 `docs/I0_VERIFY_ENTRY_REPORT.md` 正文与计数（48/49、44→0、10-stage）。
2. **A `fix/simroot-p1-fix`**：**不合现状**；在最新 main 上 rebase/重建分支（或新建 `fix/simroot-p1-integrate`）：
   - 修 A-P1-R1（replay 用 `restore_pending` + 测试）；
   - 修 A-P1-R3（`SessionSaveSource::terrain()`/段 18 + `format_major=1`，或与 V0-03 对齐）；
   - 与 V0-05 集成：`from_bootstrapped` 补 4 字段 + 注册 `WeatherSystem` + 更新 `tests/bootstrap.rs` 5→6；
   - 与 V0-17 统一：删 `session::chronicle::SimChronicle` 别名或改为 `pub use crate::chronicle::SimChronicle`，`GameSession::chronicle()` 返回 V0-17 `SimChronicle`（`SimSession` 持/ingest StoryState），删 `WHEEL_KIND_AUTO_SAVE` 重复定义与重导出；
   - `view_source.rs` 新 allow 补 reason；`session_events` 增长上限/RealDriver drain；补 ViewSource-weather 测试与 `compute_world_hash` 存档恢复测试。
3. **先合 B 再 rebase A** 的顺序最省事（B 的 rustdoc 修复让 A 的 doc 门禁可验证；B 不触及 `wb_sim/src/session` 新模块）。
4. 两分支均需遵守新 runbook §5.1 G1–G10（含 G8 rustdoc 在合并树实测、G9 合并后 `cargo check --all-targets`）。

---

## 4. 证据、局限与清理

- **A 日志**：`E:/rust/review-sre2/a-{summary,fmt,clippy,test,heavy,doc}.log`；复现临时测试 `crates/wb_sim/tests/review_repro.rs`（仅 detached `_review-sre2-a`，已删）→ `restore failed: Some(Decode("restored simulation state hash does not match saved hash"))`。
- **B 日志**：`b-{summary,fmt,clippy,test,heavy,doc,deps,unsafe,verify-deps,verify-fast,verify-docs}.log`、`b-verify_all.json`、`b-layering.json`。
- **合并树日志**：`mb-{summary,fmt,clippy,test,heavy,doc,doc2,doc3,doc4,verify-deps,deps,unsafe}.log`、`ma-{summary,check,check2,test,check-ws}.log`、`mb2-verify-deps.log`、`merge-*-git.log`。
- **临时 worktree**：`_review-sre2-{a,b,merge-a,merge-b,merge-b2}` 已 `git worktree remove --force` 清理；`E:\rust\target-review-sre2` 保留缓存（可删）；未触碰 `game/` 主工作区与 `repos/`。
- **局限**：① main 在审校期间推进 4 次（`5d1bc45→dbcdf0e`），合并/测试主基线为 `b26aa54`，`dbcdf0e` 复核了冲突面与 verify deps 失败、未重跑全量测试（其新增 i5-first-screen 不改 `wb_sim` 逻辑）；② 共享 `CARGO_TARGET_DIR` 跨 worktree 曾出现 path 包缓存串用（已用 `cargo clean -p` 复核，关键结论均以清理后结果为准）；③ `verify_v0.mjs`、`feat/i6-perf-regress` 仅静态清点；④ 未联网核对 GitHub Actions 在线 run。

---

## 5. 修复复验（`fix/patrol-e-r2` r2，2026-12-18；task `patrol-e-r2-fix`）

- 分支：`fix/patrol-e-r2` worktree `game-worktrees/fix-patrol-e-r2`；`git merge main`（main 在 r2 期间推进至 `4cf6d20` = V0-04 content bundle + V0-03 session save roundtrip）→ merge commit `87cb3f3`（16 冲突全取 main：15 个 allow reason/`ReportInputs`/`wb_api/sim.rs` 等 + `check_deps_gate.sh` 保留 `--no-default-features` + D44；另重放合并时被 main 覆盖的 2 条 doc 修复）→ 修复 commit **`9bb4dd6`**（10 文件）。未 push / 未 merge 到 main。`CARGO_TARGET_DIR=E:\rust\target-e2`。
- **B-P1-R1 已修并复验**：`verify.mjs` 的 `cargo metadata` / `cargo tree` 回退 / `clippy` / `test`（第一步）/ `docs` 统一 `--no-default-features`；`ci.yml` `docs` job 同步；合并树 `bash scripts/check_deps_gate.sh` exit 0、`node scripts/verify.mjs --only deps --json` **PASS**（normal/all 均 23 包；normal 第三方白名单 12 项；13 crate 直接依赖 + 第三方表均与 `check_deps_gate.sh` 一致；unsafe 344 `.rs` 0 命中；原 266 违规归零）。
- **B-P1-R2 已修并复验**：3 条 main 新增 rustdoc 断链（`wb_sim/src/chronicle/templates.rs` `render_template_text`、`wb_sim/src/session/bootstrap.rs` `SITE_FALLBACK_TOP_K`、`wb_sim/src/session/mod.rs` `bootstrap()`）已改为合法 code span / 消歧；同时恢复合并取 main 时被覆盖的 2 条本分支 doc 修复（`wb_render/src/audio/mod.rs` `events_gen`、`wb_sim/src/wx/weather.rs` `NATURAL_SPAWN_TABLE`）。`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked` **exit 0 / 0 warning**；默认 feature（bevy_view）同命令亦 **exit 0**；`verify.mjs --only docs` **PASS**。
- **B-P1-R3 已裁决并实施**：按主进程指示（`merge-fix-patrol-e-ci-2026-12-17.md` §6「并集保留 i0 的 10 阶段 ci.yml」）恢复 `stage-01…stage-10`（fmt/clippy；test（verify `test` 阶段含 heavy `full_stack --ignored`）；validate-content；replay；bench-smoke；gen-golden；手动 screenshots；static gates = `check_deps_gate.sh` + `check_unsafe_scan.sh` + `verify --only deps`；夜间 ubuntu+windows `--full --release` 通报；周/发布前 `--full --release` 阻断），并保留 main 的 `nightly-ignored` / `nextest-optional` 与本分支的 `docs`（阻断）/ `perf-regression`（观察）→ 共 14 job，PyYAML 解析通过；`docs/I0_VERIFY_ENTRY_REPORT.md` 正文已同步（10 阶段、44/65+3→0、12 项白名单、附 2 复修记录）。
- **P2（6/6 全处理）**：① `verify.config.json normalThirdParty` 同步 main M-14 的 12 项，verify deps 阶段新增 `normalThirdParty/devThirdParty` ↔ `check_deps_gate.sh` 一致性比对；② `ci.yml` perf artifact path 改为 `target/perf_regress.json`（去掉不展开的 `${CARGO_TARGET_DIR}`）；③ allow 计数修正为 49（`crates/**` 全带 reason；`check_layering` 42 为另一口径）；④ I0 报告附 2 修正 P1/P2 汇总口径；⑤ 16 处合并冲突全按 main 解决（含 `check_deps_gate.sh` 取 main）；⑥ 开放项（`--fast` 默认 SKIP、P1-R2-4、`verify_v0.mjs` staged、`wb_headless` tmp_dir、`--strict-skip`）在 I0 报告附 2 与 TESTING v1.4 登记。
- **合并回归额外修复**：merge main 后 `wb_headless` crate 新增第二二进制 `wb_scenario_check`，`verify.mjs` 的 `bench` 阶段 `cargo run --release -p wb_headless` 缺 `--bin wb_headless` → `could not determine which binary to run`（exit 101，CI stage-05 会红）。已补 `--bin wb_headless`；`node scripts/verify.mjs --only bench --json` 由 FAIL 转 **PASS**（47.8s，含 release 编译）。
- **门禁实测（合并树 `9bb4dd6`）**：
  - `cargo fmt --all -- --check` **exit 0**；
  - `cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings` **exit 0**（0 warning）；默认 feature（bevy_view）clippy 亦 **exit 0**；
  - `cargo test --workspace --no-default-features --locked --no-fail-fast` **1920 passed / 0 failed / 14 ignored**（64 suites）；默认 feature `cargo test --workspace --locked --no-fail-fast` **1920 passed / 0 failed / 15 ignored**（多 1 个 bevy 截图 ignored）；
  - heavy `cargo test -p wb_headless --test full_stack --locked -- --ignored` **2 passed**（t15/t16）；
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked` **exit 0**；默认 feature 同命令 **exit 0**；
  - `bash scripts/check_deps_gate.sh` exit 0；`node scripts/verify.mjs --only deps` PASS、`--only docs` PASS、`--only perf-regress` SKIP（exit 0）、`--only bench` PASS；
  - `node scripts/verify.mjs --fast --json` **PASS_WITH_SKIP exit 0**（fmt/clippy/test（含 heavy 两步）/deps PASS；validate-content/replay/scenario SKIP）。
- **复验结论**：B 分支 **P0=0 / P1=0（3 项全部关闭）/ P2=6 全处理**，分支+合并树全绿，**可合并 main**（基线 `4cf6d20`；main 若再前进须按 runbook §5.1 G1–G10 复跑）。

### 5.1 复验补充（第二次 merge main `3474e3c` → `cbcc580`；最终 commit `7b1268b`）

- 复验期间 main 连续推进：`4cf6d20`（首次 merge `87cb3f3`）→ **`3474e3c`**（合并 v0-16/16b `scripts/verify_v0*`+`verify_v0.README`、content lang pack、V0-18 `soak.mjs`+`wb_headless longrun`、V0-06 fauna）→ 第二次 `git merge main` = **`cbcc580`**，再补 2 条 V0-06 rustdoc 修复 + I0 报告 = **`7b1268b`**（最终 HEAD）。
- `scripts/` 并集：`verify_v0*` / `soak.mjs` 取 main 最新；`scripts/verify.mjs` 保留本分支全部修复（heavy 两步/超时杀进程/`--strict-skip`/perf harness 探测/`--no-default-features`/D44+第三方白名单一致性/`--bin wb_headless`/PASS_WITH_SKIP）并合入 main 更新的 `stageLongrun`（对齐 V0-18 真实 CLI：`--seed --size --ticks --driver auto --out`，512² 135/136/3271×20,000 + 32,000）；`verify.config.json` 取本分支（D44 `wb_app` 允许表 + 12 项第三方与 `check_deps_gate.sh` 一致）；`ci.yml` 无冲突（保持 10 阶段 + 4 辅助 job 并集，main 的新合入未改 ci.yml）。
- **新增 V0-06 rustdoc 修复**：`crates/wb_sim/src/fauna/species.rs`（`super::EntityExtView::species` → `wb_api::EntityExtView::species`）、`fauna/view.rs`（`FaunaReason::as_u8` → `super::FaunaReason::as_u8`）；`cargo doc -D warnings` 再次 exit 0。
- **最终门禁（`7b1268b`，`E:\rust\target-e2`）**：fmt 0；clippy `--no-default-features` 0、默认 feature（bevy）0；test `--no-default-features --locked` **2006 passed / 0 failed / 15 ignored**（67 suites），默认 feature **2006 / 0 / 16**；heavy `full_stack --ignored` **2 passed**；`cargo doc -D warnings`（no-default-features 与默认）均 **exit 0**；`check_deps_gate.sh` 0；`verify.mjs --only deps` PASS、`--only bench` PASS（47.8s）、`--only docs`/`--only perf-regress` 同前；`verify.mjs --fast` **PASS_WITH_SKIP exit 0**。
- 备注：最终验证完成后 main 又推进到 `7241d83`（i6-real-assets + powers handlers 等）——超出本轮 merge 基线 `3474e3c`；主进程合并时应以当时 main 复跑 runbook §5.1 G1–G10（尤其 rustdoc 与 `--no-default-features` deps）。

---

## 6. 修复复验（`fix/simroot-p1-fix` r2，2026-12-18；task `simroot-p1-fix-r2`）

- 分支：`fix/simroot-p1-fix` worktree `game-worktrees/simroot-p1-fix`；`git merge main` 分三次合入最新 main：`4cf6d20`（V0-03/V0-04/V0-05/V0-16/V0-17）→ `3474e3c`（V0-06/V0-16b/V0-18）→ **`f90f873`**（`wb_sim::powers`/`wb_world` 生态/真实像素素材）。冲突：首合 2 处（`session/host.rs` 尾部 `_assert_sim_driver_bound` 取 main 带 reason 断言 + 补 `use wb_api::sim::SimDriver`；`session/mod.rs` 文档并集）；二合无冲突；三合 1 处（`wb_sim/tests/session_root.rs` import 行取并集，main 删 `Resolution` 导入）+ 适配 main `PowerEffects` 由单元结构改字段结构（`ports.rs` 用 `PowerEffects::default()`）。最终 commit **`4eeaf00`**（merge commit，父 `9b45090` + `f90f873`；`9b45090` 为上一轮合并提交）。未 push / 未 merge 到 main。`CARGO_TARGET_DIR=E:\rust\target-simroot`。
- **A-P1-R1（replay 乱序 seq 恢复）已修并复验**：`SimSession::restore_from_bytes` 重放改用 `commands.restore_pending(cmd)`（绕过 `applied_through` 水位去重，由阶段 1 `drain_due_into` 正常消费并推进水位），并同步 `next_auto_seq`。回归测试 `session_root::replay_restores_out_of_order_seq_with_future_commit_tick`（seq=1 commit_tick=5 + seq=2 commit_tick=0 → 7 tick 后存档 `applied_through==2` → 恢复成功、`snapshot_state_hash`/`compute_world_hash` 一致、续跑 5 tick 逐 tick `StepOutcome` 一致）通过；原审校复现场景不再 `Decode("restored simulation state hash does not match saved hash")`。
- **A-P1-R2（合 main E0063 / `SimChronicle` 重复）已修并复验**：
  - `from_bootstrapped` 补 `terrain_snap`/`session_config`/`phase`/`session_events`/`chronicle`，并注册 `WeatherSystem`（bootstrap 会话 6 系统）；`tests/bootstrap.rs` 断言 `system_count()==6`，`bootstrap` 24/24 通过（含 `bootstrapped_state_injects_into_sim_session`）。
  - 删除本分支 `session/chronicle.rs`（`SimChronicle = StoryState` 别名 + `impl ChronicleView for StoryState`）与 `SimSystem::as_chronicle`；`SimChronicle` 以 main V0-17 `wb_sim::chronicle::SimChronicle` 为唯一实现（`session::SimChronicle` 仅重导出，`wb_sim` 根级只从 `chronicle` 导出一次）。`SimSession` 新增 `chronicle: SimChronicle` 字段：构造/`from_bootstrapped` 时 `chronicle_from_story`，每 tick 末尾 `step()` 调 `ingest_story`，`restore_from_bytes` 后重建，`GameSession::chronicle()` 返回 `&self.chronicle`。测试 `chronicle_view_is_v0_17_sim_chronicle` 通过（与 `chronicle_from_story(story_state)` 的 `recent/entries/person_timeline/story_cards` 一致 + 静态类型同一）。
  - `WHEEL_KIND_AUTO_SAVE` 单一真源 `bootstrap.rs`（`host.rs` 仅 `pub use` 重导出），消除 E0252；合并树 `cargo check --workspace --all-targets --locked` 通过。
- **A-P1-R3（`SessionSaveSource` 缺段 18）已修并复验**：`ports.rs` `meta()` 返回 `format_major=1/minor=0`（对齐 WBSV `FORMAT_MAJOR/MINOR`）；实现 `SessionSaveSource::terrain()` 返回 `TerrainPlane { width, height, hot, warm:[], elem:[] }`，`hot` 为 16 B/格全局行主序（字段布局与 `wb_api::save::TerrainPlane` 冻结契约逐字节一致）。新增 `wb_headless/tests/session_codec_roundtrip.rs`：以 main V0-03 `wb_save::session_io::WbsvCodec` 直接 `encode(&sim)` → `decode`（断言段 18 原文/`terrain` 平面/段 16 存在）→ `SimSessionDriver::restore_session` 恢复并续跑 5 tick 与连续运行一致——不再出现 `missing required section 18 (terrain)`。`session_root::save_source_terrain_plane_matches_world_view_bytes` 抽检 4 格 16 字节与 `WorldView::tile()` 全字段一致。
- **P2（8 项修 6 项；2 项登记）**：① `view_source.rs` `too_many_arguments` allow 补 `reason`；② `session_events` 设上限 `MAX_SESSION_EVENTS=1024`（`step()` 保留最新；测试 `session_events_buffer_is_bounded`）；③ 登记（固有 `submit`/`step_one` 遮蔽 trait，经 `apply_command`/`step` 与 `&mut dyn GameSession` 调用）；④ 登记（`WeatherSystem` 独立 `BudgetGuard`，文档化）；⑤ `WHEEL_KIND_AUTO_SAVE` 去重（见 P1-R2）；⑥ `session_save_source_and_restore_via_loaded_session` 改为恢复后双方推进到 tick 50 逐 tick 比较 `TickReport` 并比较现算 `state_hash`/`world_hash`；⑦ 新增 `WeatherSystem::weather_mut()` 与 `weather_changes_are_visible_through_sim_view`（手动降雨 + 覆盖全图降雨体 → `SimView::tile().moist/flags` 变化）；⑧ `restore_from_bytes` 重复 `epoch` 赋值已删（`sim_save` highwater / `hook_intents` / `host.rs` 行数登记）。
- **合并期额外修复（A-P2-4 回归）**：本分支首轮 `RealDriver::step` 每 tick 无条件 `hash_of(sim)`（全图 BLAKE3），合入 main V0-18 后 `wb_headless --test longrun` 2 项阈值测试失败（512² debug 步进 ~27–45 ms > 4 ms peak；`longrun` 仅结束时读 `state_hash()`）。改为惰性缓存（`cached_hash: Cell<Option<u64>>`，`step()`/`session_mut()` 失效，`state_hash()` 首次读取现算并缓存）；`longrun` 8/8 通过，`state_hash_is_cached_and_matches_snapshot` 通过。
- **门禁实测（最终合并树 `4eeaf00`，`main @ f90f873`）**：
  - `cargo fmt --all -- --check` **exit 0**；
  - `cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings` **exit 0**；默认 feature（`bevy_view`）`cargo clippy --workspace --all-targets --locked -- -D warnings` **exit 0**；
  - `cargo test --workspace --no-default-features --locked --no-fail-fast` **exit 0：2132 passed / 0 failed / 15 ignored**（71 suites）；默认 feature `cargo test --workspace --locked --no-fail-fast` **exit 0：2132 passed / 0 failed / 16 ignored**（71 suites）；
  - heavy `cargo test -p wb_headless --test full_stack --locked --no-default-features -- --ignored` **2 passed**；
  - 新增/改写测试：`session_root` 34→39（+5）、`wb_headless/tests/session_codec_roundtrip.rs` +1、`bootstrap.rs` 1 处断言 5→6。
- **复验结论**：A 分支 **P0=0 / P1=0（R1/R2/R3 全部关闭）/ P2 修 6 + 登记 2 + 合并期额外修复 1（RealDriver 惰性哈希）**，合并树全绿，**可合并 main**（基线 `f90f873`；main 若再前进须按 runbook §5.1 G1–G10 复跑，并注意 `PowerEffects`/`StepReport` 等 main 侧演进）。
