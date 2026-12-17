# R0 冻结契约 v0.4 候选增量汇总草案（CONTRACTS-R0-v0.4-DRAFT）

> **主进程已裁决（2026-12-18）：采纳草案 §3/§5 全部建议 + 总则 3 条（见 `synthesis/qa/master-rulings-r0-v04.md`）**：C-01…C-24 / Q-01…Q-20 全部已裁（C-08/C-09/Q-05/Q-06/Q-18 按总则 1/2 微调：`PowerHandler` = `preview`/`resolve`/`apply(&mut dyn PowerHost)`、`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]`、`wb_net` `TimeCtrl` 允许登记偏差）；v0.4 在 V0 垂直切片合并稳定后由 `doc-r0-v04-publish` 一次性发布（§4.7），当前权威仍 v0.3.2。
> **状态**：**v0.4-draft（主进程已裁，待 V0 垂直切片稳定后发布，未生效）**｜**日期**：2026-12-18｜**现行权威**：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.2**（本草案不修改其任何已冻结行号/编号/数值；`CONTRACTS-R0.md` 当前正被并发编辑，故未向其追加指向本草案的引用行，见 `synthesis/qa/r0-v04-draft-log.md`）。
> **性质**：把散落在 `CONTRACTS-R0.md` §8.x、IDEAS 裁决（I-06/I-07/I-08/I-09）、主进程裁决（M-08-2/M-09/M-10/M-13/M-14、R-1…R-9）、R2 审校修复（组 A/B/C/D/E）、实现审校（v0-01、i6-* 等）、架构分层审校与 game 分支报告中的 **R0 v0.4 候选增量**汇总、去重、查冲突、分组，供主进程一次审阅裁决。**本草案不是契约**；未获主进程批准并走 `CONTRACTS-R0.md` §5.3 变更流程前，各章只能按「R0 v0.4 候选（未冻结）」引用。
> **落地状态快照**：docs 仓 `main`（2026-12-18，工作树有并发改动）；game 仓 `main` = `53b5d43`（**历史快照；2026-12-18 深夜已至 `9a12f0e`：新增 `v0-01-wbapi-contracts` `b0eeaf6`、M-14 收口 `9a12f0e` 等；现行以 `git log -1 main` 为准**；已合 arch-sim-composition-root / v0-slice-scenarios / m1-gen-spinup-preview / i5-atlas / i3-wbnet / content-batch2 / i6-wx / pipeline-roundtrip / seedshare-v2 / timeline / i1-wbhash 等）；分支只读核对：`feat/v0-01-wbapi-contracts`（`45353a2`）、`fix/arch-passgrid-cell-fix`（`f9c6a06`）、`feat/arch-sim-composition-root`（`050fb27`）、`feat/i6-powers-handlers`（`b65b427`）、`feat/v0-03-save-roundtrip` / `feat/v0-04-content-bundle` / `feat/v0-17-chronicle-feed`（基于 v0-01，工作树未提交 WIP）、`feat/v0-05-session-bootstrap`（`4efbb70`）等。所有「已落地」仅指代码已在某分支/主干，**不代表已通过 R0 登记或审校合并**。
> **D45 裁决后补注（2026-12-18，fix-patrol-f-r2；docs-chunk168-sync 更新）**：`CONTRACTS-R0.md` §8.5 新增 `V04-CRATE-01`（D44 `wb_app` 依赖白名单）未纳入本草案 65 条 → v0.4 发布合并计数 **66**；`C-15/Q-13`（`V04-55`）**D45 已裁 `Chunk` 168 B/块（v0.4 生效；旧 156 B 名义、旧实测 152 B 均为名义值）**，02/03/13/PB/卷册已同步 168 B 并换算 512²/1024²/2048² 元数据（42/168/672 KiB），不再待裁；代码侧对齐与 `doc-r0-v04-publish` 发布登记继续由实现/发布任务承接。

---

## 1. 版本说明与变更摘要统计

### 1.1 来源清单（只读输入）

| 来源 | 文件 | 贡献（去重前条目/事实数） |
|---|---|---:|
| R0 现有 §8 v0.4 候选（I-07/I-08） | `CONTRACTS-R0.md` §8 `V04-01…V04-10` | 10 |
| R0 现有 §8.1 CE 回填 | `CONTRACTS-R0.md` §8.1 `V04-CE-01…V04-CE-08`；`synthesis/blueprint/ext-research-civ-evolution-sim.md` §6.2/§7.6 | 8 |
| R0 现有 §8.2 R2 C 组裁决 | `CONTRACTS-R0.md` §8.2 `V04-R1…V04-R9`；`synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9） | 9（含子项约 40） |
| R0 现有 §8.3 I-09 竞技场 | `CONTRACTS-R0.md` §8.3 `V04-11…V04-16`；`synthesis/ideas/I-09-arena-programming/verdict.md` | 6 |
| R0 现有 §8.4 ONB/FHE 验收 | `CONTRACTS-R0.md` §8.4 `V04-ONB-01`；`FHE_ONBOARDING_SPEC.md` §0.0/§4/§6；`CONTENT_ONBOARDING_TUTORIAL.md` §9 | 1 |
| V0-01 `wb_api` 契约增量 | `game-worktrees/v0-01-wbapi-contracts/docs/V0_01_WBAPI_CONTRACTS_REPORT.md` §3 `V04-V001…V04-V007`；`synthesis/qa/v0-01-wbapi-contracts.md` | 7 |
| 架构分层审校与指南 | `synthesis/qa/arch-layering-u38.md`（P0-1…P0-6、§2.1/§2.2/§6）；`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md` §1 | 10 |
| 分支报告（只读） | `feat/arch-sim-composition-root:docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`；`fix/arch-passgrid-cell-fix:docs/ARCH_PASSGRID_CELL_FIX_REPORT.md` §6；`feat/i6-powers-handlers:docs/I6_POWERS_HANDLERS_REPORT.md` §2/§9 | 12 |
| R2 A 组（契约/接口） | `synthesis/qa/r2-group-a-contracts.md` §6 D-A1…D-A12、A2-01…A2-30；`synthesis/qa/fix-r2-a` 相关日志（含在 `R2_ISSUES_REGISTRY.md` §11） | 12（D-A 项） |
| R2 B 组（流程/数据流） | `synthesis/qa/r2-group-b-flow.md` D-B1…D-B8、B-17/B-18 | 8 |
| R2 C 组（性能） | `synthesis/qa/r2-group-c-perf.md` C-01…C-24；`fix-r2-c-log.md` | 9（R-1…R-9 同源） |
| R2 D/E 组 | `fix-r2-d-log.md`；`fix-r2-e-log.md`；`fix-r2-residuals-log.md`；`r2-group-e-impl-readiness.md` E2-01…E2-28 | 3 |
| 巡检 F 线 | `synthesis/qa/patrol-f-consistency-r1.md` P0-01/P1-02/P1-15/P2-07；`fix-patrol-f-r1-log.md` | 4（多与 R-7/§8 重复） |
| 巡检 B/C/D/E/G 线 | `patrol-b-api-interfaces-r1.md`、`patrol-c-code-quality-r1.md`、`patrol-d-stability-r1.md`、`patrol-e-tests-gates-r1.md`、`patrol-g-requirements-r1.md` | 0 新增（契约候选均指向 R0 v0.4 待办或已入上列） |
| IDEAS 裁决 | I-06 verdict P1（`synthesis/ideas/I-06-world-time-machine/verdict.md`）；I-07/I-08/I-09 verdict；I-04/I-05 verdict 明确「无需 R0 v0.4」 | 1（I-06 分支字段） |
| 实现审校 | `impl-review-v0-01-wbapi-contracts.md`、`impl-review-i6-eco.md`、`impl-review-i6-pipeline-roundtrip.md`、`impl-review-i3-wbnet.md`、`impl-review-i6-timeline.md`、`impl-review-i6-seedshare-v2.md`、`impl-review-i6-realdriver.md`、`impl-review-i5-atlas.md` | 8 |
| 合并报告/状态 | `synthesis/ops/merge-i1-wbhash-2026-12-17.md`、`merge-i3-wbnet-2026-12-17.md`、`game_merge_status.md` | 2（与 M-14/CommandKind 同源） |
| INBOX | `synthesis/blueprint/INBOX.md`（R0 v0.4 请求条目约 12 条，多与上列重复） | 12（去重后新增约 4） |

**原始候选条目/事实计数（去重前）**：约 **96** 条（按来源表行/报告条目/裁决子项计；含重复与同一事实多来源）。**去重合并后**：**65 条**（`V04-01…V04-65`；其中保留既有编号 16 条 `V04-01…V04-16`、续号 49 条 `V04-17…V04-65`；旧族编号映射见 §2.2）。

### 1.2 类别统计（去重后 65 条，按主类别）

| 类别 | 条数 | 编号 |
|---|---:|---|
| 类型 | 14 | `V04-03`、`V04-12`、`V04-22`、`V04-23`、`V04-43`、`V04-44`、`V04-46`、`V04-47`、`V04-48`、`V04-51`、`V04-52`、`V04-53`、`V04-59`、`V04-60` |
| 接口 | 11 | `V04-11`、`V04-35`、`V04-36`、`V04-37`、`V04-38`、`V04-39`、`V04-40`、`V04-42`、`V04-45`、`V04-49`、`V04-50` |
| 段位 | 11 | `V04-01`、`V04-02`、`V04-04`、`V04-07`、`V04-08`、`V04-09`、`V04-54`、`V04-58`、`V04-61`、`V04-62`、`V04-64` |
| 预算 | 8 | `V04-15`、`V04-25`、`V04-26`、`V04-27`、`V04-28`、`V04-29`、`V04-33`、`V04-55` |
| 验收 | 6 | `V04-17`、`V04-18`、`V04-30`、`V04-31`、`V04-32`、`V04-34` |
| 术语 | 4 | `V04-05`、`V04-13`、`V04-41`、`V04-63` |
| 其他 | 11 | `V04-06`、`V04-10`、`V04-14`、`V04-16`、`V04-19`、`V04-20`、`V04-21`、`V04-24`、`V04-56`、`V04-57`、`V04-65` |
| **合计** | **65** | — |

### 1.3 来源裁决/编号计数

- **主进程裁决**：M-08-2（hash cadence）、M-09（T-02/T-03/T-04/T-05/T-11/T-12 等）、M-10（4096² 评估）、M-13（R2 批量）、M-14（哈希单源/18C/2b）——共 5 组；另引用 M-03/M-07/M-08-1/M-08-7/M-10-2 作边界说明。
- **R-1…R-9**：9 条（全部「主进程已裁决通过 · 待 v0.4 发布」）。
- **IDEAS 裁决**：I-06（P1 需 R0 v0.4 分支字段）、I-07（P1）、I-08（P1）、I-09（V2 候选·门控）；I-04/I-05 明确本轮不需要 R0 v0.4。
- **CE 扩展调研**：CE-01…CE-36 中 10 条（CE-01/02/03/07/08/15/16/26/27/34）映射到 8 条候选。
- **R2 审校编号**：A2-01…A2-30（30）、D-A1…D-A12（12）、D-B1…D-B8（8）、C-01…C-24（24）、E2-01…E2-28（28）；去重后进入本草案的 A 组 6 项、B 组 7 项、C 组 9 项（=R-1…R-9）、E 组 1 项。
- **实现审校**：8 份（v0-01、i6-eco、i6-pipeline-roundtrip、i3-wbnet、i6-timeline、i6-seedshare-v2、i6-realdriver、i5-atlas）。
- **既有候选编号**：`CONTRACTS-R0.md` §8.x 共 34 条（`V04-01…V04-16` 16 + `V04-CE-01…08` 8 + `V04-R1…R9` 9 + `V04-ONB-01` 1）；v0-01 报告建议 7 条（`V04-V001…V04-V007`）。
- **矛盾/待裁**：见 §3（24 条冲突/矛盾，主进程 2026-12-18 已全部裁决）与 §5（20 条未决问题，已全部裁决；`✅ 已裁` 列）。

### 1.4 编号与去重规则

1. **统一编号**：全部条目统一为 `V04-NN` 单一序列。既有 `V04-01…V04-16` 编号**原样保留**（不改语义、不改引用）；其余条目按来源族顺序续号：CE → `17…24`、R → `25…33`、ONB → `34`、V → `35…41`、其余新条目 → `42…65`。
2. **旧编号别名**：`V04-CE-xx`、`V04-Rx`、`V04-ONB-01`、`V04-Vxxx` 在 v0.4 正式发布前继续作为**别名**可引用；v0.4 发布时在 `CONTRACTS-R0.md` §6 变更记录给出映射表（见 §2.2）。未在 R0 登记过的来源编号（D-A*/D-B*/A2-*/E2-*/arch-*/passgrid/powers-handlers 等）映射见 §2.2 与各行「来源」列。
3. **去重合并**：同一事实多处出现只列一条，在「来源」列注明多来源；已有 R0 冻结项（如 `T-02` 768 B、`T-03`/`T-12` 子区、`StageSeeds[16]=GEN_HISTORY`、`HeatSources` 18C）只保留为「确认/回写」子项，不重复登记。
4. **状态列口径**：`已落地-main` = game `main` 已存在；`已落地-分支` = 仅在分支（注明分支/commit）；`部分` = 文档或部分代码已落；`未落地` = 仅候选/文档。**不将任何原型/开发机数字写成验收达标。**

---

## 2. 逐条条目表（去重合并后 65 条）

> 列说明：**类别** = 类型/接口/段位/预算/验收/术语/其他（主类别）；**内容** = 新增/修改的对象、字段、枚举值、段号、预算数值（精确文本）；**来源** = 文件 + 条目/裁决；**影响章节** = 需同步的章/表；**兼容性影响** = 存档/回放/API/测试金值；**落地** = game 代码现状；**建议** = 纳入 v0.4 / 延后 / 驳回（并注分组 A–E，见 §4）。

### 2.1 保留原编号条目（V04-01…V04-16）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-01` | 段位 | `gen_meta` 可选字段 `rule_pack_id` / `genesis_spec_hash` / `seed_schema`（入 `data_hash`；缺省 0/空，旧档兼容）；RulePack 开关进 `data_hash`、效果进 `world_hash`、运行中不可切换；键名/类型/缺省需一并登记（见 `V04-64`） | I-07 P1（WorldSeedDoc / RulePack / Genesis）；`impl-review-i6-seedshare-v2` P2-4 | `C-03/SAVE-18` 18D `gen_meta`（v0.3.1 T-12 子区）；03/12/24 | 存档：18D 可选字段，旧档缺省兼容；回放：RulePack 效果进 `world_hash`；API：无；金值：新规则包改变 `data_hash`/`world_hash` | 未落地（`to_gen_meta_pairs` 仅在分支/已合 `i6-seedshare-v2` 提供 `seed_schema` 等 6 键；18D `gen_meta` 未实现） | 纳入 v0.4（D 组，随 I-07 P1 延后实现） |
| `V04-02` | 段位 | 槽 16 `GEN_HISTORY`（与 `StageSeeds[16]` 对齐）；v0.4 仅确认语义并补 `genesis_spec_hash` 关联，不重复登记 | I-07 P1；`R0-DEC-24` / R2I-0175（v0.3.2 已登记）；`r2-group-b` D-B4 选项 A（与 03 `reject_attempt` 两套独立，分别入 `gen_meta`） | `C-02/STAGE` / §2.4 子种子槽；03 §4 | 存档：段 18D `gen_meta` 关联；回放：子种子派生固定；API：无；金值：槽 16 未实现前生成金值不变 | 部分：R0 v0.3.2 已登记；game `main` 未落地（`wb_world::gen::rng::StageSlot` 仍 0–15，patrol-f P1-15 / D2） | 纳入 v0.4（B 组确认 + 实现任务 D2） |
| `V04-03` | 类型 | `TYPE-36`：`WorldSeedDoc` 类型登记（`.wbseed`；纯类型归属待定：`wb_api` 或 `wb_data`）；**与 `V04-52`（D-A1 `TYPE-36 ArtDef`）撞号，见冲突 C-01** | I-07 P1 | `C-03/TYPE-*` 追加（现行至 `TYPE-35`） | 存档：`.wbseed` 为独立文档非存档段；回放：无；API：加性；金值：无 | 未落地 | 建议**改号为 `TYPE-38`**（若纳入 I-07 P1）；D 组延后 |
| `V04-04` | 段位 | 段 1 `header_toc` 可选 meta 增 `passport`（世界护照/名片：世界名/seed/`gen_version`/`data_hash`/`gen_content_hash`/`rule_pack_id`/创建纪元/父世界，只读派生，不新增权威状态） | I-07 P1（世界护照；与 I-06 P1 `parent_*` 谱系协同） | `C-03/SAVE-01` 可选 meta JSON | 存档：可选 meta，读端忽略未知键；回放：不入 `world_hash`；API：无；金值：无 | 未落地 | 纳入 v0.4（D 组，延后实现；`data_hash` 与 `gen_content_hash` 分列，见 C-02） |
| `V04-05` | 术语 | 术语 `gen_content_hash`：03 章 `WorldHeader.content_hash`（生成输出指纹）改名或加注，与段 4 `content_hash`（内容最终态哈希）消歧（Q-07-01）；现行保留字段名并加注；`Hasher256` 草案期不做硬拒绝（Q-07-02） | I-07（Q-07-01/02） | §0 / `C-03/SAVE-04` / 03 §1.2/§4.14 | 存档：不改段 4 字段；回放：无；API：无；金值：无（展示口径） | 部分：03 §1.2 已加注（`apply-ideas-verdicts-i07-i08`），字段名未改 | 纳入 v0.4（A 组术语，立即） |
| `V04-06` | 其他 | `wb_headless seed` 职责注记：输出/解析 SeedShare v2 参数卡 JSON 与 `WorldSeedDoc`；解析耗时纳入 perf-regress 观测 | I-07 P0/P1 | §5.2 引用映射（注记类，不改四表） | 存档：无；回放：无；API：CLI；金值：无 | 部分：`wb_headless seed` 已随 `i6-seedshare-v2` 合 main（`1a8754d`）；`seed show/check`、4 预设卡公开、perf-regress 接入仍 open | 纳入 v0.4（D 组注记；P0 收尾项不依赖 v0.4） |
| `V04-07` | 段位 | `gen_meta` 可选字段 `lab_profile_id`（实验档标识，闭集 `LabProfile` 参数：隔离岛/气候带/资源丰度/捕食压力档等） | I-08 P1（条件实验档） | `C-03/SAVE-18` 18D `gen_meta` + `wb_data` 内容表（闭集，非脚本） | 存档：18D 可选字段；回放：不得破坏主线确定性，EVO 默认关不动；API：无；金值：无（主线不变） | 未落地 | 纳入 v0.4（D 组，延后） |
| `V04-08` | 段位 | 实验档独立命名空间/存档槽约定（独立 `seq`/`epoch`；不复用主线 `world_hash`；候选方案：`saves/labs/<profile_id>/<lab_run_id>.wbsv` 或复用 I-06 P1 `saves/branches/` 命名空间，二选一待批） | I-08 P1（复用 I-06 P1 分支能力） | 12 章 §10.5 提案 + `C-03/SAVE-*`（不占 0–22 段号） | 存档：不占 0–22 段号、独立命名空间；回放：不合并跨命名空间锁步；API：无；金值：无 | 未落地 | 纳入 v0.4（D 组，与 `V04-58` 分支命名空间统一裁） |
| `V04-09` | 段位 | `lab_run` 存档类型待定：是否需独立 `lab_run` 存档类型/段（承载实验档参数、对照结果引用、种子与导出），或仅 `gen_meta` 标注 + 普通存档 | I-08 P1（Q-08-02） | `C-03/SAVE-*`（待定，二选一） | 存档：二选一；回放：无；API：无；金值：无 | 未落地 | 纳入 v0.4（D 组，待主进程二选一） |
| `V04-10` | 其他 | 内容版本化字段（`lab_profile_version`/`content_schema_version`，随 `WorldSeedDoc`/`LabProfile` 与内容包校验） | I-08 P1；I-07 P1 | `wb_data` schema（注记类，非四表） | 存档：无；回放：无；API：内容 schema；金值：无 | 未落地 | 纳入 v0.4（D 组注记；与 I-03 `schema_version` 对齐） |
| `V04-11` | 接口 | 独立 crate `wb_arena`（可选扩展 crate，保留/可选，**非 `wb_script`**）：依赖仅 `wb_core` + `wb_api` + `wb_data` + optional `wasmi`（feature 默认关）；`wb_sim`/`wb_world` 不依赖；`wb_app`/`wb_headless` 以 feature `arena` 注入（默认关）；门禁：`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL，`wb_arena` 出现 `wb_sim`/`wb_render`/`wb_save`/`wb_net` 即 FAIL；`#![forbid(unsafe_code)]` | I-09 verdict；`CONTRACTS-R0.md` §8.3 `V04-11` | `C-03/CRATE-06` 旁新增可选扩展 crate 条目；`C-03/CRATE-15`；02 §2.1/§9.3 | 存档：不触碰主线；回放：无；API：可选 crate（默认关）；金值：无 | 未落地（main 无 `wb_arena`；`wb_script` 保持保留不建） | 不纳入 v0.4（E 组 V2 门控·门控未过不启动） |
| `V04-12` | 类型 | 竞技场类型/命名空间：领域类型 `ArenaPack`/`ArenaScenario`/`RulesetDef`/`LevelDef` 与 `Arena IR`（`Program`/`Rule`/`Cond`/`Selector`/`ArenaOp`）留 `wb_arena::ir`/`wb_arena::types`（若需进 `wb_api` 如 `ArenaObservation`/`ArenaReplayHeader`，按「只做加法」登记 `TYPE-xx`）；独立容器 `.wbarena`/`replay.json`/`trace.jsonl` 与独立存档命名空间，**不占主线 0–22 段号、不入主线 `world_hash`、不写主线存档**；竞技场动作枚举在 `wb_arena` 内定义并映射 `IntentKind` 9 白名单子集（不改 `wb_api` 白名单） | I-09 verdict；§8.3 `V04-12` | `C-03/TYPE-*` 追加；`C-03/SAVE-*`（不占段号）；23 §4.7 | 存档：独立命名空间；回放：独立回放；API：只增；金值：无 | 未落地 | 不纳入 v0.4（E 组 V2 门控） |
| `V04-13` | 术语 | 新增 3 个哈希角色：**竞技场规则包**（`arena_ruleset`）、**竞技场脚本包**（`arena_pack`，数据 IR 包，非 wasm）、**竞技场回放**（`arena_replay`）——扩展 `content_hash` 角色表，复用 `wb_core::blake3`（M-14 单源）；回放 = `seed + ruleset + packs(content_hash) + 输入/动作日志 + 预算策略`（`ReplayHeader` 记录）；**不新增主线哈希源**，不进主线 `data_hash`/`world_hash` | I-09 verdict；§8.3 `V04-13` | `C-03/HASH-*` / `content_hash` 角色表；12 章 | 存档：仅 V2 候选层；回放：独立；API：无；金值：无 | 未落地 | 不纳入 v0.4（E 组 V2 门控） |
| `V04-14` | 其他 | 竞技场确定性语义：固定 tick、纯函数 + **计数式裁决**（非浮点博弈）；派生 RNG `derive_seed(arena_seed, ARENA, …)` 复用 `wb_core` rng/`derive_seed` 语义，不引入新随机源；双实例逐 tick 哈希一致、金样回放字节一致 | I-09 verdict；§8.3 `V04-14` | `C-02/HASH-01` 注；12 章 | 存档：无；回放：确定性；API：无；金值：仅 V2 | 未落地 | 不纳入 v0.4（E 组 V2 门控） |
| `V04-15` | 预算 | 独立预算键 `BUD-ARENA`（提议，只在 `wb_arena` 内生效，不进 13/23 主线预算表；`BUD-SCRIPT` 保持 0，`0.4 ms` 仅 P3 条件预留、不作竞技场预算）；候选门禁 `GATE-ARENA`（主线 crate 不依赖 `wb_arena`；主线每 tick 调用计数 == 0；不触碰主线存档文件） | I-09 verdict；§8.3 `V04-15` | `C-04/BUD-*`/`C-04/GATE-*` 追加（不改既有编号）；13/14/26 | 存档：无；回放：无；API：无；金值：无 | 未落地 | 不纳入 v0.4（E 组 V2 门控；不改 `BUD-SCRIPT=0`/`GATE-13`） |
| `V04-16` | 其他 | 竞技场内容包默认禁用/共享包治理：社区规则包/脚本包走闭集校验 + `content_hash` + 沙箱，新下载默认禁用、试跑后允许；P2 本地 ELO/关卡（8–10 关）/观战与离线解说（D-lite）为本地派生文件（不入档、不入 `world_hash`）；在线赛季/云排行/在线代理玩家**驳回** | I-09 verdict；§8.3 `V04-16` | `wb_data` schema（注记类，非四表）；23 §4.7；`GAME_DEV_REQUIREMENTS.md` F-192…F-196 | 存档：无；回放：无；API：无；金值：无 | 未落地 | 不纳入 v0.4（E 组 V2 门控） |

