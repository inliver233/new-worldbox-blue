# 专题聚合审校报告（Round 1）：theme-review-round1

> 审校角色：专题审校子进程（QA Reviewer）｜审校日期：2026-12-17｜**审校快照时间：18:29（+08:00）**
> 审校范围：已落盘并完成主要撰写的专题 5 篇——`03-cellular-automata-grid-physics.md`、`06-agent-ai-jobs.md`、`01-worldgen-terrain.md`、`04-architecture-paradigms.md`、`12-save-determinism-replay.md`，及其附录 `01/04/12 *.appendix.md`、Agent Note、与 `EXTRA_INDEX.md` 登记情况。
> 说明：审校期间专题子进程仍在并发写作。01（18:19:54）、04（18:25:23）、12（18:21:57；附录 18:24:29）在本轮中途补齐了尾部小节；02/05/07/08/09/10/11/13/14/15/16/17/18/19/20 等专题在 18:17–18:28 间陆续落盘，均**不在本轮逐篇审校范围**，仅在 §6 做结构快照与提醒。本报告所有数字、行号、结论均以 18:29 快照为准。
> 依据：`workspace/templates/AGENT_BRIEF_THEME.md`、`AGENT_BRIEF_PROJECT.md` §5/§7/§8、`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、DR-01…DR-08）、`synthesis/CONFLICT_PRESCAN.md`（G01–G22、Q1–Q30）、`synthesis/TERMINOLOGY_GLOSSARY.md`（K1 旧词→新词）、`synthesis/blueprint/SHARED_CONTEXT.md`。

---

## 0. 审校方法与快照

| 手段 | 做法 | 覆盖面 |
|---|---|---|
| 结构统计（脚本） | 统计中文字符数、行数、`## ` 小节、代码块、冲突组、执行摘要中文字数、一句话结论字数 | 5 篇主报告 + 3 篇附录 |
| 锚点全量解析（脚本） | 正则抽取全部 `project_id:path:line`，按"直连路径 → 报告路径 → basename 唯一回退"三级解析，检查文件存在、行号区间有效 | 5 篇主报告 + 3 篇附录（共 1,420+ 个出现次、约 600 个唯一锚点） |
| 锚点语义抽检（人工） | 每篇随机抽 12–14 条（01/03/04/12 各 12，06 抽 14，共 62 条），回读 `repos/<id>/` 对应文件行，核对符号与语义 | 62 条，逐条列出见附录 A |
| 符号命中启发式（脚本） | 对"证据锚点汇总"表每行：取同行反引号标识符，检查是否出现在所引行区间 ±8 行内 | 01/03/04/06/12 共 515 个锚点 |
| 一致性核对（人工） | 对照已裁决 A/C/DR、预扫描 G/Q、术语表 K1；跨篇核对同一事实（02-gaia-maker 阶段数、确定性等级命名、L0/L1/L2 等） | 5 篇 + 附录 + Note |
| Note 校验 | 运行 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=synthesis/themes/notes`） | 18:29 时点 18 篇 Note，双脚本 `ok` |

**快照声明**：本报告所引行号对 18:29 时刻的文件有效。因并发写入，个别文件在本报告落盘后可能继续增长（如 01 从 526 行、04 从 605 → 1,011 行、12 从 592 → 925 行均为本轮实时增长），下游复核请以符号名检索为准。

---

## 1. 当批专题总体结论

**结论：本批 5 篇专题整体达到"可进入 R1 融合"的质量标准，深度、锚点真实性与可施工性明显高于任务书下限；主要遗留问题不是单篇深度不足，而是跨专题口径对齐与少量"成稿后状态已变化"的过时陈述。** 共提出 1 个 P0、5 个 P1、9 个 P2 修订项（编号 R1-01…R1-15）。其中 **R1-01（专题 01 的每格字段口径与已裁决 A-01 不一致）必须在融合前修正**；其余可在 R1 融合阶段由融合子进程或原专题子进程小修，不阻塞整体推进。

### 1.1 总览表（18:29 快照）

| 专题 | 中文数（CJK） | 行数 | 锚点（出现/唯一） | 唯一锚点解析 | 代码块/伪代码段 | 冲突组 | 执行摘要 CJK | 一句话结论 CJK | 固定 11 小节 | 评级 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| 01 worldgen-terrain | 14,151 | 526 | 171 / 93 | 91/91 有效（另 2 非仓） | 5（正文）+4（附录） | 8 | 463 | 90 ⚠ | 齐 | **A**（含 P0 必修 R1-01） |
| 03 cellular-automata | 12,387 | 642 | 181 / 91 | 89/89 有效（另 2 非仓） | 9 | 8 | 413 | 56 ✓ | 齐 | **A** |
| 04 architecture | 26,968 | 1,011 | 357 / 181 | 181/181 有效 | 14 | 11 | 429 | 44 ✓ | 齐（另 5 个扩展节） | **A** |
| 06 agent-ai-jobs | 11,865 | 640 | 228 / 141 | 135/135 有效（另 2 非仓） | 9 | 7 | 326 | 86 ⚠ | 齐 | **A** |
| 12 save-determinism | 18,894 | 925 | 345 / 178 | 162/162 有效（另 13 非仓/草案） | 11 | 9 | 373 | 122 ⚠ | 齐 | **A-**（修 R1-03/04 后即 A） |
| 附录 01 | 3,488 | 297 | 74 / 71 | 70/70 有效（1 非仓） | 4 | — | — | — | 附录 A–F | A |
| 附录 04 | ≈2,200 中文字（23.5K 字符） | — | 38 唯一 | 38/38 有效 | — | — | — | — | A1–A4 | A |
| 附录 12 | ≈8,231 中文字（53 KB） | — | 122 唯一 | 115/115 有效（5 非仓） | 6+ 段伪代码/测试矩阵 | — | — | — | A–G | A |

（"非仓"指 `草案:`、`w01/w02/w04` 等 web_refs 或蓝图草案锚点，不在 `repos/` 内，符合各篇的引用约定。）

### 1.2 分篇一句话评价

- **03（A）**：把"要不要落沙"这一根本问题裁决清楚——主世界不做像素落沙/瓦片级气压，新增第 19 章"稀疏元素覆盖层"（4 B/格、活跃 32×32 块、最坏 4 MiB），给出 `ElemCell/ElemChunk/ElemLayer` 结构、三阶段（Transition→React→Move）、尺度换算 `p=v/40` 与 8 条可测验收用例；G05/G15 逐条回应并补 6 组新冲突；避坑清单 20 条几乎条条带反面实锤。**唯一实质缺陷是写戳位宽三处口径不一（R1-02）与锚点导语数量笔误（R1-07）。**
- **06（A）**：7 组 K 冲突把"思考树/效用/行为树/HTN/考虑式事件"各执一词的争论收敛为"按可见性×数量×任务跨度分层"的路线，与裁决 C-01 完全一致；明确"GOAP 零实现、JPS 仅一句建议、`07` 效用栈不得称 GOAP"（C-02）；给到 `AgentFacts → Selector → Job(阶段枚举) → Driver → Reservation` 可施工接口与 M1–M6/S1–S6；30+ 条标 ★ 源码直读；覆盖缺口诚实（WorldBox 本体 AI 空白、性能数字未实测）。
- **01（A，含 P0）**：8 组冲突覆盖 C-01/C-02/C-03 与 G06/G02/G05/G12/G16，给出"分层注册表 + 分级确定性 Tier 0/1 + 混合世界生成路线 + flow_dir/rehydro/wind.dir 唯一语义"的专题裁决，附录 A–F（位表、WorldGenSpec、参数对照、勘误清单、68 条回读记录）工程化程度很高，且主动给 04 群系 first/last 语义与 flow_dir 位打包两处勘误。**但主文冲突 1 与附录 A.3/A.5 的火/冰权威口径仍停留在"flags bit2/bit4 优先、state 为可选"并保留 `rsv`，与 18:12 已裁决的 A-01（`state` 唯一权威、flags 移除火/冰位、`rsv→state`）冲突（R1-01）。**
- **04（A）**：26,968 中文字、11 组冲突、15 条共识、160 条锚点（符号启发式 155/155=100%）、附录 A1 逐行核验台账；给出 `wb_core/wb_world/wb_sim/wb_api/wb_data/wb_save/wb_script/wb_mod/wb_app/wb_render/wb_net/wb_narrative` 的 crate 划分与依赖红线，对 I-01 脚本五条约束（C-04）有明确落地（只读 `Observation` + `Intent` + fuel 预算 + 不改世界）。小疵为 15 条省略号缩写锚点（R1-06）、"28 个阶段函数"措辞（R1-09）与两处"帧同步"用词（R1-11）。
- **12（A-）**：9 组 D12 议题逐条回应 G03/G12/G20/G21 并核验 Q8/Q9/Q18/Q28/Q29；对草案 12 的 `Delta`/`WorldGenSpec`/回放/存档 19 段做了逐节校核（附录 B），给出 NWRP 回放格式、WBSV 容器、StateHash 折叠规范、迁移夹具与 desync bundle；D12-04 对共识 C-02 的补丁（"固定步长+倍速=多跑 tick"不够，定时/自动存档/哈希必须挂 tick）有独立价值；D12-08 把"镜头/活跃块无关"写成新增确定性不变量 D9，与 06 K4、裁决 C-03 一致。**扣分点是：覆盖缺口仍写 `12-mindustry/DEEP_DIVE_netcode_entityc*.md` 不存在，而该文件已于 18:23:48 落盘（R1-03）；L1/L2 标签与 01 的 Tier 0/1/2 未互相对齐（R1-04）；3 条 `…` 缩写锚点（R1-06）。**

---

## 2. 结构检查（逐篇）

### 2.1 固定小节与硬指标

任务书要求的 11 个固定小节（一句话结论、执行摘要 ≤600 字、证据地图、共识与最佳实践、分歧冲突与裁决建议、算法与数据结构速查、选型决策树/矩阵、避坑清单、行动项 Must/Should/Nice、证据锚点汇总、覆盖缺口与置信度）在 5 篇中**全部齐备**，且 5 篇均额外包含 `## 详实附录索引`。硬指标核对：

