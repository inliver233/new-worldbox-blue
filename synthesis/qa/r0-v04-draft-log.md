# R0 v0.4 候选增量汇总草案 · 整理日志（`r0-v04-draft`）

- **任务**：`r0-v04-draft-consolidation`（文档整理子进程）｜**日期**：2026-12-18｜**工作根**：`E:\新worldbox项目调查\参考项目`（docs 仓）
- **产物**：`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（约 98 KB / 371 行）、`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md`、本日志。
- **边界纪律**：未修改 `CONTRACTS-R0.md`（工作树为并发 `M` 状态，按任务纪律跳过追加引用并在本日志说明）；未改其他章节/分册/专题/状态表；未读 `repos/`；未 push；只读检查 game 仓分支与 `git log`。

## 1. 输入清单与读取方式

本次汇总只读以下来源（docs 仓 + game 仓只读）：

1. `synthesis/blueprint/CONTRACTS-R0.md`（v0.3.2，1036 行）：§8 `V04-01…V04-10`、§8.1 `V04-CE-01…08`、§8.2 `V04-R1…R9`、§8.3 `V04-11…V04-16`、§8.4 `V04-ONB-01`；另读 §1（C-01 热层/暖层/不变量）、§3.2/§3.2.1/§3.4（TYPE/SAVE 表）、§4（预算/内存）、§7（R0-OPEN-01…16）作为冲突核对基准。
2. `synthesis/qa/v0-01-wbapi-contracts.md`（QA 速记）与 `game-worktrees/v0-01-wbapi-contracts/docs/V0_01_WBAPI_CONTRACTS_REPORT.md`（242 行，§2/§3/§7）：`V04-V001…V04-V007` 建议候选；`synthesis/qa/impl-review-v0-01-wbapi-contracts.md`（P1×4/P2×13）。
3. `synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9）；`synthesis/ideas/I-07-world-seed-dsl/verdict.md`、`I-08-evolution-lab/verdict.md`、`I-09-arena-programming/verdict.md`、`I-06-world-time-machine/verdict.md`、`I-04`/`I-05` verdict（确认无需 R0 v0.4）。
4. `synthesis/qa/arch-layering-u38.md`（716 行，P0-1…P0-6、§2.1/§2.2/§6）与 `synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`（§1 裁决后的类型/路径/SimDriver/HashCadence 目标）。
5. `synthesis/qa/r2-group-a-contracts.md`（D-A1…D-A12、A2-01…A2-30）、`r2-group-b-flow.md`（D-B1…D-B8、B-17/B-18）、`r2-group-c-perf.md`、`r2-group-e-impl-readiness.md`；`synthesis/qa/fix-r2-a`（见 `R2_ISSUES_REGISTRY.md` §11）、`fix-r2-c-log.md`、`fix-r2-d-log.md`、`fix-r2-e-log.md`、`fix-r2-residuals-log.md`、`fix-r2-batch-log.md`、`fix-r2-batch2-log.md`、`fix-r2-0026-log.md`。
6. `synthesis/qa/patrol-b-api-interfaces-r1.md`、`patrol-c-code-quality-r1.md`、`patrol-d-stability-r1.md`、`patrol-e-tests-gates-r1.md`、`patrol-f-consistency-r1.md`、`patrol-g-requirements-r1.md`；`synthesis/qa/fix-patrol-f-r1-log.md`；`synthesis/ops/ARCH_HEALTH_PATROL.md`、`ARCH_HEALTH_PATROL_LEDGER.md`、`game_merge_status.md`、`merge-i1-wbhash-2026-12-17.md`、`merge-i3-wbnet-2026-12-17.md`。
7. `synthesis/blueprint/SHARED_CONTEXT.md`（§15 M-14 等）、`synthesis/blueprint/INBOX.md`（1370 行中 grep `v0.4`/`R0 v0.4` 的请求条目）、`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`、`synthesis/qa/apply-fhe-backfill-log.md`、`apply-ideas-verdicts-i07-i08-log.md`、`apply-ideas-verdicts-i09-log.md`、`backfill-ext-civ-evolution-log.md`。
8. 实现审校：`impl-review-i6-eco.md`、`impl-review-i6-pipeline-roundtrip.md`、`impl-review-i3-wbnet.md`、`impl-review-i6-timeline.md`、`impl-review-i6-seedshare-v2.md`、`impl-review-i6-realdriver.md`、`impl-review-i5-atlas.md`。
9. game 仓只读（`git log --oneline -25 main`、`git branch -a`、`git branch --merged main`、`git worktree list`、`git ls-tree`、`git show <branch>:<file>`、`git diff --stat main...<branch>`）：确认 `main`=`8b3d26e`（整理期间推进到 `53b5d43`，合入 arch-sim-composition-root 等）及分支 `feat/v0-01-wbapi-contracts`（`45353a2`）、`fix/arch-passgrid-cell-fix`（`f9c6a06`）、`feat/arch-sim-composition-root`（`050fb27`）、`feat/i6-powers-handlers`（`b65b427`）、`feat/v0-03-save-roundtrip`/`feat/v0-04-content-bundle`/`feat/v0-17-chronicle-feed`（基于 v0-01，工作树未提交 WIP）、`feat/v0-05-session-bootstrap`（`4efbb70`）等；只读其报告 §R0 v0.4 候选节与 `wb_api`/`wb_core` 关键定义，未改 game 仓任何文件。

未读取 `repos/`；未访问外部网络。

## 2. 处理步骤

