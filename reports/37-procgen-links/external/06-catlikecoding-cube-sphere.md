# 外部资料卡 06：Catlike Coding《Cube Sphere》（Unity 程序化网格：立方体球）

- 对应仓库条目：`README.md:43`（World Generation → Square tiled planet 下第 3 条：`https://catlikecoding.com/unity/tutorials/procedural-meshes/cube-sphere/`）
- 作者/站点：Jasper Flick（Catlike Coding），Unity 2020.3.23f1 教程
- 抓取状态：成功。curl HTTP 200，41471 字节；正文抽取 23842 字符，见 `external/_extracted/43.md`，原始 HTML `external/_raw/43.body`
- 原文链接：https://catlikecoding.com/unity/tutorials/procedural-meshes/cube-sphere/
- 对应自研支柱：网格/环境物理（球面网格生成）、性能与并行（Job/Burst 式并行网格生成）

## 一句话价值
从工程实现角度给出 Unity 程序化网格里“立方体→球面”的完整构造：6 面独立 quad、Side 参数化、法线/切线重算、以及一种比简单归一化更均匀的替代映射公式。

## 核心要点（按原文）
1. **为什么不用 UV 球**：UV 球顶点在极点堆积；立方体球把顶点从立方体向中心拉/推到球面，分布更均匀（`external/_extracted/43.md:9`）。
2. **结构化生成**：`CubeSphere : IMeshGenerator` 的 Bounds 为 2×2（即立方体 [-1,1]³）；以 `u` 为列、`v` 为行循环（`external/_extracted/43.md:13-65`）。
3. **Side 结构**：每个立方体面用一个 `Side { float3 uvOrigin, uVector, vVector; float3 normal; float4 tangent; }` 描述，支持任意位置与朝向（`external/_extracted/43.md:87-93,159-180`）。
4. **顶点复用**：相邻 quad 共享 2 个顶点（下一行的 C/D 作为下一轮的 A/B），并消除 v 偏移的重复加法（`external/_extracted/43.md:192-220`）。
5. **法线与切线**：位置归一化后法线不能再用立方体面法线；每 quad 用 `normalize(pB-pA)` 作为切线、`normalize(cross(pC-pA, tangent))` 等计算法线，使每格更“平”（faceted）（`external/_extracted/43.md:507,534-601`）。
6. **失真无法消除**：归一化时面中心顶点不动、角顶点移动最多；面中心格子接近方形、角附近严重变形。原因是“角点只有 3 个格子相交，其他地方总是 4 个”，是拓扑性不可避免地（`external/_extracted/43.md:632`）。
7. **替代映射（更均匀）**：
   - 二维类比（正方形映射到圆）：`c = (x·sqrt(1-y²/2), y·sqrt(1-x²/2))`；
   - 三维立方体到球面：
     `a = x·sqrt(1 - (y²+z²)/2 + (y²z²)/3)`
     `b = y·sqrt(1 - (x²+z²)/2 + (x²z²)/3)`
     `c = z·sqrt(1 - (x²+y²)/2 + (x²y²)/3)`
   - 代码：`p * sqrt(1f - ((p*p).yxx + (p*p).zzy)/2f + (p*p).yxx * (p*p).zzy / 3f)`（`external/_extracted/43.md:638-686`）。
   - 结果：比简单归一化更均匀地分布，但点改为在面边缘中部堆积（`external/_extracted/43.md:664-686`）。

## 关键公式 / 算法 / 参数
- 简单归一化：`CubeToSphere(p) = p / |p|`。
- 替代映射（原文最终代码）：
  ```
  static float3 CubeToSphere (float3 p) =>
      p * sqrt(1f - ((p*p).yxx + (p*p).zzy) / 2f + (p*p).yxx * (p*p).zzy / 3f);
  ```
- 网格调度：`MeshJob<CubeSphere, SingleStream>.ScheduleParallel`（Unity Jobs）（`external/_extracted/43.md:70-75`）。

## 可迁移结论
- 自研引擎若采用“立方体球”网格，可直接抄这份 6 面参数化 + 替代映射；它比 UV 球更适合需要均匀格子的世界模拟（每格面积/邻接尽量一致）。
- 网格生成应把“面（Side）”抽象成可配置的 6 个实例，便于将来做 LOD（不同分辨率的面）与分块加载。
- 切线/法线按每 quad 独立计算意味着“per-cell 网格”与“逐格着色/纹理”天然匹配，对应 WorldBox 式的格子化世界。

## 原文摘录（关键句）
> “There is no way to eliminate this distortion, because at the corner of cube sides only three cells touch a grid intersection, while everywhere else it's always four cells.”（`external/_extracted/43.md:632`）
> “Just like for the circle, the alternative mapping produce a more uniform vertex layout than simple normalization.”（`external/_extracted/43.md:686`）

## 抓取备注与局限
这是系列教程第 6 篇，前 5 篇（SquareGrid 等基础）未抓取；文末“Seamless Cube Sphere”下一篇未抓取。代码含 Unity 特有类型（float3/float2€ 等，€ 为抽取时转义残留）。
