# 专题 19：渲染表现层、模拟解耦、UI/调试/上帝工具

> 专题定位：为《新世界盒》的视图层与工具链定路线——在“Rust 无引擎模拟内核 + Bevy 视图层、1024² 瓦片、10 tick/s、像素完美缩放、2D 光照/昼夜/天气、中文 UI、上帝神力与调试/回放”的锁定方向下，裁决模拟-表现分离、渲染管线、UI 框架、神力与调试面的模块边界与预算。 | 核心相关项目：02-gaia-maker、06-rim-rs、16-veloren、12-mindustry、01-ashfolk、23-thrive、24-alien、32-worldbox-mcp、20-powder-toy、21-sandspiel、25-fantasy-map-generator、05-stella-dei、19-citybound、13-widelands、03-worlds、04-songs-of-foss、07-keeperrl、08-dwarfcorp、10/11-porcupine、14/15-space-station-14、17-project-alice、18-cataclysm-dda、22-sands-of-rust、26-worldengine、30-worldbox-llm、31-neomodloader、33-zhulu-rebuild、34-worldbox-multiplayer、35-dfhack、36-df-structures、37-procgen-links、w01–w06；并引用 `synthesis/blueprint/ext-research-rendering-animation.md`、`art-baseline-research.md`、`ext-research-art-tools-assets.md`、`research-weather-disaster-powers.md`（§4 GodPower） | 置信度：高（回查 26 份 REPORT.md + 6 份 DEEP_DIVE，50 余条源码锚点在 `repos/` 逐条回读；Bevy/字体/工具链版本与基准来自 2026-12-17 扩展调研，20k 精灵帧时间仍为 `[推断]` 待原型实测）

## 一句话结论

内核零引擎依赖、只读投影；Bevy 0.20.1 + 自研像素相机/分块瓦片/光照；HUD 用 bevy_ui、调试用 egui；神力命令化、可预览回滚。

## 执行摘要（≤600 字）

