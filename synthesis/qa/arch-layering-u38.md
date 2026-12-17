# 架构分层与可维护性审校报告（`arch-layering-u38`，首轮基线巡检）

> **任务**：`arch-layering-u38`（U38/D38：游戏性/画面/代码规范质量与拓展性/结构清晰/模块设计合理/分层合理/便于后期大量更新修改/UI 模块与接口可维护可替换更新；U39/D39：常设架构/健康度巡检首轮基线）。
> **审计对象**：`E:/新worldbox项目调查/game` 仓库 `main`；**审计快照 commit `d422a0c`**（2026-12-17 21:30 +0800，`merge(I1): wb_world::edit ...`）。审计期间 `main` 持续前进（`e557e4f` → `5e37b6e` wb_data → `7ccccd7` wb_core BLAKE3 → `4122a55` wb_render+wb_app → `ec15ce0` wb_narrative → `5bc164b` wb_render::audio → `a74f142` wb_sim::ai → `4d45329` wb_sim::story → `d422a0c` wb_world::edit），本文所有行号/度量以 `d422a0c` 为准；如后续合并导致数字变化，以复检脚本复跑结果为准。
> **M-14 回改注（2026-12-18，D45 C-03 / fix-patrol-f-r2）**：本报告所述「`wb_api` 收拢 `HashCadence`」表述以 M-14 为准回改——规范类型为 `wb_core::hash::HashCadence`（enum：`Every/OnSave/OnCommand/OnCheckpoint`），`wb_api`/`wb_save` 仅 `pub use` 重导出；`wb_net` 本地同名 `HashCadence` struct 须删除或改名（修复中：另一子进程正修 `wb_net` 代码；`fix/patrol-c-r2` `9c0a2bb` 已改名 `NetHashCadence`，未合 main）；M-14 收口（`wb_data`→`wb_core::blake3`、`Hasher256`→blake3 + `GEN_VERSION=3`、`wb_api` 重导出）已随 game main `9a12f0e` 合入（2026-12-18）。本报告其余度量仍为 `d422a0c` 历史快照。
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
2. **哈希与共享类型单源（P0-2/P0-3/P0-4）**：按 M-14 收口——`wb_core::blake3` 唯一哈希实现；`wb_api` 收拢/重导出 `StateHash/PartsHash/HashCadence/FirstDivergence`（`HashCadence` 规范类型在 `wb_core::hash`，`wb_api` 仅 `pub use`）与 `Cell/Layer(六层)/Phase/Q12/Intent` 单一类型；`wb_world::hash` 唯一 `world_hash` 实现；`wb_save` 只引用并删除自建 `blake3`/`HashCadence`/`FirstDivergence`/`world_hash`；`wb_data` 去掉 `blake3` crate 直依赖改 `wb_core::blake3`；`wb_sim::ai` 删除平行 DSL 改用 `wb_data::dsl` + `wb_api::Intent`。须在合并 `feat/i1-wbhash`、`feat/i3-wbnet` 前完成，否则金值与存档格式会二次返工。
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
| `wb_api` | L1 | 7 | 2,106 | 227 | 6 / 7 / 17 / 61 / 38 | 13 | 已实现（纯类型+占位，42 处 `TODO`（41 处为 `TODO(v0.3)`）） |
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
- **`wb_api`（L1）**：6 模块 `ids/view/power/ui/command/content`，`pub use *` 平铺；`WB_API_VERSION=1`。trait：`WorldView`、`ViewSource`、`PowerHandler`、`HookHost`、`SectionWriter`、`SnapshotSource`、`SaveSectionProvider`。无任何生产实现；`SaveError(pub &'static str)` 为占位；`PowerEffects`/`Resolution`/`PreviewState` 零字段；`WorldView` 无分页游标；`CommandKind` 仅 `Power(PowerOp)`；42 处 `TODO`（41 处为 `TODO(v0.3)`）。`content::{SpeciesId,TraitId,Tag,LocaleKey}` 为 `pub String` newtype 占位。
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
---

## 4. 差距清单与整改路线

> 分级：**P0** = 合并前/首个真实功能（V0）前必须解决（架构错误会扩散、或契约/数据格式定错将导致返工）；**P1** = 下个里程碑（M1/V0 后）前解决；**P2** = 后续排期。每条 1 个子任务粒度。

### 4.1 P0（6 项）

| ID | 问题与证据（file:line） | 影响 | 整改方案（子任务） |
|---|---|---|---|
| **P0-1** | `wb_api` 7 个跨层 trait 生产实现=0（`wb_api/src/{view,power,command}.rs`；仅测试 `Dummy*`）；`wb_sim/src/lib.rs` 无 `Simulation` 组合根；`wb_headless/src/driver.rs:192` 自建 `SimDriver`，`toy.rs:126` 唯一实现；`wb_app/src/lib.rs:187` `DemoWorld` 实现 `WorldView`；`wb_save/src/fixture.rs:472` `TestSim` 是唯一 `SnapshotSource`；`wb_save` `world_hash` 以 `TestEntity/EventRecord` 为入参（`world_hash.rs:457`） | 无法形成 `Command → 8 阶段 → FrameDelta → View` 端到端数据流；V0 可玩切片、存档/回放/联机/UI 全部被阻塞；各 crate 测试无法对拍真实内核 | 子任务 **A1**：在 `wb_sim` 建 `Simulation`（`WorldMap`+`EditState`+`Scheduler`+`CommandQueue`+`LifeState`+`EconState`+`AiState`+`Story/Events`），实现 `wb_api::{ViewSource,PowerHandler,SaveSectionProvider,SnapshotSource,HookHost}` + 8 阶段 `step()` + `Publish` 子步（`FrameDelta`/`FxEvent` 三缓冲/ArcSwap）；子任务 **A2**：`wb_api::sim` 增 `SimDriver/SimControl`（取代 `wb_headless::SimDriver`），`wb_headless` 写 `SimHeadlessAdapter`（真实驱动，state_hash 用 `wb_api::StateHash`/`wb_core::blake3`），`ToyDriver`/`TestSim`/`DemoWorld` 降级到 `feature = "fixtures"` 或 `examples/` |
| **P0-2** | BLAKE3/哈希多源：`wb_core/src/blake3.rs` 1,365 行（7ccccd7）vs `wb_save/src/blake3.rs` 自写标量 vs `wb_data/Cargo.toml:22 blake3 = "=1.8.9"` vs `wb_world/src/gen/hash.rs::Hasher256` 草案；`wb_narrative/src/hash.rs:27` 调 `wb_save::blake3::hash`；`wb_save/src/world_hash.rs:133,349,457` 自建 `HashCadence`/`FirstDivergence`/`world_hash`（标签 `WBH1/WBL1`）与待合 `feat/i1-wbhash` 的 `wb_world::hash`（`DOMAIN_WORLD_HASH`+`HASH_SCHEMA_VERSION`+`HashPart`）字节流不同 | 违反 M-14/SHARED_CONTEXT §15/NFR-24；存档、回放、联机 `StateHash` 金值可能对不上；四份 BLAKE3 增维护/性能学（自写标量 ~805 MiB/s vs `wb_core`/SIMD 预期更快） | 子任务 **H1**（合并 `feat/i1-wbhash` 前）：确认 `wb_core::blake3` 为唯一实现；`wb_save` 删除 `src/blake3.rs`（改 `pub use wb_core::blake3` 或 `wb_core::hash::Blake3Hasher`）；`wb_data` 去掉 `blake3` crate 及 CI 白名单；`wb_narrative` 改 `wb_core::blake3::hash`；`wb_world::gen::hash` 切 `wb_core::blake3` 并 bump `GEN_VERSION`/重录金值（R0 变更）。子任务 **H2**：`wb_api` 增 `HashCadence`（统一定义，选 struct 形态）与 `FirstDivergence`（含 `tick/expected/actual/part/detail` 字段超集）；`wb_world::hash` 为唯一 `world_hash`/`StateHash` 实现；`wb_save` 只引用 `wb_api`/`wb_world::hash`，删除自建同名；重录 `wb_save` 金值并更新回放头字段 |
| **P0-3** | 类型多源：`Layer`×3（`wb_api/src/ids.rs:83` 3 变体 vs `wb_path/src/types.rs:92` 6 层 vs `wb_world/src/terrain.rs:512` 字段分层）；`Cell`×2 + `wb_world/src/elem/bridge.rs:25 CellCoord` + `edit/op.rs CellPos`；`Phase`×2（`wb_core/src/sys.rs:38` vs `wb_sim/src/phase.rs:49`）；`Q12`×2（`wb_core/src/fixed.rs:78` vs `wb_data/src/q12.rs:18`）；`Command`×2（`wb_api/src/command.rs:52` vs `wb_headless/src/scenario_file.rs:99`）；`FirstDivergence`×2（`wb_save/src/world_hash.rs:349` vs `wb_headless/src/report.rs:387`） | 跨 crate 调用需反复 `to_core/from_core`/转换；`wb_api::Layer` 3 变体与 00 §2 / 09 §1.2 六层契约冲突，阻塞 `wb_path` 切换、保存/视图语义不一致 | 子任务 **T1**：`wb_api::ids` 扩 `Layer` 为六层（`Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`，同步 `Cell::at/idx/layer()` 便利方法）；`wb_path` 删本地 `Cell/Layer` 改 `pub use wb_api::{Cell,Layer}`（或 re-export）；`wb_world::terrain::Layer` 改名 `FieldLayer`（消除同名）；`CellCoord/CellPos` 统一到 `wb_api::Cell` 或 `#[deprecated]` 适配。子任务 **T2**：`wb_sim::phase` 删除本地 `Phase`，`pub use wb_core::sys::Phase`（及常量）；`wb_data::Q12` 改为 `wb_core::Q12` 的 serde 包装（`#[serde(remote)]` 或 `wb_core` 提供 serde feature，需依赖评审）；`wb_headless::scenario_file::Command` 改名 `ScenarioCommand`，`report::FirstDivergence` 改用 `wb_api`/`wb_save` 类型或改 `DivergenceReport` 并文档说明；`wb_sim::command::CommandEnvelope` 别名加 `#[deprecated]`。更新 R0 类型登记簿（需主进程裁决） |
| **P0-4** | `wb_sim::ai` 平行 DSL（`crates/wb_sim/src/ai/rules.rs:745 Trigger/784 Intent/904 Effect/932 RuleDef/215 Cmp/267 CondAtom/320 Cond/635 EventKind`、`ai/utility.rs:108 Needs`、`ai/life.rs:77 LifeEventKind`）与 `wb_api::Intent`（`command.rs:147`）、`wb_data::dsl::{Trigger:128,Effect:434}`、`wb_data::schema::rule::RuleDef:21`、`wb_sim::life::{needs::Needs:269,events::LifeEventKind:37}` 同名异义；且与 `feat/i6-poli` 的 `LifeEvent`、`feat/i6-story::RelKind` 等冲突 | 违反 C-03「跨 crate 类型以 wb_api/wb_core 为准」、M-04 Q-20-1「wb_data::dsl 为单一真源」；AI 规则无法复用 `wb_data` 加载/校验/哈希；跨模块类型混用风险 | 子任务 **D1**：`wb_sim::ai::rules` 删除自建 `RuleDef/Trigger/Effect/Cond/CondAtom/Cmp` 与 44 条硬编码规则，改用 `wb_data::dsl` + `wb_data::Index::match_event`；`ai::Intent` 映射 `wb_api::Intent`（白名单 `IntentKind`）；`ai::utility::Needs` 与 `life::needs::Needs` 合一（建议以 `life::needs` 为准或 `wb_api` 纯数据）；`ai::life::LifeEventKind` 与 `life::events::LifeEventKind` 合一。子任务 **D2**：`wb_sim::freq` 的 `FreqTable::load_ron` 移入 `wb_data`（解析/校验/`data_hash`），`wb_sim` 接收 `wb_data` 产出的 `FreqTable`；`econ`/`life`/`wx`/`story` 的硬编码表建立 `wb_data` schema 过渡（先 `*Content` 注入 struct，默认值放 `wb_data` 常量；新增内容 0 行 Rust） |
| **P0-5** | `PassGrid` 归属死锁：`wb_path/src/grid.rs:127` trait 仅 `TestGrid`（:242）实现；`wb_world` 未实现且 R0 `CRATE-05` 禁止 `wb_world→wb_path`、`CRATE-04` 禁止 `wb_path→wb_world` → 无 crate 可为 `WorldMap` 实现 `PassGrid`；`wb_world/src/edit/op.rs CellPos`、`elem/bridge.rs CellCoord` 各自坐标 | 寻路/流场/队列无法跑真实世界；`wb_sim` 规划阶段（阶段 4）无法调用 `PathQueue`；跨层整合必返工 | 子任务 **P1**（需主进程裁决）：方案 A（推荐）将 `PassGrid`/`Mode`/`Profile`/`Adjacency` 移入 `wb_api::path`（R0 类型登记 `[CONTRACT-CHANGE]`），`wb_world` 实现 `wb_api::PassGrid for WorldMap`（暴露 `revision/chunk_revision/stand/step/occludes`），`wb_path` 改依赖 `wb_api`；方案 B 在 `wb_sim::path_adapter` 建 `WorldPassGrid<'a>(&'a WorldMap)` 实现 `wb_path::PassGrid`（不改 R0，`wb_headless` 复用）。同时补 `wb_world` 的只读 `PassGrid` 所需方法 |
| **P0-6** | UI 抽象缺位：`wb_render/src/ui.rs` 仅布局/度量常量（`UiRect/UiLayout/UiScale/measure_text/UiInstance`）无 trait；`wb_app` 无 `ui/` 模块、无屏幕/面板/输入/主题/i18n；`wb_api/src/ui.rs` 仅有 `Tool/Pickable/Overlay` 占位（`PreviewState/PowerEffects/Resolution` 零字段）；无 `UiBackend/UiFrame/UiAction/ScreenRegistry/UiState/ViewModel` | 若直接写 Bevy 页面，UI 逻辑会与 `wb_app`/模拟/渲染耦合，后续不可替换、不可测试、不可热更新（违反 U38/NFR-08/NFR-07） | 子任务 **U1**：在 `wb_app::ui` 落骨架（`UiState`/`UiAction`/`UiFrame`/`UiBackend`/`ScreenRegistry`/`PanelRegistry`/`WidgetRegistry`/`Theme`/`I18n`）+ `NullUiBackend`/`BevyUiBackend` 空实现 + 布局与命中测试；`wb_render::ui` 收窄为渲染布局数据；`wb_api::ui` 补 `ScreenId`/`PanelId`/`UiAction`（若允许）与 `PowerPreview/PowerEffects/Resolution` 字段（按 11/21 章）；所有 UI 只读 `WorldView`/只发 `Command`（独立审校验证） |