| 指标 | 要求 | 01 | 03 | 04 | 06 | 12 |
|---|---|---|---|---|---|---|
| 中文字数 | ≥8,000 | 14,151 ✓ | 12,387 ✓ | 26,968 ✓ | 11,865 ✓ | 18,894 ✓ |
| 执行摘要 | ≤600 字 | 463 ✓ | 413 ✓ | 429 ✓ | 326 ✓ | 373 ✓ |
| 一句话结论 | ≤80 字 | **90 ⚠** | 56 ✓ | 44 ✓ | **86 ⚠** | **122 ⚠** |
| 锚点汇总 | ≥40 条 | 70 行 ✓ | 70 行 ✓ | 160 行 ✓ | 99 条 ✓ | 123 条 ✓ |
| 伪代码/公式 | ≥5 段 | 5（正文）+4（附录）✓ | 9 ✓ | 14 ✓ | 9 ✓ | 11 ✓ |
| 冲突组 | ≥4 | 8 ✓ | 8 ✓ | 11 ✓ | 7 ✓ | 9 ✓ |
| 附录 | 可选、需登记 | 有 ✓ | 无（Note 已登记） | 有 ✓ | 无（Note **未登记**） | 有 ✓ |

- **一句话结论超长**为 01/06/12 三篇（R1-10），属体例小疵，建议压缩为 ≤80 字版本（保留正文首段展开）。
- **04** 在主小节之外增加了 5 个扩展节（六种骨架解剖、解耦机制谱系、系统爆炸治理、规模与性能证据、对《新世界盒》的架构推荐），属于任务书"无上限原则"允许的加厚；编号 `C04-1…C04-15` 已在正文声明为本专题内部编号，不与预扫描混淆，处理得当。

### 2.2 对 `CONFLICT_PRESCAN.md` 分派 G 组的回应

| G 组（主责专题） | 分派依据（预扫描"建议裁决专题"） | 目标专题回应位置 | 核验状态 | 结论 |
|---|---|---|---|---|
| G01、G04 → T04 | 04 主责 | 冲突 1（G01）、冲突 2（G04） | 已核验（含被否记录） | 合规，且补 G13/G02/G10/G14/G16/G09 联动 6 组 + 5 组新冲突 |
| G05、G15 → T03 | 03 主责 | 冲突 1（G05）、冲突 2（G15） | 已核验（Q02/Q12/Q13 已回应） | 合规，另补 6 组新冲突 |
| G06 → T01 | 01 主责 | 冲突 4（G06），冲突 5–6 回应 G02/G05/G12/G16 | 文末"对预扫描其他议题/Q 项"表逐项标注 | 合规（另含 Q2/Q6/Q14 部分核验） |
| G07 → T06 | 06 主责 | K1–K3、K6（G07 子冲突），K4（G14）、K5（G10/G19）、K7（G11） | 全部标注置信度 | 合规 |
| G12、G20 → T12 | 12 主责 | D12-01（G12）、D12-06（G20）；D12-05（G03，联动）、D12-07（G21，联动） | 每条带"核验状态" | 合规 |

未发现"分派给该专题的 G 组未回应"的情况；各篇均按预扫描 §六第 2 条回填了 G/Q 编号与"已核验/仍为推断/未验证"。

### 2.3 Agent Note 格式与 verify 状态

