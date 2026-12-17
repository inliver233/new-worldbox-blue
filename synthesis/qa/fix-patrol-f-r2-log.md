# fix-patrol-f-r2 修复日志（F 线第二轮一致性巡检文档侧修复）

- **任务**：`fix-patrol-f-r2`（对应 `synthesis/qa/patrol-f-consistency-r2.md` / `-SUMMARY.md`：P0×3 / P1×10 / P2×9）。
- **范围**：仅 docs 仓（`E:/新worldbox项目调查/参考项目`）；不改 game 仓；不碰 `workspace/scripts/`（`fix-patrol-e-r2` 并发）与 `synthesis/ops/game_merge_runbook.md`（并发）。
- **快照**：docs 仓起始 HEAD `ebcabdc`（工作树含他进程改动：`synthesis/qa/impl-review-simroot-bootstrap.md`、`merge-v0-01-*`、`artqa-real-assets-r1*`、`patrol-e-tests-gates-r2*` 等，未动）；game 仓 `main` 起始 `96a9a4a`（报告快照）→ 修复期间推进到 **`9a12f0e`**（`b0eeaf6` merge V0-01 wb_api 契约增量 → `9a12f0e` fix(arch): finish M-14 hash single-source，即 `c2c985b` 已为 main 祖先）；未合分支 27 个（`git branch --no-merged main`）。
- **核对事实（game main `9a12f0e` 静态读码，2026-12-18 深夜）**：
  - `wb_core::hash::HashCadence`（enum）规范；`wb_api/src/lib.rs` `pub use wb_core::hash::HashCadence`（已合）；`wb_save` 重导出。
  - `wb_data/Cargo.toml` 已无 `blake3` 外部依赖（`serde`/`ron` only）；`wb_world/src/gen/hash.rs` `Hasher256` 改为 `wb_core::blake3::Hasher` 增量封装；`GEN_VERSION` 2→3；`wb_narrative/src/hash.rs` 直引 `wb_core::blake3`。
  - **`wb_net/src/hash.rs:578` 仍有 `pub struct HashCadence { sync_every, keyframe_every, hash_each_batch }`**（同名异型，未删）；`fix/patrol-c-r2`（`9c0a2bb`）已改名 `NetHashCadence`，**未合 main**。
  - `wb_world/src/chunk.rs`：`CHUNK_META_BUDGET_BYTES=156`、`ChunkMeta` 编译期断言 `size_of::<ChunkMeta>()==152`、`Chunk`=16 KiB+152 B=16,536 B；**全仓无 168 B 结构**。
  - `rust-toolchain.toml` = `channel = "1.100.1"`。
- **修复汇总**：P0×3 → 文档侧修复/加注 3（其中 2 项为部分：脚本/CI 与裁决冲突待 owner）；P1×10 → 文档侧修复 5（F2-P1-01/06/07/08 + F2-P1-04 部分）、跳过 5（game 仓/steward/scripts）；P2×9 → 文档侧修复 6（F2-P2-01/03/04/06/07 + 01 含多处）、跳过 3（steward/scripts/game）。**CLOSED-ALREADY 0**（全部问题在核对时仍存在或部分存在；其中 M-14 主体已在核对窗口内随 `9a12f0e` 合入，已按最新事实登记）。
- **改动文件**：25 个（见下「文件清单」）；新增 1 个（本日志）。

---

## 一、P0（3 条）

