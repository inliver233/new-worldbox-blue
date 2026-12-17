# 37-procgen-links 精华提炼卡（ESSENCE）

> 说明：本项目不是代码仓库，而是一份 **42 条链接的程序化生成清单**（`repos/37-procgen-links/README.md:1-56`，单文件、56 行，commit `f2e42dd`，2026-03-08）。因此本卡提炼的是“清单的组织方式 + 清单所指向的高价值外部资料所承载的机制”。所有锚点均指向仓库 README 行号或本报告持久化的抽取正文（`external/_extracted/*.md`），不引用未抓取内容。

---

### 精华 1：三层分类法——资源库 → 从业者博客 → 专题技术簇

- **机制**：README 用四个二级标题组织 42 个链接：`Link Collections / Wikis`（5 条，`README.md:4-10`）、`ProcGen Practitioner Blogs`（11 条，`README.md:12-24`）、`World Generation`（26 条，`README.md:26-56`，内部分为 `Procedural History` 含 `Social Simulation` 子类、`Fibonacci Sphere`、`Square tiled planet` 三个小簇，并在末尾放“独立工具/文章 + 6 个 Shadertoy 子链接”）。
- **为什么有效**：第一层指向“索引的索引”（PCG Wiki、RogueBasin、Amit Patel 的 Pinboard、resources.json、nikiv wiki），第二层锁定持续产出的一手作者（Red Blob、Here Dragons Abound、BorisTheBrave 等 11 人），第三层才是具体算法与项目。检索时可先走索引，再落到作者，最后定位文章，避免在 42 个平铺 URL 中乱翻。
- **可迁移模式**：任何内部知识库/资料库都可以采用 `{Collections, Practitioners, Topics{History, Society, Geometry, Rendering}}` 的三层目录；每个条目可加 `kind ∈ {collection, blog, article, repo, tool, video, demo}`。
- **适用边界与代价**：分类偏“世界生成/行星几何”，对叙事、AI、经济等主题覆盖很弱（`Narrative` 只在 resources.json 标签中出现 11 次，README 无专门分类）；且 README 没有标签、摘要、日期，分类只到二级标题。
- **对自研 WorldBox-like 的落点**：自研的知识库/策划文档也应按“入口→作者→专题”组织，并强制每条有 `checked_at`（本报告实测 `README.md:8` 已 402、`README.md:51-56` 403、`README.md:18` 已改名）。

---

### 精华 2：机器可读清单的 schema——`resources.json` 的字段与缺口

- **机制**：`README.md:6` 指向 ArdorDeosis/procgenspace 的 `resources.json`（308 条）：字段 `title`/`url`（308/308）、`medium`（285）、`tags`（282）、`game`（44）、`pdf`（24）；medium 取值 Article 135、Talk 66（54+12）、Video 50、Paper 31、缺失 23、Book 2、Resource 1；41 个不同标签，Top 为 Terrain 45、Houdini 28、Dungeon 27、Noise 24（`external/25-procgenspace-resources-json.md`）。
- **为什么有效**：同一套字段可被程序过滤（如只看 `tags` 含 `Erosion` 的 18 条，或 `medium=Paper` 的 31 条），比 README 的纯文本列表更利于检索。
- **可迁移模式**：清单条目 schema 建议为 `{title, url, kind, tags[], game?, author?, year?, description, checked_at, http_status, read_priority, local_snapshot?}`。本报告在 `tools/links.tsv` 与 `external/_status.md` 中示范了这套字段的最小版本。
- **适用边界与代价**：原 schema **无 description、无日期、无校验状态**，tags 还有大小写不一致（`talk` vs `Talk`）和拼写错误（`Evolutionary Algoritms`）；仍需人工阅读才能判断价值。
- **对自研 WorldBox-like 的落点**：内部“世界生成参考资料表”直接采用 JSON/CSV + 可选 `description`；CI 定期跑 HTTP 检查与 Wayback 存档，输出类似 `external/_status.md` 的健康报告。

