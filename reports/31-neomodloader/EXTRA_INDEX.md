# 31-neomodloader 额外文档索引（EXTRA_INDEX）

> 登记本报告目录下除 `REPORT.md`、`SUMMARY.md` 之外的全部额外文档（相对 `reports/31-neomodloader/`）；字数为中文字符数（`[\u4e00-\u9fff]`）统计。主进程/专题聚合可直接复用下列材料。

| 相对路径 | 一句话内容 | 字数（中文字符） |
|---|---|---:|
| `APPENDIX.md` | 详实附录：A 核心数据结构字段表、B 关键常量参数表、C 核心算法伪代码/公式（C1–C7 + H1–H3）、D 端到端调用链、E 证据锚点索引（1–94 + H5 补充 95–110）、F 术语/枚举/布局速查、G 未验证项、H 补充算法/状态迁移/概念对照 | 4809 |
| `ESSENCE.md` | 精华提炼卡 18 条：每条机制+锚点、设计洞察、可迁移模式、适用边界与代价、对自研 WorldBox-like 的落点 | 4596 |
| `READING_LOG.md` | 逐文件精读台账（99 行：94 个 C# 文件 + 文档/构建/资源行），含阅读方式、覆盖子系统、精华要点、关键锚点与未读文件原因 | 2233 |
| `notes/implemented/architecture/2026-12-17-runtime-mod-pipeline-and-enable-plan.md` | Agent Note：两段式运行时编译管线与依赖求解的启用计划（架构决策、备选、后果） | 1298 |
| `notes/implemented/architecture/2026-12-17-most-worth-copying-transactional-enable-plan.md` | Agent Note：本项目最值得抄的架构决策——事务式启用计划 + 分阶段初始化 | 1447 |
| `notes/implemented/architecture/2026-12-17-resource-overlay-and-asset-linking.md` | Agent Note：资源覆盖树与按类型分派的资产链接 | 1211 |
| `notes/implemented/feature/2026-12-17-hotfixable-il-hot-reload.md` | Agent Note：`[Hotfixable]` 方法级 IL 重发射与 MonoMod Detour 热重载及其降级边界 | 1342 |
| `notes/implemented/feature/2026-12-17-workshop-mod-hub-with-disabled-downloads.md` | Agent Note：Mod Hub 的 Workshop 目录、串行下载队列与"新下载默认禁用"安全策略 | 1329 |
| `notes/rejected/architecture/2026-12-17-replace-host-assembly-with-publicized-dll.md` | Agent Note（rejected）：直接替换宿主 Assembly-CSharp 为公共化程序集来开放私有成员——被否路线与踩坑风险 | 888 |
| `parts/part1.md` | REPORT 分稿：§0 元信息/常量表 + §1 架构总览/全模块覆盖表/端到端调用链 + §2 时间调度 + §3 世界生成扩展点（已合并入 REPORT.md，保留以供分章复读） | 约 4331 |
| `parts/part2.md` | REPORT 分稿：§4 实体/资产链接 + §5 宏观资产 + §6 数据结构 + §7 架构范式/补丁清单/状态机 + §8 性能并发（已合并） | 约 3721 |
| `parts/part3.md` | REPORT 分稿：§9 存档/配置/本地化/热重载/Workshop + §10 表现层/UI/输入/音频/网络 + §11 迁移清单 + §12 避坑 + §13 导读 + §14 局限（已合并） | 约 5875 |
| `parts/part4.md` | REPORT 分稿：§15 架构自测：十个必须能回答的问题（逐题带锚点作答）（已合并） | 约 1269 |

## 快速导航

- 先读 `SUMMARY.md`（导航摘要）→ 再读 `REPORT.md`（15,196 中文字，16 章）→ 需要表格/公式/锚点时跳 `APPENDIX.md` → 需要"可施工的精华卡"时读 `ESSENCE.md` → 需要核验读了哪些文件时看 `READING_LOG.md`。
- 6 篇 Agent Note 覆盖 4 个主题：加载管线与启用计划（3 篇架构）、资源与资产覆盖（1 篇）、热重载（1 篇 feature）、Mod Hub 与安全下载（1 篇 feature），另 1 篇 rejected 记录"直接替换宿主程序集"被否路线。
- 机器校验：已运行 `write-notes-like-deepseek` 的 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=reports/31-neomodloader/notes`），输出均为 `ok: 6 note(s) ...`。
- 锚点校验：对 `REPORT.md`/`APPENDIX.md`/`ESSENCE.md`/`READING_LOG.md`/`notes/**` 中全部 `路径:行号` 引用做了存在性与行号范围校验，共 1,041 条，全部通过（0 失败）。
