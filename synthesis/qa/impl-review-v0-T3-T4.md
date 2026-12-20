# V0-T3 内容/火种开局 `SessionDriver` 接线 + V0-T4 编年史生产者桥 · 独立审校报告（任务 `review-v0-T3-T4`）

> **审校对象（只读，不合并、不改分支源码；临时 detached worktree 用后已清理）**
> - **A**：`feat/v0-T3-content-bootstrap-driver` @ `1cc7f9f`（基线 `main @ f90f873`；14 文件 / +1559 −21）：`crates/wb_sim/src/session/{ports.rs(新),bootstrap.rs,host.rs,systems.rs,tick.rs,mod.rs}`、`src/lib.rs`、`src/fauna/system.rs`、`crates/wb_headless/src/{real_driver.rs,lib.rs}`、`tests/{session_driver.rs(新),bootstrap.rs,behaviors.rs}`、`docs/V0_T3_CONTENT_BOOTSTRAP_DRIVER_REPORT.md`。
> - **B**：`feat/v0-T4-chronicle-producers` @ `86c62de`（基线 `main @ f90f873`；12 文件 / +2525 −12）：`crates/wb_sim/src/session/{chronicle_bridge.rs(新),host.rs,systems.rs,tick.rs,mod.rs}`、`src/{lib.rs,story/mod.rs,fauna/system.rs}`、`tests/{chronicle_session.rs(新),session_root.rs,bootstrap.rs}`、`docs/V0_T4_CHRONICLE_PRODUCERS_REPORT.md`。
>
> **审校方式**：只读通读两分支全部新增/修改源码、测试与报告；对照 `V0_INTEGRATION_WIRING_PLAN.md` T3/T4/W1/W3/W4/W5、`wb_api/src/session.rs`（V0-01 契约）、`impl-review-simroot-bootstrap.md` / `impl-review-simroot-e-r2.md`、以及现行 main `crates/wb_sim/src/session/*`、`chronicle*`、`wx`、`fauna`、`wb_headless/src/real_driver.rs`；在各分支 worktree 实跑 fmt/clippy/测试；在临时 detached worktree 做「main + A」「main + B」`git merge --no-commit` 冲突清点；另建临时 detached worktree + 探针测试复现 T3 存档恢复失败（探针与 worktree 均已删除）。
>
> **快照口径**：审校开始时 main=`4f5525d`，期间 main 持续推进 `49924ed`（simroot p1 fix r2 已合，main 已有 `ports.rs`/`GameSession`/`WeatherSystem`/`as_any`/`session_config`/`phase`/`session_events`/`chronicle`/`NOTICE_AUTO_SAVE`）→ `cc376d6`（T1）→ `9933317`（patrol d r2）→ `ed70654` → `f67303a`（hardening S batch 1）。两分支基线 `f90f873` 均**早于** simroot p1 fix r2 合入，故大量改动与 main 重叠。冲突面在 **main `f67303a`** 上复核（T3/T4 均在此 main 上试合）。
>
> **环境**：Windows 11 / rustc 1.100.1（`E:\rust\cargo\bin`）；`CARGO_TARGET_DIR=E:\rust\target-review-t34\{t3,t4}`（用后已删）。审校期间 E 盘一度 0 MB 剩余（并行构建 + 共享机其他 worktree），导致 T3 一次全量测试因缺内存/磁盘中断，清理后串行复跑通过；T3 的 `wb_headless --lib` 单独复跑通过。**未复跑 `cargo test --workspace --locked` 全量**（磁盘/内存约束），以 `wb_sim` 全量 + `wb_headless --lib` + clippy 为准（两分支报告自述全 workspace 绿，未独立验证）。

---

## 0. 结论与评分

| 分支 | 结论 | 可合并 | 评分 | P0 / P1 / P2 | 合并前必修 |
|---|---|---|---:|---:|---|
| **A** `feat/v0-T3-content-bootstrap-driver @ 1cc7f9f` | **有条件通过（Conditional Pass）** | **有条件可合并**（不可直接 `git merge`；须手工并集 + 测试适配） | **7.4 / 10** | 0 / 4 / 12 | ① 修 P1-1（bundle 会话存档→恢复哈希不符，探针复现）或明确登记由 T2 接管并补测试；② 合并补丁：`ports.rs` 并集、`systems.rs` 取 main、`real_driver` 补 `cached_hash`、`host.rs`/`tick.rs` 取 main + 移植 fauna 注册/人口语义；③ 测试适配（系统数 6→7、`set_paused` 相位断言、main `session_root` 的 MockContent 用例）；④ `restore_session` 取 `loaded.meta` 并保留暂停相位 |
| **B** `feat/v0-T4-chronicle-producers @ 86c62de` | **有条件通过（Conditional Pass）** | **有条件可合并**（须并集解 5 文件 23 处冲突 + 去重 + 测试适配；建议与 A 同批） | **8.1 / 10** | 0 / 4 / 12 | ① 裁决并统一「提交期 PowerRefused」语义（V0-01 契约 vs T4 测试 4 vs T3 `GameSession::submit` 提前返回）；② 合并补丁：`tick.rs`/`host.rs` 取 main 并移植桥同步与 `applied_powers`，删除重复 `PowerUsed/PowerRefused` 推送与重复 `system_as` 等方法；`systems.rs` 取 main 仅加 `hazards_mut()`；③ 合并 A 后 T4 测试 8 去掉手动注册 FaunaSystem；④ 与 T2 协调桥游标持久化/重播种（P1-4） |

**一句话**：两分支都是**真实、确定性、测试充分**的模块级交付——T3 把 `SessionDriver::{new_session,new_session_with_bundle}` 真正接到内容包 + 火种开局（`from_bootstrapped` 注册 `FaunaSystem`、`content_hash/rule_hash` 取 bundle），T4 把 life/fauna/poli/power/weather/hazard/world 9 类生产者经 `ChronicleBridge` 幂等写入 `StoryState.log` 并同 tick 投影到 `SimChronicle`，两分支在各自基线 `f90f873` 上门禁全绿、新测 11/1/12 全部有效。**主要风险在合并面**：两分支都在 simroot 尚未合入时自建了 main 现已拥有的 `ports.rs`/`WeatherSystem`/`as_any`/`session_events`/`chronicle` 等设施，直接 merge 会出 add/add、重复方法与语义双份（T3 还有自动合并出的重复 `as_any` 与 `RealDriver` 字段不匹配，T4 有重复 `SessionEvent` 推送）；且 T3 的 bundle 会话目前**存档→恢复必失败**（`rule_hash` 未持久化，探针实测 `Decode("restored simulation state hash does not match saved hash")`），T4 的桥游标只对回放型存档安全、对 T2 真段恢复需要重播种，提交期 `PowerRefused` 在 `GameSession::submit` 与固有 `apply_command` 两条入口行为不一致。

