# 04-songs-of-foss 精炼摘要

- 项目：Songs of the Eons (v0.3 FOSS / SongsOfFOSS) | 来源：https://github.com/Calandiel/SongsOfFOSS | commit：`4c9f23e`（2025-02-08，浅克隆仅 1 条） | 许可证：MIT（除 emblems/engine/icons/music/data）
- 技术栈：Lua + LÖVE2D 11.5（LuaJIT 2.1）+ FFI 调用预编译 C++ `libSOTE.dll` | 规模：714 文件、322 个 `.lua`、约 67,209 行；核心目录：`sote/libsote`（生成管线）、`sote/game/climate|ecology|economy|ai|raws|world-gen|entities|scenes`、`sote/engine`
- 架构范式：生成期为 FFI SoA 定长数组 + 固定顺序阶段管线（`xxx.run(world)`）；运行期为 Lua 表 OOP + 数据驱动 RAWS 注册表 + 概率式决策链 + 协程分帧；无 ECS、无线程、无网络
- 一句话定位：从零生成约 100 万格球面行星（板块→岩性→气候→水文→冰川→土壤→植被→群系）再在其上跑省份—王国—角色—经济—科技月度模拟的硬核大战略/上帝模拟实验
- 成熟度：实验性半成品（`v0.3.0 (Midgard)`，`sote/main.lua:31`）；README 列出多人/Wiki/动物 POP/地图编辑器/Mac 等已放弃；2024–2025 年主要活动是把世界生成从 C++ 逐步移植回 Lua（`worldgen_12`、`sote/libsote/glaciation/glacial-formation.lua:3`）；无 CI，测试仅 1 个单格水文黄金值

## 五大精华

1. **分层世界生成管线 + FFI SoA**：`wg.states` 状态机（`sote/libsote/world-generator.lua:4-17`）按 `gen_phase_02`（`:171-227`）固定次序调用 `gen-rocks → gen-climate → 初始水体/水流 → 母质+冰川 → 动态湖泊 → 河流 → 火山灰/沙丘/减薄/基岩缓冲/泥沙/冲积质地/冲积土 → recalc_waterflow`；世界数据是约 45 个 `ffi.new("[?]")` 定长数组（`sote/libsote/world.lua:38-111`），格数 `30s²+2`（`:46`，s=183 → 1,004,672）。
2. **256×256 粗格气候管线**：距海 BFS、每经度列南北半球陆地盈余移动 Hadley/ITCZ/地中海带、双向扫描大陆度与雨影（`sigmoid(±6lat/90)^6` 加权）、6 次 5 点平滑、再合成（`sote/game/climate/buffer-tile-data.lua:17-21`、`calculate-saldo-based-zones.lua:9-67`、`calculate-continentality.lua:4-118`、`climate-simulation.lua:4-33/35-275`）；tile 用双线性插值 + 4.3℃/km 递减（`utils.lua:124-196`），月内温度/降水由 1 月与 7 月线性插值（`sote/libsote/world.lua:408-422`）。
3. **按高程降序单趟汇流 + 湖泊/河网**：`post-tectonic.lua:5-27` 消平等高；`heap-sort` 索引排序后单趟做下渗/蒸发（`<6000` 才蒸发、大河水不干，`calculate-waterflow.lua:292`）/按高差分水（`:51-367`）；多轮前沿推进填洼成湖并按“体积填满→合并/排水/吞并”处理（`gen-dynamic-lakes.lua:19-315`）；从河口反向 BFS 建盆地、按分叉计数拆支流、连 `source/drain` 拓扑并识别湿地（`gen-rivers.lua:41-537`）。
4. **生态：植被功能型 + 有序群系表 + 承载力**：四类植被（灌木/草/针叶/阔叶）以基础生长 × 水/养分/光/土层/温度分段乘子得理想丰度（`plant-simulation.lua:38-500`），运行期每月仅 `v += (ideal-v)*0.005`（`sote/game/entities/world.lua:412-415`、`main.lua:96`）；42 个群系按 `biomes_load_order` 第一匹配（`biomes-loader.lua:5-472`、`recalculate-biomes.lua:3-118`）；`diet-breadth-model.lua:65-392` 用生物温度 NPP 推出 8 类觅食资源、饮食广度目标与省承载力。
5. **时间调度**：`ticks_per_hour=120`、`ticks_per_month=86,400`（`sote/game/entities/world.lua:772-773`）；`set_settled_province` 把省份按经度登记到 86,400 个槽（`:137-148`），每 tick 只结算当前槽的省（`:399-579`：植被→就业→建筑→生产→维护→衰减→基建→科研→招募→人口→王国 AI→角色决策）；每 `1/30` 秒推进、单帧最多 1/120 秒、`4^speed` 上限（`sote/game/scenes/game.lua:421-491`）；事件/延迟行动队列与玩家事件挂起（`world.lua:219-392`、`:596-653`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **粗格气候 + 双线性上采样 + 高程递减**（`sote/game/climate/utils.lua:124-196`）— 降低约 15 倍计算量且保留山地垂直带。
- [Must] **按高程降序单趟多流向汇流 + 大流量不蒸发**（`sote/libsote/hydrology/calculate-waterflow.lua:51-367`）— 一次排序解决流向与汇聚顺序；配套消平（`post-tectonic.lua:5-27`）。
- [Must] **经度错峰月结槽 + 帧预算限流**（`sote/game/entities/world.lua:137-148`、`game.lua:421-491`）— 把重负载摊平、弱机自动降速。
- [Must] **群系 = 有序范围表（第一匹配 + 兜底）**（`biomes-loader.lua:429-472`、`recalculate-biomes.lua:3-118`）— 新增群系不改算法。
- [Must/Should] **数据驱动 RAWS 注册表**（`sote/game/raws/raws.lua:5-69`、`entities/raws_manager.lua:1-58`）与 **植被功能型乘子 + 月度弛豫**（`plant-simulation.lua:190-434`）。
- 备选：[Should] **概率门控决策链**（`decide.lua:5-115`）、**[Should] 生成期一次性求解 + 运行期只读**（`sote/game/climate/utils.lua` 与 `world-loader.lua:169-232`）。

