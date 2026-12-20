# V0-T6a `PowerRuntime` 借用化重构（`feat/v0-T6a-powerruntime-borrow`）独立审校报告（任务 `review-t6a`）

**被审对象**：`game` 仓分支 `feat/v0-T6a-powerruntime-borrow @ d6e7bc657275f2c1498ac8c0a75a3e6f2c9f48b4`（1 commit ahead of merge-base `f90f873`；main 审校时为 `f67303a`，50 commits ahead）。
**范围**：`git diff f90f873..d6e7bc6` = 16 文件 +1825 −252（`wb_sim/src/powers/{harness.rs(新 340), system.rs(新 115), runtime.rs(352±), mod.rs, registry.rs, tests.rs}`、`wb_sim/src/session/{host.rs, tick.rs, systems.rs, mod.rs}`、`wb_sim/src/lib.rs`、`wb_sim/tests/{powers_session.rs(新 677), session_root.rs, bootstrap.rs}`、`wb_headless/tests/powers_world_hash.rs`、`docs/V0_T6A_POWERRUNTIME_BORROW_REPORT.md`）。零新依赖、`wb_api` 零改动、`handlers.rs`/`state.rs`/`shape.rs` 零改动。
**审校方式**：只读；临时 detached worktree `E:/新worldbox项目调查/game-worktrees/review-t6a`（用后清理），独立 target `E:\rust\target-review-t6a`（用后删除）；`git merge-tree` 试合 main；对照 `synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` §3 W4/§4.2 T6 与 `synthesis/qa/impl-review-v0-08-slice-run-SUMMARY.md`、`impl-review-v0-T3-T4*.md`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass，作为 T6 收尾基线 / T5 集成输入）；不可按现状直接合并 main｜总评 7.4/10（分支自身 7.9 / 合并就绪 6.3）｜P0×0 / P1×6 / P2×13。**

- **做对了的核心**：`PowerRuntime` 已真正去所有权（字段仅剩 `power_state/registry/hazards/weather/entities/facts/receipts/history/control/tick/epoch/last_seq/active_seq/next_*_id/world_id/released_entities/last_preview/edit_errors/has_fire`，无 `WorldMap`/`EditState`/`StoryState`）；`SimSession` 与 `PowerSystem` 共用同一 `Arc<RwLock<WorldMap>>`、同一 `EditState`（`self.edit` 传入）、同一 `PowerRuntime`（`PowerSystem::runtime_mut()`），`SessionPowerHost::from_session` 克隆的是 `Arc` 不是地图；无 `unsafe`（`#![forbid(unsafe_code)]` 保持）；12 个示范 handler + 40 占位与重构前源码逐字一致，33 项既有 powers 单测以 `PowerHarness as PowerRuntime` 别名**零改动**全绿；`fmt --check` 与实跑 89 项测试全绿。
- **主要问题**：① `run_command_phase` 仍用 `drain_into`（未取 main 的 `drain_due_into`）且 `PowerRuntime::apply_command` 以 `commit_tick` 推进内部时钟 → 未来刻命令提前结算并使冷却/TTL/火蔓延时钟跳到会话 tick 之前（P1-2）；② 命令日志编码器只支持 `CommandKind::Power`，日志含 `Undo`/控制命令后 `save_bytes` 成功但 `restore_from_bytes` 必失败（P1-1）；③ `SessionPowerHost` 立即写世界但不进 `command_log` → 用它之后存档/读档哈希不符（P1-3）；④ 新 `PowerSystem` 路径只推 `FxEvent`，不推 `SessionEvent::{PowerUsed,PowerRefused}`（分支基线无 `session_events`，合并 main 时必须补，P1-4）；⑤ `has_fire` 快速跳过标志只由自身点火/harness `apply_edit` 置位，外部火源（wx Wildfire、真实段恢复）下火蔓延永久失效（P1-5）；⑥ 有 `PowerSystem` 时 `Pause/Step/Speed/SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net` 被静默 `Applied` 并写入**无人读取**的 `PowerRuntime.control/epoch`（P1-6，且违反 T6 卡「Pause/Step/Speed 在 submit 拒绝」）。

---

## 1. 独立复核实跑

环境：`PATH=/e/rust/cargo/bin`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-t6a`；worktree `E:/新worldbox项目调查/game-worktrees/review-t6a` @ `d6e7bc6`（detached，只读）。

| 项 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --check` | PASS（exit 0） |
| powers 单测 | `cargo test -p wb_sim --lib powers --locked` | **33 passed / 0 failed**（0.01s） |
| 会话神力集成 | `cargo test -p wb_sim --test powers_session --locked` | **9 passed / 0 failed**（0.56s） |
| 会话根回归 | `cargo test -p wb_sim --test session_root --locked` | **21 passed / 0 failed**（0.44s） |
| bootstrap 回归 | `cargo test -p wb_sim --test bootstrap --locked` | **24 passed / 0 failed**（2.29s） |
| headless 神力哈希 | `cargo test -p wb_headless --test powers_world_hash --locked` | **2 passed / 0 failed**（0.00s） |

未复跑：`cargo clippy --workspace --all-targets --locked -- -D warnings`、全 workspace `cargo test`（分支报告称 71 套件 2117 passed；审校按任务书仅做可选定向验证，记为「未独立复核」）。`git merge-tree --write-tree main d6e7bc6` 试合结果见 §6。

---

## 2. 借用化与所有权/生命周期审校