| 维度 | A（T3） | B（T4） |
|---|---:|---:|
| ① 正确性 / 确定性 | 7.3（存档恢复缺陷 + 相位契约） | 8.4 |
| ② 真实性与报告一致性 | 7.4（报告漏写恢复缺陷与若干合并面） | 8.2（「9 类」口径、hazard arg 语义小偏差） |
| ③ 测试有效性与覆盖 | 8.2（11+1 有效；缺存档恢复/相位契约测试） | 8.7（12 例覆盖 9 生产者/幂等/确定性/存档重放） |
| ④ API / 分层 / 可维护性 | 8.4 | 8.3 |
| ⑤ 与 main / T2/T5/T6 兼容性 | 6.0 | 7.0 |
| **总评** | **7.4** | **8.1** |

---

## 1. 门禁复跑（独立 target，只读分支 worktree）

| 项 | A（T3 @ 1cc7f9f） | B（T4 @ 86c62de） |
|---|---|---|
| `cargo fmt --all -- --check` | PASS | PASS |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS（`-p wb_sim -p wb_headless`，0 warning） | PASS（`-p wb_sim`，0 warning） |
| `cargo test -p wb_sim --locked` | **562 passed / 0 failed / 7 ignored**（408 lib + 8 + 38 + 24 + 25 + 26 + 1 + **11** session_driver + 21 session_root） | **563 passed / 0 failed / 7 ignored**（408 lib + 8 + 38 + 24 + 25 + **12** chronicle_session + 26 + 1 + 21 session_root） |
| `cargo test -p wb_headless --lib --locked` | **83 passed / 0 failed**（含 `real_driver_from_bundle_bootstraps_with_content_hashes`） | 未跑（无改动） |
| 全 workspace | 未复跑（报告称 exit 0 / 40 targets） | 未复跑（报告称 exit 0 / 71 targets） |
| 探针 | **复现 P1-1**：`new_from_bundle` 会话 `save_bytes()` → `restore_from_bytes()` 返回 `Err(Decode("restored simulation state hash does not match saved hash"))` | 未加探针（T4 自带 11 号测试覆盖回放型 restore 视图一致） |

> 注：T3 首次全量 `cargo test -p wb_sim` 因 E 盘 0 MB / 页面文件不足失败（`failed to mmap ... os error 1455`），非代码问题；清理临时 target 后串行 `-j 2` 复跑全绿。T4 全量 wb_sim 测试一次通过。

---

## 2. 分支 A：`feat/v0-T3-content-bootstrap-driver @ 1cc7f9f`

### 2.1 V0-01 契约符合性

| 契约项 | 核实 | 说明 |
|---|---|---|
| `impl GameSession for SimSession` | ✅ | `config/tick/phase/step_one/submit/next_command_seq/view/view_source/state_hash/world_hash/chronicle/drain_session_events/save_source/set_speed/set_paused/request_step` 全实现；`Preparing/Ended` 下 `step_one` 不推进 |
| `submit` 纯解析立即回执 | ✅（与 main 同形） | `seq==0`/重复/过去 `commit_tick` → `Refused`/`Duplicate`；Power 先 `resolve_power_op` 预估 `affected`，合法入队返回 `Applied{stale:false}`；阶段 1 权威事件经 `TickReport.events` 回流 |
| `SessionDriver::{new_session,new_session_with_bundle,restore_session}` | ⚠️ 见 P1-1/P1-4 | `new_session`：`ContentSource::read → build_bundle → new_session_with_bundle`；`new_session_with_bundle` 默认 Unsupported 已覆写；`restore_session` 仍走段 16 回放载荷且**忽略 `loaded.meta`**、强制 `phase=Running` |
| `set_paused` 相位同步（V0-01：`set_paused(true)` → `Paused`） | ❌ 分支内未实现 | 基线 `host.rs::set_paused` 只置 `paused` 不改 `phase`；T3 未改；且其测试 7 反向断言 `set_paused(true)` 后 `phase()==Running`（见 P1-3） |
| `SessionConfig.mode` 驱动 `BootstrapMode` | ✅ | `Fireseed→Normal`、`Blank→Blank`、`Pressure→Stress`（`BootstrapConfig::from_session_config`；非法 style 回退 Watershed，由 `new_from_bundle*` 先拒绝） |
| `content_hash/rule_hash` 取 bundle | ✅（新会话） | `new_from_bundle_with` 覆写 `meta.content_hash=bundle.data_hash`、`meta.rule_hash=bundle.rule_hash`、`session_config.content_hash=bundle.data_hash` 并 `rehash_now()`；测试 4 验证 meta/SaveMetaView/SnapshotSource/state_hash 差异。**但恢复路径丢失**（P1-1） |
| `chronicle.apply_content_templates` | ✅（仅新建） | `new_from_bundle_with` 调用；恢复/重放后不重放模板（P2-1） |
| `SessionEvent::WorldCreated` | ✅ | `new_from_bundle_with` 预置 `WorldCreated{seed,size,mode,tick=tick_value()}`；`Notice(AUTO_SAVE)` 经时间轮 `WHEEL_KIND_AUTO_SAVE` 产出（测试 11） |

### 2.2 bootstrap / Fauna / 哈希 / 人口

- **`BootstrapContent::from_bundle`**（`bootstrap.rs:443-486`）：以内置 8 物种为基底，按 `bundle.species` 出现情况过滤（含过渡别名 `hare↔rabbit`、`swallow↔bird`）；空包/零重叠回退完整内置 8 物种。`fauna::v005::resolve_v005_species` 以 `species_keys` 下标为权威（核对 `fauna/v005.rs:87-98`），过滤后下标仍正确；测试 6 验证真实包 8 物种 / 空包 8 / `{hare,deer}`→`deer,rabbit` / `zebra` 回退 8。仅 8/163 物种接入为已登记 V1 欠账（报告 §3 如实）。
- **`FaunaSystem` 注册**（`host.rs` `from_bootstrapped` 内，`enable_builtin_systems` 时经 `fauna_system_from_initial_fauna(seed, side, side, &fauna, FaunaConfig::default())`）：分支上 `from_bootstrapped` 为 **6 系统**（econ/life/poli/ai/story/fauna，Cycle/order 40），`InitialFauna` 仍保留于 `bootstrap_fauna()`；测试 3 断言 `system_names` 含 `fauna`、`system_count==6`、`system_as::<FaunaSystem>().population()==report.animal_count`、视图 `EntityKind::Agent` 数 == 动物数、步进后 `animal_population()`/`population()` 语义。`spawn_results` 被忽略未计数（P2-3）。
- **`population()` 语义**：排除名为 `"fauna"` 的系统，新增 `animal_population()`；`SaveMetaView.population` 随之为具名人类数；`behaviors.rs` 两个既有测试同步更新（`4 + animal_population 1`；`from_bootstrapped` 已自动注册 fauna → 手动再注册返回 `Err`）。
- **`real_driver_from_bundle`**：分支上正确构造 `RealDriver` 并通过单测；**合并 main 后字段不匹配**（见 §4）。
- **`new_from_bundle_with` 校验**：size 32 倍数且 `64..=2048`、style、`bundle.ok()`、`cfg.content_hash` 非零须等于 `bundle.data_hash`、bootstrap 配置非法 → `InvalidConfig`/`Content`/`Generation`；测试 5 覆盖。
- **确定性**：同 cfg+bundle 双跑 20 tick `state_hash/world_hash/fauna hash/population/receipts/due_systems/deferred` 全等（测试 10）。

