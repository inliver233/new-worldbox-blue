# Ideas 裁决回填日志 III（apply-ideas-verdicts-i09，2026-12-17）

> 任务：把 I-09（可编程竞技场 / Arena / 脚本对抗范式）verdict 回填到 23 章、27 章、`CONTRACTS-R0.md` v0.4 候选增量、`GAME_DEV_REQUIREMENTS.md` 与巡检/门控引用（与 `apply-ideas-verdicts-i07-i08-log.md` 同批模式）。
> 依据（只读）：`synthesis/ideas/I-09-arena-programming/verdict.md`（2026-12-17：**不进 V1 主线**；采纳 P0 离线 spike（A-lite+B，共享 Arena IR）；P1 五道门控通过后才进入 V2 候选实现（独立 `wb_arena`、8 条硬约束、确定性计数裁决、3 个新哈希角色进 R0 v0.4 候选）；C（wasm 脚本）延后；D 仅离线解说 P2；在线/赛季/云排行驳回）、`exploration.md`/`debate.md` 摘要、`CONTRACTS-R0.md` v0.3.2（§8 `V04-01…V04-10`、§8.1 CE、§8.2 R）、`GAME_DEV_REQUIREMENTS.md` v2.1（F 至 F-191）、23 章 §4、27 章、`workspace/state/ideas.json`、`workspace/state/queue.md`。
> 并发说明：编辑期间 `fix-r2-c`、`fix-r2-d` 等并行改动 27/CH-27/R0/23 等；本任务只用精确字符串替换/受控小节追加，每次编辑前重读目标串，未覆盖他人改动（详见 §5/§8）。

## 1. 改动总表（文件 : 行 / 节 / 改什么 / 依据）

