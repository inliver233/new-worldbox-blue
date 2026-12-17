# 巡检 F 线首轮报告修复日志（fix-patrol-f-r1-log）

- 日期：2026-12-18（22:0x–22:5x +08:00）｜任务：`fix-patrol-f-r1`（文档修复子进程）｜对象：`synthesis/qa/patrol-f-consistency-r1.md`（P0×5 / P1×19 / P2×14）
- 原则：**先复核再修**——报告为 2026-12-18 较早快照，报告之后已有 `fix-r2-a`（7c80ecb）、`fix-r2-c`（7c8a48d）、`fix-r2-e`（701c488）、`fix-r2-residuals`（674a313）、`apply-ideas-verdicts-i07/i08`（6b2e85d）、`apply-ideas-i09`（52f4d8c）、`backfill-ext-civ`（204f87c）、`fix-r2-d`（de37758）、`gate-tooling-arch`（266ac74）、`state-steward` 多轮（7b245f1、05f7c85 等）落盘；逐条核对盘上最新内容与 game `main` 源码，已一致者标 `CLOSED-ALREADY`，真问题才改，不重复修改。
- 并发纪律：全部使用「写前重读 + 精确字符串替换/受控追加」，未整章重写、未改版本号（R0 仍 v0.3.2；v0.4 候选节只做注记）；对并发编辑中的文件（`GAME_DEV_REQUIREMENTS.md`、`27-术语表…`、`00/26`、`queue.md`、`tasks.csv`）只做精确替换或记录跳过。
- 复核快照：docs 起始 HEAD `7c8a48d`（+ 并发未提交改动）→ 收尾时 `03a483b`（期间 state-steward 提交 7b245f1 等已吸收本任务多数编辑）；game `main` `f888a23`（起始）→ `bef6e66`（复核中）→ `46f4fda`（收尾观测，content-batch2 合并；22 未合分支；分支头持续前进，文档基线属滚动快照）。
- 处置汇总：**P0** 修复 4 / 部分修复并标 OPEN 1（P0-05 M-14 余项）/ 已一致 0 / 跳过 0；**P1** 修复 13 / 已一致 3 / 部分 1 / OPEN 转派生 1 / 跳过 1；**P2** 修复 9 / 部分 2 / 跳过 3 / 已一致 0。
- 校验：`node workspace/scripts/verify_all.mjs`（full）**36 项：PASS 29 / FAIL 0 / WARN 3 / SKIP 4，门禁 PASS**；`docs.links_spotcheck` broken=0；`docs.contracts_refs` unresolved=0（3094 token）；`state.ideas_sync` mismatch=0；`docs.extra_index_counts` mismatches=0；`dir.r2_deliverables` 12/12；`audit.blueprint` E0/W255；`audit_reports.mjs` total=43 ok=37 warn=6（均为网页类目标统计口径差异，error=0）；`check_layering.mjs` P0=0 WARN=65（无 P0/无 unsafe）。

---

## 一、P0（5 条）

