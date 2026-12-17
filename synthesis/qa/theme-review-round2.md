# 专题聚合审校报告（Round 2）：theme-review-round2

> 审校角色：专题审校（第二轮）子进程（QA Reviewer）｜审校日期：2026-12-17｜**审校快照时间：18:53（+08:00）**
> 审校范围：第一轮未逐篇审校的 15 篇专题主报告——`02-ecology-biomes`、`05-simulation-loop-scheduling`、`07-pathfinding-spatial-index`、`08-civilization-politics`、`09-economy-trade-production`、`10-evolution-artificial-life`、`11-performance-parallel-gpu`、`13-data-driven-modding-reverse`、`14-multiplayer-networking`、`15-combat-health-items-building`、`16-social-simulation-narrative`、`17-llm-agent-world-sim`、`18-map-generators-editors`、`19-rendering-ui-god-tools`、`20-engineering-pitfalls-community`；以及其配套附录 `10/15/20 *.appendix.md`、20 篇 Agent Note 与 `synthesis/themes/EXTRA_INDEX.md` 登记情况。
> 依据：`workspace/templates/AGENT_BRIEF_PROJECT.md` §5/§7/§8、`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08、§E I-01）、`synthesis/CONFLICT_PRESCAN.md`（G01–G22、Q1–Q30）、`synthesis/TERMINOLOGY_GLOSSARY.md`（K1 旧词→新词、K2 禁止混用词对）、`synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/qa/theme-review-round1.md`（格式与检查项参照）。
> 只读声明：本轮**未修改任何专题、附录、Note、裁决或蓝图文件**；仅产出本报告与摘要，并向 `synthesis/blueprint/INBOX.md` 追加一条 finding。

---

## 0. 审校方法与快照

| 手段 | 做法 | 覆盖面 |
|---|---|---|
| 结构统计（脚本） | 统计中文字符数（CJK）、行数、`## ` 小节、代码围栏对数、冲突组标题数、执行摘要与一句话结论的 CJK 字数 | 15 篇主报告 + 3 篇附录 |
| 锚点全量解析（脚本） | 正则抽取全部 `project_id:path:line`（含 `:a-b,c-d` 多段行号），按“直连 repos/ → reports/ → web_refs/ → basename 唯一回退”四级解析；校验文件存在、行号区间不越界；统计 `.../` 省略路径、纯数字项目前缀（如 `25:`）、web_refs 短前缀（如 `w06:`） | 15 篇主报告（3,178 次出现、1,901 个唯一锚点、1,306 行锚点表）+ 3 篇附录 |
| 锚点语义抽检（人工） | 每篇主报告在“证据锚点汇总”表中按固定分位抽 8 条（首、尾、四分之一…），回读 `repos/<id>/`（或 `reports/`、`web_refs/`）对应文件行，核对符号名与语义；附录 10/15/20 各抽 4–6 条 | 主报告 120 条 + 附录 14 条 = 134 条 |
| 裁决一致性（人工） | 逐篇读取“分歧、冲突与裁决建议”的裁决句与行动项，对照 A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08、§E I-01；检索 GOAP/JPS/ByCollective/帧同步/rsv/flags bit/NDEBUG/雨影/Tier/L1–L3 等关键词上下文 | 15 篇 + 3 附录 + 20 Note |
| 跨专题核对 | 成对核对同一事实：每格字段注册表、LOD 档位命名与入档、确定性分级、Bevy 版本、性能预算、存档段号、脚本 VM 定位、性能基线文件（prototype-results / PERF_BUDGET） | 15 篇互查，并与 R1 已审 01/03/04/06/12 交叉 |
| Note 与登记 | 运行 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=synthesis/themes/notes`）；核对 `EXTRA_INDEX.md` 是否登记全部 Note 与附录 | 20 篇 Note、EXTRA_INDEX 28 条 |

**快照声明**：本报告所有数字、行号、结论均以 **18:53** 时刻的文件为准。审校期间观察到两处并发更新：① 专题 01 于 18:41 完成 R1-01 修正（`state` 权威、`flags` 去火/冰位、`rsv→state`、`resource` 移出热层）；② `EXTRA_INDEX.md` 于 18:43 补齐至 28 条（R1-05 已关闭）。`CONFLICT_ADJUDICATION.md` 最后更新 18:48、`INBOX.md` 18:49，均晚于全部 15 篇专题成稿（18:11–18:36），因此**各专题正文几乎未引用 A/C/D 裁决编号**（仅 15/17/18/19 零星引用 A-01/A-03 等）；本轮一律按“语义是否一致”核对，而非按“是否引用编号”核对。

---

## 1. 总体结论

**结论：15 篇专题全部通过结构硬门槛（固定 12 个 `## ` 小节含“详实附录索引”、CJK ≥ 8,000、锚点表 ≥ 40 行、代码块 ≥ 5、冲突组 ≥ 4、执行摘要 ≤ 600 字、Note 存在且 verify 双 ok）；锚点语义抽检 134 条失配 0（失配率 0%）。整体达到“可进入 R1 融合”的质量水平，深度与第一轮 5 篇相当，且多篇（05/08/09/10/14/16/19）给出了可直接施工的裁决与数据结构。**

但存在 **1 个 P0、7 个 P1、13 个 P2**（编号 R2-01…R2-21）：

- **P0（必须融合前修正）R2-01**：专题 02 的 `TerrainBaseCell` 结构体与多处正文仍以 `flags` bit2(ICE)/bit4(FIRE) 承载火/冰、无 `state` 字段、保留 `rsv`、`resource` 仍在热层、`flow_dir` 写“8=无下游”，与已裁决 **A-01/D-01** 及 18:41 已修正的专题 01 直接冲突（与 R1-01 同类，属“第二轮仍漏改的同一字段表”）。
- **P1**：07 与 11 的路径预算冲突（PERF_BUDGET GAP-P17：1.0 ms/tick vs planning 0.80 ms 含路径 ≤0.50 ms）；13 的存档“段 20 `mod_data`”与 12 的“段 12 `mods`”不一致；13/20 的“P3 可选 WASM”与 §E I-01“C-lite deferred、不建 crate/不公开 ABI”未对齐；07/11 的“prototype-results.md 尚未产出”已过时且未引 PERF_BUDGET/EV-P（D-10）；17 称 `synthesis/ideas/I-01-scriptable-creature-api/` 为空目录已过时（verdict 已于 18:36 落盘）；19 的 LOD 阈值表/截图基线/2000 实例阈值与蓝图 10 及 art-baseline 冲突待主进程裁决；10 与 15 仍以“视野内/镜头内”作为 AI/战斗 LOD 分档依据，与 **C-03/D-02** 冲突。
- **P2**：05 缺 G14 编号回填、LOD 档位命名与 D-02 不一致；11 复制了含 200,000 抽象乡民的“压力档”（与 DR-05 需澄清）；14/18 一句话结论超 80 字；非规范锚点（省略号/纯数字前缀/web_refs 短前缀）与 10 处行号轻微越界；16 未回填 Q21/Q24/Q25 编号；20 的“Tier 0/1”与测试层 L0–L5 命名冲突；术语小疵（逻辑帧/帧同步/ThinkTree 首现/A-01 误引）；08 的 9 B/格 Field 层未与 A-01/D-01 登记口径对齐；全批未加 DR-04 六档状态戳、未引 evidence-ledger；附录 15/20 锚点采用仓库根相对格式。

