# 16-veloren 额外文档索引（EXTRA_INDEX）

> 除 `REPORT.md` 与 `SUMMARY.md` 外的全部产出，按 `相对路径 — 一句话内容 — 字数` 登记（字数为中文字符数，由脚本 `[\u4e00-\u9fff]` 统计；括号内为文件总字符数）。

- `reports/16-veloren/READING_LOG.md` — 逐文件阅读台账：89 行（42 个核心文件全文精读 13,890 行，其余分段/检索）与未读文件原因 — 2,571 中文字（20,236 总字符）
- `reports/16-veloren/ESSENCE.md` — 20 条精华提炼卡（机制/洞察/可迁移模式/边界/落点，均带锚点） — 5,591 中文字（26,179 总字符）
- `reports/16-veloren/APPENDIX.md` — A–H 详实附录：字段表、常量参数表、6 段伪代码/公式、4 条端到端调用链、132 条证据锚点索引、术语枚举速查、未验证清单、机制速查 — 4,429 中文字（51,794 总字符）
- `reports/16-veloren/notes/implemented/architecture/2026-12-17-rtsim-offscreen-layer.md` — Agent Note（最值得抄的架构决策）：rtsim 离屏世界模拟层 — 894 中文字（3,752 总字符）
- `reports/16-veloren/notes/implemented/architecture/2026-12-17-loaded-simulated-dual-mode.md` — Agent Note：Loaded/Simulated 双模式与区块加载/卸载的提升降级 — 816 中文字（3,221 总字符）
- `reports/16-veloren/notes/implemented/architecture/2026-12-17-staggered-tick-scheduling.md` — Agent Note：错峰跳帧调度（10/32/30/16 分频 + 累计 dt + 并行） — 705 中文字（2,882 总字符）
- `reports/16-veloren/notes/implemented/architecture/2026-12-17-action-combinator-npc-ai.md` — Agent Note：Action 组合子 NPC 行为拼装与对话超时兜底 — 761 中文字（3,101 总字符）
- `reports/16-veloren/notes/implemented/architecture/2026-12-17-versioned-snapshot-and-migrate.md` — Agent Note：rtsim 版本化快照 + 不匹配硬清空 + OnSetup 对账 — 748 中文字（2,665 总字符）
- `reports/16-veloren/notes/implemented/feature/2026-12-17-lange-lerner-site-economy.md` — Agent Note：世界生成期一次性 Lange-Lerner 站点经济 — 801 中文字（2,984 总字符）
- `reports/16-veloren/notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md` — Agent Note（被否路线）：把未加载 NPC 保留为休眠 ECS 实体 — 705 中文字（1,892 总字符）
