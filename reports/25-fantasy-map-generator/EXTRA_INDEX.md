# EXTRA_INDEX — 25-fantasy-map-generator 额外文档登记

> 主文档为 `REPORT.md`（17,157 中文字）与 `SUMMARY.md`（导航摘要，1,200–3,000 字）。以下为本专题的全部额外材料，按「相对 `reports/25-fantasy-map-generator/` 的路径 — 一句话内容 — 字数（中文字 / 总字符）」登记，便于主进程、专题与分册发现和复用。字数统计口径为 CJK 统一表意文字计数（代码块与英文标识符不计）。

## 入口与索引

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `REPORT.md` | tier-1 主报告：0–15 章 + 第二轮精读补充，覆盖架构、生成管线、物理、社会、经济、战斗、命名、渲染、存档、迁移清单、避坑、十问自测 | 17,157 中文字 / 104,933 字符 |
| `SUMMARY.md` | 1,200–3,000 字导航摘要，按固定模板给出定位、五大精华、Top 5 可复用设计、避坑、启示与精读指数 | 1,617 中文字 / 5,883 字符 |
| `EXTRA_INDEX.md` | 本文件：全部额外文档的路径—内容—字数登记表 | — |

## 台账、精华与附录

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `READING_LOG.md` | 逐文件精读台账：80 个条目（文件｜行数｜阅读方式｜覆盖子系统｜精华要点｜关键锚点）+ 统计 + 未读文件与原因 | 2,337 中文字 / 15,339 字符 / 102 行 |
| `ESSENCE.md` | 20 条精华提炼卡：机制 + 锚点 + 设计洞察 + 可迁移模式/伪代码 + 边界代价 + 对自研落点（两级 Voronoi、声明式管线、FlatQueue 扩张、语义命名、lock/MapRestoration、图层注册表、海岸分形、高程模板 DSL、河流水文、气候、群系矩阵、一日冻结经济、确定性战斗、事件历史、zod 配置、存档反面教材、随机流隔离、四叉树放置、距离场、setter/只读渲染） | 5,507 中文字 / 19,700 字符 |
| `APPENDIX.md` | tier-1 附录：A 核心数据结构字段表（grid/pack/实体/容器选型/设计评注）、B 关键常量参数表（含三层来源解读）、C 算法伪代码与公式（C.1–C.7）、D 端到端调用链（含边界与失败路径）、E 证据锚点索引 100 条（逐条核验行号）、F 术语/枚举速查、G 未验证项与边界 | 4,413 中文字 / 47,218 字符 |

## Agent Notes（write-notes-like-deepseek 格式，已通过 verify）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `notes/implemented/architecture/2026-12-17-two-stage-voronoi-grid-and-pack.md` | 最值得抄的架构决策：两级 Voronoi（grid→pack）+ typed array + 46 步声明式生成管线；含备选（单级 Voronoi、等距格点、实时 tick）与代价 | 1,092 中文字 / 3,199 字符 |
| `notes/implemented/architecture/2026-12-17-layer-registry-and-viewport-materialization.md` | 图层注册表（38 层、顺序即 z-order）+ 整层字符串批量绘制 + ViewportLayers 视口物化 + 性能预设；把 SVG 当输出而非数据库 | 819 中文字 / 2,712 字符 |
| `notes/implemented/feature/2026-12-17-semantic-toponym-naming.md` | 语义命名两步法：Meaning（10 种模式）× NameBase（~78 语言词库/音变）→ Meanings.Composition 纯函数合成，Sites 标签、独立随机流、马尔可夫链补位 | 1,004 中文字 / 3,576 字符 |
| `notes/implemented/architecture/2026-12-17-uniform-expansion-dijkstra-with-budgets.md` | 文化/宗教/国家/省份/市场共用 FlatQueue Dijkstra + 边际成本 + 预算；lock 实体保护与 MapRestoration 快照/按位置恢复/事务契约 | 1,208 中文字 / 3,376 字符 |
| `notes/rejected/architecture/2026-12-17-svg-as-database-and-positional-map-records.md` | 被否路线：SVG-as-database + 行下标存档记录 + 模糊修补迁移；说明作者自述教训、现行替代（版本分诊 + 空占位 + 数据/渲染分离）与后果 | 863 中文字 / 2,138 字符 |

## 中间稿与分册（已并入 REPORT，保留供溯源）

| 相对路径 | 一句话内容 | 字数 |
|---|---|---|
| `parts/part2.md` | REPORT 第 8–14 章中间稿（性能/并发/GPU、存档/序列化/配置/Mod、表现层与交互/网络、迁移清单、避坑、关键源码导读、局限与未验证项） | 5,264 中文字 / 30,179 字符 |
| `parts/part3.md` | REPORT §15「架构自测：十个必须能回答的问题」+「第二轮精读补充」（河流、语义命名、国家、事件、读档、配置细节）中间稿 | 2,212 中文字 / 14,128 字符 |

## 说明

- `READING_LOG.md` 的统计口径：表内 80 个条目中，Read 覆盖主体逻辑的核心源码文件 46 个（全文 41 + 分段 5），另以头部/关键段/检索核对其余 20 余个源码文件与官方文档全文/大部 8 篇；未读文件及原因逐条列于该文件末尾。
- `APPENDIX.md` 的 E 节索引共 100 条（≥30 条要求），每条为「序号. 符号 — 路径:行号」；行号按 commit `65c74ff` 逐条对照源码符号名核验，起始行与符号名可跨版本定位。
- Agent Notes 的校验命令与结果：在项目根目录执行 `AGENT_NOTE_ROOT=reports/25-fantasy-map-generator/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 输出 `ok: 5 note(s) tree and relative links verified`；`.../verify-agent-note-format.ts` 输出 `ok: 5 note(s) verified`。
- 全部文档为简体中文正文，源码事实均带真实 `路径:行号` 或符号锚点，推断处标 `[推断]`/`[归纳]`；未运行仓库脚本或测试，性能数字来自文档/注释自述。
