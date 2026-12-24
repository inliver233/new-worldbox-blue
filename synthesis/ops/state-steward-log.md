# State Steward Log — 2026-12-18（本轮状态同步 / 清理 / 提交推送）

> 角色：ops 状态维护子进程（state steward，D33 口径）。工作根 `E:/新worldbox项目调查/参考项目`（docs 仓库，`main`）。
> 本轮只做：用户指令记录、状态文件同步（只写可确认事实）、文档垃圾清理、`.gitignore`/settings 维护、git 提交与推送。未改任何章节正文/契约正文。

## 1. 结果摘要

- 主提交：`6203559`（`ops: state sync + cleanup (U33/D33, U34/D34 37-subagent cap, R1 28/28, volumes signoff, impl merges)`）
- 推送：`workspace/scripts/push_github.sh` → `new-worldbox-blue` `main` **成功**（`c5ccb48..6203559`，token 仅环境变量，未落盘/未打印）；本日志随后另起一个提交并再次推送（见 `git log`）。
- 本轮更新的状态条目（估算）：状态 JSON/CSV 中约 **70+ 条**（probes 42+ 条状态修正 + 新增 19 条、impl_tasks 27 行、tasks.csv 40 行、r1_chapters 2 章、volumes 8 项 signoff 字段、ideas 6 项、blueprint 6 项 phase/状态）。
- 待确认项：**9 项**（见 §5）。

## 2. 记录的新用户指令

| 指令 | 写入位置 | 内容 |
|---|---|---|
| U33 / D33 | `用户全部指令记录.md`（+ 副本 `E:/新worldbox项目调查/用户全部指令记录.md`）、`workspace/state/directives.csv`、`CLAUDE.md` §九 | 主进程只做规划/分配/裁决/确认；合并、门禁、状态文件维护、清理、检查审核、文档收尾等全部交子进程执行，主进程确认结果 |
| U34 / D34 | 同上 | 总进程上限 38（含主进程）= 子进程最多 **37**；关闭不必要的子进程；主进程按 37 槽位调度，优先保留编码/审校/合并等关键任务，减少非必要支线；D29/D32「在飞 ≥48」指标作废 |
| U35 / D35 | 同上（追加） | 文档仓 `new-worldbox-blue` main 与游戏仓 `new-worldbox-game` main 每个批次/合并后都要用 token 推送；token 仅从 `.secrets/gh_token.txt` 读入环境变量，不落盘/不入库/不打印/不写 `.git/config` 或日志；推送后记录 hash 与结果 |
| U36 / D36 | 同上（追加） | 完整游戏开发需求（功能/页面/UI/画面/美术/音频/玩法）持续对照 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（UI-SCR-01…20 等）；每轮同步需求状态与缺口派发 |
| U37 / D37 | 同上（追加） | 一切模块/调研/审校/IDEAS 服务于最终做成完整、好玩、高质量的游戏；学习开源项目只是手段；每轮规划对照 `GAME_DEV_REQUIREMENTS.md` 与 V0–V4 里程碑检查遗漏/偏离。已在 `GAME_DEV_REQUIREMENTS.md` 顶部写入「目的声明」 |

- U32/D32 已在盘上（`用户全部指令记录.md` 与 `directives.csv` 均已有），未重复追加；仅在 `CLAUDE.md` D32 行标注"已由 D34 取代上限"。
- `directives.csv` 追加 `D33`、`D34` 两行。
- 副本 `E:/新worldbox项目调查/用户全部指令记录.md` 已与仓库版一致（diff 为空）。

## 3. Settings 变更

- `C:/Users/inliver/.claude/settings.json`：`env.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` / `CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` `64 → 37`（其余字段与 token 未动；文件期间被外部追加了 `CLAUDE_CODE_MAX_RETRIES`/`CLAUDE_CODE_RETRY_WATCHDOG`，保留）。
- 项目 `.claude/settings.local.json`：同两项 `48 → 37`；`permissions.additionalDirectories` 经核对已是 `E:/新worldbox项目调查`、`/参考项目`、`/game`、`/game-worktrees`、`E:/rust`（正确路径，无需改）；`defaultMode=bypassPermissions`、allow 列表、`skipDangerousModePermissionPrompt` 保留。

## 4. 状态文件同步明细

### 4.1 `workspace/state/r1_chapters.json`
- wave2 `03`、`06` 由残留 `dispatched` 置 `done`，补 `finished_at`（按文件 mtime 推断：ch03 `2026-12-17T11:38:45Z`、ch06 `2026-12-17T11:33:07Z`）并标注 `reconciled_from`。
- 核对：草案目录 28 章（00–27，含 19/20 在带括号/斜杠路径下）全部有正文；`all_done=true` 与 wave-5 汇总一致；补 `reconciled_at/note`。

### 4.2 `workspace/state/volumes.json`
- 新增 `signoff`：报告/摘要路径、`finished_at=2026-12-17T12:22:55Z`、P0=0、残留 P1=8 / P2=17、七册评级均 A-、`frozen=false`、`r2_issues_registry` 引用。
- `frozen_note` 记录：严格口径暂缓冻结（F-01…F-08 待 ~30 行机械同步）；工作区 20:41–20:50 期间 02/03/04(+appendix)/05/06/07 已含 R0 v0.3.1，01 尚未更新（mtime 19:41）。
- 未改各册既有 `status`（`revised-r0v02` / `revised-round2`），避免覆盖修订流程字段。

### 4.3 `workspace/state/ideas.json`
- I-04/I-05/I-06 既有 `adopted_*` 状态确认与 verdict 一致，补 `verdict_at`（按 verdict.md mtime）。
- 新增本轮落盘的 `I-07-world-seed-dsl`、`I-08-evolution-lab`、`I-09-arena-programming`，`status=exploring`（尚无 verdict）。

### 4.4 `workspace/state/blueprint.json`
- `status` → `r1_done_r2_early_review_in_progress`；`R1_per_chapter_fusion` → `done`（28 章 00–27；证据 `CHANGES-R1.md` / `R1_CHANGES_CONSOLIDATED.md` / `r1-wave5-SUMMARY.md`）；19 章 `chapters[].status` → `r1_fused`。
- `R2_cross_chapter_review_gap_fill` → `in_progress`（证据：r2-early-review-0026/wave34/27、r2-group-b-flow / f-links-index、R2_ISSUES_REGISTRY、R2_REVIEW_PLAN）。
- `R3/R4/R5` 保持 `pending`（见 §5 待确认）。

### 4.5 `workspace/state/impl_tasks.csv`（重写为规范 9 列）
- 原文件因 worktree 字段含逗号导致列错位/重复行；重写为 `id,milestone,title,agent,status,commit,merge_commit,evidence,notes`，合并重复的 I0/I1 旧行。27 行：
  - **merged**：`I0-scaffold`(393da1a→9d94a75)、`fix-i0-contract`(96c0a52→9d94a75)、`i1-wbapi`(7550a77→f3ab113)、`i1-wbworld`(d795002→a07f3d9)、`i1-wbelem`(43dca04→410b7f1)、`i3-wbsim`(5988ad2→7fe50bf)、`i3-wbpath`(e5deeba→a7c7d46)、`i4-wbsave`(2ddd284→1736fc8)、`i4-wbheadless`(51b1103→d99793a)、`i6-worldgen`(572a37c→85801d1)、`i6-econ`(814c5bf→68ad7c2)、`fix-toolchain`(1b555aa→b210788)。
  - **review_conditional**（待修/复验）：`i3-wbai`(04f5be4; 8.1/10 P1x2)、`i3-wbnarrative`(f37f15b; 7.5/10 P1x4)、`i5-wbrender`(cdc9501; 8.3/10 P1x2)、`i6-life`(fe29d50; 8.3/10 P1x2)、`i6-poli`(5fd73ee; P1x2)、`i1-wbhash`(c063d99; 7.8/10 P1x5)、`i6-audio`(48dcf40; conditional pass)、`i2-wbmod`(f16f1d5; 7.8/10 P1x2)。
  - **fixed_pending_recheck**：`i2-wbdata`(47cdb63; 8.0/10, P1 已修待复验)。
  - **done_pending_review**：`i1-wbedit`(ad0a891)、`i6-eco`(db24436)、`i6-content`(0f4eb17)。
  - **in_progress**：`i6-wx`（分支 tip 5362bc0 仅为 main sync，未见实现提交）。

### 4.6 `workspace/state/probes.json`（168 条）
- R1 章节探针 `r1_ch01/03/04/05/06/10/13/15/17`：`dispatched → done` 并补 `finished_at`。
- 审校/QA 探针置 `done` 并补 `finished_at`（按 qa 文件 mtime）：`r2_early_review`、`volumes_revision_round2`、`docs_index_maintenance`、`prototype_ecosystem_bench`、`impl_review_i1_wbworld/i3_wbsim/i1_wbelem/i6_life/i3_wbai/i3_wbnarrative/i4_wbsave/i2_wbmod/i1_wbhash/i6_audio`；新增 `volumes_final_signoff`、`impl_review_i3_wbpath/i6_worldgen/i4_wbheadless/fix_toolchain/i5_wbrender/i6_econ/i6_poli`、`r2_group_b_flow`、`r2_group_f_links_index`、`r2_early_review_27`、`triage_closure_verification`。
- ideas 探针 `idea_i04/i05/i06` → `done` + `finished_at`。
- impl 探针：merged 12 条加 `merge_commit/finished_at`；`impl_i6_econ` → `merged(68ad7c2)`；`impl_i2_wbdata` → `fixed_pending_recheck(47cdb63)`；`impl_i3_wbai/i3_wbnarrative/i5_wbrender` → `review_conditional`；`impl_i6_wx` 加注释；新增 `impl_fix_toolchain/i1_wbhash/i1_wbedit/i2_wbmod/i3_wbai/i3_wbnarrative/i5_wbrender/i6_worldgen/i6_audio/i6_content`。
- 终态分布：done 143、merged 11、review_conditional 8、done_pending_review 3、fixed_pending_recheck 1、running 1（`25-fantasy-map-generator`，历史遗留）、dispatched 5。
- `updated_at` 刷新为本次时间。

