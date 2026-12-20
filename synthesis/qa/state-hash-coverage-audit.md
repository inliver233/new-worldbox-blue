# 状态哈希覆盖审计：子系统 `state_hash` × 存档覆盖 × 恢复完整性（DA-06）

> 任务：`state-hash-coverage-audit`（只读审计子进程；支撑 `V0_INTEGRATION_WIRING_PLAN.md` 风险 ①/R2 与 T2/T5 决策）
> 审计对象：游戏仓 `E:/新worldbox项目调查/game` **main @ `f67303a`**（审计开始时 `9933317`；`9933317..f67303a` 在本次审计相关路径仅 `session/save.rs` 注释/偏移修正 + `ai/rules.rs` 注释 + `poli/bench.rs`，不影响结论）。全程只用 `git show main:<path>` / `git grep main` 只读读取，未改动 game 仓工作树、未创建 worktree。
> 参照：`V0_INTEGRATION_WIRING_PLAN.md` W2/T2/R2、`wb_api/src/save/seg.rs`、`wb_save/src/session_io.rs`、`wb_world/src/hash/*`。
> 结论摘要：**当前 main 的 `SimSession` 仍走「段 16 WSIM 回放」保存，规范段（5/6/7/8/11/14/16B/16C/18B）对 `SimSession` 实际零生产写出；`SimSystem::decode_state` 全工作区无任何实现，`encode_state` 仅 `EconSystem` 一个（且无解码器）；Fauna/Powers/EcoState 尚未接入 `SimSession`；`from_bootstrapped` 会话无法经 WSIM 恢复。** 若按计划直接切到「规范段恢复 + WBH2」，在现有字段覆盖下 **DA-06 必然不一致**，必须先按本报告 §4–§6 补齐。

---

## §0 执行摘要（TL;DR）

1. **两条哈希口径并存且未统一**：`SimSession::compute_state_hash()`（`crates/wb_sim/src/session/host.rs:1151`）使用私有域 `"WB-SIM-WORLD-v1"`，其 `world_hash` 只是「seed/tick/epoch/revision/world_id/content_hash/rule_hash/terrain_digest + 各系统 `name‖u64` + parts」的 BLAKE3；**不是** `wb_world::hash::compose_world_hash`（`WBH2`，`crates/wb_world/src/hash/world.rs:269`）。`GameSession::world_hash` 契约（`crates/wb_api/src/session.rs:370-395`）要求 `WBH2‖"sim"‖clock_ids(152B)‖"L"‖world_layer_hash‖"R"‖roster_bytes‖"F"‖facts_bytes`；当前 `SimSession::world_hash()` 返回的是旧域缓存（`host.rs:1142`）。T2 切换后 **所有 64-bit/32B 金值全部改变，必须重录**。
2. **规范段与 `SimSession` 脱节**：`impl SessionSaveSource for SimSession`（`crates/wb_sim/src/session/ports.rs:230-288`）只写 **段 16 = WSIM 回放载荷**（`save_bytes`）+ `terrain()` 仅返回 18A 热层（`warm: Vec::new()`, `elem: Vec::new()`, `ports.rs:261-287`）。`WbsvCodec::encode_detailed`（`crates/wb_save/src/session_io.rs:508-628`）对缺省段 5 写 `tick=meta.tick, epoch=0, seq=0, world_seed=meta.seed`、段 6 写全 0 高水位（`session_io.rs:549-590`），段 7/8/11/14 写空占位。**真正会写段 5/6/7/8/11/14/16B/16C/18B 的只有 `wb_save::session_io::state::SessionState` 夹具**（`session_io/state.rs:52,649-695`），它不是 `SimSession`。
3. **T1 只下沉了类型，没有生产写出方**：`crates/wb_api/src/save/seg.rs` 定义了 `PersonRecord`(107B, `:821`)、`HouseholdRecord`(`:970`)、`LifeSection`(`:995`)、`KinEdge`(20B, `:1245`)、`JobRecord`(40B, `:1354`)、`Cooldown`(18B, `:1381`)、`JobsSection`(`:1392`)、`SettlementEco`(36B, `:1536`)、`EcoSection`(`:1555`)、`WeatherCell`(`:1660`)、`HazardRecord`(`:1675`)、`ScheduledOpRecord`(`:1694`)、`WeatherSection`(`:1707`)、`WorldSection`(`:2002`)、`RulesSection`(16E `WBRU`, `:1936`)，以及 `roster_bytes`/`facts_bytes`（`:1196`/`:2220`）。但 **16F/16G/16H 只有 tag 常量（`SUB_16F_SIM_RUNTIME=6`/`SUB_16G_FAUNA=7`/`SUB_16H_POWERS=8`, `seg.rs:163-167`），没有记录结构、编解码或生产写出方**；`WorldSection::encode/decode` 只处理 16B/16C，其余子区安全跳过（`seg.rs:2012-2040`）。注意：计划中的 `SUB_16E_SIM_SYSTEMS` 在 T1 里**并不存在**；`SUB_16E_RULES=5` 是「可选世界规则 WBRU」（`seg.rs:161,1927-1996`），二者不能混用。
4. **`SimSystem` 编码能力几乎为空**：`SimSystem` trait 默认 `encode_state() -> Vec::new()`、`decode_state(non-empty) -> Err(Decode)`（`crates/wb_sim/src/session/systems.rs:95-112`）。全仓 `impl SimSystem` 中只有 `EconSystem::encode_state = state.snapshot_bytes()`（`systems.rs:218-220`），`Life/Poli/Ai/Story/Weather` 均未实现 `encode_state`；**任何系统都未实现 `decode_state`**（`git grep "fn decode_state"` 仅 trait 默认）。`FaunaSystem` 连 `as_any` 都没有（`fauna/system.rs:26-133`），注册后也无法下钻。
5. **`from_bootstrapped` 会话无法经现有保存恢复**：`save_bytes` 的 WSIM v2 载荷（`session/save.rs:47-67,350-408`）只存 `SimConfig`、命令日志、pending 命令/神力、期望哈希；`restore_from_bytes`（`host.rs:1254-1340`）固定执行 `SimSession::new(payload.config)` 再重放，**不重建 bootstrap 注入的 life/ai/story/econ/wheel**，也不保存 `bootstrap_fauna`/`bootstrap_report`。对 `from_bootstrapped` 会话重放结果与 `expected_world_hash` 必然不符 → 拒载；即使不拒载，动物/时间轮/编年史也会丢失。
6. **Fauna / Powers / EcoState 已合入但未接线**：`FaunaSystem`/`FaunaState`、`PowerRuntime`/`PowerState`、`wb_world::ecol::EcoState` 在 main 存在且各有 `state_hash`/`state_fingerprint`，但 `SimSession` 的 6 个内置系统只有 `econ/life/poli/ai/story/weather`（`host.rs:520-547`、`624-700`），`from_bootstrapped` 也不注册 `FaunaSystem`。`WorldMap.eco`（`EcoLayer` 暖层）**既不在 `SimSession::terrain_digest` 中，也不在 `terrain()` 保存中**（`host.rs:1378-1400`、`ports.rs:261-287`）。因此当前 DA-06 对「未接线」字段恰好"一致"，但 T5/T6 一接线就会立即暴露缺口。
7. **`state_hash` 本身有遗漏（即使不看保存）**：`LifeState` 漏 `Roster.next_id`；`AiState` 漏 `AiActor` 多数字段、`ClaimRequest.job/dist`、`JobBoard.waiting_since`；`StoryState` 漏调度器完整载荷、`relations`、`observations` 内容、`SiftState` 游标/计数、`ChronicleIndex` 归档/`next_id`/`dedupe`、`config`；`PoliWorld` 漏 `events` 内容（仅 len）与 `chronicled` 游标；`PowerRuntime` 漏 `next_*_id`/`history` 撤销栈/`edit`/`receipts`/`active_seq`/`world_id`/`story`；`SimSession` 漏 `config` 多数运行参数、`next_auto_seq`、pending 命令、时间轮、`stats`、`edit`、`bootstrap_*`、`mode`、`gen_version/gen_t`。这些字段有的属于「决定未来行为的待处理状态」，有的属于「仅诊断/派生」——必须在 T2 中逐项定性（入 hash / 入存档 / 明确排除）。

---

## §1 审计口径与基线事实

### 1.1 `StateHash` 的三套口径

| 口径 | 落点 | 组成 | 当前 `SimSession` 是否使用 |
|---|---|---|---|
| `wb_api::StateHash { tick, world_hash[32], parts: PartsHash }` | `wb_api/src/command.rs:895-961` | 信封；`parts` 8×32B（terrain/roster/items/jobs/realms/weather/elements/events） | 是（`SimSession::compute_state_hash`） |
| `wb_world::hash::compose_world_hash`（`WBH2`） | `wb_world/src/hash/world.rs:269-287` | `"WBH2" ‖ domain ‖ clock_ids(152B: tick/epoch/seq/world_seed/world_id/highwater[13]) ‖ "L" ‖ world_layer_hash(map) ‖ "R" ‖ roster_bytes ‖ "F" ‖ facts_bytes` | **否**（`SimSession` 仍用私有域） |
| `wb_world::hash::world_layer_hash` / `StateHashCache`（`LightStateHash`） | `wb_world/src/hash/world.rs:145-190`、`state.rs:224,285` | 热层 12 列规范 16B/格 + 规范化 `EcoLayer`（+`HashPart` 分段：elem/chunks_state 等） | 否（`SimSession::terrain_digest` 是另一套：仅热层 12 列，无 `EcoLayer`，域 `"WB-SIM-TERRAIN-v1"`，`host.rs:1378-1400`） |

`SimSession::compute_state_hash`（`host.rs:1151-1207`）：
- 输入：`seed, tick, epoch, revision, meta.world_id, meta.content_hash, meta.rule_hash, terrain_digest, 每个系统 name+state_hash, parts[roster/items/jobs/realms/weather/elements/events]`。
- parts 映射（`host.rs:1170-1183`）：`econ→items`、`life→roster`、`poli→realms`、`ai→jobs`、`story→events`、`weather→weather`；`elements` 永远 0；`terrain` = `terrain_digest`。
- 节奏：`STATE_HASH_PERIOD=50`、`WORLD_HASH_PERIOD=400`（`host.rs:69-73`），`refresh_cadence` 仅在倍数刷新（`host.rs:1087-1103`）；`state_hash()` 返回缓存（`host.rs:1137-1140`），`snapshot_state_hash()` 现算（`:1105-1107`）。`save_bytes` 用现算期望哈希（`:1210-1252`）。

### 1.2 当前保存路径（main）