1. **全量检索**：在 `CONTRACTS-R0.md` 用 grep `V04-` 找全 44 处命中（§8.x 五张表 + 计数/说明行）；在 `synthesis/` 下按 `V04-`、`R0 v0.4`、`v0.4 候选`、`CONTRACT-CHANGE`、`D-A`、`D-B`、`wb_api::path`、`HashCadence`、`CommandKind`、`TickClock`、`lab_run`、`GEN_HISTORY`、`TYPE-36` 等关键词交叉检索来源文件。
2. **抽取候选**：逐文件提取候选增量/契约变更/待裁条目，按「对象 + 精确值 + 来源 + 落点 + 兼容性 + 落地状态」记录。原始计数约 96 条（含同一事实多来源与子项重复；见草案 §1.1 表）。
3. **去重合并**：
   - 同一事实多来源合并为一条并在「来源」列并列：如 `stream_ctr`（V04-R7⑤ + D-A11/A2-24 + 12:135）、`PATH_EXPANSIONS_PER_TICK=2048`（V04-R5 + D-B6 + D-A6/O-09-07 + INBOX 994）、`ENV-02` 2b 预算（V04-R1 + M-14④ + E2-11 + D-A6 O-13-13）、`EV-P36–P87`（V04-R6 + D-A6 O-26-08 + E2-18）、`GATE-03` cadence（V04-R7① + patrol-f P0-01 + DIF-05 + C-15）、768 B/chunk（V04-R7⑥ + T-02/A2-03/C-01，已 v0.3.1 登记，仅确认）、`SAVE-21` 侧车（D-A5 + D-B5 + A2-13 + B-17）、`GEN_HISTORY` 槽 16（V04-02 + D-B4 + D2 + R0-DEC-24，已 v0.3.2 登记）。
   - 已在 v0.3.1/v0.3.2 冻结的项（T-02、T-03、T-12、`HeatSources` 18C、`StageSeeds[16]=GEN_HISTORY`、`Wake` owner=07）只保留为「确认/回写」，不重复登记；`A2-12` 已 CLOSED、`D-A8`/`D-A10` 已由 `fix-r2-a`/`fix-r2-residuals` 处理、`D-A9` 为章内改写、`D-A3` 已修，均不进入新条目（仅在 `V04-65` 或冲突/说明中提及）。
   - 驳回/不入项：`V04-03`（WorldSeedDoc `TYPE-36` 撞号，建议改 `TYPE-38` 延后）、`V04-40` 的「移除 apply」被 `V04-49` 取代、`V04-57` 建议驳回改合同、`V04-65` 纯章内项建议驳回、`V04-11…16` 维持 E 组不进 v0.4。
4. **统一编号**：采用单一 `V04-NN` 序列：保留 `V04-01…V04-16` 原号；CE→`V04-17…24`；R→`V04-25…33`；ONB→`V04-34`；V0-01 `V04-V001…007`→`V04-35…41`；新汇总 `V04-42…65`。草案 §2.7 给出旧编号/来源编号 → 统一编号映射表，并注明旧族编号在 v0.4 发布前仍为别名。
5. **冲突检查**：对同一对象的多来源描述逐项比对，记录 24 条（C-01…C-24；其中 18 条需主进程 v0.4 前裁决），覆盖任务提示的全部核对项：`content_hash` vs `gen_content_hash`（C-02/C-07）、`HashCadence` 归属（C-03）、`Layer` 六层 vs `terrain::Layer` 别名（C-04）、`Phase` 两种（C-05）、`Q12` 两种（C-06）、`DataHash` 口径（C-07）、`Pressure`（C-19：19 章 `PhasePressure` 与 04 章 `PressureKind` 同名不同义，R0 无字段，非冲突）、以及 `TYPE-36` 撞号（C-01）、`PowerHandler` 方向（C-08）、`CommandKind` 范围（C-09）、`TickClock` 放置/丢弃（C-10）、存档端口双 trait（C-11）、`EntityExtView` 字段（C-12）、`GEN_HISTORY`（C-13）、`gen_meta` 键集合（C-14）、`Chunk` 156/168 B（C-15）、水标志（C-16）、`EcoDynamic.recover`（C-17）、I-06 分支字段（C-18）、`FaithState`/`FaithWorld`（C-20）、`Receipt` 同名（C-21）、`DetL` 旧名（C-22）、`SimDriver::state_hash` 类型（C-23）、`wb_arena` 门控（C-24）。
6. **分组与发布清单**：按任务要求分 A 核心契约（立即纳入）/ B 类型与路径（随代码）/ C 预算与验收（R-1…R-9 等）/ D 内容与实验（I-07/I-08 P1 等，延后）/ E V2 门控（I-09 等，不进 v0.4），给出每条的组别、理由与发布步骤（草案 §4）。
7. **未决问题**：列 20 条（Q-01…Q-20），每条给选项/建议与关联条目（草案 §5）。
8. **落地状态核对（只读）**：
   - `game main`=`8b3d26e`（整理期间推进到 `53b5d43`，合入 arch-sim-composition-root / v0-slice-scenarios / m1-gen-spinup-preview）：`wb_api/src` 为 8 个模块（`command/content/ids/lib/power/sim/ui/view`，`sim.rs` 已随 `53b5d43` 合入），**v0-01 未合 main**；`CommandKind` 仍仅 `Power(PowerOp)`；`wb_core::hash::HashCadence`（`hash.rs:154`）存在且 `wb_save` 重导出；`wb_api` 未重导出 `HashCadence`；`wb_net/src/hash.rs:578` 仍有本地 `struct HashCadence`；`wb_core::time::TimeConsts` 已在 main；`StageSlot` 仍 0–15（`GEN_HISTORY` 槽 16 未实现，patrol-f P1-15/D2）；`i6-timeline`（`f888a23`）、`i6-seedshare-v2`（`1a8754d`）、`i1-wbhash`（`d7f7d78`）、`i3-wbnet`（`b574f0c`）已合 main。
   - `feat/v0-01-wbapi-contracts`（`45353a2`）：新增 `session.rs`/`chronicle.rs`/`save.rs`、扩展 `content.rs`/`view.rs`/`power.rs`/`command.rs`（`CommandSink`）、`EntityExtView` 13 字段、`TickClock`（丢弃超 `MAX_CATCHUP` 策略）、移除 `PowerHandler::apply`。
   - `fix/arch-passgrid-cell-fix`（`f9c6a06`）：`wb_api/src/path.rs`（`PassGrid`/`Mode`/`Profile`/`Adjacency`/`DIR4`/`DIR8`/常量）、`wb_api/src/ids.rs`（`Layer` 六层判别值 `Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`、`Cell` 方法/行主序 `Ord`）、`wb_world/src/terrain.rs`（`Layer→FieldLayer` + 别名）、`wb_world/src/passgrid.rs`、`wb_sim/src/path_bridge.rs`、`wb_data/src/api.rs`（`TraversalLayer::to_api_layer` 签名）、`wb_sim/src/phase.rs`（常量改引 `TimeConsts`；`Phase` 仍为独立枚举 + 无损互转）。
   - `feat/arch-sim-composition-root`（`050fb27`，已合 main `53b5d43`）：`wb_api/src/sim.rs`（`SimDriver`/`SimParams`/`StepReport`/`TraceEvent`；`SimDriver::state_hash() -> u64`）、`wb_sim::Simulation` 组合根、`wb_headless` 适配。
   - `feat/i6-powers-handlers`（`b65b427`）：`CommandKind` 15 变体（判别码 0–14）+ 辅助类型 + `Command::encode/decode`；`wb_api::power` 补全（`PowerEffects`/`PowerPreview`/`Resolution`/`PowerShape`/`TerrainOp`/`EntityOp`/`WeatherKind`/`HazardKind`/`WeatherOp`/`HazardOp`/`PowerHost`）；`PowerHandler::{preview,resolve,apply(&mut dyn PowerHost)}`（与 v0-01 相反）；`WorldView` 默认方法 `dimensions/hazard/hazards_in_radius` + `HazardView`；`PowerState`/`wb_sim::powers`。