### 4.7 `workspace/state/tasks.csv`
- 只更新有文件/状态佐证的条目：`P2-era`、`P2-ideas-I01/I02/I03` → `done`；`BP-ART/CONTENT/WEATHER/PRIOR/MMLLM/WORLDGEN/HUMANS/SIMAI` → `done`；`PROTO-SIMCORE`、`PROTO-RENDER` → `done`；`THEME-01..20` → `done`（themes.json 20/20 done）；`ADJ` → `done`；`VOL-01..07` → `done_reviewed_signoff_deferred_freeze`；`BP-R1` → `done`；`BP-R2` → `in_progress`。`BIBLE` 保持 `pending`（文件缺失）。

## 5. 待确认项（未臆造，留给主进程/后续子进程核实）

1. **分册冻结**：`volumes.json.frozen=false` — F-01…F-08 残留 P1 未清，01 册未见 R0 v0.3.1 同步；02–07 同步改动仍在工作区进行中（非本进程所做）。
2. **R3/R4/R5 阶段状态**：`blueprint.json` 仍 `pending`；虽有大量原型结果、DEMO_VALIDATION_PLAN、R3 审计快照，未见正式阶段启动/收口记录。
3. **BIBLE**：`synthesis/MASTER_ARCHITECTURE_BIBLE.md` 不存在，`tasks.csv` BIBLE 保持 `pending`。
4. **i6-wx**：仅见 main sync 提交（5362bc0），实现是否在进度无法从 git 确认。
5. **i6-content**：分支有内容包提交与报告，但未见审校报告；状态记 `done_pending_review`。
6. **i6-eco**：同上（`done_pending_review`）。
7. **I-07 / I-08 / I-09**：仅有 exploration/PROGRESS，无 debate/verdict；`ideas.json` 记 `exploring`。
8. **r2_group_a_contracts / r2_group_c_perf / r2_group_d_content** 探针仍 `dispatched`（未见报告落盘）；`prototype_time_machine_branch` 仍 `dispatched`（工作区有改动与 STATUS.md，无完成证据）。
9. **impl_tasks.csv 列结构**：本轮把错位 CSV 重写为 9 列规范表；若主进程/脚本依赖旧列名，请知会。

## 6. 清理与仓库卫生

- 删除已从磁盘移除但仍被 git 跟踪的 `prototype/artqa-pipeline/out/_tmp/**`（**13,906** 个文件，随提交记入删除）；保留 `out/atlas/`、`out/bad/` 等测试夹具。
- 删除临时文件 `synthesis/qa/.audit-r3-stdout.txt`（未跟踪的 stdout 捕获）。
- `.gitignore` 追加：`prototype/artqa-pipeline/out/_tmp/`、`prototype/*/out/_tmp/`、`synthesis/qa/.audit-*-stdout.txt`。
- 仓库外 `E:/新worldbox项目调查/_tmp_r2a/`（audit.json/audit.err 临时目录）不在 docs 仓库内，未动，仅记录。
- **误拼目录清理（U36 核对）**：node 遍历 `E:/` 发现 `E:/新世界box项目调查/`（20:54 被误建，内含 `参考项目/synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`，与正确路径文件内容一致/cmp SAME，8410 B）。首次 `fs.rmSync(recursive,force)` 后目录仍存在（疑似目录句柄占用），改用 `unlinkSync` 逐文件 + `rmdirSync` 逐级删除成功，`exists=false`；复核 `E:/` 下已无其他 `新worldbox项目调查` 变体（`worldbox`、`worldbox-research`、`worldbox-审查` 为既有其他项目/资料目录，未动）。
- **M-14 记录**：已按主进程裁决追加到 `synthesis/blueprint/SHARED_CONTEXT.md` §15（blake3 单源 `wb_core::blake3`、哈希纯类型单源 `wb_api`/实现单源 `wb_world::hash`、18C/HeatSources 以 R0 v0.3.2 为准、19 章 2b 超预算差距处置）；27 章台账同步留给主进程/相应子进程。
- 说明：本轮期间多个子进程仍在写文档/原型/QA 文件，`git add -A` 一并快照了当时盘上的合法新增产物（未包含巨型临时文件）。

## 7. 门禁与已知限制

- 未运行文档正文门禁（不属本轮范围）；状态 JSON 均以 `JSON.parse`/脚本读写，`JSON.stringify` 重写保持合法格式；`impl_tasks.csv`/`tasks.csv` 行数与列已由脚本核对。
- 各类 `finished_at` 对无事件记录者按文件 mtime（+08:00 → UTC）推断，已在字段/notes 标注来源。

## 8. 推送结果

- 第 1 次推送：`[push] main updated: 6203559`（`c5ccb48..6203559`），成功。
- 第 2 次推送（U35/D35 指令记录 + 本日志提交）：`export GH_TOKEN="$(tr -d '\r\n' < "E:/新worldbox项目调查/.secrets/gh_token.txt")"; bash workspace/scripts/push_github.sh`，推送 main（提交为 6203559 之后的 `ops: record U35/D35 + state steward log`；最新 main hash 以推送输出/回执为准）。
- 游戏仓 `new-worldbox-game`：按 D35 同样执行 token 推送，由合并执行子进程 / 主进程在每轮合并后用 `workspace/scripts/push_game_github.sh` 推送（本 state steward 只读核对了 `origin` 远程与脚本存在，未代推，避免与并发合并冲突；检查时 game `main` = `e557e4f`，正在持续推进合并）。

---

## 9. 本轮追加（2026-12-18 晚，21:26–21:4x）——U41/D41、ideas I-07…I-09、R2 校对、verify_all、队列

### 9.1 用户指令
- **U41/D41**：主进程自设并发上限 37 → **34 子进程**（只约束主进程派发数量，不改 settings.json / CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=37 设置）；在飞任务自然完成，不再按 37 补满，后续按 34 槽位调度，优先保留编码/审校/合并/巡检。已写入两处 `用户全部指令记录.md`、`workspace/state/directives.csv`（D41）、`CLAUDE.md` §九、`AGENTS.md`、`workspace/state/queue.md`。
- 核对：U38/D38、U39/D39、U40/D40 已在两处指令记录、`directives.csv`、`CLAUDE.md` §九、`AGENTS.md`、`GAME_DEV_REQUIREMENTS.md` 中（本轮仅确认，无缺失）。
- `workspace/state/directives.csv`：补齐 D20–D41 缺失的 `implementation` 列（此前 22 行为 5 列，导致 verify_all WARN；现 42 行全部 6 列一致）。

### 9.2 状态登记
- `workspace/state/ideas.json`：
  - I-07 `adopted_B_staged`（verdict-done：采纳 B 分阶段——P0 SeedShare v2 参数卡 / P1 WorldSeedDoc+闭集校验+RulePack+Genesis+本地库 / P2 D-lite 可选；C 脚本 DSL 延后；LLM 自由生成驳回），verdict `synthesis/ideas/I-07-world-seed-dsl/verdict.md`。
  - I-08 `adopted_B_staged`（verdict-done：P0 只读观察台 / P1 条件实验档 / P2 铸造器延后门控；维持 EVO 默认关、开放演化驳回），verdict `synthesis/ideas/I-08-evolution-lab/verdict.md`。
  - I-09 `adopted_partial_v2_gated`（verdict-done：不进 V1；P0 离线 spike A-lite+B 共享 Arena IR；P1 五道门控后 V2 候选实现，独立 `wb_arena` crate、确定性计数裁决、3 个新哈希角色进 R0 v0.4；C 延后；D 仅离线解说 P2；在线代理/赛季/云排行驳回；本地 ELO/关卡/观战/社区数据包 P2），verdict `synthesis/ideas/I-09-arena-programming/verdict.md`，并记录 `v2_gates` 五道门控。
  - `verdict_at` 取各 verdict.md 实际 mtime（I-07 13:02Z、I-08 13:03Z、I-09 13:24Z）。
- `workspace/state/queue.md`：新增「调度口径 34（U41/D41）」「巡检轮值与在飞巡检线（A=arch-layering-u38、B=patrol-b-api-interfaces-r1、D=patrol-d-stability-r1、E=patrol-e-tests-gates-r1、F=patrol-f-consistency-r1、G=patrol-g-requirements-r1）」「V2 评估门控（I-09 五道门控）」；V0 垂直切片保留并注明待 `V0_PLAYABLE_SLICE.md` 产出后细化。
- 未改 `settings.json` / `.claude/settings.local.json`（保持 37，按 D41 只改主进程使用口径）。

### 9.3 R2 台账只读校对（不改写各条）
- 详见 `synthesis/qa/R2_ISSUES_REGISTRY-steward-check.md`。要点：registry 内部自洽（259 条、统计/无重复 id/FIXED 全有 fix_ref/open P0+P1=26/fixed_needing_verify=64/M-13 11 条 FIXED）；**但相对后续 fix 日志滞后**：fix-volumes-final-log 已关闭 F-01…F-08（R2I-0076…0084 仍 OPEN）、fix-themes-final-log 已关闭 TH-01…04、`inputs_missing` 仍列已落盘的 r2-group-*/themes-final-signoff/triage-closure-verification。建议由 registry owner 重跑归一；未逐条改写。

### 9.4 verify_all 与门禁修复
- 首次运行 `node workspace/scripts/verify_all.mjs`：FAIL 1（`state.csv.impl_tasks` 缺少表头列 `output`——因 state steward 上一轮把 impl_tasks.csv 重写为 9 列规范表：id,milestone,title,agent,status,commit,merge_commit,evidence,notes）。
- 修复：`workspace/scripts/verify_all.mjs` 的 `STATE_CSV_SPECS` 中 impl_tasks 表头同步为 9 列；`directives.csv` 补齐 implementation 列（见 9.1）。
- 复跑 full：**28 项 PASS 24 / FAIL 0 / WARN 4 / SKIP 0，门禁 PASS**（`synthesis/qa/VERIFY_ALL_STATUS.md` 生成于 2026-12-17T13:39Z）。WARN：audit.reports 37/43、audit.deep 35/43、dir.r2_deliverables 0/9（未落盘 9 项旧命名）、docs.links_spotcheck 8 断链（含 fix-r2-0026-log 的 1 条）。

