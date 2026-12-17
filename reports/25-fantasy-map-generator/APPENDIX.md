# 25-fantasy-map-generator 附录（APPENDIX）

> 配套 `REPORT.md`。源码根 `repos/25-fantasy-map-generator/`（commit `65c74ff`，v1.162.0）。本附录：A 核心数据结构字段表；B 关键常量参数表；C 算法伪代码/公式（≥3 段）；D 端到端调用链；E 证据锚点索引（≥30 条）；F 术语/枚举速查；G 未验证项与边界。

---

## A. 核心数据结构字段表

### A.1 `grid`（`GridGraph`，`src/types/grid-graph.ts`；文档 `docs/architecture/data-model.md:18-62`）

| 字段 | 类型/布局 | 含义 |
|---|---|---|
| `sampling` | `"square" \| "hexPointy" \| "hexFlat" \| "diamond" \| "triangle"` | 点阵格型（`src/model/graph/lattice.ts:5`）；不进存档，加载时取 `options.map.graph.sampling` |
| `spacing` | `number` | 格距 `rn(sqrt(width*height/points), 2)`（`grid-generator.ts:171-173`），每格面积 = spacing² |
| `cellsX` / `cellsY` | `number` | 行/列格数（`lattice.ts:94-95`） |
| `points` | `[x, y][]`（行优先，cellsX 列） | 抖动后的格点（小数两位，`lattice.ts:115`）；存档只存它 + boundary（`save.ts:124`） |
| `boundary` | `[x, y][]` | 图外伪点：square+0.9 用 `getEdgePoints`；其余用 `getLatticeRing`（`lattice.ts:119-123`） |
| `features` | `GridFeature[]`（`i, land, border, type`） | 初始图的连通特征（`features-generator.ts:49-54, 141, 156`） |
| `cells.i` | `Uint32Array` | 索引 0..N-1（`voronoi.ts:174`；`grid-generator.ts:133`） |
| `cells.c` | `number[][]` | 邻接 cell 列表（`voronoi.ts:43`） |
| `cells.v` | `number[][]` | 单元的顶点 id 环（`voronoi.ts:42`） |
| `cells.b` | `number[]`(0/1) | 是否触图边（`voronoi.ts:44`） |
| `cells.h` | `Uint8Array` | 高度 0–100；`SEA_LEVEL=20`（`heightmap-generator.ts:443`；`grid-generator.ts:64`） |
| `cells.t` | `Int8Array` | 距离场：陆 1,2,…；水 -1,-2,…；深海至 -10（`features-generator.ts:287-319`） |
| `cells.f` | `Uint16Array` | 特征 id（`features-generator.ts:155, 264`） |
| `cells.temp` | `Int8Array` | 温度 ℃（`temperature-generator.ts:14`） |
| `cells.prec` | `Uint8Array` | 降水 0–255（`precipitation-generator.ts:36`） |
| `vertices.p/v/c` | `[x,y][] / number[][] / number[][3]` | 顶点坐标、邻接顶点、相邻 3 个 cell（`voronoi.ts:26-27, 49-51`） |

### A.2 `pack`（`PackedGraph`，`src/types/packed-graph.ts:23-82`）

`cells` 有多于 grid 的平行数组：

| 字段 | 类型 | 含义 / 写者 |
|---|---|---|
| `x`（`cells.p`） | `[x, y][]` | pack 单元中心坐标（`pack-generator.ts:59`） |
| `g` | `Uint16Array/Uint32Array` | 来源 grid cell（`pack-generator.ts:60`） |
| `area` | `Uint16Array` | 多边形面积（截断，`pack-generator.ts:62-64`） |
| `r` / `fl` / `conf` | `Uint16Array` | 河 id；水流量；汇流点流量（`river-generator.ts:455-457, 368-370`） |
| `s` / `pop` | `Int16Array` / `Float32Array` | 适宜度；农村人口（`population-generator.ts:31-32`） |
| `biome` | `Uint8Array` | 群系 id（`biomes-generator.ts:175`） |
| `burg/culture/state/religion/province/good/market` | `Uint16Array` | 各归属 id，0 表无（见 REPORT 表 6-1） |
| `haven` / `harbor` | `Uint32Array` / `Uint8Array` | 海岸格对面水 cell；相邻水格数（`features-generator.ts:265-266, 321-322`） |
| `development` / `prosperity` | `Uint8Array` | 科技 0–100；繁荣度 %（`development-generator.ts:44`；`packed-graph.ts:50`） |
| `routes` | `Record<number, Record<number, number>>` | cell→邻居→routeId（`routes-generator.ts:248, 795-817`） |
| 实体数组 | `River[]/ReliefIcon[]/Biome[]/Feature[]/Burg[]/State[]/Culture[]/Route[]/Religion[]/Zone[]/Marker[]/MapEvent[]/Ice[]/Province[]/Market[]/Deal[]/Measurer[]/AddedLabel[]/Journey[]/Legend[]` | `packed-graph.ts:62-81`；0 号通常为哨兵 |

### A.3 主要实体字段表（详见 REPORT 表 6-2，此处补关键类型）

| 实体 | 字段（类型） | 备注 |
|---|---|---|
| `Burg` | `cell:number, x:number, y:number, i:number, state?:number, culture?:number, name?:string, meaning?:Meaning, feature?:number, capital?:number(0/1), lock?:boolean, port?:number(特征 id), removed?:boolean, population?:number(人口点), type?:CultureType, coa?:Emblem, citadel/plaza/walls/shanty/temple?:number(0/1), group?:string, link?:string, MFCG?:string, production?:BurgProduction, product?:number, treasury?:number, adjustments?:{name,value}[], pollTaxPaid?:number, label?:Label, note?:string, tags?:string[]` | `burgs-generator.ts:36-69`；`group` 影响命名与图标；`port` 存可航水体特征 id |
| `State` | `i,name,meaning?,expansionism:number,capital:number,type:string,center:number,culture:number,coa:Emblem,tags?,lock?,removed?,pole?,[x,y],neighbors?:number[],color?,cells?,area?,burgs?,rural?,urban?,diplomacy?:string[],formName?,fullName?,form?,military?:Regiment[],provinces?:number[],alert?,upkeep?,economy:StateFinance,label?,note?` | `states-generator.ts:39-71`；`StateFinance` 见 `77-88` |
| `Culture` | `name,i,base,shield,ancestry?,lock?,code?,center?,x?,y?,sort?,odd?,color?,type,expansionism?,development?,origins?:(number\|null)[],removed?,cells?,area?,rural?,urban?,note?,tags?` | `cultures-generator.ts:23-49` |
| `Religion` | `i,type:"Folk"\|"Organized"\|"Cult"\|"Heresy",form,culture,center,deity: string\|null,expansion:"global"\|"state"\|"culture",expansionism,color,name,code?,origins?:…,removed?,cells?,area?,rural?,urban?,note?,tags?` | `religions-generator.ts:16`；`specifyReligions` 结构 `755-778` |
| `Feature` | `i,type,land,border,cells:number,firstCell,vertices:number[],area,shoreline:number[],height,subtype,group,coastline?:CoastlineSettings,temp,flux,evaporation,name,meaning?,inlets?:number[],outlet?:number,river?:number,enteringFlux?:number,closed?:boolean,outCell?:number,note?,tags?` | `features-generator.ts:17-47` |
| `River` | `i,source,mouth,parent,basin,length,discharge,width,widthFactor,sourceWidth,name,meaning?,type,group: string("regular"/"frozen"/"lava"/"dry"…),cells:number[],points?:[x,y,flux][],label?,note?,tags?,lock?` | `river-generator.ts:22-43`；`pickGroup` 生成 group（`816-828`） |
| `Province` | `i,state,center,burg,name,meaning?,fullName,formName,color,coa,pole?,removed?,lock?,tags?` | `provinces-generator.ts:22` 起、`169-181` 构造 |
| `Route` | `i,feature,cells:number[],points:[x,y,cell][],group:"roads"\|"trails"\|"searoutes",name,length?` | `routes-generator.ts:183-217` |
| `Zone` | `i,name,type,cells:number[],color,hidden?,impassable?,note?,tags?` | `zones-generator.ts:17-27` |
| `MapEvent` | 公共 `i,type,name,start,end?,parent?,note?,tags?,auto?`；`WarEvent.attackers/defenders`；`BattleEvent.cell,x,y,attackers,defenders,winner:Side\|null,status:[string,string],replay?,fought?,regiments?`；`AllianceEvent.states:[n,n]`；`VassalageEvent.suzerain,vassal`；`CustomEvent.states?,act?` | `events.ts:14-68` |
| `Regiment` | `i,t（总兵力）,name,a（军团兵力/人口点）,s（分遣标记）,cell,x,y,bx,by,u:Record<unitType,number>（兵种构成/人口点）,n（海军标记）,type,icon,children?:Regiment[],state,angle?,px?,py?,note?,hidden?,tags?` | `military-generator.ts:13-38` |
| `Biome` | `i,name,color,habitability:number,development:number,iconsDensity:number,icons:ReliefPool（{type:{weight,size?}}）,cost:number,removed?,note?` | `biomes-generator.ts:7-18` |
| `Meaning`（`types/names.ts`） | `pattern:Pattern,tokens:Token[],origin:string,after?:PlaceRef,salt?:number,own?:string,gloss?:string` | `meanings.ts:49-96` 读写；`isRoot = token.startsWith("~")`（`:426`） |

