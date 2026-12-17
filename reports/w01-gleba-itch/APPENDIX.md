# APPENDIX — w01-gleba-itch（API / 规则 / 对象模型速查表 + 证据锚点索引）

> 本附录固化可复用的速查信息。所有锚点位于 `web_refs/w01-gleba-itch/`，格式 `文件:行号`。`[自述]`=作者或页面原文；`[推断]`=本文外推；`[玩家]`=玩家社区报告。Gleba 闭源，以下"API"均指**页面公开暴露给用户/模组的接口与数据对象**，不是源码符号。

## A. 公开 Lua / 模组 API 速查

| API/能力 | 语义 | 引入版本 / 锚点 | 备注 |
|---|---|---|---|
| 独立脚本 mod | "make a mod and have Gleba load it as a separate script" | v0.3.0，`page-11.txt:86` | 脚本语言[推断]为 Lua（同页上下文的 modding 路线） |
| 自定义地图模式 | "new exposed functions to create custom mapmodes with Lua" | v0.3.2，`page-9.txt:38` | 只知存在创建函数，函数名未公开 |
| `game.topo` | "lua bindings for tile neighbors and latlon" | v0.3.3，`page-8.txt:32` | 即 tile 邻居集合 + 经纬度；拓扑无关接口的最小暴露形式 |
| 土壤渗透率 | "Exposed lua bindings for soil permeability" | v0.3.3，`page-8.txt:34` | 与含水层生成同源字段（`page-9.txt:28`） |
| 气候数据 | "exposed climate data in the UI and the modding API" | v0.3.4，`page-7.txt:32` | 字段未穷举；地图模式可见平均/1 月/7 月的温度、降水、湿度（`page-8.txt:38`） |
| 选项屏幕可模组化 | "Setting it up in a moddable way took some time" | v0.1.1，`page-13.txt:32` | 占位实现，后续扩展 |
| defines 兼容 | 旧版 define 自动用默认值补全缺失特性 | v0.3.3，`page-8.txt:28,36` | 见 §C |

**推断的 API 形态**（非页面原文）：

```lua
-- [推断] 根据 page-8.txt:32-34、page-9.txt:38 的语义拼出的最小形态
local n    = game.topo.neighbors(tile)      -- tile 邻居列表
local ll   = game.topo.latlon(tile)         -- { lat, lon }
local perm = game.soil.permeability(tile)   -- 0..1 [推断]
game.register_mapmode("my_mode", function(tile)
  return { r, g, b }                        -- 返回颜色 [推断]
end)
```

## B. 世界生成数据对象 / 字段速查（页面可证）