### 1.1 总览表（18:53 快照）

| 专题 | CJK 字数 | 行数 | 锚点（出现/唯一） | 锚点表行 | 代码块 | 冲突组 | 执行摘要 CJK | 一句话结论 CJK | 固定小节 | 评级 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| 02 ecology-biomes | 17,245 | 617 | 188 / 106 | 83 | 9 | 7 | 434 | 78 | 齐（+1 扩展节） | **A-**（含 P0 必修 R2-01） |
| 05 simulation-loop | 10,365 | 662 | 199 / 160 | 114 | 9 | 10 | 451 | 72 | 齐 | **A-** |
| 07 pathfinding | 16,337 | 662 | 170 / 134 | 46 | 11 | 8 | 490 | 49 | 齐 | **A-** |
| 08 civilization-politics | 18,502 | 800 | 230 / 123 | 97 | 11 | 8 | 284 | 53 | 齐 | **A** |
| 09 economy-trade | 11,544 | 533 | 163 / 97 | 85 | 10 | 8 | 370 | 52 | 齐 | **A** |
| 10 evolution-alife | 13,793 | 726 | 220 / 130 | 92 | 10 | 7 | 438 | 75 | 齐 | **A-** |
| 11 performance-gpu | 16,643 | 625 | 224 / 103 | 78 | 7 | 8 | 361 | 53 | 齐 | **A-** |
| 13 data-driven-modding | 17,019 | 717 | 258 / 169 | 106 | 8 | 6 | 254 | 59 | 齐 | **A-** |
| 14 multiplayer | 10,412 | 625 | 198 / 120 | 86 | 10 | 10 | 455 | **101 ⚠** | 齐 | **A-** |
| 15 combat-health | 17,565 | 768 | 269 / 108 | 64 | 9 | 10 | 352 | 78 | 齐 | **A** |
| 16 social-narrative | 12,557 | 694 | 239 / 152 | 104 | 8 | 8 | 439 | 76 | 齐 | **A-** |
| 17 llm-agent | 17,525 | 773 | 243 / 135 | 94 | 11 | 7 | 343 | 60 | 齐 | **A-** |
| 18 map-generators | 14,849 | 632 | 238 / 188 | 101 | 9 | 6 | 407 | **117 ⚠** | 齐 | **A-** |
| 19 rendering-ui-godtools | 15,989 | 693 | 122 / 76 | 69 | 8 | 10 | 246 | 37 | 齐 | **A** |
| 20 engineering-pitfalls | 18,373 | 752 | 217 / 100 | 87 | 9 | 9 | 357 | 75 | 齐 | **A-** |
| **合计/均值** | **228,718** | 10,979 | 3,178 / 1,901 | 1,306 | 139 | 126 | — | — | 15/15 齐 | A×5、A-×10、B×0 |

**附录与 Note**：

| 文件 | CJK | 行数 | 锚点 | 结构 | 登记 | 评级 |
|---|---:|---:|---|---|---|---|
| 10-evolution-artificial-life.appendix.md | 2,024 | 139 | 30 条（表 A）+ 30 行锚点 | A–E 五节：补充锚点 30 条、Miche 压力全表、稳定性/单位清单、Auto-Evo-lite 规格、迁移清单 | 已登记 | A |
| 15-combat-health-items-building.appendix.md | 2,443 | 331 | 70 唯一 / 82 次 | A–E 五节：RON Schema 草案、LOD 预算表、逐项目参数与反例、锚点回读记录、待补清单 | 已登记 | A |
| 20-engineering-pitfalls-community.appendix.md | 4,077 | 189 | 49 条回读记录（`id/path:line` 格式） | A–E 五节：43 份 SUMMARY 避坑摘录、锚点回读记录、红宝书补充 49–60、CI/门禁表、22 份 REPORT 回查 | 已登记 | A |
| 20 篇 Agent Note | — | — | — | 第 1 行 `# Agent Note:`、第 3 行 `Status: implemented`、必备 Problem/Decision/Alternatives considered/Consequences 齐备 | 全部登记 | 通过 |

---

## 2. 结构与门槛检查（逐篇）

### 2.1 固定小节与硬指标

15 篇主报告均具备任务书要求的 11 个固定小节（一句话结论、执行摘要 ≤600 字、证据地图、共识与最佳实践、分歧冲突与裁决建议、算法与数据结构速查、选型决策树/矩阵、避坑清单、行动项 Must/Should/Nice、证据锚点汇总、覆盖缺口与置信度）以及 `## 详实附录索引`。专题 02 额外增加 `## 对《新世界盒》生态设计的融合修订（04 章草案）` 一节，属任务书“无上限原则”允许的加厚；其余 14 篇为 12 节标准结构。

| 指标 | 要求 | 15 篇结果 | 判定 |
|---|---|---|---|
| 中文字数 | ≥8,000 | 最低 05=10,365；最高 08=18,502；合计 228,718 | 全部 ✓ |
| 执行摘要 | ≤600 字 | 最高 07=490；最低 19=246 | 全部 ✓ |
| 一句话结论 | ≤80 字 | **14=101、18=117 超标**；其余 37–78 | 13/15 ✓（R2-12） |
| 锚点汇总 | ≥40 条 | 最低 07=46 行；最高 05=114 行；合计 1,306 行 | 全部 ✓ |
| 伪代码/公式 | ≥5 段 | 最低 11=7；最高 07/08/17=11 | 全部 ✓ |
| 冲突组 | ≥4 | 最低 13/18=6；最高 05/14/15/19=10 | 全部 ✓ |
| 附录 | 可选、需登记 | 10/15/20 有附录且已登记；其余 12 篇无附录（Note 已登记） | 合规 |
| Agent Note | 存在 + verify ok | 20 篇双脚本 `ok: 20 note(s) tree and relative links verified` / `ok: 20 note(s) verified` | 全部 ✓ |

**冲突组编号口径说明**：06/12 用 K1–K7、D12-01…D12-09，13 用 F1–F6，14 用 K1–K10，17 用 K17-1…K17-7，19 用 G13/G05 + 新分歧 1–8；均属专题内部编号，不与预扫描 G 组混淆，处理得当。

### 2.2 对 `CONFLICT_PRESCAN.md` 分派 G 组的回应