### A.4 容器选型小结

- **typed arrays（SoA）**：所有 cell 级标量（见 A.1/A.2）；`TypedArray` 联合定义在 `packed-graph.ts:21`。
- **对象数组、id=下标**：所有实体；`removed` 软删或整表重建。
- **嵌套数组**：邻接表 `cells.c`/`cells.v`/`vertices.c`。
- **`Record<number, Record<number, number>>`**：`cells.routes` 稀疏路网。
- **`FlatQueue<T>`**：Dijkstra/扩张的统一优先队列（`utils/flat-queue.ts:1-69`）。
- **d3 `quadtree` + `WeakMap<object, Quadtree>`**：按图/数组引用缓存（`pack-generator.ts:14, 78-87`；`grid-generator.ts:22`）。
- **`Map`/`Set`**：`Events` 索引（`byId/byParent`，`events.ts:152-156`）、`Rivers.byId`（`1018-1020`）、`Layers.active`（`layers.ts:52`）、`Scene.items`（`viewport-renderer.ts:34`）、`paint-editor` 撤销 `Map<cellId,旧值>`（`paint-editor.ts:51-63`）、`Coastline.shapes`/`Corpora.chains`/`Sites.pools` 的 `WeakMap`。

### A.5 数据结构的设计评注

读这套数据结构时最值得注意的不是字段多少，而是三种「指针约定」。第一，**一切实体用整数 id 与数组下标互指**：`cells.state[i]` 存国家 id、`states[id].cells` 又反向缓存格集合，`burgs[id].state` 与国家列表互相印证；这样序列化只需写数组，不需要处理对象图循环引用，代价是每次增删实体都要手工维护双向一致性（因此才有 `pack-generator.ts:69-71` 的 `markChanged` 与 `map-integrity.ts` 的修复规则）。第二，**0 号永远是哨兵**：无国家、无文化、无省份都用 0 表示，`states[0]` 名为 Neutrals，`cultures[0]` 名为 Wildlands，`religions[0]` 为 No religion；于是每个 cell 的归属字段永远可用，不需要 `nullable` 判断，循环里也不必写 `if (!data)`。第三，**同一语义的多份表并存但分工明确**：`grid.cells` 只保留几何与物理原始量（h、t、temp、prec），`pack.cells` 才拥有社会与经济量（s、pop、biome、state、development），从 grid 到 pack 的迁移在 `pack-generator.ts` 的 `generate()` 里完成，grid 上只保留 `cells.g` 的反向映射。理解这一点，就能明白为什么重生成时 `Grid.rebuildGraph`（`grid-generator.ts:54-60`）之后必须接 `Pack.generate()` 与 `Features.markupPack()`：前者只恢复几何，后两者才把物理量转换成可被文化、国家、道路消费的结构。

另一个容易忽略的细节是**类型宽度本身就是约束**。`area` 用 `Uint16Array` 并在写入时截断到 65535（`pack-generator.ts:62-64`），`h` 用 `Uint8Array` 并夹在 0–100，`temp` 用 `Int8Array` 覆盖 −128 到 127 摄氏度，`prec` 是 `Uint8Array` 的 0–255。这样做让 10 万格地图的单格数组内存从浮点版本的数 MB 压到几百 KB，且在序列化时可用 `join(",")` 得到紧凑文本；但任何越界都会静默回绕或截断，所以代码里处处可见 `Math.min(Math.max(...))` 式的夹紧。自研网格若也走 typed array 路线，建议把「值域与夹紧发生在写入点」写成不变量，并给每个数组配一条范围断言，而不是依赖调用方自觉。

---

## B. 关键常量参数表

