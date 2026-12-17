# 专题 18：世界生成器与地图工具：Voronoi、地图编辑、命名与可视化

> 专题定位：从种子到可编辑、可命名、可分层可视化的“地图工作台”——把网格选型、高度与河流、命名生成器、图层渲染、撤销/重做、导入导出与程序化城市布局收拢成一套可迁移到《新世界盒》的工程方案 | 核心相关项目：25-fantasy-map-generator、26-worldengine、04-songs-of-foss、05-stella-dei、02-gaia-maker、w01-gleba-itch、w02-stella-dei-itch、01-ashfolk、03-worlds、37-procgen-links、32-worldbox-mcp、33-zhulu-rebuild、11-porcupine-fork、12-mindustry、19-citybound、16-veloren、08-dwarfcorp、06-rim-rs、13-widelands、20-powder-toy、36-df-structures、27-neighborly | 置信度：高（核心机制有源码级或官方反编译笔记锚点；WorldBox 内部生成/图层实现不可见，w01 为闭源自述）

## 一句话结论

《新世界盒》首版不追 Voronoi/球面，也不做逐格 SVG：以 **1024² 方形瓦片 + 64×64 逻辑区 + 256² 粗格气候场** 为核心，生成期走“步骤表管线 + 每步子种子冻结 + 分位阈值/数据表”，编辑期走“单一写入口 + 脏区 + 分级局部重算 + 命令式撤销”，表现层走“覆盖层注册表 + 每格标量→调色板 LUT + 分块纹理/着色器批渲染”，命名走“语义（pattern+tokens）+ 词库（NameBase）+ 盐值去重”两步法。

## 执行摘要（≤600 字）

20+ 个相关项目的共识非常集中。第一，世界生成是**生成期固定顺序的步骤表管线**，每步拥有独立子种子或 `hash(seed, 用途, 位置)` 随机，不依赖隐式全局 `Math.random`（25、26、04、02、06、01）。第二，网格先选**规则方形瓦片**最划算——WorldBox 自身就是 `zone×64`、`WorldTile[,]` + 双层 `main_type/top_type` + 独立 `Height`（32）；两级 Voronoi（25）、测地球（05）、立方球（04、37）只在“球面或宏观不规则区划”场景值得。第三，水文走**优先队列填洼 + 高程降序单趟多流向汇流 + 流量阈值成河**（04、25、26、16、01），编辑后以去抖/有界重算而非每笔全图重跑（01 的 0.7 s 静默重算、25 的 Keep/Erase/Risk 三模式）。第四，命名以 25 的 `Meaning（pattern+tokens+salt）× NameBase` 两步法为最佳范式：78 个语言词库、10 种构词模式、独立随机流、盐值重抽 12/48 次、最终编号兜底；03 的音系音节集与 33 的中文姓氏/城市词池可作词库来源。第五，表现层应把“图层注册表 + 整层批量写入 + 视口物化 + 隐藏即丢弃”当作下限：25 用 SVG 字符串 + 视口裁剪、03 用 `SetPixels32` 一次上传、12 用 30×30 分块 `ChunkMesh`、02/11 用“每格标量→调色板”热力叠加；《新世界盒》应改走 GPU 纹理/覆盖层 shader，而不是逐格对象或逐格 DOM。

最大分歧是 G06“科学模型 vs 程序化”：26 的“雨影”文档宣称未实现、05 温室项量纲错 10⁹、04 被作者自述为实验半成品，因此裁决为**轻物理 + 数据表 + 粗格求解**，不做完整板块/纳维-斯托克斯。首要行动：先定 1024² 瓦片 + 256² 气候格的数据契约，再落步骤表、命名两步法、覆盖层注册表与命令式编辑四件套。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 25-fantasy-map-generator | 两级 Voronoi、46 步步骤表、模板高度图 DSL、语义命名、38 图层 + 视口物化、局部撤销 | 强 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:31-48`、`src/model/graph/pack-generator.ts:17-65`、`src/model/generation-pipeline.ts:38-85` | 不规则网格 + 声明式管线 + 语义命名的产品级样本；无全局 undo、无 Worker |
| 26-worldengine | 9 阶段离线管线、100 子种子、分位阈值、Holdridge、GDAL/PNG 导出、古地图绘制 | 强 | `26-worldengine:worldengine/generation.py:218-233`、`worldengine/simulations/temperature.py:88-95`、`simulations/precipitation.py:31-45` | 子种子冻结与分位阈值值得抄；雨影/风向未实现；参数不完整入档 |
| 04-songs-of-foss | 百万格 Goldberg 球面、256² 粗格气候、降序 MFD 汇流、PNG 世界协议、44 地图模式 | 强 | `04-songs-of-foss:sote/libsote/world-generator.lua:171-227`、`sote/game/climate/climate-simulation.lua:35-275`、`sote/game/scenes/world-loader.lua:103-415` | PNG 高度图/水流/板块/岩性导入导出协议与调试图层体系最完整；运行期不可复现 |
| 05-stella-dei | 测地 icosphere（16 万点）、SoA 双缓冲、5 数据视图、F3 单点面板 | 强 | `05-stella-dei:src/utils.zig:66-195`、`src/simulation/planet.zig:204-232`、`src/states/play.zig:986-1046` | 球面网格与数据视图/单点调试的极简样板；气候量纲与并行有实锤缺陷 |
| 02-gaia-maker | 128×64 格、6 种叠加层 + 64 级色阶、3×3 角块、CursorMode/CursorAction、3×3 图集 | 强 | `02-gaia-maker:src/overlay.rs:38-106`、`src/draw.rs:532-544`、`src/screen.rs:33-45` | “全图单色 + 半透明热力叠加”与工具入口校验的 Rust/Bevy 参考 |
| w01-gleba-itch | 拓扑无关 tile 图、地转风 + 12 采样/年、crustmap/platemap/heightmap 三工作流 | 中（闭源） | `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:62-78`、`thread-15.body.txt:5-22`、`thread-17.body.txt:28-32` | 导入三工作流与拓扑接口的“产品级”设计；公式不可核 |
| w02-stella-dei-itch | 球面六邻域、6 工具、5 显示模式、点详情 | 中 | `w02-stella-dei-itch:reports/w02-stella-dei-itch/REPORT.md` | 与 05 同源；补充“最小神力集 + 场可视化”的交互基线 |
| 01-ashfolk | 640² 种子生成、笔刷地形编辑、0.7 s 消抖水文重算、生成指纹、增量镜像 | 强 | `01-ashfolk:src/generation/generation-fingerprint.ts:45-111`、`src/simulation/world/water-recomputation.ts:11,101-117`、`src/simulation/world/terrain-editing.ts:74-76` | 运行时地形编辑与水文重算的完整闭环；全图重算成本需分桶 |
| 03-worlds | 400×200 经纬格 9 步生成、程序化语言、40+ 叠加层、脏格增量、4× 纹理 | 强 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`、`Assets/Scripts/WorldEngine/Languages/Language.cs:265-340`、`Assets/Scripts/WorldEngine/Manager.cs:2624-2661` | 叠加层与脏格过滤、程序化音系命名的成熟范式 |
| 37-procgen-links | 球面 Delaunay/Voronoi、cube-sphere 跨面、流功率侵蚀、地形降水、群系矩阵、Fibonacci 球 | 中（外部文章转写） | `37-procgen-links:reports/37-procgen-links/external/_extracted/38.md:23-53`、`external/_extracted/50.md:80-105`、`external/_extracted/91.md:41-60` | 公式可直接抄；“加物理/加多边形不等于更好”的反例集 |
| 32-worldbox-mcp | WorldBox 反编译笔记：`WorldTile`、TileLibrary 高度/水深带、`zone×64`、笔刷、`paint_tile`、5 种神力委托 | 中（第三方反射） | `32-worldbox-mcp:docs/game-api-notes.md:15-32`、`docs/game-api-notes.md:121-145`、`mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:156-202` | 已知 WorldBox 地形/笔刷/尺寸约束的事实来源；生成算法不可见 |
| 33-zhulu-rebuild | 中文命名全局接管、`getName` Priority.First、独立随机源、姓氏索引桶 | 中高 | `33-zhulu-rebuild:Scripts/Naming/ZhuluChineseNamePatches.cs:13-123`、`Scripts/Naming/ZhuluChineseNameService.cs:143-160` | 中文姓名/城市/国号/年号词池与确定性起名；命名流与模拟随机隔离 |
| 11-porcupine-fork | OverlayMap 每 5 s Lua 取样烘焙 100×100 纹理、调色板缓存、覆盖层原型 | 强 | `11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300,466-520`、`Assets/StreamingAssets/Data/Prototypes/Overlay.json:9-16` | “每格标量 + 调色板 + 脚本取样”的覆盖层框架；逐格 Lua 调用可扩展性差 |
| 12-mindustry | TilePreChange/TileChange 双事件、30×30 ChunkMesh 分块渲染、Layer 常量 | 强 | `12-mindustry:core/src/mindustry/world/Tile.java:240-299,609-705`、`core/src/mindustry/graphics/FloorRenderer.java:35-58` | 单一写入口 + 双事件 + 分块渲染缓存的最佳工程模板 |
| 19-citybound | 声明式规划 diff、PlanHistory 三段撤销/重做、YAML 程序化建筑规则树、内容哈希原型 | 强 | `19-citybound:cb_planning/src/lib.rs:489-568,632-643`、`cb_simulation/src/land_use/buildings/architecture/language.rs:13-78` | 编辑计划可 diff/预览/撤销/同步；程序化建筑用稳定种子取随机 |
| 16-veloren | 1024² chunk 生成、100 步侵蚀、SPL + MFD + 河网、RegionMap 512² 订阅 | 强 | `16-veloren:world/src/sim/mod.rs:1474-1500`、`world/src/sim/erosion.rs:262-269`、`common/src/region.rs:51,74` | 最完整的地学侵蚀与河网；生成期静态、运行期只读 |
| 08-dwarfcorp | 128×128 Overworld（Perlin + 3 Voronoi 断层 + 1000 场雨侵蚀）、域扭曲、fringe | 强 | `08-dwarfcorp:DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283`、`World/Overworld/OverworldMap.cs:10-18` | 宏观场驱动微观体素；图像式 Distort/Blur 很便宜 |
| 06-rim-rs | `native_mapgen` Perlin 链 + hilliness + 矿脉 + 屋顶 + 每步独立子流 | 强 | `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:247-274`、`native_mapgen.rs:140-156` | 子流隔离与哈希合并种子；缺河流/海岸，可借鉴不照搬 |
| 13-widelands | `MapGenerator` 中点位移 + 1024 桶直方图均衡 + 地形带映射 + 资源/造物 + 地图 ID | 强 | `13-widelands:src/editor/map_generator.cc:255-425`、`src/editor/map_generator.h:43-69` | 直方图均衡让 waterRatio/landRatio 成为可靠旋钮 |
| 20-powder-toy | 双网格（612×384 像素 + 153×96 粗格）、显示模式位掩码、Snapshot/SnapshotDelta 撤销 | 强 | `20-powder-toy:src/graphics/Renderer.cpp:1051-1133`、`src/simulation/SnapshotDelta.cpp:5-75` | 调试视图复用同一粗格场；快照 + 增量 hunk 撤销 |
| 36-df-structures | 16×16 `map_block`、`tiletype`/`designation`/`occupancy` 位域、块级脏位、17×17 中观映射 | 强 | `36-df-structures:df.block.xml:256-325`、`df.region_midmap.xml:126-167`、`df.d_basics.xml:10998-11077` | 位压缩地块 + 跨块 biome 拼接规则的“可执行规格” |
| 27-neighborly | Tracery 姓名/地名语法、独立 seed、生成表 | 中 | `27-neighborly:src/neighborly/tracery.py:16-65`、`defs/defaults.py:412-452` | 数据化文本生成的低成本方案；无语言演化 |
| 35-dfhack | 世界生成 11 阶段状态机、`region_map_entry` 数值分档、reject 重试 | 中（逆向注释） | `35-dfhack:reports/35-dfhack/REPORT.md`（`df.region.xml:863-880`） | 生成期“参数化分布 + 拒绝采样 + 分段状态机” |
| 14-space-station-14 / 15-ss14-docs | 原型/partial 继承、ECS、调试图层与本专题关系较弱 | 旁证 | `15-ss14-docs:src/en/robust-toolbox/partial-prototypes.md:59-290` | 仅用于“内容继承/编辑器分层”边界说明 |

## 共识与最佳实践

1. **生成期固定步骤表管线 + 每步子种子冻结（T115 世界生成管线、T43 种子）** — 机制：把生成写成有序的 `{id, run}` 步骤数组，每步只读前序产物、只写自己的图层；随机数由冻结子种子表或 `hash(seed, stage, position)` 派生。代表：`25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`（46 步，含 36 步 `ErasePipeline`）、`26-worldengine:worldengine/generation.py:218-233`（`sub_seeds = rng.randint(0, int32.max, size=100)`，注释“after 0.19.0 do not ever switch out the seeds”）、`04-songs-of-foss:sote/libsote/world-generator.lua:171-227`（`gen_phase_02` 固定顺序）、`02-gaia-maker:src/planet/mod.rs:135-151`（`Planet::advance` 固定 12 阶段）。为什么：可复现、可单步重跑、可单步计时/热图；新增阶段只占一个新子种子槽位。代价：阶段顺序与子种子映射成为公开契约，插队会改变后序所有输入；25 的 Keep/Risk/Resample 三套手工重建路径已出现“悄悄落后于管线”的问题（`generation-pipeline.md:181-208` 自述）。适用条件：所有带存档/分享需求的生成器；原型期也建议保留步骤表，便于调参与重跑。

2. **网格选型“先规则、后不规则”：方形瓦片是默认，Voronoi/icosphere/cube-sphere 是特例（T62、T63、T64、T67）** — 机制：用统一的“邻居 + 坐标 + 面积”接口隐藏网格差异，算法只依赖邻接。代表：`25-fantasy-map-generator:src/model/graph/grid-generator.ts:31-48`（`Lattice.placePoints` 五种格型 + `calculateVoronoi`）与 `pack-generator.ts:17-65`（丢深海、海岸插中点再 Voronoi）；`05-stella-dei:src/utils.zig:66-195`（二十面体细分 `10·4^n+2` 点、`[][6]u32` 邻接）；`04-songs-of-foss:sote/libsote/world.lua:46`（`30s²+2` Goldberg 格）；`w01-gleba-itch:thread-13.body.txt:26-27`（拓扑无关 tile 图，六边形/方形/Voronoi 可互换）；`32-worldbox-mcp:docs/game-api-notes.md:15-32`（WorldBox 是 `WorldTile[,]` 方形网格 + `zone×64`）。为什么：方形网格让坐标、邻接、存档、渲染都最便宜；不规则网格只在“势力边界/球面均匀性”上收益。代价：方格格子在球面有极点畸变，Voronoi 在 CPU 上慢（37 引述 Celentano“Voronoi 多边形 CPU 太慢”），icosphere 的 6 邻域槽序不固定且每帧要上传所有顶点（05 的 163,842 点约 8.5 MB）。适用条件：2D 俯视上帝视角（含《新世界盒》）用方形瓦片；若做球面，二阶段再接 icosphere/cube-sphere，不要首版就上。

