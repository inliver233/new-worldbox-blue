# 外部资料卡 24：Red Blob Games 首页与 Amit Patel（`README.md:19`，关联 `README.md:9`）

- 对应仓库条目：`README.md:19`（ProcGen Practitioner Blogs 下 `https://www.redblobgames.com/`）；`README.md:9` 是 Amit Patel 的 Pinboard（`https://pinboard.in/u:amitp/t:gamedev/`）
- 抓取状态：Red Blob 首页成功（curl HTTP 200，45337 字节，正文抽取 5695 字符，`external/_extracted/19.md`，原始 `external/_raw/19.body`）；Pinboard 返回 HTTP 200 但页面为验证码（4113 字节，正文 `external/_extracted/9.md:1-5`：“Access to this page requires this annoying captcha because of heavy bot traffic”），无法读取内容
- 原文链接：https://www.redblobgames.com/ ；https://pinboard.in/u:amitp/t:gamedev/
- 对应自研支柱：全部（检索入口与教学资源）

## 要点（按原文）
1. **自我定位**：Amit Patel 做“交互式可视化解释（interactive visual explanations）”，用游戏与项目中的例子讲数学与算法；网站 1995 年上线、1990 年起整理游戏开发文章；所有文章免费、无注册、无广告；主要面向独立/学生/爱好者开发者（`external/_extracted/19.md:4-12`）。
2. **学习方法论**：2004 年开始实验交互式讲解，2007 年确定现在这种“可交互解释”的风格（`external/_extracted/19.md:12`）。
3. **站内与世界生成相关的待读条目**：Alternative to Voronoi with rounder cells；Procedurally generating names using pronunciations and neural networks；Distance to seed points using Breadth First Search；Map generation with no code, only image filters；Terrain shader experiments；Placing natural resources on a map；Procedural planet generation on a sphere using Voronoi+Delaunay；Signed distance fields；Railroads on a hex grid；Game map design（`external/_extracted/19.md:22-41`）。
4. **教学法**：作者有一系列“如何做交互式教程”的元文章（Vue、React、d3.js、canvas/svg/WebGL），并开源代码（MIT/Apache v2）（`external/_extracted/19.md:45-66`）。
5. **经历**：Solar Realms Elite、环境模拟游戏 BlobCity、Realm of the Mad God、与 Peter Norvig 合作 AI 教材交互图表等；当前关注地图、程序化生成、寻路算法（`external/_extracted/19.md:68-88`）。
6. **对“Amit Patel 条目”的语义**：README 的 `ProcGen Practitioner Blogs` 第 6 条即 Red Blob Games；其下 `Fibonacci Sphere` 与 `Square tiled planet` 两组共 5 篇文章全部出自该站（`README.md:19,38,39,41,42`）——它是这份清单中权重最高的单一来源。

## 可迁移结论
- 自研团队的学习/检索地图应以 Red Blob 为“主干教科书”：先读 mapgen 系列（本仓库未直接列出 mapgen2/mapgen4 主页链接，但 README 的 4 篇 /x/ 文章是其直接延伸），再按主题跳到站内其他文章。
- “交互式可视化”值得作为内部工具方向：每个生成算法配可调参数 demo，比静态文档更有用。
- Pinboard 链接已被人机验证阻挡，不能作为稳定资源；建议在内部知识库中直接记录具体文章 URL。

## 原文摘录
> “Hi! I make interactive visual explanations of math and algorithms, using motivating examples from computer games and other projects I've worked on.”（`external/_extracted/19.md:4`）
> “Access to this page requires this annoying captcha because of heavy bot traffic.”（`external/_extracted/9.md:3`）

## 局限
Pinboard 内容不可读（验证码）；Red Blob 首页的“Ponder/Learn/Play”链接列表文本抽取不完整（未含每个链接 URL），只保留标题；未逐一抓取站内其他文章。