| 编号 | 复核结论 | 状态 | 改动（文件:行/位置） | 说明 |
|---|---|---|---|---|
| P0-01 R0 `C-04/GATE-03` 字面 vs SYS-0086/TYPE-17/M-08-2 | `fix-r2-c` R-7 仅落 V04-R7① 候选；v0.3.2 表行字面仍写“每 50 tick `world_hash`/`StateHash`”，仍矛盾 | **FIXED**（v0.3.4 前以本注为准；v0.4 正式回写仍为候选 V04-R7①） | `synthesis/blueprint/CONTRACTS-R0.md:748`（GATE-03）、`:760`（GATE-15） | GATE-03 改为“每 50 tick 轻量 `StateHash` 逐字节一致；全图 `world_hash` 在 `HashCadence` 到期点（默认 400 tick/命令驱动/存档/检查点）一致（V04-R7① 回写；以 SYS-0086/TYPE-17/M-08-2 为准，禁止每 50 tick 全图）”；GATE-15 同步限定为 `StateHash`@50 + `world_hash`@到期点。14 章 `O-14-11` 已 `[已关闭·M-08-2]`；16 章 `O-16-14` 已登记 V04-R7①。 |
| P0-02 `GAME_DEV_REQUIREMENTS` 基线/状态列失真且自相矛盾 | 复核时 state-steward 已把 §0/§7 基线更新为 `f5fba43`/11 未合；但 §0 权威版本仍 v0.3.1、F-22/F-57/UI-SCR-07/F-143/ART-02/ART-33/音频/F-135/NFR-24 等状态列仍停在 `7ccccd7`/占位口径 | **FIXED**（基线行由 state-steward 持续滚动；状态列已修） | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §0（line 5/25/26）、`UI-SCR-07` 状态、`F-22`、`F-57`、`F-135`、`F-143`、`ART-02`、`ART-33`、§3/§4 头注、`NFR-24`、§7.1/§7.4 注 | 权威顺序 `v0.3.1→v0.3.2`；§0 基线指向 live git/`game_merge_status.md`；`UI-SCR-07` 改“wb_render/wb_app 已合 `4122a55`，小地图/概览未实现”；F-143/ART-02/ART-33/音频改“已合 main”（`4122a55`/`5bc164b`）；F-135/NFR-24 记 i1-wbhash 已合 `d7f7d78` + 剩余 open；§7.1/§7.4 注同步。**滚动提示**：收尾观测 game main 已到 `46f4fda`（22 未合），基线行需继续由 requirements/steward 每合并刷新（见派生 D6）。 |
| P0-03 F-22 写 `18B` 且误标 `[已实现-最小]` | 仍存在（`GAME_DEV_REQUIREMENTS.md:426`） | **FIXED** | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` F-22 行 | 改为“元素层 **18C** 部件（`ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `HeatSources`；18B 为暖层）/`ecology_state` 16B 子区归属（R0 T-03）”，状态改 `[缺口]`（`wb_save` 18C 占位、解码跳过；`elements` 临时映射 18B 暖层；`ecology_state` 待实现；见 `I4_WBSAVE_REPORT.md`）。 |
| P0-04 F-57 “8 阶段”名称/个数错误 | 仍存在（`GAME_DEV_REQUIREMENTS.md:476`） | **FIXED** | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` F-57 行 | 改为 `Command → Environment（含 2a/2b 子步）→ Perception → Planning → Adjudicate → Move → Cycle → Event` + `Publish` I/O 子步（R0 `C-02/STAGE-01..08`）。 |
| P0-05 M-14 哈希单源 vs main 现状 | **部分已解决**：i1-wbhash 已合 `d7f7d78`；`wb_world::hash` 已落盘（`world_layer_hash`/`LightStateHash`/`StateHashCache`/`HashSchedule`）；`wb_save::blake3` 已是 `wb_core::blake3` 薄重导出（经 `wb_world::hash`）；`HashCadence` 唯一在 `wb_core::hash`（`wb_save` 重导出）；`wb_save` 不再自建 `HashCadence`。**仍存在多源/待切**：① `wb_data/Cargo.toml:22` 仍直依赖外部 `blake3 = "=1.8.9"`，`wb_data/src/hash.rs` 直接调用（`wb_mod::hash` 经 `wb_data::hash::blake3_32`）；② `wb_world/src/gen/hash.rs` 仍有 `Hasher256` 草案哈希（生成期，待切 `wb_core::blake3` 并 bump `GEN_VERSION` 重录金值）；③ `wb_narrative/src/hash.rs` 经 `wb_save::blake3` 薄重导出（同一实现，可择机直引 `wb_core::blake3`）。 | **PARTIAL / OPEN（余项转派生 D1/D2）** | `synthesis/blueprint/SHARED_CONTEXT.md` §15 ②（状态注）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` F-135/NFR-24；`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` H-20 备注 | game 仓只读，未改源码；文档已如实标注 open 与剩余 crate/符号；派生任务见 §五 D1/D2（与在飞 `fix-m14-hash-patrol-c` 协同）。 |

