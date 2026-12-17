# 25-fantasy-map-generator 精华提炼卡（ESSENCE）

> 项目：Azgaar's Fantasy Map Generator（commit `65c74ff`，v1.162.0）。每条按"机制（带锚点）→ 设计洞察 → 可迁移模式 → 适用边界与代价 → 对自研 WorldBox-like 落点"组织。锚点均在 `repos/25-fantasy-map-generator/` 下。

---

### 精华 1：两级 Voronoi 图（grid → pack）

- **机制**：先在与格型对齐的点阵上（5 种采样：`square/hexPointy/hexFlat/diamond/triangle`，`src/model/graph/lattice.ts:5, 90-124`，默认 square+jitter 0.9）用 Delaunator 建原始 Voronoi（`src/model/graph/voronoi.ts:22-178`），再由 `Pack.generate()` 丢掉深海点、只保留 1/4 湖点，并对海岸相邻格间隔过大的边插中点，重新做一次 Voronoi 得到 `pack`（`src/model/graph/pack-generator.ts:17-65`）。`pack.cells.g` 记录每个 pack cell 的父 grid cell，用来回查 `grid.cells.temp/prec` 与原始地块（`pack-generator.ts:60`；`packed-graph.ts:39`）。`spacing = sqrt(width×height/cellsDesired)` 使每格面积相等（`grid-generator.ts:171-173`）。
- **设计洞察**：世界是"一次性生成的静态地图"，算力应花在陆地与海岸；深海不需要细粒度。`grid` 保留规整行列（温度/降水用行扫描，`temperature-generator.ts:47-58`、`precipitation-generator.ts:99-117`），`pack` 专供社会/政治/经济查询；两图职责清晰。所有 cell 级数据为平行 typed arrays（SoA），30+ 个字段（`packed-graph.ts:23-53`）。
- **可迁移模式**：
  ```
  Grid = Lattice.placePoints(settings) -> Voronoi(points + boundary)
  Pack = repack(Grid):
      keep p if height >= SEA_LEVEL and not deep lake
      if coastal(p): for same-type neighbor e (p<e): if dist>splitDistance: insert midpoint
      Voronoi(packPoints + boundary)
      cells.g = parent grid cell; cells.area = polygonArea(cell)
  ```
- **边界与代价**：`pack` 重建后所有 pack cell id 失效，任何存 cell id 的系统都必须重建或做 `MapRestoration`（`map-restoration.ts`；`generation-pipeline.md:181-244`）。`cells.area` 用 `Uint16Array` 截断（`pack-generator.ts:62-64`）。`cells.routes` 为稀疏嵌套对象（`packed-graph.ts:52`），与 typed array 风格不一致。
- **自研落点**：WorldBox-like 若用多边形世界，直接采用"规整采样图 + 重打包图"双图；全局 `cellId` 只在 pack 内有效，把重建视作事务，配快照/恢复或稳定实体 id。移动端/小图可只用一张图，但保留 SoA + 邻接数组结构。

---

### 精华 2：声明式生成管线（注册顺序 = 执行顺序 = 依赖顺序）

- **机制**：`Pipeline` 是 50 行的通用运行器，按数组顺序 `run`，支持 async 步骤、逐步 `log.time` + `performance.measure`、错误包装带步骤名、结束统一展示 `report()`（`src/model/pipeline.ts:13-49`）。46 步完整生成与 36 步 Erase 管线各是一个 `as const` 数据数组（`src/model/generation-pipeline.ts:38-140`）。`generate()` 只做种子、尺寸、随机化、运行、注册（`src/app/lifecycle.ts:77-147`）。
- **设计洞察**：生成器几乎全部通过 `grid`/`pack` 全局通信，"执行顺序就是依赖图"（`docs/architecture/generation-pipeline.md:5-8`），因此把顺序显式化、声明化能显著降低理解与维护成本；作者也诚实记录没有依赖图的原因——真实序列一直是直线（`generation-pipeline.md:51-53`）。
- **可迁移模式**：步骤对象 `{ id, run(ctx) }`；上下文传参而非闭包状态（`GenerationContext`/`EraseContext`）；每步随机数隔离；时间线与失败定位自动记录。
- **边界与代价**：两条清单靠手同步（`generation-pipeline.md:167-169`）；Keep/Risk/Resample 三条重建路径尚未纳入管线（`181-208`），是新增步骤时的静默漂移点，作者用 Checklist + `MapRestoration` 场景测试兜底（`252-268`）。
- **自研落点**：把生成步骤做成数据清单与 Checklist；最好让 Erase/Resample 成为同一清单的子集（以 `context` 标记跳过步骤），避免双维护。

