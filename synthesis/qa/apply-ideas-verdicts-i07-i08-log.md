# Ideas 裁决回填日志 II（apply-ideas-verdicts-i07-i08，2026-12-17）

> 任务：把 I-07（世界种子 DSL / SeedShare / WorldSeedDoc）与 I-08（演化实验室）两份 verdict 回填到蓝图章、R0 v0.4 候选增量、GAME_DEV_REQUIREMENTS 与清单（与 `apply-ideas-verdicts` 对 I-04/05/06 的做法一致）。I-09 仅确认 `ideas.json` 状态（不改其他章节，避免抢跑裁决）。
> 依据（只读）：`synthesis/ideas/I-07-world-seed-dsl/verdict.md`（2026-12-17，采纳 B 分阶段 P0/P1/P2；C 延后；LLM 自由生成驳回）、`synthesis/ideas/I-08-evolution-lab/verdict.md`（2026-12-17，采纳 B 分阶段 P0/P1/P2 门控；维持 EVO 默认关；驳回开放演化）、`synthesis/ideas/I-09-arena-programming/{exploration,debate}.md`（只读，不改）、`CONTRACTS-R0.md` v0.3.2、`SHARED_CONTEXT.md` §15、`GAME_DEV_REQUIREMENTS.md` v2.0。
> 并发说明：编辑期间 `apply-master-rulings-r2`（R0 v0.3.2）、`fix-r2-0026`/`r2-early-review-27`（27 章）、`backfill-ext-civ-evolution`（R0 §8.1 追加）、`game-dev-requirements`（GAME_DEV_REQUIREMENTS v2.0 扩写）等并行改动；本任务只用精确字符串替换/受控小节追加，每次编辑前重读目标区域，未覆盖他人改动（详见 §4）。

## 1. 改动总表（文件 : 行 / 节 / 改什么 / 依据）

