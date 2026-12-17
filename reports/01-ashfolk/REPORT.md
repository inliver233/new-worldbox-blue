# 01-ashfolk 深度调研报告：Ashfolk

## 0. 元信息与仓库速览

- **项目 / 仓库 URL / 本地路径 / commit**：Ashfolk，`https://github.com/imsvidskiy/ashfolk`，本地 `repos/01-ashfolk`，commit `9c92bb860cb06cebd125a020bc0b5e2b01a5e56f`（2026-12-09，`chore: ignore local Claude settings (#373)`）。当前检出只有 1 个提交（`git log --oneline | wc -l` = 1），说明这是挤压后的快照，无法据此评估真实提交频率；版本号见 `package.json:4`（`"version": "0.15.0"`）。
- **规模**：任务给定 1282 个文件、约 96.4MB。排除 `.git` 后按扩展名统计：`.ts` 874、`.tsx` 116、`.webm` 129、`.webp` 104、`.md` 18、`.png` 10、`.mp4` 4。`src/` 占 99MB，体积几乎全是音频与贴图资源；`src` 下 TS/TSX 共约 14.5 万行，其中**非测试源码约 9.96 万行、测试约 4.52 万行**（370 个 `*.test.ts(x)` 文件，含 27 个 `.browser.test.ts`；`rg` 统计约 2089 个 `it/test`、518 个 `describe`）。
- **目录与代码行（非测试 / 测试）**：`simulation` 26,370 / 13,800；`rendering` 19,453 / 6,859；`models` 19,091 / 4,050；`generation` 9,681 / 5,373；`features` 8,308 / 6,058；`game` 4,161 / 3,514；`content` 3,450 / 593；`audio` 2,943 / 1,357；`world` 2,738 / 1,242；`app` 1,592 / 1,249；`design` 961 / 567；`shared` 561 / 297；`workers` 280 / 259。
- **许可证 / 维护状态**：代码 MIT（`LICENSE`），但 `README.md:114-115` 明确说明 `src/audio/sounds` 中的声音与音乐为 ElevenLabs 制作、保留所有权利，不随 MIT 授权——若复用音频需注意。维护活跃度从文档可见：`docs/roadmap.md:5` 写“Last reviewed at v0.10.0”，`DOCS-DELTA.md:5` 记录到 0.12.6，`package.json` 为 0.15.0，且存在 `.claude/` 自动化工作流（`AGENTS.md:37-45` 的 `/ship` 流程），属于活跃维护的独立项目。
- **一句话定位**：浏览器端（WebGPU）的浮岛上帝模拟器：按种子生成带河流、湖泊、瀑布、沼泽、生物群系、季节与雪的浮岛，玩家用“神力”塑形地形、播种森林、降雨/降雪/闪电/陨石/龙卷风/火山/黑洞，观察最多 10 个部落从 Wanderers 历经石器、新石器、铜器、青铜到铁器时代，包含采集、狩猎、农耕、建造、科技发现、迁徙分家与部落世仇袭击（`README.md:39-53`；`src/content/eras.ts:3-45`）。

## 1. 项目定位与架构总览

### 1.1 设计目标

从源码与设计文档可归纳出五条硬约束（`AGENTS.md:50-70`、`docs/plan.md:1-11`、`biome.jsonc:44-104`）：

1. **引擎不依赖 UI**：`src/audio`、`src/content`、`src/generation`、`src/game`、`src/models`、`src/rendering`、`src/shared`、`src/simulation`、`src/workers`、`src/world` 一律禁止导入 `react`、`react-dom`、`zustand`、`app/`、`design/`、`features/`。
2. **模拟不依赖渲染与主线程**：`content`、`generation`、`shared`、`simulation`、`workers`、`world` 禁止导入 `three`、`game/`、`models/`、`rendering/`。这条由 Biome 的 `noRestrictedImports` 强制（`biome.jsonc:69-103`）。
3. **生成与模拟对种子确定性**：随机只能来自 `RandomSource` 或 `hashToUnit`，禁止 `Math.random`（仅渲染特效与默认种子可用），并且“抽取顺序必须稳定”，因为测试用金种子钉住世界（`AGENTS.md:53-55`）。
4. **模拟整体运行在 Web Worker**，渲染与 HUD 读取其“帧”并回送命令；命令在 worker 边界用 zod 校验（`AGENTS.md:50-52`、`README.md:99`、`src/workers/simulation-worker.ts:1-4`）。
5. **大数组留在 typed array**：世界格子（640×640 起）不是对象数组，而是 `Float32Array`/`Uint8Array` 字段（`docs/plan.md:17-20`、`src/simulation/world/world-state.ts:61-70`）。

### 1.2 顶层模块图与职责表

```
┌──────────────────────────── 主线程（React HUD + WebGPU 渲染） ────────────────────────────┐
│ app/ (启动、加载、HUD 壳)   features/ (Zustand stores + React 面板)   design/ (设计系统)     │
│        │ sendCommand (zod 类型)                                     │                       │
│        ▼                                                             │                       │
│ game/ (GameSession, WorkerSimulationConnection, GameEngine, Camera, Input, Hands/Powers)      │
│        │  ▲ Comlink RPC + transferable 帧/快照                                               │
│        ▼  │                                                                                  │
│ game/world-mirror.ts ← WorldMirror（地形/植被/水/帧镜像）                                     │
│        │                                                                                     │
│        ▼                                                                                     │
│ rendering/ (WorldRenderer, terrain/water/vegetation/agents/effects/atmosphere, TSL+WebGPU)    │
│ models/ (程序化网格、骨骼、动画、LOD 几何)      audio/ (WebAudio 混音/发射器/音乐)             │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
                              ▲ InitialWorld / Frame（转移 ArrayBuffer）
┌──────────────────────────── Web Worker（纯模拟，无 DOM/无 three） ───────────────────────────┐
│ workers/simulation-worker-api.ts (API + transferables 清单)                                   │
│        ▼                                                                                     │
│ simulation/Simulation（总装：systems + 命令 + 笔刷 + 抓取 + 定时任务 + 快照）                  │
│  ├─ generation/ generateWorld(seed, options)  →  world/WorldState                             │
│  ├─ nature/ fire, surface, weather, calendar, environment, succession, vegetation-growth, embers │
│  ├─ society/ tribe-life, decisions, work-planner, jobs/*, construction, farming, buildings,    │
│  │           settlement, progress, rivalry/*                                                  │
│  ├─ fauna/ fauna, beast-instincts, habitat, fear                                              │
│  ├─ agents/ navigation, land-areas, movement, hops, crowding, hazards                         │
│  ├─ powers/ power-registry, element/great-elements/land/life, volcanoes, tornadoes, black-holes│
│  └─ world/ world-state, water-recomputation, terrain-editing, obstacles                       │
│ content/ (生物群系、季节、时代、科技、资源、植物、动物、建筑、地面、配方、神力、规则)              │
│ shared/ (xoroshiro 随机、数学/hashToUnit、simplex 噪声、MinHeap)                              │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

依赖方向严格单向：`shared → content → world → generation → simulation → workers`；渲染侧 `game → rendering → models`；UI 侧 `app → features → game`。`game/world-mirror.ts` 被 `rendering` 反向引用（`docs/plan.md:45-48` 自述 33 处），是文档承认的一处层泄漏。

### 1.3 一次典型运行控制流

1. `src/main.tsx:13-17` 挂载 `<App/>`；`app/app.tsx:36-54` 根据 `launch-store` 在 `StartScreen` 与 `GameScreen` 间切换，并连接声音与安装提示。
2. `app/engine-launcher.ts:119-180` 创建 canvas、异步加载 `GameEngine` 与 `open-session`（动态 `import` 拆包，`engine-launcher.ts:24-46`），新世界时用 `DEFAULT_GENERATION_OPTIONS + islandDimensions(size) + shape + seed` 组成 `WorldRequest`，旧存档时读取 IndexedDB（`engine-launcher.ts:74-96`）。
3. 主线程创建 `WorkerSimulationConnection`（`game/simulation-connection.ts:26-42`），worker 内 `createWorld` 执行 `Simulation.generate + populate`（`workers/simulation-worker-api.ts:46-52, 155-159`），`generateWorld` 按阶段回调进度（`generation/world-generator.ts:182-272`），生成完把 `InitialWorld` 中的 typed array 一次性 **transfer** 到主线程（`simulation-worker-api.ts:117-129`）。
4. 主线程 `WorldMirror` 接管初始数组（`game/world-mirror.ts:138-155`），`WorldRenderer` 构建场景并 `warmUp()`（`rendering/world-renderer.ts:309-319`）。此后每个动画帧：`GameEngine.#frame` 读取 `realSeconds` → `session.update(realSeconds)` → 若到点则 RPC `advance` → worker 内 `Simulation.advance` 推进若干 0.1 秒 tick 并 `FrameBuilder.build()` 产出 `SimulationFrame` → 以 transfer 返回 → `WorldMirror.apply(frame)` 增量写入数组 → `WorldRenderer.render()` 更新纹理/地形补丁/植被/角色/特效。
5. 玩家操作（神力、笔刷、抓取、暂停、倍速、天气、规则、选择等）由 UI 生成命令，经 `GameSession.send` 记录时间戳并进入连接的命令队列（`game/game-session.ts:111-130`），随下一次 `advance` 一起送入 worker；worker 端 `readCommand`（zod）解析后 `runCommand`（`simulation/simulation.ts:412-420`、`simulation/commands.ts:49-95`）。

### 1.4 全模块覆盖表

| 顶层模块 / 目录 | 规模（非测试行） | 职责 | 关键文件 | 精读程度 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|---|
| `src/shared` | 561 | 无依赖基础库 | `random.ts, math.ts, noise.ts, min-heap.ts, astronomy.ts, buffers.ts, growth.ts` | 全文（random/math/noise） | pure-rand xoroshiro128+ 随机、`hashToUnit` 正弦哈希、simplex 2D/3D、二叉堆 | 统一 `RandomSource` 接口（state/restore/derive）便于存档；避开 `Math.sin` 哈希的坑 |
| `src/content` | 3,450 | 纯数据目录与 zod 参数 schema | `powers.ts, buildings.ts, technologies.ts, eras.ts, plants.ts, crops.ts, animals.ts, grounds.ts, resources.ts, recipes.ts, world-rules.ts, weather.ts, deposits.ts, parameters.ts` | 全文（buildings/resources/recipes/technologies/eras/world-rules/animals/weather/eras）+ 检索（plants/grounds/powers 其余） | Type Object 目录；`Record<Id, Def>` 类型穷尽；schema 元数据驱动 UI；世界规则 5 组 21 参数（20 乘数 + 1 百分比） | 数据驱动、参数元数据同源；`Record` 保证新增枚举不漏项 |
| `src/world` | 2,738 | 网格、地形采样、水规则、植被存储、变更追踪、岛形 | `world-grid.ts, terrain-data.ts, vegetation-store.ts, water.ts, change-tracking.ts, cell-set.ts, coast.ts, footing.ts, terrain-sampling.ts, brooks.ts, crossings.ts, island-shape.ts` | 全文（world-grid/terrain-data/change-tracking/cell-set/coast/footing/vegetation-store 头部与方法）+ 检索（water/brooks/crossings） | 10m 格 640²；typed array 通道；SoA 植被 + 格链表 + 空闲栈；行/区域变更追踪；统一 `hasWater` 规则 | SoA 存储与增量 patch；单格水规则作为全项目共识 |
| `src/generation` | 9,681 | 种子化世界生成 | `world-generator.ts, island-layout.ts, relief.ts, erosion.ts, drainage.ts, hydrology.ts, river-carving.ts, springs.ts, river-spacing.ts, crossings.ts, climate.ts, wetlands.ts, vegetation.ts, monuments.ts, deposits.ts, generation-fingerprint.ts` | 全文（world-generator/erosion 头部/island-layout 头部/drainage 头部/climate 头部/hydrology 头部/generation-options/generation-fingerprint/vegetation 头部）；其余检索 | 6 套布局原型 → 噪声浮雕 → 24/72 次坡度松弛 → 多尺度液滴侵蚀 → 填洼/汇流/河湖 → 气候群系 → 植被哈希撒布 → 桥/遗迹/矿 → 指纹 | 生成管线阶段化、进度回调、指纹守卫；用 `hashToUnit` 做无状态撒布 |
| `src/simulation`（总装） | 969（`simulation.ts`） | 系统总装与时间调度 | `simulation.ts, frame.ts, frame-builder.ts, frame-packing.ts, commands.ts, command-handlers.ts, saved-world.ts, saved-resources.ts, inspection.ts, chronicle.ts, effects.ts, identifiers.ts, tick.ts` | 全文（simulation/frame/frame-builder/saved-world/saved-resources 前 80/commands/chronicle/effects 头部/identifiers/tick）；frame-packing 前 160 | 0.1s tick、墙钟/游戏钟分离、命令时间戳、快照/恢复、增量帧打包、稀疏存档 | 时间调度与存档一致性的核心参考 |
| `simulation/nature` | —（并入 simulation） | 火、地表、天气、日历、演替、植被生长、余烬 | `fire.ts, surface.ts, weather.ts, calendar.ts, environment.ts, succession.ts, vegetation-growth.ts, embers.ts, nursery.ts` | 全文（除 nursery） | `CellSet` 活跃火/受热；风/坡度传热；行切片地表；顶极群落哈希；恢复预算；天气缓动与闪电 | 活跃集 + 时间切片 + 确定性演替 |
| `simulation/society` | —（并入） | 部落、人、需求、工作、建筑、农田、住所、仓储、制作、迁徙分家、世仇 | `society.ts, decisions.ts, needs.ts, person.ts, tribe.ts, tribe-life.ts, progress.ts, construction.ts, camp-plan.ts, farming.ts, stock.ts, workshops.ts, housing.ts, settlement.ts, work-planner.ts, work-needs.ts, era-work.ts, jobs/*.ts, rivalry/*.ts` | 全文（多数核心文件）；`rivalry/raid-campaigns/relations` 全文；`raid-phases/peace/land-friction` 未读 | 加权随机工作选择、Job 状态机、打断规则、建筑规划器、科技双门槛、出生/迁徙/分家、关系-袭击-结算 | 低代码量高可读性的“轻 AI + 数据驱动社会”范本 |
| `simulation/agents` | —（并入） | 导航、区域图寻路、移动、跳跃、涉水、群集分离、危险区 | `navigation.ts, land-areas.ts, movement.ts, brook-hops.ts, hops.ts, crowding.ts, hazards.ts, walkable-ground.ts` | 全文（navigation/land-areas/movement）；其余检索 | 40m 区域图 A* + 格内 A* + LOS 拉直；steering 七向偏转；岸边 BFS；障碍缓存 | 分层寻路可直接移植；纯函数 steering 易测 |
| `simulation/fauna` | —（并入） | 动物群、群猎本能、栖息地、恐惧 | `fauna.ts, beast-instincts.ts, habitat.ts, fear.ts` | 前 180 行 + 方法索引（fauna）、前 120 行（beast-instincts） | 群/群目标随机换点、吃草/逃跑/繁殖/扩散、狼群猎杀、威胁感知 | 与人类共享 mover/导航；群行为用少量参数涌现 |
| `simulation/powers` | —（并入） | 神力与灾害 | `power-registry.ts, power-handler.ts, element-powers.ts, great-elements.ts, land-powers.ts, life-powers.ts, lightning.ts, explosions.ts, tornadoes.ts, volcanoes.ts, black-holes.ts, falling-bombs.ts, earthquakes.ts` | 全文（registry/handler/lightning）；头部（element/land/tornadoes/volcanoes/explosions/black-holes/falling-bombs） | 29 神力统一处理器签名；即时/笔刷/跨 tick 实体；地形编辑原语；EffectLog | 统一入口 + 参数 schema；灾害状态机存档 |
| `simulation/hand`、`simulation/world` | —（并入） | 抓取、地形编辑、水位重算、障碍 | `hand/grab-handlers.ts, grab-target.ts, world/world-state.ts, world/water-recomputation.ts, world/terrain-editing.ts, world/obstacles.ts, world/sparse-values.ts` | 全文（world-state/water-recomputation）；头部（terrain-editing/obstacles） | 槽位占用常量；稀疏差分；静默去抖后全图重算水文；湖面缓升 | 地形可编辑 + 物理一致的水文闭环 |
| `src/workers` | 280 | 模拟 worker 门面与草图 | `simulation-worker.ts, simulation-worker-api.ts, island-sketch.ts` | 全文（前两者） | Comlink `expose`；4 方法 API；transferables 清单 | 极简 worker 边界；transfer 列表集中管理 |
| `src/game` | 4,161 | 会话、连接、主循环、相机、输入、工具 | `game-session.ts, simulation-connection.ts, game-engine.ts, world-mirror.ts, frame-pacer.ts, resolution-governor.ts, camera/god-camera.ts, input/*, tools/*, open-session.ts` | 全文（session/connection/engine/mirror/pacer/governor/open-session）；其余检索/头部 | 单在途 RPC；命令批与时间戳；镜像增量应用；帧节流；动态分辨率 | 主线程侧的全部工程范式 |
| `src/rendering` | 19,453 | WebGPU 渲染器与各视图 | `world-renderer.ts, world-changes.ts, view-input.ts, render-quality.ts, terrain/*, water/*, vegetation/*, agents/*, structures/*, effects/*, atmosphere/*` | 全文（world-renderer/world-changes/view-input/render-quality/patch-grid）；部分头部（terrain-view/water-contours/vegetation-chunks/people-view） | 镜像驱动渲染；地形/水面共享 patch LOD；植被块桶+稀疏；角色距离档；TSL 材质；动态画质 | LOD 与增量更新；渲染层不读模拟 |
| `src/models` | 19,091 | 程序化网格、骨骼、动画、LOD 几何 | `plants/tree-mesher.ts, tree-species.ts, people/human-clips.ts, human-model.ts, rig/*, mesh/*, structures/*, animals/*, clouds.ts` | 部分头部（tree-mesher/human-clips） | 无资产程序化建模；按 `PlantDetailLevel` 生成多档网格；关节关键帧 + 程序步态；调色板实例化 | 小团队零资产路线；程序动画 |
| `src/audio` | 2,943 | WebAudio 音效/环境/音乐 | `sound-engine.ts, sound-catalog.ts, world-sounds.ts, ambience.ts, disaster-sounds.ts, emitter.ts, voices.ts, music-player.ts` | 头部（sound-engine/world-sounds） | 单 AudioContext 四总线；24 声部抢占；3D 声像与衰减；发射器分桶；WebM 缓存 | 声部上限 + 空间化；注意其音频版权不可复用 |
| `src/features` | 8,308 | React 功能面板与 Zustand stores | `world/world-store.ts, powers/*, inspector/*, journal/*, saves/*, time/*, minimap/*, settings/*, guide/*, labels/*, filming/*` | 代表性文件（world-store/time-controls/save-database 前 160/saves-store/world-saver/land-changed-dialog/minimap/guide 头部） | 小 store + `connect*` 订阅帧；125ms 节流；通知过期；存档 store 状态机 | HUD 与引擎解耦方式；`connectWorldStore(feed)` 模式 |
| `src/app` | 1,592 | 应用壳、启动器、加载、菜单 | `app.tsx, engine-launcher.ts, loading-screen.tsx, hud.tsx, launch-store.ts, launch-options.ts` | 全文（app.tsx/engine-launcher 前 180）；其余头部 | 动态 import 拆包；生成与引擎并行；URL 参数启动；设置持久化 | 启动体验与代码拆分 |
| `src/design` | 961 | 无业务设计系统 | `island.tsx, game-icon.tsx, game-icon-sources.ts, buttons.tsx, range-field.tsx, ...` | 检索 | 纸质感面板、图标映射、控件 | 仅作 UI 参考 |
| `tests/` | 4,000+（含 spec/scenes） | Playwright 端到端、截图场景、金场景脚本 | `tests/scenes.ts, shoot-scenes.ts, desktop.spec.ts, island.spec.ts, phone.spec.ts, start.spec.ts, chromium.ts` | 目录与配置（未逐条读用例） | 系统 Chrome GPU 无头截图；三尺寸对比；场景 URL 参数 | 视觉回归与复现场景 URL |
| `scripts/`、`worker/`、`docs/` | 小 | 声音编码脚本、Cloudflare Worker、设计文档 | `scripts/encode-sounds.ts`、`worker/index.ts`、`docs/plan.md`、`docs/roadmap.md`、`DOCS-DELTA.md`、`AGENTS.md`、`CONTRIBUTING.md` | 文档全文（plan 前 200 行/roadmap 前 150/DOCS-DELTA 全文/AGENTS 全文） | 站点重定向与部署；架构蓝图与路线图 | 设计文档本身是重要“决策化石” |

（注：“精读程度”中“全文”指用 Read/终端分段读取了该文件全部行；“头部”指只读了前 N 行定义与常量；“检索”指 `rg` 定位符号与行号，未通读。）

## 2. 核心模拟循环与时间调度

### 2.1 固定步长与倍速

- 模拟基本步长 `TICK_SECONDS = 0.1`（10Hz），可选倍速 `SIMULATION_SPEEDS = [1, 2, 4, 8, 16]`（`src/simulation/tick.ts:1-3`）。也就是说 16× 时游戏时间以 160 tick/秒推进，日历一天默认 240 游戏秒（`content` 侧无，见 `simulation/nature/calendar.ts:4` `DEFAULT_DAY_SECONDS = 240`），一个游戏日 = 2400 tick。
- 主线程不直接决定 tick 数。`GameSession.update(realSeconds)` 累加 `#pendingSeconds`，仅在满足 `#isAdvanceDue()` 时发起一次 `advance`（`game/game-session.ts:147-164`）：条件是可推进的命令存在、帧 `hasRealTimeWork` 为真、静默已满 1 秒（`LONGEST_QUIET_SECONDS = 1`），或 `frame.secondsSinceTick + pendingSeconds * frame.speed >= TICK_SECONDS`（`game-session.ts:214-229`）。`hasRealTimeWork` 来自 worker：存在笔刷/定时任务/待结算水位/观察不到的高度编辑（`simulation/simulation.ts:268-278`）。因此**暂停且无实时工作时主线程不会发 RPC**，节省开销。
- 同时只允许一个在途 `advance`（`#request !== null` 时直接返回，`game-session.ts:154`），形成天然背压；返回后 `finally` 清空 `#request`（`game-session.ts:231-241`）。
- 主线程 `GameEngine.#frame` 把帧间隔 clamp 到 `[0, 0.1]` 秒（`game-engine.ts:27, 337`），避免切后台或卡顿后一次补出巨量模拟时间。

### 2.2 Worker 内 `advance`：带时间戳命令与时钟拆分

`Simulation.advance(realSeconds, commands, commandTimes)`（`src/simulation/simulation.ts:578-614`）是时间调度的核心：