### 9.5 提交与推送
- 本批含：多子进程新增/更新文档（R2 修复、M-13、R0 v0.3.2、ev-ledger v1.3、I-07…I-09 verdicts、合并报告、巡检报告、impl reviews 等）+ 本 steward 编辑的 directives/CLAUDE/AGENTS/queue/ideas/verify_all 脚本与日志；`git add -A` 后排除明显临时文件 `workspace/tmp_r2/apply-m13.cjs`、`workspace/tmp_r2/m13-pre-snapshot.json`（一次性脚本/快照，未提交）。
- docs 仓 commit 与 push 结果见本次回执（token 从 `.secrets/gh_token.txt` 读，不打印）。
- 遗留（未动，留给 merge runner/主进程）：`E:/新worldbox项目调查/game/Cargo.toml` 工作区有 1 行 repository 改动未提交（docs 仓内无 `game/` 目录，不属 docs 提交范围）；`workspace/state/impl_tasks.csv` 由 merge runner 并发更新（已含 i1-wbedit/i2-wbdata/i3-wbai/i3-wbnarrative/i5-wbrender/i6-life/i6-audio 等新 merged 行）。

---

## 10. 本轮追加（2026-12-18 深夜，22:0x–22:3x）——U42/D42、巡检 A–G 首轮落账、R2 后同步、基线刷新

### 10.1 用户指令 U42 / D42（敏捷可玩优先）
- 已写入两处 `用户全部指令记录.md`、`workspace/state/directives.csv`（D42，6 列完整）、`CLAUDE.md` §九、`AGENTS.md`、`queue.md` 顶部「敏捷迭代协议（D42）」、`GAME_DEV_REQUIREMENTS.md` 顶部「敏捷迭代声明」+ §8.6「敏捷 MVP 化原则」；`ARCH_HEALTH_PATROL.md` 新增 §7 巡检分诊（阻塞可玩 vs 非阻塞 backlog）。
- `queue.md` D42 协议要点：节拍（每轮/每波必须产出可运行可玩 build 或更接近可玩的增量）、任务分级（P0 阻塞可玩 / P1 必须 / P2 打磨 / P3 可砍延后）、MVP 化任务书（最小实现先合入，P2/P3 入 backlog）、时间盒、DoD（测试+门禁+接入主循环+审计/截图证据）、避免 demo 拼接、每 3–5 轮/波次 playtest/FHE、允许联网调研方法论。
- `GAME_DEV_REQUIREMENTS.md` §8.6：每个 F/页面可标 `[MVP 范围]`/`[V1]`/`[V2 门控]`/`[可砍]`（不改已有编号）；不降质（分层/可替换/技术债记账/后续加固）。

### 10.2 首轮巡检 A–G 落账 + 新台账
- `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` 建册：H-01…H-29（P0×29 逐条：摘要/分诊/转派任务/状态）+ H-30…H-36（P1×75 按线分组，清单见各线报告）；总览表 A–G 计数与报告路径；复检时间点（每 3–5 轮 / M1·V0 前 Deep 巡检）；D42 分诊汇总（阻塞可玩 22 条 / 非阻塞 backlog）。
  - 计数：A 6/14/9、B 4/11/12、C 1/10/10（报告已落盘，SUMMARY 待补）、D 2/7/11（P0×2 已随 `01bcad4` 修复待复验）、E 3/4/9、F 5/19/14、G 8/10/6（U40 闭环 0/8 步）。
  - 转派去向按主进程指示登记：arch P0×6→arch-sim-composition-root / arch-passgrid-cell-fix / i1-wbhash / v0-01 等；d P0×2→fix/patrol-d-p0（→main `01bcad4`）；e P0×3→fix-patrol-e-ci / gate-tooling-arch / i6-realdriver / pipeline；g P0×8→V0 任务 / 第一屏 / powers / custody / real-assets / V0_PLAYABLE_SLICE 等；f P0×5→fix-r2-c / fix-m14-hash-patrol-c / 需求基线更新。
- `queue.md`：巡检轮值节更新为首轮 A–G 结果登记表（报告路径+P0/P1/P2 计数+状态）+ 待整改项汇总 + 下一轮复检 + D42 分诊；V0 切片细化指向已落盘的 `synthesis/blueprint/V0_PLAYABLE_SLICE.md`。
- `probes.json`：R2 组 a/c/d/e/f 报告与 `prototype_time_machine_branch` 置 done（finished_at=报告 mtime）；`impl_i6_wx` → review_conditional；新增巡检 A–G 七条 done 探针（finished_at 取各报告 mtime）。

### 10.3 GAME_DEV_REQUIREMENTS 基线刷新（最小改动，保留他人段落）
- `§0 当前实现基线` / `在飞/待合分支` 行更新：game main（写时观测）`f5fba43`（pipeline-roundtrip）← `1a8754d`（i6-seedshare-v2）← `01bcad4`（patrol-D P0 fix）← `f888a23`（i6-timeline）…；**11 未合 main**（i6-eco、i6-wx、i3-wbnet、i6-realdriver、i5-atlas、i6-perf-regress、content-batch2、content-fix-lab、i6-content、i6-baseline、v0-01-wbapi-contracts）；已合（7ccccd7 之后）12 分支 + chore + patrol-D fix。**注：game main 每 10–20 分钟推进（写时从 3442e42→f888a23→1a8754d→f5fba43），以 `git log -1 main` 为准。**
- `§7` 标题/快照行/§7.2/§7.3 标题同步为 `f5fba43` / 11 未合；§7.1 表下加注：计数为 v2.0 快照（`7ccccd7` 口径），待 `game-dev-requirements` 子进程回填重算（未臆造新计数）；未改其它正文/编号。
- `impl_tasks.csv` 同步：i6-seedshare-v2 → merged（4d22782→1a8754d）、i6-pipeline-roundtrip → merged（c5e5230→f5fba43）、i6-timeline → merged（87557f6→f888a23）；i6-eco→da48f27、i6-wx→b8528cd、i3-wbnet→93b575b、i5-atlas→89da934、i6-realdriver→f963a40、content-batch2→5ca7839、i6-perf-regress→fe67875（仍非 merged，更新 branch tip/notes）；新增 `patrol-d-p0` 行（merged 01bcad4）。合计 39 行 + 表头。

### 10.4 清理
- 将一次性临时文件 `workspace/tmp_r2/apply-m13.cjs`、`workspace/tmp_r2/m13-pre-snapshot.json` 移至 `E:/c-drive-quarantine/`（精确 rename，未删除已有 tracked a*.json/scan.mjs）。

### 10.5 本轮提交与推送
- 提交与推送结果见本次回执；包含本批子进程产出（R2 fixes、ext backfill、ideas backfill、patrol 报告/ledger、V0_PLAYABLE_SLICE 等）与上述 steward 改动。
- 冲突/半成品检查：未发现冲突标记；因多子进程并发写（impl_tasks/probes/章节），提交为写时快照。

---

## 11. 本轮追加（2026-12-18 22:3x–22:4x）——D43：MVP_SCOPE_TRIAGE 冻结与优先级裁决

- **D43 记录**：`workspace/state/directives.csv`（D43，6 列）、`CLAUDE.md` §九、`AGENTS.md` §6。
- **`workspace/state/queue.md` 顶部**新增「D42 冻结与优先级（D43 主进程裁决）」：MVP-V0 174 / V1 142 / V2 32 / CUT 24（372 条 v2.2；v2.0 折算 174/140/30/18）；24 条冻结集（I-09 F-192…196、I-08 P2 铸造器、I-05 D-lite、4096²、content batch2/3 扩展、SHOULD/MAY、Mod UI/钩子/热重载/分发、联机大厅/玩法、LLM 叙述、回放剪辑/成就、地图编辑器、Coin 等）；已在进行/已完成收尾分支照常合入（content-batch2 已修好则合；i3-m5-custody-jobs-build、i6-audio-kira、i6-evo-observatory-p0、i6-perf-regress 等收尾入 backlog/V1，不再新派 V1/V2）；Iter-0…Iter-5 表 + 每迭代 DoD；裁决摘要；在飞与待派（已派 v0-01/02/03/05/06/14/16/17、i5-first-screen、i6-real-assets、i6-powers-handlers 等；待派 v0-12-hud-panels 待 first-screen、v0-15 audio 收口等）。
- **`GAME_DEV_REQUIREMENTS.md`**：§0 新增「MVP 分级（D42/D43 裁决）」行；新增 §8.7「D42 MVP 分级（MVP-V0/V1/V2/CUT）与冻结清单（D43 裁决）」含分级表、迭代节拍、裁决（FHE-R07、FHE-R14、V0_PLAYABLE_SLICE §7.1、M9 前 3 人内测 / V0b 前 5 人走查、质量红线/hardening backlog）。
- **`ARCH_HEALTH_PATROL_LEDGER.md` / `ARCH_HEALTH_PATROL.md`**：分诊措辞更新为「阻塞可玩（当轮修）/ 非阻塞（入 hardening backlog）」，并加 D43 冻结说明（存量债冻结、新增零容忍）。
- 提交：含 7b245f1 之后其他子进程 commit（fix-r2-a/c/d、apply-ideas-i09、apply-fhe-backfill、check_layering 等）与最新未提交产出；冲突扫描无冲突标记；排除 tmp（`workspace/tmp_r2` 仍为 tracked 旧 a*.json/scan.mjs，无新增未跟踪临时文件）。

---

## 12. 本轮追加（2026-12-18 深夜 22:5x–23:3x）——main-health 台账补齐 + D44 依赖白名单裁决

