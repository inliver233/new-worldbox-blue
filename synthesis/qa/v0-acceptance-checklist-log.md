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