项目群高度收敛：`06`/`23`/`02`/`01`/`20` 证明模拟内核须无引擎依赖、可无头，视图只读快照/增量帧/镜像；`01` 的 Worker 增量帧、`19` 的语义下行、`12` 的 `_TARGET_/_LAST_` 插值是三种契约。渲染最佳实践：脏标记+可见范围+分块缓存（`02`/`12`/`03`/`18`）、整数缩放像素相机与显示时钟、统一图集+排序键+对象池、覆盖层 LUT 烘焙（`04`/`05`/`11`）、中文像素字体与注册表派生图标。上帝工具正解是命令对象+纯函数 `resolve` 预览+单点 `apply`+回执/拒绝原因（`02`/`32`）；调试面内建类型化控制台、F3 数据视图与脚本化回放（`15`/`05`/`06`）。最大分歧：传状态还是传语义（G13）、Bevy 0.18.1 vs 0.20.1、内置 `Sprite` vs 自研批次、`bevy_ui` vs egui、光照/粒子自研 vs 借 crate。裁决：状态增量为主、语义下行为辅；新项目锁 0.20.1；内置 `Sprite` 由原型 B4/B5 判阈值；HUD 用 `bevy_ui`、调试用 egui；光照与确定性粒子自研。首要行动：立 `FrameContract` 与像素相机/分块瓦片/对象池三件套，再做 `PowerOp` 管线与 F3 面板。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 02-gaia-maker | 脏标记 + 可见瓦片重建、3×3 角块拼贴、6 叠加层 64 级、egui 17 面板、`CursorMode`/`CursorAction` | 强 | `02-gaia-maker:src/draw.rs:109-118`、`src/draw.rs:532-544`、`src/screen.rs:33-45`、`src/screen.rs:243-252` | Bevy 只做壳；`UpdateDraw` 7/15/30 Hz 节流；4 档缩放 1.5/1.0/0.75/0.5；半像素对齐防糊 |
| 06-rim-rs | 引擎无关 `Sim` + Bevy 前端、`visual_position` 插值、相机 LOD（**反例：违背 C-03/D-02，自研不照搬**）、自绘即时 UI、`--play` 回放 | 强 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`、`crates/rimworld_app/src/view.rs:141-152`、`crates/rimworld_app/src/graphics.rs:941-980` | **反例**：视野内 1–5 tick / 视野外 15 tick 逻辑 LOD 由相机驱动（模拟 LOD 须由持久分区 `Loaded/Settled/Periphery/Background` 决定）；渲染只读不写 |
| 16-veloren | 服务器权威 + 距离分频同步、`InterpBuffer` 插值、`RegionMap` | 中 | `16-veloren:server/src/sys/entity_sync.rs:276-297` | 距离 24/64/120/200/300/500 分 1/2/3/6/8/16/32 帧并 `(tick+id)` 错峰 |
| 12-mindustry | 30×30 分块渲染缓存、`Tile` 双事件、Layer 排序、快照字段插值、`SpriteCache` | 强 | `12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58`、`core/src/mindustry/world/Tile.java:240-260` | `chunksize=30`、`ChunkMesh[][][] cache` + dirty；`alpha=min(dt/spacing,2)`；服务端 ≤800 B 快照 |
| 01-ashfolk | Worker 增量帧 + `WorldMirror`、`PatchGrid` 地形/水面 LOD、实例化植被/角色、帧节流/动态分辨率、HUD 125 ms | 强 | `01-ashfolk:src/rendering/terrain/patch-grid.ts:79-90`、`src/game/world-mirror.ts:114-125`、`src/game/world-mirror.ts:195-205` | 渲染永不读 `Simulation`；外推 ≤0.1 s；地形/水面共用 `patchLevels`；三档画质 |
| 23-thrive | 纯模拟 ECS + 表现投影、`SpatialAttachSystem` 标记-清扫、`ProcessFrameLogic` 帧级白名单、输入属性分发、`DebugOverlays` | 强 | `23-thrive:src/general/base_stage/WorldSimulation.cs:183-200`、`src/engine/common_systems/SpatialAttachSystem.cs:43-70` | 节点只是投影；`[RunsOnFrame]` 只允许颜色/着色器系统；HUD 事件/脏标志驱动 |
| 24-alien | 只读几何缓冲提取、`ObjectVertexData` 位域、CUDA–Vulkan 外部内存零拷贝、ImGui 工具面、预览沙箱 | 强 | `24-alien:source/Engine/Interface/GeometryBuffers.h:26-50`、`source/Rendering/Impl/VulkanContext.cpp:36-40` | 视锥裁剪 + 两遍提取；状态位打包进顶点；光追 16 帧累积；ImGui 244 文件/42k 行 |
| 32-worldbox-mcp | 29 工具/28 命令、`GodPower` 五委托 + `PowerDelegateSelector`、笔刷 `circ_1..50`、脉冲/拖动、主线程有界调度 | 强 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-75`、`Commands/Action/InvokePowerCommand.cs:157-180`、`Threading/MainThreadDispatcher.cs:42-70` | 工具面固定、内容由注册表发现；每帧 32 动作/32 job；25 s 软预算；`current_brush` 隐式半径 |
| 20-powder-toy | 像素网格 + 粗格场、软件光栅渲染顺序、显示模式共享场、`RenderableSimulation` 只读切片、`SimTool` 函数表 | 强 | `20-powder-toy:src/SimulationConfig.h:10-41`、`src/graphics/Renderer.cpp:24-48` | 渲染是无状态纯函数；空气/热/涡量显示与玩法共用同一粗格场；渲染线程拷贝活前缀 |
| 21-sandspiel | 4 B `Cell` 即纹理/存档、`sand.glsl` 颜色唯一来源、渲染器离屏生成调色板、PBO 异步回读 | 强 | `21-sandspiel:crate/src/lib.rs:28-36`、`js/render.js:74-85` | 300×300 全屏三角形；改着色器即全站换肤；PNG 即存档 |
| 25-fantasy-map-generator | 38 图层注册表、`ViewportLayers` 12 类视口物化、隐藏即清空 DOM、性能三档、标签避让 | 强 | `25-fantasy-map-generator:src/renderers/layers.ts:141-148`、`src/renderers/layers.ts:264-280`、`src/renderers/viewport/viewport-renderer.ts:58-80` | 图层顺序即 z 序；缩放只写一个 transform；`keepContent` 例外清单 |
| 05-stella-dei | 6 pass 渲染（HDR/Bloom/大气散射/NanoVG）、5 数据视图、F3 单点 17 项物理量、F5 切视图 | 强 | `05-stella-dei:src/states/play.zig:986-1000`、`src/shaders/terrain.fs:118-135` | 数据视图是体验与调试双赢；`displayMode` 在片元换色；模拟内嵌 GL 导致无法无头（反例） |
| 19-citybound | 语义下行 + 客户端程序化几何、`KnownState` 增量、React 状态写 mesh、每帧全量拉车（反例） | 中 | `19-citybound:cb_browser_ui/src/lib.rs:66-90` | 服务端只发 `Lot+BuildingStyle+住户 ID`；YAML 热重载全端重生成；无空间过滤广播 |
| 13-widelands | `RenderQueue` 逻辑 union + `key:u64` 排序、不透明/透明分队列、minimap 位掩码、动画按真实时间 | 中 | `13-widelands:src/graphic/render_queue.h:129-160` | 队列设计缓存友好；50 ms 逻辑线程 + 30 FPS 主循环；UI 订阅 Notifications 非每帧重读 |
| 03-worlds | 4 层 `RawImage`、40+ 叠加层枚举、脏格 + 可观察类型过滤、`InfoPanel` 读世界 | 中 | `03-worlds:Assets/Scripts/WorldEngine/Manager.cs:1139-1191` | 4×4 像素/格；只重写受影响格的 16 像素；事件消息 10 s 淡出且不入档（反例） |
| 04-songs-of-foss | 44 地图模式注册表、CPU 颜色缓存 + GPU 图集采样、F9/F12 热重载、lovebird 控制台 | 中 | `04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18`、`sote/game/game.lua:2332-2694` | 新增模式只写颜色函数；粒度 `TILE/PROVINCE/MIXED`、更新 `STATIC/DYNAMIC` |
| 07-keeperrl | `ScriptedUI` 文本布局 + 代码回调、`ViewIndex` 视图快照、F10–F12 调试/作弊入口、按纹理批渲染 | 中 | `07-keeperrl:scripted_ui.h:27-70`、`reports/07-keeperrl/REPORT.md:404-417` | UI 数据脚本化；10 ms 渲染节流；调试输入走 `UserInputId` |
| 08-dwarfcorp | 8 步固定渲染管线、`SelectionBuffer`、切片平面、分层精灵、草边缘 fringe、后台建 GPU 资源（反例） | 中 | `reports/08-dwarfcorp/REPORT.md:406-428`、`reports/08-dwarfcorp/REPORT.md:688-700` | 同一体素世界多视图；`PrimitiveMutex` 不是线程安全方案 |
| 10/11-porcupine | `OverlayMap` Lua 每格函数 + 调色板 5 s 烘焙、`DevConsole` 反射命令、`PerformanceHUD`、参数条件动画 | 中 | `10-project-porcupine:Assets/Scripts/UI/Overlay/OverlayMap.cs:464-490`、`11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300` | 新增数据层零 C# 改动；每瓦片 GameObject 是反例 |
| 14/15-space-station-14 | `Appearance` 键值 + `VisualizerSystem`、XAML/Control 树/Sheetlet/OKLAB 色板、Toolshed/VV/csi/YAML Linter | 中 | `15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50`、`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Components/Appearance/AppearanceComponent.cs:20-43` | 服务端只发外观键，客户端重建精灵；调试工具链文化最完整 |
| 17-project-alice | 函数指针表驱动 UI 场景、命令总线、无头仿真 | 弱 | `17-project-alice:src/headless_run.hpp:62-116` | UI 场景表一眼看全；渲染/GUI 细节未精读 |
| 18-cataclysm-dda | 多代版本号缓存（光照/视野/可见性）、光源方块缓冲 | 中 | `18-cataclysm-dda:src/level_cache.h:135-150` | `sight/geometry/field/lightmap_revision` 分离；射线 9 万→7 千 |
| 22-sands-of-rust | 枚举单一真源、`(idx+0.5)/n` 编码=调色板 texel、画笔 uniform、模拟/显示分辨率解耦 | 中 | `22-sands-of-rust:src/cell.rs:29-48` | 类型/颜色/UI 同源；CPU 参考实现与 GPU 已漂移（反例） |
| 26-worldengine | 纯像素古地图绘制、blessed 逐像素回归 | 弱 | `26-worldengine:worldengine/drawing_functions.py:60-76` | 无美术资源也能出图；渲染测试可逐像素锁定 |
| 30-worldbox-llm | 两级数值态 + 三级降级解析、差分卡片动画、`raw+warnings` 双通道 | 弱 | `30-worldbox-llm:server.js:228-250` | 任何脏输出都可渲染为显式不变量；告警可见 |
| 31-neomodloader | UI 扩展点（Tab/按钮）、硬编码预制体名、`[Hotfixable]` IL 热重载 | 中 | `reports/31-neomodloader/REPORT.md:470-520` | 自研应提供稳定 UI 注册 API，而非反射宿主预制体 |
| 33-zhulu-rebuild | 可解释 ViewModel（`MainReason/DetailedFormula`）、年度事件总线 + 4 ms/8 国分帧、中文命名 | 中 | `33-zhulu-rebuild:Scripts/Presentation/ViewModels/KingdomStateVm.cs:16-17,106-107` | 解释文本来自数值管线；长系统必须可分片幂等 |
| 34-worldbox-multiplayer | 单权威镜像、100 ms/500 ms/1 s 分档差分、30 s 对账、Follower 视觉子集 | 中 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2248-2250,2414-2436` | 周期整世界快照被作者置 0；表现层只跑视觉子集 |
| 35-dfhack | vmethod `overlay` 注入 + Lua 控件、`focus` 路径按帧缓存、渲染线程禁锁 | 中 | `35-dfhack:plugins/overlay.cpp:70-90` | 不新开视屏的 UI 注入；声明式 `overlay.json` |
| 36-df-structures | XML 结构 IDL 同时生成反射/调试/工具元数据 | 弱 | `reports/36-df-structures/REPORT.md:26-60` | 一份 IDL 服务运行时与调试；只作方法论旁证 |
| 37-procgen-links | 球面先图后渲染、跨面朝向、LLM 角色回放 | 弱 | `reports/37-procgen-links/SUMMARY.md:48-49` | 球面显示是第二阶段；跨面坐标必须带朝向 |
| w01/w02/w05/w06 | Gleba 三选一导入 UI；Stella Dei itch 6 工具 + F5 五视图；SS14 文档 Appearance/Visualizer；NML 交互栏三级 UI | 弱/中 | `reports/w02-stella-dei-itch/SUMMARY.md:14`、`reports/w06-modloader-wiki/SUMMARY.md:15` | 最小神力工具集 + 场可视化；交互栏 `CreateTab→SetLayout→AddPowerButton→UpdateLayout` |
| 蓝图调研 | Bevy 版本/生态矩阵、像素相机、Sprite 管线、2D 光照、字体、Aseprite、WorldBox 实测与神力接口 | 强 | `synthesis/blueprint/ext-research-rendering-animation.md:10-23,118-127,193-260,367-411`；`art-baseline-research.md:9-22,30-90`；`ext-research-art-tools-assets.md:10-24`；`research-weather-disaster-powers.md:774-1035` | 0.18.1/0.20.1 二选一；`bevy_pixel_camera` 停更；Fusion Pixel 首选；PowerOp 命令化 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。术语按统一表：模拟-表现分离（T135）、帧契约（T136）、渲染节流（T137）、自动拼接（T138）、神力（T139）、覆盖层（T140）、调试面板（T141）、表现生成（T142）。

**C1（模拟内核零引擎依赖、可无头；表现层只读投影）** 结论：模拟 crate 不得依赖 Bevy/Godot/Unity 节点或 OpenGL 调用，所有状态变更经命令进入，视图只读快照/增量帧。
- 机制：`06-rim-rs` 的 `rimworld_sim` 不依赖 Bevy（`Cargo.toml:9-14`），前端只经 `Sim::apply(Command)`/`tick()`/`save()`/`load()` 交互，渲染只读 `visual_position()`（`06-rim-rs:crates/rimworld_app/src/view.rs:141-152`）；`23-thrive` 的 `WorldSimulation` 用固定 1/60 逻辑步，`ProcessFrameLogic` 只允许颜色/着色器系统，Godot 节点由 `SpatialAttachSystem` 按组件数据标记-清扫式创建/回收（`23-thrive:src/engine/common_systems/SpatialAttachSystem.cs:43-70`）；`02-gaia-maker` 的 `Planet` 是唯一模拟 Resource，渲染系统只读它；`01-ashfolk` 渲染永不读 `Simulation`，只读 `WorldMirror` 与 `frame`（`01-ashfolk:src/game/world-mirror.ts:114-125`）；`20-powder-toy` 用只读 `RenderableSimulation` 切片喂渲染线程（`20-powder-toy:src/simulation/Simulation.h:86-116`）。
- 反例：`05-stella-dei` 在 `Planet.generate`/`simulate` 内直接调 GL，导致无法无头/离线演化（`reports/05-stella-dei/REPORT.md:533`）；`23-thrive` 明确否决“Godot 场景树当玩法模拟”；`10-project-porcupine` 每瓦片一个 GameObject。
- 为什么：可无头测试、可回放、可换渲染器、可服务器运行；也是 `06`/`23` 能做脚本化 UI 回放与自动测试的前提。
- 代价：需要一套序列化/投影层与双份坐标转换；视图侧不能“顺手改世界”，所有编辑要绕命令（多写校验与回执）。
- 适用条件：所有规模；只要目标是确定性/回放/联机/可测试，即硬规则。

**C2（帧契约单一数据源：字段表 + transfer 清单 + revision）** 结论：主线程与模拟线程（或服务端与客户端）只交换固定字段的增量帧；字段表、脏位、缓冲布局由一份声明生成，禁止三处手改。
- 机制：`01-ashfolk` 帧是可 `transfer` 的 typed array 包，`frame.ts`/`frame-builder.ts`/`frameBuffers` 三处手工同步，作者自述“漏一处即 detached buffer”（`reports/01-ashfolk/REPORT.md:531-534`、`docs/plan.md:67-68`）；`12-mindustry` 用 `@SyncField` 生成 `_TARGET_/_LAST_` 与 `interpolate()`，`alpha=min(dt/spacing,2)`（`12-mindustry:core/src/mindustry/core/NetClient.java:523-655`、`EntityIO.java:131-231`）；`19-citybound` 用 `KnownState` 版本向量求最小增量；`24-alien` 用 `Desc/TO/Runtime` 三层与稳定 u64 ID 把外部契约与 GPU 布局隔离（`reports/24-alien/REPORT.md:582`）。
- 为什么：增量帧把带宽/拷贝与“变化量”绑定；单一数据源消除漂移；revision 让渲染缓存、覆盖层与截图可判定“是否过期”。
- 代价：需要维护 `revision` 语义（哪些写入口递增）与增量序列化；跨线程 `transfer` 后旧缓冲失效需重建视图。
- 适用条件：模拟与渲染跨线程/跨进程，或世界 > 10 万格/实体 > 1 万时；单进程小世界可先整包快照，接口不变。

**C3（三时钟：世界钟/显示钟/墙钟；渲染节流与逻辑刻解耦）** 结论：规则只读世界钟；循环动画/光照相位用显示钟（受倍率限速）；即时特效/相机平滑用墙钟；渲染帧率独立于 tick 率。
- 机制：`02-gaia-maker` 用 `UpdateDraw` 在 7/15/30 Hz 节流重绘，模拟与渲染帧率相互独立（`02-gaia-maker:src/draw.rs:109-118`、`src/manage_planet.rs:235-243`）；`01-ashfolk` 用 `FramePacer`（失焦 30/空闲 60/交互满帧）+ `WorldMirror.gameSecondsSinceTick` 外推 `frame.secondsSinceTick + clamp(real,0,0.1)*speed`（`01-ashfolk:src/game/world-mirror.ts:195-205`）；`23-thrive` 固定 1/60 逻辑步、`accumulatedLogicTime` 累加并设 0.2 s 截断；`13-widelands` 注释明确“动画按真实时间、不受暂停影响”（`reports/13-widelands/REPORT.md:530`）；蓝图规定 `light_phase += min(sim_rate,4.0)*dt/DAY_TICKS`（`art-baseline-research.md:62`）。
- 反例：`02-gaia-maker` 在 `FixedUpdate` 里用 `Time<Real>` 自门控导致步长不固定（`02-gaia-maker:src/manage_planet.rs:79,160-245`）；`08-dwarfcorp` 用 `ElapsedGameTime.Milliseconds`（只取余数）。
- 为什么：倍速=每帧多跑 tick 而非改 dt；显示钟限速避免高倍率下步态/水纹爆帧；墙钟平滑只影响观感。
- 代价：三套时钟要显式建模并在暂停/读档/截图回归时固定；显示钟不能写回模拟。
- 适用条件：全部；高倍率（≥10×）与截图回归时必须区分。

**C4（脏标记 + 可见范围 + 分块缓存 + 对象池）** 结论：只重建脏的、可见的、分块内的内容；渲染实体按 LOD 池化，避免每格/每实体持久节点。
- 机制：`02-gaia-maker` 在 `UpdateDraw` 置位后仅遍历 `InScreenTileRange`（相机居中时按缩放与窗口算 `from..to`），每类精灵 `Local<Vec<Entity>>` 先 despawn 再重建（`reports/02-gaia-maker/REPORT.md:723-730`）；`12-mindustry` 30×30 分块 `ChunkMesh[][][] cache` + `dirty` 表，地形/建筑变更走单一 `Tile` 写入口 + `TilePreChange/TileChange` 双事件（`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58`、`core/src/mindustry/world/Tile.java:240-260`）；`03-worlds` 只重写受影响格对应的 16 像素并按“可观察更新类型”过滤叠加层（`reports/03-worlds/REPORT.md:613-630`）；`07-keeperrl` 用 `DirtyTable` O(1) 复位；`18-cataclysm-dda` 用 `sight/geometry/field/lightmap_revision` 多代版本号（`18-cataclysm-dda:src/level_cache.h:135-150`）；`08-dwarfcorp` 按 y 层切片缓存 `SliceCache[16]` 并只失效相邻边界。
- 反例：`10-project-porcupine`/`11-porcupine-fork` 每瓦片一个 GameObject（`TileSpriteController.cs:42-61`）。
- 为什么：渲染成本与变化量/视口面积成正比而非地图面积；分块把 CPU 网格重建与上传摊入帧预算。
- 代价：脏传播与版本号容易漏标（读旧值）；分块边界要处理邻接（autotile/光照/水面）；对象池需要稳定 ID 映射。
- 适用条件：地图 ≥ 256² 或同屏实体 ≥ 1 千时必用；小原型可先全量重建可见区（`02` 8192 格证明可行）。

**C5（LOD：换表示而非改可见性；阈值带滞回；文字/名牌也要 LOD）** 结论：远景用缩略图/聚合块，中景紧凑精灵，近景全细节；切换即 despawn/spawn 不同表示；渲染 LOD 随缩放/镜头；**模拟 LOD 由持久模拟状态分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定**（R0 `C-02/HASH-01` 硬规则⑥、`C-04/RENDER-05/06`）。
- 机制：`06-rim-rs` 由相机 `root_size` 生成 `UpdateRate::{Closest..Furthest}`，视野内 1–5 tick、视野外 15 tick（`06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42`）——**反例（违背 C-03/D-02，自研不照搬）**；`01-ashfolk` `PatchGrid` 每档细节一份 `InstancedBufferGeometry`，只有层级变化才重填实例；地形与水面共用 `patchLevels`；植被远档合并变体且只保留 `SPARSE_SHARE=1/3`；角色按 `[70,120,420]×FIGURE_SCALE` 分档（`reports/01-ashfolk/REPORT.md:460-465`）；`25-fantasy-map-generator` `ViewportLayers` 只物化视口内对象、隐藏图层默认清空 DOM，只有 `keepContent` 例外（`25-fantasy-map-generator:src/renderers/layers.ts:141-148,264-280`）；`16-veloren` 距离 24→500 分 1/2/3/6/8/16/32 帧（`16-veloren:server/src/sys/entity_sync.rs:276-297`）；`art-baseline` 记录 WorldBox 缩小时限制同屏家族/城市名牌数量（文字 LOD）。
- 为什么：远景不画个体可把实体数从 10 万降到数千；换表示才能让 `AggCell` 保证“drawn == roster.len()”（蓝图 10 §4）；共用层级避免水陆错位。
- 代价：三档资产/代码三套路径；滞回边界附近会抖动；聚合块要可展开、人数和守恒。
- 适用条件：1024² 默认图必用；阈值统一为唯一一张表（建议运行时 4.0/3.2、16.0/12.8，截图基线取 3.5/14/48 避开滞回边界，见 `art-baseline-research.md:20`；**主进程 M-13 已裁（2026-12-18）**：以蓝图 10 章 §4.3/§9.3 为渲染 LOD/截图基线/可见实体与阈值唯一来源（远<4、中 4–16、近 ≥16 px/格，滞回 4.0/3.2、16.0/12.8，截图基线 3.5/14/48，显式 `set_lod_tier`）；19/15 章改为引用 10 章、不另立阈值）。

**C6（像素完美：整数缩放 + 像素吸附 + nearest + 图集 gutter；两种实现路线）** 结论：世界层用整数倍缩放（`scale=1/zoom` 或低分辨率 RT 整数放大），相机/实体渲染位置吸附到屏幕像素；UI 层不强行像素完美。
- 机制：`ext-research-rendering-animation.md` §2.1–2.5 给出 Bevy 0.18.1 事实：`ScalingMode::WindowSize` + `projection.scale=1.0/k`；官方 `pixel_grid_snap.rs` 双相机方案（内相机 160×90 RT，外相机 `1/floor(min(w/160,h/90))` 放大，UI 走外相机）；`bevy_pixel_camera` 停更于 0.13，应移植其 `pixel_zoom.rs` 约 150 行；`ImagePlugin::default_nearest()`（Bevy 默认 `default_linear()`）；`FontSmoothing::None` 自动 nearest；奇数尺寸精灵锚点要落在整数像素；实体吸附 `round(interp_pos×px_per_cell×zoom)/(px_per_cell×zoom)`（只影响画面不回写模拟）。
- 同类证据：`02-gaia-maker` 在 `scale=1.0` 时对奇偶窗口做半像素对齐防糊（`reports/02-gaia-maker/REPORT.md:772`）；`22-sands-of-rust` 把模拟格与屏幕像素分辨率解耦（`www/index.js:11-14`）。
- 为什么：nearest + 非整数缩放会渗色/抖动；吸附使静态截图逐像素可复现。
- 代价：低速运动有阶梯感；离屏 RT 方案难混高分辨率文字/粒子，需双相机 + RenderLayers。
- 适用条件：像素风世界层必用；UI 用逻辑像素 + `UiScale = clamp(min(w/1440,h/900),0.75,1.25)`（ext-research §6.6），不要 UI 也像素完美。

**C7（合批与排序：统一图集、显式排序键、不透明/透明分队列）** 结论：实体尽量共用一张图集；半透明按 `(层, 脚点 y, 稳定 ID)` 排序；层间用固定层带，批次断点只发生在图集/混合切换。
- 机制：`13-widelands` `RenderQueue::Item{program_id,z_value,key:u64,blend_mode,逻辑 union}`，`enqueue` 递增 `next_z_`，`draw` 先不透明（front-to-back、可合并 draw call）再透明（严格 z 序 back-to-front）（`13-widelands:src/graphic/render_queue.h:129-160`）；Bevy 内置 sprite 每帧清空重建实例缓冲（`SpriteInstance` 80 B，3×vec4+color+uv），按 `Transform.translation.z` 排序（0.18 用 `radsort` 稳定基数排序），相邻同图集合并 `draw_indexed(0..6,0,batch_range)`（`ext-research-rendering-animation.md:134-142`）；`12-mindustry` 用 `Layer` 顺序保证遮挡；`01-ashfolk` 地形与水面共用顶点/层级缓冲。
- 代价：内置 `Sprite` 只能按 f32 z 排序，整数 `SortKey` 需映射到受限 z 带（f32 在 z≈5000 处 ULP≈5e-4，层带应 ≤100 单位，`ext-research` RD-04）；自研 48 B 实例批次省 40% 带宽但多 400–600 行。
- 适用条件：同屏 > 2 千精灵或需要严格 y 排序时；先内置 `Sprite` 实测（原型 B4/B5）再决定自研。

**C8（瓦片层：自研分块网格 + 角块 autotile + 顶点色过渡；别按两两生境配对做过渡帧）** 结论：L0 地面/水面用自研 chunk mesh（共享角点 + 顶点色 + 水面子索引），过渡用 3×3 角块 5 型或 4-bit 角掩码 16 变体，不用 47 格 blob，也不做 26×25/2×4=1300 帧两两配对。
- 机制：`02-gaia-maker` `corner_idx` 按自身与四角邻格的同层连通性映射 5 种角型（`02-gaia-maker:src/draw.rs:532-544`），群系按 `z` 叠层；`08-dwarfcorp` 用草边缘 fringe + 四边翻转 AO；`art-baseline-research.md:15` 估算 26 生境×16 角块=416 帧 vs 两两配对 1300 帧；`ext-research-rendering-animation.md:238-240` 给出 Godot Terrain Set 三模式、Wang/47 格、4-bit 角掩码；Bevy 0.17+ `TilemapChunk` 每格 `{tileset_index,color,visible}`，纹理数组 + 数据纹理，整块一次 draw，但无共享角点顶点色与水面子索引，适合 L1 装饰/叠加层或 A/B 对照。
- 为什么：416 帧资产可行；顶点色双线性 + 4 过渡帧比 47 格省资产；共享角点消棋盘格。
- 代价：自研 mesh 要处理脏块重建预算（蓝图 2 ms/帧、单块 ≤0.25 ms）；纹理数组需 `ImageArrayLayout`；0.18 的 `TileData` 无朝向/镜像（0.20 才有）。
- 适用条件：26 生境、1024² 默认；原型中把自研 chunk mesh 与内置 `TilemapChunk` 做一次 A/B。

**C9（2D 光照/昼夜/季节/天气叠加：单一 lighting pass，HDR 目标，先不做逐墙遮挡）** 结论：自研单一 `lighting` 着色器（法线 + 点光 + 昼夜 + 季节），输出 `Rgba16Float` 再 tonemap；点光用 storage buffer（WebGL2 回退 UBO）；阴影 low 档用斜切四边形、high 档可选 SDF raymarch；不做逐墙遮挡是明示取舍。
- 机制：`ext-research-rendering-animation.md:195-209` 拆解 `bevy_light_2d`：三段全屏 pass（SDF、light map、合成），衰减 `intensity·(1−s²)²/(1+falloff·s²)`，`MAX_POINT_LIGHTS=82`、`MAX_OCCLUDERS=128`、raymarch 48 步（受 WebGL2 4 KB UBO 限制）；缺口是无法线、无昼夜色表、无季节色调；`05-stella-dei` 的 `terrain.fs` 用 `displayMode` 在片元切普通/温度等视图并叠选中高亮（`05-stella-dei:src/shaders/terrain.fs:118-135`）；`04-songs-of-foss` CPU 写 `tile.real_r/g/b` 颜色缓存、GPU 做图集采样/平滑/噪声混合（`reports/04-songs-of-foss/REPORT.md:637`）；`20-powder-toy` 火焰累积图用预计算高斯核 `fire_alpha` 做 3×3 扩散 + 衰减（`reports/20-powder-toy/REPORT.md:767`）；`art-baseline-research.md:61-63` 记录四时段表与“表按观感手调、与 `height/tan(elev)` 公式不一致”的自洽问题。
- 为什么：昼夜/季节是纯视图状态，不该进模拟哈希；HDR 给 Bloom/自发光余量；借用成熟衰减公式降低自研风险。
- 代价：自研 pass 要处理 sRGB/线性、点光打包、RenderGraph→Core2d（0.19+）或 `.wgsl`→`.wesl`（0.20）的版本差；SDF 遮挡与“点光穿墙”互斥。
- 适用条件：需要昼夜/天气观感时；若砍掉法线/昼夜需求，可直接依赖 `bevy_light_2d` 0.9/0.11。

**C10（粒子与视觉确定性：与截图/回放相关的粒子用无状态着色器；GPU 计算粒子只作装饰）** 结论：雨/雪/烟/火/浪花等需参与截图回归的粒子写成 `pos=f(显示时间, 视图哈希)` 的无状态着色器粒子；状态累积在 GPU 的 compute 粒子（hanabi）只用于非基准装饰。
- 机制：`ext-research-rendering-animation.md:224-228`（RD-18）：`bevy_hanabi` 0.18/0.20 自述重度开发中、wasm 仅 WebGPU、不支持碰撞；`23-thrive` 的洋流视觉粒子 `FluidCurrentDisplay : GpuParticles3D` 只跟随相机、不读模拟状态（`reports/23-thrive/REPORT.md:555`）；`20-powder-toy` 渲染是只读纯函数、火焰累积图是唯一例外（`reports/20-powder-toy/REPORT.md:770`）；`01-ashfolk` 粒子/云/天气全在 GPU TSL 节点，随画质档 28–64 云。
- 为什么：截图回归需关闭或固定粒子；无状态粒子在暂停/倍率/任意帧重放都一致。
- 代价：无状态粒子不能表达“碰撞后反弹/二次发射”；复杂烟尘需分帧或接受不确定性。
- 适用条件：所有基准截图/回放；纯装饰的烟花/尘埃可用 hanabi。

**C11（动画：显示时钟 + 距离驱动步态 + 模拟事件驱动关键帧；事件帧不反推动作）** 结论：循环动画（idle/水纹/火苗/风摆）由 `DisplayClock` 推导；步态相位=累计位移÷步幅；事实动作（收割/敲击/命中/交接）由快照 `fx_events` 触发并设起始帧为关键帧；高倍率按实测倍率切 `AnimLod::{Full,KeyframesOnly,BoundaryOnly}`。
- 机制：`ext-research-rendering-animation.md:264-270,305-323` 给出 `DisplayClock`、Gait 公式 `phase=((dist_m/stride_m×6) as u32 %6)`、`AnimMap` RON 建议与“事件帧由模拟事件驱动”；`02-gaia-maker` 用 500 ms 定时器只改 `Sprite.texture_atlas.index` 不重建实体（`reports/02-gaia-maker/REPORT.md:729`）；`01-ashfolk` 角色动画是程序化关键帧 + 骨架蒙皮，不依赖 glTF；`art-baseline-research.md:50-57` 实测 WorldBox 建筑 GIF 只动风车/旗帜/烟局部像素，外部指南 idle 4–8 fps、walk 8–12 fps、12 fps 可整除 60/120/144；`11-porcupine-fork` 用参数条件表切动画与帧索引（`Visuals.cs:62-87`）。
- 代价：动画相位必须是“快照 + 显示钟”的纯函数，不能用 `frame_count += 1` 累加；逐帧不等长攻击动作需要 per-frame duration。
- 适用条件：全部像素动画；巨兽用切片 + 程序化相位差，不引入 Spine（生态新且许可风险）。

**C12（覆盖层/数据视图：颜色函数 + 调色板 LUT + 节流烘焙；图层注册表）** 结论：每个覆盖层是“每格取样函数 → 0..63/0..255 索引 → 调色板纹理”的纯函数；按需/定时烘焙到纹理，不每帧逐格重算；注册表决定 z 序与图标。
- 机制：`11-porcupine-fork` `OverlayMap` 每 5 秒把 Lua 取样函数 `valueAt(x,y,z)` 烘成 100×100 纹理，新增数据层零 C# 改动（`10-project-porcupine:Assets/Scripts/UI/Overlay/OverlayMap.cs:464-490`、`11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300`）；`02-gaia-maker` 6 种标量场 + 3 组 64 级半透明材质，激活时地图切“单色变体”保可读性（`02-gaia-maker:src/overlay.rs:38-50`、`reports/02-gaia-maker/REPORT.md:774`）；`04-songs-of-foss` 44 个地图模式带 `granularity`（TILE/PROVINCE/MIXED）与 `updates_type`（STATIC/DYNAMIC），新增模式只写颜色函数（`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18`）；`05-stella-dei` 5 种数据视图 + F3 单点读数；`20-powder-toy` 空气/热/涡量显示是同一渲染器的正交开关，不另维护副本（`20-powder-toy:src/graphics/Renderer.cpp:1051-1133`）；`03-worlds` 叠加层按“可观察更新类型”位过滤；`25-fantasy-map-generator` 图层可见性与顺序随存档保存（`layers.ts:198-221`）。
- 反例：`03-worlds` 事件只有 10 s toast 不入档，缺编年史界面（`reports/03-worlds/REPORT.md:679`）；`19-citybound` 每帧全量拉车状态（`reports/19-citybound/REPORT.md:559`）。
- 代价：LUT 方案受 64 色上限约束；动态层（人口/政体）要定刷新节流；每格一次脚本调用在大世界不可行（`11` 的 100×100 是限界）。
- 适用条件：玩家数据视图与调试视图共用一套；`DataView` 与 `Overlay` 分开命名（T137/T140）。

**C13（UI 框架与中文文本：玩家 HUD 用 `bevy_ui`，调试用 egui；像素字体 12/24 + Noto 正文；图标由注册表派生）** 结论：玩家可见 HUD/工具栏/观察器/聚落面板用 `bevy_ui`（taffy 布局 + 主题资源），`bevy_egui` 仅 debug 构建；中文像素字体首选 Fusion Pixel（OFL，12/24 px，`FontSmoothing::None`），长文本用 Noto Sans/Serif SC；字号档位 ≤2，字体句柄 ≤2；图标 32×32 由 `toolbar.ron`/`species.ron`/`biomes.ron` 并集派生。
- 机制：`ext-research-rendering-animation.md:340-411`：Bevy 0.18.1 实际 API 是 `Node{border_radius}`、`ImageNode`、`Button`、`TextReader`、`.observe(|ev: On<Pointer<Click>>,..|)`（蓝图 11 旧样例不可编译）；0.20 文本栈换 parley+swash、新增 `Val::Em/Rem`、`EditableText` 在 0.19；每个（字体, 字号）组合各建一张字体图集；`FontLoader` 只认 ttf/otf；Fusion Pixel OFL 8/10/12 px、Ark Pixel 备选、Zpix 商用 USD 1000 不采用；Noto 单字重 OTF 实测 7.95/11.23 MiB。`02-gaia-maker` 用 `bevy_egui` 17 个面板（工具栏/统计曲线/小地图/帮助/存档/调试），字体从 `.otf.gz` 注入，`OccupiedScreenSpace` 记录 egui 占用矩形供地图输入遮挡判定与相机偏移（`reports/02-gaia-maker/REPORT.md:777-793`）；`06-rim-rs` 自绘即时模式 `UiFrame/UiInput/UiHits/UiPool/Painter`，`UiInput` 记录鼠标是否被 UI 命中避免穿透（`reports/06-rim-rs/REPORT.md:586-587`）；`15-ss14-docs` XAML/Control 树 + Sheetlet 样式片 + OKLAB `ColorPalette`；`07-keeperrl` `ScriptedUI` 文本布局 + 回调；`33-zhulu-rebuild` ViewModel 卡片带 `MainReason/DetailedFormula`（`KingdomStateVm.cs:16-17,106-107`）。
- 反例：`05-stella-dei` 即时 UI 按钮不消费事件，点面板仍触发工具（`reports/05-stella-dei/REPORT.md:534`）；`31-neomodloader` 硬编码宿主 UI 预制体名，版本一变即坏（`TabManager.cs:23-48`、`PowerButtonCreator.cs:282-296`）。
- 代价：`bevy_ui` 定制“珐琅玻璃/黄铜/羊皮纸”样式比 egui 费工；egui 做玩家主 UI 要自己处理字体、遮挡、IME；`bevy_ui` 0.18 无内置文本输入（需三方或自写）；中文字体图集内存需实测（原型 B9）。
- 适用条件：桌面单机首发；若未来 Web 端，低配档减少字号/图标页数。

**C14（上帝工具/神力：命令对象 + 数据化定义 + 纯函数预览 + 单点写入 + 回执/拒绝原因）** 结论：每个神力是一个 `PowerOp{power, center, radius, target, strength, aim, params}` 命令，经 `CommandQueue` 进入模拟；`resolve(&World,&op,tick) -> Result<Resolution, RefuseReason>` 为纯函数供预览与执行共用；`apply` 是唯一写入口；回执区分 `Applied/Refused/Duplicate/Undone`；冷却/限额/信仰成本/撤销全部以 tick 计。
- 机制：`synthesis/blueprint/research-weather-disaster-powers.md:774-1011` 已给出完整 `PowerOp`/`Receipt`/`RefuseReason`/`powers.ron` 草案与“预览=执行同源”；`02-gaia-maker` `CursorMode`（10 态）只写工具状态、`CursorAction` 先校验功率余量/材料/基因点再改世界并调不推进周期的 `Planet::update`（`02-gaia-maker:src/screen.rs:33-45`、`src/action.rs:32-200`、`src/planet/mod.rs:154-167`）；`32-worldbox-mcp` `GodPower` 有 5 个可驱动委托，`PowerDelegateSelector` 纯函数矩阵按“半径有无/委托优先级”选路径（`PowerDelegateSelector.cs:45-75`），笔刷半径经 `Config.current_brush="circ_N"` 注入、成对恢复；脉冲/拖动 = 每帧一次委托 + 线性插值 + 25 s 软预算 + 四类停止；`01-ashfolk` 29 种神力经 `PowerServices` 统一注入、参数由 zod schema 自动生成 UI；`20-powder-toy` `SimTool` 函数指针表 + Lua 复用同一笔刷迭代器；`05-stella-dei` 7 个改场工具；`19-citybound` `Gesture→Plan→diff` 纯函数推导 + 动作组（`cb_planning/src/lib.rs:489-568`）；`34-worldbox-multiplayer` Follower 只发 `GodPower` 意图由 King 执行（`MirrorManager.cs:313-353`）。
- 反例：WorldBox `GodPower` 无强度参数、持续效果靠输入层每帧重触发（高倍速脱钩，`research-weather` §4.3）；`01-ashfolk` `raise/lower` 用墙钟 `seconds`，暂停时拖笔刷仍塑形（`reports/01-ashfolk/REPORT.md:331`）；`05` 工具无命令记录/无预览/无撤销。
- 代价：每个神力要写 `resolve`/`apply` 两段与 `require` 数据；撤销需 `History` 快照根（蓝图 12 §9：只撤销玩家命令，不撤销自然演化）；`Aim::Drag` 需按 tick 采样而非按帧。
- 适用条件：单机/联机/回放统一；若只做“本机单人脚本”，可保留委托作为外部桥（MCP 兼容），但不进模拟语义。

**C15（调试/可观测/回放：内建一等公民，而非反射补丁）** 结论：自研至少内建 F3 调试叠加、数据视图/覆盖层、时间控制（暂停/单步/倍速）、DevConsole 类型化命令、实体检查器、事件日志/编年史、脚本化 UI 回放（`--play`）与截图回归；外部 AI/MCP 接口复用同一命令面与能力发现。
- 机制：`15-ss14-docs` Toolshed 类型化管道 shell（`help/explain` 由方法签名生成，命令强制声明权限并由集成测试检查）、`vv`、`csi/scsi`、`devwindow`、YAML Linter（`15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50`）；`06-rim-rs` `--play FILE` 支持 `key/hover/click/rclick/drag/sdrag/focus/select/uiclick/uirclick/uihold/tick/frames/shot/log/quit`，`AutoTest` 注入合成点击与截图（`reports/06-rim-rs/REPORT.md:588`）；`05-stella-dei` F3 单点 17 项物理量 + F5 切视图（`src/states/play.zig:986-1000`）；`11-porcupine-fork` `DevConsole` 反射 `[Command]/[Parser]` + `PerformanceHUD` 原型分组；`04-songs-of-foss` `--dev` 启 lovebird `127.0.0.1:8000` 执行 Lua、F9 全量/F12 有限热重载；`32-worldbox-mcp` 29 工具/6 类 + 能力自省 + `did_you_mean` + 有效暂停区分 `config_paused/effective_paused/world_loading`（`UiStateReport.cs:52-67`）；`24-alien` 内置 MCP 76 工具 + 预览沙箱；`33-zhulu-rebuild` “事故注释”文化与可解释 ViewModel；`30-worldbox-llm` 差分卡片 + `raw+warnings` 双通道。
- 为什么：调试工具是长期迭代效率的复利；反射/补丁路线（`31/33/34`）版本一升即碎，且热路径反射需缓存。
- 代价：Toolshed 级类型化管道约需中高工程量（反射/源生成/解析器）；`--play` 需要设备无关输入模型（`06` 的 `CameraIntent`/`ScriptCursor`）。
- 适用条件：从 P0 就做“固定种子 + 命令日志 + 周期哈希 + 无头模式 + 截图回归”；工具面固定、内容由注册表决定（`32`）。

**C16（资产与工具链：Aseprite 源 → 构建期打包 RON；像素直出图标；调色板/许可台账进 CI）** 结论：正式图标与精灵用 Aseprite/像素工具直出，SVG 只作草稿；构建期用 `aseprite-loader` 读帧/图层/tag/slice pivot 打图集（2 px gutter、POT、无 mipmap、`ClampToEdge`）；`art_manifest.json + CREDITS.csv + LICENSES/` 进 CI。
- 机制：`ext-research-rendering-animation.md:271-283,386-391`：`aseprite-loader` 0.4.2 解析 tags（帧区间/方向/重复/name/user_data）、slices（pivot/9-patch）、layers；双轨管线（发布=构建期 RON；开发=可选 `bevy_aseprite_ultra` 热重载）；`usvg::render_to_png` 不存在（usvg 只是解析器，光栅化用 resvg+tiny-skia），SVG 抗锯齿与“1 px 无 AA 描边”冲突，推荐像素直出；`ext-research-art-tools-assets.md:10-24`：Aseprite $19.99 每位开发者一份、LibreSprite/Pixelorama 零预算替代、CC-BY-SA/GPL 素材默认不进主线、AI 产出只作草稿并留 `ai_assisted`；LPC 生成器 10 类部件 + 17 动画 + 697 行 CREDITS；300 种生物约 4,000–4,500 帧、2–3 页 2048² 图集；`art-baseline-research.md:11-22`：WorldBox 瓦片 8×8、单位 8–10 px、图标 28×28（48 色）、建筑 23–34 px、116 特质图标、6 神力页签 350+ 行；蓝图图标合计约 113 个应由注册表并集生成。
- 同类证据：`21-sandspiel` 调色板由真实渲染器离屏渲染生成、`sand.glsl` 是颜色唯一来源；`22-sands-of-rust` 枚举是类型/颜色/调色板/JS UI 唯一真源；`02-gaia-maker` 图集单色化 + RON 合并与图集布局。
- 代价：Aseprite 非开源（不可分发二进制，EULA 2(b)/2(g)）；图集/字体内存预算紧（RD-17：high 仅 `atlas_entities` 4096²=64 MiB，其余 24 MiB，余 40 MiB 给法线与字体）。**M-03/M-08-7 统一纹理预算表（含法线与字体）**：low ≤16 MiB / medium ≤64 MiB / high ≤128 MiB；high 主图集 `atlas_entities` 4096²，其余图集 ≤2048²（旧「3×2048²」已 deprecated）。
- 适用条件：所有美术量产；外部素材逐包读正文许可并留快照。

**C17（可测试性：截图回归 + 像素断言 + CPU/GPU 对拍 + 基准进 CI）** 结论：固定种子/dt/相机/显示钟/光照相位/画质档/粒子关闭后截图，三次逐像素一致（MAE≤2/255、变化像素≤0.5%）；断言“静止相位不变、步态相位=距离/步幅、吸附开后瓦片边缘方差=0、相邻帧不渗色”；基准输出 `bench.json` 进 CI 冒烟。
- 机制：`ext-research-rendering-animation.md:481-501,538-542` 的 B1–B12 与判定规则（B4 整帧 P95≤8.8 ms 且 1% low≥55 FPS 则不写自研批次）；`26-worldengine` blessed 逐像素图像回归 + RNG 序列锁定（`reports/26-worldengine/REPORT.md:32`）；`25-fantasy-map-generator` `npm run benchmark` 对比 merge-base，阈值总中位比>10%、分项>25% 且≥10 ms（`reports/25-fantasy-map-generator/REPORT.md:498`）；`24-alien` 零拷贝 0xA5 图案校验 + 659 测试/GPU 套件 150 s；`23-thrive` 游戏内 `MicrobeBenchmark`（150 细胞/10 物种→2500 实体、60 FPS 目标）；`01-ashfolk` Playwright 浏览器测试钉住渲染与模拟联调；`13-widelands` 无头回归 + 存档往返；`22-sands-of-rust` 的 CPU/GPU 参考实现漂移是反例。
- 为什么：像素渲染的“对/错”只能靠像素断言；不固定显示钟与粒子，截图必然抖动。
- 代价：每张基准图要维护“关闭哪些特效/档位”清单；GPU 驱动差异可能让 MAE 超阈（需同机/同驱动基线）。
- 适用条件：P0 即建 CI 冒烟（B1/B4(5k)/B10），发版前跑全套。

**C18（性能预算：渲染、模拟、上传三条账分开记，互相不得挪用）** 结论：模拟单步 ≤4 ms（10 tick/s，单线程确定性）；渲染主线程帧预算 ≤8.8 ms（60 FPS 的 16.67 ms 留余量给系统/输入/GC），其中瓦片重建 ≤2 ms/帧（单块 ≤0.25 ms、最多 8 块）、实体提取+排序+写 z ≤1.5 ms（20k）、光照 ≤1.5 ms、UI ≤1 ms、过绘 ≤2.5× 屏幕像素；纹理 ≤128 MiB（high 88 MiB 实配）；实例上传 20k×80 B=1.6 MB/帧（自研 48 B=0.96 MB/帧）。
- 机制：预算数字取自 `ext-research-rendering-animation.md:171-187,481-501`、蓝图 10 §9 与 `art-baseline-research.md:19`；`01-ashfolk` 动态分辨率 `ResolutionGovernor`（帧时 EMA 0.08，>22 ms 稳定 1.5 s 则像素比×0.85，最低 0.5；<18 ms 6 s 恢复）与 `FramePacer`（失焦 30/空闲 60/交互满帧）是运行时兜底（`reports/01-ashfolk/REPORT.md:457-458`）。
- 注意冲突：20k×16×24 px=7.68M px≈3.7×1080p，与“过绘 ≤2.5×”在原生 1080p 下冲突；要么降可见实体上限/更早进入 LOD，要么走 480×270 RT 模式（过绘发生在低分辨率上）。
- 适用条件：中端独显 1080p 为基线；集显/Web 另设 low 档（纹理 2048、UBO 16 KiB、点光 ≤82）。

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 分给本专题的议题，并补充新发现的分歧。

**G13（预扫描）：渲染与模拟解耦——模拟内嵌渲染 vs 引擎无关核心 + 只读投影 vs 语义下行本地生成。**
- 正方（引擎无关 + 只读投影）：`06-rim-rs`（`rimworld_sim` 不依赖 Bevy，前端只读 `visual_position()`）、`23-thrive`（纯模拟 ECS + 表现投影，否决 Godot 场景树承载玩法）、`02-gaia-maker`（Bevy 只做壳）、`01-ashfolk`（Worker + `WorldMirror`）、`20-powder-toy`（只读 `RenderableSimulation` 切片）。反方（内嵌/节点）：`05-stella-dei` 模拟内嵌 GL 无法无头、`08-dwarfcorp` 后台线程建 GPU 网格、`10-project-porcupine` 每瓦片 GameObject。
- 另一维（传状态 vs 传语义）：`19-citybound` 服务端只发 `Lot+BuildingStyle+住户 ID`，客户端用共享规则树现场生成整栋建筑网格；`15-ss14-docs` 服务端只发 `Appearance` 键值、客户端 `VisualizerSystem<T>`；`12-mindustry` 发字段快照 + `interpolate()`；`01-ashfolk` 发 typed-array 增量帧；`14-space-station-14` 服务端只发 `Appearance` 键值。
- 适用边界：单机 Rust+Bevy 进程内，世界对象与视图同机，传“状态增量”最简单；多人/大世界建筑与道路等“输入少、输出几何复杂”的对象，传语义更省带宽并让客户端共享规则树；个体位置/动画/粒子必须传状态（语义无法重建）。
- 裁决建议：**硬规则 = 内核零引擎依赖 + 可无头 + 渲染只读**（已核验：`06`/`23`/`02`/`01`/`20` 锚点）。契约上**混合**：地形/生物/个体/粒子走“revision + 增量帧/typed-array”（`01` 模式，字段表单一数据源）；建筑/道路/聚落外观走“语义事件 + 客户端程序化几何”（`19`/`14`/`12` 模式），并保证程序化生成是纯函数、规则版本进 `data_hash`。禁止模拟线程持有任何 Bevy 组件/句柄；视图侧禁止直接改 `World`。

**G05（预扫描，仅表现层部分）：GPU 计算用于视觉层还是权威模拟。**
- 正方（GPU 视觉增强）：`21-sandspiel` CPU 元胞 + GPU 流体只交换每格 4 B `Wind`（PBO 异步回读）；`24-alien` CUDA–Vulkan 外部内存零拷贝 + 16 帧光追累积；`22-sands-of-rust` 块 CA 在 WebGL1 片元着色器。反方（确定性/存档）：`20-powder-toy` 单线程顺序 + RNG 入快照；`21` 的 `Math.random()` 与不存 `winds/burns/rng` 导致无法回放；`24` 随机来自主机 `rand()` 不可复现；`22` CPU/GPU 两份实现已漂移。
- 适用边界：元素层/粒子/流体若进玩法且要回放，必须 CPU 权威（专题 03 已裁决：主世界不做全图落沙，稀疏元素覆盖层 4 B/格）；GPU 只做视觉层（烟/光/热浪/水面）与可选独立小游戏模式。
- 裁决建议：**已核验**；渲染层可做“GPU 视觉流体/粒子”但输入是只读场，输出不得回写模拟；任何 GPU 与 CPU 共享规则必须同一份规则/相位定义（避免 `22` 漂移）。

**新分歧 1：Bevy 0.18.1（蓝图锁定）vs 0.20.1（最新稳定）。**
- 正方（锁 0.18.1）：蓝图 02/10/11 已按 0.18 写，`06-rim-rs` 用 0.19、`02-gaia-maker` 用 0.15 均在生态内；0.18.1 生态矩阵最完整（`ext-research` §1.2 列出 0.18.1 对应版本）。反方（上 0.20.1）：0.18.0 于 2026-01-13、0.20.1 于 2026-10-28 发布，落后两个 minor；0.20 的 `SpriteMaterial`/`ExtendedMaterial2d` 让受击闪白、调色板、昼夜 tint 不再绕开内置 sprite；文本栈换 parley+swash；生态最新版全指向 0.20。代价：WESL、`Core2d` 调度替代 RenderGraph 节点、0.18 资料过时。
- 适用边界：若尚未写任何 Bevy 代码，选 0.20.1；若已按 0.18 动工，精确锁 `=0.18.1` 并锁全套生态。
- 裁决建议：**推荐新项目 0.20.1**（`ext-research` RD-01/§1.3）；升级走独立 PR 并重跑截图回归与原型 B4/B5；0.19 不推荐（迁移期）。

**新分歧 2：主 UI 用 `bevy_ui`、`bevy_egui` 还是自绘即时模式。**
- 正方（egui）：`02-gaia-maker` 用 `bevy_egui` 0.33 做 17 个面板（工具栏、统计曲线、小地图、帮助、存档、调试），字体注入、`OccupiedScreenSpace` 遮挡判定，开发效率高。正方（自绘）：`06-rim-rs` 自绘 `UiFrame/UiInput/UiHits/UiPool/Painter`，完全掌控像素对齐与命中；`07-keeperrl` 用文本布局脚本 + 回调。反方（egui 作主 UI）：即时模式独立文本栈/中文字体需另注册、IME 有限、定制 HUD 样式费劲；反方（自绘）：成本高、无障碍/文本输入要自写。
- 适用边界：玩家可见 HUD 需要主题一致性（8 px 栅格、图标图集、九宫格面板）→ `bevy_ui`；数据密集/临时调试面板（统计曲线、实体检查器、性能）→ egui；像素完美世界层与 UI 层分离（UI 用逻辑像素 + `UiScale`）。
- 裁决建议：**玩家 HUD/工具栏/观察器/聚落面板用 `bevy_ui`；`bevy_egui` + `bevy_inspector_egui` 只进 debug 构建；不引入 `bevy_lunex`/`bevy_flair` 作主框架**（`ext-research` §6.2–6.3,6.7）。`02` 的 egui 经验可迁移到 debug 面板与 `OccupiedScreenSpace` 思路（`bevy_ui` 用 `ComputedNode`/命中测试）。

**新分歧 3：Bevy 内置 `Sprite` vs 自研 wgpu 实例批次。**
- 正方（内置）：0.18/0.20 内置 sprite 已是“每帧清空重建实例缓冲 + `radsort` 稳定排序 + 同图集相邻合批 + 视锥过滤”，80 B/实例，20k=1.6 MB/帧；`06-rim-rs` 与 `02-gaia-maker` 都用内置 sprite/Sprite 路径（`02` 8192 格全量重建可见区都能扛）。反方（自研）：48 B/实例省 40% 带宽；可用整数 `SortKey(i64,u8,u64)` 与近有序插入排序；内置只能按 f32 z 排序，层带精度有风险。
- 适用边界：原型 B4（20k 内置）整帧 P95≤8.8 ms 且 1% low≥55 FPS → 不写自研；否则 B5 自研批次；再不行收紧 LOD。
- 裁决建议：**以原型实测阈值为准**，把蓝图 10 §3.2 的“超过约 2000 个可见实例切自研”改为实测阈值（RD-05；**已裁（M-13/D-10-07）：旧「约 2000 实例切自研」作废，内置 `Sprite` 保留 ≤约 2k–5k 可见精灵，20k 走自研 48 B 实例批；可见实体上限以 10 §4.5 ≤5,000 为准**）；无论哪条路，排序键都按“层带 ≤100 + 名次×1e-3”或整数键实现（RD-04）。（实测参考：EV-P23 Bevy 0.20.1 内置 `Sprite` 20k 未达 B4；EV-P17 自研 rt640 实例化单页 Y 排序 20k 串行 P95 0.933 ms，【原型实测·开发机】[原型未迁移]。）

**新分歧 4：2D 光照与粒子——直接依赖 `bevy_light_2d`/`bevy_hanabi` 还是自研。**
- 正方（借 crate）：`bevy_light_2d` 0.9/0.11 提供 SDF 软阴影 + light map（`Rgba16Float`）+ 衰减公式，319 star；`bevy_hanabi` 1,464 star 支持爆发/拖尾/HDR。反方（自研）：`bevy_light_2d` 不支持法线贴图、昼夜色表、季节色调，且 82 点光/128 遮挡是 WebGL2 约束；`bevy_hanabi` 状态累积在 GPU、wasm 仅 WebGPU、自述重度开发中，截图回归不可控。
- 适用边界：需要法线 + 昼夜 + 季节的像素风 → 自研单一 pass，借用其衰减/SDF 结构；若砍掉法线/昼夜，可直接依赖 `bevy_light_2d`。粒子：参与截图/回放的用无状态着色器；装饰用 hanabi。
- 裁决建议：**光照自研、粒子自研无状态为基准**（RD-15/16/18）；`bevy_2d_screen_space_lightmaps` 许可非标准不采用；阴影 low=斜切、high 可选 SDF，明示“点光穿墙”取舍。

**新分歧 5：神力实现——函数指针委托 vs 数据驱动命令对象。**
- 正方（委托）：`32-worldbox-mcp` 证明 WorldBox 的 5 委托 + `current_brush_data` 可被外部稳定驱动（29 工具/339 神力）；`20-powder-toy` `SimTool` 函数表新增神力只加一个源文件。反方（命令）：委托不可序列化/不可预览/无强度/无冷却/无撤销；`01-ashfolk` 每帧/墙钟重触发高倍速脱钩；`research-weather` §4.1 已论证命令对象让撤销/回放/去重/多端同步共用一种机制。
- 适用边界：单机本机脚本/外部桥可保留委托做适配层；模拟语义必须走命令。
- 裁决建议：**模拟侧 `PowerOp` 命令 + `powers.ron` 数据定义 + `resolve/apply`；外部 MCP/桥只把委托调用翻译为 `PowerOp`**（`research-weather` §4.4 映射表）；强度/半径/冷却/限额显式字段，持续效果用 `ttl` + tick，不按帧重触发。

**新分歧 6：图标/UI 资产——SVG 源烘焙 vs 像素直出。**
- 正方（SVG 源）：蓝图 11 §4.2–5.3 规定 SVG 源 32×32 → 烘 RGBA → 1024² 图集 → 四道检查，矢量好维护。反方：`usvg::render_to_png` 不存在（usvg 只是解析器，光栅化用 resvg+tiny-skia）；SVG 抗锯齿与“1 px 深色描边、无 AA、像素唯一”冲突；`art-tools` AT-14/15 建议像素 PNG/.aseprite 直出，SVG 只做草稿。
- 适用边界：图标与精灵统一像素语言；矢量仅用于草稿/大尺寸宣传图。
- 裁决建议：**Aseprite/像素工具直出为正式来源**；CI 四道门保留（RGBA 唯一、二值轮廓唯一、24 px 缩放哈希、四边透明 + 注册表覆盖）；图标清单由 `toolbar.ron`/`species.ron`/`biomes.ron` 并集派生（`art-baseline` ART-28）。

**新分歧 7：LOD 阈值与截图基线（滞回边界）。**
- 蓝图 10 §4 用 4/16 px/格与滞回 4.0/3.2、16.0/12.8；§9.3 档位表又写 low 4/20/32、medium 4/16/16、high 3.2/12/12；`art-baseline` ART-24 指出基准图取 4/16/48 正落在滞回门槛，同一缩放因历史状态可能落不同档。
- 裁决建议：**收敛为唯一一张表**（运行时阈值 + 滞回），截图基线改为 3.5/14/48 并固定档位；基准测试前显式 `set_lod_tier` 而非靠历史状态。**（主进程 M-13 已裁：以蓝图 10 章 §4.3/§9.3 为渲染 LOD/截图基线/可见实体与阈值唯一来源，19/15 章改为引用 10 章；`C-04/RENDER-05/06` 已冻结渲染 LOD 阈值与“模拟 LOD 不由相机决定”；章节回改归 R2。）**

**新分歧 8：覆盖层烘焙方式——定时全量烘焙 vs 每帧着色器采样 vs 预生成 64 级材质。**
- `11-porcupine-fork` 5 s 烘焙 Lua 每格函数（灵活、慢）；`02-gaia-maker` 预生成 3 组 64 级材质 + 可见格 `Mesh2d`（省、但每层要写映射）；`04-songs-of-foss` CPU 写颜色缓存 + GPU 着色器做外观（新增模式只写颜色函数）；`20-powder-toy` 显示模式与玩法共用同一粗格场。
- 裁决建议：**每格取样函数 + 64/256 色 LUT 纹理 + revision/节流烘焙**（新层只写函数与 LUT）；动态层（人口/政体）按 5 s 或事件节流，静态层（高度/群系）仅在脏时重烘；不每帧逐格调用脚本/函数。

**预扫描疑点回应**：Q20（`08-dwarfcorp` 后台线程建 GPU 资源风险、`WorldTime.cs:71`）——源码注释 `PrimitiveMutex` 只保护创建/销毁，未做线程归属；按报告 `[推断]` 风险成立，本专题裁决“GPU 资源只在主线程创建/上传”。Q27（`32-worldbox-mcp` 真机验证只到 0.4.0，0.5.0/0.6.0 仅静态证据）——本专题引用的 32 锚点均为桥自身源码（`PowerDelegateSelector.cs`、`InvokePowerCommand.cs`、`MainThreadDispatcher.cs`，已回读 `repos/`），不依赖真机；WorldBox 内部模型为第三方反编译笔记，证据等级“中”，裁决不把 5 委托当自研 API 契约。Q11（`19-citybound` 空实现与笔误）——与本专题相关的“语义下行/客户端程序化几何”模式来自 `19-citybound:cb_browser_ui/src/lib.rs:66-90` 与 `19-citybound:cb_simulation/src/land_use/ui/mod.rs` 的接口设计，不依赖空 `EvaluationRequester`；`Bakery::decay` 等缺陷不影响表现层结论。

## 算法与数据结构速查

> 以下伪代码/Rust 结构可直接转写为 `wb_render`/`wb_ui`/`wb_sim::power` 的骨架；参数范围与单位随行标注。

### P1 三时钟与插值/外推（渲染帧 ← 逻辑刻）

```rust
// 时间常量：TICK_HZ = 10（dt = 100 ms），与 SHARED_CONTEXT A-03 一致
struct DisplayClock { time: f64, sim_rate: f32 } // 显示钟：time += min(sim_rate, 4.0) * dt_real

