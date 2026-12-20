# V0-T6b 神力端到端接线（`feat/v0-T6b-powers`）独立审校报告（任务 `review-t6b`）

> 审校子进程：`review-t6b`（独立审校，只读分支 + 临时 detached worktree，不 commit）
> 被审分支：`feat/v0-T6b-powers`，审校完成时 tip **`1887390`**（`docs(notes): V0-T6b powers e2e agent note + v0_slice real-driver test polish`）
> 对照 main：审校开始时 `01bda43`（T2 合并），结束时 **`ecfd0ba`**（期间 main 依次推进 `3932014` 16E decode arms → `d259265` → `fe52f15` → **`db43093` T3+T4 r2 合并** → `d2f0531` → `ecfd0ba`）；merge-base 恒为 **`e8ee520`**
> 任务卡：`tmp/recovery/T6b-task-card.md`；实现报告：`tmp/recovery/T6b-powers-wire.md`（审校期间 03:34 才出现）
> 产物：本文件 + `impl-review-v0-T6b-powers-SUMMARY.md` + Agent Note `synthesis/qa/agent-notes/review-t6b/implemented/testing/2026-12-21-v0-T6b-review.md`

---

## 0. 结论与评分

**结论：修后可合（Conditional Pass，不可按现状直接合并 main）｜总评 7.2/10（分支自身 8.1 / 合并就绪 6.2）｜P0×1 / P1×4 / P2×9。**

一句话：T6b 主体（真 handler 阶段 1 路径、`PowerUsed/PowerRefused`、`PowerId` 单空间、`from_content_bundle`、`WBPS/WBPW` 编解码、命令编码 tag 0..9、`RealDriver` `builtin_id` 映射）实现扎实、独立实跑全绿；但**「提交期越界拒绝写编年史」一项直接违反 V0-01 契约与 main 已落地的 B-P1-1 裁决 (a)，使 main 既有测试失败并把 WSIM 存档变成不可恢复**（P0-1）；此外合并 main（T2 16E powers 臂、T3+T4 r2 桥）存在 3 项已验证的合并必改（P1-1/P1-2/P1-3）与 1 项 T6a 遗留未修（P1-4）。

### 审校期间分支/主线漂移（重要）
- 任务书给出的 tip 是 `3937d5f`（"1 commit 之上可能还有更多"）。审校开始时 `git log main..feat/v0-T6b-powers` 为 `3937d5f + 08c68c6`（merge main@`e8ee520`）；**审校进行中（03:20–03:33）实现子进程又推送 3 个 commit**：`8ec59dd`（主体端到端接线，+2020 行）、`f6c20e2`（测试 18+4）、`1887390`（Agent Note + `v0_slice` 测试补强）。本报告以最终 tip **`1887390`** 为准，对 `08c68c6` 的实跑结果仅作过程记录。
- main 同步推进：`01bda43` → `3932014`（16E decode arms fauna+powers）→ `fe52f15` → `db43093`（**T3+T4 r2 合入 main**，8 系统、WSIM v3、B-P1-1 裁决 a 已固化进 main 测试）→ `ecfd0ba`。
- 对 `1887390` 的 diff（vs merge-base `e8ee520`）：**14 文件 +2174 −123**；`wb_api` 零改动（契约冻结保持）；零新依赖；`#![forbid(unsafe_code)]` 保持。

---

## 1. 独立复核实跑

临时 worktree `game-worktrees/review-t6b @ 1887390`（detached），`CARGO_TARGET_DIR=E:\rust\target-review-t6b`、`--locked`、`CARGO_INCREMENTAL=0`（用后已删除 worktree 与 target；日志 `tmp/recovery/rt6b-*.log`）。

| 命令 | 结果 |
|---|---|
| `cargo test -p wb_sim --test powers_session --locked` | **18 passed / 0 failed**（T6a 9 + T6b 9） |
| `cargo test -p wb_sim --test session_root --locked` | **47 passed / 0 failed** |
| `cargo test -p wb_sim --lib powers --locked` | **33 passed / 0 failed**（427 filtered） |
| `cargo test -p wb_sim --test bootstrap --locked` | **24 passed / 0 failed** |
| `cargo test -p wb_sim --test content_alignment --locked` | **6 passed / 0 failed** |
| `cargo test -p wb_headless --test powers_world_hash --locked` | **2 passed / 0 failed** |
| `cargo test -p wb_headless --test powers_real_driver --locked` | **4 passed / 0 failed** |
| `cargo test -p wb_sim --test save_v0_roundtrip --locked` | **分支上不存在该 target**（T6b 以 `e8ee520` 为底，不含 T2；T2 仅在 main 上）——故在 merge-tree 合成树上补跑（§5） |
| `cargo fmt --all -- --check` | PASS（exit 0） |

未独立复核：`cargo clippy -D warnings` 与全 workspace（报告称 PASS / lib 455 passed；审计只跑直接相关目标，标记「未独立复核」）。