### 2.3 测试有效性（11 + 1）

- `tests/session_driver.rs` 11 例均真实调用（非桩）：火种计数 2–4 站点×3–6 户×2 成人、模式映射与 Blank/Pressure、FaunaSystem 注册与实体视图、bundle 哈希真源与 `state_hash` 差异、坏配置/坏 bundle/空包回退、物种过滤、`SessionDriver` trait 对象全链路（`step_one`/`submit`/`Duplicate`/`WorldCreated`/`PowerUsed`/`chronicle`/`save_source`/控制镜像）、`ContentSource` 路径与错误（Unavailable/坏 RON）、双跑确定性、AUTO_SAVE `Notice@20`。**有效性高**；缺口：无 bundle 会话 `save→restore` 往返测试（因此 P1-1 未被发现）、测试 7 的暂停相位断言与 V0-01 相反。
- `wb_headless` 单测 1 例：真实 `content/` 128² 火种 → meta 哈希==bundle、`population>0`、`fauna` 注册、`step` 推进 ✓。
- 既有测试适配：`bootstrap.rs`（5→6 + fauna）、`behaviors.rs` 2 处 ✓。

### 2.4 A 发现清单

**P0：0**

**P1（4）**
- **A-P1-1（存档恢复必失败，探针复现）**：`SimSession::new_from_bundle*` 把 `meta.content_hash/rule_hash` 覆写为 bundle 值（进入 `compute_state_hash`），但 WSIM v1 载荷（`session/save.rs` `StatePayload`）不持久化 `content_hash/rule_hash/mode`；`restore_from_bytes` 以 `SimSession::new(payload.config)` 重建（`content_hash=header.content_hash`、`rule_hash=derive_rule_hash()` 占位），重放后哈希必不符。实测：`meta content=[190,18,152,251] rule=[112,205,148,163]`（=bundle），`restore_from_bytes` 返回 `Err(Decode("restored simulation state hash does not match saved hash"))`；`SimSessionDriver::restore_session` 同路径同错。**影响**：T3 新建的所有会话（含 `new_session`）无法经现有存档/恢复路径往返；main 的 v2 载荷也只存 `content_hash` 不存 `rule_hash`，合并后仍复现。**建议**：载荷加 `rule_hash`（或 `restore_session` 以 `loaded.meta.rule_hash/content_hash` 覆盖后再 `rehash_now()`），补 `new_from_bundle → save_bytes → restore_from_bytes` 与 `driver new_session → restore_session` 回归测试；若由 T2 真段恢复接管，须在合并记录中显式挂账并在 T2 测试中覆盖。
- **A-P1-2（合并阻断：`ports.rs` add/add + 自动合并编译错误）**：与 main `f67303a` 试合：`ports.rs` add/add（17 hunk）；`systems.rs` **自动合并出重复 `as_any/as_any_mut`**（main 已有，5 个内置 impl 各 2 份 + trait 2 份 → E0201 编译失败）；`wb_headless/real_driver.rs` 自动合并后 `real_driver_from_bundle` 仍写 `commands_total: 0`，而 main `RealDriver` 字段为 `cached_hash: StdCell<Option<u64>>`（缺字段 + 未知字段 → 编译失败）；`host.rs` 7 hunk、`tick.rs` 5 hunk、`tests/bootstrap.rs` 1 hunk、`lib.rs`/`mod.rs` 各 1 hunk。**正确合并方式见 §4.1**（核心：main 的 `systems.rs`/`tick.rs` 全取，`host.rs`/`ports.rs` 取 main 为底叠加 T3 增量）。
- **A-P1-3（合并后 main/T3 测试冲突 + 相位契约）**：① main `tests/session_root.rs::game_session_trait_object_reports_events_and_chronicle` 用 `MockContent`（`read()` 返回 `Err(Unavailable)`）调 `driver.new_session(cfg, content).expect(...)`；T3 的 `new_session` 直接返回 `SessionError::Content(Unavailable)` → **该 main 测试失败**。按 W1 推荐（`SessionError::Content` 原样返回）应改 main 测试用有效内容源（`DirContentSource(content/)` 或可用的 `MockContentSource::new()`），或仅在 `Unavailable` 时回退旧 `SimSession::new`（需裁决）。② T3 `session_driver.rs` 测试 7 在 `set_paused(true)` 后断言 `phase()==Running`；main `host.rs::set_paused` 已同步 `phase=Paused`（符合 V0-01）→ 合并后该断言失败，应改为 `Paused`（并断言恢复 `Running`）。③ 系统数：分支 `from_bootstrapped` 6 系统（含 fauna）→ 合并 main 的 `WeatherSystem` 后为 **7 系统**（weather+ai+econ+life+poli+story+fauna）；T3 `tests/bootstrap.rs`、`session_driver.rs` 的 `system_count()==6` 与 main `tests/bootstrap.rs:860` 的 6 均须改 7（`SimSession::new` 路径仍为 6，T3 未在非 bootstrap 路径注册 fauna，与 main `session_root` 断言兼容）。
- **A-P1-4（`restore_session` 语义不完整）**：`ports.rs::restore_session` 忽略 `loaded.meta`（不校验/不恢复 `content_hash/rule_hash/mode/style`），并强制 `sim.phase = SessionPhase::Running`（会覆盖 main `restore_from_bytes` 已按 `paused` 恢复的 `Paused` 相位）。W1/W2 要求读档校验 meta 一致；T2 接管前建议：保留 main 的 `restore_session`（不覆写 phase），并用 `loaded.meta` 恢复 meta 哈希（同时可解 A-P1-1 的 driver 路径）。

