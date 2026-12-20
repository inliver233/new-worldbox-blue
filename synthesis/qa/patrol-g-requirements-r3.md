# 常设巡检 G 线 · 第三轮：V0 验收矩阵刷新 / U40 闭环现状 / V0 阻塞最短路径 / 总账重算 / 调度复核（patrol-g-requirements-r3）

> 任务：`patrol-g-r3`（对接 U36/D36 总账、U37/D37 目的导向、U40/D40 真可玩铁律、U42/D42 敏捷节拍、D43 冻结裁决、D34 槽位上限；制度见 `synthesis/ops/ARCH_HEALTH_PATROL.md` §1 类别 G）
> 角色：独立**只读**巡检子进程（不改 `game` 仓、不 commit、不建 worktree、不运行 cargo；唯一写入 = 本报告、`patrol-g-requirements-r3-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 追加 1 条）
> 观测窗口：2026-12-18 03:30–04:05（本地时间）。观测期间 `game` main 由 **`4f5525d`（03:41）推进到 `9933317`（03:43:49，`merge(fix): patrol d r2 (fix/patrol-d-r2)`）**；观测开始时主工作树正处 `fix/patrol-d-r2` 合并中（`MERGE_HEAD=2e41d23`，`UU crates/wb_sim/src/session/{host,mod}.rs` 与 `tests/session_root.rs`），约 03:43 合并提交落盘后工作树干净（`git status --porcelain` 0 行）。**本报告所有「main 现状」均以 `git show 9933317:<path>` / `git grep … HEAD`（HEAD=`9933317`）为准**；测试/门禁数字引用最近一次合并报告（`4f5525d`），`9933317` 自身门禁未见报告（标注「未复验」）。
> 只读依据：`synthesis/qa/patrol-g-requirements-r2.md`（+SUMMARY）、`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`（T1–T9、G-01…G-20、M0–M5）、`V0_ACCEPTANCE_CHECKLIST.md`（V0-P01…P18、FHE-T 子集、M9 出口 11 条、A/B/C 自动化缺口）、`GAME_DEV_REQUIREMENTS.md`（现行 v2.2+，1177 行）、`MVP_SCOPE_TRIAGE.md`、`FHE_ONBOARDING_SPEC.md`、`workspace/state/impl_tasks.csv`、`workspace/state/queue.md`、`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`、`synthesis/ops/game_merge_status.md`、`synthesis/ops/merge-*.md`（v0-12 / simroot-p1-fix / T1 / passgrid 等）、`synthesis/qa/impl-review-*.md` 最新摘要，以及 `game` 仓只读 `git log/show/ls-tree/grep`、各 worktree 的 `git log -1` / `git status --short`。

---

## 0. 结论摘要（TL;DR）

1. **基线跃迁**：相对 r2 快照 `3d59423`，main first-parent 前进 **35 个提交**（约 25 次合并 + 修复/文档提交），依次合入：V0-01 契约增量（`b0eeaf6`）、M-14 收口与 `GEN_VERSION=3`（`9a12f0e`/`195a3c5`）、patrol-C r2（`a84e261`）、**V0-05 bootstrap**（`5d1bc45`）、**V0-17 chronicle**（`b26aa54`/`dbcdf0e`）、**i5-first-screen**（`a074593`）、**passgrid 归属修复**（`bbbaabe`/`78c5320`）、**V0-04 content bundle**（`860ef8f`）、**V0-03 save roundtrip**（`4cf6d20`）、content-lang-pack（`782161b`）、**V0-16b verify_v0**（`bff651d`）、**V0-18 longrun**（`cf199bf`）、**V0-06 fauna**（`3474e3c`）、**i6-powers-handlers**（`b4563fb`）、**i6-eco**（`f7b8e3d`）、**i6-real-assets-a1 / -extra**（`f90f873`/`7241d83`）、**i6-fonts-ui-assets**（`767dedc`）、wbnet-hashcadence（`6e26b9f`）、arch-p0-types-unify（`44de2d6`）、**perf/sim-tick-spike**（`8ac356d`）、content-alignment-fix（`b364a6e`）、patrol-e r2（`6362339`）、**T1 seg 下沉**（`cc376d6`+`d12b3fd`）、**simroot-p1-fix r2**（`49924ed`）、**V0-12 HUD 面板**（`112b557`+`feae086`/`a4a75f9`）、passgrid 收尾（`78c5320`+`4f5525d`）、patrol-D r2（`9933317`）。
2. **门禁**：最后有报告的全绿快照 = `4f5525d`：fmt 0 / clippy `-D warnings` 0 / `cargo test --workspace --locked` **2203 passed / 0 failed / 16 ignored**（74 bins）/ full_stack `--ignored` 2 passed / deps+unsafe 0 / rustdoc `-D warnings` 0（`merge-arch-p0-passgrid-merge-2026-12-18.md`）。`9933317` 合并 `fix/patrol-d-r2`（解决 `host.rs`/`mod.rs`/`session_root.rs` 冲突，新增测试）**尚无合并报告与复跑数字**，须视为「待复验」。
3. **main 树能力**：`wb_sim` 已有 `session/{bootstrap,host,mod,ports,save,systems,tick,view_source}`、`powers/`（7 文件）、`fauna/`、`chronicle/{recorder,templates}`、`content/{bundle,tables}`、`wx/`、`story/`、`poli/`、`econ/`、`life/`、`ai/`；`wb_api` 已有 `session/chronicle/save(+seg)/content/sim/ui/power/view/command`；`wb_app` 已有 `app_shell/screens/state/session(+bridge,tick_clock)/hud(5)/panels(4)/ui(6)/scene/raster/atlas/tour/headless/metrics/audio/content_hud`（36 个源文件）；`assets/` 56 文件（`art` 29、`fonts` 13 含 Fusion Pixel/Noto 子集/OFL/CREDITS/SOURCES）、`content/` 153 文件、`scripts/` 12 文件（含 `verify_v0.mjs` 3,882 行、`verify_v0.test.mjs`、`soak.mjs`、`verify.mjs`、`verify.config.json`）、`tools/{art,ui_assets}` 19 文件；`tests/screenshots/` 有 **flat 10 张首屏截图 + 7 张 `v0_12_*` 截图 + 2 份 metrics JSON**，但 **`tests/screenshots/v0/` 仍只有 README（0 张规范基线 PNG）**；`docs/benchmarks/` 只有 `longrun_thresholds.json`（无 `thresholds.json`，`i6-perf-regress` 未合）。
4. **V0-P01…P18 统计（严格口径）**：**已满足 0 ｜ 部分 16（P01–P13、P16、P17、P18）｜ 未满足 1（P15）｜ 未运行 1（P14）**。对比 r2（0/8/7/3）：V0-05/17/03/04/06/18/16b、i5-first-screen、v0-12、powers、real-assets、fonts、eco 等合入后，绝大多数条目从「未满足」升为「部分」；但**无一条走完玩家可见验收**（无 `verify_v0` 全绿、无 FHE 试玩、无 `playtest-wave-*`、无独立可玩审校、无规范截图基线），故「已满足」仍为 0。
5. **四项出口判据**：**DA-06 = 部分**（app 最小档 F5→退出→继续重演并校验 `state_hash` 一致，测试 `t0_f5_save_then_exit_and_continue_restores_same_hash`；`sim_driver` 64² API 级往返；`SimSession::SessionSaveSource` 在 main 仍只写段 16 回放载荷 + `terrain()` 18A；1024² `v0_slice` save@120→load→240 逐字节一致只在未合分支 `v0-08` 实测过，T2/T7 在飞）；**artqa = 部分**（`assets/art` 29 文件 + `tools/art/validate_assets.mjs` 已合，extra 审校自验 0 FAIL / 2,907 帧 / 13.75 MiB ≤16 MiB；但 `wb_app` 仍用 `default_atlas()` 程序化图集、未绑定真实资产（v0-10b 未合），独立 artqa 未在现行 main 复跑，无 `artqa` 命名工具入仓）；**可玩审校 = 未运行**；**U39 巡检 P0/P1 关闭 = 部分**（台账已到 `9933317`，H-01/05/07/14/20/58/59/60 等 FIXED/VERIFIED；但 Deep 巡检未运行、`synthesis/ops/patrols/` 不存在、r3 各线在飞、H-64 FIXING）。
6. **U40 八步闭环**：**端到端 PASS 仍 0/8**（无 `verify_v0` 全绿/FHE/试玩）；按 main 源码与测试的「实现级」判定：**3 步通（① 新游戏入口、② 生成世界、④ 时间流动）｜ 4 步半通（③ 看到像素、⑤ 生物活动、⑥ 玩家干预、⑦ 存读档）｜ 1 步未通（⑧ 连续游玩循环）**。核心症结：`wb_app` 仍是**自造 `GameSession` 栈**（`wb_app/src/session/mod.rs:398`，自己调 `tick_life/movement_step/step_economy/tick_story/planning_phase_step`），**不消费** `wb_sim::session::SimSession`、`SessionBuilder`、`ContentBundle`、`FaunaSystem`、`WeatherSystem`、`PowerRuntime`、`SimChronicle`、`WbsvCodec`；神力点击在 `wb_app/src/ui/powers.rs:10` 明写「只记录待接线 toast，不伪造世界效果」。
7. **V0 阻塞对照 T1–T9 / M0–M5**：**T1 已合**（`cc376d6`+`d12b3fd`）；**T2 WIP**（worktree `467f9bd`，dirty 37；main 仍 `WB-SIM-WORLD-v1`、`SessionSaveSource` 仅段 16）；**T3 已提交待审合**（`1cc7f9f`，clean，含 `ports.rs` 478 行、`session_driver.rs` 601 行测试、`real_driver_from_bundle`）；**T4 已提交待审合**（`86c62de`，clean，`chronicle_bridge.rs` 921 行、`chronicle_session.rs` 1,145 行测试）；**T5 WIP**（dirty 11，新增 `fauna/snapshot.rs`、`tests/fauna_save_view.rs`）；**T6a WIP**（dirty 15，powers 借用化）；**T6 未开工**；**T7 WIP**（dirty 6，刚起步；`v0-08` 分支 `c9acc18` 仍为蓝本未合）；**T8a 已合**（v0-12 `112b557`）、**T8b/T8c 在 `v0-app-three-merge` 进行中**（dirty 51，另有 `_review-v014-merge` dirty 13）、**T8d 未开工**；**T9 部分**（perf `8ac356d`、v0-18 `cf199bf`、verify_v0 `bff651d` 已合；但 `wb_app --soak` 缺失、`tests/screenshots/v0/` 0 张、`i6-perf-regress` 未合、`verify_v0` B/C/D/E/F/G 未绿）。M0/M1/M2/M3 已合，**M4（v0-10b）与 M5（v0-14）未合**。
8. **重大风险**：① V0-18 报告在真实 `sim` 驱动下 longrun **预算 FAIL**（512²/2000 P95 0.0375 ms 但 P99 **44.15 ms**；1024²/2000 P95 0.1485 ms、P99 **279.89 ms**，>4/8 ms 峰值线；约 2% tick 毫秒尖峰）；`perf/sim-tick-spike`（`8ac356d`）合入后**未复测**；`verify_v0` 的 `F.longrun` 探测到 `longrun` 后会真跑并在 verdict=FAIL 时整体 exit 1（V0-16b §3.4 实测），这是 M9 前必须复测/修复的硬门。② T3/T4 均基于 `f90f873`（**早于 `49924ed` simroot-p1-fix**），各自新增 `ports.rs`/`WeatherSystem`/会话字段，与 main 现有 `ports.rs` 及彼此重叠，必须 rebase/并集合入（`review-merge-t3`/`review-merge-t4` 正在预演）。③ `wb_app` 与 `wb_sim::session` 双组合根并行越久返工越大。④ `wb_headless` legacy `scenario` runner 仍把 `requires_driver: real` 断言记 `pending_requirements`，`RealDriver` 忽略 `Bootstrap/Save/Load`（`CommandIgnored`），`v0_slice` 在 main 上仍不可 19/19。
9. **需求总账**：现行逐行解析 = F 196：已实现-最小 **96** / 待合 **5** / 缺口 **90** / 延后 **5** / `[已实现]` **0**；ART 40：**7/0/33**；AUD 28：**2/25/1**；PLY 30：**1/1/28**；UI-SCR 31：**已实现-最小 3（09/17/20）/ 待合 4（05/08/10/13）/ 缺口 24**（§7.1 却写 0/5/26，**不一致**）；NFR 47 无状态列。§1–§6 状态基于 r2 时点（`b0eeaf6` 前后），未反映 r2→r3 合并列车；**建议更新约 55 条**（见 §5 清单：UI-SCR 10 条、F 26 条、ART 12 条、AUD 1 条、PLY 6 条）。
10. **资源/调度**：`git worktree list` 44 个；其中 dirty（活跃）约 **16 个**（含 review/merge 临时 detached 树：`tmp-review-aidsl-merge` 398、`review-merge-t3` 14、`review-merge-t4` 11、`_review-v008-merge` 9、`_review-v014-merge` 13、`_review-content-align-r2` 4、`_patrol-d3-head` 3、`review-probe-t3` 1、`review-i3-m5-custody-tmp` 1、`verify-v0-live` 5、`hardening-s-batch-3` 4 等）；按 34/37 槽口径估算在飞 **~20–26**（余 8–14；以主进程 ListAgents 为准）；**未合分支 19 个**，其中 V0 直接相关 8 个（T2/T3/T4/v0-08/v0-10b/v0-14/v0-16-verify-scaffold[废弃]/i6-realdriver[废弃]），可服务 V0 验收 2 个（`i6-perf-regress`、`i6-headless-validate-content`），其余 9 个为非 V0/冻结/过时（`i6-audio-kira`、`i6-baseline`、`i6-evo-observatory-p0`、`i3-m5-custody-jobs-build`、`content-registry-addendum`、`arch-ai-dsl-unify`、`chore/hardening-s-batch-1/2`、`i0-verify-entry`[其 verify.mjs 已随 v0-18 入 main]）。状态文件滞后：`impl_tasks.csv` 无 T1–T9 行、多条 V0 行仍写「未合」（实际已合）；`queue.md`「在飞与待派」仍写 main `a84e261`/28 未合；`game_merge_status.md` 停在 `53b5d43` 附近；ledger 已更新到 `9933317`（steward 03:43 刷新）。
11. **迭代判定**：**Iter-0b 基本收口（除 v0_slice 真驱与 CI 在线验证外）**；**Iter-1「生成→看见世界」实现级达成 ~80%**（P01/P02/P03/P04 实现 + 10 张真实链路截图，但缺 v0-10b 真实资产绑定、artqa 复跑、FHE-T01/02 计时、规范 3 张基线、content_hash 一致性测试）；**Iter-2 进行中**（时间/HUD/观察器/编年史面板已合；神力/fauna 内核在 main 但未接 app；T2–T8d 在飞）。**建议：宣布 Iter-0b 完成 + 「Iter-1 实现级达成（conditional）」，正式进入 Iter-2 收口；暂不宣布 Iter-1 正式 PASS / Iter-2 达成 / M9。**
12. **5 条建议**：① 锁定当前迭代为 Iter-2 收口、以 T3→T4→(T5+T6a/T6)→T2→T7→app-three→T8d→T9 为唯一合并主线，暂停非 V0 合并/新派；② 立即复跑 `9933317` 门禁并补 patrol-d-r2 合并报告，T3/T4 先 rebase/并集到 main（基于 `f90f873` 的 `ports.rs` 与 main `49924ed` 版本必须并集）；③ 裁决唯一组合根：T8d 把 `wb_app::GameSession` 退役为 `SimSession` 适配（在退役前禁止在自造会话上继续加功能），并同步裁决 v0-10b 资产绑定与 ContentBundle 消费；④ 按 §5 采纳总账 55 条状态更新并修正 §7.1/§7.2/§7.3，刷新 `impl_tasks.csv`（12 列 + T1–T9）、`queue.md`、`game_merge_status.md`、ledger H-64…H-66；⑤ 性能门禁前置：合 `i6-perf-regress`（`thresholds.json`+perf harness）并复测 `longrun` 512²/1024²（`8ac356d` 之后），若仍 FAIL 按接线计划 R8 定位周期尖峰；同时把 `wb_app --soak 600`、`--screenshot-script v0`、`tests/screenshots/v0/` 10 张基线与 `verify_v0` 全绿纳入 T9 第一批，随后立刻做 `playtest-wave-1`（FHE-T01…T16 子集）。

---

## 1. 基线、快照与相对 r2 的差异

### 1.1 r2 → r3 合并列车（first-parent，`3d59423..9933317`，35 提交）

| 序 | commit | 内容 | 对 V0/闭环的意义 | 测试/门禁（报告） |
|---:|---|---|---|---|
| 1 | `b0eeaf6` | merge V0-01 `wb_api` 契约增量（`session/chronicle/save/content/sim`、`EntityExtView`、`TickClock`） | 契约地基（r2 时已审未合） | 1725/0/12 |
| 2 | `9a12f0e` + `195a3c5` | M-14 哈希单源收口 + `GEN_VERSION=3` 金值重录 | 哈希单源（H-20/H-55） | 见 merge 报告 |
| 3 | `a84e261` | patrol-C r2 修复（`pairs.rs` expect 等） | 质量红线 | — |
| 4 | `5d1bc45` | merge **V0-05** 火种开局 bootstrap（站点/户/成人/初始动物） | U40 ②⑤ 前置；`from_bootstrapped` 注入接口 | +24 tests（bootstrap 24 项） |
| 5 | `b26aa54` + `dbcdf0e` | merge **V0-17** chronicle feed（`SimChronicle`/生产者/模板） | 编年史数据层 | — |
| 6 | `a074593` | merge **i5-first-screen**（菜单→新世界→生成→世界视图+相机/缩放/HUD 骨架） | **U40 ①②③④**；`wb_app` 不再 DemoWorld 主路径 | 见 merge 报告 |
| 7 | `bbbaabe` | fix(arch) PassGrid 归属/Cell 序/时间常量 | H-05/H-46 | — |
| 8 | `860ef8f` | merge **V0-04** content bundle（`build_bundle`/`ContentSource`/`ContentTables`） | 内容运行时入口 | — |
| 9 | `4cf6d20` | merge **V0-03** session save roundtrip（`WbsvCodec`/`SaveStore`/段 5/7/8/11/14/16/18A/18D） | 真实存档编解码 | — |
| 10 | `782161b` | merge content-lang-pack（`zh_cn/en` LocTable + `wb_data::loc`） | 本地化数据 | — |
| 11 | `bff651d` | merge **V0-16b** verify_v0 脚手架+阶段 B–G 升级 | 验收编排器（3,882 行） | 自检 29/29 |
| 12 | `cf199bf` | merge **V0-18** longrun/soak（`wb_headless longrun`/`soak` 别名/`soak.mjs`/阈值） | 长跑工具（真实 `sim` 驱动可门禁） | — |
| 13 | `3474e3c` | merge **V0-06** fauna behavior（7 态机/8 物种/`FaunaSystem`/事件桥） | 生物行为库 | 见 merge 报告 |
| 14 | `b4563fb` | merge **i6-powers-handlers**（52 神力元数据/12 handler+40 placeholder/`PowerRuntime`/Undo） | 神力内核（r2 时被 reset 的模块重新合入） | 见报告 |
| 15 | `f7b8e3d` | merge **i6-eco**（物种原型/PFT/NPP/放牧/Auto-Evo-lite） | 生态模块（H-26 FIXED） | — |
| 16 | `f90f873` + `7241d83` | merge **i6-real-assets-a1** + **-extra**（tiles/decor/creatures/icons/fx/palette；101/101 物种、5 人形 base、135 图标 32×32、2,907 帧） | 真实资产入 main | 审校 8.5 / P1×2（接入项） |
| 17 | `767dedc` | merge **i6-fonts-ui-assets**（bitmap 字体+Fusion Pixel OFL+9-slice+HUD 图标） | 字体/UI 资产 | 审校见报告 |
| 18 | `6e26b9f` | wb_net 用 `wb_api::HashCadence` | H-45/H-55 | — |
| 19 | `44de2d6` | arch-p0-types-unify（Phase/Q12/Command/Layer 单源） | H-46 | — |
| 20 | `8ac356d` | merge **perf/sim-tick-spike**（`TerrainDigestCache` 按 chunk revision 缓存 cadence 状态哈希） | 性能尖峰修复（未复测） | — |
| 21 | `b364a6e` | merge content-alignment-fix（只读 `PowerHandler` 契约/内容对齐 P0×4/P1×5） | 内容-引擎对齐 | — |
| 22 | `6362339` | merge **fix/patrol-e-r2**（D44 门禁同步、CI/verify 修复） | H-53/H-60 FIXED | — |
| 23 | `cc376d6` + `d12b3fd` | merge **v0-T1-seg-encoding**（`wb_api::save::seg` 段记录下沉） | T1 完成（G-04） | 2148/0/16 |
| 24 | `49924ed` | merge **fix/simroot-p1-fix**（`ports.rs`：`GameSession`/`SessionSaveSource`/`SessionDriver` for `SimSession`、`WeatherSystem`、chronicle、`terrain_snap`、`drain_due_into`） | **M1 完成**；main 首次有 `impl GameSession for SimSession` | 2172/0/16（+24） |
| 25 | `112b557` + `feae086` + `a4a75f9` | merge **V0-12 HUD panels**（顶栏/底栏/速度条/toast/观察器/编年史/存读档/神力选择器/小地图 + 7 张截图） | **V0-P04/06/07/09/10/12 UI** | 2199/0/16（wb_app lib 74） |
| 26 | `78c5320` + `4f5525d` | merge **arch-p0-passgrid-merge**（Layer/Cell/FieldLayer/TimeConsts 统一）+ clippy 修复 | H-05 收尾 | **2203/0/16**（74 bins，最后全绿快照） |
| 27 | `9933317` | merge **fix/patrol-d-r2**（SimConfig 上界、goldens、restore target_tick、O(n²) 解析器、expect/panic 红线；冲突 `session/host.rs`、`session/mod.rs`、`session_root.rs`） | H-59 FIXED | **未复验**（无合并报告） |

> 说明：r2 建议的「Iter-0b 收口波 8 分支」中，`v0-01`、`arch-passgrid`、`i6-powers-handlers`、`i5-first-screen`、`i6-real-assets-a1`、`i0-verify-entry`（verify.mjs 随 v0-18 入 main）已落地；`i6-realdriver` 被 main 现有 `RealDriver` + T7 取代（废弃）；`i6-audio-kira` 仍未合（V0 非阻塞，FHE-T18 归 V1）。

### 1.2 main（`9933317`）只读树事实

| 区域 | 事实（`git ls-tree`/`git grep HEAD`） | 对 V0 判定 |
|---|---|---|
| `wb_sim::session` | 8 文件：`bootstrap.rs`、`host.rs`、`mod.rs`、`ports.rs`、`save.rs`、`systems.rs`、`tick.rs`、`view_source.rs`；**无 `save_v0.rs`/`restore.rs`/`chronicle_bridge.rs`** | T2/T4 未合 |
| `SimSession` trait 实现 | `ports.rs:109 impl GameSession for SimSession`；`:230 impl SessionSaveSource for SimSession`（`write_sections` **只写 `SECTION_WORLD_STATE`(16) 回放载荷**；`terrain()` 给 18A 平面）；`:313 impl SessionDriver for SimSessionDriver`（`new_session` 映射配置；`restore_session` 读段 16） | 会话端口已通；真实分段/恢复未通（T2） |
| `world_hash` | `host.rs:1158 h.update(b"WB-SIM-WORLD-v1")`；无 `compose_world_hash`/`WBH2` 调用 | G-02 未闭（T2） |
| Fauna | `wb_sim/src/fauna/` 在 main；`session/` 内**无** `FaunaSystem` 注册（仅 `bootstrap.rs`/`host.rs` 注释说待接）；`bootstrap.rs:793 InitialFauna` 仍为过渡结构 | T5 未合 |
| Powers | `wb_sim/src/powers/` 7 文件（52 metas/12 handlers/40 placeholder/`PowerRuntime`/`State`/Undo）；`session/` 内仅 `PowerHost::apply_power` 占位（`host.rs:1537-1548`，暂存 `PowerOp`），**无 `PowerRuntime`/`PowerRegistry` 接入** | T6 未合；神力玩家效果未通 |
| 编年史 | `SimSession.chronicle: SimChronicle`（`host.rs:414-416`）、每 tick `ingest_story`（`host.rs:1319-1332`）；`session/tick.rs` **未调用** `recorder.rs` 的 `record_*`（grep 0 命中） | 生产者桥未合（T4） |
| 内容包 | `wb_sim/src/content/{bundle,tables,mod}.rs` 在 main；`SessionDriver::new_session` 接收 `Arc<dyn ContentSource>` 但未用；无 `new_from_bundle`/`new_session_with_bundle` | T3 未合 |
| `wb_headless` | 子命令：`scenario, bench, gen-progress, longrun, soak, list, version, help`（**无** `validate-content`/`replay`/`gen`/`map-preview`）；`RealDriver` 处理 `SetSpeed/Pause/Resume` + 神力类命令，其余（`Bootstrap/Save/Load` 等）→ `CommandIgnored`；`runner.rs:242-251` 对 `requires_driver` 断言记 `pending_requirements`；`scenario_runner.rs:577 driver_capabilities` 返回 `&[]` | V0-P17 部分；T7 未合 |
| `wb_app` | 默认 feature `bevy_view`；依赖 `wb_core/wb_api/wb_world/wb_sim/wb_save/wb_render`（D44 白名单已含）；**bevy features 无 `bevy_ui/bevy_text`**（自绘 CPU UI：`UiBackend`/`CpuUiBackend`） | UI 自绘可玩；与 bevy_ui 规划口径不同（记录） |
| `wb_app` 会话 | `wb_app/src/session/mod.rs:398 pub struct GameSession`（自造）；`from_gen`：真实生成 + `pick_centers` + `spawn_population(12)` + `sync_entities` + `log_world_created`；`step_tick` 调 `tick_life`/`movement_step`/`step_economy`/`tick_story`/`planning_phase_step`；**无** `FaunaSystem`/`WeatherSystem`/`PowerRuntime`/`SimSession`/`SessionBuilder`；`bridge.rs` 未被 `AppRuntime` 使用 | 双组合根；U40 ⑤⑥⑦ 受限 |
| `wb_app` 存档 | `SaveBuilder`/`SaveReader` + `TestEntity` + `AppSaveMeta`（最小 WBSV：地形+元数据+实体位置）；`restore_from_bytes`/`finish_restore` 按 seed 重演到保存 tick 并校验实体表与 `state_hash`；**无自动存档**；单槽 `save_path`（默认 `saves/slot1.wbsv`） | V0-P10/11/12 部分 |
| `wb_app` 神力/资产/天气 | `ui/powers.rs:10`「点击合法落点只记录待接线 toast，不伪造世界效果」；`default_atlas()` 程序化 512×512 图集（`assets/art` 未被 `wb_app` 加载）；`scene.rs:184` 光照相位按 tick 推导 `SunState::at_phase` + `SeasonTint::Summer` + `WeatherTint::CLEAR`（固定）；实体只画 `EntityKind::Person` | V0-P03/05/08 部分 |
| `wb_app` 观察器/编年史 | `app_shell.rs:907 build_inspector_vm`：id/sex/age/stage/action(walking\|idle)/health/mood/pos/home/settlement + 4 需求；**name/reason/target 缺失（显示 —，记 `missing_fields`）**；`panels/chronicle.rs` 读 `StoryState.log`（Genesis + 16 类 LifeEvent 映射 + 环境事件，240t 实测 37 条） | V0-P07/P09 部分 |
| `wb_app` CLI/截图 | `--screenshot-script hud\|screens`（**无 `v0`**）、`--headless`、`--screenshot-dir`、`--metrics`、`--save-path`、`--ticks`、`--size 512\|1024`、`--style`、`--seed`、`--frames`；**无 `--soak`、无 `--audio-null`、无 `--play`、无 `--shot-set`**；主菜单 4 项：新世界/继续/设置/退出（**无独立「读取」项**） | V0-P01/P14/P18 缺口 |
| 资产/内容/工具 | `assets/` 56（art 29 / fonts 13 / ui 14）；`content/` 153；`tools/art/{gen_assets.mjs,validate_assets.mjs,lib/*}`；`tools/ui_assets/*` | 真实资产已入 main 但未绑定 app |
| 截图 | `tests/screenshots/` flat 10 张（`01_main_menu.png` … `10_world_speed2_after_ticks.png`，约 21–943 KB）+ 7 张 `v0_12_01..07_*.png` + `v0_12_hud_metrics.json` + `v0_first_screen_metrics.json`；`tests/screenshots/v0/` 仅 `README.md`（0 PNG） | V0-P18 部分；`verify_v0 E.baselines_present` 仍 PENDING |
| 脚本/基准 | `scripts/{verify_v0.mjs,verify_v0.test.mjs,verify_v0,verify_v0.README.md,soak.mjs,verify.mjs,verify.config.json,verify.sh,verify.ps1,check_deps_gate.sh,check_unsafe_scan.sh}`；`docs/benchmarks/longrun_thresholds.json`（**无 `thresholds.json`**） | verify_v0 可跑；G 阶段部分 |
| CI | `.github/workflows/ci.yml` 含 stage-01…08（fmt/clippy、test、validate-content[auto-SKIP]、replay[auto-SKIP]、bench、gen-golden[auto-SKIP]、screenshots、deps/unsafe、rustdoc）；**未调用 `verify_v0.mjs`** | CI 在线状态未验证 |

### 1.3 未合分支与 worktree（观测末）

- `git branch --no-merged main` = **19 个**：`chore/hardening-s-batch-1`(455ef23)、`chore/hardening-s-batch-2`(f8c8c7d)、`feat/arch-ai-dsl-unify`(66ef19a)、`feat/content-registry-addendum`(c5ac439)、`feat/i0-verify-entry`(a4889f6)、`feat/i3-m5-custody-jobs-build`(256dbb5)、`feat/i6-audio-kira`(3510428)、`feat/i6-baseline`(ba33787)、`feat/i6-evo-observatory-p0`(536bb49)、`feat/i6-headless-validate-content`(f0ad109)、`feat/i6-perf-regress`(036b4bd)、`feat/i6-realdriver`(06f570d)、`feat/v0-08-slice-run`(c9acc18)、`feat/v0-10b-assets-bind`(99c987f)、`feat/v0-14-input-script`(6257bd1)、`feat/v0-16-verify-scaffold`(e1e2367)、`feat/v0-T2-session-save`(467f9bd)、`feat/v0-T3-content-bootstrap-driver`(1cc7f9f)、`feat/v0-T4-chronicle-producers`(86c62de)。
- `git worktree list` = **44**（含 main）。活跃 dirty（含 review/merge 临时树）：`tmp-review-aidsl-merge`(398)、`v0-app-three-merge`(51)、`v0-T2-session-save`(37)、`v0-T6a-powerruntime-borrow`(15)、`review-merge-t3`(14)、`_review-v014-merge`(13)、`v0-T5-fauna-save-view`(11)、`review-merge-t4`(11)、`_review-v008-merge`(9)、`v0-T7-real-scenario`(6)、`verify-v0-live`(5)、`hardening-s-batch-3`(4)、`_review-content-align-r2`(4)、`_patrol-d3-head`(3)、`review-probe-t3`(1)、`review-i3-m5-custody-tmp`(1)。其余约 28 个为 clean/陈旧 worktree（多为已合分支未清理：`i1-*`、`i3-wbsim`、`i3-wbpath`、`i4-*`、`i6-worldgen`、`fix-i0-contract`、`fix-toolchain`、`fix-patrol-d-r2` 等）。

### 1.4 与 r2 的问题对照（r2 P0/P1 关闭情况）

| r2 问题 | 现状（r3） |
|---|---|
| G-R2-P0-01 main 0/8 端到端 | 仍 0/8 端到端；但实现级 3 通 + 4 半通（§3） |
| G-R2-P0-02 v0-01 已审未合、合并倒挂 | 已合 `b0eeaf6` 并带动 25+ 合并；**关闭** |
| r2 P1：三套组合根并行 | 仍存在：`wb_sim::session::SimSession`（已实现 `GameSession` 等 4 trait，r2 后 `49924ed`）vs `wb_app::session::GameSession`（自造）；`wb_app/src/session/bridge.rs` 未使用 → **OPEN（T8d）** |
| r2 P1：i5-first-screen 越层/TestEntity 存档 | i5-first-screen 已合 `a074593`（D44 白名单已含 wb_world/wb_sim/wb_save）；app 仍用 `SaveBuilder`+`TestEntity`+重演（非 WbsvCodec）→ **部分 OPEN（T8d/T2）** |
| r2 P1：总账失准 | 基线/未合数已更新（`9933317`/19），但 §1–§6 状态滞后 r2 之后合并、§7.1 UI-SCR 计数不符、§7.2/§7.3 历史快照 → **部分 OPEN（§5）** |
| r2 P1：看板滞后 | `impl_tasks.csv`/`queue.md`/`game_merge_status.md` 仍滞后；ledger 已到 `9933317` → **部分 OPEN（§6.3）** |
| r2 P1：内容合了运行时读不到 | V0-04 ContentBundle 已合，但 `SessionDriver::new_session` 忽略 content、`wb_app` 用内置 `V0_POWERS`/不消费 ContentBundle → **OPEN（T3/T8d）** |
| r2 P1：D43 例外（batch2/wbnet） | 已合入；需在 D43 例外登记（本报告不重提） |
| r2 P1：m1/v0-slice 已合无审校 + 11 分支待审 | 合并列车中多数带审校摘要（v0-12/simroot/T1/real-assets extra 等）；v0-18/v0-16b/v0-05/v0-17/v0-03/v0-04/v0-06 的 review 摘要在 `synthesis/qa/` 可见（`impl-review-v0-03-04-17`、`v0-06-18`、`simroot-bootstrap` 等）→ 大体追认；`9933317` 合并报告待补 |
| r2 P2×5 | 未逐条复核（非阻塞） |

---

## 2. V0-P01…P18 验收矩阵刷新（main `9933317`）

> 状态定义（同 `V0_ACCEPTANCE_CHECKLIST`）：**已满足** = main 上有证据且全部验收条件已由可复跑命令/截图/审校确认；**部分** = main 已有组件/测试级/截图级证据，但玩家可见验收未成立或关键条件缺；**未满足** = 实现缺失或实测未达预算；**未运行** = 验收动作本身未执行。所有「部分/未满足/未运行」条目的 FHE 玩家验收均为 `[未运行]`。

### 2.1 逐条矩阵（18 条）

| ID | 验收要点 | 当前状态 | main 证据（`9933317`） | 缺口/阻塞 | 玩家验收 |
|---|---|---|---|---|---|
| **V0-P01** | 启动可玩构建→主菜单：继续/新世界/读取/设置/退出；≤3 s、不黑屏、中文正常 | **部分** | `wb_app` 默认 `bevy_view`；`AppShell` 四屏状态机（`state.rs`）；`screens/mod.rs` 主菜单 4 项（新世界/继续/设置/退出；无存档时继续禁用并给原因）；`assets/fonts`（Fusion Pixel+Noto 子集+bitmap8）在 main；截图 `tests/screenshots/01_main_menu.png`、`v0_12_screens_01_main_menu.png` | 缺独立「读取」菜单项；启动≤3 s 计时/FHE-T01 未跑；`01_main_menu.png` 未入 `tests/screenshots/v0/`；无人工/可玩审校 | `[未运行]` |
| **V0-P02** | 新世界页（种子默认 3271、1024²/512²、默认参数）+「开始」有生成进度 | **部分** | `screens/mod.rs` 新世界页（seed/size/style/preset/start/back）；`LoadJob` 17 步分帧生成进度（`session/mod.rs`）；`wb_headless gen-progress`（`6e43b77`）；截图 `02_new_world.png`、`03_loading.png`、`v0_12_screens_02/03` | spin-up 150 周期未实现（F-06，main grep `spin_up` 0）；FHE-T02 计时/Loading 冻结/125 ms 节流/Esc 取消未验；无规范基线 | `[未运行]` |
| **V0-P03** | 1024² 世界生成完成进入第一屏：≥8 类生境、植被、生物精灵、火种聚落 | **部分** | `wb_app::GameSession::from_gen` 调 `wb_world::worldgen::generate`（1024² Watershed 默认）；`scene.rs` 真实地形瓦片/装饰/人物；`WorldData` 实现 `WorldView`；截图 `04..08_*`（近/中/远/概览/2.0×）；`content/` 153 文件在 main；`assets/art` 29 文件在 main | **wb_app 仍用 `default_atlas()` 程序化图集，未绑定真实资产**（v0-10b 未合）；无动物精灵（无 fauna）；无火种户/聚落建筑（app 自造 `spawn_population(12)`，非 V0-05 `SessionBuilder`）；未消费 `ContentBundle`；无 content_hash 一致性测试（B-06）；无 artqa/美术审校 | `[未运行]` |
| **V0-P04** | 世界活着：HUD 年/季/日/时段+速度；1×/2×/5×/10×、暂停、逐步；实测倍率 | **部分（接近满足）** | `v0-12`（`112b557`）：`hud/top_bar.rs` 显示年-季-日 时:分/速度/暂停/tick/人口/实体/DC；`hud/speed_bar.rs` 暂停/逐步/1×/2×/5×/10×；`state.rs` 速度 1/2/5/10 + `TickClock`（`session/tick_clock.rs`）；`app_shell.rs` `speed_achieved`；截图 `v0_12_01_hud.png`、`06_paused`、`10_world_speed2_after_ticks.png`；wb_app 74 单测 | FHE-T10 脚本化输入（v0-14 未合，main 无 `--screenshot-script` 脚本回放）；规范基线/人工走查未做 | `[未运行]` |
| **V0-P05** | 昼夜与天气：四时段色偏可见；至少「雨」有视觉表现并影响湿度/火 | **部分** | `scene.rs:184-196` 按 tick 推导相位 → `SunState::at_phase` + `SeasonTint::Summer` + `WeatherTint::CLEAR`（`wb_render::lighting`）；`wb_sim::wx`（13 天气/14 灾害）在 main；`wb_world::edit` 在 main | 无四时段/夜景截图基线；**天气固定 CLEAR、无雨粒子/视觉、无运行期雨-火耦合可见证据**；`wb_app::GameSession` 不含 `WeatherSystem`；神力降雨未接线 | `[未运行]` |
| **V0-P06** | 生物有行为：见人/动物移动、觅食/吃、躲避/捕食、出生/死亡 ≥3 类 | **部分** | `wb_sim::fauna`（7 态机/8 物种/`FaunaSystem`/事件桥）在 main；`wb_app::GameSession::step_tick` 真实步进 `tick_life` + `movement_step`（人沿陆地移动）+ 生活事件 → 编年史（`panels/chronicle.rs` 注释：240t 37 条）；`wb_sim::life/ai/econ` 在 main | `wb_app` 不注册 `FaunaSystem`、无动物实体/精灵；`SimSession` 未注册 `FaunaSystem`（T5）；无 births/deaths 可见指标；`v0_slice` `births_observed/deaths_observed` 仍 pending（v0-08 分支 4 pending） | `[未运行]` |
| **V0-P07** | 观察器：点击任何个体显示 姓名/性别/年龄/动作/原因/目标/需求/健康/位置 | **部分** | `v0-12` `panels/inspector.rs` + `app_shell.rs:907 build_inspector_vm`：id/sex/age/stage/action(walking/idle)/health/mood/pos/home/settlement + 4 需求条 + 定位/跟随；截图 `v0_12_02_observer.png`；悬停提示条（`ui/widgets.rs` tip/tooltip） | **姓名/原因/目标三项缺失（—，`missing_fields`）**：`wb_sim::life::Person` 无姓名字段、无意图/工作系统；`EntityExtView` 未在 `SimSession` 实现（T5）；FHE-T11 未跑；无规范 `08_observer` 基线 | `[未运行]` |
| **V0-P08** | 神力 5 项：点燃/降雨/闪电/创造生物/祝福；预览圈、回执 toast、可见后果；非法落点被拒并说明原因 | **部分** | 内核：`wb_sim/src/powers/`（52 metas、12 handlers：raise/lower/rain/lightning_storm/fire/quake/meteor/spawn_person/heal/bless/curse/cancel_hazard、40 placeholder、`PowerRuntime`/`PowerState` 冷却/充能/信仰/Undo）；`content/powers.ron` 52；`wb_sim::wx`、`wb_world::edit`；UI：`panels/power_picker.rs` + `ui/powers.rs` 12 项 + `app_shell.rs:714 power_preview_at` 预览圈/合法性；截图 `v0_12_04_powers.png` | **wb_app 点击不写世界**（`ui/powers.rs:10` 明写「待接线 toast」）；`SimSession::PowerHost::apply_power` 仍占位暂存（`host.rs:1537`）；`PowerRuntime` 未接 `SimSession`（T6 未合）；无施放后世界变化/拒绝原因/冷却/撤销的玩家可见证据；`v0_slice powers_used` pending（v0-08 分支）；FHE-T04/05/07/12 未跑 | `[未运行]` |
| **V0-P09** | 编年史/事件面板：按时间列出生/死亡/神力/天气/世界创建等，可点定位，toast | **部分** | `wb_sim::story`（`4d45329`）+ `wb_sim::chronicle`（`SimChronicle`/`recorder`/`templates`）；`SimSession` 持有 `SimChronicle` 并每 tick `ingest_story`（`host.rs:414/1319`）；`wb_app` `panels/chronicle.rs` 读 `StoryState.log`（Genesis + 16 类 LifeEvent + 环境事件），4 档过滤/滚动/选中/定位；截图 `v0_12_03_chronicle.png` | `SimSession` 内**无事件生产者桥**（`record_*` 未调用，T4 未合）；`wb_app` 编年史用硬编码 17 条英文模板（v0-12 审校 P1-2 双源），未接 `SimChronicle`/`ChronicleView`/内容模板；无 `events.jsonl` 非空证据；FHE-T08 未跑 | `[未运行]` |
| **V0-P10** | 存档：手动保存到槽位、自动存档；显示成功与元数据（种子/时间/人口） | **部分** | `wb_app` `F5`/存读档面板 → `GameSession::save_to`（`wb_save::SaveBuilder` 最小 WBSV：地形+元数据+实体位置+`AppSaveMeta`）+ `SaveReader` 元数据（seed/tick/pop/bytes/date）；`panels/save_load.rs` + toast；`tests/save_roundtrip.rs::t0_f5_save_then_exit_and_continue_restores_same_hash`；截图 `v0_12_05_save.png`；`wb_save` 内核（WBSV/段/18A/18D/`WbsvCodec`/`SaveStore` 在 main） | **无自动存档**（`wb_app` 未接；`SimSession::bootstrap` 已排 `AUTO_SAVE` 时间轮并发 `Notice`，但无写档消费者）；单槽；app 不走 `WbsvCodec`/真实段；`SessionSaveSource` 在 main 只写段 16（T2）；FHE-T15 未跑 | `[未运行]` |
| **V0-P11** | 读档/继续：退回主菜单或重启→继续/读档→同一世界同一 tick；续跑 200 tick `world_hash` 一致（DA-06） | **部分** | `wb_app` 主菜单「继续」/存读档面板读取 → `LoadJob::restore_from_file` 分帧生成 + 重演到保存 tick + 校验实体表/`state_hash`（`finish_restore`）；`save_roundtrip` 测试通过（F5→退出→继续 `state_hash` 一致 + 续跑 20 tick）；`wb_headless` `sim_driver` 64²/4 人/30 tick 存读续跑 20 tick `state_hash` 一致 | app 为「重演恢复」而非真段恢复（1024² debug 约 1.2 s，交互走分帧）；无 1024² app 续跑 200 tick `world_hash` 证据；`v0_slice save_load_hash_eq` 在 main legacy runner pending（v0-08 分支实测通过未合）；T2/T7 未合；FHE-T16 未跑 | `[未运行]` |
| **V0-P12** | 存读档后人物、地形改动、神力冷却、事件日志都在（不是空世界） | **部分** | `wb_app` 重演恢复经 `state_hash` + 实体表逐项校验，间接覆盖生命/经济/故事/地形状态；`wb_sim` `SessionSaveSource` 段 16 回放 + 18A 地形；`wb_save` 真实段编解码测试在 main（`session_roundtrip`/`seg_compat`） | 无逐项状态比对 JSON（population/events/terrain/cooldowns）；app 无地形改动/神力冷却可存（神力未接线）；T2 真实分段/恢复未合；`v0_slice` 1024² 未运行 | `[未运行]` |
| **V0-P13** | 镜头：拖拽/键盘平移、滚轮连续缩放锚点保持、近景看清个体、远景全图/概览 | **部分** | `wb_render::camera`（`PixelCamera`/`SmoothZoom`/锚点，单测）；`wb_app` `bevy_main` 拖拽/滚轮/WASD + `state.rs` zoom 档；截图 `04..08`（1.0×/0.5×/0.25×/2.0×/概览）+ `v0_12_07_minimap_overview.png`；`hud/minimap.rs` | 无 `tests/screenshots/v0/` 近/中/远 3 档规范基线；无 FHE-T03「首帧近景 ≥16 px/格」计时证据；v0-14 脚本化输入未合（无法自动验锚点保持）；无人工走查 | `[未运行]` |
| **V0-P14** | 连续游玩 10 分钟（混合倍率、神力、缩放、面板、存读档）不崩、不卡死、无内存持续增长 | **未运行** | `wb_headless longrun`（`cf199bf`）可跑真实 `sim` 驱动 6000 tick（10 Hz 逻辑 600 s）；`scripts/soak.mjs`；`wb_headless/tests/longrun.rs` 8 项 | **`wb_app` 无 `--soak 600 --metrics`**（`verify_v0 F.app_soak` 必 PENDING）；无 10 分钟整机 soak 记录；无内存增长/RSS 证据（Windows 无头侧 `rss_supported=false`）；FHE-T09 未跑 | `[未运行]` |
| **V0-P15** | 1× ≥60 FPS、模拟单步 P95 ≤4 ms（1024²）、RSS ≤512 MiB | **未满足** | `wb_headless longrun` 真实 `sim` 实测（`docs/V0_18_SOAK_LONGRUN_REPORT.md` @ `a84e261` 基线）：512²/2000 tick P50 0.0175 / **P95 0.0375** / **P99 44.15** ms（FAIL，TIER-01 峰值 4 ms）；1024²/2000 tick P50 0.0213 / **P95 0.1485** / **P99 279.89** ms（FAIL，TIER-02 峰值 8 ms）；`gate_eligible=true`、panics=0、errors=0；gen 512² 269.7 ms / 1024² 2,659 ms；world_mem 4.04/16.16 MiB；`docs/benchmarks/longrun_thresholds.json` 在 main | **实测 P99 未达预算（约 2% tick 毫秒尖峰）**；`perf/sim-tick-spike`（`8ac356d`）合入后**未复测**；无 `wb_app` FPS/帧时间/RSS 实测；`i6-perf-regress`（`thresholds.json` + perf harness）未合；`wb_headless bench` 仍 ToyDriver（patrol-e r2 P1-R2-4） | `[未运行]`（整机 FPS/RSS） |
| **V0-P16** | 同 seed+同命令序列两次启动：`world_hash`/截图逐像素一致（同机） | **部分** | `wb_headless --dual`；`tests/sim_driver.rs::cli_driver_sim_runs_and_is_deterministic`（512²/2 tick 双跑 hash 一致）；`v0_scenarios.rs` toy 干跑；`wb_app` 截图双跑逐字节一致（v0-12 审校：7/7 PNG 逐字节一致；headless 双跑 7 图一致）；`save_roundtrip` 重演 `state_hash` 一致；`verify_v0 C.dual_run` 在 legacy 下 PASS（V0-16b 实测） | 1024² `v0_slice` 真驱双跑未在 main 跑通（T7）；截图逐像素容差对比（阶段 E）未跑；`dual_run_eq` 在 v0-08 分支需 ~57.6 s（逐 tick 全量 `state_hash`，`TerrainDigestCache` 合入后未复测）；FHE-Q9 未跑 | `[未运行]` |
| **V0-P17** | `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks …` 退出码 0，四类产物齐全 | **部分** | 场景文件 `v0_slice.ron`（19 断言）/`first-minute.ron`（13 断言）、`AssertionKind` 13 种、`scenario_runner`、`wb_scenario_check`、`RealDriver`（`53b5d43`/`3d59423`）；`wb_headless/tests/sim_driver.rs` `sim_smoke`（512²/2 tick 退出 0、5 件产物） | **main 的 `scenario` CLI 仍走 legacy `runner.rs`**：`requires_driver: real` 断言记 `pending_requirements`，exit 2；`RealDriver` 忽略 `Bootstrap/Save/Load`；`driver_capabilities` 返回 `&[]`；`v0_slice` 全量 1024²/240 tick 未在 main 跑通。未合分支 `v0-08` 实测：`v0_slice` **15 PASS/0 FAIL/4 PENDING**（bootstrap_population/births_observed/deaths_observed/powers_used），`first-minute` 11 PASS/2 PENDING；save@120→load→240 `world_hash` 逐字节一致（`25b52696…c1fb45`）、存档 4.61 MiB；但该分支基于 `53b5d43`，须由 T7 重做 | `[未运行]`（main 全量） |
| **V0-P18** | 截图矩阵子集（≥8 张：主菜单/新世界/近昼/近夜/中/远/神力效果/观察器/编年史/存档）入仓并过容差 | **部分** | `tests/screenshots/` flat 10 张（i5-first-screen）+ 7 张 `v0_12_*`（HUD/观察器/编年史/神力/存档/暂停/小地图）+ 2 份 metrics JSON（共 17 PNG）；`verify_v0` 阶段 E 的 `baseline_validation` 可校验 flat 回退图；`tools/art/validate_assets.mjs` 在 main | **`tests/screenshots/v0/` 0 张规范基线**（仅 README）→ `E.baselines_present` PENDING；缺近夜/神力效果/规范命名；**画面为程序化图集（非真实资产）**，v0-10b 分支（`99c987f`，含 `v0_10_*` 9 张 + 重录 `01..10`）未合；`wb_app` 无 `--screenshot-script v0`/`--shot-set` → `E.capture_compare` PENDING；无 artqa/美术审校 PASS | `[未运行]` |

### 2.2 统计与对比

| 口径 | r2（`3d59423`） | r3（`9933317`） | 变化 |
|---|---:|---:|---|
| 已满足 | 0 | **0** | 无（无一条走完玩家可见验收） |
| 部分 | 8（P03/04/06/08/10/11/16/17） | **16**（P01–P13、P16、P17、P18） | +8（P01/P02/P05/P07/P09/P12/P13/P18 由未满足/未运行升为部分） |
| 未满足 | 7（P01/02/05/07/09/13/18） | **1**（P15） | −6 |
| 未运行 | 3（P12/14/15） | **1**（P14） | −2（P15 变为「未满足（实测 FAIL）」；P12 有重演测试升为部分） |

### 2.3 四项出口判据

| 判据 | 状态 | main 证据 | 缺口 |
|---|---|---|---|
| **DA-06 确定性存档往返** | **部分** | ① app：`t0_f5_save_then_exit_and_continue_restores_same_hash`（F5→退出→继续→`state_hash` 一致 + 续跑 20 tick）；② `wb_headless/tests/sim_driver.rs` 64²/4 人/30 tick 存→读→续 20 tick `state_hash` 一致 + 1 字节损坏拒载；③ `wb_save` `WbsvCodec`/`SaveStore` 真实段编解码（`4cf6d20`，`session_roundtrip`/`seg_compat`）；④ `SimSession::SessionSaveSource` 段 16 回放 + 18A `terrain()`（`49924ed`）；⑤ v0-08 分支（未合）实测 `save@120→load@121→240` 终态 `world_hash` 逐字节一致、存档 4.61 MiB | `SimSession` 未写真实段 5/6/7/8/11/14/16(16B/16C)/18（T2）；`world_hash` 非 `WBH2`（`host.rs:1158`）；`RealDriver` 忽略 `Save/Load`（T7）；main 无 1024² `v0_slice` DA-06 实测；≤8 MiB@1024² 真实生成器地形未在 main 验证；app 存档非真实段（重演） |
| **artqa（美术自动闸+底线）** | **部分** | `assets/art` 29 文件（`f90f873`/`7241d83`：101/101 物种、5 人形 base、135 图标 32×32、fx、7 页 2,907 帧、13.75 MiB ≤16 MiB low）；`tools/art/validate_assets.mjs`（12 组 PASS）；`i6-real-assets-a1-extra` 审校 8.5/10、自写独立脚本 0 FAIL/0 WARN（2,907 帧唯一 hash、盘外色 0、非二值 α 0、390/390 角块）；字体 OFL/CREDITS/SOURCES 在 `assets/fonts/` | `wb_app` 仍 `default_atlas()`（未绑定真实资产，v0-10b 未合）；独立 artqa 未在现行 main 复跑（r1 的 FAIL 17 基于 `9061d24`，extra 审校称已修 P1×4，但需复跑确认）；无 `artqa` 命名工具入 `game/tools/`（仅 `validate_assets.mjs`）；7 页 vs 4 逻辑页、利用率 <75%、`creatures` 页 1024×2048 超 low 页维（P2）；无美术审校 PASS |
| **可玩审校（D40）** | **未运行** | 无 `playability-review-m9*.md`、无 `playtest-wave-*` | 需 V0-P 证据齐 + `verify_v0` 全绿后派独立审校 |
| **U39 巡检 P0/P1 关闭** | **部分** | ledger 已到 `9933317`；H-01/05/07/14/20/58/59/60 FIXED/VERIFIED；r2 阻塞 18 条中多数已 FIXED；r3 巡检在飞（patrol-g-r3 本报告、patrol-c-r3、verify-v0-live 等） | 无 `synthesis/ops/patrols/deep-m9-*.md`（目录不存在）；Deep 巡检未运行；H-64 FIXING（T2–T8d 接线）、H-65 OPEN/FIXING（r3 审校/巡检）、H-66 非 V0 在飞；可玩阻塞项需逐条复验后签 VERIFIED |

### 2.4 M9 出口 11 条对照（`V0_PLAYABLE_SLICE.md` §7.1）

| # | 出口条件 | 状态 | 说明 |
|---:|---|---|---|
| 1 | V0-P01…P18 全部 PASS | **未满足** | 0 已满足 / 16 部分 / 1 未满足 / 1 未运行 |
| 2 | 无头验收 `v0_slice` 退出 0、四类产物、双跑一致、save@120→load→240 | **部分** | 框架+RealDriver 在 main；main legacy 路径 exit 2；v0-08 分支 15/19 未合；T2/T3/T4/T5/T6/T7 在飞 |
| 3 | 客户端可玩构建全流程脚本通过并产出 ≥8 张基线截图；无 DemoWorld 发布路径 | **部分** | `bevy_main` 走 `AppRuntime`（真实生成/模拟）；`DemoWorld` 仅 `--smoke`/单测；有 17 张 flat 截图；但 `tests/screenshots/v0/` 0 张规范基线、无 `--screenshot-script v0` 全流程脚本（v0-14 未合）、画面为程序化图集 |
| 4 | 稳定性与性能：10 min soak 无 panic/卡死、RSS ≤512 MiB、1× ≥60 FPS、step P95 ≤4 ms | **未运行/未满足** | 无 `wb_app --soak 600`；无整机 FPS/RSS；headless real 实测 P99 FAIL（512² 44 ms / 1024² 280 ms，待复测） |
| 5 | 确定性：双跑 hash/截图一致；UI/音频/渲染不改 `world_hash` | **部分** | 小场景/API/app 截图一致有证据；1024² 真驱双跑+截图容差未跑 |
| 6 | 画面与资产：V0 最低可接受资产集过 artqa；首屏过美术审校 | **部分** | 资产+校验脚本在 main；app 未绑定；artqa/美术审校未在 main 复跑 |
| 7 | 架构与可替换性：12 端口真实+Mock/Null；`wb_app`/`wb_headless` 共用 `wb_sim::session`；无越层；替换演练 | **部分** | `SimSession` 实现 4 trait；`wb_headless` 用 `RealDriver` 包装 `SimSession`；**`wb_app` 仍自造 `GameSession`**；替换演练未跑（`NullUiBackend` 有，12 端口演练缺） |
| 8 | 独立可玩审校 PASS | **未运行** | — |
| 9 | U39 Deep 巡检关闭 P0=0、P1 FIXED/WONTFIX/DEFERRED | **未运行/部分** | 无 Deep 报告；台账部分关闭 |
| 10 | 状态回填 + tag `m9-v0-playable` + 双仓推送 | **部分** | 总账基线已更新（`9933317`/19）；`impl_tasks.csv`/`queue.md`/`game_merge_status.md` 滞后；tag 未打；推送逐波进行 |
| 11 | PL-12 门：V0 前不进入内容量产/多地图/多篇章 | **进行中** | 冻结 24 条仍守；content batch2 已作为数据合入（D43 例外） |

### 2.5 FHE-T 子集（M9 必测 13 条 + `[V1]` 7 条）

- 口径按 `FHE_ONBOARDING_SPEC.md` §0.0：M9 必测 = **FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16**；`[V1]` = T06/T13/T14/T17/T18/T19/T20。
- **当前状态：13 条 M9 必测全部 `[未运行]`**（`synthesis/qa/` 无 `playtest-wave-*`、`walkthrough/`；`game` 无 `docs/evidence/`、无 `fhe_first_frame.png`）。
- 已有自动化/半自动化前置：
  - T01：主菜单/中文字体资产在 main；无启动计时（`--screenshot-script` 可记录但未出 `startup_ms`）。
  - T02：17 步生成进度/Loading 在 main；spin-up 150 缺；无 ≤3 s 计时。
  - T03：真实生成/个体移动/编年史在 app；无 `display_count_equals_roster` 断言；无首帧截图入 `docs/evidence/screens/`；无动物。
  - T04/T05：神力选择器/预览/拒绝 toast 在 UI；施放效果未接线（T6/T8d）；`powers_used`/`powers_refused` 在 main 无真驱证据。
  - T07：合法/非法反馈矩阵未自动化（v0-14 脚本未合；`ui/powers.rs` 待接线）。
  - T08：app 编年史最小生产者+面板（240t 37 条）；`SimSession` 生产者桥 T4 未合；600 tick 首条未在 main 验证。
  - T09：`wb_app --soak 600` 缺失；`longrun` 有（真实驱动但预算 FAIL）。
  - T10：`TickClock` 单测在 app；无脚本化输入（v0-14 未合）。
  - T11：观察器七问中姓名/原因/目标缺；悬停提示条实现；F 跟随实现。
  - T12：`PowerRuntime::undo` 在 main；app Ctrl+Z 未接线。
  - T15：app 手动存档（F5）+ 元数据；自动存档缺；无 30 min 走查。
  - T16：app F5→退出→继续 `state_hash` 一致测试通过（重演）；无 400 tick/1 字节损坏/≤8 MiB@1024² 的 app 级证据；`v0_slice` DA-06 仅分支。
- `[V1]` 7 条：T13（12 步教学）、T14（官方场景汇总）、T17（5 人走查）、T18（音频 Null——`i6-audio-kira` 未合、app 无 `--audio-null`）、T19（无障碍/本地化全量）、T20（汇总）均 `[未运行]`；T06 前置断言分别由 T03/T04/T05/T07/T08/T11 覆盖（均未运行）。

### 2.6 本轮 V0-P 小结

- **从「未合」到「在 main」的关键跃迁**：V0-P01/P02/P03/P04/P05/P07/P09/P10/P11/P12/P13/P18 的实现主体已在 main（first-screen + v0-12 + bootstrap + chronicle + save + assets + fonts）；V0-P06/P08 的**内核**在 main（fauna、powers、wx、edit），但**未接入玩家构建**；V0-P14/P15 只有无头长跑工具且性能未达预算；V0-P17 缺真驱 scenario 接线（T7）。
- **仍缺「最后一公里」**：① `wb_app` 消费 `SimSession`（T8d）；② 神力/fauna/天气/自动存档接入 app；③ 真实资产绑定 app（v0-10b）；④ `wb_headless` real_scenario（T7）；⑤ 规范截图基线 + artqa/美术审校 + FHE 试玩；⑥ 性能复测/修复。

---

## 3. U40 八步闭环当前真实状态（main `9933317`）

> U40 真可玩闭环：① 新游戏 → ② 生成世界 → ③ 看到画面 → ④ 时间流动 → ⑤ 生物活动 → ⑥ 玩家干预 → ⑦ 存读档 → ⑧ 连续游玩循环。
> 判定分两层：**端到端 PASS**（`verify_v0` 全绿/FHE 试玩/独立可玩审校确认）与**实现级**（main 源码 + 测试 + 截图证据，按「通 / 半通 / 未通」）。r2 时端到端 0/8、实现级 0 通 + 3 半通（②⑤⑦）。

### 3.1 八步逐项

| 步 | 闭环环节 | 实现级状态 | main 证据（`9933317`） | 缺口/为何未通 |
|---:|---|---|---|---|
| ① | **新游戏入口**（主菜单→新世界→开始） | **通** | `wb_app` 默认 `bevy_view` 启动进 `AppShell` 主菜单（`screens/mod.rs`：新世界/继续/设置/退出；无存档继续禁用+原因）；新世界页（seed 默认 3271、512/1024、style、preset、开始/返回）；`state.rs` 状态机 `Menu→NewWorld→Loading→World`；截图 `01_main_menu.png`/`02_new_world.png`/`v0_12_screens_01/02`；`state.rs` 单测 | 缺独立「读取」菜单项；启动≤3 s 计时（FHE-T01）与人工试玩未运行；`settings` 为占位；无 `tests/screenshots/v0/01_*.png` 规范基线 |
| ② | **生成世界**（17 步生成 + 进度） | **通** | `GameSession::from_gen` 真实调 `wb_world::worldgen::generate`（1024² Watershed 默认）；`LoadJob` 17 步分帧（`STEP_COUNT/STEP_NAMES`，Loading 进度不冻结）；`wb_headless gen-progress`（`6e43b77`）；`wb_sim::session::bootstrap::SessionBuilder`（V0-05，`5d1bc45`）在 main（火种站点/户/成人/初始动物） | **wb_app 未用 `SessionBuilder`**（自己 `pick_centers`+`spawn_population(12)`），无火种 2–4 处×3–6 户×2 成人/预热 150（F-06）；`wb_headless gen`/`map-preview` 缺失（F-11）；无 `wb_headless gen` vs `wb_app` `content_hash` 一致性测试（B-06）；FHE-T02 未跑 |
| ③ | **看到画面**（真实地形+植被+生物精灵+聚落，像游戏） | **半通** | 真实 1024² 地形渲染（`scene.rs` 瓦片/装饰/人物 + `WorldView`）；相机/缩放（1.0×/0.5×/0.25×/2.0×/概览）；HUD 顶底栏；10 张首屏截图 + 7 张 v0-12 截图（`04_world_hud_z1.png` 等 257 KB/943 KB 等）；`bevy_main` 走真实 `AppRuntime` | **画面仍是程序化 `default_atlas()` 图集**（v0-10b `99c987f` 未合；`assets/art` 未被加载）；**无动物精灵**（无 fauna）；**无聚落建筑/火种户**（只有人物）；无真实资产视觉审校/artqa；无规范 `tests/screenshots/v0/03_world_near_day.png` 等 |
| ④ | **时间流动**（1×/2×/5×/10×、暂停、逐步、HUD 时钟） | **通** | `AppRuntime` 持有 `TickClock`（`session/tick_clock.rs`，10 Hz×倍速、`MAX_CATCHUP`）；`state.rs` 速度档 1/2/5/10；`hud/speed_bar.rs` 暂停/逐步/倍率；`hud/top_bar.rs` 年-季-日 时:分 + tick；`app_shell.rs` `speed_achieved`；截图 `v0_12_01_hud.png`/`06_paused.png`/`10_world_speed2_after_ticks.png`；wb_app 74 单测 | 无 v0-14 脚本化输入（`--screenshot-script` 仅 `hud|screens`，非 JSON 脚本），FHE-T10 未跑；无规范基线 |
| ⑤ | **生物活动**（人/动物移动、觅食、躲避/捕食、出生/死亡 ≥3 类） | **半通** | `GameSession::step_tick` 真实调用 `tick_life`（需求/健康/生老病死/关系）+ `movement_step`（地形可走性 + 确定性随机流移动）+ `step_economy` + `tick_story` + `planning_phase_step`；`sync_entities` → `scene.rs` 渲染人物；编年史收到 16 类 LifeEvent（240t 37 条，v0-12 审校实测）；`wb_sim::fauna`（7 态机/8 物种/`FaunaSystem`）在 main | `wb_app` **不注册 `FaunaSystem`**（无动物个体/动物行为/动物精灵）；`SimSession` 未注册 `FaunaSystem`（T5 未合）；`wb_app` 无天气/灾害（无 `WeatherSystem`）；无 births/deaths 指标证据（`v0_slice` `births_observed/deaths_observed` 仍 pending）；FHE-T03/T06 未跑 |
| ⑥ | **玩家干预**（神力 5–12 项：点燃/降雨/闪电/投放/祝福/陨石等） | **半通** | 内核：`wb_sim/src/powers/`（`b4563fb`：52 metas、12 demo handlers、40 placeholder、`PowerRuntime`/`PowerState` 冷却·充能·信仰/Undo）；`content/powers.ron` 52；`wb_sim::wx`、`wb_world::edit`；UI：`panels/power_picker.rs`（12 项 2×6）、`ui/powers.rs`（`V0_POWERS` 内置 12）、`app_shell.rs:714 power_preview_at`（合法/拒绝预览）、底栏投放/神力工具组、toast；截图 `v0_12_04_powers.png` | **点击不写世界**：`ui/powers.rs:10`「`CommandKind::Power` 属 V0-07，本分支未接入，点击合法落点只记录待接线 toast，不伪造世界效果」；`SimSession::PowerHost::apply_power` 占位暂存（`host.rs:1537`）；`PowerRuntime` 未接 `SimSession`（T6 未合）；app 未消费 `PowerRuntime`；无施放后果/拒绝原因/冷却/撤销玩家可见证据；`v0_slice powers_used` 仅 v0-08 分支（pending）；FHE-T04/05/07/12 未跑 |
| ⑦ | **存读档**（F5 保存、继续/读取、同 tick、DA-06） | **半通** | `wb_app`：F5/存读档面板 → `GameSession::save_to`（`SaveBuilder` 最小 WBSV：地形+元数据+实体位置+`AppSaveMeta`）；`SaveReader` 元数据（seed/tick/pop/bytes/date）；`LoadJob::restore_from_file` 分帧生成+重演到保存 tick+校验实体表/`state_hash`；`tests/save_roundtrip.rs::t0_f5_save_then_exit_and_continue_restores_same_hash` 通过；截图 `v0_12_05_save.png`；`wb_save` 内核（`4cf6d20`）与 `SimSession::SessionSaveSource`（段 16 回放+18A）在 main | 无自动存档（`wb_app` 未接；`SimSession` 仅排 `AUTO_SAVE` Notice 无写档）；单槽；app 不走 `WbsvCodec`/真实段（重演恢复，1024² debug ~1.2 s）；`wb_headless` `RealDriver` 忽略 `Save/Load`（T7）；`SimSession` 真实段恢复 T2 未合；1024² `v0_slice` save@120→load→240 仅 v0-08 分支实测；`sim_driver` 64² API 往返；FHE-T15/T16 未跑 |
| ⑧ | **连续游玩循环**（可反复游玩、10 分钟 soak、不崩不卡、循环回主菜单） | **未通/未验证** | 状态机支持 World→MainMenu（退出/返回）；`bevy_main` 交互主循环（拖拽/滚轮/WASD/速度/暂停/F5）；`wb_headless longrun` 真实驱动可长跑（无 panic/error，但 P99 预算 FAIL） | 无 `wb_app --soak 600 --metrics`（`--soak` 缺失）；无 10 分钟整机记录；无自动存档；神力无效、无动物/天气；`verify_v0` 未全绿；无 `playtest-wave-*`/FHE/独立可玩审校；无 `docs/evidence/`；**故端到端 0/8** |

### 3.2 端到端与实现级判定

- **端到端 PASS：0/8**（与 r2 相同；本轮仍无 `verify_v0` 全绿、无 FHE 试玩、无独立可玩审校）。
- **实现级：3 通（①②④）+ 4 半通（③⑤⑥⑦）+ 1 未通（⑧）**。相对 r2（0 通 / 3 半通 ②⑤⑦）：①③④⑥ 从「未通/半通」推进（①②④ 通、③⑥ 半通），⑤⑦ 仍半通但实现主体已从「分支/测试级」升到「main app 内可运行」。
- 说明：本判定按「main 可运行链路」给出，**不等于验收通过**；V0 验收要求玩家可见证据（截图基线/FHE/verify_v0/审校），故 V0-P 仍 0 已满足。

### 3.3 双组合根 / 双栈问题（U40 ⑥⑧ 的结构性根因）

- 栈 A（内核组合根，`49924ed` 起）：`wb_sim::session::SimSession` 实现 `wb_api::session::GameSession`/`SessionSaveSource`/`SessionDriver`，含 `SimSessionDriver`/`WeatherSystem`/`SimChronicle`/`terrain_snap`；`wb_headless::RealDriver` 包装它（`--driver sim|real`）。**缺**：FaunaSystem 注册（T5）、PowerRuntime 接线（T6）、真实段存档/WBH2（T2）、内容 bundle（T3）、编年史生产者（T4）。
- 栈 B（应用自造组合根，`a074593` 起）：`wb_app::session::GameSession`（字段 `world: WorldData, life, econ, story, ai, scheduler, budget, tick, centers, …`），直接调 `wb_sim` 子系统 + 自写 `movement_step` 胶水；`SessionBridge`/`SessionPort`（`session/bridge.rs`）未被 `AppRuntime` 使用；`TickClock` 在 `wb_app` 与 `wb_api` 各一份。
- 后果：内核已合的 `powers/fauna/wx/chronicle/ContentBundle/WbsvCodec` 在玩家构建中**不可达**；`v0_slice`（栈 A）与 `wb_app`（栈 B）各证各的，`v0_slice` 19/19 不能直接证明玩家可玩；双栈越晚收敛，T8d 的改动面越大（v0-12 审校 P1-1/P1-2/P1-3 已指出）。
- 建议：T8d 以 `AppSession { inner: SimSession }`（或 `Box<dyn GameSession>`）+ `WorldData` 视图薄适配落地；在 T8d 前**冻结**在栈 B 上新增玩法功能（神力接线/fauna/自动存档/天气一律走 T8d），只允许 T3–T7 在栈 A 补齐能力。

---

## 4. V0 阻塞清单（对照 T1–T9 / M0–M5 与在飞任务）

### 4.1 T1–T9 状态表（观测末 2026-12-18 04:00 前后）

| 任务 | 计划内容 | 状态 | 证据（worktree/branch/commit/报告） | 剩余缺口 |
|---|---|---|---|---|
| **T1** | 段编码单源下沉 `wb_api::save::seg` | **已合（完成）** | `cc376d6` + `d12b3fd`；`docs/V0_T1_SEG_ENCODING_REPORT.md`；`seg_compat.rs` 4 测 + `seg_api.rs` 2 测；`wb_save` `pub use` 兼容 | 无（G-04 关闭）；T2 使用之 |
| **T2** | `SimSession` 真实段存档/恢复（段 5/6/7/8/11/14/16/18）+ `WBH2` world_hash | **WIP** | worktree `v0-T2-session-save` @ `467f9bd`（03:22 merge main；dirty 37，改动 `wb_api/save/seg.rs`、`wb_sim/{ai,life,econ,poli,command,budget,…}`、`session/*` 等）；未提交报告 | main 仍 `WB-SIM-WORLD-v1`（`host.rs:1158`）、`write_sections` 仅段 16、`restore_session` 只读段 16；G-02/G-03/G-13 未闭；需基于 main `9933317` 并集 T3/T4/T5/T6 字段后合入 |
| **T3** | 内容包/火种开局 `SessionDriver` 接线（`new_from_bundle`/`new_session_with_bundle`/`BootstrapConfig::from_session_config`/`BootstrapContent::from_bundle`/`real_driver_from_bundle`） | **已提交·待审/待合** | `1cc7f9f`（clean）；`docs/V0_T3_CONTENT_BOOTSTRAP_DRIVER_REPORT.md`；`ports.rs` 478 行、`tests/session_driver.rs` 601 行；`review-merge-t3` 预演中（dirty 14） | 基于 `f90f873`（早于 `49924ed` simroot-p1-fix）→ 与 main `ports.rs`/`session` 字段重叠，必须 rebase/并集；待审校结论与合并报告 |
| **T4** | 编年史生产者桥 + Fauna/Weather/Power/World 事件入账（`chronicle_bridge.rs`/`WeatherSystem`/`as_any`/`SessionEvent`） | **已提交·待审/待合** | `86c62de`（clean）；`docs/V0_T4_CHRONICLE_PRODUCERS_REPORT.md`；`chronicle_bridge.rs` 921 行、`systems.rs` +138、`tests/chronicle_session.rs` 1,145 行；`review-merge-t4` 预演中（dirty 11） | 基于 `f90f873`；与 T3（`ports.rs`/host/tick/systems）和 main `49924ed` 重叠（`WeatherSystem`/`session_events`/`chronicle` 字段已由 simroot 合入一部分）→ 需在 T3 之后并集；G-08 关闭以合入为准 |
| **T5** | FaunaSystem 进 `SimSession` + 存档/视图/事件（`entity_ext`/`resolve_name`/fauna 子区） | **WIP** | worktree `v0-T5-fauna-save-view` @ `4f5525d`（dirty 11）：新增 `fauna/snapshot.rs`、`tests/fauna_save_view.rs`；改 `fauna/{mod,state,system}`、`session/{host,systems,view_source}` | 未提交/未审；G-06/G-09/G-10 未闭；与 T6/T2 在 host/tick/systems 冲突 |
| **T6a** | `PowerRuntime` 借用化重构（去内嵌 `WorldMap/EditState/StoryState`） | **WIP** | worktree `v0-T6a-powerruntime-borrow` @ `f90f873`（dirty 15）：改 `powers/{mod,registry,runtime,tests}`、`session/{host,mod,systems,tick}`、`tests/{bootstrap,session_root,powers_world_hash}` | 基于 `f90f873`（落后 main 约 20 提交）；未提交/未审 |
| **T6** | `PowerSystem` 接 `SimSession` 阶段 1 + `PowerHandler` 委托 `PowerRuntime` + `CommandKind` 扩展编码 + `PowerState` 存档 | **未开工**（依赖 T6a 合入） | 无独立 worktree/提交 | G-11/G-12/G-13；`PowerHost::apply_power` 占位（`host.rs:1537`）；`session/save.rs` 命令编码需扩 |
| **T7** | `wb_headless` RealDriver/real_scenario 收编（`Bootstrap/Spawn/Save/Load/Keyframe`、`real_scenario.rs`、`--strict`、缓存 dual） | **WIP** | worktree `v0-T7-real-scenario` @ `4f5525d`（dirty 6，刚起步）；蓝本 `feat/v0-08-slice-run @ c9acc18`（`real_scenario.rs` 1,049 行、报告 `V0_08_SLICE_RUN_REPORT.md`，基于 `53b5d43` 未合）；`_review-v008-merge` 预演中（dirty 9） | 依赖 T2/T3/T4/T5/T6 接口冻结；main legacy runner 仍 pending；G-14 未闭 |
| **T8a** | 合 v0-12（HUD/面板/观察器/编年史/存读档/神力选择器/小地图） | **已合（完成）** | `112b557`（+ `feae086`/`a4a75f9` 测试修复）；`docs/V0_12_HUD_PANELS_REPORT.md`；7 张 `v0_12_*` 截图 + metrics | 审校 P1×5 中的双源（P1-2）/UI 抽象（P1-3）/面板遮挡小地图（P1-5）等以合并后状态为准，T8d 一并清理 |
| **T8b** | 合 v0-10b（真实像素资产绑定 `assets.rs`/`WorldArt`/重录截图） | **未合·进行中** | `feat/v0-10b-assets-bind @ 99c987f`（clean；审校 Conditional Pass 7.6/P1×4；fix 复验）；`v0-app-three-merge` dirty 51（合并预演中）；`_review-v014-merge` dirty 13 | 需与 v0-14 拆包并集、重录 `01..10` + `v0_10_*`；合入后 `default_atlas()` 仅测试用 |
| **T8c** | 拆包合 v0-14（`wb_app/src/input/**`、`session/script/**`、CLI 脚本、测试；裁掉旧基线非 app 文件） | **未合·进行中** | `feat/v0-14-input-script @ 6257bd1`（clean）；`v0-app-three-merge` 进行中 | 需严格拆包（只取 app 目录 + CLI/测试），不覆盖 main 的 M-14/PassGrid/V0-03 修复；合后 `--screenshot-script` 支持 JSON 脚本/v0 flow |
| **T8d** | `wb_app` 会话桥 + i18n（`AppSession` 退役自造 `GameSession`、接 `SimSession`/`ContentBundle`/`LocBundle`/`ChronicleView`/`EntityExtView`/`PowerRuntime`/`WbsvCodec`） | **未开工** | 无 worktree/提交；`wb_app/src/session/bridge.rs` 仍为未用端口 | 依赖 T2/T3/T5/T6；G-15/G-17；本项决定 U40 ⑥⑧ 与 V0-P06/07/08/09/10/11/12 |
| **T9** | 性能与验收收口（`--soak`、10 张规范基线、`verify_v0` 全绿、`i6-perf-regress`、阈值校准） | **部分** | 已合：perf `8ac356d`、v0-18 `cf199bf`、verify_v0 `bff651d`、`longrun_thresholds.json`；`verify-v0-live` 预演中（dirty 5）；`i6-perf-regress @ 036b4bd` 未合 | `wb_app --soak` 缺；`--screenshot-script v0`/`--shot-set` 缺；`tests/screenshots/v0/` 0 张；`docs/benchmarks/thresholds.json` 缺；`longrun` 预算 FAIL 未复测；G-18/G-19 |

**M 序列**：M0（powers 合入）✔ `b4563fb`；M1（simroot）✔ `49924ed`；M2（perf 并集）✔ `8ac356d`；M3（v0-12）✔ `112b557`；**M4（v0-10b）✖ 进行中**；**M5（v0-14 拆包）✖ 进行中**。

### 4.2 在飞/未合分支分类（19 个）

| 类别 | 分支 | 处置建议 |
|---|---|---|
| **V0 阻塞·在飞** | `feat/v0-T2-session-save`、`feat/v0-T3-content-bootstrap-driver`、`feat/v0-T4-chronicle-producers`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-08-slice-run`（T7 蓝本） | 唯一合并主线；按 T3→T4→(T5+T6a/T6)→T2→T7→app-three→T8d 顺序；每个合并前 G1–G10 + 审校/复验 + 合并报告 |
| **服务 V0 验收·可合** | `feat/i6-perf-regress`（`thresholds.json` 32 指标 + perf harness，150 behind，需 rebase）、`feat/i6-headless-validate-content`（`validate-content` CLI，84 behind，可补 `verify.mjs` stage-03 自动 SKIP） | 建议在 T9 前 rebase/审校合入；收益：G 阶段转 PASS、CI stage-03 激活 |
| **已废弃/被取代（可归档清理）** | `feat/v0-16-verify-scaffold`（已被 main `bff651d` 取代）、`feat/i6-realdriver`（被 main `RealDriver` + T7 取代）、`feat/i0-verify-entry`（verify.mjs/config 已随 v0-18 入 main；分支旧版 ci.yml 与 main 不同，勿直接合） | 归档/删除分支与 worktree；保留 `i0-verify-entry` 中未入 main 的 ci.yml 差异供 E 线复核（若需） |
| **非 V0/冻结（D43）** | `feat/i6-audio-kira`（FHE-T18 归 V1）、`feat/i6-baseline`、`feat/i6-evo-observatory-p0`、`feat/i3-m5-custody-jobs-build`、`feat/content-registry-addendum`、`feat/arch-ai-dsl-unify`、`chore/hardening-s-batch-1`、`chore/hardening-s-batch-2`、`chore/hardening-s-batch-3` | 按 D43 冻结：不新派、不占 V0 审校/合并槽；仅收尾入 backlog/V1；`hardening-s-batch-*` 可合并为 hardening backlog 台账项，暂停 worktree 占用 |

### 4.3 剩余最短路径（建议 7 步，按依赖排序）

1. **门禁确认（0.5 h 级）**：对 `9933317` 复跑 `cargo fmt --check` / `clippy --workspace --all-targets --locked -- -D warnings` / `cargo test --workspace --locked`（期望 ≥2203 passed）/ `scripts/check_deps_gate.sh` / `check_unsafe_scan.sh` / `RUSTDOCFLAGS=-D warnings cargo doc`；补 `merge-fix-patrol-d-r2-2026-12-18.md` 合并报告并推送 tag。**未绿前不要继续合 T3/T4。**
2. **T3 合入（内容/火种 SessionDriver）**：把 `1cc7f9f` rebase/并集到 main（与 `49924ed` 的 `ports.rs`/`WeatherSystem`/`session_config`/`chronicle` 字段并集；保留 main 的 `SimSessionDriver::restore_session` 语义与测试）；审校结论（`review-merge-t3`）→ 合入；验收 `cargo test -p wb_sim --test session_driver --test content_bundle --test bootstrap --test session_root` + `wb_headless` 回归。**出口**：G-05/G-07 关闭；`new_session_with_bundle` 可用；`real_driver_from_bundle` 可构造火种会话。
3. **T4 合入（编年史生产者桥 + WeatherSystem）**：在 T3 之上 rebase/并集（`chronicle_bridge.rs`/`session_events`/`WeatherSystem`/`as_any`）；审校（`review-merge-t4`）→ 合入；验收 `cargo test -p wb_sim --test chronicle_session --test chronicle_feed --test session_root`。**出口**：G-08 关闭；`SimSession::chronicle()` 在 600 tick 后非空且含创世/人生/神力/天气类别。
4. **T5 + T6a/T6 并集合入（fauna 进会话 + 神力进会话）**：T5（fauna 注册/存档/`entity_ext`/`resolve_name`）与 T6a（`PowerRuntime` 借用化）+ T6（`PowerSystem`/`PowerHost` 委托/命令编码/`PowerState` 存档）在 host/tick/systems 上冲突面大，建议同一批按并集合并；验收 `fauna_session`/`fauna_save_view`/`powers_session`/`powers_world_hash`/`behaviors`/`session_root`。**出口**：G-06/G-09/G-10/G-11/G-12/G-13 关闭；`v0_slice` 的 `births_observed/deaths_observed/powers_used` 可求值。
5. **T2 合入（真实段存档 + WBH2）**：在 T3–T6 稳定后的 `SimSession` 字段上落 `SessionSaveSource` 真实段（5/6/7/8/11/14/16(16B/16C)/18）+ `restore_from_loaded` + `world_hash` 改 `compose_world_hash`（`WBH2`）；验收：save@N→load→续跑 400 tick 终态 `world_hash` 逐字节一致、1 字节损坏拒载且原档不变、≤8 MiB@1024²（真实生成器地形）。**出口**：G-02/G-03 关闭；DA-06 从「部分」走向「满足（无头）」。
6. **T7 合入（RealDriver/real_scenario）**：以 `v0-08` 为蓝本改走 `SimSessionDriver`/`GameSession`，映射 `Bootstrap/Spawn/Save/Load/Keyframe`，移植 `real_scenario.rs` 与断言求值；验收 `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` → **19/19 PASS、0 PENDING、exit 0**；`first-minute` 13/13；`--strict` exit 0；双跑一致且 <10 s（`state_hash` 缓存/检查点）。**出口**：G-14 关闭；V0-P17/P11/P12/P16 获得 main 级真驱证据。
7. **app 三合 + T8d + T9 + 验收**：先合 `v0-app-three-merge`（v0-10b + v0-14 拆包；重录 `01..10` + `v0_10_*`；`--screenshot-script` 支持 JSON/v0 flow），再派 T8d（`AppSession`→`SimSession`、退役自造 `GameSession`、`ContentBundle`/`LocBundle`/`ChronicleView`/`EntityExtView`/`PowerRuntime`/`WbsvCodec` 接入、自动存档、神力/fauna/天气渲染）；T9：`wb_app --soak 600 --metrics`、`--screenshot-script v0` 产出 `tests/screenshots/v0/` 10 张基线、`i6-perf-regress` 合入（`thresholds.json`）、`longrun` 512²/1024² 复测（`8ac356d` 后）、`verify_v0` A–G 全 PASS；随后 `playtest-wave-1`（FHE-T01…T16 子集）、artqa/美术审校、独立可玩审校、Deep 巡检 → M9。

> 估算：T3/T4 审校合并 1 轮；T5/T6 并集 1–2 轮；T2 1–2 轮；T7 1–2 轮；app 三合 + T8d 2 轮；T9 + 试玩 1–2 轮。最短路径约 **4–6 个波次**（若并行 T5/T6a/T7 起步与 app 三合，可压缩）。

### 4.4 关键风险与校准点

1. **性能门禁 FAIL（最高）**：`docs/V0_18_SOAK_LONGRUN_REPORT.md` 真实 `sim` 驱动：512² P99 44.15 ms（>4 ms 峰值线）、1024² P99 279.89 ms（>8 ms 峰值线），P95 远低于预算；约 2% tick 出现毫秒尖峰（`due_systems=114,415/2000 tick`；`tick_debt` 40/41 tick）。`perf/sim-tick-spike`（`8ac356d`）只缓存 cadence 状态哈希（每 50/400 tick），**未复测**；`verify_v0 F.longrun` 会在 main 真跑 `longrun --size 512 --ticks 2000 --driver auto`，若仍 FAIL → 整体 exit 1。必须由 T9/verify-v0-live 实跑并定位（周期系统：WeatherSystem/StorySystem/EconSystem/StateHash cadence；或按 R8 调整 cadence 口径）。
2. **T3/T4 基线落后**：二者基于 `f90f873`（`49924ed` 之前），各自带 `ports.rs`/`WeatherSystem`/`session` 字段；直接 merge 会产生重复定义/语义分叉（如 `SessionSaveSource` 段 16 vs 真实段、`chronicle` 字段类型）。必须先并集到 main `9933317` 版本再合；`review-merge-t3/t4` 正在做预演，需以合并后 `cargo test --workspace --locked` 绿为准。
3. **双组合根返工**：`wb_app` 自造 `GameSession` 与 `SimSession` 并存；v0-10b/v0-14 合并时若继续在自造会话上叠功能，T8d 需重写 app_shell/panels/session 多处（v0-12 审校 P1-1/P1-2/P1-3 已提示）。建议 T8d 前冻结栈 B 新功能。
4. **内容/资产在 main 但不可达**：`content/` 153 文件、`assets/art` 29 文件、`content/powers.ron` 52 条、`assets/fonts` 已在 main，但 `wb_app` 用内置 `V0_POWERS`/`default_atlas()`、不读 `ContentBundle`；须在 T8d（内容/神力/物种名/本地化）与 v0-10b（资产）落地，否则 V0-P03/P08/artqa 无法满足。
5. **`v0_slice` 场景校准**：v0-08 分支 `v0_slice` 4 项 pending 中 `births_observed`（240 tick 内自然出生）可能仍为 0（接线计划 R5）；T7 后若仍 0，须按主进程批准的「场景校准」（扩展候选事件/调 tick/火种配孕）留据，不得伪造。
6. **verify_v0 校准**：`B.scenario_run` 依赖 `scenario_runner_wired`（help 含 `built-in scenario files`）与断言真实求值；`C.save_resume_hash` 期望 `--save/--load` 或场景 `Save/Load`（T7 需对齐脚本）；`E.baselines_present` 只认 `tests/screenshots/v0/*.png`（≥8）；`E.capture_compare` 期望 `--screenshot-script v0`/`--shot-set`；`F.app_soak` 期望 `wb_app --soak`；`G.thresholds` 期望 `docs/benchmarks/thresholds.json`（i6-perf-regress）。T9 前逐项对齐。
7. **CI 在线未验**：`ci.yml` 已含 8+ stage，但未调用 `verify_v0.mjs`；Actions 在线 run 状态本轮未查（只读、未联网）；合并门禁需在本地复跑并在合并报告记录 CI 状态（patrol-e r2 P1-R2-6）。

---

## 5. 需求总账（GAME_DEV_REQUIREMENTS）状态更新建议

### 5.1 现行统计与解析核对（只读解析现行 `GAME_DEV_REQUIREMENTS.md`，1177 行）

| 需求族 | 总数 | 已实现-最小 | 已实现 | 待合 | 缺口 | 延后 | 备注 |
|---|---:|---:|---:|---:|---:|---:|---|
| F-01…F-196（§2 表行） | 196 | 96 | 0 | 5（F-27/29/31/104/171） | 90 | 5（F-192…196） | §7.1 写 96/5/90（另延后 5）——一致 |
| UI-SCR-01…31（§1 状态行） | 31 | **3**（09/17/20） | 0 | **4**（05/08/10/13） | **24** | 0 | **§7.1 写 0/5/26，不一致**（且 §7.1 备注「无任何页面编码；wb_app 仍 DemoWorld」已过时） |
| ART-01…40（§3 表行） | 40 | 7 | 0 | 0 | 33 | 0 | §7.1 写 7/0/33，一致但未反映 real-assets/fonts 合入 |
| AUD-01…28（§4 表行） | 28 | 2 | 0 | 25 | 1（AUD-26） | 0 | §7.1 写 2/25/1，一致 |
| PLY-01…30（§5 表行） | 30 | 1 | 0 | 1（PLY-21） | 28 | 0 | §7.1 写 1/1/28，一致 |
| NFR-01…47（§6 表行） | 47 | — | — | — | — | — | **无状态列**（§7.1 文字称「约 18 条门禁已在 main」） |

- 总账「当前实现基线」已写 `main 9933317` / 19 未合（与观测末一致）；但 §1–§6 逐条状态仍停留在 r2 时点（`b0eeaf6` 前后），未覆盖 r2→r3 的 35 提交（V0-05/17/03/04/06/18/16b、i5-first-screen、v0-12、powers、real-assets、fonts、eco、T1、simroot、perf 等）。
- 建议：由 `game-dev-requirements` 子进程按 §5.2 清单批量更新（不改编号、不加新编号），并同步 §7.1 计数与 §7.2/§7.3 历史快照。

### 5.2 建议更新清单（ID / 现状态 → 建议状态 / 证据 / 备注）

> 证据均指 `game` main `9933317` 树（除非注明分支）；「已实现-最小」= main 有对应实现/资产/面板（不等于验收通过）。共 **57 条**：UI-SCR 12、F 26、ART 11、AUD 1、PLY 7。

#### UI-SCR（12 条）

| ID | 现状态 | 建议 | 证据 | 备注 |
|---|---|---|---|---|
| UI-SCR-01 启动/加载画面 | 缺口 | 已实现-最小 | `a074593` i5-first-screen：`screens/mod.rs` Loading 屏 + `LoadJob` 17 步分帧；`03_loading.png`、`v0_12_screens_03_loading.png` | 缺启动校验/崩溃恢复/安全模式（V1）；无计时 |
| UI-SCR-02 主菜单 | 缺口 | 已实现-最小 | `screens/mod.rs` 新世界/继续/设置/退出（无存档继续禁用+原因）；`01_main_menu.png`、`v0_12_screens_01_main_menu.png` | 缺独立「读取」项/世界画廊/Mod/百科/语言下拉（V1/冻结） |
| UI-SCR-03 新世界创建 | 缺口 | 已实现-最小 | `screens/mod.rs` seed 默认 3271/512\|1024/style/preset/开始/返回；`02_new_world.png` | 无 spin-up 150 说明；模式选择仅默认 Fireseed |
| UI-SCR-04 游戏世界+HUD | 缺口 | 已实现-最小 | `112b557` v0-12：`hud/{top_bar,bottom_bar,speed_bar,toast,minimap}.rs`；`v0_12_01_hud.png`、`04_world_hud_z1.png` 等 | 自绘 CPU UI（非 bevy_ui）；无图层 12+3 总表（F-165） |
| UI-SCR-05 神力面板/工具栏 | 待合 | 已实现-最小 | `v0-12` `panels/power_picker.rs`（12 项 2×6）+ `ui/powers.rs` `V0_POWERS`；`b4563fb` 52 metas；`v0_12_04_powers.png` | **[MVP 简化]** 仅选择器/预览/拒绝；施放未接线（T6/T8d）；6 分类分组在 `content_hud.rs` |
| UI-SCR-06 观察器面板 | 缺口 | 已实现-最小 | `v0-12` `panels/inspector.rs` + `app_shell.rs:907 build_inspector_vm`；`v0_12_02_observer.png` | 姓名/原因/目标缺（`missing_fields`）；tabs/关系/经历 V1 |
| UI-SCR-07 小地图/概览 | 缺口 | 已实现-最小 | `v0-12` `hud/minimap.rs` + `v0_12_07_minimap_overview.png`；`wb_render::bake_thumbnail` | 无 SummaryPyramid；概览为缩略图路径 |
| UI-SCR-08 时间轴/回放 | 待合 | 已实现-最小 | `f888a23` i6-timeline（`wb_save::timeline` `KeyframeIndex`/`TimelineScrubber`/书签/分支命名空间）；`F-141` 已实现-最小 | 数据层在 main；UI 归 V1 |
| UI-SCR-09 编年史/事件面板 | 已实现-最小 | 已实现-最小（更新注） | `v0-12` `panels/chronicle.rs`（4 档过滤/滚动/定位）+ `v0_12_03_chronicle.png`；`b26aa54`/`dbcdf0e` `SimChronicle` 在 main | 面板用 app 最小生产者/硬编码模板（T8d 换 `ChronicleView`/内容模板） |
| UI-SCR-10 生态/物种观察 | 待合 | 已实现-最小 | `f7b8e3d` i6-eco（物种原型/PFT/NPP/放牧/Auto-Evo-lite）在 main | 数据层；UI 归 V1 |
| UI-SCR-12 存读档面板 | 缺口 | 已实现-最小 | `v0-12` `panels/save_load.rs` + `app_shell.rs` F5/继续/元数据（`SaveReader`）+ `v0_12_05_save.png` | 单槽；无自动存档；重演恢复（T2/T8d） |
| UI-SCR-13 Mod 管理 | 待合 | 已实现-最小 | `899a1f5` i2-wbmod（manifest/overlay 5 阶段/PatchOps/事务启用）在 main | 数据/系统层；UI 冻结 CUT（D43） |

（另：UI-SCR-17、UI-SCR-20 已为「已实现-最小」，建议在备注补 `v0-12` 编年史面板 / `b574f0c` wb_net 数据层即可，不改状态。）

#### F（26 条）

| ID | 现状态 | 建议 | 证据 | 备注 |
|---|---|---|---|---|
| F-13 世界元数据与命名 | 缺口 | 已实现-最小 | `v0-12` `hud/top_bar.rs` 世界名·种子（`world_name`）；`screens` 新世界摘要；`wb_app` `WorldData` seed/size/style | 存档头段 2/3 写入由 `wb_save`/`SaveBuilder` 提供 |
| F-27 植被演替 | 待合 | 已实现-最小 | `f7b8e3d` i6-eco（PFT/NPP 慢层、放牧、演替/恢复） | 运行期气候/风（F-23/24）仍缺口 |
| F-29 食物链与物种账 | 待合 | 已实现-最小 | `f7b8e3d` i6-eco（`wb_world::ecology` 物种原型/营养级/放牧） | 完整食物网 UI 归 V1 |
| F-31 生态行为 | 待合 | 已实现-最小 | `f7b8e3d` i6-eco | — |
| F-37 开局火种布置 | 缺口 | 已实现-最小 | `5d1bc45` V0-05 `SessionBuilder`（Fireseed 2–4 处×3–6 户×2 成人 + 初始动物）；`wb_sim/tests/bootstrap.rs` 24 项 | **wb_app 未用 SessionBuilder**（自造 12 人/站点）；`wb_headless dev-spawn` 未做 |
| F-38 开局模式（空白/压力） | 缺口 | 已实现-最小 | `5d1bc45` `BootstrapMode::{Normal,Blank,Stress}`（Blank 跳过站点、Stress 组代理） | 仅内核；app 未提供模式选择 |
| F-95 聚落/政权面板数据 | 缺口 | 已实现-最小 | `6164961` i6-poli（settlement/territory/realm/diplomacy/war/migration）+ `v0-12` 观察器 `SET #` 字段 | 聚落/政权完整面板 UI 归 V1 |
| F-98 神力接口：Command + resolve | 缺口 | 已实现-最小 | `b4563fb`：`CommandKind::Power(PowerOp)`、`PowerRuntime`、只读 `PowerHandler::{preview,resolve}`、`PowerHost::apply_power`；`content-alignment` 对齐 | 未接 `SimSession`/app（T6/T8d） |
| F-99 神力 A 地形画笔 | 缺口 | 已实现-最小 | `b4563fb` handlers：`raise`/`lower`/`quake` 等（12 示范/40 placeholder） | **[MVP 简化]** 非全量 6 项 |
| F-100 神力 B 天气与水气 | 缺口 | 已实现-最小 | `b4563fb` `rain`/`lightning_storm` + `096e541` `wb_sim::wx` | **[MVP 简化]** 天气视觉未做 |
| F-101 神力 C 灾变 | 缺口 | 已实现-最小 | `b4563fb` `fire`/`meteor`/`quake` + `wx` hazard FSM | **[MVP 简化]** 其余灾变 placeholder |
| F-102 神力 D 生物/文明 | 缺口 | 已实现-最小 | `b4563fb` `spawn_person`/`bless`/`curse` | **[MVP 简化]** |
| F-103 神力 E 组 | 缺口 | 已实现-最小 | `b4563fb` `heal`/`cancel_hazard` | **[MVP 简化]** |
| F-104 冷却/消耗/限额 | 待合 | 已实现-最小 | `b4563fb` `PowerState`（冷却/充能/信仰/Undo 账本）+ `096e541` wx | 存档映射 T2/T6 |
| F-111 V0 示范神力集 | 缺口 | 已实现-最小 | `b4563fb` 12 demo handlers（与 `content/powers.ron` 52 条 id 对齐）；`content_hud.rs` `v0_toolbar_powers`；`V0_POWERS` 12 | 内容 `onboarding.ron` v0_demo 8 项（fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake） |
| F-137 撤销/重做页历史 | 缺口 | 已实现-最小 | `b4563fb` `PowerRuntime::undo(n)`/`CommandKind::Undo`/Undo ledger；`wb_sim/powers/tests.rs` | app Ctrl+Z 未接线（T8d） |
| F-148 连续缩放与全景概览 | 缺口 | 已实现-最小 | `wb_render::camera`（锚点/连续缩放）+ `wb_app` zoom 档 + `v0-12` 小地图/概览（`v0_12_07_minimap_overview.png`） | `SummaryPyramid`/多尺度 LOD 未做（V1/I-04） |
| F-157 拾取与命中 | 缺口 | 已实现-最小 | `v0-12` `ui/mod.rs` `UiHit`/`UiBackend::hit_test` + `app_shell.rs` `power_preview_at`/实体选择 | 无「命中被 UI 遮挡」自动化测试 |
| F-163 工具栏/图标注册表派生 | 缺口 | 已实现-最小 | `v0-12` `hud/bottom_bar.rs` 三组（观察 5/投放 5/神力 12）+ `content_hud.rs` 6 分类 + `assets/ui` 图标（135 个 32×32 在 `assets/art`） | 无 `toolbar.ron` 数据驱动（硬编码） |
| F-164 面板字段注册与解释 | 缺口 | 已实现-最小 | `v0-12` `panels/inspector.rs` + `InspectorFieldVm` + `missing_fields`（name/reason/target） | 无 `panels.ron` 注册表 |
| F-166 输入/暂停/撤销 UI/快捷键 | 缺口 | 已实现-最小 | `state.rs` `AppKey`/`UiAction`；`bevy_main` 拖拽/滚轮/WASD/速度/暂停/F5；`hud/speed_bar.rs` | v0-14 输入脚本/JSON 脚本未合；无 `keymap.ron` 重绑 |
| F-167 主题/字体/无障碍 | 缺口 | 已实现-最小 | `v0-12` `ui/theme.rs` 9 令牌 + `ui/font.rs` + `767dedc` `assets/fonts`（Fusion Pixel/Noto/OFL/CREDITS）+ `ui/i18n.rs` 202 键中英 | 无障碍/六视口归 V1 |
| F-170 真实集成场景 driver | 缺口 | 已实现-最小 | `53b5d43` `RealDriver` 包装 `SimSession`（`--driver sim\|real`）；`wb_headless/tests/sim_driver.rs` 6 项 | **部分**：`Bootstrap/Save/Load` 未映射、legacy runner pending（T7 补齐）；标 `[MVP 简化]` |
| F-174 长跑与报告 | 缺口 | 已实现-最小 | `cf199bf` `wb_headless longrun`/`soak`、`scripts/soak.mjs`、`docs/benchmarks/longrun_thresholds.json`、`tests/longrun.rs` 8 项 | 实测预算 FAIL（V0-P15）；`wb_app --soak` 缺 |
| F-185 存档压缩（18A） | 缺口 | 已实现-最小 | `4cf6d20` V0-03 18A RLE/18D；`wb_save` terrain/session_io；v0-08 分支 1024² 存档 4.61 MiB；v0-03 夹具 1024² 7.71 MiB | main 未在真实 1024² 生成器地形实测（T2/T7）；zstd/lz4 未引入 |
| F-112 天气表现 v0 | 缺口 | 缺口（保持） | `wx` 数据层在 main，但无雨/天气视觉 | 需 T8d/资产 |
| F-168 官方入口三剧本 + 首小时引导 | 缺口 | 缺口（保持，待裁） | `3d59423` `v0_slice.ron`/`first-minute.ron` 在 main；`first-accident`/`first-year` 与引导缺 | 如主进程认可场景文件算最小实现，可改已实现-最小并注「无引导/真驱未通」 |
| F-171 BenchReport 与四档基准 | 待合 | 待合（保持） | `wb_headless bench` 仍 ToyDriver（patrol-e r2 P1-R2-4）；`longrun` 真实驱动另有 F-174 | 待 T9 |

（另：F-132/133/134/135/136/138/139/140/141/155 已为「已实现-最小」，建议补注：F-132/133 注 `4cf6d20` 真实段编解码 + `SessionSaveSource` 仅段 16（T2）；F-135 注 `host.rs:1158` 仍 `WB-SIM-WORLD-v1`（T2 改 WBH2）；F-155 注 17 张 flat 截图、`tests/screenshots/v0/` 0 张；F-141 注 `f888a23`；F-172 注 `bff651d` verify_v0 + `6362339` D44。）

#### ART（11 条）

| ID | 现状态 | 建议 | 证据 | 备注 |
|---|---|---|---|---|
| ART-01 16 px/格基线 | 缺口 | 已实现-最小 | `wb_app` 默认 zoom 1.0 = 16 px/格（`hud` 显示 `px_per_cell`/`zoom_percent`）；`scene.rs`/`atlas.rs`；截图 `04_world_hud_z1.png` | `default_atlas` 仍程序化；真实图集绑定 v0-10b |
| ART-03 64 色唯一调色板 | 缺口 | 已实现-最小 | `f90f873`/`7241d83` `assets/art` palette；`tools/art/validate_assets.mjs` PASS；extra 审校「64 色闭合」 | — |
| ART-04 描边 1 px `#2a1a12` | 缺口 | 已实现-最小 | `assets/art` 资产；artqa r1「描边 PASS」；extra 审校 0 FAIL | — |
| ART-06 资产品级 T0–T3 | 缺口 | 已实现-最小 | `7241d83`：101/101 物种精灵、5 人形 base、135 图标 32×32、fx、7 页 2,907 帧；`i6-real-assets-a1-extra` 审校 8.5/10、0 FAIL | 7 页 vs 4 逻辑页、利用率 <75%、`creatures` 页 1024×2048（P2）；`wb_app` 未绑定 |
| ART-09 纹理预算 low ≤16 MiB | 缺口 | 已实现-最小 | 审校实测 RGBA8 13.75 MiB ≤16 MiB low（加 `assets/ui` 0.5 MiB 余量 <2 MiB） | 接近上限（86%） |
| ART-19 图标 32×32 三哈希唯一 | 缺口 | 已实现-最小 | `7241d83` 135 个 32×32 图标；审校 2,907 帧 hash 唯一、图标 24 px 可读 | 语义抽象少数（P2） |
| ART-22 管线四层分离 | 缺口 | 已实现-最小 | `assets/art` + `tools/art/{gen_assets.mjs,validate_assets.mjs,lib/*}` + palette；审校重生成 26/26 文件逐字节一致 | `artqa` 命名工具未建（ART-24） |
| ART-30 字体与字号 | 缺口 | 已实现-最小 | `767dedc` `assets/fonts/{fusion-pixel-12px.ttf,noto-sans-sc-subset.otf,bitmap8.png,bitmap8.json,OFL,CREDITS.md,SOURCES.csv}` + `wb_app/src/ui/font.rs` | 字号缩放/无障碍归 V1 |
| ART-32 小地图/缩略图/概览派生链 | 缺口 | 已实现-最小 | `wb_render::bake_thumbnail`（1 px/格）+ `v0-12` `hud/minimap.rs` + `v0_12_07_minimap_overview.png` | `SummaryPyramid` 未做 |
| ART-37 窗口/分辨率 | 缺口 | 已实现-最小 | `wb_app` 默认 1280×720、640×360 虚拟画布×2、`ImagePlugin::default_nearest`、`scale_factor_override(1.0)`（`main.rs`/`lib.rs`） | 六视口响应式 V1 |
| ART-39 UI 主题视觉 | 缺口 | 已实现-最小 | `v0-12` `ui/theme.rs` 9 令牌 + `screens/mod.rs` 黄铜双框 + `v0_12_*` 截图；`assets/ui` 9-slice/HUD 图标 | 像素打磨/无障碍 V1 |

（另：ART-05/10/11/15/26 已为「已实现-最小」；ART-08 dual-grid 581 帧、ART-24 artqa 工具、ART-40 画质档保持缺口；ART-16/17/18/20/21/23/28/29/31/34/35/36/38 保持缺口。）

#### AUD（1 条）

| ID | 现状态 | 建议 | 证据 | 备注 |
|---|---|---|---|---|
| AUD-02 `wb_app::audio::AudioDirector` | 待合 | 已实现-最小 | `5bc164b` `wb_render::audio` AudioDirector 数据模型/总线/声部/cue/情绪 FSM；`wb_app/src/audio/mod.rs`（仅事件日志，Null 口径，不影响 `world_hash`） | 真实 kira 后端未接（`i6-audio-kira` 未合；AUD-01/25/26 保持）；`--audio-null` 未入 app CLI（AUD-13 保持待合） |

#### PLY（7 条）

| ID | 现状态 | 建议 | 证据 | 备注 |
|---|---|---|---|---|
| PLY-04 新手预设 | 缺口 | 已实现-最小 | `state.rs` `NewWorldConfig::default()`（seed 3271/1024/Watershed）+ `screens/mod.rs` preset 展示；`5d1bc45` bootstrap Fireseed | spin-up 150/presim 800 未实现 |
| PLY-06 三剧本 `first-minute` | 缺口 | 已实现-最小 | `3d59423` `crates/wb_headless/scenarios/first-minute.ron`（13 断言）在 main；v0-08 分支实测 11 PASS/2 PENDING（未合） | `first-accident`/`first-year` 归 V1 |
| PLY-13 上帝神力玩法 | 缺口 | 已实现-最小 | `content/powers.ron` 52 + `b4563fb` 12 handlers/`PowerRuntime`；`v0-12` 神力面板/预览 | app 未接线（T6/T8d） |
| PLY-14 投放与创造玩法 | 缺口 | 已实现-最小 | `b4563fb` `spawn_person` handler；`v0-12` 底栏投放 5 项 + `PlaceTool` | 落点施放未接线；兽群/树/建筑投放 V1 |
| PLY-17 编年史阅读与故事卡 | 缺口 | 已实现-最小 | `v0-12` `panels/chronicle.rs` + `StoryState.log` 生产者最小；`b26aa54`/`dbcdf0e` `SimChronicle` 在 main | 故事卡/时间轴阅读 V1 |
| PLY-25 本地化 | 缺口 | 已实现-最小 | `782161b` `content/lang/{zh_cn,en}.ron` + `wb_data::loc`（`LocTable`/`LocBundle`）；`wb_app/src/ui/i18n.rs` 202 键中英 + `L` 切换（字体可用时） | 运行期切换已具；`LocBundle` 未接 app（T8d）；全量英文/无障碍 V1 |
| PLY-27 开局模式玩法差异 | 缺口 | 已实现-最小 | `5d1bc45` `BootstrapMode::{Normal,Blank,Stress}`（火种/空白/压力组代理） | app 仅默认；玩法差异文本/引导 V1 |

（另：PLY-05 V0 垂直切片门、PLY-30 可玩性验收保持缺口——V0 未过；PLY-21 保持待合（冻结）。）

### 5.3 不建议改 / 保持与理由

- **保持缺口**：F-05（生境过渡 581 帧渲染未做）、F-06（spin-up 150）、F-11（map-preview）、F-14（4096² 门控）、F-19…26（运行期元素/气候/风/火/水）、F-34（eco-run）、F-46/61/62/181/182（custody/Job/建造/载具——`i3-m5` 未合且非 V0 必需）、F-84/90…94（科技/文化/信仰/语言/王朝/故事回归）、F-106…110/112（信仰神话/龙/天气表现）、F-120/121/129/131/142、F-151…153/156/158/165、F-168（待裁）、F-175…180、F-183/184、F-186/188…191、ART-08/24/40 等——**main 无实现或仅有数据**。
- **保持待合**：F-171（bench 仍 ToyDriver）、AUD-13（`--audio-null` 未入 app）、AUD-25（`i6-audio-kira` 未合）、PLY-21（wbnet 已合但冻结）、UI-SCR 中已改者除外。
- **已实现-最小但不得升级为 `[已实现]`**：全部 57 条均为「实现/资产/面板在 main」，**无一条通过 V0 验收**（FHE/verify_v0/审校未跑）；`[已实现]` 保持 0。
- **需主进程裁决的口径**：① F-170/F-168 是否按「最小实现」记；② UI-SCR-05/09 与 T8d 双源（app 自造 vs `SimChronicle`/`ContentBundle`）在合并后的状态归属；③ AUD-02 是否算「数据模型在 main」；④ 是否把 `content/` 153 文件/`assets/` 56 文件计入对应条目的证据注（建议计入并注明「wb_app 未消费/未绑定」）。

### 5.4 总账一致性问题（建议 `game-dev-requirements` 一并修）

1. **§7.1 UI-SCR 行**写「0 已实现-最小 / 5 待合 / 26 缺口；无任何页面编码；wb_app 仍 DemoWorld；i5-first-screen 审校中未合」——与逐行解析（3/4/24）及 main 事实（i5-first-screen `a074593`、v0-12 `112b557` 已合）不符；应改为按 §5.2 更新后的计数（预计 UI-SCR：已实现-最小 15 / 待合 0 / 缺口 16，待确认）。
2. **§7.1 备注「待 r3 重算」**：本轮给出重算建议；§7.1 F 行写 96/5/90+5 为 r2 后口径，更新 §5.2 后应变为 F 约 122 已实现-最小 / 2 待合（F-171 + 待裁 F-168）/ 67 缺口 / 5 延后（以实际回填为准）。
3. **§7.2/§7.3**：明确标注「历史快照」但内容仍列大量已合分支（i1-wbedit/i1-wbhash/i2-wbmod/i3-wbai/i3-wbnarrative/i3-wbnet/i5-wbrender/i6-audio/i6-poli/i6-story/i6-eco/i6-wx/i6-content/content-batch2/i5-atlas/i6-pipeline-roundtrip/i6-timeline）；建议整表替换为「现行 main 模块表 + 未合 19 分支表（本报告 §1.3）」。
4. **§7 快照日期**写「2026-12-17T23:48」与 §0「2026-12-18 凌晨 / `9933317`」不一致；统一为观测时点。
5. **NFR 无状态列**：建议加一列或附「门禁落地状态」表（哪些 GATE 在 main：deps/unsafe/fmt/clippy/test/doc/verify_v0；哪些待：perf/thresholds/soak/artqa/CI 在线）。
6. **§8.7 冻结与「在飞」**：`queue.md` 的「在飞与待派」列表已过时（写 `a84e261`/28 未合）；总账 §0 已写 19 未合——以 `git branch --no-merged main` 为准刷新。

---

## 6. 资源与调度复核

### 6.1 在飞任务与槽位利用（按 worktree/分支只读观测）

- **口径**：D34 现行上限 = 37 子进程槽（总进程 38）；r2 报告按 34 槽估算；本轮无法读取 `ListAgents`（只读子进程），以「dirty worktree 数 + 已知 review/merge 临时树」估算。
- **观测**：`git worktree list` 44 个；dirty（有未提交改动）**16 个**：
  - V0 实现/合并主线（8）：`v0-app-three-merge`(51，v0-10b+v0-14 合并预演)、`v0-T2-session-save`(37)、`v0-T6a-powerruntime-borrow`(15)、`v0-T5-fauna-save-view`(11)、`v0-T7-real-scenario`(6)、`verify-v0-live`(5，verify_v0 实跑)、`hardening-s-batch-3`(4，非 V0)、`v0-T3/T4`（已提交 clean，等待审校/合并，不计 dirty）。
  - 审校/合并临时 detached 树（9）：`tmp-review-aidsl-merge`(398，arch-ai-dsl-unify 合并预演，非 V0)、`review-merge-t3`(14)、`review-merge-t4`(11)、`_review-v014-merge`(13)、`_review-v008-merge`(9)、`_review-content-align-r2`(4)、`_patrol-d3-head`(3)、`review-probe-t3`(1)、`review-i3-m5-custody-tmp`(1)。
- **估算在飞**：V0 相关实现/合并/审校 ≈ 12–14（T2/T3 审校/T4 审校/T5/T6a/T7/app-three/verify-v0-live/v008 预演/v014 预演 + patrol-c-r3/patrol-g-r3 等巡检）；非 V0 收尾 ≈ 4–6（hardening-s-batch-3、arch-ai-dsl-unify 预演、i3-m5 审校、content-align r2 审校、i6-evo/i6-baseline 等可能无活跃进程）；合计约 **18–24 / 37**，余 13–19 槽（若按 34 槽口径余 10–16）。**槽位未满**，且非 V0 任务仍占用约 4–6 槽/临时树。
- **可补位方向（不新派 V1/V2，只补 V0 收口）**：
  1. `review-merge-t3`/`review-merge-t4` 已有预演 → 合并后立即派**独立复核**（或合并 runner 自验）并落合并报告；
  2. T6（`PowerSystem` 接 `SimSession`）未开工——可在 T6a 提交后立刻起 T6（与 T6a 同一 worktree 或新 worktree，基于 main）；
  3. T8d 设计/接口冻结（`AppSession` 桥）可提前派一个只读设计任务（不写 main），待 T2–T6 合入即开工；
  4. T9 的 `wb_app --soak 600` 与 `--screenshot-script v0`/`tests/screenshots/v0/` 10 张基线可提前在 `v0-app-three-merge` 之上做（与 T8d 解耦的独立子项）；
  5. `i6-perf-regress` rebase 到 main + 审校（供 T9 G 阶段）——可由 1 个槽完成；
  6. 性能复测（`longrun --driver auto --size 512/1024 --ticks 2000/6000`）可立即跑（只读/可再生成 out），把 `8ac356d` 之后的真实数字给主进程裁决。

### 6.2 低价值 / 冻结 / 过时项检查

| 项 | 类型 | 建议 |
|---|---|---|
| `feat/v0-16-verify-scaffold`（e1e2367） | 过时（已被 main `bff651d` 取代） | 删除分支 + 清理 worktree（`v0-16-verify-scaffold` 若存在） |
| `feat/i6-realdriver`（06f570d） | 过时（被 main `RealDriver` + T7 取代） | 归档/删除；仅保留 `wb_save/src/resume.rs` 参考（已过时） |
| `feat/i0-verify-entry`（a4889f6） | 大部分已被 main 吸收（`scripts/verify.mjs`/`verify.config.json` 随 v0-18 入 main；`verify_v0` 已合）；旧 ci.yml 与 main 不同 | 不直接合；由 E 线比对差异后删除或仅 cherry-pick 未入 main 的 ci.yml 改动 |
| `feat/v0-08-slice-run`（c9acc18） | 蓝本（T7 重做后废弃） | T7 合入后删除 |
| `feat/i6-audio-kira`、`i6-baseline`、`i6-evo-observatory-p0`、`i3-m5-custody-jobs-build`、`content-registry-addendum`、`arch-ai-dsl-unify`、`chore/hardening-s-batch-1/2/3`、`i6-audio-assets-mvp`、`i6-art-polish-r2` | 非 V0/冻结（D43） | 不新派、不占 V0 审校/合并槽；按 D43 收尾入 backlog/V1；`arch-ai-dsl-unify` 预演（398 dirty）若已出结论即归档；`hardening-s-batch-*` 合并为台账项后清理 worktree |
| `feat/i6-perf-regress`（036b4bd） | **可服务 V0**（T9 G 阶段） | 建议 rebase + 审校合入（`thresholds.json` 32 项 + perf harness）；非 V1 功能，属验收门禁 |
| `feat/i6-headless-validate-content`（f0ad109） | **可服务 V0**（verify stage-03 / CI） | 建议 rebase + 审校合入（`validate-content` 子命令，补 CI 自动 SKIP） |
| 28 个 clean 陈旧 worktree（`i1-*`、`i3-wbsim`、`i3-wbpath`、`i4-*`、`i6-worldgen`、`fix-i0-contract`、`fix-toolchain`、`fix-patrol-d-r2` 等） | 已合分支残留 | 按 D20 清理（`git worktree remove` + `git branch -d`），释放磁盘/管理噪音（不影响 git 历史） |
| `i6-audio-assets-mvp`、`i6-art-polish-r2` | 分支名见于 worktree 列表但不在 `--no-merged`（可能已删/合并或新建未入列） | 由主进程核对；不占 V0 槽 |

### 6.3 状态文件/看板滞后清单（需 steward 刷新）

| 文件 | 现状 | 建议 |
|---|---|---|
| `workspace/state/impl_tasks.csv`（66 行，9 列） | 无任何 T1–T9 行；V0 行仍写 `v0-03-save-roundtrip` queued/`v0-04` in_flight/`v0-05` fixing/`v0-06` fixing/`v0-12` in_flight/`v0-16` in_flight/`v0-17` queued/`v0-18` fixing/`i5-first-screen` fixing/`i6-powers-handlers` fixing/`i6-real-assets-a1` in_flight/`i6-real-assets-a1-extra` in_flight/`i6-fonts-ui-assets` in_flight/`fix-patrol-e-ci` merged（部分对）——**与 main 已合事实大面积不符**；无 T1 已合行；无 `fix/patrol-d-r2`（9933317）行 | 刷新 V0 行 status/merge_commit/evidence；新增 T1–T9、`v0-T1`、`v0-T2…T7`、`v0-app-three`、`verify-v0-live`、`review-merge-t3/t4`、`fix/patrol-d-r2` 行；建议 12 列（+merged_at、gate、review、notes 拆分） |
| `workspace/state/queue.md`（180 行） | 「在飞与待派（2026-12-18 深夜；game main 写时 `a84e261`）」段仍列 28 个未合分支（含大量已合）与旧审校队列；未提 T1–T9/T2–T7/app-three | 刷新为 `9933317` / 19 未合；把「在飞」改为 T1–T9 表 + 审校/巡检在飞 + 非 V0 冻结清单 |
| `synthesis/ops/game_merge_status.md` | 合并表停在 `53b5d43`（arch-sim）附近；未收录 v0-05/17/03/04/12/06/18/16b、powers、eco、real-assets、fonts、T1、simroot、passgrid、patrol-d-r2 等 20+ 合并 | 追平 main `9933317`；补 merge 报告链接/tag/测试数 |
| `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` | 已更新到 `9933317`（steward 03:43 刷新）；H-64/H-65/H-66 已登记 | 待 r3 各线报告落盘后更新 H-64…H-66 状态；`9933317` 门禁复验后补 H-59 VERIFIED |
| `GAME_DEV_REQUIREMENTS.md` | 基线 `9933317`/19 未合正确；§1–§6 状态滞后、§7.1 UI-SCR 计数不符、§7.2/§7.3 历史快照、NFR 无状态列 | 见 §5.2/§5.4 |
| `synthesis/ops/` 缺 `merge-fix-patrol-d-r2-2026-12-18.md` | 观测末未见 | 合并 runner 补报告（含 fmt/clippy/test/deps/unsafe/rustdoc 与推送 hash/tag） |

---

## 7. 给主进程的 5 条可执行建议

1. **迭代判定与宣布口径**：宣布 **Iter-0b 完成**（解阻/冻结/契约/内容/资产/第一屏/HUD/编年史/存档编解码/长跑与验收脚手架均已入 main，唯一例外是 `v0_slice` 真驱与 CI 在线验证），同时宣布 **Iter-1「生成→看见世界」实现级达成（conditional）** 并**正式进入 Iter-2 收口**；**暂不宣布 Iter-1 正式 PASS / Iter-2 达成 / M9**。建议把 Iter-1 的 4 个尾巴（v0-10b 资产绑定+重录、artqa 复跑、FHE-T01/02 计时、规范 3 张 `tests/screenshots/v0/` 基线）并入 Iter-2 第一批，避免为宣布而宣布。
2. **锁定唯一合并主线与门禁**：先对 `9933317` 复跑 G1–G10 并补 `merge-fix-patrol-d-r2-2026-12-18.md` + tag + 推送；随后按 **T3 → T4 →（T5 + T6a/T6 并集）→ T2 → T7 → app-three（v0-10b+v0-14 拆包）→ T8d → T9** 顺序推进，暂停非 V0 合并/审校槽。T3/T4 必须 rebase/并集到 main（它们基于 `f90f873`，自带 `ports.rs`/`WeatherSystem`/`chronicle` 字段，与 main `49924ed` 重叠）；`review-merge-t3/t4` 预演结果出来后，以合并后 `cargo test --workspace --locked` + `check_deps_gate.sh` + `cargo doc -D warnings` 全绿为准再合；每合并必写合并报告（含测试数、冲突、tag、推送 hash）。
3. **裁决唯一组合根与双栈收敛（最高杠杆）**：明确 `wb_app::session::GameSession` 退役时间表——T8d 改为 `AppSession`（`inner: SimSession` 或 `Box<dyn GameSession>`）+ `WorldData` 只读视图适配，接入 `ContentBundle`/`LocBundle`/`ChronicleView`/`EntityExtView`/`PowerRuntime`/`WbsvCodec`/`FaunaSystem`/`WeatherSystem`；在 T8d 前**冻结栈 B 新增玩法功能**（神力接线、fauna、自动存档、天气一律走 T8d），避免 v0-10b/v0-14 合并后返工。同步裁决：v0-10b 合入后 `default_atlas()` 仅测试/降级用；`wb_app` 必须消费 `assets/art` 与 `content/powers.ron`（替换 `V0_POWERS` 内置表）；`verify_v0`/`tests/screenshots/v0/` 为 V0-P18 唯一基线位置。
4. **总账与看板一次刷新到位**：采纳 §5.2 的 **57 条**状态更新（UI-SCR 12 / F 26 / ART 11 / AUD 1 / PLY 7），保持 `[已实现]`=0；修正 §7.1 UI-SCR 计数（3/4/24 → 更新后计数）、替换 §7.2/§7.3 历史快照、统一 §7 快照日期、给 NFR 补门禁落地表；`impl_tasks.csv` 补 T1–T9 行并刷新 V0 状态（当前大面积与 main 不符）；`queue.md`「在飞与待派」刷新到 `9933317`/19 未合；`game_merge_status.md` 追平 20+ 合并；ledger 待 r3 各线落盘后更新 H-64…H-66。
5. **性能与验收门禁前置，先量后判**：立即在 `9933317` 上复测 `wb_headless longrun --seed 3271 --size 512/1024 --ticks 2000 --driver auto`（`8ac356d` 之后；只读、out 可再生成），把 P95/P99/max/tick_debt 数字交主进程裁决：若仍 FAIL 则按接线计划 R8 定位周期尖峰（Weather/Story/Econ/StateHash cadence）并派修复任务；同时合 `i6-perf-regress`（`thresholds.json` + perf harness）与 `i6-headless-validate-content`（CI stage-03）；把 `wb_app --soak 600 --metrics`、`--screenshot-script v0`（或 `--shot-set v0`）、`tests/screenshots/v0/` 10 张基线、`verify_v0` A–G 全 PASS 纳入 T9 第一批；`v0_slice` 19/19 后立刻做 `playtest-wave-1`（FHE-T01…T16 子集）与独立可玩审校/Deep 巡检，再谈 M9。

---

## 8. 局限与只读声明

1. **未运行声明**：本任务为只读巡检，**未运行任何 cargo/verify_v0/longrun/soak/playtest**；所有状态基于 `git show 9933317:` 只读源码/测试/报告/审校摘要与 worktree `git log/status`。`9933317` 门禁未复跑（最后全绿为 `4f5525d` 的 2203/0/16）；`verify_v0` 在现行 main 的实跑结果未出（`verify-v0-live` 在飞，dirty 5）。
2. **快照动态性**：观测窗口内 main 由 `4f5525d` 推进到 `9933317`（合并中 → 合并提交），worktree/分支头仍可能继续变化；所有数字带观测时点，后续以 `git log -1 main` 与合并报告为准。
3. **V0-P 状态为巡检判定**：采用 `V0_ACCEPTANCE_CHECKLIST` 的四态定义；「部分」表示实现/测试/截图级证据已存在但玩家可见验收未成立。是否把某条判为「已满足」由主进程/独立可玩审校最终裁定。
4. **FHE/审校**：`FHE-T01…T20` 均未运行；`synthesis/qa/playtest-wave-*`、`walkthrough/`、`synthesis/ops/patrols/`、`docs/evidence/` 均不存在（或未合）；独立 artqa 复跑未做（引用 `artqa-real-assets-r1` 与 `impl-review-i6-real-assets-a1-extra` 的既有结论）。
5. **未访问 `repos/`**；未改 `game` 仓/main/worktree/分支任何文件、未合并、未推送、未提交；唯一写入 = 本报告、`patrol-g-requirements-r3-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 追加 1 条。
6. **口径冲突提示**：FHE §0.0（13 条 M9 子集、T13 归 V1）与 `AGILE_PLAY_PROTOCOL.md` §1.4/MVP_SCOPE_TRIAGE 的 T13 表述仍不一致（r2 已提，本轮维持 FHE §0.0 口径）；`wb_app` 自绘 UI（非 bevy_ui）与 `GAME_DEV_REQUIREMENTS` 通用规则「UI 状态全部在 bevy_ui」口径需主进程统一记录（自绘 UI 不写存档/不进 `world_hash` 的精神已满足）。

---

## 9. 证据索引

- 文档仓：`synthesis/qa/patrol-g-requirements-r2.md`（+SUMMARY）、`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`（T1–T9、G-01…G-20、M0–M5、R1–R10）、`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`（V0-P01…P18、FHE-T 映射、M9 出口 11 条、A/B/C 自动化缺口）、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（现行）、`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`、`synthesis/blueprint/MVP_SCOPE_TRIAGE.md`、`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（至 `9933317`）、`synthesis/ops/game_merge_status.md`、`synthesis/ops/merge-{v0-12-hud-panels,fix-simroot-p1-fix,v0-T1-seg-encoding,arch-p0-passgrid-merge}-2026-12-18.md`、`synthesis/qa/impl-review-{v0-10b-assets-bind,v0-12-hud-panels,i5-first-screen,i6-real-assets-a1-extra,content-alignment-fix,simroot-e-r2}-SUMMARY.md`、`synthesis/qa/patrol-e-tests-gates-r2-SUMMARY.md`、`synthesis/qa/artqa-real-assets-r1-SUMMARY.md`、`workspace/state/impl_tasks.csv`、`workspace/state/queue.md`、`synthesis/blueprint/INBOX.md`。
- `game` 仓（main `9933317`）：`crates/wb_sim/src/session/{ports.rs,host.rs,mod.rs,bootstrap.rs,save.rs,tick.rs,systems.rs}`、`crates/wb_sim/src/{powers,fauna,chronicle,content,wx}/`、`crates/wb_headless/src/{cli.rs,real_driver.rs,runner.rs,scenario_runner.rs,longrun.rs}`、`crates/wb_headless/tests/{sim_driver.rs,longrun.rs,v0_scenarios.rs}`、`crates/wb_app/src/{main.rs,lib.rs,state.rs,app_shell.rs,screens/mod.rs,session/mod.rs,session/tick_clock.rs,hud/*,panels/*,ui/*,scene.rs,content_hud.rs}`、`crates/wb_app/Cargo.toml`、`crates/wb_app/tests/{save_roundtrip.rs,screenshot_regression.rs}`、`crates/wb_api/src/{session.rs,save.rs,save/seg.rs,chronicle.rs,content.rs,ui.rs}`、`scripts/{verify_v0.mjs,verify_v0.README.md,soak.mjs,verify.mjs,check_deps_gate.sh}`、`docs/{V0_12_HUD_PANELS_REPORT.md,V0_18_SOAK_LONGRUN_REPORT.md,V0_T1_SEG_ENCODING_REPORT.md,V0_16B_VERIFY_V0_UPGRADE_REPORT.md,V0_05_SESSION_BOOTSTRAP_REPORT.md,I6_POWERS_HANDLERS_REPORT.md}`、`docs/benchmarks/longrun_thresholds.json`、`tests/screenshots/`、`tests/screenshots/v0/README.md`、`assets/`、`content/`、`tools/`、`.github/workflows/ci.yml`。
- 未合分支/worktree（只读 `git log -1`/`git status --short`）：`feat/v0-T2-session-save @ 467f9bd`（dirty 37）、`feat/v0-T3-content-bootstrap-driver @ 1cc7f9f`（clean；`docs/V0_T3_CONTENT_BOOTSTRAP_DRIVER_REPORT.md`）、`feat/v0-T4-chronicle-producers @ 86c62de`（clean；`docs/V0_T4_CHRONICLE_PRODUCERS_REPORT.md`）、`feat/v0-T5-fauna-save-view @ 4f5525d`（dirty 11）、`feat/v0-T6a-powerruntime-borrow @ f90f873`（dirty 15）、`feat/v0-T7-real-scenario @ 4f5525d`（dirty 6）、`feat/v0-app-three @ 4f5525d`（dirty 51）、`feat/v0-08-slice-run @ c9acc18`（`docs/V0_08_SLICE_RUN_REPORT.md`：15 PASS/4 PENDING）、`feat/v0-10b-assets-bind @ 99c987f`（clean）、`feat/v0-14-input-script @ 6257bd1`（clean）、`feat/i6-perf-regress @ 036b4bd`、`feat/i6-headless-validate-content @ f0ad109`、`feat/i6-audio-kira @ 3510428`、`feat/i0-verify-entry @ a4889f6`、`feat/v0-16-verify-scaffold @ e1e2367`、`feat/i6-realdriver @ 06f570d`、`feat/arch-ai-dsl-unify @ 66ef19a`、`feat/content-registry-addendum @ c5ac439`、`feat/i3-m5-custody-jobs-build @ 256dbb5`、`chore/hardening-s-batch-1/2`；review/merge 临时树 `review-merge-t3`、`review-merge-t4`、`_review-v008-merge`、`_review-v014-merge`、`verify-v0-live` 等。

---

## 10. 收尾并发观测补记（落盘前，2026-12-18 04:05 后）

- 写作收尾时观测到主进程继续推进：`fix/patrol-d-r2` 合并后补了适配提交 **`ed70654`**（`fix(sim): state_payload_meta reads v2 payload layout + tests offsets; private doc link`），`synthesis/ops/merge-fix-patrol-d-r2-2026-12-18.md` 已落盘：**最终 main = `ed70654`**（`9933317` → `ed70654`），tag `impl-fix-patrol-d-r2-v1`；门禁 **G1–G10 全绿**：fmt 0 / clippy 0 / **`cargo test --workspace --locked` 2219 passed / 0 failed / 16 ignored（75 bins）** / full_stack `--ignored` 2 passed / deps 0 / unsafe 0 / verify deps 0 / rustdoc 0 / check 0（较 `4f5525d` 的 2203/74 bins +16 passed、+1 bin）。
- 因此 §0/§1.1/§1.4 中「`9933317` 门禁未复验 / 缺 `merge-fix-patrol-d-r2` 报告」的表述**以本补记为最新**：`9933317` 与 `ed70654` 均已通过全部门禁（本任务未复跑，引用合并报告）；§4.3 第 1 步「复跑 9933317 门禁 + 补报告/tag」已由 merge runner 完成（剩余：确认 CI 在线 run 与推送 hash）。
- 其他并发落盘（非本任务范围，仅登记）：`merge-hardening-s-batch-1-2026-12-18.md`、`impl-review-arch-ai-dsl-unify*.md`、`impl-review-content-alignment-r2*.md`、`impl-review-content-registry-addendum*.md`、`impl-review-i3-m5-custody*.md` 等新文件出现在 `synthesis/ops` 与 `synthesis/qa`，属 r3 巡检/审校在飞产物，不影响本报告结论（V0-P / U40 / T1–T9 状态仍以 `ed70654` 树核对；`ed70654` 相对 `9933317` 仅 `state_payload_meta` 偏移/测试/文档链接，不改 V0 判定）。