合成树实跑（用 `git merge-tree --write-tree` + `git commit-tree` 造临时 commit，在 detached worktree 中跑）：
- **main@`d259265` × T6b `1887390`（合并冲突仅 `save.rs`，解后）**：`bootstrap` 24 ✓、`powers_session` 18 ✓、`session_root` 46/47（1 FAIL `E-SAVE-SIM-SYSTEMS`）、`save_v0_roundtrip` 4/12（8 FAIL `E-SAVE-SIM-SYSTEMS`）。把 main `v0_save.rs` 的 `"powers"` 臂改为 `PowerSystem::new(...)` + `decode_state(&data)` 后：`save_v0_roundtrip` **12/12 ✓**、`session_root` **47/47 ✓**。
- **T6b `1887390` × `feat/v0-integ-t34`(r2 前的 T3+T4 分支)**：原始自动合并树 `host.rs` 有 `E0592 duplicate definitions (drain_session_events/session_events)`（编译失败）；手工去重后 `chronicle_session` 9/12（3 FAIL：提交期拒绝写账本 1 项 + 旧 `params:[0;4]` 2 项，后者 main r2 `07ce88e` 已改为 `PARAM_USE_DEFAULT`）、`powers_session` 17/18（`command_codec_roundtrips_all_applied_command_kinds:1126` WSIM 版本 2 vs 3 FAIL）、`session_root` 47 ✓、`bootstrap` 24 ✓。探针确认单条 fire 产生 `POWER_USED facts=2`、`SessionEvent::Chronicle=2`（双写）。

---

## 2. 正确性核查

### 2.1 真效果（通过）
- `tick.rs:350–398 run_command_phase`：有 `PowerSystem` → `PowerSystem::runtime_mut().apply_command(world, edit, &cmd)`（借用会话同一份 `WorldMap`/`EditState`，无副本）；`Applied` → `push_power_fx`（tick.rs:505）+ `push_power_event`（tick.rs:487，`PowerUsed`）；`Refused` → `PowerRefused`；`Duplicate/Undone` 不发。
- 无 `PowerSystem`（`enable_builtin_systems=false`）→ 一律 `Refused(NotAllowedInState)`，不写世界；`apply_world_command`（只写 moist 的占位）已删除（D6 达成）。`Pause/Step/Speed` 在 `GameSession::submit`（ports.rs:169–178）与阶段 1（tick.rs:357–364）均拒绝并提示；`Load/Export` → `NotAllowedInState`；`Undo(0)/Undo(>64)` 提交期 `InvalidParams("undo n")`。
- 12 项示范 handler 全经会话生效并写入 `PowerFact::Used`（`all_twelve_demo_powers_execute_through_sim_session`）；40 项占位 → 阶段 1 `InvalidParams("power handler not implemented")`。`spawn_person` 实体经 `PowerSystem::snapshot_entities`（system.rs:90）进 `SimView` 并计入 `state_hash`（`powers` 指纹）。
- `MAX_POWER_RADIUS` 32→**64**（host.rs:75），对齐 `PowerMeta.max_radius` 上界（T6a P2 修）；handler 仍按各自 meta 精确拒绝（`normalized_radius`，handlers.rs:72–88）。
- 探针（1887390）：fire（r3/s1000）+ volcano 同 tick → receipts `[Applied{affected:12, terrain_edits:12}, Refused{InvalidParams("power handler not implemented")}]`；events `[WorldCreated, PowerUsed{power:16, affected:12}, PowerRefused{power:18}, Chronicle{id:1, importance:70}, Chronicle{id:2, importance:25}]`；fx 仅 1 条（只 Applied 产生 fx，无 Refused 泄漏）；StoryState.log 新增 `MiracleWitnessed`+`Custom` 2 条。✓

### 2.2 preview 与 apply 一致（通过）
`PowerHandler::preview/resolve`（host.rs:1606–1644）先过 `resolve_power_op` 会话门禁，再委托 `runtime.preview_readonly/resolve_op`；`PowerHost::apply_power`（host.rs:1705–1740）读锁内 `preview_readonly`，`pv.refuse` 有值即 `Refused` 不入队，否则 `pending_powers` 入队下一 tick 结算。测试 `preview_resolve_and_apply_agree_through_session` 断言 `res.cells.len() == pv.affected_est` 且阶段 1 `affected == pv.affected_est`；占位 `volcano` 预览/阶段 1 同拒 `InvalidParams("power handler not implemented")`。✓

### 2.3 越界/非法 Refused（实现通过，但语义与 main 冲突 —— 见 P0-1）
`resolve_power_op`（host.rs:1499–1535）越界 → `OutOfBounds`、半径>64/强度>1000 → `InvalidParams`；`apply_command` → `Err(SimError::PowerRefused(reason))` 不入队；`submit` → `Receipt::Refused{reason}`。✓ 但两个入口都额外调用 `record_power_refused_at`（见 P0-1）。

### 2.4 冷却/充能/信仰 `PowerState` 入档（部分：编解码已备，生产未入段）
- `PowerState::encode/decode`（state.rs:167/209，magic `WBPS` v1，`cost_mode` + 5 张 `BTreeMap` 升序定宽；严格校验 magic/ver/条数上界 `MAX_STATE_MAP_LEN=4096` 且 `<= 剩余字节/最小条目` /严格有序/`favor ∈ [-100,100]`/尾随字节）。✓
- `PowerRuntime::encode_state/decode_state`（runtime.rs:1598/1689，magic `WBPW` v1：游标 + 内嵌 WBPS + hazards/weather/entities(含 modifiers)/facts；`InvalidParams(&'static str)` 静态码表；`history` 不入档；全部校验通过后才提交字段；`decode→encode` 逐字节幂等）。✓
- `PowerSystem::encode_state/decode_state`（system.rs:111–123）：空载荷 `Ok(())`，非空走 WBPW；失败 `SimError::Decode` 且运行时不变。✓
- WSIM v2 路径下冷却靠命令日志重放恢复（`save_restore_preserves_power_state_and_cooldown`、`save_restore_with_content_registry_replays_same_handlers` 均绿）；T2 真段 16E 在合并后经 `PowerSystem::encode_state` 带出 WBPW——**但 main 侧解码臂尚拒收（P1-1）**。`SUB_16H_POWERS` 子区实际写入仍为 Stretch 未做（任务卡范围外）。

