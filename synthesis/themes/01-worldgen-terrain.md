# 专题 01：世界生成：地形、板块构造、水文与气候

> 专题定位：从种子到可玩的连续地形/气候场——把「板块或噪声 → 侵蚀 → 填洼汇流 → 河湖 → 粗格气候 → 群系」做成可复现、可局部重算的生成期管线 | 核心相关项目：04-songs-of-foss、26-worldengine、25-fantasy-map-generator、02-gaia-maker、16-veloren、03-worlds、05-stella-dei、w01-gleba-itch、37-procgen-links、20-powder-toy、21-sandspiel、01-ashfolk、08-dwarfcorp、13-widelands、06-rim-rs、32-worldbox-mcp | 置信度：高（算法与参数有源码级证据；w01-gleba-itch 为闭源自述，证据中等；WorldBox 内部生成算法不可见，仅见数据结构）

## 一句话结论

以「阶段管线 + 每阶段冻结子种子 + 256² 粗格气候 + 降序单趟汇流 + 数据表群系」在生成期一次求解，运行期只读；编辑走 flow_dir 有界 rehydro，确定性按 L1 硬门禁、L2 目标分级。

## 执行摘要（≤600 字）

16 个相关项目的共识很清晰：世界生成是**生成期一次性求解的固定顺序管线**，不是运行期逐刻演化的模拟（04、25、26、02、16、01、08、13 均如此）；每阶段拥有独立子种子或按 hash(seed, 位置, 用途) 派生随机（26、03、06、01），阶段热图与耗时是必需的调试验证面（04、26、25）。地形上，程序化噪声适合做大陆/山脉宏观形状（03、16、06、08、13），板块/地幔模型只有 04、26、w01 有真实或半真实实现且分别依赖无源码 DLL、外部 C 库、闭源程序；「物理」宣称普遍超卖（26 无雨影、05 温室量纲错 10⁹、02 无风带/季节/洋流）。气候上性价比最高的是 **粗格求解 + 双线性上采样 + 高程递减**（04 的 256² 气候格降低约 15 倍计算量，TEMP_DELTA_PER_KM=4.3），配合纬度基温、盛行风带水汽扫描与雨影；全物理 EBM/水汽迭代只在「行星改造/气候变化」为核心玩法时值得（02、05、w01）。水文上，**按高程降序单趟多流向汇流（MFD）+ 优先队列填洼 + 动态湖泊/河网** 是 CPU 可承受的主流方案（04、25、16、26）。群系统一走数据表（04 有序谓词表、26 Holdridge 7×8 表、25 5×26 矩阵），必须显式规定唯一胜出与兜底并测可达性。

最大分歧与裁决：G06 科学模型 vs 程序化——裁决为**分层管线 + 轻物理气候 + 数据表，不做完整 Navier-Stokes/地幔求解**；C-01 每格预算——**16 B 稳态 TerrainBase（R0 v0.3.1 C-01 12 字段零填充：`resource` 在热层、`state` 位 0–1 火/位 2–3 冰/位 4–7 stage、`flags` 去火/冰位、`flow_dir` 高 3 向/低 5 级且 level=0 方向清零）+ 独立 2–3 B EcoDynamic（64×64 块懒分配）+ 派生不落盘**；C-02 确定性——**L1 同构建×同平台×同种子×同命令逐字节一致（首版硬门禁），生成期用冻结子种子 + 哈希噪声 + LUT + 量化、跨平台一致为 L2 目标，L3 全定点仅作可选**；C-03 水文/气候双语义——**统一到 flow_dir+有界 rehydro+wind.dir 驱动雨影扫描**，并修正 flow_dir 3 位方向无法编码“无下游=8”的位打包缺陷。自研首要动作：1024² 方形区块瓦片 + 256² 粗格气候 + 确定性噪声/LUT + 阶段子种子入档 + 固定种子金样与阶段热图。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 project_id:path:line | 一句话要点 |
|---|---|---|---|---|
| 04-songs-of-foss | 1,004,672 格 Goldberg 球面 FFI SoA；256×256 粗格气候；高程降序单趟 MFD；动态湖泊、河网拓扑；冰川/土壤；42 群系表 | 强 | `04-songs-of-foss:sote/libsote/world.lua:46`、`04-songs-of-foss:sote/libsote/world-generator.lua:171-227`、`04-songs-of-foss:sote/game/entities/world.lua:95`、`04-songs-of-foss:sote/game/climate/utils.lua:168-171`、`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-294` | 生成期一次求解；粗格气候+双线性+4.3℃/km；大河水永不蒸发；群系按加载序覆盖 |
| 26-worldengine | 9 阶段离线管线；100 个冻结子种子；温度公式；6 octave 降水×gamma；河流侵蚀+20000 雨滴；Holdridge；海冰 | 强 | `26-worldengine:worldengine/generation.py:218-233`、`26-worldengine:worldengine/simulations/temperature.py:90-95`、`26-worldengine:worldengine/simulations/erosion.py:21`、`26-worldengine:worldengine/simulations/biome.py:24-36` | 分位阈值稳定地图比例；每阶段独立 RNG；README 宣称雨影但代码未实现 |
| 25-fantasy-map-generator | 两级 Voronoi（grid→pack）；46 步 {id,run} 管线；模板高程；风带扫掠降水+雨影；按高降序汇流+下切；5×26 群系矩阵 | 强 | `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`、`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52`、`25-fantasy-map-generator:src/model/physical/river-generator.ts:17-19`、`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156` | 步表可单步重跑；风带扫描是廉价雨影；全局 Math.random=Alea(seed) 是坏味道 |
| 02-gaia-maker | 128×64 行星格；EBM 温度 6 子迭代；水汽 4 子迭代；群系迟滞相变；预热 150 周期 | 强 | `02-gaia-maker:src/planet/mod.rs:135-151`、`02-gaia-maker:src/planet/heat_transfer.rs:57-72`、`02-gaia-maker:src/planet/water.rs:68-80`、`02-gaia-maker:src/planet/biome.rs:194-200`、`02-gaia-maker:assets/planet.params.ron:413` | 查表量纲真实近似；无风带/季节/洋流；阶段顺序是隐式契约 |
| 16-veloren | 1024×1024 chunk 世界；100 步水蚀（SPL+坡面扩散+泥石流+土壤/基岩）；MFD 汇流与填洼；按体积流量生成河；阈值链群系；rayon | 强 | `16-veloren:world/src/sim/erosion.rs:744-750`、`16-veloren:world/src/sim/mod.rs:889-893`、`16-veloren:world/src/config.rs:58-74`、`16-veloren:world/src/sim/mod.rs:2793-2804` | 侵蚀最完整、最接近地学；生成期一次性、运行期不做网格环境物理 |
| 03-worlds | 400×200 球面经纬格；9 步管线；15 大陆椭圆+9 层 Perlin；正弦纬度温度+上风高差雨影；堆排水/侵蚀；群系软混合 | 强 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2551-2562`、`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968` | 便宜伪气候；局地哈希 RNG 与格位置/日期绑定；biome 是混合分布不是单选 |
| 05-stella-dei | 测地 icosphere（16 万点）；热容/6 邻热传导；Stefan-Boltzmann+简化温室；Tetens comptime LUT；RH 蒸发/降水；科氏+阻力风 | 中高（代码注释级；多处量纲/并行缺陷） | `05-stella-dei:src/simulation/planet.zig:702-714`、`05-stella-dei:src/simulation/planet.zig:819-822`、`05-stella-dei:src/simulation/planet.zig:1354-1368`、`05-stella-dei:src/utils.zig:28,105` | 网格与数据视图值得抄；气候公式需重做，温室项量纲错 10⁹，并行写共享数组 |
| w01-gleba-itch | 地转风近似+12 采样/年；ITCZ/STHZ/极锋→高低压→风；洋流；雨影；气候带由风/洋流格局分类；三条导入工作流 | 中（闭源） | `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:72-78`、`w01-gleba-itch:reports/w01-gleba-itch/DEEP_DIVE_01_pipeline.md:20-86` | 轻量季节气候链的最佳“产品级”示例；公式与参数不可核 |
| 37-procgen-links | davidar 流功率侵蚀、MSLP/温度/科氏风公式；Azgaar 群系矩阵与地形降水；球面 Delaunay；cube-sphere | 中（外部文章转写） | `37-procgen-links:reports/37-procgen-links/REPORT.md:103-110` | 公式可直接抄；提醒“加物理/加多边形不等于更好” |
| 20-powder-toy | 像素格 612×384 + 粗格场 153×96（CELL=4）气压/风速/环境热；3×3 高斯核；固定顺序 | 强（旁证） | `20-powder-toy:src/SimulationConfig.h:10-14`、`20-powder-toy:src/simulation/Air.cpp:260-270` | 双网格（细格+1/16 粗格场）是粗格气候分层的最直接工程类比 |
| 21-sandspiel | 300×300 CPU CA（4 B Cell）+ GPU 流体；写戳+奇偶扫描；固定字节接口 | 强（旁证） | `21-sandspiel:crate/src/lib.rs:180-195` | 运行时场接口以固定字节缓冲收敛；不代表世界生成 |
| 01-ashfolk | 640×640 方形格；6 种岛屿布局；多尺度液滴侵蚀；priority fill；汇流阈值；0.7s 静默后全量重算水文；生成指纹 | 强 | `01-ashfolk:src/generation/world-generator.ts:173-182`、`01-ashfolk:src/generation/erosion.ts:7-14`、`01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116` | 方形 2D 世界生成+编辑重算的完整参考；重算成本 O(N) 需去抖 |
| 08-dwarfcorp | 128×128 Overworld + 16³ 体素；4 层 Perlin + 3 条 Voronoi 断层；1000 场雨侵蚀；行扫描降雨；JSON 群系查表 | 强 | `08-dwarfcorp:DwarfCorp/World/Overworld/OverworldGenerator.cs:158-166` | 两阶段生成（宏观气候+局部体素），适合“地图层→玩法层”分层 |
| 13-widelands | MapGenerator：中点位移+1024 桶直方图均衡+地形带映射+资源/造物；独立 RNG 以 mapNumber 播种 | 强 | `13-widelands:src/editor/map_generator.cc:255-266` | 直方图均衡让 waterRatio/landRatio 成为可靠旋钮；无气候，仅地形与布局 |
| 06-rim-rs | native_mapgen：Perlin 链（freq/Displace/Stretch/Rotate）+hilliness 系数；矿脉/屋顶散布；每步独立子流 | 强 | `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:247-258` | 种子子流与步骤隔离是复刻原游戏逐位对齐的关键；缺河流/海岸 |
| 32-worldbox-mcp | 反编译笔记：WorldTile{main_type, top_type, Height, x, y, _units[]}、TileLibrary 高度带/水深带；zone×64 粗块推断 | 中（静态笔记） | `32-worldbox-mcp:docs/game-api-notes.md:15-30` | 生成算法不可见；可见的是「地面/顶层双层 + 高度独立字段 + 资产携带规则」 |
| 27-neighborly | 无地形/气候/水文/群系/元胞代码；只有聚落社会装配 | 反例 | `27-neighborly:reports/27-neighborly/REPORT.md:220` | 说明“宏观社会模拟可以完全没有世界生成”，但需要外部世界数据 |

## 共识与最佳实践

1. **生成期分阶段固定管线，每阶段独立子种子（T115 世界生成管线）** — 机制：把生成写成有序步骤表，每步只读前序产物并写自己的图层，随机数由冻结子种子或 hash(seed, stage, x, y) 派生。代表：`26-worldengine:worldengine/generation.py:218-233`（sub_seeds = rng.randint(0, int32.max, size=100)，注释“0.19.0 之后不要换这里”）、`04-songs-of-foss:sote/libsote/world-generator.lua:171-227`（gen_phase_02 固定次序）、`25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`（46 步 {id, run}）、`03-worlds:Assets/Scripts/WorldEngine/World.cs:2551-2646`（9 步 TerrainGenerationSteps）。为什么：旧世界可复现、可单步重跑、可单步热图/计时；新增阶段只占新子种子槽位。代价：阶段顺序与子种子映射成为公开契约，插队会改后序所有阶段输入；25 的 ErasePipeline 还需同步维护第二套 36 步清单。适用条件：所有有存档/分享需求的生成器；对一次性原型也建议保留步骤表，便于调参。

2. **生成期一次性求解，运行期只读 + 少量慢弛豫（T01 生成期/运行期区分）** — 机制：气候、水文、侵蚀、土壤在开档时算完并缓存为每格字段；运行期只做 O(1) 采样，仅允许少量慢变量按逻辑刻/月演化。代表：`04-songs-of-foss:reports/04-songs-of-foss/REPORT.md:385-399`（运行期气候/水文/侵蚀不重算，仅定居省份植被 v += (ideal-v)*0.005，见 `04-songs-of-foss:sote/game/entities/world.lua:412-415`，e 折约 16.7 年）、26-worldengine 纯离线、25 无实时主循环、`02-gaia-maker:src/planet/new.rs:100-114`（预热 150 周期后交给玩家）。为什么：把成本与运行帧预算解耦，运行时每格查询 O(1)；也比“每 tick 解 PDE”稳定得多。代价：自然状态下不会有新的气候/侵蚀演化，玩家改变大尺度地形（火山、冰期、CO₂）必须显式调用“重算气候/水文”作业；存档必须保存生成结果或（种子+参数+版本+差分+指纹）。适用条件：WorldBox-like 上帝沙盒默认；若核心卖点是行星改造（02、05），才把连续场放进运行期并配固定步长与双缓冲。

3. **粗格气候求解 + 双线性上采样 + 高程递减（T114 气候模型）** — 机制：温度/降水/湿度/风速在独立粗格（04 为 256×256 等距圆柱；相对 1,004,672 tile 为 1/15）上求解，再按 tile 经纬度双线性插值，并叠加高程气温递减。代表：`04-songs-of-foss:sote/game/entities/world.lua:95`（climate_grid_size=256）、`04-songs-of-foss:sote/game/climate/utils.lua:124-152`（四格权重）、`04-songs-of-foss:sote/game/climate/utils.lua:168-171`（TEMP_DELTA_PER_KM=4.3）、`20-powder-toy:src/SimulationConfig.h:10-14`（CELL=4、CELLS=153×96 对 RES=612×384 即 1/16 粗格做空气/热场）。为什么：计算量降低约 15 倍且场天然平滑，山地垂直带由每格高程补充。代价：粗格看不见小尺度山脊的雨影与山谷冷湖；在 512 以下小图收益有限；上采样边界要处理经度环绕（04 的 get_x 环绕、get_y 截断）与极点。适用条件：≥512² 的 2D 地图；球面/3D 也可用（04 即球面）。建议粗格取世界边长的 1/4（1024²→256²；2048²→512² 或 256²）。

4. **优先队列填洼 + 高程降序单趟多流向汇流（T66/T71 的水文前置）** — 机制：先用 priority-flood 消除洼地（记录 spill/湖面），再按高程严格降序一次性把每格水量按高差权重分给未处理低邻（MFD），避免逐格寻路；等高/平台用确定性微扰动或索引 tie-break 打破。代表：`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-367`（process_tile_waterflow 按 tiles_by_elevation 降序；world:for_each_tile_by_elevation）、`04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27`（等高 + rng*0.001 迭代消平）、`25-fantasy-map-generator:src/model/physical/river-generator.ts:168-183`（按高度从高到低 drainWater 一次汇流）、`26-worldengine:worldengine/simulations/erosion.py:125-173`（沿流向累加降雨）、`16-veloren:world/src/sim/mod.rs:1474-1500`（get_multi_rec/get_multi_drainage）。为什么：一次排序解决“流向 + 累积顺序”，复杂度 O(N log N)+O(N·k)，CPU 友好；相比每格 A*/递归雨滴（26 的 hydrology.py 20000 滴递归、erosion.py 最坏 O((WH)²)）更适合大图。代价：必须保证严格高程序、处理平局/平台；池塘与湖的迭代（04 动态湖泊多轮前沿推进）仍可能成为热区；MFD 产生的流量是“经验权重”，不是物理管流。适用条件：所有需要河网/湖泊的生成器；若只需装饰性河流可用脊线噪声+样条，跳过填洼与汇流。

5. **河网阈值与流量等级数据化，并保留“大河不蒸发”式保鲜规则（T71 流场/河网）** — 机制：用流量阈值区分溪/河/干流/可通航，把阈值写入配置；在水量平衡里仅对小水量做蒸发，保留大流量河道。代表：`04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-294`（if tmp_float_1[ti] < 6000 then ... -- Don't evaporate big rivers -- we don't want to kill our Niles!）、`04-songs-of-foss:sote/libsote/hydrology/gen-rivers.lua:41-44`（从湖海周边 >6000 的河口开始反推流域）、`25-fantasy-map-generator:src/model/physical/river-generator.ts:17-19`（MIN_FLUX_TO_FORM_RIVER=30、MIN_NAVIGABLE_FLUX=100）、`26-worldengine:worldengine/simulations/erosion.py:21`（RIVER_TH=0.02）、01-ashfolk 汇水面积阈值（湖 3000 m²、河 200,000 m²）。为什么：阈值让河网密度、通航性成为可调旋钮；保留大河避免“蒸发把尼罗河蒸干”。代价：阈值强依赖降水尺度与格面积，跨地图/跨分辨率会漂移，建议用分位或归一化流量标定；04 的阈值（2000/6000/15000…）与 26 的小数阈值不在同一量纲。适用条件：河流影响玩法（淡水、通航、国界、渔场）时；纯视觉可只按坡度与噪声画河。

6. **轻物理气候公式 + 查表，而非全物理求解（T114/T80）** — 机制：纬度基温表 + 高程递减 + 海陆/距海/大陆度修正 + 风向水汽扫描/雨影 + 分段查表；不做完整流体力学。代表：`04-songs-of-foss:sote/game/climate/climate-simulation.lua:4-12`（一组经验常量）、:82-115（按 |lat| 分段基温）、:117-128（基础降水 70 + ITCZ×200）、:244-275（湿度与风速公式）；`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`（按 sigmoid(6*lat/90)^6 融合左右扫描方向）；`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:44-52,80-90`（水汽 +5、陆地损耗、地形雨 diff*(h/70)^2、MAX_PASSABLE_ELEVATION=85 翻山倾倒）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:3642-3725`（用上游 5 个偏移格高差近似雨影）；`02-gaia-maker:src/planet/heat_transfer.rs:57-72`（辐射平衡+4 邻扩散，2 次查表）；`05-stella-dei:src/simulation/planet.zig:1249-1282`（Tetens 饱和蒸气压 comptime LUT）；`w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:72-78`（地转风+12 采样/年+洋流+雨影）。为什么：公式可读、可调参、可数据化、可单测；26 用 T=(lat*12+n)/13/d² 再加山线递减即可出合理纬向带，37 的 davidar 公式也能直接抄。代价：物理保真度有限，参数常来自“调出来”（04 注释“don't ask me why”、05 107 处 TODO）；错误容易隐藏（05 温室项少乘 10⁹ 导致温室近乎 0，02 无极地高斯/风带）。适用条件：默认所有 2D 上帝沙盒；若需硬核气候或“气候变化”主题再加 EBM/水汽迭代。