| G 组（主责专题） | 分派 | 目标专题回应位置 | 核验状态 | 结论 |
|---|---|---|---|---|
| G02、G10、G14 → T05 | 05 主责 | 冲突 05-1（G02）、05-3（G10）、05-2（LOD，联动 GAP-08）、05-8（G16） | 05-1/05-3 已核验 | **G14 编号未回填**（05 仅出现 G02/G10/G16，R2-09） |
| G08 → T07 | 07 主责 | 冲突 1–7 + 附加“二手报告与源码常量冲突” | 已核验（含 Mindustry 8 ms/60 Hz 纠偏） | 合规 |
| G17 → T09 | 09 主责 | 冲突 1（G17），另回应 G02/G10/G12/G14，核验 Q10/Q11 | 已核验（Q11 升为已核验） | 合规 |
| G18 → T10 | 10 主责 | 冲突 1（G18）、2（G05/G16）、3（G14）、4（G10）、5（Q4）、6、7（术语缺口） | 已核验；24-alien 15 vs 14 cell types 已澄清 | 合规 |
| G16 → T11 | 11 主责 | 冲突 1（G16）、2（G14）、3（G05/G15）、4（G01/G04）、5–8 新冲突；核验 Q2/Q12/Q13/Q20/Q30 | 已核验 | 合规 |
| G09、G21 → T13 | 13 主责 | F1（G09）、F2（G21）、F3（G20）、F4–F6 新冲突；回填 Q22/Q25/Q26/Q27 | 已核验 | 合规 |
| G03 → T14 | 14 主责 | K1（G03）、K2–K7 新发现、K8 回查 Q7/Q8/Q23、K9（G01/G04/G16）、K10（G12） | 已核验（Q7 Mindustry 非锁步） | 合规 |
| G19 → T16 | 16 主责 | 冲突 1（G19 主）、2（G19/T103）、3（G10）、5（G07/G19） | 已核验 | 合规；但 Q21/Q24/Q25 未回填编号（R2-15） |
| G11 → T17 | 17 主责 | K17-1（G11）…K17-7；核验 Q15/Q16/Q17 | 已核验 | 合规 |
| G13 → T19 | 19 主责 | G13、G05 + 新分歧 1–8 + Q20 回应 | 已核验 | 合规 |
| G22 → T20 | 20 主责 | 冲突 1（G22）、2（G21）、3（G09）、4（G12/G20）、5（G14/G16）；回应 Q11/Q15/Q17/Q19/Q22/Q23/Q26/Q29 | 已核验 | 合规 |
| 联动：G18/G02/G10/G14/G06/G12 → T02；G10/G02/G17/G19 → T08；G06 → T18；G07/G10/G21 → T15 | 联动 | 02 表 L181–189（G18/G02/G10/G14/G06/G12/Q4/Q5/Q6/Q14/Q18）；08 冲突 1–8 与 Q01/Q03/Q05/Q22；18 冲突 1（G06，含 Q14/Q30）；15 回应 G07/G10/G14/G17/G21 | 已核验 | 合规 |

**未发现“主责 G 组未回应”的情况**；唯一缺口是 05 未显式标注 G14（内容已覆盖：05-2 的 LOD/分频与 05-6 的时间原语、05-8 的并行预算）。

### 2.3 Agent Note 与 EXTRA_INDEX

- 18:53 时点 `synthesis/themes/notes/implemented/architecture/` 下共 20 篇专题 Note；两条 verify 脚本均输出 `ok`（20/20）。15 篇目标 Note 的文件头三行、必备节齐全，`## Decision` 首段与各自主报告的“一句话结论/裁决”逐篇比对一致（如 02 首选“数据表群系 + 功能型植被 + 顶极演替 + NPP 承载力 + 默认不跑 Auto-Evo”；05 首选“固定步长分层时间轴 + 分频注册表 + 时间轮”；14 首选“主机排序确定性锁步 + 快照 cut-over + Epoch 门控”；19 首选“模拟零依赖 + Bevy 0.20.1 + 自研像素相机/分块瓦片/单 pass 光照”）。
- `EXTRA_INDEX.md` 已于 18:43 补齐至 28 条：20 篇 Note 全部登记，附录 01/04/10/12/15/20 共 6 条全部登记；R1-05 关闭。另注意到 19 主报告与 13 主报告也被登记为“额外文档”（无害，不扣分）。

---

## 3. 锚点抽检

### 3.1 全量解析结果（15 篇主报告）

- 文件存在性：**100%**（直连或 basename 唯一回退后均可解析到 `repos/`、`reports/` 或 `web_refs/` 下真实文件）；未发现指向不存在文件或虚构路径的锚点。
- 锚点表行数：15 篇均 ≥40（07=46 最低）。
- **行号轻微越界（10 个唯一锚点，均为文件末尾 1–7 行超出，语义仍在文件内）**：
  - 02：`16-veloren:rtsim/src/rule/replenish_resources.rs:11-52`（文件 45 行；已核实 `REPLENISH_TIME=60*60`、`REPLENISH_PER_TICK=8192` 在 5–15 行，内容成立）；`01-ashfolk:src/simulation/society/jobs/chop-job.ts:13-21,46-87`（文件 81 行；`removePlant`/`learn` 在约 76–77 行，内容成立）。
  - 05：`07-keeperrl:time_queue.cpp:195-232`（文件 231 行；`ExtendedTime::operator<` 在 229–231 行）。
  - 16：`18-cataclysm-dda:src/horde_entity.h:15-50`（47 行）；`08-dwarfcorp:DwarfCorp/Components/AI/DwarfAI.cs:605-625`（624 行）；`27-neighborly:src/neighborly/life_event.py:440-475`（473 行）；`27-neighborly:src/neighborly/simulation.py:511-548`（546 行）；`30-worldbox-llm:REPORT.md:381-396`（395 行）。
  - 18：`19-citybound:modding/architecture_rules.yaml:140-150`（148 行）；另 `26-worldengine:imex/__init__.py:52-167` 缺少 `worldengine/` 子目录（正确路径 `worldengine/imex/__init__.py`，167 行，已在锚点表第 32 条写对）。
  - 19：`25-fantasy-map-generator:src/renderers/performance.ts:8-12,56-64`（61 行；`applyPerformanceSettings` 在 53–61 行）。
- **非规范锚点（R1-06 同类，P2，R2-13）**：
  - `.../` 省略路径（29 个唯一）：07=9、11=13、14=6、20=1；均能按 basename 唯一回退，内容真实。
  - 纯数字项目前缀（119 个唯一，如 `25:src/...`、`18:src/...`、`28:event_storage.py`）：13=47、18=64、08=4、20=3、02=1；均可映射到唯一 `NN-*` 项目。
  - web_refs 短前缀（11 个唯一，如 `w06:Mod进阶教程2-...`）：08=3、13=7、16=1；`web_refs/` 下存在对应文件。
  - 结论：非规范路径不影响真实性，但脚本无法零歧义解析，建议 R1 融合时按 basename 唯一匹配回填为完整 `project_id:path:line`。

### 3.2 语义抽检（主报告 120 条 + 附录 14 条，共 134 条）