**P2（12）**
1. `apply_content_templates` 仅在 `new_from_bundle_with` 调用；`restore_from_bytes`/`restore_session` 不重放内容模板 → 读档后模板覆盖丢失（T3 报告已登记待 V0-17/V0-12 收口，但恢复路径也应补）。
2. `population()`/`animal_population()` 以系统名字符串 `"fauna"` 过滤，而非 `as_any::<FaunaSystem>()`/trait 能力；自定义系统若叫 `fauna` 会误计/漏计。
3. `from_bootstrapped` 中 `fauna_system_from_initial_fauna` 的 `spawn_results` 被 `_` 丢弃，未统计失败/诊断（计划 W4.2 要求记录失败数）。
4. `new_from_bundle_with` 以 `state.report.site_count.clamp(1, 8)` 填 `SimConfig.settlements`：Blank 0 站点被抬成 1（当前 `from_bootstrapped` 用注入的 `econ`，字段不影响结果，但配置语义误导）。
5. `BootstrapContent::from_bundle` 零重叠回退完整内置 8 物种 → 可能生成内容包中不存在的物种（V0 保守策略，已文档）；163 物种未映射（已登记 V1）。
6. `BootstrapConfig::from_session_config` 对非法 style 静默回退 `Watershed`（`new_from_bundle*` 会先校验，但直接调用者会拿到静默回退）。
7. `new_session` 把 bundle 错误诊断映射为 `SessionError::Content(ContentError::Io(...))`（语义偏 Io，宜用校验/内容错误变体）。
8. `new_from_bundle_with` 在 `from_bootstrapped` 内已 `rehash_now()` 一次，覆盖 meta 后再 `rehash_now()` 一次（轻微重复开销）。
9. `GameSession::submit` 的 `affected` 仍来自占位 `resolve_power_op`（与 main 同；T6 接管后替换）。
10. 测试缺口：无存档恢复往返、无 `restore_session` meta/相位断言、无 `set_paused` 相位正向断言、无 1024²/2048² 尺寸边界（仅 128/256）。
11. 报告 §5 声称 `cargo test --workspace --locked` 40 targets 全绿未独立复核；§3「restore_session 仍走段 16 回放」未提该路径对 bundle 会话必失败；§6 合并注意未列 `systems.rs` 重复 `as_any`、`RealDriver.cached_hash`、7 系统与 main `session_root` MockContent 用例。
12. `SimSession::new` 非 bootstrap 路径仍无 fauna（T3 报告已注明；T5 计划让 `from_world_inner`/`new` 注册空 FaunaSystem 以统一系统表，合并时勿与 T3 的「仅 bootstrap 注册」混淆）。

---

## 3. 分支 B：`feat/v0-T4-chronicle-producers @ 86c62de`

### 3.1 生产者真实性核实（逐类对照源码/测试）

| # | 生产者 | 来源与映射 | 幂等/去重 | 测试 | 核实 |
|---|---|---|---|---|---|
| 1 | `WorldCreated` | `ensure_world_created`：账本已有 `EventKind::Genesis` 或 `text_key==WORLD_CREATED` 则只置标志；否则 `record_world_created(tick,size)`；构造期 + 每 tick | `world_created_done` 标志 | 1/10/12 | ✅ bootstrap 有 Genesis 不重复；`new`/`from_world` 补写 1 条 |
| 2 | `SettlementFounded` | `PoliWorld::events()`（append-only）按 `poli_cursor` 读取；`PoliEventKind::SettlementFounded{settlement,center}` → `PermId::from_raw(settlement.raw())` + `grid_to_cell(center)`（粗格中心 32×32）→ `record_settlement_founded(log, ev.tick, perm, cell, None)` | `known_settlements`（启动从账本播种）+ cursor | 7/12 | ✅ 事件映射/粗格中心正确；去重有效 |
| 3 | `SettlementAbandoned` | 同上 `SettlementAbandoned` → `record_settlement_abandoned`，地点取 `settlement_cells` | `abandoned_settlements` | 7 | ✅ |
| 4 | 人生事件（16 类） | `LifeState.events`（append-only，未 drain）按 `life_next_index` + `life_last_seq` 双游标；`recorder.record_life_event(log, ev, place)`，place 取 subject/target 名册 `cell`；`chronicle_kind_from_life` 映射 | 下标+`seq` 双游标 | 2/10/11/12 | ✅ 16 类映射由 recorder 覆盖；`events` 未被 tick 清空（核对 `life/mod.rs:1021-1050` 仅 `drain_events` 清空且无调用方） |
| 5 | 动物事件（6 类） | `FaunaSystem::last_events()` + `total_events()` 游标 → `append_fauna_events(log, events)`（`Spawned` 跳过；Born/Died/Predation/Ate/Migrated → Birth/Death/Death/Custom/Migrate） | `fauna_total_seen`（反向重置安全） | 8/9 | ✅ 核对 `fauna/system.rs`：每 step `drain_events()` 重置 `last_events` 并累加 `total_events`；桥在 tick 末读取，deferred tick 不会重复/漏记 |
| 6 | `PowerUsed` | 阶段 1 `(Command, Receipt::Applied{affected})` → `record_power_used(log, tick, op.power, op.center, affected)` | `seen_power_seqs` | 3/10/11/12 | ✅ |
| 7 | `PowerRefused` | ① 阶段 1 `Receipt::Refused` → `record_power_refused`；② `apply_command` 提交期 `resolve_power_op` 失败 → `record_power_refused_at(op, cmd.commit_tick, reason)` + `SessionEvent::PowerRefused` | 每次拒绝一条（无效命令不入队） | 4/10 | ⚠️ 与 V0-01 契约/T3 trait `submit` 分歧（P1-1）；tick 用 `cmd.commit_tick`（可能未来刻，P2-8） |
| 8 | `WeatherChange` | `WeatherSystem::weather().state` 的 `(epoch, kind)` 与 `last_weather` 比较；首次仅建基线；地点世界中心；`record_weather_change(log, tick, cell, kind, u32::from(intensity))` | `weather_seen` + `(epoch,kind)` | 5/10/11/12 | ✅（intensity 0..=255 与 recorder 文档 0..=1000 不一致，P2-2；tick 0 变化漏记，P2-3） |
| 9 | `HazardStarted/Ended` | `WeatherSystem::hazards().list` 过滤 `!phase.is_terminal()` → 按 `HazardId` 与 `known_hazards` diff；新增→`record_hazard_started(log, tick, cell, kind, u32::from(radius))`；消失→`record_hazard_ended(..., last.affected)` | `known_hazards` map | 6/10 | ⚠️ 开始事件 arg1 传 `radius` 而模板是「波及{arg1}处」（应为 affected_cells，P2-1）；结束用上一 tick 的 affected（P2-4） |

> 「9 类」口径：按统计字段为 10 项（world/settle_founded/settle_abandoned/life/fauna/power_used/power_refused/weather/hazard_started/hazard_ended）；按类归并为 8 类（settlement 合、hazard 合）或 9 类（hazard 起/止拆开）。实现与测试覆盖全部路径，报告 §3.2 表格 7 行与「9 类」措辞略有出入（P2-9）。

### 3.2 幂等 / 确定性 / tick 末 ingest / 视图不入哈希

- **顺序固定**：`sync` 内 `sync_poli → sync_life → sync_fauna → sync_power_results → sync_wx`；`ensure_world_created` 先于 `sync`；写入均在 `StorySystem::step`（阶段 8）之后、`ingest_chronicle_story` 之前（`tick.rs:140-166`）。
- **幂等**：游标（`life_next_index/life_last_seq`、`fauna_total_seen`、`poli_cursor`）+ 集合（`known_settlements/abandoned_settlements/seen_power_seqs/known_hazards`）+ `(epoch,kind)`；重复 `sync`/`ingest` 零新增（测试 9/10 断言 `total()==0`、`log.len()` 不变）；`SimChronicle::ingest` 按 `EventId` 游标幂等（测试 9）。
- **确定性**：`BTreeSet`/`BTreeMap`/有序 `Vec`，无 `HashMap`/浮点/墙钟/全局 RNG；双实例同 seed 同命令 60 tick 的 `ledger_rows` 文本、`EventView`、`entries`、`person_timeline`、`state_hash/world_hash` 全同（测试 11）；只读视图查询后 `snapshot_state_hash` 不变。
- **`promote_log_events_since`**（`story/mod.rs:432-459`）：核对与 `tick_story` 的 `promote_and_count` 同参数（`state.config.chronicle`/`seed`/`chronicle_variant_count`/`None`）；以写前 `last_event_id` 为 `after` 只晋升新增号段，避免 bootstrap 非空索引快照遮蔽桥事件；幂等前提成立。
- **无 `StorySystem`**：`enable_builtin_systems=false` 且未注册时桥不写入、`chronicle()` 空视图；`register_system` 后补 `WorldCreated` 并重建视图（测试 12 的 bootstrap 路径 + `session_root` 兼容）。
- **存档重放**：`restore_from_bytes` 重放每 tick 自然重建桥状态，恢复后 `ensure_chronicle_world_created` + `rebuild_chronicle_from_story`；测试 11 断言 `ledger_rows` 文本一致。**注意**：提交期 refused 与手动 `set_weather` 不在 command_log，回放型存档不会重现（P1-4/P2 说明）；T2 真段恢复需重播种游标（P1-4）。

