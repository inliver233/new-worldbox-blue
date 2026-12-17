# 分册 final-signoff 机械同步修复日志（fix-volumes-final-log）

- 日期：2026-12-18｜任务：`fix-volumes-final`｜性质：机械小修（仅精确条目；不改结构；不改已正确内容）。
- 依据：`synthesis/qa/volumes-final-signoff.md` §4.3 / §2.2（F-01…F-25）、`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（2026-12-18，L1–L960）、`SHARED_CONTEXT.md` §11–§14、`PERF_BUDGET.md` v1.1、`evidence-ledger.md` v1.2、`volumes-review-round2.md`。
- 修改范围：`synthesis/volumes/01…07*.md`（含 04 附录）、`EXTRA_INDEX.md`、`synthesis/volumes/notes/`（14 篇中 12 篇涉及同步；另 2 篇无过期引用）。每册末尾（或版本块）追加 1 行「修订记录（2026-12-18，final-signoff 机械同步）」。
- 结果：**P1 8 条全部关闭（残留 0）**；P2 F-09…F-25 全部完成或完成可安全项；notes verify 两项通过（14/14）；七册+附录+EXTRA_INDEX 可冻结（详见 `volumes-freeze-readiness.md`）。

---

## §1 P1（8 条，逐条旧→新）

| 编号 | 册:行（signoff → 现位置） | 旧 | 新 | 依据 |
|---|---|---|---|---|
| F-01 | 01:9/39/170/620/1039/1076/1144（现 9/39/170/620/1039/1076/1144；另 758/868/1048/1093/1197/1199 同源同步） | PB v1.0、ledger v1.1（EV-P01…P16）；render-demo/script-bench 待实测/预留 EV-P17…P28；R0 v0.2 | PB **v1.1**、ledger **v1.2**（EV-P01…P35）；render-demo **EV-P17–P24**、script-bench **EV-P25–P28** 已实测登记（`[原型未迁移]`），仅 `wb_headless bench`/GAP-P18 待实测；R0 **v0.3.1** | R0 v0.3.1；PB v1.1 状态声明；ledger v1.2 §7.2；signoff §2.2 F-01 |
| F-02 | 02:170、612（现 170、612） | `INTEGRATE` 行未标默认关；612 仅“必须等价或过 D9；激活前 catch_up” | 170 行加“**默认关闭（`enabled=false`）**；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`”；612 行补“默认关；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）”（〔R0:C-02/SYS-0018、C-04/GATE-04〕） | R0 L207 SYS-0018、L748 GATE-04；signoff F-02 |
| F-03 | 03:138（现 138） | `INTEGRATE` 行仅“`catch_up` 等价测试（D12-08）” | 加“**默认关（`enabled=false`）**；仅 DA-11 严格等价通过后启用；未通过 fallback=`DeferredSettlement`（同函数固定工作量分帧）”（〔R0:C-02/SYS-0018、C-04/GATE-04〕） | 同 F-02；signoff F-03 |
| F-04 | 04:567（现 566–593、1268） | `price_q12: i32`、`ema_price_q12: i32`；`fn price_change_q12(cur: i32…) -> (i32, u16)`；示例表 `price_q12` 升 | 新增 `pub struct Price(pub i64)`；`MarketGood{ price: Price, ema_price: Price }`；`price_change_q12(cur: Price, …) -> (Price, u16)`，`next.clamp(1, 1<<24)`；注释与示例表改 `Price(i64)`（i64 Q12，[1, 2^24]，〔R0:C-03/TYPE-35〕） | R0 L572 TYPE-35；signoff F-04 |
| F-05 | 05:679、376（现 679、376） | 679：“每 50 tick 或每 20 tick 取一次 `world_hash`（可调）”；376：“`HASH` 每 50 tick” | 679：“`StateHash`（轻量增量）每 50 tick 或批次后；全图 `world_hash` 低频（默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图；实测 1024²≈23.2 ms、2048²≈93.7 ms，不计入 `GATE-09` P99）（〔R0:C-02/SYS-0086、C-03/TYPE-17〕）”；376：“`HASH`（`StateHash` 50 tick / `world_hash` 400）” | R0 L253 SYS-0086、L545 TYPE-17；SHARED_CONTEXT §11 M-08-2；signoff F-05 |
| F-06 | 06:271（现 272） | `SAVE-08` `kin_edges`：owner 06/16 | owner **06/22** | R0 L604 SAVE-08（v0.3 校正）；signoff F-06 |
| F-07 | 06:169–200（现 194） | 哈希覆盖表无暖层/元素层全零规范化行 | 新增行：“暖层/元素层全零规范化｜是（规范化后）｜已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实后再哈希）；`SPARE4/SPARE7` 恒 0（〔R0:C-01/INV-09〕；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`）” | R0 L159 INV-09、L161 存档口径、L750 GATE-06；signoff F-07 |
| F-08 | 07:405、1050、1065、1125、1221（现 405、1050、1065、1125、1221；另 1194 同源） | render-demo 尚未出数/结果为空；script-bench 不存在/未出数 | render-demo **EV-P17–P24** 已实测登记（RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 20k 未达、自研实例批次达）；script-bench **EV-P25–P28** 已实测登记（0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`；`[原型未迁移]`）；仅 `wb_headless bench`/GAP-P18、B10/B11/集显/端到端呈现/UI 中文/真实阴影待实测 | R0 L253/L545、GATE-12/13；PB v1.1 状态声明；signoff F-08 |