### 2.1 是否仍持有独立世界副本 —— 否
- `PowerRuntime` 字段（`runtime.rs:344-367`）：`map`/`edit`/`story`/`story_errors` 已删除；`new_for_session`（`runtime.rs:377-409`）只调用 `WorldMap::memory_estimate` 做尺寸校验（不分配世界），`PowerSystem::new`（`system.rs:40-49`）同样不建世界。
- `SimSession` 侧：`world: Arc<RwLock<WorldMap>>` 与 `edit: EditState` 为会话唯一副本（`host.rs:335-336`）；`PowerSystem` 内嵌 `PowerRuntime`（`system.rs:30-32`）由 `from_world_inner`（`host.rs:485-492`）与 `from_bootstrapped`（`host.rs:616-623`）注册；阶段 1 `run_command_phase` 用 `self.world`（`&mut WorldMap`，即写锁守护内的会话世界）与 `self.edit`（`&mut EditState`）调用 `ps.runtime_mut().apply_command(...)`（`tick.rs:261-274`）；`PowerSystem::step` 用 `ctx.world`/`ctx.edit`（`system.rs:82-84`）。**与 SimSession 共享同一 WorldMap / EditState / PowerRuntime（含 PowerState 冷却/充能/信仰）。**
- `StoryState`：`PowerRuntime` 不再持有；`SimSession` 侧仍由 `StorySystem` 持有（本分支未桥接 `PowerFact → StoryState`，见 §9）；仅测试夹具 `PowerHarness` 持 `Option<StoryState>` 并在每次调用后按游标镜像（`harness.rs:68-104`），与旧 `push_fact` 逐条同序（`t0_story_fact_events_mirror_power_facts` 通过）。
- `SessionPowerHost`（`host.rs:1462-1546`）：`Arc::clone(&session.world)` 共享同一 `RwLock<WorldMap>`，`edit`/`runtime`/`next_auto_seq` 为 `&'a mut` 借用自会话（`from_session` 1471-1490），释放后会话立即可见；不是副本。
- `PowerView<'a>` 借用外部 `&'a WorldMap`（`runtime.rs:212-217`、`532-540`），无分配。

### 2.2 生命周期/锁序/`unsafe`
- 无 `unsafe`；`powers/mod.rs:49` `#![forbid(unsafe_code)]` 保持。
- 锁序：`SimSession::preview/resolve/apply_power` 只取 `world.read()` 且不在持锁期间取 `pending_powers`（`host.rs:1320-1329, 1338-1346, 1418-1449`，`apply_power` 先 `drop(guard)` 再锁 `pending_powers`）；`SessionPowerHost` 各方法单次取读/写锁，内部不再取锁；`SimSession::step` 持 `world.write()` 调 `PowerSystem::step`/`PowerRuntime::apply_command`，不会重入 `with_world`。未发现死锁/自锁路径。
- `SessionPowerHost` 持 `&'a mut SimSession` 的分字段借用 + `Arc` 克隆，类型层面互斥；无别名可变引用。
- `PowerSystem::snapshot_entities`（`system.rs:90-106`）按 `id.raw()` 排序、过滤 `hp_q > 0`，并入 `SimSession::build_view` 的 `entities`（`host.rs:761-783`）。

### 2.3 构造期尺寸校验
`new_for_session` 通过 `WorldMap::memory_estimate` 复用 `chunk_counts` 校验（0 / 非 32 倍数 / 超 `MAX_WORLD_EDGE` 拒绝，测试 1 覆盖 33×64）。但运行时不再保存宽高，方法层不会校验传入 `world` 与构造尺寸一致（P2-11）。

---

## 3. 52 神力 handler 行为等价性

