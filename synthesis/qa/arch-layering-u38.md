# 架构分层与可维护性审校报告（`arch-layering-u38`，首轮基线巡检）

> **任务**：`arch-layering-u38`（U38/D38：游戏性/画面/代码规范质量与拓展性/结构清晰/模块设计合理/分层合理/便于后期大量更新修改/UI 模块与接口可维护可替换更新；U39/D39：常设架构/健康度巡检首轮基线）。
> **审计对象**：`E:/新worldbox项目调查/game` 仓库 `main`；**审计快照 commit `d422a0c`**（2026-12-17 21:30 +0800，`merge(I1): wb_world::edit ...`）。审计期间 `main` 持续前进（`e557e4f` → `5e37b6e` wb_data → `7ccccd7` wb_core BLAKE3 → `4122a55` wb_render+wb_app → `ec15ce0` wb_narrative → `5bc164b` wb_render::audio → `a74f142` wb_sim::ai → `4d45329` wb_sim::story → `d422a0c` wb_world::edit），本文所有行号/度量以 `d422a0c` 为准；如后续合并导致数字变化，以复检脚本复跑结果为准。
> **只读声明**：本审校未改任何源码、未建 worktree、未执行 git 写操作；仅运行 `cargo metadata --no-deps`、`git log/show/grep/ls-tree`（只读）与 `grep/python` 只读统计。
> **权威依据**：`参考项目/synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（盘上当前版本；v0.3.2 条目以主进程 `apply-master-rulings-r2` 与 M-14 为准）、`SHARED_CONTEXT.md` §9–§15、`GAME_DEV_REQUIREMENTS.md` §6 NFR/ARCH、`synthesis/ops/ARCH_HEALTH_PATROL.md`、`game/docs/{ARCHITECTURE,DEV_STANDARDS,TESTING}.md`、各 `game/docs/I*_REPORT.md`、草案 `00/01/02/03/04/11/26` 章。

---

## 0. 结论摘要

**总体结论：分层方向正确、依赖方向零硬违规（无反向依赖、无环、无 `wb_script`、无 `unsafe`、内核无 Bevy），但「骨架先行、总线未接」特征明显。** 13 个 crate 的 Cargo 声明依赖全部落在 R0 v0.3.1 `C-03/CRATE-01..14` 允许列内；主要问题不在方向画错，而在四类系统性架构债：

1. **契约层「空转」**：`wb_api` 的 7 个跨层 trait（`ViewSource`/`WorldView`/`PowerHandler`/`HookHost`/`SectionWriter`/`SnapshotSource`/`SaveSectionProvider`）在生产路径上**零实现**（仅 `wb_api` 测试里的 `Dummy*`、`wb_save::fixture::TestSim` 的 `SnapshotSource`、`wb_app::DemoWorld` 的 `WorldView`）；`wb_sim` 没有组合根 `Simulation`；`wb_headless` 用 `ToyDriver` + 自己的 `SimDriver` trait；`wb_app` 用 `DemoWorld`。`Command → Sim → FrameDelta → View` 端到端数据流尚未真正打通（V0 垂直切片的结构性阻塞）。
2. **类型与哈希多源**：`Layer` 三份（`wb_api` 3 变体 / `wb_path` 6 层 / `wb_world::terrain` 字段分层）、`Cell` 两份 + `CellCoord`、`Phase` 两份（`wb_core` 与 `wb_sim`）、`Q12` 两份（`wb_core` 与 `wb_data`）、`Command` 两份（`wb_api` 与 `wb_headless::scenario_file`）、`FirstDivergence` 两份（`wb_save` 与 `wb_headless`）；BLAKE3 实现在 `wb_core::blake3`（7ccccd7 已合）、`wb_save::blake3`（自写标量）、`wb_data` 直依赖 `blake3 =1.8.9`、`wb_world::gen::hash::Hasher256`（草案）四处并存，`wb_save::world_hash` 与待合分支 `feat/i1-wbhash` 的 `wb_world::hash` 是两套不同域标签的算法。违反 M-14/SHARED_CONTEXT §15 与 NFR-24。
3. **模块边界与可替换性缺位**：`wb_api` 无 `Renderer`/`UiBackend`/`AudioBackend`/`SaveCodec`/`ContentSource`/`InputBackend`/`SimDriver` 契约；`wb_render::audio::AudioBackend` 在分支合并后已就位，但 `wb_data::load::load_dir` 直接 `std::fs`、`wb_save` 公共 API 暴露测试夹具 `TestSim`/`ReplaySim`、`wb_headless` 重复定义 `SimDriver`/`Command`/`FirstDivergence`；`wb_render` 同时承担地形网格/相机/光照/动画/UI 布局/音频导演（18,277 LOC、1,207 行 pub），`wb_app` 只有 1,113 LOC 的 DemoWorld + 最小 Bevy 截图，**UI 层（UI-SCR-01…31）尚未形成模块结构与契约**。
4. **数据驱动与扩展点未闭合**：`wb_sim` 内仍硬编码大量内容表（`econ` 商品/配方/价格、`life` 参数、`ai::RULES`、`wx` 表、`story` 模式）与独立 DSL 类型（`ai::rules::{RuleDef,Trigger,Effect,Intent}` 与 `wb_data::dsl`/`wb_api::Intent` 同名异义）；`wb_sim::freq` 自带 `freq.ron` 极简解析器（解析职责应归 `wb_data`）。与铁律 7「新增内容 0 行 Rust」和 NFR-04 有差距。

**评分（首轮基线，10 分制）**：依赖方向 9.5｜契约与类型归属 5.5｜接口可替换性 5.0｜模块边界与规模 5.5｜数据驱动/扩展点 5.5｜UI 可维护性 3.0｜文档与门禁 5.5｜**综合 6.0**。

**问题计数：P0 × 6、P1 × 14、P2 × 9**（编号见 §4）。

**最重要的 3 条整改建议**：
1. **先立组合根与真接口（P0-1）**：在 `wb_sim` 建 `Simulation`（持有 `WorldMap`+`EditState`+`Scheduler`+`CommandQueue`+`LifeState`+`EconState`+`AiState` 等）并实现 `wb_api::{ViewSource, SaveSectionProvider, PowerHandler, SnapshotSource, HookHost}`；把 `wb_headless::SimDriver` 上移至 `wb_api`（或 `wb_sim::SimControl`），`wb_headless` 与 `wb_app` 都只通过同一契约驱动内核；`DemoWorld`/`ToyDriver` 降级为 `examples/` 或 `feature = "fixtures"`。
2. **哈希与共享类型单源（P0-2/P0-3/P0-4）**：按 M-14 收口——`wb_core::blake3` 唯一哈希实现；`wb_api` 收拢 `StateHash/PartsHash/HashCadence/FirstDivergence` 与 `Cell/Layer(六层)/Phase/Q12/Intent` 单一类型；`wb_world::hash` 唯一 `world_hash` 实现；`wb_save` 只引用并删除自建 `blake3`/`HashCadence`/`FirstDivergence`/`world_hash`；`wb_data` 去掉 `blake3` crate 直依赖改 `wb_core::blake3`；`wb_sim::ai` 删除平行 DSL 改用 `wb_data::dsl` + `wb_api::Intent`。须在合并 `feat/i1-wbhash`、`feat/i3-wbnet` 前完成，否则金值与存档格式会二次返工。
3. **UI 边界先行（P0-6）**：在第一张真实页面（UI-SCR-01/02/04）开工前，先落 `wb_app::ui` 骨架：`UiState`（纯视图状态，不入档/不入哈希）+ 只读 `ViewModel` + `UiAction → wb_api::Command` 的唯一写通道 + `UiBackend` trait + `ScreenRegistry/PanelRegistry/WidgetRegistry`；`wb_render::ui` 只保留渲染侧布局/文本度量常量，不承载屏幕逻辑。

---

## 1. 现状 AS-IS 测绘

### 1.1 快照、方法与口径

- 方法：`cargo metadata --no-deps --format-version 1 --offline` 读取 13 个 workspace 成员的真实依赖；对每个 crate 的 `src/` 与 `tests/` 统计 `pub` 行、`#[test]`、`pub mod`/`pub use`；用 Python 正则剥离测试段与单行注释后统计**非测试库代码**的 `wb_*::` 引用，与 Cargo 声明依赖对照得出「空壳边 / 实际使用边」；只读检查 `feat/*` 在飞分支的模块与公共类型清单（`git diff --name-only main...<branch>` + `git show` + `git grep`），用于合并窗口预检。
- 说明：LOC 含注释/文档/内嵌测试，仅作规模量级参考；「pub 行」指行首为 `pub` 的声明行（含 `pub fn/const/struct/enum/trait/type/mod/use` 与 pub 字段），不是精确 API 面计数。所有度量在 `main @ d422a0c`。

### 1.2 crate 度量表（`main @ d422a0c`）

| crate | 层（R0） | 文件数 | LOC | pub 行 | pub 项明细（mod/use/fn/type/const） | `#[test]` 属性 | 状态 |
|---|---|---:|---:|---:|---|---:|---|
| `wb_core` | L0 | 11 | 7,688 | 259 | 10 / 10 / 158 / 28 / 124 | 148 | 已实现（含 `blake3.rs` 1,365 行，7ccccd7 合入） |
| `wb_api` | L1 | 7 | 2,106 | 227 | 6 / 7 / 17 / 61 / 38 | 13 | 已实现（纯类型+占位，42 处 `TODO(v0.3)`） |
| `wb_data` | L1 | 16 | 12,192 | 823 | 16 / 12 / 178 / 102 / 88 | 64 | 已实现（5e37b6e 合入；`validate.rs` 4,056 行） |
| `wb_world` | L2 | 34 | 26,961 | 1,394 | 23 / 23 / 448 / 80 / 309 | 196 | 已实现（含 `gen`/`elem`/`edit`；`hash` 待合） |
| `wb_path` | L2 | 8 | 7,014 | 378 | 7 / 8 / 185 / 42 / 67 | 64 | 已实现（`Cell`/`Layer` 仍本地占位） |
| `wb_sim` | L3 | 38 | 38,463 | 2,119 | 40 / 36 / 707 / 205 / 611 | 287 | 已实现（freq/schedule/timewheel/command/budget/econ/life/ai/story） |
| `wb_save` | L3 | 12 | 8,945 | 503 | 11 / 11 / 164 / 38 / 141 | 63 | 已实现（含自写 `blake3`、`world_hash`、`fixture`） |
| `wb_narrative` | L3 | 10 | 5,774 | 421 | 9 / 9 / 201 / 52 / 118 | 89 | 已实现（ec15ce0 合入；`hash` 走 `wb_save::blake3`） |
| `wb_net` | L3 | 1 | 17 | 0 | 0 / 0 / 0 / 0 / 0 | 0 | **占位**（`feat/i3-wbnet` 在飞，16 文件） |
| `wb_mod` | L2 | 1 | 19 | 0 | 0 / 0 / 0 / 0 / 0 | 0 | **占位**（`feat/i2-wbmod` 在飞，17 文件） |
| `wb_render` | L4 | 25 | 18,277 | 1,207 | 21 / 21 / 339 / 104 / 539 | 134 | 已实现（4122a55 合相机/瓦片/实例/光照；5bc164b 合音频数据层） |
| `wb_app` | L4 | 2 | 1,113 | 47 | 0 / 0 / 13 / 4 / 10 | 7 | 最小骨架（DemoWorld + 可选 Bevy 首屏截图；**无 UI 模块**） |
| `wb_headless` | L4 | 10 | 7,693 | 447 | 8 / 8 / 79 / 33 / 9 | 80 | CLI 骨架（`ToyDriver` 占位，真实内核未接） |
| **合计** | — | **175** | **136,262** | **7,673** | — | **1,145** | 13 active，无 `wb_script` |

