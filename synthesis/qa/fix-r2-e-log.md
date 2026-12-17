# fix-r2-e 修复日志（R2 全量审校 E 组 · 实现可落地性 / I0–I6↔M/C/A/V / 追溯性）

> 任务：`fix-r2-e`（文档修复子进程）｜日期：2026-12-18（UTC 13:20–13:50 / 本地 21:20–21:50 快照）｜依据：`synthesis/qa/r2-group-e-impl-readiness.md`（E2-01…E2-28；P0×2 / P1×16 / P2×10）、`CONTRACTS-R0.md` v0.3.2（M-13）、`SHARED_CONTEXT.md` §15（M-14）、`synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9）、`synthesis/qa/R2_ISSUES_REGISTRY.md/.json`。
> 并发说明：编辑期间 `apply-master-rulings-r2`（M-13 已落）、`fix-r2-0026`、`fix-r2-a`、`fix-r2-c`、`fix-themes-final`、`apply-ideas-verdicts-i07-i08` 等仍在写同批文件；本任务全部用「写前重读 + 精确字符串替换（count==1）/ 受控小节追加」，未整章重写；已被他人改好的条目记「已由他处修复/核对一致」不重复改。
> 状态口径：**FIXED**（本次改动文档/状态表）｜**CLOSED**（对应裁决/合并已生效，核对文档一致，无需再改）｜**SKIPPED**（实现仓/主进程事项或超出精确小修范围，附原因与落点）。

## 0. 统计

| 级别 | 总数 | FIXED | CLOSED | SKIPPED |
|---|---:|---:|---:|---:|
| P0 | 2 | 0 | 2（E2-01、E2-02） | 0 |
| P1 | 16 | 11 | 4 | 1（E2-17 实现仓 CI） |
| P2 | 10 | 5 | 1 | 4 |
| 合计 | 28 | 16 | 7 | 5 |

- P0×2 全部闭合（裁决生效 + 文档核对/对齐）；P1×16 全部核对（15 项 FIXED/CLOSED，1 项 SKIPPED 为 game 仓 CI）；P2 修复/闭合 6 项（≥6）。
- 改动文件：草案 7 章（00/10/12/16/19/20/27）+ `r1-changes/CH-{00,10,12,16,19,20,27}.md` 7 份 + `COLLAB_WORKFLOW.md`、`IMPLEMENTATION_PHASE_PLAN.md`、`workspace/state/impl_tasks.csv`、`AGENTS.md`、`CLAUDE.md`、`synthesis/qa/r2-group-e-impl-readiness.md`（修复清单）、`synthesis/qa/R2_ISSUES_REGISTRY.md/.json`（E 组补登）、本日志。

## 1. 条目 → 改动文件:行 → 状态

| 条目 | 级 | 状态 | 改动 / 核对（文件:行） | 说明 |
|---|---|---|---|---|
| E2-01 | P0 | CLOSED | `草案/12-确定性存档与重放.md:4,468,503,506,518,519`；`草案/27-术语表与决策记录索引.md:621`；`CH-12.md:102`、`CH-27.md:134` | M-14 裁决生效（blake3 单源 `wb_core::blake3`；纯类型 `wb_api`；实现 `wb_world::hash`；`wb_save` 只引用）。12 §8 由「放 wb_save / `wb_core::sys` 常量」改为 M-14 口径并新增「M-14 哈希单源」条；27 决策台账补 `M-14` 行。实现侧统一（`wb_save` 去副本、`wb_data` 去 `blake3` 直依赖、`wb_world::hash` 合入）登记 `IMPLEMENTATION_PHASE_PLAN.md:34` §四 `i1-hash-unify` |
| E2-02 | P0 | CLOSED | `草案/19-元素与网格物理.md:1223,1226,1227`；`CH-19.md:109`；核对 `CONTRACTS-R0.md` v0.3.2 `SAVE-18/10`、`12:340,360`、`02` 行 19 | 18C/HeatSources/PendingBridge/FieldBlockRec/chunks_state 游标由 M-13/R0 v0.3.2 闭合（R2I-0059/0060），12/19/02 已一致；2b 预算由 M-14 ④ + R-1 裁决（`master-rulings-r2-perf.md`，`fix-r2-c` 落 13/19/21）；`ElemKind`/`ElemId` 命名在 19 §2.4 调和并记 O-19-04（02 登记簿补登待 02 owner）；19 §15 #1/#4/#5 已更新 |
| E2-03 | P1 | FIXED | `草案/16-里程碑路线图.md:87-102`（§1.6 整节）、`881`（O-16-03 关闭）；`CH-16.md:122` | §1.6 重写为 2026-12-18T13:37Z 观测（game `main`=`390dd67`）：六行现状/在飞/缺口 + 新增「覆盖 M/C/A/V」列 + 观测标签 + 结论；O-16-03 关闭 |
| E2-04 | P1 | FIXED | `workspace/state/impl_tasks.csv:1-39` | 9 列规范表（state steward 已重写为 `id,milestone,title,agent,status,commit,merge_commit,evidence,notes`）；补 11 个缺失任务行（`i1-wbblake3`、`i3-wbnet`、`i5-atlas`、`i6-story`、`i6-timeline`、`i6-baseline`、`i6-pipeline-roundtrip`、`i6-realdriver`、`i6-seedshare-v2`、`content-batch2`、`i6-perf-regress`，行 26–39）；刷新 `i1-wbhash`/`i2-wbmod`/`i6-poli`/`i6-eco`/`i6-wx`/`i6-content` 状态；总 38 行 |
| E2-05 | P1 | FIXED（文档） | `草案/16-里程碑路线图.md:91-102`（§1.6 覆盖列 + 观测标签） | 已打 tag 列于 §1.6：`impl-i0`、`impl-i1-wbblake3-v1`、`impl-i1-wbedit-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbai-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`、`impl-i6-story-v1`；里程碑汇总 tag `impl-i1/i3/i4/i6` 尚未打 → 主进程（game 仓 tag 非文档子进程范围） |
| E2-06 | P1 | FIXED（登记） | `synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i0-verify-entry` + M0 出口差异）；`草案/16-里程碑路线图.md:92` | M0 出口缺口登记（verify 一条命令、`docs/evidence/`、证据脚本、`LICENSE`/`.gitattributes`）；`wb_app` 骨架已随 `i5-wbrender` 入 main（`4122a55`）；实现仍待派发 |
| E2-07 | P1 | FIXED（登记） | `IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i3-m5-custody-jobs`）；`草案/16-里程碑路线图.md:97` | M5（07 章）无任务 → 登记缺口任务并标注于 §1.6 I3 行 |
| E2-08 | P1 | FIXED（登记） | `IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i3-m2-climate`）；`草案/16-里程碑路线图.md:96` | `i1-wbedit` 已合入 main（`d422a0c`，tag `impl-i1-wbedit-v1`，复审 P1×2 已修）；M2 气候/风/季节/火/水/演替仍无任务 → 登记 `i3-m2-climate` |
| E2-09 | P1 | FIXED（登记） | `IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i4-simdriver-replay`）；`草案/16-里程碑路线图.md:98` | `wb_headless` 仍仅 `scenario`/`bench` + `ToyDriver`（`crates/wb_headless/src/cli.rs`）；`feat/i6-realdriver` `85b060b` 在飞；缺 9 子命令 + 真实 `SimDriver` → 登记任务 |
| E2-10 | P1 | CLOSED | 核对 `master-rulings-r2-perf.md` R-2（BUD-GEN 1024² 1T≤550 ms / 8T≤250 ms、rehydro ≤250 ms，`fix-r2-c` 落 03/13）；§四 `i1-hash-unify`（`content_hash` 切 `wb_core::blake3`） | 裁决已下，文档落文由 `fix-r2-c` 执行；实现优化（8T 并行/热点）列后续 |
| E2-11 | P1 | CLOSED | `草案/19-元素与网格物理.md:1223`（§15 #1 改「已裁·R-1 + M-14 ④」）；核对 `19:288,732-733`（Snow/Ash 无冲突） | R-1：ENV-02 1024² 8k–12k/tick、粗格 ~6k 或 ENV-04 0.25–0.30 ms、STG-2B 不变；运行时表/滞回/bench 内存口径属实现（i1-wbelem 后续） |
| E2-12 | P1 | CLOSED | 核对 `master-rulings-r2-perf.md` R-5（PATH-01：`ASTAR_SHORT_BUDGET` 512、`PATH_EXPANSIONS_PER_TICK=2048`、`PATH_SLICES_PER_TICK=32`、`FLOW_NODES_PER_TICK=4096`=1 片/tick；`fix-r2-c` 落 09/13） | 裁决已下；流场优化 / RegionIndex 分层属实现后续 |
| E2-13 | P1 | CLOSED | 核对 game git：`i3-wbai` `b3c929d`→merged `a74f142`（tag `impl-i3-wbai-v1`）；`i6-life` `647c418`→`e557e4f`；`i3-wbnarrative` `f8c6981`→`ec15ce0`；`i5-wbrender` `cce7a1d`→`4122a55`；`i6-poli` `841af7f`/`5715d69`/`46a0b23`（`impl-review-i6-poli-fix.md` 复验通过，待合） | 5 分支 P1 全部修复；4 已合入，`i6-poli` 待合 |
| E2-14 | P1 | FIXED（部分） | `IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i2-wbdata-cli`、`i6-content-batch2` 审校）；`草案/16-里程碑路线图.md:94,100` | 审校已补：`i6-eco`（8.1 P1×3）、`i6-audio`（已合 `5bc164b`）、`i6-story`（已合 `4d45329`）、`i6-wx`、`i3-wbnet`、`i1-wbblake3`、`i1-wbedit`；`i6-content`/`content-batch2` 仍待审；`wb_data` CLI 未实现 → 登记 |
| E2-15 | P1 | FIXED（登记） | `IMPLEMENTATION_PHASE_PLAN.md:34-48`（§四 `i6-art-pipeline`）；`草案/16-里程碑路线图.md:99` | 美术工具链无任务 → 登记 `i6-art-pipeline`；`feat/i5-atlas` `6661e8a` 在飞（未审）；`i6-real-assets-a1` 分支无独立提交 |
| E2-16 | P1 | FIXED | `草案/00-总纲要.md:318-319,599,624,642`；`草案/16-里程碑路线图.md:85,845,858,890`；`AGENTS.md:49`；`CLAUDE.md:16`；`CH-00.md:119`、`CH-16.md:122`；核对 `COLLAB_WORKFLOW.md`（M-13 已改 `new-worldbox-game` + D34）、`IMPLEMENTATION_PHASE_PLAN.md` | 并发口径统一为现行 D34/D41（子进程槽位 37、主进程自限 34；旧 ≤3/20–32 为历史口径）；双仓地址已由 M-13/R2I-0172 修复（核对一致） |
| E2-17 | P1 | SKIPPED | 登记 `IMPLEMENTATION_PHASE_PLAN.md:34-48`（CI 阶段 3–10 接入） | 原因：game 仓 CI（`.github/workflows/ci.yml` 仅 fmt/clippy/test/deps + nextest 非阻断 = 2/10）非文档子进程范围；已在 §四登记接入项 |
| E2-18 | P1 | FIXED（部分） | `草案/19-元素与网格物理.md:1223,1226,1227,1233`；`CH-19.md:109` | EV-P36–P87 已登记（`evidence-ledger.md` v1.3 / `evp-registration-log.md`）；O-19-05/06 关闭（M-13/R0 v0.3.2）；O-19-01→R-1；O-19-04 文档侧调和；O-21-* 余项（O-21-03/05/07/13/15 等）归 21/02/12 owner 或 R0 v0.4（未在本批裁决） |
| E2-19 | P2 | SKIPPED | — | 原因：20/21/22/23 缺独立「接口契约」节，各章已有散见接口节（21 §8、22 §8、23 §2/§5/§6）；补总表需章节结构级重构，超出「精确字符串替换/受控小节追加」范围，交 20/21/22/23 owner R2 收口 |
| E2-20 | P2 | FIXED | `草案/20-内容数据大全-生物图鉴与交互规则.md:108`；`CH-20.md:111` | §2 新增「实现占位与替换计划」块：`wb_data` 已合入 `5e37b6e`；5 占位 schema（`GoodDef`/`BiomeDef`/`PowerDef`/`ElemReaction`/`SpeciesPrototype`）及 owner 章；`blake3` 直依赖/常量占位待 `i1-hash-unify`；CLI 待 `i2-wbdata-cli` |
| E2-21 | P2 | FIXED | `草案/20-内容数据大全-生物图鉴与交互规则.md:108` | 同上（占位/偏差在 20 章可见）；02 登记簿补登待 02 owner |
| E2-22 | P2 | SKIPPED | — | 原因：实现侧残留（运行时表接 `step`、阈值滞回、bench 60 tick 内存口径）；预算部分随 E2-11/R-1，其余归 `i1-wbelem` 后续优化任务 |
| E2-23 | P2 | CLOSED | 核对 `CONTRACTS-R0.md` `SAVE-18C/10`（v0.3.2）、`12-确定性存档与重放.md:340,360,519`、`19-元素与网格物理.md` §10.2 | M-13/R0 v0.3.2 已登记 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `HeatSources`→18C、`elem_backlog_cursor`/`coarse_backlog`；12/19 一致 |
| E2-24 | P2 | SKIPPED | — | 原因：`wb_headless` 实现侧残留（`--batch/--dual`、`FirstDivergence` 字段数、未注册断言 ID、`--ticks` 上限、`build.target`）；随 E2-09 `i4-simdriver-replay` |
| E2-25 | P2 | FIXED（文档规则） | `synthesis/blueprint/COLLAB_WORKFLOW.md:23` | §二 step 4 增「worktree 卫生（E2-25）」：合并后即 remove + `branch -d`；未合并 WIP 超 24h 由主进程回收；审校对象锁定 commit。实际清理（当前 worktree 30 个含已合入残留）归主进程 |
| E2-26 | P2 | SKIPPED | 核对 `game/Cargo.toml:35`（`repository`=`new-worldbox-game`，已提交 `390dd67`）；登记 `IMPLEMENTATION_PHASE_PLAN.md` §四 `i0-verify-entry` | 原因：`license` 占位（MIT OR Apache-2.0）待主进程裁、`LICENSE`/`.gitattributes` 属 game 仓；已列入 `i0-verify-entry` |
| E2-27 | P2 | FIXED | `草案/10-渲染与像素美术.md:1062-1072`；`CH-10.md:135`；核对 `14-测试与验证策略.md:73-74`、`26-Demo与逻辑验证用例集.md:121,228,427`、`25` §9.4 | 10 §10.2 美术阶段 `M0–M6` → `ART-P0…ART-P6`（与 25 §9.4/16 A1–A3 对齐，X-26）；14/26 已含 `T-MILE-01…09`、`M-<NN>-xx` 规范与旧别名回填（他人已改，核对一致） |
| E2-28 | P2 | FIXED（文档注） | `草案/12-确定性存档与重放.md:602`；`CH-12.md:102` | §10.2 新增「预发布说明」：`NWRP_VERSION` 仍 1 但头含 `hash_cadence` 5 B；正式冻结前升版本号/注记；`state_hash_light` 回退、`max_tick_gap`、`OnCommand` 全图开销归 `i4-wbsave` 后续复核 |

## 2. 校验

- `node workspace/scripts/audit_blueprint.mjs --doc NN`（00/10/12/16/19/20/27）：**全部 0E**（00 0E/23W、10 0E/6W、12 0E/11W、16 0E/6W、19 0E/12W、20 0E/4W、27 0E/33W；锚点失效 0、跨章引用失效 0；警告均为既有项，无新增 error）。
- `node workspace/scripts/audit_reports.mjs`：`total=43 ok=37 warn=6`（与基线一致，无新错误）。
- 未涉及 `.agents/notes/` 改动（无需 `verify-notes`）。

## 3. 遗留 / 移交

1. **主进程**：game 仓里程碑汇总 tag `impl-i1`/`impl-i3`/`impl-i4`/`impl-i6`（E2-05）；worktree 清理（E2-25，当前 30 个 worktree 含已合入残留）；`LICENSE`/`.gitattributes`/license 选择（E2-26）；§四 缺口任务派发（`i0-verify-entry`、`i1-hash-unify`、`i2-wbdata-cli`、`i3-m2-climate`、`i3-m5-custody-jobs`、`i4-simdriver-replay`、`i6-art-pipeline`、`i6-v0-slice`）与 CI 阶段 3–10 接入（E2-06/07/08/09/14/15/17）。
2. **fix-r2-c / R-1…R-9**：2b 预算/路径/生成预算等文档落文（E2-10/11/12）；本任务仅核对裁决并更新 19 §15 状态。
3. **各章 owner**：20/21/22/23「接口契约总表」（E2-19）；O-21-03/05/07/13/15 余项；02 类型登记簿补登 `ElemKind`/`ElemId`/21 新类型；`i6-content`/`content-batch2` 审校（E2-14）。
4. **实现后续**：`wb_save` 去自建 blake3/HashCadence（`i1-hash-unify`）；`wb_data` 去 `blake3` 直依赖；5 占位 schema 替换；`wb_world::elem` 运行时表/滞回；`wb_headless` 9 子命令 + 真实 `SimDriver`（`i4-simdriver-replay`）。
