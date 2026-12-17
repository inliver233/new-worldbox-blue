# 36-df-structures EXTRA_INDEX（额外文档登记）

> 按任务书 §8 无上限原则，本目录全部产出文档登记如下。字数同时给出“中文字符数（CJK）”与“总字符数”，便于不同口径使用。

| 相对路径 | 一句话内容 | 中文字数 | 总字符数 |
|---|---|---:|---:|
| `REPORT.md` | 主报告（0–15 章）：定位/模块覆盖/时间与环境/实体与任务/宏观系统/数据模型/生成范式/性能/存档/迁移清单/避坑/导读/局限/架构自测十问 | 16924 | 116159 |
| `SUMMARY.md` | 主进程导航摘要（固定小节：五大精华、可复用设计、避坑、独特亮点、启示、路径、置信度） | 1280 | 6835 |
| `APPENDIX.md` | 专题附录 A–H：字段表、常量表、公式/伪代码、端到端调用链、124 条证据锚点索引、术语/枚举速查、未验证项、推荐精读顺序 | 4276 | 57348 |
| `ESSENCE.md` | 20 条精华提炼卡（机制+洞察+可迁移模式+边界代价+自研落点） | 4724 | 23204 |
| `READING_LOG.md` | 逐文件精读台账（66 条：文件/行数/阅读方式/子系统/要点/锚点；末尾未读文件与原因） | 1821 | 12720 |
| `notes/implemented/architecture/2026-12-17-single-source-field-order-codegen.md` | Agent Note（最值得抄的架构决策）：字段顺序即布局的单一 XML→C+++反射元数据生成 | 910 | 3107 |
| `notes/implemented/architecture/2026-12-17-tiled-bitpacked-world-state.md` | Agent Note：16×16 分块 + 32 位位域 + 块级脏位的地图状态布局 | 835 | 3338 |
| `notes/implemented/architecture/2026-12-17-id-index-and-reference-layer.md` | Agent Note：全局递增 ID + 规范向量二分 + cached_index + 存档水位恢复 | 772 | 3354 |
| `notes/implemented/feature/2026-12-17-enum-attr-lookup-and-layered-actor-state.md` | Agent Note：enum-attr 属性查找表驱动瓦片/情绪/劳工元数据 | 759 | 2904 |
| `notes/implemented/process/2026-12-17-schema-codegen-size-diff-gates.md` | Agent Note：schema 校验、生成零错误、清单一致与 PR 类型尺寸 diff 门禁 | 796 | 2997 |
| `notes/rejected/architecture/2026-12-17-handwritten-offset-and-prebuilt-headers.md` | Agent Note（rejected 踩坑路线）：退回 Memory.xml 式显式偏移表并手写头文件 | 794 | 1500 |

**汇总**：共 11 份文档（主报告 1、导航摘要 1、附录 1、精华卡 1、精读台账 1、Agent Notes 6 篇含 rejected 1 篇）。中文字符合计约 33891，总字符约 233466。

**核对状态**：`REPORT.md`/`SUMMARY.md`/`APPENDIX.md`/`ESSENCE.md`/`READING_LOG.md`/`notes/**` 中全部 `路径:行号` 引用经脚本核对（1727 处）均在对应文件真实行号范围内，0 处越界/缺失文件；Agent Notes 通过 `verify-agent-note-tree.ts`（ok: 6 note(s) tree and relative links verified）与 `verify-agent-note-format.ts`（ok: 6 note(s) verified）。

**未纳入本索引**：`reports/36-df-structures/parts/` 未创建（无中间稿）；`EXTRA_INDEX.md` 自身不登记。
