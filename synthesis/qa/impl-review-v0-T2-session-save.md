# V0-T2 `SimSession` 真实段存档/恢复 + WBH2 `world_hash` · 独立审校报告（任务 `review-t2`）

> 被审分支：game 仓 `feat/v0-T2-session-save @ 202fa68`（基线 T1 `f47f063`；`467f9bd` 合入 main@`4f86b59`；相对 main@`f67303a` ahead 3 / behind 16）
> 审校日期：2026-12-21｜只读审校（临时 detached worktree `game-worktrees/review-t2` 与独立 target `E:\rust\target-review-t2`，用后已清理）
> 依据：`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` §3 W2 / §4.2 T2 / §5.3 R1/R2/R10、`synthesis/qa/state-hash-coverage-audit.md`（G1–G20）、`docs/V0_T2_SESSION_SAVE_REPORT.md`（分支内）、`wb_api/src/save/seg.rs`、`wb_api/src/session.rs`、`wb_save/src/{session_io,terrain,world_hash}.rs`。
> 评分：**8.0/10｜有条件通过（Conditional Pass）｜P0 = 0，P1 = 4，P2 = 13**；可集成，须按 §6 集成必改项在合入提交内处理。

---

## 0. 结论摘要

T2 的主线设计正确且落地质量高：`SimSession` 从「段 16 WSIM 回放」切换到「规范段 5/6/7/8/11/14/16/18 + `SUB_16E_SIM_SYSTEMS` 全量系统状态 + `SUB_16F_SIM_RUNTIME` + `SUB_16W_WHEEL`」、`restore_from_loaded` 不进重放循环直接重建、`world_hash` 统一为 `compose_world_hash(..., b"sim", ...)`（`roster_bytes`/`facts_bytes` 复用 `wb_api::save::seg` 单源），6 个内置系统全部实现 `encode_state/decode_state` 且恢复后逐系统 `state_hash` 一致；库代码无 `unsafe`、无 `unwrap/expect/panic`；12 项 `save_v0_roundtrip` 测试、3 项 headless 测试实跑通过；与当前 main（`f67303a`）试合 **0 冲突**、自动合并后可编译且 `save_v0_roundtrip`/`session_root`(47)/`session_codec_roundtrip`(3) 全绿。

主要缺口集中在**可扩展性/接口**与**校验完整性**：
1. `decode_sim_systems` 对系统名做 6 项硬编码 match，且恢复路径**不调用** `SimSystem::decode_state`；任何额外注册系统（T5 `fauna`、T6 `powers`、自定义系统）都会被写入 16E 但恢复时返回 `E-SAVE-SIM-SYSTEM-UNKNOWN`；报告 §6.1「16E 自动覆盖新增系统」不成立。这是与 T5/T6 集成的最大阻断点。
2. `restore_from_loaded` 的段 6 只交叉校验 `hw[0]`/`hw[5]`，`hw[6]/[7]/[9]/[10]/[12]` 的 1 字节翻转/篡改会被接受（测试的 1 字节翻转列表也恰好跳过了段 6）；16B/16C/16W 缺失被静默接受（缺 16W 时时间轮 ops 如 `AUTO_SAVE` 无声丢失）；段 18 为空跳过 18D 校验。
3. D-28 同类预分配放大：`state_codec` 的 `Vec<T>::dec` 仅以 `len > r.remaining()`（1 B/元素）兜底后 `Vec::with_capacity(len)`，对 `Person/HistoryEvent/Slot/Command` 等大元素可按 `sizeof(T)` 倍放大（本分支旧路径 `session/save.rs:442-463` 仍保留 4M/1M 预分配，main 已修，集成不得回退）。
4. `SimSessionDriver::restore_session` 对 `build_bundle_from_source` 的**任意**错误回退 `restore_from_loaded_unverified`，内容源可读但损坏时会静默跳过 `content_hash/rule_hash` 校验。

---

## 1. 门禁复跑（独立 target `E:\rust\target-review-t2`）

| 项目 | 结果 |
|---|---|
| `cargo check -p wb_sim --tests --locked`（`202fa68`） | exit 0 |
| `cargo test -p wb_sim --test save_v0_roundtrip --locked`（`202fa68`） | **12 passed / 0 failed**（2.65 s） |
| 试合 main@`f67303a`（`git merge --no-commit --no-ff main`，detached worktree） | **0 冲突**（seg.rs/claim/rules/lib/host/mod/save/session_root 全部自动合并；T1 的 seg.rs 与分支 f47f063 仅差 `SUB_16E_SIM_SYSTEMS` 常量 + 1 处文档链接） |
| 试合后 `cargo check -p wb_sim --tests --locked` | exit 0 |
| 试合后 `cargo test -p wb_sim --test save_v0_roundtrip --test session_root --locked` | exit 0（`session_root` **47 passed**；`save_v0_roundtrip` 通过） |
| 试合后 `cargo test -p wb_headless --test session_codec_roundtrip --locked` | **3 passed / 0 failed**（5.67 s，含 1024² WBSV ≤ 8 MiB 与 1 字节翻转/截断拒载） |
| 库代码红线扫描 | `#![forbid(unsafe_code)]`（根 lint `unsafe_code = "forbid"`）；T2 新增/改动库路径无 `unsafe`、无 `unwrap()/expect()/panic!()`（`v0_save.rs` 仅 `#[cfg(test)]` 内使用）；唯一 `debug_assert!(false)` 在 `state_codec.rs:456`（见 P2-6）；`wb_sim` 未新增依赖（仍不依赖 `wb_save`）；`wb_api` 仍仅依赖 `wb_core` |