- **源码层**：`handlers.rs`、`state.rs`、`shape.rs`、`registry.rs` 的 `POWER_DEFS` 元数据、`wb_api/src/power.rs` 相对基线 `f90f873` **零改动**（`git diff --stat f90f873..d6e7bc6 -- crates/wb_sim/src/powers/handlers.rs ...` 为空）；`registry.rs` 仅把 `Arc<dyn PowerHandler>` 加 `+ Send + Sync`（`registry.rs:1503,1515,1533,1574`，handler trait 本身未改，全部 handler 为无状态单元结构）。
- **测试层**：`powers/tests.rs` 仅改导入别名（`PowerHarness as PowerRuntime`），**33 项断言未改**全绿；`wb_headless/tests/powers_world_hash.rs` 同样只改导入，2 项全绿（含 `Undo(8)` 后 `wb_save::world_hash` 逐字节恢复）。
- **运行时行为差异（均为有意/需知晓）**：
  1. **`spawn_person` 实体 `PermId` 改高区**：`POWER_ENTITY_PERM_BASE | next_entity_id`（`runtime.rs:55, 1278`，原为 `next_entity_id` 低区 1..）。避开 `LifeSystem` `PersonId`（低区）与 `fauna` `0x8000_…`、app 场景 `0x2000/0x3000/0x3100` 不冲突。副作用：实体 ID 值、`state_fingerprint`、`SimView` 实体 ID 与重构前**不同值**（确定性不变）。
  2. **`state_fingerprint` 布局改变**（`runtime.rs:1485-1561`）：去掉世界地形、新增 `active_seq`、`next_hazard_id`、`next_weather_id`、`next_entity_id`、`history.len()`；`PowerHarness::state_fingerprint` 改用 `state_fingerprint_with_world`（新种子 `"PWRWRLD1"`，`runtime.rs:1564-1587`，内含 `state_fingerprint()`）。因此**指纹数值与重构前不逐字节相同**，但同输入双实例仍逐字节一致（`powers_world_hash`、`t0_determinism_two_instances_order_independent`、测试 8 通过）。工作区无 powers 指纹金值断言。
  3. **`has_fire` 门控**（`runtime.rs:366, 413-415, 579-581, 594, 1236-1259`）：`spread_fire` 仅在 `has_fire == true` 时全图扫描。由 `execute_resolution` 中 `TerrainOp::SetFire { state: 1 }` 且 `terrain_changed > 0` 置位；无火时 8-tick 扫描降为 O(1)（性能改进）。但外部写入火态（见 P1-5）不会置位。
  4. **`preview_readonly`/`resolve_op` 的 `revision`/`tick` 注入**（`runtime.rs:715-779`）：`preview_readonly` 的 `revision` 由调用方传入（harness 传 `edit.revision()`，`SimSession` 传 `self.revision`，`SessionPowerHost::preview` 传 `edit.revision()`）。`execute_resolution` 的 `stale` 判定仍比较 `edit.revision()`（`runtime.rs:1206-1212`）——会话 `PowerHandler::preview(&self)` 不记录 `last_preview`，故会话路径 `stale` 恒 false（与 main 旧行为一致，但 `preview_op` 若被会话以 `self.revision` 调用会与 `edit.revision()` 域不一致，P2-1）。
  5. **会话 `PowerHandler::preview/resolve` 语义变化**（`host.rs:1317-1346`）：现在先过 `resolve_power_op`（`MAX_POWER_RADIUS=32`、`strength ≤ 1000`、越界），再委托 `PowerRuntime::preview_readonly/resolve_op`（含 `gate_check` 冷却/充能/信仰/占位 + `limit_check`）。`resolve` 因此可能返回 `OnCooldown`/`NoCharges`/`FaithTooLow`/`Placeholder`（`wb_api::PowerHandler::resolve` 文档写「冷却/充能/信仰/限额由运行时前后统一校验」，属契约细节偏差，P2-8）；`preview.affected_est` 改为 `Resolution::affected_est()`（handler 计划计数，如 `rain` = `terrain_ops.len()+1`，不再是旧 `cells.len()` 圆面积）——与回执 `affected` 更一致，但 UI 侧取值口径变了。
  6. **`PowerHost::apply_power`（`&self`）**（`host.rs:1415-1449`）：提交期即做 `resolve_power_op` + `preview_readonly` 全门禁，非法（含冷却/占位）立即 `Refused` 不入队；合法返回 `affected = pv.affected_est` 并暂存 `pending_powers`。与 `SimSession::apply_command`（只做 `resolve_power_op`，冷却/占位在阶段 1 才 `Refused`，`host.rs:923-952`）**门禁不一致**（P2-6）。

---

## 4. 性能审校

- **无世界 clone/额外大分配**：`PowerRuntime` 不再 `WorldMap::new`（原先每会话多一份全图内存，本重构直接消除）；`SessionPowerHost` 只 `Arc::clone`；`apply_command` 不再 `receipt.clone()` 以外无大拷贝；`PowerSystem::step` 每 tick 仅 `advance_tick`。
- **改进**：① `spread_fire` 无火时 O(1)（旧实现每 8 tick 扫全图 W×H）；② `PowerSystem::state_hash` 用不含地形的 `state_fingerprint()`（旧 `state_fingerprint` 每次把全图逐格写哈希），地形由 `terrain_digest`（main 上为 `cached_terrain_digest` 按块 revision 缓存）覆盖；③ `power_view` 零分配借用。
- **开销/风险**：
  - `advance_tick` 每 tick 调 `PowerState::recharge`（`state.rs:101-122`），每次遍历 52 条 registry 并分配 `Vec<PowerId>`；`PowerSystem::step` 每 tick 调一次，加上有命令时 `apply_command` 再调一次（同 tick 第二次为空转）。建议 `recharge` 早退（`charge_ready` 空且无 charges 记录）或缓存可回充 id（P2-9）。
  - `state_fingerprint` 含**全部** `facts`（`runtime.rs:1544-1559`），`facts` 与 `receipts`（`runtime.rs:1021`）在长会话中无界增长：每 50 tick 的 StateHash 与每次 `snapshot_state_hash` 成本 O(facts)，内存线性增长（既有设计，但本分支首次进入会话组合根哈希；P2-10）。
  - `PowerSystem::snapshot_entities` 每次 `build_view()` 分配并排序（实体数小，可接受）。
  - `run_command_phase` 每 tick 线性找 `PowerSystem` 下标并 downcast（`tick.rs:254-257`，系统数 ≤8，可忽略）。

---

## 5. 测试覆盖审校

- 新增 `crates/wb_sim/tests/powers_session.rs` 9 项（满足任务「≥8」）：借用不变量（不持世界/外部指纹变化/冷却跨世界生效）；`SessionPowerHost` 共享世界/编辑/运行时/自动序号与释放可见性、无 `PowerSystem` 返回 `None`；12 示范神力经 `SimSession::apply_command → step` 全 `Applied(affected>0)`、`PowerFactKind::Used ≥ 12`、`powers` 指纹入 StateHash、`SimView` 6 实体（4 life + 2 power）；preview/resolve/apply 同源（`affected_est == affected`、占位拒绝、越界 `SimError::PowerRefused(OutOfBounds)` 不入队）；`Undo(1)` 恢复 `parts.terrain` 且 `edit_revision` 不回退；冷却 `OnCooldown{until:8}` 与 tick 8 恢复；重放型 `save_bytes/restore_from_bytes` 冷却/哈希一致；双实例正/逆序提交逐 tick `StepOutcome`/StateHash/`powers` 指纹/逐格地形一致；系统名/相位/order=50 与 `enable_builtin_systems=false` 旧加湿路径。断言均为真实行为（无打桩），测试有效性**通过**。
- 覆盖缺口（与 P1/P2 对应）：
  1. 未测「日志含 `Undo`/控制命令后 `save_bytes → restore_from_bytes`」（实测必失败，P1-1）；
  2. 未测 `commit_tick > 当前 tick` 命令在分支上的结算时刻与运行时时钟（现有 `session_root.rs:694-712` 反而把旧 `drain_into` 语义写成断言「commit_tick=5 在 tick 1 即生效」，合并 main 时须改回 `drain_due_into` 语义）；
  3. 未测 `Pause/Step/Speed/SwitchWorld` 等非 Power 命令在 `PowerSystem` 路径下的回执/副作用（P1-6）；
  4. 未测 `SessionPowerHost` 之后 `save_bytes/restore_from_bytes`（P1-3）；
  5. 未测外部火源（非 `PowerRuntime` 写入的 `state.fire`）下 `spread_fire`（P1-5）；
  6. 未测 `GameSession::submit`（main `ports.rs`）对冷却/占位神力的回执语义与 `SessionEvent::{PowerUsed,PowerRefused}`（P1-4）；
  7. 未测 `PowerSystem::encode_state/decode_state`（空实现）与真实段存档（T2）；
  8. 未测 `preview.affected_est` 对非地形神力（rain/fire/spawn_person）的口径变化（P2-8）。