| 编号 | 核对结论 | 文档侧修复（文件:行） | 状态 / 备注 |
|---|---|---|---|
| F2-P0-01 D44 `wb_app` 白名单 | 仍存在：文档侧 `TOOLCHAIN_DECISIONS.md:25`、`ARCHITECTURE_LAYERING_GUIDELINES.md:17,114` 为旧白名单；`CONTRACTS-R0.md` §8.5 已有 `V04-CRATE-01`；`check_layering.mjs` / `game/scripts/check_deps_gate.sh` 仍缺（脚本并发由 e-r2/CI owner 处理） | `synthesis/blueprint/TOOLCHAIN_DECISIONS.md:25` 依赖列增 `wb_world/wb_data/wb_path/wb_headless`（注 D44）；`:4` 快照刷新 `9a12f0e`；`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md:4` 增 D44/D45 修订注、`:18` L4 允许依赖增四项、`:115` 反模式改「不得直接改 `WorldMap`（允许依赖 `wb_world` 读只读数据）」；`synthesis/blueprint/CONTRACTS-R0.md:483` CRATE-13 行加 v0.4 候选注（冻结行不改）、`:1042` §8.5 补编号注；`从零开始…/02-技术栈与架构.md:84` CRATE-13 行加 D44 注 | **PARTIAL（文档侧 FIXED；脚本/CI SKIPPED-OWNER）**：`workspace/scripts/check_layering.mjs`、`game/scripts/check_deps_gate.sh` 未动（并发/他仓），交 e-r2/CI owner |
| F2-P0-02 Chunk 168 vs 152 | 仍存在：v0.4 草案/D45 C-15 裁 168 B；R0 `C-04/MEM-05` 156 B 名义；02/03/13/PB 156 B；03 章写「162→168」错误推算；game main 实测 `ChunkMeta`=152 B（无 168） | `synthesis/blueprint/CONTRACTS-R0.md:1046` 新增 §8.6 注记（C-15：168 B 候选 vs 实测 152 B 冲突待裁 H-53）；`synthesis/blueprint/PERF_BUDGET.md:3` 头注、`:28` 新增 §0.4 候选对照、`:234` 表头加注、`:239` 表下口径注；`03-世界生成与地形.md:272`、`:937` 改实测 152 B（删 162→168 推算，补正确断言）；`:86`/`:391` GEN_VERSION=3；`02-技术栈与架构.md:209`、`:260` 加注；`13-性能工程与基准.md:81` 表头加注 | **PARTIAL（文档侧 FIXED；裁决冲突 OPEN→H-54）**：裁决值 168 B 与代码 152 B 冲突需 R0 owner/`doc-r0-v04-publish` 裁；文档已统一注「v0.4 候选 168 B / 名义 156 B / main 实测 152 B」 |
| F2-P0-03 M-14 残余 / `wb_net` HashCadence | 部分已随 game main `9a12f0e` 修复：`wb_api` 重导出 `HashCadence`、`wb_data` 去外部 blake3、`Hasher256`→blake3 + `GEN_VERSION`=3、`wb_narrative` 直引；**`wb_net/src/hash.rs:578` 同名 struct 仍在**（`fix/patrol-c-r2` `9c0a2bb` 改名 `NetHashCadence` 未合） | `synthesis/blueprint/SHARED_CONTEXT.md:3` 更新注、`:173` §15② 改「规范类型唯一 + wb_net 同名副本 open」并记 `9a12f0e` 收口；`synthesis/qa/arch-layering-u38.md:5` 增 M-14 回改注、`:26` 改「`wb_api` 收拢/重导出，规范在 `wb_core::hash`」；`synthesis/blueprint/CONTRACTS-R0.md:1046` §8.6 核对行；`GAME_DEV_REQUIREMENTS.md:591/880/1004` M-14 状态刷新；`27-术语表…:425/626` GEN_VERSION=3 | **PARTIAL（主体 FIXED；余 `wb_net` 副本 FIXING→H-55）**：待 `fix/patrol-c-r2` 合入后关闭 |

---

## 二、P1（10 条）