### 4.2 P1（14 项）

| ID | 问题与证据 | 整改（子任务粒度） |
|---|---|---|
| P1-1 | 空壳依赖边：`wb_sim` 的 `use wb_data as _; use wb_path as _; use wb_world as _;`（`wb_sim/src/lib.rs:80-83`）、`wb_save` 的 `use wb_data as _;`（lib.rs:70）、`wb_headless` 6 条（lib.rs:84-89）、`wb_render`/`wb_app` 的 `wb_core` 空壳、`wb_mod/wb_net` 占位 | 建 `docs/HOLLOW_EDGES.md` 清单+到期日；CI 输出「声明未使用」报告（不阻断）；合并真实调用时移除 `as _`；里程碑评审清理 |
| P1-2 | `wb_data/src/load.rs:36` `use std::fs;`（`read_dir/load_dir` 直接 I/O）；`wb_data` 作为 L1 纯数据层却在库内读文件 | 子任务 **C1**：在 `wb_api::content`（或 `wb_data::source`）定 `ContentSource` trait + `SourceSet` 实现；`wb_data::load_sources` 纯函数；`FsContentSource` 放宿主（`wb_headless`/`wb_app`）或 `wb_data` 的 `fs` feature；支持多根（`content/` + `crates/wb_data/data` + Mod overlay） |
| P1-3 | 内容硬编码在 `wb_sim`：`econ/{goods,recipe,market,settlement}` 常量表（`GOOD_COUNT=16`、`RECIPES`、`BASE_PRICE_Q12`、`SPECIALTIES`）、`life` needs/mood/thought 表、`ai::rules::RULES`、在飞 `wx` `WEATHER_DEFS/HAZARD_DEFS`、`story` 模式；`freq.ron` 解析在 `wb_sim` | 子任务 **C2**：为 econ/life/ai/wx/story 定义 `wb_data` schema + RON（`economy.ron`/`recipes.ron`/`life.ron`/`rules.ron`/`weather.ron`/`story_patterns.ron`）与默认值生成；`wb_sim` 改为注入 `ContentRegistry`/`EconomyContent` 等只读表；`wb_data::validate` 覆盖引用/范围；新增内容 0 行 Rust 验收（R-24） |
| P1-4 | `wb_headless` 占位：`driver.rs:192 SimDriver::state_hash()->u64`、`toy.rs`/`report.rs` FNV-1a 128 的 `data_hash/content_hash/rule_hash/fixture_sha256`；`report.rs:387 FirstDivergence` 自建；`scenario_file.rs:99 Command` 自建 | 子任务 **A3**：真实 `SimHeadlessAdapter`（P0-1 后），`state_hash` 用 `wb_api::StateHash`（32 B + parts），哈希用 `wb_core::blake3`/`wb_data` 哈希；`FirstDivergence` 统一；`ScenarioFile` 命令映射到 `wb_api::Command`（保留 scenario DSL 但命名为 `ScenarioCommand`）；`ToyDriver` 仅测试 feature |
| P1-5 | `wb_world/src/gen/hash.rs` `Hasher256` 为草案（非 BLAKE3），`gen::steps_final` 的 `content_hash/world_hash_draft` 与 `gen_version=2` 金值绑定；`wb_world` 三重导出路径（`r#gen`/`worldgen`/根 `pub use`） | 子任务 **H3**：gen 哈希切 `wb_core::blake3`，`GEN_VERSION` +1，重录金值/报告；`worldgen` 别名只保留一个规范路径；`gen` 相关导出收窄 |
| P1-6 | `wb_narrative/src/hash.rs:27` 调 `wb_save::blake3::hash`（仅此一处使用 `wb_save`）；`wb_narrative` 公共 421 行 pub、`value` 自建 JSON | 子任务 **H4**：改 `wb_core::blake3::hash`；`wb_save` 仅保留 segment 21/22 编解码（后续）；`NarratorProvider` 注入保留；`value` JSON 标为内部（`pub(crate)` 或 `#[doc(hidden)]`） |
| P1-7 | `wb_render` 膨胀（18,277 LOC、25 文件、1,207 pub 行；混合相机/瓦片/实例/光照/动画/UI 布局/音频导演/图集/着色器）；与 `feat/i5-atlas` 的 `atlas.rs` vs `atlas/`、`Anim*` 重复；`audio/cue.rs CueKind` 与 `wb_api::CueKind` 同名；无 `feature` 门控 | 子任务 **R1**：合并 `feat/i5-atlas` 前统一 `atlas` 模块形态与 `Anim*` 单一来源；`audio`/`atlas` 加 `feature`（默认开）；`pub mod` 收窄为 facade；`audio::cue::CueKind` 改名 `AudioCueKind`；为 `wb_render` 补 `Renderer`/`RenderPassId` 契约（见 §2.2）与 `feature "cpu-only"` 保证零第三方 |
| P1-8 | `wb_save` 生产 API 暴露测试夹具/旧签名：`lib.rs:97 pub use fixture::TestSim`、`pub mod fixture/replay::ReplaySim`、`world_hash(meta,grid,&[TestEntity],&[EventRecord],domain)`、`pub mod blake3` | 子任务 **S1**：`fixture/TestSim/ReplaySim` 移 `#[cfg(any(test, feature="fixtures"))]`；`world_hash` 改以 `SaveSectionProvider`/`HashPart`/`WorldView` 为输入或移入测试支撑；`SaveCodec` trait 定义；`blake3` 删除（P0-2） |
| P1-9 | 错误处理不统一：`wb_api::SaveError(pub &'static str)` 占位；`wb_save::{LoadError,BuildError,ReplayError}`、`wb_data::ContentDiagnostic`、`wb_sim::{FreqTableError,WheelError,LifeAuditError,PoliError(在飞)}`、`wb_world::{WorldError,GenError,EditError}`、`wb_core::CoreError`、`wb_narrative::{GatewayError,ProviderError}`、无统一 `std::error::Error`/上下文；`wb_headless` 自有 JSON 错误报告 | 子任务 **E1**：`wb_api::error` 定 `SaveError` 结构化枚举 + `ViewError`/`ContentError`；各 crate 错误 `#[non_exhaustive] + Display + Error`；补 `From` 映射；CI 脚本检查库内 `unwrap/expect` 与 `Result` 吞错（§5） |
| P1-10 | `wb_api` 42 处 `TODO`（41 处 `TODO(v0.3)`）占位：`PowerEffects`/`Resolution`/`PreviewState` 零字段、`EntityKind`/`CueKind`/`ToolKind`/`CommandKind`（仅 Power）未定、`WorldView::in_rect/in_radius` 无分页游标、`PowerHandler::apply(&self,&dyn WorldView,...)` 签名缺上下文、`SaveError` 占位；`lib.rs:49-54` 6 条 `pub use *` 通配；`wb_api::content` `pub String` 字段 | 子任务 **K1**：按 11/21/12/23 章补全（`PowerPreview{bbox,circle,affected,refuse}`、`PowerEffects`、`CommandKind` 动作类 Pause/Step/Speed/Order/Spawn/Edit/Save/Undo…、`WorldView` 分页迭代器）；通配重导出改显式列表或保留模块路径；`content` newtype 字段私有化 + 构造器；`WB_API_VERSION` 拆 major/minor |
| P1-11 | 合并窗口类型碰撞（见 §1.6）：`feat/i6-wx HazardKind/IgniteCause`、`feat/i6-poli Settlement/LifeEvent/ChronicleEntry`、`feat/i6-story RelKind`、`feat/i2-wbmod PatchOp/PatchList/PatchValue/ModSysId`、`feat/i3-wbnet BatchVerdict/CommandEnvelope/HashCadence/Reader/Writer`、`feat/i5-atlas Anim*/JsonValue/Rect`、`feat/i1-wbhash FirstDivergence/HashCadence/StateHash` | 每个分支合并前由实现子进程按「单一 owner」重命名/复用（见 §1.6 表）；增加 CI「跨 crate 同名类型」报告（§5.2） |
| P1-12 | `wb_path/src/queue.rs:25,682` `std::time::Instant` 在库 `tick` 路径（仅遥测/守卫）；`wb_sim/econ/state.rs` Instant 仅 `#[cfg(test)]`（好）；`wb_world/gen/bench.rs` bin 目标（可接受，建议移 `examples/`） | 子任务 **B1**：`wb_path` 用 `Clock`/`Telemetry` 注入或 `feature = "wall-telemetry"` 隔离；`tick` 默认不读墙钟；bench 移 `examples/` 或保留 bin 但标注 |
| P1-13 | 文档/规范漂移：`docs/ARCHITECTURE.md` 仍写「I0 占位/12 crate」、`wb_save → wb_core/wb_api/wb_data`（缺 `wb_world`）、未反映 `wb_core::blake3`/`wb_data` 第三方/`wb_render`/`wb_app`/`wb_narrative` 已合；`docs/DEV_STANDARDS.md §2.2` 旧依赖表；无 crate `README.md`；`#![warn(missing_docs)]` 仅 `wb_save/wb_render/wb_app`（`wb_core/wb_api/wb_data/wb_world/wb_sim/wb_path/wb_headless` 无 crate 级 warn，依赖 workspace `missing_docs = "warn"`） | 子任务 **DOC1**：更新 `ARCHITECTURE.md`/`DEV_STANDARDS.md` 到 `d422a0c` 快照（依赖图/度量/第三方/feature）；每个 crate 增 `README.md`（职责/公共 API/依赖/替换指引/测试命令）；全 crate 加 `#![warn(missing_docs)]` 并修警告；`cargo doc --workspace --no-deps` 以 `RUSTDOCFLAGS="-D warnings"` 入 CI（断链） |
| P1-14 | `pub` 面过大/封装泄漏：`wb_world` 1,394 行 pub（`grid.rs:259 chunks()->&[Chunk]`、`chunk_at`、`active_chunks`、`eco_mut`；根 100+ re-export）；`wb_sim` 2,119 行 pub / 10 个 pub 模块 + 36 条 `pub use`（`ai`/`story` 内部常量全 pub）；`wb_render` 1,207 行 pub / 21 pub mod；`wb_data` 823 行 pub（`validate.rs` 4,056 行 / 178 pub fn）；`wb_save` 503 行 pub | 子任务 **M1**：以「每 crate 一个精选 `facade` + 子模块 `pub(crate)`」收窄；`wb_world` 只读视图改 `&Chunk` 迭代/`chunk_at`；`wb_sim` 根 `pub use` 改为显式白名单；`wb_render` `pub mod` 改 `pub(crate) mod`（导出仅经根）；`wb_data::validate` 内部 helper 降 `pub(crate)`；给出「public API 清单」`docs/API_SURFACE.md` |

