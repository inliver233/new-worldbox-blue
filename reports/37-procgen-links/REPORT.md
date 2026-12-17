# 37-procgen-links 深度调研报告：procgen_links（程序化生成与世界模拟资料合集）

> 本报告研究对象为一份 **资料合集（link collection）**，不是代码仓库。`repos/37-procgen-links` 内仅有一个 56 行 README、42 个 URL 与 10 次上游提交；因此模板中“核心模拟循环/实体 AI/存档”等代码向章节改为对该清单**分类学、链接健康度、所指向外部资料的机制与公式、可迁移结论**的深访。所有公式与结论均来自本报告抓取并持久化在 `reports/37-procgen-links/external/_extracted/` 的正文（带 `行号` 锚点），或仓库 README 行号；推断均有 `[推断]/[归纳]` 标注。全文 0–15 章。

## 0. 元信息与仓库速览

| 项 | 值 |
|---|---|
| project_id | `37-procgen-links` |
| 项目名 | `procgen_links`（README 标题 `# procgen_links`，`repos/37-procgen-links/README.md:1`） |
| 来源 URL | https://github.com/Flokey82/procgen_links |
| 本地路径 | `repos/37-procgen-links`（浅克隆，`git rev-list --count HEAD` = 1） |
| commit | `f2e42dd9b561129be1516522cbc9cb88bf8fc125`（2026-03-08T20:30:17+01:00，`Change resource link to GitHub repository`） |
| 上游历史 | GitHub API：10 次提交，2023-05-28 创建 → 2026-03-08 最后推送；stars=3、forks=0、open_issues=1（查询于 2026-12-17） |
| 规模 | 文件数 1（README.md，56 行，2515 字节，含 CRLF）；0 行代码；目录 0 个子目录 |
| 语言占比 | Markdown 100%（`language_hint`: Markdown/Link collection） |
| 许可证 | 无（GitHub API `license: null`；README 未声明） |
| 维护状态 | 低频维护：10 次提交跨约 2 年 9 个月；未归档（`archived: false`）；README 与上游 main 归一化换行后完全一致（本次实测） |
| 清单规模 | **42 个 URL**（`README.md:6-56`，其中 `README.md:29` 一行含 2 个 URL） |
| 一句话定位 | 由 Flokey82 收集的“程序化生成相关有趣链接”清单：网罗资源库、从业者博客与球面/行星世界生成、程序化历史、社会模拟等项目与文章 |
| 对自研的意义 | 它不是实现，而是**一份带质量分级的入口索引**：本报告把它翻译成“按自研五支柱检索的地图”，并对外部高价值资料做了 27 篇带公式与锚点的证据卡 |

**关于任务关注点中《矮人要塞》Tarn Adams 原则的基线事实（先给结论）**：本仓库 README 与 `README.md:6` 指向的 `resources.json`（308 条）中，**没有任何** Tarn Adams、Metadata-driven RAWs、抽象层级低一层、Story Sifting 的条目或文本（关键词检索命中 0，详见 `external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）。仅有的关联是 neighborly 与 Village 两个项目 README 把 Dwarf Fortress 列为灵感来源（`external/_extracted/33.md:12`、`external/_extracted/34.md:8`），以及 resources.json 中 3 条仅有标题的 Dwarf Fortress 演讲（`external/25-procgenspace-resources-json.md:14-17`）。本报告不会把这些二手提及写成“仓库原文”，并在 §5、§12、§14 把它列为缺口。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

README 第二行自述：“A collection of interesting links to various procedural generation related stuff.”（`README.md:2`）。没有任何设计文档、路线图或贡献指南；全部“架构”就是 README 的目录层级。作者 Flokey82 的提交记录（GitHub API 10 条）显示这是一个个人书签性质的持续收集仓库：`Initial commit`（2023-05-28）→ 逐步加入 `neighborly and kontari's village`（`6dbcda97a6`）、`simulacra (LLM)`（`8190451a06`）、`two pages on cubemap spheres`（`c7caf41229`）等条目；最后一次提交把一条资源链接改为 GitHub 仓库地址。

### 1.2 顶层“模块图”（目录即分类）

```text
repos/37-procgen-links/
└── README.md (56 行)
    ├── ## Link Collections / Wikis        → 5 条   (README.md:4-10)   [索引型资源]
    ├── ## ProcGen Practitioner Blogs      → 11 条  (README.md:12-24)  [一手作者/博客]
    └── ## World Generation                → 26 条  (README.md:26-56)
        ├── Procedural History             → 7 条   (README.md:28-35)
        │   └── Social Simulation          → 3 条   (README.md:32-35)  [neighborly/Village/generative_agents]
        ├── Fibonacci Sphere               → 3 条   (README.md:36-39)
        ├── Square tiled planet            → 6 条   (README.md:40-46)
        └── (无子标题) 工具/文章/GPU 演示  → 10 条  (README.md:47-56)
```

**全模块/文件覆盖表**（本项目只有 1 个文件，但按“清单分区”列出，避免遗漏）：

| 分区（README 位置） | 条目数 | 关键 URL/代表 | 是否精读 | 核心机制/内容 | 可借鉴点 |
|---|---|---|---|---|---|
| Link Collections / Wikis（`README.md:4-10`） | 5 | resources.json、PCG Wiki、Roguelike Wiki、nikiv wiki、Amit Patel Pinboard | 是（抓取+统计） | 索引的索引：JSON 308 条、Wiki 目录 | 用结构化 JSON 做资料库 schema |
| ProcGen Practitioner Blogs（`README.md:12-24`） | 11 | Red Blob、Here Dragons Abound、BorisTheBrave、Azgaar、forhinhexes 等 | 是（首页 + 6 篇二级文） | 地图/地形/群系/生成器设计经验 | 按作者追踪一手经验 |
| Procedural History（`README.md:28-31`） | 4 | Worlds、WorldHistorySim、Acko Making Worlds intro、Songs of the Eons | 是 | 文明/历史模拟器：地块、气候、政体、速度档 | 宏观历史层抽象 |
| Social Simulation（`README.md:32-35`） | 3 | neighborly、Village、generative_agents | 是（README） | 低精度社会模拟、OCS 人格、LLM 智能体 | 双时钟/事件流/插件 |
| Fibonacci Sphere（`README.md:36-39`） | 3 | Extreme Learning、Red Blob Delaunay+Voronoi、Red Blob planet generation | 是（全文要点） | 球面均匀布点、球面 Delaunay、板块/群系/河流 | 球面世界图结构 |
| Square tiled planet（`README.md:40-46`） | 6 | Red Blob square tiling/planetary dungeon、Catlike Coding、Acko、Gaseous Giganticus、Willmott Tech Notes | 是（全文要点） | cube-sphere 坐标、跨面、LOD、高度图阴影 | 球面/local 坐标与 LOD |
| 独立工具/文章（`README.md:47-50`） | 4 | earthgen-old、Experilous（Wayback）、Patrick Celentano、davidar sim-glsl | 是 | 六边形二十面体星球、SPH 地壳、GLSL 全流程公式 | 气候/侵蚀/生态公式 |
| GPU 着色器演示（`README.md:51-56`） | 6 | Shadertoy 6 个链接（Tectonics、Protoplanet、Erosion、Wind 等） | 否（403 不可读） | 仅标题/分类已知 | 作为“可继续抓取”的待办 |

> 注：表中“是否精读”对资料合集而言指“是否抓取正文并做证据卡”。唯一“未读”分区是 Shadertoy 6 条：直连 403、Wayback 429/压缩未解码（`external/_status.md:46-51`），在 §14 列为未验证。

### 1.3 “依赖方向”与入口

- 入口即 `README.md:4` 起逐行向下；无代码、无构建文件（无 package.json/Cargo.toml 等）、无 docs/ 目录（`find` 结果仅 `./.git` 与 `./README.md`）。
- 清单内部的“依赖方向”是阅读路径：`Link Collections/Wikis` → `Practitioner Blogs` → `World Generation` 各专题。`Link Collections` 的 `resources.json`（`README.md:6`）是唯一可机读的外部索引，可作为二次检索入口（`external/25-procgenspace-resources-json.md:9-17`）。
- 一次典型“运行”（即按清单学习）的数据流：README 行 → URL → 抓取/快照 → 正文抽取 → 证据卡 → 自研学习地图；详见 §10.4 与 §15 的链路说明。

## 2. 核心模拟循环与时间调度

**不适用：本仓库无代码，无主循环。** 但清单中与“时间调度”最相关的资料提供了可直接迁移的参考，本章按“外部资料中的时间/速度设计”作答（均为抓取原文，非仓库实现）：

1. **Worlds 的 8 档模拟速度**：键盘 `1`–`8` 分别对应 `Max 1 Day/sec`、`Max 7 Days/sec`、`Max 30 Days/sec`、`Max 1 Year/sec`、`Max 10 Years/sec`、`Max 100 Years/sec`、`Max 1000 Years/sec`、`Unlimited`，空格暂停/继续（`external/_extracted/29a.md:55-62`）。这是宏观历史模拟“快进”最直观的档位设计：从日到千年跨 6 个数量级。
2. **Species/世界级的 LLM 步进**：Generative Agents 中“一个 game step 代表 10 秒”，命令 `run` 加步数参数推进（原文格式为 run 后跟步数）、`fin` 保存退出（`external/_extracted/35.md:85-89`）；渲染/环境服务器（Django）与模拟服务器（`reverie.py`）分离（`external/_extracted/35.md:43-60`）。
3. **季节粒度的低频更新**：Undiscovered Worlds 为每个全球格存 12 个月的河流流量（`external/_extracted/17.md:5-7`）；Earthgen 把每个季节单独存一份，示例用 32 季做动画（`external/_extracted/47.md:28-30`）；davidar 的温度公式用 `season ∈ [-1, 1]` 连续驱动（`external/_extracted/50.md:118-122`）。
4. **分块 LOD 的“按需渲染”**：Acko 的 chunked LOD 四叉树只在渲染时沿树下行走并挑选 chunk，所有 chunk 常驻 GPU、互不依赖（`external/_extracted/44.md:50-58`）——可类比为模拟层的“按可见/活跃度分级更新”。
5. **事件式日推进**：Village 用 `python3 main.py` 启动后“按任意键模拟一天”，事件随机发生（相遇交谈、酒吧斗殴等，`external/_extracted/34.md:13-18`）。

**对自研的调度归纳** `[归纳]`：清单可拼出一套“双时钟”参考——微观日/秒级（WorldBox 式格子、Village 式日事件）、宏观月/年级（Worlds 的 1000 年/秒、Neighborly 数分钟跑数百年，`external/_extracted/33.md:22`）；气候/河流按季或按月更新（Earthgen 季度、Undiscovered Worlds 12 个月），地形侵蚀按低频或异步预算帧执行（davidar 用 60fps 着色器一步到位，CPU 实现需要限频，`external/_extracted/50.md:6`）。