| 类别 | 常量 | 值 | 锚点 |
|---|---|---|---|
| 高程 | `SEA_LEVEL` | 20 | `src/utils/height-utils.ts:2` |
| 高程 | `MAX_JITTER` / `DEFAULT_JITTER` | 0.9 / 0.9 | `lattice.ts:7-8` |
| 高程 | 点密度档位 / 默认 | 1→1000 … 13→100000；默认 4=10000 | `src/data/graph-density.ts:3-22` |
| 高程 | `EDGE_RINGS` | 3 | `grid-generator.ts:19` |
| 高程 | 模板笔刷幂表 | `blobPower` 0.93–0.9973；`linePower` 0.75–0.93 | `heightmap-generator.ts:27-64` |
| 水文 | 深洼湖上限 `lakeElevationLimit` | 默认 20；=80 跳过 | `options-model.ts:107`；`grid-generator.ts:179, 198` |
| 水文 | 近海湖溃决 `LIMIT` | 22 | `grid-generator.ts:253` |
| 水文 | `resolveDepressionsSteps` | 默认 250 | `options-model.ts:106`；`river-generator.ts:558-560` |
| 水文 | `MIN_FLUX_TO_FORM_RIVER` | 30 | `river-generator.ts:18, 314` |
| 水文 | `MIN_NAVIGABLE_FLUX` | 100 | `river-generator.ts:19, 1026` |
| 水文 | `FLUX_FACTOR` / `MAX_FLUX_WIDTH` / `LENGTH_FACTOR` | 500 / 1 / 200 | `river-generator.ts:52-56` |
| 水文 | `LENGTH_PROGRESSION` | `[1,1,2,3,5,8,13,21,34]/200` | `river-generator.ts:56` |
| 水文 | `MAX_DOWNCUT` | 5（仅 h≥35） | `river-generator.ts:425, 428, 436` |
| 水文 | 河宽公式 | `(offset/1.5)^1.8` km | `river-generator.ts:850-852` |
| 水文 | `offset` 公式 | `widthFactor*(pointIndex/200+LENGTH_PROGRESSION[pointIndex]+min(flux^0.7/500,1))+sourceWidth` | `river-generator.ts:707-725` |
| 水文 | `sourceWidth` | `min(flux^0.9/500, 1)` | `river-generator.ts:746-748` |
| 水文 | `defaultWidthFactor` | `1/(points/10000)^0.25` | `river-generator.ts:806-808` |
| 水文 | 河类型权重 | main.big `{River:1}`；main.small `{Creek:9,River:3,Brook:3,Stream:1}`；fork.big `{Fork:1}`；fork.small `{Branch:1}` | `river-generator.ts:59-68` |
| 水文 | 河组判定 | 全 land 温度 ≤0→frozen；源 h≥60 且全程 ≥45→lava；最大降水 ≤4 且最低温 ≥20→dry | `river-generator.ts:816-828` |
| 气候 | 热带 `[16,-20]`、`tropicalGradient=0.15` | — | `temperature-generator.ts:21-22` |
| 气候 | 海拔递减 | `((h-18)^exponent/1000)*6.5` ℃ | `temperature-generator.ts:42-45` |
| 气候 | `LATITUDE_MODIFIER` | `[4,2,2,2,1,1,2,2,2,2,3,3,2,2,1,1,1,0.5]` | `precipitation-generator.ts:22` |
| 气候 | `MAX_PASSABLE_ELEVATION` | 85 | `precipitation-generator.ts:24` |
| 气候 | 初始湿度（西/东） | `120*modifier`；陆地损耗 `max(humidity/(10*modifier),1)*stepLength`；地形雨 `diff*(h/70)^2` | `precipitation-generator.ts:46-51, 99-100` |
| 气候 | modifier | `(cellsDesired/10000)^0.25 * precip/100` | `precipitation-generator.ts:42-43` |
| 群系 | 内置群系数 | 13（0–12）；上限 255 | `biomes-generator.ts:23-147, 222` |
| 群系 | 矩阵 | 5 湿度带（moisture/5，上限 4）× 26 温度带（20−temp，0..25） | `biomes-generator.ts:150-156, 278-280` |
| 群系 | 特例阈值 | temp<−5 冰川；temp≥25 且无河且 moisture<8 热漠；湿地 moisture>40&h<25 或 >24&24<h<60 | `biomes-generator.ts:272-288` |
| 海岸 | `DEFAULT_COASTLINE` | maxDepth 4, baseAmplitude 1.5, amplitudeDecay 0.9, minEdge 1, smoothThreshold 0.25, roughnessContrast 1.5, roughnessScale 60, lakeSmoothThreshMult 2.0, variant 0 | `coastline-generator.ts:30-41` |
| 海岸 | 噪声参数 | `QUANTUM=64`、`OCTAVE_WEIGHT=0.35`、`FIELD_STRETCH=1.9`、`SIMPLIFICATION_TOLERANCE=0.3` | `coastline-generator.ts:43-48` |
| 人口 | 适宜度参数 | RIVER_SCORE 25、GOOD_SCORE 4、MAX_GOOD_SCORE 20、MIN_GOOD_LAND 0.25、COAST_SCORES 表 | `population-generator.ts:9-25` |
| 人口 | 河奖励 | `25 + 12*log2(1+(fl+conf)/30)` | `population-generator.ts:45` |
| 文化 | 文化集上限 | world 32、european 21、oriental 21、english 10、antique 10、highFantasy 21、darkFantasy 18、random 100 | `data/culture-sets.ts:1-11` |
| 文化 | 扩张预算 | `cells*0.6*growthRate` | `cultures-generator.ts:1876-1877` |
| 文化 | 类型 expansionism | Generic 1；Lake 0.8；Naval 1.5；River 0.9；Nomadic 1.5；Hunting 0.7；Highland 1.2 | `cultures-generator.ts:1740-1749` |
| 文化 | 类型判定 | 沙漠/草原等低地→Nomadic；h>50→Highland；湖→Lake；港/小岛→Naval；河 fl>100→River；特定群系→Hunting | `cultures-generator.ts:1724-1738` |
| 国家 | 扩张预算 | `(cells/2)*sqrt(10000/points)*growthRate` | `states-generator.ts:465-466` |
| 国家 | 人口成本 | 有 s 时 `max(20-s,0)`；无人口 5000 | `states-generator.ts:498` |
| 国家 | 文化成本 | 同文化 −9，异文化 +100 | `states-generator.ts:497` |
| 国家 | 高度成本 | 海 1000（Naval 300、Nomadic 10000）；山 2200；丘 300；Highland 低地 1100；湖(Lake type) 10 | `states-generator.ts:431-441` |
| 国家 | 外交概率 | neibs `{Ally:1,Friendly:2,Neutral:1,Suspicion:10,Rival:9}`；neibsOfNeibs `{Ally:10,Friendly:8,Neutral:5,Suspicion:1}`；far `{Friendly:1,Neutral:12,Suspicion:2,Unknown:6}`；navals `{Neutral:1,Suspicion:2,Rival:1,Unknown:1}` | `states-generator.ts:676-679` |
| 国家 | 附庸条件 | 邻国、P(0.8)、强者人口>均值、弱者<均值、比>2 | `states-generator.ts:733` |
| 国家 | 宣战条件 | 有 Rival、非附庸、非已 Enemy；`ap ≥ dp*gauss(1.6,0.8,0,10,2)` | `states-generator.ts:741-754` |
| 国家 | 关税 | 默认 5%；free 0%；Suspicion 20%；Rival 30%；Enemy embargo | `states-generator.ts:844-874` |
| 国家 | 部落阈值 `TRIBAL_DEVELOPMENT` | 12 | `states-generator.ts:190, 1029` |
| 国家 | alert 范围 | 0.1–5 | `states-generator.ts:1041-1068` |
| 国家 | 预算系数 | `SIZE_ADMINISTRATION=15`、`URBAN_INFRASTRUCTURE=20`、`MILITARY_SPENDING=25`、`ALERT_MILITARY=20` | `states-generator.ts:227-230, 1074-1087` |
| 省份 | 扩张预算 | `gauss(20,5,5,100)*max(ratio,1)^0.5*density`；ratio=100→1000 | `provinces-generator.ts:118-121` |
| 省份 | 海拔成本 | h≥70→100；≥50→30；≥20→10；水 100 | `provinces-generator.ts:205` |
| 宗教 | 扩张预算 | `(cells/20)*density*growthRate` | `religions-generator.ts:1072-1073` |
| 宗教 | Cult 比例 | 10–40% | `religions-generator.ts:700` |
| 市场 | 常数 | `MARKET_MARGIN=0.035`、`MAX_MARKET_MARGIN=0.5`、`MARKET_FEE_DETERRENCE=35`、`OTHER_LANDMASS_SPACING=0.5`、`CROSSROADS_BONUS=0.25`、`SPACING_RANGE=[0.5,2.5]`、`DENSITY_PULL=0.6` | `markets-generator.ts:11-17` |
| 市场 | 腹地成本 | MIN 1、BASE 10、异国 200、敌国 1000、水 50、非港水 +50、跨岛 100 | `markets-generator.ts:187-192, 214-226` |
| 道路 | `MIN_PASSABLE_SEA_TEMP` / `RIVER_TYPE_MODIFIER` | −4 / 1.5 | `routes-generator.ts:26-27` |
| 道路 | 路线类型修正 | -1:1, -2:1.8, -3:4, -4:6, default:8 | `routes-generator.ts:28-33` |
| 道路 | 陆地成本修正 | 适居度 `1+max(100-hab,0)/1000`；高度 `1+max(h-25,0)/25`；已有连接 0.5；burg 格 1 否则 3 | `routes-generator.ts:331-341` |
| 交易 | 价格 | `PRICE_CURVE=2`；下限 0.02×，上限 5×；`MIN_STOCK=0.01`；`MAX_DECIMAS=10`；`IMPORT_CARRIAGE_FACTOR=2` | `trade.ts:12-20` |
| 经济 | 商品/轮转 | `WORKERS_PER_TURN`、`WORKFORCE_SHARE`、`DEPOSIT_OUTPUT=2`、`RURAL_OUTPUT_FACTOR`、`BURG_SPECIALIZATION`、`MARKET_SPECIALIZATION` | `production-generator.ts:29` 起；`economy.md` "The run" |
| 军队 | 常量 | `UPKEEP_COST=20`、`MIN_UPKEEP=0.05`、`EQUIPMENT=0.365`、`FRONT_DEPTH=2`、`RESERVE=0.3`、`REACH=150`、`REGIMENT_SIZE=3` | `military-generator.ts:48-54` |
| 历史 | 抽样 | `WARS_PER_STATE=0.6`、`MAX_WARS=20` | `history-generator.ts:19-20` |
| 事件 | 日期变动规则 | 同日事件保持分钟差；更长事件保持结束年或与起点同长 | `events.ts:655-665` |
| 战斗 | 时间 | `TICK_SECONDS=8`、`ROUND_TICKS=6`（48 s/回合） | `battle-scale.ts:3`；`movement.ts:39` |
| 战斗 | 常量 | `BATTALION_DEPTH=0.5`、`BATTALION_WIDTH=[0.41,1.32]`、`HIGH_GROUND=20`、`AXIS_SHIFTS=[-0.3,0,0.3]`、`MARCH=1.4`、`PUSH=0.25` | `battle.ts:48-58` |
| 战斗 | 其他 | `fortune` 默认 0.2、上限 `MAX_FORTUNE`；`maxRounds` 默认（BattleSettings，`options-schema.ts:232-244`） | `battles.md:10, 266`；`options-schema.ts:232-244` |
| 命名 | 主要常数 | `SETTLED=0.85`、`LANDMARK=0.3`、`LAND_LENGTH=10`、`LAND_REDRAWS=3`、`FOUNDED=0.4`、`OWN_PEOPLE=0.1`、`CAPITAL_ROOT=0.2`、`WATER_SHARE=0.5`、`POOL_CELLS=4`、`SEA_DESCRIBED=0.8`、`NEIGHBOR_SHARE=40`、`LEVEL_CLIMB=8`、`TRIES=12`、`LAND_TRIES=48`、`RENAMES=16`、`NUMBERED=0.12` | `toponyms-generator.ts:83-106` |
| 命名 | `CLIPPED`、`MIN_NAME`、`STUTTER` | 2/3；3；叠词正则 | `meanings.ts:15-20` |
| 命名 | 马尔可夫 | `MIN_CUT=3`、`REDRAWS=12`、`WALK_STEPS=20` | `corpora.ts:18-20` |
| 命名 | 词义常见度 | `weight²`（weight 1–10） | `sites.ts:215-217`；`semantic-names.md:123, 223` |
| 配置 | 默认请求 | graph 1280×800；states 18；cultures 12；religions 6；provinces 20%；burgs 1000（自动）；`resolveDepressionsSteps` 250；`lakeElevationLimit` 20；`growthRate` 1；`sizeVariety` 4 | `options-model.ts:102-113` |
| 配置 | 默认地图 | cultures.set `"world"`；names.mode `"semantic"`；climate `{equator:27,northPole:-30,southPole:-15,precipitation:100,winds:[225,45,225,315,135,315]}`；population `{scale:1000, rate:1, density:10}` | `options-model.ts:74-88` |
| 配置 | 其余 | `SAVE_DELAY=500` ms；`DB_READ_TIMEOUT=3000` ms；`zoomExtent [1,20]`；`AUTO_BURG_LIMIT=1000` | `options-model.ts:51, 57`；`options-schema.ts:33`；`zoom.ts:9` |
| 存档 | 版本 | `VERSION = "1.162.0"`；最古可迁移版本门槛 `0.70.0`（更旧拒绝） | `versioning.ts:26`；`load.ts:186` |