## 二、P1（19 条）

| 编号 | 复核结论 | 状态 | 改动/说明 |
|---|---|---|---|
| P1-01 SHARED_CONTEXT 过期（日期/M-12/M-13/§4/§5/§15） | 仍过期（最后更新 12-17、无 M-12/M-13、§15 ③ “在写”、§4 全待决、§5 A-01 旧 10 字段措辞） | **FIXED** | `SHARED_CONTEXT.md`：第 3 行日期→2026-12-18；§4 加“2026-12-18 注：Q1–Q6 均已在 02/10/25/23/24 章与 R0 闭合”并给引用；§5 A-01 改 R0 v0.3.2 `C-01/H-01..H-12` 12 字段零填充（含 `state` 位分配；旧 `rsv` 措辞作废）；§15 ③ “（已落盘，2026-12-18）”；§15 ② 补 i1-wbhash 已合 + 剩余多源；新增 §16“M-12/M-13 索引与 M-13 命名消歧”（M-12 在 synthesis 未找到定义，编号保留；M-13=R2 NEEDS-MASTER 批量裁决；连字符/无连字符约定）。 |
| P1-02 R0 头“19 个专题” | 仍为 19（实际 20） | **FIXED** | `CONTRACTS-R0.md:3` → “20 个专题”。 |
| P1-03 GAME_DEV v0.3.1 / “§6 NFR/ARCH” | v0.3.1 属实已改 v0.3.2；**“§6 应为 §8”系报告误判**：现行文件 `## 6. 非功能需求（NFR）与架构要求（ARCH）`、`## 8. 追踪与治理`，§6 指向正确 | **FIXED**（仅版本号） | `GAME_DEV_REQUIREMENTS.md` line 5 → `v0.3.2`；§6 引用保留并核验正确。 |
| P1-04 PERF_BUDGET 头“13 章唯一来源/v0.2” | 仍存在（PB v1.2 头仍写旧口径） | **FIXED** | `PERF_BUDGET.md:3` 改 R0 v0.3.2 三层分工（C-04=预算数字唯一权威；PB/EV-P=实测来源；13 章=执行引用与分频 owner）；`13-性能工程与基准.md` §1 头/§1.3 标题改“执行引用；数字权威见 `〔R0:C-04〕`”；R2I-0093 → FIXED。 |
| P1-05 TOOLCHAIN_DECISIONS 仓库事实过期 | 仍写 main 10 crate/stable/零第三方 | **FIXED** | `TOOLCHAIN_DECISIONS.md` 文件头“当前仓库事实”按 main `f888a23` 刷新（13 active crate、`rust-toolchain.toml` 1.100.1、wb_data serde/ron/blake3、wb_mod serde/ron、wb_app optional bevy =0.20.1、其余零第三方）；§1 行、§2.3、§4.1 D-01/D-02/D-03、§4.2 同步；历史“fix-i0-contract worktree”列保留为过程记录。 |
| P1-06 R2_ISSUES_REGISTRY 未落盘输入/状态/计数过期 | 仍写 r2-group 未落盘、22 未关 P0/P1 | **FIXED** | `R2_ISSUES_REGISTRY.md/.json` + `-SUMMARY.md`：输入落盘状态更正（a–f/signoff/closure 均已落盘）；R2I-0076…0084（分册 F-01…F-08/伞条目）与 R2I-0093 → FIXED（fix_ref 指向 `fix-volumes-final-log.md` / 本日志）；统计 OPEN 49→39 / FIXED 185→195，未关闭 P0/P1 22→12；§2 清单按 JSON 重生成 12 行；closure blockers 重算。 |
| P1-07 I-07/I-08/I-09 回填覆盖 | 部分已由 `apply-ideas-verdicts`（i07/i08）与 i09 批次落盘：I-07 见 03/24/27；I-08 见 04/20/21/27；I-09 见 23/27；`GAME_DEV` F-187…F-196；R0 §8.3 `V04-11…V04-16`；27 章 T 台账。**仍缺**：10/11/26 章未引 I-07/I-08/I-09；themes/volumes 0 引用 | **PARTIAL**（余项转派生 D5） | 未强行改 10/11/26（10/11 无对应 owner 规格节；26 需按用例族补条目，交 apply-ideas 后续批次统一）；已在日志登记缺口。 |
| P1-08 IDEAS_REGISTRY 仅 3 行 | 仍 3 行全 open；ideas.json 已 adopted_* | **FIXED** | `synthesis/ideas/IDEAS_REGISTRY.md` 重写为 I-01…I-09 九行 + 实际裁决状态（adopted_B / adopted_B0 / adopted_B_staged / adopted_partial_Dprime / adopted_partial_A_Blite_Dlite / adopted_partial_v2_gated）与关联章节；`verify_all` `state.ideas_sync` mismatch=0。 |
| P1-09 VERIFY_ALL_STATUS 过期 | 已由 state-steward 于 22:24 重跑（full，36 项，FAIL 0）；本任务收尾再跑 full 刷新 | **CLOSED-ALREADY**（并已刷新） | `synthesis/qa/VERIFY_ALL_STATUS.md` / `verify_all_status.json` / `verify_all.log`：最新 PASS 29 / FAIL 0 / WARN 3 / SKIP 4，门禁 PASS。 |
| P1-10 game_merge_status 过期 | 已由 state-steward 刷新（`f888a23`、13 合并、tag 齐；后续合并随 `merge-*.md` 追加） | **CLOSED-ALREADY** | `synthesis/ops/game_merge_status.md` 现为 12-17 深夜盘点；注意 game main 持续前进（收尾 `46f4fda`），以 `git log` 为准。 |
| P1-11 volumes/01 旧版 PB v1.1/ledger v1.2/EV-P01…P35 | 仍存在 | **FIXED** | `synthesis/volumes/01-overview-reference-architecture.md`：PB v1.1→v1.2、ledger v1.2→v1.3、EV-P01…P35→EV-P01…P87（§7.2/§7.2.6）共 10 处；头部 R0 注补“现行 v0.3.2（最小勘误，不改本册引用行号）”。 |
| P1-12 themes/20 旧 PB v1.0/ledger v1.1/EV-P01…P16/script-bench 未分配 | 仍存在 | **FIXED** | `synthesis/themes/20-engineering-pitfalls-community.md`：PB v1.2、ledger v1.3、EV-P01…P87、GAP-P01…P21、script-bench EV-P25…P28、render-demo EV-P17…P24、`wb_headless bench` 骨架已合/ToyDriver 占位（共 8 处）。 |
| P1-13 themes/09 `Good` 枚举含 Potion/Coin 与 M-07-1 冲突 | 仍存在（line 294 含 Potion、缺 Hide/Weapon） | **FIXED** | `synthesis/themes/09-economy-trade-production.md` P9 数据结构 `Good` 改为与 08 章 `GoodId`/M-07-1 一致的 16 核心商品（含 Hide/Weapon，不含 Potion；药水走 ext 槽）。 |
| P1-14 volumes/06 512 MiB 总上限 | 仍存在（line 253、line 512） | **FIXED** | `synthesis/volumes/06-data-save-modding-reverse-engineering.md`：`raw_len` 改为按档 2/8/32/64 MiB（`C-03/NET-01`/`C-04/MEM-06`，不再使用 512 MiB 总上限）；`snapshot_max_bytes=512 MiB` 同步改为分档 `max_snapshot_bytes`。 |
| P1-15 R0 v0.3.2 新勘误无实现承接 | 复核 game main：`wb_world/src/gen/rng.rs` `StageSlot` 仍 0–15（无 `GEN_HISTORY` 槽 16）；`wb_save/src/terrain.rs:1,678` 18C 占位、解码跳过；`sections.rs` 无 `ecology_state` 子区常量、无段 10 `elem_backlog_cursor`/`coarse_backlog` | **OPEN（转派生 D2/D3）** | 文档侧：GAME_DEV F-22 改 18C + `[缺口]`；NFR-24/F-135 注剩余项；实现缺口记入 §五 D2/D3（i6-worldgen / i4-wbsave 后续任务）。 |
| P1-16 verify_all.mjs 自身规格过期 | `STATE_CSV_SPECS` impl_tasks 9 列已由 `gate-tooling-arch` 更新（已一致）；`dir.r2_deliverables` 仍列 9 个旧名（0/9 WARN）；links 抽检 116/426 偏窄 | **FIXED**（主要；链接抽检范围扩大未做） | `workspace/scripts/verify_all.mjs` `QA_R2_DELIVERABLES` 改为现行 12 份（R2_ISSUES_REGISTRY.md/.json/-SUMMARY、r2-group-a..f、themes-final-signoff、volumes-final-signoff、triage-closure-verification）→ 12/12 PASS；`dir.ideas_verdicts` 9/9 PASS；`links_spotcheck` broken=0。扩大链接全量扫描留待 verify_all owner（新检查已含 contracts.refs/ideas_sync/extra_index_counts）。 |
| P1-17 directives.csv 21 行缺列 | 已由 state-steward 修复（6 列 43 行，含 D41–D43） | **CLOSED-ALREADY** | `verify_all` `state.csv.directives` PASS（rows=43 header=6 cols ok）。 |
| P1-18 GATE-09/10/11 与 PB/ledger 称 `wb_headless bench` 不存在 | 仍写“不存在” | **FIXED** | `CONTRACTS-R0.md` GATE-09/10/11、`PERF_BUDGET.md` 头/§2.2 行/GAP-P18、`evidence-ledger.md` §7.2 说明/§9.3 行：改“骨架已合（CLI `bench` + `ToyDriver` 占位，`d99793a`，非生产指标）；真实 driver/整机基线待产（GAP-P18 / EV-P88+）”；PB 号段规则同步 EV-P36…P87/EV-P88+。 |
| P1-19 game/docs/ARCHITECTURE.md & README.md 仍 I0 状态 | 复核 game main：`docs/ARCHITECTURE.md:3` 仍“状态：I0”；`README.md:6` 仍“当前处于 I0 脚手架”，crate 表多行“I0 占位” | **SKIPPED**（game 仓只读） | 转派生 D4（game docs owner / state-steward 更新 README/ARCHITECTURE 状态段与 crate 表）。 |