- 墙钟预算与“游戏钟”预算各自上限 `MAXIMUM_REAL_SECONDS = 0.25`（`simulation.ts:45, 584-585`）；每个 tick 循环上限 `MAXIMUM_TICKS_PER_ADVANCE = 40`（`simulation.ts:46, 652`）。
- 按 `commandTimes` 把这一帧切成若干区间：命令到达时刻之前的真实时间先推进时钟，再 `execute(command)`，然后继续。这样“在 16× 下点了暂停/改倍速/放神力”能落在正确时间点，而不是整帧同一状态（这也是 `DOCS-DELTA.md:16` 记录的 0.12.2 修复：worker 先推进到命令时刻再应用变速/暂停）。
- 区间内：`wallSeconds = min(interval, wallTimeLeft)`；`playingSeconds = isPaused ? 0 : min(interval, playingTimeLeft)`；若 `hasRealTimeWork`，扣减 `wallTimeLeft`；`playingTimeLeft` 总被扣减；调用 `#advanceClocks(wallSeconds, playingSeconds * #speed)`（`simulation.ts:594-604`）。
- `#advanceClocks`（`simulation.ts:644-659`）：先用**墙钟秒**执行三件事——`#recomputeWaterWhenSettled(seconds)`、`#applyStroke(seconds)`、`#runTasks(seconds)`；再把 `gameSeconds` 加入 `#tickBacklog`，循环 `step()` 直到积压不足一个 tick 或达到 40 次；最后把余量 clamp 到 `TICK_SECONDS`（丢弃超出部分，防止卡顿堆积）。

这样设计的意图（`docs/plan.md` Determinism 一节，及 `simulation.ts:644-648`）是：**笔刷、降雨/降雪累积、水位重算、延迟任务跑在真实时间上**，所以暂停时也能刷地形、降雨、火山喷发前的延时任务照常计时（“Real time stays real time”），且 16× 时不会把一笔刷成 16 份；而**世界演化（火、生态、部落、动物、灾难模拟）只随 tick 前进**。

### 2.3 `step()` 的系统顺序

`Simulation.step()`（`simulation.ts:622-638`）：

1. `calendar.advance(TICK_SECONDS)` 返回经过的“天数”（可因“时间冻结”返回 0）；`chronicle.day = calendar.day`。
2. `#updateWeather(days)`：`weather.update(...)` 返回天气切换与闪电次数；切换写编年史；按次数调用 `#strikeNaturalLightning()`（`simulation.ts:820-852`）。
3. `const { environment } = this` 汇总日历/天气（`nature/environment.ts:35-60`），写入 `services.environment`。
4. `#updateNature(days, environment)`（`simulation.ts:854-874`）顺序：`fire.setWind` → `fire.update`（返回需抛射余烬的格子）→ `embers.launch` → `embers.update(onLanding)` → 黑洞 → 下落核弹 → 龙卷风 → 火山 → 地表（`#surface.update`）→ 植被生长（`#vegetationGrowth.update`）。
5. `#updateLife(days, environment)`（`simulation.ts:888-917`）顺序：建筑（`buildings.update`）→ 部落（`society.update`）→ 世仇（`rivalry.update`）→ 动物（`fauna.update`）→ 危险区（`hazards.update(TICK_SECONDS)`）；每 `CROWDING_TICKS = 2` tick 执行一次 `#keepAgentsApart()`（把存活的、未被抓起的人与动物收集成数组交给 `keepApart`，按 `TICK_SECONDS*2` 推断位移）；最后收集建筑事故与入水水花写入编年史/特效。
6. `#tick += 1`；每 `NAVIGATION_CHECK_TICKS = 50` tick 调 `navigation.rebuildIfChanged()`（`simulation.ts:635-637`，导航重建见 §4.4）。

顺序原因（`[推断]`，结合代码）：火先于风/余烬与部落更新，使本 tick 被点燃的格子能在同一 tick 进入 `CellSet` 与 `burningCells` 帧输出；水位/笔刷修改高度发生在 tick 之前，使导航重建与建筑/人物决策看到新地形；`hazards.update` 放在生命系统之后，使本 tick 新加的龙卷风/爆炸危险区从下一 tick 生效。

### 2.4 事件、延迟任务与帧

- **延迟任务**：`#schedule(delaySeconds, run)` 把 `{remainingSeconds, run}` 推入 `#tasks`（`simulation.ts:661-663`），`#runTasks(seconds)` 用墙钟秒递减、到期后先收集再调用（避免遍历中修改数组），通过 `PowerServices.schedule` 暴露给神力（`simulation.ts:683-685`、`powers/power-handler.ts:16-23`）。
- **命令表**（`simulation/commands.ts:49-77`）：`usePower`、`beginStroke/moveStroke/endStroke`、`grab/carry/drop/cancelGrab`、`setSpeed`、`setPaused`、`setWeather`、`setWind`、`setTemperatureOffset`、`setHours`、`setSeason`、`setDaySeconds`、`setDaysPerSeason`、`setTimeFrozen`、`setWorldRules`、`setViewFocus`、`setSelection`，全部 zod 校验；倍速上限、风速、温度、日期参数都有 schema `min/max`。非法命令只 `console.warn` 并忽略（`commands.ts:85-95`）。
- **一帧的内容**由 `FrameBuilder.build()`（`simulation/frame-builder.ts:28-72`）抽取：`people: Float32Array`、`animals: Float32Array`、`burningCells/burningIntensity`、`buildings[]`、`tribes[]`（摘要）、`chronicle`（本帧新增）、`effects`（本帧新增）、`groundRows/surfaceRows`（仅变化行的打包字节）、`heightPatch/waterLevels`（仅变化包围盒）、`vegetation`（变化植物索引 + 通道）、`water`（仅在水系特征变化时）、`lava`、`volcanoes`、`weather`、`calendar`、`inspection`、`held`、`notices`、`isBusy`、`hasRealTimeWork`、`secondsSinceTick`、`tick`、`speed`、`isPaused`、`rules`。`chronicle` 与 `effects` 在构建时即被 `takeEntries()/takeEffects()` 清空（`frame-builder.ts:44-45`），所以是增量事件流。
- **帧缓冲清单**：`workers/simulation-worker-api.ts:70-105` 的 `frameBuffers(frame)` 枚举所有需要 `transfer` 的 `ArrayBuffer`；`advance` 返回前 `transfer(frame, uniqueArrayBuffers(...))`（`:151-153`）。`docs/plan.md:40` 指出这是“三处同步”的痛点：`frame.ts` 声明字段、`FrameBuilder` 填充、`frameBuffers` 转移。

## 3. 世界生成与环境模拟

### 3.1 网格与规模

- `DEFAULT_GRID_DIMENSIONS = { cellSize: 10, cellsPerSide: 640 }`（`src/world/world-grid.ts:10`）：10 米/格，6.4km×6.4km = 40.96 km²，409,600 格。`island-size.ts:7-11` 另给 `small=512`、`large=768`（768² = 589,824 格）。世界坐标以中心为原点，`cellAt(x,z)` 平铺取整，越界返回 -1（`world-grid.ts:50-127`）。
- `WorldGrid` 还提供 8 邻域偏移（正交距离 1、对角 √2，`world-grid.ts:18-31`）、圆内格枚举（`circleBounds/cellsInRadius`，`:160-208`）和基于步进的线段穿格遍历 `traceAlong`（`#walk`，`:210-275`）——后者被用于放火/视线/桥面判断等。
- 地形层 `TerrainData`（`world/terrain-data.ts:19-32`）：`baseTemperature, biome, carving, coastDistance, dryness, ground, height, moisture, riverStrength, variation, waterSurface, woodland`，全部 typed array。另有每格动态地表字段 `SurfaceFields`（`world-state.ts:61-70`）：`crop, fire, fuel, heat, scorch, snow, trodden, wetness`；以及 `canopyFuel`、`initialCanopyFuel`、`disturbedDay`、`occupancy`、`cropCodes`。

### 3.2 生成管线（`generation/world-generator.ts:173-330`）

`generateWorld(seed, options, onProgress, shouldCheckLegacyFingerprint)` 的固定阶段（进度阶段名：relief → erosion → water → climate → vegetation）：

1. **布局规划** `planIslandLayout(seed)`（`island-layout.ts:13`）：6 种原型 `["rim","spine","twin","crown","lowland","plateau"]`，先随机决定山脉折线（6 点 + 抖动）、锥体（火山锥）、丘陵、台地、倾斜、湖盆（最多 24 候选，`FARTHEST_BASIN=0.46`、`BASIN_SEPARATION=0.5`）和气候画像（沙漠斑块、温湿偏移、暖向、湿地比例）。
2. **地形基底** `buildRelief`（`world-generator.ts:136-155`）：`createRelief(seed, layout, shape)` 以 simplex 噪声 + 预规划地貌 + 岛屿形状（`world/island-shape.ts`）采样出 `coastDistance`、`desert`、`height`，同步得到 `dryness`。
3. **坡度松弛与水力侵蚀**：`relaxSlopes(..., talusSlopes(...), ROUGH_RELAXATION_ITERATIONS=24)`；`talusSlopes` 随高度在土壤 0.78 / 基岩 0.92 / 冠岩 1.15 间插值，再受岩石强度（±0.18）与干旱度影响（`world-generator.ts:41-51, 101-108, 198`）。`erodeAcrossScales` 是多尺度液滴侵蚀（`erosion.ts:5-15, 106-147`）：参数 `CAPACITY=4, DEPOSITION_SPEED=0.3, EROSION_SPEED=0.32, EVAPORATION=0.012, GRAVITY=4, HEIGHT_SCALE=1600, INERTIA=0.06, MAXIMUM_STEPS=60`；尺度为 40m、20m 网格（若整除）加 1 格细尺度，每格液滴数 `VALLEY_DROPLETS_PER_CELL=1.6`/`GULLY_DROPLETS_PER_CELL=1.2`×`erosionStrength`（默认 1）（`world-generator.ts:56-58, 75-99`），且高处与不干旱区更易被粗尺度侵蚀（`coarseReach` 用 `LOWLAND_HEIGHT=420`、`UPLAND_HEIGHT=650` 的 smoothstep）。
4. **湖盆与河谷**：`digLakeBasins`（按盆地形状与深度下挖）→ `digRiverLakes` → `carveValleys`（`VALLEY_CELL_SIZES=[40,20]`）→ 再次松弛 `FINAL_RELAXATION_ITERATIONS=72` → `limitSlopes(STEEPEST_SLOPE=1.25)` → `smoothHeights` → `fillSinks`（优先级填洼，识别湖盆）→ 距湖/汇水区距离变换得 `bankClearance` → `roundHillsides`（`slopeRounding=0.82`，默认）→ `polishSlopes` → `easeLakeShores`。
5. **水文** `computeHydrology`（`hydrology.ts:1-32` 等）：基于汇流累积量（`drainage.ts`，`MinHeap` + 随机化流向 `wanderingReceiver`）识别湖泊与河流（默认阈值：湖最小面积 3000 m²、最小汇水 420,000 m²、最小深度 1.6 m；河流最小汇水 200,000 m²，`drainage.ts:25-32`），用 `placeSprings` 放泉/塘，`spaceRiverChains` 控制河距，`river-carving` 按河道剖面雕刻河床（水面点带 `depth/flow/surface/width`，见 `world/water.ts:86-99`），最后拟合水面到地形（`fittedSurfaceForPoint` 同时看两岸最低点与跨河坡降，`hydrology.ts:128-171`）。
6. **气候与地表** `buildClimate`（`climate.ts:21-64`）：温度直减率 `LAPSE_PER_METER=0.0095` °C/m，800–1150 m 额外山顶寒；冰川阈值 -2.4°C；裸岩/弱岩/强岩坡度阈值 0.9/1.15/0.86（冷区另算）；树线 1.6°C；海岸 3°C；河岸抬升；`BIOME_GROUND` 把 13 个生物群系映射为 19 种地面（`content/grounds.ts:4-24` 的 `Ground` 枚举）。岛外填 `Ground.Rock`（`bareOffIsland`），`openWoodland` 用 seed 生成林地开敞度（`woodland` 通道）。
7. **遗迹、桥与初始植被**：`planMonuments` 规划纪念碑/立石/巨石阵等（`reserveCells` 预留）；`planCrossings` 在河流/湖泊上规划木桥（`world/crossings.ts`）；`gradeBridgeApproaches` 把桥头引道削平；`plantInitialVegetation` 按 `PLANTING_SLOTS[biome]` 逐格撒植被（`generation/vegetation.ts:36-45, 59-112`）：先以 `hashToUnit` 把 8 格邻域内的生物群系做“混合”避免硬边（`BIOME_BLEND_CELLS=8`），概率 `chancePerCell * clearing`，`clearing = 0.45 + 0.9*(0.5+0.5*variation)`，每次放置固定抽 5 个随机数（`DRAWS_PER_PLACEMENT=5`，包括被跳过的也抽，保证顺序稳定）；`TREE_SPACING = 5` 米（`content/plants.ts:32`）。植被容量 = 格数×1.25（`VEGETATION_CAPACITY_PER_CELL`，`world-generator.ts:40, 297`）。
8. **矿藏**：`planDeposits` 规划铜/锡/铁矿脉与黏土等，`exposeDeposits` 把地表换成对应 `Ground`（`content/deposits.ts`）。
9. **生成指纹**：`generationFingerprint(world)`（`generation-fingerprint.ts:45-111`）对 11 个地形层、植被 5 个通道（含 count）与水体/桥/遗迹/矿藏特征列表做 `Math.imul` 乘法混合哈希，得到 32 位无符号整数，存于 `WorldState.generationFingerprint`（`world-state.ts:188`），用于存档守卫（§9）。

整个过程是单线程同步函数（带进度回调），在主线程之外（worker）执行，所以标题页可并行显示“岛屿草图”动画（`workers/island-sketch.ts`，`app/loading-screen.tsx`）。

### 3.3 动态环境：日历、天气与气候

- **日历**（`simulation/nature/calendar.ts`）：`day` 为浮点“日期”，默认起始 0.36 天（约 8:38）；`daySeconds` 默认 240、可调 60–1800（`:4-8`）；`daysPerSeason` 默认 3、可调 1–30（`:7-10`）；年份 = `daysPerSeason*4` 天；`season = (date / daysPerSeason) % 4`；`hours = fract(date)*24`；`isNight` 为 21:00–5:30（`:76-78`）；`diurnalTemperatureOffset = 4.5 * cos(2π*(hours-15)/24)`（`:133-135`）；`setHours/setSeason/setDaysPerSeason` 通过 `#anchorDate/#anchorDay` 修改日期而不跳变（`:92-111, 155-158`）；`isTimeFrozen` 时 `advance` 返回 0（`:80-90`）。
- **天气**（`simulation/nature/weather.ts`、`content/weather.ts:31-122`）：9 种 `clear, cloudy, overcast, fog, rain, storm, snow, blizzard, heat`，各自定义 `cloudCover/fog/precipitation/storm/temperatureOffset/windFactor` 与四季权重 `seasonalOdds`。自动模式下每 `0.25 + rand*0.6` 天按季节权重抽新天气（`weather.ts:155-177`）；状态以 `1 - exp(-elapsedSeconds*0.12)` 向目标值缓动，降水上升缓（×0.6）下降快（×1.2）（`:69-85, 179-195`）；`gust = windFactor*(0.85+0.3*sin(day*40))`，`windSpeed = clamp(windBaseSpeed*gust*windStrength, 0, 90)`；风暴 `storm > 0.5` 时按倒计时 `(2.5 + rand*7/storm)/frequency` 生成闪电（`:203-222`）。玩家可 `setWeather`（固定类型）或 `automatic`，也可直接设风向风速与温度偏移（`commands.ts:60-65`）。
- **环境聚合**（`simulation/nature/environment.ts`）：`airTemperatureOffset = 季节偏移 + 昼夜偏移 + 天气偏移`；`drought = clamp(0.42 + 0.35*summer - 0.7*precipitation + (heat?0.35:0), 0, 1)`（`:28-33`）；`sunlight = max(0, sun.y)*(1-cloudCover)`（`shared/astronomy.ts` 的太阳方向）；风向量由风向角换算（`weather.ts:141-145`）。

### 3.4 地表、火与生态演替（“元胞”级规则）

Ashfolk 没有通用元素/流体 CA，而是**几条专用字段系统**，但它们共享“typed-array 字段 + 活跃集 + 邻域扩散”的范式：

- **地表系统 `SurfaceSystem`**（`simulation/nature/surface.ts`）：
  - 每 tick 只处理 `ROWS_PER_TICK = 32` 行（`surface.ts:8, 178-194`）——640 行需 20 tick（2 秒游戏时间）扫完一整圈，但传给 `surfaceStep` 的 `seconds/days` 乘以 `rowsPerPass = cellsPerSide/32`，所以每格看到的时间量不打折。
  - 每行按 32 格分段（`SEGMENT_CELLS=32`）；若地形高度版本或水位版本未变且该段“已稳定”（无雪、无焦、湿度为 0 或水中恒为 1、地面燃料已回满、无雪地/水面），可整段跳过（`#isSettled`，`:277-316`）；降水时整行更新。
  - 规则：温度 < `ICE_TEMPERATURE=-2` 水中雪/冰增长 `0.002/s`，否则融化 `0.004/s * max(1,temp)`；降水若 `isSnowfall || temp < SNOWFALL_TEMPERATURE(0.5)` 则积雪（上限 `SNOW_CAPACITY=1.2`），否则增湿 `precip*0.05/s*rainStrength`；积雪在 `temp>0` 时按 `(temp*0.0035 + 阳光融化 + 雨融)*dt*snowMelt` 融化为湿；湿地在非降水时按 `0.0012 + max(0,temp)*0.00025 + 0.001*sunlight` 蒸发 ×`drying`；`Ground.Snow` 格保持至少 `ETERNAL_SNOW_COVER=0.45`（`:85-140, 318-379`）。
  - 火后恢复 `recoverFromFire`（`:108-140`）：非燃烧格若燃料低于地面基准或有余焦，按 `GROUND_REGROWTH[ground] * (暖?1:0.2)` 回补燃料（`fuel + groundFuel*0.35*days*growthRate`）并淡化 `scorch`（`0.22*days`）。
- **火系统 `FireSystem`**（`simulation/nature/fire.ts`）：
  - 只遍历 `CellSet` 中的 `#burning` 与 `#heated` 活跃格（`:55-74, 148-175`），用 `CellSet.retain` 原地剔除熄灭格（`world/cell-set.ts:31-52`）。
  - 风因子预计算（`#refreshWind`，`:177-194`）：对 8 个方向 `push = exp(strength*1.6*influence*alignment)`，对角 ×0.72，归一化 `/(1+0.3*strength)`；另记下风向 2 格偏移与权重 `0.35*strength*influence`。
  - 燃烧格：`#nextIntensity`（`:238-251`）目标强度 = `min(1, (0.25+可用燃料)*(0.6+0.4*地面可燃性)) * 湿度因子`，其中湿度因子 = `max(0,1-wetness*1.1)*(1-min(1,snow*4))`；当前强度以 0.3 的系数向 `目标*燃烧阶段` 靠近；`#consumeFuel` 按 `burnMultiplier=(0.75+0.5*drought)/burnDuration` 消耗地面燃料（0.085）与冠层燃料（0.08）；冠层燃料跌破初始的 55% 时 `vegetation.burnTreesInCell` 并 `markDisturbed`；`scorch = max(scorch, 1-剩余燃料比例)`。
  - 传热 `#spreadHeat`（`:304-331`）：向 8 邻域发射 `intensity*crownBoost*0.05*dt*spreadSpeed` 的热量，multiplier 为 `风因子 × slopeFactor`，`slopeFactor = clamp(exp(1.5*slopeInfluence*rise), 0.4, 3)`，即上坡火跑得更快；另向下风 2 格追加。受热格 `#heatCell` 以 `HEAT_RETENTION=0.99` 衰减，超过着火阈值（`:388-401`）`= 0.3*ignitionMultiplier*coldResistance*moistureResistance / flammability`，其中 `moistureResistance=(1+3*wetness)*(1+10*snow)`、`flammability=(max(0.25,地面可燃性)+树冠加成)*规则`，燃点由 `drought` 调节（`ignitionMultiplier=1.5-0.8*drought`）。
  - 抛射余烬：冠层燃料 >0.8 且强度 >0.55 时，每 tick 以 `0.04*intensity*(0.3+windStrength)*dt*rules.fire.embers` 概率产生 `Ember`；`EmberSystem.launch`（`nature/embers.ts:62-86`）用阻尼公式 `reach = speed*(1-exp(-drag*t))/drag`（`EMBER_DRAG=0.35`，speed 14–40×(0.4+风强)，横向散布 ±8m），60% 概率为 `glowing`，落地时 `glowing → fire.ignite(0.35)`，否则仅 `addHeat(0.22)`（`simulation.ts:876-886`）。这形成“火星越过防火带/河流”的长程引燃。
  - 玩家火/雨/雪神力直接调用 `ignite/douse` 与字段写入（`powers/element-powers.ts:43-128`）。
- **植被与演替**（`nature/vegetation-growth.ts`、`nature/succession.ts`、`world/vegetation-store.ts`）：
  - `VegetationStore` 用 9 个 SoA 通道（`VEGETATION_CHANNELS`：`bornDay, fruit, height, rotation, seed, species, state, x, z`，`vegetation-store.ts:12-22`）+ 空闲槽栈 + 每格侵入式链表 `#firstInCell/#nextInCell` + 脏索引集合 `#changed`（`takeChanges()` 导出增量 patch，`:386-410`）；另维护浆果灌木索引数组（大 O(1) 增减）与燃烧队列。
  - 常规返绿：`#regrow` 在生长季按 `REGrowth visits = days * 76.3 * squareKilometers * multiplier` 预算随机挑格（`:14, 107-122`），经 `#canSprout`（开阔地、非燃烧、无建筑、`scorch<=0.3`、无树、地面 `holdsTrees`、仅 Forest/Swamp/Taiga 或 Meadow 15%）后从 `regrowingSpecies(biome, temperature)` 选种，检查 `TREE_SPACING`，放入 `Nursery` 培育 `TREE_GROWING_DAYS=14` 天。
  - 火烧/破坏后的演替 `Succession`（`succession.ts:147-256`）：`WorldState.recovering` 是一个 `CellSet`（`markDisturbed` 时加入，`world-state.ts:451-454`）；每帧预算 `visitBudget += days*recovering.size*2*pace`，随机访问；`climaxOf(world, cell)` 用与生成时相同的 `PLANTING_SLOTS[biome]` + `hashToUnit(column,row,salt)` **确定性地算出该格顶极群落**（灌木列表 + 树列表，`:72-124`），再按“先灌木后树”的顺序、结合扰动后天数×地面 `regrowth`、`scorch` 阈值（灌木 0.55、树 0.25）与种子来源（4 格内有 `bornDay <= day-8` 的活树苗则 0.25，否则 0.05）逐步补齐；超过 `LONGEST_RECOVERY_DAYS=72` 天直接视为恢复完成（`:175-211`）。这就是 README 所称“Burnt land grows back”的机制：**顶极状态无需存储，可按格哈希重算**，只需记录扰动日与当前覆盖。
  - 植物死亡：树被烧成“焦立木”（`PlantState.Burnt`），`SNAG_LIFETIME_DAYS=4` 天后由 `takeBurntBefore` 清除（`vegetation-growth.ts:12, 101-105`）。