### 4.3 P2（9 项）

| ID | 问题与证据 | 整改 |
|---|---|---|
| P2-1 | 超大文件（DEV_STANDARDS §3.4 建议 ≤800 行）：`wb_sim/src/story/tests.rs` 5,030、`wb_render/src/audio/table.rs` 4,116、`wb_data/src/validate.rs` 4,056、`wb_sim/src/ai/rules.rs` 3,303、`story/event.rs` 2,244、`life/tests.rs` 2,022、`wb_world/gen/tests.rs` 1,958、`wb_headless/scenario_file.rs` 1,926、`audio/tests.rs` 1,854、`wb_world/elem/tests.rs` 1,819 等 | 按职责拆分子模块：`validate/{creature,rule,biome,power,good,recipe,deps}.rs`；`story/event/{log,model}.rs`；`ai/rules/{cond,effect,table}.rs`；测试移 `tests/` 或拆文件；`audio/table` 分表/生成 |
| P2-2 | `wb_app` 公共面是 demo：`lib.rs` 的 `DemoWorld/generate_atlas/build_scene/run_smoke/常量/hash2/frame_index_for_uv` 全 `pub` | 移 `examples/demo_scene.rs` 或 `feature = "demo_scene"`；`wb_app` 公共仅 `AppConfig/run/AppState`；截图测试用 feature |
| P2-3 | JSON 实现重复：`wb_headless/src/json.rs`、`wb_narrative/src/value.rs`、在飞 `atlas/json.rs` | 评估在 `wb_core` 提供小 `json` 模块或统一 `Value`（不改 13 crate 列表），先标 `pub(crate)`；或保留但写明边界与测试对拍 |
| P2-4 | 兼容别名堆积：`WorldGrid = WorldMap`、`CommandEnvelope = Command`、`wb_world::worldgen` 与 `r#gen` 与根 `pub use` 三路径、`wb_save` 双重 `pub use wb_api::{PartsHash,StateHash}` | 规范路径唯一；别名标 `#[deprecated]` + 迁移清单；下一个 major 清理 |
| P2-5 | lint 配置偏弱：workspace 仅 `unsafe_code=forbid, missing_docs=warn`；`clippy::too_many_arguments` 多处局部 allow（`wb_path/flow.rs`×3、`spatial.rs`×3、`wb_data/generator.rs`×2、`wb_world/elem/step.rs`×4 等）；无 `unwrap_used/expect_used/panic/wildcard_imports/unreachable_pub` | `[workspace.lints.clippy]` 加 `unwrap_used="warn"`、`expect_used="warn"`、`panic="warn"`、`unreachable_pub="warn"`、`wildcard_imports="warn"`、`module_name_repetitions="allow"`（按 crate 逐级收紧）；`too_many_arguments` allow 要求注释理由（已有若干）并逐步拆分 |
| P2-6 | 测试/bench 归位：`wb_world/gen/bench.rs` 作为 `[[bin]]` 嵌在 lib crate（`Cargo.toml`），`wb_sim/econ/bench.rs`、`life/tests.rs`、`story/tests.rs` 内嵌大测试；`wb_headless::toy` 混在 lib | bench 统一 `examples/` 或 `benches/`；大测试拆分；`ToyDriver` feature gate |
| P2-7 | `wb_save` `state_hash_light`（采样折叠）与 `wb_world::hash::StateHash`（增量块）两套「轻量 StateHash」语义/命名接近 | 文档明确语义与格式；统一命名（`StateHash` vs `LegacyLightStateHash`）并标 deprecated；只保留 M-14 实现 |
| P2-8 | `wb_path` 本地 `Cell/Layer` 与 `wb_api` 的过渡期转换散落 | 在 P0-3 统一后删除本地类型；过渡期提供 `From<wb_path::Cell> for wb_api::Cell` 并写 `#[deprecated]`；`Layer` 转换单函数 |
| P2-9 | crate 级 README/接口说明/替换指引缺失；`ARCHITECTURE.md` 无自动生成依赖图/度量 | 每 crate `README.md`（职责/API/依赖/替换/测试/基准）；`workspace/scripts/gen_arch_metrics.mjs` 从 `cargo metadata` + grep 产出 `docs/ARCH_METRICS.md` 并随 CI 更新（PR diff 检查） |

### 4.4 PR 切分建议（每项 1 个子任务粒度）

