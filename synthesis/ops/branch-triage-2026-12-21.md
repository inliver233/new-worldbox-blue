# 旧分支处置评估（branch-triage，2026-12-21）

> 只读评估产物（子进程 branch-triage）｜2026-12-21｜未做任何 git 写操作。
> 快照：game `main` = **`785dd4d`**（`merge(app): default features empty; bevy_view opt-in (D49)`，其前 `9dc0e00` observatory P0、`f67303a` hardening-s-batch-1、`9933317` patrol-d-r2、`ed70654`）。
> `git branch --no-merged main` = **29**：本轮新建/在飞 6 条已排除（`feat/v0-integ-t2`、`feat/v0-integ-t56`、`feat/v0-T7-port`、`feat/v0-T7-real-scenario`、`feat/v0-T8d-app-bridge`、`feat/app-soak`；另 `feat/v0-integ-t34` 已指 `f67303a` 在 main 内、`feat/v0-T6b-powers`/`feat/cjk-*`/`feat/daynight-*`/`feat/shots-*`/`fix/*` 为 0 提交或空/新派）。**本报告逐条评估 23 条** = 2026-12-18 遗留非 V0 收尾 13 条 + 旧 V0 收尾 9 条（v0-08/10b/14/16 + T2/T3/T4/T5/T6a）+ 在飞 V0 主线 `feat/v0-app-three` 1 条。
> 依据：`synthesis/qa/impl-review-*-SUMMARY.md`、`hardening-s-batch{2,3}-log.md`、`artqa-v0-r2-2026-12-21-SUMMARY.md`、`ops/v0-closure-plan-2026-12-21.md`；`git log main --grep`、`git ls-tree main`、`git diff` 实测。

## 0. 计数与总览

- **A 直接合入 3**｜**B 需修后合 7**｜**C 仅 cherry-pick 0**｜**D 废弃/归档 12**｜在飞保留 1（`feat/v0-app-three`）。
- 非 V0 收尾 13 条：A=3（content-registry-addendum、i3-m5-custody、i6-art-polish-r2）、B=5（hardening-s-batch-2/3、arch-ai-dsl-unify、i6-audio-kira、i6-audio-assets-mvp）、D=5（i0-verify-entry、i6-baseline、i6-realdriver、i6-perf-regress→B、i6-headless-validate-content→B）；精确计：A=3、B=7（含 perf-regress、headless-validate-content 两条 V0 支撑）、D=3（i0-verify-entry、i6-baseline、i6-realdriver）。
- 旧 V0 收尾 9 条全部 **D**（均已被取代/已合/并入 integ 分支）。

## 1. 逐分支评估（非 V0 收尾 13 条）

