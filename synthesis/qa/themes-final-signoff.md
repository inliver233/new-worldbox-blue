# 专题 R2 修复后最终签核（themes-final-signoff）

- 日期：2026-12-18｜性质：只读审校/收口；唯一写入为本报告、`themes-final-signoff-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 追加 1 条；未改动任何专题、附录、Note、`EXTRA_INDEX.md` 或契约文件。
- 审校对象：`synthesis/themes/01…20*.md`（20 主文 + 4 附录：01/04/10/12/15/20 共 6 附录）、`synthesis/themes/notes/`（20 篇）、`synthesis/themes/EXTRA_INDEX.md`。
- 权威对照：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（12-18；下文“R0 Lxxx”为盘上行号）、`r0-v031-changes.md`、`SHARED_CONTEXT.md` §9–§14（M-01…M-11）、`CONFLICT_ADJUDICATION.md`（A/C/D/DR/§E）、`evidence-ledger.md` v1.2、`PERF_BUDGET.md` v1.1、`prototype-results*.md`（sim-core / script-bench / content-schema / render-demo / pixelfx + 后续 addenda）。
- 基线：`theme-review-round1.md`（R1-01…R1-15，01/03/04/06/12 已审）、`theme-review-round2.md`（R2-01…R2-22，15 篇）、`theme-*-fix-log.md`（01/02/07/10/11/13/15/17/20 共 9 份）。
- 快照时序：02 19:06、10 19:05、15 19:05、17 19:05、20 19:09、13 19:10（19:57 再改 R0 v0.3 头注）、07 19:12、11 19:15（含 19:11 补记）、12 19:50（R0 v0.3 对齐）、01 18:41；05/08/09/14/16/18/19 仍为 18:19–18:29 首版（**R2 后未再修订**）；R0 v0.3.1 与新增 bench addenda（`prototype-results-weather-elem/ai/economy/worldgen/lod/net/save/ecosystem/multiscale/render-ext.md`、`prototype/path-bench/results` 19:28–20:41）晚于全部专题成稿。
- 分级沿用 Round 2：P1＝与 R0 权威/裁决直接矛盾或事实性旧句，定稿前必须修；P2＝口径/术语/锚点格式/版本标签/日志小修。

---

## §0 总览表（20 篇）

| 专题 | R2 评级 | R2-01…22 相关闭合 | R0 v0.3.1 滞后命中（必须修） | 最新实测/裁决引用 | P1/P2 | **最终状态** |
|---|---|---|---|---|---|---:|---|
| 01 worldgen-terrain (+附录) | R1 A | 不在 R2 范围（R1-01/04/06 已修；R1-08 已修；R1-10 未修） | **TH-01（P1）**：11 字段布局（resource 移出、1 B padding、state bit4–7 保留）与 R0 C-01 12 字段冲突 | 未引新 bench（生成期章节，正常） | 1 / 1 | **需小修** |
| 02 ecology-biomes | A- | R2-01 **PASS**；R2-13/14 **PASS** | 0（`flags.FIRE/ICE/rsv/TerrainBaseCell`=0） | 未引 EV-P/PB（无性能数字） | 0 / 1 | **可冻结** |
| 03 cellular-automata-grid-physics | R1 A | 不在 R2 范围（R1-02 未落实） | **TH-02（P1）**：`ElemCell{kind,state,aux,stamp}`/`stamp:u16` 与 R0 C-01/W-02 `kind+aux+temp_cx10` 冲突 | 未引新 bench | 1 / 1 | **需小修** |
| 04 architecture-paradigms (+附录) | R1 A | 不在 R2 范围（R1-06/09/11/12 口径仍见残余） | `wb_engine` 1 处（TH-20） | 未引新 bench | 0 / 1 | **可冻结** |
| 05 simulation-loop-scheduling | A- | R2-09 **FAIL**、R2-10 **FAIL**、R2-14 **FAIL**、R2-17 **FAIL** | 0（4096 桶已写） | 未引 EV-P/PB | 0 / 1 组（4 子项） | **可冻结（P2 清理 TH-06）** |
| 06 agent-ai-jobs | R1 A- | 不在 R2 范围（R1-10 未修、R1-11④ 未修） | 3 数字前缀（TH-21） | 未引 | 0 / 1 | **可冻结** |
| 07 pathfinding-spatial-index | A- | R2-02 **PASS**、R2-05 **PASS**、R2-13 **PARTIAL** | 0 | EV-P07…P12、PB、ledger（✓ 带 `[原型未迁移]`） | 0 / 1 | **可冻结** |
| 08 civilization-politics | A | R2-13 **FAIL**、R2-18 **FAIL** | 4 数字前缀；Field 9 B/格 未登记派生（TH-08） | 未引 | 0 / 1 组 | **可冻结（P2 清理 TH-08）** |
| 09 economy-trade-production | A | 无单篇 R2 修订项（仅 R2-19） | `Potion` 与 M-07-1 冲突；`SystemId::Economy`（TH-09） | 未引新 economy-bench | 0 / 1 | **可冻结** |
| 10 evolution-alife (+附录) | A- | R2-08 **PASS**、R2-22 **PASS**、R2-05 **PASS** | 0（12ms 仅纠偏注） | EV-P01…P16/script-bench（✓）；"script-bench 未分配 EV-P"已过时（TH-10） | 0 / 1 | **可冻结** |
| 11 performance-parallel-gpu | A- | R2-02 **PASS**、R2-05 **PASS**、R2-11 **PASS**、R2-13 **PASS** | 0（`planning 1.00` 仅 1 处历史说明 L624） | EV-P01…P16（✓ 带戳） | 0 / 1 | **可冻结** |
| 12 save-determinism-replay (+附录) | R1 A- | 不在 R2 范围（R1-03/10/11/13 未全修） | 0（已按 R0 v0.3 改写） | save-bench 23.2/93.7 ms（✓ M-08-2 带戳） | 0 / 0 | **可冻结** |
| 13 data-driven-modding-reverse | A- | R2-03 **PASS**、R2-04 **PASS**、R2-05 **PASS**、R2-13 **PARTIAL**、R2-17 **PARTIAL** | 45 数字前缀 + 4 `w06:` 短前缀；ThinkTree 首现（TH-12） | prototype-results/script-bench（✓）；"尚无 EV-P"表述未随 v1.2 更新 | 0 / 1 组 | **可冻结（P2 清理 TH-12）** |
| 14 multiplayer-networking | A- | R2-12 **FAIL**、R2-13 **FAIL**、R2-17 **FAIL** | **TH-03（P1）**：`H=50` 每 50 tick 全图 `world_hash`（L81/257-258/261/321/331/603 + Note:16） | 未引 net-bench（后置） | 1 / 1 组 | **需小修** |
| 15 combat-health (+附录) | A | R2-08 **PASS**、R2-17 **PASS**；R2-20 未做（可选） | 0 | 未引 EV-P/PB | 0 / 1（可选） | **可冻结** |
| 16 social-simulation-narrative | A- | R2-14 **FAIL**、R2-15 **FAIL**、R2-17 **FAIL**；R2-08 备注未做 | 0（L0/L1/L2 标签未按 R0 v0.3 统一 LOD0–3） | 未引 | 0 / 1 组 | **可冻结（P2 清理 TH-15）** |
| 17 llm-agent-world-sim | A- | R2-06 **PASS**、R2-05 **PASS** | 0 | script-bench / EV-P（✓）；对 PB/ledger/R0 的“仍写不存在”陈述已过时（TH-16） | 0 / 1 | **可冻结** |
| 18 map-generators-editors | A- | R2-12 **FAIL**、R2-13 **FAIL**、R2-14 **FAIL**、R2-17 **FAIL** | 67 数字前缀；`imex` 路径 3 处缺子目录；A-01 误引（TH-17） | 未引新 worldgen-bench | 0 / 1 组 | **可冻结（P2 清理 TH-17）** |
| 19 rendering-ui-god-tools | A | R2-07 **PARTIAL**（待主进程 R0-OPEN-12）；R2-14 **FAIL** | **TH-04（P1）**：L82 “相机驱动模拟 LOD”+L18 证据行，违 C-03/D-02/R0 硬规则⑥ | 未引 render-ext/新 bench | 1 / 1 | **需小修** |
| 20 engineering-pitfalls (+附录) | A- | R2-04 **PASS**、R2-16 **PASS**、R2-17 **PASS**、R2-22 **PASS**、R2-13 **PASS**、R2-20 **PASS**、R2-05 **PASS** | `wb_testkit`；"script-bench 尚未分配 EV-P 号"（TH-19） | EV-P01…P16（✓ 带戳）；PB v1.0/ledger v1.1 版本标签过时 | 0 / 1 组 | **可冻结** |

**签核结论**：**可冻结 16 篇**（02/04/05/06/07/08/09/10/11/12/13/15/16/17/18/20，均无 P1，仅 P2 清理项）；**需小修 4 篇**（01、03、14、19，各 1 条 P1 残留，均为单点机械改）；**需打回 0 篇**。残余 **P1 = 4（TH-01…TH-04）**、**P2 = 18（TH-05…TH-22）**。

---

## §1 Round 2 问题逐条关闭验证（R2-01…R2-22）

| 编号 | 级别 | 专题 | 判定 | 行号证据（当前盘上） |
|---|---|---|---|---|
| R2-01 | P0 | 02 | **PASS** | `02:117` 改 16 B 12 字段零填充 + `state` 唯一权威；`02:197-216` `TerrainBase` 12 字段（`resource`@1、`flags`@9 无火/冰位、`flow_dir`@10 高3向/低5级、`state`@11 位0-1火/2-3冰/4-7 stage、`owner`@12-15）+ `size_of==16/align==4` 断言；`02:312-336` 只写 `state.fire/stage`；`02:394-396` 读 `state.ice`；`02:507` 冲突/R1 行；与 R0 L63–77 / C-01/STATE 逐字节一致；`TerrainBaseCell|flags.FIRE|flags.ICE|\brsv\b|bit2 ICE|bit4 FIRE`=0。fix-log 与正文一致（唯一小疵：`:197/:507` 仍写"CONTRACTS-R0 v0.1"，见 TH-05） |
| R2-02 | P1 | 07/11 | **PASS** | 07：`:15` 规划 4u 0.30+4p 0.50、PathQueue 1.0 ms 峰值上限；`:325-327` `PATH_TYPICAL_US=300/PATH_PEAK_US=500/PATH_GUARD_US=1000`；`:361,438,443,537`；`PATH_TICK_BUDGET`=0。11：`:3` 头注、`:177`、`:321`、`:394` 八阶段常规/峰值两列（规划 0.50/0.80=4u 0.20/0.30+4p 0.30/0.50；环境 0.55/1.10；合计 2.32/4.00）；`:624` 仅 1 处历史说明"R1 13 章曾按 19:07 版写 planning 1.00=0.30+0.70，须回改"（非现行口径，见 TH-11 可选清理）。与 R0 §4.2/STG-4/STG-4P/GATE-08 一致；两篇 fix-log（含 11 补记）与正文一致 |
| R2-03 | P1 | 13 vs 12 | **PASS** | 13 `:168` F3 固定 `mod_data` 段对齐〔R0:C-03/SAVE-20〕、Mod pin 归 SAVE-17 `mods`、补丁归 SAVE-19 `patches`；`:3` 头注写"段 20/17/19 为对应行"；全文无"段 12"残留；12 `:416` SAVE-17 `mods`、R0 L604 段 17/19/20 一致；无硬编码冲突 |
| R2-04 | P1 | 13/20 | **PASS** | 13 `:154` F1③ 改 deferred（不建 `wb_script`、不公开 ABI、类型/文档级端口预留、重访 4 条件、C-04 五约束），`:72` C5、`:672` deferred 事项、`deferred` 42 处；20 `:109`、`:438` 决策树、`:560` NICE-4 改 deferred 并引 `I-01 verdict.md`；两篇均引 `verdict.md` 与 §E；fix-log 与正文一致 |
| R2-05 | P1 | 07/11 + 全 15 篇 | **PARTIAL** | 07/11 **PASS**：07 `:15,540,633-634,654`（EV-P07…P12、`prototype-results.md:35-42,57-76`、`PERF_BUDGET.md` 锚点 56、`CONTRACTS-R0.md` 锚点 57）；11 `:3,428,619,624`（EV-P01…P16 全表、旧"尚未产出"=0）。10/13/17/20 亦已回链（10 `:705,729` + 附录 D.3；13 `:22-24`；17 `:129,740,762`；20 `:136-137,548,720`）。**其余 9 篇（02/05/08/09/14/15/16/18/19）`PERF_BUDGET`/`EV-P` 命中 0**：其中 7 篇无性能预算数字属 N/A；19 的渲染预算（`:150,159,162`）仍引 `ext-research`/RD-17 而未引 `PERF_BUDGET.md` §3.4 与 EV-P17…P24（P2，见 TH-18） |
| R2-06 | P1 | 17 | **PASS** | 17 `:740` 覆盖缺口第 7 条改为"I-01 已产出并裁决（exploration/debate/verdict；B adopted、C-lite/D deferred；不建 `wb_script`、不公开 ABI）"；`:65` 新增"与 CONTRACTS-R0 对齐核验"；`:762-763` 附录索引列 I-01 三文件；"为空目录/当前为空"=0；fix-log 与正文一致 |
| R2-07 | P1 | 19 | **PARTIAL** | 19 未改（mtime 18:26）：`:190-192`（切自研 2000 实例阈值）、`:209-211`（LOD 阈值三套/截图基线 3.5/14/48）仍为"裁决建议"；`C-04/RENDER-05` 仅冻结阈值（R0 L736）；`R0-OPEN-12` 仍开，截图基线/2000 阈值/蓝图 10 §9.3 待主进程裁；19 侧建议本身与 M-03/M-09 T-04 不冲突，维持"待裁决"，非主题错误 |
| R2-08 | P1 | 10/15/16 | **PASS**（16 备注未改） | 10：`:40`/`:113` 06 相机分频标**反例**；`:165`/`:430`/`:477`/`:552` 改持久分区 `Loaded/Settled/Periphery/Background` + 派生种子/累计 dt，相机只影响渲染。15：`:13`、`:178-189` 新增 §裁决前置 `SimZone→HealthLOD/CombatLOD` 映射 + `FocusMark`；`:196,203,402-412,561,564,621` 去"镜头内"；`镜头内|同屏|可见个体`（LOD 语境）=0；附录 §B、Note 同步。16 `:127` "相机 LOD 不得改变结果"已明确，L0"在场"澄清（可选）未做（并入 TH-15） |
| R2-09 | P2 | 05 | **FAIL** | 05 未改：`G14`=0（仅 `:82` G02、`:94` G10、`:125` G16）；内容已覆盖但编号未回填（TH-06a） |
| R2-10 | P2 | 05 | **FAIL** | 05 `:92` 五态 `Loaded/Settled/Core/Periphery/Aggregated`、`:451` 四态 `Loaded/Settled/Periphery/Aggregated` 未统一，且与 D-02/R0"模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）"不一致（TH-06b） |
| R2-11 | P2 | 11 | **PASS** | 11 `:127` 注明"压力档为压力基准，仅本档显式标注，非产品验收阈值"；`:392` 表行"压力（基准）"；与 R0 v0.3.1 `C-04/TIER-04`（抽象人口 200,000 仅本档显式标注）一致 |
| R2-12 | P2 | 14/18 | **FAIL** | 14 `:7` 一句话结论 CJK=101、18 `:7` CJK=117（均 >80；其余 13 篇 37–78）；未修（TH-13a / TH-17a） |
| R2-13 | P2 | 07/11/14/20/13/18/08/02 等 | **PARTIAL** | 已修：20（0/0/0）、02（0）、11（0/0）。残余（脚本计数）：13 数字前缀 45 + `w06:` 4（`:490,492,501,513`）；18 数字前缀 67；14 省略号 9（`:21,24,109,111,115,471,490,496` 等）；08 数字前缀 4（`:760` 等）；07 省略号 3（`:413,453,550`）；06 数字前缀 3（`:411-412,433`）；04 省略号 16+1；19 省略号 1（`:217`）（并入 TH-07/12/13/17/20/21） |
| R2-14 | P2 | 02/05/16/18/19 | **PARTIAL** | 已修：02（`:28,90,604,615` → `replenish_resources.rs:11-45`、`chop-job.ts:13-21,46-81`）。残余：05 `:542` `time_queue.cpp:195-232`（文件 231 行）；16 `:32-34,551,563,632,636,645` 5 处越界 1–7 行；18 `:74,369,446` `26-worldengine:imex/__init__.py:52-167` 缺 `worldengine/`（锚点表 `:511` 正确）、`:569` `architecture_rules.yaml:140-150`（文件 148 行）；19 `:584` `performance.ts:8-12,56-64`（应 `:53-61`）（并入 TH-06d/15/17/18） |
| R2-15 | P2 | 16 | **FAIL** | 16 未改：`Q21|Q24|Q25`=0，无"预扫描疑点回填"表（内容已在 `:71,:200,:462,:555` 覆盖）（TH-15） |
| R2-16 | P2 | 20 | **PASS** | 20 `:283-291` 测试层改 `T0–T9`（注明"确定性分级另用 D-02 的 L1/L2/L3"）、`:575` 同步、`:537` MUST-4 改 D-02 三级；`Tier`/`L0–L9`=0；`C-02 基线`=0 |
| R2-17 | P2 | 05/14/20/13/16/18/15 | **PARTIAL** | 已修：20 `:504` 改"锁步（Lockstep）"；15 `:238` `exposure: u8` 明确"状态效果/旁表，不扩 4 B ElemCell"。残余：05 `:357`"逻辑帧 50ms"（另 `:420`"逻辑帧只拿一次锁"）；14 `:178`"Q7（Mindustry 是否帧同步）"；13 `:34`、16 `:29` ThinkTree 首现未写"思考树（ThinkTree）"；18 `:96` 仍把 1024² 方形瓦片引作"共享上下文 A-01"（应为 DR-05/§1 或 R0） |
| R2-18 | P2 | 08 | **FAIL** | 08 `:66,166,261,541` 仍写"与 16 B/格预算共用，需在架构笔记登记"，未标"派生/按块懒分配缓存层"（D-01/R0 C-01/K-05）（TH-08） |
| R2-19 | P2 | 全部 | **PARTIAL** | DR-04 风光戳仍稀疏：`【…】` 计数 11=1、12=4、13=3、17=1、20=4，其余 15 篇=0；R0 引用（`〔R0:…〕/CONTRACTS-R0`）仅 02(10)/07(60)/11(29)/12(40)/13(23)/17(4)/20(4)/10(附录 4)；10/20 新增【原型实测·开发机】+`[原型未迁移]`（合格）→ 系统性项，融合/分册时统一批处理（TH-22） |
| R2-20 | P2 | 15/20 | **PARTIAL** | 20 附录 B 头 `:56` 已加"格式说明（R2-20）"；15 附录无格式说明（可选，TH-14） |
| R2-21 | P2 | 05/06/15/16 vs D-02 | **PARTIAL** | R0 v0.3 冻结"模拟档位 `LOD0–LOD3`、测试层 `T0–T9`"：15 已映射 `SimZone→LOD0–3`（PASS）；16 仍 `L0/L1/L2`；05 仍状态名 `Core/Aggregated`；06 用"双层 LOD"+相机 LOD 作反例（并入 TH-06b/15） |
| R2-22 | P2 | 10/20 | **PASS** | 10 `:37,155,564` 改"8ms/60Hz（源码 `Pathfinder.java:26-28`；旧报告 12ms/30FPS 已按 D-06 纠偏）"；20 `:183` 同；两篇"12ms"仅存于纠偏说明 |

**合计**：**PASS 9**（R2-01/02/03/04/06/08/11/16/22）；**PARTIAL 8**（R2-05、R2-07、R2-13、R2-14、R2-17、R2-19、R2-20、R2-21）；**FAIL 5**（R2-09、R2-10、R2-12、R2-15、R2-18）。P0 全部关闭；P1 关闭 5/6（R2-05 部分回链；R2-07 待主进程裁）；FAIL 全部为 P2。

---

## §2 R0 v0.3.1 新口径滞后扫描（逐篇，主文 + 附录 + Note）

| 检查词（应→新） | 命中总数 | 逐篇命中 | 判定 |
|---|---:|---|---|
| `planning 1.00` / `0.30+0.70`（应 0.80=0.30+0.50） | 1 | 11:624（**历史说明**"R1 13 章曾按 19:07 版写…，须回改"）；主文/Note 现行口径=0 | **非残留**（可选改"（已作废）"，TH-11） |
| `1024 桶`（应 4096） | 4 | 01:32,287；18:37,50（均为 `13-widelands` 直方图均衡 **1024 桶**项目事实，非时间轮）；时间轮语境=0（11/05 已 4096；05:446 两级轮/P3） | 非残留 |
| `96 B/chunk`（应 768） | 0 | — | 通过 |
| `ctr`（应 `salt`） | 0 | — | 通过 |
| `3×2048²`（旧纹理口径） | 0 | — | 通过 |
| `20–28 段`（旧存档段） | 0 | — | 通过 |
| `wb_engine`（无独立 crate，装配在 `wb_app`） | 1 | 04:681 | **必须修（P2，TH-20）** |
| `wb_replay` | 0 | — | 通过 |
| `wb_testkit`（不在 R0 13 active crate） | 1 | 20:576 | **必须修（P2，TH-19c）** |
| `wb_script active` / "P3 可选 WASM" | 0 | 13/20 全为 deferred/不建/保留名语境；17/20 的 `wb_script` 仅"不建/保留" | 通过 |
| 旧 `SystemId` 自造名 | 6 | `SystemId::Elem` 03:388,418（应 `ELEM`）；`SystemId::Economy` 09:390（应 `ECONOMY`）；`SystemId::Narrative` 17:136,494,595（应 `NARRATIVE`）；`SystemId::NAMING` 08:455 合法（SYS-0083） | **必须修（P2，TH-23）** |
| `H=50 world_hash`（应 StateHash@50、world_hash@400/命令） | 3 | 14:81,257-261,331,603 + Note-14:16 | **必须修（P1，TH-03）** |
| 旧 16 B 字段表（`resource` 移出/`rsv`/11 字段/padding/state bit4–7 保留） | 01 多行 | 01:13,72-74,311-321；01 附录:11,14,28,31,40-47 | **必须修（P1，TH-01）**（02 已 0 残留） |
| 旧 `ElemCell` 4 B 布局（`state,aux,stamp`） | 03 多行 | 03:158,216-219,377-378,398,479,513-515 | **必须修（P1，TH-02）** |
| 旧 `HASH` 每 50 tick 全图 / 相机模拟 LOD | 见 TH-03 / TH-04 | 19:18,82-83 | **必须修（P1，TH-04）** |

**必须修（P1）残余 4 项**：TH-01（01）、TH-02（03）、TH-03（14）、TH-04（19）；**必须修（P2）6 项**：TH-19c、TH-20、TH-23（+TH-09 的 Potion、TH-12 锚点、TH-17 等见 §5）。

---

## §3 与最新实测/裁决一致性

### 3.1 新 bench addenda 引用情况（19:28–20:41 落盘，晚于全部专题）

| 实测来源 | 关键数字（摘要） | 专题引用 | 结论 |
|---|---|---|---|
| `prototype-results-weather-elem.md` | 2b 网格 1024² dense 64k：4.956 ms（P95 5.987，超 0.5–0.6 ms 预算 ≈9–10×）；scattered 64k 8.779 ms；粗格 16k 0.260/64k 1.055 ms；天气 wx P95 ≈0.135 ms；建议 1024² 活跃元素上限降至 ~8k–12k 或调 2b 峰值 | **0 篇** | 未引用 → 需 R3/蓝图 11/19/03 回写（GAP-P15 已"不达标"）；不判专题错 |
| `prototype/path-bench/results` | 短距 P50 28.05 µs / P95 68.90 µs；长距成功 P50 2.31–2.42 ms；长距 2048 耗尽 P50 275.8–277.7 µs；CSR 半径查询 P50 200–400 ns（N=2000）；流场 6.08→10.26 ms 等 | **0 篇** | 未引用；主题 07 引 EV-P10/P11（8.6 µs/381 µs）为"sim-core 256²"口径，已被 path-bench（1024²/CSR 真口径）更新；需在 R3 回写，**不构成与 R0 矛盾**（07:540 已标 384 仅适配短距待验证） |
| `prototype-results-ai.md` | 2000 决策 45.1 µs（think_rate=1）/9.7 µs（5）/4.7 µs（10）；占 4u 0.30 ms 15%/3.2%/1.6% | 0 篇 | 未引用（EV-P 未分配，EV-P36+ 预留） |
| `prototype-results-economy.md` | T0–T3 全量 0.19–1.42 µs/tick；`bench_price_200x8` 18.39 µs（占 80 µs 23%） | 0 篇 | 未引用（未分配 EV-P） |
| `prototype-results-worldgen.md` | 1024² 1T ≈527 ms（超 300 ms 1.76×）、8T ≈234 ms（超 100 ms 2.34×）；rehydro 232–374 ms | 0 篇 | 未引用（未分配 EV-P）；主题 01/18 无预算数字冲突 |
| `prototype-results-lod.md` | Active 1k/2k 6.6/13.2 µs；BG 20k 错相 14.9 µs；200k 分摊 194.1 µs | 0 篇 | 未引用（未分配 EV-P） |
| `prototype-results-net.md` | world_hash 2.28 µs（1024 格/64 单位）；2,161 单位 40.6 µs；"生产 1024² 上 H=50 全图哈希=每 tick 摊销 0.46 ms，远超 BUD-CMD 0.05 ms" | 0 篇 | 未引用；其结论**直接支持 TH-03**（14 的 H=50 全图哈希应为 StateHash） |
| `prototype-results-save.md` + `prototype-results.md` sim-core/script-bench | world_hash 1024² 23.22 ms/2048² 93.70 ms；PartsHash 23.56 ms；存档 5.34 MiB 编/解 1.22/1.38 ms；script-bench 16–18/0.42/0.13–0.15 µs | 12（✓ 带【原型实测·开发机】[原型未迁移]）；10/17/20（✓） | 已引用且带状态戳；但 10 附录:129 / 17:129,740 / 20:548,720,723 仍称"script-bench 未分配 EV-P 号"，与 `evidence-ledger.md` v1.2（EV-P25–P28 已登记）不再一致（P2，TH-10/16/19） |

### 3.2 M-01/M-03/M-07/M-08/M-10/M-11 口径核对

| 裁决 | 专题侧状态 | 证据 |
|---|---|---|
| M-01 内容规模（C0/C1/C2 档位容量 vs 里程碑门槛 40→≥120→300–500；规则 20k–50k） | **未涉及/未冲突**；13 为专题成稿（19:10 修 R2-04 时 M-01 未出），未写 C0/C1/C2 数字口径 | 13 无 40/150/300/1,000/5,000/10,000 门槛表述；R0 v0.3.1 §6.2 已索引（Q12 归 13 章 R2） |
| M-03 美术三裁决（自动法线默认；P60=#ff3b30；纹理 low≤16/medium≤64/high≤128 MiB） | **基本一致（19）**；19:150 "high 仅 `atlas_entities` 4096²=64 MiB，其余 24 MiB，余 40 MiB 给法线与字体"、19:159,404 "纹理 ≤128 MiB（high 88 MiB 实配）"与 M-08-7 一致；但未写 low≤16/medium≤64 分档表；19:148 引 `art-tools` "2–3 页 2048² 图集"为证据转述（非规格） | 无 P1；建议 19 R2 回写时补 M-03 三档表（P2，可并入 TH-18） |
| M-07 内容数据第二批（GOOD 16 不含 `Potion`；科技 40 tick 研读；默认不进 Luxury；1 农夫养 5–6 人） | **09 冲突（P2）**：`09:294` 16 Good 枚举含 `Potion`（Grain,Flour,Bread,Meat,Fish,Wood,Plank,Stone,Ore,Ingot,Tool,Cloth,**Potion**,Coin,Luxury,Seed）→ 应按 M-07-1 把 Potion 移入 ext 槽并补 16 槽清单；08/05/15/16 无 GOOD 枚举冲突；"科技 40 tick"专题未涉及（属 08 章 R2） | TH-09 |
| M-08（M-08-1…8） | **M-08-2**：12 已对齐（✓）；**14 冲突（P1，TH-03）**；**M-08-3** 13 已采纳 last-wins（✓ `:54`）；**M-08-6** 13 已写 `PatchOp` 消歧（✓ `:154`）；**M-08-7** 19 与之一致；M-08-1/4/5/8 专题未涉及、无冲突 | TH-03 |
| M-10（不以限面积换观感；默认 1024²/支持 2048²/评估 4096²；丝滑连续缩放） | 专题未涉及（后置裁决；19/11/10/25/13 的 R2 回改范围，R0-OPEN-15）；无冲突 | 无需改 |
| M-11（多尺度/连续缩放方向性提案，不推翻 R0） | 专题未涉及（后置；R0-OPEN-16，R3 扩展调研）；无冲突 | 无需改 |

---

## §4 Notes 与 EXTRA_INDEX 校验

- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`（exit 0）。
- `… verify-agent-note-format.ts` → `ok: 20 note(s) verified`（exit 0）。
- 20 篇 Note 全部位于 `notes/implemented/architecture/2026-12-17-theme-01…20-*.md`；8 篇修订专题（02/07/10/11/13/15/17/20）的 Note 与 fix-log 声称同步、抽检 keyword 一致（02 无 flags.FIRE/rsv；10/15/20 含持久分区/LOD0–3/deferred；11 含 4096 桶与 0.80；13 含 deferred/SAVE-20）。
- **Note 14 需随 TH-03 同步**：`notes/…/theme-14:16` 仍写"每 `H=50` tick 上报 `PartsHash` 与 `world_hash`"。
- **EXTRA_INDEX**：28 条 = 20 Note + 6 附录（01/04/10/12/15/20）+ 2 主文（13/19，属无害多登）；20/20 Note 与 6/6 附录全部登记，R1-05 维持关闭；未发现漏登。小疵：13 两行描述仍写"R0 v0.2 SAVE 行号"（现 v0.3/v0.3.1，P3）；19 主文行字数 15,990（现约同量级）；10 附录字数标注 2024 未随 R2 更新（P3）。