---

### 精华 3：FlatQueue 边际成本扩张（文化/国家/省份/宗教/市场共用）

- **机制**：`FlatQueue<T>` 是二叉最小堆（`src/utils/flat-queue.ts:1-69`）。四类区域生成都是：中心入队（优先级 0）→ 弹出最低代价 cell → 对每个邻居计算 `cellCost` → `total = p + 10 + cellCost / expansionism` → 超预算剪枝 → 更优则入队并写归属数组。差异只在成本函数与预算：
  - 文化：`(biomeCost + biomeChange(20) + heightCost + riverCost + typeCost)/expansionism`，预算 `cells×0.6×growthRate`（`cultures-generator.ts:1870-1947`）。
  - 国家：`10 + max(文化罚 + 人口罚 + 群系 + 高度 + 河 + 海岸类型, 0)/expansionism`，异文化 +100、无人口 5000、海 1000、山 2200，预算 `cells/2×density×growthRate`（`states-generator.ts:456-522, 424-441`）。
  - 省份：仅在国境内，按海拔 10/30/100，预算 `gauss(20,5,5,100)×ratio^0.5×density`（`provinces-generator.ts:186-215, 118-121`）。
  - 宗教：文化/国家错配各 +10，`passageCost` 取群系 cost 或道路折扣（roads→1、其它路→cost/3），预算 `cells/20×density×growthRate`（`religions-generator.ts:1077-1125, 1215-1222`）。
  - 市场腹地：基础 10、水 +50、跨岛 +100、异国 +200、敌国边境 +1000（`markets-generator.ts:181-241`）。
- **设计洞察**：一套算法 + 每类一张"代价表"就得到可解释、可调参、有预算约束的领土。`expansionism` 作为除数统一放大/缩小版图。归一化后处理消除飞地（`states-generator.ts:524-541`；`provinces-generator.ts:217-236`）。
- **可迁移模式**：统一 `grow(seeds, cost(cell→next), budget, lockMask)`；成本写成纯函数表；归属写进 SoA 数组；扩张后做形态归一。
- **边界与代价**：只有"从中心向外"的贪心生长，没有国家间竞争同一格的策略博弈（先到先得 + 成本），也没有多中心对抗；省/国边界会因 `trade` 等下游步依赖而需要重算链。
- **自研落点**：WorldBox-like 的物种/文化/国家迁徙、领土扩张、宗教传播、资源圈可直接复用同一框架，并为每个系统写"成本表 + 预算 + 锁定"。

---

### 精华 4：语义命名两步法（Meaning × NameBase）与马尔可夫链

- **机制**：先决定"名字说什么"（`Meaning = {pattern, tokens, origin, salt?, own?, after?, gloss?}`，10 种模式见 `src/data/name-patterns.ts:16-58`）；`Sites.read` 把地图事实变成带强度的 tag（`sites.ts:86-147`），按 `fits × commonness(weight²)` 抽概念（`sites.ts:151-185, 215-217`）；`Toponyms.burg` 最多 12 次尝试，失败退化为专名（`toponyms-generator.ts:289-322`）。渲染由 `Meanings.Composition` 完成：模板 + 词形/语法一致 + 音变规则 + 逐级压缩（`meanings.ts:163-196`），随机序列由 `base|pattern|tokens|salt` 播种（`meanings.ts:165`），同一 meaning+base 永远同名。名基（81 个文件、~78 种语言/幻想语）含真实地名、词库、模板、音变规则与统计权重（`src/data/name-bases/english.ts:3-15`；`docs/domain/semantic-names.md:176`）；没有写词形的概念由 `Lexicon` 从马尔可夫链铸造（`lexicon.ts:47-56, 165-`）。专名（人名/水名/族名）走 `Names` + `Corpora`（伪音节 1 阶马尔可夫链 + 3-gram 陌生度重抽，`corpora.ts:43-72, 108-166`）。跨文化改名用 `Appropriation.adapt` 按编辑代价找最像本土词的重拼（`appropriation.ts`；`semantic-names.md:151-163`）。
- **设计洞察**：把"语义"与"语言表面"解耦，使名字可解释（gloss）、可翻译、可按文化切换、可安全重命名；"命名不扰动其他生成步骤"通过独立种子实现（`semantic-names.md:379-382`）。
- **可迁移模式**：`Meaning(pattern, tokens, origin)` + `render(meaning, base)` 纯函数；`Sites` 标签→概念加权；模板与词形按位置/语法约束组合；salt 重掷解决冲突；`drawFor(seed, type, id, roll)` 隔离。
- **边界与代价**：需要为每种语言写词库与统计（英语/鲁塞尼亚语/德/法/荷/北欧按历史统计，其余写高频真实词 + 铸造），前期数据成本高；10 种固定模式限制了不可归类的命名法（`semantic-names.md:278`）。渲染要处理语法一致、词根裁剪、叠词，复杂度集中在 `meanings.ts`（445 行）。
- **自研落点**：哪怕不做多语言，也采用"Meaning + 模板"两步法；只需 1–2 个词库即可让地名/人名/文明名稳定、可解释、改文化可重说。用 `commonness = weight²` 复现真实地名的长尾分布。