| 顺序 | 子任务 ID（建议） | 内容 | 依赖 | 验收 |
|---:|---|---|---|---|
| 1 | `arch-p0-hash-unify` | P0-2 H1/H2：`wb_core::blake3` 单源 + `wb_api` 类型 + `wb_world::hash` 唯一实现 + `wb_save`/`wb_data`/`wb_narrative` 切换；合并 `feat/i1-wbhash` 前完成 | 无 | 全仓 `blake3` 实现=1；`cargo tree` 无 `blake3` crate；`world_hash` 金值重录且 `save_load_hash_equiv` 通过；H2 后 `wb_save` 无自建 `HashCadence/FirstDivergence/world_hash` |
| 2 | `arch-p0-types-unify` | P0-3 T1/T2：`wb_api::Layer` 六层+`Cell` 方法；`wb_path` 改 re-export；`wb_world::terrain::Layer→FieldLayer`；`Phase`/`Q12`/`Command`/`FirstDivergence` 消重；R0 类型登记 | 1 | `wb_path` 无本地 `Cell/Layer`；跨 crate 同名类型清单（脚本）无意外项；`cargo test --workspace` |
| 3 | `arch-p0-sim-kernel` | P0-1 A1/A2：`wb_sim::Simulation` 组合根 + `wb_api::SimDriver/SimControl` + 真实 `ViewSource/PowerHandler/SaveSectionProvider/SnapshotSource/HookHost` 实现 + `wb_headless` 真实适配；`ToyDriver/DemoWorld/TestSim` 降 feature | 2 | `wb_headless scenario` 跑真实 gen→sim→save→replay；`ViewSource/FrameDelta` 驱动 wb_app Demo 屏；L1 确定性哈希一致 |
| 4 | `arch-p0-ai-dsl` | P0-4 D1/D2：`wb_sim::ai` 去平行 DSL，改 `wb_data::dsl`/`wb_api::Intent`；`freq.ron` 解析移 `wb_data`；`Needs/LifeEventKind` 合一 | 2 | `wb_sim::ai` 无自有 `RuleDef/Trigger/Effect/CondAtom`；`wb_data` 规则加载→`wb_sim` 求值；同规则同 seed 结果一致 |
| 5 | `arch-p0-passgrid` | P0-5：R0 裁决后 `PassGrid` 归属与 `wb_world` 实现/适配器 | 2 | `wb_world::WorldMap` 能驱动 `PathQueue`/`AStar`；路径与 `TestGrid` 对拍；`cargo tree` 无禁止边 |
| 6 | `arch-p0-ui-skeleton` | P0-6 U1：`wb_app::ui` 骨架 + `UiBackend` + `NullUiBackend`/`BevyUiBackend` 空壳 + `ScreenRegistry/PanelRegistry/Theme/I18n`；`wb_render::ui` 收窄；`wb_api::ui` 补类型 | 3（WorldView/SimBridge）+ 2 | 新增一页最小 Boot+MainMenu（无世界）可截图；`NullUiBackend` 布局/命中/语义测试通过；UI 不 `use wb_sim` |
| 7 | `arch-p1-content-source` | P1-2 C1：`ContentSource` trait + `wb_data` 纯加载 + 宿主 `FsContentSource` | 2 | `wb_data` lib 无 `std::fs`；`wb_headless validate-content` 与测试用 `MemoryContentSource` 通过 |
| 8 | `arch-p1-content-tables` | P1-3 C2：econ/life/ai/wx/story 表迁 `wb_data` schema/RON + 注入 | 4,7 | 新增一条商品/配方/规则仅改 RON；`data_hash` 变更检测；现有行为金值一致（除显式变更） |
| 9 | `arch-p1-hash-gen` | P1-5 H3：`wb_world::gen` hash 切 BLAKE3 + `GEN_VERSION` bump + 金值重录 | 1 | 生成金值新录；确定性 L1 通过；报告更新 |
| 10 | `arch-p1-headless-real` | P1-4 A3：`wb_headless` 真实 driver + 32B `StateHash` + `wb_data` 哈希 + scenario Command 映射 | 3 | `scenario`/`bench` 输出真实指标；`FirstDivergence` 统一；golden 场景通过 |
| 11 | `arch-p1-save-facade` | P1-8 S1 + P1-9 E1：`wb_save` 夹具 feature 化；`SaveCodec` trait + `SaveError` 结构化 + 错误统一 | 1,3 | `wb_save` 生产 API 无 `TestEntity`；`cargo doc` 无 broken link；错误映射测试 |
| 12 | `arch-p1-render-slim` | P1-7 R1：合并 `feat/i5-atlas` 前统一 `atlas`/`Anim*`；`audio/atlas` feature；`Renderer/RenderPass` 契约；`CueKind` 改名 | 2 | `wb_render` 零第三方；`cargo tree -p wb_render` 仅 `wb_api/wb_core`；`Renderer` 后端可替换测试 |
| 13 | `arch-p1-narrative-blake3` | P1-6 H4：`wb_narrative` 改 `wb_core::blake3`；`value` 内部化 | 1 | `wb_narrative` 不再使用 `wb_save::blake3`；测试/金值不变 |
| 14 | `arch-p1-path-clock` | P1-12 B1：`wb_path::queue` 墙钟隔离（Clock/Telemetry/feature） | 无 | 默认 `tick` 不读 `Instant`；遥测测试通过 |
| 15 | `arch-p1-docs-surface` | P1-13 DOC1 + P1-14 M1 + P1-1 hollow 清单：文档同步、crate README、`missing_docs` 全开、`pub` 面收窄、空壳边清单、`API_SURFACE.md` | 2–12 | `cargo doc` 0 warning；`check_layering` 报告通过；`HOLLOW_EDGES.md` 登记 |
| 16 | `arch-p2-batch` | P2 批次：大文件拆分、JSON 统一评估、别名清理、lint 加强、bench 归位、自动度量脚本 | 15 | 每次小 PR 独立过门禁 |

### 4.5 合并窗口立即处理清单

- **`feat/i1-wbhash`**：先执行 P0-2（`wb_core::blake3` 单源、`wb_api` 纯类型 `HashCadence/FirstDivergence`、`wb_world::hash` 唯一实现、`wb_save` 删除自建）；删除分支内自写 `hash/blake3.rs`；重录 `wb_save` 金值/回放头；解决 `HashCadence` struct vs enum 形状冲突（建议统一为 struct，`Every/OnSave/OnCommand/OnCheckpoint` 语义并入 `TickHashScheduler` 开关）。
- **`feat/i3-wbnet`**：合并前删除本地 `HashCadence/HashKind/StateHash/PlaceholderDigest32/CommandEnvelope/BatchVerdict` 等副本，改 `wb_api`/`wb_sim::command` 类型；确认 `wb_net` 仅依赖 `wb_core/wb_api/wb_save`（R0 允许）且不依赖 `wb_sim` 内部；`Reader/Writer` 与 `wb_save::codec` 合并或改名。
- **`feat/i2-wbmod`**：`PatchOp/PatchList/PatchValue` 与 `wb_data::patch` 冲突——明确 `wb_mod::PatchOp` 为闭集 overlay 操作并改名 `ModPatchOp`（或复用 `wb_data::patch` 类型）；`ModSysId` 改用 `wb_core::SystemId`；`serde/ron` 依赖补 CI 白名单与 `DEV_STANDARDS §2.4` 登记。
- **`feat/i5-atlas`**：与 `main` 的 `wb_render/src/atlas.rs` 模块形态冲突——合并前统一为 `atlas/` 或 `atlas.rs`（不能并存）；`AnimState/AnimPlayer/AnimEvent/AnimEventKind` 与 `wb_render/src/anim.rs` 合一；`JsonValue` 与 `wb_headless::json` 统一评估；`wb_render` 仍零第三方/零 Bevy。
- **`feat/i6-wx`/`feat/i6-poli`/`feat/i6-story`**：合并前解决 §1.6 同名类型（`HazardKind`/`IgniteCause`/`Settlement`/`LifeEvent`/`ChronicleEntry`/`RelKind`）；新内容表放入 `wb_data`（或先注入 struct），不继续加硬编码常量；`wb_sim` 组合根 `Simulation`（A1）统一持有这些子状态。
- **`feat/i6-eco`/`feat/i6-content`/`feat/content-batch2`**：统一内容根（`content/` 为正式数据；`wb_data/data` 为测试夹具或迁移）；`ContentSource`（C1）支持多根/内存源；`GoodDef/RecipeDef` 与 `wb_sim::econ` 运行态类型映射单一化。
- **`feat/i6-timeline`/`feat/i6-pipeline-roundtrip`**：在 P0-2/H1-H2 与 A1/A3 之后再合，否则全链路金值会因 hash 单源/真实 driver 变化而重录。
- **`wb_render`/`wb_data`/`wb_save` 已合入 `main` 部分（4122a55/5e37b6e/1736fc8 等）**：立即按 P1-13 更新 `docs/ARCHITECTURE.md`/`DEV_STANDARDS.md` 与 `deps` 门禁（`wb_data` 的 `blake3` 在 P0-2 移除；`wb_app` 可选 `bevy` 需补白名单/feature 校验）。
---

## 5. 门禁建议

### 5.1 现有 CI 门禁评估（`.github/workflows/ci.yml`）

已有：`fmt`；`clippy --workspace --all-targets --locked -D warnings`；`test --workspace --locked`；`deps` job（`cargo tree` 内/外部白名单、直接依赖白名单、禁止边传递闭包、`wb_script` 保留名、unsafe 文本扫描）。**缺口**：
1. `deps` 白名单是静态字符串：`normal_third_party` 含 `blake3`/`ron`/`serde` 等（为 `wb_data`），未含 `bevy`（`wb_app` 的 `bevy_view` 默认关，`cargo tree -e normal` 不启用 optional，故默认能过；但启用 feature 时门禁未覆盖）。
2. 只检查「声明的直接依赖」是否在允许列，**不检查**空壳边、只读使用边、feature 传播（`wb_render` 是否被间接拖入 bevy 等）。
3. 不检查类型/符号重复（同名类型、重复 `Layer`/`Phase`/hash）、不检查 `pub` 面、不检查 `std::fs`/`Instant` 越界、不检查 `pub use *` 通配、不检查 `wb_save` 是否使用测试夹具类型。
4. 不检查文档：无 `cargo doc` 断链、无 crate README、无 `missing_docs` 全量。
5. 无 `check_layering` 的结构化报告（JSON/Markdown 留痕）；无「合并前 diff 级架构检查」。
6. `cargo deny`/`cargo audit`/`cargo machete` 仍为注释/未启用（`deny.toml` 待落盘）。

### 5.2 `workspace/scripts/check_layering.mjs` 设计（伪代码 + 规则）

产物：`synthesis/ops/patrols/layering-<date>.json`（机器读）+ `.md`（人读）；退出码：P0 违规 = 1，P1 仅报告不阻断（可 `--strict` 阻断）；每项输出 `{id, level, crate, detail, file?, line?}`。