---

### 精华 3：球面 Delaunay——“改输入数据而非改算法”

- **机制**：Red Blob《Delaunay+Voronoi on a sphere》（`README.md:38`）把球面点先用**立体投影**投到无限平面（北半球在单位圆内、南半球在圆外），原样运行 2D Delaunay 库（Delaunator），再将结果投回球面；凸包在南极卷成洞，再在南极补点缝合（`external/_extracted/38.md:23-39`）。
- **为什么有效**：作者总结为“instead of modifying an algorithm, you can often modify the input data, run an unmodified algorithm, and then modify the output data”（`external/_extracted/38.md:26`）。这样可复用久经考验的 2D 库，而不用自写球面计算几何。
- **可迁移模式**：① 球面/环面/六边形等非平面网格先做“同胚变换→标准算法→逆变换”；② 球面 Voronoi 实际用三角形**质心**而非外心，保证边长合理、便于沿边放道路/河流（`external/_extracted/38.md:53`）。
- **适用边界与代价**：南极补点会多出一个不在原集合的点（作者说 50 万点规模下可接受，`external/_extracted/38.md:39`）；极点附近图案与别处不同；10 万点 demo 已偏慢（`external/_extracted/38.md:57`）。还依赖球面三角形外心的专门公式（`external/_extracted/38.md:47-51`）。
- **对自研 WorldBox-like 的落点**：若要做球面世界或近似均匀的多边形区域（国家/生态区），先以图（region adjacency）为世界数据核心；Delaunay 只在生成期用一次，运行时用邻接表。平面世界则不必引入这层复杂度。

---

### 精华 4：斐波那契球 + ε 偏移 + jitter——均匀不等于好看

- **机制**：`README.md:37`（Extreme Learning）给出标准斐波那契球公式 `theta = 2π·i/φ`，`phi = arccos(1-2y)`，并把 `y=i/n` 改为 `y=(i+0.5)/n` 后 `δ*` 稳定在 3.09；再引入偏移 ε：`t_i(ε)=((i+ε)/(n-1+2ε), i/φ)`，ε 按阶梯表取（n<24→0.33；24–177→1.33；177–890→3.33；890–11,000→10；11,000–39,000→27；40万–60万→75；≥60万→214），使最小最近邻指标最高到 3.35（+8%，`external/_extracted/37.md:104-199`）。平均最近邻最优则是 `ε=0.36`（`external/_extracted/37.md:219-223`）。
- **但另一条实操证据相反**：Red Blob 在真正做地图时发现“Evenly distributed points look boring!”，于是给点加随机抖动（`external/_extracted/39.md:20-26`）。
- **可迁移模式**：球面采样器应暴露 `layout ∈ {canonical, offset, jittered}` 与 `epsilon`、`jitter` 两个数值参数；生成“规则网格/槽位”用 offset 表，生成“自然地物分布”叠加 jitter。
- **适用边界与代价**：ε 阶梯表是经验值，区间 39,000–400,000 在原文表中空缺；补极点方案只提升 ≤0.2%（`external/_extracted/37.md:207-211`）；jitter 会破坏最小间距保证，可能造成局部过密。
- **对自研 WorldBox-like 的落点**：用于星图/星球表面初始点、气候采样站、资源矿点分布；平面地图则用 jittered grid 或蓝噪声即可。

---

### 精华 5：立方体球（QuadCube）与跨面坐标/朝向

