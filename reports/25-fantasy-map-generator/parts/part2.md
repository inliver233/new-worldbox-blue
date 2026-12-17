
## 8. 性能优化、并发与 GPU

### 8.1 内存布局与"不分配"惯例

- **SoA typed arrays**：每 cell 的属性是平行数组（`pack.cells.h: Uint8Array`、`pop: Float32Array`、`state/culture/religion: Uint16Array` 等，`src/types/packed-graph.ts:23-53`），生成器循环一律 `for (const i of cells.i)` 下标访问而非对象数组；`docs/architecture/architecture.md:671-690` 把它列为硬性纪律（"`O(n²)` scan over cells is a bug at map scale"）。`cells.i` 在 Voronoi 阶段构造为 `Uint32Array.from({length: points.length}, (_, i) => i)`（`voronoi.ts:174`）。
- **WeakMap 缓存跟随对象生命周期**：`Pack.quadtreeCache` 以 `graph.cells.p` 数组引用为键（`pack-generator.ts:14, 78-87`）；`Grid.rasters` 以 `GridGraph` 为键（`grid-generator.ts:22, 137-150`）；`Corpora.chains/sounds` 以名表数组引用为键（`corpora.ts:24-25, 32-39, 74-83`）；`Coastline.shapes` 以 `Feature` 对象为键（`coastline-generator.ts:54, 103-108`）；`Events.indexes` 以事件数组引用为键（`events.ts:158-161`）。世界被整体替换时旧图自然可回收，避免"缓存比世界活得久"的泄漏（`architecture.md:733-749`）。
- **BFS/查询不分配**：`Grid.getRings` 用自增 `visit` 戳数组去重而非 `Set`（`grid-generator.ts:103-128`）；`getRaster` 把格点投影到规则像素栅格并缓存，供 3D/图像/烘焙使用（`grid-generator.ts:131-151`，`Grid.rasterize` `154-163`）。
- **优先队列**：`FlatQueue<T>` 为二叉最小堆、ids/values 双数组（`src/utils/flat-queue.ts:1-69`），用于文化/国家/省份/宗教/市场扩张、道路/旅程寻路、战斗寻路。堆中存的是 `{cellId, ...}` 对象或 cell id，按总代价出堆，并有"过期项跳过"（`path-utils.ts:356`）。
- **空间索引**：d3 `quadtree` 的延迟构建（`markets-generator.ts:138-155` 自定义 `tree.visit` 统计邻域数量）。

### 8.2 并发：没有 Web Worker

- 检索 `src/` 只有 PWA 的 `registerServiceWorker()`（`src/app/lifecycle.ts:23, 43`），**未发现 `new Worker` 或 SharedWorker** 用于生成/计算；求值全部发生在主线程。`Pipeline.run` 对返回 Promise 的步骤 `await aside(result)`（`pipeline.ts:33-34`），目前只有 `heightmap` 的预制图片加载是异步（`heightmap-generator.ts:437-501`），`aside` 用于在等待时让出一次事件循环（`src/utils/probability-utils.ts` 导出的 `aside` 在 `pipeline.ts:5` 导入）。
- 战斗模拟的"排练"是同步主线程计算，靠预算约束（1.5 s/100 ms）而非线程并行（`docs/domain/battles.md:38-40, 96`）；文档记录过"四十个攻坚营各自寻路一 tick 要 150 ms"由此改为共享朝向路径（`battles.md:179`）。
- `[推断]` 对自研项目：FMG 的生成流程 10 秒级（46 步）在主线程，大图会阻塞 UI；我们的生成若放到 Worker，需保证 `pack/grid` 是纯数据（FMG 已强制生成器不碰 DOM，`CONTEXT.md:33`，因此搬运障碍主要在全局 `options/styles` 与 `Math.random` 注入）。

### 8.3 渲染性能：SVG 分层、批量字符串、视口物化

- **图层注册表**（`src/renderers/layers.ts:264-411`）：38 个图层按 `mapLayers` 顺序为 z 序；`draw(...ids)` 只按序画指定且激活的层并记录 `performance.measure(layer.id)`（`layers.ts:141-148`）；隐藏图层默认执行 `eraseContent` 丢弃子节点（`229-255`），只有 `keepContent: true`（如 `landmass`、`lakes`、`coastline`、`trade`、`vignette`、`legend`）才保留；`eraseAll()` 在换世界前统一调用（`171-177`）。
- **一次写入 SAMPLE**：`drawStates` 先 `getIsolines(pack, cellId => cells.state[cellId], {fill:true, waterGap:true, halo})` 把同国相邻 cell 合并成少数多边形，再 `buildFillPaths` 拼出字符串一次性 `innerHTML` 写进 `statesBody`、`statesHalo`（`src/renderers/draw-states.ts:9-31`）；高度图渲染器以 d3 曲线 + `getHachures`/`getHeightContours` 生成路径（`src/renderers/heightmap/draw-heightmap.ts:1-70`；`docs/architecture/architecture.md:696-714`："Assemble a layer as one string and write it with a single injection"）。
- **视口物化（viewport culling）**：`ViewportLayers`（`src/renderers/viewport/viewport-renderer.ts:58-130`）是一个带 `requestAnimationFrame` 合并的渲染器；所有注册层在缩放/平移后 `schedule()` 仅对可见 bounds 内对象 materialize，离开视野即移除。注册了 12 个图层：`burgIcons`（`draw-burg-icons.ts:12`）、`emblems`（`draw-emblems.ts:57`）、`relief`（`draw-relief-icons.ts:27`）、`rivers`（`draw-rivers.ts:26`）、`routes`（`draw-routes.ts:25`）、`markets`（`draw-markets.ts:14`）、`goods`（`draw-goods.ts:21`）、`markers`（`draw-markers.ts:10`）、`labels`（`labels-renderer.ts:12`）、`cellIndexes`/`gridIndexes`（`draw-cells.ts:9`、`draw-grid.ts:26`）、`ocean-cache`（`ocean-cache.ts:45`）。标签层 `Scene<LabelData>` + `reconcileGroup` 按组增删 DOM（`labels-renderer.ts:19-30, 95-130`），`docs/updates/v1.149.0` 的"Rendering performance"一节说明这是 v1.149 的优化（数百到数千 DOM 节点之差）。
- **缩放/平移的每帧预算**：d3 zoom 只对 `#viewbox` 写一个 `transform`（`src/ui/map/zoom.ts:12-15, 57-79`）；`DEFAULT_SCALE_EXTENT = [1, 20]`（`zoom.ts:9`）；每帧只更新 transform、scaleBar、coordinates，并按 `options.app.performance.viewportRedraw`（`continuous` 时即时缩放字号并 `ViewportLayers.schedule()`，`settled` 时等手势结束再 `invokeActiveZooming()`，`zoom.ts:82-111`）。性能预设三档：`quality`（geometricPrecision + stateHalos + continuous）、`balance`（optimizeSpeed + 无 halo + continuous）、`speed`（optimizeSpeed + 无 halo + settled）（`src/renderers/performance.ts:8-12, 56-64`），作用到 `#viewbox` 的 `shape-rendering` 与 states 的 halo 子层。
- **大图层栅格化**：`ocean-cache.ts` 把海洋矢量组保留在 `<defs>`，仅对可见区域用 canvas 栅格化成图像（`PADDING = 512`、`MAX_PIXELS = 16_000_000`，`ocean-cache.ts:16-17, 20-50`），编辑导出时 `restoreOceanVectors` 还原（`save.ts:117`、`export.ts:376`）。
- **标签避让**：`src/controllers/annotations/labels/label-spread.ts`（1031 行）以候选位置 + 冲突交互图 + 局部搜索求解标签重叠（`SolverState`/`LabelPlacementSolution`，`label-spread.ts:55-85`），带 Alea 种子。
- **字体/图标**：`services/fonts.ts` 只加载使用到的字体（`save.ts:97-103` 的 `getUsedFonts` 写入存档）；图标通过 icon-set 按需 `Icons.loadAll`（`layers.ts:151-154`）。