### 2.5 `PowerRegistry` 与 `content/powers.ron` 52 条一致 + PowerId 映射（通过）
- 独立脚本核对：`content/powers.ron` 52 条 id 与 `POWER_DEFS` 52 条 id 顺序完全一致（52/52 unique）；`base_radius/max_radius/default_strength/cost_faith/cooldown_ticks` 数值 52/52 一致；`category` 仅 `Faith/Control`（10 条：bless/curse/consecrate/relic_grant/ruin_relic/doom_start/pause_step_speed/undo/combo/cancel_hazard）在内容侧为 5 枚举 `Divine`（内容 schema 限制，非缺陷）。
- `from_content_bundle`（registry.rs:1632–1660）：按 `builtin_id(name)` 覆盖内建 meta、**不重排**、未知 id 忽略、`enabled` 保守收窄（`nuclear` 保持 false）；`kind` 0..3 映射 Terrain/Weather/Cataclysm/Life，4 落回内建（对 bless 等保持 `Faith/Control`，不丢）。`runtime_id_for_content` / `runtime_id_by_name`（1664/1672）把内容字母序局部 `PowerId` → 运行时 `POWER_DEFS` 序；测试 `power_registry_from_content_bundle_overrides_meta_by_name` 钉住 `content fire id ≠ runtime fire id` 且映射正确、`applied==52`、`reg.meta(fire)==builtin_meta(fire)`。✓
- 局限（P2-4）：不覆盖 `params`（`&'static [ParamMeta]`）；未接入生产路径（P1-3）。

### 2.6 命令编码（通过）
`save.rs:323/389 put_command/get_command`：tag 0..8 定宽（Power/Undo/Pause/Step/Speed/SwitchWorld/AutoSave/RecordReplay/SetReplayMarker）+ tag 9 opaque `Command::encode`（`u32 len` + 字节；解码前 `len > cur.remaining()` 拒绝；`Command::decode` 严格校验尾随字节）。`command_codec_roundtrips_all_applied_command_kinds` 对 15 种 `CommandKind` 提交→`save_bytes→restore_from_bytes`→`command_log` 逐字段一致；WSIM 头偏移 32/70/140 在分支上仍成立（v2）。这同时修掉 T6a P1-1（Undo 入日志后 save/restore 必失败）。✓（合并 main 后需适配 WSIM v3，见 P1-2）

### 2.7 编年史事实（阶段 1 通过；提交期错误 —— P0-1）
- 阶段 1：`record_power_chronicle`（tick.rs:403–429）`ChronicleRecorder::record_power_used/refused` → `StoryState.log` → `promote_log_events_since`（story/mod.rs:437，与 T4 同名同实现）。探针 verified：`StoryState.log` 新增 `MiracleWitnessed`（importance 70）/`Custom`（25），`chronicle.entries` 含 1 条晋升项，`session_events` 含 `PowerUsed/PowerRefused/Chronicle`。✓（但与 T4 桥双写，见 P1-2）
- **提交期**：`apply_command`（host.rs:1069–1074）与 `submit`（ports.rs:158–163）的 `record_power_refused_at`（host.rs:1103–1136）把 `PowerRefused` 事实写进 `StoryState.log`、晋升 `ChronicleIndex`、`chronicle.ingest_story`，并 `push_session_event(SessionEvent::PowerRefused)` —— 违反 V0-01 `GameSession::submit` 契约（wb_api `session.rs:302–307`：「非法命令立即返回 `Receipt::Refused`（不入队，**不产生 `PowerUsed/PowerRefused` 事件**）」）与 main 已落地裁决（T4 note：B-P1-1 裁决 (a)；main 测试 `chronicle_session.rs:363 power_refused_at_submit_is_synchronous_without_ledger_or_event` 断言账本/事件均为空）→ **P0-1**。

### 2.8 无 unwrap/expect/panic（通过，唯一 expect 为安全 downcast）
- 新增/改动库代码（`8ec59dd` 增量 grep：`put_command/get_command/encode_state/decode_state/from_content_bundle/map_power_command/record_power_refused_at` 等）净增行无 `.unwrap()/.expect()/panic!/unreachable!/todo!`（`unwrap_or_else` 等不算）。
- 唯一 `expect`：`tick.rs:369 .expect("PowerSystem downcast")`，前一行已由 `position + downcast_ref` 判定为 `Some(idx)`，安全（且为 main 既有代码）。
- 无 `unsafe`（`#![forbid(unsafe_code)]` 保持）；无新外部依赖。

---

## 3. 确定性 / 性能 / 安全

