# V0-T5 Fauna 持久化编解码 + `SimView::entity_ext` · 独立审校（任务 `review-t5`）

**被审**：`feat/v0-T5-fauna-save-view @ f602f94`（`feat(sim): V0-T5 fauna encode/decode for save/restore + SimView::entity_ext 13-field mapping + tests`；基线 `main@4f5525d`，ahead 1 / behind 5）。**对照**：`main @ f67303a`（含 `patrol-d-r2`、`hardening-s-batch-1`）。**依据**：`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` §4.1/§4.2 T5、W2/W4、§5.2；分支报告 `docs/V0_T5_FAUNA_SAVE_VIEW_REPORT.md`；`synthesis/qa/verify-v0-live-run*.md`；`wb_api/src/view.rs`；`wb_sim/src/fauna/*`；`wb_sim/src/session/{host,systems,view_source,save,tick}.rs`。

---

## 0. 结论

| 项 | 值 |
|---|---|
| 结论 | **有条件通过（Conditional Pass）**：编解码/视图/单测交付质量高，但任务卡 T5 的**核心接线（FaunaSystem 进 `from_bootstrapped`、真存档 16G、FaunaEvent→编年史）在本分支未完成**（分支报告 §8.1–8.3 自认，依赖 T2/T3/T4） |
| 评分 | **7.0 / 10** |
| P0 / P1 / P2 | **2 / 3 / 9** |
| 可合并性 | 不可单独合入验收；须随集成（integ-t56 / T2+T3+T4）补齐 §4 的必改项后合并 |
| 与 main 漂移 | `git merge-tree --write-tree main feat/v0-T5-fauna-save-view` **无文本冲突**；语义漂移见 §2.8 |

---

## 1. 交付核对与本地复核

- 提交范围（9 文件，+2171/−20）：`fauna/snapshot.rs`（新 1019 行）、`fauna/{mod,state,system}.rs`、`session/{host,systems,view_source}.rs`、`tests/fauna_save_view.rs`（新 781 行）、`docs/V0_T5_FAUNA_SAVE_VIEW_REPORT.md`。
- 本地复核（临时 detached worktree `review-t5 @ f602f94`，`CARGO_TARGET_DIR=E:\rust\target-review-t5`，`--locked`；用后已 remove worktree + 删 target）：
  - `cargo test -p wb_sim --test fauna_save_view --test behaviors --locked`：**fauna_save_view 16 passed / 0 failed；behaviors 38 passed / 0 failed**；
  - `cargo test -p wb_sim --lib fauna::snapshot --locked`：**5 passed / 0 failed**（21 = 16 + 5，与报告一致）；
  - 未复跑 `fmt` / `clippy` / 全 workspace（按报告 §7 称 2224 passed；本审校只验证 wb_sim 三组）。
- 验收对照（任务卡 T5，`V0_INTEGRATION_WIRING_PLAN.md:651-656` / `:710`）：

| 验收项 | 分支现状 | 判定 |
|---|---|---|
| `from_bootstrapped` 注册 `FaunaSystem`（`fauna_system_from_initial_fauna`）；非 bootstrap 路径注册空 `FaunaSystem` | **未做**（`host.rs:503-530`、`host.rs:661-679` 无 fauna；`host.rs:730` 仅存 `bootstrap_fauna: Some(fauna)`） | ❌（P0-1） |
| 240 tick 后 `view().in_rect(全图)` 含 `EntityKind::Agent` 动物 | 仅测试内 `sim.register_system(Box::new(sys))` 手工注册后可达成（`tests/fauna_save_view.rs:371-387`）；默认会话 0 动物 | ❌（P0-1） |
| `entity_ext(fauna_perm, Agent)` 返回 `EntityExtView{species, anim, action}` | ✅ 13 字段全部映射并有逐项断言（`tests/fauna_save_view.rs:493-561`） | ✅ |
| save@120→load 动物数/`state_hash` 一致 | 仅 `SimSystem::encode_state/decode_state` 级 roundtrip（测试 9）；`SimSession::save_bytes/restore_from_bytes` 仍是**回放型**（`session/save.rs:346` 只存配置+命令日志；`host.rs:1242` 重建重放），**不写 16G、不调用系统 encode/decode**，读档后手工注册的 `FaunaSystem` 丢失 | ❌（P0-2，依赖 T2） |
| `EventLog` 含动物 Born/Died/Predation | 未接：`append_fauna_events` 在 `tick.rs`/`host.rs` 无调用；`FaunaSystem::last_events` 无消费者（`system.rs:160-162` 仅存入自身） | ❌（P1-3，依赖 T4） |
| `cargo test -p wb_sim --test behaviors` 保持绿 | ✅ 38 passed（本地复核） | ✅ |
| 门禁命令 `--test fauna_session`（计划 §5.2:710） | 分支无 `tests/fauna_session.rs`（仅 `fauna_save_view.rs`），该命令会报 no test target | ⚠（P2-1） |

