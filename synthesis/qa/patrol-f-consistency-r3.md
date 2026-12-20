# F 线巡检第三轮：文档—契约—实现一致性（patrol-f-consistency-r3）

> 任务：常设「架构/健康度巡检」F 线（文档-契约-实现一致性）第三轮严格巡检（对应 U39/D39、D43–D47）。
> 性质：**只读巡检**；未修改任何既有源码/契约正文、未 commit、未读 `repos/`、未跑 cargo 构建（避免写构建目录）；唯一写入 = 本报告、`patrol-f-consistency-r3-SUMMARY.md` 与 `INBOX.md` 追加 1 条。
> 工作根：`E:/新worldbox项目调查/参考项目`（docs 仓）；游戏仓 `E:/新worldbox项目调查/game`（只读）。
> 巡检时刻：2026-12-18 04:00–04:45（+08:00）。两个仓库仍在并发写入：
> - docs 仓起始 HEAD `c7572a4` → 巡检中 **`4a9dbcd`**（04:20「docs(v0): refresh acceptance checklist r2 with merged V0 evidence」），收尾工作树约 22 项并发改动/新增（`INBOX.md`、`V1_SCOPE_PLAN.md`、`patrol-c-code-quality-r3.md`、`patrol-g-requirements-r3.md`、多份 `impl-review-*` 等，均未触碰）。
> - game 仓 `main` 起始 **`9933317`**（03:43:49，merge patrol d r2）→ 巡检中 **`f67303a`**（04:16:17，merge chore hardening S batch 1），未合分支 **19 → 18**，worktree 38 行；最新有报告测试数 **2219 passed / 0 failed / 16 ignored（75 bins）@ `9933317`**（`merge-fix-patrol-d-r2-2026-12-18.md`）。
> 交付：本文件 + `synthesis/qa/patrol-f-consistency-r3-SUMMARY.md` + `INBOX.md` 追加 1 条。

---

## 〇、巡检结论速览

| 维度 | 结果 |
|---|---|
| r2 P0×3 现状 | **已闭/已验证 2**（F2-P0-01 D44 白名单门禁三套同步 ✓；F2-P0-03 M-14 代码侧收口 ✓）；**仍开 1**（F2-P0-02 Chunk 168 B：文档已统一 168，但 game main 仍 `ChunkMeta=152 B`/预算 156，且无实现任务 → 重开为本轮 **F3-P0-02**） |
| r2 P1×10 现状 | **已修/关闭 3**（F2-P1-01 基线行、F2-P1-06 章内状态、F2-P1-08 PB 对照）；**部分 4**（F2-P1-04/05/07/09/10 中部分）；**仍开 3**（F2-P1-02 game README/ARCH I0、F2-P1-03 实现承接、F2-P1-05 看板滚动） |
| r2 P2×9 现状 | 已修 6（P2-01 内容口径多数、P2-03 V04 双轨头、P2-04 27 章/00 字数、P2-06 三处、P2-07 快照头）；仍开/部分 3（P2-05 tasks.csv/queue 旧段、P2-08 BASELINE_METRICS、P2-09 测试/audit/layering delta） |
| **本轮新问题** | **P0 = 2（新 1 + r2 残留重开 1）/ P1 = 14 / P2 = 12**（详见 §九） |
| 只读门禁 | `verify_all --fast --no-write --json`：37 项 **PASS 26 / FAIL 1 / SKIP 10**，gate **FAIL（exit 1）**；`verify_all --no-write --json`（full）：**PASS 30 / WARN 2 / FAIL 1 / SKIP 4**，gate **FAIL（exit 1）**；唯一 FAIL = **`arch.layering` P0=1 WARN=65**（新 P0：`wb_app` 默认启用 `bevy_view` vs LAY-DEP-03「bevy 必须默认关闭」）；`arch.gate_config` PASS diffs=0；`check_layering --json --no-baseline`：**P0=1 / WARN=65**；`audit_reports` 43/37/6；`audit_deep` 43/35/8；`audit.blueprint` E0/W255（28/28 章、anchors 0/457 失效、links 0 断）；`docs.links_spotcheck` files=538/538 checked=116 broken=0（覆盖仍窄） |
| 总体判断 | **契约四表核心数值与 main 仍高度一致**（SystemId 73/69、SAVE 23/55 B、ElemChunk 4096、Eco 64、Presence 768、预算 2320/4000/800、wheel 4096、StateHash@50/world_hash@400、GEN_VERSION=3、content 101/163/104/52/26/12、lang 1398、assets 7 页 2907 帧/131 物种/135+45 图标、T1 `wb_api::save::seg`、52 神力/12 范例/40 占位、CommandKind 15 变体 0x0001–0x000F、perf p99 0.933 ms、`gate_eligible` 均核对通过）。**新风险集中在三处**：① 门禁规则未跟随 i5-first-screen 的「默认 `bevy_view`」变更 → `verify_all` 首次转红（P0）；② D45 C-15 `Chunk 168 B` 只有文档侧落地、代码侧无任务（P0 残留）；③ **v0.4 候选草案（已裁待发布）的落地状态/判别码/接口签名/`WB_API_VERSION` 未随 12-18 凌晨大批合并刷新**，若按现文发布 v0.4 将冻结错误值（P1 集群，Top 3）。另有大批「当前状态」陈述滞后（`game_merge_status.md` 仍停在 `53b5d43`、`SHARED_CONTEXT` §15②、`R0 §8.6`、`GAME_DEV §7.1/§7.4`、`game/README`/`ARCHITECTURE` I0），以及 D46 单一真源未回填 25/11 章与 V0-13。 |

---

## 一、快照与滚动说明