### B.1 参数表的读法：三层来源

表中参数按**来源**可分为三层，混用时最容易出错。第一层是**代码常量**（如 `SEA_LEVEL=20`、`MIN_FLUX_TO_FORM_RIVER=30`、`MAX_DOWNCUT=5`），写死在模块顶部，修改必须改代码并重新发版；第二层是**选项默认值**（`options-model.ts:45-141`），存在 `options.map` 里随存档一起走，用户可改、不同地图不同；第三层是**每次生成派生的比例参数**，例如降水里的 `(cellsDesired/10000)^0.25`、文化扩张的 `cells*0.6*growthRate`、省份预算的 `density`。第三层是理解 FMG 性能与结果稳定性的钥匙：格数从 1 万变到 10 万时，扩张预算、河流量阈值、湿度损耗都随格数按幂律缩放，从而保持「平均每条河跨越的格数」「每个国家的平均格数」大致不随分辨率漂移；如果照抄常量却不照抄这些缩放，换分辨率后世界会明显失真。表中的 `growthRate`、`sizeVariety` 等用户可调项只乘在扩张预算或成本上，不改变代价函数本身，这也是它们能在不破坏拓扑的前提下调节「国家密度」的原因。

还有一类值只能通过阅读代码确认其边界条件，例如 `MAX_PASSABLE_ELEVATION=85` 只限制「风能否翻山」而非绝对不可通行；`LATITUDE_MODIFIER` 数组按纬度带索引，长度不足或越界会被代码的夹紧逻辑掩盖；`resolveDepressionsSteps=250` 达到上限时 `resolveDepressions` 会回滚到原始高程并记录警告（`river-generator.ts:556-643`），不是抛出错误。对自研落点而言，把这些「软上限」显式暴露为选项并在 UI 上给出警告，比默默截断更可靠。

---

## C. 算法伪代码 / 公式

### C.1 两级 Voronoi 图与重打包

```
Grid.generate(seed, settings):
  Math.random = Alea(seed)
  spacing = round(sqrt(width*height / points), 2)
  (cellsX, cellsY, points, boundary) = Lattice.placePoints(sampling, width, height, spacing, jitter)
      // 每行 dy=spacing、每列 dx=spacing（hex/diamond/triangle 由 getSteps 换算）
      // point = latticeSlot + jitter（square 两轴均匀；其余圆盘内 r=maxJitter*sqrt(rand), θ=2π*rand）
      // clamp 到 [0,width]×[0,height]，保留 2 位小数
  (cells, vertices) = calculateVoronoi(points, boundary)
      // all = points + boundary; Delaunator.from(all)
      // 对每条半边 e: 沿 nextHalfedge 绕点 p 收集 edgesAroundPoint → cells.v[p], cells.c[p], cells.b[p]
      // 对每个三角形 t: vertices.p[t]=外心, vertices.v[t]=邻接三角形, vertices.c[t]=三顶点
  graph.cells.h = new Uint8Array(points.length)   // 0 起步
  return graph

Pack.generate():
  splitDistance = neighborDistance(sampling, spacing) * (1 + (0.9 - jitter))
  newPoints = []
  for i in grid.cells.i:
     if h[i] < 20 and t[i] not in {-1,-2}: continue          // 深海
     if t[i] == -2 and (i % 4 == 0 or feature is lake): continue
     newPoints.push(points[i])
     if t[i] in {1,-1} and not border[i]:
        for e in grid.cells.c[i]:
           if i > e or t[e] != t[i]: continue
           if dist2(points[i], points[e]) < splitDistance²: continue
           newPoints.push(midpoint(points[i], points[e]))
  (cells, vertices) = calculateVoronoi(newPoints, boundary)
  pack.cells.g = gridCellOfEachNewPoint
  pack.cells.area = min(|polygonArea(polygon(cell))|, 65535)
```
锚点：`grid-generator.ts:31-48, 171-173`；`lattice.ts:62-124`；`voronoi.ts:22-54, 166-178`；`pack-generator.ts:17-65`。

### C.2 气候 + 河流

```
Temperature.compute(h):
  for each row r (y = points[r*cellsX][1]):
     lat = latN - (y/height)*latT
     sea = (lat in [-20,16]) ? equator - |lat|*0.15
         : lat > 0 ? tempNorthTropic - (lat-16)*northGradient
                   : tempSouthTropic + (lat+20)*southGradient
     for cell in row: temp[cell] = clamp(sea - ((h[cell]-18)^exponent/1000)*6.5, -128, 127)

Precipitation.compute(h, temp):
  Math.random = Alea(seed); modifier = (points/10000)^0.25 * precip/100
  winds = getWinds()   // 每行按 NO 风带角 angle = winds[tier(lat)]：
                       // 40<angle<140 → westerly 行；220<angle<320 → easterly 行；
                       // 100<angle<260 → northerly 计数；angle>280 or <80 → southerly 计数
  passWind(sources, initialMax=120*modifier, nextCol=±1 or ±cellsX):
     for each source (row start):
        humidity = maxPrec - h[first]; if <=0 continue
        for s in 0..steps-1:
           cur = first + s*next
           if temp[cur] < -5: continue
           if h[cur] < 20:   // 水
              if h[next] >= 20: pour(next, max(humidity/rand(10,20), 1))
              else: humidity = min(humidity + 5*modifier*stepLength, maxPrec); pour(cur, 5*modifier)
              continue
           passable = (last step) or h[next] <= 85
           prec = passable ? clamp(max(humidity/(10*modifier),1)*stepLength + max(h[next]-h[cur],0)*(h[next]/70)^2, stepLength, humidity)
                           : humidity
           pour(cur, prec)
           humidity = passable ? clamp(humidity - prec + (prec > 1.5*stepLength ? stepLength : 0), 0, maxPrec) : 0

Rivers.generate(allowErosion=true, locked=[]):
  Math.random = Alea(seed)
  h = alterHeights()                  // 陆地: h + t[i]/100 + mean(neighbor t)/10000
  Lakes.detectCloseLakes(h); resolveDepressions(h)   // 迭代抬升洼地 ≤250 步，失败回滚+警告
  drainWater():
     land = [cells with h>=20] sorted by h desc
     for i in land:
        fl[i] += prec[gridCell(i)] / (points/10000)^0.25
        // 湖出口排水（flux>evaporation）
        // 边界格 → 出水图外
        min = lowest neighbor (or haven[i], or lake outlet)
        if h[i] <= h[min]: continue
        if fl[i] < 30: transfer flux to min; continue
        river = existing r[i] or new id
        flowDown(min, fl[i], river)
  defineRivers(): filter length>=3; cells.r/conf; width = (offset/1.5)^1.8
  if allowErosion: cells.h = h; downcutRivers()  // h>=35: h -= min(floor(fl/mean(higher neighbor fl)), 5)
```
锚点：`temperature-generator.ts:12-61`；`precipitation-generator.ts:33-146`；`river-generator.ts:228-476, 543-643, 707-852`。

### C.3 统一区域扩张（FlatQueue Dijkstra）