---

## 6. 与 main（50 commits）的 API 漂移面与试合

`git merge-tree --write-tree main d6e7bc6`（main=`f67303a`）：**5 文件冲突**，其余自动合并（含 `host.rs`、`lib.rs`、`powers/mod.rs`、`powers/runtime.rs`）。

| 文件 | 冲突 | 漂移/并集要点 |
|---|---|---|
| `crates/wb_sim/src/session/tick.rs` | 1 hunk（345-410） | main 已有 `drain_due_into(tick.0)`（A-P1-1）、`wheel_due`/`auto_save_due`/`NOTICE_AUTO_SAVE`、`SessionEvent::{PowerUsed,PowerRefused,Notice}`、`systems_run`、`over_budget = deferred>0`、`chronicle.ingest_story`；分支新增 `PowerSystem` 权威路径 + `push_power_fx` + LEGACY `apply_world_command`。**并集须**：用 `drain_due_into`；在 PowerSystem 路径同样推 `SessionEvent::{PowerUsed,PowerRefused}`（与 T4 桥去重）；保留 main 的 wheel/auto-save/chronicle 块。 |
| `crates/wb_sim/src/session/systems.rs` | 2 hunk | main 已加同名 `as_any/as_any_mut` 默认方法并给 Econ/Life/Poli/Ai/Story/Weather 实现 `Some(self)`；分支在 trait 末尾重复加同签名默认方法（重复定义 E0201 风险）且只给 `PowerSystem` 实现。**并集须**：trait 取 main 一份；保留 main 各系统 impl + `WeatherSystem`；`PowerSystem` 自带 impl 照留。 |
| `crates/wb_sim/src/session/mod.rs` | 1 hunk（70-77） | main 导出 `ports::SimSessionDriver`、`StatePayloadMeta`、`WeatherSystem`、`MAX_*`、`NOTICE_AUTO_SAVE`、`MAX_SESSION_EVENTS`；分支导出 `SessionPowerHost`。并集即可。 |
| `crates/wb_sim/tests/bootstrap.rs` | 1 hunk（861-867） | 系统数：main 6（含 `weather`）；分支 6（含 `powers`）；合并后 **7**（再并 T5 fauna 为 **8**）。 |
| `crates/wb_sim/tests/session_root.rs` | 1 hunk（85-89） | 同上系统名/计数；main 另有 `drain_due_into`/commit_tick/weather 测试须保留；分支 `apply_command_orders_by_seq_and_applies` 已改为 `lower` 真语义（保留）。 |

**自动合并但仍需人工语义并集/验证**：
- `session/host.rs`：main 新增 `session_config`/`phase`/`terrain_snap`/`terrain_cache`/`session_events`/`chronicle`/`story_chronicle`、`cached_terrain_digest`、`restore_from_bytes` 用 `restore_pending`+phase/view_seq/speed/paused 恢复；分支改 `PowerHandler::preview/resolve`、`PowerHost::apply_power`、加 `system_as/system_as_mut/powers_state*/edit_revision`、`SessionPowerHost`、两处 `PowerSystem::new(...)` 注册。`system_as/system_as_mut` 与 T4 分支（`feat/v0-T4-chronicle-producers`）同名，后续并 T4 时去重；`from_world_inner`/`from_bootstrapped` 注册 `PowerSystem` 须与 main 字段初始化并集；`SimSession::apply_command` 须保留 main 的相位门禁（若 main 有）。
- `session/ports.rs`（main 新增，分支无）：`GameSession::submit` 目前只做 `resolve_power_op` 并返回 `Applied{affected: cells.len()}` 预估；T6 收尾应改为经 `preview_readonly` 门禁（冷却/占位/充能/信仰 → `Receipt::Refused`）并统一 `PowerRefused` 事件语义（与 T4 B-P1-1 裁决联动）。
- `session/save.rs`：main 已把 `put_command` 改为 `Result` 且未知变体返回 `Err(Decode)`（A-P2-1），分支未改 save.rs；T6 须扩展 `Undo`/控制命令编码。
- `session/systems.rs` 的 `run_phase_systems`：main 预算不足时 `continue`（A-P2-8）且计 `systems_run`，分支为 `break`（基于旧基线）；合并取 main。
- 系统哈希：新增 `powers`（name 进总摘要、不映射 `PartsHash` 字段，`host.rs:1066-1079`）会改变所有 `SimSession` 的 `state_hash`/`world_hash`（预期，按计划 §5.2 重录金值）；再并 T5 fauna 还会变一次。
- `command.rs`：分支无 `drain_due_into`/`restore_pending`（main 有），合并取 main。

