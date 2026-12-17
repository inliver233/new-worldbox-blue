# 18-cataclysm-dda 额外文档索引（EXTRA_INDEX）

> 格式：相对路径 — 一句话内容 — 字数（中文字符数 / 总字符数）。所有文件均位于 `reports/18-cataclysm-dda/`。

- `REPORT.md` — 主报告：0–15 章，覆盖主循环、地图切片、世界生成、AI/任务、宏观系统、数据模型、性能、存档、迁移与架构自测十问 — 17,061 / 62,806
- `SUMMARY.md` — 精炼导航摘要：项目速览、五大精华、Must/Should 清单、避坑、启示与关键源码路径 — 1,304 / 2,995
- `APPENDIX.md` — 详实附录：A 字段表、B 常量表、C 七段算法公式、D 端到端调用链、E 85 条证据锚点索引、F 术语枚举、G 未验证清单、H 跨模块延伸笔记、I 迁移映射表 — 4,609 / 30,958
- `ESSENCE.md` — 18 条精华提炼卡：每条含机制与锚点、设计洞察、可迁移模式/伪代码、边界代价、自研落点 — 5,896 / 20,884
- `READING_LOG.md` — 81 行逐文件精读台账（覆盖 83 个文件，27 个全文精读），附未读文件与原因 — 2,247 / 13,652
- `notes/implemented/architecture/2026-12-17-behavior-tree-oracle-hybrid-ai.md` — 行为树骨架 + 谓词/评分 oracle 表 + 执行器的混合 AI 及其边界 — 1,030 / 2,864
- `notes/implemented/architecture/2026-12-17-dirty-revision-multilevel-cache.md` — 多级脏标记与 generation 版本号驱动的光照/视野/可见性缓存 — 905 / 3,056
- `notes/implemented/architecture/2026-12-17-generic-factory-json-bfs-copy-from.md` — 统一数据工厂、BFS 目录加载顺序与 copy-from 延迟解析的契约与取舍 — 1,173 / 3,881
- `notes/implemented/architecture/2026-12-17-submap-reality-bubble-overmap-streaming.md` — 最值得抄的架构决策：submap—现实气泡—overmap 三层空间切片与流式加载，含备选方案与代价 — 1,314 / 3,735
- `notes/implemented/feature/2026-12-17-activity-actor-interruptible-progress.md` — 可中断长动作的多态 actor、TIME/SPEED 双计费与序列化注册表 — 975 / 3,310
- `notes/implemented/process/2026-12-17-versioned-save-and-data-migration.md` — 版本号存档与 MIGRATION/版本分支/遗留加载器三套迁移路径 — 1,009 / 2,785
- `notes/implemented/testing/2026-12-17-data-consistency-and-test-gates.md` — 启动期一致性检查、未读字段审计、Catch2 测试与模组校验的测试策略 — 995 / 2,340
- `notes/rejected/architecture/2026-12-17-resident-monster-objects-on-overmap.md` — 被否路线：在 overmap 常驻完整怪物对象，因内存与键体积改为 horde_entity 代理 — 590 / 1,455
- `EXTRA_INDEX.md` — 本索引，登记全部交付与额外文档的相对路径、内容摘要与字数 — 424 / 1,736