---

### 精华 5：锁定（lock）+ 局部 regenerate + 快照恢复（MapRestoration）

- **机制**：绝大多数实体有 `lock?: boolean`（`states-generator.ts:50`、`burgs-generator.ts:46`、`cultures-generator.ts:29`、`river-generator.ts:42`、`provinces-generator.ts` 等），生成器跳过锁定实体或保留其单元格（`cultures-generator.ts:1879-1894`、`states-generator.ts:469-484`、`religions-generator.ts:1105`）。改图编辑器有 Keep/Erase/Risk 三模式（`heightmap-editor.ts:452-454`）；重建图时 `MapRestoration.snapshot()/transition()` 按"位置"找回 cell、按"共享 cell 最大重叠"匹配特征、按实体规则保首都/中心/路径/标签/浮雕/经济（`docs/architecture/generation-pipeline.md:210-244`；`map-restoration.ts` 1137 行），失败 `transaction()` 回滚。
- **设计洞察**：用"按位置重建身份"替代"稳定 id 映射表"，容忍整图重算；锁定粒度是用户语义（"我不想这个国家消失"）。
- **可迁移模式**：快照 = 只存需要恢复的派生字段；恢复 = 投影坐标 → 最近同类 cell → 贪心匹配；事务包住整个重建；不变量测试（`MapIntegrity`）在场景测试里跑真实地图。
- **边界与代价**：`MapRestoration` 长（1137 行）且与每个实体耦合，新增生成步骤必须同步改恢复与完整性规则（`generation-pipeline.md:258-265`）；Risk 模式仍可能产生不可预测错误，UI 明确警告（`heightmap-editor.ts:443`）。
- **自研落点**：任何"改地形重算世界"的功能都需要类似机制；先定"哪些东西是用户资产（锁定）、哪些可重建（派生）"，再写恢复器与不变量测试。

---

### 精华 6：图层注册表 + 批量字符串渲染 + 视口物化

- **机制**：`mapLayers` 有序数组一次声明 38 层的 `{id, parent, children, permanent, keepContent, draw, erase, icons}`（`src/renderers/layers.ts:264-411`）；`Layers.draw(...ids)` 只画指定且激活的层（`141-148`）；隐藏时默认丢弃内容，记忆/昂贵层 `keepContent`（`229-255`）。渲染器把同值 cell 合并成 isoline 多边形后拼成一个大字符串一次 `innerHTML`（`draw-states.ts:9-31`；`path-utils.ts:102-157`）。`ViewportLayers`（`viewport-renderer.ts:58-130`）在缩放/平移时只把可见 bounds 内标签/徽章/浮雕/河流/道路/市场/商品/标记/图标物化为 DOM；12 层注册（`labels-renderer.ts:12`、`draw-emblems.ts:57`、`draw-relief-icons.ts:27` 等）。缩放只改 `#viewbox` 的 `transform`，每帧只做少量更新，手势结束再结算重绘（`src/ui/map/zoom.ts:57-111`）。
- **设计洞察**："SVG 节点数是最贵资源"是架构级约束（`architecture.md:691-715`）；图层既管 z-order 又管绘制与清理，避免注册与顺序漂移；可见性是应用状态而非样式（随存档 `data[50]`）。
- **可迁移模式**：`LayerRegistry(orderedDeclarations)`；每层 `draw/erase`；`Scene<T>` + `reconcile` 做数据→DOM 的增量物化；重层栅格缓存（`ocean-cache.ts:20-50`）。
- **边界与代价**：每个渲染器都必须"幂等 + 只读 + 自清理"，否则层切换会残留；视口物化对依赖全局排布（标签避让）的层需要单独求解（`label-spread.ts` 1031 行）；37 个 draw 文件仍是手写字符串拼装，没有模板类型检查。
- **自研落点**：2D 地图/世界渲染优先"数据层 → 分批网格/图元"，而非每个实体一个节点；若用 Canvas/WebGL 同理（图层 + 视口裁剪 + 批处理）。

---

### 精华 7：海岸线分形放在渲染期，按位置噪声保证局部稳定