---

## 7. 问题清单（P0 / P1 / P2）

### P0（0）
无：借用化不变量成立、无 unsafe、89 项实跑测试全绿、无独立世界副本。

### P1（6）

- **P1-1（分支缺陷，存档）**：`save_bytes` 成功但 `restore_from_bytes` 在日志含非 `Power` 命令后必失败。`session/save.rs:342-356` `put_command` 对非 `Power` 写标签 `255`；`session/save.rs:358-372` `get_command` 对非 `0` 返回 `Err(SimError::Decode("unknown command kind tag"))`。`tick.rs:272` 把 `Undo`/控制命令都记入 `command_log`，`save_bytes` 把它编码进载荷（`save.rs:400-407`），`restore_from_bytes` 重放即解码失败。现有测试（`powers_session.rs:424-459` Undo 不存档；`:514-572` 存档只含 Power）未覆盖。修：T6 扩展 `put_command/get_command`（`Undo(n)` 及控制变体，或明确禁止入日志）。
- **P1-2（分支缺陷，时钟/队列语义）**：`tick.rs:253` 仍用 `drain_into`（排空全部 pending，不看 `commit_tick`），且 `runtime.rs:869-874` 以 `cmd.commit_tick`（≥ 内部 tick 时）推进 `PowerRuntime.tick`。结果：提交 `commit_tick=5` 的命令在 tick 1 结算，运行时时钟被推到 5，而会话 tick 仍是 1 → 冷却 `until`/灾害天气 TTL/每 8 tick 火蔓延/`state_fingerprint` 的 `tick` 均相对会话提前；main 已用 `drain_due_into(tick.0)`（A-P1-1）修复，分支基线 `f90f873` 早于该修复，且 `session_root.rs:694-712` 仍断言旧语义。合并必须取 `drain_due_into` 并更新该测试；`PowerRuntime::apply_command` 建议在会话内以 `self.tick` 为准（`tick = max(cmd.commit_tick, self.tick)` 只对独立 `step_command_phase` 保留）。
- **P1-3（分支缺陷/API 危险）**：`SessionPowerHost::{apply_power,apply_op,apply_command,undo}`（`host.rs:1515-1538`）直接写会话世界并推进 `runtime.last_seq`/`next_auto_seq`，但**不写 `command_log`/`applied_seq_order`/`stats`**。本分支存档是命令日志重放型：用 `SessionPowerHost` 后 `save_bytes` 的 `expected_world_hash` 含这些效果，而重放不含 → `restore_from_bytes` 返回 `Decode("restored simulation state hash does not match saved hash")`。修：改为经 `apply_command` 入队（下一 tick 阶段 1 结算），或明确 `#[cfg(test)]`/文档禁止在可存档会话使用并补测试。
- **P1-4（T6 验收缺口 / 合并必改）**：新 `PowerSystem` 路径只调 `push_power_fx`（`tick.rs:269,343-354`），不产生 `SessionEvent::PowerUsed/PowerRefused`；分支基线 `SimSession` 无 `session_events` 字段（main 有，`tick.rs` main 版在旧循环推两者）。合并后必须在 PowerSystem 路径按回执推 `PowerUsed`（`Applied`）/`PowerRefused`（`Refused`），并注意与 T4 `ChronicleBridge::push_session_event` 去重；越界在 `SimSession::apply_command`（`host.rs:935-938`）提前返回 `Err(SimError::PowerRefused(OutOfBounds))` 不入队，是否补发 `PowerRefused` 事件需按 T4 B-P1-1 裁决统一（`ports.rs::submit` 亦同）。
- **P1-5（集成缺陷，火蔓延）**：`has_fire`（`runtime.rs:366,579-581,1257-1259`）只在 `PowerRuntime::execute_resolution` 点火成功或 `PowerHarness::apply_edit`（`harness.rs:123-138`）时置位；`mark_fire` 为 `pub(crate)`（`runtime.rs:413`）且会话侧从不调用。共享世界下任何外部火源（main `WeatherSystem`/`wx` 的 `Wildfire` 余烬、T2 真实段恢复的带火地形、其它系统 `ctx.edit` 写火）都不会触发 `spread_fire`（旧实现每 8 tick 必扫，行为回归）。修：去掉门控改为「首次未命中后再全扫」惰性判定（如 `has_fire` 未知时扫一次并在无火后置 false），或在 `advance_tick` 检视 `edit`/外部路径统一 `mark_fire`（需 `pub`），并把 `has_fire` 纳入指纹或明确为派生缓存。
- **P1-6（分支缺陷 / T6 卡要求）**：有 `PowerSystem` 时 `run_command_phase` 把**所有**命令交给 `PowerRuntime::apply_command`（`tick.rs:261-268`）；`Pause/Step/Speed` 返回 `Applied{affected:0}` 只改 `PowerRuntime.control`（`runtime.rs:917-941`），`SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net` 改 `PowerRuntime.epoch/control`（`runtime.rs:943-1016`）——这些状态**无人读取**（会话用 `SimSession.speed/paused/step_pending/epoch`），且相对 main 旧 `apply_world_command`（非 Power 一律 `Refused(NotAllowedInState)`）是静默行为变化。T6 卡要求 `Pause/Step/Speed` 在 `submit` 拒绝（`InvalidParams("use set_paused/set_speed/request_step")`）、`Undo` 入队执行；`SimSession::apply_command`（`host.rs:923-952`）目前不拒绝任何非 Power 变体。修：在 submit 拒绝控制面变体或路由到会话控制/epoch；`PowerRuntime::apply_command` 对会话路径只允许 `Power/Undo`。

