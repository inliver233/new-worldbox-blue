# 外部资料卡 02：Red Blob Games《Delaunay+Voronoi on a sphere》（球面 Delaunay 三角剖分与 Voronoi）

- 对应仓库条目：`README.md:38`（World Generation → Fibonacci Sphere 下第 2 条：`https://www.redblobgames.com/x/1842-delaunay-voronoi-sphere/`）
- 作者/站点：Amit Patel（Red Blob Games）；ProcJam 2018
- 抓取状态：成功。curl HTTP 200，37854 字节；正文抽取 8166 字符，见 `external/_extracted/38.md`，原始 HTML `external/_raw/38.body`
- 原文链接：https://www.redblobgames.com/x/1842-delaunay-voronoi-sphere/
- 对应自研支柱：网格/环境物理（球面网格数据基础）

## 一句话价值
回答“如何在球面上用现成的 2D Delaunay 库做 Voronoi 剖分”——用球极投影变换输入、不改算法、再把输出投回球面；并给出球面 Voronoi 的实用替代（质心而非外心）。

## 核心要点（按原文）
1. **从均匀点到 Fibonacci Sphere**：先用斐波那契球布点，再加扰动；作者指出斐波那契球在两极的图案与别处不同（`external/_extracted/38.md:13-19`）。
2. **用 2D 库做球面 Delaunay 的关键技巧**：
   - 用立体投影（stereographic projection）把球面点投到无限平面（北半球进单位圆内、南半球在圆外）；
   - 原样运行 2D Delaunay 库；
   - 把结果投回球面（`external/_extracted/38.md:23-28`）。
   - 作者总结的方法论：“instead of modifying an algorithm, you can often modify the input data, run an unmodified algorithm, and then modify the output data”。
3. **南极的洞**：Delaunay 的外边界（凸包）会在南极附近卷成一个小多边形孔洞；补法是在南极加一个新点，把洞的边连到新点（复用作者 dual-mesh 库的代码）。改进方案是旋转点集让最后一个点恰在南极、不参与剖分再缝回去，但未实现（`external/_extracted/38.md:28-39`）。
4. **Voronoi 顶点**：Voronoi 区域由相邻三角形的外心连接而成；球面三角形外心需专门公式（来自 StackOverflow），外心略在球内，可用 `d = sqrt(x²+y²+z²)` 归一化到球面（`external/_extracted/38.md:47-51`）。
5. **实际项目用质心替代外心**：作者多数 Voronoi 地图项目把顶点放在三角形质心而不是外心——“更便宜，且保证每条区域边长度合理”；外心会让一些边长很小或为零，妨碍沿边放道路与河流（`external/_extracted/38.md:53`）。
6. **工具链**：Delaunator 做剖分，regl.js 渲染，glMatrix 少许矩阵；推荐 Philippe Riviere 的 d3-geo-voronoi，但作者因 mapgen4 依赖 Delaunator 数据结构而自己实现（投影约 10 行代码）（`external/_extracted/38.md:43,65`）。
7. **等价视角**：Mikola Lysenko 指出球面 Delaunay 等价于求球面点的凸包（`external/_extracted/38.md:74`）。

## 关键公式 / 算法 / 参数
- 球面外心归一化：`d = sqrt(x² + y² + z²)`，新坐标 `(x/d, y/d, z/d)`（`external/_extracted/38.md:51`）。
- 点集选择：Fibonacci Sphere（替代方案：细分二十面体，后者可避免两极图案差异）。
- 跳点修复：南极加 1 点或“旋转后剔除 + 缝回”。

## 可迁移结论
- 对自研世界模拟：如果目标支持球面星球，第一步不必自写球面几何库；先确定图结构（Voronoi 区域邻接 + 边），用“投影-现成算法-反投影”即可。
- 选择质心（centroid）而非外心（circumcenter）作为区域顶点：对后续“沿边走”的系统（道路、河流、边界）更稳，这是很值得直接抄的工程取舍。
- 数据规模：作者提到预期会有“half a million points（50 万点）”，说明方案设计时就考虑了大规模；但 demo 在 10 万点时已偏慢（`external/_extracted/38.md:39,57`）。

## 原文摘录（关键句）
> “instead of modifying an algorithm, you can often modify the input data, run an unmodified algorithm, and then modify the output data.”（`external/_extracted/38.md:26`）
> “Voronoi places the vertices at the circumcenters of the Delaunay triangles; I'm instead placing the vertices at the centroids of those triangles. Not only is this cheaper to calculate, it ensures that all the region edges have a reasonable length.”（`external/_extracted/38.md:53`）

## 抓取备注与局限
页内交互 demo 与图片未保留；数学证明与论文链接（Otfried 2001、UPenn 讲义）只记了标题/链接，未抓取。