- **水体重算 `WaterRecomputation`**（`simulation/world/water-recomputation.ts`）：
  - 玩家抬升/下挖地形会 `world.finishHeightEdit` 使 `heightVersion += 1`；`update(realSeconds)` 先观察高度变化并重置 `#quietSeconds`，静默满 `QUIET_SECONDS_BEFORE_RECOMPUTE = 0.7` 秒（真实时间）后 `recompute()`（`:11, 101-117`）。
  - `recompute` 以 `uncarvedHeights = height + carving` 还原未雕刻地表（`:206-217`），重跑 `computeHydrology(..., RESHAPED_LAND_HYDROLOGY)`（`riverBasinMinimumArea` 从 ∞ 改为 500 m²，`drainage.ts:34`），重规划桥（`planCrossings`）并 `gradeBridgeApproaches`，把新 `carving` 应用到 `height` 并回写 `waterSurface/riverStrength`（`:119-193`）。若新湖泊/水位明显升高（`NOTICEABLE_RISE=0.5`），则进入 `Filling` 状态，在 `FILL_SECONDS=5` 秒内以 0.25 秒步长用 `easeOut` 动画抬升湖面，并周期性 `markWaterLevelsChanged`（`:241-329`）。
  - 返回 `"features" | "levels" | "none" | "settled"` 给 `Simulation.#recomputeWaterWhenSettled`（`simulation.ts:778-800`）：`settled` 时尝试增量重建导航；`features` 时全量 `navigation.rebuild()` 并生成 `WaterUpdate`（含 `crossings/features/riverStrength/waterSurface` 给渲染端）；随后 `#settleNewWater()` 移除被淹没建筑、处理被淹纪念碑并写编年史（`:802-818`）。
  - 该系统的代价与约束：每次地形静默 0.7 秒都会全图重跑水文（O(格数) 的填洼/汇流），`[推断]` 在 768² 格上会有数十到百毫秒级卡顿，因此放在 worker 且以“静默去抖”合并连续笔刷；`snapshot()` 在 `isPending` 时直接抛错（`:80-89`），配合 `Simulation.snapshot()` 在 `#hasPendingEdits` 时返回 `null` 来阻止“半结算”存档（`simulation.ts:340-343`）。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：普通对象 + ID 映射 + 全局 ID 池

Ashfolk **不是 ECS**，而是“OOP 实体对象 + 数据目录 + typed-array 网格”的混合体（`docs/plan.md` 的 ECS 调研一节明确写“All of them model entities; Ashfolk's heavy data is a grid of up to millions of cells… We take the ideas… and keep our stores”）。

- 人类 `Person`（`simulation/society/person.ts:47-74`）是普通对象，字段见表 4-1；部落 `Tribe`（`society/tribe.ts:69-98`）、动物 `Animal`（`fauna/fauna.ts:68-90`）、建筑 `Building`（`society/buildings.ts:34-53`）同构。它们存于数组（`#people`、`#animals`、`#buildings`）并辅以 `Map<id, T>` 做 O(1) 查找（`society.ts:145-146`、`fauna.ts:155-156`、`buildings.ts:128-129`）。
- 全局 ID 由单调递增的 `IdentifierSource` 发放（`simulation/identifiers.ts:1-19`），人、动物、建筑、部落、核弹 `dropId` 共用一个序列，快照只存 `identifiers: number`（`simulation.ts:83, 355, 382`）。死亡或销毁不回收 ID，避免悬空引用。
- 每个实体有自己的 `mover: Mover`（`agents/movement.ts:29-50`），字段表见表 4-2。动物与人类共用同一套移动/寻路/跳跃/涉水代码（`fauna.ts` 直接导入 `moveAlong/setDestination`）。
- 未随快照保存的瞬态字段会被显式清洗：`savedPerson` 把 `job` 置空、未跳跃者 `pose="idle"`（`society.ts:72-81`），`savedTribe` 清空 `claimedPlants` 并对每个成员任务调用 `job.cancel?.(saved)`（`:83-93`）；加载后部落的“当前施工地”等由任务系统重建。`savedMover`（`movement.ts:91-111`）默认清空路径与速度（正在跨桥的动物在 `faunaToRestore` 里保留路线并重新寻路，`simulation.ts:132-165`）。

**表 4-1 `Person` 字段（`src/simulation/society/person.ts:47-74`）**

| 字段 | 类型 | 语义 / 取值 |
|---|---|---|
| `id` | number | 全局标识 |
| `tribeId` | number | 所属部落 |
| `age` / `lifespan` | number | 岁；`lifespan = 38 + rand*22`（`:13-14, 103`），`YEARS_PER_DAY = 1`（`:10`） |
| `hunger` / `warmth` / `energy` / `health` | number | 0–1 需求/状态 |
| `isAlive` / `causeOfDeath` / `deathSeconds` | boolean / `DeathCause\|null` / number | 尸体 40 秒后清除（`society.ts:27, 106-108`） |
| `job` | `Job \| null` | 当前岗位（状态机对象，不是枚举） |
| `mover` | `Mover` | 位置、朝向、路径、障碍缓存、跳跃、水花 |
| `carrying` | `{amount, item, resource}` | 手中携带物（一次只带一种资源） |
| `weapon` | `{kind, material} \| null` | 武器 |
| `homeId` | `number \| null` | 床位归属（`housing.ts:23-33`） |
| `name` / `isFemale` / `appearanceSeed` / `phase` / `pose` / `speed` | — | 表现层与动画相位 |
| `dangerCheckSeconds` / `rethinkSeconds` / `strandedDay` / `lastBirthDay` | number | 节流计时器（避免每 tick 全量思考） |

**表 4-2 `Mover` 关键字段（`src/simulation/agents/movement.ts:29-50`）**

| 字段 | 类型 | 说明 |
|---|---|---|
| `x,z` / `heading` | number | 世界坐标（米）与朝向 |
| `path` / `pathIndex` / `goalX,goalZ` / `arrivalDistance` | `Waypoint[]` / number | 路径点序列（区域 A* + 细化后的拐点） |
| `velocityX,velocityZ` | number | 供渲染插值/朝向 |
| `stuckSeconds` | number | 卡住累计，超过 `GIVE_UP_SECONDS=2.5` 触发重规划 |
| `nearbyObstacles` / `scannedX,Z` | `Obstacle[]` / number | 障碍缓存（移动超过 `OBSTACLE_SCAN=4` 才重扫，`movement.ts:408-426`） |
| `futileReplans` / `closestReplanDistance` | number | 重规划无进展计数（上限 `MAXIMUM_FUTILE_REPLANS=3`） |
| `hop` / `hopSpeed` / `splash` | `Hop\|null` / number / `Splash\|null` | 跳跃过溪/沟与落水水花 |
| `radius` | number | 碰撞半径（人 0.3m，动物按种类） |

### 4.2 人的三层 AI：反射 → 岗位状态机 → 周期性重新决策

**第一层：危险反射**（`society/decisions.ts:135-175`）。每 tick 进入 `updateMind` 时先 `reactToDanger`：若当前不是 `flee`，先检查是否站在火里（`isStandingInFire`，`needs.ts:87-101`，取所在格 `fields.fire > 0.2`），是则 `fleeFrom(FIRE_ESCAPE_RADIUS=40)`；否则每 `DANGER_CHECK_SECONDS=0.5` 秒查一次 `hazards.dangerNear(x,z,DANGER_AWARENESS)`（龙卷风/爆炸/地震/核弹等写入的 `DangerZone`）并 `respondToFoes`（`rivalry/responses.ts`），命中则直接 `assignJob(new FleeJob(tick, danger))` 或战斗响应任务。危险区由各神力用 `hazards.addZone({radius, remainingSeconds, x, z})` 写入（如 `tornadoes.ts:121`），`HazardMap` 按秒衰减。

**第二层：岗位状态机**。`advanceJob(tick)`（`decisions.ts:91-113`）调用 `person.job.update(tick)`，用返回值作为下一个 `Job`；`Job` 接口只有 `kind`、`update(tick): Job | null`、可选 `cancel/claimedPlant/isExpedition`（`jobs/job.ts:77-84`），因此“切任务”是返回新对象，不需要全局任务表。任务内常见的两步状态机由 `Errand` 封装（`job.ts:198-256`）：`travel → work（站定、面向目标、累计 workSeconds）→ finished/abandoned`，到达判定 `isAtGoal` 以 `WORKPLACE_TOLERANCE=3` 米容差、`WORK_ARRIVAL_DISTANCE=0.3` 为终点半径。工作位置不是目标本身，而是 `workSpot`（`job.ts:128-140`）：取“植物半径 + reach”的 stand-off 距离上的干燥可站点（`dryStandSpot`），找不到就沿人物→目标方向外推再 `nearestDrySpot`，避免人站进水里/火里。

**第三层：周期重新决策**。`updateMind`（`decisions.ts:43-69`）：没有任务则立刻 `decideJob`；有任务则每 `RETHINK_SECONDS=5` + `random*4` 秒才考虑打断。打断规则 `shouldInterrupt`（`:185-213`）按硬到软：

1. `UNWAVERING_JOBS = {flee, raid}` 永不打断；
2. `STEADFAST_JOBS = {defend, envoy, fight, hide, migrate}` 只在“快饿死且队里有粮”时打断（`isStarving`：`hunger > 0.75 && (队库存食物≥1 || 随身食物≥1)`，`:177-183`）；
3. 其他任务：快饿死 → 打断；夜晚且任务不在 `NIGHT_JOBS={clay, deliver, eat, mine, sleep, warm}` 且不是远征 → 打断；远征任务但季节不在远征季（`isExpeditionSeason`）→ 打断；`eat/warm` 不打断；最后检查“前往目标途中会冻僵”（`isFreezingOnTheWay`，`:215-223`）→ 打断去取暖。

不在节流期时，每 tick 仍会 `updateNeeds`（`needs.ts:22-41`）：饥饿增长 `(seconds/NEED_SECONDS)*hungerRate*规则`，`NEED_SECONDS=240` 秒，成人 0.95、儿童 0.75；睡眠回精力 +2.8/天，清醒 -1/天；保暖/受冻由 `chillPerDay` 与是否 `isSheltered` 决定；饥饿 >0.95 每日掉血 0.9、体温 <0.06 每日掉血 0.8、吃饱且暖和每天回血 0.5；站在火上每秒掉血 `0.12*(0.5+火强)`；年龄 +`1 岁/天`（`YEARS_PER_DAY=1`，所以一天=一岁，平均寿命 38–60 天）；死亡原因按最弱需求归因（`weakestNeed`，`:115-125`）。

**`decideJob` 优先级链**（`decisions.ts:225-268`）是清晰的“生存 > 交付 > 归营 > 夜晚 > 吃饭 > 保暖 > 儿童 > 劳动”顺序：

```
if 部落正在迁徙: 迁徙中饿 → 就地吃；否则 MigrateJob
if isStarving: EatJob(mealPlace)
if 手里拿着非食物: DeliverJob
if 不在远征季且离营地 > HOMEWARD_DISTANCE(220m): HomewardJob
if 夜晚: 附近有够暖的庇护所 → WarmJob，否则 SleepJob
if hunger > HUNGRY(0.5) 且有粮: EatJob
if 手里有东西: DeliverJob
if 需要取暖: WarmJob
if 儿童: 有 50% 概率且非冬且年龄≥7 且不“不值得找” → 采浆果，否则 WanderJob("play")
成人: chooseWork(tick) → 无可用工作则 WanderJob("idle")
```

### 4.3 工作选择：效用权重 + 加权随机（`society/work-planner.ts`）

成年人的“工作”不是硬优先级，而是把所有**当前可提供的工作**打分后做一次按权重的随机抽取（`WORK_OPTIONS`，`work-planner.ts:38-185`；`chooseWork`，`:216-250`）。权重乘上一个需求紧迫度或短缺度：

| 工作 `kind` | 触发条件（摘要） | 权重 | 锚点 |
|---|---|---|---|
| `build` | 有在建工地；远工地还要求远征季、队伍 <4、粮食够每人 2 份 | 6 | `work-planner.ts:39-67` |
| `tend` | 篝火已建成、燃料 <0.45、库存木 ≥1 | 9 | `:68-84` |
| `gather` | 非冬且 `isWorthIt("berries")` | `4 × foodNeed` | `:85-99` |
| `hunt` | 已掌握 `spear`、有武器、`isWorthIt("game")` | `3.2×foodNeed + (冬?1.5:0)` | `:100-116` |
| `fish` | 已掌握 `fishing` 且 `isWorthIt("fish")` | `2.6 × foodNeed` | `:117-131` |
| `farm` | `neediestField` 返回田与任务 | 收获 3.6 / 播种 2.6 / 照料 1 | `:132-151`、`farming.ts:39` |
| `chop` | `isWorthIt("wood")` | `3.4 × woodNeed` | `:152-166` |
| `pray` | 图腾已建成 | 长者 2 / 其他人 0.4 | `:167-183` |
| `clay` | 掌握 `pottery`、需要黏土、远征季 | `2.2 × (1 - clay/wanted)` | `era-work.ts:22-46` |
| `mine` | 远征季、有已建矿井且该矿种最缺 | `2.4 × need`（目标铜14/铁14/锡9） | `era-work.ts:47-67, 125` |
| `craft` | `chooseCraft` 返回配方 | 工具2.6/铜2.4/青铜2.4/铁2.4/陶2/长矛1/弓0.8/箭0.8 | `era-work.ts:68-84, 129-138` |
| `plant` | 非冬且有种植空位 | 1.3 | `era-work.ts:85-105` |
| `pick` | 果园有熟果 | `3×foodNeed + 0.6` | `era-work.ts:106-122` |
| 长者惩罚 | 对 `chop/hunt/mine` | 权重 ×0.25 | `work-planner.ts:26-27, 229` |

需求函数（`work-needs.ts:30-42`）：`foodNeed = max(0.15, 1 - totalFood / (memberCount × daysOfFood + 6))`，`daysOfFood` 平时 4、冬前（season ≥ 1.6）7；`woodNeed` 类似（基础 6 + 在建所需 + 过冬柴 12 或平时 4 + 制陶 8）。`isWorthIt(resource)` 用 `lastScarcity[resource]` 冷却：浆果 0.3 天、鱼 0.5、兽 0.4、木 0.4、黏土 1 天（`work-needs.ts:12-18`、`tribe.ts:165-171`），防止全族反复去已经被搜空的地方。

**优点**：不同职业的“紧张程度”天然通过权重表达（食物不够时采集/钓鱼/狩猎权重成倍上升；冬天狩猎+1.5；缺木时砍树变重），不需要复杂的计划器；`claimedPlants`（`tribe.ts:75`）和 `isFreePlant`（`job.ts:142-144`）保证同一株果丛/树不会被两个人同时认领，`releaseClaim` 在换任务时释放（`decisions.ts:125-133`）。**代价**：所有工作共享全族库存，没有个体偏好，也没有“职业”持续性；`[推断]` 同一时刻大量同类工作（如同时 10 人砍树）可能都通过 offer 并重复选择同一目标附近区域，只能靠冷却与 `claimedPlants` 部分缓解。

### 4.4 建筑与农田：规划器顺序、随机选点与“整平”

- **建筑规划**（`society/camp-plan.ts:36-49`）：`PLANNERS` 是一个有序函数列表：`campfire → shelter → storehouse → kiln → granary → mine → smelter → totem → upgrade（升级现有住所找到更好的 DWELLING_LADDER）→ workshop → forge → enclosure（木栅/石墙）`。每个规划器检查“是否已解锁科技（`knows(tribe, BUILDINGS[kind].technology)`）、是否在推迟期、是否已有/是否缺”后给出 `BuildingPlan{kind, origin=campPoint, nearest, farthest, depositId, replacesId}`；`shelterPlan` 只在 `housingCapacity < memberCount + 2` 且未超 12 座时要求新建（`camp-plan.ts:89-105`）。
- **计划与省钱**（`society/construction.ts:36-102`）：每 `PLANNING_SECONDS=3` 秒（`tribe-life.ts:23, 164-175`）且当前没有在建工地时执行 `planConstruction`。它同时算出 `savingGoals`（前 `PLANS_TO_SAVE_FOR=3` 个未停滞计划的总成本，供 `constructionNeeds` 告诉伐木工要存多少木/黏土，`:104-112`）并选择第一个**现在就付得起**的计划；付不起时若卡在同一个目标超过 `LONGEST_STALL_DAYS=2.5` 天，就把该建筑 `stalled[kind]=day+1.5` 暂时搁置并去存下一个（`:74-96`），避免因为缺铁永远卡死整个营地升级。
- **选址**（`construction.ts:114-153, 179-201`）：非围墙类建筑在 `[nearest, farthest]` 环带内做最多 `PLACEMENT_ATTEMPTS=36` 次随机采样，要求：中心格可走且 `occupancy === NO_BUILDING`；整个占地圆内每格可走、非水池、坡度 ≤ 该建筑 `steepestSlope`（0.4–0.7）、未占用；与其他建筑圆心距离 ≥ 双方 `footprint + BUILDING_GAP(3m)`（篝火 1m）；且从营地到该点直线路径“干燥”（`isDryWay`）；需要整平的建筑还要在 `planPad` 生成的整平地基上满足高差 ≤ `DEEPEST_LEVELING`。最多 36 次都不满足就挑最平的一个；全都失败则 `postponed[kind] = day+1.5`（`:65-69`）。
- **落成**：`startBuilding`（`:236-264`）先 `buildings.add` 并**一次性扣除全部成本**（`spendResources`），清除占地 + `CLEARING=4m` 内的植物，必要时 `levelPad` 把地基整平并 `markHeightChanges`；`assignSlot` 把新工地写入部落的 `campfireId/shelterIds/totemId/...` 槽位，并给被替换的旧建筑打 `isRetiring`。完工由 `BuildJob` 累计进度触发 `completeConstruction`（`:302-318`）：清空 `constructionSiteId`、写编年史、移除旧建筑、重新分配床位、给部落 +`BUILDING_LEARNING=2` 知识。
- **农田**（`society/farming.ts`）：田数上限 `MAXIMUM_FIELDS=12`，目标数 `min(12, FIRST_FIELDS=2 + (ploughing?2:0) + memberCount*0.5)`（`:23-26, 47-51`）；选址要求可放置、坡度 ≤0.3、非踩踏地、地面肥力 ≥0.4、营地有干路，40 次尝试，每次一半概率紧邻已有田（`:53-109`）；开田把地面换成 `Ground.Farm`、占用地写入 `occupancy=PLOT_GROUND`，并把 `crop/cropCodes` 写入世界字段供渲染（`world.setCrop/setCropCode`）。作物按“季”生长：`growField` 中 `growth += seasons * (1 + tending*0.45) / growSeasons`，冬季停长，过收获季未收则清零（`:186-206`）；6 种作物（小麦/大麦/亚麻/胡萝卜/萝卜/豆）各有播种与收获季窗口、产量与所需科技（`content/crops.ts:24-70`）；`tending` 每次照料衰减 0.5/天，`fieldTask` 优先级 收获 3 > 播种 2 > 照料 1（`farming.ts:39, 265-279`）。
- **制作**（`society/workshops.ts:19, 45-70, 130-140`）：`CRAFT_ORDER = ["tools","pottery","copper","bronze","iron","spears","bows","arrows"]` 固定顺序；`isWanted` 用目标库存判断（陶器 12、金属 10、箭 36、长矛 `2 + 0.25×人口`、弓 `1 + 0.2×人口`、工具需材料升级）；成品站：陶窑 `kiln`、熔炉 `smelter`、锻炉 `forge`、作坊 `workshop`（`content/recipes.ts:19-92`）。带金属头的配方（长矛/箭/工具）会把当前最佳金属额外作为输入（`headedInputs`，`workshops.ts:72-80`）。

### 4.5 科技、时代与知识

- 科技表 19 项（`content/technologies.ts:3-174`）是线性有向无环图，字段 `cost/name/needs/requires`；`nextTechnology(known)` **按数组顺序返回第一个前置已满足且未掌握的科技**（`:188-197`）——也就是说科技发现路径是线性顺序的，但若某科技因 `needs`（材料）被卡住，后面的科技（即使 `requires` 已满足）也不会跳过它，`[归纳]` 这会阻塞整条线直到凑齐铜/锡/铁矿（例如 `copper` 需 6 `copperOre`）。
- 时代 6 个：`wanderers → stoneAge(fire) → neolithic(farming) → copperAge(copper) → bronzeAge(bronze) → ironAge(iron)`（`content/eras.ts:3-45`），`currentEra(known)` 取满足解锁条件的最后一个（`:65-75`）。
- 每日知识产出（`society/tribe-life.ts:17-21, 67-96`）：`learning = 24（基础）+ 4.5×成人 + 5×长者 + faith×0.05 + 4（作坊）+ 2（图腾）`，乘以 `days` 与 `rules.life.learningSpeed`（默认 1，设置里可 0.2–5）。`discoverUpcoming`（`:98-113`）：若 `knowledge ≥ cost` 且材料满足（`isReadyToDiscover`，`progress.ts:18-24`）则扣除 `cost × DISCOVERY_EFFORT=0.15` 并 `discover`：写入 `technologies` Set、发初始装备（长矛 +3、弓 +1 箭 +12，`progress.ts:30-39`）、写编年史、若跨越时代门槛则 `announceEra` 写“进入某时代”（`:52-67`）。材料不够时 `knowledge` 被截留在 `cost`（`tribe-life.ts:104-108`），不会无限累积。
- 特殊发现：闪电劈中 300m 内有部落会直接教会 `fire`（`powers/lightning.ts:51-59`）；营地附近有野火也会触发“saw a wildfire and kept the flame”（`tribe-life.ts:93-95`）。这是“世界事件→科技”的少数硬编码耦合点。
- 目标与 UI：`tribeGoal` 返回下一个科技、是否被材料卡住、所需文本与知识进度（`progress.ts:77-90`），HUD 的 `TribeSummary.goal`（`frame.ts:70-75`）直接消费。

### 4.6 人口、迁徙、分家与信仰