### P2（13）

- **P2-1（revision 域不一致）**：`SimSession::preview` 传 `self.revision`（`host.rs:1319,1327`），`SessionPowerHost::preview` 传 `self.edit.revision()`（`host.rs:1543`），而 `execute_resolution` 的 `stale` 比较 `edit.revision()`（`runtime.rs:1206-1212`）；会话 `preview(&self)` 不记录 `last_preview` → 会话 `stale` 恒 false。建议统一用 `edit.revision()` 或明确 `PowerPreview.revision` 为视图 revision。
- **P2-2（文档错误）**：`runtime.rs:807` 称 `apply_power`「等价 `apply_op`」，但 `apply_power`（808-817）不做 `seq` 去重/不更新 `last_seq`（`apply_op` 790-805 才做）。
- **P2-3（过期文档）**：`runtime.rs:14` 与 `powers/mod.rs:14` 仍写「事实写 `PowerFact` 日志，并在启用 `StoryState` 时追加 `HistoryEvent`」；`PowerRuntime` 已无 `StoryState`（仅 `history_event_for`）。
- **P2-4（指纹口径）**：`state_fingerprint` 去地形/加 `active_seq`/`next_*_id`/`history.len()`（`runtime.rs:1485-1561`），`state_fingerprint_with_world` 新种子 `"PWRWRLD1"`（1564-1587）；与重构前不逐字节同值（无金值断言）；`history` 只哈希长度不含内容；`has_fire` 不入指纹。报告 §2.2 已声明口径变化，但「逐字节一致」只对 handler 行为成立，对指纹值不成立，建议报告措辞更精确。
- **P2-5（实体投影）**：`PowerSystem::snapshot_entities` 把 `age` 塞进 `EntityView.flags`（`system.rs:101`），与 `LifeSystem` 的 `flags=p.flags` 语义不同；power 实体不计入 `population()`/名册/`EntityExtView`（留 W6/T7）。
- **P2-6（提交期门禁不一致）**：`PowerHost::apply_power` 做全门禁（冷却/占位即 `Refused`，`host.rs:1420-1440`），`SimSession::apply_command` 只做 `resolve_power_op`（越界/半径/强度，`host.rs:935-938`），冷却/占位/充能/信仰在阶段 1 才 `Refused`；main `ports.rs::submit` 更会先返回 `Applied` 预估。建议统一经 `preview_readonly` 并裁决 `GameSession::submit` 回执语义（与 T4 B-P1-1 联动）。
- **P2-7（半径口径）**：会话门禁 `MAX_POWER_RADIUS=32`（`host.rs:1257-1259`，main 同）vs `POWER_DEFS` 的 `max_radius` 最大 64（`registry.rs:161` 等）；`SessionPowerHost` 路径不经该门禁（走 handler 的 `normalized_radius`）。T6 统一裁决（报告 §6.4 已列）。
- **P2-8（preview 语义变化）**：`preview.affected_est` 改为 `Resolution::affected_est()`（handler 计划计数）；`rain` 等从旧「圆面积格数」变为「`terrain_ops.len()+1`」；`PowerHandler::resolve` 现含 `gate_check`（`wb_api::PowerHandler::resolve` 文档称纯解析）。消费方（wb_app UI/测试）需知晓。
- **P2-9（每 tick 小分配）**：`PowerState::recharge`（`state.rs:101-122`）每 tick 分配 `Vec<PowerId>` 并扫 52 条 registry；`PowerSystem::step` 每 tick 调一次。建议空表早退/缓存 id。
- **P2-10（无界增长与哈希成本）**：`facts`/`receipts` 无界（`runtime.rs:1021`、`1151-1154`）；`state_fingerprint` 哈希全部 facts（1544-1559），长跑 50-tick StateHash 成本随施放次数线性增长。
- **P2-11（构造尺寸不校验运行世界）**：`new_for_session` 校验后不存宽高，方法不校验传入 `world` 尺寸与构造一致（`runtime.rs:377-409`）。
- **P2-12（`PowerSystem` 真实段编解码缺失）**：`system.rs:10-11` 依赖 trait 默认空实现（`systems.rs:89-107`）；`PowerState` 无 `encode/decode`。重放型存档可恢复冷却，但 T2 真实段（`restore_from_loaded`/段 16C/16E）会丢 `PowerState`/hazards/weather/entities/facts。T6 收尾必补。
- **P2-13（内容注册表未接）**：`from_world_inner`/`from_bootstrapped` 硬编码 `PowerRegistry::builtin()`（`host.rs:485-492, 616-623`）；未用 `ContentBundle.powers`/`PowerRegistry::from_wb_data_defs`（`registry.rs:1629` 已有）与 `PowerId ↔ PowerDefView.power_id` 映射（W6/T3/T8）。另 `PowerHarness` 作为公开 API 编入生产库（`powers/mod.rs:52,61`、`lib.rs:139`），仅测试/headless 集成测试使用，建议 `#[doc(hidden)]` 或 feature 门控。

---

## 8. 集成必改项（供 `integ-t56` / 主进程）