## 避坑与不要照抄 Top 3

- **README 与代码不一致**：README 称“不包含原始世界生成器”，实际有 `libSOTE.dll` 与完整 Lua 后处理管线；DLL 仅 Windows 且要求 `VirtualAlloc(0x8000000000, 0x5000002000, MEM_RESERVE, PAGE_EXECUTE_READWRITE)` 固定地址（`sote/libsote/libsote.lua:125-185`）；`d:` 盘 temp 的 CSV 调试覆盖路径硬编码（`world-generator.lua:42-108`）。
- **隐式暂存区与疑似缺陷**：`tmp_bool_1/tmp_float_*` 被各阶段复用为完全不同的语义（`gen-rivers.lua:521-523`、`calculate-waterflow.lua`、`glacial-formation.lua:731-747`），漏清零即污染；静态阅读已见 `calculate-grid-elevation.lua:29/38` 覆盖累加、`calculate-distance-to-sea.lua:84/92` 邻居重复、`calculate-continentality.lua:46` 死分支、`plant-simulation.lua:155-157` 条件写错、`world-loader.lua:296-298` 重复读 ice 图、`spawn-tribes.lua:142-143` 温度/降水字段错位（均未运行验证）。
- **不要照抄的性能陷阱**：`gen-bedrock-buffer.lua:34-90` 的 100 轮全图扩散、`plant-simulation.lua` 在百万 Lua 表上逐格算、`pathfinding.lua:8-19` 线性取最小（`:1` TODO min heap）、`production-and-consumption.lua:64` TODO 改 FFI、`game.lua:2623` 每次刷新整张 1230² 纹理重建；运行期用未种子化 `love.math.random` 且存档不含 RNG 状态与版本号（`bitser.lua` 无迁移）。

## 独特亮点（其他项目没有的）

