# w01-gleba-itch 深度调研报告：Gleba（Songs of the Eons 作者 Calandiel 的续作世界生成器）

> 本报告全部依据 `web_refs/w01-gleba-itch/` 下固化的公开页面（itch.io 主页、11 篇开发日志、3 个社区版块、20 个社区主题、作者书目贴、Songs of the Eons 官方 itch 页与 SongsOfFOSS GitHub README）。Gleba 闭源（`thread-07.body.txt:6` 作者明确表示"not open source"），因此本文没有源码级证据；凡作者/页面明确写出的内容标 `[自述]` 并给出文件行号，凡由多页信息拼合、外推或常识补全的内容标 `[推断]`，凡来自玩家而非作者的内容标 `[玩家自述]`。行号均指 `web_refs/w01-gleba-itch/` 下的纯文本快照。

## 0. 元信息与仓库速览

- **项目**：Gleba（当前版本 v0.3.6，页面标题即 "Gleba (v0.3.6) by Calandiel"）[自述]（`page-1.txt:1`）
- **来源 URL**：https://calandiel.itch.io/gleba ；开发日志 RSS：https://calandiel.itch.io/gleba/devlog.rss ；社区：https://calandiel.itch.io/gleba/community
- **本地快照**：`web_refs/w01-gleba-itch/`（page-1..15、board-*、thread-01..20、sote-page、sote-readme.md、profile 等，详见 `INDEX.md`）
- **commit**：不可用。Gleba 无公开仓库；作者在 2026-04 前后回复 "Sorry, it's not open source. I'd like to keep the option to eventually release Gleba on Steam as a commercial game"（`thread-07.body.txt:6`）。唯一可读的公开代码是前作 Songs of the Eons 的 FOSS 版 `Calandiel/SongsOfFOSS`（Lua，且 **不包含原始世界生成器**，`sote-readme.md:5`）。
- **许可证 / 维护状态**：闭源、免费下载、活跃开发中。itch 状态为 "In development"（`page-1.txt:78`），评分 5.0/5（15 个评分，`page-1.txt:82-86`），"No generative AI was used"（`page-1.txt:106`）。最新版本 v0.3.6 发布于 2026-09-02（`page-2.rss` 与 `page-5.txt:22`）；作者称这"很可能是 0.4 之前的最后一个补丁"，之后"refocus entirely on resource generation and society simulation"（`page-5.txt:42`）。抓取日期 2026-12-17，距最新版本约 105 天。
- **规模**：无公开源码，无法统计文件数/代码行。可从安装包体积间接观察：v0.0.1f / v0.1.1 约 70–83 MB，v0.3.0 起跳到 202–218 MB，v0.3.6 为 Linux 215 MB / Windows 232 MB（`page-1.txt:112-114`、`page-14.txt:46-48`、`page-13.txt:42-46`、`page-11.txt:100-104`）。[推断] 体积跃升对应 v0.3.0 的 UI/音乐/多行星与 3D 资源，而非代码规模本身。
- **技术栈**：itch "Made with" 标注 Blender、Godot、GIMP、Krita、Rust（`page-1.txt:92`）；地图导出默认落在 `AppData\Roaming\Godot\app_userdata\gleba\user_data\cache`（`thread-02.body.txt:7`），确证 Godot 引擎；模组/地图模式用 Lua 暴露 API（`page-9.txt:38`、`page-8.txt:32-34`、`page-11.txt:86`）；3D 视图有碰撞体渲染（F5）与物理（`page-1.txt:68`、`page-13.txt:38`）。[推断] 结构为 Godot 负责渲染/UI/网络，Rust 负责重计算的世界生成与模拟核心，两者通过原生扩展绑定；页面未说明具体绑定方式。
- **平台与多人**：Windows、Linux；无 Mac（作者无 Apple 硬件、依赖无法交叉编译，`thread-03.body.txt:6`、`thread-01.body.txt:76`）。多人 1–32 人，支持本地、服务器、Ad-hoc 网络（`page-1.txt:102-104`）。
- **一句话定位**：一个以"科学准确"为目标、从板块构造/气候/生态原理生成类地行星的世界模拟引擎与世界观搭建工具，长期愿景是成为带 4X 与大战略元素的开放世界第一人称 RPG 的底层世界（`page-15.txt:30`、`page-1.txt:22`）。

## 1. 项目定位与架构总览

### 1.1 设计目标（作者自述）

作者在 Devlog #1 中把目标拆成三层（`page-15.txt:30-44`）：

1. **近期（当前形态）**：一个"worldbuilding aid"——按板块构造、气候科学、生态学等原理生成写实行星；作者同时说"Gleba right now isn't a first person RPG, it's a worldbuilding tool"（`page-15.txt:70`）。
2. **中期**：模拟玩家所对话的单个 NPC 的生活，并把"大战略/生活模拟里的可交互性"带进第一人称 RPG；作者提出的核心假设（conjecture）是：**生成有吸引力的对话、角色与叙事需要大量上下文信息**（文化规范、职业、对祭司的看法、饮食、某条路难走、某条河不可通航及其原因），所以必须做"deep simulation"（`page-15.txt:62-68`）。
3. **长期**：加入 4X 与大战略元素（征兵行军、外交、收税、建教堂、传教），以解决"RPG 循环结束得太早"的问题（`page-15.txt:73-79`）。

**约束条件**（`page-15.txt:38`）：在终端用户设备上尽可能准确，但"requirements reasonable（理想情况能在类似 Google Pixel 的手机上跑）、framerate 高、玩法循环对普通人友好"；游戏世界为 1:1 地球尺度。作者承认这很"niche"，并承诺"Gleba will stay free to play until way later into development"（`page-15.txt:44`）。

**与前作的关系**：作者明言"If you're familiar with my previous work on Songs of the Eons, you probably know what to expect (but this time better, faster, and not nearly as crash prone)"（`page-15.txt:32`）。Songs of the Eons 官方 itch 页已注明"Since SotE ceased active development, one of SotE's developers, Calandiel, started working on a successor project of their own... Gleba by Calandiel"（`sote-page.txt:20`）。在社区里作者还提到，SotE 里跑 5000 年植被模拟会得到"a global forest"且"a completely different result from Gleba"（`thread-14.body.txt:6`）。

### 1.2 逻辑架构（页面可拼出的模块图）