### 2.2 续号条目：CE 候选（V04-17…V04-24，原 `V04-CE-01…V04-CE-08`）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-17`（原 `V04-CE-01`） | 验收 | 守恒账本不变量门禁：人口/粮食/商品/国库/领土/贸易配对按 40/400 tick 开闭快照整数对账，所有 delta 带原因码；作为 L1 确定性门禁之外的**守恒门禁候选**（不改 `GATE-01…15` 既有编号，新增门禁编号待主进程分配；测试族 `CONSERVATION_*` 名待 26 登记） | CE-26；§8.1 | 14 §5.7 / 26 §2.2 / 08 §0.1 I2/I14 / 12 | 存档：无；回放：只读对账；API：无；金值：无 | 未落地（候选待裁） | 纳入 v0.4（C 组验收，待主进程裁决并分配门禁号） |
| `V04-18`（原 `V04-CE-02`） | 验收 | 进程隔离确定性评测 + 中途存档→读档续跑等价（`split_turn`）+ 每 50/400 tick 摘要比对：补入确定性测试族（与 `GATE-03`、`StateHash@50`/`world_hash@400` 对齐，不替代既有 D1–D11） | CE-27；§8.1 | 14 §5.2/§5.7、16 V 组、26 | 存档：读档续跑等价；回放：确定性；API：无；金值：无 | 未落地（候选待裁） | 纳入 v0.4（C 组验收，待裁） |
| `V04-19`（原 `V04-CE-03`） | 其他 | 周期折叠计数等价：`beats(tick,period,phase)` 语义（区间折叠计数 == 逐 tick 触发总和，不漏不重）用于 catch-up / 40 tick 折叠夹具；并登记「大步幅 ≠ 精确逐步」已知偏差（不得把 LOD 快进当精确回放）；不改 `FREQ_TABLE`/`SystemId` | CE-01；§8.1 | 08 §13.3、13 §4.3/§5.2、14 §5.7、26 | 存档：无；回放：快进不等价声明；API：无；金值：无 | 未落地（候选待裁） | 纳入 v0.4（C 组，待裁） |
| `V04-20`（原 `V04-CE-04`） | 其他 | 展示型编年史缓冲边界：展示/UI 缓冲（如每族 40 条/64 族）纯派生、不入档、不入 `world_hash`、读档可由权威账本重建（对 `C-03/SAVE-14/21` 与 `world_hash` 清单的边界注记） | CE-08；§8.1 | 08 §9.3、22 §3、`C-03/SAVE-14/21` 注 | 存档：不入档；回放：无；API：无；金值：无 | 未落地（注记类） | 纳入 v0.4（C 组注记） |
| `V04-21`（原 `V04-CE-05`） | 其他 | 科技表/内容表「声明顺序 = RNG 抽取顺序」：重排即 value-breaking，需重录金样（与 `C-02/HASH-01`、12 §2 一致） | CE-16；§8.1 | 08 §3、12 §2 | 存档：无；回放：顺序敏感；API：无；金值：重排需重录 | 未落地（注记类） | 纳入 v0.4（C 组注记） |
| `V04-22`（原 `V04-CE-06`） | 类型 | 政体/法律开关若首版纳入：`GovernmentKind`（`era_unlock/leader_count/default_tax_rate`）+ `LawKind` 政策位图存政权层（不新增热层每格字段）；政体转换保留法律/国库/税制（制度继承不变量）；需在 16A 字段表确认（Q-CE-01） | CE-02/03；§8.1 | `C-03/SAVE-16` 16A、08 §5.3 | 存档：16A 政权层；回放：无；API：无；金值：无 | 未落地（候选） | 纳入 v0.4（D 组延后，不阻塞 T3） |
| `V04-23`（原 `V04-CE-07`） | 类型 | 轻量数据对象候选：统治者特质派生（由个体 traits）/ `Claim` 声索 / `RoyalMarriage`；`TreatyKind` 五类 + `expires_tick` 与态度加成（与 08 §6 现有 `until` 语义对齐）；类型/字段编号待主进程分配 | CE-15/CE-07；§8.1 | 段 16A（`Realm`/`Treaty` 字段表）、08 §5.3/§5.6/§6 | 存档：16A；回放：无；API：无；金值：无 | 未落地（候选） | 纳入 v0.4（D 组延后） |
| `V04-24`（原 `V04-CE-08`） | 其他 | 精度档位 `PRECISION_PROFILE`：仅允许降展示/局部事件生成密度，**不得降事实账本**（22 事实层永不丢）；作为无头验收「口径档」可选 | CE-34；§8.1 | 13 §4、16 验收档、22 | 存档：无；回放：不降事实；API：无；金值：无 | 未落地（P2 候选） | 纳入 v0.4（C 组，P2 可选） |

### 2.3 续号条目：R2 C 组裁决（V04-25…V04-33，原 `V04-R1…V04-R9`；均「主进程已裁决通过 · 待 v0.4 发布」）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-25`（原 `V04-R1`） | 预算 | `ENV-02`：1024² 活跃元素上限 64k→**8k–12k/tick**，超出走 `elem_backlog` 确定性轮转（0.5–1.0 ms 量级；轮转顺序确定、可回放、有测试）；粗格 16k→**~6k**，或 `ENV-04` 放宽到 **0.25–0.30 ms**（二选一由 19/21 owner 取舍，取 ~6k 时给 backlog 轮转语义）；`STG-2B` 峰值保持 0.25/0.50 ms 不上调；`DEG-02` 同步 | R-1；EV-P41–P42；`r2-group-c` C-01/C-03；M-14④；E2-11；D-A6 O-13-13 | `C-04/ENV-02`、`C-04/ENV-04`、`C-04/DEG-02`；13/19/21 | 存档：`elem_backlog_cursor` 入段 10（已 v0.3.2）；回放：轮转顺序确定；API：无；金值：元素处理顺序变化可能影响 2b 金值（需重录） | 部分：文档已同步（13 §2.1/§2.4/§6.5、19/21、PB）；代码 main 未按 8k–12k 改（仍 16k/64k 口径，待 `i6-eco-fix`/elem 后续） | 纳入 v0.4（C 组预算，立即随 v0.4） |
| `V04-26`（原 `V04-R2`） | 预算 | `BUD-GEN`：1024² **1T ≤550 ms / 8T ≤250 ms**；512² ≤130/≤65 ms、2048² ≤2300/≤1000 ms（按实测 2.15–2.42× 同调，表见 03 §3.1）；`rehydro` 全图 ≤60→**≤250 ms**；8T 串行段优化（flood 桶队列、并行 erosion、sites 可选、write/hash 并行）列后续任务，完成前以 gap 记账；旧 ≤300/≤100 不达标；G1–G12 见 03 §3.1.1 | R-2；EV-P61–P64（实测 526.6/234.3 ms，1.76×/2.34×）；E2-10 | `C-04/BUD-GEN`；03 §3.1、R-WG、PERF_BUDGET、evidence-ledger | 存档：无；回放：无；API：无；金值：无 | 部分：文档已同步（03 §3.1.1、13 §2.2、PB GAP-P16）；代码未优化到预算（8T 并行/热点待任务） | 纳入 v0.4（C 组预算） |
| `V04-27`（原 `V04-R3`） | 预算 | 生态独立子预算（不塞 `STG-7` 0.30）：1024²/32 种 **ECOLOGY ≤0.35、VEG(+GRAZE) ≤0.25、CLIMATE/NPP ≤0.30 ms，合计 0.9–1.0 ms**；月度慢层（气候+NPP+PFT+汇总）按 tick 切片（40 tick 分 8 片，~0.6 ms/片）或后台 Job 提交，不得留 18–19 ms 尖峰；NPP **2.5–3 ms/季**；保留 LOD 降频 `ECOLOGY` 4→10/20 tick 作为超限降级（确定性、可回放）；`INTEGRATE` 默认关不动 | R-3；EV-P82–P84（1024² 外推 1.8–2.5 ms/tick 超 STG-7 6–8×） | `C-04/STG-7` 生态子项注 + `C-04/BUD-*` 生态行；13 §2.6 / 04 §12.4 | 存档：无；回放：LOD 降频确定；API：无；金值：无 | 部分：文档已同步（13 §2.1/§2.6、04 §8.3/§12.4、PB §3.4）；代码 `feat/i6-eco` 未合 main（工作树 WIP），慢层切片待实现 | 纳入 v0.4（C 组预算） |
| `V04-28`（原 `V04-R4`） | 预算 | 4u 子项配额：**效用 ≤0.06 + 规则 ≤0.08 + JobClaim ≤0.16 ms**（合计 ≤0.30 ms 对齐 4u 原预算），或按 `DEG-05` 对 JobClaim 门控（仅开放工单提交 + 聚落 16 tick 周期）；`rules_evaluated_per_tick` 守卫按规则表规模：**4096 条规则 ≤~1600 查询/tick**；05/06/07 已落地实测段；未测整机不写达标 | R-4；EV-P50–P55（规则 4096 条 367 µs 超 1.22×；JobClaim 156.9 µs） | `C-04/STG-4U`、`C-04/DEG-05`；13 §2.2/§2.7、05/06/07 | 存档：无；回放：无；API：无；金值：无 | 部分：文档已同步（13 §2.1/§2.2/§2.7、05/06/07）；代码未按配额改 | 纳入 v0.4（C 组预算） |
| `V04-29`（原 `V04-R5`） | 预算 | `ASTAR_SHORT_BUDGET` 384→**512**（512–768 取 512，以实测复核）；正式登记 **`PATH_EXPANSIONS_PER_TICK=2048`**、**`PATH_SLICES_PER_TICK=32`**；`FLOW_NODES_PER_TICK=4096` 保持 = 默认 **1 片/tick**；长距分流（>48 格）与 Portal 粗图保留；固定工作量 4096 扩展/tick 实测 1.522/1.900 ms 为超预算 gap，下一步以 2048/tick 实测为准；多来源：D-B6/D-A6/O-09-07（2048 入 `PATH-01`）、INBOX 994（512–768 短距续扩上限） | R-5；EV-P36–P40；`r2-group-b` D-B6；D-A6；E2-12 | `C-04/PATH-01`、`C-04/STG-4P`、`C-04/GATE-08`；09/13 | 存档：无；回放：固定工作量配额确定；API：无；金值：路径切片 64/128/256 哈希一致 `0xC1A260AA1F1F287A` | 部分：文档已同步（13 §2.1/§2.5/§6.3、09 参数表）；代码 `i3-wbpath` 已合 main 用 384→512→768→2048 续跑（768 注释待 v0.4 确认；`PATH_EXPANSIONS_PER_TICK=2048` 未进 R0 表行） | 纳入 v0.4（C 组预算，立即） |
| `V04-30`（原 `V04-R6`） | 验收 | 确认 `evidence-ledger.md` v1.3 + `PERF_BUDGET.md` v1.2 为 R2 现行引用源；**EV-P36–P87 映射**（path P36–40 / weather-elem P41–45 / save P46–49 / ai P50–55 / economy P56–60 / worldgen P61–64 / lod P65–67 / net P68–70 / artqa P71–73 / render-ext P74–78 / mini-sim P79–81 / ecosystem P82–84 / multiscale P85–87）；**`EV-P88+` 预留给 `wb_headless bench`/空闲机复测（GAP-P01/P18）**；13 §3.3 全原型索引表；27/17/00 索引补齐；多来源：D-A6 O-26-08、E2-18、evp-registration-log | R-6；`r2-group-c` C-07；`r2-group-e` E2-18 | §7.2（证据源指针）；`EV-P88+` 号段说明 | 存档：无；回放：无；API：无；金值：无（证据台账） | 部分：ledger v1.3 / PB v1.2 已落；占位替换与 13 §3.3 已落；`wb_headless bench` 真 driver 基线待产（GAP-P18） | 纳入 v0.4（C 组验收/台账确认） |
| `V04-31`（原 `V04-R7`） | 验收 | ① `C-04/GATE-03` 改为「每 50 tick **`StateHash`**；每 400 tick 或命令驱动 **`world_hash`**」（M-14 `HashCadence`，与 12/13 一致，禁止 50 tick 全图）；GATE-15 同步限定；② **B 编号冻结**：B1–B12 按 X-RA §9.4（B10 截图逐像素/跨 GPU 容差、B11 像素吸附、B12 纹理 ≤128 MiB、B9 UI 文本），render-ext 新 pass：**B13 光照、B14 天气/粒子/水面 FX、B15 全场景合成（含多后端 B8 场景）**，render-ext 位图字体 UI（原称 B9）因 B9 已占 → **B16**；③ 02/12/13 统一 `DetL1/DetL2/DetL3`（旧称 L1/L2/L3 仅别名）；④ T-03/T-12 已进 12（确认）；⑤ **`stream_ctr(seed, sys, entity, tick, salt, ctr: u16)`** 登记（ctr 为循环下标、不入档；等价 `salt ^ (ctr<<48)`；`C-02/HASH-01` 增补）；⑥ 96 B/chunk→**768 B/chunk**（R0 T-02；768 KiB@1024²；CSR starts 384 KiB；确认/回写）；⑦ 13 §2.5 流场 4 片/tick→**1 片/tick**；⑧ 13 §7 过绘分档：low/medium ≤2.5×、high（仅桌面独显）≤10×、20k 仅压测、起步可见实体 ≤5,000；⑨ 18B/18D 子区划分以 12 权威为准；多来源：patrol-f P0-01、C-15、D-A11/A2-24（stream_ctr）、A2-03（768 B）、T-04（过绘）、A2-05（DetL） | R-7；patrol-f P0-01；`fix-patrol-f-r1-log` D7；`r2-group-c` C-15/C-23；D-A11；A2-03/A2-05/A2-24；M-09 T-02/T-04；M-14 | `C-04/GATE-03`、`C-04/GATE-12`、`C-04/RENDER-04`、`C-02/HASH-01`、`C-04/MEM-05`、`C-04/PATH-01`；02/12/13/10/14/26/25/PB/ledger | 存档：`stream_ctr` 不入档；回放：GATE-03 口径变更影响确定性测试断言（StateHash@50/world_hash@400）；API：无；金值：B 编号/过绘不涉金值 | 部分：文档层已落（GATE-03/GATE-15 已在 v0.3.2 字面加限定注；14/16 章 O-14-11/O-16-14 已关闭/注记；PB v1.2 已 768 B）；R0 正式表行未改（仍 v0.3.2 冻结行）；`stream_ctr` 为 12 章局部 helper（main 已存在） | 纳入 v0.4（A 组核心勘误，立即回写正文并删临时注） |
| `V04-32`（原 `V04-R8`） | 验收 | 接受 14 容差三档 + **`(GPU, 后端, 驱动)` 三维基线目录**；`RENDER-04` 过绘分档写入 13 §7；**集显 ≥30 FPS 在 Intel/AMD 集显机实测（GAP-P02）前保持 `[未能验证]`**；10/11 采纳 EV-P74–P78；跨后端 FX 1.21% > 0.5% 按分阶段容差记录；不写集显达标；WARP 单列 | R-8；EV-P74–P78；`fix-r2-c-log`；`fix-r2-d-log` D-T04 | `C-04/RENDER-04`、`C-04/RENDER-05`（过绘条目）；13/14/10/11/25 | 存档：无；回放：无；API：无；金值：无（截图/渲染验收） | 部分：文档已同步（14 §7.2 分档、13 §7、10/11、25 §13.4）；集显实测仍 `[未能验证]` | 纳入 v0.4（C 组验收） |
| `V04-33`（原 `V04-R9`） | 预算 | 12/13 明确「8 MiB 上限以 **RLE+zstd（或 lz4）** 为前提」并排期实测（GAP-P13；RLE-only 实测 1024²/20k 全档 13.13 MiB=1.64×，EV-P48）；23 快照 lane 改按**字节预算/帧**（`net.snapshot_bytes_per_tick`）或独立流控，`net.snapshot_chunks_per_tick=2`（960 KiB/s）与 8 MiB 上限不相容须修正；复用 `wb_save` 字节省编码（RLE+zstd/lz4）；**NET-01 重连总时长：一阶段 20–30 s、优化目标 <10 s，实测前不写达标**；net-loopback 快照 8.3–13.7 s 冲突已披露 | R-9；EV-P47–P49、EV-P68–P70；`fix-r2-c-log` | `C-04/MEM-06`/`C-04/GATE-11`、`C-03/NET-01`、`C-03/SAVE-18`；12/13/23 | 存档：压缩前提（RLE+zstd/lz4）改变存档体积与金值；回放：无；API：无；金值：存档字节/哈希可能重录 | 部分：文档已同步（12 §6.3/§13、13 §1.3/§6.4、23、NET-01）；zstd 未实测，`wb_save` 编码待接 | 纳入 v0.4（C 组预算/验收） |