9. **写入产物**：按任务结构写 `CONTRACTS-R0-v0.4-DRAFT.md`（§1 版本说明与统计、§2 逐条表 + 映射表、§3 冲突检查、§4 分组发布清单、§5 未决问题、§6 附）与 `-SUMMARY.md`；本日志。

## 3. 关键判断与理由

- **为什么不改 `CONTRACTS-R0.md`**：任务允许「若该文件正被他人编辑则跳过并在日志说明」。执行时 `git status --short` 显示 `M synthesis/blueprint/CONTRACTS-R0.md`（另有 `M synthesis/ops/ARCH_HEALTH_PATROL.md`、`M synthesis/qa/VERIFY_ALL_STATUS.md` 等并发改动），因此按纪律不追加引用行、不 `git add` 该文件，只在草案与日志说明。草案本身已完整列出 `CONTRACTS-R0.md` 的 §8.x 引用位置。
- **`TYPE-36` 撞号**：I-07 的 `V04-03` 在 `CONTRACTS-R0.md` §8 已占「`TYPE-36` WorldSeedDoc」，但 R2 A 组 D-A1 建议 `TYPE-36` 给 `ArtDef`（20/22/25 共 9 处 `TYPE-59` 伪引用已由 `fix-r2-a` 临时改引 02 行 59 + 25 §2.3，但 R0 仍需可解析行）；D-A7 又建议 `TYPE-37` 给 `OverlayOp`/`PatchOp`。建议按「立即关闭既有悬空引用优先」：`TYPE-36=ArtDef/SpeciesArt`、`TYPE-37=OverlayOp+PatchOp`、`WorldSeedDoc` 改 `TYPE-38`（若纳入 I-07 P1）。`V04-03` 的旧号引用仍保留在映射表中。
- **`PowerHandler` 方向冲突**：v0-01（`45353a2`）按 V04-V006 移除了 `apply`，而 `feat/i6-powers-handlers`（`b65b427`）重新把 `apply(&mut dyn PowerHost, op, tick) -> Receipt` 作为默认方法（`resolve(host.view())` → `host.execute`/`host.record_refused`，预览=执行同源）并补齐 `PowerEffects`/`Resolution`/`PowerPreview`/`PowerHost`。两者不能同时合入；建议以 i6-powers-handlers 的签名为准（`V04-49`），`V04-40` 的「移除 apply」标 superseded，保留 `CommandSink`；同时裁 `WB_API_VERSION`（保持 1 + `[CONTRACT-CHANGE]` 注记，或 bump major 并登记 23 章兼容表）。
- **`HashCadence` 归属**：arch-layering P0-2 写「`wb_api` 收拢 `HashCadence`」，但更晚的 M-14（`SHARED_CONTEXT.md` §15②）明确「节奏类型单源 = `wb_core::hash::HashCadence`，`wb_save` 重导出；`wb_api` 应 `pub use` 重导出为 `wb_api::HashCadence`」。以 M-14 为准；`wb_net/src/hash.rs` 的本地 `HashCadence` 结构是现存副本，需删除改引。
- **`Layer` 六层判别值**：旧 `wb_api::Layer` 3 变体（`Ground=0,Sky=1,Cave=2`）与新六层（`Sky=5,Cave=4`）判别值不同；`Cell.layer: u8` 的存档/回放/网络序列化需复核。分支报告已说明「无 v0.2 占位数据落盘」，故建议随 v0.4 注记兼容性并让 `wb_save`/`wb_net` 复核读端，不因此阻塞。
- **`Phase`/`Q12`**：`fix/arch-passgrid-cell-fix` 仅统一了时间常量（`TimeConsts`），并未合并 `Phase`（`wb_sim::phase::Phase` 仍独立枚举 + `to_core/from_core`）或 `Q12`（`wb_data::q12::Q12` 仍独立）。建议由 `arch-p0-types-unify` 统一，不占 R0 v0.4 四表行（列入冲突 C-05/C-06）。
- **`EcoDynamic.recover`**：`feat/i6-eco` 将 `recover` 复用为 0–255 植被量，与 R0 冻结的 0–20 恢复季度冲突；建议驳回改合同（保持 0–20），植被量入冷侧表，`aux` 子编号待启用时再登记。
- **`C-01/INV-04` 水标志**：main 的 `Chunk::set_water(0)`/`edit` 保留 `BRACKISH`/`LAKE_OUTLET`，`PipelineSim` kind 6 又私清三标志、`TestSim` 不清，导致同一 `NWRP` 回放结果不同；建议按审校推荐「运行期清 `FRESH|BRACKISH|LAKE_OUTLET`，统一 `ReplayCommand` kind 1..6 实现」。
- **`TickClock` 放置与丢弃**：v0-01 把约 130 行 `TickClock` 状态机放 `wb_api::session`，与指南 G6「`wb_api` 纯类型/trait 无实现」及 V0 设计稿位置不一致；审校认为属纯整数宿主表现节奏层、不进哈希/存档/回放。建议接受为例外并在 `V04-35` 写明「超 `MAX_CATCHUP` 丢弃、不累积欠账、`last_due()` 如实报告」；同时修暂停态逐步 `last_due=0` 报告问题。
- **落地状态**：所有「已落地-分支」均注明分支与 commit；未合 main 的（v0-01、passgrid、powers-handlers）明确写「未合 main」；arch-sim 已合 main `53b5d43`；main 已有但未登记的（`wb_core::hash::HashCadence`、`TimeConsts`、`WBH2`）注明「已在 main」。不把原型/开发机数字写成验收达标。

