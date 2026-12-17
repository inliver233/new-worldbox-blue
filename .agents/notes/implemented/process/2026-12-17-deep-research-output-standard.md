# Agent Note: 深度研究产物标准升级：取消上限、精读台账、精华卡与 Skill 笔记

Status: implemented

## Problem

初版双产物标准（`REPORT.md` + `SUMMARY.md`，见 [报告与摘要双产物标准](2026-12-17-report-and-summary-standard.md)）只设 tier-1 ≥9000 字的较低下限，且以“建议区间”组织产出。实际运行中用户反馈部分子报告偏浅：只读少量文件、停留在目录与 README 概览，未真正吃透项目；同时用户明确要求：① 精读 8–12 个文件还不够，要更深入消化吸收、提取全部精华；② 子进程要用权限内的 `write-notes-like-deepseek` Skill 做更详实记录；③ 不要给子进程输出内容设置过多上限——可能是很多文档、很多经验。

## Decision

所有项目子智能体（含网页/Wiki 类）执行升级后的“深读产物标准”，模板固化在 `workspace/templates/AGENT_BRIEF_PROJECT.md` §5–§8（`AGENT_BRIEF_WEB.md`、`AGENT_BRIEF_THEME.md`、`AGENT_BRIEF_VOLUME.md` 同步升级）：

1. **产物集合（均写入 `reports/<id>/`，上不封顶、可拆分多份）**：
   - `REPORT.md`：0–14 章 + 新增 `## 15. 架构自测：十个必须能回答的问题`（入口到首帧调用链、tick 顺序、扩展新内容改哪些文件、智能体决策链、实体存储/销毁、寻路、世界生成与种子、存档迁移、性能瓶颈、最小侵入扩展点）；下限 tier-1 ≥13000、tier-2 ≥7000、tier-3 ≥4000、web ≥3000 中文字，可用 `PART_*.md` 扩展。
   - `SUMMARY.md`：导航摘要 1200–3000 字（唯一保持简短的项目级产物，供主进程与专题阶段快速扫描）。
   - `READING_LOG.md`：逐文件精读台账（文件/行数/阅读方式/覆盖子系统/精华要点/锚点），tier-1 ≥25 行、tier-2 ≥15、tier-3 ≥8；核心文件须用 Read 读全文，精读文件数 tier-1 ≥20、tier-2 ≥12、tier-3 ≥6。
   - `ESSENCE.md`：精华提炼卡（机制 + 锚点 + 设计洞察 + 可迁移模式/伪代码 + 边界代价 + 对自研 WorldBox-like 落点），tier-1 10–25 条起、tier-2 ≥8、tier-3 ≥5，上不封顶。
   - `APPENDIX.md`（可拆 `APPENDIX_*.md`）：数据结构字段表、常量参数表、伪代码/公式、端到端调用链、≥30 条证据锚点索引、术语速查、未验证项；≥4000 字（tier-3 ≥3000）。
   - `notes/`：用 `write-notes-like-deepseek` Skill 写 Agent Note（`implemented/<class>/2026-12-17-*.md` 2–6 篇起，含 1 篇“最值得抄的架构决策”；`rejected/<class>/` 写 1 篇被否/踩坑路线），需以 `AGENT_NOTE_ROOT=reports/<id>/notes` 运行 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 通过。
   - `EXTRA_INDEX.md`：登记全部额外文档（相对路径—一句话内容—字数），供专题/分册发现。
2. **无上限原则**：以上所有字数与篇数均为最低要求而非上限；文件数、笔记篇数、精华条数不设上限；唯一保持简短的是 `SUMMARY.md` 与最终回执（≤400 字）。
3. **专题与分册阶段同步升级**：专题 ≥8000 字、回查 ≥20 份 REPORT、锚点 ≥40 条、伪代码 ≥5 段、来源核实 ≥15 条，并写 1 篇 `synthesis/themes/notes/` 决策 Note；分册 ≥10000 字并写 1–2 篇 `synthesis/volumes/notes/` 草稿 Note。
4. **机械审查**：`workspace/scripts/audit_deep.mjs` 统计每个项目的 REPORT/SUMMARY/额外文件/APPENDIX/READING_LOG 行数/ESSENCE 条数/notes 篇数/架构自测标记；`audit_reports.mjs` 保留基础检查。
5. **推送机制**：主进程通过 `SendMessage` 将 §5–§8 要求逐批下发到所有在飞与复跑的子智能体（消息在其下一个工具轮生效，若已结束则自动恢复执行）。

## Alternatives considered

- **只提高字数下限（例如 tier-1 从 9000 提到 13000）** — 最强论据是改动最小、可机械检查、成本可控。但字数不等于深度，子智能体可能以重复内容凑字；因此采用“逐文件台账 + 精华卡 + 十问自测 + Skill 笔记”的组合约束，字数仅作辅助下限。
- **给每份产物设字数/篇数上限以控制成本与一致性** — 最强论据是防止冗长和 token 膨胀。但用户明确不要过多上限，且主进程通过 `SUMMARY.md` 与回执隔离上下文，全文膨胀不直接冲击主进程；改为取消上限并用 `EXTRA_INDEX.md` 让下游按需发现。
- **由主进程在收尾时统一撰写项目 notes** — 最强论据是风格统一。但会丢失子智能体的一手源码上下文、加重主进程负担；改为每个子智能体用 Skill 在各自沙盒写 notes 并自验，主进程只审阅并择优晋升到 `.agents/notes/`。

## Consequences

- **收益**：每个项目至少 7 类结构化产物（REPORT/SUMMARY/READING_LOG/ESSENCE/APPENDIX/notes/EXTRA_INDEX），证据密度与可追溯性提升；专题与分册可直接复用 ESSENCE、APPENDIX 与项目 notes，减少二次检索成本。
- **代价与已知上限**：token 与墙钟成本显著上升（由“无限预算、质量优先”前提承担）；notes 数量增多后主进程无法逐篇审阅，晋升到 `.agents/notes/` 时只抽检；字数下限仍可能诱发堆砌，由 `audit_deep.mjs` 的存在性检查与主进程锚点抽检兜底。
- 触发重访的信号：审计显示大量产物只满足字数而下限之外台账/精华/自测内容空泛；或平台并发/配额限制导致流程时长不可接受。

## Verification

- `node workspace/scripts/audit_deep.mjs` 输出每个项目的 `REPORT/min`、`extra(files/cjk)`、`APPENDIX`、`READLOG`、`ESSENCE`、`notes(i/r)`、`selfTest` 列。
- 项目 notes 通过 `AGENT_NOTE_ROOT=reports/<id>/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`ok:` 输出）。
- `workspace/templates/AGENT_BRIEF_PROJECT.md` 含 §5–§8；`workspace/logs/state_events.jsonl` 与 SendMessage 下发记录可追溯。
