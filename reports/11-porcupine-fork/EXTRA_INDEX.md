# 11-porcupine-fork 额外文档索引（EXTRA_INDEX）

> 本文件登记 `reports/11-porcupine-fork/` 下除 `REPORT.md` 外的全部产物（含模板要求文档、中间分稿与 Agent Notes），供下游主进程/专题/分册发现与复用。字数为主文件的中文字符数（用正则 `[\u4e00-\u9fff]` 统计）或说明。

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `SUMMARY.md` | 精炼导航摘要：五大(七)精华、可复用 Top、避坑、独特亮点、启示、局限与关键路径 | 约 1360 中文字（总 7523 字符） |
| `READING_LOG.md` | 逐文件精读台账（约 100 行文件记录，含全文/分段/检索方式、提取要点与锚点；末尾列未读文件与原因） | 约 2245 中文字（126 行） |
| `ESSENCE.md` | 14 条精华提炼卡（房间粒度大气/温度、数据组件化家具、统一 Job/OrderAction、双层寻路、五信号时间管理、电网网格、原型+脚本域、可见性、挂起-唤醒、Scheduler、库存 Claim、Overlay 覆盖层、静态单例反面教材、建造放置路径） | 约 5344 中文字（100 行） |
| `APPENDIX.md` | 详实附录：A 核心数据结构字段表、B 关键常量参数表、C 6 段核心算法伪代码、D 2 条端到端调用链、E 152 条证据锚点索引、F 专有术语速查、G 20 条未验证项清单 | 约 4300 中文字（624 行） |
| `parts/01.md` | 中间分稿：§0 元信息与仓库速览、§1 项目定位与架构总览（含全模块覆盖表、调用流、依赖方向） | 约 24600 字符 |
| `parts/02.md` | 中间分稿：§2 核心模拟循环与时间调度、§3 世界生成与环境模拟（房间/气体/温度/电力/流体/组件） | 约 31200 字符 |
| `parts/03.md` | 中间分稿：§4 实体/AI/任务系统、§5 宏观系统、§6 关键数据模型、§7 架构范式与解耦机制 | 约 41200 字符 |
| `parts/04.md` | 中间分稿：§8 性能并发 GPU、§9 存档/数据驱动/Mod、§10 表现层与交互、§11 迁移设计清单、§12 避坑与缺陷清单、§13 导读路径、§14 局限 | 约 65500 字符 |
| `parts/05.md` | 中间分稿：§15 架构自测（十个必须回答的问题） | 约 26000 字符 |
| `notes/implemented/architecture/2026-12-17-room-aggregated-atmosphere-temperature.md` | Agent Note（implemented）：房间粒度大气与温度聚合的决策、备选（逐格元胞模拟/静态分区/无热能）与代价上限 | 约 2000+ 中文字 |
| `notes/implemented/architecture/2026-12-17-data-driven-buildable-component-system.md` | Agent Note（implemented）：BuildableComponent + 参数条件表 + 事件表 + 数据来源三选一；备选（子类化/纯 Lua/组件字段序列化）与参数树缺陷 | 约 2300+ 中文字 |
| `notes/implemented/architecture/2026-12-17-time-manager-signals-slow-update-rotation.md` | Agent Note（implemented）：五信号 TimeManager + 10 桶慢更新轮转 + RunNextFrame；备选（Unity Update/固定步长/离散事件堆）与不确定性代价 | 约 1800+ 中文字 |
| `notes/rejected/architecture/2026-12-17-mutable-prototype-state-and-string-parameter-tree.md` | Agent Note（rejected）：把可变实例状态挂在静态原型单例 + 字符串参数树 + 隐式脚本域路由被否的路线与防重犯理由 | 约 1300+ 中文字 |

- **校验**：`AGENT_NOTE_ROOT=reports/11-porcupine-fork/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 4 note(s) tree and relative links verified`；`...verify-agent-note-format.ts` → `ok: 4 note(s) verified`。
- **合并关系**：`REPORT.md` 由 `parts/01.md`–`parts/05.md` 顺序拼接（§0–§15 连续），中文字符约 21869；`parts/` 保留作中间分稿与章节级增量参考。
- **未生成文档的文件**：未写 `notes/implemented/feature|process|testing`、`notes/proposed`、`notes/archived`（本任务无对应提案/归档材料）；未写独立 `DEEP_DIVE_<topic>.md`（专题内容已并入 REPORT §3/§4/§11 与 ESSENCE）。