1. `wb_headless::sim_save::save_session_bytes`（`crates/wb_headless/src/sim_save.rs:74-90`）：`SaveBuilder::new(&WorldMeta{highwater:[0;13]}, world).generation(...).section(16, sim.save_bytes()).build()` → 只写 18A/18B（`SaveBuilder` 自带 encode_18b） + 段 16 WSIM；`world_meta_of` 的 `seq = applied_through`、`highwater` 全 0（`sim_save.rs:58-72`）。
2. `SimSession as SessionSaveSource`（`ports.rs:230-288`）：`write_sections` 只写段 16 WSIM；`terrain()` 只给 18A 热层，`warm/elem` 空。经 `WbsvCodec::encode_detailed` 时：段 5 默认 `epoch=0, seq=0`；段 6 全 0；段 7/8/11/14 空占位；段 18 由 `encode_section18_from_plane` 生成（`GenMeta{style, 其余默认}`, `session_io.rs:261-290`，`world_hash` 为 0）。
3. `restore_session`（`ports.rs:346-359`）：只取 `loaded.sections[16]` 调 `SimSession::restore_from_bytes`；**不读段 5/6/7/8/11/14/16B/16C/18B**，也不校验 `loaded.meta.content_hash/rule_hash` 与 bundle 一致（`content` 参数仅 `pack_id()` 被忽略）。
4. `SimSession::restore_from_bytes`（`host.rs:1254-1340`）：`decode_state_payload` → `SimSession::new(payload.config)` → 设置 `meta.content_hash/session_config.mode/epoch` → 按日志逐 tick 重放 `payload.target_tick` → 比对 `compute_state_hash().world_hash == expected` → 注入 pending 命令/`pending_powers`/`next_auto_seq`/`view_seq`/`speed`/`paused`/`step_pending` → 由 `StoryState` 重建 `SimChronicle`。
5. `wsim v2` 载荷字段（`session/save.rs:47-67,350-408`）：`config` 全 9 字段、`mode`、`content_hash`、`target_tick`、`epoch`、`next_auto_seq`、`view_seq`、`speed`、`paused`、`step_pending`、`expected_world_hash`、`command_log`、`pending` 命令、`pending_powers`。**不含**：wheel、stats、hook_intents、edit、bootstrap_fauna/bootstrap_report、session_events、已注册自定义系统、`applied_seq_order`（靠重放重建）、`meta.rule_hash/gen_version/gen_t/world_id`（靠重新生成派生）。
6. 命令编码限制：`put_command/get_command`（`session/save.rs:318-348`）只支持 `CommandKind::Power(PowerOp)`（tag 0），其余变体返回 `SimError::Decode("unsupported command kind in save codec")`；而 `wb_api::command::CommandKind` 在 main 已有 15 个变体（`wb_api/src/command.rs:196-227`）。`SimSession::apply_command`（`host.rs:977-1010`）对非 Power 命令不拒绝，`run_command_phase` 会照常入 `command_log`（`tick.rs:344-372`），`apply_world_command` 对其返回 `Refused(NotAllowedInState)`（`tick.rs:430-476`）→ 一旦日志中出现过 `Pause/Step/Speed/Undo/...`，之后 `save_bytes()` 直接失败。这是 T6 扩展 `CommandKind` 前就必须修的实际缺陷。

---

## §2 逐系统 / 状态覆盖清单

> 图例：**H** = 进入本系统 `state_hash`/`state_fingerprint`；**W** = 当前 WSIM 回放路径可恢复（仅对 `SimSession::new` 生成的会话成立）；**C** = 规范段（5/6/7/8/11/14/16B/16C/18）可覆盖（main 上对 `SimSession` 实际未写出，仅 `SessionState` 夹具会写）；**E** = `encode_state/decode_state`；**✗** = 既未入 hash 也未入任何保存。标注「派生」的字段可由权威字段确定重建，不算缺口；「诊断」类不改变未来行为，但影响遥测/存档元数据。

### 2.1 会话宿主 `SimSession`（`host.rs:379-440`）

**字段清单与覆盖**

| 字段 | 说明 | H | W（WSIM） | C（规范段） | 备注 |
|---|---|---|---|---|---|
| `config: SimConfig`（9 字段：seed/size/style/persons/settlements/budget_units/ai_budget_units/think_period/enable_builtin_systems） | 运行参数；budget/think_period/persons/settlements 影响行为 | 仅 `seed`（+size/style 经 terrain 间接） | ✔ 全 9 字段 | ✗（仅 5 clock 有 seed/tick） | 其余 7 字段未入 hash |
| `session_config.mode` | 开局模式 | ✗ | ✔ | ✗ | 不影响已生成世界，但影响 UI/未来 |
| `meta.world_id/content_hash/rule_hash` | 元数据 | ✔ | content_hash ✔；world_id/rule_hash 由 seed/常量重建 | 段 2/3/4 ✔（由 meta 写） | `rule_hash` 是占位 `WBRULE-v0`（`host.rs:1364-1368`），`content_hash` 取生成头而非 `ContentBundle.data_hash`（`ports.rs:314-344` 忽略 content） |
| `meta.gen_version/gen_t/style` | 生成元信息 | ✗（style 经 terrain） | 重新生成派生 | 18D ✔（style 写 GenMeta） | |
| `tick` | 逻辑刻 | ✔ | ✔（重放） | 段 5 ✔ | |
| `epoch` | 世界代际 | ✔ | ✔ | 段 5 默认写 0（`SimSession` 未写） | 非 1 时规范段丢 |
| `revision` | 修订号（每 step +1） | ✔ | ✔（重放步数） | ✗ | 规范段恢复须写 16F |
| `world: Arc<RwLock<WorldMap>>` | 热层 + `EcoLayer` | 热层 12 列 ✔；**`EcoLayer`（grazed/recover/aux）✗**；chunk last_tick/meta ✗ | 热层 ✔（重放/18A）；**`EcoLayer` 不存**（`terrain()` warm 空） | 18A ✔；18B 未写 | `world_layer_hash` 覆盖热层+EcoLayer，`terrain_digest` 只覆盖热层 |
| `terrain_snap` | 视图快照 | 派生 | 重建 | — | |
| `edit: EditState` | 编辑状态（revision/log/pending_hydro） | ✗ | ✗ | ✗ | 当前无系统写它；接线神力/编辑后成为缺口 |
| `scheduler` / `ai_scheduler` | 69 条静态分频表 | 派生（FREQ_TABLE 常量） | 重建 | — | 无运行期可变状态（`schedule.rs:146-151`） |
| `wheel: DefaultTimingWheel` | 时间轮（buckets/overflow/cancelled/next_serial/in_flight/popped_through） | ✗ | ✗ | 16C `scheduled` 未写；且 `ScheduledOpRecord` 缺 `kind`（`seg.rs:1694-1703`） | `TimingWheel` 无 pending 枚举 API（`timewheel.rs:166-245` 只有 len/next_serial/now/next_due_tick） |
| `commands: CommandQueue`（pending/applied_through/epoch/world_id/duplicates/invalidations/last_batch_seq） | 待处理命令队列 | ✗（测试显式要求 pending 未来命令不改 hash，`session_root.rs:690-721`） | pending ✔；applied_through 重放重建；duplicates/invalidations 丢 | 段 5 seq 默认 0；段 6 全 0 | 待处理命令/seq/highwater 需入 16F/段 6 |
| `next_auto_seq` | 下一个命令序号 | ✗ | ✔ | 段 5 `seq` 应写（未写） | |
| `command_log` / `applied_seq_order` | 已应用日志/顺序 | ✗ | ✔（重放重建；日志本身编码受限） | ✗ | 非 Power 命令保存失败（§1.2-6） |
| `pending_powers: Mutex<Vec<PowerOp>>` | `PowerHost::apply_power` 暂存 | ✗ | ✔ | ✗ | |
| `stats: SimStats`（ticks/due_systems/deferred/commands_applied/duplicate_commands/system_errors/wheel_events/budget_used_last/budget_max_last） | 遥测 | ✗ | ✗（重放可近似 ticks/commands_applied，其余丢） | ✗ | 诊断类；duplicate_commands 等会漂移 |
| `hook_intents: Vec<Intent>` | HookHost 待取意图 | ✗ | ✗ | ✗ | 瞬态；需明确策略 |
| `speed` / `paused` / `step_pending` / `phase` | 会话控制（契约声明不入哈希） | ✗ | speed/paused/step_pending ✔；phase 重建 | ✗ | 契约允许不入哈希 |
| `session_events` | 派生事件缓冲 | ✗（派生） | ✗（清空） | — | 瞬态 |
| `view_state`（seq/last_delta） | 视图增量 | ✗（派生） | seq ✔；last_delta 丢 | — | |
| `bootstrap_fauna` / `bootstrap_report` | bootstrap 注入的初始动物/报告 | ✗ | **✗** | ✗ | `from_bootstrapped` 后保存丢失 |
| `chronicle: SimChronicle` | 编年史视图 | ✗（派生，不入 hash/存档） | 由 `StoryState` 重建（`host.rs:1330-1336`） | — | `chronicle_from_story` 可重建；姓名表/模板覆盖若用自定义会丢 |
| `cadence` / `terrain_cache` | 哈希缓存 | 派生 | 重建 | — | |

**结论**：会话级 `✗` 项集中在：`wheel`、`stats`、`hook_intents`、`bootstrap_*`、`edit`、`config` 非 seed 字段、`mode`、`revision`、`next_auto_seq`、pending 命令、`command_log` 非 Power 编码、自定义注册系统；`EcoLayer` 既不 hash 也不 save。

### 2.2 `EconSystem` / `EconState`（`econ/state.rs:48-75,287-390`）

- **字段**：`seed, tick, cycles_done, settlements: Vec<Settlement>, economy_spec/trade_spec/tax_spec/year_spec`。`Settlement`（`econ/settlement.rs:150-192`）：`id, pop, specialty, workers(remaining, recipe, batches), market, stability, tax_rate_permille, tax_mult_permille, work_permille, start_stock, produced_cycle, consumed_need_cycle, consumed_actual_cycle, inputs_used_cycle, consume_carry, exported_cycle, imported_cycle, wip_inputs, inflight_outputs, orders(good,recipe,batches,labor_ticks), scan_failed, year_pending, ledger(initial/produced/inputs_consumed/pop_consumed/imported/exported/taxed/lost/recipe_batches/tax_assessed_q12/tax_collected_q12/tax_written_off_q12/tax_entries), stats(trade_units/trade_count/trade_value_q12/food_need_units/food_unmet_units/stockout_cycles), cycles_done`。`Market`（`econ/market.rs:168-205`）：`stock, target, floor, ceiling, desired, price, ema_price, anchor, supply, demand, confidence, exp_pb, act_pb, treasury, fee_paid, tariff_in, tariff_out`。
- **H**：`state_hash = fnv1a_64(snapshot_bytes())`（`:387-389`）。`snapshot_bytes`（`:287-385`）逐字段覆盖上述全部动态字段（含国库/价格/EMA/置信度/概率/订单/工人/账本/统计）。未含 `*_spec`（来自 `FREQ_TABLE` 的静态派生）。
- **W**：WSIM 重放可完整重建（确定性）；**C**：16B `EcoSection`（`seg.rs:1555-1600`）只存 `seed,tick,cycles_done` + 每聚落 `id,population,food,wood,stone,treasury,cycles_done` 7 项（`SettlementEco`, `:1536-1553`）——**丢失 Market/Worker/Order/Ledger/stats/价格/库存细分**，仅摘要级。
- **E**：`EconSystem::encode_state` = `snapshot_bytes`（`systems.rs:218-220`）；**无 `decode_state`**，且 `snapshot_bytes` 没有对应解码器。
- **缺口**：规范段 16B 严重有损；`EconSystem` 无解码；`snapshot_bytes` 未入 hash 的仅 specs（可接受）。

### 2.3 `LifeSystem` / `LifeState`（`life/mod.rs:260-305,1175-1400`）