### 2.4 续号条目：ONB/FHE 验收（V04-34，原 `V04-ONB-01`）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-34`（原 `V04-ONB-01`） | 验收 | 登记首小时验收族 `FHE-T01…FHE-T20`（`FHE_ONBOARDING_SPEC.md` §4 定义）与 `ONB-T01…ONB-T22`（`CONTENT_ONBOARDING_TUTORIAL.md` §9 定义）为 14 §1.3 / 26 §2.2 并行登记族，不重号、不互相替代；V0/M9 验收子集以 `V0_PLAYABLE_SLICE.md` §6.2 #8 为第一权威 = `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`（`FHE-T04`=`ONB-T01`、`FHE-T05`=`ONB-T22`、`FHE-T16`=`ONB-T18`）；`FHE-T06/T13/T14/T17/T18/T19/T20` 与完整 12 步 `ONB-01…12`、50 条帮助、无障碍全套标 `[V1]`；全部 `[未运行]`；另附主进程 4 项 V0 口径（toast 同屏 3 条、首条编年史 600 tick 游戏时间、「3 次点击」单一口径 A、V0 最少提示与键位） | `FHE_ONBOARDING_SPEC.md` §0.0/§4/§6；`CONTENT_ONBOARDING_TUTORIAL.md` §9；`apply-fhe-backfill-log.md`；§8.4 | 14 §1.3、26 §1.4/§2.1/§2.2/§3.4/§9、16 M9/V0b、01 §8.2/§11.3、27 §1.3.10 | 存档：无；回放：无；API：无；金值：无 | 部分：14/26 已登记族（fix-r2-d D-T01/D-T02）；全部 `[未运行]`；M9 必测子集与 16 M9 范围仍待主进程裁（INBOX FHE 条目） | 纳入 v0.4（C 组验收注记） |

### 2.5 续号条目：V0-01 `wb_api` 契约增量（V04-35…V04-41，原 `V04-V001…V04-V007`，建议编号转正；全部已落地于分支 `feat/v0-01-wbapi-contracts` `45353a2`，未合 main）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-35`（原 `V04-V001`） | 接口 | `wb_api::session` 模块：`SessionConfig/StartMode/SessionPhase/TickReport/SessionEvent/SessionError/GameSession/SessionDriver/TickClock/SpeedReport` + 常量 `MAX_CATCHUP: u32 = 4`、`SPEED_LEVELS: [u8; 4] = [1,2,5,10]`；`GameSession: Send`、对象安全（`step_one() -> TickReport`、`submit`、`state_hash() -> wb_api::StateHash`、`world_hash() -> [u8;32]`、`view`/`view_source`、`chronicle`、`save_source`、`drain_session_events`、会话控制 `set_speed/set_paused/request_step`）；`TickClock` 纯整数宿主节拍（10 Hz×倍速，**超 `MAX_CATCHUP` 的到期 tick 丢弃、不累积欠账**，`last_due()` 如实报告；暂停/恢复清余量）；`SessionEvent` 为 `#[non_exhaustive]` 派生事件不入哈希/存档；`SessionDriver::restore_session` 默认 `Unsupported`；`SessionError::{InvalidConfig, Content, Generation, Save, Unsupported}`；**注**：`TickClock` 含具体状态机实现放 `wb_api` 属 G6「wb_api 纯类型无实现」例外（审校 P2-5/P2-7 待裁）；`GameSession::world_hash` 口径需与 `wb_save::world_hash` 单源（P1-4） | V0-01 报告 §2.1/§3 `V04-V001`；`impl-review-v0-01-wbapi-contracts` P1-4/P2-5/P2-7/P2-14 | `C-03/TYPE-*` 追加（现行至 TYPE-35）；§3.2 trait 表；V0-02/03/08/09 | 存档：无（TickClock 不入档/不入哈希）；回放：`world_hash` 口径需单源；API：纯新增，对象安全；金值：无 | 已落地-分支 `feat/v0-01-wbapi-contracts`（`45353a2`，10 文件 +2435/−31）；`feat/v0-03-save-roundtrip`、`feat/v0-04-content-bundle`、`feat/v0-17-chronicle-feed` 基于它；未合 main（main `wb_api/src` 仍 7 文件） | 纳入 v0.4（A 组核心接口，立即；随 v0-01 合并登记） |
| `V04-36`（原 `V04-V002`） | 接口 | `wb_api::chronicle`：`EventView` / `ChronicleRowView` / `StoryCardView` / `ChronicleView`（只读 ViewModel 端口，不依赖 `wb_sim`，不入 `world_hash`）；`EventView` 字段 `EventId`/`Tick`/`text_key: u32` + `args: Vec<i32>`；`ChronicleView` 方法 `recent`/`entries`/`person_timeline`/`story_cards`/`event`（默认 `None`）；**注**：`wb_api::chronicle::EventView` 与 `wb_narrative::context::EventView` 同名（审校 P2-3 建议消歧） | V0-01 报告 §2.2/§3 `V04-V002`；`impl-review-v0-01` P2-3/P2-9 | `C-03/TYPE-*` 追加；V0-17 | 存档：无；回放：无；API：只读 ViewModel；金值：无 | 已落地-分支（同上） | 纳入 v0.4（A 组核心接口） |
| `V04-37`（原 `V04-V003`） | 接口 | `wb_api::content` 扩展：`ContentFile` / `ContentFiles` / `ContentError` / `ContentSource` / `ContentBundle` + 视图类型（`PowerDefView`/`SpeciesView`/`BiomeView`/`ChronicleTemplateView`/`ContentIssueView`）；`ContentSource` 宿主注入（`read() -> ContentFiles`、`pack_id()`），`wb_data` 不直接 `std::fs`（I/O 边界）；`ContentBundle` 为纯数据投影（`power_index`/`power`/`species`/`biome` 查表）；**审校 P1-3/P2-8/P2-13**：`ContentBundle` 无 `rules`/`names`/动作/原因/动画表，`PowerDefView` 缺 `params`、`ContentIssueView` 缺 `line/col`，`build_bundle` 错误语义待明确 | V0-01 报告 §2.3/§3 `V04-V003`；`impl-review-v0-01` P1-3/P2-8/P2-13 | `C-03/TYPE-*` 追加；`C-03/CRATE-03`/`CRATE-13` 内容注入边注记；V0-04 | 存档：无；回放：无；API：新增 trait + 类型（只增）；金值：无 | 已落地-分支（同上）；`feat/v0-04-content-bundle` 工作树有 `wb_data/src/source.rs`、`wb_sim/src/content/` 未提交 WIP | 纳入 v0.4（A 组核心接口） |
| `V04-38`（原 `V04-V004`） | 接口 | `wb_api::save`：`SessionSaveSource` / `SaveCodec` / `SaveMetaView` / `TerrainPlane` / `LoadedSession`；`SaveMetaView{tick: Tick, world_id: WorldId, format_major, format_minor, ...}`；`world_id` 与 `wb_save::WorldMeta.world_id: [u8;16]` 小端互转（`world_id_from_le_bytes`/`world_id_to_le_bytes`）；`wb_save` 不依赖 `wb_sim`、`wb_sim` 不依赖 `wb_save`（依赖倒置）；**审校 P1-1/P1-2 修订**：`SaveMetaView` 缺段 3 `rule_hash` 及 `epoch/seq/highwater`；`SessionSaveSource::write_sections` 声称写段 0–22 与 `SaveBuilder` 自动段 `[0–7,14,18]` 不可覆盖/需 `&WorldMap` 冲突，且与既有 `SaveSectionProvider`（`command.rs`）同角色两 trait；`TerrainPlane{hot, warm}` 布局/18B/18C/`sections` 归属未定义；`SectionWriter::write_section` 无 version/flags | V0-01 报告 §2.4/§3 `V04-V004`；`impl-review-v0-01` P1-1/P1-2/P2-11/P2-14 | `C-03/TYPE-*` 追加；`C-03/SAVE-*` 注记（段号 0–22 不变）；V0-03 | 存档：端口职责变更影响 WBSV 编解码；回放：无；API：新增 trait；金值：无 | 已落地-分支（`45353a2`）；`feat/v0-03-save-roundtrip` 工作树有 `wb_save/src/session_io.rs` 未提交 WIP | 纳入 v0.4（A 组核心接口；合并前按 P1-1/P1-2 补 `rule_hash`/布局/职责） |
| `V04-39`（原 `V04-V005`） | 接口 | `EntityExtView` + `WorldView::entity_ext(&self, id, kind) -> Option<EntityExtView>` 默认方法（默认 `None`，只增不改）；**完整 13 字段**：`id: PermId, kind: EntityKind, species: u16, action: u8, reason: u8, target: Option<TargetRef>, anim: u8, facing: u8, sex: u8, age_years: u16, needs: [u8;4], health_q12: u16, name_key: u32`；常量 `FACING_EAST/SOUTH/WEST/NORTH=0..3`、`SEX_UNKNOWN/FEMALE/MALE=0..2`；**审校 P1-3/P2-14**：候选原描述漏列 `reason/target/sex/name_key`；`action/reason/name_key/anim` 解析表缺（`ContentBundle` 无 names/actions/reasons/anims）；`needs[4]` 与 `life::Needs` 6 项 Q12 不一致（精度/槽位待定义） | V0-01 报告 §2.5/§3 `V04-V005`；`impl-review-v0-01` P1-3/P2-14 | `C-03/TYPE-03`（`WorldView`）与 `TYPE-21`（`EntityView`）行加注 | 存档：无；回放：无；API：默认方法不破坏既有实现；金值：无 | 已落地-分支（`45353a2`） | 纳入 v0.4（A 组核心接口；按 13 字段精确登记） |
| `V04-40`（原 `V04-V006`） | 接口 | `PowerHandler` 收窄为只读 `preview`/`resolve`（移除 `apply`）；`CommandSink` 新增（`submit(&mut self, kind: CommandKind, target: Option<TargetRef>) -> Receipt`、`next_seq(&self) -> u64`）；`apply` 迁至 `wb_sim::session::PowerService`（经 `CommandKind::Power`）；`Receipt`/`PowerEffects`/`Resolution` 类型不变；**冲突 C-08**：`feat/i6-powers-handlers`（`b65b427`）重新定义 `PowerHandler::apply(&mut dyn PowerHost, op, tick) -> Receipt` 默认实现（`preview = resolve = apply` 同源）并补齐 `PowerEffects`/`Resolution`/`PowerPreview`，与「移除 apply」相反；审校 P2-4：`WB_API_VERSION` 仍为 1，属破坏性变更需裁 bump major 或保持 | V0-01 报告 §2.5/§3 `V04-V006`；`impl-review-v0-01` P2-4/P2-10；`feat/i6-powers-handlers` 报告 §2.1/§9.2 | `C-03/TYPE-05`（`PowerHandler`）改注「只读预览端口」+ TYPE 追加 `CommandSink`；V0-07 | 存档：无；回放：无；API：删方法为破坏性（零生产实现者，但 i6-powers-handlers 分支已实现不同签名）；金值：无 | 已落地-分支 `feat/v0-01-wbapi-contracts`（移除 apply）；同时 `feat/i6-powers-handlers` 分支实现 `apply(&mut dyn PowerHost)`（两分支未合、契约相反） | **部分驳回/合并**：建议采纳 `V04-49` 的 `PowerHandler::{preview,resolve,apply(&mut dyn PowerHost)}`，`V04-40` 的「移除 apply」被取代；`CommandSink` 保留纳入（A 组） |
| `V04-41`（原 `V04-V007`） | 术语 | 口径注记：`SessionConfig.content_hash` / `ContentBundle.content_hash` / `SaveMetaView.content_hash` / 存档段 4 `content_hash` = `wb_data::ContentHashes.data_hash`（最终内容态）；`SaveMetaView.world_id = WorldId(u128)` 与 `wb_save::WorldMeta.world_id: [u8;16]` 小端互转；**审校 P2-14**：未提 `rule_hash` 缺口（段 3 `rule_hash` 为 `wb_data::ContentHashes.rule_hash`）；`wb_data::ContentHashes{source_hash, data_hash, rule_hash}` 三层；`gen_content_hash` 另属 03 `WorldHeader`（见 `V04-05`/冲突 C-02） | V0-01 报告 §3 `V04-V007`；`impl-review-v0-01` P1-1/P2-14；`wb_data/src/hash.rs`（main） | `C-03/SAVE-04` 注记；`C-03/SAVE-03`；03 §1.2 | 存档：段 4 口径确认（不改段号）；回放：无；API：字段名 `content_hash` 保留为别名；金值：无（口径统一） | 部分：`wb_data::ContentHashes` 已存在 main；v0-01 端口字段已落分支；段 4 未改 | 纳入 v0.4（A 组术语；统一为 `data_hash` 主名，`content_hash` 注记别名，补 `SaveMetaView.rule_hash`） |

