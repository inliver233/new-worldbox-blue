# 30-worldbox-llm 额外文档索引（EXTRA_INDEX）

> 主文件：`REPORT.md`（深访报告，§0–§14 + §15 架构自测 + §16 LLM 世界模拟谱系对照）、`SUMMARY.md`（导航摘要）。
> 本索引登记本目录下除主文件外的全部材料（相对路径 — 一句话内容 — 中文字数），便于下游主进程/专题/分册发现与复用。

| 相对路径 | 一句话内容 | 字数（中文字符） |
|---|---|---|
| `ESSENCE.md` | 精华提炼卡：10 条（机制+锚点+设计洞察+可迁移模式/伪代码+边界代价+对自研落点）+ 五大支柱映射表 | 4,937 |
| `APPENDIX.md` | 详实附录 A–H：核心数据结构字段表、常量参数表、7 段算法伪代码、3 条端到端调用链、62 条证据锚点索引、术语/枚举速查、15 项未验证清单、白话解读与施工提示 | 3,357 |
| `READING_LOG.md` | 逐文件精读台账：14 行（覆盖仓库全部 13 个非 .git 文件 + .git 元数据），标注行数、阅读方式、子系统、精华要点与锚点，附未读说明 | 705 |
| `DEEP_DIVE_lineage_28_29_30.md` | 专题展开：30 与 28-cultivation-world-sim / 29-phos 的 LLM 世界模拟谱系对照（三种回答、五种共性模式、四个轻量创新、P0–P2 组合施工路线） | 1,854 |
| `notes/implemented/architecture/2026-12-17-two-level-numeric-state-and-dual-sanitizer.md` | Agent Note（架构）：两层嵌套数值世界态契约与 `extractJSON→sanitizeState→summarizeWarnings` 双端归一管道；含漂移/死参数/全量替换代价 | 1,085 |
| `notes/implemented/feature/2026-12-17-prompt-format-separation-presets-oracle-strength.md` | Agent Note（功能）：内容/格式双 System 消息隔离、创造力=(persona,temperature) 预设、自定义世界提示词、神谕强度 4 档语义化 | 1,201 |
| `notes/implemented/testing/2026-12-17-node-test-parse-and-sanitize-regression.md` | Agent Note（测试）：零 mock、零网络的 `node:test` 52 例回归策略（env 回退连接拒绝探针、隔离契约断言）与未覆盖缺口 | 779 |
| `notes/rejected/architecture/2026-12-17-merge-custom-world-prompt-into-format-contract.md` | Agent Note（被否路线）：把玩家自定义世界提示词合并进格式契约会破坏"用户文本不能放松格式规则"的不变量 | 682 |
| `EXTRA_INDEX.md` | 本索引 | — |

**说明**

- 仓库极小（13 个非 `.git` 文件，手写代码 1,661 行），未拆 `parts/` 分稿，`REPORT.md` 一次成稿。
- `notes/` 下 4 篇 Agent Note（3 implemented + 1 rejected）已通过 `write-notes-like-deepseek` Skill 机械校验（`verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 均为 `ok: 4 note(s)`）。
- 所有材料均只读 `repos/30-worldbox-llm` 源码与文档；28/29 对照取自其 `SUMMARY.md` 报告工件（未访问其他 `repos/<id>` 源码）；未运行仓库代码与 LLM。