### 8.4 GPU / WebGL / Canvas

- **3D 视图**为纯表现：three.js 懒加载 chunk（`architecture.md:346-348`；实现 `src/controllers/view-3d.ts`、`src/renderers/view-3d-renderer.ts` 1185 行），支持 Mesh 与 Globe 两种模式，不修改地图数据（`docs/domain/3d-view.md:3-16`）。
- **侵蚀烘焙** `src/renderers/erosion-bake.ts`（1071 行）：在 GPU 上做"noise-based erosion appearance filter"把粗高度图变成带山脊/沟谷/河谷的密集网格，**不是水力模拟**（`erosion-bake.ts:1-6`；`docs/domain/3d-view.md:44-48`）；`makeKey` 用 FNV-1a 对 params 与栅格哈希跳过重复烘焙（`erosion-bake.ts:43-60`）。
- **战斗画面**：`draw-battle-light.ts` 用 WebGL2 片元着色器按太阳/天气烘焙地形明暗（俯视 `docs/domain/battles.md:334`）；`draw-battle-weather.ts` 用片元着色器画雨/雪/雾/热浪；地面用 canvas 平滑 biome 色（`battles.md:332-335`）。
- **Canvas 导出**：`export.ts` 支持 SVG/PNG/JPEG/切片 PNG/区域图/GeoJSON（`export.ts:997-1009`）；卫星纹理 `draw-satellite-texture.ts`（691 行）、GIF 动画用 `gifenc`（`battle-animation.ts`、`trade-animation`）。`erosion-bake`/`draw-satellite-texture` 不在 `layers.ts` 中常驻，属于按需层。

### 8.5 规模、基准与测试

- 规模档位写入 `src/data/graph-density.ts:4-27`（1,000–100,000 点；`cellsDensityColor` 对 >50,000 显示红色"performance starts to suffer"）；文档声称"even on large maps (100k cells)"（`architecture.md:9`）。
- 自动基准 `npm run benchmark`（`scripts/benchmark.mjs`；`docs/architecture/benchmark.md:3-20`）：对比 merge-base 与工作树，同一 seed、10k cells、1280×720 视口，跟踪六项——生成（Generation Pipeline 总时长）、绘制（各层 draw 累加）、缩放 page work / painting、平移 page work / painting；判定阈值：总计中位比 >10% 且每轮一致，分项 >25% 且 ≥10 ms（`benchmark.md:50-55`）；数据来自 `Pipeline.run` 与 `Layers.draw` 的 `performance.measure`（`benchmark.md:24-26`；`pipeline.ts:39-41`；`layers.ts:144-146`）。
- 测试：`src/` 245 个 `.test.ts`（41,144 行），含生成器单测、`*.scenarios.test.ts` 真实地图场景测试（`package.json:23`、`vitest.scenarios.config.ts`）、`tests/e2e`（14 个 Playwright 文件，`package.json:24`）；`map-integrity.ts` 提供约 40 条结构不变量（`map-integrity.ts:15-50`）。战斗与渲染有单独测量数字（`battles.md:179, 258`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 `.map` 文件格式：CRLF 分隔的"行记录"（历史包袱，见 §12）

`Save.prepareMapData()`（`src/services/io/save.ts:72-221`）产出纯文本，`load.ts:220` 用 `content.split("\r\n")` 还原为 `string[]`。**第 0 行**为 `VERSION|license|date|seed|width|height|mapId`（`save.ts:77-84`）；**第 1 行** `JSON.stringify(options.map)`（`save.ts:87`）；其余行按固定下标存放：

| 下标 | 内容 | 形式 | 锚点 |
|---|---|---|---|
| 0 | 头信息 `version|license|date|seed|width|height|mapId` | 管道分隔 | `save.ts:77-84` |
| 1 | `options.map`（本图配置） | JSON | `save.ts:87` |
| 3 | biomes | JSON | `save.ts:130, 151` |
| 5 | 整张 SVG（`XMLSerializer` 序列化克隆）——注释写明 TEMPORARY，仅兼容旧版 | XML 字符串 | `save.ts:110-121, 154` |
| 6 | `gridGeneral = {spacing,cellsX,cellsY,boundary,points,features}` | JSON | `save.ts:123-124, 155` |
| 7–11 | `grid.cells.h/prec/f/t/temp` | 逗号连接数字（typed array 文本） | `save.ts:156-160` |
| 12–15 | features / cultures / states / burgs | JSON | `save.ts:161-164` |
| 16–27 | `pack.cells.biome/burg/conf/culture/fl/pop/r/road(弃)/s/state/religion/province/crossroad(弃)` | 逗号文本 | `save.ts:165-178` |
| 29–30, 32 | religions / provinces / rivers | JSON | `save.ts:179-182` |
| 34 | fonts | JSON | `save.ts:97-103, 183` |
| 35–39 | markers / cellRoutes / routes / zones / ice | JSON | `save.ts:184-188` |
| 40, 42–44 | good / markets / deals / market | 文本与 JSON | `save.ts:189-193` |
| 46–48 | measurers / labels / styles | JSON | `save.ts:194-197` |
| 49–53 | relief / layers / graphOverride / journeys / legends | JSON | `save.ts:198-202` |
| 54–56 | prosperity / development / events | 文本与 JSON | `save.ts:203-205` |