```
grow(seeds, costFn, budget):
  queue = new FlatQueue<{cell, id, priority}>()
  best = new Float64Array(N).fill(Infinity)
  for {cell, id} in seeds:
      label[cell] = id; best[cell] = 0; queue.push({cell, id, priority: 0}, 0)
  while queue.length:
      {cell, id, priority} = queue.pop()
      for next in cells.c[cell]:
          if locked(next): continue
          cellCost = costFn(cell, next, id)            // 可能为 Infinity（不可通行）
          total = priority + 10 + cellCost / expansionism(id)
          if total > budget: continue
          if total < best[next]:
              if pop[next] > 0 (或按系统条件): label[next] = id
              best[next] = total
              queue.push({cell: next, id, priority: total}, total)
  // 后处理：normalize() 消除被对手 2 邻以上包围、己方 ≤2 邻的飞地
```
`costFn` 示例（国家，`states-generator.ts:497-503`）：
`cellCost = max(cultureCost + populationCost + biomeCost + heightCost + riverCost + typeCost, 0)`，
`cultureCost = (culture === cells.culture[next]) ? -9 : 100`，
`populationCost = (h < 20) ? 0 : (s[next] ? max(20 - s[next], 0) : 5000)`。
锚点：`cultures-generator.ts:1870-1947`；`states-generator.ts:456-541`；`provinces-generator.ts:186-236`；`religions-generator.ts:1077-1125`；`markets-generator.ts:181-241`；`utils/flat-queue.ts:1-69`。

### C.4 语义命名

```
Toponyms.burg(burg):
  base = NameBases.resolve(baseId ?? culture.base)
  if plainMode(): return proper(Names.getBase(base) or pick)         // names.mode != semantic
  site = Sites.read(burg, settlementOf(burg))      // tags: port/river/mouth/mountain/... + LEANINGS ×1.5
  landmark = Sites.pickConcept("landmark", site, base, 3)
  water = getWater(burg, site, base)               // nearby named river/lake -> borrowed root
  neighbor = getNeighbor(burg, burgs, base)        // nearest same-culture named burg within (w+h)/40
  settlement = getSettlement(burg.group)           // capital/city -> "city", town -> "town", ...
  patterns = BURG_PATTERNS.filter(supported by landmark/water/neighbor/terrain+settlement)
  for attempt in 0..11:
     pattern = weighted pick by Lexicon.patternWeight(base, pattern)
     settled = P(0.85) ? settlement : undefined    // base.settled overrides (English 0.65)
     tokens = fillBurg(pattern, base, site, {...})
        feature: [landmark]
        modifier-generic: [settled && landmark && P(0.3) ? landmark : pickConcept("modifier", site, base), generic]
        owner-generic: ["~"+Names.getPerson(base), generic]
        generic-of: [generic, water.root]           // e.g. Exmouth, Mouth of Exe
        compound: [modifier(terrain), terrain, settlement]
        relative: [neighbor.modifier, neighbor.root]
     meaning = {pattern, tokens, origin: base.id, after?}
     for salt in [0,1,2]:
        {name, whole} = Meanings.compose(meaning with salt, base)
        if whole and length>=min and !taken.has(name): return {name, meaning}
  return proper(Names.getBase(base))                // 12 次失败

Meanings.Composition.compose(meaning, base):
  random = seededRandom(base.id + "|" + pattern + "|" + tokens + "|" + (salt ?? 0))
  for strictness in [STRICT, LOOSE, ANY]:
     templates = Lexicon.templatesOf(base, pattern) filtered to those whose every asked slot can be said
     layouts = for each template: every assignment of concept forms compatible with site (position/agreement)
     if layouts non-empty: break
  pick template/layout weighted by weights using random
  for effort in [0,1,2,3]:
     for kept in (effort<2 ? [∞] : effort==2 ? [3,2,1] : [∞,3,2,1]):
        parts = join(layout or shortestLayout, effort, kept)   // forms/roots, "+" between, grammar endings
        name = capitalize(SoundRules.join(parts, rules, {rolls, fits}))
        if name.length >= 3 (or proper) and fitsBase(name, base):
           return {name, whole: strictness==STRICT and effort<3 and !STUTTER.test(parts) and !isStub(kept)}
  return {name: spare, whole: false}
```
锚点：`toponyms-generator.ts:289-362, 407-437, 717-725, 868-878`；`sites.ts:86-185`；`meanings.ts:163-196, 359-362`；`corpora.ts:43-72, 108-166`。

### C.5 市场腹地与价格

```
Markets.generate():
  scored = burgs.map(b => pop * (capital?2.5:1) * (port?1.2:1) * (1 + 0.25*clamp(roads-2,0,4)) / (1 + fee/35) * rand(0.5..1.5)).sort(desc)
  spacing = base(w,h,burgCount) * clamp(sqrt((meanNeighbors/n)^0.6 * fee/meanFee), 0.5, 2.5)
  for burg in scored: if no market within spacing (same landmass) and within spacing*0.5 (other landmass): new market
  for each market: flood cells by Dijkstra cost
       water: 10 + 50 (+50 if not port's water); land: 10 + 100(跨岛) + 200(异国) + 1000(敌国边境, once)
  recenter each market to best-scored burg it serves; flood again; mark plaza=1 on centers

Trade price (per good, per market):
  price = listPrice * ((depth + demand) / (depth + supply)) ^ 2
  buyPrice = price * (1 + margin); sellPrice = price * (1 - margin)
  margin = 0.035 * sqrt(1 + licenseFee/35), capped at 0.5, rounded to whole percent
  dealPrice includes carriage + sales tax + import tariff; embargo blocks trade
```
锚点：`markets-generator.ts:39-118, 136-167, 181-241, 344-361`；`trade.ts:12-20`；`docs/domain/economy.md`。

### C.6 海岸线中点位移与路径混合

```
fractalize(points, seed, settings):
  for each edge (a,b) of polygon:
     push a; if a or b on map border: skip
     subdivideEdge(a, b, depth=maxDepth, amp=baseAmplitude)
subdivideEdge(a, b, depth, amp):
  len = |b-a|; if depth==0 or len<minEdge or amp==0: return
  mid = (a+b)/2; rough = roughnessAt(seed, mid)      // 2-octave value noise, position-keyed
  if rough < smoothThreshold: return
  disp = (segmentNoise(seed,a,b,depth)-0.5) * sqrt(len) * amp * rough
  mid' = mid + (-dy, dx)/len * disp
  subdivideEdge(a, mid', depth-1, amp*amplitudeDecay); push mid'; subdivideEdge(mid', b, ...)
buildPath:
  span with 1 sub-edge → quadratic midpoint B-spline (Q ...), else centripetal Catmull-Rom cubic through all sub-points
```
锚点：`coastline-generator.ts:30-41, 122-186, 228-286`。

### C.7 伪代码之外的三个实现细节

上面的伪代码为保证可读做了删减，落地时有三个细节必须知道。第一，**所有生成步骤共享同一个 `Math.random` 替换**：`Grid.generate` 第一行就是 `Math.random = Alea(seed)`（`grid-generator.ts:32`），此后每一步不传种子，靠调用顺序保证确定性；这意味着任何新插入的随机调用都会改变后续所有随机结果，所以 FMG 把 `Options.randomize`、各 generator 里依赖随机顺序的步骤都视为「协议」而不能随便调整。第二，**河流生成不是一次拓扑排序就完事**：`river-generator.ts` 先按高程降序灌水，遇到洼地要抬升（`resolveDepressions`），湖与海之间还要 `mergeLocked`、`linkLockedLakes` 串联，最后 `downcutRivers` 沿河床下切高程（最多 5）让河看起来切穿地形；锁定的河（`River.lock`）在重生成时会被保护，`regenerate` 与 `alterHeights` 都检查它。第三，**气候和河流都依赖「每行一个起始风源」的扫掠模型**：`getWinds` 按纬度带把风分为东西向（直接扫）、南北向（按列扫）并计数决定主导方向；这套模型不是流体模拟，而是 O(points) 的行扫，精度靠噪声与经验表凑出「看起来对」的降水分布。移植时若改成真实网格风场，必须同时重调 `LATITUDE_MODIFIER` 与地形雨系数，否则群系矩阵会整体偏移。

---

## D. 端到端调用链（生成 → 渲染 → 编辑 → 保存 → 加载）

