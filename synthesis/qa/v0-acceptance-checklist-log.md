# v0-acceptance-checklist 任务日志

| 项 | 内容 |
|---|---|
| 日期 | 2026-12-18 |
| 任务 | `v0-acceptance-checklist`（QA/验收规划子进程）：V0-P01…P18 验收矩阵、FHE-T01…T20 子集映射、执行手册、Iter DoD 检查表、待补验收自动化 |
| 写出文件（仅新文件 + INBOX 1 条） | `synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`（初稿 381 行 / 11,104 汉字；终稿 v1.1 389 行 / 77,409 字符 / **11,813 汉字**）、`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST-SUMMARY.md`、`synthesis/qa/v0-acceptance-checklist-log.md`；`synthesis/blueprint/INBOX.md` 追加 1 条 |
| 未修改（只读） | `game/` 与 `game-worktrees/`（只读 `git log/branch/worktree/status` 与源码/报告文件）、`V0_PLAYABLE_SLICE.md`、`FHE_ONBOARDING_SPEC.md`、`GAME_DEV_REQUIREMENTS.md`、`MVP_SCOPE_TRIAGE.md`、`AGILE_PLAY_PROTOCOL.md`、`queue.md` 等 |
| 未运行声明 | 未运行任何 cargo/verify_v0/wb_headless/wb_app/soak；测试数字引自已落盘合并报告/审校报告/脚本报告；未访问 `repos/` |

## 观测快照

- `game` main HEAD = `1f5be7e`（`ci: fix dependency-gate … + patrol-E quick fixes`）；first-parent 近期：`1f5be7e` ← `53b5d43`（merge arch-sim-composition-root）← `3d59423`（merge v0-slice-scenarios）← `6e43b77`（merge m1-gen-spinup-preview）← `8b3d26e`（merge i5-atlas）← `b574f0c`（i3-wbnet）← `46f4fda`（content-batch2/i6-content）← `096e541`（i6-wx）。
- `git branch --no-merged main` = 25；worktree 快照（head/脏文件数）：
  - `v0-01-wbapi-contracts @ b205c9e`（dirty 302，fixing）；`v0-03-save-roundtrip @ e5d3b1e`（干净，queued）；`v0-04-content-bundle @ 0ff9303`（dirty 12）；`v0-05-session-bootstrap @ 4a61c4c`（fixing）；`v0-06-fauna-behavior @ 45d87ab`（干净，queued）；`v0-14-input-script @ 6257bd1`；`v0-16-verify-scaffold @ e1e2367`；`v0-17-chronicle-feed @ 78de5c3`；`v0-18-soak-longrun @ 5c7db0e`；`v0-12-hud-panels @ e41b7fb`（dirty 8）；`v0-10b-assets-bind @ 44060fb`；`i5-first-screen @ e41b7fb`；`i6-powers-handlers @ 3f8fc36`（fixing）；`i6-realdriver @ 06f570d`（in_review）；`i6-real-assets-a1 @ 9061d24`（in_flight；`-extra @ 01f73cb`）；`i0-verify-entry @ a4889f6`；`i6-perf-regress @ 036b4bd`；`i6-audio-kira @ 88c5648`（dirty 337）；`fix/arch-passgrid-cell-fix @ f9c6a06`。