---

## 2. 逐项审校

### 2.1 FaunaSystem 注册进 `from_bootstrapped` 与系统表一致性（P0-1）

- `crates/wb_sim/src/session/host.rs:503-530`（`from_world_inner`）与 `:661-679`（`from_bootstrapped`）均只 push 6 个内置系统（econ/life/poli/ai/story/weather），**没有 fauna**；`BootstrappedState.fauna` 被原样存入 `bootstrap_fauna`（`host.rs:730`），`fauna_system_from_initial_fauna`（`fauna/v005.rs:174`）在 `crates/wb_sim/src` 内无任何调用方（仅 `tests/behaviors.rs:1705` 手工调用）。
- 计划 §4.1 系统表要求 `Phase::Cycle, order 40, name "fauna"`；`FaunaSystem` 的 `phase/order/name` 正确（`fauna/system.rs:120-138`），`sort_systems` 会按 `(phase, order, name)` 排到 `poli(30)` 之后、`story(Phase::Event)` 之前，与计划一致。
- 报告 §8.1 以「main `tests/bootstrap.rs:860`、`tests/session_root.rs:85/625/845` 断言 6 系统」为由推迟。**审校意见**：推迟本身可理解（避免与 T3/T4/T6 冲突），但这是 T5 任务卡第一目标，不能作为「T5 已完成」；集成必须同时改：
  - `from_bootstrapped`：先 `let fauna = state.fauna.clone()`（或先构造再存 `bootstrap_fauna`），`fauna_system_from_initial_fauna(config.seed, size_u16, size_u16, &fauna, FaunaConfig::default())` → `systems.push(Box::new(fauna_sys))`；
  - 非 bootstrap 路径（`from_world_inner`）：`enable_builtin_systems` 时 push `Box::new(FaunaSystem::with_builtin(config.seed, size, size))`（计划「推荐」；若选不注册则须显式记录偏差）；
  - 同步 main 断言：`session_root.rs:87/627/847` 的 `system_count()==6`、`session_root.rs:84-85` 的 `system_names()` 全序（预期 `["weather","ai","econ","life","poli","fauna","story"]`）、`tests/bootstrap.rs:860`；并重录受影响金值（`"fauna"` 进总摘要 + `PartsHash.elements`，见 §2.2）。
- 旁证：T3 审校（`impl-review-v0-T3-T4.md`）记录 T3 分支 `from_bootstrapped` 已含 fauna（6 系统），集成时勿重复 push（`DuplicateSystem`）。

### 2.2 `encode_state`/`decode_state` 全字段覆盖与 `state_hash` 一致性（通过）

逐字段比对 `fauna/state.rs` / `species.rs` / `events.rs` 与 `fauna/snapshot.rs`：