---

## §2 P2（F-09…F-25，逐条）

| 编号 | 册:行（signoff → 现位置） | 旧 → 新 | 依据 |
|---|---|---|---|
| F-09 | 01:365（现 365） | `OrderKey.priority: i16` → `u16`，并引 〔R0:C-03/ID-04〕 | R0 L583 ID-04 |
| F-10 | 01:432/434（现 432/434）；01:9/266 | `〔R0:TYPE-14〕`→`〔R0:C-03/TYPE-14〕`；`〔R0:TYPE-01〕`→`〔R0:C-03/TYPE-01〕`；01:9 `C-0x/…` 标“示例/范围写法，实际写 C-01…C-04 与具体行号”；01:266 `C-03/CRATE-xx` 标“xx 为范围占位 01…14” | R0 §0 引用语法；signoff F-10 |
| F-11 | 01:1076；02:929；03:894（现 1076；929；894） | 内容档补 M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k（02:929 同时写“物种首批 40→≥120→300–500 分三批（M-01）；可求值规则 20k–50k”） | SHARED_CONTEXT M-01；04:53/729/844；signoff F-11/F-25 |
| F-12 | 02:695（现 695） | `〔R0:C-02/STAGE-02、STAGE-2B 语义见 C-04/STG-2B〕` → `〔R0:C-02/STAGE-02、C-04/STG-2B〕`（清除非 R0 行号 token `STAGE-2B`） | R0 STG-2B 表行；signoff F-12 |
| F-13 | 02:26/1010；03:185/422/482/499/795/876/892/953×2/988（现同） | `〔R0-DEC-09〕`/`〔R0-DEC-12〕`/`〔R0-DEC-13〕`/`〔R0-DEC-11、R0:C-02/WHEEL-01〕` 等 12 处补 `R0:` 前缀（`〔R0:R0-DEC-xx〕` / `〔R0:R0-DEC-11、…〕`） | R0 §0 引用语法；signoff F-13；全文扫描 `〔R0-DEC` 命中 0 |
| F-14 | 04:1207/1325/1326；04 附录:137/289/296（现 1208/1326/1327；附录 137/289/296） | 把 `F-06`/`F-07` 移出 `〔R0:…〕` 括号，改为括号外标注 `（CONFLICT_ADJUDICATION §F/F-07）`、`（CONFLICT_ADJUDICATION §F/F-06）` | signoff F-14；扫描 `〔R0:[^〕]*F-0[67]` 命中 0 |
| F-15 | 04 附录:333（现 333） | 标题“合计约 100 条” → “合计 155 条”（与附录:510 与 EXTRA_INDEX:13 一致） | signoff F-15；附录末行统计 155 条 |
| F-16 | 04:637（现 638） | “抽象乡民的迁徙只改聚落 `Demography`…” → “统计群体（单位）的迁徙只改聚落 `Demography`…” | 04:70 人口术语口径；signoff F-16 |
| F-17 | 04:5（现 5） | “一致性声明（R0 v0.2 对齐修订版）… **v0.2（2026-12-17 19:11 终稿）**” → “一致性声明（R0 v0.3.1 对齐修订版）… **v0.3.1（2026-12-18，M-09 批量裁决勘误）**” | R0 v0.3.1 文件头；signoff F-17 |
| F-18 | 02:941/1034/1035；03:892/953/1042/1051–1052；06:19/49/82/86/90/92/232/257/1082/1088/1094/1096/1134–1137/1143；07:3/5/43/49/387/403/1167/1214/1218/1219/1258–1260；01:9/34/158/266/321/335/506/758/1012/1035/1037/1050/1075/1081/1095/1134–1136/1144/1199；04:5/47/118/1432–1434 + 附录 3/135/197/268/270/510 | 现行版本引用统一：R0 **v0.3.1**（2026-12-18）、`PERF_BUDGET.md` **v1.1**、`evidence-ledger.md` **v1.2**（EV-P01…P35）；R0 行号范围同步 `TYPE-01…35`、`R0-DEC-01…21`、`INV-01…09`、`GAP-P01…P23`；历史句（“已由 R0 v0.2 关闭”“v0.2 补登”“R0 v0.2→v0.3.1”“v0.2 冻结”）保留原义 | R0 v0.3.1、PB v1.1、ledger v1.2；signoff F-18 |
| F-19 | 05:5/918/922/1085（现 5/918/922/1085） | “CONTRACTS-R0.md v0.3（2026-12-17，最小修订）” / “R0 v0.3 口径” / “现行 v0.3” → **v0.3.1（2026-12-18，M-09 批量裁决勘误）**；版本块同步“按 R0 v0.3.1 对齐” | R0 v0.3.1 文件头；signoff F-19 |
| F-20 | 02:853；06:203/206/212/216/512（signoff 205/211/215/511 因行号 +1） | 02:853：`HASH`（`StateHash` 50 tick；`world_hash` 400 tick/`HashCadence`），每 50 tick `StateHash`（轻量），全图 `world_hash` 默认 400 tick 或命令驱动、禁止每 50 tick 全图；06:203 采样频率改 StateHash 50 tick / 全图 world_hash 400 tick 或 HashCadence（并写实测 1024²≈23.2 ms、2048²≈93.7 ms）；06:206 门禁映射、212 短程双实例、216 D11 改比 `StateHash`（全图 `world_hash` 每 400 tick/检查点）；06:512 `H=50` tick 注明“＝`StateHash` 间隔” | R0 L253/L545、SHARED_CONTEXT M-08-2；signoff F-20 |
| F-21 | 01:38/785/798；02:26/177/183–185/1010/1026；03:199；04:57/126；06:49/82/1131；07:7/42/297/301–303/1242/1374 | 确定性分级统一写 `DetL1/DetL2/DetL3` 并加“旧称 L1/L2/L3 仅作别名”注；表头/表行/门禁/测试矩阵同步（05 原已具备） | R0 L15/§2.4；signoff F-21 |
| F-22 | 04:790（现 791） | “仅对**离屏/区域级**” → “仅对 **`Background/Periphery` 持久分区**（非“离屏”相机语义；〔R0:C-02/SYS-0076〕）” | R0 L244 SYS-0076；signoff F-22 |
| F-23 | 07:1054（现 1054） | Q-09 标题“内容规模 300+ 物种 / 万级规则 / 148 候选生物” → “内容规模 300–500 物种 / 20k–50k 可求值规则 / 148 候选生物（M-01）”；内容补“M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k”；M2 触发改“C0→C1（≥120 物种）” | SHARED_CONTEXT M-01；signoff F-23 |
| F-24 | EXTRA_INDEX:11、19（现 11、19） | L11“十主 crate + 可选外围 crate” → “13 active crate + 1 reserved（`wb_script` 不创建）”；L19“16 crate 依赖图与 profile” → “13 active + 1 reserved crate 依赖图与 profile” | R0 C-03 CRATE-01…14；signoff F-24 |
| F-25 | 03:894（现 894） | 与 F-11 同步：补“M-01 门槛：物种 40→≥120→300–500、可求值规则 20k–50k” | 同 F-11 |