未复跑全 workspace（E 盘/内存约束；分支报告称 2187 passed；试合抽查关键三套件全绿）。

---

## 2. 实现核查（对照 W2 §2 映射表）

### 2.1 规范段（`crates/wb_sim/src/session/v0_save.rs:154-191` `write_v0_sections`）

| 段/子区 | 字节/格式 | 核查结论 |
|---|---|---|
| 5 `clock` | `ClockRecord` 32 B，`seq = clock_seq() = CommandQueue::applied_through()`，`world_seed = meta.seed` | 与 `wb_save::WorldMeta.seq` 口径一致（`sim_save::world_meta_of` 亦用 `applied_through()`）；偏离 W2 文本 `next_auto_seq`，报告 §4 给出 A-P1-1 理由，可接受但需裁决落档（P2-5） |
| 6 `highwater` | `encode_highwater(highwater13())` 104 B | 域 0=`roster.id_highwater()`（=max issued id，与 `wb_save::check_ledgers`「entity id ≤ highwater[0]」相容）、5=`last_event_id`、6=max(econ id+1, poli settlement raw, household id)、7=realm max、9=`hazards.next_id-1`、10=`weather.next_id-1`、12=0；单源 `highwater13()` 同时供 WBH2（`v0_save.rs:93-128`） |
| 7 `roster` | `LifeSection`（`WBR2`，persons=alive 按 id 升序、households 按 id 升序、members 升序） | `PersonRecord` 字段映射完整（`v0_save.rs:246-334`）；`iter_alive` 基于 `BTreeSet` 严格升序，满足 `LifeSection::decode` 的 `UnsortedIds` 校验；**仅作交叉校验/审计**，权威源为 16E |
| 8 `kin_edges` | `encode_kin`（`WBK2`） | 由 `mother/father/partner` 派生：父/母→子女 kind=1、子女→父/母 kind=0（与 `seg.rs:1255`「0 父母、1 子女、2 配偶」的 to-相对-from 约定一致）、伴侣 kind=2 flags=1；排序去重（`v0_save.rs:339-376`）；`RelGraph` 全量在 16E |
| 11 `jobs_ops` | `JobsSection`（`WBJ2`） | `jobs=[]`（`AiState` 无持久工单，与 W2 允许空一致）；`cooldowns` = `life.cooldowns` 映射 `COOLDOWN_DOMAIN_LIFE|kind` 升序（`v0_save.rs:379-395`） |
| 14 `facts` | `encode_facts(EventRecord[])`（varint count + 44 B/条） | 与 `roster_bytes/facts_bytes` 同一映射 `event_record_from_history`（`v0_save.rs:398-417`）：`kind=ev.kind as u16`（`EventKind` `#[repr(u16)]` 0..=143 与 `ALL` 顺序一致）、`flags=(flags.bits()&0xFF)|(category.index()<<8)`（category ≤31 不溢出）、`actor/target = actor_at(0/1)`、`value=facts_hash as i64`；`decode_facts_strict` 校验非空/升序/`tick<=save_tick`/无尾随 |
| 16B `eco` | `EcoSection`（`WBE2`） | `eco_section_from`（`v0_save.rs:420-446`）饱和转换；读档与 `eco_section_from(16E econ)` 全等校验 |
| 16C `weather` | `WeatherSection`（`WBW2`） | `kind=WeatherKind::as_u8()`（与 `WeatherKind::from_u8` 双射）；cells 排序去重、`scheduled=[]`（时间轮在 16W；`ScheduledOp.kind:u16` 放不进 `ScheduledOpRecord`）；hazards `start=tick-age/end=start+ttl`（`v0_save.rs:449-492`）；读档只做头校验 + `weather_section_from(16E)` 再编码逐字节比对（绕开 T1 `WEATHER_CELL_BYTES=16` 预检口径，报告 §6.3 已登记） |
| 16E `WBSS` tag 9 | `"WBSS"` v1 + varint count + `(name, bytes)*` | 每个注册系统 `encode_state()`（`v0_save.rs:498-508`）；解码硬编码 6 个名字（见 **P1-1**） |
| 16F `WB16` tag 6 | `"WB16"` v1：`SimConfig`/`SessionConfig`/`SimMeta`、tick/epoch/revision/phase/next_auto_seq/speed/paused/step_pending/view_seq、`CommandQueue`、`command_log`、`applied_seq_order`、`pending_powers`、`SimStats`、session `BudgetGuard`、`CadenceState`（含 parts）、`world_hash_at_save`、`created_tick(0)` | 字段覆盖 `SimSession` 权威字段（`host.rs:360-398`）；未写 `edit/hook_intents/session_events/bootstrap_*`（报告 §6.4 已登记，`bootstrap_*` 对 T3/T5 有影响，见 P2-8）；`decode_runtime` 逐字段校验尾随/边界 |
| 16W `WHEEL` tag 10 | `TimingWheel<4096>`：capacity/next_serial/popped_through/cancelled/ops（全序） | `timewheel.rs:460-517` 编码全序 ops、解码按 `base=popped_through+1` 重建桶/溢出表并重算 `in_flight`；`ops.len() > capacity` 拒绝；与 `schedule_event/pop_due` 语义一致 |
| 18 `terrain` | TLV：18A 平面 RLE（chunk=32/codec=0，16 平面与 `TerrainBase` 偏移序一致、`rle.len()<1024` 回退 RAW）+ 18B 暖层（仅已分配非全零 64×64 块）+ 18D `gen_version/gen_t | "GM" u32 len | GenMeta{style, gen_content_hash=meta.content_hash, world_hash=WBH2, created_tick=0, modified_tick=tick}` | 与 `wb_save::terrain::{encode_18a, encode_18b, encode_18d_ext}`、`seg::GenMeta`（内层 `"gm"`）线格式逐项一致；`terrain()` 回退附 `warm`（`ports.rs:261-287`）；读档由 `loaded.terrain` 重建 `WorldMap` + `decode_18b_into`，终态 `build_section18(actual) == section(18)` 逐字节比对 |

