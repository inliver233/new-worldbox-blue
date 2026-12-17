# 29-phos 额外文档索引（EXTRA_INDEX）

> 主文件：`REPORT.md`（深访报告，14 章 + §15 架构自测 + §16 阅读核对）、`SUMMARY.md`（导航摘要）。
> 本索引登记本目录下除主文件外的全部材料（相对路径 — 一句话内容 — 中文字数），便于下游主进程/专题/分册发现与复用。

| 相对路径 | 一句话内容 | 字数（中文字符） |
|---|---|---|
| `ESSENCE.md` | 精华提炼卡：14 条（每条含机制+锚点+设计洞察+可迁移模式/伪代码+边界代价+对自研落点）及五大支柱映射表 | 3,987 |
| `APPENDIX.md` | 详实附录 A–H：核心数据结构字段表、常量参数表、6 段算法伪代码、3 条端到端调用链、75 条证据锚点索引、术语/枚举速查、20 项未验证清单、白话解读与施工提示 | 4,574 |
| `READING_LOG.md` | 逐文件精读台账：46 行（46 个文件/文件组），标注行数、阅读方式、覆盖子系统、精华要点与锚点，附未精读说明 | 1,211 |
| `notes/implemented/architecture/2026-12-17-llm-increment-delta-and-double-clamp.md` | Agent Note（架构/最值得抄）：LLM 只输出受钳制的结构化增量，状态修改交给确定性引擎；含真实备选方案与代价上限 | 1,250 |
| `notes/implemented/feature/2026-12-17-deferred-consequences-and-layered-brief-memory.md` | Agent Note（功能）：用 `PendingConsequence` 延迟后果队列与 `nation_brief + dynamic_brief` 两级摘要提供低成本长期记忆 | 1,034 |
| `notes/implemented/process/2026-12-17-offline-world-compiler-and-scenario-contract.md` | Agent Note（流程）：世界内容离线编译成场景 JSON，运行时只加载不生成；记录数据质量实测缺陷与修复方向 | 994 |
| `notes/rejected/architecture/2026-12-17-llm-writes-state-directly-and-unwired-war.md` | Agent Note（被否路线）：禁止让 LLM 直接改状态、禁止"规则先行、入口后补"造成空转（战争系统不可达的警示） | 1,051 |
| `parts/p1.md` | REPORT 分稿 1：§0–§3（元信息、架构总览与端到端链、模拟循环与常量表、世界生成与数据质量） | 4,370 |
| `parts/p2.md` | REPORT 分稿 2：§4–§6（AI 角色/提示词/解析、宏观系统与战争参数表、核心数据模型字段表） | 3,536 |
| `parts/p3.md` | REPORT 分稿 3：§7–§9（架构范式、性能并发、存档/快照/数据驱动/确定性） | 2,424 |
| `parts/p4.md` | REPORT 分稿 4：§10–§14（表现层与 SSE、迁移清单 Must/Should/Nice、避坑表与死代码、导读路径、局限与未验证项） | 4,047 |
| `parts/p5.md` | REPORT 分稿 5：§15 架构自测十问 + 全模块覆盖表（已并入 REPORT §1.6 与 §16） | 2,059 |
| `EXTRA_INDEX.md` | 本索引 | — |

**说明**

- `parts/` 下为合并前的中间分稿（`cat parts/p1.md … p5.md > REPORT.md` 后对 §1.6/§16 做过少量合并修补），保留用于追溯，内容与 `REPORT.md` 基本一致但以 `REPORT.md` 为准。
- `notes/` 下 4 篇 Agent Note 已通过 `write-notes-like-deepseek` Skill 机械校验（`verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 均为 `ok: 4 note(s)`）。
- 所有材料均只读 `repos/29-phos` 源码与文档，未访问其他 `repos/<id>`，未运行仓库代码与 LLM。
