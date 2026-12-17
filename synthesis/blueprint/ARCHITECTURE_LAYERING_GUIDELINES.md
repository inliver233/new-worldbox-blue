# 《新世界盒》架构分层与扩展性强制规范（ARCHITECTURE_LAYERING_GUIDELINES）

> **性质**：后续所有编码/审校/合并子进程的**必读强制规范**（U38/D38、U39/D39）。与 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`GAME_DEV_REQUIREMENTS.md` §6、`game/docs/DEV_STANDARDS.md` 同级；冲突时以 `CONTRACTS-R0.md` 为最高权威，其次本规范。首轮基线审校：`synthesis/qa/arch-layering-u38.md`（`main @ d422a0c`）。
> **2026-12-18 修订（D44/D45，fix-patrol-f-r2）**：`wb_app` 允许依赖以 D44（`CONTRACTS-R0.md` §8.5 `V04-CRATE-01`，v0.4 候选）为准：L4 可依赖下层 L0–L3（含 `wb_world/wb_data/wb_path/wb_headless`）；下层不得反向依赖 L4；`wb_headless→wb_app` 仍禁。M-14 后 `HashCadence` 规范类型在 `wb_core::hash`，`wb_api`/`wb_save` 仅重导出；`wb_net` 本地副本须删除/改名（修复中：另一子进程正改 `wb_net` 代码；`fix/patrol-c-r2` `9c0a2bb` 已改名 `NetHashCadence` 待合 main）。
> **适用范围**：`E:/新worldbox项目调查/game` 的 13 个 active crate（`wb_core, wb_api, wb_data, wb_path, wb_world, wb_mod, wb_render, wb_sim, wb_save, wb_net, wb_narrative, wb_app, wb_headless`）；`wb_script` 为保留名，不创建；不新增 `wb_ui`/`wb_engine` crate（R0 13 crate 冻结；若必须新增走 `[CONTRACT-CHANGE]` 主进程裁决）。
> **检查方式**：每轮实现审校（D38）与常设巡检（U39）按下文 G1–G12 逐条判定；`workspace/scripts/check_layering.mjs` 为自动门禁。

---

## 1. 分层与依赖规则（硬约束）

| 层 | crate | 允许依赖（直接） | 禁止 |
|---|---|---|---|
| L0 基础 | `wb_core` | 仅 `std/core`（自实现 RNG/定点/BLAKE3；零第三方） | 任何领域 crate、bevy、IO、网络、墙钟、可变全局态 |
| L1 契约/内容 | `wb_api`、`wb_data` | `wb_api→wb_core`；`wb_data→wb_core,wb_api`（+ `serde/ron`；哈希用 `wb_core::blake3`） | `wb_api` 依赖实现/引擎/IO/时钟；`wb_data` 依赖 `wb_world/wb_sim/wb_render`；`wb_data` 内直接 `std::fs`（I/O 经 `ContentSource` 注入） |
| L2 世界/模拟 | `wb_world`、`wb_path`、`wb_mod`、`wb_sim` | `wb_world/wb_path/wb_mod→wb_core,wb_api,wb_data`；`wb_sim→wb_core,wb_api,wb_world,wb_path,wb_data` | 任何 L2 依赖 `wb_save/wb_net/wb_narrative/wb_render/wb_app/wb_headless` 或 bevy/wgpu/winit；`wb_world`/`wb_path` 互指（`PassGrid` 见 §1.1） |
| L3 服务 | `wb_save`、`wb_net`、`wb_narrative` | `wb_save→wb_core,wb_api,wb_world,wb_data`；`wb_net/wb_narrative→wb_core,wb_api,wb_save` | 依赖 `wb_sim` 内部、bevy、持世界锁、另立 `HashCadence/StateHash/FirstDivergence` 副本 |
| L4 表现/装配 | `wb_render`、`wb_app`、`wb_headless` | `wb_render→wb_core,wb_api`；`wb_app→wb_core,wb_api,wb_sim,wb_save,wb_render`（**D44 裁决（v0.4 候选 `V04-CRATE-01`）增 `wb_world,wb_data,wb_path,wb_headless`**；按 feature：`wb_mod/wb_net/wb_narrative`；可选 `bevy`）；`wb_headless→wb_core,wb_api,wb_sim,wb_save,wb_world,wb_path,wb_data`（可选 net/narrative/mod） | `wb_render` 见 `wb_sim/wb_save/wb_world/wb_path`；`wb_app` 直接改模拟状态/把不可见实体映射为 Bevy 实体/把镜头状态送入模拟；`wb_headless` 见 bevy/`wb_render/wb_app` |