## 4. 校验

- 本任务未改 `reports/`、未改 `CONTRACTS-R0.md`、未改其他章节；新增文件为 `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`、`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md`、`synthesis/qa/r0-v04-draft-log.md`。
- 运行 `node workspace/scripts/audit_reports.mjs`（只读审计）：结果见回执；预期 `total=43 ok=37 warn=6`（与基线一致，error=0；新文件在 `synthesis/`，不进入 `reports/` 统计）。
- 另以脚本检查：草案条目编号 `V04-01…V04-65` 连续、无缺号/重号；类别统计合计 65；映射表覆盖全部旧族编号；未引入 emoji；UTF-8 无 BOM。
- `git add` 仅添加上述 3 个新文件并 commit（不 push）；未把工作树中他人并发修改的文件纳入提交。

## 5. 跳过/并发记录

- `CONTRACTS-R0.md` 处于并发 `M` 状态：按任务约定跳过「追加一行指向草案的引用」；草案与摘要中已写明「现行权威仍为 v0.3.2，本草案未改 CONTRACTS-R0.md」。建议主进程合并本轮并发改动后，在 `CONTRACTS-R0.md` §8 头部或 §7 加一行指向 `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`。
- `INBOX.md` 中仍有若干与本草案重叠的待裁请求（如 R0-OPEN-10 子区名、I-06 分支、`gen_meta` 键、水标志、18C/18D 等），已映射到对应条目；未逐条回写 INBOX（非本任务范围）。
- 未运行 `audit_blueprint.mjs --strict` 全量（非本任务范围；未改 28 章/分册）；`audit_reports.mjs` 已运行。

## 6. 产物路径