7. **群系判定数据化：二维矩阵或有序谓词表 + 显式唯一胜出 + 兜底 + 可达性测试（T113 群系）** — 机制：以温度×湿度矩阵（25 的 5×26、Holdridge 生命周期表用 7 温带×8 湿度级、26 的 41 个注册群系稳定索引）或有序谓词表（04 的 42 个群系按 biomes_load_order 逐条范围检查）决定群系；保证每格恰有一个结果并允许“混合分布”变体（03 的 presence 归一）。代表：`26-worldengine:worldengine/simulations/biome.py:24-36`、`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156`（moistureBand = min((moisture/5)|0,4)、temperatureBand = clamp(20-temp,0,25)）、`04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-436` 与 `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`、`02-gaia-maker:src/planet/biome.rs:194-200`（优先级阈值迟滞相变）、`03-worlds:Assets/Scripts/WorldEngine/World.cs:4529-4575`（presence 归一化）。为什么：加群系不改算法，便于 Mod 和调参。代价：有序规则容易互相遮蔽（04 的 bog/marsh/swamp 因 has_marsh 恒 false 永不可达；主报告误写“first match”，代码无 break 实为“后匹配覆盖前者”）；矩阵需要外置阈值表与单调性校验。适用条件：所有含群系/生境的游戏；矩阵适合纯气候驱动，谓词表适合叠加土壤/坡度/植被/冰盖等多因子。

8. **确定性随机：阶段子流 + 无状态 hash(seed, key)，禁止全局替换 RNG、RNG 状态入档（T43/T44 种子与 PRNG）** — 机制：世界种子只派生各阶段/各用途的独立子流；局部随机直接用位置/日期/用途哈希，保证遍历顺序无关、可增量重算；PRNG 状态与种子随存档或由种子重建。代表：`26-worldengine:worldengine/generation.py:218-233`（冻结 100 子种子）、`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968`（GetLocalRandomInt(date, queryOffset, maxValue) 局部哈希）、`06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:247-258` 与 :18-24（步骤子流种子常量与 push_state_seeded）、01-ashfolk 的 hashToUnit（生成/演替共用）。反例：`25-fantasy-map-generator:src/model/graph/grid-generator.ts:32`（首行 Math.random = Alea(seed)，任一新增随机调用都会改后续全部结果；需多处手动复位）、`04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:31-59`（运行期/生成期混用 love.math.random，同 seed 不可复现）、`02-gaia-maker:src/planet/sim.rs:12-13,97`（Sim.rng: SmallRng 不存档）、05-stella-dei 分块并行写-写竞争。为什么：顺序无关、可复现、可单阶段重跑、便于并行。代价：需要设计用途键与域分离，哈希函数要稳定（不能用语言默认字符串哈希，参见 34 string.GetHashCode() 教训）；跨语言/跨版本要固定实现。适用条件：所有；若只做单机原型可放宽但返工成本高。

9. **编辑路径：唯一写入口 + EditLog + 有界局部 rehydro + 去抖/可回滚** — 机制：玩家改地形只走 WorldMap::edit，登记变更事件；按脏区外扩 bbox 重跑填洼/汇流/河湖（04 式 flow_dir 保留）；静默去抖合并连续笔刷；高风险重建先快照再恢复或事务回滚。代表：`草案:03-世界生成与地形.md:537-552`（rehydro bbox 24 格、单次 ≤2 ms、分帧推进）、`01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116`（静默 0.7s 后全图重算；768² 上静态推断有数十至百毫秒卡顿）、`25-fantasy-map-generator:src/controllers/physical/heightmap-editor.ts:452-454`（Keep/Erase/Risk + MapRestoration.snapshot/restore + transaction() 回滚）、32-worldbox-mcp 记录 WorldTile.setTileType 内部做脏标记/邻接重算/统计更新（`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:19` 注释）。为什么：编辑响应必须可预期且不会破坏“河网拓扑/湖泊容量”不变量。代价：局部重算边界条件必须保留“已知出口/海”作为汇，否则堵河成湖会算错；全图重算在 768²+ 上不可接受；去抖期间需阻止半结算存档（01 的 snapshot() 在 pending 时抛错）。适用条件：所有有地形编辑/神力的大地图。

10. **大地图数据结构：SoA 定长数组/typed array + 分区/分块，禁止每格对象（T54/T56）** — 机制：每格字段分配在连续列式数组；区块（Chunk）是加载、并行与脏追踪单位；粗格气候与细格地形分层。代表：`04-songs-of-foss:sote/libsote/world.lua:38-111`（约 45 个 ffi.new("[?]") 数组、231 B/tile 含临时数组 ≈221 MB）、`02-gaia-maker:src/planet/sim.rs:11-76`（Sim SoA 双缓冲）、`05-stella-dei:src/simulation/planet.zig:258-276`（alignedAlloc SoA + Arena + 双缓冲）、`16-veloren:world/src/sim/mod.rs:83-93`（1024×1024 chunk 世界）、26-worldengine:worldengine/model/world.py（每层一个 numpy 数组）。为什么：缓存局部性、零 GC、可批量上传/并行、易于分块存档。代价：下标易错（0/1 基混用，04 的 tile_id 1 基与 SoA 0 基需桥接）；字段增删需要迁移；可读性差。适用条件：>10 万格一律 SoA；原型期也不要每格建对象（25 的 typed array + 紧凑结构可参考）。

11. **可观测与测试：固定种子 + 阶段热图/耗时 + 金值/快照/RNG 序列锁（T141/T146）** — 机制：每个生成阶段可输出一张热图/统计、打印耗时；测试用固定种子断言最终格哈希/像素快照、噪声金值、单步迭代金值与 RNG 消耗序列；另设 --headless 无头生成。代表：04-songs-of-foss 的 debug_channels/dump_maps_from/PROFILER/run_with_profiling（见 `reports/04-songs-of-foss/ESSENCE.md:149-155`）、26-worldengine 的 simplex 金值、draw_test.py 逐像素回归、`26-worldengine:tests/simulation_test.py:22-50` RNG 序列后状态断言（见 `reports/26-worldengine/SUMMARY.md:32`）、`25-fantasy-map-generator:src/model/pipeline.ts:39-41` 每步 performance.measure、`13-widelands:src/editor/map_generator.h:43-69` 的 map ID 分享。为什么：世界生成的正确性多为“看起来对 + 分布稳定”，只断言“不崩”不够；金值让无意改动可检测。代价：需维护基线；跨平台浮点要容差或按 L2（哈希噪声+LUT+量化）保证。适用条件：从原型第一天；至少保留 seed → 最终哈希 与两级热图。

12. **地形生成的两条路线都可，但要把“宏观形状”和“局部细节”拆开** — 机制：宏观大陆/山脉可用低频噪声+域扭曲/椭圆（03、16、06、08、13）或板块模拟（04、26），局部细节用高频噪声、侵蚀、河切；25 用模板 DSL 保证可复现与艺术可控。代表：`03-worlds:Assets/Scripts/WorldEngine/World.cs:2723-2831`（15 大陆椭圆+9 层 Perlin 混合）、`16-veloren:world/src/sim/mod.rs:1018-1089`（HybridMulti/RidgedMulti/Worley）、`13-widelands:src/editor/map_generator.cc:255-425`（中点位移+直方图均衡）、25 的 heightmap-templates.ts（Hill/Range/Trough/Strait/Mask/Invert）。为什么：拆开后可以独立替换/调参；直方图均衡（13）或分位阈值（26）可把“陆地/山地比例”变成稳定旋钮。代价：噪声参数难调、易出“blob 大陆”（w01 自述地壳扭曲重做就是为了减少 blob）；板块模拟代码/参数复杂度高且常缺源码（04 DLL、26 PyPlatec）。适用条件：任何 2D 世界；若没有地学模拟需求，不建议一开始上板块。

## 分歧、冲突与裁决建议

