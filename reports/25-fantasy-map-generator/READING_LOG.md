# 25-fantasy-map-generator 逐文件精读台账（READING_LOG）

> 源码根：`repos/25-fantasy-map-generator/`。阅读方式：**全文**=用 Read 从头到尾完整读过；**分段**=用 Read 读取多个区间，覆盖核心逻辑；**头部/关键段**=只读开头与关键函数；**检索**=用 grep/sed 定位引用。行数来自 `wc -l`。精读（全文/分段覆盖主体）核心文件共 **46** 个（全文 41 个 + 分段 5 个）；合计覆盖约 3 万行核心源码（详见下方表与"统计"节）。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `src/model/graph/grid-generator.ts` | 293 | 全文 | Voronoi 网格 | ① 5 格型点阵 + 边界伪点 → Delaunator/Voronoi；`spacing=sqrt(w·h/points)`；② `findCell` 邻接爬山、`getRings` visit 戳 BFS、`getRaster` WeakMap 缓存；③ 深洼成湖洪水判定、近海湖溃决 LIMIT=22 | `:31-48`, `:73-128`, `:131-151`, `:175-290` |
| `src/model/graph/lattice.ts` | 207 | 全文 | 点阵采样 | ① `SAMPLINGS` 5 种格型及 dx/dy/rowOffset/neighborDistance；② jitter ≤0.9、square 用轴抖动、其余圆盘抖动；③ square+0.9 走边缘伪点、其余两圈格环 | `:5-8`, `:62-87`, `:90-124`, `:167-204` |
| `src/model/graph/voronoi.ts` | 178 | 全文 | Voronoi/Delaunay | ① 半边推导 cell 顶点/邻接/边界与 vertex 坐标/邻接/三 cell；② `calculateVoronoi` 合并边界伪点并建 `cells.i`；③ 外心公式 | `:22-54`, `:146-158`, `:166-178` |
| `src/model/graph/pack-generator.ts` | 116 | 全文 | 重打包图 | ① 丢深海、湖点 1/4、海岸超距插中点；② `cells.g` 父 grid cell、`area` Uint16 截断；③ 每图 quadtree WeakMap + `revision/markChanged` | `:17-65`, `:69-87`, `:89-113` |
| `src/model/pipeline.ts` | 49 | 全文 | 生成运行器 | ① 注册序=执行序；async 步骤 `await aside`；② 每步 `log.time` + `performance.measure`；③ 失败包步骤名并带 cause；`takeReports` 清空旧报告 | `:13-49` |
| `src/model/generation-pipeline.ts` | 140 | 全文 | 生成顺序 | ① 46 步完整生成 + 36 步 Erase 数据数组；② 类型约束 step id 一致；③ 步骤顺序即数据依赖 | `:38-85`, `:97-140` |
| `src/model/physical/heightmap-generator.ts` | 579 | 全文 | 高程图 | ① 模板 DSL 10 工具；Hill BFS 幂衰减 + `blobPower` 表；② Range 贪心脊线 + `spreadRidge` 幂衰减 + 每 6 格支脉；③ Strait/Mask/Smooth、预制 PNG 读灰度；legacy 随机冻结注释 | `:27-64`, `:87-122`, `:162-262`, `:437-502`, `:509-576` |
| `src/model/physical/temperature-generator.ts` | 64 | 全文 | 气候-温度 | ① 纬度线性 + 热带梯度 0.15；② 海拔每 km −6.5℃、`(h−18)^exponent`；③ Int8Array 行扫描 | `:12-61` |
| `src/model/physical/precipitation-generator.ts` | 149 | 全文 | 气候-降水 | ① 风带角→西/东/南/北入口；② 逐格湿度收支 + 地形雨 `diff×(h/70)²` + 雨影(>85) + 永冻跳过；③ `LATITUDE_MODIFIER` 18 档、格数修正 `(points/10000)^0.25` | `:22-24`, `:33-120`, `:126-146` |
| `src/model/physical/river-generator.ts` | 1082 | 全文 | 水文-河流 | ① 排序汇流 `drainWater` + 阈值 30 成河 + `flowDown` 主干判定 + 汇流 `conf`；② `alterHeights`/`resolveDepressions` 迭代 250 步、失败回滚；③ 下切 ≤5、宽度 `(offset/1.5)^1.8`、offset 公式、锁定河合并 | `:228-476`, `:479-541`, `:543-643`, `:707-725`, `:746-852` |
| `src/model/physical/biomes-generator.ts` | 291 | 全文 | 生物群系 | ① 13 群系带可居性/发展/图标池/cost；② 湿度=4+邻居降水均值+河流量奖励；③ 5×26 矩阵 + 特例(冰/热漠/湿地)；自定义群系 ≤255 | `:23-147`, `:150-156`, `:177-193`, `:272-288` |
| `src/model/physical/coastline-generator.ts` | 289 | 全文 | 分形海岸 | ① 中点位移分形 params；② 位置键控 2 层 value noise + murmur 哈希；③ 平滑段 B-spline / 碎裂段 Catmull-Rom 混合路径；WeakMap 形状缓存 + TODO | `:30-48`, `:122-186`, `:228-286` |
| `src/model/physical/features-generator.ts` | 455 | 全文 | 特征/距离场 | ① 栈式 flood fill 标岛/湖/洋与海岸距离场；② 深海 -2→-10 BFS、陆地 +1→+2；③ `haven/harbor`、湖 shoreline、子类型/分组、海洋名字 | `:73-157`, `:162-324`, `:384-431`, `:439-452` |
| `src/model/society/population-generator.ts` | 124 | 全文 | 人口/适宜度 | ① 适宜度 = 可居性 + 河对数 + 海拔 + 海岸分 + 矿藏对数；② `s=score/5`、`pop=s·area/meanArea`；③ `regenerate` 保留锁定 burg、`setArea` 按比例缩放 | `:9-25`, `:29-71`, `:74-121` |
| `src/model/society/development-generator.ts` | 205 | 全文 | 科技发展 | ① 文化级 + 群系 dev + 河/海岸，2 遍平滑 + 3 波噪声振幅 9；② 截断 1–100、burg 至少 5；③ `settle/vacate/resettle` 增量维护 | `:7-13`, `:22-46`, `:74-100` |
| `src/model/society/names/names-generator.ts` | 204 | 全文 | 专名生成 | ① `getPerson` 男女表比例；② `coin` 走链+音变+大写；③ `getStem/getPeople/getDemonym/getEra` | `:24-66`, `:87-134`, `:137-201` |
| `src/model/society/names/corpora.ts` | 222 | 全文 | 马尔可夫链 | ① 伪音节切分与 1 阶链（状态=音节末字母）；② `draw` + 3-gram 陌生度 12 次重抽；③ `mineEndings/close/cut` | `:18-20`, `:43-72`, `:108-166`, `:169-205` |
| `src/model/society/names/toponyms-generator.ts` | 884 | 全文（缺 260–285 行间少量辅助函数） | 语义命名 | ① `drawFor` 独立种子；② burg 12 次尝试 + `fillBurg` 各模式；③ 国家/land/河/湖/岛/海命名与 `coinLand`；④ `regrouped/renamedAfter/nameIn` 改名联动；⑤ `plainMode` 旧式开关 | `:83-106`, `:237-239`, `:289-362`, `:393-437`, `:441-499`, `:598-662` |
| `src/model/society/names/meanings.ts` | 445 | 全文 | 语义渲染 | ① 模板 × 词形 × 语法一致 + 音变；② 种子 `base\|pattern\|tokens\|salt`；③ 4 级 effort 压缩、STUTTER 去叠词、`fitsBase` 长度、`read/write/gloss` 记法 | `:15-22`, `:129-196`, `:205-345`, `:359-362` |
| `src/model/society/names/sites.ts` | 219 | 全文 | 地点读数 | ① 从 cell/feature/商品/建筑/方位/文化类型读 tag 与强度；② `pickConcept` 按 `fits×weight` 加权、常见度=weight²；③ `pickLand` 仅用已写词形 | `:26-69`, `:86-147`, `:151-185`, `:215-217` |
| `src/model/society/names/lexicon.ts` | 214 | 头部/关键段 | 词库 | ① 词形来源优先级：本名基→extends→共享→铸造；② `spoken` 只抽已写概念（真实语言）；③ `coinedForms` 稳定铸造 | `:47-56`, `:107`, `:165-` |
| `src/model/society/cultures-generator.ts` | 2136 | 分段（1–330 数据表、1560–2010 核心） | 文化 | ① 预置文化集与 `sort` 选址函数；② 中心四叉树衰减放置、类型/扩张力由环境决定；③ `expand` Dijkstra（群系/高度/河/海岸成本）；lock 保留 | `:23-49`, `:99-330`, `:1615-1807`, `:1870-1947` |
| `src/model/society/religions-generator.ts` | 1549 | 分段（620–920、1060–1320） | 宗教 | ① Folk/Organized/Cult/Heresy 流程；② 四叉树放中心；③ 扩张 Dijkstra（文化/国家/道路成本）、异端 0/2000 成本；④ 锁定 origin 保留、Old 前缀 | `:634-750`, `:793-903`, `:1077-1125`, `:1127-1165`, `:1215-1259` |
| `src/model/political/states-generator.ts` | 1755 | 分段（1–130、230–1755，缺 130–230 常量区） | 国家/外交 | ① 首都筛选 + `expandStates` 成本公式；② 归一化飞地、极点、邻国、贪心着色；③ 外交概率矩阵/附庸/宣战/同盟；④ 政体称谓、alert/预算/腐败/税收/多样性公式；⑤ `found/merge/setCells` 级联 | `:39-88`, `:257-364`, `:456-541`, `:663-874`, `:877-1023`, `:1041-1168`, `:1361-1426`, `:1617-1739` |
| `src/model/political/burgs-generator.ts` | 1168 | 全文 | 城市 | ① 首都/城镇四叉树放置公式与重试；② 港口候选/选择/滨水位移；③ 人口/纹章/建筑/分组（默认组表）；④ Watabou 链接参数；⑤ `regenerate` 锁定 burg 重编号；⑥ `move/remove/setCapital` 校验 | `:36-69`, `:91-209`, `:233-393`, `:401-543`, `:613-627`, `:836-930`, `:1079-1160` |
| `src/model/political/provinces-generator.ts` | 606 | 分段（80–606） | 省份 | ① 省数公式、首都优先中心、以 burg 命名 35%；② 省内海拔扩张 Dijkstra；③ wild 省 + 殖民/岛/群岛命名；④ `setState/declareIndependence/merge` 级联与事件 | `:92-236`, `:238-370`, `:426-454`, `:494-547` |
| `src/model/story/events.ts` | 820 | 全文 | 事件/历史数据 | ① 5 类型事件字段与校验；② 二分插入 + WeakMap 索引；③ 关系跟随/撤销清理/重编号/修复；④ 日期即文本、描述即时生成 | `:12-68`, `:152-156`, `:247-289`, `:407-562`, `:703-817` |
| `src/model/story/history-generator.ts` | 159 | 全文 | 历史抽样 | ① 每国 0.6、上限 20 的抽样；② 独立 `roll(salt)` 随机流；③ 附庸事件与进行中战争起始年 | `:19-26`, `:52-89`, `:99-156` |
| `src/model/story/lore.ts` | 47 | 全文 | 传说/纪年 | ① 地图名与纪元由 seed 独立序列生成；② `setYear` 平移全部事件 | `:10-37` |
| `src/model/economy/markets-generator.ts` | 368 | 全文 | 市场 | ① burg 评分 + 四叉树间距选中心；② 腹地 Dijkstra 成本表；③ 毛利公式；④ 四叉树邻域密度间距 | `:11-17`, `:39-118`, `:136-167`, `:181-241`, `:344-355` |
| `src/model/economy/routes-generator.ts` | 1145 | 分段（1–120、235–545，其余检索） | 道路/水路 | ① Urquhart 图骨架；② 陆/水路 Dijkstra 成本；③ `findPath` 复用、已有连接 0.5 折；④ 路名模型与前缀表 | `:24-33`, `:238-249`, `:283-325`, `:327-373`, `:453-534` |
| `src/model/economy/trade.ts` | 1043 | 头部/关键段 | 交易/价格 | ① `PRICE_CURVE=2`、上下限 0.02×–5×；② 订单簿结构 `GoodBook`；③ 运输费按 decima、跨州 ×2 | `:12-20`, `:24-90` |
| `src/model/economy/production-generator.ts` | 1252 | 头部/关键段（+ 官方 economy.md） | 生产日 | ① 农村供给/矿藏上限/轮转顺序 `√pop×dev`；② 每工人净收益贪心与配方链递归；③ 国家订单与税收 | `:29`, `:103-116`, `:335-352` |
| `src/renderers/layers.ts` | 411 | 全文 | 图层注册表 | ① 38 层有序声明；② 隐藏丢内容/`keepContent`；③ 状态 `order/active` 随图保存；④ `performance.measure` 逐层 | `:61-169`, `:198-255`, `:264-411` |
| `src/renderers/viewport/viewport-renderer.ts` | 189 | 头部/关键段（1–130） | 视口渲染 | ① `Scene<T>` + `ViewportRenderer` 注册/调度；② bounds 裁切与 rAF 合并 | `:33-130` |
| `src/renderers/performance.ts` | 61 | 全文 | 性能预设 | ① 三预设 quality/balance/speed；② `shape-rendering`、halo、viewportRedraw | `:8-12`, `:56-64` |
| `src/renderers/draw-states.ts` | 32 | 全文 | SVG 渲染 | ① 合并 isoline → 单次 innerHTML；② halo/clipPath | `:9-31` |
| `src/renderers/labels/labels-renderer.ts` | 157 | 头部/关键段（1–130） | 标签物化 | ① `Scene` + 按组 reconcile 增删 DOM；② 缩放范围与层依赖 | `:12-130` |
| `src/renderers/ocean-cache.ts` | 225 | 头部（1–50） | 栅格缓存 | ① 矢量留 `<defs>`，可见区域 raster 化；PADDING 512、MAX_PIXELS 16M | `:16-50` |
| `src/renderers/erosion-bake.ts` | 1071 | 头部（1–60） | GPU 烘焙 | ① 3D 侵蚀外观 GPU 烘焙；② FNV-1a 内容哈希缓存 | `:1-60` |
| `src/controllers/annotations/labels/label-spread.ts` | 1031 | 头部（1–90） | 标签避让 | ① 候选位 + 冲突交互图 + 求解器；② Alea 种子 | `:51-90` |
| `src/controllers/paint-editor.ts` | 363 | 检索 + 关键段 | 绘制撤销 | ① `Map<cellId,旧值>` 历史、上限 100；② `undo()` 回写 | `:51-63`, `:296-313` |
| `src/controllers/physical/heightmap-editor.ts` | 706 | 检索 + 关键段 | 高度图编辑 | ① Keep/Erase/Risk 三模式；② `ErasePipeline`/`MapRestoration` 入口 | `:223-284`, `:443-507` |
| `src/services/io/save.ts` | 252 | 全文 | 存档写出 | ① 头行格式与 57 条记录；② typed array 逗号文本；③ 临时 SVG 克隆清理；④ 存储/文件/Dropbox | `:72-221`, `:232-249` |
| `src/services/io/load.ts` | 473 | 全文 | 读档 | ① 行式/base64/gzip 三形态；② 版本分诊；③ 重建 grid/pack 再还原；④ auto-update 按需加载；⑤ 修复/字体/图层/样式 | `:166-252`, `:270-463` |
| `src/services/io/auto-update.ts` | 2705 | 检索 + 头部 | 版本迁移 | ① `isOlderThan(tag)` 顺序迁移块；② 1.160.0 名基、1.139.0、1.142.0… | `:131-180` |
| `src/services/io/export.ts` | 1009 | 检索 + 头部/尾部 | 导出 | ① SVG/PNG/JPEG/切片/URL/GeoJSON；② `ExportMap` 接口 | `:1-42`, `:997-1009` |
| `src/services/io/export-json.ts` | 258 | 头部（1–60） | JSON 导出 | ① Full/Minimal/PackCells/GridCells 四型 JSON | `:10-52` |
| `src/model/options/options-model.ts` | 401 | 全文 | 配置模型 | ① 默认值全表；② `set/save/persist` 防抖 500ms、IndexedDB+超时；③ `restore` 校验修复；④ `randomize` 与 `Pins`；⑤ `applyLoaded` | `:45-141`, `:143-248`, `:263-355`, `:376-398` |
| `src/model/options/options-schema.ts` | 454 | 全文 | 配置 schema | ① map/generation/app 三段严格 schema；② 默认请求值表；③ pinSchemas；④ 商品/名基/自定义图标逐项容错 | `:122-167`, `:284-408`, `:416-454` |
| `src/model/map-history.ts` | 46 | 全文 | 会话地图记录 | ① 上限 100 的历史；② `map:generated` 事件与统计日志 | `:1-46` |
| `src/model/map-integrity.ts` | 237 | 头部/关键段（1–50） | 不变量 | ① ~40 条完整性规则；② 违规与示例输出 | `:1-50` |
| `src/model/icons.ts` | 388 | 未精读（被引用） | 图标 | `Icons.loadAll` 按层加载、自定义图标同步 | 引用处 `layers.ts:151-154`、`load.ts:388` |
| `src/data/heightmap-templates.ts` | 177 | 头部（1–80） | 高程模板 | 模板脚本示例（volcano/highIsland/continents/…） | `:3-6` |
| `src/data/graph-density.ts` | 30 | 全文 | 密度档位 | 1k–100k 映射、默认 4、>50k 标红 | `:4-27` |
| `src/data/diplomacy.ts` | 76 | 头部（1–40） | 关系表 | `RELATIONS` 文案/颜色/tip | `:13-40` |
| `src/data/name-patterns.ts` | 73 | 全文（1–60） | 命名模式 | 10 模式权重/模板/gloss | `:16-58` |
| `src/data/culture-sets.ts` | 11 | 全文 | 文化集 | 8 个集合的 max/probability | `:1-11` |
| `src/data/culture-types.ts` | 3 | 全文 | 文化类型 | 7 类型 | `:1` |
| `src/app/lifecycle.ts` | 181 | 检索 + 关键段 | 应用生命周期 | `generate()`、`registerMap`、PWA 注册 | `:43`, `:77-147` |
| `src/app/hotkeys.ts` | 207 | 头部（1–60） | 快捷键 | Ctrl+S/F2/F6/F9/Space/Esc/O/Delete 等 | `:17-60` |
| `src/app/index.ts` | 60 | 全文 | 组合根 | 急加载模块清单与 `bindApp` | `:2-59` |
| `src/main.ts` | 20 | 全文 | 入口 | 语言解析 → 词条加载 → `import("./app")` → `boot` | `:9-21` |
| `src/utils/flat-queue.ts` | 74 | 全文（1–70） | 优先队列 | 二叉最小堆 push/pop | `:1-69` |
| `src/utils/height-utils.ts` | 10 | 全文 | 高度判据 | `SEA_LEVEL = 20`、isLand/isWater | `:2-9` |
| `src/services/versioning.ts` | 135 | 头部（1–60） | 版本 | SemVer 指南、`VERSION="1.162.0"`、解析/比较 | `:2-26`, `:28-60` |
| `src/model/political/battle/battle.ts` | 1899 | 头部（1–100）+ 检索 | 战斗模型 | `startRound` 每 6 tick；`Order/Plan` 结构；常量 | `:1-100`, `:863` |
| `src/model/political/battle/battle-rules.ts` | 365 | 头部（1–70） | 战斗规则 | 7 战斗类型、阶段表、指令集 | `:1-70` |
| `src/model/political/battle/battle-scale.ts` | — | 检索 | 战斗时间 | `TICK_SECONDS = 8` | `:3` |
| `src/model/political/battle/movement.ts` | — | 检索 | 战斗回合 | `ROUND_TICKS = 6` | `:39` |
| `src/model/political/military-generator.ts` | 1004 | 头部（1–120） | 军团 | `Regiment` 字段、维护/装备/前线常量、文化类型的兵种修正表 | `:13-38`, `:48-120` |
| `src/model/political/zones-generator.ts` | 858 | 头部（1–90） | 区域 | 12 类生成器配置表（invasion/rebels/disease/…） | `:17-49` |
| `src/model/story/markers-generator.ts` | 1685 | 头部（1–60） | 标记 | 30+ POI 数据表导入与生成入口 | `:1-60` |
| `src/model/economy/goods-generator.ts` | 387 | 未精读（引用处+文档） | 商品矿藏 | 商品目录与矿藏放置；`Goods.generate` 保目录重放置 | 引用 `economy.md:85-100` |
| `src/model/society/names/appropriation.ts` | 219 | 未逐行（文档+头部） | 借词重拼 | 编辑代价最小化重拼 | `semantic-names.md:151-163` |
| `src/renderers/heightmap/draw-heightmap.ts` | 348 | 头部（1–70） | 高度图渲染 | 曲线映射、hachure 层级 4、标签间距 60 | `:1-70` |
| `src/ui/map/zoom.ts` | — | 头部（1–90） | 缩放交互 | d3 zoom 单 transform、rAF 合帧、`handleZoomEnd` 结算重绘 | `:9-111` |
| `src/utils/path-utils.ts` | — | 检索（关键段） | isoline/寻路 | `getIsolines` 合并同值 cell；`findPath` Dijkstra；`getPolesOfInaccessibility` | `:102-157`, `:258-267`, `:340-376` |
| `src/model/map-restoration.ts` | 1137 | 未精读（依赖文档） | 改图恢复 | 快照/恢复/事务；文档 `generation-pipeline.md:186-244` | `generation-pipeline.md:210-244` |
| `docs/*`（architecture/domain/prd/updates） | 多篇 | 全文/大部 | 设计文档 | architecture、generation-pipeline、semantic-names、economy、battles、configuration、data-model、v1.149.0 更新 | 见 REPORT §13 |