### 2.2 WBH2 `world_hash`（`v0_save.rs:133-151`、`host.rs:1132-1159`）

- `world_hash()`（@400 缓存）/`compute_world_hash()`/`StateHash.world_hash` 统一走 `compose_world_hash(world, b"sim", &clock_ids, &roster_bytes, &facts_bytes)`；`clock_ids` = (tick, epoch, `clock_seq()`, seed, world_id, `highwater13()`)；`roster_bytes/facts_bytes` 与段 7/14 共用 `wb_api::save::seg::{roster_bytes, facts_bytes}`，满足 G2/「DA-06 canonical 单源」。
- `compute_state_hash` 保留 `terrain_digest` + 各系统 `part_digest` 填 `PartsHash`（econ→items、life→roster、poli→realms、ai→jobs、story→events、weather→weather）。
- 旧 `WB-SIM-WORLD-v1` 私域已移除；`restore_from_bytes`（旧回放路径）在重放前恢复 `next_auto_seq`（`host.rs:1226-1228`），使 WBH2 下 pending 命令不影响 `world_hash`（A-P1-1）且重放校验自洽。
- 测试 `world_hash_is_wbh2_compose_single_source` 用 `compose_world_hash` 同参对照，并在 @0/@400 断言 `world_hash()==compute_world_hash()`、地形改动后变化；无硬编码金值污染（未改动其他金值；`session_root` 两处适配有注释）。
- 小项：`PartsHash.terrain` 仍是 `terrain_digest`（私域 `WB-SIM-TERRAIN-v1`，仅热层），与 WBH2 的 `world_layer_hash`（热层+暖层）及 `wb_save::world_hash::parts_hash().terrain` 不同源（P2-4）。

### 2.3 `restore_from_loaded`（`v0_save.rs:956-1229`）

流程完整，**不重放命令日志**：元数据校验（size 64..=2048 且 32 倍数、style、`tick <= 1e9`）→ 段 5/6/7/8/11/14 解码 → 16 子区（16E/16F 必需）→ runtime↔meta/clock 交叉校验（缺 `world_id`/`session_config.*`，P2-7）→ 地形重建 → 16E 系统解码 → 交叉校验（段 7/8/11 与 life 全等；段 14 与 story 全等；16B/16C 与 econ/weather 全等；段 5/6 规范编码相等）→ 18D `world_hash` 比对 → `canon_world_hash() == rt.world_hash_at_save` → 16E/16F/16W/段 18 规范再编码逐字节比对 → 组装 `SimSession`（`terrain_snap`、`Scheduler::from_builtin()×2`、`EditState::new()`、时间轮、命令队列、预算、cadence、stats、pending_powers、view_seq、`chronicle_from_story`）。

- 不重放证明：`v0_save.rs:1571-1633` 清空 `command_log` 后写段恢复，tick 跳至保存刻（16）且 `world_hash` 与清空前一致。
- 恢复完整度（DA-06）：6 个内置系统全字段编解码（`LifeState` 含 roster/relations/moods/memories/health/events/deaths/archives/groups/extinct_lineages/cooldowns/stats/next_event_seq/eval_cursor；`EconState` 含 Market/Ledger/Worker/Order/stats/specs 重建；`AiState` 含 actors/board/cooldowns/macro_life（Fenwick 重建）/pending_requests/cursor/stats；`StoryState` 含 EventLog（`from_events` 重建链哈希）/chronicle/scheduler/relations/sift 标量 + `ObservationIndex::build`/`sift_full` 确定性重算；`PoliWorld` 全字段（含 events/territory_dirty/chronicled）；`Weather`+`HazardTable` 全字段（scratch 重建）），解码后逐系统 `state_hash` 一致（测试 ⑥ + ②）。
- 已登记的非持久化字段：`edit`（内置系统不写）、`hook_intents`、`session_events`、`bootstrap_fauna/bootstrap_report`、`GenMeta.created_tick=0`、chunk `last_tick/revision`。
- 已知校验缺口见 **P1-2** / **P2-2**。