- **字段**：`seed, cfg: LifeConfig, tick, roster: Roster, households: BTreeMap<u64,Household>, next_household_id, next_lineage_id, relations: RelGraph, moods, memories, health, events: Vec<LifeEvent>, deaths: Vec<DeathRecord>, archives: Vec<LifeArchive>, groups: Vec<GroupAgent>, extinct_lineages, cooldowns: BTreeMap<(u64,u8),u64>, stats: LifeStats, next_event_seq, eval_cursor, scratch_ids/scratch_households`。
  - `Person`（`life/roster.rs:222-300`）：`id, generation, alive, born_tick, died_tick, death_cause, sex, tier, where_, cell, home, settlement, presence, mother, father, partner, needs(7 项: hunger/energy/social/hygiene/recreation/shelter/safety), health_q12, mood, pregnant_until, postpartum_until, occupation(role/level/since), faith, lifespan_years, flags, last_life_tick, last_eval_tick, lod_hot_streak, lod_cold_streak`。
  - `Household`（`:387-420`）：`id, head, members, lineage, founded, origin, food_store, transit_until, dest_settlement, active`。
  - `LifeArchive`（`:422-463`）：`id, sex, born_tick, died_tick, cause, mother, father, partner, children, household, lineage, lifespan_years, importance`。
  - `Roster`（`:465-478`）：`slots(Vec<Slot{generation, person}>), free, id_to_slot, alive_set, next_id, alive_count, tier_counts`。
  - `MoodState`（`mood.rs:188-201`）：`base, thoughts[def/group/offset/age_ticks/duration_ticks/stack/stack_max], level, last_break, below[3], break_cd_until`；`Memory`（`:433-446`）：`kind, subject, tick, valence, strength, expires`；`HealthState`（`health.rs:364-385`）：`parts[4]{hp_q12,max_q12,flags}, conditions, wounds[part/kind/severity_q12/cause/bandaged], pain_q12, temp_q8, exposure_cold, exposure_hot, sick_until, disease, immunity`；`RelEdge`（`relations.rs:101-112`）：`to, kind, strength, interactions, last_tick`；`GroupAgent`（`roster.rs:689-700`）：`id, settlement, count, member_lo, composition[4], needs_avg[4], culture, faith, pos`。
- **H**：`state_hash`（`life/mod.rs:1175-1400`）覆盖 `seed`（hasher seed）、`tick`、`stats` 全 17 字段、**存活** persons 全部字段（含 needs 7 项、health_q12、mood、pregnant/postpartum、occupation、faith、lifespan、flags、last_life_tick、last_eval_tick、lod_hot/cold_streak、generation、where 完整变体、cell、home、settlement、presence、mother/father/partner）、households 全部、relations 全部边、moods 全部、memories 全部、health 全部、events、deaths、archives、extinct_lineages、cooldowns、next_event_seq、eval_cursor、next_household_id、next_lineage_id、groups、cfg 全字段（`hash_config`, `:1402-1447`）。
- **未入 H**：`Roster.next_id`（`roster.rs:470,496-498`）、`slots/free/id_to_slot`（派生索引）、死亡个体的槽位 `generation` 与 `death_cause`（死亡者已从 `slots` 移除，`remove()` `:662-675`；`state_hash` 只遍历 `alive_ids()`）、`scratch_*`（派生）。**关键**：`next_id` 决定后续 `PersonId`；槽位 `generation`/`free` 顺序决定复用槽位时新个体的 `Person.generation`（而 `generation` 入 hash！）→ 即使两状态当前 hash 相同，未来出生后也会分叉。
- **W**：WSIM 重放可精确重建（含 next_id/generation，因为从 tick 0 重放同一 spawn/remove 序列）。**C**：段 7 `LifeSection`（`seg.rs:995-1034`）只存 `next_household_id/next_lineage_id` + `PersonRecord`(107B) + `HouseholdRecord`；`PersonRecord`（`:821-970`）缺 `occupation`、`pregnant_until`、`postpartum_until`、`flags`、`last_eval_tick`、`lod_hot_streak`、`lod_cold_streak`、`death_cause`、`where_` 细节（Air altitude/Aboard/Inside）、`safety_q12` 单独字段（needs[8] 需核对映射）、**无 next_person_id**；段 8 `KinEdge`（`:1245-1256`）只有 `from,to,kind,flags,weight_q12`，缺 `strength` 精确值语义/`interactions`/`last_tick`；段 11 仅 `Cooldown{owner,kind,until}`（`life.cooldowns` 的 `(u64,u8)` 可映射，但需 kind 编码约定）；**moods/memories/health/events/deaths/archives/groups/extinct_lineages/stats/next_event_seq/eval_cursor/cfg 无规范段**。
- **E**：`LifeSystem` 未实现 `encode_state/decode_state`（`systems.rs:293-340`）。
- **缺口**：规范段 7/8/11 只能恢复"热列子集"，与 `LifeState::state_hash` 覆盖范围差距最大（计划 R2 明确点名）；`Roster.next_id` 是连 hash 都漏掉的隐蔽分叉源。

### 2.4 `PoliSystem` / `PoliWorld`（`poli/mod.rs:914-948,2057-2270`）

- **字段**：`seed, tick, config: PoliConfig, settlements: SettlementStore, realms: RealmStore, territory: TerritoryField, diplomacy: DiplomacyTable, cultures: CultureRegistry, faiths: FaithRegistry, migration: MigrationState, events: Vec<PoliEvent>, chronicle: Vec<ChronicleEntry>, life_events: Vec<LifeEvent>, territory_dirty, chronicled: usize`。
  - `Settlement`（`poli/settlement.rs:87-117`）：`id, name_idx, center, population, realm, culture, faith, resource_ref, founded, radius, target_radius, pressure_permille, abandoned_at`；`Realm`（`poli/realm.rs:44-63`）：`id, name_idx, capital, color_idx, culture, faith, treasury, founded, collapsed_at`；`Culture`（`culture.rs:52-61`）：`id, name_idx, parent, color_idx`；`Faith`（`:138-147`）：`id, name_idx, culture, fervor`；`Relation`（`diplomacy.rs:80-89`）：`kind, opinion, since_tick, treaty_until`；`War`（`:128-153`）：`id, attacker, defender, declared_at, phase, initial_attacker, initial_defender, attacker_strength, defender_strength, round, score, settled_at`；`Treaty`（`:157-170`）：`id, a, b, kind, since, until`；`InTransitGroup`（`migration.rs:74-91`）：`id, from, to, count, kind, depart_tick, arrive_tick, phase`。
- **H**：`state_hash`（`poli/mod.rs:2057-2270`）覆盖 `seed`（hasher seed）、`tick`、`config` 全字段、settlements 全字段+`next_id`、realms 全字段+`next_id`、territory cells+stats+`territory_dirty`、relations/wars/treaties/vassals/`next_war_id`/`next_treaty_id`、cultures 全字段+`next_id`、faiths 全字段+`next_id`、migration groups 全字段+`started_total/arrived_total/homeless_total/next_id`、`chronicle` 全字段、`life_events` 全字段；末尾只写 `events.len()`。
- **未入 H**：`events: Vec<PoliEvent>` 的**内容**（只写 len；而 `events` 是 `PoliWorld` 对外输出缓冲，长度变化会影响 hash，内容不参与）、`chronicled` 游标（`sync_chronicle` 已映射下标）、`PoliEvent` 内容、`PoliConfig` 已全。`events` 缓冲若不保存，恢复后 `events.len()` 不同会直接导致 `poli` state_hash 不一致（除非 restore 时重放或清空策略一致）。
- **W**：WSIM 重放可重建（`PoliWorld::step` 确定性，`SystemId::*` 流 + tick）。**C**：**无任何规范段**（16A 只有常量 `SUB_16A_REALM=1`，`seg.rs:153`，无记录类型/编解码/写出方；`WorldSection` 只处理 16B/16C）。`PoliSystem` 无 `encode_state/decode_state`（`systems.rs:378-420`）。
- **缺口**：PoliWorld 是规范段恢复的最大空洞（计划 R2 列为高/高）；16A 必须先定义 schema（或统一进新的 SimSystems 子区）。

### 2.5 `AiSystem` / `AiState`（`ai/step.rs:74-180,365-410`）

- **字段**：`AiState`：`seed, scorer: UtilityScorer(weights), actors: Vec<AiActor>, think_period, think_groups, rule_index, cooldowns: RuleCooldowns, board: JobBoard, pending_requests: Vec<ClaimRequest>, cursor_bucket, cursor, cursor_paused, stats: AiStepStats, macro_life: MacroLife`。
  - `AiActor`（`step.rs:74-115`）：`stable_id, pos, needs[6], tags, flags, effects, traits, age_ticks, dist, pack_size, in_water, is_night, event_arg, ctx: UtilityContext{current, cooldown_mask, diligence_q12, cred_q12, weight_mult_q12, bias_q12[8]}, cooldown_until[8], last_candidate, last_score, last_job, decisions`。
  - `JobBoard`（`claim.rs:302-310`）：`slots: Vec<Slot{pos,kind,state,holder,release_tick,respawn_tick,version,job,score,claimed_tick,claim_dist}>, buckets, occupied_buckets, free_count, actor_slot, waiting_since, stats: ClaimStats`。`ClaimRequest`（`:213-226`）：`actor, job, pos, slot, dist, score`。
  - `RuleCooldowns`（`rules.rs:1788-1791`）：`subjects: Vec<[CooldownSlot{rule,until}; 8]>, evictions`。
  - `MacroLife`（`ai/life.rs:586-593`）：`groups: Vec<GroupAgent>, fenwick, seed, pop0, ticks, totals: MacroTotals{sampled,applied,births,deaths,migrations,capped,counts[12]}`；`GroupAgent`（`:179-199`）：`id, settlement, count, member_lo, composition[4], needs_avg[4], culture, faith, pos`。
- **H**：`state_hash`（`step.rs:365-410`）覆盖 `seed, think_period, cursor_bucket, cursor, cursor_paused, stats 全 11 字段`；actors 只覆盖 `stable_id, needs[6], ctx.current, cooldown_until[8], last_candidate, last_score, last_job, decisions`；`rule_index.len`、`cooldowns.state_hash()`（覆盖 subjects+evictions，`rules.rs:1885-1896`）、`board.state_hash()`（`claim.rs:993-1023`：free_count、stats、slots 全字段、occupied_buckets；**不含 buckets/actor_slot/waiting_since**）、`pending_requests`（只写 actor/slot/score/pos.x/pos.y，**漏 job/dist**）、`macro_life.state_hash()`（`ai/life.rs:827-857`：seed/pop0/ticks/totals 全字段/fenwick.total/groups 的 id/count/composition/needs_avg/culture/faith/pos；漏 member_lo/settlement（静态）、Fenwick 内部树（可由 groups 重建））。
- **未入 H**：`AiActor` 的 `pos, tags, flags, effects, traits, age_ticks, dist, pack_size, in_water, is_night, event_arg, ctx.{cooldown_mask(派生), diligence_q12, cred_q12, weight_mult_q12, bias_q12}`；`scorer.weights`（静态默认，但无只读改写入口，仍属配置）；`think_groups`/`rule_index`（派生）；`JobBoard.buckets/actor_slot`（派生）、`waiting_since`（claim 时写入，影响后续 `wait` 评分）；`pending_requests.job/dist`；`macro_life.groups[].member_lo/settlement`（静态）、Fenwick 内部（派生）。
- **W**：WSIM 重放可精确重建（`AiState::new` 由 seed 确定性生成 actors/board/macro_life，随后按 tick 重放；`planning_phase_step` 只依赖 `(state, scheduler, tick, budget)`）。**C**：段 11 `JobsSection`（`seg.rs:1392-1425`）是通用 `JobRecord{id,kind,phase,priority,assignee,cell_x,cell_y,created_tick,deadline_tick}` + `Cooldown{owner,kind,until}`，**与 `AiState` 的 `JobBoard`/`RuleCooldowns`/`AiActor.cooldown_until` 没有映射**；`AiState` 无任何规范段。
- **E**：`AiSystem` 无 `encode_state/decode_state`（`systems.rs:472-503`）。
- **缺口**：hash 覆盖不足（actor 多数字段 + pending job/dist + waiting_since）→ 即使只比较 hash 也可能漏检漂移；规范段完全缺失；`MacroLife` 聚合仅靠 seed 派生可重建，但若 `macro_life.step` 被接线驱动则必须存档（当前 `planning_phase_step` 不驱动它）。