### 2.6 续号条目：新汇总候选（V04-42…V04-65）

| 编号 | 类别 | 内容（精确文本） | 来源 | 影响章节 | 兼容性影响 | 落地状态 | 建议 |
|---|---|---|---|---|---|---|---|
| `V04-42` | 接口 | 新增 `wb_api::path` 模块：`PassGrid` trait、`Mode{Walk,Swim,Sail,Fly,Burrow}`、`Profile{id:u8, mode, climb_dm:u16, ...}`、`Adjacency`、`DIR4`/`DIR8`、`C_STRAIGHT=10`/`C_DIAG=14`/`MIN_STEP_COST=10` 归属 `wb_api`；`wb_world::WorldMap` 实现 `wb_api::PassGrid`；`wb_path` 仅消费契约（`pub use wb_api::path::*` 兼容旧路径）；`C-03/CRATE-04`/`CRATE-05` 说明更新（`wb_world→wb_api`、`wb_path→wb_api` 允许；两者仍互不依赖）；解决 P0-5 `PassGrid` 归属死锁（方案 A） | arch-layering P0-5/§2.1/§2.2；`ARCHITECTURE_LAYERING_GUIDELINES.md` §1；`fix/arch-passgrid-cell-fix` 报告 §2.1/§6.1 | `C-03/TYPE-*` 追加；`C-03/CRATE-04`/`CRATE-05` 注；02 §2.1；09 §1.2/§3.2；19 | 存档：无；回放：通行性确定（`TestGrid` 与 `WorldMap` 适配）；API：新增 trait/纯类型（只增）；金值：路径哈希 `0xC1A260AA1F1F287A` 保持 | 已落地-分支 `fix/arch-passgrid-cell-fix`（`f9c6a06`，`wb_api/src/path.rs` 191 行 + `wb_world/src/passgrid.rs` 396 行 + `wb_sim/src/path_bridge.rs`），未合 main | 纳入 v0.4（B 组类型与路径，随分支合并） |
| `V04-43` | 类型 | `wb_api::Layer` 六层：`Ground=0, Water=1, Bed=2, Air=3, Cave=4, Sky=5`（旧 `wb_api::Layer` 3 变体 `Ground=0,Sky=1,Cave=2` 作废；`Sky`/`Cave` 判别值 1/2→5/4）；`wb_path` 本地 `Layer` 改为 re-export；`wb_world::terrain::Layer` 更名 `FieldLayer{Hot,Warm,Cold,Derived}`（保留 `pub type Layer = FieldLayer` 兼容别名）；**注意**：`Cell.layer` 序列化/存档读端需确认判别值变更（无 v0.2 占位数据落盘） | `fix/arch-passgrid-cell-fix` 报告 §6.2/§6.5；arch-layering C1/P0-3；`ARCHITECTURE_LAYERING_GUIDELINES.md` §1 | `C-03/TYPE-22`（`Cell`）注；`C-01` 分层口径；02/09/03/19 | 存档：`Cell.layer` 判别值变更（`Sky 1→5`、`Cave 2→4`），旧占位数据须迁移/拒绝；回放：同上；API：枚举判别值变更（破坏性，需版本注记）；金值：无 | 已落地-分支 `fix/arch-passgrid-cell-fix`（`wb_api/src/ids.rs` 91 行改动、`wb_world/src/terrain.rs` 更名）；未合 main（main `wb_api::Layer` 仍 3 变体、`terrain::Layer` 旧名） | 纳入 v0.4（B 组，随分支合并；注明判别值兼容） |
| `V04-44` | 类型 | `wb_api::Cell` 便利方法：`Cell::new(x,y,layer)`、`at(x: u32, y: u32, layer: Layer)`、`with_layer(layer: u8)`、`layer_kind() -> Option<Layer>`、`layer() -> Layer`、`idx(w: u32) -> usize`、行主序紧凑键；`Ord` 为行主序 `(y, x, layer)`（字段声明序仍 `x,y,layer` 对齐 R0）；`wb_world::edit::CellPos` / `elem::CellCoord` 增 `to_cell`/`from_cell`（保留 `u32` 编辑/桥接坐标）；`wb_data::api::TraversalLayer::to_api_layer` 签名 `Option<Layer>` → `Layer`（六层无损映射） | `fix/arch-passgrid-cell-fix` 报告 §6.3/§6.4/§6.5；arch-layering C1/P0-3 | `C-03/TYPE-22`（`Cell`）行加注；02/09/19 | 存档：无；回放：`Cell` 排序变化（与 `wb_api` 统一）影响测试夹具哈希；API：只增方法；金值：`wb_path`/`wb_sim` 排序统一后需复核路径金值 | 已落地-分支 `fix/arch-passgrid-cell-fix`（`wb_api/src/ids.rs`、`wb_data/src/api.rs`、`wb_world/src/edit/op.rs`、`elem/bridge.rs`）；未合 main | 纳入 v0.4（B 组，随分支合并） |
| `V04-45` | 接口 | 新增 `wb_api::sim` 模块：`SimDriver`（`init(seed: u64, params: &SimParams) -> Self`、`step(&mut self, tick: u64, cmds: &[Self::Command]) -> StepReport`、`state_hash() -> u64`、`metrics() -> Vec<(String, i64)>`、`driver_name()`）、`SimParams`、`StepReport`、`TraceEvent`（从 `wb_headless::driver` 上移至 `wb_api`；`SimDriver` 为 CLI/基准/场景回放外壳适配 trait，命令经关联类型 `Command` 注入）；**审校建议**：`SimDriver::state_hash()` 返回 `u64` 应改 `wb_api::StateHash`；`SimControl` 未在分支实现（guidelines 提 `SimDriver/SimControl`）；`wb_headless::ToyDriver/RealDriver` 改为实现之 | arch-layering P0-1/§2.2；`ARCHITECTURE_LAYERING_GUIDELINES.md` §1；`feat/arch-sim-composition-root` 报告（`050fb27`） | `C-03/TYPE-*` 追加；§3.2 trait 表；02/05/13/16；`wb_headless` | 存档：无；回放：`state_hash` 类型变更影响接口；API：新增 trait/纯类型（`wb_headless` 适配）；金值：无 | 已落地-main（merge `53b5d43`，原分支 `050fb27`；`wb_api/src/sim.rs` 285 行 + `wb_sim::Simulation` 组合根 `wb_sim/src/session/*` + `wb_headless` 适配） | 纳入 v0.4（B 组，随分支合并；建议 `state_hash -> wb_api::StateHash`） |
| `V04-46` | 类型 | `HashCadence` 单源：规范类型 = `wb_core::hash::HashCadence`（enum，默认 `Every(400)`；常量 `DEFAULT_WORLD_HASH_INTERVAL`/`STATE_HASH_INTERVAL`）；`wb_save` 已重导出；**`wb_api` 应 `pub use wb_core::hash::HashCadence` 为 `wb_api::HashCadence`**（M-14 口径）；`wb_net/src/hash.rs` 仍有本地 `HashCadence` 结构副本须删除改引；`StateHash`/`PartsHash` 纯类型单源 `wb_api`；`FirstDivergence` 单源（`wb_world::hash`） | M-14（`SHARED_CONTEXT.md` §15②）；`merge-i1-wbhash-2026-12-17.md` §5/§8；`game_merge_status.md` §3；arch-layering P0-2/C2 | `C-02/HASH-01` 注；`C-03/TYPE-17`；02/12/13/23 | 存档：无；回放：`HashCadence` 形状统一（enum）避免旧 struct 副本；API：`wb_api::HashCadence` 重导出为加性；金值：无 | 部分：`wb_core::hash::HashCadence` 已在 main（`hash.rs:154`），`wb_save` 重导出；`wb_api` 未重导出（open）；`wb_net/src/hash.rs:578` 仍有本地 `pub struct HashCadence`（main） | 纳入 v0.4（A 组核心类型；同步小修 `wb_api` 重导出 + 删 `wb_net` 副本） |
| `V04-47` | 类型 | `wb_core::time::TimeConsts`（`TICKS_PER_SECOND=10`、`MICROS_PER_SECOND=1_000_000`、`MICROS_PER_TICK=100_000`、`MILLIS_PER_TICK=100`、`YEAR_TICKS=400`、`MONTH_TICKS=40`、`MONTHS_PER_YEAR=10`、`DAY_TICKS=240`、`SEASON_TICKS=100`、`CELL_METRES=4`、`FULL_CELL_SPEED_MPS=40`）为时间常量单一来源；`wb_sim::phase` 的 `TICKS_PER_SECOND/DT_MS/DT_US/DAY_TICKS/TICKS_PER_YEAR/MONTH_TICKS` 改为引用 `TimeConsts`（`fix/arch-passgrid-cell-fix` 已改）；建议在 R0 §3.2 登记 `wb_core` 纯类型/常量行 | `fix/arch-passgrid-cell-fix` commit `f9c6a06`；`wb_core/src/time.rs`（main） | `C-02/STAGE-01`/`C-04/TIME-01` 注；`C-03/TYPE-*`（`wb_core`）；02/13 | 存档：无；回放：常量值不变；API：`wb_core::TimeConsts` 公开；金值：无 | 已落地-main（`wb_core/src/time.rs`，`lib.rs` 重导出 `TimeConsts`）；`wb_sim::phase` 引用改动仅在 `fix/arch-passgrid-cell-fix` 分支 | 纳入 v0.4（B 组类型，随代码；登记为 `wb_core` 常量行） |
| `V04-48` | 类型 | `CommandKind` 全 15 变体 + 显式判别码 0–14（`#[non_exhaustive] #[repr(u16)]`）：`Pause=0, Step(u32)=1, Speed(u8)=2, Undo(u32)=3, Load(PathBuf)=4, SwitchWorld(WorldId)=5, Export(PathBuf)=6, Power(PowerOp)=7, AutoSave=8, RecordReplay(bool)=9, SetReplayMarker=10, Player(PlayerCmd)=11, Mod(ModCmd)=12, Narrative(NarrativeCmd)=13, Net(NetCmd)=14`；辅助类型 `PlayerCmd/PlayerOp/SpawnCmd/AssetId/RealmOp/ModCmd/NarrativeCmd/NarrativeAction/NetCmd`；`Command::encode()/decode()` 手写小端编解码 + `CommandDecodeError::{UnexpectedEof, InvalidTag(u16), InvalidValue(&'static str), TrailingBytes}`；`CommandKind::tag()/tag_name()/is_control()`；控制面 `Pause/Step/Speed/Undo` 只改墙钟节奏或编辑历史、不进 `world_hash`；**注**：i3-wbnet 已合 main 但时间控制走 `PlayerOp::Time` + `TimeCtrl`/`TimeControlChannel`（P1-3 偏离披露，请求 v0.4 补齐 `CommandKind::{Pause,Step,Speed}`）；`V0_PLAYABLE_SLICE` 曾称 V0 无需扩展 `CommandKind`（速度/暂停/逐步为会话控制） | `feat/i6-powers-handlers` 报告 §1/§2.3/§9.1（`b65b427`）；`merge-i3-wbnet-2026-12-17.md`；`impl-review-i3-wbnet` P1-3；`impl-review-v0-01` `CommandSink`；FHE 规格 §系统发生什么；`r2-group-b` D-B3（来源变体与 `Issuer` 正交） | `C-03/TYPE-15`/`TYPE-16` 注；12 §5.3/§10.1；23 §2.2/§2.5；24；`wb_sim::command` | 存档：`Command::encode` 线格式影响命令日志/回放（新变体判别码只追加不重排）；回放：命令日志含全部变体；API：`CommandKind` 枚举扩展（加性，`#[non_exhaustive]`）；金值：控制面不进 `world_hash` | 已落地-分支 `feat/i6-powers-handlers`（`b65b427`，`wb_api/src/command.rs` +880、`codec.rs` +181），未合 main；main `CommandKind` 仍仅 `Power(PowerOp)`；i3-wbnet 已合 main 保留 `TimeCtrl` | 纳入 v0.4（A 组核心类型；并裁 `wb_net` TimeCtrl 是否迁移或登记偏差） |
| `V04-49` | 接口 | `wb_api::power` 契约补全：`PowerEffects` 7 字段（`terrain_edits: u32, weather_cells: u16, hazards: u16, scheduled: u16, favor_delta: i16, modifiers: u16, facts: u16`）；`PowerPreview{bbox:(Cell,Cell), hit_circle:(Cell,u16), affected_est:u32, legal:bool, refuse:Option<RefuseReason>, stale:bool, tick:Tick, revision:u64}`；`Resolution{effects, center, radius, shape:PowerShape, cells:Vec<Cell>, terrain_ops:Vec<TerrainOp>, entity_ops:Vec<EntityOp>, weather_ops:Vec<WeatherOp>, hazard_ops:Vec<HazardOp>, cancel_hazards:Vec<HazardId>, required_charges:u16, faith_cost:Option<(FaithId,i16)>}`；新增 `PowerShape::{Cell,Circle,Line,Rect}`、`TerrainOp` 12 变体（`Raise/Lower/SetElev/SetWater/SetBiome/SetFertility/SetMoist/SetSnow/SetVeg/SetTree/SetFire/SetIce`）、`EntityOp{Spawn,Heal,Harm,AddModifier}`、`SpawnKind`、`ModifierKind`、`WeatherKind`（13 态）、`HazardKind`（14 判别值）、`WeatherOp`、`HazardOp`、`PowerHost` trait（`view() -> Box<dyn WorldView + '_>`、`tick()`、`revision()`、`execute(&Resolution,&PowerOp,Tick)->Receipt`、`record_refused(&PowerOp,Tick,RefuseReason)`）；`PowerHandler: Send + Sync`，`preview(&self, view: &dyn WorldView, op: &PowerOp) -> PowerPreview`、`resolve(&self, view: &dyn WorldView, op: &PowerOp, tick: Tick) -> Result<Resolution, RefuseReason>`、`apply(&self, host: &mut dyn PowerHost, op: &PowerOp, tick: Tick) -> Receipt`（默认实现 `resolve(host.view())` → `host.execute` / `host.record_refused`，预览=执行同源）；`PowerOp::encode/decode` 公开；**冲突 C-08**：取代 `V04-40` 的「移除 apply」；`PowerOp.params` 0 哨兵与 `radius` 拖拽形状（open-5/open-7）待裁 | `feat/i6-powers-handlers` 报告 §2.1/§9.2（`b65b427`）；`impl-review-v0-01` P2-10；`V04-V006`；21 §4.1 | `C-03/TYPE-04`/`TYPE-05`/`TYPE-06`/`TYPE-07` 注；21/11/13/14 | 存档：`PowerOp::encode/decode` 线格式；回放：神力命令确定性；API：`PowerHandler` 签名变更（`apply` 参数从 `&WorldView` 改为 `&mut dyn PowerHost`，破坏性，需 `WB_API_VERSION` 裁决）；金值：无 | 已落地-分支 `feat/i6-powers-handlers`（`b65b427`，`wb_api/src/power.rs` +716、`wb_sim/src/powers/*`），未合 main；main `wb_api::power` 仍占位零字段 | 纳入 v0.4（A 组核心接口；合并 `V04-40`，并裁 `WB_API_VERSION` bump） |
| `V04-50` | 接口 | `WorldView` 新增默认方法（旧实现零改动兼容）：`dimensions() -> (u32, u32)`（默认 `(0,0)`）、`hazard(HazardId) -> Option<HazardView>`、`hazards_in_radius(center, radius) -> Vec<HazardView>`（默认空）；新增 `HazardView{id, kind: u8, center, radius, remaining_ttl}` | `feat/i6-powers-handlers` 报告 §2.2/§9.3（`b65b427`） | `C-03/TYPE-03`（`WorldView`）行加注；10/11/21 | 存档：无；回放：无；API：默认方法只增；金值：无 | 已落地-分支 `feat/i6-powers-handlers`，未合 main | 纳入 v0.4（A 组核心接口） |
| `V04-51` | 类型 | `EventKind` 建议追加 `PowerUsed`/`PowerRefused`/`PowerUndone`（当前用最接近 `EventKind` 镜像 + `PowerFact` 自有日志，`Custom` 兜底）；`PowerState`（`last_used/charges/charge_ready/favor/cost_mode/last_auto`）入段 16C `PowerState` 与 `world_hash`；`wb_sim::powers` 的 `PowerRegistry`/`POWER_DEFS`（52 条：41 必装 A6+B10+C13+D12 + E 组 10 + `nuclear` 可选；12 Implemented / 40 Placeholder）、`PowerRuntime`（`PowerHost` 实现、阶段 1 命令分派、撤销、事实、故事镜像）；`EventKind` story-visible 词表（D-A7⑧） | `feat/i6-powers-handlers` 报告 §3/§9.4/§9.5；`r2-group-a` D-A7⑧ | `C-02/SYS` 注；`C-03/SAVE-16` 16C；06/08/22/27 | 存档：`PowerState` 入 16C 与 `world_hash`；回放：确定性；API：枚举追加（`#[non_exhaustive]`）；金值：新增 Fact 影响 `world_hash` 需重录 | 部分：分支 `feat/i6-powers-handlers` 已实现 `PowerState`/`wb_sim::powers`；`EventKind` 追加未落地；main 未合 | 纳入 v0.4（B 组类型，随分支合并；`EventKind` 追加单独裁） |
| `V04-52` | 类型 | `C-03/TYPE-36`：`ArtDef` / `SpeciesArt` 类型登记（owner 25/20；字段：`PartRef{slot,id,offset}`、`ArtDef{template, palette_series, parts: Vec<PartRef>, scale, anims, hit_body: Vec<HitRect>}`、`HitRect{cx_q,cy_q,w_q,h_q}` 1/16 格；模板白名单 9 基础 + 4 神话/神祇）；20/22/25 共 9 处伪引用 `TYPE-59` 改引新号（D-A1 选项 A）；**冲突 C-01**：`V04-03` 原拟 `TYPE-36 = WorldSeedDoc`；`HitRect` 单位在 25 §2.3 有两种写法（格×10 vs 1/16 格定点）需统一（i5-atlas 审校建议格×10） | `r2-group-a` D-A1/A2-01；`fix-r2-a` A2-01（已改引 02 行 59 + 25 §2.3）；`fix-r2-d` D-A03；`impl-review-i5-atlas` P2 要点；`INBOX` 1212/1217 | `C-03/TYPE-*` 追加（现行至 TYPE-35）；20/22/25/02/27 | 存档：无（内容定义）；回放：无；API：类型登记（加性）；金值：无 | 未落地（R0 无行；20/22/25 已临时改引 02 行 59 + 25 §2.3；25 §2.3 已定义 `ArtDef`/`PartRef`/`HitRect`） | 纳入 v0.4（A 组类型；建议 `TYPE-36 = ArtDef/SpeciesArt`，`V04-03` 改号 `TYPE-38`） |
| `V04-53` | 类型 | `C-03/TYPE-37`：`OverlayOp`（20 章 6 类）与 `PatchOp`（`wb_mod` 闭集补丁操作；M-08-6 命名消歧）登记行（owner 20/23）；23:599 过时措辞已改，R0 行待补；**冲突 C-01**：与 `V04-03`/`V04-52` 的 `TYPE-36/37` 编号需一次裁定 | `r2-group-a` D-A7/D-A1；A2-25；`fix-r2-residuals-log` #5；`r2-group-a` §7 R0 owner | `C-03/TYPE-*` 追加；02 行 57；20/23/27 | 存档：无；回放：无；API：类型登记；金值：无 | 部分：02 登记簿行 57 已补 `OverlayOp`；23:599 已注待 v0.4；R0 无行 | 纳入 v0.4（A 组类型；建议 `TYPE-37 = OverlayOp + PatchOp`） |
| `V04-54` | 段位 | `C-03/SAVE-21` 注：`narrative_log` = `records` + 侧车（`ChronicleBrief[]` `briefs` / `NarrativeMeta{test_mode, effects_enabled, budget, notices}` `meta`）；侧车**不进 `world_hash`、进整档 `file_hash`**；`records` 行严格等于现行 `Vec<NarrativeRecord>`；预算/通知是否随档与 `NarrativeMeta.budget` 窗口口径一并确认（D-B5 选项 A / D-A5） | `r2-group-a` D-A5/A2-13；`r2-group-b` B-17/D-B5；`fix-r2-a` A2-13（DEFERRED）；24:496/665/952；12 §6 | `C-03/SAVE-21` 注；24/12/26/22 | 存档：段 21 侧车新增（可选字段/子区，旧档缺失视为空）；回放：不进 `world_hash`；API：无；金值：无 | 未落地（24 章自标待 R2/R0；R0 行未注） | 纳入 v0.4（A 组段位注记；主进程裁 D-A5 选项 A） |
| `V04-55` | 预算 | `Chunk` 名义 156 B/块 vs 实际结构 168 B（`C-04/MEM-05` 块元数据 156 B/块）：R0 v0.4 将 `C-04/MEM-05` 改为 **168 B/块** 或压紧回 156 B，并补 `size_of::<Chunk>()`/`offset_of!` 断言（03:271/899 已加断言并注 156 B 为 R0 名义口径）；02:209/260 名义 156 B 待 R0 v0.4 对齐（D-A7⑨） | `r2-group-a` D-A7⑨/A2-17；`fix-r2-a` A2-17；03:271/899；`INBOX` 1217 | `C-04/MEM-05`；03 §5/§7；02/13/PB | 存档：块元数据布局；回放：无；API：无；金值：块内存/序列化可能变（若压紧） | 部分（原稿快照）：03 已加 `size_of` 断言；R0 仍 156 B；02 仍 156 B。**D45 后（docs-chunk168-sync）**：已裁 **168 B/块**（v0.4 生效；旧 156/152 B 名义值），02/03/13/PB/卷册已同步并换算 42/168/672 KiB | 纳入 v0.4（C 组预算勘误；✅ 已裁 168 B + 注「156 为旧名义值」） |
| `V04-56` | 其他 | `C-01/INV-04` 运行期水标志口径：`water==0` 时是否清 `BRACKISH`/`LAKE_OUTLET`（推荐：运行期 `set_water(0)` 清 `FRESH|BRACKISH|LAKE_OUTLET`，`Chunk::set_water` 与 `edit::SetWater` 同源、`normalize_water_flags`），或明确 `flags_water_required` 为生成期检查（仅 `FRESH⇒water>0`）；同一 `NWRP` 在 `PipelineSim`（kind 6 私清三标志）与 `wb_save::fixture::TestSim`（不清）结果不同，须收敛 `ReplayCommand` kind 1..6 到单一实现 | `impl-review-i6-pipeline-roundtrip` P1-3；`INBOX` 1283/1286；`C-01/INV-04` | `C-01/INV-04` 注；03/04/12 §8/26 §2.16；`wb_world::edit` | 存档：`flags` 位语义；回放：`set_water(0)` 回放结果一致（当前分裂）；API：无；金值：清标志可能改变 `world_hash`（需重录） | 未落地（main `Chunk::set_water`/edit 保留 BRACKISH；`PipelineSim` 与 `TestSim` 行为不同） | 纳入 v0.4（A 组语义修正；推荐清三标志 + 统一 `ReplayCommand`） |
| `V04-57` | 其他 | `C-01/W-01` `EcoDynamic.recover` 语义：R0 冻结 `recover`=恢复剩余季度（0–20，100 tick/季，火后/退化链用 `recover>0` 阻挡相变）；`feat/i6-eco` 实现复用为立地/目标植被量 0–255（`fauna.rs:399-414,575-604,988-1024`）；审校推荐案 B：`recover` 回归恢复季度 ≤20，植被量入冷侧表或经裁后回写热层 `veg`；另 `SetFertility` 启用 `EcoDynamic.aux` 第三字节（R0-OPEN-03 未分配子编号；仅显式 SetFertility 分配，需 R0/INBOX `[CONTRACT-CHANGE]` 立子编号） | `impl-review-i6-eco` P1-1/P1-3；`R0-OPEN-03`；`I1_WBEDIT_REPORT` P2-5；04/13 | `C-01/W-01`；`C-01/W-01` `aux`；04 §1.2/§4.5/§5.3/§5.4；`SAVE-18B`/`SAVE-16` | 存档：`recover` 字节语义（若改则 18B 金值重录）；`aux` 启用 +1 B/格内存与 `C-01/INV-08` 更新；回放：确定性；API：无；金值：改语义需重录 | 未落地（`feat/i6-eco` 分支按 0–255 实现，未合 main；main R0 仍 0–20；`aux` 仅占位） | **建议驳回合同修改**：保持 `recover`=0–20，植被量入冷侧表；`aux` 子编号延后至启用时再登记（B 组/延后） |
| `V04-58` | 段位 | I-06 P1 If-世界分支所需 R0 登记（提案，未冻结）：`BranchId`（`u128` 或稳定短 ID）、`BranchMeta{branch_id, parent_world_id, parent_tick, parent_world_hash, label, created_tick}`、`BranchDelta`/`IncrementalBranchDelta`、`base_state_hash`、派生 seed 保持确定性、不污染原分支；分支命名空间独立（`BranchNamespace`；`saves/branches/` 或段 1 `header_toc` 可选 meta JSON / TOC 新段（不占 0–22 段号）二选一）；12 §10.5 提案「delta >25% 全量再锚定」硬规则；`KeyframeRef.blob_offset/blob_len` 语义（索引 arena 偏移 vs 文件偏移）与 `BranchMeta` 字段对齐草案 12 §10.5（impl-review-i6-timeline P2-7） | I-06 verdict P1；12 §10.5（637–648）；`INBOX` 1223-1224/1266-1267；`impl-review-i6-timeline` P2-7/§2；`fix-r2-0026-log` #9 | 12 §10.5；11/22/26/23/24 | 存档：新增分支元数据/段（不占 0–22）；回放：分支独立、`base_state_hash`；API：新增类型；金值：分支回放一致性 | 部分：`feat/i6-timeline` 已合 main（`f888a23`，含 `BranchNamespace`/`BranchMeta` encode/decode + `NotImplemented` 标注/`BRANCH_R0_NOTE`）；R0 无分支段/字段 | 纳入 v0.4（B 组段位/类型；随 I-06 P1 实现；先裁「meta JSON vs 新段」） |
| `V04-59` | 类型 | `FaithState`（08）vs `FaithWorld`（21）favor 权威：采 D-B2 选项 A——`FaithWorld` 唯一权威、`FaithState.favor` 仅为投影不入哈希；`R0-DEC-06` 补一句；08 只读投影 | `r2-group-b` B-10/D-B2；`r2-group-a` D-A7②；08/21 | `C-02`/`C-03` 相关行注；08/21/27 | 存档：16D 信仰层；回放：唯一权威避免双份入哈希；API：无；金值：无（投影不入哈希） | 未落地（候选待裁） | 纳入 v0.4（B 组类型/口径注记） |
| `V04-60` | 类型 | `IgniteCause`/`ExtinguishReason` 变体全集：在现表 7+6 基础上加 `Spark`/`Hazard`（D-B1 选项 B：一次性定全集，判别码只追加；04 落枚举，19/21 只引用） | `r2-group-b` D-B1/B-02；`arch-layering` 在飞分支碰撞（`IgniteCause` 与 `wb_world::elem::bridge::IgniteCause` 同名） | `C-01`/`C-02` 相关注；04/19/21/02 | 存档：无（枚举判别码只追加）；回放：无；API：枚举追加；金值：无 | 未落地（候选待裁） | 纳入 v0.4（B 组类型；与 `arch-p0-types-unify` 一并） |
| `V04-61` | 段位 | `R0-OPEN-10` 子区名确认：04 生态表 → `16E`/`18B` 正式子区名；`OreVein`（18D `resources`）/`WorldHeader`（18D `gen_meta`）是否入 `world_hash` 确认；`PendingBridge` 归属（18C/瞬态 vs 16C 子区，D-A2） | `INBOX` 960/1217；`fix-r2-batch2-log` #2；`r2-group-a` D-A2；`R0-OPEN-10`；`C-03/SAVE-18` | `C-03/SAVE-16`/`SAVE-18`；12/04/03/19 | 存档：子区名/入哈希口径；回放：`world_hash` 覆盖面；API：无；金值：若 `WorldHeader` 入哈希需重录 | 部分：12/04/03 已改 16B `ecology_state`/18D `resources`+`gen_meta`（v0.3.1/v0.3.2）；子区名与入哈希口径仍待确认 | 纳入 v0.4（B 组段位确认；建议 `OreVein` 入 `world_hash`、`WorldHeader` 仅 `data_hash`） |
| `V04-62` | 段位 | `SiteCandidate` 消费者与 `WorldMap.sites` 是否入档：采 D-B8 选项 A（06 消费，步骤 16 开启时；默认关时现场评分、开启时预筛）；`sites` 入档口径随 `gen_meta`/段 10 | `r2-group-b` D-B8/B-20；03/06 | `C-03/SAVE-*` 注；03/06 | 存档：`sites` 入档口径；回放：确定性；API：无；金值：无（默认关） | 未落地（候选待裁） | 纳入 v0.4（B 组段位注记） |
| `V04-63` | 术语 | `DoomOmen/DoomAverted` vs `DoomStarted/DoomEnded` 命名统一（D-A7⑦；22:403 与 21/22 正文）；`EventKind` story-visible 词表（D-A7⑧，06/08/22） | `r2-group-a` D-A7⑦⑧；`r2-group-d` D-C06（`ChronKind` 30+ 变体对齐 22 §3.2） | 08 §9.3/22 §3.2；06/21/22/27 | 存档：`EventKind`/`ChronKind` 判别值只追加；回放：无；API：枚举名统一；金值：无 | 部分：08 §9.3 `ChronKind`/`ChronicleEntry` 已扩（fix-r2-d D-C06）；Doom 命名与 story-visible 词表未统一 | 纳入 v0.4（A 组术语；仅命名统一，不改语义） |
| `V04-64` | 段位 | `gen_meta` 键名/类型/缺省对齐（`to_gen_meta_pairs` 6 键中仅 `seed_schema` 在 R0 v0.4 候选；`seed_gen_version` 与 18D 现有 `gen_version` 重复；缺省哈希用空串；`seed_card` 把 ~2 KB 短串塞进每个存档；返回文本键值对 vs 18D 二进制）：确定 `gen_meta` 键集合（`rule_pack_id`/`genesis_spec_hash`/`seed_schema`/`gen_version`/`lab_profile_id`/`genesis_seed_hash` 等）、类型（u32/u64/[u8;32]/String）、缺省值与二进制编码；`seed_card` 不入 `gen_meta`（或另段） | `impl-review-i6-seedshare-v2` P2-4/§7；`INBOX` 1299/1301；`V04-01` | `C-03/SAVE-18` 18D；03/12 | 存档：18D 键集合/编码（旧档缺省兼容）；回放：`data_hash` 覆盖；API：无；金值：无（P1 前） | 部分：`feat/i6-seedshare-v2` 已合 main（`1a8754d`）提供 `to_gen_meta_pairs` 6 键；R0 未登记 | 纳入 v0.4（D 组段位；与 `V04-01` 合并裁） |
| `V04-65` | 其他 | R2 A 组残留纯章内/登记项打包：① `GroupAgent` owner=06（T-05 已裁，02 行 69 已登记）；② `FreqSpec` `sym`/`enabled` 同步 02:256；③ `OrderKey` 去重（保留 12 §4/`wb_core` 定义，02:172 改引用）；④ `HazardId(u32)`/`WeatherId(u16)` 确认（02:163 与 21:96 已一致，关 O-21-02）；⑤ `night_sight ∈ [0,2]`、`eye_height 0..=4`（20 样例/校验器）；⑥ `Receipt` 同名（07 保管回执 vs `wb_api::Receipt`；D-A4 建议 07 改名 `CustodyReceipt`，R0 不涉）；⑦ `lapse_c_per_m` 统一 `climate.ron`（已由 fix-r2-a 修）；⑧ 嵌套路径文件名（已平铺改名，O-00-02 关闭） | `r2-group-a` D-A7①③④⑤⑥/A2-15/A2-26/D-A4/D-A8/D-A10；`fix-r2-residuals-log` | 02/06/07/08/20/21/27 | 存档：无；回放：无；API：无；金值：无 | 部分：①④⑤⑦⑧ 已登记/已修；②③⑥ 待章内收口 | **建议驳回（不入 R0 v0.4）**：纯章内/登记项由各章 owner 收口，R0 仅保留已在册的 T-05/T-11 事实 |