### 1.3 依赖方向（声明层 vs 实际使用层）

**声明依赖图（`cargo metadata`，全部为 R0 允许子集）**：

```text
                         wb_core (L0, 零第三方依赖)
                        /   |    |     \        \
                  wb_api wb_data wb_world wb_path
                 /  |  \   /      \       \       \
        wb_render   |   wb_save   wb_sim ──────────┘ (声明但未使用)
        wb_mod      |   wb_net    wb_narrative
                       wb_app → wb_core + wb_api + wb_render (+ optional bevy =0.20.1, feature bevy_view)
                       wb_headless → wb_core + wb_api + wb_world + wb_sim + wb_path + wb_data + wb_save
```

逐边声明（`cargo metadata` @ d422a0c）：

```text
wb_core      → (无)
wb_api       → wb_core
wb_data      → wb_core, wb_api, serde=1.0.230, ron=0.12.3, blake3=1.8.9   ← 第三方仅此 crate（默认 feature）
wb_world     → wb_core
wb_path      → wb_core
wb_sim       → wb_core, wb_api, wb_data, wb_path, wb_world
wb_save      → wb_core, wb_api, wb_data, wb_world
wb_mod       → wb_api, wb_core, wb_data          （占位）
wb_net       → wb_api, wb_core, wb_save          （占位）
wb_narrative → wb_api, wb_core, wb_save
wb_render    → wb_api, wb_core
wb_app       → wb_api, wb_core, wb_render, optional bevy (feature bevy_view，默认关)
wb_headless  → wb_api, wb_core, wb_data, wb_path, wb_save, wb_sim, wb_world
```

**判定**：
- **零反向依赖、零循环依赖**；无 `wb_script`；默认 feature 下第三方依赖仅 `wb_data` 的 `serde/ron/blake3`（`cargo tree` 默认闭合；`bevy` 仅 `wb_app` 可选 feature）。✅
- **但声明图是「预留边图」，不是真实耦合图**。剥离测试与注释后的非测试库代码引用如下（`→` 实际使用；`⇢` 仅 `use wb_x as _;` 空壳边）：

```text
wb_core      → (无)
wb_api       → wb_core
wb_data      → wb_core, wb_api
wb_world     → wb_core                        （配合 34 个文件；wb_api/wb_data 未声明）
wb_path      → wb_core                        （Cell/Layer 本地占位；wb_api 未接入）
wb_render    → wb_api                        （⇢ wb_core）
wb_narrative → wb_core, wb_api, wb_save      （wb_save 仅用于 `wb_save::blake3::hash`）
wb_sim       → wb_core, wb_api               （⇢ wb_data, wb_path, wb_world 全部为空壳边）
wb_save      → wb_core, wb_api, wb_world     （⇢ wb_data 空壳边）
wb_app       → wb_api, wb_render             （⇢ wb_core）
wb_headless  → wb_core                       （⇢ wb_api, wb_data, wb_path, wb_save, wb_sim, wb_world 全空壳）
wb_mod       → (空占位)
wb_net       → (空占位)
```

- **空壳边（hollow edges）统计**：`wb_sim` 3 条（wb_data/wb_path/wb_world）、`wb_headless` 6 条、`wb_save` 1 条（wb_data）、`wb_render` 1 条（wb_core）、`wb_app` 1 条（wb_core）、`wb_mod` 3 条、`wb_net` 3 条。空壳边不违反 R0，但让 CI 依赖门禁与 `cargo tree` 看起来「已集成」而实际零调用；应建立「hollow-edge 清单 + 到期清理」或要求真实使用时才声明（P1-1）。
- **层次泄漏/反向**：`wb_render` 只依赖 `wb_api/wb_core` 且 `tiles.rs` 只通过 `&dyn WorldView`/`wb_api::{Cell,ChunkCoord,EntityView,TerrainView}` 读取，✅ 无 `wb_world/wb_sim/wb_save`；`wb_world`/`wb_path`/`wb_data` 无 bevy/IO 依赖；`wb_sim` 无 save/net/mod/narrative/render 依赖。**声明层无越层**；真正的问题是**下层之间的横向类型碎片**（见 §1.5）与**跨层契约未接线**。

### 1.4 各 crate 职责与公开接口（摘要）

- **`wb_core`（L0）**：`ids`（`PermId`/域 ID/`Handle`/`OrderKey`）、`slotmap`、`rng`（`stream`/`derive_seed`/`Pcg32`/`SplitMix64`）、`hash`（FNV/wyhash/mix64/`Digest32`/`Blake3Hasher`/`hash_bytes`）、`blake3`（纯 Rust BLAKE3，`Hasher`/`hash`/`hash_keyed`/`hash_derive_key`）、`fixed(::Q12)`、`math`、`sys`（73 个 `SystemId`+`FreqSpec`/`DEFAULT_FREQ_SPECS`/`Phase`）、`time`、`error`。公开面 259 行 pub；零第三方依赖。问题：`Phase` 在 `wb_core::sys` 与 `wb_sim::phase` 重复；`blake3` 与 `wb_save::blake3` 重复；`CoreError` 使用度低。
- **`wb_api`（L1）**：6 模块 `ids/view/power/ui/command/content`，`pub use *` 平铺；`WB_API_VERSION=1`。trait：`WorldView`、`ViewSource`、`PowerHandler`、`HookHost`、`SectionWriter`、`SnapshotSource`、`SaveSectionProvider`。无任何生产实现；`SaveError(pub &'static str)` 为占位；`PowerEffects`/`Resolution`/`PreviewState` 零字段；`WorldView` 无分页游标；`CommandKind` 仅 `Power(PowerOp)`；42 处 `TODO(v0.3)`。`content::{SpeciesId,TraitId,Tag,LocaleKey}` 为 `pub String` newtype 占位。
- **`wb_data`（L1）**：`schema`（`CreatureDef`/`RuleDef`/`BiomeDef`/`PowerDef`/`GoodDef`/`RecipeDef`/`SpeciesPrototype`/`Registry`）、`dsl`（闭合 `Condition` 51 + `Effect` 51 + `Trigger`）、`load`（Stage 0–5、RON、`load_dir` 使用 `std::fs`）、`validate`（4,056 行、`ContentDiagnostic`）、`index`（倒排/周期桶/`PairCache` Mutex）、`hash`（blake3 分层）、`patch`、`q12`（本地 `Q12`）、`generator`、`api`（桥接 `wb_api`）。依赖 `wb_core/wb_api/serde/ron/blake3`。问题：`std::fs` 入库；`blake3` 直依赖；`Q12` 重复；`validate.rs` 超大；`wb_data::patch::{PatchOp,PatchList,PatchValue}` 与在飞 `wb_mod` 同名。
- **`wb_world`（L2）**：`terrain`（16 B `TerrainBase`、`Layer` 字段分层枚举）、`chunk`、`grid`（`WorldMap`/`WorldGrid` 别名）、`eco`、`elem`（24 元素表/`ElemChunk`/`FieldPair`/`bridge::{BridgeSink,TileRead,CellCoord}`）、`gen`（17 步管线、`GenOutput`、`world_hash_draft`/`content_hash`、`gen/hash::Hasher256`）、`edit`（`EditState::edit(&mut WorldMap, EditOp)`、`EditLog`、`rehydro_step/full`）。**未实现 `PassGrid for WorldMap`**；`gen` 与 `edit` 是「世界构造/编辑」而非运行期；`pub mod worldgen` 与 `pub use r#gen::*` 形成三重路径。
- **`wb_path`（L2）**：`PassGrid`（仅 `TestGrid` 实现）、`AStar`/`SparseJob`/`AStarState`、`FlowField`/`FlowCache`、`PathQueue`、`SpatialBuckets`、`RegionIndex`、本地 `Cell`/`Layer` 占位（6 层，待 `wb_api::Layer` 支持）。`queue::tick` 无条件下 `Instant::now()` 仅作遥测。问题：与 `wb_world` 解耦靠 `PassGrid`，但无任何 `WorldMap` 实现，且因 R0 禁止 `wb_world → wb_path`，`wb_world` 无法直接实现该 trait（孤儿规则/依赖方向冲突，需裁决）。
- **`wb_sim`（L3）**：`phase`（独立 `Phase`）、`freq`（`FreqTable` + `FREQ_RON_DRAFT` 极简 `freq.ron` 解析器）、`schedule`（`Scheduler`/`SystemExecutor`/`PhaseObserver`）、`timewheel`、`command`（`CommandQueue`，复用 `wb_api::{Command,CommandBatch,...}`）、`budget`、`econ`（16 商品/14 配方/`Market`/`Settlement`/`Ledger`/`Price(pub i64)`）、`life`（`Person`/`Needs`/`Health`/`Mood`/`RelGraph`/`LifeEvent`）、`ai`（`utility`/`rules` 自有 `RuleDef/Trigger/Effect/Intent/CondAtom/Cmp`/`claim`/`life`/`step`）、`story`（`HistoryEvent`/`Chronicle`/`Observer`/`sift`）。**无 `Simulation` 组合根；无 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`SnapshotSource` 实现；无 `Publish` 子步发布器；`wb_world/wb_path/wb_data` 未实际调用**。大量内容常量硬编码。
- **`wb_save`（L3）**：`container`（WBSV 0–22 + TOC + footer，纯 bytes 无 I/O）、`sections`、`terrain`（18A 平面 RLE/RAW，直接读写 `wb_world::ChunkHot`/`EcoLayer`/`WorldMap`）、`entities`（`TestEntity`/`EventRecord`）、`world_hash`（`world_hash`/`parts_hash`/`state_hash_light`/`HashCadence`/`FirstDivergence`/`StateHash` 再导出）、`replay`（NWRP、`ReplaySim` trait）、`migrate`、`blake3.rs`（自写标量）、`fixture`（`TestSim`）。公共根导出 `TestSim`、`ReplaySim`、`world_hash(meta, grid, &[TestEntity], &[EventRecord], domain)` —— 测试实体类型进入生产签名。
- **`wb_narrative`（L3）**：`value`（自有 JSON `Value`）、`hash`（`digest32` 委托 `wb_save::blake3::hash`）、`types`（`NarrativeRecord`/`ExternalInput`/`NarrativeLog`）、`context`、`schema`、`adjudicator`、`provider`（`NarratorProvider` trait + 模板/桩实现）、`recording`（录制键/回放）、`gateway`（模式路由/熔断/预算）。注入 `Option<Box<dyn NarratorProvider>>`，边界设计良好；问题：为哈希依赖 `wb_save` 内部模块。
- **`wb_render`（L3/L4 表现层）**：本轮合并后含 `camera`（`PixelCamera` 连续缩放/锚点/像素完美）、`tiles`（32×32 块可见性/网格/LOD/缩略图/聚合，只读 `WorldView`）、`instance`（48 B `WbInstance`/基数排序/`BatchPlan`）、`lighting`、`palette`、`quality`、`anim`、`atlas`、`ui`（仅 `UiRect`/`UiLayout`/`UiScale`/`measure_text`/`UiInstance` 与常量）、`audio`（`AudioDirector`/`AudioBackend`/`NullBackend`/cue 表 270 条/`CueKind` 与 `wb_api::CueKind` 同名）、`shaders`、`vec`。只依赖 `wb_api`（`instance.rs:35 use wb_api::PermId`、`tiles.rs:18`）+ 空壳 `wb_core`。**无 Bevy/wgpu 依赖；所有渲染为 CPU 侧数据契约**。问题：单个 crate 同时承载地形/相机/光照/UI 布局/音频/图集/动画，18,277 LOC、pub 面 1,207 行；`ui` 无任何 backend/屏幕契约；`atlas` 文件与在飞 `feat/i5-atlas` 的 `atlas/` 目录冲突；`AudioBackend` 位于 `wb_render::audio`（可接受，但 `KiraBackend` 将在 `wb_app`）。
- **`wb_app`（L4）**：`lib.rs` 为 `DemoWorld`（实现 `WorldView`）、程序化 512² 图集、`build_scene`/`run_smoke`/`parse_args`；`main.rs` 可选 `bevy_view` 启 1280×720 窗口 + 截图。无 `SimBridge`、无 `UiPlugin`、无输入/相机控制/存档/设置/任何 UI-SCR；公共面几乎全是 demo 函数。`bevy` 为 `optional` + `feature bevy_view`，默认关闭（符合 NFR-27）。
- **`wb_headless`（L4）**：`cli`/`scenario_file`（自有 `Command`/JSON 子集解析器）/`driver`（自有 `SimDriver` trait，`state_hash()->u64`）/`runner`/`bench`/`report`（自有 `FirstDivergence`）/`json`/`toy`（`ToyDriver`）。只实际使用 `wb_core`；6 条空壳依赖边。`data_hash/content_hash/rule_hash` 用 FNV-1a 128 占位、`state_hash` 用 u64 占位；无真实 `wb_sim` 适配器。
- **`wb_mod` / `wb_net`**：占位（19/17 LOC），在飞分支已实现但未合入 `main`。