```text
[恒星系吸积模拟(Nice 模型)] → 行星/卫星/气体巨行星/岩质行星参数
        │
        ▼
[板块构造]  platemap/crustmap 导入或随机生成 → 板块类型/运动矢量
   ├─ 边界特征：造山带(Himalayan/Tibetan)、裂谷、火山岛链、大岩浆省(LIP)
   ├─ 地幔上涌(superswell)、地壳扭曲(crust warping)、热点
   └─ 岩浆冷却 → 基岩/岩石分类(孔隙度等)
        │
        ▼
[水文/侵蚀] 地表水流、土壤搬运与侵蚀、热侵蚀、河流、湖泊(甜水/咸水)、内流盆地、含水层、
            冰川/峡湾/末次冰盛期残留、海冰(接地/非接地)、珊瑚礁、大陆架
        │
        ▼
[气候] 12 样本/年；STHZ、极锋、ITCZ 季节迁移 → 高低压区 → 地转风 → 风带；洋流；
        雨影；温度/降水/湿度；全球温度异常；气候带(按风与洋流季节型)
        │
        ▼
[生态/土壤] 植物生长(草/灌木/针叶/阔叶)、基于植物的生物群系、土壤(质地/深度/肥力/渗透率)、稀树草原
        │
        ▼
[地理分区] geographic regions / areas（河流自成一类）→ 未来"法理省份"与 AI 扩张方向
        │
        ▼
[社会(在建)] 文明落点推断、可驯化野生植物/农耕适宜区、国家与政体(Political 地图模式)、资源生成(0.4 计划)
        │
        ▼
[表现层] 2D 地图模式 + 3D 球形渲染器 + 卫星/真实色彩图 + 地图导出(等距圆柱/兰伯特等积/Hammer) + 网络观览
```

### 1.3 架构范式（页面可验证部分）

- **世界拓扑无关（topology agnostic）**：作者称本项目"is doing a lot of weird things that afaik not many other games do (like having most algorithms be world topology agnostic so that things like tile shape and neighborhoods can be easily swapped and compare with each other)"；他解释 world topology 就是"the shape of the graph of tiles and their neighborhoods"，算法在六边形(6 邻)、方形(4 邻/8 邻)、不规则 Voronoi 图甚至更奇特的图上"work more or less the same"（`thread-13.body.txt:26-27`）。
- **数据驱动 + Lua 模组**：v0.3.0 起"you can now actually make a mod and have Gleba load it as a separate script"（`page-11.txt:86`）；v0.3.2 用 Lua 暴露创建自定义地图模式的函数（`page-9.txt:38`）；v0.3.3 暴露 tile 邻居、经纬度（`game.topo`）与土壤渗透率绑定（`page-8.txt:32-34`）；v0.3.4 把气候数据暴露到 UI 与 modding API（`page-7.txt:32`）。
- **"define" 文件即世界定义**：玩家社区描述"a define (a file that contains all generation setting for a particular world)"，可跨版本加载但有兼容性问题（`thread-12.body.txt:12`）；v0.3.3 加入"加载旧版 define 时自动用默认值补全缺失特性"（`page-8.txt:28`）。

### 1.4 一次典型运行的数据流

以当前版本为例，用户可见的典型流程是：主菜单/3D 视图 → 世界参数滑块与文本输入（v0.3.0 加入键盘输入，`page-11.txt:74`）→ 选择"不导入 / 导入 crustmap 和/或 platemap / 导入 heightmap"三条互斥工作流之一（`thread-17.body.txt:17-18,29-32`）→ 运行生成 → 在地图上切换地图模式/选中 tile 按 F1 查看变量（`page-1.txt:64`）→ 导出地图到文件对话框指定的位置（`page-13.txt:36`）。3D 视图可加载同一世界（球形渲染器，`page-12.txt:84`），并可通过网络供他人观看（`page-1.txt:56`）。

## 2. 核心模拟循环与时间调度

**不适用（无公开源码）**：Gleba 是"生成式世界模拟器"而非实时 tick 循环游戏，页面未披露主循环结构、步长、tick 频率或分频更新。可从页面确认的与"时间"相关的设计只有：

- 气候模型在**一年内采样 12 次**（v0.3.0 从 2 次提升），以刻画 ITCZ 的季节迁移（`page-11.txt:42,68`；`page-12.txt:74`）。
- 气候/风速/洋流以**动画地图模式**呈现（"Both are animated"，`page-12.txt:70`），并有 1 月/7 月 ITCZ 对照、平均/1 月/7 月温度/降水/湿度地图模式（`page-8.txt:38`）。
- 游戏内起始年份默认为约公元前 2000 年（"By default the game starts at a year roughly corresponding to 2000 bce"，`page-11.txt:82`），说明社会模拟采用历史时间尺度。
- 3D 视图有移动速度调节（滚轮）与加速（Shift）（`page-1.txt:70`）。

[推断] 世界生成是一次性管线（batch），而非每帧演化；"模拟"目前主要体现在生成期的气候/水文/侵蚀迭代与社会落点推断。作者称 SotE 的 5000 年植被模拟在 Gleba 里结果"完全不同"（`thread-14.body.txt:6`），但未说明 Gleba 的植被模型是否做多年积分。

## 3. 世界生成与环境模拟

这是页面信息最密集的部分，按管线顺序整理。

### 3.1 恒星系与行星参数

- v0.3.0 加入"Entire solar systems with moons, gas giants, rocky planets, generated with an accretion simulation inspired by the Nice model"（`page-11.txt:38`），并展示了带卫星的气体巨行星、有/无大气层的非地球岩质行星（`page-11.txt:62-66`）。
- 行星半径被严格限制：作者解释"The models are highly tuned to a specific set of parameters - this is what makes them fast. Going outside of those parameters would make them misbehave and generate increasingly less realistic planets"，猜测上限约地球半径的 1.25–1.5 倍但未测试，并计划"lock the radius more strictly from below (probably down to Mars sized planets)"（`thread-09.body.txt:6-7`）。
- 恒星/轨道参数（光度、辐照度、距离、转轴倾角）目前不可调："Currently the climate parameters are rather rudimentary... I want to make sure that what we already have is good enough"，未来计划允许用户在一定程度上控制恒星属性（`thread-04.body.txt:12`）。
- 全球温度异常（global temperature anomaly）在 v0.0.1f 修复为作用于温度而非湿度（`page-14.txt:38`），作者在 2026-04 回复"Global temperature anomalies... will be available in the next update"（`thread-06.body.txt:6`）。
- 极地海陆可选："exposed some of the previously hidden levers for the world generator, which allow for choosing (among other things) whether south and north poles are land or sea"（`page-10.txt:36`）。

