# fix-r2-residuals 修订日志：fix-r2-0026 转交遗留项收口（01–14 章 + 27/裁决索引）

> 任务：`fix-r2-residuals`｜日期：2026-12-18｜依据：`synthesis/qa/fix-r2-0026-log.md` §8「遗留项」与 §10.3「复审遗留」、`synthesis/qa/r2-early-review-27.md`（§5–§6）、`synthesis/qa/r2-early-review-0026.md`（X-37/X-41/X-42/X-45）、`synthesis/qa/R2_ISSUES_REGISTRY.md/.json` 中仍在 OPEN/NEEDS-MASTER 且属早期审校/小项的条目；权威：`CONTRACTS-R0.md` **v0.3.2**（含 v0.3.1 errata：T-11 `lapse` 在 `climate.ron`、T-12 18D `resources`/`gen_meta`、T-03 16B `ecology_state`、TYPE-35 `Price(i64)`；v0.3.2：`HeatSources` 18C、`StageSeeds[16]=GEN_HISTORY`、FD-01…FD-73）、`SHARED_CONTEXT.md` §15 M-14（哈希单源/18C，不涉命名空间实体变更）。
> 范围：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 01、02、03、05、06、07、08、10、12、14、27 章；`synthesis/CONFLICT_ADJUDICATION.md` §E；`synthesis/blueprint/r1-changes/CH-{01,02,03,05,06,07,08,10,12,14,27}.md`；`synthesis/qa/R2_ISSUES_REGISTRY.{md,json}` 与 `-SUMMARY.md`；新增本日志。未改 `repos/`、`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`evidence-ledger.md`、`INBOX.md`、`workspace/state/*`、`CONTRACTS-R0.md`。
> 并发说明：执行期间 `apply-master-rulings-r2`/`fix-r2-a`/`fix-r2-c`/`fix-r2-e`/`apply-ideas-verdicts-i07-i08` 等并行改动了 02/03/04/06/07/08/12/13/14/16/21/22/27 等章：03/04 `lapse`、12 `ecology_state`/`HashCadence`、14 `T-MILE-01…09`、26 多项 0026 修复、08/12/27 多处均由他处先行落地；本任务全部为**精确字符串替换**，每次编辑前重读目标行，仅对仍存在的残差项落笔，并在下表中注明「已一致/已由他处修复」。

## 0. audit 复核（`node workspace/scripts/audit_blueprint.mjs --doc NN --json`，2026-12-18 21:50–21:56 复跑）

| 章 | lines | cjk | E | W | 结论 |
|---|---:|---:|---:|---:|---|
| 00 | 686 | 21,379 | 0 | 23 | 未改；E=0 不反弹（W 持平） |
| 01 | 367 | 11,669 | 0 | 3 | 改后 0E/3W（改前 0E/3W） |
| 02 | 915 | 17,559 | 0 | 14 | 改后 0E/14W（改前 0E/14W；并发编辑另增内容） |
| 03 | 1,306 | 18,870 | 0 | 14 | 改后 0E/14W（改前 0E/15W→他处修 1W） |
| 04 | 1,383 | 20,270 | 0 | 18 | 本任务未改（lapse 已由他处修复） |
| 05 | 987 | 16,896 | 0 | 7 | 改后 0E/7W（持平） |
| 06 | 1,267 | 18,346 | 0 | 5 | 改后 0E/5W（持平） |
| 07 | 1,158 | 11,089 | 0 | 1 | 改后 0E/1W（持平） |
| 08 | 1,444 | 20,590 | 0 | 6 | 改后 0E/6W（持平） |
| 10 | 1,248 | 27,834 | 0 | 6 | 改后 0E/6W（持平） |
| 12 | 777 | 15,574 | 0 | 11 | 改后 0E/11W（持平） |
| 14 | 1,012 | 23,326 | 0 | 6 | 改后 0E/6W（持平） |
| 26 | 542 | 14,815 | 0 | 7 | 未改；E=0 不反弹 |
| 27 | 1,597 | 58,167 | 0 | 33 | 改后 0E/33W（持平） |

- `node workspace/scripts/audit_reports.mjs` → `[audit] total=43 ok=37 warn=6`（与基线一致；非本任务改动范围）。
- 全部改动章的锚点 `invalid=[]`（0 失效）。

## 1. 逐条处置表（P1 优先；状态 FIXED / CLOSED-ALREADY / SKIPPED）

| # | 转交条目（来源） | 文件:行（改后盘上） | 本次改动摘要 | 状态 |
|---|---|---|---|---|
| 1 | **01 X7 `EV-DEMO-01…05` → `…06`**（0026 §8-2 / X-37；R2I-0153） | `01-需求与约束.md:3,181` | X7 行验收方式与测试 ID 两处改 `EV-DEMO-01…06`（01–05=V0–V4、06=六主题聚合 `06a…06f`）；header 最近修订追加 R2 残差同步 | **FIXED** |
| 2 | **01 §8.2 V3/V4 名称**（0026 §8-2 / X-42；D-26-02；16 §1.4） | `01-需求与约束.md:239–240` | V3 改「性能 / 生态 / 天气 / 灾害回归」并补「性能四档 × 内容档基准」、`wb_headless bench` 报告字段齐全、R-20；V4 改「美术 / 截图 / 跨平台」，删性能项与 bench 判据，测试 ID R-20→R-19 | **FIXED** |
| 3 | **14 §1.3 命名空间**（0026 §8-3 / §10.3 ④；X-41；I-04/I-06；O-27-06/07） | `14-测试与验证策略.md:3,47,58,63–78` | 族表：`P-01…P-27`、`DA-01…DA-28`（注 DA-16…20 26 新增横切、DA-21…28 I-04/I-06）、`CN-01…CN-14`、`AR-01…AR-23`、`S-01…S-05`+`ST-06…ST-12`、新增 `SA-01…SA-14` 与 `PF-01…PF-17` 行；规则②区分研究稿 `SA-xx` 与 26 守恒族；表后新增「族前缀消歧」段（`T-31` vs `T-14-31`）；header 追加；`T-MILE-01…09` 已由并发编辑先落（已一致） | **FIXED**（T-MILE-09 已一致） |
| 4 | **03/04 `lapse`→`climate.ron`**（0026 §10.3 ①；r2-early-review-27 V-39 连带） | `03-世界生成与地形.md:605,615`；`04-气候与生态.md:148,164` | 检查时已被 03/04 并发回改：03:605 `（lapse 在 climate.ron；其余 worldgen.ron）`、03:615「只在 `climate.ron` 定义（R0 v0.3.1 T-11 校正）」；04:148/164 同。全文无 `lapse`+`worldgen.ron` 残留 | **CLOSED-ALREADY**（已由他处修复） |
| 5 | **02 类型登记：TYPE-35 + 缺失类型**（0026 §10.3 ②；27 O-27-03；R2I-0169/0256） | `02-技术栈与架构.md:244,282,318–326` | 规则②补 `〔R0:C-03/TYPE-35〕`；行 35 补 TYPE-35、`Price(i64)`、16 商品 v1/上限 24；新增行 71–79：71 `HistoryEvent`/`EventCategory`、72 `StoryPatternDef`/`StoryThread`/`StoryCard`、73 `PowerEffects`、74 `FaithWorld`/`Modifier`、75 `HazardKind`、76 `NarrativeCmd`/`NarrativeAction`、77 `ElemKind`/`ElemId`/`ElemProps`/`ElemReaction`/`ElemBridge`/`ElemOp`/`ElemView`、78 `SpeciesArt`/`AnimDef`/`AtlasMeta`/`FxDef`/`IconDef`/`PartDef`、79 `LlmTaskKind`/`ChronicleBrief` | **FIXED** |
| 6 | **05/09 `flags.FLOOD`**（0026 §10.3 ③；27 C-11/T177/K2-58；21 D-21-02） | `05-生物与神话生物AI.md:237,547` | 05:547 `flags.FLOOD`（21 章）→ 21 章洪水只读查询 `flood_depth(cell)`（不使用 `flags.FLOOD`）；09 盘上已无 `flags.FLOOD`（0 命中） | **FIXED**（09 已一致） |
| 7 | **08 `DeathCause::Battle`（2 处）**（0026 §10.3 ③；27 T211/C-15） | `08-文明经济与政权.md:905,911` | 复核：两处均在 `death::kill(…, DeathCause::Battle(bid), Some(p), tick)` 唯一入口调用内；`Battle(BattleId)` 是 04/06 统一的 15 变体之一（`culled` 列映射），`world.kill`/`roster.kill` 旧写法 0 残留——正文无需改；改的是 27 T211/C-15 说明（见 #14） | **CLOSED-ALREADY**（已一致；27 说明已同步） |
| 8 | **12 登记 `ecology_state`**（0026 §10.3 ③；R2I-0116） | `12-确定性存档与重放.md:338,348,492,737` | 复核：12 §2/§7/§11 已登记 16B `ecology_state`（`Ledger`/`corpses`/`meals`/`detritus_pool`，稀疏、入 `world_hash`，R0 v0.3.1 T-03）；04 §M-04-28/开放问题已引用 | **CLOSED-ALREADY**（已由他处修复） |
| 9 | **12 18D `resources`/`gen_meta` 与 03 同步**（R2I-0122；T-12） | `12-确定性存档与重放.md:348`；`03-世界生成与地形.md:135,820` | 12 已登记；03 残留「待 v0.3 / 现行 18D 未单列 `resources`」→ 18D `resources`（`OreVein` 入 `world_hash`）+ `gen_meta`（`WorldHeader` 入 `data_hash`），Q-03-16 已关闭 | **FIXED**（12 已一致；03 本批改） |
| 10 | **10 `AnimEventKind::Death`**（0026 §10.3 ③；25 Q-25-03；G-5） | `10-渲染与像素美术.md:564,588` | `AnimEventKind` 增 `Death` 变体；§6.3 bullet 说明 `Dead` 行 `(0,"death")`↔`Death`、`(last,"corpse")`↔`Corpse` 及字面↔变体 snake_case 映射 | **FIXED** |
| 11 | **06/07/08 引 `FD-*`**（0026 §10.3 ③；27 C-11） | `06…md:811,827–838`；`07…md:408,479,507,1016–1021`；`08…md:1272–1282`；`05…md:237` | 05/06/07/08 分频/周期表与正文对应系统补 13 §5.1 `FD-*` 括注（05：FD-14/15/16/17/18/21/22/24/45；06：FD-30/31/72/73/71/65/46/55/48/16；07：FD-20/23/25/32/33/35；08：FD-22/23/24/32/33/34/35/36/37/38/39/40/41/42/43/44/47/48/50/68）；06 §4.5 引言改「13 §5.1 FD 表为引用注册表」 | **FIXED** |
| 12 | **12 SimMode 三套写法**（R2I-0038/X-09；13/04 已统一） | `12-确定性存档与重放.md:191,332,757` | 12 改 R0 `C-03/SAVE-10` 主写法 `SimMode::{Loaded, Settled, Periphery, Background}`（`integrated: bool` + `last_tick`）；D12-08 行改「非活跃块闭合积分与 `catch_up`」；与 13 §5.2/04 一致 | **FIXED** |
| 13 | **12 `DetL1–DetL3`/`HashCadence` 复核**（R2I-0257；12 L1/L2/L3 旧称） | `12-确定性存档与重放.md:9,46,503–515` | 复核：12 §1.1 已用 `DetL1–DetL3`（旧称仅别名）；`HashCadence` 结构/默认值已写（12:506–515）；SAVE-01 `header_toc` 已列（12:323） | **CLOSED-ALREADY**（已由他处修复） |
| 14 | **27 台账状态与说明**（V-40/O-27-03/06/07；T211/C-11/C-15） | `27-术语表与决策记录索引.md:309,1176,1180,1574,1577,1578,1504` | T211 改「08 已走 `death::kill`」；§4 C-11/C-15 改「已关闭（裁决生效·R2 残差回改/已核）」；O-27-03 改「部分关闭·R2 残差已核」并列清单；O-27-06/07 关闭；§9.4 新增「R2 · 残差收口（fix-r2-residuals）」行 | **FIXED** |
| 15 | **`CONFLICT_ADJUDICATION.md` §E 收编 I-04…I-06**（0026 §10.3 ⑤） | `synthesis/CONFLICT_ADJUDICATION.md:86–90` | §E「更新」在 I-03 后新增 I-04（路线 D′ 部分采纳）、I-05（A+B-lite+D-lite+C 默认关）、I-06（路线 B 分阶段 P0→P1→P2）三条，各含采纳/延后/驳回与落点，指向 `verdict.md` | **FIXED** |
| 16 | **R2I-0135 GroupAgent 归属**（X-18；T-05） | `02-技术栈与架构.md:316`（行 69） | 复核：SHARED §12 M-09 T-05 `owner=06`；02 行 69 已登记 `GroupAgent`·owner 06·O-02-06 已关闭 | **CLOSED-ALREADY**（已裁已登记） |
| 17 | **R2I-0039 槽位删除策略**（X-10） | `13-性能工程与基准.md:495`；`02-技术栈与架构.md:177–190` | 复核：13 §6.2 已改「不采用末槽填洞、延迟压实（`alive<50%` 阶段 8）」；02 §3.2「槽位不搬移/延迟压实」一致 | **CLOSED-ALREADY**（已由他处修复） |
| 18 | **R2I-0180/0181/0188（26 项，fix-r2-0026 已修）** | `26-Demo与逻辑验证用例集.md` | 复核：`field/expected/actual` 旧 Diverge 字段 0 残留；PF-03 `gen`、PF-05/06/10 `bench --profile` 已改（专用开关由 13 R-6 补登）；主文件锚点 13 条（8 有效/5 外部泛锚/0 失效） | **CLOSED-ALREADY**（0026 已修，台账更新为 FIXED） |
| 19 | **R2I-0232 T-11 / R2I-0233 T-13**（triage） | 27 T-11/T-13；03/04；12:334 | T-11：M-09 采纳 `climate.ron` 可配；03/04 已同步；T-13：M-09「入档、不直接入 `world_hash`」，27 V-38 已改、12 §2 SAVE-12 `beliefs` 已登记 | **CLOSED-ALREADY**（已裁已落，台账更新为 FIXED） |
| 20 | **X-45 灾害计数（9 vs 10/12 类）**（0026 §8-5；R2I-0187） | `21-天气灾害与神话神力.md:5` 等 | 21 章仍在并发修订：§0 现写「`HazardKind` 14 判别值 = 可生成 12 类 + 1 预留 + 1 仅 Cue；10 个 FSM 步进分支」，与 M-21-04「9 类灾害」及 00/16/26/27「9 类灾害」仍不一致，21 未定稿 | **SKIPPED**（待 21 owner 定稿后一次对齐；R2I-0187 保持 OPEN） |
| 21 | **13「唯一来源」措辞（O-00-03/R0-OPEN-13）** | `13-性能工程与基准.md:3,5,14,47,424` | 13 header 已由 M-13/R2I-0189 统一 v0.5；但 13 仍 13 处自称「唯一来源」（与 R0 三层分工的措辞属主进程裁定事项，并发 `fix-r2-a`/`fix-r2-c` 仍在改 13） | **SKIPPED**（主进程/13 owner 裁定；版本号一项已 CLOSED-ALREADY） |
| 22 | **19/20 平铺改名（O-00-02）** | — | 盘上已平铺为 `19-元素与网格物理.md` / `20-内容数据大全-生物图鉴与交互规则.md`（27 O-27-04 已记 M-13/R2I-0158 关闭） | **CLOSED-ALREADY**（已由他处完成） |
| 23 | **EV-P36+ 登记（0026 §8-1）** | `evidence-ledger.md` v1.3 | 台账已升 v1.3（EV-P36…EV-P87，13 原型 52 行）并配 PB v1.2；26/27 的 EV-P 占位替换由 `evp-registration` 任务负责，不在本批 | **CLOSED-ALREADY**（台账已 v1.3；26/27 占位另由 evp 任务处理） |
| 24 | **O-00-02/03/04/07/08/10/11、O-26-03…14、O-27-08/09/10/11 等开放项** | — | 属主进程/各 owner/待裁事项（本任务只关了 O-27-06/07 与 O-27-03 部分） | **SKIPPED**（非本任务可裁，保持原状） |

## 2. R2_ISSUES_REGISTRY 更新（`.json`/`.md` 同步）

- 状态 `OPEN`/`NEEDS-MASTER` → `FIXED` 共 **15** 条（`fix_ref` 写明依据，`evidence` 追加 `fix-r2-residuals-log.md`）：`R2I-0038`（SimMode）、`0039`（槽位删除）、`0116`（ecology_state）、`0122`（18D resources/gen_meta）、`0135`（GroupAgent）、`0153`（EV-DEMO）、`0169`（19 类型登记）、`0180`/`0181`/`0188`（26 项复核）、`0185`（T-MILE-09/P-25…27/DA-16…20）、`0232`（T-11）、`0233`（T-13）、`0256`（24/25 类型登记）、`0257`（12 DetL1–3/HashCadence）。
- 统计刷新：`OPEN 60→49`、`FIXED 170→185`、`NEEDS-MASTER 20→16`、`WONTFIX 3`、`DEFERRED 6`（总 259 不变）；未关闭 P0/P1 `26→22`；`FIXED 需复核 64` 不变（这 15 条 `verify_needed=false`）。级别×状态：P1 `20/83/0/0/2`、P2 `29/80/3/6/14`。`-SUMMARY.md` 追加一条更新注。
- 未动的开放条目：`R2I-0187`（21 计数器，见 #20）、`R2I-0173/R2I-0093`（13 唯一来源措辞）、`R2I-0258` 等主进程/owner 事项。

## 3. 受影响章节修订记录（`r1-changes/CH-NN.md` 追加节）

- `CH-01`、`CH-02`、`CH-03`、`CH-05`、`CH-06`、`CH-07`、`CH-08`、`CH-10`、`CH-12`、`CH-14`、`CH-27` 各追加「R2 残差同步/残差收口（fix-r2-residuals，2026-12-18）」表 + audit 复核行。
- 未改 `CH-00`/`CH-04`/`CH-26`（00/26 无改动；04 的 lapse 已由他处修复、无本批改动）。

## 4. 自检

- 全部编辑均为精确字符串替换；执行中发现 01/02/05/06/07/08/10/12/14/27 多次被并发修改，已重读并确认本批改动仍在盘上、无整章重写、无回退他人改动。
- 命名空间改动以 `CONTRACTS-R0.md` v0.3.1/v0.3.2 errata 与 `SHARED_CONTEXT.md` §15 M-14 为准：14 §1.3 的 `DA-16…DA-28`/`AR-21…AR-23`/`T-MILE-09`/`P-25…P-27`/`SA-01…SA-14`/`PF-01…PF-17` 与 01 §8.2 V3/V4、26 §2.1、16 §1.4、14 §10.2 交叉一致；`T-31`/`T-14-31` 已在 14 §1.3 消歧。
- 无 emoji；UTF-8 无 BOM；未写 `workspace/state/*`、未改权威文件（`CONTRACTS-R0.md`/`SHARED_CONTEXT.md`/`evidence-ledger.md`/`INBOX.md`）；未访问 `repos/`。