| 对象 | 字段/语义 | 证据 |
|---|---|---|
| define | 含某世界全部生成设置；有 `plate_count`；可带 `seed`（玩家用文本编辑器添加） | `thread-12.body.txt:12` |
| 板块 (plate) | 类型：Continental / Oceanic / Either（v0.1.2 全 Continental，v0.1.3 起全 Either）；运动方向：黑(0,0,0)点→白(255,255,255)点，速度∝两点距离（相对其他点对） | `thread-12.body.txt:12,16-17`；`thread-15.body.txt:15-17` |
| 地壳图 (crustmap) | 白=大陆地壳，黑=大洋地壳；不含火山岛弧/热点岛；可含大陆架 | `thread-15.body.txt:5-8` |
| 板块图 (platemap) | 每板块唯一颜色，边界无抗锯齿/平滑；每颜色梯度像素会被当作独立小板块 | `thread-15.body.txt:10-14` |
| 高度图 (heightmap) | 16 bit `.tiff`（气候生成用）；等距圆柱风格（示例 GEBCO 5400×2700） | `page-12.txt:42,62`；`thread-17.body.txt:6` |
| 气候数据 | 12 采样/年；温度、降水、湿度（平均/1 月/7 月地图模式）；风矢量（动画，不可导出方向）；洋流矢量（动画）；ITCZ（7 月红/1 月蓝）；STHZ；极锋 | `page-11.txt:42`；`page-8.txt:38`；`page-12.txt:66-76`；`thread-16.body.txt:6` |
| 气候带 | 柯本式符号（提到 Dw*）；按季节风+洋流分类 | `page-6.txt:28`；`page-12.txt:78` |
| 全球温度异常 | 作用于温度而非湿度 | `page-14.txt:38` |
| 土壤 | texture、depth、richness（肥力/养分）、permeability（渗透率）；母质/基岩 | `thread-01.body.txt:88`；`page-8.txt:34` |
| 基岩/岩石 | 岩石分类（含碎屑沉积岩）；bedrock porosity（孔隙度） | `page-1.txt:42`；`page-7.txt:30`；`page-9.txt:28` |
| 含水层 | depth、thickness = f(基岩孔隙度, 水流, 土壤渗透率, …) | `page-9.txt:28` |
| 湖泊 | 类型：甜水 / 咸水；成因：河流内陆终止 / 冰川侵蚀 / 局部地形；内流湖有 seepage | `page-11.txt:58`；`page-10.txt:32-34` |
| 海冰 | 接地（grounded）/ 非接地（not grounded） | `page-5.txt:38` |
| 珊瑚礁 | 浅水 + 温度允许；大型礁体含小岛；小礁留给 subtile/upscaling | `page-9.txt:30`；`thread-10.body.txt:6-7` |
| 植被 | 草、灌木、针叶、阔叶；基于植物的生物群系；稀树草原为独立修复项 | `page-1.txt:46`；`page-5.txt:36` |
| 农业潜力分区 | 可驯化野生植物（绿）、特别适合农耕（亮浅绿）、已农耕/新石器革命（黄）、难耕作（红） | `page-11.txt:80-84` |
| 地理区域 | geographical regions / areas：地质、高程剖面、生物群系、土壤条件的相似子集；河流自成一类；未来→de jure province | `page-11.txt:76-78` |
| 国家/政体 | states and polities；Political 地图模式（v0.3.5 起步） | `page-6.txt:32` |
| 地图模式清单 | 风、洋流、ITCZ、STHZ、极锋、平均/1 月/7 月温度/降水/湿度、内流盆地、真彩色、Debug color、Political、卫星视图；可排序；可 Lua 自定义 | `page-12.txt:62-76`；`page-8.txt:38`；`page-10.txt:32`；`page-11.txt:60`；`page-6.txt:32`；`page-1.txt:54` |

## C. 规则与数值速查（页面可证）

| 规则/数值 | 值 | 锚点 |
|---|---|---|
| 气候年内采样 | 12 次/年（v0.3.0 前为 2） | `page-11.txt:42,68` |
| 边界特征宽度 | v0.0.1f 削薄约 30% | `page-14.txt:32` |
| 行星半径上限（作者猜测） | 约地球 1.25–1.5 倍（未测试），下限计划约火星 | `thread-09.body.txt:6-7` |
| 起始年份 | 约公元前 2000 年 | `page-11.txt:82` |
| 玩家数 | 1–32（本地/服务器/Ad-hoc） | `page-1.txt:102-104` |
| 世界尺度 | 1:1 地球尺度（长期目标）；3D 渲染器支持地球大小行星真实比例 | `page-15.txt:38`；`page-1.txt:52` |
| 安装包 | v0.3.6：Linux 215 MB / Windows 232 MB | `page-1.txt:112-116` |
| 默认导出目录（Win） | `%APPDATA%\godot\app_userdata\gleba\user_data\cache` | `thread-02.body.txt:7-10` |
| 导出投影 | 等距圆柱（默认）+ Lambert 方位等积 + Hammer（v0.1.1） | `page-13.txt:34` |
| 导出方式 | v0.1.1 起弹文件对话框；Shift+点击保留旧默认路径 | `page-13.txt:36` |
| 时间单位 | 3D 视图滚轮调移动速度、Shift 加速；气候动画为年内 12 帧 | `page-1.txt:70-72`；`page-12.txt:70` |
| 起始板块类型 | v0.1.2 Continental → v0.1.3 起 Either | `thread-12.body.txt:16-17` |
| 引入版本 | 见 `DEEP_DIVE_02_version_history.md` 版本总表 | `page-2.rss`、`page-5..15.txt` |

## D. 关键引文（原文，便于直接引用）

