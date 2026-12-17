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
- `pack`（`src/types/packed-graph.ts:23-82`）：`cells` 除 `h/t/f` 外有 `r`（河 id）、`fl`（流量）、`conf`（汇流流量）、`s`（适宜度）、`pop`（Float32 人口）、`g`（父 grid cell）、`culture/biome/burg/religion/state/province/good/market/haven/harbor/area/prosperity/development/routes`；`vertices`；实体数组：`rivers, relief, biomes, features, burgs, states, cultures, routes, religions, zones, markers, events, ice, provinces, markets, deals, measurers, addedLabels, journeys, legends`。
- **SoA + typed array** 是内存与性能核心：每 cell 一值、按 `cells.i` 循环下标读写；`Pack.cells.area` 上限截断为 Uint16（`pack-generator.ts:62-64`），`cells.routes` 是稀疏对象 `Record<cell, Record<neighbor, routeId>>`；仅深拷贝用于快照（`MapRestoration.snapshot`）。

### 6.2 关键接口速览（节选字段）

- `Culture`（`cultures-generator.ts:23-49`）：`name,i,base,shield,ancestry?,lock?,code?,center,color?,type,expansionism?,development?,origins?,removed?,cells?,area?,rural?,urban?,note?,tags?`。
- `State`（`states-generator.ts:39-71`）与 `StateFinance`（`77-88`）：见 §5.3。
- `River`（`river-generator.ts:22-43`）、`Burg`（`burgs-generator.ts:36-69`）、`Feature`（`features-generator.ts:17-47`）。
- `Biome`（`biomes-generator.ts:7-18`）：`i,name,color,habitability,development,iconsDensity,icons,cost,removed?,note?`。
- `Meaning`/`Named`（`src/types/names.ts:24` 起；`toponyms-generator.ts:318` 产出 `withAfter(...)`；语义见 §5.9）。
- `Route`（`routes-generator.ts:185-217`）：`i, feature, cells[], points[x,y,cell][], group, name, length, …`；`RoutePoint = [x, y, cellId]`（`183`）。
- `MapEvent`（§5.8）。`Zone`（`zones-generator.ts:17-27`）：`i,name,type,cells[],color,hidden?,impassable?,note?,tags?`。

### 6.3 枚举与常量

- 文化类型 7 种（`src/data/culture-types.ts:1`）：Generic/Hunting/Highland/River/Lake/Naval/Nomadic。
- 宗教类型：Folk/Organized/Cult/Heresy；关系：Ally/Friendly/Neutral/Suspicion/Rival/Enemy/Vassal/Suzerain/Unknown/`x`（`src/data/diplomacy.ts` 的 `RELATIONS` 与 `getInverseRelation`）。
- 特征子类型固定集（`features-generator.ts:57-61`）：湖 6、岛 4、洋 3；`NON_NAVIGABLE_LAKE_SUBTYPES = {dry,frozen,lava}`（`61`）。
- 高度阈值：海平面 20、丘陵 44/50、山地 67/70/71（各处，如 `states-generator.ts:436-439`、`sites.ts:26`、`relief-generator.ts:72-88`）。
- 商品/事件/交易 kind、军队单位（`types/military.ts`）、图层 id（`layers.ts:409`）。

### 6.4 一致性、修复与迁移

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