### 3.3 `WeatherSystem` 与 `as_any` 设计

- **`WeatherSystem`**（`systems.rs:552-638`）：与 main 现有 `WeatherSystem`（simroot p1 fix r2）**逐项一致**——`name="weather"`、`Phase::Environment`、order 10、`step_weather`+`step_hazards`、`BudgetGuard`、`state_hash = mix64(hash_weather ^ hash_hazards.rotate_left(29) ^ 0x5758_5F53_4553_5359)`；唯一差异是 T4 额外提供 `hazards_mut()`（main 只有 `hazards()`；T4 测试 6 注入地震需要）。**并集 = main 版 + `hazards_mut()`**，无重复定义风险（合并时取 main，补 1 个方法）。
- **`SimSystem::as_any/as_any_mut`**：默认 `None`，7 个内置实现 + `FaunaSystem` 返回 `Some(self)`；对象安全、不参与哈希/调度/存档；与 main/simroot 同名同义。设计合理（避免强制所有自定义系统实现；代价是自定义系统须显式 opt-in，已在文档注明）。T4 的 `SimSession::system_as<T: SimSystem + 'static>` 比 main `T: 'static` 约束更窄，合并保留 main 版即可（T4 测试调用均满足）。

### 3.4 测试有效性（12 例）

`tests/chronicle_session.rs` 12 例均实打实走会话/桥：
1. 创世入账 + 模板渲染文本「天地初开…」+ `entries(WORLD)` + 视图只读不改哈希；
2. 注入 Birth/Death/Marry/StartJob → 类别/模板/个人史/`filtered(include_unpromoted)`；StartJob(importance 30) 未晋升不进 `entries`、在 `filtered` 可见；再步进幂等；
3. `apply_command(Power)` → 阶段 1 `Applied` → `PowerUsed`（MythDeity/落点/模板文本）+ `SessionEvent::PowerUsed` + `SessionEvent::Chronicle` + 再步进不重复；
4. 提交期越界/非法参数 → `PowerRefused`（Custom/importance 25/原因文案）+ `SessionEvent::PowerRefused` + 不入队/`commands_applied==0` + 两次拒绝两条；
5. 天气首次基线不产事件；`set_weather(Thunderstorm)` 1 条（中心格/「雷暴」/「天气」）；无变化不重复；再切 Rain 第 2 条；
6. 注入 Earthquake → `HazardStarted`（DisasterNatural/「地震」）；ttl 结束 → `HazardEnded`（DisasterBiotic/「平息」）；不重复；
7. `found_settlement/abandon_settlement` → `SettlementFounded/Abandoned`（粗格中心 (48,48)/类别/模板/`entries(SETTLEMENT)`）+ 幂等；
8. bootstrap 64² + 手动注册 `FaunaSystem` 跑 240 tick → 动物 PermId 事件入账并进 `SimChronicle`/`person_timeline`/渲染干净；
9. 桥级：6 类 FaunaEvent → Birth/Death/Death/Custom/Migrate，Spawned 跳过；重复 sync/ingest 幂等；5 行文本干净；
10. 桥级：world_created/天气基线/天气变化/灾害起止/重复 sync 全幂等，`stats.total==log.len()`，`ingest` 幂等与 `recent` 行数一致；
11. 双实例同 seed 同命令（神力+手动天气+注入人生）60 tick：文本/EventView/entries/person_timeline 全同、`state_hash/world_hash` 同；读视图不改哈希；`save_bytes→restore_from_bytes` 后文本一致；
12. 火种 256² 600 tick + rain@0 + 雷暴@50：WorldCreation/Life 类别/PowerUsed=1/WeatherChange=1/SettleFound/`person_timeline`/`filtered(PERSON)` 非空、渲染无 `{}` 占位、视图不入哈希、`log.len()>5`。

有效性高、断言具体；不足：未直接测试 `record_hazard_started` 的 arg1 语义、未测 `sync_poli` 失败路径、未测 T2 状态式恢复（受限于当前只有回放存档）、测试 8 依赖手动注册（与 T3 合并后失效，见 P1-3）。

### 3.5 B 发现清单

**P0：0**

**P1（4）**
- **B-P1-1（提交期 `PowerRefused` 语义分歧）**：V0-01 `GameSession::submit` 文档：「非法命令立即返回 `Receipt::Refused`（不入队，**不产生 `PowerUsed/PowerRefused` 事件**）」；T4 的固有 `apply_command` 在提交期拒绝时写账本 + `SessionEvent::PowerRefused`（测试 4 断言），而 T3/main 的 `GameSession::submit` 先 `resolve_power_op` 提前返回 `Refused`、**不经过** `apply_command` → 生产 trait 路径永不产生提交期 `PowerRefused` 账本/事件；且 `record_power_refused_at` 用 `cmd.commit_tick` 作 tick（可为未来刻）。**需主进程裁决**：(a) 遵循 V0-01：提交期拒绝不写账本/事件（改 T4 测试 4，仅阶段 1 权威拒绝才写）；或 (b) 记录拒绝：在 `GameSession::submit` 的拒绝分支也调用 `record_power_refused_at(op, 当前 tick, reason)`，统一固有/ trait 两入口，并同步修订 V0-01 契约文案与 T4 测试。
- **B-P1-2（合并阻断：5 文件 23 hunk 冲突 + 重复副作用/重复方法）**：main `f67303a` 试合：`lib.rs`(1)、`session/mod.rs`(1)、`session/host.rs`(5)、`session/systems.rs`(6)、`session/tick.rs`(10) 冲突；`story/mod.rs`（`promote_log_events_since`）与 `tests/session_root.rs`、`tests/bootstrap.rs` 自动合并干净。**直接并集会出现**：① `tick.rs` 中 main `run_command_phase` 已对每条 Power 回执推 `SessionEvent::PowerUsed/PowerRefused`，T4 `sync_chronicle_producers` 再推一遍 → **重复事件**；② `host.rs` 中 T4 的 `system_as/system_as_mut/story_state/chronicle/drain_session_events` 与 main `ports.rs`/trait 重复（E0592/遮蔽）；③ `systems.rs` 中 main 已有 `as_any` + `WeatherSystem`（T4 的 6 处冲突/重复）。**正确并集见 §4.2**。
- **B-P1-3（与 T3 合并后测试失效）**：T3 在 `from_bootstrapped` 自动注册 `FaunaSystem`；T4 测试 8（`fauna_events_feed_chronicle_through_session`）在 `from_bootstrapped` 后仍手动 `register_system(fauna).expect("register fauna")` → 合并树返回 `Err(DuplicateSystem)` panic。修：去掉手动注册（直接依赖 T3 自动注册），或该测试用 `enable_builtin_systems=false` 场景；同时 T4 测试 12 在 fauna 自动注册后事件更多，需复跑确认断言仍成立（预期成立）。
- **B-P1-4（T2 真段恢复的桥状态重播种）**：`ChronicleBridge` 游标/去重集（`life_next_index/life_last_seq/fauna_total_seen/poli_cursor/seen_power_seqs/weather_seen/last_weather/known_hazards/world_created_done/settlements_seeded`）不序列化、不入哈希；仅对**回放型** `restore_from_bytes` 安全（重放重建）。T2 的真实段恢复（直接注入 `LifeState/PoliState/FaunaState/StoryState/Weather`，不重放）落地后，桥从空游标开始 → 会把 `LifeState.events` 全部重新入账（重复 Birth/Death 等，新 EventId）、对活跃灾害重发 `HazardStarted`、对 `fauna.last_events` 重复 append，导致 `StoryState.log`/哈希与读档前分叉。**建议**：提供 `ChronicleBridge::reseed_from_state(story_log, life_events, poli_events, fauna_total, weather, hazards)`（按现有账本/游标最大值播种）或把桥游标纳入段 16 子区；T2/T5 合并前必须解决并加「保存→真段恢复→续跑 20 tick 逐 tick 等价」测试。

