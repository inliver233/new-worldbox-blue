# 25-fantasy-map-generator 深度调研报告：Azgaar's Fantasy Map Generator

> 说明：本报告基于只读源码调研，所有关键结论均给出 `路径:行号` 或符号锚点；`[推断]`/`[归纳]`/`[自述]` 标注非直接证据的推理。源码根目录：`repos/25-fantasy-map-generator/`。行号以当前 commit 为准，可能因版本略偏移。

## 0. 元信息与仓库速览

- 项目：Azgaar's Fantasy Map Generator（FMG），仓库 https://github.com/Azgaar/Fantasy-Map-Generator ，本地 `repos/25-fantasy-map-generator`，commit `65c74ff299b54c144b6aa0b4d66ac37285fd8abc`（2026-12-12，合并 PR #2074，版本 1.162.0，见 `package.json:3`）。
- 许可证：MIT（`LICENSE:1-21`；`package.json:14`）。
- 规模：1984 个文件（不含 `.git`），其中 `.ts` 875、`.svg` 635、`.md` 171、`.json` 53；仓库含 `.git` 约 129MB。`src/` 下 `.ts` 101 个目录，非测试 TS 源码 **217,216 行**，测试 `.ts` 245 个文件、**41,144 行**（`find src -name '*.test.ts' | wc -l` 与 `wc -l` 统计）。核心逻辑在 `src/`；另含 `electron/`（桌面壳）、`docs/`（架构/领域/PRD/更新日志/ wiki 镜像）、`tests/e2e/`（Playwright）。
- 技术栈：TypeScript 5.9 + Vite 8 + Vitest 5 + Playwright + Biome；运行时无 UI 框架（原生 DOM/SVG 字符串拼装），关键库为 `delaunator`（Delaunay/Voronoi）、`d3` v7（几何/配色/四叉树/曲线）、`alea`（可复现伪随机）、`polylabel`（不可达极点）、`lineclip`、`three`（3D 视图与 WebGL 光照/烘焙）、`zod`（配置/样式 schema）、`jszip`、`gifenc`（动画导出）、`dropbox`（云存档）（`package.json:39-77`）。
- 维护状态：活跃。仓库自 2017 年单体 vanilla JS 演进而来，2026 年 1 月起大规模 TS 迁移（`docs/updates/v1.149.0/v1.149.0 - Desktop App and the TypeScript Migration.md:85-100` 统计到 v1.149 已有 255 个 TS 模块约 7.6 万行），当前已形成 1.162.0；提交日期 2026-12-12。
- 一句话定位：浏览器内"程序化宏观世界生成 + 手绘式编辑 + SVG/WebGL 渲染"的奇幻地图工具；一次性管线生成地形、水文、气候、生物群系、文化、宗教、国家、省份、城市、道路、经济、军团与历史事件，并把整个世界状态序列化为 `.map` 单一文本文件。它**不是**实时世界模拟器（没有持续 tick），而是"生成一次 + 事件驱动重算"的宏观世界构建器（见 §2）。

## 1. 项目定位与架构总览

### 1.1 设计目标与四层模型

`README.md:47-55` 与 `CONTEXT.md:6-10`、`docs/architecture/architecture.md:23-43` 声明了 FMG 2.0 的目标架构：**State（世界数据）→ Generators（Model，程序化生成）→ Editors（Controllers，交互编辑）→ Renderers（View，SVG/WebGL）**，并强调：

- 思路上"设置 → 生成器 → 世界数据 → 渲染器；UI → 编辑器 → 世界数据 → 渲染器"（`README.md:51-53`）；
- 生成器不得直接操作 SVG/DOM（`CONTEXT.md:33`、`architecture.md:108`）；
- 整个世界状态必须可序列化为单一 JSON（`CONTEXT.md:37`）——目前部分实现：`.map` 仍是 CRLF 分隔的行记录格式（§9），`docs/architecture/future-data-model.md:3-10` 把单 JSON 列为未来目标；
- 面向大图（10 万 cell）保持浏览器响应（`architecture.md:9`）；
- 布局：不设 `core/`，按角色分顶层目录，`model/` 与 `controllers/` 内再按领域（graph/physical/society/political/economy/story/annotations/styles）分工（`architecture.md:249-271`）。

### 1.2 目录职责表（`CONTEXT.md:14-29`、`architecture.md:231-241`）

| 目录 | 角色 | 内容 |
|---|---|---|
| `src/model/` | Model | 世界数据定义、生成器 `*-generator.ts`、实体模型类（`States`、`Burgs`…）、options、styles、管线声明、`map-restoration`/`map-integrity` |
| `src/controllers/` | Controller | 编辑器、工具、概览面板（按需加载，一个模块导出一个对象） |
| `src/renderers/` | View（地图） | SVG/WebGL 图层绘制、`layers.ts` 注册表、视口与缩放、`overlays/` |
| `src/ui/` | View（控件） | 对话框、表格、tooltip、toast、地图平移缩放/笔刷 |
| `src/app/` | 组合根 | `boot`、生命周期、shell、快捷键、chrome（选项面板等） |
| `src/services/` | 服务 | `io/`（save/load/export/auto-update）、平台、助手（Assistant） |
| `src/data/` | 静态数据 | 高度图模板、文化集/类型、名基（`name-bases/` 81 个文件）、词义概念/模式、商品、纹章目录等 |
| `src/types/` | 类型 | `packed-graph.ts`、`grid-graph.ts`、`names.ts`、`economy.ts` 等 |
| `src/utils/` | 纯工具 | 概率、路径、四叉树、FlatQueue、注册表、日志等 |

依赖方向"只往下"：`app → controllers/services → ui → renderers → model → utils/types/data`（`architecture.md:374-396`）。Controllers/Services 通过 `createRegistry`（`src/utils/registry.ts`，见 `docs/architecture/lazy-loading.md:5-29`）按需动态 `import()`，调用点永远得到 Promise；模型与渲染器为急加载（eager）。

### 1.3 入口与一次典型运行

- 入口 `src/main.ts:9-21`：读取本地选项、确定界面语言并加载 i18n 词条，再动态 `import("./app")` 执行 `boot`。
- 组合根 `src/app/index.ts:2-59` 顺序导入所有急加载模块（globals、options、layers、zoom、controllers/services 注册表、fmg 控制台面等），并 `bindApp(...)` 注册 `generate/regenerateMap/openTab/...` 命令。
- 生成入口 `src/app/lifecycle.ts:77-147` 的 `generate()`：`setSeed` → 处理显式传入的预览图 `graph` → `Options.randomize`、`applyGraphSize` → `await GenerationPipeline.run({ graph })` → `registerMap()`（输出统计并派发 `map:generated` 事件，`src/model/map-history.ts:19-47`）。
- 数据流（`docs/architecture/generation-pipeline.md:3-18`）：生成器几乎全部通过两个共享全局对象通信——`grid`（采样格点上的原始 Voronoi 图，`GridGraph`）与 `pack`（重打包后的图，`PackedGraph`，下游全部索引它）；**执行顺序即依赖图**，顺序声明在 `src/model/generation-pipeline.ts:38-85` 的 `generationPipelineSteps` 数据数组中，由通用 `Pipeline` 运行（`src/model/pipeline.ts:13-49`）。

```
settings/options.generation ──► grid (Voronoi) ──► heightmap ──► features+depression lakes
   ──► temperature/precipitation ──► pack (repack Voronoi) ──► rivers ──► biomes ──► ice/goods
   ──► rankCells ──► cultures+expand ──► nameBases/lore/water names ──► burgs ──► states ──► routes
   ──► development ──► religions ──► burg/route/state specify ──► provinces ──► markets/production/taxes
   ──► military/markers/zones/labels ──► journeys/legends ──► renderers 绘制各图层
```

### 1.4 代码组织范式（TL;DR）

- 模型层以**单例类模块**为主：`export const Grid = new GridModule()`、`export const Rivers = new RiverModule()`、`export const States = new StatesModule()` 等，生成算法是实例方法，不是 ECS；世界数据是**结构数组（SoA）typed arrays**（`pack.cells.h/t/r/f/s/pop/...`，`src/types/packed-graph.ts:23-53`）加实体对象数组（`pack.burgs/states/…`，`packed-graph.ts:62-81`）。
- 生成器之间靠共享全局 `grid`/`pack`/`options`/`styles` 隐式耦合（`CONTEXT.md:92` 明确列为"Sharp Edges"），顺序由管线声明保证。
- 实体编辑是模型类的公有方法（如 `States.merge`、`Burgs.rename`、`Biomes.setCells`），编辑器与助手脚本共用同一实现（`architecture.md:443-446`），依赖校验与错误抛出（如 `states-generator.ts:1267-1331`、`biomes-generator.ts:197-258`）。

### 1.5 全模块覆盖表（每个顶层目录/主要子模块一行）

