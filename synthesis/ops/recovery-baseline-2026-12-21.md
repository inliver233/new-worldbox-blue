# 恢复基线 2026-12-21（A1/A5/A6/A7 摘要 + 状态文件回填）

> 产出：state-steward-1（文档仓状态文件维护，D33）｜2026-12-21｜只改状态文件/台账/本报告，未改章节正文，未碰 `game` 仓（只读 git 查询；`feat/daynight-tint` worktree 例外，见 §5）。
> 来源：`E:/新worldbox项目调查/tmp/recovery/A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`（A2/A3/A4 落盘时点未见独立文件）；详版 A7 见原文件，本节只摘结论。关联：`.agents/notes/implemented/process/2026-12-21-recovery-baseline-snapshot.md`（并行进程笔记）、`synthesis/ops/v0-closure-plan-2026-12-21.md`。

## 0. 恢复基线（统一快照）

| 项 | 值 |
|---|---|
| 恢复盘点快照（2026-12-21 01:30–01:40） | `game` main = **`f67303a`**（2026-12-18 04:16 `merge(chore): hardening S batch 1`；= `9933317` + `ed70654`）；`git branch --no-merged main` = **24**；docs main = **`c443b4f`**（已推，远端 == 本地 HEAD）；E 盘可用 **~293 GB**（`df` 观测 ~291G / 1.9T，85% 已用） |
| 写时观测（02:12–02:25，main 高速推进） | main：`f67303a` → `9dc0e00`（01:44 `merge(i6): evolution observatory P0`，+7,914 行、改 `wb_sim/src/lib.rs`）→ `785dd4d`（02:12 `merge(app): default features empty; bevy_view opt-in (D49)`，`fix/bevy-default-gate` 201ecf5）；未合分支动态 **29–33** 条（见 §4；以 `git -C ../game branch --no-merged main` 实际为准） |
| V0 实测（`verify-v0-live-run` @ `9933317`） | `verify_v0 --skip-cargo` **exit 1 / overall=FAIL / complete=false**；PASS 4 / FAIL 2 / PENDING 11 / SKIP 3；V0-P01…P18：**已满足 0 / 部分 14 / 未满足 3（P05、P08、P15）/ 未运行 1（P14）**；U40 八步闭环端到端 **0/8**（实现级 3 通 ①②④ / 4 半通 ③⑤⑥⑦ / 1 未通 ⑧） |
| 状态文件已回填 | `workspace/state/directives.csv`（D48–D50）、`workspace/state/queue.md`（恢复基线 / 调度口径 D50=40 / 在飞与待派）、`workspace/state/impl_tasks.csv`（hardening-s-batch-1 merged f67303a、已合核对、本轮在飞行）、`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（main 观测 + §2.4 H-67…H-72）、`synthesis/ops/state-steward-log.md`（§16） |

## 1. A1 摘要（V0 验收现状）

- **结论：V0 尚不可玩**。V0-P01…P18 实测口径 0/14/3/1（静态对照：r2 清单 0/18/0/0；patrol-g-r3 0/16/1/1；基线取最保守实测口径）。
- **verify_v0 失败原因**：A `SKIP`（`--skip-cargo`）；B `PENDING`（`scenario_runner_wired=false`：legacy runner exit 2，`v0_slice` 20 断言 0 pass/2 fail（`tick_reached` 240 vs 239、截图缺）/18 未求值；`first_minute` exit 2）；C `PENDING`（`dual_run` legacy PASS `0x964f6e22f91e50dd`；`save_resume_hash` 无 `--save/--load`）；D `PENDING`（DA-06 断言未求值、无 `.wbs`、population=0 / events=43）；**E `FAIL`**（`tests/screenshots/v0/` 规范基线 **0 张**（仅 README）；`capture_compare` FAIL：`wb_app --screenshot-script v0` → exit 2 `expected hud|screens`）；**F `FAIL`**（`wb_app --soak` 缺；`F.longrun` p99 55–59 ms@512² / 158.6 ms@1024² > 4/8 ms 预算、33/2000 tick 超预算，与 `8ac356d` 报告 0.933 ms 口径冲突待复测）；G `PENDING`（`thresholds.json`/`perf_regress.json` 缺、`G.budget` 依赖真实 metrics）。
- **四项出口判据**：DA-06 部分（接近）；artqa 部分/V0-13 未通过；可玩审校未运行；U39 Deep 巡检未运行；FHE M9 必测 13 条全 `[未运行]`。
- **最短关闭路径（按优先级）**：① 合 `feat/v0-app-three` → ② T4+T3 集成分支 → ③ T5+T6a 并集（先修 D-37）→ ④ 合 T2 → ⑤ 完成并合 T7（真驱 `v0_slice` 19/19）→ ⑥ T8d 会话桥（退役 `wb_app::GameSession`）→ ⑦ T9 性能/soak 收口（合 `i6-perf-regress` + `--soak`）→ ⑧ T9 截图/verify 校准（`tests/screenshots/v0/` 10 张）→ ⑨ 合 `i6-headless-validate-content` 并修 layering → ⑩ 验收收口（verify_v0 A–G、FHE 13 条、artqa、独立审校、U39 Deep、tag `m9-v0-playable`）。
- **结构性根因**：双组合根/双栈——栈 A `wb_sim::session::SimSession`（缺 FaunaSystem/PowerRuntime/真实段/ContentBundle/编年史生产者 = T2–T6）；栈 B `wb_app::session::GameSession`（自造 `step_tick`/`movement_step`/`SaveBuilder` 重演）；T8d 前冻结栈 B 新玩法，统一 `AppSession { inner: SimSession }`。

## 2. A5 摘要（main `f67303a` 代码现状）

- **规模**：13 crate / 418 `.rs` / ~300,496 行 / 2,213 `#[test]` / 0 `todo!`/`unimplemented!`；无 `wb_script` crate；无依赖环；`wb_app` 唯一 L4。
- **双组合根**：`wb_app::session::GameSession`（`crates/wb_app/src/session/mod.rs:398`；`from_gen:437`、`step_tick:752`、`movement_step:783` 占位、`SaveBuilder` 最小 WBSV `:949`）vs `wb_api::session::GameSession` trait（`crates/wb_api/src/session.rs:326`，由 `wb_sim::SimSession` 在 `crates/wb_sim/src/session/ports.rs:109` 实现）；`wb_app` 不消费 `SimSession`（仅注释提及）；消费 `SimSession` 的只有 `wb_headless`。
- **神力空转**：`SessionExecutor::run_command_phase`（`crates/wb_sim/src/session/tick.rs:300`）→ `apply_world_command` `:414` 的 `CommandKind::Power` 只 `world.set_moist(old+inc)`（`:444-447`）+ `PowerEffects::default()`（`:462`），不走 `PowerRuntime`/handler；`SimSession::PowerHost::apply_power` 仅暂存 `pending_powers` 返回默认（`host.rs:1542-1570`）；`PowerRuntime`（`powers/runtime.rs:335-361`）持 owned `WorldMap` + 独立 `EditState`/`StoryState`；`wb_app` 神力点击只 `CAST: V0-07 PENDING` toast。
- **存档**：`impl SessionSaveSource for SimSession`（`ports.rs:230`）只写段 16（`SECTION_WORLD_STATE=16`）+ 18A 地形；段 16 = **WSIM v2 确定性回放型**（`session/save.rs`：`WSIM`/version=2/`expected_world_hash`/`applied_log_len` + 命令日志/`pending`/`pending_powers`），载入 = 重建世界 + 重放 + 比对 `world_hash`；未用 `wb_save` 16A–16E 子区结构。`world_hash` 单源 `wb_world::hash::compose_world_hash`（WBH2）。
- **features 门禁冲突**：`crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]` 触发 `参考项目/workspace/scripts/check_layering.mjs` LAY-DEP-03 P0（`:205`/`:622-625`）——即 `verify_all` 唯一 FAIL → **D49 裁 default 空 + `--features bevy_view`**（已落 `785dd4d`）。
- **资产/字体/内容/CLI**：`wb_app` 仍 `FirstAtlas` 程序化图集（不读 `assets/art`）；`assets/` 56 文件 14M（art 6.2M / fonts 7.3M / ui 408K；无 audio/）；`ui/font.rs` 内建 5×7 ASCII，CJK 只探测不绘制；`content/` 153 文件（生物 101 = batch1 41 + batch2 60；`powers.ron` 52 条）；`wb_headless` 仅 `Help/Version/List/Scenario/Bench/GenProgress/Longrun`（无 `gen`/`validate-content`），scenario 默认 `driver=toy`；`wb_sim` 的 `wb_data` 边为 `PLACEHOLDER-EDGE(HB-011)`。