## 3. 世界生成与环境模拟

这是清单中信息密度最高的部分（`README.md:36-56` 共 26 条中约 18 条与之相关）。按“生成管线顺序”综述：

### 3.1 球面布点：Fibonacci Lattice 与改进

- 公式（Extreme Learning，`README.md:37`）：单位正方形 `t_i=(⌊i/φ⌋, i/n)`，经圆柱等面积投影到球面 `θ=2πx, φ=arccos(1-2y)`；canonical 版本用 `(i+0.5)/n` 使归一化最小最近邻 `δ*=3.09`；引入 ε 偏移 `t_i(ε)=((i+ε)/(n-1+2ε), i/φ)` 后按阶梯表取 ε，`δ*` 最高 3.35（+8%，`external/_extracted/37.md:23-43,104-199`）；平均最近邻最优为 ε=0.36（`external/_extracted/37.md:219-223`）。
- Red Blob 的实操：先用均匀点，做图时发现“Evenly distributed points look boring!”于是加 jitter（`external/_extracted/39.md:20-26`），并在球面 Delaunay 文中指出 Fibonacci 球在两极图案与别处不同（`external/_extracted/38.md:17-19`）。
- 此层结论：**布点只是起点，需叠加 jitter 或改用细分二十面体**；`Earthgen` 用二十面体细分的五/六边形（21872 瓦片，可至 196832，`external/_extracted/47.md:10`）。

### 3.2 球面剖分与立方体球

- 立体投影做球面 Delaunay：投影到平面→原样跑 2D Delaunay→反投影；南极补点缝合（`external/_extracted/38.md:23-39`）；区域顶点用质心替代外心（`external/_extracted/38.md:53`）。
- Cube-sphere（`README.md:41,43,44`）：柏拉图立体对比表（二十面体 12 个 60° 奇点最常用；四面体支持单一 (x,y) 坐标与方形瓦片，`external/_extracted/41.md:27-36`）；立方体→球面归一化与替代映射公式（Catlike Coding：`p·sqrt(1 - ((p²).yxx+(p²).zzy)/2 + (p²).yxx·(p²).zzy/3)`，`external/_extracted/43.md:679-686`）；跨面坐标用 `(row,col,x,y,orientation)` + 三类转换（`external/_extracted/41.md:66-73`）；全局 tile id `face·N²+x·N+y`，双轴越界抛错（`external/_extracted/42.md:18-27,257-261`）；Spore 的经验：该投影下 cube 空间直线是球面大圆，玩法可退化为 2.5D 平面 + 跨面 wrap（`external/_extracted/46.md:26`）。

### 3.3 板块构造与造山

- Red Blob 星球生成（`README.md:39`）：随机选 N∈[10,50] 个板块种子→**随机填充**（随机取队列元素扩展）→ 板块随机方向向量→边界两侧距离变化 `Δdistance < -0.75` 才造山（`external/_extracted/39.md:40-160`）；板块内用三距离场插值；自承代码有 bug、参数围绕 bug 调校（`external/_extracted/39.md:170`）。
- davidar（`README.md:50`）：板块用“类似 DLA 无扩散”的聚合生长；**整像素离散时间步**移动，随机时刻保持平均速度、避免邻块同时移动（`external/_extracted/50.md:62-70`）；碰撞处抬升地形 + 热侵蚀扩散。
- forhinhexes（`README.md:16`）：给出板块边界类型→地貌字典表（cOO 火山岛链、cOC 大陆边缘火山/弧后盆地、cCC 最大山脉、dOO 洋中脊、dCC 地堑地垒，`external/_extracted/92.md:3-11`）。
- SotE（`README.md:31`）：复杂板块系统，沿边界生成地质特征、热点，可调板块速度/频率/火山活动/造山频率（`external/_extracted/31.md:33-36`）。

### 3.4 侵蚀与水文

- 流功率侵蚀：`elevation -= 0.05·water^0.8·slope^2`，8 邻域取最陡（对角线按距离校正），高程不低过下游（`external/_extracted/50.md:72-88`）。
- 地形降水：`ΔP = max(0, 0.005·z − 7.6)`；月均温低于冰点不计液态降雨（`external/_extracted/93.md:8-13`）。
- 河流：Red Blob 的河流代码建在 graph 上，直接复用到球面图无需改逻辑（`external/_extracted/39.md:196`）；Undiscovered Worlds 改为 12 个月逐月从上游累加（`external/_extracted/17.md:5-7`）；Earthgen 风→湿度→干旱度（潜在蒸散量）→植被密度（`external/_extracted/47.md:20-26`）。

### 3.5 气候与生物群系

- davidar 全套气候公式（详见附录 C.5）：MSLP `land 1012.5-6cos(lat·π/45)` / `ocean 1014.5-20cos(lat·π/30)` + 高斯模糊 σ=10–15°；季节差 `15sin(lat·π/90)` / `20sin(lat·π/35)·|lat|/90`；温度 `40·tanh(2.2·exp(-0.5((lat+5·season)/30)²)) - 15 - (mslp-1012)/1.8 + 1.5·land - 4·elevation`；风 `15·sin(lat·π/180)·(-grad.y, grad.x) - grad`（`external/_extracted/50.md:96-130`）；人类化石燃料燃烧 5 万亿吨碳→升温近 10°C（`external/_extracted/50.md:156`）。
- Azgaar（`README.md:21`）：`T = coastal_temperature - (cell_height-0.2)·20`；`alt_m = cell_height(cell_height-0.195)·4000`；群系矩阵 100×10、modifier=12、22 种群系（`external/_extracted/91.md:41-83`）。
- Earthgen：风先按理想环流圈再计入科里奥利；温度随季节/纬度/海拔，陆地变化快于水体（`external/_extracted/47.md:16-22`）。
- SotE：土壤属性（质地/肥力/水分/养分/深度）+ 植被覆盖率（草/灌木/针叶/阔叶 + 树高）+ 动态积雪融化 + 基岩资源（`external/_extracted/31.md:37-41`）。

### 3.6 复杂性来源：GPU 上的全流程模拟

- davidar 用纯 GLSL 片元着色器实现“从原行星陨击→板块→侵蚀→气候→Lotka–Volterra 生态→人类碳排放”的 40 亿年历史，60fps 更新、数分钟跑完（`external/_extracted/50.md:6`）。
- Patrick Celentano（`README.md:49`）：三次转向——Voronoi 多边形（CPU 太慢导致放弃）→ cubemap compute shader（板块不形变）→ 球面 SPH 粒子地壳；“computation is cheap and memory is expensive!”（`external/_extracted/49.md:29-109`）。
- Gaseous Giganticus（`README.md:45`）：气态巨行星 cubemap 纹理生成；作者 2014–2026 想加流体，最终用 AI 重写并加流体后发现“adding fluid dynamics did not dramatically improve the look of the output”（`external/_extracted/45.md:61-66`）。

### 3.7 复杂度/参数汇总（节选，完整见附录 B）

| 子系统 | 关键参数/公式 | 锚点 |
|---|---|---|
| 板块种子数 | N = 10–50 | `external/_extracted/39.md:40` |
| 造山阈值 | Δdistance < -0.75 | `external/_extracted/39.md:160` |
| 流功率侵蚀 | 0.05, water^0.8, slope^2 | `external/_extracted/50.md:81` |
| MSLP | 1012.5/1014.5, 6/20, π/45, π/30 | `external/_extracted/50.md:99-103` |
| 温度 | 40, 2.2, 5, 30, 15, 1.8, 1.5, 4 | `external/_extracted/50.md:121-122` |
| 科里奥利 | 15·sin(lat·π/180) | `external/_extracted/50.md:128` |
| Lotka–Volterra | dt=0.1 | `external/_extracted/50.md:146` |
| 地形降水 | 0.005, 7.6 | `external/_extracted/93.md:9` |
| Azgaar 温度/海拔 | 0.2, 20, 0.195, 4000 | `external/_extracted/91.md:41-43` |
| 群系矩阵 | 100×10, modifier 12, 22 种 | `external/_extracted/91.md:48-83` |
| 河流流量 | 12 个月累计 | `external/_extracted/17.md:5-7` |
| 气态行星输入 | ~200×1200 PNG → 6 面 cubemap | `external/_extracted/45.md:23-39` |

## 4. 实体、AI 与任务系统

**不适用：本仓库无代码。** 清单中与实体/AI 相关的条目集中在 `Procedural History → Social Simulation`（`README.md:32-35`）与社会模拟项目（`README.md:29,31,33,34`）。按“实体表示—决策/事件—调度”整理抓取事实：

1. **Neighborly（`README.md:33`）**：ECS 架构 + 插件系统；角色有 traits、relationships、occupations、life events；支持“角色创业/就业”“基于浪漫与声望的关系”“随机人生事件”“社会规则（角色彼此观感）”“地点偏好规则”（`external/_extracted/33.md:19-32`）。显式 caveat：只模拟单个聚落、角色同一时刻只能一个职业、**不建模实体精确位置**（`external/_extracted/33.md:34-38`）。插件契约：每个插件顶层 `load_plugin(sim)` 在加载时被调用（`external/_extracted/33.md:118-127`）。
2. **Village（`README.md:34`）**：OCEAN 五维人格影响协作、幸福度与擅长职业；关系 favor 值导致攻击/共饮等事件；随机事件按日触发；`configGlobals.py` 集中调参（`external/_extracted/34.md:13-37`）。
3. **Generative Agents（`README.md:35`）**：LLM 智能体 + 记忆流（memory stream）；可通过 CSV 预置智能体历史；每 10 秒一步；支持保存/分叉/回放；限流会挂起（`external/_extracted/35.md:63-135,103-105`）。
4. **Worlds（`README.md:29`）**：人群从单一起点扩散、适应环境、社会与技术分化、组成政体、发展语言文化（`external/_extracted/29b.md:21-24`）。
5. **Village 与 Dwarf Fortress 的关系**：README 原文“Heavily inspired from the history generation system Dwarf Fortress”（`external/_extracted/34.md:6-8`）；Neighborly README 也列 Dwarf Fortress 为灵感来源（`external/_extracted/33.md:12`）。

**对自研的 AI/实体归纳** `[归纳]`：
- 清单里**没有**行为树、GOAP、效用 AI 等“个体决策架构”条目；最接近的是 RogueBasin 目录中 Implementation → AI 下的“Need driven AI”“Dijkstra Maps”“Roguelike AI - Doing it the generic way”等文章标题（`external/_extracted/10.md:255-280`），但本次未抓取其正文（RogueBasin 为目录页）。这一点应作为差距项记录。
- 可迁移的实体模型是两层：微观层用格子上的 agent（WorldBox 式），宏观层用“无精确位置的低精度社会模拟”（Neighborly），以事件日志串联（详见 §11）。
- 任务分配/优先级在清单中无直接资料；Village 的“按任意键模拟一天 + 随机事件”隐含最简单的“轮询 + 随机事件表”调度（`external/_extracted/34.md:16-18`）。