- `FaunaState`：`seed/width/height/tick/slice_cursor/next_id/cfg(4)` 全编码（`snapshot.rs:637-648`）；`species` 表按 `iter()`（id 升序，`species.rs:548`）逐条编码 26 字段（`snapshot.rs:304-335`，与 `FaunaSpeciesDef` 一一对应）；`entries` 逐槽保留空洞（`:655-664`）；`free` 链保序（`:666-669`）；`stats` 16 项（`:585-606`）；待 drain `events`（`:672-675`）；`FaunaEntry` 21 字段含 `target/target_cell/last_event/last_event_tick/last_chunk`（`:438-460`）；`FaunaEvent` 9 字段（`:529-539`）。
- 派生数据重建：`alive_count`/`species_counts` 由个体表重算（`:726-747`），`id_to_slot` 稠密表重建（`:776-781`），`rebuild_spatial_index()`（`:794`）；`scratch_order` 为瞬态。`free` 与空槽位一一对应校验（`:748-764`）。
- `state_hash()`（`state.rs:1060-1167`）覆盖 tick/alive_count/next_id/slice_cursor/entries 全字段/cfg/16 统计/events/物种表；T5 编码覆盖其**全部**字段并额外含 `seed/width/height/pos.layer/free`。`FaunaSystem::state_hash` = `mix64(state_hash ^ total_events·const)`（`system.rs:165-167`），`WBSF` 含 `total_events`（`snapshot.rs:820`）。**读档前后哈希逐位一致**（测试 1/2/4/9/16 断言）。
- `SimSystem::encode_state/decode_state`：`FaunaSystem` 实现正确（`system.rs:140-152`）；空载荷 no-op（与 trait 默认一致，`systems.rs:104-112`）；先完整解码再 `*self = decoded`，失败原子保持原状（测试 10）；`as_any/as_any_mut` 正确（`:124-130`）。
- `SUB_16G_FAUNA`（=7）TLV 辅助（`snapshot.rs:873-900`）与 `WorldSection::decode` 跳过、`subzone_tags`、与 16B 共存测试（测试 14）通过；`decode_fauna_subzone` 无子区返回 `Ok(None)`、坏 TLV/坏载荷返回 `CorruptSnapshot`。
- 小缺口（P2）：
  - `decode_snapshot` 不校验 `needs.hunger/energy ≤ 1000`、`hp ≤ def.max_hp`、`layer`（任意 u8 接受）、`cfg`（任意 u32）、`events.len() ≤ cfg.max_pending_events`；`target`/`target_cell` 只校验 id 范围不校验目标存活（`snapshot.rs:462-527`）。
  - `put_species_def` 写 `name.len()` 为 u64（`:306`），但解码限 `MAX_NAME_BYTES=255`（`:339`）——名称 >255 B 的注入物种表可编码不可解码（内置表无风险）。
  - `state_hash` 不含 `free` 链顺序（`state.rs:1060-1094`，**main 既有**）；T5 编码已保序且测试 2 验证「恢复后 spawn 复用同槽同 id」，但仅靠哈希校验的恢复路径（T2 `world_hash` 交叉校验）不能发现 free 顺序被篡改。

### 2.3 `SimView::entity_ext` 映射与 verify-v0 空字段根因（P1-2）

实现（`session/view_source.rs`）：
- `SimView.ext_entities: Vec<EntityExtView>`（`:72`），`SimView::new` 按 `(id.raw(), kind_rank(kind))` 排序（`:95`），`entity_ext` 二分 O(log n)（`:174-180`），错 kind/未知 id → `None`；`ext_entity_count()`（`:131-133`）；快照按值拷贝、不可变（测试 13）。
- 收集：`SimSystem::snapshot_ext_entities(&self, tick)` 默认空（`systems.rs:124-127`）；`LifeSystem` 对 `roster.iter_alive()` 调 `human_ext_view(p, tick)`（`systems.rs:346-352`，与 `snapshot_entities` 同一存活集）；`FaunaSystem` 对 `state.iter()` 调 `fauna_ext_view`（`system.rs:200-210`）；`build_view` 汇总（`host.rs:835-864`）。
- 13 字段口径（`fauna/view.rs:101-175`，**main 既有代码，T5 未改**）：`id/kind/species/action/reason/target/anim/facing(4 向)/sex/age_years/needs[4]/health_q12/name_key`。动物 `action` 由 `FaunaAction::as_u8`、`reason` 由 `FaunaReason::as_u8`、`anim=action_to_anim`、`facing=dir8_to_facing4`、`target=Agent(猎物/捕食者 perm id) 或 Cell(觅食格)`、`threat=255`（Flee）、`health_q12=hp/max_hp×4096`、`age_years=age_ticks/TICKS_PER_YEAR`。