- **机制**：
  - Acko 选 quadcube：立方体 6 面各分规则网格，点从中心投影到外接球；数学简单、反向映射由 GPU 原生支持，且适合按“面+x/y”索引（`external/_extracted/44.md:30-42`）。
  - Red Blob 给出柏拉图立体对比（二十面体 12 个 60° 奇点最常用；四面体可用单一 (x,y) 坐标并支持方形瓦片，`external/_extracted/41.md:27-36`）；立方体跨面用“行/列面编号 + 面内 (x,y) + 朝向(0..3)”，跨面只有三类转换（`external/_extracted/41.md:66-73`）。
  - Red Blob Planetary Dungeon 给出全局 tile id：`id = face·N² + x·N + y`（`external/_extracted/42.md:22-47`），跨面 `wrapTileId` 先取模再按朝向旋转 `[y,N-1-x]` 等，双轴同时越界直接抛错并靠“房间小+避开角落”回避（`external/_extracted/42.md:189-314`）。
  - Catlike Coding 给出比简单归一化更均匀的替代映射公式与代码（`external/_extracted/43.md:638-686`）。
  - Willmott 补上 Spore 的工程结论：该投影保证 cube map 空间里的直线是球面大圆，所以玩法操作基本退化为 2.5D 平面 + 跨面 wrap（`external/_extracted/46.md:26`）。
- **为什么有效**：把球面拓扑问题变成 6 个方形网格 + 有限跨面规则，可复用平面网格算法（BFS、寻路、LOD、流式加载）。
- **可迁移模式**：网格坐标 = `(face, x, y, orientation?)`；存档用整数 tile id；跨面函数独立成 `neighbor(tile, dir) → tile'`；渲染面参数化为 6 个 `Side{uvOrigin,uVector,vVector,normal,tangent}`（`external/_extracted/43.md:90-92`）。
- **适用边界与代价**：面积/长宽/角度失真不可兼得（`external/_extracted/41.md:92`），角点处格距严重变形（`external/_extracted/43.md:632`）；跨面同时越界/极点处会出现不连续与方向歧义（`external/_extracted/42.md:257-314,326-368`）。对以“每格资源/人口承载力”为玩法核心的模拟，失真必须显式校正或按球面距离计算。
- **对自研 WorldBox-like 的落点**：若第一阶段只做平面世界，保留 `chunkId/tileId` 整数化与“朝向”概念即可；球面阶段再引入 cube-sphere，tile id 编码与跨面表可直接照抄。

---

### 精华 6：板块构造的最小实现——随机填充 + 边界阈值 + 距离场插值

- **机制**：Red Blob 星球生成（`README.md:39`）：在 Voronoi 区域中随机选 N（10–50）个板块种子，用“随机填充”（从队列随机取元素扩展）而非 BFS 来划分板块（`external/_extracted/39.md:40-122`）；给每板块随机方向向量，比较边界区域运动导致距离变小/变大，仅当 `Δdistance < -0.75` 时造山（`external/_extracted/39.md:132-160`）；板块内部用三距离场插值，板块中心先设 ocean/coastline 改善结果（`external/_extracted/39.md:149,166`）。
- **其他可对照公式**：davidar 用“类似 DLA 无扩散”的聚合模型生长板块，板块以整像素离散时间步移动（随机时刻保持平均速度），碰撞处抬升再用热侵蚀扩散（`external/_extracted/50.md:62-70`）；forhinhexes 列出板块边界类型→地貌的字典表（`external/_extracted/92.md:3-11`）。
- **为什么有效**：只用图上的随机填充+阈值+方向向量，就能得到“有山脉带、有海岸线”的大陆分布，计算廉价、全是局部规则，便于并行/增量。
- **可迁移模式**：`plate[region] = id`、`plateVelocity[id] = vec2`、`boundaryStress(a,b) → landform` 规则表；阈值、板块数、海洋比例作为配置参数。
- **适用边界与代价**：Red Blob 自承代码有 bug 且参数围绕 bug 调校，`-0.75` 是任意值（`external/_extracted/39.md:162,170`）；初版任何微小运动都会触发造山，导致“每块板块都有陆地边界”（`external/_extracted/39.md:151`）；板块数增大时海洋偏多（`external/_extracted/39.md:228`）。davidar 的像素步进会带来各向异性（只水平/垂直移动整像素，`external/_extracted/50.md:66`）。
- **对自研 WorldBox-like 的落点**：可直接做成“地块+板块”的极简造山模块；先以“阈值化造山”上线，等玩法稳定再替换/调参。参数要放进数据文件供 Mod 调整。