- main 事实核对：`wb_api/src` 无 `session.rs`/`chronicle.rs`/`save.rs`；`EntityView` 仅 `{id,kind,pos,hp_q,flags}`；`wb_sim/src/session/` 有 `host/mod/save/systems/tick/view_source`、无 `bootstrap.rs`；`wb_headless` CLI 支持 `--driver toy|sim|real`/`--dual`/`--scenario-file`/`gen-progress`，无 `--save/--load`、`longrun`；`wb_headless::sim_save` + `tests/sim_driver.rs` 6 测试；`wb_app` 仍 `DemoWorld`、无 bevy_ui/bevy_text；`scripts/` 仅 `check_deps_gate.sh`/`check_unsafe_scan.sh`；`tests/screenshots/` 仅 `i5_wbrender.png`；`assets/` 不存在；`content/` 101 物种/52 神力/26 生境在 main。
- 关键发现：legacy `wb_headless scenario` runner 对 `requires_driver`/`requires` 断言记 `fail("pending_requirements")`（`runner.rs:240-256`）；`RealDriver` 把 `Bootstrap`/`SetSpeed`/`Save`/`Load` 记为 `CommandIgnored` → `v0_slice --driver real` 在 main 上不能过真实门槛断言；`verify_v0`（worktree `e1e2367`）在 `3d59423` 基线实测 A 阶段 3 PASS / B–G 15 PENDING / exit 0 / `complete=false`（1664 passed/0/10），且其 `C.save_resume_hash` 期望 `--save/--load` flag 与现行场景命令口径需校准。
- 总账口径噪音：`GAME_DEV_REQUIREMENTS.md` §0 写「`v0-05` 会话 bootstrap（1f5be7e 若为 4a61c4c）」与「未合 24」有误——main 无 `bootstrap.rs`，V0-05 未合；未合实为 25（多 `v0-10b`）。

## 交付计数

| 项 | 数量 | 明细 |
|---|---:|---|
| V0-P 矩阵条目 | 18 | P01…P18；状态：已满足 0 / 部分 8（P03、P04、P06、P08、P10、P11、P16、P17）/ 未满足 7（P01、P02、P05、P07、P09、P13、P18）/ 未运行 3（P12、P14、P15） |
| 出口判据 | 4 | DA-06（部分）、artqa（未满足）、可玩审校（未运行）、U39 巡检 P0/P1 关闭（未运行）；另附 M9 出口 11 条对照 |
| FHE-T 映射 | 20 | M9 必测 13（T01/02/03/04/05/07/08/09/10/11/12/15/16）；`[V1]` 7（T06/13/14/17/18/19/20）；全 `[未运行]` |
| 执行手册步骤 | 6 | 当前 main 基线 → verify_v0 全量 → v0_slice 真驱（双跑/首分钟）→ soak/longrun → 截图/artqa → 人工 FHE/审校/巡检关闭；含 15 项 verify_v0 PENDING→PASS 解除表 |
| Iter DoD 检查表 | 6 | Iter-0/0b、Iter-1…Iter-5（进入条件/出口检查项/证据/负责人/当前差距）+ 每 wave 通用检查 |
| 待补自动化 | 22 | P0 7（A-01…A-07）、P1 9（B-01…B-09）、P2 6（C-01…C-06） |

## Top 3 缺证据项（写回执）

1. `v0_slice --driver real` 真驱全量（`RealDriver` 映射 `Bootstrap`/`Save`/`Load`、扩展断言求值）+ 1024² save@120→load→240 DA-06 与 ≤8 MiB 真实地形。
2. `wb_app --screenshot-script v0` 全流程 + `tests/screenshots/v0/` ≥8 张基线截图 + `i6-real-assets-a1 9061d24`/artqa 合入与美术审校。
3. `wb_app --soak 600 --metrics` 真实 1024² FPS/单步 P95/RSS 实测（或登记差距与降级裁决），并合入 `i6-perf-regress 036b4bd` 阈值。

## 收尾并发观测（v1.1 追加，2026-12-18）

