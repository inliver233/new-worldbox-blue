# 07-keeperrl 额外文档索引（EXTRA_INDEX）

> 相对路径以 `reports/07-keeperrl/` 为基准；字数为中文字符数（`[\u4e00-\u9fff]` 逐字统计），括号内为文件总字符数。所有文档均只读自 `repos/07-keeperrl`，commit `95d2be4e97db2243210a71918e36a533ad94dcd1`。

## 主文档

- `REPORT.md` — 14+1 章深度调研报告：时间调度、世界生成、AI/任务、宏观系统、数据结构、架构范式、性能、存档/Mod、渲染/网络、迁移清单、避坑、十个架构自测问题 — 15663 字（106721 字符）
- `SUMMARY.md` — 1200–3000 字导航摘要（五大精华/可复用 Top5/避坑 Top3/独特亮点/启示/局限/路径/置信度） — 1349 字（5627 字符）

## 详实附录与精华

- `APPENDIX.md` — 核心数据结构字段表（A/H）、关键常量参数表（B/H.4）、算法伪代码/公式（C）、端到端调用链（D）、证据锚点索引 120 条（E/I）、术语枚举速查（F）、未验证项（G/J） — 4703 字（42521 字符）
- `ESSENCE.md` — 14 条精华提炼卡（机制+锚点+洞察+可迁移模式+边界代价+自研落点）+ 反面精华 3 条 — 3710 字（15553 字符）
- `READING_LOG.md` — 逐文件精读台账（约 70 行：文件/行数/阅读方式/子系统/精华要点/锚点）+ 未读文件与原因 — 1701 字（16690 字符）

## Agent Notes（7 篇，verify=ok）

- `notes/implemented/architecture/2026-12-17-time-queue-two-layer-tick.md` — 时间队列与模型内双层 tick 调度（含 `extraTurn`/暂停余数/20ms 预算/代价上限） — 760 字（3534 字符）
- `notes/implemented/architecture/2026-12-17-utility-ai-task-scheduling.md` — 权重排序的效用行为栈与惰性任务调度（含村庄触发器概率与 `VillageControl` 疏漏） — 912 字（4330 字符）
- `notes/implemented/feature/2026-12-17-pretty-archive-data-modding.md` — 文本 DSL `PrettyArchive` 内容管线与 Mod 叠加（`Def` 宏/`inherit`/`append`/PNG 布局/布局 DSL） — 870 字（3874 字符）
- `notes/implemented/architecture/2026-12-17-retired-dungeons-persistent-world.md` — 退休地牢与持久化世界站点（单机异步 UGC 的冻结/上传/复活/兼容窗口） — 876 字（3560 字符）
- `notes/implemented/architecture/2026-12-17-sparse-tables-sectors-lazy-world.md` — 最值得抄的架构决策：稀疏 Table、版本号脏表与按 `MovementType` 惰性分桶的地图层 — 891 字（3493 字符）
- `notes/implemented/process/2026-12-17-build-time-serialization-guard.md` — 构建期序列化/哈希自检 `check_serial.sh` 与命令行测试入口（含测试腐化） — 686 字（2488 字符）
- `notes/rejected/architecture/2026-12-17-exact-realtime-pathfinding.md` — 被否路线：实时精确 A* 寻路（改误差启发式/15 步反向/15 格裁剪；静态表不可重入风险） — 652 字（1867 字符）

## 中间稿（parts/，与 REPORT.md 同源，留作分章引用）

- `parts/part1.md` — 第 0–2 章：元信息、全模块覆盖表、主循环与时间调度 — 3081 字（17772 字符）
- `parts/part2.md` — 第 3–5 章：世界生成与环境模拟、实体/AI/任务、宏观系统 — 3376 字（24036 字符）
- `parts/part3.md` — 第 6–9 章：数据结构、架构范式、性能/并发/GPU、存档/Mod — 2673 字（22020 字符）
- `parts/part4.md` — 第 10–15 章：表现层/网络、迁移清单、避坑、源码导读、局限、十个架构自测问题 — 4989 字（29664 字符）
- `parts/part5.md` — 第 16–17 章：补充深读（生物属性/成长/装备/身体/晋升/地下城等级；动画/特效/音频/本地化/选项/构建） — 1544 字（13229 字符）