### 3.2 板块构造与地质

- **主页特性**："Plate tectonics simulation to generate realistic orogenies and ocean features"（`page-1.txt:32`）；"In depth model of magma cooling that allows for intricate bedrock formations, with detailed rock classifications"（`page-1.txt:42`）；"Dozens of customizable variables that modify orogenies, plate movement, volcanism, glaciations, and climate"（`page-1.txt:44`）。
- **造山带**：v0.0.1f "Improved Himalayan style orogenies - plateaus will no longer span the whole length of the orogeny"、"Made all boundary features around 30% thinner"、"Terrain should look less like a fractal now"（`page-14.txt:30-34`）；v0.3.2 "Improved Tibetan plateaus, with a steeper drop-off near their edges"、新增"Tibetan plateau frequency slider"、"Additional high frequency detail in high elevation areas"、"Slightly decreased the size of volcanic island chains"（`page-9.txt:32-40`）；v0.3.6 "improved the appearance of all orogenies, rifts, and large igneous provinces"、"fixed volcanic island chains"（`page-5.txt:34,40`）。
- **地幔上涌（mantle superswells）**：v0.3.0 引入，"If you look at maps of Earth, you may notice that Africa in particular is significantly taller... one of leading theories is that it's caused by a large plume of hot magma pushing it from below, a so-called superswell. We generate them now"（`page-12.txt:38,80`）。
- **地壳扭曲（crust warping）**：v0.3.0 "reworked crust warping. You can expect less blobby landmasses, especially if the relevant slider is pushed to higher values"（`page-12.txt:40,82`）。
- **大岩浆省（large igneous provinces, LIP）**：v0.3.4 加入（`page-7.txt:28`），v0.3.6 改进外观（`page-5.txt:34`）。[推断] 这对应作者在 v0.3.0 后说的"figuring out how to handle large igneous provinces"（`page-12.txt:86`）。
- **岩石分类**：v0.3.4 "fixed the issues with the relative rarity of clastic sedimentary rocks"（`page-7.txt:30`）——说明存在碎屑沉积岩等岩石类型及其生成频率模型。
- **火山岛链/热点**：v0.3.2 略微缩小火山岛链（`page-9.txt:40`）；v0.3.6 修复火山岛链（`page-5.txt:40`）；导入教程提醒 crustmap 不应包含"volcanic island arcs or hotspot island"（`thread-15.body.txt:7`）。
- **导入控制板块**：crustmap 白=大陆地壳、黑=大洋地壳；platemap 每板块一个唯一颜色、边界必须像素级锐利；在板块上放黑(0,0,0)/白(255,255,255)两点表示运动方向（黑→白），速度取决于两点距离相对其他点对距离；每板块至多一对点、尽量放近以避开球面曲率影响（`thread-15.body.txt:5-17`；`page-13.txt:30`）。边界类型（如大陆碰撞）"only within the immediate vicinity of the boundary"（`thread-15.body.txt:22`）。
- **随机性与聚类**：玩家问如何得到多个分离大陆，作者答"It's largely roll of the dice. You can try decreasing crust clustering sliders to lower values"（`thread-18.body.txt:6`）——说明存在"crust clustering"参数。
- **板块类型演进**：社区版本对照显示 v0.1.2 几乎全部板块标为 Continental，v0.1.3 起全部标为 Either（`thread-12.body.txt:12`）。

### 3.3 水文、侵蚀与冰雪

- **主页特性**："Surface water movement with realistic soil transport and erosion"（`page-1.txt:34`）；"Lakes and inland seas"（`page-1.txt:48`）；"Glaciers, fjords, and remnants of the last glacial maximum"（`page-1.txt:50`）。
- **侵蚀系数**：v0.1.1 "retweaked erosion coefficients"（`page-13.txt:38`）；v0.3.3 "Fixed thermal erosion being too strong on coasts"（`page-8.txt:40`）——说明存在热侵蚀(thermal erosion)与水力侵蚀两类。
- **湖泊（v0.3.0）**：多由河流在内陆终止形成，也可来自冰川侵蚀或河道中局部地形纹理；湖泊分为**甜水/咸水**（`page-11.txt:58`）。
- **内流盆地（endorheic）**：v0.3.1 增加 endorheic basins 地图模式，并修复"water seepage for endorheic lakes"，避免它们过度"相碰"（`page-10.txt:32-34`）。
- **含水层（aquifers）**：v0.3.2 "Aquifer generation, with depth and thickness based on the bedrock porosity, waterflow, soil permeability, and more"（`page-9.txt:28`）。
- **珊瑚礁**：v0.3.2 生成"shallow limestone formations and small islands"；作者补充"can only spawn in relatively shallow waters, where the temperature range allows for their growth"，定位是大型礁体，小型近岸礁与堡礁留给 subtile 特征与世界放大（`page-9.txt:30`、`thread-10.body.txt:6`）。
- **海冰**：v0.3.6 "split sea ice into grounded and not grounded ice"（`page-5.txt:38`）。
- **冰期残留**：导入 crustmap 时可通过降低"sea level increase since LGM"让海岸线更贴合地壳图（`thread-15.body.txt:8`）；LGM = 末次冰盛期。
- **subtile 与 world upscaling**：v0.1.1 优化 subtile 世界拓扑降低内存、并已开始做 world upscaling（尚未合入，`page-13.txt:38`）；后续珊瑚礁小礁体也依赖 subtile 与 upscaling（`thread-10.body.txt:6`）；社区报告导出 subtile/region 地图得到纯紫色图片、疑似未实现（`thread-20.body.txt:3`）。

### 3.4 气候模型（本作最大卖点）

