# 03-worlds 文档与额外材料索引（EXTRA_INDEX）

> 工作根 `E:\新worldbox项目调查\参考项目\reports\03-worlds\`。字数两列：中文字符数 / 总字符数（含代码、英文、符号）。主报告与摘要列于前，其余为额外材料，按主进程任务书 §8 无上限原则全部登记。

| 相对路径 | 一句话内容 | 中文字符 | 总字符 |
|---|---|---|---|
| REPORT.md | 主报告（0–15 章：元信息、架构与全模块覆盖表、主循环、生成、实体/AI、宏观系统、数据模型、范式、性能、存读档/Mod、表现层、迁移清单、避坑、导读、局限、架构自测 10 题） | 18261 | 123045 |
| SUMMARY.md | 导航摘要（模板固定小节：五大精华、可复用 Top 5、避坑 Top 3、独特亮点、启示、局限、路径、置信度） | 1398 | 6434 |
| EXTRA_INDEX.md | 本索引（额外文档登记） | — | — |
| parts/part1.md | REPORT 分稿一：第 0–6 章（元信息、§1 含全模块覆盖表、主循环、世界生成、实体/AI、宏观系统、数据模型） | 8278 | 63412 |
| parts/part2.md | REPORT 分稿二：第 7–15 章（范式、性能、存读档/Mod、表现层、迁移清单、避坑、导读、局限、架构自测 10 题） | 9983 | 59633 |
| READING_LOG.md | 逐文件精读台账（73 行：文件/行数/阅读方式/子系统/精华要点/锚点；含全文读清单与未读清单） | 1990 | 19383 |
| ESSENCE.md | 精华提炼卡 18 条（机制+洞察+可迁移模式+适用边界代价+对自研落点） | 5979 | 29672 |
| APPENDIX.md | 施工附录 A–H（字段表、常量表、7 段伪代码/公式、端到端调用链、78 条锚点索引、术语速查、未验证项、中文详解） | 4391 | 42001 |
| notes/implemented/architecture/2026-12-17-event-driven-lazy-scheduling.md | Agent Note（最值得抄的架构决策）：事件驱动离散时间 + 局部确定性 RNG 的惰性调度 | 964 | 3925 |
| notes/implemented/architecture/2026-12-17-prominence-and-culture-double-buffer.md | Agent Note：以 PolityProminence 向量统一人口份额/政体影响/领土/文化语言 | 933 | 4478 |
| notes/implemented/architecture/2026-12-17-incremental-dirty-cell-rendering.md | Agent Note：增量脏格渲染 + 可观察更新类型过滤 | 955 | 3712 |
| notes/implemented/feature/2026-12-17-expression-mod-decision-engine.md | Agent Note：JSON + 表达式 DSL 的决策/事件引擎（AI 与玩家共用同一份内容） | 1093 | 5385 |
| notes/implemented/testing/2026-12-17-deterministic-save-load-regression.md | Agent Note：SaveLoad 确定性回归与瞬态事件重建 | 878 | 3668 |
| notes/rejected/feature/2026-12-17-influence-driven-polity-expansion.md | Agent Note（被否）：用影响力自然溢出驱动政体扩张（0.3.4 alpha 2 改为核心区域 + 迁徙） | 788 | 2264 |
| notes/rejected/architecture/2026-12-17-opensimplex-noise-replacement.md | Agent Note（被否）：以 OpenSimplex 3D 噪声替代 Perlin（原型留存但未启用） | 643 | 2258 |

## Agent Notes 校验

在项目根目录 `E:\新worldbox项目调查\参考项目` 执行（均通过）：

- `AGENT_NOTE_ROOT=reports/03-worlds/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → 输出 `ok: 7 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/03-worlds/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → 输出 `ok: 7 note(s) verified`

## 材料使用建议

- 先读 `SUMMARY.md`；需要施工细节看 `REPORT.md` 第 11、15 章与 `APPENDIX.md` 的 A–D；需要团队讲解答疑看 `APPENDIX.md` §H。
- 要“抄什么/怎么抄”，读 `ESSENCE.md`（18 条）与 `notes/implemented/` 的 5 篇；要“别踩什么”，读 `REPORT.md` §12、`notes/rejected/` 的 2 篇与 `ESSENCE.md` 精华 18。
- 想复核任何结论，查 `APPENDIX.md` §E 的 78 条锚点与 `READING_LOG.md` 的阅读方式/未读清单。
- 本目录全部为只读分析产物，未修改 `repos/03-worlds` 任何文件，也未读取其他 `repos/<id>`。