| 文件 | 位置 | 改什么 | 依据（verdict 行） |
|---|---|---|---|
| `synthesis/blueprint/CONTRACTS-R0.md` | L1010–1023（新增 **§8.3 I-09 竞技场裁决回填候选**） | 新增 6 条候选 **`V04-11…V04-16`**：`V04-11` 独立 crate `wb_arena`（可选扩展 crate，非 `wb_script`；依赖仅 `wb_core`+`wb_api`+`wb_data`+optional `wasmi` feature 默认关；`wb_sim`/`wb_world` 不依赖；`wb_app`/`wb_headless` feature `arena` 注入；`cargo tree` 门禁）；`V04-12` 竞技场类型/命名空间（`ArenaPack`/`ArenaScenario`/`RulesetDef`/`LevelDef`/`Arena IR`；独立容器 `.wbarena`/`replay.json`/`trace.jsonl`，不占主线 0–22 段号/不入主线 `world_hash`）；`V04-13` 3 个新哈希角色（规则包 `arena_ruleset`/脚本包 `arena_pack`/回放 `arena_replay`，复用 `wb_core::blake3`，不新增主线哈希源）；`V04-14` 确定性语义（固定 tick、纯函数+计数式裁决、`derive_seed(arena_seed, ARENA, …)`）；`V04-15` `BUD-ARENA` 独立预算键 + `GATE-ARENA` 候选门禁（`BUD-SCRIPT` 保持 0）；`V04-16` 共享包默认禁用/P2 本地 ELO·关卡·观战·离线解说/在线赛季·云排行驳回。全部标注 **V2 候选·门控未过不启动**；节首引用五道门控全文。**不改版本号**（仍 v0.3.2 权威），不改 §8 `V04-01…V04-10`、§8.1 CE、§8.2 R 的编号与计数 | I-09 verdict L10–L24, L36–L40 |
| `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` | L21（来源行 `I-01…I-06 裁决`→`I-01…I-09`）；L25（编号行 `F-01…F-191`→`F-01…F-196`）；L34（§1 通用规则后新增 I-09 注：不进 V1 主线、不设页面/入口）；L384（§1.x 优先级表新增「V2 候选（门控，不进 V0/V1）」行）；L388（§2 标题 `F-01…F-196`）；L680–691（新增 **§2.20**）；L692–716（§2.x 覆盖摘要 19→20 组、合计 196）；L927（§7.1 计数 196/51/46/99）；L1014（§7.5 新增 I-09 不在本批注）；L1026（§8.1 `F-01…F-196（20 组）`）；L1138（§8.5 v2.2 变更记录） | 新增 **F-192…F-196**（均 `[延后]`/V2 门控）：F-192 竞技场离线 spike（P0 不排主线、不建 crate/不写 `wb_*`）；F-193 五道门控（V2 评估，任一不满足不启动）；F-194 独立 `wb_arena`（V2 候选，依赖方向/独立容器/不建 `wb_script`/不启用 `SCRIPT`）；F-195 共享规则包/脚本包哈希与默认禁用（P2，3 个新哈希角色，在线赛季/云排行驳回）；F-196 本地 ELO/关卡/观战/离线解说（P2）。计数 F 191→196、19→20 组、缺口 94→99；**不在 V0/V1 范围** | I-09 verdict L10–L24, L36–L40 |
| `synthesis/blueprint/GAME_DEV_REQUIREMENTS-SUMMARY.md` | L20–23（新增「后续回填（v2.1 / v2.2）」节） | 记录 v2.1（I-07/I-08）与 v2.2（I-09）回填：F-192…F-196 均 `[延后]`（V2 候选·门控未过不启动，不进 V0/V1、不占 T-next 与主线实现资源）；计数 F 196（20 组；51/46/99） | 本次回填 |
| `synthesis/qa/game-dev-requirements-log.md` | L7（新增 v2.2 行） | 记录 `apply-ideas-verdicts-i09` 触发、v2.1→v2.2 变更与计数 | 本次回填 |
| `从零开始…/23-多人联机与Mod架构.md` | L3（最近修订追加 I-09 回填注）；L41（§0 阶段表新增「可编程竞技场（I-09）」行：V2 候选·门控未过不启动）；L697（§4.2 五条硬约束表后新增 **注（I-09 竞技场裁决）**：数据 IR 不触发脚本重访、不建 `wb_script`、不启用 `SCRIPT`；C 延后需新裁决+R0 v0.4）；L773–783（新增 **§4.7 可编程竞技场**：定位与范围/P0 离线 spike、五道门控、独立 `wb_arena` 依赖方向与 `BUD-ARENA`/`GATE-ARENA`、A-lite+B 共享 Arena IR、类型/命名空间与 3 个新哈希角色、P2 本地 ELO/关卡/观战/离线解说与驳回项、测试/巡检引用）；L1366（调研依据新增 I-09 verdict 行） | 不改版本号（仍 v0.2）；不改既有 V0/V1 验收/预算/`SystemId`；五条硬约束表加注 + 阶段延后表加行 | I-09 verdict L10–L24, L29, L36–L40, L44 |
| `从零开始…/27-术语表与决策记录索引.md` | L12（数值速览：新增术语 144→151、全局裁决 67→68（I×9））；L239（§1.3 标题 T159–T309、151 条）；L433–447（新增 **§1.3.9** T303–T309 共 7 条）；L594（§3.1.5 标题扩为 I-01…I-09）；L616–620（新增 I-09 行 + 注，删去「I-09 尚无 verdict 不进入本表」旧句）；§6 注（I-04…I-09、I-01…I-09、§1.3.7–§1.3.9、T281–T309 + I-09 落点）；L1523（§9.4 新增「R2 · Ideas 裁决回填 III」行）；L1548（调研依据新增 I-09 verdict 行）；L1563/L1577/O-27-01（D-27-01、M-27-01、O-27-01：T159–T309、151 条、T 编号集合 1..309） | **新增术语 III（I-09）**：T303 可编程竞技场 / T304 Arena IR / T305 ArenaPack 数据包 / T306 独立 `wb_arena`（V2 候选）/ T307 五道门控 / T308 本地 ELO·关卡·观战 / T309 离线解说（D-lite）；§3.1.5 新增 I-09 行：不进 V1 主线、P0 离线 spike、P1 五道门控、V2 候选独立 `wb_arena`、C 延后、D 仅离线解说 P2、在线/赛季/云排行驳回；**不改变 V0/V1 验收清单、不新增 D 编号** | I-09 verdict L10–L24 |
| `synthesis/ops/ARCH_HEALTH_PATROL.md` | L19（§1 表后新增「V2 评估：I-09 五道门控」注） | 登记五道门控摘要与 A 线巡检职责（V2 前复查竞技场是否被误带入主线 `wb_sim`/`wb_world`，P0 即冻结；`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL）；引用 `workspace/state/queue.md`、R0 §8.3、F-192…F-196 | I-09 verdict L14, L40 |
| `synthesis/blueprint/r1-changes/CH-23.md` | 文末追加「## Ideas 裁决回填（I-09，2026-12-17，apply-ideas-verdicts-i09）」 | 章节修订记录（项/位置/改什么/依据 verdict 行 + audit 复核） | 本次回填 |
| `synthesis/blueprint/r1-changes/CH-27.md` | 文末追加「## Ideas 裁决回填（I-09，2026-12-17，apply-ideas-verdicts-i09）」 | 章节修订记录（同上） | 本次回填 |
| `synthesis/qa/apply-ideas-verdicts-i09-log.md` | 本文件 | 回填日志 | — |

## 2. R0 v0.4 候选增量计数

- 新增 **6 条**：`V04-11…V04-16`（新增于 `CONTRACTS-R0.md` §8.3；均 **V2 候选·门控未过不启动**）。
- **未改** `CONTRACTS-R0.md` 版本号（仍 **v0.3.2** 权威）；未改 §1–§7 任何已冻结行/编号/数值；未改 §8 `V04-01…V04-10`、§8.1 `V04-CE-01…V04-CE-08`、§8.2 `V04-R1…V04-R9` 的编号与计数；§8.3 独立编号、待主进程批准并走 §5.3 后才随 v0.4 正式发布。

## 3. `GAME_DEV_REQUIREMENTS.md` 计数

- 新增 **5 条**：`F-192…F-196`（§2.20，状态均 `[延后]`；V2 候选·门控未过不启动，不进 V0/V1、不占 T-next 与主线实现资源）。
- 计数：F **191→196**（19→20 组）；`[已实现-最小]` 51、`[待合]` 46、`[缺口]` 94→**99**（F-192…F-196 计入缺口列，注明 `[延后]`）。
- §1 不新增页面编号（UI-SCR 仍 01…31）；仅在通用规则加 I-09 注、优先级表加「V2 候选（门控，不进 V0/V1）」行。

## 4. `ideas.json` / `queue.md`（未改写，仅确认与引用）

- `workspace/state/ideas.json` 已由 state steward 标 I-09 `verdict-done`（`adopted_partial_v2_gated`，含 `verdict`/`verdict_at`/`v2_gates`）；本任务**未修改** `ideas.json`。
- `workspace/state/queue.md` L87–97 已有 state steward 记录的「2026-12-18 V2 评估门控（I-09 可编程竞技场裁决，非 V0/V1 范围）」与五道门控全文；本任务**未修改** `queue.md`，仅在 `ARCH_HEALTH_PATROL.md`、23 §4.7、27 §3.1.5 与 GAME_DEV_REQUIREMENTS F-193 中补引用。

## 5. 跳过 / 未改动项（含原因）

| 项 | 原因 |
|---|---|
| `SHARED_CONTEXT.md` §15 | 子进程不得直接修改本文件（文件头规则）；仅作依据引用；裁决同步由主进程处理 |
| `从零开始…/00-总纲要.md` | 任务未要求；00 正被并行修订，避免冲突不改 |
| `从零开始…/02-技术栈与架构.md`、`12-确定性存档与重放.md`、`13-性能工程与基准.md`、`14-测试与验证策略.md`、`16-里程碑路线图.md`、`26-Demo与逻辑验证用例集.md` | I-09 为 V2 候选·门控未过不启动，不新增 `SystemId`/段号/预算行/测试编号；`wb_arena`/3 个哈希角色/`BUD-ARENA`/`GATE-ARENA`/`R-26`/`AR-T01…` 仅登记为 R0 v0.4 候选与 23 §4.7 提议，待门控通过后由 owner 章回填；不改主线章避免与并行任务冲突 |
| `从零开始…/24-LLM叙述层可选架构.md` | D 仅离线解说 P2 仅在 23 §4.7 与 27 T309 记录；24 章未改（避免与并行 R2 修订冲突；如需 D-lite 解说落点由 24 owner 在门控后回填） |
| `从零开始…/27` V0/V1 验收清单 | 按裁决不改变 V0/V1 验收清单；未新增 D 编号（与 I-06 回填只加 §2.9 不加 D 行一致） |
| `synthesis/ideas/IDEAS_REGISTRY.md` | 仅登记 I-01…I-03（历史表）；沿用 `ideas.json` 为状态真源，不改 registry |
| `workspace/state/directives.csv`、`tasks.csv` | 任务未要求 |
| 23 章 `D-23-17` 决策行 | 与 I-06 回填（只新增 §2.9，不新增 D 行）保持一致；裁决记录在 27 §3.1.5 I-09 行与 23 §4.7 |
| 23 章新 UI 页面/菜单项 | I-09 不进 V0/V1；门控通过前不设页面/入口（GAME_DEV_REQUIREMENTS §1 注已写明） |

## 6. 受影响章修订记录

- `synthesis/blueprint/r1-changes/CH-23.md`：文末追加「Ideas 裁决回填（I-09，2026-12-17，apply-ideas-verdicts-i09）」表（5 行）。
- `synthesis/blueprint/r1-changes/CH-27.md`：文末追加「Ideas 裁决回填（I-09，2026-12-17，apply-ideas-verdicts-i09）」表（3 行）。
- 23/27 章头未改版本号（23 仍 v0.2；27 版本号未动）；R0 仍 v0.3.2。

## 7. 校验结果

### 7.1 单章 audit（`node workspace/scripts/audit_blueprint.mjs --doc NN`）改后

| 章 | 结果 | 字数 | 说明 |
|---|---|---|---|
| 23 | **0E/2W** | 30096 | 无新增 error/warning（前 0E/2W）；锚点失效 0；跨章引用 6 失效 0 |
| 27 | **0E/33W** | 59428 | 无新增 error/warning（前 0E/33W）；锚点失效 0 |

### 7.2 全书严格审校（只读）

- `node workspace/scripts/audit_blueprint.mjs --strict --json`：**errors = 0**；28 章齐全；`header_ok=28`、`sections_ok=28`；`anchors_invalid=0`；`crossrefs_broken=0`；`not_found_as_fact=0`；`terms_forbidden=0`。
- `node workspace/scripts/audit_reports.mjs`（只读，不带 `--update`）：`total=43 ok=37 warn=6`（均为既有网页类统计口径差异，未写 manifest）。
- `node workspace/scripts/verify_all.mjs --fast --no-write --json`：`total=36 pass=21 fail=0 warn=5 skip=10`；5 个 WARN 均为既有项（`dir.r2_deliverables`、`arch.layering`、`docs.contracts_refs`（`C-02/SAVE-04`、`C-02/ENG-06`）、`state.ideas_sync`（IDEAS_REGISTRY）、`docs.extra_index_counts`），与本次回填无关；FAIL=0。

### 7.3 并发说明

- 编辑期间 `fix-r2-a`（7c80ecb）、`fix-r2-c`（7c8a48d）、`fix-r2-d` 等并行改动 27/CH-27/R0/23 等；本任务每次编辑前重读目标串、精确替换。
- `27` 工作区在本任务编辑前已有 `fix-r2-d` 未提交改动（T228、D-25-15、D-26-08、音频/AA 行、EV-P v1.3 等），本任务提交 `27` 时一并入库（已在 §8 注明）；`fix-r2-c` 提交 7c8a48d 已捕获本任务对 `CONTRACTS-R0.md` §8.3 与 `23-多人联机与Mod架构.md` 的改动（及 CH-23 中他人改动）。
- 如主进程发现行号不一致，以节标题/锚点文字（R0 §8.3 `V04-11…V04-16`、23 §4.7、27 §1.3.9/§3.1.5、GAME_DEV_REQUIREMENTS §2.20 F-192…F-196、`ARCH_HEALTH_PATROL.md` §1 注）为准。

## 8. 提交记录

- 本任务改动中，`CONTRACTS-R0.md` §8.3（15 行）与 `从零开始…/23-多人联机与Mod架构.md` 的 I-09 回填（§0 行/§4.2 注/§4.7/调研依据/头信息）在提交前被并行提交 `7c8a48d fix(r2-c): apply C-group perf/determinism/memory rulings R-1..R-9` 捕获入库；未重复提交。
- 其余改动（`GAME_DEV_REQUIREMENTS.md`、`-SUMMARY.md`、`game-dev-requirements-log.md`、`从零开始…/27-术语表与决策记录索引.md`、`ARCH_HEALTH_PATROL.md`、`r1-changes/CH-23.md`、`r1-changes/CH-27.md`、本日志）按任务指定 message `docs(ideas): backfill I-09 verdict into ch23/27, requirements & R0 v0.4 candidates` 单独提交（不 push）；其中 27 工作区含 `fix-r2-d` 未提交改动一并入库。