| 分支 | tip | ahead/behind | 改动摘要（merge-base..tip） | 相关审校/日志 | 重复/取代核实 | 处置 |
|---|---|---|---|---|---|---|
| chore/hardening-s-batch-2 | f8c8c7d | 1/106 | 28 文件 +404/−157（HB-045/046/047/003/012/016/079/060；wb_path::Cell::try_at、elem/step invariant_write、TimeConsts、wb_api 显式 re-export、tests/common） | `qa/hardening-s-batch-2-log.md`（无独立 impl-review；门禁 PASS 1796 passed） | 未合。main 仍无 `Cell::try_at`、无 `invariant_write`、无 `tests/common/mod.rs`、report.rs 仍有 `unix_millis_now`；HB-003 仅 phase.rs 在基线已有。与 main 重叠 17 文件（batch-1 已合 f67303a 后需 rebase） | **B**：rebase 解重叠（保 batch-1 与 D44/D49 改动）+ 复跑 fmt/clippy/test + 逐条核对 HB 状态；建议补独立审校 |
| chore/hardening-s-batch-3 | 49ac7d8 | 1/9 | 32 文件 +781/−18（HB-014b/023/017/021/028 回归/018；13 crate README、docs/GEOMETRY_TYPES.md、wb_mod deps 图、scripts/check_doc_refs.mjs） | `qa/hardening-s-batch-3-log.md`（自记测试 9 失败为 9933317 基线回归，main ed70654 已修） | 未合。main 无 crate README（0 个）、无 GEOMETRY_TYPES.md、无 check_doc_refs.mjs；`NewWorldOnly` 在 9933317 已有（HB-023 部分已覆盖，分支另加 DataPack deps/ModsSection 重导出）；仅 2 文件重叠（wb_app/src/main.rs、docs/DECISIONS.md） | **B**：rebase（低冲突）+ 复跑全门禁（9 基线失败应已消）+ 独立审校；HB-028 allow reason 复核 main 当前 `main.rs:377/935` 仍缺 reason |
| feat/arch-ai-dsl-unify | 66ef19a | 1/106 | 10 文件 +2270/−668（ai 改名 10 项 + ai/wb_rules.rs 975 行 + tests/ai_dsl_unify.rs） | `qa/impl-review-arch-ai-dsl-unify-SUMMARY.md`（6.8/10，P0×1 P1×3，有条件通过，**不可按现状合**） | 未合。main `c451788` 已把 `wb_data::Q12` 改 `ContentQ12` → 分支 30 个编译错误（wb_rules.rs `.0`→`.to_bits()`，测试 `Q12::from_bits`）；2 冲突文件（ai/mod.rs、lib.rs）；main 新增 MAX_THINK_PERIOD 需保留 | **B**：rebase 解 2 冲突 + 适配 Q12（P0-1）+ 修 P1×3；V1 排期（不挡 V0） |
| feat/content-registry-addendum | 13b9df9 | 2/8 | 20 文件 +628/−69（content/{registry,jobs,buildings,creatures bat/locust/mammoth,rules/10_predation,lang,manifest}.ron + 作者/校验脚本 + 3 测试 + 报告） | `qa/impl-review-content-registry-addendum-SUMMARY.md`（7.5/10，P0×2 P1×1；tip 13b9df9 已修 P0×2/P1×1） | 未合。与 main **0 文件重叠**；main `content_bundle.rs:184/188` 仍硬编码 12/12，分支为 20/13；main 未含 addendum 数据；`content_hash_world` 为生成期哈希不依赖 content 目录（不破 full_stack 金值） | **A**：直接 rebase/合入；合后复跑 `check_content`、`content_pack`、`content_bundle`、`content_alignment`、`lang_pack`；注意更新 content_bundle 计数（12→20/13） |
| feat/i0-verify-entry | a4889f6 | 1/164 | 7 文件 +1747/−229（scripts/verify.{mjs,ps1,sh}、verify.config.json、ci.yml、README、I0 报告） | `ops/merge-fix-patrol-e-ci-2026-12-17.md`、`blueprint/GAME_DEV_REQUIREMENTS.md` T-next-01 | **已被 main 吸收**：main `scripts/verify.mjs` 由 `1f7891b` 引入并经 `9bb4dd6`/`cbcc580`/`201ecf5` 演进（比分支多 240 行：D44 deps、heavy/timeout、no-default-features、bench --bin）；ci.yml 10+ 阶段（含 stage-03 validate-content auto-SKIP）；verify.ps1/sh/config.json 均已在 main。仅 docs/I0_VERIFY_ENTRY_REPORT.md 未入 main | **D**：归档；无需 cherry-pick（如需留档可只拣报告，不建议） |
| feat/i3-m5-custody-jobs-build | 35cec72 | 3/8 | 21 文件 +12270/−1（wb_sim::custody 9 模块 works.rs 1121 行等 + 报告） | `qa/impl-review-i3-m5-custody-SUMMARY.md`（7.6/10，P0×0 P1×5；**35cec72 已修 P1×5**） | 未合。仅 1 文件重叠（wb_sim/src/lib.rs）；审校结论「可合入 main 作为独立模块（V1 属性），接线可延后」 | **A**：rebase 解 lib.rs 单冲突（追加 `pub mod custody;` + re-export，保留 observatory 模块）+ 重跑 fmt/clippy/workspace test；V1 模块不接 SimSession |
| feat/i6-art-polish-r2 | 099a732 | 1/9 | 30 文件 +9384/−6097（assets/art atlas/icons/terrain/manifest/preview、tools/art 生成器/校验器、报告） | `qa/artqa-v0-r2-2026-12-21-SUMMARY.md`（P1①「合 feat/i6-art-polish-r2」，净改进 7.0→7.6、零冲突、13 组 0/0；无独立 impl-review） | 未合。与 main **0 文件重叠**；main assets/art 为 A1x 旧版 | **A**：直接合入（artqa 已实测零冲突）；合入须在 `feat/v0-app-three` 合入/重录 `01..10` 截图之前；注意 `asset_version` 未升、SOURCES sha 口径 P2 留 V1 |
| feat/i6-audio-assets-mvp | 5551636 | 1/9 | 275 文件 +10010/−0（assets/audio 16 music/10 stinger/6 layer/238 sfx WAV + manifest.json + LICENSE + tools/audio 生成/校验器 + 报告） | 无 impl-review（仅 `blueprint/HARDENING_BACKLOG.md` HB-100 引用）；非 V0 | 未合。main `assets/` 仅 art/fonts/ui，无 audio；0 重叠 | **B**：无审校 + 二进制体量（需查体量/许可/生成可复现）；V1 排期，审校通过后合（不挡 V0） |
| feat/i6-audio-kira | 3510428 | 2/122 | 21 文件 +4491/−34（AudioBackend trait + Null + kira 后端 feature-gated、--audio-null、Cargo.lock +33 条目、许可披露） | `qa/impl-review-i6-audio-kira-SUMMARY.md`（8.3/10，P0×0 P1×3 已修；P2×13） | 未合。main 已有 `wb_app/src/audio/mod.rs`、`wb_render/src/audio/mod.rs`；9 文件重叠（Cargo.lock、Cargo.toml、wb_app/Cargo.toml、lib.rs、main.rs、audio/mod.rs、DEV_STANDARDS、TOOLCHAIN_COMPLIANCE） | **B**：rebase 解冲突（Cargo.lock 重锁、main.rs/audio 并集）+ 复跑门禁与 deps 门禁；V1 音频，V0 后合 |
| feat/i6-baseline | ba33787 | 1/222 | 5 文件 +2689/−0（仅 docs：BASELINE_METRICS.md/README、baseline_2026-12-17.json、test debug/release 日志） | 无审校（`GAME_DEV_REQUIREMENTS.md:972` 未审） | 仅 docs 快照，基于 12-17 基线（main 已前进 222 提交，测试数/性能均过时）；被 `feat/i6-perf-regress` 的 thresholds.json 取代 | **D**：归档（不合并过时数字） |
| feat/i6-headless-validate-content | f0ad109 | 1/92 | 6 文件 +1908/−7（wb_headless/src/validate_content.rs 1056 行、tests/validate_content.rs 511 行、cli/lib 接线、报告） | 无独立 impl-review（`impl-review-i4-wbheadless.md:70` 列为范围延后）；`v0-closure-plan` N07 需要 | 未合。main 无 validate_content.rs；`git grep validate-content main -- cli.rs lib.rs` 无命中；CI stage-03 现为「auto-SKIP until wb_headless implements it」；2 文件重叠（cli.rs、lib.rs） | **B**：先独立审校（无审校记录）+ rebase 解 cli/lib 冲突 + `cargo run -p wb_headless -- validate-content --dir content --json` exit 0；V0 N07 优先 |
| feat/i6-perf-regress | 036b4bd | 3/158 | 3 文件 +2956/−0（crates/wb_headless/tests/perf_regression.rs、docs/benchmarks/thresholds.json、报告） | `qa/impl-review-i6-perf-regress-SUMMARY.md`（有条件通过，P0×0 P1×4：噪声模式仍 panic、未设 CARGO_TARGET_DIR 路径含 `..` 被拒、D-10 口径、报告版本号；「修复 P1-1~P1-4 后建议合并」） | 未合。main 无 perf_regression.rs、无 thresholds.json；0 文件重叠 | **B**：修 P1×4（均小改）+ rebase + release 复跑；`v0-closure-plan` N06/N11 依赖 thresholds.json，V0 优先 |
| feat/i6-realdriver | 06f570d | 4/138 | 19 文件 +4823/−69（wb_headless real_driver.rs 等 + 报告） | `qa/impl-review-i6-realdriver-SUMMARY.md`（8.3/10，P1×3） | **已被取代**：main `crates/wb_headless/src/real_driver.rs` 来自 simroot 线（`050fb27`→`49924ed`），与分支差异 1546+/379−，且 `feat/v0-T7-port`（dc9c27e）已在 main 版上再 +1512 行；分支提交非 main/T7 祖先 | **D**：归档（由 T7-port 承接） |