```js
#!/usr/bin/env node
// workspace/scripts/check_layering.mjs — 只读；依赖 cargo metadata + 源码正则 + git ls-files
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';

const meta = JSON.parse(execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1', '--offline']));
const pkgs = new Map(meta.packages.map(p => [p.name, p]));

// 1) R0 允许边矩阵（单一来源：CONTRACTS-R0 §3.1；可解析 markdown 或内嵌常量并断言与 R0 一致）
const ALLOWED = {
  wb_core: [], wb_api: ['wb_core'], wb_data: ['wb_core', 'wb_api'],
  wb_world: ['wb_core', 'wb_api', 'wb_data'], wb_path: ['wb_core', 'wb_api', 'wb_data'],
  wb_mod: ['wb_core', 'wb_api', 'wb_data'], wb_sim: ['wb_core', 'wb_api', 'wb_world', 'wb_path', 'wb_data'],
  wb_save: ['wb_core', 'wb_api', 'wb_world', 'wb_data'], wb_net: ['wb_core', 'wb_api', 'wb_save'],
  wb_narrative: ['wb_core', 'wb_api', 'wb_save'], wb_render: ['wb_core', 'wb_api'],
  wb_app: ['wb_core', 'wb_api', 'wb_sim', 'wb_save', 'wb_render', 'wb_mod', 'wb_net', 'wb_narrative', 'bevy'],
  wb_headless: ['wb_core', 'wb_api', 'wb_sim', 'wb_save', 'wb_world', 'wb_path', 'wb_data', 'wb_mod', 'wb_net', 'wb_narrative'],
};
const ALLOWED_THIRD_PARTY = { wb_data: ['serde', 'ron', 'blake3'], wb_app: ['bevy'] }; // 目标态：blake3 应移除
const KERNEL = ['wb_core','wb_api','wb_data','wb_path','wb_world','wb_sim','wb_save','wb_mod','wb_net','wb_narrative'];

function* walk(dir) { /* yield .rs files */ }

const findings = [];
const add = (level, id, crate, detail, loc) => findings.push({ level, id, crate, detail, ...loc });

// 2) 声明依赖：直接边 ∈ ALLOWED；无环；wb_script 不存在；13 active
for (const p of pkgs.values()) {
  for (const d of p.dependencies) {
    if (d.kind !== null && d.kind !== 'normal') continue;
    const name = d.name;
    const isCrate = pkgs.has(name);
    if (isCrate) {
      if (!(ALLOWED[p.name] ?? []).includes(name)) add('P0', 'LAY-DEP-01', p.name, `forbidden direct dep -> ${name}`);
    } else if (!d.optional) {
      if (!(ALLOWED_THIRD_PARTY[p.name] ?? []).includes(name)) add('P0', 'LAY-DEP-02', p.name, `unapproved third-party ${name}`);
    } else if (!(ALLOWED_THIRD_PARTY[p.name] ?? []).includes(name)) {
      add('P1', 'LAY-DEP-03', p.name, `optional third-party ${name} not whitelisted`);
    }
  }
  // 环检测（DFS 声明图）
}

// 3) 实际使用边 vs 声明（hollow edge）
for (const p of pkgs.values()) {
  const used = new Set(), declared = new Set(p.dependencies.filter(d => pkgs.has(d.name) && !d.optional).map(d => d.name));
  for (const f of walk(`crates/${p.name}/src`)) {
    const code = stripTests(stripLineComments(fs.readFileSync(f, 'utf8')));
    for (const m of code.matchAll(/\b(wb_[a-z_]+)::/g)) used.add(m[1]);
  }
  for (const d of declared) if (!used.has(d)) add('P1', 'LAY-HOLLOW-01', p.name, `declared but unused in non-test lib: ${d}`);
  for (const u of used) if (!declared.has(u)) add('P1', 'LAY-UNDECL-01', p.name, `used but not declared: ${u}`);
  // feature 门控：wb_app 的 bevy 必须 optional；wb_render/wb_core/wb_api 不得依赖 bevy
}

// 4) 源码级规则（非测试）
for (const f of allSrcFiles()) {
  const s = fs.readFileSync(f, 'utf8');
  if (/^\s*pub use .*\*;/m.test(s)) add('P1', 'LAY-PUB-01', crateOf(f), `glob pub use in ${f}`);
  if (crateOf(f) is KERNEL) {
    if (/std::fs|File::|OpenOptions|read_dir/.test(s)) add('P2', 'LAY-IO-01', crateOf(f), `fs in kernel ${f}`);
    if (/std::time::Instant|SystemTime/.test(s)) add('P2', 'LAY-CLK-01', crateOf(f), `wall clock in kernel ${f}`);
    if (/Unsafety|unsafe\s*\{/.test(s)) add('P0', 'LAY-SAFE-01', crateOf(f), `unsafe keyword ${f}`);
  }
  if (/\.unwrap\(\)|\.expect\(/.test(nonTestPart(s))) add('P2', 'LAY-PANIC-01', crateOf(f), `unwrap/expect in lib ${f}`);
  const todos = (s.match(/TODO\(v0\.3\)/g) || []).length;
  if (todos) add('P2', 'LAY-TODO-01', crateOf(f), `TODO(v0.3) × ${todos}`);
}

// 5) 跨 crate 同名类型（P0/P1 报告）
// 收集 pub struct/enum/trait/type 名称 → 多 crate 出现 → 输出 name@[crates]（白名单：Error 名/Gate 等）

// 6) 度量输出：files/loc/pub lines/pub mod/use/fn/type/const/#[test]、最大文件 top20、空壳边列表
fs.writeFileSync(outJson, JSON.stringify({ snapshot: gitHead(), findings, metrics }, null, 2));
process.exit(findings.some(f => f.level === 'P0') ? 1 : 0);
```

**规则表（`check_layering` 建议检查项）**：

| 规则 ID | 检查 | 通过标准 | 判级 |
|---|---|---|---|
| LAY-DEP-01 | 声明直接依赖 ∈ R0 允许列 | 0 违规 | P0 |
| LAY-DEP-02 | 非 optional 第三方 ∈ 授予表 | 0 未授予 | P0 |
| LAY-DEP-03 | optional 第三方/ feature 传播 | `bevy` 仅 `wb_app`+`bevy_view`；`wb_render` 及内核 crate 任何 feature 不见 bevy | P0 |
| LAY-DEP-04 | 环检测 | DAG | P0 |
| LAY-DEP-05 | `wb_script` 不存在 | 目录/依赖树无 | P0 |
| LAY-HOLLOW-01 | 声明未使用（非测试库） | 仅允许 `HOLLOW_EDGES.md` 登记项 | P1 |
| LAY-UNDECL-01 | 使用了未声明的 crate | 0 | P1 |
| LAY-PUB-01 | `pub use *` 通配 | 0（或白名单） | P1 |
| LAY-PUB-02 | 单文件 pub 行 / pub 项阈值 | 报告；> 阈值列出 | P2 |
| LAY-TYPE-01 | 跨 crate 同名类型 | 仅白名单（如 `Error`/`Config` 需带前缀） | P1/P0 |
| LAY-IO-01 | 内核 crate `std::fs` | 允许 `wb_data::load` 过渡期登记；最终 0（改 `ContentSource`） | P1 |
| LAY-CLK-01 | 内核 crate `Instant/SystemTime` | 仅测试/显式 telemetry feature | P2 |
| LAY-PANIC-01 | 非测试 `unwrap/expect`/`panic!` | 报告；P0 路径 0 | P2（可升 P1） |
| LAY-TODO-01 | `TODO(v0.3)` 计数 | 只减不增；每里程碑清账 | P2 |
| LAY-SAFE-01 | `unsafe` | 0（已有 CI） | P0 |

配套：
- **`workspace/scripts/check_layering.mjs --since <ref>`**：仅报告本次 diff 新增的违规（PR 级阻断）；`--strict` 全量。
- **CI 新 job `arch`**（非阻断先跑 2 周，再转阻断）：`cargo metadata` + `node workspace/scripts/check_layering.mjs --json`；`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`；`cargo clippy --workspace --all-targets --locked -D warnings`（已有）。
- **夜间 job**：`cargo deny check`（`deny.toml`）、`cargo machete`（未用依赖）、`cargo tree -e features` 快照、度量历史对比（`docs/ARCH_METRICS.md` 差值阈值：pub 行不得环比 +15% 无说明）。
- **合并门禁**：PR 描述必须附「架构影响（依赖/类型/trait/pub 面/UI 边界）」一节；任何 `[CONTRACT-CHANGE]` 需主进程裁决。

### 5.3 clippy / rustc lint / rustdoc 规则

