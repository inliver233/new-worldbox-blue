# 外部资料卡 13：for h in hexes《Tectonics: a Primer》与《Rain, Rain, Go Away》

- 对应仓库条目：`README.md:16`（ProcGen Practitioner Blogs 下 `https://forhinhexes.blogspot.com/`）
- 作者/站点：for h in hexes（Blogger）
- 抓取状态：成功。首页 HTTP 200（137052 字节，抽取 6392 字符，见 `external/_extracted/16.md`）；二级文章《Tectonics: a Primer》HTTP 200（65339 字节，抽取 1242 字符，`external/_extracted/92.md`，原始 `external/_raw/92.body`）；《Rain, Rain, Go Away》HTTP 200（75164 字节，抽取 1513 字符，`external/_extracted/93.md`，原始 `external/_raw/93.body`）；两篇二级链接由 Red Blob 星球生成文的“More reading”给出（`external/_extracted/39.md:252,267-269`）
- 原文链接：https://forhinhexes.blogspot.com/2018/04/tectonics-primer.html ；https://forhinhexes.blogspot.com/2018/06/rain-rain-go-away.html
- 对应自研支柱：网格/环境物理（板块边界类型、地形降水）

## 一句话价值
两篇短笔记，一篇给出板块边界类型及其应形成地貌的类型学清单，另一篇给出“地形抬升带来的降水增加”最小公式与按月气候模拟的做法，适合直接转成规则表。

## 核心要点（按原文）
1. **板块边界类型学**（`external/_extracted/92.md:3-11`）：
   - 基本类型：Convergent（c）、Divergent（d）、Subduction、Transform；
   - convergent oceanic/oceanic（cOO）：俯冲壳撞上地幔柱形成火山岛链；
   - convergent oceanic/continental（cOC）：大陆边缘火山链 + 弧后盆地；
   - convergent continental/continental（cCC）：最大山脉形成处；
   - divergent oceanic/oceanic（dOO）：新洋壳源、洋中脊（通常不可见）；
   - divergent continental/continental（dCC）：地堑/地垒 + 有时火山活动（作者调侃“别在这里建想活过几百万年的港口城市”）；
   - dOC 因物理基本不发生。
2. **降水重构**：作者重做气压图并找到更高效的离散化方法（GIMP 里用 Pixelize 代替 Hexify，丢弃包围盒不重叠的点对）；随后重做风图，开始做降水（`external/_extracted/93.md:3`）。
3. **地形抬升降水（orographic precipitation）公式**：山脉迫使含水气流上升并冷却，水汽析出；作者按海拔增量加到月降水：
   `ΔP = max(0, 0.005 · z - 7.6)`（`external/_extracted/93.md:8-10`）。作者自注：记不清这组数来自哪里，会继续调参。
4. **雪/雨判定**：月均温低于冰点的月份不考虑液态降雨（虽可下雪，但用于气候判定时只看液态水）（`external/_extracted/93.md:13`）。

## 关键公式 / 算法 / 参数
- 地形抬升降水：`ΔP = max(0, 0.005⋅z − 7.6)`（z 为海拔，原文单位未在抽取文本中明说）。
- 板块边界规则表（见上，可直接作字典表：boundary ∈ {cOO,cOC,cCC,dOO,dOC,dCC} → 地貌效果）。

## 可迁移结论
- 对自研世界模拟：板块类型→地貌的映射可以做成数据表（类似 Mod 的 ruleset），比硬编码过程式规则更易扩展与调试。
- 地形降水公式和“按月模拟”提醒：如果世界模拟有时间系统（季节/月份），气候与河流至少要以月为粒度，否则会出现“沙漠中的大河恒定流量”之类的不真实（与 Undiscovered Worlds 一文呼应，`external/16-undiscoveredworlds-river-flow.md`）。
- 作者坦承常量“记不清来源、要调参”——说明世界生成参数应集中配置、有默认预设。

## 原文摘录（关键句）
> “\[\Delta P = \textrm{max}\left(0, 0.005 \cdot z - 7.6\right)\]”（`external/_extracted/93.md:9`）
> “I can't remember where I got these numbers so I may just play around with them until I get something I like.”（`external/_extracted/93.md:10`）

## 抓取备注与局限
两篇抽取字符数偏少（1.2k/1.5k），可能是 Blogger 页面正文结构被 `.entry-content` 截断或文章本身短；未检查页面中图片/公式渲染的完整性。首页首篇抽取为另一篇 ChatGPT 相关文章（`external/_extracted/16.md`），与本主题无关。