- **确定性**：`PowerState` 全部 `BTreeMap` 升序；WBPW/WBPS 逐字节确定（`decode→encode` 幂等有测试）；`from_content_bundle` 遍历 `bundle.powers`（按 id 排序）写 `Vec` 下标，确定；新代码无 `Instant/SystemTime/HashMap/HashSet`（grep 确认）。`session_power_commands_are_deterministic_across_instances`（正/逆序提交 3 tick 逐 tick `StepOutcome`/`state_hash`/`powers` 指纹/逐格地形一致）+ `powers_real_driver::v0_slice_scenario_trace_has_power_used_and_refused` 双跑 hash 一致，均绿。✓
- **性能**：每 tick 新开销仅 ① 阶段 1 逐条命令 `apply_command`（O(1) 分发）+ 每条 Power 回执写 1 条事实（`promote_log_events_since` 仅遍历新增号段；`ingest_story` 增量游标）；② `recharge` 每 tick 构造 `Vec<PowerId>`（52 条过滤，T6a P2 遗留，未改）；③ `decode_state` 全部 `Vec::with_capacity` 均先经 `r.len(min_entry)` 上界（`<= min(4096, remaining/min_entry)`），无放大；`modifiers` 用 `len(17)` 上界。无不必要世界克隆。✓
- **安全/健壮**：`decode_state` 失败不改 `self`（校验全过才提交）；`get_command` tag 9 `len > cur.remaining()` 拒绝；`PowerSystem::decode_state` 空载荷保持 `Ok(())`（兼容旧空载荷）。

---

## 4. 测试覆盖审校（任务书 7 项逐项）

| 验收点 | 覆盖 | 说明 |
|---|---|---|
| 合法 5–8 神力 `Applied` + 世界变化 + `PowerUsed` | ✔ | `v0_six_powers_via_game_session_submit_emit_power_used`（powers_session.rs:744：spawn_person/fire/rain/lightning_storm/bless/heal 6 项经 `GameSession::submit→step_one`；`PowerUsed==6` 且 `affected>0`；地形/实体 +2/`world_hash`/`parts.terrain`/`parts.events` 变；`fx>=6`）；`all_twelve_demo_powers_execute_through_sim_session`（12 项） |
| 越界 `Refused(OutOfBounds)` + `PowerRefused` | ✔（语义需按 P0-1 改） | `out_of_bounds_refused_outofbounds_with_power_refused_event`（:838）两入口 + 事件 + `pending_command_len()==0` + 地形不变 + 阶段 1 占位拒绝事件；`cooldown_refusal_emits_power_refused_session_event_and_fact`（:916） |
| preview = apply | ✔ | `preview_resolve_and_apply_agree_through_session`（:381） |
| 冷却读档保持 | ✔（WSIM 重放路径） | `save_restore_preserves_power_state_and_cooldown`（:538）；`save_restore_with_content_registry_replays_same_handlers`（:1325，含「注册表 meta 不同→重放哈希不符拒绝」） |
| 双跑一致 | ✔ | `session_power_commands_are_deterministic_across_instances`（:603）+ `v0_slice` 双跑 hash |
| 真段 16E `/PowerState` encode/decode 兼容 T2 | 分支内单测 ✔；跨分支合成实跑需 main 侧 P1-1 修复 | `power_state_and_system_encode_decode_roundtrip`（:1142：WBPS/WBPW 往返、坏 magic/截断/尾随、空载荷 no-op、失败不改状态）；合成树实跑见 §1 |
| 与 T4 `record_power_used/refused` 去重 | ✘ 未做（合并必改） | 分支内无桥，内联写；合成树实测双写 `facts=2`/`Chronicle=2` → P1-2 |

覆盖缺口：无「提交期越界拒绝后 `save_bytes→restore_from_bytes`」往返测试（正是 P0-1 盲区）；无「真实段存档→读档后冷却/Undo 语义」测试（T2 侧）；无 `from_content_bundle` 生产接线测试（P1-3）。

---

## 5. 与 T2 / T4 / T5 兼容与合并冲突面

### 5.1 `git merge-tree --write-tree main feat/v0-T6b-powers`（main@`ecfd0ba`，T6b@`1887390`）
**冲突 5 文件**（`exit=1`；`ports.rs`、`tests/session_root.rs`、`mod.rs`、`systems.rs` 自动合并但需语义核对；早先 main@`d259265` 时仅 `save.rs` 冲突，main 合入 T3+T4 r2 `db43093` 后扩为 5 个）：

| 文件 | 冲突性质 | 合并裁决 |
|---|---|---|
| `crates/wb_sim/src/session/save.rs` | main WSIM v3（`SIM_STATE_VERSION=3`，`pub(crate)`）vs T6b WSIM v2 tag 0..9（同一 `put_command/get_command`） | **取 T6b 全部 tag 0..9 编码，叠加 main 的 `pub(crate)` 可见性与 v3 字段**（`rule_hash` 等）；保留 main v3 头布局，`StatePayload` 用 main 版；T6b 测试 `powers_session.rs:1126–1129` 的 v2 偏移断言改 v3（`target_tick@102..110`、`log_len@172..176`） |
| `crates/wb_sim/src/session/tick.rs` | main 有 `applied_powers`+`sync_chronicle_producers`（tick.rs:184）+ `push_power_event`（:462）；T6b 有 `record_power_chronicle`（:403）+ 内联 `push_power_event` + D6 无 PowerSystem 拒绝/控制命令拒绝 | **取 main 为底**：D6 拒绝矩阵 + 删 `apply_world_command`；**删** `record_power_chronicle` 与内联事件发（D4 单源：事件由 `push_power_event` 一次，事实由 T4 桥 `sync_power_results` 一次）；`applied_powers` 保留 |
| `crates/wb_sim/src/session/host.rs` | main 有 `restore_replay`（:1385）/`restore_from_bytes`（:1369）/`drain_session_events`（:853）/`session_events`（:858）/`record_power_refused_at` 无；T6b 新增 `install_power_registry`（:976）/`drain_session_events`（:987）/`session_events`（:992）/`restore_from_bytes_with_registry`（:1381）/`record_power_refused_at`（:1103） | 保留 T6b `install_power_registry`、`restore_from_bytes_with_registry` 改为 `let mut sim = SimSession::new(...)?; let _ = sim.install_power_registry(registry); Self::restore_replay(sim, payload)`；**删 T6b 重复的 `drain_session_events/session_events`（否则 `E0592`）**；`record_power_refused_at` 按 P0-1 移除 |
| `crates/wb_sim/src/story/mod.rs` | `promote_log_events_since` 同名同实现，仅文档注释不同 | 取任一（建议 main 注释） |
| `crates/wb_headless/src/real_driver.rs` | 双方都改 import 与 `step`（main T4 加了 `real_driver_from_bundle` 等） | import 并集（`SessionEvent` + `SessionConfig/SessionError/ContentBundle/SimSessionDriver`）；保留 T6b `map_power_command`/`builtin_id`/TraceEvent 与 main `real_driver_from_bundle` |

