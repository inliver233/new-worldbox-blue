# V0 集成接线计划（SimSession + Save + Chronicle + Fauna + Powers + App Bridge）

> 任务：`v0-integration-plan`（架构/集成规划子进程；只读 game 仓）
> 基准快照：**game main @ `3474e3c`**（"merge(v0): V0-06 fauna behavior …" 提交；撰写期间主进程正在工作树中合并 `feat/i6-powers-handlers`，工作树出现 `UU crates/wb_api/src/{command,lib,power,view}.rs`——**本报告所有行号以 `git show 3474e3c:<path>` 为准**；实现子进程必须在干净 commit 上建 worktree，不得基于脏工作树开工）。
> 配套：`V0_INTEGRATION_WIRING_PLAN-SUMMARY.md`、`synthesis/qa/v0-integration-plan-log.md`、`INBOX.md` 追加 1 条。
> 参照：`V0_PLAYABLE_SLICE.md` V0-01…V0-18 行；`V0_ACCEPTANCE_CHECKLIST.md`；`GAME_DEV_REQUIREMENTS.md`。

---

## 0. 执行摘要（TL;DR）

**主干契约与大多数零件都已在 main 上**（V0-01 端口、V0-03 存档编解码、V0-04 内容包、V0-05 bootstrap、V0-06 fauna、V0-17 编年史、V0-18 longrun、content-lang-pack、i5 第一屏、verify_v0 脚手架），**缺的不是"再造模块"，而是四座"桥"和一次"收口"**：

1. **`SimSession` 还没有实现 `wb_api::session::GameSession` / `SessionDriver` / `SessionSaveSource` / `ChronicleView`**（main 上无 `impl GameSession for SimSession`；`wb_app::session::GameSession` 是另一套自造结构体）。这些实现在 `fix/simroot-p1-fix @ 43840ed`（已 rebase 到 main，0 behind / 3 ahead）待合，提供：`ports.rs`（trait 实现 + `SimSessionDriver`）、`systems.rs` 的 `WeatherSystem`（Phase 2 Environment）、`host.rs` 的 `session_config/terrain_snap/phase/session_events/chronicle` 字段、`tick.rs` 的 `drain_due_into`/`AUTO_SAVE Notice`/`PowerUsed|PowerRefused|Chronicle` 事件、`view_source.rs` 不可变地形快照。
2. **存档仍是"段 16 WSIM 回放载荷 + 18A 地形回退"**：`SimSession::save_bytes()`（`host.rs:1059`）把配置+命令日志+期望哈希编码进段 16；simroot 的 `SessionSaveSource::write_sections` 只写段 16、`terrain()` 只给 18A 热层。V0-03 的 `WbsvCodec` 真实分段（5 clock / 6 highwater / 7 roster / 8 kin / 11 jobs+冷却 / 14 facts / 16 world_state(16B eco/16C wx) / 18A+18B+18D）**没有任何生产源对接**。且 `SimSession::world_hash` 仍是 `WB-SIM-WORLD-v1` 域（`host.rs:1001-1057`），**不是** V0-01 契约的 `WBH2`（`wb_world::hash::compose_world_hash`，`wb_world/src/hash/world.rs:269`）。
3. **神力（V0-07）尚未合入**：`feat/i6-powers-handlers @ e546005`（4 ahead / 43 behind main）带着 `crates/wb_sim/src/powers/*`（约 5,000 行：`PowerRuntime`/`PowerRegistry` 52 神力 / 12 handler / `PowerState` 冷却·充能·信仰 / `SimControl` / 撤销）与扩展后的 `wb_api::{power,command}.rs`（15 个 `CommandKind` 变体）。关键障碍：**`PowerRuntime` 自带一份 `WorldMap` + `EditState`（`runtime.rs:335-363`），与 `SimSession` 的 `world: Arc<RwLock<WorldMap>>`、`edit: EditState` 是两份世界**；必须解耦为借用式 `PowerService` 才能进 `SimSession` 阶段 1。当前主进程正在工作树里做这次合并（冲突未解）。
4. **`wb_app` 仍是自造会话**：`AppRuntime.session: Option<wb_app::session::GameSession>`（`app_shell.rs:47-49`），其 `step_tick()` 自己按 `tick_life → movement_step → step_economy → tick_story → planning_phase_step` 顺序调 `wb_sim` 子系统并自写 `movement_step` 胶水；`SessionBridge`/`SessionPort`（`session/bridge.rs`）未被 `AppRuntime` 使用；`TickClock` 已存在（`session/tick_clock.rs`）；存档走 `SaveBuilder`+`AppSaveMeta`+重演。它**不消费** `ContentBundle`、`SimSession`、`SimChronicle`、神力命令、Fauna。
5. **`wb_headless` 真实场景执行器仍是旧壳**：main 的 `RealDriver`（`real_driver.rs:23`）包具体 `SimSession` 实现旧 `wb_api::sim::SimDriver`（不是 `GameSession`）；`scenario_runner::driver_capabilities` 返回 `&[]`（`scenario_runner.rs:577`），所有 `requires` 断言永远 pending；`Save`/`Load`/`Bootstrap`/`Spawn` 命令未落地。`feat/v0-08-slice-run @ c9acc18`（1 ahead / 56 behind）含 `real_scenario.rs`（1049 行）与 `RealDriver` 的 Save/Load/Keyframe 改造，实测 `v0_slice` 15 PASS / 4 PENDING——但它写在 V0-03/04/05/17/fauna 合入之前，**必须 rebase 后改走 `Box<dyn GameSession>` / 真存档 / bootstrap / PowerRuntime / chronicle**。
6. **`wb_app` 三条 UI 支线全部未合、且互相冲突**：`feat/v0-12-hud-panels @ 26bab85`（2 ahead / 34 behind；HUD/面板/观察器/编年史/存档面板/神力选择器 + 20 个 `UiAction` 变体入 `wb_api::ui` + `Lang{En,Zh}` 202 键）、`feat/v0-10b-assets-bind @ 360bbb5`（8 ahead / 18 behind；`assets.rs` 纯 Rust PNG 解码 + `WorldArt` trait + 真实图集绑定 + 群系 ID→资产序映射修复）、`feat/v0-14-input-script @ 6257bd1`（2 ahead / 83 behind；`input/*` + `session/script/*` + `--screenshot-script` JSON 脚本，但混入了 `wb_world`/`wb_save`/`wb_sim` 旧基线改动）。合并次序必须是 **v0-12 → v0-10b → v0-14**，再在其上做 `SimSession` 桥接与 i18n（`Loaded.loc`/`LocBundle`→`wb_app` I18n）。
7. **性能**：`perf/sim-tick-spike @ f9b6eb1`（1 ahead / 43 behind）用 `TerrainDigestCache`（按块 revision 失效）消除 `StateHash@50` 的 100–140 ms 全图地形 BLAKE3 尖峰，与 simroot 的 `host.rs` 冲突需手工并集；`RealDriver::state_hash()` 每 tick 全量哈希是 v0-08 双跑 57 s 的主因，应改缓存 + 检查点策略。

**推荐实现子任务 9 个（T1…T9）**，其中 T1（段编码单源下沉 `wb_api::save::seg`）与 T6（PowerRuntime 借用化）可立即并行；T2/T3 在 simroot 合入后并行；T7 依赖 T2/T3/T5/T6；T8 依赖 T2/T3/T5/T6 且与三条 UI 支线合并串行；T9 收口验收。

---

## 1. 基准快照与只读事实

### 1.1 game 仓 main 历史（`git log --oneline -15`，@ `3474e3c`）

| 顺序 | commit | 内容 | 状态 |
|---|---|---|---|
| 1 | `3474e3c` | merge(V0-06 fauna behavior：FaunaState 7 态机/8 物种/FaunaSystem/EventLog 桥) | **已合**（撰写时最新） |
| 2 | `cf199bf` | merge(V0-18 soak/longrun harness：`wb_headless longrun`/`soak` 别名/`scripts/soak.mjs`) | 已合 |
| 3 | `bff651d` | merge(V0-16 verify_v0 scaffold + stages B–G 升级) | 已合（`scripts/verify_v0.mjs`） |
| 4 | `782161b` | merge(content localization pack：`zh_cn`/`en` LocTable + `wb_data` loc loader) | 已合 |
| 5 | `4cf6d20` | merge(V0-03 save roundtrip：`WbsvCodec`/`SaveStore`/段 5/7/8/11/14/16/18A/18D) | 已合 |
| 6 | `860ef8f` | merge(V0-04 content bundle：`build_bundle`/`ContentSource`/`ContentTables`) | 已合 |
| 7 | `dbcdf0e` | merge(V0-17 chronicle feed：`SimChronicle` impl `ChronicleView`/生产者/模板) | 已合 |
| 8 | `a074593` | merge(i5 first playable screen：菜单→新世界→世界视图/相机/缩放/HUD 骨架) | 已合 |
| 9 | `5d1bc45`/`4a61c4c` | merge(V0-05 session bootstrap：火种站点/户/成人/初始动物) | 已合 |
| 10 | `b0eeaf6` | merge(V0-01 wb_api contract increment：`GameSession`/`SaveCodec`/`ChronicleView`/`ContentSource`/`TickClock`) | 已合 |
| 11 | `96a9a4a` | merge(sim: powers handlers 12 demo handlers) | **历史上合过，但被后续合并覆盖丢失**：main tree 无 `crates/wb_sim/src/powers/`，`wb_api/power.rs` 回到 180 行——必须以 `feat/i6-powers-handlers` 现存分支重新合入，并在每次合并后跑 `git ls-tree` 断言防丢 |
| 12 | `9a12f0e`/`bbbaabe` 等 | M-14 hash 单源、PassGrid/Cell 统一、patrol 修复 | 已合 |

### 1.2 未合分支台账（同一时刻读取；分支仍在被主进程更新）

| 分支 | tip | ahead / behind main | 内容要点 | 建议 |
|---|---|---|---|---|
| `fix/simroot-p1-fix` | `43840ed`（含 `f9b030f`、`4d7bfa6`） | **3 / 0** | `session/ports.rs`（`GameSession`+`SessionSaveSource`(段16+`terrain()`)+`SimSessionDriver`）、`session/chronicle` 改用 main V0-17 `SimChronicle`（每 tick `ingest_story`）、`WeatherSystem`(Phase 2, order 10)、`from_bootstrapped` 初始化新字段、`CommandQueue::drain_due_into`/`restore_pending`、`AUTO_SAVE` Notice、`ViewSource` 不可变 `terrain_snap`、`session_root.rs` +21 测试、`tests/session_codec_roundtrip.rs` | **第一优先合**（唯一 based-on-current-main 的实现分支）；合并前读 diff 核对 `wb_sim/src/lib.rs`、`host.rs` 与 V0-06 fauna 的并集；合后立刻用 WbsvCodec 跑 `session_codec_roundtrip` |
| `feat/i6-powers-handlers` | `e546005` | 4 / 43 | `wb_sim/src/powers/{mod,runtime,registry,state,shape,handlers,tests}.rs`；`wb_api/{power,command,codec}.rs` 扩展（15 `CommandKind`、`PowerPreview` 富字段、`Resolution`、`PowerShape`/`TerrainOp`/`EntityOp`/`WeatherOp`/`HazardOp`、`PARAM_USE_DEFAULT`）；`wb_net` wire 对齐（**冲突面大**） | 主进程已在做；合入后需立即跑 `wb_net`/`wb_headless/tests/powers_world_hash.rs` 回归；**PowerRuntime 借用化（T6）另派** |
| `perf/sim-tick-spike` | `f9b6eb1` | 1 / 43 | `host.rs`：`TerrainDigestCache` 按块 revision 缓存 terrain digest（digest 逐字节不变）+ 测试 | 在 simroot 合入后**手工并集**（同改 `host.rs` 字段 + `compute_state_hash`） |
| `feat/v0-08-slice-run` | `c9acc18` | 1 / 56 | `wb_headless/{real_scenario.rs(新),real_driver.rs,cli.rs,runner.rs,lib.rs,scenario_runner.rs}` + `tests/real_scenario.rs` | **不可直接合**；T7 以它为蓝本 rebase 到新 main |
| `feat/v0-12-hud-panels` | `26bab85` | 2 / 34 | `wb_app/{hud/,panels/,ui/{powers,toast,widgets}.rs}`、`state.rs`/`app_shell.rs`/`screens/mod.rs`/`session/mod.rs`/`raster.rs`/`tour.rs`/`headless.rs`/`i18n.rs(Lang En/Zh)` + `wb_api/ui.rs`（20 个 `UiAction` 变体与 `PanelId/ToolGroup/ObserveTool/PlaceTool/ChronicleFilter`） | 合入顺序第 1；需在 main 上解冲突并保留 main 的 `UiBackend{render,hit_test}`、`AppSaveMeta`、`SessionControl` 等 |
| `feat/v0-10b-assets-bind` | `360bbb5` | 8 / 18 | `wb_app/src/assets.rs(新 ~1700 行)`、`WorldArt` trait、`art(1024×2688)` 合并页、`WW_TO_ASSET_BIOME` 26 项映射、`--shot-set v0_10`、`scene.rs`/`raster.rs`/`screens/mod.rs`/`session/mod.rs`/`ui/font.rs`/`ui/mod.rs`/`main.rs`/`headless.rs`/`tour.rs`/`lib.rs`；`tests/screenshots/v0_10_*.png` 9 张、`01..10_*.png` 重录；`tools/art/**`（225k 行生成脚本） | 合入顺序第 2；审校已指出：在 main@a074593 上有 6 hunk 冲突、截图需在合并后重录（1024 Watershed/5X/10X/DET） |
| `feat/v0-14-input-script` | `6257bd1` | 2 / 83 | `wb_app/src/input/{mod,event,state,backend,keymap,router}.rs`、`wb_app/src/session/script/{mod,json,runner}.rs`、`wb_app/tests/input_script.rs`、`scripts/*.json`、AppConfig 新字段、`main.rs run_script_headless`；**并含旧基线改动** `wb_world/src/{chunk,grid,gen/{mod,steps_final}}.rs`、`wb_world/src/edit/*`、`wb_save/src/{blake3,fixture,replay}.rs`、`wb_sim/src/command.rs(+57)`、`crates/wb_headless/tests/full_stack.rs(2181)` | **必须拆包**：仅取 `wb_app/src/input/**`、`wb_app/src/session/script/**`、`wb_app` CLI 接线与测试；其余非 app 文件改动逐个裁决（很可能已被 main 的 M-14/PassGrid 修复覆盖或冲突，勿用旧版覆盖 main） |
| `feat/v0-16-verify-scaffold` | `e1e2367` | 1 / 58 | 初始 verify_v0 脚手架 | **已被 main `bff651d`/`3476767` 取代，分支废弃**（仅当需要对照历史） |
| `feat/i6-realdriver` | `06f570d` | 4 / 70 | 旧 `RealDriver`/`wb_save/src/resume.rs`/`timewheel` 扩展 | **被 main `real_driver.rs` 与 V0-03 覆盖，仅供 T7 参考 `wb_save/src/resume.rs`** |
| `feat/i6-eco` | `a4f65de` | 4 / 70 | `wb_world/src/ecol/*`（物种原型/NPP/放牧/演化） | **V0 之外**，不要在 V0 收口期碰；V1 再接 `FaunaSpeciesTable::from_content_species` 与 `PartsHash.elements` |
| `content-lang-pack` | 已合（`782161b`） | — | `wb_data/src/loc.rs`（`LocTable:72`、`LocBundle:325`、`parse_loc_file:251`、`load_lang_dir:524`）、`Loaded.loc`（`load.rs:1613`）、`content/lang/{zh_cn,en}.ron` | 已合；缺 `wb_app` 消费（W8） |

### 1.3 硬约束（实现子进程必须遵守）

- **依赖方向**：`wb_sim` 只依赖 `wb_core`/`wb_api`/`wb_world`/`wb_path`/`wb_data`，**不依赖 `wb_save`**（`wb_sim/Cargo.toml`）；`wb_api` 只依赖 `wb_core`；`wb_save` 依赖 `wb_core/wb_api/wb_data/wb_world`；`wb_app` 可直接依赖 `wb_core/wb_api/wb_world/wb_sim/wb_save/wb_data/wb_path/wb_render/wb_headless/...`（`scripts/check_deps_gate.sh:124-131` D44 白名单）；`wb_headless` 允许 `wb_core wb_api wb_sim wb_save wb_world wb_path wb_data wb_net wb_narrative wb_mod`。
- **`#![forbid(unsafe_code)]`**、零新第三方依赖（`Cargo.lock` 不可变；`--locked`）、确定性 L1（无浮点/墙钟/`HashMap` 迭代序/全局 RNG，只有整数 + `wb_core::stream`/`mix64`/`blake3`）。
- 合并门禁：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`bash scripts/check_deps_gate.sh`、`bash scripts/check_unsafe_scan.sh`。
- 存档不变量：`save_bytes ≤ 8 MiB @1024²`；`SessionSaveSource` 不写段 0–4（codec 独占；写了被忽略）；段 18 优先由源写完整 TLV（未写则 codec 用 `terrain()` 回退，此时 `GenMeta` 仅 `style` 有效、`world_hash` 为 0）；`meta.rule_hash`/`content_hash` 单一真源；`SectionWriter::write_section` 对同一 id 重复写报错（`E-SAVE-INPUT`）。
- 1 字节损坏 → `ChecksumMismatch`（`WbsvCodec::decode` 容器/段哈希/footer 校验，`session_io.rs:1829`）。

---

## 2. 现状矩阵（main @ `3474e3c`）

> 图例：**接口** = `wb_api` 契约；**实现** = `wb_sim`/`wb_save`/`wb_app`/`wb_headless` 中生产代码；**状态** = 已合 / 待合（分支+commit）/ 缺（不存在）。行号为 `git show 3474e3c:<path>` 行号。

### 2.1 会话端口（V0-01 契约）与 SimSession

| 子项 | 接口 | 实现 on main | 状态 / 缺口 |
|---|---|---|---|
| `GameSession` trait | `wb_api/src/session.rs:326`（`config/tick/phase/step_one/submit/next_command_seq/view/view_source/state_hash/world_hash/chronicle/drain_session_events/save_source/set_speed/set_paused/request_step`） | **无 `impl GameSession for SimSession`**；仅 `wb_api/tests/contract_ports.rs:218` Mock、`:297` MockDriver | **待合**：`fix/simroot-p1-fix:crates/wb_sim/src/session/ports.rs:109-228` |
| `SessionDriver` trait | `wb_api/src/session.rs:402`（`new_session` / `restore_session`(默认 Unsupported) / `new_session_with_bundle`(默认 Unsupported)） | 无生产实现 | **待合**：`ports.rs:292-365` `SimSessionDriver`（`new_session` 忽略 content、`restore_session` 仅读段 16；**未实现 `new_session_with_bundle`**）→ T3 补齐 |
| `TickClock` | `wb_api/src/session.rs:489-630`（10 Hz×倍速、`MAX_CATCHUP=4`、`SPEED_LEVELS=[1,2,5,10]`） | `wb_app/src/session/tick_clock.rs`（自有一份 176 行，与 wb_api 版并存） | 已存在但**双份**：W7 统一为 `wb_api::session::TickClock`（或 `wb_app` 版薄包装委托） |
| `SessionConfig` | `wb_api/src/session.rs:105`（seed/size/style/mode/content_hash） | `SimSession` 无此字段（main `host.rs:331-362`）；simroot 新增 `session_config: SessionConfig` 字段（`host.rs` 构造与 `from_bootstrapped` 初始化，mode 恒 `Fireseed`） | 待合 simroot；T3 改由 `SessionConfig.mode` 驱动 `BootstrapMode` |
| `SessionEvent` | `wb_api/src/session.rs:185`（`WorldCreated/PowerUsed/PowerRefused/Chronicle/Notice`） | main `step()` 不产出任何 `SessionEvent`；simroot `tick.rs` 产出 `PowerUsed/PowerRefused`、`Chronicle`（新增事件时）、`Notice(AUTO_SAVE)`，`MAX_SESSION_EVENTS` 有界 | 待合 simroot；T4 加 `WorldCreated`（from_bootstrapped）与 `Notice` 码表 |
| `SimConfig`（wb_sim 内部） | — | `host.rs:75-110`（seed/size/style/persons/settlements/budget_units/ai_budget_units/think_period/enable_builtin_systems） | 已合；与 `SessionConfig` 的映射缺 `mode`/`content_hash`/`rule_hash` → 用 `session_config` 字段承载（T3） |
| `SimSession::from_bootstrapped` | — | `host.rs:539-645`（注入 `gen_output/life/ai/story/econ/fauna/wheel/scheduler/report/seed/tick`；不注册 fauna；`meta.content_hash` 取生成头；`rule_hash = derive_rule_hash()` 占位） | **已合但无调用方**（仅 `tests/bootstrap.rs`）；simroot 补初始化新字段与 `WeatherSystem`；T3 补 bundle 哈希与 FaunaSystem |
| `wb_app::session::GameSession`（自造） | 不实现任何 `wb_api` trait | `wb_app/src/session/mod.rs`（字段 `world: WorldData, life, econ, story, ai, scheduler, budget, tick, centers, …`；`from_gen`/`new_unpopulated`/`spawn_population`/`sync_entities`/`step_tick`/`movement_step`/`save_bytes`/`restore_from_bytes`/`finish_restore`） | **待替换/委托**（W7） |

### 2.2 SimSession 的 8 阶段 tick、系统列表、哈希、视图

| 子项 | 现状（main） | 缺口 |
|---|---|---|
| 8 阶段调度 | `tick.rs:38 step()` → `Scheduler::run_tick` → `SessionExecutor`（`tick.rs:193-312`）：Phase 1 `run_command_phase`（`tick.rs:218`：`PowerHost` 暂存神力 → `CommandQueue::drain_into` 全量 → `apply_world_command` 占位只写 `moist`（`tick.rs:316`））；其它阶段 `run_phase_systems`（`tick.rs:264`） | simroot 改 `drain_due_into`（`commit_tick <= now`）+ 时间轮 `wheel_due`/`auto_save_due` + `terrain_snap` 写时复制；T6 把 `apply_world_command` 换成 `PowerRuntime::step_command_phase` |
| 内置系统（`systems.rs`） | `EconSystem`(Cycle,10,`:145`)、`LifeSystem`(Cycle,20,`:215`)、`PoliSystem`(Cycle,30,`:306`)、`AiSystem`(Planning,10,`:377`, 预算取 `ai_budget_units`)、`StorySystem`(Event,10,`:441`)；`SimSystem` trait `:69-141`（`name/phase/order/step/state_hash/encode_state/decode_state/snapshot_*/population/settlement_count/realm_count/event_count`） | **缺** `WeatherSystem`(Environment,10)（simroot 提供，`systems.rs` 末尾）；**缺** `FaunaSystem` 注册（main `fauna/system.rs` 已有 `SimSystem` impl：Cycle, order 40, name `"fauna"`，但无 `as_any/encode_state`，`from_bootstrapped` 未注册）；**缺** `PowerSystem`；`SimSystem` trait 缺 `as_any/as_any_mut/as_chronicle`（simroot 加） |
| `state_hash` / `world_hash` | `host.rs:962-992` cadence（`STATE_HASH_PERIOD=50`、`WORLD_HASH_PERIOD=400`）；`compute_state_hash`（`:1001-1057`）：`blake3("WB-SIM-WORLD-v1" ‖ seed ‖ tick ‖ epoch ‖ revision ‖ world_id ‖ content_hash ‖ rule_hash ‖ terrain_digest ‖ 各系统 name+state_hash ‖ parts 8×32B)`；`PartsHash.weather` 未被任何系统填充（`"weather"` 分支仅 simroot 加） | **偏离 V0-01 契约**：`world_hash()` 应为 `WBH2`（`wb_world::hash::compose_world_hash(map, b"sim", &clock_ids, roster_bytes, facts_bytes)`），`roster_bytes/facts_bytes` 须与段 7/14 编码一致（T2 收口）；simroot 改了 cadence 刷新条件（仅倍数）/`state_hash()` 初值由 `rehash_now`；perf 分支的 `TerrainDigestCache` 需并集（T9） |
| `ViewSource` / `WorldView` | `view_source.rs:46 SimView`（`Arc<RwLock<WorldMap>>` + entities/settlements/chunks）；`:166 impl ViewSource for SimSession`（`snapshot/frame_delta/epoch`）；`WorldView`（`wb_api/view.rs:496-530`）含 `tile/entity/entity_ext/resolve_name/in_rect/in_radius/settlement_summary/visible_chunks` | simroot 改为 `terrain_snap: Arc<Vec<TerrainBase>>` 不可变快照（A-P1-7），`SimView::new` 签名变更；**`entity_ext`/`resolve_name` 未实现**（trait 默认 `None`）→ T5 用 `fauna::view::{fauna_ext_view, human_ext_view}` 填充；`visible_chunks` 返回全图块 |
| `PowerHandler` for SimSession | `host.rs:1267-1290`（只读 preview/resolve，返回空 `Resolution` 单元结构体）；`PowerHost::apply_power`（`host.rs:1296`）暂存 `PowerOp` | `wb_api::power.rs` 在 HEAD 仅 180 行（`PowerEffects`/`PowerPreview`/`Resolution` 皆空壳，`PowerHandler:169`）；powers 分支扩展为富类型 → T6 在合并后的 main 上把 `SimSession::preview/resolve` 委托 `PowerRuntime` |
| `SaveSectionProvider` / `SnapshotSource` | `host.rs:1318-1350`（段 16 = `save_bytes()` WSIM 载荷）；`SnapshotSource::encode_snapshot` 返回 `Err(Unsupported)` | 被 `SessionSaveSource` 取代（`wb_api/src/save.rs:31-33` 注明不要两套）；保留兼容薄封装 |