- **入库提交**：含 `apply-fhe-backfill`（bb2d022）、`content-abilities-fix` 主体（03a483b）、`creature-lab`（a34f11c）、`fix(patrol-f)`（628db85）、`docs(agile)`（c9abccd）等新提交与未提交产出。
- **按 `main-health-check-r1` 维护台账**：
  - `synthesis/ops/game_merge_status.md` 刷新至写时 main `53b5d43`（23 个合并/提交；未合队列动态 20–24 个；测试口径 1699 passed / 0 failed / 10 ignored @53b5d43）；补入 fix/patrol-d-p0、i6-seedshare-v2、i6-pipeline-roundtrip、i6-wx、content-batch2(i6-content)、i3-wbnet、i5-atlas、m1-gen-spinup-preview、v0-slice-scenarios、arch-sim-composition-root 行。
  - 新增 `synthesis/ops/merge-train-summary-46f4fda.md`（f888a23→53b5d43 合并列车 10 条：merge hash/分支/测试数/来源报告）；确认 `46f4fda` 报告已由 `merge-i6-content-2026-12-17.md` 补齐（health check 指出的缺口已闭）。
  - `impl_tasks.csv`：i5-atlas → merged(89da934→8b3d26e)；新增 m1-gen-spinup-preview 行；i6-wx/i3-wbnet/content-batch2 等已由 merge runner 更新。
  - `ARCH_HEALTH_PATROL_LEDGER.md`：main 观测推进；H-10 → FIXED（i5-atlas 8b3d26e）；H-12/H-13 → VERIFIED；H-16 → FIXING（verify_all 已接 arch.layering）；H-18 → FIXED（基线刷新）；H-01/H-07 → FIXED（arch-sim-composition-root 53b5d43，待复验）；H-24/25/26 补合并进展；新增 H-37（台账滞后，FIXED）、H-38（真实 driver 缺，FIXING）、H-39（46f4fda 报告，FIXED）、H-40（重复 patch，P2 backlog）、H-41（worktree/docs 快照，P2 backlog）；登记 main-health 结论「绿核心/黄台账」。
  - `GAME_DEV_REQUIREMENTS.md`：§0/§7/§7.1 注/§7.2/§7.3 基线刷新至 53b5d43（动态未合列表）；NFR-05/06 加 D44 注。
  - `queue.md`：在飞与待派更新（未合列表动态 + 已合 V0 解阻 + 待派 v0-12-hud-panels/v0-15 audio 收口等）；追加 D44 裁决块。
- **D44 裁决**（主进程）：`wb_app`（L4）可依赖下层 L0–L3（`wb_world`/`wb_sim`/`wb_save`/`wb_data`/`wb_path`/`wb_api`/`wb_core`/`wb_render`/`wb_headless`）；`wb_headless→wb_app` 仍禁止；下层不得反向依赖 L4；`wb_render`/`wb_audio` 表现层内部依赖规则保持。写入 `directives.csv`（D44）、`CLAUDE.md`、`AGENTS.md`、`queue.md`、`CONTRACTS-R0.md` §8.5（`V04-CRATE-01`，v0.4 候选：CRATE-13 依赖列 + 允许边）、`GAME_DEV_REQUIREMENTS.md` NFR-05/06。
- 未改动 `settings.json`；未触碰 game 仓工作区（只读 git 查询）。

---

## 13. 本轮追加（2026-12-18 深夜 23:4x–23:5x）——patrol-g-r2 53 条状态采纳、r2 巡检登记、HB↔H 映射、D45

- **采纳 `patrol-g-requirements-r2` 53 条建议**：`GAME_DEV_REQUIREMENTS.md` 精确替换 53 行状态字段为 `[已实现-最小]`（附 merged commit/模块证据；不改编号）：F 45 条（F-09/12/28/33/43/44/53/54/59/60/75/83/85…89/96/97/105/113…119/125/127/128/130/141/144…147/149/150/154/155/159…162/187）+ ART 5（ART-05/10/11/15/26）+ AUD 2（AUD-03/07）+ PLY 1（PLY-22）。更新 §7.1 计数（F 96/5/90+延后5、ART 7/0/33、AUD 2/25/1、PLY 1/1/28、UI 0/5/26）；§0/§7/§7.2/§7.3 基线到写时 main。
- **impl_tasks.csv**：新增 V0 行 19 条（v0-01/03/04/05/06/08/12/14/16/17/18、i5-first-screen、i6-powers-handlers、i6-real-assets-a1(+extra)、i6-audio-kira、arch-sim-composition-root、arch-passgrid-cell-fix、fix-patrol-e-ci、content-registry-addendum）；更新 i6-realdriver（06f570d 审校中）、i6-eco（a4f65de 修复中）。合计 60 行。
- **queue.md**：在飞与待派重写（未合分支动态 + v0-01 修复中 / v0-05 fix / v0-06/v0-18/v0-17/content-registry 入队 / i6-powers-fix / i5-first-screen 审校中 / v0-12 在飞 / v0-03/v0-04/v0-08-slice-run/v0-16 / patrol r2×5 / real-assets-extra）；新增 D45 块与派生任务（V0 后/V1 待派）。
- **ARCH_HEALTH_PATROL_LEDGER.md**：H-14 → FIXED（main 1f5be7e CI dependency-gate fix + patrol-E quick fixes）；新增 §2.2 r2 轮登记（B r2 完成 P0=6/P1=14/P2=12；G r2 完成 P0=2/P1=7/P2=5；A/D/E/F/C r2 在跑；A raw 已落盘）+ r2 新条目 H-42…H-52（组合根哈希口径断裂、哈希多源、类型多口径、UI 冲突、组合根/PowerHandler 分叉、存档可替换性、总账/看板、D43 例外、审校追认）。
- **新建 `synthesis/qa/hardening-ledger-map.md`**：HARDENING_BACKLOG（HB-001…111）与 ledger（H-01…H-52）双向映射（76/111 HB 已映射；19 H 被引用；未映射 35 HB 与未覆盖 33 H 列出待补链）。
- **D45 记录**：`synthesis/qa/master-rulings-r0-v04.md` 裁决写入 `directives.csv`（D45）、`CLAUDE.md`、`AGENTS.md`、`queue.md`（含总则 3 条与派生任务 arch-p0-types-unify/gen-history-slot16/water-flag-unify/doc-r0-v04-publish/docs 同步项）。
- **核对**：directives.csv 含 D41/D42/D43/D44/D45 且 6 列一致（45 行）；CLAUDE.md/AGENTS.md 均已同步 D41–D45。

---

## 14. 本轮追加（2026-12-18 凌晨 00:3x–00:5x）——r2 巡检收口、D46 单一真源、C-08 措辞修正、基线/队列/impl_tasks

- **提交推送**：含 `3463d19`（fix-patrol-f-r2）、`53ccdc5`（apply-r0-v04-rulings）、`ebcabdc`（v0-acceptance-checklist）等既有提交与最新未提交产出（artqa、content-ui-strings-audit、hardening-s-batch1-log、patrol r2 报告、impl reviews 等）；排除 tmp。
- **D46（单一真源 UI/字体）**：写入 `directives.csv`、`CLAUDE.md`、`AGENTS.md`、`queue.md`——UI 图标/九宫格/光标/令牌以 `assets/ui/atlas_ui.*` 为唯一权威；`assets/art` icons 仅世界/物种/物品并加 `art_` 前缀；字体以 `assets/fonts/` 为唯一真源（art 位图字体 deprecated；回退 Fusion Pixel→Noto 子集→bitmap8）。
- **`master-rulings-r0-v04.md` 加注**：C-08 PowerHandler 措辞修正——handler 只读 preview/resolve，apply 在 PowerHost/PowerRuntime（依据 main b0eeaf6 现状）；语义不变。
- **ledger 更新**：main 观测 → 写时 `a84e261`；r2 表 A/C/D/E 更新（全部完成）；H-20 → FIXED（9a12f0e m14 收口）；H-53/H-54/H-55 → FIXING 补修（fix-patrol-f-r2 3463d19 / docs-chunk168-sync / wbnet-hashcadence）；新增 H-58（C r2 P0 关闭：abcab95→main a84e261，pairs.rs 无 panic、allow 49/49；P1 7 项）、H-59（D r2 P0：D-21/22/23）、H-60（E r2 P0 / fix-patrol-e-r2 在进行）、H-61（B r2 新 P0×6/P1×14 待派 backlog）、H-62（A r2 待合项 P1×6/P2×5）、H-63（F r2 修复 3463d19 文档侧）。
- **R2_ISSUES_REGISTRY**：JSON 增 `r2_patrol_round`（各线计数/修复/ledger 映射）；MD 追加 r2 巡检轮表。
- **queue.md**：在飞/待派刷新（m14 9a12f0e 已合；b0eeaf6 V0-01 已合；v0-05 修复；v0-17/v0-03/v0-04；i6-realdriver/eco/real-assets/content-registry/v0-14/v0-18-fix/v0-06-fix/v0-08/v0-12/v0-16；patrol r2×5；review 队列；待派 backlog）；追加 D46 块。
- **GAME_DEV_REQUIREMENTS**：§0/§7 基线刷新至写时 main（a84e261）/28 未合；53 条状态建议已在上一轮更新，不重复。
- **impl_tasks.csv**：v0-01-wbapi-contracts → merged(b0eeaf6)；新增/更新 fix-patrol-c-r2(merged abcab95→a84e261)、fix-m14-hash-patrol-c(merged 9a12f0e)、hardening-s-batch-1、i6-fonts-ui-assets、v0-10b-assets-bind 等；各在飞分支 tip 更新（共 65 行）。

---

## 15. 本轮追加（2026-12-18 凌晨 03:3x–03:5x）——r2→r3 进展、D47、基线/impl_tasks/queue

- **D47 记录**：`directives.csv`、`CLAUDE.md`、`AGENTS.md`、`queue.md`——采纳 `V0_INTEGRATION_WIRING_PLAN.md`：T1–T9 波次；主进程裁决 V0 集成期按计划 W1–W9 推进；接受 `WB_API_VERSION=2` 并记入 v0.4 注记。
- **ledger**：main 观测 → 写时 `9933317`；新增 §2.3「r2→r3 进展登记」（按 first-parent 核对 25+ 次合并/修复：v0-05/17/first-screen/passgrid/v0-03/04/12/06/18/16b/powers/eco/real-assets(+extra)/fonts-ui/wbnet-hashcadence/arch-p0-types-unify/perf/content-alignment/patrol-e-r2/T1/simroot-p1-fix/patrol-c-r2/patrol-d-r2/m14+GEN_VERSION=3）；H-05/H-44…H-49/H-53…H-55/H-58…H-60 状态更新（FIXED/VERIFIED/FIXING）；新增 H-64（V0 集成期剩余 T2/T3/T4/T5/T6a/T7/app-three）、H-65（r3 巡检/审校队列）、H-66（非 V0 在飞）。
- **GAME_DEV_REQUIREMENTS**：§0/§7/§7.3 基线刷新至写时 main（9933317）/19 未合；§7.1 按逐行状态重算 F 96/5/90+延后5（未变化），ART/AUD/PLY/UI 沿用 r2 口径，注记「与 patrol-g-r3 冲突以后出者为准」。
- **impl_tasks.csv**：同步近批已合（v0-05/17/first-screen/passgrid/v0-03/04/12/v0-06/18/16b/v0-01、powers、eco、real-assets±extra、fonts-ui、wbnet-hashcadence、arch-p0-types-unify、perf、content-alignment、patrol-e-r2/T1/simroot-p1-fix/patrol-c-r2/patrol-d-r2、content-lang-pack、m14），在飞（T2 467f9bd、T3 1cc7f9f、T4 86c62de、v0-08/v0-10b/v0-14/v0-16、hardening-s-batch-1/2、arch-ai-dsl-unify、i6-headless-validate-content、i6-audio-kira、i6-realdriver 等），共 80 行。
- **queue.md**：在飞/待派刷新（已合近批、在飞 T2/T3/T4/T5/T6a/T7/app-three、审校/巡检 r3/verify-v0-live/hardening-s-batch-3、非 V0 收尾）。
- **提交**：含 docs 既有新提交 `08ab97b`/`800a110`/`a1340dc`/`823a153` 等与未提交产出（merge reports、impl reviews、fix logs、patrol r2/r3 报告、hardening 日志、disk-cleanup 等）。


