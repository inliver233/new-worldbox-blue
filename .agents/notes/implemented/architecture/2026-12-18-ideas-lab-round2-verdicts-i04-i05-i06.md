# Agent Note: IDEAS LAB 第二轮裁决（I-04 部分采纳 D′、I-05 A+B-lite+D-lite+C 可选、I-06 B 分阶段 P0/P1/P2 + R0 v0.4）、I-07…I-09 探索启动与常设流程/判定标准

Status: implemented

## Problem

- **第二轮 I-04/I-05/I-06 只有 exploration，裁决未落盘**：2026-12-17 产出三份 `exploration.md`；2026-12-18 又产出 `debate.md` 与主进程 `verdict.md`，并更新 `synthesis/ideas/IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json`（I-04 `adopted_partial_Dprime`、I-05 `adopted_partial_A_Blite_Dlite`、I-06 `adopted_B_staged`）。若裁决只留在 `verdict.md` 与台账而不进 `.agents/notes/`，R2 章节对齐、原型排期与后续 Ideas Lab 派发会各自引用不同口径。
- **三项裁决都带“部分采纳/分阶段/需 R0 变更”的边界**：I-04 要区分“连续缩放 + 摘要金字塔”（采纳）与“8192²+/真无限/宇宙级可玩主线”（驳回/延后）；I-05 要区分“只读导演 B-lite / 文化内生 D-lite / 可选 LLM 说书人 C”与“反写事件概率的 B-full / LLM 当导演”（驳回）；I-06 要区分“P0 回放观看 → P1 If-世界分支（需 R0 v0.4）→ P2 延后”与“实时倒带 / 内嵌视频编码器”（驳回）。不写清触发条件与落点，容易把“部分采纳”执行成全部采纳或全部搁置。
- **常设 IDEAS LAB 的流程与判定标准需要可检索的成文口径**：D28/U28 要求 IDEAS LAB 成为常设支线、可被合理流程评判与驳回；I-07/I-08/I-09 三个新议题的 exploration 已按主进程派发启动（截至本笔记落盘，`synthesis/ideas/` 下尚无 `I-07*/I-08*/I-09*` 目录与 exploration 文件，`IDEAS_REGISTRY.md`/`ideas.json` 也未登记），需要记录“已启动、在飞、不是决定”的状态以免被误引用。

## Decision

主进程在 `synthesis/ideas/I-04-multiscale-world-zoom/verdict.md`、`I-05-living-world-director/verdict.md`、`I-06-world-time-machine/verdict.md` 落盘裁决（2026-12-18），并同步 `IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json`。下列为**当前生效**口径（详见各 `verdict.md` 与 [M-09…M-11 / IDEAS LAB 第二轮笔记](2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md) §10 之后的 Idea 章节）。

### 1. I-04 多尺度世界 / 连续缩放 / 不可见点计算（M-11）：**部分采纳（路线 D′，分阶段）**

- **采纳（P0/P1，进入 R2 文档对齐与后续实现增量，不推翻 R0 v0.3.1 冻结档）**：
  1. **连续缩放 + 全景概览**（M-10 的细化）：像素完美/非整数缩放切换、锚点保持、缩放阶梯覆盖“近景个体级 ↔ 全图概览级”；10/11/25 章 R2 补齐规则，`wb_render` 相机已作对应实现方向。
  2. **派生摘要金字塔（summary mip chain）**：每块/每级的只读派生摘要（人口/生物量/生态/归属/近期事件）用于远景渲染与小地图/概览；**派生、不入存档、不入 `world_hash`**（按需可确定性重建）。
  3. **观察一致性与宏观积分测试族**：把 `lod-catchup-bench` 结论（Background 20k/200k 14.9/194.1 µs/tick、误差 ≤1.64%、n=1 逐位相等、迟滞防抖）固化为 13/14/26 的测试族与验收口径（`StateHash`@50 / `world_hash`@400 不变）。
  4. **不可见点计算的现有主线口径不变**：LOD `SimZone` 持久分区 + 宏观积分（`INTEGRATE` 默认关，默认档仅脏块+分频）+ 事件预约 + 确定性记账。