**G1 依赖方向书写的铁律**：
- 只向下依赖、同层不互指；新增直接依赖必须先改 R0 §3.1 并同步 CI 白名单；禁止任何环。
- **不得用 `use wb_x as _;` 占位冒充集成**：未真实使用的依赖不声明（或登记 `docs/HOLLOW_EDGES.md` 并给到期里程碑，每里程碑清理）。
- `bevy` 只允许 `wb_app` 的 `optional` 依赖 + `feature = "bevy_view"`（默认关）；`wb_render` 及所有内核 crate 任何 feature 下零 bevy/wgpu/winit。若某个内核 crate 需要 blake3/serde 等第三方，先过 `DEV_STANDARDS §2.4` 依赖授予表并更新 CI 白名单；能由 `wb_core` 自实现/包装的（如 BLAKE3）优先 `wb_core`。
- feature 命名与默认值固定：`bevy_view`（wb_app，默认关）、`debug_ui`（wb_app egui 调试，默认关，发布不链接 egui）、`audio`/`atlas`（wb_render 可选模块，默认开）、`net`/`llm`/`mods`（wb_app/wb_headless，默认关）、`fixtures`（测试夹具，默认关）。新 feature 须在 crate README 与本规范登记。
- **数据流方向**：写 = `Command`/`PowerOp` 入 `CommandQueue`（唯一写入口，经 `Issuer` 表来源）；读 = `WorldView`/`FrameDelta`/`FxEvent` 下行；`Fact` 入 `world_hash`、`Narrative` 只入档不入哈希、`Fx` 纯表现不回写。表现层（渲染/UI/音频）永不回调模拟，模拟永不读相机/帧率/墙钟。

### 1.1 特殊归属裁决（必须遵守）
- **`PassGrid`**：R0 禁止 `wb_world↔wb_path`，故 `wb_world` 无法直接实现 `wb_path::PassGrid`（孤儿规则）。主进程裁决后按 A 或 B 执行：A（推荐）把 `PassGrid`/`Mode`/`Profile`/`Adjacency` 移入 `wb_api::path`，`wb_world` 实现 `wb_api::PassGrid for WorldMap`；B 在 `wb_sim` 定义 `WorldPassGrid<'a>(&'a WorldMap)` 适配器。**不得**私自让 `wb_world` 依赖 `wb_path` 或让 `wb_path` 依赖 `wb_world`。
- **BLAKE3/哈希**：唯一实现 `wb_core::blake3`；唯一纯类型 `wb_api::{StateHash,PartsHash,HashCadence,FirstDivergence}`；唯一 `world_hash`/增量 `StateHash` 实现 `wb_world::hash`；`wb_save`/`wb_net`/`wb_narrative` 只引用，不得自建同名类型/哈希实现；`wb_data` 不得直接依赖 `blake3` crate。
- **坐标与层**：`wb_api::{Cell,Layer}` 为唯一寻址/层类型（`Layer` 六层：`Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`；`Cell::at/idx/layer()` 便利方法）；`wb_world::terrain::Layer` 更名 `FieldLayer`；`wb_path`、`wb_world::elem`、`wb_world::edit` 删除/适配自有 `Cell`/`Layer`/`CellCoord`/`CellPos`；不得在跨 crate 签名里用裸 `u32` 槽位或自定义坐标。
- **`Phase`/`Q12`/`Command`**：`Phase` 唯一 `wb_core::sys::Phase`（`wb_sim` re-export，不另立枚举）；`Q12` 唯一 `wb_core::Q12`（`wb_data` 通过 serde 包装/转换，不另立同名）；`Command` 唯一 `wb_api::Command`（headless 场景 DSL 命名 `ScenarioCommand` 并映射到 `wb_api::Command`）；`FirstDivergence` 唯一 `wb_api`（headless 的报告类型改名/复用）。

---

## 2. 接口契约原则（G2–G5）