### 2.7 旧编号/来源编号 → 统一编号映射表

| 原编号 / 来源编号 | 统一编号 | 备注 |
|---|---|---|
| `V04-01…V04-10` | `V04-01…V04-10` | 不变（I-07/I-08；其中 `V04-03` 建议改号 `TYPE-38`，见 C-01） |
| `V04-11…V04-16` | `V04-11…V04-16` | 不变（I-09，V2 门控） |
| `V04-CE-01…V04-CE-08` | `V04-17…V04-24` | 别名保留 |
| `V04-R1…V04-R9` | `V04-25…V04-33` | 别名保留 |
| `V04-ONB-01` | `V04-34` | 别名保留 |
| `V04-V001…V04-V007` | `V04-35…V04-41` | v0-01 建议编号转正（V04-V006 被 V04-49 部分取代） |
| arch P0-5 / passgrid §6.1 / guidelines §1 | `V04-42` | `wb_api::path` |
| passgrid §6.2/§6.5 | `V04-43` | Layer 六层 + FieldLayer |
| passgrid §6.3/§6.4/§6.5 | `V04-44` | Cell 方法 + 坐标适配 |
| arch P0-1/§2.2 / guidelines §1 / arch-sim 报告 | `V04-45` | `wb_api::sim` |
| M-14 §15② / merge-i1-wbhash / game_merge_status | `V04-46` | HashCadence 单源/重导出 |
| passgrid commit `f9c6a06` / `wb_core::time` | `V04-47` | TimeConsts |
| powers-handlers §2.3/§9.1 / merge-i3-wbnet / i3-wbnet P1-3 | `V04-48` | CommandKind 15 变体 |
| powers-handlers §2.1/§9.2 | `V04-49` | `wb_api::power` 补全（合并 V04-40） |
| powers-handlers §2.2/§9.3 | `V04-50` | WorldView 默认方法 + HazardView |
| powers-handlers §9.4/§9.5 | `V04-51` | EventKind/PowerState |
| D-A1 / A2-01 / fix-r2-d D-A03 / i5-atlas 审校 | `V04-52` | TYPE-36 ArtDef/SpeciesArt |
| D-A7 / A2-25 / fix-r2-residuals #5 | `V04-53` | TYPE-37 OverlayOp/PatchOp |
| D-A5 / D-B5 / A2-13 / B-17 | `V04-54` | SAVE-21 侧车 |
| D-A7⑨ / A2-17 / INBOX 1217 | `V04-55` | Chunk 156→168 B |
| impl-review-i6-pipeline-roundtrip P1-3 / INBOX 1283 | `V04-56` | C-01/INV-04 水标志 |
| impl-review-i6-eco P1-1 / R0-OPEN-03 / I1_WBEDIT P2-5 | `V04-57` | EcoDynamic.recover / aux |
| I-06 verdict P1 / 12 §10.5 / INBOX 1223-1224 / i6-timeline P2-7 | `V04-58` | BranchMeta/delta/base_state_hash |
| D-B2 / D-A7② | `V04-59` | FaithWorld/FaithState |
| D-B1 | `V04-60` | IgniteCause/ExtinguishReason |
| INBOX 960/1217 / fix-r2-batch2 #2 / D-A2 | `V04-61` | R0-OPEN-10 子区名/OreVein/WorldHeader |
| D-B8 | `V04-62` | SiteCandidate/sites |
| D-A7⑦⑧ / fix-r2-d D-C06 | `V04-63` | Doom 命名/EventKind 词表 |
| impl-review-i6-seedshare-v2 P2-4 / INBOX 1299 | `V04-64` | gen_meta 键集合 |
| D-A7①③④⑤⑥ / A2-15 / A2-26 / D-A4 / D-A8 / D-A10 | `V04-65` | 纯章内项（建议不入 R0 v0.4） |

> **别名政策**：v0.4 正式发布前，`V04-CE-*`/`V04-R*`/`V04-ONB-01`/`V04-V*` 继续可引用；v0.4 发布时在 `CONTRACTS-R0.md` §6 变更记录附本映射表，旧族编号保留为「已合并别名」。