3. **高度图用“噪声/板块粗胚 + 模板笔刷 DSL + 分位阈值 + 直方图均衡”，而不是单一纯噪声（T115）** — 机制：粗胚决定大陆/山脉宏观形态，模板 DSL 用 Hill/Range/Trough/Strait/Mask 等工具做可复现地貌；分位阈值把“山地 10%/3%”变成比例旋钮；直方图均衡让 waterRatio/landRatio 可靠。代表：`25-fantasy-map-generator:src/model/physical/heightmap-generator.ts:87-122`（Hill BFS 扩散 `change = change ** blobPower × (0.9..1.1)`，`blobPower` 由 0.93 到 0.9973 按格数查表）、`25:src/data/heightmap-templates.ts:3-6`（每行 `Tool count height rangeX rangeY`）、`26-worldengine:worldengine/simulations/basic.py:47-85`（`find_threshold_f` 二分求“恰有 p 比例陆地高于阈值”）、`13-widelands:src/editor/map_generator.cc:255-425`（16×16 种子 + 菱形-方形中点位移 + 1024 桶直方图均衡）、`08-dwarfcorp:OverworldMap.cs:10-18,63-91`（4 层 Perlin + 域扭曲）、`06-rim-rs:native_mapgen.rs:247-274`（Perlin→Displace→StretchX→RotateY→ScaleBias→hilliness 系数）。为什么：纯噪声难以稳定产出“一块大陆 + 几条山脉 + 合适海岸线”；模板 DSL 可被设计师直改、可局部重刷。代价：25 的 `Math.random = Alea(seed)` 让模板内任何新随机调用都会改全图；分位阈值在 `find_threshold_f(e, 0.10)` 未传 ocean 时实际按全图而非陆地计算（26 `generation.py:112-113`）。适用条件：所有 2D 地图；备案参数与格数缩放系数。

4. **水文：填洼 → 高程降序单趟多流向汇流 → 流量阈值成河 → 河口反推拓扑（T66、T71 的水文前置）** — 机制：先消平/填洼，再按高程降序把每格降水一次性分给已处理低邻（MFD），流量累积到阈值以上才成河；河宽/通航由流量函数给出；湖泊用前沿推进蓄水/溢流/合并。代表：`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367`（单格水量平衡，`<6000` 才蒸发——“Don't evaporate big rivers”）、`04:gen-rivers.lua:41-109`（从河口反向 BFS 建盆地）、`25:src/model/physical/river-generator.ts:240-329`（`drainWater` 按高度降序；`MIN_FLUX_TO_FORM_RIVER=30`、`MIN_NAVIGABLE_FLUX=100`、河宽 `(offset/1.5)^1.8` km）、`16-veloren:world/src/sim/mod.rs:1474-1500`（`get_multi_rec`/`get_multi_drainage`）、`26-worldengine:simulations/erosion.py:37-73`（`RIVER_TH=0.02`；注意其 `river_sources` 无记忆化最坏 O((WH)²)）。为什么：排序解决“流向 + 汇聚顺序”，无需迭代求解；河网来自真实流量场而非噪声。代价：必须处理等高/平台与 tie-break；地形编辑后要么全量重算要么有界局部重算（01）；26 的 20000 雨滴递归水文在 Python 下可能触发递归上限。适用条件：河流影响玩法（淡水、通航、国界、渔场）；纯装饰可只画脊线噪声。

5. **群系与分级用数据表（有序范围表 / Holdridge 表 / 温度×降水矩阵），禁止把分类写进 if 链（T113）** — 机制：把条件写成可加载的数据表，按顺序第一匹配或矩阵查表，并保留兜底；唯一胜出规则要可测。代表：`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156`（5×26 矩阵 + 特例先判）、`26-worldengine:worldengine/simulations/biome.py:10-30`（7 温度带 × 8 湿度级嵌套）、`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472`（42 群系有序匹配；注意其实现是“最后一个匹配覆盖”，与报告第一匹配的说法相反，见 `DEEP_DIVE_geology_climate_pipeline_SUMMARY.md`）、`02-gaia-maker:src/planet/biome.rs:194-265`（阈值 + 优先级 + 平均转移时间的迟滞相变）、`37-procgen-links:external/_extracted/91.md:41-60`（Azgaar 100×10 矩阵与 `ΔP=max(0,0.005z−7.6)`）。为什么：调平衡不改代码；Mod 可加群系；可在加载期跑单调性/覆盖率测试。代价：顺序/覆盖语义必须显式文档化，04 就因“无 break”导致 `rocky-wasteland` 必须排第一、`bog/marsh/swamp` 不可达。适用条件：所有群系/地貌/资源等级分类。

6. **命名两步法：语义 `Meaning`（pattern + tokens + salt）与词库 `NameBase` 分离，渲染是纯函数（T117）** — 机制：先生成“这个名字说什么”（10 种构词模式：proper/feature/modifier-generic/owner-generic/generic-of/compound/relative/description/root-land/modifier-land），再由文化名基“用自己的语言说出来”；`name` 与 `meaning` 独立存储，可用任意名基重说。代表：`25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196`（`seededRandom(`${base.id}|${pattern}|${tokens}|${salt}`)`；严格度 STRICT→LOOSE→ANY 阶梯；长度超限换短词形/裁根/去修饰）、`25:toponyms-generator.ts:289-322`（`Sites.read` 读地点 tag → 抽 landmark/water/neighbor/settlement/terrain → 模式过滤 → 最多 `TRIES=12` 次重试）、`25:toponyms-generator.ts:75-110`（`SETTLED=0.85`、`LANDMARK=0.3`、`FOUNDED=0.4`、`RENAMES=16`、`NUMBERED=0.12`）。为什么：名字可解释、可翻译、可级联改名（改文化/切名基），独立随机流保证“改名不移动边界、不改人口”。代价：需要词库与概念表投入（25 约 78 个名基、426 个概念、550 行 `name-concepts.ts`）；单靠纯随机音节（27 Tracery / 03 音系）缺少语义可读性，单靠固定池（33 中文姓氏+城市词缀）缺少无限组合与新文化适应。适用条件：任何需要地名/人名/国名/河名/王朝名的项目；中文名基可由 33 的 `surnames/compoundSurnames/maleGiven/femaleGiven/cityPrefixes/Stems/Suffixes/realmNames/clanSuffixes` 等直接构造。

7. **重名去重三级与命名随机隔离：盐值重抽 → 重试上限 → 编号兜底；每实体独立随机流** — 机制：同一 `meaning` 递增 `salt` 重新合成；尝试上限 12（地）/48（land）；仍重名则按比例加序号；每次命名在该实体 id 的独立随机流上抽签。代表：`25:toponyms-generator.ts:719-725`（`for (const salt of [0,1,2])` 合成，冲突递增）、`25:toponyms-generator.ts:103-104`（`TRIES=12`、`LAND_TRIES=TRIES*4`）、`25:docs/domain/semantic-names.md:380-382`（独立流）、`25:toponyms-generator.ts:237-241`（`drawFor(type, id, draw, roll)` 按类型+id 隔离）。为什么：重名是地图可读性灾难；按 id 隔离让命名不扰动主生成流，可局部重命名。代价：需要维护 `taken` 集合与每类型命名索引；盐值随机流映射要进测试（25 有 `toponyms-generator.scenarios.test.ts` 断言同 seed 同名、无重名、概念契合地点）。适用条件：所有自动命名；与存档中的 `meaning` 同行保存。

8. **显式随机流与位置/用途派生：禁止全局替换 `Math.random`、禁止未种子化 `thread_rng`/`love.math.random`（T43、T44）** — 机制：随机入口统一为显式 `Rng` 句柄或 `hash(seed, domain, x, y, tick, salt)` 无状态函数；每个管线阶段独立子种子；单元格局部随机用坐标哈希。代表：`26-worldengine:worldengine/generation.py:218-233`（100 子种子表）、`06-rim-rs:native_mapgen.rs:140-156`（`stable_string_hash` + `hash_combine` + `map_seed = hash_combine(hash, tile*397)`；三步各 `hash_combine(seed, SEED_PART_*)`）、`03-worlds:TerrainCell.cs:960-991`（`PerlinNoise.GetPermutationValue(seed+Longitude, seed+Latitude, seed+dateFactor)`）、`01-ashfolk:src/generation/generation-fingerprint.ts:45-111`（指纹守卫）、正面反例：`25:grid-generator.ts:32` 的 `Math.random = Alea(seed)`、`04` 运行期混用 `love.math.random`（见 §12.2 与 `DEEP_DIVE_geology_climate_pipeline_SUMMARY.md:17`）、`21-sandspiel:crate/src/lib.rs:42`、`23-thrive:CalculatePopulation.cs:67-69`。为什么：种子可复现、可局部重算、可并行（无全局状态）、可回放/联机。代价：需要改造所有随机调用点并加金种子测试；`Math.random` 替换法在 JS 项目里“最省事但一改就全图漂移”。适用条件：自研第一天；存档保存种子与生成指纹。

9. **编辑一致性：单一写入口 + 锁定（lock）保护 + 脏区/版本号 + 声明式重建模式** — 机制：所有地形/归属改动经一个 setter（内部做脏标记、邻接重算、统计更新）；用户手改的实体/格带 `lock`，重生成跳过或合并；地形变更用版本号（`heightVersion`/`waterVersion`/`structure_revision`）驱动缓存失效；高风险编辑给“保留/擦除/风险重建”三模式并支持事务回滚。代表：`32-worldbox-mcp:docs/game-api-notes.md:121-145,207-215`（`WorldTile.setTileType` 单入口内部重算邻接；`TileTypeBase.step_action + step_action_chance` 为瓦片自带行为）、`12-mindustry:core/src/mindustry/world/Tile.java:240-299,609-705`（`preChanged → 改字段 → changed` 双事件）、`25:src/model/map-restoration.ts:65-144`（`applyHeights` 内 `snapshot()/restore()/transaction()`、`burg` 下地形不沉）、`25:src/controllers/heightmap-editor.ts:452-507`（Keep/Erase/Risk）、`01:src/simulation/world/terrain-editing.ts:74-76`（`brushFalloff = 0.5+0.5cos(d/R·π)`）、`01:src/simulation/nature/succession.ts:72,175-211`（顶极群落哈希重算，扰动日 + 72 天恢复）。为什么：避免“改了高度但寻路/邻接/水文仍是旧值”；用户成果不被重生成冲掉。代价：每个派生索引都要订阅写入口或版本号；`lock` 与重生成合并逻辑（25 的 `mergeLocked`）复杂。适用条件：所有玩家可编辑地图；首版至少实现高程/水文/归属/群系四类派生失效。

10. **撤销/重做：编辑命令 + 逆补丁（按格旧值）为默认，跨系统高风险操作走快照回滚（T32 编辑计划）** — 机制：普通笔刷每笔记录 `Map<cellId, 旧值>` 或逆 patch，栈上限 100；声明式规划把 `Gesture → Plan → PlanResult` 纯函数推导后 diff 成 `[Destruct, Morph, Construct]` 动作组，`Project` 保存 undoable/ongoing/redoable 三段历史；全局重活（高度图风险重建、整图重生成）先快照再事务执行；模拟型可撤销（粉末沙盒）直接全量快照 + 增量 hunk。代表：`25:src/controllers/paint-editor.ts:51-63,296-313`（`historyLimit=100`，States/Provinces/Cultures/Religions/Biomes/Zones/Markets 七个编辑器共享；但**没有全局 undo/redo 栈**）、`25:src/controllers/heightmap-editor.ts:223,284`（`restoreHistory(edits.n-1)`）、`19-citybound:cb_planning/src/lib.rs:489-568,632-643`（`actions_to` 差分；`KnownState` 增量；`Project` 三段历史见 `plan_manager/interaction/mod.rs:79-154`）、`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-75,182-293`（Snapshot 含 RNG 状态；连续差异段 Hunk）。为什么：按格逆补丁内存小、撤销即时；规划 diff 同时服务预览/撤销/同步/施工；快照回滚能兜住跨系统重建。代价：命令/逆补丁必须覆盖所有派生字段，否则撤销后出现“地图回去了但索引没回去”；快照大（20 的粒子 56 B × 235k ≈ 12.55 MiB）。适用条件：自研编辑器采用“命令 + 逆 patch + 里程碑快照”三层；不要像 25 那样只有局部撤销。

11. **地图分层渲染：图层注册表（顺序即 z 序）+ 整层批量写入 + 视口物化 + 隐藏即丢弃（T137、T140）** — 机制：所有图层声明为有序描述符（id/parent/children/draw/erase/keepContent/shortcut），绘制只画激活层并按 z 序；能把同层路径合成一个字符串/一个顶点缓冲就一次写入；缩放/平移只改 transform，视口内才物化图标/标签，离开视野即移除；隐藏且非 `keepContent` 的层清空 DOM/缓存。代表：`25:src/renderers/layers.ts:264-411`（38 层按 `mapLayers` 顺序，`draw(ids)` 记录 `performance.measure`）、`layers.ts:171-177,229-255`（`eraseAll`；隐藏默认 `eraseContent`，`keepContent` 仅少数）、`25:src/renderers/draw-states.ts:13-29`（同国 cell 合并 isoline 后 `statesBody.innerHTML = buildFillPaths(...)` 一次写入）、`25:src/renderers/viewport/viewport-renderer.ts:58-130`（`ViewportRenderer` 按 bounds 物化 12 类图层、rAF 合并）、`03-worlds:Assets/Scripts/WorldEngine/Manager.cs:2624-2661`（脏格增量更新 4 张 Texture2D 后一次 `SetPixels32 + Apply`）、`12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58`（30×30 `ChunkMesh`，`Tile.recache` 只标脏所在块）、`02-gaia-maker:src/draw.rs:461-509`（叠加层只对可见瓦片建 mesh）。为什么：大地图的主要瓶颈是绘制单元数/上传次数，不是数据量；整层批量把数千次操作降为一次。代价：SVG 字符串方案在 10 万格、300+ 标签时会卡且无 Worker（25 的最大性能悬崖）；Bevy 里如果每瓦片一个 Sprite 实体，实体数爆炸。适用条件：1024²–2048² 必须“分块纹理/ChunkMesh + 覆盖层 shader”起步；SVG/矢量只留给编辑器、导出与矢量标注。

12. **覆盖层/数据视图：统一的“每格标量（或分类）→ 调色板 LUT”描述符，脏驱动节流，按粒度分 TILE/PROVINCE（T140、T137）** — 机制：每个覆盖层描述 `{id, 名称, 来源字段/派生函数, 类型(连续/发散/分类), 量化器(线性/log/分位/固定阈值), 色带 LUT, 粒度, 更新频率, 图例, 是否调试}`；渲染层按格/按省取值映射到颜色；不落盘、不参与模拟；只在源字段脏或切换时重算。代表：`02-gaia-maker:src/overlay.rs:38-106`（6 种标量场：Height/AirTemperature/Rainfall/Fertility/Biomass/BuriedCarbon；预生成 3 组 64 级颜色材质 α=0.4；温度 263.15 K 起每 50/64 K 一档、降雨每 40 mm 一档、生物量 12 kg/m² 满档）、`11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300,466-520`（Overlay JSON + Lua `valueAt` 每 5 s 烘焙 100×100 纹理 + 颜色查找缓存）、`04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18-40`（`new_map_mode(name, icon, desc, recalculation, granularity, updates_type, texture_interaction, secondary_recalculation)`，共 44 项，粒度 TILE/PROVINCE/MIXED）、`05-stella-dei:src/simulation/planet.zig:182-188` + `src/shaders/terrain.fs:131-153`（`DisplayMode` 5 视图，顶点属性换通道、shader 内换色）、`03-worlds:Manager.cs:27-77`（`PlanetView` 3 视图 + `PlanetOverlay` 40+ 枚举）。为什么：数据视图与调试面板是“体验与调试双赢”；统一描述符能让新增图层只加数据不改渲染。代价：逐格脚本 `valueAt` 慢（11 的 `OverlayMap.Update` 每帧还会调一次 Lua）；每 5 s 烘焙对交互太迟；分类/连续要不同 LUT 与图例。适用条件：自研覆盖层用 GPU texture/shader 或按 chunk 的 CPU 颜色缓存，节流由脏区事件驱动，不要定时全图重算。

