# 17-project-alice 额外文档索引（EXTRA_INDEX）

> 说明：本索引登记 `reports/17-project-alice/` 下除 `REPORT.md` 主报告与 `SUMMARY.md` 导航摘要之外的全部额外文档；"字数"按中文字符（CJK）计，与回执统计口径一致。所有文档均只写 `reports/17-project-alice/` 内，未触碰仓库源码。

| 相对路径 | 一句话内容 | 字数（中文字符） |
|---|---|---|
| `APPENDIX.md` | A–G 查表手册：核心数据结构字段表、关键常量参数表、6+ 段算法伪代码/公式、端到端调用链、100 条均已核对的证据锚点索引、术语/枚举速查、未验证项与证据分级说明 | 约 4270（共 457 行；含约 100 条 `路径:行号` 锚点） |
| `ESSENCE.md` | 16 条精华提炼卡，每条按"机制（带锚点）｜设计洞察｜可迁移模式｜适用边界与代价｜对自研 WorldBox-like 落点"五段展开 | 约 4560（共 230 行） |
| `READING_LOG.md` | 逐文件精读台账（81 行、覆盖 90+ 文件）：行数、阅读方式（全文/分段/检索）、子系统、精华要点、关键锚点，并附未读文件与原因 | 约 2940（共 99 行；台账 81 行，精读文件 90+） |
| `notes/implemented/architecture/2026-12-17-datacontainer-schema-generated-soa-world.md` | Agent Note（implemented/architecture，"本项目最值得抄的架构决策"）：以 DataContainer schema 生成世界状态的 SoA 存储、存储策略与字段 tag 语义 | 约 1080（共 37 行） |
| `notes/implemented/architecture/2026-12-17-lockstep-command-pipeline.md` | Agent Note（implemented/architecture）：所有外部输入走带定长帧头与长度校验的命令队列，并由 lockstep 校验和与 OOS 报告守门 | 约 1070（共 42 行） |
| `notes/implemented/feature/2026-12-17-market-labor-price-trade-economy.md` | Agent Note（implemented/feature）：市场—劳动力—价格—贸易路线闭环经济、价格平滑/置信度公式、就业梯度、730 天预模拟 | 约 1190（共 42 行） |
| `notes/implemented/testing/2026-12-17-determinism-dual-instance-checksum-tests.md` | Agent Note（implemented/testing）：双实例逐 tick checksum、`fill_unsaved_data` 幂等、存读等价与十年存档回放的确定性测试矩阵 | 约 1150（共 46 行） |
| `notes/rejected/architecture/2026-12-17-sequential-victoria2-economy-design.md` | Agent Note（rejected/architecture，"被否/踩坑路线"）：冻结的旧顺序式全局经济提案及其被否原因与重提条件 | 约 980（共 34 行） |
| `EXTRA_INDEX.md` | 本文件：额外文档登记表 | 约 500（自指） |

## 汇总

- 额外文档：9 个（APPENDIX、ESSENCE、READING_LOG、5 篇 Agent Notes、EXTRA_INDEX 本身）；连同 `REPORT.md`（约 15400 中文字）与 `SUMMARY.md`（约 1650 中文字）共 11 个 Markdown 文件。
- Agent Notes：共 5 篇（4 篇 implemented + 1 篇 rejected），目录树 `notes/implemented/{architecture×2,feature×1,testing×1}` 与 `notes/rejected/architecture×1`；两条 verify 脚本结果：
  - `verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`
  - `verify-agent-note-format.ts` → `ok: 5 note(s) verified`
- 锚点密度：REPORT、APPENDIX、ESSENCE、READING_LOG 与 5 篇 notes 合计引用 `路径:行号` 锚点数百处，核心锚点（APPENDIX E）逐条用 `sed -n`/`grep -n` 核对。