**结果：134/134 通过——文件存在、行号在范围内（或仅末尾轻微越界）、所引符号/语义与报告陈述一致；语义失配 0 条，失配率 0%。** 逐篇明细见附录 A。抽检中值得记录的核验点：

- 02：`04-songs-of-foss:sote/game/ecology/plant-simulation.lua:190-232` 确为 `shrub_base_growth = 30000` 及乘子；`25-fantasy-map-generator:src/model/physical/biomes-generator.ts:150-156` 确为 `biomesMatrix`；`23-thrive:src/auto-evo/AutoEvoRun.cs:78-88` 为 `GatheringInfo` 阶段枚举；`14-space-station-14:.../AtmosphereSystem.Processing.cs:620` 为 `UpdateProcessing`（3 ms 预算 + 游标）；`01-ashfolk:.../chop-job.ts:13-21` 为 `AXE_REACH/SEARCH_RADIUS/KNOWLEDGE_PER_TREE`。
- 05：`01-ashfolk:src/simulation/simulation.ts:622` 为 `step()`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356` 为 `interval_part`；`13-widelands:src/commands/cmd_queue.h:28` 为 `kCommandQueueBucketSize = 65536`；`20-powder-toy:src/simulation/Simulation.cpp:2292` 为 `UpdateParticles`。
- 07：`06-rim-rs:crates/rimworld_sim/src/region.rs:22` 为 `REGION_SIZE = 12`；`08-dwarfcorp:.../AStarPlanner.cs:343` 为 `fScore.Enqueue(...)`；`14-space-station-14:.../PathfindingSystem.cs:71` 为 `PathTime = 3ms`；`20-powder-toy:src/SimulationConfig.h:11` 为 `CELL = 4`；`24-alien:.../ObjectGrid.cuh:62-63` 为 `atomicCAS` 槽位探测。
- 08：`03-worlds:.../CellGroup.cs:2265` 为 `CalculateNextUpdateDate`；`25-fantasy-map-generator:.../states-generator.ts:456` 为 `expandStates`；`33-zhulu-rebuild:.../DeterministicRandom.cs:16` 为 `Roll01`；`16-veloren:rtsim/src/data/sentiment.rs:99` 为 `Sentiment` 结构；`04-songs-of-foss:.../world.lua:137` 为 `set_settled_province`。
- 09：`17-project-alice:src/economy/price.hpp:59-88` 为 `namespace commodity`；`economy_production.cpp:2040` 为 `gradient_to_employment_change`；`13-widelands:src/economy/request.cc:282` 为 `Request::get_priority`；`07-keeperrl:workshops.cpp:53` 为 `updateState`；`04-songs-of-foss:sote/main.lua:97-99` 为 `PRICE_SIGNAL_*` 常量。
- 10：`23-thrive:.../AutoEvoRun.cs:336` 为 `CalculateAndApplyFinalExternalEffectSizes`；`CalculatePopulation.cs:67-69` 为 `// TODO: allow passing in a random seed` + `new XoShiRo256starstar()`；`05-stella-dei:src/simulation/planet.zig:820-822` 为温室近似公式；`22-sands-of-rust:src/rules.rs:14` 为 `with_symmetry`；`23-thrive:simulation_parameters/Constants.cs:1690` 为 `AUTO_EVO_SINGLE_STEP_WARNING_TIME = 0.4f`。
- 11：`20-powder-toy:.../Simulation.cpp:1995` 为 `Parts::Alloc`；`24-alien:.../Entities.cuh:874` 为 `static_assert(sizeof(LightObject) == 40)`；`12-mindustry:.../Pathfinder.java:288` 为 `thread = new Thread(...)`；`18-cataclysm-dda:src/level_cache.h:135` 为 `sight_revision`；`21-sandspiel:crate/src/lib.rs:31` 为 `struct Cell`；`08-dwarfcorp:.../VoxelData.cs:12` 为 `VoxelData`。
- 13：`18-cataclysm-dda:src/mod_manager.cpp:185-210` 含 `mod_dependency_map` 与 `tree->init(mod_dependency_map)`；`10-project-porcupine:.../BuildableComponent.cs:304` 为 `FindComponentsInAssembly`；`12-mindustry:.../DataPatcher.java:31` 为“current implementation is awful…proof of concept”注释；`35-dfhack:library/Core.cpp:1662` 为 `CoreWakeup.wait` 让路点；`16-veloren:REPORT.md:390` 为 §9.3 Mod/插件。
- 14：`12-mindustry:.../NetServer.java:1130` 为 `writeStateSnapshot`；`13-widelands:src/logic/game.h:67-107` 为 `enum SyncEntry`；`16-veloren:.../interpolation.rs:11` 为 `InterpBuffer` 4 槽；`34-worldbox-multiplayer:.../MirrorManager.cs:2310` 为 `extra_long_poll` 注释；`01-ashfolk:docs/plan.md:126` 为 `## Determinism`；`20-powder-toy:src/common/tpt-rand.cpp:12` 为 `RNG::next`。
- 15：`14-space-station-14:.../DamageSpecifier.cs:126` 为 `ApplyModifierSet`；`18-cataclysm-dda:src/character_body.cpp:418` 为 `update_bodytemp`；`18-cataclysm-dda:src/item_pocket.h:37` 为 `class item_pocket`；`08-dwarfcorp:.../Weapon.cs:14` 为 `class Weapon`；`06-rim-rs:.../combat.rs:167` 为 `dodge_chance`；`09-goblin-camp:.../Construction.cpp:983` 为 `Construction::Damage`；`36-df-structures:df.personality.xml:1411` 为 `focus_level` 0..400。
- 16：`27-neighborly:src/neighborly/life_event.py:440-475` 为 `considerations` 尾部与 `LifeEventHistory`；`simulation.py:511` 为 `def step`；`28-cultivation-world-sim:.../close_relation_event_service.py:16` 为亲密权重 90/70；`14-space-station-14:.../HTNSystem.cs:20` 为依赖注入段；`06-rim-rs:crates/rimworld_sim/src/hash.rs:8` 为 `hash_combine_int`。
- 17：`28-cultivation-world-sim:.../param_options.py:11` 为 `MAX_PARAM_OPTIONS = 20`；`test_mode_fallbacks.py:41` 为 `resolve_test_mode_task`；`30-worldbox-llm:server.js:12` 为 `SHARED_CONSTRAINTS`；`33-zhulu-rebuild:.../LlmEmperorService.cs:16` 为 `TimeoutSeconds = 30` 等；`32-worldbox-mcp:.../MessageBus.cs:20` 为 `MessageBus`；`19-citybound:cb_browser_ui/src/lib.rs:66` 为 `kay::ActorSystem::new`。
- 18：`25-fantasy-map-generator:src/model/pipeline.ts:13` 为 `class Pipeline`；`burgs-generator.ts:106` 为 `generateCapitals`；`26-worldengine:.../basic.py:47` 为 `find_threshold_f`；`05-stella-dei:src/simulation/planet.zig:182` 为 `DisplayMode` 枚举；`13-widelands:src/editor/map_generator.cc:255` 为 `generate_random_value_map`；`08-dwarfcorp:.../OverworldMap.cs:10` 为 `heightNoise` 参数。
- 19：`06-rim-rs:.../main.rs:116` 为 `Time::<Fixed>::from_hz`；`12-mindustry:.../FloorRenderer.java:35` 为 `attributes`/`chunksize = 30`；`05-stella-dei:src/states/play.zig:986` 为 “Reload shaders” 按钮；`10-project-porcupine:.../OverlayMap.cs:464` 为 `GenerateTexture`；`32-worldbox-mcp:.../MainThreadDispatcher.cs:42` 为 `ConcurrentQueue`；`30-worldbox-llm:server.js:228` 为 `sanitizeState`；`26-worldengine:.../drawing_functions.py:60` 为 `_find_mountains_mask`。
- 20：`13-widelands:src/ui/basic/panel.cc:427` 为“overbroad locking”TODO；`23-thrive:doc/testing.md:12` 为双测试栈；`08-dwarfcorp:.../WorldTime.cs:64` 为 `Update`；`33-zhulu-rebuild:.../DegenerateCityGuardPatch.cs:9` 为 v3 事故注释；`04-songs-of-foss:.../libsote.lua:125` 为 `init_mem_reserve` 固定地址 `0x8000000000`；`20-powder-toy:.../SnapshotDelta.cpp:5` 为双向差分注释；`03-worlds:.../World.cs:2272` 为 `AddEventMessage`。
- 附录抽检：10 附录 `23-thrive:.../AutoEvoRun.cs:449-503`（`GatherInfo`）、`ModifyExistingSpecies.cs:735`（`MutationSorter`）、`24-alien:.../SimulationCudaFacade.cu:545`（`initSettingsPreviewData`）、`04-songs-of-foss:.../utils.lua:124`（`get_tile_lerp_factors`）均吻合；15 附录 `14-space-station-14:.../DamageSpecifier.cs:26`（`DamageDict`）、`18-cataclysm-dda:src/weather.h:32`（`BODYTEMP_FREEZING`）、`09-goblin-camp:Source/Entity/NPC.cpp:2363`（`NPC::Damage`）均吻合；20 附录抽查 6 条仓库根相对锚点（`13-widelands/src/commands/cmd_queue.h:28`、`14-space-station-14/Content.YAMLLinter/Program.cs:81`、`23-thrive/doc/testing.md:12`、`07-keeperrl/check_serial.sh:1`、`18-cataclysm-dda/src/flexbuffer_json.cpp:249`、`36-df-structures/tools/generate-type-size-comment.py:18`）均吻合。