### 2.3 V0-05 bootstrap（已合）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `SessionBuilder`/`BootstrappedState` | `bootstrap.rs:1439-1487`（`SessionBuilder::new(cfg: BootstrapConfig, content: BootstrapContent)`、`build()`、`build_from_gen(GenOutput):1488`）；`BootstrappedState:1360`（`gen_output, life: LifeState, ai: AiState, story: StoryState, econ: EconState, fauna: InitialFauna, wheel: DefaultTimingWheel, scheduler: Scheduler, report: BootstrapReport, seed, tick`）；`BootstrapMode:118`、`BootstrapConfig:166`（seed/size/mode/site_range/household_range/initial_households/adults_per_household/min_site_spacing/wheel_horizon_tick/auto_save_period）、`BootstrapContent:399`（默认 8 物种表）、`InitialFauna:813`（`species_keys: Vec<String>, animals: Vec<AnimalSpawn>`）、`AnimalSpawn:795`（`id, species: u16, cell, biome, site`） | `SessionBuilder` 无任何生产调用方（realdriver/wb_app 均未用）→ T3；`BootstrapContent` 未从 `ContentBundle` 构造（内容 `creatures/*.ron` 41 物种，V0-05 仅内置 8 物种：deer/wolf/rabbit/sheep/fish/bird/boar（+dragon? 见 `default_fauna_species`）；`BootstrapContent::from_bundle` 可按 `bundle.species` 建 `FaunaSpecies` 或 V0 保持内置 8 物种并登记欠账） |

### 2.4 V0-06 fauna（main `3474e3c` 刚合）

| 子项 | 现状 | 缺口 |
|---|---|---|
| 模块 | `crates/wb_sim/src/fauna/{mod,species,habitat,state,events,view,system,v005}.rs`；`lib.rs:54 pub mod fauna`；`tests/behaviors.rs`（1715 行，≥18 测） | 已合 |
| 状态与行为 | `FaunaState`（7 态机 Wander/Forage/Flee/Hunt/Rest/Breed/Die；`step(tick, &mut dyn FaunaHabitat)`；`spawn/spawn_checked/despawn/neighbors/nearest/state_hash/drain_events/iter/get/get_mut/len`）；`FaunaSpeciesTable::builtin()`（8 物种 content id）；`WorldMapHabitat`（真实 `WorldMap` 适配）；`WorldPassGrid`（`wb_path::PassGrid`） | 无 `encode_state`/`decode_state`（`FaunaSystem::encode_state` 走默认空）→ 存档段 16 子区需新增 `FaunaState` 二进制编解码（T5） |
| `FaunaSystem` | `fauna/system.rs`：`new(seed,width,height,species,cfg)` / `with_builtin` / `state()/state_mut()/last_events()/total_events()`；`SimSystem`: `name()="fauna"`, `phase()=Cycle`, `order()=40`, `step()` 调 `FaunaState::step` + `drain_events()`；`snapshot_entities()` → `EntityView{kind:Agent, id:FaunaId::to_perm_id() (FAUNA_PERM_BASE 0x8000_0000_0000_0000), pos, hp_q, flags}`；`state_hash()`；`population()`；`event_count()` | 未加 `as_any/as_any_mut`；未注册进 `SimSession`；`last_events` 未被写 `EventLog`；`from_bootstrapped` 只把 `InitialFauna` 存进 `bootstrap_fauna: Option<InitialFauna>`（`host.rs:377-379`）未用 `v005::fauna_system_from_initial_fauna`（`fauna/v005.rs:174`，签名 `(seed:u64,width:u16,height:u16,&InitialFauna,FaunaConfig)->(FaunaSystem,Vec<Result<FaunaId,FaunaError>>)`） |
| 视图 | `fauna/view.rs:101 fauna_ext_view(entry,&def)->EntityExtView`、`:139 human_ext_view(&Person, Tick)->EntityExtView`、`dir8_to_facing4`、`action_to_anim`、`ACTION_*`/`ANIM_*`/`REASON_*` 常量 | `SimView::entity_ext`/`resolve_name` 未接（T5） |
| 事件桥 | `fauna/events.rs:264 append_fauna_events(log: &mut EventLog, events: &[FaunaEvent]) -> Result<usize, StoryError>`（Spawned 跳过；Born/Died/Predation/Ate/Migrated → `HistoryEvent`） | 未在 tick 中调用（T4/T5） |

### 2.5 V0-07 神力（待合）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `wb_api::power`（main HEAD） | 180 行：`Aim:15`、`PowerOp:33`、`RefuseReason:54`（12 变体）、`PowerEffects:93`（unit）、`Receipt:97`、`PowerPreview:128`（仅 tick/revision）、`Resolution:140`（unit）、`PowerHandler:169`（只读 preview/resolve） | powers 分支（`e546005`）扩展到 ~836 行：`PARAM_USE_DEFAULT`、`PowerShape`、`TerrainOp`/`EntityOp`/`WeatherOp`/`HazardOp`/`SpawnKind`/`ModifierKind`、`PowerPreview{bbox,hit_circle,affected_est,legal,refuse,stale,tick,revision}`、`Resolution{center,radius,shape,cells,…}`、`PowerEffects` 默认；`RefuseReason` 可能追加变体 → **合并时必须保 V0-01 只读 `PowerHandler` + `PowerHost::apply_power` 写路径** |
| `wb_api::command`（main HEAD） | 448 行；`CommandKind:43` 仅 `Power(PowerOp)` | 分支扩到 ~1354 行：`CommandKind::{Power, Undo(u32), Pause, Step(u32), Speed(u8), …}` 15 变体 + `wb_api/src/codec.rs(181)`；`wb_sim/src/session/save.rs` 的 `put_command/get_command` 只认 tag 0，**必须同步扩展编码**（否则含非 Power 命令的存档拒载） |
| `wb_sim::powers` | **main 不存在** | 分支 `feat/i6-powers-handlers`：`PowerRegistry`（`registry.rs:1522`，52 `POWER_DEFS`，`builtin()`/`from_wb_data_defs(&[wb_data::PowerDef]) -> (Self, usize)`）、12 handler（raise/lower/rain/lightning_storm/fire/quake/meteor/spawn_person/heal/bless/curse/cancel_hazard）、`PowerState`（`state.rs:44`：cooldowns/charges/favor，`cooldown_until/favor_of/set_favor/state_fingerprint`）、`SimControl`（`state.rs:165`）、`PowerRuntime`（`runtime.rs:335`） |
| `PowerRuntime` 所有权 | — | **自带 `map: WorldMap` + `edit: EditState`**（`runtime.rs:337-338`），`new(width,height,seed)` 自建空世界；`apply_command(&mut self, cmd) -> Receipt`、`step_command_phase(&mut self, queue: &mut CommandQueue, tick) -> Vec<Receipt>`、`apply_op(op, tick, seq)`、`preview_readonly/preview_op`、`advance_tick(tick)`、`state_fingerprint() -> u64`、`enable_story()`（自带 `Option<StoryState>`） | 必须解耦：去掉内嵌 `map/edit/story`，改为每次操作接收 `&mut WorldMap`/`&mut EditState`（或 `PowerService` 借 `SimSession` 字段）→ T6；否则会与 `SimSession` 世界分叉（神力生效但地形/实体不进 `SimSession` 的 `world_hash`/视图） |
| `SimSession::PowerHandler` | main `host.rs:1267` 只读占位 | T6：`SimSession::preview/resolve` 借 `&self.world` 构造 `PowerView` 委托 `PowerRuntime::resolve_op/preview_readonly` |

### 2.6 wx / 生态（V0-00 相关）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `wb_sim::wx` | `wx/{mod,weather,hazard,params,schedule,tests,bench}.rs`：`Weather`（`weather.rs:524`）、`WeatherCell`（`weather.rs:167` 等）、`HazardTable`、`step_weather`、`step_hazards`、`hash_weather`、`hash_hazards`；`lib.rs` 根重导出 `Weather/Hazard/WeatherKind/HazardKind/WeatherState/...` | 未接入 `SimSession`（simroot 的 `WeatherSystem(Phase::Environment, order 10)` 包装）→ 合 simroot（W5） |
| `wb_world::ecol` | 仅在 `feat/i6-eco`（未合） | V0 不接；`Fauna` 的植被/放牧为简化 habitat |
| 系统清单（from_bootstrapped 后） | 应有：`weather`(Env,10), `ai`(Plan,10), `econ`(Cycle,10), `life`(Cycle,20), `poli`(Cycle,30), `fauna`(Cycle,40), `story`(Event,10)（+ T6 的 `powers`(Command,?)） | 当前 main 无 weather/fauna；`from_bootstrapped` 无 fauna 注册 |

### 2.7 V0-04 内容包与本地化（已合）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `wb_api::content` | `ContentSource` trait（`:191 read/pack_id`）、`ContentFiles/ContentFile`、`ContentBundle:337`（`pack_id, schema_version, source_hash, data_hash, rule_hash, rule_count, powers: Vec<PowerDefView>, species: Vec<SpeciesView>, biomes: Vec<BiomeView>, chronicle_templates: Vec<ChronicleTemplateView>, diagnostics`）、`ContentError`、`LocaleKey`、`ContentBundle::to_session_config` | — |
| `wb_sim::content` | `build_bundle/build_bundle_from_dir/build_bundle_from_source`（`bundle.rs`）、`ContentTables{PowerRegistry,SpeciesTable,BiomeTable}`（`tables.rs`）、re-export `DirContentSource/EmbeddedContentSource/MockContentSource/source_set_from_files/parse_chronicle_templates` | **无调用方**（grep `build_bundle` 在 wb_app/wb_headless 为 0）；`SimSessionDriver::new_session` 里 `let _ = content.pack_id()`；`SimMeta.content_hash` 取生成头而非 `bundle.data_hash`，`rule_hash = derive_rule_hash()` 占位而非 `bundle.rule_hash` → T3 |
| 本地化 `wb_data::loc` | `LocTable:72`、`LocBundle:325`（`get(key, locale)`/`t`/`display_name`）、`parse_loc_file:251`、`load_lang_dir:524`、`validate_tables:442`；`Loaded.loc: LocBundle`（`load.rs:1613`）；`content/lang/{zh_cn,en}.ron` 已合 main | `wb_sim::content` 不导出 loc；`ContentBundle` 不带 loc；`wb_app` 未消费（`ui/i18n.rs` main 是 159 行静态英文 `t(key)->&'static str`）→ W8：`wb_sim::content::load_bundle_with_loc` + `wb_app` `I18n` 层 |

### 2.8 V0-17 编年史（已合）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `SimChronicle` | `wb_sim/src/chronicle.rs:284`：`new/with_config/config/register_name/register_power_name/templates/apply_content_templates:391/load_ron_templates/ingest:413/ingest_story:471/ingest_chronicle/ingest_story_cards/filtered/search/render_event_text`；`:847 impl ChronicleView for SimChronicle`；`:920 tick_chronicle(state, &mut chronicle)`；`:925 chronicle_from_story(state)`；`session/mod.rs:64` 重导出 | **main 的 `SimSession` 不持有 `SimChronicle`**（只在测试 `tests/chronicle_feed.rs` 用）；simroot 在 `host.rs` 持 `chronicle: SimChronicle`、`tick.rs` 每 tick `ingest_story`（`tick.rs:200-205`）、`GameSession::chronicle()` 返回 `&self.chronicle`、`restore_from_bytes` 后 `chronicle_from_story`（`host.rs:1255`） |
| 事件生产者 | `chronicle/recorder.rs`：`ChronicleRecorder:842`（`push/record/record_life_event:906/record_life_events/record_power_used:931/record_power_refused:947/record_weather_change:962/record_hazard_started:977/record_hazard_ended:992/record_world_created:1007/record_settlement_*`）；`history_event_from_*` 纯函数；`templates.rs`（`DEFAULT_TEMPLATES`、`parse_ron_templates`、`TemplateTable`） | **会话内无生产者**：`LifeSystem::step` 只调 `tick_life`（`systems.rs:278`），不把 `LifeState.events` 写入 `StoryState.log`；`StorySystem::step` 只调 `tick_story`（`:482`，周期环境事件）；天气/灾害/神力/创世均未入账 → T4 在 `SimSession::step`（或 `tick.rs` 末尾/系统内）加 `ChronicleBridge`（`ChronicleRecorder` + 游标），把 life/fauna/power/weather/hazard/world_created 写入 `story.log` |
| 模板/内容 | `ContentBundle.chronicle_templates`（`ChronicleTemplateView`）；`parse_chronicle_templates` | 未调用 `apply_content_templates`（T3/T4） |

### 2.9 V0-03 存档与 world_hash

| 子项 | 现状 | 缺口 |
|---|---|---|
| 编解码器 | `wb_save::session_io::WbsvCodec:1683`（零状态 `Copy`）；`impl SaveCodec:1912`（`encode/decode/peek`）→ `encode_detailed:1707` / `decode_detailed:1829` / `peek_detailed:1890` / `summarize:1896`；`SectionCollector:1633` | 无缺口；可被 `SimSession` 直接消费（simroot `session_codec_roundtrip` 证明 `WbsvCodec::encode(&sim)` 不再报缺段 18） |
| 段格式类型 | `session_io.rs`：常量 `:106-147`（`ROSTER_MAGIC b"WBR2"`、`KIN_MAGIC b"WBK2"`、`JOBS_MAGIC b"WBJ2"`、`ECO_MAGIC b"WBE2"`、`WEATHER_MAGIC b"WBW2"`、`SECTION_FORMAT_VERSION=1`、`PERSON_RECORD_BYTES=107`、`HOUSEHOLD_FIXED_BYTES=61`、`KIN_EDGE_BYTES=20`、`JOB_RECORD_BYTES=40`、`COOLDOWN_RECORD_BYTES=18`、`SETTLEMENT_RECORD_BYTES=36`、`WEATHER_CELL_BYTES=16`、`HAZARD_RECORD_BYTES=29`、`SCHEDULED_OP_BYTES=25`）；`GenMeta:167`、`PersonRecord:330`、`HouseholdRecord:475`、`LifeSection:500`、`KinEdge:697`、`JobRecord:806`、`Cooldown:832`、`JobsSection:843`、`SettlementEco:983`、`EcoSection:1002`、`WeatherCell:1102`、`HazardRecord:1117`、`ScheduledOpRecord:1136`、`WeatherSection:1149`、`WorldSection:1365`；`EventRecord`（`wb_save/src/entities.rs:115`，44 B）与 `encode_facts/decode_facts:2045/2050` | **这些类型在 `wb_save` 内，而 `wb_sim` 不能依赖 `wb_save`** → T1 下沉到 `wb_api::save::seg`（`wb_save::session_io` `pub use` 保持路径兼容） |
| 地形段 | `terrain_plane_from_grid:1410`、`encode_section18_from_plane:1460`（18A RLE + 18B/18C 原样 + 18D `encode_18d_ext(gen_version, gen_t, GenMeta{style,..})`）、`grid_from_terrain_plane:1488`；`terrain.rs`：`encode_18a:379`、`encode_18b:491`、`encode_18d_ext:651`、`decode_terrain_section:727` | 回退路径会**丢 18B 暖层与 `GenMeta.{gen_content_hash,world_hash,created_tick,modified_tick}`**；T2 让 `SimSession::write_sections` 自己写完整段 18（或 T1 把 `terrain_plane_from_grid`/`encode_18b`/`encode_18d_ext` 下沉到 `wb_world`，`wb_save` 复用） |
| 会话夹具 `SessionState` | `session_io/state.rs:52`（`new(seed,size,persons)/advance/step_once/world_hash/encode_parts/from_loaded`）；`:649 impl SessionSaveSource`；`:667 write_sections` 写 5/6/7/8/11/14/16/18 | 仅夹具，非 `SimSession` → T2 以它为蓝本 |
| `SaveStore` | `session_io/store.rs:103 trait SaveStore`（`save/load/delete/exists/list/info`）、`MemorySaveStore:179`、`FsSaveStore:249`（`validate_slot` 槽位名校验）；辅助 `save_session:395`/`load_session:407`/`verify_session_bytes:417` | 无缺口；`wb_app` 存档面板与 `wb_headless` Save/Load 应改用它（槽位 `slot1`/`autosave`/`quicksave`），而非 main 的 `save_to(path)`/`sim_save` |
| `wb_headless::sim_save` | `crates/wb_headless/src/sim_save.rs`（`save_session_bytes/load_session_bytes/save_session_file/load_session_file/inspect_session_bytes/verify_session_bytes`；内部 `SaveBuilder`+段 16 WSIM+`SimSession::restore_from_bytes`） | 过渡实现：T2/T7 改为 `WbsvCodec`+`SaveStore`；保留 `sim_save` 模块签名做薄包装（避免 `tests/sim_driver.rs` 大改）或标注 deprecated |
| `world_hash` | `wb_world::hash::world.rs:269 compose_world_hash(map, domain, &WorldHashClockIds, roster_bytes, facts_bytes) -> [u8;32]`（`WBH2 ‖ domain ‖ clock_ids(152B) ‖ "L" ‖ world_layer_hash ‖ "R" ‖ roster ‖ "F" ‖ facts`）；`wb_save/src/world_hash.rs` 亦委托（`world_hash:380`） | main `SimSession::compute_state_hash` 用私有域 `WB-SIM-WORLD-v1`；`wb_api/session.rs:377` 契约要求 `world_hash()` 返回 `WBH2` 字节流且 `state_hash().world_hash == world_hash()` 于检查点。T2 改为调用 `compose_world_hash`（`clock_ids`：tick, epoch, seq=`next_auto_seq`（与段 5 第三 u64 一致）, world_seed, world_id, highwater；`roster_bytes = u32_le(person_count) ‖ PersonRecord::encode()*`（`LifeSection.persons` 排序后）；`facts_bytes = u32_le(fact_count) ‖ EventRecord::encode()*`） |

### 2.10 V0-08 wb_headless realdriver / real_scenario

| 子项 | 现状 | 缺口 |
|---|---|---|
| `RealDriver` | `real_driver.rs:23-467`：`sim: Option<SimSession>`、`init(config)/step(tick,cmds)/state_hash()/metrics()` 实现 `wb_api::sim::SimDriver`（旧 trait，`wb_headless/src/driver.rs` 重导出 `wb_api::sim::*`）；`map_power_command` 映射 `Power/Boost/Bless/Heal/Spawn/Disaster/Meteor/Cull` → `PowerOp`；每 tick `SimSession::step_one()`；`state_hash()` = `snapshot_state_hash().world_hash` 前 8B（每 tick 全量哈希） | 不实现也不持有 `Box<dyn GameSession>`；`Spawn` 映射错（v0-08 修）；无 `Save/Load`、无 `Keyframe`、无 `Bootstrap`；T7 改持 `Box<dyn GameSession>` + `SimSessionDriver`/`WbsvCodec` |
| `scenario_runner` | `driver_capabilities(_driver) -> &[]`（`:577`）；`CheckObservation`（含 `save_load_equal: Option<bool>` 等，v0-16 升级已加）；`evaluate_check` | 全 `requires` 断言 pending；T7 声明 `REAL_CAPABILITIES` |
| CLI | `cli.rs`：`CliCommand::{Help,Version,List,Scenario,Bench,GenProgress,Longrun}`；`ScenarioArgs.driver:78` 接受 `toy|sim|real`；`longrun`（别名 `soak`）；无 `validate-content` 子命令（V0-08 提到，可选） | `--driver sim/real` 目前仍走旧 `runner::execute_scenario`（无 real_scenario 分派）；内置场景 `v0_slice`/`first-minute` 未 `include_str!`（main `wb_scenario_check` 需文件路径？）→ T7 按 v0-08 分支移植 |
| `v0_slice.ron` / `first-minute.ron` | 已合 main：`crates/wb_headless/scenarios/v0_slice.ron`（19 断言、命令：Bootstrap@0（mode embers, sites 3, households 4, adults 2）、Spawn@0 person×6@[512,512]、SetSpeed@0、Power fire@24 [520,520] r6、rain@40 [530,510] r12、lightning@56 [540,530]、spawn_person@72 [512,512] count4、bless@88 [512,512] r6、heal@104 [520,520] r6、越界 lightning@112 [5000,5000]、Save@120 `save/v0_slice_120.wbs`、Load@121；240 tick）；`first-minute.ron`（13 断言，512²，Bootstrap@0 embers 2 sites 3 hh、Spawn×4、fire@20、rain@40、Save@60、Load@61，120 tick） | 场景文件已就绪，无需改（`save/...` 相对 `--out` 目录） |

### 2.11 wb_app（first-screen 已合；三条支线待合）

| 子项 | 现状（main） | 缺口 |
|---|---|---|
| 依赖 | `wb_app/Cargo.toml`：`wb_api`、`wb_sim`、`wb_save`（+`wb_render`/`wb_world`/`wb_data` 等见 D44） | 已在 D44 白名单内 |
| 会话 | `session/mod.rs`：`WorldData`（`map: WorldMap, width, height, seed, size, style, stats, content_hash, gen_ms, step_ms, entities: Vec<EntityView>, thumbnail`；实现 `WorldView`）、`LoadJob`（17 步分帧生成/读档重演）、`GameSession`（`:429` 起：`life/econ/story/ai/scheduler/budget/tick/start_tick/centers/ai_decisions/ticks_stepped/...`；`from_gen` 调 `spawn_population`（`VILLAGERS_PER_SITE=12`×≤4 中心，不查水量/生境）+ `sync_entities`；`step_tick`：`tick_life → movement_step（应用层占位胶水） → step_economy → tick_story → planning_phase_step`；`save_bytes` 用 `SaveBuilder`（18A+段 7 `TestEntity`+`meta_json=AppSaveMeta`+`highwater[0]=max id`）；`restore_from_bytes`/`finish_restore` 重演校验 `content_hash`+实体表+`state_hash`）；`session/bridge.rs`（`SessionPort`/`SessionBridge`/`MockSession`，未接入 AppRuntime）；`session/tick_clock.rs`（`TickClock` 自有一份） | W7：改为真 `SimSession`（见 §3 W7） |
| `AppRuntime` | `app_shell.rs:47+`：`state: AppState`、`session: Option<GameSession>`、`loading: Option<LoadJob>`、`camera: PixelCamera`、`clock: TickClock`、`realtime: bool`、`save_path`、`audio: NullAudioBackend`、`scene_stats`；`handle_intents`（GenerateWorld/LoadWorld/Quit/CameraZoom/SetSpeed/StepOnce/…）；`tick_loading`；`step_ticks(n)`；`advance_realtime(dt)`；`build_world_scene()` → `scene::build_world_scene(camera, &sess.world, atlas, sess.tick)`；`ui_state()` → `WorldHudVm`；`snapshot_metrics()`（读 `sess.*` 字段） | 消费 `sess.world: WorldData` 的直接访问点 38 处（`app_shell.rs`）、10 处（`main.rs`）、4 处（`headless.rs`/`metrics.rs`）；T8 需改 `build_world_scene` 入参为 `&dyn WorldView`（或 `AppSession` 缓存 `WorldData`） |
| UI / 输入 / 截图 | `screens/mod.rs`（主菜单/新世界/加载/世界 HUD 骨架）；`ui/{mod,theme,i18n,font}.rs`；`input/mod.rs`（160 行）；`state.rs`（`AppState`/`UiAction`/`Intent`/`SessionControl`）；`tour.rs`（10 张 first-screen 截图）；`headless.rs`（CPU 离屏 `capture_cpu`/`run_sync_step`）；`main.rs`（Bevy 窗口 + 精灵更新）；`metrics.rs` | W7：接 `UiAction::PowerSelect/ToolGroup/...`（来自 v0-12）、`--screenshot-script`（v0-14）、真实资产（v0-10b）、`--soak`（无） |
| AppConfig（main） | `lib.rs:96-129`：width/height/frames/screenshot/zoom/seed/smoke/help/screen/shot_dir/size/style/ticks/metrics/headless/save_path | **无** `--auto-start`、`--screenshot-script`、`--script-log`、`--soak`、`--shot-set`、`--content-dir`、`--lang` → T8/T9 增加 |
| `ui/i18n.rs`（main） | 159 行静态 `t(key)->&'static str`，`LANG="en"`，`ALL_KEYS` | W8：`LocBundle` 驱动；v0-12 支线将其扩为 `Lang{En,Zh}` 202 键 |

### 2.12 验收脚手架（V0-16 / V0-18）