- **出生**（`tribe-life.ts:177-267`）：每 0.25 天检查一次；条件包括有 15–45 岁女性且距上次生育 >2 天、有 >16 岁男性、食物 > 人口×2.5、有空床位（`housingCapacity` = 4 基础 + 各住所 `capacity`，`housing.ts:17-21`）、儿童数不超过成人数；概率 `odds = elapsedDays × (0.4 + faith×0.004) × min(4, 母亲数) × rules.life.birthRate`，随机抽一位母亲在附近可走点生成婴儿。
- **信仰** `faith`：初始 30，上限 100，每日按 `0.05` 速率向 30 漂移（`tribe-life.ts:269-273`），被 `abundance` 神力、图腾祈祷等提升；影响学习与出生概率。
- **迁徙**（`society/settlement.ts:80-177`）：每 0.5 天 `considerMoving`：若营地被水淹、营火不在且地面焦黑 >0.8、或断粮且浆果/猎物都“不值得找”，立即在 900m 内找新营地；否则 `prospect` 朝最近的未开发矿藏（铜/铁/锡/黏土，`prospecting.ts`）方向寻找更近的营地；搬家会放弃全部建筑与田地、清空认领植物、把所有人切到 `MigrateJob`，`updateMigration` 在 70% 成员抵达 60m 内或超时后结束迁徙（`:36-53`）。`settleWhereTheyStand` 对超时者取成员质心附近的人作为新营地（`:55-78`）。
- **分家**（`settlement.ts:179-245+`）：人口 ≥16、成人 ≥8、部落数 <10、季节 ≤2.3 时按概率分出约 40% 成员（含 2 男 2 女创始人），带走 35% 食物、30% 木、40% 长矛、50% 知识，新部落 `originId` 指向母部落（这也是“亲属关系”判定来源，`relations.ts:52-57`）。初始 `populate()` 在世界生成后用 `STARTING_SPOTS` 13 个坐标尝试放 3 个各 7 人的部落，并按其领地面积放牧群与小型猎物（`simulation.ts:52-68, 314-338`；`HERDS_PER_SQUARE_KILOMETER=0.49`、`SMALL_GAME_GROUPS_PER_SQUARE_KILOMETER=0.74`）。
- **动物群**（`fauna/fauna.ts`）：`ANIMALS` 表定义 5 种（鹿、猛犸、羱羊、狼、野兔）的 `abundance/favoriteBiomes/herdSizeRange/runSpeed/walkSpeed/hitChance/huntingPartySize/breeding` 等（`content/animals.ts:42-153`）；`FaunaSystem.update` 每 tick 调 `#steerHerd`（群目标每 25–65 秒换）、`#updateAnimal`（吃草/逃跑/繁殖/受火伤）、`#breed`（春季产仔，上限 `maximumHerdSize`）、`#disperse`（每天 0.8 概率拆分 2 只另立群）；狼有 `BeastInstincts` 的群猎（`beast-instincts.ts:11-59, 92-105`），会追踪、扑咬、被猎人反击；所有动物共享 `FaunaThreats`（危险区、猎人位置、人作为 `PeopleSense` 猎物）（`simulation.ts:692-712`）。
- **世仇与袭击**（`society/rivalry/`）：`RelationBook` 为每对部落维护 `Relation{first, second, standing(-100..100), stance, isKin, envoyId, truceUntilDay, lastGrudge}`（`relations.ts:25-42`），立场阈值带滞回：≤-50 敌对、≤-15 警惕、≥30 友好，回退到 -35/-8/22 才离开（`:59-73`）；`settle` 用指数衰减使 `standing` 回归基线（亲属 25、陌生人 -5、停战 20），grievance/weariness 分别以每天 0.12/0.06 衰减（`:105-116`）。`RaidCampaigns.consider`（`raid-campaigns.ts:273-299`）：仅 `hostile` 且非停战、无使节；按 `urgency = clamp((grievance-18)/40,0,1)+clamp((-60-standing)/80,0,0.5)` 再乘 `(1-weariness/70)`；概率 `1 - exp(-2.2 × urgency × rivalry规则 × days)`，按日触发。可袭击条件（`#canRaid`，`:331-359`）：双方不在迁徙、防御方人口 ≥8 且粮够、攻击方人口 ≥9、季节 <2.5、无进行中的袭击、不在休整/哀悼期、营地距离 <1600m。宣战先 `takeFood` 扣全队口粮（按距离算 `rations × 战士数 × 0.5`），再 `armForHunt` 发武器、给每个战士 `RaidJob`（`launch`，`:197-272`）；袭击分阶段（整队/进军/劫掠/焚屋/撤退，`raid-phases.ts`），结束按战利品、烧毁建筑、阵亡人数给关系加 grievance/weariness，并给双方戴孝（4 名近处成员 `MournJob`，`#grieve`，`:416-447`）。和平路线由 `peace.ts` 的 `peacePressure/sendEnvoy/agreeTruce` 与 `envoy` 任务承担；`relations.ts` 的停战与 `stanza` 变更写编年史（`stories.ts`）。

### 4.7 寻路与运动：层次化 A* + 转向/偏转 + 涉水/跳跃

**导航结构**（`simulation/agents/navigation.ts` 与 `land-areas.ts`）：

1. **格子代价**：`walkingCost(slope)`（`land-areas.ts:44-54`）——不可走（`world.walkableSlope` 为 null：非岛、水、坡度 ≥1.15）返回 0；坡度 >0.9 返回 `1+6`；>0.55 返回 `1+2.4`；否则 1。`rebuild()` 对全图每格写一次 `#cellCost`（`:99-113`）。
2. **区域图**（`#findAreas`，`:434-463`）：把世界按 `AREA_SIZE=40m`（即 `#cellsPerArea = round(40/cellSize) = 4` 格）分块，每块内用 BFS（`#floodBlock`，`:464-498`）把本块内可走格聚成若干“区域”（area，不跨块），并记录每格所属 area；`#cellCost` 也在重建时算好，所以重建主要是 O(格数) 的洪泛 + 边扫描。
3. **区域边与桥边**（`#linkAreas`，`:499-541`；`#packEdges`，`:641-673`）：扫描每个可走格的正向 4 邻域与 `BrookHops`（小溪对岸跳跃，`brook-hops.ts:6-40`），把相邻 area 连边，边权为两 area 锚点距离 × 两端平均格代价（`#landCost`，`:596-606`）；桥（`Crossing`）连接两岸 area，`#crossingCost` = 到桥头 + 桥长 + 桥尾到对岸锚点（`:629-640`）。边打包为 CSR 式 `edgeStart/edgeTarget/edgeCost/edgeCrossing` typed array。`#findRegions`（`:674-700`）对区域图做 BFS 连通分量，判断“是否同岛可达”（跨水只需桥）。
4. **查询**：`findPath(from,to)`（`navigation.ts:133-139`）先 `isClear(from,to)`——沿线段 `traceHops` 逐格检查 `Passage.Ground`（或在桥面上 `#staysOnDeck` 采样 0.5m 间隔全在桥上，`land-areas.ts:392-406`）——若直线可走直接返回单点；否则 `LandAreas.route`（`:204-234`）：先把起点/终点吸附到可走点（`nearestWalkableSpot`，半径 `SNAP_RADIUS=120`），用 area 级 A*（`#searchAreas`，`:705-735`，`MinHeap`，启发式锚点直线距离 `:701-704`）得 area 序列，再逐段 `#refineLeg`（`:341-362`）在“本段 area 集合”内做 cell 级 A*（`#searchCells`，`:766-816`，8 邻域 + 溪跳边，代价为距离×平均格代价，启发式为八方向 octile 距离 `:834-842`），最后 `#straighten`（`:363-391`，`STRAIGHTENING_LOOKAHEAD=32`）用 `isClear` 尽量拉直；跨桥的段必须以桥头/桥尾为衔接（`#routeOnLand`，`:286-330`）。`walkLength`（`:168-202`）用 area 路径估算长度，供 `isWithinWalk`（`<= 直线×1.5 + 80m`，`navigation.ts:91-95`）判断“这份工作是否值得走”。
5. **岸边回引**：`#measureShores`（`navigation.ts:159-208`）从“可走岸格”和“干燥陆地”分别做多源 BFS 得 `#shoreSteps`（到岸步数）与 `#leadsToSteepShore`；`stepAshore(x,z)`（`:107-127`）让落水者沿步数递减的邻格上岸。`LandAreas.nearestInRegion`（`:140-152`）在目标不可达时按 40/120/300m 半径在同连通分量找替代点，再不行就沿回退点方向 `#retreatToward`（`:853-868`）。
6. **重建时机**：`NavigationGrid.rebuildIfChanged()`（`navigation.ts:52-73`）每 50 tick 被调一次：若 `footingChanges` 为空且 `heightVersion/waterVersion` 未变直接返回；若只有高度区域且该区域内每格“代价未变”且水/岸一致（`#keepsFooting`，`:141-157`），只更新版本号不重建；否则整图重建。水位变化（`features`）会立即触发全量 `rebuild()`（`simulation.ts:785-791`）。
7. **运动**（`agents/movement.ts:174-247`）：`moveAlong` 每 tick 沿当前 waypoint 前进 `min(距离, 速度×地形速度因子×dt)`；地形速度因子是地面 `walkSpeed` 或水中 0.45（`:277-290`）；到达判定 `hasReachedWaypoint`（`:249-275`）：最后一点用 `arrivalDistance`（默认 1.2m），中间点 <0.4m 必到、或 <6m 且当前位置/下一点都不在桥上且 `navigation.isClear(mover,next)`（提前切点）。`tryStep`（`:291-311`）依次尝试 `DEFLECTIONS = [0, ±0.6, ±1.2, ±1.9]` 七个方向绕障，探测距离 `max(step, 2.5)`；若被挡且偏转 ≤0.7 且不在逃水中，尝试 `startHop` 跳过小沟/溪（`planHop`）；向上坡走会按 `1/(1+(rise/run)*1.6)` 减速（`uphillSlowdown`，`:467-473`）；障碍缓存每移动超过 4m 才向 `ObstacleMap.near` 重询（建筑圆 + 树半径 `radiusPerMeter×height`，`world/obstacles.ts:57-92`）。卡住 2.5 秒 `replan`：若距目标比历史最近距离少 2m 以上才清零 `futileReplans`，否则累计，3 次无进展就 `giveUp`（`:562-594`）。

**复杂度与取舍**：area 级 A* 节点数约为 `(640/4)² ≈ 25,600` 个块内的可走连通片（通常几千），cell 级 A* 只在一到数个相邻 40m 块内展开，因此单次寻路通常远小于全图 A*。代价是 `route()` 的 `#refineLeg` 用 `allowedStamp` 限制搜索区域（`:341-350`），如果区域内被新障碍（如新建建筑占格）堵死，需要依赖 area 边的重建或 `replan` 重新搜索；`#searchCells` 可能返回 null 时退化为 `[to]` 直连（`#refineLeg:352-354`），人物再靠 steering 硬绕。

### 4.8 取放与神力（“上帝之手”）

- **抓取**（`simulation/hand/`）：可抓种类 `GRABBABLE_KINDS = ["animal","person","plant"]`（`hand/grab-target.ts:4`）；`GRAB_HANDLERS[kind]` 提供 `lift/carry/canPlace/place/putBack`（`simulation.ts:467-530`）；被抓的对象在 `SocietySystem.#heldId`/`FaunaSystem.#heldId` 中记录并从 AI 更新中跳过（`society.ts:554-556`、`fauna.ts:176-178`）。`held` 状态随帧发给渲染端显示放置圈/阻塞色（`world-renderer.ts:287-298`）。神庙/泉眼/桥面格被 `occupancy` 预留为负数常量（`NO_BUILDING=-1`、`MONUMENT_GROUND=-2`、`SPRING_GROUND=-3`、`PLOT_GROUND=-4`、`CROSSING_GROUND=-5`，`world-state.ts:35-39`），防止建筑与植物侵占。
- **神力注册**（`powers/power-registry.ts:36-77`、`content/powers.ts`）：29 个神力 ID 映射到类型化处理器 `PowerHandler<Id>(target, parameters, services) → PowerOutcome`（`powers/power-handler.ts:25-31`）；参数由 zod schema 定义并携带默认值/范围/单位/标签，供参数面板自动生成 UI（`content/parameters.ts`、`features/powers/power-settings.tsx`）。`PowerTarget{seconds, strokeStartHeight, x, z}` 中 `seconds` 是本次调用覆盖的真实时长（点按为 0、笔刷为帧 dt），因此 `raise/lower` 的抬升量 = `(14 + 0.25×radius) × (strength/0.6) × seconds`（`land-powers.ts:20-24, 63-78`）。
- **笔刷**：`beginStroke` 在起点立即施加 `FIRST_STROKE_SECONDS = 1/30` 秒，之后每个 `#applyStroke(wallSeconds)` 用当前指针位置；`moveStroke` 只改坐标（`simulation.ts:49, 434-465, 732-742`）。因为 `#advanceClocks` 用墙钟秒驱动，暂停时拖笔刷仍会持续塑形。
- **地形编辑原语**（`simulation/world/terrain-editing.ts`）：`cellsInArea` 枚举圆内格（含 `column/row/distance`）；`brushFalloff = 0.5+0.5cos(d/R·π)`（`:74-76`）；`raiseTerrain` 对每格 `setHeight(h + amount×falloff)` 并把旱湖沙地变成泥土（`firmUpDriedLakebed`，`:91-142`）；`flattenTerrain` 向 `targetHeight`（笔刷开始高度）插值并衰减 `carving`（`:144-164`）；`smoothTerrain`、`levelGround`、`carveCrater`、`swellCone` 同类。每次编辑后 `world.finishHeightEdit(region)` 递增 `heightVersion`、标记 `heightChanges/footingChanges`（`world-state.ts:523-534`）。`setHeight` 会把 `baseTemperature` 按 `altitudeChill(旧)-altitudeChill(新)` 同步修正（`:510-521`），且下挖深度受 `minimumEditHeight` 保护（低于原始最低点不超过 60m + 岸边余量，`:45, 504-508`）。
- **灾害循环系统**（除即时 `explode/carveCrater` 外，多为跨 tick 状态机）：
  - **龙卷风** `TornadoSystem`：`chartPath` 预生成以风速为偏向的随机游走折线（`tornado-path.ts` 的 `tornadoPositionAt` 按时间采样），每 tick `rage`（`tornadoes.ts:99-122`）：核心半径 `0.55R` 内拔树（概率 `2.4×force×(1-d/core)`）、整半径内吹灭火焰（`blowOut`）、卷人卷动物、核心伤害（人 0.45/s、动物 0.9/s、建筑 60/s）、吓跑 4R 内动物、写 `DangerZone` 1.2R。路径点不落地为网格，存档只需 `{age, path[], radius, strength}`（`saved-world.ts:173-187`）。
  - **火山** `VolcanoSystem`（`powers/volcanoes.ts:9-45, 114-120`）：前 `SWELL_SECONDS=6` 秒按 `smoothstep` 抬升锥体（`swellCone`）；喷发时长 `20 + 50×strength` 秒，2–6 条熔岩舌沿坡推进；熔岩遇水止步并记 `quenchedCell`、产生蒸汽；冷却 `COOLING_SECONDS=40` 秒；喷发中还会抛射火山弹（`bombBudget`、`BOMBS_PER_SECOND=1.6`）。熔岩格子以 `Map<cell, heat>` 保存在 `Volcano` 内并随快照保存（`saved-world.ts:97`）。
  - **黑洞** `BlackHoleSystem`（`powers/black-holes.ts:17-50`）：吸入人群/动物的引力速度随距离在“核心 1.3×半径/秒 到 边缘 0.55×半径/秒”线性插值，进核心 14% 半径即被吞噬（死亡原因 `gravity`，不生成尸体）；地形按 `EROSION_STAGES=5` 阶段崩解下沉，最后汇水成盆地；水体/建筑/植被分阶段清除（`consumeCell`，`:73-90`），并把被吸入物作为 `BlackHoleInflowEffect.sources`（≤32）发给渲染层做螺旋流特效（`effects.ts:29-51`）。
  - **下落核弹** `FallingBombs`（`powers/falling-bombs.ts:6-80`）：用模拟 tick 计时 `BOMB_FALL_TICKS=44`（4.4 秒游戏时间），暂停时冻结、中途可存档（`durationTicks/remainingTicks`），每 tick 递减，到 0 调 `explode({catastrophe:"nuclear", power:3, radius,...})`。旧存档缺 `durationTicks` 时按 `ORIGINAL_BOMB_FALL_TICKS=28` 兼容（`:7, 20`）。
  - **爆炸/陨石/核爆统一** `explode`（`powers/explosions.ts:37-130`）：`reachScale = 0.85+0.15×power`，陨石/爆炸/核爆共用弹坑深度 `radius×0.3`（power>1.5 再×1.25）、核心 `85%` 半径内水多则视为“水上爆炸”（`isMostlyWater`），植被拔倒/烧焦、四散火种按远近给 0.9→0.12 的点燃概率，并对纪念碑/建筑/人/动物施加范围伤害与 `DangerZone`。
  - **闪电** `strikeLightning`（`powers/lightning.ts:89-114`）：半径 20m 内按 `ignitionChance` 点燃并加 `scorch=0.5`；14m 内人伤害 3、动物 6；18m 内建筑点燃；200m 内动物受惊；自然闪电（`isNatural`）落在湿格（>0.5）时以降水概率被雨浇灭（`:35-41`）。

## 5. 宏观系统

Ashfolk 的“宏观”介于 WorldBox 的国家/文明模拟与 RimWorld 式小社群之间：**没有国家、文化、宗教机构、贸易或外交条约体系**，宏观由 10 个以内的部落（`MAXIMUM_TRIBES=10`）的库存、知识、人口、建筑、领地摩擦、双边关系与袭击构成，所有宏观量都落实为具体的人/建筑/格子。

- **部落（`Tribe`）** 是唯一的宏观主体（`tribe.ts:69-98`）：`stock`（19 种资源）、`technologies`（Set）、`eraIndex`、`knowledge`、`faith`、`memberCount/births/deaths`、`fields/plots`、`buildings` 索引、`lastScarcity`（5 种搜寻资源冷却）、`postponed/stalled`（建筑搁置）、`timers`（出生/作物/每日/规划计时）、`isMigrating/migrationStartDay`、`originId`（亲属关系）、`tools/armory`（工具与武器材质）。这些字段整体 `structuredClone` 进快照（`society.ts:83-93`）。
- **经济闭环**：资源来自采集（浆果/果/鱼/猎/农/矿/采黏土），经 `DeliverJob` 搬回营地入 `stock`（`jobs/deliver-job.ts`）；消耗于建造（一次性扣成本）、制作（配方输入）、吃（`takeFood` 按 `EATING_ORDER` 优先吃鱼/肉/浆果等易腐食物，`stock.ts:10, 56-71`）、袭击口粮与分家携带。仓储决定腐烂：基础容量 40，`storehouse` 与 `granary` 提供额外容量并分别把腐烂系数乘 0.35/0.4；`pottery` 每 10 件把系数向 0.75 拉近；超容量腐烂 ×4（`stock.ts:11-15, 114-139`、`tribe-life.ts:115-148`）。
- **职业与科技耦合**：科技解锁新工作选项（钓鱼/狩猎/农耕/制陶/采矿/制作/种植/采摘），新工作产出资源又满足下一科技的 `needs` 与建筑成本，形成“知识 → 科技 → 新工作/建筑 → 更多资源 → 更多知识”的正反馈；知识上限被材料门槛截留（`tribe-life.ts:101-109`）是防止“先点满科技再补资源”的关键闸门。
- **领地与摩擦**：`rivalry/territory.ts` 的 `Claim` 由部落已完成建筑生成；`land-friction.ts` 的 `chafeAtBorders/watchTrespass` 在有人越界或营地过近时给关系加 grievance；`relations.ts` 的 `aggrieve` 同时扣 `standing` 并记录 `lastGrudge` 类型（`blood/burning/hunting/land/plunder/trespass`，`relations.ts:23, 91-95`）。这些 grievance 正是 `raidUrgency` 的输入。
- **宏观-微观耦合点**：`SocietyContext`（`society-context.ts:23-38`）把 `buildings/chronicle/effects/environment/fauna/fire/hazards/identifiers/navigation/people/random/rivalry/rules/world` 一次性注入；`PersonTick{context, person, seconds, tribe}` 是每 tick 微决策的唯一入参（`:40-45`）。宏观的“知识/库存/关系”只通过工作可用性（`offer`）与任务生成影响个人，个人只通过 `stock` 增减、`addPerson/kill`、`completeConstruction` 等函数回写宏观。
- **编年史 `Chronicle`**（`simulation/chronicle.ts`）：18 个分类（`arrival/beast/birth/building/death/discovery/era/feud/fire/food/gift/hunt/migration/peace/raid/split/warning/weather`，`:1-20`），每条 `{category, text, tribeId, x, z, day, id}`；worker 每帧 `takeEntries()` 交给主线程，主线程保留最近 `CHRONICLE_HISTORY_LIMIT=300` 条（`game-session.ts:13, 260-269`），并以“通知”形式把部分类别弹到 HUD（`world-store.ts:12-22, 108-125`）。这是“历史叙事”层的最小实现，没有事件因果图或统计曲线。
- **升级方向（未实现，`docs/roadmap.md` “Next: Deeper tribes”）**：疾病在营地与兽群传播、医者；外交（同盟/贸易协定/联姻/朝贡）；信仰塑造选择与对神力的反应。也就是说**宏观深度是该项目明确的短板与路线图项**，并非被遗漏。

## 6. 关键数据模型与数据结构

### 6.1 世界状态 `WorldState`（`simulation/world/world-state.ts:150-230`）

`WorldState` 是全模拟共享的“网格单例”，构造自 `GeneratedWorld`：

| 字段 | 类型 / 布局 | 说明 |
|---|---|---|
| `grid` | `WorldGrid` | 网格尺寸与坐标换算（640×640） |
| `terrain` | `TerrainData`（12 个 typed array，`world/terrain-data.ts:19-32`） | 高度 `Float32Array`（米）、`waterSurface`（`NO_WATER=-10000` 表示无水）、`baseTemperature`、`ground`/`biome`/`riverStrength`（Uint8）、`carving`、`coastDistance`、`dryness`、`moisture`、`variation`、`woodland` |
| `fields` | `SurfaceFields`（8 个 Float32Array） | `crop, fire, fuel, heat, scorch, snow, trodden, wetness`（`world-state.ts:61-70`） |
| `canopyFuel` / `initialCanopyFuel` | `Float32Array` | 每格树冠燃料与着火前基准（用于冠火比例判定与演替） |
| `disturbedDay` | `Float32Array` | 最近被火/爆炸/清除扰动的日期（演替年龄） |
| `occupancy` | `Int32Array` | `NO_BUILDING=-1` 或建筑 ID / 负常量（遗迹/泉/田/桥） |
| `cropCodes` | `Uint8Array` | 作物种类 + 围栏位编码（渲染用） |
| `recovering` | `CellSet` | 正在等待演替的格子 |
| `vegetation` | `VegetationStore` | SoA 植物存储（§6.2） |
| `water` | `WaterFeatures` | `lakes/rivers/springs/waterfalls` 对象列表（非逐格） |
| `crossings` | `readonly Crossing[]` | 桥/浅滩；`CrossingIndex` 加速点查询 |
| `monuments` / `monumentConditions` | 数组 | 遗迹与损坏/淹没状态 |
| `deposits` | `readonly Deposit[]` | 矿藏/黏土点 |
| `obstacles` | `ObstacleMap` | 建筑 + 树障碍查询 |
| 变更追踪器 | `RowChangeTracker`/`RegionChangeTracker` | `surfaceChanges, surfaceEdits, groundChanges, heightChanges, waterLevelChanges, footingChanges`（`world/change-tracking.ts:54-133`） |
| 版本号 | `heightVersion/waterVersion` | 地形/水位每次修改递增，驱动掩码缓存与导航增量判定 |
| `generationFingerprint` / `legacyFingerprint` | number | 生成指纹（§9） |