## 5. 宏观系统

**不适用：本仓库无代码。** 本章整理清单中 `Procedural History`/社会模拟条目里关于“文明/历史/社会”宏观规则的事实，并给出自研可用的抽象：

1. **Worlds / WorldHistorySim（`README.md:29`）**：
   - 文明由“人群（population groups）→ 政体（polities，可发展语言与文化）→ 玩家可接管政体派系并影响事件”构成（`external/_extracted/29b.md:23-25`）；
   - 人口“从单一地点出发扩散到全球”，在不同环境下增长演化、社会与技术分化，受环境因素和文化互动影响（`external/_extracted/29b.md:21-24`）；
   - Mod 支持：自定义/新增群系、图层、区域元素，以及新增/修改“discoveries（发现/科技）”（`external/_extracted/29b.md:26`）；
   - 编辑器可调世界均温、年均降水、海平面与地形（`external/_extracted/29a.md:38-46`）；
   - 维护状态：itch 页面标注 **On hold**，最后开发日志 2022-10-23 “Extended Hiatus”（`external/_extracted/29b.md:38,62`）。
2. **Songs of the Eons 0.2（`README.md:31`）**：
   - “后 4X”定位：不追求不可逆的科技/经济提升；衰减机制与成长机制同等健全；没有胜利条件（`external/_extracted/31.md:23-25`）；
   - 贸易考虑供需与“距离、地形、盗匪”带来的交易成本；战争考虑补给、士气与可动员的人力和物资；统治者不是全知上帝王（`external/_extracted/31.md:27`）；
   - 0.2 当前特性以世界生成/环境层为主（板块、气候、水文、土壤、植被、雪、资源），0.3 才计划进入狩猎采集/石器时代社会（`external/_extracted/31.md:31-42`）；
   - 页面注明 SotE 已停止积极开发，开发者之一转做后继项目（`external/_extracted/31.md:14`）。
3. **Neighborly（`README.md:33`）**：把“宏观历史”抽象为“低精度社会模拟数分钟跑数百年”（`external/_extracted/33.md:22`）——没有精确位置、单聚落、单一职业（caveats，`external/_extracted/33.md:34-38`），但 ECS + 事件流 + JSON 导出 + Polars 分析（`external/_extracted/33.md:23-32`）。
4. **Neighborly 的定位自述**：受学术项目 Talk of the Town 启发，也受商业世界模拟 Caves of Qud、Dwarf Fortress、Crusader Kings、RimWorld、WorldBox 启发（`external/_extracted/33.md:10-12`）——这是清单中唯一一次出现 “WorldBox” 字样（`external/_extracted/33.md:12`）。
5. **Earthgen / SotE 的宏观耦合点**：气候/地形→干旱度/土壤→植被密度/农业；WorldBox-like 若要做“文明与环境耦合”，这些是清单给出的依赖链（`external/_extracted/47.md:24-26`、`external/_extracted/31.md:37-41`）。

**对自研宏观系统的落点** `[归纳]`：
- 宏观层的数据结构建议 `Polity{territory, culture, language, tech/discoveries, population}` + `PeopleGroup{traits, occupation, relationships, events[]}`，与 Neighborly/Worlds 的描述一致。
- 宏观 tick 与微观 tick 分离：Worlds 的 8 档速度（`external/_extracted/29a.md:55-62`）与 Neighborly 的“数百年/数分钟”说明宏观层可以做到每秒上千年的抽象更新。
- 清单中宏观系统资料**缺少**：宗教、经济市场、外交条约、战争细节的成文规则（Worlds 计划中列出了这些但未实现，`external/_extracted/29b.md:30`）——这是自研需要另找资料的空白。
- 与任务关注点的 DF/Tarn Adams 原则：**本清单无直接条目**；只能从 Neighborly/Village 的二手实现（低精度事件流、OCS 人格、关系 favor、DF 历史生成灵感）间接体会（`external/_extracted/33.md:12`、`external/_extracted/34.md:6-8`、`external/27-dwarf-fortress-tarn-adams-in-repo.md:15-21`）。

## 6. 关键数据模型与数据结构

**仓库内无任何数据结构代码**。本章的“数据模型”一是清单本身的文本文档结构，二是清单所指向外部资料中的可迁移数据结构（完整字段表见 `APPENDIX.md` A 节）。

### 6.1 仓库内唯一“模型”：README 的目录文本

| 层级 | 数量 | 语义 | 锚点 | 局限 |
|---|---|---|---|---|
| H2 标题 | 3 个 | `Link Collections / Wikis`、`ProcGen Practitioner Blogs`、`World Generation` | `README.md:4,12,26` | 无标签/摘要/日期 |
| H3 列表项 | 3 个 | `Procedural History`、`Fibonacci Sphere`、`Square tiled planet` | `README.md:28,36,40` | 仅 3 个主题簇 |
| H4 列表项 | 1 个 | `Social Simulation`（嵌套在 Procedural History 下） | `README.md:32` | 层级更深一层 |
| URL 行 | 41 行 / 42 个 URL | 每条一行（`README.md:29` 一行两个） | `README.md:6-56` | 无元数据 |

**字段缺失对照**（见 `APPENDIX.md` A.1）：每条有 URL，无标题/作者/摘要/标签/日期/语言/许可证/最近校验状态；仅 4 处行内文本说明（`README.md:45,46,50,52-56`）。

### 6.2 外部资料中的数据模型（可迁移部分）

- **`resources.json` 条目**：`{title, url, medium, tags[], game?, pdf?}`（308 条，`external/25-procgenspace-resources-json.md:10-17`）。字段表见 `APPENDIX.md` A.2。
- **球面 Voronoi 图**：`points`（Fibonacci+jitter）→ 三角形 → `regions`（质心顶点）→ 邻接 `r_circulate_r`；区域属性数组 `r_plate: Int32Array(numRegions)`（`external/_extracted/38.md:53`、`external/_extracted/39.md:59-118`）。
- **立方体球 tile**：`(face, x, y)` + `orientation ∈ {0..3}`；编码 `id = face·N²+x·N+y`（`external/_extracted/42.md:22-27`、`external/_extracted/41.md:66-73`）。
- **Unity CubeSphere Side**：`Side{float3 uvOrigin, uVector, vVector; float3 normal; float4 tangent;}`（`external/_extracted/43.md:90-92,162-180`）。
- **行星场数组**：`height/water/mslp/temp/velocity(2)/c(3)`（`external/_extracted/50.md:36-54,143-147`）。
- **群系格子属性**：`cell_height ∈ [0.2, 0.8]`、`coastal_temperature`、降水等级 0–9、群系 ID 0–21（`external/_extracted/91.md:41-83`）。
- **Neighborly ECS 组件**：traits、status、relationships、occupations、life events、plugin 的 `load_plugin(sim)`（`external/_extracted/33.md:19-32,118-127`）。
- **LLM 智能体存档**：`storage/` 下按模拟名分目录、memory stream CSV、`run`（带步数）/`fin` 命令/ forked simulation（`external/_extracted/35.md:63-135`）。

**容器选型观察** `[归纳]`：外部资料中的热数据几乎全用**平铺数组按区域/像素索引**（`Int32Array(numRegions)`、`float` 数组、tile 数组长度 `6×size²`，`external/_extracted/42.md:79`），而不是对象指针；这符合 GPU/缓存友好，与 SoA 思路一致。对自研世界模拟的启示是：地块属性按“层”存平铺数组、实体用 ID 池 + 稀疏组件表。清单中没有 ECS 框架的详细实现，Neighborly 的 ECS 仅 README 一句带过（`external/_extracted/33.md:23`）。

## 7. 架构范式与解耦机制

**本仓库自身无代码架构**；若按“资料库的架构范式”来说，它是一个纯文本、手工维护、无 schema 的分层列表（`README.md:1-56`）。更有价值的是清单资料中反复出现的**解耦模式**：

1. **“生成阶段解耦 / 可替换阶段”**（Red Blob Planetary Dungeon）：门生成独立于房间生成，“I can put in many different room generators but they all use the same door system”（`external/_extracted/42.md:177`）；房间图（room graph）留作后手用于删不可达房间/合并走廊（`external/_extracted/42.md:370-380`）。
2. **“插件即注册函数”**（Neighborly）：插件是 Python 模块，顶层 `load_plugin(sim)` 被调用（`external/_extracted/33.md:118-127`）；对应自研的“内容包/Mod 只向模拟注册数据与规则”的极简契约。
3. **“数据驱动参数”**：Worlds 的 Mod 可改群系/图层/区域元素/discoveries（`external/_extracted/29b.md:26`）；SotE 暴露板块速度/频率/造山频率等数十个参数（`external/_extracted/31.md:36`）；Village 用 `configGlobals.py` 集中配置（`external/_extracted/34.md:22-23`）；Azgaar 的 `modifier`、`coastal_temperature` 与群系矩阵（`external/_extracted/91.md:48-52`）；Here Dragons Abound 的规则温度权重（`external/_extracted/15.md:15-28`）。
4. **“规则系统 / 规则表代替过程式 if-else”**：forhinhexes 的板块边界类型→地貌字典（`external/_extracted/92.md:3-11`）；NetHack 的四遍 CA 阈值表（`external/_extracted/95.md:14`）；Here Dragons Abound 的 `{0}/{10}/{50}` 权重语法（`external/_extracted/15.md:15-28`）。这些都是“数据化规则表”的雏形。
5. **“转换而非改写”**（Red Blob）：投影-现成算法-反投影（`external/_extracted/38.md:26`），可类比为在自研中通过 Adapter 把新网格/新坐标系接到既有算法上，而不是 fork 算法。
6. **“仿真层与渲染层分离”**：Generative Agents 的环境服务器与模拟服务器分离（`external/_extracted/35.md:43-60`）；davidar 把整个模拟写成渲染着色器（反面极端，`external/_extracted/50.md:6`）；Acko 的 chunked LOD 独立于模拟数据（`external/_extracted/44.md:58`）。

**对自研架构的落点**：清单没有 ECS vs OOP 的论战资料；其隐含范式是“网格/地块数据层（数据驱动）+ 规则表 + 事件/阶段管线 + 插件注册”，适合 WorldBox-like 的轻量 Mod 生态。具体的 ECS/Actor 选择需要从其他项目资料补充（本项目范围内无证据）。

## 8. 性能优化、并发与 GPU

**不适用：本仓库无代码。** 清单中性能相关条目集中在 GPU 着色器与 CPU 算力经验：

