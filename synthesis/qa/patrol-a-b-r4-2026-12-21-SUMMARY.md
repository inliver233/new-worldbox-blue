# patrol-a-b-r4-2026-12-21 SUMMARY（A/B 线 r4：依赖分层 / 模块边界与可替换性）

- **快照**：开工 `game main @ 9dc0e00`（detached worktree `game-worktrees/patrol-r4-a` 锁定）；巡检中 main 推进至 **`785dd4d`**（`merge(app): default features empty; bevy_view opt-in (D49)`，2026-12-21 02:12 +0800），报告以 `785dd4d` 为准；落盘时 main 再到 `cd4809f`（content/tests-only，无生产 crate 变更，结论不变）。只读巡检；未改 game 源码；未跑 cargo build/test（仅 `cargo tree --offline --locked`、`check_layering.mjs`、`wc`/`grep`）。
- **产物**：`synthesis/qa/patrol-a-b-r4-2026-12-21.md`（本 SUMMARY）、`tmp/patrol-r4-a-layering{,-785}.json`、`tmp/recovery/PATROL-r4-a-b.md`（P0/P1 清单追加）。
- **度量（`check_layering --json --no-baseline @785dd4d`）**：**P0=0 / WARN=66 / status=WARN**（9dc0e00 时 P0=1=LAY-DEP-03；D49 合入后清零）。13 crate、352 文件、loc 267,171 / prod 224,440、pub_lines 14,140、unsafe 0、unwrap 0、**真实生产 expect 4**（脚本报 17，其中 13 为 `self.expect(` 假阳性）、panic 0、allow 57、glob_reexports 13、fs_hits 48、clock_hits 26、hollow_edges 4、duplicate_type_names 40/22、oversized 121/48、tests 1,692。
- **计数**：**P0=3 / P1=7 / P2=9**（共 19 条，`ARCH-20261221-01…19`）。

## P0（3，均阻塞可玩；与 r3 三项一一对应，r3→r4 未关闭）
1. **01 双组合根仍在**：`wb_app/src/session/mod.rs:398 pub struct GameSession`（直接调 `wb_sim::life/econ/ai/story`；`app_shell.rs:136 Option<GameSession>`；无 `submit(Command)`/未 `impl GameSession trait`；`SessionBridge` 死代码 `bridge.rs:108`；`TickClock` 重名）。`SimSession`（`wb_sim/src/session/host.rs:379`，`ports.rs:109 impl GameSession`）只在 `wb_headless::RealDriver` 被用。→ T8d。
2. **02 PowerRuntime 未接 SimSession**：`host.rs:401 pending_powers` + `:1547 impl PowerHost` 仅暂存；`tick.rs:438-464` Power 分支只写 moist、`PowerEffects::default()`；`session/*` 零 `PowerRuntime` 引用；`PowerRuntime` 自持 `WorldMap+EditState`（`powers/runtime.rs:335-360`）；`wb_app` 点击只 toast PENDING（`ui/powers.rs:10`）。→ T6a/T6+T8d。
3. **09 存档生产路径 + world_hash 契约断裂**：`wb_app`/`wb_headless` 生产零 `WbsvCodec/SaveStore/SaveCodec` 使用（仍 `SaveBuilder/SaveReader` `wb_app/src/session/mod.rs:23,949`、`wb_headless/src/sim_save.rs:14,81`）；`SimSession::write_sections` 仅段 16 WSIM 回放（`ports.rs:250-256`）；`host.rs:1158 WB-SIM-WORLD-v1`、`:1380 WB-SIM-TERRAIN-v1` ≠ `wb_api/src/session.rs:361-370` 规定的 WBH2/`compose_world_hash`；`real_driver.rs:278 state_hash -> u64`。→ T2/T7/T8d。

## P1（7，非阻塞）
- **03** UI 越层直引 `wb_sim` 内部：`panels/chronicle.rs:15 use wb_sim::story::{…StoryState}`、`app_shell.rs:966 wb_sim::life::Sex`。
- **04** 新合入 `wb_sim::observatory`（`9dc0e00`，+7,914 行/生产 4,678 行）未接任何组合根（session/app/headless 0 引用），非 V0 代码进入 god crate `wb_sim`（83,789 行）。
- **10** 内容数据驱动未接生产：`ContentSource`/`build_bundle` 仅测试/example 调用；`SimSessionDriver::new_session` 只 `let _ = content.pack_id()`（`ports.rs:317-351`）；`SimSession` 无 `ContentBundle`；硬编码表 6 处（`bootstrap.rs:397`、`ui/powers.rs:99`、`i18n.rs` vs `content/lang/*.ron` 1,411 键、`theme.rs`、`ai/rules.rs:1018`、`fauna/species.rs`）。
- **11** 内容读盘双入口：`wb_data/src/projection.rs:479-549 read_content_pack_dir/load_content_bundle` 绕过 `ContentSource`（且 wb_data 11 处 fs）；`wb_api/src/content.rs:181` 文档写 `wb_app::assets::DirContentSource`——该模块不存在（实为 `wb_data/src/source.rs:386`）。
- **12** 美术/字体/主题/文案资产未集中、不可替换（D38 重点）：`assets/` 56 文件 14M 在 crates 中 0 消费；`FirstAtlas` 具体类型贯穿 `atlas.rs:28,507`、`app_shell.rs:17,227`、`scene.rs:16,60`、`raster.rs:14,261,318`、`main.rs:113,211-224,308`；`ui/font.rs:385` 仅探测 fonts；`theme.rs:5`/`i18n.rs`/`ui/powers.rs:99` 硬编码；`wb_render::atlas`（~5k 行）零消费者。→ 见报告 §5 最小替换样例（`wb_app::assets` + `AtlasProvider/FontProvider/ThemeProvider/LocProvider` + `ProceduralAssets`/`DirAssets`）。
- **13** 音频双 `AudioBackend` trait（`wb_app/src/audio/mod.rs:26` vs `wb_render/src/audio/backend.rs:19`）；`AppRuntime.audio: NullAudioBackend` 具体类型（`app_shell.rs:178`）；`AudioDirector` 零消费；无 `assets/audio`。
- **14** 跨 crate 重名类型 40/22：`GameSession`、`AudioBackend`、`TickClock`、`CueKind`、`WeatherKind`、`HazardKind`（3 处）、`PowerDef`、`GenOutput`、`Cmp/Condition/Effect`（ai DSL）、`PatchOp` 等。

