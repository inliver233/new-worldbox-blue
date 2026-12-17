# Agent Note: 证据卡必须逐句标注抽取行号，且对清单缺口单列“核查卡”而不是补写

Status: implemented

## Problem

链接清单类项目没有源码可引，所有内容都来自清单本身与外部网页。若写报告时只写“Red Blob 认为……”，既无法被下游复核，也容易把记忆里的说法当成网页原文；而任务关注点里的 Dwarf Fortress / Tarn Adams / Metadata-driven RAWs / Story Sifting 等内容在仓库里并不存在，若为了让报告“覆盖任务点”而凭常识补一段，会制造虚假锚点并污染专题汇总。

## Decision

本报告对 27 篇外部资料卡（`external/01-*.md` 至 `27-*.md`）统一采用“证据卡”格式，每张卡固定包含：对应仓库条目（README 行号 + 原始 URL）、抓取状态（HTTP 结果/字节数/抽取字符数/原始文件路径）、核心要点（按原文顺序、每条尾部括号标注 `external/_extracted/NN.md:行号`）、关键公式/参数、可迁移结论、原文摘录（带锚点直接引文）、局限（`external/01-redblob-planet-generation.md:1-38` 为模板化实例）。

对仓库里不存在的关注点，不补写、不转述记忆，而是单列核查卡 `external/27-dwarf-fortress-tarn-adams-in-repo.md`：记录对 `README.md` 与 `resources.json` 的检索词与命中数（`dwarf` 在 resources.json 命中 3 条，`tarn`/`sifting`/`metadata` 命中 0，`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-13`），结论写明“本清单不含任何 Dwarf Fortress 官方/开发者资料，也不含 Tarn Adams 的模拟原则、Metadata-driven RAWs、抽象层级或 Story Sifting 条目”（`external/27-dwarf-fortress-tarn-adams-in-repo.md:16`），只把二手提及（`external/_extracted/33.md:12`、`external/_extracted/34.md:8`）与 resources.json 中 3 条仅存标题的演讲（`external/25-procgenspace-resources-json.md:14-17`）列为“最接近的替代入口”，并标注 `[推断]` 的后续补资料建议（`external/27-dwarf-fortress-tarn-adams-in-repo.md:21`）。

同时，所有不确定项集中登记在 `APPENDIX.md` G 节“未验证项与待核验清单”（如浅克隆仅有 1 个提交、GitHub API 显示上游 10 次提交未看 diff、Shadertoy 未抓到 GLSL），确保读报告的人知道证据边界。

## Alternatives considered

- **按任务关注点补一段“Tarn Adams 模拟原则要点”** — 最强论据是：主进程的任务描述明确提到这些关键词，专题汇总可能正需要一份“仓库中的对应原文”，补上能让报告看起来更完整。被否原因：本仓库 56 行 README 与 308 条 resources.json 中都没有这些内容（`external/27-dwarf-fortress-tarn-adams-in-repo.md:6-13`），补写只能来自模型记忆或仓库外资料，违反“每条关键结论带真实文件/URL 锚点、禁止编造”的红线；因此改为核查卡 + 缺口说明。
- **只在正文里简单提一句“仓库未包含 DF 资料”** — 最强论据是：省篇幅，不单独占一篇卡。被否原因：下游专题/分册检索 `EXTRA_INDEX.md` 时看不到核查结论，可能误以为漏读；单列核查卡并在 `EXTRA_INDEX.md` 登记，才能让“这里确实没有”成为可被引用的结论。
- **用外部抓取来的 DF 资料补缺口** — 最强论据是：本次已有 `curl` 能力，抓 Bay12 官网/GDC 页面即可补全。被否原因：超出本仓库范围，且任务书要求“只写 reports/37-procgen-links/ 下产物；外部抓取以清单最高价值条目为限（8–15 篇）”；若补抓 DF 一手资料，会混淆“清单内容”与“额外补课”，让报告不再是对本仓库的深访。因此仅在核查卡中给出补资料的方向标注为 `[推断]`。

## Consequences

- **收益**：报告中的所有关键数字（如流功率侵蚀 `0.05·water^0.8·slope^2` 在 `external/_extracted/50.md:81`、斐波那契 ε 阶梯表在 `external/_extracted/37.md:154`、板块阈值 -0.75 在 `external/_extracted/39.md:160`）均可一键复核；对清单缺口给出的是可引用结论而不是沉默。
- **代价与已知上限**：证据卡格式要求逐句回填行号，写作成本高于普通摘要；抽取文本的行号依赖 `tools/extract.py` 当前输出，若重新抽取（不同解析器/站点改版）行号会漂移，需要重跑核对。重访信号：若主进程提供 DF 一手资料或允许扩展抓取范围，应把缺口卡升级为正式资料卡；若抽取脚本更新，应同步刷新卡片锚点。
- **可迁移**：任何无源码的“资料合集/清单”类项目均可用“证据卡 + 缺口核查卡 + 未验证清单”三件套，既满足“结论带锚点”，又避免为了让报告完整而编造。