- **延后（附实测门控，go/no-go）**：
  - **4096² 可选大档**：须先通过内存/生成/CA/渲染实测门槛（16 B 热层 256 MiB + 暖层；worldgen 生成时间按实测外推并实跑；CA 2048² 7.74 ms → 4096² 不可全图常扫；渲染块索引/流式实测）；未过门控不承诺。
  - 分块按需程序化生成/流式（路线 B 缩水版）仅作为 4096²+ 档位的储备方案。
- **驳回**：
  - **8192²+ 单体世界与“真无限”全图模拟**（成本/确定性/存档/测试复杂度不可控，v1 不做）；
  - **把宇宙级尺度做成可玩主线**（仅远景符号/概览可作可选展示层，不进 MUST/主线里程碑）。
- **落点**：10/11/25（连续缩放规则、概览/小地图/摘要金字塔渲染契约）；13（4096² 门控与预算评估、LOD/积分测试族引用）；14/26（观察一致性 × 多尺度切换用例）；06/22（摘要金字塔的宏观统计来源）；03/04（4096² 生成成本门控，不改 17 步流程）；27（登记 MS-xx 采纳台账与 SummaryPyramid/ZoomLadder 等术语）。**R0 v0.4：否**（不新增 SystemId/字段；如 4096² 档位或摘要层需新条目，走 R0 变更流程）。
- **保留反对意见**：多尺度/流式/摘要金字塔扩大测试面与存档/哈希边界；若门控不过或 R2 发现破坏确定性/预算，降级为仅“连续缩放 + 概览”两项。

### 2. I-05 活世界导演 / 涌现叙事 / 神话与信仰自然生成：**部分采纳 A(P0) + B-lite(P1) + D-lite(P1–P2) + C(P2 默认关)**

- **A（P0，采纳）**：22 章现有数据驱动 StoryPattern / StoryCard / 编年史模板 / Sifting 为主干；内容侧可先落“故事模式/编年史模板/命名基/节日/预言”RON 内容；无需新系统。
- **B-lite（P1，采纳）**：**只读导演（Director）**——只消费 `HistoryEvent`/编年史/重要性分数，做“值得看的事件”选择/推送/标注/镜头建议（表现层与 UI），**不影响事件生成、不写世界状态、不进 `world_hash`**；不新增 `SystemId`（如需新系统，提案 `0x0095` 走 R0 变更流程，不在本轮冻结）；确定性、可回放。
- **D-lite（P1–P2，采纳）**：**文化内生的神话/信仰演化最小版**——`Faith`/`Favor`/`Deity`/`Blessing`/`Doom`（21 章）与 22 章事件史结合：圣典化、纪念日/节日、口传失真（叙事层“记错”而非事实层错误）、`RUMOR` 传播/扭曲（若实现，遵守稀疏与存档段/R0 变更）；**先原型验证再进主线**；D-deep（权威新状态/更复杂宗教模拟）延后。
- **C（P2，默认关，可选）**：LLM 仅作“说书人”声音（诗歌/碑文/史官口吻等模板改写），受 24 章边界约束（`effects_enabled` 默认关、Narrative 不入 `world_hash`、录制回放、模板 fallback）。
- **驳回**：B-full（Director 反写事件生成概率/结果 / LLM 当导演 / Narrative 入 `world_hash`）；D-deep 直接进主线（延后先原型）。
- **落点**：22 章（Director 只读接口/推送事件选择、圣典化/纪念日/传闻扭曲与 `HistoryEvent` 关系，写成可选扩展）；24 章（说书人声音模板与 C 边界）；21 章（D-lite 与 Faith/Favor/Doom 衔接）；06/08（事件源与影响）；11/26（UI 推送与用例）；27（登记 C-01…C-14 采纳台账）。**R0：本轮无需 v0.4**；如 D-lite 需新 SystemId/RUMOR 新字段，按变更流程单独提案。
- **原型/实验（后续）**：Director + StoryCard 的 10 年故事回归原型；D-lite 圣典化/纪念日/传闻原型（可择一先做）。
- **保留反对意见**：避免过度脚本化/导演化破坏涌现；LLM 不得当导演；Narrative 永不进 `world_hash`。