**自动合并但语义冲突**：`ports.rs`（`submit` 的 `Power` 拒绝分支 T6b 写账本/事件 vs main 裁决 a 不写；`Undo/Pause/Step/Speed/Load/Export` 拒绝矩阵保留 T6b）；`tests/bootstrap.rs`（main 现断言 8 系统含 fauna+powers，T6b 旧版 7 系统——合并后取 8）；`tests/session_root.rs:90-93` main `SimSession::new` 仍 7 系统（无 fauna），T6b 一致。

### 5.2 `git merge-tree feat/v0-T6b-powers feat/v0-integ-t34`（r2 前旧集成分支，已过时）
4 冲突：`real_driver.rs`、`host.rs`、`story/mod.rs`、`tests/bootstrap.rs`。main 的 `db43093`（r2）已把该分支合入并修好 `power_cmd` 的 `PARAM_USE_DEFAULT`、8 系统计数、桥重播种子——**以 main 为准，直接对 main 合并**。

### 5.3 T2 真段兼容（合成实跑，P1-1 证据）
- `main@d259265` × T6b：`save_v0_roundtrip` **8/12 FAIL `E-SAVE-SIM-SYSTEMS`**（`restore_from_loaded_matches_saved_state_without_replay`、`save_load_continue_*`、`large_1024_map_saves_within_8_mib`、`crosscheck_mismatch_*`、`corrupt_or_truncated_*`、`terrain_18a_18b_*`、`restore_repeatedly_*`）与 `session_root::session_save_source_and_restore_via_loaded_session` FAIL——根因 main `v0_save.rs:596–609` 的 `"powers"` 臂：`if !data.is_empty() { return Err(E-SAVE-SIM-SYSTEMS) }`（为 T6a 空载荷写的）。T6b `PowerSystem::encode_state` 现输出 WBPW 字节。
- 把该臂改为 `let mut sys = PowerSystem::new(seed, size, size, PowerRegistry::builtin())?; if !data.is_empty() { sys.decode_state(&data).map_err(...)?; } Box::new(sys)` 后：`save_v0_roundtrip` **12/12 ✓**、`session_root` **47/47 ✓**（`write`→`restore_from_loaded` 逐字段/再编码/哈希全过）。
- 附带语义：WBPW 不含 `history`，T2 真段读档后 `system_state_hash("powers")` 与原会话不同（探针：原 `9747300962179066584` vs 恢复 `920049707658779571`；`world_hash`/`parts`/`history` 之外的 `power_state` 一致、续跑回执与 `state_hash` 一致），无校验失败但属已知口径（P2-3）。

### 5.4 T4 桥去重（P1-2 证据）
- main r2（`db43093`）已把 `ChronicleBridge` 合入：`tick.rs:184 sync_chronicle_producers`、`tick.rs:376–378` 注释「`SessionEvent::PowerUsed/PowerRefused` 仅由上方 `push_power_event` 推送一次（B-P1-1 裁决 a；桥不重复推送会话事件）」、`chronicle_bridge.rs:553 sync_power_results`（按 `seen_power_seqs` 去重）。
- T6b 分支无桥，在 `tick.rs::record_power_chronicle` 内联写 `StoryState.log` + 晋升，并 `push_power_event` 发事件；`host.rs::record_power_refused_at` 另在提交期写。合成树（tip×integ-t34，自动合并 `tick.rs` 保留两套）探针：单条 fire → `POWER_USED facts=2`、`SessionEvent::PowerUsed=1`、`SessionEvent::Chronicle=2`。**合并必须按 D4 删 T6b 内联写**（分支报告 §6 已有声明，但代码尚未做）。

### 5.5 T5
`FaunaSystem` 与 `PowerSystem` 不重叠；`bootstrap.rs` 系统计数以 main r2 的 8（econ/life/poli/ai/fauna/powers/story/weather）为准；T6b 分支 7 系统断言仅分支内成立。

---

## 6. 问题清单