1. **tick.rs 并集以 main 为底**：保留 `drain_due_into(tick.0)`（A-P1-1）、`wheel_due`/`auto_save_due`/`NOTICE_AUTO_SAVE`、`systems_run`、`over_budget=deferred>0`、`chronicle.ingest_story`；把分支 `PowerSystem` 权威路径（`as_any_mut` downcast → `runtime_mut().apply_command(self.world, self.edit, &cmd)`）嵌入 main 的 drained 循环，并**同时**推 `SessionEvent::{PowerUsed,PowerRefused}`（Applied/Refused 分支；`Undo`/`Duplicate` 不推）与 `push_power_fx`；若已并 T4，避免与 `ChronicleBridge::push_session_event` 重复推送（只保留一处，建议 tick 层统一推、T4 桥只写编年史）。LEGACY `apply_world_command` 仅在无 `PowerSystem` 时保留（或按 T6 删除）。
2. **systems.rs**：trait 取 main 一份（已有 `as_any/as_any_mut`），保留 main 全部 impl + `WeatherSystem`，加入 `PowerSystem`（`as_any/as_any_mut -> Some(self)`）。
3. **host.rs**：保留 main 新字段（`session_config/phase/terrain_snap/terrain_cache/session_events/chronicle`）与 `restore_from_bytes`/`save_bytes`/`compute_state_hash`（含 `cached_terrain_digest`、`"weather"→parts.weather`；`"powers"` 只进总摘要）；叠加分支 `PowerSystem::new` 两处注册、`PowerHandler::preview/resolve` 委托、`PowerHost::apply_power` 预览门禁、`system_as/system_as_mut/powers_state*/edit_revision`、`SessionPowerHost`。与 T4 合并时删除重复 `system_as*`；确认 `SimSession::apply_command` 保留 main 相位/`commit_tick` 校验。
4. **系统数/测试适配**：`SimSession::new`/`from_bootstrapped` 在 main 上 6 → 加 powers 为 7（再并 T5 fauna 为 8）；更新 `tests/bootstrap.rs`、`tests/session_root.rs`、`powers_session.rs:644-645`（`["ai","econ","life","poli","powers","story"]` → 含 `weather`/`fauna` 全序）与所有 `system_count` 断言；`session_root.rs:694-712` 的 commit_tick 测试改回 `drain_due_into` 语义（main 版）。
5. **ports.rs（main）**：`GameSession::submit` 对 `CommandKind::Power` 改为 `preview_readonly` 门禁并映射 `Receipt::Refused{OnCooldown/InvalidParams(placeholder)/NoCharges/FaithTooLow/OutOfBounds}`；裁决提交期 `PowerRefused` 事件（T4 B-P1-1）；`step_one` 的 `TickReport.events` 应含 `PowerUsed/PowerRefused`。
6. **save.rs（main）**：扩展 `put_command/get_command` 支持 `Undo(n)` 与控制面命令（或提交期拒绝它们入队），消除 P1-1；合并后补「Undo + save/restore」测试。
7. **命令面收窄（P1-6）**：`SimSession::apply_command`/`ports.rs::submit` 拒绝 `Pause/Step/Speed`（`InvalidParams("use set_paused/set_speed/request_step")`）与 `SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net`（或路由到会话）；`PowerRuntime::apply_command` 在会话路径只接受 `Power/Undo`。
8. **`has_fire`（P1-5）**：合并 `WeatherSystem`/`wx` 后，确保 wx Wildfire/恢复世界等外部火源也能触发 `spread_fire`（惰性判定或公开 `mark_fire`）。
9. **哈希**：新增 `powers` 系统改变 `state_hash`/`world_hash`（预期）；`powers_session.rs`/`session_root.rs`/`bootstrap.rs` 若含金值需按计划 §5.2 重录；`wb_headless`/`wb_app` 依赖 `PowerPreview.affected_est` 的断言/UI 复核（P2-8）。
10. **门禁**：合并后跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`（含 `--no-default-features` 若 CI 要求）。

---

## 9. T6 收尾清单（供后续 T6 任务卡）

**已在 T6a 完成（保留）**：`PowerRuntime` 去所有权/借用注入；`PowerSystem`（Cycle order 50、`advance_tick`、`state_fingerprint` 入总摘要、`snapshot_entities` 进 SimView）；阶段 1 走 `PowerRegistry`/handler 真效果（`Power/Undo`）；`SimSession::PowerHandler::{preview,resolve}` 委托运行时；`SessionPowerHost`（借用式立即执行）；`PowerRegistry` handler `+ Send + Sync`；`fx→FxEvent`（`FxKind(1)`、center/radius/ttl=10/seed=power id/intensity=strength/4，仅 Applied Power）；重放型存档可恢复冷却/充能/信仰；`PowerHarness` 单机夹具 + 33 单测 + 9 集成测试。

**尚缺（按优先级）**：
1. **事件**：`SessionEvent::{PowerUsed, PowerRefused}`（新 PowerSystem 路径 + `TickReport.events`/`drain_session_events`）；与 T4 桥去重；提交期越界/冷却/占位拒绝的事件语义裁决（V0-01 契约 vs W4 验收）。
2. **冷却/神力状态入档（真实段）**：`PowerSystem::encode_state/decode_state` + `PowerState`（`last_used`/`charges`/`charge_ready`/`favor`/`cost_mode`/`last_auto`）编解码，接入 T2 段 16C/16E；`SimControl` 按 21 章不入档；补「真实段 save→load 后冷却仍在」测试。
3. **命令编码扩展**：`session/save.rs::put_command/get_command` 支持 `Undo(n)`（及允许入队的控制命令），修 P1-1；`restore_from_bytes`/`restore_from_loaded` 重放含 Undo 的日志往返测试。
4. **队列/时钟**：`run_command_phase` 用 `drain_due_into`；`PowerRuntime` 会话内 tick 取会话 tick；删/禁 `apply_world_command` 占位（无 `PowerSystem` 会话改走统一路径或明确不支持神力）。
5. **命令面**：`Pause/Step/Speed` 在 `submit` 拒绝（提示用 `set_paused/set_speed/request_step`）；`SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net` 拒绝或路由到会话/epoch；`PowerRuntime::apply_command` 会话路径仅 `Power/Undo`。
6. **提交期门禁与回执**：`ports.rs::submit` / `SimSession::apply_command` 统一经 `preview_readonly`（冷却/占位/充能/信仰/越界 → `Refused`）；`PowerHost::apply_power` 与 submit 语义一致；决定 `SessionPowerHost` 去留（改为入队或标测试专用，修 P1-3）。
7. **编年史桥**：`PowerFact`/回执 → `ChronicleRecorder::record_power_used/refused` 或 `PowerRuntime::history_event_for`（目前 `pub(crate)`，`runtime.rs:1161`）→ `StoryState.log`/`SimChronicle`/`SessionEvent::Chronicle`；`applied_powers` 收集（T4 桥接口）。
8. **内容注册表**：`PowerRegistry::from_wb_data_defs(&bundle)` + `ContentBundle.power_index` 的 `PowerId` 映射（W6/T3/T8），替换硬编码 `builtin()`；`from_bootstrapped` 同步。
9. **wx 单源**：`PowerRuntime.hazards/weather` 与 `wb_sim::wx::{HazardTable,Weather}` 合并/桥接（`rain/lightning_storm/quake/meteor/cancel_hazard` 写 wx 表；`PartsHash.weather` 反映）；`has_fire` 对 wx Wildfire/恢复世界生效（P1-5）。
10. **半径口径**：统一 `MAX_POWER_RADIUS=32` 与 `PowerMeta.max_radius`（≤64）及 `SessionPowerHost` 门禁（P2-7）。
11. **实体归属**：`spawn_person` 实体并入 `LifeSystem` 名册/人口/出生死亡/编年史/`EntityExtView`（W6/T7）；`snapshot_entities` 的 `flags=age` 语义（P2-5）。
12. **预览/陈旧标记**：会话 `preview(&self)` 记录 `last_preview`（interior mutability）或明确 `stale` 恒 false；统一 revision 域（P2-1）；`affected_est` 口径与 UI 对齐（P2-8）。
13. **性能/卫生**：`recharge` 空表早退（P2-9）；`facts`/`receipts` 上限或裁剪 + 哈希只含摘要（P2-10）；`has_fire` 入指纹或说明派生；清 `PowerRuntime::apply_power` 文档（P2-2）与 `StoryState` 过期注释（P2-3）；`PowerHarness` 公开面收窄（P2-13）。

---

## 10. 分支报告一致性核查（`docs/V0_T6A_POWERRUNTIME_BORROW_REPORT.md`）

| 报告声明 | 核实 |
|---|---|
| 移除 `map/edit/story/story_errors`，字段表 | ✅ 与 `runtime.rs:344-367` 一致（新增 `has_fire` 已说明） |
| `new_for_session` 不分配世界；`apply_*` 参数注入 | ✅（`runtime.rs:377-409, 790-817, 858-1023, 1044-1139`） |
| `SessionPowerHost::from_session` 共享 `Arc` 非副本 | ✅（`host.rs:1471-1490`），但未提「不写 command_log → 存档失败」（P1-3） |
| 12 示范神力经 `SimSession` 可执行、入 StateHash、实体 4+2 | ✅ 实测（`powers_session` 测试 3 通过） |
| `apply_world_command` 保留为 LEGACY | ✅（`tick.rs:275-288, 357-403`） |
| `PowerSystem` Cycle/50、`state_hash`、`snapshot_entities`、encode/decode 空 | ✅（`system.rs`） |
| 系统顺序 `["ai","econ","life","poli","powers","story"]`、`system_count()==6` | ✅ 分支成立（基线 5）；合并 main 后为 7（+T5 为 8） |
| 9 项测试 / 33 项单测 / 2 项 headless 全绿 | ✅ 独立实跑一致 |
| `fmt` / `clippy -D warnings` / workspace 2117 passed | `fmt` ✅；clippy 与全 workspace **未独立复核** |
| 零新依赖、`#![forbid(unsafe_code)]`、`wb_api` 零改动 | ✅（diff 无 Cargo.toml/wb_api） |
| §6 遗留 1-7 条 | 基本如实；**漏报**：P1-1（Undo+存档必失败）、P1-2（`drain_into` 未来刻提前+时钟跳）、P1-3（SessionPowerHost 存档失败）、P1-6（控制面命令静默 Applied）、P1-5（`has_fire` 外部火源）、P2-2/P2-3 文档过期；报告 §2.2 称 `PowerRuntime::state_fingerprint()` 口径与旧一致易误读（实为不同布局/种子） |

---

## 11. 证据与限制

- 分支 `d6e7bc6`；merge-base/main `f90f873`/`f67303a`；`git merge-tree --write-tree main d6e7bc6` → `d944c941…`（冲突文件 5：`session/mod.rs`、`session/systems.rs`、`session/tick.rs`、`tests/bootstrap.rs`、`tests/session_root.rs`）。
- 日志：`E:/新worldbox项目调查/game-worktrees/review-t6a-test-lib.log`（33 passed）、`review-t6a-test-int.log`（9+21+24 passed）、`review-t6a-test-headless.log`（2 passed）；临时 worktree `game-worktrees/review-t6a` 与 target `E:\rust\target-review-t6a` 审校后已清理。
- 限制：未跑 `cargo clippy` 与全 workspace 测试；未在合并后代码上实跑（冲突并集为静态分析 + merge-tree）；P1-1/P1-3 由代码路径推断（未写探针运行），建议集成时用最小往返测试确认。