**G2 跨层边界必须用 trait / 消息 / 事件 / 只读视图，不允许实现直连。** 现有/目标契约：
- 读：`wb_api::view::{WorldView, ViewSource, FrameDelta, FxEvent}`（`WorldView` 建议补分页游标；`WorldView: Send+Sync`、不返 `&mut`、不返内部容器）。
- 写：`wb_api::{Command, CommandBatch, PowerOp, Intent}` + `CommandSink`（wb_app/wb_headless 适配）；命令回执 `Receipt`/`RefuseReason`。
- 模拟控制：`wb_api::sim::{SimDriver/SimControl}`（取代 `wb_headless::driver::SimDriver`）；`step/tick/state_hash()->wb_api::StateHash/metrics/view_source()/power_handler()/save_provider()`；`wb_sim::Simulation` 为唯一组合根并实现 `ViewSource/PowerHandler/SaveSectionProvider/SnapshotSource/HookHost`；`wb_headless`/`wb_app` 共用同一契约。
- 事件：`SimEventBus`/`FramePublisher`（阶段 8 末尾 `Publish` 子步：三缓冲/`ArcSwap` 发布 `FrameDelta`+`FxEvent`；`Fact`/`Narrative` 分流）。
- 存档：`wb_api::{SaveSectionProvider, SectionWriter, SnapshotSource}` + `SaveCodec`（纯 bytes 编解码/迁移/校验，`wb_save`）+ `SaveStore`（原子写/备份/列表，宿主 `wb_app`/`wb_headless`）。
- 内容：`ContentSource`（`read_all/roots/watch`）由宿主提供（`FsContentSource`/`MemoryContentSource`/`PackContentSource`）；`wb_data::load_sources` 为纯函数；`wb_mod` 五阶段 overlay。
- 表现：`wb_render` 产出纯 CPU 数据（相机/瓦片/48B 实例/光照/动画/UI 布局度量/音频导演数据/着色器文本）；`Renderer`/`RenderFrame`/`RenderPassId` trait（GPU 实现 `BevyRenderer` 在 `wb_app`）；`AudioBackend`（`wb_render::audio::backend`，`KiraBackend`/`NullBackend`）；`InputBackend`（`BevyInputAdapter`/`ScriptedInput`，事件→`Action`→`UiAction`/`Command`）。
- UI：`UiBackend`（`BevyUiBackend` 玩家 UI；`EguiDevBackend` 仅 `debug_ui`；`NullUiBackend` 测试/无头）+ `UiFrame`/`UiNode`（纯数据）+ `UiAction` + `ScreenRegistry`/`PanelRegistry`/`WidgetRegistry`/`ToolRegistry`/`LayerRegistry`（RON 驱动）+ `UiState`（仅视图状态，不入档/不入哈希）+ `ViewModel`（只读派生）。
- LLM：`wb_narrative::provider::NarratorProvider`（模板/录制回放/真实 provider 注入；默认关、`effects_enabled=false`、不进 `world_hash`）。

**G3 版本化与向后兼容**：`wb_api` 用 `WB_API_MAJOR/MINOR`（或 SemVer）替代单一 `WB_API_VERSION`；公共字段/枚举变体只增不改（会扩展的枚举加 `#[non_exhaustive]`）；删改须升 major 并登记 23 章 Mod 兼容表；`wb_data` 内容 `schema_version` 独立；存档 `format_major/minor` + 显式 `migrate()`（禁 `serde(default)` 冒充迁移）；`FrameDelta`/`SaveSection`/`UiFrame`/`RenderFrame`/协议消息各带 schema/section 版本；读端遇未知段/字段跳过并保留（`SFLAG_UNKNOWN_OK`）；破坏性变更在 PR 必须标 `[CONTRACT-CHANGE]` 并走 INBOX 裁决。
**G4 错误类型统一**：每 crate 一个 `#[non_exhaustive]` 错误枚举并实现 `Display + std::error::Error`，带上下文（path/mod_id/id/expected/actual/段名/偏移）；加载/内容错误用 `ContentDiagnostic` 一次收集全部（含 `file:line:col + did_you_mean`）；命令拒绝统一 `RefuseReason`；`wb_api::SaveError` 改为结构化枚举（替代 `&'static str`）；库 crate 禁止 `anyhow`/`Box<dyn Error>`；可恢复路径禁止 `unwrap/expect`（不变量 `expect` 必须写 `// invariant: 理由` 并附 `# Panics`）；禁止 `let _ =` 吞错。
**G5 泛型 vs 动态分发**：热路径（每 tick/实体/格）静态分发（泛型/闭包/直接调用，零堆分配，遵守 `GATE-07`）；跨层/进程边界用对象安全 `dyn`（`Arc<dyn WorldView>`、`&dyn PowerHandler`、`&mut dyn SectionWriter`、`Box<dyn NarratorProvider>`、`&mut dyn AudioBackend/UiBackend/ContentSource`）以便替换与测试 mock；封闭集合用枚举（`CommandKind`/`IntentKind`/`RefuseReason`/`UiAction`/`OverlayId`）不用 trait；`dyn` trait 不得含泛型方法。