## 3. A7 摘要（待裁清单；主进程本轮已裁 D48–D50）

- **待裁 31 条 + 5 建议**：D-V1-01…08（8）+ INBOX 末 150 行 R-01…R-23（23）+ V1 建议 S-01…S-05（5）；早期 Q-01…Q-12 已闭合留档。归类：**21 条主项属 V0 内可做**（R-01…R-20、R-22、R-23；其中 R-07/R-08/R-09 为收尾分支合入，8 条有子项延后 V1），**仅 R-21 主项延后 V1**；R-13 与 D-V1 为 V1 口径签字。
- **D-V1-01…08 推荐（= D48 已裁全采纳 A）**：01 V1a/V1b 分组门控；02 V1-P01…P14 14 条出口（不拆 V1-P15）；03 神力 V1a ≥20 项 → V1b 41+10 全谱；04 守 40 T0 + 26 生境、content-batch2 维持冻结；05 Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；06 只承诺 zh-CN/en 双语；07 音频取 V1-P10 口径（≥4 曲 + ≥40 SFX；16 曲/238 SFX 留 V1.x/V2 P1）；08 只承诺 Windows 离线单包（跨平台留 V4）。
- **V1 计划 5 条建议（S-01…S-04 延后 V1、S-05 即刻生效）**：S-01 V0 关闭即打 `m9-v0-playable` + V0b 关闭包；S-02 三条 V1 地基（神力 handler 模板化、美术管线全量、Kira 真接线）；S-03 impl_tasks V1 波次 + `verify_v1 --lite` 入门禁；S-04 Iter-7 提前版试玩 + Iter-9 正式 3 种子×20–30 分钟 + 5 人 FHE 走查；S-05 质量红线与证据纪律延续 V0 不降级。
- **本轮主进程裁决（directives.csv）**：
  - **D48**（2026-12-21，主进程裁决）：V1_SCOPE_PLAN —— D-V1-01…08 全部采纳推荐 A；V1 执行一律在 V0/M9 关闭后（D43）。
  - **D49**（2026-12-21，主进程裁决）：`wb_app` default features 必须为空、bevy 仅可选 feature `bevy_view`（LAY-DEP-03 门禁保持 P0 不变）；可玩桌面构建 `cargo build -p wb_app --release --features bevy_view`（`scripts/build_playable.sh`）；不放宽门禁。
  - **D50**（2026-12-21，用户消息）：恢复会话后并发口径——最多 40 个子进程（主进程自限；项目 `.claude/settings.local.json` 并发 env 37→40，全局 settings.json 不改）、在飞保持 30+、大量并行分配任务。
  - 注：D51（子进程授权最大化 U43）由并行进程落盘，见 `directives.csv`、`synthesis/ops/SUBAGENT_CHARTER.md`。