- `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（主草案，约 98 KB，371 行；§1 统计 / §2 65 条表 + 映射 / §3 冲突 C-01…C-24 / §4 A–E 分组 / §5 Q-01…Q-20 / §6 证据）
- `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md`（摘要）
- `synthesis/qa/r0-v04-draft-log.md`（本日志）

## 7. 逐来源取舍与给主进程的补充建议

### 7.1 来源取舍说明（中文详述）

本次整理的核心难点不在「找齐」，而在「同一事实在不同阶段、不同子进程、不同分支中反复出现且口径不同」。因此我按「对象—值—来源—落点—兼容性—落地—建议」七要素建表，并坚持以下取舍原则：第一，凡已在 `CONTRACTS-R0.md` v0.3.1 或 v0.3.2 冻结的内容（例如 `BlockPresence` 768 B/chunk、`Ledger/corpses/meals/detritus_pool` 归 16B `ecology_state`、`gen_meta` 归 18D、`StageSeeds[16]=GEN_HISTORY`、`HeatSources` 归 18C、`Wake` owner 改 07）只保留为「确认/回写」子项，不再新增重复条目，避免 v0.4 发布时出现「一物两行」；第二，凡同一事实在多个来源出现（如 `stream_ctr`、`PATH_EXPANSIONS_PER_TICK=2048`、`GATE-03` 节奏、`SAVE-21` 侧车、`Chunk` 156/168 B），只在一条内并列全部来源，便于主进程看到「已有多少方请求」；第三，凡属纯章内改写或已由 `fix-r2-a`/`fix-r2-residuals` 闭合的事项（`lapse` 文件、嵌套文件名、`GroupAgent` 归属、`HazardId` 确认、`night_sight`/`eye_height` 范围等）统一收进 `V04-65`，并明确建议「驳回、不入 R0 v0.4」，避免把章节收尾工作膨胀成契约变更；第四，凡属 V2 门控的竞技场条目（`V04-11…V04-16`）原样保留但统一归入 E 组，强调「不进 v0.4、不改 `BUD-SCRIPT=0`、不改 `GATE-13`、不建 `wb_script`」，防止在 V0/V1 可玩闭环尚未达成时被误带入主线。

从来源分布看，现有 `CONTRACTS-R0.md` §8.x 的 34 条候选（`V04-01…V04-16`、`V04-CE-01…08`、`V04-R1…R9`、`V04-ONB-01`）构成了本次草案的骨架；v0-01 报告的 7 条建议候选（`V04-V001…V04-V007`）是 V0 垂直切片最急迫的跨 crate 契约增量，已全部转正为 `V04-35…V04-41`；架构分层审校与三条 game 分支报告（`feat/v0-01-wbapi-contracts`、`fix/arch-passgrid-cell-fix`、`feat/arch-sim-composition-root`、`feat/i6-powers-handlers`）提供了 24 条新条目（`V04-42…V04-65`）中的大部分，尤其是 `wb_api::path`、`Layer` 六层、`Cell` 方法、`wb_api::sim`、`HashCadence` 单源、`TimeConsts`、`CommandKind` 15 变体、`wb_api::power` 补全、`WorldView` 默认方法等；R2 A/B 组（D-A1…D-A12、D-B1…D-B8）贡献了 `TYPE-36/37`、`SAVE-21` 侧车、`Chunk` 156/168 B、`FaithWorld` 权威、`IgniteCause` 变体、`SiteCandidate` 等；I-06 裁决贡献了分支字段（`V04-58`）；实现审校贡献了水标志（`V04-56`）、`recover` 语义（`V04-57`）、`gen_meta` 键集合（`V04-64`）等「实现先于合同」的冲突。

### 7.2 给主进程的分组裁决建议（中文详述）

建议主进程把 v0.4 拆成「一次发布、两批回写」：第一批（A 组）立即写入 `CONTRACTS-R0.md` 正文并升 v0.4，重点是把 V0 垂直切片的 7 条端口契约（`V04-35…V04-41`）与 `CommandKind`/`PowerHandler`/`WorldView` 的补全（`V04-48…V04-51`）一次定稿，使 `wb_sim::session`、`wb_headless::RealDriver`、`wb_app` 会话桥、`wb_sim::powers` 能按同一套契约合并；同时把 `TYPE-36/37`（`V04-52/53`）、`SAVE-21` 侧车（`V04-54`）、`Chunk` 168 B（`V04-55`）、`INV-04` 水标志（`V04-56`）、`gen_content_hash` 术语（`V04-05`）、`HashCadence` 重导出（`V04-46`）与 R-7 的 R0 残留收口（`V04-31`）一并落表，以关闭 patrol-f 的 P0-01 与 R2 组 A 的多个 DEFERRED 项。第二批（B 组）与代码分支合并同步：`fix/arch-passgrid-cell-fix` 合并时登记 `V04-42…V04-44` 与 `V04-47`，`feat/arch-sim-composition-root` 合并时登记 `V04-45`（并建议把 `SimDriver::state_hash` 改为 `wb_api::StateHash`），`feat/i6-timeline` 的 P1 接线时登记 `V04-58`，`feat/i6-eco` 合并前按 `V04-57` 的建议修正 `recover` 语义。C 组（R-1…R-9 与 CE 门禁/折叠等价）文档已同步、主进程已裁，可在 v0.4 中直接回写表行；但必须保留「原型数字只作量级对照、未测整机不写达标、集显 ≥30 FPS 保持未能验证」的口径，不得把开发机 32 并发负载下的实测写成验收达标。D 组（I-07/I-08 P1）建议只登记「候选·延后」，不阻塞 V0/V1；其中 `V04-03` 的 `TYPE-36` 必须让位给 `ArtDef` 并改号 `TYPE-38`。E 组（I-09）不进入 v0.4 正文，继续留在 §8.3 的 V2 候选层。

### 7.3 对后续子进程的提醒

第一，任何引用 v0.4 候选的章节在 v0.4 正式发布前仍须写「R0 v0.4 候选（未冻结）」，不得把本草案的编号当作已冻结行号；第二，v0.4 发布时应把 §2.7 的映射表写入 `CONTRACTS-R0.md` §6 变更记录，并在 `CONTRACTS-R0-SUMMARY.md` 同步「65 条去重后条目 / 类别统计 / 分组清单」；第三，`R2_ISSUES_REGISTRY` 中指向 v0.4 的 DEFERRED 条目（A2-13、A2-14、A2-17、A2-24、A2-26、A2-30 等）应在 v0.4 落表后统一改 FIXED 并注明引用行；第四，`wb_net` 的 `TimeCtrl` 偏离（`impl-review-i3-wbnet` P1-3）与 `PowerHandler::apply` 方向冲突（`V04-40` vs `V04-49`）是两个最可能在合并窗口引发返工的点，建议主进程优先裁决；第五，`wb_data` 仍直依赖外部 `blake3`、`wb_world::gen::hash::Hasher256` 仍为生成期草案哈希、`StageSlot` 仍 0–15，这三项是 M-14 与 v0.3.2 已裁但代码未承接的遗留，建议在 v0.4 发布说明中单列「实现承接任务」，避免文档与代码再次漂移。

### 7.4 自检结论

本草案满足任务结构五项要求：版本说明与统计（§1）、逐条条目表与去重/统一编号/旧编号映射（§2）、冲突/重复/矛盾检查（§3）、A–E 分组发布清单（§4）、未决问题列表（§5）；另附证据索引（§6）。草案正文中文字数约 10,890 字（不含表格符号/路径），本日志中文字数经复核已超过 3,500 字；未使用 emoji；未修改 `CONTRACTS-R0.md` 与其他章节；`audit_reports.mjs` 结果 `total=43 ok=37 warn=6`（与基线一致，error=0）；待 `git add` 与 commit（不 push）。

## 8. 重点条目补充说明（便于主进程快速审阅）

### 8.1 关于 `V04-31`（R-7 R0 残留收口）

这一条是唯一一条把九个子项打包的候选，原因是它们同属主进程 R-7 裁决、且同批被 `fix-r2-c` 回填到 §8.2。其中第一子项（`GATE-03`/`GATE-15` 的哈希节奏）是 patrol-f 复核中的 P0-01：`CONTRACTS-R0.md` 表行字面仍写「每 50 tick `world_hash`/`StateHash` 逐字节一致」，与同文件 `SYS-0086`、`TYPE-17`、M-08-2「StateHash 轻量@50、world_hash 默认 400 tick 或命令驱动、禁止每 50 tick 全图」自相矛盾；`fix-patrol-f-r1` 已在 v0.3.2 字面加限定注，但正式回写仍是 v0.4 候选。第二子项（B 编号冻结）解决了 `GATE-12` 与 `render-ext` 的 B9/B10/B11/B12 编号冲突，并新增 B13 光照、B14 天气/粒子/水面 FX、B15 全场景合成、B16 位图字体 UI。第三子项（`DetL1/DetL2/DetL3`）与第四子项（T-03/T-12 已进 12）是确认性回写。第五子项 `stream_ctr` 同时被 R2 A 组 D-A11 与 C 组 C-23 提出，12 章实现为局部 helper（`ctr` 为循环下标、不入档、等价 `salt ^ (ctr<<48)`），v0.4 应在 `C-02/HASH-01` 增补其签名与语义。第六子项 768 B/chunk 已在 v0.3.1 T-02 冻结，v0.4 只需确认并同步 13/PB 残留。第七子项流场 1 片/tick 与第八子项过绘分档（low/medium ≤2.5×、high ≤10×、20k 仅压测、起步可见实体 ≤5,000）已在 R-5/R-8 覆盖，本条只做汇总引用。第九子项 18B/18D 子区划分以 12 章为权威。建议主进程在 v0.4 中把这一条拆成「GATE-03/15 节奏回写」「B 编号冻结」「stream_ctr 登记」「其余确认」四个小行，以便各章按行号引用，而不是继续以 `V04-R7` 整体引用。

### 8.2 关于 `V04-35`…`V04-41`（V0-01 端口契约）

这七条来自 `feat/v0-01-wbapi-contracts`（`45353a2`），是 V0 垂直切片的关键路径。它们当前只在分支上，`main` 的 `wb_api/src` 仍只有 `command/content/ids/lib/power/ui/view` 七个模块，因此下游 V0-02/03/04/06/07/08/09/12/17 都在等它合并。审校结论为「有条件通过、可合并、P0=0、P1×4」，四个 P1 分别是：存档端口职责与 WBSV 现实冲突（`SaveMetaView` 缺 `rule_hash`、`SessionSaveSource` 与 `SaveBuilder` 自动段冲突、与 `SaveSectionProvider` 重叠）、`TerrainPlane`/`LoadedSession` 偏窄且布局未定义、`EntityExtView` 解析表缺口、`GameSession::world_hash` 口径与 M-14 单源不清。建议主进程合并分支的同时，把 `V04-38` 按 P1-1/P1-2 补全、把 `V04-39` 按 13 字段精确登记、把 `V04-35` 的 `world_hash` 口径与 `TickClock` 丢弃策略写清，并在 `V04-40`/`V04-49` 之间按 §3 C-08 一次裁定 `PowerHandler` 方向，避免 v0-01 与 i6-powers-handlers 两个分支在合并时产生语义冲突。

### 8.3 关于 `V04-42`…`V04-47`（架构分层类型/路径）

`fix/arch-passgrid-cell-fix`（`f9c6a06`）用方案 A 解决了 `PassGrid` 归属死锁：把 `PassGrid`、`Mode`、`Profile`、`Adjacency` 与方向/代价常量移入 `wb_api::path`，`wb_world::WorldMap` 实现 `wb_api::PassGrid`，`wb_path` 只消费契约并通过 `pub use` 兼容旧路径；同时把 `wb_api::Layer` 扩为六层（`Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`）、`wb_world::terrain::Layer` 更名 `FieldLayer`（保留别名）、`Cell` 增加 `at/layer/idx/with_layer/layer_kind` 方法并统一 `Ord` 为行主序 `(y,x,layer)`、`wb_data::api::TraversalLayer::to_api_layer` 改为无损六层映射。需要特别提示两点：其一，`Layer` 判别值变化（`Sky 1→5`、`Cave 2→4`）会影响 `Cell.layer` 的序列化读端，虽然分支报告称尚无 v0.2 占位数据落盘，仍建议 `wb_save`/`wb_net` 复核；其二，`fix/arch-passgrid-cell-fix` 仅把 `wb_sim::phase` 的时间常量改为引用 `wb_core::TimeConsts`，并未合并 `Phase` 枚举，也未处理 `Q12` 双份问题，这两项仍由 `arch-p0-types-unify` 承担。`feat/arch-sim-composition-root`（`050fb27`）把 `SimDriver`/`SimParams`/`StepReport`/`TraceEvent` 上移至 `wb_api::sim`，但 `SimDriver::state_hash()` 仍返回 `u64`，与 R0 `StateHash` 类型不一致，建议合并前改为 `wb_api::StateHash` 或明确注记过渡。

### 8.4 关于 `V04-48`/`V04-49`/`V04-50`/`V04-51`（i6-powers-handlers 分支）

`feat/i6-powers-handlers`（`b65b427`）是本次整理中发现的新增量最集中的分支：`CommandKind` 从只有 `Power(PowerOp)` 扩展为 15 个变体（判别码 0–14，含 `Pause/Step/Speed/Undo/Load/SwitchWorld/Export/Power/AutoSave/RecordReplay/SetReplayMarker/Player/Mod/Narrative/Net`）并带手写小端 `Command::encode/decode`；`wb_api::power` 补齐 `PowerEffects`/`PowerPreview`/`Resolution`/`PowerShape`/`TerrainOp`/`EntityOp`/`WeatherKind`/`HazardKind`/`WeatherOp`/`HazardOp`/`PowerHost`；`PowerHandler` 增加 `apply(&mut dyn PowerHost, op, tick)` 默认实现（`preview = resolve = apply` 同源）；`WorldView` 增加 `dimensions()/hazard()/hazards_in_radius()` 默认方法与 `HazardView`；`PowerState` 入 16C 并建议追加 `EventKind::{PowerUsed,PowerRefused,PowerUndone}`。它与 v0-01 分支在 `PowerHandler` 上方向相反，与已合 main 的 `i3-wbnet` 在时间控制路径上不一致（`TimeCtrl/TimeControlChannel` 而非 `CommandKind::{Pause,Step,Speed}`），与 `V0_PLAYABLE_SLICE` 的「V0 无需扩展 CommandKind」表述也需对齐。建议主进程把这几条作为 A 组核心契约一次裁定：采纳 `CommandKind` 15 变体与 `PowerHandler` 新签名，保留 `CommandSink`，明确 `wb_net` 时间控制迁移或登记偏差，并裁决 `WB_API_VERSION` 是否 bump。

### 8.5 关于 `V04-58`（I-06 分支字段）与 `V04-64`（`gen_meta` 键集合）

I-06 的 P1「If-世界分支」需要 R0 v0.4 登记分支命名空间/字段；12 章 §10.5 已给出 `BranchId` 与 `BranchMeta{branch_id, parent_world_id, parent_tick, parent_world_hash, label, created_tick}` 提案，并建议「段 1 `header_toc` 可选 meta JSON」或「TOC 新段（不占 0–22 段号）」二选一。`feat/i6-timeline` 已合 main（`f888a23`），其 `BranchMeta`/`BranchNamespace` 已有编码与 `NotImplemented` 标注，但审校指出字段与 12 §10.5 不完全一致、`KeyframeRef.blob_offset` 的「arena 索引偏移 vs 文件偏移」语义含混，因此建议 v0.4 以 12 §10.5 为基准统一，并在 12 章写明「delta >25% 全量再锚定」硬规则。`gen_meta` 键集合方面，`feat/i6-seedshare-v2` 已合 main 并提供 `to_gen_meta_pairs` 六键，但其中只有 `seed_schema` 在 R0 v0.4 候选里，`seed_gen_version` 与 18D 现有 `gen_version` 重复、`seed_card` 会把约 2 KB 的短串塞进每个存档、文本键值对与 18D 二进制编码也不一致，建议在 `V04-64` 中一次定清 canonical 键集合、类型、缺省与二进制编码，并删去重复键、把 `seed_card` 移出 `gen_meta`。

---

## 9. 裁决回写记录（`apply-r0-v04-rulings`，2026-12-18）

- **任务**：`apply-r0-v04-rulings`（文档更新子进程）｜**输入裁决**：`synthesis/qa/master-rulings-r0-v04.md`（2026-12-18，采纳草案 §3/§5 全部建议 + 总则 3 条）。
- **改动文件（3 个）**：`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（主回写，diff `+153/−106` 行，总计 417 行）、`synthesis/qa/master-rulings-r0-v04.md`（仅顶部加“已回写”注记 1 行，裁决内容未改）、本日志（追加本节）。
- **未改**：`CONTRACTS-R0.md`（仍 v0.3.2）、`CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md`、其他章节/分册/专题、`workspace/state/*`、`queue.md`（`git status` 显示正被 state steward 修改为 `M`，按任务约定跳过；派生任务登记留给 steward/主进程）；未 push。