13. **地块状态的紧凑编码与分块：16×16/32×32 块 + 位域 + 块级脏位 + 预计算 LUT（T56、T53）** — 机制：地块数据按块连续存储；用位域打包常用标志；块级脏位惰性重算；距离/代价等用预计算表。代表：`36-df-structures:df.block.xml:256-325`（`tiletype/designation/occupancy/...` 全是 `static-array[16][16]`；`designation`/`occupancy` 各 32 位塞十余项）、`df.block.xml:2-24`（`block_flags.update_temperature/update_liquid/repath_on_freeze`）、`df.d_basics.xml:10998-11077`、`df.region_midmap.xml:126-167`（跨块 biome 边缘归属 + 半随机插值）。为什么：内存/缓存/懒重算一次到位，WorldBox-like 的“1024² × 16 B/格 = 16 MiB”也需要同样的块内聚。代价：位域可读性差，必须 schema 化并加 `size_of` 断言（参见共享上下文 A-01）；DF 的“假 compound/假 union”是反例。适用条件：自研热层已按 16 B/格锁定，建议 64×64 逻辑区 + 32×32/16×16 派生块；覆盖层与缓存按块分配。

14. **程序化城市/建筑布局：选址评分 + 最小间距四叉树 + 人口分组 + 规则树生成（T120、T119）** — 机制：城市中心按适宜度/人口排序，四叉树保持最小间距，放不下就间距 ×0.9 或 /1.2 退让；据点按人口分位映射到 capital/city/town/village/hamlet/fort/monastery/caravanserai/trading_post 等组；建筑布局用数据化规则树（Building→Corpus→Fundament/Floor/Facade/Roof→装饰），随机变量以 `(original_lot_id, ident)` 为种子；文名/城名走命名系统。代表：`25:src/model/political/burgs-generator.ts:106-182`（首都/城镇间距）、`burgs-generator.ts:545-630`（`defineGroup`、`defineFeatures` 的 citadel/plaza/walls/shanty/temple、Watabou 链接）、`25:src/model/political/states-generator.ts:456-522`（首都选择）、`19-citybound:cb_simulation/src/land_use/buildings/architecture/language.rs:13-78,247-733`（`Variable::Random(min,max,ident)` 用 `seed((lot.original_lot_id, ident))`；YAML 热重载）、`19:modding/architecture_rules.yaml:140-150`（`FamilyHouse` 规则引用）、`13-widelands:src/editor/map_generator.cc:52-189`（资源/造物/起点选址）。为什么：程序化城市能提供“地图上可读的文明”，且可复现、可改名、可跨版本微调。代价：规则树过深会难调（25 的 MFCG 链接只是外链；19 仅 `FamilyHouse` 一套规则）；四叉树退让可能产生极密/极疏不合格分布。适用条件：自研若做“聚落外观”，先做 2D 规则铺块（道路 + 建筑占地 + 装饰），规则数据化、随机按 `(city_id, lot_id, rule_id)` 寻址。

15. **导入导出：PNG 高度图/板块图 + 元数据 + 三工作流 + 版本/指纹校验（T115、T48）** — 机制：高度图用灰度线性映射（如 04 以 `sea_level=94` 映射 ±8000 m；25 把亮度按 `lightness<0.2 ? l : 0.2+(l-0.2)^0.8` 映射到 0–100），板块/地壳用纯色索引图（w01：白=大陆地壳、黑=大洋地壳、板块每色唯一且边界锐利、黑白两点定义运动矢量），并配 JSON 元数据（尺寸、海平面/高程范围、生成器版本、种子、内容指纹）；导入界面明确三选一：完全随机 / crustmap+platemap / 只用高度图出气候（其余随机占位）；导出另支持 PNG/SVG/GeoJSON/JSON、CSV 与 16 bit TIFF。代表：`04-songs-of-foss:sote/game/scenes/world-loader.lua:103-415`（`default/tectonics.png`、`waterflow-january/july.png` 精确色表、`heightmap.png`、`soil-*.png`、`rocks.png` 28 种基岩、`dump_maps_from` 热图）、`25:src/model/physical/heightmap-generator.ts:463-502`（预制 PNG 高程图）、`25:src/services/io/export.ts:997-1009` 与 `export-json.ts:10-14`（Full/Minimal/PackCells/GridCells）、`26-worldengine:worldengine/imex/__init__.py:52-167`（GDAL 导出 elevation，PNG/GTiff 等）、`w01-gleba-itch:thread-15.body.txt:5-22`、`thread-17.body.txt:28-32`（导入教程与工作流）、`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`（大小上限/撕裂读检测）。为什么：玩家想把自己画的地图/世界带进来；Mod 与回归测试需要可读的中间格式。代价：无元数据的 PNG 会在海平面/量纲上出错；04 的硬编码色表一改就破坏兼容；26 只导出 elevation，参数不完整入档；w01 的“heightmap 只出气候”说明单一数据源无法自洽生成土壤/群系。适用条件：自研把“地图导入”做成带预览与校验的向导：PNG（8/16 bit 灰度）+ JSON sidecar（`schemaVersion/seed/size/seaLevel/elevRange/fingerprint`），并保留 Heightmap Editor 的 Keep/Erase/Risk 三模式。

16. **调试可视化：阶段热图 + 数据视图 + 单点物理量面板 + 性能剖析 + 结果可观测（T141、T137）** — 机制：生成期每个阶段可选输出 RGBA 热图/调试通道；运行期提供只读数据视图与单点检查器（显示该格全部物理量与派生量）；把管线各步耗时与输入/输出摘要打点；所有自动/LLM 操作给 raw + warnings。代表：`04:sote/libsote/world.lua:12-36`（`world:adjust_debug_channels` 按需分配/释放 `debug_r/g/b/a` 每格通道）、`04` 的 `--dev` lovebird 控制台 + `f9/f12` 热重载 + `DEBUG` map mode（REPORT §10）、`05:src/states/play.zig:986-1046`（F3 单点 17 项物理量）、`03:Assets/Scripts/2D/InfoPanelScript.cs:20-1277`（按当前叠加层格式化该格全部状态）、`26:worldengine/draw.py:380-494`（卫星视图 + hillshade）、`25:src/model/generation-pipeline.ts` + `pipeline.ts:39-41`（`performance.measure` 每步）、`20:src/graphics/Renderer.cpp:1051-1133`（显示模式复用同一粗格场）。为什么：环境模拟调参没有可视化几乎无法迭代；单点读数能发现量纲/单位错误（05 的温室项 10⁹ 错就是靠读数和公式对照暴露）。代价：调试通道要能按需释放（04 的分配/释放逻辑）；不要给调试工具开绕过成本校验的后门（02 的 `EditBiome/ChangeHeight/PlaceSettlement/CauseEvent` 在 `action.rs:110-143` 无成本检查）。适用条件：自研第一天就给每个生成阶段一个 `--dump-heatmap <stage>` 与 F3 单点面板；编辑器与作弊工具分类型。


## 分歧、冲突与裁决建议

### 冲突 1：世界生成哲学——物理/科学模型 vs 程序化/可玩性优先（回应预扫描 G06；涉及 Q14、Q30）

- **正方（科学模型）最强论据**：`04-songs-of-foss` 有完整“板块→岩性→气候→水文→冰川→土壤→植被→群系”约 100 万格球面管线（`sote/libsote/world-generator.lua:171-227`），`26-worldengine` 有 9 阶段 + 分位阈值 + Holdridge（`worldengine/generation.py:218-233`、`simulations/biome.py:10-30`），`02-gaia-maker` 有 EBM 能量平衡 + 碳循环（`src/planet/heat_transfer.rs:48-102`），`05-stella-dei` 有 SI 量纲热传导/水汽/风/降水（`src/simulation/planet.zig:702-1184`），`w01-gleba-itch` 有地转风 + 12 采样/年 + 雨影/洋流（`page-12.txt:62-78`）；科学模型能让气候—生态—文明耦合出可信的“西岸地中海、内陆干旱、雨影、高原冷湖”等玩家能理解的现象。
- **反方（程序化/可玩性）最强论据**：`25-fantasy-map-generator` 规则点阵 + 抖动 → Voronoi → 46 步步骤表，不追物理却把“语义与命名、可编辑性、性能、可控比例”做到极致（`src/model/generation-pipeline.ts:38-85`、`heightmap-generator.ts:87-122`）；`03-worlds` 15 大陆椭圆 + 9 层 Perlin + 正弦温度 + 上风高差雨影 + 排水/侵蚀 + 群系软混合（`World.cs:2551-2646`）；`01-ashfolk` simplex 种子生成 + 河湖 + 0.7 s 重算（`src/simulation/world/water-recomputation.ts:11`）；`13-widelands` 只需中点位移 + 直方图均衡就能稳定控制海陆比（`src/editor/map_generator.cc:255-425`）；`37-procgen-links` 明确提醒“加物理/加多边形不等于更好”（`external/_extracted/49.md:29-81`、`45.md:66`）。
- **科学派自身的实锤反证**：26 的降水只读温度与自身噪声，**不读 elevation/风向/海洋距离**，README 的 rain shadow 宣称不实（`26-worldengine:worldengine/simulations/precipitation.py:31-109`，REPORT §3.3 全仓检索确认）；05 温室项少乘 10⁹ 导致温室近乎 0、热传导单 tick 比例约 4.2×10⁻⁷、水循环三处量纲事故（`DEEP_DIVE_climate_grid_simd_SUMMARY.md`）；04 自述为实验半成品，运行期用未种子化 `love.math.random` 且存档无版本/RNG（SUMMARY 避坑）；02 README 的 real physics 只是量纲级近似且无风带/季节/洋流。
- **适用边界**：科学模型适合“行星改造/气候变化”本身就是核心玩法、且团队愿意做量纲审查与数值测试；程序化适合“上帝沙盒/地图工具”，玩家要的是可读、可控、可改、可分享。
- **裁决建议**：采纳“**分层管线 + 轻物理气候 + 数据表 + 粗格求解**”，不做完整板块/纳维-斯托克斯/地幔。具体：温度用纬度基温 + 高程递减 + `4.3 ℃/km`；降水用粗格风带扫掠/雨影（04/25/03 的廉价模型）；群系用数据表；科学宣称必须回代码核对并写进“已实现/未实现”清单。**置信度：高**（双方均有源码级锚点与反证）。《新世界盒》首版直接采用程序化 + 轻物理，保留“粗格气候重算”接口给未来气候变化玩法。

### 冲突 2：世界网格选型——方形瓦片 vs 两级 Voronoi vs 测地球/立方球 vs 经纬格（T62–T67）

- **方形瓦片最强论据**：WorldBox 本体就是 `WorldTile[,]` 方形网格、`zone×64` 分区（4×4=256² 到 16×16=1024²），`WorldTile{main_type, top_type, Height, x, y, _units}` 独立高度字段（`32-worldbox-mcp:docs/game-api-notes.md:15-32`、`GenerateWorldCommand.cs:14-24,55-71`）；方形让坐标、4/8 邻接、存档、笔刷、覆盖层、分块全部最便宜；`w01-gleba-itch` 主张先把算法写成“拓扑无关”（`thread-13.body.txt:26-27`）。13、06、26、08 的方形/规则格也证明它足以支撑高质量世界生成。
- **Voronoi 最强论据**：25 的 `grid`（规则点阵+抖动，承载高程/温度/降水并按行扫掠）+ `pack`（丢深海、海岸插中点后重算 Voronoi，承载文化/国家/城市）两级设计，让“物理层用规则格、社会层用不规则多边形”各取所长（`grid-generator.ts:31-48`、`pack-generator.ts:17-65`）；社会量按多边形聚合、势力边界与海岸线更自然。
- **测地球/立方球最强论据**：05 icosphere 6 邻域、近似等面积，避开经纬格极点畸变，数据视图/单点面板极干净（`src/utils.zig:66-195`、`planet.zig:204-232`）；04 的 `30s²+2` Goldberg 与 37 的 cube-sphere 跨面朝向表（`external/_extracted/42.md:18-30`）支持百万格球面；37 的“立体投影→2D Delaunay→反投影→南极补点”可用未修改的 Delaunay 库做球面 Voronoi（`external/_extracted/38.md:23-53`）。
- **反方/代价**：Voronoi 需要 delaunator + 手写半边结构，点/格映射与重建复杂，10 万格以上 CPU 慢（37 引 Celentano）；icosphere/cube-sphere 的邻居规则不同（6 邻域 vs 跨面朝向表）、渲染要 8 卦限/跨面、单位成本高；经纬格极点畸变、长距离近似差（03 用 400×200 可接受但球面 3D 需另做）。
- **适用边界**：2D 俯视像素沙盒 + 笔刷编辑 → 方形瓦片；宏观区划/影响力传播需要不规则单元 → 可在方形格上叠加“区域（Region）图”或只在“省/文化”层做 Voronoi；球面开放世界（RPG/大战略）→ 测地球或 cube-sphere；经纬格只适合快速原型或 2D 投影地图。
- **裁决建议**：《新世界盒》锁定 **1024² 方形瓦片**（共享上下文 A-01），不引入 Voronoi 作为核心模拟网格；省/文化/生态区用方形格上的连通分量 + 区域图（参考 01 的 40 m 区域图/03 的 `BiomeCellRegionBuilder`/25 的 `pack` 仅用于“宏观社会量”的可选派生层）。若未来做球面，按 w01 的拓扑无关接口重写邻居与坐标抽象，用 icosphere/cube-sphere，不把球面逻辑渗进核心规则。**置信度：高**。

### 冲突 3：地图表现层——SVG 图层+字符串 vs GPU 纹理/着色器 vs CPU 颜色缓存+贴图上传 vs 逐格物体（回应 G13、C27）