**快照策略：对“重新生成的基础层”存稀疏差分**。`WorldSnapshot`（`world-state.ts:85-100`）中 `terrain` 的 6 个可编辑层（`baseTemperature, carving, ground, height, riverStrength, waterSurface`，`SAVED_TERRAIN_LAYERS`，`:52-59`）以 `sparseDifference(current, generated)` 存为 `SparseValues`；`fields` 中 `crop/fire/fuel/heat/scorch/trodden` 为稀疏差分，`snow/wetness` 为稠密全量（`DENSE_FIELDS`），`occupancy/cropCodes/canopyFuel/initialCanopyFuel/disturbedDay` 也存稀疏差分（`:232-272`）。加载时先 `generateWorld` 重建基础世界，再 `WorldState.restore` 逐层 `applySparse` 覆盖差异（`:274-331`）。原因（`docs/plan.md` “Saves come first”）：整张 640² 地图的 12+8 个 float 数组全量存要数十 MB/档，而玩家实际改动通常只有几块；代价是**存档正确性强依赖生成器不变**，因此引入生成指纹（§9）。

### 6.2 植被存储 `VegetationStore`（`world/vegetation-store.ts`）

- **SoA 通道**：`bornDay, fruit, height, rotation, seed, x, z`（Float32Array）+ `species, state`（Uint8Array），容量 `round(cellCount*1.25)`（默认约 512,000 槽），`#count` 为最高占用水位，空的槽通过 `#freeSlots` 栈复用（`:86-129, 543-560`）。
- **每格链表**：`#firstInCell: Int32Array(cellCount)` + `#nextInCell: Int32Array(capacity)`，`add/remove` 时 `#linkToCell/#unlinkFromCell`（`:638-673`）；因此查询“某格植物”是 O(该格植物数)，而不是扫描全表；`canopyFuelInCell` 通过遍历链表累加 `canopyFuel`（`:308-319`），写回 `WorldState.canopyFuel[cell]`。
- **状态机**：`PlantState = {Alive:0, Burnt:1, Removed:2, Fallen:3}`（`:5-10`）；`burn` 记 `#burntDay` 并入 `#burntQueue`（`{day,index}` 数组，按天有序，`takeBurntBefore` 用过界扫描 + 定期压缩 `BURNT_QUEUE_COMPACTION=1024`，`:260-280, 500-508`）；`fell` 记倒伏朝向与天数，`detach/attach` 用于“手持植物”。
- **变更导出**：所有写操作把索引加入 `#changed: Set<number>`；`takeChanges()`（`:386-407`）若有变化则构造 `VegetationPatch`：`indices: Int32Array` + 每个通道按索引紧缩的 `Float32Array`/`Uint8Array`（`count = indices.length`），通过 Comlink 转移给主线程；`WorldMirror` 的 `MirroredVegetation.apply(patch)` 按索引写回镜像数组并按 `GROWTH_FACTOR` 扩容（`game/world-mirror.ts:44-112`）。这是“增量同步”在实体层的体现。
- **快照**：`snapshot()`（`:423-441`）保存所有通道的**完整数组**（`Float32Array.slice()` 等）+ `cell/nextInCell/freeSlots/nextInCell` 结构 + `aliveCount/burntQueue`；因为植物不是从生成确定性重建的（可能被玩家改变物种/位置），所以不走稀疏差分。`restore` 重新 `#relinkCells()` 与 `#rebuildBerryBushes()`（`:443-480`）。

### 6.3 活跃集合 `CellSet`（`world/cell-set.ts:1-87`）

`CellSet` 是一个 O(1) 增删、无重复、可原地压缩的整数集合：`#cells: Int32Array(cellCount)` 紧密存储成员、`#isMember: Uint8Array(cellCount)` 去重标记、`#size` 计数。`retain(keeps)` 双指针原地保留（先遍历旧区间，再把遍历中新增的成员搬到末尾）；`sort()` 在小集合（<10% 容量）时直接对数组排序（`LARGEST_SORTED_SHARE=0.1`），大集合时线性扫描 `#isMember` 重建；`values()` 返回 `subarray(0,size)` 避免复制。它被 `FireSystem.#burning/#heated`、`WorldState.recovering` 等使用；`fire.update` 以 `retain` 完成“边更新边剔除熄灭格”并返回空数组时快速退出（无活跃格时 O(1)）。

### 6.4 变更追踪与帧打包（`world/change-tracking.ts`、`simulation/frame-packing.ts`）

- `RowChangeTracker` 只有 `Uint8Array(rowCount)` 一位/行；`takeRuns()` 把连续置位行合并为 `{firstRow, rowCount}` 并清零（`change-tracking.ts:81-105`）。供地表/地面/地面编辑使用（一行 640 格，按整行传输虽粗但实现简单）。
- `RegionChangeTracker` 把多次 `markRegion` 合并为一个最小包围盒 `{firstColumn, firstRow, lastColumn, lastRow}`（`:108-133`）；供高度/水位补丁使用，但 `[推断]` 若玩家在岛对角两次小编辑，包围盒会退化为接近全图，此时 `packRegion` 会传输整个包围盒（无稀疏跳过）。
- 帧格式（`frame-packing.ts:44-160`）：每格地表 4 字节（`SURFACE_CHANNELS=4`：Snow/Wetness/Scorch/Fire 按 0–255 量化，`world/terrain-data.ts:1-8`）；每格地面 4 字节（Ground/Crop/Trodden/CropKind）；`packChangedSurfaceRows` 把本帧行与上次发送的缓冲区逐字节比较，只输出真正变化的子行段（`:58-86`）。人物与动物以 `Float32Array` 打包（`world/agent-buffers.ts` 定义 `PERSON_STRIDE/ANIMAL_STRIDE` 与字段位置，`frame-packing.ts:55-58`）。因此“常态帧”通常只有几百字节到几 KB 的数值变化。

**内存量级估算 `[推断]`**：640² = 409,600 格；一个 `Float32Array` 约 1.56 MiB、`Uint8Array` 约 0.39 MiB。按 `TerrainData` 约 8 个 Float 层（12.5 MiB）+ 4 个字节层（1.56 MiB）、`SurfaceFields` 8 个 Float（12.5 MiB）、`canopyFuel/initialCanopyFuel/disturbedDay`（4.7 MiB）、`occupancy`（1.56 MiB）、`CellSet` 两个（≈3.1 MiB 每个，Fire 有 2 个）、`recovering`、`NavigationGrid` 的 `cellCost(Float32)/cellScore(Float64)/多组记录 Array`（约 1.56+3.1+若干 MiB）以及 `LandAreas` 数组，worker 常驻内存在 **数十 MB 量级**；768² 大岛约为其 1.44 倍。植被 512k 槽 ×（7 Float + 2 Byte）≈ 15 MiB；加上 `#firstInCell/#nextInCell/cell` 约 5 MiB。这也解释了为什么“大数组保留在 typed array、实体用对象”是项目的核心取舍。

### 6.5 数据目录与类型约束（`src/content/`）

- `BUILDING_KINDS` 15 种（`content/buildings.ts:4-20`），`BUILDINGS: Record<BuildingKind, BuildingDefinition>` 字段：`burnTime, capacity, cost, footprint, health, name, role, steepestSlope, storage, technology, work`（`:30-42`）；`role ∈ {craft, dwelling, enclosure, fire, mine, shrine, store}`。用 `Record<Kind, …>` 保证新增枚举成员时 TypeScript 报错（`docs/plan.md:22-23`）。
- `TECHNOLOGIES` 19 项（`content/technologies.ts:40-174`）、19 种资源（`content/resources.ts:1-24`，含 `spoilagePerDay` 与 `isKeptInGranary`）、8 个配方（`content/recipes.ts:19-92`）、6 种作物、4 种矿藏（`content/deposits.ts:23-60`）、5 种动物、13 个生物群系、19 种地面（含 `fuel/flammability/fertility/regrowth/walkSpeed/grass/holdsTrees` 及四季颜色，`content/grounds.ts:32-130`）、9 种天气、6 个时代、29 个神力、世界规则 5 组 21 个可调参数（20 个倍率乘数 + 1 个 0–100 百分比）（`content/world-rules.ts:4-59`）。
- 世界规则用 zod 定义并带 `multiplier(label, description, max, min)` 元数据，UI 设置面板按 `worldRulesSchema.keyof().options` 自动分组生成（`features/world/world-store.ts:24-26`、`features/settings/world-rules-section.tsx`）；`readWorldRules` 校验失败回退默认值（`content/world-rules.ts:69-79`）。这是“数据驱动参数”的轻量做法，不是完整的编辑器/Mod 系统。

## 7. 架构范式与解耦机制

### 7.1 范式判定：四层混合，而不是任何单一“纯净”范式

按代码占比与耦合方式，Ashfolk 属于 **“OOP 系统类 + 数据目录（Type Object）+ SoA 网格 + 消息边界”** 的混合架构：

1. **世界网格是 SoA typed array**：地形、地表字段、植被、导航代价全部按通道拆成 `Float32Array/Uint8Array/Int32Array`，没有 `Cell` 对象（§6）。每格访问是索引运算，缓存友好，便于整块 `transfer` 或 `applySparse`。
2. **实体与系统是 OOP**：`Simulation` 持有约 20 个系统对象（`FireSystem, SurfaceSystem, WeatherSystem, FaunaSystem, BuildingSystem, SocietySystem, RivalrySystem, VolcanoSystem, WaterRecomputation, NavigationGrid, ...`，`simulation.ts:186-247`），系统之间通过构造函数注入 `WorldState/IdentifierSource/Chronicle/EffectLog` 或统一 `SocietyContext/PowerServices`（`society-context.ts:23-38`、`powers/power-handler.ts:16-23`）。
3. **数据目录是 Type Object**：`content/` 下的 `Record<Kind, Definition>` 表是唯一“配置源”，逻辑通过 `kind` 查表（`BUILDINGS[kind].cost`、`ANIMALS[kind].runSpeed`、`CROPS[kind].growSeasons`、`RECIPES[recipe]`、`TECHNOLOGIES`、`POWERS`）。
4. **跨层通信是消息与边界**：命令（zod 判别联合）单向进 worker；帧（`SimulationFrame`）单向出 worker；没有双向共享可变状态；`WorldMirror` 是主线程唯一的模拟副本。

`docs/plan.md:48-79` 的 “What hurts” 作者自述总结了这套架构的真实代价：新增一个神力要改 4 处（`content/powers.ts` 的目录、`power-registry.ts` 的处理器表、`features/powers/power-icons.ts:4` 的 `POWER_ICONS`、`design/game-icon-sources.ts` 的图标资产映射；另加 `GRAB_HANDLERS`（`hand/grab-handlers.ts:194`）用于可抓物）；元素交互按“对”硬编码（雨/雪调用 `fire.douse`、龙卷风自己写 `blowOut`、燃烧建筑直接加热邻格）；`Simulation` 是 969 行的“上帝对象”（当前快照已从 919 行增长到 969 行，见 `wc -l` 与 `simulation.ts:1-969`）；`frame.ts`、`FrameBuilder`、`frameBuffers` 三处同步帧字段；`rendering` 有 33 处导入 `game/world-mirror.ts`，`features` 互导约 60 处。

### 7.2 已落地的解耦机制

- **Worker 门面**：`createSimulationWorkerApi`（`workers/simulation-worker-api.ts:131-196`）只暴露 `advance/createWorld/loadWorld/saveWorld` 四个方法，内部持有唯一的 `running: {request, simulation}`。`SimulationConnection` 接口（`game/simulation-connection.ts:10-17`）把队列化命令、RPC 失败处理、销毁与重连隔离在 `WorkerSimulationConnection` 中，`GameSession` 只依赖接口（可被测试替身替换）。
- **命令校验与时间戳**：所有外部输入必须经 `readCommand`（`commands.ts:85-95`），未知/越界参数被丢弃并 `console.warn`；`GameSession.send` 记录命令相对当前 `#pendingSeconds` 的时间（`game-session.ts:111-130`），`GameSession.update` 按序转发（`simulation-connection.ts:44-48` splice 出队列）。
- **表现与模拟事件解耦**：模拟侧只写 `EffectLog`（`simulation/effects.ts`，纯数据联合类型：箭头、爆炸、闪电、龙卷、火山、黑核、核弹、余烬、水花、祝福等），渲染侧 `EffectView.add(view.effects)` 消费（`world-renderer.ts:320-396` 中的 `#updateEffects`）；模拟不知道 three.js 的任何类。编年史、通知（`#notices`，神力被拒原因等）同样以增删列表跨帧传递。
- **渲染读镜像而非模拟**：`WorldMirror` 只持有渲染需要的数组（terrain 快照、surface、ground、vegetation、water、frame）并对变更标记 `heightChanges/waterLevelChanges/...`（`world-mirror.ts:168-193`）；`WorldChangeReader.take()`（`rendering/world-changes.ts:22-37`）把这些标记消费成一次渲染更新集合，`WorldRenderer.#applyChanges` 分发给各视图（`world-renderer.ts:428-462`）。
- **共享规则只有一个实现**：`hasWater/touchesWaterCell`（`world/terrain-sampling.ts` / `water.ts`）是种植、返绿、草与水面着色共用的“水规则”；AGENTS.md 强调这条规则防止“植物长在河里”（`AGENTS.md:56-57`）。`generationFingerprint` 一处实现同时用于存档与测试金值。
- **UI 与引擎的桥**：UI 只通过 `app/use-engine.ts` 的 `sendCommand` 与 `features/world/world-store.ts` 的 `connectWorldStore(feed)` 读写；`world-store` 把帧节流到 `REFRESH_MILLISECONDS=125` 毫秒（有新闻时立即刷新，否则尾随定时器），并避免 `rules` 未变化时触发 React 重渲染（`keptRules`，`world-store.ts:9, 68-85, 156-199`）。
- **确定性的“边界纪律”**：`AGENTS.md:53-55`、`docs/plan.md:126-148`。所有模拟随机来自 `createRandom(seed)`（`shared/random.ts`，基于 pure-rand 的 `xoroshiro128plus`，构造时丢弃 4 个预热值，`random.ts:4, 72-80`），各系统用不同常数派生种子（`Simulation.random = seed*5+17`、生成 `seed*7+3`/`seed*11+5`、rivalry `seed*13+101`、fauna smallGame `seed*43+11`、succession `seed*19+11`、beast chase `seed*59+23`）；无放回的确定性哈希用 `hashToUnit(a,b,c) = fract(sin(a*127.1+b*311.7+c*74.7)*43758.5453123)`（`shared/math.ts:52-56`）。`docs/plan.md:126-148` 已指出其缺陷：派生流依赖抽取次序、`hashToUnit` 有格点碰撞且依赖各引擎 `Math.sin`，提出改为 `createRandom(mix32(worldSeed, fnv1a32(system.id)))` 与整数哈希 `unitHash(seed, tick, cell, fnv1a32(rule.id))`——但 `DOCS-DELTA.md:84-86` 确认这仍是提案，**未落地**。

### 7.3 规划中的目标结构（未实现）

`docs/plan.md:182-224` 的 Target structure 把 `src/` 重组为 `shared/content/world/elements/generation/simulation/{core,nature,agents,fauna,society,hand}/mirror/modules/models/rendering/audio/game/...`，并设计“属性-反应”模型（`docs/plan.md:385-508`）：参考《塞尔达传说：旷野之息》的化学引擎、Noita 的 `materials.xml` 反应表、The Powder Toy 的元素字段，让火/水/冰/风/电等“元素”通过格子的“属性（property）”相互作用（例如 `fire` 只声明 `douses: water`，`rain` 不需要知道 `fire.douse`），规则只在活跃格上跑。该蓝图尚未编码，但 README/文档（`DOCS-DELTA.md:84-86`）明确把它列为路线图。这说明项目当前是**“结构上清晰分层、扩展上仍需手工牵线”**的中间状态；我们在自研时可直接吸收其“单注册表 + 数据属性”目标而不必重走手工四连改。

## 8. 性能优化、并发与 GPU

### 8.1 模拟侧

| 手段 | 实现 | 锚点 | 代价/边界 |
|---|---|---|---|
| 固定 10Hz tick + 每帧最多 40 tick + 积压裁剪 | `TICK_SECONDS=0.1`、`MAXIMUM_TICKS_PER_ADVANCE=40`、`#tickBacklog` clamp 到 0.1s | `tick.ts:1`、`simulation.ts:46, 644-659` | 长时间卡顿（>0.25s 墙钟）会丢弃游戏时间，不会“追帧爆炸” |
| 墙钟/游戏钟分离 | 笔刷/降雨/水位/任务用 `wallSeconds`；世界演化用 `playingSeconds*speed` | `simulation.ts:578-614, 644-648` | 暂停仍可塑形，但 `hasRealTimeWork` 为真时仅按墙钟限制 0.25s/帧 |
| 背压（单在途 RPC）+ 帧合并 | `GameSession.#request` 非空不发起；`#pendingSeconds` 累积到 tick 边界或最多 1s 才发 | `game-session.ts:147-164, 214-229` | 高倍速下 RPC 频率仍由主线程刷新驱动；帧间隔 clamp 0.1s（`game-engine.ts:27,337`） |
| Worker 隔离 + 零拷贝 | 模拟在 `simulation-worker.ts`；`transfer(frame, uniqueArrayBuffers(frameBuffers(frame)))`；可转移清单含 people/animals/burning/rows/patches/vegetation | `workers/simulation-worker-api.ts:70-105, 151-153` | 每次 `advance` 会把列出的 buffer 从 worker 分离，worker 端随后重新分配；因此 `FrameBuilder` 每次 `FrameBuilder.build()` 都新建 `Int32Array.from(...)`/打包数组（`frame-builder.ts:32-70`） |
| 活跃集 | `CellSet` 只遍历燃烧/受热/恢复中格；`fire.update` 无活跃格时 O(1) 返回 | `world/cell-set.ts:31-69`、`fire.ts:148-175` | 集合内每格仍做 8 邻域传热，火势极大时 `CellSet` 生成成本线性上升 |
| 时间切片 | `SurfaceSystem` 每 tick 只更新 `ROWS_PER_TICK=32` 行（640 行 20 tick 扫完），按 32 格段缓存“已稳定”直接跳过；降水时整行更新 | `surface.ts:8-10, 178-235, 277-316` | 非降水/非稳定状态的变化最多延迟 2 秒游戏时间才反映到地表（例如火后燃料回补、雪融） |
| 变更追踪 + 增量帧 | 行位图 + 区域包围盒 + 植被索引集合；`packChangedSurfaceRows` 再与上次发送缓冲逐字节比对 | `change-tracking.ts:54-133`、`frame-packing.ts:58-130` | 区域包围盒对分散编辑会退化（§6.4）；行级粒度对单格改动偏粗 |
| 导航重建节流 | 每 50 tick 检查；仅高度变化且 `#keepsFooting` 为真时跳过；`footingChanges` 清空 | `navigation.ts:52-73, 141-157`、`simulation.ts:635-637` | 任何水位特征变化、桥变化、或坡度跨越可行走阈值都触发全图 `rebuild()`（区域洪泛 + 边扫描 + 区域 BFS，`land-areas.ts:99-113`）——大改地形期间这是主要 CPU 成本 `[推断]` |
| 障碍查询缓存 | `Mover.nearbyObstacles` 仅在移动 ≥4m 或新目标时重扫；`ObstacleMap.near` 按圆包围盒枚举格内植物 | `movement.ts:408-426`、`obstacles.ts:57-92` | 每次 `near` 仍枚举圆内每格链表；树密集区每次重扫成本不低 |
| 实体数量线性扫描 | `SocietySystem.membersOf`、`nearestPerson`、`livingWithin`、`damageArea`、`#updatePerson` 等按 `#people` 数组全量遍历（`society.ts:221-246, 398-464, 492-495`）；动物同理 `fauna.ts:270-330` | 同左 | 人物/动物数量少（3 部落×7 人起，10 部落规模约百人级）时这不是问题；若做 WorldBox 式数千实体，必须换空间哈希 `[推断]` |
| 数据体积控制 | 世界状态比对象轻一个数量级；快照对生成基础层做稀疏差分；存档仅存变化 | `world-state.ts:232-272` | 生成器变更会使差分失配（§9） |
| 确定性计算 | 液滴侵蚀、汇流、植被撒布均按固定顺序与种子随机；植被初始按格 `hashToUnit`（无需保存状态） | `erosion.ts:106-147`、`generation/vegetation.ts:59-112` | 跨 V8 引擎不保证逐位一致（`Math.sin` 等），文档承认仅“within V8”（`docs/plan.md:146-148`） |

**实测数字**：仓库没有 benchmark 或帧时间日志，只有视觉回归场景（`tests/scenes.ts`）和带 `?quality=high` 的可复现 URL（`AGENTS.md:24-30`）。因此所有“快/慢”判断均为设计分析与代码推断，无实测数据支撑。

### 8.2 主线程与渲染

- **帧节流 `FramePacer`**（`game/frame-pacer.ts:1-40`）：失焦时 30fps；有焦点且 1.5 秒内有过输入/相机移动时目标间隔为 0（即跟随 rAF 满帧）；空闲时 60fps；允许提前 2ms 触发。`GameEngine.#frame` 在每帧先测帧耗时给 `ResolutionGovernor`，再决定是否 `#resize`（`game-engine.ts:321-359`）。
- **动态分辨率 `ResolutionGovernor`**（`game/resolution-governor.ts:1-70`）：指数平滑平均帧时（`FRAME_SMOOTHING=0.08`）；超过 22ms 且已稳定 1.5 秒则像素比 ×0.85（最低 0.5，且不低于设备 DPR×0.75）；低于 18ms 且 6 秒未变则恢复 ×1/0.85；录制/截图时 `hold` 锁定（`game-engine.ts:359-365`、`world-renderer.ts:302-307`）。这是纯渲染侧的自适应，不影响模拟。
- **三档画质 `RENDER_QUALITY`**（`rendering/render-quality.ts:17-51`）：`high/medium/low` 分别配置 `agentDetail`（1.3/1/0.6）、`cloudCount`（64/46/28）、`grassClumpsPerSide`（288/208/0，low 直接不建草）、`hasAntialias/hasBloom`、`maximumPixelRatio`（2/1.5/1）、`shadowMapSize`（4096/2048/1024）、`terrainDetail`（1.3/1/0.6）、`vegetationDetail`（1.3/1/0.55）。
- **地形/水面补丁 LOD（核心 GPU 策略）**：
  - `TerrainView` 用两个 `PatchGrid`：内陆（`pieceCells=PATCH_CELLS`）与海岸（`COAST_PIECE_CELLS=16`，在岛轮廓处裁剪的材质）（`rendering/terrain/terrain-view.ts:27-86`）。
  - `PatchGrid`（`rendering/terrain/patch-grid.ts:79-203`）把地图按 `PATCH_CELLS` 切块，每块用 `#measure(region)` 生成若干“pieces”（第一列/行 + 材质 + 高度包围盒）；每档细节层级（`PATCH_STEPS`）各有一份 `InstancedBufferGeometry`，`origin` 为每实例的 `(firstColumn, firstRow)`。每帧 `update(camera, frustum, detail, sharedLevels?)` 对每块做视锥裁剪并调用 `levelWithin(到块包围盒距离, PATCH_LEVEL_DISTANCES, detail)`（`rendering/view-input.ts:13-21`），只有层级变化时才 `#refillOrigins` 重填实例并设 `instanceCount`（`patch-grid.ts:123-185`）。**地形与水面共用同一份 `patchLevels`**（`world-renderer.ts:320-396` 的 `#terrain.update(...)` 后 `#water.update(..., #terrain.patchLevels)`），保证水陆边界在同一 LOD 下不错位（`AGENTS.md:59-60`）。
  - 高度编辑只 `remeasure(region)` 受影响的块（`terrain-view.ts:92-98`），配合 `WorldChangeReader.heightRegion`（`world-renderer.ts:428-462`）。
