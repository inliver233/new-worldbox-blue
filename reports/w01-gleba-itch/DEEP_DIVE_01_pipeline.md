# 专题深访 01：Gleba 世界生成管线逐段拆解（证据版）

> 目的：把散落在 11 篇 devlog、20 个社区主题与作者书目贴里的管线信息按"阶段 → 已知 → 证据锚点 → 未知/推断"整理，供自研引擎逐段对照。所有锚点位于 `web_refs/w01-gleba-itch/`。`[自述]` = 作者/页面原文；`[推断]` = 本文外推；`[玩家]` = 玩家社区报告。

## 阶段 0：恒星系与行星参数

| 项 | 内容 | 锚点 |
|---|---|---|
| 生成方式 | 吸积模拟，灵感来自 Nice 模型；生成完整恒星系，含卫星、气体巨行星、岩质行星（有/无大气） | `page-11.txt:38,62-66` |
| 行星半径 | 模型针对特定参数调优，超出范围会失真；作者猜测上限约 1.25–1.5 倍地球半径但未测；计划把下限锁到约火星大小 | `thread-09.body.txt:6-7` |
| 恒星/轨道 | 目前不可调（辐照度、光度、距离、转轴倾角）；作者称气候参数"rudimentary"，计划以后有限开放 | `thread-04.body.txt:5-6,12` |
| 全球温度异常 | v0.0.1f 修复为作用于温度而非湿度；2026-04 承诺"下个更新"提供，随后版本可见相关再平衡 | `page-14.txt:38`；`thread-06.body.txt:6`；`page-7.txt:34` |
| 极地海陆 | 可设置南北极是陆地还是海洋 | `page-10.txt:36` |
| 初始时间 | 游戏默认起始年份约公元前 2000 年 | `page-11.txt:82` |

**未知**：吸积模拟的具体方程、行星数量/轨道参数是否可编辑、恒星类型对气候的影响方式（v0.3.5 的"Political"之外是否已有 star types 页面无证据；`page-8.txt:111` 的玩家评论提到"STAR TYPES?"只是玩家猜测）。

## 阶段 1：板块构造（Plates & Crust）

**已知流程**（由导入教程与更新日志拼合）：

1. **地壳图（crustmap）**：白=大陆地壳、黑=大洋地壳；代表"continental crust"而非海岸线；不应画火山岛弧/热点岛；应包含浅海大陆架；降低"sea level increase since LGM"可让海岸线更贴合（`thread-15.body.txt:7-8`）。
2. **板块图（platemap）**：每板块唯一颜色；边界必须像素级锐利、无抗锯齿，否则每个颜色梯度像素会被当作独立小板块（`thread-15.body.txt:7-8`）。
3. **运动矢量**：板块上放黑(0,0,0)、白(255,255,255)两点，板块由黑向白运动；点大小无关紧要但要被单一板块完全包围；每板块至多一对；两点宜近（避开球面曲率）；速度由两点距离"relative to all other distances between dots"决定（`thread-15.body.txt:15-17`；`page-13.txt:30`）。
4. **边界类型判定**：只在边界"immediate vicinity"内检查（如大陆碰撞），所以 crust 边界要与 plate 边界对齐（`thread-15.body.txt:22`）。
5. **随机模式**：不导入时随机生成，存在"crust clustering"滑块，降低它可得到更多分离大陆（`thread-18.body.txt:6`）；板块类型有 Continental / Oceanic / Either（`thread-12.body.txt:12`；`thread-15.body.txt:8`）。

**边界特征**（跨版本累积）：

| 特征 | 引入/修改版本 | 锚点 |
|---|---|---|
| Himalayan 型造山带（高原不再贯穿整条造山带） | v0.0.1f | `page-14.txt:30` |
| 边界特征整体变薄约 30%；地形"less like a fractal" | v0.0.1f | `page-14.txt:32-34` |
| 山脉形状修改、侵蚀系数重调 | v0.1.1 | `page-13.txt:38` |
| 发散边界山脉 bug 修复 | v0.3.0 | `page-12.txt:50` |
| 地幔上涌（mantle superswells） | v0.3.0 | `page-12.txt:38,80` |
| 地壳扭曲重做（高滑块时更少"blobby"大陆） | v0.3.0 | `page-12.txt:40,82` |
| 青藏高原式高原（边缘更陡）+ 频率滑块 + 高海拔高频细节 | v0.3.2 | `page-9.txt:32-36` |
| 火山岛链略微缩小 | v0.3.2 | `page-9.txt:40` |
| 大岩浆省（LIP） | v0.3.4 | `page-7.txt:28` |
| 造山带/裂谷/LIP 外观统一改进；火山岛链修复 | v0.3.6 | `page-5.txt:34,40` |