---

### 精华 7：全流程行星公式链——从陨击到气候再到 Lotka–Volterra

- **机制**：David A. Roberts 的 GLSL 星球模拟（`README.md:50`）给出可直接抄的公式：① 陨石坑高度叠加（5 层 LOD、权重 `clamp(3·0.4^i)`、`height = pow(height,3)`，`external/_extracted/50.md:23-32`）；② 陨坑 `exp(-4d)` 权重 × `sin(2π√d)`（`external/_extracted/50.md:36-54`）；③ 流功率侵蚀 `elevation -= 0.05·water^0.8·slope²`（`external/_extracted/50.md:78-82`）；④ MSLP `land: 1012.5-6cos(lat·π/45)`，`ocean: 1014.5-20cos(lat·π/30)`，季节差 `15sin(lat·π/90)` / `20sin(lat·π/35)·|lat|/90`，再高斯模糊 σ=10–15°（`external/_extracted/50.md:96-116`）；⑤ 温度 `40·tanh(2.2·exp(-0.5((lat+5·season)/30)²)) - 15 - (mslp-1012)/1.8 + 1.5·land - 4·elevation`（`external/_extracted/50.md:121-122`）；⑥ 风 `coriolis = 15·sin(lat·π/180)·(-grad.y, grad.x)`，`velocity = coriolis - grad`（`external/_extracted/50.md:127-130`）；⑦ 生态三变量 `c += 0.1·c·vec3(dx,dy,dz)`（`external/_extracted/50.md:143-147`）。
- **为什么有效**：作者用“海岸/海洋气压曲线 + 高斯模糊 + 科里奥利 + 温度公式”这些极廉价近似，组合出了肉眼可信的季风与风带；所有公式都是局部可计算的场，天然适合 GPU 或分块 CPU 更新。
- **可迁移模式**：把气候拆成 `MSLP → wind → temp/precip` 三层静态场，每层独立可替换；用 `sin/cos(lat)` 的多项式代替求解物理方程；一步 Lotka–Volterra 做生态。
- **适用边界与代价**：是“艺术近似”不是物理模拟（作者自述 `correlation is correlation`、`crude simulation`）；常数（0.05/0.8/2、1012.5 等）与分辨率绑定；GLSL 版按像素更新，CPU 移植要考虑地块数与每 tick 预算；6 个 Shadertoy 源码本次未能抓取（`README.md:51-56` 全部 403）。
- **对自研 WorldBox-like 的落点**：这是“世界环境层”的最低成本参考实现：温度/降水只需每地块 2 个 float；风/气压可低频（每月/每季）更新；侵蚀按异步/预算帧执行。先用它跑通“天气→植被→生物”，再逐步替换。

---

### 精华 8：分块 LOD 与“chunk 数据互不依赖”

- **机制**：Acko 的 Making Worlds（`README.md:44`）把每个立方体面变成四叉树，逐级四分；所有层级的 chunk 加载在 GPU，渲染时沿四叉树下行走并输出 chunk 列表；每个 chunk 自带顶点数据、彼此无数据依赖，可按需进出显存（`external/_extracted/44.md:44-58`）。Spore 的 cube map 还额外保证“cube 空间直线=球面大圆”，把玩法操作降为 2.5D 平面+跨面 wrap（`external/_extracted/46.md:26`）。
- **为什么有效**：将“细节层级”与“数据布局”解耦：LOD 只是选择渲染哪些 chunk，不触发重算；独立的 chunk 同时解决了流式加载、内存上限与并行。
- **可迁移模式**：`Chunk{level, face, x, y, meshData}`，`Quadtree(face).selectChunks(camera)`；在模拟侧可对应“地块块级脏标记 + 只更新变化块”。
- **适用边界与代价**：适合渲染，不直接解决模拟状态同步；四叉树跨面接缝处需额外处理（Willmott 的 `UpdateFaceNormalMap` 专门处理局部更新与面接缝，`external/_extracted/46.md:24`）；通道/瓦片有失真（见精华 5）。
- **对自研 WorldBox-like 的落点**：WorldBox 式像素/瓦片模拟可直接用“chunk 脏标记 + 每帧更新预算”：每块独立模拟、按可见/活跃度提高频率；存档按块读写，支撑大世界。