### 3. I-06 世界时间机器（回放观看 / If-世界分支 / 编舞与 Remix）：**采纳路线 B（分阶段 P0 → P1 → P2）**

- **P0（采纳，下一步实现/原型）**：只读**回放观看 + 时间轴 UI**——基于 12 章 TOC/keyframe/`ReplayCheckpoint`/事件史/编年史，时间轴 scrub、关键帧跳转、事件书签、回放中 `StateHash`@50 / `world_hash`@400（M-08-2）校验与 `FirstDivergence` 定位；不修改原存档。
- **P1（采纳，需 R0 v0.4 变更或 12 章接口扩展）**：**If-世界分支**——从任意 keyframe 分叉（快照复制/增量 delta + 新分支命名空间：`branch_id`、派生 seed 保持确定性、不污染原分支），分支对比（diff：人口/疆域/事件/指标）；分支存档独立命名与 TOC 扩展。**需 R0 v0.4 登记段/字段/可能的新 SystemId（走变更流程）**。
- **P2（延后）**：编年史影片/相册导出、世界见证者自动导览、回放集锦、失败博物馆、时间胶囊、联机回放标注等（在 P0/P1 稳定后评估）。
- **延后/驳回**：延后 TM-06、分享码、Remix（待 `content_hash`/内容指纹稳定且有需求）；**驳回**实时倒带（rewind buffer）与内嵌视频编码器（导出用外部离线工具/脚本）。
- **原型门控**：`prototype/time-machine-branch`（branch-from-keyframe 确定性分支 + diff + 增量快照大小实测）作为 P1 门控；若分支增量 ≥ 全量快照 50% 或恢复 > 200 ms，则回退为“仅 P0 回放观看 + 导出快照文件”。
- **落点**：12 章（keyframe/分支命名空间/增量快照接口，R0 v0.4 提案）；11 章（时间轴 UI）；22 章（事件书签/因果链高亮）；23/24/26（desync/replay/用例对齐）；27（登记 TM 采纳台账）。
- **保留反对意见**：分支/存档膨胀与复杂度、联机/防作弊边界、UI 复杂度；以 P0 先行、P1 实测门控、P2 延后控制风险。

### 4. R0 v0.4 的归属

- I-04：不需要 R0 v0.4；I-05：本轮不需要 R0 v0.4（D-lite 若需新 SystemId/RUMOR 字段另行提案）；**I-06：P1 If-世界分支需要 R0 v0.4**（分支命名空间/段/字段/可能的新 SystemId）。
- 任何新增 SystemId（如 I-05 的 `0x0095`）或存档段/字段变更一律走 R0 变更流程，不在 Ideas Lab 裁决里直接冻结。

### 5. I-07 / I-08 / I-09：探索启动（在飞，未裁决）

- 主进程已派发 I-07、I-08、I-09 三个新议题的 exploration（2026-12-18，常设 IDEAS LAB 支线）。
- **截至本笔记落盘**：`synthesis/ideas/` 下无 `I-07*/I-08*/I-09*` 目录与 `exploration.md`，`IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json` 也未登记；三项均属**在飞探索，不是已采纳决定**，不得被章节或原型当作既定事实引用。
- 后续按常设流程：exploration 落盘 → 登记 `IDEAS_REGISTRY.md`/`ideas.json` → debate → 主进程 verdict →（可选）原型实验 → 回填蓝图并写决策笔记。

### 6. IDEAS LAB 常设流程与判定标准（D28 落地口径）