fn on_render_frame(dt_real: f32, speed: f32, sim: &mut Sim, view: &mut ViewMirror) {
    // 1) 逻辑步：固定 dt，多跑 tick 而不是改 dt（06/23）
    acc += dt_real * speed;                 // speed = 每真实秒的逻辑刻数倍率
    let mut steps = 0;
    while acc >= DT_TICK && steps < MAX_STEPS_PER_FRAME {   // MAX_STEPS_PER_FRAME = 4..8
        sim.tick(); acc -= DT_TICK; steps += 1;
    }
    if steps == MAX_STEPS_PER_FRAME { acc = acc.min(DT_TICK); } // 防死亡螺旋（23 的 0.2 s 截断）
    // 2) 表现插值：alpha ∈ [0,1)；06 的 visual_position() 同构
    let alpha = (acc / DT_TICK) as f32;
    view.interp_pos = lerp(view.prev_pos, view.cur_pos, alpha);
    // 3) 01-ashfolk 的“外推 ≤0.1 s”：当客户端/渲染落后于模拟时只外推一小段
    let since_tick = (acc / DT_TICK).min(0.1) * speed;      // 秒
    view.extrapolated = view.cur_pos + view.vel * since_tick;
    // 4) 显示钟限速：高倍率下步态/水纹不爆帧（art-baseline §1.3）
    display.time += (speed.min(4.0) as f64) * dt_real as f64;
}
```
- 参数：`DT_TICK=0.1 s`、`MAX_STEPS_PER_FRAME=4..8`、外推上限 `0.1 s`、显示钟限速 `4×`；`12-mindustry` 的 `alpha=min(timeSinceUpdate/updateSpacing, 2f)` 是允许短暂外推追赶的变体（上限 2 表示丢包时追赶），本作单机取 `[0,1]` 即可。
- 数值稳定性：`acc` 用 f64 或整型微秒累加；`steps==MAX` 时丢弃多余累积而不是越积越大；暂停时 `speed=0` 仍推进 `display.time` 以播放 UI 动画（`13` 的“动画按真实时间”），但模拟时钟冻结。

### P2 像素完美相机（整数缩放 + 像素吸附 + DPI）

```rust
// 模式 A：逐精灵整数缩放；模式 B：低分辨率 RT 整数放大（ext-research §2.1/§9.2；EV-P19：rt480×270 串行 P95 1.017 ms < native1280 1.551 ms，【原型实测·开发机】[原型未迁移]）
fn update_pixel_camera(win: (u32,u32), dpi: f32, cam: &mut Camera2d, zoom_req: i32) {
    // 物理像素 → 逻辑像素；原型可用 with_scale_factor_override(1.0) 消除歧义
    let logical = (win.0 as f32 / dpi, win.1 as f32 / dpi);
    let zoom = zoom_req.clamp(1, 8);                       // 只允许整数倍
    // 模式 A：1 世界像素 = zoom 屏幕像素（scale 越大物体越小）
    cam.projection.scale = 1.0 / zoom as f32;
    // 相机平移吸附到 1 屏幕像素 = 1/zoom 世界单位
    cam.translation.x = (cam.translation.x * zoom as f32).round() / zoom as f32;
    cam.translation.y = (cam.translation.y * zoom as f32).round() / zoom as f32;
    // 模式 B：内相机渲染到 VIRTUAL_W×VIRTUAL_H（如 480×270），外相机整数放大
    let k = ((logical.0 / VIRTUAL_W).min(logical.1 / VIRTUAL_H)).floor().max(1.0); // floor 防裁切（RD 建议）
    outer.scale = 1.0 / k;
    // 实体渲染位置吸附（只影响画面，不回写模拟）
    // render_pos = round(interp_pos * PPU * zoom) / (PPU * zoom)
    let _ = (logical, PPU);
}
```
- 参数：`zoom ∈ {1,2,3,4}` 对应 16/32/48/64 px/格（原型用；正式 LOD 阈值见 C5）；`VIRTUAL=480×270`（或 160×90 官方示例，按 16 px/格则 480×270 显示 30×17 格）。
- 注意：奇数宽精灵锚点要落在整数像素（如 `(px/w − 0.5, 0.5 − py/h)` 取整到像素中心）；`ImagePlugin::default_nearest()` 必须显式设置；图集 2 px gutter、无 mipmap、`ClampToEdge`；`FontSmoothing::None` 自动 nearest。

### P3 排序键与实例批次（透明阶段）

```rust
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SortKey(u64); // 打包：layer(8) | y_q(24) | sub(8) | id(24)  —— 位宽可按需重排
fn sort_key(e: &VisualEntity) -> SortKey {
    let layer = e.layer as u64;                       // 0..=15
    let y_q = ((e.foot_y * 256.0).floor() as i64 + (1 << 23)) as u64; // 量化到 1/256 格
    let sub = e.sub_layer as u64;                     // 0..=255（如屋顶/树冠覆盖）
    let id = e.stable_id & 0xFFFFFF;
    SortKey((layer << 56) | (y_q << 32) | (sub << 24) | id)
}
// 每帧：可见实体 → 近有序插入排序（多数帧顺序几乎不变）→ 写 Batch.order
// 断批条件：atlas_id 变化 或 blend_mode 变化；不透明与透明分两个队列（13-widelands）
// 若走 Bevy 内置 Sprite：z = layer_base + rank as f32 * 1e-3，层带 ≤ 100 单位（避免 f32 ULP 精度）
```
- 复杂度：排序 O(n log n) 最坏、近有序 O(n)；20k 项基数/稳定排序预计 0.2–0.5 ms（`ext-research` §3.1 `[推断]`）；实例 80 B（内置）/48 B（自研）。

### P4 脏块队列与 LOD 切换（渲染侧）

```rust
fn on_cell_edit(c: Cell, chunk: ChunkId) {
    dirty_chunks.insert(chunk);              // 去重队列（BTreeSet 或 bitset）
    chunk_revision[chunk] += 1;              // 覆盖层/合并网格/缩略图据此判过期
}
fn per_frame(budget: Duration) {
    let start = Instant::now();
    while let Some(c) = dirty_chunks.pop_min() {
        if start.elapsed() > budget { dirty_chunks.push(c); break; } // 剩余下帧续跑（单块 ≤0.25 ms）
        rebuild_chunk_mesh(c);               // 33×33 顶点 + 共享角点 + 顶点色 + 水面独立子索引
        upload_mesh_main_thread(c);          // GPU 资源只在主线程上传
    }
    for v in visible_chunks() {
        let px_per_cell = zoom * 16.0;       // 或由 camera 反算
        let target = lod_from_px(px_per_cell, v.prev_lod); // 带滞回：进 4.0/16.0，出 3.2/12.8
        if target != v.lod { swap_representation(v, target); } // despawn 个体 / spawn 聚合块或合并网格
    }
}
```
- 参数：单块重建 ≤0.25 ms、每帧预算 2 ms（最多 8 块）；滞回 `4.0/3.2`、`16.0/12.8`；截图基线固定 3.5/14/48（M-13 已裁：以蓝图 10 章 §4.3/§9.3 为唯一来源）；聚合块 `AggCell{members: SmallVec<[PersonId; 8]>}` 必须满足 `drawn == roster.len()`。渲染实测：rt640 实例化单页 Y 排序 20k 串行 P95 **0.933 ms**、1% low 806 FPS；native1280 2× 直绘 1.551 ms；逐精灵 20,004 draw 2.738 ms；Bevy 0.20.1 内置 Sprite 20k 未达 B4（EV-P17…P24，RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy，【原型实测·开发机】[原型未迁移]）。

### P5 2D 光照/昼夜/季节合成（单 pass 参考）

```wgsl
// 输入：albedo(rgb), normal(xy), shadow(0..1), sun_dir, sun_color, ambient,
//       season_tint/season_strength, day_night_tint, points[i]{pos,color,intensity,radius,falloff}
fn shade(albedo: vec3, n: vec2, shadow: f32, p: vec2) -> vec3 {
    let ndl = max(dot(normalize(n), sun_dir.xy), 0.0);
    var c = albedo * (ambient + sun_color * ndl * shadow);
    for (var i = 0u; i < point_count; i++) {
        let d = length(p - points[i].pos);
        let s = d / points[i].radius;
        if (s < 1.0) {
            // 借用 bevy_light_2d 的平方衰减变体：intensity·(1−s²)²/(1+falloff·s²)
            let atten = points[i].intensity * pow(1.0 - s * s, 2.0) / (1.0 + points[i].falloff * s * s);
            c += albedo * points[i].color * atten;
        }
    }
    c = mix(c, c * season_tint.rgb, season_tint.a * season_strength); // 仅 L0–L5，不叠在人/UI 上
    c *= day_night_tint;
    return 1.0 - exp(-exposure * c);        // 色调映射（05 用 1−exp(−x)），输出前可叠 Bloom
}
```
- 参数：light map 目标 `Rgba16Float`；点光上限桌面 64（high 128），WebGL2 回退 UBO 时 128×32 B=4 KiB 恰在 4 KB 上限；`bevy_light_2d` 的 `MAX_POINT_LIGHTS=82/MAX_OCCLUDERS=128/raymarch 48 步` 仅作 high 档参考。
- 阴影：low = 斜切四边形 `shadow_len = height_m / tan(elevation)`（45° 上限）；high = 半分辨率 shadow buffer 8 步或 SDF；明确不做逐墙遮挡（点光穿墙是验收口径）。
- 自洽提醒：`art-baseline` ART-15 指出四时段表 15°/12°/45° 配 2.8×/3.2×/0.4× 与公式算出的 3.73×/4.70×/1.00× 不一致，实现前必须二选一（表随公式或公式随表并给角度）。

### P6 覆盖层/数据视图烘焙（颜色函数 + LUT）

```rust
fn bake_overlay(layer: &dyn OverlayLayer, world: &World, out: &mut Texture) {
    let lut = layer.palette();               // 64 或 256 色 LUT 纹理（NEAREST）
    for cell in visible_or_all_cells(world, layer.granularity()) {
        let v = layer.sample(world, cell);   // 0..=63（或 0..=255）
        out[cell] = lut[v];                  // 索引写入 Rgba8Unorm 或单通道纹理
    }
    // 触发：切换图层 / revision 变化 / 动态层每 5 s 节流；绝不每帧逐格
}
trait OverlayLayer {
    fn id(&self) -> OverlayId;
    fn granularity(&self) -> Granularity;    // Tile | Province | Mixed（04-songs-of-foss）
    fn update_kind(&self) -> UpdateKind;     // Static | Dynamic | DynamicProvinceStaticTile
    fn sample(&self, w: &World, c: Cell) -> u8;
    fn palette(&self) -> &PaletteLut;
}
```
- 参数：`02` 温度每 50/64 K 一档、降雨每 40 mm 一档、生物量 12 kg/m² 满档；`11` 每 5 s 烘焙、100×100 纹理；`01` 小地图 176 px 地形 1 s/覆盖层 100 ms；HUD 刷新 125 ms 节流。

### P7 神力命令、预览与回执

```rust
pub fn apply_commands(w: &mut World, cmds: &[Command]) {
    for c in cmds {                                   // 已按 seq 升序
        if c.seq <= w.last_seq { w.receipts.push(Receipt::Duplicate(c.seq)); continue; }
        w.last_seq = c.seq;
        match &c.kind {
            CommandKind::Power(op) => {
                let r = powers::resolve_and_apply(w, op, c.seq);
                w.receipts.push(r.clone());
                if matches!(r, Receipt::Applied{..}) { w.history.snap(w.tick, w); } // 只对成功命令压快照根
            }
            CommandKind::Pause | CommandKind::Step(_) | CommandKind::Speed(_) | CommandKind::Undo(_) => { /* 控制面，不进世界哈希 */ }
            _ => {}
        }
    }
}
pub fn resolve(w: &World, op: &PowerOp, tick: Tick) -> Result<Resolution, RefuseReason> {
    let def = &w.data.powers[op.power];
    if !in_bounds(op.center, w.map.size()) { return Err(RefuseReason::OutOfBounds); }
    if let Some(until) = w.power_state.cooldown_until(op.power) { if tick < until { return Err(RefuseReason::OnCooldown { until }); } }
    if w.hazards.count_kind(def.hazard_kind()) >= def.max_active_per_kind as usize { return Err(RefuseReason::TooManyHazards); }
    for req in &def.require { if !check_require(w, op, req) { return Err(req.refuse_reason()); } }
    Ok(build_resolution(w, op, def))                  // 纯计算，不写 world
}
```
- 参数：`PowerOp{power: PowerId, center: Cell, radius: u16(0=默认), target: Option<TargetRef>, strength: u16(0..=1000), aim: Aim::{Point, Drag{to}}, params: [i32;4]}`；`Receipt::{Applied{effects, affected, hazard, weather}, Refused{reason}, Duplicate(u64), Undone(Tick)}`；`RefuseReason::{OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown{until}, TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges, InvalidParams(&'static str), NotAllowedInState}`。
- 预览与执行同源：`preview` 用只读快照调 `resolve`，记录 `(tick, revision)`；真正执行时若二者变化则回执带 `stale: true`；预览必须返回命中 bbox/圆/路径、合法范围、`affected` 预估与 `RefuseReason`（`research-weather` §4.1）。
- 冷却与限额：`PowerState.last_used: BTreeMap<PowerId, Tick>` 随存档并进 `world_hash`；`max_active_per_kind` + `MAX_HAZARDS` + `MAX_WEATHER_CELLS` 三层；`PowerOp` 不进控制面哈希（`Pause/Step/Speed/Undo`）。

### P8 帧预算与基准项速查

| 项 | 预算/目标 | 依据 | 失败动作 |
|---|---|---|---|
| 逻辑刻（10 tick/s） | 单步 ≤4 ms | 蓝图 13 章 / 专题 03 | 降活跃块、分帧游标 |
| 渲染主线程整帧（60 FPS） | P95 ≤ 8.8 ms（留余量） | ext-research B4；EV-P23（Bevy 内置 20k 未达，【原型实测·开发机】[原型未迁移]） | 进 B5/收紧 LOD |
| 瓦片脏块重建 | ≤2 ms/帧；单块 ≤0.25 ms；≤8 块 | 蓝图 10 §2.2；ext-research B3 | 降块尺寸或增量索引 |
| 20k 实体提取+排序+写 z | CPU ≤1.5 ms；基数排序 0.103 ms（EV-P21） | ext-research B4/B6；EV-P17/P21（【原型实测·开发机】[原型未迁移]） | 自研 48 B 批次或分桶 |
| 光照 pass（64/128 点光） | ≤1.5 ms | ext-research B7 | 降点光/阴影步数 |
| UI（四面板 + 中文） | ≤1.0 ms；字体图集 ≤4 张 | ext-research B9 | 砍字号档位 |
| 过绘 | ≤2.5× 屏幕像素 | 蓝图 10 §9.2（与 20k 冲突，见 RD-23） | 降可见实体/更早 LOD/RT 模式 |
| 纹理内存 | low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体；high 实配 88 MiB；high 主图集 `atlas_entities` 4096²，其余 ≤2048²） | ext-research RD-17；M-03/M-08-7 | 降图集页数/法线尺寸 |
| 实例上传 | 内置 1.6 MB/帧；自研 0.96 MB/帧（20k） | ext-research §3.5 | — |
| 截图回归 | 3 次逐像素一致；MAE≤2/255；变化像素≤0.5% | ext-research B10；蓝图 10 §10.1 | 查显示钟/粒子/未固定 uniform |

## 选型决策树 / 决策矩阵

**按场景的决策树**

1. **小规模原型（≤ 256²、≤ 2k 实体、单人）**：Bevy 0.20.1 + 内置 `Sprite` + 自研 `pixel_camera`（模式 A）+ 单张地形纹理/简单 chunk + `bevy_ui` 基础面板 + `bevy_egui` 调试；粒子用无状态着色器；神力用 `PowerOp` 命令但 `resolve` 可先简化；先不做分块 LOD 与光照，保留 `DisplayClock` 与 `FrameContract` 接口。
2. **中等单机（1024²、5k–20k 可见实体、26 生境）**：按本报告首选：Bevy 0.20.1 内置 `Sprite`（B4 不达标再上自研 48 B 批次）+ 自研 32×32/64×64 chunk mesh（共享角点 + 3×3 角块）+ 自研单 pass 光照 + `bevy_ui` 玩家 HUD + egui 调试 + 三档 LOD（4/16 + 滞回）+ 覆盖层 LUT 烘焙 + 5 s/事件节流。
3. **大规模/多人（>20k 可见、服务端权威或权威主机）**：表现层加“语义下行 + 客户端程序化几何”（建筑/道路/聚落）；个体/粒子走 revision 增量帧；渲染侧 LOD 更早进入聚合；PVS/兴趣管理由网络层负责（专题 14）；视图侧做 30 s 对账或快照切换（`34` 的 `SnapshotMark+缓冲重放+epoch` 教训）。
4. **Web/GPU（浏览器、WebGL2/WebGPU）**：Bevy 0.20.1 的 Web 目标 + `bevy_ui`；低配档：2D 纹理 2048、UBO 16 KiB、点光 ≤82、图集 2048²；WebGPU 可用 compute 做视觉流体/粒子（接口每格定长字节，CPU 1 帧延迟读取），但权威状态在 CPU；像素相机用模式 B（480×270 RT）以降低填充率；字体图集与中文像素字体需实测。
5. **纯美术/交互原型（不接模拟）**：Web/TS 用 PixiJS 8.23/Phaser 4.3 验证手感（不作为最终视图层）；或 Bevy `prototype/render-demo` 用假数据发生器跑 B1–B12。

**按维度的决策矩阵**

| 方案 | 小原型 | 中等单机 | 大规模/多人 | Web/GPU | 确定性/截图 | 工程成本 | 结论 |
|---|---|---|---|---|---|---|---|
| Bevy 0.20.1 + 内置 `Sprite`（可加 `SpriteMaterial`） | ✓ | ✓（B4 实测） | ⚠（需自研批次/LOD） | ✓（WebGPU 优先） | ✓ | 低 | **首选** |
| Bevy 0.18.1 精确锁 + 内置 `Sprite` | ✓ | ✓ | ⚠ | ⚠ | ✓ | 中（生态旧） | 已动工时选 |
| 自研 wgpu 实例批次（48 B/实例 + 整数 SortKey） | ✗（过度） | ⚠（B5 达标才上） | ✓ | ⚠ | ✓ | 中高（400–600 行） | 实测阈值的备选 |
| 纯 wgpu + winit 自研渲染器（Veloren 路线） | ✗ | ✗ | ⚠ | ✗ | ✓ | 极高（UI/文本/拾取全自写） | 不采用（M14 后可选） |
| 内置 `TilemapChunk`（0.17+） | ✓ | ⚠（无共享角点/水面子索引） | ⚠ | ✓ | ✓ | 低 | L1 装饰/叠加层/A-B 对照 |
| 自研分块 chunk mesh（共享角点 + 顶点色） | ⚠（可后置） | ✓ | ✓ | ✓ | ✓ | 中 | **L0 主方案** |
| `bevy_ecs_tilemap` 0.18/0.20 | ✓ | ⚠（64×64 块、每格实体） | ⚠ | ✓ | ✓ | 低 | 备选/对照 |
| `bevy_ui` 玩家 HUD | ✓ | ✓ | ✓ | ✓ | ⚠（字体图集） | 中 | **首选** |
| `bevy_egui` 作主 UI | ✓ | ⚠（样式/中文/IME） | ⚠ | ✓ | ⚠ | 低 | 仅 debug/原型 |
| 自绘即时模式 UI（06 路线） | ⚠ | ⚠ | ⚠ | ✓ | ✓ | 高（输入/文本/无障碍自写） | 仅极端定制需求 |
| 自研单 pass 光照（法线+昼夜+季节+点光） | ⚠（可关） | ✓ | ✓ | ⚠（low 档） | ✓ | 中 | **首选** |
| `bevy_light_2d` 0.9/0.11 直接依赖 | ✓ | ⚠（无法线/昼夜/季节） | ⚠ | ⚠（82 点光/4 KB UBO） | ✓ | 低 | 砍需求时的备选 |
| 无状态着色器粒子 | ✓ | ✓ | ✓ | ✓ | ✓ | 低 | **基准特效首选** |
| `bevy_hanabi`/`bevy_enoki` | ✓ | ✓ | ⚠ | ⚠（wasm 仅 WebGPU） | ✗（状态累积） | 低 | 仅装饰 |
| 覆盖层 LUT 烘焙（64/256 色） | ✓ | ✓ | ✓ | ✓ | ✓ | 低中 | **首选** |
| 每格 Lua/脚本取样（11 路线） | ✓ | ⚠（需批量/缓存） | ✗ | ⚠ | ⚠ | 低 | 仅小地图/原型 |
| Aseprite → 构建期图集 RON | ✓ | ✓ | ✓ | ✓ | ✓ | 中（管线） | **首选** |
| 运行时 `.aseprite` 热重载 | ✓（开发期） | ✓（dev feature） | ✗ | ✗ | ⚠ | 低 | 仅开发期 |
| `PowerOp` 命令 + `powers.ron` + resolve/apply | ✓ | ✓ | ✓ | ✓ | ✓ | 中 | **首选** |
| 函数指针委托（WorldBox `GodPower` 式） | ✓ | ⚠ | ✗（不可序列化/预览） | ⚠ | ✗ | 低 | 仅外部桥适配层 |

## 避坑清单

1. **模拟内嵌渲染/引擎节点** — 现象：无法无头、单测/回放/服务器运行全废。证据：`05-stella-dei` 在 `Planet.generate`/`simulate` 内直接调 GL（`reports/05-stella-dei/REPORT.md:533`）；`23-thrive` 明确否决 Godot 场景树承载玩法状态。规避：模拟 crate `Cargo.toml` 不出现 `bevy*`/`glow`/`wgpu`；CI 加 `cargo tree -p wb_sim` 依赖白名单。
2. **渲染读可变模拟状态/跨线程共享** — 现象：撕裂、写-写竞争、非确定。证据：`05` 主线程 `upload` 与模拟线程并发读写 `elevation/temperature/waterMass`（`reports/05-stella-dei/REPORT.md:528`）；`12` 寻路线程写 `fields`、主线程读（`ControlPathfinder.java:126-130,1205-1210`）。规避：只读快照/双缓冲/发布式只读副本（`20` 的 `RenderableSimulation`、`01` 的 `WorldMirror`）。
3. **用 `Time<Real>`/帧间隔驱动 `FixedUpdate` 或自动保存** — 现象：步长不固定、非确定、机器越快事件越多。证据：`02-gaia-maker` `src/manage_planet.rs:79,160-245`；`08-dwarfcorp` `WorldTime.cs:71`；`13-widelands` `src/logic/game.cc:878-881`。规避：固定步累加器 + 独立渲染节流；存档/自动保存排入固定 gametime 命令。
4. **每帧全图重建/每瓦片 GameObject** — 现象：10 万格时卡死、GC 抖动。证据：`10-project-porcupine` `TileSpriteController.cs:42-61`；`02` 在 8192 格可见区全量重建尚可（`reports/02-gaia-maker/REPORT.md:728`），但 1024² 不行。规避：脏块 + 可见范围 + 分块缓存 + 对象池（C4）。
5. **后台线程创建/销毁/上传 GPU 资源** — 现象：随机崩溃/驱动错误；`PrimitiveMutex` 只锁住一部分。证据：`08-dwarfcorp` `ChunkManager.cs:178`、`VoxelChunk.cs:105-127`。规避：工作线程只产 CPU 顶点数组；主线程上传；GPU 资源句柄不跨线程（T145）。
6. **把排序键塞进 f32 z 或依赖不稳定排序** — 现象：半透明遮挡闪跳、同 y 实体乱序、截图不一致。证据：`ext-research` RD-04（Bevy 内置按 `Transform.z` 排序）；`13-widelands` 用 `key:u64` + 稳定排序。规避：整数 `SortKey` 或“层带 ≤100 + 名次×1e-3”；同 y 用稳定 ID 打破平局。
7. **图集渗色/非整数缩放/忘设 nearest** — 现象：相邻帧/瓦片出现杂色边。证据：`ext-research` §2.3（Bevy 默认 `default_linear()`）；`21-sandspiel` RG16F 与 RGBA 上传错配（`js/fluid.js:354-371,595-619`）；`22-sands-of-rust` 浮点相等匹配。规避：2 px gutter、无 mipmap、`ClampToEdge`、整数缩放、`ImagePlugin::default_nearest()`、CI 用高饱和测试图集查渗色。
8. **LOD 只改 `Visibility` 不换表示** — 现象：20 万实体仍被 spawn 进 ECS、提取成本照付。证据：`ext-research` §4.7；`25` 隐藏图层清 DOM 但 `keepContent` 例外；`01` 远档合并变体并稀疏保留 1/3。规避：LOD 切换 = despawn 个体 + spawn 聚合块/合并网格；实体池只映射当前档位。
9. **截图回归落在滞回边界/未关粒子/时间源不固定** — 现象：同一代码两张基线不一致。证据：`art-baseline` ART-24（4/16 是滞回门槛）；`ext-research` B10/RD-20。规避：基线取 3.5/14/48 并固定档位；关闭粒子/固定 `display_time`/`Msaa::Off`/`Tonemapping`/`DebandDither`/`UiScale`。
10. **字体图集爆炸与像素字体误用** — 现象：中文多字号/多字重导致图集 >8 张、帧时抖动；像素字体被线性过滤发糊。证据：`ext-research` §6.4（每个（字体, 缩放后字号）各建一张图集；`FontLoader` 只认 ttf/otf；`FontSmoothing::None` 自动 nearest）；Zpix 商用需 USD 1000。规避：Fusion Pixel 12/24 两档 + Noto 13/16 两档；字体句柄 ≤2；`FontSmoothing::None`；原型 B9 测图集张数。
11. **UI 遮挡判定缺失/鼠标穿透** — 现象：点面板时工具仍作用于地图（尤其即时模式 UI）。证据：`05-stella-dei` `ui.button`/`toolButton` 只用原始鼠标坐标判断悬停、不消费事件（`ui.zig:40-42,74-76`；`reports/05-stella-dei/REPORT.md:534`）；`02-gaia-maker` 用 `OccupiedScreenSpace` 解决；`06-rim-rs` `UiInput` 记录命中。规避：所有指针事件先过 UI 命中测试（`bevy_ui` 的 `ComputedNode`/`Pickable` + 自研 `HitShape`），UI 消费后地图工具不得触发。
12. **神力按帧/墙钟重触发、无强度、无冷却** — 现象：高倍速下次数与模拟步脱钩；暂停时仍塑形；无法预览/撤销。证据：`32` 记录 WorldBox 无强度、持续神力靠按住每帧重触发（`docs/game-api-notes.md:237-244`）；`01` `raise/lower` 用 `seconds` 墙钟（`reports/01-ashfolk/REPORT.md:331`）；`research-weather` §4.3。规避：`PowerOp` + `ttl`/`strength` 按 tick；`Aim::Drag` 每 tick 采样；冷却按 tick；预览=执行同源。
13. **覆盖层/小地图/HUD 每帧全量重算** — 现象：CPU 被每格函数/每帧拉取占满。证据：`11-porcupine-fork` 5 s 烘焙（大世界需缓存）；`19-citybound` 每帧全量拉车状态（`reports/19-citybound/REPORT.md:559`）；`01` HUD 125 ms 节流；`02` 小地图 60 帧或脏时重算。规避：LUT 烘焙 + revision/节流；HUD 事件/定时器驱动（`23`）。
14. **粒子/动画依赖累积帧计数或真实 `Time`** — 现象：截图/回放/高倍率不一致。证据：`ext-research` §5.1（官方 `sprite_animation.rs` 用 `Time` 仅演示）；`art-baseline` 前作“步态相位用槽位奇偶加倍→同帧半数同步”的教训。规避：`DisplayClock` 纯函数 + 距离驱动步态 + 模拟事件驱动关键帧。
15. **文本/UI 路径硬编码、图标注册表不同步** — 现象：版本/语言/内容一变即坏或图标缺失。证据：`31-neomodloader` 硬编码宿主 UI 路径/预制体名（`TabManager.cs:23-48`、`PowerButtonCreator.cs:282-296`）；`01-ashfolk` 新增神力改 4 处（`content/powers.ts`、`power-registry.ts`、`power-icons.ts`、图标映射）；`32` 用同一选择器派生 `list_powers` 防漂移；`21` 两份 `sizeMap` 不一致。规避：注册表单一来源 + 图标名写在条目里 + 测试由注册表生成（`art-baseline` ART-28；`research-weather` T-PW-10）。
16. **调试/热重载靠反射/补丁/字符串方法名** — 现象：重载即 `AmbiguousMatchException`、静默空枪、版本升级 DLL 不加载。证据：`32` `docs/game-api-notes.md:291-306,326-336`；`33` 字符串类型名 `HarmonyPatch("Docks",...)` 致 5 个守卫空枪（`DegenerateCityGuardPatch.cs:9-16`）；`31` publicized 程序集与私有成员无 ABI。规避：自研内建类型安全事件/命令面/调试面板；外部工具走稳定公开 API + 能力发现。
17. **把 GPU 计算当权威/期待 GPU 确定性** — 现象：不可复现、无法存档、CPU/GPU 漂移。证据：`24` 随机来自主机 `rand()`（`CudaNumberGenerator.cuh:114-130`）；`22` CPU 两相位 vs GPU 四相位（`field.rs:40-61` vs `compute.frag:72-122`）；`05` OpenCL 内核过期（`simulation.cl:35-84`）。规避：CPU 权威；GPU 仅视觉；若双实现，共享同一份规则/相位定义 + 黄金用例。
18. **空实现/静默失败暴露在工具面** — 现象：“成功但无效果”，调试被误导。证据：`24` `cudaApplyCataclysm` 函数体注释但 API 仍暴露（`EditKernels.cu:722-753`）；`33` 空壳/死字段；`29-phos` 大量“只展示不生效”的状态；`10-project-porcupine` 原型失败仍注册。规避：工具/调试命令失败返回明确错误码；未实现显式 `NotImplemented`；状态字段唯一写入口 + 端到端测试。
19. **颜色/枚举/参数多处漂移** — 现象：UI 色块与画面不一致、元素 id 前后端错位。证据：`21-sandspiel` 颜色规则硬编码在 `sand.glsl`、UI 用 `pallette()` 离屏生成；`22-sands-of-rust` 用枚举单一真源驱动编码/调色板/JS 按钮；`30-worldbox-llm` 前后端 `sanitizeState` 双份漂移。规避：类型/颜色/图标/调色板由一份数据生成 Rust/GLSL/UI 常量（代码生成或 RON → 构建期校验）。
20. **基准/性能数字只有目标没有测量** — 现象：上线后才发现 20k 精灵/128 点光/中文图集超预算。证据：`ext-research` §11 开放问题 2（无公开 Bevy 精灵数-帧时间基准，20k 数字全为 `[C]` 推算）；`23-thrive` 的 5–20 ms/步是目标值；`02-gaia-maker` CI 跑 `cargo test` 但源码 0 测试。规避：先做 `prototype/render-demo` B1–B12 与 `wb_headless bench`，把实测阈值写回蓝图 10/13 章。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 说明：锚点对应本报告证据；工作量为粗估（人日/人周），风险标“低/中/高”。

### Must（P0–P1，不做会返工）

**M1 立 crate/模块边界与依赖白名单** — 方案：`wb_api`（纯类型契约：ID/`FrameDelta`/`PowerOp`/`Receipt`/`FxEvent`/事件，不依赖 Bevy 或模拟实现）、`wb_sim`（零引擎依赖：网格/实体/气候/文明/神力 resolve/apply，实现 `wb_api` 契约）、`wb_render`（Bevy 视图：相机/瓦片/精灵/光照/覆盖层，只依赖 `wb_api` + Bevy）、`wb_ui`（`bevy_ui` 玩家 HUD + 主题 + 图标）、`wb_tools`（DevConsole/检查器/时间控制/回放/截图）、`wb_data`（RON 原型与校验）、`wb_headless`（无头跑/基准）。依赖方向：`wb_render`/`wb_save` 不依赖 `wb_sim`（与专题 04 的 `wb_api` 契约层建议一致），`wb_app`/`wb_headless` 负责装配。CI：`cargo tree -p wb_sim` 禁 `bevy*`/`wgpu`/`glow`；`cargo tree -p wb_render` 禁 `wb_sim`；`wb_sim` 的 `#[test]` 不启动窗口。参考：`06-rim-rs` 的 `rimworld_sim`/`rimworld_app` 分离；`23-thrive` 的模拟/投影分离。工作量 1–2 人日；风险低。
- 接口草案（trait/struct；定义放 `wb_api`，`wb_sim`/`wb_render` 各自实现）：

```rust
// wb_api::frame —— 帧契约（单一数据源由 derive/宏生成字段表与 transfer 清单）
pub struct FrameDelta {
    pub tick: u64, pub revision: u64,
    pub terrain_patches: Vec<TerrainPatch>,   // 行/块位图 + 变化格
    pub agents: Vec<AgentVisual>,             // 稳定 ID + 位置 + 朝向 + 姿态 + 携带
    pub structures: Vec<StructureEvent>,      // 语义下行：Constructed/Destroyed/StyleChanged
    pub fx_events: Vec<FxEvent>,              // HitLanded/TransferCommitted/JobProgress...
    pub overlays_dirty: OverlayBitset,
}
pub trait ViewSource { fn snapshot(&self, view: &CameraView, rev: u64, out: &mut FrameDelta); }
// wb_api::power
pub trait PowerHandler {
    fn resolve(&self, w: &World, op: &PowerOp, tick: Tick) -> Result<Resolution, RefuseReason>;
    fn apply(&self, w: &mut World, r: Resolution, seq: u64) -> Receipt;
}
// wb_render
pub trait OverlayLayer { fn id(&self) -> OverlayId; fn granularity(&self) -> Granularity; fn update_kind(&self) -> UpdateKind; fn sample(&self, w: &World, c: Cell) -> u8; fn palette(&self) -> &PaletteLut; }
pub trait Tool { fn cursor(&self) -> CursorKind; fn on_pointer(&mut self, ev: PointerEvt, out: &mut CommandSink); fn preview(&self, w: &World, ev: &PointerEvt) -> Preview; }
pub trait Pickable { fn hit_shape(&self) -> HitShape; }   // 模拟坐标命中，不用像素 alpha
pub trait DebugPanel { fn title(&self) -> &str; fn draw(&mut self, ui: &mut egui::Ui, ctx: &DebugCtx); }
```

**M2 帧契约单一数据源 + revision** — 方案：用宏/derive 从一份字段表生成 `FrameDelta` 的序列化、typed-array 布局、`transfer` 清单与脏位；`revision` 在每个写入口递增（`set_tile`/`spawn`/`destroy`/`move`）；`WorldMirror` 只读。参考：`01-ashfolk` 的“三处手工同步漏一处即 detached buffer”教训；`12-mindustry` `@SyncField` 生成；`24-alien` 三层数据模型。工作量 3–5 人日；风险中（宏/代码生成）。
**M3 `wb_render::pixel_camera` + `DisplayClock` + 渲染节流** — 方案：移植 `bevy_pixel_camera` 的 `pixel_zoom.rs`（~150 行）改为 `scale=1/zoom`，加相机/实体像素吸附、`WindowResolution::with_scale_factor_override(1.0)` 选项、模式 B（480×270 RT）；`DisplayClock` 资源；`UpdateDraw` 或 Bevy 调度按 `RenderHz`（默认 30，可调 15/60）节流。参考：`ext-research` §2.1–2.5；`02-gaia-maker` 的 7/15/30 与半像素对齐；`06` 的相机 `UpdateRate`。工作量 3–5 人日；风险低。
**M4 分块瓦片 mesh + autotile + 脏块预算** — 方案：32×32 或 64×64 chunk；33×33 顶点 + 顶点色（四邻基色平均）+ `ground`/`water` 共享顶点缓冲、水面子索引；3×3 角块 5 型（每生境 6×8 图集）或 4-bit 角掩码 16 变体；`DirtyChunkQueue` 每帧 2 ms/单块 0.25 ms/最多 8 块；主线程上传。参考：`02-gaia-maker:src/draw.rs:532-544`；`art-baseline` ART-11（416 帧 vs 1300 帧）；`ext-research` §3.2/§4.6。工作量 5–8 人日；风险中（接缝/水陆边界/预算）。
**M5 精灵池 + 排序 + 图集 + LOD 表示切换** — 方案：先用 Bevy 内置 `Sprite`（EV-P23 显示 20k 未达 B4 → 按实测阈值决定自研 48 B 批次或 LOD 压到 2–5k，【原型实测·开发机】[原型未迁移]）；所有实体共用 `atlas_entities`；排序键按 P3（内置路径映射 z 带 ≤100）；LOD 三档（4/16 px/格 + 滞回 3.2/12.8；M-13 已裁：阈值/截图基线以蓝图 10 章 §4.3/§9.3 为唯一来源）：远景 1024²→512² 缩略图 + 4×4 聚合块，中景 4×4 chunk 合并网格 + 紧凑精灵，近景全细节；`AggCell` 可展开、人数和守恒；实体池只映射当前档位。参考：`01-ashfolk` `PatchGrid`/`VegetationChunks`/`PeopleView`；`25-fmg` `ViewportLayers`；`art-baseline` §1.6。工作量 6–10 人日；风险中。
**M6 2D 光照/昼夜/季节单 pass** — 方案：`lighting.wgsl`/`.wesl`（按锁定版本）：albedo+normal+shadow+sun+点光+季节+昼夜；`Rgba16Float` 输出再 tonemap；桌面 SSBO、WebGL2 UBO；low 档斜切阴影，high 档可选半分辨率 shadow buffer/SDF；不做逐墙遮挡；L0–L5 才叠季节色。参考：`ext-research` §4.1–4.3、RD-15/16；`05-stella-dei` 的 pass 顺序与 `terrain.fs`；`art-baseline` 四时段/季节表（先修自洽）。工作量 6–10 人日；风险中高（法线来源/性能）。
**M7 玩家 UI（`bevy_ui`）+ 中文像素字体 + 图标注册表** — 方案：主题资源（9 色令牌/圆角/间距）+ 8 px 栅格；字体 Fusion Pixel 12/24（`FontSmoothing::None`）+ Noto Sans SC 13/16；图标 32×32（28×28 内容）由 `toolbar.ron`/`species.ron`/`biomes.ron` 并集派生，CI 四道门；面板：顶栏（时间控制/速度/神力分类）、右侧检查器/观察器、底部编年史/通知、小地图；UI 命中优先于地图工具。参考：`ext-research` §6、RD-10–14/21；`art-baseline` §1.5；`02-gaia-maker` `OccupiedScreenSpace` 思路；`33-zhulu-rebuild` 可解释卡片。工作量 8–12 人日；风险中（字体图集/DPI/六视口）。
**M8 神力命令管线 + `powers.ron` + 预览/回执/撤销** — 方案：按 `research-weather` §4 的 `PowerOp`/`Receipt`/`RefuseReason`/`PowerDef`；`resolve` 纯函数供预览与执行；`apply` 唯一写入；冷却/限额/信仰成本按 tick；`History` 快照根（只撤销玩家命令）；`Aim::Drag` 每 tick 采样；数据条目含 `icon` 名（进注册表测试）。参考：`02-gaia-maker` `CursorAction`；`32` `PowerDelegateSelector`（外部桥映射）；`20-powder-toy` `SimTool`；`19-citybound` `Gesture→Plan→diff`（编辑计划可借用）。工作量 6–10 人日；风险中（撤销与持续灾害的交互）。
**M9 调试工具集（P0 最小集）** — 方案：
- F3 调试叠加：FPS/帧时分布、实体数、tick/倍速、相机/缩放/LOD 档、内存/图集/实例数、选中实体组件摘要；
- 数据视图/覆盖层：高度/温度/降雨/肥力/生物量/人口/政体/文化 + 单点读数面板（参考 `05` F3 17 项、`03` `InfoPanel`、`04` 44 模式）；
- 时间控制：暂停/单步/1–100× 速度（不依赖 `Time<Real>`）；
- DevConsole：类型化命令（`spawn`/`power`/`set_tile`/`goto`/`speed`/`time`/`inspect`/`save`/`load`/`shot`），`help` 由签名生成；
- 实体检查器：选中对象的一生（位置/需求/工作/关系/事件）；
- 事件日志/编年史界面：append-only 事件表 + 筛选；
- `--play` 脚本化 UI 回放 + 截图；`--headless` 基准。
参考：`15-ss14-docs` Toolshed/VV；`06-rim-rs` `--play`；`11-porcupine-fork` DevConsole/PerformanceHUD；`05` F3；`33` 事故注释。工作量 8–12 人日（分阶段）；风险低中。
**M10 截图回归 + 像素断言 + 基准 CI** — 方案：`wb_tools::shot` 固定种子/dt/相机/zoom/`display_time`/光照相位/画质档/关闭粒子；三次逐像素一致；断言静止相位/步态相位/吸附/渗色；`wb_headless bench` 输出 `bench.json`（B1–B12 子集）；CI 冒烟 B1/B4(5k)/B10。参考：`ext-research` §9.4–9.7；`26-worldengine` blessed；`25-fmg` benchmark；`13-widelands` 无头回归。工作量 3–5 人日；风险中（GPU 驱动差异）。

### Should（P1–P2，显著提升上限）

**S1 语义下行 + 客户端程序化几何（建筑/道路/聚落）** — 服务端/模拟只发 `Lot+Style+住户 ID`，视图用共享规则树（YAML/RON 热重载）现场生成网格；规则版本进 `data_hash`。参考：`19-citybound` `cb_browser_ui/src/land_use_browser/mod.rs:76`、`architecture/language.rs:13-78`；`15-ss14-docs` Appearance/Visualizer。工作量 5–8 人日；风险中（规则树调试）。
**S2 覆盖层 LUT + 颜色缓存** — 每格取样函数 + 64/256 色 LUT 纹理 + revision/5 s 节流；静态层仅脏时重烘；小地图 176 px 地形 1 s/覆盖层 100 ms。参考：`11` OverlayMap；`02` 64 级材质；`04` 颜色缓存；`01` 小地图节流。工作量 3–4 人日；风险低。
**S3 无状态着色器粒子 + 天气叠加** — 雨/雪/雾/烟/火/浪花由 `display_time` 与视图哈希解析；`fx_events` 触发一次性爆发；高倍率按 `AnimLod` 降帧；装饰特效可选 hanabi。参考：`ext-research` RD-18；`01` 云/天气；`04` 天气着色器；`25` battle-weather。工作量 3–5 人日；风险低中。
**S4 世界规则/内容热重载（dev）** — RON 参数/规则/建筑规则文件监听 + `reload` 命令；版本/内容哈希写入存档；发布构建关闭。参考：`19-citybound` YAML 热重载广播；`04` F9/F12 热重载；`31` `[Hotfixable]` 的教训（只换纯函数/方法体，状态迁移显式）。工作量 3–5 人日；风险中。
**S5 外部控制/调试 API（MCP 式）** — 工具面固定（发现/动作/读/控制/时间/截图），内容由注册表发现；主线程有界队列（每帧 32 动作/32 job、排队 deadline 与执行超时分离、阻塞 I/O 离帧）；错误码 + `did_you_mean`；权限位掩码 + 回合门（可选）。参考：`32-worldbox-mcp`（`MainThreadDispatcher.cs:42-70`、`PowerDelegateSelector.cs:45-75`、`AssetSuggester.cs:12-78`）；`24-alien` MCP 76 工具。工作量 5–8 人日；风险中。
**S6 音频总线与语音上限** — 4 条总线（ambience/effects/interface/music）、24 voices 抢占、随机音高 ±0.05、按 80 m 桶限发射器、音频时钟用真实时间不随倍率变调。参考：`01-ashfolk` `sound-engine.ts:6-16,81-118`；`ext-research` §7（`bevy_kira_audio` 需关 `audio` feature）。工作量 2–3 人日；风险低。
**S7 可访问性/DPI/六视口测试** — 六视口（1440×900/1024×768/760×1024/390×844/320×640/740×360）+ `UiScale` 断点 + WCAG 对比度（正文 ≥4.5:1、图标 ≥3:1）+ 色盲模拟。参考：`ext-research` §6.6/RD-21；`art-tools` AT-14/16。工作量 2–3 人日；风险低。

### Nice（P2+，按需）

**N1 法线贴图 + SDF 阴影 high 档** — 为地形/建筑生成法线（Sobel 高度图），high 档用 SDF raymarch 48 步；预算与原型 B7 联动。参考：`ext-research` §4.1–4.2；`bevy_light_2d` 公式。工作量 4–6 人日；风险中高。
**N2 GPU 视觉流体/粒子层（可选独立模式）** — 接口每格 4 B `Wind`（`21-sandspiel`）；WebGPU compute + 整数纹理 + 乒乓 FBO；仅视觉，不回写权威；独立小游戏模式可做落沙 BCA。参考：`21-sandspiel` `DEEP_DIVE_FLUID.md`；`22-sands-of-rust`；`24-alien` 零拷贝（仅同 GPU 特例）。工作量 8–15 人日；风险高。
**N3 3D 球体/星球视图** — 作为数据视图的一种（`03-worlds` 平面 RawImage + 3D 球体；`04` 球面相机；`w01` 3D 球形渲染）；先图后渲染（`37-procgen-links` 跨面朝向）。工作量 8–12 人日；风险中。
**N4 回放观看器（命令日志 + 相机路径 + 时间轴）** — 回放=初始快照+命令日志+周期 StateHash（专题 12）；观看器支持暂停/单步/跳转/相机书签；参考 `13-widelands` 回放、`06` `--play`、`24` `RecorderWindow`。工作量 5–8 人日；风险中。
**N5 游戏内文档/图鉴/Thriveopedia 式帮助** — Markdown 资源 + 目录索引 + F1 打开；参考 `24-alien` 内置 24 篇文档、`23-thrive` Thriveopedia。工作量 2–4 人日；风险低。

### 渲染预算与调试工具清单（汇总）

- **预算**：见 P8 表；另设低配档（纹理 2048²、点光 ≤82、粒子关闭/减半、LOD 更早进入、`UiScale` 0.75）与 Web 档（`downlevel_webgl2_defaults`：2D 纹理 2048、UBO 16 KiB）。
- **调试工具清单**：F3 叠加（帧时/实体/tick/相机/LOD/内存/图集/实例数）；数据视图与单点读数；时间控制（暂停/单步/1–100×）；DevConsole（类型化命令 + `help`）；实体/格子/政体检查器；事件日志/编年史；覆盖层开关与图例；调试绘制（路径/区域/选中环/碰撞盒/`HitShape`）；`--play` 脚本化 UI 回放；截图与像素断言；`--headless` 基准；存档/读档与版本迁移冒烟；规则热重载（dev）；可选 MCP/外部控制面。

## 证据锚点汇总

> 格式 `project_id:path:line` + 符号/要点；标 ✓ 的已在 `repos/<id>` 回读确认，标 ○ 的取自 `reports/<id>/REPORT.md`/`SUMMARY.md`/`DEEP_DIVE_*.md` 的已核对锚点（未逐行回读 `repos/`，或为外部文档/调研）。

**渲染与模拟解耦 / 帧契约**

1. ✓ `06-rim-rs:crates/rimworld_app/src/view.rs:141-152` — `sync_pawns` 只读 `sim.0.pawn(id).visual_position()` 写 `Transform`。
2. ✓ `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42` — `UpdateRate::from_root_size` 按相机可见高度分 `Closest/Close/Middle/Far/Furthest`（视野内 1–5 tick、视野外 15 tick 的逻辑 LOD）。
3. ○ `06-rim-rs:crates/rimworld_app/src/main.rs:116,235-241` — `Time::<Fixed>::from_hz(60)` + 按 `SimSpeed` 循环 tick。
4. ○ `06-rim-rs:crates/rimworld_app/src/script.rs:1-60` — `--play` 脚本化 UI 回放（`key/hover/click/drag/tick/shot` 等）。
5. ✓ `23-thrive:src/general/base_stage/WorldSimulation.cs:183-200` — `ProcessLogic` 用 `accumulatedLogicTime += delta * WorldTimeScale` 固定步累加。
6. ✓ `23-thrive:src/engine/common_systems/SpatialAttachSystem.cs:43-70` — `BeforeUpdate` 清 `Marked`、`AfterUpdate` 对未标记 `SpatialInstance` `QueueFree()`（表现节点标记-清扫）。
7. ○ `23-thrive:src/microbe_stage/MicrobeWorldSimulation.generated.cs:11-37,675-702` — 属性声明生成 `SimpleBarrier(2)` 时间槽与 Before/Update/After。
8. ✓ `01-ashfolk:src/game/world-mirror.ts:114-125` — `WorldMirror` 字段（ground/surface/terrain/vegetation/变更追踪器）；渲染侧只读镜像。
9. ○ `01-ashfolk:src/workers/simulation-worker-api.ts:20-25,70-105` — `advance(realSeconds, commands, commandTimes)` 四方法门面、transfer 清单与单在途背压。
10. ○ `01-ashfolk:src/game/frame-pacer.ts:1-40`、`src/game/resolution-governor.ts:1-70` — 帧节流（失焦 30/空闲 60）与动态分辨率（>22 ms 稳定 1.5 s 像素比×0.85）。
11. ✓ `19-citybound:cb_browser_ui/src/lib.rs:66-90` — 浏览器 WASM 注册 `planning_browser/transport_browser/land_use_browser/...` 为 kay 节点，共享 `cb_simulation`。
12. ○ `19-citybound:cb_browser_ui/src/land_use_browser/mod.rs:76`、`cb_simulation/src/land_use/ui/mod.rs:7-26` — 服务端只发 `on_building_constructed(id, lot, households, style)`，客户端 `build_building` 生成几何。
13. ✓ `24-alien:source/Engine/Interface/GeometryBuffers.h:26-50` — `ObjectVertexData{pos,color,state(bit0-7 cellType,bit8-15 objectType,bit16 isolated),highlight,activity,digestion,food}`；只读提取缓冲。
14. ✓ `24-alien:source/Rendering/Impl/VulkanContext.cpp:36-40` — 外部内存句柄类型（Win32 `OPAQUE_WIN32_BIT` / FD `OPAQUE_FD_BIT`）。
15. ✓ `20-powder-toy:src/simulation/Simulation.h:86-116`（`DEEP_DIVE_physics_air_threads.md:53`）— `RenderableSimulation` 只读切片（场/粒子/pmap/photons），渲染线程按活前缀拷贝。
16. ○ `05-stella-dei:src/simulation/planet.zig:243-248,381-397` — `Planet.generate` 内直接调用 GL（无法无头的反例）。
17. ○ `12-mindustry:core/src/mindustry/core/NetClient.java:523-655,760-790`、`EntityIO.java:131-231` — 快照字段 `_TARGET_/_LAST_` 与 `interpolate()`，`alpha=min(dt/spacing,2)`。

**像素完美 / 相机 / 排序 / 合批**

18. ✓ `02-gaia-maker:src/screen.rs:243-252` — `camera_scale_num` 4 档映射 1.5/1.0/0.75/0.5。
19. ○ `02-gaia-maker:src/screen.rs:569-585` — `scale=1.0` 时按奇偶窗口做半像素对齐防糊。
20. ✓ `13-widelands:src/graphic/render_queue.h:129-160` — `Item{program_id,z_value,key:u64,blend_mode,逻辑 union}`，注释“缓存友好、非 OOP”。
21. ○ `ext-research-rendering-animation.md:134-146,171-187` — Bevy `SpriteInstance` 80 B、按 z 排序（`radsort`）、同图集合批；20k×16×24=7.68M px≈3.7×1080p。
22. ○ `ext-research-rendering-animation.md:90-127` — `ScalingMode`/`projection.scale=1/k`、官方 `pixel_grid_snap` 双相机、`bevy_pixel_camera` 停更于 0.13、移植 `pixel_zoom.rs` 约 150 行。
23. ○ `ext-research-rendering-animation.md:105-109` — `ImagePlugin::default_nearest()`（默认是 linear）、`FontSmoothing::None` 自动 nearest、图集 gutter。
24. ✓ `12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58` — `chunksize=30`、`ChunkMesh[][][] cache` + `dirty`、`maxSprites=chunksize*chunksize*9`。
25. ✓ `12-mindustry:core/src/mindustry/world/Tile.java:240-260` — `setBlock` 先 `recache/recacheWall`、`preChanged()`、`changeBuild`（单一写入口 + 双事件）。
26. ○ `01-ashfolk:src/rendering/terrain/patch-grid.ts:123-185`、`terrain-view.ts:27-98` — 每档细节一份 `InstancedBufferGeometry`，仅层级变化重填；地形/水面共用 `patchLevels`。
27. ○ `01-ashfolk:src/rendering/agents/people-view.ts:57-61`、`vegetation-chunks.ts:25-111` — 角色距离档 `[70,120,420]×FIGURE_SCALE`；植被 `CHUNK_CELLS=16`、远档稀疏 `1/3`。

**瓦片 / 覆盖层 / 数据视图**

28. ✓ `02-gaia-maker:src/draw.rs:109-118` — `update_layered_tex_map` 仅在 `update_draw.need_update || planet.is_changed()` 时重建。
29. ✓ `02-gaia-maker:src/draw.rs:532-544` — `corner_idx` 由三角色连通性映射 5 种角块索引。
30. ✓ `02-gaia-maker:src/overlay.rs:38-50` — `ColorMaterials::get(planet, p, OverlayLayerKind, params)` 预生成材质查表。
31. ○ `02-gaia-maker:src/ui/map.rs:240-380` — 小地图 3× 采样、10 图层、`Legend` 烘焙 64 级渐变；`map_img` 60 帧或脏时重算（`src/ui/map.rs:120-126`）。
32. ✓ `25-fantasy-map-generator:src/renderers/layers.ts:141-148,264-280` — `Layers.draw(ids)` 按 `mapLayers` 顺序即 z 序并 `performance.measure`；`ocean/landmass/texture/heightmap...` 注册。
33. ✓ `25-fantasy-map-generator:src/renderers/viewport/viewport-renderer.ts:58-80` — `ViewportRenderer` 带 `frameId/pending/materializedBounds` 的 rAF 合并视口物化。
34. ○ `25-fantasy-map-generator:src/renderers/performance.ts:8-12,53-61` — quality/balance/speed 三档（`geometricPrecision`/halo/continuous vs settled）。
35. ✓ `05-stella-dei:src/states/play.zig:986-1000` — F3 `debug_showMoreInfo`：Reload shaders 按钮 + 单点物理量面板（RH、温度、水汽、气压等）。
36. ✓ `05-stella-dei:src/shaders/terrain.fs:118-135` — `displayMode` 分支：普通 PBR（含选中高亮）与温度视图 `hsv2rgb(mix(cold,hot,...))`。
37. ○ `04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18`、`sote/game/game.lua:2332-2694` — 44 个地图模式 `new_map_mode(name,icon,desc,recalc,granularity,updates_type,...)`；`refresh_map_mode` 按粒度刷新。
38. ○ `04-songs-of-foss:sote/game/game.lua:421-491` — 每帧 1/30 秒、单帧最多 1/120 秒的帧预算与 `4^speed` 上限。
39. ✓ `20-powder-toy:src/graphics/Renderer.cpp:24-48` — `RenderSimulation` 固定顺序：引力线→墙→粒子→持久衰减→火焰→EMP→引力区→告示牌→引力透镜。
40. ○ `20-powder-toy:src/graphics/Renderer.cpp:1051-1133` — `draw_air` 用 `DISPLAY_AIRP/AIRV/AIRH/AIRC/AIRW` 填 4×4 粗格色块；显示与玩法共用同一粗格场。
41. ✓ `20-powder-toy:src/SimulationConfig.h:10-41` — `CELL=4`、`CELLS=153×96`、`RES=612×384`、`NPART=235,008`。
42. ✓ `21-sandspiel:crate/src/lib.rs:28-36` — `Cell{species: Species, ra: u8, rb: u8, clock: u8}`（4 B 同时是模拟/纹理/PNG）。
43. ✓ `21-sandspiel:js/render.js:74-85` — `pallette()` 用离屏 canvas 跑真实渲染器生成调色板（颜色唯一来源）。
44. ○ `21-sandspiel:js/glsl/sand.glsl:36-133` — 19 个物种的颜色规则（hue/sat/light 由 `ra/rb` 与噪声驱动）。
45. ○ `10-project-porcupine:Assets/Scripts/UI/Overlay/OverlayMap.cs:464-490` — `GenerateTexture()` 逐格 `valueAt` 取样并查调色板写 `Color[]`。
46. ✓ `11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300`（`reports/11-porcupine-fork/REPORT.md:471`）— 每 5 s 烘焙覆盖层纹理，`OverlayDescriptor` 原型 + Lua 函数。
47. ○ `03-worlds:Assets/Scripts/WorldEngine/Manager.cs:1139-1191,2624-2751` — 脏格增量更新 + 可观察更新类型过滤；4 层 `RawImage` 与 40+ `PlanetOverlay`。
48. ○ `08-dwarfcorp:DwarfCorp/World/Voxels/VoxelListPrimitive.cs:449-459,660-842` — 草边缘 fringe 与过渡纹理；`VoxelChunk.cs:105-127` 切片网格缓存。
49. ✓ `18-cataclysm-dda:src/level_cache.h:135-150` — `sight_revision/geometry_revision/field_revision/lightmap_revision/sun_revision` 多代版本号缓存。
50. ✓ `22-sands-of-rust:src/cell.rs:29-48` — `pack_rgba()` 用 `(idx+0.5)/len` 作为调色板 texel 中心；`color()` 与 `color_texture_bytes()` 由枚举驱动。

**光照 / 字体 / 图标 / 工具链**

51. ○ `ext-research-rendering-animation.md:195-209` — `bevy_light_2d` 三段 pass、衰减公式 `intensity·(1−s²)²/(1+falloff·s²)`、`MAX_POINT_LIGHTS=82`/`MAX_OCCLUDERS=128`/48 步、缺口（无法线/昼夜/季节）。
52. ○ `ext-research-rendering-animation.md:271-283,367-411` — `aseprite-loader` 0.4.2 解析 tags/slices/pivot；Fusion Pixel/Ark Pixel/Cubic 11/Zpix 许可对比；Noto OTF 实测大小；每个（字体,字号）一张图集。
53. ○ `art-baseline-research.md:30-90` — WorldBox 瓦片 8×8、单位 8–10 px、图标 28×28（48 色）、建筑 23–34 px、185 瓦片/71 基种、52 表型、116 特质、6 神力页签 350+ 行；LOD 与名牌 LOD；113 图标。
54. ○ `art-baseline-research.md:15,20,61-63` — 26 生境×16 角块=416 帧 vs 两两配对 1300 帧；截图基线避开 4/16 滞回；四时段表与阴影公式不一致。
55. ○ `ext-research-art-tools-assets.md:10-24` — Aseprite 许可/CLI、LibreSprite/Pixelorama 替代、itch 六种许可形态、LPC 697 行 CREDITS、AI 素材版权边界、300 种约 4,000–4,500 帧。
56. ○ `ext-research-rendering-animation.md:425-448` — 选型总表（首选/备选/不采用）与版本矩阵（0.18.1→0.20.1）。
57. ○ `ext-research-rendering-animation.md:452-542` — `prototype/render-demo` 规格、B1–B12 基准与退出标准、截图固定项。

**神力 / 调试 / 回放 / 外部控制**

58. ✓ `02-gaia-maker:src/screen.rs:33-45` — `CursorMode` 10 态（Normal/Demolition/Civilize/Build/TileEvent/SpawnAnimal/EditBiome/ChangeHeight/PlaceSettlement/CauseEvent）。
59. ○ `02-gaia-maker:src/action.rs:32-200`、`src/planet/mod.rs:154-167` — `CursorAction` 校验后改世界并调不推进周期的 `Planet::update`。
60. ✓ `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-75` — 纯函数矩阵：有半径优先 `ClickPowerBrushAction > ClickBrushAction`，无半径 `ClickAction > ClickPowerAction`。
61. ✓ `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-180` — `ctx.Require(ActionPermissions.InvokePower)`、`power_id/x/y` 必填校验。
62. ✓ `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-70` — `ConcurrentQueue`、`MaxActiveJobs=32`、`DefaultTimeout=30s` 排队 deadline。
63. ○ `32-worldbox-mcp:docs/game-api-notes.md:187-244` — `GodPower` 五委托 + `click_special_action` 不可驱动；`current_brush` 默认 `circ_5`、`circ_1..50`；无强度参数、每帧重触发。
64. ○ `synthesis/blueprint/research-weather-disaster-powers.md:774-1011` — `PowerOp`/`Receipt`/`RefuseReason`/`PowerDef` RON 草案、`resolve` 纯函数与 `apply_commands`、冷却/限额/撤销/回放验收（T-PW-01..10）。
65. ○ `01-ashfolk:src/simulation/powers/power-handler.ts:9-41`、`content/powers.ts:27-587` — `PowerHandler(target{seconds,strokeStartHeight,x,z}, parameters, services)` 与 zod 参数 schema 生成 UI。
66. ○ `20-powder-toy:src/simulation/simtools/`、`src/lua/LuaTools.cpp:304-311` — `SimTool` 函数指针表（`perform/performDrawLine/performDrag`），Lua 复用同一笔刷迭代器。
67. ○ `05-stella-dei:src/states/play.zig:87-99,616-653` — `GameTool` 7 工具枚举与处理逻辑；`w02` 记录 6 工具 + F5 五显示模式 + 太阳常数。
68. ○ `19-citybound:cb_planning/src/lib.rs:489-568,632-643,753-777` — `Gesture→Plan→PlanHistory→Project`、`PrototypeID::from_influences` 内容哈希、`actions_to→[Destruct,Morph,Construct]`。
69. ✓ `15-ss14-docs:src/en/robust-toolbox/toolshed.md:29-50` — Toolshed 子命令分组（`comp:get/has/add/rm/ensure`）与 `help` 由签名生成。
70. ○ `15-ss14-docs:src/en/general-development/tips/debugging-tools.md:11-24,76-84` — `vv`/`vvread/vvwrite/vvinvoke`、`csi/scsi`、`devwindow`、YAML Linter。
71. ○ `11-porcupine-fork:Assets/Scripts/UI/DevConsole.cs:990-1012` — 反射扫描 `[Command]/[Parser]` 注册调试命令；`PerformanceHUD` 原型分组。
72. ✓ `33-zhulu-rebuild:Scripts/Presentation/ViewModels/KingdomStateVm.cs:16-17,106-107` — `MainReason/DetailedFormula` 可解释字段由 ViewModel 填写。
73. ✓ `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2248-2250,2414-2436` — 100 ms 动作差分、30 s 全量 actor 记录周期、`PeriodicSnapshotSeconds=0f`（`MirrorManager.cs:159`）。
74. ✓ `35-dfhack:plugins/overlay.cpp:70-90` — `viewscreen_overlay<T>` 用 `DEFINE_VMETHOD_INTERPOSE` 注入 `logic/feed`，调用 Lua `update_viewscreen_widgets`。
75. ✓ `30-worldbox-llm:server.js:228-250` — `sanitizeState(state, prevState)` 根校验/嵌套 vs 扁平归一/继承旧值。
76. ○ `07-keeperrl:scripted_ui.h:27-70`、`window_view.cpp:50-104,1117-1134` — `ScriptedUI` 文本布局 + 回调；F10–F12 调试/作弊 `UserInputId`。
77. ○ `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Components/Appearance/AppearanceComponent.cs:20-43` — `AppearanceComponent` 只经 `SharedAppearanceSystem.SetData()` 写数据，`VisualizerSystem` 客户端重建外观。
78. ✓ `16-veloren:server/src/sys/entity_sync.rs:276-297` — 距离分档 `32/16/8/6/3/2/1` 帧与 `(tick+entity.id())` 错峰。
79. ○ `31-neomodloader:general/ui/tab/TabManager.cs:23-48`、`general/PowerButtonCreator.cs:282-296`、`utils/ModReloadUtils.cs:804-866,1070-1265` — 硬编码宿主 UI 路径与预制体名；`[Hotfixable]` IL 热重载。
80. ○ `36-df-structures:StructType.pm:43-102`、`StructFields.pm:667-793` — XML 结构 IDL 同时生成 `find(id)` 二分与 `struct_field_info[]` 调试/工具元数据。
81. ○ `26-worldengine:worldengine/drawing_functions.py:60-76`、`tests/draw_test.py:19-76` — 纯像素掩码绘制与 blessed 逐像素回归。
82. ○ `synthesis/blueprint/SHARED_CONTEXT.md:14-19` — 锁定 Rust 无引擎模拟内核 + Bevy 视图层、像素完美缩放/瓦片层/精灵动画/2D 光照/着色器。

## 覆盖缺口与置信度

**置信度总评**：高（核心机制与边界有 26 份 REPORT + 50 余条源码回读；蓝图渲染调研为 2026-12-17 一手版本/源码事实）；中（Bevy 0.20.1 的 20k 精灵/中文图集/光照实际帧时间、Fusion Pixel 字形覆盖、WebGL2 低配档）；低（WorldBox 内部渲染/UI 实现——仅第三方反编译笔记；部分项目的 UI 细节只读目录/摘要）。

**覆盖缺口**：
1. **`14-space-station-14` 客户端渲染/UI 未精读**：`Content.Client` 约 1,500 个文件只读入口与预测相关；本报告对 SS14 表现层的结论来自 `15-ss14-docs`/`w05` 文档与 `AppearanceComponent` 片段，未核验 `VisualizerSystem` 实际实现与 XAML 控件树性能。
2. **`16-veloren` 的 `voxygen` 渲染细节**：只读关键片段（`InterpBuffer`、距离分频、`RegionMap`），wgpu 渲染器管线/UI 未通读；`16` 的 LOD/同步结论可用于网络表现，不可直接当 2D 像素渲染参考。
3. **`17-project-alice` 的 GUI/渲染/字体**：报告自述“未逐文件精读”；本报告只引用其“函数指针表驱动 UI 场景”与无头仿真思想，证据强度弱。
4. **`09-goblin-camp`、`10-project-porcupine` 的 UI/渲染细节**：`09` 访问者渲染与 `10` 的 UI/对话框未逐行；本报告只取 `11-porcupine-fork` 的 `OverlayMap`/`DevConsole` 实测片段，且无法区分分叉新增与原版（`11` 本地单提交）。
5. **`32-worldbox-mcp` 真机验证只到 0.4.0**：0.5.0/0.6.0 仅静态证据；本报告引用的桥源码锚点已回读 `repos/`，但 `load_world`/`bytes_b64`/`IsWorldLoading` 等未真机验证；WorldBox 内部模型（5 委托、笔刷、`Config` 暂停三条件）为第三方反编译笔记（证据等级中）。
6. **`34-worldbox-multiplayer` 的带宽/延迟/1000+ 单位表现未实测**：作者注释中的 MB/s、落后数分钟为自述；本报告只引用其“分档差分/周期快照=0/视觉子集”设计教训。
7. **Bevy 0.20.1 实测空白**：项目群无 Bevy 0.20 项目（`02` 0.15、`06` 0.19）；0.20 的 `SpriteMaterial`/WESL/parley 文本栈结论来自 `ext-research-rendering-animation.md`（2026-12-17 抓取 crates.io/docs/源码）；20k 精灵、128 点光、中文字体图集的实际帧时间/内存必须由 `prototype/render-demo` B1–B12 实测（开放问题 2）。
8. **2D 法线贴图光照无项目先例**：`05-stella-dei` 是 3D PBR 球面，`02`/`01` 无瓦片法线光照，WorldBox 公开素材未发现法线通道（`art-baseline` §1.4 `[待验证]`）；本报告“自研单 pass 光照”为 `[综合推断]`（借用 `bevy_light_2d` 衰减与蓝图 10 §5 公式），观感与性能需原型验证。
9. **中文像素字体的字符覆盖/图集大小未实测**：Fusion Pixel 12/24 px 在 1024² 图集下张数、首次加载耗时、与 Noto 混排基线未测（`ext-research` 开放问题 3、8）；Ark Pixel 自述缺字。
10. **截图回归的 GPU 驱动差异**：同一代码在不同 GPU/驱动/缩放（125%/150% DPI）下 MAE 可能超 2/255；原型 B10/B11 需在目标硬件矩阵上跑。
11. **`03-worlds` 的 UI 细节**：`GuiManagerScript` 4210 行只读关键段（快捷键/速度档/信息面板/编辑器笔刷），其 UGUI 性能与 40+ 覆盖层切换开销未实测。
12. **`w04-widelands-site` 无 SUMMARY**：仅作 `13-widelands` 的二手补充，未用于本报告结论。
13. **`02-gaia-maker` 的 17 个 egui 面板只读主要面板**：`main_menu/saveload/stat(后半)/help(前半)/reports/debug_tools` 等 20 个非核心文件仅检索，egui 遮挡/字体细节以报告为准。
14. **`24-alien` GUI 细节未通读**：`AlienGui.cpp`（3,976 行）与多数 GUI 窗口未读；本报告只引用其 `GeometryBuffers.h`/`VulkanContext.cpp` 与 `DEEP_DIVE` 的渲染互操作结论。
15. **`30-worldbox-llm` 截图未看**：差分卡片/日志标签页结论来自 `public/index.html:590-666` 源码阅读。

**需后续核验的点**：① Bevy 0.20.1 下 `SpriteMaterial` 做受击闪白/调色板/昼夜 tint 的实际写法与性能；② `bevy_light_2d` 0.11 的 SDF 代码迁移到 0.20 的成本（其基于 `Core2d` 调度/WESL）；③ `TilemapChunk` 0.20 的朝向/镜像位是否满足水面/建筑需求；④ 中文字体在 12/24 px 下的图集张数与内存；⑤ 20k 可见实体在 480×270 RT 模式 vs 逐精灵整数缩放模式的 GPU/CPU 对比；⑥ `PowerOp` 撤销与持续灾害（火山/龙卷风/洪水）的 `History` 快照大小与 `world_hash` 字段清单；⑦ 语义下行程序化建筑规则树的调试/热重载体验（`19` 的 React/WASM 证据能否迁移到 Rust+Bevy）。

## 详实附录索引

**本报告内的小节索引**：
- 证据地图（§证据地图，覆盖 38 个项目/调研条目）；
- 算法与数据结构速查 P1–P8（三时钟插值、像素相机、排序键、脏块/LOD、光照合成、覆盖层 LUT、神力命令、帧预算表）；
- 选型决策树/矩阵（5 个场景 + 20 行矩阵）；
- 避坑清单 1–20；
- 行动项 Must M1–M10 / Should S1–S7 / Nice N1–N5（含 trait/struct 草案、渲染预算与调试工具清单）；
- 证据锚点汇总 1–82（✓=已回读 `repos/`，○=报告/调研已核对锚点）。

**引用的 `reports/` 配套文件（READING_LOG / ESSENCE / APPENDIX / DEEP_DIVE / notes）**：
- `reports/02-gaia-maker/DEEP_DIVE_bevy_ecs_patterns.md`（11 个 Bevy/大规模模拟模式与反模式；`DEEP_DIVE_climate_civ_engine.md`、`_part2.md`、`_part3.md`、`DEEP_DIVE_climate_civ_engine_SUMMARY.md`）；`reports/02-gaia-maker/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（5 篇）。
- `reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md`、`DEEP_DIVE_thinktrees_jobs_bevy_SUMMARY.md`、`PART_subsystems_driver_notes.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（6 篇）。
- `reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy.md`、`_SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（7 篇）。
- `reports/12-mindustry/DEEP_DIVE_netcode_entityc.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（6 篇）。
- `reports/01-ashfolk/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`；`reports/23-thrive/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`；`reports/24-alien/DEEP_DIVE_gpu_kernels_evolution.md`、`_SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（7 篇）。
- `reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md`、`_SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（6 篇）；`reports/20-powder-toy/DEEP_DIVE_physics_air_threads.md`、`_SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`。
- `reports/21-sandspiel/DEEP_DIVE_ELEMENTS.md`、`DEEP_DIVE_FLUID.md`、`DEEP_DIVE_PLATFORM.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（5 篇）。
- `reports/25-fantasy-map-generator/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`；`reports/05-stella-dei/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（4 篇）；`reports/19-citybound/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`；`reports/13-widelands/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`notes/`（7 篇）。
- 其余被引用的 `ESSENCE.md`/`APPENDIX.md`/`READING_LOG.md`/`notes/`：`03-worlds`、`04-songs-of-foss`、`07-keeperrl`、`08-dwarfcorp`、`09-goblin-camp`、`10-project-porcupine`、`11-porcupine-fork`、`14-space-station-14`、`15-ss14-docs`、`17-project-alice`、`18-cataclysm-dda`、`22-sands-of-rust`、`26-worldengine`、`30-worldbox-llm`、`31-neomodloader`、`33-zhulu-rebuild`、`34-worldbox-multiplayer`、`35-dfhack`、`36-df-structures`、`37-procgen-links`、`w01-gleba-itch`、`w02-stella-dei-itch`、`w05-ss14-docs-site`、`w06-modloader-wiki` 的 SUMMARY/REPORT 对应章节（本报告只读其 SUMMARY 与 REPORT 表现层/神力章节，未逐一读其全部 ESSENCE/APPENDIX，见各项目 `READING_LOG.md`）。

**引用的 `synthesis/blueprint/` 文档**：
- `synthesis/blueprint/ext-research-rendering-animation.md`（§0、§1、§2、§3、§4、§5、§6、§8、§9、§10 RD-01…RD-24、§11、§12）；
- `synthesis/blueprint/art-baseline-research.md`（§0、§1、§3.1–3.7、§6.2–6.4）；
- `synthesis/blueprint/ext-research-art-tools-assets.md`（§0、§1.3、§2、§3）；
- `synthesis/blueprint/research-weather-disaster-powers.md`（§4.1–4.9）；
- `synthesis/blueprint/SHARED_CONTEXT.md`（§1 已锁定方向、§5 裁决 A-01/A-02/A-03）；
- `synthesis/CONFLICT_PRESCAN.md`（G13、G05、C27、C31、Top 坑 #13/#24、Q11/Q20/Q27）；
- `synthesis/TERMINOLOGY_GLOSSARY.md`（T01–T03、T13、T34、T135–T146）。

**外部留档（由上述调研文档引用，本报告未重新抓取）**：`web_refs/ext-rendering/`（crates.io 元数据、Bevy 0.17–0.20 发布说明、迁移指南、wgpu limits、字体 README、Aseprite 规范）；`web_refs/ext-art/`（Aseprite/itch/Kenney/OGA/LPC/Steam 等 SOURCES 与原文）。
