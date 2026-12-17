# 外部资料卡 08：Acko.net《Making Worlds: Introduction》

- 对应仓库条目：`README.md:30`（World Generation → Procedural History 下第 2 条：`https://acko.net/blog/making-worlds-introduction/`）
- 抓取状态：成功。curl HTTP 200，8106 字节；正文抽取 1622 字符（短文），见 `external/_extracted/30.md`，原始 HTML `external/_raw/30.body`
- 原文链接：https://acko.net/blog/making-worlds-introduction/
- 对应自研支柱：表现层（星球实时渲染）、世界生成

## 一句话价值
系列开篇：作者说明为什么用 Ogre + 现代 GPU 做“可实时渲染、可从太空看到地面”的程序化星球，并给出“程序化生成是数学/工程/物理/艺术混在一起”的定位。

## 核心要点（按原文）
1. 作者回归 C++ 与图形编程，试过 Irrlicht 觉得承诺不足，最终选 Ogre 引擎，评价其架构“初看吓人但更扎实”、开源社区较健康（`external/_extracted/30.md:7-9`）。
2. 项目目标：程序化生成 3D 星球，可从外太空和地面观看，飞行模拟级 LOD，在现代 GPU 上实时渲染（`external/_extracted/30.md:11`）。
3. 对程序化生成的看法：一门“anything goes”的学科，数学/工程/物理 + 创意与艺术感 + 现实数据混在一起直到“看起来对”；并认为程序化内容在游戏业越来越流行（`external/_extracted/30.md:13-15`）。
4. 明确以 Shamus Young 的《Procedural city》系列为写作榜样，但不设固定更新节奏（`external/_extracted/30.md:15`）。

## 关键公式 / 算法 / 参数
无公式；仅目标与工具选型（Ogre、C++、GPU）。

## 可迁移结论
- 对自研项目：把“世界/星球生成”拆成视觉目标、尺度目标、实时性目标再选型；但此篇本身信息密度低，应直接读系列第 1 篇（`external/07-acko-making-worlds-1.md`）。
- 若自研采用 Unity/自研 C++ 引擎，Ogre 的教训（开箱即用生态 vs 可控性）可作选型对照，但本项目不提供代码。

## 原文摘录（关键句）
> “It's an odd discipline where anything goes, and techniques from across mathematics, engineering and physics are applied. Then, you add a good dose of creativity and artistic sense, and perhaps mix in some real-world data too, until you find something that looks right.”（`external/_extracted/30.md:13`）

## 抓取备注与局限
文章很短，几乎所有实质内容都在第 1 篇；本卡保留用于说明 README 中 `Procedural History` 分类下的文章与该系列其他条目的归属关系。