| 编号 | 核对结论 | 处理（文件:行） | 状态 |
|---|---|---|---|
| F2-P1-01 GAME_DEV 基线/状态列 | 仍存在：`f5fba43` 非祖先、v0.3.1、9 类灾害、41+10、F-28「未合 main」、F-125 lore 14 条、§7.2/§7.3 旧表、main `53b5d43`/24 未合 | `GAME_DEV_REQUIREMENTS.md:5` 删 `f5fba43`；`:23` v0.3.2 + 12 可生成灾害（14 判别值）+ 52 神力 + 设计总量/实产分层；`:25` 增滚动注（main `9a12f0e`、27 未合、V0-05 分支 `ba5eaa0`）；`:26` 滚动数；`:85`/`:92` 52 项；`:134/145/223/256` 状态刷新；`:439` F-28；`:576` F-125 lore 122 条（14 文件）；`:922/938/940/954/970-971` §7 标历史快照并更新 i6-content/content-batch2 行；`:1004` T-next-02；`:591/880` M-14 | **FIXED（文档侧）** |
| F2-P1-02 game README/ARCHITECTURE I0 | 仍存在（game 仓文件） | 未改（只改 docs 仓；建议交 game docs owner） | **SKIPPED（game 仓）** |
| F2-P1-03 P1-15 残留（StageSlot 16 / 18C） | 仍存在（game 实现缺口；R0 v0.3.2 已登记） | 未改（实现任务 `gen-history-slot16`/i4-wbsave；已在 R0 与 GAME_DEV 有登记） | **SKIPPED（game 实现）** |
| F2-P1-04 I-07/08/09 回填余章 | 部分存在：`IDEAS_REGISTRY.md:17` 页脚「I-09 批次进行中」；10/11/16/26 章 0 引用 | `synthesis/ideas/IDEAS_REGISTRY.md:17` 改「I-09 已落盘（9/9 同步）」；`16-里程碑路线图.md:91` 滚动观测增 I-07/I-08/I-09 挂点；10/11/26 章完整回填未做（交 `apply-ideas-verdicts` 后续） | **PARTIAL（页脚+16 章已修；余交 owner）** |
| F2-P1-05 看板/状态滚动 | 仍存在（steward 域：`game_merge_status.md`、`queue.md`、`impl_tasks.csv`） | 未改这些文件；`ARCH_HEALTH_PATROL_LEDGER.md` 观测刷新 `9a12f0e` 并登记 H-53…H-57 | **SKIPPED（steward；ledger 已更新）** |
| F2-P1-06 蓝图「当前状态」陈述过期 | 仍存在（13:959、22:1302、26:11/93、18:115-118、16:91-102） | `13-性能工程与基准.md:959`、`22-宏观历史与涌现叙事.md:1302`、`26-Demo与逻辑验证用例集.md:11,93`、`18-启动提示词.md:115,117,304`（toolchain `1.100.1`、O-18-07 关闭）、`16-里程碑路线图.md:91`（滚动观测块）、`:897` O-16-14 标 D45 已裁 | **FIXED（文档侧）** |
| F2-P1-07 TOOLCHAIN 快照/白名单 | 仍存在：快照 `f888a23`、wb_app 旧依赖、wb_data 外部 blake3 过期 | `TOOLCHAIN_DECISIONS.md:4` 刷新 `9a12f0e` 并记 M-14 收口（去 blake3 外部依赖）；`:25` D44；`:83` blake3 行复核；`:318` 现状段 | **FIXED（文档侧）** |
| F2-P1-08 PB 候选 vs 冻结对照 | 仍存在：PB 头「不改任何预算数字」与 R-2…R-5 候选并存、§3.3 表未列候选 | `PERF_BUDGET.md:3` 加 v1.2 注；`:28` 新增 §0.4「R0 v0.4 候选预算（R-1…R-9/D45）与现行冻结值对照」表（ENV-02/BUD-GEN/STG-7/STG-4U/PATH-01/MEM-05） | **FIXED（文档侧）** |
| F2-P1-09 verify_all 覆盖不足 | 仍存在（scripts；e-r2 并发修改 `verify_all.mjs`） | 未改（`workspace/scripts/` 并发，跳过） | **SKIPPED（scripts owner）** |
| F2-P1-10 CSV 枚举 / 回滚记录 | 仍存在（steward/verify_all owner） | 未改（`impl_tasks.csv`/`queue.md` 交 steward；回滚事件已在 GAME_DEV 滚动注记 `ba5eaa0`） | **SKIPPED（steward/scripts）** |

---

## 三、P2（9 条）