- 企鹅/岩石/冰川/风成/冲积多源沉积物模型：母质风化（`gen-parent-material.lua:14-104`）→ 冰川两趟过程与四档粉砂保留（`glacial-formation.lua:600-718`）→ 火山灰 35 轮扩散（`gen-volcanic-silt.lua:14-57`）→ 沙丘（`gen-sand-dunes.lua:21-22`）→ 泥沙负荷沿途 5% 沉积与冲积扇（`gen-sediment-load.lua:76-252`、`gen-alluvial-soils.lua:73-251`）；岩性→土壤质地/养分表（`rock-qualities.lua`、`rock-layers.lua`）。
- `open-issues.lua` 三件套 + `use_original`/`align_rng` 对拍式移植（`sote/libsote/*/open-issues.lua`、`glacial-formation.lua:26`、`:739-742`）。
- PNG 世界导入/导出协议（`world-loader.lua:103-415`、`libsote/world-loader.lua:261-…`）、调试热图通道（`libsote/world.lua:12-36`）、F9/F12 热重载与 lovebird 8000 端口控制台。
- 自研 bitser：单字节类型标签 + 共享引用 `seen` + 回调队列迭代展开 + 协程分帧（`sote/engine/bitser.lua:155-440`、`:544-745`、`:962-1008`）。
- 立方球网格 + 着色器地图模式体系：44 个地图模式（`map-modes.lua:18-…`），CPU 写 `tile.real_r/g/b` 颜色缓存、GPU 做 3×2 图集采样/平滑/噪声混合（`planet-shader.lua:48-184`、`game.lua:2332-2694`）；经度错峰月度槽也是有趣设计。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 环境模拟按“粗格气候 → 高程排序汇流 → 湖泊/河网 → 土壤/植被 → 群系”管线生成期一次性求解并缓存，运行期只做 O(1) 采样与缓慢弛豫。
- 大世界用 TypedArray/FFI SoA + 整数索引排序 + 复用缓冲，避免每格建对象；同时为每个阶段准备“固定种子 + 阶段热图 + 耗时”。
- 把区块/省份的周期结算按空间分桶摊到 tick，并加帧时间预算；玩家事件用“挂起模拟 + 弹窗选择”。
- 群系、事件、决策、建筑、种族全部做成有序数据表 + 注册表，加载顺序即优先级；数值调参不碰主循环。
- 存档必须带版本号/迁移与 RNG 状态（SotE 的 bitser 结构可抄，缺的正是这两点）；确定性对回放与多端一致至关重要。

## 局限与未验证项

- `libSOTE.dll` 无源码：板块构造、板块运动、火山热点、初始地形与原始气候求解只能从 `sote_params` 50 项参数（`sote/libsote/libsote.lua:16-67`）与输出字段反推，无法给出公式。
- 未通读：经济 `production-and-consumption.lua` 后约 1,100 行、`society/*`、`raws/events|decisions` 大部分条目、`inspectors/widgets`、`ui.lua`、`planet-shader.lua` 200 行以后、`cpml/*`；两张 `drawio` 流程图未解码。
- 疑似缺陷与性能数字均为静态阅读/估算，未运行游戏验证；仓库无基准输出与 CI；提交史仅 1 条。
- README 声称的 Harmony 式 mod、资源/科技 mod、多人校验/失步检测、洋流实现均未在 Lua 代码中找到。

## 关键源码路径

- `sote/libsote/world-generator.lua:171-227` — phase_02 完整阶段顺序
- `sote/libsote/world.lua:38-111` — SoA 数组分配；`:408-422` 双月插值；`:432-438` 有效高程
- `sote/libsote/libsote.lua:16-67` — 原版 50 项世界生成参数
- `sote/game/climate/climate-simulation.lua:35-275` — 气候合成公式与常量
- `sote/game/climate/calculate-continentality.lua:4-118` — 双向扫描大陆度/雨影
- `sote/game/climate/utils.lua:124-196` — 双线性采样 + 4.3℃/km
- `sote/libsote/hydrology/calculate-waterflow.lua:51-367` — 单格水量平衡
- `sote/libsote/hydrology/gen-dynamic-lakes.lua:171-254` — 湖泊蓄水/溢流/合并
- `sote/libsote/hydrology/gen-rivers.lua:41-109`、`:353-515` — 盆地/拓扑/湿地
- `sote/libsote/glaciation/glacial-formation.lua:600-718` — 冰川两趟与粉砂保留
- `sote/game/ecology/plant-simulation.lua:38-500` — 四类植被功能型
- `sote/game/ecology/recalculate-biomes.lua:3-118`、`sote/game/raws/biomes-loader.lua:429-472` — 群系匹配
- `sote/game/economy/diet-breadth-model.lua:79-148`、`:261-392` — NPP 与饮食广度模型
- `sote/game/entities/world.lua:368-689`、`:137-148`、`:772-773` — tick 流程/错峰槽/时间常量
- `sote/game/scenes/game.lua:421-491`、`:2332-2694` — 帧预算与地图刷新
- `sote/game/ai/decide.lua:5-115`、`sote/game/ai/events.lua:4-18` — 概率决策链与自动事件
- `sote/engine/bitser.lua:155-440`、`:544-745`、`:962-1008` — 序列化与类注册
- `sote/game/raws/raws.lua:5-69` — 数据加载顺序

## 置信度与推荐精读指数

- 置信度：高（环境生成与调度部分逐文件通读约 64 个核心文件并复核行号；仅 DLL 内部、部分玩法/UI/着色器后段未读） | 精读指数：★★★★★（环境模拟与百万格工程部分极值得精读；玩法/UI 层一般） | 原文报告：`reports/04-songs-of-foss/REPORT.md`（约 2.19 万中文字；另有 `APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/` 6 篇）