---

## 3. 模块、`pub` 面与文档纪律（G6–G8）

- **G6 模块组织**：一个模块一个领域概念；`lib.rs` 只做 `//!`、属性、`mod` 声明和**精选** `pub use`（禁止 `pub use module::*;` 通配）；实现放职责单一子模块；内部用 `pub(crate)`；跨 crate 调用只经 `wb_api` 契约或 `wb_core` 设施，不访问内部字段。建议单文件 ≤800 行、单函数 ≤60 行（超出拆分；当前 `wb_data/validate.rs` 4,056、`wb_sim/ai/rules.rs` 3,303、`story/event.rs` 2,244 等需拆）。
- **G7 `pub` 面收窄**：新增 `pub` 必须有 `///` 文档并说明为何跨 crate 需要；只读视图不返回内部容器引用（`chunks(&self)->&[Chunk]`、`eco_mut()` 这类改为受控迭代/方法）；每个 crate 用「精选 facade + `pub(crate)` 内部」；`wb_app` 的 demo 代码（`DemoWorld`/`generate_atlas`/`build_scene`/`run_smoke`）移到 `examples/` 或 `feature="demo_scene"`；`wb_save` 的 `TestSim/ReplaySim/fixture`、`wb_headless` 的 `ToyDriver` 移 `feature="fixtures"` 或 `#[cfg(test)]`。
- **G8 文档**：每个 crate 根 `//!` 写明职责/不变量/依赖（允许+禁止+feature）/确定性等级/线程模型；每个 `pub` 项有 `///`（`# Errors`/`# Panics`/`# Determinism` 按需）；每个 `pub trait` 写清「实现方/消费方/mock/版本」；**每个 crate 一个 `README.md`**（职责、公共 API 地图、依赖、替换/扩展指引、测试与基准命令、open 项）；`cargo doc --workspace --no-deps` 以 `RUSTDOCFLAGS="-D warnings"` 零告警；全 crate 根加 `#![warn(missing_docs)]`；`docs/ARCHITECTURE.md`/`DEV_STANDARDS.md` 随每波合并同步；架构度量由脚本产出（`docs/ARCH_METRICS.md`），不手抄数字。

---

## 4. 内容数据驱动与扩展点（G9–G10）

- **G9 内容与代码分离**：物种/规则/生境/神力/建筑/物品/配方/科技/职业/天气/故事模式全部 RON 数据，由 `wb_data` Schema/校验/索引/哈希（`ContentDiagnostic + schema_version + data_hash/content_hash/rule_hash + 闭集 Patch`）；`wb_sim`/`wb_world` 只消费注入的只读表/注册表，**禁止硬编码内容表**（当前 `wb_sim::{econ,life,ai::rules,wx,story}` 硬编码为待改项）；新增普通物种/规则/建筑/物品目标 0 行 Rust、≤4 文件、≤0.5 人日；规则原子以 `wb_data::dsl` 为单一真源（`wb_sim::ai` 不得另立 `RuleDef/Trigger/Effect/CondAtom`）；`wb_data` 不持世界、不直接读文件系统（`ContentSource` 注入）；`freq.ron` 解析归 `wb_data`，`wb_sim::freq` 只消费 `FreqTable`。
- **G10 扩展点**：Mod/插件钩子走 `wb_api::{HookHost,HookId,Observation,Intent}`（H01–H19；`wb_script` 不建）；新系统走 `wb_core::sys::SystemId`（只追加不复用，0x8000+ Mod 分配表随段 17 入档）+ `FreqSpec` + `wb_sim::schedule::Scheduler`；新 UI 页面/面板/工具/图层走 `wb_app::ui::registry`（RON 派生，禁止硬编码按钮/清单，启动断言注册表并集与图标集合一致）；新渲染 pass/层走 `wb_render::{layer,shaders,pass}` 注册；存档段只用 R0 0–22（新增走变更流程）；音频 cue/事件只改 `wb_render::audio::{table,event}`；世界生成保持 17 步固定（扩展走 `GenParams`/`WorldMap::edit`）。每个扩展点必须有 1 个 Null/Mock 实现 + 1 个真实实现 + 测试。