- **植被 LOD 与实例化**：`VegetationChunks` 按 `CHUNK_CELLS=16` 分块（每块 16×16 格 = 160m×160m），每块按 “物种:变体” 分桶存 `Float32Array`（`FLOATS_PER_PLANT=8`：高度比例、seed 扰动、state、fruit 等，`writePlantLook`，`vegetation-chunks.ts:25-28, 95-107`）；远距离层级把所有变体合并到同一“远变体”桶（`bucketGroups`，`:70-93`），且只保留 `SPARSE_SHARE = 1/3` 的植物（`isKeptWhenSparse`，`:109-111`）；只有 `takeChangedIndices` 变更的植物才重写。`tree-mesher` 为近/中/远层级生成不同网格（`BROADLEAF/BRANCH_SIDES/CONE_SEGMENTS/MAXIMUM_BRANCH_DEPTHS` 等表，`models/plants/tree-mesher.ts:33-65`）。
- **角色 LOD 与实例化**：`PeopleView`/`AnimalView` 按距离档（`LEVEL_DISTANCES = [70, 120, 420]×FIGURE_SCALE`，`rendering/agents/people-view.ts:57-61`）在 `PartBatches` 中合批渲染骨骼部件；角色数据来自 `frame.people/animals` 的 Float32 缓冲（位置、朝向、姿态码、携带物、武器、配色 seed）；动画是程序化关键帧（`human-clips.ts:20-80` 的手工关节角度关键帧 + `rig/` 的曲线/骨架/蒙皮权重），不依赖 glTF 资产。远景只画标记/精灵（`AgentMarkers`，`marker-look.ts`）。
- **云与大气**：`cloud-deck.ts`（1637 行，仓库最大源文件）与 `CloudView` 用 TSL 节点在 GPU 上生成体量云并支持拖拽（`world-renderer.ts:274-292` 的 `pickCloud/beginCloudDrag/moveCloudDrag/endCloudDrag`）；`Atmosphere` 管理太阳/月光、雾、颜色调色板、阴影贴图尺寸。云数量随画质 28–64。
- **TSL 着色器**：地形材质、水面（`water-material.ts`、`water-contours.ts` 用 4×子格等高线场描述河宽/岸线）、草（`grass-field.ts` 按 `grassClumpsPerSide` 的画质格点 + `UnderstoryField` 贴图）、耕地（`crop-field.ts` + `field-plan.ts` 把犁沟方向写入 `DataTexture`）都是 three.js WebGPU 的 TSL 节点图；`AGENTS.md:62` 提醒“大数不要进入 float 哈希，float32 超过 1600 万会丢精度”。
- **启动优化**：`WorldRenderer.warmUp()` 先渲染到离屏/预热（`warmUpScene`）并等待后台管线 `#pipelines.settle(LONGEST_WARM_UP_MILLISECONDS=15_000)`（`world-renderer.ts:309-319`），避免首帧卡顿；`EngineLauncher` 让“岛屿生成”与“下载/初始化引擎”并行（`DOCS-DELTA.md:13`）；音频预加载只包含 8 个交互音效（`world-sounds.ts:31-40`）。
- **音频**（`audio/sound-engine.ts:6-16, 81-118`）：主线程单个 `AudioContext({latencyHint:"interactive"})`，母线与 `ambience/effects/interface/music` 四条总线；效果声最多 `MAXIMUM_VOICES=24`，按响度/优先级抢占（`voiceToReplace`，`voices.ts`），每次播放带随机音高变化 `±0.05`；空间化用 `PannerNode` + 距离衰减 `ROLLOFF`，3D 监听位置取相机与地面焦点；持续声（火、熔岩、瀑布、工坊）通过 `emitters.ts` 按 80m 桶分组并限制同屏发射器数量（`world-sounds.ts:54-97, 25-29`），只有最近几个播放循环（`MAXIMUM_VOICES` 之外的循环由 `EmitterLoops` 管理淡入淡出）。音乐走独立 `HTMLAudioElement → MediaElementSource → GainNode`，避免解码大文件（`:109-116`）。

### 8.3 GPU 与并行边界

- 模拟**没有**多线程并行、SIMD 或 GPGPU：只有单个 simulation worker，单线程 tick；渲染在主线程（WebGPU 提交本身异步）。`[归纳]` 其性能设计哲学是“降低每 tick 工作量（活跃集、切片、增量）”而非“并行加速”。
- 所有 GPU 计算集中在渲染：TSL 节点材质、实例化、地形补丁、云、水面；模拟数据以 `DataTexture`（如 `ground-albedo`、`field-plan`）形式上传给着色器，由 `WorldChangeReader` 的增量区域触发局部纹理更新（`rendering/terrain/ground-albedo.ts`、`field-plan.ts:115-140`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与版本

- **顶层结构 `SavedWorldState`**（`simulation/saved-world.ts:204-224`）：`{ generationFingerprint: number|null, plantSpecies: string[], request: WorldRequest, simulation: SimulationSnapshot, summary: WorldSummary, version: 1 }`。`SAVE_VERSION = 1`（`:14`），schema 用 `z.literal(SAVE_VERSION)` 严格匹配（`:212`）；`worldRequestSchema` 校验生成参数（种子整数、`dimensions.cellSize>0`、`cellsPerSide ≤ 4096`、`erosionStrength ≥0`、`shape ∈ ISLAND_SHAPES`、可选 `shrubDensity/slopeRounding`，`:60-73`）。
- **宽松形状校验**：`snapshotShapeSchema`（`:87-198`）用 `z.looseObject` 只校验关键字段类型与数组元素标识（如 `society.people[].id/mover.x/z`、`tribes[].technologies` 为 `Set`、`world.fields.snow/wetness` 为 `Float32Array`、`occupancy/height/waterSurface` 为 `SparseValues`、`random` 为 `number[]`），未知新字段保留给运行时；`simulationSnapshotSchema` 再用 `z.custom` 包一层（`:200-202`）。损坏时 `readSavedWorld` 抛 “This saved world cannot be loaded”（`workers/simulation-worker-api.ts:54-62`）。`DOCS-DELTA.md:16` 提到 0.12.2 起“损坏或暂时读不出的存档进入 recovery，避免被生成或自动保存覆盖”。
- **模拟快照 `SimulationSnapshot`**（`simulation/simulation.ts:73-100`）：`world`（稀疏差分，§6.1）、`waterRecomputation`、`fire.{burning,heated}`（`CellSet.snapshot()`）、`embers`、`hazards`、`surfaceRow`、`weather`、`calendar`、`chronicle`、`buildings.{buildings,losses}`、`society.{people,tribes,tribeNumber,trodden}`、`fauna.{animals,herds,instincts,smallGameRandom}`、`rivalry`（含 `claims: Map`、`ledger: Map`、`relations: Map`、`raiders`、`raids`、`random`）、`volcanoes`（含熔岩 `Map<cell,heat>`）、`tornadoes`、`blackHoles`、`fallingBombs`、`vegetationGrowth`、`identifiers`（下一个 ID）、`random`（xoroshiro 状态数组）、`rules`、`isPaused/speed/tick/tickBacklog/viewFocus`。可选字段（`blackHoles/fallingBombs/tornadoes/volcanoes`）用 `?` 兼容旧档，`restore` 中缺失按 `[]` 处理（`simulation.ts:393, 407-409`）。
- **加载时先重建基础世界**：`loadWorld` 用存档的 `request` 重新 `generateWorld`，再 `restoreSavedWorld`（`workers/simulation-worker-api.ts:160-170`、`saved-world.ts:284-333`）；`WorldState.restore` 把地形稀疏差量 `applySparse` 到新生成的层上。因此**存档体积小**，但如 `docs/plan.md:80-100` 所述“任何对生成的改动都会把旧存档的差分落到另一座岛上”，并确实在 0.6.4→河流改造时发生过。
- **生成指纹守卫**（`generation-fingerprint.ts:45-111`、`saved-world.ts:335-344`）：保存时写入 32 位 `generationFingerprint`；加载时若存档有指纹且与当前 `world.generationFingerprint`/`legacyFingerprint` 都不等，则 `hasLandChanged = true`，`LoadedWorld` 返回给 UI。`land-changed-dialog.tsx:35-55` 会暂停模拟、调用 `markLandChanged(worldId)` 给存档打标，并让玩家选择“继续游玩当前地形”或“重新生长”。没有指纹的旧档走启发式 `doRiversFollowTerrain`：若 ≥90% 的河流点不在水/河道格上则判定地形已变（`saved-world.ts:241-266, 335-343`）。`needsLegacyFingerprint` 对含旧 `Boulder` 物种的存档计算兼容指纹（`:280-282`）。
- **物种/资源重映射**：`PLANT_SPECIES_NAMES` 按编号存名称表；加载时 `restoreSavedWorld` 把存档物种码映射到当前 `PlantSpecies`，缺失物种从植物、苗圃 `seedlings`、果园/林地 `plots.spots` 中移除或改种 Cairn（`:284-332`）。`migrateSavedResources`（`saved-resources.ts:7-80`）把旧版本中的 `stone` 库存、工具/武器材质、携带物、战利品统一换算为 `wood`。这是“名字而非枚举序号持久化”的最小迁移实践。
- **加载顺序**：`Simulation.restore` 先 `world.restore` → `waterRecomputation.restore` → `navigation.rebuild()` → 日历/天气/编年史/ID/随机 → 火/余烬/危险区/地表行/植被生长 → 建筑/部落/动物 → 世仇 → 火山/规则/服务环境/时间字段，最后恢复黑洞/核弹/龙卷风并重置临时队列（`simulation.ts:375-410`）。

### 9.2 浏览器持久化（IndexedDB）

- `features/saves/save-database.ts:13-16`：数据库 `ashfolk`，`DATABASE_VERSION=1`，两个对象仓库：`worlds`（`SavedWorldRecord` 元数据：`id, name, seed, shape, size, summary{day,year,eraIndex,eraName,tribeCount,population,seasonName}, savedAt, version, generationFingerprint, isLandChanged`，`:58-69`）与 `states`（`{id, journal: ChronicleEntry[], state: SavedWorldState}`，`:52-56`）。`createStores` 在 `upgradeneeded` 建仓库（`:116-124`）。
- `WorldSaver`（`features/saves/world-saver.ts:27-116`）：`save()` 若 `session.changes === #savedChanges` 返回 `unchanged`；`#write` 调 `session.saveWorld()`，`null` 代表“忙”（有待结算编辑）返回 `busy`，`saveSoon` 最多重试 `BUSY_RETRIES=6` 次、间隔 500ms（`:6-7, 62-76`）。`saves-store.ts:7` 的 `AUTOSAVE_MILLISECONDS = 60_000` 提供定时自动保存，`saveNow()` 在离开/失去图形设备时确保落盘（`app/engine-launcher.ts:56-72`）。
- `GameSession.saveWorld()`（`game-session.ts:132-145`）：先 `await whenIdle()`；若期间有新命令则 `update(0)` 让 worker 先应用再 `whenIdle()`，最后 RPC `saveWorld`。worker 端 `Simulation.snapshot()` 在 `#hasPendingEdits`（笔刷/抓取/定时任务/水位待结算）时返回 `null`（`simulation.ts:272-278, 340-343`），保证存档对应一致的 tick 边界。
- 传输：worker 保存后 `transfer(saved, buffersWithin(snapshot))`（`simulation-worker-api.ts:184-193`），把快照中所有 typed array 的 buffer 转移；`shared/buffers.ts` 的 `buffersWithin` 收集；主线程 load 时再 `transfer(saved, buffersWithin(saved))` 送回 worker（`simulation-connection.ts:58-66`）。`[推断]` 这意味着一次保存/加载在两个线程间零拷贝搬运，但保存后 worker 侧的旧快照 buffer 已被分离，所以 `snapshot()` 必须新建/克隆数组（`structuredClone` 与 `sparseDifference` 均产出新数组）。

### 9.3 数据驱动与 Mod

- 现有“数据驱动”仅到**编译期类型目录**（`content/*.ts`）与少量运行时 schema（神力参数、世界规则）。`content/powers.ts` 的每个神力含 `parameters: z.object(...)`，参数面板直接由 schema 元数据生成（`features/powers/power-settings.tsx`），玩家还可拖动 `world-rules` 的 21 个可调参数（`content/world-rules.ts:4-59`），这些规则每 tick 通过 `services.rules` 读取（如 `rules.fire.*`、`rules.life.*`、`rules.nature.*`、`rules.storms.*`、`rules.water.*`），所以能在运行时即时生效。
- **没有 Mod 加载器、脚本沙箱、资源包或数据文件覆盖**。存档里保存的是 `technology ids / plant species names / snapshot fields`（`AGENTS.md:69-70`），重命名会破坏旧档。路线图把 `Mods` 放在 “Later”（依赖届时重组后的 modules 注册表，`docs/roadmap.md`），并把 `本地化`、`回放`、`场景`、`云存档` 列为 Next/Later。`docs/plan.md:596-657` 的迁移计划提出“每系统独立随机流、命令化模拟（replay）、生成指纹”等，目前仅指纹/名称表/资源迁移落地（`DOCS-DELTA.md:84-86`）。
- **确定性现状**：模拟/生成在 V8 上按种子可复现（测试以种子钉住世界，`generation-fingerprint.test.ts`），但随机流是按固定常数派生而非独立保存；跨浏览器数学函数差异未处理；没有 tick 哈希与回放格式。因此“确定性”目前是**单引擎测试级**，尚未达到联网 lockstep 所需级别（`docs/roadmap.md` 的 “Online play with lockstep” 明确列为 Later 并说明需要自写 `sin/cos/atan2/exp/log/pow/hypot`）。

## 10. 表现层与交互/网络

### 10.1 渲染器结构（`rendering/world-renderer.ts`）

`WorldRenderer.render(view)`（`:320-396`）是主线程每帧的总入口，顺序为：

1. `#changes.take()`（读镜像变更）→ `#textures.update(renderer, season, changes)` 更新地形/地面/水位纹理；`#fireGlow.update(frame)`、`#textures.lava.update(frame.lava)`；`#applyChanges(changes)` 分发给地形、植被、作物、桥、瀑布、泉、水（`:326-462`）。
2. 从 `frame.weather` 计算降水形态（按焦点格 `baseTemperature + airTemperatureOffset` 决定雨/雪，`#precipitationAt`，`:568-575`）、风速换算（km/h→m/s，`:352-354`）；更新大气（`#atmosphere.update`）、云（`#clouds.update`，受风、风暴、昼夜、闪电影响）、水面颜色参数（`#paintWater`）。
3. 计算视锥矩阵；`#terrain.update(camera, frustum, terrainDetail)` → `#water.update(..., #terrain.patchLevels)` → 手持物 `#hand.update(frame.held)` → 植被/作物/桥/草更新 → 角色与建筑 `#updateAgents`（`#tribes.remember(frame.tribes)`；`#people.update(input)`；`#animals.update(input)`；`#markers` 投影屏幕标记；`#buildings.update(input)`，`:436-460`）→ 选择环/手持环 → 特效（火、烟、粒子、雨、水花、天气粒子、地震/爆炸/黑洞/核爆），最后 `#output.render()`（`:320-396`）。

**渲染与模拟解耦的关键点**：渲染永远不读 `Simulation`，只读 `WorldMirror` 与 `frame`（镜头外推的 `secondsSinceTick` 由 `WorldMirror.gameSecondsSinceTick` 计算：`frame.secondsSinceTick + clamp(实时,0,0.1)*speed`，`world-mirror.ts:195-205`），所以暂停/高倍速/丢帧时渲染只做“外推 ≤0.1s”的平滑，不参与规则。角色姿态是 `frame.people` 的 pose 枚举 + 本地 `AgentMotion` 插值；`GameEngine` 中 `#rehoverOnNewFrame` 仅在 `frame` 对象变化时才重新拾取悬停目标（`game-engine.ts:109-116`）。

### 10.2 交互

- **相机**：`GodCamera`（`game/camera/god-camera.ts`，280 行）提供目标点 + 距离 + 俯仰/偏航的轨道式上帝视角，`focusOn/flyTo/follow/shake`（`game-engine.ts:262-291, 420-431`）；`GroundPicker` 用相机射线与高度场迭代求交（`game/input/ground-picker.ts`，92 行）。
- **指针输入**：`PointerControls`（`game/input/pointer-controls.ts`，572 行）管理拖拽旋转/平移、滚轮缩放、点击选择、长按/拖动进入神力笔刷或“手”抓取；`KeyboardControls` 处理方向键/快捷键；`HandTool`（`game/tools/hand-tool.ts`）与 `PowerTool`（`game/tools/power-tool.ts`）把悬停目标、半径光标、按下/松开转换成 `grab/carry/drop` 或 `usePower/beginStroke/moveStroke/endStroke` 命令（`game-engine.ts:156-192`）。`EntityPicker`（443 行）在屏幕空间对 `frame.people/animals/buildings` 的投影做解析拾取（不需要 GPU 读回），并利用 `#world.drawnHeading` 与 `standingHeight` 对齐可见模型；`WorldRenderer.plantsNear` 通过 `VegetationChunks` 的块桶快速找屏幕附近的植物（`world-renderer.ts:294-296`、`game-engine.ts:203-216`）。
- **HUD/面板**：`App` 只渲染 `StartScreen`/`GameScreen`；`GameView` 创建 `EngineLauncher`；HUD 由 `app/hud.tsx` 组织各 feature 面板：时间控制（暂停 + 1/2/4/8/16×，`features/time/time-controls.tsx:59-107`）、神力栏与参数面板（`features/powers/power-dock.tsx`、`power-settings.tsx`）、检查器（`inspector/*`，显示格子/人/动物/建筑/部落的 `Inspection` 数据，`simulation/inspection.ts:17-101`）、编年史日志（`journal/*`）、部落与关系列表（`tribes/*`、`rivalry/relation-list.tsx`）、小地图（`minimap/minimap-painter.ts`：176px 画布，地形每 1 秒重绘、覆盖层每 100ms 重绘，`MAP_PIXELS=176, TERRAIN_REFRESH_MILLISECONDS=1000, OVERLAY_INTERVAL_MILLISECONDS=100`，`:7-10`）、设置（世界规则、天气、时间、声音）、存档列表、新手引导（`features/guide/guide-card.tsx`，实例化一个小型任务卡，带 `equip(powerId)` 与 `handleVisitCamp` 动作把相机聚焦到营地），以及 `filming/*` 录制/截图模式。
- **声音**：`connectSound(window)` 解锁音频（`app/app.tsx:41-43`）；`world-sounds.ts` 每帧根据 `frame` 触发故事声（编年史条目到音效的映射 `story-sounds.ts`）、工作声、灾害声、神力声、环境声（按昼夜/季节/天气/海拔/水声采样，`ambience.ts`、`ambience-levels.ts`）与音乐（`music-player.ts`）。
- **性能与用户体验**：HUD 刷新 125ms 节流（`world-store.ts:9, 181-199`），只有 `ANNOUNCED_CATEGORIES` 类编年史变为通知（最多 4 条、7 秒过期，`world-store.ts:10-22, 108-125`）；加载屏实时显示生成阶段与岛屿草图（`app/loading-screen.tsx`、`workers/island-sketch.ts`）；WebGPU 设备丢失时 `reportGraphicsLost` 会先 `saveNow()` 再提示（`engine-launcher.ts:56-72`）。

### 10.3 网络

**不适用**：当前版本为纯本地单机，没有联机、后端同步或遥测。`worker/index.ts` 是 Cloudflare Worker，仅做域名重定向与站点资源（`README.md:94`）；所有模拟与存档都在浏览器本地（IndexedDB）。联机仅存在于 `docs/roadmap.md` 的 “Later: Online play with lockstep” 设想（确定性 lockstep、Durable Object 房间、每若干 tick 状态哈希查分叉、新玩家载入主机快照）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 原则：以下只列“机制 + 为什么 + 落地要点 + 来源锚点 + 适配代价”，不写通用教科书内容。适配代价按“小/中/大”估计，指从零实现或改造成本与风险。

### Must（没有它，中后期必然返工）

1. **Worker 边界 + 带时间戳命令批 + 可转移增量帧 + 单在途背压**
   - 为什么：模拟与渲染帧率解耦；命令落在正确的模拟时刻；typed array 零拷贝；慢机器不堆 RPC。
   - 落地要点：`SimulationWorkerApi = { advance(realSeconds, commands[], commandTimes?), createWorld, loadWorld, saveWorld }`；命令用判别联合 + schema 校验；帧对象只含 typed array/纯数据；`transfer(frame, buffers)`；主线程只允许一个在途 Promise（`#request`）。
   - 锚点：`workers/simulation-worker-api.ts:20-25, 70-105, 144-159`、`game/game-session.ts:147-164, 214-241`、`simulation/simulation.ts:578-614`、`simulation/commands.ts:49-95`。
   - 代价：中。需要设计好帧格式、buffer 生命周期（transfer 后 worker 侧失效）与错误/重连路径。

2. **固定 tick（10Hz）+ 倍速/暂停 + 墙钟/游戏钟分离 + 积压上限**
   - 为什么：可复现的模拟步长；暂停时仍可塑形/降雨/延迟任务；高倍速不放大笔刷；卡顿不追帧雪崩。
   - 落地要点：`TICK_SECONDS`、`SIMULATION_SPEEDS`、`MAXIMUM_REAL_SECONDS`、`MAXIMUM_TICKS_PER_ADVANCE`、`#tickBacklog` clamp；`#advanceClocks(wallSeconds, playingSeconds*speed)`；`hasRealTimeWork` 标记触发主线程发 RPC。
   - 锚点：`simulation/tick.ts:1-3`、`simulation/simulation.ts:45-46, 268-278, 578-659`。
   - 代价：小–中；关键是明确哪些系统用墙钟、哪些用游戏钟，并把它写进契约。