### 2.4 错误处理 / 资源

- 错误码稳定：`E-SAVE-SIM-META / CLOCK / HIGHWATER / ROSTER / KIN / JOBS / FACTS / SECTION16 / MISSING-16E / MISSING-16F / SIM-SYSTEMS / SIM-SYSTEM-UNKNOWN / SIM-RUNTIME / SIM-WHEEL / TERRAIN / CROSSCHECK / WORLD-HASH-MISMATCH / META-MISMATCH / SIM-ENCODE / SIM-SCHED`；全部 `SessionError::Save(SaveError(code))`，无 panic。
- `decode_runtime`/`decode_sim_systems`/`state_codec` 有长度与 remaining 下界检查，截断/尾随/非法判别值/UTF-8 均拒绝；`SnowPack::dec` 与 `Roster::dec`（next_id ≤ 10M、id_to_slot 表）有专门上限。
- 不足：**P1-3** 预分配放大；旧 `restore_from_bytes` 路径仍受 D-24/D-28 影响（main 已修，实测合入自动保留 main 版本）；`decode_18b_into` 本地 `read_varint` 未拒绝非规范 varint（P2-11，由再编码比对兜底）。

### 2.5 测试有效性（`crates/wb_sim/tests/save_v0_roundtrip.rs`，12 项实跑全过）

- ① 段存在性/格式（{5,6,7,8,11,14,16,18}、16B/16C/16E/16F/16W、18A 头/18D GM、facts varint+44B 对照）；② 不重放恢复（tick/全哈希/命令日志/pending/暂存神力/6 系统 state_hash/逐格地形）；③ save@60→续跑至 140（含新命令）与连续跑 `StepOutcome`/`state_hash`/`world_hash` 逐步一致；④ save@430→续跑至 510 跨 @500 检查点一致；⑤ WBH2 与 `compose_world_hash` 同参对照；⑥ 6 系统 `encode_state/decode_state` 往返 `state_hash` 与再编码一致；⑦ 截断（5/6/7/14/16/18）+ 翻转（5/7/14/18、16 首字节重复子区、16E 内字节、地形 hot）+ 缺段 7/16 拒载；⑧ highwater[0]/18D world_hash/ContentBundle 篡改拒载；⑨ 无内置系统会话；⑩ 1024² 段总量 ≤ 8 MiB + 恢复一致；⑪ 18A/18B 与 `terrain()` 一致并恢复；⑫ 重复恢复/二次保存字节一致/续跑一致。
- headless 三测：真实段经 `WbsvCodec` 往返 + `restore_session`（MockContent→unverified）续跑至 @50；容器 1 字节翻转(3 处)/截断/`peek` 拒载；1024² WBSV ≤ 8 MiB。
- 不足（P2-1）：无 400 tick 续跑；save@N 未覆盖 0/1/49/50/51/399/400/401；1024² 无续跑；`restore_from_loaded(&loaded, &bundle)` 正路径与 `from_bootstrapped`/`new_session_with_bundle` 恢复未测；1 字节翻转列表未含段 6（正对应 P1-2）。

---

## 3. 与 main@`f67303a`（16 commits）的漂移

- 试合 0 冲突、可编译、关键测试绿（见 §1）。main 侧变动与 T2 的交互：
  - `crates/wb_sim/src/session/save.rs`（main +175：`state_payload_meta` / `MAX_RESTORE_TICKS` / `Vec::with_capacity` 按 `MIN_*_BYTES` 钳制 / `MAX_LOG_LEN` 等硬化）；T2 只改了 7 个函数可见性为 `pub(crate)`（`save.rs` diff +14/-14），自动合并保留双方。
  - `host.rs`（main +43：`MAX_THINK_PERIOD/MAX_BUDGET_UNITS/MAX_AI_BUDGET_UNITS/MAX_RESTORE_TICKS`、`validate` 上界、`WORLD_HASH_PERIOD=YEAR_TICKS`）；T2 改 `compute_state_hash`/`restore_from_bytes` 2 处，自动合并。
  - `ai/{claim,rules,step,utility}.rs`、`econ/state.rs`（main 去 panic/钳制）；T2 在 `claim.rs`/`rules.rs` 追加 codec impl（互不重叠）；`econ/state.rs::spec_for` 在 main 改为带回退不 panic，T2 `econ/codec.rs` 直接调用，兼容。
  - `wb_api/src/save/seg.rs`：main 的 T1（经 `cc376d6`）与本分支 T1 `f47f063` 内容一致（仅 1 处文档链接差异），T2 仅加 `SUB_16E_SIM_SYSTEMS = 9`，自动合并。
  - `wb_headless/src/sim_save.rs` main +98（文件大小预检/`state_payload_meta` 校验），T2 未触碰；集成后 `sim_save` 仍走旧回放路径（T7 待办），但受 main 硬化保护。