## 三、P2（14 条）

| 编号 | 复核结论 | 状态 | 改动/说明 |
|---|---|---|---|
| P2-01 EXTRA_INDEX 7 条字数偏差 | 复核 6 条偏差（theme-20/18/16 Note、15 附录、vol-05/vol-01 Note） | **FIXED** | `synthesis/themes/EXTRA_INDEX.md` 4 行、`synthesis/volumes/EXTRA_INDEX.md` 2 行按实测重写字数/字符数；`verify_all` `docs.extra_index_counts` mismatches=0。 |
| P2-02 00/27/26 字数声明漂移 | 00/27/26 正被并发编辑（i09/fix-r2-d/steward）；声明误差 ≤1% 且 27 章已注明“R2 定稿以 audit 复跑为准” | **SKIPPED**（并发编辑；低价值） | 建议 27 章 owner 在 R2 定稿时按 audit 复跑统一刷新。 |
| P2-03 10 条断链 | 复核 5 个文件（CH-08、fix-r2-0026-log、fix-r2-batch-log、fix-r2-batch2-log、R2_REVIEW_PLAN） | **FIXED** | `synthesis/blueprint/r1-changes/CH-08.md` 旧链接示例改纯文本；`fix-r2-0026-log.md` 27 章链接改正确相对路径（`../../从零开始…/27-术语表与决策记录索引.md`）；`fix-r2-batch-log.md`/`fix-r2-batch2-log.md` 旧 `../research/...` 链接改“（旧路径 …）”文本；`R2_REVIEW_PLAN.md` `](*.md)` 改 `](…/xx.md)`。`verify_all` `docs.links_spotcheck` broken=0。 |
| P2-04 R1_CHAPTER_BRIEFS 旧 19/20 嵌套路径 | 仍存在（63-64/372/381） | **FIXED** | `synthesis/blueprint/R1_CHAPTER_BRIEFS.md` 顶部加“历史文档提示（2026-12-18，patrol-f r1）”；旧名替换为 `19-元素与网格物理.md`、`20-内容数据大全-生物图鉴与交互规则.md`（剩余旧名 0）。 |
| P2-05 4 处不可解析 R0 token | 复核 4 处（04:1205 `C-01/A-01/D-01`；15:270 `C-02/DR-05`；vol02:922 `C-01/A-01`；vol07:1312 `C-03/P-08`）均存在 | **FIXED** | 分别改 `裁决 A-01 / D-01`、`DR-05`、`裁决 A-01`、`测试 P-08`；另修 verify_all 新报的 4 个 token（00-总纲要.md/fusion-notes `C-02/SAVE-04` 旧误引改写；vol07 `C-02/ENG-06` 误撞改顿号分隔）→ `docs.contracts_refs` unresolved=0。 |
| P2-06 evidence-ledger 号段/版本 | 仍写 `EV-P01 … EV-P99`、R0 v0.3.1 | **FIXED** | `synthesis/blueprint/evidence-ledger.md:18` 改 `EV-P01 … EV-P87`（预留 EV-P88+）；line 3 与 §9.2 的 `CONTRACTS-R0 v0.3.1` → `v0.3.2`。 |
| P2-07 R0-OPEN-09 未标关闭 | 复核 13 章已 `FD-01…FD-73`/planning 0.80/时间轮 4096；12 章已引 `SYS-0001…0094`；09 章按 PATH-01；24 章无旧行号引用 | **FIXED** | `CONTRACTS-R0.md` `R0-OPEN-09` 处置列改“已关闭（2026-12-18 复核，patrol-f r1）”并列出核验事实。 |
| P2-08 queue.md 旧 Wave-1 队列在头部 | state-steward 已更新 `queue.md`（顶部加 D42/D43 协议与冻结优先级、巡检 A–G 结果表）；旧 Wave-1/队列 A 段仍保留 | **PARTIAL / SKIPPED**（owner: state-steward） | 未改（并发编辑中且属 state-steward 职责）；建议折叠为历史。 |
| P2-09 tasks.csv 状态滞后 | 仍为旧行（BP-R2 in_progress、BP-R3/R4/R5 queued、BIBLE pending、P2-probes in_progress，缺 I0–I6/巡检/V0 行） | **SKIPPED**（owner: state-steward） | 状态表由 state-steward 维护；已在日志登记。 |
| P2-10 物种口径易混 | GAME_DEV F-28/F-127 仍写“40 种（main 内容包为 41 物种）”等 | **FIXED** | `GAME_DEV_REQUIREMENTS.md` F-28/F-127 统一为“C0 门槛 40；batch1 实产 41（超 1）；batch2 60 待审（未合 main）”。 |
| P2-11 巡检制度文件名/目录/线名不统一 | 台账已建（`ARCH_HEALTH_PATROL_LEDGER.md`，H-xx）；报告落 `synthesis/qa/patrol-*` 与 §2 的 `synthesis/ops/patrols/` 不一致；§4 用“组”未对齐“线” | **FIXED** | `synthesis/ops/ARCH_HEALTH_PATROL.md` §2 增“路径约定（并行/专线报告可落 `synthesis/qa/patrol-<line>-<round>.md` 并在台账登记；`synthesis/ops/patrols/` 保留例行报告；台账文件名统一）”；§4 增“线名对齐（A–G 线定义）”。 |
| P2-12 fix-themes-final-log 日期写 2026-12-17 | 仍为 12-17（依据引 12-18 材料） | **FIXED** | `synthesis/qa/fix-themes-final-log.md` 日期改“2026-12-18（21:00–21:20 +08:00，夜班跨日；原写 2026-12-17 有误，2026-12-18 patrol-f r1 更正）”。 |
| P2-13 `BASELINE_METRICS.md` 仅在 worktree | 复核 game main `docs/` 无该文件；正文无断链引用 | **SKIPPED**（game 仓只读） | 转派生 D6（合入 main 或确认不采用后清理分支/引用）。 |
| P2-14 M-13 同名不同义消歧 | 27 章 `K2-62` 仍只列 `M-01…M-11`；27 章正被并发编辑（22:35） | **PARTIAL** | `SHARED_CONTEXT.md` §16 增命名约定（裁决用连字符 `M-xx`；旧里程碑压测节点 `Mxx`；美术指标/测试族限定）；27 章 `K2-62/T250/T248` 待 owner 在下次编辑补 M-12/M-13/M-14（并发中未改）。 |