1. **GPU 全 GPU 模拟**（davidar，`README.md:50`）：整个地球历史用 GLSL fragment shader 60fps 更新、数分钟跑完（`external/_extracted/50.md:6`）；`README.md:51-56` 是其 6 个 Shadertoy 衍生演示（Tectonics/Protoplanet/Hydraulic Erosion/Global Wind circulation/Erosion on a Sphere 等），但本次 6 条均 **HTTP 403** 未取得源码（`external/_status.md:46-51`）。
2. **GPU compute shader 与“计算便宜、内存昂贵”**（Celentano，`README.md:49`）：Voronoi 多边形在 Unity/C# 下增加数量“prohibitively expensive”；compute shader 可让板块模拟一“像素”一次运行；教训是内存比算力更贵（`external/_extracted/49.md:29-109`）。
3. **CPU 单遍线性算法**（Willmott，`README.md:46`）：高度图阴影用 row-scan 单遍线性遍历（`external/_extracted/46.md:48-50`）；并行方案提过 CUDA/每样本一线程的 Timonen 方法（`external/_extracted/46.md:56`）；距离场候选 Chamfer/Danielsson/Fast Sweeping（`external/_extracted/46.md:34`）。
4. **chunked LOD 与显存管理**（Acko，`README.md:44`）：每个立方体面一棵四叉树；chunk 互不依赖、可换入换出显存（`external/_extracted/44.md:50-58`）。
5. **规模数字**：
   - Red Blob 球面 demo：10 万点时“little slow”（`external/_extracted/38.md:57`），设想 50 万点（`external/_extracted/38.md:39`）；
   - Earthgen：21872 瓦片示例，可至 196832（`external/_extracted/47.md:10`）；
   - 板块种子 10–50（`external/_extracted/39.md:40`）；
   - 群系矩阵 100×10（`external/_extracted/91.md:48`）。
6. **反面教训**：Gaseous Giganticus 作者用 AI 重写并加了流体动力学，但“did not dramatically improve the look”（`external/_extracted/45.md:61-66`）——性能/物理复杂度投入未必换来观感提升。

**对自研性能的落点** `[归纳]`：清单给出的路线是“CPU 上按块/按数组做局部规则（侵蚀、CA、气候），GPU 只承担可并行的场更新或渲染；所有热数据平铺存放”；但没有现成的并发框架、SIMD、任务调度资料（清单不覆盖引擎级并行）。WorldBox-like 若用 CPU 格子模拟，最直接的借鉴是 davidar 的公式 + 分块 LOD 的“chunk 独立 + 脏块更新”思想（`external/_extracted/44.md:58`）。

## 9. 存档、序列化、数据驱动与 Mod

**不适用：本仓库无代码、无存档格式。** 清单资料中与存档/数据/Mod 相关的证据：

1. **Generative Agents（`README.md:35`）**：模拟存档位于 `environment/frontend_server/storage`，压缩演示在 `compressed_storage`；保存的模拟下次可作为 “forked simulation” 恢复；可用 CSV 载入智能体历史（memory stream）；`/replay/` 后跟模拟名与起始步的回放页、`/demo/` 后跟模拟名/起始步/速度的演示页（`external/_extracted/35.md:63-109,115-135`）。
2. **Neighborly（`README.md:33`）**：导出模拟数据为 JSON，用 Polars 分析（`external/_extracted/33.md:31-32`）。
3. **Worlds（`README.md:29`）**：Mod 可自定义/新增群系、图层、区域元素与 discoveries（`external/_extracted/29b.md:26`）；高度图导入支持 PSD/TIFF/JPG/TGA/PNG/BMP/PICT，灰度→高度 ±15000 m（`external/_extracted/29a.md:7-13`）。
4. **SotE（`README.md:31`）**：几十个世界生成参数可调（`external/_extracted/31.md:36`）。
5. **Azgaar / Village / Here Dragons Abound**：群系矩阵/`configGlobals.py`/规则权重都是“数据化配置”（`external/_extracted/91.md:48-54`、`external/_extracted/34.md:22-23`、`external/_extracted/15.md:15-28`）。
6. **无版本迁移/快照/确定性方面的直接资料**：清单里没有提到存档版本迁移、回放确定性、种子管理的条目；仅有 Red Blob 片段出现 `makeRandInt(SEED)`（`external/_extracted/39.md:87`）与 NetHack/斐波那契的确定性公式，未展开种子体系。此处为清单空白。

**对自研落点** `[归纳]`：
- 存档=数据层平铺数组 + 事件日志（Neighborly 的 JSON、Generative Agents 的 step 存档/回放），便于分叉实验（forked simulation）。
- Mod=“插件注册函数 + 数据表 + 权重/参数配置”三件套（Neighborly `load_plugin(sim)`、Worlds 的 mod 类型、Here Dragons Abound 规则权重）。
- 版本迁移、确定性回放需另找资料；本项目范围内无证据。

## 10. 表现层与交互/网络

**不适用：本仓库无代码、无渲染/网络实现。** 清单中与此相关的资料：

### 10.1 渲染与可视化
- Red Blob 的 4 篇 /x/ 文章均为 WebGL 交互 demo（regl.js、glMatrix、Delaunator；`external/_extracted/38.md:65`），球面/立方体球渲染与 Google Maps 式拖动（`external/_extracted/39.md:192`、`external/_extracted/42.md:5`）。
- Acko（`README.md:44`）：cube map 与 GPU 原生纹理映射；chunked LOD 四叉树（`external/_extracted/44.md:38-58`）。
- Catlike Coding（`README.md:43`）：Unity 程序化网格（Job 并行 `MeshJob<CubeSphere, SingleStream>.ScheduleParallel`，`external/_extracted/43.md:70-75`）；每 quad 法线/切线重算使格子有 faceted 观感（`external/_extracted/43.md:601`）。
- 气态巨行星 cubemap 纹理（`external/_extracted/45.md:13-39`）。
- 地图模式/覆盖层：Worlds 的 Population/Polity/General 覆盖层、球面/平面投影切换（`external/_extracted/29a.md:29,51-54`）；SotE 的“数十个参数”与可视化（`external/_extracted/31.md:36`）；Azgaar 的群系着色与平滑（`external/_extracted/91.md:52,89`）。

### 10.2 交互/前端
- 交互式教学：Red Blob 的系列交互式讲解（`external/_extracted/19.md:4-12,45-66`）；
- 生成器工具：donjon（`README.md:20`）提供 Markov Name Generator、Fractal World Generator、Random Weather Generator 等入口（`external/_extracted/20.md:8-30`）；
- 编辑器：Worlds 的地形/温度/降水笔刷、撤销/重做（`external/_extracted/29a.md:38-48`）。

### 10.3 网络/多人
- 清单中没有多人同步/确定性/预测回滚相关条目；唯一“双服务器”是 Generative Agents 的本地 Django + 模拟进程（`external/_extracted/35.md:43-60`），并非网络游戏同步。
- `README.md:33` neighborly 有 PyPI 包，但这也只是分发渠道，不涉及网络同步。

### 10.4 本项目产出的“表现层”即报告与抽取文本的组织方式

- 外部正文抽取脚本 `tools/extract.py:1-130` 只保留可读文本（标题/段落/列表/代码块/表格），丢弃图与视频；卡片统一用固定节；全量状态表 `external/_status.md:1-56` 记录每条链接的 HTTP 结果与抽取字符数。
- 这一组织本身是“表现层”：下游可按 `EXTRA_INDEX.md` 的路径直达每篇资料卡或抽取正文，不必重新访问外网。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：本仓库没有可直接抄的代码；下列条目是清单及其指向资料给出的机制，每条给出“为什么、落地要点、来源锚点、适配代价”。分级为 Must（第一期应做）/ Should（第二期）/ Nice（有余力再做）。

### Must

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| M1 | 平铺数组的地块层（高度/温度/降水/植被/群系 ID） | 清单中气候、群系、河流公式全部是逐格/逐区域函数；平铺数组可缓存友好、便于分块 | 每层 `float[]` 或 `uint8[]`；群系查表 `biome = matrix[precip_level][temp_index]` | `external/_extracted/91.md:48-83`、`external/_extracted/50.md:96-130` | 低：任意语言可直接实现 |
| M2 | “温度×降水”群系矩阵 + 地形降水公式 | 最低成本得到合理生物群系与雨影 | 100×10 矩阵数据表 + `modifier` 可调；`ΔP=max(0,0.005·z-7.6)` | `external/_extracted/91.md:41-52`、`external/_extracted/93.md:9` | 低；参数需调优（作者自承凭经验） |
| M3 | 规则化 CA（地牢/洞穴层） | 4 遍 CA + 连通性修补即可生成有机洞穴；Pass 1 非缓冲细节关键 | 初始化 40% floor；阈值表见附录 C.7；缓冲/非缓冲分开 | `external/_extracted/95.md:7-20` | 低；可参数化初始密度与遍数 |
| M4 | 生成阶段解耦（房间/门、地形/内容） | 换一个房间生成器不改门系统；降低管线耦合 | `RoomGenerator` 与 `DoorScanner` 分离；连通性用 room graph 后处理 | `external/_extracted/42.md:141-177,370-380` | 中：需定义“生成器输出→后处理器”的接口 |
| M5 | 插件/Mod 最小契约：`load_plugin(sim)` + 数据表 + 参数配置 | 清单中三个项目（Neighborly/Worlds/Village）都以“数据/模块注册”方式扩展 | 每个 Mod/内容包提供一个注册函数；内容全部走数据表（群系/规则/权重） | `external/_extracted/33.md:118-127`、`external/_extracted/29b.md:26`、`external/_extracted/34.md:22-23` | 中：早期就要定好注册 API |
| M6 | 模拟速度档位（多数量级） | 宏观历史需要从“1 天/秒”到“无限” | 速度倍率表 + 分层 tick（见 M9）；暂停/继续 | `external/_extracted/29a.md:55-62` | 低 |
| M7 | 确定性种子驱动的生成 | 清单多个算法均以 seed/PRNG 参数化（`makeRandInt(SEED)`、NetHack CA、群系矩阵） | 世界种子 → 各子生成器派生种子；存档存种子+变更集 | `external/_extracted/39.md:87`、`external/_extracted/95.md:9` | 低-中：需要所有随机入口走统一 PRNG |

