# 15-ss14-docs 额外材料索引（EXTRA_INDEX）

> 按 `workspace/templates/AGENT_BRIEF_PROJECT.md` §8.4 登记 `reports/15-ss14-docs/` 下除主报告与摘要外的全部材料，方便下游主进程/专题/分册发现与复用。字数为主文件“中文字符（CJK）”数量（近似值，随修订略变）。

| 相对路径 | 一句话内容 | 字数（CJK） |
|---|---|---:|
| `REPORT.md` | 主深访报告：0–14 章 + 第 15 章十个架构自测题，覆盖 ECS/事件/网络预测/原型/HTN/物理网格/渲染/工具链/规范/避坑（主文档，非额外材料，列此便于对照） | ~22660 |
| `SUMMARY.md` | 主进程导航摘要（1200–2200 字；含五大精华、Top 设计、避坑、亮点、启示、局限、路径、置信度） | ~1600 |
| `APPENDIX.md` | 附录：规则速查表（ECS/事件/YAML/网络预测/时间/HTN/施工/设备网络/物理渲染/工具链）、文档页面索引、80 条证据锚点索引、术语速查、未验证项与过时标记、补充速查卡（UI/调试命令/迁移清单/排障卡/额外锚点） | ~4940 |
| `ESSENCE.md` | 12 条精华提炼卡：ECS 数据组件、事件总线、时间戳循环、原型继承+partial、自动状态与预测重放、Appearance/Visualizer、HTN+Context Steering、EntityTable、网格 chunk 与分裂、电池爬坡求解、施工图+可破坏、文档/决策工程 | ~2970 |
| `READING_LOG.md` | 逐文档精读台账：94 行表格（文件/行数/阅读方式/覆盖子系统/精华要点/关键锚点）+ 未读文件与原因 | ~2670 |
| `EXTRA_INDEX.md` | 本索引文件 | — |
| `notes/implemented/architecture/2026-12-17-ecs-data-only-systems-and-event-bus.md` | Agent Note：ECS 组件只存数据 + EntitySystem + 事件总线、为何弃用深继承/E-C/Method Event | ~1020 |
| `notes/implemented/feature/2026-12-17-predicted-shared-simulation-and-time-fields.md` | Agent Note：共享预测模拟、组件状态/字段增量、`NextUpdate += Interval` 定时、预测 API 与陷阱 | ~1100 |
| `notes/implemented/architecture/2026-12-17-partial-prototypes-and-yaml-inheritance.md` | Agent Note：多父 YAML 原型继承规则与下游 Partial Prototype 合并语义、校验与边界 | ~1170 |
| `notes/implemented/testing/2026-12-17-pooled-integration-tests-and-doc-ci.md` | Agent Note：池化集成测试（`PoolManager`/`TestPair`）、YAML Linter、Toolshed 权限测试、文档 CI 脚本 | ~1010 |
| `notes/implemented/process/2026-12-17-monthly-rolling-release-and-graded-review.md` | Agent Note：月度滚动发布、master/stable/staging 三分支、1/2 批准分级评审 | ~990 |
| `notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md` | Agent Note（rejected）：组件内逻辑与方法式事件作为主通信方式为何被否与重提条件 | ~500 |

## 说明
- 所有文档正文为简体中文；代码、标识符、路径保留原文。锚点均相对 `repos/15-ss14-docs/`，已用脚本校验 800+ 处 `路径:行号` 引用在仓库中真实存在且行号不越界（见主报告第 14 章与附录 E 节）。
- Agent Notes 已通过 `write-notes-like-deepseek` 的 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（均输出 `ok`）。
- 额外可扩展方向（如需继续加厚）：`PART_` 拆分专题（如 `PART_prediction.md`、`PART_netcode.md`、`PART_toolshed.md`）、部门提案摘要、会议纪要时间线、`server-hosting/` 运维专题；当前主报告已有 2.2 万字，可根据下游需要再拆。