- 18:29 时点 `synthesis/themes/notes/implemented/architecture/` 下共 18 篇专题 Note。运行两个校验脚本结果：`ok: 18 note(s) tree and relative links verified`、`ok: 18 note(s) verified`。
- 本轮 5 篇对应的 Note 文件头三行均为 `# Agent Note: 专题 NN 推荐技术路线：…` / 空行 / `Status: implemented` / 空行；必备节 `## Problem`、`## Decision`、`## Alternatives considered`、`## Consequences` 齐全。
- 细节：`theme-06` 的 Note 在 `## Consequences` 之后追加了 `## 关联锚点与详实附录` 一节（verify 仍通过）；任务书格式只强制必备节、未禁止追加节，**判定为可接受**，但建议保留在文末、勿插入必备节之间（R1-14，仅记录）。
- 5 篇 Note 与报告正文结论一致（逐篇抽读开头 Problem/Decision 段）：03 首选"CPU 顺序确定型元素覆盖层 + 数据化反应表 + 活跃块分频"；06 首选"可见个体效用/权重 + 纯数据 Job + 阶段枚举 + 预留，宏观考虑式人生事件"；01 首选"阶段管线 + 分段冻结子种子 + 256² 粗格气候标量场 + 降序汇流 + 数据表群系，Tier 0/1 分级确定性"；04 首选"显式 SoA + 世代槽位 + 固定阶段 + 定向事件；ECS 仅视图；Actor 仅外围"；12 首选"L1 同构建同平台确定性 + 自有分层快照 + NWRP 命令回放"。均与正文裁决一致。

### 2.4 附录与 `EXTRA_INDEX.md` 登记（§8.4）

- `01-worldgen-terrain.appendix.md`：附录 A–F 结构完整，附录 E 有 68 行回读核验记录（≥30 条要求满足），已登记。
- `04-architecture-paradigms.appendix.md`：A1 逐项目行内容核验台账、A2 43 项目范式索引、A3 被否/实现摘录、A4 字数版本；已登记。
- `12-save-determinism-replay.appendix.md`：A–G 七节，含 105 条锚点台账、草案 12 逐节校核、desync/指纹/迁移测试伪代码、测试向量、未验证项；已登记。
- **登记缺口（R1-05，P1）**：截至 18:28，`EXTRA_INDEX.md` 有 16 条，而磁盘上有 18 篇 Note。未登记的 Note 为专题 **04、05、06、07、08、09、10、11**（01/02/03/12/14/16/17/18/19/20 已登记）。按 §8.4"每份额外文档都必须登记"，须由 master 或各专题追加单行，否则下游难以发现（尤其 06 是首批完成且本轮评级 A 的专题）。

---

## 3. 锚点抽检

### 3.1 全量解析结果

对 5 篇主报告与 3 篇附录的全部锚点做全量解析（含 basename 回退），结果：

- **文件存在且行号在文件范围内：100%**。没有发现指向不存在文件或越界行号的锚点（0 个 bad-range）。
- 锚点总数（唯一）：01=93（正文），03=91，04=181，06=141，12=178；附录 01=71、04=38、12=122。
- **非规范路径（简写/缩写）**：01 **0**；03 6 条（如 `src/Simulation.cpp`、`SnapshotDelta.cpp`、`TerrainCell.cs` 等省略子目录）；04 15 条（`.../` 省略号缩写，如表头已注明"完整路径见附录 A"）；06 29 条（短文件名，如 `think.rs:358-392`、`monster_ai.cpp:1224-1262`）；12 16 条（含 3 条 `…file` 缩写）。这些均能由 basename 唯一回退到正确文件，**不影响真实性，但脚本无法零歧义解析**；已列入 R1-06。

### 3.2 语义抽检（每篇 12–14 条，共 62 条）

结果：**62/62 全部通过**——文件存在、行号在范围内、所引符号/语义与报告陈述一致；**失配 0 条，失配率 0%**。明细见附录 A。抽检中几处值得记录的核验点：