---

## 5. UI 模块与可替换性强制规则（G11）

- **目录与角色**：`wb_app/src/{app,bridge,input,ui,render,audio,debug}`；`ui/{mod,backend*,node,registry,router,theme,i18n,a11y,layout,viewmodel/,screens/,panels/,widgets/}`；`wb_render::ui` 仅保留渲染侧布局/度量常量（`UiRect/UiLayout/UiScale/measure_text/UiInstance`），不承载屏幕逻辑；`wb_api::ui` 仅纯类型/契约（`Tool/Pickable/Overlay*`+ 视需要 `UiAction/ScreenId` 等）。
- **解耦铁律**：屏幕/面板/控件只读 `Arc<dyn WorldView>`/`ViewModel`/`UiState`，只产出 `UiAction`（由 `CommandSink` 转 `wb_api::Command`：`PowerOp`/投放/编辑/步进/倍速/暂停/存读/撤销重做）与路由动作；不得 `use wb_sim::*` 内部类型、不得持 `&mut World`；`PowerHandler::preview` 与 `apply` 共用 `resolve`；`Receipt::Refused` 显示可读 `RefuseReason`；`UiState`（选中/图层/跟随/面板/提示条/主题/快捷键/`SpeedMeter`/`UndoUiState`）不进存档、不进 `world_hash`、不进回放；面板数值不在 UI 侧重算（读 `WorldView`/派生结构）；刷新节流 HUD 125 ms/覆盖层 5 s/小地图 1 s·100 ms；UI ≤1 ms/帧。
- **后端可替换**：屏幕/面板/widget 输出纯数据 `UiFrame`；`UiBackend`（`present/hit_test/semantics/resize/wants_pointer`）由 `BevyUiBackend`（`bevy_ui 0.20.1` + `bevy_ui_widgets`，玩家 UI）实现；`EguiDevBackend` 仅 `debug_ui`（F3 调试，发布不链接 egui）；`NullUiBackend` 用于无头布局/命中/语义测试与 `--play`；禁止在 `screens/panels/widgets` 中出现 `bevy::ui` 类型，禁止硬编码页面/按钮清单；`ScreenRegistry/PanelRegistry/WidgetRegistry/ToolRegistry/LayerRegistry` RON 派生并启动校验（新增工具只改 `toolbar.ron`/`powers.ron`+图标）。
- **主题/i18n/无障碍/缩放**：`theme.ron` 9 令牌（`#efd196/#ffe9b4/#b28c5c/#6e5331/#2c7f6d/#6fc7aa/#0d2422/#efe0bd/#b9cbbe`）+九宫格/噪点；`lang/zh-CN.ron`、`lang/en.ron` 全量 key + 字形覆盖 CI；`LocaleKey` 稳定键、数字等宽千分位；`UiSemantics`（role/name/value）+ 焦点顺序/焦点环 + 对比度 4.5:1/3:1 + 减少动效 + 字号 100/125/150% + 六视口（1440×900/1024×768/760×1024/390×844/320×640/740×360）+ 桌面命中 32×32/触控 44×44 + `UiScale=clamp(min(w/1440,h/900),0.75,1.25)`；`keymap.ron` 可重绑、冲突校验、输入框/IME 暂停全局快捷键；`--play` 走同一 `InputBackend` 路由。
- **像素完美缩放与世界尺寸解耦**：世界相机缩放（`PixelCamera`；连续缩放/锚点保持/整数倍最近邻/像素完美阈值 3.0）只影响世界渲染，不决定模拟 LOD、不影响 UI 布局（D-02/C-03）；1024²/2048²/4096² 仅改变世界内容与数据规模，不改变 HUD 逻辑像素；小地图用 `bake_thumbnail`/`build_aggregates`（与 `overview_chain`/`SummaryPyramid` 同源，不入档/不入哈希）；比例尺 `px = 100/4 × px_per_cell`；UI 图标整数倍显示（16/24/32/48/64）；若做像素完美 UI 用 `scale_factor_override(1.0)`+整数 `UiScale` 并实测验证。
- **热重载/增量**：dev feature 可热重载 `assets/ui/*.ron`/`lang/*.ron`/cue 表（schema 校验失败回退内置默认并诊断，不 panic）；生产可关；代码层不承诺热重载；Mod 按 `wb_mod` 三档（T0 展示/本地化即时；T1 内容 overlay 事务替换+新开局生效；T2 影响模拟需重启世界，默认 `NewWorldOnly`），失败回滚；快照用 `FrameDelta` 增量，`prev_seq` 不匹配/epoch 变化→全量快照并重建可见实体；UI 列表按稳定 ID keyed diff。

