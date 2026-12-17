# 23-thrive 额外文档索引（EXTRA_INDEX）

> 登记 `reports/23-thrive/` 下全部交付物与附加文档。路径相对 `reports/23-thrive/`；“字数”给出中文字符数（CJK）/总字符数，均以 UTF-8 文本统计（Markdown 标记计入总字符）。

| 相对路径 | 一句话内容 | 字数（中文字符 / 总字符） |
|---|---|---|
| `REPORT.md` | 主报告：0–15 章（含 §1.5 全模块覆盖表、§15 架构自测十问） | 23576 / 116132 |
| `SUMMARY.md` | 精炼导航摘要（按 SUMMARY_TEMPLATE 固定小节，1200–3000 字级） | 1223 / 5345 |
| `APPENDIX.md` | 附录：A 数据结构字段表、B 常量表、C 伪代码/公式、D 端到端调用链、E 锚点索引、F 术语枚举、G 未验证项 | 4472 / 44096 |
| `ESSENCE.md` | 精华提炼卡 18 条（机制锚点/设计洞察/可迁移模式/边界代价/自研落点） | 3893 / 14420 |
| `READING_LOG.md` | 阅读台账：35 个全文精读文件 + 70 个分段/检索文件（6 列），末尾列未读文件与原因 | 3215 / 18686 |
| `parts/p1.md` | REPORT 第 0–4 章源稿（元信息、架构总览+覆盖表、核心循环、世界生成、实体/AI/任务） | 6249 / 37505 |
| `parts/p2.md` | REPORT 第 5–9 章源稿（宏观与 Auto-Evo、数据结构、架构范式、性能并发、存档/Mod） | 7346 / 40359 |
| `parts/p3.md` | REPORT 第 10–14 章源稿（表现与输入、可迁移清单、避坑、源码导读、局限） | 7048 / 25516 |
| `parts/p4.md` | REPORT 第 15 章源稿（架构自测十问 + 速查表 + 结论） | 2933 / 12752 |
| `notes/implemented/architecture/2026-12-17-simulation-presentation-separation-with-generated-schedules.md` | Agent Note（最值得抄的架构决策）：纯模拟 ECS + 声明式调度生成 + 表现分离 | 1633 / 6270 |
| `notes/implemented/architecture/2026-12-17-explicit-versioned-archive-with-entity-remapping.md` | Agent Note：显式 IArchivable 存档 + 对象级版本升级 + 实体引用重映射 | 1417 / 5512 |
| `notes/implemented/feature/2026-12-17-miche-niche-auto-evo.md` | Agent Note：Miche 生态位树 + 定向突变 + 后台每代评估的 Auto-Evo | 1699 / 7066 |
| `notes/implemented/testing/2026-12-17-dual-test-stack-and-benchmarks.md` | Agent Note：xUnit + gdUnit4 双测试栈与可无头运行的游戏基准 | 1149 / 4100 |
| `notes/rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md` | Agent Note（rejected）：用 Godot 场景树节点 + 引擎物理/输入承载玩法模拟的被否路线 | 1555 / 2841 |

## 校验记录

- `AGENT_NOTE_ROOT=reports/23-thrive/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/23-thrive/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 5 note(s) verified`

## 阅读顺序建议

1. `SUMMARY.md`（导航）→ 2. `REPORT.md` §0–§2、§5、§15（或直接跳 `ESSENCE.md` 18 条）→ 3. 按主题读 `APPENDIX.md` A–E → 4. `READING_LOG.md` 查证据来源 → 5. `notes/` 看可复用的决策记录。