| 子项 | 现状 | 缺口 |
|---|---|---|
| `scripts/verify_v0.mjs` | 已合 main（3239 行）：阶段 A 门禁、B headless（`wb_headless scenario v0_slice --driver sim --seed 3271 --size 1024 --ticks 240 --out out/v0 --json` + `first-minute`）、C 确定性、D DA-06、E 截图基线（`EXPECTED_BASELINES` 10 张在 `tests/screenshots/v0/`，当前该目录只有 `README.md`）、F soak（检测 `wb_app --soak` 或 `wb_headless longrun`，`LIMITS.soak_seconds_default=600`）、G 性能（`step_p95_ms_1024: 4.0`、`p99: 8.0`、`peak_rss_mib: 512`、`save_bytes_max: 8 MiB`、`fps_p95: 60`） | 阶段 E 基线缺 10 张；`wb_app --soak` 未实现（当前只能走 `wb_headless longrun`）；B 依赖 T7 的 wire 与 REAL_CAPABILITIES |
| `wb_headless longrun` | 已合 main（`longrun.rs` + `cli.rs`）：`--driver auto|toy|real|sim`、`--size`、`--ticks`、`--out`、`--persons`、`gate_eligible`、`longrun_report.json` | 已合；其 driver 仍走旧 `RealDriver`（T7 后自动升级到 `Box<dyn GameSession>`） |
| `scripts/soak.mjs` | 已合 main | 校准其参数与 `wb_app --soak` 对齐（T9） |
| 截图基线 | `tests/screenshots/` 有 first-screen `01..10_*.png`；`tests/screenshots/v0/` 仅 `README.md` | T8 生成 v0 基线（依赖 Bevy 或 `--headless` 离屏） |

### 2.13 缺口清单（G-01…G-20）

| ID | 缺口 | 归属任务 |
|---|---|---|
| G-01 | main 无 `impl GameSession for SimSession` / `SessionDriver` / `SessionSaveSource` / `ChronicleView` | 合 simroot + T2/T3 |
| G-02 | `SimSession::world_hash` 仍是私有域，不是 `WBH2` / `compose_world_hash` | T2 |
| G-03 | `SessionSaveSource::write_sections` 只写段 16（WSIM）；缺段 5/6/7/8/11/14/16(16B/16C)/18(18A+18B+18D)；`restore_session` 只读段 16 | T2 |
| G-04 | 段记录类型只在 `wb_save`（`wb_sim` 不可依赖） | T1 |
| G-05 | `SimSessionDriver::new_session` 忽略 `ContentSource`；无 `new_session_with_bundle`；`content_hash/rule_hash` 不取 `ContentBundle` | T3 |
| G-06 | `from_bootstrapped` 不注册 `FaunaSystem`；`InitialFauna` 只存 `bootstrap_fauna`；mode 恒 `Fireseed` | T3/T5 |
| G-07 | 无任何 `SessionBuilder` 生产调用方（realdriver/wb_app 都没走火种开局） | T3/T7/T8 |
| G-08 | 会话内无编年史生产者（life/fauna/power/weather/hazard/world_created 均未写 `StoryState.log`）；`apply_content_templates` 未调用 | T4 |
| G-09 | `FaunaSystem` 无 `encode_state/decode_state`/`as_any`；无存档子区 | T5 |
| G-10 | `SimView::entity_ext`/`resolve_name` 未实现 | T5 |
| G-11 | `wb_sim::powers` 不在 main；`PowerRuntime` 自带 `WorldMap/EditState/StoryState`；`apply_world_command` 占位只写 `moist`；`SimSession::PowerHandler` 返回空 `Resolution` | 合 powers + T6 |
| G-12 | `wb_api::command` 扩展后 `wb_sim::session::save::put_command/get_command` 仅认 tag 0（需同步） | T6 |
| G-13 | `PowerState`（冷却/充能/信仰）与 undo ledger 无存档映射 | T2/T6 |
| G-14 | `RealDriver` 非 `GameSession`；无 Bootstrap/Spawn/Save/Load/Keyframe；`driver_capabilities` 为空；CLI `--driver sim/real` 无 real_scenario 分派 | T7 |
| G-15 | `wb_app` 自造会话（`step_tick`/`movement_step`/`SaveBuilder`+重演）未委托 `SimSession`；`SessionBridge` 未用；`TickClock` 双份 | T8 |
| G-16 | `wb_app` 三条 UI 支线未合且冲突（v0-12/v0-10b/v0-14）；v0-14 混入非 app 旧基线改动 | T8 |
| G-17 | `wb_app` 不加载 `ContentBundle`/`LocBundle`；`i18n` 未接 `Loaded.loc` | T3/T8 |
| G-18 | `wb_app` 无 `--soak`、`--screenshot-script`、`--auto-start`（verify_v0 F/B 期望）；`tests/screenshots/v0/` 基线 10 张缺 | T8/T9 |
| G-19 | `TerrainDigestCache`（perf 分支）未合；`RealDriver::state_hash()` 每 tick 全量哈希（1024² ≈110 ms/次）；cadence 刷新与 restore 后缓存重置 | T9 |
| G-20 | `wb_sim` 测试/金值：合 simroot 后 `state_hash` 变化（新增 weather 入系统循环）、`system_count` 断言 7 个；`wb_headless/tests/sim_driver.rs` 用旧 `save_session_bytes`（需保持兼容或改写） | T2/T9 |

---

## 3. 接线清单（逐项精确改动 W1…W9）

> 所有改动以“在当前 main（先合 simroot + powers + perf）之上”为前提。每个 W 项给出：文件、类型/函数签名、调用点、验收测试。

### W1 `SimSession::from_bootstrapped`（V0-05）如何被 `SessionDriver` / `RealDriver` / `wb_app` 调用

**现状**：`SimSession::from_bootstrapped(state: BootstrappedState, config: SimConfig) -> Result<Self, SimError>`（`host.rs:539`），无调用方；`SessionBuilder::build_from_gen(GenOutput)`（`bootstrap.rs:1488`）在生产中无调用方；`SimSessionDriver::new_session`（simroot `ports.rs:314`）调 `SimSession::new` 而不是 bootstrap。

**目标签名（wb_sim，新增于 `session/ports.rs` 或 `host.rs`）**：

```rust
// wb_sim/src/session/host.rs（或 bootstrap.rs 扩展）
impl BootstrapConfig {
    /// 由 wb_api::SessionConfig 构造（seed/size + mode 映射 + 默认 site/household 范围）。
    pub fn from_session_config(cfg: &SessionConfig) -> Self;
}
impl BootstrapContent {
    /// 由 ContentBundle 的 SpeciesView 构造（V0 可先返回 builtin 8 物种并记 diag；若 bundle 可映射则用 bundle）。
    pub fn from_bundle(bundle: &wb_api::content::ContentBundle) -> Self;
}
impl SimSession {
    /// 以 ContentBundle 驱动的火种/空白/压力开局（唯一推荐的新会话构造路径）。
    pub fn new_from_bundle(cfg: &SessionConfig, bundle: &ContentBundle) -> Result<Self, SessionError>;
}
```

**实现要点**：
1. 校验：`cfg.size` 32 倍数且 `64..=2048`（`SessionError::InvalidConfig`）；`cfg.style` 经 `Style::from_u8`；`cfg.content_hash` 若非零且 `!= bundle.data_hash` 返回 `SessionError::Content(ContentError::Unavailable("content_hash mismatch"))`（或 `InvalidConfig`）。
2. `let boot_cfg = BootstrapConfig::from_session_config(cfg);`（`StartMode::Fireseed → BootstrapMode::Fireseed/Embers`；`StartMode::Blank → BootstrapMode::Blank`；`StartMode::Pressure → BootstrapMode::Pressure`；注意 `BootstrapMode` 变体名与默认值需按 `bootstrap.rs:118-165` 核对，`v0_slice.ron` 写 `mode: "embers"` 即 `BootstrapMode::Fireseed` 别名）；`let boot_content = BootstrapContent::from_bundle(bundle);`
3. `let state = SessionBuilder::new(boot_cfg, boot_content).build().map_err(map_bootstrap_error)?;`（内部 `wb_world::gen::generate(GenParams)` + 火种站点/户/成人 `Roster::spawn` + `InitialFauna` + 时间轮 `WHEEL_KIND_AUTO_SAVE` 预约 + `BootstrapReport`）。
4. `let sim_cfg = SimConfig { seed: cfg.seed, size: cfg.size, style, persons: state.named_population() … , ..SimConfig::default() };`（`SimConfig.persons` 应取 `state.named_population()`；`settlements` 保持默认或取 `state.report`；`enable_builtin_systems: true`、`budget_units: 512`、`ai_budget_units: AI_WORK_UNITS_PER_TICK`）。
5. `let mut sim = SimSession::from_bootstrapped(state, sim_cfg).map_err(map_sim_error)?;`
6. 覆写元数据与配置：
   - `sim.meta.content_hash = bundle.data_hash; sim.meta.rule_hash = bundle.rule_hash;`（`bundle.data_hash = ContentHashes.data_hash`；`SessionState::meta()` 也取这两个值）
   - `sim.session_config = cfg.clone()`（`content_hash` 用 `bundle.data_hash`）
   - `sim.chronicle.apply_content_templates(&bundle.chronicle_templates)`（`chronicle.rs:391` 返回 `usize`）
   - `sim.session_events = vec![SessionEvent::WorldCreated { seed: cfg.seed, size: cfg.size, mode: cfg.mode, tick: sim.tick_value() }]`
7. `SimSessionDriver` 侧（`ports.rs`）：
   - `fn new_session(&self, cfg, content: Arc<dyn ContentSource>) -> Result<Box<dyn GameSession>, SessionError>`：`let files = content.read().map_err(SessionError::Content)?; let bundle = build_bundle(&files, content.pack_id()).map_err(|e| SessionError::Content(e.into()))?;` → `new_session_with_bundle(cfg, Arc::new(bundle))`。**注意**：`ContentSource::read` 对 `MockContent` 返回 `Err(Unavailable)`（`session_codec_roundtrip.rs` 的 MockContent 用于 encode/restore 测试），因此 `new_session` 需要允许 fallback：对 `SessionDriver::new_session` 保留旧的 `SimSession::new` 行为仅在 `Error::Unavailable` 时（或调用方改走 `new_session_with_bundle`）；推荐：`SessionError::Content` 原样返回，测试改用 `MockContentSource`（`wb_sim::content::MockContentSource::new()` 有内置最少内容？核对 `wb_sim::content::MockContentSource` 实现后决定）。
   - `fn new_session_with_bundle(&self, cfg: SessionConfig, bundle: Arc<ContentBundle>) -> Result<Box<dyn GameSession>, SessionError>`：调用 `SimSession::new_from_bundle(&cfg, &bundle)`。
   - `fn restore_session(&self, loaded: LoadedSession, content: Arc<dyn ContentSource>) -> Result<Box<dyn GameSession>, SessionError>`：见 W2（改为 `SimSession::restore_from_loaded(&loaded, &bundle)`；`loaded.meta.content_hash/rule_hash` 与 `bundle` 不一致时返回 `SessionError::Save(SaveError("E-SAVE-META-MISMATCH"))`）。
8. **调用方**：
   - `wb_headless::RealDriver`（T7）：`delta`/`Bootstrap` 命令 → `SessionDriver::new_session_with_bundle(SessionConfig::new(seed,size,style,StartMode::Fireseed).with_content_hash(bundle.data_hash), bundle)`；无 Bootstrap 命令的旧 scenario（`--driver sim` 默认）保持 `SimSession::new`（与现有 `tests/sim_driver.rs` 兼容），但应通过 `SimConfig` 透传 `content_hash/rule_hash`（把 `SimConfig` 加 `content_hash: Option<[u8;32]>` 或由 `SimSession::new` 之后覆写 `meta`）——**注意**：若 `--driver sim` 场景不 bootstrap，`population` 由 `LifeSystem::new` 的 fixture（64 人随机投放）产生；v0_slice 含 Bootstrap 命令故走火种。
   - `wb_app`（T8）：`Intent::GenerateWorld` → 生成（`LoadJob` 17 步分帧）→ `SessionBuilder::build_from_gen(out)` → `SimSession::from_bootstrapped`（用 `bundle` 的 `data_hash/rule_hash/templates`）——复用 `LoadJob` 进度条同时避免重复生成；`Intent::LoadWorld` → `WbsvCodec::decode` + `SessionDriver::restore_session`。
   - `wb_app` 首次启动：`AppRuntime::new` 时 `bundle = build_bundle_from_dir("content")`（或缺省 `EmbeddedContentSource`），失败时 `state.status = Some(...)` 并在菜单显示（不 panic）。

**验收**：`cargo test -p wb_sim --test session_driver`（新增，或用 `bootstrap.rs` 增测）：seed 3271 / 1024² / Watershed / `StartMode::Fireseed`：`site_count ∈ [2,4]`、`households ∈ [3,6]` 每处、`adults_per_household = 2`；`StartMode::Blank`：`population == 0`、无 household；`content_hash == bundle.data_hash`、`rule_hash == bundle.rule_hash`；同 seed 两次 `state_hash()` 相等；`sim.system_names()` 包含 `weather/econ/life/poli/ai/story(/fauna)`；全海配置 `Err` 路径（复用 `tests/bootstrap.rs`）。

---

### W2 `SimSession` 实现 `wb_api::save::SessionSaveSource`（V0-03 真实段）

#### 2.1 架构决策：段记录编码单源下沉 `wb_api::save::seg`（T1）

**问题**：`wb_save::session_io` 定义了段 5–18 的全部记录编解码（`PersonRecord`、`LifeSection`、`KinEdge`、`JobsSection`、`EcoSection`、`WeatherSection`、`WorldSection`、`GenMeta`、`EventRecord`），但 `wb_sim` 不能依赖 `wb_save`；simroot 分支的临时解（只写段 16 WSIM）不满足 V0-03 验收。

**方案（主选，T1）**：新建 `crates/wb_api/src/save/seg.rs`（`pub mod seg;` 于 `wb_api/src/save.rs`，或把 `save.rs` 改为 `save/mod.rs` + `save/seg.rs`）：
- 迁移以下纯类型与编解码（全部只用 `wb_core`/`wb_api` 类型，无需 `wb_world`）：
  `ROSTER_MAGIC/KIN_MAGIC/JOBS_MAGIC/ECO_MAGIC/WEATHER_MAGIC`、`SECTION_FORMAT_VERSION`、`PERSON_RECORD_BYTES=107`、`HOUSEHOLD_FIXED_BYTES=61`、`KIN_EDGE_BYTES=20`、`JOB_RECORD_BYTES=40`、`COOLDOWN_RECORD_BYTES=18`、`SETTLEMENT_RECORD_BYTES=36`、`WEATHER_CELL_BYTES=16`、`HAZARD_RECORD_BYTES=29`、`SCHEDULED_OP_BYTES=25`、`MAX_PERSONS/MAX_KIN_EDGES/MAX_JOBS/MAX_WORLD_RECORDS`、`GenMeta`、`PersonRecord`（含 `encode()->[u8;107]`/`decode`）、`HouseholdRecord`、`LifeSection`（`encode/decode`）、`KinEdge`+`encode_kin/decode_kin`、`JobRecord`、`Cooldown`、`JobsSection`、`SettlementEco`、`EcoSection`、`WeatherCell`、`HazardRecord`、`ScheduledOpRecord`、`WeatherSection`、`WorldSection`（TLV 16B/16C，**扩展 16F/16G/16H 未知子区安全**）、`EventRecord`（44 B）+ `encode_facts(facts, save_tick)`；新增纯函数 `roster_bytes(persons) -> Vec<u8>`（= `u32_le(count) ‖ PersonRecord::encode()*`）与 `facts_bytes(events) -> Vec<u8>`（= `u32_le(count) ‖ EventRecord::encode()*`）——**DA-06 的 canonical 字节流单源**。
- `wb_save/src/session_io.rs`：`pub use wb_api::save::seg::*;`（删除重复定义；`wb_save::entities::EventRecord` 也 re-export `wb_api::save::seg::EventRecord`）。`LoadError`/`InvalidKind`/`Writer`/`Reader` 适配：**保留 `wb_save::error`/`codec` 还是把 `LoadError` 也上移？** 简化：seg 的 `decode` 返回 `Result<T, wb_api::save::seg::SegError>`（携带原 `InvalidKind` 等价的枚举），`wb_save` 用 `From<SegError> for LoadError` 映射；或把 `LoadError/InvalidKind`（纯数据）一并上移到 `wb_api::save::seg` 并 `pub use` 回 `wb_save`。推荐后者（`wb_save::error::{LoadError, InvalidKind}` 变 re-export），避免双错误类型转换噪音。
- 备选（如 T1 时间超限）：在 `wb_sim/src/session/save_v0.rs` 镜像上述编码，并在 `wb_save/tests/seg_parity.rs` 写跨 crate 字节等价测试（`SessionState` 夹具与 `SimSession` 对同构状态产出相同段字节）。**不推荐**长期维护两份。
- 地形编码：`SessionSaveSource` 的段 18 可继续走 `terrain()` 回退（codec 产 18A RLE+18D `gen_version/gen_t/style`），但会丢 18B 暖层与 `GenMeta.world_hash`；V0 无生态/暖层写入，**可先接受回退**并登记欠账（G：18B/GenMeta 在 V1 由 `wb_world` 提供 `encode_18b/encode_18d_ext` 后补）。若 T2 有余力：把 `wb_save::terrain::{encode_18a, encode_18b, encode_18d_ext}` 也下沉 `wb_world::save_plane`（只依赖 `WorldMap`），`wb_save` 复用，届时 `SimSession::write_sections` 写完整段 18（含 `GenMeta{style, gen_content_hash, created_tick, modified_tick, world_hash}`）。

#### 2.2 `SessionSaveSource for SimSession`（`crates/wb_sim/src/session/ports.rs`，替换 simroot 的段 16 版本）

```rust
impl SessionSaveSource for SimSession {
    fn meta(&self) -> SaveMetaView {
        SaveMetaView {
            seed: self.meta.seed,
            tick: Tick::new(self.tick),
            world_id: world_id_from_le_bytes(self.meta.world_id),
            size: self.meta.size,
            style: self.meta.style.as_u8(),
            gen_version: self.meta.gen_version,
            gen_t: self.meta.gen_t,
            content_hash: self.meta.content_hash,
            rule_hash: self.meta.rule_hash,
            population: self.population(),           // LifeSystem alive 数（或 roster len）
            format_major: 0, format_minor: 0,        // codec 忽略（meta.format_* 仅建议值）
        }
    }
    fn write_sections(&self, out: &mut dyn SectionWriter) -> Result<(), SaveError> {
        self.write_v0_sections(out)                  // 见下表；复用 encode 缓冲一次
    }
    fn terrain(&self) -> Option<TerrainPlane> { /* 18A hot 16B/格 行主序（simroot 已实现）；warm = encode_18b(world) 若 T1 提供；elem = 空 */ }
}
```

**段 → SimSession 字段映射表（`write_v0_sections`）**：

| 段 | wb_api::save::seg 结构 | SimSession 来源 | 映射规则 / 备注 |
|---|---|---|---|
| 5 `clock`（32 B） | `tick u64, epoch u64, seq u64, world_seed u64` | `self.tick`、`self.epoch`、`self.next_auto_seq`（与 `commands.applied_through` 取 max）、`self.meta.seed` | 与 `SessionState::encode_parts` 字节一致；`decode_clock_payload` 可校验 |
| 6 `highwater`（13×u64 = 104 B） | 13 域：`person, agent, item, job, build, event, settlement, realm, motion, hazard, weather, narrative, mod_cmd_seq`（见 `wb_save/src/world_hash.rs:82 ID_DOMAIN_NAMES`） | `person` = 存活/已分配最大 `PersonId`（`life.roster` max id + 1 或 `next_id`）；`agent` = `fauna` 最大 `FaunaId`；`job` = `ai` job 最大 id；`event` = `story.log.last_event_id()`；`settlement` = `life` household/`econ.settlements` 数量/`poli` 最大 id；`realm` = `poli` 最大 realm id；`hazard`/`weather` = `Weather`/`HazardTable` 内最大 id（无则 0）；`motion`、`item`、`build`、`narrative`、`mod_cmd_seq`（= `next_auto_seq` 或 0）未用域置 0 | 与 `world_hash` 的 `clock_ids.highwater` 共用同一函数 `SimSession::highwater13() -> [u64;13]` |
| 7 `roster`（`WBR2`） | `LifeSection { next_household_id, next_lineage_id, persons: Vec<PersonRecord>, households: Vec<HouseholdRecord> }` | `LifeSystem::state()`（`wb_sim::life::LifeState`：`roster: Roster`、`households: BTreeMap<u64, Household>`、`next_household_id`、`next_lineage_id`、`moods/health/relations`） | `PersonRecord` 字段：`id=p.id.raw()`、`generation`、`born_tick`、`died_tick=p.died_tick.map(|t|t.0).unwrap_or(0)`、`alive`、`sex`（映射 `Sex::Female→1/Male→2/未知→0`）、`tier`（LOD tier，`0..=3`）、`presence`（`Where` 映射：Ground/定居=0 在途=1 无家=2 需核对 `Person` 字段）、`where_kind`、`cell=p.cell`、`health_q12`（`health` 表值，缺省 `p.health_q12` 若有）、`mood`（`moods.get` 值或 500 基线）、`lifespan_years`、`faith`（0）、`home`（`HouseholdId` raw 或 0）、`settlement`（`SettlementId` raw）、`mother/father/partner`（`PersonId` raw 或 0）、`needs [u16;8]`（`Person.needs` Q12 8 项，顺序按 `wb_sim::life::NeedKind`）、`last_life_tick`（`Person.last_life_tick` 或 0） | `HouseholdRecord`：`id/head/lineage/founded/origin/food_store/transit_until/dest_settlement/active/members` 取自 `wb_sim::life::Household`（字段名可能不同：核对 `life/roster.rs` 的 `Household` 定义并写映射函数 `life_section_from(&LifeState) -> LifeSection`）；`persons` 必须按 `id` 严格升序；`households` 按 `id` 升序；`members` 升序 |
| 8 `kin`（`WBK2`） | `Vec<KinEdge { from, to, kind: u8, flags: u8 }>`（20 B/边） | 由 `Person.{mother,father,partner}` + `LifeState.relations: RelGraph` 派生：`mother→person`（kind=1 亲子）、`father→person`（kind=1）、`partner↔partner`（kind=2 双向、flags=对称）；（可选）`relations` 的每条边按 `RelKind as u8`（若有 1..=N 枚举）追加 | 用确定性排序 `(from,to,kind)` 去重；`decode_kin` 要求合法 kind/flags（核对 `decode_kin:750` 校验）——kind 取值域必须与 `wb_save` 现有 `KinEdge` 校验兼容（`kind: u8` 全接受则无碍） |
| 11 `jobs`（`WBJ2`） | `JobsSection { jobs: Vec<JobRecord>, cooldowns: Vec<Cooldown> }` | `AiSystem::state()`（`AiState`: job board/claim 数据）；`LifeState.cooldowns: BTreeMap<(u64,u8),u64>`；`PowerState` 冷却表（T6） | `JobRecord`：`id/kind/phase/priority/assignee/cell_x/cell_y/created_tick/deadline_tick`（按 `AiState` 的 job 表实字段映射；若 `AiState` 无完整 job 记录——main 的 `AiState` 是 `ai/mod.rs` 的效用规划数据——**V0 允许写出空 jobs 列表**并登记欠账，或仅写 `cooldowns`）；`Cooldown{owner, kind, until_tick}`：life 冷却 `(owner=person_id, kind=life_cd_kind, until_tick)`；神力冷却 `(owner=PowerId raw as u64, kind=COOLDOWN_KIND_POWER=0xFF, until_tick)`（需在 `wb_api::save::seg` 定义常量 `COOLDOWN_KIND_POWER: u16 = 0xFF01`，避免与 life kind 冲突）；按 `(owner, kind)` 升序 |
| 14 `facts` | `Vec<EventRecord>`（44 B）经 `encode_facts(facts, save_tick)` | `StoryState.log`（`EventLog`：`iter_ordered()` / `get(id)`） | `EventRecord { id: ev.event_id.raw(), tick: ev.tick.0, kind: encode_event_kind(ev.kind) -> u16, flags: ev.flags.bits() /* u16 截断或新映射 */, actor: first_actor_perm, target: second_actor_perm, value: ev.facts_hash as i64 or args[0] }`；**必须定义 `EventKind ↔ u16` 稳定映射表**（放 `wb_api::save::seg` 或 `wb_sim::story::event`；`EventKind` 枚举可能 ~64+ 变体，用 `kind as u16` 需 `#[repr(u16)]` 或手写 match；反序列化用于 `restore` 重建 `EventLog`）——若 `EventKind` 没有稳定编号，**V0 方案**：段 14 仅写最小 `EventRecord` 供 `world_hash` 的 `facts_bytes` 与审计，restore 时用同一 go 映射表重建 `HistoryEvent`（`importance/place/actors/args` 中未入段 14 的字段用默认值重建——这会丢 `place/args`，chronicle 文本会退化 → 记为 V0 已知限制，或扩展 16F 子区存完整 `HistoryEvent` 字段；推荐后者，见下）。`facts` 必须按 `id` 升序、`tick <= save_tick` |
| 16 `world_state` | `WorldSection { eco: Option<EcoSection>, weather: Option<WeatherSection> }`（TLV：`SUB_16B_SETTLEMENT`、`SUB_16C_WEATHER`） | `EconSystem::state()`（`EconState`：`seed, tick, cycles_done, settlements: Vec<Settlement>`）；`WeatherSystem`（`Weather`、`HazardTable`） | `EcoSection`: `seed, tick=econ.tick, cycles_done, settlements: Vec<SettlementEco>`；`SettlementEco{id, population(s.pop), food(s 的 food GoodMap 求和或 GoodId::FOOD), wood, stone, treasury(s.market.treasury as i64), cycles_done}`——**字段与 `wb_sim::econ::Settlement` 的精确映射需一次性核对**（`Settlement` 有 `market.treasury`、`pop`、`GoodMap`；食物/木/石的 `GoodId` 常量见 `econ/goods.rs`）；`WeatherSection`: `seed, tick, current_kind(WeatherKind as u8), season, next_change_tick, cells: Vec<WeatherCell{cx,cy,kind,intensity,until_tick}>, hazards: Vec<HazardRecord>, scheduled: Vec<ScheduledOpRecord>`（Which 字段来自 `Weather`/`HazardTable` 的公开访问器需要新增 `pub fn save_view(&self) -> WeatherSection` 于 `wx/weather.rs`/`wx/hazard.rs`；`scheduled` 可由 `SimSession::wheel` 的 `ScheduledOp` 导出或留空） |
| 16 扩展子区（TLV，被 `wb_save::WorldSection::decode` 当未知跳过、但 `LoadedSession.sections[16]` 原文保留） | `SUB_16F_SIM_RUNTIME`（新 tag，如 `0x16F0`）：`content_hash[32], rule_hash[32], mode u8, generation u64, created_tick u64, command_log_len u32 + (apply_tick, Command)…, pending_commands, pending_powers, view_seq, speed, paused, step_pending, last_life_event_id u64, last_fauna_event_id u64` | `SimSession` 自身字段（`command_log`, `commands.pending_snapshot()`, `pending_powers`, `view_state.seq`, `speed`, `paused`, `step_pending`, `session_config.mode`） | SimSession 自己编码/解码（`wb_save` 不解释）；用于“全量恢复 + 审计重放”与 pending 命令不丢失；`wb_sim::session::save::put_command/get_command` 需扩展 `CommandKind` 编码（T6） |
| 16 扩展子区 `SUB_16G_FAUNA` | `FaunaState` 快照（T5 新增 `FaunaState::encode_snapshot()/decode_snapshot()`：`seed,width,height,next_id, species_cfg, entries(sorted by id)…`） | `FaunaSystem::state()` | V0 必需（否则读档后动物丢失） |
| 16 扩展子区 `SUB_16H_POWERS` | `PowerState`（冷却/charges/favor）`+ hazards/weather/entities/facts/undo`（T6） | `PowerSystem` | V0-07 必需（冷却/favor 持久化） |
| 16 扩展子区 `SUB_16A_POLI` | `PoliWorld` 快照（V0 可选：`PoliSystem::state()` 含 `RealmStore`/`SettlementStore`/`DiplomacyTable`/`FaithId` 等；V0 可先用默认重建并登记欠账，但**读档后 poli state_hash 必须一致**，否则 DA-06 `world_hash` 不等 → 至少 encode/decode 其 `state_hash` 相关字段或整状态） | `PoliSystem::state()` | 若 `PoliWorld` 提供 `encode_state()/decode_state()`（`SimSystem::encode_state` 已有默认？核对 `PoliSystem` 在 `systems.rs:342-375` 是否实现）——用 `SimSystem::encode_state` 通用机制：**更优方案**：`wb_sim` 自身用 `SimSystem::encode_state()/decode_state()` 序列化各子系统状态，统一存入 `SUB_16E_SIM_SYSTEMS`（tag→name→bytes）作为兜底；但 `Life/Econ/Ai/Story/Weather` 已有规范段编码时优先用规范段，规范段缺失的子系统（Poli、Fauna、Powers、AI）用 `SUB_16E/16G/16H` 补充 |
| 18 `terrain` | `18A hot`（16 B/格 行主序）+ `18B warm` + `18D gen_version/gen_t/GenMeta` | `world: Arc<RwLock<WorldMap>>` | V0 先由 `terrain()` 回退（18A+18D 默认 GenMeta）；若 T1 下沉地形编码则源写完整段 18（`GenMeta{style, gen_content_hash: self.meta.content_hash, created_tick: report.created_tick, modified_tick: self.tick, world_hash: self.world_hash()}`） |
| 其余 9/10/12/13/15/17/19–22 | 空占位 | — | codec 写 `SFLAG_PLACEHOLDER` 空段（V0-03 现状） |