1. "Gleba uses the geostrophic wind approximation to restate the problem of wind prediction in the language of predicting movements of high and low pressure areas, rather than solving the full set of navier stokes equations."（`page-12.txt:72`）
2. "Climate zones are now also calculated based on these seasonal wind and ocean current patterns, without needing to rely on more naive, latitude based detection filters that are used by Songs of the Eons and earlier patches of Gleba."（`page-12.txt:78`）
3. "In this context, world topology is just the shape of the graph of tiles and their neighborhoods. Basically, my algorithms work more or less the same regardless of whether tiles are hexagons with 6 neighbors each, squares with 4 neighbors, squares with 8 neighbors, an irregular voronoi graph, or something even more exotic."（`thread-13.body.txt:26-27`）
4. "There's basically three, mutually exclusive workflows here: don't import any maps... import a crustmap and/or platemap... import a heightmap and get only climate data..."（`thread-17.body.txt:29-32`）
5. "The models are highly tuned to a specific set of parameters - this is what makes them fast."（`thread-09.body.txt:6`）
6. "If you're familiar with my previous work on Songs of the Eons, you probably know what to expect (but this time better, faster, and not nearly as crash prone)."（`page-15.txt:32`）
7. "Environmental possibilism (rather than environmental determinism) is a crucial part of Gleba's overall design."（`thread-08.body.txt:64`）
8. "Note how rivers are regions / areas of their own - this was done intentionally to, in the future, encourage country borders to settle on major rivers."（`page-11.txt:78`）
9. "It's written in Lua and includes the game part of the project, notably not including the original world generator."（`sote-readme.md:5`）
10. "Since SotE ceased active development, one of SotE's developers, Calandiel, started working on a successor project of their own."（`sote-page.txt:20`）

## E. 证据锚点索引（≥15 条；按主题）

| # | 锚点 | 主题 | 一句话 |
|---|---|---|---|
| 1 | `page-1.txt:30-58` | 功能总览 | 13 条 Current features（板块/水文/气候/恒星系/导入/岩浆冷却/参数/植被/湖泊/冰川/3D/卫星/网络） |
| 2 | `page-15.txt:30-44` | 设计目标 | 三层愿景、Pixel 级设备目标、免费承诺、与 SotE 关系 |
| 3 | `page-15.txt:48-68` | 设计动机 | Season Unending 例子；"对话需要上下文"假设；deep simulation 的理由 |
| 4 | `page-12.txt:62-78` | 气候重写 | ExoPlaSim 对比、地转风、ITCZ/STHZ/PF、放弃纬度过滤 |
| 5 | `page-11.txt:32-86` | v0.3.0 全表 | 太阳系、雨影、12 采样、UI、文本输入、地理区域、文明雏形、mod 支持 |
| 6 | `page-11.txt:58` | 湖泊 | 湖泊成因与甜/咸水分类 |
| 7 | `page-11.txt:76-84` | 分区与农业 | regions/areas、河流独立、Debug color 农业分区 |
| 8 | `page-13.txt:30-38` | 导入/投影/性能 | 板块运动导入、投影、subtile 内存优化、upscaling 未合入 |
| 9 | `page-9.txt:28-40` | 水文+社区 API | 含水层、珊瑚礁、青藏高原、Lua 地图模式 |
| 10 | `page-8.txt:28-40` | 兼容+API+侵蚀 | define 默认值、`game.topo`、土壤渗透率、热侵蚀修复 |
| 11 | `page-10.txt:30-36` | 内流/极地 | 非拉丁用户名、内流盆地、渗漏、南北极海陆开关 |
| 12 | `page-14.txt:30-42` | 早期地形 | Himalayan 造山带、边界薄 30%、温度异常修正 |
| 13 | `page-5.txt:32-42` | 最新补丁与 0.4 | v0.3.6 变更 + 转向资源生成/社会模拟 |
| 14 | `page-6.txt:26-32` | 风带修复与政体 | India/Canada/China 不再过干、暂失 Dw*、Political 模式 |
| 15 | `page-7.txt:28-36` | LIP/岩石/气候 API | 大岩浆省、碎屑沉积岩、气候数据暴露、glibc 修复 |
| 16 | `thread-13.body.txt:16-27` | 架构/时间线 | 1.5 月模拟 + 1.5 月 3D；拓扑无关算法定义 |
| 17 | `thread-15.body.txt:5-22` | 导入教程 | crustmap/platemap 格式、运动矢量、常见坑 |
| 18 | `thread-17.body.txt:17-32` | 工作流 | 三图互斥、heightmap 只出气候、随机占位 |
| 19 | `thread-09.body.txt:6-7` | 尺度上限 | 调参换速度、1.25–1.5 地球半径、下限火星 |
| 20 | `thread-12.body.txt:4-28` | 版本对照 | 0.1.2→0.3.2 玩家对照；define 兼容与 `plate_count` |
| 21 | `thread-11.body.txt:3-10` | 气候缺陷 | ITCZ/STHZ 与高原交互；作者确认 |
| 22 | `thread-08.body.txt:8-64` | 参考书目 | Demography/Economics/Geology/Climate；环境可能论 |
| 23 | `thread-07.body.txt:6` | 闭源 | 不开源、保留 Steam 商业化、无时间管理开源 |
| 24 | `thread-01.body.txt:86-88` | heightmap 限制 | v0.3 起 heightmap 世界只生成气候；缺基岩/土壤数据 |
| 25 | `thread-10.body.txt:4-7` | 珊瑚礁 | 浅暖水、大型礁体、subtile/upscaling 分工 |
| 26 | `thread-04.body.txt:12`；`thread-06.body.txt:6` | 参数限制 | 恒星参数不可调；温度异常后续提供 |
| 27 | `thread-05.body.txt:3-9` | 小半径 bug | 风/流粒子 3D 贴合错位，v0.3.1 修复 |
| 28 | `thread-16.body.txt:6`；`thread-20.body.txt:3` | 导出限制 | 方向不可导出；subtile/region 导出纯紫图 |
| 29 | `page-2.rss` | 时间线 | 11 篇 devlog 的 pubDate 与摘要 |
| 30 | `sote-page.txt:20,44-62` | 前作对照 | SotE 停止开发 + 0.2 特性 |
| 31 | `sote-readme.md:5,33-39,83,149` | FOSS 边界 | 不含世界生成器；废弃特性；静态洋流；0.5 才移植 C++ worldgen |
| 32 | `profile.txt:4` | 作者背景 | "author of Gleba and Songs of the Eons... since 2015" |
| 33 | `gh-search.json` | 仓库检索 | total_count=0，Gleba 无公开仓库 |
| 34 | `thread-18.body.txt:6` | 随机性 | 分离大陆靠随机；crust clustering 滑块 |
| 35 | `thread-19.body.txt:6-7` | 三图齐给 | 仅 heightmap 时只有气候正确 |
| 36 | `thread-14.body.txt:6` | SotE 植被 | SotE 5000 年植被→全球森林；Gleba 结果不同 |