---

## §3 同源同步（signoff 未逐行列出、为一致性一并修正）

| 册 | 位置（现行） | 旧 → 新 | 依据 |
|---|---|---|---|
| 01 | 758 | `evidence-ledger.md` v1.1（EV-P01…P16）与 `PERF_BUDGET.md` v1.0 → v1.2（EV-P01…P35）与 v1.1 | F-01/F-18 同源 |
| 01 | 868 | `prototype/script-bench`（尚未实测，GAP-P03）→ 已实测 EV-P25–P28（`[原型未迁移]`，GAP-P03 关闭；当前 `BUD-SCRIPT=0`） | F-01/F-08 同源 |
| 01 | 1048 | “EV-P01…P16 已并入 `evidence-ledger` v1.1 §7.2” → “EV-P01…P35 已并入 `evidence-ledger` v1.2 §7.2” | F-18 |
| 01 | 1197/1199 | 附录 D 标题/来源补“sim-core EV-P01…P16；全套 EV-P01…P35，ledger v1.2 §7.2”；`〔R0:C-04/STG-*〕` v0.2 → v0.3.1 | F-18 |
| 02 | 175/183–185/200/220/272/672/840/1010/1026/1035/1078 | `HASH` 行与 1.3 节表加 StateHash/world_hash 两档与 DetL 别名；标题 EV-P01…P16→P35；PB v1.0→v1.1；`v0.2 冻结/已裁定`→v0.3.1；引用 v0.2→v0.3.1（`INV-01…09`） | F-18/F-20/F-21 同源 |
| 03 | 11/27/148/199/203/953/1025/1042/1051–1052 | 文件头/首要行动 v0.3.1；`HASH` 行与 `DetL1` 行区分 StateHash（50 tick）/world_hash（400 tick 或 HashCadence）；R0 引用范围 TYPE-01…35 / R0-DEC-01…21 / INV-01…09；Note 同步说明改 v0.3.1 | F-18/F-20/F-21 同源 |
| 04 | 30/47/118/126/1290/1318/1320/1358/1395/1397/1399/1432–1434 | 现行版本引用 v0.3.1 / PB v1.1 / EV-P01…P35；确定性表行/不变量行加 DetL 别名与 StateHash 口径；O-04 状态节标题与历史表述补 v0.3.1 | F-17/F-18/F-21 同源 |
| 04 附录 | 3/135/197/268/270/510 | 现行版本引用 v0.3.1 / PB v1.1 / 契约引用 v0.3.1 | F-18 同源 |
| 05 | 7/1004/1022 | 术语行加 `DetL1–3`（旧称 L1/L2/L3）；R0 v0.2→v0.3.1 | F-19/F-21 同源 |
| 06 | 19/86/90/92/232/257/1082/1088/1094/1096/1143 | 现行版本引用 R0 v0.3.1 / PB v1.1 / ledger v1.2；TYPE-01…35 / R0-DEC-01…21 | F-18 同源 |
| 07 | 7/27/42/43/45/49/297–303/324/387/403/405/507/1050/1054/1065/1091/1125/1164/1167/1194/1214/1218–1219/1221/1242/1258–1260/1370/1374 | 版本引用统一；DetL 别名与 StateHash 口径；Q-05/Q-09/Q-20 与状态表/基准纪律同步 EV-P17–P35；NICE-04 script-bench 已实测；MUST-03/MUST-06 同步 | F-08/F-18/F-21/F-23 同源 |