---

## 3. 冲突 / 重复 / 矛盾检查（C-01…C-24；主进程已全部裁决 2026-12-18）

> 口径：只列**不同来源对同一对象描述不一致**或**同一对象多处重复**的条目；每条给一句主进程裁决建议（原列保留不改）。最右列为主进程裁决结果（`✅ 已裁`；来源 `synthesis/qa/master-rulings-r0-v04.md`）。未列项表示来源一致。

| 编号 | 对象 | 不一致来源（证据） | 冲突性质 | 主进程裁决建议（一句） | 主进程裁决（2026-12-18） |
|---|---|---|---|---|---|
| **C-01** | `TYPE-36` / `TYPE-37` 归属 | `V04-03`（I-07：`TYPE-36=WorldSeedDoc`）vs `r2-group-a` D-A1/A2-01（`TYPE-36=ArtDef/SpeciesArt`，20/22/25 共 9 处 `TYPE-59` 伪引用待修）vs D-A7（`TYPE-37=OverlayOp/PatchOp`） | 编号撞号（三方争用 36/37） | 裁 `TYPE-36=ArtDef/SpeciesArt`（立即关闭 9 处既有引用）、`TYPE-37=OverlayOp+PatchOp`、`WorldSeedDoc` 改 `TYPE-38`（随 I-07 P1 延后） | ✅ 已裁（采纳） |
| **C-02** | `content_hash` vs `data_hash` vs `gen_content_hash` | `C-03/SAVE-04` 行名 `data_hash` / `content_hash`（双名）vs `V04-V007`（端口 `content_hash` = `wb_data::ContentHashes.data_hash`）vs `V04-05`（03 `WorldHeader.content_hash` = 生成输出指纹 → `gen_content_hash`）vs `V04-04` passport 同时列 `data_hash` 与 `gen_content_hash` vs `wb_data::ContentHashes{source_hash,data_hash,rule_hash}`（无 `content_hash` 字段） | 术语三义 + 字段名冲突 | 裁：段 4 主名 `data_hash`（`content_hash` 仅作注记别名）；03 `WorldHeader` 字段改名/加注 `gen_content_hash`；端口 `content_hash` 一律 = `data_hash`；`SaveMetaView` 补 `rule_hash`（`V04-38`）；passport 两列并陈 | ✅ 已裁（采纳） |
| **C-03** | `HashCadence` 归属 | M-14 §15②（`wb_core::hash::HashCadence` 唯一，`wb_save` 重导出，`wb_api` 应 `pub use` 重导出）vs `arch-layering-u38` P0-2/C2（`wb_api` 收拢 `StateHash/PartsHash/HashCadence/FirstDivergence`）vs game main：`wb_core::hash::HashCadence`（enum）+ `wb_save` 重导出 + `wb_net/src/hash.rs:578` 本地 `struct HashCadence` 副本 + `wb_api` 未重导出 | 归属/形状/副本三处不一致 | 裁：规范类型 = `wb_core::hash::HashCadence`；`wb_api` 增加 `pub use` 重导出（`V04-46`）；删除 `wb_net` 本地副本改引 `wb_api::HashCadence`；arch 报告「wb_api 收拢」表述以 M-14 为准并回改 | ✅ 已裁（采纳） |
| **C-04** | `Layer` 三义 / 六层 vs `terrain::Layer` 别名 | `wb_api::Layer` 旧 3 变体（`Ground=0,Sky=1,Cave=2`）vs `wb_path::types::Layer` 6 层 vs `wb_world::terrain::Layer`（Hot/Warm/Cold/Derived）vs 指南/分支 `wb_api::Layer` 六层（`Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`）+ `terrain::Layer`→`FieldLayer`（保留别名）vs `wb_render::layer` RenderLayer 11 层（无关） | 同名三义 + 判别值变更（`Sky 1→5`、`Cave 2→4`） | 裁：采用六层 `wb_api::Layer`（`V04-43`），`terrain::Layer` 更名 `FieldLayer` 保留别名；`Cell.layer` 判别值变更在 v0.4 注记「旧 v0.2 占位数据不兼容」，并让 `wb_save`/`wb_net` 复核序列化读端 | ✅ 已裁（采纳） |
| **C-05** | `Phase` 两种 | `wb_core::sys::Phase`（8 阶段）vs `wb_sim::phase::Phase`（8 阶段 + `to_core/from_core`；`fix/arch-passgrid-cell-fix` 仅改常量为 `TimeConsts`，未合并枚举） | 同 crate 外两份同名枚举 | 裁：`wb_core::sys::Phase` 为唯一规范，`wb_sim::phase::Phase` 改为 `pub use wb_core::sys::Phase`（或保留别名+deprecated），由 `arch-p0-types-unify` 执行；不入 R0 v0.4 四表 | ✅ 已裁（采纳） |
| **C-06** | `Q12` 两种 | `wb_core::fixed::Q12` vs `wb_data::q12::Q12`（serde 另起 + `to_core/from_core`）；`prototype/creature-interaction-lab` 已按 Q12 整数（raw∈[0,4096]）落内容 `social`；`wb_api::EntityExtView.health_q12` 为 `u16`（0..=4096） | 两份定点类型 + 内容 schema 口径 | 裁：`wb_data::q12::Q12` 改为 `wb_core::Q12` 的 serde newtype（单一算法）；内容 schema 固定 Q12 整数 raw∈[0,4096]；由 `arch-p0-types-unify` 执行 | ✅ 已裁（采纳） |
| **C-07** | `DataHash` 口径与 `rule_hash` | `C-03/SAVE-04`（`data_hash`/`content_hash`）vs `C-03/SAVE-03`（`rule_hash`）vs `wb_data::ContentHashes{source_hash,data_hash,rule_hash}` vs `wb_world::gen::hash::Hasher256`（生成期草案 256 位，非 blake3）vs `GEN_VERSION=2`；`wb_data/Cargo.toml` 仍直依赖外部 `blake3 = "=1.8.9"`（M-14 open） | 哈希口径/算法未单源 | 裁：段 4 = `data_hash`（blake3-256，最终内容态）；段 3 = `rule_hash`；`gen_content_hash` 仅 03 `WorldHeader` 展示/同版本比对、不硬拒绝；`wb_data` 切 `wb_core::blake3`、`Hasher256` 切 blake3 + bump `GEN_VERSION` 重录金值（另立任务） | ✅ 已裁（采纳） |
| **C-08** | `PowerHandler` 是否保留 `apply` | `V04-V006`/`V04-40`（移除 `apply`，只读 `preview`/`resolve`）vs `feat/i6-powers-handlers` 报告 §2.1（`apply(&mut dyn PowerHost, op, tick)` 默认实现 + `PowerHost` + `PowerEffects`/`Resolution`/`PowerPreview` 落地）vs R0 `TYPE-05` 仍列 `apply(&self, ...)`；`impl-review-v0-01` P2-4：`WB_API_VERSION` 仍 1 | 契约方向相反（删方法 vs 改签名） | 裁：采纳 `V04-49` 签名（`preview`/`resolve`/`apply(&mut dyn PowerHost)`，`preview=resolve=apply` 同源），`V04-40` 的「移除 apply」标 superseded；`CommandSink` 保留；裁 `WB_API_VERSION` 保持 1（1.0 前占位期，注 `[CONTRACT-CHANGE]`）或 bump major，并同步 R0 `TYPE-05` 与指南 §G6/§71 | ✅ 已裁（总则 1 微调）：`PowerHandler` 最终形态 = `preview` + `resolve` + `apply(&mut dyn PowerHost)`，preview=resolve=apply 同源；`V04-40`「移除 apply」标 superseded；`WB_API_VERSION` 保持 1（1.0 前占位期，`wb_api` 文档注 `[CONTRACT-CHANGE]`）；同步 R0 `TYPE-05` 与指南 §G6/§71。 |
| **C-09** | `CommandKind` 范围 | `wb_api` main（仅 `Power(PowerOp)`）vs `feat/v0-01`（仅 `Power` + `CommandSink`）vs `feat/i6-powers-handlers`（15 变体 + codec）vs i3-wbnet 已合 main 用 `PlayerOp::Time`+`TimeCtrl`/`TimeControlChannel`（P1-3 偏离）vs `V0_PLAYABLE_SLICE`「V0 无需扩展 CommandKind；速度/暂停/逐步是会话控制」vs `R0-OPEN-10`「`Change`/`CommandKind` 边界」 | 变体集与时间控制路径不一致 | 裁：采纳 15 变体 + `Command::encode/decode`（`V04-48`）；`wb_net` 时间控制迁移到 `CommandKind::{Pause,Step,Speed}`（或保留 `TimeCtrl` 并在 23 章登记偏差）；`CommandSink` 作为 UI 唯一命令出口保留 | ✅ 已裁（总则 2 微调）：`CommandKind` 15 变体 + `Command::encode/decode` 进 v0.4；`wb_net` 的 `TimeCtrl` 允许作为**已登记偏差**保留在 23 章 §2.2/§2.5（迁移到 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞）；`CommandSink` 作为 UI 唯一命令出口保留。 |
| **C-10** | `TickClock` 放置与丢弃策略 | `wb_api::session::TickClock`（约 130 行具体实现；超 `MAX_CATCHUP` 丢弃、`last_due` 报告）vs `ARCHITECTURE_LAYERING_GUIDELINES` G6「`wb_api` 纯类型+trait 无实现」/`V0_PLAYABLE_SLICE` §3.2 ③「放 `wb_app::session` 或 `wb_sim::session`」；审校 P2-5：暂停态逐步 `last_due=0` 而返回 1；P2-7：`TickClock` 与 `GameSession` 各持一份 speed/paused/step | 架构纯度例外 + 状态双份 + 报告瑕疵 | 裁：接受 `TickClock` 作为「纯整数宿主表现节奏层」例外留在 `wb_api::session`（不进哈希/存档/回放），并在 v0.4 `V04-35` 写明**丢弃策略**（超上限不累积欠账）；修暂停逐步 `last_due` 报告；`GameSession` 控制状态以 `TickClock` 或会话为准（单一真源） | ✅ 已裁（采纳） |
| **C-11** | 存档端口双 trait / `SaveMetaView` 缺字段 / `TerrainPlane` 布局 | `SessionSaveSource::write_sections(&self, out)`（v0-01）vs `SaveSectionProvider::write_sections(&self, tick, out)`（R0 `TYPE-20`）；`SaveMetaView` 缺 `rule_hash`/`epoch`/`seq`/`highwater`；`TerrainPlane.hot` 行主序 16 B/格 vs `wb_save` 18A 16 平面；`warm: Vec<u8>` 未定义（18B 稀疏块）；18C 无落点；`SectionWriter::write_section(id, payload)` 无 version/flags | 同角色两 trait + 字段/布局缺口 | 裁：`V04-38` 增补 `SaveMetaView{rule_hash, epoch, seq, highwater}`；明确 `SessionSaveSource` 与 `SaveSectionProvider` 分工（前者会话级、后者段级）或合并；`TerrainPlane` 布局 owner 定 `wb_world`（`wb_world` 提供 `TerrainBase` 平面互转）；`SectionWriter` 补 version/flags；在 v0.4 注记，V0-03 合并前闭合 | ✅ 已裁（采纳） |
| **C-12** | `EntityExtView` 字段集与解析表 | `V04-V005` 候选表未列 `reason/target/sex/name_key`（报告 §2.5 实际有 13 字段）；`EntityExtView.needs[4]` vs `wb_sim::life::Needs` 6 项 Q12；`ContentBundle` 无 names/actions/reasons/anims 表；`name_key: u32` vs `LocaleKey` | 候选描述缺口 + 解析表缺口 | 裁：`V04-39` 按 13 字段精确登记；`needs[4]` 槽位/量化（如 `q12 >> 4`）与 `ContentBundle` 解析表在 V0-04/V0-06 补（P1-3），不阻塞 v0.4 登记 | ✅ 已裁（采纳） |
| **C-13** | `GEN_HISTORY` 槽 16 | R0 v0.3.2 已登记 `StageSeeds[16]=GEN_HISTORY`（`R0-DEC-24`/R2I-0175）vs `V04-02` 称「已在 v0.3.2 登记，v0.4 仅确认」vs `r2-group-b` D-B4（A：登记槽 16 并保留与 03 `reject_attempt` 两套独立；B：统一重试链）vs game main `StageSlot` 仍 0–15（patrol-f P1-15/D2） | 已登记但实现未落 + 派生式待裁 | 裁：维持 D-B4 选项 A（地形重试与历史 Genesis 独立、分别入 `gen_meta`）；v0.4 仅确认语义；实现任务 D2 补 `StageSlot 16` | ✅ 已裁（采纳） |
| **C-14** | `gen_meta` 键集合 | `V04-01` 列 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`；`impl-review-i6-seedshare-v2` P2-4：`to_gen_meta_pairs` 6 键仅 `seed_schema` 在候选，`seed_gen_version` 重复 `gen_version`，`seed_card` ~2 KB 入库，文本键值对 vs 18D 二进制；`V04-07` 增 `lab_profile_id` | 键名/类型/缺省/编码不一致 | 裁：`V04-64` 给出 canonical 键集合与二进制编码；删重复 `seed_gen_version`（复用 `gen_version`）；`seed_card` 不入 `gen_meta`（或另置段 1 meta）；缺省哈希用零值而非空串；旧档缺省兼容 | ✅ 已裁（采纳） |
| **C-15** | `Chunk` 156 B vs 168 B | `C-04/MEM-05` 块元数据 156 B/块（名义）vs 03:271/899 实测 168 B + `size_of::<Chunk>()` 断言；02:209/260 仍 156 B；D-A7⑨ 建议 168 或压紧 | 名义值 vs 实际结构 | 裁：v0.4 将 `C-04/MEM-05` 改 **168 B/块**（并注「旧 156 B 为名义值」），02/03/13/PB 同步；不压紧（避免改字段布局与金值） | ✅ 已裁（采纳） |
| **C-16** | 水标志运行期口径 | `C-01/INV-04` 仅 `flags.FRESH` 仅当 `water>0`（生成器/编辑例外按 03）vs main `Chunk::set_water(0)` 保留 `BRACKISH/LAKE_OUTLET`（`edit/tests.rs:402` 固化）vs `PipelineSim` kind 6 私清三标志 vs `wb_save::fixture::TestSim` 不清 → 同一 `NWRP` 在两 `ReplaySim` 结果不同 | 生成期不变量 vs 运行期编辑口径分裂 | 裁：采 `V04-56` 推荐「运行期 `set_water(0)` 清 `FRESH\|BRACKISH\|LAKE_OUTLET`（`Chunk::set_water` 与 `edit::SetWater` 同源）」；`ReplayCommand` kind 1..6 收敛单一实现；若保留 `BRACKISH`，则把 `flags_water_required` 降为生成期检查并写进 `C-01/INV-04` 注 | ✅ 已裁（采纳） |
| **C-17** | `EcoDynamic.recover` 语义 | R0 `C-01/W-01`：`recover`=恢复剩余季度（0–20，100 tick/季，`recover>0` 阻挡相变）vs `feat/i6-eco`：`recover`=立地/目标植被量 0–255（`fauna.rs:399-414,575-604,988-1024`）；`aux` 第三字节（R0-OPEN-03 未分配）被 `SetFertility` 启用 | 合同语义被实现复用 | 裁：**驳回改合同**（保持 `recover` 0–20），植被量入冷侧表或经裁后回写 `veg`；`aux` 子编号待启用时再登记；`feat/i6-eco` 合并前按此修 | ✅ 已裁（采纳） |
| **C-18** | 分支存档字段 / `KeyframeRef` 语义 | I-06 verdict P1（`BranchMeta`/delta/`base_state_hash`）vs 12 §10.5 提案（`BranchMeta{branch_id, parent_world_id, parent_tick, parent_world_hash, label, created_tick}`；段 1 meta JSON 或 TOC 新段）vs `feat/i6-timeline` 已合 main（`BranchNamespace`/`BranchMeta` encode/decode，`NotImplemented` 标注；`impl-review-i6-timeline` P2-7：`KeyframeRef.blob_offset` 是 arena 索引偏移而报告称文件偏移预留；`BranchMeta` 字段与草案 12 §10.5 不一致） | 字段/偏移语义不一致 | 裁：v0.4 以 12 §10.5 字段为准登记 `BranchMeta`/`BranchId`/`BranchDelta`/`base_state_hash`（`V04-58`），明确 `KeyframeRef` 偏移语义（文件偏移 vs 记录索引）与「delta >25% 全量再锚定」；命名空间建议复用段 1 `header_toc` 可选 meta JSON（不占 0–22 段号） | ✅ 已裁（采纳） |
| **C-19** | `Pressure` / 压力口径（任务提示核对项） | 19 章 `PhaseThreshold::{HighTemp,LowTemp,HighPressure,LowPressure}` / `PhasePressure`（v1 一律 `None`，`NO_PRESSURE=i32::MIN` 禁用）vs 04 章 `PressureKind{Metabolism,ThermoTolerance,EnergyCost,PlantFood,PreyFood,Predation,Disease}`（生态位权重，7 值）vs R0 无 `Pressure` 字段 | 同名不同义（非 R0 冲突） | 裁：R0 v0.4 不新增 `Pressure` 字段；19 章压力相变保持 v1 禁用；04 `PressureKind` 与 19 `PhasePressure` 在 27 章术语表加消歧注（不同对象） | ✅ 已裁（采纳） |
| **C-20** | `FaithState.favor` vs `FaithWorld.favor` | 08 `FaithState.favor` vs 21 `FaithWorld`（B-10/D-B2 选项 A）；`R0-DEC-06` 未写明权威 | 双份同入哈希风险 | 裁：`FaithWorld` 唯一权威、`FaithState.favor` 仅投影不入哈希（`V04-59`），`R0-DEC-06` 补一句 | ✅ 已裁（采纳） |
| **C-21** | `Receipt` 同名 | 07 保管 `Receipt` vs `wb_api::Receipt`（D-A4：建议 07 改名 `CustodyReceipt`，R0 不涉；若选 A 保留并强制限定「07 保管回执」） | 同名异义 | 裁：采 D-A4 选项 B（07 改名 `CustodyReceipt`），R0 不改类型（`V04-65` 纯章内）；不纳入 v0.4 四表 | ✅ 已裁（采纳） |
| **C-22** | 确定性层级/模拟档位旧名 | 02/12/13 旧 `L1/L2/L3` vs `DetL1/DetL2/DetL3`；`L0–L3` vs `LOD0–LOD3`（A2-05 已修 12/02/vol） | 旧名残留（已在 R-7③ 候选） | 裁：随 `V04-31`（R-7③）正式统一，旧称仅别名；各章已由 fix-r2-a 改完 | ✅ 已裁（采纳） |
| **C-23** | `SimDriver::state_hash() -> u64` | `feat/arch-sim-composition-root` `wb_api/src/sim.rs` 返回 `u64` vs R0 `C-03/TYPE-17` `StateHash` / 指南建议 `state_hash() -> wb_api::StateHash` | 分支实现与契约类型不一致 | 裁：合并前将 `SimDriver::state_hash` 改为 `wb_api::StateHash`（或注明过渡 `u64` 并挂 TODO），`V04-45` 登记时按 `StateHash` 写 | ✅ 已裁（采纳） |
| **C-24** | `wb_arena`/3 哈希角色/命名空间（任务提示核对项） | `V04-11…16`（I-09）均「V2 候选·门控未过不启动」vs 主线 `wb_sim`/`wb_world` 不得依赖 `wb_arena`；`wb_script` 保持保留不建；`BUD-SCRIPT=0` | 非冲突（一致：不进主线） | 裁：维持 E 组（不进 v0.4）；`V04-13` 3 个哈希角色仅 V2 候选层登记；主线巡检继续门禁 `cargo tree -p wb_sim` 不得出现 `wb_arena`/`wasmi` | ✅ 已裁（采纳）：维持 E 组（不进 v0.4）；`wb_arena` 3 哈希角色仅 V2 候选层；主线巡检门禁 `cargo tree -p wb_sim` 不得出现 `wb_arena`/`wasmi`。 |

> **矛盾/待裁计数**：上表 24 条中，真正需主进程在 v0.4 发布前裁决的 **18 条**（C-01…C-18、C-20、C-23 中的 18 条；C-19/C-21/C-22/C-24 为核对项/一致项或仅章内）。其中**编号撞号** 1 条（C-01）、**术语/字段名冲突** 3 条（C-02/C-04/C-07）、**归属/副本冲突** 3 条（C-03/C-05/C-06）、**接口方向冲突** 3 条（C-08/C-09/C-10）、**缺口/口径冲突** 5 条（C-11/C-12/C-13/C-14/C-15）、**实现 vs 合同** 3 条（C-16/C-17/C-18）。

---

## 4. 建议的 v0.4 分组发布清单

> 原则：**A 组**随 v0.4 一次性发布（核心契约/勘误/类型登记，关闭现有 P0/P1 悬空引用）；**B 组**随对应代码分支合并时纳入（路径/类型/分支字段，避免契约先行但无实现）；**C 组**预算与验收（R-1…R-9 已裁，可随 v0.4 发布，代码优化另列任务）；**D 组**内容与实验（I-07/I-08 P1 等，延后，不阻塞 V0/V1）；**E 组** V2 门控（I-09 等，不进 v0.4）。

> **主进程裁决（2026-12-18，`synthesis/qa/master-rulings-r0-v04.md`）**：**A 组 / B 组 / C 组全部纳入 v0.4（已裁）**；**D 组维持延后**（不阻塞 V0/V1）；**E 组维持不进 v0.4**。发布节奏：v0.4 在 **V0 垂直切片合并稳定后** 由 `doc-r0-v04-publish` 一次性发布（届时 `CONTRACTS-R0.md` 从 v0.3.2 升 v0.4，纳入以下 65 条已裁条目）；本裁决先冻结口径、不立即改版本号。派生任务见 §4.7。

### 4.1 A 组：核心契约（纳入 v0.4；✅ 已裁）

| 编号 | 条目 | 理由 |
|---|---|---|
| `V04-05` | 术语 `gen_content_hash` | ✅ 已裁（C-02/C-07/Q-02）：消歧 03 `WorldHeader.content_hash`（改名/加注 `gen_content_hash`）与段 4 `data_hash`；无风险 |
| `V04-31` | R-7 R0 残留收口（GATE-03/GATE-15 cadence、B 编号、DetL、stream_ctr、768 B 确认、流场 1 片、过绘分档、18B/18D） | ✅ 已裁（采纳）：关闭 R0 内部自相矛盾（patrol-f P0-01）与各章回写 |
| `V04-35` | `wb_api::session`（含 `TickClock` 丢弃策略、`MAX_CATCHUP=4`、`SPEED_LEVELS`） | ✅ 已裁（C-10/Q-07）：`TickClock` 作为「纯整数宿主表现节奏层」例外留在 `wb_api::session`（不进哈希/存档/回放）；写「超上限丢弃、不累积欠账」；修暂停逐步 `last_due`；控制状态单一真源；解除 V0-02/03/08/09 契约阻塞 |
| `V04-36` | `wb_api::chronicle` | V0-17 依赖；只读 ViewModel |
| `V04-37` | `wb_api::content` 扩展 | V0-04 依赖；`ContentSource` I/O 边界 |
| `V04-38` | `wb_api::save`（+ P1-1/P1-2 修订：`rule_hash`/布局/职责） | ✅ 已裁（C-11/Q-08）：`SaveMetaView` 补 `rule_hash/epoch/seq/highwater`；`SessionSaveSource`（会话级）/`SaveSectionProvider`（段级）明确分工；`TerrainPlane` owner=`wb_world`；`SectionWriter` 补 version/flags；V0-03 合并前闭合 |
| `V04-39` | `EntityExtView` + `WorldView::entity_ext`（13 字段） | ✅ 已裁（C-12）：按 13 字段精确登记；`needs[4]` 槽位/量化与 `ContentBundle` 解析表在 V0-04/V0-06 补（不阻塞 v0.4 登记） |
| `V04-40` | `CommandSink` 新增（`PowerHandler` 部分并入 `V04-49`） | UI 唯一命令出口 |
| `V04-41` | `content_hash=data_hash` 口径 + `world_id` 小端互转 | 统一哈希口径 |
| `V04-46` | `HashCadence` 单源 + `wb_api` 重导出 + 删 `wb_net` 副本 | ✅ 已裁（C-03/Q-03）：规范类型 `wb_core::hash::HashCadence`；`wb_api` `pub use` 重导出；删 `wb_net` 本地副本；M-14 单源，消除 `HashCadence` 三形状 |
| `V04-48` | `CommandKind` 15 变体 + `Command::encode/decode` + 辅助类型 | ✅ 已裁（C-09/Q-06、总则 2）：15 变体 + codec 进 v0.4；`wb_net` `TimeCtrl` 作为已登记偏差保留在 23 章 §2.2/§2.5（迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞）；`CommandSink` 保留为 UI 唯一命令出口 |
| `V04-49` | `wb_api::power` 契约补全（`PowerEffects`/`PowerPreview`/`Resolution`/`PowerHost`/`PowerHandler`） | ✅ 已裁（C-08/Q-05、总则 1）：`PowerHandler` = `preview`/`resolve`/`apply(&mut dyn PowerHost)`，preview=resolve=apply 同源；`V04-40`「移除 apply」superseded；`WB_API_VERSION` 保持 1 + `wb_api` 文档注 `[CONTRACT-CHANGE]` |
| `V04-50` | `WorldView` 默认方法 + `HazardView` | 向后兼容；UI/渲染读灾害 |
| `V04-51` | `EventKind` Power 事件 + `PowerState` 16C | 神力事实/存档 |
| `V04-52` | `TYPE-36` `ArtDef`/`SpeciesArt` | ✅ 已裁（C-01/Q-01）：`TYPE-36=ArtDef/SpeciesArt`；关闭 20/22/25 9 处 `TYPE-59` 伪引用（P0） |
| `V04-53` | `TYPE-37` `OverlayOp`/`PatchOp` | ✅ 已裁（C-01/Q-01）：`TYPE-37=OverlayOp+PatchOp`；关闭 02/23 待登记（D-A7/A2-25） |
| `V04-54` | `SAVE-21` `NarrativeLog` 侧车注 | ✅ 已裁（采纳）：关闭 DIF-11/A2-13（D-A5 选项 A） |
| `V04-55` | `Chunk` 156→168 B（`C-04/MEM-05`） | ✅ 已裁（C-15/Q-13）：改 **168 B/块**（注「旧 156 B 为名义值」），不压紧；02/03/13/PB 同步；关闭名义/实际不一致（A2-17/D-A7⑨） |
| `V04-56` | `C-01/INV-04` 水标志运行期口径 | ✅ 已裁（C-16/Q-10）：运行期 `set_water(0)` 清 `FRESH\|BRACKISH\|LAKE_OUTLET`（`Chunk::set_water` 与 `edit::SetWater` 同源）；`ReplayCommand` kind 1..6 收敛单一实现 |
| `V04-63` | Doom 命名统一 + `EventKind` story-visible 词表 | ✅ 已裁（采纳）：术语/命名收口（D-A7⑦⑧），仅命名统一不改语义 |

### 4.2 B 组：类型与路径（纳入 v0.4；✅ 已裁，随代码合并纳入）

| 编号 | 条目 | 随附代码 |
|---|---|---|
| `V04-02` | 槽 16 `GEN_HISTORY` 确认 + `genesis_spec_hash` 关联 | ✅ 已裁（C-13）：维持 D-B4 选项 A（地形重试与历史 Genesis 独立，分别入 `gen_meta`）；实现任务 `gen-history-slot16`（`StageSlot 16`） |
| `V04-42` | `wb_api::path`（`PassGrid` 等） | ✅ 已裁（采纳）；`fix/arch-passgrid-cell-fix`（`f9c6a06`） |
| `V04-43` | `wb_api::Layer` 六层 + `FieldLayer` 别名 | ✅ 已裁（C-04/Q-04）：六层 `Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`；`wb_world::terrain::Layer`→`FieldLayer`（保留别名）；v0.4 注记「旧 v0.2 占位数据不兼容」，`wb_save`/`wb_net` 复核读端；`fix/arch-passgrid-cell-fix`（`f9c6a06`） |
| `V04-44` | `wb_api::Cell` 方法 + 坐标适配 + `TraversalLayer::to_api_layer` | ✅ 已裁（采纳）；`fix/arch-passgrid-cell-fix`（`f9c6a06`） |
| `V04-45` | `wb_api::sim`（`SimDriver`/`SimControl`/`SimParams`/`StepReport`/`TraceEvent`） | ✅ 已裁（C-23/Q-14）：已合 main `53b5d43`（原 `050fb27`）；`SimDriver::state_hash()` 返回 `wb_api::StateHash`（过渡期用 `u64` 须挂 TODO） |
| `V04-47` | `wb_core::time::TimeConsts` 登记 | ✅ 已裁（采纳）：已在 main；`wb_sim::phase` 改引在 passgrid 分支 |
| `V04-57` | `EcoDynamic.recover`/`aux`（驳回改合同） | ✅ 已裁（C-17/Q-11）：驳回改合同，`recover` 保持 0–20（恢复季度），植被量入冷侧表（`veg/target_veg`）；`aux` 启用时再登记；`feat/i6-eco` 合并前按此修（`i6-eco-fix` 已按此修） |
| `V04-58` | I-06 分支字段 `BranchId`/`BranchMeta`/`BranchDelta`/`base_state_hash` | ✅ 已裁（C-18/Q-12）：以 12 §10.5 字段为准；明确 `KeyframeRef` 偏移语义；delta >25% 全量再锚定；段 1 `header_toc` 可选 meta JSON（不占 0–22 段号）；`lab` 复用 `branches` 命名空间；`feat/i6-timeline` 已合 main；P1 接线待做 |
| `V04-59` | `FaithWorld`/`FaithState` favor 权威 | ✅ 已裁（C-20/Q-15）：`FaithWorld` 唯一权威、`FaithState.favor` 仅投影不入哈希；章内 + 实现 |
| `V04-60` | `IgniteCause`/`ExtinguishReason` 变体全集 | ✅ 已裁（采纳）；`arch-p0-types-unify` |
| `V04-61` | `R0-OPEN-10` 子区名 + `OreVein`/`WorldHeader` 入哈希确认 | ✅ 已裁（Q-16）：`OreVein` 入 `world_hash`；`WorldHeader` 仅 `data_hash`；`PendingBridge` 归 18C/瞬态；`wb_save` 后续 |
| `V04-62` | `SiteCandidate`/`WorldMap.sites` 入档口径 | ✅ 已裁（采纳）：生成/存档后续 |

> **C-05/C-06 类型统一（✅ 已裁，不入 R0 v0.4 四表）**：`wb_core::sys::Phase` 为唯一规范（`wb_sim::phase::Phase` 改为 `pub use`/别名 + deprecated）；`wb_data::q12::Q12` 改为 `wb_core::Q12` 的 serde newtype（单一算法），内容 schema `social` 固定 Q12 整数 raw∈[0,4096]；由 `arch-p0-types-unify` 执行。

### 4.3 C 组：预算与验收（纳入 v0.4；✅ 已裁，随 v0.4 发布）

| 编号 | 条目 | 状态 |
|---|---|---|
| `V04-25`…`V04-30`、`V04-32`、`V04-33` | R-1…R-6、R-8、R-9（2b/ENV-02、BUD-GEN、生态子预算、4u 配额、PATH-01、EV-P 映射、渲染容差、8 MiB/快照/重连；R-7 见 A 组 `V04-31`） | ✅ 已裁（采纳）：纳入 v0.4；文档已同步；R0 表行在 v0.4 发布时回写；代码优化另列任务 |
| `V04-34` | `V04-ONB-01` 首小时验收族 | 注记类；✅ 已裁（Q-19）：`V0_PLAYABLE_SLICE` §6.2 #8 第一权威；M9 必测 ONB-01…08/11/12 子集；toast 3；V0 子集待验 |
| `V04-17` | CE-01 守恒账本门禁 | ✅ 已裁（采纳）：纳入 v0.4（新增门禁号待发布时分配） |
| `V04-18` | CE-02 进程隔离确定性 + `split_turn` | ✅ 已裁（采纳）：纳入 v0.4 |
| `V04-19` | CE-03 周期折叠计数等价 | ✅ 已裁（采纳）：纳入 v0.4 |
| `V04-20` | CE-04 展示型编年史缓冲边界 | 注记类；✅ 已裁（采纳） |
| `V04-21` | CE-05 声明顺序 = RNG 抽取顺序 | 注记类；✅ 已裁（采纳） |
| `V04-24` | CE-08 `PRECISION_PROFILE` | P2 可选；✅ 已裁（采纳） |

### 4.4 D 组：内容与实验（✅ 已裁：延后，不阻塞 V0/V1）

| 编号 | 条目 | 说明 |
|---|---|---|
| `V04-01` | `gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema` | 随 I-07 P1 |
| `V04-03` | `WorldSeedDoc` 类型（建议改号 `TYPE-38`） | 随 I-07 P1；✅ 已裁（C-01/Q-01）：改号 `TYPE-38`（随 I-07 P1 延后） |
| `V04-04` | 段 1 `header_toc` `passport` meta | 随 I-07 P1；`data_hash`/`gen_content_hash` 分列 |
| `V04-06` | `wb_headless seed` 职责注记 | 注记类；✅ 已裁（Q-20）：P0 收尾不依赖 v0.4，单列实现任务 |
| `V04-07` | `gen_meta` `lab_profile_id` + 闭集 `LabProfile` | 随 I-08 P1 |
| `V04-08` | 实验档独立命名空间/存档槽 | 随 I-08 P1；✅ 已裁（Q-12）：`lab` 复用 `branches` 命名空间（不占 0–22 段号） |
| `V04-09` | `lab_run` 存档类型（二选一） | 随 I-08 P1；✅ 已裁：延后（与 `V04-08` 一并随 I-08 P1 处理） |
| `V04-10` | 内容版本化字段 `lab_profile_version`/`content_schema_version` | 注记类 |
| `V04-22` | `GovernmentKind`/`LawKind`（若首版纳入） | 不阻塞 T3 |
| `V04-23` | `Claim`/`RoyalMarriage`/`TreatyKind` 五类 | 延后 |
| `V04-64` | `gen_meta` 键集合对齐 | ✅ 已裁（C-14/Q-09）：与 `V04-01` 一起；canonical 键集 + 二进制编码；删 `seed_gen_version`（复用 `gen_version`）；`seed_card` 不入 `gen_meta`；缺省哈希用零值；旧档缺省兼容 |
| `V04-65` | R2-A 纯章内项 | ✅ 已裁（C-21）：维持驳回（不入 R0 v0.4；07 改名 `CustodyReceipt` 为章内） |

> D 组全部条目 **✅ 已裁：延后**（不阻塞 V0/V1；随 I-07/I-08 P1 或后续版本纳入；本裁决先冻结口径）。

### 4.5 E 组：V2 门控（✅ 已裁：不进 v0.4）

| 编号 | 条目 | 门控 |
|---|---|---|
| `V04-11`…`V04-16` | I-09 竞技场：`wb_arena` crate、类型/命名空间、3 个哈希角色、确定性语义、`BUD-ARENA`/`GATE-ARENA`、内容包治理 | ✅ 已裁（C-24/Q-17）：维持 **E 组不进 v0.4**；3 个哈希角色仅 V2 候选层；五道门控未过不启动（V0/V1 可玩闭环稳定、R0 v0.4 已发布并明确竞技场类型/命名空间/哈希角色、闭集规则语言与沙箱审校、性能/确定性/哈希通过、主进程批准 + 巡检无 P0）；`BUD-SCRIPT=0`、`GATE-13` 不改；`wb_script` 保留不建；主线巡检继续门禁 `cargo tree -p wb_sim` 不得出现 `wb_arena`/`wasmi` |

### 4.6 原建议的发布步骤（供主进程；已由 2026-12-18 裁决确认，实际发布由 `doc-r0-v04-publish` 按 §4.7 执行）

1. 主进程审阅本草案，对 §3（C-01…C-18、C-20、C-23）与 §5（Q-01…Q-12）逐条裁决。
2. 按 §4.1（A 组）逐条写入 `CONTRACTS-R0.md` 正文（分配行号/更新 §1–§4 冻结行注记/§6 变更记录/`CONTRACTS-R0-SUMMARY.md`），版本号升 **v0.4**；保留 `V04-01…V04-16` 编号与旧族别名映射表（§2.7）。
3. B 组随对应分支合并时再入正文（或 v0.4 先登记「候选·随代码」占位，不冻结数值）；C 组随 v0.4 同步表行（R-1…R-9 已裁）；D 组列 v0.5/后续候选；E 组维持 V2 候选层。
4. 同步 `GAME_DEV_REQUIREMENTS.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`R2_ISSUES_REGISTRY` 中指向 v0.4 的条目（A2-13/A2-14/A2-17/A2-24/A2-30、C-15、E2-18、D-A5/D-A6/D-A11 等），并跑 `audit_blueprint.mjs --strict`、`verify_all.mjs`、`audit_reports.mjs`。