## F. 版本速查表（详见 `DEEP_DIVE_02_version_history.md`）

| 版本 | 日期 | 一句话主题 |
|---|---|---|
| v0.0.1 | 2025-11-29 | 首发；愿景与设计目标 |
| v0.0.1f | 2025-11-30 | 造山带改进、边界薄 30%、温度异常作用于温度 |
| v0.1.1 | 2025-12-21 | 板块运动导入、投影、subtile 内存优化、upscaling 起步 |
| v0.1.2 / v0.1.3 | 2025-12 ～ 2026-02（无日志，玩家证） | 板块类型由 Continental 改 Either |
| v0.2.0 / v0.2.1 | 2026-02 ～ 2026-03（无日志，玩家证） | `plate_count` 变更；世界形状趋稳 |
| Devlog #3 大版本 | 2026-03-08 | 气候模型完全重写（风/洋流/地转风）、地幔上涌、crust warping、球形渲染器 |
| v0.3.0 | 2026-06-28 | 湖泊、恒星系、雨影、12 采样、UI 大改、地理区域、文明雏形、脚本 mod |
| v0.3.1 | 2026-07-03 | 非拉丁用户名修复、内流盆地、渗漏、极地海陆开关 |
| v0.3.2 | 2026-07-05 | 含水层、珊瑚礁、青藏高原+滑块、Lua 地图模式 |
| v0.3.3 | 2026-07-06 | define 兼容、`game.topo`、土壤渗透率、月度地图模式、热侵蚀修复 |
| v0.3.4 | 2026-07-19 | LIP、碎屑沉积岩、气候数据 API、再平衡、glibc 修复 |
| v0.3.5 | 2026-08-09 | 风带修复（暂失 Dw*）、大气开关、政体/Political 起步 |
| v0.3.6 | 2026-09-02 | platemap 加载、造山带/裂谷/LIP 外观、稀树草原、海冰拆分、火山岛链；0.4 前最后一补 |

## H. 术语表（页面/作者用语 → 中文解释）