**`world_hash()`（T2，改 `host.rs:1001-1057` / `ports.rs::world_hash`）**：
```rust
fn canon_world_hash(&self) -> [u8; 32] {
    let (roster, facts) = self.canon_roster_facts_bytes(); // 与段 7 persons / 段 14 EventRecord 完全相同的编码
    let clock = wb_world::hash::WorldHashClockIds {
        tick: self.tick, epoch: self.epoch, seq: self.next_auto_seq,
        world_seed: self.meta.seed, world_id: self.meta.world_id,
        highwater: self.highwater13(),
    };
    self.with_world(|w| wb_world::hash::compose_world_hash(w, b"sim", &clock, &roster, &facts))
}
```
- `roster`：`roster_bytes(&life_section_from(&life).persons)`（= `u32_le(count) ‖ PersonRecord::encode()*`）——注意 `PersonRecord` 是 107B 热列，不是 `TestEntity`。
- `facts`：`facts_bytes(&event_records_from(&story))`。
- `compute_state_hash()` 的 `world_hash` 字段改为 `canon_world_hash()`（`StateHash.tick = Tick::new(self.tick)`）；`parts` 仍由各系统 state_hash digest 填充（`terrain` 部分用 `terrain_digest` 或 `world_layer_hash` 均可保持 32B；建议 `parts.terrain = wb_world::hash::world_layer_hash(world)` 与 WBH2 同源）；`world_hash()`（cadence 缓存）在 `@400` 刷新时取 `canon_world_hash()`，`state_hash()` 在 `@50` 刷新时也需算 `world_hash`（或 `state_hash().world_hash` 仅在 400 倍数与 `world_hash()` 相等——契约说“检查点处相等”，把 `@50` 与 `@400` 同时刷新时都用 `canon_world_hash()` 即可，代价是每 50 tick 一次全图哈希 → perf 分支缓存地形后 1024² 约 ? ms，需 T9 实测；若超预算，可只对 400 倍数做 `compose`，其余 50 用轻量 digest，并在 `@400` 保证相等）。
- 注意：`compose_world_hash` 需要 `&WorldMap`（`wb_world::hash` 在 `wb_world`，`wb_sim` 可调用）；`WorldHashClockIds` 字段名以 `wb_world/src/hash/world.rs` 为准（`tick, epoch, seq, world_seed, world_id, highwater`）。

#### 2.3 恢复路径 `restore_from_loaded`

```rust
impl SimSession {
    /// 从 WbsvCodec::decode 的 LoadedSession 恢复（不重放命令日志；直接重建状态）。
    pub fn restore_from_loaded(loaded: &LoadedSession, bundle: &ContentBundle) -> Result<Self, SessionError>;
}
```
步骤（`crates/wb_sim/src/session/restore.rs` 新文件，或 `save.rs` 扩展）：
1. 校验：`loaded.meta.content_hash == bundle.data_hash && loaded.meta.rule_hash == bundle.rule_hash`；`size ∈ 64..=2048`、32 倍数；`style` 合法；`meta.tick <= 10^9`（修补 D-24 无上界问题：`bootstrap/restore` 不得按 `target_tick` 循环重放）。
2. 地形：`TerrainPlane`（`loaded.terrain`）→ `WorldMap`。`wb_save::session_io::grid_from_terrain_plane` 在 `wb_save`，而 `wb_sim` 不能调用它 → 在 `wb_world` 提供 `pub fn world_from_hot_plane(width:u16,height:u16,hot:&[u8]) -> Result<WorldMap, WorldError>`（或 T1 下沉 `grid_from_terrain_plane` 到 `wb_world::save_plane`，`wb_save` 复用）。
3. `clock` 段解析（`decode_clock_payload` 在 `wb_save::session_io::state` → 下沉 seg）：`tick, epoch, seq, world_seed`；`highwater` 段直接存 `[u64;13]`。
4. 段 7 → `LifeState`（需 `LifeState::from_life_section(seed, &LifeSection) -> Result<LifeState, SimError>`：`roster` 由 `PersonRecord` 重建 `Person`（缺失字段用默认：`needs`/`mood`/`health` 由记录恢复；`relations` 由段 8 `KinEdge` 重建 `RelGraph`；`households` 重建；`next_household_id/next_lineage_id`；`cooldowns` 由段 11 恢复；`events/deaths/archives` 为空（V0 允许：编年史由段 14/16F 重建 `StoryState.log`，而不是 `LifeState.events`）；**`LifeState.state_hash()` 读档后必须一致**——若 `state_hash` 覆盖了 `events/archives/moods/memories` 等未入段字段，会不一致 → 必须核对 `LifeState::state_hash()` 覆盖字段清单（`life/mod.rs`），把未入段字段要么纳入段 7 扩展（`SUB_07X`），要么确认其派生/可空。**这是 T2 最大风险点，见 §5 R2**）。
5. 段 16B → `EconState::from_eco_section(seed, &EcoSection)`（`settlements` 的 `GoodMap` 库存/市场状态：V0-03 的 `SettlementEco` 只存 `population/food/wood/stone/treasury/cycles_done` 6 项，而 `EconState.state_hash()` 覆盖 `start_stock/produced_cycle/... Worker/Market` 全部字段 → **无法仅靠 16B 精确恢复**。**决策**：在 `SUB_16E_SIM_SYSTEMS` 中用 `EconSystem::encode_state()/decode_state()`（`SimSystem::encode_state` 已为 `EconSystem` 实现？`systems.rs:194-199` 有 `encode_state`；`decode_state` 可能默认未实现 → 需在 `EconState` 上加 `encode_state/decode_state` 或调用现成的二进制序列化；若不存在则 T2 实现 `EconState::encode/decode` 全字段）作为 DA-06 精确恢复来源，同时仍写 16B 规范段供跨版本/工具读取；读档以 `SUB_16E` 为准并校验 16B 摘要一致）——同理适用于 `AiState`（段 11 jobs 不足以恢复 `AiState` 全量 → `SUB_16E` 存 `AiState` 全量）、`StoryState`（段 14 最小事件 + `SUB_16E` 存 `StoryState` 全量或扩展 16F 存完整 `HistoryEvent` 字段；`SimChronicle` 不入存档，读档后 `chronicle_from_story` 重建）、`PoliWorld`（`SUB_16E` 全量或 `PoliSystem::encode_state`）。
   > 结论：**规范段（5/6/7/8/11/14/16/18）用于 V0-03 验收/互操作/元数据；`SUB_16E_SIM_SYSTEMS`（每系统 `name: String ‖ bytes`）用于 DA-06 逐字节一致的精确恢复**。两者读档时交叉校验（如段 7 人口数 == `SUB_16E` decode 后 life roster 数）。`SimSystem::encode_state/decode_state` 已在 trait 中预留（`systems.rs:90-104`），只需给 `AiSystem/EconSystem/LifeSystem/PoliSystem/StorySystem/WeatherSystem/FaunaSystem/PowerSystem` 实现（部分已有 `state_hash` 字段顺序可参考；建议用 `wb_core` 的简单小端 Writer/Reader 或复用 `wb_sim::session::save` 的 `put_*` 函数）。
6. `state` 重建顺序：`WorldMap` → `LifeState` → `AiState` → `StoryState` → `EconState` → `PoliWorld::from_state_bytes`（或 `PoliSystem::new` + decode）→ `WeatherSystem::new(seed,w,h,budget)` + decode → `FaunaSystem::new` + decode → `PowerSystem::new` + decode；`SimConfig` 从 `SUB_16F`（或 `meta`+默认：`budget_units=512`、`ai_budget_units=AI_WORK_UNITS_PER_TICK`、`think_period=1`、`enable_builtin_systems=true`；`SUB_16F` 存 `SimConfig` 全字段以精确恢复）；`tick/epoch/next_auto_seq` 取段 5；`pending/pending_powers/command_log/view_seq/speed/paused/step_pending` 取 `SUB_16F`；`chronicle = chronicle_from_story(story)`。
7. 读档后校验：`sim.compute_world_hash() == gen_meta.world_hash`（若 18D 带 `world_hash`，非 0 时）与 `SimSessionDriver::restore_session` 可选 `expected`（`SUB_16F` 存 `world_hash_at_save`）比对；不一致返回 `SessionError::Save(SaveError("E-SAVE-WORLD-HASH-MISMATCH"))`。
8. `restore_from_bytes(bytes)`（旧 WSIM 回放）保留给 `SaveSectionProvider`/旧测试，但 `SessionDriver::restore_session` 改走 `restore_from_loaded`。

**验收（T2）**：
- `cargo test -p wb_sim --test save_v0_roundtrip`：seed 3271 / 256²（小尺寸快测）与 1024²（标记 `#[ignore]` 或慢测）：`SessionDriver::new_session_with_bundle` → step@N（如 400）→ `WbsvCodec::encode(session.save_source())` → 断言段集合包含 `{5,6,7,8,11,14,16,18}` 且 `18` 含 18A；`WbsvCodec::decode` → `restore_session` → 续跑 400 tick；终态 `world_hash()` == 连续跑；`state_hash()` 在检查点相等；1 字节翻转（中点）→ `Err(SessionError::Save(...ChecksumMismatch))`；`save_bytes ≤ 8 MiB@1024²`（当前 v0-08 报告 4.61 MiB，含 18B 后仍应 < 8 MiB）。
- `crates/wb_headless/tests/session_codec_roundtrip.rs` 扩展（替换 simroot 的段 16 版本断言为真段）。
- `cargo test -p wb_save --test session_roundtrip` 与 `cargo test -p wb_save` 全绿（T1 移动后路径兼容）。
- `wb_headless/tests/sim_driver.rs` 的 `save_load_bytes_roundtrip_and_continue` 适配（若 `sim_save` 改走 `WbsvCodec`+`SimSessionDriver`，保持函数签名与断言）。

---

### W3 `SimSession::chronicle()` 委托 `SimChronicle`（V0-17）

**现状**：main 无 `SimSession` 持有 chronicle；simroot 已做：`host.rs` 字段 `chronicle: SimChronicle`；构造时 `story_chronicle(&systems)`（找 `StorySystem::state()` → `chronicle_from_story`，`host.rs:1264-1268`）；`tick.rs` 末尾 `if let Some(story) = ... { self.chronicle.ingest_story(story) }`；`ports.rs` `GameSession::chronicle(&self) -> &dyn ChronicleView { &self.chronicle }`；`restore_from_bytes` 后 `chronicle_from_story`。**保留 simroot 做法**，并补：
1. `host.rs::from_bootstrapped`：构造后 `chronicle = chronicle_from_story(story)`（simroot 已做 `story_chronicle(&systems)`），并调用 `chronicle.apply_content_templates(&bundle.chronicle_templates)`（T3）与 `register_name`（可选：`life.roster` 的姓名键；V0-12 观察器显示 `人物#id` 可接受）。
2. `GameSession::chronicle` 返回 `&self.chronicle`；`SimChronicle` 派生数据不入 `world_hash`/不进存档（`host.rs` 注释已声明）。
3. **生产者接线（T4，`tick.rs` + `chronicle/recorder.rs`）**——在 `SimSession::step()` 中 `scheduler.run_tick(...)` 之后、`refresh_cadence()` 之前执行 `self.sync_chronicle_producers(exec_tick)`：
   - 持有 `recorder: ChronicleRecorder`（`ChronicleRecorder::new()`，`recorder.rs:842`；`log_min_importance` 默认 0）与游标 `last_life_event_seq`、`last_fauna_event_seq`、`last_weather_cell_epoch`、`last_hazard_ids: BTreeSet<u64>`。
   - **Life → EventLog**：`LifeSystem` 的 `LifeState.events: Vec<LifeEvent>`（每 tick 追加；`LifeEvent` 有 `tick/kind/...` 与 `seq`? 核对 `life/events.rs`）。取 `story_state_mut()`（从 `systems` 中 `as_any_mut::<StorySystem>()`）→ `recorder.record_life_event(&mut story.log, ev, place)`（`place` 可由 `person` 位置取或 `LifeEvent` 无坐标时用 `None`）。**注意**：`recorder.push` 走 `EventLog::append_event` 会分配 `EventId` 并更新 `chronicle` 索引/`facts_hash`（`story/event.rs:2002`）；`StorySystem` 的 `state_hash`（`state_fingerprint`）会因新事件变化 → **入 `world_hash`**（OK：事实账本属世界状态）。**事件写入时点**：必须在 `StorySystem::step`（`tick_story`）**之前或之后**？`tick_story` 内部可能也写事件（ambient 周期）；建议在 `run_tick` 之后统一追加，避免与 `tick_story` 的 `EventLog` 借用冲突；确定性只依赖事件顺序（按 `(tick, seq)` 升序），可重放。
   - **Fauna → EventLog**：`FaunaSystem::last_events()`（每 tick 被 `drain_events` 填充）→ `append_fauna_events(&mut story.log, events)`（`fauna/events.rs:264`；`Spawned` 跳过，`Born/Died/Predation/Ate/Migrated` 入账）。
   - **Power → EventLog / SessionEvent**：`run_command_phase` 产出的 `Receipt::Applied{..}` 对应的 `PowerOp`（`commands` 应用日志可取出 `(cmd, receipt)` 对）→ `recorder.record_power_used(&mut story.log, tick, power_id, center, affected)`（`recorder.rs:931`；签名按 `recorder.rs` 实际）与 `SessionEvent::PowerUsed{power,cell,affected}`；`Refused` → `recorder.record_power_refused(...)` + `SessionEvent::PowerRefused{power,cell,reason}`（simroot `tick.rs:352-360` 已发 `SessionEvent`，在此补 `StoryState.log` 入账）。
   - **Weather/Hazard**：`WeatherSystem` 在 `Environment` 阶段步进后，把本 tick 的天气变化/灾害起止经 `record_weather_change/record_hazard_started/record_hazard_ended` 入账（`Weather`/`HazardTable` 需暴露“本 tick 新 spawn/expire 列表”，若没有则在 `wx` 加 `pub fn take_events(&mut self) -> Vec<WxEvent>` 或在 `WeatherSystem` 记录上一 tick 快照 diff）。
   - **WorldCreated**：`from_bootstrapped`（或 `new_from_bundle`）里 `recorder.record_world_created(&mut story.log, tick, size)`（`recorder.rs:1007`；签名 `history_event_from_world_created(Tick, u32)`）；`SessionEvent::WorldCreated` 同步。
   - **模板**：`SimChronicle::apply_content_templates` 在构造/读档时调用；同时 `chart` 的 `text_key` 来自 `ChronicleEventKind::template_id()`（`recorder.rs:179`）。
4. `tick.rs` 末尾的 `self.chronicle.ingest_story(story)`（simroot 已加）必须在生产者写入**之后**执行（确保同 tick 可见）；若 `StorySystem` 被替换/禁用（`enable_builtin_systems=false`），`chronicle()` 返回空 `ChronicleView`（实现一个 `EmptyChronicle` 或持有 `SimChronicle::default()`）。

**验收（T4）**：`cargo test -p wb_sim --test chronicle_session`：seed 3271 / 256² / Fireseed，跑 600 tick：`session.chronicle().recent(100)` 非空且 `category` 覆盖 `WorldCreated`（创世）、`LifeBirth/LifeDeath`（若 240–600 tick 内有出生/死亡；否则用超 1 年 400 tick 确保 ambient/季节事件）、`PowerUsed`（施加一次 fire/rain）、天气/灾害（若 wx 产出事件）；`entries(CHRONICLE_KIND_PERSON, 100)` 在对某 `PermId` 筛选后非空；`person_timeline(id)` 含该人所有事件；双实例同 seed 同命令 → 同 `recent()`/`entries()` 文本；`world_hash` 在加/不加 chronicle 视图时一致（视图不入哈希）；`tests/chronicle_feed.rs` 现有 600 tick 生产者测试保持通过。

---

### W4 `FaunaSystem` / `PowerRuntime` 接入 `SimSession` 的 8 阶段 / 系统列表

#### 4.1 系统表（T5/T6 完成后 `SimSession::system_names()` 全序）

| 阶段 | order | name | 类型 | 说明 |
|---|---|---|---|---|
| 1 `Command` | —（阶段 1 由 `run_command_phase` 处理，不占 SimSystem） | — | `PowerRuntime::step_command_phase` | 处理 `CommandKind::{Power, Undo, Pause, Step, Speed}`（Pause/Step/Speed 不改世界，转 `SimControl`；`SimSession` 的 `speed/paused/step_pending` 由 `GameSession::set_speed/set_paused/request_step` 直接改，不依赖命令） |
| 2 `Environment` | 10 | `weather` | `WeatherSystem`（simroot） | `step_weather` + `step_hazards`；预算 `SimConfig.budget_units`；`state_hash = mix64(hash_weather ^ hash_hazards.rotate_left(29) ^ salt)` → `PartsHash.weather` |
| 4 `Planning` | 10 | `ai` | `AiSystem` | `planning_phase_step`；预算 `ai_budget_units` |
| 7 `Cycle` | 10 | `econ` | `EconSystem` | `step_economy` |
| 7 `Cycle` | 20 | `life` | `LifeSystem` | `tick_life` |
| 7 `Cycle` | 30 | `poli` | `PoliSystem` | 当前 `step` 空操作（`systems.rs:355`） |
| 7 `Cycle` | 40 | `fauna` | `FaunaSystem`（V0-06，新增注册） | `FaunaState::step` + `drain_events`；`WorldMapHabitat` 借 `ctx.world` |
| 8 `Event` | 10 | `story` | `StorySystem` | `tick_story` |
| 7 `Cycle` 或独立 | 50 | `powers`（可选 SimSystem 包装） | `PowerSystem`（T6） | **不负责阶段 1 命令**；负责：每 tick `advance_tick(tick)`（TTL 清理 hazards/weather/entities、冷却恢复 `PowerState::recharge`）、`state_hash = PowerRuntime::state_fingerprint()`、`snapshot_entities`（`spawn_person` 投放的实体并入 `EntityView`/`EntityExtView`）、`encode_state/decode_state`、`as_any` |

**每 tick 调用顺序（确定性）**：`run_command_phase`（PowerRuntime 应用 `commit_tick<=tick` 的命令 → receipts/fx/events）→ Phase 2 weather（含灾害）→ Phase 4 ai → Phase 7 econ → life → poli → fauna → powers（advance/冷却）→ Phase 8 story（tick_story）→ **ChronicleBridge（W3：life/fauna/power/weather 入账 + `chronicle.ingest_story`）** → `rehash/cadence`。

**预算与 StateHash 纳入**：
- 每个 `SimSystem::step` 消耗 `BudgetGuard` 1 单位（`tick.rs:264-293`）；`WeatherSystem` 内部另有天气预算（`SimConfig.budget_units`），欠账入 `deferred`；`FaunaSystem` 内部有分片/上限（`FaunaConfig`），预算透传可选（V0 先用固定上限）；`PowerRuntime` 的 handler resolve 为纯函数（无预算），`execute_resolution` 的地形批写按 `MAX_POWER_RADIUS=32` 限制。
- `compute_state_hash`：系统循环已按 `(phase, order, name)` 遍历并把 `name+state_hash` 混入总摘要；`match name` 映射 `"weather"→parts.weather`（simroot）、`"fauna"→` 无对应 `PartsHash` 字段（`PartsHash` 只有 8 项：`terrain/roster/items/jobs/realms/weather/elements/events`；`fauna` 可映射到 `parts.elements`（生态/元素层）或保持只进总摘要——**V0 决策：`"fauna" => parts.elements = digest`（占位，V1 接 ecol 时替换）**；`"powers"` 不进 PartsHash，只进总摘要（或并入 `parts.events`? 不要混；保持总摘要即可））。
- `PowerRuntime::state_fingerprint()` 必须覆盖：`power_state.state_fingerprint()`（cooldowns/charges/favor）、`hazards/weather/entities` 表、`last_seq/active_seq/next_*_id`、undo 深度（但不含 `receipts`/`facts`? facts 若经 StoryState 入账则已由 story.state_hash 覆盖；`PowerRuntime` 自带 facts 仅内存日志，V0 不入哈希）。**确定性要求**：`PowerSystem::state_hash()` 对相同操作序列稳定，不含墙钟。

#### 4.2 Fauna 注册（T5 精确改动）

- `crates/wb_sim/src/fauna/system.rs`：
  - 加 `fn as_any(&self) -> Option<&dyn Any> { Some(self) }`、`fn as_any_mut`；
  - 加 `fn encode_state(&self) -> Vec<u8>`（`self.state.encode_snapshot()`）与 `fn decode_state(&mut self, bytes: &[u8]) -> Result<(), SimError>`（`self.state = FaunaState::decode_snapshot(bytes)?`；`SimSystem::decode_state` 是 trait 默认方法，`systems.rs:99`）；
  - 暴露 `pub fn from_state(state: FaunaState) -> Self`。
