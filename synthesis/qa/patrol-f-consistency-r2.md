# F 线巡检第二轮：文档—契约—实现一致性（patrol-f-consistency-r2）

> 任务：常设「架构/健康度巡检」F 线（文档-契约-实现一致性）第二轮严格巡检（对应 U39/D39、D43–D45）。
> 性质：**只读巡检**；全程未修改任何既有文件、未 commit、未建 worktree、未读 `repos/`、未跑 cargo 构建（避免写构建目录）。
> 工作根：`E:/新worldbox项目调查/参考项目`（docs 仓）；游戏仓 `E:/新worldbox项目调查/game`（只读）。
> 巡检时刻：2026-12-17 23:35–23:55（+08:00，UTC 15:35–15:55）。**两个仓库均在并发高频写入**：
> - docs 仓起始 HEAD `c9abccd` → `c8a9949`（v0.4 草案汇总）→ `7b0e641`（合并状态/D44 同步）→ **`53ccdc5`（主进程裁决回写 v0.4 草案 + 派生任务）**；收尾时仍有约 31 个未提交改动（`GAME_DEV_REQUIREMENTS.md`、`INBOX.md`、`queue.md`、`directives.csv`、`impl_tasks.csv`、`AGENTS.md`、`CLAUDE.md` 等）。
> - game 仓 `main` 起始 `53b5d43`（arch-sim composition root）→ 期间观测到 `4a61c4c`（V0-05 合并）在 2 分钟后被 `git reset --hard 53b5d43` 回滚（reflog 23:36:46→23:38:36）→ `1f5be7e`（CI dependency-gate 修复 + patrol-E）→ **`96a9a4a`（i6-powers-handlers 合并）**；未合分支数 22→26。
> - 本报告以收尾快照（docs `53ccdc5` 工作树、game `main@96a9a4a`、verify_all full 于 15:48Z、check_layering 于 15:35Z@53b5d43）为准，并逐处标注滚动项。
> 交付：本文件 + `synthesis/qa/patrol-f-consistency-r2-SUMMARY.md`。按任务只读要求，**未写 INBOX**（跨领域请求以本报告 §十 建议形式给出）。

---

## 〇、巡检结论速览

| 维度 | 结果 |
|---|---|
| 首轮 P0×5 现状 | **已闭合/已验证 3**（P0-01 GATE-03、P0-03 F-22、P0-04 F-57）；**部分/重开 2**（P0-02 转 P1 残留；P0-05 M-14 残余并发 now 出现 `wb_net` 同名 `HashCadence` → 列为 F2-P0-03） |
| 首轮 P1×19 现状 | **已修 12**（P1-01/02/04/06/08/11/12/13/14/16/17/18）；**已刷新但滚动 2**（P1-09/10）；**部分 3**（P1-03/05/07）；**仍开放 2**（P1-15 实现承接、P1-19 game 入口文档） |
| 首轮 P2×14 现状 | 已修 9；部分/跳过 5（P2-02 字数、P2-08 queue 旧段、P2-09 tasks.csv、P2-13 BASELINE_METRICS、P2-14 M-12/13/14 未进 27 章 K2-62/T250） |
| **本轮新问题** | **P0 = 3 / P1 = 10 / P2 = 9**（详见 §九） |
| 只读门禁 | `verify_all --fast --no-write`：36 项 **25 PASS / 0 FAIL / 1 WARN / 10 SKIP**（gate PASS）；`verify_all --no-write`（full）：**29 PASS / 0 FAIL / 3 WARN / 4 SKIP**（gate PASS）；`check_layering`：**P0=0 / WARN=72–73 / P1 49 / P2 23**；`audit_reports` 43/37 ok/6 warn；`audit_deep` 35/43 ok/8 warn；`audit_blueprint --strict` E0/W255（28/28 章、anchors 0/457 失效、links 0 断） |
| 总体判断 | R0 v0.3.2 四表 + 关键常量与 main 仍逐项对得上；首轮修复质量高（契约引用 3094 token 不可解析=0、断链≈0、EXTRA_INDEX 字数 0 偏差）。**新风险集中在「裁决已下、落地未齐」**：D44 依赖白名单只在 R0/指令里，未同步到 `check_layering.mjs` 与 game CI `check_deps_gate.sh`（合并 `feat/i5-first-screen` 即触发 P0/CI 红）；D45/C-15 `Chunk 168 B` 与 main 实测 `ChunkMeta 152 B` 冲突；M-14 残余在 `wb_net` 新增同名异义 `HashCadence`。另有一批「当前状态」陈述滞后（蓝图 13/16/18/22/26 章、game README/ARCHITECTURE、GAME_DEV 状态列、看板/queue）。 |

---

## 一、快照与并发说明

1. **docs 仓**：`c9abccd`（AGILE_PLAY_PROTOCOL）→ `c8a9949`（v0.4 草案）→ `7b0e641`（D44 + 合并状态刷新 + HARDENING_BACKLOG + v0.4 DRAFT 入库）→ `53ccdc5`（把主进程裁决 C-01…C-24/Q-01…Q-20 回写 DRAFT；`master-rulings-r0-v04.md` 入库）。收尾工作树约 31 项改动/新增：`GAME_DEV_REQUIREMENTS.md`（§7.1 重算、基线推进）、`INBOX.md`、`queue.md`、`directives.csv`（D45）、`impl_tasks.csv`（60 行，新增 V0 行）、`AGENTS.md`/`CLAUDE.md`（D44/D45）、`patrol-b-api-interfaces-r2.md`、`content-playability-review.md`、`merge-fix-patrol-e-ci-2026-12-17.md` 等。
2. **game 仓**：`main` 从 `53b5d43` 前进到 **`96a9a4a`**（中间 `1f5be7e` CI 依赖门禁修复、`96a9a4a` i6-powers-handlers）——三次 first-parent 提交；`git branch --no-merged main` 由 22 增至 **26**（新增 `feat/i6-fonts-ui-assets`、`feat/v0-10b-assets-bind`、`feat/v0-16-verify-scaffold`、`fix/m14-hash-patrol-c`）。**回滚记录**：`4a61c4c`（merge V0-05 session bootstrap）在 23:36:46 成为 HEAD，23:38:36 被 reset 回 `53b5d43`；`feat/v0-05-session-bootstrap` 仍含 `4a61c4c` 未合 main（`impl_tasks.csv` 已记“曾见 4a61c4c 未合”）。任何把 `4a61c4c` 当 main 祖先的文档/看板都需复核。
3. **新落盘裁决/规则**：`synthesis/qa/master-rulings-r0-v04.md`（D45，86 行，C-01…C-24 + Q-01…Q-20 全部采纳；总则 3 条；派生任务表）；`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（65 条统一编号）；`synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9，已由 fix-r2-c 回填）；`workspace/state/directives.csv` D43/D44/D45；`synthesis/blueprint/MVP_SCOPE_TRIAGE.md`、`HARDENING_BACKLOG.md`、`AGILE_PLAY_PROTOCOL.md`。
4. **game 关键实测事实（`96a9a4a`，静态读码）**：13 crate；`wb_core::sys::ALL=[Self;73]`、`DEFAULT_FREQ_SPECS.len()==69`；`wb_save` `SECTION_COUNT=23`、`TOC_ENTRY_BYTES=55`；`ChunkMeta=152 B`（`CHUNK_META_BUDGET_BYTES=156`）、`ChunkHot=16 KiB`、`ElemChunk=4096 B`、`ECO_BLOCK=64`；`wb_path` `PRESENCE_WORDS=16`（128 B/层×6 层=768 B/块）；预算 `(2320,4000)`、`STG-4` 峰值 800、时间轮 4096；`STATE_HASH_INTERVAL=50`、`DEFAULT_WORLD_HASH_INTERVAL=400`；`GEN_VERSION=2`；`content/` 101 物种（41+60）/104 规则（96+8）/52 神力/12 配方/12 建筑/12 科技/12 职业/26 生境/16 商品/13 天气/14 灾害/122 lore；`wb_api::PowerHandler` 已是 `preview + resolve + apply(&mut dyn PowerHost)`，`CommandKind` 15 变体（0–14）。

---

## 二、首轮 P0 逐条复核（5 条）