| 术语 | 页面原意 | 中文解释与证据 |
|---|---|---|
| define | "a file that contains all generation setting for a particular world" | 世界定义文件，保存某个世界的全部生成设置（含 `plate_count`、种子等），可跨版本加载（`thread-12.body.txt:12`） |
| crustmap | 黑白图，白=大陆地壳，黑=大洋地壳 | 地壳引导图，表示大陆地壳分布而非海岸线，可含大陆架但不应含火山岛弧（`thread-15.body.txt:5-8`） |
| platemap | 每板块唯一颜色的图像 | 板块引导图，要求像素级锐利边界；每板块可放黑白两点指定运动方向（`thread-15.body.txt:10-17`） |
| LGM | "last glacial maximum" | 末次冰盛期；"sea level increase since LGM"是可调参数（`thread-15.body.txt:8`） |
| orogeny | 造山作用/造山带 | 板块碰撞产生的地形隆起；Gleba 有 Himalayan 型（高原不贯穿）与 Tibetan 型（边缘陡、频率滑块）（`page-14.txt:30`、`page-9.txt:32-34`） |
| superswell | "a large plume of hot magma pushing it from below" | 地幔上涌，用于生成非洲式大陆尺度隆起（`page-12.txt:80`） |
| crust warping | 地壳扭曲 | 调整陆块形状的机制，高滑块时更少"blobby"大陆（`page-12.txt:82`） |
| LIP | large igneous provinces | 大岩浆省，v0.3.4 加入、v0.3.6 改进外观（`page-7.txt:28`、`page-5.txt:34`） |
| hotspot | 热点 | 板块内部岩浆活动点；导入教程称 crustmap 不应包含 hotspot island（`thread-15.body.txt:7`） |
| ITCZ | intertropical convergence zone | 赤道辐合带，有 7 月/1 月对照地图模式，年内迁移影响降水（`page-12.txt:74`） |
| STHZ | subtropical high pressure zone | 副热带高压带，有独立地图模式，用于计算高压区（`page-12.txt:76`） |
| PF | polar front | 极锋，有独立地图模式，用于计算低压区（`page-12.txt:76`） |
| geostrophic wind approximation | 地转风近似 | 以气压场推风场，替代完整 Navier-Stokes 求解（`page-12.txt:72`） |
| rain shadow | 雨影 | 地形抬升导致背风侧少雨，v0.3.0 实现（`page-11.txt:40,68`） |
| endorheic basin | 内流盆地 | 河流不流入海的封闭流域，有独立地图模式与湖渗漏模拟（`page-10.txt:32-34`） |
| aquifer | 含水层 | 地下含水层，深度/厚度基于基岩孔隙度、水流、土壤渗透率（`page-9.txt:28`） |
| subtile | 子 tile | 比 tile 更细的局部网格，用于小尺度海岸礁等特征与世界放大（`thread-10.body.txt:7`、`page-13.txt:38`） |
| world upscaling | 世界放大 | 将世界提升到更高分辨率的功能，v0.1.1 开始、长期未合入（`page-13.txt:38`） |
| de jure province | 法理省份 | 政治/行政意义上的省份；Gleba 计划以 geographic regions/areas 生成（`page-11.txt:76`） |
| geographic region / area | 相对相似条件的子集 | 按地质、高程剖面、生物群系、土壤条件等聚类的地理分区，河流自成一类（`page-11.txt:76-78`） |
| Dw* climate | 柯本气候符号 | 温带冬季干燥型气候；v0.3.5 修风带后暂失，作者承诺恢复（`page-6.txt:28`） |
| typo "dvelopment" | — | 主页描述原文拼写，非本报告错误（`page-1.txt:22`） |

## I. 自研引擎落地伪代码（基于页面自述的 `[推断]` 实现建议）

