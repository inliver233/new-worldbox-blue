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
| `src/content` | 3,450 | 纯数据目录与 zod 参数 schema | `powers.ts, buildings.ts, technologies.ts, eras.ts, plants.ts, crops.ts, animals.ts, grounds.ts, resources.ts, recipes.ts, world-rules.ts, weather.ts, deposits.ts, parameters.ts` | 全文（buildings/resources/recipes/technologies/eras/world-rules/animals/weather/eras）+ 检索（plants/grounds/powers 其余） | Type Object 目录；`Record<Id, Def>` 类型穷尽；schema 元数据驱动 UI；世界规则 5 组 16 乘数 | 数据驱动、参数元数据同源；`Record` 保证新增枚举不漏项 |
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
6. **气候与地表** `buildClimate`（`climate.ts:21-64`）：温度直减率 `LAPSE_PER_METER=0.0095` °C/m，800–1150 m 额外山顶寒；冰川阈值 -2.4°C；裸岩/弱岩/强岩坡度阈值 0.9/1.15/0.86（冷区另算）；树线 1.6°C；海岸 3°C；河岸抬升；`BIOME_GROUND` 把 13 个生物群系映射为 18 种地面（`content/grounds.ts:4-24` 的 `Ground` 枚举）。岛外填 `Ground.Rock`（`bareOffIsland`），`openWoodland` 用 seed 生成林地开敞度（`woodland` 通道）。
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
