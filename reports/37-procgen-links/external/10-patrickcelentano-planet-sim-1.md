# 外部资料卡 10：Patrick Celentano《Simulating a Planet on the GPU: Part 1》

- 对应仓库条目：`README.md:49`（World Generation 独立条目：`https://www.patrickcelentano.com/blog/planet-sim-part-1`；抓取时已重定向到 `https://patrickcelentano.com/blog/2022-06-01-planet-sim-part-1/`）
- 作者/站点：Patrick Celentano
- 抓取状态：成功（跟随 301/302 到新域名）。curl HTTP 200，20433 字节；正文抽取 6033 字符，见 `external/_extracted/49.md`，原始 HTML `external/_raw/49.body`
- 原文链接：https://www.patrickcelentano.com/blog/planet-sim-part-1
- 对应自研支柱：网格/环境物理（板块构造、流体模拟）、性能与并行（GPU compute shader）

## 一句话价值
记录作者打造“SimEarth 2 式行星模拟”的三次架构转向：Voronoi 多边形（CPU 太慢）→ cubemap 计算着色器（无法形变）→ 球面 SPH 粒子（可形变但难写），核心经验是“计算便宜、内存昂贵”。

## 核心要点（按原文）
1. **动机**：怀念 SimEarth，认为市面上（文中点名 WorldBox、Worlds 等）没有能玩板块构造、洋流等“深层因素”的模拟；想补上“大陆漂移/大气/生命进化”（`external/_extracted/49.md:7-25`）。
2. **第一代：多边形（Delaunay + Voronoi）**：用球面多边形表示地理特征，勉强做出了有点样子的星球和水面 shader；但根本问题是**板块碰撞需要极大量多边形**才能建模正确；Unity & C# 下增加多边形数量成本过高，转 C++/SDL2+Vulkan 又发现自研引擎工程浩大，回到 Unity（`external/_extracted/49.md:29-49`）。
3. **第二代：cubemap overlap + compute shader**：将星球分成 cubemap 像素，用 GPU 计算着色器做板块碰撞、俯冲、洋中脊扩张，但**板块从不形变**，无法在汇聚边界真实变形地壳（`external/_extracted/49.md:53-81`）。
4. **第三代：SPH（Smoothed-Particle Hydrodynamics）**：受“沙堆物理模拟板块边界”启发，想用可互相碰撞的“地壳粒子”形成山脉与山谷，并同样用于空气和水；决定在球面上用 compute shader 实现 SPH（`external/_extracted/49.md:84-100`）。
5. **GPU 编程教训**：写/调试/分析 compute shader 很难，只能做“计算机科学”（提假设→实验验证）；最大心得：“**computation is cheap and memory is expensive!**”（`external/_extracted/49.md:102-108`）。
6. **下一步**：洋流方向地图模式、空气环流可视化（移动云层）、风从暖洋面携带水汽并在山地形成雨影、洋流加温空气（如北大西洋暖流）、热点/火山/岩石类型、优化到 Surface Book 2 以外硬件（`external/_extracted/49.md:111-130`）。

## 关键公式 / 算法 / 参数
无显式公式。技术栈要点：Delaunay+Voronoi → compute shader（cubemap overlap）→ SPH 粒子；平台 Unity/C#（曾尝试 C++/SDL2/Vulkan）。

## 可迁移结论
- 对自研 WorldBox-like：若只做 2D 网格世界，Voronoi 多边形的“碰撞需海量多边形”问题可避免（格子本来就多）；但板块/形变若要做，SPH/粒子或连续高度场 + 侵蚀比“移动板块多边形”更现实。
- “计算便宜、内存昂贵”对 GPU/多线程世界模拟同样成立：数据布局（SoA、显存带宽、避免来回搬运）优先于算力。
- 模拟“深层因素”的野心要配预算：作者一年做一步仍未到可玩；自研应把板块、气候、洋流拆成可独立上线的层。

## 原文摘录（关键句）
> “I learned a great deal in the process, most notably that computation is cheap and memory is expensive!”（`external/_extracted/49.md:106-107`）
> “I miss Sim Earth... but it's not 1990. We have 32 years of computing advances at our backs and yet no SimEarth 2.”（`external/_extracted/49.md:7-10`）

## 抓取备注与局限
为 Part 1，后续 Part 2 未发布/未抓取；页面内嵌的演示视频与截图未保留。文中提到 “WorldBox and Worlds”，是仓库外第三方对相关项目的评价。