### P0（1）
- **P0-1 提交期越界拒绝写编年史 → 违反 V0-01 契约 + 与 main B-P1-1 裁决 (a) 冲突（main 测试必败）+ WSIM 存档不可恢复**
  - 位置：`crates/wb_sim/src/session/host.rs:1069–1074`（`apply_command` 调 `record_power_refused_at`）、`host.rs:1103–1136`（`record_power_refused_at` 写 `StoryState.log` + `promote_log_events_since` + `chronicle.ingest_story` + `SessionEvent::PowerRefused`）、`crates/wb_sim/src/session/ports.rs:158–163`（`submit` 同）；测试 `crates/wb_sim/tests/powers_session.rs:838–908, 983–1030` 钉住该语义。
  - 实测（tip `1887390` 探针）：`apply_command(oob) = Err(PowerRefused(OutOfBounds))`；`StoryState.log` 多 1 条 `Custom`（PowerRefused）事实；随后 `save_bytes()` Ok，`restore_from_bytes()` → `Err(Decode("restored simulation state hash does not match saved hash"))`（`GameSession::submit` 同）。原因：被拒命令不入 `command_log`，重放时不会重建该事实，而 WBH2 `world_hash` 覆盖 `facts_bytes(StoryState.log)`（main `v0_save.rs:133–151 canon_world_hash`）；`wb_headless::sim_save::save_session_bytes/load_session_bytes` 与 `SaveSectionProvider`/`SnapshotSource` 仍走此路径。**一次普通越界提交即静默毒化 WSIM 存档**（存成功、读失败）。
  - 冲突：main `crates/wb_sim/tests/chronicle_session.rs:363 power_refused_at_submit_is_synchronous_without_ledger_or_event` 断言提交期拒绝不写账本、不发事件；T3+T4 r2 Agent Note「B-P1-1 裁决 (a)」；`wb_api/src/session.rs:302–307` 契约原文。
  - 修（推荐，与 main 对齐）：删 `apply_command`/`submit` 两处 `record_power_refused_at` 调用与 `record_power_refused_at`（或保留为 `#[cfg(test)]` 不用）；提交期拒绝只返回错误/回执；改 `powers_session.rs:838–908` 断言提交期**不**产生事件/账本，`powers_session.rs:983–1030` 改为只数阶段 1 的 Used/Refused（volcano + 冷却内 rain 等）；如需保留「越界也可观测」由 T7/RealDriver 的 Err 分支 TraceEvent 承担。若坚持选项 (b)，须同时改 V0-01 契约文档 + main 测试 + 把提交期事实持久化/重放（改动大、不建议）。

### P1（4）
- **P1-1 T2 16E `"powers"` 解码臂拒收非空 WBPW（合并后 T2 真段读档必失败）**
  - main `crates/wb_sim/src/session/v0_save.rs:596–609`：`if !data.is_empty() { return Err(save_err("E-SAVE-SIM-SYSTEMS")) }`；T6b `crates/wb_sim/src/powers/system.rs:111–123` 现输出 WBPW。实测合成树 `save_v0_roundtrip` 8/12 FAIL、`session_root` 1 FAIL（均 `E-SAVE-SIM-SYSTEMS`）；patch 后 12/12 + 47/47 全过（§5.3）。
  - 修：main 解码臂改为 `PowerSystem::new(seed, size, size, PowerRegistry::builtin())` + `if !data.is_empty() { sys.decode_state(&data).map_err(|_| save_err("E-SAVE-SIM-SYSTEMS"))?; }`（或 T6b 侧提供 `PowerSystem::from_encoded(seed, size, &data)` 对称 `FaunaSystem::from_encoded`）；补一条 T2 侧测试（存→`decode_sim_systems`→`state_hash` 一致）。
- **P1-2 与 main（T3+T4 r2）合并的行为/编译冲突：`PowerUsed/PowerRefused` 编年史双写 + `drain_session_events/session_events` 重名 + WSIM v3 偏移测试**
  - T6b `crates/wb_sim/src/session/tick.rs:381–429`（`record_power_chronicle`）与 main `tick.rs:184`+`chronicle_bridge.rs:553 sync_power_results` 双写；T6b `host.rs:987–995` 与 main `host.rs:853–861` 重名（自动合并树 `E0592`，实测编译失败）；`powers_session.rs:1126–1129` 钉 v2 偏移（main `save.rs:43` v3）。
  - 实测：自动合并树单条 fire `POWER_USED facts=2`、`Chronicle=2`；`command_codec_roundtrips_all_applied_command_kinds:1126` left=3/right=2。
  - 修：按 D4/裁决 a 在合并提交里删 T6b `record_power_chronicle` 与内联 `push_power_event` 调用（改由 main 既有 `push_power_event` 一次 + `applied_powers` 交桥），删重复 inherent 方法，更新 WSIM v3 偏移断言；`session_root.rs`/`bootstrap.rs` 计数取 main 8 系统。
- **P1-3 内容包注册表/读档注册表未接入生产会话路径**
  - `from_content_bundle`（`registry.rs:1632`）、`install_power_registry`（`host.rs:976`）、`restore_from_bytes_with_registry`（`host.rs:1381`）仅测试手工调用；main `new_from_bundle_with`/`from_bootstrapped`（`host.rs:552,715`）仍 `PowerRegistry::builtin()`；main `ports.rs:470–490 restore_session` 与 `host.rs:1369 restore_from_bytes` 不用内容注册表。内容包若覆盖冷却/信仰/启用值，生产会话不生效且与 `save_restore_with_content_registry_*` 假设脱节（当前 `powers.ron` 与内建数值一致，暂无行为差）。
  - 修（合并提交内）：`SimSession::new_from_bundle_with` 后 `let (reg, _) = PowerRegistry::from_content_bundle(bundle); sim.install_power_registry(reg);`；WSIM 读档 `restore_session`/`restore_from_bytes` 路径换成 `restore_from_bytes_with_registry(payload, from_content_bundle(&bundle).0)`（内容源不可读时回退 builtin）。