---

## 四、已核对一致（无需改动，抽样）

- R0 v0.3.2 本体：74 SystemId 行（核心 73 + SYS-8000）、`DEFAULT_FREQ_SPECS.len()==69`、23 段 0–22 + footer、TOC 55 B、TYPE 35/SAVE 24/CRATE 14/GATE 15、`R0-DEC-24`/`R0-OPEN-16` 与 v0.3.2 变更记录一致。
- 关键常量：16 B `TerrainBase` / 16 KiB `ChunkHot` / 4096 B `ElemChunk` / 64×64 `EcoDynamic` / 768 B `BlockPresence`（6 层×128 B）/ 4096 时间轮 / 预算 2320–4000 µs、规划峰值 800 µs / `GEN_VERSION=2` / `StateHash@50`+`world_hash@400`（`HashCadence::Every(400)`）/ 8 阶段枚举与 `wb_sim/src/phase.rs` 一致。
- `wb_core::blake3` 为唯一 BLAKE3 实现（`wb_world::hash::blake3`/`wb_save::blake3` 均为薄重导出）；`wb_script` 未创建；`wb_sim` 依赖白名单无 `bevy_*`/`wb_net`/`wb_mod`/`wb_narrative`。
- `themes/EXTRA_INDEX.md` 28 条、`volumes/EXTRA_INDEX.md` 22 条路径 100% 命中；`directives.csv` 43 行 6 列、`impl_tasks.csv` 39 行 9 列；`dir.ideas_verdicts` 9/9。