- main 在写作期间继续推进：`b0eeaf6`（2026-12-17 23:58，merge V0-01 契约增量：`wb_api/src/{session,chronicle,save,content,sim}.rs`、`EntityExtView`、`TickClock`、`GameSession`/`ChronicleView`/`SaveCodec`/`ContentSource`；`EntityView` 保留 5 字段 + `entity_ext` 默认方法）；未合分支 28 个；main 树仍无 `wb_sim/src/session/bootstrap.rs`、`wb_app` 仍 13 处 `DemoWorld`、`assets/` 无、`scripts/` 仅 2 个门禁脚本、`tests/screenshots/` 仅 `i5_wbrender.png`。据 `synthesis/ops/merge-v0-01-wbapi-contracts-2026-12-18.md`：`b0eeaf6` 合并后 fmt exit 0 / clippy exit 0 / `cargo test --workspace --locked` 1725 passed / 0 failed / 12 ignored（58 binaries；本任务未复跑）；`96a9a4a` 为本地试合 i6-powers 编译失败后 `git reset --hard 1f5be7e` 撤回（未推送）。
- `synthesis/qa/patrol-e-tests-gates-r2.md`（并发落盘）：`1f5be7e` 实测 1701 passed / 0 failed / 12 ignored；CI deps 本地修好（在线 run 未验）；P0-E2 部分补（`v0_scenarios` 12、`gen_golden` 2+1 ignored、`session_root` 21、`sim_driver` 6；仍缺 CLI `replay/validate-content/gen/longrun/fault`、bench ToyDriver、perf harness 未合）；P0-E3 仍 OPEN；新 P0-R2-1：`96a9a4a`（merge i6-powers-handlers）编译失败（`host.rs:1126` 等 6 errors）——`merge-v0-01` 报告确认 `96a9a4a` 已 reset 未推送、当前 main 树无 `wb_sim/src/powers/`；`PowerHandler` 最终口径 = `b0eeaf6` 只读 `preview`+`resolve` + `wb_sim::PowerHost::apply_power`/`PowerRuntime`，`i6-powers-fix` 按此适配后再合；P1-R2-1 D44 未同步 `check_deps_gate.sh`/`check_layering.mjs`/`verify.config.json`；P1-R2-2 `i0-verify-entry` 未重定基；P1-R2-3 perf harness 未合；P1-R2-4 真实内核 1T vs 8T/CI L2 缺；P1-R2-5 `cargo doc -D warnings` 失败（`wb_core/src/sys.rs:211`）；P1-R2-6 合并门禁制度未闭环；`verify_v0.mjs` 为 worktree staged 未提交（3,239 行 + 自测 727 行）。
- `synthesis/qa/artqa-real-assets-r1.md`（并发落盘）：独立脚本 `prototype/artqa-pipeline/tools/artqa/check_real_assets.mjs` 84 项 PASS 49 / FAIL 17 / WARN 12 / NOT_RUN 3 / INFO 3；结论有条件接受 A1 MVP、不可标 V0-13 达标/ART 全绿、V0-13 不通过(Partial)；视觉综合 6.9/10；关键 FAIL：gutter 1,763 GutterTooSmall、101 物种仅 15 覆盖/person 无图、图标 16×16 非 32×32/缺 88 占位、T0 帧数 13/种、双网格 390/581、6 页 >4、利用率 <75%、无 fx/天气/法线、`wb_app` 仍 `default_atlas()`；`i6-fonts-ui-assets @ b484d9e` 39 个 32×32 `ui_icon_*` 与 art 图标语义重叠待收口。
- 已更新正文：头注快照、§0 #2、V0-P07/P08/P09/P10 行、artqa 行、§6.3、变更记录 v1.1。终稿字数：11,813 汉字 / 77,409 字符 / 389 行；表格列一致性复检 0 错位。

## 验证

- 中文字数：终稿 11,813（初稿 11,104；≥3,500 要求；脚本统计 `[\u4e00-\u9fff]`）；行数 389；表格列数一致性检查通过（脚本扫描无 pipe 错位）。
- 产物路径：`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`、`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST-SUMMARY.md`、`synthesis/qa/v0-acceptance-checklist-log.md`；`synthesis/blueprint/INBOX.md` 追加 1 条。


---

# r2 刷新日志（task `v0-acceptance-checklist-r2`，2026-12-18）

| 项 | 内容 |
|---|---|
| 日期 | 2026-12-18 |
| 任务 | `v0-acceptance-checklist-r2`：刷新 V0-P01…P18 状态逐条 + 证据、FHE-T 子集、DA-06/artqa/可玩审校/U39 四项出口判据、M9 出口 11 条、§3 命令/解除表、§4 Iter 当前差距、§5 状态表、§6 证据索引；新增「最接近 PASS 5 条 / 仍缺证据 5 条」 |
| 写出文件（仅 3 个） | `synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`（r2：428 行 / 13,984 汉字 / 95k+ 字符）、`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST-SUMMARY.md`、`synthesis/qa/v0-acceptance-checklist-log.md`（本追加） |
| 未修改（只读） | `game/`、`game-worktrees/`（只读 `git log/status/branch/ls` 与源码/报告/截图尺寸）；`V0_INTEGRATION_WIRING_PLAN.md`、`V0_PLAYABLE_SLICE.md`、`GAME_DEV_REQUIREMENTS.md`、`patrol-g-requirements-r2.md`、各审校/合并报告；未追加 INBOX（遵守「只改这三个文件」） |
| 未运行声明 | 未运行任何 cargo/verify_v0/wb_headless/wb_app/soak；测试数字引自已落盘合并报告/审校报告；未访问 `repos/` |

