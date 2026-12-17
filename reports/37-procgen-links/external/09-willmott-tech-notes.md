# 外部资料卡 09：Andrew Willmott《Tech Notes》（Spore/SimCity 行星与地形技术笔记）

- 对应仓库条目：`README.md:46`（World Generation → Square tiled planet 下第 6 条：`https://www.andrewwillmott.com/tech-notes`）
- 作者/站点：Andrew Willmott（Maxis/EA，Spore、SimCity 等）
- 抓取状态：成功。curl HTTP 200，13107 字节；正文抽取 9445 字符，见 `external/_extracted/46.md`，原始 HTML `external/_raw/46.body`
- 原文链接：https://www.andrewwillmott.com/tech-notes
- 对应自研支柱：网格/环境物理（球面参数化、距离场）、性能与并行（CPU 扫描算法）

## 一句话价值
来自商业 3D 星球游戏（Spore）与城市模拟（SimCity）的一手技术备忘：cube map 球面参数化与 Jacobian、距离场/体积 AO、单遍高度图投影阴影。

## 核心要点（按原文）
1. **Spore 的球面行星**：SIGGRAPH 演讲没覆盖的细节在此补：使用“inflated cube maps（充气立方体贴图）”，推导了把 cube map 空间属性变换到球面物体空间的 Jacobian（主要用于从球面地形高度场便宜地生成法线贴图：先在 2D 做有限差分再变换）（`external/_extracted/46.md:18-20`）。
2. **一致的 cube map 参数化**：本地 uv 坐标取 XYZ 的一致排列，负向面取反 u 轴以保持右手性；提供工具在面之间一致地过渡，使标准网格模拟代码可移植到球面；研究代码包含 Jacobian、`UpdateFaceNormalMap`（处理局部更新与面接缝）与通用立方体贴图导航（`external/_extracted/46.md:22-28`）。
3. **关键投影性质**：“the projection employed ensures straight lines in cube map space are great circles on the sphere, so much gameplay manipulation reduces to the standard case for handling a 2 1/2 D play space, plus some additional logic for handling wrapping between faces.”（`external/_extracted/46.md:26`）——这解释了为什么 cube 方案适合作为玩法空间。
4. **距离场与体积 AO（SimCity）**：比较 Chamfer、Danielsson、“Fast Sweeping”（Zhao）三类距离场算法，后两者关系密切；体积 AO 生成把方向性扫掠与距离场算法结合，并“分离原始遮挡与生成遮挡”以解决自遮挡（`external/_extracted/46.md:32-36`）。
5. **高度图阴影（SC4/TS2 时代）**：GPU 无深度阴影时，用 CPU 逐行扫描（row scan）预计算“每格从阳到阴的过渡高度”；阴影图与高度图对齐，查表即可算地形/物体阴影，且可用 smoothstep 做软过渡（`external/_extracted/46.md:40-50`）。
6. **算法**：从最靠太阳的一侧开始，初始化“shadow crest”为对应高度图行；向远离太阳方向逐行推进时，按太阳方向对 crest 做 lerp+add 平移并与当前高度行取 max——本质上是**单次线性遍历**（`external/_extracted/46.md:50`）。
7. **并行化思路**：作者提过 CUDA 按行条带并行；也提到 Timonen 的“Scalable Height Field Self-Shadowing”每样本一线程（用有界栈跟踪最大张角），可再跑四遍扫描得到带方向的 AO（`external/_extracted/46.md:56`）。
8. **Spherical Harmonics**：1–5 带 SH / 1–7 带 ZH 的代码生成优化例程，用于 GPU 光照（`external/_extracted/46.md:10-16`），与世界生成关系较弱但同属“球面函数”。

## 关键公式 / 算法 / 参数
- cube map 参数化：局部 uv 为 XYZ 的排列；负向面 u 取反保持右手系；具体图表在原文（文本抽取未含图）。
- 高度图阴影：单遍线性 pass，`crest = max(shifted_crest, height_row)`（原文语义转写）。
- 距离场候选算法：Chamfer、Danielsson、Fast Sweeping（Zhao）。

## 可迁移结论
- “直线在 cube map 空间 = 球面大圆”的性质说明：若在球面上做移动/贸易路线/风带，可用 cube map 平面直线近似大圆，再在跨面处做 wrap 逻辑。
- 对自研 WorldBox-like 这种 2.5D 网格：高度图阴影的单遍算法可用来做低成本的“山体阴影/视野遮挡”预计算，存档里每格多存一个高度即可。
- 跨面参数化与法线贴图生成属于渲染层，不必进核心模拟循环，但可作为“世界数据→表现”的独立模块。

## 原文摘录（关键句）
> “the projection employed ensures straight lines in cube map space are great circles on the sphere, so much gameplay manipulation reduces to the standard case for handling a 2 1/2 D play space, plus some additional logic for handling wrapping between faces.”（`external/_extracted/46.md:26`）
> “It's basically a single linear pass through the height map.”（`external/_extracted/46.md:50`）

## 抓取备注与局限
页面中的代码下载链接、图片与 Spherical Harmonics 库文件未抓取（仅为外部链接与说明文字）；“Spore Planet Data” 为资源包，未下载。
