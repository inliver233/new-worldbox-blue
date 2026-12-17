# 14-space-station-14 额外文档索引（EXTRA_INDEX）

> 相对路径均相对于 `reports/14-space-station-14/`。字数格式：`中文字符 / 总字符`。

| 相对路径 | 一句话内容 | 字数（中文字符 / 总字符） |
|---|---|---|
| `REPORT.md` | 主报告：0–15 章（含全模块覆盖表、数据表、常量表、避坑、架构自测十问），21,602 个中文字、488 个已校验锚点 | 21,602 / 106,591 |
| `SUMMARY.md` | 导航摘要：五大精华、可复用设计 Top 5、避坑 Top 3、独特亮点、启示、局限、关键路径与精读指数 | 1,588 / 6,868 |
| `APPENDIX.md` | 详实附录 A–H：数据结构字段表、常量参数表、算法伪代码/公式、端到端调用链、75 条证据锚点索引、术语/枚举速查、未验证项与迁移自检清单 | 4,729 / 45,587 |
| `ESSENCE.md` | 精华提炼卡 16 条：每条含机制+锚点、设计洞察、可迁移模式、边界代价、WorldBox-like 落点 | 4,615 / 17,849 |
| `READING_LOG.md` | 逐文件精读台账：引擎 50+ 行、内容层 60+ 行、统计扫描 7 行，末尾列未读文件与原因 | 3,062 / 23,882 |
| `EXTRA_INDEX.md` | 本索引：登记全部额外文档与笔记 | — |
| `parts/part1.md` | REPORT 第 0–3 章分稿（元信息、架构与全模块覆盖表、主循环、世界生成与环境模拟） | 6,041 / 32,517 |
| `parts/part2.md` | REPORT 第 4–6 章分稿（实体与事件总线、HTN/寻路/DoAfter、宏观系统、关键数据模型） | 4,632 / 25,640 |
| `parts/part3.md` | REPORT 第 7–10 章分稿（架构范式与治理法则、性能并发、存档/序列化/Mod、表现层与网络） | 5,009 / 24,189 |
| `parts/part4.md` | REPORT 第 11–15 章分稿（迁移清单、避坑、导读、局限、架构自测十问） | 5,920 / 24,245 |
| `parts/check_anchors.cjs` | 自建只读脚本：解析报告中的 `path:line` 并核对文件存在与行号不越界（辅助校验，非交付文档） | — |
| `notes/implemented/architecture/2026-12-17-directed-event-bus-archetype-dispatch.md` | Agent Note（最值得抄的架构决策）：定向事件总线 + 原型分发表、安全迭代、顺序拓扑与冻结 | 1,078 / 3,352 |
| `notes/implemented/architecture/2026-12-17-time-sliced-simulation-budgets.md` | Agent Note：大气/爆炸/寻路/HTN/物理的慢频 + 毫秒预算 + 跨帧状态机 | 902 / 3,859 |
| `notes/implemented/architecture/2026-12-17-shared-prediction-and-pvs.md` | Agent Note：Shared 逻辑两端运行 + 输入重放预测 + 脏组件回滚 + PVS 裁剪 | 976 / 4,115 |
| `notes/implemented/process/2026-12-17-generated-subscriptions-and-content-gates.md` | Agent Note：源码生成器、Roslyn 分析器、YAML Linter、真实实例集成测试与基准门禁 | 895 / 3,987 |
| `notes/rejected/architecture/2026-12-17-non-baumgarte-position-solvers.md` | Agent Note（被否路线）：以 Pseudo Velocities / Modified NGS 取代 Baumgarte 位置修正被否的理由与风险 | 730 / 1,666 |

## 校验与统计

- Agent Note 机械校验（项目根目录执行，`AGENT_NOTE_ROOT=reports/14-space-station-14/notes`）：
  - `verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
  - `verify-agent-note-format.ts` → `ok: 5 note(s) verified`
- 锚点核对：对 `REPORT.md`、`APPENDIX.md`、`SUMMARY.md`、`ESSENCE.md` 运行自建只读脚本，所有 `path:line` 均指向真实文件且行号在文件范围内（488 / 294 / 47 / 93 条解析成功，0 缺失文件、0 越界）；并对核心锚点做过符号名抽检。