- **正方 A（SVG 图层字符串 + 视口物化）**：25 用 38 个图层注册表（顺序即 z 序）、同国 cell 合并成 isoline 后 `innerHTML` 一次性写入、缩放只改 `#viewbox` transform、12 类图层按视口 bounds 物化、隐藏默认 `eraseContent`（`layers.ts:264-411`、`draw-states.ts:13-29`、`viewport-renderer.ts:58-130`）；工程代价最低，适合地图编辑器的标注、矢量导出、海岸分形。
- **正方 B（CPU 颜色缓存 + GPU 着色器/图集）**：04 把当前地图模式每格代表色写入 `tile.real_r/g/b`，`ImageData` FFI 指针直写 + 整张纹理重传，GPU 做插值/混合/边界（`sote/game/scenes/game.lua:2332-2694`；REPORT §10）；05 把 `temperature/waterVaporMass/wind/rainfall` 直接放顶点属性，`terrain.fs` 按 `displayMode` 换色（`planet.zig:182-188`、`terrain.fs:131-153`）；02 用 64 级色阶材质叠加 + 地图精灵切单色变体（`src/overlay.rs:38-106`、`src/draw.rs:170,192,241,273`）。
- **正方 C（CPU 像素/纹理增量）**：03 用 4 个 `RawImage` 纹理（基图/叠加/活动/指针），`Manager.UpdateTextures` 只遍历脏格集合后一次 `SetPixels32 + Apply`，贴图 4×4 像素/格、1600×800（`Manager.cs:2624-2661`、`MapScript.cs:107-132`）；12 用 30×30 `ChunkMesh` + `SpriteCache` 分块脏重缓存（`FloorRenderer.java:35-58`、`BlockRenderer.java:30,171-232`）。
- **逐格物体/逐格 DOM 的反面证据**：10 每瓦片一个 GameObject（`TileSpriteController.cs:42-61`），11 每帧对鼠标位置调一次 Lua 且 `OverlayMap.Update` 每帧 `valueAt`（`OverlayMap.cs:389-393`），25 无 Worker 且 10 万格 SVG 性能悬崖（`graph-density.ts:26-27`），03 整张 1230² RGBA 纹理重传约 6 MB（`game.lua:2623`）。
- **适用边界**：纯地图编辑/出图/少量标注 → SVG/矢量优先；大地图实时沙盒/像素风 → 分块纹理/GPU shader；不要用“每格一个实体/节点/每格脚本调用”。
- **裁决建议**：《新世界盒》（Rust + Bevy）采用 **“CPU 权威字段 → 分块纹理/顶点缓冲 → GPU 覆盖层 shader”**：每 64×64 区块一张地形/覆盖层纹理（或 Bevy `TextureAtlas`/自定义 wgpu 管线），覆盖层着色器从权威字段纹理直接采样并按 LUT 上色；标签/图标/城市名走视口物化的轻量精灵/文本，不逐格建实体。SVG/字符串只用于导出与外部地图工具。**置信度：高**（性能差异有 25/03/12/02/05 多项目证据）。

### 冲突 4：撤销/重做——局部逆操作 vs 声明式 Plan diff vs 全量快照差分

- **局部逆操作（25）**：绘制编辑器保存每笔 `Map<cellId, 旧值>`，`historyLimit=100`，七个编辑器共享；轻量、即时、按格。但**没有全局 undo/redo 栈**，高度图重建只靠 `restoreHistory`/`transaction`，地图级图编辑靠 `GraphOverride` 记录 `[原值, 新值]`（`paint-editor.ts:51-63`、`graph-override.ts:14-50`、REPORT §10.3 自述“对 WorldBox-like 的任意操作撤销不够”）。
- **声明式 Plan diff（19）**：`Gesture→Plan→PlanHistory→Project` 纯函数推导 `PlanResult`，`PrototypesSpatialGrid`（100 m 单元内容哈希）diff 出 `[Destruct, Morph, Construct]` 动作组；`Project` 保存 `undoable/ongoing/redoable` 三段历史，`KnownProjectState`/`KnownHistoryState` 增量同步，预览/撤销/重做/施工/联机共享一套语义（`cb_planning/src/lib.rs:489-568,632-643`、`plan_manager/interaction/mod.rs:79-154`）。代价：需要纯函数规划与内容哈希 ID，实现门槛高。
- **全量快照 + 增量差分（20）**：`Snapshot` 含空气/粒子/引力/墙面/玩家/RNG 状态；`SnapshotDelta` 用连续差异段 `Hunk` + 粒子 14×u32 前缀 diff；撤销/重做靠 History 栈；磁盘 OPS1 头 + bzip2(BSON)（`SnapshotDelta.cpp:5-75,182-293`、`GameSave.cpp:466-606`）。优点：任何跨系统修改都能回滚；代价：内存大、每笔快照贵（12.55 MiB 粒子），只适合确定性小世界（粉末沙盒）。
- **适用边界**：单一字段/图层的笔刷 → 逆补丁；结构性/多系统编辑（修路、改行政区、批量改归属）→ 规划 diff；整图重建/风险操作/读档 → 里程碑快照。三者不互斥。
- **裁决建议**：自研采用 **“命令对象 + 逆补丁（默认）+ 规划 diff（道路/分区/城市布局等结构编辑）+ 里程碑快照（重生成/高度图风险重建/批量转换）”**。编辑命令入 `CommandQueue`（T10），带 `before/after` 或逆操作闭包；快照用 `zstd` 压缩，只存权威字段不存派生缓存；重做栈在“世界代际/种子变更/读档”时清空。**置信度：高**（19/20 提供两种成熟上限，25 提供反面教训）。

### 冲突 5：编辑后的重生成/局部重算——全量重跑 vs 去抖全图重算 vs 局部增量

- **全量/风险重建（25）**：高程图编辑器提供 Keep（最快，不改海岸）/ Erase（整条 36 步 `ErasePipeline`）/ Risk（`ErasePipeline` + `MapRestoration` 快照恢复，失败 `transaction()` 回滚），并提示“可能产生不可预测错误”（`heightmap-editor.ts:443-507`、`generation-pipeline.md:161-208`）；`MapRestoration.applyHeights` 对 `burg` 所在格防止沉没、重算 Features/温度/降水/Pack，并恢复 `GraphOverride`（`map-restoration.ts:65-144`）。此外世界配置器改世界参数后走 `updateWorld` 局部重生成（`generation-pipeline.md:246-250`）。
- **去抖全图重算（01）**：玩家抬升/下挖使 `heightVersion++`；`WaterRecomputation.update(realSeconds)` 静默满 `QUIET_SECONDS_BEFORE_RECOMPUTE=0.7` 秒后 `recompute()` 全图重跑填洼/汇流（`water-recomputation.ts:11,101-117`）；返回 `"features"|"levels"|"none"|"settled"`，`features` 时全量 `navigation.rebuild()`；作者估算 768² 会有数十到百毫秒卡顿，因此放 Worker + 静默去抖 + 禁止半结算存档（`simulation.ts:340-343`）。连续笔刷被合并成一次；5 s 湖面缓升。
- **局部增量（12/19/01）**：12 的 `TilePreChange/TileChangeEvent` 只标脏所在块、只重算受影响簇（`FloorRenderer.java:35-58`、`ControlPathfinder`）；19 的规划 diff 只对变化的 100 m 单元出动作；01 的植被演替按 `recovering` 活跃集 + 顶极哈希局部重算（`succession.ts:72,175-211`）。
- **适用边界**：单格/小半径地形改动 → 局部高度 + 邻居缓存；改动影响水文/寻路/连通性 → 去抖后有界区域重算（下游/影响半径）；改气候/海平面/大陆尺度 → 全量粗格气候 + 分阶段重建；风险操作 → 快照回滚。
- **裁决建议**：自研实现 **四级重算**（见 §算法 P7）：T0 单格派生（立即）；T1 有界局部水文/寻路/区域（≤256×256 或下游路径，去抖 ≤300 ms）；T2 粗格气候 256²（只在海平面/全局温度/CO₂ 变化）；T3 全量管线（仅换种子/换地图/导入）。所有重算作业可续跑、可取消、带 `generationRevision`；存档在重算中返回 `null`（学 01）。**置信度：中高**（25/01 有源码与自述，局部有界重算的准确半径需原型实测）。

### 冲突 6：命名系统——语义两步法 vs 音系/语法程序化语言 vs Tracery 模板 vs 固定中文词池

- **语义两步法（25）**：`Meaning × NameBase`，10 种构词模式 + 78 个语言词库 + 426 概念 + 音变规则 + 盐值去重；名字可解释、可换名基重说、可级联改名（`meanings.ts:163-196`、`toponyms-generator.ts:289-322`、`semantic-names.md:116-163`）。代价：数据量大、需要语言顾问/词库整理。
- **音系 + 语法程序化语言（03）**：`Language` 用 `SyllableSet`（音素概率/附加音节）生成词素，带语法属性位标志、冠词/名词/动词示性/形容词/adposition 音节集，再用 `RegionInfo.Elements + RegionAttribute` 的短语模板翻译出地名/人名（`Language.cs:265-340`、`Agent.cs:208-290`）；优点是每个政体一套“异域感”语言，零资源成本；缺点是全代码仅“每个新政体生成一次 + 整格传播”，无音变/借词/分裂（`CellCulture.cs:493-509` 附近），且程序化语言没有语义（“这名字什么意思”答不出）。
- **Tracery 语法模板（27）**：`character_names.tracery.json` + `settlement_names.tracery.json` 大词表，`Tracery` 以独立 seed 抽取，适合快速原型；缺点是规则语法无语言结构、无重名盐值/级联改名机制，词表规模决定质量（`tracery.py:16-65`、`defs/defaults.py:412-452`）。
- **固定中文词池（33）**：`ChineseNames.json`（1,917 行）含 433 行 `surnames`、`compoundSurnames`、`maleGiven/femaleGiven/neutralGiven`、`maleNameFirst/Second`、`cityPrefixes/Stems/Suffixes`、`ancientCityNames`、`realmNames`、`clanSuffixes/clanJunwang`、`allianceSuffixes`、`cultureRoots/Suffixes/Names`；命名服务用 `getName` Prefix 记录调用前是否为空 + Postfix `Priority.First` 覆盖、玩家改名走 `set_name` 捕获、独立 `System.Random` 不消耗 Unity 全局随机、姓氏索引桶 + 分片同步（`ZhuluChineseNamePatches.cs:13-123`、`ZhuluChineseNameService.cs:143-160,206-233`、REPORT §5.6）。优点是中文语境自然、文化词有历史感；缺点是池子固定、缺“语义 + 组合模式”的可解释性（可补 pattern 层）。
- **适用边界**：面向西方/多语言幻想地图 → 25 语义两步法；面向中文《新世界盒》 → 以 33 的词池为 `NameBase` 中文名基，叠加 25 的 `Meaning(pattern+tokens)` 管“叫什么/为什么这么叫”（如“白石镇”“临河堡”“王氏屯”）；需要语言多样性 → 03 音系作另一类 NameBase 生成“异族语名”；原型期可用 27 Tracery 快速验证。
- **裁决建议**：自研命名系统 = **语义层（可序列化 Meaning，pattern + concepts + salt + lp 语言 id）+ 词库层（中文名基为主，若干异族音系名基）+ 纯函数渲染 + 每实体独立随机流 + 三级去重**。ID 用递增编号，名与意分离存储；改名/改文化/改语言时只重渲染不改 meaning；重名集合按类型维护（burg/land/river/feature）。**置信度：高**。


## 算法与数据结构速查

### P1. 两级 Voronoi 点单元生成（grid → pack，25；可选派生层）

```text
# 第一级：规则点阵 + 抖动，供高程/温度/降水等规则格场使用
spacing = round2(sqrt(width*height / cellsDesired))      # 每格面积≈spacing²
points  = Lattice.placePoints(sampling ∈ {square,hexPointy,hexFlat,diamond,triangle},
                              jitter=0.9, edgeRing=2圈)    # 每点抖动≤ jitter*neighborDistance/2
(cells, vertices) = Voronoi(Delaunator.from(points + boundary))
cells: { v[p]=顶点序, c[p]=邻接cell, b[p]=是否触边, i=Uint32(cellId), h/prec/temp/f/t=typed arrays }

# 第二级：丢掉深海点、湖点抽稀 1/4、海岸长边插中点后重算
for p in grid.cells:
    if h[p] < SEA_LEVEL and not lake and not ocean: drop
    if lake and p % 4 != 0: drop
for (a,b) in coastal pairs where dist(p[a],p[b]) > splitDistance:
    add midpoint; splitDistance = neighborDistance*(1 + 0.9 - jitter)
(pack.cells, pack.vertices) = Voronoi(...); pack.cells.g[newId] = 父 grid cell id
pack.cells.biome/burg/state/culture/... = Uint16/Float32 parallel arrays   # id=下标，0 号哨兵
quadtree = WeakMap<pack.cells.p, d3.quadtree(points)>   # 按点数组引用缓存
```

参数（25）：`cellsDesired=1,000..100,000`（默认 10k）、`jitter=0.9`、`SEA_LEVEL=20`、`MAX_PASSABLE_ELEVATION=85`；`pack` 的 `cells.area` 用 d3 `polygonArea` 截断到 UINT16（`pack-generator.ts:17-65`）。复杂度：Delaunay O(N log N)，邻接表 O(N)；抖动量、边界环数与 `splitDistance` 必须进存档/版本。注意：25 的 `Grid.generate` 第一行 `Math.random = Alea(seed)`（`grid-generator.ts:32`）是反面模式，移植时用显式 RNG。

### P2. 高度图模板 DSL 与 Hill/Range 笔刷（25；26/13/08 的噪声与阈值）

```text
# 模板行：Tool count height rangeX rangeY   （e.g. Hill 1 90-100 65-75 47-53）
Hill(count, [hMin,hMax], xPctRange, yPctRange):
    change = Uint8Array(N)
    for i in 1..count:
        start = randomPointInRange(xPct, yPct) while height[start]+h > 90 and tries<50
        change[start] = h
        BFS queue = [start]
        while queue:
            q = pop; for nb in neighbours(q):
                if change[nb] == 0 and change[q] > 1:
                    change[nb] = floor(change[q] ** blobPower * rand(0.9, 1.1))
                    if change[nb] > 1: push(nb)
        height[c] += change[c]
    # blobPower 按期望格数查表：1000格→0.93 … 100,000格→0.9973
Range(a,b): ridge = greedyPath(a,b, bendP=15%/20% half-distance); spreadRidge(BFS rings, linePower 0.75..0.93)
Strait(width): across map; neighbor height ^= exp, exp = 0.9 - (0.1/width)*remaining
Mask: h *= (1-nx²)(1-ny²)（椭圆衰减）; Smooth: h = mix(h, mean(neighbours), coeff)

# 26 温度核心公式（无量纲，再查表分带）：
temp = (latitude_factor*12 + noise*1) / 13.0 / distance_to_sun^2
drop = (elevation - mountain_level) / 30
altitude_factor = (elevation > mountain_level+29) ? 0.033 : (1.00 - drop)
temp_final = (elevation > mountain_level) ? temp*altitude_factor : temp

# 13 直方图均衡（保证海陆比例旋钮可靠）：
values = midpointDisplacement(w, h, rng, initAvg=kAverageElevation, ele_fac: 0.15 * 0.9^round)
hist[1024] = counts(values); cumulative 均衡: v' = cum[v >> 22] * 0xffffffff
nodeElevation: e<water_fac → water_h; e<water_fac+land_fac → linear(water_h..mount_h); else linear(mount_h..summit_h)
```