- 01：`26-worldengine` 的 `precipitation.py:31-109` 确实只读 temperature 与自身噪声（README 的 rain shadow 未实现）；`04-songs-of-foss:sote/game/entities/world.lua:412-415` 确实是 `conifer/broadleaf/shrub/grass` 月度弛豫；`25-fantasy-map-generator` 的 `generation-pipeline.ts:38-85` 是 `{id, run}` 步表。
- 03：`20-powder-toy` 的 `Air.cpp:260` 为 `Air::update_air`；`Element.h:40-46` 含 `Weight/HeatConduct`；`FIRE.cpp:305` 为 `rng.chance(Flammable + pv*10.0f, 1000)`；`21-sandspiel:crate/src/lib.rs:180` 为 `tick(&mut self)`。
- 04：`19-citybound:cb_planning/src/lib.rs:753` 为 `pub trait PlanningLogic`、`:152` 为 `update_for`；`16-veloren:rtsim/src/rule/mod.rs:28` 为 `pub trait Rule`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:729` 为 `pub fn tick`；`28-cultivation-world-sim:phase_registry.py:135` 为 `SIMULATION_PHASES`。
- 06：`06-rim-rs:crates/rimworld_sim/src/work.rs:96-103` 为 `WorkSettings::effective`（非手动统一 3）；`07-keeperrl:monster_ai.cpp:1085-1101` 为 `ByCollective::getMove` 九步首命链；`14-space-station-14:HTNPlanJob.cs:39-60`、`HTNSystem.cs` 的 4 ms 队列锚点一致；`27-neighborly:plugins/default_events.py:607-725` 为 `GetDivorced`。
- 12：`13-widelands:src/logic/game.cc:1027-1032` 为 `Game::logic_rand()` 写 `SyncEntry::kRandom`；`18-cataclysm-dda:src/savegame.cpp:84` 为 `savegame_version = 40`；`08-dwarfcorp:WorldTime.cs:71` 确用 `ElapsedGameTime.Milliseconds`；`12-mindustry:SaveVersion.java:627` 为 `readContentHeader`。

### 3.3 符号命中启发式（对"证据锚点汇总"全表）

| 专题 | 计入锚点数 | 符号命中 | 命中率 | 说明 |
|---|---:|---:|---:|---|
| 01 | 69 | 69 | 100.0% | — |
| 03 | 70 | 69 | 98.6% | 唯一未命中 `21-sandspiel:crate/src/lib.rs:94-108`，实测该区间为 `SandApi::set` 方法体（符号名在更上方），锚点本身正确 |
| 04 | 155 | 155 | 100.0% | 5 条省略号缩写未计入（见 R1-06） |
| 06 | 96 | 94 | 97.9% | 未命中 2 条：`camera.rs:13-16`（`from_root_size` 在 30 行；`OFFSCREEN_UPDATE_RATE=15` 在 16 行，锚点正确）、`Select.cs:37-59`（区间正是 `Select.Run` 迭代器体，正确） |
| 12 | 119 | 117 | 98.3% | 未命中 2 条：`GameSave.cpp:2732-2777` 为 `serialiseOPS()`（自 1999 行起）末尾 OPS1 头，正确；`EntitySerializer.cs:38-43,102` 的 `PrototypeCache` 在 102 行，正确 |

**结论：无失配/虚构锚点。** 问题锚点清单为"0 条语义失配"；仅存在 R1-06 的规范路径问题与 06 中 `w03-keeperrl-wiki` 两处无行号锚点（见 §5）。

---

## 4. 事实与一致性检查

### 4.1 与已裁决事项（A-01…A-03、C-01…C-04、DR-01…DR-08）的冲突

| 裁决 | 相关专题 | 核对结果 |
|---|---|---|
| **A-01** 16 B/格；`state` 火/冰唯一权威；`flags` 移除火/冰位；`grazed/recover` 入暖层；`shadow` 派生；删独立 `river_flow`；`rsv→state` | 01、03（联动 04/12 引用字段） | **01 冲突（P0，R1-01）**：主文冲突 1 仍把 `flags` bit2(ICE)/bit4(FIRE) 当"优先"方案、把第 12 字节写作 `rsv`、并把 state 作为"若主进程采纳"的条件方案；附录 A.3/A.5 同样保留"两方案"。**03 一致**（16 B 已满、`state` 为火/冰权威、元素层不占基础预算）。 |
| **A-02** 稀疏元素覆盖层（4 B/格、活跃 32×32 块、4 KiB/块、独立 crate `wb_world::elem`、三接口 `HeatSources`/`water`/`Burns`、GPU 仅视觉） | 03（来源）、01 | 03 一致（P1/MVP 即此设计，含 `wb_world::elem` 归属）；01 未涉及，无冲突。 |
| **A-03** `p = v(m/s)/40` 概率门/冷却 | 03（来源）、01 | 03 一致（P1+冲突 7"每格最多 1 次移动/2–4 tick"、水 1/20、熔岩 1/80、烟 1/13.3）；01 无涉。 |
| **C-01** 个体 AI 分层（可见 ≤~2,000 效用+Job+阶段枚举+分桶 driver+预留；宏观/离屏人生事件须补冷却/互斥/候选索引/parent_event_id；HTN 仅关键个体 4ms/≤128；行为树仅局部；GOAP 零实现；有界匹配 ≤20；先匹配后移除；预留按 (owner, job_id) 释放） | 06（来源）、04、12 | 06 完全一致（K1 1–5、M1–M4、S1/S6）；04 在 §共识 13 引用 16-veloren/03-worlds 双层 LOD，与 C-01 不冲突；12 未涉个体 AI。 |
| **C-02** 术语纠偏（`07-keeperrl` ByCollective=固定优先级瀑布，不是行为树；效用≠GOAP；Context Steering=局部避障≠影响图；`06-rim-rs` ThinkTree=只读选择树） | 06（来源）、04 | 06 一致（锚点 20 明写"`ByCollective::getMove` 九步首命链"；K1 注"`07` 效用栈不得称 GOAP"；N3 注"影响图证据薄弱，只能作为自研设计"；ThinkTree 解释为"选择树"）；04 使用"行为树"指 `08-dwarfcorp` 的 `Act` 协程与 `18-cataclysm-dda` 的 behavior oracle、"ThinkTree 解释器"指 `06-rim-rs`，未发现把 ByCollective/效用栈误称为行为树或 GOAP，**一致**（仅首次出现未写"思考树（ThinkTree）"，见 R1-11）。 |
| **C-03** LOD 档位由逻辑固定或入档，不得由渲染相机决定；派生种子 + 累计 dt | 06（来源）、12、04、03 | 06 K4 一致；12 D12-08（新增 D9 不变量）一致；04 共识 C04-8 一致（稳定 ID+派生随机+全序）；03 活跃块为逻辑状态、非相机，无冲突。 |
| **C-04** I-01 脚本五条硬约束 | 04、06（来源） | 06 S6 逐条落地；04 的 `wb_script`（只读 `Observation`/`Intent`、fuel/内存/指令预算、确定性随机、无文件/网络、不直接改世界）与五条约束精神一致，未发现"每 tick 调脚本"或"脚本 VM 选型承诺"的表述。 |
| **DR-01…DR-08**（双层编号、唯一数字来源、六档状态戳、常量沿用、原型迁移门、证据等级、旧脚本） | 全部 | 5 篇均未引用前作 V1/V2 数字或"9600 万"等无据数字，未沿用 `MAX_TOWNS=48` 等禁用项；沿用 1 格=4 m、10 tick/s、400 tick/年（01 附录 B/12 §P2 等），与 DR-05 一致。**提醒**：各篇数字均未加六档状态戳【代码事实】/【推算】等，这是专题阶段惯例（以锚点代戳），但在 R1/R2 写入蓝图正文时必须按 DR-04 补戳并带 [依据]（见 §6）。 |

### 4.2 术语表（`TERMINOLOGY_GLOSSARY.md` K1 旧词→新词）核对

整体执行良好：五篇统一使用"逻辑刻（tick）/渲染帧""思考树/行为树""锁步（Lockstep）/状态同步（StateSync）""写戳（WriteStamp）""双缓冲""自动拼接（Autotile）""块元胞自动机（BCA）"等。发现的具体问题（均 P2，合并为 R1-11）：

1. **04 两处"帧同步"**：一处（`wb_app` 职责表）写"帧同步（可见实体才 spawn 为 Bevy 实体）"，此处意指"每渲染帧同步投影"，与术语表把"帧同步"归并为"锁步"的约定相冲突，建议改"每渲染帧投射/快照同步"；另一处为 12 证据地图"不是确定性帧同步"（34-worldbox-multiplayer 行），应写"不是确定性锁步（Lockstep）"。
2. **04 以原名"ThinkTree"首现**（一句结论/执行摘要/证据地图）：术语表要求首次出现写"统一词（原名）"，建议首次写"思考树（ThinkTree）"。
3. **06 避坑 14 句首"任务队列"**：术语表 T90 备注"勿把'任务队列'用作三者统称"，该处为泛指场景描述，可容忍；建议改为"工作池/工作队列"。
4. 其余抽查未见旧词混用；"行为树/思考树/效用栈/HTN"使用符合 C-02 口径；未见把 Context Steering 记作影响图、未见把 `07-keeperrl` 效用记作 GOAP。

### 4.3 推断标注与数字来源

- `[推断]` 使用次数：01=1、03=1、04=3、06=1、12=2（另有 `[归纳]`/`[综合推断]` 等）。抽查上下文均用于"未运行/未实测/二手转述"的合理处；未发现把 `[推断]` 写成确定事实的句子。
- 性能数字（TPT/SS14/Veloren/Thrive 等毫秒、TPS、上限）均来自源码常量或作者注释，各篇在"覆盖缺口"中明确声明"未运行、非实测"；12 明确区分"设计目标 vs 实测"，03 给 1024² 计算预算时标注"估算，需基准验证"。**符合要求**。
- 唯一需要留意的"二手转述"：12 D12-08 的 `01-ashfolk` 前作 bug 转引自草案 12（正文已标 `[归纳]`）；01 的 `w01-gleba-itch` 闭源自述已标"设计方向证据"。

### 4.4 跨篇一致性

| 议题 | 各篇口径 | 判定 |
|---|---|---|
| 02-gaia-maker `Planet::advance` 阶段数 | 03 写"12 阶段固定顺序"；04 写"28 个阶段函数"；01 证据锚点表写"advance 固定 11 阶段"；源 `src/planet/mod.rs:143-156` 为 `update()` + 11 个 `sim_*/advance` 调用 = 12；REPORT/SUMMARY 写"固定 12 阶段" | **不一致**：01 应统一为 12 阶段（R1-08）；04 应改"28 个模块 + advance 固定阶段"（R1-09） |
| 确定性等级命名 | 01 用 Tier 0（生成期跨平台逐位）/Tier 1（运行期同构建同平台同线程）/Tier 2（可选定点锁步）；12 用 L1（同构建同平台）/L2（跨平台全定点/自研数学） | 语义可映射但标签不同，**下游易误读为两套标准**（R1-04） |
| 火/冰权威字段 | 03 与 A-01 一致（state 权威）；01 仍以 flags 优先、rsv 占位 | **冲突**（R1-01） |
| LOD/相机 | 06 K4、12 D12-08、04 C04-8、05 INBOX 均主张"不得由相机决定模拟档位" | 一致 |
| 16 B/格预算与元素层 | 03、01 均按 16 B 基础 + 稀疏/懒分配；A-02 一致 | 一致（除 R1-01 的 fields 命名） |
| `12-mindustry` DEEP_DIVE 是否存在 | 12 覆盖缺口称不存在；04 附录索引引用 `DEEP_DIVE_netcode_entityc.md`；18:23:48 该文件已落盘（88 KB + part2 70 KB） | 12 的陈述**过时**（R1-03） |
| 05 分频注册表 vs 12 常量（10 tick/s、400 tick/年、`DAY_TICKS=240`） | 12 §P2 取 `TICK_HZ=10、TICKS_PER_YEAR=400`；与 05 INBOX 表一致 | 一致（建议融合时统一引用 05 表） |

### 4.5 单篇自相矛盾检查

1. **03 写戳位宽（R1-02，P1）**：冲突 4 推荐 `ElemCell { kind: u8, state: u8, aux: u8, stamp: u8 }`（4 B，每格 u8 写戳）；P2 写"generation 自增（u16 起步，避免 8 位回绕）"；M1 行动项写"`kind: u8`、`state: u8`、`aux: u8`、`stamp: u16`（或每格 4B + 块级 generation）"（u8×3+u16=5 B，与"4 B/格"矛盾）；MVP 结构体又是 `{kind, state, aux, pad}` + `ElemLayer.generation: u16`（块级）。四处口径并存，施工时会产生歧义。
2. **03 锚点数笔误（R1-07，P2）**：`## 证据锚点汇总` 导语写"以下 50 条均已回读"，实际表格 70 行。
3. **01 阶段数（R1-08，P2）**：见 §4.4。
4. **01 与 A-01 的"两方案"（R1-01/R1-15）**：主文冠以"裁决建议"，附录却写"若主进程采纳……若主进程不采纳……"，与 A-01 已裁决状态不符。
5. **12 缺口过时（R1-03，P1）**：见 §4.4。
6. **04 字数/锚点数自述（R1-12/R1-13，P2）**：04 头部称"110 余条源码锚点已回读"，正文锚点表实际 160 条；12 头部称"60 余条"，实际 123 条。不矛盾（上界口径），但建议改成与表一致以免审校脚本对不上。