3. **SoA typed-array 世界网格 + 变更追踪（行位图 + 区域包围盒 + 实体索引增量）**
   - 为什么：640² 格世界用对象数组内存与 GC 都不可接受；增量同步让常态帧只有 KB 级。
   - 落地要点：`TerrainData`/`SurfaceFields` 通道表；`RowChangeTracker(markRow/markRows/takeRuns)`；`RegionChangeTracker`；`WorldChangeReader`；渲染端 `Mirror` 只处理变化。
   - 锚点：`world/terrain-data.ts:19-32`、`world/change-tracking.ts:54-133`、`game/world-mirror.ts:168-193`、`rendering/world-changes.ts:22-37`。
   - 代价：中。注意分散编辑会让包围盒退化，可加 quadtree/多矩形列表改进。

4. **种子确定性生成管线 + 生成指纹守卫存档**
   - 为什么：世界无需全量保存，只需“种子 + 稀疏差分”；生成器改动会悄悄破坏旧档，指纹把“静默错位”变成“显式提示”。
   - 落地要点：`generateWorld(seed, options)` 固定阶段与随机流；所有撒布用整数哈希或固定抽取顺序；`generationFingerprint` 覆盖基础层与关键特征；存档带 `generationFingerprint`，加载先重生成再比对；不一致则 `hasLandChanged` 弹窗由玩家决定。
   - 锚点：`generation/world-generator.ts:173-330`、`generation/generation-fingerprint.ts:45-111`、`simulation/saved-world.ts:335-344`、`features/saves/land-changed-dialog.tsx:35-55`。
   - 代价：中。长期应从“指纹拒绝”升级为“存档内置压缩基础层”（`docs/plan.md:95-98` 的建议）。

5. **地表字段闭环（燃料/湿度/雪/焦）+ 活跃集火系统 + 演替/苗圃**
   - 为什么：天气、火、植被、农业共享同一组格子字段；活跃集避免每 tick 扫全图；顶极群落按格哈希确定，恢复过程不存状态。
   - 落地要点：每格 `fire, heat, fuel, wetness, snow, scorch, canopyFuel, initialCanopyFuel, disturbedDay`；`CellSet`；风因子预计算、坡度因子、着火阈值公式；`recovering: CellSet` + `visitBudget` 随机访问；`climaxOf` 用同一种子哈希。
   - 锚点：`simulation/nature/fire.ts:148-194, 238-251, 304-331, 388-401`、`world/cell-set.ts`、`simulation/nature/succession.ts:72-124, 147-211`、`simulation/nature/surface.ts:178-194`。
   - 代价：中。参数多且敏感，宜提供可视化世界规则乘数以便调参。

6. **部落：效用加权随机的工作选择 + 可组合 Job 状态机 + 中断优先级**
   - 为什么：几十到上百人、十余种工作的调度，用 GOAP/行为树成本高且难调；权重模型用很少代码得到合理的“忙时全员采集、冬天打猎、缺木砍树”的涌现行为。
   - 落地要点：`WorkOption{kind, offer(tick, construction): {weight, start}|null}`；`chooseWork` 加权抽样；`Job{kind, update(tick): Job|null, claimedPlant?, isExpedition?}`；每 5–9 秒 `rethink`；`UNWAVERING/STEADFACT/NIGHT_JOBS` 分类；`claimedPlants` 认领去重。
   - 锚点：`simulation/society/work-planner.ts:38-185, 216-250`、`simulation/society/decisions.ts:43-113, 185-268`、`simulation/society/jobs/job.ts:77-84, 198-256`。
   - 代价：中。需要为每个新工作定义触发条件与权重，并防止同质化选择。

7. **层次化寻路：粗区域图 A\* + 细格 A\* + 直线 LOS 快速路径 + 岸边 BFS**
   - 为什么：全图 A\* 在 40 万格上每次寻路都太贵；大部分移动可直线到达；区域图把搜索压缩两个数量级；桥/溪跳作为显式边。
   - 落地要点：40m 块内洪泛成 area；area 图 CSR 打包边（含 `crossing` 标记）；`route` 先 `isClear`，否则 area A\* → 每段在允许的 area 集合内 cell A\* → 拉直（lookahead 32）；`nearestWalkableSpot` 吸附；`shoreSteps` 多源 BFS。
   - 锚点：`simulation/agents/land-areas.ts:44-54, 99-113, 204-234, 341-391, 434-541, 705-842`、`simulation/agents/navigation.ts:52-73, 133-208`。
   - 代价：大。建议直接移植结构（约 1100 行），并配“导航重建耗时”指标。

8. **存档：稀疏差分 + 名称表 + 资源迁移 + IndexedDB 元数据/状态分离 + 等空闲/忙重试**
   - 为什么：小体积、可兼容旧档、可避免把“半结算”状态写盘；元数据列表可快速渲染存档界面。
   - 落地要点：`sparseDifference(current, generated)`；`PLANT_SPECIES_NAMES`；`migrateSavedResources`；`snapshot()` 在 `hasPendingEdits` 时返回 null；`GameSession.saveWorld` 先 `whenIdle`，必要时 `update(0)` 冲刷命令；`WorldSaver` `unchanged/busy/failed/saved` 四态 + 重试。
   - 锚点：`simulation/world/world-state.ts:232-272`、`simulation/saved-world.ts:14, 87-213, 284-344`、`simulation/saved-resources.ts:7-80`、`game/game-session.ts:132-145`、`features/saves/world-saver.ts:40-116`、`features/saves/save-database.ts:13-16, 116-124`。
   - 代价：中。

### Should（强烈建议）

9. **数据目录 + zod 参数元数据驱动的规则面板**
   - 为什么：新增建筑/科技/作物/神力只需加一条记录；参数范围与默认值集中在一处，UI 自动生成，避免前后端两套校验。
   - 落地要点：`Record<Kind, Definition>`；`rangeParameter/choiceParameter/toggleParameter`；`POWERS[id].parameters` 直接用于 `power-settings`；`worldRulesSchema` 分组与乘数。
   - 锚点：`content/buildings.ts:4-20, 30-42`、`content/powers.ts:27-200`、`content/parameters.ts`、`content/world-rules.ts:4-67`、`features/world/world-store.ts:24-26`。
   - 代价：小–中。

10. **建筑规划器顺序 + “存钱目标 + 停滞搁置” + 36 次随机选址 + 整平 pad**
    - 为什么：固定优先级链让营地按“火→棚屋→仓库→窑→粮仓→矿→…”有序发展；搁置机制防止缺一种材料卡死所有建设；随机采样避开复杂地形约束求解。
    - 落地要点：`PLANNERS[]`；`savingGoals` 前 3 个计划；`stalled/postponed` 计时；`isBuildable` 检查占地每格坡度/占用/离岸/干燥路径；`planPad/levelPad` 在坡度敏感建筑下整平。
    - 锚点：`simulation/society/camp-plan.ts:36-49, 89-105, 172-317`、`simulation/society/construction.ts:36-153, 179-201, 236-264`。
    - 代价：小–中。

11. **“发现”双门槛：知识进度 + 材料需求，外加 15% 知识折损与事件教学**
    - 为什么：防止知识囤积跳过资源阶段；闪电/野火教会“火”的规则让世界事件有可感知后果。
    - 落地要点：`nextTechnology` 线性顺序；`isReadyToDiscover` 检查 `needs`；不足时 `knowledge = cost`；扣除 15%；`equipDiscovery` 发初始装备；`teachFire`。
    - 锚点：`content/technologies.ts:188-197`、`simulation/society/progress.ts:18-50`、`simulation/society/tribe-life.ts:84-113`、`simulation/powers/lightning.ts:51-59`。
    - 代价：小。

12. **危险区 `HazardMap` + 反射式撤离 + 群集分离**
    - 为什么：所有灾害只需写一个有时间衰减的圆，就能让所有人/动物统一“先跑再说”，无需灾难逐个通知 AI。
    - 落地要点：`DangerZone{radius, remainingSeconds, x, z}`；`dangerNear` 查询；`reactToDanger` 每 0.5 秒；`keepApart` 每 2 tick。
    - 锚点：`simulation/agents/hazards.ts`、`simulation/society/decisions.ts:135-175`、`simulation/simulation.ts:919-935`、`simulation/powers/tornadoes.ts:121`。
    - 代价：小。

13. **渲染 LOD 与增量更新：地形/水面共享 patch 层级、植被块桶与稀疏、角色距离档、动态分辨率**
    - 为什么：浮岛场景近看要细节、远看要帧率；共享水陆层级避免接缝；自适应分辨率兜底慢设备。
    - 落地要点：`PatchGrid`（instanced geometry + 每帧按距离选档 + 视锥裁剪）；`VegetationChunks`（16 格块 + 物种变体桶 + 远变体合并 + 1/3 稀疏）；`levelWithin`；`ResolutionGovernor`；`FramePacer` 空闲/后台降频。
    - 锚点：`rendering/terrain/patch-grid.ts:79-203`、`rendering/terrain/terrain-view.ts:27-119`、`rendering/vegetation/vegetation-chunks.ts:25-28, 70-93, 109-111`、`game/resolution-governor.ts:1-70`、`game/frame-pacer.ts:1-40`。
    - 代价：大（与渲染管线强绑定）。

14. **程序化模型 + 调色板实例化 + 关键帧程序动画**
    - 为什么：没有任何 glb/fbx 资产却能有“画风统一”的树、人、建筑、动物、云；零资产体积；LOD 可程序生成；换部落颜色只需改色槽。
    - 落地要点：网格构建器（`MeshBuilder/shapes/tubes`）、`tree-species/tree-mesher` 按 `PlantDetailLevel` 生成；`PartBatches` + `PaletteLayout`（骨骼色槽）；`human-clips` 关节角度关键帧 + `rig/curves`。
    - 锚点：`models/plants/tree-mesher.ts:33-84`、`models/people/human-clips.ts:20-80`、`rendering/agents/people-view.ts:38-76`、`models/rig/`。
    - 代价：大；适合小团队长期打磨，或改用现成低模。

### Nice（有余力再做）

15. **地形修改后的水文重算与湖面缓升**（去抖 0.7s、重跑汇流、5 秒 easeOut 抬升、重规划桥、淹没建筑/遗迹）
    - 锚点：`simulation/world/water-recomputation.ts:11-16, 101-193, 241-329`；代价：大，且大岛全图重算有卡顿风险。
16. **多级声景：发射器桶分组 + 24 声部抢占 + 4 总线 + 昼夜/天气环境采样**
    - 锚点：`audio/sound-engine.ts:6-16, 81-118`、`audio/world-sounds.ts:20-40, 54-97`；代价：中。
17. **编年史事件流 + HUD 通知节流**（18 类事件、300 条历史、4 条通知 7 秒过期、125ms 刷新节流）
    - 锚点：`simulation/chronicle.ts:1-69`、`game/game-session.ts:13, 260-269`、`features/world/world-store.ts:9-22, 108-199`；代价：小。
18. **视觉金场景 + 三尺寸截图回归 + 种子指纹测试**（`tests/scenes.ts`、`bun run shots`、`generation-fingerprint.test.ts`）
    - 锚点：`AGENTS.md:24-35`、`tests/scenes.ts`、`generation/generation-fingerprint.test.ts`；代价：小–中，但对长期稳定极有价值。
19. **状态机化的持久灾害**（火山/龙卷/黑洞/下落核弹以 tick 计时，可暂停、可中途存档；旧档字段按默认值兼容）
    - 锚点：`simulation/powers/falling-bombs.ts:6-17, 68-80`、`simulation/powers/tornadoes.ts:38-75`、`simulation/saved-world.ts:87-198`；代价：中。

## 12. 避坑、失败教训与未竟之处

（先说明：`rg "TODO|FIXME|HACK|XXX|workaround|deprecated|obsolete"` 在 `src/tests/scripts/worker/docs` 的非测试源码中**零命中**——项目纪律较好，问题主要写在 `docs/plan.md`、`docs/roadmap.md`、`DOCS-DELTA.md` 与 AGENTS 规则中，而不是注释里。）

1. **存档依赖生成器，且已真实出过事故**
   - 证据：`docs/plan.md:85-91` 自述“Loading a save does not read the world from the save… regenerates the island… then applies sparse differences”，并记录“The river work merged after 0.6.4 changes the islands, so a 0.6.4 save now restores its edits onto new rivers.”；`generation-fingerprint.ts` 与 `saved-world.ts:335-344` 是事后补的守卫，只能提示“land changed”，不能迁移。
   - 触发条件：任何改动 `generateWorld` 的层/特征/抽取顺序（包括改参数默认值 `shrubDensity/slopeRounding`）。后果：旧档地形错位，玩家可能看到建筑悬空、桥不对位。
   - 教训：要么把“生成器版本”纳入存档并允许加载旧生成器副本，要么像文档说的把基础层压缩进档；至少要做指纹并在发布说明声明。

2. **确定性只是“V8 内、当前抽取顺序下”的确定性**
   - 证据：`docs/plan.md:126-148`（`RandomSource.derive` 依赖父流抽取次数；`hashToUnit` 是 `Math.sin` 哈希“has lattice collisions and depends on the engine's Math.sin”；“One engine. Determinism means within V8.”）；`shared/math.ts:52-56` 的实现；`AGENTS.md:54-55` 要求“keep the order of draws stable”。
   - 触发条件：调整生成/模拟中任何一次随机抽取顺序（哪怕只是新增一个 `random.next()` 在循环里）、换浏览器引擎、做联机回放。后果：同一个 seed 生成不同世界，金种子测试失败或联机分叉。
   - 教训：若目标是联机/回放，从第一天就用整数哈希（`Math.imul` + `fmix32`）、每系统独立流并保存状态、自实现跨引擎一致的数学函数；不要等到“Later”。

3. **“每新增一种元素/神力都要手工牵线”的扩展瓶颈**
   - 证据：`docs/plan.md:50-79`：火山合并改 35 个文件，手工具 41 个，手抛光 23 个；神力注册 4 处；元素交互按对硬编码（`element-powers.ts` 的 `rainPower/snowPower` 调 `fire.douse`，龙卷风 `tornadoes.ts:107` 的 `blowOut` 与 `BuildingSystem.blowOut`，燃烧建筑 `#burn` 直接 `fire.addHeat`）。
   - 触发条件：新增第 30 个神力或一种新元素（如风、毒、油）。后果：容易漏改某处（比如新元素忘了被雨浇灭、忘了被龙卷风吹灭），且无法被类型系统发现。
   - 教训：WorldBox-like 要长期加元素，应早做“属性/标签 + 反应表”（元素-元素、元素-材料分离），并只在活跃格上跑反应；`plan.md:385-508` 的目标设计可直接借鉴。

4. **`Simulation` 上帝对象与“帧三处同步”**
   - 证据：`simulation/simulation.ts` 969 行（构造 20+ 系统、`snapshot()/restore()` 手列 25+ 字段、命令表、笔刷、抓取、任务、通知全在一类）；`frame.ts:136-168`、`frame-builder.ts:28-72`、`simulation-worker-api.ts:70-105` 三处必须同步，漏一个 buffer 就会在 transfer 后丢数据或报 detached。
   - 触发条件：新增系统或帧字段。后果：编译能过但运行时行为诡异（字段留在 worker 未被转移、或忘记加入 `frameBuffers` 导致 transfer 后 worker 侧数组被 detach）。
   - 教训：自研时用 schema/声明表生成 `frameBuffers`，或统一“帧字段 → 是否 transfer”的单一清单。

5. **随机流耦合、硬编码种子常数**
   - 证据：`simulation.ts:226`（`seed*5+17`）、`fauna.ts:171`（`seed*43+11`）、`succession.ts:135`（`seed*19+11`）、`world-generator.ts:203,213`（`seed*7+3`、`seed*11+5`）、`rivalry-system.ts:120`（`seed*13+101`）；`fauna.ts:173`（`seed*59+23`）。`docs/plan.md:130-136` 建议改为 `mix32(worldSeed, fnv1a32(system.id))` 与保存 `randomStreams`，尚未实现。
   - 触发条件：系统数量变多、需要回放/读档后从不同点继续。后果：很难保证流独立；新增系统可能复用相似常数造成相关性；存档只保存个别 `random` 状态（`SimulationSnapshot.random`、`fauna.smallGameRandom`、`rivalry.random`、`succession.random` 等分散保存），漏一个就失去确定性。
   - 教训：系统随机流应在 `Simulation` 层统一注册并随快照保存。

6. **性能陷阱（代码推断，未实测）**
   - **实体线性扫描**：`SocietySystem.membersOf`、`nearestPerson`、`countNear`、`livingWithin`、`damageArea` 全量遍历 `#people`（`society.ts:221-246, 398-464`）；`FaunaSystem.nearestAnimal/livingWithin/damageArea` 同理（`fauna.ts:270-330`）；`#keepAgentsApart` 每 2 tick 重建 `movers` 数组（`simulation.ts:919-935`）；`#recordSplashes` 每 tick 遍历全部人与动物（`:937-945`）；`tribe-life` 的 `membersOf` 每次过滤。人物数百、动物上千时这些 O(n) 调用每 tick 数十次将成为主成本。
   - **导航全量重建**：任何水位特征变化或坡度跨越阈值都会 `rebuild()` 全图（`land-areas.ts:99-113` 洪泛 + 边扫描 + 区域 BFS），而玩家抬高/挖低地形往往连续发生。代码用 0.7 秒静默去抖合并水位重算（`water-recomputation.ts:11`），但 `navigation.rebuildIfChanged` 只在每 50 tick 或水位 features 时触发，静默后第一次重建是 O(格数)。
   - **区域包围盒退化**：`RegionChangeTracker` 只保留一个最小外接矩形（`change-tracking.ts:108-133`），对角两处编辑会传整张地形的包围盒给主线程。
   - **地表 2 秒延迟**：`ROWS_PER_TICK=32` 使雪/湿/燃料恢复按 2 秒一圈推进（`surface.ts:8, 178-194`），在 16× 下仍是 2 秒游戏时间（约 0.125 秒真实时间），可接受但不是即时反馈。
   - **每 tick 分配**：`succession.update` 每次创建 `new Set<number>()`（`succession.ts:156`）、`#keepAgentsApart` 与 `#recordSplashes` 重建数组、`Vehicle` 帧打包每帧新建 typed array（`frame-packing.ts:44-56`）——GC 压力在低端设备上会放大帧时抖动。
   - 教训：自研若目标实体数上千，应尽早引入网格空间索引（每 10–20m 桶）；导航重建做增量或分块异步；变更追踪用多矩形/分块位图。

7. **测试体量 ≈ 源码 45%，但缺少性能测试与跨引擎确定性测试**
   - 证据：测试 45,218 行 vs 非测试 99,589 行；370 个测试文件、2089 个 `it`；`tests/` 下 Playwright 仅桌面/手机启动与岛屿截图（`tests/desktop.spec.ts`、`island.spec.ts`、`phone.spec.ts`、`start.spec.ts`），没有帧时间基准；确定性仅 V8。
   - 教训：金种子/指纹/视觉场景回归值得抄；同时应补性能预算测试（每 tick ms、帧预算）与“同种子跨浏览器哈希”。

8. **大文件与手工 UI 耦合**
   - 证据：`rendering/atmosphere/cloud-deck.ts` 1637 行、`simulation/fauna/fauna.ts` 934 行、`simulation/agents/land-areas.ts` 869 行、`generation/crossings.ts` 851 行、`models/plants/tree-mesher.ts` 837 行；`features/powers/power-dock.tsx` 374 行；`docs/plan.md:73-75` 记录当时 43 个源文件超 400 行、最大 `hydrology.ts` 1304 行（当前快照 hydrology.ts 已拆到 433 行，说明团队在拆）。
   - `features` 互导约 60 处、`rendering` 导入 `game/world-mirror` 33 处（`docs/plan.md:45-48` 自述）——边界靠 `biome.jsonc` 只能挡住“引擎→UI/渲染→模拟”的大方向，同层互导仍是意大利面风险。

9. **音频版权与资源体积**
   - 证据：`README.md:114-115` 声音/音乐不随 MIT；129 个 `.webm` + 104 个 `.webp` 使仓库 ~96MB，`src/` 99MB 主要是资产。
   - 教训：不可直接复用其音频；若做浏览器游戏，WebP/WebM 资产要分目录、按需缓存（其 PWA 对 `.webm` 用 `CacheFirst` 且排除 Range 请求，`vite.config.ts:69-85`）。

10. **未竟路线（README/路线图与代码不一致处）**
    - `docs/roadmap.md` “Now: Restructure”“Next: Deeper tribes / Replays / Localization / Bridges”“Later: Online lockstep / Mobile / Cloud saves / Mods”都未落地；`DOCS-DELTA.md:84-86` 明确列出“module/reaction registry、per-system saved random streams、replay format、localization、scenarios and cloud saves remain roadmap items”。
    - README 宣传的 “First island guide” 是实装功能（`features/guide/`），但仅英文；README 中的 “Tribes raid each other over land and later make peace” 对应 `rivalry` 的 `land-friction/peace/envoy`，注意其“和平”是 `standing` 回归与停战计时，不是正式外交系统。
    - `docs/plan.md:3` 写的是 “main after #243”，其中大量行号/文件数（469 文件、81k 行、249 测试文件）已过时于当前快照（1000+ 源文件、~100k 非测试行、370 测试文件），阅读文档时不要把这些数字当现状。

**“不要照抄的部分”清单**：① 把生成器结果当存档基线而不存基础层（除非你接受“指纹拒绝”的产品语义）；② 用 `Math.sin` 哈希和顺序敏感随机流做联机基础；③ 把全部系统塞进一个 `Simulation` 类；④ 元素两两硬编码交互；⑤ 在每 tick 里对全实体数组做多次 O(n) 扫描；⑥ 依赖单一最小外接矩形做任意编辑的增量同步；⑦ 照搬 96MB 的音频资产与“引擎层反向导入 mirror”的依赖。

## 13. 关键源码导读路径

