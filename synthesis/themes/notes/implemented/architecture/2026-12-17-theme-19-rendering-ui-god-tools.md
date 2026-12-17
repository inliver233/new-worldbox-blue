# Agent Note: 专题 19 推荐技术路线：模拟零依赖 + Bevy 0.20.1 内置 2D + 自研像素相机/分块瓦片/单 pass 光照 + 命令化神力与调试面

Status: implemented

## Problem

《新世界盒》已锁定“Rust 无引擎模拟内核 + Bevy 视图层、1024² 瓦片、10 tick/s、像素完美缩放、瓦片层/精灵动画/2D 光照与着色器”的方向（`synthesis/blueprint/SHARED_CONTEXT.md:14-19`）。但项目群在表现层存在多条互斥路线：模拟是否可内嵌渲染/引擎节点（`05-stella-dei` 内嵌 GL 无法无头 vs `06-rim-rs`/`23-thrive`/`02-gaia-maker`/`01-ashfolk`/`20-powder-toy` 的引擎无关核心 + 只读投影，预扫描 G13）；表现层传状态增量还是传语义（`01-ashfolk` typed-array 增量帧 vs `19-citybound`/`15-ss14-docs` 语义下行 + 客户端程序化几何）；Bevy 锁 0.18.1 还是 0.20.1；渲染用内置 `Sprite` 还是自研实例批次；主 UI 用 `bevy_ui`、`bevy_egui` 还是自绘即时模式；2D 光照与粒子自研还是依赖 `bevy_light_2d`/`bevy_hanabi`；上帝神力是 WorldBox 式函数指针委托还是可序列化命令对象（`32-worldbox-mcp` vs `02-gaia-maker`/`research-weather-disaster-powers.md` §4）。这些选择决定 crate 边界、帧契约、渲染预算、字体/图标管线与调试工具形态，后期返工代价高，必须一次定清并留下重访信号。

## Decision

**采用“模拟内核零引擎依赖 + 只读快照/增量帧投影；视图用 Bevy 0.20.1 内置 2D，自研像素相机、分块瓦片与单 pass 光照；玩家 HUD 用 `bevy_ui`、调试用 egui；神力与调试面命令化、数据驱动、可预览可回滚”的首选路线。** 具体决策：