## 16. 本轮追加（2026-12-21 02:0x–02:3x）——恢复基线回填：D48–D50、queue/impl_tasks/ledger、A1/A5/A7 摘要

- **角色**：state-steward-1（文档仓状态文件与台账维护，D33）；只改状态文件与台账/本报告，不改章节正文；`game` 仓只读 git 查询（例外：按主进程催办建立 `feat/daynight-tint` branch+worktree，见下「异常」）。
- **输入**：`tmp/recovery/A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`（A2/A3/A4 未落盘）；`workspace/state/{directives.csv,queue.md,impl_tasks.csv}`；本台账；`ARCH_HEALTH_PATROL_LEDGER.md`、`game_merge_status.md`；`game` 仓 `git log/branch` 只读核对。
- **D48–D50 记录**（`workspace/state/directives.csv`，追加时末行 D47；D51 由并行进程落盘）：
  - **D48**（主进程裁决）：V1_SCOPE_PLAN 裁决——D-V1-01…08 全部采纳推荐 A（V1a/V1b 门控；V1-P01…P14 14 条出口；神力 V1a ≥20 项→V1b 41+10 全谱；守 40 T0+26 生境、content-batch2 维持冻结；Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；只承诺 zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲+≥40 SFX；只承诺 Windows 离线单包）；V1 执行一律在 V0/M9 关闭后（D43）。
  - **D49**（主进程裁决）：`wb_app` default features 必须为空，bevy 仅可选 feature `bevy_view`（LAY-DEP-03 门禁保持 P0 不变）；可玩桌面构建 `cargo build -p wb_app --release --features bevy_view`（脚本 `scripts/build_playable.sh`）；不放宽门禁。
  - **D50**（用户消息）：恢复会话后并发口径——最多 32 子进程（主进程自限，不改 settings.json）、在飞 30+、大量并行分配任务；**02:2x 主进程更新为「最多 40 子进程、在飞 30+，项目 `.claude/settings.local.json` 并发 env 37→40（全局 settings.json 不改）」**——已同步改 `directives.csv` D50 行与 `queue.md` 调度口径（并补注 D51 行）。
- **`workspace/state/queue.md`**：
  - 新增顶部「2026-12-21 恢复基线（现状快照；主进程会话恢复）」：恢复盘点快照（main `f67303a` / 未合 24 / docs `c443b4f` 已推 / E 盘 ~293GB / 300,496 行 / 2,213 测试）、写时观测（main `9dc0e00`→`785dd4d`、未合 29–33 动态）、V0 实测 0/14/3/1、八步闭环 0/8、verify_v0 FAIL 原因（E：规范截图 0 张 + `--screenshot-script v0` exit 2；F：`--soak` 缺 + longrun p99 55–59/158.6 ms > 4/8 ms；B/C/D/G PENDING）、关键缺口（双组合根/神力空转/回放式存档/FirstAtlas/中文只探测/bevy 默认冲突）、恢复裁决 D48–D50、r3 未关闭项、A7 速览。
  - 「调度口径」更新为 **D50：最多 40 子进程、在飞 30+，`settings.local.json` env 37→40**；旧 D41（34）/D34（37）作废留档。
  - 「在飞与待派」更新为 2026-12-21 02:20 实测清单（V0 主线/集成 15 条：`feat/v0-integ-t34/t56/t2`、`feat/v0-T7-port`、`feat/v0-T7-real-scenario`、`feat/v0-T8d-app-bridge`=`v0-app-three`=`app-soak`、`v0-08`/`v0-10b`/`v0-14`/`v0-T2…T6a`/`v0-16`；新起小修 8 条：`fix/hardening-r3`、`fix/perf-spike`、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/daynight-tint`；非 V0 收尾 13 条；已合 main 近批 `f67303a`/`9dc0e00`/`785dd4d`）。
- **`workspace/state/impl_tasks.csv`**：`hardening-s-batch-1` → `merged`（commit 455ef23 / merge_commit `f67303a`、tag `impl-hardening-s-batch-1-v1`）；核对全部 `merged` 行的 `merge_commit` 均为 main 祖先（0 异常）；在飞 tip 更新（v0-T2-session-save 202fa68、content-registry-addendum 13b9df9、i6-perf-regress 036b4bd）；新增本轮在飞行 29 条（含 `i6-evo-observatory-p0` merged 44bfee2→9dc0e00、`fix-bevy-default-gate` merged 201ecf5→785dd4d，以及 `feat/v0-integ-t34/t56/t2`、`feat/v0-T7-port`、`feat/v0-T7-real-scenario`(wip 保全 cc9d50e)、`feat/v0-T8d-app-bridge`、`feat/v0-app-three`、`feat/v0-T5-fauna-save-view`、`feat/v0-T6a-powerruntime-borrow`、`fix/hardening-r3`、`fix/perf-spike`、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/daynight-tint`、`feat/app-soak/app-menu-v0/art-pack-swap`、`feat/p07-entity-ext` 等）；共 108 行 + 表头（9 列结构保持）。
- **`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`**：main 观测 → `f67303a`（注明写时已 `9dc0e00`→`785dd4d`）；顶部加恢复盘点快照行；新增 **§2.4「2026-12-21 恢复盘点（A1–A7 只读盘点 + D48–D50；r3 未关闭 P0/P1）」**：H-67（patrol-c-r3 P0×2：6 处新增生产 expect → `fix/hardening-r3`；`default=["bevy_view"]` → D49 已合 `785dd4d`）、H-68（C P1×9）、H-69（D P1×3：D-36 读档 tick 无上界、D-37 powers Drag、D-38 → `fix/hardening-r3`）、H-70（F P0×2/P1×14：bevy 默认 → D49；Chunk 168 vs 152；v0.4 候选判别码/签名/API=2）、H-71（B/E/G r3 摘要与 V0 主线）、H-72（恢复盘点 A1/A5/A7 与 D48–D50）；标注 r3 未关闭项由 `fix/hardening-r3` / `fix/bevy-default-gate` 等处理。
- **`synthesis/ops/recovery-baseline-2026-12-21.md`**：新建——恢复基线表 + A1 摘要（V0 0/14/3/1、verify_v0 失败原因、最短路径、双栈根因）+ A5 摘要（规模、双组合根、神力空转、WSIM v2 存档、features 冲突、资产/字体/内容/CLI）+ A7 摘要（31 条待裁 + 5 建议、D-V1-01…08、S-01…S-05、本轮 D48–D50 与 D51 注、A7 关键建议）+ 在飞快照 + 本轮改动与异常项。
- **提交与推送**：`git add -A`（剔除明显垃圾 `tmp_sx.html`（反爬验证页 HTML，已删）；包含并行子进程落盘的 `synthesis/qa/impl-review-v0-{T5,T6a,app-three}*`、`artqa-v0-r2-2026-12-21*`、`.agents/notes/implemented/2026-12-21-*`、`synthesis/ops/{SUBAGENT_CHARTER,v0-closure-plan-2026-12-21,merge-i6-evo-observatory-p0-2026-12-21}.md`、`synthesis/qa/agent-notes/`、`synthesis/blueprint/{INBOX,SHARED_CONTEXT,V1_SCOPE_PLAN,iteration-log}.md`、`CLAUDE.md`/`用户全部指令记录.md`、`.claude/settings.local.json`（并发 env 37→40，D50 更新））→ commit → `push_github.sh` → `ls-remote` 核对（结果见复盘子进程回执与 `tmp/recovery/STATE-steward-1.md`）。
- **异常/待确认**：
  - A2/A3/A4 未落盘（`tmp/recovery/` 仅 A1/A5/A6/A7）。
  - `game` main/分支在写时高速变化（`f67303a`→`9dc0e00`→`785dd4d`；未合 24→33），状态文件为 02:2x 快照；后续增量交 state-steward-2。
  - `feat/daynight-tint`：按主进程催办建 branch+worktree（`game-worktrees/daynight-tint` @9dc0e00）后，另一子进程在同一 worktree 并行写入（`daynight.rs`、`wb_render/src/{lib,lighting}.rs`、`scene.rs`、`raster.rs`、`app_shell.rs`、`lib.rs` 两套设计并存、未提交）；本进程为避免互相覆盖未再改动、未提交首个提交——待主进程指定单一 owner 收敛。
  - 未触碰 `game_merge_status.md`（其停在 2026-12-17 深夜 `53b5d43`，早于本轮；本轮任务未要求改写；建议后续由 merge runner/steward 刷新）。


---

## 17. 本轮追加（2026-12-21 03:0x–03:3x）——wave1 同步：已合/在飞回填、审校摘要、patrol r4 登记、IDEAS I-10/I-11/I-12