---

## §4 notes 同步（`synthesis/volumes/notes/`）

| Note | 同步内容 |
|---|---|
| `2026-12-17-vol-01-ideas-lab-adoption-boundary.md` | `R0 v0.2 §3.1.1`→v0.3.1；script-bench“尚未实测/尚未存在”→已实测 EV-P25–P28（`[原型未迁移]`，`BUD-SCRIPT=0`）；契约落点 v0.2→v0.3.1 |
| `2026-12-17-vol-01-reference-architecture.md` | R0 v0.2→v0.3.1、R0-DEC-01…21、TYPE-01…35；确定性 DetL1–3 别名 + StateHash/world_hash 口径；PB v1.1/ledger v1.2（EV-P01…P35）；render-demo/script-bench 已实测登记、仅 `wb_headless bench` 待实测 |
| `2026-12-17-vol-02-element-grid-physics.md` | 契约 v0.2→v0.3.1；`W-02` 冻结版本 v0.2→v0.3.1 |
| `2026-12-17-vol-02-terrain-climate-water.md` | 契约 v0.2（19:11 终稿）→v0.3.1（2026-12-18）；DetL1–3 别名与表行；PB v1.0→v1.1；`DetL2`/`DetL1` 口径（每 50 tick `StateHash`） |
| `2026-12-17-vol-03-entity-lod-and-script-boundary.md` | 契约 v0.2→v0.3.1 |
| `2026-12-17-vol-03-time-ai-pathfinding-contract.md` | 契约 v0.2→v0.3.1；`〔R0-DEC-13…〕`/`〔R0-DEC-12…〕` 补 `R0:` 前缀；StateHash 50 tick 并注明全图 world_hash 400 tick/HashCadence |
| `2026-12-17-vol-04-macro-sim-layering.md` | 预算 R0 v0.2→v0.3.1；PB v1.0→v1.1；`Price(i64)`（`C-03/TYPE-35`）；“抽象乡民”→“统计群体（单位）”；DetL1 别名 |
| `2026-12-17-vol-05-deterministic-core-thread-and-budget-model.md` | 契约 v0.2→v0.3.1；GATE-03 行区分 StateHash 50 tick / world_hash 400 tick（禁止每 50 tick 全图）；v0.3→v0.3.1；回访信号 L1/L2/L3→DetL1–3 |
| `2026-12-17-vol-06-content-overlay-hooks-script-layer.md` | R0 v0.2→v0.3.1；script-bench 已实测 EV-P25–P28（`[原型未迁移]`，`BUD-SCRIPT=0`）；锚点 v0.3.1 |
| `2026-12-17-vol-06-save-replay-external-input.md` | R0 v0.2→v0.3.1；GATE-03 行 DetL1 每 50 tick StateHash（全图 world_hash 400 tick/检查点）；锚点补 `C-01/INV-09`；DetL 别名 |
| `2026-12-17-vol-07-layered-verify-gate.md` | PB v1.1 / ledger v1.2（EV-P01…P35）；契约 v0.3.1；render-demo/script-bench 已实测登记、仅 `wb_headless bench`/GAP-P18 等待实测；DetL 别名 |
| `2026-12-17-vol-07-redbook-and-project-matrix.md` | 契约 v0.2→v0.3.1；`DetL1`（旧称 L1）确定性首版门禁 |
| `2026-12-17-vol-04-narrative-llm-contracts.md` | 无需改（仅历史句“已由 R0 v0.2 关闭”，保留原义） |
| `2026-12-17-vol-05-cpu-authoritative-gpu-visual-and-wb-api-boundary.md` | 无需改（已写 PB v1.1） |