---

## §5 残余问题清单 TH-01…TH-22（文件:行、旧→新、优先级）与可执行机械修清单

### 5.1 P1（定稿前必修，4 条）

| 编号 | 专题 | 位置 | 旧（当前盘上） | 新（应改为） |
|---|---|---|---|---|
| **TH-01** | 01 (+附录) | `01:13,72-74,311-321`；`01 附录:11,14,20-32,40-47,69` | `TerrainBase` = 11 字段 15 B + 1 B 对齐填充；`resource` 移出热层；`state` 位 4–7 保留；`flags` 列 `NO_DOWNSTREAM/备用`（bit7） | 按 R0 v0.3.1 `C-01/H-01..H-12`：12 字段零填充 16 B（`biome@0, resource@1, elev@2-3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12-15`）；删 padding 行、补 `resource` 行（高4矿种/低4丰度，精确储量走侧表）；`state` 位0-1火/位2-3冰/**位4-7 stage**；`flags` = FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7；`flow_dir` 高3向/低5等级、level=0 时方向位=0；附录 A.2/A.3/A.5 同步；若保留"NO_DOWNSTREAM"须删。另 `:7` 一句话结论 118→≤80（P2） |
| **TH-02** | 03 | `03:158,216-219,377-378,398,479,513-515` | `ElemCell { kind: u8, state: u8, aux: u8, stamp: u8 }`（4 B）；`stamp: u16 另存或复用 tick 低位`；M1 "stamp: u16（或每格 4B + 块级 generation）" | 按 R0 `C-01/W-02`：`ElemChunk` 4 B/格 = `kind: u8 + aux: u8 + temp_cx10: i16`（4 KiB/块），另有瞬态 `moved: [u64;16]` = 128 B/块（每 tick 重建、不入档、不入每格预算）；删 `state`/`stamp` 字段，写戳/去重语义改用 `moved` 位图；同步 `:216-219` 伪代码、`:479` M1；`SystemId::Elem`→`SystemId::ELEM` |
| **TH-03** | 14 (+Note) | `14:81,257-258,261,321,331,603`；`notes/…/theme-14:16` | `hash_every_ticks=50`；`if host.tick % H == 0: broadcast(HashReport{… world_hash: world_hash(world), parts: parts_hash(world)})`；`H=50`；"周期哈希有 CPU 成本（hash_every_ticks=50）" | 按 M-08-2 / R0 `C-02/SYS-0086`、`C-03/TYPE-17`：每 50 tick 只上报轻量 **`StateHash`/`PartsHash`**（不重算全图 `world_hash`）；全图 `world_hash` 仅在存档/回放检查点/失步诊断等低频点（默认每 400 tick 或命令驱动 `HashCadence`）计算；写明"**禁止每 50 tick 全图哈希**（save-bench 1024² 23.2 ms/2048² 93.7 ms）"；参数 `hash_every_ticks=50` 改 `state_hash_ticks=50` + `world_hash_ticks=400`；参数表 `D=2,H=50` 保留但不承载全图哈希；同步 Note 第 4 条 |
| **TH-04** | 19 | `19:18,82-83`（并 `:86` 阈值表） | `:82` 结论尾"**相机驱动模拟 LOD**"；`:18` "视野内 1–5 tick / 视野外 15 tick 逻辑 LOD 由相机驱动"；`:83` 机制照搬 06-rim-rs 相机 `UpdateRate` | 按 C-03/D-02/R0 `C-03` 硬规则⑥、`C-04/RENDER-05/06`：`:82` 改"渲染 LOD 随缩放/镜头；**模拟 LOD 由持久模拟状态分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定**"；`:18/:83` 06-rim-rs 相机分频标"**反例（违背 C-03/D-02，自研不照搬）**"；`:86/:313/:501` 阈值表保留"唯一表 + 滞回 4.0/3.2、16.0/12.8 + 截图基线 3.5/14/48"并注"待主进程按 R0-OPEN-12 裁定"；`:191` 的 2000 实例阈值同样标"待实测 B4/B5 裁决" |

### 5.2 P2（可在定稿批/融合时顺手清，18 条）

| 编号 | 专题 | 位置 | 旧→新（机械修） |
|---|---|---|---|
| TH-05 | 02 | `:197,:507` | "CONTRACTS-R0 v0.1 §C-01" → "CONTRACTS-R0 v0.3.1 §C-01（行号不变）"（字段内容已一致） |
| TH-06 | 05 | `:82,94,125`；`:92,451`；`:357,420`；`:542` | (a) G14 回填到 05-2/05-8 标题或 G 回应表；(b) `Settled/Core`→`Settled（Core 为派生子标签）`、`Aggregated`→`Background`，统一 `Loaded/Settled/Periphery/Background` 并注 `LOD0–LOD3`；(c) "逻辑帧 50ms"→"逻辑刻 50 ms"、":420" "逻辑帧只拿一次锁"→"逻辑刻只拿一次快照/锁"；(d) `:542` `time_queue.cpp:195-232`→`:195-231` |
| TH-07 | 07 | `:413,453,550`；版本标签 | 3 处 `.../` 锚点回填完整 `project_id:path:line`；`:3,:15,:361,:634,:654` "R0 v0.2" → "R0 v0.3.1"（数值一致） |
| TH-08 | 08 | `:66,166,261,541`；`:760` 等 4 数字前缀 | Field 9 B/格（`dist 1 B + settlement_owner 4 B` + `Chunk.owner 4 B`）改为"**派生/按块懒分配缓存层**（可由 owner+聚落表按需重算，不落 TerrainBase，内存另计于 512 MiB 稳态预算）"；数字前缀 → `NN-<slug>:` 全名 |
| TH-09 | 09 | `:292-294`；`:390` | `Good` 枚举去 `Potion`（M-07-1：16 个核心商品不含 Potion；药水/消耗品走 ext 槽，16 槽清单以 M-07-1/内容侧为准；`GOOD_COUNT` 仍 16）；`:390` `SystemId::Economy`→`SystemId::ECONOMY` |
| TH-10 | 10 | 附录 `:129`；主文 `:705` | 删/改"PERF_BUDGET 仍写 script-bench 不存在、EV-P25…P28 预留"→"`PERF_BUDGET.md` v1.1 与 `evidence-ledger.md` v1.2 已登记 script-bench **EV-P25–P28**"；PB v1.0/ledger v1.1 标签→v1.1/v1.2 |
| TH-11 | 11 | `:624`；版本标签 | 历史句加"（旧口径，已作废）"或删；"R0 v0.2 终稿（19:11）"→"R0 v0.3.1（口径与 v0.2 终稿相同）" |
| TH-12 | 13 | `:490,492,501,513`；45 数字前缀；`:34`；`:3` | `w06:`→`w06-modloader-wiki:web_refs/…`；数字前缀→`NN-<slug>:`；`:34` "ThinkTree"→"思考树（ThinkTree）"；头注"段 20/17/19"保留（与 R0 一致）并注"以〔R0:SAVE-17/19/20〕为准" |
| TH-13 | 14 | `:7`；`:178`；9 省略号 | 一句话结论 101→≤80 字（保留详版）；"Q7（Mindustry 是否帧同步）"→"Q7（Mindustry 是否锁步）"；省略号锚点回填（`:21,24,109,111,115,471,490,496`…） |
| TH-14 | 15 | 附录 §D 头 | 可选：加"本表沿用 `id/path:line`（=`project_id:path:line`）"格式说明（同 20 附录 `:56`） |
| TH-15 | 16 | `:32-34,551,563,632,636,645`；`:29`；`:127`；Q 表 | 5 处越界锚点截到文件末行（`horde_entity.h:15-47`、`DwarfAI.cs:605-624`、`life_event.py:440-473`、`simulation.py:511-546`、`REPORT.md:381-395`）；`:29` ThinkTree→思考树（ThinkTree）；`:127` L0"在场"→"逻辑在场（持久分区/被选中，非镜头）"；补 Q21/Q24/Q25 编号与核验状态；L0/L1/L2→`LOD0–LOD3` 或注明为叙事子档 `NarrativeL0–L2` |
| TH-16 | 17 | `:65,129,740,762`；`:136,494,595` | 删/改"PERF_BUDGET.md:78 仍写不存在、evidence-ledger.md:392 尚未分配 EV-P、R0 CRATE-06/GATE-13/R0-OPEN-05 未同步"→"已同步：ledger v1.2 已登记 EV-P25–P28；R0 v0.3.1 CRATE-06 保留不创建、GATE-13 保留门禁部分已激活"；`SystemId::Narrative`→`NARRATIVE` |
| TH-17 | 18 | `:7`；`:96`；`:74,369,446`；`:569`；67 数字前缀 | 结论 117→≤80；`:96`"共享上下文 A-01"→"DR-05/共享上下文 §1（或 R0 C-04/TIER-02）"；`26-worldengine:imex/__init__.py`→`26-worldengine:worldengine/imex/__init__.py`；`:569` `architecture_rules.yaml:140-150`→`:140-148`；数字前缀→`NN-<slug>:` |
| TH-18 | 19 | `:584`；`:148,150` | `performance.ts:8-12,56-64`→`:8-12,53-61`；补 M-03 纹理三档表（low≤16/medium≤64/high≤128 MiB；high 主图集 `atlas_entities` 4096²、其余 ≤2048²）；`:253/:313` 引 EV-P17…P24（render-demo，带【原型实测·开发机】[原型未迁移]）替代/ext 对照；R2-07 待裁注记 |
| TH-19 | 20 | `:548,720,723`；`:136,144,719,755,758`；`:576` | "script-bench 尚未分配 EV-P 号（预留 EV-P25…P28）"→"已登记 EV-P25–P28（ledger v1.2）"；PB v1.0/ledger v1.1→v1.1/v1.2；`:576` `wb_testkit`→"测试夹具模块（dev-only，置于各 crate `tests/` 或独立测试包，非 R0 active crate）" |
| TH-20 | 04 | `:681`（+17 省略号锚点） | "新增 `wb_engine`（只做装配）"→"装配函数置于 `wb_app`（与 `wb_headless` 共用），**不新增 `wb_engine` crate**（R0 C-03 明确无该 crate）"；省略号锚点回填 |
| TH-21 | 06 | `:411-412,433`；`:7` | `10:`→`10-project-porcupine:`、`11:`→`11-porcupine-fork:`；结论 86→≤80（R1-10） |
| TH-22 | 全局 | 全部 | DR-04 六档状态戳/`[依据: EV-Pxx]` 在融合/分册时统一补；R0 版本标签统一 v0.3.1；新 bench（weather-elem/path-bench/economy/ai/worldgen/lod/net）在 R3/蓝图回写（专题侧不追改）；EXTRA_INDEX 中 13 的"R0 v0.2"描述同步（P3） |

### 5.3 需小修 4 篇的最小机械修清单（按序执行即可冻结）

1. **01**：改 `01:13,72-74,311-321` + `01 附录:11,14,20-32,40-47,69` 的 TerrainBase 字段表为 R0 C-01 12 字段（TH-01）；顺手压一句话结论 ≤80（TH-22/TH-21 同类）。约 40 行文本替换，无需改结论/锚点。
2. **03**：改 `03:158,216-219,377-378,398,479,513-515` 的 `ElemCell`/`ElemChunk` 布局为 `kind+aux+temp_cx10` + 瞬态 `moved`（TH-02）；`SystemId::Elem`→`ELEM`。
3. **14**：改 `14:81,257-258,261,321,331,603` + Note:16 的 H=50 全图哈希为 StateHash@50 + world_hash 低频（TH-03）；顺手改 `:7` 结论、`:178` 锁步、省略号锚点（TH-13）。
4. **19**：改 `19:18,82-83` 去"相机驱动模拟 LOD"（TH-04）；顺手改 `:584` 行号、补 M-03 纹理表与 EV-P17–P24 引用（TH-18）。

完成后 20/20 全部可冻结；**可冻结 16 篇在融合/分册阶段按 §5.2 批处理 P2 即可**。

---

## §6 局限

1. 审校以当前盘上快照为准（专题 18:11–19:57；bench addenda 19:28–20:41；R0 v0.3.1 20:02）。专题 05/08/09/14/16/18/19 自首版后未改，其残余即 round2 原项。
2. R2-13/R2-14 的非规范锚点/行号越界采用脚本计数（数字前缀/省略号/`wNN:`）；未逐条重做语义回读——round2 已抽检 134/134 通过且本轮修订未改语义。
3. 新 bench 数字只读其 `prototype-results-*.md` 摘要与 `path-bench/results/run1..3.txt`，未自行复跑。
4. M-01/M-10/M-11 为专题成稿后的裁决，本轮只判"专题是否与之冲突"；专题未覆盖不视为缺陷（归 R2/R3 蓝图章回改）。

*（本报告由只读审校/收口子进程产出；唯一附带写入为 `INBOX.md` 1 条 finding。）*

---

## 附：fix-themes-final 之后（2026-12-17 21:20 +08:00 追加）

- 任务 `fix-themes-final` 按本报告 §5.1/§5.3 精确修订 4 篇需小修专题（01/03/14/19）并同步 4 篇 Note；修订记录见 `fix-themes-final-log.md`，冻结就绪复核见 `themes-freeze-readiness.md`。其余 16 篇专题、`EXTRA_INDEX.md`、契约文件未动。
- **§5.1 的 4 条 P1 全部关闭**：TH-01（01 → R0 v0.3.1 `C-01` 12 字段零填充：`resource@1`、`state` 位 4–7 `stage`、`flags` 8 位名含 `SPARE7`、`flow_dir` 级联；附录 A.2/A.3/A.5/D2 同步）；TH-02（03 → `ElemChunk` `kind+aux+temp_cx10` 4 B/格 + 瞬态 `moved:[u64;16]`；`SystemId::ELEM`）；TH-03（14 → `StateHash`@50 + 全图 `world_hash` 低频 400 tick/命令驱动 `HashCadence`，明文“禁止每 50 tick 全图 `world_hash`”；Note-14 同步）；TH-04（19 → “相机驱动模拟 LOD”改为“渲染 LOD 随缩放/镜头；模拟 LOD 由持久分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定”；06-rim-rs 标反例；Note-19 同步）。
- **顺带关闭**（仅 4 篇内）：01/14 一句话结论压到 ≤80 字（57/70）；14 与 19 省略号锚点全路径回填（`\.\.\./` = 0）；14 Q7“帧同步”→“锁步”；19 补 M-03/M-08-7 纹理三档表、EV-P17…P24 带戳引用、`performance.ts:8-12,53-61`；19 保留并发进程写入的 M-13 裁决注（以蓝图 10 章 §4.3/§9.3 为 LOD 唯一来源、D-10-07 旧 2000 实例阈值作废、可见 ≤5,000）并把残留“待 R0-OPEN-12 裁定”注对齐为 M-13 已裁。
- **验证**：20 篇主文 + 6 附录全量 grep：TH-01…TH-04 模式**有效命中 0**（残余命中均为否定句/反例标注/历史指称）；`\.\.\./` 在 01/03/14/19 = 0；notes verify 双脚本 `ok: 20 note(s)`（exit 0）。
- **结论：残余 P1 = 0 → 20/20 篇（含 6 附录）可冻结**（严格口径，无需豁免）。残余 P2 仅剩本报告 §5.2 中 02/04/05/06/07/08/09/10/11/13/15/16/17/18/20 各条（TH-05…TH-22 除已清项），维持原判“可冻结（P2 清理）”，并入 R2 融合/分册批处理。
