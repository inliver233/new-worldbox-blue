# 专题深访 03：Gleba 与 Songs of the Eons（SotE / SongsOfFOSS）对照

> 说明：Gleba 与 SongsOfFOSS 均为闭源/开源对照对象，本报告**不引用**任何本地 `repos/` 源码，仅使用两类公开页面：
> - Gleba 页面（`web_refs/w01-gleba-itch/page-*.txt`、`thread-*.body.txt`）；
> - SotE 官方 itch 页（`sote-page.txt`）与 SongsOfFOSS GitHub README（`sote-readme.md`）。
> 涉及作者对前作的主观评价一律标 `[自述]`，跨页拼合标 `[推断]`。

## 1. 两者关系（页面可证）

- SotE itch 页顶部公告："Since SotE ceased active development, one of SotE's developers, Calandiel, started working on a successor project of their own. Check it out! Gleba by Calandiel"（`sote-page.txt:20`）。SotE 当前停在 0.2 "Niflheim"（`sote-page.txt:24,42`），由 Demian 与 Calandiel 共同署名（`sote-page.txt:78`）。
- Gleba 作者自述："If you're familiar with my previous work on Songs of the Eons, you probably know what to expect (but this time better, faster, and not nearly as crash prone)"（`page-15.txt:32`）。
- SongsOfFOSS 是"Songs of the Eons 未发布 0.3 版的 FOSS 源码发布"（GitHub 仓库描述，见 `gh-search2.json`），README 自称 "Songs of GPL is a FOSS release of Songs of the Eons. It's written in Lua and includes the game part of the project, notably not including the original world generator."（`sote-readme.md:3-5`）。README 的路线图还写明 0.5 的目标之一是"Finish porting the worldgen out of C++"（`sote-readme.md:149` 附近，Version 0.5 条目）——即 SotE 的世界生成器原本是 C++，未随 FOSS 发布。
- 结论：**SongsOfFOSS 里没有世界生成器源码**，Gleba 的世界生成是作者独立重写的闭源实现；两者在"世界生成"层面无法做代码级对照，只能做页面自述层面的功能对照。

## 2. SotE 0.2 的世界生成能力（SotE 官方 itch 页原文要点）

| 领域 | SotE 0.2 页面表述 | 锚点 |
|---|---|---|
| 板块 | "A complex plate tectonic system which generates geologic features along plate boundaries similar to what one encounters in the real world, generates hotspots, and includes many other geologic features" | `sote-page.txt:44` |
| 气候 | "A climate system that considers the topography of the world and influences weather patterns" | `sote-page.txt:46` |
| 水文/侵蚀 | "Rainfall, surface water movement, temperature distributions, and erosion which is influenced by the topography of the world and climate" | `sote-page.txt:48` |
| 参数 | "ability to alter dozens of variables related to world generation including the speed and frequency of tectonic plates, volcanic activity, the frequency of historic orogeny" | `sote-page.txt:50` |
| 水体 | "Complex water body system with interconnected rivers, lakes, and seas. Each water body has its own unique characteristics based geology and hydrogeology" | `sote-page.txt:52` |
| 土壤 | "Detailed soils which track soil texture, fertility, moisture, nutrients and soil depth... produced by numerous forces, such as glaciers, water flow via rivers and streams, wind, and chemical and physical weathering" | `sote-page.txt:54,56` |
| 植被 | "Plant growth simulation with a plant-based biome classification. Each tile keeps track of what percentage of ground in it is covered by grass, shrubs, conifers and broadleaf trees. Tree height is tracked as well. Moss and lichens are inferred and contribute to soil organics" | `sote-page.txt:54,56` |
| 冰雪 | "Dynamic snow accumulation and melt (for both snow and glaciers)" | `sote-page.txt:58` |
| 资源 | "Resource generation based on local types of bedrock" | `sote-page.txt:60` |

SongsOfFOSS README 的路线图补充（属于 SotE 0.2/0.3 的规划状态）：0.2 有"Ocean Currents - a static model was implemented for the purposes of world generation, will be revisited and improved in future updates"（`sote-readme.md:83`）；以及洪水平原、峡湾与溺谷、冰期地理、冰川、动态雪、地中海式内海、初步生态、土壤有机质、基于地质的金属资源、生物群系、省份生成等（`sote-readme.md:63-110`）。0.3 有水位表（watertables）、经济、货币、迁移、技术等游戏层内容（`sote-readme.md:112-135`）。废弃特性包括多人（离开 Unity 后放弃）、Wiki、动物 POP 与迁徙、地图编辑器、边疆、Mac 支持（`sote-readme.md:33-39`）。

## 3. 作者在 Gleba 页面对 SotE 的明确评价（`[自述]`）

1. "this time better, faster, and not nearly as crash prone"（`page-15.txt:32`）。
2. 气候："Gleba may finally provide a second reasonably accurate option that just wasn't readily available before (as climate simulations in Songs of the Eons and ClimaSim are imho just not good enough)"（`page-12.txt:62`）。
3. 气候带分类："without needing to rely on more naive, latitude based detection filters that are used by Songs of the Eons and earlier patches of Gleba"（`page-12.txt:78`）。
4. 植被/长期模拟："iirc, a global forest ^^' And a completely different result from Gleba"（`thread-14.body.txt:6`，回答 SotE 5000 年植被模拟的结果）。
5. 技术栈对比：SotE itch 页 "Made with Unity"（`sote-page.txt:78`），SongsOfFOSS 为 Lua（`sote-readme.md:5`）；Gleba 为 Godot + Rust（`page-1.txt:92`）。[推断] 离开 Unity 与 C++ 世界生成是 Gleba "faster / 不崩溃" 主张的技术背景，但页面未明说。