### 2.6 `StorySystem` / `StoryState`（`story/mod.rs:213-275,443-554`）

- **字段**：`seed, config: StoryConfig{log_min_importance, chronicle: ChronicleConfig, observer: ObservationConfig, sift: SiftConfig, ambient_period_ticks, chronicle_variant_count}, log: EventLog, chronicle: ChronicleIndex, scheduler: StoryScheduler, relations: RelationMap, observations: ObservationIndex, sift: SiftState, last_tick, total_events, total_compactions`。
  - `EventLog`（`story/event.rs:1863-1876`）：`segments, segment_capacity, len, last_event_id, last_tick, by_tick, by_actor, by_place, by_category, by_kind, children, state_hash`。`HistoryEvent`（`:1586-1619`）：`event_id, tick, kind, category, actors[4], actor_len, place, cause_event_id, importance, flags, tags, facts_hash, narrative_ref, text_key, args[4], arg_len`。
  - `StoryScheduler`（`story/causal.rs:99-102`）：`pending: BTreeMap<(due_tick,category,serial), ScheduledStoryEvent>, next_serial`；`ScheduledStoryEvent`（`:54-73`）：`due_tick, serial, kind, actors[4], actor_len, place, cause_event_id, origin, importance`。
  - `ChronicleIndex`（`story/chronicle.rs:346-358`）：`entries, pos, next_id, dedupe, by_actor, by_realm, by_place, by_category, by_scope, by_parent, archives`；`ChronicleEntry`（`:110-153`）：`id, event_id, tick, year, kind, category, tier, scope, place, actors[4], actor_len, parent_id, text_key, args[4], arg_len, auto, world, variant, faith, deity, era`。
  - `RelationMap`（`observer.rs:122-125`）：`kin, mentor`（BTreeMap<u64,BTreeSet<u64>>）；`ObservationIndex`（`:236-238`）：`rows: BTreeMap<u64, Vec<ObservationRow>>`；`SiftState`（`sift.rs:410-421`）：`cursor, cards: Vec<StoryCard>, runs, computed_at, threads_seen`；`StoryCard`（`:366-393`）：`card_id, thread_id, pattern_id, subject, event_ids, score, salience_q12, template_key, text, args, variant, created_tick, text_source`。
- **H**：`state_fingerprint`（`story/mod.rs:262-302`）覆盖 `seed, log.len, log.log_hash, last_event_id, chronicle.entries` 子集（id/event_id/tick/kind/tier/variant/auto/world/text_key/arg_len/args）、`scheduler.pending_len` + 每条 `(serial, due_tick, kind)`、`sift.cards` 的 `(card_id, score, created_tick)`、`observations.len`。`log.log_hash` 是 `facts_hash` 链（`event.rs:1798-1837` 覆盖 event_id/tick/kind/category/actors/place/cause/importance/flags/tags/args；**不含 narrative_ref/text_key**，设计如此）。
- **未入 H**：`config` 全字段（影响晋升/裁剪/sift/环境事件）；`scheduler` 的 `next_serial`、pending 的 `actors/actor_len/place/cause_event_id/origin/importance`（到期生成事件时直接使用！）；`relations` 全表；`observations` 内容（只 len）；`sift.cursor/runs/computed_at/threads_seen` 与 `StoryCard` 的 thread_id/subject/event_ids/salience_q12/template_key/variant 等；`ChronicleIndex.next_id/dedupe/archives` 及 `ChronicleEntry` 的 `category/scope/place/actors/actor_len/parent_id/faith/deity/era`；`last_tick/total_events/total_compactions`。
- **W**：WSIM 重放可重建（`tick_story` 确定性；`scheduler`/`sift`/`chronicle` 全部随 tick 推进重建）。**C**：段 14 `EventRecord`（44B，`seg.rs:2061-2110`）只含 `id,tick,kind(u16),flags(u16),actor,target,value(i64)`，无法表达 `HistoryEvent` 全字段；`StoryState` 其余字段无规范段；`StorySystem` 无 encode/decode（`systems.rs:533-565`）。
- **缺口**：调度器 pending 完整载荷与 `relations`/`observations`/`sift`/`chronicle` 元数据不在 hash 也不在规范段；若恢复仅靠段 14，`state_fingerprint` 必不一致，且未来调度事件会退化（丢失 actors/place/cause/importance）。

### 2.7 `WeatherSystem` / `Weather` + `HazardTable`（`wx/weather.rs:165-360,524-600,1873-1935`；`wx/hazard.rs:257-390,511-575,1818-1990`）

- **字段**：
  - `Weather`：`seed, width, height, chunks_x, chunks_y, state: WeatherState, cells: Vec<WeatherCell>, snow_pack: SnowPack, covered, covered_active, covered_dormant, next_id, counters: WeatherCounters, covered_dirty, melt_cursor, scratch`。
    - `WeatherState`：`kind, left, epoch, cloud, precip, storm, fog, air_temp_c, wind_dir_deg, wind_mps, aerosol, manual, lightning_cd`。
    - `WeatherCell`：`id, kind, cx, cy, cx_q, cy_q, r, intensity, age, ttl, vx, vy, source, last_cue_epoch`。
  - `HazardTable`：`seed, width, height, limits: HazardLimits, list: Vec<Hazard>, flood: BTreeMap<Cell,FloodCell>, lava, ground_mods, snow_pack, next_id, zone_seq, budget: BudgetGuard, budget_exceeded, deferred_total, ended_total, cancelled_total, refused_total, cells_processed_total, scratch`。
    - `Hazard`：`id, kind, phase, cell, radius, age, ttl, seq, strength, strength_peak, origin, salt, data: HazardData(12 变体), phase_left, warn_ticks, active_ticks, affected_cells`；`FloodCell{depth_dm,ttl,source}`, `LavaCell{heat,owner}`, `GroundModCell{kind,until_season}`。
- **H**：`WeatherSystem::state_hash` = `mix64(hash_weather ^ hash_hazards.rotate_left(29) ^ 常量)`（`systems.rs:642-647`）。`hash_weather_into`（`weather.rs:1873-1928`）覆盖 `width/height, WeatherState 全字段, next_id, cells 全字段（cx/cy 为 cx_q/cy_q 派生，按 cx_q/cy_q 哈希）, snow_pack 非零格`；`seed` 经 hasher seed 进入。`hash_hazards_into`（`hazard.rs:1818-1878`）覆盖 `width/height, next_id, zone_seq, list 全字段, flood/lava/ground_mods/snow_pack 全项`；`seed` 经 hasher seed 进入。
- **未入 H**：`Weather.counters`（11 个计数）、`covered/covered_active/covered_dormant/covered_dirty`（派生缓存）、`melt_cursor`（明确注释为派生扫描游标，`weather.rs:1871`）、`scratch`；`HazardTable.limits`（配置，当前静态默认）、`budget`（每 tick 重置）、`budget_exceeded/deferred_total/ended_total/cancelled_total/refused_total/cells_processed_total`（诊断计数）、`scratch`。
- **W**：WSIM 重放可重建。**C**：16C `WeatherSection`（`seg.rs:1707-1790`）字段：`seed,tick,current_kind,season,next_change_tick,cells(WeatherCell{cx,cy,kind,intensity,until_tick}),hazards(HazardRecord{id,kind,x,y,radius,start_tick,end_tick}),scheduled(ScheduledOpRecord{due_tick,category,serial,payload})`。**严重有损**：Weather 只存 `current_kind`（丢 `left/epoch/cloud/precip/storm/fog/air_temp_c/wind_dir_deg/wind_mps/aerosol/manual/lightning_cd`）；WeatherCell 只存 5 项（丢 `cx_q/cy_q/r/age/ttl/vx/vy/source/last_cue_epoch`）；Hazard 只存 7 项（丢 `phase/cell.layer/age/ttl/seq/strength/strength_peak/origin/salt/data/phase_left/warn_ticks/active_ticks/affected_cells`）；无 `snow_pack/flood/lava/ground_mods/next_id/zone_seq`；`season` 是 `tick` 派生（`weather.rs:105`），`next_change_tick` 与 `state.left` 语义不同（剩余 vs 绝对）；`ScheduledOpRecord` **缺 `kind`**（`timewheel::ScheduledOp` 有 `kind`，`timewheel.rs:51-62`）→ 无法还原 `AUTO_SAVE` 等事件种类。
- **E**：`WeatherSystem` 无 `encode_state/decode_state`（`systems.rs:611-648`）。
- **缺口**：16C 不能作为 DA-06 精确恢复来源；`Weather`/`HazardTable` 全量需新子区（或扩展 16C 到全字段）。

### 2.8 `FaunaSystem` / `FaunaState`（**未注册进 `SimSession`**；`fauna/state.rs:627-660,1055-1162`；`fauna/system.rs:26-133`）

- **字段**：`FaunaState`：`seed, cfg: FaunaConfig{max_fauna,species_cap,max_entries_per_tick,max_pending_events}, species: FaunaSpeciesTable, width, height, tick, slice_cursor, entries: Vec<Option<FaunaEntry>>, id_to_slot, free, next_id, alive_count, species_counts, events: Vec<FaunaEvent>, stats: FaunaStats(16 计数), spatial, spatial_valid, scratch_order`。`FaunaEntry`（`:342-380`）：`id, species, pos, facing, hp, age_ticks, needs{hunger,energy}, state, action, reason, target, target_cell, breed_cd, attack_cd, move_acc, scan_cd, last_event, last_event_tick, last_chunk`。`FaunaSpeciesDef`（`species.rs:113-166`）：`id, name, diet, locomotion, speed, max_hp, max_age_ticks, adult_age_ticks, hunger_rate, energy_rate, move_energy_cost, eat_gain, forage_threshold, forage_exit, rest_energy_enter, rest_energy_exit, rest_recover, breed_energy_min, breed_hunger_max, breed_cooldown, breed_cost_energy, detect_radius, hunt_damage, attack_period, graze_amount, prey`。`FaunaSystem`（`system.rs:26-31`）：`state, total_events, last_events`。
- **H**：`FaunaSystem::state_hash` = `mix64(state.state_hash() ^ total_events*const)`（`system.rs:108-110`）；`FaunaState::state_hash`（`state.rs:1055-1160`）覆盖 `seed`（hasher seed）、`tick, alive_count, next_id, slice_cursor, entries.len`、每个 entry 全字段、cfg 全字段、stats 全 16 字段、**待 drain 的 `events` 队列全字段**、species 表全 26 字段（含 prey）。未入：`spatial/spatial_valid/scratch_order/species_counts/id_to_slot/free`（派生）；`FaunaSystem.last_events`（瞬态，每次 step 覆盖；`total_events` 入 hash）。
- **W/C/E**：**未注册**（`host.rs:520-547,624-700` 只注册 6 个系统）；WSIM 重放不会重建它；`FaunaSystem` 无 `as_any/as_any_mut/encode_state/decode_state`（`system.rs:81-133` 只实现 `name/phase/order/step/state_hash/snapshot_entities/population/event_count`）；16G 只有 tag 常量，无 schema。`from_bootstrapped` 仅把 `InitialFauna` 存到 `bootstrap_fauna: Option<InitialFauna>`（`host.rs:377-379,771`），**不入 hash/不入 WSIM**；`behaviors.rs:1696-1715` 是测试里手动 `fauna_system_from_initial_fauna` + `register_system` 才接入。
- **缺口**：一旦按 T5 注册，现有 WSIM 保存/恢复会丢全部动物（`restore_from_bytes` 的 `SimSession::new` 不含 fauna；`expected_world_hash` 必不符或静默丢失）；需 16G 全量 + `as_any` + `encode/decode` + `from_bootstrapped` 自动注册（或显式持久化 `bootstrap_fauna`）。