### 1.5 分层与边界问题清单（类别 A–G）

- **A 依赖方向**：无反向/环/越层（通过）。空壳边 7 个 crate 共 18 条（P1-1）。`wb_world` 无法实现 `wb_path::PassGrid`（P0-5）。
- **B 接口可替换性**：`wb_api` 7 个 trait 生产实现数 = 0；`wb_save::ReplaySim`、`wb_headless::SimDriver` 为服务层私有 trait；无 `Renderer/UiBackend/AudioBackend(api层)/SaveCodec/ContentSource/InputBackend/SimDriver` 契约；无渲染 pass/屏幕/面板注册表（P0-1、P0-6、P1-4、P1-8）。
- **C 类型归属冲突（跨 crate 同名异义/重复定义）**：

| 名称 | 定义处 | 冲突点 |
|---|---|---|
| `Layer` | `wb_api/src/ids.rs:83`（Ground/Sky/Cave 3 变体）；`wb_path/src/types.rs:92`（Ground/Water/Bed/Air/Cave/Sky 6 层）；`wb_world/src/terrain.rs:512`（Hot/Warm/Cold/Derived） | 三义同名；`wb_api::Layer` 3 变体与 00 §2 / 09 §1.2 六层冲突，阻塞 `wb_path` 切换 |
| `Cell` / `CellCoord` / `CellPos` | `wb_api/src/ids.rs:122`；`wb_path/src/types.rs:44`；`wb_world/src/elem/bridge.rs:25`；`wb_world/src/edit/op.rs`（`CellPos`） | 四套坐标类型（u16 vs u32），API 寻址基础类型未统一 |
| `Phase` | `wb_core/src/sys.rs:38`；`wb_sim/src/phase.rs:49` | 两份 8 阶段枚举 + 互转函数 |
| `Q12` | `wb_core/src/fixed.rs:78`；`wb_data/src/q12.rs:18` | 两份定点类型（`wb_data` 为 serde 另起一份 + `to_core/from_core`） |
| `Command` | `wb_api/src/command.rs:52`；`wb_headless/src/scenario_file.rs:99` | 场景文件 DSL `Command` 与契约 `Command` 同名 |
| `FirstDivergence` | `wb_save/src/world_hash.rs:349`；`wb_headless/src/report.rs:387`；待合 `feat/i1-wbhash` `wb_world::hash::FirstDivergence` | 三份不同字段集 |
| `HashCadence` | `wb_save/src/world_hash.rs:133`（enum）；待合 `feat/i1-wbhash` `wb_world::hash::cadence`（struct）；在飞 `feat/i3-wbnet`（本地） | 两种不兼容形状 |
| `Needs`/`LifeEventKind` | `wb_sim/src/life/needs.rs:269` / `life/events.rs:37`；`wb_sim/src/ai/utility.rs:108` / `ai/life.rs:77` | 合并 `a74f142` 后在**同一 crate** 内出现两套 |
| `Intent`/`Effect`/`Trigger`/`RuleDef`/`Cmp`/`NeedKind`/`PeriodicBucket` | `wb_sim/src/ai/rules.rs:745/904/128?/932/215`、`ai/utility.rs:108`；对照 `wb_api/src/command.rs:147`、`wb_data/src/dsl/atoms.rs:128/434`、`wb_data/src/schema/rule.rs:21` | 平行 DSL 与契约/内容 DSL 同名异义（P0-4） |
| `CueKind` | `wb_api/src/view.rs:167`；`wb_render/src/audio/cue.rs` | 音频 cue 类型与视图感知 Cue 同名（可读性问题，建议改名 `AudioCueKind`） |
| `Reaction`/`Recipe`/`Settlement` | `wb_world/src/elem/table.rs:1087` vs `wb_data/src/schema/content.rs:274`（`ElemReaction` 别名 `Reaction`）；`wb_sim/src/econ/recipe.rs:22` vs `wb_data` `RecipeDef:421`；`wb_sim/econ/settlement.rs:150` vs 在飞 `feat/i6-poli::Settlement` | 内容定义与运行态同名 |
| `Hasher` | `wb_core/src/blake3.rs`；`wb_save/src/blake3.rs` | BLAKE3 双实现同类型名 |

- **D `pub` 面过大与封装泄漏**：`wb_world` 1,394 行 pub（`WorldMap::chunks(&self)->&[Chunk]`、`eco_mut()`、`active_chunks()` 暴露内部容器；根 re-export 约 100+ 符号；`pub mod worldgen { pub use crate::r#gen::*; }` 通配）、`wb_sim` 2,119 行 pub（10 个 pub 模块 + 36 条 `pub use` 根平铺；`ai::rules` 3,303 行、`story/event.rs` 2,244 行）、`wb_render` 1,207 行 pub（21 pub mod + 21 pub use）、`wb_data` 823 行 pub（`validate.rs` 4,056 行、178 个 pub fn，多为本应 `pub(crate)` 的校验函数）。`wb_api` 6 条 `pub use <module>::*;` 通配重导出（`lib.rs:49-54`），任何模块内 helper 都会成为公共 API（P1-10、P1-14）。
- **E `pub use` 重导出混乱**：`wb_api` 通配（见上）；`wb_world` 根 re-export + `worldgen` 别名 + `pub use r#gen` 三路径；`wb_save` 在 `lib.rs:73` 与 `world_hash.rs:45` 双重 `pub use wb_api::{PartsHash, StateHash}`；`wb_mod/wb_net` 在飞分支 `pub use` 平铺。P2-4。
- **F trait 抽象缺位**：见 §1.4/§2.2 对照；补充：`wb_world::gen::validate::HotSource`、`wb_world::elem::bridge::{BridgeSink,TileRead}`、`wb_sim::schedule::{SystemExecutor,PhaseObserver}`、`wb_narrative::provider::NarratorProvider`、`wb_render::audio::AudioBackend` 均为良好边界原型，应推广为全项目模式。
- **G 数据流/IO/确定性/扩展点**：
  - 哈希/BLAKE3 多源（P0-2）：`wb_core/src/blake3.rs`（1,365 行，官方 105 向量）、`wb_save/src/blake3.rs`（自写标量，~805 MiB/s）、`wb_data/Cargo.toml:22 blake3 = "=1.8.9"`（crates.io）、`wb_world/src/gen/hash.rs::Hasher256`（非 BLAKE3 草案）、`wb_narrative/src/hash.rs:27 wb_save::blake3::hash`、待合 `feat/i1-wbhash` 另带自写 `wb_world/src/hash/blake3.rs`（~850 MiB/s）。`world_hash` 两套：`wb_save/src/world_hash.rs:457`（域标签 `WBH1/WBL1`，输入含 `TestEntity/EventRecord`）与 `feat/i1-wbhash` `wb_world::hash::world_hash`（`DOMAIN_WORLD_HASH` + `HASH_SCHEMA_VERSION` + `HashPart` extras），同为 32 B 但字节流不同，合并即金值/回放分歧。
  - IO 边界：`wb_data/src/load.rs:36 use std::fs;`、`read_dir/load_dir` 直接读文件系统（`wb_data` 库内）；`wb_save` 纯 bytes（良好）；`wb_headless` 写报告用 `std::fs`（宿主职责，可接受）；`wb_world/wb_sim/wb_path` 无文件 IO（好）。建议 `ContentSource` trait + 宿主 `FsContentSource`（P1-2）。
  - 墙钟：`wb_path/src/queue.rs:25,682` `Instant::now()` 在库 `tick` 路径（仅遥测/守卫统计）；`wb_sim/econ/state.rs:412` 在 `#[cfg(test)]`；`wb_world/gen/bench.rs` 为独立 bin。建议 Clock/遥测注入或 feature gate（P1-12）。
  - 内容驱动：`wb_sim::econ` 商品/配方/基准价/税率为 `const`/`static`（`RECIPES`、`BASE_PRICE_Q12`、`SPECIALTIES`）；`wb_sim::ai::rules::RULES` 44 条硬编码；`wb_sim::life` needs/mood/thought 常量；`wb_sim::wx` 在飞 `WEATHER_DEFS/HAZARD_DEFS` 常量；`wb_sim::freq::FreqTable::load_ron` 自带解析器；`wb_data` 已具备 schema/validate/index，但 `wb_sim` 未接入。违反铁律 7 / 01 §7.2（P1-3）。
  - 扩展点：`SystemId`/`FreqSpec`/`SystemExecutor`（系统注册）已有；`wb_narrative::NarratorProvider`（LLM 适配）已有；`AudioBackend`（音频后端）已有；`NarratorProvider` 注入模式可复制到 `ContentSource/Renderer/UiBackend/InputBackend/SaveCodec`。Mod 钩子 `HookHost/HookId` 仅有类型，未接 dispatch；Mod 系统 ID 分配在飞 `feat/i2-wbmod`。