## 2. 逐分支评估（旧 V0 收尾 9 条 + 在飞 1 条）

| 分支 | tip | ahead/behind | 改动摘要 | 审校/日志 | 取代核实 | 处置 |
|---|---|---|---|---|---|---|
| feat/v0-08-slice-run | c9acc18 | 1/124 | 9 文件 +2432/−72（real_scenario.rs、tests/real_scenario.rs、v0_scenarios.rs +2、报告） | `qa/impl-review-v0-08-slice-run-SUMMARY.md`（7.8/10，「作为 T7 蓝本/原型，不可按现状直接合」） | main 已有 `tests/v0_scenarios.rs`（`6016367`）；T7-port 的 real_scenario.rs 为其演进版（差 103 行，删除旧 tests/real_scenario.rs 404 行） | **D**：归档（T7-port 蓝本） |
| feat/v0-10b-assets-bind | 99c987f | 6/83 | 81 文件 +226125/−143（wb_app 资产绑定 assets.rs、PNG 解码、截图） | `qa/impl-review-v0-10b-assets-bind-SUMMARY.md`（7.6/10，有条件通过） | **已被 `feat/v0-app-three` 包含**：99c987f 是 738d719 的祖先（合并提交含 99c987f 及 7 个提交） | **D**：勿单独合；以 v0-app-three 为准 |
| feat/v0-14-input-script | 6257bd1 | 2/151 | 33 文件 +10106/−145（InputBackend/Scripted/Null、InputRouter/InputMap、--screenshot-script、报告） | `qa/impl-review-v0-14-input-script-SUMMARY.md`（7.8/10，拆包 cherry-pick） | **已被 `feat/v0-app-three` 吸收**：6257bd1 非 738d719 祖先，但 input/*、session/script/*、tests/input_script.rs 已在 738d719（squash/合并后仅差 157+/48−） | **D**：勿单独合；以 v0-app-three 为准 |
| feat/v0-16-verify-scaffold | e1e2367 | 1/126 | 7 文件 +4490/−0（scripts/verify_v0.mjs、test、README） | main `bff651d` merge 记录、`docs/V0_16B_VERIFY_V0_UPGRADE_REPORT.md` | **已合入 main**：`4a78e74`（同名 scaffold）+ `3476767`（16b 升级）+ `201ecf5`；main verify_v0.mjs 3882+ 行，分支旧版已被替换 | **D**：归档（已合） |
| feat/v0-T2-session-save | 202fa68 | 3/22 | 229 文件 +178546/−24651（含旧 UI 资产/字体大 diff；核心为 SimSession 真实段存档） | `v0-closure-plan` N03；新分支 `feat/v0-integ-t2` @29e2389 | **已被 `feat/v0-integ-t2`（29e2389）取代**（同标题、已 rebase 到 main，1 ahead 待审合；202fa68 非其祖先） | **D**：旧分支归档，以 v0-integ-t2 为准 |
| feat/v0-T3-content-bootstrap-driver | 1cc7f9f | 1/56 | 14 文件 +1559/−21 | `qa/impl-review-v0-T3-T4-SUMMARY.md` | 并入 `feat/v0-integ-t34`（新轮，排除） | **D**：归档 |
| feat/v0-T4-chronicle-producers | 86c62de | 1/56 | 12 文件 +2525/−12 | `qa/impl-review-v0-T3-T4-SUMMARY.md` | 并入 `feat/v0-integ-t34` | **D**：归档 |
| feat/v0-T5-fauna-save-view | f602f94 | 1/11 | 9 文件 +2171/−20 | `qa/impl-review-v0-T5-fauna-save-view-SUMMARY.md`（7.0/10，P0×2 P1×3） | **f602f94 是 `feat/v0-integ-t56`（0bbecbd）祖先**（已含 T5+T6a） | **D**：归档，以 v0-integ-t56 为准 |
| feat/v0-T6a-powerruntime-borrow | d6e7bc6 | 1/56 | 16 文件 +1825/−252 | `qa/impl-review-v0-T6a-powerruntime-borrow-SUMMARY.md`（7.4/10，P1×6） | **d6e7bc6 是 `feat/v0-integ-t56` 祖先** | **D**：归档，以 v0-integ-t56 为准 |
| feat/v0-app-three | 738d719 | 7/11 | 59 文件 +11047/−350（v0-10b 资产绑定 + v0-14 输入/脚本 + v0-12 HUD 三合、重录 26 图） | `qa/artqa-v0-r2-2026-12-21-SUMMARY.md`（P1② 审校并合；绑定观感 7.0）；`v0-closure-plan` N04 | 与 `feat/v0-T8d-app-bridge`、`feat/app-soak` **同一提交**（别名）；仅 2 文件重叠（screenshots metrics） | **在飞保留（不计 A–D）**：按 N04 rebase 到 main 后审合；合前先合 `i6-art-polish-r2` 并重录截图；别名分支勿重复合 |

## 3. 非 V0 收尾分支最终清单（≤8 个建议处理，按顺序）

1. **A｜`feat/i6-art-polish-r2`**（099a732）：零冲突直接合；artqa 已审，V0 美术出口 P1①；合后重录截图。
2. **A｜`feat/content-registry-addendum`**（13b9df9）：零冲突直接合（P0 已在 tip 修）；复跑 content 四套测试 + check_content。
3. **A｜`feat/i3-m5-custody-jobs-build`**（35cec72）：rebase 解 `wb_sim/src/lib.rs` 单冲突后合；V1 独立模块，不接 SimSession。
4. **B｜`feat/i6-headless-validate-content`**（f0ad109）：先独立审校 + rebase（cli.rs/lib.rs）→ 合；解锁 CI stage-03 与 V0 N07。
5. **B｜`feat/i6-perf-regress`**（036b4bd）：修审校 P1×4 + rebase → 合；V0 N06/N11 依赖 thresholds.json。
6. **B｜`chore/hardening-s-batch-3`**（49ac7d8）：rebase（仅 2 文件重叠）+ 复跑门禁/独立审校 → 合；低风险。
7. **B｜`chore/hardening-s-batch-2`**（f8c8c7d）：rebase（17 文件重叠）+ 复验门禁/核对 HB → 合。
8. **B｜`feat/i6-audio-kira`**（3510428）：rebase 解 Cargo.lock/main.rs/audio 冲突 + 复跑门禁 → V1 合（P1×3 已修）。

其余非 V0：`feat/arch-ai-dsl-unify`（B，rebase+Q12 适配，V1 次批）、`feat/i6-audio-assets-mvp`（B，先审校，V1）、`feat/i6-baseline`/`feat/i0-verify-entry`/`feat/i6-realdriver`（D 归档）。

## 4. worktree 与删除建议（只建议，不执行）

- **旧分支 worktree 未提交内容核查**（`git -C game-worktrees/<w> status --porcelain`）：
  - `hardening-s-batch-3` 与 `v0-T5-fauna-save-view` 各只有 4 个 docs 文件 `M`（`docs/CONTENT_LAB_FIX_REPORT.md`、`docs/I1_WBAPI_REPORT.md`、`docs/I5_ATLAS_REPORT.md`、`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md`，各 1029+/1029−）；`git diff --ignore-cr-at-eol` 为空 → **确认纯 CRLF 行尾噪声，无实质内容**，可 `git restore -- <4 文件>` 后移除 worktree。
  - 其余旧分支 worktree 全部干净（hardening-s-batch-2、arch-ai-dsl-unify、content-registry-addendum、i0-verify-entry、i3-m5-custody-jobs-build、i6-art-polish-r2、i6-audio-assets-mvp、i6-audio-kira、i6-baseline、i6-headless-validate-content、i6-perf-regress、i6-realdriver、v0-08-slice-run、v0-10b-assets-bind、v0-14-input-script、v0-app-three-merge）。
  - **本轮在飞 worktree 有脏改动，勿动**：`v0-T7-port`、`v0-T7-real-scenario`、`app-soak`（`?? soak.rs` 等）、`v0-T8d-app-bridge`。
  - `git worktree list` 中 `review-t6a` 目录已不存在（stale 记录）→ 可 `git worktree prune`。
- **可直接删分支指针（D 类，已合/已被取代，均无独有提交需保留）**：`feat/v0-16-verify-scaffold`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-08-slice-run`、`feat/i6-realdriver`、`feat/i6-baseline`、`feat/i0-verify-entry`、`feat/v0-T2-session-save`、`feat/v0-T3-content-bootstrap-driver`、`feat/v0-T4-chronicle-producers`、`feat/v0-T5-fauna-save-view`、`feat/v0-T6a-powerruntime-borrow`。
- **对应可删 worktree**（建议 `git worktree remove`）：`i0-verify-entry`、`i6-baseline`、`i6-realdriver`、`v0-08-slice-run`、`v0-10b-assets-bind`、`v0-14-input-script`、`v0-T2-session-save`、`v0-T3-content-bootstrap-driver`、`v0-T4-chronicle-producers`、`v0-T5-fauna-save-view`（先还原 CRLF 噪声）、`v0-T6a-powerruntime-borrow`、`review-t2`；`feat/v0-app-three` 三别名（`v0-T8d-app-bridge`、`app-soak`）待 N04 合入后只留其一再删别名与 `app-soak`/`v0-T8d-app-bridge`/`v0-app-three-merge` worktree。
- **暂留 worktree**（A/B 待处理）：`content-registry-addendum`、`i3-m5-custody-jobs-build`、`i6-art-polish-r2`、`hardening-s-batch-2`、`hardening-s-batch-3`、`arch-ai-dsl-unify`、`i6-audio-assets-mvp`、`i6-audio-kira`、`i6-headless-validate-content`、`i6-perf-regress`。

## 5. 关键风险与顺序提示

- **合并顺序**：`i6-art-polish-r2`（资产）→ `content-registry-addendum`（内容）→ 各自复跑门禁 → `i3-m5-custody` → 再处理 B 类；`feat/v0-app-three`（N04）须在 art-polish 之后合入并重录 `01..10` 截图（`tests/screenshots/v0/` 目前 0 张 PNG）。
- `i6-perf-regress` 与 `i6-headless-validate-content` 虽是 12-18 遗留非 V0 分支，但被 `v0-closure-plan` 列为 V0 N06/N07 前置，**优先于其它非 V0 处理**（`fix/verify-v0-calibration` 依赖 thresholds.json 路径）。
- D43 口径：A/B 合入后登记 backlog/V1（`arch-ai-dsl-unify`、`i6-audio-*`、`i3-m5-custody` 接线、`hardening-s-batch-2/3` 余项）；V0 冻结期只做「照常合入收尾」，不新派非 V0 工作。
- 审校缺口：`hardening-s-batch-2/3`、`i6-art-polish-r2`（artqa 已覆盖）、`i6-audio-assets-mvp`、`i6-headless-validate-content` 无正式 `impl-review-*`；B 类合入前建议补独立审校。