- **A7 关键建议（主进程优先签，供后续参考）**：beyv_view 默认值（→ D49）；6 处生产 expect + D-36/D-37 合并 `fix/hardening-r3`；V0 可玩单链（神力单链→主线 T3→T4→(T5+T6a)→T2→T7→app-three→T8d→T9；唯一组合根 `wb_api::session::GameSession`/`SimSession`）；`SUB_16I_SIM_SYSTEMS=9`、段 5 `seq`=`applied_through`（R-12）；Chunk 152 B（R-18，对齐 game 实测且 ≤156 预算）；`WeatherKind/HazardKind` 以 `wb_sim::wx` 为唯一定义；UI 后端 V0=CPU 光栅；V0 神力收敛 8 项；`fix/patrol-d-r3` Top5。

## 4. 在飞与待派（写时快照 2026-12-21 02:2x；以 `git -C ../game branch --no-merged main` 实际为准）

- **未合 main（29–33 条，动态）**：
  - V0 主线/集成：`feat/v0-integ-t34`（T3+T4 并集；分支头 `f67303a`、worktree 冲突中）、`feat/v0-integ-t56`（`0bbecbd`，T5+T6a）、`feat/v0-integ-t2`（`29e2389`，T2 rebase）、`feat/v0-T7-port`（`dc9c27e`）、`feat/v0-T7-real-scenario`（`cc9d50e`，WIP 保全）、`feat/v0-T8d-app-bridge`＝`feat/v0-app-three`＝`feat/app-soak`＝`feat/app-menu-v0`＝`feat/art-pack-swap`（`738d719`）、`feat/v0-08-slice-run`（`c9acc18`）、`feat/v0-10b-assets-bind`（`99c987f`）、`feat/v0-14-input-script`（`6257bd1`）、`feat/v0-T2-session-save`（`202fa68`）、`feat/v0-T3-content-bootstrap-driver`（`1cc7f9f`）、`feat/v0-T4-chronicle-producers`（`86c62de`）、`feat/v0-T5-fauna-save-view`（`f602f94`）、`feat/v0-T6a-powerruntime-borrow`（`d6e7bc6`）、`feat/v0-16-verify-scaffold`（`e1e2367`，废弃/过时）。
  - 本轮新起分支/小修（多为主 tip 0 提交）：`fix/hardening-r3`（`785dd4d`）、`fix/life-births`（`f67303a`）、`fix/life-names`（`9dc0e00`）、`fix/perf-spike`（`9dc0e00`）、`fix/content-balance-v0`（`9dc0e00`）、`fix/verify-v0-calibration`（`9dc0e00`）、`feat/cjk-font-render`（`9dc0e00`）、`feat/daynight-tint`（`9dc0e00`，worktree 进行中）、`fix/bevy-default-gate`（201ecf5 → 已合 `785dd4d`；后续 `15332f8` 未合）。
  - 非 V0 收尾（D43 冻结，不新派，收尾合入后入 backlog/V1）：`chore/hardening-s-batch-2`（`f8c8c7d`）、`chore/hardening-s-batch-3`（`49ac7d8`）、`feat/arch-ai-dsl-unify`（`66ef19a`）、`feat/content-registry-addendum`（`13b9df9`）、`feat/i0-verify-entry`（`a4889f6`）、`feat/i3-m5-custody-jobs-build`（`35cec72`）、`feat/i6-art-polish-r2`（`099a732`）、`feat/i6-audio-assets-mvp`（`5551636`）、`feat/i6-audio-kira`（`3510428`）、`feat/i6-baseline`（`ba33787`）、`feat/i6-headless-validate-content`（`f0ad109`）、`feat/i6-perf-regress`（`036b4bd`）、`feat/i6-realdriver`（`06f570d`）。