加载端 `parseLoadedData`（`src/services/io/load.ts:270-390`）逐项还原：`grid = JSON.parse(data[6])` 后 `Uint8Array.from(data[7].split(","), Number)` 等（`load.ts:305-313`）；实体 `JSON.parse(data[12..])`（`334-349`）；旧字段缺失时给默认（如无 religions 时给 `[{i:0,name:"No religion"}]`，`338-339`）；随后 `autoUpdate?.resolveVersionConflicts(...)`（`load.ts:380`）、重建 Voronoi（`grid-generator.ts:50-60`）、`GraphOverride.restore`、`Layers.restore(data[50])` 与覆盖层重绘。

### 9.2 版本、迁移与修复

- 版本号唯一来源 `VERSION = "1.162.0"`（`src/services/versioning.ts:26`）；文件头注明"**`.map` 文件格式视为公共 API**"，按 SemVer 升级（`versioning.ts:2-19`）。
- `src/services/io/auto-update.ts`（2705 行）用 `isOlderThan(tagVersion)` 顺序块迁移旧存档（`auto-update.ts:131` 定义；`140` 1.160.0 名基迁移、`142` 1.139.0、`169` 1.142.0、`176` 1.0.0 …… 一直到 1.x），只在旧版本加载时执行一次；`docs/architecture/architecture.md:538-552` 规定迁移只放这里、不重跑生成器、只补齐缺失、不改用户数据；`load.ts:275` 仅当 `isOutdated` 时动态 `import("./auto-update")` 以省主包体积。
- 另有 `MapRepair`（`src/services/io/map-repair.ts` 318 行）、`styles-legacy.ts`（1046 行，旧 SVG 内联样式 → `styles` 记录）、`map-restoration.ts`（1137 行）分别处理损坏存档、旧样式与改图后的数据保留。
- 版本冲突/过旧文件在 `showUploadMessage` 中向用户提示并可选更新（`load.ts:178-195, 233-252`）。

### 9.3 配置：zod schema + 两个存储域

`src/model/options/options-model.ts:45-60` 声明全局 `options: OptionsData`；`optionsSchema` 在 `options-schema.ts` 用 zod 定义三个 section（`docs/architecture/configuration.md:5-17`）：

- `options.map`：随 `.map` 保存的所有"关于这张图的事实"（seed、graph、geography、climate、cultures.set、lore、units、style preset、goods、nameBases、military units、transports、eras、coastline、relief rules、burg/label groups、自定义 icons 等）；
- `options.generation`：**请求**（下一次生成的密度、数量、比率），永不进 `.map`；
- `options.app`：本浏览器偏好（性能、语言、战斗显示等），永不进 `.map`。

整对象存 `localStorage["fmg-options"]`，唯独 `customIcons` 与 `nameBases` 超长部分放 IndexedDB（`fmg-custom-icons`/`fmg-namebases`，`options-model.ts:47-51`；`configuration.md:11-17`）；`Options.save()` 防抖 500 ms（`SAVE_DELAY`，`options-model.ts:57`）；读取失败/存储满时保留旧值并提示；`Pins` 保存"用户钉住不被随机化"的值（`options-model.ts:9`；`lore.ts:13-15`）。
- `docs/architecture/configuration.md:75-100` 给出归属判定表与测试："除有意重新生成该元素外，还有谁需要这个值？"——只有生成器读的进 `generation`，长期被其它模块读的进 `map`。

### 9.4 数据驱动与"Mod"边界

- FMG **没有插件/脚本 Mod API**，也没有 Lua/XML 规则文件；其"可 Mod 化"体现为**可编辑定义集**全部进 `options.map`：商品目录 `goods`（名称/价值/配方/分布/乘数）、名基 `nameBases`（可在 Namesbase Editor 新建/编辑，`docs/domain/semantic-names.md:206`）、军队单位 `military.units`、运输方式 `transports`、纪元 `eras`、burg 分组、标签分组、商品/图案、纹章盾型、海岸线规则、地形图标规则、样式预设（`services/style-presets.ts`、`controllers/style/style-presets-editor`）。
- 静态常量都在 `src/data/`（`architecture.md:527-537`："Data, not behaviour"），如 `goods.ts`、`name-bases/*.ts`、`culture-sets.ts`、`heightmap-templates.ts`、`markers.ts`、`emblems/`、`battle-options.ts`、`diplomacy.ts`、`expenses.ts`、`journey-lore.ts`。校验：样式/选项用 zod（`styles-schema.ts:1-50`、`options-schema.ts`），模型 setter 自行 `requireName/requireColor/requireOneOf` 等（`utils/validation-utils.ts`）。
- 用户可导入/导出 CSV 表格（编辑器的 CSV 下载/上传走 `Controllers.CsvUpload`，`architecture.md:567-575`）与 JSON 数据导出（`Full/Minimal/PackCells/GridCells` 四种，`src/services/io/export-json.ts:10-14, 36-52`）；地图导出 SVG/PNG/JPEG/切片/区域/GeoJSON（`export.ts:997-1009`）；助手（Assistant）的 `read_map` 工具可直接在页面作用域执行模型生成的 JS（`architecture.md:576-591`，明确为"用户只加载可信地图"的已披露风险）。

## 10. 表现层与交互/网络

### 10.1 地图 SVG 结构与样式

