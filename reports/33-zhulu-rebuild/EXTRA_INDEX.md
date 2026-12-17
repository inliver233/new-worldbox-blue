# 33-zhulu-rebuild 额外文档索引（EXTRA_INDEX）

> 路径相对 `reports/33-zhulu-rebuild/`。字数用 `python -I` 实测：`CJK` = 汉字字符数（`[\u4e00-\u9fff]`），`总字符` = 含标点/英文/空白/换行。主交付 `REPORT.md` 不在此表（见其自身 §0）。

| 相对路径 | 一句话内容 | 字数（CJK / 总字符） |
|---|---|---|
| `SUMMARY.md` | 一页纸浓缩：定位、五大精华、可复用设计 Top 5、避坑 Top 3、独特亮点、自研启示、局限与置信度 | 1,661 / 7,025 |
| `READING_LOG.md` | 逐文件精读台账：105 行登记（67 个文件全文精读，其余分段/检索），含阅读方式、覆盖子系统、精华要点与锚点 | 3,325 / 18,973（123 行） |
| `ESSENCE.md` | 14 条精华提炼卡：每条含机制（带锚点）、设计洞察、可迁移模式/伪代码、边界与代价、对自研落点 | 5,722 / 19,036（167 行） |
| `APPENDIX.md` | 详实附录 A–G：核心数据结构字段表、关键常量参数表、7 段算法伪代码/公式、3 条端到端调用链、108 条证据锚点索引、术语/枚举速查、未验证项清单 | 4,366 / 49,995（618 行） |
| `parts/REPORT_01_overview.md` | REPORT 分卷 1：§0 元信息、§1 架构总览与全模块覆盖表、§2 核心模拟循环、§3 世界生成 | 4,589 / 25,705 |
| `parts/REPORT_02_core.md` | REPORT 分卷 2：§4 实体/AI 接入、§5 宏观系统（天命/官制/科举/党争/战争/邦交/继承）、§6 数据模型、§7 架构范式 | 7,619 / 36,521 |
| `parts/REPORT_03_perf.md` | REPORT 分卷 3：§8 性能、§9 存档/数据驱动/Mod 治理、§10 表现层与 LLM、§11 迁移清单、§12 避坑 | 6,904 / 30,126 |
| `parts/REPORT_04_eval.md` | REPORT 分卷 4：§13 源码导读、§14 局限与未验证项、§15 架构自测：十个必须能回答的问题 | 3,741 / 20,558 |
| `notes/implemented/architecture/2026-12-17-patch-registry-governance.md` | Agent Note（最值得抄的架构决策）：补丁治理层「登记—隔离—屏蔽—回查」四件套 | 1,514 / 5,011 |
| `notes/implemented/architecture/2026-12-17-snapshot-v5-single-source-of-truth.md` | Agent Note：快照即权威——Schema v5 分区注册表 + world_id 防串档 + 原子写/备份/严格存档 | 1,754 / 6,719 |
| `notes/implemented/architecture/2026-12-17-modifier-pipeline-copy-on-write-snapshot.md` | Agent Note：数值修正唯一出口——ModifierPipeline 写时复制聚合快照、通道常量表与消费端 | 1,463 / 5,527 |
| `notes/implemented/feature/2026-12-17-dual-civilization-isomorphic-tier.md` | Agent Note：东方农耕与游牧草原双体制同构——共用数值，只换称谓与过滤表 | 1,540 / 5,090 |
| `notes/rejected/architecture/2026-12-17-custom-data-and-pipe-string-authority.md` | Agent Note（rejected 被否路线）：以宿主 custom_data + 竖线位置串作为权威存档 | 762 / 2,468 |

## 说明

- 主报告 `REPORT.md` 为四个 `parts/REPORT_*.md` 的合并版（CJK 22,853 / 总字符 112,910 / 799 行）；分卷保留以便检索，正文以 `REPORT.md` 为准。
- Agent Notes 共 5 篇（4 篇 implemented + 1 篇 rejected），已通过两条校验脚本：`verify-agent-note-tree.ts` → `ok: 5 note(s) tree and relative links verified`；`verify-agent-note-format.ts` → `ok: 5 note(s) verified`。
- 空目录 `notes/implemented/testing`、`notes/rejected/feature` 为 Skill 标准结构预建，未放文件。