| 模块 / 目录 | 职责 | 关键文件（行数） | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/main.ts` + `src/app/` | 入口、组合根、生命周期、快捷键、chrome | `main.ts`(21)、`app/index.ts`(59)、`app/lifecycle.ts`(181)、`app/hotkeys.ts`、`app/fmg.ts` | 是（lifecycle/hotkeys/index 全文，chrome 搜读） | 延迟加载词条后 `boot`；`generate()` 驱动 `GenerationPipeline`；`bindApp` 命令表；`window.FMG` 脚本面 | 入口只做装配；**管线与 UI 解耦** |
| `src/model/graph/` | Voronoi 图、重打包、覆盖 | `grid-generator.ts`(293)、`lattice.ts`(208)、`voronoi.ts`(179)、`pack-generator.ts`(117)、`graph-override.ts`(138) | 是（前四全文；override 分段） | 5 格型 + 抖动点阵 → Delaunator/Voronoi；pack 去深海+海岸加密；WeakMap quadtree；图编辑增量 | **两级图 + typed array**；`cells.g` 回查 |
| `src/model/physical/` | 高程/气候/水文/群系/海岸/冰/湖泊/浮雕/坐标 | `heightmap-generator.ts`(579)、`temperature-generator.ts`(65)、`precipitation-generator.ts`(149)、`river-generator.ts`(1082)、`biomes-generator.ts`(291)、`coastline-generator.ts`(289)、`features-generator.ts`(455)、`lakes.ts`(131)、`relief-generator.ts`(431)、`ice-generator.ts`(146)、`coordinates.ts`、`ocean-generator.ts` | 是（前 7 全文；relief/ice/lakes/coordinates 分段） | 模板 DSL 笔刷；纬度温度；风带扫掠降水；排序汇流+下切；群系矩阵；轮廓分形；BFS 特征与距离场 | 模板化高程、Dijkstra-free 水文、分形海岸、距离场 `t` |
| `src/model/graph` + `pipeline.ts` + `generation-pipeline.ts` | 生成顺序与 Erase 管线 | `pipeline.ts`(50)、`generation-pipeline.ts`(141) | 是（全文） | 46 步/36 步声明式数组；每步计时与性能测量；失败带步骤名 | 管线即依赖图；双清单需 Checklist 同步 |
| `src/model/society/` | 人口、文化、宗教、发展、命名 | `population-generator.ts`(125)、`cultures-generator.ts`(2136)、`religions-generator.ts`(1549)、`development-generator.ts`(205)、`names/*`（12 文件约 3,400 行） | 是（population/development 全文；cultures/religions 分段+全文核心；names 的 names/toponyms/corpora/meanings/sites 全文） | 适宜度；文化集抽选+中心放置+类型+扩张；宗教 Folk/Organized/Cult/Heresy 与异端；语义命名两步法+马尔可夫链 | 命名系统；统一扩张框架；dev 场平滑 |
| `src/model/political/` | 国家、省份、城市、外交、军事、区域、纹章、战斗 | `states-generator.ts`(1755)、`provinces-generator.ts`(606)、`burgs-generator.ts`(1168)、`military-generator.ts`(1004)、`zones-generator.ts`(858)、`emblems-generator.ts`(639)、`stability.ts`、`battle/`（约 15 文件 ~12,000 行） | 是（states/provinces/burgs 全文；military/zones 分段；battle 读头部+官方 docs） | 国家扩张/归一/外交概率矩阵/政体；省扩张与殖民地；burg 选址/港口/分组/人口；军团与战斗 tick | 外交与政体数据表、港口规则、确定性战斗 |
| `src/model/economy/` | 商品、市场、生产、交易、路线、税收、繁荣 | `routes-generator.ts`(1145)、`markets-generator.ts`(368)、`production-generator.ts`(1252)、`trade.ts`(1043)、`goods-generator.ts`(387)、`taxes.ts`、`accounts.ts`(467)、`prosperity.ts`、`deals.ts`、`state-orders.ts`、`trade-routes.ts`、`trade-traffic.ts`、`demand.ts`、`output.ts` | 是（markets 全文；routes 大部；production/trade/goods 读核心+官方 economy.md） | 一日冻结闭环；价格纯函数；订单簿；Urquhart 路网 + Dijkstra；腹地扩张 | 确定性经济、市场边际、路线成本模型 |
| `src/model/story/` | 事件、历史、传说、标记、笔记、旅程 | `events.ts`(820)、`history-generator.ts`(159)、`lore.ts`、`markers-generator.ts`(1685)、`notes.ts`、`dates.ts`、`journeys/*` | 是（events/history/lore 全文；markers/journeys 头部） | `pack.events` 唯一写入；二分插入；关系跟随；过去战争抽样；旅程寻路 | 事件数据模型（war/battle/alliance/vassalage/custom + replay） |
| `src/model/annotations/` | 标签、测距、图例 | `labels-generator.ts`(286)、`measurers-generator.ts`、`added-labels.ts`(57)、`legends.ts` | 部分（labels/added-labels 头部） | 标签组/缩放范围/DOM 物化；`labels` 数据在实体上 | 标签组与层依赖 |
| `src/model/styles/` | 样式记录 schema 与存储 | `styles-schema.ts`(1076)、`styles.ts`、`styles-formats.ts`、`default-styles.json` | 部分（schema 头部+架构文档） | zod 一次声明→类型/默认/校验/表单；attrs/options/groups 三类节点 | 单一 schema 源**
| `src/model/options/` | 配置 schema、模型、存储、旧版兼容 | `options-schema.ts`(454)、`options-model.ts`(401)、`options-defaults.ts`、`options-storage.ts`、`options-legacy.ts`、`pins.ts` | 是（schema/model 全文） | map/generation/app 三段；localStorage+IndexedDB；防抖持久化；`randomize` 与 `Pins`；加载校验替换 | 配置生命周期划分与"请求 vs 结果" |
| `src/model/map-*.ts` | 一致性/恢复/历史记录 | `map-restoration.ts`(1137)、`map-integrity.ts`(237)、`map-history.ts`（~50） | 部分（integrity/history 读头部与规则） | 重建后按位置找回实体；不变量清单；会话地图记录 | 改图不丢数据的快照/恢复模式 |
| `src/model/icons.ts`、`map-entities.ts`、`tags.ts`、`units.ts` | 图标集、实体检索、标签、单位换算 | — | 否（被引用为主） | 图标按集加载；`MapEntities` 统一 keys | 实体统一寻址 |
| `src/controllers/` | 编辑器/工具/概览/助手 | 11 个领域子目录；`paint-editor.ts`、`heightmap-editor.ts`、`assistant/*`、`battle/battle-screen.ts`、`view-3d.ts` | 否（读 paint/heightmap 关键段、battle 屏幕文档、assistant 架构） | 打开时构建 DOM、关闭销毁；改模型再 `Layers.draw`；局部 undo（100 笔） | 编辑器薄层、临时 UI 生命周期 |
| `src/renderers/` | SVG/WebGL 地图层 | `layers.ts`(411)、`viewport/viewport-renderer.ts`、`draw-*.ts`、`emblems/*`、`battle/*`、`heightmap/*`、`labels/*`、`overlays/*`、`erosion-bake.ts`(1071)、`ocean-cache.ts`(225) | 部分（layers/performance/viewport 全文；draw-states/labels 等读头部） | 38 层有序注册；批量字符串注入；12 层视口物化；隐藏即丢弃；栅格化重层；WebGL 光照/天气 | 图层注册表 + 视口裁剪 |
| `src/ui/` | 对话框、表格、toast、地图交互 | `ui/dialog/*`、`ui/map/zoom.ts`、`map-brush.ts`、`viewbox-events.ts` 等 | 部分（zoom 全文） | d3 zoom 单 transform；rAF 合帧；事件委托 | 每帧只 `transform`，手势结束再重绘 |
| `src/services/` | IO、平台、助手服务、字体、版本 | `io/save.ts`(252)、`io/load.ts`(473)、`io/auto-update.ts`(2705)、`io/export.ts`(1009)、`io/export-json.ts`(258)、`io/styles-legacy.ts`(1046)、`io/map-repair.ts`(318)、`io/cloud.ts`、`assistant/*`、`versioning.ts`、`fonts.ts`(415)、`platform.ts` | 是（save/load 全文；auto-update/export 头部与结构；versioning 头部） | 行式 `.map`；一次性版本迁移；JSON/SVG/PNG/GeoJSON 导出；Dropbox；PWA | 迁移隔离；多格式导出 |
| `src/data/` | 静态数据 | `heightmap-templates.ts`、`culture-sets.ts`、`culture-types.ts`、`goods.ts`、`name-bases/`(81 文件)、`name-concepts.ts`(550)、`name-patterns.ts`(73)、`battle-options.ts`、`markers.ts`、`diplomacy.ts`、`expenses.ts`、`ocean-patterns.ts`、`style-choices.ts`、`grid-types.ts`、`graph-density.ts` 等 | 部分（读模板/名基/culture/diplomacy/grid-density 等；其余按引用） | "数据而非行为"：查表、权重、模板、词库 | 全数据化与可编辑定义集 |
| `src/types/` | 共享类型 | `packed-graph.ts`(82)、`grid-graph.ts`、`names.ts`、`economy.ts`、`military.ts`、`journey.ts`、`emblems.ts`、`styles.ts`、`icons.ts` | 部分（packed-graph 全文） | 接口与枚举 | SoA 类型契约 |
| `src/utils/` | 纯工具 | `flat-queue.ts`、`probability-utils.ts`、`path-utils.ts`、`number-utils.ts`、`height-utils.ts`、`registry.ts`、`logger.ts`、`notices.ts`、`validation-utils.ts`、`quadtree.ts`、`simplify.ts` | 部分（flat-queue/height-utils/probability 头部/path-utils 片段） | FlatQueue、Alea 封装、Dijkstra、isoline、注册表、日志 | 可独立复用的基础件 |
| `src/locales/` | 多语言界面词条 | — | 否 | `t()` 运行时加载语言包 | i18n 按需加载 |
| `electron/`、`scripts/`、`tests/` | 桌面壳、构建/基准/助手上下文/调参脚本、E2E | `scripts/benchmark.mjs`、`battle-diagrams.mjs`、`economy-tuner/`、`tests/e2e/*` | 否（读 benchmark 文档） | Electron 打包；基准脚本；Playwright | 基准测六项总量 |
| `docs/` | 架构/领域/PRD/更新/wiki | `architecture.md`、`generation-pipeline.md`、`semantic-names.md`、`economy.md`、`battles.md`、`configuration.md`、`data-model.md` 等 | 是（多篇全文/大部） | 设计文档与代码并行维护 | 文档作为"活契约" |

## 2. 核心模拟循环与时间调度

### 2.1 没有实时主循环：一次性生成管线

FMG **不存在**每帧/每 tick 推进的世界模拟。世界在 `generate()` 中沿 46 个步骤线性跑完即定型（`src/model/generation-pipeline.ts:38-85`），之后只有用户触发的局部重算（`regenerate()` 系列方法）与渲染。对自研 WorldBox-like 而言，这决定了它的可借鉴点是"**分阶段宏观生成 + 纯函数/确定性**"，而不是"持续演化循环"。

`Pipeline` 运行器（`src/model/pipeline.ts:22-48`）的关键约定：

- 注册顺序即执行顺序，不做依赖图（`docs/architecture/generation-pipeline.md:51-53` 说明早期 `dependsOn` 退化为直线后被删）；
- 步骤可 async，返回 Promise 则 `await aside(result)`（`pipeline.ts:33-34`）；
- 每步用 `log.time` + `performance.measure(step.id)` 计时（`pipeline.ts:39-41`），DevTools Performance 可见；失败时抛 `"${name} failed at step \"${id}\""` 并带 `cause`（`pipeline.ts:35-38`）；
- 步骤间消息通过 `report()` 暂存，管线结束、地图画完后统一弹窗（`pipeline.ts:26`；`docs/architecture/generation-pipeline.md:47-49`）。

`GenerationPipeline` 阶段（`generation-pipeline.ts:38-85`，共 46 步）：`grid` → `heightmap` → `markupGrid` → `depressionLakes` → `nearSeaLakes` → `mapSize` → `temperatures` → `precipitation` → `clearPack` → `clearGraphOverride` → `regraph` → `markupPack` → `defaultRuler` → `rivers` → `biomes` → `featureGroups` → `ice` → `goods` → `rankCells` → `cultures` → `culturesExpand` → `nameBases` → `cultureNames` → `lore` → `riversSpecify` → `featureNames` → `burgs` → `states` → `routes` → `development` → `religions` → `burgsSpecify` → `routeNames` → `stateStatistics` → `stateForms` → `provinces` → `provincePoles` → `markets` → `production` → `taxes` → `military` → `markers` → `zones` → `addedLabels` → `journeys` → `legends`。

另有一条 `ErasePipeline`（`generation-pipeline.ts:97-140`，从上指针到 `zones` 的 36 步）：用户在高程图编辑器以 **Erase** 模式退出时，保留手动改过的 `grid.cells.h`，从 `markupGrid` 起重跑下游全部生成（`docs/architecture/generation-pipeline.md:161-179`）。差异点：跳过 `grid/heightmap/mapSize/defaultRuler/lore/addedLabels/journeys/legends`；`addLakesInDeepDepressions`/`openNearSeaLakes` 受 `erosion` 开关控制；`Rivers.generate(erosion)`；`Biomes.define()` 复用既有生物群系目录而不是重建。

### 2.2 分频/阶段式更新：以"离散事件 + 局部 regenerate"代替 tick

- **高程图编辑的三种重建模式**（`src/controllers/physical/heightmap-editor.ts:452-454` 弹窗 Keep/Erase/Risk）：Keep 只把新高度写回已有 `pack` cell 的 `g` 引用，不改海岸线；Erase 跑完整 `ErasePipeline`；Risk 先 `MapRestoration.snapshot()` 重建图再 `restore()` 原有实体，失败则 `transaction()` 回滚整个世界（`docs/architecture/generation-pipeline.md:181-208`）。Resample/Submap 同理。
- **部分再生成**：每个模型类自带 `regenerate()`（`States.regenerate` 在 `states-generator.ts:233-255`、`Cultures.regenerate` `cultures-generator.ts:2099-2120`、`Rivers.regenerate` `river-generator.ts:70-75`、`Religion.regenerate` `religions-generator.ts:625-632`、`Burgs.regenerate` `burgs-generator.ts:836-932`、`Markets.regenerate` `markets-generator.ts:26-29` 等），并保留 `lock` 的实体（用户"锁定"保护）。
- **经济**：不是模拟而是"**一个冻结的典型日**"（`docs/domain/economy.md:3, 31-45`），`Production.produce()` 按轮迭代所有 burg 的工人，直到某轮无人开工；除非用户打开"重算经济"对话框，否则不随时间变化；运行**不使用随机数**（`economy.md:3`）。
- **历史**：不是模拟推进，而是生成时"抽样"过去战争（每国 0.6 场、上限 20 场，`src/model/story/history-generator.ts:19-26`；`history-generator.ts:52-89`），以及在外交生成时直接掷出当前进行中的战争（`states-generator.ts:740-836`）。`Events` 中带日期的战争/战斗/联盟/附庸/自定义事件只是**记录**（`src/model/story/events.ts:12-68`），没有"时间推进器"。
- **唯一真正的 tick 循环是战斗模拟器**：`TICK_SECONDS = 8`（`src/model/political/battle/battle-scale.ts:3`），`ROUND_TICKS = 6`（`src/model/political/battle/movement.ts:39`），每 6 tick = 48 秒为一个"回合"（`battle.ts:863`：`if (battle.tick % ROUND_TICKS === 0) this.startRound(battle)`）。详见 §5.7。
- **渲染循环**：`requestAnimationFrame` 仅用于视野缩放/平移、贸易动画、3D 视图、战斗画面与标签避让（`src/renderers/trade-animation.ts`、`src/renderers/view-3d-renderer.ts`、`src/ui/map/zoom.ts` 等）。

### 2.3 确定性、随机数与暂停/倍速

- 没有统一 RNG 服务，而是**直接替换全局 `Math.random`**：`Math.random = Alea(seed)` 出现在 `grid-generator.ts:32`、`heightmap-generator.ts:438`、`precipitation-generator.ts:34`、`river-generator.ts:229`、`features-generator.ts:107, 440`、`markets-generator.ts:40`、`provinces-generator.ts:94`、`routes-generator.ts:239` 等处；同一 seed 重现同一世界。
- 为避免命名/历史/事件的随机流互相扰动，演进出多种"隔离掷骰"手法：`seeded(key, fn)`（`src/utils/probability-utils.ts` 的播种包装）、`History.roll(salt, run)` 保存恢复 `Math.random`（`history-generator.ts:148-156`）、`Toponyms.drawFor(type,id,draw,roll)` 用 `[seed,type,id,roll]` 独立序列（`toponyms-generator.ts:237-239`）。`docs/domain/semantic-names.md:379-382` 把"同一 seed 同名、命名不扰动他人"列为硬规则。
- `Math.random` 全局替换是明显坏味道：任何漏写 seed 的代码会污染当前流（注释里多处显式重设 `Math.random = Alea(...)` 以"复位 PRNG"，例如 `grid-generator.ts:32`、`features-generator.ts:107`）。
- 暂停/加速只存在于战斗回放（`battle-speeds`、`×1` 时一个 tick 播 160 ms，`docs/domain/battles.md:266`）与贸易动画；宏观世界没有速度概念。

## 3. 世界生成与环境模拟

### 3.1 Voronoi 网格（`grid`）

- **生成**（`src/model/graph/grid-generator.ts:31-48`）：`spacing = rn(sqrt(width*height/cellsDesired), 2)`（`grid-generator.ts:171-173`，使每格面积 = spacing²）；`Lattice.placePoints`（`src/model/graph/lattice.ts:90-124`）按采样格型铺设点阵，每个点最多抖动 `jitter × neighborDistance/2`（默认 jitter 0.9，`lattice.ts:7-8`；square 用两次均匀抖动，其余格型用圆盘内随机）；边界伪点（square+jitter0.9 走 `getEdgePoints` 每 2 spacing 一个，`lattice.ts:184-204`；其余走 `getLatticeRing` 两圈外环，`lattice.ts:167-181`）；随后 `calculateVoronoi(points, boundary)`（`src/model/graph/voronoi.ts:166-178`）调 `Delaunator.from(allPoints)` 建 Delaunay，再用手写 `Voronoi` 类（`voronoi.ts:22-159`）由半边（half-edge）推出：`cells.v[p]` 单元顶点序、`cells.c[p]` 相邻单元、`cells.b[p]` 是否触边；`vertices.p/v/c` 顶点坐标、相邻顶点、相邻三单元。
- **五种格型**：`SAMPLINGS = ["square","hexPointy","hexFlat","diamond","triangle"]`（`lattice.ts:5`），`getSteps` 给出各自 dx/dy/rowOffset/neighborDistance（`lattice.ts:62-87`）。`src/data/grid-types.ts` 还保存旧版 10 种"网格展示类型"标签，属于 UI 历史数据。
- **数据规模**：点数档位 1,000–100,000（`src/data/graph-density.ts:4-17`，默认 density=4 → 10,000 点，`graph-density.ts:20-21`）；架构目标支持 10 万 cell（`architecture.md:9`）。点数是"期望值"，实际格数略有出入（`grid-generator.ts:67`）。
- **空间查询**：`Grid.findCell` 从格点槽 `Lattice.findSlot` 出发，反复检查邻居看是否有更近者直到不再改进；触边单元用 `getRings` 向外扩 3 圈（`grid-generator.ts:73-92`，`EDGE_RINGS = 3` 在 `grid-generator.ts:19`）；`findAll(x,y,radius)` 按邻居距离换算环数 BFS（`grid-generator.ts:95-128`），访问标记用自增 `visit` 戳的 `Uint32Array` 避免分配与清零；`getRaster` 把格点采样成均匀像素格网并缓存在 `WeakMap<GridGraph, GridRaster>`（`grid-generator.ts:131-151`）。
- **重建**：存档只保存 `points` 与 `boundary`，加载时由点重建 Voronoi（`grid-generator.ts:50-60`）；用户手工拖动的顶点作为 override 另存（`src/model/graph/graph-override.ts:22-50`）。

### 3.2 重打包（`pack`）：只在"有用的地方"加密

`Pack.generate()`（`src/model/graph/pack-generator.ts:17-65`）在 `grid` 基础上做第二次 Voronoi：

- 丢弃深海点（`height < SEA_LEVEL && type !== -1 && type !== -2`），湖泊只保留 1/4 且保留近岸（`type === -2` 时 `i % 4 === 0` 跳过，`feature.type === "lake"` 也跳过）；
- 海岸单元（`t === 1` 或 `-1`）若相邻同型海岸格距离超过 `splitDistance`，在其连线上插一个中点，`splitDistance = neighborDistance × (1 + (0.9 - jitter))`（`pack-generator.ts:21-23, 41-53`）——抖动越小、格点越规则，触发加密的格对越多；
- 重新 `calculateVoronoi` 得到 `pack.cells/pack.vertices`，`pack.cells.g` 记录每个 pack cell 的父 grid cell（`pack-generator.ts:60`），`cells.area` 用 d3 `polygonArea`（上限 UINT16 截断，`pack-generator.ts:62-64`）；
- `Pack.findCell/findAll` 用**每个图缓存一棵 d3 quadtree**（`WeakMap<object, Quadtree>`，键为 `graph.cells.p` 数组引用，`pack-generator.ts:78-108`）；
- `Pack.revision` + `markChanged()` 为派生汇总（经济、稳定度等）提供失效信号（`pack-generator.ts:13, 69-71`）。

### 3.3 高程图：模板 DSL + 邻域扩散

高度 `grid.cells.h` 为 `Uint8Array`，值域 0–100，`SEA_LEVEL = 20`（`src/utils/height-utils.ts` 被多处引用）。高程图不是 Simplex/Perlin 噪声，而是**由模板脚本驱动的一串"地形笔刷"**（`src/model/physical/heightmap-generator.ts`）：

- 模板 `src/data/heightmap-templates.ts`：每个模板是一段多行字符串，每行 `Tool count height rangeX rangeY`，如 `Hill 1 90-100 65-75 47-53`、`Range 1.5 30-55 45-55 40-60`、`Mask 3`（文件头注释 `heightmap-templates.ts:3-6`；`fromTemplate` 拆分执行 `heightmap-generator.ts:447-461`）。工具集：`Hill/Pit/Range/Trough/Strait/Mask/Invert/Add/Multiply/Smooth`（`heightmap-generator.ts:11, 388-429`）。
- **Hill**（`heightmap-generator.ts:87-122`）：随机选起点（若叠加后高度>90 重试 ≤50 次），在图上 BFS 扩散，`change[c] = change[q] ** blobPower × (0.9..1.1)`，>1 继续入队；`blobPower` 按期望格数查表从 0.93（1000 格）到 0.9973（10 万格）（`heightmap-generator.ts:27-44`）。
- **Pit** 反向扩散（`124-160`）；**Range/Trough**（`162-262`）：起点到终点用贪心最短路 `getRidge`（每步选距终点更近的邻居，随机 15%/20% 概率把距离折半制造弯曲，`509-532`），再由 `spreadRidge` 沿 BFS 环衰减 `h = h ** linePower - 1`、每环加 `±h×(0.85..1.15)`（`535-559`）；`addProminences` 每 6 个山脊格向下坡发送一条支脉（`562-576`），山脊高度沿下坡每步取 `(2*cur+next)/3`；`linePower` 查表 0.75–0.93（`46-64`）。
- **Strait**（`264-320`）：垂直/水平贯穿海峡，逐层把邻居格高度幂乘 `exp = 0.9 - (0.1/width)*remaining`；**Mask**（`351-365`）：乘 `(1-nx²)(1-ny²)` 做椭圆衰减；**Smooth**（`338-349`）：自身与邻居均值按系数混合。
- 也支持**预制 PNG 高程图**：以 `cellsX × cellsY` 画到 canvas 读灰度，`lightness<0.2 ? l : 0.2+(l-0.2)^0.8` 映射到 0–100（`heightmap-generator.ts:463-502`）。
- 模板还可在"模板编辑器"里被编辑并回写（`docs/updates/v1.83.0`），用户也能在高度图编辑器里手绘/改图（§10）。

### 3.4 水文基础：特征标记、深海与湖泊

`Features.markupGrid()`（`src/model/physical/features-generator.ts:73-157`）：

- 先用栈式 flood fill 连通分量标记 `grid.cells.f`（特征 id），同时把陆-水边界格写入距离场 `cells.t`（陆岸 = 1，水岸 = -1），再用 `markup()` 多源 BFS 从 `-2` 起每步 -1 到 -10 标深海（`features-generator.ts:73-101, 147-153`）；陆地侧相同 BFS 用 `+1` 标"离海岸步数"（在 `pack` 端同样做，`features-generator.ts:305-322`）。这套距离场（1,2,… 陆；-1,-2,… 水）是全项目最常用的地形判据之一（山地/海岸成本、命名 tag、物流成本等）。
- **深洼成湖** `Grid.addDeepDepressionLakes`（`grid-generator.ts:175-245`）：对每个非边界、不低于海平面、且不高于任一邻居的局部高点，做一次阈值 `h[i] + lakeElevationLimit` 的洪泛，看能否流到水（或已能排水的低地）；不能则为湖泊：把湖格 `h=19, t=-1`，周边陆格 `t=1` 成新海岸，并追加 lake 特征。`drainsAt` 缓存"该格最低可排水阈值"以避免重复搜索。
- **近海湖泊溃决** `Grid.openNearSeaLakes`（`grid-generator.ts:247-290`）：找与海只隔一层海岸、且该海岸高度 ≤ `LIMIT = 22` 的湖，把隔墙格打成 19 并入海，原湖特征改类型 `"ocean"`。模拟安西努斯湖式湖海贯通。

### 3.5 气候：纬度温度与"风带扫掠"降水

- **温度** `Temperature.compute`（`src/model/physical/temperature-generator.ts:12-61`）：按行取 cell 中心 y 换算纬度 `lat = latN - (y/height)*latT`；赤道/南北极温度来自 `options.map.climate.temperature`；热带区间 `[16, -20]`、热带梯度 0.15、南北半球线性梯度到极点（`temperature-generator.ts:21-39`）；海拔递减按 `((h-18)^exponent / 1000) × 6.5` ℃（每千米 6.5℃，`42-45`），`units.height.exponent` 可配置；结果 `Int8Array`，按 `minmax(-128,127)` 截断。
- **降水** `Precipitation.compute`（`src/model/physical/precipitation-generator.ts:33-120`）：`modifier = (cellsDesired/10000)^0.25 × precip/100`（`42-43`）；`LATITUDE_MODIFIER` 按 5° 纬度带给权重（0–5° ×4，20–30° ×1，85–90° ×0.5，`precipitation-generator.ts:13-22`）；`getWinds`（`126-146`）按 6 个 30° 风带角 `options.map.climate.winds[tier]` 与纬度决定哪些行/列起"西风/东风/南风/北风"，并给出 `latMod` 与 `tier`。`passWind` 沿风向逐格：水面蒸发/增湿 `+5*modifier*stepLength`、入岸降水 `humidity/rand(10,20)`；陆地正常损耗 `max(humidity/(10*modifier),1)*stepLength`，地形雨 `diff × (h[next]/70)²`（`46-51`）；不可越过高度 `MAX_PASSABLE_ELEVATION = 85` 时全部倾倒剩余水汽（雨影效应）；`temp < -5` 的永冻格跳过（`74`）；风最后离开地图时不向前方降水（`75`）。字节累加用 `Math.min(..., 255)` 防回绕（`38`）。种子独立重设 `Math.random = Alea(options.map.seed)`（`34`）。

### 3.6 河流：按高度排序的坡降汇流 + 流量阈值成河 + 下切侵蚀

`src/model/physical/river-generator.ts`（1082 行）是物理层最核心的文件之一：

- **数据模型** `River`（`river-generator.ts:22-43`）：`i, source, mouth, parent（汇入干流）, basin, length, discharge, width, widthFactor, sourceWidth, cells[], points?, name, meaning?, type, group, label?, note?, tags?, lock`。
- **常量**：成河最小流量 `MIN_FLUX_TO_FORM_RIVER = 30`（`18`）；可通航流量 `MIN_NAVIGABLE_FLUX = 100`（`19`）；`FLUX_FACTOR = 500`、`LENGTH_FACTOR = 200`、长度递增数列为斐波那契比 `[1,1,2,3,5,8,13,21,34]/200`（`52-56`）。
- **汇流算法** `generate()`（`228-477`）：
  1. `alterHeights()` 复制高度并 `resolveDepressions()`（`543-640`）处理洼地，用湖泊水位抬升/连通确保水能下泄；
  2. `drainWater()`（`240-329`）：把所有陆地格按高度**从高到低**排序（`244`）；每格注入降水流量 `cells.fl[i] += prec[g[i]] / (points/10000)^0.25`（`241, 248`）；湖泊按 `flux > evaporation` 找出口并给下游加流量（`250-283`）；每格选最低邻居 `min`；若 `h[i] <= h[min]` 为洼地跳过；当 `fl[i] < 30` 只把流量传给下游邻居不成河（`314-318`）；否则新建/沿用河号 `flowDown(min, fl[i], r[i])`（`327`）。
  3. `flowDown`（约 `330-430`）：沿最陡下降下泄；遇到已有河流时比较上游长度决定"谁并谁"（小支流并入大河），记录 `confluence` 流量 `cells.conf` 与父子河 `riverParents`；到达边界或海结束。
  4. `defineRivers()` 汇总每条河的 source/mouth/discharge/width/cells，并 `Toponyms.river(river)` 直接生成名字（`211` 对应手动加河，自动生成时在 `defineRivers` 内）。
  5. 若 `allowErosion`：把处理后的高度写回 `cells.h`，并 `downcutRivers()`——按流量下切河床（`cells.h[i] -= min(floor(fl/ higherFlux), MAX_DOWNCUT)`，见 `river-generator.ts` 约 `424-436` 及 `470-473`）。
- **河宽/长度**：`getWidth(offset) = (offset/1.5)^1.8` km（`850-852`，注释列出 Amazon 6 km、Nile 0.45 km 等实测作为依据）；`getSourceWidth(flux)`（`746`）、`getOffset`（`707-726`）结合 `LENGTH_PROGRESSION` 计算沿程宽度；`getApproximateLength` 为折线长度（`843-846`）。
- **弯曲与几何**：`addMeandering`/`getRiverPoints`/`getRiverPath` 用 d3 `line().curve(curveBasis)` 生成 `points`（`57, 681-783`），`getCrossing` 输出河流穿越某 cell 的流向与半宽供道路/战斗使用（`728-745`）。
- **干预**：`add(x,y)` 手动加河（`78-93`），`setLocked`、`create(cellIds)`、`setParent`、`setWidth`、`remove` 等（`855-1006`）；锁定河在重生成时保留上游/下游并 `mergeLocked`（`479-530`）；`isNavigable`（`1026`）按 `MIN_NAVIGABLE_FLUX`。
- **复杂度**：排序 O(N log N) + 每格常数次邻接遍历；`flowDown` 不含回溯搜索；在 10 万格规模可行。缺点：无真正的侵蚀-抬升迭代（仅一次河床下切），地形侵蚀细节放到 3D 渲染的 GPU 烘焙（§8）。

### 3.7 生物群系：查表矩阵 + 湿度/温度带

`src/model/physical/biomes-generator.ts`：

- 13 个内置群系（id 0–12：Marine、Hot desert、Cold desert、Savanna、Grassland、Tropical seasonal forest、Temperate deciduous forest、Tropical rainforest、Temperate rainforest、Taiga、Tundra、Glacier、Wetland），每个含 `habitability`（0–100）、`development`（对科技发展的加减，如 Glacier -8）、`iconsDensity`、`icons` 图标权重池、`cost`（扩张穿越成本，如 Glacier 5000）（`biomes-generator.ts:23-147`）。用户可自定义群系（上限 255，`219-237`）。
- **湿度**：`calculateMoisture = rn(4 + mean(邻居陆地格降水 ∪ 自身降水))`，若所在格有河再加 `max(flux/10, 2)`（`177-186`）。
- **分类**：`biomesMatrix[5][26]`，行=湿度带 `min((moisture/5)|0, 4)`，列=温度带 `clamp(20 - temp, 0, 25)`（`150-156, 278-280`）；先判特例：水 → 0，`temp < -5` → Glacier(11)，`temp >= 25 && !hasRiver && moisture < 8` → Hot desert(1)，湿地条件 `temp>-2 && ((moisture>40 && h<25) || (moisture>24 && 24<h<60))` → Wetland(12)（`272-288`）。坐标换算用 `gridReference[cellId]`（`pack.cells.g`）回查 `grid.cells.temp/prec`（`173-174`）。

### 3.8 特征分组、冰、资源、地形图标

- `Features.defineGroups`（`features-generator.ts:384-424`）：岛屿按格数分类 `continent（> 总格/10）`、`island（> 总格/1000）`、`isle`，上一格是湖则 `lake_island`；湖泊按温度（<-3 冻结）、高度>60 且 cells<10 且 `firstCell%10===0` 熔岩、无进/出口且蒸发远大于流量（dry）、小且 `%10` 汇（sinkhole）、有进无出且蒸发>流量（salt）否则 freshwater（`397-409`）；海洋按格数 `ocean/sea/gulf`（`426-431`）。
- **冰** `Ice.generate()`（`src/model/physical/ice-generator.ts`）按温度生成海冰/冰川点；**商品矿床** `Goods.generate` 在 `goods-generator.ts` 依 `distribution/clustering` 把矿藏放到 cell 上（`pack.cells.good`），其价值参与人口适宜度（`population-generator.ts:35-38`）；**地形图标** `src/model/physical/relief-generator.ts:1-431` 按规则（高度/温度/密度/大小区间+图标池）以四叉树做最小间距约束地放置山脉/丘陵/树木/仙人掌等（规则默认见 `relief-generator.ts:72-120`），池同时来自群系 `icons` 与规则。
- **海岸线分形**（渲染期计算，非体素）：`Coastline`（`src/model/physical/coastline-generator.ts`）把每个特征轮廓（顶点→`simplify(0.3)`→`clipPoly`，`85-94`）按种子做**中点位移分形**：`maxDepth=4, baseAmplitude=1.5, amplitudeDecay=0.9, minEdge=1, smoothThreshold=0.25, roughnessContrast=1.5, roughnessScale=60, lakeSmoothThreshMult=2.0`（`30-41`）；粗糙度场为两层 value noise（位置量化 1/64，murmur3 风格哈希，`122-140, 195-217`），递归细分位移 `disp = (segmentNoise-0.5) × sqrt(len) × amp × roughness`（`162-186`）。这样改一个顶点只影响局部海岸。

## 4. 实体、AI 与任务系统

> 说明：FMG 不是 agent 模拟。没有 NPC、需求/行为树/GOAP。这里的"实体"是宏观实体（burg/state/culture/religion/regiment/route…）与唯一的"单位级 AI"——战斗模拟中的将军与营。以下按可迁移性提取。

### 4.1 实体表示

- 实体是**带整型 id 的普通对象数组**（索引即 id，0 号保留给"中性/无"）：`pack.burgs`（`Burg` 字段见 `src/model/political/burgs-generator.ts:36-69`：`cell,x,y,i,state,culture,name,meaning,feature,capital,lock,port,removed,population,type,coa,citadel/plaza/walls/shanty/temple,group,link,MFCG,production,product,treasury,adjustments,pollTaxPaid,label,note,tags`）、`pack.states`（`State`，`states-generator.ts:39-71`，含 `diplomacy:string[]` 关系矩阵行、`economy:StateFinance`、`military?: Regiment[]`）、`pack.cultures`（`cultures-generator.ts:23-49`）、`Religion`（`religions-generator.ts:16`）、`Province`（`provinces-generator.ts:22`）、`Route`（`routes-generator.ts:185`）、`Regiment`（`military-generator.ts:13-38`）、`Zone`（`zones-generator.ts:17-27`）、`Marker`、`MapEvent`（`events.ts:14-68`）。
- 每个实体通过 cell 级 typed array 反查所属（`pack.cells.burg/state/culture/religion/province/market`，`packed-graph.ts:43-49`），避免对象图；用户可拖动实体时改 `cell/x/y` 并维护一致。
- 模型类**拥有该实体的所有编辑方法**并做验证与级联（如 `States.merge` `states-generator.ts:1361-1413`、`Burgs.move` `burgs-generator.ts:1079-1107`、`Cultures.remove` 会把土地/城市/国家/宗教归于野地 `cultures-generator.ts:2005-2023`）。

### 4.2 扩张/选址的"AI"：统一 Dijkstra 优先级波前

FMG 用同一套路实现文化、国家、省份、宗教、市场、贸易路线等多类"区域生长"：**FlatQueue 最小堆 + 每格边际成本 + 总预算上限**。`FlatQueue` 是 mourner/flatqueue 的移植（`src/utils/flat-queue.ts:1-69`，二叉最小堆，ids/values 双数组）。这是最值得直接迁移的宏观扩散范式。

| 系统 | 起点 | 邻接代价（每跨一格） | 预算上限 | 锚点 |
|---|---|---|---|---|
| 文化 `Cultures.expand` | 各文化 center | `(biomeCost + biomeChange(20) + heightCost + riverCost + typeCost) / expansionism`；同文化群系 10、跨海 `area*6`（Naval `area*2`、Nomadic `area*50`）、Highland 低地 3000、山地 200；只给有人口格 `pop>0` 赋归属 | `cells*0.6*growthRate` | `cultures-generator.ts:1870-1947`；`getRiverCost/getTypeCost` 在 `2124-2136` |
| 国家 `States.expandStates` | 首都 cell | `10 + max(cultureCost + populationCost + biomeCost + heightCost + riverCost + typeCost, 0)/expansionism`；同文化 -9、异文化 +100；无人口格 5000 | `cells/2 × sqrt(10000/points) × growthRate` | `states-generator.ts:456-522`, `424-441` |
| 省份 `Provinces.generate` | 省内 burg（首都优先） | 只走同国陆地，`elevation`：h≥70→100、≥50→30、≥20→10；不跨深海 | `gauss(20,5,5,100)*max(ratio,1)^0.5*density` | `provinces-generator.ts:186-215` |
| 宗教 `expandReligions` | 非 Folk 宗教 center | `10 + (cultureCost(0/10) + stateCost(0/10) + passageCost)/max(expansionism,0.1)`；`passageCost` 按群系 cost，有路则 roads→1、其它路→cost/3、水路 50/500 | `cells/20 × density × growthRate` | `religions-generator.ts:1077-1125, 1215-1222` |
| 异端 `expandHeresies` | 异端 center | 基础宗教格 0、其它格 2000，加 passageCost | 同上 | `religions-generator.ts:1127-1165` |
| 市场腹地 `expandMarkets` | 市场中心 burg | 基础 10；水 +50（非本港 +50）；跨岛 +100；异国陆 +200；敌国边境一次性 +1000；同国格平手优先 | 无（全图铺满） | `markets-generator.ts:181-241` |

这些"区域扩张"附带两个共性后处理：**形态归一化**（国家 `normalize()` 把被异国 2 邻包夹、自身邻居 ≤2 的飞地改归，`states-generator.ts:524-541`；省份同理 `provinces-generator.ts:217-236`）与**锁定保护**（`lock` 实体/单元格不被覆盖）。

### 4.3 选址/放置类"AI"：评分排序 + 四叉树最小间距

- **文化中心**：`placeCenter`（`cultures-generator.ts:1704-1721`）按文化自带的 `sort(cell)` 评分函数对有人口格排序（如欧洲集 `n(i)/td(i,10)/bd(i,[6,8])`，`cultures-generator.ts:99-116`，`n` 为归一化适宜度、`td` 为温度差罚、`bd` 为群系适配罚、`sf` 为海岸罚），取前一半中按偏置抽样 `biased(0, max, 5)`，用 d3 quadtree 保证最小间距（初始 `(w+h)/2/count`，每次失败 ×0.9，最多 100 次）。
- **文化类型**由中心环境决定：低地沙漠/草原/草原 → Nomadic、`h>50` → Highland、湖畔 → Lake、良港/小岛 → Naval、大河流量>100 → River、特定群系 → Hunting，否则 Generic（`cultures-generator.ts:1724-1738`）；`expansionism` 基值按类型（Naval/Nomadic 1.5、Highland 1.2、River 0.9、Lake 0.8、Hunting 0.7）再乘 `random*sizeVariety/2+1`（`1740-1749`）。
- **首都**：`Burgs.generateCapitals`（`burgs-generator.ts:106-143`）对 `cells.s` 乘 `(0.5..1.0)` 随机后排序，四叉树保持 `(w+h)/2/capitalsNumber` 间距，不够则间距 /1.2 重试；**城镇** `generateTowns`（`145-182`）间距 `(w+h)/150/(n^0.7/66)` 乘高斯随机，放不下则 `spacing *= 0.5` 迭代；自动 burg 上限时 `n = populated/5/(points/10000)^0.8`（`202-208`）。
- **国家首都** `recreate`（`states-generator.ts:257-364`）按 `population × rand` 排序，在 quadtree 间距内挑 `states.limit` 个首都，间距不足时 /1.2 递减。
- **宗教中心** `placeReligions`（`religions-generator.ts:716-741`）在 burg（按人口降序）中按 `(w+h)/2/desired` 间距四叉树筛选；10–40% 为 Cult，其余 Organized（`700-706`）。
- **省份**：每国取 `max(ceil(stateBurgs × ratio/100), 2)` 个省，中心是首都优先、其余按人口高斯抖动排序的 burg；35% 以 burg 命名（`BURG_NAMED`），否则从文化名基取"land 名"；无主之地补"wild provinces"并按 `isPassable` 判断殖民/岛/群岛形态（`provinces-generator.ts:140-182, 238-366`）。

### 4.4 寻路与空间索引

- **陆地/水路寻路**：`findPath(start, isExit, getCost, pack)`（`src/utils/path-utils.ts:340-376`）是 Dijkstra（FlatQueue，惰性删除过期项），不带启发式；陆地边权 `dist² × 适居度修正 × 高度修正 × 已有连接 0.5 × burg 修正(有 burg 1，无 3)`（`routes-generator.ts:327-342`）；水路要求温度 ≥ -4、可通航河流只能顺河道、港口只能从 `haven` 格出海（`344-373`），远洋类型修正 1→8（`25-33`）。
- **道路网络骨架**：每块陆地内对首都/所有 burg/港口分别计算 **Urquhart 图**（Delaunay 每三角形删最长边，`routes-generator.ts:283-325`），把边两端用 `findPath` 连成路网，得到 main roads / trails / searoutes，再经 `addMeandering` 沿河段弯曲（`453-534`, `641-707`）。已有连接在后续 cost 中打折实现"自然并线"。
- **空间索引**：d3 `quadtree` 用于放置（burg/culture/market/religion 中心）、市场邻域统计（`markets-generator.ts:136-167`）、`Pack.findCell/findAll`（`pack-generator.ts:78-108`）；`polylabel` + `getIsolines` 计算不可达极点作国家/省标签位置（`states-generator.ts:544-552`、`path-utils.ts:258-267`）。
- **战斗寻路**：独立的 `src/model/political/battle/pathfinding.ts`（489 行），A* 与缓存的场距离/路径（`docs/domain/battles.md:179`）。

## 5. 宏观系统

### 5.1 文化：数据驱动"预置文化集" + 名字基

- 文化集 `CULTURE_SETS`（`src/data/culture-sets.ts:1-11`）：world(32)、european(21)、oriental(21)、english(10)、antique(10)、highFantasy(21)、darkFantasy(18)、random(100)，各带选取概率。欧洲/东方等集合是**手写国家清单**：名称、`development`、`base`（名基 id）、`odd`（被抽中概率）、`shield`（纹章盾型）与 `sort` 选址函数（`cultures-generator.ts:99-330` 等）；`random` 集则按 `getDefault(count, "random")` 动态生成。
- `Cultures.generate`（`cultures-generator.ts:1615-1807`）：`count = min(limit, set.max)`，人口格不足 `count*25` 时缩减并 `report` 极端气候警示；选择时优先保留 `lock` 文化，其余按 `odd` 概率无放回抽；然后为每个文化放置中心、配色（`getColors(count)`）、纹章盾型（`Emblems.shape`）、类型与 `expansionism`；最后 `cultures.unshift(Wildlands id 0)`。`defineNames` 在名基加载后补名（`1810-1819`）。
- 文化名经 `Names.getPeople(base)` 取"人民名"（词干 + 英语 -ian 后缀，`names-generator.ts:137-201`）。`Cultures.remove` 把相关土地/城市/国家/宗教归 0。

### 5.2 宗教

`Religions.generate`（`religions-generator.ts:634-655`）流水线：`generateFolkReligions`（每个文化或每个 ancestry 血统组一个 Folk 宗教，`657-689`）→ `generateOrganizedReligions`（按 `options.generation.religions.limit` 减锁定数，放中心并 10–40% 划为 Cult，`691-750`）→ `specifyReligions`（神名 `Names.getCultureDeity`、类型 `Folk/Organized/Cult/Heresy`、形态 `forms`、扩张范围 `global/state/culture`、扩张力、由文化色派生的颜色，`752-790`）→ `combineReligions`（保留锁定宗教旧 id、为被锁定 origin 占位、给被 Organized 竞争的同文化 Folk 名加 "Old " 前缀，`793-903`）→ `expandReligions`（Folk 先占满同文化格，`1225-1259`；再 Dijkstra）→ `defineOrigins`（起源树）→ `generateHeresies`（异端，`952-1014`）→ `expandHeresies` → `checkCenters`（中心脱离领地则迁移或消亡，`1261-1273`）。宗教名由 `generateReligionName(form, deity, center)` 拼装（`1486-1523`）。

### 5.3 国家：疆域、外交、政府形态、关税

- **建立**：`States.generate`（`states-generator.ts:443-454`）= `createStates`（每个 capital burg 一国，旗号由 capital 纹章生成）→ `expandStates` → `normalize` → `nameStates`（按领土面积分 `small/middle/big` 取 land 名，`395-411`）→ `getPoles` → `findNeighbors` → `assignColors`（6 色 `d3.schemeSet2` 贪心着色 + 轮转 + 同色随机微调，`583-603`）→ `generatePastWars` → `generateDiplomacy`。
- **外交** `generateDiplomacy`（`663-842`）：建立 `states × states` 的 `diplomacy` 关系矩阵，初值按概率表：邻国 `{Ally:1, Friendly:2, Neutral:1, Suspicion:10, Rival:9}`、邻国的邻国 `{Ally:10, Friendly:8, Neutral:5, Suspicion:1}`、远方 `{Friendly:1, Neutral:12, Suspicion:2, Unknown:6}`、两国都是 Naval 且中心不同水体 `{Neutral:1, Suspicion:2, Rival:1, Unknown:1}`（`676-679, 722-730`）；邻接且人口比 >2、强者人口 > 均值、`P(0.8)` 则成 Vassal/Suzerain（`733-736`）；随后对每个含 Rival 的独立国挑一个对手，比较 `人口 × expansionism` 加高斯因子，通过则宣战：召唤 Suzerain 参战，防守方 Ally 若实力悬殊则背叛（改 Suspicion），攻击方 Ally 仅在被对方 Rival 或 `P(0.2)` 或力量接近时加入（`740-836`）；写入 `Events` 的 `"war"` 事件。
- **关税/外交影响经济**：`defineTariffs`（`844-874`）默认全 5%；Ally/Friendly/Vassal/Suzerain 0%；Suspicion 20%；Rival 30%；Enemy 为 `"embargo"`。
- **政体** `defineStateForms`（`877-1025`）：按 `expansionism` 分档与 `Monarchy/Republic/Union` 权重掷出具体称号（Duchy/Kingdom/Empire、Republic/Federation/Trade Company、Union/League…），并受面积、文化多样性、Naval 等因素影响（`881-890`）；部落形态读取 `cells.development`（`getTribalForm`，`1026-1040`）。`fullName = 名 + formName`（`1142-1170`）。财政字段 `StateFinance`（`77-88`）：销售税、人头税、市场许可费、预算、收支、国库、关税；`alert`、`upkeep` 等（`1041-1070`）。

### 5.4 城市（burg）与人口

- 人口评分 `Population.rankCells`（`population-generator.ts:29-71`）：基础 = 群系 `habitability`；有河 `+25 + 12·log2(1 + (fl+conf)/30)`；海拔 `-(h-50)/5`；沿海按对岸特征加分（河口 15、海 5、安全港 +20、淡水湖 30、盐湖 10、冻结湖 1、干湖 -5、天坑 -5、熔岩湖 -30；`COAST_SCORES` `15-25`）；矿藏加分 `min(4·log2(1+value), 20)` 并按土地适居度折算（`35-38, 61-66`）；`cells.s = score/5`，`cells.pop = s×area/meanArea`（`59, 69`）。村庄人口单位默认 1 点 = 1000 人（`data-model.md`）。
- `Burgs.generate` 产出 capitals 与 towns（§4.3），`assignPorts`（`burgs-generator.ts:233-255` 与 `258-395`）按水体分组候选：海岸 burg 需有 `haven/harbor` 且水体可航（排除 dry/frozen/lava 湖），自动优先安全港/首都港/河港；河港要求 `Rivers.isNavigable`；随后把非港河畔 burg 向河岸微移（`shiftTowardsRiverBank`）。
- `Burgs.definePopulation`、`defineGroup`（按人口分位映射到 capital/city/town/village/hamlet/fort/monastery/caravanserai/trading_post 等组，并生成 Watabou 城市/Village 链接，`burgs-generator.ts:545-630`）、`defineEmblem`、`defineFeatures`（`citadel/plaza/walls/shanty/temple` 由人口和随机决定）、`specify()` 统一命名与属性（`613-628`）。

### 5.5 道路与交通

`Routes.generate`（§4.4）产出 `pack.routes` 与双向链接 `pack.cells.routes[cell][neighbor] = routeId`（`buildLinks`，`routes-generator.ts:795-817`）。道路分组 `roads / trails / searoutes`；路名由 `generateName` 按 group 的模型（burg_suffix/prefix_suffix/the_descriptor_... 权重）与大量前缀形容词表生成（`routes-generator.ts:36-100, 1052-1082`）。道路影响宗教传播成本（`religions-generator.ts:1215-1222`）、市场选址（`CROSSROADS_BONUS`，`markets-generator.ts:15, 60-61`）与后续贸易的运输费（`TradeRoutes`）。

### 5.6 经济：一日的市场-生产-税收闭环

详见 `docs/domain/economy.md`（412 行）与模块：

- **商品目录** `options.map.goods`（`src/data/goods.ts` 默认表）：`value`、`biomeOutput`、`deposits/distribution/clustering`、`recipes`（替代配方）、`demandCoverage`、`carriage`、`multipliers`（按文化类型/文化/国家/宗教/群系/区域乘数）。五类需求优先级：食物、公用、建设、军事、奢侈品（`economy.md:140-160`）。
- **市场**（`markets-generator.ts`）：按 `population ×（首都2.5/港口1.2/十字路口加成）÷ 许可费因子 × rand` 评分 burg（`54-67`），间距四叉树选中心（`69-118`），Dijkstra 扩张腹地（`181-241`），再 `recenter` 把中心移到服务的最佳 burg。市场持有每种商品的 `{stock, price}`，无货币；**价格是纯函数** `list × ((depth+demand)/(depth+supply))^PRICE_CURVE`（`PRICE_CURVE = 2`，`trade.ts:16`；`economy.md` "Stock and price"）；毛利率 `0.035 × sqrt(1+fee/35)`，上限 1.75%（`markets-generator.ts:13-14, 344-355`）。
- **生产日** `Production.produce()`（`production-generator.ts` 1252 行；`economy.md` "The run"）：农村供给 → 开盘价与深度 → 每个市场中心跑一次路线寻路得运输价 → 按 `√population × development` 排序 burg 轮次：每轮每个 burg 放最多 `WORKERS_PER_TURN` 工人生产并按“每工人净收益”贪心选配方（可递归把中间品当作自己的步骤，`rankGoals/continueGoal`，`production-generator.ts:335-352`）、就地卖往出价最高的市场、按已完成工作比例买需求、再买想要；每轮后农村消费、国家下订单 `StateOrders.place`；直到一轮无 burg 开工 → 结算工人、农村人头税、国家预算 → 写入 `burg.production/product/treasury`、`market.rural`、`pack.deals`。**整个运行无随机**。
- **交易记录** `pack.deals`：每条 `Deal` 为元组，含 kind（`DEAL_KINDS = {sale:0, input:1, demand:2, kept:3, order:4}`，`deals.ts:6`）、units、price、tax、tariff、carriage；`Trade`（`trade.ts` 1043 行）按市场订单簿维护卖/买价与汇率、`TradeRoutes` 度量运输距离。
- **税收与稳定**：`Taxes.collect()`、`corruption`（按省）、`Prosperity`、`Accounts`、`Stability`（`src/model/political/stability.ts`）从最近一次经济日派生；`Pack.markChanged()` 标记派生缓存失效（`economy.md:19-27`）。
- **发展度** `Development.generate`（`development-generator.ts:22-46`）：基础 = 文化发展级 + 群系 `development` + 河/海岸 +1，做 2 遍邻居平滑，再叠加 3 波、振幅 9 的确定性噪声，brown 截断到 1–100（有 burg 至少 5）；纪元 `options.map.eras`。

### 5.7 军事与战斗模拟器

- **军团生成** `Military.generate`（`military-generator.ts` 1004 行）：按国家人口、兵役比例、单位类型（近战/远程/骑兵/器械/海军/装甲/飞行/魔法…，`STATE_MODIFIER` 按文化类型给不同兵种乘数 `military-generator.ts:49-120`）、装备消耗（`EQUIPMENT = 0.365` 人口点/日）、维护 `UPKEEP_COST = 20`、前线部署 `FRONT_DEPTH=2` 与预备队 `RESERVE=0.3` 生成 `Regiment`（`a` 兵力、`u` 兵种构成、`cell/x/y/bx/by`、`n` 海军、`children` 合并）。`getUnitPower` 统一战力。
- **战斗模拟**（`src/model/political/battle/`，约 15 个模块，`docs/domain/battles.md` 360 行详述）：
  - 层级：**将军**（每回合 `command` 读全局一次 → 评估 odds/fire/grip/wings/trend → 选战术（17 种，含 Frontal/Oblique/Envelopment/Wedge/Harassing/Flying wedge/Feigned retreat/Defensive line/Refused flanks/Crossing/Wagenburg/Strategic retreat/Ambush/Siege/Ring/Landing）→ 排阵 `formations.ts` → 下达每条营的 `Order`），**营**（每 tick `act` 按顺序：溃逃/撤→近战→工事→自保→按 mission 执行→选目标）。
  - 时间：tick = 8 秒，6 tick = 1 回合（48 秒）；战斗最长 600 回合兜底（8 小时）（`battles.md:266`）。
  - 确定性：双方一颗"骰子"在开局由 seed 掷定（`castDice`），乘 `1 + (die-3.5) × fortune`（默认 0.2 → ×0.5..×1.5，`battles.md:10`）；生成器不制造战斗；玩家打完通过 replay 记录进事件（§5.8）。
  - **排练（rehearsal）**：对战场/海战/空战，每个将军在开战前把候选战术在副本上完整跑一遍（最多 360 tick），按结果选最优；总预算 1.5 s 规划、每回合指挥 100 ms（`battles.md:38-40, 96`）。
  - 场地：按营数定大小的真实尺度网格（固定 100×60 节点），地面由地图 biome/height/roughness 采样 + 两种尺度噪声细化（`battles.md:227-249`）；崖壁、墙、门、工事（拒马/壕沟/车阵）各有规则（`works.ts`, `cliffs.ts`）；白天/夜间视野、天气/泥泞/结冰/酷热、体力、士气、侧翼/背后加成、冲锋动量（`battles.md:189-320`）。
  - 性能实测：规划 ≤331 ms、6 tick ≤64 ms、单 tick ≤51 ms（`battles.md:179`）。

### 5.8 历史事件与时间

- `pack.events` 是唯一历史写入点（`events.ts:1`）：类型 `custom | war | battle | alliance | vassalage`（`12`），`WarEvent` 有 `attackers[]/defenders[]`、`BattleEvent` 有 `cell/x/y/winner/replay/fought/regiments`（`26-55`）；日期是 `"120"`/`"120-03-14"`/`"120-03-14T10:00"` 文本，随 `options.map.lore.calendar.year` 平移（`lore.ts:28-37`）。
- 生成时写入：抽样过去战争（`history-generator.ts:52-89`）、进行中的战争（`states-generator.ts:825-836`）、附庸事件（`history-generator.ts:99-121`）、玩家触发的外交/政治行为（省独立、合并、割让、迁都，`events.ts`/`states-generator.ts` 的 `logAnnexation` `1415-1427`）与战斗事件。`docs/prd/events.md:1-60` 记录旧版把战争塞在 `state.campaigns` 与自由文本里的问题，这是重构的样板 PRD。
- 没有"年份推进会触发事件"的机制：历史是静态记录 + 用户手写。

### 5.9 命名系统：语义名（Meaning）× 名基（NameBase）× 马尔可夫链

这是 FMG 最强、也最值得迁移的子系统（`src/model/society/names/` 约 3,400 行 + `src/data/name-bases/` 81 文件 + `name-concepts.ts` 550 行）。总体设计文档在 `docs/domain/semantic-names.md`（399 行）：

**两步法**：先生成"**这个名字说什么**"（`Meaning`：模式 `pattern` + 词元 `tokens` + 铸造它的名基 `origin`），再由文化的名基把它"**用自己的语言说出来**"（`name`）（`semantic-names.md:3-18`；`toponyms-generator.ts:289-322`）。`name` 与 `meaning` 独立存储，互不覆盖，名称可用任意名基重说（Name Editor）。

- **概念表** `src/data/name-concepts.ts`：封闭词表，分 5 类 `settlement / generic / modifier / numeral / land`（`semantic-names.md:34-44`）；每个概念带 `fits`（适用的地点 tag）、`weight 1–10`（按权重平方抽取，10 比 1 常见 100 倍，`semantic-names.md:223`）、`terrain/countable/water/implies` 等属性。
- **10 种模式** `src/data/name-patterns.ts:16-58`：`proper`（0）、`feature`（3）、`modifier-generic`（40）、`owner-generic`（35）、`generic-of`（10）、`compound`（8）、`relative`（5）、`description`（0）、`root-land`（65）、`modifier-land`（35），各带 slot 与模板和 gloss 模板。
- **地点读取** `Sites.read(place, settlement)`（`src/model/society/names/sites.ts:86-...`）：把地图事实变成带强度的 tag：`port`（有港 3）、`river`（流量 ≥ `BIG_RIVER_FLUX=100` 为 3）、`mouth`、`mountain`（高度 ≥62 为 3）、`hill`、`forest/grassland/desert/cold/hot`、`lake/island`、`ore`（矿藏概念）、`big/small`（按最佳放置分 0.6/0.3 阈值）、`capital/citadel/walls/temple`、`nomadic` 等（`sites.ts:20-30, 86-130`）；文化类型附加倾向 `LEANINGS`（Naval→port/coast/island、Highland→hill/mountain、River→stream/river/mouth…，`sites.ts:39-46`）；矿藏概念加权 `GOOD=4`（`sites.ts:31`）。`Sites.pickConcept(pool, site, base, ...)` 按"契合度 × 概念常见度"加权抽词，常见度用于让 `new/old/ford` 等高频词占据多数（`semantic-names.md:123`）。
- **burg 命名** `Toponyms.burg`（`toponyms-generator.ts:289-322`）：读 site → 抽 landmark/water/neighbor/settlement/terrain → 可支撑的模式过滤 → 最多 `TRIES=12` 次循环：抽模式、`SETTLED=0.85`（默认；同名基可设，如英语 `settled: 0.65`）概率把 generic 槽设为该 burg 的聚落词（city/town/village/hamlet 与 burg group 映射，`semantic-names.md:128-132`）、填槽（`fillBurg` `328-362`：`owner-generic` 用 `~人名`，`relative` 用邻近 burg 的 modifier+root，`generic-of` 用河/湖名做 root，`compound` 用 modifier+terrain+settlement）、`accept` 检查长度/重名/渲染一致，失败则重试；12 次失败才退化为纯专名 `Names.getBase`。
- **land 命名**（state/province/continent）`coinLand`（`toponyms-generator.ts:407-440`）：root 40% 是人名（`FOUNDED=0.4`）、其余是族名（`Names.getStem` 截去聚落后缀，"Heibach→Heib"，`names-generator.ts:137-149`）；`OWN_PEOPLE=0.1` 取本族、`CAPITAL_ROOT=0.2` 取首都所源自的人或河；后缀从名基的 land 词（-land/-reich/-mark…）按 land 大小（`LAND_SITES`，`toponyms-generator.ts:86-90`）与词重加权；`LAND_LENGTH=10` 过长重抽 3 次；`landNames()` 保证所有 land 不重名（`528-533`）。州按面积分档 `getLandSize`（`states-generator.ts:414-422`：tier = floor(area/median×2.6) 取 0–4）。
- **水域与海洋**：`Toponyms.river`（`toponyms-generator.ts:598-619`）半数是专名（名基的 waters 列表/Markov），半数描述外观；`sea` 固定用 Human Generic 名基，80% 描述（`SEA_DESCRIBED=0.8`），否则按所在地图方位，`SEA_WORDS` 66 个形容词（`toponyms-generator.ts:100-176`）；湖泊/岛屿按岸上文化和 `POOL_CELLS=4` 等规则（`semantic-names.md:89-98`）。
- **名基（NameBase）** `src/data/name-bases/*.ts`（`index.ts` 列出 ~78 个内置名基：德语、英语、法语、意大利语、西班牙语、鲁塞尼亚语、北欧、希腊、罗马、芬兰、韩、中、日、葡、纳瓦特尔、匈牙利、土耳其、柏柏尔、阿拉伯、因纽特、巴斯克、尼日利亚、威尔士、美索不达米亚、伊朗、夏威夷、卡纳达、克丘亚、斯瓦希里、越南、粤、蒙古，以及 human-generic、sindarin、dark-elven、dwarven、goblin、orc、giant、dovahzul、arachnid、serpents、levantine、egyptian、polish、hindustani、gaelic、gaulish、phoenician、ethiopic、thai、malay、georgian、lithuanian、maya…）。每个名基含 `places/waters/people` 列表、`length`、`joining`、`settled`、词库 `lexicon`、模板、`patterns` 权重与 `rules`（`english.ts:3-15` 示例：description、length [5,12]、joining、settled 0.65）。英语、鲁塞尼亚语、德语、法语、荷兰语、北欧语按历史地名统计写全（`semantic-names.md:176, 250-260`），其余语言写高频真实词、其余概念由 `Lexicon.coinedForms` 从马尔可夫链铸造（`lexicon.ts:47-56, 165-...`）；`Lexicon.spoken` 对"写完 2/3 概念"的真实语言只抽已写概念。
- **马尔可夫链** `Corpora`（`src/model/society/names/corpora.ts`）：按"伪音节"建链（`syllables` `169-205`：长度 ≤5，元音/辅音拆分，CJK 字符单音节）；`calculateChain`（`153-166`）以每个音节的末字母为状态、下一音节为输出，`""` 为词首/词尾状态；`walkChain`（`108-126`）从 `""` 走出词，最短/最长截断，最多 20 步，末尾去空格/连字符；`draw`（`43-55`）对不合语感的词做至多 12 次重走（`REDRAWS=12`），按"三元组陌生度"取最佳（`strangeness` `58-63`，检查 `^word$` 的每个 3-gram 是否在语料出现）；`isFamiliar`（`66-72`）用于造新词；`mineEndings`（`129-151`）挖出高频后缀（-bach/-ingen/-ton）；`close`/`cut` 保证截断词以语料常见辅音收尾。
- **专名生成** `Names`（`names-generator.ts`）：`getPerson` 从人名词表（按 `female` 比例选男/女表）走链或直接挑（`24-38`）；`coin` 走链后套 `SoundRules` 音变规则再大写（`62-66`）；`getBase/getBaseShort/getWord`；`getStem` 截人民名；`getPeople` 生成族名（必要时加英语 -ian 后缀，`getDemonym` 规则见 `188-201`）；`getCulturePerson/Deity/Era` 等。
- **渲染** `Meanings.render(meaning, baseId)`（`src/model/society/names/meanings.ts`）：抽该模式的模板 → 为每个概念抽词形 `Formant`（后缀/前缀/词根/组合形，需满足位置与语法，`Forms of a concept`）→ 以 `+` 连接并跑音变规则 → 过长则换短词形、按音节裁剪、去掉修饰语（`CLIPPED = 2/3`，`meanings.ts:15`）→ 检查重复部分（`STUTTER`，`meanings.ts:19`）。**渲染是纯函数**：随机由 `seeded(base, pattern, tokens, salt)` 决定，同一 meaning+base 永远得同一名字（`semantic-names.md:145, 379`）；生成只在名字冲突/过短/被裁剪时递增 `salt` 重掷（`semantic-names.md:147`）。
- **借词/本土化** `Appropriation.adapt`（`appropriation.ts` 219 行）：先跑名基 foreign 规则，再按编辑代价（`COSTS`：字母替换/增删、按名基语料统计的"奇怪字母组合"惩罚、词首改动昂贵、词尾改动便宜）找最像本土词的重拼，最后跑 word 规则（`semantic-names.md:151-163`）。用于改文化、改群系、Name Editor 切换名基、新名基翻译旧名等。
- **命名顺序与隔离**：管线固定 `nameBases`（加载使用到的名基）→ `cultureNames` → `lore` → `riversSpecify` → `featureNames` → `burgs`（首都先命名）→ `states`（扩张后按大小命名）→ `routeNames`（`generation-pipeline.ts:60-75`）；burg 命名在各实体上以 `Toponyms.drawFor("burg", id, …)` 独立随机流，命名不影响边界与人口（`semantic-names.md:380-382`）。
- **可复现与测试**：`toponyms-generator.scenarios.test.ts` 在真实生成地图上断言"每个 burg 有 meaning、无重名、概念契合地点、同 seed 同名"（`semantic-names.md:390-399`）。

## 6. 关键数据模型与数据结构

### 6.1 两个图对象：`GridGraph` 与 `PackedGraph`

- `grid`（`src/types/grid-graph.ts`，文档 `docs/architecture/data-model.md:18-62`）：`sampling, spacing, cellsX, cellsY, boundary, points[x,y]（行优先，cellsX 列）, features`；`cells`：`i`（Uint32Array 索引）, `c`（邻接数组）, `v`（顶点 id）, `b`（边界标志）, `h`（Uint8Array 0–100）, `t`（Int8Array 距离场）, `f`（特征 id）, `temp`（Int8Array ℃）, `prec`（Uint8Array）。
- `pack`（`src/types/packed-graph.ts:23-82`）：`cells` 除 `h/t/f` 外有 `r/ fl/ conf/ s/ pop/ g/ culture/ biome/ burg/ religion/ state/ province/ good/ market/ haven/ harbor/ area/ prosperity/ development/ routes`；`vertices`；实体数组：`rivers, relief, biomes, features, burgs, states, cultures, routes, religions, zones, markers, events, ice, provinces, markets, deals, measurers, addedLabels, journeys, legends`（`packed-graph.ts:62-81`）。
- **SoA + typed array** 是内存与性能核心：每 cell 一值、按 `cells.i` 循环下标读写；`Pack.cells.area` 上限截断为 Uint16（`pack-generator.ts:62-64`），`cells.routes` 是稀疏对象 `Record<cell, Record<neighbor, routeId>>`；仅深拷贝用于快照（`MapRestoration.snapshot`）。`grid.cells.i` 在 Voronoi 阶段构造为 `Uint32Array`（`voronoi.ts:174`），`pack.cells.i` 来自同一 `calculateVoronoi` 返回值。

**表 6-1 `pack.cells` 平行数组（字段 / 布局 / 取值与含义 / 写入点）**

| 字段 | 类型与布局 | 含义与值域 | 主要写入点（锚点） |
|---|---|---|---|
| `i` | `number[]`（实际 Uint32Array） | cell 索引 0..N-1 | `voronoi.ts:174`（`calculateVoronoi`） |
| `c` | `number[][]` | 邻接 cell id 列表（可变长，平均 ~6） | `voronoi.ts:43` |
| `v` / `b` | `number[][]` / `boolean[]` | 顶点 id 列表；是否触图边 | `voronoi.ts:42, 44` |
| `g` | `Uint32Array`（声明为 `number[]`） | 每个 pack cell 的父 grid cell（回查 temp/prec/地块） | `pack-generator.ts:60` |
| `area` | `Uint16Array` | 多边形面积（d3 `polygonArea` 截断到 65535） | `pack-generator.ts:62-64` |
| `h` | `Uint8Array` | 高度 0–100，`SEA_LEVEL=20`（`src/utils/height-utils.ts:2`） | `grid-generator.ts:64`；`heightmap-generator.ts:443` |
| `t` | `Int8Array` | 距水/距岸距离场：陆 1,2,…；水 -1,-2,…；深海到 -10 | `features-generator.ts:287-288, 305-319` |
| `f` | `Uint16Array`/`Uint32Array` | 特征（岛/湖/洋）id | `features-generator.ts:323` |
| `r` | `Uint16Array` | 河 id（0 无） | `river-generator.ts:455-456, 369`（`defineRivers` 重置后重分配） |
| `fl` / `conf` | `Uint16Array` | 水流量；汇流点流量（在 `calculateConfluenceFlux` 中重算为上游各河流量之和） | `river-generator.ts:455-457, 440-453, 468` |
| `s` | `Int16Array` | 适宜度（群系可居性 + 河/海拔/海岸/矿产修正，/5） | `population-generator.ts:31, 59` |
| `pop` | `Float32Array` | 农村人口（人口点，1 点=1000 人默认） | `population-generator.ts:32, 69` |
| `biome` | `Uint8Array` | 群系 id 0–12（可扩到 255） | `biomes-generator.ts:175, 192` |
| `culture` / `state` / `province` / `religion` | `Uint16Array` | 各归属 id（0=野地/中立/无） | `cultures-generator.ts:1795`；`states-generator.ts:460, 509`；`provinces-generator.ts:368`；`religions-generator.ts:652` |
| `burg` | `Uint16Array` | 城市 id（0 无） | `burgs-generator.ts:95, 176` |
| `good` / `market` | `Uint16Array` | 矿藏商品 id；所属市场 id | `generation-pipeline.ts:56, 76` 对应步骤；`markets-generator.ts:239` |
| `haven` / `harbor` | `Uint32Array` / `Uint8Array` | 海岸格对面的水域 cell；相邻水格数量 | `features-generator.ts:265-266, 321-322` |
| `development` | `Uint8Array` | 科技发展 0–100（无人 0） | `development-generator.ts:44` |
| `prosperity` | `Uint8Array` | 农村繁荣度 %（经济日写入） | `generation-pipeline.ts:77`（production 步骤）；`packed-graph.ts:50` |
| `routes` | `Record<number, Record<number, number>>` | cell→邻居→routeId 双向邻接表 | `routes-generator.ts:248, 795-817` |

选型原因：cell 数量在 1 万–10 万级，平行 typed array 让"每 cell 一值"的扫描（人口、边界提取、isoline、扩散）内存连续且无需拆箱；`c`/`v` 是可变长邻接表，用嵌套数组而非 CSR，换取 Voronoi 构建与随机 `push` 的简单性；`routes` 用稀疏对象因为路网远比图稀疏。

**表 6-2 核心实体对象（节选字段 / 容器 / 关键语义）**

| 实体（容器：`pack` 上的数组） | 关键字段（节选） | 说明与锚点 |
|---|---|---|
| `Burg`（`pack.burgs[]`，0 号占位） | `cell,x,y,i,state?,culture?,name?,meaning?,feature?,capital?,lock?,port?,removed?,population?,type?,coa?,citadel/plaza/walls/shanty/temple?,group?,link?,MFCG?,production?,product?,treasury?,adjustments?,pollTaxPaid?,label?,note?,tags?` | 定义 `burgs-generator.ts:36-69`；`capital=1` 表首都；`port` 存港口水体特征 id；`group` 决定图标与命名聚落词（`burgs-generator.ts:545-630`） |
| `State`（`pack.states[]`） | `i,name,meaning?,expansionism,capital,type,center,culture,coa,tags?,lock?,removed?,pole?,neighbors?,color?,cells?,area?,burgs?,rural?,urban?,diplomacy?,formName?,fullName?,form?,military?:Regiment[],provinces?,alert?,upkeep?,economy:StateFinance,label?,note?` | 定义 `states-generator.ts:39-71`；`diplomacy` 是与 `states` 等长的字符串数组（关系矩阵行，`663-684`）；`economy` 内含 `salesTax/pollTax/marketFee/adjustments/budget/collected/spent/pocketed/treasury/tariffs`（`77-88`） |
| `Culture`（`pack.cultures[]`，0=Wildlands） | `name,i,base,shield,ancestry?,lock?,code?,center?,x?,y?,sort?,odd?,color?,type,expansionism?,development?,origins?,removed?,cells?,area?,rural?,urban?,note?,tags?` | 定义 `cultures-generator.ts:23-49`；`sort/odd` 只是生成期临时字段（`1779-1780` 删除） |
| `Religion`（`pack.religions[]`，0=No religion） | `i,type(Folk/Organized/Cult/Heresy),form,culture,center,deity?,expansion(global/state/culture),expansionism,color,name,code?,origins?,…` | 定义 `religions-generator.ts:16` 起；`origins` 可多父（`docs/updates/v1.86.0 - Multi-parental Hierarchy.md`） |
| `Feature`（`pack.features[]`，0 占位） | `i,type(ocean/lake/island),land,border,cells,firstCell,vertices[],area,shoreline[],height,subtype,group,coastline?,temp,flux,evaporation,name,meaning?,inlets?,outlet?,river?,enteringFlux?,closed?,outCell?,note?,tags?` | 定义 `features-generator.ts:17-47`；`subtype` 供生成器读、`group` 只供渲染（`features-overview.md:19-22`） |
| `River`（`pack.rivers[]`） | `i,source,mouth,parent,basin,length,discharge,width,widthFactor,sourceWidth,name,meaning?,type,group,cells[],points?,label?,note?,tags?,lock?` | 定义 `river-generator.ts:22-43`；`cells` 沿程 cell，可含 `-1` 表出图；`points` 为弯曲后的 `[x,y,flux]` |
| `Route`（`pack.routes[]`） | `i,feature,cells[],points:RoutePoint[],group(roads/trails/searoutes),name,length,…` | 定义 `routes-generator.ts:183-217`；`RoutePoint = [x,y,cellId]` |
| `Zone`（`pack.zones[]`） | `i,name,type,cells[],color,hidden?,impassable?,note?,tags?` | 定义 `zones-generator.ts:17-27`；12 类生成器（invasion/rebels/disease/famine/…）见 `zones-generator.ts:35-49` |
| `MapEvent`（`pack.events[]`） | 公共：`i,type,name,start,end?,parent?,note?,tags?,auto?`；`WarEvent`: `attackers[],defenders[]`；`BattleEvent`: `cell,x,y,attackers,defenders,winner,status,replay?,fought?,regiments?` | 定义 `events.ts:14-68`；`BattleEvent.replay` 存可重放配方（`battles.md:343-351`） |
| `Regiment`（`state.military[]`） | `i,t,name,a,s,cell,x,y,bx,by,u:Record<string,number>,n,type,icon,children?,state,angle?,px?,py?,note?,hidden?,tags?` | 定义 `military-generator.ts:13-38`；`a` 兵力（人口点）、`u` 各兵种构成、`children` 合并子军团 |
| `Biome`（`pack.biomes[]`） | `i,name,color,habitability,development,iconsDensity,icons:ReliefPool,cost,removed?,note?` | 定义 `biomes-generator.ts:7-18` |

**表 6-3 关键容器选型**

| 用途 | 容器 | 原因与锚点 |
|---|---|---|
| 每 cell 数值 | typed arrays（`Uint8/16/32`、`Int8/16`、`Float32`） | 见 表 6-1；`packed-graph.ts:21` 定义 `TypedArray` 联合 |
| 实体集合 | 数组、id 即下标（0 号保留） | 直接 `pack.states[id]`；但删除靠 `removed` 标记或重建（`Cultures.remove` `cultures-generator.ts:2005`、`Burgs.remove` `1147`） |
| 优先级队列 | `FlatQueue<T>`（二叉最小堆，ids/values 双数组） | `utils/flat-queue.ts:1-69`；文化/国家/省份/宗教/市场/寻路/战斗共用 |
| 邻接与路由 | `number[][]`；`Record<cell, Record<neighbor, routeId>>` | `packed-graph.ts:26, 52` |
| 空间索引 | d3 `quadtree`，按图/数组引用用 `WeakMap` 缓存 | `pack-generator.ts:14, 78-87`；`grid-generator.ts:22` |
| 大对象派生缓存 | `WeakMap<object, T>`（键为数组/Feature/事件数组） | `corpora.ts:24-25`；`coastline-generator.ts:54`；`events.ts:159`；`settings.ts` 略 |
| 标签/图标场景 | `Scene<T>` 的 `Map<string, T>` | `viewport-renderer.ts:33-56` |
| 会话历史 | 数组 `mapHistory`，上限 100 | `src/model/map-history.ts:15-16` |
| 撤销栈 | `Map<cellId, 旧值>` 数组，上限 100 | `paint-editor.ts:51-63` |
| 配置持久化 | `localStorage`（整对象）+ IndexedDB（icons/nameBases） | `options-model.ts:47-51` |

### 6.2 关键接口速览（节选字段）

- `Culture`（`cultures-generator.ts:23-49`）：`name,i,base,shield,ancestry?,lock?,code?,center,color?,type,expansionism?,development?,origins?,removed?,cells?,area?,rural?,urban?,note?,tags?`。
- `State`（`states-generator.ts:39-71`）与 `StateFinance`（`77-88`）：见 表 6-2 与 §5.3。
- `River`（`river-generator.ts:22-43`）、`Burg`（`burgs-generator.ts:36-69`）、`Feature`（`features-generator.ts:17-47`）。
- `Biome`（`biomes-generator.ts:7-18`）：`i,name,color,habitability,development,iconsDensity,icons,cost,removed?,note?`。
- `Meaning`/`Named`（`src/types/names.ts:24` 起；`toponyms-generator.ts:318` 产出 `withAfter(...)`；语义见 §5.9）。
- `Route`（`routes-generator.ts:185-217`）：`i, feature, cells[], points[x,y,cell][], group, name, length, …`；`RoutePoint = [x, y, cellId]`（`183`）。
- `MapEvent`（§5.8）。`Zone`（`zones-generator.ts:17-27`）：`i,name,type,cells[],color,hidden?,impassable?,note?,tags?`。

### 6.3 关键常量与参数表

| 常量 / 参数 | 值 | 作用与来源锚点 |
|---|---|---|
| `SEA_LEVEL` | 20 | 陆地/水界线（`src/utils/height-utils.ts:2`）；被温度递减基准（`temperature-generator.ts:44`）、降水、河流、群系共用 |
| 采样格型 `SAMPLINGS` | square / hexPointy / hexFlat / diamond / triangle | `lattice.ts:5`；`jitter` 范围 0–`MAX_JITTER=0.9`（`lattice.ts:7-8`） |
| 点密度档位 `POINTS_BY_DENSITY` | 1→1,000 … 13→100,000；`DEFAULT_DENSITY=4`（10,000） | `src/data/graph-density.ts:3-22`；>50,000 标红（`26-27`） |
| 深洼成湖上限 `lakeElevationLimit` | 默认配置项，=80 直接跳过 | `grid-generator.ts:179, 198` |
| 近海湖溃决 `LIMIT` | 22 | `grid-generator.ts:253` |
| 温度热带区/梯度 | `[16, -20]`；`tropicalGradient=0.15`；每 1 km 高 6.5℃ | `temperature-generator.ts:21-22, 41-45` |
| 降水纬度修正 `LATITUDE_MODIFIER` | 18 个 5° 带：4,2,2,2,1,1,2,2,2,2,3,3,2,2,1,1,1,0.5 | `precipitation-generator.ts:22` |
| 可越过高度 `MAX_PASSABLE_ELEVATION` | 85 | `precipitation-generator.ts:24` |
| 降水初始湿度 | `120 × modifier`（西/东风），南北风 `(northerly/vertT)×60×mod×latMod` | `precipitation-generator.ts:99-116` |
| 成河最小流量 `MIN_FLUX_TO_FORM_RIVER` | 30 | `river-generator.ts:18, 314` |
| 可通航流量 `MIN_NAVIGABLE_FLUX` | 100 | `river-generator.ts:19, 1026`；命名 tag `river` 同用 100（`sites.ts:26, 101`） |
| 河床下切上限 `MAX_DOWNCUT` | 5 高度单位 | `river-generator.ts:425, 436` |
| 河宽公式 | `(offset/1.5)^1.8` km | `river-generator.ts:850-852` |
| 河长递增 `LENGTH_PROGRESSION` | `[1,1,2,3,5,8,13,21,34]/200` | `river-generator.ts:52-56` |
| 河宽因子 `FLUX_FACTOR / LENGTH_FACTOR` | 500 / 200 | `river-generator.ts:52-55` |
| 群系矩阵 | 5 湿度带 × 26 温度带，13 个内置群系 | `biomes-generator.ts:150-156, 23-147` |
| 群系可居性示例 | Temperate deciduous 100；Taiga 12；Tundra 4；Glacier 0；Hot desert 4 | `biomes-generator.ts:27-135` |
| 海岸线默认 | depth 4；amp 1.5；decay 0.9；minEdge 1；smooth 0.25；contrast 1.5；scale 60；lakeMult 2.0 | `coastline-generator.ts:30-41` |
| 海岸粗糙度噪声 | `QUANTUM=64`，`OCTAVE_WEIGHT=0.35`，`FIELD_STRETCH=1.9` | `coastline-generator.ts:46-48` |
| 适宜度权重 | `RIVER_SCORE=25`；`GOOD_SCORE=4`；`MAX_GOOD_SCORE=20`；`MIN_GOOD_LAND=0.25`；海岸分表（estuary 15, ocean 5, save_harbor 20, freshwater 30, salt 10, frozen 1, dry -5, sinkhole -5, lava -30） | `population-generator.ts:9-25, 45-57` |
| 文化扩张预算 | `cells × 0.6 × growthRate`；群系变化罚 20 | `cultures-generator.ts:1876-1877, 1931` |
| 文化类型 `expansionism` 基值 | Generic 1；Lake 0.8；Naval 1.5；River 0.9；Nomadic 1.5；Hunting 0.7；Highland 1.2 | `cultures-generator.ts:1740-1749` |
| 国家扩张预算 | `(cells/2) × sqrt(10000/points) × growthRate`；异文化 +100，同文化 -9 | `states-generator.ts:465-466, 497, 504` |
| 国家扩张高度罚 | 海 1000（Naval 300、Nomadic 10000）；山 2200；丘 300；Highland 低地 1100 | `states-generator.ts:431-441` |
| 外交关系概率表 | neibs / neibsOfNeibs / far / navals | `states-generator.ts:676-679` |
| 关税税率 | 默认 5%；free 0%；Suspicion 20%；Rival 30%；Enemy embargo | `states-generator.ts:844-874` |
| 省份数/上限 | `max(ceil(stateBurgs×ratio/100), 2)`；最大增长 `gauss(20,5,5,100)×ratio^0.5×density` | `provinces-generator.ts:118-121, 147` |
| 宗教扩张预算 | `(cells/20) × density × growthRate`；异文化/异国各 +10；异端跨教 +2000 | `religions-generator.ts:1072-1073, 1107-1112, 1153` |
| 道路成本修正 | 高度 `1+max(h-25,0)/25`；适居度 `1+max(100-hab,0)/1000`；已有连接 ×0.5；burg 格 ×1 否则 ×3 | `routes-generator.ts:331-341` |
| 水路修正 | 近岸 1 / 海 1.8 / 开阔海 4 / 大洋 6 / 远洋 8；`MIN_PASSABLE_SEA_TEMP=-4` | `routes-generator.ts:24-33, 368-372` |
| 市场常数 | `MARKET_MARGIN=0.035`；`MARKET_FEE_DETERRENCE=35`；`MAX_MARKET_MARGIN=0.5`；腹地成本 10/50/100/200/1000 | `markets-generator.ts:11-17, 187-192` |
| 交易价格曲线 | `PRICE_CURVE=2`；价格下限 0.02×、上限 5× 基价；`MIN_STOCK=0.01`；`MAX_DECIMAS=10` | `trade.ts:12-20` |
| 军队经济常量 | `UPKEEP_COST=20`；`EQUIPMENT=0.365`；`FRONT_DEPTH=2`；`RESERVE=0.3` | `military-generator.ts:48-54` |
| 历史抽样 | 每国 0.6 场、上限 20 场 | `history-generator.ts:19-20` |
| 战斗时间 | `TICK_SECONDS=8`；`ROUND_TICKS=6`（48 s/回合） | `battle-scale.ts:3`；`movement.ts:39` |
| 命名常数 | `SETTLED=0.85`；`TRIES=12`；`LAND_LENGTH=10`；`FOUNDED=0.4`；`BURG_NAMED=0.35`（语义文档）；`WATER_SHARE=0.5`；`SEA_DESCRIBED=0.8`；`NUMBERED=0.12` | `toponyms-generator.ts:83-106` |
| 马尔可夫链常数 | `MIN_CUT=3`；`REDRAWS=12`；`WALK_STEPS=20` | `corpora.ts:18-20` |
| 高度图幂表 | `blobPower` 0.93–0.9973；`linePower` 0.75–0.93（随期望格数） | `heightmap-generator.ts:27-64` |

### 6.4 枚举速查

- 文化类型 7 种（`src/data/culture-types.ts:1`）：Generic/Hunting/Highland/River/Lake/Naval/Nomadic。
- 宗教类型：Folk/Organized/Cult/Heresy；关系：Ally/Friendly/Neutral/Suspicion/Rival/Enemy/Vassal/Suzerain/Unknown/`x`（`src/data/diplomacy.ts:13-40` 的 `RELATIONS` 与 `getInverseRelation`）。
- 特征子类型固定集（`features-generator.ts:57-61`）：湖 6、岛 4、洋 3；`NON_NAVIGABLE_LAKE_SUBTYPES = {dry,frozen,lava}`（`61`）。
- 高度阈值：海平面 20、丘陵 44/50、山地 67/70/71（各处，如 `states-generator.ts:436-439`、`sites.ts:26`、`relief-generator.ts:72-88`）。
- 事件类型 `EVENT_TYPES = ["custom","war","battle","alliance","vassalage"]`（`events.ts:12`）；交易类型 `DEAL_KINDS = {sale:0, input:1, demand:2, kept:3, order:4}`（`deals.ts:6`）；战斗类型 7 种（`battle-rules.ts:3`）；图层 id（`layers.ts:409`）；编辑模式 `EDIT_MODES` 11 种（`options-schema.ts:20-32`）。

### 6.5 一致性、修复与迁移

- `MapIntegrity`（`src/model/map-integrity.ts:1-237`）列出 ~40 条规则（河 cells 合法性、路步邻接、burg 在陆地且在一格内、state 首都在世、cell 归属存活实体等，`15-50`），供测试与修复检查。
- `MapRestoration`（`src/model/map-restoration.ts` 1137 行）：重建图时按位置找回每个实体/cell 数据，见 `generation-pipeline.md:210-244`；`MapRepair`（`src/services/io/map-repair.ts` 318 行）修补损坏存档。

## 7. 架构范式与解耦机制

- **范式占比** `[归纳]`：数据驱动（模板/名基/文化集/商品/规则表）+ 过程式单例生成器占主体；OOP 仅用于"模型类拥有编辑方法"（`States`/`Burgs`/`Cultures`…）；无 ECS、无 Actor、无事件总线（除少量 DOM 自定义事件 `map:generated` 与图层订阅 `Layers.subscribe`，`layers.ts:223-226`）；渲染是命令式 SVG 字符串写入，3D/战斗光照用 three.js/WebGL。
- **避免系统爆炸的手段**：
  1. **声明式管线数据**：生成顺序从散落的 `generate()` 调用改成 `generationPipelineSteps` 数组（`generation-pipeline.ts:38-85`），新增步骤即插入数组并同步 `erasePipelineSteps` 与 `MapRestoration`（步骤清单见 `generation-pipeline.md:252-268`）。
  2. **单一事实源声明**：样式记录由 zod schema 一次声明（`src/model/styles/styles-schema.ts` 1076 行），TypeScript 类型、默认值、加载校验、Style 编辑器表单都由同一份生成（`architecture.md:187-221`）；配置同理（`options-schema.ts:1-120`，`zod` 校验，`Options.save()` 防抖持久化）。
  3. **图层注册表**：图层的 z-order、初始化、绘制、隐藏清理全部在 `mapLayers` 一个有序数组（`src/renderers/layers.ts:264-411`），注册顺序 = z 序 = 初始化序 = 绘制序；隐藏时默认丢弃内容（`eraseContent` `246-255`），昂贵或含用户编辑的层可 `keepContent`；失活图层以 `display:none` 隐藏不占 DOM（`change` `229-240`）。状态（顺序+激活集）随 `.map` 保存（`data[50]`，`save.ts:199`；`layers.ts:198-221`）。
  4. **懒加载注册表**：`Controllers`/`Services` 用 `createRegistry` 把模块包成 `() => import(...)`，控制器/IO 全部按需分包（`docs/architecture/lazy-loading.md`）。
  5. **跨层缝隙**：`notify`/`report`（`utils/notices.ts`）让模型层向 UI 传消息而不向上 import；`App` 命令表（`ui/app-commands.ts`）让控制器调用组合根；`window.FMG`（`src/app/fmg.ts`）只用于控制台/助手脚本，应用自身不读它（`architecture.md:615-627`）。
- **解耦不足**：`pack`/`grid`/`options`/`styles` 仍是环境全局（`CONTEXT.md:92`），生成器直接读写；模型类方法可能会调用其他模型（如 `Burgs.generate` 调 `Toponyms.nameBurgs`；`Routes.generate` 调 `Rivers`），依赖顺序靠管线约束而非类型约束。`docs/architecture/future-data-model.md` 计划合并成单一 `map` 对象。
- **编辑与视图分离**：编辑器先改模型数据再调 `Layers.draw(...)`，渲染器只读 state（`architecture.md:144-184`）；模型类方法从不重绘（`architecture.md:443-446`）。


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
- **大图层栅格化**：`ocean-cache.ts` 把海洋矢量组保留在 `<defs>`，仅对可见区域用 canvas 栅格化成图像（`PADDING = 512`、`MAX_PIXELS = 16_000_000`，`ocean-cache.ts:16-17, 20-50`），编辑导出时 `restoreOceanVectors` 还原（`save.ts:102-103`、`export.ts:376`）。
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
| 5 | 整张 SVG（`XMLSerializer` 序列化克隆）——注释写明 TEMPORARY，仅兼容旧版 | XML 字符串 | `save.ts:100-121, 154` |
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
4. **把渲染产物当数据库的历史包袱**：`.map` 记录 5 保存整页 SVG，注释写明仅是临时兼容（`save.ts:100-121, 154`，`TEMPORARY SAFETY MEASURE`）；旧版迁移要靠读 SVG 内联样式（`styles-legacy.ts` 1046 行；`load.ts:384`）；`docs/updates/v1.149.0` 明确反思"the generator has been **using its own drawing as a database**"。触发条件：改样式/图层 DOM 结构都会牵动迁移。**不要照抄**：存档只存状态，不存渲染副本。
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

## 15. 架构自测：十个必须能回答的问题

> 每题用 1–3 句带锚点的答案，并指出依据文件（与 RECEIPT 中的精读清单对应）。

**(1) 入口到"第一帧地图"的完整调用链是什么？**
`src/main.ts:9-21` 读 `options.app.language` → `Catalog.load` → 动态 `import("./app")` → `boot()` → `app/index.ts:2-59` 急加载模块并 `bindApp` → `lifecycle.boot` 决定生成或加载（`services/url-params.ts`/`load.ts`）→ `generate()`（`src/app/lifecycle.ts:77-147`）：`setSeed` → `Options.randomize()`（`options-model.ts:263-355`）→ `applyGraphSize` → `await GenerationPipeline.run({graph})`（`pipeline.ts:22-48`；46 步在 `generation-pipeline.ts:38-85`）→ `registerMap()`（`map-history.ts:19-47`，派发 `map:generated`）→ 重绘流程 `Layers.eraseAll()`/`Layers.drawAll()`（`layers.ts:156-177`）→ 各 `draw-*` 读 `pack/styles` 写 SVG 字符串。第一帧之前没有逐帧"模拟"，只有这 46 个生成步骤与一次全图层绘制。

**(2) 一次"step/tick"的状态变化顺序与系统依赖是什么？**
世界生成没有 tick，等效于 `generationPipelineSteps` 的线性顺序（`generation-pipeline.ts:38-85`），依赖写在 `docs/architecture/generation-pipeline.md:65-159` 的阶段表与 mermaid 虚线：`heightmap` 写 `grid.cells.h` → `temperatures/precipitation` 写 `grid.cells.temp/prec` → `regraph` 换 `pack`（使一切旧 pack cell 索引失效）→ `rivers` 写 `cells.r/fl/conf` → `biomes` 写 `cells.biome` → `goods` 写 `cells.good` → `rankCells` 写 `cells.s/pop` → `cultures(+expand)` 写 `cells.culture` → `burgs` → `states` → `routes` → `development` → `religions` → `provinces` → `markets/production/taxes` → `military/markers/zones/...`。唯一真正的 tick 是战斗：`TICK_SECONDS=8`、每 6 tick 一个 `startRound`（`battle-scale.ts:3`；`movement.ts:39`；`battle.ts:863`），顺序为 `act`（各营决策与移动/结算）→ 每 6 tick `command`（将军评估、选战术、下命令），回合间先立起上一回合完成的工事（`docs/domain/battles.md:38-40`）。

**(3) 新增一个元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **商品/物品**：改 `src/data/goods.ts` 的默认表，或运行时改 `options.map.goods`（zod 校验在 `options-schema.ts:122-128`），`Goods.generate` 重排矿藏（`goods-generator.ts`），`Production.produce` 读取配方/需求；相关常量在 `demand.ts`/`trade.ts:12-20`；文档清单见 `docs/domain/economy.md:85-100`。
- **建筑**：`Burg` 的建筑字段是 `citadel/plaza/walls/shanty/temple`（`burgs-generator.ts:29, 36-69`），`defineFeatures` 决定生成（`428-438`），`Burgs.setBuilding` 编辑并校验（`1006-1012`），命名/图标/战斗入口（`draw-battle-burg` 等）读这些字段；无注册表，属"字段 + 生成规则 + setter + 渲染"四件套。
- **事件**：类型枚举 `EVENT_TYPES` 在 `events.ts:12`，接口在 `events.ts:26-68`，校验在 `validate`（`703-734`），新字段加入 `PATCH_FIELDS`（`110-127`）与 `patched/retype`（`637-701`），写入统一走 `Events.add`（`247-258`）；存档自动进入记录 56（`save.ts:203-205`）；旧档修复在 `Events.repair`（`353-385`）。
- **生成步骤**：在 `generation-pipeline.ts:38-85` 插入 `{id, run}`、同步 `erasePipelineSteps`（`97-140`）、在 `MapRestoration.restore` 与 `MapIntegrity` 登记、加 `auto-update.ts` 迁移并更新 `generation-pipeline.md` 阶段表（`generation-pipeline.md:252-268`）。
- **命名概念/模式**：加入 `data/name-concepts.ts`（带 `fits/weight`）或 `data/name-patterns.ts`，在 `data/name-bases/english.ts`、`ruthenian.ts` 写词形（`semantic-names.md:223-228`）。
- 注意本项目没有 `registerItem()` 之类的运行时注册 API；扩展点=数据表 + 管线步骤 + 实体字段。

**(4) 典型"智能体"从感知到行动的完整决策链？**
两类：① **战斗营**（`battalion.ts`/`battle.ts`）：每 tick 按固定优先级决策——溃逃/撤→近战→工事建造→自保（射手后撤/骑射）→按 mission（line/support/battery/guard/reserve/flank/hunt/withdraw/feint）→按目标价值 `getWorth` 选敌（`docs/domain/battles.md:168-179`）；将军每回合读全场（odds/fire/grip/wings/trend）→按固定表选战术→排阵→改 `Order`（`battles.md:42-100`）；寻路 A* 带缓存（`battles.md:179`）。② **宏观选址/扩张**（文化/国家/省/宗教/市场）：读 `cells.s/biome/h/t/r/fl` 等评分 → 四叉树最小间距选中心（`burgs-generator.ts:106-182`；`cultures-generator.ts:1704-1721`）→ FlatQueue Dijkstra 按边际成本与预算扩张（§4.2 表）。没有感知/记忆/计划/行为树的状态机，这属于"规则 + 代价函数"式 AI。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`pack.<entity>[]` 对象数组，0 号为哨兵（`packed-graph.ts:62-81`）；cell 级归属是 typed array（`cells.burg/state/culture/...`），双向一致由 setter 维护（如 `Burgs.move` `1079-1107`）。索引：`cells.*` 数组 O(1) 反查；空间查询用按图缓存的 d3 quadtree（`pack-generator.ts:78-108`）；实体间另建 `Map`/`Set`（`Events.index` `byId/byParent`，`events.ts:152-156, 803-817`；`Rivers.byId` `1018-1020`）。查找：`Pack.requireCell(x,y)`（`pack-generator.ts:95-102`）或实体 `living(id)`（`burgs-generator.ts:1140-1144`）。销毁：**软删除** `removed = true`（`Cultures.remove`、`Provinces.remove` `517-526`、`States.remove` `1331-1358`），Burg 删除还清理 province 与 deals（`1147-1160`）；实体数组在重生成时整体重建（`regenerate()`），旧 id 通过 `newIds` 重映射（`burgs-generator.ts:846-876`；`states-generator.ts:238-240`）。

**(6) 寻路/空间查询怎么做？复杂度与缓存？**
- 陆地/水路：`findPath` 为 Dijkstra（FlatQueue，无启发式，惰性跳过过期项），每格遍历邻接 `cells.c`，复杂度约 O(E log V)（`path-utils.ts:340-376`）；成本函数在 `routes-generator.ts:327-373`。
- 战斗：A* + 路径/距离场按内容哈希缓存，自动寻路请求跨回合复用（`battle/pathfinding.ts`；`battles.md:179`）。
- 空间查询：d3 quadtree 用于 `Pack.findCell/findAll`（`pack-generator.ts:89-108`）、放置最小间距、市场邻域计数（`markets-generator.ts:138-155`）；`Grid.findCell` 用格点槽 + 邻接爬山，边缘扩 3 圈（`grid-generator.ts:73-128`）；`GridRaster` 把点图采样成像素格网缓存（`grid-generator.ts:131-151`）。
- 邻域遍历：BFS 用 visit 戳数组（`grid-generator.ts:103-128`；`features-generator.ts:73-101`）。缓存失效信号：`Pack.revision`/`markChanged()`（`pack-generator.ts:13, 69-71`）、`GraphOverride` 版本、`WeakMap` 以图对象为键。

**(7) 世界如何生成、随机性/种子如何管理？**
见 §3、§5.9：种子 `options.map.seed` 字符串（`options-model.ts:60`）；`Grid.generate` 与 `HeightmapGenerator.generate` 等开头 `Math.random = Alea(seed)`（`grid-generator.ts:32`；`heightmap-generator.ts:438`）；局部重设种子以隔离漂移（`precipitation-generator.ts:34`、`river-generator.ts:229`、`features-generator.ts:107, 440`）；命名、历史用 `seeded(key, fn)` / `Toponyms.drawFor(seed|type|id|roll)` / `History.roll(salt)` 独立序列（`toponyms-generator.ts:237-239`；`history-generator.ts:148-156`）；`Pins` 允许用户锁定某些随机请求（`options-model.ts:268-296`）；`Options.randomize` 决定下一次生成的请求值并保留 `options.map` 的定义集与 seed（`299-322`）。重现性由 `*.scenarios.test.ts`（如 `toponyms-generator.scenarios.test.ts`、`river-generator.scenarios.test.ts`、`history.scenarios.test.ts`）验证。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
存档记录 0–56（§9.1 表）：头信息、`options.map`、biomes、临时 SVG、grid（points/boundary/features + `grid.cells.h/prec/f/t/temp`）、pack 实体（features/cultures/states/burgs/religions/provinces/rivers/markers/routes/zones/ice/markets/deals/measurers/labels/relief/journeys/legends/events）、pack cell 数组（biome/burg/conf/culture/fl/pop/r/s/state/religion/province/routes/good/market/prosperity/development）、字体、`styles`、`layers`（50）、`graphOverride`（51）（`save.ts:148-210`）。读档：拆 CRLF → 版本门槛（`load.ts:180-193`）→ `auto-update` 一次性迁移（`load.ts:275-279, 380`；`auto-update.ts:131-180`）→ `Options.applyLoaded` 校验替换（`options-model.ts:376-384`）→ `grid = JSON.parse(data[6])` 后 `Grid.rebuildGraph` 重建 Voronoi（`load.ts:305-306`；`grid-generator.ts:50-60`）→ `Pack.generate()` + `Features.markupPack()` 重建 pack 拓扑（`load.ts:314-315`）→ 写入各数组与实体（`334-376`）→ `Styles.set(parse(...))`、`Layers.restore`、`GraphOverride.restore`（`384-391`）→ `MapRepair.repair()`（`393`）→ `Layers.loadIcons(); Layers.drawAll(); StyleWriter.writeAll()`（`409-411`）。一致性靠 `MapIntegrity` 规则（`map-integrity.ts:15-50`）与"迁移在 auto-update 一次性执行、不重跑生成器"约定（`architecture.md:545-552`）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
瓶颈一：**DOM/SVG 节点数与重绘**——手段：批量字符串一次注入（`draw-states.ts:9-31`；`architecture.md:696-714`）、合并 isoline 减少路径数（`path-utils.ts:102-157`）、12 层视口物化（`viewport-renderer.ts:58-130`；`labels-renderer.ts:19-130`）、隐藏层丢弃（`layers.ts:229-255`）、ocean 栅格缓存（`ocean-cache.ts:20-50`）、标签避让求解器（`label-spread.ts`）、性能预设（`performance.ts:8-12`）、每帧只更新 viewbox transform（`zoom.ts:57-111`）。瓶颈二：**生成管线时长**——手段：SoA typed arrays、FlatQueue、quadtree、WeakMap 缓存、`performance.measure` 逐步骤计时（`pipeline.ts:39-41`）、`benchmark.mjs` 六项总量回归监控（`benchmark.md:3-60`）、懒加载 chunk（`lazy-loading.md`）。瓶颈三：**战斗排练/寻路**——预算 1.5 s / 100 ms、共享朝向路径、缓存场（`battles.md:38-40, 96, 179`）。未解决：无 Web Worker（`lifecycle.ts:43` 仅 PWA SW）；>50k cell 标记为性能告警（`graph-density.ts:26-27`）。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
① **世界替换层面**：在 `GenerationPipeline`/`ErasePipeline` 加步骤（`generation-pipeline.ts`）是最"正"的；② **用户操作层面**：新增/扩展模型类的 `setXxx` 方法（如 `States.setCells` `1617-1641`、`Burgs.setBuilding` `1006-1012`、`Cultures.setExpansionism` `1985-1989`），编辑器只做薄 UI 再 `Layers.draw(...)`（`architecture.md:510-525`）；③ **新交互工具**：照 `ui/map/map-brush.ts` + 一个 controller + 模型 setter + 一个 overlay 层（`renderers/overlays/*` 自清理）实现；④ **新图层**：在 `mapLayers` 数组注册一项（`layers.ts:264-411`），必要时 `ViewportLayers.register`（`viewport-renderer.ts:88-100`）；⑤ **新数据/配置**：把可调参数放进 `options.generation`（请求）或 `options.map`（结果），在 `options-schema.ts` 声明并用 `Options.save()` 持久化（`configuration.md:75-100`）；⑥ **新事件/历史**：`Events.add`/`logAct`（`events.ts:247-258, 427-444`）。切忌绕过模型 setter 直接改 `pack`（会破坏标签/统计/邻居等一致性），或把逻辑写进渲染器（违反只读约束）。

---

## 附：第二轮精读补充（补充锚点与细节）

- **河流补充**（全文精读 `river-generator.ts:330-1082`）：`flowDown`（`331-365`）在并入已有河时按"上游流量更大者为主干"改 `cells.r`/`riverParents`，并把汇流流量累加到 `cells.conf`；湖泊记录 `inlets`/`outlet`/`enteringFlux`（`347-358`）。`defineRivers` 过滤长度 <3 的河（`367-422`，`378`）；`downcutRivers` 只对 `h ≥ 35` 且 `fl>0` 的 cell 下切，`downcut = floor(fl / 上游平均流量)`、上限 `MAX_DOWNCUT = 5`（`424-438`）。`mergeLocked` 保留用户锁定河，生成河若与锁定河重合过半则丢弃、否则截断为支流，并把锁定河流量恢复为不低于保存前且沿程单调（`479-528`）。`alterHeights` 给陆地 cell 加 `t[i]/100 + mean(邻居t)/10000` 以打破平坦区（`543-553`）；`resolveDepressions` 上限来自 `options.generation.resolveDepressionsSteps`（默认 250，`options-model.ts:106`），先迭代抬升洼地，`checkLakeMaxIteration = max×0.85` 后改为抬升湖面/封闭湖，`elevateLakeMaxIteration = max×0.75`，进展为负超 5 次则回滚并 `log.warn`（`556-643`）。`getOffset`：`fluxWidth = min(flux^0.7/500, 1)`、`lengthWidth = pointIndex/200 + LENGTH_PROGRESSION[pointIndex]`、结果 `widthFactor*(lengthWidth+fluxWidth)+startingWidth`（`707-725`）；`getSourceWidth = min(flux^0.9/500, 1)`（`746-748`）；`getWidth = (offset/1.5)^1.8` km（`850-852`）；`getDefaultWidthFactor = 1/(points/10000)^0.25`（`806-808`）；`pickGroup` 按温度/高度/降水给出 frozen/lava/dry/regular（`816-828`）；`getRiverPath` 为左右岸偏移多边形路径（`751-782`）。`setParent` 检查成环（`895-905`）；`create(cellIds)` 手工河最少 2 格、不得重复 cell（`922-958`）。
- **语义命名补充**（全文精读 `toponyms-generator.ts`、`meanings.ts`、`sites.ts`、`corpora.ts`、`names-generator.ts`）：`Sites.read`（`sites.ts:86-147`）读取 tide tags：port 3（有港且海岸）、coast 2（对岸是海）、lake 3、island 2–3（按 `feature.subtype`）、river 3（`fl ≥ 100`）或 stream 3、mouth 4（河口或 `conf`）、mountain 3（h≥62）、hill 3/2（h≥45/35）、plain 2/1、forest 2、marsh 3、desert 3、cold 2、hot 1、ore 3（商品 tags 含 ore/metal/mineral）、good（商品名命中概念）、capital 2、citadel 3、walls 2、temple 3、big/small 2、北/南/东/西 2、nomadic 2，文化类型 `LEANINGS` 将对应 tag ×1.5（`sites.ts:39-47, 143-146`）；`commonness = weight²`（`sites.ts:215-217`）；`pickConcept` 只在 `fits ≥ min` 的候选中按 `fits × weight` 加权抽（`151-157`）。`Meanings.Composition.compose`（`meanings.ts:163-196`）：随机序列由 `seededRandom(`${base.id}|${pattern}|${tokens}|${salt}`)` 派生（`165`）；模板/strictness 从 STRICT→LOOSE→ANY 回退（`167-175`）；长度失败时按 effort 0–3 逐级压缩：换最短布局 → 裁剪词根（keep 3/2/1 音节）→ 去掉 modifier（`183-194`）；`isStub` 判定词根裁后不足 `CLIPPED=2/3` 视为不完整（`198-203`）；`STUTTER` 正则拒绝叠词（`20`）；`fitsBase` 要求每词 ≤ `base.length[1]` 且整名 ≤ 2×（`359-362`）。`Toponyms.burg` 里 `accept` 对同一 meaning 尝试 salt 0/1/2（`717-725`），`burg` 失败最多 `TRIES=12` 次后退化专名（`309-321`）；`state` 优先用首都的 `owner-generic`/`generic-of` 词根（20%）、本族词根（10%）、否则人名/族名（`393-404, 686-714`）；`coinLand` 对过长 land 名重抽至多 `LAND_REDRAWS=3` 并保留最短（`407-437`）；`regrouped` 在 `RENAMES=16` 次盐中选与旧名共享前后缀最多者（`364-383`）；`renamedAfter` 只对被改名地名的派生名且未被手改者同步（`470-499`）；`plainMode` 读取 `options.map.names.mode`（`semantic` → 语义，`chain`/`pick` → 旧式）（`874-878`）。
- **国家补充**（全文精读 `states-generator.ts`）：`defineStateForms`（`877-1023`）：`Theocracy` 条件=中心宗教 `expansion === "state"`，或 10% 且为 Organized/Cult（`935-938`）；`Anarchy` 概率 `0.01 - tier/500`（`939`）；`Monarchy` 基础名单按 tier 取（`895`），并按名基/附庸/邻国数覆写为 Marches/Protectorate/Dominion/Khanate/Tsardom/Shogunate/Caliphate/Emirate/Despotate/Ulus/Horde/Satrapy 等（`951-978`）；`Republic` 单 burg 小国可能改名为首都名并成 `Free City`/`City-state`（`981-989`）；Theocracy 按名基族系出 Diocese/Bishopric/Eparchy/Exarchate/Patriarchate/Imamah/Caliphate（`995-1009`）。`getTribalForm` 按首都 cell 的 `cells.development < TRIBAL_DEVELOPMENT` 改称 Tribe/Chiefdom/Paramount Chiefdom/Tribal Council/Clans Union/Shamanate（`1026-1038`）。`defineAlert` = `clamp(expansionShare × diplomacyRate × neighborsRate, 0.1, 5)`（`1041-1068`）；`defineExpenses` 按政体基线 + 首都首位度/城市占比/规模/alert 调整（`1074-1087`）；`defineCorruption` 按政体基线×专制系数 + 规模 + 多样性（`1090-1096`）；`getDiversities` 单遍统计每国异文化与异信仰人口各计一半（`1110-1124`）；`defineTaxRates` 高斯（`1134-1140`）；`getFullName` 对 17 个"形容词型"称号用 `Adjective + formName`，其余用 `formName of name`（`1142-1168`）。实体编辑：`found` 新国立外交（对宗主国为 Enemy、其余取其 inverse）（`1267-1328`）；`merge` 迁移军团（重编 id）、省份、人口税、关税并写 `annexation` 事件（`1361-1426`）；`setCells` 调 `adjustProvinces` 处理整省换主/被切开时归并或新建省（`1617-1739`）。
- **事件补充**（全文精读 `events.ts`）：`add` 用二分插入按 `Dates.compare(start)` 保持有序（`752-761`），`byId/byParent/lastId` 索引缓存在 `WeakMap<MapEvent[], EventIndex>`（`152-156, 803-817`）；`update` 校验不可改字段（已打过的战斗不可改地点/参战方/结果，`629-630`）、`auto` 标记被用户修改后删除（`650-651`）；`reload` 用于助手直接写数组后重建索引（`276-280`）；`followRelations` 把持续关系与 `states.diplomacy` 同步（新敌对建 war、恢复关系重开当天结束的事件、当日建立又撤销的自动事件直接删掉，`407-417, 525-562`）；`remapStates` 跟随重编号/合并（`291-324`）；`repair` 修复重复 id、战斗 cell、悬挂 parent、已解散军团链接（`353-385`）；`describe/durationOf` 从事件即时生成文本而非存储（`470-493`）。`closeOngoing` 在重新生成外交前结束（带用户工作的）进行中关系（`401-405`）。
- **读档补充**（全文精读 `save.ts`、`load.ts`）：读档支持三种文件形态——FMG 行式文本、base64 编码、gzip 压缩（`load.ts:196-231`）；SVG 行内的 CRLF 被先规范化为 LF 再按 CRLF 切行（`216-220`）；旧于 `0.70.0` 视为 ancient 拒绝、比当前新拒绝、同版本直接加载、落后则迁移（`180-193, 233-252`）；`parseLoadedData` 先 `Dialog.closeAll`、`Options.applyLoaded(settings)`、加载存档内字体（`289-300`）、`undraw()` 清空画布、重建 `grid` 与 `pack`（`305-315`）再还原实体与 typed arrays；最后 `State`/`MapRepair.report`、`Options.persist()`、`registerMap(mapCreatedAt)`（`422-426`）。`save.ts` 还会把临时元素从 SVG 克隆中移除（relief 图标、emblems 子内容、rulers、trade、journeyOverlay、journeyTravel，`save.ts:105-118`）并在克隆上 `restoreOceanVectors`/`restoreFeatureMaskBounds`（`102-103`）。
- **配置补充**（全文精读 `options-model.ts`、`options-schema.ts`）：`persist()` 序列化时剔除 `options.map.viewOnly` 与 `options.app.mode`（`options-model.ts:165-169`）；IndexedDB 读写有 3 秒超时保护（`DB_READ_TIMEOUT = 3000`，`51, 212-225`）；`restore()` 用 `deepMerge(defaults, legacy, stored)` 再 `parseSections(optionsSchema, defaults, source)` 校验并修复（`235-248`）；`randomize()` 每次生成重置 `options.map` 但保留 seed/style/定义集/海岸线/命名模式等（`299-322`），`Pins` 让指定项不被随机（`268-296`）；`applyLoaded` 若缺少 geography.coordinates 则 `Coordinates.calculate()`（`376-380`）；`options.generation` 默认值：`states.limit 18`、`cultures.limit 12`、`religions.limit 6`、`burgs.limit 1000`（=自动）、`provinces.ratio 20`、`resolveDepressionsSteps 250`、`lakeElevationLimit 20`、`growthRate 1`、`sizeVariety 4`（`102-113`）；`options.map.names.mode` 默认 `"semantic"`（`80`）；`app.performance` 默认 `balance`（`120`）。