### Should

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| S1 | 球面 Voronoi 区域图（先平面后球面） | 若世界要做成球面/大洲，图结构使河流/道路/群系可复用 | Fibonacci+jitter 点 → 立体投影 + 2D Delaunay → 质心顶点 → 邻接表；区域属性平铺数组 | `external/_extracted/38.md:13-53`、`external/_extracted/39.md:59-118` | 中-高：需要在点/区域与格子之间做映射 |
| S2 | 极简板块造山（随机填充 + 阈值 + 方向向量） | 低成本获得山脉带/海岸线 | N=10–50 种子；随机队列填充；边界 `Δdistance<-0.75` 造山；三距离场插值 | `external/_extracted/39.md:40-160` | 中：参数敏感，要允许关闭/替换 |
| S3 | 逐月河流流量累计 | 河流依赖上游而非本地，单月/双月不可外推 | 每月从上游到下游累加；只在河网节点存 12 个月 | `external/_extracted/17.md:5-7` | 中：需要汇流拓扑 |
| S4 | 流功率侵蚀/热侵蚀（预算帧） | 让山地/河谷持续演化，可被玩家行为触发 | `elev -= 0.05·water^0.8·slope^2`，8 邻域；每帧限处理块数 | `external/_extracted/50.md:64-88` | 中：CPU 上需限频、注意稳定性 |
| S5 | 低精度社会模拟（宏观历史层） | 数分钟跑数百年；无需微观位置 | `Polity{territory,culture,language,tech,population}` + 角色 traits/relations/events；宏观 tick 按年/月 | `external/_extracted/33.md:22,34-38`、`external/_extracted/29b.md:21-24` | 中-高：与格子层的接口（人口/资源/事件）要设计 |
| S6 | 事件驱动的人物模拟（OCS 人格 + 关系 favor） | 涌现叙事的最小核心 | 人物五维人格、关系值驱动事件选择（攻击/共饮等）、按日推进 | `external/_extracted/34.md:13-37` | 低-中 |
| S7 | 群系矩阵/参数可调 + 生成器失败率监控 | 避免“组合失败率放大”；数据驱动便于 Mod | 规则权重 `{0}/{10}/{50}`；失败统计与局部重掷 | `external/_extracted/15.md:7-28` | 低 |
| S8 | 地图覆盖层/调试可视化 | 观察人口/政体/气候层 | 类似 Worlds 的 Population/Polity/General 覆盖层与子层切换 | `external/_extracted/29a.md:50-54` | 低 |
| S9 | 存档/回放/分叉 | 调试与实验；长历史可回看 | 快照+事件日志+step 回放；支持 fork | `external/_extracted/35.md:63-109,115-135`、`external/_extracted/33.md:31-32` | 中 |

### Nice

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| N1 | Cube-sphere 世界（6 面 + 跨面 + 朝向） | 球面 + 方形瓦片，可复用平面网格算法 | `id=face·N²+x·N+y`；单轴 wrap + 4 种旋转；LOD 四叉树 | `external/_extracted/41.md:66-73`、`external/_extracted/42.md:18-27,269-299`、`external/_extracted/44.md:50-58` | 高 |
| N2 | 完整行星气候链（MSLP→风→温度→降水→Lotka–Volterra） | 追求“行星级”可信度与观赏性 | 公式见附录 C.5；全部字段化 | `external/_extracted/50.md:96-152` | 中-高；用近似公式而不是物理求解 |
| N3 | 分形抖动 Voronoi 海岸线 | 分形海岸线、O(1)/点、无需预生成 | 分层 site + 父链追溯；自适应终止半径 `2√2·s` | `external/_extracted/94.md:9-168` | 中 |
| N4 | 20 面体六边形网格（Earthgen 风格） | 无极点退化、瓦片数可扩至 20 万 | 细分二十面体；干旱度→植被密度 | `external/_extracted/47.md:10-30` | 高 |
| N5 | 高度图导入（真实世界数据） | 用真实 DEM/图片生成地图 | 灰度→[-15000,15000]m；可调海平面 | `external/_extracted/29a.md:7-13` | 低 |
| N6 | GPU 化气候/侵蚀场 | 大世界实时演化 | compute shader/片元着色器，注意内存带宽 | `external/_extracted/49.md:53-109`、`external/_extracted/50.md:6` | 高；视目标平台 |
| N7 | 分形抖动 Voronoi / 地形降水等“美术近似”参数集中化 | 便于预设与 Mod | 统一参数文件 + 预设 | `external/_extracted/93.md:9-10`、`external/_extracted/91.md:50` | 低 |
| N8 | 交互式教学/调试工具 | 团队内理解算法 | 每个生成算法配可调参数 demo | `external/_extracted/19.md:45-66` | 中 |

## 12. 避坑、失败教训与未竟之处

本仓库无代码、无待办标记或废弃目录；“避坑”证据来自**清单所指向资料的作者自述**与**本报告本次抓取的一手事实**：

1. **“均匀点很无聊”**：Red Blob 花 11 小时找均匀球面点，做图时发现不如加抖动（`external/_extracted/39.md:20`）。→ 不要追求纯均匀分布；自然地形需扰动。
2. **任何微小板块运动都触发造山**：初版造山规则导致“每块板块最后都有陆地边界”，必须加阈值（-0.75），且 0.75 是任意值（`external/_extracted/39.md:151-162`）。
3. **带 bug 的代码 + 围绕 bug 调好的参数**：Red Blob 承认板块代码有 bug，但其他参数都是围绕 bug 调的，修 bug 会牵动全局（`external/_extracted/39.md:170`）。→ 参数化/可重调优于锁死；尽早写测试。
4. **双轴/极点坐标歧义**：立方体球上“双轴同时越界”无法明确定义，作者选择 `throw "double wrap not allowed"` 并用“房间小 + 避开角落”规避（`external/_extracted/42.md:257-314`）；极点处罗盘方向有跳变（`external/_extracted/42.md:368`）。→ 球面跨面要有显式朝向与禁区设计。
5. **魔法数字**：作者用 `-1/-2/-3` 表示墙/门/禁角并自嘲“I use magic numbers a lot”（`external/_extracted/42.md:157-173`）。→ 用命名常量/枚举。
6. **Voronoi 多边形 CPU 太慢 + 板块无法形变**：Celentano 的两次失败（多边形数量需海量；cubemap compute shader 中板块从不形变，`external/_extracted/49.md:29-81`）。→ 若要“地壳形变”，粒子/高度场方案更现实，但代价高。
7. **GPU 上“计算便宜、内存昂贵”**（`external/_extracted/49.md:106-107`）：别把 GPU 当免费算力，数据结构/带宽才是瓶颈。
8. **组合失败率放大**（Here Dragons Abound）：多子系统串联时，单个低失败率被系统数放大；且“回看坏结果再改规则”的反馈闭环在实践中几乎不发生，作者最后直接砍规则（`external/_extracted/15.md:9-11`）。→ 默认保守规则 + 失败率监控。
9. **不要默认“加物理=更好看”**：Gaseous Giganticus 加流体动力学未显著改善观感（`external/_extracted/45.md:66`）。
10. **生成器/模拟的停更风险**：Worlds 自 2022-10 “On hold”（`external/_extracted/29b.md:38,62`）；SotE 停止积极开发（`external/_extracted/31.md:14`）；Neighborly 2026-04 归档（`external/_extracted/33.md:8`）；Experilous 停更两款产品（`external/_extracted/48.md:7`）；mewo2 站点改版、旧路径 404（`external/_extracted/18.md:4-12`）。→ 外部资料/工具不能当长期依赖；保存快照与正文。
11. **LLM 智能体成本与可靠性**：限流挂起需重启模拟、运行“somewhat costly”、建议频繁保存（`external/_extracted/35.md:103-105`）。→ 只在少量高价值角色上用 LLM，并支持存档/回退。
12. **缺失的季节/非局域依赖**：河流流量不能从本地 1/7 月外推，必须 12 个月（`external/_extracted/17.md:7`）。→ 识别“非局部依赖”系统（河流、贸易路线、政体）不能做纯本地近似。
13. **清单本身的坑（本报告实测）**：
    - 链接腐烂：`README.md:8` 已 402（`external/_status.md:12`）；`README.md:18` 域名仍在但内容已换；`README.md:48` 的 Wayback 时间戳抓到的是停更文而非目标文章；
    - `README.md:51-56` 6 个 Shadertoy 直连 403、Wayback 429；
    - `README.md:9` Pinboard 验证码；
    - `README.md:37` 直连 TLS 握手失败，需快照；
    - 清单**无任何元数据**（作者/年份/标签/状态），无法自动判断哪条值得先读——本报告靠人工写 27 篇证据卡弥补。
14. **不要照抄的部分**：
    - 不要照抄 Red Blob 的 `-0.75` 阈值与“bug 调出来的”参数到自研版而不重标定；
    - 不要照抄 Azgaar 的“以海岸均温代替纬度”到大陆尺度世界（作者自己说只适合作者设想的岛屿尺度、只关注颜色，`external/_extracted/91.md:57`）；
    - 不要照抄 davidar 的气候常数当物理真值（作者自述 `crude simulation`、`correlation is correlation`，`external/_extracted/50.md:118,132`）；
    - 不要照抄这里没有的东西：**清单不含 ECS 实现、不含 Dwarf Fortress/Tarn Adams 原则、不含存档版本迁移与网络同步资料**。

## 13. 关键源码导读路径（本仓库无源码，改为关键资料导读）

本项目没有源码；以下给出 **20 条 README 行 + 外部证据卡**的导读路径（`path:line` 为 README 或证据卡锚点，外部正文见对应 `external/_extracted/` 文件）：

1. `repos/37-procgen-links/README.md:1-2` — 仓库自述与定位（只有两行）。
2. `repos/37-procgen-links/README.md:4-10` — Link Collections / Wikis 五条：resources.json、PCG Wiki、nikiv wiki、Amit Patel Pinboard、RogueBasin。
3. `repos/37-procgen-links/README.md:12-24` — 11 个从业者博客；先看 `external/14-heredragonsabound-home.md`（生成器保守 vs 创造）、`external/12-azgaar-biomes.md`（群系公式）、`external/13-forhinhexes-tectonics-rain.md`（板块/降水）。
4. `repos/37-procgen-links/README.md:29` — Worlds + WorldHistorySim：历史模拟速度档、高度图、Mod（`external/16-worldhistorysim-worlds.md`）。
5. `repos/37-procgen-links/README.md:31` — Songs of the Eons 0.2 分层世界生成清单（`external/17-songs-of-the-eons.md`）。
6. `repos/37-procgen-links/README.md:33` — neighborly：ECS、低精度社会模拟、`load_plugin(sim)`、caveats（`external/18-neighborly.md`）。
7. `repos/37-procgen-links/README.md:34` — Village：OCEAN 人格、关系、受 DF 历史生成启发（`external/19-village.md`）。
8. `repos/37-procgen-links/README.md:35` — Generative Agents：双服务器、10 秒/步、存档/回放（`external/20-generative-agents.md`）。
9. `repos/37-procgen-links/README.md:37` — Extreme Learning 斐波那契球（ε 阶梯表，`external/05-extremelearning-fibonacci-sphere.md`）。
10. `repos/37-procgen-links/README.md:38` — Red Blob Delaunay+Voronoi on a sphere（投影+质心，`external/02-redblob-delaunay-voronoi-sphere.md`）。
11. `repos/37-procgen-links/README.md:39` — Red Blob planet generation（板块随机填充、阈值、群系/河流，`external/01-redblob-planet-generation.md`）。
12. `repos/37-procgen-links/README.md:41` — Red Blob square tiling of sphere（柏拉图立体对比、跨面坐标，`external/03-redblob-square-tiling-sphere.md`）。
13. `repos/37-procgen-links/README.md:42` — Red Blob Planetary Dungeon（tile id、门扫描、wrapTileId，`external/04-redblob-planetary-dungeon.md`）。
14. `repos/37-procgen-links/README.md:43` — Catlike Coding Cube Sphere（Side 结构、替代映射，`external/06-catlikecoding-cube-sphere.md`）。
15. `repos/37-procgen-links/README.md:44` — Acko Making Worlds 1（quadcube、chunked LOD，`external/07-acko-making-worlds-1.md`）。
16. `repos/37-procgen-links/README.md:46` — Andrew Willmott Tech Notes（Spore cube map、大圆性质、高度图阴影，`external/09-willmott-tech-notes.md`）。
17. `repos/37-procgen-links/README.md:47` — earthgen-old（六边形二十面体、干旱度→植被，`external/23-earthgen-old.md`）。
18. `repos/37-procgen-links/README.md:49` — Patrick Celentano planet-sim Part 1（Voronoi→compute shader→SPH；内存昂贵，`external/10-patrickcelentano-planet-sim-1.md`）。
19. `repos/37-procgen-links/README.md:50` — davidar Simulating worlds on the GPU（全套公式，`external/11-davidar-sim-glsl.md`）。
20. `repos/37-procgen-links/README.md:6` — resources.json 结构化清单（`external/25-procgenspace-resources-json.md`）与 Dwarf Fortress 缺口核查（`external/27-dwarf-fortress-tarn-adams-in-repo.md`）。

