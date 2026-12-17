# 34-worldbox-multiplayer 额外文档索引（EXTRA_INDEX）

> 相对 `reports/34-worldbox-multiplayer/` 的路径；字数为中文字符数（简体中文正文，不含代码/英文标识符的粗略计数）。主报告 `REPORT.md` 由 `parts/part1.md`–`part4.md` 拼接而成，parts 为过程稿，可忽略或按需单独引用。

- `REPORT.md` — 主报告（0–15 章全量深访，含全模块覆盖表、架构自测十问）— 约 16,000 中文字
- `SUMMARY.md` — 精炼导航摘要（1200–3000 字）— 约 1,640 中文字
- `READING_LOG.md` — 逐文件精读台账（52 行，44 个全文精读 + 分段/检索文件 + 未读清单）— 约 1,600 中文字
- `ESSENCE.md` — 精华提炼卡（12 条主精华 + 工程亮点，每条含机制/洞察/可迁移模式/边界代价/自研落点）— 约 4,600 中文字
- `APPENDIX.md` — 详实附录 A–H（字段表、常量参数表、7 段伪代码、2 条端到端调用链、70 条证据锚点索引、术语枚举速查、未验证清单、一致性不变量）— 约 4,480 中文字
- `notes/implemented/architecture/2026-12-17-king-authoritative-mirror.md` — Agent Note：最值得抄的架构决策——闭源上帝模拟采用单权威主机镜像而非确定性帧同步/服务端重模拟 — 约 1,360 中文字
- `notes/implemented/architecture/2026-12-17-three-tier-change-sync-and-snapshot-cutover.md` — Agent Note：三层事件差分同步 + 快照切换标记/缓冲重放/Epoch 门控 — 约 1,390 中文字
- `notes/implemented/feature/2026-12-17-follower-passive-sim-and-promotion-self-heal.md` — Agent Note：Follower 被动模拟子集、写入口 Prefix 拦截与晋升自愈（`RaiseIdCounters` 等） — 约 1,330 中文字
- `notes/implemented/testing/2026-12-17-two-instance-dev-bridge.md` — Agent Note：DEBUG-only 双开实例 HTTP 控制桥作为联机同步测试基建 — 约 1,320 中文字
- `notes/rejected/architecture/2026-12-17-owner-handoff-without-epoch-carryover.md` — Agent Note（被否/风险路线）：房主离开仅改角色、未继承 Epoch 的交接方案（[推断] 原主换世界后新主广播会被丢弃） — 约 1,010 中文字
- `notes/rejected/architecture/2026-12-17-periodic-full-snapshot-and-full-actor-json.md` — Agent Note（被否/踩坑路线）：周期性全量快照、每秒全量 Actor JSON 与同步 `sub.save()` 基因组 — 约 610 中文字
- `parts/part1.md` — 主报告第 0–3 章过程稿（元信息、架构总览与全模块覆盖表、主循环与时间调度、世界生成与环境模拟）— 约 3,460 中文字
- `parts/part2.md` — 主报告第 4–7 章过程稿（实体/AI、宏观系统、数据模型、架构范式）— 约 3,210 中文字
- `parts/part3.md` — 主报告第 8–11 章过程稿（性能并发、存档/序列化/Mod、表现层与网络、迁移清单）— 约 4,770 中文字
- `parts/part4.md` — 主报告第 12–15 章过程稿（避坑、源码导读、局限、架构自测十问）— 约 4,610 中文字