参数表：25 `blobPower` 0.93–0.9973、`linePower` 0.75–0.93、`jitter` 0.9、PNG 亮度映射 `lightness<0.2 ? l : 0.2+(l-0.2)^0.8`（`heightmap-generator.ts:463-502`）；26 温度 `temps=[0.874,0.765,0.594,0.439,0.366,0.124]`、山线以上每单位 1/30、超 29 单位钳 0.033；13 `kMaxElevation=0xffffffff`、16×16 初始化、`ele_fac` 每轮 ×0.9、`step_x/step_y` 每轮减半下限 2（`map_generator.cc:255-425`）。注意单位与稳定性：25 的 26 温度公式只对山线以上生效且依赖分位（不是绝对海拔）；26 的 `find_threshold_f` 未传 ocean 时按全图而非陆地计算；05 的温室项量纲错 10⁹ 是“看似公式正确、单位错误”的典型。

### P3. 水文：优先队列填洼 + 高程降序 MFD 汇流 + 阈值成河（04/25/26/16）

```text
# 0) 消平等高：对 platform/plateau 叠加 rng*0.001 后再按高程排序（04 post-tectonic）
filled = PriorityFlood(elev, spill)            # 堆按水位，记录 fillDepth 与湖泊种子
order  = indices of land cells sorted by elev desc                 # O(N log N)
flux   = zeros(N); flow_dir = zeros(N)         # D8: 0..7 或 8=无下游

for i in order:
    flux[i] += rain[i] * rainScale             # 04: 降水/月；25: prec/(points/10000)^0.25
    # 湖泊：水位抬到最低岸，溢流/合并（04 gen-dynamic-lakes 多轮前沿推进）
    nbrs = lowerNeighbours(i, filled)          # 严格更低；平局用 idx tie-break
    if nbrs empty: continue                    # 洼地/湖（已填）
    if MFD:
        w[k] = (elev[i]-elev[k]) / Σ(elev[i]-elev[j])   # 按高差分配
        for k in nbrs: flux[k] += flux[i]*w[k]
    else: flow_dir[i] = argminElev(nbrs); flux[argmin] += flux[i]
    # 成河阈值：04 用 2000/6000/15000 分级；25 MIN_FLUX_TO_FORM_RIVER=30、NAVIGABLE=100；26 RIVER_TH=0.02
    if flux[i] >= RIVER_TH and (isMountain(i) or 已有河): markRiver(i, flow_dir)

# 河网拓扑（04 gen-rivers）：从河口反向 BFS 建 basin；按分叉计数拆支流；source/drain 连接；湿地 >2000 且 ≥3 邻
# 河宽（25）：width(offset) = (offset/1.5)^1.8 km；长度级数 ≈ 斐波那契/200
# 蒸发保鲜（04）：if water < 6000 then evap = f(...)  # 大河水永不蒸发
# 编辑后：只重算受影响下游/半径内（P7）；不要每笔全图 priority-flood
```

复杂度：排序 O(N log N)、汇流 O(N·k)（k=4 或 8），无回溯；26 的 `river_sources` 对每格沿流向累加，最坏 O((WH)²)，25 用一次排序解决（`river-generator.ts:240-329`）。参数标定：阈值必须与降水尺度、格面积同量纲；25 的 30/100 与 04 的 2000/6000/15000 不可直接互换（04 格面积/月降水不同）。稳定性：填洼后仍需处理等高于平台的 tie-break；湖泊合并不收敛要设轮数上限（04 用 `lake_divisor=20` 与多轮前沿）。

### P4. 子种子派生、哈希局部随机与生成指纹（26/06/03/01）

```text
# 26 冻结子种子表（100 个 int32 槽位，固定映射，禁止插队）
rng = RandomState(world.seed); sub = rng.randint(0, INT32_MAX, size=100)
STAGE_SEED = {Precipitation:sub[0], Erosion:sub[1], Watermap:sub[2], Irrigation:sub[3],
              Temperature:sub[4], Humidity:sub[5], Permeability:sub[6], Biome:sub[7], Icecap:sub[8], "":sub[99]}

# 06 RimWorld 式哈希合并（每步独立子流 + tile 隔离）
stable_string_hash(s) = fold over utf16: h = h*31 + c, h0=23
hash_combine(seed, v) = seed ^ (v + 0x9E3779B9 + (seed<<6) + (seed>>2))
map_seed(world_seed, tile) = hash_combine(stable_string_hash(world_seed), tile*397)
step_seed = hash_combine(map_seed, SEED_PART_*)   # 826504671, 1182952823, 262606459

# 03 位置+日期+用途的局部随机（无状态，顺序无关）
GetLocalRandomInt(date, queryOffset, maxV):
    dateFactor = (date % 256) + (date % 7843)
    x = seed + Longitude + queryOffset; y = seed + Latitude + queryOffset; z = seed + dateFactor + queryOffset
    return PerlinNoise.GetPermutationValue(ProtectedAbs(x), ProtectedAbs(y), ProtectedAbs(z)) % maxV

# 01 生成指纹（防“生成器变了但旧档在悄悄错位”）
fingerprint = 32-bit mix over 11 terrain layers + 5 vegetation channels(含 count) + 水系/桥/遗迹/矿藏 lists
if saved.fingerprint != regenerate().fingerprint: 弹出 LandChangedDialog（知情选择，不静默坏档）
# 自研建议（[综合推断]）：hash64(seed, stage_id, x, y, salt) → splitmix64 → f32∈[0,1)
# 所有随机入口禁用 Math.random / thread_rng / new Random()；存档保存 seed + pipeline_version + fingerprint
```

### P5. 语义命名：Meaning × NameBase 合成、盐值去重与三级回退（25/03/33）

```text
# 1) 读地点标签（强度 0..3）
site = Sites.read(place, settlement)    # port3/river3(flux≥100)/mouth/mountain3(h≥62)/hill/forest/desert/cold/hot/lake/island/ore/capital/walls/temple...
site += cultureTypeLeanings[culture.type]   # Naval→port/coast/island; Highland→hill/mountain; River→stream/river/mouth

# 2) 抽 Meaning：pattern + tokens（最多 TRIES=12 次）
for attempt in 0..TRIES:
    pattern = weightedPick(BURG_PATTERNS 中 supported[pattern], base.patterns)
    settled = rand() < settledShare(base) (默认 0.85) ? settlementWord(group) : undefined
    tokens  = fillSlots(pattern, {landmark, water, neighbor, settlement, terrain, owner}, site)
    meaning = { pattern, tokens, origin: base.id, salt }
    name    = render(meaning, base)       # 纯函数：seededRandom(`baseId|pattern|tokens|salt`)
    if accept(name): return {name, meaning}   # 长度/重名/渲染一致
return { properName: Names.getBase(base) }     # 纯专名兜底

# 3) 渲染：严格度下降（STRICT→LOOSE→ANY）+ 音变 + 长度修正
render(meaning, base):
    rnd = seededRandom(base.id + "|" + pattern + "|" + tokens + "|" + salt)
    templates = Lexicon.templatesOf(base, pattern), 依 strictness 逐级放宽
    parts = pick(template).slots.map(slot => pick(Lexicon.form(base, concept, slot), rnd))
    name  = SoundRules.join(parts, base.rules, {rolls:预抽随机数, fits: fitsBase})
    if len(name) < MIN or 过长: 换短词形 / 裁根 / 去修饰（effort 0→3）
    if STUTTER 或 stub: 重试/标 whole=false

# 4) 重名三级：盐值重抽（RENAMES=16 用于改名；新名 salt 0..2）→ TRIES=12/LAND_TRIES=48 → NUMBERED=0.12 加编号
# 5) 随机隔离：Toponyms.drawFor(type, id, draw, roll) 按 (type,id) 独立随机流；改名不影响边界/人口
# 6) 中文名基（自研 [综合推断]）：概念词由 33 的 surnames/compoundSurnames/given 词池与 cityPrefixes/Stems/Suffixes
#    （如「白」「石」「河」「堡」「镇」「屯」「集」「关」）提供；realm/clan/era 用 realmNames/clanSuffixes/EraNames 词池。
#    模式可设：owner-generic（王家庄）、feature-generic（白石镇）、modifier-land（临河郡）、numeral（三岔口）。
```

参数：`SETTLED=0.85`、`LANDMARK=0.3`、`FOUNDED=0.4`、`OWN_PEOPLE=0.1`、`CAPITAL_ROOT=0.2`、`LAND_LENGTH=10`、`LAND_REDRAWS=3`、`NEIGHBOR_SHARE=40`、`POOL_CELLS=4`、`SEA_DESCRIBED=0.8`、`TRIES=12`、`LAND_TRIES=48`、`RENAMES=16`、`NUMBERED=0.12`、`BIG_RIVER_FLUX=100`、`GOOD=4`（`toponyms-generator.ts:75-110`、语义命名文档）。稳定性：渲染依赖 `seededRandom` 与 `SoundRules.sort(rules)` 的确定性顺序；新增词库/概念会改旧图同名性，必须进 `ContentHash` 或保留旧名（“waters keep old names”，`WATER_SHARE=0.5`）。中文名基里“盐值”同样适用：同姓同模式冲突时递增 `salt` 换次选字，而不是重新抽姓氏。

### P6. 覆盖层描述符、量化与渲染管线（02/11/04/05/03 汇总；[综合推断] 统一类型）

```text
type OverlayKind = Continuous | Diverging | Categorical
type Quantizer    = Linear(lo, hi) | Log(lo, hi) | Quantile(buckets) | Thresholds([t...])
type OverlayDesc = {
  id: str; label: l10n; kind: OverlayKind; source: FieldRef | DerivedFn;
  quantizer: Quantizer; palette: PaletteId | Lut64; granularity: Tile | Province | Mixed;
  update: DirtyDriven | Slow(sec) | Static; debug: bool; z: u16; legend: LegendSpec;
  persist: false          # 覆盖层永远不落盘
}
# 取值与色阶（示例：02 温度的 64 级映射）
idx = clamp(floor((temp - 263.15) / (50.0 / 64)), 0, 63)     # 参考 02 overlay.rs:38-106
# 05 数据视图：Normal/Temperature(蓝→红, -50..50°C)/WaterVapor(黑→黄)/WindMagnitude(RG 编码 0..200 km/h)/Rainfall(青→蓝)
# 04 map mode：{TILE|PROVINCE|MIXED} × {STATIC|DYNAMIC|DYNAMIC_PROVINCE_STATIC_TILE}
# 刷新：只在源字段 dirty chunk / 切层 / 读档时重建；慢速烘焙覆盖层（如 11 的 5s）只用于极慢场
# 渲染：CPU 为每块生成 RGBA8 纹理（或写顶点属性），GPU 用 LUT/色带；α=0.4 半透明叠加，底图切单色/降饱和
```

参数参考：02 `N_POINTS=64`、温度 263.15 K 起每 `50/64 K` 一档、降雨 40 mm/档、生物量 12 kg/m² 满档、埋碳对数式（`overlay.rs:39-106`）；11 `OverlayDescriptor.ColorMapOption ∈ {Jet, Random, Palette}`、`updateInterval=5f` 秒、100×100 纹理（`OverlayDescriptor.cs:29-34`、`OverlayMap.cs:34,371-387`）；04 44 个地图模式（`map-modes.lua:18`）；03 `PlanetOverlay` 40+ 枚举（`Manager.cs:34-77`）；05 5 视图（`planet.zig:182-188`、`terrain.fs:131-153`）。

### P7. 编辑命令、撤销与四级重算（25/19/20/01/12 汇总；[综合推断] 推荐实现）

```text
struct EditCmd { id, kind: Raise|Lower|Smooth|Flatten|PaintBiome|PaintOwner|PaintCulture|PlaceCity|PaintResource|...,
                 area: Circle|Rect|CellSet, params, before: Option<Patch>, after: Option<Patch>,
                 cost: Option<ResourceCost>, lockCheck: true, timestampTick }

apply(cmd):
    validate(cmd)                                  # 边界、可编辑性、资源/成本（02 CursorAction 先校验再改世界）
    patch = capture(cmd.area, fields=cmd.affectedFields)        # 逆补丁
    writeThroughSingleEntry(cmd)                   # 单一 setter：内部置 dirty、邻接、版本号
    dirty |= cmd.area; revision++; scheduleRecompute(tierFor(cmd))
    undoStack.push({cmd, patch}); redoStack.clear()

undo():
    e = undoStack.pop(); applyPatchInverse(e.patch); dirty |= e.area; revision++; scheduleRecompute(...)
    redoStack.push(e)

tierFor(cmd):
    T0: 立即（≤半径 16 单格派生：高度、温度偏移、群系、占用、覆盖层脏块）
    T1: Debounce(250..700ms)（有界区域：下游汇流 ≤ 影响半径；区域图/寻路/邻接；建筑/城市有效性）
    T2: 仅当海平面/全球温度/降雨倍率/CO₂ 改变：256² 粗格气候重算 + 双线性上采样
    T3: 仅当 seed/尺寸/地形模板/导入：整条步骤表；用里程碑快照 + 事务回滚；重建期间禁止 snapshot()

globals: worldSeed, generationRevision, heightVersion, waterVersion, contentFingerprint
```

要点：T1 的“有界区域”建议先取 `[x-r, x+r]` 再沿 `flow_dir` 下游扩到汇流终点/海岸，或对 1024² 直接全图单线程 priority-flood（Rust 下可控制在数毫秒级，需基准）；连续笔刷合并为一次（01 的 0.7 s 静默）；重算中 `snapshot()` 抛错/返回 null，禁止半结算存档；撤销栈在换种子/读档/世界代际变更时清空。

### P8. PNG 地图导入映射与校验（04/25/26/w01 汇总；[综合推断] sidecar schema）

```text
# 1) 16-bit/8-bit 灰度高度图（04 的既有协议，recommended）
h = pixelR                                   # 8-bit; 16-bit 用 r*256+g 或读单通道
if h <= sea_level_px (04 默认 94):
    elevation_m = -((sea_level_px - h) / sea_level_px) * 8000      # 深海深度
else:
    elevation_m = ((h - sea_level_px) / (255 - sea_level_px)) * maxElev_m  # 04: ±8000m
# 2) 25 的 0..100 映射：lightness<0.2 ? l : 0.2+(l-0.2)^0.8 → height 0..100（SEA_LEVEL=20）
# 3) 板块/地壳图（w01）：
#    crustmap：白=大陆地壳，黑=大洋地壳（不是海岸线；不含火山弧/热点岛；含大陆架）
#    platemap：每板块唯一颜色，边界必须像素级锐利、无抗锯齿；黑白两点(0,0,0)/(255,255,255)定义运动方向
# 4) sidecar JSON（自研）：
{ schemaVersion: 1, width: 1024, height: 1024, kind: "heightmap|crustmap|platemap",
  seaLevelPx: 94, elevRangeM: [-8000, 8000], seed: null|u64, generator: "wb", generatorVersion: "0.1.0",
  fingerprint: "blake3:...", createdAt: "...", palette: ["#ffffff","#000000",...] }
# 5) 校验：尺寸匹配/像素位深/范围/调色板颜色数≤上限/指纹（若提供 seed 则重生成对照）/预览缩略图
# 6) 导入工作流三选一（w01）：Random / crust+plate / heightmap-only（明确告知只生成气候、其余占位为随机）
```

注意：无 sidecar 的 PNG 必须让玩家确认海平面与高程范围；颜色图必须预检颜色数并拒绝抗锯齿渐变（否则每个渐变像素被当成独立小板块——w01 教程原话）；像素到格的缩放（1024→512/2048）用面积平均而非最近邻。

### 参数与数据结构速查表