- **主页特性**："A global climate model that calculates rainfall and temperature statistics throughout the year based on the topography of the planet"（`page-1.txt:36`）。
- **v0.3.0 完全重写**：加入风、洋流、新气候模型、新生物群系分类（`page-12.txt:30-36`）。作者评价"it may even be the best available climate model for its computational budget. If you can't or don't want to run ExoPlaSim, Gleba may finally provide a second reasonably accurate option... (as climate simulations in Songs of the Eons and ClimaSim are imho just not good enough)"（`page-12.txt:62`）。
- **核心近似——地转风**："Gleba uses the geostrophic wind approximation to restate the problem of wind prediction in the language of predicting movements of high and low pressure areas, rather than solving the full set of navier stokes equations. As such, everything runs extremely quickly, and the climate simulation isn't much slower than it used to be, in spite of being way better than before."（`page-12.txt:72`）
- **气压带**：副热带高压带（STHZ）与极锋（PF）有独立地图模式；"These zones help us calculate high and low pressure areas, which in turn drive the winds as per the geostrophic wind approximation"（`page-12.txt:76`）。ITCZ 的年内迁移被可视化（红=7 月，蓝=1 月，`page-12.txt:74`）。
- **气候带分类**：不再依赖"more naive, latitude based detection filters that are used by Songs of the Eons and earlier patches of Gleba"，而是基于季节性风与洋流格局（`page-12.txt:78`）。
- **洋流与风的可视化**：离岸风/向岸风分别用红/蓝标出；两者均为动画地图模式（`page-12.txt:66-70`）。
- **12 采样/年**：v0.3.0 从 2 次/年提升到 12 次/年，"greatly improves model capacity in the tropics, decreasing discretization issues related to movement of the ITCZ"（`page-11.txt:68`）。
- **雨影**：v0.3.0 实现（`page-11.txt:40,68`）。
- **气候模型的问题与调参**：玩家报告重建地球气候时 ITCZ/STHZ 与青藏高原等大高原的交互不对、STHZ 过高原会断裂、ITCZ 在高原上偏弱；作者承认"your diagnosis of whats going wrong is right on the money"，解释 2 采样时代 ITCZ 分辨率低、12 采样有帮助但仍需重调参数（`thread-11.body.txt:3-5,9-10`）。
- **v0.3.5 风带修复**：修复长期存在的风带问题，"now by far the best version of Gleba's climate thus far, with the best conformance to Earths climates. We temporarily lost Dw* climates but in return India, Canada, and China are no longer too dry"（`page-6.txt:28`）——说明其气候带采用柯本式符号（Dw* 为温带冬季干燥型）。
- **v0.3.4**：小幅再平衡气候变量与真彩色图（`page-7.txt:34`）。
- **自定义世界的气候**：可用 16 bit `.tiff` 高度图生成气候（`page-12.txt:62`）；导入 heightmap 时"only climate data will be generated. Everything else will be populated with random placeholders"（`thread-17.body.txt:28-32`）；作者在 v0.3 主动禁用了 heightmap 世界的其他生成，因为生物群系需要基岩、土壤质地/深度/肥力等数据而无法与高度图一致地生成（`thread-01.body.txt:86-88`）。
- **物理参考书目**：Vallis《Atmospheric and Oceanic Fluid Dynamics》、ExoPlaSim（Paradise et al. 2022）、Planet Simulator（Fraedrich）、qgs（Demaeyer）、Molteni 等（`thread-08.body.txt:52-60`）。
- **洋流模型沿革**：SongsOfFOSS README 显示 SotE 在 0.2 时洋流只是"a static model was implemented for the purposes of world generation, will be revisited"（`sote-readme.md:83`）；Gleba 在 v0.3.0 把洋流纳入新气候模型并做成动画地图模式（`page-12.txt:32,68`）。

### 3.5 生态、土壤与生物群系

- **主页特性**："Plant growth, tracking grasses, shrubs, conifers, and broadleaf trees, with a plant-based biome classification as a visual aid"（`page-1.txt:46`）。
- **v0.3.0**：新生物群系分类（`page-12.txt:36`）；作者说下一步要"overhauling the plant growth model"（`page-12.txt:86`）。
- **v0.3.6**："fixed savannas"（`page-5.txt:36`）——说明稀树草原是一个独立生物群系/植被状态。
- **土壤**：v0.3.3 暴露土壤渗透率（soil permeability）给 Lua（`page-8.txt:34`）；v0.3.2 含水层深度/厚度依赖"bedrock porosity, waterflow, soil permeability"（`page-9.txt:28`）；v0.3.0 地理区域考虑"geology, elevation profile, biome, soil conditions"（`page-11.txt:76`）；作者列出生物群系所需数据"bedrocks, soil texture, soil depth, soil richness"（`thread-01.body.txt:88`）。
- **可驯化野生植物与农业**：v0.3.0 "Debug color" 地图模式中，绿色=易驯化野生植物分布，亮浅绿=特别适合种植这些野生植物的区域（刻意很少，因为野生植物产量远低于驯化后代）；黄色=已有农耕的区域（"新石器革命"的范围）；红色=沙漠、山顶、冰川等前现代技术下极难耕作之地（`page-11.txt:80-84`）。
- **SotE 对照**：SotE 0.2 的植被模型跟踪每 tile 的草/灌木/针叶/阔叶覆盖百分比与树高，苔藓地衣推断并贡献土壤有机质（`sote-page.txt:54,56`）；Gleba 页面目前只明确"tracking grasses, shrubs, conifers, and broadleaf trees"（`page-1.txt:46`），未提树高/苔藓，[推断] 细节可能少于 SotE 或被重写。

### 3.6 地理分区与社会生成（早期）

- **geographic regions / areas（v0.3.0）**：按地质、高程剖面、生物群系、土壤条件等相对相似条件把世界切块；未来用作"de jure province"生成的基础，帮助 AI 国家确定扩张或发展方向；**河流被有意设为独立的 region/area**，以便未来国界落在主要河流上（`page-11.txt:76-78`）。
- **文明落点推断**：v0.3.0 "First drafts of proper society generation with inference for placement of civilizations"（`page-11.txt:54`），目前只在 Debug color 地图模式可见（`page-11.txt:80`）。
- **国家与政体**：v0.3.5 "started the work on generation of states and polities (see the 'Political' map mode!)"（`page-6.txt:32`）。
- **资源生成**：v0.3.5 作者称"deep in the woods doing research for resource generation for 0.4"（`page-6.txt:26`）；v0.3.6 称接下来"refocus entirely on resource generation and society simulation"（`page-5.txt:42`）。

## 4. 实体、AI 与任务系统