---

## 5. 质量评估与逐条问题清单

### 5.1 评级与理由

| 专题 | 评级 | 深度/综合 | 独到裁决 | 可施工性 | 缺口诚实度 |
|---|---|---|---|---|---|
| 03 | **A** | 高：把 20/21/22/24/01/05/02/10/14/09/04/23/18/03/26/12/16/08 共 18 个项目的机制比到同一张表上 | 强：第 19 章元素覆盖层 MVP（结构/阶段/验收用例）、"三选一防重入"、"不照抄 TPT 等温化/LindA 每格 new" | 高：9 段伪代码 + 参数表 + M1–M5/S1–S5/N1–N4 带工作量风险 | 高：明列未运行项、估算项、只读摘要项 |
| 06 | **A** | 高：8 个核心项目源码级对比 + 30+ 条★直读 + 7 组冲突 | 强：三层决策默认架构、有界匹配 + 预留三件套 + 分桶 driver、把 KeeperRL 效用栈/Goblin 匈牙利/Neighborly 人生事件拼成自研接口 | 高：10 段算法/字段表（含核心数据结构字段表）+ 决策矩阵 + M1–M6/S1–S6/N1–N4 | 高：WorldBox 本体 AI 空白、GOAP/JPS/影响图降级、性能未实测 |
| 01 | **A**（含 P0） | 高：16 项目 + 27 条避坑 + 附录 A–F | 强：分层字段注册表（16 B+懒分配动态层）、Tier 0/1 分级确定性、flow_dir 唯一真源，并主动给 04/草稿 03 勘误 | 高：12 步管线参数表 + 5 段 Rust 伪代码 + 7 段策略表 + M1–M8/S1–S8（带周数） | 高：WorldBox 生成算法不可见、闭源 w01、DLL 无源码、PyPlatec 不可见均如实写 |
| 04 | **A** | 极高：27k 字、43 份 SUMMARY + 30 份 REPORT + 14 份深挖、11 组冲突 + 15 条共识 | 强："ECS 不当数据库、Actor 只做事务边界"的裁决；分层表 + 单一契约 crate `wb_api`；12 个 crate 的依赖红线 | 高：14 段伪代码（阶段骨架、事件队列、脚本边界、字段表等）+ 矩阵 + 推荐架构节 + M/S/N 行动项 | 高：运行时基准缺失、kay 外部 crate、I-01 零实现均标明 |
| 12 | **A-**（修正后 A） | 高：43 份 SUMMARY 通读 + 30+ REPORT + 附录 A–G 逐项目事实卡 | 强：对草案 12 的逐节校核与补丁；D12-04 帧级副作用补丁；D12-08 把"镜头/活跃块无关"上升为不变量 D9；NWRP/WBSV 格式 | 高：11 段伪代码/类型 + 决策矩阵 + 迁移测试矩阵 + desync bundle | 高，但缺口第 2 条已过时（R1-03） |

### 5.2 逐条问题清单（编号 R1-01…R1-15）