- 页面模板 `index.html` 持有 `#map` → `#viewbox` 的 SVG 骨架；图层 `<g>` 由 `Layers.init()` 按注册顺序创建并加 `data-layer`（`layers.ts:61-83`），样式按 `data-layer`/`data-group` 寻址而非元素 id（`architecture.md:651-659`）。
- 外观不是 DOM 内联样式：一个可序列化的 `styles` 记录（由 `src/model/styles/styles-schema.ts` 的 zod 声明生成类型与默认值，`styles-schema.ts:1-50`；`architecture.md:187-221`）保存每层/每组的 `attrs`（写回 SVG）、`options`（渲染器输入，不写 DOM）、`groups`（命名子组）；`StyleWriter.write` 按 `data-layer` 写属性（`StyleWriter`，`load.ts:19` 导入）；图层**可见性与顺序**不入样式，属 `Layers.state` 随存档保存（`layers.ts:198-221`）。`default-styles.json` 为默认记录，`style-presets` 提供预设（`services/style-presets.ts`）。
- 渲染器只读 state 且幂等（`architecture.md:453-488`）；坐标路径统一 `rn` 取整缩短字符串（`architecture.md:714`）。

### 10.2 端到端调用链（必含）

**链 A：用户请求重新生成（F2/`FMG.regenerateMap({seed})`）→ 世界替换 → 全图重绘 → 保存**

1. `window.FMG.regenerateMap`（`src/app/fmg.ts`，`CONTEXT.md:69-74` 示例）或 F2 热键 `regeneratePrompt()`（`src/app/hotkeys.ts:50`）调用 `src/app/lifecycle.ts` 的 `generate(config)`（`lifecycle.ts:77-147`）。
2. `setSeed`、`Options.randomize()`、`applyGraphSize` 写入 `options.map.seed/graph`（配置变更）。
3. `await GenerationPipeline.run({ graph })`（`lifecycle.ts:91`）→ `Pipeline.run`（`pipeline.ts:22-48`）按 `generationPipelineSteps`（`generation-pipeline.ts:38-85`）逐项调用生成器单例：`Grid.prepare` 重建 Voronoi → `HeightmapGenerator.generate` 写 `grid.cells.h` → `Features.markupGrid`/湖泊 → `Temperature`/`Precipitation` 写 `grid.cells.temp/prec` → `Pack.generate` 换掉 `pack`（并使 `pack.cells.*` 全部按新索引重写）→ `Rivers/Biomes/Ice/Goods/Population/Cultures/NameBases/Cultures.defineNames/Lore/.../States/Routes/Development/Religions/Provinces/Markets/Production/Taxes/Military/Markers/Zones/...`。每步只改 `grid`/`pack`/`options.map`，不碰 DOM（`CONTEXT.md:33`）。
4. 返回后 `registerMap()`（`src/model/map-history.ts:19-47`）记录历史、`log.info` 打印统计并 `window.dispatchEvent(new CustomEvent("map:generated"))`；失败则走 `showError`/生成错误对话框（`generation-pipeline.md:43-46`）。
5. 调用方（`lifecycle.ts` 内的重绘流程 `finalizeHeightmap`/`drawAll` 路径）在替换世界时调用 `Layers.eraseAll()` 释放旧图层与模块缓存（`layers.ts:171-177`；`architecture.md:747-749`），随后 `Layers.drawAll()`（`layers.ts:156-169`）按 z 序逐层 `draw(layer)`；如 `drawStates` 读 `pack.cells.state` 与 `styles` 生成 isoline 路径字符串一次性 `innerHTML`（`draw-states.ts:9-31`），`drawLabels` 重建 `Scene` 并只物化视口内标签（`labels-renderer.ts:19-30`）；此时标签/浮雕/徽章/河流等 12 个 `ViewportLayers` 层在缩放平移时增量物化（`viewport-renderer.ts:58-130`）。
6. 用户随后 `Ctrl+S`：`hotkeys.ts:27-30` → `Services.Save.toMachine()`（`services/index.ts` 注册，`Services.Save` 为 eager，`lazy-loading.md:53-55`）→ `prepareMapData()`（`save.ts:72-221`）序列化 → `saveToFileSystem` 下载 `.map`（`save.ts:232-243`）；自动保存 `services/autosave.ts` 轮转写 IndexedDB（`save.ts:216-220`）。重新打开时 `Load`：读文本 → 拆 CRLF → 版本校验 → 必要时 `auto-update.migrate`（`load.ts:270-279`）→ `grid` 重建 Voronoi（`grid-generator.ts:50-60`）→ 还原 typed arrays 与实体 → `Layers.restore` 并重绘（`load.ts:384-...`）。

**链 B：玩家打完一场战斗并"应用" → 历史事件 → 存档**

1. 战斗界面（`controllers/political/battle/battle-screen.ts`）驱动的确定性模拟（`battle.ts` + `general.ts`/`battalion.ts`）在应用时调用 `BattleReplays.record` 生成回放（`battles.md:343-351`）。
2. `Events.add({type:"battle", cell,x,y, attackers, defenders, winner, replay, regiments, start, end})`（`events.ts:43-55, 68`；`EventsModel.add` 为唯一写入者，`events.ts:1`）写入 `pack.events`；必要时自动建一场同年开合的战争（`battles.md:345`）；同时 `Military` 扣除军团兵力。
3. Chronicle/事件对话框通过 `Events.list/parts/yearsOf` 读取（`events.ts:163-191, 217-219`）；`pack.events` 进入 `.map` 记录 56（`save.ts:205`、`load.ts` 加载）。

### 10.3 交互与撤销