**不适用（无公开源码，且 AI 系统尚未公开）**：页面没有任何关于 NPC 实体表示、需求/目标/计划、行为树、GOAP、寻路、空间索引或群体行为的实现说明。可确认的只有设计意图与时间线：

- 长期目标包含"simulating lives of individual NPCs the player talks to"（`page-15.txt:38`），并认为 NPC 对话需要由世界模拟生成的上下文（`page-15.txt:62-68`）。
- 作者 2026 年初的路线是"get more feedback on world generation algorithms... while I work on combat and spawning animals in the 3d world"，理想情况年底出"tiny open world rpg tech demo"，之后才做"societies, settlements, and dialogue"的程序化生成（`thread-13.body.txt:16-18`）。
- 截至 v0.3.6，3D 视图仍是"very much under development and more in a tech demo stage"（`thread-01.body.txt:23`），有第一人称控制、物理与碰撞体渲染（`page-1.txt:68`、`page-13.txt:38`），但无 NPC/战斗发布说明。

[推断] 0.4 的资源生成与社会模拟（国家/政体）是 AI 系统的前奏，但截至抓取日尚无公开细节。

## 5. 宏观系统

页面可验证的宏观系统只有"社会/文明生成的雏形"：

- **文明落点**：基于可驯化野生植物分布与农耕适宜区推断（`page-11.txt:54,80-84`）。
- **政体（polities/states）**：v0.3.5 起有 Political 地图模式（`page-6.txt:32`）。
- **法理省份（未来）**：geographic regions/areas 将作为 de jure province 生成基础，供 AI 判断扩张/发展方向，并让国界倾向于沿大河（`page-11.txt:76-78`）。
- **宏观与微观耦合**：设计意图是地理/气候/生态层为后续对话与 NPC 日常提供上下文（`page-15.txt:68`），即"自下而上生成、上层引用下层"的分层模拟；SotE 页也表述为"build numerous layers of simulation using each prior layer as a foundation"（`sote-page.txt:60`）。
- **环境可能论**：作者在书目贴中写道"Environmental possibilism (rather than environmental determinism) is a crucial part of Gleba's overall design"，并推荐《The Dawn of Everything》作为入门（`thread-08.body.txt:64`）。这解释了为何 v0.3.0 刻意让可驯化野生植物区很少——地理提供可能性而非决定论。

经济、贸易、人口、宗教、战斗等宏观规则在 Gleba 页面中**均未出现**；SotE 0.2/0.3 页面的相关规划（经济、贸易、技术、宗教等，见 `sote-readme.md:63-149`）属于前作，不能算作 Gleba 的事实。

## 6. 关键数据模型与数据结构

无源码，只能从界面与 Lua API 反推可验证的"对象/字段"：

| 对象/概念 | 页面证据 | 已知字段/语义 |
|---|---|---|
| define 文件 | `thread-12.body.txt:12`；`page-8.txt:28,36` | 含某世界全部生成设置；有 `plate_count` 字段；旧版 define 缺字段时自动补默认值；存在跨版本兼容矩阵 |
| tile 变量 | `page-1.txt:64`（F1 查看）；`page-8.txt:32` | 每个 tile 有可检查变量；tile 有邻居集合与经纬度，Lua 通过 `game.topo` 访问 |
| 气候数据 | `page-7.txt:32`；`page-8.txt:38` | 平均/1 月/7 月的温度、降水、湿度；风/洋流矢量（地图模式可见，暂不能导出方向，`thread-16.body.txt:6`） |
| 土壤 | `page-8.txt:34`；`page-9.txt:28`；`thread-01.body.txt:88` | 渗透率(permeability)、质地(texture)、深度(depth)、肥力/养分(richness)；[推断] 还有湿度/有机质（SotE 有，Gleba 未明说） |
| 基岩/岩石 | `page-1.txt:42`；`page-7.txt:30`；`page-9.txt:28` | 岩石分类（含碎屑沉积岩）、基岩孔隙度(bedrock porosity)驱动含水层与岩浆冷却 |
| 湖泊 | `page-11.txt:58`；`page-10.txt:32-34` | 类型：甜水/咸水；内流湖有渗漏(seepage)参数 |
| 板块 | `thread-15.body.txt:5-17`；`thread-12.body.txt:12` | 类型：Continental / Oceanic / Either；运动方向由两点确定；每板块唯一颜色 |
| 地理区域 | `page-11.txt:76-78` | 由地质、高程剖面、生物群系、土壤条件等聚类的子集；河流自成一类 |
| 地图模式 | `page-9.txt:38`；`page-11.txt:86` | 可由 Lua 注册自定义地图模式；列表可排序 |

**精炼引用（作者原话，页面可核）**：

```text
"Gleba uses the geostrophic wind approximation to restate the problem of wind
prediction in the language of predicting movements of high and low pressure
areas, rather than solving the full set of navier stokes equations."
                                    —— page-12.txt:72
```

```text
"in this context, world topology is just the shape of the graph of tiles and
their neighborhoods. ... my algorithms work more or less the same regardless
of whether tiles are hexagons with 6 neighbors each, squares with 4 neighbors,
squares with 8 neighbors, an irregular voronoi graph, or something even more
exotic."
                                    —— thread-13.body.txt:26-27
```

## 7. 架构范式与解耦机制

- **拓扑解耦**：见 §1.3。把"网格形状/邻接关系"抽象为图，使同一套生成算法可在六边形、方形、Voronoi 上运行并互相对照（`thread-13.body.txt:26-27`）。这是 Gleba 页面透露的最重要的架构决策。
- **渲染与模拟解耦（[推断]）**：同一世界可同时用 2D 地图（等距圆柱/兰伯特/Hammer 导出，`page-13.txt:34`）与 3D 球形渲染器（`page-12.txt:84`）呈现，3D 视图有独立的移动速度/物理/碰撞体渲染；作者说 3D 渲染器与第一人称控制是 v0.0.1 之前约一个半月的工作量（`thread-13.body.txt:16-18`）。
- **数据驱动**：世界参数滑块 + 文本输入（`page-11.txt:74`）+ define 文件（`thread-12.body.txt:12`）；"options screen" 被设计成可模组化（"Setting it up in a moddable way took some time"，`page-13.txt:32`）。
- **模组分层**：v0.3.0 支持把 mod 作为独立脚本加载（`page-11.txt:86`）；v0.3.2 起 Lua 可注册地图模式（`page-9.txt:38`）；v0.3.4 气候数据进入 modding API（`page-7.txt:32`）。[推断] 模组 API 以 Lua 脚本 + 数据表为主，类似 SotE 的 Lua 路线，但 Gleba 的世界生成核心应为编译语言（Rust）。
- **避免"系统爆炸"**：页面未直接讨论。可观察的是作者用"先生成底层数据、再在其上做分区与推断"的层级法（地理区域→法理省份→AI 方向），并把社会模拟放到最后（`page-11.txt:76-78`、`page-5.txt:42`）。