| 编号 | 专题/文件 | 优先级 | 问题（含证据） | 建议修法 | 建议责任 |
|---|---|---|---|---|---|
| **R1-01** | 01 主文冲突 1（约 L67–76）、摘要 L13、附录 A.2/A.3/A.5（L16–71） | **P0** | 与已裁决 **A-01** 冲突：正文以 `flags` bit2(ICE)/bit4(FIRE) 承载火/冰为"优先"、把第 12 字节写作 `rsv`，并把 state 写成"若主进程采纳"的条件选项；A-01 已定：`state`（位 0–1 火、2–3 冰）为唯一权威，`flags` 移除火/冰位，`rsv→state` | ① 主文冲突 1 第 2 点改为"TerrainBase 末字节为 `state`（A-01）；`flags` bit2/bit4 释放为备用；`grazed/recover` 入 2 B 懒分配 EcoDynamic（state 不再入动态层）"；② 附录 A.2 字段表 `rsv` 改 `state`；A.3 删除冰/火位并注明释放；A.5 删去"可选 state"行；③ 冲突 1 标题段标注"已按 `CONFLICT_ADJUDICATION.md` A-01 冻结"；④ 同步修改摘要与附录 A.1/A.7 内存核算（不再含 state 项） | 打回专题 01 子进程（若已退出则由 R1 融合子进程按 A-01 直接改） |
| **R1-02** | 03 主文冲突 4（L158）、P2（L215）、M1（L479）、MVP 结构（L510–522） | P1 | 元素单元写戳位宽四套口径：per-cell `stamp: u8`（冲突 4）/ `u16`（P2）/ `stamp: u16` 与 4 B 矛盾（M1）/ `pad: u8`+块级 `generation: u16`（MVP） | 定稿为一份：推荐"每格 4 B `{kind,state,aux,stamp:u8}` + 块级 `ElemChunk.generation: u16`；写戳判定用 `cell.stamp == (generation as u8)` 且每 256 代惰性清块或整块重置"，并同步 P2/冲突 4/M1/MVP 四处文本 | 打回专题 03 或 R1 融合时统一（不影响裁决，但影响 M1 施工接口） |
| **R1-03** | 12 覆盖缺口 §2 第 1 条（约 L882–884） | P1 | 称"任务提到的 `12-mindustry/DEEP_DIVE_netcode_entityc*.md` 在 reports/12-mindustry/ 中不存在"；但该文件已于 18:23:48 落盘（88 KB；part2 70 KB，18:22:39），且 04 附录索引已引用 | 更新该条：若已复核/引用则删去"不存在"；若未及复核，改为"成稿时可读（18:23 落盘），本稿未纳入逐段引用，后续可补" | R1 融合子进程（一条小修） |
| **R1-04** | 01 冲突 2 / §算法 7 与 12 D12-03、exec summary | P1 | 确定性等级命名不统一：01 用 Tier 0/1/2；12 用 L1/L2。两套标签语义可映射但未互引，下游/分册易并列引用造成"两套标准"错觉 | 在总纲确定性章节统一写：**生成期 Tier 0 = 跨平台逐位（哈希噪声+LUT+量化）**；**运行期 Tier 1 = L1（同构建/同平台/同线程数）**；**Tier 2 = L2（全定点/自研数学，P2 锁步预留）**；01 与 12 各加一句交叉引用（01"详见专题 12 D12-03"；12"与专题 01 Tier 0 衔接"） | R1 融合时在总纲统一（两篇正文可加互引一句） |
| **R1-05** | `synthesis/themes/EXTRA_INDEX.md` | P1 | 截至 18:28 有 16 条，而磁盘 Note 18 篇；未登记的 Note：**04、05、06、07、08、09、10、11**（§8.4 要求每份额外文档必须登记） | 由 master 或各专题在 `EXTRA_INDEX.md` 末尾追加单行（`- synthesis/themes/notes/... — 一句话 — 字数 — 专题 NN`）；至少补 06（本轮已审 A 档）与 04/12 配套 | master / 融合子进程；建议脚本化核对"磁盘 vs 索引" |
| **R1-06** | 04（15 条）、06（29 条）、12（16 条）、03（6 条） | P2 | 锚点为简写/缩略路径（`.../`、`…`、仅文件名），脚本解析需靠 basename 唯一回退；另 06 两处 `w03-keeperrl-wiki` 锚点（证据地图行 44 与锚点 #99）无行号 | R1 融合时用脚本按 basename 唯一匹配回填成完整 `project_id:path:line`（本次已验证全部可唯一回退）；`w03` 锚点改写为 `reports/w03-keeperrl-wiki/SUMMARY.md:数字` 或注明"Wiki 摘要，无行号" | R1 融合时脚本化修正（不改语义） |
| **R1-07** | 03 `## 证据锚点汇总` 导语 | P2 | 写"以下 50 条均已回读"，实际 70 行 | 改"以下 70 条" | 小修 |
| **R1-08** | 01 证据锚点表 #41（L481） | P2 | 写"02-gaia-maker `advance` 固定 11 阶段"，03/04/源报告为 12 阶段（`update` + 11 调用，`mod.rs:143-156`） | 改"12 阶段（含 update；11 个模块阶段函数）" | 小修 |
| **R1-09** | 04 摘要 L11、冲突 1 L286、§规模 L170 写"28 个模拟模块"（此处正确） | P2 | 摘要/冲突 1 写"28 个阶段函数"；源报告口径是"`src/planet` 28 个模块，`Planet::advance` 固定 12 阶段" | 改为"28 个模块 + `advance` 固定阶段" | 小修 |
| **R1-10** | 01/06/12 一句话结论 | P2 | 篇幅超"≤80 字"（01=90 字、06=86 字、12=122 字） | 各压一条 ≤80 字版本（正文首段保留详细版） | 小修 |
| **R1-11** | 04 L679、12 L35、04 首现、06 避坑 14 | P2 | 术语问题：① 04"帧同步"实指每渲染帧投影；② 12"不是确定性帧同步"未用"锁步"；③ 04 首次出现 ThinkTree 未写"思考树（ThinkTree）"；④ 06"任务队列"泛指 | ① 改"每渲染帧投射"；② 改"不是确定性锁步（Lockstep）"；③ 首现写统一词；④ 改"工作池/工作队列" | 小修（R1 融合或原专题） |
| **R1-12** | 04 头部 L3 | P2 | 称"110 余条源码锚点已回读"，正文表为 160 条 | 改为"160 条"（或"160 条锚点含 110 余条核心源码"） | 小修 |
| **R1-13** | 12 头部 L5 | P2 | 称"直接回读 repos/ 核验 60 余条源码锚点"，锚点汇总为 123 条 | 改为"120 余条"或注明口径（直读 vs 报告转引） | 小修 |
| **R1-14** | `theme-06` Agent Note | P2 | `## Consequences` 之后有附加节 `## 关联锚点与详实附录`；verify 通过、格式无碍，仅记录 | 保留（若严格按模板，可改名/并入文末"附"） | 记录，不必改 |
| **R1-15** | 01 附录 A.3 末段 / A.5 | P2 | 与 R1-01 同源：附录写"若主进程采纳……若主进程不采纳……"，未引用 A-01 裁决编号 | 与 R1-01 一并修正；在 A.1/A.3 引用 `CONFLICT_ADJUDICATION.md` A-01 | 随 R1-01 处理 |

> 另记录（非问题）：01/03/04/06/12 均未使用六档数字状态戳（DR-04）。专题阶段用"行内锚点"替代可接受；但任何被 R1/分册/蓝图正文转引的数字，必须在写入蓝图时补 `【代码事实】/【推算】/【未找到依据】` 等状态戳与 `[依据: …]`（DR-04 由 R2/R3 脚本检查）。

---

## 6. 对后续（尚在飞）专题的提醒清单

> 已同步写入 `synthesis/blueprint/INBOX.md`（追加条目）。

**A. 与其他已落地专题的交叉一致性（融合前自查）**

