# 外部资料卡 14：Here Dragons Abound（博主关于“保守式 vs 创造式生成器”的反思）

- 对应仓库条目：`README.md:15`（ProcGen Practitioner Blogs 下 `https://heredragonsabound.blogspot.com/`）
- 作者/站点：Here Dragons Abound（程序化奇幻地图博客）
- 抓取状态：成功。curl HTTP 200，190352 字节；正文抽取 3825 字符，见 `external/_extracted/15.md`，原始 HTML `external/_raw/15.body`
- 原文链接：https://heredragonsabound.blogspot.com/（首页首篇：《Map Compasses Part 1》）
- 对应自研支柱：表现层/内容生成流程（生成器质量与可接受率）、架构范式（规则系统）

## 一句话价值
一篇少见的“元设计”反思：当生成器是多系统串联时，单个系统“偶尔失败”会被组合放大；作者因此从“创造式生成器”转向“保守式（几乎总可接受）”规则设计，并提出可调的“temperature”规则权重。

## 核心要点（按原文）
1. **创作性与可接受性的权衡**：创意型生成器只受轻约束、偶尔产出惊人结果，但常产出不可接受结果；作者过去偏向创意侧（例如城市图标生成器能造很多变体，但某一个常常不可接受）（`external/_extracted/15.md:7`）。
2. **组合放大问题**：Dragons Abound 这类程序把多个独立生成系统串在一起；每个系统即使只偶尔出坏结果，并行运行后“至少一个出坏结果”的概率上升；而程序运行要几分钟，“重跑直到满意”非常恼人（`external/_extracted/15.md:9`）。
3. **反馈闭环的幻觉**：作者原以为会“看结果→把好坏反馈进生成器”，实际“看到坏结果时早已去做别的问题”，最后只是把某条规则整个关掉（“No more city walls, that fixed the problem!”）（`external/_extracted/15.md:11`）。
4. **转向保守式规则**：作者为罗盘生成器设计“几乎总能产出可接受结果”的规则；结果“vanilla”但很少需要重跑，且更可能看到喜欢的样例后回头补规则（`external/_extracted/15.md:13`）。
5. **“温度”旋钮**：作者设想在规则系统里给每个选项标温度权重，生成时调“冷（保守）↔热（创造）”，例如：
   `<radialElement> => {0} <thinCircle> | {10} <thickCircle> | {50} <weirdCircle>`（`external/_extracted/15.md:15-28`）。
6. **这一篇的上下文**：属于 `map compasses` 项目；作者同时用“分享代码”作为实验目标（`external/_extracted/15.md:3`）。

## 关键公式 / 算法 / 参数
无公式；核心是规则权重设计：`{0}/{10}/{50}` 作为各选项的“温度/频率”。

## 可迁移结论
- 对自研 WorldBox-like：世界生成/内容生成（建筑、地名、旗帜、事件）应记录“可接受率”；对串联管线，宁可用“保守规则 + 少量高权重创意选项”，否则玩家/开发者的重掷成本高。
- “单系统失败率 × 系统数”是隐性质量成本；自研应把每个生成子系统的置信度/失败回退策略显式化，并提供“temperature”全局参数。
- 该博文其余示例图示未抓取；但首页的大量历史文章（从 2017 年至今）是地图生成细节的宝库，建议按需继续抓取单个 post。

## 原文摘录（关键句）
> “Even though each PG system may only occasionally throw up a bad design, when you have several running in parallel, the chances of at least one of them providing a poor result goes up.”（`external/_extracted/15.md:9`）
> “when I started the map compass generator I leaned in the other direction and tried to create rules that would almost always produce an acceptable result.”（`external/_extracted/15.md:13`）

## 抓取备注与局限
Blogspot 首页只展示最新一篇全文；更早文章需翻页/归档。首页 HTML 中可见 2017–2021 年多篇文章链接（如 `2017/03/one-of-forest-masses`、`2018/10/lord-of-rings-map-style`、`2020/02/map-compasses-part-1` 等），本次未逐篇抓取。
