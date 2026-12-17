# 08-dwarfcorp 额外文档索引（EXTRA_INDEX）

> 所有相对路径均以 `reports/08-dwarfcorp/` 为基准；字数为 CJK 中文字符数（表格型文档另注总字符数）。

- `REPORT.md` — 主报告（0–16 章：架构、主循环、世界生成/水、AI/任务/寻路、宏观、数据结构、范式、性能、存档/Mod、渲染、迁移清单、避坑、导读、局限、十问自测、精读补充；约 17,659 中文字符）— 17659 CJK
- `SUMMARY.md` — 导航摘要（模板固定小节）— 见文件
- `READING_LOG.md` — 逐文件精读台账（94 行表：文件/行数/阅读方式/子系统/精华要点/锚点 + 未读清单；约 2,566 中文字符）— 2566 CJK
- `ESSENCE.md` — 精华提炼卡 16 条（Task-Act 分层、体素 SoA/句柄、切片网格缓存、顶点光照/草边缘、液体 CA、两阶段世界生成、心情链、事件导演、任务分配、加权 A*、物理、JSON/Mod/存档、区块实体索引、切片视图/GPU 拾取、公司现金流、Zone/Stockpile）— 5412 CJK
- `APPENDIX.md` — 详实附录（A 字段表、B 常量表、C 六段伪代码、D 两条端到端链、E 53 组证据锚点、F 术语/枚举、G 未验证项、H 代码片段解读、I 取舍对照、J 2D 映射速查、K 阅读路线与十问速答；约 4,428 中文字符，总字符约 4.3 万）— 4428 CJK
- `notes/implemented/architecture/2026-12-17-task-act-layered-colony-ai.md` — Agent Note：任务-行为两层与协程行为树（最值得抄的架构决策）— 1 篇
- `notes/implemented/architecture/2026-12-17-voxel-soa-handle-slice-cache.md` — Agent Note：体素 SoA、缓存句柄与切片级网格失效 — 1 篇
- `notes/implemented/feature/2026-12-17-difficulty-budget-event-director.md` — Agent Note：难度预算与预告队列的世界事件导演 — 1 篇
- `notes/implemented/architecture/2026-12-17-json-content-overlay-and-name-remap-save.md` — Agent Note：名称主键 JSON 内容层叠与按名重映射的区块存档 — 1 篇
- `notes/rejected/architecture/2026-12-17-background-gpu-mesh-rebuild.md` — Agent Note（rejected）：在后台线程创建/销毁体素 GPU 网格的被否路线 — 1 篇
- `parts/part1.md` — 报告分稿 1（§0–§4：元信息、架构总览/端到端链/全模块覆盖表、主循环、世界生成/水、实体/AI/任务/寻路）— 分稿
- `parts/part2.md` — 报告分稿 2（§5–§10：宏观系统、数据模型、范式、性能、存档/数据/Mod、表现层与交互）— 分稿
- `parts/part3.md` — 报告分稿 3（§11–§14：迁移清单、避坑、源码导读、局限）— 分稿
- `parts/part4.md` — 报告分稿 4（§15 十问自测、§16 精读补充：移动规则/物理/网格器/仓库/矮人状态/输入状态机）— 分稿

校验状态：`verify-agent-note-tree.ts` → ok: 5 note(s) tree and relative links verified；`verify-agent-note-format.ts` → ok: 5 note(s) verified。
