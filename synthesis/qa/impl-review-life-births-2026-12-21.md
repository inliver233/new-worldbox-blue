# 实施审校：fix/life-births @ bd99430（V0 生命平衡：家庭觅食 + 火种长辈/推定孕期 + life→story 事件桥）

> 审校：review-fixes-b（独立审校子进程）｜日期：2026-12-21｜审校时 main = `ecfd0ba`、feat/v0-app-three = `738d719`（另有 feat/v0-app-three-r1 = `e658413`）
> 分支：`fix/life-births`，开工时 tip 为 `97e5605`（WIP），审校中作者推进到 **`bd99430`**（+ `crates/wb_sim/tests/life_population.rs` 6 测、改写 `tests/bootstrap.rs`、Agent Note）。本报告以 **bd99430** 为准。

## 0. 结论

**有条件通过（Conditional Pass），7.5/10，P0=1 / P1=2 / P2=4。**

- 分支自身在其基线上测试全绿、确定性成立、240 tick 有出生有死亡且事件入账，达成任务书三项目标。
- **合并到当前 main 存在一个 P0**：main 自 `db43093` 起已合入 V0-T4 `ChronicleBridge`（`sync_chronicle_producers` → `sync_life`），本分支的 `bridge_life_events_to_story` 与其**双写**同一批 `LifeState.events`，并使 T2 真段恢复后重复入账。实测：试合并到 main 后 `chronicle_session::restore_from_loaded_reseeds_bridge_and_does_not_duplicate_ledger` **FAILED**（账本 10 vs 8）；移除本分支的桥调用后 `chronicle_session` 14 passed、`life_population` 6 passed。分支作者注释（`tick.rs:488`「T4 合入后应以其取代本桥」）已预见此事，**合并时必须删除 `bridge_life_events_to_story` 及其 `LifeConfig` 之外的 `bridged_seq` 字段**，仅保留觅食/长辈/推定孕期/夹具户。
- 第二个合并必改（P1-1）：main 的 V0-T2 新增 `crates/wb_sim/src/life/codec.rs`，`LifeConfig::dec` 是穷举结构体字面量，缺本分支新增的 `forage_period`/`enable_forage` → 合并后 **E0063 编译失败**（非文本冲突，`merge-tree` 看不到）。

## 1. 元数据与冲突

| 项 | 值 |
|---|---|
| 分支 tip | `bd99430`（`97e5605` WIP → `bd99430` 补测试+note；代码差异仅格式与 bootstrap 小修） |
| merge-base(main, b) | `f67303a`（落后 main 约 15 提交，含 T2/T5/T6a/T3/T4） |
| diff --stat（merge-base→b） | 9 文件 +756/−43（`life/mod.rs`、`life/tests.rs`、`session/bootstrap.rs`、`session/systems.rs`、`session/tick.rs`、`tests/bootstrap.rs`、`tests/life_population.rs` 新增 248 行、Agent Note） |
| `git merge-tree main bd99430` | **exit 1**，文本冲突 1 文件：`crates/wb_sim/src/session/systems.rs`（仅 `use` 段：main 的 `state_codec` vs 分支的 `super::bootstrap::{INITIAL_*}`，并集即可） |
| `git merge-tree feat/v0-app-three bd99430` | exit 0，零冲突（app-three 不改 `wb_sim`） |
| 语义冲突（merge-tree 不可见） | ① `life/codec.rs` 缺 `forage_period`/`enable_forage`；② 与 T4 `ChronicleBridge` 双写；③ `LifeSystem` 新增字段 `bridged_seq` 与 T2 `LifeSystem::from_state` 的兼容（T2 `v0_save.rs` 直接构造，`from_state` 在合并树中仍编译，但恢复后 `bridged_seq=0` 导致重写） |

## 2. 实测

在临时 worktree（`tmp/review-fixes-b/wt-life-births`，`CARGO_TARGET_DIR=E:\rust\target-review-fixes-b`）：

