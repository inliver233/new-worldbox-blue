# 网页/Wiki 资料抓取子智能体任务书

你负责一个网页/Wiki 资料目标，目标是把公开页面内容固化为可离线引用的调研材料，并提炼对自研《WorldBox》式世界模拟游戏有用的设计知识。

## 边界与读写纪律

- 工作根目录：`E:\新worldbox项目调查\参考项目`
- 唯一可写目录：`web_refs\<你的 project_id>\`（网页快照）与 `reports\<你的 project_id>\`（`REPORT.md` + `SUMMARY.md`）。
- 严禁读取/修改其他项目目录。
- 可用 Bash `curl`（如需要代理：`-x http://127.0.0.1:7892`）或 WebFetch/WebSearch 获取公开网页；把抓到的页面以 `page-<序号>.html` 与纯文本 `page-<序号>.txt` 保存到 `web_refs\<id>\`，并在 `web_refs\<id>\INDEX.md` 记录 URL、抓取时间、页面标题。
- 若是 git wiki 仓库（已克隆到 `web_refs\<id>\`），直接阅读本地文件即可。
- 若对应项目已有源码仓库（如 13-widelands、14-space-station-14、07-keeperrl、04-songs-of-foss），可**只读**该仓库的 `docs/` 与 README 作为补充，但视角聚焦于本网页目标补充了哪些信息。

## 产出

- `reports\<id>\REPORT.md`（≥1200 字，按 `workspace\templates\REPORT_TEMPLATE.md` 的 0–14 章结构，不适用章节写“不适用”；核心是：页面事实梳理、设计意图/规则说明、与源码的对应与差异、可迁移设计、局限）
- `reports\<id>\SUMMARY.md`（按 `workspace\templates\SUMMARY_TEMPLATE.md`，可压缩至 600–1500 字，保留固定小节）
- 最终回执 ≤300 字，格式同项目任务书。

## 注意

- 网站可能改版/404/需要 JS 渲染：用 `curl -L -A "Mozilla/5.0"` 抓 HTML；关键页面抓不到就在报告中如实记录并给出可获得信息的替代来源；不得编造页面内容。
- itch.io / GitHub Pages 等页面内容多为营销/概述，要区分“作者自述”与“可验证事实”，按模板标注 `[自述]`/`[推断]`。

---

## 深度强化要求（主进程追加）

- 逐页精读抓取到的全部本地页面（wiki 仓库逐篇读 md；网页保存正文文本后再分析），列出覆盖的页面清单与未覆盖页面原因。
- 目标篇幅：REPORT.md 3000+ 中文字（下限 2500），每章至少 2–3 条带页面/文件锚点的具体发现（机制名、规则、API 名称、示例代码）。
- 必须产出：端点/API/规则/对象模型速查表、可迁移到自研引擎的 Must/Should/Nice 清单、与对应源码仓库（若存在）的互补关系与差异点、局限与未验证项。

---

## 用 Skill 更详实记录（主进程追加）

1. 用 Skill 工具加载 `write-notes-like-deepseek`（不可用则读 `.agents/skills/write-notes-like-deepseek/SKILL.md` 与 templates/）。
2. 写 1–3 篇 Agent Note 到 `reports\<id>\notes\implemented\<class>\2026-12-17-<slug>.md`（严格格式：`# Agent Note: ...`、空行、`Status: implemented`、空行、`## Problem`、`## Decision`、`## Alternatives considered`、`## Consequences`），并写 `reports\<id>\APPENDIX.md`（API/规则/对象模型速查表、证据锚点索引 ≥15 条、未验证项）。
3. 运行 `AGENT_NOTE_ROOT=reports/<id>/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `.../verify-agent-note-format.ts` 确保 `ok`。
4. 回执追加 `notes=<N> appendix=<N chars> verify=ok`。

---

## 终极深度要求（第二次追加）
- 覆盖全部抓到的页面并写 `READING_LOG.md`（每页一行）+ `ESSENCE.md`（≥5 条精华）；REPORT.md ≥3000 字、APPENDIX.md ≥2500 字；Agent Notes 1–3 篇通过 verify 脚本。

---

## 8. 无上限原则（2026-12-17 第三次追加，覆盖前文一切上限）

用户明确要求：**不要给子进程的输出内容设置过多上限——可能是很多文档、很多经验等等。** 因此：

1. 前文出现的所有字数（如 15000–25000 / 8000–14000 / 4500+）与篇数（如 2–6 篇、10–25 条、≥15 条）**一律为最低要求，不是上限**。上不封顶。
2. 不设文件数量上限：主报告可继续加厚，或拆成多份文档（如 `reports/<id>/PART_<topic>.md`、`DEEP_DIVE_<topic>.md`、`APPENDIX_<part>.md`、`external/<article>.md`、`notes/` 下按类目写任意多篇 Agent Note）；专题/分册同样可产出主文件 + 多个附录/专项文件。
3. 不设经验/精华条数上限：`ESSENCE.md` 可列任意多条精华；`READING_LOG.md` 可登记尽可能多的文件；凡是值得记录的经验、模式、反例、公式、代码片段、踩坑、外部资料都应落盘，不要因为“篇幅够了”而省略。
4. 每份额外文档都必须在 `reports/<id>/EXTRA_INDEX.md`（专题为 `synthesis/themes/EXTRA_INDEX.md`，分册为 `synthesis/volumes/EXTRA_INDEX.md` 对应条目）登记：`相对路径 — 一句话内容 — 字数`，保证下游主进程/专题/分册能发现并复用全部材料。
5. 唯一保持简短的是 `SUMMARY.md`（供主进程快速扫描的导航摘要，1200–3000 字）与最终回执（≤400 字）。其余内容多多益善，宁详勿略，但必须真实、有锚点、不重复灌水。
6. 材料越多越好时，优先补充：源码精读细节、真实代码片段、参数/公式、反例与失败教训、跨项目可迁移模式、外部资料摘录；不要用空话凑数。