- **机制**：`Coastline.fractalize()` 对特征轮廓（顶点→`simplify(0.3)`→`clipPoly`）递归中点位移：`maxDepth=4`、`baseAmplitude=1.5`、`amplitudeDecay=0.9`、`smoothThreshold=0.25`、`roughnessScale=60`、`lakeSmoothThreshMult=2`（`coastline-generator.ts:30-41, 143-186`）；粗糙度场为 2 层 value noise，由位置（量化 1/64）哈希而非序号生成（`122-140, 189-217`）。路径按跨度选择：平滑跨度用中点 B 样条、碎裂跨度用向心 Catmull-Rom（`228-286`）。缓存 `WeakMap<Feature, {key, outline, shape}>`（`54, 97-109`）。
- **设计洞察**：不在数据中存噪点，海岸细节随样式参数实时可调；按位置键控使"拖一个顶点不影响其他海岸"（`45` 注释）；每特征独立种子（`72-74`）。
- **可迁移模式**：`displace(polyline, noiseField(pos), seed, params)`；按需缓存；渲染与数据分离。
- **边界与代价**：轮廓顶点多时递归代价高（但只对可见/重绘特征）；分形路径无法直接用于精确碰撞/寻路（模型仍用 Voronoi cell 边界）。
- **自研落点**：海岸/河岸/国界等边界都可"逻辑多边形 + 渲染期扰动"；若玩法需要单位贴边行走，需在逻辑层保留粗多边形。

---

### 精华 8：地形 = 模板 DSL 的笔刷序列（而非纯噪声）

- **机制**：`heightmapTemplates` 每个模板是一段多行脚本：`Tool count height rangeX rangeY`，工具为 Hill/Pit/Range/Trough/Strait/Mask/Invert/Add/Multiply/Smooth（`src/data/heightmap-templates.ts:3-6`；`heightmap-generator.ts:11, 388-429`）。Hill 以 BFS 扩散、`change[c] = change[q]^blobPower × (0.9..1.1)`（`87-122`）；Range 用贪心脊线 + `spreadRidge` 幂衰减 `h = h^linePower - 1`（`162-262, 509-576`）；`blobPower`/`linePower` 随期望格数查表（0.93→0.9973；0.75→0.93）（`27-64`）；Mask 乘 `(1-nx²)(1-ny²)`（`351-365`）；也支持预制 PNG 高度图（`463-502`）。
- **设计洞察**：把"地貌手感"参数化为一门可编辑的小语言，用户可新增模板（模板编辑器）而不碰代码；比全局 Perlin 噪声更可控。
- **可迁移模式**：`for line in template.split("\n"): applyTool(parse(line))`；每个工具是纯高度场变换；所有随机消耗计入种子。
- **边界与代价**：模板是作者手调的经验值；笔刷扩散是 BFS 无代价函数；没有板块构造/真实侵蚀（仅河流下切 + 3D 外观烘焙 `erosion-bake.ts`）。
- **自研落点**：程序化地形用"脚本化笔刷"保证美术可控；山峰/山脉/河谷的"感觉"存为数据表，便于关卡/Mod 化。

---

### 精华 9：河流与水文：排序汇流 + 流量阈值 + 湖坝处理 + 下切

- **机制**：`Rivers.generate()`（`river-generator.ts:228-476`）：`alterHeights` 用距离场打破平坦（`543-553`）→ `resolveDepressions` 迭代抬升洼地（≤`resolveDepressionsSteps`，失败回滚并警告，`556-643`）→ `drainWater` 按高度降序遍历陆格，`fl += prec/(points/10000)^0.25`，湖按 `flux>evaporation` 排水，沿最低邻居下泄，`fl < MIN_FLUX_TO_FORM_RIVER(30)` 不成河（`240-329, 314`）→ `flowDown` 遇河按上游流量决定主干并记 `conf`（`331-365`）→ `defineRivers` 汇总，过滤长度<3（`367-422`）→ `downcutRivers` 对 `h≥35` 的河床按流量比下切 ≤5（`424-438`）。河宽 `(offset/1.5)^1.8` km（`850-852`），`offset = widthFactor×(lengthWidth + fluxWidth)+sourceWidth`（`707-725`）；弯曲用 `path-utils.meander`（`646-656`）。
- **设计洞察**：不做流体模拟，但通过"高度排序 + 最低邻居 + 阈值"得到物理可信的河网：支流并入主干、湖进/出口、河口汇流、可通航（`fl≥100`，`1026-1029`）。锁定河可保存并合并（`479-541`）。
- **可迁移模式**：`order land by height desc` 的流量累积是 D8 水系的标准 O(N log N) 写法；任何"流"（水、魔力、贸易）都可用流量阈值产生网络。
- **边界与代价**：`cells.fl/conf` 是 `Uint16Array`，大流量可能饱和；无蒸发/季节变化；仅一次下切，无长期侵蚀。
- **自研落点**：WorldBox-like 的地表水/河流可直接借 D8 排序汇流 + 阈值成河；若需要"河流改道/泛滥"再叠加局部重算。