**verify-v0「观察器 NAME/REASON/TARGET 空」根因核对**（`verify-v0-live-run.md:14/192/245`）：
1. **主因在 app 侧，T5 不触及**：`wb_app` 仍用自有 `GameSession`（`verify-v0-live-run.md:204`），观察器 `build_inspector_vm`（main `crates/wb_app/src/app_shell.rs:921-927`）直接读 `sess.life.roster`，并把 NAME/REASON/TARGET 硬编码为缺失占位（`app_shell.rs:961,977,978`；面板 `panels/inspector.rs:6`）。T5 只让 `SimView` 能返回 ext，app 消费属 T8d。
2. **NAME 恒空（即便消费 `entity_ext`）**：`human_ext_view`/`fauna_ext_view` 恒 `name_key = NAME_KEY_NONE (0)`（`fauna/view.rs:173`、`:128`），`SimView::resolve_name` 保持默认 `None`（报告 §8.4 列为 open）。→ NAME 仍空，属 V0 已知设计（`Person` 无姓名字段），T5 未改善。
3. **人类 TARGET 恒空**：`human_ext_view` 无条件 `target: None`（`fauna/view.rs:161`），`facing` 恒 `FACING_EAST`（`:163`），动作仅 `Die/Rest/Forage/Move/Idle`（`:140-150`），`Move` 仅 `Presence::InTransit`（`:146`，仅迁徙出发时置位，`life/events.rs:1257`）→ SimSession 中绝大多数人恒 `Idle/Safe`，永远不会是 `ACTION_MOVE`；`Die/Move` 时 `reason=REASON_NONE`。
4. **REASON 部分改善**：人类 Idle→`REASON_SAFE(14)`、Rest→`REASON_RESTING(7)`、Forage→`REASON_HUNGRY(1)`；动物 `reason` 取状态机值（Wander 且移动时 `None`、Idle 时 `Safe`）。动物 `target` 仅 Flee/Hunt/Forage 非空。

**结论**：T5 的映射本身正确且测试充分（测试 11–13、15），但对 verify-v0 三个空字段只解决了「人类 REASON 可非空、动物 REASON/TARGET 可非空」；**NAME 仍恒空、人类 TARGET 仍恒空、app 仍未消费** → 列为 P1-2（V0-P07 观察器在 T8d + 姓名表前不会真正修复；集成时需在验收说明中写明，不应把 V0-P07 记为由 T5 关闭）。

### 2.4 FaunaEvent→编年史桥（P1-3）

- `append_fauna_events`（`fauna/events.rs:264`）在分支 `crates/wb_sim/src/session/` 与 `tick.rs` 中**无调用**；`FaunaSystem::step` 每 tick `drain_events()` 后仅覆盖 `last_events`（`system.rs:160-162`），`total_events` 累加；`last_events` 无消费者。
- 计划 §4.2 T5「`FaunaEvent` 进入 T4 的 ChronicleBridge」；分支报告 §8.3 明确推迟 T4。`main` 当前也没有 T4 桥（`tick.rs` 仅 `ingest_story`）。集成 T4 时注意：
  - 在 `StorySystem::step` 之后、`ingest_story` 之前，从 `system_as::<FaunaSystem>().last_events()` 调 `append_fauna_events(&mut story.state_mut().log, events)`（`Spawned` 由桥跳过）；
  - `last_events` 已随 `WBSF` 持久化（`snapshot.rs:823-826`），但 T4 游标/去重集若不持久化，读档后会重复 append（见 T3/T4 审校 B-P1-4）。

### 2.5 确定性（通过）

- 无 `HashMap`/`HashSet` 迭代序：`species_counts` 为 `BTreeMap`（`state.rs:652`）；物种表 `from_defs` 按 id 排序（`species.rs:224`）；`entries` 按槽位、`free` 保序、`events` 保序编码；无墙钟/`Instant`/`SystemTime`/全局 RNG。
- 编码两次逐字节一致、解码两次一致（测试 3）；`save@40 → restore → 150 tick` 每 tick `state_hash`、`len`、drain 事件一致（测试 4）；事件流 40 tick 逐条一致（测试 16）；`FaunaState` 随机流仅依赖 `(seed, id, tick)`（既有）。
- 新增代码无 `unwrap()/expect()/panic!/unreachable!`（`snapshot.rs` 全部 `unwrap/expect` 均在 `#[cfg(test)]` 内，`snapshot.rs:906-1019`）。

### 2.6 性能与分配（P1-1 + P2-4）