- **P1-4 T6a P1-5 遗留未修：`has_fire` 外部火源不蔓延**
  - `mark_fire`（`crates/wb_sim/src/powers/runtime.rs:413`，`pub(crate)`）仅 `harness.rs:135` 调用；`runtime.rs:1258` 仅自身点火置位；`wx` Wildfire / T2 `restore_from_loaded`（`v0_save.rs:596–609` 重建 `PowerSystem::new` 且 `has_fire=false`，即便 WBPW 编码了 `has_fire` 但 T2 臂尚未 `decode_state`，见 P1-1）均不置位 → `spread_fire` 在 `runtime.rs:579` 早退。T6a 审校 P1-5 已列；T6b 任务卡风险 #9 提及但未闭环。
  - 修：会话层在 `wx` 写入火态/外部编辑处调 `mark_fire`（至少把 `mark_fire` 提为 `pub` 并在 `restore_from_loaded` 解码 WBPW 后恢复 `has_fire`）；或 `spread_fire` 改为每 8 tick 有界扫描（保持 O(1) 无火快路径可缓存每块火格计数）。

### P2（9）
- **P2-1 单次提交期越界在 RealDriver trace 产生 2 条 `PowerRefused`**：`real_driver.rs:253–258`（`apply_command` Err 分支，detail `"kind=Power power refused: OutOfBounds"`）与 `real_driver.rs:277–300`（drain `SessionEvent::PowerRefused`，detail `"power=… reason=OutOfBounds"`）各一条；实测 builder `t6b-out/trace.jsonl` 共 **PowerRefused=3**（tick104 heal + tick112 两条），而实现报告 §5 写「PowerRefused = 2」→ 报告不一致，且 T7 `powers_refused` 严格计数会翻倍。修：提交期 Err 分支改发 `CommandRejected` 或依赖单一来源（见 P0-1 删提交期事件后，Err 分支为唯一来源；若保留事件则 Err 分支不再发 PowerRefused）。
- **P2-2 `record_power_refused_at` 以 `cmd.commit_tick` 作事实 tick**（`host.rs:1103` 被 `ports.rs:162` 传未来刻）→ 可写入未来 tick 的编年史事实（T4 审校 P2-8 已点名）；随 P0-1 删除即消。
- **P2-3 WBPW 不含 `history`**：`PowerRuntime::state_fingerprint` 含 `history.len()`（`runtime.rs:1496`），T2 真段读档后 `system_state_hash("powers")` 与原值不同（探针 9747300962179066584 vs 920049707658779571），`Undo` 读档后不可用；需在 API/UI 文档注明或把 `history.len()` 移出指纹（文档已注明，风险低）。
- **P2-4 `from_content_bundle` 不覆盖 `params`，`kind` 4 落回内建**（`registry.rs:1647–1653`）：内容 5 枚举无 Faith/Control，`bless/curse/cancel_hazard` 等保持内建 `Faith/Control`（不丢但内容不可表达）；`params: &'static [ParamMeta]` 限制；`from_wb_data_defs` 仍双轨存在。
- **P2-5 `powers_session.rs` 头部文档过期**：`powers_session.rs:1–20` 仍写「V0-T6a 9 项」「9. legacy 占位路径（只写 moist）仍可运行」，而 `:665` 测试已断言拒绝且不再写世界；测试函数名 `powers_system_registered_at_cycle_order_50_and_legacy_fallback_without_it` 名不符实（`:661` 注释也还写「旧占位路径仍可用」）。
- **P2-6 `PowerRuntime::apply_command` 的 `SwitchWorld/AutoSave/RecordReplay/SetReplayMarker/Narrative/Net` 仍 `control_applied()`**（`runtime.rs:917–1016` 区域；`SwitchWorld` 改 `runtime.epoch` → 进入 `state_fingerprint`）：任务卡 S3.6 接受现状，但 `control` 字段无人读取、`SwitchWorld` 可改 `powers` 指纹，建议后续拒绝或路由。
- **P2-7 `v0_slice.ron` `heal@104 radius=6` 低于 heal handler 下限 15**（`handlers.rs:706–708`）→ 场景里 6 项「合法」神力实为 5 成功 + heal `InvalidParams("radius")` 拒绝（trace 6 PowerUsed 来自 spawn_person×2+fire+rain+lightning_storm+bless）；`powers_used ≥ 5` 仍过；属场景/T7 项，建议场景 radius ≥ 15 或 RealDriver 缺省 radius=0（`base_radius=30`）。
- **P2-8 `SessionPowerHost`（`host.rs:1750+`）立即写世界不进 `command_log`（T6a P1-3 遗留）**：用后 `save_bytes→restore_from_bytes` 哈希不符；T6b 任务卡按 T6a 版保留，未收窄为测试专用；合并后仍在公开面。
- **P2-9 `spawn_person` 实体不在 `LifeSystem` 名册/人口（T6a P2 遗留）**：`PowerSystem::snapshot_entities` 进 `SimView`，`population()` 不含；`state_fingerprint` 的 `history.len()`/`has_fire` 未进 T2 `PartsHash`（`compute_state_hash` 无 `powers` 映射，`main host.rs:1289–1303`），`powers` 只经事实进 `world_hash`。