| 主题 | 字段/参数 | 取值/单位 | 来源锚点 |
|---|---|---|---|
| 网格 | cellsDesired / jitter / SEA_LEVEL | 1k–100k（默认 10k）/ 0.9 / 20（0–100） | `25:src/model/graph/grid-generator.ts:31-48`、`height-utils.ts` |
| 高度模板 | blobPower / linePower / Hill 重试 | 0.93–0.9973 / 0.75–0.93 / 50 次 | `25:heightmap-generator.ts:27-64,87-122` |
| 气候 | 温度递减 / 温度带阈值 / 分位 | 4.3 ℃/km（04）或 6.5 ℃/km（25）；26 山线以上 1/30 每高程单位 | `04:climate/utils.lua:168-171`、`25:temperature-generator.ts:42-45`、`26:temperature.py:88-95` |
| 降水 | 地形雨/海陆水汽/群系矩阵 | 25: +5 水汽、`diff*(h/70)^2`、MAX 85；26: 6 octave × `t^1.25*0.8+0.2` | `25:precipitation-generator.ts:44-52`、`26:precipitation.py:31-109` |
| 河流 | 成河/通航阈值 | 25: 30/100；26: 0.02；04: 2000/6000（流量） | `25:river-generator.ts:17-19`、`26:erosion.py:21`、`04:gen-rivers.lua` |
| 命名 | 模式/盐值/重试/编号 | 10 patterns；salt 0..2；TRIES 12、LAND 48；NUMBERED 0.12 | `25:toponyms-generator.ts:75-110,719-725` |
| 覆盖层 | 色阶/量化/节流 | 64 级（02）；5 s 烘焙（11）；44 地图模式（04） | `02:src/overlay.rs:29,38-106`、`11:OverlayMap.cs:34,371-387` |
| 渲染 | 分块/上传 | 30×30 块 `maxSprites=8100`（12）；4×4 px/格（03）；38 图层（25） | `12:FloorRenderer.java:35-58`、`03:Manager.cs:221,2624-2661`、`25:layers.ts:264-411` |
| 编辑 | 笔刷/去抖/历史 | `0.5+0.5cos(d/R·π)`（01）；0.7 s 静默（01）；history 100（25） | `01:terrain-editing.ts:74-76`、`water-recomputation.ts:11`、`25:paint-editor.ts:51-63` |
| 导入导出 | 高度图映射/格式 | 04 sea_level=94→±8000 m；25 亮度→0–100；26 GDAL elevation | `04:world-loader.lua:209-219`、`25:heightmap-generator.ts:463-502`、`26:imex/__init__.py:52-167` |


## 选型决策树 / 决策矩阵

### 决策树（《新世界盒》地图工作台）

```text
Q1 世界是 2D 俯视瓦片沙盒吗？ ──是──► 方形瓦片（1024²，1 格=4 m）+ 64×64 逻辑区；粗格气候 256²
   └─否（球面 RPG/大战略）──► 测地球（05）或 cube-sphere（37/04）；用 w01 拓扑无关接口，核心规则不感知网格
Q2 需要“物理层规则格 + 社会层不规则区”吗？
   ├─否（首版）──► 只在方形格上做连通分量/区域图（01/03），不做 Voronoi
   └─是（地图编辑器/宏观区划）──► 加 25 式两级 Voronoi 作为派生层；存档只存 points+boundary，重建
Q3 玩家能否改地形？
   ├─否 ──► 生成后只读，仅存档/导出
   └─是 ──► 单写入口 + 逆补丁 + 四级重算（T0 即时 / T1 去抖有界 / T2 粗格气候 / T3 快照回滚）
Q4 地图展示走哪条渲染路径？
   ├─编辑器/导出/矢量标注 ──► SVG/字符串整层写入 + 视口物化（25）
   ├─实时沙盒（Bevy/wgpu）──► 分块纹理/ChunkMesh + 覆盖层 shader 从字段纹理采样（12/03/05）
   └─原型期（Web/Canvas）──► CPU 颜色缓存 + 单张纹理整传（04/03）；不要逐格实体
Q5 命名是中文为主吗？
   ├─是 ──► 语义层（pattern+tokens+salt）+ 中文 NameBase（33 词池：姓氏/城市前后缀/国号/年号）
   ├─多语言/幻想 ──► 25 的 Meaning × NameBase（78 语言，含 Markov 造词 + SoundRules）
   └─仅原型 ──► 27 Tracery 模板；但保留独立 seed 与重名表
Q6 需要导入外部地图吗？
   ├─是 ──► 三工作流（随机 / crust+plate / heightmap-only）+ sidecar JSON + 预览/校验
   └─否 ──► 仍导出 PNG/JSON 供备份与分享；带 fingerprint
```

### 决策矩阵

| 维度 | 方形瓦片 + chunk 纹理（推荐） | 两级 Voronoi（25） | 测地球 icosphere（05） | 立方球 cube-sphere（04/37） | 经纬格（03） | SVG 图层（25 表现层） |
|---|---|---|---|---|---|---|
| 2D 笔刷编辑 | ✓ | ⚠️（点/格映射复杂） | ✗ | ✗ | ⚠️ | ✓（矢量导出） |
| 大地图性能（1024²+） | ✓ | ⚠️（10 万格内可） | ⚠️（8.5 MB/帧顶点） | ⚠️ | ✓（2D） | ✗（DOM 爆炸） |
| 球面无极点畸变 | ✗ | ✓（需球面投影） | ✓ | ✓ | ✗ | ✓（导出） |
| 存档体积/重建 | ✓（数组直存） | ⚠️（存 points 重建） | ✓ | ✓ | ✓ | ⚠️（DOM/SVG 非数据） |
| 社会量不规则边界 | ⚠️（需区域图） | ✓ | ⚠️（6 邻域） | ⚠️（跨面） | ⚠️ | ✓ |
| 实现复杂度 | 低 | 中高 | 中高 | 高（跨面表） | 低 | 中 |
| 覆盖层/shader 友好 | ✓ | ✓ | ✓ | ✓ | ✓ | ✗（每层字符串） |
| 与 WorldBox 数据模型一致 | ✓（zone×64 / 双层 tile） | ✗ | ✗ | ✗ | ⚠️ | ✓（仅表现） |

## 避坑清单

1. **全局替换 `Math.random` / 未种子化 `love.math.random` / `thread_rng`** — 现象：任何新增随机调用或步骤顺序变化都会让整张图漂移，旧档不可复现。代表：`25:src/model/graph/grid-generator.ts:32`、`04` 运行期（`DEEP_DIVE_geology_climate_pipeline_SUMMARY.md:17`）、`21:crate/src/lib.rs:42`、`23:CalculatePopulation.cs:67-69`。规避：显式 `Rng` / `hash(seed, domain, x, y, salt)`；子种子表冻结；金种子回归。
2. **无 sidecar 的 PNG 高程图 / 未校验的板块色图** — 现象：海平面/量纲错位、抗锯齿像素被当成成千上万小板块。代表：w01 教程明确要求板块边界“像素级锐利、无抗锯齿”（`thread-15.body.txt:15-22`）；04 的高度图 `sea_level=94` 与精确色表硬编码（`world-loader.lua:150-219`）；26 参数不完整入档（`worldengine/model/world.py`/HDF5 仅存 seed/n_plates/ocean_level/step）。规避：sidecar JSON（尺寸/海平面/范围/版本/指纹/调色板）+ 预览校验 + 拒绝模糊边界/超色数。
3. **把“文档/README 的科学宣称”当实现** — 现象：引用“雨影/风带/洋流/real physics”但代码未实现或量纲错。代表：26 `simulations/precipitation.py:31-109` 不读 elevation/风（README 宣称 rain shadow 未实现）；05 温室项少乘 10⁹（`DEEP_DIVE_climate_grid_simd_SUMMARY.md:10`）；02 README real physics 仅量纲近似；17 文档 zlib 实为 Zstd（SUMMARY）。规避：引用前回代码；文档标“已实现/未实现/实验”。
4. **把渲染结果当数据库 / 把行下标当 schema** — 现象：改图层/字体/样式就牵动迁移；插字段就错位。代表：`25:src/services/io/save.ts:72-221`（记录 5 存整页 SVG，`TEMPORARY SAFETY MEASURE`；行下标 0–56 大量空占位；`docs/updates/v1.149.0` 自述 “using its own drawing as a database”）。规避：存档只存状态（JSON/分区二进制 + 显式版本迁移），不存 DOM/SVG；新字段用键名。
5. **多重手工重建路径悄悄落后于主生成管线** — 现象：Keep/Risk/Erase 三套路径不同步，新增步骤后旧路径漏算。代表：`25:generation-pipeline.md:181-208` 自述 Keep、Risk、Resample “not (yet) expressed as pipelines, and each one is a site that can silently fall behind”；`ErasePipeline` 与主 `GenerationPipeline` 手工同步（`:167-169`）。规避：用同一份步骤声明派生擦除/重算清单；加“新增步骤 checklist 测试/断言”。
6. **每格一个对象/节点/脚本调用（热路径）** — 现象：10 万+格时 DOM/GameObject/实体爆炸；每帧 Lua 取样卡顿。代表：`10:Assets/Scripts/GameObjects/TileSpriteController.cs:42-61`（每瓦片一个 GameObject）、`11:OverlayMap.cs:389-393`（每帧 `valueAt`）、`25` 无 Worker + `graph-density.ts:26-27` 性能悬崖。规避：SoA + 分块纹理 + 批量上传；覆盖层按 dirty chunk 重算；脚本只在低频/热区外。
7. **高度图编辑后直接全图重跑而不做去抖/增量** — 现象：连续笔刷每格触发一次 `priority_flood`/`pack` 重建，UI 冻结。代表：`01:water-recomputation.ts:11,101-117`（0.7 s 静默 + `snapshot()` 拒绝半结算）；`25:heightmap-editor.ts:452-507`（三模式并提示“可能产生不可预测错误”）。规避：四级重算 + 去抖 + 可取消作业 + `generationRevision`；风险操作先快照。
8. **重生成/换 seed 冲掉用户成果** — 现象：重跑后手改城市/道路/地形消失或错位。代表：`25:src/model/map-restoration.ts:65-144`（`lock` + 快照恢复 + 地形不沉 burg + `GraphOverride.restore`）、`01:docs/plan.md:80-101` 自述 0.6.4 河道改造让旧档把编辑恢复到新河道上。规避：实体 `lock` + 生成器跳过；按位置/特征匹配恢复；生成器版本/指纹进存档并弹知情提示。
9. **命名随机流污染主生成流、重名无去重** — 现象：改一个名字导致边界/人口变化；或出现两个“白河镇”。代表：25 特意用 `drawFor`/`seeded` 隔离并断言无重名（`semantic-names.md:380-399`）；反例：`03` 语言只在 `GenerateNewLanguage` 生成一次，无音变/借词（`CellCulture.cs:493-509` 附近）；`27` 无盐值去重。规避：每实体独立流、`taken` 集合、三级去重、meaning 随存档。
10. **编辑工具绕过成本/合法性校验** — 现象：调试工具/神力可无损改世界、破坏经济或联机公平。代表：`02:src/action.rs:110-143` 的 `EditBiome/ChangeHeight/PlaceSettlement/CauseEvent` 无成本检查，仅靠主工具栏不暴露（`ui/debug_tools.rs`，Alt+F12）；`32` 五委托/笔刷路径需 `PowerDelegateSelector` 纯函数矩阵防漂移。规避：工具类型分层（`GodAction` vs `DebugAction`），校验/成本前置，命令入队。
11. **位域/“假 union”无 schema、无尺寸断言** — 现象：字段顺序/对齐变化静默破坏旧档与跨平台。代表：`36:df.d_basics.xml:11001-11002`（位段按模式复用）、`df.world.xml:572` 注释“not a compound, beware of alignment problems”；共享上下文 A-01 要求 `size_of` 断言。规避：单一定义源 + 生成/手写 schema + `size_of` 与 CI 尺寸 diff；位域集中注册表。
12. **分位阈值/参数依赖全局图，跨分辨率漂移** — 现象：同一算法 512²/1024²/2048² 产出的山比例不同；`find_threshold_f` 未传 ocean 时按全图而非陆地。代表：`26:worldengine/generation.py:112-113`、`simulations/basic.py:47-85`；25 的 `blobPower/linePower` 按格数查表（`heightmap-generator.ts:27-64`）。规避：分位阈值显式 `mask=land`；所有比例参数用分位/归一化；按格数缩放表进版本。
13. **覆盖层量化/色阶与数值单位不匹配** — 现象：温度读数是 K，映射却按 °C；某值全图趋同或爆表。代表：`05` 温室项 10⁹ 错导致遥感读数异常（`DEEP_DIVE_climate_grid_simd_SUMMARY.md`）；02 温度以 263.15 K 起、05 以 −50..50 °C；04 `draw_precipitation` 彩色模式实际按湿度着色（`draw.py:545` FIXME）。规避：覆盖层描述符写死单位与映射范围；单点面板显示原始值+单位；加载期断言范围。
14. **把覆盖层/标签当模拟状态持久化或每帧全量重画** — 现象：存档膨胀、切换图层卡顿、旧档包含渲染副本。代表：`25` 存档记录 5 存整页 SVG；`03:Manager.cs:2624-2661` 只在脏格集合上更新；`11` 5 s 烘焙。规避：覆盖层 `persist=false`；按 dirty chunk/事件刷新；图例/色带数据与字段解耦。
15. **“程序化城市/建筑”随机用运行时 RNG 或可变全局** — 现象：同一地块每次读档/重载外观变化。代表：`19:architecture/language.rs:13-78` 用 `seed((lot.original_lot_id, ident))` 保证稳定；25 的四叉树间距退让需记录最终间距；33 命名独立随机源。规避：建筑随机全部按 `(city_id, lot_id, rule_id, salt)` 寻址；规则树/词表版本进 `ContentHash`。
16. **只看 SUMMARY/文档就下手，忽略源码里的“静态缺陷”** — 现象：照搬了 27 的 `remove_social_rule` 误调 `add_rule`、11 的 `Parameter.ToJson` 只写首键、33 的 Harmony 字符串签名空枪等。代表：各项目 REPORT §12/“避坑”清单；本专题已对 20+ 份 REPORT 与 25+ 条源码锚点核验。规避：迁移前逐条对 `REPORT.md` 的“不要照抄”与 `notes/rejected/`。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 工作量/风险按 1 人周估算；锚点为参考来源。

### Must（P0，不做中后期返工）