- 每 tick：`FaunaSystem::step` 未改，无新增分配（`drain_events` 为 `mem::take`）；`snapshot_ext_entities` 不在 `step` 调用，仅 `build_view()` 时调用。
- 每次 `world_view()`/`view()`：`build_view` 对全部系统各建 `Vec`；`FaunaSystem` 被遍历两遍（`snapshot_entities` + `snapshot_ext_entities`），每动物 `species.get` 线性扫描 8 物种，再 `sort_by_key` O(n log n)（`host.rs:840-844`、`system.rs:200-210`、`view_source.rs:95`）。V0 规模可接受；app 若逐帧调用需注意（P2-4）。
- **解码内存放大（P1-1）**：`decode_snapshot` 对不受信的存档字节：
  - `width/height` 为 u16 且**无上界**（`snapshot.rs:694-695`）→ `FaunaState::new` → `SpatialIndex::new(width,height)`（`state.rs:532-549`）`vec![Vec::new(); cols*rows]`；`width=height=65535` 时 `cols=rows=4096` → 16,777,216 × 24 B ≈ **384 MiB** 来自约 200 字节的空快照；世界合法尺寸 ≤ 2048（`host.rs` `SimConfig::validate`）。
  - `Vec::with_capacity(entries_len)`（`snapshot.rs:724`，上限 1,000,000 × `size_of::<Option<FaunaEntry>>` ≈ 80–88 B → ~85 MiB）、`events`（`:768-769`，1M × ~48 B）、`last_events`（`:844-845`，1M × ~48 B）、`free`（`:750`）均按**声明计数**预分配，未按剩余字节钳制。
  - `next_id` 上限 `1<<24`（`:78,699`）→ `seen_ids = vec![false; next_id]`（`:725`，16 MiB）+ `id_to_slot = vec![u32::MAX; next_id]`（`:776`，64 MiB），在读完 header 后即分配。
  - 与 main `f67303a`（`patrol-d-r2` / `hardening-s-batch-1`）在 `session/save.rs` 建立的 D-28 规范（「`Vec::with_capacity` 按声明条数 vs 剩余字节可容纳条数取小，避免小载荷声明巨量条目造成内存放大」）**不一致**；建议：`width/height` 限 `1..=2048`（或由调用方传入期望尺寸校验）、`entries/events/last_events` 容量按 `remaining()/MIN_RECORD_BYTES` 钳制、`next_id` 与 `entries_len` 关联上限。

### 2.7 测试覆盖（P2-1）

- 16 集成 + 5 单元，覆盖：空/满状态 roundtrip、全字段扰动 + 空洞 + free 顺序、确定性、save@40→150 tick 续跑、容量/物种上限、空间索引重建、坏载荷/枚举/结构模糊、`SimSystem` encode/decode 往返与原子性、13 字段逐项、人类 ext 与 `human_ext_view` 一致、快照不可变、16G 子区与 `WorldSection` 跳过/共存、人+动物混合排序与唯一性、事件流恢复。
- 缺口：无 `tests/fauna_session.rs`（计划门禁 `--test fauna_session` 落空）；无 `from_bootstrapped` 路径 / 240 tick 含 Agent 的验收测试（因未注册）；无「真会话 save_bytes→restore_from_bytes 保留动物」测试（依赖 T2）；无 `WBSF`/`WBFA` 模糊/变异 fuzz（仅有槽位区逐字节掩码 5 种）；测试 9 只比 `last_events().len()`（靠 re-encode 字节相等间接覆盖内容）。

### 2.8 与 main 5 commits（`4f5525d..f67303a`）的漂移

- 文本冲突：**无**（`git merge-tree --write-tree main feat/v0-T5-fauna-save-view` 产出 `f6038b2a…`，无冲突标记）。main 改动 `session/host.rs` 位于 `SimConfig::validate`/`restore_from_bytes` 文档（`:77-90,160-200,1244-1252`），T5 改 `build_view`（`:835-864`）与 `compute_state_hash`（`:1158-1166`），互不重叠；`session/mod.rs`、`session/save.rs`、`tests/session_root.rs` 由 main 单方改动。
- 语义漂移：
  1. **加固规范**：main `f67303a` 的 `state_payload_meta`/`decode_state_payload` 容量钳制与 `MAX_RESTORE_TICKS` 未反映到 T5 解码器（P1-1）。
  2. **系统数/金值**：main `session_root.rs:87/627/847` 断言 `system_count()==6`、`:84-85` 断言 `system_names()`；注册 fauna 后变 7，且 `compute_state_hash` 新增 `"fauna" => parts.elements`（`host.rs:1165`）会改变所有注册 fauna 会话的 `world_hash`/`parts.elements`（main 此前 `elements` 恒零）。无 fauna 的既有金值不变。
  3. main `2e41d23` 的「expect/panic 红线」：T5 生产代码无新增 unwrap/expect/panic，符合。
  4. `wb_sim/src/lib.rs` main 新增 `observatory` 模块，与 T5 无交集。