### 2.9 `PowerRuntime` / `PowerState`（**未接线进 `SimSession`**；`powers/runtime.rs:335-363,1451-1528`；`powers/state.rs:44-60,127-163`）

- **字段**：`PowerState`：`last_used: BTreeMap<PowerId,Tick>, charges, charge_ready, favor: BTreeMap<FaithId,i16>, cost_mode, last_auto`。`PowerRuntime`：`seed, map: WorldMap, edit: EditState, power_state: PowerState, registry: PowerRegistry, hazards: Vec<HazardRecord>, weather: Vec<WeatherRecord>, entities: Vec<PowerEntity>, facts: Vec<PowerFact>, receipts: Vec<Receipt>, history: Vec<UndoEntry>, control: SimControl, story: Option<StoryState>, story_errors, tick, epoch, last_seq, active_seq, next_hazard_id, next_weather_id, next_entity_id, world_id, released_entities, last_preview, edit_errors`。
  - `UndoEntry`（`:170-185`）：`seq, power, center, terrain: Vec<(Cell,TerrainBase)>, created_hazards, created_weather, created_entities, released_delta, removed_hazards, prev_last_used, prev_charges, prev_charge_ready, prev_favor`。
  - `HazardRecord`：`id, kind, center, radius, expire_tick, strength, source_seq`；`WeatherRecord`：`id, kind, center, radius, expire_tick, intensity, source_seq`；`PowerEntity`：`id, kind, pos, hp_q, max_hp_q, age, modifiers(kind,until_tick,source_seq)`；`PowerFact`：`tick, seq, power, kind, center, affected, reason`。
- **H**：`PowerState::state_fingerprint`（`state.rs:127-163`）覆盖全 6 字段。`PowerRuntime::state_fingerprint`（`runtime.rs:1451-1528`）覆盖 `tick, last_seq, epoch, power_state, released_entities, map 尺寸+全图 12 列, hazards 全字段, weather 全字段, entities 全字段, facts 全字段`。**未入 H**：`seed`、`registry`（可配置）、`history`（撤销栈！）、`control: SimControl`（设计上不入 hash）、`story`、`story_errors`、`active_seq`、`next_hazard_id/next_weather_id/next_entity_id`（ID 分配计数器）、`world_id`、`last_preview`、`edit_errors`、`edit: EditState`（revision/log/pending_hydro）、`receipts`。
- **W/C/E**：`PowerRuntime` 不是 `SimSystem`，未接入 `SimSession`（`host.rs` 只以 `pending_powers` + `apply_world_command` 仅写 `moist` 占位；`tick.rs:430-476`）；无 `encode_state/decode_state`；16H 只有 tag 常量，无 schema。`PowerState` 冷却/favor 也未被任何保存路径覆盖。
- **缺口**：T6 接线后必须存 `PowerState` 全量（冷却/充能/favor/cost_mode/last_auto）+ `PowerRuntime` 运行时表（hazards/weather/entities/facts）+ 撤销栈 `history` + ID 计数器 `next_*` + `last_seq/active_seq/epoch/world_id` + `edit`（若使用）。注意 `PowerRuntime` 自带的 `WorldMap` 与 `SimSession.world` 是两份世界（计划 T6a 需借用化）；若解耦后 `hazards/weather` 应改由 `wx` 单一权威表承载，避免 16C 与 16H 双份。

### 2.10 `EcoState`（`wb_world::ecol`，**未接线进 `SimSession`**）与 `WorldMap.eco`（`EcoLayer`）

- **字段**：`EcoState`（`wb_world/src/ecol/fauna.rs:280-339`）：`cfg, width, height, regions_x, regions_y, spp_cap, species, traits, generation, parent, alive, pop, suit_sum, plant_food_q10, summaries, slow: PftSlowLayer{npp_q12,pft,climate_temp,climate_moist,climate_biome}, target_veg, veg, regen_rate, regen_accum, recover_init, recover_pending, region_target_stock, month_cursor, relax_cursor, slow_region_cursor, recover_cursor, stats, tick`。`WorldMap.eco: EcoLayer`（`grid.rs:108-120`）存 `grazed/recover/aux`（64×64 块稀疏）。
- **H**：`EcoState::state_hash(map)`（`ecol/fauna.rs:1700-1885`）覆盖 cfg、tick、尺寸、species/traits/generation/parent/alive、pop/suit_sum/plant_food_q10、summaries、`target_veg`/`veg`/`regen_accum`/`regen_rate`/`recover_init`/`recover_pending`/`region_target_stock`、slow 层全部、4 个游标、stats、`map.eco().grazed/recover` 全图。**未入**：`EcoLayer.aux`（若未来使用）、`EcoLayer` 分配位图（设计不入）、`WorldMap` chunk 元数据。**注意：任务书点名的「Eco 冷层 veg/target_veg」在 `EcoState::state_hash` 中已覆盖**，但 `EcoState` 本身未接入 `SimSession`，且 `WorldMap.eco` 不在 `SimSession::terrain_digest` 与 `terrain()` 中；`wb_world::hash::world_layer_hash` 覆盖 `grazed/recover/aux` 但不含 `EcoState` 的 `veg/target_veg` 侧表。
- **W/C/E**：`SimSession` 未调用 `ecol::step_ecology`（`git grep ecol` 在 `wb_sim` 无引用）；无规范段；无 `encode/decode`。若未来接入，需在 16F/新子区存 `EcoState` 全量（`veg/target_veg` 每格 1B×2、pop 表等，体积需评估 1024²：2 MiB 侧表 + 区域表）。

### 2.11 `SimChronicle`（派生视图，`chronicle.rs:284-299`）

- 字段：`templates, names, config, by_id, order, by_actor, chronicle_entries, story_cards, last_ingested, log_cursor, log_sparse, power_names`。
- **设计明确不入 hash/存档**（`chronicle.rs:42-43`），`restore_from_bytes` 末尾用 `chronicle_from_story` 重建（`host.rs:1330-1336`），`chronicle_from_story` 只调 `ingest_story`（`chronicle.rs:925-929`），`ingest_story` 会 ingest log + chronicle index + story cards。风险：`names`（`register_name` 姓名表）、`templates` 覆盖、`power_names` 若运行时注册过，读档后丢失（仅展示文本，不影响 hash/行为）。可接受但应在 T2 文档登记为「派生/展示，不入档」。

---

## §3 恢复完整性矩阵

> 说明：H = 当前 `state_hash` 覆盖；W = WSIM 回放可恢复（仅 `SimSession::new` 路径）；C = 规范段可精确恢复（main 实际无 `SimSession` 写出）；E = `encode/decode_state`。等级：**P0** = 直接破坏 DA-06/存档可用性；**P1** = 恢复后行为漂移或必须重放/丢数据；**P2** = 仅诊断/派生/低影响。

| 系统/容器 | H | W（WSIM） | C（规范段，main 现状） | E（encode/decode） | 缺口等级 | 主要缺口 |
|---|---|---|---|---|---|---|
| `SimSession` 宿主（config/clock/commands/wheel/stats/bootstrap/edit） | 部分（seed/tick/epoch/revision/meta/terrain） | 部分（config/clock/epoch/seq/pending/powers/控制；**无 wheel/stats/bootstrap/edit/自定义系统**） | 仅 16 WSIM + 18A/18D；段 5/6 默认 0 | — | **P0** | `from_bootstrapped` 不可恢复；wheel/next_auto_seq/pending 不在 hash；非 Power 命令保存失败；段 5/6 写默认值 |
| `WorldMap` 热层 | ✔（`terrain_digest` 12 列） | ✔（重放/18A） | 18A ✔ | — | P1 | `terrain_digest` ≠ `world_layer_hash`（域不同、无 EcoLayer）；WBH2 需换 |
| `WorldMap.eco`（`EcoLayer` grazed/recover/aux） | ✗（SimSession hash） | ✗（`terrain()` warm 空） | 18B 未写 | — | **P0/P1** | 恢复后生态暖层丢失；`world_layer_hash` 覆盖但未接入 |
| `EconState` | ✔ 全动态（FNV） | ✔ | 16B 仅 7 项/聚落（严重有损） | encode ✔（snapshot_bytes）/decode ✗ | **P1** | 16B 非精确恢复；无解码器 |
| `LifeState` | 近全（漏 `Roster.next_id`/死亡槽位） | ✔ | 7/8/11 仅子集（缺 moods/memories/health/relations 全量/events/deaths/archives/groups/cooldowns 全量/stats/next_event_seq/eval_cursor/cfg） | ✗ | **P0/P1** | 规范段恢复 `state_hash` 必不一致；`next_id`/generation 分叉 |
| `PoliWorld` | 近全（漏 `events` 内容、`chronicled`） | ✔ | **无**（16A 仅常量） | ✗ | **P0** | 规范段完全缺失；`events` len 入 hash 导致恢复不一致 |
| `AiState` | 部分（漏 actor 多数字段/pending job/dist/waiting_since/weights） | ✔ | 11 无映射 | ✗ | **P1** | hash 漏检；规范段缺失 |
| `StoryState` | 部分（漏 config/scheduler 完整载荷/relations/observations 内容/sift 游标/chronicle 元数据/archives） | ✔ | 14 仅 44B 最小记录 | ✗ | **P0/P1** | 规范段恢复 `state_fingerprint` 必不一致；调度/故事卡退化 |
| `Weather` + `HazardTable` | 权威字段近全（漏 counters/melt_cursor/limits/budget） | ✔ | 16C 严重有损（缺全字段/snow/flood/lava/ground_mods/next_id） | ✗ | **P0/P1** | 16C 不能精确恢复；`ScheduledOpRecord` 缺 `kind` |
| `FaunaState` / `FaunaSystem` | 全权威字段（未注册） | ✗（未注册；bootstrap_fauna 丢） | 16G 仅常量 | ✗（且无 as_any） | **P0（T5 后）** | 未注册/无快照；动物丢失 |
| `PowerRuntime` / `PowerState` | PowerState 全；Runtime 漏 `next_*_id/history/edit/receipts/active_seq/world_id/story` | ✗（未接线） | 16H 仅常量 | ✗ | **P0（T6 后）** | 冷却/favor/撤销栈/ID 计数器丢失 |
| `EcoState`（ecol） | 全（含 veg/target_veg，未接线） | ✗ | 无 | ✗ | **P1（接线后 P0）** | 无快照；`veg/target_veg` 侧表大 |
| `SimChronicle` | 派生 | 由 StoryState 重建 | — | — | P2 | 姓名表/模板覆盖/`power_names` 丢失（仅展示） |
| `EditState` | ✗ | ✗ | 无 | — | P1（使用后） | revision/log/pending_hydro 未持久化 |
| `CommandQueue` | ✗（pending 不入 hash，测试显式约定） | pending ✔；`duplicates/invalidations/applied_through` 部分 | 段 5 seq 未写 | — | P1 | 待处理命令/seq/highwater 必须入 16F/段 6 |
| `TimingWheel` | ✗ | ✗ | 16C scheduled 未写且缺 `kind` | — | **P0** | 时间轮待触发队列丢失（AUTO_SAVE 等） |
| `MacroLife`（AiState 内） | ✔（总量/组字段；漏静态/派生） | ✔（seed 重建） | 无 | ✗ | P2 | 若未来 `step` 被驱动需存档 |