**notes verify（实跑）**：
- `AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 14 note(s) tree and relative links verified`（exit 0）
- `AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 14 note(s) verified`（exit 0）

---

## §5 修订记录行

- 01/02/03/04（主册+附录）/05（版本块下）/06/07 末尾均已追加：
  `> 修订记录（2026-12-18，final-signoff 机械同步）：…`（各册列明本册改动要点）。
- `EXTRA_INDEX.md` 仅改 L11/L19 两条描述（R2-12 收口），不改条目结构与 22/22 路径。

---

## §6 未改动/保留说明

- 保留的历史/否定/别名/作废说明均未改义：`96 B/chunk`（05 旧口径作废注 3 处）、`CommandKind{Player,Mod,Narrative,Net}`（01:431、05:189/313/761 禁止句）、`Issuer::Host`（05:189 禁止句）、`planning 1.00`（04:131、05:167/923 deprecated 注）、`1024 桶`（02:39“1024 桶口径作废”、02:1078 Widelands 直方图）、`每 50 tick world_hash`（05:665/777/845 照抄 R0 GATE-03 原文）、`H=50`（06:512 已注明＝StateHash 间隔）、`R0 v0.2` 历史句（01:333/506/1037/1081/1134/1144；02:39/952/1013；04:34/258/1320/1395；04 附录:270；05:120）、`EV-P01…P16`（sim-core 专属语境：01:1197/1199、02:945、04:1290、05:5/862、07:43）。
- 未改任何分册结构、章节编号、`〔R0:…〕` 引用体系、汉字数口径或摘要。