- **流程**（沿用 I-01…I-06 模板）：立项登记（`IDEAS_REGISTRY.md`、`workspace/state/ideas.json`）→ 专用子进程探索（`exploration.md`：联网检索/clone/小实验，证据锚点 + 约束参照 + 成本/可行性 + 可测试性）→ 可选小实验/原型（`experiment.md` 或 `prototype/*`）→ 正反辩论/裁判（`debate.md`：最强论据、适用边界、成本/收益、对架构影响、结论建议）→ 主进程裁决（`verdict.md`：`adopted` / 部分采纳 / `deferred` / `rejected`，写清触发重访条件）→ 原型/实验验证 → 回填蓝图/实现并在 `.agents/notes/` 记决策笔记。
- **判定标准（裁决时逐条对照）**：
  1. **不为“新奇”而采纳**：必须回答“它让游戏更好玩/更可扩展/更好维护吗？成本上限是什么？”。
  2. **可被合理流程评判、可被驳回**：证据/原型/预算/审校说话；与 R0 冻结档（1024²/2048² 默认档、SystemId/存档段/16 B 热层口径）冲突时以 R0 为准，或走 R0 变更流程。
  3. **确定性/性能/存档/哈希边界不可破**：不损害 L1 确定性、`PERF_BUDGET` 与 `world_hash` 口径；Narrative/派生层不进 `world_hash`；LLM 仅可选、默认关、不碰核心路径。
  4. **局部创新不得牺牲整体（合理最优/Pareto）**：按 D26 质量红线与 D25 阶段配比评估槽位成本；能在现有系统/数据/内容里解决的优先，不轻建新 crate/新 SystemId。
  5. **分阶段与重访条件**：未过门控的写清 go/no-go 与回退方案；`deferred`/`rejected` 一律附触发重访条件。
  6. **资源纪律**：IDEAS LAB 子进程占用槽位的一部分，按 D29/D32（上限 64、在飞常态 ≥48）不让槽位空闲，但不为分配而分配。
- **当前状态**：I-01–I-06 均已裁决并落盘 `verdict.md`（I-01 B / I-02 B0 / I-03 B 分阶段 / I-04 部分 D′ / I-05 部分 A+B-lite+D-lite+C / I-06 B 分阶段）；I-07/I-08/I-09 探索在飞。

## Alternatives considered

- **I-04 全部采纳（含无限大世界、8192²+、星球—宇宙可玩层）** — 最强论据是最贴合 U27 原话的宏大尺度、愿景一步到位。但探索与辩论表明其与 R0 冻结档、16 B 热层、全图确定性和测试/存档复杂度冲突，成本不可控；故只采纳连续缩放 + 摘要金字塔 + 观察一致性测试族，4096² 附实测门控延后，8192²+/真无限与宇宙可玩主线驳回。
- **I-05 采纳 B-full（导演反写事件概率制造戏剧高潮）或让 LLM 当导演/裁决者** — 最强论据是故事更抓人、更像编剧。但会破坏确定性、`world_hash` 不变量、联机锁步与涌现真实性，且 24 章已否决 LLM 每事件扩写/裁决；故只保留只读 B-lite 与默认关的可选说书人 C。
- **I-06 实现实时倒带或一步到位做完整时间机器（P0–P2 同时上 / 内嵌视频编码器）** — 最强论据是动作游戏式闪回直观爽快、功能完整。但实时倒带与“tick 不回退/锁步”冲突且成本极高；分支存档需先立 R0 v0.4 契约与原型门控；内嵌编码器属于独立工具问题；故驳回实时倒带与内嵌编码器，采用 P0→P1→P2 分阶段与实测门控。
- **把 IDEAS LAB 当作一次性活动，或让探索结论直接进主线不等辩论/裁决** — 最强论据是省槽位、提速。但 U28/D28 要求常设支线且可被驳回，绕过辩论/裁决会让“奇思妙想”直接污染主线确定性口径；故坚持 exploration→debate→verdict→（可选）原型→回填的流程与判定标准。
- **在 I-07/I-08/I-09 exploration 尚未落盘前先登记为 `open` 并预先写方向** — 最强论据是台账完整。但尚无产物可核对，预写方向会变成未经证据的承诺；故只记“已启动、在飞、未裁决”，待 exploration 落盘后由主进程登记。

