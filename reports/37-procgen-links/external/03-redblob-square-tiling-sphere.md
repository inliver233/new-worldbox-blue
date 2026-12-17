# 外部资料卡 03：Red Blob Games《Wraparound square tile maps on a sphere》（球面可回绕方形瓦片地图）

- 对应仓库条目：`README.md:41`（World Generation → Square tiled planet 下第 1 条：`https://www.redblobgames.com/x/1938-square-tiling-of-sphere/`）
- 作者/站点：Amit Patel（Red Blob Games）
- 抓取状态：成功。curl HTTP 200，39514 字节；正文抽取 11762 字符，见 `external/_extracted/41.md`，原始 HTML `external/_raw/41.body`
- 原文链接：https://www.redblobgames.com/x/1938-square-tiling-of-sphere/
- 对应自研支柱：网格/环境物理（地图拓扑与坐标）、表现层（LOD 与球面渲染）

## 一句话价值
在“有限但可无限滚动”的球面世界上放方形瓦片的系统设计笔记：需求定义、柏拉图立体对比、立方体→球面映射、跨面坐标与朝向、以及“面积/长宽比/角度不可兼得”的失真三角。

## 核心要点（按原文）
1. **先写清行为需求**：东西可回绕；南北不翻面；可以走过极点并保持“面朝反向”；越靠近极点绕一圈耗时越短——这些都不同于圆柱/环面（`external/_extracted/41.md:13-19`）。
2. **把球展开成平面需要补 720° 曲率**：常规做法是用五种柏拉图立体；顶点是“奇点”。表格给出四面体 4 个 180°、立方体 8 个 90°、八面体 6 个 120°、二十面体 12 个 60°、十二面体 20 个 36° 的奇点/失真/可铺贴情况（`external/_extracted/41.md:23-34`）。
3. **选二十面体+六边形的原因**：失真最小的是十二面体，但其五边形面不好铺；因此业界常用二十面体三角面铺六边形（12 个奇点处放五边形）。作者偏爱四面体，因为可用单个 (x,y) 坐标表示位置并允许方形瓦片（`external/_extracted/41.md:34-36`）。
4. **立方体→球面两件事分开**：视觉上的映射（把立方体面变形到球）与玩法上的表面坐标（距离、移动、跨面）基本独立；后者更难（`external/_extracted/41.md:42-48`）。
5. **立方体到球面（gnomonic）**：对每个面上的点做向量归一化 `(x,y,z)/sqrt(x²+y²+z²)` 即可；但面中心被放大、边缘被压缩（面积失真）（`external/_extracted/41.md:50-56`）。
6. **立方体表面坐标**：作者用“行 0/1/2 + 列 0..3”的面编号（极点面只有列 0）+ 面内 (x,y) + 朝向（0=北,1=东,2=南,3=西）；跨面只有三种情况：极点到赤道、赤道到赤道、赤道到极点（`external/_extracted/41.md:66-73`）。
7. **面内坐标先用屏幕空间**：越过 0–1 就切面、回卷并依朝向旋转；作者自评“probably not the best way”，但 demo 可用（`external/_extracted/41.md:75`）。
8. **失真不可全消**：想同时要等面积、等长宽、等角度三条不可能；只能把失真在类型间挪、或在球面区域间挪。常见的 tangent adjustment 为把坐标 w 变换为 `π/4 * atan(w)`（`external/_extracted/41.md:79-92`）。
9. **可借鉴的工业系统**：NASA/Goddard 的 quadrilateralized spheres（COBE）、NASA/JPL 的 HEALPix、NOAA 的 FV3 有限体积球网格；Google S2 有 tangent/quadratic/linear 编译期选项（`external/_extracted/41.md:104,118`）。
10. **作者的一周项目自我约束**：只想验证可行性，失真修正只做到“够用”，并明说它只给 minimap 用（`external/_extracted/41.md:106`）。

## 关键公式 / 算法 / 参数
- 立方体→球面：`p' = p / |p|`（gnomonic 归一化）。
- tangent adjustment：`w → π/4 * atan(w)`；逆向为 `tan(w' * π)`（作者自注“is this right? check the papers again”，原文存疑，`external/_extracted/41.md:81-85`）。
- 柏拉图立体奇点表：tetrahedron 4×180°；cube 8×90°；octahedron 6×120°；icosahedron 12×60°；dodecahedron 20×36°。

## 可迁移结论
- 自研世界模拟若采用“球面世界 + 方形/六边形网格”，先确定跨面规则与朝向，否则摄像机/寻路/视野会在极点出错；Red Blob 的三类跨面转换是最小可运行参考。
- 对世界模拟器（非渲染器）而言，面积失真会直接变成“每格人口/资源承载力不均”；至少要做一次面积校正或在玩法层按真实球面距离计算。
- 把“网格失真”文档化：它和经纬网格一样在极点退化，但 cube 方案把奇点数量从 2（极点各 360°）变成 8（各 90°），更适合基于局部邻域的模拟。

## 原文摘录（关键句）
> “The more singularities there are, the smaller each distortion can be. We get the smallest vertex distortions with dodecahedrons, but we don't have a nice way to tile their pentagon faces, so we instead use isocahedrons with the triangle faces tiled with hexagons (with 12 pentagons at the singularities).”（`external/_extracted/41.md:34`）
> “We can't have it all! As far as I can tell, the only things we can do are change the distortions from one type to another, or move them from one area of the cube to another.”（`external/_extracted/41.md:92`）

## 抓取备注与局限
文中交互式经纬网/立方体演示与多张图丢失；论文仅记标题。文末“next step”指向后续的 Planetary Dungeon（本仓库 `README.md:42` 另一条链接）。