---

### 精华 10：气候两件套：纬度-海拔温度 + 风带扫掠降水

- **机制**：`Temperature.compute` 由 y 推纬度，按赤道/极点配置与热带梯度（0.15/°）算海平面温度，再减 `((h-18)^exponent/1000)×6.5℃`（`temperature-generator.ts:12-61`）。`Precipitation.compute` 以 6 个 30° 风带角决定西/东/南/北风入口（`precipitation-generator.ts:126-146`），沿风向逐格：洋面增湿 `+5×modifier×stepLength`、登陆降雨、陆地损耗 `max(humidity/(10×modifier),1)×stepLength`、地形雨 `diff×(h/70)²`、>85 高度全部倾倒（雨影）、永冻(`temp<-5`)不流；纬度修正 18 档（`13-52, 74-93`）。`modifier=(cellsDesired/10000)^0.25×precip/100`（`42-43`）。
- **设计洞察**：在"毫秒级、可理解、参数可调"与"像真的"之间取平衡；风带由 6 个角度构成可配置的简化大气环流；输出仅 `Int8Array temp` 与 `Uint8Array prec`，下游群系/河流/命名共用。
- **可迁移模式**：`prec[r, c]` 的行/列扫描，带湿度守恒的状态推进；把"降水"当资源参与后续生态。
- **边界与代价**：`if (!source[0]) continue` 等 legacy 行为被冻结以保证旧 seed 不变（`65`）；没有季节/洋流/气压场；modifier 依赖格数。
- **自研落点**：WorldBox 若做气候带/物种分布，这套"温度场 + 风带湿度扫描 + 查表群系"足够且便宜。

---

### 精华 11：群系矩阵与绷定的可居性经济

- **机制**：13 个内置群系带 `habitability`、`development`、`iconsDensity`、`icons` 权重池、`cost`（`biomes-generator.ts:23-147`）；湿度 = `4 + mean(邻居陆地降水 ∪ 自身)` + 河流量奖励（`177-186`）；`getId`：水→0、`temp<-5`→Glacier、热干无河→Hot desert、湿地→12，否则 `biomesMatrix[湿度带 0–4][温度带 0–25]`（`150-156, 272-288`）。人口适宜度 = 群系可居性 + 河流对数奖励 + 海拔 + 海岸类型分 + 矿藏对数奖励，再按 cell 面积折算人口（`population-generator.ts:29-71`）。
- **设计洞察**：地形→群系→可居性→人口→城市/文化/国家选址是一条统一的"数值漏斗"，各步骤只读上一层的标量场；`cost` 又反过来成为文化/国家/宗教扩张的穿越成本，闭环。
- **可迁移模式**：用查表矩阵表达"温度×湿度→生物群系"，数值表即数据；每群系带一个"通行成本/可居性"供多个系统复用。
- **边界与代价**：矩阵手工给定；自定义群系无矩阵行只能刷；`habitability` 直接影响人口与选址，改动会连锁改变生成。
- **自研落点**：任何生物群系/生态位系统都可先做"环境标量场 → 查表 → 每类属性（可居性、资源、通行）"。

---

### 精华 12：一日冻结经济（确定性、价格纯函数、订单簿）

- **机制**：经济不是随时间模拟，而是"一个典型日"（`docs/domain/economy.md:3, 31-45`）：`Markets.generate` 评分 burg（人口/首都×2.5/港口×1.2/十字路口/许可费 + 噪声，`markets-generator.ts:54-67`）→ 四叉树选中心（`69-118`）→ 腹地扩张（`181-241`）。`Production.produce()`：农村供给 → 开盘价/深度 → 市场中心一次寻路出运输价 → burg 按 `√pop×development` 轮转，每轮按"每工人净收益"贪心选配方并就地卖出（`production-generator.ts:335-352`；`economy.md` "The run"）→ 每轮后农村消费、国家订单 `StateOrders.place` → 直到一轮无人开工 → 结算。价格：`list×((depth+demand)/(depth+supply))^PRICE_CURVE(2)`（`trade.ts:16`）；市场毛利 `0.035×√(1+fee/35)` ≤0.5（`markets-generator.ts:13-14, 344-355`）；交易写入 `pack.deals` 元组（`kind: sale/input/demand/kept/order`，`deals.ts:6`）。
- **设计洞察**：用无随机的清算算法代替逐 tick 市场模拟：结果可复现、可解释（每笔交易可追溯），且只在用户要求时重算；价格反馈通过"订单簿"实现而非 agent 拍卖。
- **可迁移模式**：`collect supply & demand → pure price function → turn-based producers → settle → log deals`；买卖价差（margin）、运输成本、关税叠加在门到门价格。
- **边界与代价**：大量调参常数（由 `scripts/economy-tuner` 搜索）；只在重算时更新；"冻结"意味着不能直接用于实时贸易模拟。
- **自研落点**：WorldBox-like 若需要资源/贸易，先用"结算日"而非实时市场；把交易记录作为可查询事件日志，便于统计与 AI 决策。