---

## 6. 测试、门禁与合并前检查（G12）

- 每个跨层契约必须有：正/反/边界单测 + 1 个 mock 实现对拍 + 1 个真实实现集成；修改 `world_hash` 覆盖/确定性路径必须跑 L1 确定性门禁（同构建/同平台/同种子/同命令逐字节一致；1 vs 8 线程、batch 1/2/5、双实例、读档续跑）。
- 每轮提交前（实现子进程）：
  ```bash
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
  node workspace/scripts/check_layering.mjs --since <base>   # 合入后必跑
  RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
  ```
  以及对应 crate 的基准/截图/场景门禁（`wb_headless bench`、`wb_app --screenshot`）。
- 审校子进程（D38）必须逐项给出「通过/不通过/不适用」：①依赖方向与 feature；②跨层类型归属与同名冲突；③trait/契约/可替换/mock；④命令/只读边界（无回写、无镜头/墙钟/帧率入模拟）；⑤pub 面与文档；⑥数据驱动（0 行 Rust 新增内容）；⑦UI 边界（Screen/Panel 注册、UiState 不进档/哈希、只读 ViewModel、只发 Command）；⑧确定性/健壮性（无浮点/HashMap 序/墙钟/全局态/未登记 RNG、无库内 unwrap/expect 吞错）；⑨测试能区分错误实现；⑩文档/契约同步与 `[CONTRACT-CHANGE]`。
- 合并前：`main` 全绿 + 审校通过 + `ARCH` 检查项 0 P0 + `HOLLOW_EDGES.md`/`API_SURFACE.md` 更新；里程碑前必须跑 Deep 巡检（A–G 全类 + 替换演练 + 稳定性压力），**未关闭 P0/P1 不得进入下一里程碑**。

---

## 7. 当前迁移义务（首轮基线 P0/P1，按序执行）

1. **`arch-p0-hash-unify`**：`wb_core::blake3` 唯一；删 `wb_save::blake3`、`wb_data` 的 `blake3` crate 依赖、`wb_narrative` 对 `wb_save::blake3` 的调用；`wb_world::gen::hash` 切 BLAKE3（bump `GEN_VERSION`/重录金值）；`wb_api` 收 `HashCadence/FirstDivergence`，`wb_world::hash` 唯一实现，`wb_save` 只引用；重录 `wb_save` 金值/回放头。**先于合并 `feat/i1-wbhash`**。
2. **`arch-p0-types-unify`**：`wb_api::Layer` 六层 + `Cell` 方法；`wb_path` 改用 `wb_api::{Cell,Layer}`；`wb_world::terrain::Layer→FieldLayer`；`wb_sim::phase::Phase` 改用 `wb_core::Phase`；`wb_data::Q12` 单一化；`wb_headless::scenario_file::Command→ScenarioCommand`；`FirstDivergence` 统一；更新 R0 类型登记簿。
3. **`arch-p0-sim-kernel`**：`wb_sim::Simulation` 组合根实现 `wb_api::{ViewSource,PowerHandler,SaveSectionProvider,SnapshotSource,HookHost}`；`wb_api::sim::{SimDriver,SimControl}`；`wb_headless` 真实适配；`ToyDriver/DemoWorld/TestSim` 降 feature/examples。
4. **`arch-p0-ai-dsl`**：`wb_sim::ai` 删除平行 DSL 改 `wb_data::dsl`+`wb_api::Intent`；`freq.ron` 解析迁 `wb_data`；`Needs/LifeEventKind` 合一。
5. **`arch-p0-passgrid`**：R0 裁决后落地 `PassGrid` 归属与 `wb_world` 真实实现/适配器。
6. **`arch-p0-ui-skeleton`**：`wb_app::ui` 骨架（UiState/UiAction/UiFrame/UiBackend/ScreenRegistry/PanelRegistry/Theme/I18n/ViewModel）+ 最小 Boot/MainMenu 页 + `NullUiBackend` 测试；`wb_render::ui` 收窄；`wb_api::ui` 补字段；UI 只读/只发 `Command`。
7. P1 顺序：`ContentSource`→内容表迁 `wb_data`→`wb_headless` 真实 driver/哈希→`wb_save` 夹具 feature 化与 `SaveError` 结构化→`wb_render` 合并冲突/feature/`Renderer`→`wb_narrative` blake3→`wb_path` 墙钟隔离→文档/README/`pub` 面收窄/空壳边清单；各在飞分支按 `synthesis/qa/arch-layering-u38.md §1.6/§4.5` 合并前消歧。

