# 01-ashfolk 额外文档索引（EXTRA_INDEX）

> 口径：本目录所有 Markdown 文档均登记如下。`字数` 主口径为**中文字符数（CJK 汉字）**，括号内给出文件总字符数供参考；行数为 `wc -l` 实测。所有路径相对 `reports/01-ashfolk/`。

| 相对路径 | 一句话内容 | 字数（CJK / 总字符） |
|---|---|---|
| `REPORT.md` | 主报告（§0–§15）：定位与全模块覆盖表、模拟循环与双时间轴、岛屿生成、生态演替、部落社会与科技、两级寻路、神力灾害、存档与指纹、渲染 LOD 与镜像、性能取舍、迁移启示、自述痛点、未验证项、架构自测十问 | 20,871 / 107,344 |
| `SUMMARY.md` | 1200–3000 字导航摘要：五大精华、可复用 Top 5、避坑 Top 3、独特亮点、迁移启示、关键路径与置信度 | 1,376 / 5,833 |
| `APPENDIX.md` | 详实附录：A 字段表（WorldState/WorldSnapshot/VegetationStore/实体/帧/存档/通道/主线程）、B 常量表（时间/生成/火/社会/寻路/神力/渲染/存档）、C 9 段公式伪代码、D 4 条端到端调用链、E 106 条证据锚点索引、F 枚举术语速查、G 未验证项 | 4,098 / 55,613 |
| `ESSENCE.md` | 16 条精华提炼卡（机制+锚点+设计洞察+可迁移模式+边界代价+落点）与精炼对照表 | 5,163 / 17,870 |
| `READING_LOG.md` | 逐文件精读台账：135 条（源码 126 + 文档/配置 9，全文 93、头部/分段+检索 40、仅检索 2）与未读文件及原因 | 3,541 / 22,253 |
| `notes/implemented/architecture/2026-12-17-worker-simulation-contract-with-timestamped-commands.md` | Agent Note（最值得抄的架构决策）：Worker 四方法契约 + 带时间戳命令批 + 双时间轴 + 单在途背压 | 1,058 / 3,445 |
| `notes/implemented/architecture/2026-12-17-typed-array-world-active-sets-and-change-tracking.md` | Agent Note：SoA typed-array 世界、CellSet 活跃集与行/区域脏追踪 + 增量帧 | 969 / 3,790 |
| `notes/implemented/architecture/2026-12-17-two-level-navigation-and-steering.md` | Agent Note：40m 区域图 + 两级 A* + LOS 拉直 + Mover steering 与放弃上限 | 1,233 / 3,930 |
| `notes/implemented/feature/2026-12-17-sparse-save-with-generation-fingerprint.md` | Agent Note：种子重生成 + 稀疏差分存档 + 32 位生成指纹守卫与 LandChangedDialog | 1,167 / 4,957 |
| `notes/implemented/feature/2026-12-17-weighted-work-selection-and-job-state-machine.md` | Agent Note：权重工作选择（WORK_OPTIONS/ERA_WORK_OPTIONS）+ Job 状态机 + 打断分类 + 决策链 | 1,095 / 3,888 |
| `notes/implemented/feature/2026-12-17-climax-hash-succession-and-sliced-surface.md` | Agent Note：每格哈希顶极演替（72 天上限/恢复预算）与地表 32 行切片 + 稳定段跳过 | 1,006 / 3,296 |
| `notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md` | Agent Note（被否路线）：引入 ECS 库重写网格模拟——为何拒绝、真实痛点与渐进替代路线 | 813 / 2,137 |
| `notes/rejected/architecture/2026-12-17-per-version-save-migrations.md` | Agent Note（被否路线）：逐版本存档迁移脚本 vs 名称表 + 缺省值 + 指纹拒绝；长期方案为压缩基础层 | 1,014 / 2,697 |
| `parts/part1.md` | REPORT 中间分稿（§0–§3 + §1.4 全模块覆盖表），已合并入 `REPORT.md`，保留供增量修订 | 4,714 / 29,973 |
| `parts/part2.md` | REPORT 中间分稿（§4–§6），已合并入 `REPORT.md` | 5,963 / 29,264 |
| `parts/part3.md` | REPORT 中间分稿（§7–§10），已合并入 `REPORT.md` | 4,101 / 20,270 |
| `parts/part4.md` | REPORT 中间分稿（§11–§15），已合并入 `REPORT.md` | 6,077 / 27,794 |

## 说明

- Agent Notes 实际篇数为 **8 篇**：6 篇 `implemented`（3 篇 architecture + 3 篇 feature）+ 2 篇 `rejected`（均在 architecture）。
- Agent Notes 目录校验：`AGENT_NOTE_ROOT=reports/01-ashfolk/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 均已通过（见回执）。
- `parts/*.md` 为组装 `REPORT.md` 的中间稿（`cat parts/part1.md parts/part2.md parts/part3.md parts/part4.md > REPORT.md`），内容与 REPORT 一致，不重复计入汇总字数。