## 4. 逐子系统对照（Gleba v0.3.6 vs SotE 0.2 页面）

| 子系统 | SotE 0.2（页面） | Gleba v0.3.6（页面） | 差异性质 |
|---|---|---|---|
| 板块构造 | 复杂板块系统、边界地质、热点 | 板块+地壳导入、运动矢量、Himalayan/Tibetan 造山带、地幔上涌、地壳扭曲、LIP、裂谷、火山岛链、岩浆冷却与岩石分类、板块聚类滑块 | Gleba 新增：可导入 crustmap/platemap、地幔上涌、LIP、岩浆冷却/基岩孔隙度；热点在 Gleba 页面仅间接出现（导入教程说 crustmap 不应含 hotspot island，`thread-15.body.txt:7`） |
| 气候 | 考虑地形、影响天气；静态洋流模型 | 完全重写：12 采样/年、ITCZ/STHZ/PF、地转风、洋流动画、雨影、温度异常、气候带按季节风/洋流分类、16bit tiff 高度图导入 | Gleba 明确宣称更准、更快（`page-12.txt:62,72`）；SotE 页面无采样数/风带细节 |
| 水文 | 河流/湖泊/内海连通、各自水文地质；洪水平原、峡湾/溺谷、冰期地理 | 地表水流+土壤搬运、甜/咸水湖、内流盆地+渗漏、含水层、珊瑚礁、海冰接地拆分、LGM 海平面参数、冰川/峡湾 | 各有侧重：SotE 页面强调"每个水体独特水文地质"；Gleba 新增含水层、内流盆地、珊瑚礁、海冰接地拆分 |
| 侵蚀 | 受地形与气候影响 | 水力+热侵蚀（修复海岸热侵蚀过强） | 两者都有；Gleba 页面明确区分热侵蚀 |
| 土壤 | 质地、肥力、湿度、养分、深度；风成/化学生物风化 | 质地、深度、肥力、渗透率、基岩；含水层依赖孔隙度 | SotE 页面列出的土壤字段更全（含湿度/养分/风化过程）；Gleba 页面字段较少但把渗透率/孔隙度接到地下水 |
| 植被 | 草/灌木/针叶/阔叶覆盖百分比 + 树高 + 苔藓地衣→土壤有机质 | 草/灌木/针叶/阔叶；基于植物的生物群系；稀树草原修复；可驯化野生植物/农耕分区 | Gleba 页面**未提**树高/苔藓/有机质；[推断] 植被模型被简化或重写，作者称还要 overhaul（`page-12.txt:86`） |
| 冰雪 | 动态积雪积累/融化（雪与冰川） | 冰川/峡湾/LGM 残留、海冰接地/非接地拆分、积雪未明说 | 不确定 Gleba 是否有动态积雪 |
| 资源 | 基于基岩类型的资源生成（SotE 0.2 已有） | 0.4 才计划做资源生成（`page-6.txt:26`、`page-5.txt:42`） | Gleba 当前反而**缺**资源层；这是 0.4 的重点 |
| 社会/游戏层 | 0.2 有初步 POP/王国/文化/宗教/语言生成与省份（`sote-readme.md:96-110`）；0.3 FOSS 版有经济/迁移/技术 | v0.3.0 文明落点初稿、v0.3.5 政体/政治地图模式；无经济/文化/宗教/语言发布说明 | Gleba 社会层远未达到 SotE 0.3 的广度；作者把社会模拟放在世界生成之后 |
| 尺度 | 单行星（页面未提多行星） | 恒星系吸积（多行星/卫星/气体巨行星） | Gleba 新增 |
| 模组 | Lua（SongsOfFOSS 为 Lua）；种族/资源 mod、Harmony mods | Lua 地图模式、`game.topo`、土壤渗透率、气候数据；独立脚本 mod | 两者都走 Lua；Gleba 的 API 目前更偏"地图模式/数据只读暴露" |
| 多人 | 0.2 有基础网络/聊天/嘲讽；FOSS 路线图注明多人被放弃 | 1–32 人观览生成的行星（本地/服务器/Ad-hoc） | Gleba 的网络定位是"观览行星"而非对战/联机模拟 |
| 平台/引擎 | Unity（0.2）；FOSS 版 Lua + LÖVE（README 提到 love2d LSP，`sote-readme.md:19-23`） | Godot + Rust；Win/Linux | — |

## 5. 可迁移结论（对照视角）

1. **"气候范式"是可验证的最大进步点**：Gleba 用地转风 + 12 采样替换了 SotE 的纬度过滤与静态洋流；自研若要"便宜且像样"的气候，应优先抄这条近似链（`page-12.txt:72-78`、`page-11.txt:68`、`sote-readme.md:83`）。
2. **SotE 的土壤/植被字段清单值得保留为"目标字段表"**：质地、肥力、湿度、养分、深度、树高、苔藓→有机质（`sote-page.txt:54,56`）；Gleba 目前页面可见的字段更少，说明"重写"过程中做了取舍，自研不必在 v1 全量实现。
3. **Gleba 的"地理区域→法理省份→AI 方向"与"河流自成一类 region"是社会层前置数据结构的范例**（`page-11.txt:76-78`），SotE 页面只提到省份生成而无此设计说明。
4. **Gleba 当前缺资源层与完整社会层**：若自研目标是《WorldBox》式可玩沙盒，Gleba 可借的是"世界生成 + 分区数据"，不可借的是"完整游戏循环"——后者 SotE 0.3 的规划（经济/迁移/技术）反而更接近（`sote-readme.md:112-135`）。
5. **注意作者对前作的评价是主观的**（"imho just not good enough"），且 SotE 0.2 页面与 Gleba 页面列出的功能不一定在同一时间截面上可直接比较；引用时应保留"作者自述"标签。