- `cargo test -p wb_sim --lib --locked`（97e5605）：**411 passed / 0 failed / 5 ignored**。
- `cargo test -p wb_sim --locked --test life_population --test bootstrap --test session_root --test behaviors`（bd99430）：**6 + 24 + 47 + 38 passed，0 failed**。
- 试合并到 main `ecfd0ba`（`wt-merge-lb3`）：解决 `systems.rs` import 并集后 → `E0063 missing fields enable_forage and forage_period in initializer of LifeConfig`（`life/codec.rs:944`）。手工补 4 行编解码后编译通过；`life_population` **6 passed**；`chronicle_session` **13 passed / 1 FAILED**（`restore_from_loaded_reseeds_bridge_and_does_not_duplicate_ledger`，`left: 10 right: 8`，断言「restored session must not re-append pre-save facts (reseed)」）。删除 `bridge_life_events_to_story(systems);` 调用后 `chronicle_session` **14 passed** + `life_population` **6 passed**。
- main 基线对照：`ecfd0ba` 上 `chronicle_session` 14 passed；`fe52f15` 上 `save_v0_roundtrip` 12 passed、`session_root` 47 passed（注：更早的 `01bda43` 上 `save_v0_roundtrip` 为 11/1 fail，是 main 自身 16E decode 缺 fauna/powers 臂，已被 `3932014` 修复，不归本分支）。

## 3. 正确性审阅

### 3.1 家庭觅食（`crates/wb_sim/src/life/mod.rs`）
- `FORAGE_PERIOD_TICKS=40`、`FORAGE_YIELD_PER_ADULT=2`、`MAX_HOUSEHOLD_FOOD=60`；`step_forage` 在 `evolve` 的 `step_family` 之后调用；`HouseholdId` 升序遍历（`BTreeMap::keys`），`due_with(SystemId::FAMILY, Stagger::IdMod, period=40, tick, hid, seed)`；`foragers = 成年成员数`，`saturating_mul/add/min` 防溢出。**确定性成立**：无随机、无 HashMap 迭代、`due()` 为 `tick % period == id % period`（`wb_core::sys::due`，`IdMod` 只依赖 entity）。
- 参数校准（注释）：1 成人约 45 tick 吃 1 单位；2 成人每 40 tick 产 4 单位；上限 60 ≈ 2.5 日粮。合理。
- `LifeConfig` 新增 `forage_period`/`enable_forage` 并写入 `hash_config` → **旧 `state_hash` 全部变化**（note 已声明无金值测试依赖；实测分支 `session_root` 47 passed 证实无硬编码金值）。
- 小问题：`step_forage` 复用 `SystemId::FAMILY`（其 FREQ 默认 period=8）配 period=40，与 `step_family`（period 8）共用同一 SystemId 语义域；`due_with` 直接构造 `FreqSpec` 所以行为正确，但按 `SystemId` 归因/预算统计时会混在一起（P2-1）。
- 「凭空产粮」占位：note/注释已声明由 07 `custody` 取代（P2-2 记账）。

### 3.2 火种长辈与推定孕期（`crates/wb_sim/src/session/bootstrap.rs`）
- `elders_per_household` 默认 1（校验 ≤4）；年龄 60..75、剩余 0..=4 年、年内相位 0..400、`lifespan=clamp(age+remaining,60,89)`、`born_tick=-(age*400+phase)`；全部用既有 `stream(seed, IGNITE, ...)` 的 `rng.below` 派生，**确定性**；`spawn_person` → `init_person_needs` → `add_to_household` → 双向 `Kin` 边。
- 推定孕期：`ids.len()>=2 && rng.below(1000)<400` 时取 `ids[1]`（配偶中的女性），年龄 16..=40 才置 `pregnant_until = 40..=180`；到期由既有 `step_repro` → `birth()` 走真实分娩（扣 2 粮、`Birth` 事件、亲子/同胞边、`postpartum_until=tick+200`）。
- **口径变化（P1-2，需主进程知晓/确认）**：`adult_count = adults + elders`（长辈计入 `adult_count`/`named_population`，`FireseedSite.elders`/`BootstrapReport.elder_count` 另列）；`BootstrapReport::eq`/`state_hash` 加 `elder_count`；`tests/bootstrap.rs` 改写 5 处旧断言并放宽上界 `12..=48` → `12..=96`；`AiState::new(seed, adult_count, …)` 的 actors 数随之包含长辈（`ai_actors` 与「成人数」语义混用）。测试均已同步，且 `adult_count == roster.alive_count()` 不变式保持。
- 240 tick 实测（分支 `life_population` 探针输出）：bootstrapped(1024) `pop 54→57 births=7 deaths=4 (aged=4 starved=0) events=23→37 (birth=7 death=4)`；fixture(512,64) `pop 64→70 births=11 deaths=5 events=21`。`LifeState::audit()` 通过。