---

### 精华 13：确定性战斗模拟（tick 固定 + 将领-营双层 + 排练 + 回放）

- **机制**：`battle-scale.ts:3` 定义 `TICK_SECONDS=8`，`movement.ts:39` `ROUND_TICKS=6`；`battle.ts:863` 每 6 tick 进入 `startRound`。将军每回合读全场（odds/fire/grip/wings/trend）、按 `chooseTactic` 的数值表选 17 种战术之一、用 `Formations` 排阵并给每个营下 `Order`；营每 tick 按固定优先级（溃逃→近战→工事→自保→mission→目标价值）决策（`docs/domain/battles.md:38-40, 42-181`）。开局由 seed 掷"骰子"乘 `1+(die-3.5)×fortune`（默认 0.2）（`battles.md:10`）。开战前对候选战术在副本上"排练"（≤360 tick），预算 1.5 s 规划 / 100 ms 指挥（`battles.md:38-40, 96`）。实战地形取自地图 cell（biome/高度/粗糙度 + 噪声细化），网格固定 100×60（`battles.md:227-249`）。结果写入 `BattleEvent.replay`（`events.ts:43-55`；`battles.md:343-351`）。
- **设计洞察**：把复杂战争做成"回合级规划（贵、可排练、可重放）+ tick 级执行（便宜、规则化）"，既可控又可确定性回放；用真实比例尺（1 单位=米，营=300 人，城半径 `10×√(people/π)`）让地图数据直接驱动战场。
- **可迁移模式**：`round: general.appraise → choose tactic → deploy/orders; tick: for battalion: decide → move → resolve blows`；所有随机来自开局 seed；回放=seed+setup+干预列表。
- **边界与代价**：模块巨大（`general.ts` 3118 行、`battle.ts` 1899 行），调参复杂；排练成本高；没有战斗推演到战略层（生成器不制造战斗）。
- **自研落点**：若做大规模战斗可参考其双层架构与回放；小游戏可只借"固定 tick + 确定性 + 回放录制"。

---

### 精华 14：统一的事件/历史模型与可重放记录

- **机制**：`pack.events` 唯一写入者 `Events`（`events.ts:1, 158-820`），5 种事件：`war / battle / alliance / vassalage / custom`（`12`）；按 `start` 二分插入保持时间有序（`752-761`）；`WeakMap` 缓存 `byId/byParent/lastId`（`152-156, 803-817`）。外交状态与事件双向跟随：`setRelation` 调 `Events.followRelations`（`states-generator.ts:1228-1238`；`events.ts:407-417, 525-562`）；当日建立又撤销的自动事件会被抹掉，带用户工作的则标结束（`553-562`）。过去战争只是抽样（每国 0.6、上限 20，`history-generator.ts:19-26, 52-89`），不伪造战斗。日期是可解析文本（年/日/分钟），随 `calendar.year` 平移（`events.ts:282-289`；`lore.ts:28-37`）；显示文本从数据即时生成（`events.ts:470-493`）。重建后 `remapStates`/`repair`/`relocateBattles` 维护引用（`291-398`）。
- **设计洞察**：把"历史"当作一等数据而非散落在各实体的字符串：可查询、可筛选、可回放、可编辑；"自动生成 vs 用户编辑"用 `auto` 区分以决定清理策略。
- **可迁移模式**：`add/update/remove/list(byType, byState, byParent, ongoing)`；事件 ID 稳定重映射；回放作为子对象。
- **边界与代价**：没有自动的时间推进演化；`Events` 模型本身 820 行，校验收紧；旧存档映射需要迁移代码。
- **自研落点**：WorldBox-like 的编年史、战争日志、任务记录都可统一成带日期与参与者的 `Event` 列表，用 `auto` 标记防删用户内容。

---