**常见反模式（见到即打回）**：新增 crate 间反向/同层依赖；`use wb_x as _;` 空壳边；跨 crate 同名类型（`Layer/Settlement/LifeEvent/RelKind/HazardKind/HashCadence/PatchOp` 等）；在 `wb_sim` 硬编码内容表；在 `wb_api` 暴露 `&mut World`/内部容器；`pub use *` 通配；在 `wb_app::ui` 直接 `use wb_sim::*` 或改世界；在 `wb_render` 引入 bevy/wgpu 或读 `wb_world`；在库路径 `unwrap/expect`/`std::fs`/`Instant`；用 `serde(default)` 冒充迁移；为“能跑”另造私有世界构造器/第二套哈希。

---

## 8. 跨层契约速查与反例（评审时对照）

| 场景 | 必须走 | 禁止 | 反例（本仓库曾出现，禁止重犯） |
|---|---|---|---|
| 玩家点击神力/笔刷 | `Tool` 状态 → `PowerOp` → `PowerHandler::preview(&dyn WorldView, …)` → `CommandSink` 发 `CommandKind::Power` | 直接 `world.set_*` / 改 `WorldMap` / 在 UI 里算受影响格 | 早期草稿 UI 直接写世界；`wb_app` 不得直接改 `WorldMap`（D44 后允许依赖 `wb_world` 读只读数据，写仍只走 `Command`/`wb_api`） |
| 渲染读地形 | `wb_render::tiles/build_chunk_mesh(..., &dyn WorldView, ...)` | `wb_render` 依赖 `wb_world::WorldMap` 或 `ChunkHot` | `wb_render` 只能经 `wb_api::{WorldView,TerrainView}`；不得读镜头状态决定模拟 LOD |
| 渲染/UI 取增量 | `ViewSource::snapshot/frame_delta`（`FrameDelta`/`FxEvent`） | 逐帧全量读世界/每帧全量重建 HUD | UI 刷新 125 ms 节流；小地图 1 s/100 ms 节流；覆盖层 5 s 或脏块触发 |
| 音频 | `AudioDirector::on_event(play_cue)` → `AudioBackend`（`KiraBackend`/`NullBackend`） | 在模拟/UI 里直接调 kira；音频消费模拟 RNG | 音频不进 `world_hash`/存档/回放；`NullBackend` 可记录调用序列 |
| 存读档 | `SaveCodec::encode(&dyn SaveSectionProvider, meta)` → `SaveStore::write_atomic`；读档 `decode/verify/migrate` → 完整校验 | `wb_save` 直接 `std::fs`；`serde(default)` 掩盖缺字段；用 `TestEntity` 当生产段 | `wb_save` 只处理 bytes；文件 I/O 在 `wb_app`/`wb_headless` 的 `SaveStore`；未知段保留 |
| 内容加载 | 宿主 `ContentSource` → `wb_data::load_sources`（纯）→ `validate` → `content_hash/data_hash/rule_hash`；`wb_mod` overlay 五阶段 | `wb_data` 内 `std::fs`；`wb_sim` 硬编码商品/配方/规则表；新增内容改 Rust | 当前 `wb_data::load::load_dir` 的 fs 为过渡，需改 `ContentSource`；`wb_sim::econ`/`ai::RULES` 待迁 `wb_data` |
| 新系统/新阶段 | `wb_core::sys::SystemId`（R0 追加）+ `FreqSpec` + `Scheduler` 注册 + 单一 `Phase` | 在 `wb_sim` 另起 `Phase` 枚举或私改阶段序；依赖 HashMap 迭代序 | `wb_sim::phase::Phase` 与 `wb_core::sys::Phase` 重复为反例，合并为一份 |
| Mod/插件 | `HookHost`/`HookId`（H01–H19）注入；`wb_mod` 数据 overlay；不改世界、不持实体引用 | 新建 `wb_script`/脚本 VM 进热路径；Mod 直接被依赖进 `wb_sim` 编译期核心 | `wb_script` 保留名不创建；`wb_sim` 不得依赖 `wb_mod/wb_net/wb_narrative` |
| AI/LLM 叙事 | `NarratorProvider` 注入 + `Adjudicator` 纯裁决 + 录制键回放；默认关闭、`effects_enabled=false` | LLM 直接写世界/裁决生死/进 `world_hash`；`wb_narrative` 依赖 `wb_sim` 内部 | `wb_narrative` 不得依赖 `wb_sim`；哈希用 `wb_core::blake3`，不得用 `wb_save::blake3` |
| UI 页面/面板 | `Screen`/`Panel` 实现 + 注册表（RON）+ `UiFrame` 纯数据 + `UiBackend` | 在 `screens/` 中 `use bevy::ui::*` 或硬编码按钮/图标清单；`UiState` 写入存档/哈希 | `wb_render::ui` 只保留布局度量；`toolbar.ron`/`powers.ron` 派生工具与图标 |
| 错误/输入校验 | 各 crate 错误枚举 + `From` 映射 + `ContentDiagnostic`/`RefuseReason`/`LoadError` | `unwrap()/expect()`/`let _ =` 吞错；`SaveError(&'static str)` 丢上下文 | 库可恢复路径零 `unwrap`；读档损坏不覆盖原档、不 panic、指出段名/偏移 |
| 性能/确定性 | 逻辑 `Tick`、固定工作量配额、`stream(seed,sys,entity,tick,salt)`、`OrderKey` 全序、定点/Q12 | `f32/f64` 入裁决/哈希；`HashMap` 迭代序；墙钟决定步进/预算；相机决定模拟 LOD | `wb_path::queue` 的 `Instant::now()` 仅遥测，需 Clock 注入/feature 隔离；内核禁 `rand` |