### 3.3 夹具户（`crates/wb_sim/src/session/systems.rs::LifeSystem::new`）
- 把「无户无粮 `born_tick=0`」改为成对配偶户（18..32 岁、负 `born_tick`、寿命 60..=89、户粮 `INITIAL_HOUSEHOLD_FOOD`、`Spouse` 双向边、1/6 对长辈、非长辈对 400‰ 推定孕期）；全部 `derive_seed(WorldSeed, SPAWN, i, ZERO, salt)` 派生，`persons` 语义不变（奇数尾单人自成户）。确定性测试 `fixture_session_240_ticks_deterministic_two_runs` 通过。
- 影响：所有 `SimSession::new` 路径的 `state_hash` 变化（note 已声明）。`create_household(head, members, SettlementId(1), Tick::ZERO)` 与 `EconState::new(seed, settlements=1, persons)` 口径一致。

### 3.4 事件桥（`crates/wb_sim/src/session/tick.rs::bridge_life_events_to_story`）
- 映射 16 类 `LifeEventKind` → `EventKind`，`with_importance(le.importance.min(100))`（Birth 50/Death 70 均 ≥ `LOG_MIN_IMPORTANCE=20`）；`Death` 地点从 `life.deaths` 反查 `DeathRecord.place`；不 `drain` `LifeState.events`（保留 `audit()` 的 Birth/Death 计数对账）；游标 `bridged_seq` 不入哈希/存档。
- 在 `scheduler.run_tick` 之后、`SessionEvent::Chronicle` 派生之前调用，顺序正确。
- **P0（与 main T4 双写）**：main 上 `sync_chronicle_producers` 已把 `LifeState.events` 经 `ChronicleBridge::sync_life` 入账（`life_last_seq` 游标独立），本桥的 `bridged_seq` 与之互不知情；两桥同 tick 都追加 → 同一 Birth/Death 入账两次；T2 `restore_from_loaded` 重建 `LifeSystem::from_state`（`bridged_seq=0`）后首次 `step` 会把存档前全部 events 重写（实测 chronicle_session 失败 10 vs 8，删桥后 14/14）。**合并必改：删除 `bridge_life_events_to_story`、`history_event_from_life`、`LifeSystem::bridged_seq*`、`tick.rs` 调用点，由 T4 独占。**
- 性能（P2-3）：桥每 tick 线性扫描 `life.events` 全量（`filter seq>cursor`）并 clone 待入账项；`LifeState.events` 只增不减（`drain_events` 无人调用）且参与 `state_hash` → 长跑（10k tick+）队列线性增长、哈希/存档体积随之增长。T4 同样以 `life_last_seq` 游标只读不 drain，属既有架构现状，但本分支的桥放大了每 tick 的 O(n) 扫描；T4 接管后 `collect_chronicle_input` 用 `life_start_index` 从 `life_next_index` 起切，O(新增) 更好。

## 4. 确定性
- 全部新增随机均来自 `wb_core::derive_seed/stream`（`SPAWN`/`IGNITE` 域 + 固定 salt），无墙钟/环境/线程。
- 双跑一致：`bootstrapped_240_ticks_deterministic_two_runs`（`state_hash` + `life/story/econ/ai/weather` 子系统哈希）、`fixture_session_240_ticks_deterministic_two_runs` 均过。

## 5. 安全/质量
- 非测试代码无 `unwrap()/expect()/panic!/unsafe`（diff grep 验证）；新增 `saturating_*`/`clamp` 充分；无新增 `#[allow]`；零第三方依赖（`Cargo.toml`/`Cargo.lock` 未改）。
- 测试覆盖（P2-4 小缺口）：`life_population.rs` 6 测覆盖 bootstrapped/fixture 的出生/死亡/事件/确定性/audit/会话事件；但 `step_forage` 的边界（`MAX_HOUSEHOLD_FOOD` 截断、无成人户、`enable_forage=false`、`elders_per_household=0/4`、`with_elders_per_household`）无专门单测；`bridge` 的 16 类映射只覆盖 Birth/Death 两类。

