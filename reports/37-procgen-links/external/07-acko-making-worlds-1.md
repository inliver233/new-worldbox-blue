# 外部资料卡 07：Acko.net《Making Worlds 1 - Of Spheres and Cubes》

- 对应仓库条目：`README.md:44`（World Generation → Square tiled planet 下第 4 条：`https://acko.net/blog/making-worlds-1-of-spheres-and-cubes/`）；同系列入口为 `README.md:30`
- 作者/站点：Steven Wittens（Acko.net）
- 抓取状态：成功。curl HTTP 200，15909 字节；正文抽取 7706 字符，见 `external/_extracted/44.md`，原始 HTML `external/_raw/44.body`
- 原文链接：https://acko.net/blog/making-worlds-1-of-spheres-and-cubes/
- 对应自研支柱：网格/环境物理（球面高度图）、性能与并行（chunked LOD）

## 一句话价值
从“可落地 C++ 渲染”视角解释为什么选 quadcube（立方体球）作为程序化星球的骨架，以及如何把平面地形的 chunked LOD/四叉树直接移植到球面。

## 核心要点（按原文）
1. **项目目标先定清**：能表示从小行星到恒星的球状天体；真实地形；从地表到太空全尺度可看；飞行模拟级 LOD；有可信的大气/水/云/雾（`external/_extracted/44.md:11-17`）。
2. **选型：球形位移高度图**：在光滑球面上沿法线上下移动形成地形；位移远小于半径时像行星，接近半径时可成“土豆形”小行星；缺点是不能表示洞穴/隧道/悬崖（`external/_extracted/44.md:20-24`）。
3. **为什么选 quadcube（立方体球）**：
   - 追求速度与简单；立方体每面分规则网格，再把表面点从中心投影到外接球；
   - 数学简单，几乎不需要复杂三角运算；反向映射（球面点→立方体）甚至由 GPU 纹理功能原生支持；
   - 便于“面 + x/y”索引表面像素（`external/_extracted/44.md:30-40`）。
4. **失真的相对性**：cube map 的点距与面积沿网格变化，但远小于经纬网格（经纬网格在极点格距趋近 0）；且 cube map 的失真方向恰与透视投影相反，便于渲染进 cube map 做纹理生成（`external/_extracted/44.md:40-42`）。
5. **Chunked LOD**：每个立方体面变成一棵四叉树，逐级四分提升细节；所有层级的 chunk 常驻 GPU，渲染时沿四叉树下行决定每块 LOD，输出 chunk 列表交给 GPU（`external/_extracted/44.md:44-56`）。
6. **chunk 之间无数据依赖**：每个 chunk 自带顶点数据，可按需换入换出显存，便于控制内存并扩展到极大世界（`external/_extracted/44.md:58`）。
7. **引用**：Maxis/EA 的“Creating Spherical Worlds”与 Thatcher Ulrich 的“Rendering Massive Terrains using Chunked Level of Detail Control”（`external/_extracted/44.md:72-75`）。

## 关键公式 / 算法 / 参数
- quadcube：6 个相同面；每面 2D 网格点 `(x,y)` 加到面平面坐标后归一化投影到球面（与 Catlike Coding 的简单归一化一致）。
- 四叉树 LOD：每面一棵 quadtree，层级分裂 4 路；性能与渲染 chunk 数成正比。
- 位移高度图限制：只能表达单值高度（无法表达洞穴/悬垂）。

## 可迁移结论
- 自研 WorldBox-like 若未来做球面/行星世界，cube-sphere + 分块四叉树是“平面瓦片系统平滑升级到球面”的最低摩擦路径。
- “每个 chunk 自带数据、互不依赖”的设计对存档/流式加载同样适用：可按块序列化、增量更新。
- 高度图高度场的局限（不能洞穴）对 WorldBox 式网格世界不构成问题，但要提前决定地下层是否另建体素结构。

## 原文摘录（关键句）
> “Cube maps are great, because they are very easy to calculate and do not require complicated trigonometry.”（`external/_extracted/44.md:38`）
> “The chunked approach is also very easy to work with, because there is no data dependency between the different chunks.”（`external/_extracted/44.md:58`）

## 抓取备注与局限
原文含多张对比图与演示视频，文本抽取仅保留文字；未抓取同系列后续章节。