**岩浆冷却与岩石**：主页称"in depth model of magma cooling that allows for intricate bedrock formations, with detailed rock classifications"（`page-1.txt:42`）；v0.3.4 修复碎屑沉积岩相对稀少的问题（`page-7.txt:30`）；含水层深度/厚度依赖"bedrock porosity"（`page-9.txt:28`）。[推断] 岩浆冷却产出基岩类型/孔隙度，进而驱动含水层、土壤母质与资源（0.4 计划）。

**未知**：板块速度单位、边界力/挠曲均衡是否显式求解（教程暗示"flexural forces of the collision"由 Gleba 自行处理，`thread-15.body.txt:22`）、热点是否独立于板块、造山带高度公式、岩石分类的完整列表。

## 阶段 2：侵蚀与水文

**已知**：

- 主页："Surface water movement with realistic soil transport and erosion"（`page-1.txt:34`）。
- 两类侵蚀：水力侵蚀（河流/汇流）与热侵蚀（thermal erosion，v0.3.3 修复海岸过强，`page-8.txt:40`）；侵蚀系数在 v0.1.1 重调（`page-13.txt:38`）。
- 河流：是独立的地理 region/area（`page-11.txt:78`）；湖泊多因河流在内陆终止，也可由冰川侵蚀或河道局部地形形成；湖泊分甜水/咸水（`page-11.txt:58`）。
- 内流盆地：有独立地图模式（v0.3.1）；内流湖有渗漏（water seepage）模拟，修复后不再过度"相碰"（`page-10.txt:32-34`）。
- 含水层：深度与厚度基于基岩孔隙度、水流、土壤渗透率等（v0.3.2，`page-9.txt:28`）。
- 冰川/峡湾/末次冰盛期残留（`page-1.txt:50`）；"sea level increase since LGM"是一个可调参数（`thread-15.body.txt:8`）。
- 海冰：v0.3.6 拆分为接地冰（grounded）与非接地冰（`page-5.txt:38`）。
- 珊瑚礁：只在较浅且温度允许的水域生成，代表大型礁体，小礁留给 subtile/upscaling（`page-9.txt:30`；`thread-10.body.txt:4-6`）。
- 冰川侵蚀可造湖（`page-11.txt:58`）；SotE 的"glaciers, fjords and remnants of the last glacial maximum"在 Gleba 主页同样列出（`sote-page.txt:54,56`；`page-1.txt:50`）。

**未知**：河流路由算法（D8/多流向？）、湖泊水位求解、地下水与地表水交换频率、subtile 分辨率、world upscaling 的算法（v0.1.1 起"尚未合入"，`page-13.txt:38`）。

## 阶段 3：气候模型（v0.3.0 重写）

**作者给出的完整因果链**（`page-12.txt:72-78`；`page-11.txt:68`）：

1. 年内 12 个采样（旧为 2）。
2. 计算 ITCZ 的季节迁移（地图模式：7 月红/1 月蓝）与 STHZ、极锋（PF）位置。
3. 由这些气压带计算高/低气压区。
4. 用**地转风近似**由气压场得到风；离岸/向岸风以红/蓝可视化（`page-12.txt:66`）。
5. 洋流（新模型，动画地图模式）参与热量/水汽输送（`page-12.txt:32,68`）。
6. 地形抬升产生雨影（v0.3.0，`page-11.txt:40,68`）。
7. 输出温度、降水、湿度（平均/1 月/7 月地图模式，v0.3.3，`page-8.txt:38`）。
8. 气候带由季节风与洋流格局分类，取代"latitude based detection filters"（`page-12.txt:78`）；分类符号沿用柯本式（v0.3.5 提到 Dw*，`page-6.txt:28`）。

**性能主张**：不解完整 Navier-Stokes，"everything runs extremely quickly"；气候模拟比旧版"isn't much slower"（`page-12.txt:72`）；作者自评"best available climate model for its computational budget"，并把 ExoPlaSim 视为重型替代、把 SotE 与 ClimaSim 视为不够好的对照（`page-12.txt:62`）。

**已知缺陷与修正**：

- 玩家指出 ITCZ/STHZ 与大高原（青藏）交互缺失、STHZ 过高原断裂、ITCZ 在高原偏弱；作者确认"right on the money"，并称 12 采样后仍需重调参数（`thread-11.body.txt:3-5,9-10`）。
- v0.3.4 小规模再平衡气候变量（`page-7.txt:34`）。
- v0.3.5 修复长期风带问题："India, Canada, and China are no longer too dry"，但"temporarily lost Dw* climates"（`page-6.txt:28`）。
- 小半径行星上风/洋流粒子错位（3D 贴合问题），v0.3.1 修复（`thread-05.body.txt:3,6-9`）。