1. **字段注册表**：凡涉及每格字段，一律按 **A-01**：16 B 热层（`biome/elev/water/moist/temp/veg/tree/owner/state/flags/flow_dir/resource`）、`state` 为火/冰唯一权威、`flags` 不含火/冰位、`rsv→state`；`grazed/recover` 入 2 B 懒分配暖层；`shadow` 派生；不设独立 `river_flow`。不要重写"另一种 16 B 字段表"。
2. **元素层**：凡提到熔岩/油/酸/毒气/烟/蒸汽/沙泥/灰/冰/魔力腐化，按 **A-02** 稀疏元素覆盖层（`wb_world::elem`，4 B/格、活跃 32×32 块、经 `HeatSources`/`water`/`Burns` 三接口），不要把落沙/气压写成主世界逐格物理。
3. **扩散速度**：任何"每 tick 扩散一格"必须按 **A-03** 附换算 `p=v(m/s)/40`（1 格=4 m、10 tick/s）与概率门/冷却。
4. **个体 AI**：按 **C-01** 分层（可见 ≤~2,000 效用/权重+纯数据 Job+阶段枚举+分桶 driver+预留三件套；宏观/离屏人生事件必须带冷却/互斥/候选索引/`parent_event_id`；HTN 仅关键个体、4 ms 队列/128 配额；行为树仅局部动作壳；GOAP 零实现、JPS 仅一句建议、影响图低置信）。
5. **术语**：按 **C-02** 与术语表 K1——思考树（只读选择器）/行为树（局部动作序列）/效用栈/HTN；`07-keeperrl` ByCollective 不称行为树、效用不称 GOAP；Context Steering 是局部避障，不是影响图；tick 不叫"帧"；锁步不写"帧同步"。
6. **LOD 与确定性**：按 **C-03**——每实体 `update_rate`/离屏档位由逻辑固定或入档，**不得由渲染相机决定**；错峰用派生种子 + 累计 dt/`discrete_chance`；回放锁定同档位。专题 05 的"状态分区 LOD（Loaded/Settled/Periphery/Aggregated）"已入 INBOX，可直接引用。
7. **脚本/LLM**：按 **C-04** 五条硬约束——脚本仅扩展四类（只读条件/考虑项纯函数、权重数据、宿主事务内可回滚 Effect、类型注册元数据）；每 tick 核心循环不调脚本；不得直接改世界或持有实体引用；宿主给只读快照 + 派生 RNG + 限时限调用沙箱 + 降级；VM 选型只做离线评估。LLM 只在宏观决策边界提案，候选集 + 规则裁决 + 模板 fallback + 落档，不进每 tick 个体循环。
8. **架构裁决**：按专题 04——内核为显式 SoA + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列；不用 ECS 当数据库；ECS 只在视图层；Actor 只做外围服务/事务边界；契约层 `wb_api` 只增不改。
9. **确定性等级命名**：总纲统一采用"生成期 Tier 0（跨平台逐位）/运行期 Tier 1 = L1（同构建、同平台、同线程数）/Tier 2 = L2（全定点或自研数学，P2 锁步预留）"，各专题引用时不要另造第三套标签。
10. **数字纪律**：沿用 `1 格=4 米、10 tick/s、400 tick/年、DAY_TICKS=240、对照种子 135/136/3271`（DR-05）；不沿用 `MAX_TOWNS=48`、5 万–20 万抽象乡民、6 texel/格、16×16 营地锁区；引用前作数字只用 V2 20,000 步（EV-05）；所有数值写状态戳与 `[依据]`（DR-04）；原型结论按 DR-06 标 `[原型未迁移]` 或附 fixture+test。

**B. 体例与锚点卫生（本轮审校发现的共性问题，后续专题请直接规避）**

11. **11 个固定小节齐全**；`## 一句话结论` ≤80 字、`## 执行摘要` ≤600 字（中文字符计）；建议正文 ≥10,000 中文字（下限 8,000）。
12. **锚点一律写完整 `project_id:path:line`**，禁止 `.../`、`…`、仅文件名或省略子目录的路径；锚点汇总 ≥40 条且符号需落在行区间内（或 ±10 行），并在伴生 `*.appendix.md` 附回读台账。
13. **伪代码/公式 ≥5 段，冲突组 ≥4 且逐条回填 Gxx/Qxx 编号与"已核验/仍为推断/未验证"**；执行摘要给出明确首选路线与最大分歧裁决。
14. **Agent Note**：路径 `synthesis/themes/notes/implemented/architecture/2026-12-17-theme-<NN>-<slug>.md`；第 1 行 `# Agent Note:`、第 3 行 `Status: implemented`、第 5 行 `## Problem`，必备 `## Decision`/`## Alternatives considered`（≥2 个真实对手、先写最强论据）/`## Consequences`（收益+代价上限+重访信号）；完成后跑两条 verify 脚本并确保 `ok`。
15. **所有额外文件（appendix、Note、专项文档）必须登记 `EXTRA_INDEX.md`**；注意当前 04/05/06/07/08/09/10/11 的 Note 尚未登记（见 R1-05），新产出请顺手补登。
16. **报告头部自述数字要与表格一致**（锚点数、中文字数、阶段数），并在"来源报告与源码冲突时以源码为准"（如 02-gaia-maker 阶段数取 12、04 群系语义为"后匹配覆盖前者"、17-alice `NDEBUG` 预模拟分支以源码为准，见 INBOX）。
17. **未运行/未实测必须显式声明**；不要把源码常量、作者注释或 SUMMARY 转述写成"实测"；缺口要诚实到"哪一段没读、哪条锚点来自摘要"。
18. **引用他人前置结论前先看 `CONFLICT_ADJUDICATION.md` 与 INBOX 最新条目**（本轮 05/09/14 已追加多条新 finding；09 已纠正 17-alice 的 NDEBUG 预模拟；05 已给分频注册表与"状态分区 LOD"）。

**C. 本轮快照时其他专题的结构状态（18:26–18:29，仅结构扫描，未逐篇审校；R2 覆盖）**

- 章节齐全（11 个固定小节均有）：02（17,245 CJK）、05（10,365）、07（16,337）、09（11,544）、10（13,793）、11（16,663）、14（10,412）、18（14,841）、19（15,989）。
- 尚在写作/不完整：08（缺行动项/锚点/缺口）、13（缺选型/避坑/行动项/锚点/缺口）、15（同 13）、16（仅 4 节 / 5,488 CJK）、17（缺锚点/缺口）、20（分 6 个 part 文件尚未合并）。
- 建议 R2 对 02/05/07/09/10/11/13/14/15/16/17/18/19/20 逐篇做与本文相同口径的结构+锚点抽检，并优先核对它们与 01/03/04/06/12 五篇的交叉引用（尤其 05 分频表与 12 常量、13 数据/脚本与 C-04、14 联机与 12 D12-05、07 寻路与 C-01 的"JPS 零实现"声明）。

---

## 7. 审校局限

1. 审校在专题并发写作中进行，以 18:29 快照为准；本报告落盘后文件仍可能变化（尤其是被引 appendices 与尚未合并的 20 篇）。
2. 符号命中启发式是"文本包含"近似，不能替代逐行语义审查；故本轮辅以 62 条人工抽检（均通过），但对每篇数百条锚点未做到 100% 人工回读。各篇自报的"回读核验"（如 03 的 70 条、04 的 160 条、12 的 123 条）无法独立全量复核，只做了抽样与全量范围校验。
3. 未运行任何被调研项目，故无法判断性能/确定性结论的实测真伪；本报告只核对"报告所述与源码文本/裁决/术语是否一致"。
4. 对尚未落盘完整的专题（08/13/15/16/17/20 等）未做任何质量判断。

---

## 附录 A：锚点抽检明细（62 条，全部通过）