- `crates/wb_sim/src/fauna/state.rs`：新增 `pub fn encode_snapshot(&self) -> Vec<u8>` / `pub fn decode_snapshot(bytes: &[u8]) -> Result<FaunaState, FaunaError>`（全字段：seed/width/height/next_id/species 表/entries 排序 by id/needs/hp/state/action/reason/cooldown/... + pending events 可丢（派生））；加 `FaunaState::iter_mut`（若存档恢复需要）；`FaunaId::to_perm_id`/`from_perm_id` 已有（`state.rs:107-139`）。
- `crates/wb_sim/src/session/host.rs::from_bootstrapped`：解构 `state` 时**先**取 `&fauna` 或 `let fauna = std::mem::take(&mut state.fauna)`（`BootstrappedState` 字段均为 `pub`；`from_bootstrapped` 按值解构，可得 `fauna: InitialFauna`）→ 若 `config.enable_builtin_systems`：
  ```rust
  let (fauna_sys, fauna_results) = crate::fauna::v005::fauna_system_from_initial_fauna(
      config.seed, size_u16, size_u16, &fauna, crate::fauna::FaunaConfig::default());
  systems.push(Box::new(fauna_sys));
  ```
  并保留 `bootstrap_fauna: Some(fauna)`、`bootstrap_report: Some(report)`；记录 `fauna_results` 失败数（不可站立格等 → 若 `spawn` 无校验则全部成功）。
  **注意**：`from_bootstrapped` 中 `fauna` 被移动后仍需 `bootstrap_fauna` 字段保存原件（`InitialFauna: Clone`），或 `from_bootstrapped` 之后 `bootstrap_fauna` 仅用于只读查询（克隆或 `Arc`）。
- `crates/wb_sim/src/session/view_source.rs`：`SimView` 增加 `fn entity_ext(&self, id: PermId, kind: EntityKind) -> Option<EntityExtView>`：遍历 `systems` 的 `snapshot_entities()`（`SimView` 目前只存 `entities: Vec<EntityView>`，需要 SimSession 在 `build_view()` 时同时收集 `ext: Vec<EntityExtView>`，或给 `SimView` 加 `ext_entities: Vec<EntityExtView>` 字段）。来源：`LifeSystem` 的人 → `fauna::view::human_ext_view(person, tick)`；`FaunaSystem` → `fauna::view::fauna_ext_view(entry, def)`（需 `FaunaSpeciesTable` 查 `def`）。`SimView::resolve_name(&self, key)`：V0 返回 `None`（默认），V1 接内容名。
- `crates/wb_sim/src/session/systems.rs::LifeSystem`：可增 `snapshot_ext_entities()`? 不在 `SimSystem` trait 内；更简单：在 `SimSession::build_view` 中 `if let Some(life) = self.life_state()` 生成人的 `EntityExtView`（`tick = self.tick`）；fauna 同理 `self.system_as::<FaunaSystem>().map(|f| f.state().iter()…)`。**`SimView` 需要持有 `ext: Vec<EntityExtView>`（按 `PermId` 升序）**，`WorldView::entity_ext` 二分查找。
- `FaunaSystem::snapshot_entities` 已把 `kind: EntityKind::Agent`、`id: 0x8000_...`；`human` 为 `EntityKind::Person`；`Scene` 用 `EntityExtView.anim/facing/species` 渲染（T8）。
- 存档：`FaunaSystem::encode_state` 写入 `SUB_16E_SIM_SYSTEMS`（或 `SUB_16G_FAUNA`）；恢复时 `FaunaSystem::from_state(decode)` 并 `sort_systems`。

#### 4.3 PowerRuntime 接入（T6 精确改动）

**(a) 借用化重构（`wb_sim/src/powers/runtime.rs`）**：
- 现状字段：`map: WorldMap`、`edit: EditState`、`story: Option<StoryState>`、`tick`、`epoch`、`last_seq`、`active_seq`、`next_hazard_id`、`next_weather_id`、`next_entity_id`、`world_id`、`released_entities`、`power_state`、`registry`、`hazards`、`weather`、`entities`、`facts`、`receipts`、`history`、`control`。
- 目标：拆为 `PowerRuntime`（**不持有** `map/edit/story`）：
  - 构造：`PowerRuntime::new_for_session(width, height, seed, registry) -> Result<Self, WorldError>`（去掉 `map` 创建）；`with_registry`/`new` 保留给分支内测试（或改为 `#[cfg(test)]` 辅助）。
  - 所有内部写世界的方法改为参数注入：`execute_resolution(&mut self, world: &mut WorldMap, edit: &mut EditState, res: &Resolution, op: &PowerOp, tick: Tick, seq: u64) -> Receipt`；`apply_command(&mut self, world: &mut WorldMap, edit: &mut EditState, cmd: &Command) -> Receipt`；`step_command_phase(&mut self, world: &mut WorldMap, edit: &mut EditState, queue: &mut CommandQueue, tick: Tick) -> Vec<(Command, Receipt)>`；`apply_op(&mut self, world: &mut WorldMap, edit: &mut EditState, op, tick, seq) -> Receipt`；`undo(&mut self, world, edit, n, tick)`；`advance_tick(&mut self, tick)` 不变（只清 TTL/冷却）；`preview_readonly(&self, world: &WorldMap, op, tick)` / `preview_op(&mut self, world, op, tick)` 构造 `PowerView` 需要 `&WorldMap`（`PowerView<'a>` 在 `runtime.rs:204` 已包 `&WorldMap`? 核对 `&WorldMap` 还是 `&dyn WorldView`：`PowerView<'a>` 字段应为 `&'a WorldMap`+tables；保持）。
  - `enable_story`/`story` 去掉：✍️ `PowerFact` 由 `SimSession` 的 ChronicleBridge 转成 `HistoryEvent`（`history_event_from_power_used/refused`）写 `StoryState.log`，不要在 `PowerRuntime` 再维护一份 `StoryState`。
  - 测试：分支内 `powers/tests.rs`（2067 行）调用 `PowerRuntime::new` + `apply_command(&cmd)`；重构后需给测试提供 `TestWorld { map, edit }` 或 `PowerHarness`（封装 `PowerRuntime + WorldMap + EditState`，保持测试少改）。

**(b) `SimSession` 集成**：
- 字段：`powers: Option<PowerRuntime>`（仅在 `enable_builtin_systems` 且内容/PowerRegistry 可用时构造；无 content 时用 `PowerRegistry::builtin()` 使 `SimSession::new` 路径也能用神力）。
- 构造：`PowerRuntime::new_for_session(config.size, config.size, config.seed, PowerRegistry::from_content(&bundle)` 或 `PowerRegistry::builtin()`）。
- `tick.rs::run_command_phase`：当 `self.powers.is_some()`：
  1. 将 `PowerHost` 暂存的 `pending_powers` 转成 `CommandKind::Power`（现有逻辑）；
  2. `wheel.pop_due`；
  3. `commands.drain_due_into(tick.0, &mut drained)`（simroot 已改）或 `drain_into`（V0 先 `drain_due_into`）；
  4. 对每条 `cmd`：`let receipt = powers.apply_command(&mut world, &mut edit, &cmd)`；`receipts.push(receipt.clone())`；`command_log.push((tick.0, cmd.clone()))`；`applied_seq_order.push(cmd.seq)`；按 receipt 生成 `SessionEvent::{PowerUsed,PowerRefused}` 与 `FxEvent`（`op.center, op.radius, FxKind(...)`）并记录到 `pending_chronicle_power: Vec<(Command, Receipt)>`（供 W3 入账）；`Pause/Step/Speed/Undo` 变体：`Undo(n)` → `powers.undo(&mut world, &mut edit, n, tick)`；`Pause` → 不写世界（返回 `Applied{affected:0}` 或 `Refused{NotAllowedInState}`？契约：会话控制不是世界命令 → 建议 `CommandKind::Pause/Step/Speed` 在 `GameSession::submit` 被拒绝（`Refused{InvalidParams("use set_paused/set_speed/request_step")}`），不入队；`CommandKind::Undo(n)` 合法入队并在阶段 1 执行）；**`apply_world_command` 占位函数删除或改为 `#[cfg(test)]` 不可达**。
- `host.rs::impl PowerHandler for SimSession`：
  - `preview(&self, _view, op) -> PowerPreview`：借 `self.with_world(|w| ...)` + `self.powers.as_ref()` → `PowerPreview{bbox, hit_circle, affected_est, legal, refuse, stale:false, tick, revision}`（`PowerRuntime::preview_readonly(&world, op, Tick::new(self.tick))`）；无 powers → 返回 `PowerPreview::refused(...)`。
  - `resolve(&self, _view, op, tick) -> Result<Resolution, RefuseReason>`：`PowerRuntime::resolve_op(&world, op, tick)`（只读）。
- `host.rs`: `PowerSystem`（SimSystem 包装，持 `PowerRuntime` 或与 `SimSession.powers` 合一）：为让 `SimSystem` trait 的 `encode_state/decode_state/state_hash` 走系统循环，建议把 `PowerRuntime` 直接包成 `PowerSystem` 并 `register_system`；`SimSession::powers_state()`/`powers_state_mut()` 通过 `system_as::<PowerSystem>()` 下钻；阶段 1 需要 `&mut PowerRuntime` → 从 `systems` 中 `system_as_mut::<PowerSystem>()` 取（`run_command_phase` 在 `SessionExecutor` 中可访问 `systems: &mut Vec<Box<dyn SimSystem>>`）。**这样 `PowerSystem::encode_state/decode_state/state_hash` 自动纳入系统循环。**
- `SimSession::PowerHost::apply_power`（`host.rs:1296`）：保留现有「暂存 `PowerOp`，下一 tick 自动分配 seq 入队」语义（`GameSession::submit` 为 V0-01 指定唯一入口）。

**验收（T6）**：
- `cargo test -p wb_sim --test powers_session`：小图（64²）seed 3271：`GameSession::submit(Command{seq, commit_tick:tick, issuer:Local, kind:Power(op)})` 对 `fire/rain/lightning_storm/spawn_person/bless/heal` 各 1 次（`builtin_id(name)` 构造 `PowerOp`，`PowerRegistry::builtin()` 或 `from_wb_data_defs(content)`）：`Applied{affected>0}`；`step_one()` 后 `TickReport.events` 含 `SessionEvent::PowerUsed`；世界状态变化（`view().tile(center).moist`/火态/实体数）且 `world_hash` 改变；越界 `center=(5000,5000)` → `Refused{OutOfBounds}` + `PowerRefused`；`preview` 与 `resolve` 一致（`affected_est` == `affected` 对确定性操作）；冷却：同神力连续两次 → 第二次 `Refused{OnCooldown{..}}`；save→load 后冷却仍在（`PowerState` 经段 16 子区恢复）；双实例同命令同 `state_hash`；`powers/tests.rs` 现有测试全绿（harness 适配后）。
- `wb_headless/tests/powers_world_hash.rs`（powers 分支自带的测试）在 main 上回归通过。

---

### W5 wx 已接（simroot）—— 验收与并集注意点

- 合入 simroot 即得 `WeatherSystem`（`systems.rs`）、`from_bootstrapped` 注册（`host.rs`）、`PartsHash.weather` 映射（`host.rs:compute_state_hash` 的 `"weather" => parts.weather = digest`）。
- **注意与 fauna/ecol 的交互**：`WeatherSystem::step` 调 `step_weather(&mut self.weather, ctx.world, tick, &mut self.budget)` 与 `step_hazards(&mut self.hazards, ctx.world, tick)`；`ctx.world: &mut WorldMap`（`SimContext` 已带）；`WeatherSink`/`HazardSink` 写 `moist`/雪位等 → 会 bump 块 revision（影响 `TerrainDigestCache` 命中率，T9 需实测）。
- 天气/灾害事件 → 编年史：W3 的 `ChronicleBridge` 需从 `WeatherSystem` 拿“本 tick 发生的 WeatherChange/HazardStarted/HazardEnded”；若 `wx` 暂无事件流，可在 `WeatherSystem::step` 里 diff `self.weather`/`self.hazards` 上一 tick 快照（`BTreeMap<id, kind/phase>`）并存入 `last_wx_events: Vec<WxEvent>`，或 T4 在 `wx/weather.rs`/`hazard.rs` 加 `pub fn drain_events(&mut self) -> Vec<WxChronicleEvent>`（推荐，代码量 ~30 行）。
- 验收：simroot 的 `session_root.rs` 测试 `weather_system_runs_in_environment_phase_and_is_deterministic`、`weather_changes_are_visible_through_sim_view`、`save_restore_preserves_weather_and_all_system_hashes` 全过。


---

### W6 `wb_headless` RealDriver 用 `Box<dyn GameSession>` 跑 `v0_slice`（V0-08；4 个 PENDING 如何变 PASS）

**现状**：`RealDriver`（`real_driver.rs`）持 `sim: Option<SimSession>`，`driver_capabilities("real") = &[]`；`v0_slice` 19 断言在 v0-08 分支上是 15 PASS / 4 PENDING：`bootstrap_population`、`births_observed`、`deaths_observed`、`powers_used`（另 `first-minute` 2 PENDING：`bootstrap_population`、`powers_used`）。

**精确改动（T7）**：
1. `crates/wb_headless/src/real_driver.rs`：
   - 字段改为 `session: Option<Box<dyn wb_api::session::GameSession>>` + `driver: SimSessionDriver`（或 `Option<Box<dyn SessionDriver>>`）+ `content: Arc<ContentBundle>` + `save_store: Option<FsSaveStore>` + `save_root: Option<PathBuf>` + `cached_state_hash: u64` + `cached_world_hash: [u8; 32]` + `keyframes: u64` + `last_save_bytes: u64` + `tick_index: u64` + `events: Vec<TraceEvent>`。
   - `init(seed, params)`：`let bundle = build_bundle_from_content_dir_or_embedded()`（`wb_headless` 可用 `wb_sim::content::DirContentSource::new(Path::new("content"))` / `EmbeddedContentSource`；若失败回退 `MockContentSource` 并把 `content` 能力置 false？**要求**：`v0_slice` 必须真 content，所以找不到 `content/` 时 `init_error = Some(...)` 让断言失败而非静默占位）；`cfg = SessionConfig::new(seed, params.size, style_u8, StartMode::Fireseed)`；`new_session_with_bundle` 仅在场景含 `Bootstrap` 命令时调用（见下），否则 `new_session(cfg, content.clone())`（内容包已构建 → `new_session_with_bundle`）；**默认 `--driver sim` 无 Bootstrap 的旧场景（`tests/sim_driver.rs`）** 可继续用 `SimSession::new(SimConfig)` 包进 `Box<dyn GameSession>`（`SimSession::new` 后 `session_config/meta` 与 bundle 对齐），或让 RealDriver 始终 `new_session_with_bundle` 并在无 Bootstrap 命令时置 `StartMode::Blank` + 旧 fixture？**决策**：`RealDriver::init` 保持 `SimSession::new(SimConfig::new(seed,size,style).with_persons(params.persons))`（旧测试断言/CLI `--driver sim` 默认 `persons=64` 不变，`Blank` 语义），当场景有 `Bootstrap` 命令时在 tick 0 **重建**会话：`SessionDriver::new_session_with_bundle(SessionConfig{... mode: Fireseed}, bundle)` 并替换 `self.session`。这样旧 `sim_driver.rs` 5 个测试零改动（`RealDriver::init` 返回旧 fixture 会话），v0_slice 走真开局。
   - `step(tick, cmds)`：
     - 若 tick==0 且 `cmds` 含 `kind == "Bootstrap"`：解析参数 `mode`（`embers`→Fireseed/`blank`→Blank/`pressure`→Pressure）、`sites`/`households`/`adults_per_household` → `BootstrapConfig`；但 `SessionDriver::new_session_with_bundle` 不接受自定义 BootstrapConfig → 可给 `SessionDriver` 增加默认方法 `new_session_with_bootstrap(&self, cfg, bundle, boot_cfg: Option<BootstrapConfig>)`（仅 `wb_sim` 实现）或直接在 `wb_headless` 用 `SimSession::new_from_bootstrap(cfg, &bundle, Some(boot_cfg))`（wb_headless 可直接依赖 `wb_sim`）；**推荐**：在 `wb_sim::session::bootstrap` 加 `pub fn bootstrap_config_from(preset: &str, overrides...) -> BootstrapConfig`，`SimSessionDriver::new_session_with_bundle` 用默认配置；headless 场景需要自定义时用 `SimSession::new_from_bundle_with(cfg, &bundle, boot_cfg)`（T3 提供）。记录 trace `Bootstrap`（`CommandApplied`）。
     - `Spawn`：若 `kind == "person"` → 构造 `PowerOp`（`power = builtin_id("spawn_person")`，`center = [x,y]`，`params[0] = count`）走 `Power` 命令（T6 的 spawn_person handler 负责投放并登记 `PowerEntity`/LifeState）；非 person 的 Spawn 记 `CommandIgnored`（v0-08 分支行为）。
     - `Power`/`Boost`/`Bless`/`Heal`/`Disaster`/`Meteor`/`Cull`：解析 `power` 名（`builtin_id` 或 `ContentBundle.powers` 的 `id`→`PowerId` 映射）、`center`（缺失用 `[x,y]`；越界坐标保留 `u16::MAX` 以触发 `OutOfBounds`；`[5000,5000]` → `5000 as u16` 合法但 `resolve_op` 越界拒绝）、`radius`（0 用默认）、`params`（`count`/`strength`）；构造 `wb_api::Command { seq: session.next_command_seq(), commit_tick: Tick::new(session.tick().0), issuer: Issuer::Player(PeerId(0)) or Local, kind: CommandKind::Power(op) }` → `let receipt = session.submit(cmd)`；立即把 `receipt` 转 trace：`Applied → PowerUsed`（含 `power_id`/`center`/`affected`）、`Refused → PowerRefused`（含 reason 标签 `refuse_reason_label`）、`Duplicate`/`Undone` 对应 trace。
     - `Save{path}`：在 tick 推进**之前**（`Save@N` 语义：v0-08 报告：`Save@N` 在 tick N 推进完成后写档即 `sim.tick()==N+1`？读者需统一：v0-08 实测 `Save@120 → Load@121` 与连续跑在 tick 121 对齐。保持 v0-08 语义：**Save@N 在 tick N 的 step 完成之后写档（此时 session.tick()==N+1）；Load@M 在 tick M 的 step 之前恢复（恢复后 session.tick()==M）**）。实现：`let bytes = WbsvCodec::new().encode(session.save_source())?`；写入 `save_root.join(path)`（`FsSaveStore` 或 `std::fs`；`--out` 目录下的 `save/` 子目录；同时 `save_store.save(slot, &bytes)`）；`last_save_bytes = bytes.len()`；trace `SaveWritten`。
     - `Load{path}`：读文件 → `WbsvCodec::new().decode(&bytes)?` → `driver.restore_session(loaded, content)` → 替换 `self.session`；trace `SaveLoaded`。
     - `SetSpeed/Pause/Resume`：`session.set_speed/paused`；`Step`/`Undo` 可映射 `CommandKind`。
     - 每 tick 记录 `Keyframe`：当 `session.tick() % 400 == 0` 或 tick 0 时记录 `world_hash()`（`session.world_hash()` 即 cadence `@400` 值；tick 0 由 `rehash_now` 初始化）→ trace `Keyframe` + `keyframes += 1`；`metrics()` 增 `world_hash_count = 1 + tick/400`、`next_tick`、`commands_applied`、`population`、`events`。
     - `state_hash()`：返回缓存 `self.cached_state_hash`（每 step 后 `session.state_hash().world_hash` 前 8B 或 `session.state_hash().parts` 混合；**per-tick 全量哈希太慢**：`GameSession::state_hash()` 是 cadence `@50` 缓存，所以 `session.state_hash()` 每 tick 调用是廉价的（tick 非 50 倍数返回旧值）——但那样双实例只能每 50 tick 检测一次分歧；折中：`state_hash()` 返回 `session.state_hash()` 的 tick + world_hash 投影（每 50 tick 刷新），同时在 `compute` 上若 `tick % 50 == 0` 强制 `snapshot`；双跑对照改为“每 tick `StepOutcome`/metrics/events 相等 + 检查点（0/120/240）`world_hash` 相等”——**v0-08 报告 §5 的优化建议**。若担心漏检：可每 tick 比较 `session.state_hash()`（缓存）并每 50 tick 比对新值。
2. `crates/wb_headless/src/scenario_runner.rs`：
   - `driver_capabilities(driver: &str) -> &'static [&'static str]`：`"real" | "sim"` 返回 `REAL_CAPABILITIES = &["powers", "save", "entities", "life", "hash_cadence", "bootstrap", "content", "fauna", "chronicle"]`（`screenshots` 不在 headless 声明，保持 pending；`first-minute` 的 `events_non_empty` 等直接求值）。
   - `CheckObservation` 增 `population: Option<u32>`、`events: Vec<String>`（或复用现有字段），使 `bootstrap_population`（`metric_range` population 1..=100000）与 `powers_used`（`event_count_min` PowerUsed ≥5）可求值。
3. `crates/wb_headless/src/real_scenario.rs`（新，移植 v0-08 分支 `c9acc18` 的 1049 行）：`RealRunSpec`/`RealTimings`/`RealScenarioOutcome`/`run_real_scenario(spec)`；主实例（含 Save/Load）→ `dual_run_eq`（逐 tick `state_hash`/metrics/events/检查点；检查点全量 `world_hash`）→ DA-06 参考跑（过滤 Save/Load 重跑对比终态 32B `world_hash` 与 tick）→ 产物（`metrics.json`/`trace.jsonl`/`events.jsonl`/`events.log`/`summary.txt`/`asserts.txt`/`manifest.json`）两阶段写出。
4. `crates/wb_headless/src/cli.rs`：
   - `scenario`：内置场景用 `include_str!("../scenarios/v0_slice.ron")`/`first-minute.ron`（名字/别名 `v0-slice`/`first_minute`；`--scenario-file` 优先）；`--driver sim|real` → `real_scenario::run_real_scenario`（`--json` 输出 `MetricsReport` 形状；非 JSON 输出摘要 + pending 列表；退出码 0/2）；`--strict` 可选；`--dual`。
   - `validate-content --dir content`（可选，V0-08 提到）：调用 `wb_sim::content::build_bundle_from_dir` 打印诊断并 exit 0/1——可放 T7 末尾或 T9。
5. `crates/wb_headless/src/lib.rs`：`pub mod real_scenario;` 导出；`sim_save.rs` 改走 `WbsvCodec`/`SaveStore` 薄包装（`save_session_bytes(sim)` → `WbsvCodec::new().encode(&SimSessionSaveSource)`，`load_session_bytes` → `decode` + `SimSession::restore_from_loaded` 需 `ContentBundle` → 签名不便：保留 `sim_save` 旧 WSIM 回放给旧测试，新代码一律用 `WbsvCodec`；或给 `sim_save` 增 `save_session_v0(sim) -> Result<Vec<u8>, SimSaveError>`）。
6. `crates/wb_headless/tests/real_scenario.rs`（新，移植 v0-08 的 4 个集成测试）+ `tests/v0_scenarios.rs`（`toy_obs()` 增字段）。

**4 个 PENDING → PASS 的逐项路径（`v0_slice` 19 断言）**：