### 1.6 在飞/待合并分支的冲突预检（合并窗口立即处理）

| 分支（tip） | 新增/改动模块 | 公共类型与冲突点 | 合并时立即处理 |
|---|---|---|---|
| `feat/i1-wbhash`（cbce11c） | `wb_world::hash/{mod,world,state,cadence,canonical,blake3}.rs` | `HashCadence`（struct，字段 `state_hash_period/world_hash_period/on_*`）与 `wb_save::world_hash::HashCadence`（enum）不兼容；`FirstDivergence` 第三份；`StateHash` 与 `wb_api::StateHash` 同名；自带 `blake3.rs` 与 `wb_core::blake3` 重复；`world_hash` 域标签与 `wb_save` 不同 | **P0**：先按 M-14 收口（`wb_core::blake3` 唯一、`wb_api` 纯类型、`wb_world::hash` 唯一实现、删 `wb_save` 自造），再合并；否则金值/存档/回放全部二次重录 |
| `feat/i3-wbnet`（7d147ac） | `wb_net` 16 文件 | `BatchVerdict`/`CommandEnvelope`/`Reader`/`Writer` 与 `wb_sim::command`/`wb_save::codec` 同名；`HashCadence`/`HashKind`/`StateHash` 本地副本；`PlaceholderDigest32` 占位哈希 | 合并后改用 `wb_api::{StateHash,PartsHash,HashCadence}` + `wb_core::blake3`；不要引入本地 `HashCadence` |
| `feat/i2-wbmod`（1c89032） | `wb_mod` 17 文件 | `PatchOp`/`PatchList`/`PatchValue` 与 `wb_data::patch` 同名；`ModId` 与 `wb_core::ModId` 同名？；`ModSysId` 本地占位；依赖 `serde/ron` 需补 CI 白名单 | 合并后 `wb_mod` 复用 `wb_data::patch` 或明确改名（`ModPatchOp`）并消灭 `ModSysId` 占位（切 `wb_core::SystemId`）；更新 CI `normal_third_party` |
| `feat/i6-wx`（a8074d7） | `wb_sim::wx` | `HazardKind` 与 `wb_sim::life::health::HazardKind` 同名；`IgniteCause` 与 `wb_world::elem::bridge::IgniteCause` 同名；`WeatherKind/WeatherDef/...` 应入 `wb_data` 内容表 | 合并前统一 `HazardKind`（单一 owner）与事件源枚举；`WEATHER_DEFS/HAZARD_DEFS` 计划迁移 `wb_data` |
| `feat/i6-poli`（46a0b23） | `wb_sim::poli` | `Settlement` 与 `wb_sim::econ::Settlement` 同名；`LifeEvent` 与 `wb_sim::life::LifeEvent` 同名；`ChronicleEntry` 与 `wb_sim::story::ChronicleEntry` 同名；`FaithState` 与 `wb_api::FaithId` 协调 | 合并前改名/归并（`econ::Settlement` vs `poli::Settlement` 明确为一或分层）；避免与 story/econ 双 owner |
| `feat/i6-story`（284e506） | `wb_sim::story` | `RelKind` 与 `wb_sim::life::relations::RelKind` 同名；`CmpOp`/`EventKind` 与 `wb_data`/`wb_sim::life` 近似；`HistoryEvent` 建议进 `wb_api`（`EventRef` 只含 id） | 合并前统一 `RelKind`；`HistoryEvent` 若跨 crate（save/narrative）需入 `wb_api` 或 `wb_save` 引 `wb_sim` 反例禁止 |
| `feat/i5-atlas`（6661e8a） | `wb_render::atlas/`（目录） | 与 `main` 现有 `crates/wb_render/src/atlas.rs`（文件）**模块路径冲突**；`AnimState/AnimPlayer/AnimEvent/AnimEventKind` 与 `main` `wb_render/src/anim.rs` 重复；`JsonValue` 与 `wb_headless::json::JsonValue` 重复；`Rect` 与 camera `Rect` 近似 | 合并前决定 `atlas.rs`→`atlas/` 结构、动画类型单一来源（`anim.rs` 与 `atlas::anim` 合一）、JSON 复用；`atlas` 作 `feature = "atlas"` 可选模块 |
| `feat/i6-eco`（6936fdf）/`feat/i6-content`（0f4eb17）/`feat/content-batch2`（6aeb924） | `content/` 内容包 | 内容路径 `content/` 与 `wb_data/data/` 两套数据根；需 `ContentSource` 多根加载 | 合并后统一内容根（`content/` 为正式数据，`wb_data/data` 为测试夹具或迁移），`wb_data::load_dir` 支持多根/宿主注入 |
| `feat/i6-timeline`（33815e5）/`feat/i6-pipeline-roundtrip`（6a2f4dd） | `wb_save::timeline`、全链路往返 | 与 `wb_world::hash`/`wb_proto` 接线 | 合并前先把 hash/save 单源定好，再合全链路测试（否则金值重录） |
| `feat/i6-baseline`（ba33787） | 基准基线文档 | — | 合并后同步 `docs/ARCHITECTURE.md`/`DEV_STANDARDS.md` 度量 |

> 说明：以上预检基于各分支 tip 的 `git show/grep` 只读检查，非完整编译验证；合并前须由各分支实现/审校子进程按本表逐项确认。

---
## 2. 分层目标 TO-BE

### 2.1 L0–L4 分层定义与依赖规则

在 **R0 v0.3.1 的 13 active crate 名单不变**（不新增 `wb_ui`/`wb_engine`/`wb_audio`，不创建 `wb_script`）的前提下，把现有 13 个 crate 归入五层，并按「只向下依赖、横向下不互指」定义规则：

| 层 | 层名 | crate | 核心职责 | 允许依赖（层内/向下） | 禁止依赖 |
|---|---|---|---|---|---|
| **L0** | 基础件 | `wb_core` | ID/世代槽位/确定性 RNG/定点/数学/哈希/BLAKE3/时间/`SystemId`/`Phase`/`FreqSpec`/`Q12` | 仅 `std/core`（零第三方；`blake3` 自实现） | 任何领域 crate、引擎、IO、网络、`HashMap` 迭代序、墙钟 |
| **L1** | 契约与内容 | `wb_api`、`wb_data` | `wb_api`：纯类型+跨层 trait+版本常量（`WB_API_VERSION`），无任何实现；`wb_data`：内容 Schema/RON/校验/索引/内容哈希（`content_hash`/`data_hash`/`rule_hash`）与 Mod 装载的内核侧接口 | `wb_api→wb_core`；`wb_data→wb_core,wb_api`（+ `serde/ron`；`wb_core::blake3`） | `wb_api` 依赖实现 crate/引擎/IO/时钟；`wb_data` 依赖 `wb_world/wb_sim/wb_render`；`wb_data` 内含 `std::fs`（I/O 由 `ContentSource` 注入） |
| **L2** | 世界与模拟 | `wb_world`、`wb_path`、`wb_mod`、`wb_sim` | `wb_world`：地图/字段/生成/元素层/编辑；`wb_path`：寻路与空间索引（只认 `PassGrid`）；`wb_mod`：Mod 清单依赖/overlay 五阶段/SystemId 分配；`wb_sim`：调度/阶段/命令队列/经济/生命/AI/政治/天气/故事**与组合根 `Simulation`** | `wb_world→wb_core,wb_api,wb_data`；`wb_path→wb_core,wb_api,wb_data`；`wb_mod→wb_core,wb_api,wb_data`；`wb_sim→wb_core,wb_api,wb_world,wb_path,wb_data` | 任何 L2 crate 不得依赖 `wb_save/wb_net/wb_narrative/wb_render/wb_app/wb_headless` 或 bevy/wgpu/winit；`wb_world/wb_path` 不互指（见 §2.2 PassGrid 方案） |
| **L3** | 服务 | `wb_save`、`wb_net`、`wb_narrative` | `wb_save`：WBSV 0–22 编解码/迁移/回放/哈希引用（纯 bytes，不做文件 I/O）；`wb_net`：传输/会话/命令定序/快照/epoch；`wb_narrative`：TaskSpec/提案裁决/录制回放/模板 fallback | `wb_save→wb_core,wb_api,wb_world,wb_data`；`wb_net/wb_narrative→wb_core,wb_api,wb_save`（+ 必要的 `wb_world::hash` 类型） | 只经 `wb_api` trait/纯类型与模拟交互；不得依赖 `wb_sim` 内部、bevy、持世界锁；不得拥有第二套 hash/`StateHash` 类型 |
| **L4** | 表现与装配 | `wb_render`、`wb_app`、`wb_headless` | `wb_render`：CPU 侧表现数据契约（相机/瓦片/实例/光照/动画/调色板/UI 布局度量/音频导演数据/着色器文本；无状态、无引擎）；`wb_app`：Bevy 装配根（窗口/输入/UI/渲染/音频/线程桥/SimBridge）；`wb_headless`：无头 CLI/场景/基准/回放 | `wb_render→wb_core,wb_api`；`wb_app→wb_core,wb_api,wb_sim,wb_save,wb_render`（按 feature：`wb_mod/wb_net/wb_narrative`；可选 bevy）；`wb_headless→wb_core,wb_api,wb_sim,wb_save,wb_world,wb_path,wb_data`（可选 net/narrative/mod） | `wb_render` 不得见 `wb_sim/wb_save/wb_world/wb_path`（只经 `WorldView`）；`wb_app` 不直接改模拟状态（只 `Command`）、不把不可见实体映射为 Bevy 实体、不把镜头状态传入模拟；`wb_headless` 不得见 bevy/`wb_render/wb_app` |