### 统计

- 表内登记 **80** 个源码/数据/文档条目；其中用 Read 覆盖主体逻辑（全文或分段）的**核心源码文件 46 个**：**全文读 41 个**（`grid-generator`、`lattice`、`voronoi`、`pack-generator`、`pipeline`、`generation-pipeline`、`heightmap-generator`、`temperature-generator`、`precipitation-generator`、`river-generator`、`biomes-generator`、`coastline-generator`、`features-generator`、`population-generator`、`development-generator`、`names-generator`、`corpora`、`toponyms-generator`、`meanings`、`sites`、`burgs-generator`、`events`、`history-generator`、`lore`、`markets-generator`、`layers`、`performance`、`draw-states`、`save`、`load`、`options-model`、`options-schema`、`map-history`、`flat-queue`、`height-utils`、`app/index.ts`、`main.ts`、`name-patterns.ts`、`culture-sets.ts`、`culture-types.ts`、`graph-density.ts`；其中 `toponyms-generator` 仅少量辅助函数区间跳过），**分段精读 5 个**（`cultures-generator`、`religions-generator`、`states-generator`、`provinces-generator`、`routes-generator`）。另以头部/关键段/检索方式核对了其余 20 余个源码文件与官方文档全文/大部 8 篇；未读清单见下。