## 观测快照

- `game` main HEAD = **`9933317`**（`merge(fix): patrol d r2`，2026-12-18 03:43:49 +0800；工作树干净）；期间从 `4f5525d`（merge arch P0 passgrid，合并报告：2203 passed / 0 failed / 16 ignored，74 bins；fmt/clippy/deps/unsafe/doc exit 0）推进；`git branch --no-merged main` = **19**。初版快照为 `1f5be7e`（后观测 `b0eeaf6`）。
- 收尾观测（04:16）：main 再推进至 `f67303a`（merge chore hardening S batch 1，非 V0 变更）；本清单数字与状态以 03:45 观测 `9933317` 只读核查为准。
- 已合关键分支：V0-01 `b0eeaf6`、V0-05 `5d1bc45`、V0-17 `b26aa54`/`dbcdf0e`(v2)、i5-first-screen `a074593`、V0-03 `4cf6d20`、V0-04 `860ef8f`、content-lang `782161b`、V0-16b `bff651d`、V0-18 `cf199bf`、V0-06 `3474e3c`、powers `b4563fb`、real-assets `f90f873` + extra `7241d83`、fonts/ui `767dedc`、wbnet-hashcadence `6e26b9f`、types-unify `44de2d6`、perf `8ac356d`、content-alignment `b364a6e`、patrol-e-r2 `6362339`、T1 seg `cc376d6`、simroot-p1-fix `49924ed`、V0-12 `112b557`、passgrid `78c5320`/`4f5525d`、patrol-d-r2 `9933317`。
- 未合关键：`feat/v0-08-slice-run @ c9acc18`（`real_scenario.rs`；v0_slice 15 PASS/0 FAIL/4 PENDING exit 0、first-minute 11/0/2、save 4,829,437 B=4.61 MiB、DA-06 `world_hash` 逐字节一致 `25b52696…c1fb45`）、`feat/v0-10b-assets-bind @ 99c987f`、`feat/v0-14-input-script @ 6257bd1`、`feat/i6-perf-regress @ 036b4bd`、`feat/i6-audio-kira`（worktree `3510428`）、`feat/v0-T2…T7`、`feat/i6-realdriver`、`feat/i6-baseline`、`feat/i6-eco` 等。
- main 事实核对：`crates/wb_sim/src/session/ports.rs` 存在（`GameSession`/`SessionSaveSource`/`SimSessionDriver` for `SimSession`）；`session/bootstrap.rs`、`fauna/`、`chronicle/`、`powers/`、`wx/` 存在；`wb_sim` 内无 `PowerSystem`/FaunaSystem 默认注册（测试手动 `register_system`）；`wb_headless/src/` 无 `real_scenario.rs`；`wb_headless/scenarios/{v0_slice,first-minute}.ron` 存在；`scripts/` 含 `verify_v0.mjs`/`verify_v0.test.mjs`/`soak.mjs`/`verify.mjs`/`check_deps_gate.sh`/`check_unsafe_scan.sh`；`tests/screenshots/` 17 PNG（01..10 + v0_12_01..07，1280×720）+ 2 metrics；`tests/screenshots/v0/` 仅 README；`assets/{art,fonts,ui}`、`tools/{art,ui_assets}` 存在；`docs/benchmarks/` 仅 `longrun_thresholds.json`；`wb_app` 默认 `bevy_view`、仍 `FirstAtlas` 程序化图集、`font.rs::draw_text` 仅 5×7 ASCII（中文不可渲染）、主菜单 NEW WORLD/CONTINUE/SETTINGS/QUIT（无读取，SETTINGS COMING SOON）、无 `--screenshot-script`/`--soak`/`--audio-null`。
- 证据摘要：`V0_16B_VERIFY_V0_UPGRADE_REPORT.md`（b26aa54：exit 0、`overall=PASS_WITH_WARNINGS`、`complete=false`、C.dual_run PASS `0x18ff0cf68e8b1feb`、B–G PENDING）；`merge-perf-sim-tick-spike`（512²/2000t PASS p95 0.0311/p99 0.9330，gate_eligible=true）；`sim-tick-spike-investigation`（3 次中位：512² p99 58.36→0.937 ms、1024² p99 230.21→0.9457 ms；soak --quick PASS p99 0.96）；`impl-review-simroot-e-r2`（A 7.5/P1×3→r2 全闭；B 7.8；最终 2006/0/15-16）；`impl-review-v0-12-hud-panels`（Cond 7.5→fix 可合并；7 图双跑逐字节一致；240t 39 条编年史）；`merge-v0-12`（2199/0/16）、`merge-passgrid`（2203/0/16）；`impl-review-v0-10b-assets-bind`（Cond 7.6→fix `99c987f` 可合并）；`impl-review-i6-real-assets-a1-extra`（8.5/P0=0/P1×2，独立复验 0 FAIL/0 WARN）；`impl-review-i6-fonts-ui-assets`（8.5/P0=0/P1×2）；`impl-review-v0-03-04-17`、`impl-review-v0-06-18`、`impl-review-v0-01`、`impl-review-i6-powers-handlers`、`impl-review-i5-first-screen`；`patrol-g-requirements-r2`（r3 未出）；`artqa-real-assets-r1`（PASS 49/FAIL 17/WARN 12，V0-13 Partial，视觉 6.9/10）。