1. **docs 仓**：`c7572a4`（r2→r3 进展登记）→ `4a9dbcd`（V0 验收清单 r2 刷新）。收尾工作树约 22 项并发改动：`synthesis/blueprint/INBOX.md`（并发重写/行尾变化）、`V1_SCOPE_PLAN.md`+SUMMARY、`patrol-c-code-quality-r3.md`、`patrol-g-requirements-r3.md`（及其 `_part2/_part3`）、`state-hash-coverage-audit*`、`merge-fix-patrol-d-r2-2026-12-18.md`、多份 `impl-review-*`（content-alignment-r2、content-registry-addendum、i3-m5-custody、i6-evo-observatory-p0、v0-08-slice-run、v0-14-input-script）等。本报告以收尾快照（docs `4a9dbcd` + 上述未提交文件、game `f67303a`）为准，并对滚动项标注。
2. **game 仓**：`main` `9933317`（03:43:49）→ `f67303a`（04:16:17，`merge(chore): hardening S batch 1`，含 `ed70654` 适配 + `455ef23` S-batch-1）。`git branch --no-merged main` = **18**：`chore/hardening-s-batch-2`、`feat/arch-ai-dsl-unify`、`feat/content-registry-addendum`、`feat/i0-verify-entry`、`feat/i3-m5-custody-jobs-build`、`feat/i6-audio-kira`、`feat/i6-baseline`、`feat/i6-evo-observatory-p0`、`feat/i6-headless-validate-content`、`feat/i6-perf-regress`、`feat/i6-realdriver`、`feat/v0-08-slice-run`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-16-verify-scaffold`、`feat/v0-T2-session-save`、`feat/v0-T3-content-bootstrap-driver`、`feat/v0-T4-chronicle-producers`。worktree 38 行，另见 `v0-T5-fauna-save-view`、`v0-T6a-powerruntime-borrow`、`v0-T7-real-scenario`、`v0-app-three-merge`、`hardening-s-batch-3`、`i6-art-polish-r2`、`i6-audio-assets-mvp` 等工作树（tip 暂等于 main 或未建分支）。
2. **滚动尾注**：本报告落盘时最后观测 docs `bfbad59`（04:37，docs(v1): V1 scope plan）、game `f67303a`、未合分支 **20**（并发新建，较 04:20 的 18 再增 2）；所有「18/19/20 未合」类计数按滚动披露，结构性结论（P0/P1）不受影响。
3. **最新测试证据**：`merge-arch-p0-passgrid-merge-2026-12-18.md`（`4f5525d`，74 bins，2203 passed/0/16）→ `merge-fix-patrol-d-r2-2026-12-18.md`（`9933317`，75 bins，**2219 passed / 0 failed / 16 ignored**）；`f67303a` 的合并报告/测试数在巡检窗口内尚未落盘。
4. **巡检窗口内已被他进程修复的项**：`V0_ACCEPTANCE_CHECKLIST.md` 于 04:20 由 `v0-acceptance-checklist-r2` 刷新（快照 `9933317`，含 assets 7 页/2,907 帧/131 物种、perf p99 0.9330 ms、`gate_eligible=true`、`wb_app` 默认 `bevy_view`、V0-P01…P18「部分 18」等），故 r2 时「验收清单停在 `1f5be7e`/assets 空」的问题已不成立；但其「2203@4f5525d」与最新「2219@9933317」差 16 测试（P2）。
5. **本报告未运行 cargo**（只读约束），所有 game 事实来自 `git log/show/branch`、静态读码与已落盘 merge 报告。

---

## 二、r2 P0 逐条复核（3 条）

| 编号 | r2 问题 | 现状与证据 | 判定 |
|---|---|---|---|
| F2-P0-01 | D44 `wb_app` 依赖白名单未同步到门禁/工具链 | **已闭合**：`workspace/scripts/check_layering.mjs:73` `ALLOWED_INTERNAL.wb_app` 含 `wb_world/wb_data/wb_path/wb_headless`、`:108` 传递禁止正则放行 wb_headless、仍禁 `wgpu/winit/kira/wb_script`；`game/scripts/check_deps_gate.sh:126` `A["wb_app"]` 同 12 项（`wb_core/wb_api/wb_world/wb_sim/wb_save/wb_data/wb_path/wb_render/wb_headless/wb_mod/wb_net/wb_narrative`）、`F["wb_headless"]` 仍禁 `wb_app`；`game/scripts/verify.config.json` 已入 main 且与二者一致；`verify_all` `arch.gate_config` **PASS diffs=0**（三套配置一致）；`TOOLCHAIN_DECISIONS.md:25`、`ARCHITECTURE_LAYERING_GUIDELINES.md:18,115`、`CONTRACTS-R0.md:1042` §8.5、`02-技术栈与架构.md:84` 已同步；`R0 §8.6:1057` 仍写「门禁脚本同步交 e-r2/CI owner」为过期措辞（P1-04）。 | **CLOSED-VERIFIED**（文档行另见 F3-P1-04） |
| F2-P0-02 | D45/C-15 裁 `Chunk 168 B/块` vs R0/PB/02/13 156 B vs main `ChunkMeta 152 B` | **文档侧已统一 168 B（`08ab97b` docs-chunk168-sync）**：`CONTRACTS-R0.md:716-721`（表头「156 名义 → 168（v0.4 生效）」、MEM-01…04 元数据列 42/168/672 KiB）、`:1052`（§8.6 C-15 行）、`PERF_BUDGET.md:39,234,239`、`02-技术栈与架构.md:209,260`、`03-世界生成与地形.md:272,937`、`13-性能工程与基准.md:81-85`、`volumes/02:150`、`volumes/05:492,513,528-532`、`CONTRACTS-R0-v0.4-DRAFT.md:7,158,360` 均一致 168 B/42-168-672 KiB，live 文档已无「156 B 待裁」冲突。**但 game main 实测未变**：`crates/wb_world/src/chunk.rs:39` `CHUNK_META_BUDGET_BYTES: usize = 156`、`:229` `const assert!(size_of::<ChunkMeta>() == 152)`、`:262-275` `Chunk = 16 KiB + 152 B = 16,536 B`（编译期断言 `:275`）、`:766,1125` 测试断言 152；`git log --all -S "168" -- crates/wb_world/src/chunk.rs` 仅 I1 初始提交（无 168 结构），无任何分支在做；`impl_tasks.csv`（80 行）/`queue.md` **无** Chunk/168 对齐任务；`ARCH_HEALTH_PATROL_LEDGER.md:127` H-54 标「FIXED（文档侧）… game 实现仍 156/152（D45 C-15 实现待 game 侧任务；见 H-46/派生）」，但 H-46 已 FIXED 且无派生任务登记。`03:937` 写「v0.4 发布后代码对齐 168 B」，但无 owner。 | **STILL OPEN（r2 残留重开 → F3-P0-02）**：文档 168 与代码 152/156 的直接矛盾在 v0.4 发布时冻结 |
| F2-P0-03 | M-14 哈希单源残余：`wb_net` 同名 `HashCadence` + `wb_data` 外部 blake3 + `Hasher256` | **代码侧已闭合**：`6e26b9f`（merge wbnet-hashcadence-fix）后 `wb_net/src/hash.rs:582-632` 为 `NetHashCadence { sync_every, keyframe: wb_api::HashCadence, hash_each_batch }`，`keyframe` 直接复用规范 `wb_api::HashCadence`（`wb_core::hash::HashCadence` 重导出），`due_on_tick` 委托规范 `due()`，无同名 `HashCadence` struct（grep 无 `pub struct HashCadence`）；`wb_data/Cargo.toml` 无外部 `blake3`（`wb_data/src/hash.rs:15,45` 委托 `wb_core::blake3`）；`wb_world/src/gen/hash.rs` `Hasher256` 为 `wb_core::blake3::Hasher` 封装、`GEN_VERSION=3`（`rng.rs:44`）；`wb_api/src/lib.rs` `pub use wb_core::hash::HashCadence`。**文档仍滞后**：`SHARED_CONTEXT.md:173` 仍称 `wb_net` 副本「open，`fix/patrol-c-r2` 改名未合 main」；`CONTRACTS-R0.md:1053` §8.6 仍写「修复中/未合」；`CONTRACTS-R0-v0.4-DRAFT.md:149` V04-46 落地状态仍「`wb_net/src/hash.rs:578` 仍有本地副本」；`GAME_DEV_REQUIREMENTS.md:1004` T-next-02 仍「`wb_net` HashCadence 改名未合」。 | **CLOSED（代码/裁决）**；文档滞后 → F3-P1-04/05/07 |

---

## 三、r2 P1 逐条复核（10 条）

| 编号 | r2 问题 | 现状 | 证据 |
|---|---|---|---|
| F2-P1-01 | GAME_DEV 基线/状态列失真 | **部分修复（再陈旧）**：基线行 `:25` 已刷新至 `9933317` / 19 未合、`f5fba43` 已删、`:23` v0.3.2 + 52 神力 + 12 可生成灾害（14 判别值）✓、F-28 `:439` / F-127 `:578` 已更新、§7.1 计数 F 96/5/90+5 已重算 ✓；**但** `:134,:576` 仍「lore 122 条（14 文件）」（manifest `lore_total: 136`）、`:984` §7.4 仍「注册表 41+10」、`:931-938` §7.1 UI 0/5/26、ART 7/0/33「真实资产仍 0（assets/ 空，i6-real-assets-a1 在飞）」、AUD「真实音频资产 0」、PLY「0/8 步」、`:940-952` §7.2「wb_headless 仅 ToyDriver」、`:762` ART-33「feat/i5-wbrender cce7a1d」、`:1004` T-next-02「wb_net 改名未合」均与 main `9933317/f67303a` 矛盾（V0 合入后未刷新）→ F3-P1-07 | `GAME_DEV_REQUIREMENTS.md:23,25,134,576,762,931-952,984,1004`；`content/manifest.ron:29`；`patrol-g-requirements-r3.md`（其重算 UI-SCR 3/4/24、ART 等与 GAME_DEV 表不同） |
| F2-P1-02 | game README/ARCHITECTURE 仍 I0 | **仍开**：`game/README.md:6`「当前处于 I0 脚手架」、`:70-75` crate 表多行「I0 占位」；`game/docs/ARCHITECTURE.md:3`「状态：I0（2026-12-17）」、`:4`「CONTRACTS-R0.md v0.3」 | → F3-P1-11 |
| F2-P1-03 | P1-15 残留：StageSlot 16 / 18C / ecology_state 无实现 | **仍开**：`wb_world/src/gen/rng.rs:86-110` `StageSlot` 仍 0–15（注释「槽 0–15；16–31 预留」），无 `GEN_HISTORY`；`wb_save/src/sections.rs:90-96` 仅 `SUB_18A_HOT/18B_WARM/18C_ELEM/18D_GEN_EDIT`，无 `ecology_state`/`elem_backlog_cursor`/`coarse_backlog`；无新分支 | → F3-P1-12 |
| F2-P1-04 | I-07/08/09 回填余章 | **部分**：`IDEAS_REGISTRY` 页脚已修；16 章有 1 处挂点；**10/11/26 章仍 0 引用**（`grep -c "I-0[789]"` 10=0、11=0、26=0、16=1） | → F3-P1-13 |
| F2-P1-05 | 看板/状态滚动滞后 | **仍开且更滞后**：`game_merge_status.md` 仍 `53b5d43`（23 合并/24 未合/1699 tests），实际 `f67303a`/18 未合/2219@9933317；`ARCH_HEALTH_PATROL_LEDGER.md:7` 观测 `9933317`；H-02/H-03/H-11/H-15/H-24/H-26/H-28 行状态/备注滞后；`impl_tasks.csv` 80 行缺 T5/T6a/T7/T8/T9/app-three/hardening-s-batch-3 等；queue/impl_tasks 其余已刷新（19→18 滚动） | → F3-P1-06 |
| F2-P1-06 | 蓝图「当前状态」陈述过期 | **已修**（13:959、22:1302、26:11/93、18:115-118、16:91-102 已按 `fix-patrol-f-r2` 更新）；新发现 `V0_PLAYABLE_SLICE` 的 D44/版本陈述仍旧（F3-P1-09） | `fix-patrol-f-r2-log.md`；`V0_PLAYABLE_SLICE.md:4,148,203-206,462,586,663` |
| F2-P1-07 | TOOLCHAIN 快照/白名单 | **部分**：白名单已补 D44（`:25`）；快照仍 `9a12f0e`（main `f67303a`，滚动）；`:4` 仍写「`wb_app` = `bevy`（optional feature `bevy_view`，默认关）」与 main 默认开启矛盾（并入 F3-P0-01） | `TOOLCHAIN_DECISIONS.md:4,25` |
| F2-P1-08 | PB 候选 vs 冻结对照 | **已修**：`PERF_BUDGET.md:3,28-40` §0.4 对照表（R-1…R-9）已落；新发现 perf/longrun 生产实测未登记 EV-P（F3-P1-10） | `PERF_BUDGET.md:3,28-40,225,239` |
| F2-P1-09 | verify_all 覆盖不足 | **部分**：新增 `arch.gate_config`（D44 三套一致性）✓ 且 PASS；`docs.links_spotcheck` 仍 checked=116/538；`STATE_CSV_SPECS` 仍仅表头；`docs.contracts_refs` tokens=3097 unresolved=0 ✓ | `verify_all.mjs:595-600,878,1028-1132`；full 输出 |
| F2-P1-10 | CSV 枚举 / 回滚记录 | **部分**：V0-05 回滚注记已在 GAME_DEV 滚动注；`impl_tasks.csv` 状态枚举仍未进 `verify_all` 校验；`tasks.csv` 仍 47 旧行 | `verify_all.mjs:595-600`；`tasks.csv` |

---

## 四、r2 P2 抽查（9 条）

- **已修（6）**：P2-01 内容口径（`GAME_DEV:23` 52 神力/14 判别值、`:85` 52、`21:8`、`V0_PLAYABLE_SLICE:63` 已改 12 可生成/14 判别值；F-125 lore 122 条 → 实际 136，仍旧，见 F3-P1-07）；P2-03 V04 双轨编号/§8 头（`CONTRACTS-R0.md:955,959,976` 已改「主进程已裁 D45·待 v0.4 发布」；`V04-CRATE-01` 计数 66 已注）；P2-04 27 章 T250/K2-62 已 `M-01…M-14`、00 字数改「约 1,600+ 行」；P2-06 `themes/20:723` GAP-P22、`IDEAS_REGISTRY` 页脚、16:897 已修；P2-07 v0.4-DRAFT/HARDENING_BACKLOG/MVP_SCOPE_TRIAGE 快照头已标历史；P2-02 「WP 数」未在蓝图定义（巡检项，仍无）。
- **仍开/部分（3）**：P2-05 `tasks.csv` 47 行旧（`BP-R2 in_progress`/`BP-R3..R5 queued`/`BIBLE pending`，无 I0–I6/V0/巡检行）；`queue.md:63-118` 旧 Wave-1/队列 A–D 段仍在（顶部新段追加）；P2-08 `game/docs/BASELINE_METRICS.md` 仍只在 `feat/i6-baseline`（main 无）；P2-09 测试数已由 merge 报告补至 2219@9933317（`game_merge_status` 仍 1699）；`audit_reports`/`audit_deep` 6+8 WARN 仍无解释入口；`arch.layering` WARN 65 无 delta 输出。

---

## 五、新变化一致性核对

### 5.1 D47 与 `WB_API_VERSION=2`（与 D45/v0.4 草案冲突 → F3-P1-03）

- **已落**：`directives.csv` D47 行；`CLAUDE.md:117`、`AGENTS.md:67`、`queue.md:61,185`「接受 `WB_API_VERSION=2` 并记入 R0 v0.4 注记」。
- **代码事实**：`game/crates/wb_api/src/lib.rs:127` `pub const WB_API_VERSION: u32 = 2;`、`:345` 测试断言 2；但同文件 `:123-126` 文档注释仍写「首版取 `1`……TODO(v0.3): 具体数值编码由主进程确认」——注释与常量自相矛盾（P2）。
- **未同步**：`CONTRACTS-R0-v0.4-DRAFT.md:3`（顶注）、`:152`（V04-49）、`:265`（§4.1）、`:389`（Q-05）、`:402`（Q-18）全部仍写「`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]`」；`synthesis/qa/master-rulings-r0-v04.md:12,66` 仍「保持 1」；`CLAUDE.md:115`、`AGENTS.md:65` D45 行仍「保持 1」；`CONTRACTS-R0.md`（v0.3.2）`:553` 仅一般规则、无值，§8.6（`:1046-1058`）**无 D47/`WB_API_VERSION=2` 行**；`SHARED_CONTEXT.md` 无注；`27-术语表…:348`（T240）未记值。
- **判定**：D47 晚于 D45 且明确覆盖，但除 directives/CLAUDE-AGENTS-D47/queue 外全部契约候选与裁决原文仍为 1；v0.4 发布若照 DRAFT 写入将冻结「保持 1」与代码常量 2 冲突。需在 v0.4 注记、DRAFT、master-rulings 追加更正、R0 §8.6、SHARED_CONTEXT、27 章 T240 统一为「v0.4 起 `WB_API_VERSION=2`（D47 接受；破坏性变更：`PowerHandler` 签名/`CommandKind` 扩展），23 章 Mod 兼容表登记」。

### 5.2 v0.4 草案回写：判别码/接口签名/落地状态（→ F3-P1-01/02）

1. **`CommandKind` 判别码错误（值级）**：`CONTRACTS-R0-v0.4-DRAFT.md:151`（V04-48）写「显式判别码 0–14：`Pause=0, Step(u32)=1, Speed(u8)=2, Undo(u32)=3, Load=4, SwitchWorld=5, Export=6, Power=7, AutoSave=8, RecordReplay=9, SetReplayMarker=10, Player=11, Mod=12, Narrative=13, Net=14`」；**game main 实际**（`crates/wb_api/src/command.rs:190-228` 及 `tag()` `:232-250`、测试 `:1172-1175` 断言「tag 应为 wb_net 对齐的 0x0001..=0x000F」）：`Power=0x0001, Pause=0x0002, Step=0x0003, Speed=0x0004, Undo=0x0005, Load=0x0006, SwitchWorld=0x0007, Export=0x0008, AutoSave=0x0009, RecordReplay=0x000A, SetReplayMarker=0x000B, Player=0x000C, Mod=0x000D, Narrative=0x000E, Net=0x000F`——**顺序与数值全不同**（`impl-review-i6-powers-handlers.md:91-93,265` 记录 P1-3「已修：与 `wb_net::command::kind_tag` 逐值对齐」）。`r0-v04-draft-log.md:40,111` 亦保留旧 0–14。若 v0.4 按草案发布，将冻结错误线格式判别码（回放/网络/存档命令日志破坏性）。
2. **`PowerHandler`/`PowerHost` 签名与归属错误**：DRAFT `:152`（V04-49）与 `:3,:222,:265,:349` 写 `PowerHandler::{preview, resolve, apply(&self, host: &mut dyn PowerHost, ...)}` 且 `PowerHost`（`view/tick/revision/execute/record_refused`）在 `wb_api::power`；`master-rulings-r0-v04.md:91` 追加更正为「`PowerHandler` 只读 `preview`/`resolve`（不持有 `apply`）；`apply` 在 `PowerHost`/`PowerRuntime`（`SimSession` 实现 `PowerHost` 驱动）」。**game main 实际**：`wb_api/src/power.rs:798-810` `pub trait PowerHandler { fn preview(...); fn resolve(...); }`（只读，无 apply）；`wb_sim/src/session/host.rs:1542-1547` `pub trait PowerHost { apply_power... }`（在 `wb_sim`，不在 `wb_api`），`SimSession` 实现；`wb_sim/src/powers/runtime.rs:1168-1169` `execute_resolution`。`CONTRACTS-R0.md:534` TYPE-05 仍列 `fn apply(&self, ...)`（v0.3.2 冻结行，v0.4 需改）；`CONTRACTS-R0.md:1058` §8.6 写「`PowerHandler` preview/resolve/apply … 已落地」；`CLAUDE.md:115`/`AGENTS.md:65` D45 行同旧措辞。`GAME_DEV_REQUIREMENTS.md:88` 已写 `PowerHandler::preview(&WorldView)` 纯 resolve ✓。
3. **落地状态列大面积过期**（均为「已合 main」却标「未合/分支/占位」）：V04-35…V04-41（v0-01 `b0eeaf6` 已合；`:133-139`）、V04-42…44（passgrid `78c5320` 已合；`:145-147`）、V04-45（`:148` 写「已落地-main」✓）、V04-46（`:149` wb_net 副本已删）、V04-48（`:151`「未合 main；main 仍仅 Power」）、V04-49/50/51（`:152-154`「未合 main；main 仍占位零字段」——i6-powers `b4563fb` 已合）、V04-57（`:160`「feat/i6-eco 未合」——`f7b8e3d` 已合）、V04-58（`:161`「P1 接线待做」——部分）、V04-25/26/27/28/29（部分代码仍未按 R-1…R-5 配额改，属实；V04-27 `i6-eco` 已合）。需在 `doc-r0-v04-publish` 前整体刷新「落地状态」列与 §4.7 在飞覆盖表。

### 5.3 T1 `wb_api::save::seg`（一致 ✓）

- game main：`crates/wb_api/src/save/seg.rs`（3,484 行）定义 `SegError`、`SectionBuffer`（`:2886`）、`PersonRecord`/`LifeSection`/`KinEdge`/`JobsSection`/`EcoSection`/`WeatherSection`/`WorldSection`/`GenMeta`/`EventRecord`/`roster_bytes`/`facts_bytes` 等；常量与 `V0_INTEGRATION_WIRING_PLAN.md:154,275` 一致（`WBR2/WBK2/WBJ2/WBE2/WBW2`、`SECTION_FORMAT_VERSION=1`、`PERSON_RECORD_BYTES=107`、`HOUSEHOLD_FIXED_BYTES=61`、`KIN_EDGE_BYTES=20`、`JOB_RECORD_BYTES=40`、`COOLDOWN_RECORD_BYTES=18`、`SETTLEMENT_RECORD_BYTES=36`、`WEATHER_CELL_BYTES=16`、`HAZARD_RECORD_BYTES=29`、`SCHEDULED_OP_BYTES=25`、`EVENT_RECORD_BYTES=44`、`CLOCK_PAYLOAD_BYTES=32`、`HIGHWATER_DOMAINS=13/104 B`）；`wb_save/src/session_io.rs:92` `pub use wb_api::save::seg::*;` 保持路径/字节兼容；`wb_save::entities::EventRecord` re-export（`seg.rs` 文档注明）；merge 报告 `merge-v0-T1-seg-encoding-2026-12-18.md`（`cc376d6`+`d12b3fd`，G1–G9 全绿、2148 passed@当时）；`ledger:167` 已登记。仅计划文档写「约 1,200 行搬移」而实际 3,484 行（含 18C/GenMeta/上限/测试，P2 注记）。

### 5.4 D46 单一真源与 v0-12/v0-10b 资产（→ F3-P1-08）

- **game 实际**：`assets/ui/atlas_ui.png/json/ron`：1024×128、**102 帧 = 39 个 `ui_icon_*`（32×32/28×28 内容/1px P02 描边）+ 32 九宫格 + 4 光标 + 9 令牌 + 4 角饰 + 2 分隔 + 2 角标 + 8 控件 + 8 冷却环 + 噪点**；`assets/ui/icons.json` 39 项（含 16 个 `spec_alias` 映射 11 章规范 ID）；`ui_slices.json` 32；`theme.ron`/`palette_ui.json`；`assets/fonts/`：`fusion-pixel-12px.ttf`（7.3 MB）、`noto-sans-sc-subset.otf`（176 KB）、`bitmap8.*` 回退、`OFL.txt`/`CREDITS.md`/`SOURCES.csv`；`assets/art/`：7 页 2,907 帧 / 131 物种（101 content + legacy 45，交集 15）/ 1,983 帧 / 135 个 `art_icon_*`（32×32）+ 45 个 `art_icon16_*`（16×16）/ 130 FX / 94 字形（`font.png` 标 **deprecated 回退**，`manifest.fonts` 标 deprecated、`fallback_chain` 指 `assets/fonts/`）。`impl-review-i6-real-assets-a1-extra-SUMMARY.md:7` 自陈 D46 合规「全部 `art_icon_*`，无 `icon_*`/`ui_icon_*`」。
- **文档未回填**：`从零开始…/25-美术素材规格与像素动画管线.md:408`（字体）、`:724-729` 仍把 `assets/art/atlas/atlas_ui.*` 当图标图集唯一口径并写「11 章现写 `assets/atlas/atlas_ui.png` 建议对齐到本树」、`:1026`「`atlas_ui` 经 `ImageNode` 进 UI」；`11-UI与图标设计规范.md:485` 图标正则 `^icon_(tool|spawn|...)_…`、`:504-510` 清单 `icon_tool_*`/`icon_power_*`/`icon_layer_*`…；`V0_PLAYABLE_SLICE.md:498` V0-13 列 `assets/art/{..., atlas_ui.png+ron, icons/*}`；`ART_CONTENT_PIPELINE_PLAN.md:81,411,627` 仍「`atlas_ui` 图标」。D46 仅出现在 `directives.csv`、`CLAUDE.md:116`、`AGENTS.md:66`、`queue.md:178-181`、`content-ui-strings-audit.md`、impl-review 与 `INBOX` 条目。
- **边界/ID 解析缺口**：`assets/art` 的 135 个 `art_icon_*` 类目 = `power 50 / biome 26 / layer 16 / build 10 / tool 6 / panel 6 / spawn 6 / nav 5 / resource 5 / speed 4 / brush 1`，其中 **94 个属 UI 工具/导航/面板/神力/图层类**，与 D46「`assets/art` icons 仅世界/物种/物品」字面不符；`content/onboarding.ron` 引用 57 个唯一 `icon_power_*`/`icon_layer_*`（11 章规范 ID），在 `atlas_ui.json` 中**不存在**（仅 39 个 `ui_icon_*`，16 个 `spec_alias`），只能落到 `assets/art` 的 `art_icon_*`（如 `icon_power_raise`→`art_icon_power_raise`），但文档未登记「`icon_*` → `art_icon_*`」解析规则；`11` 章工具栏 `icon_*` 与 `ui_icon_*` 命名也未统一。D46 的「唯一权威」在实现层并未形成单一 ID 真源。

### 5.5 i6-powers（52 神力 / 12 范例 / 15 变体）与 content（101/163/12/26/52/104/136/1398）

| 项 | game 实测（`f67303a` 静态/脚本） | 文档 | 判定 |
|---|---|---|---|
| 神力 | `wb_sim/src/powers/registry.rs:154` `POWER_DEFS: [PowerMeta; 52]`，12 `Implemented` + 40 `Placeholder`；`content/powers.ron` 52 id | `GAME_DEV:23` 52 ✓；`:85` 52 ✓；**`:984` §7.4 与 T-next-06 `:1008` 仍「41+10」**；V0_ACCEPTANCE r2 ✓；ledger `:158` 52 metas+12 handlers ✓ | 部分（P1-07） |
| CommandKind | `command.rs:196-228` 15 变体 0x0001–0x000F | DRAFT `:151` 0–14（错，F3-P1-01）；`12-确定性存档与重放.md:265` 只写「以 R0/wb_api 为准」未列值 | ✗ P1 |
| 物种/规则 | `content/` 101 creatures（batch1 41 + batch2 60）、concrete **163**（101+62 `pale` 变体）、rules **104**（96 内容+8 模板）、141 `.ron`、831,990 B | `GAME_DEV:23,576` 101 ✓、104 ✓；**163 未进 GAME_DEV**（仅 content README/报告）；`content/README.md` 计数表 104/101 ✓ | 基本一致 |
| 神力/群系/商品/配方/建筑/科技/职业 | 52/26/16/12/12/12/12 | GAME_DEV:23 52/26 ✓；12 配方等 ✓ | ✓ |
| 天气/灾害 | 13 WeatherKind / 14 HazardKind（12 可生成 + Blight 预留 + Wildfire Cue） | GAME_DEV:23、21:8、V0_PLAYABLE_SLICE:63 已统一 ✓ | ✓ |
| lore | `manifest.ron:29` `lore_eras: 7, lore_total: 136`；14 文件（counts 实加 136） | **`GAME_DEV:134,576` 仍「lore 122 条（14 文件）」**；`content/README.md:101,103` 表为 20/8，但目录树 `:54,:60` 仍写 8/6（P2） | ✗ P1-07 |
| 本地化 | `content/lang/en.ron`/`zh_cn.ron` 各 **1398 键**（`grep -c '^\s*"'` = 1398） | `content/README.md` 1398 ✓、`content-ui-strings-audit.md:471` 1398 ✓、`impl-review-content-lang-pack` 1398 ✓；GAME_DEV NFR-46 未写数 | ✓ |
| 资产 | art 7 页 2,907 帧 / 131 物种 / 135+45 图标 / 130 FX；UI 102 帧/39 图标/32 切片 | `V0_ACCEPTANCE_CHECKLIST.md:14,58,343` 已按 r2 刷新 ✓；ledger `:160` 写「101/101 species sprites、135 icons、2907 frames」（未写 131/45）；**`GAME_DEV:762` ART-33 与 `:933` §7.1 仍「assets 空/在飞」** | 部分（P1-07） |

### 5.6 perf p99 修复、longrun `gate_eligible` 与证据台账（→ F3-P1-10）

- **game/报告事实**：`merge-perf-sim-tick-spike-2026-12-18.md`（`8ac356d`）：`longrun --size 512 --ticks 2000 --driver auto` → `verdict=PASS gate_eligible=true gate_status=ELIGIBLE world_stepped=true`，`step_ms p50=0.0154 p95=0.0311 p99=0.9330 max=1.8986`（预算 p95≤2.0/p99≤2.0），`gen ms=267.9 content_hash=eaf2a6bd…d61a final_state_hash=0x6094ad35a6b073aa`；`sim-tick-spike-investigation-SUMMARY.md`：3 次中位 512² p99 58.36→**0.937**、1024² p99 230.21→**0.9457**（max 11.45；>2 ms tick 40→3 调度噪声）；`wb_headless/src/longrun.rs:487,691` `gate_eligible` 语义（仅 `driver=="sim"`+真实 gen+有效采样）。V0-18 原始报告 512² P99 44.15 / 1024² 279.89（已过时）。
- **文档**：`V0_ACCEPTANCE_CHECKLIST.md:16`（r2 刷新）已记「p95 0.0311 / p99 0.9330 / gate_eligible=true / 1024² 0.9457」✓；`V0_INTEGRATION_WIRING_PLAN.md:599,684` 仍以「gate_eligible=true 且 P95≤4/P99≤8」为 T9 验收目标 ✓；**`PERF_BUDGET.md`（v1.2）与 `evidence-ledger.md`（v1.3）无 EV-P 登记**（仍 EV-P01…P87，EV-P88+ 仅「预留 `wb_headless bench`/空闲机复测」`PB:225`），这两处生产实测数字目前只存在于 merge 报告与验收清单，按 DR-04「数字必须带 EV 号/状态戳」属未登记；`patrol-g-requirements-r3.md` §0.8 仍写「perf/sim-tick-spike 合入后未复测、V0-18 预算 FAIL」（其窗口早于/未纳入 `merge-perf` 报告，属 G 线报告快照与最新事实不一致，建议 G 线 r3 收口时更正）。

### 5.7 GEN_VERSION=3 与生成金值（一致 ✓）

- game：`wb_world/src/gen/rng.rs:44` `GEN_VERSION: u32 = 3`；`gen/hash.rs` 注释说明 Hasher256→`wb_core::blake3` 封装、`content_hash`/步骤哈希/`data_hash` 全变、地形/气候/群系输出逐格不变、金值重录（`195a3c5` 采纳 GEN_VERSION=3 goldens）。
- 文档：`03-世界生成与地形.md:86,391`、`27-术语表…:425,626`、`GAME_DEV:591,880,1004`、`TOOLCHAIN:4` 均写 `GEN_VERSION=3`；`CONTRACTS-R0.md` §8.6 未列 GEN_VERSION 行（v0.3.2 表无该常量行，可接受）。

### 5.8 D44/D45/D46/D47 在 `directives.csv`/`CLAUDE.md`/`AGENTS.md`/`queue.md`

- `directives.csv` 47 行（D01–D47，6 列）✓；`CLAUDE.md:114-117`、`AGENTS.md:64-67` 均有 D44–D47 ✓。
- 但 `CLAUDE.md:115`、`AGENTS.md:65` 的 D45 摘要是旧措辞（`PowerHandler` apply 同源、`WB_API_VERSION` 保持 1），与 `master-rulings:91` 更正及 D47 冲突（并入 F3-P1-02/03）。
- `queue.md`：`:35` D43 块仍「仅取 batch1 修复不引入 batch2 60 物种」（batch2 60 已随 `46f4fda` 合 main，H-51 已记录例外但此句未改）；`:174` D45 块「`WB_API_VERSION` 保持 1」与 `:185` D47「接受 2」同文冲突；`:63-118` 旧 Wave-1/队列 A–D 段仍在。

### 5.9 状态文件/看板（→ F3-P1-06）

- `game_merge_status.md`：`:3-6` 盘点时间 2026-12-17 深夜、main `53b5d43`；`:12` HEAD `53b5d43`；`:14` 23 合并；`:16` 1699 passed@53b5d43；`:51-78` 24 未合（含已合的 `i5-first-screen`、`i6-powers-handlers`、`i6-real-assets-a1`、`v0-12-hud-panels`、`v0-03/04/05/06/17/18`、`fix/arch-passgrid-cell-fix`、`fix/patrol-e-ci` 等）。实际 `f67303a`/18 未合/2219@9933317。`GAME_DEV:25,924` 仍写「以 `game_merge_status.md` 为准」→ 以陈旧文件为准的循环。
- `ARCH_HEALTH_PATROL_LEDGER.md:7` 观测 `9933317`（落后 `f67303a` 1 合并，滚动可接受）；`:29-57` H-02/H-03/H-11/H-15/H-24/H-26/H-28 行状态/备注与 main 矛盾（见 §三）；`:127` H-54「待 game 侧任务」无任务；`:142-181` r2→r3 进展表本身已记到 `9933317` ✓。
- `impl_tasks.csv` 80 行：已同步多数合并（v0-01/03/04/05/06/12/16/17/18、i6-powers、real-assets、fonts-ui、T1、simroot、patrol-c/d/e、m14、content-lang、perf 等）✓；缺 `v0-T5/T6a/T7/T8/T9`、`v0-app-three`、`hardening-s-batch-3`、`i6-art-polish-r2`、`i6-audio-assets-mvp` 等已在 worktree 的工作行；`tasks.csv` 仍 47 行旧表。
- `V0_ACCEPTANCE_CHECKLIST.md`（`4a9dbcd`）已刷新到 `9933317`，状态与 `git branch --no-merged main`=19 一致；仅测试数引用 2203@4f5525d（未引 2219@9933317）。

---

## 六、15 项关键数字三处对照（文档 / 台账·清单 / game 实测）

| # | 事实 | 文档（章/R0/GAME_DEV/V0 验收） | 台账/清单（ledger/PB/merge 报告） | game 实测（`f67303a` 静态/脚本，除注明） | 判定 |
|---:|---|---|---|---|---|
| 1 | SystemId / 分频 | R0 `C-02` 74 行（73 SYS+SYS-8000）；00/02 同 | `wb_core/src/sys.rs` 注释 73+69 | `sys.rs:296 ALL:[Self;73]`、`DEFAULT_FREQ_SPECS` 69 | ✓ |
| 2 | SAVE 段/TOC | R0 `SAVE-00..22` + footer（24 行）、55 B/条 | I4 报告 23 段 | `sections.rs:66 SECTION_COUNT=23`、`:353 TOC_ENTRY_BYTES=55`、`:496` 测试 | ✓ |
| 3 | 块元数据 `Chunk` | R0 `:716-721`/PB `:39,234`/02/03/13/卷册：**168 B/块**（42/168/672 KiB，v0.4 生效） | DRAFT `:7,158` 168；ledger H-54「文档侧 FIXED」 | `chunk.rs:39` 预算 **156**、`:229` `size_of::<ChunkMeta>()==152`、`:275` `Chunk=16,536 B`；无 168 结构/任务 | **✗ F3-P0-02** |
| 4 | 元素/暖层 | `ElemChunk` 4096 B；`EcoDynamic` 64×64（R0 C-01/W-01/W-02） | R0 v0.3.2 冻结 | `elem.rs:76,274` 4096 断言；`eco.rs:6-7` 64×64 | ✓ |
| 5 | BlockPresence | 768 B/块（6 层×1024 bit；1024² 768 KiB；CSR starts 384 KiB） | PB `:227`、13 §1.5 | `spatial.rs:54` 16×u64=128 B/层×6 | ✓ |
| 6 | 预算/时间轮 | 2320 常规/4000 峰值；STG-4 峰值 800；wheel 4096 桶 | PB §3.3/§3.4；R0 C-04 | `budget.rs:53,64,527-531` `(2320,4000)`、`STG-4.1==800`；`timewheel.rs:35` 4096 | ✓ |
| 7 | 哈希节奏 | `StateHash@50` / `world_hash@400` 或命令驱动（R0 SYS-0086/TYPE-17/GATE-03/GATE-15） | SHARED §15 M-14；12/13 章 | `wb_core/hash.rs:148,151` 50/400；`wb_net/hash.rs:586` `keyframe=HashCadence::default()=Every(400)` | ✓ |
| 8 | `GEN_VERSION` | 03:86,391；27:425,626；GAME_DEV:591,880,1004 = **3** | `195a3c5` 重录金值；merge 报告 | `gen/rng.rs:44` =3；`gen/hash.rs` blake3 封装 | ✓ |
| 9 | 内容计数 | GAME_DEV:23/576：101 物种、104 规则、52 神力、26 生境、13 天气、14 灾害、lore **122** | manifest：101/163/104/52/26/16/12/13/14/lore **136**/141 文件/831,990 B | `manifest.ron:22-33`（lore_total 136）；`content/` 141 `.ron`；`onboarding` 12 步/52 tooltip | **✗ lore 122 vs 136（P1-07）**；163 未进 GAME_DEV |
| 10 | 资产 | V0 验收 `:14,58,343`：7 页 2,907 帧/131 物种/135+45 图标/130 FX；GAME_DEV `:762,:933` 仍「assets 空/在飞」 | ledger `:160` 101/101+135+2907（未写 131） | `assets/art/reports/validation_report.md`：PASS 0/0，2,907 帧/7 页/131 物种/1,983 帧/135+45/130；`assets/ui` 102 帧/39 图标/32 切片 | 部分 ✗（GAME_DEV 旧，P1-07） |
| 11 | `CommandKind` | DRAFT `:151`：0–14（`Pause=0…Power=7`） | draft-log 旧值 | `command.rs:196-228,232-250`：15 变体 `0x0001–0x000F`（`Power=1,Pause=2…Net=0xF`），测试 `:1172-1175` | **✗ F3-P1-01** |
| 12 | `PowerHandler` | DRAFT `:152`/R0 `:534`/§8.6 `:1058`：`preview/resolve/apply(&mut dyn PowerHost)`，`PowerHost` 在 wb_api；master-rulings `:91` 更正为只读+apply 在 PowerHost/PowerRuntime | GAME_DEV `:88` preview 纯 resolve ✓ | `wb_api/power.rs:798-810` 仅 preview/resolve；`wb_sim/session/host.rs:1542-1547` `PowerHost::apply_power`；`powers/runtime.rs:1168` execute_resolution；52 metas/12 handlers/40 占位 | **✗ F3-P1-02** |
| 13 | `WB_API_VERSION` | DRAFT `:3,152,265,389,402`/master-rulings `:12,66`/CLAUDE `:115`/AGENTS `:65`：保持 1；D47/directives/CLAUDE `:117`/AGENTS `:67`/queue `:185`：接受 2；R0 §8.6 无注 | — | `wb_api/lib.rs:127` = **2**（`:345` 断言 2；`:123-126` 注释仍「首版取 1」） | **✗ F3-P1-03** |
| 14 | MVP 分诊 | GAME_DEV §0 `:29`/§8.7 `:1166-1170`、queue `:26-30`：174/142/32/24=372 | MVP_SCOPE_TRIAGE 372 条 | — | ✓（算式核验通过） |
| 15 | perf / longrun | V0 验收 `:16`：p95 0.0311/p99 0.9330 ms、gate_eligible=true、1024² 0.9457；wiring plan `:599,684` 目标；**PB/evidence-ledger 无 EV-P** | merge-perf 报告 `8ac356d`：512²/2000t PASS p50 0.0154/p95 0.0311/p99 0.9330/max 1.8986，`gate_eligible=true`，gen 267.9 ms | `longrun.rs:487,691` gate_eligible 语义；`host.rs:342,404` `TerrainDigestCache`；`wb_headless` 实测见报告 | 数值一致 ✓；EV 台账缺登记 ✗（P1-10） |
| 16 | 测试数 | V0 验收 `:6`：2203@4f5525d；GAME_DEV 未写数 | merge-fix-patrol-d-r2：**2219/0/16（75 bins）@9933317**；`game_merge_status`：1699@53b5d43 | 静态 `#[test]` 约 1,700+（未跑 cargo） | 报告链 ✓；看板旧 ✗（P1-06） |

---

## 七、只读校验结果

| 命令 | 时间/快照 | 结果 |
|---|---|---|
| `node workspace/scripts/verify_all.mjs --fast --no-write --json` | 04:2x，game head `f67303a` | 37 项：**PASS 26 / FAIL 1 / SKIP 10**，gate **FAIL**，exit 1；唯一 FAIL=`arch.layering`（P0=1 WARN=65，`head=f67303a6d`）；PASS 含 `notes.*`（23/20/14 tree+format）、`audit.blueprint`（E0/W255，chapters 28/28、anchors 0/457、links 0、crossrefs 0、cgap 174/174）、`state.json.*`、`state.csv.directives`（rows=47）、`tasks`（47）、`impl_tasks`（80，9 列）、`dir.qa_core` 11/11、`dir.r2_deliverables` 12/12、`dir.ideas_verdicts` 9/9、`dir.contracts_r0` v0.3.2、`arch.gate_config` **diffs=0**、`docs.contracts_refs` tokens=3097 unresolved=0（files=92）、`state.ideas_sync` 9/9 mismatch=0、`docs.extra_index_counts` 50/0 mismatch；SKIP=3 archived + audit.reports/deep + links_spotcheck + 4 cargo |
| `node workspace/scripts/verify_all.mjs --no-write --json`（full） | 04:39（`2026-12-17T20:39:13Z`），120.7 s，head `f67303a` | 37 项：**PASS 30 / WARN 2 / FAIL 1 / SKIP 4**，gate **FAIL**，exit 1；WARN：`audit.reports` 37/43（20-powder-toy、23-thrive、w01、w03、w04、w05）、`audit.deep` 35/43（warn 8）；FAIL：`arch.layering` P0=1 WARN=65；`docs.links_spotcheck` files=538/538 checked=116 broken=0；`audit.blueprint` E0/W255（anchors 0/457、unstamped 7534） |
| `node workspace/scripts/check_layering.mjs --json --no-baseline` | 04:1x，head `f67303a` | status **FAIL**：**P0=1**（`LAY-DEP-03`：`wb_app` 的 default feature 启用了 bevy，`crates/wb_app/Cargo.toml`；建议 `default = []`）/ WARN=65；metrics：crates 13、files 343、loc 260279、prod 219755、pub 13902、unsafe 0、unwrap 0、expect 4、panic 0、todo 67、allow 57（prod 54）、hollow 4、dup_types 40（watch 22）、oversized 118（hard 47）、tests 1653、ignored 15、fs_hits 48、clock_hits 26 |
| `node workspace/scripts/audit_reports.mjs` | 只读 | `total=43 ok=37 warn=6`（error 0；WARN 6 项同上） |
| `node workspace/scripts/audit_deep.mjs`（无 `--update`） | 只读 | `rows=43 ok=35 warn=8` |
| 链接/断链 | `audit.blueprint` 内链 0 断；`docs.links_spotcheck` 116/538 checked 0 断 | 未自写全量扫描（r2 已做 558 文件真实断链 0）；本轮新增报告均为新文件无外链 |

> 未运行 `--with-cargo`（只读约束，避免写构建目录）。`arch.layering` 由 r2 的 WARN 转为 **FAIL** 的唯一原因是新 P0（见 F3-P0-01）；若主进程当轮不修，`verify_all` 与 CI 架构门禁将持续红。

---

## 八、断链 / 不存在引用 / 陈旧“当前状态”文件

1. **断链**：`audit.blueprint` links_broken=0、crossrefs 0；`docs.links_spotcheck` broken=0（116/538 抽样）；`docs.contracts_refs` 3097 token unresolved=0。无新增断链。
2. **陈旧/指错「当前状态」类**（按危害排序）：
   - `synthesis/ops/game_merge_status.md`：`53b5d43`/23 合并/24 未合/1699 tests（实际 `f67303a`/18 未合/2219@9933317）——**最严重**，且被 `GAME_DEV:25,924` 指定为「为准」。
   - `synthesis/blueprint/SHARED_CONTEXT.md:3,173`：最后更新停在 `fix-patrol-f-r2`；§15② 仍称 `wb_net` 同名 `HashCadence` open（实际 `6e26b9f` 已改为 `NetHashCadence` 复用 `wb_api::HashCadence`）；无 D47/`WB_API_VERSION=2`。
   - `synthesis/blueprint/CONTRACTS-R0.md` §8.6 `:1046-1058`：快照 `9a12f0e`；C-03 行仍「修复中/未合」；V04-CRATE-01 行仍「交 e-r2/CI owner」；C-08/C-09 行仍「preview/resolve/apply」；缺 D47/T1/perf/longrun 行。
   - `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`：`:3` 顶注与 `:133-161` 落地状态列（多条已合 main 仍写未合/分支/占位）；`:151` 判别码 0–14；`:152` PowerHandler apply/`PowerHost` in wb_api；`WB_API_VERSION` 保持 1。
   - `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`：`:931-952` §7.1/§7.2（UI 0/5/26「无任何页面编码/DemoWorld/i5-first-screen 未合」、ART「assets 空/在飞」、AUD「真实音频资产 0」、PLY 0/8、「仅 ToyDriver」）、`:981-987` §7.4、`:762` ART-33、`:984,:1008` 41+10、`:134,:576` lore 122、`:1004` wb_net 未合、`:25` worktree 39（实际 38）。
   - `game/README.md:6,70-75` 与 `game/docs/ARCHITECTURE.md:3-4`：仍 I0/R0 v0.3/「13 crate 占位」。
   - `synthesis/blueprint/V0_PLAYABLE_SLICE.md:4,148,203-206,462,586,663`：R0 v0.3.1、wb_app→wb_data 不在允许列/推荐不增边、wb_app→wb_world/wb_path 禁止、main wb_app 未声明 wb_sim/wb_save（均被 D44/实际 Cargo.toml 取代）。
   - `从零开始…/25-美术素材规格与像素动画管线.md:724-729,1026`、`11-UI与图标设计规范.md:485,504-510`、`V0_PLAYABLE_SLICE.md:498`（V0-13）：图标图集路径/命名/D46 未同步。
   - `synthesis/blueprint/TOOLCHAIN_DECISIONS.md:4`：快照 `9a12f0e`；`bevy_view` 默认关与 main 默认开矛盾。
   - `workspace/state/queue.md:35`（batch1 句）、`:63-118`（旧 Wave-1 段）、`:174`（D45 保持 1 vs `:185` D47 2）；`workspace/state/tasks.csv`（47 旧行）；`game/docs/BASELINE_METRICS.md` 仍不在 main。
   - `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md:29-57` H 行滞后；`:127` H-54「待 game 侧任务」无任务。
   - `CONTRACTS-R0.md:490`（BEVY-01）「新仓库尚未动工；视觉层 crate 目前为占位」为冻结行内陈旧现状句（P2）。
3. **一致性好的部分**：28 章 `audit_blueprint --strict` E0；锚点 457 无误；`CONTRACTS-R0.md` 四表冻结数字（16 B/16 KiB/4096/768/4096 桶/2320-4000/800/23 段/55 B/50/400）与 main 全对；`verify_all` 新增 `arch.gate_config` 全绿；`docs.contracts_refs` 3097/0；`ideas_sync` 9/9；`extra_index_counts` 50/0；T1 `seg.rs` 与 wiring plan 常量一致；`content/manifest.ron`、`content/README.md` 计数表、`assets/*/reports`、`docs/I6_*_REPORT.md` 相互自洽。

---

## 九、问题清单（本轮 P0 / P1 / P2）

> 编号 `F3-Px-nn` 仅为本报告用；正式台账由主进程分配 `H-xx`/`ARCH-YYYYMMDD-nn`。每条含证据、影响、最小修法、建议归属。

### P0（2 条：新 1 + r2 残留重开 1）

**F3-P0-01　`wb_app` 默认 feature 开启 `bevy_view`（i5-first-screen `46b9f3e`→`a074593`）与 LAY-DEP-03「bevy 必须默认关闭」及 5 处文档冲突，`verify_all` 首次转红**
- 证据：`game/crates/wb_app/Cargo.toml:25-26,48,50`（`default = ["bevy_view"]`、`bevy_view = ["dep:bevy"]`、`bevy` 仍 optional；注释「feature `bevy_view` 默认开启（可玩构建）；轻量测试/CI 用 `--no-default-features`」）；`game/scripts/check_deps_gate.sh:30-32` 注释「`wb_app` 的 `bevy_view` feature 改为默认开启（可玩构建，V0-P01/FHE-T01）」并改 `cargo tree --no-default-features`；**但** `workspace/scripts/check_layering.mjs:81,621-627` LAY-DEP-03 为 **P0**「wb_app 的 default feature 启用了 bevy（必须默认关闭）」（`:205` 规则清单同）；`verify_all --fast/--full` 的 `arch.layering` **FAIL P0=1 WARN=65**（exit 1）；文档仍写默认关：`ARCHITECTURE_LAYERING_GUIDELINES.md:23-24`（「`bevy_view`（wb_app，默认关）」「feature 命名与默认值固定」）、`TOOLCHAIN_DECISIONS.md:4`（「optional feature `bevy_view`，默认关」）、`GAME_DEV_REQUIREMENTS.md:883` NFR-27（「bevy 仅 `wb_app` 可选 `bevy_view` 默认关」）、`GAME_DEV_REQUIREMENTS.md:1003` T-next-01（「`bevy_view` 默认关」）；`V0_ACCEPTANCE_CHECKLIST.md:14,68` 已把「`wb_app` 默认 `bevy_view`」记为现状事实；`INBOX.md:1553`（review-v0-12）曾提「i5-first-screen-fix（含 D44、默认 `bevy_view`…）」，但 `directives.csv` D44–D47 无任何「默认开启」裁决；`game/docs/TESTING.md:250` 仍写「`wb_app` 默认 `bevy_view` 关闭，CI 不编译 Bevy」；`check_deps_gate.sh:66,68` 用 `--no-default-features` 使默认 feature 的传递闭包不再被 deps 门禁检查（默认闭包含 bevy，需确认无 wgpu/winit/kira 直接泄漏）。**跨线印证**：`patrol-e-tests-gates-r3.md`（04:47）亦独立报同一问题为 **P0-R3-1**（`LAY-DEP-03` 漏了第 4 面），建议允许 wb_app default 含 `bevy_view`（与 D44 一致）。
- 影响：`verify_all` 门禁（fast/full）与 `check_layering` P0 同时红；若按 H-xx「未关闭 P0 不得进下一里程碑」将阻塞 V0/M9 出口；若 CI 按 `check_layering` 执行，main 已不绿；文档与代码对同一 feature 默认值相反。
- 最小修法（二选一，需主进程裁）：**A（推荐，贴合 V0-P01/FHE-T01 可玩构建）** 追加裁决/注记（D44 修订或 D48）：「`wb_app` 默认 feature 含 `bevy_view`（可玩构建）；轻量测试/CI 用 `--no-default-features`；bevy 仍仅 `wb_app` optional + `feature = "bevy_view"`；默认闭包只允许 bevy，禁 wgpu/winit/kira/wb_script」；同步改 `check_layering.mjs` LAY-DEP-03（允许 `default=["bevy_view"]`，对非 wb_app crate 仍 P0）、`ARCHITECTURE_LAYERING_GUIDELINES.md:23-24`、`TOOLCHAIN_DECISIONS.md:4`、`GAME_DEV:883,1003`、`verify.config.json`/`check_deps_gate.sh`（增默认闭包检查或说明）；`verify_all` 复跑须 0 FAIL。**B** 回退 `default = []`，由可玩构建脚本显式 `--features bevy_view`（但需同步 V0-P01/FHE-T01 的启动命令与文档，且 `cargo run -p wb_app` 默认将无窗口）。
- 归属：gate-tooling/check_layering owner + game CI owner + ARCH/TOOLCHAIN/GAME_DEV owner + 主进程裁决。

**F3-P0-02　D45 C-15 `Chunk 168 B/块` 仅文档落地，game main 仍 `ChunkMeta=152 B`/预算 156 且无实现任务（r2 F2-P0-02 残留重开）**
- 证据：文档已统一 168：`CONTRACTS-R0.md:716-721,1052`、`PERF_BUDGET.md:39,234,239`、`02:209,260`、`03:272,937`、`13:81-85`、`volumes/02:150`、`volumes/05:492,513,528-532`、`DRAFT:7,158,360`（42/168/672 KiB）；game `crates/wb_world/src/chunk.rs:39` `CHUNK_META_BUDGET_BYTES=156`、`:229` `const _: () = assert!(size_of::<ChunkMeta>() == 152)`、`:262-275` `Chunk = 16 KiB + 152 B = 16,536 B`（编译期断言）、`:766,1125` 测试 152；`git log --all -S "168" -- crates/wb_world/src/chunk.rs` 无 168 提交、无分支；`impl_tasks.csv`（80 行）/`queue.md` 无 Chunk/168 任务；`ARCH_HEALTH_PATROL_LEDGER.md:127` H-54「FIXED（文档侧）…待 game 侧任务；见 H-46/派生」但 H-46 FIXED 且无派生行；`03:937` 称「v0.4 发布后代码对齐 168 B」无 owner。
- 影响：v0.4 一旦按 168 B 发布，契约预算行（`C-04/MEM-05`）与代码 `const`/`size_of` 断言/测试（152/156）直接矛盾；13/PB 内存表 42/168/672 KiB 与代码实际（152 B→38/152/608 KiB）不符；`doc-r0-v04-publish` 无法宣称「已落地」。
- 最小修法：二选一，**A** 登记显式 game 任务 `chunk-meta-168`（把 `ChunkMeta` 扩到 168 B，例如加 16 B 保留/对齐字段，改 `CHUNK_META_BUDGET_BYTES=168`、`assert size_of==168`、更新 `:766,1125` 与相关金值；meta 不入 `world_hash` 则金值不变），入 `impl_tasks.csv`/`queue.md`，合入后改 `R0 §8.6:1052`、`ledger H-54` 为 VERIFIED；**B** 若主进程改裁 152 B（≤156 预算），则回改 R0/PB/02/03/13/卷册/DRAFT 为「实测 152 B（预算上限 156 B）」并删 42/168/672 换算。无论哪种，须在 v0.4 发布前闭环并复跑 `cargo test -p wb_world`。
- 归属：主进程/R0 owner + i6-worldgen/wb_world owner + state steward。

### P1（14 条）

| 编号 | 证据 | 影响 | 最小修法 | 归属 |
|---|---|---|---|---|
| F3-P1-01 | `CONTRACTS-R0-v0.4-DRAFT.md:151` V04-48 判别码 0–14（`Pause=0…Power=7`）vs `game/wb_api/src/command.rs:190-228,232-250` `0x0001–0x000F`（`Power=1,Pause=2,Step=3,Speed=4,Undo=5,Load=6,SwitchWorld=7,Export=8,AutoSave=9,RecordReplay=0xA,SetReplayMarker=0xB,Player=0xC,Mod=0xD,Narrative=0xE,Net=0xF`；测试 `:1172-1175`）；`r0-v04-draft-log.md:40,111` 同旧值；DRAFT `:151` 落地状态「未合 main」旧 | v0.4 发布若照草案将冻结错误线格式（回放/联机/命令日志破坏性） | 改 V04-48 判别码/顺序为 `0x0001..=0x000F`（与 `wb_net::command::kind_tag` 一致）并更新落地状态为「已合 `b4563fb`」；draft-log 追加更正；发布前以 `cargo test -p wb_api command` 复核 | R0 owner/`doc-r0-v04-publish` |
| F3-P1-02 | DRAFT `:3,:152,:222,:265,:349`、R0 `:534` TYPE-05、`:1058` §8.6、`CLAUDE.md:115`、`AGENTS.md:65` 写 `PowerHandler::{preview,resolve,apply(&mut dyn PowerHost)}` + `PowerHost`（view/tick/revision/execute/record_refused）在 `wb_api::power`；`master-rulings:91` 更正为「PowerHandler 只读 preview/resolve；apply 在 PowerHost/PowerRuntime」；代码 `wb_api/src/power.rs:798-810` 仅 preview/resolve；`wb_sim/src/session/host.rs:1542-1547` `PowerHost::apply_power`（在 wb_sim）；`wb_sim/src/powers/runtime.rs:1168-1169` execute_resolution | v0.4 将登记错误 trait 签名/归属（与实现及更正冲突） | DRAFT V04-49 按「`PowerHandler::{preview,resolve}` 只读；`wb_sim::session::PowerHost::apply_power`（SimSession 实现）；`PowerRuntime::execute_resolution`」重写；R0 TYPE-05 v0.4 行同步；§8.6 `:1058`、CLAUDE/AGENTS D45 行改为更正后措辞；在 §8.6 登记 C-08 更正 | R0 owner/doc-r0-v04-publish + 主进程（CLAUDE/AGENTS） |
| F3-P1-03 | D47 接受 `WB_API_VERSION=2`（`directives.csv`、`CLAUDE:117`、`AGENTS:67`、`queue:61,185`）vs DRAFT `:3,:152,:265,:389,:402`/`master-rulings:12,66`/`CLAUDE:115`/`AGENTS:65` 仍「保持 1 + [CONTRACT-CHANGE]」；game `wb_api/src/lib.rs:127` =2（`:345` 断言 2）；`:123-126` 注释「首版取 1」；R0 §8.6/SHARED/27 T240 无注 | v0.4 发布若照 DRAFT 冻结「保持 1」与代码 2 矛盾；Mod 兼容表缺 2.0 破坏项 | 在 DRAFT 顶注/V04-49/Q-18/§4.1、master-rulings 追加更正、R0 §8.6、SHARED §15、27 T240 统一写「v0.4 起 `WB_API_VERSION=2`（D47；破坏性：PowerHandler 签名/CommandKind 扩展），23 章兼容表登记」；`wb_api/lib.rs:123-126` 注释改「当前 2（D47）」 | R0 owner + wb_api owner + 主进程 |
| F3-P1-04 | `CONTRACTS-R0.md` §8.6 `:1050` 快照 `9a12f0e`（main `f67303a`）；`:1053` wb_net「修复中/`9c0a2bb` 未合」（已 `6e26b9f`，`wb_net/src/hash.rs:582-632` `NetHashCadence` 复用 `wb_api::HashCadence`）；`:1057` 门禁「交 e-r2/CI owner」（已 `f03cbf3`，`arch.gate_config` PASS）；`:1058` 措辞旧；缺 D47/T1 seg/perf/longrun/168 任务行 | 契约候选追踪表过期，误导 r3/发布 | 刷新 §8.6 行：C-03→FIXED（6e26b9f）；V04-CRATE-01→门禁已同步（f03cbf3）；C-08/C-09 按 F3-P1-02；新增 D47、T1、perf/longrun、Chunk 实现任务行；快照头改「以 git log -1 main 为准」 | R0 owner/fix owner |
| F3-P1-05 | `SHARED_CONTEXT.md:3` 最后更新停 `fix-patrol-f-r2`；`:173` §15② 仍「`wb_net` 同名 struct open、`fix/patrol-c-r2` 改名未合 main（open，F2-P0-03/H-55）」；无 D47/WB_API_VERSION=2 | 所有子进程开工必读文件给出过时哈希结论（会重复派工/误判） | §15② 改为「`6e26b9f` 后 `wb_net` 用 `NetHashCadence`（`keyframe: wb_api::HashCadence`），工作区唯一规范 `HashCadence`；H-55 FIXED」；§15 或 §17 增 D47 注记；更新「最后更新」 | 主进程（SHARED owner） |
| F3-P1-06 | `game_merge_status.md:3-6,12,14,16,51-78` 仍 `53b5d43`/23 合并/24 未合/1699 tests（实际 `f67303a`/18 未合/2219@9933317；`merge-fix-patrol-d-r2` 报告已落盘）；`GAME_DEV:25,924` 仍「以 game_merge_status.md 为准」；`ARCH_HEALTH_PATROL_LEDGER.md:7` 9933317（落后 1 合并）；H-02/H-03/H-11/H-15/H-24/H-26/H-28 行旧；`impl_tasks.csv` 缺 T5/T6a/T7/T8/T9/app-three/hardening-s-batch-3 行 | 合并盘点/派工/验收按旧看板误判 | state steward 以 `f67303a` 一次性重写 `game_merge_status.md`（合并表/未合 18/测试 2219/2203 链）；GAME_DEV `:25,924` 改「以 `git log -1` + `impl_tasks.csv` 为准」；ledger 刷新观测与 H 行（H-02/03/11→FIXED，H-15/24/26/28 备注更新）；impl_tasks 补 80→~90 行 | state-steward |
| F3-P1-07 | `GAME_DEV_REQUIREMENTS.md:931-938` §7.1 UI 0/5/26（「无任何页面编码；wb_app 仍 DemoWorld；i5-first-screen 审校中未合」）、ART 7/0/33（「真实资产仍 0（assets/ 空，i6-real-assets-a1 在飞）」）、AUD「真实音频资产 0」、PLY「0/8 步」；`:940-952` §7.2「wb_headless 仅 ToyDriver」「wb_app 骨架」「wb_save 无 timeline」；`:981-987` §7.4「main 仅 ToyDriver/页面 HUD 未编码/注册表 41+10/无 assets」；`:762` ART-33；`:984,:1008` 41+10；`:134,:576` lore 122；`:1004` wb_net 未合 | D36/D37 总账失真，V0 进度被低估或误判缺口 | 以 `f67303a` + `patrol-g-r3` 重算结果刷新 §7.1/§7.4/§7.2（UI-SCR 至少 3/4/24 或按 g-r3 口径；ART 资产已合；lore 136；神力 52；T-next 状态标注）；建议脚本从 `git log`+`impl_tasks.csv` 生成基线/合并清单 | game-dev-requirements owner |
| F3-P1-08 | D46 仅在 directives/CLAUDE:116/AGENTS:66/queue:178-181/qa/impl-review；`25章:408,724-729,1026` 仍把 `assets/art/atlas/atlas_ui.*` 当图标图集并称 11 章 `assets/atlas/atlas_ui.png` 对齐本树；`11章:485,504-510` 图标命名 `icon_*`；`V0_PLAYABLE_SLICE:498` V0-13 `assets/art/...atlas_ui.png+ron, icons/*`；`ART_CONTENT_PIPELINE_PLAN:81,411,627`；实际 `assets/ui/atlas_ui.*` 102 帧/39 `ui_icon_*`/32 切片，`assets/art/atlas/icons.png` 135 `art_icon_*`（power 50/biome 26/layer 16/build 10/tool 6/panel 6/spawn 6/nav 5/resource 5/speed 4/brush 1，其中 94 为 UI 类）+45 `art_icon16_*`；`content/onboarding.ron` 57 个唯一 `icon_power_*`/`icon_layer_*` 在 `atlas_ui` 无定义、只能映射 `art_icon_*`（无文档解析表）；`assets/fonts` Fusion Pixel 12px/Noto 子集/bitmap8 回退 ✓，`assets/art/atlas/font.png` 标 deprecated | 单一真源裁决未进蓝图正文；图标 ID 在 11 章/内容/两图集间无单一解析路径 | 在 25/11 章与 V0-13/ART plan 加 D46 注记（UI 图集/字体真源、`art_` 前缀、deprecated 回退）；明确 94 个 UI 类 `art_icon_*` 归属（迁 `assets/ui` 或登记为世界层变体并给 `icon_* → art_icon_*` 解析规则/spec_alias 全表）；统一 11 章 `icon_*` 与 `ui_icon_*` 命名或加映射表；补 `icon_count_equals_registry` 对 57 引用的校验 | 11/25 章 owner + content/UI asset owner |
| F3-P1-09 | `V0_PLAYABLE_SLICE.md:4` 引 R0 v0.3.1；`:148,205-206,462,586,663` 写 `wb_app→wb_data` 不在允许列/推荐不增边、`wb_app→wb_world/wb_path` 禁止、main wb_app 未声明 `wb_sim/wb_save`；main `wb_app/Cargo.toml` 已声明（D44） | V0 设计文档与 D44/实际 Cargo.toml 冲突 | 加 D44 注（引用 R0 §8.5 V04-CRATE-01）并改 §跨 crate 限权/风险 R-03 段为「D44 已批准 wb_app→L0–L3；下层不得反向；wb_script 仍禁」 | V0_PLAYABLE_SLICE owner |
| F3-P1-10 | `PERF_BUDGET.md`（v1.2）与 `evidence-ledger.md`（v1.3）仅 EV-P01…P87；`PB:225` EV-P88+ 仅预留 bench/空闲机；perf/sim-tick-spike（512² p50 0.0154/p95 0.0311/p99 0.9330/max 1.8986，gate_eligible=true；1024² p99 0.9457；基线 58.36/230.21）与 V0-18 原始（44.15/279.89）只出现在 merge 报告/验收清单/调研报告；`patrol-g-r3` §0.8 仍称「perf 合入后未复测、V0-18 预算 FAIL」 | 生产实测无 EV 号（违 DR-04 数字唯一来源）；跨线报告口径冲突 | 在 evidence-ledger §7.2 分配 `EV-P88`（perf/sim-tick-spike longrun 512²/1024²，注明负载/主机/命令）与 `EV-P89`（V0-18 基线，历史），同步 `PERF_BUDGET` §8/§0.5 索引；`patrol-g-r3` 更正「已复测 PASS（merge-perf 报告）」或标注窗口 | evidence-ledger/PB owner + G 线 |
| F3-P1-11 | `game/README.md:6,70-75`「当前处于 I0 脚手架」/crate 表「I0 占位」；`game/docs/ARCHITECTURE.md:3-4`「状态：I0（2026-12-17）」「CONTRACTS-R0.md v0.3」 | 实现仓入口误导审校/新人 | 更新状态段/crate 表（按 Cargo.toml + `git log`）或顶部加「I0 快照，现状见 `docs/I*_REPORT.md`/`merge-*`」 | game docs owner |
| F3-P1-12 | r2 P1-15 残留：`wb_world/src/gen/rng.rs:86-110` StageSlot 0–15 无 `GEN_HISTORY`；`wb_save/src/sections.rs:90-96` 仅 18A–18D 无 `ecology_state`/`elem_backlog_cursor`/`coarse_backlog` | R0 v0.3.2 `R0-DEC-24`/`SAVE-18/10` 无实现承接 | 确认 `gen-history-slot16` 与 i4-wbsave 18C 三子块+16B ecology_state+段 10 游标任务入 `impl_tasks.csv`/`queue.md`（或明确标 V1 延后） | 主进程 / i6-worldgen / i4-wbsave |
| F3-P1-13 | I-07/08/09 回填余章：10/11/26 章 `grep -c "I-0[789]"` 仍 0，16 章 1 处 | 裁决→蓝图断链（D5 未闭） | 26 章补 `T-WG-42/43`/I-08 用例族；11 章补 I-07 种子卡/I-08 观察台入口；10 章补 I-08 观察台可视规格；16 章补 I-07/08/09 挂点 | apply-ideas-verdicts 后续 |
| F3-P1-14 | `verify_all.mjs:595-600` STATE_CSV_SPECS 无 status 枚举校验；`docs.links_spotcheck` checked=116/538；`tasks.csv` 47 旧行；`impl_tasks.csv` 缺 T5/T6a/T7/T8/T9/app-three/hardening-s-batch-3 行；`queue.md:35` 仍「仅取 batch1 修复不引入 batch2 60 物种」、`:63-118` 旧 Wave-1、`:174` 与 `:185` `WB_API_VERSION` 1 vs 2 同文冲突；`BASELINE_METRICS.md` 仍不在 main | 门禁放过状态表枚举错误；队列旧段/旧句误导 | 扩 STATE_CSV_SPECS 枚举 + 与 `git merge-base --is-ancestor` 互验；links 全量（排除 repos/reports/web_refs）；queue 折叠旧段、改 batch1 句（引 H-51 例外）、D45 块加「已被 D47 取代（WB_API_VERSION=2）」；tasks.csv 标 archived 或补行；impl_tasks 补行 | verify_all owner/state-steward |

### P2（12 条）

| 编号 | 证据 | 最小修法 |
|---|---|---|
| F3-P2-01 | `V0_ACCEPTANCE_CHECKLIST.md:6` 引 2203@4f5525d，未引 2219@9933317（`merge-fix-patrol-d-r2`）；快照 9933317 vs 当前 `f67303a` | 补 2219/75 bins 与 `f67303a` 滚动注 |
| F3-P2-02 | `V0_INTEGRATION_WIRING_PLAN.md` 快照 `3474e3c`；T1「约 1,200 行」vs `seg.rs` 3,484 行；无 `WB_API_VERSION=2` 提及 | 加「历史计划快照」头；注 T1 实际行数；D47 注记 |
| F3-P2-03 | `CONTRACTS-R0.md:490` BEVY-01「新仓库尚未动工；wb_render/wb_app 目前为占位」 | v0.4 发布时删/改历史现状句 |
| F3-P2-04 | `game/wb_api/src/lib.rs:123-126` 注释「首版取 1」+ TODO(v0.3) vs 常量 2 | 注释改「当前 2（D47 接受）」 |
| F3-P2-05 | `TOOLCHAIN_DECISIONS.md:4` 快照 `9a12f0e`；`wb_app` 默认关句（与 P0 同源） | 刷新快照/默认值（随 F3-P0-01 一并） |
| F3-P2-06 | `GAME_DEV_REQUIREMENTS.md:25`「worktree 39 行」（实际 38）；「57 个合并/提交」滚动；「以 game_merge_status.md 为准」 | 刷新滚动数并改指 `git log` |
| F3-P2-07 | `ARCH_HEALTH_PATROL_LEDGER.md:29-57` H-02/H-03/H-11/H-15/H-24/H-26/H-28 状态/备注旧；`:127` H-54「待 game 侧任务」无任务 | 按 r3 结论更新状态；H-54 关联 F3-P0-02 新任务 |
| F3-P2-08 | `game/docs/BASELINE_METRICS.md` 仍只在 `feat/i6-baseline`（main 无） | 合入或删引用 |
| F3-P2-09 | `tasks.csv` 47 旧行；`queue.md:63-118` 旧 Wave-1；`themes/20` GAP-P22 已修；`00` 字数已修；`27 T250/K2-62` 已修 | steward 折叠/标 archived |
| F3-P2-10 | `CONTRACTS-R0.md` §8.6 `:1050` 快照 `9a12f0e`；缺 T1/perf/longrun/D47/Chunk 任务行 | 随 F3-P1-04 刷新 |
| F3-P2-11 | `content/README.md:54,60` 目录树注 `chronicle_templates 8`/`origin_myths 6`，同文计数表 `:101,103` 为 20/8；`:288` D-21 写「139 文件 649500」旧值（同文 `:430` 已 141 文件 831,990 B） | 统一树注释/D-21 数字 |
| F3-P2-12 | `game/crates/wb_sim/src/session/host.rs` 中 `TerrainDigestCache` 在神力改地形后下一次 50 tick 仍冷算（调研 P1 残余，未入台账/backlog） | 登记 hardening backlog 条目（或后续增量哈希任务） |

---

## 十、Top 5 最需马上统一的“事实源冲突”与对账/门禁建议

### Top 5

1. **`wb_app` 默认 `bevy_view` vs LAY-DEP-03/5 处文档（F3-P0-01）**：`verify_all` fast/full 已由 WARN 转 **FAIL**（P0=1），CI 架构门禁与 V0 可玩构建方向正面冲突；这是当前唯一让门禁变红的项，必须当轮由主进程裁 A（接受默认开启并改门禁/文档）或 B（回退）。
2. **`Chunk 168 B` 契约 vs 代码 152/156（F3-P0-02）**：文档已全量改 168（42/168/672 KiB），代码编译期断言 152 且无任务；v0.4 发布前必须要么派 `chunk-meta-168` 实现，要么改裁 152，否则 v0.4 一发布即自相矛盾。
3. **v0.4 候选契约的「值错误/签名错误/版本冲突」（F3-P1-01/02/03）**：`CommandKind` 判别码 0–14（应 0x0001–0x000F，顺序全不同）、`PowerHandler` apply/PowerHost 位置、`WB_API_VERSION` 1 vs 2、落地状态列大面积「未合」——`doc-r0-v04-publish` 若按现文发布将冻结错误线格式/签名/版本。
4. **「当前状态」事实源大面积滞后（F3-P1-04/05/06/07/11）**：`game_merge_status.md` 停在 `53b5d43`/24 未合/1699 tests；`SHARED_CONTEXT` §15② 仍报 wb_net 哈希未修；`R0 §8.6` 快照 `9a12f0e`；`GAME_DEV §7.1/§7.4` 仍「assets 空/DemoWorld/仅 ToyDriver/41+10/lore 122」；`game README/ARCHITECTURE` 仍 I0。这些是派工/验收/新子进程开工的第一入口，误判成本最高。
5. **D46 单一真源未进蓝图正文 + 图标 ID 无单一解析（F3-P1-08）**：`assets/ui` 只有 39 个 `ui_icon_*`，`content/onboarding.ron` 57 个 `icon_power_*`/`icon_layer_*` 只在 `assets/art` 以 `art_icon_*` 存在（且 art 含 94 个 UI 类图标，与 D46 字面「仅世界/物种/物品」不符）；25/11 章与 V0-13 仍写 `assets/art/atlas/atlas_ui.*` 与 `icon_*`。

### 对 `verify_all.mjs` / 巡检对账的门禁建议（伪代码）

1. **`contracts.ruling_sync`（FAIL）**：解析 `master-rulings-r0-v04.md` + `directives.csv`（D45/D47）与 `CONTRACTS-R0-v0.4-DRAFT.md` 关键值 → 对 game 源常量/签名静态比对：`WB_API_VERSION`（`wb_api/src/lib.rs`）、`size_of::<ChunkMeta>()`/`CHUNK_META_BUDGET_BYTES`（`wb_world/src/chunk.rs`）、`CommandKind` 判别码表（`wb_api/src/command.rs`）、`PowerHandler` 方法集与 `PowerHost` 所在 crate、`GEN_VERSION`、`HashCadence` 定义处唯一性；不一致报 FAIL 并列 `file:line`。本轮可立即暴露 F3-P0-02 与 F3-P1-01/02/03。
2. **`arch.gate_config` 扩展（FAIL/WARN）**：增加 `wb_app/Cargo.toml` `default` feature 与 `check_layering.mjs` LAY-DEP-03、`ARCHITECTURE_LAYERING_GUIDELINES`、`TOOLCHAIN_DECISIONS`、`GAME_DEV NFR-27` 的默认值一致性比对；支持白名单「wb_app 允许 `default=["bevy_view"]`，其他 crate 禁止」；同时检查 `check_deps_gate.sh` 默认闭包仅 bevy（不含 wgpu/winit/kira/wb_script）。
3. **`state.stale_status`（WARN/FAIL）**：扫 `GAME_DEV_REQUIREMENTS.md`、`game_merge_status.md`、`ARCH_HEALTH_PATROL_LEDGER.md`、`SHARED_CONTEXT.md`、`CONTRACTS-R0.md §8.6` 中 `main \`[0-9a-f]{7}\``、「未合 main（N）」「N passed」「assets 空」「未合」状态行 → 与 `git -C game rev-parse --short HEAD`、`git branch --no-merged main | wc -l`、最新 merge 报告测试数比对；过期 ≥1 合并/≥2 分支/数字差即 WARN 列 `file:line`。本轮可暴露 F3-P1-04/05/06/07。
4. **`state.csv_schema` + 任务覆盖（WARN/FAIL）**：`impl_tasks.csv` 增 status 枚举与 `git merge-base --is-ancestor <merge_commit> main` 互验（merged 必为祖先、main 祖先必 merged）；检查每条 OPEN 裁决/巡检项（D45 C-15 Chunk、D47 T5–T9、H-54 等）在 `impl_tasks.csv` 有对应行或显式 defer 标记；worktree/branch 与 impl_tasks 行对账。
5. **`docs.ev_pending`（WARN）**：`V0_ACCEPTANCE_CHECKLIST`/`GAME_DEV`/`PERF_BUDGET`/merge 报告中出现 `p50/p95/p99/gate_eligible/longrun` 数字须映射到 `evidence-ledger` 的 `EV-Pxx` 行或显式标 `[merge-report 快照]`；为 perf/sim-tick-spike 与 V0-18 基线分配 EV-P88/P89；防跨线引用过期数字（如 G 线 r3 仍引 44.15）。
6. **`docs.asset_single_source`（WARN）**：按 D46 检查 11/25 章、V0-13、ART plan 的图集路径/图标前缀 vs `assets/ui/icons.json`、`assets/art/manifest.json`、`content/onboarding.ron` 的 icon 引用：任何 `icon_*` 必须在 `spec_alias`/解析表可落到 `ui_icon_*` 或 `art_icon_*`，且 `assets/art` 不得含未登记的 UI 类类目；`assets/art/atlas/font.png` 须标 deprecated 且非默认。

### 建议台账登记（供主进程建/追加 `ARCH_HEALTH_PATROL_LEDGER`）

| 建议 H | 来源 | 摘要 | 分诊 | 建议状态 |
|---|---|---|---|---|
| H-67 | F3-P0-01 | `wb_app` 默认 `bevy_view` 与 LAY-DEP-03/文档冲突，`verify_all` 转红（P0=1） | 阻塞可玩（门禁红） | OPEN（当轮裁 A/B） |
| H-68 | F3-P0-02 | Chunk 168 B 文档 vs 代码 152/156 无任务（r2 F2-P0-02 残留） | 阻塞可玩（契约） | OPEN（v0.4 发布前） |
| H-69 | F3-P1-01/02/03 | v0.4 候选：CommandKind 判别码/PowerHandler 签名与归属/`WB_API_VERSION=2` 与落地状态 | 非阻塞（发布前必改） | OPEN（`doc-r0-v04-publish`） |
| H-70 | F3-P1-04/05/06/07/11 | 状态事实源滞后：game_merge_status、SHARED §15、R0 §8.6、GAME_DEV §7.1/§7.4、game README/ARCH | 非阻塞（文档） | OPEN/FIXING |
| H-71 | F3-P1-08/09/10/12/13/14 | D46 回填+图标 ID、V0_PLAYABLE_SLICE D44、EV-P 登记、P1-15 实现承接、I-07/08/09 余章、verify_all/状态表覆盖 | 非阻塞（文档/门禁） | OPEN/FIXING |
| H-72 | F3-P2-01…12 | P2 细节（V0 验收测试数、wiring plan 快照、R0 BEVY-01、lib.rs 注释、TOOLCHAIN 快照、content README 树、TerrainDigestCache 残余等） | 非阻塞 | OPEN（backlog） |

---

## 十一、备注与局限

1. **只读**：未修改任何既有源码/契约正文；未 commit；未读 `repos/`；未运行 cargo、未运行 `audit_deep --update`、未运行 `verify_all` 写报告模式（全部 `--no-write`）。唯一写入 = 本报告、`-SUMMARY.md`、`INBOX.md` 追加 1 条。
2. **滚动快照**：巡检窗口内 docs 前进 1 提交（+22 未提交并发改动，`V0_ACCEPTANCE_CHECKLIST` 在窗口内被刷新）；game 前进 1 合并（`9933317`→`f67303a`），未合 19→18；`check_layering`/`verify_all` 的 head 为 `f67303a`。凡「滞后 1–2 合并/分支数 18 vs 19」类问题按滚动披露；**F3-P0-01/02 与 v0.4 候选值错误为结构性冲突，不随滚动消失**。
3. **测试数**：未跑 `cargo test`（只读约束）；采用 `merge-fix-patrol-d-r2` 报告 2219/0/16@9933317、`merge-arch-p0-passgrid-merge` 2203/0/16@4f5525d 与 V0 验收 r2 交叉印证；`f67303a`（hardening S batch 1）测试数待下一份 merge 报告/health 复核。
4. **口径**：本报告只做一致性与门禁证据核对，不对实现正确性/性能达标作判定（归 C/E/G 线）；对 `patrol-g-r3` 的 perf 结论仅指出其与 `merge-perf-sim-tick-spike` 报告的快照差异，不作替代裁决。
5. **未自写全量链接扫描**：沿用 `audit.blueprint`（links 0 断）+ `docs.links_spotcheck`（116/538 抽样 0 断）+ r2 全量 558 文件真实断链 0 的基线。

> 完。F 线第三轮巡检（patrol-f-consistency-r3）——报告正文。
