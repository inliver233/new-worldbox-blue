# ESSENCE — w01-gleba-itch（Gleba 精华条目）

> 每条注明类型：`[自述]`（作者/页面原话或直接转述）、`[推断]`、`[玩家]`。锚点位于 `web_refs/w01-gleba-itch/`。

1. **[自述] 地转风近似替代完整 Navier-Stokes 是 Gleba 气候模型的核心取舍。** 作者称用"预测高低压区移动"重述风场预测，使气候模拟比旧版不慢多少却"way better"，并自评"may even be the best available climate model for its computational budget"，点名 ExoPlaSim 为重替代、Songs of the Eons 与 ClimaSim 的气候"just not good enough"（`page-12.txt:62,72`）。
2. **[自述] 气候带由季节风与洋流格局分类，而非纬度过滤器。** 作者明确说弃用 SotE 与 Gleba 早期"naive, latitude based detection filters"（`page-12.txt:78`）；ITCZ/STHZ/极锋有独立地图模式并驱动气压场（`page-12.txt:74-76`）。
3. **[自述] 年内采样从 2 次提升到 12 次，直接针对 ITCZ 季节迁移的离散误差；但作者承认大高原与 STHZ/ITCZ 交互仍需修正。**（`page-11.txt:68`、`thread-11.body.txt:9-10`）。
4. **[自述] 拓扑无关（topology agnostic）的 tile 图是核心架构。** 算法在六边形 6 邻、方形 4/8 邻、不规则 Voronoi 等"work more or less the same"，tile 图被定义为"graph of tiles and their neighborhoods"（`thread-13.body.txt:26-27`）。
5. **[自述] 三条互斥的地图导入工作流。** 不导入随机 / crustmap+platemap / heightmap 只出气候；heightmap 世界其余字段是随机占位，因为生物群系需要基岩与土壤质地/深度/肥力而无法从高度图一致生成（`thread-17.body.txt:17-18,28-32`、`thread-01.body.txt:86-88`）。
6. **[自述] 项目目标是"科学准确"但受终端设备约束。** 理想能在类 Google Pixel 手机上运行、高帧率、1:1 地球尺度；作者承认 niche 并承诺长期免费（`page-15.txt:38,44`）。
7. **[自述] 做深模拟的核心理由是"给程序化对话提供上下文"。** 作者以南风《Season Unending》为例，认为没有文化规范、职业、地理阻隔等上下文就无法生成不扁平的对话（`page-15.txt:48-68`）。
8. **[自述] 长期愿景是第一人称开放世界 RPG 叠加 4X/大战略终局**（征兵行军、外交、收税、建教堂），以解决"RPG 循环结束太早"（`page-15.txt:73-79`）；当前仍是 worldbuilding tool（`page-15.txt:70`）。
9. **[自述] 环境可能论（而非环境决定论）是整体设计核心**；作者推荐《The Dawn of Everything》，并在 v0.3.0 刻意让可驯化野生植物区很少、野生产量远低于驯化后代（`thread-08.body.txt:64`、`page-11.txt:80-84`）。
10. **[自述] 模型是"调参换速度"的：** 高度针对特定参数调优，行星半径上限约 1.25–1.5 地球半径（未测），下限计划锁到火星大小；恒星/轨道参数暂不可调（`thread-09.body.txt:6-7`、`thread-04.body.txt:12`）。
11. **[自述] 地理区域/流域是社会层的前置数据结构：** regions/areas 按地质、高程剖面、生物群系、土壤条件聚类；河流自成一类，意在引导国界落在主要河流；未来作为"de jure province"供 AI 判断扩张方向（`page-11.txt:76-78`）。
12. **[自述] 恒星系是 v0.3.0 的扩展：** 用受 Nice 模型启发的吸积模拟生成带卫星的气体巨行星与有/无大气的岩质行星（`page-11.txt:38,62-66`）。
13. **[自述] 地质新增：** 地幔上涌（解释非洲异常高）、重做地壳扭曲（减少 blob 大陆）、大岩浆省（LIP）、青藏高原边缘更陡+频率滑块、深部岩浆冷却与岩石分类、碎屑沉积岩频率修复（`page-12.txt:38-40,80-82`、`page-7.txt:28-30`、`page-9.txt:32-34`、`page-1.txt:42`）。
14. **[自述] 水文新增：** 甜/咸水湖、内流盆地+湖渗漏、依赖基岩孔隙度/水流/土壤渗透率的含水层、浅暖水珊瑚礁、海冰拆接地/非接地、末次冰盛期海平面参数（`page-11.txt:58`、`page-10.txt:32-34`、`page-9.txt:28-30`、`page-5.txt:38`、`thread-15.body.txt:8`）。
15. **[自述] define 文件跨版本容错的演进：** v0.3.3 起自动用默认值补全旧 define 缺失字段；此前玩家实测跨版本会崩溃、`plate_count` 变更导致低版本读不了（`page-8.txt:28,36`、`thread-12.body.txt:12`）。
16. **[自述] Lua 模组 API 的推进路径：** v0.3.0 独立脚本 mod → v0.3.2 Lua 自定义地图模式 → v0.3.3 `game.topo`（邻居+经纬度）与土壤渗透率 → v0.3.4 气候数据（`page-11.txt:86`、`page-9.txt:38`、`page-8.txt:32-34`、`page-7.txt:32`）。
17. **[自述] 技术栈：** Godot + Rust（Made with 列表），3D 碰撞体渲染、物理、网络 1–32 人观览行星；无 Mac（无 Apple 硬件、依赖不能交叉编译）（`page-1.txt:92,102-104,68`、`thread-03.body.txt:6`）。
18. **[自述] 时间线：** 2025-11-29 首发 v0.0.1；2026-03-08 气候重写大版本；2026-06-28 v0.3.0；2026-09-02 v0.3.6，之后专注 0.4 资源生成与社会模拟；作者称"we're nearing the end of the 'proof of concept' / 'technology demo' stage"（`page-2.rss`、`page-11.txt:88`、`page-5.txt:42`）。
19. **[自述] SotE 关系：** SotE 停止活跃开发，Calandiel 开继任项目 Gleba；作者自评"better, faster, and not nearly as crash prone"；SongsOfFOSS 是 Lua 写的 0.3 未发布版 FOSS 源码，**不含原始世界生成器**（`sote-page.txt:20`、`page-15.txt:32`、`sote-readme.md:5`）。
20. **[自述] 参考书目：** 气候（Vallis、ExoPlaSim/Planet Simulator、qgs、Molteni）、人口学、经济学、地质（De Re Metallica、Microplate tectonics）、狩猎采集（Kelly）；作者反对"grand histories"式简化（`thread-08.body.txt:8-64`）。
21. **[玩家] 已知缺陷与未竟：** ITCZ/STHZ 过高原断裂（`thread-11.body.txt:3-5`）；subtile/region 地图导出为纯紫图（`thread-20.body.txt:3`）；风/流方向不可导出（`thread-16.body.txt:6`）；v0.3.5 暂失 Dw* 气候（`page-6.txt:28`）；world upscaling 自 v0.1.1 未合入（`page-13.txt:38`）；3D 视图仍是 tech demo（`thread-01.body.txt:23`）。
22. **[推断] 分工架构：** Godot 负责渲染/UI/网络，Rust 负责重计算生成核心，Lua 作为模组脚本层；证据为 Made with 列表 + Godot userdata 路径 + Lua API 暴露（`page-1.txt:92`、`thread-02.body.txt:7`、`page-8.txt:32-34`）。
23. **[推断] 植被模型可能在重写中做了简化：** SotE 0.2 页面列出每 tile 覆盖百分比+树高+苔藓→有机质，Gleba 主页只列草/灌木/针叶/阔叶；作者在 v0.3.0 后仍称要 overhaul plant growth（`sote-page.txt:54,56`、`page-1.txt:46`、`page-12.txt:86`）。
24. **[归纳] 对自研最有价值的可迁移点：** 拓扑无关 tile 图接口；地转风+12 采样气候链；三条互斥导入工作流；define schema 容错；地理区域/河流作独立分区供 AI 边界使用；潜在可耕性与已开发农耕分层（环境可能论）（见 REPORT §11）。
