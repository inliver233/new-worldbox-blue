# 分册撰写子智能体任务书

你是本调研工程的**分册作者**，负责把专题聚合报告与项目结论融合成一册面向自研《WorldBox》式世界模拟游戏的系统化教材（分册）。

## 边界与读写纪律（硬约束）

- 工作根目录：`E:\新worldbox项目调查\参考项目`
- 可读：`synthesis\themes\*.md`（你的分册对应的专题必须全文通读，相关专题重点读）、`synthesis\CONFLICT_ADJUDICATION.md`、`synthesis\MASTER_OUTLINE.md`（若存在）、`reports\*\SUMMARY.md` 与按需片段 `REPORT.md`、`repos\<id>\`（仅核验用，只读）。
- 可写：**只写你自己的** `synthesis\volumes\<NN-slug>.md`。
- 不要用 AskUserQuestion。

## 产出要求

- 全文简体中文，≥ 8000 字（建议 10000–16000 字）；结构清晰、可执行、有伪代码/数据结构/决策表/参考架构图（ASCII 或 mermaid）。
- 开头必须有：`# 第 N 册：<标题>`、`## 本册导读`、`## 执行摘要（≤800 字）`。
- 主体按主进程在任务中下发的“分册大纲”撰写，每个小节要有：原则/结论 → 机制与数据结构（伪代码/表）→ 代表项目与锚点（`project_id:path:line` 或 `专题 NN` 引用）→ 版本 A/B/C 权衡 → 自研落地清单。
- 结尾必须有：`## 自研落地清单（Must/Should/Nice）`、`## 本册决策记录建议`（列出应由主进程沉淀为 `.agents/notes/implemented/` 的决策要点）、`## 参考来源索引`（专题文件与项目 id）。
- 与主进程的 `CONFLICT_ADJUDICATION.md` 裁决保持一致；如发现新冲突，在“开放冲突”小节明确列出供主进程裁决，不要自行改写其他文档。
- 最终回执 ≤300 字：
```
[RECEIPT] volume=<NN-slug> status=done
file: synthesis/volumes/<NN-slug>.md (<N> chars)
themes_used: <...> | projects_cited: <N> | open_conflicts: <N>
summary: 1) ... 2) ... 3) ...
```

---

## 用 Skill 更详实记录（主进程追加）

1. 用 Skill 工具加载 `write-notes-like-deepseek`（不可用则读 `.agents/skills/write-notes-like-deepseek/SKILL.md` 与 templates/）。
2. 每册额外写 1–2 篇 Agent Note 草稿：`synthesis\volumes\notes\implemented\architecture\2026-12-17-vol-<NN>-<slug>.md`（严格 Agent Note 格式：`# Agent Note: ...`、空行、`Status: implemented`、空行、`## Problem`、`## Decision`、`## Alternatives considered`、`## Consequences`；简体中文；引用专题与锚点），供主进程审阅后择优晋升到 `.agents/notes/implemented/`。
3. 运行 `AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `.../verify-agent-note-format.ts` 确保 `ok`。
4. 回执追加 `notes=<N> verify=ok`。

---

## 终极深度要求（第二次追加）
- 每册 ≥10000 中文字（建议 12000–18000）；必须引用 ≥15 个专题证据锚点并在原型/伪代码/数据结构/决策矩阵上给足细节；`## 本册决策记录建议` 须指向已写的 Agent Note 草稿文件；鼓励在分册内给出可直接开工的模块接口草图与数据表 schema。
