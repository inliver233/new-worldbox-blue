# w03-keeperrl-wiki EXTRA_INDEX（reports 目录产物登记）

| 相对路径 | 一句话内容 | 字符数 | 中文字数 |
|---|---|---|---|
| `REPORT.md` | 主报告 0–14 章：Wiki 概览、双时间轴、世界生成、实体与 AI、宏观系统、数据模型、数据驱动范式、性能、存档与 Mod、表现层、Must/Should/Nice 清单、避坑、导读路径、局限 | 33297 | 7637 |
| `SUMMARY.md` | 精炼摘要（固定小节：五大精华 / Top5 / 避坑 Top3 / 独特亮点 / 启示 / 局限 / 路径 / 置信度） | 2985 | 757 |
| `READING_LOG.md` | 逐页阅读登记：636 个内容页 + 非页面产物，含阅读级别（精读/抽读/结构化抽取/存根未读）与统计 | 97105 | 3966 |
| `ESSENCE.md` | 20 条精华 E01–E20（玩法机制、战斗数值、经济科技、世界部落、数据驱动），每条带锚点与 WorldBox-like 启示 | 9863 | 2766 |
| `APPENDIX.md` | 附录 A–M：资源常量、DSL 对象模型、Bestiary 数值表、法术学校、科技树、建筑价格、陷阱/状态公式、54 条证据锚点索引、未验证项、版本时间线、部落触发、Endless 波次、最小可行规则集 12 条 | 30663 | 4329 |
| `EXTRA_INDEX.md` | 本文件：reports 目录全部产物登记（路径 — 一句话内容 — 字数） | — | — |
| `data/inventory.tsv` | 636 页结构化清单（relpath/类型/标题/正文字数/状态/摘要） | 110007 | 0 |
| `data/bestiary_stats.md` | 由 144 篇 Bestiary 抽取的生物 Base Stats 表（98 行含防御/伤害） | 9942 | 47 |
| `notes/implemented/architecture/2026-12-17-keeperrl-data-driven-dsl-adoption.md` | Agent Note：移植 KeeperRL 数据驱动+Effect 链 DSL 到自研引擎的四件套决策 | 4688 | 1126 |
| `notes/implemented/feature/2026-12-17-prisoner-conversion-loop.md` | Agent Note：借鉴俘虏—转化—逃逸闭环设计非致命收服系统 | 4473 | 1130 |
| `notes/implemented/process/2026-12-17-wiki-evidence-audit-pipeline.md` | Agent Note：以 Wiki 为语料的四步证据审计流水线 | 2916 | 950 |

## 关联的外部（web_refs）产物

| 相对路径（相对 参考项目 根） | 内容 |
|---|---|
| `web_refs/w03-keeperrl-wiki/INDEX.md` | 抓取索引：clone 命令/HEAD/线上抽样 6 页 URL 与 HTTP 状态/仓库规模/页面分布/工具说明/已知问题 |
| `web_refs/w03-keeperrl-wiki/repo/` | keeperrl_wiki 仓库浅克隆（620 md + 18 html + 138 图 + 2 模板） |
| `web_refs/w03-keeperrl-wiki/text/` | 636 个纯文本副本（865,646 字符，由 tools/condense.py 生成） |
| `web_refs/w03-keeperrl-wiki/site/` | 线上站点抽样 HTML 6 个（page-001-home … page-006-modding-modtutorialchapter1） |
| `web_refs/w03-keeperrl-wiki/tools/condense.py` | md/html → 纯文本转换脚本 |
| `web_refs/w03-keeperrl-wiki/tools/inventory.py` | 636 页清单生成脚本（输出 data/inventory.tsv） |
| `web_refs/w03-keeperrl-wiki/tools/parse_bestiary.py` | Bestiary Base Stats 抽取脚本（输出 data/bestiary_stats.md） |
| `web_refs/w03-keeperrl-wiki/tools/build_reading_log.py` | READING_LOG.md 生成脚本 |