- **角色**：state-steward-2（文档仓状态文件与台账维护，D33/D51）；只改状态文件与台账/本报告；`game` 仓只读 git 查询（`git log -1 <branch>` / `git merge-base --is-ancestor` / `git rev-parse`），未提交/未合并/未推 game。
- **清理/卫生**：删除 docs 仓内误落的两处缓存/抓取垃圾：`参考项目/workspace/.npm-cache/`（24M，70 个 npm 缓存文件，未跟踪；已改 `npm_config_cache=E:/npm-cache`）与 `参考项目/tmp_a.html`（500 KB Steam News 抓取页）；`tmp_a.html` 由并行子进程在提交前生成，已删。GitHub 个人访问令牌前缀正则（两种 GitHub token 前缀）对全部 tracked + 未忽略未跟踪文件（7,302 个，排除 .npm-cache）扫描**真实令牌 0 命中**（唯一命中为 `用户全部指令记录.md:125` 的既有脱敏占位文本「已脱敏，勿外传，建议轮换」，HEAD 基线已存在、非真实令牌）；`.secrets/` 不在仓内（仓外 `E:/新worldbox项目调查/.secrets/gh_token.txt`）；无新增 >2MB 二进制（新增 docs 文件最大 ~112 KB）；未发现冲突标记。
- **`npm_config_cache=E:/npm-cache npm run verify-notes`**：3 段全部 `ok`（tree 27 notes / format 27 notes / archived 0）；两次运行（并行子进程新增 notes 前后）均 ok。
- **`workspace/state/impl_tasks.csv`**（108 → 118 行 + 表头，9 列结构保持，CSV 往返逐字节稳定）：
  - 已合 → `merged`：`content-registry-addendum`（13b9df9→`cd4809f`）、`v0-T5-fauna-save-view`（f602f94→`e8ee520`）、`v0-T6a-powerruntime-borrow`（d6e7bc6→`e8ee520`）、`v0-integ-t56`（0643417→`e8ee520`，新增行）、`v0-integ-t2`（29e2389→`01bda43`，注明 TRAIN-wave1 记 12 failed / 本 commits 本地未 tag 未推送 + 03:14 工作树 v0_save.rs 修复中）、`v0-T2-session-save`（202fa68→`01bda43`，被 integ-t2 取代）、`feat-p07-entity-ext`（0bbecbd→`e8ee520`）、`feat-robustness-tests`（e8ee520→`e8ee520`，0 ahead）。
  - 在飞 tip 刷新（03:21 实测）：`v0-integ-t34`→8f6313b、`v0-T7-port`→96a2af8、`v0-T8d-app-bridge`→5b607ea、`fix-hardening-r3`→d69d02e、`fix-perf-spike`→920df95、`fix-life-births`→bd99430、`fix-life-names`→010f34b、`fix-content-balance-v0`→3cc7ae8、`fix-verify-v0-calibration`→c643064、`feat-cjk-font-render`→2fc8d2f、`feat-daynight-tint`→fb74a48、`feat-app-soak`→e958fb0、`feat-app-menu-v0`→8450667 等 + notes 写入审校结论摘要。
  - 新增在飞行：`v0-integ-t2-fix`(7452b7f)、`v0-T6b-powers`(8ec59dd)、`feat-shots-baseline-v0`(b8f2e08)、`feat-ci-workflow`(8926384)、`feat-validate-content-port`(16f8242)、`feat-app-assets-wire`/`feat-onboarding-v0-min`/`feat-v0-flow-script`(738d719 别名)、`feat-i6-perf-regress-port`(55dedbe)。
  - 写时 game main = `01bda43`，`--no-merged main` = 46。
- **`workspace/state/queue.md`**：追加「2026-12-21 02:45 进度」节（已合列表含报告/tag/测试数、在飞清单、审校结论摘要：app-three/T2/T5/T6a/artqa/patrol-a-b-r4/playtest-wave1/branch-triage、IDEAS D52/D53）。
- **`workspace/state/ideas.json`**：增 I-10（adopted_partial, D52, verdict）、I-11（exploring）、I-12（adopted_partial, D53, 辩论待补）；与 `IDEAS_REGISTRY.md`（I-10 adopted_partial / I-11 exploring / I-12 adopted_partial）及 verdict.md 一致（verify_all state.ideas_sync 规则）。
- **`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`**：追加 **§2.5 patrol A/B 线 r4 登记**（P0=3/P1=7/P2=9，`ARCH-20261221-01…19`；报告 `synthesis/qa/patrol-a-b-r4-2026-12-21.md` / `-SUMMARY.md`；快照 `785dd4d`；`check_layering --no-baseline` P0=0/WARN=66）。
- **提交**：`git add -A` → commit `docs(state): 2026-12-21 wave1 sync — rules sync D48-D51/U44, reviews (app-three/T2/T5/T6a/artqa/validate), patrol r4 AB, ideas I-10..I-13, merge reports` + `Co-Authored-By: Claude Code <noreply@anthropic.com>` → `push_github.sh`（GH_TOKEN 显式由 `../.secrets/gh_token.txt` 注入进程 env，未打印/未落盘；代理 127.0.0.1:7892）→ `git ls-remote origin main` 核对（结果见 `tmp/recovery/STATE-steward-2.md` 与回执）。
- **异常/待确认**：
  - `game` main `01bda43` 合并后测试红灯（12 failed，T2 P1-1 16E 解码）；本地 main 未 tag 未推送（远端 game 仍 `e8ee520`）；本轮状态按「已合入本地 main」如实回填并注明红灯。
  - `feat/v0-integ-t34` 03:10 合入 attempt 冲突已 abort（改派 integ-t34-r2）；`feat/v0-integ-t2-fix` 与 main 01bda43 树逐字节相同（TRAIN 记）。
  - `feat/validate-content-port`：任务书口径「已审待合」，但 docs 仓与 `tmp/recovery/` 未见独立审校报告（TRAIN-wave1 03:16 记「审校中」）→ 按实际观测回填在飞，审校结论以审校子进程落盘为准。
  - 本轮并行子进程仍在持续写入 docs 仓（提交时为写时快照）；`tmp/*.log` 不在 docs 仓内（仓外 `E:/新worldbox项目调查/tmp/`），`repos/`/`web_refs/` 已 gitignore。


---

## 18. 本轮追加（2026-12-21 04:1x–04:5x）——wave2 同步：已合/在飞回填、审校摘要、IDEAS I-11/I-12 辩论与 I-13 探索、merge 报告纳入

- **角色**：state-steward-3（文档仓状态文件与台账维护，D33/D51）；只改状态文件与台账/本报告；`game` 仓只读 git 查询（`git log/branch/rev-parse/merge-base`），未提交/未合并/未推 game、未打印 token。
- **卫生**：docs 仓未跟踪未忽略文件逐个检查大小（最大 118 KB）与 GitHub 令牌前缀正则（两种 PAT 前缀）**0 命中**；`.secrets/` 不在仓内（仓外 `E:/新worldbox项目调查/.secrets/gh_token.txt`）；无新增 >2MB 二进制、无 `.log`/`.tmp` 入库；未发现需删除的明显垃圾。
- **`npm_config_cache=E:/npm-cache npm run verify-notes`**：3 段全部 `ok`（tree 27 notes / format 27 notes / archived 0）。`node workspace/scripts/verify_all.mjs --fast --no-write`：FAIL 1 项 `dir.ideas_verdicts`（I-11/I-13 无 verdict.md，探索中预期）、WARN 2 项（`arch.layering` P0=0/WARN=65 head ecfd0ba；`state.ideas_sync` 修复前 I-13 未登记 → 本轮已补登，见下）。
- **`workspace/state/impl_tasks.csv`**（118 → **122 行** + 表头，9 列结构保持，CSV 往返逐字节稳定）：
  - 已合 → `merged`：`i6-art-polish-r2`（099a732→`c36aebb`）、`feat-ci-workflow`（8926384→`81a9918`）、`feat-validate-content-port`（16f8242→`fe52f15`，+审校落改 `1eb7c13`）、`v0-T3-content-bootstrap-driver`（1cc7f9f→`db43093`）、`v0-T4-chronicle-producers`（86c62de→`db43093`）、`v0-integ-t34`（8f6313b→`db43093`）、`fix-verify-v0-calibration`（c643064→`d2f0531`）、`feat-i6-perf-regress-port`（6a0d3ea→`ecfd0ba`）；`v0-integ-t2` 补记 3932014/d259265 修复 + tag；`fix-bevy-default-gate` 补记 15332f8 已随 968c43b 入 main。
  - 新增行：`v0-integ-t34-r2`（69238ee→`db43093`）、`v0-app-stack`（b71e05e）、`v0-app-three-r1`（9183484）、`fix-t56-audit-fixes`（ab97deb）。
  - 在飞 tip 刷新（04:54 实测）：`v0-T7-port`→39bceea、`v0-T8d-app-bridge`→5ef63fc、`v0-T6b-powers`→1887390（附审校 7.2/10）、`fix/perf-spike`→b8005e5、`fix/content-balance-v0`→ecfe7ae、`feat/cjk-font-render`→1a2396f、`feat/app-menu-v0`→585befb、`feat/art-pack-swap`→35b25fc、`feat/v0-flow-script`→1e6d3fe、`v0-integ-t2-fix`→f31ac32；`feat-p07-entity-ext` 改回 `in_flight`（f85752c，0bbecbd 祖先在 main、f85752c 未合）；`i6-audio-assets-mvp` 记「审校 7.6/10；主进程裁决暂缓不合 → backlog/V1」；`i3-m5-custody-jobs-build` 记复验 8.1/10；`i6-headless-validate-content`/`i6-perf-regress` 记「已被本波合入分支取代，待批清理」。
  - 写时 game main = `ecfd0ba`，`git branch --no-merged main` = 41（含 `feat/v0-T6b-powers-fix` 别名 @1887390）。