**依赖规则 R1–R8（门禁可查）**：
- R1 只允许上表列出的直接依赖；新增边须先改 R0 §3.1。
- R2 禁止任何环；`cargo tree --workspace -p <crate>` 传递闭包不得命中禁止边。
- R3 `wb_core`/`wb_api`/`wb_data`/`wb_path`/`wb_world`/`wb_sim`/`wb_save`/`wb_mod`/`wb_net`/`wb_narrative` 任何 feature 下不得见 `bevy*`/`wgpu`/`winit`。
- R4 `bevy` 仅在 `wb_app` 且 `optional` + `feature = "bevy_view"`（默认关）；`wb_render` 永远零第三方。
- R5 运行时数据流：`Command`/`PowerOp` 经 `CommandQueue` 上行；`FrameDelta`/`FxEvent`/`WorldView` 下行；`Fact`（入哈希）与 `Narrative`（入档不入哈希）分流；表现层不得回调模拟。
- R6 线程模型：单模拟线程（`SimBridge`），UI/渲染主线程；只读快照三缓冲/`ArcSwap`；工作线程不做 GPU 资源。
- R7 直接依赖若为「预留/空壳」必须登记在 `docs/HOLLOW_EDGES.md`（含到期里程碑），每个里程碑清理一批；不得以 `use wb_x as _;` 冒充集成。
- R8 feature 开关：`bevy_view`（wb_app）、`audio`（wb_render::audio 可选，默认开）、`atlas`（wb_render::atlas 可选）、`debug_ui`（wb_app 的 egui 调试面板，仅 debug；发布不链接 egui）、`net`/`llm`/`mods`（wb_app/wb_headless 可选，默认关；`wb_narrative` 默认关）。

**PassGrid 归属的 R0 冲突解决（P0-5）**：R0 `CRATE-04` 禁止 `wb_path → wb_world`，`CRATE-05` 禁止 `wb_world → wb_path`；而 `wb_world` 要在 `WorldMap` 上实现 `wb_path::PassGrid` 在 Rust 孤儿规则下做不到（trait 与类型分属外 crate）。推荐方案（二选一，优先 A）：
- **A（推荐，改 R0 TYPE 登记）**：把 `PassGrid` 及 `Mode`/`Profile`/`Adjacency` 移入 `wb_api::path`（纯 trait/数据），`wb_world` 实现 `wb_api::PassGrid for WorldMap`，`wb_path` 只依赖 `wb_api`。同步把 `Cell`/`Layer` 六层统一到 `wb_api`（消除 `wb_path` 本地 `Cell`/`Layer`）。
- **B（不改 R0）**：在 `wb_sim`（同时依赖 `wb_world` 与 `wb_path`）定义新类型 `WorldPassGrid<'a>(&'a WorldMap)` 实现 `PassGrid`；`wb_headless` 用同一适配器。缺点：多一层 newtype，且 `wb_sim` 承担适配职责。
- 无论 A/B，`wb_world::WorldMap` 的 `revision`/`chunk_revision`/`stand/step/occludes` 需暴露只读方法（现 `chunk_revision` 等在 `Chunk` 上）。

### 2.2 跨层接口契约（trait / 消息 / 事件 / 只读视图）

| 契约 | 归属层/位置 | 关键签名（示意） | 实现方 | 消费方 | 可替换/测试 |
|---|---|---|---|---|---|
| `WorldView` | `wb_api::view`（已有，需扩展） | `tile(Cell)->TerrainView`、`entity(PermId,EntityKind)->Option<EntityView>`、`in_rect/in_radius`（建议返回迭代器/分页游标 `EntityPage`，附 `next_cursor`）、`settlement_summary`、`visible_chunks`；只读、`Send+Sync` | `wb_sim::Simulation`（经快照 `Arc<dyn WorldView>` 发布） | `wb_render`（tiles/UI 布局）、`wb_app` UI、`wb_narrative`（只读投影）、`wb_path`（可选） | 测试替身 `wb_api::testing::MockWorldView`（见 `wb_api` Dummy）；`wb_app::DemoWorld` 为样例 |
| `ViewSource` | `wb_api::view`（已有） | `snapshot(Tick)->Arc<dyn WorldView>`、`frame_delta(since_seq)->Option<FrameDelta>`、`epoch()->u64` | `wb_sim::Simulation` | `wb_app::SimBridge`、`wb_headless`、截图/回放观看 | Mock `ViewSource`；三缓冲/ArcSwap 在 `Simulation::publish` |
| `SimDriver`/`SimControl` | **建议移入 `wb_api::sim`**（现 `wb_headless::driver`） | `init(SimParams)->Self`、`step(&[Command])->StepReport`（或 `step_tick(tick, cmds)`）、`state_hash()->wb_api::StateHash`、`metrics()->Metrics`、`view_source()->Arc<dyn ViewSource>`、`save_provider()->&dyn SaveSectionProvider`、`power_handler()->&dyn PowerHandler` | `wb_sim::Simulation`（独立 `SimHeadlessAdapter`） | `wb_headless`、`wb_app`、测试 harness | `ToyDriver` 降级为 test fixture（feature `fixtures`） |
| `SimEventBus` / `FramePublisher` | 建议 `wb_api::events`（或 `wb_api::view` 扩展） | `publish_snapshot(Arc<dyn WorldView>, tick)`、`publish_delta(FrameDelta)`、`subscribe()->EventRx`；事件分类 `Fact`/`Narrative`/`Fx` | `wb_sim`（Publish 子步调用，阶段 8 末尾） | `wb_app`、`wb_headless`、`wb_narrative`（只读） | 通道接口可 mock；严禁渲染/UI 回写 |
| `PowerHandler` | `wb_api::power`（已有） | `preview(&dyn WorldView,&PowerOp)->PowerPreview`（补 bbox/圆/路径/affected/refuse）、`resolve(...)->Result<Resolution,RefuseReason>`、`apply(&mut World, &PowerOp, ctx)->Receipt`（现签名缺上下文，需补 `tick`/`revision`/`seq`） | `wb_sim::Simulation`（或 `wb_sim::power::Handler`） | `wb_app` UI 工具、`wb_headless` scenario | 单测用纯 `resolve` 等价性（预览/执行同源） |
| `SaveSectionProvider`/`SectionWriter` | `wb_api::command`（已有，需补全签名） | `write_sections(tick,&mut dyn SectionWriter)`、`read_section(id,payload)`；`SectionWriter::write_section(id,version,flags,payload)`（现仅 id,payload） | `wb_sim::Simulation` | `wb_save`（容器构建/读档）、`wb_net` 快照 | `TestSim` 夹具降级测试专用 |
| `SnapshotSource` | `wb_api::command`（已有） | `encode_snapshot(tick)->Result<Vec<u8>,SaveError>`、`content_hash/rule_hash` | `wb_sim::Simulation` | `wb_net`、重连 | 测试替身 |
| `HookHost`/`HookId` | `wb_api::command`（已有） | `emit_intent(Intent)`、`emit_command(Command)`、`rng(purpose)->Rng`；H01–H19 | 宿主注入（`wb_app`/`wb_headless`/`wb_mod` 的实现） | `wb_sim` 钩子点 | 无脚本 VM（`wb_script` 保留不建） |
| **`SaveCodec`/`SaveStore`** | 建议 `wb_api::save`（或 `wb_save` 门面 + 宿主 `SaveStore`） | `SaveCodec::{encode(&dyn SaveSectionProvider, &WorldMeta)->Result<Vec<u8>,SaveError>; decode(&[u8])->Result<Loaded,LoadError>; verify(&[u8])->Result<VerifyReport,...>; migrate(...)}`；`SaveStore::{write_atomic(slot, &[u8])->Result<()>; read(slot)->Result<Vec<u8>>; list()->Vec<SaveSlotMeta>; backup()}` | `Codec`=`wb_save`（纯 bytes）；`Store`=`wb_app`/`wb_headless` 的 `FsSaveStore` | `wb_app` 存读档 UI、`wb_headless`、`wb_net` | `MemorySaveStore` 测 UI/回放；不把 `std::fs` 放进 `wb_save` 核心 |
| **`ContentSource`** | `wb_api::content`（或 `wb_data::source` trait） | `read_all(&self)->Result<Vec<(String,String)>,ContentIoError>`、`roots()->Vec<String>`、`watch()->Option<ContentWatch>`；`FsContentSource`/`MemoryContentSource`/`PackContentSource` | 宿主（`wb_app`/`wb_headless`/编辑器） | `wb_data::load_sources`（纯函数）/`wb_mod` | 现有 `SourceSet` 已是内存源，新增 trait 包住 `read_dir/load_dir` |
| **`Renderer`/`RenderFrame`** | 纯数据 `wb_render`（已有 CPU 契约）；trait 可放 `wb_api::render` 或 `wb_render::backend` | `Renderer::submit(RenderFrame)`/`resize`/`screenshot()->Vec<u8>`；`RenderFrame` 含 `CameraUniforms`/`BatchPlan`/`Mesh`/`LightingUniforms`/`UiFrame`；GPU 实现 `BevyRenderer` 在 `wb_app` | `wb_app`（Bevy/wgpu）；`CpuRefRenderer` 供测试/无头截图 | `wb_app` | 未来替换 wgpu 自研/其它后端不动 `wb_render` 数据层；pass 注册表见 §2.3 |
| **`UiBackend`** | 建议 `wb_api::ui`（或 `wb_app::ui::backend` trait，`wb_render::ui` 只保留布局/度量数据） | `UiBackend::present(&UiFrame)`、`hit_test(&UiFrame, pointer)->Option<UiNodeId>`、`focus/semantics()->UiSemantics`；`UiFrame` 为纯数据节点树（`UiNode{ id, kind, rect, style, text_key, children, actions }`） | `BevyUiBackend`（bevy_ui 0.20.1）在 `wb_app`；`NullUiBackend`/`EguiDevBackend`（仅 debug） | `wb_app` 各屏幕 | 替换 egui 或其它 UI 框架只实现 backend；屏幕逻辑/状态机不依赖 bevy_ui 类型 |
| **`AudioBackend`** | 已有 `wb_render::audio::backend`（保留；可上移到 `wb_api::audio` 若需解耦） | `start(voice,asset_key)`、`stop(voice)`、`set_volume(bus,q12)`、`fade(voice,target_q12,ticks)` | `KiraBackend`（`wb_app`，bevy_kira_audio 0.27.1 + kira 0.12.6）；`NullBackend`（已有） | `wb_app::audio` 驱动 `AudioDirector` | 已有 `NullBackend` 记录调用序列；音频不进 `world_hash`/存档/回放 |
| **`InputBackend`** | 建议 `wb_app::input`（trait 可入 `wb_api::ui` 若需脚本化回放） | `poll(&mut self)->Vec<InputEvent>`（键/指针/滚轮/触控/IME）、`set_keymap(Keymap)`、`rebind(action, chord)`；`BevyInputAdapter` 把 `InputEvent` 归一为 `Action` → `UiAction`/`Command` | `wb_app`（Bevy input）；`ScriptedInput` 供 `--play` 回放/测试 | `wb_app` 路由（先 UI 命中后地图工具） | 输入事件需可被脚本回放与 `--play` 使用（11 §9.11） |
| `PassGrid` | 现 `wb_path::grid` → 建议 `wb_api::path` | `size/profile/stand/step/occludes/chunk_revision/revision/adjacency` | `wb_world::WorldMap`（方案 A）或 `wb_sim::WorldPassGrid`（方案 B） | `wb_path` 算法、`wb_sim` | `TestGrid` 保留单测/基准 |
| `ContentRegistry`/`Index` | `wb_data`（已有 `Registry/Index/QueryCtx`） | `validate()->Vec<ContentDiagnostic>`、`data_hash/content_hash/rule_hash`、`Index::match_event` | `wb_data::load_sources`（纯） | `wb_sim`、`wb_mod`、`wb_app`（只读菜单） | `Loaded` 冻结；热重载走 `wb_mod` 事务 |