---

## §4 Top 缺口清单（按影响排序）

**G1（P0）`from_bootstrapped` 会话不可保存/恢复。**
`restore_from_bytes` 固定 `SimSession::new(config)` 重建（`host.rs:1254-1262`），而 bootstrap 注入的 `life/ai/story/econ/wheel` 与 `bootstrap_fauna` 不在 WSIM 载荷中（`session/save.rs:47-67,350-408`），也不在 `from_bootstrapped` 之后被序列化（`host.rs:624-785`）。重放后 `expected_world_hash` 必不符 → 拒载。T3 若把 `SessionDriver::new_session` 切到 bootstrap，则 V0 存档主路径立刻失效。
**证据**：`host.rs:624-785,1210-1340`；`session/save.rs:350-408`；`ports.rs:314-359`。

**G2（P0）规范段恢复路径在 `SimSession` 上不存在。**
`SimSession` 只写段 16 WSIM；段 5/6 由 `WbsvCodec` 填默认 0；段 7/8/11/14 空占位；16B/16C 未写；18B 未写；16F/16G/16H 无 schema/编码器；16E 是 `WBRU` 规则而非 `SimSystems`；`SimSystem` 只有 `EconSystem::encode_state` 且**没有任何 `decode_state`**。
**证据**：`ports.rs:230-288`；`session_io.rs:508-628,549-590`；`seg.rs:153-167,1927-2040`；`systems.rs:74-112,189-660`；`git grep "fn decode_state"` 仅 trait 默认。

**G3（P0）`PoliWorld` 全量无规范段/无编码。**
16A 仅常量（`seg.rs:153`），`WorldSection` 不解析 16A；`PoliWorld::state_hash` 含 `events.len()` 但 `events` 内容不保存；`chronicled` 未保存；`PoliSystem` 无 `encode_state/decode_state`。仅靠规范段恢复必不一致。
**证据**：`poli/mod.rs:914-948,2057-2270`；`seg.rs:153,2002-2040`；`systems.rs:378-420`。

**G4（P0）时间轮 `wheel` 与命令队列/序号未入任何保存（且 hash 不覆盖）。**
`TimingWheel` 无 pending 枚举 API（`timewheel.rs:166-245`）；WSIM 不存 wheel；16C `ScheduledOpRecord` 缺 `kind`（`seg.rs:1694-1703`）；`next_auto_seq`/pending 命令不在 `compute_state_hash`（`host.rs:1151-1207`）；`CommandQueue.duplicates/invalidations` 不存。`from_bootstrapped` 的 AUTO_SAVE 预约（`bootstrap.rs:1561-1569`）读档后全部丢失。
**证据**：`timewheel.rs:51-62,143-158,166-245`；`host.rs:1137-1207`；`tick.rs:300-372`；`bootstrap.rs:1561-1569`。

**G5（P0，T5 接线后立即暴露）`FaunaSystem` 未注册、无 16G 快照、无 `as_any/encode/decode`；`bootstrap_fauna` 不入档。**
**证据**：`fauna/system.rs:26-133`；`fauna/state.rs:627-660,1055-1160`；`host.rs:520-547,624-700,377-379`；`seg.rs:165`。

**G6（P0，T6 接线后立即暴露）`PowerRuntime` 未接线、无 16H 快照；`PowerState` 冷却/充能/favor 与撤销栈/ID 计数器无保存；`PowerRuntime` 自带世界与 `SimSession.world` 双份。**
**证据**：`powers/runtime.rs:335-363,1451-1528`；`powers/state.rs:44-60,127-163`；`host.rs:977-1010,1290-1330`；`tick.rs:430-476`；`seg.rs:167`。

**G7（P1）`LifeState` 规范段子集远小于 `state_hash`，且 `state_hash` 漏 `Roster.next_id`/死亡槽位 generation。**
段 7 `PersonRecord` 缺 occupation/pregnant/postpartum/flags/last_eval_tick/lod streaks/where 细节；段 8 `KinEdge` 缺 `interactions/last_tick` 与 strength 精确语义；无 moods/memories/health/events/deaths/archives/groups/cooldowns 全量/cfg/stats/next_event_seq/eval_cursor；`next_person_id` 不在段 7。`Roster::spawn` 的 `free.pop()` 槽位顺序与 generation 影响未来 `Person.generation`（入 hash）。
**证据**：`life/mod.rs:260-305,1175-1400`；`life/roster.rs:222-300,465-478,496-540,662-675`；`seg.rs:821-1034,1245-1256`。

**G8（P1）`AiState` hash 漏字段 + 规范段完全缺失。**
`AiActor.pos/tags/flags/effects/traits/age_ticks/dist/pack_size/in_water/is_night/event_arg/ctx.diligence/cred/weight_mult/bias` 未入 hash；`ClaimRequest.job/dist` 未入 hash；`JobBoard.waiting_since` 未入 hash（影响后续 claim wait 评分）；`scorer.weights` 未入 hash；段 11 与 `JobBoard/RuleCooldowns` 无映射；`MacroLife` 仅靠 seed 重建。
**证据**：`ai/step.rs:74-115,152-180,365-410`；`ai/claim.rs:213-226,302-310,993-1023`；`ai/rules.rs:1788-1791,1885-1896`；`ai/life.rs:586-593,827-857`。

**G9（P1）`StoryState` 指纹漏调度器完整载荷/relations/observations/sift/chronicle 元数据/config；段 14 仅最小 44B。**
**证据**：`story/mod.rs:213-275,262-302`；`story/event.rs:1586-1619,1798-1837,1863-1876`；`story/causal.rs:54-73,99-102`；`story/chronicle.rs:110-153,346-358`；`story/observer.rs:122-125,236-238`；`story/sift.rs:366-393,410-421`；`seg.rs:2061-2110`。

**G10（P1）`Weather/Hazard` 16C 严重有损；`ScheduledOpRecord` 缺 `kind`。**
**证据**：`wx/weather.rs:165-360,524-600,1873-1935`；`wx/hazard.rs:257-390,511-575,1818-1990`；`seg.rs:1660-1790,1694-1703`；`timewheel.rs:51-62`。

**G11（P1）`EcoLayer` 不入 `SimSession` hash/保存；`EcoState` 未接线无快照。**
**证据**：`host.rs:1378-1400`；`ports.rs:261-287`；`grid.rs:108-120`；`wb_world/src/hash/world.rs:145-190`；`ecol/fauna.rs:280-339,1700-1885`。

**G12（P1）非 Power `CommandKind` 保存失败；`command_log` 一旦含控制/Undo 命令 `save_bytes` 返回 `Decode` 错误。**
**证据**：`session/save.rs:318-348`；`wb_api/src/command.rs:196-227`；`host.rs:977-1010`；`tick.rs:344-372,430-476`。

**G13（P2）`EconState::encode_state` 无解码器；16E `RulesSection` 无生产写出/消费；`SessionState` 夹具与 `SimSession` 映射未建立。**
**证据**：`systems.rs:218-220`；`econ/state.rs:287-389`；`seg.rs:1927-1996`；`session_io/state.rs:52-120,649-695`。

**G14（P2）会话级诊断/派生字段未定义策略**：`stats`、`hook_intents`、`view_state.last_delta`、`session_events`、`SimChronicle.names/templates/power_names`、`EconState` specs、`PoliWorld.chronicled`、`FaunaSystem.last_events`、`Weather.counters/melt_cursor`、`HazardTable` 计数器。需在 T2 文档逐项标注「不入 hash/不入档（派生/诊断）」或「入 16F」。

---

## §5 对 T2 / T5 的具体建议

### 5.1 先裁决子区编号（消除 16E 冲突）

- T1 的 `SUB_16E_RULES=5` 已被 `RulesSection`（`WBRU`）占用（`seg.rs:161,1927-1996`），**不要**把计划中的 `SUB_16E_SIM_SYSTEMS` 复用到 tag 5。建议新增 `SUB_16I_SIM_SYSTEMS = 9`（或 16F 内的二级 TLV），并明确：16B/16C 保持「互操作/审计摘要」定位，16I/16F/16G/16H 承担「DA-06 精确恢复」。16F/16G/16H 目前只有常量，需要补记录结构 + `encode/decode` + 上限/排序/版本/魔数校验（与 16B/16C 同级严格度）。

### 5.2 必须进 16F（`SUB_16F_SIM_RUNTIME`）的字段

1. `SimConfig` 全 9 字段 + `SessionConfig.mode` + `content_hash/rule_hash`（或明确由段 2–4 提供）+ `meta.gen_version/gen_t/style`。
2. `revision`、`next_auto_seq`、`applied_through`（`CommandQueue` 水位）、`epoch`、`tick`（与段 5 交叉校验）。
3. `command_log`：扩展 `put_command/get_command` 覆盖 `CommandKind` 全 15 变体（至少 `Power/Pause/Step/Speed/Undo/SwitchWorld/AutoSave/RecordReplay/SetReplayMarker`；`Player/Mod/Narrative/Net/Load/Export` 按语义编码或显式拒绝并保证不会入日志）；`applied_seq_order` 可派生但建议存（体积小）。
4. `pending` 命令（`CommandQueue::pending_snapshot`，按 seq 升序；注意 `restore_pending` 允许 `seq <= applied_through` 的未来命令，必须保留该语义）。
5. `pending_powers`（`PowerHost::apply_power` 暂存队列）。
6. **时间轮**：给 `TimingWheel` 增加 `iter_pending()`（遍历 buckets + overflow，过滤 `cancelled`）或 `snapshot_ops()`；16F 存 `ScheduledOp{due_tick, category, serial, kind, payload}`（**必须含 `kind`**，修 `ScheduledOpRecord` 缺字段问题）+ `next_serial` + `popped_through`（+ `cancelled` 可选）；读档重建 buckets/overflow。
7. `view_state.seq`、`speed`、`paused`、`step_pending`、`phase`。
8. `stats`（可选；若追求 DA-06 含遥测则全存，至少 `commands_applied/duplicate_commands/system_errors/wheel_events/deferred`）。
9. `hook_intents`（若宿主依赖；否则明确清空策略）。
10. `edit: EditState`（`revision/log/pending_hydro`；当前未用，但 `SimSession` 持有，建议预留或明确不持久化）。
11. `bootstrap_fauna`/`bootstrap_report`：T5 后改为 FaunaSystem 16G；`bootstrap_report` 仅展示/诊断，可不入档但需文档说明。
12. **已注册系统名单**：`system_names()`（至少区分内置 6 + `fauna` + 自定义；自定义系统无法通用序列化，读档遇到未知系统应显式报错而非静默丢弃）。

