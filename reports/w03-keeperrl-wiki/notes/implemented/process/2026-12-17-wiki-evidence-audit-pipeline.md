# Agent Note: 以 KeeperRL Wiki 为语料建立"页面清单—精华—报告"三层证据审计流水线

Status: implemented

## Problem

本次要深访的目标是一个**由 620 篇 Markdown + 18 个 HTML 组成的社区 Wiki 仓库**（`github.com/miki151/keeperrl_wiki`，HEAD `5babcdc`，2026-10-13），其中约 1/6 页面是"This article has gone missing"存根或 `Missing/` 断链残留（inventory 统计：636 个内容页中 ok 522、missing 94、tiny 12、stub 8），且部分页面混入旧 MediaWiki XML 导出残留。面对这种"体量大、噪声多、单个事实散落在几千字攻略中"的语料，如果只靠通读然后凭记忆写报告，极易出现：(a) 引用锚点错行；(b) 把玩家攻略里的说法当成硬规则；(c) 把存根页当成内容页计入覆盖。需要一套可复核、可复跑的证据审计流水线，而不是一次性手工劳动。

## Decision

为保证"每条事实带 `path:line` 锚点、覆盖全量页面、失败如实记录"，采用如下**四步审计流水线**，全部产物落在 `web_refs/w03-keeperrl-wiki/` 与 `reports/w03-keeperrl-wiki/`：

1. **全量采集**：`git clone --depth 1` 拉取仓库（经本地代理）得到站点源文件；另用 `curl` 抓线上站点 6 个代表页验证"线上站点 = 仓库 Jekyll 重编译"，抓取记录（URL/HTTP/字节/标题/本地文件名）写入 `web_refs/w03-keeperrl-wiki/INDEX.md`。
2. **规范化文本层**：`tools/condense.py` 剥离 YAML frontmatter、`[MainPage]` 导航、尾部 "Other items in this section" 链接列表与 HTML 标签，为每个 md/html 生成纯文本 `.txt`（`web_refs/w03-keeperrl-wiki/text/`，865,646 字符），使逐页通读与 grep 锚点都基于同一份文本。
3. **机械清单层**：`tools/inventory.py` 为 636 页生成 `reports/w03-keeperrl-wiki/data/inventory.tsv`（relpath / md|html / title / 正文字数 / 状态 ok|missing|stub|tiny / 首 110 字摘要），使覆盖率、存根比例可量化而非"凭感觉"；`tools/parse_bestiary.py` 把 144 篇 Bestiary 的 Base Stats 抽成 `data/bestiary_stats.md` 结构化表。
4. **三层写作与交叉校验**：`READING_LOG.md`（逐页一行登记：已精读/抽读/存根未读及原因）→ `ESSENCE.md`（≥5 条可执行精华，每条带锚点）→ `REPORT.md`（0–14 章，每条关键事实必须能在 `repo/` 或 `text/` 中找到对应行）与 `APPENDIX.md`（速查表 + ≥15 条证据锚点索引），最后用 `EXTRA_INDEX.md` 汇总所有产物路径与字数。

**纪律性约定**：页面事实标 `[自述]`（来自作者/玩家攻略的说法）或 `[推断]`（跨页归纳）；不编造页面里没有的 URL/符号；抓取 404 页（如无尾斜杠直链）如实记录；离线 `web_refs` 中只读自己的目录。

## Alternatives considered

- **只抽样读 30 篇重要页面，不做全量清单** — 省时且报告仍可写得好看；但这正是"字数够了但覆盖不可验证"的来源，评审无法判断漏了哪 606 页、漏掉的是存根还是干货。全量清单 + inventory.tsv 让"未覆盖"变成显式一行行记录，否决抽样法。
- **把 636 篇全部逐字塞进 REPORT.md** — 信息无损但失去提炼，报告变成复读机且 3000+ 字下限毫无意义；正确做法是 `READING_LOG` 全量登记、`ESSENCE` 提炼可执行知识、`REPORT` 按机制组织并回链锚点，否决搬运式写法。
- **只抓线上 HTML、不克隆源仓库** — 线上站点能访问，但 HTML 里文本混杂导航模板、无法拿到 md 的稳定行号；克隆源仓库获得与页面一一对应、行号稳定的 `.md`，线上抓取仅作抽样验证，否决纯爬站。

## Consequences

- **收益**：每个结论可回查 `path:line`；覆盖率可计算（636 页 = 522 ok + 94 missing + 20 stub/tiny，READING_LOG 逐行可对账）；存根页面不会混入事实；线上站点一致性有 6 页抽样证据；工具脚本留存，可对仓库新 HEAD 重跑。
- **代价与已知上限**：`text/` 转换器会去掉导航列表，页内"Other items in this section"里的分类信息丢失（分类需回到 `repo/` 目录结构还原）；`inventory.py` 状态判定基于关键词（"has gone missing"/"article not yet written"）存在漏判，人工抽读发现 `Creature/Role/Enemies/Enemies.md` 仅一行 "List of enemies" 被标为 ok；HTML 页面（如 `ModTutorialChapter*`、`Structs.html`）是代码编辑器界面，静态文本无法还原其交互。**重访信号**：若换用 JS 渲染站点或需要抓取 keeprl.fandom.com 等第三方 Wiki，需另行记录来源域名与可信度分级。

## Verification

- 产物存在性：`web_refs/w03-keeperrl-wiki/INDEX.md`、`text/`（636 个 txt）、`site/`（6 个 html）、`reports/w03-keeperrl-wiki/data/inventory.tsv`（636 行）、`data/bestiary_stats.md`（145 行含表头）。
- 状态复核命令：`awk -F'\t' '{print $5}' reports/w03-keeperrl-wiki/data/inventory.tsv | sort | uniq -c`。
- 报告锚点抽检：`REPORT.md` 中任取 5 条 `repo/...#L` 锚点，在本地仓库可按 grep 命中。