| 断言 | 当前 PENDING 原因（v0-08） | 变 PASS 所需 | 验收细节 |
|---|---|---|---|
| `bootstrap_population`（`metric_range population 1..=100000`） | 缺 `bootstrap` 能力：main `RealDriver` 的 `Bootstrap` 命令未实现（旧 fixture 64 人在 1024² 240 tick 后 `population=0`） | T3（`SimSession::new_from_bundle` + `BootstrapConfig::from_session_config`）+ T7（`Bootstrap` 命令在 tick 0 重建会话；`metrics.population = session.view()/life alive`）；`REAL_CAPABILITIES` 声明 `bootstrap`,`content`,`entities`,`life` | seed 3271 1024² Fireseed：`population == Σ 3 sites × 4 hh × 2 adults = 24`（`BootstrapConfig` 允许 2–4 sites×3–6 hh，v0_slice 指定 sites=3 households=4 adults=2；若命令行参数被默认范围覆盖则 `∈ [12,48]`）；断言 min 1 max 100000 |
| `births_observed`（`event_count_min event "Birth|birth" ≥1`） | 缺 `bootstrap`,`content`：无火种（无育龄户/存粮）+ `LifeSystem` 的 `LifeEvent::Birth` 未写 `EventLog`/trace | T3（火种开局：`INITIAL_HOUSEHOLD_FOOD=8`、户内 2 成人可生育）+ T4（`ChronicleBridge` 把 `LifeEvent::Birth` → `HistoryEvent`(`EventKind::Birth`) → `StoryState.log`；`RealDriver` 把 `session.chronicle().recent()`/新 `EventView` 的 `category` 映射为 trace event `kind="Birth"`）；`REAL_CAPABILITIES` 声明 `content`,`chronicle` | **风险**：240 tick（1 天）内怀孕周期 `pregnancy_ticks`（`LifeConfig` 默认可能 2400+ ticks）→ 自然出生可能不发生！**缓解**：(a) `RealDriver`/trace 事件源改为 `LifeState.events`（`LifeEvent::Birth` 若 240 tick 内无出生仍为 0）；(b) v0_slice 命令区增加一次 `spawn_person`（已有 `Spawn@0 person×6` ❌ 不产生 Birth）；(c) **校准场景**（推荐，需主进程批准改 `scenarios/v0_slice.ron` 的断言）：把 `births_observed` 改为接受 `Birth` 或 `LifeBirth`/`SettlementFounded` 等，或把 `ticks` 提至 ≥ pregnancy；或 (d) 在 `BootstrapConfig` 的 `household` 里让部分户带婴儿（`InitialFauna` 有 animal Birth？无）。(c) 最小：在 `v0_slice.ron` 增加一条 `CommandSeq(tick: 10, kind: "Power", power: "spawn_person", ...)`? spawn 不是 Birth。**结论**：birth 需要火种 + 怀孕周期；240 tick 内不保证——**T7 验收时若 240 tick 无自然出生，则按 v0-08 报告 §9.3 的“校准阈值/增加事件源（如火种开局为 1–2 户配置孕期/婴儿）”，并在 `V0_ACCEPTANCE` 登记为场景校准而非伪造**；实现上优先保证火种 + chronicle 事件链路，出生判定由 `LifeEvent::Birth` 真事件驱动 |
| `deaths_observed`（`event_count_min event "Death|death" ≥1`） | 同上；且无神力真实伤害（旧占位只写湿度，fire/lightning 不伤人） | T3 + T4 + T6（`PowerRuntime` 的 `fire`/`lightning_storm` 真实伤害实体：`PowerEntity` 的 `hp_q` 扣减/死亡 → `PowerFact`/`HistoryEvent`(`Death`)；或 `LifeState` 自然死亡在 240 tick 内不发生 → 用 fire@24 [520,520] 烧到火种站点附近居民/动物（需确认站点位置与 (520,520) 接近——seed 3271 站点由 `select_fireseed_sites` 决定，T7 可把 fire 落点对准最近站点/或由 `PowerRuntime` `fire` 对动物 `FaunaEntry.hp` 生效 → `FaunaEventKind::Died` → `append_fauna_events` → `HistoryEvent::Death`） | 断言匹配 `Death|death`；至少 1 条（火/闪电致动物或人死，或 `Fauna` 捕食 `Predation` 事件 kind 非 Death？`append_fauna_events` 把 Died/Predation 都映射为 `EventKind::Death` 若实现如此——核对 `fauna/events.rs:264+`）；若 240 tick 内仍 0（动物不在 fire 范围），把 fire@24 的 `center` 改为站点/动物群位置（场景校准） |
| `powers_used`（`event_count_min event "PowerUsed" ≥5`） | 缺 `content` 能力：`REAL_CAPABILITIES` 未声明 `content`/`powers`；且旧地图神力是占位（仅 6 条 `PowerUsed` trace 已由 RealDriver 发出但不声明 content） | T6（真 `PowerRuntime`：6 条合法神力 `fire@24`、`rain@40`、`lightning@56`、`spawn_person@72`、`bless@88`、`heal@104` 全部 Applied 且世界状态真变化 + `PowerUsed` trace 事件由 `Receipt::Applied` 产生；`REAL_CAPABILITIES` 声明 `powers`,`content`）；`PowerRegistry::from_wb_data_defs(&wb_data_defs)` 使 `builtin_id("fire")` 与 `ContentBundle` 的 `PowerDefView.id="fire"` 对应（`PowerId` 映射以 `ContentBundle.power_index` 为准更为严格——`ContentBundle.powers[i].power_id`；`RealDriver` 构造 `PowerOp` 时从 `bundle.powers.iter().find(|p| p.id == name).map(|p| p.power_id)` 取，而不是 `builtin_id`） | 6 条 Applied（`commands_applied=6`）、越界 lightning@112 → `PowerRefused=1`、`PowerUsed` trace ≥5 |

> `first-minute`（13 断言）：同路径——`bootstrap_population`（PASS）、`powers_used`（PASS，2 次 fire/rain）；其余 11 条原已 PASS。

## 3.7 W7 `wb_app`（first-screen + v0-12/v0-10b/v0-14）与 `SimSession`/`GameSession` 桥接

### 7.1 分支整合（先做，T8a/T8b/T8c）

1. **v0-12（T8a）**：在 main tip 建 `feat/v0-12-hud-panels-r2` rebase 或三方合并 `26bab85`。冲突文件预判：`crates/wb_api/src/ui.rs`（v0-12 加 20 `UiAction` 变体与 `PanelId` 等；main 还有 V0-01 之后新增的 `UiAction`——并集并保证 `match` 穷尽）、`wb_app/src/{state.rs, app_shell.rs, screens/mod.rs, session/mod.rs, raster.rs, tour.rs, headless.rs, ui/{i18n,font,mod}.rs}`、`wb_app/src/lib.rs`/`main.rs`。保留 main 的 `UiBackend{render,hit_test}`、`Box<dyn UiBackend>`、`AppSaveMeta`、`SessionControl`、`DET` 读数、`1040/Watershed` 默认、`F5` 统一通道；并入 v0-12 的 `hud/`、`panels/`、`ui/{powers,toast,widgets}.rs`、toast 队列、观察器（用 `sess.life.roster`）、编年史面板（改用 `StoryState.log`/`SimChronicle`）、存档面板、神力选择器（preview-only 待 T6 接 `submit`）。
2. **v0-10b（T8b）**：在 v0-12 之上三方合并 `360bbb5`（或 `feat/i6-real-assets-a1-extra` 先合）；冲突：`app_shell.rs`（`atlas: &'static FirstAtlas` → `art: &'static dyn WorldArt`）、`scene.rs` `build_world_scene(..., art: &dyn WorldArt, tick)`、`raster.rs` `render_world_rt(..., art)`、`screens/mod.rs`（图标按钮）、`ui/font.rs`（`draw_text_atlas`）、`ui/mod.rs`（`DrawOp::Icon`）、`main.rs`（Bevy 图集纹理/布局取 `rt.art().data()`）、`headless.rs`、`tour.rs`（`--shot-set first|v0_10|v0_12`）、`lib.rs`（`--shot-set` + `shot_dir`）、`session/mod.rs`（`WorldData::art_thumbnail` + `walkable` 群系序修复——**注意 v0-10b 说 main 旧 `walkable` 群系序 bug：main 的 `WorldData::walkable` 用 `(8..=25)` 且 `biome != 6`，真实生境序需按 `wb_world::gen::biomes` 内容序（0 rocky_wasteland…）——T8 应直接用 `wb_world` 的 `is_standable_cell` 语义**）；合并后重录 `tests/screenshots/01..10_*.png`（1024 Watershed 默认）与 `v0_10_*.png`，更新 `v0_first_screen_metrics.json`。
3. **v0-14（T8c）**：**拆包**后合入：仅 `wb_app/src/input/**`（6 文件）、`wb_app/src/session/script/**`（3 文件）、`wb_app/tests/input_script.rs`、`wb_app/tests/scripts/{first_minute,v0_flow}.json`、`wb_app/src/lib.rs`/`main.rs` 的脚本 CLI 接线（`--screenshot-script`/`--script-log`）；**不取** `wb_world/*`、`wb_save/*`、`wb_sim/src/command.rs`、`wb_headless/tests/full_stack.rs` 等旧基线文件（若个别必要——如 `wb_save/src/replay.rs` 的 `+147`——由 T7/T2 在 main 上单独评估）。`InputRouter` 与 main 的 `input/mod.rs`（既有 `InputMap`/`keymap`? 160 行）冲突：保留 v0-14 的 `input/{event,state,backend,keymap,router}.rs` 并把 main 的 `input/mod.rs` 导出迁移（`AppKey` 映射表合并）。
4. `wb_api::ui::UiAction` 等新增变体：需同步 `wb_app/src/state.rs::apply_action` 的穷尽 match 与 `screens` 的命中测试；`crates/wb_api/tests/contract_ports.rs` 若对 `UiAction` 有穷尽断言需更新。

### 7.2 会话桥接（T8d：`AppRuntime.session` 从自造 `GameSession` 改为 `Box<dyn wb_api::session::GameSession>`）

**设计（最小侵入、保留 `scene.rs`/`raster.rs`/UI 面板的分层）**：

```rust
// crates/wb_app/src/session/mod.rs（重写为薄桥）
pub struct AppSession {
    pub inner: Box<dyn wb_api::session::GameSession>,   // = SimSession（Box<dyn>）
    pub content: Arc<ContentBundle>,
    pub view: Arc<dyn WorldView>,                        // 只读快照（WorldView::tile / in_rect / entity_ext）
    pub meta: AppSessionMeta,                            // seed/size/style/几时开始/ticks_stepped/累计耗时/centers
    pub last_report: TickReport,
    pub stats: AppTickStats,                             // last_ms/sum/max/ticks/avg
    pub thumb_cache: Option<Vec<[u8;3]>>,                // 懒烘焙缩略图（由 view.tile 生成，按 tick 缓存）
}
impl AppSession {
    pub fn new_bootstrapped(session: Box<dyn GameSession>, content: Arc<ContentBundle>) -> Self;
    pub fn step_tick(&mut self);                         // inner.step_one() + 更新 view + stats + drain events
    pub fn tick(&self) -> u64;  pub fn population(&self) -> u32;  pub fn state_hash(&self) -> u64;
    pub fn save_to(&self, store: &mut FsSaveStore) -> Result<usize, String>; // WbsvCodec::encode(inner.save_source())
    pub fn drain_session_events(&mut self) -> Vec<SessionEvent>;
    pub fn chronicle(&self) -> &dyn ChronicleView;
}
```
- **`WorldView` 视图适配**：`scene::build_world_scene(camera, world: &dyn WorldView, art: &dyn WorldArt, tick: u64)` 与 `raster::render_world_rt(camera, world: &dyn WorldView, art, &scene)`、`bake_thumbnail(view, w, h)`（`wb_render::tiles::bake_thumbnail` 目前签名接受 `&WorldData`？→ 改泛型 `impl WorldView` 或 `&dyn WorldView`，并在 `wb_app` 用 `AppSession::thumbnail()` 缓存 1 px/格；1M 次 `view.tile()` 在缩略图首次烘焙时约 10–20 ms（`SimView::tile` 取 `terrain_snap` Vec 索引，O(1)），缓存在 tick 变化/每 N tick 失效或按需重烘）。
- **`WorldData` 退役/收缩**：保留 `WorldData` 作为 `AppSession` 内部缓存（`WorldView` 实现委托 `self.inner.view()` 或自持 `Arc<Vec<EntityView>>`），避免一次性重写 `scene.rs`/`raster.rs` 的所有 `world.width/height/seed/tile`；最小改动：让 `WorldData` 的 `map: WorldMap` 改为 `source: ViewBacked`（`Arc<dyn WorldView>` + `width/height/seed/size/style/entities`），`impl WorldView for WorldData` 委托 `source.tile()`/`in_rect()`/`entity()`/`entity_ext()`；`walkable(x,y)` 用 `view.tile(Cell::new(x,y,0))` + `wb_world::is_standable` 等价判断（V0-05 `is_standable` 语义）或 `terrain.biome` 陆地集合。这样 `scene.rs`/`raster.rs`/`screens`/`hud` 的 `WorldData` 访问保持编译。
- **观察器（v0-12 `panels/inspector.rs` + `app_shell.rs::build_inspector_vm`）**：从 `sess.life.roster.get(PersonId)` → `session.view().entity_ext(PermId::from_raw(id.raw()), EntityKind::Person)` 取 `EntityExtView{species,action,anim,facing,sex,age_years,needs,health_q12,name_key}`；`moved_this_tick` 用 `EntityExtView.action/anim` 或 `last_report` 的变化；`health_percent/needs` 从 `EntityExtView` 读。**若 v0-12 面板仍直接访问 `life.roster` 字段**（姓名/家/聚落/ID），可在 `AppSession` 暴露 `pub fn person_row(&self, id: PermId) -> Option<PersonRow>`（内部 `SimSession` 下钻 `system_as::<LifeSystem>()` → 仅在 `wb_app` 能 downcast 到 `wb_sim::session::LifeSystem`? `SimSystem::as_any` 返回 `&dyn Any`，`wb_app` 可 `downcast_ref::<wb_sim::session::LifeSystem>()`（`wb_app` 依赖 `wb_sim` 合法）→ `life.state().roster.get(PersonId)`；或新增 `SimSession` 访问器 `person_view(id)`）。V0 允许 `AppSession` 持 `ConcreteSimSession` downcast 辅助（`fn as_sim(&self) -> Option<&SimSession> { self.inner.as_any().downcast_ref() }`，需 `GameSession` 增 `as_any` 默认方法或 `AppSession::inner: SimSession` 具体类型 + `impl GameSession` 转发；**推荐 `AppSession.inner: SimSession` 具体类型**，`step_one` 等是 trait 方法直接可用，且能下钻 `system_as`；只有真正多实现需求时才 `Box<dyn>`）。
- **新世界生成（`LoadJob`）**：`tick_loading` 完成后 `LoadJob::finish()` 得 `GenOutput`；`let state = SessionBuilder::new(BootstrapConfig::from_session_config(&cfg), BootstrapContent::from_bundle(&bundle)).build_from_gen(out)?; let sim = SimSession::from_bootstrapped(state, sim_cfg)?;`（T3 提供 `SimSession::from_gen_bundle(out, &cfg, &bundle)` 一步封装更好）。`AppSession::new_bootstrapped(Box::new(sim), bundle)`；`reastablish_camera_for_world` 的 `centers` 从 `bootstrap_report().sites` 取或 `view().in_radius` 人的重心。
- **读档（LoadWorld）**：`LoadJob::restore_from_file` 的 17 步重演不再需要——改为 `let bytes = std::fs::read(path)` → `WbsvCodec::new().decode(&bytes)` → `SimSessionDriver::restore_session(loaded, content_arc)` → `AppSession::new_bootstrapped(...)`；Loading 屏可保留（解码+恢复 ~几百 ms，用 `restore` 分帧或直接同步并显示 spinner）。**兼容旧档**（`AppSaveMeta` 的 `SaveBuilder` 最小档）可保留 `LoadJob::restore_from_file` 路径并检测 `saved.sections` 是否含真段（含 `SUB_16F`）→ 否则走旧重演（V0 过渡，登记弃用）。
- **TickClock**：`AppRuntime.clock: wb_api::session::TickClock`（删除 `wb_app/src/session/tick_clock.rs` 重复实现；`advance_realtime(dt)` 改为 `let due = self.clock.plan((dt*1e6) as u64)`（`TickClock::plan(real_dt_us) -> u32`，`wb_api/session.rs:576`），循环 `step_ticks(due)`；`set_speed/set_paused/request_step` 同时镜像到 `session.set_speed/set_paused/request_step`）。
- **神力（v0-12 `panels/power_picker.rs` + 光标预览 + `click_world`）**：工具选择 → `Command { seq: session.next_command_seq(), commit_tick: Tick::new(session.tick()), issuer: Issuer::Local, kind: CommandKind::Power(PowerOp{power: PowerId(bundle.powers[i].power_id.0), center: cell, radius, strength, aim: Point, params: [PARAM_USE_DEFAULT;4]}) }` → `let receipt = session.submit(cmd)`；toast/回执来自 `Receipt` 或下一 tick `TickReport.events`（`SessionEvent::PowerUsed/PowerRefused`）；预览圈：`wb_api::power::PowerHandler::preview(&sim, view, &op)`（`SimSession::preview`）→ `PowerPreview{bbox,hit_circle,affected_est,legal,refuse}` 渲染；神力清单：`bundle.powers`（`PowerDefView{power_id,id,name_key,kind,default_radius,max_radius,...}`）而不是 v0-12 的硬编码 12 项表（`ui/powers.rs`：保留为无内容包时的 fallback，有 bundle 时用内容包，名称 `LocBundle.get(name_key)`）。
- **编年史面板（v0-12 `panels/chronicle.rs`）**：数据源从 `sess.story.log` 改为 `session.chronicle()`（`ChronicleView`：`recent(limit)`/`entries(kind,limit)`/`person_timeline(id)`/`story_cards()`/`event(id)`）；v0-12 的 `collect_rows` 适配 `EventView/ChronicleRowView`；过滤/滚动/定位沿用；`LOCATE` 用 `EventView.cell`。toast 来源：`SessionEvent::Chronicle{id,tick,category,importance}`。
- **存读档面板（v0-12 `panels/save_load.rs`）**：`SaveStore`（`FsSaveStore::open(saves_dir)`）槽位列表/元数据 `WbsvCodec::new().peek(&bytes)` / `summarize(&bytes)`（`SaveMetaView{seed,tick,size,style,population,content_hash,...}`）；SAVE → `save_to(store)`（`WbsvCodec::encode(inner.save_source())`）；LOAD → `restore_session`；自动存档：`AUTO_SAVE` 时间轮到期 → `TickReport.events` 的 `SessionEvent::Notice{code:1}` → `AppRuntime` 触发存 `autosave` 槽。
- **渲染实体（`scene.rs`/`main.rs`）**：`view().in_rect(visible_min, visible_max)` 或 `SimView.entities`（人 `EntityKind::Person` + 动物 `EntityKind::Agent`）；`entity_ext` 取 `species/anim/facing/action` → `WorldArt::entity(species, anim, frame)`（v0-10b 的 `ArtBank` 45 物种动画：idle/walk/hurt/dead；人 `icon_spawn_person` 回退）；HP 条/选中环用 `EntityExtView`。
- **`app_shell.rs::snapshot_metrics`**：字段 `ticks_stepped` → `session.tick() - start_tick`（或 `AppSession.stats.ticks`）；`state_hash` → `u64::from_le_bytes(world_hash[..8])` 或 `session.state_hash().parts` 混合（指标口径标注）；`population` → `inner` 的 `LifeSystem` 存活数；`story_events` → `session.chronicle().entries(0, 1)`/log 计数（`ChronicleView` 无 len → 用 `recent(usize::MAX).len()` 或 `SimSession::event_count()`）；`treasury_q12/food_stock` → downcast `SimSession::econ_state()`；`ai_decisions` → `ai_state().stats.utility_evals`；`content_hash` → `session.config().content_hash`。
- **`wb_app::session::bridge::SessionPort`**：保留为测试用；`SessionBridge` 可改为持有 `Box<dyn GameSession>`（可选），删除 `impl SessionPort for GameSession`（旧结构体退役）。

**验收（T8）**：
- `cargo test -p wb_app --lib`（v0-12 的 71 + v0-10b + v0-14 的 input_script 等全部适配后通过）。
- `cargo run -p wb_app -- --headless --size 512 --seed 3271 --ticks 60 --screenshot-dir out/shots --metrics out/m.json`：产出世界截图（含实体）；`m.json.population > 0`、`m.json.tick >= 60`、`state_hash != 0`。
- `wb_app --headless --shot-set v0_10`：9 张真实资产截图，PNG 非空（`tests/screenshots/v0_10_*.png` 重录）。
- `wb_app --screenshot-script tests/scripts/v0_flow.json`（v0-14）：全流程截图 + `--script-log` JSONL；Bevy 路径 `cargo run -p wb_app --features bevy_view -- --auto-start --frames 120` 日志 `tick>0`。
- 存读档闭环：`headless` 或 `--script` 中 生成→step 60→save(`slot1`)→重新加载→load(`slot1`)→step 60，终态 `world_hash` 与连续跑一致（app 级 DA-06）。

## 3.8 W8 本地化：`Loaded.loc` / `LocBundle` → `wb_app` I18n

1. **`wb_sim::content`（T3 顺带）**：新增
   ```rust
   /// 同时返回内容包与本地化表（来源：ContentSource::read 的 ContentFiles 中 lang/**.ron）。
   pub fn build_bundle_with_loc(source: &dyn ContentSource) -> Result<(ContentBundle, wb_data::loc::LocBundle), ContentError>;
   pub fn load_loc_from_files(files: &ContentFiles) -> wb_data::loc::LocBundle; // 对 classify == lang 的条目 parse_loc_file
   pub use wb_data::loc::{DEFAULT_LOCALE, EN_LOCALE, LocBundle, LocTable, load_lang_dir};
   ```
   或 `wb_app` 直接依赖 `wb_data`（D44 已允许）调用 `wb_data::load_sources(&source_set_from_files(&files)).loc` / `wb_data::load_lang_dir(Path::new("content/lang"))`。**推荐前者**（`wb_sim::content` 已 re-export `wb_data::source`，再 re-export `loc` 即可，wb_app 无需直接依赖 wb_data）。
   - 注意 `content/lang/{zh_cn,en}.ron` 的 `loc` 是否被 `DirContentSource::read` 读取：`wb_data::read_dir`/`DirContentSource` 读 `content/**` 全部 `.ron`（`lang/` 在 `classify_content_path` 归类为 `PathBucket` 扩展示意；`load.rs:920` 调 `parse_loc_file`）；确认 `ContentFiles` 包含 `lang/zh_cn.ron`（`classify_content_path` 是否收 `lang`？若 `DirContentSource` 只读白名单目录，需加 `lang/`；检查 `wb_data/src/source.rs` `classify_content_path` 并补 `lang` bucket；否则用 `load_lang_dir` 独立读盘）。
2. **`wb_app::ui::i18n`（T8）**：
   - 保留 v0-12 的 `Lang { En, Zh }` 与静态表（作为无 `LocBundle` 时 fallback / 编译期常量），新增:
   ```rust
   pub struct I18n { bundle: Option<LocBundle>, lang: Lang }
   impl I18n {
       pub fn new() -> Self;
       pub fn load_from_bundle(&mut self, bundle: LocBundle);
       pub fn set_lang(&mut self, lang: Lang);
       pub fn locale(&self) -> &'static str { match self.lang { Lang::En => "en", Lang::Zh => "zh_cn" } }
       /// 解析顺序：LocBundle.get(key, locale) → LocBundle.get(key, DEFAULT_LOCALE) → 静态表 t(lang,key) → key
       pub fn text<'a>(&'a self, key: &'a str) -> &'a str;
       pub fn display_name(&self, name_key: &str) -> Option<&str>; // LocBundle.display_name / key 直查
   }
   ```
   - `AppRuntime` 持 `i18n: I18n`（`new` 时加载 `bundle_with_loc.loc`；`--lang zh_cn|en` CLI 可选）；把 `ui_state()` 构造 VM 时所有 `t("...")`/`tr(...)` 调用改为 `self.i18n.text(...)`（v0-12 的 `WorldHudVm`/`PanelsVm`/`InspectorVm` 字符串在 `ui_state` 里已生成——改为传 `&I18n` 进去或用 `I18n::text` 返回 `&str` 拷贝成 `String`）。
   - 内容名：`PowerDefView.name_key`、`SpeciesView.name_key`、`BiomeView.name_key`（`LocaleKey` → `&str`）通过 `i18n.display_name(key)` 显示；缺省回退 `LocBundle` 的 `power.<id>.name`/`species.<id>.name` 派生键（`wb_api` 注释：name_key 空串时派生 `power.<id>.name`）。
   - 字体：中文显示需 CJK 字体（v0-12 提到 D46 `assets/fonts` 回退钩子；若无 CJK 像素字，`Lang::Zh` 文案在 5×7 字库下会显示 `?`——V0 允许“语言切换保留但中文渲染待 D46”，或 T8 检查 `assets/fonts/`/`ui/font.rs` 的 `cjk_font_available()`）。
3. **验收（T8）**：`wb_app` lib 测试：`I18n::text("menu.title")` 在 `zh_cn` 返回 `LocBundle` 中文串、缺键回退静态表、缺 locale 回退 `zh_cn`；`--lang en`/`zh_cn` 截图（`--headless --screenshot`）文案不同且非 `?`（ASCII 键）；`cargo test -p wb_data` loc 测试保持通过。

## 3.9 W9 性能：StateHash cadence 与 `StateHashCache` / `perf/sim-tick-spike`