| 编号 | 核对结论 | 处理（文件:行） | 状态 |
|---|---|---|---|
| F2-P2-01 内容口径残留 | 仍存在：`GAME_DEV:23` 9 类灾害/41+10、`:85` 51 项、`21:8` 9 类灾害、`V0_PLAYABLE_SLICE:63` 9 类灾害、F-125 lore 14 条 | `GAME_DEV_REQUIREMENTS.md:23,85,92,576`；`21-天气灾害与神话神力.md:8` 改「12 可生成灾害（14 判别值）」；`V0_PLAYABLE_SLICE.md:63` 改 12 类可生成（14 判别值） | **FIXED（文档侧）** |
| F2-P2-02 「WP 数」无定义 | 全仓无定义（巡检清单项，非蓝图缺陷） | 未改蓝图；建议巡检清单改用已有族计数（FHE-T/ONB-T/ART-T/AUD-T）或在 27 术语表定义（交主进程/27 owner） | **SKIPPED（建议）** |
| F2-P2-03 V04 双轨编号 / §8 头 / CRATE-01 | 仍存在：R0 §8/§8.1 头「待主进程批准/待裁决」；V04-CRATE-01 未入 65 条 | `CONTRACTS-R0.md:955` 改「主进程已裁 D45·待 v0.4 发布」、`:959` D45 回写注（双轨+计数 66）、`:976` §8.1 头、`:1042` 计数注、`:1046` §8.6；`CONTRACTS-R0-v0.4-DRAFT.md:6` 快照注、`:7` D45 补注（66 条、Chunk 冲突） | **FIXED（文档侧）** |
| F2-P2-04 27 章 T250/K2-62 + 00 字数 | 仍存在：T250/K2-62 仅 `M-01…M-11`；00 多处 1,571 行/56,395 字 | `27-术语表与决策记录索引.md:358` T250、`:538` K2-62 改 `M-01…M-14`（补 M-12/13/14）；`:10`/`:1412` 字数快照注；`00-总纲要.md:32,161,194,527,655` 改「约 1,600+ 行（行/字数随修订滚动，以盘上实测为准）」 | **FIXED（文档侧）** |
| F2-P2-05 tasks.csv / queue 旧段 | 仍存在（steward 域） | 未改（交 steward） | **SKIPPED（steward）** |
| F2-P2-06 themes/20 GAP-P20 / IDEAS_REGISTRY 页脚 / 16:895 | 仍存在 | `themes/20-engineering-pitfalls-community.md:723` GAP-P01…P22；`IDEAS_REGISTRY.md:17`；`16-里程碑路线图.md:897` O-16-14 | **FIXED（文档侧）** |
| F2-P2-07 快照头（v0.4-DRAFT / HARDENING_BACKLOG / MVP_SCOPE_TRIAGE） | 仍存在（旧 sha 当现状） | `CONTRACTS-R0-v0.4-DRAFT.md:6`；`HARDENING_BACKLOG.md:6`；`MVP_SCOPE_TRIAGE.md:5` 均标「历史快照；2026-12-18 深夜已至 `9a12f0e`，现行以 `git log -1 main` 为准」 | **FIXED（文档侧）** |
| F2-P2-08 BASELINE_METRICS 分支 / runbook 回滚 | 仍存在（game 分支 / runbook 并发） | 未改（交 game owner / runbook owner） | **SKIPPED（game/runbook）** |
| F2-P2-09 测试数/audit WARN/layering delta | 仍存在（health/verify_all owner） | 未改（交下一轮 `main-health-check` / verify_all owner） | **SKIPPED（health/scripts）** |

---

## 四、连带修复（核对中发现）

| 项 | 文件:行 | 改动 |
|---|---|---|
| GEN_VERSION 2→3（M-14 `9a12f0e`） | `从零开始…/03-世界生成与地形.md:86,391`；`27-术语表与决策记录索引.md:425,626`；`GAME_DEV_REQUIREMENTS.md:591,880,1004` | 更新为 `GEN_VERSION = 3`、`Hasher256` 已委托 `wb_core::blake3`、`content_hash` 已 BLAKE3 |
| blake3 授予表事实 | `TOOLCHAIN_DECISIONS.md:4,83,318` | M-14 后不再引入外部 `blake3` crate（统一自实现 `wb_core::blake3`） |
| 内容包实产口径 | `GAME_DEV_REQUIREMENTS.md:23,576,922-980` | 101 物种（batch1 41 + batch2 60 随 `46f4fda` 合入）、lore 122 条（14 文件） |
| 任务状态刷新 | `GAME_DEV_REQUIREMENTS.md:134,145,223,256` | i6-story/i3-wbnet 已合→`[已实现-最小]`；i6-eco→`[待合]` |

---

## 五、改动文件清单（25 个）

