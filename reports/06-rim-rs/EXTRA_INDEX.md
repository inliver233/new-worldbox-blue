# 06-rim-rs 额外文档索引（EXTRA_INDEX）

> 本文件登记 `reports/06-rim-rs/` 下所有产出文档（相对本目录的路径 — 一句话内容 — 字数）。字数为中文字符数（`[\u4e00-\u9fff]`）/ 总字符数。主报告与摘要也在列，便于下游一次性发现全部材料。

## 主文件

| 相对路径 | 一句话内容 | 字数（中文/总字符） |
|---|---|---|
| `REPORT.md` | 0–14 章深度调研报告 + §15 架构自测十问：架构、tick 调度、地图与环境、实体/AI/任务、健康战斗、数据模型字段表、存档、性能、迁移清单、避坑证据表、导读 | 21,599 / 131,678 |
| `SUMMARY.md` | 1200–3000 字导航摘要（五大精华、Top5 复用、Top3 避坑、启示、局限） | 1,346 / 6,505 |

## 额外文档（extra）

| 相对路径 | 一句话内容 | 字数（中文/总字符） |
|---|---|---|
| `APPENDIX.md` | A 核心数据结构字段表（Sim/Map/Pawn/Item/Structure/Door/Health/Mood/Reservation/Region/RoomTemps/PowerNet/SaveGame）、B 常量参数表、C 10 段伪代码/公式、D 3 条端到端调用链、E 100 条证据锚点索引、F 术语/枚举速查、G 未验证项 | 5,303 / 59,679 |
| `ESSENCE.md` | 19 条精华提炼卡（机制+锚点+设计洞察+可迁移模式+边界代价+自研落点） | 6,577 / 23,694 |
| `READING_LOG.md` | 95 行逐文件精读台账（文件/行数/阅读方式/子系统/精华要点/锚点）+ 未读文件与原因 | 2,135 / 15,443 |
| `PART_subsystems_driver_notes.md` | 未逐行精读的 `sim/*.rs` Job driver 与世界系统的头部/接口级补充札记（建造/生产/医疗/战斗/生态/娱乐/放置/应用层 UI）与共同模式归纳 | 1,459 / 9,181 |
| `EXTRA_INDEX.md` | 本索引 | 约 560 / 约 2,700 |

## Agent Notes（`notes/`，write-notes-like-deepseek Skill，verify=ok）

| 相对路径 | 一句话内容 | 字数（中文/总字符） |
|---|---|---|
| `notes/implemented/architecture/2026-12-17-engine-free-deterministic-sim-core.md` | 项目最值得抄的架构决策：无引擎依赖的确定性模拟 crate + 命令/只读边界 + 固定步长 | 1,120 / 3,767 |
| `notes/implemented/architecture/2026-12-17-xml-def-inheritance-and-typed-handles.md` | XML Def 先继承后类型化视图，用 DefId 句柄连接模拟与数据 | 918 / 3,308 |
| `notes/implemented/feature/2026-12-17-think-tree-interpreter-and-work-scheduling.md` | 数据化 ThinkTree 解释器 + WorkGiver 契约 + 声明式预留的调度设计 | 1,271 / 4,862 |
| `notes/implemented/testing/2026-12-17-differential-trace-replay-and-scripted-ui-play.md` | 原游戏 trace 差分回放、位级单测与 `--play` 脚本化 UI 回放 | 1,092 / 3,168 |
| `notes/implemented/process/2026-12-17-provenance-guard-and-approximation-labels.md` | 运行时只读用户资产 + 白名单仓库 + hooks/guard 闸门 + 统一近似/验证标签 | 1,136 / 3,523 |
| `notes/rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md` | 被否路线：把模拟核心搬进 Bevy ECS + 中央工作队列（时序/抽签/测试冲突） | 893 / 2,521 |

## 校验记录

- Agent Notes：`AGENT_NOTE_ROOT=reports/06-rim-rs/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 6 note(s) tree and relative links verified`；`.../verify-agent-note-format.ts` → `ok: 6 note(s) verified`。
- 锚点校验：脚本检查 `REPORT.md` 909 条、`APPENDIX.md` 330 条、`ESSENCE.md` 101 条、`PART_subsystems_driver_notes.md` 54 条、`READING_LOG.md` 75 条、`notes/*.md` 143 条 `路径:行号` 锚点（合计 1,680 条），全部文件存在且行号在范围内（0 失败）。
- 字符数：`REPORT.md` 21,599 中文字（≥13,000）；`SUMMARY.md` 1,346 中文字（1,200–3,000）；`APPENDIX.md` 5,303 中文字（≥4,000）；`ESSENCE.md` 19 条；`READING_LOG.md` 95 行；Agent Notes 6 篇（含 1 篇“最值得抄的架构决策”与 1 篇 rejected）。
