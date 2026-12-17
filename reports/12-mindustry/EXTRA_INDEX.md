# 12-mindustry 额外文档索引（EXTRA_INDEX）

> 基准目录：`reports/12-mindustry/`。字数给“中文字符数（CJK）/ 总字符数”。

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `REPORT.md` | 主报告：0–15 章，含全模块覆盖表、端到端调用链、避坑与十个架构自测题（约 720 行） | 18,456 中文字 / 107,648 字符 |
| `SUMMARY.md` | 主进程快速导航摘要（五大精华、Top5 可复用、避坑 Top3、独特亮点、启示、局限、关键路径） | 1,478 中文字 / 6,121 字符 |
| `APPENDIX.md` | 详实附录：A 数据结构字段表、B 常量参数表、C 8 段算法伪代码、D 端到端调用链、E 77 条证据锚点索引、F 术语/枚举速查、G 未验证项、H 增补结构/公式/映射速查 | 4,262 中文字 / 41,493 字符 |
| `ESSENCE.md` | 精华提炼卡：18 条机制精华 + 3 条警示反例（每条含机制/洞察/可迁移模式/边界代价/自研落点） | 6,464 中文字 / 26,932 字符 |
| `READING_LOG.md` | 逐文件精读台账：84 条登记（全文 34、分段 43、检索 7）+ 未读文件与原因 | 3,121 中文字 / 24,498 字符 |
| `notes/implemented/architecture/2026-12-17-compile-time-entity-codegen.md` | Agent Note（最值得抄的架构决策）：编译期组件拼装实体 + revision 版本化 IO | 1,107 中文字 / 3,464 字符 |
| `notes/implemented/architecture/2026-12-17-server-authoritative-snapshot-sync.md` | Agent Note：服务端权威快照 + 输入合并 + 字段级插值（非锁步同步） | 1,054 中文字 / 4,393 字符 |
| `notes/implemented/architecture/2026-12-17-tile-change-event-derived-indexes.md` | Agent Note：单一 Tile 网格 + TilePreChange/TileChange 双事件驱动派生索引 | 999 中文字 / 3,790 字符 |
| `notes/implemented/architecture/2026-12-17-background-budgeted-simulation.md` | Agent Note：后台预算制流场/HPA* 寻路与四层异步物理 | 1,070 中文字 / 3,796 字符 |
| `notes/implemented/feature/2026-12-17-macro-turn-settlement-campaign.md` | Agent Note：星球战役“回合结算宏观层 + 实时扇区”的分层耦合 | 1,014 中文字 / 3,715 字符 |
| `notes/rejected/architecture/2026-12-17-lockstep-random-seed-sync.md` | Agent Note（rejected 踩坑路线）：以“同步随机种子 + 各端重跑模拟”做确定性锁步 | 807 中文字 / 2,261 字符 |
| `parts/00.md` | REPORT 分稿 0–1 章（元信息、架构总览、全模块覆盖表） | 2,616 中文字 / 15,729 字符 |
| `parts/01.md` | REPORT 分稿 2–3 章（主循环、世界生成与环境） | 2,095 中文字 / 13,420 字符 |
| `parts/02.md` | REPORT 分稿 4–6 章（实体/AI/寻路、宏观系统、数据模型） | 2,997 中文字 / 18,371 字符 |
| `parts/03.md` | REPORT 分稿 7–10 章（架构范式、性能并发、存档/Mod、渲染/网络） | 4,494 中文字 / 25,599 字符 |
| `parts/04.md` | REPORT 分稿 11–14 章（迁移清单、避坑、导读路径、局限） | 3,991 中文字 / 17,487 字符 |
| `parts/05.md` | REPORT 分稿 15 章（架构自测十问） | 2,263 中文字 / 17,042 字符 |

## 说明

- `parts/*.md` 为 `REPORT.md` 的写作分稿，内容已合并进 `REPORT.md`，保留仅便于分段审阅；不重复计入成果数。
- Agent Notes 校验命令与结果（在项目根目录 `E:\新worldbox项目调查\参考项目` 执行）：
  - `AGENT_NOTE_ROOT=reports/12-mindustry/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 6 note(s) tree and relative links verified`
  - `AGENT_NOTE_ROOT=reports/12-mindustry/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 6 note(s) verified`
- 所有文档锚点均基于 `repos/12-mindustry` commit `19a0f40d44514f4802a8b79770456e7e32e34da0`；未运行、未构建、未实测性能。