| 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|
| M1 网格与分块契约 | 1024² 方形瓦片、1 格=4 m、64×64 逻辑区、32×32 派生块；写死 `CellFields` 16 B 预算与 `size_of` 断言 | 32 `docs/game-api-notes.md:15-32`；36 `df.block.xml:256-325`；共享上下文 A-01/A-03 | 低 / 风险：与 04 章字段协调 |
| M2 步骤表生成器 + 子种子冻结 | `Vec<GenStep{id, run, seed_slot}>`；`seed = hash64(world_seed, stage_id)`；阶段计时/可单步重跑 | 25 `generation-pipeline.ts:38-85`；26 `generation.py:218-233`；06 `native_mapgen.rs:140-156` | 中 / 风险：步骤顺序成契约，改序要升 `generatorVersion` |
| M3 粗格气候 256² + 双线性 + 4.3 ℃/km | 温度 = 纬度基温 + 高程递减；降水 = 风带扫掠/雨影（MAP 上限）；群系 5×26 或表驱动；`TEMP_DELTA_PER_KM=4.3` | 04 `climate/utils.lua:124-196`；25 `biomes-generator.ts:150-156`；03 `World.cs:2551-2646` | 中 / 风险：雨影/风带参数需对照真实地球回归（w01 教训） |
| M4 填洼 + 降序 MFD/D8 汇流 + 河网 | priority-flood + 高程排序单趟 + 流量阈值（先标定 1024² 的 30/100 或分位）；`flow_dir` 1 B/格；大河水不蒸发 | 04 `calculate-waterflow.lua:51-367`；25 `river-generator.ts:240-329`；16 `sim/mod.rs:1474-1500`；01 水文阈值 | 中高 / 风险：平局/湖泊收敛；需金样测试 |
| M5 单一写入口 + 脏区/版本号 + 四级重算 | `TerrainEdit` 命令 → setter（dirty/邻接/统计）→ T0/T1（去抖 ≤300 ms，可取消）/T2/T3（快照回滚）；快照期间禁存档 | 12 `Tile.java:240-299,609-705`；25 `map-restoration.ts:65-144`；01 `water-recomputation.ts:11` | 中高 / 风险：T1 有界范围正确性需原型调参 |
| M6 命令式撤销/重做 | `EditCmd{before, after}` + 逆补丁；栈上限 100；世界代际/读档/换种子清栈；结构编辑走 Plan diff | 25 `paint-editor.ts:51-63`；19 `cb_planning/src/lib.rs:489-568`；20 `SnapshotDelta.cpp:5-75` | 中 / 风险：派生字段必须全进 patch，否则撤销不完整 |
| M7 覆盖层注册表 + 7 个必需图层 | OverlayDesc{source, kind, quantizer, palette, granularity, update, debug}; 先做海拔/温度/湿度/资源/文化/冲突/疆域；GPU LUT 或分块纹理 | 02 `overlay.rs:38-106`；04 `map-modes.lua:18-40`；03 `Manager.cs:34-77`；05 `planet.zig:182-188` | 中 / 风险：冲突/疆域数据源需与专题 08 对齐 |
| M8 命名系统（中文名基 + 语义两步 + 盐值去重） | `Meaning{pattern, tokens, origin, salt}` + `NameBase`（33 中文词池）+ `seededRandom` 纯函数 + 每实体独立流 + taken 集合 + 三级去重 | 25 `meanings.ts:163-196`、`toponyms-generator.ts:289-322`；33 `ZhuluChineseNameService.cs:143-160`、`ChineseNames.json` | 中 / 风险：词库整理与测试；需定义哪些名字可锁 |
| M9 地图导入/导出 | PNG 8/16-bit 高度图 + JSON sidecar（seaLevel/elevRange/version/fingerprint/palette）+ 三工作流向导 + 校验/预览；导出 PNG/JSON/GeoJSON | 04 `world-loader.lua:103-415`；w01 `thread-15/17`；25 `export.ts:997-1009`；26 `imex/__init__.py:52-167` | 中 / 风险：无 sidecar 的第三方图需用户确认 |
| M10 调试可视化与验收基线 | 每阶段 `--dump-heatmap`（4 个 debug 通道即可）、F3 单点面板（原始值+单位）、固定种子金样图、管线耗时；调试工具与正式工具类型分离 | 04 `world.lua:12-36`；05 `play.zig:986-1046`；03 `InfoPanelScript.cs:20-1277`；02 `action.rs:110-143` | 低中 / 风险：无 |

### Should（P1，显著提升质量/效率）

| 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|
| S1 规则/模板笔刷与原版地形编辑 | 高度模板 DSL（Hill/Range/Trough/Strait/Mask）+ 笔刷 `0.5+0.5cos(d/R·π)` + Keep/Erase/Risk 三模式 | 25 `heightmap-generator.ts:87-365`；01 `terrain-editing.ts:74-76`；25 `heightmap-editor.ts:443-507` | 中 / 风险：模板/格数缩放表 |
| S2 图层/分块渲染优化 | 64×64 区块纹理；`ChunkMesh`/SpriteCache 思路；terrain 与 overlay 同块脏；视口只物化标签/图标 | 12 `FloorRenderer.java:35-58`；03 `Manager.cs:2624-2661`；25 `viewport-renderer.ts:58-130` | 中 / 风险：Bevy 管线需原型验证 |
| S3 程序化聚落外观 | 城市中心选址（四叉树间距 + 评分 + `lock`）+ 人口分组（capital/city/town/village/hamlet/fort…）+ 2D 规则铺块（道路/建筑/装饰），随机 `(city_id, lot_id, rule_id)` | 25 `burgs-generator.ts:106-182,545-630`；19 `architecture/language.rs:13-78`、`architecture_rules.yaml` | 中高 / 风险：规则艺术/资产量 |
| S4 河流/湖泊与编辑耦合 | 河口反推拓扑、可通航、湿地；编辑后仅沿 `flow_dir` 下游重算；湖面缓升 5 s/0.25 s 步 | 04 `gen-rivers.lua:41-109`；01 `water-recomputation.ts:101-193` | 中 / 风险：湖泊合并收敛 |
| S5 命名级联与文化/语言切换 | NameBase 可切换重渲染；`after/own/salt` 级联；语言 id 随文化；旧名保留策略 | 25 `semantic-names.md:151-163,380-382`；03 `Language.cs`；27 `tracery.py` | 中 / 风险：改名/重名与 UI 撤销 |
| S6 数据视图/覆盖层扩展 | 气候（1/7 月温度/降水/风）、柯本、人口/繁荣/开发、宗教/语言/外交/贸易、迁移压力、流域、板块 | 04 `map-modes.lua`（44 模式）；03 `PlanetOverlay`（40+）；02 `overlay.rs`（6 层） | 低中 / 风险：每个图层需定义数据源与 LUT |
| S7 跨地图/跨版本迁移 | 显式 `saveVersion` + 迁移链 + 生成指纹守卫 + 迁移只在加载时一次、不重跑生成器、不改用户数据 | 25 `auto-update.ts:131-180`、`docs/architecture/architecture.md:545-552`；01 `generation-fingerprint.ts:45-111` | 中 / 风险：与专题 12 存档契约一致 |

### Nice（P2，有余力再做）

| 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|
| N1 两级 Voronoi/区域派生层 | `grid→pack` 仅用于宏观社会量（文化/国家/省/市场腹地）或地图编辑器导出；`delaunator` + 半边结构；存档只存 points/boundary | 25 `grid-generator.ts:31-48`、`pack-generator.ts:17-65`；37 `_extracted/38.md:23-53` | 中高 / 风险：与方形核心的映射成本 |
| N2 球面世界（二阶段） | 测地球（05）或 cube-sphere（37）替代平面；拓扑无关邻居接口（w01）；只改坐标/邻接/渲染，不动规则 | 05 `utils.zig:66-195`；04 `world.lua:46`；37 `_extracted/42.md:18-30` | 高 / 风险：存档/寻路/渲染全改 |
| N3 3D/高程烘焙外观 | 渲染期噪声侵蚀外观（非水力模拟）、hillshade/卫星视图 | 25 `erosion-bake.ts:1-60`；26 `draw.py:380-494` | 中 / 风险：只影响视觉 |
| N4 地图协作文本/Mod 数据层 | 名基/群系/高度模板/覆盖层定义/商品表全部进 `options.map` 或数据文件；zod/强类型 schema 校验 | 25 `options-model.ts:45-60`、`configuration.md:5-17`；02 `assets.rs:182-411` | 中 / 风险：数据校验与内容版本 |


## 证据锚点汇总

> 共 104 条（编号 1–104）；标注 [已回核] 的已直接读取 `repos/<id>/` 对应行确认，未标记者来自已回查的 `reports/<id>/REPORT.md` / `DEEP_DIVE_*_SUMMARY.md` / `APPENDIX.md`，锚点格式为 `project_id:path:line` + 符号。

### 25-fantasy-map-generator（地图网格、管线、命名、渲染、导出）

1. `25-fantasy-map-generator:src/model/graph/grid-generator.ts:31-48` — `Grid.generate`：`Math.random = Alea(seed)` 后 `Lattice.placePoints` + `calculateVoronoi` [已回核]
2. `25-fantasy-map-generator:src/model/graph/pack-generator.ts:17-65` — `Pack.generate`：海岸长边插中点再 Voronoi；`splitDistance` 计算 [已回核]
3. `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85` — 46 步 `generationPipelineSteps` 步骤表 [已回核]
4. `25-fantasy-map-generator:src/model/pipeline.ts:13-49` — `Pipeline.run` 计时/错误包装/`aside`
5. `25-fantasy-map-generator:src/model/physical/heightmap-generator.ts:87-122` — `addHill` BFS 扩散与重试 [已回核]
6. `25-fantasy-map-generator:src/model/physical/heightmap-generator.ts:463-502` — 预制 PNG 高程图亮度映射
7. `25-fantasy-map-generator:src/model/physical/river-generator.ts:17-19,240-329` — `MIN_FLUX_TO_FORM_RIVER=30`、`MIN_NAVIGABLE_FLUX=100`、`drainWater`
8. `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156` — `biomesMatrix[5][26]`
9. `25-fantasy-map-generator:src/model/physical/coastline-generator.ts:30-41` — 中点位移分形参数
10. `25-fantasy-map-generator:src/model/society/names/meanings.ts:163-196` — `compose`：`seededRandom(base|pattern|tokens|salt)`、STRICT→ANY、长度修正 [已回核]
11. `25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:289-322` — `burg` 命名循环 `TRIES=12` [已回核]
12. `25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:75-110` — `SETTLED=0.85`、`LANDMARK=0.3`、`FOUNDED=0.4`、`RENAMES=16`、`NUMBERED=0.12` [已回核]
13. `25-fantasy-map-generator:src/model/society/names/toponyms-generator.ts:719-725` — `for (const salt of [0,1,2])` 盐值重抽 [已回核]
14. `25-fantasy-map-generator:src/model/society/names/sites.ts:86-130` — `Sites.read` 地点 tag 与权重
15. `25-fantasy-map-generator:docs/domain/semantic-names.md:116-163,379-399` — 两步法、音变/借词、随机隔离、场景测试
16. `25-fantasy-map-generator:src/model/political/burgs-generator.ts:106-182,545-630` — 四叉树间距选首都/城镇；`defineGroup`/`defineFeatures`
17. `25-fantasy-map-generator:src/model/political/states-generator.ts:456-522` — FlatQueue Dijkstra 国家扩张
18. `25-fantasy-map-generator:src/renderers/layers.ts:264-411` — 38 层 `mapLayers`（顺序即 z 序） [已回核]
19. `25-fantasy-map-generator:src/renderers/layers.ts:171-177,229-255` — `eraseAll`、隐藏 `eraseContent`/`keepContent` [已回核]
20. `25-fantasy-map-generator:src/renderers/draw-states.ts:13-29` — `statesBody.innerHTML = buildFillPaths(...)` [已回核]
21. `25-fantasy-map-generator:src/renderers/viewport/viewport-renderer.ts:58-130` — `ViewportRenderer` 按 bounds 物化 [已回核]
22. `25-fantasy-map-generator:src/controllers/paint-editor.ts:51-63,296-313` — `historyLimit=100` 的每笔旧值栈 [已回核]
23. `25-fantasy-map-generator:src/model/map-restoration.ts:65-144` — `applyHeights` 事务 + 快照 + 恢复 `GraphOverride` [已回核]
24. `25-fantasy-map-generator:src/services/io/save.ts:72-221` — `.map` 行记录（记录 5 为 SVG）
25. `25-fantasy-map-generator:src/services/io/export.ts:997-1009`、`export-json.ts:10-14` — SVG/PNG/JPEG/GeoJSON；四种 JSON 导出
26. `25-fantasy-map-generator:docs/architecture/generation-pipeline.md:181-208` — 三套手工重建路径自述

### 26-worldengine / 04-songs-of-foss / 05-stella-dei（管线、气候、水文、球面、调试）

27. `26-worldengine:worldengine/generation.py:218-233` — 100 个冻结 `sub_seeds` 与槽位映射 [已回核]
28. `26-worldengine:worldengine/simulations/temperature.py:88-95` — 温度公式与山线以上 1/30 递减 [已回核]
29. `26-worldengine:worldengine/simulations/precipitation.py:31-45` — 降水 `_calculate` 仅用自身噪声/温度曲线 [已回核]
30. `26-worldengine:worldengine/simulations/biome.py:10-30` — Holdridge 嵌套分类 [已回核]
31. `26-worldengine:worldengine/simulations/basic.py:47-85` — `find_threshold_f` 分位阈值
32. `26-worldengine:worldengine/imex/__init__.py:52-167` — GDAL 导出 height（12 种格式短名）
33. `26-worldengine:worldengine/generation.py:112-113` — `find_threshold_f(e, 0.10)` 未传 ocean 的注释矛盾
34. `04-songs-of-foss:sote/libsote/world-generator.lua:171-227` — `gen_phase_02` 固定阶段顺序 [已回核]
35. `04-songs-of-foss:sote/game/climate/climate-simulation.lua:35-275` — 气候合成常量与公式 [已回核]
36. `04-songs-of-foss:sote/game/climate/utils.lua:124-196` — 双线性采样 + `TEMP_DELTA_PER_KM=4.3`
37. `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367` — `process_tile_waterflow` 单趟水量平衡、`<6000` 才蒸发 [已回核]
38. `04-songs-of-foss:sote/libsote/hydrology/gen-rivers.lua:41-109` — 河口反向 BFS 建盆地
39. `04-songs-of-foss:sote/game/scenes/world-loader.lua:103-415` — `default/tectonics.png`、waterflow 色表、heightmap（`sea_level=94`） [已回核]
40. `04-songs-of-foss:sote/game/scenes/game/map-modes.lua:18-40` — `new_map_mode` 44 项与粒度/更新类型 [已回核]
41. `04-songs-of-foss:sote/libsote/world.lua:12-36` — `world:adjust_debug_channels` 分配/释放调试通道 [已回核]
42. `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` — 群系有序匹配（实际最后匹配覆盖，见 DEEP_DIVE 摘要）
43. `05-stella-dei:src/utils.zig:66-195` — `subdivide` 二十面体细分/边中点归一化 [已回核]
44. `05-stella-dei:src/simulation/planet.zig:204-232` — 点/面与 `[][6]u32` 邻接
45. `05-stella-dei:src/simulation/planet.zig:702-1184` — 温度/水汽/风/降水公式
46. `05-stella-dei:src/simulation/planet.zig:182-188` — `DisplayMode` 5 视图
47. `05-stella-dei:src/states/play.zig:986-1046` — F3 单点 17 项物理量面板
48. `05-stella-dei:src/shaders/terrain.fs:131-153` — 5 数据视图着色器分支

### 01 / 02 / 03 / 06 / 32 / 33（编辑、叠加层、命名、WorldBox 约束）

