# Agent Note: 把本清单当作 Dwarf Fortress / Tarn Adams 模拟原则的一手资料

Status: rejected — 清单 README 与 resources.json 均无 Tarn Adams、Story Sifting、Metadata-driven RAWs 等条目，归因于此仓库属于编造

## Problem

本项目的任务关注点要求“摘录整理《矮人要塞》Tarn Adams 模拟原则（Metadata-driven RAWs、抽象层级低一层、Story Sifting 等）……按仓库原文”。但 `procgen_links` 仓库只有一个 56 行的 README（`repos/37-procgen-links/README.md:1-56`），内容以世界生成、行星几何、GPU 着色器演示为主。若默认“任务写了就说明仓库里有”，直接写一节“仓库中关于 Tarn Adams 的要点”，就会造出不存在于仓库的原文锚点。

## Proposal

曾拟议的做法：在报告 §5（宏观系统）或专题摘要中，以本仓库 `README.md:33-34` 的 neighborly 与 Village 条目为引子，把任务关注点里的 Tarn Adams 原则（Metadata-driven RAWs、抽象层级、Story Sifting）写成“清单指向的模拟原则”，并给出指向 neighborly/Village README 的锚点，以“覆盖任务点”。

## Alternatives considered

- **另抓 Tarn Adams 一手资料（Bay12 官方博客、GDC 演讲、DF raw 文档）补进报告** — 这是最强备选：本次具备 curl/WebFetch 能力，可把真正的一手原文摘出来，既满足关注点又不编造。但任务书限定“只读源码目录 repos/37-procgen-links……外部抓取以清单条目为最高价值（8–15 篇为准）”；抓取清单之外的 DF 资料会把“清单深访”变成“DF 专题”，并让下游无法区分哪些来自本仓库。最终没选，改为在核查卡 `[推断]` 段落标注补课方向。
- **只用关键词在仓库里搜一遍，命中 0 就一句带过** — 最省事，但检索过程与命中数不会留档，下游无法复核“确实没有”；且漏掉 resources.json 里 3 条仅标题的 DF 演讲（索引 187/188/193，`external/25-procgenspace-resources-json.md:14-17`）。被否，改为单列核查卡 `external/27-dwarf-fortress-tarn-adams-in-repo.md`。

## Risks

本提案被否的原因：`README.md` 对 `dwarf|tarn|sifting|metadata` 的检索命中为 0（`external/27-dwarf-fortress-tarn-adams-in-repo.md:6`）；`resources.json` 308 条中仅 3 条标题含 Dwarf Fortress 的演讲且无摘要文本，无任何 Tarn Adams / Story Sifting / Metadata-driven RAWs 内容（`external/27-dwarf-fortress-tarn-adams-in-repo.md:7-13`）；全部已抓取正文中 DF 仅作为二手灵感来源出现（`external/_extracted/33.md:12`、`external/_extracted/34.md:8`）。若重提此路线，前提是主进程明确把 DF 一手资料作为本项目的补充来源，或在外部单独增设资料来源并在 `EXTRA_INDEX.md` 登记；否则应保持为“缺口 + 需另找一手来源”的结论。