### 精华 15：zod 单一 schema 驱动的配置与样式

- **机制**：`optionsSchema` 一份 zod 定义 `map/generation/app` 三段（`options-schema.ts:307-408`），默认值由 `Options.getDefaultOptions()` 提供（`options-model.ts:62-141`），读取用 `parseSections(schema, defaults, source)` 校验并逐段修复（`242, 378`）；存档仅保存 `options.map`（`save.ts:87`），加载时整段替换而不是合并（`options-model.ts:376-384`；`configuration.md:36-45`）。样式同样由 `src/model/styles/styles-schema.ts` 一次声明，所有渲染器只读 `styles.<element>.options/attrs`（`architecture.md:187-221`）。"配置是状态"：读写不依赖面板是否打开（`configuration.md:5-45`）。
- **设计洞察**：schema 同时产出类型、默认、校验、迁移边界与 UI 表单，消除"默认值/校验/界面"三处漂移；"请求 vs 结果"分域（`generation` 永不进档）。
- **可迁移模式**：`zod schema + defaults + parseSections`；`Options.save()` 防抖；大对象（自定义图标/名基）放 IndexedDB 并带读取超时保护（`options-model.ts:47-51, 212-225`）。
- **边界与代价**：`options` 仍是全局对象；新增字段要同时改 schema/defaults/旧版兼容/迁移；样式 schema 1076 行，理解成本高。
- **自研落点**：配置与存档格式强绑定 schema，保证"存档即状态"；把"这次生成请求"与"这张图事实"分开存储。

---

### 精华 16：存档格式与迁移的"少即是多"反面教材

- **机制**：`.map` 是第 0 行头信息 + 第 1 行 `options.map` + 其余 55 个按下标排列的记录（`save.ts:72-221`），既有 JSON、逗号分隔 typed array、又有整张 SVG（记录 5 仅为兼容，`save.ts:100-121, 154`）；废弃字段留空字符串占位（`save.ts:151-215`）。加载时 `load.ts:270-463` 按版本决定是否 `import("./auto-update")` 并顺序执行 `isOlderThan` 块（`auto-update.ts:131-180`，2705 行）。
- **设计洞察**：迁移集中化、一次性、不重跑生成器的原则是对的（`architecture.md:545-552`）；但以行下标定位与 SVG-as-database 是历史债（`docs/updates/v1.149.0` 自述"using its own drawing as a database"），导致存档大、迁移复杂、字段只能追加。
- **可迁移模式（取其精华）**：`header.version → migrations[while isOlderThan(v)] → current shape`；加载后 `repair` 不变量；"迁移不重跑生成器，只补字段"。
- **边界与代价**：记录 5 SVG 会随 UI/DOM 结构变化而变；索引无 schema 校验；迁移链长（2705 行）。
- **自研落点**：用单 JSON（可 gzip）+ `schemaVersion` + 顺序迁移函数 + 完整性修复；绝不把渲染结果写入存档。

---

### 精华 17：把所有"随机"隔离到独立序列，防止跨模块扰动

- **机制**：`seeded(key, fn)`（`utils/probability-utils.ts`）、`Toponyms.drawFor(seed|type|id|roll)`（`toponyms-generator.ts:237-239`）、`History.roll(salt)` 保存/恢复 `Math.random`（`history-generator.ts:148-156`）、`seededRandom` 在语义渲染中用内容哈希作种子（`meanings.ts:165`）、各生成器在开头 `Math.random = Alea(seed)`（`grid-generator.ts:32` 等）。命名顺序有意安排：河/湖先于 burg，首都在扩张前命名（`semantic-names.md:100`；`generation-pipeline.ts:63-65`）。
- **设计洞察**：如果名字生成与地形/政治共用一条随机流，改一个名字就会移动边界；作者把"同一 seed 同结果"和"命名不扰动他人"作为硬规则并有场景测试（`semantic-names.md:379-382, 390-399`）。
- **可迁移模式**：按领域/实体 id 派生种子：`seed(domain, entityId, roll)`；每个子系统拥有自己的 PRNG 实例。
- **边界与代价**：全局 `Math.random` 替换本身是坏味道；多个生成器靠"开头重设"保持确定性，漏写即破坏；`plainMode`/legacy 冻结的随机序列使小改动可能改变旧地图（`precipitation-generator.ts:65`）。
- **自研落点**：一开始就用显式 `Rng`（或 hash(seed, key)），禁止全局替换；为"改名不影响世界"写回归测试。

---

### 精华 18：四叉树最小间距 + 排序评分放置