## P2（9，非阻塞）
05 文件规模（生产 >1500 行 35 个：audio/table.rs 4116、validate.rs 4084、seg.rs 3484、ai/rules.rs 3313、scenario_file.rs 2747…app_shell.rs 2036）｜06 空壳边 4（`wb_headless/lib.rs:117-118`、`wb_net/lib.rs:78`、`wb_save/lib.rs:74`）｜07 内核墙钟/IO（`wb_world/gen/progress.rs:881`×3、`wb_path/queue.rs:25`×2、wb_data fs 11）｜08 Command→Sim 通道窄（仅 Power 生效；其余 CommandKind Refused `tick.rs:472-474`；wb_app 无 submit）｜15 wb_narrative 孤岛（`NarratorProvider` trait 齐但无反向依赖）｜16 wb_mod 无源抽象+孤岛（`manifest.rs:542` 直读 fs，无 trait）｜17 wb_api 通配导出 6 处（`lib.rs:98-117`）+ `WB_API_VERSION=2` 注释陈旧｜18 wb_save `TestEntity/Snapshot` 夹具无 `fixtures` feature｜19 `check_layering.mjs:788` `\.expect\(` 误计 `self.expect(`（observatory codec 13 处假阳性；真实 4：`app_shell.rs:454,813`、`headless.rs:42`、`wb_save/src/session_io/state.rs:178`）。

## 正向确认
D44 白名单内 13 crate DAG、无反向/环；`wb_sim` 不依赖 `wb_save/render/app/headless`；`wb_headless` 不依赖 `wb_app/bevy`；bevy 仅 `wb_app` optional 且 **默认关（D49 已合 `785dd4d`；`crates/wb_app/Cargo.toml:49 default=[]`）**；默认 `cargo tree` 第三方仅 serde/ron 闭包；I-09 竞技场/wasmi 未入主线（0 命中）；`wb_api` 纯类型（依赖仅 wb_core，无 fs/墙钟/网络/线程）；`WB_API_VERSION=2`；`SimSystem` 可插拔 + `SimChronicle` 已接 `SimSession`；`UiBackend/Screen/Panel/ScreenRegistry/PanelRegistry/InputMap` 齐备且 `main.rs:152 Box<dyn UiBackend>`。

## Top 3 最关键
1. **T8d 统一组合根**（01）+ 依赖 02/09：`AppRuntime.session → Box<dyn wb_api::session::GameSession>`/`SimSession`，删自造 `GameSession`/`SessionBridge`；这是 U40 ③⑤⑥⑦ 的总闸。
2. **T6a/T6 神力接线 + T2 真实段存档/WBH2 对拍**（02/09）：去 `pending_powers`/WSIM 回放，`PowerRuntime` 借用入 session，`write_sections` 写真实段、`world_hash` 走 `compose_world_hash`。
3. **资产可替换模块 `wb_app::assets`**（12；D38 用户重点）：`AtlasProvider/FontProvider/ThemeProvider/LocProvider` trait + `ProceduralAssets`/`DirAssets`（读 `assets/art|ui|fonts`+`content/lang`+`theme.ron`），切换美术=换目录+manifest 零改码；同时补 T3 内容接线（10/11）。

## 下轮复检（r5）要点
`check_layering` P0=0 保持且 hollow 4→0、dupe 40→≤32、真实 expect 4→0；`impl GameSession for` 仅 `ports.rs` 且 `wb_app::session::GameSession/SessionBridge` 删除、`use wb_sim::` 在 ui/screens/panels/hud=0；`PowerRuntime` 出现在 `wb_sim/src/session` 且 `pending_powers` 删除；`session` 无 `WB-SIM-*` 自造域且 `WbsvCodec/SaveStore` 有生产消费者；`build_bundle/ContentSource` 有生产调用且 `SimSession` 持 `ContentBundle`；`wb_app/src/assets/` 存在、`FirstAtlas` 不再出现在 `scene/raster/main`；唯一 `AudioBackend` trait；observatory 已接线或 feature 隔离。