---

## 7. 合并前必改项（4 条）

1. **移除提交期拒绝的编年史/事件写入**（P0-1）：删 `host.rs:1069–1074` / `ports.rs:158–163` 的 `record_power_refused_at` 调用（与 `record_power_refused_at` 本身）；提交期 `PowerRefused` 只返回 `Err/Receipt::Refused`，账本与 `SessionEvent::PowerRefused` 仅来自阶段 1（对齐 V0-01 契约、main `chronicle_session.rs:363` 与 B-P1-1 裁决 a）；改 `powers_session.rs:838–908, 983–1030` 两个测试；补一条「越界提交后 `save_bytes→restore_from_bytes` 成功」回归测试。
2. **main `v0_save.rs:596–609` `"powers"` 解码臂接 WBPW**（P1-1）：`PowerSystem::new(seed,size,size,builtin())` + 非空 `decode_state(&data)`；确认合并后 `save_v0_roundtrip` 12/12 与 `session_root` 47/47。
3. **按 D4/裁决 a 做 T4 合并裁决**（P1-2）：删 T6b `tick.rs:403–429 record_power_chronicle` 与内联 `push_power_event`，保留 main `applied_powers → sync_chronicle_producers` + `push_power_event` 单发；删 T6b 重复 `drain_session_events/session_events`（保 main `host.rs:853/858`），`restore_from_bytes_with_registry` 套 main `restore_replay`；WSIM v3 偏移断言、8 系统计数（`bootstrap.rs`）同步。
4. **生产接线 + 遗留**（P1-3/P1-4）：`new_from_bundle_with` 与 `restore_session`/WSIM 读档接 `from_content_bundle` + `install_power_registry`/`restore_from_bytes_with_registry`；`has_fire` 外部火源（`mark_fire` 提 `pub` 并在 `wx` 火态写入/读档恢复处调用）——若排期不允许，须在合并提交里显式登记 backlog 并由主进程裁决延后。

建议顺手（P2）：RealDriver 去重 `PowerRefused` 双 TraceEvent（P2-1）；`powers_session.rs` 头部/函数名清理（P2-5）；`v0_slice.ron` heal radius（P2-7，T7）。

---

## 8. 分支报告一致性（`tmp/recovery/T6b-powers-wire.md`）

- 报告 tip `1887390` 与代码一致；§4 测试数字与独立实跑一致（powers_session 18、powers_real_driver 4、powers_world_hash 2、bootstrap 24、content_alignment 6、session_root 47、lib powers 33；lib 455/headless 88 未独立复核）。
- 报告 §2 声明「合并时按 D4 删内联」——**尚未落到代码**，仅声明（P1-2）。
- 报告 §5 `PowerRefused = 2` 与产物 `t6b-out/trace.jsonl` 实际 **3** 条不符（P2-1）；其余 `PowerUsed = 6` 与 `affected` 数值与 trace 一致。
- 报告 §7 遗留 1/2/6/7 与实读一致（from_content_bundle 不覆盖 params、WBPW 无 history、heal radius、WBPW/16H 未写）；**漏报** P0-1（提交期写账本毒化 WSIM 存档/违反 V0-01 与 main 测试）、P1-1（T2 解码臂）、P1-3（生产未接线）、P1-4（`mark_fire` 仍 `pub(crate)` 未修）。

---

## 9. 证据与限制

- 日志：`tmp/recovery/rt6b-powers_session.log`（08c68c6 时 9 项）、`rt6b-tip2.log`（1887390：powers_session 18 / session_root 47 / lib powers 33 / powers_world_hash 2 / powers_real_driver 4）、`rt6b-suite.log`（08c68c6：session_root 47 + lib powers 33 + powers_world_hash 2）、`rt6b-merged*.log`（main@d259265 × 08c68c6 及旧 main 自测）、`rt6b-merge2.log` / `rt6b-merge2b.log`（main × 1887390：patch 前 8/12 FAIL、patch 后 12/12 ✓）、`rt6b-x34*.log`（tip × 旧 T3+T4 分支）。
- 探针（临时 `tests/zz_review_probe*.rs`，已随 worktree 删除）：提交期 OOB → WSIM `restore_from_bytes` 失败（inherent + trait 两路径）；Undo/Pause 经 `save_bytes` 往返（1887390：Undo → `Ok(253)`→restore OK；trait `Pause/Step/Speed/Undo(0)/Undo(99)` 均 `Refused`；绕过 submit 的 `Pause` 阶段 1 拒绝且 `save_bytes Ok(186)`）；合并树单条 fire 双写 `facts=2`；T2 读档后 `history_len` 1→0、`powers` 指纹变、续跑一致。
- 限制：`cargo clippy -D warnings` 与全 workspace 未独立复核；main 在审校期间多次推进，最终冲突面按 main@`ecfd0ba`（与 `db43093` 同 5 文件）；T2/T4 合成树用手工 patch/解冲突（仅探针、未提交），不代表官方合并提交；`from_content_bundle` 仅用独立 Python 脚本核对 52 条元数据与顺序（非 Rust 测试）；临时 worktree `review-t6b / -main / -merge / -merge2 / -x34 / -x34b` 与 `E:\rust\target-review-t6b` 已删除；未改分支、未 commit、未 push。