## 9. 替换演练与验收（每里程碑至少一次）

1. **UI 后端替换演练**：保持 `screens/panels/widgets` 与 `UiState/UiAction/ViewModel` 不变，新增一个 `NullUiBackend`（或 `EguiDevBackend`，仅 debug）实现 `UiBackend`；验证：同一 `UiFrame` 录制回放 → 布局矩形、命中测试、语义树一致；截图/JSON 指标对比；证明玩家 UI 逻辑不依赖 `bevy_ui` 具体类型。
2. **音频后端替换演练**：`NullBackend` 记录 `start/stop/set_volume/fade` 调用序列，与 `KiraBackend` 对同一 `AudioDirector` 脚本序列的调用一致；音频状态不进哈希/存档/回放。
3. **内容扩展演练**：新增 1 条规则 + 1 个普通物种 + 1 个配方：只改 RON/本地化/夹具（0 行 Rust，≤4 文件），`wb_data validate/lint/smoke` 通过、`data_hash` 变化可追踪、`wb_headless scenario` 跑通。
4. **存档/代码替换演练**：用 `SaveSectionProvider` 的 mock 实现与真实 `Simulation` 实现跑同一 `SaveCodec`；`save_load_hash_equiv` 通过；`SaveStore` 用 `MemorySaveStore` 与 `FsSaveStore` 跑同一 UI 保存流程。
5. **无头/图形一致性**：同一 `seed + commands`，`wb_headless`（真实 `Simulation`）与 `wb_app`（`SimBridge`）在 2000 tick 后 `StateHash` 一致；UI/渲染开关不改变结果（开关图层/缩放/截图均不改变 `world_hash`）。

> **执行提示**：任何实现子进程在开工前先读本规范 §1/§2/§5 与 `CONTRACTS-R0.md` §3；提交前跑 §6 命令并在回执中说明「依赖/类型/trait/pub/UI 边界」影响；审校子进程按 §6 十项逐条给出结论；P0 未清不得合并到 `main`，未关闭 P0/P1 不得进入下一里程碑。