```python
# [推断] 1) 拓扑无关 tile 图接口（对应 thread-13.body.txt:26-27、page-8.txt:32）
class TileGraph:
    def neighbors(self, t): ...      # 六边形 6 邻 / 方形 4 或 8 邻 / Voronoi 任意度
    def latlon(self, t): ...         # (lat_deg, lon_deg)，供导入图采样与风带计算

# [推断] 2) 12 采样/年的地转风气候链（对应 page-12.txt:72-78、page-11.txt:68）
def climate(world, g: TileGraph, samples=12):
    for m in range(samples):                       # 一年 12 个时间片
        itcz  = itcz_latitude(m, world.obliquity)  # 季节迁移
        sthz  = sthz_latitude(m)
        pf    = polar_front_latitude(m)
        P     = pressure_field(world.elev, itcz, sthz, pf)   # 高低压区
        wind  = geostrophic_wind(P, g)                       # 地转风近似
        ocean = ocean_currents(wind, world.mask, g)          # 风生/温盐环流
        moisture = advect_moisture(wind, ocean, g)
        rain  = orographic_rain(moisture, world.elev, g)     # 含雨影
        temp  = insolation(m) - lapse(world.elev) + ocean_heat(ocean)
        world.climate[m] = ClimateSample(temp, rain, humidity=rain)
    world.climate_zones = classify_by_seasonal_wind_ocean(world.climate)  # 不用纬度过滤

# [推断] 3) 导入工作流选择（对应 thread-17.body.txt:29-32）
def run_worldgen(params):
    mode = params.import_mode          # "random" | "crust_plate" | "heightmap"
    if mode == "random":
        return full_pipeline(params)
    if mode == "crust_plate":
        plates = load_platemap(params.platemap); crust = load_crustmap(params.crustmap)
        return full_pipeline(params, plates=plates, crust=crust)
    if mode == "heightmap":
        w = World(elev=load_tiff16(params.heightmap))
        w.climate = climate(w, w.graph)          # 仅气候；其余字段随机占位
        w.biome = None; w.soil = None; w.resources = None
        return w
```

## J. 自研落地前的检查清单（Checklist）

1. 世界定义文件是否带 schema 版本号？旧版读取时是否用默认值补全缺失字段而不是崩溃？（对应 `page-8.txt:28,36`、`thread-12.body.txt:12`）
2. 导入界面是否把"随机 / 地壳板块 / 高度图"做成互斥三选一？高度图模式是否显式提示"仅气候"并禁用另两个入口？（对应 `thread-17.body.txt:17-18,28-32`）
3. 导入图像是否在加载时检测抗锯齿/颜色梯度并给出可读报错？（对应 `thread-15.body.txt:14`）
4. 气候采样是否为 12 次/年以上？是否以真实地球为对照集回归（印度/加拿大/中国、Dw*）？（对应 `page-11.txt:68`、`page-6.txt:28`）
5. 全球温度异常是否只作用于温度、不污染湿度？（对应 `page-14.txt:38`）
6. 侵蚀是否区分水力侵蚀与热侵蚀，并对海岸线设衰减？（对应 `page-8.txt:40`）
7. 河流是否被作为独立分区对象，供国界/区域边界使用？（对应 `page-11.txt:78`）
8. 潜在可耕性与已开发农耕是否分层存储？文明落点是否只作概率而非硬约束？（对应 `page-11.txt:80-84`、`thread-08.body.txt:64`）
9. 模组 API 是否只读暴露 tile 邻域、经纬度、土壤/气候字段，并允许注册地图模式？（对应 `page-8.txt:32-34`、`page-9.txt:38`、`page-7.txt:32`）
10. 是否支持非拉丁字符路径/用户名与旧 glibc Linux？（对应 `page-10.txt:30`、`page-7.txt:36`）

## G. 未验证项与缺口清单

1. **无源码**：所有算法细节（地转风方程、洋流模型、侵蚀/湖泊求解、区域聚类、行星吸积、岩浆冷却）只能停留在作者自述；无函数名/参数名/复杂度/迭代次数。
2. **推断未证实**：Godot+Rust 的具体分工与绑定方式；define 文件格式；`game.topo` 的完整方法集；subtile 与 world upscaling 的算法；气候数据的存储布局。
3. **图片未识读**：19 张主页截图、12 张 DevLog #4 配图、DevLog #3 的 4 张示意图均无 alt 文本，仅能从文字说明转述。
4. **未抓取到的外部来源**：Reddit r/gleba、Mastodon @calandiel、SotE Miraheze Wiki（均 403/登录墙）；Bilibili 第三方视频（JS 页、非官方）。
5. **社区数据为玩家报告**：thread-12（版本对照）、thread-11（气候误差）、thread-20（导出失败）、thread-05（小半径 bug）等，作者仅部分确认。
6. **版本号断档**：v0.1.2–v0.2.1 无 devlog；Devlog #3 的版本号归属只能从后续 DevLog #4 与补丁推断（见 `DEEP_DIVE_02_version_history.md` 注）。
7. **作者主观评价**：对 SotE/ClimaSim 气候、对"grand histories"书籍的评论属作者观点，不应作为事实引用。
8. **时效**：抓取 2026-12-17；作者称 0.4 将聚焦资源生成与社会模拟，截至抓取日无 0.4 发布；若后续有 0.4 日志需更新本报告。