- 非冲突但语义需注意：main `SimConfig::validate` 增加上界（budget ≤ 1_000_000、think_period ≤ 4096）→ T2 `decode_runtime` 调用 `validate()`，旧档若超界将拒载（正常档无影响）；`WORLD_HASH_PERIOD` 现为 `TimeConsts::YEAR_TICKS`（400）不变；main `session_root.rs` 新增 12+ 用例（试合后 47 全绿）。

---

## 4. 与 T3 / T4 / T5 / T6a 的接口依赖

- **T3**（`feat/v0-T3-content-bootstrap-driver`）：`from_bootstrapped` 注入 `bootstrap_fauna/bootstrap_report` 与 bundle `content_hash/rule_hash`；T2 `restore_from_loaded` 校验 `loaded.meta.content_hash == bundle.data_hash && rule_hash == bundle.rule_hash`（正向），但 T2 `restore_session` 的 Err 回退（P1-4）与 T3 的 `new_session_with_bundle` 需并集；T2 恢复后 `bootstrap_fauna()/bootstrap_report()` 为 `None`（P2-8）——T3 测试/UI 若依赖需处理；恢复 `phase` 取 16F（修正 T3 审校 A-P1-4 的“强制 Running”）。
- **T4**（`feat/v0-T4-chronicle-producers`）：T4-P1-4 指出 `ChronicleBridge` 游标/去重集不序列化，仅回放型存档安全；T2 切到状态式恢复后空游标会重放 `LifeState.events`/重发活跃 `HazardStarted`/重 append `fauna.last_events` → 读档后账本/哈希分叉。**集成必须在 `restore_from_loaded` 里调用 T4 的 `reseed_from_state(...)` 或把游标/集合写入 16F**（P2-9）。
- **T5**（`feat/v0-T5-fauna-save-view`）：T5 已为 `FaunaSystem` 实现 `SimSystem::{encode_state, decode_state, as_any}`（`WBSF` v1）并提供 `encode_fauna_subzone/decode_fauna_subzone` 与 `SUB_16G_FAUNA=7`；T5 报告 §8.2 明确期望 T2 在 `write_sections` 追加 16G 并在 `restore_from_loaded` 解码注册。T2 当前 16E 写入会包含 `"fauna"` 名（若已注册）但解码硬编码无该臂 → `E-SAVE-SIM-SYSTEM-UNKNOWN`（**P1-1**）；且 T5 未在 `from_bootstrapped` 自动注册 fauna，集成需决定注册点并同步系统数断言/金值。
- **T6a/T6**（`feat/v0-T6a-powerruntime-borrow`）：`PowerSystem` 名 `"powers"`（`POWERS_SYSTEM_NAME`），T6a 期 `encode_state/decode_state` 仍是默认空实现，Rust 唯一 `CommandKind::Power`；接入 T2 后 (a) `"powers"` 需解码臂与真实状态编解码（冷却/充能/信仰/undo、`PowerRuntime` 表），(b) `Command` 编码失败吞错（P2-6）会在新增 CommandKind 变体时产出坏档，(c) 16F `pending_powers` 已持久化（可作为 T6 过渡）。
- **自定义系统**：`SimSession::register_system` 注册的任何非 6 内置名系统均可保存但不可恢复（P1-1），与 `SimSystem` 可插拔契约冲突。

---

## 5. 发现清单

### P0（0 项）
无。

### P1（4 项）

- **T2-P1-1（16E 解码不可扩展 + 不调用 `decode_state`；T5/T6/自定义系统存档必拒载）**
  `crates/wb_sim/src/session/v0_save.rs:498-508` `encode_sim_systems` 遍历**全部**已注册系统写入 `(name, encode_state())`；而 `v0_save.rs:524-599` `decode_sim_systems` 对名字做固定 match（仅 `"econ"/"life"/"poli"/"ai"/"story"/"weather"`），其余返回 `E-SAVE-SIM-SYSTEM-UNKNOWN`（`:590`），且从 `System::from_state` 构造、**从未调用** trait 的 `decode_state`（该 trait 方法在恢复路径为死代码）。后果：任何经 `register_system` 注册的自定义系统，或 T5 的 `fauna`、T6 的 `powers`，都会导致「可保存、不可恢复」。报告 `docs/V0_T2_SESSION_SAVE_REPORT.md:121,161` 称「16E 容器按“已注册系统”自动覆盖届时新增系统（需为其实现 `SimSystem::encode_state/decode_state`）」不成立。修法：按系统名加 `"fauna"`/`"powers"` 解码臂（调用 T5 `FaunaSystem::from_encoded` / T6 解码器），或引入可注册的 decoder/工厂表（`register_system_codec(name, fn(&[u8]) -> Result<Box<dyn SimSystem>, _>)`），并让 decode 走 `SimSystem::decode_state`。