## 8. 性能优化、并发与 GPU

页面给出的性能相关信息全部是设计目标或定性表述，无 benchmark 数字：

- **目标**：理想情况能在"Google Pixel phone"级设备运行、高帧率（`page-15.txt:38`）。
- **气候性能**：用地转风近似替代完整 Navier-Stokes，"everything runs extremely quickly, and the climate simulation isn't much slower than it used to be, in spite of being way better than before"（`page-12.txt:72`）；作者自评"the best available climate model for its computational budget"（`page-12.txt:62`）。
- **参数调优换速度**：模型"highly tuned to a specific set of parameters - this is what makes them fast"，超出参数范围（如更大行星）会失真（`thread-09.body.txt:6-7`）。
- **内存**：v0.1.1 "optimized subtile world topology for lower memory use"（`page-13.txt:38`）。
- **world upscaling**：v0.1.1 开始做、尚未合入（`page-13.txt:38`）；[推断] 用于在需要局部高分辨率时按需细化，类似 LOD。
- **3D**：实验性 3D 渲染器支持"Earth sized planets in real scale"（`page-1.txt:52`）；v0.3.5 可开关大气渲染（`page-6.txt:30`）。
- **网络**：支持 1–32 人观览生成的行星（`page-1.txt:56,104`），修复过 3D 世界的网络问题（`page-13.txt:38`）。
- 未见多线程、SIMD、GPU 计算或并发调度的任何说明。

## 9. 存档、序列化、数据驱动与 Mod

- **define 文件**：即"存档/世界定义"——包含某世界全部生成设置（`thread-12.body.txt:12`）。社区实测的兼容性事实（[玩家自述]）：0.3.1/0.3.0 的 define 载入 0.3.2 会崩溃；0.3.2 的 define 可载入 0.2.1；再往低版本因 `plate_count` 变更失败；手工修改后可载入 0.1.2（`thread-12.body.txt:12`）。
- **兼容性策略（v0.3.3）**："Allowed loading of defines from old versions by automatically filling missing features with default values"、"Improved cross compatibility between defines from different versions"（`page-8.txt:28,36`）。[推断] define 是可扩展的结构化数据（键值/表），缺失键用默认值填充；格式本身页面未明说（可能是 JSON 或自定义文本）。
- **地图导出**：等距圆柱、兰伯特方位等积（Lambert azimuthal equal-area）、Hammer（`page-13.txt:34`）；v0.1.1 起导出时弹出文件对话框，Shift+点击保留旧默认路径行为（`page-13.txt:36`）；导出默认目录见 `thread-02.body.txt:7`；支持经纬度/本初子午线偏移（v0.3.0，`thread-01.body.txt:80`）。
- **Mod**：见 §7。v0.3.2 "Mapmode modding support, with new exposed functions to create custom mapmodes with Lua"（`page-9.txt:38`）；v0.3.3 暴露 `game.topo`（tile 邻居与经纬度）与土壤渗透率（`page-8.txt:32-34`）；v0.3.4 暴露气候数据（`page-7.txt:32`）。
- **确定性/种子**：社区提到 define 可"adding proper seed with the text editor"（`thread-12.body.txt:12`），说明有 seed 字段；页面未说明 RNG/确定性保证。

## 10. 表现层与交互/网络

- **地图模式**：风、洋流（动画）、ITCZ（7 月红/1 月蓝）、STHZ、极锋、平均/1 月/7 月温度/降水/湿度、内流盆地、真实色彩、Debug color、Political、卫星视图（`page-12.txt:62-76`、`page-8.txt:38`、`page-10.txt:32`、`page-11.txt:60`、`page-6.txt:32`、`page-1.txt:54`）；检查器中的地图模式可排序（`page-11.txt:86`）。
- **3D**：球形行星渲染器（v0.3.0），可一键切回 2D 地图（`page-12.txt:84`）；大气渲染开关（v0.3.5，`page-6.txt:30`）；碰撞体渲染 F5（`page-1.txt:60`）；中键拖动相机（`page-12.txt:44`）；WASD+E/Q 移动缩放、F1 显示 tile 变量、F10 全屏、滚轮调 3D 移动速度、Shift 加速、Backspace 返回主菜单（`page-1.txt:60-74`）。
- **UI**：v0.3.0 大改版（主菜单背景与 logo、选项界面、UI 皮肤、音乐与音效、键盘输入世界参数，`page-11.txt:44-74`）；tile 检查器有多个标签页（`page-14.txt:42`）。
- **网络**：观览生成的行星（`page-1.txt:56`）；1–32 人；本地/服务器/Ad-hoc（`page-1.txt:102-104`）。未提及同步模型、预测回滚或权威服务器细节。
- **地图导出/数据导出**：风/洋流方向暂不可导出（`thread-16.body.txt:6`）；社区希望 GeoJSON 导出（`thread-01.body.txt:80`）；subtile/region 地图导出疑似未完成（`thread-20.body.txt:3`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：Gleba 是"生成器"，自研目标若是《WorldBox》式可交互沙盒，以下条目按"生成管线可借"与"模拟架构可借"两类给出。适配代价按 S/M/L 估计。

### Must

