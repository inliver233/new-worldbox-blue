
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

- 现有“数据驱动”仅到**编译期类型目录**（`content/*.ts`）与少量运行时 schema（神力参数、世界规则）。`content/powers.ts` 的每个神力含 `parameters: z.object(...)`，参数面板直接由 schema 元数据生成（`features/powers/power-settings.tsx`），玩家还可拖动 `world-rules` 的 16 个乘数（`content/world-rules.ts:4-59`），这些规则每 tick 通过 `services.rules` 读取（如 `rules.fire.*`、`rules.life.*`、`rules.nature.*`、`rules.storms.*`、`rules.water.*`），所以能在运行时即时生效。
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