49. `01-ashfolk:src/generation/generation-fingerprint.ts:45-111` — `generationFingerprint` 哈希 [已回核]
50. `01-ashfolk:src/simulation/world/water-recomputation.ts:11,101-117` — `QUIET_SECONDS_BEFORE_RECOMPUTE=0.7` 与 `recompute()` [已回核]
51. `01-ashfolk:src/simulation/world/terrain-editing.ts:74-76` — `brushFalloff = 0.5+0.5*cos(d/R*PI)` [已回核]
52. `01-ashfolk:src/simulation/nature/succession.ts:72,175-211` — `climaxOf` 哈希与 72 天恢复
53. `02-gaia-maker:src/overlay.rs:38-106` — `ColorMaterials::get` 6 层、64 级映射 [已回核]
54. `02-gaia-maker:src/draw.rs:532-544` — `corner_idx` 3×3 角块 5 种角型 [已回核]
55. `02-gaia-maker:src/screen.rs:33-45` — `CursorMode` 10 态 [已回核]
56. `02-gaia-maker:src/action.rs:32-200` — `CursorAction` 分发与成本校验
57. `02-gaia-maker:src/planet/mod.rs:135-151` — `Planet::advance` 12 阶段
58. `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991` — `GetLocalRandomInt` [已回核]
59. `03-worlds:Assets/Scripts/WorldEngine/Languages/Language.cs:265-340` — `GenerateMorpheme` 音系音节 [已回核]
60. `03-worlds:Assets/Scripts/WorldEngine/Manager.cs:2624-2661` — `UpdateTextures` 脏格增量 + `SetPixels32` [已回核]
61. `03-worlds:Assets/Scripts/WorldEngine/Manager.cs:27-77` — `PlanetView` 3 视图 + `PlanetOverlay` 40+ 枚举 [已回核]
62. `03-worlds:Assets/Scripts/WorldEngine/World.cs:2551-2646` — 9 步 `GenerateTerrain`
63. `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:140-156,247-274` — `map_seed`/`hash_combine` 与 `elevation_module` [已回核]
64. `32-worldbox-mcp:docs/game-api-notes.md:15-32` — `MapBox.tiles_map`/`WorldTile[,]`、`current_world_seed_id` [已回核]
65. `32-worldbox-mcp:docs/game-api-notes.md:121-145` — `TileTypeBase` 与 `TileLibrary` 高度/水深带
66. `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:156-202` — 圆盘逐格 `setTileType` [已回核]
67. `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:14-24,55-71` — `zone×64`、4×4=256²、16×16=1024²
68. `33-zhulu-rebuild:Scripts/Naming/ZhuluChineseNamePatches.cs:13-35` — `getName` Priority.First 与 `set_name` 捕获 [已回核]
69. `33-zhulu-rebuild:Scripts/Naming/ZhuluChineseNameService.cs:143-160,206-233` — 姓氏索引桶、独立随机源、豁免判定
70. `33-zhulu-rebuild:Configs/ChineseNames.json` — 1,917 行中文姓氏/城市/国号/氏族词池

### 11 / 12 / 13 / 16 / 19 / 20 / 27 / 36 / 37 / w01 / w02 / 08（覆盖层、分块、规划、程序化、导入、Tracery）

71. `11-porcupine-fork:Assets/Scripts/UI/Overlay/OverlayMap.cs:243-300,466-520` — `GenerateTexture` 5 s 烘焙、`overlayColorMapLookup` [已回核]
72. `11-porcupine-fork:Assets/StreamingAssets/Data/Prototypes/Overlay.json:9-16` — `LuaFunctionName`/`ColorMap` 原型
73. `11-porcupine-fork:Assets/StreamingAssets/LUA/Overlay.lua:1-73` — 氧气/房间/电力/温度取样函数
74. `12-mindustry:core/src/mindustry/world/Tile.java:240-299,609-705` — `setBlock` 与 `preChanged`/`changed` 双事件 [已回核]
75. `12-mindustry:core/src/mindustry/graphics/FloorRenderer.java:35-58` — `chunksize=30`、`ChunkMesh[][][] cache`、`dirty` [已回核]
76. `12-mindustry:core/src/mindustry/graphics/BlockRenderer.java:30,171-232` — 30×30 `SpriteCache` 分块
77. `13-widelands:src/editor/map_generator.cc:255-425` — 中点位移 + 16×16 初始化 + 直方图均衡 [已回核]
78. `13-widelands:src/editor/map_generator.h:43-69` — `UniqueRandomMapInfo` 与 map ID 编码
79. `16-veloren:world/src/sim/mod.rs:1474-1500,2793-2824` — `get_multi_rec`/`get_multi_drainage`、群系阈值链
80. `16-veloren:world/src/sim/erosion.rs:262-269` — 河流体积流量
81. `16-veloren:common/src/region.rs:51,74` — `REGION_SIZE` 512 方块与 `RegionMap` [已回核]
82. `19-citybound:cb_planning/src/lib.rs:489-568,632-643` — `actions_to` 差分、内容哈希 `PrototypeID` [已回核]
83. `19-citybound:cb_simulation/src/land_use/buildings/architecture/language.rs:13-78` — `Variable::Random(min,max,ident)` 用 `(lot.original_lot_id, ident)` [已回核]
84. `19-citybound:modding/architecture_rules.yaml:140-150` — `FamilyHouse` 规则引用 [已回核]
85. `20-powder-toy:src/graphics/Renderer.cpp:1051-1133` — `draw_air` 显示模式（压力/风速/热量/涡量） [已回核]
86. `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-75,182-293` — `Snapshot`/`SnapshotDelta` Hunk
87. `27-neighborly:src/neighborly/tracery.py:16-65` — `Tracery` 封装与独立 seed
88. `27-neighborly:src/neighborly/defs/defaults.py:412-452` — 姓名 Tracery 模板
89. `36-df-structures:df.block.xml:256-325` — `tiletype/designation/occupancy` 16×16 [已回核]
90. `36-df-structures:df.region_midmap.xml:126-167` — 跨块 biome 边缘归属与半随机插值
91. `36-df-structures:df.d_basics.xml:10998-11077` — 32 位 tile 位域
92. `37-procgen-links:reports/37-procgen-links/external/_extracted/38.md:23-53` — 球面 Delaunay（立体投影 + 南极补点 + 质心） [已回核]
93. `37-procgen-links:reports/37-procgen-links/external/_extracted/50.md:80-105` — 流功率侵蚀 `elevation -= 0.05*water^0.8*slope^2` 与 MSLP 公式 [已回核]
94. `37-procgen-links:reports/37-procgen-links/external/_extracted/91.md:41-60` — Azgaar 温度/群系矩阵与 `ΔP=max(0,0.005z−7.6)` [已回核]
95. `37-procgen-links:reports/37-procgen-links/external/_extracted/42.md:18-30` — cube-sphere `id = face*size² + x*size + y` [已回核]
96. `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:62-78` — 地转风 + 12 采样/年 + 雨影/洋流 + 气候带
97. `w01-gleba-itch:web_refs/w01-gleba-itch/thread-15.body.txt:5-22` — crustmap/platemap 导入教程（颜色/边界/黑白运动点）
98. `w01-gleba-itch:web_refs/w01-gleba-itch/thread-17.body.txt:28-32` — 三工作流（随机 / crust+plate / heightmap-only）
99. `w01-gleba-itch:web_refs/w01-gleba-itch/thread-13.body.txt:26-27` — 拓扑无关 tile 图
100. `08-dwarfcorp:DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283` — 128×128 Overworld 生成顺序 [已回核]
101. `08-dwarfcorp:DwarfCorp/World/Overworld/OverworldMap.cs:10-18,63-91` — 4 层 Perlin 参数与高度查表 [已回核]
102. `w02-stella-dei-itch:reports/w02-stella-dei-itch/REPORT.md`（`page-src-src_states_play.zig:607-720,911-1046`）— 6 工具、5 显示模式、点详情
103. `35-dfhack:reports/35-dfhack/REPORT.md`（`df.region.xml:863-880` 11 阶段世界生成状态机）— 拒绝采样/重试
104. `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` — 声明式系统顺序（与配置层无关，仅作旁证）

## 详实附录索引

| 文件 | 状态 | 要点 |
| `reports/25-fantasy-map-generator/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_politics_culture_names_SUMMARY.md` | 已读（REPORT 关键章节 + 摘要） | 25 全专题主证据 |
| `reports/26-worldengine/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_climate_hydrology_biomes_SUMMARY.md` | 已读（关键章节 + 摘要） | 26 管线/气候/存档/导出证据 |
| `reports/04-songs-of-foss/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_geology_climate_pipeline_SUMMARY.md` | 已读（关键章节 + 摘要） | 04 管线/水文/导入/地图模式证据 |
| `reports/05-stella-dei/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_climate_grid_simd_SUMMARY.md` | 已读（摘要与 REPORT §5.3） | icosphere/数据视图/量纲反例 |
| `reports/02-gaia-maker/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_climate_civ_engine_SUMMARY.md` | 已读（关键章节 + 摘要） | 叠加层/角块/工具/程序化 |
| `reports/w01-gleba-itch/SUMMARY.md`、`REPORT.md`、`DEEP_DIVE_01_pipeline.md` | 已读 | 三工作流/拓扑无关/气候重写/闭源局限 |
| `reports/01-ashfolk/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 笔刷编辑/重算/指纹/镜像 |
| `reports/03-worlds/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 叠加层/脏格/程序化语言 |
| `reports/37-procgen-links/SUMMARY.md`、`REPORT.md`、`external/_extracted/{38,42,50,91}.md` | 已读（关键段） | 球面 Delaunay/cube-sphere/公式 |
| `reports/32-worldbox-mcp/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | WorldBox 地形/笔刷/尺寸约束 |
| `reports/33-zhulu-rebuild/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 中文命名/词池/独立随机 |
| `reports/11-porcupine-fork/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | Lua 覆盖层烘焙 |
| `reports/12-mindustry/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 双事件/分块渲染 |
| `reports/19-citybound/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 声明式规划/程序化建筑 |
| `reports/16-veloren/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 侵蚀/河网/区域图 |
| `reports/08-dwarfcorp/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 宏观 Overworld 生成 |
| `reports/06-rim-rs/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 子流/Perlin 链/地图生成 |
| `reports/13-widelands/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 中点位移 + 直方图均衡 |
| `reports/20-powder-toy/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 显示模式/快照撤销 |
| `reports/36-df-structures/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | 16×16 地块/位域/中观映射 |
| `reports/27-neighborly/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | Tracery 姓名 |
| `reports/35-dfhack/SUMMARY.md`、`REPORT.md` | 已读（关键章节） | DF 世界生成阶段机 |
| `reports/w02-stella-dei-itch/SUMMARY.md`、`REPORT.md` | 已读（摘要） | 球面六邻域/6 工具/5 显示 |
| 其余项目（`reports/*/SUMMARY.md`，共 43 份全部通读；含 21-sandspiel、23-thrive、09-goblin-camp、10-project-porcupine、14-space-station-14、15-ss14-docs、29-phos、30-worldbox-llm、34-worldbox-multiplayer 等） | 已通读 SUMMARY | 反例/旁证（随机/存档/渲染/LLM 相关） |
| 配套索引（未直接引用内容，供回查） | 仅登记 | `reports/25-fantasy-map-generator/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/26-worldengine/{APPENDIX.md,ESSENCE.md,READING_LOG.md}`、`reports/04-songs-of-foss/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/05-stella-dei/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/02-gaia-maker/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/01-ashfolk/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/03-worlds/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/37-procgen-links/{APPENDIX.md,ESSENCE.md,READING_LOG.md}`、`reports/32-worldbox-mcp/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/33-zhulu-rebuild/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}`、`reports/19-citybound/{APPENDIX.md,ESSENCE.md,READING_LOG.md}`、`reports/12-mindustry/{APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` |

## 覆盖缺口与置信度

- **WorldBox 本体的生成与图层实现不可见**：`32-worldbox-mcp` 是第三方反射桥，`docs/game-api-notes.md` 自述非权威；能确认的只有 `WorldTile[,]`、`main_type/top_type`、`Height`、`TileLibrary` 高度/水深带、`zone×64`、`setTileType` 单入口、`paint_tile` 圆盘、5 种神力委托。噪声/板块/侵蚀/水文/气候/群系算法、图层渲染实现、撤销实现均**未知**；本专题对 WorldBox 的判断均为数据结构级，标 `[推断]`。置信度：中。
- **w01-gleba-itch 为闭源自述**：地转风、12 采样、雨影/洋流、topology-agnostic、三工作流均来自作者 devlog/教程与社区帖，无源码可核；公式、参数、复杂度不可验证。置信度：中。
- **04 的 DLL 内部（板块/初始地形/原始气候）与部分运行期玩法未读**：`libSOTE.dll` 无源码，相关结论来自输出字段与 `sote_params` 反推；报告自述部分缺陷（如 `plant-simulation.lua:155-157` 条件写错）为静态推断、未运行验证。置信度：中高。
- **05 的量纲/并行缺陷为静态分析**：温室 10⁹ 错、热传导弛豫 3.9×10⁵ tick、水循环自锁、锁重入死锁均为代码级 `[推导]/[推断]`，未运行复现；05 与 w02 是同一项目的两次抓取（0.2.0 与 master 有差异），本专题引用以 05 为主。置信度：中高。
- **25 的性能数字与“无 Worker”影响**：Vitest/Playwright 是否全部通过未运行；战斗/经济性能数字（≤331 ms、6 tick ≤64 ms）来自文档自述；100k 格 SVG 性能悬崖为 `[推断]`。本专题采用的 25 结论以其源码与官方文档为主，置信度高，性能项中。
- **26 的若干结论受限于未运行**：`erosion.py:377` 坏索引、`river_sources` 最坏复杂度、Icecap interp 口径混用等为静态 `[推断]`；PyPlatec C 源码不在仓库，板块模拟内部不可验证。置信度：高（管线/字段）/中（运行时后果）。
- **08/06/13 的生成器只覆盖地形/气候子集**：08 的宏观 Overworld 到体素的两阶段、06 的 RimWorld 式无河流/海岸、13 的无气候（仅静态地形属性）均在报告局限中明确；本专题只把它们当作“高度/分位/分带/资源/子流”的旁证，不外推到气候/生态。
- **撤销/局部重算的“有界半径”建议为综合推断**：01 是全图去抖重算，25 是快照回滚，19 是规划 diff；把 T1 定为“下游/影响半径 ≤256×256”属于 `[综合推断]`，需要在 1024² Rust 原型上实测校正。
- **“冲突/疆域”覆盖层的语义在项目群中没有直接同名实现**：03 有 `PolityTerritory`/`PolityProminence`/`PolityContacts`，04 有 `diplomacy`/`military`/`provinces` 地图模式，25 有 `states` isoline 填充；把“冲突”定义为“外交敌对/战争/军队存在/边境摩擦的派生连续场”是自研设计建议 `[综合推断]`，需与专题 08（文明/政治）和专题 19（渲染/UI）对齐。
- **未运行任何被调研项目**：所有性能、字体/内存、浏览器兼容、WorldBox 真机行为均来自源码/文档/反编译笔记，未做运行时验证；本专题已对 25+ 条关键源码锚点直接回读 `repos/` 确认，其余锚点来自已回查的 REPORT/APPENDIX。置信度：高（机制）/中（性能与产品行为）。
- **w04-widelands-site、w06-modloader-wiki、w05-ss14-docs-site 与本专题关系较弱**：仅在“Widelands 编辑器/地图生成器”“NML 资产/事件枢纽”“YAML 原型”处作旁证，未逐页引用；w04 的百科建筑/资源表未用于本专题。