---

## 五、派生任务（转主进程/对应 owner）

| 编号 | 来源 | 任务 | 建议 owner |
|---|---|---|---|
| D1 | P0-05 余项（M-14 ①） | `wb_data` 去外部 `blake3 = "=1.8.9"` 依赖，`wb_data/src/hash.rs` 改调 `wb_core::blake3`（并同步 `wb_mod::hash` 间接路径与 `cargo tree` 门禁/TOOLCHAIN 授予表）；`wb_narrative::hash` 可直引 `wb_core::blake3`；同步更新 `wb_data/Cargo.toml` 注释与 `I2_WBDATA_REPORT` 未闭合项 | i2-wbdata / i1-wbhash 后续（或 `fix-m14-hash-patrol-c`） |
| D2 | P0-05 余项 + P1-15 | `wb_world::gen::hash::Hasher256` 切 `wb_core::blake3` 并 bump `GEN_VERSION` 重录金值；`StageSlot` 增 `GEN_HISTORY=16` 槽与两步派生式（R0 v0.3.2 `R0-DEC-24`/R2I-0175；槽 17–31 仍预留） | i6-worldgen 后续 |
| D3 | P1-15 | `wb_save` 实现 18C 三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `HeatSources`、16B `ecology_state` 子区、段 10 `elem_backlog_cursor`/`coarse_backlog`；`elements` 部件由临时 18B 暖层映射切到 18C 并折入 `WBH2`（升 tag/金样） | i4-wbsave 后续 |
| D4 | P1-19 | 更新 game `docs/ARCHITECTURE.md`（状态 I0→I6 进度）与 `README.md`（阶段句 + crate 表“I0 占位”状态、第三方依赖现状） | game docs owner / state-steward |
| D5 | P1-07 余项 | I-07/I-08/I-09 回填 10/11/26 章（按 owner 规格节）与 themes/volumes（若适用）；26 章补对应用例族条目；27 `K2-62/T248/T250` 补 M-12/M-13/M-14 | apply-ideas-verdicts 后续 / 27 章 owner |
| D6 | P0-02/P2-02/P2-13 | `GAME_DEV_REQUIREMENTS` §0/§7 基线改为“读 `git log`/`impl_tasks.csv` 生成或每合并必刷”（当前滚动：收尾 `46f4fda`/22 未合）；00/27/26 字数声明在 R2 定稿时按 audit 复跑刷新；`BASELINE_METRICS.md` 合入 main 或确认不采用 | game-dev-requirements / state-steward / i6-baseline |
| D7 | P0-01 | R0 v0.4 正式发布时把 V04-R7① 写入 `GATE-03`/`GATE-15` 正文并删临时注（本任务已在 v0.3.2 字面加限定注，消除实现误读） | R0 owner |