| 文件 | 位置 | 改什么 | 依据（verdict 行） |
|---|---|---|---|
| `从零开始…/03-世界生成与地形.md` | L86（§1.2 WorldHeader 后新增 bullet） | **I-07 裁决回填注（Q-07-01）**：`WorldHeader.content_hash` 是生成输出指纹，与 R0 `C-03/SAVE-04` 的 `content_hash` 同名不同义 → 加注 `gen_content_hash`（R0 v0.4 候选；现行字段名不改）；实现 `GEN_VERSION=2`；`content_hash` 仍为草案 `Hasher256`（blake3 未接入）→ 暂只作「可选展示 + 同版本比对」，**不做硬拒绝**（Q-07-02） | I-07 verdict L13, L25, L35, L50–L51 |
| 同上 | L391（§3.2 末尾新增 bullet） | **I-07 回填注**：game 仓实现 `GEN_VERSION = 2`（`wb_world::gen::rng`，splitmix64 口径修正 + 步骤 7 湖溢流点调整后 +1 并重录金值）；代码块示例 `= 1` 为 R1 冻结稿值，R2 以 `GEN_VERSION = 2` 为准；`gen_version` 仍入 `WorldHeader`/`content_hash`/段 18D | I-07 verdict L13, L25, L35 |
| 同上 | L1128–L1137（新增 §7.6.1） | **I-07 裁决回填**：P0 SeedShare v2 完整参数卡（`sea_level_dm`/`wind_belt_mode`/`data_hash`/`tuning_profile`/`enable_prewarm`/`enable_sites` 等，完整哈希不截断；`GenParams ↔ 分享卡 ↔ WorldHeader ↔ gen_meta` 逐字段往返；`wb_headless seed` 输出/解析 JSON；`gen_content_hash` 不硬拒绝）；P1 WorldSeedDoc / 闭集校验 / RulePack 哈希口径（开关进 `data_hash`、效果进 `world_hash`、运行中不可切换）/ Genesis / 本地种子库（需 R0 v0.4 候选，指向 `CONTRACTS-R0.md` §8）；P2 D-lite（闭集 `SeedIntent`，`wb_narrative`，默认关）/每日种子/回执/搜索；C 延后、LLM 自由生成驳回；验收增项 T-WG-33 扩 v2 + T-WG-41…43（`[未运行]`） | I-07 verdict L12–L19, L32–L38 |
| 同上 | L1228（§11.1 T-WG-33 行）、L1236–L1238（新增 T-WG-41/42/43 行） | T-WG-33 加注 I-07 P0：扩为 v2 完整参数卡往返（含缺/越界/未知字段拒绝、旧 `wb1` 兼容提示、`gen_content_hash` 不做硬拒绝）；新增 T-WG-41 SeedShare v2 完整参数卡往返、T-WG-42 RulePack 哈希口径、T-WG-43 WorldSeedDoc 闭集校验（均 `[未运行]`） | I-07 verdict L33, L38 |
| `从零开始…/24-LLM叙述层可选架构.md` | L69（§1.3 合法岗位区新增 D-lite 条目） | **I-07 裁决回填 · 种子卡 / 世界配方分享**：D-lite（P2 可选默认关）LLM 仅输出闭集 `SeedIntent`（`SeedTranslate`，归属 `wb_narrative`，默认关、`effects_enabled=false`、模板 fallback、重试 ≤2、录制入段 22、双 System 隔离 `INV-24-07`）；输出经 03 §7.6.1 `WorldSeedDoc` 闭集校验与确定性生成，不得自由文本直入生成器；种子卡/`WorldSeedDoc`/`RulePack`/本地种子库本身为数据（非 LLM 能力）；驳回 LLM 自由生成种子/世界；测试 `seed_intent_closed_set_only` 等 4 条（`[未运行]`） | I-07 verdict L15, L27, L36, L45 |
| `从零开始…/27-术语表与决策记录索引.md` | L416–L432（新增 §1.3.8 T293–T302，10 条） | **新增术语 II（I-07/I-08）**：T293 WorldSeedDoc / T294 SeedShare v2 完整参数卡 / T295 RulePack / T296 gen_content_hash / T297 每日种子与回执 / T298 SeedIntent（D-lite）/ T299 演化观察台 / T300 条件实验档（LabProfile）/ T301 物种铸造器（Species Forge）/ T302 演化默认关与驳回开放演化；注明 owner/状态/反例 | I-07 verdict L12–L19；I-08 verdict L12–L18 |
| 同上 | L12 数值速览、L239 §1.3 标题、L1541 D-27-01、L1555 M-27-01、O-27-01、L1307 附近「134 条新增术语」 | 计数同步：本章新增术语 **134→144 条**（T159–T292→**T159–T302**；+I-07/I-08 回填 T293–T302 共 10 条）；全局裁决 **65→67 项**（I×6→**I×8**）；`T27-01` 抽 T 编号集合 **1..292→1..302** | I-07/I-08 verdict；D-27-08/D-27-09 既有口径 |
| 同上 | L589 §3.1.5 标题；L600–L601 新增 I-07/I-08 行；L603–L604 新增注 | §3.1.5 扩为 **I-01…I-08**：I-07（B 分阶段 P0/P1/P2；C deferred；LLM 自由生成 rejected）；I-08（B 分阶段 P0/P1；P2 deferred；EVO 默认开 rejected；开放演化 rejected）；新增「注（I-07…I-08 回填）」，注明 I-09 尚无 verdict 不进入本表 | I-07 verdict L10–L19；I-08 verdict L10–L20 |
| 同上 | L1227 GAP-11 行 | 加注 I-07：P0 SeedShare v2 完整参数卡（`T-WG-33` 扩 v2 + `T-WG-41/42/43`，03 §7.6.1）；P1 WorldSeedDoc/RulePack/Genesis/本地种子库（需 R0 v0.4，`CONTRACTS-R0.md` §8） | I-07 verdict L13–L14, L35 |
| 同上 | L1501 §9.4 新增行；调研依据表新增行；§6 注（L1252 附近） | 新增「R2 · Ideas 裁决回填 II（apply-ideas-verdicts-i07-i08）」变更记录行；调研依据新增 `synthesis/ideas/I-07…I-08/verdict.md` 行；§6 注扩为 I-04…I-08、T281–T302、落点章补 03/24/04/20/21/27 | 本次回填 |
| `从零开始…/04-气候与生态.md` | L931–L939（新增 §8.6）；L1371（§12 开放问题 #7） | **I-08 裁决回填**：P0 只读演化观察台（Evolution Observatory，零契约改动、只读派生不入 `world_hash`）；P1 条件实验档（`LabProfile`，独立分支/独立存档命名空间，需 R0 v0.4，`lab_profile_id`/`lab_run` 待定）；P2 铸造器（Species Forge）延后门控；维持 `EVO` 默认关、驳回 EVO 默认开与开放演化；开放问题 #7 改「已裁决 2026-12-17（I-08）」 | I-08 verdict L12–L18, L24–L27, L40–L43 |
| `从零开始…/20-内容数据大全-生物图鉴与交互规则.md` | L846（§7.3 规则后新增 bullet） | **I-08 裁决回填**：`_lineage.ron` 同时是 P0 只读演化观察台谱系树数据源（只读、不进 `world_hash`）；维持 Auto-Evo-lite/`EVO` 默认关；P1 条件实验档（`LabProfile`，R0 v0.4）与 P2 物种铸造器延后门控（首版限模板/部件 + 闭集参数 + 校验 + 内容版本化）；驳回开放演化；`evolve_from` 权威与双向校验不变 | I-08 verdict L12–L18, L24–L27, L32–L33, L41–L43 |
| `从零开始…/21-天气灾害与神话神力.md` | L962–L968（新增 §5.10） | **I-08 裁决回填**：P0 只读演化观察台不是神力、不新增 `PowerOp`/`powers.ron`、不写世界/不进 `world_hash`；P1 条件实验档在独立分支/独立存档命名空间运行（需 R0 v0.4），不经 `POWER` 通道注入主线；P2 铸造器延后门控；维持 `EVO` 默认关（0x0076 `enabled=false` 不变）、驳回开放演化 | I-08 verdict L12–L18, L24–L27, L40–L43 |
| `synthesis/blueprint/CONTRACTS-R0.md` | L955–L972（新增 **§8 v0.4 候选增量（待主进程批准）**） | 10 条候选 `V04-01…V04-10`：`gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`；槽 16 `GEN_HISTORY`（已在 v0.3.2 登记，v0.4 仅确认）；`TYPE-36`（WorldSeedDoc）；段 1 `passport` meta；`gen_content_hash` 术语（Q-07-01）；`wb_headless seed` 职责注记；`lab_profile_id`；实验档独立命名空间/存档槽；`lab_run` 存档类型待定（Q-08-02）；内容版本化字段。**不改版本号**（仍 v0.3.2 权威、未生效），并注明批准须走 §5.3 变更流程 | I-07 verdict L14, L35；I-08 verdict L14, L18, L33, L48 |
| `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` | L25 编号行、L388 §2 标题、L407 F-12、L440 F-35、L668–L676（新增 §2.19 F-187…F-191）、L689–L691 覆盖摘要、L901 §7.1 状态总览、L998 编号规则、UI-SCR-10（L136/L137/L142）、§8.5 变更记录（v2.1） | F-12 / F-35 状态更新为 I-07/I-08 verdict-done（P0 待实现）；新增 F-187 SeedShare v2 完整参数卡（I-07 P0）、F-188 WorldSeedDoc/RulePack/Genesis/本地种子库（I-07 P1，需 R0 v0.4）、F-189 演化观察台（I-08 P0，只读）、F-190 条件实验档 LabProfile（I-08 P1，需 R0 v0.4）、F-191 物种铸造器 Species Forge（I-08 P2 延后门控）；计数 F 186→191（19 组；已实现-最小 51 / 待合 46 / 缺口 94）；UI-SCR-10 改「演化观察台（I-08 P0，只读）」+ 实验档 P1 置灰入口 | I-07 verdict L12–L19；I-08 verdict L12–L18 |
| `synthesis/blueprint/r1-changes/CH-03/04/20/21/24/27.md` | 文末追加「## Ideas 裁决回填（I-07/I-08，2026-12-17，apply-ideas-verdicts-i07-i08）」 | 每章：项/位置/改什么/依据 verdict 行 + audit 前后；与 I-04…I-06 回填的 CH 记录格式一致 | 本次回填 |
| `synthesis/qa/apply-ideas-verdicts-i07-i08-log.md` | 本文件 | 回填日志 | — |