- **编辑流程统一模式**：编辑器（`src/controllers/**/xxx-editor.ts`）打开对话框 → 用户操作 → 调模型 setter（校验并改 `pack/options`）→ 调 `Layers.draw(...)` 重绘受影响层；面板在关闭时销毁 DOM 与监听（`architecture.md:860-887`），避免长会话内存增长。
- **撤销**：**没有全局 undo/redo 栈**。有三处局部撤销：① 绘制编辑器 `paint-editor.ts` 保存每笔的 `Map<cellId, 旧值>`，`historyLimit = 100`，`undo()` 弹栈回写（`src/controllers/paint-editor.ts:51-63, 296-313`），States/Provinces/Cultures/Religions/Biomes/Zones/Markets 七个编辑器共享（`v1.149.0` 更新日志 "Paint Area rework"）；② 高度图模板编辑的 `restoreHistory(edits.n - 1)`（`heightmap-editor.ts:223, 284`）；③ 助手提案有 apply/undo/discard（`controllers/assistant/proposals.ts`）。地图级图编辑通过 `GraphOverride` 记录 `[原值, 新值]` 增量并随存档（`graph-override.ts:14-50`，`data-model.md:16-18`）。`[推断]` 对 WorldBox-like，若需要"任意操作撤销"，FMG 的做法不够，需要命令模式或世界快照。
- **高程图编辑的三种重建模式**是重要的交互-数据一致设计：Keep（最快，不改海岸）/Erase（整条 ErasePipeline）/Risk（重建图 + `MapRestoration` 快照恢复，失败 `transaction()` 回滚）（`heightmap-editor.ts:452-454, 461-507`；`generation-pipeline.md:161-208`）；选 Risk 时明确提示"可能产生不可预测错误"（`heightmap-editor.ts:443`）。
- **其它交互**：`ui/map/map-brush.ts` 笔刷半径/手势；地图点击事件委托（`ui/map/viewbox-events.ts`）；快捷键（`app/hotkeys.ts:17-60`：Ctrl+S 保存、Ctrl+C 存 Dropbox、F2 重生成、F6 存浏览器、F9 快速读档、Space Omnibar、Esc 关对话框、Delete 删选中元素、O 切 3D 设置、Ctrl+Q 保存提醒，以及图层快捷键 `getLayerByShortcut`）；`omnibar` 命令面板；`world-configurator` 改世界参数后 `updateWorld` 局部重生成（`generation-pipeline.md:246-250`）。

### 10.4 网络、同步与外部服务

- **无多人/无联机同步**，无预测回滚；确定性用于本地可复现（seed 与 `.map`），不是用于网络。
- 网络功能仅三类：`services/io/cloud.ts` 的 Dropbox 保存/读取/分享链接（`save.ts:24-28, 245-249`；`load.ts:56-90`）；可选 AI 助手（`controllers/assistant/`、`services/assistant/azgaar-server` 文档问答与 Discord 登录、`services/assistant/provider` 用户的 OpenAI 兼容 Provider，`architecture.md:576-591`；`docs/prd/assistant.md`）；PWA `registerServiceWorker()` 与离线预缓存（`lifecycle.ts:43`、`scripts/pwa-precache.mjs`）。
- 分享/链接参数：`services/url-params.ts`（`?seed`、`?maplink`、`?layers`、`?preset`，见 `v1.149.0` 更新日志与 `docs/wiki/URL-parameters.md`）；`window.FMG` 作为自动化/控制台脚本面（`architecture.md:615-627`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：FMG 是"世界构建器"而非"世界模拟器"，迁移时要区分"宏观生成"（可直接借）与"持续模拟"（需自研或另找参考）。适配代价按我们代码量估算：低 = 直接移植思路；中 = 需重构；高 = 需设计与大量调参。

### Must

| 机制 | 为什么 | 落地要点（数据结构/伪代码） | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **两阶段 Voronoi 图（grid → pack）** | 统一 cell 拓扑、可做邻居扩散/边界提取/寻路；pack 只在陆地与海岸加密，省算力 | `points: [x,y][]` + `cells{i,c,v,b}` + typed arrays；先 Lattice+Delaunator，再丢深海点并对长海岸边插中点重建 | `grid-generator.ts:31-48`；`lattice.ts:90-124`；`pack-generator.ts:17-65`；`voronoi.ts:166-178` | 低（直接引入 delaunator） |
| **SoA typed-array 世界状态 + 稳定 id** | 10 万 cell 不 OOM、循环快、易序列化；实体按 id 引用 cell 属性数组 | `cells.h: Uint8Array; cells.pop: Float32Array; cells.state: Uint16Array; ...`；实体数组 0 号保留 | `packed-graph.ts:23-82`；`population-generator.ts:31-32` | 低 |
| **FlatQueue Dijkstra 区域扩张** | 文化/国家/省/宗教/市场共用一套"边际成本 + 预算 + 锁定"生长，可解释、可调参 | `queue.push({cell, prio}, prio)`；`totalCost = prio + 10 + cellCost/expansionism`；`cost[cell]` 最优；超预算剪枝 | `cultures-generator.ts:1870-1947`；`states-generator.ts:456-522`；`provinces-generator.ts:186-215`；`religions-generator.ts:1077-1125`；`markets-generator.ts:181-241` | 低 |
| **声明式有序管线 + 每步计时与隔离 RNG** | 生成顺序即依赖图，容易插入/裁剪步骤与做局部重算；定时与错误定位统一 | `steps.push({id, run(ctx)})`；步骤内 `Math.random = Alea(seed)` 或派生 `seed|domain|id`；失败带步骤名 | `pipeline.ts:13-49`；`generation-pipeline.ts:38-140`；`history-generator.ts:148-156`；`toponyms-generator.ts:237-239` | 低 |
| **语义命名两步法（Meaning × NameBase）** | 名字可解释、可翻译、可改文化重命名，避免"随机音节堆砌" | `Meaning = {pattern, tokens, origin}`；`Sites.read → 加权抽 concept → 模板渲染 + 音变规则 + 去重`；人名/地名/国名分表；MBC 链 + 3-gram 语感过滤 | `toponyms-generator.ts:289-322`；`meanings.ts`；`corpora.ts:43-72, 108-166`；`semantic-names.md:116-147` | 中高（需数据投入） |
| **锁定（lock）+ 局部 regenerate + 快照恢复** | 玩家/用户手改的大陆、国家不被重生成冲掉；编辑代价可控 | 实体 `lock?: boolean`；生成器跳过/保留锁定；重建图时 `snapshot()/restore()/transaction()` 按位置就近找 cell 与匹配特征 | `cultures-generator.ts:1879-1894`；`states-generator.ts:469-484`；`map-restoration.ts`；`generation-pipeline.md:186-244` | 中 |
| **图层注册表 + 批量字符串渲染 + 视口物化 + 隐藏即丢弃** | SVG/DOM 是主要瓶颈；把"可见层/视口内实体"作为唯一物化集合 | `mapLayers` 有序数组（id/parent/children/draw/erase/keepContent/icons）；`draw`：`el.innerHTML = markup`；`ViewportLayers.register({id, render})` + `Scene`；rAF 合并 | `layers.ts:264-411, 141-148, 229-255`；`draw-states.ts:9-31`；`viewport-renderer.ts:58-130`；`zoom.ts:82-111` | 中 |
| **版本化存档 + 一次性迁移函数** | 线上存档不可丢；格式演进可审计 | 头行带 `VERSION`；`isOlderThan(tag)` 顺序迁移块；只在加载执行一次；持久化显式列出每个字段与默认 | `save.ts:72-221`；`load.ts:270-390`；`auto-update.ts:131-180`；`versioning.ts:2-26` | 中（建议直接采用 JSON 单对象而非 FMG 的行格式） |
| **确定性战斗模拟（固定 tick + 回放录制）** | 可复盘、可存档、可导出，无浮点网络同步 | `TICK_SECONDS=8`、`ROUND_TICKS=6`；seed 骰子开局定；每 tick 批量结算；`replay` 存 setup+干预+seed | `battle-scale.ts:3`；`movement.ts:39`；`battle.ts:863`；`battles.md:35-40, 343-351` | 高 |