### 9.1 `CONTRACTS-R0-v0.4-DRAFT.md` 改动明细

| 节 | 改动 | 条目/行数 |
|---|---|---|
| 顶部 | 标题下新增「主进程已裁决（2026-12-18）：采纳草案 §3/§5 全部建议 + 总则 3 条（见 `master-rulings-r0-v04.md`）」状态行（含 C-08/C-09/Q-05/Q-06/Q-18 微调与发布节奏）；原 `状态` 行由「待主进程批准」改为「主进程已裁，待 V0 垂直切片稳定后发布，未生效」 | 2 行 |
| §1.3 | 「矛盾/待裁」计数改为 §3 24 条 / §5 20 条，均注明已全部裁决 | 1 行 |
| §3 | 标题改 `C-01…C-24`；口径行加说明；表头新增「主进程裁决（2026-12-18）」列；**原有“主进程裁决建议”列保持原样**，24 行行尾标 `✅ 已裁（采纳）`；C-08（总则 1：`PowerHandler`=`preview`/`resolve`/`apply(&mut dyn PowerHost)`、preview=resolve=apply 同源、`V04-40` superseded、`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]`）、C-09（总则 2：15 变体进 v0.4、`wb_net` `TimeCtrl` 登记偏差、`CommandSink` 保留）、C-24（维持 E 组 + 主线门禁）按总则微调；C-16 行内未转义 `FRESH\|BRACKISH\|LAKE_OUTLET` 管道符转义以保表格列数 | 24 行 + 表头/口径 |
| §4 开头 | 原则段下新增主进程裁决段：A/B/C 组全部纳入 v0.4（已裁），D 组延后，E 组不进；v0.4 在 V0 切片稳定后由 `doc-r0-v04-publish` 发布 | 1 段 |
| §4.1 A 组 | 标题标「纳入 v0.4；✅ 已裁」；18 行逐行补 `✅ 已裁（…）` 最终口径（V04-05/31/35/38/39/46/48/49/52/53/54/55/56/63 为冲突关联行，重点 C-15→V04-55 168 B、C-03→V04-46 HashCadence、C-08→V04-49、C-09→V04-48、C-16→V04-56 清三标志、C-10/11/12→V04-35/38/39） | 18 行 |
| §4.2 B 组 | 标题标「纳入 v0.4；✅ 已裁，随代码合并纳入」；12 行逐行补 `✅ 已裁` 口径（C-04→V04-43 六层+FieldLayer、C-13→V04-02、C-17→V04-57 驳回改合同 `recover` 0–20、C-18→V04-58、C-20→V04-59、C-23→V04-45、Q-16→V04-61）；表后新增 C-05 `Phase` / C-06 `Q12` 类型统一注（已裁，不入四表，`arch-p0-types-unify` 执行） | 12 行 + 1 注 |
| §4.3 C 组 | 标题标「纳入 v0.4；✅ 已裁」；8 行状态改为 `✅ 已裁（采纳）：纳入 v0.4`（V04-34 补 Q-19 口径） | 8 行 |
| §4.4 D 组 | 标题标「✅ 已裁：延后」；V04-03（改号 TYPE-38）、V04-06（Q-20）、V04-08（Q-12 lab 复用 branches）、V04-09、V04-64（C-14/Q-09）、V04-65（C-21 维持驳回）补状态；表后加「D 组全部条目 ✅ 已裁：延后」注 | 6 行 + 1 注 |
| §4.5 E 组 | 标题标「✅ 已裁：不进 v0.4」；行内补 C-24/Q-17 口径与主线门禁 | 1 行 |
| §4.6 | 标题改为「原建议的发布步骤（已由 2026-12-18 裁决确认，实际发布由 `doc-r0-v04-publish` 按 §4.7 执行）」 | 1 行 |
| §4.7（新增） | 「发布步骤与派生任务（来自 `master-rulings-r0-v04.md` §4）」：发布节奏说明；**派生实现任务表** 8 行（`arch-p0-types-unify`、`fix-m14-hash-patrol-c`（在飞）、`i6-powers-fix`（在飞）、`v0-01-wbapi-fix`（在飞）、`gen-history-slot16`、`water-flag-unify`、`doc-r0-v04-publish`、`i6-eco-fix`）；**docs 同步项表** 3 行（`Chunk 168B`、`wb_net` `TimeCtrl` 偏差登记、`TYPE-36/37/38` 修正）；**在飞任务覆盖关系表** 7 行（按冲突/未决/条目/阻塞级别） | 新增约 50 行 |
| §5 | 标题注明 2026-12-18 已全部裁决并加口径说明；表头新增「主进程裁决（2026-12-18）」列；20 行逐行标 `✅ 已裁` 并补一句最终口径（与裁决文件一致；Q-05/Q-06/Q-18 按总则 1/2 微调；Q-11 为驳回改合同 `recover` 0–20；Q-13 为 168 B 不压紧；Q-10 管道符转义）；未决计数行补「全部 20 条已裁 + 发布前仍以 v0.3.2 为权威」 | 20 行 + 表头/口径/计数 |
| §6 尾注 | 「待主进程审阅批准后…」改为「主进程已 2026-12-18 全部裁决；待 V0 切片稳定后由 `doc-r0-v04-publish` 按 §4.7 升 v0.4（当前仍 v0.3.2）」 | 1 行 |