## 2. R0 v0.4 候选增量（`CONTRACTS-R0.md` §8）计数

- 共 **10 条**：`V04-01…V04-10`（新增候选 8 条：`V04-01/03/04/05/07/08/09/10`；确认类 1 条：`V04-02` 槽 16 `GEN_HISTORY` 已在 v0.3.2 登记；注记类 1 条：`V04-06` `wb_headless seed`）。
- 未改 `CONTRACTS-R0.md` 版本号（仍 **v0.3.2** 权威）；未改 §1–§7 任何已冻结行/编号/数值；§8 为「待主进程批准、未生效」清单，批准后走 §5.3 变更流程升 v0.4。
- 注：并发任务 `backfill-ext-civ-evolution` 在本节之后追加了 `### 8.1 ext-research-civ-evolution-sim 回填候选（V04-CE-01…V04-CE-08）`，明确「不改本节 V04-01…V04-10 编号与计数」；两节并存无冲突。

## 3. `ideas.json` 与 I-09（未由本任务改写）

- `workspace/state/ideas.json` 在 2026-12-17 21:31:46（+0800）已被 state steward 并行更新：I-07 `status="adopted_B_staged"`、I-08 `status="adopted_B_staged"`（均含 `note="verdict-done：…"`、`debate`/`exploration`/`verdict`/`verdict_at`）。
- I-09 亦已由主进程在 21:24:46 产出 `verdict.md`，state steward 在 `ideas.json` 记为 `adopted_partial_v2_gated`（含 `verdict`/`verdict_at`/`v2_gates`）；因此「I-09 仅记 exploration-done / debate-running」被更晚的 verdict 取代。本任务**未再修改 `ideas.json`**（避免覆盖 state steward 结果），仅确认 JSON 可解析。