---

## 六、改动文件清单（本任务）

- 契约/共享：`synthesis/blueprint/CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`TOOLCHAIN_DECISIONS.md`、`R1_CHAPTER_BRIEFS.md`、`r1-changes/CH-08.md`
- 需求/专题/分册：`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`、`synthesis/themes/20-engineering-pitfalls-community.md`、`synthesis/themes/09-economy-trade-production.md`、`synthesis/themes/EXTRA_INDEX.md`、`synthesis/volumes/01-overview-reference-architecture.md`、`synthesis/volumes/06-data-save-modding-reverse-engineering.md`、`synthesis/volumes/02-world-grid-physics-climate.md`、`synthesis/volumes/07-engineering-pitfalls-project-matrix.md`、`synthesis/volumes/EXTRA_INDEX.md`
- 章：`从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md`（+fusion-notes）、`04-气候与生态.md`、`13-性能工程与基准.md`、`15-经验教训清单.md`
- 状态/台账/QA：`synthesis/ideas/IDEAS_REGISTRY.md`、`synthesis/qa/R2_ISSUES_REGISTRY.md`、`.json`、`-SUMMARY.md`、`synthesis/qa/fix-themes-final-log.md`、`fix-r2-0026-log.md`、`fix-r2-batch-log.md`、`fix-r2-batch2-log.md`、`R2_REVIEW_PLAN.md`、`synthesis/ops/ARCH_HEALTH_PATROL.md`、`ARCH_HEALTH_PATROL_LEDGER.md`、`synthesis/qa/VERIFY_ALL_STATUS.md`/`verify_all_status.json`/`verify_all.log`、`workspace/scripts/verify_all.mjs`、`synthesis/qa/fix-patrol-f-r1-log.md`（本文件）
- 说明：部分改动（SHARED_CONTEXT/PERF_BUDGET/evidence-ledger/TOOLCHAIN/theme/vol/R2 registry/GAME_DEV 等）在落盘后被 state-steward 的 `7b245f1` 等提交吸收；本任务收尾 commit 覆盖 `CONTRACTS-R0.md`、`ARCH_HEALTH_PATROL.md`、`ARCH_HEALTH_PATROL_LEDGER.md`、`verify_all.mjs`、`VERIFY_ALL_STATUS.*`、`00-总纲要*`、`07` 与本日志等剩余文件。