---

## 3. 问题清单（文件:行号）

### P0（验收阻断，须在集成补齐）

| ID | 位置 | 问题 |
|---|---|---|
| P0-1 | `crates/wb_sim/src/session/host.rs:503-530`、`:661-679`、`:730` | `FaunaSystem` 未在 `from_bootstrapped`（`fauna_system_from_initial_fauna`）或 `from_world_inner`（空 `FaunaSystem`）注册；`bootstrap_fauna` 仅存放不消费。任务卡 T5 首要目标与「240 tick view 含 Agent」验收在默认会话不可达；系统表仍 6 项。 |
| P0-2 | `crates/wb_sim/src/session/save.rs:346`、`host.rs:1225/1242`、`fauna/snapshot.rs:873-900` | 真存档/恢复路径仍是回放型，不写 `SUB_16G_FAUNA`、不调用 `SimSystem::encode_state/decode_state`；`restore_from_bytes` 重建后手工注册的 `FaunaSystem` 丢失 → 「save@120→load 动物数/state_hash 一致」验收不可达（16G 辅助函数已就绪，待 T2 接线）。 |

### P1（应修 / 集成必改）

| ID | 位置 | 问题 |
|---|---|---|
| P1-1 | `fauna/snapshot.rs:694-707,724-725,750,768-769,776,783,844-845`（`fauna/state.rs:532-549`） | 解码内存放大与缺上界：`width/height` 未限 → `SpatialIndex` 最多 ~384 MiB；`entries/events/last_events/free` 按声明计数 `with_capacity`（最多 ~85+48+48 MiB）；`next_id ≤ 1<<24` → 16+64 MiB。与 main `f67303a` D-28 加固规范不一致；小损坏/恶意存档可致 OOM/abort。 |
| P1-2 | `fauna/view.rs:161,163,173`、`session/view_source.rs`（无 `resolve_name`）、main `wb_app/src/app_shell.rs:921-927,961,977,978` | verify-v0「观察器 NAME/REASON/TARGET 空」仅部分改善：NAME 恒 `name_key=0` 且 `resolve_name` 未实现 → 恒空；人类 `target` 恒 `None` → TARGET 恒空；人类 `Move` 仅 `Presence::InTransit` → 几乎恒 `Idle/Safe`；且 `wb_app` 仍用自有 `GameSession`、观察器硬编码三字段缺失，根本不消费 `WorldView::entity_ext`（T8d）。 |
| P1-3 | `fauna/system.rs:160-162`、`session/tick.rs`（无调用）、`fauna/events.rs:264` | `FaunaEvent` 未进编年史：tick 未调 `append_fauna_events`，`last_events` 无消费者；验收「`EventLog` 含动物 Born/Died/Predation」不可达（依赖 T4；读档后须防重复入账）。 |

### P2（建议 / 记录）

| ID | 位置 | 问题 |
|---|---|---|
| P2-1 | `crates/wb_sim/tests/`（无 `fauna_session.rs`） | 计划门禁 `cargo test -p wb_sim --test fauna_session --test behaviors` 落空（实际 `fauna_save_view.rs`）；缺 from_bootstrapped/240 tick/真存档恢复测试与 `WBFA/WBSF` 变异 fuzz。 |
| P2-2 | `fauna/system.rs:148-149` | `decode_state` 把所有 `FaunaError`（含 `CorruptSnapshot(&'static str)` 原因）压成 `SimError::Decode("corrupt fauna system state")`，丢失诊断。 |
| P2-3 | `session/view_source.rs:95,174-180` | `ext_entities` 不去重；若未来系统（T6 PowerSystem/物品等）与现有系统对同一 `(id, kind)` 投影 ext，`binary_search_by_key` 返回任意项且 `ext_entity_count() != entity_count()`。 |
| P2-4 | `session/host.rs:840-844`、`fauna/system.rs:200-210` | `build_view()` 每次调用两遍遍历 fauna + 每动物线性 `species.get` + 排序分配；`encode_snapshot` 无容量预估（`snapshot.rs:636`）。 |
| P2-5 | `fauna/snapshot.rs:306,339` | 物种名 >255 B 可编码不可解码（内置表无风险）。 |
| P2-6 | `fauna/view.rs:140-150` | 人类动作/朝向为静态派生（恒 `FACING_EAST`，SimSession 中几乎恒 `ACTION_IDLE/REASON_SAFE`），与 app 观察器 `activity.walking` 口径不一致（T8d 需统一）。 |
| P2-7 | `fauna/system.rs:67-73` | `from_state` 重置 `total_events=0/last_events=[]`，与 `from_encoded` 语义不同，易误用（应文档化或改用 `from_encoded`）。 |
| P2-8 | `fauna/state.rs:1060-1094` | `state_hash` 不含 `free` 链顺序（main 既有）；T5 编码已保序但仅靠哈希校验不能发现 free 篡改。 |
| P2-9 | `docs/V0_T5_FAUNA_SAVE_VIEW_REPORT.md` §7 | 本审校只复跑 wb_sim 三组测试（21+38 全绿）；fmt/clippy/全 workspace 未复核。 |