- **T2-P1-2（`restore_from_loaded` 校验缺口：段 6 多域 1 字节翻转/篡改被接受；16B/16C/16W 缺失静默接受；段 18 空跳过校验）**
  ① `v0_save.rs:1056-1083` 只比对 `highwater[0]` 与 `highwater[5]`；`highwater13()` 的域 6/7/9/10/12 及未用域 1–4/8/11 不与重算值比对——`encode_highwater(&highwater)==section(6)` 只证编码规范、不证语义。翻转段 6 中 `hw[6]`（字节 48..56 附近）或 `hw[7]/[9]/[10]/[12]` 的解码通过全部检查并被接受（而 `canon_world_hash()` 用重算的 `highwater13()`，仍等于 `world_hash_at_save`）。测试 `save_v0_roundtrip.rs:427` 的 1 字节翻转循环恰好只有 `[5,7,14,18]`，未含 6。修法：直接比较 `highwater == session.highwater13()`（或先解码后逐域等值）。
  ② `v0_save.rs:999-1007` 仅要求 16E/16F；16B/16C/16W 若缺失不报错（循环只校验存在的子区）。16W 缺失时 `:1183-1194` 不进入解码，`session.wheel` 静默为空默认轮，已排程的 `AUTO_SAVE` 等 ops 无声丢失，且 `:1213-1222` 再编码校验也被 `if let Some` 跳过。修法：按已注册系统把 16B/16C 设必需、16W 恒必需（或 v2 起必需）。
  ③ `v0_save.rs:1224-1227` `if !raw18.is_empty()` → 段 18 为空时跳过 18D/18A/18B 再编码校验（`read_gen_meta_world_hash` 返回 0 也跳过）；虽然 `loaded.terrain` 仍被使用，但应显式拒绝缺失段 18。

- **T2-P1-3（D-28 同类预分配放大：`Vec<T>::with_capacity(len)` 以字节数为上界）**
  `crates/wb_sim/src/state_codec.rs:199-214`：`if len > r.remaining() { err }` 后 `Vec::with_capacity(len)`——按「元素 ≥1 B」兜底，但容量按 `len * size_of::<T>()` 分配；对 `Person`/`Slot`（Roster/JobBoard，`life/roster.rs`、`ai/claim.rs:1050-1085`）、`HistoryEvent`（`story/codec.rs:190-199`，每条约数百字节）、`[CooldownSlot; N]`、`Settlement` 等大元素，一段 8 MiB 载荷可触发数百 MB、256 MiB（`wb_save::container::MAX_SECTION_RAW`）可触发 GB 级预分配 → OOM abort（不可捕获），违反「任何非法输入返回 SimError::Decode 而不 panic」。同类：`v0_save.rs:840-866` `decode_runtime` 的 `log_len/order_len/powers_len`（`log_len ≤ remaining` 后 `Vec::with_capacity(log_len)` 的 `(u64, Command)` ~ 数十 B/条）、`v0_save.rs:536-542` `count ≤ remaining` 的 `Vec<Box<dyn SimSystem>>`。另：本分支基于旧 main，`crates/wb_sim/src/session/save.rs:442-463` 旧路径仍 `if log_len > 4_000_000` 后 `Vec::with_capacity(log_len)` 且无 `MAX_RESTORE_TICKS`（main 已在 `f67303a` 修好，合入时勿回退）。修法：沿用 main 的 `MIN_*_BYTES` 模式 `cap = len.min(remaining / MIN_ELEMENT_BYTES)`，或 `Vec::new()` 增量 push。

- **T2-P1-4（`restore_session` 吞掉内容源错误并跳过 content/rule 校验）**
  `crates/wb_sim/src/session/ports.rs:346-359`：`match build_bundle_from_source(content.as_ref()) { Ok(bundle) => restore_from_loaded(&loaded, &bundle)?, Err(_) => restore_from_loaded_unverified(&loaded)? }`。内容源**可读但损坏/缺文件/校验失败**时 `build_bundle_from_source` 返回 Err，被静默当作“无内容包”走未校验路径，跳过 `loaded.meta.content_hash/rule_hash` 与 bundle 的比对（W2 要求不一致 → `E-SAVE-META-MISMATCH`）。应仅对 `ContentError::Unavailable`（Mock/未接入）回退 unverified，其余 `Err` 透传 `SessionError::Content`；或要求真实内容源恒走 verified 路径并保留显式测试接口。

### P2（13 项）