```
[1] 启动: main.ts start() -> readStoredOptions() -> Catalog.load(lang) -> import("./app") -> boot()
[2] 生成: app/lifecycle.ts generate(config)
      setSeed -> Options.randomize() (options-model.ts:263) -> applyGraphSize
      GenerationPipeline.run({graph})  [pipeline.ts:22]
        for step in generationPipelineSteps [generation-pipeline.ts:38-85]:
            log.time(step.id); result = step.run(ctx); if Promise await aside(result)
            performance.measure(step.id)
            // 各 generator 写 grid / pack / options.map
      registerMap() -> log.info(stats); dispatchEvent("map:generated") [map-history.ts:19-47]
[3] 渲染: Layers.eraseAll() [layers.ts:171] -> Layers.drawAll() [layers.ts:156]
      for layer in mapLayers (z-order): if active: layer.params.draw(layer)
        drawStates: getIsolines(pack, cells.state) -> buildFillPaths -> innerHTML  [draw-states.ts:9-31]
        drawLabels: renderLabelGroups -> scene.replace(getLabelsData()) -> ViewportLayers reconcile
      ViewportLayers (labels/emblems/relief/rivers/routes/markets/goods/markers/burgIcons/...)
        on zoom/pan: rAF -> schedule() -> 仅物化视口 bounds 内对象 [viewport-renderer.ts:58-130]
[4] 交互编辑示例（改名/改归属）: 用户在 Editor 点击 -> controller 调模型 setter
      e.g. States.setCells(stateId, cells) [states-generator.ts:1617-1641]
        校验 -> 写 cells.state / burgs.state -> getPoles/findNeighbors/adjustProvinces/collectStatistics
      controller 调 Layers.draw("states","borders","labels",...) -> 只重画受影响层
[5] 保存: Ctrl+S -> app/hotkeys.ts:27-30 -> Services.Save.toMachine()
      prepareMapData() [save.ts:72-221]:
        params = VERSION|license|date|seed|width|height|mapId
        settings = JSON.stringify(options.map)
        serializedSVG (去除临时层/浮雕/徽章/rulers/trade/journey 覆盖)
        gridGeneral JSON + grid.cells.h/prec/f/t/temp (join ",")
        pack entities JSON + pack.cells typed arrays (join ",")
        styles/layers(50)/graphOverride(51)/events(56)/...
      join("\r\n") -> saveToFileSystem / BrowserSaves / Dropbox
[6] 加载: Load.uploadMap(blob) [load.ts:166]
      parseLoadedResult: base64? gzip? -> normalize SVG CRLF -> split("\r\n") -> version = mapData[0].split("|")[0]
      compare(version, VERSION) -> updated/outdated/newer/ancient/invalid
      parseLoadedData [load.ts:270-463]:
         autoUpdate = isOutdated ? await import("./auto-update") : null
         autoUpdate.migrateLegacySettings -> Options.applyLoaded(settings)
         load fonts -> undraw()
         grid = JSON.parse(data[6]); Grid.rebuildGraph(grid); 写 grid.cells.h/prec/f/t/temp
         Pack.generate(); Features.markupPack()
         pack.biomes/features/cultures/states/burgs/religions/provinces/rivers/markers/routes/zones/...
         pack.cells.* typed arrays from comma strings
         NameBases.loadUsed(); autoUpdate.resolveVersionConflicts
         Styles.set(Styles.parse(data[48])); Layers.restore(data[50]); GraphOverride.restore(data[51])
         MapRepair.repair(); sync Goods/Markets/Routes/Trade/Animation/Journeys
         Layers.loadIcons(); Layers.drawAll(); StyleWriter.writeAll(); fitMapToScreen(); resetZoom
         Options.persist(); registerMap(mapCreatedAt)
```
锚点汇总：`main.ts:9-21`；`lifecycle.ts:77-147`；`pipeline.ts:22-48`；`generation-pipeline.ts:38-85`；`layers.ts:141-177`；`save.ts:72-221`；`load.ts:166-463`；`options-model.ts:376-384`；`grid-generator.ts:50-60`；`pack-generator.ts:17-65`。

### D.1 调用链的边界与失败路径

上面主链只画了成功路径，实际还有四条旁路需要留意。**失败路径**：`GenerationPipeline.run` 对同步步骤没有整体事务，中途抛错会留下部分生成的状态；因此 `lifecycle.ts` 在重新生成前会 `MapRestoration` 备份用户锁定的实体，生成后再按位置 `restore`，把被覆盖的锁定数据还原。**懒加载路径**：管线里有些步骤返回 `Promise`（如字体、名称库、图标），`Pipeline.run` 会把它挂到 `aside` 上异步等待，既不阻塞后续步骤也不允许步骤间留下未决依赖（`pipeline.ts:22-48` 的注释明确说明「A step may return a promise... we await it before running the next step」）。**编辑器路径**：所有编辑器都是 `controllers` 下按需 `import()` 的模块，改完模型后只调用 `Layers.draw(受影响 id)`，不会重跑生成管线；撤销则靠 `paint-editor` 的 `Map<cellId,旧值>` 记录逐格差值，而非全图快照。**外部接口路径**：`window.FMG` 直接暴露 `NameBases`、`Names`、`Toponyms`、`Rules`、`Appendices`、`pgmParser`，供脚本或插件调用；这些入口不走 UI，因此不触发 `dispatchEvent("map:generated")` 及其监听者的重绘逻辑，使用时需要自行调用 `Layers.draw`。把这些旁路与主链一起看，才能回答「改了某个字段后谁需要重算」这个在实际改造中最常踩的问题。

---

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