---

## 4. 集成必改项（integ-t56 / 合并前）

1. **注册 FaunaSystem（P0-1）**：在集成分支的 `SimSession::from_bootstrapped`（`host.rs`）用 `fauna_system_from_initial_fauna(seed, size_u16, size_u16, &fauna, FaunaConfig::default())` push（与 T3 已含的 fauna 注册去重，防 `DuplicateSystem`）；非 bootstrap 路径 `from_world_inner` 在 `enable_builtin_systems` 时 push `FaunaSystem::with_builtin(seed, size, size)`（或记录不注册偏差）；更新 `session_root.rs` 6→7 系统断言/`system_names()` 全序、`tests/bootstrap.rs` 与受影响 `world_hash` 金值（`"fauna"` 摘要 + `parts.elements`）。
2. **接 16G 真存档（P0-2）**：T2 的 `SessionSaveSource::write_sections` 写 `SUB_16G_FAUNA`（`FaunaSystem::encode_state()` / `encode_fauna_subzone`，勿重复写 tag）；`restore_session`/`restore_from_loaded` 解码 16G 并替换/注册 `FaunaSystem`（缺失时对期望 fauna 的会话报错而非静默空），纳入 `world_hash` 交叉校验；补「save@120→load 动物数/state_hash/续跑一致」集成测试（计划验收命令）。
3. **修解码加固（P1-1）**：`decode_snapshot` 对 `width/height` 设上界（≤2048 或与传入尺寸比对）、`entries/events/last_events/free` 的 `with_capacity` 按 `remaining()/MIN_RECORD` 钳制、`next_id` 设更紧上界；`decode_system_state` 同样钳制 `last_events`；加小载荷大计数拒绝测试（对齐 main D-28 与 patrol-D r2 测试风格）。
4. **事件桥 + 观察器验收口径（P1-2/P1-3）**：T4 的 `ChronicleBridge` 在 tick 末尾从 `FaunaSystem::last_events()` 调 `append_fauna_events`（读档后重置游标防重放）；T8d 把 `wb_app` 观察器改为消费 `SimSession::world_view().entity_ext` + `resolve_name`，并在验收中如实标注 NAME（`name_key=0`）与人类 TARGET（恒 `None`）在 V0 仍为空——不要把它记为 T5 已修复。

---

## 5. 证据与清理

- 被审 commit：`f602f94`（分支 `feat/v0-T5-fauna-save-view`）；`main @ f67303a`；`git log --oneline main..feat/v0-T5-fauna-save-view` = 1 commit；`git diff --stat main...feat/v0-T5-fauna-save-view` = 9 files / +2171 / −20。
- 测试输出：fauna_save_view 16 passed；behaviors 38 passed；wb_sim lib `fauna::snapshot` 5 passed（`--locked`，debug profile，临时 worktree `E:/新worldbox项目调查/game-worktrees/review-t5`，`CARGO_TARGET_DIR=E:\rust\target-review-t5`）。
- 清理：临时 worktree 已 `git worktree remove --force`，`E:\rust\target-review-t5` 已删除；未改分支源码、未 push、未打印 token。
- 对照文档：`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` §4.1/§4.2/§5.2；`synthesis/qa/verify-v0-live-run.md`（:14,:192,:204,:245）；`synthesis/qa/impl-review-v0-T3-T4.md`（T3 已含 fauna 注册、T4 桥游标持久化）；分支报告 `docs/V0_T5_FAUNA_SAVE_VIEW_REPORT.md` §8。