1. `synthesis/blueprint/SHARED_CONTEXT.md`（:3, :173）
2. `synthesis/blueprint/CONTRACTS-R0.md`（:483, :955, :959, :976, :1042, :1046）
3. `synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`（:4, :18, :115）
4. `synthesis/blueprint/TOOLCHAIN_DECISIONS.md`（:4, :25, :83, :318）
5. `synthesis/blueprint/PERF_BUDGET.md`（:3, :28, :234, :239）
6. `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（§0、§1 UI-SCR-05、:134/145/223/256、F-28/F-125、§7.2/§7.3、T-next-02、F-135、NFR-24）
7. `synthesis/blueprint/V0_PLAYABLE_SLICE.md`（:63）
8. `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（:6, :7）
9. `synthesis/blueprint/HARDENING_BACKLOG.md`（:6）
10. `synthesis/blueprint/MVP_SCOPE_TRIAGE.md`（:5）
11. `synthesis/themes/20-engineering-pitfalls-community.md`（:723）
12. `synthesis/ideas/IDEAS_REGISTRY.md`（:17）
13. `synthesis/qa/arch-layering-u38.md`（:5, :26）
14. `从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md`（:32,161,194,527,655）
15. `…/02-技术栈与架构.md`（:84, :209, :260）
16. `…/03-世界生成与地形.md`（:86, :272, :391, :937）
17. `…/13-性能工程与基准.md`（:81, :959）
18. `…/16-里程碑路线图.md`（:91, :897）
19. `…/18-启动提示词.md`（:115, :117, :304）
20. `…/21-天气灾害与神话神力.md`（:8）
21. `…/22-宏观历史与涌现叙事.md`（:1302）
22. `…/26-Demo与逻辑验证用例集.md`（:11, :93）
23. `…/27-术语表与决策记录索引.md`（:10, :358, :425, :538, :626, :1412）
24. `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（观测行、r2 表 F 行、H-53…H-57、变更记录）
25. `synthesis/qa/fix-patrol-f-r2-log.md`（本文件）

> 未纳入提交：`workspace/scripts/*`、`synthesis/ops/game_merge_runbook.md`、`synthesis/ops/game_merge_status.md`、`workspace/state/*`、`synthesis/blueprint/INBOX.md` 及他进程新增 QA 报告（并发/他 owner）。

---

## 六、校验结果

- `node workspace/scripts/verify_all.mjs --fast --no-write --json`（2026-12-18 深夜，含 e-r2 并发改动后的 verify_all）：37 项 **25 PASS / 0 FAIL / 2 WARN / 10 SKIP**，gate **PASS**；WARN：`arch.layering`（P0=0 WARN=65，game head `9a12f0e`）、`arch.gate_config`（e-r2 新增 D44 三套门禁一致性检查：`game/scripts/check_deps_gate.sh` 仍缺 D44 项——属 e-r2/CI owner，非 docs 侧）。
- `node workspace/scripts/audit_reports.mjs`：`total=43 ok=37 warn=6`（error 0）。
- `node workspace/scripts/audit_deep.mjs`（只读）：`rows=43 ok=35 warn=8`。
- `node workspace/scripts/audit_blueprint.mjs --strict`：章节 28/28；锚点 1446（失效 0）；跨章引用 27（失效 0）；错误 **0** / 警告 255；已刷新 `synthesis/qa/blueprint-audit-r1.{md,json}`。
- 自写相对链接扫描（25 个改动 md 文件）：真实断链 **0**。
- `git diff --check`：无新增空白错误（两处 CRLF 文件提示为既有换行约定）。

---

## 七、后续修复注（2026-12-18，任务 `wbnet-hashcadence-fix`）

- **wb_net HashCadence 已修**：game 分支 `fix/wbnet-hashcadence-fix`（基于 main `a84e261`，其上已有 patrol-C r2 的 `HashCadence → NetHashCadence` 改名）进一步把 `NetHashCadence.keyframe` 改为规范 `wb_api::HashCadence`（`wb_core::hash::HashCadence` 重导出），默认 `sync_every = STATE_HASH_INTERVAL(50)`、`keyframe = HashCadence::default() = Every(400)`；`due_on_tick` 委托规范 `due()`，`OnCommand` 经 `due_on_batch` 映射；新增映射/逐 tick 等价测试。`wb_net` 不再有同名 `HashCadence` 副本（D45 C-03 / F2-P0-03 的 wb_net 项关闭；待主进程合并该分支）。报告：`game/docs/WBNET_HASHCADENCE_FIX_REPORT.md`。