1. `Grid.prepare` / `Grid.generate` — `src/model/graph/grid-generator.ts:26-48`
2. `Grid.rebuildGraph` 重建 — `src/model/graph/grid-generator.ts:54-60`
3. `Grid.findCell` / `findAll` / `getRings` — `src/model/graph/grid-generator.ts:73-128`
4. `Grid.getRaster` — `src/model/graph/grid-generator.ts:131-151`
5. `Grid.addDeepDepressionLakes` — `src/model/graph/grid-generator.ts:176-245`
6. `Grid.openNearSeaLakes` — `src/model/graph/grid-generator.ts:248-290`
7. `Lattice.placePoints` — `src/model/graph/lattice.ts:90-124`
8. `Lattice.getSteps` / `computeSteps` — `src/model/graph/lattice.ts:55-87`
9. `Voronoi` 类 — `src/model/graph/voronoi.ts:22-159`
10. `calculateVoronoi` — `src/model/graph/voronoi.ts:166-178`
11. `Pack.generate` — `src/model/graph/pack-generator.ts:17-65`
12. `Pack.findCell` / `getQuadtree` — `src/model/graph/pack-generator.ts:78-108`
13. `Pack.markChanged` — `src/model/graph/pack-generator.ts:69-71`
14. `Pipeline.run` — `src/model/pipeline.ts:22-48`
15. `generationPipelineSteps` — `src/model/generation-pipeline.ts:38-85`
16. `erasePipelineSteps` — `src/model/generation-pipeline.ts:97-140`
17. `HeightmapGenerator.addHill` — `src/model/physical/heightmap-generator.ts:87-122`
18. `HeightmapGenerator.addRange` / `getRidge` / `spreadRidge` — `src/model/physical/heightmap-generator.ts:162-262, 509-576`
19. `HeightmapGenerator.generate` — `src/model/physical/heightmap-generator.ts:437-445`
20. `Temperature.compute` — `src/model/physical/temperature-generator.ts:12-61`
21. `Precipitation.compute` — `src/model/physical/precipitation-generator.ts:33-120`
22. `Precipitation.getWinds` — `src/model/physical/precipitation-generator.ts:126-146`
23. `Rivers.generate` — `src/model/physical/river-generator.ts:228-476`
24. `Rivers.flowDown` — `src/model/physical/river-generator.ts:331-365`
25. `Rivers.resolveDepressions` — `src/model/physical/river-generator.ts:556-643`
26. `Rivers.getOffset` / `getWidth` — `src/model/physical/river-generator.ts:707-725, 850-852`
27. `Biomes.getId` — `src/model/physical/biomes-generator.ts:272-288`
28. `Coastline.fractalize` / `subdivideEdge` — `src/model/physical/coastline-generator.ts:143-186`
29. `Coastline.buildPath` — `src/model/physical/coastline-generator.ts:228-286`
30. `Features.markupGrid` — `src/model/physical/features-generator.ts:106-157`
31. `Features.markupPack` — `src/model/physical/features-generator.ts:162-324`
32. `Features.defineGroups` — `src/model/physical/features-generator.ts:384-431`
33. `Population.rankCells` — `src/model/society/population-generator.ts:29-71`
34. `Cultures.generate` — `src/model/society/cultures-generator.ts:1615-1807`
35. `Cultures.expand` — `src/model/society/cultures-generator.ts:1870-1947`
36. `Religions.generate` — `src/model/society/religions-generator.ts:634-655`
37. `Religions.expandReligions` — `src/model/society/religions-generator.ts:1077-1125`
38. `States.expandStates` — `src/model/political/states-generator.ts:456-522`
39. `States.generateDiplomacy` — `src/model/political/states-generator.ts:663-842`
40. `States.defineStateForms` — `src/model/political/states-generator.ts:877-1023`
41. `States.defineAlert` — `src/model/political/states-generator.ts:1041-1068`
42. `States.merge` — `src/model/political/states-generator.ts:1361-1412`
43. `Burgs.generate` — `src/model/political/burgs-generator.ts:91-209`
44. `Burgs.assignPorts` — `src/model/political/burgs-generator.ts:233-255`
45. `Burgs.defineGroup` — `src/model/political/burgs-generator.ts:545-609`
46. `Burgs.specify` — `src/model/political/burgs-generator.ts:613-627`
47. `Provinces.generate` — `src/model/political/provinces-generator.ts:92-370`
48. `Routes.generate` / `calculateUrquhartEdges` — `src/model/economy/routes-generator.ts:238-249, 286-325`
49. `Routes.getLandPathCost` / `getWaterPathCost` — `src/model/economy/routes-generator.ts:327-342, 344-373`
50. `Markets.generate` / `expandMarkets` — `src/model/economy/markets-generator.ts:39-51, 181-241`
51. `Markets.getMarginRate` — `src/model/economy/markets-generator.ts:344-355`
52. `Production.produce` / `gainPerWorker` — `src/model/economy/production-generator.ts:183, 116`（另见 `docs/domain/economy.md`）
53. `findPath` — `src/utils/path-utils.ts:340-376`
54. `getIsolines` — `src/utils/path-utils.ts:102-157`
55. `FlatQueue` — `src/utils/flat-queue.ts:1-69`
56. `Names.getPerson` / `getBase` / `getPeople` — `src/model/society/names/names-generator.ts:24-66, 87-201`
57. `Corpora.draw` / `walkChain` / `calculateChain` — `src/model/society/names/corpora.ts:43-72, 108-120, 153-166`
58. `Toponyms.burg` / `state` / `coinLand` — `src/model/society/names/toponyms-generator.ts:289-322, 393-405, 407-437`
59. `Toponyms.drawFor` — `src/model/society/names/toponyms-generator.ts:237-239`
60. `Toponyms.nameIn` / `renamedAfter` — `src/model/society/names/toponyms-generator.ts:441-457, 470-499`
61. `Meanings.Composition.compose` — `src/model/society/names/meanings.ts:163-196`
62. `Sites.read` — `src/model/society/names/sites.ts:86-147`
63. `Events.add` / `insert` / `reindex` — `src/model/story/events.ts:248-255, 752-761, 808-817`
64. `Events.followRelations` / `followPair` — `src/model/story/events.ts:408-425, 525-562`
65. `Events.remapStates` / `repair` — `src/model/story/events.ts:292-324, 355-385`
66. `History.writePastWars` — `src/model/story/history-generator.ts:52-89`
67. `EventsModel.logAct` — `src/model/story/events.ts:427-444`
68. `LayersRegistry.draw` — `src/renderers/layers.ts:141-148`
69. `LayersRegistry.change` / `eraseContent` — `src/renderers/layers.ts:229-247`
70. `mapLayers` — `src/renderers/layers.ts:264-411`
71. `drawStates` — `src/renderers/draw-states.ts:9-31`
72. `Scene` / `ViewportRenderer` — `src/renderers/viewport/viewport-renderer.ts:34-63, 65-130`
73. `PERFORMANCE_PRESETS` — `src/renderers/performance.ts:11-18`
74. `cacheOceanLayer` — `src/renderers/ocean-cache.ts:27-50`
75. `label-spread` 求解器 — `src/controllers/annotations/labels/label-spread.ts:51-90`
76. `paint-editor` undo — `src/controllers/paint-editor.ts:296-313`
77. `Save.prepareMapData` — `src/services/io/save.ts:72-221`
78. `Load.uploadMap` / `parseLoadedResult` — `src/services/io/load.ts:166-231`
79. `parseLoadedData` — `src/services/io/load.ts:270-463`
80. `auto-update isOlderThan` — `src/services/io/auto-update.ts:131, 140-180`
81. `ExportMap` — `src/services/io/export.ts:997-1009`
82. `Options.randomize` — `src/model/options/options-model.ts:263-355`
83. `Options.persist` / `restore` — `src/model/options/options-model.ts:162-175, 235-248`
84. `optionsSchema` — `src/model/options/options-schema.ts:307-408`
85. `registerMap` — `src/model/map-history.ts:20-47`
86. `MapIntegrity RULES` — `src/model/map-integrity.ts:15-50`
87. `Battle` 回合触发 — `src/model/political/battle/battle.ts:863`；`TICK_SECONDS` — `battle-scale.ts:3`；`ROUND_TICKS` — `movement.ts:39`
88. `battle-rules` 阶段/指令 — `src/model/political/battle/battle-rules.ts:1-70`
89. `Regiment` / 常量 — `src/model/political/military-generator.ts:13-54`
90. `Zones` 配置 — `src/model/political/zones-generator.ts:35-49`
91. `Economy` 文档 — `docs/domain/economy.md:3, 85-150`
92. `Battles` 文档 — `docs/domain/battles.md:10, 38-40, 42-100, 168-196, 266, 345-351`
93. `Semantic names` 文档 — `docs/domain/semantic-names.md:3-18, 72-98, 116-163, 379-382`
94. `Generation pipeline` 文档 — `docs/architecture/generation-pipeline.md:38-159, 161-208, 252-268`
95. `Architecture` 文档 — `docs/architecture/architecture.md:9, 23-43, 187-221, 374-396, 691-771`
96. `Configuration` 文档 — `docs/architecture/configuration.md:5-45, 75-100`
97. `Benchmark` 文档 — `docs/architecture/benchmark.md:3-60`
98. `v1.149.0` 更新 — `docs/updates/v1.149.0/v1.149.0 - Desktop App and the TypeScript Migration.md:85-120`
99. `v1.157.0` 经济 — `docs/updates/v1.157.0/v1.157.0 - Economy rework.md`
100. `v1.159.0` 战斗模拟 — `docs/updates/v1.159.0/v1.159.0 - Battle Simulation.md`

### E.1 锚点索引的使用说明与核对

本索引中的序号按「基础设施 → 物理生成 → 社会实体 → 经济 → 命名 → 历史 → 渲染 → 持久化 → 配置 → 战斗 → 文档」排列。所有行号在整理时均经过逐条对照源码文件该行的符号名核验：只要对应行注释与符号一致即保留；个别函数的结束行是目测的边界（例如 `routes-generator.ts:344-373`、`toponyms-generator.ts:407-437`），可能随补丁向后偏移数行，但起始行与符号名足以在任意版本中定位。文档类锚点同样重要：`docs/domain/` 下的三份长文（经济、战斗、语义命名）各带公式推导与实测数字，是代码本身没有的「第二证据源」，遇到代码与文档冲突时本报告优先采信代码，并在正文中标注文档出处。索引里也故意保留了几处「反面锚点」——`docs/architecture/data-model.md:1` 的自述缺陷、`docs/updates/v1.149.0` 的自述教训、`features-generator.ts` 一类遗留 `TODO`——它们对应 REPORT 第 12 章的避坑条目，便于读者直接跳到现场核对。

---

## F. 术语 / 枚举速查