> 说明：以下同时回应 synthesis/CONFLICT_PRESCAN.md 的 G06（本专题主议题）及相邻的 G02、G05、G12、G16，并裁决 synthesis/blueprint/00-baseline-review.md 的 C-01/C-02/C-03。

### 冲突 1（C-01）：每格字节预算被四份文档叠加击穿——「每格字段注册表」裁决

- **正方（固定 16 B Chunk 简单 SoA）最强论据**：草稿 02 的 Chunk 已含 9 个数组（含 flags）共 13 B，03 再加 flow_dir/resource/rsv 3 B 正好 16 B（1024²=16 MiB、2048²=64 MiB）；单数组顺序访问、world_hash 直接哈希字节、存档直接写块，工程最简（`草案:03-世界生成与地形.md:57-70`、`草案:02-技术栈与架构.md:120-134`）。04 与 08 也倾向“字段直接放每格数组”。
- **反方（动态生态字段必须另层）最强论据**：04 需要 state（火/冰各 2 位）、recover（季度恢复计数）、grazed（0–255）、shadow（已并入 moist 的雨影差值），每格再 +4 B；08 还需要 dist（1 B）+ settlement_owner（4 B）→ 叠加后 25 B/格（`synthesis/blueprint/00-baseline-review.md:28,214`）。且这些字段大多是**稀疏或派生**：火只在活跃格存在（04 用 Burns 稀疏事件；01 用 CellSet 活跃集）、recover 只对扰动格有意义、dist 可由 owner+聚落表重算、shadow 是气候派生。
- **裁决建议（专题侧；已按 `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1 `C-01/H-01…H-12` 冻结）**：采用**分层注册表**，不把 25 B 塞进一个 Chunk：
  1. Chunk 只保留 **TerrainBase 16 B/格**（R0 v0.3.1 `C-01` 12 字段零填充）：`biome@0, resource@1, elev@2-3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12-15`（`size_of::<TerrainBase>() == 16`、`align_of == 4`，无隐式 padding、无 1 B 对齐填充行）。`resource u8`：高 4 位矿种/资源类型（0=无，1=Ore…10=WildCrop，11–15 预留）、低 4 位丰度 0–15（精确储量/矿脉边界走 03 生成数据表或区块侧表 `resources`，不另加热层字段）；`state u8` 为**火/冰唯一权威**（位 0–1 火 0/1/2、位 2–3 冰 0/1/2、**位 4–7 = 演替阶段 `stage`**：0 稳定、1–7 退化链深度、8–15 恢复阶段）；`flags` 移除火/冰位 = `FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`（bit4/bit7 未分配前恒 0，不作无下游标记）；`rsv` 删除/并入 → `state`；`flow_dir` 高 3 位方向（0–7，仅 `flow_level>0` 有效）+ 低 5 位河流等级（0=无下游，此时方向位必须为 0；禁止 `8<<5` 溢出写法）。
  2. **EcoDynamic 2–3 B/格**（基础 `grazed u8 + recover u8`，可选第 3 字节 `aux` 默认不分配），独立块级数组，按 64×64 块懒分配（`C-01/W-01`）；`state` 不再入动态层，火/冰只写 `TerrainBase.state`。
  3. **派生/稀疏不入 Chunk**：`shadow` 归气候辅助层（i8 1 B/格，仅在编辑差值时用，可不入档重算；`C-01/D-01`）；`river_flow` 稀疏表删除，河流等级由 `flow_dir` 低 5 位派生（`C-01/D-02`）；`Field.dist` / `settlement_owner` 由 owner 与聚落表派生或按块缓存、不落 TerrainBase（`C-01/W-03` `TerritoryChunk` 可选暖层）。
  4. **治理**：00 总纲维护唯一“每格字段注册表”（字段/类型/位宽/所属层/归属文档/引入版本/读写入口/是否入 world_hash），03 是 Chunk 唯一定义方，04/08 只引用；CI 加 `const _: () = assert!(size_of::<TerrainBase>() == 16);`、`align_of == 4` 与 flags/state 位占用静态断言；任何新增每格字段先改注册表与断言，热层已满不得再扩，只能进 EcoDynamic 或其他按块懒分配层并写笔记。
- **适用边界**：512² 可宽容到 20 B/格；1024² 基线仍建议 16 B；2048² 必须严格 16 B+懒分配动态层，否则内存/带宽失控（2048²×25 B=100 MiB 仅是稳态，加临时数组翻倍）。

### 冲突 2（C-02）：确定性承诺与浮点自相矛盾——「分级确定性 + 唯一浮点白名单」裁决

- **正方 A（限定“同构建同平台同线程数”逐字节一致）最强论据**：基线审查建议 A（`synthesis/blueprint/00-baseline-review.md:215`）；现实项目 04/05/25 的气候公式大量使用 math.pow/sigmoid、exp/sin（`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`、`05-stella-dei:src/simulation/planet.zig:821`），跨平台 libm 与 f32 化简会给出末位差异；全链路定点化的改造成本远高于单机上帝沙盒的收益。并且 05 的非确定性主因是并行写共享 newTemperature[新] 等，不是浮点本身（`05-stella-dei:src/simulation/planet.zig:1354-1368`）。
- **反方 B（生成期应逐字节一致）最强论据**：世界生成只跑一次，输出本就是整数/量化字段（elev i16, temp i8, moist u8, biome u8），完全可用「哈希值噪声（只用 +−×÷/floor）+ 查表 sin/exp/pow + 最后量化」做到跨平台逐位一致（`草案:03-世界生成与地形.md:110-124` 已给 lattice/noise 实现）；玩家分享种子、社群复现地图、跨端回放都要求这个（26 的 sub_seeds 冻结、01 的 generationFingerprint、13 的 map ID）。
- **裁决建议（专题侧；标签已按 `CONFLICT_ADJUDICATION.md` D-02 与专题 12 D12-03 统一为 L1/L2/L3）**：**分级承诺**，而不是二选一：
  - **L1（首版硬门禁：同构建×同平台×同种子×同命令 → 逐字节一致）**：生成期与运行期都以此为门禁。生成期用「每阶段冻结子种子 + 哈希值噪声（只用整数运算与 + − × ÷ floor sqrt）+ 固定 sin/cos/exp/pow LUT（例如 1024 项 Q16，范围写死）+ 写回 Chunk 前按字段量化（elev 分米、temp 摄氏整度、moist 0–255）」实现，阶段子种子与参数哈希入 WorldGenSpec，中间用 f64；这样“同 seed + 同 WorldGenSpec + 同生成版本 → 同世界”。运行期限定同构建、同平台（线程数无关由固定归约顺序保证）；f32 只允许出现在**非裁决**的插值/表现字段与**唯一浮点白名单**列出的公式（火蔓延、转向等）里；world_hash 对浮点字段先规范化/量化（例如 round(x*1024)）再哈希，避免末位噪声污染失步检测。所有逻辑刻固定步长、所有随机走 RngStream/位置哈希且入档（见共识 8）。
  - **L2（跨平台/跨构建一致，目标而非首版门禁）**：生成期的哈希噪声 + 固定 LUT + 量化即为 L2 方向（跨平台逐位一致为设计目标）；运行期若需跨平台，用自研 sqrt/acos/sin/cos 查表或固定版本 libm + 双实例夹具逐步逼近。
  - **L3（全定点）**：仅联机锁步或哈希对比失败时对概率、坐标热点启用，不作默认；列为 M13 可选项，不阻塞主线。
- **适用边界**：单机存档/回放（同平台）L1 足够；种子分享、社区地图 ID、跨平台验证需 L2（生成期按 L2 方向设计但不承诺全平台逐字节）；若多人采用权威主机状态同步（34 路线），客户端不重算世界，则生成只需权威端 L1 可复现。

### 冲突 3（C-03）：03 与 04 两套水文/气候语义——统一到 flow_dir + rehydro + wind.dir，并修正位打包

- **正方 A（03 的 flow_dir + 局部 rehydro + climate.ron wind.dir）最强论据**：保留稳态 flow_dir（下游方向 + 流量等级）使编辑后可做**有界局部重算**（`草案:03-世界生成与地形.md:537-552`），堵河能按上游 flux 推出新湖面积；降水雨影用固定/配置风向逐行扫描，局部改海拔只重算受影响行（04 草稿 `04-气候与生态.md:73,107-110`）；实现成本和内存都最低。
- **反方 B（04 的“切河不按旧排水路径恢复、下游每 400 tick 水位 −1”+ 流量 0–4 级 + 种子四选一风向）最强论据**：承认“玩家在河道上乱挖”不是自然演化，强行用旧流域恢复会显得不真实；用定时衰减让水慢慢退，逻辑简单。但它把“河流水位/流量等级”做成另一把尺（0 无河,1 溪,2 支流,3 主干,4 大河 vs 03 的 ilog2(flux) 0–31），且四向 Wind.dir 与 03 的固定西风扫描互相矛盾，运行时两套语义必然冲突。
- **裁决建议（专题侧）**：**统一为 03 语义**：flow_dir 唯一真源，流量等级 level = min(31, ilog2(flux))；显示/玩法枚举（无/溪/支流/主干/大河）由阈值表从 flow_dir 低 5 位派生，并写入 00 常量表；删除“400 tick 水位 −1”的运行时规则；编辑时触发有界 rehydro（bbox 24 可配 12–64、单次预算 ≤2 ms、超预算分帧）。风向由 climate.ron 的 wind.dir 驱动（默认西风，允许种子四选一但必须**始终驱动同一套雨影扫描**），不再存在两套雨影。另有一处必须修正的位打包缺陷：草稿 03 写“高 3 位方向码 0..=7、8=无下游”（`草案:03-世界生成与地形.md:98,271,284`），但 8 << 5 = 256 溢出 u8（实际变 0=东向）；建议改为 **低 5 位流量等级为 0 即表示无下游（方向位清零）**（`flags` bit7 为 `SPARE7` 预留，不用于此；R0 v0.3.1 `C-01/H-10`/`C-01/H-10A`），并同步改 §2.3/§4.4 伪代码与“河流连通入海”测试。
- **适用边界**：所有含地形编辑的 2D 游戏；若河网只作视觉且不可编辑，可简化成 04 的只读河网；若做地球级气候，则 wind.dir 只是“盛行风配置”，可叠加风带/季节。

### 冲突 4（G06）：世界生成哲学——科学模型 vs 程序化噪声/Voronoi/步表

- **正方（科学模型）最强论据**：04 的 256² 气候（Hadley/ITCZ/地中海/雨影/大陆度）能产出可解释的干湿带、雨影与可承载文明；02 的 EBM+碳循环让“行星改造”有真实反馈（雪球/温室逃逸）；26 的 Holdridge+侵蚀+雨滴能给出“教科书式”的气候-群系；05 把辐射/热传导/相变写成体系；w01 的地转风+12 采样/年+洋流是产品级轻量链。硬核模拟/世界观工具/教育受众需要这套。
- **反方（程序化/可玩性）最强论据**：25 的 46 步步表 + Voronoi + 模板高程完全不追物理，换来可控地图与语义命名；03 的“15 椭圆+9 层 Perlin+正弦温度+上风高差雨影”几十行就出类地行星；01 用 6 种岛屿布局 + simplex + 液滴侵蚀做 640² 岛屿；13 用中点位移+直方图均衡让水位/陆地比例成为可靠旋钮；37 明确警告“加物理/加多边形不等于更好”（Voronoi CPU 慢、加流体没显著改善观感）。
- **裁决建议（专题侧）**：**混合路线**：分阶段管线 + 轻物理气候（纬度基温+高程递减+风向水汽/雨影+距海/大陆度） + 数据表群系 + 可选侵蚀。理由：(a) 物理模型的“宣称”普遍高于实现——26 的 README 宣称 rain shadow 但 precipitation.py 全文不读 elevation/风向（已核验，`26-worldengine:worldengine/simulations/precipitation.py:31-109`）；05 的温室项量纲错 10⁹、热传导近无效、并行写共享数组（`05-stella-dei:src/simulation/planet.zig:819-822`、DEEP_DIVE 摘要 3-9）；02 自述“量纲真实、查表近似”，无风带/洋流/季节（`reports/02-gaia-maker/SUMMARY.md:53`）；04 的板块/原始气候在无源码 DLL 里（`04-songs-of-foss:sote/libsote/libsote.lua:16-67` 只有 50 个参数可见）。(b) 轻物理已能覆盖 80% 的叙事收益：雨影、山脉垂直带、内陆干燥、季风/风带只差一个方向扫描。(c) 完整 EBM/水汽仅当“气候变化/行星改造”是核心玩法时上线，且必须做量纲/守恒测试（参考 02 的查表或 05 的 mesh 骨架，但不抄其 bug）。
- **适用边界**：WorldBox-like 沙盒默认选混合；若产品是 Gleba/SotE 式“硬核世界观工具”或带“气候工程”卖点，则把 EBM+水汽+碳循环列为第二阶段，仍建议先用轻气候做基线。

### 冲突 5（G02 + G12）：生成期一次求解 vs 运行期持续演化；种子+差分 vs 全量快照

- **正方（一次求解 + 种子+差分）**：04/25/26 生成后气候/水文/侵蚀不再变；存档只存种子+参数+差异（01 的 generationFingerprint + 稀疏差分，`reports/01-ashfolk/SUMMARY.md:9-10`）；体积小、世界可分享。
- **反方（运行期演化 + 全量权威状态）**：02/05 的连续场是玩法核心（改造行星）；“世界继续演化”需要运行期重算（01 的 WaterRecomputation）；全量快照（33/20）更直接支持 Mod/复杂状态。
- **裁决建议（专题侧）**：默认**生成期一次求解 + 运行期只读 + 局部编辑重算**；运行期只允许慢弛豫（植被 0.005/月、群系迟滞 80–200 周期）与“显式重算作业”（大尺度神力改气候/改海平面时，仅在粗格上跑一次并重新上采样，不逐刻跑 PDE）。存档：WorldGenSpec{seed, gen_version, params_hash, stage_subseeds, quantile_thresholds, wind_dir} 必存；地形层可“种子+差分”压缩，但**必须带生成指纹守卫与知情 UI**（01 改一次河道算法就坏旧档）；动态层/文明层走全量分区快照；RNG 状态入档（04/02/21 的反面）。若选择运行期连续演化（02/05 路线），必须固定步长 + 双缓冲 + 禁止未同步写邻居（05 的 newTemperature[邻居] 教训），并把粗格场的重算做成预算作业。
- **适用边界**：单机沙盒/地图分享 → 种子+差分+指纹；带 Mod/多人/复杂状态 → 全量分区快照 + 迁移链，地形层可另用种子+差分压缩。

### 冲突 6（G05 + G16）：CPU 确定性 vs GPU 并行，以及“后台”边界

- **正方（CPU 单线程/阶段并行）**：全部世界生成项目都在 CPU：04 LuaJIT+FFI SoA、26 numpy、25 浏览器主线程、16 Rust+rayon、02 Rust+rayon 双缓冲、05 Zig 线程池（但共享写竞争）。22 的 GPU 块 CA 与 CPU 参考实现已漂移、WebGL1 规则上限约 255；24 CUDA 随机不可复现；05 的并行写共享数组导致非确定（`reports/05-stella-dei/SUMMARY.md:25`）。26 的 O(N²) 河流源与 25 无 Worker 说明 CPU 实现本身也需预算/向量化。
- **反方（GPU 加速）最强论据**：22/24/21 证明 GPU 可在百万级粒子/流体上跑实时；若地图到 2048² 或做实时侵蚀预览，GPU 噪声/侵蚀场能把生成时间压到秒级；21 的 CPU CA + GPU 流体分流（每格 4 字节 Wind 接口）证明混合可行。
- **裁决建议（专题侧）**：**世界生成与权威地形留 CPU**；GPU 只做表现层（渲染、可选的视觉粒子/流体，如 22 结论“GPU BCA 只适合视觉物理层，核心瓦片/生物/国家/历史留 CPU 权威层”）。CPU 并行只允许“只读输入 → 分区私有输出 → 有序归约/提交”（rayon 按行/块），全局顺序步骤（priority-flood、高程排序汇流）保持串行；阶段内部禁止共享 RNG、禁止写邻居共享数组。生成放独立工作线程（01 Worker、25 反例无 Worker），带进度/取消/分帧预算；编辑重算与主模拟解耦。若将来用 GPU 加速噪声/侵蚀，必须有 CPU 参考实现与对拍（22 的漂移教训）。
- **适用边界**：CPU 首版所有规模；只有当 2048²+ 或实时地形编辑成为瓶颈且已锁定整数/定点算法时才考虑 GPU 场计算。

### 冲突 7：网格拓扑与地图规模——方形瓦片 vs 球面/多边形

- **正方（方形/六边形规则格）**：WorldBox-like 是 2D 俯视瓦片沙盒；03（400×200 球面经纬）、01（640² 方形）、02（128×64）、26（512²）、25（Voronoi grid）都说明方形/规则格最易做编辑、寻路、渲染与存档；草稿 00 已锁 1024² 默认、1 格=4 米。
- **反方（球面/不规则）**：04 用 Goldberg 六边形球面（1,004,672 格）避免极点畸变；05 用 icosphere（163,842 点）做全球气候；25 双级 Voronoi 让社会层按“有用处”加密；16 用 1024×1024 chunk 体素世界。若产品目标是“行星级真实球体”，方形经纬格有极点/距离畸变。
- **裁决建议（专题侧）**：v1 采用**方形瓦片网格**（4/8 邻域可配、边界可选环面/墙），区块 64×64（或 32×32），1024² 默认、512² 低配、2048² 后续流式；在代码层保留Neighbors/latlon抽象（w01 的拓扑无关接口思想），不要现在做 Voronoi/icosphere；若未来做球面星球模式，优先 **cube-sphere**（37 的 face·N²+x·N+y + 朝向旋转表）或 icosphere（05），不要沿用经纬格极点近似。地图规模：512² 用 128² 或 256² 气候粗格；1024² 用 256²；2048² 用 256²–512²（并考虑 chunk 流式生成），进入生成前先按 16 B/格 + 20 B/格 临时峰值 核算（1024² → 16 MiB 稳态/20 MiB 峰值；2048² → 64/80 MiB；04 的 47 个 FFI 数组约 221 MB 属于“单机 1M 格上限”参考）。
- **适用边界**：2D 俯视沙盒用方形；若用户可“缩小到看整颗星球”，可在方图外再加球面贴图/独立行星模式，而不是让方图承担球面几何。

### 冲突 8：分位阈值 vs 绝对阈值；群系“first/last match”语义

- **正方（分位阈值）**：26 的 find_threshold_f 让“山顶 10%/3%、极地 12.6%、湿度 7 档”在任意种子下稳定成立，--temps/--humidity 直接成比例旋钮（`26-worldengine:worldengine/generation.py:112-113`、`26-worldengine:worldengine/simulations/temperature.py:18-26`）；13 的直方图均衡同理保证 water/land 比例可靠。
- **反方（绝对阈值）**：04/25/03/02 用绝对温度/降水/高程值，物理意义清晰，便于群系/农业/文明规则跨系统引用；分位阈值让同一绝对高度在不同地图对应不同“山线”（26 的温度海拔项用 mountain_level 分位而非海平面，导致山线以下不降温，且同高程不同地图表现不同，`26-worldengine:worldengine/simulations/temperature.py:90-95`）。
- **裁决建议（专题侧）**：**混合**——气候/高程/降水用绝对物理量；只在“世界构图比例目标”（山/丘/极地/荒漠占比）用分位阈值，并把求得的分位阈值冻结进 WorldGenSpec（不要在运行期重算分位）；群系判定统一“有序谓词 + 显式优先级 + 兜底”，用测试锁定唯一胜出；04 的 `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` 无 break、后匹配覆盖前者（与主报告 §3.7 的“第一个匹配者胜出”相反，详见避坑 1），必须更正并在代码层给每条规则显式 priority 与 fallback；同时用可达性测试保证每个群系至少在一个种子/参数下出现（04 的 bog/marsh/swamp 因 has_marsh 恒 false 永不可达）。
- **适用边界**：比例稳定优先的地图生成器（分享地图/均衡玩法）用分位；硬核模拟/与真实地球对照用绝对；二者可共存但必须分层命名（TargetRatio vs PhysicalThreshold）。

### 对预扫描其他议题/Q 项的回应（核验状态）

| 编号 | 本专题回应 | 核验状态 |
|---|---|---|
| G06 | 见冲突 4：混合路线，优先轻物理+数据表，EBM 仅作二阶段 | 已核验（04/26/25/02/05/w01 源码与报告） |
| G02 | 见冲突 5：生成期一次求解+运行期只读；运行期连续场仅在行星改造玩法成立，且须固定步长+双缓冲 | 已核验 |
| G05 | 见冲突 6：世界生成全部 CPU；GPU 只做视觉/可选加速且须 CPU 对拍（22 漂移、24 不可复现、05 竞争） | 已核验（报告+源码片段） |
| G12 | 地形层可“种子+差分+生成指纹”，动态/文明层全量分区快照；生成参数与版本必须入档（26 GenerationData 漏存 temps/humids/gamma、04 无版本、01 有指纹） | 已核验（按报告与源码） |
| G16 | 阶段内 rayon 按行/块并行；priority-flood/汇流串行；无共享 RNG；不把主线程/工作线程写共享数组（05 newTemperature[邻居]、12 寻路线程写） | 已核验（静态） |
| Q2（05 分块并行竞争/死锁） | 代码证据支持写-写竞争与 lifeformsLock 重入风险；未运行复现，维持“静态推断” | 部分核验（读码未运行） |
| Q6（04 疑似缺陷） | 已核验其一：`04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` 无 break，实际“后匹配覆盖前者”，主报告 §3.7 “第一个匹配者胜出”有误；其余（`04-songs-of-foss:sote/game/climate/calculate-grid-elevation.lua:38` 覆盖累加、`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:155-157`）仍为静态推断 | 部分核验 |
| Q14（26 雨影） | 已核验：precipitation.py 全文只读 temperature 与自身噪声，不读 elevation/风向；README 的 rain shadow 未实现 | 已核验（源码 grep） |

## 算法与数据结构速查

### 1. 通用生成管线（12 步参考表）

| 步 | 阶段 | 输入→输出 | 典型算法/参数 | 复杂度 | 并行 |
|---|---|---|---|---|---|
| 0 | 校验/配置 | WorldGenSpec→固定参数 | seed/version/params hash/子种子表 | O(1) | — |
| 1 | 宏观掩码/大陆 | seed→低频场 | 椭圆/低频噪声/板块/域扭曲；16 的 HybridMulti/RidgedMulti、03 的 15 椭圆、04 的 DLL 板块 | O(n·oct) | 行/块 |
| 2 | 高程细节 | 掩码→elev | 多 octave 噪声/模板笔刷/山脊带；13 直方图均衡、25 模板 DSL、26 8 octave simplex | O(n·oct) | 行/块 |
| 3 | 侵蚀 | elev→elev' | 热侵蚀/液滴侵蚀/SPL+坡面扩散（16 100 步、01 参数表、08 1000 场雨）；可跳过 | O(n·iters·k) | 行/块（需同步/顺序相位） |
| 4 | 填洼 | elev→spill/lake | Priority-Flood（草稿 03）/动态湖泊（04）；或迭代水位 | O(n log n) | 串行 |
| 5 | 汇流 | 降水+elev→flux/flow_dir | 高程降序单趟 MFD（04/25/16）；流向表 8 邻 | O(n log n) | 串行 |
| 6 | 河网/下切 | flux→河/湖/等级 | 阈值、河道连通、下切（25/04/26）；按阈值生成河流对象 | O(n) | 可并行提取 |
| 7 | 温度 | 纬度+高程→temp | 纬度表+递减率+噪声扰动；04 4.3℃/km、25 6.5℃/km、01 0.0095℃/m、26 公式 | O(n) 或 O(粗格) | 行/块 |
| 8 | 降水/湿度/风 | 温度+距海+高程+风向→rain/moist/wind | 粗格 Hadley/ITCZ/雨影/大陆度（04）；风带扫掠（25）；上风高差（03）；或 EBM（02/05） | O(n) / O(n·粗格) | 行/块 |
| 9 | 群系 | 温度/湿度/土壤/坡度→biome | 有序谓词表/矩阵/Holdridge/软混合（04/26/25/03）；数据表 | O(n) | 行/块 |
| 10 | 资源/土壤/植被 | 前序→资源/土壤/植被 | 岩性→质地→养分表、矿脉散布（06/08/04）；植被功能型（04/01） | O(n) | 行/块 |
| 11 | 写入 SoA + 统计 + 哈希 | 全部→Chunk | 量化、world_hash/指纹、块 revision | O(n) | 行/块 |
| 12 | 预热/校验 | 输出→可玩世界 | 预热若干逻辑刻（02 150 周期）；连通/不变量断言 | 视预热 | — |

### 2. 确定性哈希值噪声（L1 门禁 / L2 跨平台目标；改写自草稿 03 §3.1，`草案:03-世界生成与地形.md:110-124`）

```rust
// 只用 + − × ÷ floor，整数哈希 → f64 [−1, 1)
pub fn lattice(i: i32, j: i32, salt: u64) -> f64 {
    let mut z = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 11) as f64) * (2.0 / (1u64 << 53) as f64) - 1.0
}
pub fn noise(x: f64, y: f64, salt: u64) -> f64 {          // smoothstep 值噪声
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (su, sv) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v)); // 仅乘加减
    let c = |a: i32, b: i32| lattice(a, b, salt);
    let (r0, r1) = (c(i as i32, j as i32) * (1.0 - su) + c(i as i32 + 1, j as i32) * su,
                    c(i as i32, j as i32 + 1) * (1.0 - su) + c(i as i32 + 1, j as i32 + 1) * su);
    r0 * (1.0 - sv) + r1 * sv
}
// LUT：sin/cos/exp/pow 用固定 1024 项 Q16 表 + 线性插值；写回 Chunk 前量化
// 阶段子流：stream(seed, STAGE_ID) = SplitMix64(seed ^ (STAGE_ID as u64).wrapping_mul(...))
```


要点：不用 libm 的 pow/exp/sin；对每个阶段用不同 salt（如 salt = hash(seed, stage_id)），保证阶段独立；索引范围与量化规则写进 WorldGenSpec。

### 3. 优先队列填洼 + 高程降序单趟 MFD + flow_dir 打包（综合 04/25/16/草稿 03；水位/流量以 f64 计算后量化）

```rust
// 输入：height: Vec<i16>（分米），rain: Vec<u16>，sea: i16
fn hydrology(height: &mut [i16], rain: &[u16], sea: i16, salt: u64) -> (Vec<u8>, Vec<u8>) {
    // 0) 打破平台：相邻等高时按 hash(tile, salt) 加 [+0, +1] 分米确定性微扰，直至严格不等
    break_ties(height, salt);                       // 04 post-tectonic 的确定性版本
    // 1) Priority-Flood 填洼：从边界/海格起，小顶堆按 (spill, tie_key) 弹出，未访问邻格 spill = max(h, cur.spill)
    let spill = priority_flood(height, sea, salt);  // O(n log n)，串行；结果 spill>=height
    // 2) 高程降序索引排序（键 = (spill, y*n+x) 或仅 height 严格序）
    let order = argsort_desc_by(height, |c| (spill[c], tie_key(c, salt))); // O(n log n)
    let mut flux: Vec<f64> = rain.iter().map(|&r| r as f64).collect();
    let mut flow_dir = vec![0u8; n];                // 0 = 无下游（level 0）
    let mut done = vec![false; n];
    for &c in &order {
        if height[c] <= sea || spill[c] <= sea { done[c] = true; continue; }
        let mut low = [(0usize, 0.0f64); 8]; let mut cnt = 0; let mut wsum = 0.0;
        for nb in neighbors8(c) {                   // 8 邻（D8）或 4 邻；流向码 0..7
            if !done[nb] && height[nb] < height[c] {
                let d = (height[c] - height[nb]) as f64;  // 高差权重（MFD）
                low[cnt] = (nb, d); wsum += d; cnt += 1;
            }
        }
        if wsum > 0.0 {
            for &(nb, d) in &low[..cnt] { flux[nb] += flux[c] * (d / wsum); }
        }
        let level = if flux[c] > 0.0 { (flux[c].log2().floor() as i32 + 1).clamp(0, 31) as u8 } else { 0 };
        // 方向码：高 3 位；若 level==0 方向位清零（替代 03 里溢出 u8 的“8=无下游”）
        flow_dir[c] = if level == 0 { 0 } else { (dir_of_steepest_low(c) & 0b111) << 5 | level };
        done[c] = true;
    }
    (flow_dir, spill)
}
// level 与显示/玩法等级映射（写进 00 常量表）：
//   level 0 → 无河；1..3 → 溪/支流；4..6 → 主干；>6 → 大河（按地图标定）
// 大河保水：仅在 flux < 6000（04 阈值）时做蒸发；否则 evaporation = 0
```


注意：priority_flood 必须把“边界/海”作为已知汇；tie_key 只依赖格坐标与种子，保证并行/串行结果一致；04 的动态湖泊是更完整的“体积填满→合并/排水/吞并”版本（`04-songs-of-foss:sote/libsote/hydrology/gen-dynamic-lakes.lua:171-180`），在需要“堵河成湖”的编辑器里建议实现其简化版。

### 4. 轻物理气候合成（以 04 climate-simulation.lua 为蓝本的参数化伪代码）

```text
输入：粗格 (x,y)，lat = -((y+0.5)/N - 0.5)π，elev_avg, water_fraction,
      dist_to_sea, itcz_jan/jul, hadley, med, cont_lr, rs_lr, cont_rl, rs_rl