1. **拓扑无关的 tile 图抽象** — 为什么：Gleba 的全部算法不绑定六边形/方形，使网格选型可延后、可对比（`thread-13.body.txt:26-27`）。落地：定义 `TileGraph { neighbors(tile): [TileId], latlon(tile): (lat, lon) }`，所有扩散/邻域/气候平流只调此接口；伪代码 `for t in tiles: for n in graph.neighbors(t): flux += ...`。代价 M。
2. **"气压带→地转风→降水"的轻量气候链** — 为什么：避免解 Navier-Stokes 也能得到季节风带与雨影，性能接近旧模型（`page-12.txt:72-78`、`page-11.txt:68`）。落地：年内 12 个时间片；每片按纬度+季节算 ITCZ/STHZ/PF 位置 → 高低压场 → 地转风 → 水汽输送与地形抬升（雨影）→ 温度/降水。代价 M–L。
3. **三条互斥的地图导入工作流** — 为什么：让玩家在"完全随机 / 给地壳与板块 / 给成品高度图只要气候"之间选，避免半套数据自相矛盾（`thread-17.body.txt:17-18,29-32`、`thread-19.body.txt:6-7`）。落地：导入向导先选模式，UI 只启用该模式需要的输入；heightmap 模式下禁用板块/生态生成并显式提示"仅气候"。代价 S。
4. **"define" 世界定义文件 + 缺失字段默认值填充** — 为什么：社区能跨版本分享同一世界并做版本对照（`thread-12.body.txt:12`、`page-8.txt:28`）。落地：世界参数全部序列化进一个带版本号的结构；读取时按 schema 填默认值；写迁移函数。代价 S–M。
5. **地图模式注册 API（Lua/脚本）** — 为什么：作者用少量暴露函数（邻居、经纬度、土壤渗透率、气候）就支撑了社区自定义地图模式（`page-9.txt:38`、`page-8.txt:32-34`、`page-7.txt:32`）。落地：`register_mapmode(name, fn(tile)->color)` 暴露只读 tile 视图。代价 S。

### Should

6. **"地理区域/流域"作为一级对象** — 为什么：Gleba 把河流设为独立 region，意在让国界沿河（`page-11.txt:76-78`）；对 WorldBox 式国家扩张/边界很实用。落地：先用高程+气候+土壤聚类出 region，再让河流穿越/切开 region，国家扩张代价函数对沿河边界加权。代价 M。
7. **12 采样/年的季节气候** — 为什么：2 采样在热带 ITCZ 迁移上有离散误差（`page-11.txt:68`、`thread-11.body.txt:9-10`）。落地：气候数组按 [12][tile] 存储或用主谐波压缩；只对温度/降水做 12 期，风压带可按 4 季插值。代价 M。
8. **全球温度异常作为独立标量** — 为什么：作者把它从湿度改到温度（`page-14.txt:38`），且玩家要求可调（`thread-06.body.txt:6`）。落地：`climate.tempOffset` 在气候管线末端统一加到温度，不污染湿度。代价 S。
9. **环境可能论：资源/可耕地上限刻意稀缺** — 为什么：Gleba 刻意让可驯化野生植物区很少（`page-11.txt:80`），并自述环境可能论是设计核心（`thread-08.body.txt:64`）。落地：把"潜在可耕性"与"已开发农耕"分两张图，文明落点只作概率加权而非硬约束。代价 S。
10. **侵蚀分热侵蚀与水力侵蚀** — 为什么：v0.3.3 专门修"thermal erosion being too strong on coasts"（`page-8.txt:40`），说明两类侵蚀分开建模。落地：`erosion_fluvial`（汇流累积量驱动）与 `erosion_thermal`（坡度阈值+海岸衰减）。代价 M。
11. **导入引导图（crustmap/platemap）的像素级约束** — 为什么：Gleba 用"每板块唯一颜色、无抗锯齿"的简单规则换取可控性（`thread-15.body.txt:10-14`）。落地：导入时检测颜色种类/边界平滑度并给出可读报错。代价 S。

### Nice

12. **地幔上涌（superswell）/大岩浆省（LIP）作为板块级事件** — 为什么：解释"非洲为何更高"这类大陆尺度隆起（`page-12.txt:80`、`page-7.txt:28`）。落地：在板块图上放一个热柱点，叠加宽高斯隆起并降低岩石圈厚度。代价 M。
13. **内流盆地与甜/咸水湖分类** — 为什么：Gleba 为内流湖单独做了地图模式与渗漏修复（`page-10.txt:32-34`、`page-11.txt:58`）。落地：河流终点若不入海则标 endorheic，盐度随蒸发累积上升。代价 S。
14. **含水层（依赖基岩孔隙度/水流/土壤渗透率）** — 为什么：把地下水与岩性、土壤打通（`page-9.txt:28`）。落地：`aquifer_depth/thickness = f(porosity, waterflow, permeability)`。代价 M。
15. **珊瑚礁作为浅暖水造岛机制** — 为什么：解决热带缺小岛的问题（`thread-10.body.txt:4-5`）。落地：深度<阈值且年均温>阈值处概率生成浅滩/小岛。代价 S。
16. **"真实色彩"地图模式** — 为什么：作者称其是新默认且"huge improvement"（`page-11.txt:60`）。落地：由高程/温度/降水/植被覆盖率直接映射到调色板。代价 S。
17. **地图导出多投影** — 为什么：等距圆柱/兰伯特等积/Hammer（`page-13.txt:34`）。落地：导出时做投影变换，非生成管线必需。代价 S。
18. **恒星系吸积（Nice 模型启发）** — 为什么：可生成多行星/卫星/气体巨行星（`page-11.txt:38`）。对 WorldBox 式单星球游戏是加分项而非必需。代价 L。

## 12. 避坑、失败教训与未竟之处