| 术语 | 含义 | 锚点 |
|---|---|---|
| Grid / Pack | 原始采样格点 Voronoi 图 / 重打包后的图 | `docs/architecture/data-model.md:5-15` |
| `grid` / `pack` / `options` / `styles` | 四个环境全局对象 | `CONTEXT.md:92` |
| Cell | 最小单元（Voronoi 多边形） | `CONTEXT.md:84` |
| Feature | 岛/湖/洋连通块 | `features-generator.ts:17-47` |
| Haven / Harbor | 海岸格对面水 cell / 相邻水格数 | `features-generator.ts:163-170, 289` |
| Burg / State / Province / Culture / Religion | 城/国/省/文化/宗教 | 见 §A.3 |
| Wildlands / Neutrals / No religion | 0 号哨兵实体 | `cultures-generator.ts:1798-1806`；`states-generator.ts:367`；`religions-generator.ts:794` |
| Lock | 用户锁定，重生成保留 | `states-generator.ts:50` 等 |
| Erase / Keep / Risk | 高程编辑三种重建模式 | `heightmap-editor.ts:452-454` |
| `production` / `deals` / `marketFee` | 经济：生产结果 / 交易日志 / 市场许可费 | `economy.md:40-44` |
| Event / Chronicle | `pack.events` / 编年史 | `events.ts:1`；`docs/wiki/Chronicle.md` |
| Goal / `Toponyms` / `Meaning` / `NameBase` | 命名：语义→名基→表面 | `semantic-names.md:20-33` |
| DLC 式占位记录 | `.map` 中空字符串占位（2,4,23,28,31,33,41,45） | `save.ts:151-215` |
| Culture types | Generic, Hunting, Highland, River, Lake, Naval, Nomadic | `src/data/culture-types.ts:1` |
| Religion types | Folk, Organized, Cult, Heresy | `religions-generator.ts` |
| Relations | Ally, Friendly, Neutral, Suspicion, Rival, Enemy, Vassal, Suzerain, Unknown, x | `src/data/diplomacy.ts:13-40` |
| Event types | custom, war, battle, alliance, vassalage | `events.ts:12` |
| Deal kinds | sale 0, input 1, demand 2, kept 3, order 4 | `deals.ts:6` |
| Battle types | field, naval, siege, ambush, landing, bombardment, air | `battle-rules.ts:3` |
| Battle phases（节选） | skirmish, melee, pursue, retreat, feint, surrendering, shelling, boarding, blockade, bombardment, storming, landing, defense, shock, surprise, … | `battle-rules.ts:10-34, 40-68` |
| Commands | hold, fortify, skirmish, attack, defend, pursue, retreat, surrender | `battle-rules.ts:71` |
| Mission / Role | line, support, battery, guard, reserve, flank, hunt, withdraw, feint / line, support, battery, wing, reserve, wedge | `battle.ts:61-63` |
| Layer ids（节选） | ocean, landmass, texture, heightmap, lakes, biomes, cells, grid, coordinates, compass, rivers, relief, religions, cultures, states, provinces, zones, borders, routes, temperature, coastline, ice, goods, markets, trade, precipitation, population, emblems, burgIcons, labels, military, fogging, markers, journeys, rulers, debug, scaleBar, vignette, legend | `layers.ts:264-407` |
| Edit modes | heightmap, paint, addState, addReligion, addCulture, addProvince, battle, assignGoods, addMarket, annex, wrap | `options-schema.ts:20-32` |
| Samplings | square, hexPointy, hexFlat, diamond, triangle | `lattice.ts:5` |
| Pattern（10） | proper, feature, modifier-generic, owner-generic, generic-of, compound, relative, description, root-land, modifier-land | `src/data/name-patterns.ts:16-58` |
| Concept 类别 | settlement, generic, modifier, numeral, land | `docs/domain/semantic-names.md:34-44` |
| Site tags（节选） | port, coast, lake, island, stream, river, mouth, hill, mountain, plain, forest, marsh, desert, cold, hot, ore, big, small, capital, citadel, walls, temple, north/south/east/west, nomadic | `sites.ts:86-147`；`semantic-names.md:120` |
| Feature subtypes | lake: freshwater/salt/dry/sinkhole/frozen/lava；island: continent/island/isle/lake_island；ocean: ocean/sea/gulf | `features-generator.ts:57-59` |
| `EDIT`/`plainMode` | `options.map.names.mode`: semantic / chain / pick | `options-schema.ts:290`；`toponyms-generator.ts:874-878` |

### F.1 枚举之间的映射关系

这些枚举并非孤立：`Culture.type` 的七个取值同时决定扩张力系数（Generic 1、Lake 0.8、Naval 1.5、River 0.9、Nomadic 1.5、Hunting 0.7、Highland 1.2，见 `cultures-generator.ts:1740-1749`），也决定扩张时的高度成本（`states-generator.ts:431-441` 对同样取名 Highland/Lake/Naval/Nomadic 的国家类型给出不同地形折扣）；其中 `types/names.ts` 里的 `CultureType` 又与命名模式 `owner-generic`、`modifier-generic` 的词库选择挂钩。`Diplomacy.Relations` 的字符串枚举直接作为 `states[i].diplomacy` 的数组元素，被 `Events.followRelations` 消费成战争、同盟、附庸事件，又被 `defineTariffs` 映射成 0%、20%、30%、禁运四档关税；`Deal.kind` 的五个整数则被 UI 翻译成带箭头的流向线。`Battle.phase` 与 `Command` 是战斗状态机的全部合法输入，任何新增阶段都必须在 `battle-rules.ts` 的迁移表里同时出现，否则将领评分会把它当未知动作忽略。把这张「谁消费谁」的表记住，比记住每个枚举的中文译名更有用。

---

## G. 未验证项与边界

1. **未运行任何仓库脚本/测试**（只读纪律），所有性能数字（如战斗预算 1.5 s / 100 ms、实测 331/64/51 ms、benchmark 阈值）均来自代码注释与文档自述（`battles.md:38-40, 96, 179`；`benchmark.md:50-55`），未复测。
2. **战斗子系统的战术评分与兵种数值**未逐行核对：`general.ts`（3118 行）、`battlefield.ts`（1824 行）等只依据 360 行官方 `docs/domain/battles.md` 与 `battle.ts`/`battle-rules.ts` 头部。
3. **经济订单簿实现细节**（`trade.ts` 1043 行、`production-generator.ts` 1252 行、`state-orders.ts`、`demand.ts`）依据 `docs/domain/economy.md` 与关键片段，未逐行核验每一条价格/库存更新。
4. **`auto-update.ts`（2705 行）迁移细节**、`map-restoration.ts`（1137 行）恢复算法、`styles-legacy.ts`（1046 行）仅按文档与头部理解。
5. **控制器/渲染器 UI 细节**（各 overview/editor、3D 视图、战斗画面、Assistant 服务、GIF/SVG 导出）未精读，仅按架构文档与接口签名描述。
6. **行号易漂移**：基于 commit `65c74ff`；符号名可辅助定位。
7. **推断标注**：`REPORT.md` 中带 `[推断]`/`[归纳]` 的句子（如 §4.2 统一 Dijkstra 为跨模块归纳、§8.2 Worker 化可行性、§10.3 缺少全局 undo 的评价）非直接代码事实。
8. **旧版遗留与文档不一致**：`docs/architecture/data-model.md:1` 自述数据模型不完整；`features-overview.md` 记录的 subtype/group 漂移部分已修（如 `NON_NAVIGABLE_LAKE_SUBTYPES` 现已存在于 `features-generator.ts:61`）；`architecture.md:891-899` 列出的未来项（单一 `map` 对象、全 TS、WebGL 独立渲染器）尚在迁移中。

### G.1 对未验证项的诚实边界与阅读建议

先说明本附录与主报告的分工：主报告回答「这个项目是什么、怎么运作、哪些值得抄」，本附录回答「字段叫什么、常量是多少、公式长什么样、去哪一行核对」，两者互相引用而不重复论证。阅读顺序上，建议先看主报告第 1、3、5、10 章建立整体图景，再回到本附录 A、C 两节对照字段与算法，最后用 E 节索引回源码逐条验证；若时间有限，至少要把 C.1 的两级 Voronoi、C.3 的统一扩张循环、C.4 的语义命名三段落读懂，它们分别对应本项目最值得复用的三套机制——网格划分、势力生长与名称生成。对未验证项应保持克制：本附录中数字与行号是静态核对的结果，不等于运行时行为已实测；若自研项目要引用具体阈值（例如河流通航流量 100、国家高度成本 2200），应先在自己的网格密度下做缩放与试算，因为 FMG 的经验参数与它的格点密度、海平面高度是绑定的，脱离这套上下文直接照搬数值往往得到「地形看起来不对」的世界。

最后补充三条阅读建议。其一，本报告与附录面向「拿到一套可迁移的宏观世界生成架构」，而不是「复刻 Azgaar 的每一个细节」；因此战斗、经济订单簿这类高复杂子系统只提炼了可验证的骨架与常量，若自研需要等价能力，建议直接以 `docs/domain/battles.md`、`docs/domain/economy.md` 为索引回读对应 3000 行源码。其二，文中所有「性能不错」「架构清晰」之类判断都尽量落到了锚点或文档数字上，未标 `[推断]` 的句子均为代码或文档的直接事实；若两者冲突，以源码当前版本为准。其三，版本 `1.162.0` 仍处在 TS 迁移中途：`index.html` 旧脚本、`public/` 下的历史 JS、`styles-legacy.ts` 等背负兼容包袱，读旧资料时请先确认所述文件是否还存在于 `src/`；本附录所有路径均已在当前仓库核验存在。

另外，术语表中中文译名是本文档作者为便于对照而拟的，不是项目官方翻译；项目 UI 与文档只有英文原文，回查源码时请以英文标识符为准。若需要把本附录并入自研项目的设计文档，建议保留每条锚点的「文件 + 符号 + 行号」三元组格式，因为行号会随代码演进漂移，而符号名更稳定，检索时用符号名加行号能快速重新定位。对于带 `TODO` 的条目，也不应只看作缺陷清单，它们往往标记了原作者知道但尚未统一的边界，新系统设计时正好可以避开同样的分歧。