**自定义世界**：16 bit `.tiff` 高度图可驱动气候（`page-12.txt:62`）；heightmap 模式下只生成气候，其余为随机占位（`thread-17.body.txt:28-32`）；作者解释生物群系需要基岩/土壤质地/深度/肥力，无法从高度图一致地生成（`thread-01.body.txt:88`）。

**未知**：地转风近似的具体方程与边界条件、洋流模型（风生环流？温盐？）、降水参数化、气压带位置的纬度公式、气候数据存储布局、与地形迭代的耦合次数。

## 阶段 4：生态、土壤与生物群系

- 植被类型：草、灌木、针叶、阔叶（`page-1.txt:46`）；"基于植物的生物群系分类"作为视觉辅助（`page-1.txt:46`）。
- 土壤字段（作者列举）：bedrocks、soil texture、soil depth、soil richness（`thread-01.body.txt:88`）；另有 soil permeability 暴露给 Lua（`page-8.txt:34`）。
- 生物群系/植被修复：v0.3.0 新生物群系分类（`page-12.txt:36`）；v0.3.6 "fixed savannas"（`page-5.txt:36`）；作者称下一步"overhauling the plant growth model"（`page-12.txt:86`），截至 v0.3.6 未见完成公告。
- 农业潜力：可驯化野生植物（绿）、特别适合种植区（亮浅绿）、已农耕区（黄，即"新石器革命"范围）、难耕作区（红）（`page-11.txt:80-84`）。
- 与 SotE 的差别（页面层面）：SotE 0.2 明确写"每 tile 记录草/灌木/针叶/阔叶覆盖百分比 + 树高，苔藓地衣推断并贡献土壤有机质"（`sote-page.txt:54,56`）；Gleba 主页只写"tracking grasses, shrubs, conifers, and broadleaf trees"（`page-1.txt:46`），未提树高/苔藓/有机质。[推断] Gleba 的植被模型是重写版而非照搬，但截至抓取日作者仍称要"overhaul"。

## 阶段 5：地理分区

- v0.3.0 引入"geographical regions"与"geographical areas"：按地质、高程剖面、生物群系、土壤条件等"relatively similar conditions"切分（`page-11.txt:76`）。
- 用途：未来作为"de jure province"生成基础，帮助 AI 国家确定扩张/发展方向（`page-11.txt:76`）。
- 河流自成一类 region/area，意在引导国界落在大河上（`page-11.txt:78`）。
- 层级关系"regions 与 areas"的包含关系页面未明说。[推断] regions 大于 areas（类似大区/小区），但证据不足。

## 阶段 6：社会与资源（在建）

- 文明落点推断：v0.3.0 初稿，仅在 Debug color 地图模式可见（`page-11.txt:54,80`）。
- 国家/政体：v0.3.5 开始，"Political"地图模式（`page-6.txt:32`）。
- 资源生成：v0.3.5 作者"deep in the woods doing research for resource generation for 0.4"（`page-6.txt:26`）；v0.3.6 说接下来专注资源生成与社会模拟（`page-5.txt:42`）。
- 长期：对话/NPC 需要文化规范、职业、观点、饮食等上下文（`page-15.txt:62-68`）；作者书目覆盖人口学、经济学、狩猎采集、气候与"大历史"（`thread-08.body.txt:13-64`），并强调环境可能论（`thread-08.body.txt:64`）。

## 管线层面的"新思路"总结（相对 SotE 的页面可证差异）

1. **气候范式更换**：从 SotE 的纬度过滤 + 静态洋流（`sote-readme.md:83`；`page-12.txt:78`）改为"气压带→地转风→雨影+洋流"的季节循环模型，12 采样/年（`page-12.txt:72-78`；`page-11.txt:68`）。
2. **尺度扩展**：从单行星扩展到恒星系吸积（`page-11.txt:38`）。
3. **工程范式**：拓扑无关算法（`thread-13.body.txt:16-27`）、subtile 拓扑内存优化（`page-13.txt:38`）、Godot+Rust 技术栈（`page-1.txt:92`）、Lua 模组 API 与 define 兼容（`page-8.txt:28-34`）。
4. **新增地质/水文要素**：地幔上涌、地壳扭曲重做、LIP、含水层、内流盆地、珊瑚礁、海冰接地拆分（见各版本表）。
5. **为社会模拟预埋的数据结构**：地理区域/河流 region、可驯化植物与农耕适宜图、政体（`page-11.txt:76-84`；`page-6.txt:32`）。