- **`workspace/state/queue.md`**：追加「2026-12-21 04:10 进度」节（wave2 已合 6 项含报告/tag/测试数、在飞 41 分支分类清单、审校结论摘要：art-polish 8.4 / audio-assets 7.6 暂缓 / validate-content 7.7 / T6b 7.2 / custody recheck 8.1 / content-registry recheck 8.6 + 早前同轮口径、IDEAS I-11/I-12 辩论与 I-13 探索）。
- **`workspace/state/ideas.json` + `synthesis/ideas/IDEAS_REGISTRY.md`**：新增 I-13（exploring，exploration.md）；I-11 补 `debate` 字段与 note（辩论已落盘）；I-12 note 更新为「debate.md 已落盘」；`IDEAS_REGISTRY.md` 同步三行文字（并行子进程已写入 I-13 行与 I-11 辩论文件，本轮补齐 ideas.json 与状态文字）。
- **`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`**：首个 commit（`319575c`）时仅见 `patrol-a-b-r4-2026-12-21*`（已在 §2.5 登记）→ 仅追加 §4 变更记录一行；**提交推送后（04:5x）`synthesis/qa/patrol-c-d-r4-2026-12-21.md` 与 `impl-review-daynight-tint-2026-12-21*` 落盘 → 追补 §2.6「patrol C/D 线 r4 登记」**（H-76…H-78：C 线 P0=2/P1=6/P2=6 + D 线 P0=3/P1=6/P2=8 = **P0=5/P1=12/P2=14（31 条，`ARCH-20261221-20…50`）**；开工 `9dc0e00`、最新 main `ecfd0ba`；r3 的 D-36/D-37 升级为 P0；r4 两线合计 P0=8/P1=19/P2=23 共 50 条），随追补 commit 纳入。另记 `impl-review-daynight-tint` 7.5/10 有条件通过 P0=0/P1=2/P2=5（feat/daynight-tint @fb74a48；对 main ecfd0ba 零冲突、对 app-three 3 文件语义冲突；未合）。
- **纳入的新报告/文件**：`synthesis/ops/merge-{ci-workflow,i6-art-polish-r2,v0-integ-t2,v0-integ-t34-r2,validate-content-port,verify-v0-calibration,i6-perf-regress-port}-2026-12-21.md`；`synthesis/qa/impl-review-{i6-art-polish-r2,i6-audio-assets-mvp,validate-content-port,v0-T6b-powers}*.md`；`synthesis/qa/impl-review-{i3-m5-custody,content-registry-addendum}-recheck-2026-12-21*.md`；`synthesis/qa/agent-notes/review-{old-1,old-2,t6b,validate-content}/...`；`synthesis/ideas/I-11-first-minute-magic/debate.md`、`I-12-logic-swap/debate.md`（+ notes）、`I-13-auto-balance/exploration.md`（+ notes）。
- **提交与推送**：`git add -A` → commit `docs(state): 2026-12-21 wave2 sync — D52/D53 rulings, V0 checklist r3, GDR v2.4, reviews, merge reports, ideas I-10..I-13` + `Co-Authored-By: Claude Code <noreply@anthropic.com>` → `push_github.sh`（GH_TOKEN 由 `../.secrets/gh_token.txt` 注入进程 env，未打印/未落盘；代理 127.0.0.1:7892）→ `git ls-remote origin main` 核对（见 `tmp/recovery/STATE-steward-3.md` 与回执）。
- **异常/待确认**：
  - `game` main 在写时高速推进（`01bda43`→`ecfd0ba`，04:24–04:35 间 4 次合并）；状态文件为 04:54 写时快照，后续增量以 `git` 实际为准。
  - 未发现 C/D 线 r4 巡检报告；`feat/v0-T6b-powers-fix` 为写时新出现的别名分支（与 `feat/v0-T6b-powers` 同指 1887390），未单列 CSV 行。
  - 并行子进程仍在写入 docs 仓（I-11 debate 等为本轮期间新落盘），提交时已全量纳入。

---

## 19. 本轮追加（2026-12-24 恢复轮）——wave3/4/5/6 全量回填：D54/D55、ideas.json、impl_tasks 139 行、queue 恢复进度、ledger §2.7（r4 E/F/G + r4 总计）、报告纳入

- **角色**：state-steward-5（文档仓状态文件与台账维护，D33/D51）；只改 `参考项目` 状态文件/台账/本日志；`game` 仓只读 git 查询（`git log/branch/rev-parse/merge-base`），未提交/未合并/未推 game、未打印 token、未写 C 盘。**2026-12-24 会话中断后由主进程续派：状态回填完成后提交推送。**
- **卫生**：docs 仓未提交项逐个检查：最大 112 KB（`synthesis/ideas/I-13-auto-balance/debate.md`）；`ghp_`/`github_pat_` 前缀正则扫描——未提交/新落盘文件 **0 命中**（既有 `用户全部指令记录.md:125` 为 HEAD 基线已存在的脱敏占位 `github_pat_***[已脱敏]***`，非真实令牌、未改）；`.secrets/` 不在仓内（仓外 `E:/新worldbox项目调查/.secrets/gh_token.txt`）；无 `.log`/`.tmp`/>2MB 二进制入库；未发现需删除的明显垃圾。
- **`npm_config_cache=E:/npm-cache npm run verify-notes`**：3 段全部 `ok`（tree 27 notes / format 27 notes / archived 0），提交前跑一次。
- **`workspace/state/directives.csv`**（53 → **55 行** + 表头，6 列）：追加 **D54**（I-11 First-Minute Magic 裁决 `adopted_partial`：「先可玩、后魔法」；V0 必做 8 条纳入 V0 关闭包；DR-1 采改写措辞；DR-2 采 `fix/life-names` 权威名 + 命名文化随 UI 语言、否决 `default_name`；DR-3 单一相位 `display_phase` 派生 `world_clock`（偏移 0.30→07:12）；DR-4 升级 P0：`compose_frame` 同源、窗口==截图；V1 点光/事件卡/水面风摆/音效/完整生平/WGSL；驳回 R-1…R-12）与 **D55**（I-13 Auto-Balance 裁决 `adopted_partial`：「先修尺子/结构再调参」；V0 零 Rust/零模拟/不改 `content_hash`：`check_balance_static.mjs` + `balance_budget.json` + `baselines/balance_v0_0_1_static.json`（report_only，模拟项 pending）+ `tunables.json`（≤40 条，wired/locked）+ `content_candidates/` 约定 + `content/tools/README`；条件项 `balance_sweep.mjs`；V1 归 V1-P13/P14：先补数值通道，再 `wb_headless sweep` + Balance Gate 接入 `verify_v1 --lite` + Content Forge G1-a/G1-c + `PROVENANCE.ron`；驳回运行时自动平衡/在线遥测/RL/LLM 运行时生成/参数搜索掩盖结构 bug）。追加前确认末尾为 D53，无重复编号。
- **`workspace/state/ideas.json`**：I-11 status `exploring` → **`adopted_partial`**（+ `verdict`/`verdict_at=2026-12-21`/note D54）；I-13 status `exploring` → **`adopted_partial`**（+ `verdict`/`verdict_at=2026-12-21`/`debate`/note D55）；`reconciled_at=2026-12-24T03:55:00.000Z`；与 `IDEAS_REGISTRY.md`（并行子进程已写入两行 adopted_partial）一致 → `state.ideas_sync` 预期 mismatch=0。
- **`workspace/state/impl_tasks.csv`**（122 → **139 行** + 表头，9 列，CSV 往返逐字节稳定、无重复 id）：状态分布 `merged` 112 / `in_flight` 22 / `done` 2 / `done_pending_review` 1 / `in_review` 1 / `in_progress` 1。
  - 已合 → `merged` + merge hash + evidence（`git merge-base --is-ancestor <tip> main` 全部确认 IN_MAIN）：`fix-hardening-r3`（d69d02e→`7feebc8`+手修 2434e6c，tag impl-hardening-r3-v1）；`fix-perf-spike`（b8005e5→`94a9d82`+b6582b8，tag impl-perf-spike-v1）；`fix-life-births`（bd99430→`bc0caf3`）；`fix-life-names`（010f34b→`1627c4d`）；`fix-content-balance-v0`（ecfe7ae→`0292f58`）；`fix-t56-audit-fixes`（be2fa00→`2cf6963`）；`v0-T6b-powers`（67f4241→`6ce60fb`，branch feat/v0-T6b-powers-fix）；`v0-app-stack`（3c833cc→`7bdd596`）；`v0-app-three-r1`（9183484→7bdd596）；`v0-T8d-app-bridge`（5ef63fc→7bdd596）；`v0-app-three`（738d719→7bdd596）；`feat-cjk-font-render`（1a2396f→7bdd596）；`feat-daynight-tint`（fb74a48→7bdd596）；`feat-app-soak`（e958fb0→7bdd596）；`feat-app-menu-v0`（旧 tip 8450667→7bdd596；新 tip 585befb 不在 main）；`feat-shots-baseline-v0`（b8f2e08→7bdd596）；`feat-art-pack-swap`（2192325→`7564bc5`）；`v0-T7-port`（39bceea 经 feat/v0-T7-port-fix 移植 → `1011ab4`+`153c02d`，tag impl-v0-T7-port-fix-v1）；`feat-robustness-tests`（3079fc0 经 feat/robustness-port → `790bd4c`）；`i3-m5-custody-jobs-build`（35cec72 经 feat/i3-m5-custody-r2 → `1f0f62d`）；`v0-integ-t2-fix` note 更新（未合；4 条必改项由 fix/t2-audit-port 移植 → 0816a42）。
  - 新增行（17，含 wave6 两在飞行；其中 9 行 merged、8 行 in_flight）：`fix-t2-audit-port`（1f96360→`0816a42`）、`feat-v0-T7-port-fix`（fd5cbda→`153c02d`）、`feat-robustness-port`（ada5aad→`790bd4c`）、`feat-i3-m5-custody-r2`（2690308→`1f0f62d`）、`fix-verify-v0-fix`（e7391ce→`b1728a5`）、`feat-v0flow-port-2`（d656af6→`7da4d06`）、`feat-onboarding-port-2`（74dca6e→`7fad606`）、`feat-shots-rebaseline-2`（8ae3395→`d9c08d6`）、`fix-soak-perf-fix`（c878c8b→`13002b9`）——以上 9 行 merged；在飞 7 行：`feat-shots-rebaseline-4`（e76943c，未合 NOT_IN_MAIN，2026-12-24 11:48 重录 10 张 v0 截图）、`fix-soak-600`（@13002b9 worktree 有未提交 `wb_sim/src/session/tick.rs`）、`fix-bevy-playable-build`（@13002b9，2026-12-24 release 构建 wb_app_bevy.exe 6m29s）、`feat-balance-static-tools`（@7da4d06 无独有提交）、`feat-art-water-lod`（@7da4d06）、`feat-menu-hook`（@7fad606）、`feat-polish-no-proto`（@7fad606）。
  - tags 核对（peel）：impl-hardening-r3-v1→2434e6c、impl-perf-spike-v1→b6582b8、impl-content-balance-v0-v1→0292f58、impl-t56-audit-fixes-v1→2cf6963、impl-v0-app-stack-v1→7bdd596、impl-t2-audit-port-v1→0816a42、impl-v0-T7-port-fix-v1→153c02d、impl-art-pack-swap-v1→7564bc5、impl-life-births-v1→bc0caf3、impl-life-names-v1→1627c4d、impl-v0-T6b-powers-v1→6ce60fb、impl-robustness-port-v1→790bd4c、impl-i3-m5-custody-r2-v1→1f0f62d、impl-verify-v0-fix-v1→b1728a5、impl-v0flow-port-v1→7da4d06、impl-onboarding-port-v1→7fad606、impl-shots-rebaseline-v1→d9c08d6、impl-soak-perf-fix-v1→13002b9。