- **合 `perf/sim-tick-spike@f9b6eb1`**（在 simroot 之后手工并集 `host.rs`）：`TerrainDigestCache { width, height, revisions: Vec<u64>, digest: [u8;32] }`，`SimSession.terrain_cache: Mutex<TerrainDigestCache>`，`cached_terrain_digest()` 以 `world.chunks().iter().map(|c| c.revision())` 精确命中；`compute_state_hash` 用 `cached_terrain_digest()` 替代 `with_world(terrain_digest)`。合并后需确认 simroot 的 `terrain_snap` 与 `terrain_digest` 一致：`terrain_digest(world)` 读 `cells_row_major()`（热层），缓存命中条件为块 revision 不变（任何 `set_*`/`write_cell` 都 bump revision）；`clear_all_dirty`/`wake` 不改 revision（perf 分支注释）。
- **restore 后缓存**：`restore_from_loaded`/`restore_from_bytes` 构造新 `SimSession` → `terrain_cache` 默认空 → 首次哈希重算；OK。
- **cadence 语义（T9）**：
  - `refresh_cadence`：tick 为 50 倍数刷新 `state_hash`（其中 `world_hash` 字段与 `compute_state_hash` 一起算）；tick 为 400 倍数刷新 `world_hash`；`@50` 的 `compute_state_hash` 若采用 WBH2 需全图 `world_layer_hash`（`wb_world::hash` 逐块）→ 即使有 `TerrainDigestCache`，`world_layer_hash` 与 `terrain_digest` 是不同算法（`terrain_digest` 是 `WB-SIM-WORLD-v1` 内部 digest）→ **优化**：`cached_terrain_digest` 可同时缓存 `world_layer_hash`（同 key 同失效），或 `SimSession::compute_state_hash` 的 `terrain` 部分直接复用 `wb_world::hash::chunk_world_hash/chunk_state_hash` 按块缓存（**V0 简化**：`@50` 只刷新 `parts`（子系统 state_hash 便宜）+ 缓存的地形 digest；`@400`/`world_hash()` 才调用 `compose_world_hash`；`state_hash().world_hash` 在 `@50` 若非 400 倍数可填缓存地形+parts 的轻量合成（不要求等于 `world_hash()`）；契约仅要求“检查点（400 倍数/存档）相等”）。
  - `RealDriver::state_hash()`：返回 `cached_state_hash`（每 step 后 `session.state_hash()` 投影；`GameSession::state_hash()` 本身是缓存）；`dual_run_eq` 逐 tick 对照此值 + 检查点（tick 0/120/240）对照 `world_hash()`（`[u8;32]` 全量）。这会把 v0-08 报告的 480 次全量哈希缩到 6 次 → 双跑时间从 ~57 s 降至 ~3–5 s。
  - 预算核对：`verify_v0` `LIMITS.step_p95_ms_1024=4.0`、`p99=8.0`；合 simroot（weather+fauna 每 tick 步进）后实测 `wb_headless longrun --driver auto --size 1024 --ticks 2000` 的 `step_ms p95/p99`；若 p99 超 8 ms，检查 `StateHash@50`/`@400` 尖峰是否被 `TerrainDigestCache` 消除（tick 50/100/… 的 `compute_state_hash` 若仍全图 BLAKE3 → 需缓存 terrain digest + 只在 400 做 `compose`）。
- **验收（T9）**：`cargo test -p wb_sim --test session_root`（含 perf 分支的 cache-hit/invalidation 测试）、`cargo test -p wb_headless --test longrun`；`wb_headless longrun --driver auto --size 1024 --ticks 2000 --out out/longrun`（`gate_eligible=true`，PASS/WARN，`longrun_report.json` 生成）；`bash scripts/verify_v0` 全阶段（A–G）复跑。


---

## 4. 依赖顺序与并行切分

### 4.1 必须先合 / 先做的顺序（串行门）

| 序 | 动作 | 说明 |
|---|---|---|
| M0 | 完成当前工作树中的 `feat/i6-powers-handlers` 合并（主进程在飞） | 合入后确认 `git ls-tree main crates/wb_sim/src/powers/mod.rs` 存在、`wb_api/power.rs` 为扩展版（836 行级）、`wb_api/command.rs` 含 15 变体；`cargo test --workspace --locked` 绿；`wb_sim::session::save::{put_command,get_command}` 扩展后才可存档非 Power 命令（可作为 T6 一部分） |
| M1 | 合 `fix/simroot-p1-fix @ 43840ed` | 已 0 behind；如与 powers 合并冲突（`wb_sim/src/lib.rs` 导出、`session/host.rs`/`tick.rs`/`systems.rs`/`ports.rs` 的 `PowerHandler`/`apply_command` 签名），以并集为准：保留 simroot 的 `GameSession/SessionSaveSource/SimSessionDriver/WeatherSystem/chronicle/session_events/drain_due_into/terrain_snap` + powers 的 `PowerRuntime` 注册（T6 才接，不在合并时强接） |
| M2 | 并 `perf/sim-tick-spike @ f9b6eb1` 到 `host.rs`（手工并集 `TerrainDigestCache`） | 验证 `compute_state_hash` 输出与合并前逐字节一致（perf 分支测试） |
| M3 | 合 `feat/v0-12-hud-panels @ 26bab85`（T8a 前置） | 在 M1/M2 之后建 rebase 分支；解 7 文件冲突 |
| M4 | 合 `feat/v0-10b-assets-bind @ 360bbb5`（T8b 前置） | 在 M3 之上；重录截图 |
| M5 | 拆包合 `feat/v0-14-input-script @ 6257bd1` 的 app 部分（T8c 前置） | 只取 `wb_app/src/input/**`、`session/script/**`、CLI/测试；非 app 文件裁掉 |

> 介绍：M0/M1/M2 是**核心三合**；M3–M5 是 **app 三合**。M1 与 M0 冲突面在 `wb_sim/session`，由主进程 merge runner 或 T6/T2 任务的起点处理。`feat/v0-08-slice-run` **不直接合**；`feat/i6-realdriver`/`feat/v0-16-verify-scaffold` **废弃**；`feat/i6-eco` **V1 再议**。

### 4.2 实现子任务卡（9 个；可并行 6–10 个槽位）

#### T1 · 段编码单源下沉 `wb_api::save::seg`（可立即开工，与 M0–M2 并行）
- **目标**：把 `wb_save::session_io` 中的段 5–18 记录类型与编解码移至 `wb_api::save::seg`；`wb_save` `pub use` 保持兼容；新增 `roster_bytes`/`facts_bytes` canonical builder；`EventRecord` 迁入并 re-export；`LoadError/InvalidKind` 一并上移或提供 `SegError`。
- **文件**：`crates/wb_api/src/save.rs`（+ `save/seg.rs` 新，约 1,200 行搬移）、`crates/wb_save/src/session_io.rs`（删重复，`pub use`）、`crates/wb_save/src/session_io/{state.rs,store.rs}`（路径适配）、`crates/wb_save/src/entities.rs`（`EventRecord` re-export）、`crates/wb_save/src/error.rs`（可选 re-export）、`crates/wb_api/src/lib.rs`（导出 `save::seg`）。
- **接口**：`wb_api::save::seg::{PersonRecord, LifeSection, KinEdge, JobsSection, EcoSection, WeatherSection, WorldSection, GenMeta, EventRecord, encode_facts, decode_facts, roster_bytes, facts_bytes, ...}`；`wb_api::save::SessionSaveSource` 不变。
- **验收**：`cargo test -p wb_api`（seg 单测）；`cargo test -p wb_save --test session_roundtrip`、`cargo test -p wb_save` 全绿；新增 `crates/wb_save/tests/seg_compat.rs`（原 `session_io` 测试所用字节金值与 seg 输出逐字节相同）；`cargo test --workspace --locked`；`bash scripts/check_deps_gate.sh`（wb_api 仍只依赖 wb_core）。
- **依赖**：无（可立即起）。
- **规模**：L（1,500–2,000 行搬移 + 适配，机械为主，1 个子进程 1 轮）。

#### T2 · `SimSession` 真实段存档/恢复 + `WBH2` world_hash（依赖 T1 + M1）
- **目标**：`SessionSaveSource for SimSession` 写段 5/6/7/8/11/14/16(16B/16C/16E/16F/16G/16H)/18（或 `terrain()` 回退）；`restore_from_loaded(loaded, bundle)` 重建；`world_hash()` 改 `compose_world_hash`（`WBH2`）；`SimSessionDriver::restore_session` 改走 `restore_from_loaded`；保留旧 `restore_from_bytes` 给旧测试。
- **文件**：`crates/wb_sim/src/session/{ports.rs, save_v0.rs(新), restore.rs(新), host.rs, save.rs}`、`crates/wb_sim/src/session/systems.rs`（各系统 `encode_state/decode_state` 补全：`LifeSystem` 用段 7/8 编码，`EconSystem`/`AiSystem`/`StorySystem`/`PoliSystem` 序列化；`SimSystem` trait 已有 `encode_state/decode_state` 钩子）、`crates/wb_world/src/save_plane.rs`（新：`world_from_hot_plane`/`terrain_plane_from_world`，若 T1 未下沉地形）、`crates/wb_sim/src/wx/{weather,hazard}.rs`（`save_view`/`from_section`）。
- **接口**：`SimSession::restore_from_loaded(&LoadedSession, &ContentBundle) -> Result<SimSession, SessionError>`；`SimSession::canon_world_hash(&self) -> [u8;32]`；`SimSession::highwater13(&self) -> [u64;13]`；`SimSession::write_v0_sections(&self, out) -> Result<(), SaveError>`。
- **验收**：`crates/wb_sim/tests/save_v0_roundtrip.rs`（见 W2 验收）；`crates/wb_headless/tests/session_codec_roundtrip.rs` 更新；`cargo test -p wb_sim --test session_root --test bootstrap`；`cargo test -p wb_headless --test sim_driver`；1024² 存档 ≤ 8 MiB。
- **依赖**：T1、M1（simroot 的 `ports.rs`/`session_config`/字段必须在位）。
- **规模**：L–XL（~1,200–1,800 行；最大风险在子系统 state_hash 全字段恢复，见 R2）。

#### T3 · 内容包/火种开局 `SessionDriver` 接线（依赖 M1；可与 T2 并行）
- **目标**：`SimSession::new_from_bundle` / `new_from_bundle_with(boot_cfg)`；`SimSessionDriver::{new_session, new_session_with_bundle}` 生产实现；`BootstrapConfig::from_session_config`、`BootstrapContent::from_bundle`；`from_bootstrapped` 取 `bundle.data_hash/rule_hash`、`apply_content_templates`、`WorldCreated` 入账（与 T4 协调）；`wb_sim::content::{build_bundle_with_loc, load_loc_from_files, re-export loc}`；`SessionEvent::WorldCreated` 进 `session_events`；`mode` 驱动 `BootstrapMode`。
- **文件**：`crates/wb_sim/src/session/{ports.rs, host.rs, bootstrap.rs}`、`crates/wb_sim/src/content/mod.rs`、`crates/wb_sim/src/session/systems.rs`（`from_bootstrapped` 注册系统顺序/`sort_systems`）。
- **验收**：`crates/wb_sim/tests/session_driver.rs`（W1 验收）；`cargo test -p wb_sim --test content_bundle --test bootstrap --test session_root`；`wb_headless/tests/sim_driver.rs` 回归。
- **依赖**：M1（simroot）；与 T2 共享 `ports.rs`（不同函数，弱冲突，建议 T2 与 T3 同一 worktree 先后或同子进程两阶段——若并行，先各自小改 `ports.rs` 由合并方并集）。
- **规模**：M–L（~500–800 行 + 测试）。

#### T4 · 编年史生产者 + Fauna/Weather 事件桥（依赖 T3；可在 T3 接口冻结后并行启动）
- **目标**：`SimSession::step` 末尾 `ChronicleBridge`（`ChronicleRecorder` + 游标）：LifeEvent→`StoryState.log`（`record_life_event`）；FaunaEvent→`append_fauna_events`；Power receipt→`record_power_used/refused` + `SessionEvent::PowerUsed/PowerRefused`；Weather/Hazard diff→`record_weather_change/started/ended`（`wx` 加事件 drain）；`WorldCreated`→`record_world_created`；`chronicle.ingest_story(story)` 在生产者之后；`apply_content_templates`（T3 已调）；`EmptyChronicle` 处理无 story 情况。
- **文件**：`crates/wb_sim/src/session/{tick.rs, host.rs, systems.rs}`、`crates/wb_sim/src/chronicle/recorder.rs`（如需签名适配：`record_power_used` 参数、`record_weather_change` 等）、`crates/wb_sim/src/wx/{weather,hazard}.rs`（事件/上一帧 diff）、`crates/wb_sim/src/story/event.rs`（如需 `EventLog::iter_from(EventId)` 或 `len`）。
- **验收**：`crates/wb_sim/tests/chronicle_session.rs`（W3 验收）；`cargo test -p wb_sim --test chronicle_feed` 保持绿；`cargo test -p wb_sim --test session_root`。
- **依赖**：T3（WorldCreated/模板）、M1（SimChronicle 已在 simroot）。
- **规模**：M（~400–700 行）。

#### T5 · FaunaSystem 进 SimSession + 存档/视图/事件（依赖 T2、T3、T4 的接口）
- **目标**：`from_bootstrapped` 注册 `FaunaSystem`（`fauna_system_from_initial_fauna`）；`FaunaSystem` 加 `as_any/as_any_mut/encode_state/decode_state/from_state`；`FaunaState::{encode_snapshot, decode_snapshot}`；`SimView::entity_ext`（人 `human_ext_view`、动物 `fauna_ext_view`）+ `ext_entities` 收集；`FaunaEvent` 进入 T4 的 ChronicleBridge；`PartsHash.elements` 映射 `"fauna"`；`FaunaSystem` 在 `from_world_inner`/`new`（非 bootstrap 路径）不默认注册（保持旧行为）或按 `enable_builtin_systems` 注册空 `FaunaSystem`（推荐：非 bootstrap 路径注册空 `FaunaSystem`，使系统表一致）。
- **文件**：`crates/wb_sim/src/fauna/{system.rs, state.rs, view.rs}`、`crates/wb_sim/src/session/{host.rs, view_source.rs, tick.rs, ports.rs}`、`crates/wb_sim/tests/fauna_session.rs`（新）。
- **验收**：240 tick 内 `view().in_rect(全图)` 含 `EntityKind::Agent` 动物实体；`entity_ext(fauna_perm, EntityKind::Agent)` 返回 `EntityExtView{species,anim,action}`；save@120→load 后动物数量/`state_hash` 一致；`cargo test -p wb_sim --test behaviors`（V0-06 既有）保持绿。
- **依赖**：T2（存档段）、T3（bootstrap）、T4（事件入账）。
- **规模**：M（~400–600 行）。

#### T6 · PowerRuntime 接入 SimSession（阶段 1 + PowerSystem）（依赖 M0 完成后；可与 T2–T5 并行，但 `tick.rs`/`host.rs` 会与 T2/T3/T4/T5 冲突，建议同批合并）
- **目标**：借用化 `PowerRuntime`（去 `map/edit/story` 所有权）；`PowerSystem` SimSystem 包装（Cycle order 50：`advance_tick`、`state_hash`、`snapshot_entities`、`encode/decode_state`）；`run_command_phase` 走 `PowerRegistry`/handlers 真效果；`SimSession::PowerHandler::{preview, resolve}` 委托；`CommandKind` 扩展编码（`session/save.rs::put_command/get_command`）；`PowerState`（冷却/充能/favor）入 `PowerState` 存档子区；`PowerRegistry` 从 `ContentBundle.powers` 构建（`PowerId` ↔ `PowerDefView.power_id`）；`fx`→`FxEvent`；`SessionEvent::{PowerUsed,PowerRefused}`；`pending_chronicle_power` 交 T4；`SimControl`（Undo；Pause/Step/Speed 在 `submit` 拒绝并提示用会话控制）。
- **文件**：`crates/wb_sim/src/powers/{runtime.rs, state.rs, registry.rs, handlers.rs, mod.rs, tests.rs}`、`crates/wb_sim/src/session/{tick.rs, systems.rs, host.rs, ports.rs, save.rs}`、`crates/wb_api/src/command.rs`（如仍缺变体或 `PowerOp` 辅助）。
- **验收**：`crates/wb_sim/tests/powers_session.rs`（W4 验收）；`cargo test -p wb_sim --lib powers`；`cargo test -p wb_headless --test powers_world_hash`；`cargo test -p wb_net` 回归。
- **依赖**：M0（powers 合入 main）；与 T5 对 `systems.rs` 的 `register` 表并集。
- **规模**：L–XL（借用化重构 ~800–1,200 行改动 + 测试适配）。

#### T7 · `wb_headless` RealDriver/real_scenario 收编（依赖 T2、T3、T5、T6；需 T4 供 births/deaths）
- **目标**：`RealDriver` 改持 `Box<dyn GameSession>`（或具体 `SimSession` + trait 转发）+ `SimSessionDriver` + `ContentBundle` + `WbsvCodec`/`FsSaveStore`；`Bootstrap/Spawn/Save/Load/Keyframe` 命令；`REAL_CAPABILITIES` 完整；`real_scenario.rs` 移植（rebase v0-08 分支）；`cli.rs` 内置 `v0_slice`/`first-minute`、`--driver sim|real` 分派、`--json/--strict/--dual`；`scenario_runner.rs` 求值；`tests/real_scenario.rs`。
- **文件**：`crates/wb_headless/src/{real_driver.rs, real_scenario.rs(新), scenario_runner.rs, cli.rs, runner.rs, lib.rs, sim_save.rs}`、`crates/wb_headless/scenarios/`（不改）、`crates/wb_headless/tests/{real_scenario.rs(新), v0_scenarios.rs, sim_driver.rs}`。
- **验收**：`wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` → exit 0，`asserts.txt` **19/19 PASS, 0 FAIL, 0 PENDING**（若 `births_observed` 需场景校准，按 W6 说明登记）；`wb_headless scenario first-minute --seed 3271 --size 512 --driver sim --out out/fm --json` → 13/13 PASS；`wb_headless scenario v0_slice ... --strict` exit 0；`cargo test -p wb_headless --test real_scenario --test sim_driver --test v0_scenarios --test cli`。
- **依赖**：T2（真存档）、T3（bootstrap）、T4（chronicle 事件）、T5（fauna 出生/死亡）、T6（powers）。
- **规模**：L（移植 1,049 行 + 适配 ~300 行 + 测试 400 行）。

#### T8 · `wb_app`：分支三合 + 会话桥 + i18n（依赖 M3–M5；T8d 依赖 T2/T3/T5/T6）
- 可拆 4 个子工作（同一序列，或 T8a/T8b/T8c 串行 + T8d 并行）：
  - **T8a**（合 v0-12，冲突并集）：`wb_api/src/ui.rs` + `wb_app/{hud,panels,ui/{i18n,powers,toast,widgets},state,app_shell,screens/mod,raster,tour,headless,session/mod,lib,main}.rs`；验收 `cargo test -p wb_app --lib` ≥71 通过、`--screenshot-script hud`（v0-12 版）7 图。
  - **T8b**（合 v0-10b，重录截图）：`wb_app/src/{assets.rs(新),atlas.rs,scene.rs,raster.rs,screens/mod.rs,session/mod.rs,ui/font.rs,ui/mod.rs,tour.rs,main.rs,headless.rs,lib.rs}`；验收 `--headless --shot-set v0_10` 9 图 + `01..10` 重录一致（双跑逐字节）。
  - **T8c**（拆包合 v0-14）：`wb_app/src/input/**`、`wb_app/src/session/script/**`、`lib.rs`/`main.rs` 脚本 CLI、`tests/input_script.rs`；验收 `cargo test -p wb_app --test input_script`。
  - **T8d**（会话桥 + i18n）：`wb_app/src/session/mod.rs`（`AppSession` + 退役自造 `GameSession`）、`app_shell.rs`（`session: Option<AppSession>`、`build_world_scene` 用 `&WorldData` 委托 `WorldView`、观察器/编年史/存读档/神力面板改数据源）、`state.rs`（`TickClock` 用 wb_api 版）、`ui/i18n.rs`（`I18n` + `LocBundle`）、`screens/mod.rs`/`panels/*` 文案改 `I18n::text`、`scene.rs`/`raster.rs`（`WorldData` 视图化）、`main.rs`（实体渲染用 `entity_ext` + `WorldArt::entity`）；验收见 W7/W8 验收 + `cargo test --workspace --locked`。
- **依赖**：M3/M4/M5（合并）+ T2/T3/T5/T6（桥）；T8d 与 T7 可并行（都依赖 sim 侧，但文件不重叠：wb_app vs wb_headless）。
- **规模**：T8a M、T8b M、T8c S–M、T8d L–XL（~1,000–1,500 行改动，跨 12–15 文件）。

#### T9 · 性能与验收收口（依赖 T7 + T8 + M2）
- **目标**：合并 perf 并集验证；`RealDriver::state_hash` 缓存与 dual 检查点策略；`SimSession::step` 后 `state_hash` cadence 复核（50/400）；`wb_app --soak <secs> --metrics <out>`（若有：简单循环 `advance_realtime`/`step_one` 采样 FPS/step_ms/RSS/tick 欠账，输出 JSON，与 `scripts/soak.mjs` 字段对齐）或让 `verify_v0` 阶段 F 直接走 `wb_headless longrun`（需与 `scripts/verify_v0.mjs` 同步）；`tests/screenshots/v0/` 10 张基线（`--shot-set v0`/`--screenshot-script v0`）与 `verify_v0` 阶段 E 对齐；`verify_v0` 阶段 B/C/D/G 全绿与阈值校准；更新 `V0_ACCEPTANCE_CHECKLIST.md`（由主进程或验收子进程）。
- **文件**：`crates/wb_sim/src/session/host.rs`、`crates/wb_headless/src/{real_driver.rs, longrun.rs}`、`crates/wb_app/src/{lib.rs, main.rs, metrics.rs, tour.rs, headless.rs}`（`--soak`、`--auto-start`）、`scripts/{verify_v0.mjs, soak.mjs}`、`tests/screenshots/v0/*.png`。
- **验收**：`bash scripts/verify_v0 --quick`（或 `node scripts/verify_v0.mjs --quick`）；`wb_headless longrun --driver auto --size 1024 --ticks 2000 --out out/longrun` `gate_eligible=true` 且 P95 ≤ 4 ms / P99 ≤ 8 ms（或登记差距）；双跑 `dual_deterministic` 总耗时 < 10 s；`cargo test --workspace --locked`。
- **依赖**：T7、T8（以及 M2）。
- **规模**：M（~300–600 行 + 基线重录）。

### 4.3 并行波次（32 槽位参考）

| 波 | 并行任务 | 先决 |
|---|---|---|
| 波 0（立即） | T1（seg 下沉）；T6 的“借用化重构 design+Draft”（在 `feat/i6-powers-handlers` 基线上独立 worktree 做 `PowerRuntime` 去嵌入 `WorldMap` 的纯重构，不依赖合并完成） | 无 / M0 分支基线 |
| 波 1（M0/M1/M2 合入后） | T2（save/restore）、T3（driver/content/bootstrap）、T4（chronicle producers，T3 冻结接口后）、T5（fauna，T2/T3 冻结接口后） | M0、M1、M2 |
| 波 2 | T6 收尾（合入 main 后 `PowerSystem` 接线）；T8a/T8b/T8c（app 三合，串行链）；T7 起步（等 T2/T3/T5/T6 的接口冻结后移植 real_scenario） | T1–T5 接口；M3–M5 |
| 波 3 | T8d（app 桥 + i18n）；T9（性能/验收） | T2/T3/T5/T6/T7 |

---

## 5. 验收与风险

### 5.1 每组件验收命令 / 断言

| 组件 | 命令 | 关键断言 |
|---|---|---|
| wb_api / seg（T1） | `cargo test -p wb_api -p wb_save --locked`；`bash scripts/check_deps_gate.sh` | 字节金值一致；wb_api 仅依赖 wb_core；`session_roundtrip` 全绿 |
| SimSession 端口（M1） | `cargo test -p wb_sim --test session_root --test bootstrap`；`cargo test -p wb_headless --test session_codec_roundtrip` | `GameSession` trait 对象可调用（`Box<dyn GameSession>`）；`WbsvCodec::encode(&sim)` 成功；`session_codec_roundtrip` 绿 |
| 存档/恢复（T2） | `cargo test -p wb_sim --test save_v0_roundtrip`；`cargo test -p wb_save --test session_roundtrip` | save@N→load→continue 400 tick 终态 `world_hash` 逐字节等连续跑；1 字节损坏拒载；段 {5,6,7,8,11,14,16,18} 存在；`save_bytes ≤ 8 MiB@1024²`；`world_hash` 为 `WBH2` 域（`&hash[..4] == b"WBH2"`? `compose_world_hash` 输出是最终 digest，不含 tag 前缀——用 `wb_world::hash::compose_world_hash` 同参对照） |
| 内容/bootstrap（T3） | `cargo test -p wb_sim --test session_driver --test content_bundle --test bootstrap` | seed 3271 1024²：2–4 站点、3–6 户/处、2 成人/户；`content_hash == bundle.data_hash`；`rule_hash == bundle.rule_hash`；Blank：0 人；全海 Err；双跑同 `state_hash` |
| 编年史（T4） | `cargo test -p wb_sim --test chronicle_session --test chronicle_feed` | 600 tick 后 `chronicle().recent()` 非空且含创世/人生/神力/天气类别；`entries(3)` 含出生/死亡；`person_timeline` 非空；确定性双跑一致；chronicle 不入 `world_hash` |
| Fauna（T5） | `cargo test -p wb_sim --test fauna_session --test behaviors` | 240 tick 后动物实体可见（`world_view().in_rect` 有 Agent）；`entity_ext` 返回 `EntityExtView`；save/load 动物数一致；`EventLog` 含动物 Born/Died/Predation |
| Powers（T6） | `cargo test -p wb_sim --test powers_session`；`cargo test -p wb_headless --test powers_world_hash` | 6 神力：合法 Applied+world 变化+PowerUsed；越界 Refused(OutOfBounds)+PowerRefused；preview 与 apply 一致；冷却与读档保持；双跑 `state_hash` 一致；`powers/tests.rs` 全绿 |
| Headless（T7） | `cargo run -p wb_headless -- scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json`；`--strict` 同命令；`first-minute` 同 | `v0_slice` 19/19 PASS（0 FAIL/0 PENDING）；`first-minute` 13/13 PASS；`metrics.json` 必填字段校验通过；双跑 hash 一致；DA-06（save@120→load@121→240 vs 连续跑 `world_hash` 逐字节一致）；`--strict` exit 0 |
| wb_app UI/桥（T8） | `cargo test -p wb_app --lib --test save_roundtrip --test input_script --test screenshot_regression`；`cargo run -p wb_app -- --headless --shot-set v0_10`；`cargo run -p wb_app -- --screenshot-script tests/scripts/v0_flow.json --script-log out/actions.jsonl`；`cargo run -p wb_app --features bevy_view -- --auto-start --frames 120` | 截图非空/双跑逐字节一致；世界屏 `population>0`、HUD 显示真实 tick/人口；观察器显示 `EntityExtView` 13 字段；编年史来自 `ChronicleView`；存读档 `slot1` 往返 `world_hash` 一致；中文/英文文案（ASCII 可见）正确回退 |
| 性能/验收（T9） | `wb_headless longrun --driver auto --size 1024 --ticks 2000 --out out/longrun`；`node scripts/verify_v0.mjs --quick`；`cargo test --workspace --locked`；`bash scripts/check_deps_gate.sh && bash scripts/check_unsafe_scan.sh` | `gate_eligible=true`；P95 ≤ 4.0 ms、P99 ≤ 8.0 ms（或登记差距）；RSS ≤ 512 MiB；verify_v0 A–G 无 FAIL（E 需 10 张基线；F 走 wb_app --soak 或 longrun） |