**结论：无虚构/失配锚点。** 问题锚点清单为“0 条语义失配”，仅存在 R2-13（非规范路径）与 R2-14（10 处末尾轻微越界 + 18 的 `imex` 路径缺子目录）两类卫生问题。

---

## 4. 裁决一致性检查

> 说明：`CONFLICT_ADJUDICATION.md` 最后更新 18:48，晚于全部专题成稿；下表按“专题正文语义是否与裁决一致”判定，不要求正文引用编号。另：各专题几乎均未使用 DR-04 六档状态戳（仅 07 有 `[设计]`、13 有 `[设计估算]`、19 有 1 处 `[待验证]` 等），这与 R1 对 01/03/04/06/12 的观察一致，属专题阶段惯例，写入蓝图时必须补戳（R2-19）。

### 4.1 与 A/C/D/DR/§E 的逐项核对

| 裁决 | 涉及目标专题 | 核对结果 |
|---|---|---|
| **A-01 / D-01** 16 B 热层、`state` 火/冰唯一权威、`flags` 去火/冰位、`rsv→state`、`flow_dir` 低 5 位等级（level=0 无下游）、`resource` 不在热层、`grazed/recover` 入 EcoDynamic、`shadow` 派生 | 02（来源）、08、10、13、15、18、19 | **02 冲突（P0，R2-01）**：§算法 §0 `TerrainBaseCell` 写 `flags: u8 // bit2 ICE, bit4 FIRE`、无 `state` 字段、`rsv: u8 // 唯一预留槽`、`resource: u8` 在热层、`flow_dir // 0..=7 下游索引，8=无`；正文 L117 写“火/冰的「有无」优先复用 `flags` 位”，L297 写 `flags.FIRE/ICE`，L370 写 `state=焦土`（与 flags 混用）。**其余 14 篇未重写 16 B 字段表**：08 的 `Field`（9 B/格）是独立派生层但“与 16 B/格预算共用，需登记”（R2-18）；11 引用“每格 16 B 基础预算冻结”（✓）；19 引用“稀疏元素覆盖层 4 B/格”（✓）。 |
| **A-02** 稀疏元素覆盖层（4 B/格、活跃 32×32 块、`wb_world::elem`、三接口、GPU 仅视觉） | 10、11、15、19 | 一致：10 冲突 2“CPU 权威、GPU 仅视觉物理层/离线大场”；11 冲突 3/8 与 M7“GPU 只做渲染批处理/视觉粒子”；19 G05“元素层 CPU 权威、GPU 只做视觉层”；15 L223 明确“烟/毒气不建气体分压”，仅 `exposure: u8` 放元素层或状态效果（措辞需与 03 的 `ElemCell` 4 B 布局对齐，见 R2-17）。 |
| **A-03** `p = v(m/s)/40` 概率门/冷却 | 02、10、15、18、19 | 未发现“每 tick 扩散一格”写法；02/10 引用专题 03 已裁决口径；15 用 60 tick 累积暴露；18/19 在 M 项引用“每 tick 扩散必须附换算”。无冲突。 |
| **C-01** 个体 AI 分层（可见 ≤~2,000 效用+Job+阶段枚举+分桶 driver+预留；宏观人生事件补冷却/互斥/候选索引/`parent_event_id`；HTN 仅关键个体 4 ms/≤128；行为树仅局部；GOAP 零实现；有界匹配 ≤20；先匹配后移除；预留按 `(owner, job_id)` 释放） | 05、08、09、11、15、16、17、20 | 一致：08 冲突 1“2000 具名 + 2 万抽象乡民，均为有 ID 的 SoA 条目”；09 冲突 6“Top-K 候选 ≤20–32 + 贪心派单 + 预留，小规模可选匈牙利”；15 L250“战斗决策用 KeeperRL 效用/评分，不用 HTN/行为树，将领不用 GOAP”；11 引用 C-01 分层；16 L0/L1/L2 LOD 与人生事件；20 坑 12“预留先删后判”反例。未发现把 GOAP 写成已有实现（全批仅 15 出现 1 次 GOAP，语义为“不用 GOAP”）。 |
| **C-02** 术语纠偏（`07-keeperrl` ByCollective 固定优先级瀑布、效用≠GOAP；Context Steering 局部避障≠影响图；`06-rim-rs` ThinkTree 只读选择树） | 07、13、15、16、17、19 | 一致：07 冲突 7/覆盖缺口“影响图不进寻路代价；项目群无完整影响图实现（低置信设计建议）”；07 覆盖缺口 3“JPS 零实现、D* Lite 零实现，42 份材料无实现”；13/16 使用 ThinkTree 原名（首现未写“思考树（ThinkTree）”，R2-17）；全批无 ByCollective 误称。 |
| **C-03 / D-02** LOD 由持久模拟状态分区决定、不得由相机决定；回放锁定同档位；派生种子 + 累计 dt；确定性 L1/L2/L3；积分补结须等价测试 | 05、07、08、10、11、12、14、15、16、19 | **10 与 15 冲突（P1，R2-08）**：10 L40/L430 称 06 相机 LOD 为“逻辑 LOD 与关注度分频的简洁实现”，M7 L550 写“实体 AI 按关注度分频（视野内 1–5 tick、视野外 15 tick）”并引 `camera.rs:84-90`；15 L188“近景（镜头内、玩家点选、≤200 战斗单位）：LOD2 个体实时”、L539“仅镜头内/英雄 LOD2/3”。两者均以镜头/视野作分档依据，违背 C-03/D-02。16 L127 明确“相机 LOD 不得改变结果”，但其 L0“在场具名”措辞需澄清（R2-08 备注）。05 完全一致（“规则 LOD 只能由持久模拟状态决定……禁止渲染相机”）；07/11/14 一致。 |
| **C-04 / D-09** I-01 脚本五条硬约束；`wb_script` 只依赖 `wb_core+wb_api`；只读 Observation→白名单 Intent；VM 选型只做离线评估 | 13、17、20 | **13/20 需对齐（P1，R2-04）**：13 F1③“脚本 = P3 可选 WASM（WIT host imports、fuel、内存上限、禁 WASI fs/net/env）”、20 NICE-4“可选 WASM 脚本沙箱”未引 §E I-01；§E 已裁：B（数据 DSL + Mod overlay + 类型/文档级端口预留）**adopted**，C-lite（可选沙箱脚本 `wb_script`）**deferred**（不建 crate、不公开 ABI，列重访触发条件），D deferred。13 的“闭集 ActionSpec 规则 DSL + 加载期编译”与 B 一致，问题仅在 ③ 的表述需标“deferred/重访触发条件”。17 一致（LLM 仅提案、规则独享写权、录制回放、预算熔断，与 C-04 的 LLM 条款一致）。 |
| **D-03** 内核显式 SoA + 世代槽位 + u64 ID + 固定阶段 + 定向事件；ECS 仅 `wb_app`；`wb_api` 纯类型；Bevy 0.20.1（或锁 `=0.18.1`）+ 自研像素相机/分块瓦片/单 pass 光照；`bevy_ui` + `egui` 调试；工作线程不建 GPU 资源；`PowerOp` 命令化 | 11、14、18、19 | 一致：11 冲突 4/8“场层分块 SoA + 实体层分域列式表 + 视图层 Bevy ECS，不在渲染节点存玩法状态”；19 新分歧 1“推荐新项目 0.20.1（或已动工精确锁 =0.18.1）”、新分歧 2“HUD 用 bevy_ui、egui 只进 debug”、新分歧 5“PowerOp 命令化”；14 K9“网络层只交换命令/快照，不把 Actor/ECS 语义带入协议”。18 无版本表述，仅“Rust + Bevy”。 |
| **D-04** P0–P1 单机确定性；P2 主机排序确定性合作锁步（`commit_tick = host_tick + D`，D=2）+ `wb_save` 快照 cut-over + 缓冲重放 + Epoch 门控（独立 lane、48 KiB、50,000、120 s）；状态同步仅备选/观战；不做 P2P/预测回滚；Mindustry 非锁步 | 14（来源）、05、20 | 一致：14 冲突 K1 裁决同 D-04；参数表 L331 `snapshot_chunk_bytes=49152`、`snapshot_chunks_per_tick=2`、`snapshot_buffer_max=50000`、`snapshot_timeout_s=120`、`command_delay_ticks=2`；K8 已核验 Q7“Mindustry 是状态同步，不是锁步”。20 坑 35 与 14 一致。 |
| **D-05** 经济 T0→T3：库存池+配方+最低库存派单（40 tick、`floor/target/ceiling/custody`）→ T1 聚落 `Market`（16 商品定长 `GoodMap`）+ Q12 定点供需反馈价（alice speed 0.02、smoothing 0.0075、置信度 +1/365、期望/实际双概率）→ T2 Coin 普通商品+价差商队 → T3 税—国库—稳定度；不做一般均衡；运行期必须 tick；Alice NDEBUG 修正 | 09（来源）、05、08、15、16 | 一致：09 冲突 1 裁决同 D-05；§算法 `GoodMap<T>([T; GOOD_COUNT])`、`Market { goods: GoodMap<MarketGood>, labor: [LaborBand; 5] }`、Q12 定点、`SPEED=0.02/SMOOTH=0.0075`、每 40 tick 一次；冲突 8 专门纠正 NDEBUG（release 730 步/debug 2 步，`economy.cpp:1058-1062`）；05 冲突 05-9“运行期宏观层必须在线可 tick”。 |
| **D-06** 8×8 空间桶 CSR + 位图 + 占用表；四叉树/BVH 仅物理宽相位；同模拟线程跨 tick 分帧 + 发布式只读；32×32 分区连通 + Portal 粗图；A* poll（384/2048）；共享目标流场；1 ms/tick PathQueue；三类失效源分离；影响图只打分/steering 不进寻路代价；JPS/D* Lite 不采用；Mindustry 流场 8 ms/60 Hz | 07（来源）、11 | 07 一致：冲突 1“分层 + 近似 + 预算，直连→局部 A* 384/2048→共享目标流场→32×32 Portal 粗图→细化 + LOS”、冲突 2“同模拟线程跨 tick 分帧 + rayon 只读”、冲突 4“三类失效源分离”、冲突 5“8×8 桶 CSR + 位图 + 占用表”、冲突 7“影响图不进寻路代价”、参数表 `PATH_TICK_BUDGET_US=1000`（P95 ≤1.0 ms）、`FLOW_REGION=256×256`、流场 8 ms/60 Hz（纠偏报告 12 ms/30 FPS）；覆盖缺口“JPS 零实现、不采用”。**唯一冲突是与 11 的预算切分（R2-02）**。 |
| **D-07** 三层生态（物种目录+`evolve_from` DAG / 植被功能型+顶极/月度弛豫/迟滞+区域 NPP / 离屏 Auto-Evo-lite 5–8 压力）；默认不跑 Auto-Evo；`hash(worldSeed, 用途, 代, 区域, 物种)` 派生 + 入档 PRNG 子流；群系“后者覆盖”、`rocky-wasteland` 首位 | 02、10（来源）、18 | 一致：02 冲突 1“默认功能型 + 演替 + 承载量，演化可选中期层且显式种子”，冲突 2“后匹配覆盖前者、04 必须改显式 priority + 命中即 break”，冲突 6“主哈希、辅子流”；10 冲突 1“三层混合、默认不跑 Auto-Evo”、冲突 5“Auto-Evo-lite 必须确定（hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step)）”；18 冲突 1 轻物理 + 数据表 + 粗格。 |
| **D-08** 轻物理 + 数据表群系；26 无雨影、05 温室量纲错 10⁹、02 无风带洋流、24 细胞类型 14 项（README 15） | 02、10、18、20 | 一致：02 表 L183/L188“26 无雨影、bare rock 无注册”；10 冲突 7“24-alien README 15 但 `CellType_Count` 14（功能类型 12）”；18 冲突 1 与避坑 3“26 雨影未实现、05 温室少乘 10⁹”；20 证据地图“26 文档宣称雨影未实现”。 |
| **D-10** 性能数字唯一来源 `PERF_BUDGET.md`/EV-P；实测 1024² 1.79 ms、2048² 7.74 ms 等；所有蓝图性能数字须引 PERF_BUDGET/EV-P 并带状态戳 | 07、11、19、20 | **未对齐（P1，R2-05）**：PERF_BUDGET.md 于 18:30 落盘（63 KB，含 EV-P01…P16、GAP-P01…P20），15 篇专题均未引用（20 仅引 evidence-ledger 6 次）；07 L620 仍写“prototype-results.md 不存在”、11 L421/L612 仍写“尚未产出”。数字本身与源码/原型一致（07/11 均纠偏 Mindustry 8 ms/60 Hz），但需在融合时回链 EV-P 并补状态戳。 |
| **DR-01…DR-08**（双层编号、唯一数字来源、15 号修订、六档状态戳、常量沿用、原型迁移门、证据等级、旧脚本） | 全部 | 未发现引用前作 V1/V2 禁用数字或 `MAX_TOWNS=48`、“9600 万”、5 万–20 万抽象乡民（**例外见 R2-11**：11 表 A 复制蓝图 13 的“压力档 20,000 具名/200,000 抽象乡民”，需主进程澄清是否属 DR-05 禁止沿用的上限）；常量沿用 1 格=4 m、10 tick/s、400 tick/年、`DAY_TICKS=240`（05/08/16/19 均出现）；未发现“实测”虚标（07/11/14/19 的“实测”均指蓝图/原型文档或源码常量，并在覆盖缺口声明“未运行”）。 |
| **§E I-01**：B adopted、C-lite/D deferred（不建 crate、不公开 ABI） | 13、17、20 | **13/20 需对齐（P1，R2-04）**；17 的 LLM 边界与 B 不冲突，但其覆盖缺口 L738/L760 称 `synthesis/ideas/I-01-scriptable-creature-api/`“当前为空（无 README/草案），无法与 I-01 对齐”——该目录已于 18:19–18:36 落盘 `exploration.md`/`debate.md`/`verdict.md`（R2-06，P1 过时陈述）。 |