### 2.3 接口契约原则（版本化、错误、分发、扩展点）

1. **契约归属**：所有跨 crate 类型/枚举/trait 只放 `wb_api`（或 `wb_core` 基础件）；实现 crate 不得另立同名类型（当前 `wb_sim::ai::rules`、`wb_headless::scenario_file::Command`、`wb_save::HashCadence/FirstDivergence`、`wb_path::Cell/Layer`、`wb_data::Q12` 均违反）。
2. **版本化与向后兼容**：
   - `wb_api`：把 `WB_API_VERSION: u32` 拆为 `WB_API_MAJOR/MINOR`（或 `SemVer` 常量），规则：公共字段/枚举变体**只增不改**（`#[non_exhaustive]` 用于会扩展的枚举/结构）；删改字段/变义 → major+1 并在 23 章 Mod 兼容表登记；`wb_data` 内容 `schema_version` 独立；存档 `format_major/minor` + `migrate()` 链；回放 `NWRP_VERSION`；协议 `NET_PROTOCOL_VERSION`。跨层 `FrameDelta`/`SaveSection`/`UiFrame`/`RenderFrame` 各带 `schema/section version`。
   - 兼容策略：读端「未知段/未知字段跳过并保留（带 `SFLAG_UNKNOWN_OK`）」；`serde(default)` 不得冒充迁移；`ContentDiagnostic` 收集未读字段；契约破坏需在 PR 描述标 `[CONTRACT-CHANGE]` 并更新 R0/类型登记簿。
3. **错误类型统一**：
   - 每 crate 一个 `#[non_exhaustive]` 错误枚举并实现 `Display + std::error::Error`：`wb_core::CoreError`、`wb_world::{WorldError,GenError,EditError}`、`wb_data::ContentDiagnostic`（诊断集，加载不早停）、`wb_save::{LoadError,BuildError,ReplayError}`、`wb_sim::SimError`（建议新增，聚合 `FreqTableError/WheelError/LifeAuditError`）、`wb_narrative::GatewayError/ProviderError`、`wb_net::NetError`。
   - 跨层边界错误：把 `wb_api::SaveError(pub &'static str)` 换成结构化枚举（`Encode/Decode/Io/Version/ContentMismatch{expected,actual}/Unsupported`），或提供 `From<LoadError>/From<BuildError>` 映射；命令失败统一 `RefuseReason`/`Receipt::Refused`；内容失败统一 `ContentDiagnostic`；`wb_headless`/`wb_app` 边界可汇总为 `anyhow`/JSON 报告，但库 crate 不得用 `anyhow`。
   - 禁止 `let _ =` 吞错；`expect` 仅用于「构造后不变式」并写 `// invariant:`。
4. **泛型 vs 动态分发取舍**：
   - **内核热路径（每 tick/每实体/每格）用静态分发**：`SystemExecutor`（闭包/泛型）、`Scheduler::for_each_due`、`world`/`sim` 内部直接调用；避免 `Box<dyn>` 分配与 vtable 开销（零分配门禁 `GATE-07`）。
   - **跨进程/跨层边界用 `dyn` 对象安全 trait**：`Arc<dyn WorldView>`、`&dyn PowerHandler`、`&mut dyn SectionWriter`、`Box<dyn NarratorProvider>`、`&mut dyn AudioBackend`、`&mut dyn UiBackend`、`&mut dyn ContentSource`；便于宿主替换与测试 mock。
   - **封闭集合用枚举不用 trait**：`CommandKind`、`IntentKind`、`RefuseReason`、`OverlayId`、`ToolKind`、`UiAction`；扩展走 `#[non_exhaustive]` + 版本。
   - **对象安全约束**：泛型方法不入 `dyn` trait；`WorldView: Send + Sync`；`ViewSource` 返回 `Arc` 以跨线程快照。
5. **扩展点（必须在契约/bootstrap 层注册，不得硬编码）**：
   - **Mod/插件钩子**：`HookHost`/`HookId` H01–H19 + 宿主注入 `HookDispatch`；`wb_mod` 五阶段 overlay；`SystemId` 0x8000–0xFFFF Mod 分配表随段 17 入档；`Fact::ModFault`。
   - **System 注册表**：`wb_core::sys::SystemId`（唯一真源，73+MOD）+ `FreqSpec`/`DEFAULT_FREQ_SPECS` + `wb_sim::schedule::Scheduler` 注册、`Phase` 唯一（`wb_core`）；新系统走 R0 `C-02` 追加流程。
   - **UI 注册表**：`ScreenRegistry`（UI-SCR-01…31 页面）、`PanelRegistry`（HUD/观察器/聚落/政权/时间轴等）、`WidgetRegistry`、`ToolRegistry`（`toolbar.ron`/`powers.ron` 派生）、`LayerRegistry`（11 §4）、`ThemeRegistry`/`LocaleRegistry`（`theme.ron`/`lang/*.ron`）。
   - **内容注册表**：`wb_data::Registry`（Creature/Rule/Biome/Power/Good/Recipe/Prototype/…）；加载期 `validate()` + `data_hash`；`content_hash` 分层（source/data/rule）；新增普通物种/规则/建筑/物品只改 RON+本地化+测试夹具（0 行 Rust）。
   - **渲染 pass/层注册**：`RenderLayer` 11 层固定顺序（`wb_render::layer`）+ `RenderPassId`/`PassRegistry`（tile/entity/lighting/weather/ui/overlay）；新 pass 只注册不侵入主循环；着色器文本放 `wb_render::shaders`。
   - **存档段注册**：段 0–22 由 `wb_save::sections` 单一表；未知段（id>22 with `SFLAG_UNKNOWN_OK`）跳过并保留；新增段走 R0 `C-03/SAVE-*` 变更流程。
   - **音频 cue/事件注册**：`wb_render::audio::{table,event}` 表 + `AudioDirector`；新音效改表不改导演。
   - **世界生成步骤**：17 步固定（`wb_world::gen::Pipeline`），Mod/地图生成扩展走 `GenParams` + 生成后编辑（`WorldMap::edit`），不随意插入步骤。
6. **可替换性验证**：每个 trait 至少 1 个 `Null*`/`Mock*` 实现 + 1 个真实实现；接口变更需跑 `check_layering` 与 `cargo doc --no-deps`；每年/每里程碑做一次「替换演练」（如把 `BevyUiBackend` 换 `EguiDevBackend` 仅改 wb_app 装配）。

---

## 3. UI 模块与可替换更新专章

### 3.1 现状

- `wb_render::ui`（`crates/wb_render/src/ui.rs`，561 行）只是**布局与度量常量/纯数据**：`UiRect`、`Anchor`、`SafeArea`、`UiScale`、`UiLayout`、`PixelFontMetrics`、`measure_text`、`UiInstance`（40 B），以及常量 `UI_FRAME_BUDGET_MS=1.0`、`MAX_FONT_ATLASES=4`、`MAX_FONT_HANDLES=2`、`HUD_REFRESH_MS=125`、`OVERLAY_BAKE_THROTTLE_MS=5000`、`MINIMAP_TERRAIN_REFRESH_MS=1000`、`MINIMAP_OVERLAY_REFRESH_MS=100`、`MINIMAP_SIZE=200`、`UI_GRID_PX=8.0`、`MIN_HIT_TARGET_DESKTOP=32.0`、`MIN_HIT_TARGET_TOUCH=44.0`、`MIN_BODY_TEXT_PX=12`。**没有任何 screen/panel/widget/backend trait 或节点树**。
- `wb_app`（`lib.rs` 864 行 + `main.rs` 249 行）只有 `DemoWorld`（`impl WorldView`）、程序化 512² 图集、`build_scene`/`run_smoke`、最小 Bevy 首屏与 `--screenshot`；**没有 `ui` 模块、没有 HUD/面板/输入/路由/主题/i18n/无障碍**；`wb_app` 也尚未依赖 `wb_sim`/`wb_save`。UI-SCR-01…31（GAME_DEV_REQUIREMENTS §1，已扩至 31 页）均为缺口。
- `wb_api::ui` 仅有 `FxEvent/FxKind/OverlayLayer/OverlayId/Tool/ToolKind/PreviewState/Pickable/PickTarget/DebugPanel*`；其中 `PreviewState`/`PowerEffects`/`Resolution` 为零字段占位；`Tool` 的字段与 11 章工具模型仅部分对齐；无 `UiAction`/`UiNode`/`ScreenId`/`PanelId` 契约。
- `wb_render::audio` 已含 `AudioDirector`/`AudioBackend`/`NullBackend`（良好范式：数据/状态机与后端 trait 在表现 crate，真实 Kira 后端待 `wb_app` 实现）。

