# 24-alien 额外文档索引（EXTRA_INDEX）

> 主交付物为 `REPORT.md`（0–15 章主报告，20,087 中文字符）与 `SUMMARY.md`（导航摘要）。本索引登记主报告之外的全部文档与附属件的：相对路径 — 一句话内容 — 字数（中文字符数，含正文与表格中的汉字，不含路径/代码标识符；总计一列给出原始字符数）。

| 相对路径 | 一句话内容 | 字数（中文字符） |
| --- | --- | ---: |
| `SUMMARY.md` | 1200–3000 字导航摘要：定位/技术栈、五大精华、可复用 Top 5、避坑 Top 3、独特亮点、对自研启示、局限、关键路径、置信度 | 1,763 |
| `APPENDIX.md` | 附录 A–I：字段表、常量表、伪代码/公式、端到端调用链、≥30 锚点索引、术语与枚举、未验证项、12 条反直觉事实、最小原型蓝图 | 4,988 |
| `ESSENCE.md` | 20 条“精华”卡片：机制+锚点、为什么有效、可迁移模式、边界与代价、自研落点 | 7,871 |
| `READING_LOG.md` | 精读台账：A 段 92 行源码文件表（57 行为全文精读，其余为分段/检索）、B 段内建文档对照、C 段统计与未读清单 | 2,726 |
| `EXTRA_INDEX.md` | 本索引：登记所有额外文档及其字数 | 473 |
| `notes/implemented/architecture/2026-12-17-desc-to-gpu-three-layer-data-model.md` | Agent Note：最值得抄的架构决策——Desc/TO/GPU 三层数据模型与稳定 ID | 910 |
| `notes/implemented/architecture/2026-12-17-pointer-array-heap-gc-compaction.md` | Agent Note：指针数组 + 32B 对齐堆 + 每 tick 指针压缩与整堆 GC | 1,012 |
| `notes/implemented/architecture/2026-12-17-cuda-graph-timestep-caching.md` | Agent Note：固定步长分频 + 按配置键缓存的整步 CUDA Graph | 934 |
| `notes/implemented/architecture/2026-12-17-cuda-vulkan-shared-memory-interop-and-fallback.md` | Agent Note：CUDA–Vulkan 外部内存零拷贝互操作与主机内存回退 | 893 |
| `notes/implemented/feature/2026-12-17-genome-constructor-neural-evolution.md` | Agent Note：基因组图 + 构造器 + 变异/元突变 + 12×16 神经网络演化闭环 | 1,123 |
| `notes/implemented/testing/2026-12-17-gpu-integration-tests-and-parity-guards.md` | Agent Note：GPU 集成测试基座与 CPU/GPU 一致性守卫 | 1,003 |
| `notes/rejected/architecture/2026-12-17-gc-inside-cuda-graph.md` | Agent Note（rejected）：把每 tick GC 同步判定塞进 CUDA Graph 被否 | 639 |
| `parts/part1.md` | REPORT 分卷草稿 1（第 0–4 章 + §1.5 模块覆盖表） | 6,510 |
| `parts/part2.md` | REPORT 分卷草稿 2（第 5–8 章） | 4,539 |
| `parts/part3.md` | REPORT 分卷草稿 3（第 9–14 章） | 5,541 |
| `parts/part4.md` | REPORT 分卷草稿 4（第 15 章：架构自测十问 + §15.11） | 3,497 |

注：`parts/*.md` 是 `REPORT.md` 的分卷源文件，四卷已按顺序拼合为 `REPORT.md`（782 行，中文字符 20,087，0–15 章齐全），保留以便单独审阅与修订；修改正文时以 `REPORT.md` 为准。Agent Notes 已通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 两个校验脚本（均输出 `ok`）。