| 编号 | 首轮问题 | 现状 | 证据 | 判定 |
|---|---|---|---|---|
| P0-01 | R0 `C-04/GATE-03:748` 写“每 50 tick world_hash/StateHash”与 SYS-0086/TYPE-17/M-08-2 矛盾 | **已修**：GATE-03 改“每 50 tick 轻量 `StateHash` 逐字节一致；全图 `world_hash` 在 `HashCadence` 到期点（默认 400 tick/命令驱动/存档/检查点）一致（V04-R7① 回写…）”；GATE-15 同步限定；14 章 O-14-11 已“已裁决·M-08-2”关闭；16 章 O-16-14 已登记 `V04-R7①`；R0 §8.2 `V04-R7` 与 `master-rulings-r2-perf.md` R-7① 一致 | `CONTRACTS-R0.md:748,760,1004`；`14-测试与验证策略.md:961`；`16-里程碑路线图.md:895` | **CLOSED-VERIFIED**（v0.4 正式发布时删临时注即可，派生 D7） |
| P0-02 | `GAME_DEV_REQUIREMENTS` 基线/状态列失真且自相矛盾 | **部分修复（转 P1 残留）**：§0 基线已多次滚动（现写 main `53b5d43`、21 合并、24 未合；§7.1 注写 `1f5be7e`；line 5 仍写 `f888a23/其后 f5fba43+`）；`f5fba43` 经 `patrol-g-requirements-r2` 判非 main 祖先；实测收尾 main=`96a9a4a`、未合=26；**同文残留**：F-28（`:439`）“batch2 60 种待审（均未合 main）”、F-127（`:578`）“均在分支未合 main”、§7.3 `i6-content`/`content-batch2` 行“未审”，与同文 §0 已写 `content/` 随 `46f4fda` 入 main 互斥；line 23 需求来源章仍写 `CONTRACTS-R0.md v0.3.1` | `GAME_DEV_REQUIREMENTS.md:5,23,25,26,439,578,922-975`；game `git log/branch` | **PARTIAL → F2-P1-01** |
| P0-03 | F-22 写 `18B` 且误标 `[已实现-最小]` | **已修**：`:428` 改“元素层 **18C** 部件（`ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `HeatSources`；18B 为暖层）/`ecology_state` 16B”；状态 `[缺口]`（注明 18C 占位、临时映射 18B 暖层） | `GAME_DEV_REQUIREMENTS.md:428`；game `wb_save/src/sections.rs:93`（18C 占位）、`terrain.rs` | **FIXED**（实现缺口仍开，见 P1-15 残留） |
| P0-04 | F-57 “8 阶段”名称/个数错 | **已修**：`:478` 改 `Command → Environment（含 2a/2b 子步）→ Perception → Planning → Adjudicate → Move → Cycle → Event` + `Publish`，`[已实现-最小] 7fe50bf` | `GAME_DEV_REQUIREMENTS.md:478`；`wb_sim/src/phase.rs` | **FIXED** |
| P0-05 | M-14 哈希单源 vs main 多源（三份 blake3 + wb_save 自建 HashCadence） | **部分已解决 + 新复发**：`i1-wbhash` 已合 `d7f7d78`：`wb_world/src/hash/{blake3,cadence,canonical,state,world}.rs` 落盘；`wb_save/src/world_hash.rs:120` `pub use wb_core::hash::{HashCadence,…}`；`wb_save/src/blake3.rs` 为薄重导出；`wb_core` `HashCadence` 为 enum（`Every/OnSave/OnCommand/OnCheckpoint`）。**仍存多源**：① `wb_data/Cargo.toml:22` 外部 `blake3="=1.8.9"`，`wb_data/src/hash.rs:46` 直接调用，注释仍写“待 wb_core 提供统一 blake3 包装”（过期）；② `wb_world/src/gen/hash.rs:21` `Hasher256` 草案哈希 + `gen/seed_share` 仍以它为 `content_hash`（I-07 暂不硬拒绝）；③ **新发现**：`wb_net/src/hash.rs:578` 自建 `pub struct HashCadence { sync_every, keyframe_every, hash_each_batch }`——与 `wb_core::hash::HashCadence` **同名异型异义**，推翻 `SHARED_CONTEXT.md:173`“工作区唯一 `HashCadence`”；D45 `master-rulings-r0-v04.md` C-03/Q-03 已裁“删除 `wb_net` 本地 `HashCadence` 副本”；④ `wb_narrative/src/hash.rs` 经 `wb_save::blake3` 重导出（同一实现，注释过期） | `SHARED_CONTEXT.md:173`；`master-rulings-r0-v04.md` C-03；game `wb_net/src/hash.rs:578-610`、`wb_core/src/hash.rs:154`、`wb_data/src/hash.rs:46`、`wb_world/src/gen/hash.rs:21` | **PARTIAL / REOPENED → F2-P0-03**（`fix/m14-hash-patrol-c` 分支在飞） |

---

## 三、首轮 P1 逐条复核（19 条）

| 编号 | 现状 | 证据 / 说明 |
|---|---|---|
| P1-01 SHARED_CONTEXT 过期 | **FIXED** | `SHARED_CONTEXT.md:3` 最后更新 2026-12-18；§16 增 M-12/M-13 索引与 M-13 消歧；§4 加“Q1–Q6 已闭合”注；§5 A-01 改 R0 v0.3.2 12 字段；§15 ③ 已落盘。**新小残留**：§15② 仍称“工作区唯一 `HashCadence`”，未提 `wb_net` 副本（并入 F2-P0-03） |
| P1-02 R0 “19 个专题” | **FIXED** | `CONTRACTS-R0.md:3` 已改“20 个专题” |
| P1-03 GAME_DEV v0.3.1 / §6 | **PARTIAL** | `:5` 已 `v0.3.2`、§6 指向正确；**`:23` 需求来源章仍写 `CONTRACTS-R0.md v0.3.1`**（并入 F2-P1-01） |
| P1-04 PERF_BUDGET 头旧口径 | **FIXED（附注）** | `PERF_BUDGET.md:3` 已按 R0 v0.3.2 三层分工改写；`13-性能工程与基准.md` §1 头已改“执行引用”；R2I-0093→FIXED。**注**：PB v1.2 抬头“不改任何预算数字”与 R-2/R-3/R-4/R-5 候选新预算并存，PB 仅 GAP-P16/生态行补注、表体未列新候选（F2-P1-08） |
| P1-05 TOOLCHAIN 仓库事实 | **PARTIAL** | 文件头/§1/§2.3/§4.1 已按 `f888a23` 刷新（13 crate、1.100.1、wb_data serde/ron/blake3、wb_mod serde/ron、wb_app optional bevy）；**仍滞后**：快照 `f888a23`（现 `96a9a4a`）；`:25` wb_app 行允许依赖仍列 `wb_core/wb_api/wb_sim/wb_save/wb_render`（feature wb_mod/wb_net/wb_narrative），未含 D44 新批 `wb_world/wb_data/wb_path/wb_headless`（F2-P1-07） |
| P1-06 R2 台账过期 | **FIXED** | `R2_ISSUES_REGISTRY.md` 头已记输入落盘与 patrol-f r1 复核；统计 OPEN 39/FIXED 195/WONTFIX 3/DEFERRED 6/NEEDS-MASTER 16，未关闭 P0/P1 = 12（历史快照仍待归一新输入） |
| P1-07 I-07/08/09 回填 | **PARTIAL** | 现状 28 章引用分布：03(9)、04(3)、20(1)、21(2)、23(6)、24(1)、27(37)；**10/11/16/26 仍 0**，themes/volumes 仍 0；`IDEAS_REGISTRY.md` 9 行已齐（页脚仍写“I-09 批次进行中”过期）；D5 派生仍开（F2-P1-04） |
| P1-08 IDEAS_REGISTRY 仅 3 行 | **FIXED** | 9 行 + 实际裁决状态；`verify_all` `state.ideas_sync` ideas=9/verdicts=9/registry_rows=9/mismatch=0 |
| P1-09 VERIFY_ALL_STATUS 过期 | **CLOSED-ALREADY（滚动）** | 现报告 2026-12-17T14:50:45Z full：36 项 29 PASS/0 FAIL/3 WARN/4 SKIP；本巡检重跑与之一致（详见 §七） |
| P1-10 game_merge_status 过期 | **CLOSED-ALREADY（滚动）** | 已刷新到 `53b5d43`（本轮 23 次合并表 + tag）；实测 main 已 `96a9a4a`（落后 2 次合并 `1f5be7e`/`96a9a4a`）；与台账/queue 同步问题并入 F2-P1-05 |
| P1-11 volumes/01 旧版 | **FIXED** | `volumes/01-overview-reference-architecture.md:39,1012,1075,1095,1144` 已 PB v1.2 / ledger v1.3 / EV-P01…P87 |
| P1-12 themes/20 旧版 | **FIXED** | `themes/20-engineering-pitfalls-community.md:548,720,723` 已 v1.2/v1.3/EV-P01…P87；`:723` 仍写“GAP-P01…P20”（ledger 已至 GAP-P22，微瑕） |
| P1-13 themes/09 `Good` | **FIXED** | `themes/09-economy-trade-production.md:294` 已 16 核心（含 Hide/Weapon、不含 Potion，与 M-07-1/08 章一致） |
| P1-14 volumes/06 512 MiB | **FIXED** | `volumes/06-data-save-modding-reverse-engineering.md:253,512` 已按档 2/8/32/64 MiB（R0 `NET-01`/`MEM-06`） |
| P1-15 R0 v0.3.2 新勘误无实现 | **OPEN** | main 实测：`wb_world/src/gen/rng.rs:78-108` `StageSlot` 仍 0–15（`GEN_HISTORY` grep 0 命中）；`wb_save/src/sections.rs:90-96` 仅 `SUB_18A..18D`（`SUB_18C_ELEM` 注“占位”），无 `ecology_state` 子区常量；无 `elem_backlog_cursor`/`coarse_backlog` 编码。派生 D2/D3 未见新分支（F2-P1-03） |
| P1-16 verify_all spec | **FIXED（主要）** | `dir.r2_deliverables` 12/12；`dir.ideas_verdicts` 9/9；`state.csv.impl_tasks` 9 列通过；`docs.links_spotcheck` 仍只查 116/459 链接（窄，F2-P1-09） |
| P1-17 directives.csv 列 | **FIXED** | 45 行 6 列（D01…D45，含 D44/D45），`verify_all` PASS |
| P1-18 GATE-09/10/11 措辞 | **FIXED** | `CONTRACTS-R0.md:754-756` 已改“骨架已合（ToyDriver 占位、非生产指标）；真实 driver/整机基线待产（GAP-P18/EV-P88+）”；PB/ledger 同步 |
| P1-19 game README/ARCHITECTURE I0 | **OPEN** | `game/docs/ARCHITECTURE.md:3` 仍“状态：I0（2026-12-17）”、引 R0 v0.3；`game/README.md:6` 仍“当前处于 I0 脚手架”、`:70-75` 多 crate “I0 占位（I1/I2/I3/I4）”（F2-P1-02） |

---

## 四、首轮 P2 抽查（14 条）

- **已修（9）**：P2-01 EXTRA_INDEX 字数（`verify_all` `docs.extra_index_counts` 50 条 0 偏差）；P2-03 断链（本轮全量相对链接扫描仅 2 条示例性“假断链”，均在 r1 报告/修复日志文本内）；P2-04 R1_CHAPTER_BRIEFS 旧路径；P2-05 4 处不可解析 token（`docs.contracts_refs` 3094 token unresolved=0）；P2-06 ledger 号段/版本；P2-07 R0-OPEN-09 关闭；P2-10 物种口径（F-28/F-127 已写“C0 40；batch1 41；batch2 60 待审”，但状态列仍错，见 F2-P1-01）；P2-11 巡检制度路径/线名；P2-12 fix-themes-final-log 日期。
- **部分/仍开（5）**：
  - P2-02 字数声明：`00-总纲要.md:32,527` 仍写 27 章“1,571 行/56,395 字”，实测 27 章 **1,635 行**（并发扩写后漂移 +4%）；00 自身 687 行。
  - P2-08 queue.md 头部旧 Wave-1 队列仍在（`queue.md` 第 80 行后仍含“Wave-1 在飞（32）”“队列 A/B/C/D”旧段），新段在顶部追加。
  - P2-09 `tasks.csv` 仍未同步（47 行：`BP-R2 in_progress`、`BP-R3/R4/R5 queued`、`BIBLE pending` 等，无 I0–I6/V0/巡检行）。
  - P2-13 `game/docs/BASELINE_METRICS.md` 仍不在 main（`i6-baseline` 分支未合）。
  - P2-14 M-12/M-13/M-14 消歧：`27-术语表与决策记录索引.md:358 (T250)`、`:538 (K2-62)` 仍只列 `M-01…M-11`（M-12/M-13 未进；M-14 已进 §6 台账 `:649`）。

---

## 五、新变化一致性核对

### 5.1 D43（MVP_SCOPE_TRIAGE 冻结）与 D42 敏捷协议

- 数字自洽：`GAME_DEV_REQUIREMENTS.md` §0 `:29`、§8.7 `:1164-1180`、`queue.md`、`MVP_SCOPE_TRIAGE.md` 均为 **MVP-V0 174 / V1 142 / V2 32 / CUT 24 = 372**（折算 v2.0：174/140/30/18=362）；§7.1 行级表 `:927-936` 已按 patrol-g-r2 重算并加和正确（F 96+5+90+5=196；UI 0+5+26=31；ART 7+0+33=40；AUD 2+25+1=28；PLY 1+1+28=30）。
- D43 例外已登记但未“转正”：`content-batch2` 60 物种随 `46f4fda` 合入与 D43 字面“仅取 batch1 修复不引入 batch2 60 物种”冲突；`ARCH_HEALTH_PATROL_LEDGER.md:124` H-51 已登记为“非阻塞/在 queue/ledger 登记”，但 `queue.md:35` 仍写“仅取 batch1 修复不引入 batch2 60 物种”，`GAME_DEV` §0 又记 `content/` 101 物种已合——三处口径未统一（并入 F2-P1-01）。
- `V0_PLAYABLE_SLICE.md` §7.2/§7.3 已按 D43 移龙版 `first-accident`/`first-year`/`dragon` 到 M10（`:644`），FHE-R07/R14 在 `GAME_DEV` §0 `:29` 与 §8.7 一致。
- 其余：`HARDENING_BACKLOG` 111 条（HB-001…HB-111 连续、分类加总 26+16+13+15+10+10+6+3+2+7+3=111，波次 36+41+30+4=111，难度 48+47+16=111），快照 `b574f0c` 已标注；`AGILE_PLAY_PROTOCOL.md`（PWP v1.1）与 queue“敏捷迭代协议”一致。

### 5.2 D44（`wb_app` 依赖白名单）——传播断层（→ F2-P0-01）

| 落点 | 是否已写 | 证据 |
|---|---|---|
| `directives.csv` / `CLAUDE.md` / `AGENTS.md` | ✓ | D44 行；CLAUDE `:114`、AGENTS `:64` |
| `CONTRACTS-R0.md` §8.5 `V04-CRATE-01` | ✓ | `:1034-1042`（批准 wb_app→`wb_world/wb_sim/wb_save/wb_data/wb_path/wb_api/wb_core/wb_render/wb_headless`；L4 可依赖下层；`wb_headless→wb_app` 仍禁） |
| `GAME_DEV_REQUIREMENTS` / `queue.md` / `INBOX` | ✓ | 多处（`grep D44` 命中） |
| **`workspace/scripts/check_layering.mjs:71`** | **✗ 未同步** | `wb_app: ["wb_core","wb_api","wb_sim","wb_save","wb_render","wb_mod","wb_net","wb_narrative"]`——缺 `wb_world/wb_data/wb_path/wb_headless`；`feat/i5-first-screen` 的 `crates/wb_app/Cargo.toml` 已新增 `wb_world`/`wb_sim`/`wb_save` → 合并后 `LAY-DEP-01` 将判 **P0 非法依赖** |
| **`game/scripts/check_deps_gate.sh:117`** | **✗ 未同步** | `A["wb_app"]="wb_core wb_api wb_sim wb_save wb_render wb_mod wb_net wb_narrative"`（`1f5be7e` 修 CI 时仍未改）；遮挡同一合并（`F["wb_app"]` 仅禁 `wb_script`+引擎，但直接白名单先拒 `wb_world`） |
| **`TOOLCHAIN_DECISIONS.md:25`** | **✗ 未同步** | wb_app 允许依赖仍列旧五项+feature 三项 |

### 5.3 D45（R0 v0.4 草案裁决，`master-rulings-r0-v04.md`）

- 已落盘：裁决文件已入库（`53ccdc5`），草案 §3/§5 已标“已裁”；`directives.csv` D45、`CLAUDE.md:115`、`AGENTS.md:65` 均已记；草案 65 条（`V04-01…65`）+ 24 冲突 + 20 问。
- **未同步/待发布项**：
  - `CONTRACTS-R0.md:955` §8 头仍写“**待主进程批准**；现行权威仍为 v0.3.2”；`:974` §8.1 仍写“待主进程裁决”——D45 已裁，字面应改“主进程已裁·待 v0.4 发布”（P2，待 `doc-r0-v04-publish`）。
  - **编号双轨**：R0 §8–§8.5 仍用族编号（`V04-01…10`、`V04-CE-01…08`、`V04-R1…R9`、`V04-11…16`、`V04-ONB-01`、`V04-CRATE-01`，共 35 个）；草案/裁决用统一号 `V04-01…65`（CE→17…24、R→25…33、ONB→34、V001…007→35…41、新→42…65）。裁决正文直接引 `V04-40`/`V04-49`（仅草案号），而 13/14/16 章引 `V04-R7①`（族号）→ 在 v0.4 发布前并存（草案 §2.7/§2.2 有映射表，P2）。
  - R0 §8.5 新加 `V04-CRATE-01`（D44）未纳入草案 65 条与裁决（时间先后），发布时需合并计数（65+1=66，P2）。
  - 裁决 C 条与 main 落地对照（`96a9a4a`）：C-08/C-09 **已落地**（`wb_api/src/power.rs:800-822` `preview/resolve/apply(&mut dyn PowerHost)` 与 `command.rs:194-225` `CommandKind` 15 变体 0–14；`wb_net::time::TimeCtrl` 作登记偏差保留 ✓）；C-03 **未落地**（`wb_net` 副本仍在）；C-15 **值不一致**（见 §六 #3）；C-04 `wb_api::Layer` 仍 3 变体（`ids.rs:83-90`：Ground=0/Sky=1/Cave=2），六层在 `feat/arch-passgrid-cell-fix`；C-05 `Phase`、C-06 `Q12` 仍两套（待 `arch-p0-types-unify`）；C-01 `TYPE-36/37/38` 未进 R0 TYPE 表（仍止于 35；20/22/25 暂引“02 行 59”）；C-02 `data_hash` 别名待 v0.4 写；C-10/C-11/C-23 在 `v0-01` 分支。均为已登记的在飞派生任务。
- 新增派生任务：`arch-p0-types-unify`、`gen-history-slot16`、`water-flag-unify`、`doc-r0-v04-publish`（均未进 `impl_tasks.csv`/`queue.md` 的 T-next 编号，建议登记）。

### 5.4 I-07 / I-08 / I-09 回填

- `ideas.json` 9 项与 verdict 一致（`verify_all` `state.ideas_sync` mismatch=0）；`IDEAS_REGISTRY.md` 9 行（状态 adopted_B/adopted_B0/adopted_B_staged/adopted_partial_*/adopted_partial_v2_gated）。
- 章节覆盖：I-07→03/27（+GAME_DEV F-187/188、F-12）；I-08→04/20/21/27（F-189/190/35）；I-09→23/27（F-192…196、R0 §8.3 V04-11…16、`CONFLICTS`）。**缺口**：10（I-08 观察台）、11（I-07/08 UI 入口）、16（里程碑 I-07/08/09 挂点，现 0 引用）、26（用例族 `T-WG-42/43`、I-08 用例未登记）；themes/volumes 仍 0 引用。同 P1-07 派生 D5。

### 5.5 FHE / ONB 回填（`apply-fhe-backfill`，`bb2d022`）

- 已进：`00-总纲要.md`(1)、`01-需求与约束.md`(5)、`11-UI与图标设计规范.md`(5)、`14-测试与验证策略.md`(6)、`16-里程碑路线图.md`(2)、`17`(1)、`26`(14)、`27`(11)；R0 §8.4 `V04-ONB-01` 登记 `FHE-T01…T20` 与 `ONB-T01…T22` 并行族；GAME_DEV FHE-R07/R14 裁决与 `V0_PLAYABLE_SLICE` §6.2 #8 第一权威一致。
- 小残留：`FHE_ONBOARDING_SPEC.md:37` 的“代码现状快照”仍为 `f888a23`（已标只读快照，可接受）；`26:11` 仍称“正式内核 wb_* 与 wb_headless 尚未实现”（见 F2-P1-06）。

### 5.6 R-1…R-9 回填（`fix-r2-c`）

- 已落：03 §3.1.1（R-2 新预算 1024² ≤550/≤250、512² ≤130/≤65、2048² ≤2300/≤1000、rehydro ≤250；实测 526.6/234.3）；04 §12.4/§8.3（R-3 生态独立子预算 0.35/0.25/0.30 合计 0.9–1.0 ms、慢层 40 tick 分 8 片、NPP 2.5–3 ms/季、LOD 4→10/20；实测 1.8–2.5 ms 外推）；13 §2.1/§2.2/§2.6/§2.7（R-1/R-4/R-5：`ASTAR_SHORT_BUDGET` 512、`PATH_EXPANSIONS_PER_TICK=2048`、`PATH_SLICES_PER_TICK=32`、流场 1 片/tick、4u 子项 0.06/0.08/0.16、4096 规则 ≤~1600 查询/tick）；10 §3.4 48 B `WbInstance`（C-04）；23 快照 lane（R-9②）；R0 §8.2 `V04-R1…R9`。
- 待注意：`PERF_BUDGET.md` 抬头仍写“不改任何预算数字”、§3.3 表未列 R-2/R-3 候选值（仅 :286/:379 GAP 行有注）；R0 v0.3.2 冻结值（ENV-02 64k/tick `:672`、`PATH-01` 384、`MEM-05` 156 B）与候选值并存（设计上为 v0.4 候选，但被多章直接引用，建议加“候选/冻结”对照索引）。game `wb_path/src/astar.rs` 一般 512/局部 384/续扩 512–768/上限 2048 与 R-5 候选相容。

### 5.7 V04 候选与 `Chunk` 字节（新冲突）

- `Chunk` 三口径：R0 v0.3.2 `:716` `C-04/MEM-05` 表头“块元数据（156 B/块）”；`PERF_BUDGET.md:219`、`13-性能工程与基准.md:81`、`02-技术栈与架构.md:209/260` 均 156 B；`03-世界生成与地形.md:272` 写“名义 156 B…按 §6 实际结构为 162 B→对齐 168 B”；v0.4 草案 C-15/Q-13 与 D45 裁决 `master-rulings-r0-v04.md` C-15 裁“**168 B/块**（注旧 156 名义），02/03/13/PB 同步”；**game main 实测**：`wb_world/src/chunk.rs:43 CHUNK_META_BUDGET_BYTES=156`、`:222-233 ChunkMeta` 断言 `size_of::<ChunkMeta>()==152`、`:770` 测试 152、`Chunk = 16 KiB + 152 B = 16,536 B`（`const _: assert!`）。**“168 B”在 main 代码中无对应**（grep `168` 仅 offset 25:168 之外的无关命中）。→ F2-P0-02。

### 5.8 内容数字（蓝图设计量 vs 内容包实产）

| 项 | 蓝图（20/21 章 + 内容稿） | game `content/`（`96a9a4a`，`manifest.ron` 与 grep 双核） | 文档表述问题 |
|---|---:|---:|---|
| 物种 | 201 正式清单（189 基线；`20:691`） | **101**（batch1 41 + batch2 60；`creatures/**` id=101） | `GAME_DEV:439/578` 仍称未合 main；`:23` 写“189 生物”未区分设计/实产 |
| 规则 | 96 内容 + 8 模板 | **104**（96+8；`rules/*.ron`） | 一致 |
| 神力 | 41 必装 + E 组 10 + nuclear 可选 = 52 | **52**（A6+B10+C13+D12=41，E 10，`nuclear`；`powers.ron` 52 id） | `GAME_DEV:23` 写“41+10 神力”（漏 nuclear）；`:85` 写“51 项（及 `cancel_hazard`/`combo`/`nuclear` 可选）”——`cancel_hazard`/`combo` 已在 21 章 `:622` 的 E 组 10 项内，重复计为可选（口径错） |
| 灾害 | `HazardKind` 14 判别值 = 12 可生成 + Blight 预留 + Wildfire 仅 Cue（`21:5,90-93`） | **14**（`hazard_kinds: 14`） | `GAME_DEV:23` 与 `21:8` R1 摘要仍写“**9 类灾害**”；`V0_PLAYABLE_SLICE` V1-P05 `:63` 仍写“9 类灾害至少 4 类”（应为 12 可生成/14 判别值） |
| 天气 | 13 | 13 | 一致 |
| 配方/建筑/科技/职业 | 设计 87/105/55/52；内容包 | 12/12/12/12 | `GAME_DEV:23` 列 87/105/55/52 易被当内容包现状（建议标“蓝图设计总量”） |
| 生境/商品/lore | 26/16/122 | 26/16/122（lore 14 文件） | `GAME_DEV` F-125 `:576` 写“lore 14 条”（实为 14 文件/122 条） |

### 5.9 状态文件/看板

- `game_merge_status.md`：main `53b5d43`（落后 `96a9a4a` 2 次合并）；`ARCH_HEALTH_PATROL_LEDGER.md` 最新观测同为 `53b5d43`；`queue.md`“待合（20 个）”vs 实际 26；`GAME_DEV:26` “24 未合”vs 26；`impl_tasks.csv`（60 数据行）`i6-powers-handlers` 仍 `fixing / 3f8fc36`（实已合 `96a9a4a`）、`v0-05` 记“曾见 4a61c4c 未合”（与 reflog 一致）；`directives.csv` 45 行（D01–D45）结构正常；`tasks.csv` 未同步（P2-09）。
- `VERIFY_ALL_STATUS.md` 与 `verify_all_status.json` 为 22:50 快照（当时 directives 43/impl_tasks 39）；本轮 `--no-write` 重跑为 25–29 PASS 不变，但行数已变 → 下次 steward 刷新即可。

---

## 六、15 项关键数字三处对照（文档 / 台账·清单 / game 实测）

| # | 事实 | 文档（章/R0/GAME_DEV） | 台账/清单（ledger/PB/状态） | game 实测（`96a9a4a` 静态） | 判定 |
|---:|---|---|---|---|---|
| 1 | SystemId | R0 `:270` 74 行（核心 73+`SYS-8000`）；00/02 同 | `wb_core/src/sys.rs` 说明 73+69 | `sys.rs:238` `ALL:[Self;73]`、`:831` 断言 73；`DEFAULT_FREQ_SPECS.len()==69`（`:962`）、62 系统（`:1008`） | ✓ |
| 2 | SAVE 段/TOC | R0 `SAVE-00..22` + footer（24 行）、55 B/条 | I4 report 23 段 | `sections.rs:66 SECTION_COUNT=23`、`:353 TOC_ENTRY_BYTES=55`、`:485` 往返测试 | ✓ |
| 3 | 地形/chunk 字节 | R0 MEM-05 156 B（名义）；03:272 “162→168 B”；D45 C-15 裁 **168 B** | PB `:219` 156 B；13 `:81` 156 B；02 `:209/260` 156 B | `ChunkMeta=152 B`（`chunk.rs:43,233,770`）；`Chunk=16,536 B`；`ChunkHot=16 KiB`；`TerrainBase=16 B` | **✗ 156 / 162–168 / 152 三方冲突（F2-P0-02）** |
| 4 | 元素/暖层 | `ElemChunk` 4096 B；`EcoDynamic` 64×64、2 B+aux 1 B | R0 C-01 W-01/W-02 | `elem.rs:76,274` 4096 B 断言；`eco.rs:26-45` 64×64 | ✓ |
| 5 | BlockPresence 空间桶 | 768 B/块（6 层×1024 bit；1024² 768 KiB；CSR starts 384 KiB） | PB `:227`、13 §1.5 768 B | `wb_path/src/spatial.rs:29,54` 16×u64=128 B/层；6 层 `Layer` | ✓ |
| 6 | 预算阈值 | 2320 常规/4000 峰值 µs；规划峰值 0.80=4u 0.30+4p 0.50；PathQueue 1.0 上限；时间轮 4096 | PB §3.3/§3.4；13 §2 | `budget.rs:53,64,527-531` `(2320,4000)`、`STG-4.1==800`；`timewheel.rs:35` 4096 | ✓ |
| 7 | 哈希节奏 | R0 SYS-0086/TYPE-17/GATE-03/GATE-15：`StateHash@50`、`world_hash@400/命令驱动` | SHARED §15 M-08-2；12/13 章同 | `wb_core/src/hash.rs:135,138,155-167` 50/400/`Every(400)`；`wb_save/world_hash.rs:120` 重导出 | ✓（除 `wb_net` 同名副本，见 #15） |
| 8 | GEN_VERSION/金值 | 03/04/08/20 按 `GEN_VERSION`；I-07 注 2 | `gen/tests.rs` 金样 | `gen/rng.rs:36 GEN_VERSION=2`、`tests.rs:120`；生成期哈希仍 `Hasher256`（`gen/hash.rs:21`） | △（Hasher256 待切 blake3 + bump） |
| 9 | EV-P 号段 | 13 §3.3 索引 EV-P01…P87；各章 09/19/26 等已按映射替换 | ledger v1.3 出现 88 个号（P01…P87+P88 预留；`:18` 号段说明）；PB v1.2 同 | 原型目录 19（EV-P88+ 预留整机） | ✓ |
| 10 | content 计数 | 20/21 章与内容稿：201 物种/96 规则/52 神力（41+10+nuclear）/13 天气/14 灾害/26 生境 | manifest `counts`：101/96+8/52/26/16/12/12/12/12/122 | grep：powers.ron 52 id、recipes 12、buildings 12、tech 12、jobs 12、biomes 26、creatures 101、rules 104 | ✓ 实现；✗ 文档 “9 类灾害 / 51 vs 52 / lore 14 条” 需统一（F2-P2-01） |
| 11 | 测试数 | 各 merge 报告：1372→…→1652→**1699 passed @53b5d43**（56 bins）；main-health **1478 @46f4fda** | game_merge_status / merge 报告 / health 报告一致 | 静态 `#[test]` 计 1,693（`96a9a4a`，含 ignored/集成；未运行 cargo） | ✓（快照链自洽；`1f5be7e`/`96a9a4a` 尚未有测试数报告） |
| 12 | MVP 分诊 | GAME_DEV §0/§8.7、queue：174/142/32/24=372 | MVP_SCOPE_TRIAGE 372 条；折算 174/140/30/18=362 | — | ✓（算式核验通过） |
| 13 | 验收用例族 | V0-P01…P18；FHE-T01…T20；ONB-T01…T22；ONB-01…12；D43 FHE-R07 子集 ONB-01…08/11/12 | R0 V04-ONB-01；26 §2.1/§2.2；14 §1.3 | — | ✓（核数一致；26:11 现状陈述过期） |
| 14 | crate / 第三方 | R0 CRATE 14 行（13 active+`wb_script` 保留）；TOOLCHAIN 13 crate、wb_data serde/ron/blake3、wb_mod serde/ron、wb_app optional bevy | check_layering `crates=13`、`ALLOWED_THIRD_PARTY` 同 | 根 `Cargo.toml`:26 `bevy="=0.20.1"`；`wb_data/Cargo.toml:18-22` serde/ron/blake3；`wb_mod` serde/ron；`wb_app` bevy optional+feature `bevy_view` | ✓（D44 白名单未同步，F2-P0-01） |
| 15 | 哈希单源 / HashCadence | SHARED §15②“工作区唯一 `wb_core::hash::HashCadence`”；D45 C-03 删 `wb_net` 副本 | ledger v1.3 / PB v1.2 无 HashCadence 声明 | `wb_core/hash.rs:154` enum 唯一规范；`wb_save` 重导出；**`wb_net/hash.rs:578` 另立 struct 同名**；`wb_data` 外部 blake3；`Hasher256` 在 | **✗ 四源未清（F2-P0-03）** |

> 附：**“WP 数”口径缺失**——在 docs（28 章/专题/分册/blueprint/state）与 game（crates/docs/content）全量 grep 未找到 `WP-\\d+`/“WP 数”/work-package 的统一定义（仅 26 章出现 `PW1…PW5` 测试组、`W/P/H/C/E/PW/U/S/X` 章节类目）。建议主进程在 27 术语表定义或改用已有族计数（如 `FHE-T20`/`ONB-T22`/`ART-T27`/`AUD-T24`），否则巡检/审计无法对账（F2-P2-02）。

---

## 七、只读校验结果

| 命令 | 时间/快照 | 结果 |
|---|---|---|
| `node workspace/scripts/verify_all.mjs --fast --no-write --json` | 15:35Z，game head `53b5d43` | 36 项：**PASS 25 / FAIL 0 / WARN 1 / SKIP 10**，gate **PASS**；WARN=`arch.layering`（P0=0 WARN=72）；PASS 含 `notes.*`（23/20/14 note tree+format）、`audit.blueprint`（E0/W255）、`state.json.*`、`state.csv.directives`(rows=44 当时)、`tasks`(47)、`impl_tasks`(40 当时)、`dir.qa_core` 11/11、`dir.r2_deliverables` 12/12、`dir.ideas_verdicts` 9/9、`dir.contracts_r0` v0.3.2、`docs.contracts_refs` tokens=3094 unresolved=0、`state.ideas_sync` mismatch=0、`docs.extra_index_counts` 0 mismatch；SKIP=3 archived + audit.reports/deep + links_spotcheck + 4 cargo |
| `node workspace/scripts/verify_all.mjs --no-write --json`（full） | 15:48Z，game head `96a9a4a` | 36 项：**PASS 29 / FAIL 0 / WARN 3 / SKIP 4**，gate **PASS**；WARN：`audit.reports` 37/43（20-powder-toy、23-thrive、w01、w03、w04、w05 网页/统计口径）、`audit.deep` 35/43（warn 8）、`arch.layering` P0=0 WARN=73（head `96a9a4a`，crates=13 loc=209478 pub=10900 unsafe=0 hollow=7 dupTypes=39 oversized=96 unwrap=10 expect=80 panic=2 todo=68）；`docs.links_spotcheck` files=459/459 checked=116 broken=0；`audit.blueprint` chapters 28/28、anchors 0/457、links 0、crossrefs 0、unstamped 7526 |
| `node workspace/scripts/check_layering.mjs --json --no-baseline` | 15:35Z，head `53b5d43`（`game_dirty` 瞬时 true 系并发合并） | status **WARN**，**P0=0 / WARN=72**（findings P1 49 / P2 23）；metrics：crates 13、files 262、loc 202838、prod 168261、pub_lines 10765、unsafe 0、unwrap 10、expect 80、panic 2、allow_attr 42（prod 41）、glob_reexports 11、fs_hits 20、clock_hits 20、hollow_edges 8、undeclared 0、dup_types 36（watch 29）、oversized 90（hard 36）、tests 1365、ignored 12 |
| `node workspace/scripts/audit_reports.mjs` | 只读 | `total=43 ok=37 warn=6`（error 0；WARN 与上同 6 项） |
| `node workspace/scripts/audit_deep.mjs`（无 `--update`） | 只读 | `rows=43 ok=35 warn=8` |
| 全量相对 `.md` 链接扫描（自写一次性只读脚本，覆盖 blueprint/qa/ops/themes/volumes/ideas/草案 共 558 文件） | — | 仅 2 条“假断链”：`patrol-f-consistency-r1.md:349 -> relative.md`、`fix-patrol-f-r1-log.md:52 -> …/xx.md`（示例文本）；真实断链 0 |

> 未运行 `--with-cargo`（需写构建目录，违背只读）；测试数采用报告/静态 `#[test]` 计数。`arch.layering` WARN 由 65（46f4fda）→72（53b5d43）→73（96a9a4a）增长，主要是 `oversized/dupTypes/expect` 随合并自然增长；V0 期间按 D42/HARDENING 存量冻结、新增零容忍（建议 CI 用 `--since`）。

---

## 八、断链 / 不存在引用 / 过期“当前状态”文件

1. **断链**：真实断链 0；`EXTRA_INDEX` 50/50 命中（verify_all）。
2. **不存在/指错**：
   - `GAME_DEV_REQUIREMENTS.md:5` 指向 `f5fba43`（patrol-g-r2 已判非 main 祖先）作“快照+”；建议删。
   - `themes/20-...:723` “GAP-P01…P20”（ledger 已 GAP-P22）。
   - `IDEAS_REGISTRY.md` 页脚“I-09 批次进行中”（i09 已落盘）。
   - `CONTRACTS-R0.md:955/974` “待主进程批准/待主进程裁决”（D45 已裁）。
3. **过期“当前状态”类**（建议加“历史快照”头或刷新）：
   - `game/docs/ARCHITECTURE.md`（状态 I0、R0 v0.3、TYPE-01..34）、`game/README.md`（I0 脚手架、crate 表多行“I0 占位”、零第三方）。
   - 草案 `16-里程碑路线图.md` §1.6（`2026-12-18T13:37Z`：仍称 `i1-wbhash`/`i2-wbmod`/`i3-wbnet`/`i5-atlas`/`i6-poli`/`i6-wx`/`i6-content` “在飞”，实际均已于 22:0x–22:45 合入；`18-启动提示词.md:116-118` 称 `rust-toolchain.toml channel="stable"`（实为 `1.100.1`）、`wb_headless` 入口/`wb_app` 窗口尚未落盘、I1+ 进度快照停在 `i2-wbdata review_conditional`）。
   - 草案 `13:959`“`wb_headless` 与 `wb_headless bench` 尚未实现”、`22:1302`“`wb_headless scenario`/`wb_sim::history` 尚未实现”、`26:11/93`“正式内核 `wb_*` 与 `wb_headless` 尚未实现，全部 `[未运行]`”——均与 main（`wb_headless` CLI scenario/bench 骨架 + `wb_sim::story`/`history` 已合 `4d45329`）不符（建议统一改“实现已入 main、验收 `[未运行]`”口径）。
   - `GAME_DEV_REQUIREMENTS.md` 的 `F-28/F-127/§7.3`（同 §五/§二）。
   - `synthesis/qa/main-health-check-r1*`、`patrol-g-requirements-r2*`、`MVP_SCOPE_TRIAGE`（snapshot `1a8754d`）、`HARDENING_BACKLOG`（snapshot `b574f0c`）、`CONTRACTS-R0-v0.4-DRAFT` 头（`8b3d26e`）——均有快照标注，可接受；但其中 `main-health-check-r1` 所述“22 未合/1478 tests”已被 `96a9a4a` 超越，下一轮 health 需刷新。
   - `workspace/state/tasks.csv` 旧行（P2-09）。
   - `synthesis/ops/game_merge_status.md`、`ARCH_HEALTH_PATROL_LEDGER.md` 最新 main 观测 `53b5d43`（落后 2 合并）。
4. **一致性好的部分**：28 章 `audit_blueprint --strict` E0；锚点 457 无误；`CONTRACTS-R0.md` 与 game 的 16 B/16 KiB/4096/768/4096 桶/2320-4000/800/GEN_VERSION=2/StateHash@50/world_hash@400 全对；`verify_all` 新检查（contracts_refs/ideas_sync/extra_index_counts/arch.layering）全绿。

---

## 九、问题清单（本轮 P0 / P1 / P2）

> 编号 `F2-Px-nn` 仅为本报告用；正式台账由主进程分配 `ARCH-YYYYMMDD-nn` / `H-xx`。每条含证据、影响、最小修法、建议归属。

### P0（3 条，新发现或重开）

**F2-P0-01　D44 `wb_app` 依赖白名单只在契约/裁决，门禁脚本与 TOOLCHAIN 未同步——合并 V0 关键分支 `feat/i5-first-screen` 将触发 P0/CI 红**
- 证据：`master-rulings` 外的 `CONTRACTS-R0.md:1034-1042`（V04-CRATE-01 批准 `wb_app`→`wb_world` 等 9 个下层 crate）；`directives.csv` D44；`CLAUDE.md:114`、`AGENTS.md:64`；**但** `workspace/scripts/check_layering.mjs:71` `ALLOWED_INTERNAL.wb_app` 不含 `wb_world/wb_data/wb_path/wb_headless`（LAY-DEP-01 为 P0 规则）；`game/scripts/check_deps_gate.sh:117` `A["wb_app"]` 同样缺（`1f5be7e` 修复 CI 时未改）；`TOOLCHAIN_DECISIONS.md:25` wb_app 允许依赖仍列旧五项。触发面：`feat/i5-first-screen` 的 `crates/wb_app/Cargo.toml` 已加 `wb_world`/`wb_sim`/`wb_save`（分支注释自陈“白名单未列 wb_world”）。
- 影响：V0 第一屏分支合并即被 `check_layering` 判 P0 非法依赖、被 game CI `dependency-gate` 拒；要么回退依赖（返工），要么临时改门禁（绕闸），与 D44 裁决和 H-01/H-06/H-22/U40 可玩闭环直接冲突。
- 最小修法：① `check_layering.mjs` 的 `ALLOWED_INTERNAL.wb_app` 增 `wb_world,wb_data,wb_path,wb_headless`（并更新 `FORBIDDEN_TRANSITIVE.wb_app` 允许集与 `EXPECTED` 单测）；② `game/scripts/check_deps_gate.sh` `A["wb_app"]` 同步（并提交到 main，`1f5be7e` 之后一提交）；③ `TOOLCHAIN_DECISIONS.md:25` 同步；④ 在 `ARCH_HEALTH_PATROL_LEDGER` 登记“D44 门禁同步”完成证据（`check_layering --path <i5-first-screen worktree>` dry-run P0=0）。
- 归属：gate-tooling/check_layering owner + game CI owner + TOOLCHAIN owner（主进程可派单 worktree 同时验证）。

**F2-P0-02　D45/C-15 裁决 `Chunk 168 B/块` 与 main 实测 `ChunkMeta 152 B` 及 R0/02/13/PB 156 B 三方冲突**
- 证据：`synthesis/qa/master-rulings-r0-v04.md` C-15/Q-13：“`Chunk` 156 B vs 168 B…裁：v0.4 将 `C-04/MEM-05` 改 **168 B/块**（注旧 156 B 为名义值），02/03/13/PB 同步，不压紧”；`CONTRACTS-R0-v0.4-DRAFT.md:157/228/352` `V04-55` 同；`CONTRACTS-R0.md:716`（MEM-05 表头 156 B/块）、`PERF_BUDGET.md:219`（156 B/块）、`13-性能工程与基准.md:81`（156 B/块）、`02-技术栈与架构.md:209/260`、`03-世界生成与地形.md:272`（“名义 156 B…实际结构为 162 B→对齐 168 B”）与 `03` 的 `size_of::<Chunk>()` 断言；**game main `96a9a4a`**：`crates/wb_world/src/chunk.rs:43` `CHUNK_META_BUDGET_BYTES=156`、`:222-233` `ChunkMeta{revision u64,last_tick u64,min_elev i16,max_elev i16,active bool,dirty_any bool,_pad[2],dirty[u64;16]}` 并编译期 `assert!(size_of::<ChunkMeta>()==152)`、`:770`/`tests/terrain_contract.rs:72` 断言 `Chunk==16KiB+ChunkMeta`；全仓无 168 B 结构。
- 影响：v0.4 一旦按 168 B 冻结，契约值与代码 `const`/测试断言（152/156）直接矛盾；13 章/PB 内存表重算、03 章断言文字与“对齐 168”注均需返工；也与 `C-04/MEM-05` 预算核算冲突。
- 最小修法（二选一，主进程/ R0 owner 裁）：**A（推荐，不改代码）** 把 C-15/Q-13/`V04-55` 改为“`ChunkMeta` 152 B（≤ 预算 156 B/块名义；`Chunk`=16 KiB+152 B=16,536 B）”，02/03/13/PB 统一注“156 B 为名义上限、152 B 为实测结构、`size_of` 断言”；**B** 若确需 168 B（例如新增字段），先在 `wb_world` 落代码+断言并重录金值，再写契约（不推荐，违反“不压紧/不改金值”）。同步 `03:272` 删除“162 B→168 B”错误推算。
- 归属：R0 owner（v0.4 发布前）/ `doc-r0-v04-publish` + 03/13/PB owner。

**F2-P0-03　M-14 哈希单源残余重开：`wb_net` 同名异义 `HashCadence` 结构体在 main + `wb_data` 外部 blake3 + `Hasher256`**
- 证据：`SHARED_CONTEXT.md:173`（“工作区唯一 `HashCadence`”）；`master-rulings-r0-v04.md` C-03/Q-03（“规范类型 `wb_core::hash::HashCadence`；`wb_api` `pub use` 重导出；**删除 `wb_net` 本地 `HashCadence` 副本**”）；game `96a9a4a`：`wb_core/src/hash.rs:154` `pub enum HashCadence`（`Every(u64)/OnSave/OnCommand/OnCheckpoint`）为唯一规范；`wb_save/src/world_hash.rs:120` 重导出；**`wb_net/src/hash.rs:578-610` `pub struct HashCadence{sync_every:u64,keyframe_every:u64,hash_each_batch:bool}`（`i3-wbnet` `b574f0c` 引入，r1 时未在 main）——同名不同型不同义**；`wb_data/Cargo.toml:22` 仍依赖外部 `blake3="=1.8.9"`（`wb_data/src/hash.rs:46` 直调；注释“待 wb_core 提供统一 blake3 包装”过期）；`wb_world/src/gen/hash.rs:21` `Hasher256` 仍用于 gen/seed_share `content_hash`（不硬拒绝）；`wb_narrative/src/hash.rs:24-27` 经 `wb_save::blake3` 重导出（注释过期）。
- 影响：`wb_net` 的 `HashCadence` 与 `wb_core` 的 enum 同名：`use wb_net::hash::HashCadence` 与 `use wb_core::hash::HashCadence` 产生两套节奏语义（net 侧 `sync_every/keyframe_every` 可配 10–600/100–4000，core 侧 `Every(400)`），一旦接线/审校误用会导致 net 同步哈希节奏与回放金值不一致；`wb_data` 继续引入外部 blake3 使 `cargo tree` 三门控/TOOLCHAIN 授予表漂移（`HARDENING_BACKLOG` HB-050 已列 Top1）；`Hasher256` 使 gen 金值与 `wb_core::blake3` 两套摘要并存（`GEN_VERSION` 升版返工）。
- 最小修法：① `fix/m14-hash-patrol-c`（在飞）合并前补：删除 `wb_net/src/hash.rs` 本地 `HashCadence`，改为引用 `wb_core::hash::HashCadence` 或改名（如 `NetHashSchedule`，若字段语义确为网络配置）；`wb_api` 增 `pub use wb_core::hash::HashCadence`；② `wb_data` 去外部 `blake3` 依赖改调 `wb_core::blake3`（并删/改 `wb_data/src/hash.rs`、`Cargo.toml` 注释、check_layering `ALLOWED_THIRD_PARTY` 与 CI 授予表）；③ `Hasher256` 切 `wb_core::blake3` + bump `GEN_VERSION`（独立任务 `gen-history-slot16` 或 D2）并重录金值；④ `wb_narrative` 直引 `wb_core::blake3`（可择机）；⑤ 同步 `SHARED_CONTEXT` §15② / TRACKING。
- 归属：`fix/m14-hash-patrol-c` / `arch-p0-types-unify` / i6-worldgen / i2-wbdata。

### P1（10 条）

| 编号 | 证据 | 影响 | 最小修法 | 归属 |
|---|---|---|---|---|
| F2-P1-01 | `GAME_DEV_REQUIREMENTS.md:5`（`f5fba43` 非祖先）、`:23`（v0.3.1 + 9 类灾害 + 41+10）、`:25`（main `53b5d43`）、`:26`（24 未合；实 26）、`:439` F-28/F-127 `:578` “未合 main”（实 `46f4fda` 已合）、`:954-975` §7.3 旧行、`:927` 注 `1f5be7e` | D36/D37 总账失真，误判缺口/派工 | 以 `96a9a4a` 为基线一次性刷新：§0 三行、line 5/23、F-28/F-127/F-125 状态与 `lore 122`、§7.1–§7.3 删/标历史；建议由脚本读 `git log -1` + `impl_tasks.csv` 生成基线行 | game-dev-requirements / state-steward |
| F2-P1-02 | `game/docs/ARCHITECTURE.md:3`（I0、R0 v0.3、TYPE-01..34）、`game/README.md:6,70-76`（I0 脚手架/占位/零第三方）；compare main 13 crate 已实现模块 | 实现仓入口误导审校/新人 | 更新状态段与 crate 表（按 `Cargo.toml`+`git log`）；或顶部加“I0 快照，现状见 `docs/I*_REPORT.md`/`merge-*`” | game docs owner / steward |
| F2-P1-03 | P1-15 残留：`wb_world/src/gen/rng.rs:78-108` StageSlot 0–15 无 `GEN_HISTORY`；`wb_save/src/sections.rs:90-96` 18C 占位、无 `ecology_state`/`elem_backlog_cursor`/`coarse_backlog`；R0 v0.3.2 `R0-DEC-24`/`SAVE-18/10` | v0.3.2 勘误无实现承接；读档/元素层缺口 | 派/确认 `gen-history-slot16`（V1）、i4-wbsave 18C 三子块 + 16B `ecology_state` + 段 10 游标任务并写进 `impl_tasks.csv`/`queue.md` | 主进程 / i6-worldgen / i4-wbsave |
| F2-P1-04 | I-07/08/09 回填：10/11/16/26 章 0 引用、themes/volumes 0 引用（见 §5.4）；`IDEAS_REGISTRY` 页脚过期 | 裁决→蓝图断链（D5 未闭） | 26 章补 `T-WG-42/43`/I-08 用例族条目；11 章补 I-07 种子卡/I-08 观察台入口；10 章补 I-08 观察台可视规格；16 章 §1.6 映射加 I-07/08/09 挂点；修页脚 | apply-ideas-verdicts 后续 |
| F2-P1-05 | 看板/状态滚动滞后：`game_merge_status.md` main `53b5d43`、`ARCH_HEALTH_PATROL_LEDGER.md` 同；`queue.md` 待合 20 vs 26；`impl_tasks.csv` `i6-powers-handlers` fixing/3f8fc36（已合 `96a9a4a`）、`v0-05` 4a61c4c 回滚未记入 merge 报告/runbook；`i6-fonts-ui-assets`/`v0-10b-assets-bind`/`v0-16-verify-scaffold` 新分支未登记 | 合并盘点/派工误判 | steward 每合并后必刷（或写脚本生成）；补 `merge-i6-powers-handlers-*`、`merge-fix-patrol-e-ci-*` 报告；runbook 记“merge 后 reset 回滚”处置 | state-steward / merge runner |
| F2-P1-06 | 蓝图“当前状态”陈述过期：`13:959`、`22:1302`、`26:11,93`、`18:116-118`（`rust-toolchain.toml`=stable、I1+ 进度旧）、`16:91-102`（13:37Z 观测仍列已合分支为在飞） | 读章者按“未实现/未运行”误判已完成项或漏派 | 逐处改“实现已入 main（flip hash），验收用例 `[未运行]`”；16 §1.6 加“滚动观测”或按 `96a9a4a` 重生成；18:116 改 `1.100.1` | 13/16/18/22/26 章 owner（R2 收口批） |
| F2-P1-07 | `TOOLCHAIN_DECISIONS.md:4` 快照 `f888a23`、`:25` wb_app 依赖缺 D44 新批；`SILVER` 表与 `check_layering` ALLOWED 列表有 1 项差（blake3 过渡）已标 | 工具链事实再漂移 | 与 F2-P0-01 同步改 `:25` 并刷新快照至 `96a9a4a` | TOOLCHAIN owner |
| F2-P1-08 | `PERF_BUDGET.md:3` 抬头发 v1.2“不改任何预算数字”，但 R-2（BUD-GEN 550/250）、R-3（生态 0.35/0.25/0.30）、R-4（4u 0.06/0.08/0.16）、R-5（512/2048/32）已在章与 PB :286/:379 GAP 行；PB §3.3 表体仍只旧预算；R0 v0.3.2 冻结值（ENV-02 64k）与候选并存 | 以 PB 为“统一入口”的读者会拿旧预算对照新实测 | PB 加 §0.4“v0.4 候选预算（R-1…R-9）与现行冻结值对照表”（注明候选未生效）；R0 §8.2 反向索引；13 §3.3 已索引 ✓ | PERF_BUDGET / 13 章 owner |
| F2-P1-09 | `verify_all.mjs` `docs.links_spotcheck` 仅 checked=116/459；无“main HEAD 同步/裁决 vs 代码常量/白名单同步/过期状态句式”检查；WARN/SKIP 不阻断（H-16/HB-059 仍开） | 同轮问题下轮再犯 | 见 §十 门禁建议（新增 5 项检查） | verify_all owner / gate-tooling |
| F2-P1-10 | 资源/派工与状态口径：v0-05 `4a61c4c` 被 reset 后在 `queue.md`/merge 报告无记录；`feat/v0-05` 仍含该 commit；`impl_tasks.csv` V0 行状态枚举新增 `in_flight/in_review/fixing/queued` 不在 `verify_all` 校验枚举（spec 未更新会放过/误报） | 状态表可信度下降 | `verify_all` `STATE_CSV_SPECS` 增补 V0 状态枚举；steward 补记回滚事件；queue 更新在飞清单 | state-steward / verify_all owner |

### P2（9 条）

| 编号 | 证据 | 最小修法 |
|---|---|---|
| F2-P2-01 | 内容口径残留：`GAME_DEV:23` “9 类灾害/41+10 神力”、`:85` “51 项（及 cancel_hazard/combo/nuclear 可选）”、`21:8` R1 摘要“9 类灾害参数”、`V0_PLAYABLE_SLICE` V1-P05 `:63` “9 类灾害”、F-125 `lore 14 条`、`:23` 设计总量未标层 | 统一为“13 天气 / 12 可生成灾害（14 判别值）/ 41 必装 + E 组 10（含 cancel_hazard/combo）+ nuclear 可选 = 52 条 / lore 122 条（14 文件）”；`GAME_DEV:23` 标“蓝图设计总量”与“内容包实产 101/…/12”两栏 |
| F2-P2-02 | “WP 数”无定义（全仓 0 命中） | 27 术语表定义或改用现有族计数；巡检清单删该项 |
| F2-P2-03 | V04 双轨编号（族号 `V04-R7①/V04-CE-01/V04-ONB-01/V04-CRATE-01` vs 统一 `V04-01…65`）；`R0 §8:955/974` “待主进程批准/待主进程裁决”；`V04-CRATE-01` 不在草案 65 条 | v0.4 发布时以统一号重写 §8.x 并保留映射表；先改 §8 头为“主进程已裁（D45）·待发布”；草案补 1 条注记 CRATE-01（66） |
| F2-P2-04 | 27 章 `:358 T250`/`:538 K2-62` 仍 `M-01…M-11`；`00:32,527` 仍 1,571 行/56,395 字（实 1,635 行） | 27 章 T250/K2-62 补 M-12/M-13/M-14；00 字数声明改“约”或删 |
| F2-P2-05 | `tasks.csv`（47 行）与 `queue.md` 旧 Wave-1/队列 A–D 段仍留 | steward 折叠为历史并补 I0–I6/V0/巡检行（或标 `archived`） |
| F2-P2-06 | `themes/20:723` “GAP-P01…P20”（应为 …P22）；`IDEAS_REGISTRY` 页脚“I-09 批次进行中”；`16:895` O-16-14 备注“待…统一”（已登记 V04-R7①） | 三处精确字符串更新 |
| F2-P2-07 | `v0.4-DRAFT` 头快照 `8b3d26e` vs 其 SUMMARY `53b5d43` vs 裁决时 `96a9a4a`；`HARDENING_BACKLOG` `b574f0c`、`MVP_SCOPE_TRIAGE` `1a8754d` | 统一写“快照 ⩽53b5d43；现行 main 以 git 为准”，不把旧 sha 当现状 |
| F2-P2-08 | `BASELINE_METRICS.md` 仍只在 `i6-baseline` 分支；`v0-05` 4a61c4c 回滚未入 runbook | 合入或确认不采用后删引用；runbook 增回滚处置条款 |
| F2-P2-09 | 测试数缺 `1f5be7e`/`96a9a4a` 报告（1699@53b5d43 为最新）；`audit_reports`/`audit_deep` 6+8 WARN 长期存在无解释入口；`arch.layering` WARN 73 无趋势基线对比输出到状态报告 | main-health 下一轮补测；audit WARN 白名单说明；`verify_all` 输出 `arch.layering` 与 `arch_metrics_baseline.json` 的 delta |

---

## 十、Top 5 事实源冲突与对账/门禁建议

### Top 5 最需要马上统一的“事实源冲突”

1. **D44 白名单 vs 门禁/工具链（F2-P0-01）**：R0 §8.5/D44 已批准 `wb_app→wb_world` 等 9 下层，但 `check_layering.mjs:71`、`game/scripts/check_deps_gate.sh:117`、`TOOLCHAIN_DECISIONS.md:25` 仍是旧白名单；`feat/i5-first-screen` 一合就炸（P0/CI 红）。这是当前对 V0 可玩闭环最直接的阻塞型文档-实现冲突。
2. **`Chunk` 字节三方口径（F2-P0-02）**：D45/C-15 裁 168 B；R0/PB/02/13 写 156 B（名义）；03 写 162→168；main `ChunkMeta=152 B`（预算 156 B）。`CONTRACTS-R0` 是唯一权威，v0.4 若按 168 发布将与代码断言/金值冲突。
3. **M-14 哈希单源残余 + `wb_net` 同名 `HashCadence`（F2-P0-03）**：`wb_core::hash::HashCadence`（enum） vs `wb_net::hash::HashCadence`（struct）同名异型；`wb_data` 外部 blake3；`Hasher256`。r1 P0-05 未关且因 `i3-wbnet` 合入而扩面。
4. **`GAME_DEV_REQUIREMENTS` 状态列/多快照自相矛盾（F2-P1-01）**：同文 §0 说 `content/` 已随 `46f4fda` 合、F-28/F-127/§7.3 说未合/未审；`f5fba43` 非祖先；v0.3.1 字样仍在；main/未合计数滞后（53b5d43/24 vs 96a9a4a/26）。D36/D37 的总账失真会直接带偏派工与验收。
5. **蓝图/实现仓“当前状态”陈述过期（F2-P1-02 + F2-P1-06）**：`game/README.md`/`docs/ARCHITECTURE.md` 仍 I0+R0 v0.3；草案 13/16/18/22/26 章仍“wb_headless 尚未实现/全部 `[未运行]`/`rust-toolchain stable`/在飞表停在 13:37Z”。与 R0 契约本身不矛盾，但“读完以为没做/以为在做”的误判成本最高。

### 对 `verify_all.mjs` / 巡检对账的 6 条门禁建议（伪代码）

1. **`contracts.ruling_sync`（FAIL/WARN）**：解析 `master-rulings-r0-v04.md` 中裁值（如 `Chunk 168`、`HashCadence 唯一`、`wb_app 允许清单`）→ 对 `check_layering.mjs` 的 `ALLOWED_INTERNAL`/`THIRD_PARTY`、game 的 `wb_world` 常量（`CHUNK_META_BUDGET_BYTES`/`size_of` 断言）做静态比对；不一致报 FAIL 并列 `file:line`。本轮可立即暴露 D44 与 Chunk 两项。
2. **`game.head_sync`（WARN）**：`head = git -C game rev-parse --short HEAD`；扫 `GAME_DEV_REQUIREMENTS.md`、`game_merge_status.md`、`ARCH_HEALTH_PATROL_LEDGER.md`、`queue.md` 的 `main \`[0-9a-f]{7}\`` 与“未合 main（N）”数字；与 `git branch --no-merged main | wc -l` 比对，差 ≥1 合并/≥2 分支报 WARN 并列出谁过期。
3. **`docs.stale_status_phrases`（WARN）**：grep 草案章 `尚未实现|尚未落盘|未实现` 搭配 `wb_headless|wb_app|wb_\*|rust-toolchain.*stable`、`\[未运行\]` 段落、以及 `GAME_DEV`/`queue` 的“未合 main”状态行；凡相关模块已在 main（按 `git ls-tree main crates/...`）则报 WARN。
4. **`state.csv_schema` 扩展（WARN）**：`impl_tasks.csv` 增 `status ∈ {done,merged,in_progress,queued,pending,review_conditional,done_pending_review,fixed,in_flight,in_review,fixing,blocked,deferred}` 枚举 + 与 `git merge-base --is-ancestor <merge_commit> main` 互验（merged 必须为祖先；main 祖先必须 merged）。
5. **`docs.links_full`（WARN）**：把 `docs.links_spotcheck` 扩大到全部 `*.md`（排除 `reports/`、`repos/`、`web_refs/`、`prototype/`、审计报告文本与示例占位），设 30 s 预算；本轮真实断链 0 可作基线。
6. **`contracts.count_tables`（WARN）**：维护一份机器可读口径表（SystemId 74/73、freq 69、SAVE 23、TOC 55、TerrainBase 16、ChunkHot 16 KiB、`ChunkMeta` 152/156、ElemChunk 4096、Eco 64、Presence 768、wheel 4096、预算 2320/4000/800/1000、StateHash@50/`world_hash`@400、GEN_VERSION 2、content 101/104/52/12/12/12/12/26/16/13/14/122、MVP 174/142/32/24、EV-P01…P87、V04 66 条），同时校验 docs 关键行、`manifest.ron` 与 game 源常量；禁止旧值（`96 B/chunk`、`1024 桶`、`9 类灾害`、`41+10`、`156 B` 若裁 152、`18B 元素层`）出现在现行口径。

### 建议台账登记（供主进程建/追加 `ARCH_HEALTH_PATROL_LEDGER`）

| 建议 H | 来源 | 摘要 | 分诊 | 建议状态 |
|---|---|---|---|---|
| H-52 | F2-P0-01 | D44 `wb_app` 白名单未同步到 `check_layering.mjs` / `check_deps_gate.sh` / TOOLCHAIN | 阻塞可玩 | OPEN（当轮） |
| H-53 | F2-P0-02 | `Chunk 168 B` 裁决 vs `ChunkMeta 152 B`/156 B 三方冲突 | 阻塞可玩（契约） | OPEN（v0.4 发布前） |
| H-54 | F2-P0-03 | M-14 残余：`wb_net` 同名 `HashCadence` + `wb_data` 外部 blake3 + `Hasher256` | 阻塞可玩 | OPEN（并入 H-20/`fix/m14-hash-patrol-c`） |
| H-55 | F2-P1-01…10 | GAME_DEV 状态列/多快照、game 入口文档 I0、v0.3.2 实现承接、I-07/08/09 余章、看板/queue/impl_tasks 滚动、草案状态句式、TOOLCHAIN 快照、PB 候选对照、verify_all 覆盖、CSV 枚举 | 非阻塞（文档/门禁） | OPEN/FIXING |

---

## 十一、备注与局限

1. **只读**：未修改任何既有文件（仅写本报告与 `-SUMMARY.md`）；未 commit；未读 `repos/`；未运行 `cargo`、未运行 `audit_deep --update`、未运行 `verify_all` 写报告模式（全部 `--no-write`）。
2. **滚动快照**：巡检窗口内 docs 前进 4 个提交（+31 未提交）、game 前进 3 个合并（并有 1 次 merge+reset 回滚）；`check_layering` 的 `game_dirty=true` 与 `git status == clean` 交替出现，系并发合并瞬时态。凡“滞后 1–2 合并/分支数 24 vs 26”类问题按“滚动披露”处理，最终以主进程处理时的 `git log -1` 为准；**F2-P0-01/02/03 三项为结构性冲突，不随滚动消失**。
3. **测试数**：未跑 `cargo test`（只读约束），采用各 merge 报告 + 静态 `#[test]` 计数（1693）交叉印证；`1f5be7e`/`96a9a4a` 的实测通过数待下一轮 `main-health-check` 补。
4. 本轮 F 线只做一致性与门禁证据核对，不对实现正确性/性能达标作判定（归 C/E/G 线）。

> 完。F 线第二轮巡检（patrol-f-consistency-r2）——报告正文。