1. **模块边界与硬规则**：`wb_api`（纯类型契约：ID/`FrameDelta`/`PowerOp`/`Receipt`/`FxEvent`/事件，不依赖 Bevy 或模拟实现）；`wb_sim`（网格/实体/气候/文明/神力 resolve+apply，实现 `wb_api` 契约）零引擎依赖、可无头、可单测；`wb_render`（Bevy 视图：相机/瓦片/精灵/光照/覆盖层，只依赖 `wb_api` + Bevy，不依赖 `wb_sim`）、`wb_ui`（`bevy_ui` 玩家 HUD）、`wb_tools`（DevConsole/检查器/时间控制/回放/截图）、`wb_data`（RON 原型与校验）、`wb_headless`（无头与基准）。依赖方向与专题 04 的 `wb_api` 契约层建议一致（`wb_render`/`wb_save` 不得依赖 `wb_sim`）。CI 对 `wb_sim` 做依赖白名单（禁 `bevy*`/`wgpu`/`glow`），对 `wb_render` 禁 `wb_sim`。依据：`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`06-rim-rs:crates/rimworld_app/src/view.rs:141-152`、`23-thrive:src/engine/common_systems/SpatialAttachSystem.cs:43-70`、`01-ashfolk:src/game/world-mirror.ts:114-125`、`20-powder-toy:src/simulation/Simulation.h:86-116`。
2. **帧契约单一数据源**：`FrameDelta{tick, revision, terrain_patches, agents, structures, fx_events, overlays_dirty}` 由一份字段表生成序列化、typed-array 布局与 `transfer` 清单；所有写入口递增 `revision`；渲染侧只读 `WorldMirror`。表现层以**状态增量为主、语义下行为辅**：地形/个体/粒子走 typed-array 增量帧（`01-ashfolk` 模式，`12-mindustry` 的 `_TARGET_/_LAST_` 插值），建筑/道路/聚落外观走 `StructureEvent` 语义 + 客户端共享规则树程序化几何（`19-citybound`/`14-space-station-14`/`15-ss14-docs` Appearance 模式），规则版本进 `data_hash`。禁止三处手工同步（`reports/01-ashfolk/REPORT.md:531-534`）。
3. **三时钟与渲染节流**：世界钟只驱动逻辑刻；显示钟 `time += min(sim_rate, 4.0) * dt_real` 驱动循环动画/光照相位；墙钟驱动相机平滑与即时特效。倍速=每帧多跑 tick 而非改 dt；渲染默认 30 Hz（可调 15/60），与 tick 解耦。依据：`02-gaia-maker:src/draw.rs:109-118`、`01-ashfolk:src/game/world-mirror.ts:195-205`、`23-thrive:src/general/base_stage/WorldSimulation.cs:183-200`、`art-baseline-research.md:62`。
4. **像素完美与相机**：自研 `wb_render::pixel_camera`（移植 `bevy_pixel_camera` `pixel_zoom.rs` 约 150 行，改为 `projection.scale = 1.0/zoom`），加相机/实体像素吸附、DPI 覆盖选项与可选 480×270 低分辨率 RT 模式；`ImagePlugin::default_nearest()`；图集 2 px gutter、无 mipmap、`ClampToEdge`；UI 层用逻辑像素 + `UiScale = clamp(min(w/1440,h/900),0.75,1.25)`。依据：`ext-research-rendering-animation.md:90-127`（§2.1–2.5）、RD-06/RD-21。
5. **瓦片/精灵/排序**：L0 地面/水面用自研分块 mesh（32×32 或 64×64 chunk、33×33 顶点、共享角点 + 顶点色 + 水面子索引）；过渡用 3×3 角块 5 型或 4-bit 角掩码 16 变体（不做 1300 帧两两配对）；精灵先用 Bevy 内置 `Sprite`（0.20 可加 `SpriteMaterial`），20k 实测不达标再上 48 B 自研实例批次；排序键 `(layer,y_q,sub,id)`，内置路径映射到层带 ≤100 的 z（名次×1e-3）。依据：`02-gaia-maker:src/draw.rs:532-544`、`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58`、`13-widelands:src/graphic/render_queue.h:129-160`、`ext-research-rendering-animation.md:134-146,171-187`、`art-baseline-research.md:15,20`。
6. **LOD 与覆盖层**：渲染 LOD 三档（4/16 px/格 + 滞回 3.2/12.8；截图基线取 3.5/14/48；主进程 M-13 已裁：阈值/截图基线/可见实体以蓝图 10 章 §4.3/§9.3 为唯一来源，D-10-07 旧「2000 实例切自研」作废、内置 `Sprite` 保留 ≤约 2k–5k、20k 走自研 48 B 实例批、可见实体上限 ≤5,000；19/15 章改为引用 10 章），切换即换表示（despawn 个体 + spawn 聚合块/合并网格），实体池只映射当前档位；**渲染 LOD 随缩放/镜头，模拟 LOD 由持久模拟状态分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定**（R0 `C-02/HASH-01` 规则⑥、`C-04/RENDER-05/06`）；`06` 的相机 `UpdateRate` 标为反例、不照搬。覆盖层为“每格取样函数 → 64/256 色 LUT → revision/5 s 节流烘焙”，静态层仅脏时重烘。依据：`01-ashfolk:src/rendering/terrain/patch-grid.ts:79-90`、`25-fantasy-map-generator:src/renderers/viewport/viewport-renderer.ts:58-80`、`10-project-porcupine:Assets/Scripts/UI/Overlay/OverlayMap.cs:464-490`、`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18`；反例：`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`。
7. **2D 光照与粒子**：自研单一 `lighting` pass（albedo+normal+shadow+sun+点光+季节+昼夜，`Rgba16Float` 输出再 tonemap；桌面 SSBO/WebGL2 UBO；low 斜切阴影、high 可选 SDF；不做逐墙遮挡并写入验收口径），借用 `bevy_light_2d` 的衰减公式 `intensity·(1−s²)²/(1+falloff·s²)` 与 SDF 结构；粒子与截图/回放相关的用无状态着色器粒子（`f(display_time, 视图哈希)`），`bevy_hanabi` 仅装饰。依据：`ext-research-rendering-animation.md:195-209,224-228,248-258`（RD-15/16/18）、`05-stella-dei:src/shaders/terrain.fs:118-135`、`20-powder-toy:src/graphics/Renderer.cpp:24-48`。
8. **UI/字体/图标**：玩家 HUD/工具栏/观察器/聚落面板用 `bevy_ui`（`Node{border_radius}`、`ImageNode`、`Button`、`TextReader`、`.observe(|ev: On<Pointer<Click>>,..|)`；0.20 可用 `Val::Em/Rem`），`bevy_egui`+`bevy_inspector_egui` 仅 debug 构建；中文像素字体 Fusion Pixel（OFL，12/24 px，`FontSmoothing::None`）+ 长文本 Noto Sans/Serif SC（13/16 px）；字体句柄 ≤2、字号档位 ≤2；图标 32×32 由 `toolbar.ron`/`species.ron`/`biomes.ron` 并集派生，Aseprite/像素工具直出，CI 四道门。所有指针事件先过 UI 命中测试，UI 消费后地图工具不得触发。依据：`ext-research-rendering-animation.md:340-411`（RD-10–14）、`art-baseline-research.md:9-22`、`ext-research-art-tools-assets.md:10-24`、`02-gaia-maker` 的 `OccupiedScreenSpace` 经验（`reports/02-gaia-maker/REPORT.md:777-793`）、`05-stella-dei` 的鼠标穿透反例。
9. **神力命令管线**：模拟侧 `PowerOp{power, center, radius, target, strength, aim, params}` 经 `CommandQueue`；`resolve(&World,&op,tick) -> Result<Resolution, RefuseReason>` 纯函数供预览与执行共用；`apply` 唯一写入口；`Receipt::{Applied, Refused, Duplicate, Undone}`；`powers.ron` 定义 `handler/radius/strength/cooldown_ticks/charges/faith_cost/max_active_per_kind/require/preview/undoable/icon`；冷却/限额按 tick；`Aim::Drag` 每 tick 采样；`History` 快照根只对成功玩家命令压入。外部 MCP/桥的 WorldBox 五委托只作适配层翻译为 `PowerOp`。依据：`synthesis/blueprint/research-weather-disaster-powers.md:774-1011`、`02-gaia-maker:src/screen.rs:33-45`、`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-75`、`20-powder-toy` `SimTool` 函数表、`19-citybound:cb_planning/src/lib.rs:489-568`。
10. **调试/回放/测试**：内建 F3 叠加（帧时/实体/tick/相机/LOD/内存/图集/实例数）、数据视图与单点读数、时间控制（暂停/单步/1–100×）、类型化 DevConsole、实体/格子/政体检查器、事件日志/编年史界面、`--play` 脚本化 UI 回放、截图回归（固定种子/dt/相机/zoom/显示钟/光照相位/画质档/关粒子，3 次逐像素一致、MAE≤2/255、变化像素≤0.5%）与 `--headless bench`（B1–B12 子集）。依据：`15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50`、`06-rim-rs` `--play`（`reports/06-rim-rs/REPORT.md:588`）、`05-stella-dei:src/states/play.zig:986-1000`、`ext-research-rendering-animation.md:481-501,538-542`、`26-worldengine` 逐像素回归、`25-fantasy-map-generator` benchmark。
11. **渲染预算**：逻辑刻单步 ≤4 ms；渲染整帧 P95 ≤8.8 ms；瓦片重建 ≤2 ms/帧（单块 ≤0.25 ms、≤8 块）；20k 实体提取+排序+写 z ≤1.5 ms；光照 ≤1.5 ms；UI ≤1.0 ms、字体图集 ≤4 张；过绘分档 low/medium ≤2.5×、high（仅桌面独显）≤10×；纹理按 M-03/M-08-7 三档 low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体；high 实配 88 MiB；high 主图集 `atlas_entities` 4096²，其余 ≤2048²）；实例上传 1.6 MB/帧（内置）/0.96 MB/帧（自研 48 B）。依据：`ext-research-rendering-animation.md:171-187,481-501`、RD-17/RD-23；实测 EV-P17…P24（rt640 20k 串行 P95 0.933 ms；Bevy 内置 20k 未达 B4；【原型实测·开发机】[原型未迁移]）。

**适用边界**：适用于 512²–2048² 瓦片、10–30 种元素、26 生境、单机/单权威主机的 Rust+Bevy 桌面游戏，以及有确定性与截图回归要求的开发流程；不适用于“百万级 GPU 粒子/软体”或“无 Bevy 的纯 Web/TS 原型”（后者用 PixiJS/Phaser 验证美术与交互，不作最终视图层）。若砍掉法线/昼夜/季节需求，可把自研光照降级为直接依赖 `bevy_light_2d` 0.9/0.11；若 20k 内置 `Sprite` 实测不达标，再启用自研 48 B 实例批次（接口不变）。

## Alternatives considered

**备选 1：纯 wgpu + winit 自研渲染器（Veloren `voxygen` 路线），不依赖 Bevy。**
最强论据：完全掌控像素相机、实例布局（可压到 48 B/实例）、排序键与光照 pass，不受 Bevy 每版破坏性 API 影响；`16-veloren` 用 Rust + wgpu + winit 自研 `voxygen` 证明可行（`reports/16-veloren/SUMMARY.md:4`），`ext-research-rendering-animation.md:163-169` 也给出 wgpu 31 直接依赖与 48 B 实例批次的最小设计。否定理由：UI、文本、拾取、输入、无障碍、字体图集全部自写，工程量是 Bevy 路线的数倍；蓝图已锁定 Bevy 视图层，且 `02-gaia-maker`/`06-rim-rs` 两个同类项目在 Bevy 0.15/0.19 上已验证 2D 地图、UI、存档与测试链路；`bevy_ecs`/`bevy_ui`/`bevy_text` 在 0.20 已有 `SpriteMaterial`、parley 文本栈与 `Val::Em/Rem`。故只在原型 B4/B5 证明内置路径不达标时，于 `wb_render` 内写 400–600 行实例批次并与 Bevy 共存，而非另起窗口。

**备选 2：模拟内嵌渲染/引擎节点，或每瓦片/每实体一个持久节点（`05-stella-dei`、`10-project-porcupine`、`08-dwarfcorp` 路线）。**
最强论据：实现最短——`05-stella-dei` 在 `Planet.generate`/`simulate` 内直接调用 GL，几何与模拟同构、无需投影层；`10-project-porcupine` 每瓦片一个 GameObject + 订阅 `OnTileChanged` 的事件驱动 `SpriteController`，新增表现只需加一个 Controller；`08-dwarfcorp` 的 `SelectionBuffer` 与切片平面让 3D 体素世界直接读出 DF 式 2D 切片（`reports/08-dwarfcorp/REPORT.md:406-428`）。否定理由：① 无法无头/单测/服务器运行（`05` 自述受限，`reports/05-stella-dei/REPORT.md:533`）；② 10 万格/2 万实体时节点与 GameObject 的创建/销毁/提取成本不可控（`10` 被预扫描列为避坑 #24）；③ `23-thrive` 明确否决“Godot 场景树承载玩法状态”，`06-rim-rs` 用引擎无关 `Sim` + Bevy 前端证明可测试与回放；④ `08` 后台线程建 GPU 资源仅靠 `PrimitiveMutex` 是反例。故只把“事件驱动 SpriteController/切片缓存/SelectionBuffer”思想改写为视图侧系统，不采用其耦合结构。

**备选 3：`bevy_egui` 作主 UI（`02-gaia-maker` 路线）或自绘即时模式 UI（`06-rim-rs` 路线）。**
最强论据：`02-gaia-maker` 用 `bevy_egui` 0.33 在 17.5k 行内交付 17 个面板（工具栏、统计曲线、小地图、帮助、存档、调试），`OccupiedScreenSpace` 解决遮挡与相机偏移，开发效率极高；`06-rim-rs` 自绘 `UiFrame/UiInput/UiHits/UiPool/Painter` 完全掌控像素对齐与命中，且用 `--play` 脚本驱动整条 UI 链路。否定理由：egui 是即时模式独立文本栈，中文字体需另注册、IME 有限，定制“珐琅玻璃+黄铜+羊皮纸”HUD 比 `bevy_ui` 费劲；自绘则要自写文本输入、无障碍、滚动、导航，成本高。裁决为“玩家 HUD 用 `bevy_ui`（主题资源+图标图集+8 px 栅格）；egui 仅 debug 构建；不引入 `bevy_lunex`/`bevy_flair` 作主框架”。`02` 的 egui 经验迁移到调试面板与遮挡判定（`bevy_ui` 用 `ComputedNode`/命中测试）；`06` 的“UI 先消费指针”作为硬规则。

**备选 4：表现层以“语义下行 + 客户端程序化生成”为主（`19-citybound`/`15-ss14-docs` 路线），或纯状态帧（`01-ashfolk` 路线）。**
最强论据：语义下行把带宽压在“Lot+Style+住户 ID”等少量键上，客户端用共享规则树现场生成整栋建筑网格，YAML 热重载后全端即时重生成（`19-citybound` `cb_browser_ui/src/land_use_browser/mod.rs:76`、`architecture/language.rs:13-78`）；`14/15-space-station-14` 服务端只发 `Appearance` 键值、客户端 `VisualizerSystem` 重建精灵，天然支持截图/回放与 LOD（`AppearanceComponent.cs:20-43`）。纯状态帧（`01` 的 Worker 增量帧 + `WorldMirror`）则实现直接、确定性好，但建筑/植被等程序化对象若逐字段同步会膨胀。否定理由：个体位置/动画/粒子无法用语义重建（必须传状态）；纯语义下行在单机 Rust+Bevy 进程内没有带宽收益，反而多一层规则树缓存与热重载复杂度。裁决为混合：地形/个体/粒子走状态增量；建筑/道路/聚落外观走语义事件 + 纯函数程序化几何，规则版本进 `data_hash`。若未来多人/大世界，语义比例可扩大而无需改帧契约。

**备选 5：直接依赖 `bevy_light_2d` 做 2D 光照、`bevy_hanabi` 做粒子。**
最强论据：`bevy_light_2d` 0.9/0.11（MIT，319 star）提供完整 SDF 全屏 pass + light map（`Rgba16Float`）+ 合成，点光衰减 `intensity·(1−s²)²/(1+falloff·s²)`，raymarch 48 步，开箱即用；`bevy_hanabi`（1,464 star）支持爆发/拖尾/HDR/2D 相机；两者都能省下数百行着色器与管线代码。否定理由：`bevy_light_2d` 不支持法线贴图、昼夜色表、季节色调，且 `MAX_POINT_LIGHTS=82`/`MAX_OCCLUDERS=128` 受 WebGL2 4 KB UBO 限制；`bevy_hanabi` 状态累积在 GPU、wasm 仅 WebGPU、自述重度开发中，截图回归只能关粒子。裁决：光照自研单一 pass，借用其衰减与 SDF 结构；粒子基准用无状态着色器，`bevy_hanabi` 仅装饰；`bevy_2d_screen_space_lightmaps` 许可非标准不采用。若砍掉法线/昼夜/季节，再把 `bevy_light_2d` 作为直接依赖（降低自研成本）。

**备选 6：上帝神力用 WorldBox 式函数指针委托 + 全局 `current_brush`（`32-worldbox-mcp`/`20-powder-toy` 路线）。**
最强论据：`32-worldbox-mcp` 证明 `GodPower` 的 5 个可驱动委托 + `Config.current_brush="circ_N"` + `PowerDelegateSelector` 纯函数矩阵可稳定驱动 339 个神力，`pulses`+`x2/y2` 把“按住/拖动”合成成 API；`20-powder-toy` 的 `SimTool{perform, performDrawLine, performDrag}` 函数表新增一种神力只需加一个源文件，投入产出比高（`reports/20-powder-toy/SUMMARY.md:42`）。否定理由：委托不可序列化、不可预览、无强度/冷却/撤销；WorldBox 持续神力靠输入层每帧重触发，高倍速下次数与模拟步脱钩（`research-weather` §4.3）；`01-ashfolk` 用墙钟 `seconds` 导致暂停时拖笔刷仍塑形（`reports/01-ashfolk/REPORT.md:331`）；Follower 端只发意图由 King 执行（`34-worldbox-multiplayer` `MirrorManager.cs:313-353`）也要求意图可序列化。裁决：模拟侧 `PowerOp` 命令 + `powers.ron` + `resolve/apply`；外部 MCP/桥把五委托翻译为 `PowerOp`，`pulses` 仅作 `Aim::Drag` 的兼容糖。

## Consequences

**收益**
- 模拟可无头、可单测、可回放、可换视图；`wb_sim` 依赖白名单把“内嵌渲染”风险挡在 CI 之外（C01/C17）。
- 帧契约单一数据源消除 `01-ashfolk` 式“三处手工同步漏一处即 detached buffer”的实锤坑；revision 让渲染缓存、覆盖层与截图可判定过期。
- 三时钟 + 渲染节流把高倍率（≥10×）与低配机从“改 dt/爆帧”中解耦；`DisplayClock` 让循环动画与截图回归确定。
- 像素相机/分块瓦片/对象池/单 pass 光照/无状态粒子均落在 `wb_render` 内，可独立基准（B1–B12）；20k 精灵先走内置 `Sprite`，按实测阈值决定是否自研 48 B 批次，避免过早优化。
- 神力命令化一次满足预览、撤销、回放、去重、多端同步（`PowerOp` + `History` + 回执）；调试面内建后，外部 MCP/Mod/测试共用同一命令面与能力发现，不再重演 `31/33/34` 的反射/Harmony 补丁。
- 中文 UI 与图标由注册表派生，字体/许可合规（Fusion Pixel OFL、Aseprite 管线、CREDITS/许可台账进 CI）在 P0 就位。

**代价与已知上限**
- 自研像素相机、分块 mesh、光照 pass、无状态粒子、`FrameDelta` 代码生成共约 30–50 人日；比“直接上 egui + 内置 Tilemap + hanabi”多 2–3 周，但换来确定性、截图回归与可无头。
- 渲染预算上限受单线程主线程与中端独显 1080p 约束：20k×16×24 px 在原生 1080p 下约 3.7× 1080p，与“过绘 ≤2.5×”冲突（RD-23）；必须联动“可见实体上限 / 过绘上限 / LOD 切换”，或走 480×270 RT 模式。若原型 B4 不达标，需启用自研批次或更早 LOD。
- Bevy 0.20.1 的 WESL、`Core2d` 调度（0.19 起）与 parley 文本栈意味着 0.18 资料/样例需重写；`bevy_aseprite_ultra` 等生态 crate 需按 0.20 版本核对；若团队已按 0.18 动工，则精确锁 `=0.18.1` 并接受生态旧两个 minor。
- 2D 法线贴图光照在项目群无先例（`05-stella-dei` 是 3D PBR；WorldBox 未发现法线通道），观感与性能为 `[综合推断]`，需原型 B7 验证；“点光穿墙”是明示取舍，不接受“夜间点光被墙遮挡”的验收。
- 自研光照/粒子/字体图集的性能与内存尚未实测：20k 精灵帧时间、128 点光、Fusion Pixel 12/24 图集张数、Noto OTF 7.95/11.23 MiB 计入安装包，均是待 `prototype/render-demo` B1–B12 与 B9 校准的 `[推断]`。
- 语义下行 + 程序化建筑规则树在 Rust+Bevy 的调试/热重载体验未验证（证据来自 `19-citybound` 的 Rust/WASM/React）；首版可仅对建筑/道路启用，规则树先 RON 静态加载，热重载放 dev feature。
- 截图回归受 GPU/驱动/DPI 影响，MAE≤2/255 需在目标硬件矩阵上建基线；不同驱动可能需分档阈值。
- `PowerOp` 撤销与持续灾害（火山/龙卷风/洪水/瘟疫）的 `History` 快照大小、`world_hash` 字段清单（`Hazards`/`WeatherState`/`PowerState.last_used`）需在专题 12 落地时复核；只撤销玩家命令、不撤销自然演化是硬边界。

**触发重访的信号**
- 原型 B4：20k 可见精灵（内置 `Sprite`，1080p）整帧 P95 > 11 ms 或 1% low < 50 FPS，且 B5（自研 48 B 批次）达标 → 在 `wb_render` 启用自研实例批次并保留内置路径作低配/远景；若两者都不达标 → 收紧 LOD/可见实体上限并重测。
- 原型 B7：64/128 点光 + 半分辨率阴影 > 2.5 ms → 降点光上限/阴影步数，或砍掉法线/季节，改用 `bevy_light_2d` 直接依赖。
- 原型 B9：字体图集 > 8 张或中文文本帧时 > 1 ms → 砍字号档位（只留 12/24 或 13/16）、合并字体句柄，或评估位图字体 `bevy_image_font`。
- 原型 B10/B11：三次截图不一致或吸附开时瓦片边缘方差 > 0 → 查 `Time`/粒子/未固定 uniform/DPI；若 GPU 驱动差异不可控，改为“同机基线 + 容差分档”。
- 团队已按 Bevy 0.18 写代码且 0.20 的 `SpriteMaterial`/WESL 迁移成本高于收益 → 锁定 `=0.18.1`，在 `Cargo.toml`/`Cargo.lock` 钉死并写升级 ADR。
- 多人/大世界立项：语义下行比例扩大、引入 PVS/兴趣管理（专题 14）与快照切换（`SnapshotMark`+缓冲重放+epoch）；若只做单机，维持状态增量为主。
- 需要“落沙像素/GPU 流体”作为卖点 → 另立独立模式/独立 crate（专题 03 的稀疏元素覆盖层之外的 WebGPU 视觉层），不与主世界存档混用；GPU 只做视觉，权威仍在 CPU。
- 中文像素字体缺字率影响可读性（如生僻地名/物种名）→ 正文/长文本切 Noto Sans SC，像素字体仅用于标题/UI 小字，或换 Ark Pixel/Cubic 11 并补字表。
- 外部工具/MCP 需求出现 → 复用 `wb_tools` 的命令面与能力发现，主线程有界队列（每帧 32 动作/32 job、排队 deadline 与执行超时分离、阻塞 I/O 离帧）；禁止反射宿主预制体或字符串方法名。