**P2（12）**
1. `sync_wx` 的 `HazardStarted` 把 `h.radius` 当 `affected` 传入 `record_hazard_started`（recorder 参数名 `affected`，模板「波及{arg1}处」）→ 文本把半径显示为波及处数；应传 `affected_cells`（或 0 并注明）。
2. `WeatherChange` 强度传 `WeatherState.intensity()`（0..=255），recorder 文档为 0..=1000；模板「强度{arg1}」口径需统一或文档注明。
3. 天气首观测基线在 tick 0 末建立 → tick 0 Environment 阶段内的天气变化漏记；仅强度变化不产事件；地点恒为世界中心而非实际格。
4. 灾害结束事件用上一 tick 观测的 `affected_cells`（最后 tick 的增量未刷新到 `known_hazards`）。
5. `sync_poli` 先 `known_settlements.insert` 再 `record_settlement_founded?`：若 append 返回 `StoryError`，ID 已记入 known 且 cursor 未推进，下 tick 重扫时被去重跳过 → 该聚落事件永久丢失（应 append 成功后再 insert，或失败回滚）。
6. 聚落事件 `PermId::from_raw(settlement.raw())` 与 `PersonId` raw 同空间（V0-05/17 既有约定）；`person_timeline(raw)` 可能把同 raw 的聚落事件并入某人的时间线（V1 需分域 ID/角色过滤）。
7. `LifeState.events` 与 `PoliWorld::events()` 为 append-only 且桥只读不 drain → 长跑/soak 内存持续增长（不改哈希是对的，但应有上限/定期压缩或明确 V0 风险）。
8. `record_power_refused_at` 以 `cmd.commit_tick` 作事件 tick：未来 `commit_tick` 的提交期拒绝会写入未来 tick 事件，与随后阶段 1 事件 tick 非单调；应使用当前 `self.tick`。
9. 报告 §3.2 表格 7 行 vs「9 类」口径；`record_hazard_started` 参数语义未在报告注明；§5「不 drain 不改 LifeState 指纹」成立但未提 events 增长。
10. 测试缺口：`sync_poli` 失败回滚、hazard arg1 文案数值、T2 状态恢复（见 P1-4）、提交期 refused 在 `GameSession::submit` 路径的语义。
11. 报告 §6 声称 `cargo test --workspace --locked` 71 targets 全绿未独立复核（`wb_sim` 全量与 clippy 已复核）。
12. `host.rs` 新增固有 `chronicle()`/`drain_session_events()` 遮蔽 `GameSession` trait 同名方法（行为等价，但文档应说明）；`T4::system_as` 约束比 main 窄（合并取 main）。

---

## 4. 与当前 main 的冲突面与合并建议

### 4.1 试合结果（main `f67303a`，`git merge --no-commit --no-ff`，临时 worktree 已清理）

- **A（T3）**：文本冲突 **6 文件**——`crates/wb_sim/src/lib.rs`(1)、`session/mod.rs`(1)、`session/host.rs`(7)、`session/tick.rs`(5)、`tests/bootstrap.rs`(1) 为 `UU`，`session/ports.rs` 为 `AA`（add/add，17 hunk）；`bootstrap.rs`、`systems.rs`、`fauna/system.rs`、`behaviors.rs`、`wb_headless/{lib.rs,real_driver.rs}` 自动合并。**自动合并后仍不可编译**：`systems.rs` 重复 `as_any/as_any_mut`（5 内置 impl + trait 各 2 份）；`wb_headless/real_driver.rs` 的 `real_driver_from_bundle` 用已不存在的 `commands_total` 且缺 `cached_hash`。合并后 main 测试 `session_root::game_session_trait_object_reports_events_and_chronicle` 会因 MockContent 失败（A-P1-3）。
- **B（T4）**：文本冲突 **5 文件 23 hunk**——`lib.rs`(1)、`session/mod.rs`(1)、`session/host.rs`(5)、`session/systems.rs`(6)、`session/tick.rs`(10)；`story/mod.rs`（`promote_log_events_since` 自动并入）、`tests/session_root.rs`、`tests/bootstrap.rs`、`tests/chronicle_session.rs`(新增) 自动合并干净。

### 4.2 推荐合并方式（T3+T4 同批合入最新 main 的单一集成提交；两分支同源 `f90f873`，建议先 rebase/merge main 到集成分支再解冲突）

**原则：main 已含 simroot p1 fix r2 的 `ports.rs`/`WeatherSystem`/`as_any`/`session_events`/`chronicle`/`NOTICE_AUTO_SAVE`，一律以 main 为底，只叠加两分支的增量。**

1. **`crates/wb_sim/src/session/ports.rs`（A 核心）**：以 main 版为底（保留 `weather()/hazards()` 访问器、`restore_session`、`GameSession`/`SessionSaveSource` impl），叠加 T3：
   - 新增 `SimSession::new_from_bundle` / `new_from_bundle_with`（`ports.rs:70-160` 原样迁入；依赖的 `BootstrapConfig/Content/BootstrapError/SessionBuilder/build_bundle` import 一并加）；
   - 新增 `map_bootstrap_error`；
   - `SimSessionDriver` 增加 `build_session_with_bundle`、`new_session_with_bundle`；`new_session` 换成 T3 的 `read→build_bundle→new_session_with_bundle`（并处理 A-P1-3 的 MockContent 用例/回退裁决）；
   - `restore_session` 保留 main 版（不覆写 `phase`），并修 A-P1-1/A-P1-4：用 `loaded.meta.content_hash/rule_hash/mode` 恢复 `meta`/`session_config` 后 `rehash_now()`（或交 T2）。