1. `src/simulation/simulation.ts:578-659` — `advance` / `#advanceClocks`：命令时间戳切片、墙钟/游戏钟、0.1s tick 积压与 40 次上限；配合 `:622-638` `step()` 看系统顺序。
2. `src/simulation/tick.ts:1-3` 与 `src/simulation/commands.ts:49-95` — 步长/倍速常量与全部玩家命令的 zod 契约。
3. `src/simulation/frame.ts:136-168`、`src/simulation/frame-builder.ts:28-72`、`src/workers/simulation-worker-api.ts:70-105` — 帧接口、增量打包与 transferables 清单三件套。
4. `src/game/game-session.ts:147-241` — 主线程何时发 RPC、命令批与单在途背压、存档前等空闲。
5. `src/game/game-engine.ts:299-359` — 主线程动画循环：帧率节流、分辨率调节、`session.update`、`world.render`。
6. `src/simulation/world/world-state.ts:150-331, 510-521` — `WorldState` 字段总表、稀疏差分快照/恢复、`setHeight` 温度联动。
7. `src/world/cell-set.ts:1-87` 与 `src/world/change-tracking.ts:54-133` — 活跃集与行/区域变更追踪。
8. `src/generation/world-generator.ts:173-330` — 完整生成管线；配合 `erosion.ts:5-15`、`drainage.ts:25-34`、`climate.ts:21-64`、`hydrology.ts:128-171`。
9. `src/generation/generation-fingerprint.ts:45-111` 与 `src/simulation/saved-world.ts:284-344` — 指纹、读档重建与 land-changed 判定。
10. `src/simulation/nature/fire.ts:148-251, 304-331, 388-401` — 火强度/燃料/传热/燃点公式；配合 `embers.ts:62-86`。
11. `src/simulation/nature/surface.ts:178-235, 277-379` — 行切片地表、稳定段跳过、雪/湿/火后恢复。
12. `src/simulation/nature/succession.ts:72-124, 147-211` — 顶极群落哈希与恢复预算；配合 `vegetation-growth.ts:107-166`。
13. `src/simulation/society/decisions.ts:43-69, 185-268` — 人的思考节流、打断优先级、`decideJob` 链；配合 `needs.ts:22-41`。
14. `src/simulation/society/work-planner.ts:38-185, 216-250` 与 `era-work.ts:21-123` — 全部工作选项、权重与加权抽样。
15. `src/simulation/society/tribe-life.ts:48-113, 177-232, 275-292` — 每日学习/发现/出生/分家检查。
16. `src/simulation/society/construction.ts:36-153` 与 `camp-plan.ts:36-49, 302-317` — 规划器顺序、存钱目标、选址/搁置。
17. `src/simulation/agents/land-areas.ts:99-113, 204-234, 341-391, 434-541, 705-842` 与 `movement.ts:174-247, 352-393, 562-594` — 分层寻路与移动 steering。
18. `src/simulation/agents/land-areas.ts:154-166` + `navigation.ts:52-73, 107-208` — 直线可走判定、增量重建判定、岸边 BFS。
19. `src/simulation/world/water-recomputation.ts:101-193, 241-329` — 地形编辑后的水文重算与湖面缓升。
20. `src/simulation/society/rivalry/relations.ts:4-116, 118-184` 与 `raid-campaigns.ts:96-102, 197-299, 331-359, 384-447` — 关系衰减、袭击紧迫度与条件、劫掠结算。
21. `src/game/world-mirror.ts:44-112, 168-205` 与 `src/rendering/world-renderer.ts:320-462` — 镜像应用增量帧、渲染消费变更。
22. `src/rendering/terrain/patch-grid.ts:79-203` 与 `src/rendering/vegetation/vegetation-chunks.ts:25-111` — 地形/植被 LOD 与实例化。
23. `src/features/saves/world-saver.ts:40-116` 与 `src/features/saves/save-database.ts:13-124` — 自动保存状态机与 IndexedDB 双仓库。

## 14. 局限与未验证项

- **未运行、未构建、未做性能测量**：全部结论来自静态阅读；仓库要求在带 WebGPU 的浏览器 + Bun 1.4 下运行，本调研不执行项目脚本，因此“帧时间/内存/生成耗时”均无实测数字，§8、§12 中相关判断标注为 `[推断]`。
- **未逐行读完的大文件**：`simulation/fauna/fauna.ts` 的 934 行中读了前 180 行与全部方法索引；`fauna/beast-instincts.ts` 只读前 120 行；`powers/volcanoes.ts`（586）只读前 120 行;`powers/tornadoes.ts` 只读前 140 行；`powers/explosions.ts` 只读前 130 行；`powers/black-holes.ts` 只读前 90 行；`rendering/atmosphere/cloud-deck.ts`、`rendering/water/water-contours.ts`、`models/*` 只读头部与接口；`audio/*` 只读 sound-engine/world-sounds 头部；`features/*` 只读代表性的 saves/world-store/time-controls/minimap/guide 头部；`simulation/society/rivalry/` 的 `raid-phases/raid-job/war-parties/peace/land-friction` 未逐行读。上述子系统的精确公式可能与我基于接口的概括有出入。
- **文档与代码时点差异**：`docs/plan.md` 写于 #243 之后（约 0.10 前），其中“源 469 文件/81k 行/249 测试文件/Simulation 919 行/hydrology.ts 1304 行”等数字已过时；`docs/roadmap.md` 自称最后审于 v0.10.0；`DOCS-DELTA.md` 更新到 0.12.6；`package.json` 为 0.15.0。因此如“43 个文件超 400 行”“33 处 mirror 导入”等只能当作作者当时的自述，当前数字可能变化。
- **“World rules”与 UI 的对应关系未逐项核验**：`content/world-rules.ts` 的每个乘数在哪些系统里被读取，我只核验了 `fire`、`life`、`nature`、`storms`、`water` 的主要调用点（`fire.ts`、`tribe-life.ts`、`tornadoes.ts`、`surface.ts` 等），未穷举全部 21 个字段的引用。
- **测试内容未读**：370 个测试文件只确认了数量、项目配置（`vite.config.ts:89-117` 分 unit/browser 两个项目）与部分文件名用途，未逐条核验其断言与金种子值。
- **存档兼容性只基于 schema 阅读**：未验证真实旧档能否在 0.15.0 加载，也未找到文档中提到的 v0.6.4 fixture 是否存在。
- **未核实 `docs/plan.md` 的“实测”说法**：其引用 GDC 2017 塞尔达演讲、Noita/Powder Toy 的设计均为二手研究，不影响本项目代码事实。
- **版本控制信息缺失**：检出仅 1 个压缩提交，无法从 git 历史验证文档中提到的 PR 号、提交哈希（如 `24c94d3`、`ea1a434`）与路线图完成度。

## 15. 架构自测：十个必须能回答的问题

**Q1：从启动到第一帧模拟的完整调用链是什么？**
`main.tsx:13-17` 挂载 `App` → `app/app.tsx:36-54` 选 `StartScreen/GameScreen` → `engine-launcher.ts:119-180` 创建 canvas、`worldSourceFor`（新世界 `WorldRequest` 或读 IndexedDB，`:74-96`）→ `open-session.ts:35-50` `new WorkerSimulationConnection()` → Comlink `createWorld` → worker `simulation-worker.ts:4` `expose(createSimulationWorkerApi())` → `simulation-worker-api.ts:155-159` `generateIsland`（`Simulation.generate` → `generateWorld` → `new Simulation(generated)`，`simulation.ts:249-256`）→ `simulation.populate()`（`simulation.ts:314-338`）→ `Simulation.initialWorld()` → `FrameBuilder.initialWorld()`（`frame-builder.ts:74-113`）→ `transfer` 初始地形数组 → 主线程 `WorldMirror` 构造（`world-mirror.ts:138-155`）→ `GameEngine.start`（`game-engine.ts:216-248`）构建 `WorldRenderer` 并 `warmUp()` → `run()`（`:299-301`）`setAnimationLoop` → 第一帧 `#frame(time)`（`:321-359`）：`pacer` 判到点 → `session.update(realSeconds)`（`game-session.ts:147-164`）因静默满 1 秒/有命令发首次 `advance` → worker `Simulation.advance`（`simulation.ts:578-614`）→ `step()` 若干次 → `FrameBuilder.build()` → 帧经 transfer 回到 `#receive` → `mirror.apply` → `world.render(view)`（`rendering/world-renderer.ts:320`）。

**Q2：一次 tick/step 的状态变化顺序与系统依赖是什么？**
`step()`（`simulation.ts:622-638`）：日历推进（得 `days`）→ 天气更新（可能产生闪电立即结算 `strikeLightning`）→ 构造 `Environment`（`nature/environment.ts:35-60`）→ `#updateNature`（`:854-874`）：风传给火 → 火更新（产生余烬发射）→ 余烬落地（点燃/加热）→ 黑洞 → 下落核弹 → 龙卷风 → 火山 → 地表（雪/湿/焦/火后恢复）→ 植被生长（返绿/演替/浆果）→ `#updateLife`（`:888-917`）：建筑（野火蔓延/燃烧/篝火消耗/火星逃逸）→ 部落（学习/发现/腐烂/田/规划/生育/信仰/每日迁徙分家；内置人个更新）→ 世仇（关系、袭击、箭头、战斗）→ 动物（群、本能、繁殖）→ 危险区衰减 → 每 2 tick 群集分离 → 收集建筑事故/水花 → `tick++` → 每 50 tick `navigation.rebuildIfChanged()`。依赖方向：天气/日历 → 环境 → 火/地表/植被 → 建筑/人/部落/动物（读取火与危险区）→ 危险区与导航；反向依赖通过“下一 tick 生效”解耦（本 tick 新产生的火/危险区/建筑不影响本 tick 早先系统）。

**Q3：新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新**建筑**：`content/buildings.ts` 的 `BUILDING_KINDS` + `BUILDINGS[新kind]`（`technology/cost/footprint/role/...`）；若要被规划，在 `society/camp-plan.ts:36-49` 的 `PLANNERS` 加规划器（或加入 `singleBuilding` 列表）；`construction.ts` 的 `assignSlot`（`:271-291`）若涉及新槽位需扩展 `TribeBuildings`（`tribe.ts:46-53`）；模型在 `models/structures/building-models.ts` 分发（`DOCS-DELTA.md:49-50`）；若可被烧/被袭击，`burnTime/health` 自动生效。
- 新**科技/时代**：`content/technologies.ts` 的 `TECHNOLOGY_IDS` 与 `TECHNOLOGIES`（`requires/needs/cost`）；`content/eras.ts` 若要加时代；解锁逻辑通过 `knows(tribe, id)` 在 `work-planner/era-work/camp-plan` 等消费；发现流程 `progress.ts` 通用。
- 新**物品/资源**：`content/resources.ts` 的 `FOOD_KINDS/MATERIAL_KINDS/ARM_KINDS` 与 `RESOURCES`（组、腐烂、是否入粮仓），`society/stock.ts` 的 `emptyStock` 与 `EATING_ORDER`；若参与制作，加 `content/recipes.ts` 并在 `workshops.ts` 的 `CRAFT_ORDER/isWanted` 处理；存档 `migrateSavedResources` 需考虑旧档。
- 新**物种（植物/动物）**：植物在 `content/plants.ts` 的 `PlantSpecies`/`PLANT_SPECIES`（`form/canopyFuel/heightRange/radiusPerMeter/wood/steepestSlope`）、`PLANTING_RULES`（按生物群系）、`generation/vegetation.ts` 的 `plantingChance`；模型在 `models/plants/plant-models.ts` 与 `tree-species.ts`；动物在 `content/animals.ts` 的 `ANIMAL_KINDS/ANIMALS`，行为通过 `fauna.ts` 的 `AnimalKind` 分支与 `beast-instincts.ts`。
- 新**神力/事件**：`content/powers.ts` 的 `POWERS`（zod 参数）→ `simulation/powers/power-registry.ts:36-66` 的 `POWER_HANDLERS`（与 `element-powers/great-elements/land-powers/life-powers`）→ UI 图标 `features/powers/power-icons.ts:4`、`design/game-icon-sources.ts`。若需要跨 tick 状态，在 `Simulation` 增加系统并接入 `snapshot()/restore()`、`frame.ts/frame-builder/frameBuffers`。`docs/plan.md:48-79, 658-682` 正是把“当前需手工 4 处/多文件”列为要消除的痛点。
- 新**元素-元素反应**：目前没有注册表；要么在两个系统里互相调用（现状），要么按 `docs/plan.md:385-508` 的提案新建 `elements/` 属性与 `reactions` 表（未实现）。

**Q4：典型智能体从感知到行动/完成任务的完整决策链？**
以“冬天缺木的伐木工”为例：每 tick `SocietySystem.update` → `updateTribe`（宏观：学习、腐烂、田、每 3 秒规划建筑）→ 遍历 `#people` 调 `#updatePerson`（`society.ts:553-596`）：`updateNeeds`（饥饿/保暖/健康/年龄，可能死亡）→ 若跳跃则 `keepHopping` → 若落水 `isStranded` 则 `dropJob + walk` 归岸 → 否则 `updateMind`（`decisions.ts:43-69`）：`reactToDanger`（火/危险区→`FleeJob`）；无任务 → `decideJob`：非夜、不饿、未拿东西 → 成人 `chooseWork`：`WORK_OPTIONS` 里 `chop` 因 `isWorthIt("wood")` 且 `woodNeed` 高（冬前 12 柴）提供 `3.4×woodNeed` 权重，加权抽中 → `findTree(tick)`（`jobs/chop-job.ts`，找一个未认领活树，`plantTarget` 算半径 + reach）→ `ChopJob` 经 `Errand` 式逻辑：`headToWork` 调 `setDestination`（`navigation.findPath` → `LandAreas.route`：area A* + cell A*）→ 每 tick `advanceJob` → `job.update(tick)` → `walk` 调 `moveAlong`（`movement.ts:174-247`：地形速度、绕障、山坡减速）→ 到达 `workSpot` 后 `Errand` 播放 `workPose` 累计 `workSeconds` → 完成 `world.fellPlant`、`pickUp(wood)` → 返回新 `DeliverJob` → 走回营地 `deliver` 把木头加进 `tribe.stock`、发 `learn` 知识 → 若 `rethinkSeconds` 到点且 `shouldInterrupt` 为真（饿/夜/冻/远征季结束）则中途切换；若路径被新建筑挡住，`moveAlong` 卡住 2.5 秒后 `replan`，3 次无进展 `giveUp` 结束路径，任务逻辑再处理失败/换目标。

**Q5：实体如何存储、索引、查找、销毁？**
- 人：`SocietySystem.#people: Person[]` + `#peopleById: Map<id, Person>` + `#heldId`（`society.ts:143-151`）；`Tribe` 存于 `#tribes` 与 `#tribesById`。动物：`FaunaSystem.#animals` + `#animalsById` + `#herds/#herdsById`（`fauna.ts:154-165`）。建筑：`BuildingSystem.#buildings` + `#buildingsById`（`buildings.ts:125-131`）。植物：`VegetationStore` 的 SoA 槽位 + 空闲栈 + 每格侵入式链表（§6.2），索引即整数槽号。世界格子：typed array 下标 `row*cellsPerSide+col`（`world/grid`）。
- ID 来自 `IdentifierSource.next()` 单调递增，跨实体共用；`findPerson/findTribe/findAnimal/find` 均 O(1)；按条件查找（`nearestPerson/livingWithin/membersOf/nearestTribe/nearestDeposit/plantsNear`）为线性或格链表扫描。
- 销毁：人死亡后 `isAlive=false`，尸体保留 40 秒（`CORPSE_SECONDS`）或落入黑洞不保留，`#removeRemains` 过滤数组并 `#peopleById.delete`（`society.ts:610-632`）；动物 `CORPSE_SECONDS=30`（`fauna.ts:51, 905`）；建筑 `remove(building, reason)` 从数组 `splice`、Map 删除、清障碍与 `occupancy` 格、记录 loss（`buildings.ts:229-241`）；植物 `remove` 标记 Removed 并放回 `#freeSlots`、解除格链表、加入 `#changed`（`vegetation-store.ts:163-180, 543-560`）；部落灭绝时 `#dissolve` 放弃建筑/田/地块并从数组和 Map 删除（`society.ts:524-541`）。

**Q6：寻路/空间查询怎么做、复杂度与缓存？**
见 §4.7。要点：`NavigationGrid` 持有 `LandAreas`（40m 块内洪泛的 area、CSR 边表、区域连通分量、锚点）+ `#shoreSteps`；`findPath` 先直线可走（`isClear`，O(路径格数)），否则 area A*（节点≈area 数，典型数百–数千）→ 每段 cell A*（只允许该段 area，空间局部）→ `#straighten` 拉直。缓存：`Mover.path`（路径点数组，通常 1–5 个点）、`Mover.nearbyObstacles`（移动 4m 才重扫）、`ObstacleMap.#buildings` Map + 植物链表按圆包围盒查询、`CrossingIndex` 空间网格（`world/crossings.ts`）、`VegetationChunks` 16 格块查附近植物（`rendering/vegetation/vegetation-chunks.ts`）。复杂度：`rebuild()` 为 O(格数)（洪泛 + 邻接扫描 + BFS）；单次 `route` 粗估 area A* O(E log V)，cell 段受块大小限制；`walkLength` 仅 area A*。缓存失效：`heightVersion/waterVersion` 变化 + `footingChanges` 区域检查（每 50 tick 一次，`navigation.ts:52-73`）。

**Q7：世界如何生成、随机性/种子如何管理？**
见 §3.2、§7.2。生成入口 `generateWorld(seed, options, onProgress, shouldCheckLegacyFingerprint)`（`world-generator.ts:173`）；`planIslandLayout(seed)` 使用 `createRandom` 派生；各阶段随机源是显式常数派生（`seed*7+3` 侵蚀、`seed*11+5` 河湖、植被 `seed*3+3` 等）；逐格撒布用 `hashToUnit(col,row,salt)` 保证无状态可重算；模拟期各系统以 `world.seed` 常数派生独立的 `RandomSource`（`simulation.ts:226`、`fauna.ts:171-173`、`succession.ts:135`、`rivalry-system.ts:120`），这些流状态有的进快照（`SimulationSnapshot.random`、`fauna.smallGameRandom`、`rivalry.random`、`succession.random`、`nursery` 等），有的（如 `Simulation.#tickBacklog` 之外）不保存；可复现性只在 V8 且抽取顺序不变的前提下成立（`docs/plan.md:126-148`、`AGENTS.md:53-55`）。`generationFingerprint`（`generation-fingerprint.ts:45-111`）是生成结果的 32 位哈希，用于存档守卫和测试。

**Q8：存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：生成参数与种子（用于重生成基础世界）、地形 6 层稀疏差分、地表 8 字段（6 稀疏 + snow/wetness 稠密）、占用/作物码/树冠燃料/初始树冠/扰动日、`recovering` 格集、植被全量（§6.2）、水体特征与桥、矿藏/遗迹状态、建筑与损失、全部人/部落/田/地块/知识/科技/库存、动物/群/本能、世仇（关系 Map、袭击、战利品、阵亡、战士状态）、火山/龙卷/黑洞/下落核弹、火与受热活跃集、余烬、危险区、天气/日历/随机状态、ID 计数、规则、暂停/倍速/tick/积压/视图焦点、水源重算的 settledHeights、植被生长的苗圃/演替/浆果计时。一致性手段：①`snapshot()` 在 `#hasPendingEdits` 时拒绝（`simulation.ts:340-343`）；②`saveWorld` 先等空闲并可能 `update(0)` 冲刷命令（`game-session.ts:132-145`）；③`restore` 有固定顺序先世界/水/导航再各系统（`simulation.ts:375-410`）；④生成指纹与 `land-changed-dialog` 处理“生成器变了”；⑤植物按名称重映射、旧资源 `stone→wood` 迁移、旧炸弹 `durationTicks` 默认（`saved-world.ts:280-332`、`saved-resources.ts:7-80`、`falling-bombs.ts:20`）；⑥损坏存档拒绝加载（`workers/simulation-worker-api.ts:54-62`、`save-database.ts:52-56` schema）。**没有**的是 `SAVE_VERSION` 升级路径（schema 要求 version 字面量 1）、压缩基础层、回放日志。

**Q9：最大性能瓶颈在哪、作者用什么手段解决（证据）？**
最大风险点（按代码推断）在 **worker 单线程的每 tick 工作量**：①全实体线性扫描（`society.ts:221-246, 398-464, 492-498`；`fauna.ts:270-330`）——作者靠“实体规模小（≤10 部落）”规避，未做空间索引；②地表全图扫描——作者用 `ROWS_PER_TICK=32` 切片 + 32 格段稳定跳过（`surface.ts:8-10, 178-235, 277-316`）；③火/受热遍历——`CellSet` 活跃集（`cell-set.ts`、`fire.ts:148-175`）；④导航全图重建——每 50 tick + `#keepsFooting` 增量判定 + 水位去抖 0.7s（`navigation.ts:52-73, 141-157`；`water-recomputation.ts:11, 101-117`）；⑤帧传输——增量行/区域/索引 + `transfer`（`frame-packing.ts:58-86`；`simulation-worker-api.ts:70-105`）；⑥主线程渲染——`FramePacer`、`ResolutionGovernor`、三档画质、地形 patch LOD、植被块桶+稀疏+远变体、角色距离档（`frame-pacer.ts`、`resolution-governor.ts`、`render-quality.ts:17-51`、`patch-grid.ts:123-185`、`vegetation-chunks.ts:70-111`、`people-view.ts:57-61`）；⑦启动——岛屿生成与引擎加载并行、场景预热与管线 settle（`engine-launcher.ts:171-180`、`world-renderer.ts:309-319`）；⑧主线程 UI 更新——`world-store` 125ms 节流（`world-store.ts:9, 181-199`）。仓库无性能基准可证实际瓶颈排序；若扩到 WorldBox 规模，第①与第④最先需要重构。

**Q10：若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **纯参数化神力（点按 + 笔刷）**：最小侵入是 4 处——`content/powers.ts` 加定义（zod 参数自动出 UI）、`simulation/powers/power-registry.ts:36-66` 映射处理器（实现放进 `element-powers/great-elements/land-powers/life-powers` 之一）、`features/powers/power-icons.ts:4` 与 `design/game-icon-sources.ts` 加图标映射（`docs/plan.md:50-56` 明确列出这四处）。处理器只拿到 `PowerTarget` 与 `PowerServices`（world/fire/fauna/people/buildings/hazards/effects/schedule/random...，`power-handler.ts:16-23`），不改帧协议即可通过 `effects.add(...)` 让渲染层已知的 Effect 呈现；若要新视觉特效，则需在 `effects.ts` 加联合成员 + `rendering/effects/effect-view.ts` 加视图。
- **持续型灾害/世界实体**：需在 `Simulation` 构造系统、`step()` 的 `#updateNature/#updateLife` 接入、`snapshot()/restore()` 增加字段（旧档缺省用 `?` + `[]`/`null` 兼容，参考 `volcanoes/tornadoes/fallingBombs`）、`frame.ts` 增加视图字段并在 `frame-builder.ts` 与 `frameBuffers` 同步——侵入较大但模式固定（`tornadoes.ts/volcanoes.ts/black-holes.ts` 是模板）。
- **新玩法规则**：若只是数值/节奏，优先加到 `content/world-rules.ts`（自动出现在设置面板、无需新代码路径）；若是新工作/新建筑，用 `WORK_OPTIONS` 追加项或 `PLANNERS` 追加规划器，数据目录扩展即可；若是“新元素反应”，当前没有干净扩展点，需按 `docs/plan.md:385-508` 新建模块/反应注册表或接受在现有系统间增加回调。
- **世界事件脚本（剧本/场景）**：无现成机制；`Chronicle`/`Effects`/`schedule` 可支撑简单定时事件（`PowerServices.schedule`，`simulation.ts:683-685`），但路线图把 scenarios 列为未做。