### Should

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 高程图模板 DSL（Hill/Pit/Range/Trough/Strait/Mask/Add/Multiply/Smooth） | 数据驱动地貌、易加新模板与编辑器；无需噪声调参 | 每行 `Tool count height rangeX rangeY`；BFS 扩散 + 幂衰减；`blobPower/linePower` 随格数缩放 | `heightmap-generator.ts:87-365, 447-461`；`data/heightmap-templates.ts:3-6` | 低 |
| 河流按高度排序汇流 + 流量阈值 + 下切 | O(N log N)、天然分叉汇流、宽度/通航可算 | `sort(land by h desc)`；`fl[i]+=prec`；`fl<30` 不成河；`flowDown` 合并小支流；`downcut` ≤5 | `river-generator.ts:240-329, 424-436, 843-852` | 低 |
| 群系矩阵 + 湿度/温度带 | 简单、可控、可加自定义群系；参数即数据 | 5×26 `biomesMatrix`；moisture 由降水+河+邻居均值；特例（沙漠/湿地/冰川）先判 | `biomes-generator.ts:150-156, 177-193, 272-288` | 低 |
| 特征轮廓分形海岸线 | 渲染期轻量、按位置噪声局部稳定、不改数据 | 顶点简化→中点位移分形；粗糙度场 2 层 value noise；平滑段 B-spline、碎裂段 Catmull-Rom | `coastline-generator.ts:30-41, 122-186, 228-286` | 低 |
| 事件模型 `pack.events` + 回放 | 把战争/战役/联盟/附庸统一为可查询带日期记录，支撑编年史 | `type: war/battle/alliance/vassalage/custom`；`attackers[]/defenders[]`；`BattleEvent.replay` | `events.ts:12-68`；`docs/prd/events.md:34-60` | 低 |
| 经济"冻结一日"结算 | 无随机、可复现、可解释；避免逐 tick 经济模拟的复杂度 | 市场 `stock/price`；价格纯函数 `list×((depth+demand)/(depth+supply))^2`；burg 按 √pop×dev 轮转；交易日志 `deal` 元组 | `trade.ts:16`；`markets-generator.ts:181-241, 344-355`；`economy.md:3, 82-125` | 中 |
| zod 单一 schema 生成类型/默认/校验/表单 | 避免默认值、校验与 UI 漂移 | `styles-schema.ts` 每个字段带 meta；`Options.fromIndexedDB`/`parse` 整段替换不合并 | `styles-schema.ts:1-50`；`configuration.md:5-17, 36-45` | 中 |
| 视口层视图裁剪 + 重图层栅格化 | 大图标签/徽章/图标数量爆炸时唯一可行的 SVG 方案 | `Scene` 存数据、DOM 仅视口内；`ocean-cache` 用 `<defs>` 保留矢量、canvas 出图 | `labels-renderer.ts:19-130`；`ocean-cache.ts:20-50` | 中 |
| 结构不变量 + 场景测试 + 基准脚本 | 生成管线长，缺测试会静默破坏引用 id | `MapIntegrity` 规则表；`*.scenarios.test.ts`；`benchmark.mjs` 六项指标 | `map-integrity.ts:15-50`；`benchmark.md:3-60` | 低-中 |
| 命名/视觉图标四叉树最小间距放置 | 避免据点扎堆；可复现 | `quadtree.find(x,y,spacing)` 拒绝；spacing 逐次 ×0.9 或 /1.2 退让 | `burgs-generator.ts:106-182`；`cultures-generator.ts:1704-1721`；`states-generator.ts:291-334` | 低 |

### Nice

- 3D 视图与 GPU 侵蚀外观烘焙（three.js 懒加载、FNV 缓存键，`erosion-bake.ts:1-60`、`docs/domain/3d-view.md`）——提升观感，不参与模拟。
- 纹章生成器（`model/political/emblems-generator.ts`、`renderers/emblems/*`，移植自 Armoria，`architecture.md:324-333`）。
- 编年史/旅程/标记（`story/` 目录）：旅程寻路与叙事（`journeys-generator.ts:1-60`、`journey-story.ts`）与 30+ 类 POI 标记（`markers-generator.ts:1-60`）可作 WorldBox-like 的"事件点/传说道具"。
- 标签避让求解器（`label-spread.ts`）、Omnibar 命令面板（`controllers/omnibar`）、Assistant 的 `read_map`/`propose_change` 工具回环（`architecture.md:576-591`）。
- 内置战斗画面（WebGL 光照/天气/镜头/回放导出）——成本高，可按需裁剪。

## 12. 避坑、失败教训与未竟之处

### 12.1 有真实证据的坑（带触发条件）