### 3.2 目标内部结构（`wb_app` 内，不新增 crate）

```text
crates/wb_app/src/
├─ main.rs                 # 入口：解析参数 → AppShell::build(Config) → run
├─ lib.rs                  # 仅 pub mod 与最小 re-export（不暴露 demo 代码）
├─ app/
│  ├─ mod.rs               # AppPlugin（装配顺序：Theme→I18n→Input→Ui→SimBridge→Render→Audio→Debug）
│  ├─ state.rs             # AppState/Route 状态机：Boot→MainMenu→WorldSelect→NewWorld→Loading→InGame→Paused→Ending
│  └─ config.rs            # AppConfig（窗口/画质/语言/存档路径/--screenshot/--play）
├─ bridge/
│  ├─ mod.rs               # SimBridgePlugin：启动模拟线程、SimControl（步进/暂停/倍速）、命令 mpsc
│  ├─ commands.rs          # CommandSink（唯一写出口）：UiAction → wb_api::Command（seq 分配）
│  └─ snapshot.rs          # SnapshotStore：ArcSwap/三缓冲、FrameDelta 应用、epoch 检查、可见实体映射
├─ input/
│  ├─ mod.rs               # InputBackend trait + InputEvent/Action；UiHitFirst 路由（UI 命中优先）
│  ├─ keymap.rs            # keymap.ron 加载/重绑/冲突检测
│  └─ bevy_input.rs        # BevyInputAdapter（键盘/鼠标/滚轮/触控/双击/长按）
├─ ui/
│  ├─ mod.rs               # UiPlugin；UiState（图层/选中/跟随/面板开合/工具/提示条/SpeedMeter/UndoUiState/隐藏 HUD）
│  ├─ backend.rs           # UiBackend trait（present/hit_test/semantics/resize）
│  ├─ backend_bevy.rs      # BevyUiBackend（bevy_ui 0.20.1 + bevy_ui_widgets；玩家 UI）
│  ├─ backend_null.rs      # NullUiBackend（测试/布局快照/无头）
│  ├─ backend_egui.rs      # 仅 #[cfg(feature="debug_ui")] 的调试 backend（F3/egui，不进发布）
│  ├─ node.rs              # UiNode/UiFrame/UiStyle/UiAction（纯数据中间表示）
│  ├─ registry.rs          # ScreenRegistry/PanelRegistry/WidgetRegistry/ToolRegistry/LayerRegistry（RON 驱动）
│  ├─ router.rs            # Screen trait + 栈/返回栈/模态/Overlay 冲突规则（UI-SCR-*）
│  ├─ theme.rs             # Theme（9 令牌+噪点+九宫格）；theme.ron；对比度校验
│  ├─ i18n.rs              # LocaleRegistry（zh-CN/en）、回退链、数字/日期/千分位
│  ├─ a11y.rs              # UiSemantics 树、焦点顺序、减少动效、字号缩放
│  ├─ layout.rs            # 六视口断点（1440/1024/760/390/320/740×360）、安全区、命中尺寸
│  ├─ viewmodel/           # 只读 ViewModel：TopBarVm/ObserverVm/SettlementVm/RealmVm/MinimapVm/ToastVm/TimelineVm
│  ├─ screens/             # 每页一个模块（boot/main_menu/world_select/new_world/in_game/settings/saves/mods/codex/chronicle/timeline/eco/mp_lobby/...）
│  ├─ panels/              # HUD 面板：top_bar/bottom_toolbar/layer_bar/observer/settlement/realm/minimap/toast/tooltip/tutorial/notification_center
│  └─ widgets/             # 通用控件纯 spec：button/icon_button/slot/list/tab/scroll/dropdown/toggle/slider/toast/dialog/progress
├─ render/                 # Renderer 装配：BevyRenderer（消费 wb_render CPU 契约；GPU 资源仅主线程）
├─ audio/                  # KiraBackend 实现 AudioBackend；AudioPlugin；资源键映射
└─ debug/                  # #[cfg(feature="debug_ui")] egui 检查器/性能 HUD
```

要点：
- **`UiNode`/`UiFrame` 为纯数据中间表示**（无 Bevy 类型），`BevyUiBackend` 把 `UiFrame` 映射为 `bevy_ui` 节点（`Node`/`BackgroundColor`/`BorderColor`/`Text`/`ImageNode` 等），`EguiDevBackend` 映射为 egui；屏幕/面板/widget 逻辑不 `use bevy::ui::*`，可脱离窗口测试（布局快照/命中测试/语义树断言）。
- **`wb_render::ui` 职责收窄**：只保留与渲染/像素度量相关的常量与算法（`UiLayout`/`UiRect`/`UiInstance`/`measure_text`/缩放/安全区）供 `BevyUiBackend`/渲染 pass 使用；**屏幕、状态、路由、主题、i18n 全在 `wb_app::ui`**（符合 R0：UI 归 `wb_render::ui`/`wb_app` 插件，不建 `wb_ui` crate）。
- **`wb_app` 公共 API 收窄**：`DemoWorld`/`generate_atlas`/`build_scene`/`run_smoke` 移到 `examples/demo_scene.rs` 或 `#[cfg(feature="demo_scene")]`；`lib.rs` 只导出 `AppConfig`/`run`/`AppState` 等真实入口。

### 3.3 UI 与模拟解耦（只读快照 + 唯一命令出口）

```text
                ┌──────────────────────────── wb_app 主线程 ────────────────────────────┐
 InputBackend → │ InputRouter → UiBackend::hit_test → Screen/Panel/Widget (UiState)      │
                │        │                                   │                          │
                │        └── 地图工具 (Tool) ── PowerOp ──┐    └─ UiAction                 │
                │                                        ▼                               │
                │                           CommandSink (seq, commit_tick=tick)           │
                │                                        │ mpsc                          │
                └────────────────────────────────────────┼──────────────────────────────┘
                                                         ▼
                                         wb_sim 模拟线程 (CommandQueue → 8 阶段)
                                                         │ 阶段 8 末尾 Publish 子步
                                                         ▼
                      SnapshotStore / EventBus ← FrameDelta + FxEvent + Receipts
                                                         │
                                                         ▼
                       ViewModel 派生（只读）→ UiFrame → UiBackend::present
```

硬规则：
- UI **只读** `Arc<dyn WorldView>`/`FrameDelta`/`FxEvent`/`Receipt`；不得持有 `&mut World`、不得 `use wb_sim::*` 内部类型（`wb_app` 可依赖 `wb_sim` 仅经 `wb_api` contract 或 `SimBridge` 封装）。
- UI **只写** `wb_api::Command`（神力/投放/编辑/步进/倍速/暂停/存读/撤销重做/UI 操作不变成世界命令）；`PowerOp` 预览调用 `PowerHandler::preview(&dyn WorldView, &PowerOp)`（同源 `resolve`），回执 `Receipt::{Applied,Refused,Duplicate,Undone}` → toast/tooltip 显示 `RefuseReason` 可读文案。
- `UiState`（选中、图层、跟随、面板开合、提示条、主题、快捷键、SpeedMeter、UndoUiState）**不进存档、不进 `world_hash`、不进回放、模拟线程不知道其存在**（11 §1.3；T-21：`LayerId`/`LayerState` 首版留 `wb_app`/`wb_render` 不进 `wb_api`）。
- 面板数值不得在 UI 侧自行求和/重算；`ViewModel` 只做格式化/投影（对象名、动作/原因/目标/距离/持有物/亲属/经历/所知 vs 世界事实双栏），数据源来自 `WorldView`/`Snapshots`；缺数据显式显示「未知/未观察」，不编造。
- 刷新节流：HUD 事件/定时器驱动 125 ms；覆盖层切层/`revision` 变才重烘，动态层 5 s；小地图地形 1 s / 覆盖层 100 ms；UI 主线程帧预算 ≤1.0 ms（C-04/RENDER-02）。
- 每 tick 不做 UI 全量重建；列表用稳定 ID 差分（`PermId`/`SettlementId` 升序）；`UiFrame` 可做布局快照测试。

### 3.4 UI 后端抽象与替换边界（egui/其它）

- **`UiBackend` trait**（放 `wb_api::ui` 或 `wb_app::ui::backend`，建议放 `wb_app` 并向 `wb_render::ui` 借布局数据；若未来需 `wb_headless` 截图/UI 回放则可上移 `wb_api`）：
  ```rust
  pub trait UiBackend {
      fn resize(&mut self, viewport: [u32; 2], scale_factor: f32);
      fn present(&mut self, frame: &UiFrame, theme: &Theme);
      fn hit_test(&self, frame: &UiFrame, point: [f32; 2]) -> Option<UiHit>; // 屏幕坐标命中
      fn semantics(&self) -> &UiSemantics;
      fn wants_pointer(&self) -> bool; // egui 调试层占用
  }
  ```
- **屏幕/面板/widgt 纯数据层**：`Screen::view(&self, ctx: &ViewCtx) -> UiFrame`、`Panel::view(...)`、`Widget::view(spec) -> UiNode`；事件以 `UiAction` 回调 `Screen::on_action(&mut self, action, ctx) -> Vec<UiEffect>`，由 `router` 转成路由变更或 `CommandSink` 命令。
- **可替换性**：
  - **玩家主 UI**：`BevyUiBackend`（`bevy_ui` 0.20.1 + `bevy_ui_widgets`；`bevy_egui` 仅 `debug_ui`/F3，发布不链接 egui — D-03/BL-C-24）。
  - **调试/替代**：`EguiDevBackend` 仅 `debug_ui`；`NullUiBackend` 供无头布局/命中/语义测试与 `--play` 脚本；若未来替换为自研/其它框架，只实现 `UiBackend` + 同名 `UiFrame` 契约，屏幕/状态机/命令出口不变。
  - **脚本化 UI 回放**：`InputBackend::ScriptedInput` 按 `--play` 脚本注入 `InputEvent`，走同一 `InputRouter`→`UiAction`→`Command` 路径（11 §9.11、NFR-43）。