2. **`crates/wb_sim/src/session/host.rs`**：以 main 版为底（已含 `session_config/phase/session_events/chronicle/terrain_snap/WeatherSystem` 与 `story_chronicle`），叠加：
   - T3：`from_bootstrapped` 在 `enable_builtin_systems` 内、`StorySystem::from_state` 之后注册 `FaunaSystem`（`fauna_system_from_initial_fauna`，保留 `fauna` 进 `bootstrap_fauna`；可顺手记录 `spawn_results` 失败数）；`population()` 过滤 `fauna` + 新增 `animal_population()`；不移植 T3 的 `chronicle_from_systems`（main 已有 `story_chronicle`）；
   - T4：`chronicle_bridge: ChronicleBridge` 字段（两构造器初始化 `ChronicleBridge::new()`）；构造期调用 `ensure_chronicle_world_created(Tick::new(tick))`（在 `story_chronicle`/`rehash_now` 之前；`new` 路径写 `WorldCreated`、bootstrap 见 Genesis 不重复）；`register_system`/`remove_system` 后调用 `ensure_chronicle_world_created` + 重建 `chronicle`；`apply_command` 的 `PowerRefused` 分支换成 T4 的 `record_power_refused_at`（若裁决 b；若裁决 a 则不加）；新增 `sim_chronicle()`、`session_events()`、`story_state_mut()`、`push_session_event()`、固有 `chronicle()`/`drain_session_events()`（或删掉固有版本让测试改用 trait 方法）；**删除 T4 的 `system_as/system_as_mut/story_state`（与 main `ports.rs` 重复）**；`restore_from_bytes` 保留 main 的 rebuild，必要时补 `ensure_chronicle_world_created`。
3. **`crates/wb_sim/src/session/systems.rs`**：**整文件取 main**（已含 `as_any/as_any_mut` 与 `WeatherSystem`），仅给 `WeatherSystem` 补 `hazards_mut()`（T4 测试 6 注入灾害用）。
4. **`crates/wb_sim/src/fauna/system.rs`**：加 T3/T4 的 `as_any/as_any_mut`（main 的 `FaunaSystem` 尚无）。
5. **`crates/wb_sim/src/session/chronicle_bridge.rs`**：T4 新文件原样加入；**删除 `sync_chronicle_producers` 里对 `applied_powers` 的 `SessionEvent::PowerUsed/PowerRefused` 推送循环**（main `run_command_phase` 已推，避免重复）；建议同时修 P2-1（hazard arg1 用 `affected_cells`）、P2-5（先 append 成功再 insert known）。
6. **`crates/wb_sim/src/session/tick.rs`**：**以 main 为底**（已含 `Notice`、`PowerUsed/PowerRefused`、`MAX_SESSION_EVENTS` 有界、`auto_save_due`/`wheel_due`、`terrain_snap`、`prev_story_event`+`SessionEvent::Chronicle`、`ingest_story`、`drain_due_into`）：
   - `SessionExecutor` 加 `applied_powers: Vec<(Command, Receipt)>`，在 `run_command_phase` 对 `CommandKind::Power` 收集 `(cmd.clone(), receipt.clone())`（main 已有 receipt 变量）；
   - 在 `run_tick` 作用域结束、`dirty_chunks` 捕获之后、main 的「编年史新增事实 → SessionEvent::Chronicle」块**之前**插入 `let sync_stats = self.sync_chronicle_producers(tick, &applied_powers); outcome.system_errors += sync_stats.errors;`；
   - 保留 main 的 `ingest_story`（T4 的 `ingest_chronicle_story` 等价，二选一，不重复调用即可；重复调用也幂等）；
   - 丢弃 T3 对 tick.rs 的全部改动（main 已覆盖且更完善）。
7. **`crates/wb_sim/src/story/mod.rs`**：保留 T4 `promote_log_events_since`（自动合并干净）。
8. **`crates/wb_sim/src/session/mod.rs` / `lib.rs`**：并集——`pub mod chronicle_bridge;` + 重导出 `ChronicleBridge/ChronicleSyncStats/ChronicleTickInput/HazardSnapshot/WeatherSnapshot`；保留 main 的 `WeatherSystem`/`MAX_SESSION_EVENTS`/`SimSessionDriver`/`SimChronicle` 导出，避免重复 `pub use`。
9. **`crates/wb_sim/src/session/bootstrap.rs`**：T3 的 `from_session_config`/`from_bundle` 自动合并干净，保留。
10. **`crates/wb_headless/src/real_driver.rs` / `lib.rs`**：保留 main 的 `RealDriver`（`cached_hash: StdCell<Option<u64>>`），加入 T3 `real_driver_from_bundle`，构造改为 `cached_hash: StdCell::new(None)`；`lib.rs` 导出 `real_driver_from_bundle`。
11. **测试适配**：
    - `wb_sim/tests/bootstrap.rs`：`system_count()==7`（+fauna 断言）；
    - `wb_sim/tests/session_driver.rs`：`system_count()==7`；测试 7 `set_paused(true)` → `Paused`、`set_paused(false)` → `Running`；新增 bundle 会话 `save_bytes→restore_from_bytes` 与 `driver new_session→restore_session` 往返测试（A-P1-1）；如改 `new_session` 回退策略则调整测试 8；
    - `wb_sim/tests/session_root.rs`（main）：`game_session_trait_object_reports_events_and_chronicle` 改用有效内容源（如 `DirContentSource(content/)` 或确认 `MockContentSource::new()` 可用）或保留回退；其余 `system_names`（`SimSession::new` 仍 6 系统）不变；
    - `wb_sim/tests/behaviors.rs`：T3 改动自动合并（4 人 + 1 鹿、`register_system` 返回 Err）保留；
    - `wb_sim/tests/chronicle_session.rs`：测试 8 去掉手动 `register_system(fauna)`（T3 自动注册）；测试 12 复跑确认（fauna 已注册）；
    - `wb_headless/tests/{sim_driver,session_codec_roundtrip,longrun}`：回归确认（`real_driver_from_bundle` 编译修复后）。
12. **合并后门禁**：`fmt --check`；`clippy --workspace --all-targets --locked -D warnings`（默认与 `--no-default-features`）；`cargo test --workspace --locked`（含 `session_codec_roundtrip`、`sim_driver`、`longrun`、`behaviors`、`bootstrap`、`session_driver`、`chronicle_session`、`chronicle_feed`）；`verify.mjs --fast`；记录新 `world_hash`（T4 在 `new` 路径写入 `WorldCreated`、`from_bootstrapped` 加 fauna 会改变 `state_hash/world_hash`，需按计划 §5.2 重录相关金值/报告）。