---

### 精华 9：两条极简环境公式——地形降水与“温度×降水”群系矩阵

- **机制**：
  - forhinhexes：地形抬升降水 `ΔP = max(0, 0.005·z − 7.6)`（z 为海拔），以及“月均温低于冰点的月份不计液态降雨”（`external/_extracted/93.md:8-13`）。
  - Azgaar：以海岸均温为基准，`温度 = coastal_temperature − (cell_height − 0.2)·20`；`海拔米 ≈ cell_height(cell_height−0.195)·4000`；降水离散为 0–9；群系矩阵 100×10 并用 `x = cell_height·100 − (coastal_temperature − modifier)/0.2`（modifier=12）平移；22 种矩形群系表（`external/_extracted/91.md:41-83`）。
  - Undiscovered Worlds：河流流量必须逐月从上游累计，不能由本地 1/7 月外推（`external/_extracted/17.md:5-7`）。
  - Earthgen：干旱度（潜在蒸散量）由温度与湿度决定并直接决定植被密度（`external/_extracted/47.md:24-26`）。
- **为什么有效**：都是 1–2 个乘加/分段公式，可在每格每 tick 或每季计算；且参数（coastal_temperature、modifier、阈值）可外置成数据，玩家/Mod 可调。
- **可迁移模式**：`biome = matrix[clamp(precip_level,0,9)][clamp(temp_index,0,99)]`，矩阵本身是数据表；高程/温度/降水/干旱度各一个 float 数组。
- **适用边界与代价**：Azgaar 作者自评分类“messy and illogical”，只适合岛屿尺度、忽略季节；forhinhexes 自承常数来源忘了；群系矩阵需 2–3 轮平滑避免棋盘效应（`external/_extracted/91.md:48,57,89`）；河流月流量存储从 2 个月膨胀到 12 个月（`external/_extracted/17.md:7`）。
- **对自研 WorldBox-like 的落点**：第一版环境系统可直接用“高度+温度+降水→矩形群系表”；把“季节”作为时间维度的扩展（每月数组或仅对河网存 12 月）。

---

### 精华 10：低精度社会模拟与历史快进——Worlds / neighborly 的抽象层级选择

- **机制**：
  - Neighborly（`README.md:33`）：用**低精度社会模拟**“数分钟内模拟数百年历史”；显式约束“只模拟一个聚落、角色一次只能一个职业、不建模实体精确位置”（`external/_extracted/33.md:22,34-38`）；ECS 架构 + `load_plugin(sim)` 插件契约（`external/_extracted/33.md:23-24,118-127`）；输出 JSON，可用 Polars 分析（`external/_extracted/33.md:31-32`）。
  - Worlds（`README.md:29`）：模拟速度 8 档，从 Max 1 Day/sec 到 Unlimited（`external/_extracted/29a.md:55-62`）；人类从单一起点扩散、群体分化并组成政体、发展语言文化（`external/_extracted/29b.md:21-24`）；高度图导入映射到 ±15000 m（`external/_extracted/29a.md:7-13`）。
  - Songs of the Eons（`README.md:31`）：分层依赖“板块→气候→水文→土壤（质地/肥力/水分/养分/深度）→植被覆盖率→资源”（`external/_extracted/31.md:31-41`）。
  - generative_agents（`README.md:35`）：env server + simulation server 双进程、一 game step=10 秒、分叉存档与回放、LLM 限流可能挂起（`external/_extracted/35.md:43-63,85,105`）。