- **P2-1（DA-06 测试深度低于验收）**：`save_v0_roundtrip.rs:240-279` 仅 60→140（80 tick）、`:282-306` 仅 430→510（80 tick），未按 W2 验收做「save@N→load→续跑 400 tick 终态一致」，未覆盖 N=0/1/49/50/51/399/400/401/800/1200（`state-hash-coverage-audit` 建议），1024² 仅存/取不续跑；`restore_from_loaded(&loaded,&bundle)` 正路径、`from_bootstrapped` + `new_session_with_bundle` 恢复无测试（headless 用 MockContent 只能走 unverified）；`restore_from_loaded_matches...` 未用含 fauna/powers 的会话。
- **P2-2（篡改检测模型不完全）**：`v0_save.rs:1201-1227` 的“规范再编码等同”只证解码→编码无损，不证语义正确；WBH2（`v0_save.rs:133-151`）不含子系统 `state_hash`。因此重算容器哈希后篡改 16E 中 `poli`/`ai` 状态、16B 未覆盖的 econ 字段、16F `stats/revision/view_seq/command_log/待生效神力`、16W op 的 `due_tick/payload`，以及 16F `cadence` 缓存（`v0_save.rs:885-894`，下次 @50/@400 前 `state_hash()/world_hash()` 会返回被改缓存）均可通过 `restore_from_loaded`。文件级随机损坏由 `WbsvCodec` 逐段 `section_hash`+整档 `file_hash`（`wb_save/src/container.rs:679-705`）兜住；建议报告明确威胁模型，或在 16F/16E 内加状态摘要交叉核验。
- **P2-3（18A/18B/18D 双份实现无字节 parity 测试）**：`v0_save.rs:1336-1559` 在 `wb_sim` 内重写了 `wb_save::terrain::{encode_18a, encode_18b, encode_18d_ext}` 的等价实现（因不能依赖 `wb_save` 而可理解；W2 建议下沉 `wb_world::save_plane`）。headless 测试只验证 `WbsvCodec` 能单向解码，无「同一 `WorldMap` 下 SimSession 段 18 字节 == `wb_save::terrain::encode_terrain_section` 字节」的 parity 断言；两份实现日后易漂移（R1 同类）。
- **P2-4（`PartsHash.terrain` 口径不同源）**：`host.rs:1343-1365` `terrain_digest` 用私域 `"WB-SIM-TERRAIN-v1"` 仅热层；WBH2 `"L"` 用 `wb_world::hash::world_layer_hash`（热层+规范暖层）；`wb_save::world_hash::parts_hash().terrain = part_digest(b"terrain", world_layer_hash)`。W2 建议 `parts.terrain` 与 `world_layer_hash` 同源；当前暖层变化会改 `world_hash` 但不改 `parts.terrain`。
- **P2-5（`seq` 语义偏离 W2 文本与 `highwater[6]` 口径）**：`v0_save.rs:88-90` `clock_seq()=applied_through()`（报告 §4 理由：对齐 `wb_save::WorldMeta.seq` 与 A-P1-1 测试），与 W2 表格 `seq=next_auto_seq` 不一致，需主进程裁决落档；`v0_save.rs:93-128` `hw[6]` 混用 econ `id+1`、poli `SettlementId.raw()`（`poli/settlement.rs:172` 为 `next_id` 原始值，基未核）、household id 取 max（非 +1），跨域口径不统一（`poli` 注释与 `wb_save` `NUM_ID_DOMAINS` 语义宜单独注释）。
- **P2-6（`Command` 编码失败被吞 + `debug_assert!(false)`）**：`state_codec.rs:451-462` `put_command` 失败（`CommandKind` 为 `#[non_exhaustive]`，`session/save.rs:318-329` 仅认 `Power`）时 debug/test 构建 panic，release 写长度 0 字节空命令 → `encode_runtime`/`CommandQueue::enc` 仍返回“成功”，产出不可恢复存档且 `write_v0_sections` 报 Ok。T6 新增变体前必须补 `put_command/get_command` 或让 `Enc` 可失败（`try_enc`）。
- **P2-7（`loaded.meta` ↔ 16F 交叉校验漏项）**：`v0_save.rs:1013-1029` 未比 `rt.meta.world_id` 与 `meta.world_id`、`rt.session_config.content_hash/style/mode` 与 `meta`/`rt.meta`、`meta.population`；`v0_save.rs:959-961,1267-1277` 未校验 `terrain.width/height == meta.size`（`meta.size` 校验 64..=2048 但 terrain 尺寸独立；经 `WbsvCodec` 时 `meta.size=decoded.grid.width()` 且 `rt.config.size==meta.size` 间接排除了不一致，直接调用 `restore_from_loaded*` 可绕过）。
- **P2-8（未持久化字段对 T3/T5 的语义影响）**：`v0_save.rs:1173-1178` 恢复后 `bootstrap_fauna/bootstrap_report = None`、`edit=EditState::new()`、`hook_intents/session_events` 清空；报告 §6.4 已登记，但 `SimSession::bootstrap_report()`（`host.rs:894`）在 UI/测试侧读档后会变 `None`；T5 接入后应由 16E/16G 承载 fauna，`bootstrap_fauna` 需迁移；`GenMeta.created_tick` 恒 0。
- **P2-9（T4 ChronicleBridge 游标不持久化）**：T2 状态式恢复不会触发 T4 的 `ChronicleBridge` 去重游标重建（T4 审校 B-P1-4）；集成须在 `restore_from_loaded_inner` 之后调用 T4 `reseed_from_state`（以 `LifeState.events`/`Weather`/`hazards`/`StoryState.log`/`fauna.last_events` 重建 `last_*` 游标与 `last_hazard_ids`），否则读档后账本/哈希分叉。
- **P2-10（文档/提交信息不一致）**：commit `202fa68` 标题写「16G fauna」，实际无 16G 子区、无 FaunaSystem（报告 §6.1 自认未做）；`ports.rs:8,11` 与 `session/mod.rs:20` 注释仍称 `write_sections` 为「段 16 回放载荷」；报告 §3 写配偶边「双向」而 `v0_save.rs:361-370` 每人只按自身 `partner` 生成一条 `child→partner`（依赖双向数据对称）；报告 §5 步骤 2 称校验 `loaded.meta` 包括 `world_id`（实际未比）。
- **P2-11（`decode_18b_into` 本地 varint 不拒非规范编码）**：`v0_save.rs:1319-1334` `read_varint` 允许 >10 B 截断高位丢弃与超长编码（未像 `SegReader::read_varint` 那样拒非规范/溢出），虽后续 `build_section18 != raw18` 会拒非规范 18B，但错误码会变成 `E-SAVE-SIM-CROSSCHECK` 而非即时 `E-SAVE-SIM-TERRAIN`；建议复用 `SegReader` 或加规范化校验。
- **P2-12（16C 为有损摘要，非 16E 无损投影）**：`v0_save.rs:449-492` `cx/cy.clamp(0, u16::MAX)`、按 `(cx,cy)` 去重、`scheduled=[]`、`until_tick=tick+ttl`（非绝对到期刻）；作为互操作摘要可接受（权威在 16E），但报告/段注释应写明损失（尤其去重会合并 clamp 后同坐标的多个天气体）。
- **P2-13（测试小项）**：`save_v0_roundtrip.rs:158-174` 在测试里重写 varint 编码对照 `facts`（可改用 `decode_facts_strict`+逐条比较或直接接受 `encode_facts` 结果）；`sections_are_real...` 未断言段 16F/16W 内容可解码；16B/16C/16W 缺失的负例未覆盖（见 P1-2）。