### 4.2 推断标注与数字来源

- `[推断]` 使用：05=1、07=1、09=9、14=3、17=2、18=4、19=3、20=1；另有 `[综合推断]`（05=1、09=6、10=4、18=7、19=1）、`[设计]`/`[设计估算]`（07=12、13=3、15=1、17=1）、`[待验证]`（19=1、20=1）。02/08/11/13/16 未用 `[推断]` 标记，而是以“核验”列/置信度/“静态核验”表头区分证据等级（11 表 B 明确分“实测/自述/估算”，16 标“置信度中”）；抽查未见把 `[推断]` 写成确定事实的句子。
- 性能数字（3 ms/帧、8 ms/60 Hz、4 ms 单步、3,146 行、5–20 ms 步耗时、730 步预模拟、2000 步×90 天等）均可追溯到源码常量、作者注释或蓝图/原型文档；各篇覆盖缺口均声明“未运行任何项目/未实测”。11、19、07 对 Mindustry 12 ms/30 FPS 的报告口径做了源码级纠偏（8 ms/60 Hz），处理得当。
- 术语：整体遵守 K1/K2——使用“逻辑刻/渲染帧”“锁步/状态同步”“思考树/行为树”“写戳”“自动拼接”“区块/瓦片/单元”。发现的少量小疵见 R2-17（05 L357“逻辑帧 50ms”；14 L178“Q7（Mindustry 是否帧同步）”；20 L504“确定性帧同步”；13 L34、16 L29 ThinkTree 首现未写“思考树（ThinkTree）”；18 L96 把 1024² 方形瓦片引作“共享上下文 A-01”；15 L223 “exposure 在元素层”措辞）。