# 1) 双向扫描（`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`）
w_LR = sigmoid(6*lat/90)^6 + sigmoid(-6*lat/90)^6      # 低纬偏左→右，中纬偏右→左
true_rs = rs_LR*w_LR + rs_RL*(1-w_LR)
true_cont = (cont_LR*w_LR + cont_RL*(1-w_LR)) * (2/3)
# 2) 6 次 5 点均值平滑（四个方向+自身）对 true_rs/true_cont/med 分别平滑
# 3) 纬向基温（℃）按 |lat| 分段线性：>80→[-20-(|lat|-80)*10, 0-(|lat|-80)*10]；…
# 4) 降水基础 70 mm/月；rain += itcz_influence * 200
# 5) 大陆度季节：f = true_cont；is_temperate = 1-(sigmoid(7lat)^6+sigmoid(-7lat)^6)
#    f16 = 16*f*f（|lat|<30 乘 |lat|/30；|lat|>75 极地涡旋衰减）
#    temp_diff = clamp(f16*400*is_temperate, 0, 40)*(1-hadley)
#    冬月 temp -= temp_diff；夏月 temp -= temp_diff/30；冬 rain -= f16*200/40；夏 rain -= f16*200/10
# 6) 内陆干燥 rain *= 1 - min(0.9, sqrt(true_cont))
# 7) 距海干燥 rain *= 1 - min(0.9, max(0,(dist_to_sea-10)/75))
# 8) 地中海：val=max(0,med-0.05)；we_val=max(0,val*(1-clamp(cont_lr*30,0,1)))
#    西岸冬雨夏干、东岸反之（北半球；南半球对调）
# 9) Hadley：hadley_eff = hadley*(1-water_fraction)*(1-max(0,itcz_jan+itcz_jul))*clamp(true_cont/0.05,0,1)
#    temp += hadley_eff*6.0；rain *= 1 - hadley_eff^0.25
# 10) 雨影：rain *= max(0, 1-true_rs)^2；rain = clamp(rain, 0, 350)
# 11) 湿度：humidity = 0.25*(1-min(dist_to_sea/25,1)) + 0.75*max(rain/350, min(1, 1-temp/50))
# 12) 风速（标量）：elev_factor=(clamp(elev,0,4500)/4500)^2；lat_factor=min(1,|lat|/40)
#     base = dist*1 + (1-rs)*3 + elev*8 + lat*1 + cont*1 + hadley*5 + dist*lat*2
#     wind = base * (1 - 0.9*(itcz_jan+itcz_jul)/2)^2
# 13) 上采样到 tile：双线性 4 格权重（get_tile_lerp_factors），
#     T_tile = T_surface - 4.3℃/km * (elev_tile/1000)
# 14) 月内插值：T(month) = lerp(jan, jul, 1 - |month-6|/6)；降水/湿度同式并 clamp≥0
```


来源与出处：04 `04-songs-of-foss:sote/game/climate/climate-simulation.lua:4-12,82-115,117-128,244-275`、`04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116`、`04-songs-of-foss:sote/game/climate/utils.lua:124-196`、`04-songs-of-foss:sote/game/entities/world.lua:408-422`；25 的风带扫描更简单（`25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:44-52,80-90`）：水面 +5*modifier*stepLength、陆面 max(h/(10*modifier),1)*stepLength 损耗、地形雨 max(h[next]-h[i],0)*(h[next]/70)^2、h[next] > 85 全倾倒、temp < -5 跳过；26 温度是 T=(lat*12+n)/13/d² 且山线以上 *(1-(e-mtn)/30)（`26-worldengine:worldengine/simulations/temperature.py:90-95`）。选哪套取决于“地理正确” vs “可调参”。

### 5. 温度/辐射-能量平衡（02 与 05 参考公式，量纲必须自检）

```text
# 02-gaia-maker EBM（每周期 1 天，6 次双缓冲子迭代；`heat_transfer.rs:57-99`）
G_eff = clamp(co2_table(pCO2) + cloud_table(cloud), 0, 1) * max(0, 1 - 8e-5*max(h_above_sea,0)*atm)
inflow  = insolation(lat) * (1 - albedo) * tile_area + geothermal_per_tile
outflow = 5.67e-8 * T^4 * tile_area * (1 - G_eff)
diff    = Σ_{四邻} 0.5 * air_diffusion_factor(0.30) * C_air * (T_adj - T)
T_new   = (C_air*T_old + (inflow - outflow)*(86400/6) + diff + heat) / C_air
albedo  = sqrt(alpha_biome^2 + alpha_cloud^2)
# 水位/海平面：Σ_{h<L}(L - h)*tile_area = water_volume - ice_volume 二分求 L（20 次/容差 50m 或 0.02 面积）
# 降水：vapor 4 次迭代；海洋 vapor += ocean_vaporization_table(T)/360；
#       陆地 d = 0.03/(1 + Δh*0.04)；humidity = max(0, rainfall - 24*(T-10))
# 05-stella-dei（仅作骨架参考，勿抄数值）：
#   heatCapacity = cp(waterLevel 混合 700/4184) * area * 0.1m * 5513
#   E = σT⁴*0.93；greenhouse = min(0.9E, (h2o*4 + co2*40)*ln(E)*64000)   ← 量纲错 10^9，必须换算 kg/m² 与 W/m²
#   Tetens 查表：0.61078*exp(17.27*T'/(T'+237.3))*1000（0–1000K 每 1K 一项）
```


**参数对照（可抄的数值）**：04 climate_grid_size=256、TEMP_DELTA_PER_KM=4.3、BASE_RAINFALL=70、rain clamp [0,350]、蒸发阈值 <6000 不蒸发、河网阈值 2000/6000；26 temps=[0.874,0.765,0.594,0.439,0.366,0.124]（分位）、降水 gamma=1.25/offset=0.2、RIVER_TH=0.02、雨滴 20000、dq=int(Δe)<<2、ql>0.05 续流、分级 5%/2%/0.7%；25 MIN_FLUX_TO_FORM_RIVER=30、MIN_NAVIGABLE_FLUX=100、MAX_PASSABLE_ELEVATION=85、矩阵 5×26、雨影系数 (h/70)^2；02 cycles_before_start=150、air_diffusion_factor=0.30、温度表赤道 0.315→极地 0.131、温室表 CO₂ 0.0001→0.20 / 0.01→0.40 / 1→0.50 / 80→0.75；05 groundCp=700/waterCp=4184/ice=2093、导热放大 ×10、太阳常数 1361 W/m²；16 侵蚀 n_steps=(100*erosion_quality)、q=0.2、q_=1.5、k_da=2.5、kf=1e-6(陆)/1e-4(海)、kd=1e-2/4；01 CAPACITY=4, DEPOSITION_SPEED=0.3, EROSION_SPEED=0.32, HEIGHT_SCALE=1600, MAXIMUM_STEPS=60；06 base_freq 0.015–0.0225、rock_freq≈0.005；13 直方图 1024 桶。**使用前必须把单位/值域写进配置 schema，并用单调性/守恒断言校验。**

### 5.1 补充：可直接抄的三条轻公式（25/26/37）

```text
# 1) 25-fantasy-map-generator 风带水汽扫描（precipitation-generator.ts:44-52,80-90）
#    水面: humidity += 5 * modifier * stepLength
#    陆地: normalLoss = max(humidity / (10 * modifier), 1) * stepLength
#    地形雨: orographic = max(h[i+step] - h[i], 0) * (h[i+step] / 70)^2
#    翻山: 若 h[i+step] > 85（MAX_PASSABLE_ELEVATION）则本步把剩余水汽全部倾倒（雨影）
#    永冻: temp < -5 跳过（不产生液态降水）
# 2) 26-worldengine 温度（temperature.py:90-95）
#    T = (lat_factor * 12 + n * 1) / 13 / d^2
#    山线以上: T *= (e > mtn+29) ? 0.033 : (1 - (e - mtn)/30)
# 3) 37-procgen-links / davidar 快公式（REPORT.md:103-110）
#    流功率侵蚀: elevation -= 0.05 * water^0.8 * slope^2
#    地形降水:   ΔP = max(0, 0.005 * z - 7.6)（z=海拔）
#    温度:       40*tanh(2.2*exp(-0.5*((lat+5*season)/30)^2)) - 15 - (mslp-1012)/1.8 + 1.5*land - 4*elevation
```

### 6. 每格字段注册表（专题建议 v0；完整位表见附录 A）

| 层 | 字段 | 类型/位宽 | 入档 | 归属/说明 |
|---|---|---|---|---|
| TerrainBase（Chunk，16 B/格，R0 v0.3.1 `C-01/H-01..H-12`） | biome @0 | u8 | 是 | BiomeId（0–25）；03/04 唯一真源 |
| TerrainBase | resource @1 | u8 | 是 | 高 4 位矿种/资源类型（0=无，1=Ore…10=WildCrop，11–15 预留）、低 4 位丰度 0–15；精确储量走侧表/生成数据表，不另加热层字段 |
| TerrainBase | elev @2-3 | i16 | 是 | 床面高程（分米，海平面=0）；水陆由 `water`/`flags` 判定 |
| TerrainBase | water @4 | u8 | 是 | 基准水深（分米）；0=陆，>0 为水体（海/湖/河/塘，淡水靠 `flags.FRESH`） |
| TerrainBase | moist @5 | u8 | 是 | 权威湿度 0–255（含雨影差值） |
| TerrainBase | temp @6 | i8 | 是 | 基准温度（°C，不含季节摆动/局部热源；运行期有效温度查 `ClimateGrid`，不回写） |
| TerrainBase | veg / tree @7 / @8 | u8 / u8 | 是 | 植被覆盖 0–255 / 树高（米，0=无树） |
| TerrainBase | flags @9 | u8 | 是 | `FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`（位 0–7，见 `C-01/FLAG`）；**不含火/冰位**；`SPARE4/SPARE7` 未分配前恒 0 |
| TerrainBase | flow_dir @10 | u8 | 是 | 高 3 位下游方向（0–7，仅 `flow_level>0` 有效）；低 5 位河流等级 `min(31,ilog2(flux))`；**level=0 即无下游、方向位清零**（禁止 `8<<5` 溢出写法） |
| TerrainBase | state @11 | u8 | 是 | **火/冰唯一权威**（`C-01/STATE`）：位 0–1 火（0 无/1 燃烧/2 焦土/3 禁用）、位 2–3 冰（0 无/1 薄冰/2 厚冰/3 禁用）、**位 4–7 stage**（0 稳定/1–7 退化链深度/8–15 恢复阶段） |
| TerrainBase | owner @12-15 | u32 | 是 | RealmId（实际控制，0=无主；不等于 `settlement_owner`；行政边界另层） |
| EcoDynamic（按 64×64 块懒分配，2–3 B/格） | recover | u8 | 是（块存在时） | 恢复计数（季度），0=无需恢复 |
| EcoDynamic | grazed | u8 | 是（块存在时） | 采食压力 0–255，定期衰减 |
| EcoDynamic（可选扩展） | ext | u8 | 是（块存在时） | 仅发生块分配的扩展字节（2–3 B/格） |
| ClimateAux（派生，可重算） | shadow | i8 | 否（可重算） | 已并入 moist 的雨影差值，编辑差值用；派生不入热层 |
| 稀疏/派生（不入 TerrainBase） | river_flow | — | 否 | 删除；由 flow_dir 低 5 位派生 |
| 稀疏/派生 | Field.dist / settlement_owner | — | 否 | 由 owner+聚落表按需重算/按块缓存 |

治理规则：00 总纲持有唯一注册表；03 定义 Chunk，04/08 不得各自重定义；`const _: () = assert!(size_of::<TerrainBase>() == 16);` 与 `align_of == 4` 进 CI；任何新增每格字段先改注册表与断言，热层已满不得再扩（只能进 EcoDynamic 或其他按块懒分配层并写笔记）；单写入口（WorldMap::edit 或明确系统）写时置脏；world_hash 范围=TerrainBase 全 12 字段 + 世界配置 + WorldGenSpec；保留位/`SPARE4`/`SPARE7` 恒 0 并断言（布局无填充）。

### 7. 确定性策略（专题建议；对应 C-02）

| 层 | 范围 | 承诺 | 手段 | 测试 |
|---|---|---|---|---|
| L1（首版硬门禁） | 生成期 + 运行期逻辑刻裁决 | 同构建×同平台×同种子×同命令 → 逐字节一致（线程数无关由固定归约顺序保证） | 生成：冻结阶段子种子、哈希值噪声只用 +−×÷ floor sqrt、sin/cos/exp/pow 固定 LUT、输出量化后写 Chunk、全局不调用 libm/系统 RNG；运行：固定步长、f32 只出现在白名单公式、RngStream 不共享且入档、hash(seed, key) 位置/日期随机、并行只做只读→私有→有序提交 | 固定种子金样：最终网格哈希、每阶段热图哈希、噪声/单步金值、RNG 序列锁（26 三件套）；双实例逐拍校验和（参考 17/13）、回放一致性 |
| L2（目标，非首版门禁） | 跨平台/跨构建 | 同种子 → 跨平台/跨构建逐字节一致 | 生成期哈希噪声+LUT+量化（已按此设计）；运行期自研 sqrt/acos/sin/cos 查表或固定版本 libm；双实例夹具 | 两平台同种子同命令对比 state_hash（CI 记录差异，不阻塞） |
| L3（可选） | 全定点 | 仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认 | 白名单公式定点化/Q12 表（未来 M13） | 跨平台对照 |

---

## 选型决策树 / 决策矩阵

### 场景推荐

| 场景 | 推荐组合 | 参考项目与锚点 |
|---|---|---|
| 小规模原型（512²，1–2 周出可玩图） | 方形 512²；8 步管线（掩码→噪声→液滴侵蚀可选→priority-fill→MFD→轻气候→矩阵群系→写 SoA）；单线程或 Worker；不需要 GPU；不做板块 | 25 步表思想 `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`；03 的 15 椭圆+9 Perlin+上风高差雨影；01 的液滴侵蚀参数 `01-ashfolk:src/generation/erosion.ts:7-14`；26 的分位阈值 `26-worldengine:worldengine/generation.py:112-113` |
| 中等规模单机（1024²，WorldBox-like 正式版） | 方形区块 64×64；1024² 默认；256² 粗格气候（04 式：纬度基温+递减+风带水汽/雨影）；100–300 步 SPL 或液滴侵蚀（可调质量）；priority-flood + 降序 MFD + 简化动态湖泊；二维矩阵+有序谓词群系；生成期一次求解、运行期只读+慢弛豫；编辑走 EditLog+有界 rehydro；rayon 行/块并行，串行步骤保持串行 | 04 climate-simulation.lua、calculate-waterflow.lua；25 风带扫描 `25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:44-52`；16 侵蚀 `16-veloren:world/src/sim/erosion.rs:744-750`、`16-veloren:world/src/sim/mod.rs:889-893`；01 `01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116` |
| 大规模/多人/可分享种子（2048²+，锁步或回放） | L1 生成（冻结子种子 + 哈希噪声/LUT/量化；跨平台为 L2 目标）；WorldGenSpec+阶段子种子入档；分块流式生成（工作线程+预算）；确定性并行；地形层“种子+差分+生成指纹”，动态层分区快照；GPU 不参与权威计算 | 26 冻结子种子 `26-worldengine:worldengine/generation.py:218-233`；03 局部哈希 `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968`；06 步骤子流 `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:18-24,247-258`；01 生成指纹 |
| Web/移动/低配 | 生成放 Web Worker/独立线程（25 无 Worker 是反例）；typed array SoA；粗格气候；GPU 仅渲染；必要时降 512² | 01 Worker 架构（SUMMARY）；25 typed array `25-fantasy-map-generator:src/model/graph/grid-generator.ts:31-48`；20 粗格 SimulationConfig.h:10-14 |
| 硬核气候/行星改造 | EBM + 水汽迭代 + 碳/氧闭环；固定步长/双缓冲；量纲与守恒测试先行；粗格求解+双线性上采样；预热若干周期 | 02 `02-gaia-maker:src/planet/heat_transfer.rs:57-72`、`02-gaia-maker:src/planet/water.rs:68-80`、`02-gaia-maker:src/planet/new.rs:100-114`；05 网格/可视化骨架但重写公式；w01 季节风带 `page-12.txt:72-78` |
| 球面行星/3D 世界 | cube-sphere 或 icosphere；拓扑无关邻居接口；粗格气候；不要用经纬格做极点附近物理 | 04 Goldberg 六边形（`04-songs-of-foss:sote/libsote/world.lua:46`）；05 icosphere（`05-stella-dei:src/utils.zig:28,105`）；37 cube-sphere；w01 拓扑无关（`thread-13.body.txt:26-27`） |

### 维度决策矩阵（✓ 强 / ⚠️ 有条件 / ✗ 弱或不适用）

| 项目 | 2D 方形易用 | 气候真实度 | 水文/侵蚀完整 | 群系数据化 | 编辑局部重算 | 确定性/复现 | 大图/并行 | 对 WorldBox-like 的推荐用法 |
|---|---|---|---|---|---|---|---|---|
| 04-songs-of-foss | ✗（球面六边形） | ✓（256² 多因子） | ✓（MFD+湖泊+河网+土壤） | ✓（42 条有序表） | ⚠️（无编辑重算） | ⚠️（生成 rng，运行期未种子化） | ✓（FFI SoA） | 抄粗格气候+MFD+群系表+阶段热图；不要照抄 DLL/球面 |
| 26-worldengine | ✓ | ⚠️（无雨影/季节） | ✓（侵蚀+雨滴双轨） | ✓（Holdridge 7×8） | ✗ | ⚠️（子种子好，全局 RNG 漏） | ⚠️（Python 慢） | 抄子种子冻结+分位阈值+Holdridge 注册表+测试三件套 |
| 25-fantasy-map-generator | ✓（Voronoi 需转换） | ⚠️（风带扫描轻量） | ⚠️（只下切，无侵蚀迭代） | ✓（5×26 矩阵） | ✓（Keep/Erase/Risk + lock） | ⚠️（Math.random 全局替换） | ⚠️（无 Worker，10k 默认） | 抄步表管线+风带雨影+矩阵+快照回滚；不要全局替换 RNG |
| 02-gaia-maker | ✓（128×64） | ⚠️（EBM 无风带/季节） | ⚠️（水汽+海平面，无河流） | ⚠️（10 群系优先级相变） | ✓（update 立即派生） | ✗（Sim.rng 不存档） | ✓（rayon 双缓冲） | 抄查表 EBM+双缓冲+群系迟滞+预热；补风带/洋流 |
| 16-veloren | ⚠️（体素 chunk） | ⚠️（噪声合成，无雨影显式） | ✓（100 步 SPL+扩散+MFD+体积河） | ⚠️（阈值链） | ✗ | ✓（子流、生成确定） | ✓（rayon） | 抄侵蚀模型参数、MFD/填洼、生成/运行分层 |
| 03-worlds | ✓（经纬球面） | ⚠️（正弦+上游高差雨影） | ⚠️（堆排水+侵蚀，简化） | ✓（软混合） | ⚠️（局部水文未接线） | ✓（位置哈希 RNG） | ⚠️（单线程） | 抄 9 步顺序+雨影+软群系+局部哈希；修正极点 |
| 05-stella-dei | ✗（icosphere） | ⚠️（有量纲/数值事故） | ⚠️（径流+水汽，无河网） | ✗ | ✗ | ✗（并行竞争） | ⚠️（线程池） | 抄网格/SoA/数据视图/单点面板；公式重写 |
| 01-ashfolk | ✓（640² 方形） | ⚠️（轻气候） | ✓（液滴侵蚀+priority fill+汇流） | ✓（13 群系→19 地面） | ⚠️（全图重算+去抖） | ✓（哈希+指纹） | ⚠️（Worker 单线程） | 方形 2D 世界生成与编辑重算的直接样板 |
| 08-dwarfcorp | ✓（128² overworld） | ✗（纬度+行扫描） | ⚠️（1000 场雨侵蚀） | ✓（JSON 查表） | ✗ | ⚠️ | ⚠️ | 抄宏观-局部两阶段与群系参数化 |
| 13-widelands | ✓（六边形图） | ✗（无气候） | ✗（无河流） | ⚠️（地形带表） | ⚠️ | ✓（独立 RNG+map ID） | ✓（C++） | 抄直方图均衡+可分享 map ID |
| w01-gleba-itch | ⚠️（拓扑无关） | ✓（产品级轻量气候链） | ⚠️（自述侵蚀/水文） | ✓（自述） | ⚠️（自述） | ⚠️（不可核） | ⚠️（自述） | 抄气候因果链设计（地转风+12 采样+洋流）与三条导入工作流；参数勿信 |
| 37-procgen-links | — | — | — | — | — | — | — | 抄 davidar 公式、群系矩阵；记住“加物理≠更好” |

---

## 避坑清单

1. **把“首个匹配”与“后者覆盖”读反，且群系规则无可达性测试** — 现象/后果：04 主报告 §3.7 写“第一个匹配者胜出”，但 `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` 循环里没有 break，每命中一次就 t.biome = b，实际是“加载序靠后的覆盖靠前的”；rocky-wasteland 排第一只是兜底，而 bog/marsh/swamp 因 has_marsh 恒 false 永不可达（`sote/game/raws/biomes-loader.lua:429-472`）。规避：显式 priority+唯一胜出+兜底字段；为每个群系写“至少在一个种子/气候组合下出现”的测试；文档与 DEEP_DIVE 同步勘误。
2. **README/文档把未实现的机制写成已实现** — 26 的 README 宣称“rain shadows”，但 precipitation.py 全文不读 elevation/风向（`26-worldengine:worldengine/simulations/precipitation.py:31-109`）；04 README 与实际 Lua 管线不一致；w01 闭源自述无源码。规避：引用前回代码/锚点；文档标版本与审计状态；对“物理”词保持怀疑。
3. **全局替换随机源 / 未种子化随机进入世界生成** — 25 首行 Math.random = Alea(seed)（`25-fantasy-map-generator:src/model/graph/grid-generator.ts:32`），任一新增随机调用改变后续全部结果；04 生成/运行期混用 love.math.random（`sote/game/world-gen/spawn-tribes.lua:31-59`）；02 的 Sim.rng 不存档（`src/planet/sim.rs:12-13,97`）；23 的 Auto-Evo 仍 new XoShiRo256starstar()。规避：只用注入的 RngStream/无状态 hash(seed,key)；每阶段子流；RNG 状态入档；测试 RNG 序列。
4. **等高/平台破坏严格降序汇流** — 04 的 `04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27` 必须先把相邻等高加 rng*0.001 迭代消平，否则按高程降序的 MFD 假设“高邻已处理、低邻未处理”失败；草稿 03 也要求保留分米小数+平台微坡。规避：填洼/汇流前做确定性 tie-break，或排序键包含稳定坐标；断言无环。
5. **量纲/单位与守恒错误藏在“看起来合理”的物理公式里** — 05 的温室项 (h2o*4+co2*40)*ln(E)*64000 未把 10⁹kg 换成 kg，温室只有约 2 W/m²、模型退化成裸黑体（`05-stella-dei:src/simulation/planet.zig:819-822`；DEEP_DIVE 摘要 3）；热传导尺度差 10⁶ 几乎无效；水循环沸腾少除 10⁹。规避：量纲表+守恒断言（质量/能量/水）+ 单点数值金值；逐步可视化物理量（05 的 F3 面板是正面）。
6. **并行写共享邻居数组（写-写竞争）** — 05 的 newTemperature[邻居]、newWaterMass[目标]、vegetation[邻居] 在分块并行中读改写无同步，导致非确定/丢水（`05-stella-dei:src/simulation/planet.zig:1354-1368`；`reports/05-stella-dei/SUMMARY.md:25`）；12 寻路线程写、主线程读同 Map。规避：owner-computes（每块只写自己）或每块私有累加器后归约；双缓冲读旧写新但只写自身；渲染/主线程只读已发布副本。
7. **主线程同步生成/重算大地图** — 25 全仓库无 Web Worker（只有 PWA Service Worker），100k 格只是实验档、默认 10k；01 的地形静默 0.7s 后全图重算水文，在 768² 上静态推断有数十至百毫秒卡顿（`01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116`）。规避：生成放工作线程，分阶段/分块推进并给进度；编辑去抖+有界 bbox 重算；超预算分帧。
8. **每格一个对象/容器** — 02、01、04、25 的教训一致；10-porcupine 每瓦片一个 GameObject 是反例。规避：SoA typed array/FFI 定长数组；区块懒分配；导出只写增量。
9. **阈值与等级两套尺、位打包溢出** — 04 的流量等级 0–4 与草稿 03 的 ilog2(flux) 0–31 不是同一把尺；草稿 03 的 flow_dir=8 在“高 3 位方向”中写不下（8<<5 溢出 u8）。规避：0 级=无下游；方向位 0–7；显示等级由阈值表派生；常量表统一在 00。
10. **群系/气候参数散落、注释承认“don't ask me why”** — 04 `calculate-continentality.lua:107-115` 注释“don't ask me why”，climate-simulation.lua 大量经验常量；05 有 107 处 TODO。规避：常量进 RON/schema 并做单调性/范围校验；每阶段热图；固定种子回归。
11. **编辑后水文不重算或重算边界错** — 01 全图重算（成本高）；04 没有编辑重算；草稿 03 的 rehydro 必须在区域边界保留“已知海/已指向区域外的河”作为汇，否则堵河成湖面积算错。规避：保留 flow_dir/spill 稳态或边界快照；写“堵河→新湖面积=上游 flux/水位”验收测试；可回滚（25 的 snapshot/transaction）。
12. **存档不存生成参数/版本/指纹/RNG** — 26 的 GenerationData 只存 seed/n_plates/ocean_level/step，不存 temps/humids/gamma/offset；worldengine_version 只写不读（`reports/26-worldengine/SUMMARY.md:25`）；04 存档无版本；16 rtsim 版本不符直接清空。规避：WorldGenSpec 全量入档；generationFingerprint + 变更知情 UI；迁移链。
13. **闭源/预编译二进制/固定地址** — 04 的 libSOTE.dll 仅 Windows 且要求 VirtualAlloc(0x8000000000, ...) 固定地址（`sote/libsote/libsote.lua:125-185`）。规避：自研算法必须可读可改；不复制固定地址/固定路径（04 的 d: 盘 CSV 调试覆盖）。
14. **迭代/扩散轮数无上限的“最重步骤”** — 04 的 gen-bedrock-buffer.lua 100 轮全图 6 邻扩散（1M 格约 6 亿次邻居读写）；26 的 river_sources 最坏 O((WH)²)、雨滴 Python 递归；05 的每帧/每块分配。规避：给每阶段预算/迭代上限（如侵蚀质量 0–1 缩放 100 步）、向量化/降分辨率、热图确认耗时。
15. **地形/水体判定依赖高程常量或旧模板约定** — 草稿 03 前作教训：elev == 29 判河、河道床面硬编码 30/29；不同地图模板/手绘水面会误判。规避：水格身份由 water>0+flags(FRESH/BRACKISH)+flow_dir 表达；高程只表几何。
16. **“加物理/加多边形/加流体=更好”** — 37 提醒：Voronoi 多边形 CPU 太慢、cubemap compute shader 板块不形变、加流体动力学对气态行星观感无显著改善。规避：先把轻物理+数据表+预算跑通；每加一层物理先回答“叙事收益/性能代价/可调性”。

---

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

### Must（P0，决定工程是否返工）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 定义并落盘 WorldGenSpec（种子/版本/参数哈希/阶段子种子表/分位阈值/风向/生成指纹） | 存 seed: u64、gen_version: u32、params_hash:[u8;16]、stage_subseeds:[u32; N]、quantile_thresholds、wind_dir；世界头必写；读档校验指纹并在 UI 提示生成变更 | 26 `26-worldengine:worldengine/generation.py:218-233`；03 `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968`；01 生成指纹（SUMMARY） | 2–3 天；风险低 |
| M2 | 建立“每格字段注册表”与 16 B TerrainBase（R0 v0.3.1 `C-01` 12 字段零填充：`resource` 在热层、`state` 位 4–7 stage、`flags` 去火/冰位且 bit7=`SPARE7`；+ 独立 2–3 B EcoDynamic 懒分配） | 字段/位宽/归属/读写入口/是否入哈希；CI size_of/align_of 静态断言；03 唯一定义 Chunk；04/08 引用 | 草稿 03 §2.1；本专题冲突 1 与附录 A | 约 1 周；风险中（需要同步文档与序列化） |
| M3 | L1/L2 确定性生成基础库（L1 硬门禁，L2 方向）：哈希值噪声 + LUT + 量化 | 用 +−×÷ floor sqrt 实现值噪声/simplex；sin/cos/exp/pow 固定 LUT；阶段子流 SplitMix64(stream(seed, stage_id))；输出量化写 Chunk | `草案:03-世界生成与地形.md:110-124`；05 Tetens LUT `05-stella-dei:src/simulation/planet.zig:1249-1282`；26 金值/RNG 锁测试 | 约 1 周；风险中（LUT 精度/范围） |
| M4 | 12 步分层生成管线骨架（阶段可单跑、可计时、可热图） | 阶段枚举+run(ctx)；每阶段独立子流；输出写 SoA；提供 --gen-only/无头模式；阶段耗时与热图 CSV/PNG | 04 `world-generator.lua:171-227` + ESSENCE 19；25 `pipeline.ts:39-41` + `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85`；26 9 阶段 | 2–3 周；风险中 |
| M5 | 粗格气候（1024² 图用 256² 粗格）：温度+降水+湿度+风向 | 纬度基温表 + 4.3℃/km 递减（4.3 或 6.5 写配置）+ 风向水汽扫描（水面加湿、陆地损耗、地形雨、翻山倾倒、雨影）+ 4 邻平滑；双线性上采样；1/7 月双端点+月内插值 | 04 `04-songs-of-foss:sote/game/climate/climate-simulation.lua:4-12,82-115,117-128,244-275`、`04-songs-of-foss:sote/game/climate/utils.lua:124-196`、`04-songs-of-foss:sote/game/entities/world.lua:408-422`；25 `25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:44-52,80-90`；04 草稿 `04-气候与生态.md:73,107-110` | 2 周；风险中 |
| M6 | 高程降序 MFD + Priority-Flood + 确定性 tie-break + flow_dir 打包 | 8 邻 priority-flood 得 spill；按 (height, tie) 降序；高差权重 MFD；flow_dir 高 3 位方向/低 5 位 ilog2(flux)，0 级无下游；河/湖阈值表；大河不蒸发 | 04 `calculate-waterflow.lua:51-367,290-294`、`04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27`；25 `25-fantasy-map-generator:src/model/physical/river-generator.ts:168-183`；16 get_multi_rec/fill_sinks；草稿 03 §4.4/§7.4 | 2–3 周；风险中高（排序、平局、湖） |
| M7 | 群系数据表（温度×湿度矩阵 + 有序覆盖 + 唯一胜出 + 兜底） | RON 定义 BiomeDef{id, name, priority, fallback, conditions[temp_range, moist_range, elev_range, slope, river, flags], ...}；测试每群系可达；加载期引用/范围校验 | 26 `26-worldengine:worldengine/simulations/biome.py:24-36`、`biome.py:13-38`；25 `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,278-280`；04 `biomes-loader.lua:429-472` | 约 1 周；风险低 |
| M8 | 地形编辑与局部重算（WorldMap::edit 唯一入口 + EditLog + 有界 rehydro + 去抖） | 记录格变更/前后值/版本；bbox 外扩 12–64 重算填洼/汇流/河湖；边界保留已知汇；单次预算 ≤2 ms 分帧；0.7s 去抖；渲染按块脏位重建；pending 时禁止快照/存档 | 草稿 03 §7.4 rehydro；01 `01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116`；25 `25-fantasy-map-generator:src/controllers/physical/heightmap-editor.ts:452-454` + MapRestoration；32 `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:19` | 2–3 周；风险高（边界不变量） |

### Should（P1，体验/质量）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| S1 | 可控质量的侵蚀（质量滑块 0–1） | 先实现 01 式多尺度液滴侵蚀（约 80 行）+ 可选 16 式 SPL/坡面扩散；质量 0 跳过；每步确定性 tie-break；给每阶段耗时 | 01 `01-ashfolk:src/generation/erosion.ts:7-14`（参数）；16 `erosion.rs:744-750,262-269`、`16-veloren:world/src/sim/mod.rs:889-893` | 1–2 周；风险中 |
| S2 | 生成工作线程 + 取消/进度 + 分阶段预算 | 独立线程（Rust std::thread/rayon pool）；消息只回传进度/热图/结果；主线程只上传 GPU；1024² 目标 ≤ 8 s（4 核，待实测） | 01 Worker 架构；25 无 Worker 反例；16 Rayon 线程池 | 3–5 天；风险低 |
| S3 | 轻量土壤/泥沙/冲积（若农业/资源玩法需要） | 岩性→sand/silt/clay/mineral 表；坡度/降水风化；河流泥沙沿程沉积；只保留 1–2 个简化阶段而非 04 全部 10 个模块 | 04 `reports/04-songs-of-foss/REPORT.md:355-368`；rock-qualities.lua | 1–2 周；风险中 |
| S4 | 气候重算作业（神力改变大尺度条件时） | 火山/冰期/CO₂ 等只改粗格场/温度偏移，跑一次粗格重算+上采样；不逐 tick 跑 PDE；可选 EBM-lite（02 查表公式） | 02 `heat_transfer.rs:57-99`；04 climate-simulation.lua | 1 周；风险中 |
| S5 | 季节/风带（12 采样/年或 Jan/Jul 两端点） | 一阶近似：保留 1 月/7 月两套温度/降水，月内线性插值（04）；更强则加 ITCZ 季节迁移+风带（w01） | 04 `04-songs-of-foss:sote/game/entities/world.lua:408-422`；w01 `page-12.txt:72-78` | 3–5 天；风险低 |
| S6 | 确定性并行（rayon）与串行步骤隔离 | 仅行/块独立阶段并行；priority-flood/汇流/湖泊串行；禁止阶段内共享 RNG/共享写；结果按固定顺序合并 | 16 par_iter 架构；05 竞争反例；草稿 03 §3 并行注 | 3–5 天；风险中 |
| S7 | 生成回归测试套件 | 固定种子网格哈希金样；噪声/单步金值；群系可达性；河流连通入海无环；水文守恒（雨量进出）；分阶段重跑一致；--headless | 26 测试三件套（SUMMARY:32）；04 单格水文黄金值；13 map ID 回归；17 双实例校验 | 1 周；风险低 |
| S8 | 生成指纹 + 玩家知情 UI | 32/64 位 generationFingerprint（覆盖所有影响玩的生成字段与版本）；读档指纹不符弹窗说明 | 01 `generation-fingerprint.ts:45-111` + LandChangedDialog | 2–3 天；风险低 |

### Nice（P2，后续增强）

| # | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| N1 | 可选的板块式宏观形状（低频域扭曲/椭圆+山带/运动学板块） | 先做无状态“大陆椭圆+9 层噪声+直方图均衡”（03/13）再考虑板块（26 的 PyPlatec 思路或 04 的参数表）；输出仅高程/板块 id | 03 `World.cs:2723-2831`；13 `map_generator.cc:255-425`；04 `libsote.lua:16-67`；w01 `DEEP_DIVE_01_pipeline.md:20-46` | 2–3 周；风险中（参数难调） |
| N2 | 动态湖泊“体积填满→合并/排水/吞并” | 04 gen-dynamic-lakes 简化版；只在编辑器/高保真模式启用；配合 rehydro | 04 `gen-dynamic-lakes.lua:171-254` | 1–2 周；风险中 |
| N3 | 分位构图旋钮（山 10%/3%、极地 12.6% 等） | 生成期 find_threshold_f 求阈值并冻结入 WorldGenSpec；仅用于比例目标，不用于运行时 | 26 `26-worldengine:worldengine/generation.py:112-113`、`basic.py:47-85` | 2–3 天；风险低 |
| N4 | 球面/行星模式（后续 DLC） | cube-sphere（face·N²+x·N+y + 朝向表）或 icosphere；拓扑无关邻居接口；不改造方形主模式 | 37 cube-sphere；05 `05-stella-dei:src/utils.zig:28,105`；w01 拓扑无关 | 2–3 周；风险中 |
| N5 | GPU 加速噪声/侵蚀预览（仅视觉/可选）+ CPU 对拍 | GPU 只做可丢弃的预览层；权威生成仍 CPU；整数/定点运算；CPU 参考实现与容差对拍 | 22 CPU/GPU 漂移教训；21 混合接口 fluid.js:595-619 | 2–4 周；风险高 |
| N6 | 调试覆盖层与单点检查器 | 温度/降水/风/雨影/流量/群系/湿度热图与鼠标悬停显示该格生成输入（海拔、距海、上游、风向）；F3 式面板 | 04 地图模式+debug_channels；05 `play.zig:986-1046`；20 粗格场显示模式 | 3–5 天；风险低 |
| N7 | 高度图导入/导出 + 种子分享编码 | PNG 灰度→高程（参考 25/04/03）；WorldGenSpec 可读编码（13 map ID）；导出种子+参数分享串 | 25 `heightmap-generator.ts:463-502`；04 `world-loader.lua:103-415`；13 map_generator.h:43-69 | 3–5 天；风险低 |

---

## 证据锚点汇总

> 格式 project_id:path:line（行号基于各仓库调研 commit；repos/`<id>`/ 下逐条回读核验；37/w01 为报告或 web_refs 行号）。

| # | 锚点 | 符号/内容 |
|---|---|---|
| 1 | `04-songs-of-foss:sote/libsote/world.lua:46` | obj.tile_count = obj.size * obj.size * 30 + 2 |
| 2 | `04-songs-of-foss:sote/libsote/world-generator.lua:171-227` | gen_phase_02 固定阶段顺序 |
| 3 | `04-songs-of-foss:sote/libsote/libsote.lua:16-67` | sote_params 50 项（MajorPlates/Hotspots/evaporationConstant/…） |
| 4 | `04-songs-of-foss:sote/game/entities/world.lua:95` | w.climate_grid_size = 256 |
| 5 | `04-songs-of-foss:sote/game/climate/utils.lua:124-152` | get_tile_lerp_factors 双线性权重 |
| 6 | `04-songs-of-foss:sote/game/climate/utils.lua:168-171` | TEMP_DELTA_PER_KM = 4.3 与温度递减 |
| 7 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:4-12` | 气候常量组（HADLEY_CONTINENTALITY_DIVISOR 等） |
| 8 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:82-115` | 纬向分段基温表 |
| 9 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:117-128` | 基础降水 70 与 ITCZ |
| 10 | `04-songs-of-foss:sote/game/climate/climate-simulation.lua:244-275` | 湿度/风速公式 |
| 11 | `04-songs-of-foss:sote/game/climate/calculate-continentality.lua:105-116` | sigmoid(6lat/90)^6 双向融合 |
| 12 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:51-56` | process_tile_waterflow 入口 |
| 13 | `04-songs-of-foss:sote/libsote/hydrology/calculate-waterflow.lua:290-294` | <6000 才蒸发（大河水不蒸发） |
| 14 | `04-songs-of-foss:sote/libsote/hydrology/gen-dynamic-lakes.lua:171-180` | manage_expansion_and_drainage 水位/体积 |
| 15 | `04-songs-of-foss:sote/libsote/hydrology/gen-rivers.lua:41-44` | construct_start_locations 河口候选 |
| 16 | `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` | 群系循环无 break、覆盖写 t.biome = b |
| 17 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-436` | biomes_load_order（rocky-wasteland 第一） |
| 18 | `04-songs-of-foss:sote/libsote/world.lua:408-410` | 月内温度线性插值 |
| 19 | `04-songs-of-foss:sote/libsote/world.lua:432-438` | true_elevation_for_waterflow |
| 20 | `04-songs-of-foss:sote/libsote/post-tectonic.lua:4-27` | fix_elevation 等高消平 |
| 21 | `04-songs-of-foss:sote/game/entities/world.lua:412-415` | 植被月度弛豫 VEGETATION_GROWTH |
| 22 | `04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:31-59` | love.math.random 未种子化 |
| 23 | `26-worldengine:worldengine/generation.py:218-233` | 100 个子种子与冻结注释 |
| 24 | `26-worldengine:worldengine/generation.py:112-113` | find_threshold_f(e, 0.10/0.03) 分位 |
| 25 | `26-worldengine:worldengine/simulations/temperature.py:90-95` | 温度公式与山线递减 |
| 26 | `26-worldengine:worldengine/simulations/precipitation.py:31-109` | 降水仅用噪声×温度 gamma 曲线（无雨影） |
| 27 | `26-worldengine:worldengine/simulations/erosion.py:21` | RIVER_TH = 0.02 |
| 28 | `26-worldengine:worldengine/simulations/erosion.py:125-135` | river_sources 沿流向累加降雨 |
| 29 | `26-worldengine:worldengine/simulations/hydrology.py:17-34` | droplet 递归雨滴 |
| 30 | `26-worldengine:worldengine/simulations/biome.py:24-36` | Holdridge 7×8 分类分支 |
| 31 | `26-worldengine:worldengine/simulations/irrigation.py:21-29` | radius=10、对数衰减核 |
| 32 | `26-worldengine:worldengine/simulations/humidity.py:15-24` | 湿度 (precip - 3*irrigation)/4 |
| 33 | `26-worldengine:worldengine/simulations/icecap.py:36-44` | 海冰冻结比例/窗口/邻域影响 |
| 34 | `25-fantasy-map-generator:src/model/generation-pipeline.ts:38-85` | 46 步 {id, run} 管线 |
| 35 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:32` | Math.random = Alea(seed) |
| 36 | `25-fantasy-map-generator:src/model/physical/temperature-generator.ts:12-25` | 纬度温度与 6.5℃/km 递减 |
| 37 | `25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:24,44-52` | MAX_PASSABLE_ELEVATION=85、地形雨公式 |
| 38 | `25-fantasy-map-generator:src/model/physical/precipitation-generator.ts:80-90` | 水面增湿/降水倾倒 |
| 39 | `25-fantasy-map-generator:src/model/physical/river-generator.ts:17-19` | MIN_FLUX_TO_FORM_RIVER=30、MIN_NAVIGABLE_FLUX=100 |
| 40 | `25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156,278-280` | biomesMatrix 5×26 与 band 计算 |
| 41 | `02-gaia-maker:src/planet/mod.rs:135-151` | advance 固定 12 阶段（含 update；11 个模块阶段函数；文明能源在前、生态在后） |
| 42 | `02-gaia-maker:src/planet/heat_transfer.rs:57-72` | EBM 热量收支更新式 |
| 43 | `02-gaia-maker:src/planet/water.rs:68-80` | advance_rainfall_calc（水汽 4 次迭代） |
| 44 | `02-gaia-maker:src/planet/biome.rs:194-200` | process_biome_transition 优先级迟滞 |
| 45 | `02-gaia-maker:src/planet/new.rs:100-114` | cycles_before_start 预热循环 |
| 46 | `02-gaia-maker:src/planet/sim.rs:12-13,97` | Sim.rng: SmallRng 不入档 |
| 47 | `02-gaia-maker:assets/planet.params.ron:413` | cycles_before_start: 150 |
| 48 | `16-veloren:world/src/sim/erosion.rs:744-750` | q=0.2 / q_=1.5 / k_da=2.5 侵蚀系数 |
| 49 | `16-veloren:world/src/sim/mod.rs:889-893` | n_steps=(100.0*erosion_quality) |
| 50 | `16-veloren:world/src/config.rs:58-74` | sea_level=140.0、mountain_scale=2048.0、阈值链 |
| 51 | `16-veloren:world/src/sim/mod.rs:2793-2824` | get_biome 阈值链 |
| 52 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2551-2562` | GenerateTerrain 9 步入口 |
| 53 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-968` | GetLocalRandomInt(date, queryOffset, maxValue) |
| 54 | `05-stella-dei:src/simulation/planet.zig:702-714` | computeHeatCapacity（700/4184/2093） |
| 55 | `05-stella-dei:src/simulation/planet.zig:819-822` | 温室近似式（量纲缺陷） |
| 56 | `05-stella-dei:src/simulation/planet.zig:1354-1368` | sendWater SIMD 写 newWaterMass[target]（竞争） |
| 57 | `05-stella-dei:src/utils.zig:28,105` | IcosphereMesh.generate(numSubdivisions) |
| 58 | `w01-gleba-itch:web_refs/w01-gleba-itch/page-12.txt:72-78` | 地转风近似、ITCZ/STHZ/极锋、12 采样、洋流/雨影 |
| 59 | `37-procgen-links:reports/37-procgen-links/REPORT.md:103-110` | 流功率侵蚀 0.05·water^0.8·slope^2、MSLP/温度/科氏风、ΔP=max(0,0.005z−7.6) |
| 60 | `01-ashfolk:src/generation/world-generator.ts:173-182` | generateWorld(seed, options, onProgress, …) 入口 |
| 61 | `01-ashfolk:src/generation/erosion.ts:7-14` | 液滴侵蚀参数（CAPACITY/ED…/HEIGHT_SCALE/MAXIMUM_STEPS） |
| 62 | `01-ashfolk:src/simulation/world/water-recomputation.ts:11,112-116` | QUIET_SECONDS_BEFORE_RECOMPUTE=0.7 与去抖 |
| 63 | `08-dwarfcorp:DwarfCorp/World/Overworld/OverworldGenerator.cs:158-166` | GenerateWorld 起点（两阶段管线） |
| 64 | `13-widelands:src/editor/map_generator.cc:255-266` | generate_random_value_map 中点位移+直方图均衡入口 |
| 65 | `06-rim-rs:crates/rimworld_sim/src/native_mapgen.rs:247-258` | elevation_module Perlin 参数抽取 |
| 66 | `20-powder-toy:src/SimulationConfig.h:10-14` | CELL=4、CELLS=153×96、RES=CELLS*CELL |
| 67 | `20-powder-toy:src/simulation/Air.cpp:260-270` | Air::update_air 粗格气压/风速场 |
| 68 | `21-sandspiel:crate/src/lib.rs:180-195` | tick() 两遍循环入口 |
| 69 | `32-worldbox-mcp:docs/game-api-notes.md:15-30` | MapBox 单例/WorldTile[,]/WorldTile[] |
| 70 | `27-neighborly:reports/27-neighborly/REPORT.md:220` | 无地形/气候/水文/群系/元胞（反例） |

## 覆盖缺口与置信度

- **WorldBox 本体生成算法完全不可见**：32-worldbox-mcp 只有反编译笔记与数据结构（WorldTile.main_type/top_type/Height、TileLibrary 高度/水深带），无板块/噪声/侵蚀/气候细节；只能把「地面/顶层双层 + 高度独立字段 + TileTypeBase 携带 step_action/step_action_chance + zone×64 粗块」当作约束，不可当作算法证据。
- **w01-gleba-itch 闭源**：气候链/导入工作流/地理区域只有作者 devlog 与更新日志（`web_refs/w01-gleba-itch/page-12.txt:72-78` 等），具体方程与参数未知；本报告只用于“设计方向”证据。
- **04 的板块/原始气候在无源码 libSOTE.dll**：sote_params 50 项只能反推其能力边界（板块数量/热点/造山/蒸发/平流/扩散/Hadley 等）；本报告对 04 的板块结论均为“参数级/自述级”，不声称知道其公式。
- **26 的 PyPlatec 内部不可见**：板快运动/俯冲/褶皱公式无法验证；本报告只引用转发接口与后续图层算法。
- **未运行验证**：05 的并行竞争/死锁、01 的 0.7s 全图重算卡顿、26 的 O(N²) 河流源、04 的疑似缺陷（`04-songs-of-foss:sote/game/climate/calculate-grid-elevation.lua:38` 覆盖累加、`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:155-157` 条件错、`04-songs-of-foss:sote/game/world-gen/spawn-tribes.lua:142-143` 字段错位等）均为静态阅读结论，已在正文标“[推断]”或“静态核验未运行”；应优先在原型中复现其一两条以建立信心。
- **部分结论仅来自报告/摘要**：04 的 gen-bedrock-buffer 100 轮、26 的 `erosion.py:377` 打印分支、25 的性能数字、05 的 getNearestPointTo O(N) 等来自 REPORT/DEEP_DIVE；本专题回读了其中关键的源码行（见证据锚点），其余按摘要转引并标注未运行。
- **置信度分级**：生成管线阶段/参数/锚点：高；轻物理气候推荐：高（多项目互证），但“具体参数选谁”是中（需按地图尺度标定）；运行期是否引入连续场：中高（取决于产品定位）；球面/GPU 路线：中；WorldBox 内部机制：低。

## 详实附录索引

- synthesis/themes/01-worldgen-terrain.appendix.md — 附录 A 每格字段注册表完整草案（位表/读写入口/哈希/内存）；附录 B WorldGenSpec 与阶段子种子表；附录 C 气候/水文/侵蚀算法公式与参数对照；附录 D 文档勘误清单（04 群系 first/last、草稿 03 flow_dir 溢出等）；附录 E 源码锚点核验记录（回读行号与所见）；附录 F 各项目 REPORT/ESSENCE/APPENDIX/DEEP_DIVE 引用清单。
- 本专题引用的一手材料：reports/04-songs-of-foss/{REPORT.md,SUMMARY.md,ESSENCE.md,DEEP_DIVE_geology_climate_pipeline_SUMMARY.md}；reports/26-worldengine/{REPORT.md,SUMMARY.md,ESSENCE.md}；reports/25-fantasy-map-generator/{REPORT.md,SUMMARY.md}；reports/02-gaia-maker/{REPORT.md,SUMMARY.md,DEEP_DIVE_climate_civ_engine_SUMMARY.md}；reports/16-veloren/{REPORT.md,SUMMARY.md}；reports/03-worlds/{REPORT.md,SUMMARY.md}；reports/05-stella-dei/{REPORT.md,SUMMARY.md,DEEP_DIVE_climate_grid_simd_SUMMARY.md}；reports/w01-gleba-itch/{REPORT.md,SUMMARY.md,DEEP_DIVE_01_pipeline.md}；reports/37-procgen-links/{REPORT.md,SUMMARY.md}；reports/01-ashfolk/{REPORT.md,SUMMARY.md}；reports/08-dwarfcorp/{REPORT.md,SUMMARY.md}；reports/13-widelands/REPORT.md；reports/06-rim-rs/REPORT.md；reports/20-powder-toy/{REPORT.md,SUMMARY.md}；reports/21-sandspiel/{REPORT.md,SUMMARY.md}；reports/32-worldbox-mcp/REPORT.md；reports/27-neighborly/REPORT.md；synthesis/blueprint/00-baseline-review.md；草稿 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md、04-气候与生态.md。
- 配套决策 Note：synthesis/themes/notes/implemented/architecture/2026-12-17-theme-01-worldgen-terrain.md（write-notes-like-deepseek 格式，verify 通过）。