## 4. 跳过 / 未改动项（含原因）

| 项 | 原因 |
|---|---|
| `SHARED_CONTEXT.md` §15 | 子进程不得直接修改本文件（文件头规则）；§15 已读（M-14 哈希单源）仅作依据；裁决同步由主进程处理 |
| `从零开始…/00-总纲要.md` §9 | 任务未要求且 00 正被并行修订；为避免冲突不改（主进程可在 §9 变更记录补一行方向注） |
| `从零开始…/12-确定性存档与重放.md` §10.5 | I-08 独立命名空间/`lab_run` 仅写入 R0 §8 候选与 04 §8.6 引用；12 章未改（避免与并行 R2 修订冲突；`lab_run` 存档类型待定 Q-08-02） |
| `从零开始…/26-Demo与逻辑验证用例集.md` | 任务未要求；新测试 ID（T-WG-41…43 与 I-08 用例）已写入 03/04/27 并在 27 §3.1.5 注明；26 登记留待 26 owner |
| `synthesis/ideas/IDEAS_REGISTRY.md` | 仅登记 I-01…I-03（历史表，未随 I-04…I-06 更新）；本任务沿用 `ideas.json` 为状态真源，不改 registry |
| `workspace/state/directives.csv` | 任务明确「不必动」 |
| 03 §1.2 字段名改名 `content_hash`→`gen_content_hash` | I-07 裁决为「R2 改名或加注」，且 R0 v0.3.x 未冻结改名 → 仅加注，字段名保留（Q-07-01 / R0 v0.4 候选 `V04-05`） |
| 03 §3.2 代码块 `GEN_VERSION = 1` | 冻结稿示例不改，另加回填注说明实现为 2（避免与金值/既有引用冲突） |
| 27 §1.3.7 标题（T281–T292） | 保留为历史小节标题；新增 §1.3.8 承载 I-07/I-08 术语（不重排既有编号） |
| `synthesis/blueprint/CONTRACTS-R0-SUMMARY.md` | 未改（R0 未升版；摘要由 R0 owner 在批准 v0.4 时同步） |