- **`workspace/state/queue.md`**：追加「2026-12-24 恢复进度」节（main `13002b9`；wave3 11 合 / wave4 4 合 / wave5 3 合含 hash/tag/测试数；`verify_v0` 实测 verify-rerun-3 @`7fad606` `--skip-cargo`：overall FAIL exit 1、**PASS 13 / FAIL 4 / SKIP 3**（FAIL：E.capture_compare 基线过期、F.app_soak 600 s p95 17.7354 ms、G.budget P99 128.87 ms、G.perf_regress 25 项回归；SKIP：A.fmt/clippy/test）；剩余缺口 7 条；`--no-merged main`=24 分支清单；已删分支；审校/巡检新增；IDEAS；状态文件）。
- **`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`**：追加 **§2.7 patrol E/F/G 线 r4 登记**（H-79：P1×11 `ARCH-20261221-51…61`，阻断级 51、53、60、61；H-80：P2×12；**P0=0 / P1=11 / P2=12 共 23 条**，编号 `ARCH-20261221-51…73`；开工 `7da4d06`、巡检中 main `7fad606`）；**r4 总计（A–G 三线）= P0=8 / P1=30 / P2=35 共 73 条**（A/B 3/7/9 + C/D 5/12/14 + E/F/G 0/11/12）；附 r4 后实测（verify-rerun-3、fix/soak-perf-fix 60 s PASS / 600 s FAIL）与 r5 复检要点。
- **纳入的新报告/文件（docs 已落盘待提交，state-steward 仅提交不复制）**：`synthesis/ops/merge-{hardening-r3,perf-spike,content-balance-v0,t56-audit-fixes,v0-app-stack,t2-audit-port,v0-T7-port-fix,art-pack-swap,life-births,life-names,v0-T6b-powers,robustness-port,i3-m5-custody-r2,verify-v0-fix,v0flow-port}-2026-12-21.md`、`merge-onboarding-port-2026-12-22.md`、`merge-shots-rebaseline-2026-12-22.md`、`merge-soak-perf-fix-2026-12-22.md`；`synthesis/qa/patrol-e-f-g-r4-2026-12-21{,-SUMMARY}.md`、`visual-review-v0-2026-12-21{,-SUMMARY}.md`、`verify-v0-rerun-2026-12-21.md` + 证据目录 `verify-v0-rerun-2026-12-21/`、`agent-notes/{patrol-r4-efg,verify-v0-rerun,visual-review-v0}/...`；`synthesis/ideas/I-11-first-minute-magic/{verdict.md,notes/implemented/architecture/...}`、`I-13-auto-balance/{debate.md,verdict.md,notes/...}`；`synthesis/ideas/IDEAS_REGISTRY.md`（并行子进程已写 I-11/I-13 adopted_partial 行）。
- **未新增 docs 副本的 tmp/recovery 报告（判断说明）**：`CUSTODY-r2.md` → 已有 `impl-review-i3-m5-custody-recheck-2026-12-21*.md` + `merge-i3-m5-custody-r2-2026-12-21.md`（§1 引用 P1-6/P2-15 修项），不重复；`ROBUSTNESS-port.md`、`T2-audit-port.md`、`T6b-fix.md`、`T56-audit-fixes.md`、`PERF-spike.md` → 各有 merge 报告 + `impl-review-perf-spike-2026-12-21*.md`/`impl-review-v0-T6b-powers*.md` 或 REVIEW-fixes-a/b，不重复；`VERIFY-rerun-6ce60fb.md` → 已有 `verify-v0-rerun-2026-12-21.md`；`VERIFY-v0-fix.md` → 已有 `merge-verify-v0-fix-2026-12-21.md`；`TRAIN-wave{1,2}.md` 为过程日志。**无独立 md 的实测**：`verify-rerun3`（仅 `verify-rerun3-out/` 51 MB 证据与 poll/build log）已在 queue §2026-12-24 与 ledger §2.7 记入 JSON 数字；`TRAIN-wave5.md`/`WAVE5-finalize.md` 已由 `merge-soak-perf-fix-2026-12-22.md` 覆盖。
- **`workspace/manifest.json`（已回滚到 HEAD）**：工作树版本（mtime 2026-12-21 06:30，updated_at `2026-12-20T22:30:11.904Z`）是 `build_manifest.mjs` 无 `--keep-status` 重生成的结果（43 项全部 pending_clone/pending_fetch、stats=null，较 HEAD 删 3961 行），与 43/43 researched 事实不符。处理：先备份到 `tmp/recovery/_manifest_worktree_backup_s5.json`，再 `git checkout -- workspace/manifest.json` 恢复 HEAD（43/43 researched），不把被清空的状态提交进历史；如需刷新请用 `build_manifest.mjs --keep-status`。
- **`synthesis/qa/VERIFY_ALL_STATUS.md`、`verify_all.log`、`verify_all_status.json`**：保留工作树既有改动（2026-12-21 06:50 的 `--fast` 跑稿，25 PASS/2 WARN/10 SKIP，WARN=`arch.layering` head 6ce60fb3c 与 `state.ideas_sync` mismatch=2 I-11/I-13）随本轮提交；提交前另一子进程在跑 `verify_all --fast` 或随后刷新属正常（待后续同步）。
- **`GAME_DEV_REQUIREMENTS.md` §7.1**：本轮**未改**（时间有限；G 线 `ARCH-20261221-67` 的「按 `7fad606` 重算」建议已记入 ledger §2.7 H-79，待 `game-dev-requirements` 子进程按逐行复核重排：UI-SCR 14→约 16（+14/26）、F 122→约 126–129、ART 注去「程序化图集未绑定」、PLY-06 去「待 T7」、NFR 注去「verify_v0 未接脚本」）。
- **提交与推送**：`git add -A` → commit `docs(state): 2026-12-24 sync — wave3/4/5 merges (T6b/T7/app-stack/robustness/custody/v0flow/onboarding/shots/soak), reviews, patrol r4 A-G, visual review, ideas D52-D55` + `Co-Authored-By: Claude Code <noreply@anthropic.com>` → `push_github.sh`（代理 127.0.0.1:7892；GH_TOKEN 由 `../.secrets/gh_token.txt` 注入进程 env，未打印/未落盘）→ `git ls-remote "https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-blue.git" refs/heads/main` 核对（见回执）。
- **wave6 补记（提交前，写时 20:34 后）**：会话中断后并行子进程继续推进，docs 写入最终提交前新增：`synthesis/ops/merge-bevy-playable-build-2026-12-24.md`、`synthesis/ops/merge-shots-rebaseline-v2-2026-12-24.md`；game main 由 `13002b9` → **`9839f4f`**（fix/bevy-playable-build，tag impl-bevy-playable-build-v1→9839f4f）→ **`42a2ca5`**（feat/shots-rebaseline-4，e76943c 重录 10 张 v0 基线 + README + Note，tag impl-shots-rebaseline-v2→42a2ca5；2648 passed/0/17）；`TRAIN-wave6.md` 记未合：`fix/soak-600 @a07f2ed`（临时探针 WIP）、`feat/content-balance-p1 @f6a657f`（待确认）；`--no-merged main` = 25。`impl_tasks.csv` 随提交前再更新为 **139 行**（feat-shots-rebaseline-4 / fix-bevy-playable-build → merged；fix-soak-600 tip a07f2ed；新增 feat-content-balance-p1）。
- **I-15 网页快照排除**：并行子进程新写 `synthesis/ideas/I-15-bevy-window-practice/web_refs/`（raw 9.3 MB、100+ HTML/JSON 第三方快照 + `web_refs/scripts/bing_search.py` 抓取脚本，mtime 11:57–12:03，无 exploration.md），按 .gitignore「第三方网页抓取快照不入 git」口径不纳入本次提交（已保留在工作树，未删除；`.git/info/exclude` 追加本地排除行以免误提交，建议后续将该创意 raw 快照移出 docs 仓/移入顶层 web_refs）。
- **CSV 修复追补（提交后 20:4x 发现并修复）**：首次回填脚本对行对象用 `Object.assign` 误写到数组命名属性（未落到列索引），导致第 1 次提交 `6a97f05` 中 wave3/4/5 既有行的 status/commit/merge_commit/evidence/notes 未生效（新增 16 行已生效）。追补提交改按列索引写入（status=4/commit=5/merge_commit=6/evidence=7/notes=8，共 114 字段），`impl_tasks.csv` 现状：139 行 + 表头，**merged 112 / in_flight 22 / done 2 / done_pending_review 1 / in_review 1 / in_progress 1**；并同步修正 queue/本日志计数文字。脚本备份 `tmp/recovery/_fix_impl_tasks_s5.cjs`。
- **异常/待确认**：
  - 会话于 2026-12-24 11:5x 中断一次（上一进程被停止），本次续派后完成剩余回填与提交；写时快照 game main 仍 `13002b9`（`feat/shots-rebaseline-4 @e76943c` 未合、`fix/soak-600` worktree 有未提交改动、`bevy-playable` 刚完成 release 构建）。
  - `verify-rerun-3` 详版 md 报告未在 `tmp/recovery/` 落盘（仅 JSON 证据）；`verify_all --fast` 重跑未在本轮执行（避免与并行子进程冲突）。
  - 并行子进程仍在写入 docs 仓（`merge-soak-perf-fix-2026-12-22.md` 于 11:49 落盘，已纳入 `git add -A`）。