## Consequences

- **收益**：三项第二轮设想的裁决边界清晰且可执行——I-04 用“摘要金字塔仅派生、不入档/不入哈希 + 4096² 实测门控”控制多尺度风险；I-05 用“只读 Director + 先原型 D-lite + LLM 默认关”在保住确定性的同时补上叙事编排缺口；I-06 用“P0 回放观看先行、P1 分支走 R0 v0.4 与原型门控、P2 延后”控制存档膨胀；I-07–I-09 的在飞状态与常设流程/判定标准成文，便于压缩后接续。
- **代价与已知上限**：I-04 的 4096² 档位、摘要金字塔接入 `wb_world`/`wb_render`/`wb_sim` 对拍仍是 `[待验证]`；I-05 的 D-lite 与 Director 回归原型尚未做；I-06 的 P1 依赖 R0 v0.4 契约与 `prototype/time-machine-branch` 门控，若增量过大将回退为仅 P0；I-07–I-09 目前没有任何落盘产物与登记，属信息缺口；各 `verdict.md` 中的跨章落点（10/11/12/13/14/21/22/24/25/26/27）是否在 R2 真正对齐需后续审校确认。
- **触发重访的信号**：I-04 4096² 门控不过或摘要层破坏确定性/预算 → 降级为仅连续缩放+概览；I-05 原型显示 D-lite 需要权威新状态或破坏确定性 → 退回延后或另行 R0 提案；I-06 分支增量 ≥ 全量快照 50% 或恢复 > 200 ms → 回退仅 P0；I-07–I-09 exploration 落盘或裁决改变路线；R0 v0.4 范围变化。

## Verification

- 裁决原文：`synthesis/ideas/I-04-multiscale-world-zoom/verdict.md`（路线 D′）、`synthesis/ideas/I-05-living-world-director/verdict.md`（A+B-lite+D-lite+C 可选）、`synthesis/ideas/I-06-world-time-machine/verdict.md`（B 分阶段 P0/P1/P2 + R0 v0.4）；辩论：同目录 `debate.md` 与 `exploration.md`。
- 台账：`synthesis/ideas/IDEAS_REGISTRY.md`、`workspace/state/ideas.json`（I-01…I-06 状态：`adopted_B`、`adopted_B0`、`adopted_B_staged`、`adopted_partial_Dprime`、`adopted_partial_A_Blite_Dlite`、`adopted_B_staged`）；`workspace/state/probes.json` 中 `idea_i04_multiscale`、`idea_i05_director`、`idea_i06_timemachine`；`synthesis/blueprint/SHARED_CONTEXT.md` §12–§14；`synthesis/blueprint/ext-research-multiscale-world-zoom.md`。
- 在飞状态核对（落盘时）：`synthesis/ideas/` 仅有 `I-01…I-06` 六个目录与 `IDEAS_REGISTRY.md`/`README.md`；全仓检索 `I-07|I-08|I-09` 无命中（除本笔记）；I-07/I-08/I-09 的 exploration 产物与登记待主进程后续补齐。
- 关联笔记：[IDEAS LAB 三项裁决（I-01…I-03）](2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)、[M-09…M-11 与 IDEAS LAB 第二轮](2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md)、[槽位纪律与主进程职能再收紧](../process/2026-12-18-slot-discipline-autonomy-delegation-48to64.md)、[并发编排与实现工作流](../process/2026-12-17-concurrency-and-implementation-workflow.md)、[IDEAS LAB 立项原提案（已互链）](../../proposed/architecture/2026-12-17-creature-intelligence-api-ideas.md)；`npm run verify-notes` 全绿。