## 5. 校验结果

### 5.1 单章 audit（`node workspace/scripts/audit_blueprint.mjs --doc NN`）改前→改后

| 章 | 改前 | 改后 | 字数（改前→改后） | 说明 |
|---|---|---|---|---|
| 03 | 0E/14W | **0E/14W** | 16907→18870 | 无新增 error/warning；无戳数字 180→219（新段落含数字未加戳，warning 计数未增） |
| 04 | 0E/18W | **0E/18W** | 19043→20270 | 无新增 error/warning |
| 20 | 0E/4W | **0E/4W** | 20760→20984 | 无新增 error/warning |
| 21 | 0E/4W | **0E/4W** | 24136→24489 | 无新增 error/warning |
| 24 | 0E/1W | **0E/1W** | 17118→17328 | 无新增 error/warning |
| 27 | 0E/33W | **0E/33W** | 56347→58167 | 无新增 error/warning |

### 5.2 全书严格审校（只读）

- `node workspace/scripts/audit_blueprint.mjs --strict --json`：**errors = 0**；`crossrefs_broken = 0`；`links_broken = 0`；`anchors_invalid = 0`；`not_found_as_fact = 0`；`terms_forbidden = 0`；28 章齐全、header/sections 全 OK；warnings 255（全书既有口径）。
- `node workspace/scripts/audit_reports.mjs`（只读，不带 `--update`）：运行通过（`total=43 ok=37 warn=6`，均为既有网页类统计口径差异，未写 manifest）。
- `node workspace/scripts/verify_all.mjs --fast --no-write --json`（只读）：28 项；state JSON/CSV 全部 PASS（`state.json.ideas` PASS：ideas=9 I-01…I-09）；`notes.themes.format` 首轮 FAIL 为并行 notes 写入中的瞬态、复跑 PASS（20 note verified）；`dir.r2_deliverables` WARN 为 R2 审校产出尚未落盘（既有、与本次回填无关）；`audit_blueprint --strict --json` 项 PASS（errors=0）。

### 5.3 并发说明

- 03/04/21/27/CONTRACTS-R0/GAME_DEV_REQUIREMENTS 在编辑期间被并行任务改动过（`fix-r2-a`/`fix-r2-0026`/`backfill-ext-civ-evolution`/`game-dev-requirements` 等）；本任务每次编辑前重读目标串、使用精确替换；`03` 在编辑后仍被并行小修（mtime 21:38:52），本任务新增的 §1.2 bullet / §3.2 注 / §7.6.1 / T-WG-33 / T-WG-41…43 均保留；`27` 在编辑期间被并行改动（mtime 21:20:54 之后），本任务的 T293–T302、§3.1.5 I-07/I-08、计数同步均保留。
- 如主进程发现他处与本日志行号不一致，以节标题/锚点文字（§7.6.1、§8.6、§5.10、§1.3.8、§2.19、R0 §8 V04-*）为准。

## 6. 提交记录（并发捕获说明）

- 本任务 `git add` 的改动在 commit 前被并行提交捕获：`9513d96 chore(state): sync docs after R2 fixes, M-13, R0 v0.3.2, ev-ledger v1.3, ideas I-07..I-09 verdicts, U41/D41`（含 20/24/27、CH-20/CH-27、ideas.json 的本任务改动）与 `701c488 fix(r2-e): resolve group E issues`（含 03/04/21、CH-03/04/21/24、GAME_DEV_REQUIREMENTS、CONTRACTS-R0 §8 与本日志）。
- 为避免重复提交，本日志补记本说明并以任务指定 message 提交（仅本日志行）；各章与 R0/GAME_DEV 的实质改动已在上列两个 commit 中，未 push。
- 未纳入：`CONTRACTS-R0.md` 工作区中 `fix-r2-c` 追加的 §8.2（R-1…R-9）保持未暂存，由其自行提交；`CONTRACTS-R0.md` §8.1（CE-01…CE-08）已随 701c488 入库。