### 4.7 发布步骤与派生任务（来自 `master-rulings-r0-v04.md` §4）

> 主进程裁决（2026-12-18，`synthesis/qa/master-rulings-r0-v04.md`）：v0.4 在 **V0 垂直切片合并稳定后** 由 `doc-r0-v04-publish` 一次性发布（届时 `CONTRACTS-R0.md` 从 v0.3.2 升 v0.4，纳入 65 条已裁条目）；本裁决先冻结口径，不立即改版本号。派生任务**不阻塞 V0**，按需插入。

**派生实现任务（来自裁决 §4）**

| 任务 | 内容 | 优先级 | 覆盖裁决/条目 |
|---|---|---|---|
| `arch-p0-types-unify` | C-05/C-06/C-03/C-04 等类型单一来源（`Phase`/`Q12`/`HashCadence` 重导出/删 `wb_net` 副本/`Layer` 六层回写） | V0 后 / 若冲突则提前 | C-03/C-04/C-05/C-06、`V04-43`/`V04-46`/`V04-60` |
| `fix-m14-hash-patrol-c`（在飞） | C-07：`wb_data`→`wb_core::blake3`、`HashCadence` re-export、WBH2 显式拒绝 | 在飞 | C-02/C-03/C-07、`V04-41`/`V04-46` |
| `i6-powers-fix`（在飞） | C-08/C-09：`PowerHandler` 统一（V0-01 风格 preview/resolve + `PowerHost` apply）、`CommandKind` 15 变体与 `wb_net` 对齐 | 在飞（V0 阻塞级） | C-08/C-09、`V04-40`/`V04-48`/`V04-49`/`V04-50`/`V04-51` |
| `v0-01-wbapi-fix`（在飞） | C-10/C-11/C-12/C-23：`TickClock` 例外/`last_due`、`SaveMetaView`、`EntityExtView` 13 字段、`state_hash` 类型 | 在飞（V0 阻塞级） | C-10/C-11/C-12/C-23、`V04-35`/`V04-38`/`V04-39`/`V04-45` |
| `gen-history-slot16` | C-13：`StageSlot 16 = GEN_HISTORY` 实现 | V1 | C-13、`V04-02` |
| `water-flag-unify` | C-16：`set_water(0)` 清三标志 + `ReplayCommand` 收敛 | V0 后（金值/回放相关，需重录） | C-16、`V04-56` |
| `doc-r0-v04-publish` | 在 V0 切片稳定后一次性发布 `CONTRACTS-R0.md` v0.4（纳入 65 条已裁） | V0 收尾 | 全部 `V04-01…V04-65` |
| `i6-eco-fix`（已按 C-17 修） | `recover` 保持 0–20、植被量入冷侧表 | 已修（随 `feat/i6-eco` 合并） | C-17/Q-11、`V04-57` |

