# 09-goblin-camp 额外文档索引（EXTRA_INDEX）

> 登记本报告目录下所有主文档与额外文档；路径相对 `reports/09-goblin-camp/`。字数为“中文字符数 / 总字符数”。

| 相对路径 | 一句话内容 | 中文字符 | 总字符 |
|---|---|---|---|
| `REPORT.md` | 主报告 0–15 章：元信息、架构、模拟循环、世界生成、AI/任务、宏观、数据结构、范式、性能、存档/Mod、渲染、迁移清单、避坑、导读、局限、架构自测十问 | 13,263 | 76,667 |
| `SUMMARY.md` | 主进程导航摘要（固定小节：五大精华/可复用 Top5/避坑 Top3/独特亮点/启示/局限/路径/置信度） | 1,434 | 6,387 |
| `READING_LOG.md` | 56 行逐文件精读台账（文件/行数/阅读方式/子系统/精华要点/锚点）+ 未读文件与原因 | 1,876 | 10,980 |
| `ESSENCE.md` | 14 条精华提炼卡（机制+锚点+洞察+可迁移模式+边界代价+对自研落点），含最值得抄的调度骨架与反例精华 | 4,167 | 15,865 |
| `APPENDIX.md` | 详实附录 A–I：数据结构字段表、常量参数表、算法伪代码/公式、端到端调用链、88 条证据锚点索引、术语枚举速查、未验证项、补充状态/季节表、迁移自检清单 | 4,600 | 43,867 |
| `EXTRA_INDEX.md` | 本索引，登记全部额外文档 | — | — |
| `notes/implemented/architecture/2026-12-17-most-copyable-job-prereq-reservation-hungarian.md` | Agent Note（最值得抄的架构决策）：Job 前置链 + 显式预留 + 有界匈牙利匹配 | 963 | 3,219 |
| `notes/implemented/architecture/2026-12-17-stockmanager-minimum-driven-autoproduction.md` | Agent Note：最低库存驱动的自动派单经济（StockManager） | 876 | 3,229 |
| `notes/implemented/architecture/2026-12-17-25hz-layered-scheduler-and-cache-tile-dirty-sync.md` | Agent Note：25Hz 分层调度 + 脏瓦片只读缓存 + 限额异步寻路 | 781 | 3,009 |
| `notes/implemented/feature/2026-12-17-squad-order-cycle-and-faction-goal-machine.md` | Agent Note：小队轮转订单与阵营目标机——低成本的军事调度 | 810 | 3,615 |
| `notes/implemented/architecture/2026-12-17-tcodparser-data-mod-override-and-versioned-save.md` | Agent Note：TCODParser 数据驱动 Mod 覆盖与带版本迁移的二进制存档 | 916 | 4,113 |
| `notes/rejected/architecture/2026-12-17-global-singletons-thick-entities-and-wait-hack.md` | Agent Note（被否路线）：全局单例 + 厚实体 + WAIT hack + 隐式随机 + 重容器 Tile | 855 | 3,371 |
| `notes/rejected/process/2026-12-17-half-wired-python2-event-bridge-and-untested-refactor.md` | Agent Note（被否路线）：停用一半的 Python 2 脚本桥与无测试重构 | 701 | 2,591 |

**说明**
- 主报告未拆分 `PART_*.md`；全部背景材料已并入 `REPORT.md`/`APPENDIX.md`/`ESSENCE.md`/`READING_LOG.md` 与 7 篇 Agent Notes。
- Agent Notes 已通过校验脚本（`AGENT_NOTE_ROOT=reports/09-goblin-camp/notes`）：
  - `verify-agent-note-tree.ts` → `ok: 7 note(s) tree and relative links verified`
  - `verify-agent-note-format.ts` → `ok: 7 note(s) verified`
- 全部文档中的 `路径:行号` 锚点已用脚本对仓库逐条核验范围（1,343 处，0 越界）。