1. **不要照抄"参数硬调"的黑箱**：作者明说模型高度调参以换速度，参数越界就失真，且没有测试过更大行星（`thread-09.body.txt:6-7`）。若自研要支持多尺度，需把可调范围写成显式约束并做边界测试。
2. **气候带不能用纯纬度过滤器**：作者点名 SotE 与 Gleba 早期用"naive, latitude based detection filters"（`page-12.txt:78`），且 2 采样/年导致 ITCZ 分辨率过低、STHZ 过高原断裂（`thread-11.body.txt:3-5,9-10`）。季节采样与风/洋流驱动的分类是修正方向。
3. **导入数据"只给一半"会自相矛盾**：heightmap 导入曾让玩家误以为需要同时给板块/地壳图，作者承认 UI 组织可能需要改进（`thread-17.body.txt:17-18,28-32`）；且 v0.3 起 heightmap 世界只生成气候、其余是随机占位，玩家遇到"全是沙漠"（`thread-01.body.txt:83-88`）。
4. **旧 define 崩溃问题**：0.3.1/0.3.0 的 define 载入 0.3.2 直接崩溃（`thread-12.body.txt:12`）；v0.3.3 才做默认值补全。教训：世界定义文件要带 schema 版本并在读取端容错。
5. **文件路径与字符编码**：Windows 默认导出到 AppData 深处导致玩家找不到（`page-13.txt:36` 改为文件对话框）；非拉丁字符 OS 用户名导致无法启动（`page-10.txt:30`）；Linux 旧 glibc 崩溃（`page-7.txt:36`）。跨平台路径/编码要在早期处理。
6. **未竟/半成品**：subtile/region 地图导出疑似未实现（`thread-20.body.txt:3`）；风/洋流方向不可导出（`thread-16.body.txt:6`）；world upscaling 自 v0.1.1 起长期未合入（`page-13.txt:38`）；3D 视图仍是 tech demo（`thread-01.body.txt:23`）；无 Mac 版（`thread-03.body.txt:6`）；恒星/轨道参数不可调（`thread-04.body.txt:12`）。
7. **气候调参回归**：v0.3.5 修复风带后"temporarily lost Dw* climates"（`page-6.txt:28`），说明生物群系/气候分类需要回归测试集（作者反复以"印度、加拿大、中国不再过干"作为对照）。
8. **"不要照抄"清单**：不要照抄闭源实现（不可得）；不要把 SotE 的"每 tile 植被百分比+树高+苔藓"细节当作 Gleba 已有；不要把 SotE 0.3 的规划（经济/宗教/语言等）当作 Gleba 的路线图；不要把社区设想（多行星探索、GeoJSON 导出等）当作已实现功能。

## 13. 关键页面/证据导读路径（无公开源码）

1. `web_refs/w01-gleba-itch/page-1.txt:30-58` — 主页"Current features"清单（13 条），一页看全生成管线覆盖面。
2. `web_refs/w01-gleba-itch/page-15.txt:30-44` — Devlog #1：项目愿景、性能目标、与前作关系。
3. `web_refs/w01-gleba-itch/page-15.txt:62-70` — "deep simulation 为对话提供上下文"的核心假设。
4. `web_refs/w01-gleba-itch/page-12.txt:72-78` — 地转风近似、STHZ/PF、放弃纬度过滤器的气候重写。
5. `web_refs/w01-gleba-itch/page-11.txt:38-54` — v0.3.0 变更总表（太阳系、雨影、12 采样、地理区域、社会雏形）。
6. `web_refs/w01-gleba-itch/page-11.txt:76-84` — 地理区域/河流自成一类/农耕与可驯化植物分区。
7. `web_refs/w01-gleba-itch/page-13.txt:30-38` — 板块运动导入、地图投影、subtile 优化与 upscaling。
8. `web_refs/w01-gleba-itch/page-9.txt:28-40` — 含水层、珊瑚礁、青藏高原、Lua 地图模式。
9. `web_refs/w01-gleba-itch/page-8.txt:28-40` — define 兼容、`game.topo`/土壤渗透率 Lua 绑定、热侵蚀修复。
10. `web_refs/w01-gleba-itch/page-5.txt:30-42` — 最新补丁与 0.4 方向。
11. `web_refs/w01-gleba-itch/thread-13.body.txt:16-27` — 拓扑无关算法、项目时间线。
12. `web_refs/w01-gleba-itch/thread-15.body.txt:5-22` — crustmap/platemap 导入教程与常见坑。
13. `web_refs/w01-gleba-itch/thread-17.body.txt:17-18,28-32` — 三种互斥导入工作流；heightmap 只出气候。
14. `web_refs/w01-gleba-itch/thread-09.body.txt:6-7` — 行星尺度上限与"调参换速度"。
15. `web_refs/w01-gleba-itch/thread-08.body.txt:8-64` — 参考书目与环境可能论。
16. `web_refs/w01-gleba-itch/thread-12.body.txt:12` — define 兼容性与版本演进（含无 devlog 的 0.1.2/0.1.3/0.2.0/0.2.1）。
17. `web_refs/w01-gleba-itch/thread-07.body.txt:6` — 闭源声明与 Steam 计划。
18. `web_refs/w01-gleba-itch/sote-page.txt:20,44-62` — SotE 停止开发、Gleba 作为继任；SotE 0.2 特性清单。
19. `web_refs/w01-gleba-itch/sote-readme.md:5,33-39,83` — SongsOfFOSS 不含世界生成器；废弃特性；洋流"静态模型"。
20. `web_refs/w01-gleba-itch/page-2.rss` — 11 篇 devlog 的日期与摘要（版本时间线）。

## 14. 局限与未验证项

- **无源码**：Gleba 闭源，所有"算法/数据结构/性能"只能停留在作者自述层面；公式、参数名、迭代次数、复杂度、并发方式全部未知。
- **图片内容不可读**：devlog 中大量截图/示意图（风带红蓝、洋流动画、ITCZ 地图、Debug color、太阳系等）只有 URL 无文字说明（`page-11.txt:26`、`page-12.txt:66-70`），本报告只能引用作者文字，不能核对图示细节。
- **未抓到的来源**：Reddit r/gleba、Mastodon @calandiel、SotE Miraheze Wiki 均返回拦截/登录页（403 或 "Welcome to Reddit"），未能取得内容；WebSearch 工具在本会话不可用，改用 DuckDuckGo HTML 搜索，未发现除 itch 外的官方博客或 YouTube 开发日志（见 `INDEX.md` 抓取失败记录）。Bilibili 有第三方介绍视频（BV1r7c2znERs），未作为事实来源。
- **社区数据为玩家自述**：版本对照（thread-12）、气候误差（thread-11）、导出失败（thread-20）等为玩家报告，作者仅部分确认。
- **版本号断档**：v0.1.2、v0.1.3、v0.2.0、v0.2.1 无独立 devlog，其内容只能由 Devlog #3/#4 的"since v0.1.0 / vs 0.2.1"与玩家对照帖间接得知。
- **推断项**：Godot+Rust 分工方式、define 文件格式、subtile/upscaling 实现、气候/生态的数学细节均为 `[推断]`，未经证实。
- **时效性**：抓取于 2026-12-17；v0.3.6 为 2026-09-02 发布，作者计划 0.4 转向资源生成与社会模拟，截至抓取日页面未见 0.4 发布。