---

## 6. 集成必改项（4 条，交 `integ-t2` 合入提交）

1. **16E 系统解码可扩展化（阻断 T5/T6 与自定义系统）**：在 `decode_sim_systems` 增加 `"fauna"`（T5 `FaunaSystem::from_encoded`，或读 16G 并 register）与 `"powers"`（T6 状态解码）臂，或注册 decoder 工厂并走 `SimSystem::decode_state`；禁止对已注册系统返回 `E-SAVE-SIM-SYSTEM-UNKNOWN`（至少未知系统应保存时显式拒绝，而非可存不可读）。
2. **补齐 restore 校验**：`highwater == session.highwater13()` 全量比对（替换仅 [0]/[5]）；16W 及已注册系统对应的 16B/16C 设为必需子区；段 18 缺失拒绝；并考虑把各系统 `state_hash`（及 16F 关键运行时字段）纳入 16F/18D 摘要交叉核验（或报告明确威胁模型）。
3. **预分配钳制 + 保留 main 硬化**：`state_codec::{Vec,BTreeMap,BTreeSet}::dec` 与 `decode_runtime`/`decode_sim_systems` 改为 `capacity = len.min(remaining / MIN_ELEMENT_BYTES)` 或延迟 push；合入时确保 `crates/wb_sim/src/session/save.rs` 保留 main@`f67303a` 的 `MAX_RESTORE_TICKS`/`state_payload_meta`/`MIN_*_BYTES` 硬化（勿被分支旧版覆盖）。
4. **集成语义**：`restore_session` 仅对 `ContentError::Unavailable` 回退 unverified、其余透传 `SessionError::Content`；接入 T4 `ChronicleBridge::reseed_from_state`（或 16F 持久化游标）；T3/T5 的 `bootstrap_fauna/bootstrap_report` 迁移到 16E/16G 或明确读档后为 `None` 的契约；`from_bootstrapped` 注册 `fauna`/`powers` 时同步系统数断言与金值重录；补 400 tick 续跑/边界 N/1024² 续跑/bundle 正路径测试。

---

## 7. 证据与限制

- 分支 `202fa68`；`git show --stat 202fa68` 44 文件 +7,910/−54（新增 `session/v0_save.rs` 1634、`state_codec.rs` 505、`life/codec.rs` 1073、`econ/codec.rs` 317、`ai/codec.rs` 441、`poli/codec.rs` 945、`story/codec.rs` 573、`wx/codec.rs` 505、`tests/save_v0_roundtrip.rs` 639 等）。
- 复跑命令与结果见 §1；试合 main 在临时 detached worktree 中 `git merge --no-commit --no-ff main`（0 冲突）→ check/test → `git reset --hard 202fa68`；审校结束已 `git worktree remove --force` 并删除 `E:\rust\target-review-t2`。
- 限制：未复跑全 workspace（仅关键 3 套件 + check）；未做 1024² 400 tick 性能基准（T9）；未构造重算容器哈希的恶意存档实测（P1-2/P2-2 由代码路径静态判定；段 6 翻转可通过的结论基于 `:1056-1083` 与 `:1196-1227` 的检查集合）；T5/T6/T3/T4 分支接口依据各自分支报告/源码 grep（未试合）。