## 交付计数（r2）

| 项 | 数量/状态 | 明细 |
|---|---|---|
| V0-P 矩阵条目 | 18 | 已满足 0 / 部分 18（P01–P18）/ 未满足 0 / 未运行 0；初版 0/8/7/3 |
| 出口判据 | 4 | DA-06 部分（接近）、artqa 部分（V0-13 未通过）、可玩审校 未运行、U39 巡检 P0/P1 关闭 未运行；附 M9 出口 11 条刷新 |
| FHE-T 映射 | 20 | M9 必测 13 正式均 `[未运行]`（多数有部分自动证据）；`[V1]` 7 不变 |
| 最接近 PASS 5 条 | 5 | P04、P13、P16、P09、P10 |
| 仍缺证据 5 条 | 5 | P05、P08、P17、P18、P03 |
| 新合入证据 | 清单 | v0_slice 15/4（分支 c9acc18）、verify_v0 C.dual_run PASS（b26aa54）、perf p99 0.9457 ms@1024²、17 张 flat 截图、V0-03/04/05/06/12/17/18 + powers + real-assets + fonts 合并报告 |

## 变更要点

- 头注/§0 全量重写（r2 快照、合并清单、分支边界、17 张截图、真实资产/字体入 main 但未接 app、中文不可渲染、app 自有会话栈）。
- §1 矩阵 18 行逐条更新（状态全部「部分」+ 新证据/阻塞/路径），统计行更新；§1.1 四项判据更新；§1.2 M9 出口 11 条刷新。
- §2.1 当前状态与 §2.2 FHE-T 20 行状态列刷新；§3.1 基线命令换 main 9933317 并加入 session_root/behaviors/chronicle_feed/bootstrap/powers/session_roundtrip/sim_driver/session_codec_roundtrip/wb_app/longrun/verify_v0；§3.2 删旧实跑注（21→29 自测、b26aa54 实跑说明、real_scenario 未合警示）；§3.3 解除条件表按 r2 重写；§4 各 Iter「当前差距」与 4.1 当前状态/4.2 进入条件更新；§5 简介更新 + 新增 §5.0 状态表 + 优先级结论更新；§6.1/6.2/6.3 全量刷新；变更记录加 v2.0。
- 表格列一致性脚本复检：0 错位；终稿 428 行 / 13,984 汉字。