### 4.3 与 T2 / T5 / T6 的衔接

- **T2（真实分段存档）**：必须携带/校验 `meta.content_hash/rule_hash/mode` 并从 `LoadedSession.meta` 恢复（同时关闭 A-P1-1/A-P1-4）；`ChronicleBridge` 游标需随段 16 子区持久化或由恢复状态重播种（B-P1-4）；`restore_from_bytes`/`restore_from_loaded` 恢复后重放 `apply_content_templates`（P2-1）。
- **T5（Fauna 存档/视图/事件）**：T3 已把 `FaunaSystem` 接入 `from_bootstrapped`（非 bootstrap 路径是否注册空系统由 T5 决定，注意 `tests/session_root.rs` 对 `SimSession::new` 6 系统/名字的断言）；`FaunaSystem` 的 `encode_state/decode_state` 仍为空（T5 补）；T4 桥已消费 `last_events/total_events`，T5 的恢复路径须同步 `total_events` 或触发桥重播种。
- **T6（PowerRuntime 接管阶段 1）**：T4 桥消费 `(Command, Receipt)` 对，只要 T6 仍产出该对即可无缝；`PowerUsed/PowerRefused` 的账本入账建议集中到桥/会话层（避免 `PowerRuntime` 与桥双写）；`PowerRefused` 语义（B-P1-1）需在 T6 前定案；`hazards_mut()`/`weather_mut()` 保留给 T6 注入。
- **T7/T8**：`real_driver_from_bundle` 与 `GameSession`/`SimSessionDriver` 可用；`SessionEvent::WorldCreated/PowerUsed/PowerRefused/Chronicle/Notice` 齐全；`SimSession::chronicle()`（固有或 trait）与 `sim_chronicle()` 可服务 UI 观察器/编年史页。

---

## 5. 报告一致性核查

- **A 报告**：§1 改动清单与实际 diff 一致（14 文件、ports 478 行、session_driver 11 测）；§4 测试清单 11 例与代码一致且实跑全过；§5 门禁数字与本次 `wb_sim` 复跑一致（562 passed）；§2 接口签名与代码一致。**不一致/遗漏**：① §3 未提 bundle 会话 `save→restore` 必失败（A-P1-1，实测复现）；② §6「合并注意」称 `from_bootstrapped` fauna 注册与 `systems.rs` `as_any`「并集友好」，但 main 已含 `as_any` 与 `WeatherSystem`，自动合并实际产生重复方法、`real_driver` 字段不匹配、系统数应为 7、main `session_root` MockContent 用例会失败——报告基于 `f90f873` 的「simroot 未合」前提已过时；③ §5.1 全 workspace 40 targets 未独立复核。
- **B 报告**：§2 变更地图与实际 diff 一致（12 文件、chronicle_bridge 921 行、12 测）；§3.2 生产者映射与代码一致（除「9 类」vs 7 行表格口径、hazard arg1 实为 radius）；§3.3/§3.4 幂等与测试描述与代码一致；§4 12 例与代码/实跑一致；§6 门禁 `wb_sim` 数字与复跑一致。**遗漏/偏差**：① 未提与 T3 合并后测试 8 的手动注册会冲突（B-P1-3）；② 未提 T2 状态式恢复需要桥重播种（B-P1-4）；③ §5 称「与 simroot 同名同义并集」，实际 main 的 `host.rs`/`ports.rs` 已有 `system_as/chronicle/session_events`，直接并入会重复方法/重复事件推送（B-P1-2）；④ 全 workspace 71 targets 未独立复核。

---

## 6. 行动建议（供主进程裁决）

1. **A（T3）**：结论 **有条件通过 7.4/10（P0 0 / P1 4 / P2 12）**。先派小修（或随合并提交）：
   - 必做：修 A-P1-1（`restore_session` 用 `loaded.meta.rule_hash/content_hash` + 载荷补 `rule_hash` 或明确交 T2 并补回归测试）、A-P1-4（不覆写 `Paused`、校验 meta）；
   - 按 §4.2 与 T4 同批合入；测试适配 A-P1-3。
2. **B（T4）**：结论 **有条件通过 8.1/10（P0 0 / P1 4 / P2 12）**。主进程先裁决 **B-P1-1**（提交期 PowerRefused：按 V0-01 不记 vs 两入口统一记，二选一后改代码/测试/契约文档）；按 §4.2 并集合入（去重 `PowerUsed/PowerRefused` 推送、取 main `host/systems/tick` 为底）；合并 A 后改测试 8；与 T2 对齐 B-P1-4。
3. **合并顺序建议**：建集成分支（或同批 merge）`main(f67303a+) + T4 + T3` 手工并集（T3/T4 都基于 `f90f873`，直接各自 merge 会产生二次冲突），按 §4.2 清单解冲突 → 复跑门禁 → 主进程评审合并/推送/打 tag。若必须拆两次：先合 T4（冲突 5 文件但无 add/add；需改 tick/host/systems 去重）→ 再合 T3（ports add/add + host/tick 冲突，T3 tick 改动整体丢弃）。
4. **后续派发**：T2 补 `rule_hash/mode` 持久化与 `LoadedSession.meta` 校验 + 桥重播种；T5 补 `FaunaSystem::encode/decode` 并统一 `new`/bootstrap 系统表；T6 接 `PowerRuntime` 并复用桥的 `(Command, Receipt)` 入账；T7 用 `real_driver_from_bundle` 跑 `v0_slice` 的 Bootstrap 场景。

---

## 7. 证据与限制

- 分支 worktree：`E:/新worldbox项目调查/game-worktrees/v0-T3-content-bootstrap-driver @ 1cc7f9f`、`.../v0-T4-chronicle-producers @ 86c62de`（只读，未改）；`CARGO_TARGET_DIR=E:\rust\target-review-t34\{t3,t4}`（已删）。
- 临时 worktree（均已 `git worktree remove --force` 清理）：`review-probe-t3`（detached `1cc7f9f` + `tests/zz_review_probe.rs` 探针，复现 `restore_from_bytes` 哈希不符）、`review-merge-t3`、`review-merge-t4`（main `9933317`/`f67303a` 上 `git merge --no-commit` 冲突清点）。
- 关键对照文件：`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md` T3/T4/W1/W3/W4/W5/§5；`synthesis/qa/impl-review-simroot-bootstrap*.md`、`impl-review-simroot-e-r2*.md`；game 仓 `crates/wb_api/src/session.rs`、`crates/wb_sim/src/session/{host,ports,systems,tick,bootstrap,save}.rs`、`chronicle/recorder.rs`、`chronicle/templates.rs`、`story/mod.rs`、`fauna/{system,v005}.rs`、`wx/{weather,hazard}.rs`、`wb_headless/src/real_driver.rs`。
- 限制：未复跑全 workspace 测试（E 盘/内存约束；报告自述全绿）；未构建「main+T3+T4」手工合并树（仅给出逐文件并集方案与冲突清点）；`wb_headless` 除 `--lib` 外的测试未在 T3 分支复跑（main 上相关用例的兼容性已静态分析）。