> 格式：专题 → `锚点`（所核符号/语义）。所有条目均回读 `repos/<id>/` 对应文件行，文件存在、行号在范围内、内容吻合。

**01（12 条）**：`16-veloren:world/src/config.rs:60-63`（`CONFIG: Config`，sea_level=140.0）；`04-songs-of-foss:sote/game/climate/climate-simulation.lua:244-247`（湿度 `dist_factor` 公式）；`25-fantasy-map-generator:src/model/generation-pipeline.ts:38-41`（`generationPipelineSteps`）；`05-stella-dei:src/simulation/planet.zig:1354-1357`（`sendWater` 的 `targetTotalHeight`）；`16-veloren:world/src/sim/mod.rs:2793-2796`（`get_biome` 阈值链）；`32-worldbox-mcp:docs/game-api-notes.md:15-17`（World singleton / `MapBox`）；`26-worldengine:worldengine/simulations/precipitation.py:31-34`（`_calculate`，只读 temp 与 rng）；`04-songs-of-foss:sote/game/entities/world.lua:412-415`（植被月度弛豫）；`20-powder-toy:src/SimulationConfig.h:10-13`（`CELL=4/CELLS=153×96`）；`03-worlds:Assets/Scripts/WorldEngine/World.cs:4529-4531`（`GenerateTerrainBiomes`）；`04-songs-of-foss:sote/libsote/world.lua:432-434`（`true_elevation_for_waterflow`）；`05-stella-dei:src/simulation/planet.zig:1249-1252`（`equilibriumVaporPressures` 表）。

**03（12 条）**：`20-powder-toy:src/simulation/Air.cpp:260-263`（`Air::update_air`）；`20-powder-toy:src/simulation/Element.h:40-43`（`PhotonReflectWavelengths/Weight/HeatConduct`）；`09-goblin-camp:Source/Eden/Map.cpp:510-512`（`Map::CalculateFlow`）；`20-powder-toy:src/simulation/elements/FIRE.cpp:304-306`（`rng.chance(Flammable + pv*10, 1000)`）；`04-songs-of-foss:.../calculate-waterflow.lua:51-52`（`process_tile_waterflow`）；`14-space-station-14:Content.Shared/Atmos/GasMixture.cs:18-20`（`GasMixture` 部分类）；`09-goblin-camp:Source/Mechanism/Water.cpp:70-73`（`WaterNode::Update` 惰性计数）；`24-alien:source/Engine/Impl/Kernels/Entities.cuh:664-667`（`struct alignas(32) Object`）；`21-sandspiel:crate/src/lib.rs:180-183`（`pub fn tick`）；`20-powder-toy:src/simulation/Simulation.cpp:2446-2449`（热传导 `HeatConduct*gel_scale, 250`）；`22-sands-of-rust:src/cell.rs:29-31`（`pack_rgba`）；`20-powder-toy:src/simulation/Simulation.cpp:2446-2506`（8 邻域热容加权）。

**04（12 条）**：`14-space-station-14:.../EntitySystem.cs:156`（`QueueLocalEvent`）；`10-project-porcupine:.../JobQueue.cs:114`（`GetJob`）；`19-citybound:cb_planning/src/lib.rs:753`（`PlanningLogic`）；`18-cataclysm-dda:src/activity_actor.h:18`（`class activity_actor`）；`19-citybound:cb_planning/src/lib.rs:152`（`update_for`）；`01-ashfolk:src/workers/simulation-worker-api.ts:131`（`createSimulationWorkerApi`）；`16-veloren:rtsim/src/rule/mod.rs:28`（`trait Rule`）；`06-rim-rs:crates/rimworld_sim/src/sim.rs:729`（`pub fn tick`）；`28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135`（`SIMULATION_PHASES`）；`25-fantasy-map-generator:SUMMARY.md:5-7`（架构范式行）；`reports/05-stella-dei/REPORT.md:386-402`（范式段）；`31-neomodloader:services/ModEnablePlan.cs:5`（`ModEnablePlan`）。

**06（14 条）**：`06-rim-rs:crates/rimworld_sim/src/work.rs:96-99`（`effective` 非手动=默认）；`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-789`（Follower 视觉子集注释）；`01-ashfolk:src/simulation/society/work-planner.ts:216-219`（`chooseWork`）；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`（`SIMULATED_TICK_SKIP=10`）；`27-neighborly:src/neighborly/systems.py:782-785`（`LifeEventSystem`）；`02-gaia-maker:src/planet/mod.rs:54-57`（`struct Tile`）；`27-neighborly:plugins/default_events.py:607-610`（`GetDivorced`）；`14-space-station-14:Content.Shared/DoAfter/DoAfter.cs:14-17`（`DoAfterId`）；`11-porcupine-fork:.../Inventory.cs:110-113`（`AvailableInventory`）；`15-ss14-docs:.../npcs.md:112-114`（Context Steering 12 方向）；`20-powder-toy:src/simulation/elements/FIGH.cpp:62-65`（`update` 状态机）；`01-ashfolk:src/simulation/society/decisions.ts:225-228`（`decideJob`）；`07-keeperrl:monster_ai.cpp:1085-1088`（`ByCollective::getMove` 首命链）；`03-worlds:.../ModDecision.cs:191-194`（`AutoEvaluate` 加权随机）。

**12（12 条）**：`03-worlds:.../World.cs:618-620`（`Synchronize`）；`07-keeperrl:pretty_archive.cpp:130-133`（`parseDefs`）；`01-ashfolk:src/simulation/saved-world.ts:335-338`（`hasLandChanged`）；`25-fantasy-map-generator:src/services/io/auto-update.ts:131-134`（版本比较/迁移辅助）；`17-project-alice:tests/determinism_tests.cpp:240-243`（`do_fill_unsaved_values_test`）；`12-mindustry:.../SaveVersion.java:627-630`（`readContentHeader`）；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-28`（评语持久化理由）；`18-cataclysm-dda:src/savegame_json.cpp:721`（`savegame_loading_version <= 31`）；`18-cataclysm-dda:src/savegame.cpp:84`（`savegame_version = 40`）；`13-widelands:src/logic/game.cc:1027-1030`（`logic_rand` 写 `kRandom`）；`08-dwarfcorp:.../WorldTime.cs:71`（`ElapsedGameTime.Milliseconds`）；`27-neighborly:.../simulation.py:516-519`（`to_json` 导出）。

## 附录 B：文件时间线（节选，证明快照）

- 18:11:00 03 主报告定稿（85,911 B）。
- 18:13:52 06 主报告定稿（91,185 B）。
- 18:17–18:19 01 主报告与附录两次增长至 92,622 / 30,982 B（18:19:54 / 18:18:52）。
- 18:17:52→18:25:23 04 主报告自 84,044 B 增长至 192,410 B；18:23:34 04 附录落盘。
- 18:17:38→18:21:57 12 主报告自 34,326 B 增长至 136,516 B；18:24:29 12 附录落盘。
- 18:23:48 `reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` 落盘（88,493 B），使 12 的缺口陈述过时（R1-03）。
- 18:27–18:29 运行 Note 校验脚本（18 篇，双 `ok`）；18:29 快照完成。