## 14. 局限与未验证项

1. **仓库内容极薄**：唯一文件为 README（56 行），没有设计文档、没有代码、没有测试；本报告不可能像代码项目那样给出“核心源文件精读 8–12 个”。我们把“精读”转移到 42 条链接的抓取正文：`external/_extracted/` 共 52 个抽取文本（其中 40 个非空正文，含 raw JSON 的 GitHub blob 页 `6.md`、Wayback 版 `37.md`/`51b.md` 与二级抓取 `91–95.md`；其余 10 个为空壳/验证码/失败响应），并落成 27 篇证据卡（`external/01-*.md`–`27-*.md`，中文字符合计约 1.7 万）。
2. **历史版本未读**：本地为浅克隆（1 个提交）；GitHub API 显示上游 10 次提交，未逐次查看 diff，无法排除早期版本曾含 Dwarf Fortress/Tarn Adams 相关链接（`external/27-dwarf-fortress-tarn-adams-in-repo.md:32`）。
3. **抓取失败/不可读（如实记录）**：
   - `README.md:8` HTTP 402；
   - `README.md:9` 验证码页；
   - `README.md:14` JS 动态页，无正文；
   - `README.md:18` 站点已改为个人主页，原博客内容不可得（`/notes/terrain/` 404）；
   - `README.md:48` Wayback 快照内容为停更公告而非星球生成文章；
   - `README.md:51-56` Shadertoy 6 条 HTTP 403（Wayback 429 或压缩未解码）；
   - `README.md:37` 直连 TLS 失败，改用 Wayback 快照（已标注）。
   全部状态见 `external/_status.md:1-56`；逐条统计：HTTP 200 = 34，402 = 1，TLS 转 Wayback 成功 = 1，403 = 6；可达 35/42，可读且主题相关 32/42。
4. **只抓到博客首页最新一篇的条目**：Here Dragons Abound、forhinhexes、Undiscovered Worlds、Frozen Fractal（Blogspot/WordPress 首页只展示最新文）；其中 azgaar、forhinhexes、boristhebrave 的二级文章被顺藤抓取并出卡，其余未逐篇抓取。
5. **Dwarf Fortress / Tarn Adams 原则等关注点**：本清单无原文；仅二手提及与 3 条无摘要的演讲标题。报告中所有相关表述均为二手或 `[推断]`，详见 `external/27-dwarf-fortress-tarn-adams-in-repo.md`。
6. **未验证的公式/数值**：davidar、Azgaar、forhinhexes、Red Blob 的公式均为原文转写，未经本报告独立复现；其中不少是作者经验近似（`crude simulation`、“记不清来源”）。HTML 抽取的代码块缩进/换行可能有噪声，引用以数值与条件为准。
7. **抽取正文的锚点时效**：`external/_extracted/*.md` 的行号对当前抽取结果有效；若重新抓取或更换解析器，行号可能漂移。
8. **清单本身的信息缺口**：无日期、作者、语言、许可证、标签；本报告为每条补的“归类/状态”是本次人工判断（`[归纳]`）。
9. **未读的仓库 issue**：GitHub API 显示 1 个 open issue，本次未读取内容。
10. **语言与许可证**：仓库无 LICENSE；外部文章版权归各作者，本报告仅做研究性摘要与短引文。

## 15. 架构自测：十个必须能回答的问题

> 说明：本项目无源码，以下按“资料合集的结构 + 清单所指向资料给出的机制”作答；凡属对自研实现的建议均标 `[归纳]`。

### (1) 入口到第一帧模拟的完整调用链？

- **本项目**：无模拟代码。唯一入口是 `repos/37-procgen-links/README.md:1`（标题）→ `README.md:4`（Link Collections）→ `README.md:12`（Blogs）→ `README.md:26`（World Generation）→ 到具体 URL（如 `README.md:50`）→ 外网抓取 → 本报告 `external/_extracted/50.md` → `external/11-davidar-sim-glsl.md` 证据卡。抓取链工具：`tools/check_one.sh:1-12` → `tools/extract.py:1-130` → `external/_extracted/NN.md`（见 `APPENDIX.md` D.1）。
- **清单资料中的“第一帧”参考** `[归纳]`：davidar 的 shader 每帧执行“陨坑/板块/侵蚀/气候/生态”整套公式（`external/_extracted/50.md:6,12-152`）——无独立初始化阶段；Worlds 的编辑器/生成器先做高度图→气候→群系，再进入模拟器（`external/_extracted/29a.md:5-15,38-62`）；Generative Agents 是 `python reverie.py` → 输入 forked simulation 名 → 执行 run 加步数（`external/_extracted/35.md:55-85`）。本项目范围内没有“入口→第一帧”的代码调用栈。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

- **本项目**：无 tick。
- **清单资料的可归纳顺序** `[归纳]`（依 davidar `external/_extracted/50.md:12-156` 的文本顺序）：(a) 原行星地形（craters+noise）→ (b) 板块移动与碰撞抬升 + 热侵蚀 → (c) 水力侵蚀（8 邻域 + 流功率）→ (d) 气候（MSLP→高斯模糊→风+科里奥利→温度→水汽平流降水）→ (e) 生态 Lotka–Volterra → (f) 人类碳排放（末段脚本事件）。依赖方向是“地形→气候→生态→人类”，每步只用前一步的场；Worlds 的 8 档速度即对这一串系统的 tick 频率做缩放（`external/_extracted/29a.md:55-62`）。SotE 明确写出“依 prior layer 为 foundation”（`external/_extracted/31.md:42`）。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **本项目**：无代码文件可改；新增“条目”只需在 `README.md` 对应分区追加一行 URL（如 `README.md:6-56` 的格式），无 schema 校验。
- **清单资料中的扩展方式** `[归纳]`：Neighborly 的插件为 Python 模块、顶层 `load_plugin(sim)` 在加载时调用（`external/_extracted/33.md:118-127`）；Worlds 的 Mod 可新增/自定义群系、图层、区域元素、discoveries（`external/_extracted/29b.md:26`）；Village 改 `configGlobals.py`（`external/_extracted/34.md:22-23`）；Azgaar 改群系矩阵/`modifier`（`external/_extracted/91.md:48-52`）。**具体“新增一个物种/建筑要改哪些文件”在本清单中无资料**（Neighborly/Worlds 均只抓取了 README，未读源码）。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

- **本项目**：无智能体代码。
- **清单资料**：Village 的“按任意键=一天，随机事件：相遇交谈/酒吧斗殴；favor 低→攻击、好友→共饮”（`external/_extracted/34.md:16-30`）——事件表驱动的极简决策；Neighborly 的“社会规则/地点偏好/人生事件/关系”组件（`external/_extracted/33.md:26-30`）——由规则和事件流驱动，无显式感知-计划循环描述；Generative Agents 的 README 仅说智能体“模拟可信人类行为”，未在 README 展开记忆检索/规划细节（`external/_extracted/35.md:6`）。**行为树/GOAP/效用 AI 的完整决策链在本清单无对应资料**（RogueBasin 目录仅有文章标题，`external/_extracted/10.md:255-280`，未读正文）。

### (5) 实体如何存储、索引、查找、销毁？

- **本项目**：无实体。
- **清单资料** `[归纳]`：Neighborly 用 ECS（`external/_extracted/33.md:23`）且导 JSON；Generative Agents 用 storage 目录 + memory stream + step 回放/分叉（`external/_extracted/35.md:63-109`）；Red Blob 的区域/瓦片用平铺数组按 id 索引（`r_plate: Int32Array(numRegions)`，`external/_extracted/39.md:59-118`；tile id `face·N²+x·N+y`，`external/_extracted/42.md:18-27`）。销毁/回收机制清单中未涉及。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

- **本项目**：无。
- **清单资料**：仅 RogueBasin 目录列出 Pathfinding、Dijkstra Maps 等文章标题（`external/_extracted/10.md:263,276-279`），未读正文；Red Blob 的球面/立方体坐标（`external/_extracted/42.md:18-27,269-299`）提供空间邻接基础，但清单不包含寻路实现。BorisTheBrave 的分形 Voronoi 给出 O(1)/点 的空间分区查询（每层查 5×5 或 7×7 格 + 哈希，`external/_extracted/94.md:11,61-75,124-151`）。**复杂度与缓存细节在本清单中无资料**。

### (7) 世界如何生成、随机性/种子如何管理？