**docs 同步项（`arch-p0-types-unify` 外；随 v0.4 发布）**

| 同步项 | 内容 | 对应裁决/条目 |
|---|---|---|
| `Chunk 168B` 文档同步 | `C-04/MEM-05` 156→168 B/块（注「旧 156 B 为名义值」）；02/03/13/PB 同步，不压紧；✅ 已执行（docs-chunk168-sync，2026-12-18；含卷册 02/05 42/168/672 KiB） | C-15/Q-13、`V04-55` |
| `wb_net` `TimeCtrl` 偏差登记 | 23 章 §2.2/§2.5 登记 `TimeCtrl`/`TimeControlChannel` 为已登记偏差（迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞） | C-09/Q-06、`V04-48` |
| `TYPE-36/37/38` 修正 | `TYPE-36=ArtDef/SpeciesArt`（关闭 9 处 `TYPE-59` 伪引用）、`TYPE-37=OverlayOp+PatchOp`、`WorldSeedDoc=TYPE-38`（随 I-07 P1 延后）；`V04-03` 改号 | C-01/Q-01、`V04-03`/`V04-52`/`V04-53` |

**在飞任务覆盖关系表**

| 在飞任务 | 覆盖冲突/未决 | 覆盖条目 | 阻塞级别 |
|---|---|---|---|
| `fix-m14-hash-patrol-c` | C-02/C-03/C-07、Q-02/Q-03 | `V04-41`/`V04-46` | 非 V0 阻塞 |
| `i6-powers-fix` | C-08/C-09、Q-05/Q-06/Q-18 | `V04-40`/`V04-48`/`V04-49`/`V04-50`/`V04-51` | V0 阻塞级 |
| `v0-01-wbapi-fix` | C-10/C-11/C-12/C-23、Q-07/Q-08/Q-14 | `V04-35`…`V04-39`、`V04-45` | V0 阻塞级 |
| `arch-p0-types-unify` | C-03/C-04/C-05/C-06、Q-03/Q-04 | `V04-43`/`V04-46`/`V04-60` | V0 后 / 若冲突则提前 |
| `gen-history-slot16` | C-13 | `V04-02` | 非 V0 阻塞（V1） |
| `water-flag-unify` | C-16、Q-10 | `V04-56` | V0 后（金值/回放重录） |
| `doc-r0-v04-publish` | 全部 C-01…C-24 / Q-01…Q-20 | `V04-01…V04-65` | 发布任务（V0 收尾） |


---

## 5. 未决问题列表（2026-12-18 主进程已全部裁决，原“需主进程裁决”）

> 最右列为主进程最终口径（与 `synthesis/qa/master-rulings-r0-v04.md` 一致）。

| 编号 | 未决问题 | 选项/建议 | 关联 | 主进程裁决（2026-12-18） |
|---|---|---|---|---|
| `Q-01` | `TYPE-36/37/38` 归属（ArtDef vs OverlayOp+PatchOp vs WorldSeedDoc） | 建议 36=ArtDef、37=OverlayOp+PatchOp、38=WorldSeedDoc | C-01、`V04-03`/`V04-52`/`V04-53` | ✅ 已裁：36=ArtDef、37=OverlayOp+PatchOp、38=WorldSeedDoc。 |
| `Q-02` | 段 4 主名与别名（`data_hash` vs `content_hash`）与 `SaveMetaView.rule_hash` 补字段 | 建议段 4 主名 `data_hash`，`content_hash` 仅别名；`SaveMetaView` 补 `rule_hash`/`epoch`/`seq`/`highwater` | C-02、C-07、C-11、`V04-38`/`V04-41` | ✅ 已裁：段 4 主名 `data_hash`（`content_hash` 别名）；`SaveMetaView` 补 `rule_hash/epoch/seq/highwater`。 |
| `Q-03` | `HashCadence` 归属与 `wb_net` 本地副本 | 建议 `wb_core::hash::HashCadence` 唯一 + `wb_api` 重导出 + 删 `wb_net` 副本 | C-03、`V04-46` | ✅ 已裁：`wb_core::hash::HashCadence` 唯一 + `wb_api` 重导出 + 删 `wb_net` 副本。 |
| `Q-04` | `Layer` 六层判别值变更（`Sky 1→5`、`Cave 2→4`）的存档/回放兼容 | 建议随 v0.4 注记「旧 v0.2 占位数据不兼容」；`wb_save`/`wb_net` 复核读端 | C-04、`V04-43` | ✅ 已裁：v0.4 注记旧 v0.2 占位数据不兼容；`wb_save`/`wb_net` 复核读端。 |
| `Q-05` | `PowerHandler` 契约方向（`V04-V006` 移除 apply vs i6-powers-handlers 的 `apply(&mut dyn PowerHost)`） | 建议采纳后者（`V04-49`），`V04-40` 标 superseded；`WB_API_VERSION` 保持 1（注 `[CONTRACT-CHANGE]`）或 bump major | C-08、`V04-40`/`V04-49` | ✅ 已裁（总则 1）：采纳 `V04-49`（preview/resolve/apply(`&mut dyn PowerHost`)）；`V04-40` superseded；`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]`。 |
| `Q-06` | `CommandKind` 15 变体是否进 v0.4；`wb_net` `TimeCtrl` 是否迁移到 `CommandKind::{Pause,Step,Speed}` | 建议进 v0.4；`wb_net` 迁移或登记偏差（23 §2.2/§2.5） | C-09、`V04-48` | ✅ 已裁（总则 2）：15 变体进 v0.4；`wb_net` `TimeCtrl` 登记偏差保留，迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化。 |
| `Q-07` | `TickClock` 放置（`wb_api` 例外）与超上限丢弃策略、暂停逐步 `last_due` 报告 | 建议保留 `wb_api::session` 例外并写「丢弃不累积」；修 `last_due` 报告；控制状态单一真源 | C-10、`V04-35` | ✅ 已裁：`wb_api::session::TickClock` 例外保留（不进哈希/存档/回放）；写「超上限丢弃、不累积」；修暂停逐步 `last_due`；控制状态单一真源。 |
| `Q-08` | `SessionSaveSource` 与 `SaveSectionProvider` 双 trait 合并/分工；`TerrainPlane` 布局 owner | 建议合并或明确分工；布局 owner=`wb_world`；`SectionWriter` 补 version/flags | C-11、`V04-38` | ✅ 已裁：`SessionSaveSource`（会话级）/`SaveSectionProvider`（段级）明确分工；`TerrainPlane` owner=`wb_world`；`SectionWriter` 补 version/flags；V0-03 合并前闭合。 |
| `Q-09` | `gen_meta` 键集合/类型/缺省/编码；`seed_card` 是否入库 | 建议 canonical 键集 + 二进制编码；删 `seed_gen_version`；`seed_card` 不入 `gen_meta` | C-14、`V04-01`/`V04-64` | ✅ 已裁：canonical 键集 + 二进制编码；删 `seed_gen_version`；`seed_card` 不入 `gen_meta`。 |
| `Q-10` | `C-01/INV-04` 水标志运行期口径（清三标志 vs `flags_water_required` 降生成期） | 建议清 `FRESH\|BRACKISH\|LAKE_OUTLET` 并收敛 `ReplayCommand` kind 1..6 | C-16、`V04-56` | ✅ 已裁：运行期 `set_water(0)` 清 `FRESH\|BRACKISH\|LAKE_OUTLET`（`Chunk::set_water` 与 `edit::SetWater` 同源）；`ReplayCommand` kind 1..6 收敛单一实现。 |
| `Q-11` | `EcoDynamic.recover` 语义（合同 0–20 vs 实现 0–255）与 `aux` 子编号 | 建议驳回改合同、保持 0–20；`aux` 启用时再登记 | C-17、`V04-57`、`R0-OPEN-03` | ✅ 已裁：驳回改合同，`recover` 保持 0–20（恢复季度），植被量入冷侧表（`veg/target_veg`）；`aux` 启用时再登记。 |
| `Q-12` | I-06 分支字段登记位置（段 1 `header_toc` 可选 meta JSON vs TOC 新段）与 `KeyframeRef` 偏移语义；`lab` 命名空间是否复用 `saves/branches/` | 建议段 1 meta JSON（不占 0–22 段号）；明确偏移语义；`lab` 复用 `branches` 命名空间（`V04-08` 二选一） | C-18、`V04-08`/`V04-58` | ✅ 已裁：段 1 `header_toc` 可选 meta JSON（不占 0–22 段号）；明确 `KeyframeRef` 偏移语义；`lab` 复用 `branches` 命名空间。 |
| `Q-13` | `Chunk` 156 B vs 168 B | 建议改 168 B（不压紧） | C-15、`V04-55` | ✅ 已裁：`Chunk` 168 B/块（注「旧 156 B 为名义值」），不压紧。 |
| `Q-14` | `SimDriver::state_hash() -> u64` 是否改 `wb_api::StateHash` | 建议改 `StateHash`（或注过渡） | C-23、`V04-45` | ✅ 已裁：改 `wb_api::StateHash`（过渡期用 `u64` 须挂 TODO 并在 `V04-45` 按 `StateHash` 写）。 |
| `Q-15` | `FaithState.favor` vs `FaithWorld.favor` 权威 | 建议 `FaithWorld` 唯一权威、`FaithState` 投影不入哈希 | C-20、`V04-59` | ✅ 已裁：`FaithWorld` 唯一权威、`FaithState.favor` 仅投影不入哈希。 |
| `Q-16` | `R0-OPEN-10` 子区名（16E/18B）与 `OreVein`/`WorldHeader` 入 `world_hash`；`PendingBridge` 归属 | 建议 `OreVein` 入 `world_hash`、`WorldHeader` 仅 `data_hash`；`PendingBridge` 归 18C/瞬态 | `V04-61`、D-A2 | ✅ 已裁：`OreVein` 入 `world_hash`；`WorldHeader` 仅 `data_hash`；`PendingBridge` 归 18C/瞬态。 |
| `Q-17` | `BUD-ARENA`/`GATE-ARENA` 是否只在 V2 候选层；3 个哈希角色是否仅 V2 | 建议维持 E 组不进 v0.4 | C-24、`V04-11…16` | ✅ 已裁：维持 E 组不进 v0.4。 |
| `Q-18` | `WB_API_VERSION` 是否 bump（`PowerHandler::apply` 签名变更） | 建议保持 1 + `[CONTRACT-CHANGE]` 注记（1.0 前占位期），或 bump major 并登记 23 章兼容表 | `V04-40`/`V04-49` | ✅ 已裁（总则 1）：`WB_API_VERSION` 保持 1 + `wb_api` 文档注 `[CONTRACT-CHANGE]`（1.0 前占位期，发布 1.0 时再评估 major）。 |
| `Q-19` | `V04-34` M9 必测 ONB 子集（FHE-R07）与 toast 3 vs 5（FHE-R14）范围冲突 | 建议按 `V0_PLAYABLE_SLICE` §6.2 #8 为第一权威，16 M9 标注子集 | `V04-34`、INBOX FHE 条目 | ✅ 已裁：`V0_PLAYABLE_SLICE` §6.2 #8 第一权威；M9 必测 ONB-01…08/11/12 子集；toast 3。 |
| `Q-20` | `I-07 P0` 收尾项（`wb_headless seed show/check`、4 预设卡公开、perf-regress）与 `V04-06` 注记 | 建议 P0 收尾不依赖 v0.4，单列实现任务 | `V04-06` | ✅ 已裁：I-07 P0 收尾不依赖 v0.4，单列实现任务。 |

> 未决计数：**20 条**（其中需 v0.4 发布前裁决的核心项为 Q-01…Q-12、Q-14、Q-15、Q-16、Q-18 共 17 条；Q-13/Q-17/Q-19/Q-20 为确认/延后项）。**全部 20 条已由主进程 2026-12-18 裁决（`✅ 已裁`，见 `master-rulings-r0-v04.md`）；发布前仍以 `CONTRACTS-R0.md` v0.3.2 为现行权威，v0.4 待 V0 垂直切片稳定后由 `doc-r0-v04-publish` 发布。**

---

## 6. 附：校验与证据索引

- 本草案来源文件（只读）：`synthesis/blueprint/CONTRACTS-R0.md`（v0.3.2，§8/§8.1/§8.2/§8.3/§8.4，1036 行）；`synthesis/qa/master-rulings-r2-perf.md`；`synthesis/ideas/I-06-world-time-machine/verdict.md`、`I-07-world-seed-dsl/verdict.md`、`I-08-evolution-lab/verdict.md`、`I-09-arena-programming/verdict.md`；`synthesis/qa/arch-layering-u38.md`；`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`；`synthesis/qa/r2-group-a-contracts.md`、`r2-group-b-flow.md`、`r2-group-c-perf.md`、`r2-group-e-impl-readiness.md`；`synthesis/qa/fix-r2-{a,c,d,e,residuals,batch,batch2,0026}-log.md`（a 组见 `R2_ISSUES_REGISTRY.md` §11）；`synthesis/qa/patrol-{b,c,d,e,f,g}-*-r1.md`；`synthesis/qa/fix-patrol-f-r1-log.md`；`synthesis/qa/impl-review-v0-01-wbapi-contracts.md` 及 i6-*/i3-*/i5-* 审校；`synthesis/blueprint/SHARED_CONTEXT.md` §15；`synthesis/blueprint/INBOX.md`；`synthesis/ops/game_merge_status.md`、`merge-i1-wbhash-2026-12-17.md`、`merge-i3-wbnet-2026-12-17.md`；game 分支只读报告（`feat/v0-01-wbapi-contracts`、`fix/arch-passgrid-cell-fix`、`feat/arch-sim-composition-root`、`feat/i6-powers-handlers`）与 `git log/branch/ls-tree` 只读检查。
- 本草案**未修改** `CONTRACTS-R0.md`（其当前工作树为 `M` 并发编辑状态，按任务纪律跳过追加引用并记录于日志）；未改其他章节/分册/专题；未读 `repos/`；未改 `workspace/state/*`；未 push。
- 配套文件：`CONTRACTS-R0-v0.4-DRAFT-SUMMARY.md`（摘要）；`synthesis/qa/r0-v04-draft-log.md`（整理日志与自检）。
- 行号/数值以 `CONTRACTS-R0.md` v0.3.2 与各来源落盘版本为准；本草案所有「已落地」为 2026-12-18 只读快照，合并状态以 `git log` 为准。

> **完**。主进程已于 2026-12-18 全部裁决（见 `synthesis/qa/master-rulings-r0-v04.md`）；待 V0 垂直切片合并稳定后由 `doc-r0-v04-publish` 按 §4.7 步骤升 `CONTRACTS-R0.md` v0.4（当前仍 v0.3.2）。