- **为什么有效**：宏观历史层主动放弃“精确位置/逐人全职模拟”，用事件+关系+聚合属性换取 6 个数量级的时间加速；这是 WorldBox-like 宏观层（国家/文明兴衰）而不是微观层（小人）的正确抽象。
- **可迁移模式**：`Polity{territory, culture, language, tech, population}` + `Character{traits[5], relations, occupation, events[]}`；宏观 `tick = f(天/年)` 与微观格子 tick 解耦；存档即事件日志 + 属性快照。
- **适用边界与代价**：丢位置后无法直接与格子地图做“逐格生产/战斗”，需要下层代理（把宏观人口摊回格子或把格子聚合到省）；neighborly 已归档、仅单聚落；SotE 因层数多而停更；LLM 智能体成本高、不可靠（限流重启）。
- **对自研 WorldBox-like 的落点**：采用“双时钟”架构：微观（天/秒）跑格子与个体；宏观（月/年）跑聚落/政体/文化聚合；两者通过“人口/资源/事件”接口交换。

---

### 精华 11：生成器的“保守 vs 创造”与组合失败率

- **机制**：Here Dragons Abound（`README.md:15`）反思：创意型生成器只受轻约束，偶尔惊艳但常出不可接受结果；当多个生成子系统串联（城市图标 + 罗盘 + 地图…），单个系统的小失败率会被组合放大，“重跑直到满意”成本高；作者因此转向“几乎总能产出可接受结果”的保守规则，并提出给规则选项标 `{0}/{10}/{50}` 的“temperature”权重（`external/_extracted/15.md:7-28`）。
- **为什么有效**：把“生成质量”当工程指标：可接受率 × 系统数 决定总成功率；保守规则提供稳定基线，偶尔的高创意选项只是锦上添花。
- **可迁移模式**：规则系统带 `weight/temperature` 字段；或按“子系统保守度”配置；生成结果要记录失败理由供调参。
- **适用边界与代价**：保守生成器结果“vanilla”，可能缺少惊喜；作者也承认反馈闭环（回看坏结果再改规则）在实践中几乎不发生（`external/_extracted/15.md:11`）。
- **对自研 WorldBox-like 的落点**：世界/建筑/地名/旗帜/事件生成器应为每个子系统设置“保守模式”作为默认，创意模式作为可选；组合管线要有“总失败率”预算与一键重掷的局部化（只重掷失败子系统）。

---

### 精华 12：外部资料“证据卡 + 全量状态核验”的调研流程

- **机制**：本报告对本项目采用的流程：① 对 42 条 URL 全量 `curl`（`tools/check_one.sh`），记录 HTTP 状态、字节数、重定向（`external/_status.tsv`、`external/_status.md`）；② 用 `tools/extract.py`（BeautifulSoup/lxml）抽取正文到 `external/_extracted/NN.md`；③ 为最高价值的 27 篇/项目写结构化卡片（`external/01-*.md`…`27-*.md`），逐条带原文行号锚点；④ 失败项用 Wayback 补抓并如实标注（`README.md:37`）；⑤ 对“仓库没有的内容”单列核查卡（`external/27-dwarf-fortress-tarn-adams-in-repo.md`）。
- **为什么有效**：链接清单的最大风险是“链接腐烂 + 记忆幻觉”；先测状态再总结，可以把“看起来有 42 条”变成“35 条可达、32 条有可读正文、6 条 403、1 条 402”的硬事实。
- **可迁移模式**：`fetch → extract → status table → evidence card → top-N index` 的流水线；每张卡片固定字段：来源行、最终 URL、抓取状态、核心要点、公式/参数、可迁移结论、原文摘录、局限。
- **适用边界与代价**：抽取依赖站点 HTML 结构（Blogspot/WordPress 首页只出最新文、JS 站点失败）；Wayback 也可能限流（Wayback 对 shadertoy 返回 429）；卡片是二次整理，不能替代原文精读。
- **对自研 WorldBox-like 的落点**：团队内部的“参考项目/论文/演讲库”按此流程建库；每月跑一次健康检查并把“404/迁移/失效”反馈给维护者。