1. **全局 `Math.random` 被当作可替换 RNG**——生成器在开头写 `Math.random = Alea(seed)`（`grid-generator.ts:32`、`heightmap-generator.ts:438`、`precipitation-generator.ts:34`、`river-generator.ts:229`、`features-generator.ts:107, 440`、`provinces-generator.ts:94`、`routes-generator.ts:239`）。触发条件：任何新函数用了随机却未重设种子，或生成器间的调用顺序变了，生成结果就漂移；注释里专门写"legacy quirk ... fixing it changes every map"（`precipitation-generator.ts:65`）和"keep seeded generation identical to the legacy `> 0.85`/`> 0.8` checks"（`heightmap-generator.ts:519-520`）说明历史随机序列已被冻结成契约。**不要照抄**：注入显式 `Rng` 句柄或分域种子。
2. **隐式全局状态耦合**：`pack`/`grid`/`options`/`styles` 是全局（`CONTEXT.md:92`）；文档承认"the execution order is the dependency graph"（`generation-pipeline.md:5-8`），顺序错一步（例如 Goods 在 markets 之后、或 `regraph` 后还用旧 pack cell id）不会报错而是产生悬空引用。触发条件：新增管线步骤或局部 `regenerate` 时漏了另一条管线。`MapIntegrity` 是为兜底存在的（`map-integrity.ts:1`）。
3. **多条手工重建路径会悄悄落后于管线**：`generation-pipeline.md:181-208` 明说 Keep、Risk、Resample 三处"not (yet) expressed as pipelines, and each one is a site that can silently fall behind when a generation step is added"；`ErasePipeline` 与 `GenerationPipeline` 靠手工保持同步（`generation-pipeline.md:167-169`）。触发条件：新增生成步骤后忘了加进 `erasePipelineSteps`（文档给 Checklist，`generation-pipeline.md:252-268`）。
4. **把渲染产物当数据库的历史包袱**：`.map` 记录 5 保存整页 SVG，注释写明仅是临时兼容（`save.ts:110-121, 154`，`TEMPORARY SAFETY MEASURE`）；旧版迁移要靠读 SVG 内联样式（`styles-legacy.ts` 1046 行；`load.ts:384`）；`docs/updates/v1.149.0` 明确反思"the generator has been **using its own drawing as a database**"。触发条件：改样式/图层 DOM 结构都会牵动迁移。**不要照抄**：存档只存状态，不存渲染副本。
5. **行式存档靠下标追加、带大量废弃占位**：`save.ts:148-215` 里 `data[2]`、`data[4]`、`data[23]`、`data[28]`、`data[31]`、`data[33]`、`data[41]`、`data[45]` 等均为 `""`（注释 deprecated），新字段只能往末尾加（55、56 为 prosper/development、events 在 57）；下标无 schema，读端要小心错位（`load.ts:305-390`）。触发条件：任何字段重排或插入。**不要照抄**：使用带 `meta/facts/...` 的单 JSON（FMG 自己也规划为 `future-data-model.md:3-10`）。
6. **已知 TODO/FIXME 与缓存清理风险**：`coastline-generator.ts:53`（`// TODO: does it have to be cleared on dialog close?`，`shapes` WeakMap 以 Feature 为键，键活多久缓存就活多久，触发条件：同一特征反复重建/长会话）；`renderers/overlays/drainage.ts:101`（`// TODO: do we need to clean cached data?`）；`types/names.ts:93`（`// TODO: belongs to a culture rather than to a name base`）；`utils/node-utils.ts:12`（`// TODO: throw an error instead of logging it`）。全仓非测试源码仅 4 处 TODO——说明靠纪律与小模块控制，而非标记清扫。
7. **无 Web Worker 的主线程生成**：`src/app/lifecycle.ts:43` 只注册 PWA service worker；全仓无 `new Worker`。触发条件：10 万 cell 图生成/战斗排练时 UI 冻结（`battles.md:38-40, 96` 的预算数字即为此设）。我们的生成/模拟应放 Worker 或分帧。
8. **格式/命名/文档漂移**：`data/grid-types.ts` 列 10 种旧网格展示类型，而现代 `SAMPLINGS` 只有 5 种（`lattice.ts:5`）；`docs/architecture/data-model.md:1` 自述"poorly defined, inconsistent and not well-documented"；`docs/prd/features-overview.md:13-27` 记录 `subtype`/`group` 漂移与"oceans are second-class"（如 `defineGroups` 曾跳过 ocean，见 `features-generator.ts:422` 现仅对非 ocean 设 group），部分已修（`NON_NAVIGABLE_LAKE_SUBTYPES` 已存在，`features-generator.ts:61`）。
9. **代码生成器里硬编码大量内容**：`cultures-generator.ts:99-1613` 上千行欧洲/东方/高幻想文化清单；`routes-generator.ts:36-180` 的长前缀形容词数组；`data/name-concepts.ts` 550 行；`biomes-generator.ts:23-147` 内置群系。触发条件：本地化/平衡调整成本高。FMG 的解法是把它们放 `data/` 或在 `options.map` 可覆盖，但仍未全数据化。`[推断]` 我方应从一开始做数据表 + 校验。
10. **`ui` 生命周期纪律易破**：`architecture.md:860-887` 强调"Build on open, destroy on close；hiding is not closing"，因旧单体把所有对话框内联进 `index.html` 导致会话内存攀升至 GB；对应 `v1.149.0` 仍留 `index.html` 约 9K 行与 `main.js/style.js/options.js` 最后三块 JS 未迁（该文件 "What is next"）。
11. **性能悬崖**：`graph-density.ts:26-27` 默认 10k 绿色、>50k 红色；`battles.md:179` 提到 40 个营各自寻路一 tick 150 ms 的实测并因此加共享路径；`benchmark.md:50-55` 的阈值显示渲染分项波动可达 ±30%，必须多轮取中位。

### 12.2 不要照抄清单

- 全局 `Math.random` 替换与"靠注释记住重置种子"；改用显式 RNG/种子派生。
- 以行下标定位的 CRLF 存档与 SVG-as-database；改用单一 JSON + 显式 schema 版本迁移（但保留"迁移只在 auto-update、一次性、不改用户数据"的原则，`architecture.md:545-552`）。
- 无依赖图的手工步骤双清单；至少让管线步骤由同一份声明派生，或加自动校验（FMG 的 Checklist 依赖人）。
- 把命名随机流混入主生成流（FMG 用 `seeded`/`drawFor` 隔离，是为了"改名不移动边界/人口"`semantic-names.md:380-382`；这一点值得照抄）。
- 把世界状态放到模块级缓存却不提供 teardown（FMG 把 `Layers.eraseAll()` 作为唯一清理缝，`architecture.md:745-749`；照抄此缝）。
- 将 100% 布局/交互逻辑写进生成模型（FMG 正在把 `model/` 中仍碰 DOM 的遗留导出迁移出去，`architecture.md:896-899`）。

## 13. 关键源码导读路径