- **本项目**：世界生成是外部资料的核心主题：布点（Fibonacci+ε+jitter，`external/_extracted/37.md:23-43`、`external/_extracted/39.md:20-26`）→ 剖分（投影+2D Delaunay+缝合，`external/_extracted/38.md:23-39`）→ 板块/造山（`external/_extracted/39.md:59-160`）→ 侵蚀/水文（`external/_extracted/50.md:72-88`、`external/_extracted/17.md:5-7`）→ 气候/群系（`external/_extracted/50.md:96-130`、`external/_extracted/91.md:41-83`）→ 生态（`external/_extracted/50.md:140-152`）。每条资料都以种子/PRNG 参数为入口（如 `makeRandInt(SEED)`，`external/_extracted/39.md:87`；`hash2(layer, cell)` 确定性哈希，`external/_extracted/94.md:37-47`；`hash33` 陨坑偏移，`external/_extracted/50.md:46`），但**清单没有统一讨论“种子派生与管理”的文章**；`[归纳]` 建议自研用“世界种子→各子系统子种子→确定性 PRNG/哈希”的树状结构。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **本项目**：无存档。清单资料仅有：Generative Agents 的 storage 目录 + forked simulation + replay/demo（`external/_extracted/35.md:63-109,115-135`）；Neighborly 导出 JSON（`external/_extracted/33.md:31-32`）；Worlds 高度图导入（`external/_extracted/29a.md:7-13`）。**版本迁移、一致性、确定性回放在本清单无资料**，属空白项。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **本项目自身**：无性能问题（1 个文本文件）。本次抓取的性能瓶颈在“外部抓取”：Shadertoy 6 条 Cloudflare 403、extremelearning TLS 失败需 Wayback、Pinboard 验证码（`external/_status.md:12,33,46-51`）——用 `curl -L -A UA`、超时 30s、并发 8、失败重试、Wayback 兜底、`requests`/TLS 选项均试过（`tools/check_one.sh:1-12`）。
- **清单资料中的瓶颈与手段**：Voronoi 多边形 CPU 算力不足→转 compute shader→转 SPH（`external/_extracted/49.md:29-100`）；GPU 上“内存昂贵”是瓶颈（`external/_extracted/49.md:106-107`）；球面 demo 在 10 万点偏慢（`external/_extracted/38.md:57`）；高度图阴影用单遍线性扫描而非深度阴影（`external/_extracted/46.md:48-50`）；LOD 用 chunked quadtree 控制渲染量（`external/_extracted/44.md:44-58`）；组合生成器用“保守规则”降低重跑（`external/_extracted/15.md:13`）。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

- **本项目**：最小侵入扩展点是 **在 `README.md` 对应分区追加一行 URL**（遵循现有缩进/风格，如 `README.md:36-39` 的 Fibonacci Sphere 组）；或把新资源加入 `resources.json` 式的外部 JSON（`README.md:6`）。无需改任何代码或配置。
- **对自研 WorldBox-like 的映射** `[归纳]`：清单资料给出的最小扩展点为“插件注册函数 `load_plugin(sim)`（Neighborly，`external/_extracted/33.md:118-127`）+ 数据表（群系矩阵/规则权重/配置，`external/_extracted/91.md:48-52`、`external/_extracted/15.md:15-28`）+ 参数（SotE 数十个世界生成参数，`external/_extracted/31.md:36`、Village `configGlobals.py`，`external/_extracted/34.md:22-23`）”。即：上帝权力（改变气候/地形/降灾/加速）应做成“修改世界参数层或触发事件”的插件/命令，而不是改写核心模拟循环。

---

**附：本报告支撑材料清单**（详见 `EXTRA_INDEX.md`）：`SUMMARY.md`、`READING_LOG.md`、`ESSENCE.md`（12 条）、`APPENDIX.md`、`external/_status.md`（42 条全量核验表）、`external/01-*.md`–`27-*.md`（27 篇外部资料卡）、`external/_extracted/`（52 个抽取文本，40 个非空正文）、`external/_raw/`（原始抓取）、`tools/`（抓取/抽取脚本与 `links.tsv`）、`notes/`（4 篇 implemented + 1 篇 rejected 结构化 Agent Note，`verify=ok`）。

## 16. 分类必读 Top N 与“自研世界模拟学习+检索地图”

> 本章回应任务要求“对每类写要点综述并给出必读 Top N”“如何用这份清单构建自研世界模拟的学习+检索地图”“抓取 8–15 篇最高价值外部文章的逐篇提炼”。分类综述见 §1–§3，逐篇提炼见 `external/01-*.md`–`27-*.md`；本章给出**排序与检索入口**。

### 16.1 分类必读 Top N（按“对自研 WorldBox-like 的迁移价值”排序）

**A. 链接集合 / 维基（`README.md:4-10`，5 条）— 必读 Top 2**
1. `README.md:6` procgenspace `resources.json`：308 条、可机读、带 medium/tags，是二次检索的现成索引（`external/25-procgenspace-resources-json.md:9-17`）。
2. `README.md:10` RogueBasin Articles：Implementation 下的 Map/AI/FOV/Time/Extensibility 是最贴近“格子模拟游戏”的目录（`external/_extracted/10.md:20-29`）。
- 其余：`README.md:7` PCG Wiki（学习 PCG 定义与游戏目录，`external/_extracted/7.md:12-34`）；`README.md:8` 已 402；`README.md:9` Pinboard 验证码（不可读）。

**B. 从业者博客（`README.md:12-24`，11 条）— 必读 Top 4**
1. `README.md:19` Red Blob Games（Amit Patel）：交互式讲解 + 5 篇 /x/ 球面文章，是清单权重最高的单一来源（`external/24-redblobgames-home-amit-patel.md:4-20`）。
2. `README.md:21` Azgaar：群系生成的温度/降水公式与 22 种群系表（`external/12-azgaar-biomes.md:14-30`）。
3. `README.md:15` Here Dragons Abound：保守式 vs 创造式生成器的元设计反思（`external/14-heredragonsabound-home.md:9-28`）。
4. `README.md:16` for h in hexes：板块边界类型学与地形降水公式（`external/13-forhinhexes-tectonics-rain.md:13-24`）。
- 其余：`README.md:22` BorisTheBrave（分形抖动 Voronoi、NetHack CA，`external/15-boristhebrave-fractal-jittered-voronoi.md`）；`README.md:17` Undiscovered Worlds（逐月河流流量，`external/21-undiscoveredworlds-river-flow.md`）；`README.md:23` Frozen Fractal（Biomes 系列，`external/_extracted/23.md`）；`README.md:24` Job Talle（水力侵蚀、立方噪声等文章列表，`external/_extracted/24.md`）；`README.md:20` donjon（随机生成器工具集，`external/_extracted/20.md`）；`README.md:14` Nick's Blog（JS 站点，不可读）；`README.md:18` mewo2（已改名，原内容不可得）。

**C. 程序化历史 / 社会模拟（`README.md:28-35`，7 条）— 必读 Top 4**
1. `README.md:33` neighborly：低精度社会模拟 + ECS + 插件契约 + 明确 caveats（`external/18-neighborly.md:12-24`）。
2. `README.md:29` Worlds / WorldHistorySim：8 档历史速度、单一起点扩散、政体/语言/文化、Mod（`external/16-worldhistorysim-worlds.md:9-22`）。
3. `README.md:31` Songs of the Eons 0.2：板块→气候→水文→土壤→植被→资源的完整分层清单（`external/17-songs-of-the-eons.md:11-24`）。
4. `README.md:34` Village：OCEAN 五维人格 + 关系 favor + 每日随机事件的最小原型（`external/19-village.md:8-20`）。
- 其余：`README.md:35` Generative Agents（LLM 智能体，成本/限流警示，`external/20-generative-agents.md:11-27`）；`README.md:30` Acko Making Worlds Introduction（短文，见第 D 类第 4 条）；`README.md:29` 另一 URL 即 itch 页已并入第 2 条。

**D. 球面几何与行星地图（`README.md:36-46`，12 条，去重后 11 个来源）— 必读 Top 5**
1. `README.md:39` Red Blob Procedural map generation on a sphere：板块随机填充、阈值 -0.75、群系/河流（`external/01-redblob-planet-generation.md:12-26`）。
2. `README.md:38` Red Blob Delaunay+Voronoi on a sphere：投影+质心+缝合（`external/02-redblob-delaunay-voronoi-sphere.md:11-24`）。
3. `README.md:37` Extreme Learning 斐波那契球：公式与 ε 阶梯表（`external/05-extremelearning-fibonacci-sphere.md:11-28`）。
4. `README.md:41` Red Blob square tiling of sphere + `README.md:42` Planetary Dungeon：cube-sphere 坐标、跨面回卷、tile id（`external/03-redblob-square-tiling-sphere.md`、`external/04-redblob-planetary-dungeon.md`）。
5. `README.md:43` Catlike Coding Cube Sphere + `README.md:44` Acko Making Worlds 1：工程实现与 chunked LOD（`external/06-catlikecoding-cube-sphere.md`、`external/07-acko-making-worlds-1.md`）。
- 其余：`README.md:46` Willmott Tech Notes（Spore cube map 参数化、大圆性质、高度图阴影，`external/09-willmott-tech-notes.md`）；`README.md:45` Gaseous Giganticus（cubemap 纹理生成，`external/22-gaseous-giganticus.md`）；`README.md:30` 与 `README.md:44` 同系列；`README.md:47` earthgen-old 见 E 类。

**E. 算法/文章/工具/视频/GPU 演示（`README.md:47-56`，10 条）— 必读 Top 4**
1. `README.md:50` davidar Simulating worlds on the GLSL：全套环境公式（`external/11-davidar-sim-glsl.md:12-40`）。
2. `README.md:49` Patrick Celentano planet-sim Part 1：Voronoi→compute shader→SPH 的架构转向与“内存昂贵”（`external/10-patrickcelentano-planet-sim-1.md:11-28`）。
3. `README.md:47` earthgen-old：六边形二十面体球、干旱度→植被密度（`external/23-earthgen-old.md:10-24`）。
4. `README.md:46` Willmott Tech Notes（已列 D 类，亦可归此）。
- 其余：`README.md:48` Experilous（Wayback 抓到停更文，`external/26-directory-site-cards.md:19`）；`README.md:51-56` 6 条 Shadertoy（403 未读，但标题提示其覆盖 Tectonics/Protoplanet/Hydraulic Erosion/Global Wind circulation/Erosion on a Sphere，`external/_status.md:46-51`）。