## 6. P0 / P1 / P2

| 级别 | 项 | 位置 | 必改/说明 |
|---|---|---|---|
| **P0-1** | 与 main T4 `ChronicleBridge` 双写 `LifeState.events`；T2 restore 后 `bridged_seq=0` 重复入账（实测 chronicle_session FAILED 10 vs 8；删桥后 14/14 + life_population 6/6） | `session/tick.rs:489-557`、`session/systems.rs:246,379-386` | **合并前必改**：删除事件桥与 `bridged_seq`，由 T4 `sync_chronicle_producers` 独占 |
| **P1-1** | main T2 `life/codec.rs:944` `LifeConfig::dec` 缺 `forage_period`/`enable_forage` → 合并后 E0063 编译失败（文本冲突不可见） | `crates/wb_sim/src/life/codec.rs`（main 侧） | **合并时必改**：Enc/Dec 各补 2 字段（与 `hash_config` 顺序一致） |
| **P1-2** | 人口口径变化：`adult_count = adults + elders`、上界 48→96、`AiState` actors 含长辈；改写 5 处旧断言 | `session/bootstrap.rs`、`tests/bootstrap.rs` | 需主进程/内容口径确认；note 已声明 |
| P2-1 | `step_forage` 借用 `SystemId::FAMILY`（period 8）配 period 40 | `life/mod.rs:645-651` | 语义域混用 |
| P2-2 | 觅食为「凭空产粮」占位，需 07 `custody` 替换 | `life/mod.rs:135-148` | 已记账 |
| P2-3 | `life.events` 不 drain 无上限 + 每 tick 全量扫描；入 `state_hash` | `life/mod.rs`、`session/tick.rs` | T4 接管后评估上限/裁剪 |
| P2-4 | `step_forage` 边界与桥 16 类映射测试缺口 | `tests/life_population.rs` | 建议补测 |

## 7. 合并建议（给合并执行者）
1. `git merge bd99430` 到 main：解决 `session/systems.rs` `use` 段并集（`state_codec` + `super::bootstrap::{INITIAL_*}`）。
2. 删除 `tick.rs` 中 `bridge_life_events_to_story(systems);` 及两函数、`LifeSystem::bridged_seq/set_bridged_seq/bridged_seq()` 与字段；保留 `LifeSystem::new` 夹具户、`bootstrap.rs` 长辈/推定孕期、`life/mod.rs` 觅食。
3. `life/codec.rs` `LifeConfig::enc/dec` 补 `forage_period`、`enable_forage`（位置与 `hash_config` 一致：`repro_period` 后、`life_event_period` 前；`enable_repro` 后、`enable_life_events` 前）。
4. 跑 `cargo test -p wb_sim --locked`（重点 `life_population`、`chronicle_session`、`bootstrap`、`save_v0_roundtrip`、`session_root`）。
5. 同步 `tests/life_population.rs`：若删桥，`event_count() > story0` 与 `Birth/Death in log` 断言改由 T4 桥满足（实测删桥后 6/6 仍过，因 T4 `sync_life` 同 tick 入账）。

## 8. 验证清单
- `git -C game merge-tree --write-tree --name-only main fix/life-births` → `crates/wb_sim/src/session/systems.rs`（exit 1）。
- `cargo test -p wb_sim --lib --locked`（bd99430/97e5605）→ 411 passed / 5 ignored。
- `cargo test -p wb_sim --locked --test life_population --test bootstrap --test session_root --test behaviors` → 6/24/47/38 passed。
- 试合并 main `ecfd0ba`：补 codec 后 life_population 6 passed、chronicle_session 13 passed/1 FAILED；删桥后 chronicle_session 14 passed、life_population 6 passed。
- 日志：`E:/新worldbox项目调查/tmp/review-fixes-b/logs/life-births-*.log`、`merge-lb*.log`。