### 5.3 必须进 16G（`SUB_16G_FAUNA`）的字段（T5）

- `FaunaState` 全量：`seed, cfg 全 4 字段, width, height, tick, slice_cursor, next_id, alive_count, entries(sorted by id) 全字段, stats 全 16 计数, events 队列（若有未 drain 事件）, species 表（26 字段/物种；或 content 物种表哈希 + 内置表版本，但为 DA-06 精确建议直接存）, species_counts`（可校验重建）。
- 派生不存：`spatial/spatial_valid/scratch_order/id_to_slot/free`（读档按 entries 重建空间索引；`free` 可由 entries 槽位重建，`id_to_slot` 同理）。
- `FaunaSystem.total_events`（因 `FaunaSystem::state_hash` 含它）；`last_events` 明确为瞬态（不入 hash/档）。
- 给 `FaunaSystem` 实现 `as_any/as_any_mut/encode_state/decode_state`；`from_bootstrapped` 直接用 `v005::fauna_system_from_initial_fauna` 注册 `FaunaSystem`（或至少在 16G 保存 `InitialFauna` 并在 restore 时重建）；`from_gen_output`/`SimSession::new` 默认是否注册空 `FaunaSystem` 需主进程裁决（影响所有既有 hash 金值，建议 T5 一次性重录）。
- 事件桥：`FaunaSystem::last_events` 写 `EventLog`（`append_fauna_events`）若在 tick 内调用，读档后事件日志由段 14/16I 恢复，无需单独存 `last_events`。

### 5.4 必须进 16H（`SUB_16H_POWERS`）的字段（T6）

- `PowerState` 全量：`last_used, charges, charge_ready, favor, cost_mode, last_auto`（`PowerState::state_fingerprint` 已覆盖，照搬排序编码）。
- `PowerRuntime` 持久字段：`tick, epoch, last_seq, active_seq, world_id, released_entities, next_hazard_id, next_weather_id, next_entity_id, facts（全字段）, hazards/weather/entities（全字段；若 T6 解耦后改由 `wx` 单一权威表承载，则此处不重复存，改由 16C 扩展/16I 存 `wx`）, history: Vec<UndoEntry>（撤销栈，含 terrain 快照；体积需评估并设上限）, control: SimControl（是否入档由主进程裁决；`SimControl` 文档目前写"不进 world_hash/存档"，若读档后需保留暂停/倍速/回放标记则需存）, edit（若使用）, receipts（可清空/诊断）`。
- 注意 `PowerRuntime.state_fingerprint` 应补上 `next_*_id/history/edit/active_seq/world_id` 等影响未来行为的字段（至少 `next_*_id` 与 `history.len()`/内容），否则 `Undo`/后续 `spawn` 的 ID 分叉不会被 hash 捕获。

### 5.5 规范段（5/6/7/8/11/14/16B/16C/18）要么扩成精确，要么明确定位为摘要

- **段 5**：写真实 `tick, epoch, seq, world_seed`。`seq` 语义建议 = `applied_through`（或 `next_auto_seq-1`，需与 `WorldMeta.seq` 及 WBH2 `clock_ids.seq` 统一；当前 `world_meta_of` 用 `applied_through`，`WSIM` 存 `next_auto_seq`，两者不同，必须裁决）。
- **段 6**：写真实 13 域高水位：`person = life.roster.id_highwater()`（`Roster::id_highwater` 已有，`roster.rs:625-627`；或 `next_id-1`），`agent = fauna.next_id-1`（或 `next_id`，约定一致），`item/build/motion/narrative/mod_cmd_seq` 按实际 owner，`job` = AI JobBoard 最大 id/next_id，`event = story.log.last_event_id().raw()`，`settlement` = `poli.settlements.next_id()-1`（注意 Econ 0 基/1 基），`realm = poli.realms.next_id()-1`，`hazard = HazardTable.next_id-1`，`weather = Weather.next_id-1`。与 WBH2 `WorldHashClockIds.highwater` 共用同一函数。
- **段 7**：至少补 `next_person_id`（或明确取高水位[0]）、`PersonRecord` 缺失字段（occupation/pregnant_until/postpartum_until/flags/last_eval_tick/lod_hot/cold_streak/where 细节/death_cause）；moods/memories/health/relations 全量/events/deaths/archives/groups/cooldowns/cfg/stats/next_event_seq/eval_cursor 若不走 16I，则需扩展 7/8/11 或新增子区。
- **段 8**：`KinEdge` 需能表达 `RelEdge{to,kind,strength,interactions,last_tick}`（现 20B 只有 from/to/kind/flags/weight_q12）；建议 16I 存 `RelGraph` 全量，8 保留摘要。
- **段 11**：定义 `AiState`（JobBoard/RuleCooldowns/AiActor.cooldown_until/pending_requests/cursor）映射，或 16I 全量；`Cooldown` 域常量已预留 `COOLDOWN_DOMAIN_LIFE/POWER/OTHER`（`seg.rs:194-201`）。
- **段 14**：`EventRecord` 44B 不含 `place/args/actors/cause/importance/flags/tags/category/narrative_ref/text_key`；建议 16I 存 `StoryState` 全量（或扩展 14 子区），14 保留 canonical facts_bytes 供 WBH2。
- **16B**：若要跨版本/工具精确恢复，扩展到 `Market/Worker/Order/Ledger/stats`；否则明确 16B 为摘要，精确来源 16I/16F。
- **16C**：扩展为 `WeatherState` 全 13 字段 + `WeatherCell` 全 15 字段 + `Hazard` 全 20 字段 + `snow_pack/flood/lava/ground_mods/next_id/zone_seq`；修 `ScheduledOpRecord` 增 `kind`；`next_change_tick` 与 `left` 二选一并文档化；`season` 标注派生。
- **段 18**：`SimSession::terrain()` 必须返回 `warm = wb_save::terrain::encode_18b(world)`（或下沉 `wb_world` helper），`elem` 若未来有元素层；`encode_section18_from_plane` 的 `GenMeta` 需写 `gen_content_hash`、`created_tick/modified_tick`、`world_hash`（当前 `GenMeta{style, ..Default}`，`session_io.rs:274-277`）；否则 `wb_save::summary` 的 `world_hash` 为 0，无法做存档级哈希校验。

### 5.6 Hash 重算 / 重录清单

1. `compute_state_hash` 的 `world_hash` 改为 `compose_world_hash(world, b"sim", &clock_ids, &roster_bytes, &facts_bytes)`：
   - `clock_ids = { tick, epoch, seq, world_seed: meta.seed, world_id: meta.world_id, highwater: highwater13() }`；
   - `roster_bytes = roster_bytes(&life_section_from(&life).persons)`（与段 7 同一 `PersonRecord` 107B 编码）；
   - `facts_bytes = facts_bytes(&event_records_from(&story))`（与段 14 同一 `EventRecord` 44B 编码）；
   - `parts.terrain` 建议改用 `world_layer_hash(world)`（与 WBH2 `"L"` 同源，含 EcoLayer）；否则 `parts.terrain` 与 `world_hash` 的 L 段不一致，`first_diff` 诊断会误导。
2. `parts` 映射保持现有 6 系统 + 未接线系统（fauna 归 `elements` 或自定义，power 归 `weather`/`realms` 需裁决）；`elements` 目前恒 0，T5 接入后可放 fauna 或 elem。
3. 补齐子系统 hash 遗漏（见 §2）：`LifeState` 加 `roster.next_id`（及可选槽位 generation/free 摘要）；`PoliWorld` 加 `events` 内容（或明确 `events` 为瞬态不入 hash 并改 `state_hash` 去掉 `events.len()` 或用可重建量）；`AiState` 加 actor 全字段、`ClaimRequest.job/dist`、`JobBoard.waiting_since`、`scorer.weights`；`StoryState` 加 `config`、`scheduler` 完整 pending + `next_serial`、`relations`、`observations` 内容、`sift` 游标/计数、`chronicle` 的 `next_id/dedupe/archives` 及 entry 全字段、`last_tick/total_events/total_compactions`；`PowerRuntime` 加 `next_*_id/history/edit/active_seq/world_id/story`；`FaunaState` 可保持（已全）。
4. 会话级：决定 `next_auto_seq`、`pending` 命令、`wheel`、`stats`、`config` 非 seed 字段、`mode`、`revision` 是否入 hash。注意现有测试 `future_commit_tick_command_waits_until_its_tick`（`session_root.rs:690-721`）与 `simulation_alias_and_session_controls_work`（`:666-684`）明确断言「pending 未来命令/会话控制不改 hash」；若保持该契约，则必须把这些字段列为「不入 hash 但必须入档」，并新增「存档恢复后未来行为等价」测试（见 §6）。
5. **重录范围**：所有硬编码 `state_hash/world_hash` 金值（`grep -rn "0x[0-9a-f]\{12,\}" crates/` 与文档）；`V0_08_SLICE_RUN_REPORT`、`v0_slice`/`first-minute` 报告、`verify_v0` 阶段 E/F 基线、`wb_headless longrun` 指标、`session_root`/`sim_driver`/`session_codec_roundtrip` 相关断言、`wb_app` 截图 metrics（若投影 `state_hash`）。按计划 §5.2 逐项登记状态戳。

### 5.7 恢复路径建议（T2）

- 新增 `SimSession::restore_from_loaded(loaded: &LoadedSession, bundle: &ContentBundle) -> Result<Self, SessionError>`：
  1. 校验 `meta.content_hash/rule_hash` 与 bundle 一致（`new_session_with_bundle` 同步补齐，`ports.rs:314` 目前忽略 content）；
  2. 地形：`loaded.terrain.hot` → `WorldMap`，`warm`（18B）→ `EcoLayer`（`grid_from_terrain_plane` 已在 `wb_save`，需下沉 `wb_world` 或 T1 已规划）；
  3. 段 5/6 → tick/epoch/seq/world_seed/highwater；
  4. 优先 16F/16G/16H/16I 精确恢复各系统全量；规范段 7/8/11/14/16B/16C 作交叉校验（如人数、事件数、聚落数一致）；
  5. 重建派生：`terrain_snap`、`terrain_cache`、`cadence`（`rehash_now`）、`SimChronicle`、`spatial`/`free`/`id_to_slot`/Fenwick 等；
  6. 校验 `compute_state_hash()` 与 `16F` 存的 `world_hash_at_save` 一致，不一致返回 `E-SAVE-WORLD-HASH-MISMATCH`；
  7. `restore_from_bytes` 保留为旧档兼容/WSIM 回退，不再作为 `SessionDriver::restore_session` 主路径（D-24 重放挂起风险）。
- `SessionDriver::new_session`（T3）改走 `SessionBuilder`（bootstrap），确保 `new_session` 与 `restore_session` 的初始状态同源；`SessionConfig.mode` 驱动 `BootstrapMode`。

---

## §6 测试建议（`save@N → load → 续跑` 与连续跑逐 tick 对比必测集）

### 6.1 每系统 `encode_state → decode_state → state_hash` 单测（T2/T5 硬化）