### 4.3 单篇自相矛盾检查

1. **02（R2-01）**：L117 称“TerrainBase 16 B……火/冰的「有无」优先复用 `flags` 位”，与同篇 L198-212 的 `flags` bit2/bit4 注释一致，但与 A-01/D-01 及专题 01 已改口径冲突；L297 注释写 `flags.FIRE/ICE`，L370 伪代码又写 `state=焦土`，同篇内 `state` 与 `flags` 混用。
2. **05（R2-10）**：L92 写五态 `Loaded/Settled/Core/Periphery/Aggregated`，L451 写四态 `Loaded/Settled/Periphery/Aggregated`，且均与 D-02 的 `Loaded/Settled/Periphery/Background` 不一致。
3. **15（R2-08）**：L188 以“镜头内”定义近景 LOD2，而 L223/L230 又要求数据驱动与确定性；与 C-03 不一致。
4. **10（R2-08）**：L40/L430 把相机分频 LOD 称为“逻辑 LOD”，M7 L550 直接照搬“视野内 1–5 tick、视野外 15 tick”，与 02 L152 的“LOD 档位若由相机决定，就把确定性打破了”相反。
5. **20（R2-16）**：L286-291 把测试层命名为 L0–L5（L3 确定性），L604 又写“冻结 Tier 0/1 确定性承诺”，与 D-02 的 L1/L2/L3 确定性分级产生命名冲突。
6. **13（R2-03）**：F3 固定“段 20 `mod_data`”，而同篇 L446 决策矩阵只写“段 20”，未与专题 12 的段表（段 12 `mods`、段 254 `checksums`）对齐。
7. **11（R2-05）**：L421/L612 称 `prototype-results.md` 尚未产出，但该文件 18:25 已落盘（早于 11 的 18:28 成稿）。

---

## 5. 跨专题重复/矛盾清单（成对，含优先级）

