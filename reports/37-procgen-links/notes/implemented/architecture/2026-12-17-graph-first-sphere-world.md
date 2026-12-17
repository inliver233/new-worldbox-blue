# Agent Note: 以“图（Voronoi 区域邻接）”而非栅格作为球面世界生成的核心数据结构

Status: implemented

## Problem

清单 `README.md:38-44` 下的 5 篇球面几何资料指向同一个工程问题：如何在球面上生成可模拟、可沿边放置河流/道路/群系的区域网格。若直接按像素栅格做球面地图，会遇到经纬网格极点退化、立方体球跨面坐标与朝向混乱、面积失真等问题；若从零写球面几何算法，又超出小团队预算。需要一个已被多份独立资料验证过的“世界数据核心结构”选择。

## Decision

本报告采纳的迁移结论是：**球面世界的第一手数据是 Voronoi 区域图（点 + 邻接 + 每区域属性数组），栅格/渲染只是它在立方体面或平面上的投影**。清单内资料给出一致做法：

- 布点：Fibonacci Sphere（`external/_extracted/38.md:13-19`），可叠加 jitter（Red Blob 星球生成自述等距点“look boring”，`external/_extracted/39.md:20-26`）。
- 建图：用立体投影把球面点投到平面，跑未修改的 2D Delaunay（Delaunator），再反投影；南极凸包洞用额外一点缝合（`external/_extracted/38.md:23-39`）。作者原则是“modify the input data, run an unmodified algorithm, and then modify the output data”（`external/_extracted/38.md:26`）。
- 区域顶点用三角形**质心**而非外心，保证边长合理、便于沿边放道路与河流（`external/_extracted/38.md:53`）。
- 区域属性用并行数组存：`r_plate: Int32Array(numRegions)` 表示每区域归属的板块种子 id，`-1` 为未分配（`external/_extracted/39.md:59-118`）。
- 立方体球作为渲染/玩法承载层：全局 tile id `id = face·N² + x·N + y`、面朝向 `orientation ∈ {0..3}`、单轴跨面回卷（`external/_extracted/42.md:18-27,269-299`）；Spore 侧还证明该投影下 cube 空间直线就是球面大圆，玩法可退化为 2.5D 平面 + 跨面 wrap（`external/_extracted/46.md:26`）。
- 不用自写球面 Delaunay 库；d3-geo-voronoi 是备选（`external/_extracted/38.md:43`）。

## Alternatives considered

- **直接用经纬度栅格（lat/lon grid）** — 最强论据是：实现最简单，已有大量气候/地形栅格数据与算法可直接复用，也便于每格属性数组。被否原因：极点附近格距趋近 0（Acko 指出 cube map 失真“much smaller than e.g. a lat-long grid, where the grid spacing actually approaches zero near the poles”，`external/_extracted/44.md:42`），且无法“走过极点并保持方向”；对以格子承载人口/资源的模拟会引入严重面积偏差。
- **纯立方体球栅格（不用 Voronoi 区域图）** — 最强论据是：Red Blob 与 Catlike Coding 给出完整可抄实现（`external/_extracted/41.md:40-75`、`external/_extracted/43.md:85-220`），且世界模拟本来就是格子化的，无需多边形区域层。被否原因：立方体球仍有不可消除的角点失真（“at the corner of cube sides only three cells touch a grid intersection”，`external/_extracted/43.md:632`），且跨面朝向/双轴越界是持续 bug 源（`external/_extracted/42.md:257-314`）；作为**渲染/方块玩法**层可行，但作为**气候/河流/国家**等需要沿边与邻接查询的模拟层，图结构更稳。因此本报告取其折中：区域图做模拟核心，cube-sphere 做表现层。
- **自写球面 Delaunay/Voronoi 库** — 最强论据是：可省去投影/缝合步骤、支持任意点数与增量更新。被否原因：`external/_extracted/38.md:43` 明说投影仅约 10 行、缝合可复用已有代码，而 d3-geo-voronoi “probably more robust”；自写无必要。

## Consequences

- **收益**：河流、道路、群系、板块边界等系统只需操作区域邻接图，可以在平面 Voronoi、球面 Voronoi、六边形二十面体网格之间复用；南方古陆/极点问题被压缩为一次性的建图步骤，运行时不碰球面几何。
- **代价与已知上限**：多出一套建图管线（投影、缝合、外心/质心取舍）；区域图不是规则的，若玩法要求正方形瓦片（如 WorldBox 式格子）仍需额外映射；Voronoi 区域数量大时建图慢（10 万点 demo 已偏慢，`external/_extracted/38.md:57`）。重访信号：当世界需要“逐格可建造/逐格流体”时，区域图不足以承载微观，需要回到格子层并用同一套 cube-sphere 规则。
- **证据来源**：以上均为清单指向的外部资料结论，本仓库本身无代码；本报告未独立实现验证这些算法。