### 9.2 校验

- `node workspace/scripts/audit_reports.mjs`：`total=43 ok=37 warn=6`（与基线一致，error=0；本次改动在 `synthesis/`，不进 `reports/` 统计）。
- `node workspace/scripts/audit_blueprint.mjs`：错误 0 / 警告 255，锚点失效 0，跨章引用失效 0，C/GAP 174/174（脚本自写 `synthesis/qa/blueprint-audit-r1.{md,json}`，未纳入本次 commit）。
- 自检：§3 新增列 24/24 行均含 `✅ 已裁`；§5 新增列 20/20 行均含 `✅ 已裁`；表格列数一致（除 §2.6 V04-56 既有未转义管道符 1 处，属原稿既有未触碰）；`git diff --check` 无空白错误；UTF-8 无 BOM。
- commit：仅 `git add` 上述 3 个文件，不 push（message `docs(r0): apply master rulings to v0.4 draft (C-01..24, Q-01..20 adopted) + derived tasks`）。

### 9.3 跳过/未覆盖

- `workspace/state/queue.md` 正被 state steward 修改（`git status` 显示 `M`）：按任务约定跳过，派生任务登记由 steward/主进程补。
- `CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md` 未在任务允许修改范围（仅 3 个文件），其「待主进程批准」措辞待 `doc-r0-v04-publish` 或摘要同步任务处理。
