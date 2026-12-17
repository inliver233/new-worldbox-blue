# 27-neighborly 额外文档索引（EXTRA_INDEX）

> 说明：登记 `reports/27-neighborly/` 下除主交付 `REPORT.md` / `SUMMARY.md` 之外的全部落盘材料，便于主进程/专题/下游直接发现与复用。字数为“总字符数 / 其中中文字符数”（Python 统计，基于当前文件）。

## 主交付（便于对照）

- `REPORT.md` — 深访主报告：0–14 章 + 第 15 章“架构自测十个问题”，含模块覆盖表、字段表、常量表、端到端调用链、迁移清单与 17 条缺陷证据 — 106,499 字符 / 21,820 中文字
- `SUMMARY.md` — 导航摘要（固定小节：五大精华、Top 5 可复用设计、避坑 Top 3、独特亮点、启示、局限、关键路径、置信度） — 8,215 字符 / 2,058 中文字

## 详实附录与精华

- `APPENDIX.md` — 详实附录 A–J：核心数据结构字段表（11 张）、关键常量与参数表、8 段核心算法伪代码/公式、2 条端到端调用链、102 条证据锚点索引（全部经脚本核对）、术语/枚举速查、未验证项、取舍对照表（该做什么/不该照抄什么）、依赖使用方式、自查摘要 — 48,500 字符 / 5,361 中文字
- `ESSENCE.md` — 18 条精华提炼卡：每条含机制（锚点）、设计洞察、可迁移模式/伪代码、适用边界与代价、对自研 WorldBox-like 落点；末尾附按自研优先级的速用索引 — 22,042 字符 / 6,345 中文字
- `READING_LOG.md` — 逐文件精读台账：84 条数据行（核心源文件 50、文档与配置 17、测试与示例 17），列“文件/行数/阅读方式/覆盖子系统/精华要点/关键锚点”，末尾列未读文件与原因 — 15,347 字符 / 2,139 中文字
- `DEEP_DIVE_code_review.md` — 代码审查级深潜：17 条可疑点按高/中/低优先级整理（证据→触发条件→影响→修复建议→复现用例），含默认工厂丢要求、社会规则撤销 bug、业主死亡僵尸企业、企业名空串、`delete_entity` 条件、`_data` 序列化缺失、高频离婚公式等，附建议回归测试清单 — 12,014 字符 / 2,287 中文字
- `DEEP_DIVE_transfer_playbook.md` — 迁移施工手册：目标边界（抄/不抄/补）、6 阶段施工计划、关键接口契约伪代码、迁移验收清单（含必须新增的冷却/索引/因果链/LOD/存档/故事筛选） — 9,638 字符 / 2,249 中文字

## Agent Notes（write-notes-like-deepseek Skill，5 篇，均通过 verify 脚本）

- `notes/implemented/architecture/2026-12-17-most-worth-copying-architecture-decision.md` — **本项目最值得抄的架构决策**：事件即行为内核 + 可逆规则积木 + 历史优先；含真实备选（GOAP/行为树、纯数据驱动、历史只当日志）与代价/重访信号 — 3,812 字符 / 1,259 中文字
- `notes/implemented/architecture/2026-12-17-event-driven-life-event-core.md` — 概率考虑式人生事件替代目标规划与行为系统（三件套、考虑项均值/否决、阈值、外部考虑项、dispatch 顺序） — 2,918 字符 / 1,168 中文字
- `notes/implemented/architecture/2026-12-17-monthly-low-fidelity-loop-and-history-export.md` — 月度低保真循环与历史优先导出（月步进、无日程、日期差分频、事件史、JSON/SQL 导出、无读档） — 3,636 字符 / 965 中文字
- `notes/implemented/feature/2026-12-17-directed-relationship-and-social-rules.md` — 有向关系图、可逆特质效果束与数据化社会规则（含 `remove_social_rule` 缺陷与关系膨胀代价） — 3,825 字符 / 1,063 中文字
- `notes/rejected/architecture/2026-12-17-routine-and-position-based-simulation.md` — **被否路线**：基于 Routine 作息与精确位置的角色移动模拟（最强论据、作者实测砍掉原因、对自研 LOD 分层的教训） — 1,416 字符 / 670 中文字

## 中间稿（parts/，与 REPORT.md 同源，保留供追溯）

- `parts/01_ch0_ch6.md` — REPORT 第 0–6 章初稿（含 1.6 全模块覆盖表、6.1–6.6） — 49,949 字符 / 9,220 中文字
- `parts/02_ch6add_ch14.md` — REPORT 6.7–6.8 与第 7–14 章初稿（字段表、常量表、架构/性能/存档/表现/迁移/避坑/导读/局限） — 约 41,200 字符 / 约 9,450 中文字
- `parts/03_ch15.md` — REPORT 第 15 章初稿（架构自测十问） — 15,388 字符 / 3,160 中文字

## 运行校验记录（本次已执行，输出均 ok）

- `AGENT_NOTE_ROOT=reports/27-neighborly/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=reports/27-neighborly/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 5 note(s) verified`
- 锚点自检脚本（本次临时运行，不落盘）：扫描 REPORT/SUMMARY/APPENDIX/ESSENCE/READING_LOG/DEEP_DIVE×2/notes 中全部 `file:line` 锚点，共 1,210 处，全部文件存在且行号在范围内（bad=0）。