对每个系统（econ/life/poli/ai/story/weather/fauna/powers/session runtime）：
- 构造「脏状态」：跑 ≥300 tick（覆盖 50/400 周期、月/季/年边界）、注入至少 1 条待处理状态（pending 命令/未来 commit_tick、pending power、AI 预算耗尽 cursor_paused、Story 预约未到期、Life 怀孕/冷却、Poli 在途迁徙/战争/条约、Weather 天气体+灾害+snow_pack、Econ 在制工单/订单/国库非零、Fauna 待 drain 事件队列非空、Power 撤销栈非空/冷却/favor）。
- 断言 `decode(encode(state))` 后 `state_hash()` 逐位相等；再跑 100 tick 与未编码实例逐 tick `state_hash` 相等。**当前 main 上 `Life/Poli/Ai/Story/Weather/Fauna/Power` 会失败/无实现——这是 T2 的准入前置。**

### 6.2 规范段恢复 + 续跑（DA-06 主测）

`save@N → WbsvCodec::decode → restore_from_loaded → 续跑 M tick` vs 连续跑，逐 tick 断言：
- `snapshot_state_hash()`（tick/world_hash/parts 全 32B 相等）、`world_hash()`（在 400 倍数点）、每个 `system_state_hash(name)`、`StepOutcome`（含 `receipts`/`fx`/`wheel_due`/`auto_save_due`/`deferred`/`budget_used`）、`command_log`/`applied_seq_order`/`stats`（按裁决子集）、`session_events`、`chronicle().recent/entries/person_timeline`、`world_view()` 实体/聚落、以及子系统可观察视图（weather state、poli settlements/realms、econ conservation）。
- 必测 N 集合：`{0, 1, 5, 49, 50, 51, 399, 400, 401, 800, 1200}`（覆盖 cadence 边界、年边界、月边界）；M ≥ 400（至少覆盖一次 400 周期与一次经济/天气/生命周期）。
- 必测场景：
  1. `SimSession::new` 无命令（6 内置系统）；
  2. `from_bootstrapped` 火种开局（G1 回归；当前必失败，修复后必过）；
  3. 未来 `commit_tick` 命令在 N 前提交、N 后生效（G4；同时断言 load 后 `pending_command_len` 与 `next_auto_seq` 一致）；
  4. 多条 `CommandKind`：`Power` + `Pause/Step/Speed/Undo`（G12；保存不再报错，Undo 行为一致）；
  5. `from_bootstrapped` + 注册 `FaunaSystem`（T5 回归：动物数量/位置/state_hash/事件桥一致）；
  6. `PowerRuntime` 接入后：冷却/favor/charges、hazards/weather/entities/facts、Undo 栈跨读档可用；
  7. Weather 活跃：多天气体+多灾害+snow_pack+flood/lava/ground_mods（16C 精确性回归）；
  8. Life：孕期/产后/冷却/事件队列/死亡档案/关系边/moods/memories/health 非默认（7/8/11/16I 回归）；
  9. Poli：战争/条约/在途迁徙/文化信仰/领土脏标志（16A/16I 回归）；
  10. Story：未到期预约（含 actors/place/cause/origin/importance 全字段）、编年史归档/裁剪后（`archives`/`next_id`/`dedupe`）、sift 卡片（`SiftState.cursor`）；
  11. AI：预算耗尽 `cursor_paused=true` + `pending_requests` 非空 + `JobBoard` 已占用槽 + `waiting_since` 非零；
  12. Econ：在制工人/订单/贸易后国库/账本/价格/EMA；
  13. `EcoLayer` 非零（grazed/recover/aux）+ `EcoState` 接线后 `veg/target_veg`；
  14. 1024² 大尺寸（存档 ≤ 8 MiB 断言；性能记录）；2048² 可选慢测。
- 负例：任意 16F/16G/16H/16I 子区 1 字节翻转 → 明确错误码；缺失必需子区 → 明确错误（不静默丢）；段 5/6 与 16F 不一致 → 拒载；`target_tick` 超 `MAX_RESTORE_TICKS`；截断/损坏容器。
- 确定性：双实例同种子/命令序列逐 tick 相等；`save→load→save` 字节稳定（或至少状态 hash 稳定）；`canonical restore` 与 `WSIM restore` 在同一 tick 的状态 hash 相等（过渡期双轨对拍）。
- 金值管理：测试中的硬编码 hash 单独集中在 `gold_values` 模块并标注 `@f67303a` 基线；T2 切换 WBH2 后统一重录并在报告写「旧值作废/新值重录」状态戳；`verify_v0` 阶段 E/F 与 `longrun` 指标同步更新。

---

## §7 结论与文件:行证据

**结论**：在 main `f67303a` 上，`SimSession` 的现有保存/恢复只对「`SimSession::new` + 6 内置系统 + 无 wheel 预约 + 无自定义注册系统」的路径成立（WSIM 回放），**不满足 T2 的规范段恢复目标，也不满足 DA-06 的长期可验证性**。主要阻塞：G1（bootstrap 不可恢复）、G2（规范段无生产源/无解码器/16F/G/H 无 schema）、G3（PoliWorld 无规范段）、G4（时间轮/待处理命令/序号/高水位）、G5/G6（Fauna/Powers 未接线无快照）、G7–G12（各子系统 hash 漏字段与 16B/16C 有损）。建议按 §5 的顺序推进：先裁决子区编号与 `seq` 语义 → T1 补 16F/16G/16H/16I schema 与编解码 → T2 实现 `restore_from_loaded` + WBH2 + 全量测试 → T5/T6 接线时同步补齐 16G/16H 与 `as_any/encode/decode`。

**证据索引（main @ `f67303a`，行号为 `git show main:<path>`）**

| 主题 | 文件:行 |
|---|---|
| `SimSession` 字段 | `crates/wb_sim/src/session/host.rs:379-440` |
| `SimConfig` / `SimStats` / `SimMeta` | `host.rs:95-124` / `:308-330` / `:202-222` |
| `compute_state_hash` / cadence | `host.rs:1151-1207` / `:1087-1103` |
| `terrain_digest`（仅热层） | `host.rs:1378-1400` |
| `save_bytes` / `restore_from_bytes` | `host.rs:1210-1252` / `:1254-1340` |
| `from_bootstrapped`（不存 bootstrap 字段） | `host.rs:624-785`（`bootstrap_fauna` `:377-379,771`） |
| 内置 6 系统注册 | `host.rs:520-547`（`from_world_inner`）、`:624-700`（`from_bootstrapped`） |
| `SimSystem` trait / 默认 encode/decode | `crates/wb_sim/src/session/systems.rs:74-112` |
| 仅 `EconSystem::encode_state` | `systems.rs:189-220`；其余 `:293-340,378-420,472-503,533-565,611-648` |
| `SessionSaveSource for SimSession`（只写 16 + 18A） | `crates/wb_sim/src/session/ports.rs:230-288`（`write_sections:250`、`terrain:261`） |
| `restore_session`（只读段 16） | `ports.rs:346-359` |
| `new_session`（忽略 content） | `ports.rs:314-344` |
| WSIM v2 载荷字段 | `crates/wb_sim/src/session/save.rs:47-67,350-408` |
| 命令编码仅 Power | `session/save.rs:318-348`；`wb_api/src/command.rs:196-227` |
| `run_command_phase` / 命令日志 / 仅 Power 执行 | `crates/wb_sim/src/session/tick.rs:300-372` / `:430-476` |
| 段 16 TLV 子区与 16F/G/H 常量 | `crates/wb_api/src/save/seg.rs:153-167,2002-2040` |
| `PersonRecord`/`LifeSection`/`KinEdge`/`JobsSection` | `seg.rs:821-1034,1245-1256,1354-1425` |
| `EcoSection`/`WeatherSection`/`ScheduledOpRecord` | `seg.rs:1536-1600,1660-1790,1694-1703` |
| `RulesSection`（16E WBRU） | `seg.rs:1927-1996` |
| `roster_bytes`/`facts_bytes` | `seg.rs:1196-1203,2220-2227` |
| `WbsvCodec` encode/decode（段 5/6 默认值） | `crates/wb_save/src/session_io.rs:508-628`（`:549-590`） |
| `encode_section18_from_plane`（GenMeta 默认） | `session_io.rs:261-290` |
| `SessionState` 夹具写 5/6/7/8/11/14/16/18 | `crates/wb_save/src/session_io/state.rs:52-120,649-695` |
| `SimSession` 保存适配（highwater 0） | `crates/wb_headless/src/sim_save.rs:58-90` |
| `WBH2` 组合 / `world_layer_hash` | `crates/wb_world/src/hash/world.rs:145-190,206-287` |
| `StateHashCache`/`LightStateHash` | `crates/wb_world/src/hash/state.rs:224-330` |
| `WorldMap` 含 `EcoLayer` | `crates/wb_world/src/grid.rs:108-120` |
| `EconState` hash/snapshot | `crates/wb_sim/src/econ/state.rs:48-75,287-389`；`settlement.rs:150-192`；`market.rs:168-205` |
| `LifeState` hash / `Roster` | `crates/wb_sim/src/life/mod.rs:260-305,1175-1447`；`roster.rs:222-300,387-420,465-478,496-540,625-627,662-675` |
| `PoliWorld` hash / 字段 | `crates/wb_sim/src/poli/mod.rs:914-948,2057-2270`；`diplomacy.rs:80-186`；`migration.rs:74-121`；`settlement.rs:87-117`；`realm.rs:44-63`；`culture.rs:52-61,138-147` |
| `AiState` hash / `AiActor` / `JobBoard` / `RuleCooldowns` / `MacroLife` | `crates/wb_sim/src/ai/step.rs:74-180,365-410`；`claim.rs:163-186,213-226,302-310,993-1023`；`rules.rs:1788-1791,1885-1896`；`life.rs:179-199,586-593,827-857` |
| `StoryState` 指纹 / 调度器 / 编年史 / 观察 / sift | `crates/wb_sim/src/story/mod.rs:213-302,443-554`；`event.rs:1586-1619,1798-1837,1863-1876`；`causal.rs:54-73,99-102`；`chronicle.rs:110-153,346-358`；`observer.rs:122-125,236-238`；`sift.rs:366-393,410-421` |
| `Weather`/`HazardTable` hash | `crates/wb_sim/src/wx/weather.rs:165-360,524-600,1873-1935`；`hazard.rs:257-390,511-575,1818-1990` |
| `FaunaState`/`FaunaSystem` | `crates/wb_sim/src/fauna/state.rs:342-380,627-660,1055-1160`；`species.rs:113-166`；`system.rs:26-133` |
| `PowerState`/`PowerRuntime` | `crates/wb_sim/src/powers/state.rs:44-60,127-163`；`runtime.rs:170-185,335-363,602-660,840-1080,1451-1528` |
| `EcoState`/`EcoLayer` | `crates/wb_world/src/ecol/fauna.rs:280-339,1700-1885`；`ecol/npp.rs:225-242` |
| `TimingWheel` 无 pending 枚举 | `crates/wb_sim/src/timewheel.rs:51-62,143-158,166-245,330-404` |
| `CommandQueue` | `crates/wb_sim/src/command.rs:185-193,288-365` |
| 既有测试（pending 不入 hash / 控制不入 hash） | `crates/wb_sim/tests/session_root.rs:666-721,484-541`；`crates/wb_headless/tests/sim_driver.rs:62-94,258-283`；`crates/wb_headless/tests/session_codec_roundtrip.rs:30-84` |
