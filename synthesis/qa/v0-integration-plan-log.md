# v0-integration-plan · 执行日志

- 任务：`v0-integration-plan`（架构/集成规划子进程，只读 game 仓）
- 开始/结束：2026-12-18（约 02:30–02:50 本地）
- game 仓快照：main @ `3474e3c`（`merge(v0): V0-06 fauna behavior …`；读取过程中 main 从 `bff651d` → `cf199bf` → `3474e3c`，且工作树中出现 `UU crates/wb_api/src/{command,lib,power,view}.rs` 等——主进程正在合并 `feat/i6-powers-handlers`；本任务未对 game 仓做任何写操作，全部以 `git show 3474e3c:<path>` 只读引用）。
- 分支快照（读取时）：`fix/simroot-p1-fix` 已更新为 `43840ed`（含 `f9b030f`、`4d7bfa6`；3 ahead / 0 behind）；`feat/v0-12-hud-panels` 更新为 `26bab85`（2/34）；其余：`feat/i6-powers-handlers e546005`（4/43）、`feat/v0-08-slice-run c9acc18`（1/56）、`feat/v0-14-input-script 6257bd1`（2/83）、`feat/v0-10b-assets-bind 360bbb5`（8/18）、`perf/sim-tick-spike f9b6eb1`（1/43）、`feat/i6-eco a4f65de`（4/70）、`feat/i6-realdriver 06f570d`（4/70）、`feat/v0-16-verify-scaffold e1e2367`（1/58，已被 main 取代）。

## 读取清单（只读）

- game main @ `3474e3c`：`crates/wb_api/src/{session,save,chronicle,power,sim,view,content,command}.rs`；`crates/wb_sim/src/{lib,chronicle,phase,timewheel,command}.rs`、`chronicle/{recorder,templates}.rs`、`session/{mod,host,tick,systems,save,view_source,bootstrap}.rs`、`fauna/{mod,system,state,v005,view,events}.rs`、`wx/*`、`story/{mod,event}.rs`、`life/*`、`econ/*`、`content/{mod,bundle,tables}.rs`；`crates/wb_save/src/{session_io.rs,session_io/{state,store}.rs,world_hash.rs,terrain.rs,entities.rs}`；`crates/wb_world/src/hash/world.rs`；`crates/wb_headless/src/{real_driver.rs,driver.rs,lib.rs,cli.rs,scenario_runner.rs,sim_save.rs,longrun.rs}`、`scenarios/{v0_slice,first-minute}.ron`、`tests/{sim_driver,v0_scenarios}.rs`；`crates/wb_app/src/{lib.rs,main.rs,app_shell.rs,state.rs,session/{mod,bridge,tick_clock}.rs,screens/mod.rs,scene.rs,headless.rs,tour.rs,ui/i18n.rs}`、`tests/screenshots/*`；`crates/wb_data/src/{loc.rs,load.rs,source.rs}`；`scripts/{verify_v0.mjs,check_deps_gate.sh}`；`content/lang/*`；`Cargo.toml` 各 crate。
- 分支只读接口：`fix/simroot-p1-fix`（`session/ports.rs`、`host.rs`、`tick.rs`、`systems.rs`、`mod.rs`、`lib.rs`、`tests/session_root.rs`、`tests/session_codec_roundtrip.rs`、`command.rs` 的 `drain_due_into`/`restore_pending`）；`feat/i6-powers-handlers`（`crates/wb_sim/src/powers/{mod,runtime,registry,state}.rs`、`wb_api/src/power.rs`、`session/host.rs` diff）；`feat/v0-08-slice-run`（`docs/V0_08_SLICE_RUN_REPORT.md`、`real_scenario.rs`、`real_driver.rs` diff）；`feat/v0-12-hud-panels`（`docs/V0_12_HUD_PANELS_REPORT.md`、变更文件表）；`feat/v0-10b-assets-bind`（`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`）；`feat/v0-14-input-script`（`docs/V0_14_INPUT_SCRIPT_REPORT.md`）；`perf/sim-tick-spike`（`host.rs` diff）。
- docs 仓参考：`V0_PLAYABLE_SLICE.md` V0-02/03/05/06/07/08/09/12/14/17/18 行；`V0_ACCEPTANCE_CHECKLIST-SUMMARY.md`；`INBOX.md` 末尾条目格式。

## 关键发现

1. main 已合 V0-01/03/04/05/06/17/18 + lang + i5-first-screen + verify_v0，但 `SimSession` 未实现任何 `wb_api` 会话/存档/编年史 trait；实现位于 `fix/simroot-p1-fix @ 43840ed`（0 behind）。
2. `SimSession::world_hash` 仍用私有域 `WB-SIM-WORLD-v1`，非 V0-01 契约的 `WBH2`（`wb_world::hash::compose_world_hash`）。
3. `wb_sim` 不能依赖 `wb_save`，段 5/7/8/11/14/16/18 记录类型/编码只在 `wb_save::session_io` → 计划 T1 下沉 `wb_api::save::seg`。
4. simroot 的 `SessionSaveSource` 只写段 16（WSIM 回放）+ `terrain()` 18A 回退；`restore_session` 只读段 16 → T2 补真段 + `SUB_16E_SIM_SYSTEMS` 全量兜底（DA-06）。
5. `feat/i6-powers-handlers` 曾在 `96a9a4a` 合入 main，后被子序列合并覆盖丢失（main tree 无 `wb_sim/src/powers/`，`wb_api/power.rs` 回 180 行）；当前工作树正在重合。`PowerRuntime` 自带 `WorldMap/EditState/StoryState` 需借用化（T6）。
6. V0-06 fauna 已合 main（`3474e3c`），但未注册进 `SimSession`、无 `encode_state`/`as_any`、`EntityExtView` 未接入 `SimView`。
7. V0-17 `SimChronicle` 已合但 `SimSession` 不持有，会话内无任何生产者（life/fauna/power/weather/hazard/world_created 均未入 `EventLog`）。
8. `wb_headless` 的 `driver_capabilities` 返回 `&[]`、`RealDriver` 非 `GameSession`、无 Save/Load/Bootstrap/Keyframe；v0-08 分支的 4 个 PENDING 均为依赖未闭合（bootstrap_population / births_observed / deaths_observed / powers_used）。
9. `wb_app` 为自造会话（`AppRuntime.session: Option<wb_app::session::GameSession>`），自写 `step_tick`/`movement_step`/存档重演；三条 UI 支线未合且文件重叠；v0-14 混入 83-behind 的非 app 旧基线文件须拆包。
10. `Loaded.loc`/`LocBundle` 已合 main（`wb_data::loc`），`wb_app` 未接；`ContentBundle` 不带 loc。

## 产出

- `synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`（~132,800 字符；11,977 汉字 + 13,384 拉丁词元 = 25,361 中英词元；815 行；含现状矩阵、W1–W9、T1–T9、验收/风险、5 条建议、附录 A 签名速查 / 附录 B 来源）。
- `synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN-SUMMARY.md`。
- `INBOX.md` 追加 1 条（`from=v0-integration-plan type=plan`）。
- 本日志 `synthesis/qa/v0-integration-plan-log.md`。

## 未做 / 边界

- 未改 game 仓、worktree、分支或 main 工作树任何文件；未合并、未推送。
- 未改 docs 其他蓝图文件（仅新增上述 3 个文件 + INBOX 追加）。
- 未访问 `repos/`。
- 部分分支 tip 在撰写期间被主进程推进（simroot、v0-12）；文中已标注 tip commit 与读取时点。