- **已合 main（2026-12-18 04:16 之后）**：`f67303a` hardening-s-batch-1（`455ef23`）；`9dc0e00` i6-evo-observatory-p0（`44bfee2`）；`785dd4d` fix/bevy-default-gate（`201ecf5`，D49）。
- **计划/待派**：T6b 神力端到端、T8d 会话桥、T9 soak/截图/验收收口；依据 `synthesis/ops/v0-closure-plan-2026-12-21.md` 与 `V0_INTEGRATION_WIRING_PLAN.md`。

## 5. 本轮状态文件改动与异常项

- `workspace/state/directives.csv`：追加 **D48、D49、D50**（6 列；追加前列尾为 D47；D51 已由并行进程落盘；D50 初记「32 子进程」，主进程 02:2x 更新口径为 **40** 并已同步本行与 queue.md）。
- `workspace/state/queue.md`：新增「2026-12-21 恢复基线」节；「调度口径」改为 D50（40 子进程 / 在飞 30+/`settings.local.json` env 37→40；旧 D41 34 作废）；「在飞与待派」更新为 2026-12-21 02:20 实测分支清单。
- `workspace/state/impl_tasks.csv`：`hardening-s-batch-1` → `merged`（commit `455ef23` / merge_commit `f67303a`，tag `impl-hardening-s-batch-1-v1`）；核对所有 `merged` 行的 `merge_commit` 均为 main 祖先（0 异常）；更新在飞 tip（v0-T2-session-save→202fa68、content-registry-addendum→13b9df9、i6-perf-regress→036b4bd）；新增本轮在飞行 29 条（含 `i6-evo-observatory-p0`、`fix-bevy-default-gate` 已合 2 条与 `feat/v0-integ-t34/t56/t2`、`feat/v0-T7-port`、`feat/v0-T7-real-scenario`、`feat/v0-T8d-app-bridge`、`feat/v0-app-three`、`fix/hardening-r3`、`fix/perf-spike`、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/daynight-tint`、`feat/app-soak`、`feat/app-menu-v0`、`feat/art-pack-swap`、`feat/p07-entity-ext` 等），共 108 行 + 表头（9 列结构保持）。
- `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`：main 观测 → `f67303a`（注明写时已 `9dc0e00`→`785dd4d`）；新增 §2.4「2026-12-21 恢复盘点」（H-67…H-72，引用 A1–A7 结论与 D48–D50；标注 r3 未关闭 P0/P1 由 `fix/hardening-r3` / `fix/bevy-default-gate` 处理）。
- `synthesis/ops/recovery-baseline-2026-12-21.md`：本文件（A1/A5/A7 摘要 + 恢复基线 + 在飞快照）。
- `synthesis/ops/state-steward-log.md`：追加 §16 本轮记录。
- **异常/待确认**：
  1. **A2/A3/A4 未落盘**（`tmp/recovery/` 仅 A1、A5、A6、A7）；如后续落盘以实际为准。
  2. **game main 与分支在写时仍高速变化**（`f67303a`→`9dc0e00`→`785dd4d`；未合 24→25→26→29→33），本报告与状态文件为 02:2x 快照，后续增量交 state-steward-2。
  3. **`feat/daynight-tint` worktree**（`game-worktrees/daynight-tint`）：按主进程催办由 state-steward-1 建分支/worktree 后，另一子进程同时在同 worktree 写入（`crates/wb_app/src/daynight.rs`、`wb_render/src/{lib,lighting}.rs`、`scene.rs`、`raster.rs`、`app_shell.rs`、`lib.rs` 出现两套并行设计，未提交）；为避免互相覆盖，本进程未再改动该 worktree，也未做首个提交；请主进程指派单一 owner 收敛后提交（详见 `tmp/recovery/STATE-steward-1.md`）。
  4. `workspace/state/directives.csv` 的 D51 行原注「写入时末行 D47，D48–D50 尚未落盘」已由本轮补注为「D50 并发 40，已由 state-steward-1 落盘」；`CLAUDE.md`/`AGENTS.md`/`用户全部指令记录.md` 已由并行进程同步 D48–D51。
  5. `synthesis/qa/` 新增的 `impl-review-v0-{T5,T6a,app-three}*`、`artqa-v0-r2-2026-12-21*`、`.agents/notes/implemented/2026-12-21-*`、`synthesis/ops/{SUBAGENT_CHARTER,v0-closure-plan-2026-12-21,merge-i6-evo-observatory-p0-2026-12-21}.md` 等为其他子进程落盘报告，随本轮 `git add -A` 一并提交；已删除明显垃圾 `tmp_sx.html`（反爬验证页 HTML）。