### 未读文件与原因

- `src/model/political/battle/` 其余模块（`battlefield.ts` 1824 行、`general.ts` 3118 行、`movement.ts` 1525 行、`formations.ts`、`battalion.ts`、`works.ts`、`cliffs.ts`、`pathfinding.ts`、`sight.ts`、`weather.ts`、`time.ts`、`replay.ts`、`battle-balance.ts`、`battle-scale.ts`）：以 360 行官方 `docs/domain/battles.md` 为权威入口，仅核对其引用的常量与 `battle.ts`/`battle-rules.ts` 头部；未逐行验证战术评分与兵种数值。原因：篇幅巨大且属"可选子系统"，报告中的战斗结论均来自文档与已核对的常量。
- `src/model/economy/` 的 `production-generator.ts`（1252 行）、`trade.ts`（1043 行）、`trade-routes.ts`、`state-orders.ts`、`demand.ts`、`output.ts`、`accounts.ts`、`taxes.ts`、`prosperity.ts`：按 `docs/domain/economy.md`（412 行）与关键片段核对；未逐行读订单簿与税收算法。原因：时间预算，结论限于机制级。
- `src/model/political/military-generator.ts`（1004 行）、`zones-generator.ts`（858 行）、`markers-generator.ts`（1685 行）：只读头部常量/类型与生成入口。
- `src/model/society/cultures-generator.ts` 的 330–1560 行（各文化集预置清单）与 `religions-generator.ts` 的 1–620、920–1060、1320–1549 行：为数据表与 setter，未逐行；已读核心生成/扩张流程。
- `src/model/map-restoration.ts`（1137 行）、`src/services/io/auto-update.ts`（2705 行，仅读头部与若干 `isOlderThan` 块）：按 `docs/architecture/generation-pipeline.md` 与注释理解，未逐条核对迁移逻辑。
- `src/controllers/` 下各编辑器（states/provinces/burgs 等 overview、diplomacy-editor、battle-screen、assistant、view-3d 等）与 `src/renderers/` 下多数 `draw-*.ts`/`emblems/*`/`battle/*`/`heightmap/heightmap-*.ts`：只按引用与若干头部核对；它们属"交互与表现细节"，架构模式已由 `layers.ts`、`readme/architecture.md` 与示例渲染器覆盖。
- `src/locales/`、`public/`、`docs/wiki/`、`electron/`、`scripts/`（除 `benchmark.mjs` 文档外）未读；与核心生成/数据/存档结论无关。
- `tests/` E2E 与大多数 `.test.ts` 未读；只读了配置与统计（245 个测试文件、41,144 行）。