- **机制**：burg 首都/城镇（`burgs-generator.ts:106-182`）、文化中心（`cultures-generator.ts:1704-1721`）、国家首都（`states-generator.ts:291-334`）、宗教中心（`religions-generator.ts:716-741`）、市场中心（`markets-generator.ts:77-118`）、地形图标（`relief-generator.ts` 的 `PoolPoints` quadtree）统一用"评分排序候选 + quadtree.find(x,y,spacing) 拒绝 + 间距逐次衰减重试"。间距公式多与 `(width+height)`、期望数量及 `gauss(1,0.3,0.2,2)` 噪声相关（如城镇 `spacing=(w+h)/150/(n^0.7/66)`，`burgs-generator.ts:150, 158`）。
- **设计洞察**：避免全局约束求解（如 Lloyd 松弛），用"局部排斥 + 评分"得到自然聚集；随机噪声使布局不呆板。
- **可迁移模式**：`candidates.sort(score).forEach(c => if(!tree.find(x,y,spacing)) {place(c); tree.add([x,y])})`；失败降级间距。
- **边界与代价**：放置顺序依赖排序稳定与随机流；间距只能近似控制；密集区需多轮衰减（上限 100 次或 spacing>1）。
- **自研落点**：城市/村庄/资源点/文明出生点分布直接可用。

---

### 精华 19：以"距离场 + 特征 + 港口"作为跨系统共享的世界语义

- **机制**：`Features.markupGrid/markupPack` 计算：特征连通分量（岛/湖/洋，`features-generator.ts:106-157, 162-324`）、距离场 `cells.t`（陆岸=1 递增；水岸=-1 深海 -10，`73-101`）、`haven`（海岸格对面的水格，`163-170, 289`）、`harbor`（相邻水格数）、`area`、`shoreline`（湖）。其后：人口适宜度读 `t/haven/harbor`（`population-generator.ts:48-57`）；命名 `Sites.read` 读 `t/haven/harbor`（`sites.ts:91-105`）；港口 `assignPorts` 读 `haven/harbor`（`burgs-generator.ts:268-296`）；路线出海必须经 `haven`（`routes-generator.ts:363-366`）；道路成本读 `biomes.cost`（`331-332`）；宗教传播读道路（`religions-generator.ts:1215-1222`）；战斗取地图 biome/h 生成战场（`battles.md:227-249`）。
- **设计洞察**：早期水文/特征步骤产出的不只是"数据"，而是下游共享的"世界语义"（我在哪、离海多远、对面是哪片水）。一致的语义避免各系统各自重算。
- **可迁移模式**：在生成早期一次性计算距离场/邻海指针/连通分量并作为不可变派生层。
- **边界与代价**：`markupPack` 在每次重建 pack 后必须重跑（`load.ts:315`；`generation-pipeline.ts:50`）；距离场用 `Int8Array`，范围有限（深海到 -10）。
- **自研落点**：为 grid/map 预计算"距海岸/距水源/所属大陆/相邻水体"等语义图层，所有 AI 与规则共享。

---

### 精华 20：从"生成"到"编辑"的统一约束——模型 setter + 只读渲染 + 事务式重算

- **机制**：所有编辑都是模型类公有方法并做参数校验，如 `States.setCells` 同时重算省、邻居、统计（`states-generator.ts:1617-1641`）、`Provinces.setState` 写割让事件并重算国家（`provinces-generator.ts:426-454`）、`Burgs.move` 维护 cell/开发度/市场/港口/道路/标签（`burgs-generator.ts:1079-1106`）、`Burgs.remove` 检查首都/市场中心（`1147-1160`）。渲染器只读；编辑器在改完后 `Layers.draw(...)`（`architecture.md:510-525`）。局部重算方法（`recalculate`/`regenerate`）保留 `lock`（`states-generator.ts:1240-1247`；`cultures-generator.ts:1998-2002`）。
- **设计洞察**：把"世界不变量"封装在模型类里，编辑器与 AI 助手共用同一入口，避免多套逻辑漂移（`architecture.md:443-446`）；"模型不碰 DOM"使测试与 Worker 化可行。
- **可迁移模式**：`Model.entity.setX(id, ...)` 负责：校验 → 改状态 → 级联 → `markChanged()`（不重绘）；调用方统一刷新视图。
- **边界与代价**：模型方法跨域调用（`States` 调 `Burgs`/`Provinces`/`Events`），依赖图仍靠约定；没有全局撤销，只有绘图编辑器的 100 笔局部 undo（`paint-editor.ts:51-63, 296-313`）。
- **自研落点**：强制"实体变更只能经由模型方法"；为 UI/脚本/测试提供同一 API；若需撤销，可在方法层记录反向操作或快照。