- workspace `[workspace.lints.rust]` 保持 `unsafe_code="forbid"`、`missing_docs="warn"`；全 crate 根加 `#![warn(missing_docs)]`（当前仅 `wb_save`/`wb_render`/`wb_app` 显式有）。
- 新增 `[workspace.lints.clippy]`（先 warn，逐 crate 收紧到 deny）：`unwrap_used="warn"`, `expect_used="warn"`, `panic="warn"`, `unreachable_pub="warn"`, `wildcard_imports="warn"`, `module_name_repetitions="allow"`, `too_many_arguments="warn"`（保留有理由的局部 allow）；`missing_errors_doc="warn"`, `missing_panics_doc="warn"`（对 `pub fn`）。
- 测试与库代码分开：库 `#[cfg(not(test))]` 内禁止 `unwrap/expect`（可用 `cfg_attr(test, allow(...))`）；CI 的 `clippy --all-targets -D warnings` 会覆盖。
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`：检查坏 intra-doc link、缺文档；`RUSTDOCFLAGS="--cfg docsrs"` 可选。
- 依赖治理：`deny.toml`（许可白名单按 `DEV_STANDARDS §2.3`；禁 GPL/AGPL/NC/商业）；`cargo machete` 查未用依赖（空壳边只会在运行时用到、依赖清单中仍「已用」所以 machete 查不出，需 `check_layering` 的 LAY-HOLLOW）。
- `cargo build --locked` / `--frozen` 确保 lock 一致；工具链固定 1.100.1（已有）。

### 5.4 文档要求（每个 crate README + 接口说明）

- 每个 crate 根 `README.md`（或 `docs/crates/<crate>.md`，但 README 更便于就地阅读）：**职责 / 不变量 / 依赖（允许+禁止+feature）/ 公开 API 地图（模块级）/ 数据与确定性口径 / 如何替换/扩展 / 测试与基准命令 / 已知 open**。当前 `crates/*/README.md` 一个都没有（仅 `lib.rs` 的 `//!` 文档）；建议先给 `wb_api`、`wb_app`、`wb_render`、`wb_save`、`wb_sim` 五个关键 crate 补，再推广。
- **接口说明**：每个 `pub trait` 必须有「契约 / 实现方 / 消费者 / mock / 版本」文档；每个 `pub fn/struct/enum` 有 `///` 文档（`missing_docs` 警告转 deny）；`# Errors`/`# Panics`/`# Determinism` 章节按 DEV_STANDARDS §3.5。
- **契约引用一致性**：README/报告中的 `C-03/TYPE-*`/`SAVE-*`/`SystemId`/预算数字必须与 `CONTRACTS-R0.md` 一致（脚本解析 R0 表格对 `wb_core::sys::SystemId` 与 `FREQ_TABLE` 做集合比对，已有 `I1_WBAPI_REPORT` 报告中的方法可脚本化）。
- **文档自动产出**：`gen_arch_metrics.mjs` → `docs/ARCH_METRICS.md`（crate、LOC、pub 面、依赖图、空壳边、测试数）并随 CI 更新；`ARCHITECTURE.md` 改为引用该产物，避免手写漂移。
- **审校/报告**：每个合并更新 `docs/I*_REPORT.md`/`I*_FIX_REPORT.md` 的「open 项」状态；`open → 关闭` 需证据；`[CONTRACT-CHANGE]` 走 INBOX。

### 5.5 Review checklist 增项（D38，所有实现审校必检）

在 `COLLAB_WORKFLOW.md` §4 与 `DEV_STANDARDS §10` 的审校清单中新增「架构分层与扩展性（ARCH）」小节，逐项通过/不通过/不适用：
1. **依赖方向**：本次是否新增/改动 Cargo 依赖或 feature？是否在 R0 允许列内？`check_layering` 结果？是否引入空壳边或可选 bevy 泄漏？
2. **跨层类型**：新类型放对层了吗（跨 crate 契约在 `wb_api`/`wb_core`，内容定义在 `wb_data`，运行态在 owner crate）？是否与现有同名类型冲突（脚本/人工）？是否更新 R0 类型登记簿？
3. **接口/trait**：是否通过 trait/消息/只读视图跨层（`WorldView`/`ViewSource`/`Command`/`SaveSectionProvider`/`NarratorProvider`/`AudioBackend`…）？是否有 mock/测试替身？是否可替换（不 `use` 实现内部）？
4. **命令/只读边界**：是否绕过 `Command` 改模拟状态（UI/渲染/工具/测试夹具）？是否把镜头/UI/墙钟/帧率送进模拟？是否改变 `world_hash` 覆盖？
5. **pub 面与文档**：新增 `pub` 项是否有 `///` 文档、是否必要、是否可 `pub(crate)`？是否避免 `pub use *`/通配导出？
6. **数据驱动**：新增内容/规则/神力/建筑/配方是否只改 RON/表？是否把内容常量硬编码进 `wb_sim`/`wb_world`？
7. **UI 边界**（涉及 wb_app/wb_render）：新页面/面板是否注册到 `ScreenRegistry/PanelRegistry`？是否只读 `ViewModel`/`WorldView`、只发 `Command`/`UiAction`？`UiState` 是否不进存档/哈希？主题/i18n/a11y/缩放/命中规则？是否可通过 `UiBackend` 替换？
8. **确定性/健壮性**：无浮点/`HashMap` 序/墙钟（遥测除外）/全局态/未登记 RNG；库代码无 `unwrap/expect` 吞错；错误类型带上下文；读档/内容损坏不 panic。
9. **测试**：新边界有单测/集成/对拍（正/反/边界），且测试能区分错误实现；基准/确定性门禁是否通过；是否新增 `#[ignore]`？
10. **文档/契约**：README/`ARCHITECTURE.md`/`I*_REPORT.md` 更新；`[CONTRACT-CHANGE]` 走流程；数字带 EV/状态戳。

---

## 6. 与 R0 契约的冲突点（现状与契约不一致，以契约为准）

| # | 现状（证据） | R0/契约要求 | 处置 |
|---|---|---|---|
| C1 | `wb_api::ids::Layer` 仅 3 变体（`Ground=0,Sky=1,Cave=2`，`wb_api/src/ids.rs:83`）；`wb_path` 本地 6 层（`types.rs:92`）；`wb_world::terrain::Layer` 为字段分层（`terrain.rs:512`） | 00 §2「`Layer { Ground, Water, Bed, Air, Cave, Sky }`」、09 §1.2 六层；`C-03/ID-05` 由 03/09 表定义；`wb_path` 报告 §10.1 已标阻塞 | **P0-3**：`wb_api::Layer` 扩为六层（值 0..=5），`wb_path` re-export；`wb_world::terrain::Layer` 改名 `FieldLayer`；需 R0 类型登记/`[CONTRACT-CHANGE]` |
| C2 | 哈希实现/类型多源：`wb_save::blake3`、`wb_data` 依赖 `blake3` crate、`wb_world::gen::hash::Hasher256`；`wb_save::world_hash/HashCadence/FirstDivergence` 与待合 `wb_world::hash` 定义不同；`HashCadence` 不在 `wb_api`（`wb_api/src` 无） | SHARED_CONTEXT §15（M-14）：`wb_core::blake3` 唯一 blake3；`wb_api` 为 `StateHash/PartsHash/HashCadence/FirstDivergence` 纯类型单源；`wb_world::hash` 为 `world_hash`/`StateHash` 增量实现单源；`wb_save` 只引用；R0 v0.3.2（M-14 ③）以及 `C-03/TYPE-17`（`HashCadence` 仅文字提及） | **P0-2**：按 M-14 收口；R0 §3.2/§3.3 补 `HashCadence`/`FirstDivergence` 行并标 owner（`wb_api`） |
| C3 | `wb_sim::phase::Phase` 与 `wb_core::sys::Phase` 并存（`wb_sim/src/phase.rs:49`）；`wb_data::q12::Q12` 与 `wb_core::fixed::Q12` 并存；`wb_headless::scenario_file::Command` 与 `wb_api::Command` 同名；`wb_save::HashCadence/FirstDivergence` 与 `wb_headless::FirstDivergence` 同名异义 | `C-03/TYPE-*`：跨 crate 类型以 `wb_api`/`wb_core` 为准，禁止各章另起同名类型；00 §2.1「Phase 定义 owner 12 §2 + 代码唯一登记 `wb_core::sys`」；`C-03/TYPE-22` `Cell` 为寻址基础类型 | **P0-3**：删除 `wb_sim::phase::Phase` 改用 `wb_core::Phase`；`Q12` 单一化（`wb_core::Q12` + serde 支持或 `wb_data` 不另立同名类型）；`ScenarioCommand` 改名；`FirstDivergence` 归 `wb_api` |
| C4 | `wb_sim::ai` 平行 DSL：`RuleDef/Trigger/Effect/CondAtom/Cmp/Intent/Needs/PeriodicBucket/LifeEventKind`（`wb_sim/src/ai/rules.rs:745/784/904/932/215/267/320`，`ai/utility.rs:108`，`ai/life.rs:77`） | `C-03` 类型单一真源；M-04 Q-20-1「规则原子以 `wb_data::dsl::atoms` 为单一真源」；`wb_api::Intent`（TYPE-14）为唯一 Intent；`wb_data::schema::rule::RuleDef`（TYPE 登记） | **P0-4**：`wb_sim::ai` 改为消费 `wb_data::dsl` + `wb_data::Index` + `wb_api::Intent`；删除平行类型/44 条硬编码规则 |
| C5 | `PassGrid` 无法在 `wb_world` 实现（R0 `CRATE-04` 禁 `wb_path→wb_world`、`CRATE-05` 禁 `wb_world→wb_path`；仅 `TestGrid` 实现） | 09 §3.2 写「`wb_world` 为 `WorldMap` 实现 `PassGrid`」；R0 `C-03/CRATE-*` 未列该 trait 归属 | **P0-5**：R0 裁决——`PassGrid` 移 `wb_api::path`（推荐）或在 `wb_sim` 做 newtype 适配器；在 R0 §3.2 补 trait 行 |
| C6 | `wb_data::load::{read_dir,load_dir}` 直接 `std::fs`（`wb_data/src/load.rs:36,367-...`） | `docs/ARCHITECTURE.md §4.8`「禁止内核 I/O：wb_sim/wb_world/wb_path/wb_data 不直接读写文件系统或网络；加载归 wb_data 的宿主驱动」；R0 `CRATE-03`「不得在加载期持世界」；00 铁律 7.1「加载归 wb_data 宿主驱动」 | **P1-2**：`ContentSource` trait + 宿主 `FsContentSource`；`wb_data::load_sources` 纯；ARCHITECTURE §4.8 与 R0 措辞同步澄清（`wb_data` 不直接 IO，宿主驱动） |
| C7 | `wb_save` 公共 API 以 `TestEntity`/`EventRecord`/`TestSim`/`ReplaySim` 为签名（`world_hash.rs:457`、`replay.rs:662`、`fixture.rs:472`、`lib.rs:97`）；`wb_headless` `SimDriver::state_hash()->u64`、FNV-1a 128 占位 | `C-03/TYPE-17` `StateHash`（32 B blake3 + `PartsHash`）；`C-03/TYPE-18` `SnapshotSource`；`C-03/TYPE-20` `SaveSectionProvider`；M-14 单源；`C-03/CRATE-10` `wb_save` 由 provider 取模拟段 | **P1-8/P1-4**：生产 API 改 `SaveSectionProvider`/`HashPart`/`wb_api::StateHash`；测试夹具 feature 化；`wb_headless` 真实 driver |
| C8 | `wb_save` 为 `wb_sim` 之外第二套 `world_hash`/`PartsHash` 实现（`wb_save/src/world_hash.rs`），且 `wb_world::gen::hash::Hasher256` 为非 BLAKE3 草案（`wb_world/src/gen/hash.rs`；`GEN_VERSION=2`） | M-14 ②：`wb_world::hash` 唯一实现、`wb_save` 只引用；`C-03/TYPE-17` `blake3`；`C-02/SYS-0086` | **P0-2/P1-5**：先合 `feat/i1-wbhash` 并收口，`gen` 切 BLAKE3（bump `GEN_VERSION` + 金值重录） |
| C9 | `wb_sim` 内容硬编码（`econ` 商品/配方/价格/税率、`life` 参数、`ai::RULES`、在飞 `wx` 表、`story` 模式）；`freq.ron` 极简解析器在 `wb_sim::freq`（`wb_sim/src/freq.rs:677`） | 00 铁律 7「物种/生境/科技/神力/建筑/物品/关系表全部数据文件（RON）」；01 §7.2「新增普通物种 0 行 Rust ≤4 文件」；`C-03/CRATE-03` `freq.ron` 解析归 `wb_data`；R0 `C-02/SYS`/`§2.3` | **P1-3/P0-4 D2**：内容表迁 `wb_data` schema/RON；`freq.ron` 解析归 `wb_data`；`wb_sim` 只消费注入的只读表 |
| C10 | `wb_api` 仍有 42 处 `TODO`（41 处 `TODO(v0.3)`）占位：`PowerEffects`/`Resolution`/`PreviewState` 零字段、`CommandKind` 仅 `Power(PowerOp)`、`WorldView::in_rect/in_radius` 无分页；`SaveError(pub &'static str)` | `C-03/TYPE-04..15/22` 需冻结字段/方法；11/21/12/23 章接口；`C-03/TYPE-06` `Receipt` 语义 | **P1-10**：随对应 owner 章定稿补全；`CommandKind` 至少补 V0 所需动作（Pause/Step/Speed/Order/Spawn/Edit/Save/Undo）；`WB_API_VERSION` 语义化 |
| C11 | `wb_world::gen` 模块路径 `r#gen` + `worldgen` 别名 + 根 `pub use`；`wb_world::gen::output` 中 `world_hash_draft` 非契约哈希 | 03 §1.2 约定 `wb_world::gen`；`world_hash` 以 `wb_world::hash` 为准（M-14） | **P1-5**：统一 `gen` 路径；`world_hash_draft` 改名/移除或标 deprecated；R0 `generator_fp`/`content_hash` 口径对齐 |
| C12 | `wb_headless` `data_hash/content_hash/rule_hash/fixture_sha256` 用 FNV-1a 128 占位（`I4_WBHEADLESS_REPORT` O-3）；`wb_render`/`wb_app` 不消费 `wb_world` | `C-03/SAVE-04` `data_hash/content_hash` 32 B；`C-03/SAVE-03` `rule_hash`；M-14 | **P1-4/A3**：切 `wb_data` 的 `content_hash/data_hash/rule_hash` + `wb_core::blake3`；在 `wb_headless` 真实 driver 后启用 |
| C13 | `docs/ARCHITECTURE.md` 仍写「I0 占位/12 个 crate 占位/零第三方依赖/旧依赖边」；`docs/DEV_STANDARDS.md §2.2` 旧表；`Cargo.toml` 注释「当前为零第三方依赖阶段」 | 文档与实现同步（NFR-09）；R0 为权威、文档冲突以 R0 为准 | **P1-13 DOC1**：按 `d422a0c` 快照更新；在 CI 中 `check_layering` 输出度量并以 diff 检查；本报告作为首轮基线 |
| C14 | `wb_mod`/`wb_net` 在 main 为占位（19/17 LOC），在飞分支已实现；`wb_mod` 依赖 `serde/ron` 未列入 CI 白名单/`DEV_STANDARDS §2.4` 当前表写「零第三方（占位）」 | `C-03/CRATE-07/11`；`DEV_STANDARDS §2.4` 依赖授予表；CI `normal_third_party` | 合并 `feat/i2-wbmod`/`feat/i3-wbnet` 时同步更新 CI 白名单、`DEV_STANDARDS §2.4`、`TOOLCHAIN_COMPLIANCE_REPORT.md`；见 §1.6/§4.5 |

---

## 7. 巡检清单与复检脚本建议（U39 首轮基线）

> 呼应 `synthesis/ops/ARCH_HEALTH_PATROL.md` 的 A–G 七类；每项含「检查对象 / 命令或方法 / 通过标准 / 常见问题 / 判级 / 自动化」。每次 Quick/Standard/Deep 巡检按本表抽取（Quick 至少 A/B/D/E，Deep 全量）。

### 7.1 可重复检查项清单

| # | 类别 | 检查对象 | 命令 / 方法 | 通过标准 | 常见问题（本仓库示例） | 判级 | 自动化 |
|---:|---|---|---|---|---|---|---|
| 1 | A 依赖 | 13 crate 声明依赖 | `cargo metadata --no-deps --format-version 1 --offline` + 对照 R0 §3.1 允许列 | 全部直接依赖 ∈ 允许列；无 `wb_script`；DAG 无环 | 新分支加了 `wb_sim→wb_save` 或 `wb_render→wb_world` | P0 | ✅ 全自动 |
| 2 | A 依赖 | 禁止边/传递闭包 | `cargo tree --workspace -e normal --prefix none`；`cargo tree -p wb_render --features …`、`cargo tree -p wb_app --features bevy_view` | 内核 crate 任何 feature 无 bevy/wgpu/winit/render/world 越层 | optional bevy 经 feature 传播到 `wb_render`；`wb_data→wb_world` | P0 | ✅ 全自动 |
| 3 | A 依赖 | 空壳边 / 未声明引用 | `check_layering.mjs` LAY-HOLLOW-01 / LAY-UNDECL-01（源码去测试/注释后 `wb_x::` 统计） | 仅 `HOLLOW_EDGES.md` 已登记项；无未声明使用 | `wb_sim` 3 条、`wb_headless` 6 条空壳边 | P1 | ✅ 全自动 |
| 4 | A 分层 | 分层泄漏（IO/时钟/引擎/越层） | `grep -rn 'std::fs\|std::time::Instant\|bevy\|wgpu\|winit' crates/wb_{core,api,data,path,world,sim,save,mod,net,narrative}/src`（排除 test/bench/注释）；CI `deps` | 内核 0 命中（允许清单除外）；`wb_data::load` 过渡项登记 | `wb_data/src/load.rs:36` fs；`wb_path/queue.rs:25,682` Instant | P1/P2 | ✅ 全自动 |
| 5 | B 接口 | `wb_api` trait 生产实现覆盖 | `grep -rn 'impl .* for ' crates --include='*.rs'`（对照 `wb_api` 的 7 trait） | 每个跨层 trait 至少 1 个生产实现（V0 目标集：WorldView/ViewSource/PowerHandler/SaveSectionProvider/SnapshotSource） | 目前仅测试 Dummy/`TestSim`/`DemoWorld` | P0 | ⚠️ 半自动（人工确认） |
| 6 | B 接口 | 契约归属与同名类型 | `check_layering.mjs` LAY-TYPE-01（跨 crate `pub struct/enum/trait/type` 同名清单） | 无未登记同名异义；白名单外 0 | `Layer×3`、`Phase`、`Q12`、`Command`、`FirstDivergence`、`Needs` | P0/P1 | ✅ 全自动 |
| 7 | B 接口 | trait 可替换性/注入 | 检查 `wb_render/audio/backend.rs`、`wb_narrative/provider.rs`、`wb_world/elem/bridge.rs`、`wb_sim/schedule.rs` 模式；查 `use wb_*::` 实现内部 | 跨层只经契约；每个可替换边界有 Null/Mock | 无 `UiBackend`/`Renderer`/`SaveCodec`/`ContentSource`/`InputBackend`；`wb_narrative` 用 `wb_save::blake3` | P1 | ⚠️ 人工+脚本 |
| 8 | B 接口 | `pub` 面与重导出 | `check_layering` 度量（`pub` 行/文件、`pub mod`/`pub use`、`pub use *`）；`cargo doc` | 环比无未说明暴涨；无通配；新 `pub` 有文档 | `wb_world` 1,394、`wb_sim` 2,119、`wb_render` 1,207 pub 行；`wb_api` 6 条 `pub use *`；`wb_app` demo 全 pub | P1/P2 | ✅ 全自动 |
| 9 | C 质量 | `unsafe` | 文本扫描（已有 CI）+ `#![forbid(unsafe_code)]` + `cargo clippy` | 0 命中 | 无 | P0 | ✅ 全自动 |
| 10 | C 质量 | `unwrap/expect/panic` 库路径 | 去 `#[cfg(test)]` 段后 grep；clippy `unwrap_used/expect_used/panic`（拟加 warn） | 可恢复路径 0；不变量 `expect` 带 `// invariant:` | 粗估非测试：wb_save 12、wb_core 11、wb_world 7、wb_data 4、wb_path 2、wb_sim 1（需逐条确认是否不变量） | P1/P2 | ✅ 半自动 |
| 11 | C 质量 | TODO/FIXME/HACK/XXX | `grep -rnE 'TODO\|FIXME\|HACK\|XXX' crates/*/src --include='*.rs'`（排除 tests） | 只减不增；每条关联 owner/到期 | `wb_api` 42（多为 `TODO(v0.3)` 占位）；`wb_sim` 6；`wb_headless` 1 | P2 | ✅ 全自动 |
| 12 | C 质量 | clippy/fmt/test | `cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked`（或 nextest + doc） | 全绿；失败数 0；忽略测试清单有理由 | 本轮未复跑（只读审校）；合并前必须由实现/审校子进程实跑 | P0（门禁） | ✅ 全自动 |
| 13 | D 稳定 | 确定性静态扫描 | 浮点（`f32/f64`/`as f32`）在裁决路径；`HashMap/HashSet` 迭代；`rand::`；全局 `static mut`；`Instant/SystemTime` | 内核裁决路径 0 未白名单命中；测试/基准/表现层豁免有记录 | `wb_core` math/Q12 有 float（LUT 允许）；`wb_world/gen` 生成期浮点白名单；`wb_render` 表现层 f32 允许；`wb_path` Instant 仅遥测 | P0/P1 | ✅ 全自动（需路径白名单） |
| 14 | D 稳定 | 库内 IO/全局态/panic 面 | `grep std::fs`；`static mut`/`OnceLock`；`catch_unwind`；分配器/容量上限检查 | 内核无 fs（`wb_data::load` 过渡）；无全局可变态；容量有界 | `wb_data/load.rs` fs；其余内核无 fs；无 `static mut` | P1/P2 | ✅ 半自动 |
| 15 | E 测试 | 测试规模/密度/失败 | `#[test]` 计数（src+tests）、`cargo test --workspace`、doctest；覆盖率工具（可选 `cargo llvm-cov` 夜间） | 新模块有测试；core/api 单测覆盖关键分支；无失败；`#[ignore]` 有理由 | 当前属性数 1,145；`wb_mod`/`wb_net` 占位 0 测；部分大测试文件未拆 | P1/P2 | ✅ 全自动 |
| 16 | E 测试 | 门禁真实性/证据 | `verify_all.mjs` / `audit` / CI 日志 / `I*_REPORT` 数字与 `results/` 对照；`cargo test` 真跑 | 门禁真实运行且留痕；报告数字可复现 | 部分报告引用旧快照；`wb_headless` 玩具数据非真实内核 | P1 | ⚠️ 人工+脚本 |
| 17 | F 文档 | 契约-实现一致性 | 脚本解析 R0 §2.2 `SystemId` 表 vs `wb_core::sys`（73+MOD）、§2.3 `FREQ_TABLE`（69）、§3.4 段 0–22 vs `wb_save::sections`、§3.2 类型 vs `wb_api` | 集合/编号/字段一致；偏差有登记 | `HashCadence`/`FirstDivergence` 未入 R0/wb_api；`Layer` 3 vs 6；`SYS`/`FREQ` 已有核对工具（I1 报告） | P0/P1 | ✅ 半自动（解析脚本待写） |
| 18 | F 文档 | 文档链接/断链/字数 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`；`verify-notes`；蓝图字数/章节脚本 | 0 broken link；0 missing docs；文档达标 | 无 crate README；`ARCHITECTURE.md`/`DEV_STANDARDS.md` 过时；`wb_app`/`wb_render`/`wb_save` 有 `missing_docs`，其余依赖 lint 继承 | P1/P2 | ✅ 全自动 |
| 19 | G 需求 | UI-SCR-01…31 与功能缺口对照 | 对照 `GAME_DEV_REQUIREMENTS §1/§2` 与 `wb_app` 源码（`screens/`、`panels/`、`ScreenRegistry`、截图） | 每页有归属模块/状态/验收；新页面不改内核 | 目前 31 页全缺口；`wb_app` 无 `ui/` 模块 | P1（随里程碑） | ⚠️ 人工+清单 |
| 20 | G 需求 | 扩展样例（内容+页面+适配层） | 按 `ARCHITECTURE_LAYERING_GUIDELINES` 的 3 个演练每年/每里程碑执行一次并记录 | 新增物种/规则仅改 RON；新增页面只改 wb_app::ui；替换 UI/音频后端不动核心 | 待执行（排入 I5/I6 后续批次） | P1/P2 | 人工演练 |
| 21 | G 运维 | 度量趋势（pub/LOC/依赖/测试/TODO） | `gen_arch_metrics.mjs` 存 `docs/ARCH_METRICS.md` + 历史 JSON；对比上次巡检 | 无未说明的 pub 面/LOC 暴涨（如 >15%/波次）；依赖数只减不增 | 审计期间 main 从 ~40k LOC 增至 136k LOC（多分支合并），需每波重新基线 | P2 | ✅ 全自动 |

### 7.2 复检脚本与产物格式

- **`workspace/scripts/check_layering.mjs`**（新建，见 §5.2）：产出 `synthesis/ops/patrols/layering-<YYYY-MM-DD>.json`（`{snapshot, findings[], metrics, hollow_edges[]}`）与 `synthesis/qa/arch-layering-u38-recheck-<n>.md`（表格对比上次）：每项 `PASS/FAIL`、`OPEN→FIXED/WONTFIX/DEFERRED`。
- **`workspace/scripts/gen_arch_metrics.mjs`**（可合并进上者）：生成 `game/docs/ARCH_METRICS.md`（每 crate：files/LOC/pub 行/pub mod/use/fn/type/const/#[test]/最大文件 top20/依赖边/空壳边）与 `docs/ARCH_DEPGRAPH.txt`（ASCII 图）；每次合并更新，CI 检查仅允许白名单（如文档提交）变更。
- **`workspace/scripts/check_arch_diff.mjs`**（PR 级）：通过 `git diff <base>...HEAD --stat` 与 `check_layering --since` 只检查新增违规：新依赖边、新 `pub use *`、新同名类型、新 `use wb_*` 越层、新增 `std::fs`/`Instant`、新增 `unwrap/expect`、新 `TODO`；输出到 PR 注释/CI step summary。
- **巡检周期**（对齐 `ARCH_HEALTH_PATROL.md`）：Quick 每次合并后（A/B/D/E 抽查 + 门禁实跑）；Standard 每 3–5 轮（A–G 全类 + 代码/文档双仓）；Deep 里程碑前（全量 + 替换演练 + 稳定性压力 + 文档全审）。记录格式：`synthesis/ops/patrols/{quick|patrol|deep}-<date>-<n>.md` + 台账 `ARCH-YYYYMMDD-nn`。
- **复检判定**：P0 必须 0 才可进入下一里程碑；P1 必须 `FIXED`/`WONTFIX`（主进程裁决理由）或 `DEFERRED`（有期限+风险接受）；P2 排期。

### 7.3 下一轮巡检重点复查项（按优先级）

1. **合并后哈希单源是否落地**：`wb_core::blake3` 是否唯一 BLAKE3 实现；`wb_save::blake3`/`wb_data` 的 `blake3` 依赖/`wb_world::gen::hash::Hasher256` 是否删除或切换；`wb_world::hash` 合并后 `wb_save` 是否仅引用；`HashCadence/FirstDivergence/StateHash` 是否只在 `wb_api`（+ `wb_world::hash` 实现）；金值/回放头是否重录。
2. **`wb_sim::Simulation` 组合根与真实 trait 实现**：`wb_api` 7 trait 的生产实现表；`wb_headless` 真实 `SimDriver` 适配与 `wb_app` `SimBridge` 是否共用；`DemoWorld/ToyDriver/TestSim` 是否已降为 feature/fixtures。
3. **类型统一进展**：`Layer` 六层、`Cell` 唯一、`Phase`/`Q12`/`Command`/`FirstDivergence` 是否消重；`wb_sim::ai` 平行 DSL 是否切换到 `wb_data::dsl`/`wb_api::Intent`；跨 crate 同名类型脚本结果。
4. **合并分支冲突是否按 §1.6 清理**：`feat/i3-wbnet`、`feat/i2-wbmod`、`feat/i5-atlas`、`feat/i6-wx/poli/story`、`feat/i1-wbhash` 合并后是否还留本地 `HashCadence`/`PatchOp`/`Settlement`/`atlas.rs` 冲突。
5. **`PassGrid`/`ContentSource`/`SaveCodec`/`UiBackend`/`Renderer` 契约**是否落盘（R0 裁决后）；`wb_world::WorldMap` 是否驱动 `PathQueue`；`wb_data` 是否无 `std::fs`；`wb_save` 是否无测试夹具入公共 API。
6. **UI 骨架（U1）**是否合入：`wb_app::ui` 模块/`UiBackend`/`NullUiBackend`/`ScreenRegistry`/`PanelRegistry`/`Theme`/`I18n`/`UiState`/ViewModel；是否至少有 Boot/MainMenu 一页 + 布局/命中/语义测试 + 截图；是否严格只读 `WorldView`/只发 `Command`。
7. **门禁上线**：`check_layering.mjs` 是否进 CI；`RUSTDOCFLAGS=-D warnings cargo doc` 是否阻断；`docs/ARCHITECTURE.md`/`DEV_STANDARDS.md` 是否与 `d422a0c`/最新 main 同步；crate README 5 个关键 crate 是否补齐；clippy lint 是否收紧。
8. **主分支移动注意**：审计期间 main 由 `e557e4f` 推进到 `d422a0c`（9 次合并），下次巡检先记录 `git rev-parse HEAD` 与 `cargo metadata` 快照，再跑脚本；对「已合入 vs 仍在飞」分别核对（§1.6 表需按最新分支 tip 更新）。

---

## 8. 证据索引与复核命令

- 快照与历史：`git -C E:/新worldbox项目调查/game log -1 --format='%H %ci %s'`（本次 `d422a0c` 2026-12-17 21:30:22 +0800）；审计期间合并序列见文首。
- 依赖：`cargo metadata --no-deps --format-version 1 --offline`；`cargo tree --workspace --locked --offline -e normal`；`cargo tree -p wb_sim -e normal --prefix none`。
- 度量：`for d in crates/*; do … find src -name '*.rs' | wc -l / cat | wc -l / grep '^\s*pub'`；`find crates -path '*/src/*' -name '*.rs' -exec wc -l {} + | sort -nr`。
- 跨 crate 同名类型：Python 正则 `^(?:pub(?:\([^)]*\))?\s+)(struct|enum|trait|type)\s+([A-Z][A-Za-z0-9_]+)` 按 crate 聚合。
- 关键证据文件：`game/crates/wb_api/src/{lib.rs:49-54,ids.rs:83,122,command.rs:52,147,356,view.rs:80,215,power.rs:140,ui.rs:16-222}`；`wb_core/src/{sys.rs:38,109,fixed.rs:78,hash.rs:126,blake3.rs}`；`wb_path/src/{grid.rs:127,242,types.rs:44,92,queue.rs:25,682}`；`wb_world/src/{terrain.rs:512,lib.rs:72-114,grid.rs:259-265,gen/hash.rs,gen/mod.rs:588-734,edit/mod.rs,elem/bridge.rs:25}`；`wb_sim/src/{lib.rs:42-83,phase.rs:49,freq.rs:273,677,schedule.rs:20,35,command.rs:36,econ/*,life/*,ai/rules.rs:745/784/904/932,story/mod.rs}`；`wb_save/src/{lib.rs:66-132,world_hash.rs:45,133,349,457,blake3.rs,fixture.rs:472,replay.rs:662}`；`wb_narrative/src/{hash.rs:27,provider.rs:136,gateway.rs:470}`；`wb_render/src/{lib.rs:61-109,ui.rs,camera.rs,instance.rs,tiles.rs:18,audio/backend.rs:19,audio/cue.rs}`；`wb_app/src/{lib.rs:187-592,main.rs}`；`wb_headless/src/{lib.rs:52,84-89,driver.rs:192,scenario_file.rs:99,report.rs:387,toy.rs:126}`；`.github/workflows/ci.yml`；`game/docs/{ARCHITECTURE.md,DEV_STANDARDS.md}`；`参考项目/synthesis/blueprint/{CONTRACTS-R0.md v0.3.1,SHARED_CONTEXT.md §9–§15,GAME_DEV_REQUIREMENTS.md §6}`, `synthesis/ops/ARCH_HEALTH_PATROL.md`。
- 只读边界：本次审计未写入 `game/` 任何文件、未创建 worktree/分支；只新增本报告与 `ARCHITECTURE_LAYERING_GUIDELINES.md`。

> **复核命令（只读）**
> ```bash
> cd E:/新worldbox项目调查/game
> git rev-parse HEAD
> cargo metadata --no-deps --format-version 1 --offline | python -c "import sys,json; m=json.load(sys.stdin); [print(p['name'], [d['name'] for d in p['dependencies'] if not d.get('optional',False)], [d['name'] for d in p['dependencies'] if d.get('optional',False)]) for p in sorted(m['packages'], key=lambda x:x['name'])]"
> grep -rn 'impl .* for ' crates/wb_sim/src crates/wb_world/src crates/wb_save/src --include='*.rs' | grep -E 'WorldView|ViewSource|PowerHandler|SaveSectionProvider|SnapshotSource|HookHost|PassGrid'
> ```
