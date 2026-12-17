# 28-cultivation-world-sim 额外文档索引（EXTRA_INDEX）

> 说明：本文件登记 `reports/28-cultivation-world-sim/` 下除主报告外的全部产出物，便于主进程、专题与分册发现与复用。
> 统计口径：`中文字符` = 正则 `[\u4e00-\u9fff]` 计数；`总字符` = 文件全部字符数（含英文、标点、代码）；行数为 `wc -l` 等价值。均为 2026-12-17 实测。

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `REPORT.md` | 主调研报告：0–15 章，覆盖架构、主循环、AI/调度、宏观系统、数据模型、存档、前后端、迁移清单、避坑、导读、局限与十问自测 | 中文字符 14,756 / 总字符 72,557 / 721 行 |
| `SUMMARY.md` | 精炼导航摘要（固定小节）：五大精华、可复用 Top5、避坑 Top3、独特亮点、启示、局限、关键路径、置信度 | 中文字符 1,684 / 总字符 6,471 / 63 行 |
| `APPENDIX.md` | 附录 A–G：核心数据结构字段表、关键常量参数表、5 段算法/工作流伪代码（含全量 prompt 模板摘要）、端到端调用链、112 条证据锚点索引、术语速查、未验证项 | 中文字符 4,274 / 总字符 37,793 / 501 行 |
| `ESSENCE.md` | 12 条精华提炼卡（机制+锚点+设计洞察+可迁移模式/伪代码+边界代价+自研落点），含“反精华”清单 | 中文字符 4,191 / 总字符 19,480 / 291 行 |
| `READING_LOG.md` | 逐文件精读台账：99 个具体文件的路径/行数/阅读方式/覆盖子系统/精华要点/锚点，附未读文件与原因 | 中文字符 2,508 / 总字符 17,698 / 124 行 |
| `notes/implemented/architecture/2026-12-17-llm-proposal-rule-adjudication.md` | Agent Note（architecture）：LLM 只提案、规则做裁决的 AI 决策边界（动作清单/动态参数/二次校验/有限选择/白名单） | 中文字符 1,539 / 总字符 4,157 / 36 行 |
| `notes/implemented/architecture/2026-12-17-monthly-phase-pipeline-and-event-memory.md` | Agent Note（architecture）：月度 29 相位管线、单步快照上下文与 SQLite 双层事件记忆/观察者传播 | 中文字符 1,499 / 总字符 4,763 / 37 行 |
| `notes/implemented/testing/2026-12-17-rule-based-test-mode-fallbacks.md` | Agent Note（testing）：规则模拟测试模式（`RunConfig.test_mode` + 统一网关每任务确定性 fallback + 失败封闭） | 中文字符 1,378 / 总字符 4,395 / 36 行 |
| `notes/implemented/feature/2026-12-17-roleplay-decision-boundary-pause.md` | Agent Note（feature）：角色扮演的单角色接管、决策边界暂停、prepare/commit 不持锁 IO 与 runtime 状态不入存档 | 中文字符 1,602 / 总字符 5,465 / 38 行 |
| `notes/rejected/architecture/2026-12-17-llm-auto-identity-relation-rewrite.md` | Agent Note（rejected）：被否路线“由 LLM 自动判定并改写角色身份关系（RelationResolver）”——含死代码残留风险与重提前提 | 中文字符 1,126 / 总字符 2,834 / 22 行 |
| `EXTRA_INDEX.md` | 本索引文件 | 中文字符 652 / 总字符 2,693 / 32 行 |

## 校验结果

- `AGENT_NOTE_ROOT=reports/28-cultivation-world-sim/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/28-cultivation-world-sim/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 5 note(s) verified`
- 备注：本机默认 npm 缓存被 offload 且 esbuild 缺失，校验时改用 `npm_config_cache=reports/28-cultivation-world-sim/.npm-cache`；该缓存目录为工具临时产物（约 24MB），不属于调研文档，交付前已清理。

## 阅读顺序建议

1. 先读 `SUMMARY.md`（3 分钟掌握全貌）。
2. 需要设计模式/迁移清单 → `ESSENCE.md` 与 `REPORT.md §11`。
3. 需要字段/常量/公式/调用链/锚点 → `APPENDIX.md`。
4. 需要代码级证据与“为什么这么取舍” → `REPORT.md §12` 与 `notes/` 下 5 篇 Agent Note（尤其 `rejected/` 的 RelationResolver 踩坑路线）。
5. 需要核对精读范围与未读边界 → `READING_LOG.md` 与 `REPORT.md §14`、`APPENDIX.md §G`。