- **注意**：R0 固定 13 crate、不建 `wb_ui`；若未来 UI 规模需要独立 crate，走 R0 变更而非私建。

### 3.5 主题、皮肤、i18n、无障碍、缩放

- **主题/皮肤**：`theme.ron` 9 令牌（`gold #efd196`/`gold-bright #ffe9b4`/`brass #b28c5c`/`brass-dark #6e5331`/`jade #2c7f6d`/`jade-bright #6fc7aa`/`ink #0d2422`/`paper #efe0bd`/`muted #b9cbbe`）+ 玻璃面/9-patch/噪点纹理；`Theme` 资源化；`palette_lint --scope ui` 校验；UI 颜色与 `wb_render::palette` 64 色板关系按 ART-31/D-ART-02；主题切换不需重编译。
- **i18n**：`lang/zh-CN.ron`、`lang/en.ron`（+ 伪本地化 +30% 测试）；`LocaleKey` 稳定键（`wb_api::content::LocaleKey`）；加载期校验全量 key 覆盖 + 字形覆盖 CI（融合像素 12/24、Noto 子集；缺字回退链；数字等宽千分位）；模板/复数/参数格式统一。
- **输入映射**：`keymap.ron`（动作→按键+修饰键）；启动校验冲突；输入框/IME 组合态暂停全局快捷键；`InputBackend` 归一化 `InputEvent`；`Action` 与 `UiAction` 分离；`--play` 走同一路由。
- **无障碍**：`UiSemantics` 树（role/name/value/focus）；`Tab` 焦点顺序与视觉一致、焦点环 2 px `#ffe9b4`；对比度正文 ≥4.5:1、图标/大字 ≥3:1；「减少动态效果」关闭过渡/脉动/镜头抖动；字号 100/125/150% 不重叠；六视口×字号矩阵测试；色盲模拟（deuteranopia/protanopia）类别可分 + 双编码（色相+明度/线型）。
- **缩放**：`UiScale = clamp(min(w/1440,h/900), 0.75, 1.25)`；图标整数倍显示（16/24/32/48/64）；桌面基准 1440×900：顶栏 40、左图层 160、右面板 360、底栏 56、小地图 200；六视口（1440×900、1024×768、760×1024、390×844、320×640、740×360）按 11 §2.6 切换；桌面最小命中 32×32，触控 44×44；8 px 栅格；正文 ≥12 px（像素档）/13 px（Noto）；不强行让 UI 像素完美（`Val::Px` 逻辑像素，若需像素对齐用 `UiScale` 整数+缩放覆盖，需实测）。

### 3.6 热重载与增量更新策略

- **数据层热重载（安全，默认支持）**：`assets/ui/*.ron`（theme/keymap/toolbar/panels/layout）、`lang/*.ron`、图标映射、音频 cue 表在 **dev feature** 下用 Bevy Asset hot-reload（或 `ContentSource::watch` 轮询）；`schema_version` 校验失败回退到内置默认并弹诊断，不 panic；生产构建可关闭文件监视（减少 IO/体积）。
- **代码层热重载**：不承诺（Rust 静态编译）；更新通过重新构建/发布；Mod 脚本（WASM）deferred，不建 `wb_script`。
- **Mod 热重载**：按在飞 `feat/i2-wbmod` 三档 `ReloadTier`（T0 展示类/本地化即时；T1 内容 overlay 事务替换 + 新内容仅对新建世界/新开局生效；T2 影响模拟的内容需重启世界），默认 `NewWorldOnly`；失败回滚旧 `DataPack`/`content_hash`；加载期间不停模拟线程（只读快照）。
- **增量更新**：
  - `SnapshotStore` 以 `FrameDelta` 按 `Change::{Terrain,Owner,Upsert,Remove}` 增量更新；`prev_seq` 不匹配或 epoch 变化 → 请求完整快照并重建可见实体。
  - UI 列表按稳定 ID 做 keyed diff；只重建脏面板；`HudState` 缓存文本（i18n 变更时失效）。
  - `UiFrame` 支持增量 patch（可选，P2）：`UiPatch::{SetText,SetStyle,Insert,Remove}` 降低大面板重建成本。
  - 覆盖层/小地图按节流 + revision 增量烘焙；世界外不可见实体不建 Bevy 实体。
- **存档兼容**：UI 状态不存档；版本升级时 UI 读取 `SaveMeta` 显示不兼容提示；`theme/keymap` 语言从设置文件读取并向后兼容旧键。

### 3.7 像素完美缩放与 1024²/2048² 地图下 UI 布局规范

- **原则**：UI 是**逻辑像素层**，与**世界像素缩放**正交；世界相机缩放（`wb_render::camera::PixelCamera`：`ZOOM_MIN=0.005`、`ZOOM_MAX=8.0`、`PIXEL_PERFECT_MAX_ZOOM=3.0`、`ZOOM_LADDER`）只改变世界渲染的 `px_per_cell` 与采样策略（整数倍最近邻/像素完美吸附；高于阈值允许过滤），**不影响 UI 布局、不决定模拟 LOD**（D-02/C-03）。
- **世界渲染像素完美**：虚拟画布 `640×360`（`DEFAULT_RT`）/低档 `480×270`；在整数缩放（1×/2×/3×）时 `rt_scale` 与相机吸附到整数屏幕像素保持像素完美；连续缩放锚点保持（鼠标/屏幕中心下的世界点不漂移；见 `PixelCamera::zoom_around`/`SmoothZoom`）；缩放跨过整数档时按 10 章像素圣经切换采样规则并做滞回，避免闪烁。
- **UI 布局与地图尺寸无关**：1024²/2048²（乃至评估 4096²）只改变世界视口内容与数据规模，不改变 HUD 像素尺寸；UI 依据窗口逻辑尺寸选六视口断点（11 §2.6）。
- **小地图/概览**：`MINIMAP_SIZE=200`（1440）/160（1024）/128（760）/隐藏（≤390）；采样用 `wb_render::tiles::bake_thumbnail`/`build_aggregates`（≤350 符号）与 `overview_chain`/`SummaryPyramid` 同源（派生缓存，不入档/不入哈希）；2072 视口框随 `PixelCamera` 实时更新；远景（<4 px/格）用聚合/符号层，不绘制逐格。
- **比例尺**：`px = 100 / 4 × px_per_cell`（1 格=4 m → 25 格），缩放跨整数档吸附 25/50/100/250/500 m；由 `PixelCamera::px_per_cell()` 计算，不硬编码。
- **HUD 缩放**：`UiScale` 在 0.75–1.25 clamp；高 DPI 下逻辑→物理缩放由 Bevy `scale_factor` 处理；若启用「像素完美 UI」需 `WindowResolution::with_scale_factor_override(1.0)` + 整数 `UiScale` 并跑 6 视口×3 字号截图矩阵验证（待实测 GAP-P02）。
- **性能预算约束**：UI ≤1.0 ms/帧（四面板+中文文本）；字体图集 ≤4 张（目标）/ >8 强制砍字号档；字体句柄 ≤2；UI 实例 40 B；HUD 刷新 125 ms；hover tooltip 80 ms 延迟；避免每帧全量重建与逐格覆盖层重烘。

### 3.8 页面归属、注册表与扩展样例

- **UI-SCR 归属**（GAME_DEV_REQUIREMENTS §1，31 页）：`Boot/Loading`(01)、`MainMenu`(02)、`WorldSelect/WorldGallery`(21)、`NewWorld/Presets`(03/29)、`InGame HUD`(04)、`Powers`(05)、`Observer`(06)、`Minimap/Overview`(07)、`Timeline/Replay`(08/23)、`Chronicle/Codex/Search`(09/22)、`Eco Observatory`(10)、`Settings/A11y/Locale`(11/26/27)、`Saves`(12)、`Mods`(13)、`Tutorial Overlay`(14)、`Help/Toasts`(15)、`Debug Panel`(16)、`Notification Center`(17)、`Pause/Ending`(18)、`Branch/If-World`(19)、`Multiplayer Lobby`(20)、`Achievements/Stats`(24)、`Crash Recovery/Safe Mode`(25)、`First Run/Licenses/Credits`(28)、`Story Director Pushes`(30)、`Map/Scenario Editor`(31)。
- **注册表**：`ScreenRegistry` 按 `ScreenId` 注册屏幕工厂与 `Route` 元数据；`PanelRegistry` 按 `PanelId`/锚点/顺序/可见条件注册 HUD 面板（观察器/聚落/政权共用右侧容器）；`ToolRegistry` 从 `toolbar.ron` ∪ `powers.ron.category`（41 必装+E 组 10）∪ 图标目录派生，启动断言三集合相等、无孤儿（11 §5.4、ART-29）；`LayerRegistry` 从 `OverlayId` 派生；新增/调整顺序只改 RON。
- **扩展样例 1（新增页面）**：① 新建 `wb_app/src/ui/screens/codex.rs` 实现 `Screen` trait；② 在 `ScreenRegistry` 注册 `ScreenId::Codex` 与 `Route`（菜单入口/快捷键）；③ 加 `lang/*.ron` keys 与 `ui/theme.ron` 样式；④ 在 `router` 声明返回栈；⑤ 写布局/命中/语义测试 + 截图基线。**不改 `wb_sim`/`wb_render`/`wb_api`**（若需新 `CommandKind` 则先走 `wb_api` 版本化）。
- **扩展样例 2（替换 UI 后端）**：新增 `wb_app::ui::backend_egui` 实现 `UiBackend`，只在 `AppPlugin` 改装配类型（或 debug 开关）；屏幕/面板/widget/状态机/路由/命令出口零改动；用 `NullUiBackend` 的 `UiFrame` 快照对比两后端布局一致（矩形/文本/命中）。
- **扩展样例 3（新神力/工具栏项）**：`powers.ron` 增条目（含 `icon`/`category`/`params`）+ 图标源 + 本地化；`wb_data` 校验加载；`PowerOp.params` 与 `PowerHandler` 按 `PowerDef` 解释；`toolbar.ron` 由注册表自动派生；不写 Rust（若新增效果原子才走 `wb_data::dsl` 枚举扩展 + `wb_sim` 执行器）。