**F. 《矮人要塞》/Tarn Adams 原则（任务关注点）— 必读 Top 0（本清单无此条目）**
- 本清单没有 Tarn Adams、Metadata-driven RAWs、抽象层级、Story Sifting 的任何条目（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`）。可用的最近入口是：neighborly README 列 DF 为灵感来源（`external/_extracted/33.md:12`）、Village README 明言受 DF 历史生成系统启发（`external/_extracted/34.md:6-8`）、resources.json 中 3 条 DF 演讲标题（`external/25-procgenspace-resources-json.md:14-17`）。`[推断]` 需另找一手来源（Bay12 官方博客、DF raw 文件结构、GDC 演讲录像）补齐。

### 16.2 本次抓取并提炼的 Top 15 外部文章（从 27 篇证据卡中排序）

| 排名 | 外部资料 | 对应 README 行 | 抓取状态 | 核心可迁移内容（一句） | 证据卡 |
|---|---|---|---|---|---|
| 1 | davidar.io《Simulating worlds on the GPU》 | `README.md:50` | 200 | 陨坑/板块/侵蚀/气候/生态全套公式（含流功率侵蚀、MSLP、温度、Lotka–Volterra） | `external/11-davidar-sim-glsl.md` |
| 2 | Red Blob《Procedural map generation on a sphere》 | `README.md:39` | 200 | 板块随机填充 + Δdistance<-0.75 造山 + 三距离场插值 | `external/01-redblob-planet-generation.md` |
| 3 | Red Blob《Delaunay+Voronoi on a sphere》 | `README.md:38` | 200 | 立体投影 + 2D Delaunay + 南极补点；质心替代外心 | `external/02-redblob-delaunay-voronoi-sphere.md` |
| 4 | Red Blob《Planetary Dungeon》 | `README.md:42` | 200 | tile id 编码、房间/门解耦、跨面回卷旋转表 | `external/04-redblob-planetary-dungeon.md` |
| 5 | Red Blob《Wraparound square tile maps on a sphere》 | `README.md:41` | 200 | 柏拉图立体对比、cross-face 坐标/朝向、失真三不可兼得 | `external/03-redblob-square-tiling-sphere.md` |
| 6 | Extreme Learning《Evenly distribute points on a sphere》 | `README.md:37` | TLS 失败→Wayback 200 | 斐波那契球公式、ε 阶梯表、δ* 3.09→3.35 | `external/05-extremelearning-fibonacci-sphere.md` |
| 7 | Catlike Coding《Cube Sphere》 | `README.md:43` | 200 | Side 参数化、6 面独立 quad、替代映射公式 | `external/06-catlikecoding-cube-sphere.md` |
| 8 | Andrew Willmott《Tech Notes》 | `README.md:46` | 200 | Spore cube map 大圆性质、单遍高度图阴影 | `external/09-willmott-tech-notes.md` |
| 9 | Azgaar《Biomes generation and rendering》 | `README.md:21`（二级） | 200 | 温度/海拔公式、100×10 群系矩阵、22 种群系表 | `external/12-azgaar-biomes.md` |
| 10 | Patrick Celentano《Simulating a Planet on the GPU: Part 1》 | `README.md:49` | 200 | Voronoi→compute shader→SPH；计算便宜内存昂贵 | `external/10-patrickcelentano-planet-sim-1.md` |
| 11 | Acko《Making Worlds 1 - Of Spheres and Cubes》 | `README.md:44` | 200 | quadcube 选型、chunked LOD 四叉树、chunk 互不依赖 | `external/07-acko-making-worlds-1.md` |
| 12 | neighborly README | `README.md:33` | 200 | 低精度社会模拟、ECS、load_plugin(sim)、caveats | `external/18-neighborly.md` |
| 13 | BorisTheBrave《Fractal Jittered Voronoi Partitions》 | `README.md:22`（二级） | 200 | 分层 Voronoi + 父链追溯、O(1)/点 分形边界 | `external/15-boristhebrave-fractal-jittered-voronoi.md` |
| 14 | Undiscovered Worlds《River flow》 | `README.md:17` | 200 | 河流流量必须 12 个月从上游累计 | `external/21-undiscoveredworlds-river-flow.md` |
| 15 | Worlds README / itch 页 | `README.md:29` | 200 | 8 档速度、单一起点扩散、政体/语言/文化、Mod | `external/16-worldhistorysim-worlds.md` |

> 说明：27 篇证据卡中 15 篇对应上表 Top 15（卡 01–07、09–12、15、16、18、21）；其余 12 篇为：系列开篇短文（08）、forhinhexes 板块/降水卡（13）、Here Dragons Abound 首页反思（14）、Village（19）、Generative Agents（20）、Gaseous Giganticus（22）、Earthgen（23）、Red Blob 首页（24）、resources.json 统计（25）、目录速览（26）与 DF 缺口核查（27）。完整 42 条状态见 `external/_status.md`。

### 16.3 如何用这份清单构建自研世界模拟的“学习 + 检索地图”

**学习路径（10 周 / 4 阶段，按依赖顺序）**：

| 阶段 | 周 | 目标 | 读什么（按顺序） | 产出物 |
|---|---|---|---|---|
| 阶段 0：建立语感 | 1 | 理解 PCG 与这份清单的边界 | `README.md:1-56` → PCG Wiki（`external/_extracted/7.md:12-34`）→ Red Blob 首页（`external/_extracted/19.md:4-41`） | 一份“主题—来源”索引表（用 resources.json 的 medium/tags 字段，`external/25-procgenspace-resources-json.md:9-17`） |
| 阶段 1：平面世界生成 | 2–3 | 用格子/多边形做一个可玩地形 | davidar（公式，`external/11-davidar-sim-glsl.md`）→ Azgaar（温度/群系矩阵，`external/12-azgaar-biomes.md`）→ forhinhexes（板块/降水，`external/13-forhinhexes-tectonics-rain.md`）→ Undiscovered Worlds（逐月河流，`external/21-undiscoveredworlds-river-flow.md`）→ NetHack CA（`external/15-boristhebrave-fractal-jittered-voronoi.md`） | 第一版世界生成器：高度→温度/降水→群系→河流→洞穴 |
| 阶段 2：球面与大规模 | 4–6 | 球面/大洲与渲染/性能 | 斐波那契球（`external/05-extremelearning-fibonacci-sphere.md`）→ Red Blob 球面 Delaunay（`external/02-*.md`）→ Red Blob 星球生成（`external/01-*.md`）→ cube-sphere 4 篇（`external/03/04/06/07-*.md`）→ Willmott（`external/09-*.md`）→ Celentano（`external/10-*.md`） | 球面世界原型 + 分块 LOD 渲染 |
| 阶段 3：历史与社会 | 7–9 | 在世界上长出文明与故事 | Worlds（`external/16-worldhistorysim-worlds.md`）→ SotE（`external/17-songs-of-the-eons.md`）→ neighborly（`external/18-neighborly.md`）→ Village（`external/19-village.md`）→ Generative Agents（`external/20-generative-agents.md`）→ davidar 生态（`external/11-davidar-sim-glsl.md:33-40`） | 宏观历史 tick（8 档速度）+ 事件/关系/政体最小模型 |
| 阶段 4：质量与工程化 | 10 | 不烂尾：失败率、Mod、存档 | Here Dragons Abound（保守规则/温度，`external/14-heredragonsabound-home.md`）→ neighborly 插件（`external/_extracted/33.md:118-127`）→ Worlds Mod（`external/_extracted/29b.md:26`）→ Generative Agents 存档/回放（`external/_extracted/35.md:63-109`） | 插件/数据表规范、存档格式、失败率监控 |

**按问题检索的入口（“问题 → 先查哪条 → 锚点”）**：

| 你要解决的问题 | 第一入口 | 第二入口 | 关键锚点 |
|---|---|---|---|
| 怎么在球面均匀布点？ | `README.md:37` Extreme Learning | `README.md:38` Red Blob 布点 | `external/_extracted/37.md:23-43,104-199` |
| 球面怎么剖分成区域？ | `README.md:38` Delaunay+Voronoi | `README.md:47` Earthgen（二十面体六边形） | `external/_extracted/38.md:23-53` |
| 板块/山脉怎么造？ | `README.md:39` Red Blob planet generation | `README.md:50` davidar、`README.md:16` forhinhexes | `external/_extracted/39.md:59-160` |
| 气候/降水/温度公式？ | `README.md:50` davidar | `README.md:21` Azgaar、`README.md:16` forhinhexes | `external/_extracted/50.md:96-130` |
| 群系怎么查表？ | `README.md:21` Azgaar | `README.md:47` Earthgen（干旱度） | `external/_extracted/91.md:41-83` |
| 河流/水文？ | `README.md:17` Undiscovered Worlds | `README.md:50` davidar（流功率侵蚀） | `external/_extracted/17.md:5-7`、`external/_extracted/50.md:72-88` |
| 侵蚀/地形演化？ | `README.md:50` davidar | `README.md:24` Job Talle（hydraulic erosion 文章） | `external/_extracted/50.md:72-88`、`external/_extracted/24.md:34-38` |
| 立方体球/跨面坐标？ | `README.md:41/42` Red Blob | `README.md:43/44` Catlike/Acko | `external/_extracted/41.md:66-73`、`external/_extracted/42.md:18-27,269-299` |
| 大世界 LOD/渲染？ | `README.md:44` Acko | `README.md:46` Willmott | `external/_extracted/44.md:44-58` |
| 历史模拟/速度档？ | `README.md:29` Worlds | `README.md:31` SotE | `external/_extracted/29a.md:55-62`、`external/_extracted/31.md:31-42` |
| 社会模拟/人物 AI？ | `README.md:33` neighborly | `README.md:34` Village、`README.md:35` Generative Agents | `external/_extracted/33.md:19-38`、`external/_extracted/34.md:13-37` |
| 生成器质量/不烂尾？ | `README.md:15` Here Dragons Abound | `README.md:22` BorisTheBrave（CA 细节） | `external/_extracted/15.md:7-28`、`external/_extracted/95.md:7-20` |
| LOS/寻路/视野？ | `README.md:10` RogueBasin 目录 | （清单无正文） | `external/_extracted/10.md:255-290` |
| Mod/数据驱动？ | `README.md:33` neighborly 插件 | `README.md:29` Worlds Mod、`README.md:31` SotE 参数 | `external/_extracted/33.md:118-127` |
| Dwarf Fortress/Tarn Adams 原则？ | **本清单无** | 二手：neighborly/Village README | `external/27-dwarf-fortress-tarn-adams-in-repo.md:15-21` |
| 还有哪些没读的高价值资料？ | `README.md:6` resources.json | tags：Terrain 45、Erosion 18、Biomes 5、Simulation 4、Narrative 11 | `external/25-procgenspace-resources-json.md:13-17` |

**检索地图的维护规则（来自本次经验）**：
1. 每条新增资料必须带 `README 行号 / 原 URL / 最终 URL / HTTP 状态 / 抽取字符数 / 主题标签 / 证据卡路径`——格式见 `external/_status.md:3-51` 与 `tools/links.tsv`。
2. 每月重跑一次 `tools/check_one.sh` 式健康检查，链接失效（404/402/403/迁移/改版）要及时更新状态并把 Wayback 快照记入 `external/_raw/`。
3. 对“清单不含但任务需要”的主题（如 DF/Tarn Adams、ECS 实现、寻路、存档迁移、网络同步），在学习地图中显式标为“缺口 → 另找一手来源”，不要用二手转述冒充原文。

---

**最终自检**：REPORT.md 覆盖 0–15 章 + 第 16 章检索地图；每章至少 3 条带真实 `文件:行号` 的锚点（README 行号 / `external/_extracted` 行号）；全部数字与公式可在 `external/_extracted/*.md` 逐条复核；《矮人要塞》Tarn Adams 相关关注点已给出无条目核查证据而非编造。全报告配套 27 篇证据卡、42 条状态表、12 条 ESSENCE、APPENDIX（字段/参数/公式/链路/110 条锚点/术语/未验证）与 5 篇 Agent Note（verified）。