1. `src/model/generation-pipeline.ts:38-140` — 46 步完整世界生成顺序 + 36 步 Erase 管线；`GenerationPipeline`/`ErasePipeline`/`GenerationContext`。
2. `src/model/pipeline.ts:13-49` — 通用有序步骤运行器：计时、`performance.measure`、错误包装、`aside`。
3. `src/app/lifecycle.ts:77-147` — `generate()` 入口，种子/随机化/尺寸/管线/注册地图。
4. `src/model/graph/lattice.ts:90-124` — 5 种采样格型上的点阵与抖动；`getSteps`、`placePoints`、`findSlot`、`getEdgePoints`。
5. `src/model/graph/voronoi.ts:22-178` — 手写 Voronoi（半边推导 `cells/vertices`）+ `calculateVoronoi`。
6. `src/model/graph/pack-generator.ts:17-114` — 重打包：去深海、海岸加密、quadtree 缓存；`markChanged`。
7. `src/model/physical/heightmap-generator.ts:87-576` — 地形笔刷 Hill/Pit/Range/Trough/Strait/Mask/Smooth 与 `spreadRidge`、`addProminences`；模板入口 `437-461`。
8. `src/model/physical/precipitation-generator.ts:33-146` — 风带扫掠降水与地形雨；`LATITUDE_MODIFIER`、`getWinds`。
9. `src/model/physical/river-generator.ts:228-477` — 河流生成主流程 `generate/drainWater/flowDown/downcutRivers`；宽度与弯曲 `681-852`。
10. `src/model/physical/biomes-generator.ts:150-288` — 群系矩阵、湿度、`getId` 特例。
11. `src/model/physical/coastline-generator.ts:122-286` — 位置键控粗糙度、递归中点位移、混合曲线路径。
12. `src/model/society/cultures-generator.ts:1615-1947` — 文化抽取/选址/类型/扩张 Dijkstra；`placeCenter`、`defineCultureType`、`expand`。
13. `src/model/political/states-generator.ts:443-541, 663-842` — `generate/expandStates/normalize` 与外交生成 `generateDiplomacy`（关系概率表、附庸、宣战、同盟参战）。
14. `src/model/society/names/names-generator.ts:24-201` + `corpora.ts:43-205` — 人名/地名马尔可夫链与族名；`src/model/society/names/toponyms-generator.ts:289-440` — 语义命名 `burg/state/coinLand`；`meanings.ts` — 纯函数渲染；`docs/domain/semantic-names.md` 全文。
15. `src/model/economy/production-generator.ts` 与 `trade.ts:1-90`、`markets-generator.ts:39-241, 344-355` + `docs/domain/economy.md` — 一日经济闭环、价格公式、市场扩张。
16. `src/model/story/events.ts:12-68, 158-219` 与 `history-generator.ts:19-156` — 事件模型与过去战争抽样；`src/model/political/battle/battle.ts:1-100, 863` 与 `docs/domain/battles.md` — tick/回合、将领-营双层 AI 与排练。
17. `src/renderers/layers.ts:61-169, 264-411` — 图层注册表、批量绘制、隐藏清理；`src/renderers/viewport/viewport-renderer.ts:58-130` — 视口物化。
18. `src/services/io/save.ts:72-221`、`load.ts:270-390`、`auto-update.ts:131-180`、`options-model.ts:45-60` — 存档/迁移/配置。
19. `src/model/map-restoration.ts` + `docs/architecture/generation-pipeline.md:181-268` — 改图后的数据恢复与新增步骤 Checklist。
20. `docs/architecture/architecture.md` + `docs/architecture/configuration.md` + `CONTEXT.md` — 架构约束与"锐边"；`docs/architecture/benchmark.md` — 性能基准方法。

## 14. 局限与未验证项

- **不是实时模拟**：本报告已明确 FMG 没有持续 tick 的世界演化循环（§2）；若自研需要"国家每年扩张/战争/人口增长"的时间演化，FMG 只提供静态生成与事件记录，不提供演化规则，需另行设计（其战斗模拟与一日经济可作为子系统参考）。
- **未逐行读完的子系统**：`battle/`（general.ts 3118 行、battle.ts 1899、battlefield.ts 1824、movement.ts 1525 等）只精读了 `battle.ts` 头部、`battle-rules.ts` 头部与官方 360 行 `docs/domain/battles.md`；`markers-generator.ts`（1685 行）仅读头部；`zones-generator.ts`（858 行）、`military-generator.ts`（1004 行）读头部与常量；`emblems-generator.ts`/`renderers/emblems/*`、`controllers/` 下各行编辑器、`services/assistant/*`、`view-3d`、`draw-satellite-texture`、`journey-story` 未深读；`journeys-generator.ts`、`labels` 避让求解器、`heightmap-contours/hachures` 只读了入口。上述部分的细节结论（如战斗 AI 具体评分公式、纹章结构）未在本报告下断言，仅引用官方文档。
- **未运行仓库任何脚本**（遵守只读纪律），因此基准数字全部来自代码/文档自述（`benchmark.md` 阈值为文档声明；`battles.md:179` 的耗时是文档记录的测量结果），未复测；"100k cells 保持响应"是架构目标（`architecture.md:9`），且密度色标把 >50k 标红（`graph-density.ts:26-27`），实际表现依机器而定。
- **推断项**：§4.2/§5.x 中关于"统一 Dijkstra 范式"的归纳是跨模块对照后的 `[归纳]`；§8.2 关于把生成搬到 Worker 的可行性、§10.3 关于缺少全局撤销的判断为 `[推断]`；§12 中"哪些习惯应改"属工程建议。
- **文档与代码的已知不一致**：`docs/architecture/architecture.md` 多处描述未来目标（单一 `map` 对象、WebGL 渲染器、"模型不碰 DOM"）但现状仍有 `pack/grid/options/styles` 全局、SVG 记录、`model` 内少数 DOM 用法（`architecture.md:891-899`）；`docs/prd/features-overview.md:13-27` 记录过 `subtype/group` 漂移（部分已修）。本报告优先以代码为准并标注。
- **行号可能随 commit 漂移**：本文所引行号基于 commit `65c74ff`（v1.162.0）；符号名附于路径后可帮助定位。
- **局部改写可能的未尽处**：`toponyms-generator.ts` 的 `state/coinLand/river/lake/island`（`393-670`）只读了函数边界与文档描述，未逐行核对每个分支的权重计算；`trade.ts` 的订单簿与 `production-generator.ts` 的 `rankGoals` 只读了文档与关键片段（`production-generator.ts:335-352`）。
