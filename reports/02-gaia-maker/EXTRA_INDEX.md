# 02-gaia-maker 额外文档索引（EXTRA_INDEX）

> 本文件登记 `reports/02-gaia-maker/` 下除主报告 `REPORT.md` 与导航摘要 `SUMMARY.md` 之外的全部产出（相对路径 — 一句话内容 — 字数）。字数为简体中文字符数（不含代码块中的英文标识符），括号内附全文总字符数供参考。

| 相对路径 | 一句话内容 | 字数（中文字符 / 全文） |
|---|---|---|
| `READING_LOG.md` | 逐文件精读台账：74 个源文件 + 关键资产逐行登记阅读方式（全文/分段/检索）、覆盖子系统、提取要点与锚点，末尾列未读文件与原因 | 约 2,905 中文字（全文 15,726 字符）；83 行表格，其中 53 个 `.rs` 为全文精读 |
| `ESSENCE.md` | 精华提炼卡：19 条深刻机制（每条含机制+锚点、设计洞察、可迁移模式/伪代码、边界代价、自研落点），覆盖架构/物理/生态/文明/渲染/存档/反例 | 约 6,399 中文字（全文 20,959 字符）；19 条 |
| `APPENDIX.md` | 配套速查附录：A 核心数据结构字段表、B 关键常量参数表、C 算法伪代码/公式（6 段）、D 端到端调用链（3 条）、E 125 条证据锚点索引、F 术语/枚举速查、G 未验证项、H 精读补充评注与测试顺序 | 约 4,187 中文字（全文 52,658 字符）；125 条锚点行 |
| `DEEP_DIVE_bevy_ecs_patterns.md` | 专题：可复用的 Bevy 0.15 大规模模拟模式（11 个模式 + 反模式表 + 架构蓝图），含 Resource/SoA 双缓冲、State/SystemSet、Event 命令流、脏标记渲染、数据资产、存档、并行的骨架代码 | 约 1,371 中文字（全文 8,225 字符）；11 个模式 |
| `notes/implemented/architecture/2026-12-17-single-planet-resource-double-buffer.md` | Agent Note（最值得抄的架构决策）：单一 `Planet` Resource + `Sim` SoA 双缓冲工作区及其备选比较 | 约 1,117 中文字（全文 4,413 字符） |
| `notes/implemented/feature/2026-12-17-table-driven-climate-carbon-civilization-loop.md` | Agent Note：查表驱动的气候—碳循环—文明能源闭环及其边界 | 约 996 中文字（全文 3,677 字符） |
| `notes/implemented/architecture/2026-12-17-dirty-flag-visible-range-rendering.md` | Agent Note：脏标记 + 可见瓦片范围的全量重建渲染解耦方案 | 约 989 中文字（全文 3,007 字符） |
| `notes/implemented/architecture/2026-12-17-ron-data-driven-params.md` | Agent Note：RON 多文件数据驱动 + serde 适配层是内容扩展主通道（含未知字段漂移风险） | 约 925 中文字（全文 3,693 字符） |
| `notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md` | Agent Note（被否路线）：逐格 ECS 实体 + 个体行为树/寻路与项目模型不匹配的原因及重访条件 | 约 872 中文字（全文 2,206 字符） |

## 校验记录

- Agent Note 目录与格式校验（在项目根目录执行）：
  - `AGENT_NOTE_ROOT=reports/02-gaia-maker/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
  - `AGENT_NOTE_ROOT=reports/02-gaia-maker/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 5 note(s) verified`
- 全文档锚点核对：`REPORT.md`（512 个不同文件:行号引用）、`APPENDIX.md`（399+）、`ESSENCE.md`（100）、`READING_LOG.md`（88）、`DEEP_DIVE_bevy_ecs_patterns.md`（56）、`SUMMARY.md`（50）、5 篇 Agent Note（97 个）均经脚本确认所引文件存在且行号不越界。
- 主报告与摘要：`REPORT.md` 约 19,802 中文字（全文 105,572 字符，含 0–15 章与 §1.6 全模块覆盖表）；`SUMMARY.md` 约 1,446 中文字（全文 9,834 字符），在 1200–3000 字导航区间。
