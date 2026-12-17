# EXTRA_INDEX — w01-gleba-itch 全部文档登记

> 所有路径相对 `reports/w01-gleba-itch/`。字数 = 中文字符数 / 总字符数（python 统计，2026-12-17）。网页快照登记见 `web_refs/w01-gleba-itch/INDEX.md`。

| 相对路径 | 一句话内容 | 字数（中文 / 总字符） |
|---|---|---|
| `REPORT.md` | 主报告：0–14 章，含页面事实梳理、生成管线、可迁移清单 Must/Should/Nice、避坑、局限 | 6856 / 29794 |
| `SUMMARY.md` | 导航摘要（固定小节，1200 字以内） | 1101 / 3353 |
| `APPENDIX.md` | 速查表：Lua/模组 API、数据对象字段、规则数值、关键引文 10 条、证据锚点索引 36 条、版本速查、术语表、`[推断]` 伪代码、落地检查清单、未验证项 | 3020 / 15315 |
| `DEEP_DIVE_01_pipeline.md` | 专题 01：Gleba 世界生成管线逐段拆解（阶段 0–6：恒星系→板块→侵蚀水文→气候→生态→分区→社会）与相对 SotE 的新思路总结 | 2058 / 6929 |
| `DEEP_DIVE_02_version_history.md` | 专题 02：11 篇 devlog + 玩家对照的版本演进全表、节奏分析、安装包体积、define 兼容事件线、功能引入时间线 | 1550 / 5744 |
| `DEEP_DIVE_03_sote_comparison.md` | 专题 03：Gleba vs Songs of the Eons（SotE 0.2 / SongsOfFOSS）逐子系统对照（仅页面证据） | 1501 / 6825 |
| `READING_LOG.md` | 逐页阅读登记：46 条（Gleba 官方 17、版块 3、社区主题 20、对照与检索 6）+ 未覆盖页面原因 | 1283 / 8986 |
| `ESSENCE.md` | 24 条精华（设计目标、气候模型、拓扑无关、导入工作流、地质水文、模组 API、缺陷与未竟、可迁移点） | 1180 / 4195 |
| `notes/implemented/architecture/2026-12-17-topology-agnostic-tile-graph.md` | Agent Note：世界生成算法采用拓扑无关的 tile 图抽象（Problem/Decision/Alternatives/Consequences/Verification） | 719 / 2020 |
| `notes/implemented/feature/2026-12-17-mutually-exclusive-world-import-workflows.md` | Agent Note：互斥的地图导入工作流与 define 版本容错 | 892 / 2218 |
| `notes/implemented/architecture/2026-12-17-geostrophic-climate-pipeline.md` | Agent Note：地转风近似驱动的季节气候管线 | 816 / 2514 |
| `_tools/html2txt.py` | 工具脚本：HTML→UTF-8 纯文本抽取（非文档，不参与字数统计） | — |

## 校验状态

- `AGENT_NOTE_ROOT=reports/w01-gleba-itch/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 3 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/w01-gleba-itch/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 3 note(s) verified`
- 锚点行号自检（全部 .md 内 `page-*/thread-*/sote-*` 锚点均在对应快照行数范围内）→ bad=0

## 阅读顺序建议

1. `SUMMARY.md` → 2. `REPORT.md` → 3. `DEEP_DIVE_01_pipeline.md` / `DEEP_DIVE_02_version_history.md` / `DEEP_DIVE_03_sote_comparison.md` → 4. `APPENDIX.md`（速查/术语/清单）→ 5. `ESSENCE.md` → 6. `notes/` 三篇 Agent Note。
