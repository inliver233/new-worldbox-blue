# patrol-b-api-interfaces-r1 SUMMARY（B 线第一轮：模块边界与接口可替换性/可维护性）

- 快照：`game main @ d422a0c`（2026-12-17；巡检期间 main 连续合并推进：wb_core blake3 / wb_render I5 / wb_narrative / audio / ai / story / wbedit）。只读巡检，未改代码。
- 计数：**P0=4，P1=11，P2=12**。src 约 13.6 万行、pub 项约 5,100；>800 行非测试 src 文件 47 个（>1,500 行 12 个）；`pub trait` 20 个（分支另有 NetPeer/BranchDelta）。
- 分层方向：无 crate 环；`wb_render` 零 Bevy/零第三方、只经 `&dyn wb_api::WorldView` 读地形；Bevy 仅 `wb_app/src/main.rs` 可选 feature；`wb_sim` 不依赖 `wb_save`、`wb_save` 不依赖 `wb_sim`。**但声明依赖大量空挂**（`use as _`：wb_sim→world/path/data、wb_headless→6、wb_save→data、wb_render→core、wb_app→core）。

## 核心结论（Top 3–5）
1. **P0-1 生产模拟聚合根/端口接线缺失**：`ViewSource`/`PowerHandler`/`HookHost`/`SnapshotSource`/`SaveSectionProvider`/`SectionWriter` 零生产实现（仅 wb_api 测试 Dummy）；`WorldView` 仅 DemoWorld/TestWorld；`SimDriver` 仅 ToyDriver（CLI 硬编码 `cli.rs:829/881`）；全分支无 `Simulation` 聚合根；`wb_headless` 真实只用到 wb_core。
2. **P0-2 UI 模块化完全缺失**：`wb_app` 仅 lib.rs（864 行：CLI/DemoWorld/程序化图集/SceneFrame/build_scene）+ main.rs（249 行：Bevy setup/drive 截图）；无 AppShell/Screen 栈/Panel 注册表/Theme/i18n/InputMap/ViewModel→Intent/UiBackend；无任何输入处理；`wb_render::ui` 只有布局几何（UiLayout desktop 1440×900 + 占位字体 8×8/16×16 + UiInstance 40B）；UI-SCR-01…31 全部未实现。报告 §3 给出 `wb_app` 推荐模块树与 10 个接口草案（SimHost/Screen/Panel/UiBackend/UiNode/UiIntent/InputBackend/AssetSource/RenderBackend/ChronicleView）。
3. **P0-3 类型/哈希/常量多口径**：BLAKE3 3 份（wb_core 1365 行、wb_save 469 行独立副本、wb_data 外部 blake3 crate）+ wb_world::gen Hasher256 草案 + wb_net 分支 PlaceholderDigest32；`StateHash` 5 口径（wb_api 296B vs wb_sim life/econ `u64` vs SimDriver `u64` vs 分支 wb_world::hash）；时间常量 6 处；`wb_path::Cell` derive Ord `(x,y,layer)` 与 `wb_api::Cell` 手写 `(y,x,layer)` **排序相反**（A* 平局 `astar.rs:87-89` 切类型会改 golden）；`Layer` 3/6/4 套；Phase/Command/Q12 重复。
4. **P0-4 分支结构冲突**：`feat/i5-atlas` 的 `atlas/` 目录与 main `atlas.rs` 路径冲突（E0761）+ `lib.rs` 合并冲突 + Anim*/Palette 类型重复；`wb_sim::ai` 已合并但自建 `CondAtom/Effect/RuleDef/RULES`（rules.rs:267/904/932/1018）零消费 `wb_data::dsl`；`wb_mod::PatchOp` 重名；`feat/i1-wbhash` 需改落 `wb_core::blake3`。
5. **P1-1 数据驱动未闭环**：`wb_sim`/`wb_world` 零调用 `wb_data`；硬编码表 `BIOME_RULES[26]`/`ELEM_PROPS[24]`/`GOOD_COUNT=16`/`RECIPE_COUNT=14`/`CUE_TABLE 270` 与 wb_data schema/内容包（未合并）双真源。

## 接口可替换性速览
- 已有：`WorldView`（被 wb_render 正确只读使用，但 EntityView 仅 id/kind/pos/hp_q/flags，太窄；缺 bulk tile/revision）、`Digest32`、`PassGrid`(仅 TestGrid)、`ReplaySim`(仅 TestSim)、`SystemExecutor`/`PhaseObserver`、`AudioBackend`(仅 NullBackend，wb_app 未接线)、`NarratorProvider`、`BridgeSink`(仅 Null)/`TileRead`(零实现)、`HotSource`。
- 缺失：`ContentSource`（有 SourceSet/load_sources 载体但无 trait；wb_data::load 直接 std::fs 7 处）、`SaveCodec`/`ReplayStore`、`Renderer`/`RenderBackend`/`RenderFrame`（SceneFrame 在 wb_app）、`UiBackend`/Screen/Panel 注册表、`InputBackend`、`AssetSource`、`EventStream`/`ChronicleView`（story/poli/EventRecord/timeline 多模型并行）。
- 替换成本：Bevy→wgpu 低–中（wb_render 零引擎依赖）；egui/UI 高（零骨架）；音频低（AudioBackend 4 方法）；存档高（wb_save 直接吃 wb_world 16 字节平面/ChunkHot/WorldMap，无 SaveCodec/WorldSnapshot）；模拟内核高（无 Simulation 聚合）。

## 其他要点
- P1-2 wb_save↔wb_world 布局耦合（terrain.rs:35/44-79/177-211、world_hash.rs:48/532、container.rs:145/506-527）；Snapshot 含 TestEntity/EventRecord 占位；SaveSectionProvider 未接入。
- P1-4 SimDriver 错位在 wb_headless（wb_app 不可用），`state_hash()->u64` 与 `StateHash` 冲突，scenario_file::Command 字符串化。
- P1-5 wb_api 偏薄：CommandKind 仅 Power；PowerEffects/Resolution/PreviewState 零字段；OverlayData 仅 Empty；Intent/Observation/Tool/Pickable/DebugPanel/OverlayLayer/FxEvent/FrameDelta 零消费者；lib.rs 704/766 行是测试。
- P1-6 错误 17+ 类、8 个 impl Error、wb_headless/wb_app 用 String、SaveError(&'static str)。
- P1-7 wb_render 18,277 行中 audio 11,148 行（61%），AudioEvent 与 wb_api 事件脱节。
- P1-9 god file：validate.rs 3,978 非测试行、scenario_file.rs 1,625、freq.rs 1,132、container.rs 1,068；god crate：wb_sim 38.5k/1,404 pub、wb_world 27.0k/882 pub、wb_render 18.3k/924 pub。
- 复检脚本清单见报告 §6.1（10 项：依赖方向+真实边、pub 面、超大文件、trait 零实现、Bevy 泄漏、重复类型/hash/时间常量、内核 IO、分支 merge-tree、错误/版本常量、UI 骨架存在性）。

报告：`synthesis/qa/patrol-b-api-interfaces-r1.md`（约 9,060 中文字，106 KB）。