### 5.2 每步合并对 `world_hash` / 金值的影响评估

| 合并/任务 | 对 `state_hash`/`world_hash` 的影响 | 已有金值/测试影响 | 处置 |
|---|---|---|---|
| M1（simroot） | `compute_state_hash` 新增 `weather` 系统条目 + `PartsHash.weather` + `terrain_snap`；`WorldCreated` 事件不影响哈希；`session_config` 不入哈希；`drain_due_into` 改变命令生效时机（未来 `commit_tick` 命令不再提前生效，同 tick 命令行为不变）；cadence 刷新条件改为仅倍数（`@50/@400`），`state_hash()` 在非倍数 tick 返回最近一次值 | `wb_sim/tests/session_root.rs` 的 `state_hash` 相对断言仍自洽；任何硬编码 state_hash 的测试需重录；`wb_headless` 的 `real_driver` 现有测试（自洽）不受影响；`v0-08` 报告中的 `25b52696…`/`0x12904c65…` 仅文档值 | 合入后跑全 workspace；搜索测试中硬编码 64-bit/32B 哈希（grep `0x[0-9a-f]{12,}` 在 `crates/`）；仅重录测试内金值，不重录 `wb_headless/tests/full_stack.rs` 生成金值（那是 `wb_world::gen` 快照，与 session 无关） |
| M2（perf） | 无（digest 逐字节不变，perf 分支自测保证） | 无 | — |
| T1（seg 下沉） | 无（纯搬移，同一字节） | `wb_save` 测试路径 `pub use` 兼容 | — |
| T2（真段 + WBH2） | **`world_hash()` 值全变**（从 `WB-SIM-WORLD-v1` 私有域 → `WBH2` `compose_world_hash`）；`state_hash().world_hash` 也变；新存档体积变化（段 7/8/11/14/16/18 实体化：v0-08 报告 4.61 MiB（主要 18A+WSIM 日志）；真段后 18A 仍占 ~4.5 MiB，段 7/14 小） | `session_codec_roundtrip`/`sim_driver` 中的相等断言自洽（save→load 后相等）；v0-08 文档金值作废需更新报告；`wb_save` 的 `world_hash` 测试若用 `SessionState` 夹具不受影响 | 在 `wb_sim/tests/save_v0_roundtrip.rs` 用 `compose_world_hash` 直接对照；文档金值在 T7 报告中重录 |
| T3（bootstrap/content） | `from_bootstrapped` 路径的 `meta.content_hash/rule_hash` 从占位改为 bundle 值 → `compute_state_hash` 摘要变；实体从 64 fixture 变成火种 24 人；`population` 变 | 旧 `SimSession::new`（无 bootstrap）路径不变；`tests/session_root.rs` 用 `SimSession::new` 不受影响；`wb_headless/tests/sim_driver` 默认 `RealDriver::init` 仍走 `SimSession::new`（保持 persons=64）→ 只有带 Bootstrap 命令的场景变化 | `v0_slice` 报告重录 |
| T4（chronicle 生产者） | **`StoryState.log` 新增事件 → `StorySystem::state_hash` 与 `facts_bytes` 变 → `world_hash` 变**；注意 `tick_story` 的 `EventLog` 满时 compaction 需在入账之前/后顺序确定 | `tests/session_root.rs` 中 `state_hash` 相对断言自洽；`wb_sim/tests/chronicle_feed` 不受影响 | 生产者写入顺序固定（tick 末尾、按事件种类固定顺序：world_created→life→fauna→power→weather→hazard）；`EventLog` `importance` 阈值/compaction 需评估 V0 240 tick 内不触发 |
| T5（fauna 注册） | `state_hash` 新增 `fauna` 系统条目 + `PartsHash.elements`；`from_bootstrapped` 路径 `state_hash` 变（无 bootstrap 路径若也注册空 FaunaSystem，则 `SimSession::new` 也变） | `tests/session_root.rs` 的 `system_count`/`system_names` 断言需更新（simroot 已有 6 系统；加 fauna 后 7/8）；`wb_sim/tests/behaviors` 不受影响（它自己构造 FaunaSystem） | 更新 `session_root.rs` 期望；`v0_slice` 重录 |
| T6（powers） | `run_command_phase` 从“只写 moist”改为真 handler → 同命令序列的**最终世界状态全变**（fire/rain/lightning/spawn/bless/heal 真实效果）；`state_hash` 新增 powers 系统指纹；`CommandKind` 扩展影响 `save.rs` 编码 | `session_root.rs` 的 `apply_command_orders_by_seq_and_applies`/`power_handler_trait_roundtrip` 等用 `PowerOp` 占位语义（写 moist）的测试需按新语义更新或限定 `enabled=false`；`wb_headless/tests/sim_driver.rs` 期望 `Power` 命令为 `Receipt::Applied` + 状态变（仍成立） | 先合 powers 分支自带测试；`session_root` 适配；`v0_slice` 重录 |
| T7（headless） | 无新增哈希变化（只消费） | `wb_headless/tests/cli.rs` 中 `--driver sim` 路径若改为 real_scenario：`metrics.json` 字段/事件数变化需更新断言；`tests/sim_driver.rs` 若保持旧 init 路径则不变 | 重录 `v0_slice`/`first-minute` 金值到 `docs/V0_08_SLICE_RUN_REPORT.md`（若主进程要求）与 `crates/wb_headless/results/`（无则不加） |
| T8（wb_app） | wb_app 的 `state_hash`（旧 64-bit 诊断）被替换为 `SimSession` 的 `state_hash/world_hash` 投影 → 截图 metrics 的 `state_hash` 字段变化 | v0-12/v0-10b/v0-12 截图 metrics JSON（`v0_12_hud_metrics.json`/`v0_10_metrics.json`/`v0_first_screen_metrics.json`）需重录；`tests/screenshots/01..10_*.png` 重录 | 截图基线重录统一在 T8b/T9 |
| T9 | 无（除非 dual 检查点策略改变 `metrics.state_hash` 口径，保持同口径） | `verify_v0` 阈值 | — |

### 5.3 风险清单（Top 与缓解）

| ID | 风险 | 概率/影响 | 缓解 |
|---|---|---|---|
| R1 | **`wb_sim`/`wb_save` 双份编码漂移**：若 T1 选择镜像而非下沉，段 7/14 与 `wb_save::world_hash` 字节不一致 → DA-06 假失败或跨版本不兼容 | 中/高 | 强推 T1 下沉（单源）；若镜像则必须 `crates/wb_save/tests/seg_parity.rs` 跨 crate 字节对照 + CI 门禁 |
| R2 | **子系统 `state_hash` 覆盖未被段编码保存的字段**（`LifeState` 的 `moods/memories/health/relations/events/deaths/archives/groups/extinct_lineages/stats/next_event_seq/eval_cursor`；`EconState` 的 `GoodMap/Market/Worker/stats`；`AiState`；`StoryState` 的 `chronicle/sift/observations/relations`；`PoliWorld` 全量；`Weather` 全字段；`FaunaState` 全字段）→ 仅用规范段恢复无法做到 DA-06 `world_hash` 一致 | **高/高** | 用 `SUB_16E_SIM_SYSTEMS`（`SimSystem::encode_state/decode_state` 全量）作为 DA-06 精确恢复来源 + 规范段作互操作/审计；先为每个内置系统实现 `encode_state/decode_state` 并写 `roundtrip state_hash` 单测（T2 硬化）；若某子系统 `encode_state` 缺失/不完整，用 `SimSession::new`+快速重放仅到目标 tick 不现实（1024² 240 tick 重放 ~1 s, 400 tick 可接受？）——**不推荐重放**（D-24 挂起风险） |
| R3 | **`from_bootstrapped` 字段初始化遗漏 / 与 simroot 字段并集**（`terrain_snap`、`session_config`、`phase`、`session_events`、`chronicle`、`terrain_cache`） | 中/中 | M1 合入即编译期强制；`from_bootstrapped` 单测断言 `system_names()`、`phase`、`session_events`、`chronicle` 非空 |
| R4 | **powers 类型合并（`wb_api::power`/`command`）与 V0-01/V0-12 的冲突**：`wb_api/command.rs` 变体扩展后 `UiAction`/`CommandSink`/`wb_net`/`wb_mod` 的 match 穷尽/序列化需要同步；`PowerHandler` 只读契约不能被旧 `apply` 签名破坏；`wb_net` wire 码表扩展 | **高/高** | 以 main 的 V0-01 契约为准做并集；`cargo test --workspace` 在每个 crate 上回归；`wb_headless/tests/powers_world_hash.rs` + `wb_net/tests/{cross_crate_command_codec,wire_codec,lockstep_sim}` 纳入 M0 验收；`PowerRuntime` 阶段 1 接线在 T6 单独做 |
| R5 | **`births_observed` 在 240 tick 内无自然出生**（怀孕周期 > 1 天）导致 v0_slice 无法 19/19 | 中/中 | T3/T4 保证火种+事件链路；T7 实测；若确实无出生：按 v0-08 报告 §9.3 校准场景（如 `ticks`/断言匹配 `Birth|birth` 的候选扩展为 `LifeBirth`/`SettlementFounded`/`Fauna Born`，需主进程批准）+ 记录为场景校准而非伪造；`deaths_observed` 由 fire/lightning 真实伤害动物/人或捕食事件保证 |
| R6 | **app 三支线冲突面**（`app_shell.rs`/`screens/mod.rs`/`ui/mod.rs`/`ui/i18n.rs`/`session/mod.rs`/`tour.rs`/`lib.rs`/`main.rs` 同时被 v0-12/v0-10b/v0-14 改）：合并顺序错或丢 `first-screen-fix` P0/P1 | 高/中 | 按 M3→M4→M5 串行、每次合并后跑 `cargo test -p wb_app` + 截图双跑逐字节；把 v0-14 拆包后合；合并前后 diff 逐文件核对 `AppSaveMeta`/`F5`/`UiBackend{render,hit_test}`/`DET`/`1040/Watershed` 默认 |
| R7 | **v0-14 旧基线文件污染 main**（`wb_world/gen/steps_final.rs`、`wb_save/replay.rs`、`wb_sim/command.rs` 等 83 behind） | 中/高 | 拆包只取 app 目录；非 app 文件不随 v0-14 合，如需要单独 cherry-pick 到 main 上重新审校（它们很可能与 M-14/PassGrid/V0-03 冲突） |
| R8 | **`TerrainDigestCache` 命中率低**（weather 每 tick 写 `moist` → 块 revision 持续 bump → 每 50 tick 仍全图哈希，p99 尖峰仍在） | 中/中 | T9 实测 `longrun` P95/P99；若仍超 8 ms：在 `compute_state_hash` 里只对变更块重算（增量按块 digest 的 Merkle 式组合需与 `terrain_digest` 字节一致——`terrain_digest` 是顺序 `cells_row_major` BLAKE3，x 不可增量 → 需改用 `chunk_world_hash`/`wb_world::hash` 的按块 `hash_chunks_state` 作为 `PartsHash.terrain`，与 WBH2 分开）；或把 `@50` 的 `state_hash` 改为轻量（不重算 terrain，`PartsHash.terrain` 用缓存）——契约只要求 `@400`/存档一致 |
| R9 | **`wb_app` 观察器/编年史直接访问自造 `GameSession.life/story` 字段**，替换为 `Box<dyn GameSession>` 后编译大面积报错 | 高/中 | 采用 `AppSession.inner: SimSession` 具体类型（可 `system_as::<LifeSystem>()`/`econ_state()` downcast），`WorldData` 改为 `Arc<dyn WorldView>` 委托；分阶段：先 `WorldData` 视图化 → 再换 session → 再迁面板；每步 `cargo check -p wb_app` |
| R10 | **D-24/D-28 等既有稳定性问题**（`restore_from_bytes` 无 `target_tick` 上界；`decode_state_payload` 4M 预分配）在 T2 新路径被继承 | 低/中 | `restore_from_loaded` 不走回放循环；`SUB_16F` 尺寸校验；`SaveStore` 路径做 `MAX_SESSION_BYTES=8MiB+64KiB` 预检；`sim_save` 旧路径保留但新代码不调用 |

---

## 6. 给主进程的 5 条建议

1. **先合“核心三合”，再动 app**：顺序 = 完成 `i6-powers-handlers` 合并（M0，当前在飞；合后必须 `git ls-tree` 断言 `crates/wb_sim/src/powers/` 与 `wb_api/power.rs` 扩展版仍在，防历史 96a9a4a 式“合了又丢”）→ 合 `fix/simroot-p1-fix @ 43840ed`（M1，0 behind）→ 手工并 `perf/sim-tick-spike`（M2）→ 跑全 workspace + `session_codec_roundtrip`。这是所有后续任务的地基；未合前不要派 T2/T3/T5/T7。
2. **立即并行两个“不依赖合并”的实现任务**：(a) **T1 段编码下沉 `wb_api::save::seg`**（解决 `wb_sim` 不能依赖 `wb_save` 的硬约束，是 W2 真存档的前置）；(b) **T6a `PowerRuntime` 借用化重构**（在 `feat/i6-powers-handlers` 基线上把内嵌 `WorldMap/EditState/StoryState` 拆掉，`PowerHarness` 包测试）。这两个任务做完，T2/T6 的工期大幅缩短且风险前移。
3. **存档正确性以“规范段 + `SUB_16E_SIM_SYSTEMS` 全量兜底”双轨落地，`world_hash` 对齐 `WBH2`**：规范段（5/6/7/8/11/14/16B/16C/18）满足 V0-03/互操作/验收，`SUB_16E`（各系统 `SimSystem::encode_state/decode_state`）保证 DA-06 逐字节恢复；`world_hash()` 改为 `compose_world_hash`、`roster_bytes/facts_bytes` 与段 7/14 共用单源编码。**不要**为省事保留“段 16 WSIM 回放”作为 `SessionDriver::restore_session` 主路径（D-24 重放挂起 + 与 V0-03 验收冲突）。
4. **app 支线严格按 v0-12 → v0-10b → v0-14（拆包）串行合，每条合后立刻截图双跑 + `cargo test -p wb_app`**；v0-14 只取 `wb_app/src/input/**`、`wb_app/src/session/script/**`、CLI 与测试，非 app 的旧基线文件全部裁掉（不要用旧版覆盖 main 的 M-14/PassGrid/V0-03 修复）。合完再派 **T8d（`AppSession` 桥 + `I18n`）**，`WorldData` 保留为 `WorldView` 薄适配（`scene.rs`/`raster.rs` 签名不动），把观察器/编年史/存档/神力面板分别改接 `EntityExtView`、`ChronicleView`、`WbsvCodec`/`SaveStore`、`CommandKind::Power`。
5. **验收以 v0_slice 19/19 + first-minute 13/13 为硬门槛，但允许“场景校准”有据可查**：T7 后若 `births_observed` 因 240 tick 内无自然出生而 0，走主进程批准的校准（扩展候选事件/改 tick 或火种配孕），不得伪造；同时 `RealDriver::state_hash` 改缓存 + 双跑检查点策略把双跑从 57 s 降到 < 10 s，并核对 `verify_v0` 阶段 E（10 张 `tests/screenshots/v0/` 基线）与 F（`wb_app --soak` 或 `wb_headless longrun`）口径一致后再对外报 V0 绿。**可推迟**：`validate-content` CLI、`wb_app --soak`（若 `verify_v0` 接受 longrun）、`i6-eco`、`i6-realdriver`、`v0-16-verify-scaffold`（废弃）。

---

## 附录 A · 关键签名速查（只读摘录，供实现子进程直接引用）

```rust
// wb_api/src/session.rs
pub trait GameSession: Send { fn config(&self)->&SessionConfig; fn tick(&self)->Tick; fn phase(&self)->SessionPhase;
  fn step_one(&mut self)->TickReport; fn submit(&mut self, cmd: Command)->Receipt; fn next_command_seq(&self)->u64;
  fn view(&self)->Arc<dyn WorldView>; fn view_source(&self)->&dyn ViewSource; fn state_hash(&self)->StateHash;
  fn world_hash(&self)->[u8;32]; fn chronicle(&self)->&dyn ChronicleView; fn drain_session_events(&mut self)->Vec<SessionEvent>;
  fn save_source(&self)->&dyn SessionSaveSource; fn set_speed(&mut self,u8); fn set_paused(&mut self,bool); fn request_step(&mut self); }
pub trait SessionDriver { fn new_session(&self, cfg: SessionConfig, content: Arc<dyn ContentSource>)->Result<Box<dyn GameSession>,SessionError>;
  fn restore_session(&self, loaded: LoadedSession, content: Arc<dyn ContentSource>)->Result<Box<dyn GameSession>,SessionError>;
  fn new_session_with_bundle(&self, cfg: SessionConfig, bundle: Arc<ContentBundle>)->Result<Box<dyn GameSession>,SessionError>; }
pub struct TickClock { /* plan(real_dt_us)->u32; set_speed; set_paused; request_step; speed_achieved(committed,due)->SpeedReport */ }
// wb_api/src/save.rs
pub trait SessionSaveSource { fn meta(&self)->SaveMetaView; fn write_sections(&self, out:&mut dyn SectionWriter)->Result<(),SaveError>; fn terrain(&self)->Option<TerrainPlane>; }
pub trait SaveCodec: Send+Sync { fn encode(&self, src:&dyn SessionSaveSource)->Result<Vec<u8>,SaveError>; fn decode(&self, bytes:&[u8])->Result<LoadedSession,SaveError>; fn peek(&self, bytes:&[u8])->Result<SaveMetaView,SaveError>; }
// wb_api/src/chronicle.rs
pub trait ChronicleView: Send+Sync { fn recent(&self,limit:usize)->Vec<EventView>; fn entries(&self,kind:u8,limit:usize)->Vec<ChronicleRowView>;
  fn person_timeline(&self,id:PermId)->Vec<ChronicleRowView>; fn story_cards(&self)->Vec<StoryCardView>; fn event(&self,id:EventId)->Option<EventView>; }
// wb_api/src/power.rs (HEAD@3474e3c; powers 分支扩展后以合并结果为准)
pub trait PowerHandler { fn preview(&self, view:&dyn WorldView, op:&PowerOp)->PowerPreview; fn resolve(&self, view:&dyn WorldView, op:&PowerOp, tick:Tick)->Result<Resolution,RefuseReason>; }
// wb_api/src/view.rs
pub trait WorldView { fn tile(&self,cell:Cell)->TerrainView; fn entity(&self,id:PermId,kind:EntityKind)->Option<EntityView>;
  fn entity_ext(&self,id:PermId,kind:EntityKind)->Option<EntityExtView>; fn resolve_name(&self,name_key:u32)->Option<&str>;
  fn in_rect(&self,min:Cell,max:Cell)->Vec<EntityView>; fn in_radius(&self,center:Cell,radius:u16)->Vec<EntityView>;
  fn settlement_summary(&self,id:SettlementId)->Option<SettlementSummary>; fn visible_chunks(&self)->Vec<ChunkCoord>; }
// wb_world/src/hash/world.rs
pub fn compose_world_hash(map:&WorldMap, domain:&[u8], clock_ids:&WorldHashClockIds, roster_bytes:&[u8], facts_bytes:&[u8])->[u8;32];
// wb_sim::session（simroot @43840ed 提供）
pub struct SimSession; pub struct SimSessionDriver; pub struct WeatherSystem;
impl GameSession for SimSession; impl SessionSaveSource for SimSession; impl SessionDriver for SimSessionDriver;
pub fn SimSessionDriver::new() -> Self;
pub fn SimSession::new_from_bundle(/* T3 */);
pub fn SimSession::restore_from_loaded(/* T2 */);
// wb_sim::session::bootstrap（main）
pub struct BootstrapConfig; pub struct BootstrapContent; pub struct BootstrappedState; pub struct InitialFauna; pub struct SessionBuilder;
impl SessionBuilder { pub fn new(cfg:BootstrapConfig, content:BootstrapContent)->Self; pub fn build(self)->Result<BootstrappedState,BootstrapError>; pub fn build_from_gen(self, out:GenOutput)->Result<BootstrappedState,BootstrapError>; }
// wb_sim::fauna（main 3474e3c）
pub fn fauna_system_from_initial_fauna(seed:u64,width:u16,height:u16,fauna:&InitialFauna,cfg:FaunaConfig)->(FaunaSystem,Vec<Result<FaunaId,FaunaError>>);
pub fn append_fauna_events(log:&mut EventLog, events:&[FaunaEvent])->Result<usize,StoryError>;
pub fn fauna_ext_view(entry:&FaunaEntry, def:&FaunaSpeciesDef)->EntityExtView; pub fn human_ext_view(person:&Person, tick:Tick)->EntityExtView;
// wb_sim::chronicle（main）
pub struct SimChronicle; impl ChronicleView for SimChronicle; impl SimChronicle { pub fn new()->Self; pub fn ingest_story(&mut self,&StoryState)->usize; pub fn apply_content_templates(&mut self,&[ChronicleTemplateView])->usize; }
pub fn chronicle_from_story(&StoryState)->SimChronicle;
// wb_save::session_io
pub struct WbsvCodec; impl SaveCodec for WbsvCodec; pub fn terrain_plane_from_grid(&WorldMap)->TerrainPlane; pub fn encode_section18_from_plane(&TerrainPlane,&SaveMetaView)->Result<Vec<u8>,SessionIoError>;
pub struct FsSaveStore; pub struct MemorySaveStore; pub trait SaveStore { fn save(&mut self,slot:&str,bytes:&[u8])->Result<(),StoreError>; fn load(&self,slot:&str)->Result<Vec<u8>,StoreError>; ... }
// wb_data::loc（main）
pub struct LocTable; pub struct LocBundle; impl LocBundle { pub fn get(&self,key:&str,locale:&str)->Option<&str>; pub fn display_name(&self,loc:&str,locale:&str)->Option<&str>; }
pub fn parse_loc_file(file:&str,text:&str)->Result<LocTable,LocParseError>; pub fn load_lang_dir(dir:&Path)->io::Result<LocBundle>;
```

## 附录 B · 本计划涉及的只读来源

- game 仓：`git show 3474e3c:<path>`（main 快照）+ 分支只读接口：`fix/simroot-p1-fix @ 43840ed`（`session/ports.rs`/`host.rs`/`tick.rs`/`systems.rs`/`session_root.rs`）、`feat/i6-powers-handlers @ e546005`（`crates/wb_sim/src/powers/{mod,runtime,registry,state}.rs`、`wb_api/src/power.rs`）、`feat/v0-08-slice-run @ c9acc18`（`docs/V0_08_SLICE_RUN_REPORT.md`、`real_scenario.rs`）、`feat/v0-12-hud-panels @ 26bab85`（`docs/V0_12_HUD_PANELS_REPORT.md`）、`feat/v0-10b-assets-bind @ 360bbb5`（`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`）、`feat/v0-14-input-script @ 6257bd1`（`docs/V0_14_INPUT_SCRIPT_REPORT.md`）、`perf/sim-tick-spike @ f9b6eb1`。
- 文档：`V0_PLAYABLE_SLICE.md`（V0-01…V0-18 行）、`V0_ACCEPTANCE_CHECKLIST.md`、`GAME_DEV_REQUIREMENTS.md`、`INBOX.md`（review 条目）。
- 说明：撰写时 game 仓 main 工作树正被主进程用于合并 `feat/i6-powers-handlers`（`UU crates/wb_api/src/*`），本计划未对它做任何写操作；所有实现子进程须在干净 commit 的独立 worktree 上工作（`E:/新worldbox项目调查/game-worktrees/<task-id>`）。