| # | 成对/相关专题 | 议题 | 各方口径 | 判定与优先级 |
|---|---|---|---|---|
| 1 | **02 vs 01（及 A-01/D-01）** | 每格 16 B 字段注册表 | 01（18:41 已修）：`state` 权威、`flags` 去火/冰位、`rsv→state`、`resource` 移出热层、`flow_dir` 低 5 位等级；02：`flags` bit2/bit4、无 `state`、保留 `rsv`、`resource` 在热层、`flow_dir` 8=无 | **矛盾，P0（R2-01）**，打回 02 |
| 2 | **11 vs 07（PERF_BUDGET GAP-P17）** | 路径/规划阶段预算 | 07 参数表：`PATH_TICK_BUDGET_US=1000`（P95 ≤1.0 ms）；11 L321：阶段 4 规划 0.80 ms（其中路径 ≤0.50 ms、效用 ≤0.30 ms），L177 同；PERF_BUDGET §5 GAP-P17 已登记“0.50 < 1.00 < 0.80” | **矛盾，P1（R2-02）**，主进程裁决 |
| 3 | **13 vs 12** | Mod 状态存档段号 | 13 F3：固定段 20 `mod_data`（`BTreeMap<ModId, ModData{schema_version, state}>`）；12 段表：段 12 `mods`（每 Mod 一个子段 `{mod_id, data_version, payload}`），段 254 `checksums` | **矛盾，P1（R2-03）**，主进程/12+13 |
| 4 | **13/20 vs §E I-01（及 06/04）** | 脚本 VM 定位 | §E：B adopted；C-lite（可选沙箱脚本 `wb_script`）deferred，不建 crate、不公开 ABI；13 F1③“P3 可选 WASM（WIT/fuel）”；20 NICE-4“可选 WASM 脚本沙箱” | **需对齐，P1（R2-04）** |
| 5 | **07/11 vs 蓝图/原型产物（D-10）** | 性能基线引用 | prototype-results.md（18:25）、PERF_BUDGET.md（18:30）、evidence-ledger.md（18:29）已落盘；07 L620“不存在”、11 L421/L612“尚未产出”；15 篇均未引 PERF_BUDGET/EV-P | **过时/缺口，P1（R2-05）** |
| 6 | **17 vs I-01 目录** | I-01 是否可对齐 | 17 L738/L760：目录为空；实际 18:19–18:36 已落盘 exploration/debate/verdict | **过时，P1（R2-06）** |
| 7 | **19 vs 蓝图 10 / art-baseline** | 渲染 LOD 阈值、截图基线、切自研阈值 | 19 新分歧 3/7：蓝图 10 §4 用 4/16 px/格、滞回 4.0/3.2、16.0/12.8，§9.3 又写 low 4/20/32、medium 4/16/16、high 3.2/12/12，art-baseline ART-24 基准图 4/16/48 落在滞回门；§3.2“超过约 2000 个可见实例切自研”；19 建议“收敛唯一一张表 + 截图基线 3.5/14/48 + 实测阈值” | **跨文档矛盾，P1（R2-07）**，主进程裁决 |
| 8 | **10/15 vs C-03/D-02（及 05/02/16）** | LOD 是否可由镜头决定 | 05/02/16 明确禁止；10 M7 用“视野内 1–5/视野外 15 tick”；15 L188/L539 用“镜头内”定 LOD2/3 | **矛盾，P1（R2-08）** |
| 9 | **05 vs 12/D-02** | LOD 入档与命名 | 05：LOD 由持久状态推导并随存档保存；12 D12-08 增段 11 `chunks_state`（活跃块/积分模式/last_tick），一致；命名 05 `Aggregated` vs D-02 `Background` | 实质一致，命名差异 **P2（R2-10）** |
| 10 | **04 vs 19** | Bevy 版本 | 04 正文未锁版本（仅引 rim-rs 用 0.19）；19 新分歧 1 推荐 0.20.1（已动工锁 =0.18.1），与 D-03 一致；19 指出蓝图 02/10/11 仍按 0.18 写 | **无专题间矛盾**；蓝图侧待统一（并入 R2-07 提醒） |
| 11 | **11 vs DR-05（及蓝图 13）** | 压力档 200,000 抽象乡民 | 11 表 A 复制蓝图 13 四档：压力 2048²/20,000 具名/200,000 抽象/≤12 ms；DR-05 禁止沿用 50,000–200,000 抽象乡民 | **需澄清，P2（R2-11）** |
| 12 | **08 vs A-01/D-01** | `Field` 派生层 9 B/格 | 08 L66/L261/L541：`dist 1B + settlement_owner 4B` 加 `Chunk.owner 4B` 共 9 B/格（1024²≈9.4 MiB），“与 16 B/格预算共用，需在架构笔记登记”；D-01：`Field.dist/settlement_owner` 派生或按块缓存、不落 TerrainBase | **需登记口径，P2（R2-18）** |
| 13 | **16/06/15 vs 05/D-02** | LOD 档位标签 | 05 用状态名；15 用 LOD0–3；16 用 L0/L1/L2；06 用“双层 LOD” | 标签不统一，**P2（R2-21）** |
| 14 | **20 vs D-02** | 确定性分级与测试层命名 | D-02：L1/L2/L3；20：测试层 L0–L5（其中 L3 又叫“确定性”）、L604“Tier 0/1” | 命名冲突，**P2（R2-16）** |
| 15 | **09/15 vs 13** | 配方/行为是否用脚本 | 09 冲突 5“数据 `RecipeDef` 为主，不引入脚本 DSL 进 40 tick 结算”；15 冲突 6“数据化 `RecipeDef`（非脚本）”；13 F1“闭集 `ActionSpec` 规则 DSL + P3 可选 WASM” | 实质一致（脚本均不进热路径），仅 13 需按 §E 标注 deferred（并入 R2-04） |
| 16 | **05/14/20 vs 术语表 K1** | “逻辑帧/帧同步”用词 | 05 L357“逻辑帧 50ms”；14 L178“Q7（Mindustry 是否帧同步）”；20 L504“确定性帧同步” | 小疵，**P2（R2-17）** |
| 17 | **10 vs 02** | 群系/生态默认路线 | 02：默认功能型 + 演替 + 承载量，演化可选；10：三层混合，默认不跑 Auto-Evo，Auto-Evo-lite 仅可选显式种子 | 一致（10 为 G18 主责，02 联动） |
| 18 | **14 vs 12（D-04）** | 重连/回放路线 | 14：P2 主机排序锁步 + 快照 cut-over + Epoch；回放 = 初始存档 + RNG + 命令日志 + 外部输入录制；12 D12-05/D12-08 同 | 一致 |
| 19 | **09 vs 08** | 经济周期与名册 | 09：40 tick 经济周期、市场=聚落、聚落内阶层/职业小数组 ≤8；08：40/120/400 tick 周期、2000 具名 + 2 万抽象 | 一致 |
| 20 | **16 vs 17** | LLM 与叙事文本 | 16：模板是权威事实文本、LLM 只润色且落档、不写事件账本；17：LLM 只产出 `ProposalEnvelope`、`NarrativeRecord` 不进 `world_hash` | 一致 |
