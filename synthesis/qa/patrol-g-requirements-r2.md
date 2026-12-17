# 常设巡检 G 线 · 第二轮：需求覆盖、V0 阻塞与可玩闭环现状复核（patrol-g-requirements-r2）

> 任务：`patrol-g-requirements-r2`（对接 U36/D36 总账、U37/D37 目的导向、U40/D40 真可玩铁律、U42/D42 敏捷节拍、D43 冻结裁决；制度见 `synthesis/ops/ARCH_HEALTH_PATROL.md` §1 类别 G）
> 角色：独立**只读**巡检子进程（不改 game 仓、不 commit、不建 worktree；唯一写入 = 本报告、`patrol-g-requirements-r2-SUMMARY.md`、`INBOX.md` 追加 1 条）
> 观测窗口：2026-12-17 22:50–23:20（本地时间；文档日期标注为 2026-12-18）。**观测期间 `game` main 仍在高频推进**（22:50 `46f4fda` → 22:52 `b574f0c` → 22:56 `8b3d26e` → 23:08 `6e43b77` → 23:13 `3d59423`）。
> **最终快照：`game` main = `3d59423`（2026-12-17 23:13:33 +0800，`merge(v0): V0 slice scenario files (v0_slice, first-minute) + AssertionKind/assertion runner + wb_scenario_check bin + tests (feat/v0-slice-scenarios)`）**；以下所有"main 现状"均以该 commit 的树为准，分支/工作树状态以同一时刻 `git branch --no-merged` / `git worktree list` / 各 worktree `git status` 为准。
> 只读依据：`synthesis/qa/patrol-g-requirements-r1.md`（+SUMMARY）、`synthesis/blueprint/MVP_SCOPE_TRIAGE.md`、`GAME_DEV_REQUIREMENTS.md`（v2.2，1177 行）、`V0_PLAYABLE_SLICE.md`、`FHE_ONBOARDING_SPEC.md`、`workspace/state/impl_tasks.csv`、`workspace/state/queue.md`、`synthesis/ops/game_merge_status.md`（23:07 刷新版）、`synthesis/ops/merge-*.md`、`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`、`synthesis/qa/main-health-check-r1.md`（+SUMMARY）、`synthesis/qa/impl-review-*-SUMMARY.md`、`game` 仓库只读 git 观测。未访问 `repos/`。

---

## 0. 结论摘要（TL;DR）

1. **基线与 r1 相比是"大跃迁但未跨过可玩线"**：自 r1 快照 `d422a0c`（21:30）到本轮 `3d59423`（23:13），main first-parent 前进 **14 个提交 = 12 次合并 + 1 次直接修复（`01bcad4` patrol-D P0）+ 1 次 chore（`3442e42`）**；依次合入 **i1-wbhash、i2-wbmod、i6-poli、i6-timeline、i6-seedshare-v2、i6-pipeline-roundtrip、i6-wx、content-batch2（含 i6-content 全内容树，101 物种）、i3-wbnet、i5-atlas、m1-gen-spinup-preview、v0-slice-scenarios** 12 个分支（其中 9 个是 r1 时"未合 12"中的成员）。工作区测试从 r1 时 1372 passed（`f888a23`）→ `46f4fda` 1478 → `b574f0c` 1577 → `8b3d26e` 1629 → `6e43b77` **1652 passed / 0 failed / 10 ignored（52 测试二进制）**；`3d59423` 追加 `v0_scenarios` 测试但合并报告/实测数待补。代码量：`verify_all` 在 `46f4fda` 记 `loc=175,062`，其后三次合并再 +12,590 / +8,514 / +4,587 / +3,869 行（约 ~20.5 万行量级，估算）。
2. **但 U40"真正能玩"闭环仍是 0/8 步端到端打通**（main 上）：`wb_app` 仍只能渲染程序化 `DemoWorld`（128×128、160 假实体、程序化图集；`wb_app/src` 仅 `lib.rs`/`main.rs`，`Cargo.toml` 的 Bevy features 仍**不含 `bevy_ui`/`bevy_text`/`bevy_input`**）；`wb_headless` 真实驱动仍是 `ToyDriver`（CLI 仅 `scenario|bench|gen-progress|list|version|help`）；main **无 `wb_sim::session`**（`wb_sim/src` 12 模块：ai/budget/command/econ/freq/life/phase/poli/schedule/story/timewheel/wx，无 `Simulation`/`GameSession`/`session/`）；`wb_api` 仍只有 `command/content/ids/lib/power/ui/view`（**无 `session.rs`/`chronicle.rs`/`save.rs`**）；`CommandKind` 仍只有 `Power(PowerOp)` 一个变体，`PowerHandler` 无生产实现；`assets/` 在 main 仍为 **0 文件**、`scripts/` 为 **0 文件**、`tests/screenshots/` 仅 **1 张**（`i5_wbrender.png`）。
3. **不过有 3/8 步出现"测试级/数据级半通"**（不计为已打通）：② 生成世界——`wb_world::gen` 在 main，新增 `wb_headless gen-progress`（`6e43b77`）与 `tests/full_stack.rs`（16 过/2 ignored，内核管线级 gen→调度→save/load→replay→hash）；⑤ 生物活动——`content/` 150 文件（101 物种/163 concrete/104 规则/12 配方/52 神力/26 生境等）已在 main，`wb_data::content_pack` 3 测试实载 0 errors/44 warnings；⑦ 存读档——`wb_save` 核心（container/timeline/world_hash/terrain 18A RLE/replay/migrate）+ `full_stack` T07/T08/T09（save@400→load 续跑 400 一致、1 字节损坏拒载、NWRP 1000 tick 回放）在 main。**①②③④⑥⑦ 的"真实现"全部停在分支（未合）**：`i5-first-screen`（e41b7fb）、`arch-sim-composition-root`（050fb27）、`v0-05`（4efbb70）、`i6-powers-handlers`（b65b427）、`i6-realdriver`（06f570d）、`i6-real-assets-a1`（9061d24）、`v0-14`（6257bd1）等均已提交但未合。
4. **18 项 V0 阻塞现状（对照 `MVP_SCOPE_TRIAGE.md` §2.2 #1–#18）**：**项级已完成 1 项**（#2 i6-content 内容包已合 `46f4fda`）；**部分已合、余仍在飞 6 项**（#4、#6、#7、#10、#13、#15）；**在飞·分支已提交待审/待合 7 项**（#1、#3、#8、#9、#11、#16、#17）；**在飞·仅 worktree WIP 未提交 2 项**（#5、#14）；**在飞·新派/子件 2 项**（#12、#18）；**完全未派 0 项**。换言之上轮"4 个未派缺口"（v0-03/06/12/17）均已有 worktree/派发，但真正合入 main 的 V0 主线件只有内容包与 v0_slice 场景文件/干跑器。
5. **V0 契约闸门仍未打开**：`feat/v0-01-wbapi-contracts`（`45353a2`）已由独立审校给出 **有条件通过 8.5/10、P0=0、可合并**（`impl-review-v0-01-wbapi-contracts-SUMMARY.md`，22:55），但截至快照**仍未合入 main**；所有 V0 下游（arch-sim/v0-05/v0-03/v0-04/v0-06/v0-07/v0-08/v0-09/v0-12/v0-17）都在等这一契约或各自另起炉灶（见 G-R2-P1-01 三套组合根并行）。同期合并列车先合了 `i3-wbnet`（CUT/冻结项）并把 `content-batch2` 的 60 物种整包合入（与 D43"仅取 batch1 修复"字面冲突）。
6. **总账口径失真扩大**：`GAME_DEV_REQUIREMENTS.md`（v2.2，22:43 版）基线仍写 `f5fba43`（实测**不是** main 祖先，是旧分支头），"11 未合 main" 实际为 **21 个未合分支**；§7.3 把早已合并的 i1-wbedit/i1-wbhash/i2-wbmod/i3-wbai/i3-wbnarrative/i6-audio/i6-poli/i6-story/i6-timeline 与已合的 i6-wx/i6-content/i3-wbnet/i5-atlas 仍列为"未合/待修"；`content/` 记为"未入 main"；§7.1 计数与逐行状态不一致（UI §7.1 写 3/4/24，逐行实为 0/5/26；ART §7.1 写 0/6/34，逐行实为 2/3/35；F §7.1 写 51/46/99，逐行实为 51/44 待合/96 缺口+5 延后）。本报告按 `3d59423` 重算逐行状态并给出 **53 条建议改状态清单**（45 条由 `[待合]/[部分待合]/[待合/进行中]` → `[已实现-最小]`；8 条由 `[缺口]` → `[已实现-最小]`），建议新分布：F 96/5/90/5、ART 7/0/33、AUD 2/25/1、PLY 1/1/28、UI 仍 0/5/26（`[已实现]` 仍为 0）。**未直接改总账**。
7. **看板/台账仍滞后**：`impl_tasks.csv`（40 行含表头，22:56 版）**仍无任何 V0 任务行**（v0-01…v0-18、i5-first-screen、i6-powers-handlers、i6-real-assets-a1、i6-realdriver、i6-audio-kira、i0-verify-entry、fix-patrol-e-ci、arch-passgrid 等全缺）；`game_merge_status.md`（23:07 刷新）停在 `8b3d26e`，落后 `6e43b77`/`3d59423` 两次合并且未列新派 `v0-12-hud-panels`/`v0-18-soak-longrun`；`queue.md` 的"已派/在飞"仍把 `v0-12-hud-panels` 写成"待派"；`ARCH_HEALTH_PATROL_LEDGER.md`（22:45）观测 main 仍为 `1a8754d`。
8. **资源与冻结**：按 worktree 实测定有 **~30 个活跃 worktree**（含 5 个左右 review/merge 临时 worktree），估算实现+审校在飞 **~26–30 / 34 槽**（U41/D41），约余 4–8 槽（以主进程 ListAgents 为准）。D43 冻结清单中仍有 **7 项非 V0 在飞**（`i6-eco`、`i6-evo-observatory-p0`、`i6-baseline`、`i6-perf-regress`、`i6-audio-kira`、`i3-m5-custody-jobs-build`、`fix-m14-hash-patrol-c`）——D43 允许"已进行中的收尾分支照常合入"，但**不应再占用 V0 审校/合并槽位**；另有 `i3-wbnet`（CUT）已合 `b574f0c`、`content-batch2`（batch2 60 物种）已合 `46f4fda`，需主进程明文记录例外。
9. **问题清单**：本轮新发现 **P0×2、P1×7、P2×5（G-R2-xx）**（见 §7）；r1 的 G-R1-P0-01…08 中，**P0-02（UI/页面）、P0-03（玩家干预）、P0-04（生成接线）、P0-05（内容/生物链路）、P0-07（真实资产/音频）** 只在分支层面推进，main 层仍 OPEN；P0-06（07 章 custody）已有 `i3-m5-custody-jobs-build` 提交 `256dbb5`（V1，非 V0 阻塞）；P0-08（V0 任务化/规格化）已由 `V0_PLAYABLE_SLICE.md` + `MVP_SCOPE_TRIAGE.md` + `queue.md` 关闭为 FIXED。
10. **迭代判定**：当前处于 **Iter-0（解阻与冻结）收尾中段（约 55–65%）**；Iter-0 出口 DoD 7 项中仅"`cargo test --workspace --locked` 绿"完整满足，"content 可加载"部分满足，"wb_api::session 合入 / CI 绿 / verify_v0 --fast 可跑 / 无新增 V0 阻塞"未满足。**建议：暂不宣布 Iter-0 完成、不正式进入 Iter-1**；可宣布进入 **"Iter-0 收口波（Iter-0b）"**——以合并已提交的 8 个 V0 关键分支为唯一目标（见 §8 建议 1–2），完成后 1 个波次内即可满足 Iter-1 进入条件。

---

## 1. 基线刷新与差异（r1 `d422a0c` → 本轮 `3d59423`）

### 1.1 main 合并列车（first-parent，自 r1 快照起）

| # | 合并/提交 | 分支 | 纳入的 V0/需求相关能力 | 测试（`cargo test --workspace --locked`） | tag |
|---:|---|---|---|---|---|
| 1 | `3442e42` | chore | Cargo.toml repository → new-worldbox-game | — | — |
| 2 | `899a1f5` | `feat/i2-wbmod` | `wb_mod` manifest/5 阶段 overlay/8 PatchOps/事务/mod_data | 总 1228（wb_mod 73） | `impl-i2-wbmod-v1` |
| 3 | `6164961` | `feat/i6-poli` | `wb_sim::poli` 聚落/领地/政权/外交/战争/迁徙 | 总 1276（poli 48） | `impl-i6-poli-v1` |
| 4 | `d7f7d78` | `feat/i1-wbhash` | `wb_world::hash` 规范 world_hash / 增量 StateHash / WBH2 统一 | 总 1311（+35） | `impl-i1-wbhash-v1` |
| 5 | `f888a23` | `feat/i6-timeline` | `wb_save::timeline` KeyframeIndex/Scrubber/事件书签/BranchNamespace | 总 1372（+61） | `impl-i6-timeline-v1` |
| 6 | `01bcad4` | `fix/patrol-d-p0`（直接提交） | headless 解析深度上限 + wb_data pair_cache TOCTOU + P1 quick fixes | 1386（+14） | `fix-patrol-d-p0-v1` |
| 7 | `1a8754d` | `feat/i6-seedshare-v2` | SeedShare v2 完整参数卡（闭集校验/wb2/json 往返/fuzz） | 1414 | `impl-i6-seedshare-v2-v1` |
| 8 | `bef6e66` | `feat/i6-pipeline-roundtrip` | 全栈管线集成测试 `wb_headless/tests/full_stack.rs`（16 过/2 ignored）+ world/save 修复 | 1433 | `impl-i6-pipeline-roundtrip-v1` |
| 9 | `096e541` | `feat/i6-wx` | `wb_sim::wx` 天气状态/单元/平流 + 14 类 Hazard FSM（38 passed+1 ignored） | 1471 | `impl-i6-wx-v1` |
| 10 | `46f4fda` | `feat/content-batch2`（含 i6-content 全内容树 / content-fix-lab） | `content/` 150 文件：101 物种（batch1 41 + batch2 60）/163 concrete/104 规则/12 配方/52 神力/26 生境/16 goods/12 建筑/12 科技/12 职业/14 hazards/13 weather/122 lore + `wb_data` content_pack 3 + registry_auras 4 测试 | 1478（+7） | `impl-i6-content-v1` / `impl-content-batch2-v1` |
| 11 | `b574f0c` | `feat/i3-wbnet` | `wb_net` 锁步命令编解码/主机排序/peer buffer/epoch/sync ring/RTO（99 tests；**D43 冻结项**） | 1577（+99） | `impl-i3-wbnet-v1` |
| 12 | `8b3d26e` | `feat/i5-atlas` | `wb_render::atlas` AtlasMeta/ArtDef/Animation/AnimDefPlayer/palette/icons registry（wb_render 185 passed）| 1629（+52） | `impl-i5-atlas-v1` |
| 13 | `6e43b77` | `feat/m1-gen-spinup-preview` | `wb_world::gen::progress` GenerationJob/阶段快照/PreviewFrame/取消 + `wb_headless gen-progress` | 1652（+23） | `impl-m1-gen-spinup-preview-v1` |
| 14 | `3d59423` | `feat/v0-slice-scenarios` | `wb_headless/scenarios/{v0_slice,first-minute}.ron` + `AssertionKind` 13 种 + `scenario_runner` + `wb_scenario_check` bin + `tests/v0_scenarios.rs`（对 `ToyDriver` 诚实报 `pending`） | 报告/实测待补（`+v0_scenarios`） | `impl-v0-slice-scenarios-v1` |

> 说明：`f888a23`（#5）是 r1 巡检窗口结束后、r1 报告写作期间合入的（r1 快照为 `d422a0c`）；`01bcad4` 为直接提交而非 `--no-ff` 合并；`content-batch2` 与 `i6-content` 共用同一合并提交 `46f4fda`。r1 报告说"未合 12"中已合 **9** 个：i1-wbhash、i2-wbmod、i6-poli、i6-timeline、i6-pipeline-roundtrip、i6-wx、content-batch2（含 i6-content）、i3-wbnet、i5-atlas；仍**未合 3** 个：`feat/i6-eco`、`feat/i6-baseline`、`feat/i5-atlas`→已合（故 2 个：i6-eco、i6-baseline）＋新出现且未合：i6-seedshare-v2→已合、i6-perf-regress、i6-realdriver、i6-evo-observatory-p0、i6-audio-kira、i5-first-screen、m1-gen-spinup-preview→已合、v0-slice-scenarios→已合、arch-sim-composition-root、v0-01/03/04/05/12/14/16/17、i6-powers-handlers、i6-real-assets-a1、i0-verify-entry、fix/patrol-e-ci、fix/arch-passgrid-cell-fix、i3-m5-custody-jobs-build（新提交 256dbb5）。

### 1.2 测试数 / 代码量 / 资产 / 内容 变化

| 指标 | r1 快照（`d422a0c`，21:30） | 本轮（`3d59423`，23:13） | 变化说明 |
|---|---|---|---|
| main HEAD | `d422a0c` | `3d59423` | first-parent +14 提交（12 合并 + 1 修复 + 1 chore） |
| 工作区测试 passed | 1372（`f888a23` 口径；r1 时 `d422a0c` 约 1155+） | **1652 passed / 0 failed / 10 ignored**（`6e43b77` 实测报告）；`3d59423` 再增 `v0_scenarios` 测试 | +~280–490；`main-health-check-r1` 在 `46f4fda` 实测 1478 与报告链一致 |
| 测试二进制 | 47 | 52 | 新增 content_pack/registry_auras、wb_net、atlas、v0_scenarios 等 |
| 代码量（行） | 未单列（verify_all 口径） | `verify_all` 在 `46f4fda` 记 `loc=175,062`；其后 `b574f0c` +12,590、`8b3d26e` +8,514、`6e43b77` +4,587、`3d59423` +3,869 ≈ **~20.5 万行量级**（估算） | `d422a0c→3d59423` 累计改动约 350 文件 / +9.3 万行（`d422a0c→6e43b77` 实测 343 文件 +89,805 −959） |
| Rust 文件数 | — | 293（`crates/**/*.rs`） | — |
| crate 数 | 13（wb_app/wb_render 骨架） | 13（全部有实质模块） | wb_net 新入 main（947→b574f0c）；其余 crate 均已在 |
| `content/` | main 无 | **150 文件**（根 14 + creatures/batch1 41 + batch2 60 + lore 14 + rules 9 + species 1 + tools/author 6 + tools 4） | 46f4fda；`content/tools/author` 是 Node 作者脚本 |
| `assets/` | main 0（全分支 0） | main **0**；`feat/i6-real-assets-a1` 分支 41 files / +96,469（资产+工具，未合） | 真实资产仍只在分支 |
| `scripts/` | main 0 | main **0**；`feat/i0-verify-entry` / `fix/patrol-e-ci` 分支有 `scripts/`（未合）；`v0-16` WIP 有 `scripts/` | 合并前 `verify` 仍不可跑 |
| `tests/screenshots/` | 1（`i5_wbrender.png`） | main **1**；`feat/i5-first-screen` 分支 10 张 PNG + `v0_first_screen_metrics.json`（未合） | 首屏截图在分支 |
| `wb_app` 源文件 | lib.rs/main.rs | lib.rs/main.rs + `tests/screenshot_regression.rs` | 仍 DemoWorld；无 bevy_ui/bevy_text/bevy_input feature |
| `wb_headless` CLI | scenario/bench/list/version | scenario/bench/**gen-progress**/list/version + `wb_scenario_check` bin；仍 `ToyDriver` | 无 `gen`/`map-preview`/`validate-content`/`--driver real` |
| `wb_sim` 模块 | ai/econ/life/…+story | + `wx`、`poli`（12 模块），**无 `session/`、无 `Simulation`** | 业务系统 6 类齐，但无装配者 |
| `wb_render` 模块 | 13（含 audio、atlas.rs 雏形） | 13 + `atlas/` 子模块（7 文件）+ `audio/` 13 文件；audio 39 tests、atlas 54 tests | 表现层数据/契约齐 |
| 未合分支 | 12 | **21**（见 §1.3） | 大量 V0 分支提交待审/待合 |
| worktree 行数 | 32（5 脏） | **44**（~30 活跃，含 5 个 review/merge 临时 worktree） | 并发满载，但混有审校/合并临时树 |

### 1.3 未合分支与在飞 worktree（git 实测 vs 状态文件）

**未合 main 的 21 个分支（`git branch --no-merged main`，快照 23:19）**：
`feat/arch-sim-composition-root`（050fb27, ahead=1）、`feat/i0-verify-entry`（a4889f6, 1）、`feat/i3-m5-custody-jobs-build`（256dbb5, 1）、`feat/i5-first-screen`（e41b7fb, 1）、`feat/i6-audio-kira`（88c5648, 1）、`feat/i6-baseline`（ba33787, 1）、`feat/i6-eco`（a4f65de, 4）、`feat/i6-evo-observatory-p0`（536bb49, 1）、`feat/i6-perf-regress`（036b4bd, 3）、`feat/i6-powers-handlers`（b65b427, 1）、`feat/i6-real-assets-a1`（9061d24, 1）、`feat/i6-realdriver`（06f570d, 4）、`feat/v0-01-wbapi-contracts`（45353a2, 1）、`feat/v0-03-save-roundtrip`（45353a2, 1 + worktree WIP）、`feat/v0-04-content-bundle`（0ff9303, 2 + WIP）、`feat/v0-05-session-bootstrap`（4efbb70, 1）、`feat/v0-12-hud-panels`（e41b7fb, worktree 新派）、`feat/v0-14-input-script`（6257bd1, 2）、`feat/v0-17-chronicle-feed`（45353a2, 1 + WIP）、`fix/arch-passgrid-cell-fix`（f9c6a06, 1）、`fix/patrol-e-ci`（4527786, 1）。
另有"伪已合"分支（head 仍是旧 main 祖先，真实工作在 worktree 未提交）：`feat/v0-06-fauna-behavior`（head `096e541`；worktree 有 `crates/wb_sim/src/fauna/` 未跟踪 + `tests/behaviors.rs` + lib.rs 改动）、`feat/v0-16-verify-scaffold`（head 已随 `3d59423` 祖先并入 main 而显示 merged；worktree 有 `scripts/`、`tests/screenshots/v0/`、`.gitignore` 改动）、`feat/v0-18-soak-longrun`（head `b574f0c`；worktree 新派，dirty~6）。

**状态文件与 git 实测的差异**：
- `synthesis/ops/game_merge_status.md`（23:07 刷新）：main 记 `8b3d26e`、20 个合并；**落后** `6e43b77`、`3d59423` 两次合并；未列 `v0-12-hud-panels`/`v0-18-soak-longrun` 等 V0 分支的独立行（仅以"在飞/待合"笼统代过）。
- `workspace/state/impl_tasks.csv`（22:56 版，40 行含表头 = 39 行任务）：只有 I0–I6 旧表与 patrol-d-p0；**没有任何 V0 波次任务行**（v0-01…v0-18、i5-first-screen、i6-powers-handlers、i6-real-assets-a1、i6-realdriver、i6-audio-kira、i6-evo-observatory-p0、i6-perf-regress、i6-baseline、i0-verify-entry、fix-patrol-e-ci、arch-sim-composition-root、arch-passgrid-cell-fix、m1-gen-spinup-preview、v0-slice-scenarios 均未登记）；i5-atlas 行仍写 `done_pending_review`（实际已合 `8b3d26e`）；i6-realdriver 行 commit 仍写 `f963a40`（实际分支已到 `06f570d` 且审校复验已建议合并）；列结构仍为 9 列（缺 worktree/branch/review/merged_at/tag）。
- `workspace/state/queue.md`：末段"已派/在飞"列了 22:xx 的 18 个任务，但写 `v0-12-hud-panels（待派）`，实际 worktree `v0-12-hud-panels` 已建（基于 e41b7fb）；未列 `v0-18-soak-longrun`。
- `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（22:45）："最新 game main 观测"仍写 `1a8754d`（落后 8 个提交）；H-01/H-22→FIXING 等状态未随 `v0-slice`/`m1` 合入更新；H-10（i5-atlas 分支冲突）已随 `8b3d26e` 合入，状态仍 OPEN/FIXING；H-12/H-13 仍 FIXED 未转 VERIFIED（待复验）。
- `synthesis/ops/merge-*.md`：`i5-atlas`、`m1-gen-spinup-preview`、`v0-slice-scenarios` 合并报告已落盘；但 `synthesis/qa/` 中**未见 `impl-review-m1-gen-spinup-preview*` 与 `impl-review-v0-slice-scenarios*`**（见 G-R2-P1-07）。

### 1.4 `wb_app` / `wb_headless` / `wb_api` 关键事实（main `3d59423` 代码级）

- `crates/wb_app/src/`：仅 `lib.rs`（DemoWorld 128×128、160 实体、程序化 512² 图集、`run_smoke`）与 `main.rs`（bevy_view 最小窗口/截图）；`crates/wb_app/Cargo.toml` 依赖仅 `wb_core`/`wb_api`/`wb_render` + optional `bevy`；features 仅 `bevy_view`（无 `bevy_ui`/`bevy_text`/`bevy_input`/`bevy_picking`）。
- `crates/wb_headless/src/`：`driver.rs` 头注仍写"`wb_sim`/`wb_save` 尚未合并……内置 ToyDriver"；`cli.rs` USAGE 仅 scenario/bench/gen-progress/list/version/help；新增 `gen_progress.rs`（`gen-progress` 子命令）与 `scenario_runner.rs`（`wb_scenario_check` 干跑：ToyDriver 下 `requires_driver: real` 断言诚实报 `pending`，退出码 0/1/2）。
- `crates/wb_api/src/`：7 文件（无 session/chronicle/save）；`command.rs` `CommandKind` 仅 `Power(PowerOp)`；`power.rs` `pub trait PowerHandler`（`wb_api/src/lib.rs` 仅测试用 `DummyPower`）。
- `crates/wb_sim/src/lib.rs`：`pub mod ai; budget; command; econ; freq; life; phase; poli; schedule; story; timewheel; wx;`（12 个；无 `session`）；导出 `tick_life`/`step_economy`/`planning_phase_step`/`tick_story`/wx 类型，但无统一 `Simulation`。
- `crates/wb_render/src/`：`anim/atlas(+子模块)/audio(13 文件, 39 tests)/camera/instance/layer/lighting/palette/quality/shaders/tiles/ui/vec`；`tiles.rs` 有 `RenderLod`/`RenderLodState`；`lighting.rs` 有 `SeasonTint`/`apply_season_tint`；`audio/backend.rs` 有 `AudioBackend` + 记录型 `NullBackend`（注释明确"本任务不实现真实音频输出"）。
- `crates/wb_world/src/`：`chunk/eco/edit/elem/gen(+progress/seed_share)/grid/hash/terrain`；`eco.rs` 仅 `EcoDynamic`/`EcoLayer` 基础（**无 `ecol/`**，i6-eco 未合）；`gen/progress.rs` GenerationJob 已合。
- `crates/wb_save/src/`：`blake3/codec/container/entities/error/fixture/migrate/replay/sections/terrain/timeline/world_hash`；`terrain.rs`/`container.rs` 已有 18A 平面 RLE/RAW 回退与统计；`timeline/` 有 keyframe/scrub/events/branch。
- `crates/wb_mod/src/`：`manifest/deps/overlay/patch/manager/reload/moddata/sysid/version/diag/hash`（含热重载三档 `ReloadTier` 与 `manager_reload` 测试）。
- `content/manifest.ron` 计数：creatures 101、creature_files 101、rules_content 96、rules_templates 8、lineage 101、biomes 26、goods 16、recipes 12、powers 52、weather_kinds 13、weather_cells 10、hazard_kinds 14、buildings 12、techs 12、jobs 12、lore_total 122、onboarding_tutorial_steps 12、registry_tags 83、total_ron_files 138；`content/README` 与 `wb_data::tests/content_pack.rs` 自述：根级 `biomes.ron`/`powers.ron`/`goods.ron`/`recipes.ron` 需**测试层映射**到子目录桶才被 `load_dir` 读取，`weather/hazards/buildings/tech/jobs/onboarding/lore/species` 尚无 Rust schema（仅入 `other`/W-UNKNOWN-FILE）。

---

## 2. 18 项 V0 阻塞逐项现状（对照 `MVP_SCOPE_TRIAGE.md` §2.2 #1–#18）

> 状态分类：**已完成·已合** = 项级关闭；**部分已合** = 项内核心子件已进 main，但项未关闭；**在飞·已提交待审/待合** = 分支有 commit 未合；**在飞·WIP** = 仅 worktree 未提交；**在飞·新派** = 新 worktree 刚派/子件在飞。不把分支算作已合。

| # | 阻塞项（原文简称） | 本轮状态 | main 证据 / 分支与 commit | 备注与判据 |
|---:|---|---|---|---|
| 1 | `wb_api::session` 契约冻结与合入（v0-01） | **在飞·已审待合** | main `wb_api/src` 无 session/chronicle/save；分支 `feat/v0-01-wbapi-contracts` @ `45353a2`（ahead=1）；审校 `impl-review-v0-01-wbapi-contracts-SUMMARY.md`（S 8.5/10，P0=0、P1×4、P2×13，**可合并**）；建议合并后立即登记 R0 v0.4 `V04-V001…V007` 并闭合 P1-1（save 端口/`rule_hash`/`SaveSectionProvider`）、P1-2（`TerrainPlane`/18C/段 18 归属）、P1-4（`world_hash` 单源） | **本轮最大变化**：从"已提交未审"→"已审可合并未合"。仍阻塞全部 V0 下游与三套组合根收敛 |
| 2 | `i6-content` batch1 修复 + 布局修复（V0-00/04） | **已完成·已合（含偏差）** | `46f4fda`：`content/` 150 文件、101 物种（batch1 41 + batch2 60）、163 concrete、104 规则、12 配方、52 神力、26 生境；`wb_data/tests/content_pack.rs` 3 + `registry_auras.rs` 4 通过（0 errors、44 warnings = 7 W-UNKNOWN-FILE + 8 W-RULE-CONST + 27 W-RULE-NO-SUBJECT-TAG + 2 W-LINT-HP）；`wb_data::load_dir` **仍不直接读根文件**（仅测试映射） | 布局修复只在测试层；batch2 60 物种一并合入（与 D43"仅取 batch1"字面冲突，见 G-R2-P1-06）；运行时 `ContentSource`/`build_bundle` 仍未合（`v0-04` WIP） |
| 3 | `SimSession` 组合根 + 8 阶段映射（V0-02） | **在飞·已提交待审（双轨）** | 分支 A `feat/arch-sim-composition-root` @ `050fb27`（ahead=1）：`wb_api/src/sim.rs`、`wb_sim/src/session/{mod,host,tick,systems,view_source,save}.rs`、`wb_headless/src/{real_driver,sim_save}.rs` + `tests/session_root.rs`（+4988/−179）；分支 B `feat/v0-05-session-bootstrap` @ `4efbb70`（ahead=1）：`wb_sim/src/session/{mod,bootstrap}.rs`（+2660）；另 `review-simroot-merge` 临时 worktree（ahead=4, dirty~11）在做合并试验；main 无 `session/` | **两分支都新建 `wb_sim/src/session/mod.rs` → 合并必冲突**；且 `i5-first-screen` 在 `wb_app::session` 内另写了一个 `GameSession`，`i6-realdriver` 又有自己的 `RealDriver`，形成**三套会话/驱动栈**（G-R2-P1-01） |
| 4 | 火种 bootstrap + 预热 spin-up 150 + `gen/map-preview/dev-spawn`（V0-05/04） | **部分已合 + 在飞** | main：`6e43b77` 合 `wb_world::gen::progress` GenerationJob/阶段快照/PreviewFrame/取消 + `wb_headless gen-progress`（`gen_progress.rs`）；**未含 `spin_up_cycles=150`**（grep `spin_up` 0 命中）、无 `map-preview` PNG、无 `dev-spawn`；火种/家庭/初始动物在 `feat/v0-05-session-bootstrap` @ `4efbb70`（`bootstrap.rs` + tests/bootstrap.rs）待审 | F-06（spin-up）、F-11（map-preview）、F-37（火种布置）、F-38（开局模式）仍未闭合 |
| 5 | 生物行为最小集 + 姓名（G-09）+ 移动接线（V0-06） | **在飞·WIP 未提交** | `feat/v0-06-fauna-behavior` head 仍 `096e541`；worktree `crates/wb_sim/src/fauna/`（未跟踪）、`tests/behaviors.rs`（未跟踪）、`wb_sim/src/lib.rs` +8 行（未提交）；无审校；main 无 fauna/EntityExtView 数据 | 上轮"未派"→已派但尚未提交；是 V0-P06/P07 与 FHE-T03/T11 的直接缺口 |
| 6 | 神力管线 V0（PowerService/preview=resolve=apply/冷却/回执/撤销）（V0-07） | **部分已合 + 在飞待审** | main：`wb_sim::wx`（`096e541`，38 passed+1 ignored）、`content/powers.ron` 52 项 + `weather.ron` 13 + `hazards.ron` 14（`46f4fda`）、`wb_world::edit`（`d422a0c`）；**`CommandKind` 仍只有 `Power(PowerOp)`、`PowerHandler` 无生产实现**；分支 `feat/i6-powers-handlers` @ `b65b427`（ahead=1）：CommandKind 补全 + PowerHandler 生产实现 + 12 示范神力（经 `wb_world::edit`）+ registry + `powers/tests.rs`（+8653/−45），**未审未合** | 需与 v0-01 收窄后的 `PowerHandler::{preview,resolve}` 签名字节对齐；`i6-wx` 已合解除 P1×2 阻塞 |
| 7 | 真实无头 driver + `v0_slice`/`first-minute` 场景 + 四类产物（V0-08 / T-next-15） | **部分已合（干跑/测试级）+ 在飞待审** | main：`bef6e66` `wb_headless/tests/full_stack.rs`（16 过/2 ignored，管线级）；`3d59423` `scenarios/{v0_slice,first-minute}.ron` + `scenario_runner.rs` + `wb_scenario_check` bin + `tests/v0_scenarios.rs`（对 ToyDriver 干跑，`requires_driver: real` 断言报 `pending`，含 `v0_slice_dry_run_on_toy_reports_honest_pending`）；分支 `feat/i6-realdriver` @ `06f570d`（ahead=4，审校复验 P1×3 已关闭、建议合并）；`feat/v0-01-wbapi-contracts` 未合 | `i6-realdriver` 仍是**基于旧 `SimDriver`/`wb_api::SimDriver` 的独立 RealDriver**（`wb_headless/src/real_driver.rs`，审校 P2 指出其 `SimDriver` 位于 wb_headless 需下沉/复用 `GameSession`）；与 arch-sim 分支的 `wb_headless/src/real_driver.rs`/`sim_save.rs` **文件路径重叠**，合并顺序需裁决 |
| 8 | `wb_app` 会话桥 + TickClock + 主循环（V0-09） | **在飞·已提交待审** | 分支 `feat/i5-first-screen` @ `e41b7fb`（ahead=1，22:58 提交）：`crates/wb_app/src/{app_shell,session,state,scene,raster,headless,atlas,metrics,tour}.rs`、`session/{bridge,tick_clock}.rs`、`screens/mod.rs`、`ui/{font,i18n,theme,mod}.rs`、`main.rs` 大改（+8654/−139，36 files），含 38 wb_app 单测 + 10 张 Bevy 截图 + `v0_first_screen_metrics.json`；main `wb_app` 未变 | 分支自行新增 `wb_app → wb_world/wb_sim/wb_save` 三依赖（R0 `C-03/CRATE-13` 白名单未含 `wb_world`；注释自请主进程裁决）；`GameSession` 为 wb_app 内部实现（非 `wb_sim::session`）；存档仍用 `wb_save::SaveBuilder` + `TestEntity` 最小档 |
| 9 | 真实世界渲染绑定 + 相机 + 输入 + 拾取 + Fx + 四时段 tint（V0-10） | **在飞·已提交待审** | `feat/i5-first-screen` e41b7fb（`scene.rs`/`raster.rs`/`game_view`/`atlas.rs`；Bevy view PixelCamera/InstanceBuilder、近景瓦片+装饰+实体精灵、远景缩略 LOD、拖拽/WASD 平移、滚轮锚点缩放、四时段？见分支报告）；`feat/v0-14-input-script` @ `6257bd1`（ahead=2）：`wb_app/src/input/{backend,event,keymap,router,state}.rs` + `session/script/{mod,json,runner}.rs` + `tests/input_script.rs` + `tests/scripts/{v0_flow,first_minute}.json`（+7323/−3，未合）；main 仍 DemoWorld | 拾取/Fx/天气视觉未见在 main 或这两个分支的摘要中明确声明（需审校核对） |
| 10 | 美术资产 A1-lite + `pack_atlas`/`artqa`（V0-13 / T-next-13） | **部分已合 + 在飞待审** | main：`8b3d26e` `wb_render::atlas`（AtlasMeta/ArtDef/Animation/AnimDefPlayer/palette/icons registry，wb_render 185 passed；atlas 54 tests）——**仅元数据/注册表，无资产文件**；main `assets/` = 0；分支 `feat/i6-real-assets-a1` @ `9061d24`（ahead=1，22:50 提交）：41 files / +96,469（tiles、decor、24+ creatures、24+ icons、fx、palette、atlas meta、`tools/art/validate_assets.mjs` 等），未审未合 | 上轮"WIP 未提交"→已提交；是 Iter-1 画面底线的前置；审校重点：64 色板/锚点/许可/AI 披露 |
| 11 | `wb_app` AppShell 屏幕状态机 + 主题 + UiBackend/UiModel（V0-11） | **在飞·已提交待审** | `feat/i5-first-screen` e41b7fb：`state.rs`、`screens/mod.rs`（主菜单/新世界/加载/世界 HUD 四屏，`ScreenRegistry`、`UiState→UiFrame→UiBackend`（Cpu/Null）、`Theme` 9 令牌、`i18n`、5×7 像素字体）；main `wb_app/Cargo.toml` 仍未启用 `bevy_ui`/`bevy_text`；无 `UiPlugin` 在 main | 分支采用**自绘 CPU UI 抽象**（`UiFrame`/`UiBackend`）而非 `bevy_ui`；需主进程裁决这与 R0/ARCH 的"bevy_ui 资源"口径及 feature 授予表是否一致 |
| 12 | HUD/工具栏/观察器/编年史/存读档面板（V0-12）+ 输入路由/脚本（V0-14） | **在飞·新派 + 已提交待审** | `feat/v0-14-input-script` @ `6257bd1` 已提交（ahead=2，见 #9）；`feat/v0-12-hud-panels` **新派 worktree**（head=e41b7fb，尚无新提交）；`feat/i5-first-screen` 含 WorldHud screen skeleton；main 无 | HUD 面板/观察器/编年史/存档面板本体仍待 v0-12 落地；UI-SCR-04/05/06/09/12/15 在 main 仍 0 编码 |
| 13 | 真实存档往返（V0-03：段 5/7/8/11/14/16/18A/18D + SaveCodec/SaveStore/自动存档/18A ≤8 MiB） | **部分已合（内核测试级）+ 在飞·WIP** | main：`wb_save` 全模块（含 18A RLE/RAW、timeline、world_hash、migrate）+ `full_stack` T07（save@400→load 续跑 400 一致）/T08（1 字节损坏拒载）/T09（NWRP 1000 tick）/T11（批量 edit 往返）/T17（实体/暖层）通过；worktree `v0-03-save-roundtrip`（head `45353a2`）有未提交 `wb_save/src/session_io.rs`、`tests/session_roundtrip.rs`、`terrain.rs`/`lib.rs` 改动（dirty）；无审校 | 真实 `SessionSaveSource`/`SaveCodec` 实现未入分支/main；`full_stack` 为内核管线级，不含 life/econ/ai/poli/wx 业务状态；i5-first-screen 用 `TestEntity` 最小档（审校需判是否"假存档"边缘） |
| 14 | 编年史/事件生产者接线 + `SimChronicle`（V0-17） | **在飞·WIP 未提交** | main 有 `wb_sim::story`（`4d45329`）与 `content/lore` 14 文件；worktree `v0-17-chronicle-feed`（head `45353a2`）有未提交 `wb_sim/src/chronicle.rs`、`chronicle/`、`tests/chronicle_feed.rs`、`lib.rs` 改动；无审校 | 仍缺生产者接线；V0-P09/FHE-T08 阻塞 |
| 15 | 音频 Null 路径 + `--audio-null` 确定性 + 缺失回退（V0-15） | **部分已合 + 在飞待审** | main `wb_render::audio`（`5bc164b`：AudioDirector/总线/声部/cue 表 270/event/music/NullBackend trait，39 tests）——未接 wb_app、无 `--audio-null` CLI；分支 `feat/i6-audio-kira` @ `88c5648`（ahead=1，22:52 提交）：AudioBackend trait + NullBackend + kira backend（feature-gated）+ `--audio-null` + AudioDirector 桥 + tests + `tools/audio/gen_placeholders.py`（+3770/−26），未审未合 | 分支审校待派；V0 只需 Null 路径 |
| 16 | `verify_v0` 脚手架 + CI 修复 + 截图基线 + soak/性能门禁 + 独立审校（V0-16/V0-18） | **在飞·已提交待审 + 新派** | `feat/i0-verify-entry` @ `a4889f6`（ahead=1，22:29）：`scripts/verify.{sh,ps1}` + CI workflow + 报告（+1747/−229）；`fix/patrol-e-ci` @ `4527786`（ahead=1，22:37）：dependency-gate 修复 + patrol-E quick fixes（+636/−176）；`v0-16-verify-scaffold` WIP（`scripts/`、`tests/screenshots/v0/`、`.gitignore`）；`v0-18-soak-longrun` **新派**（head `b574f0c`，dirty~6）；main 无 `scripts/`、`tests/screenshots/` 仅 1 张、CI 红（H-14 OPEN） | 三者均未合/未审；`i0-verify-entry` 与 `fix/patrol-e-ci` 都改 `.github/workflows/ci.yml` 与 scripts，需合并顺序 |
| 17 | `arch-passgrid-cell-fix`（PassGrid 归属死锁，arch P0-5） | **在飞·已提交待审** | 分支 `fix/arch-passgrid-cell-fix` @ `f9c6a06`（ahead=1，22:28）：PassGrid 归属死锁 + Cell 排序统一 wb_api + 时间常量集中 wb_core（+1716/−370），未审未合；main `wb_path`/`wb_world` 未变 | V0-06 移动前置；Cell 排序变更需重录 golden（r1/台账 H-05/H-09 已注明） |
| 18 | 面板/注册表派生与图标（`toolbar.ron`/`panels.ron`/icons 30 个） | **部分已合 + 在飞** | main：`content/powers.ron` 52 项 + `registry.ron`（83 tags）+ `onboarding.ron`（52 tooltips）已合 `46f4fda`；图标在 `feat/i6-real-assets-a1` @ `9061d24`（24+ icons，待审）；`i5-atlas` 的 `IconId`/registry 已合 `8b3d26e`；UI 面板派生随 `v0-12` 新派 | 图标仅 24+（规划 30）；`toolbar.ron`/`panels.ron` 未见在 main |

**计数**（与回执一致）：**已完成·已合 1**（#2）｜**部分已合 6**（#4/#6/#7/#10/#13/#15）｜**在飞·已提交待审/待合 7**（#1/#3/#8/#9/#11/#16/#17）｜**在飞·WIP 未提交 2**（#5/#14）｜**在飞·新派/子件 2**（#12/#18）｜**完全未派 0**。合计 18。

---

## 3. U40 八步闭环真实状态（main `3d59423`）

判定口径：**PASS（端到端）** = main 上有入口/主循环可走通并有可复跑证据；**半通（测试级/数据级）** = 内核/数据在 main、集成测试或数据测试证明零件可用，但无游戏入口/主循环消费；**分支级** = 仅未合分支/未提交 WIP 有实现；**未通** = 均无。

| 步骤 | D40 判据 | 本轮判定 | main 证据 | 在飞/分支证据 | 差距（P0） |
|---|---|---|---|---|---|
| ① 新游戏 | 启动→主菜单→新世界创建→开始 | **未通（分支级）** | 无菜单/新游戏页；`wb_app` `parse_args` 仅 `--screenshot/--frames/--zoom/--width/--height/--seed/--smoke`；UI-SCR-01/02/03/29 仍 `[缺口]` | `i5-first-screen` e41b7fb：AppState MainMenu→NewWorld→Loading→World/Paused；四屏 `ScreenRegistry`；`v0-14` 6257bd1：Scripted InputBackend + `--screenshot-script` | 合入审校+bevy_ui/依赖白名单裁决；UI-SCR-01/02/03 |
| ② 生成世界 | 新游戏触发 gen 17 步并进入 WorldView | **未通；半通（测试级/CLI 辅助）** | `wb_world::gen` 17 步在 main（`85801d1`）；`6e43b77` 增 `GenerationJob`/阶段快照/PreviewFrame + `wb_headless gen-progress`（分步 JSON，非 PNG、非游戏入口）；`full_stack` t01/t02/t04/t05/t11 在测试中跑 gen→sim→save；`wb_app` 仍 DemoWorld；无火种开局/预热 150 | `i5-first-screen` session.rs `LoadJob` 分帧 17 步；`v0-05` 4efbb70 bootstrap；`i6-realdriver` 06f570d RealDriver gen；`v0_slice.ron` 3d59423 场景阶段 gen/bootstrap | 合入真实入口；spin-up 150、map-preview、火种（v0-05） |
| ③ 看到画面 | 真实生成世界渲染 + 相机缩放/平移 + HUD | **未通（分支级）** | `wb_app` 仍 DemoWorld 128×128、160 假实体、程序化 512² 图集、991 实例 2 draw calls（`tests/screenshots/i5_wbrender.png` 唯一）；`wb_app` 无输入/无 bevy_ui；`i5-atlas` 仅元数据注册表；`assets/`=0 | `i5-first-screen` e41b7fb：真实 WorldData(WorldView)、近/中/远 LOD、拖拽/WASD、滚轮锚点缩放、10 张 Bevy 截图（`01_main_menu.png` … `10_world_speed2_after_ticks.png`）+ `v0_first_screen_metrics.json`；`i6-real-assets-a1` 9061d24 资产 96k 行 | 合入审校；真实资产合入；HUD 面板（v0-12） |
| ④ 时间流动 | 8 阶段在真实世界固定步跑起来 | **未通（分支级）** | main **无 `Simulation`/`GameSession`/`session/`**；`wb_headless` 仍 ToyDriver（`cli.rs` 写死）；`wb_sim` 6 业务模块在 main 但无装配者/无调用方；`full_stack.rs` 的 `PipelineSim` 为测试内执行器（审校 P2-1 自述"只做确定性地形编辑+周期事件，不含 AI/经济/生态/生命/天气业务系统"） | `arch-sim-composition-root` 050fb27（`wb_sim::Simulation` 组合根 + `wb_api/sim.rs` + session/{host,tick,systems,view_source,save}）；`v0-05` 4efbb70 bootstrap；`i5-first-screen` wb_app::session::GameSession（Scheduler + tick_life/step_economy/tick_story/planning_phase_step + 最小移动胶水）；`i6-realdriver` 06f570d | 三套栈收敛为唯一 `GameSession`（G-R2-P1-01）；合入后跑 `v0_slice` 真驱动 |
| ⑤ 生物活动 | content 生物+AI 在画面中可见活动 | **未通；半通（数据级）** | `content/` 101 物种/104 规则/52 神力/26 生境在 main 且 `wb_data` content_pack 加载 0 errors；`wb_sim::life/ai/econ/poli/story/wx` 在 main；但 `wb_data` 无运行时调用方（仅 `use wb_data as _;`）、无 `ContentSource`/`bundle`（v0-04 WIP）、无 fauna（v0-06 WIP）、无 `wb_world::ecol`（i6-eco 未合）、wb_app 实体仍 160 demo 个体 | `v0-04-content-bundle` 0ff9303 + WIP（`wb_data/src/source.rs`、`wb_sim/src/content/`）；`v0-05` bootstrap 初始动物；`v0-06` fauna WIP；`i6-eco` a4f65de（V1） | 内容运行时 adapter（V0-04）；fauna/姓名/动作原因目标（V0-06）；画面绑定（V0-10） |
| ⑥ 玩家干预 | 至少一个神力生效并有可见反馈（预览/回执/动画/音） | **未通（内容/系统在 main，链路在分支）** | main：`content/powers.ron` 52 项、`wx`、`wb_world::edit` 在 main；`CommandKind` 仅 `Power(PowerOp)`、`PowerHandler` 无实现、无 `PowerService`/冷却/`Receipt`/`RefuseReason`/`FxEvent`/撤销；UI-SCR-05 未编码；`v0_slice.ron` 神力阶段断言标 `pending` | `i6-powers-handlers` b65b427（CommandKind 补全 + PowerHandler 生产实现 + 12 示范神力 + registry + tests，未审未合）；`i5-first-screen` 含 `--screenshot-script` 流程脚本骨架（v0-14） | 合入审校；与 v0-01 PowerHandler 签名对齐；预览圈/Fx/toast/撤销 |
| ⑦ 存读档 | wb_save 往返 + 读回继续跑 | **未通；半通（内核测试级）** | `wb_save` 在 main：WBSV TOC/分段/迁移/18A RLE/回放 NWRP/timeline/world_hash；`full_stack` T07（save@400→load→续跑 400 与连续跑 world_hash 一致）、T08（1 字节损坏拒载）、T09（回放 1000 tick 链）通过；`i5_wbrender` 无存档；`wb_headless` 无 `--load`/replay CLI 真驱动；`i5-first-screen` 分支用 `SaveBuilder` + `TestEntity` 最小档 | `v0-03-save-roundtrip` WIP（`wb_save/src/session_io.rs`、`tests/session_roundtrip.rs`）；`i6-realdriver` 06f570d 修了 `--load`+`--commands` 分叉/时间轮续排 P1（审校复验建议合并）；`v0_slice.ron` save@120/load@121 断言待真驱动 | V0-03 真实段编码 + 自动存档时间轮 + ≤8 MiB + UI/CLI 接线；审校"非假存档" |
| ⑧ 连续游玩循环 | 可反复游玩、不崩、哈希一致、可截图/录屏 | **未通（分支级目标）** | 不存在"一次完整游玩"：无主循环/无真实世界/无 UI/无存档往返证据；`v0_slice` 干跑在 ToyDriver 下全部真实断言 `pending`；V0-P01…P18 全部未 PASS | `i5-first-screen` 10 张截图+metrics 为 Iter-1 级证据雏形；`v0-14` `v0_flow.json` 脚本；`v0-16` `scripts/` + `tests/screenshots/v0/` WIP；`v0-18` 新派 soak | 需 Iter-1→Iter-3 顺序合入后才有端到端证据；3 人内测/5 人 FHE 走查未做 |

**结论：0/8 端到端 PASS；3/8 具"测试级/数据级半通"（②⑤⑦）；①③④⑥⑦ 在分支已提交待审（未合）；⑧ 仍是目标态。** 与 r1 相比，r1 的"所有零件零散"已变成"零件基本齐、集成在分支、契约闸门未开"；瓶颈从"没有实现"转为 **"合并顺序 + 组合根收敛 + 契约合入"**。

---

## 4. 需求状态重算（`GAME_DEV_REQUIREMENTS.md` 逐行 vs main `3d59423`）

### 4.1 现行文件（v2.2）逐行统计（脚本解析，22:43 版 1177 行）

| 族 | 总数 | `[已实现-最小]` | `[待合]`/`[部分待合]`/`[待合/进行中]` | `[缺口]` | `[延后]` | `[已实现]`（通过验收） |
|---|---:|---:|---:|---:|---:|---:|
| F-01…F-196 | 196 | 51 | 44（42 待合 + 1 部分待合 + 1 待合/进行中） | 96 | 5 | 0 |
| UI-SCR-01…31 | 31 | 0 | 5 | 26 | 0 | 0 |
| ART-01…40 | 40 | 2 | 3 | 35 | 0 | 0 |
| AUD-01…28 | 28 | 0 | 27 | 1 | 0 | 0 |
| PLY-01…30 | 30 | 0 | 2 | 28 | 0 | 0 |
| NFR-01…47 | 47 | 无状态列（不可逐条判定） | — | — | — | — |
| **合计** | **372** | **53** | **81** | **186** | **5** | **0** |

### 4.2 与 main `3d59423` 对照后的建议改状态清单（53 条；仅建议，未改 GAME_DEV）

> 新状态一律建议为 `[已实现-最小]`（main 有模块/数据/测试，**不等于验收通过**）；证据列给合并 commit + 模块 + 测试/报告。未列的条目保持原状态或见 §4.3 的边界项。

| 族/来源 | 建议改状态的 ID（现→新） | 证据（merged commit / 模块 / 测试） |
|---|---|---|
| 地形编辑（wbedit） | F-09（待合→已实现-最小） | `d422a0c` merge i1-wbedit；`wb_world::edit` 19 EditOps、46 tests（`impl-review-i1-wbedit`） |
| AI 决策（wbai） | F-43、F-44、F-59、F-60（待合→已实现-最小） | `a74f142` merge i3-wbai；`wb_sim::ai`（UtilityScorer/RuleIndex/JobBoard/MacroLife/planning_phase_step）60 tests |
| 天气/灾害（wx + content） | F-33（待合/进行中→已实现-最小）、F-96、F-97（待合→已实现-最小） | `096e541` merge i6-wx（`wb_sim::wx` weather/hazard 38 passed+1 ignored）；`46f4fda` `content/weather.ron` 13 kinds、`hazards.ron` 14 kinds |
| 内容包（i6-content/content-batch2） | F-28、F-75、F-105、F-125、F-127（待合/缺口→已实现-最小） | `46f4fda`；`content/` 150 文件（101 物种/163 concrete/104 规则/26 生境/16 goods/12 配方/52 神力）；`wb_data/tests/content_pack.rs` 3 + `registry_auras.rs` 4；注：F-105 仅数据侧、UI 图标派生缺；F-127 数据在但**仍冻结**（PL-12/CUT） |
| 聚落/政权/外交/战争 + 继承/观察者 | F-53、F-54、F-83、F-85、F-86、F-87、F-88、F-89（待合/部分待合→已实现-最小） | `6164961` merge i6-poli（poli 48 tests；settlement/territory/realm/diplomacy/war/migration）；`e557e4f` life::events `Inherit`；`4d45329` story `ObserverView` |
| 历史/叙事（story） | F-113、F-114、F-115、F-116、F-117、F-118、F-119（待合→已实现-最小） | `4d45329` merge i6-story（`wb_sim::story` EventLog/chronicle/observer/importance/Sift；60 tests）；F-119 另含 `ec15ce0` `wb_narrative`（可选层） |
| Mod（wbmod） | F-128、F-130（待合/缺口→已实现-最小） | `899a1f5` merge i2-wbmod（73 tests；manifest/deps/5-stage overlay/8 PatchOps/transactional enable/mod_data）；`wb_mod/src/reload.rs` `ReloadTier` T0/T1/T2 + `manager_reload` 测试 |
| 存档/时间轴（timeline） | F-141（缺口→已实现-最小） | `f888a23` merge i6-timeline；`wb_save::timeline`（KeyframeIndex/TimelineScrubber/events/branch + tests/bench） |
| 渲染（wbrender + atlas） | F-144、F-145、F-146、F-147、F-149、F-150、F-154、F-155（待合/缺口→已实现-最小） | `4122a55` merge i5-wbrender（wb_render 94 tests：tiles/layer/instance/`RenderLod`/lighting `SeasonTint`/anim）；`wb_app/tests/screenshot_regression.rs` + `tests/screenshots/i5_wbrender.png` 在 main（需 `bevy_view`）；`8b3d26e` atlas 54 tests |
| 音频数据层（i6-audio） | F-159、F-160、F-161、F-162（待合→已实现-最小）；AUD-03、AUD-07（待合→已实现-最小） | `5bc164b` merge i6-audio；`wb_render::audio`（director/bus/voice/cue/table 270 cue/music/event/tests 39-40）；F-159…162 仅数据/状态机层，真实 kira 与资产未接 |
| 种子卡（seedshare-v2） | F-12、F-187（缺口→已实现-最小） | `1a8754d` merge i6-seedshare-v2；`wb_world::gen::seed_share`（闭集校验/parse wb2-json/roundtrip/fuzz）；F-12 的 P1/P2（WorldSeedDoc/本地库/每日种子）仍缺 |
| 美术（渲染/动画/截图） | ART-05、ART-10、ART-11、ART-26、ART-15（缺口→已实现-最小） | `4122a55` merge i5-wbrender：`anim.rs`（10 fps/40–300 ms/事件帧/AnimLod）、`lighting.rs`（`SeasonTint`/单 pass 契约）、`tiles.rs`；`wb_app/tests/screenshot_regression.rs` 在 main；真实资产仍 0（ART-01/03/04/08/09/16/19/22/24/30 保持缺口） |
| 叙事层（wbnarrative） | PLY-22（待合→已实现-最小） | `ec15ce0` merge i3-wbnarrative（89 tests；proposal/adjudicator/log/模板+桩叙述器/录制回放键/熔断；LLM 可选默认关） |
| **小计** | **53 条：F 45 + ART 5 + AUD 2 + PLY 1（其中待合/部分待合/进行中→已实现-最小 45；缺口→已实现-最小 8）** | — |

**建议改后的状态分布（若全部采纳）**：F 196 = 已实现-最小 96 / 待合 5（F-27、F-29、F-31、F-104、F-171）/ 缺口 90 / 延后 5；ART 40 = 7 / 0 / 33；AUD 28 = 2 / 25 / 1；PLY 30 = 1 / 1（PLY-21 联机协议已合但冻结）/ 28；UI-SCR 31 = 0 / 5 / 26；`[已实现]`（通过验收）仍为 **0**。

### 4.3 边界项（不建议本轮升级，需主代理/需求子进程裁决）

- **F-104（冷却/消耗/限额）**：`wx` 在 main，但冷却限额主要随 `i6-powers-handlers`（未合）→ 维持 `[待合]`。
- **F-171（BenchReport 与四档基准）**：bench 骨架在 main，真实 driver 未接 → 维持 `[待合]`。
- **F-142（If-世界分支）**：`wb_save::timeline::branch.rs` 仅有 `BranchNamespace`/`BranchMeta`/`branch_diff` 占位（`mod.rs` 注释"不接线，写操作返回"）→ 建议 `[待合]` 或维持 `[缺口]`（不计为已实现）。
- **F-22（元素层存档段 18C）**：文档称 18C 占位/跳过 → 维持 `[缺口]`（H-21 已登记）。
- **PLY-21（多人合作）**：`b574f0c` 已合 `wb_net` 协议层（99 tests），但玩法/大厅为 CUT 冻结 → 可标 `[已实现-最小]`（仅协议层）+ `[冻结]`，或维持 `[待合]`；不建议计入可玩进度。
- **F-136 / F-135 / F-173 / F-169 / F-172**：已是 `[已实现-最小]`，本轮只需在"状态文本"里补 `f888a23`/`bef6e66`/`3d59423`/`m1` 证据戳（无状态变化）。
- **UI-SCR-01…31**：main 无任何页面编码；`i5-first-screen` 分支未合，不计；全部维持现状；其中 UI-SCR-05（神力内容在 main）、UI-SCR-08（timeline 在 main）、UI-SCR-09（story 在 main）、UI-SCR-12（wb_save 在 main）的"数据基础"注释可更新，但页面状态仍 `[待合]`/`[缺口]`。
- **F-06/F-11/F-37/F-38/F-98…F-112/F-143 等 V0 关键项**：main 仅部分子件，维持 `[缺口]`/`[已实现-最小]`，不升级。

### 4.4 总账与 main 一致性核查（结论：**不一致，需 `game-dev-requirements` 子进程重排**）

| 位置 | 总账写法 | main `3d59423` 实测 | 判定 |
|---|---|---|---|
| 头部"当前实现基线" | `f5fba43`（`git merge-base --is-ancestor f5fba43 main` = **否**，是旧分支头） | `3d59423` | **失准** |
| 头部"未合 main（11）" | 11 个（含 i1-wbedit/i1-wbhash/i2-wbmod/i3-wbnet/i5-atlas/i6-content/i6-wx/i6-pipeline-roundtrip/content-batch2 等） | **21 个**（见 §1.3） | **失准**（至少 13 个已合项仍列未合，且缺 12 个新在飞分支） |
| §7.1 汇总 | F 51/46/99；UI 3/4/24；ART 0/6/34；AUD 0/27/1；PLY 0/2/28 | 逐行：F 51/44/96+5 延后；UI 0/5/26；ART 2/3/35；AUD 0/27/1；PLY 0/2/28 | **汇总与逐行不一致**（UI/ART/F） |
| §7.2 已合实现表 | 仍以 v2.0 快照（未含 wb_render/audio/wb_mod/wb_net/wb_narrative/wx/poli/story/ai/hash/timeline/seedshare/pipeline/atlas/内容包） | 全部已合 | **滞后 12+ 合并** |
| §7.3 未合分支表 | 19 行旧表（多为已合分支） | 21 个未合分支，内容完全不同 | **不可用** |
| §2.3 / §2.8 标题 | F-23…F-40 / F-83…F-96 | 表内 F-23…F-36 / F-83…F-95（F-37…40 属 LIFE；F-96 属 WX） | **标题范围错**（r1 遗留） |
| §6.1 NFR | 47 条无状态列 | 仍无 | **不可逐条判定**（r1 遗留） |
| WON'T 附录 | 无独立节（仅 §8.7 冻结表） | 仍无 | 建议补（r1 P1-04 遗留） |
| 变更记录 | v2.2（22:43） | 之后又有 12 个 main 提交 | 未记 |

---

## 5. 缺口 Top 10（按 U40 可玩性与 Iter 节拍排序）

| 排名 | 缺口 | 对应 V0 阻塞 / 需求 | 现状与证据 | 为什么排这个名次 | 最小下一步 |
|---:|---|---|---|---|---|
| 1 | **`wb_api::session` 契约合入（闸门）** | #1 / V0-01；F-63/98/113/132/139/169 | 分支 `45353a2` 已审 8.5 有条件通过、P0=0 可合并；**未合**；main 无 `wb_api/src/{session,chronicle,save}.rs` | 不开闸，所有 V0 下游都无法基于统一契约 rebase，已产生三套会话栈 | 立即合 `feat/v0-01-wbapi-contracts`；同步登记 R0 v0.4 `V04-V001…V007` 并让小补丁闭合 P1-1/P1-2/P1-4 |
| 2 | **三套会话/驱动栈收敛为唯一 `GameSession`** | #3/#7/#8 / V0-02/08/09 | `arch-sim` 050fb27（wb_sim::Simulation + wb_api/sim.rs + wb_headless real_driver/sim_save）vs `v0-05` 4efbb70（wb_sim/src/session/bootstrap.rs）vs `i5-first-screen` e41b7fb（wb_app::session::GameSession，自写 Scheduler+移动胶水）vs `i6-realdriver` 06f570d（独立 RealDriver，位于 wb_headless） | D40 禁"第二套循环"；两分支都写 `wb_sim/src/session/mod.rs` 必冲突；不收敛就会产出 demo 拼接 | 主进程裁决唯一组合根（建议 `wb_sim::session::SimSession` 实现 `wb_api::GameSession`）；V0-02 合并 `arch-sim`+`v0-05`；`i6-realdriver` 改 `Box<dyn GameSession>` 适配；`wb_app` 改为消费 `wb_sim::session` |
| 3 | **第一屏可玩构建合入 + 依赖白名单裁决** | #8/#9/#11 / V0-09/10/11；UI-SCR-01/02/03/04；F-143…158 | `feat/i5-first-screen` e41b7fb 已提交（36 files/+8654，10 张截图、38 wb_app 单测、主菜单/新世界/Loading/HUD、真实 gen、相机/缩放、CPU raster）；未审未合；main 仍 DemoWorld；分支给 wb_app 新增 `wb_world/wb_sim/wb_save` 依赖（R0 CRATE-13 白名单未含 wb_world）；main Cargo 仍无 bevy_ui/bevy_text | Iter-1「生成→看见世界」的唯一现成载体；也是 V0-P01/02/03 的直接证据来源 | 派审校（重点：依赖越层裁决、UI 抽象是否取代 bevy_ui 口径、存档 TestEntity 是否"假存档"）；合并前同步 R0/GATE-02 白名单与 feature 授予表 |
| 4 | **神力闭环（CommandKind 全变体 + PowerHandler + 12 神力 + 回执/撤销）** | #6 / V0-07；F-98…F-105/F-111；UI-SCR-05 | `feat/i6-powers-handlers` b65b427 已提交（+8653/−45，含 powers/tests.rs 1647 行）；未审未合；main `CommandKind` 仍仅 `Power(PowerOp)` | 第 ⑥ 步"玩家干预"的唯一直接实现；FHE-T04/05/12 的全部依赖 | 派审校；对齐 v0-01 的 `PowerHandler::{preview,resolve}`/`PowerPreview` 占位类型（v0-01 P2-10）；`wx` 已合，可合后排 `v0_slice` 神力断言 |
| 5 | **生物行为 + 火种开局（fauna/姓名/动作原因目标/移动）** | #4/#5 / V0-05/06；F-31/F-37/F-43…F-45/F-54/F-68…74 | `v0-05` 4efbb70 已提交（bootstrap 1598 行 + tests）；`v0-06` **仅 WIP 未提交**（fauna/ + behaviors.rs）；`arch-passgrid-cell-fix` f9c6a06 已提交待审；main 仍无 fauna/姓名/EntityExtView 运行时 | Iter-2「时间流动+生物活动」的核心；没有它世界"不动、没人可看"；V0-P06/P07 无法过 | 督促 v0-06 提交分支并派审；先合 `arch-passgrid-cell-fix`（PassGrid 归属，需重录 Cell 排序 golden）；V0-05 随 V0-02 合 |
| 6 | **真实存档往返（V0-03：session_io/段 5/7/8/11/14/16/18A/18D + 自动存档 + ≤8 MiB）** | #13 / V0-03；F-132/133/135/185；T-next-12 | `v0-03-save-roundtrip` 仅 WIP（`session_io.rs`、`session_roundtrip.rs`）；main `wb_save` 内核+full_stack 测试在，但无业务状态段编码、无 `SessionSaveSource` 实现、无自动存档时间轮接线；`i5-first-screen` 只用 `TestEntity` 最小档 | M9 出口硬门槛（DA-06、"非假存档"）；Iter-3 核心 | 把 v0-03 纳入"提交→审校"队列；基于 v0-01 `SessionSaveSource`/`SaveCodec` 实现；把 `full_stack` T07/T08 升级为含 life/econ/story/wx 状态的 T20；补 `save_bytes@1024² ≤ 8 MiB` 实测 |
| 7 | **UI 页面/HUD/观察器/编年史/存读档面板 + 输入脚本** | #12 / V0-12/14；UI-SCR-04/05/06/09/12/15 | `v0-14` 6257bd1 已提交（InputBackend/Router/Map + `--screenshot-script` + `v0_flow.json`）；`v0-12-hud-panels` 刚新派（无提交）；main UI 0/31 | Iter-2/Iter-3 的玩家可见界面；FHE 的"不空转/反馈闭环"靠 HUD/toast/观察器承载 | v0-14 审校并合（依赖 i5-first-screen 的 input 目录，注意文件重叠：e41b7fb 有 `input/mod.rs`、6257bd1 有 `input/{mod,backend,event,keymap,router,state}.rs` 需并集）；v0-12 基于合入后的 first-screen 起 |
| 8 | **编年史/事件生产者接线（V0-17）** | #14 / V0-17；F-51/F-113…117；UI-SCR-09 | `v0-17-chronicle-feed` 仅 WIP（`wb_sim/src/chronicle`、`tests/chronicle_feed.rs`）；main `wb_sim::story` 数据层已合但无生产者 | V0-P09「编年史/事件面板」与 FHE-T08「60 s 首条编年史」依赖它 | 提交 v0-17 分支；按 v0-01 `ChronicleView` 实现 `SimChronicle`；与 v0-06/07 的事件源对齐 |
| 9 | **A1-lite 真实美术资产 + artqa** | #10 / V0-13；ART-01/03/04/08/16/19/22/30 | `feat/i6-real-assets-a1` 9061d24 已提交（41 files/+96,469：tiles/decor/24+ creatures/24+ icons/fx/palette/atlas meta/`tools/art/validate_assets.mjs`）；未审未合；main assets 0；`i5-atlas` 已合 8b3d26e（atlas registry，54 tests） | 画面底线"像游戏不是色块"；Iter-1 artqa 0 hard fail 的前置；审校需查许可/AI 披露/64 色板/锚点 | 派审校（含独立美术审校）；审校通过即合；随后用 `i5_atlas` 的 registry 校验真实 `atlas.json` 并出 `artqa` 报告；补字体 OFL/CREDITS |
| 10 | **verify_v0 / CI / soak 门禁** | #16 / V0-16/18；F-169/172/173；NFR-10/11/37 | `feat/i0-verify-entry` a4889f6 已提交（scripts/verify + CI + 报告）；`fix/patrol-e-ci` 4527786 已提交（dependency-gate 修复）；`v0-16-verify-scaffold` WIP（scripts/、tests/screenshots/v0/）；`v0-18-soak-longrun` 新派；main scripts=0、CI 红；`v0_slice.ron` 干跑器已合（3d59423）但真实断言 pending | 没有 `verify_v0` 与修复后的 CI，就没有客观门禁证明"能玩"；Iter-1/Iter-4 出口都引用它 | 合 `fix/patrol-e-ci`+`i0-verify-entry`（两分支都改 ci.yml，选一个 rebase 到另一个）；把 `wb_scenario_check` 作为 `verify_v0 --fast` 的一部分（当前干跑对 pending 的诚实报告可直接进 CI）；合 `v0-16` 后跑全量 |

（次级/非 V0 但这轮要记账的：V0-15 音频 Null 路径 `i6-audio-kira` 88c5648 已提交待审，属 V0 边缘；07 章 custody `i3-m5-custody-jobs-build` 256dbb5 已提交但按通盘分诊为 V1，不阻塞 V0；FHE-R01…R05 五个 P0 风险仍全部成立——因为对应 main 状态未变。）

---

## 6. 资源利用评估与冻结检查（对照 D41 34 槽位 / D43 冻结清单）

### 6.1 在飞任务盘点（git 实测 23:19）

- **worktree 总数 44**（含 main 1 + 活跃在飞 ~30 + 审校/合并临时 worktree ~5 + 已合未清理/陈旧脏 worktree 若干）。
- **有 commit 未合（ahead≥1）的 worktree（19 个）**：`arch-sim-composition-root`（050fb27）、`i0-verify-entry`（a4889f6）、`i3-m5-custody-jobs-build`（256dbb5）、`i5-first-screen`（e41b7fb）、`i6-audio-kira`（88c5648）、`i6-baseline`（ba33787）、`i6-eco`（a4f65de）、`i6-evo-observatory-p0`（536bb49）、`i6-perf-regress`（036b4bd）、`i6-powers-handlers`（b65b427）、`i6-real-assets-a1`（9061d24）、`i6-realdriver`（06f570d）、`v0-01-wbapi-contracts`（45353a2）、`v0-03-save-roundtrip`（45353a2 + WIP）、`v0-04-content-bundle`（0ff9303 + WIP）、`v0-05-session-bootstrap`（4efbb70）、`v0-12-hud-panels`（e41b7fb）、`v0-14-input-script`（6257bd1）、`v0-17-chronicle-feed`（45353a2 + WIP）、`fix/arch-passgrid-cell-fix`（f9c6a06）、`fix/patrol-e-ci`（4527786）。
- **仅 WIP 未提交（worktree dirty）**：`v0-06-fauna-behavior`（fauna/ + behaviors.rs）、`v0-16-verify-scaffold`（scripts/ + tests/screenshots/v0/）、`v0-18-soak-longrun`（新派，dirty~6）、`fix-m14-hash-patrol-c`（dirty~30–73 行）、`content-registry-addendum`（dirty~14，陈旧）、`i6-fonts-ui-assets`（dirty~2，陈旧）等。
- **审校/合并临时 worktree**：`_review-i5-first-screen`、`review-simroot-merge`（ahead=4, dirty~11）、`review-i5-atlas-parse`、`review-main-atlas-parse`、`_review-i5-merge`（dirty~30）→ 说明审校/合并 runner 正在消化队列。
- **估算**：实现任务 ~22–24 + 审校/合并 ~5–6 ≈ **27–30 在飞 / 34 槽**，约余 **4–7 槽**（主进程 ListAgents 为准）。相对 r1（32 / 32 满）略降，但**结构更偏 V0**：V0 相关占 ~17–19 个（v0-01/03/04/05/06/12/14/16/17/18、i5-first-screen、i6-powers-handlers、i6-real-assets-a1、i6-realdriver、i6-audio-kira、i0-verify-entry、fix-patrol-e-ci、arch-sim、arch-passgrid）。
- **可补位建议**：① 派 **审校** 给已提交待审的关键分支（当前无审校的：`i5-first-screen`、`i6-powers-handlers`、`i6-real-assets-a1`、`arch-sim-composition-root`、`v0-05`、`arch-passgrid-cell-fix`、`i0-verify-entry`、`fix/patrol-e-ci`、`v0-14`、`i6-audio-kira`、`m1-gen-spinup-preview`（已合→追认）、`v0-slice-scenarios`（已合→追认））；② 派 **合并 runner/冲突裁决** 给 `v0-01`（审校已过、直接可合）与 `i6-realdriver`（复验已过建议合并）；③ 派 **v0-03/v0-17/v0-06 收口催促**（提交分支）；④ 余槽可派 `v0-07` 神力与 `v0-01` 合并后的小补丁（P1-1/P1-2/P1-4）；⑤ 暂不新派任何 V1/V2。

### 6.2 D42/D43 冻结清单检查（谁还在跑非 V0）

| 在飞项 | MVP 标签（MVP_SCOPE_TRIAGE） | 状态（实测） | 处置建议 |
|---|---|---|---|
| `feat/i6-eco`（a4f65de, ahead=4） | **V1**（T-next-04 运行期生态气候） | 已 merge main、P1×3 修复中 | 继续收尾但**不占 V0 审校/合并槽**；允许完成合入后入 backlog/V1；不要为其新开子任务 |
| `feat/i6-evo-observatory-p0`（536bb49, ahead=1） | **V1**（I-08 P0 只读，F-189） | 已提交待审 | 冻结审校优先级至 V0 关键分支之后 |
| `feat/i6-baseline`（ba33787, ahead=1） | **V1**（低优先，docs/基准） | 已提交待审 | 并入 perf-regress/后续，不占槽 |
| `feat/i6-perf-regress`（036b4bd, ahead=3） | **V1**（常驻性能回归） | 修后复验"可合并"待合 | 同上；V0 后合或最后合；`v0-18-soak` 已新派可承接 V0 最小性能/soak |
| `feat/i6-audio-kira`（88c5648, ahead=1） | V1 资产侧 / **V0 仅需 Null 路径**（V0-15） | 已提交待审 | 可降并发；审校后合（其 Null 路径/`--audio-null` 恰好服务 V0-15） |
| `feat/i3-m5-custody-jobs-build`（256dbb5, ahead=1） | **V1**（07 章整章；T-next-05） | 新提交待审 | 不阻塞 V0；V0 关闭后优先合 |
| `fix/m14-hash-patrol-c`（worktree dirty） | **V1**/hardening（哈希小修） | 在飞 WIP | 入 hardening backlog；V0 期间只守不增 |
| `i6-fonts-ui-assets` / `content-registry-addendum` / `i6-atlas` 旧 worktree | 已合/陈旧 | 有脏文件或空壳 worktree | 清理陈旧 worktree（主进程 D20 允许精确清理）；陈旧脏文件确认是否需保留，不需要则清 |

**已违反字面冻结但已合并、需补裁决记录的两项**：
1. `content-batch2` **batch2 60 物种随 `46f4fda` 合入 main**（D43 冻结原文"content-batch2 已修好则合（仅取 batch1 修复不引入 batch2 60 物种）"；`queue.md` D43 第 35 行；`GAME_DEV_REQUIREMENTS` §8.7 也写冻结 F-127 内容规模阶梯）。合并报告 `merge-i6-content-2026-12-17.md` 记"主进程 SendMessage（i6-content + content-batch2 整包复验通过、可合并）"，说明主进程实际改了口径——建议在 `queue.md`/`SHARED_CONTEXT`/§8.7 登记为 **"48h 内已完成收尾的整包合入例外（batch2 仅作数据在库、不接运行时、不扩规则/V1 前不做行为）"**，避免 G/F 线审计再判违规；同时防 PL-12 被实质突破。
2. `feat/i3-wbnet`（CUT/冻结，联机 P2）已合 `b574f0c`（带 `impl-i3-wbnet-v1` tag）。合并报告称"主进程 SendMessage 确认；偏离时间控制未进 CommandBatch 与根 Cargo overflow-checks 未改可由主进程接受并记 open"。建议同样登记例外并确认其产品面仍冻结（不新派 UI-SCR-20/PLY-21）。

---

## 7. 本轮问题清单（G-R2-xx）

### 7.1 P0（2 条）

| 编号 | 问题 | 证据 | 影响 | 建议 |
|---|---|---|---|---|
| G-R2-P0-01 | **U40 真可玩闭环 main 层仍 0/8**（r1 的 P0-01 未变；H-22 仍 FIXING） | §3 表；main `3d59423` 无 `SimSession`/`GameSession`/`wb_app` 菜单/`CommandKind` 扩/`assets/`；`wb_app` 仍 DemoWorld；`wb_headless` 仍 ToyDriver；`v0_slice` 干跑全部真实断言 `pending` | D40 红线；无法证明"能玩"；V0–V4 全部 `[未运行]` | V0 关键分支按 §8 建议顺序合入；每条合并须在描述中写"对 8 步的哪一步贡献" |
| G-R2-P0-02 | **V0 契约闸门未开、合并优先级倒挂**：`feat/v0-01-wbapi-contracts` 22:54 已审"可合并"却至 23:19 未合；同期合并列车合了 CUT 项 `i3-wbnet` 与两条非阻塞/半相关分支（`m1`、`v0-slice`，后者仅干跑）；21 个未合分支中 V0 下游 10+ 个不能基于统一契约 rebase | `impl-review-v0-01-wbapi-contracts-SUMMARY.md`（P0=0 可合并）；`git log --first-parent`（b574f0c 在 45353a2 审校之后合）；`git branch --no-merged main` | 每多等一轮，三套会话栈的接口漂移/返工越大；合并队列仍是单点瓶颈（r1 P1-07 未解） | 立即把 v0-01 置队首合并（纯增量、无冲突、1391 测试绿），随后按 §8 顺序；合并 runner 每 15–20 分钟向主进程回报队列头 |

### 7.2 P1（7 条）

| 编号 | 问题 | 证据 | 建议 |
|---|---|---|---|
| G-R2-P1-01 | **三套（甚至四套）会话/驱动栈并行**：`arch-sim-composition-root` 的 `wb_sim::Simulation` + `wb_api/src/sim.rs`；`v0-05` 的 `wb_sim/src/session/bootstrap.rs`；`i5-first-screen` 的 `wb_app::session::GameSession`（自写 Scheduler+`tick_life`/`step_economy`/`tick_story`/`planning_phase_step`+移动胶水）；`i6-realdriver` 的 `wb_headless/src/real_driver.rs`（独立 SimDriver）；`arch-sim` 也新增 `wb_headless/src/real_driver.rs`/`sim_save.rs`（与 i6-realdriver **同路径**） | 违反 D40"不重复造循环"；合并必冲突；审校口径分裂 | 主进程裁决唯一契约/组合根（`wb_api::GameSession` ← `wb_sim::session::SimSession`）；V0-02 = arch-sim+v0-05 合并；i6-realdriver 改适配器；i5-first-screen 的 `GameSession` 改为桥接 `wb_sim::session`（或明确降级为 V0-09 前临时桩并在合入前替换） |
| G-R2-P1-02 | **`i5-first-screen` 依赖越层与"最小假存档"风险**：分支给 `wb_app` 增加 `wb_world`/`wb_sim`/`wb_save` 依赖，注释自认 R0 `C-03/CRATE-13` 白名单未列 `wb_world`；存档用 `SaveBuilder`+`TestEntity`；UI 用自绘 `UiBackend`/`UiFrame` 而非 `bevy_ui`（未启用 `bevy_ui`/`bevy_text`/`bevy_input` feature） | 合并前须主进程裁决：更新 R0/GATE-02 白名单（`wb_app → wb_world` 只读 / `wb_sim` / `wb_save`）与 bevy feature 授予表，或改由 wb_sim 门面转出；审校须把"TestEntity 存档"判为临时并由 V0-03 替换 |
| G-R2-P1-03 | **总账与 main 全面失准**（见 §4.4）：基线 `f5fba43` 非 main 祖先；未合 11 vs 实 21；§7.3 旧表；§7.1 与逐行不一致；53 条状态待刷；标题范围错；NFR 无状态列；无 WON'T 附录 | 由 `game-dev-requirements` 子进程按 §4.2 清单一次性刷新，并按 `queue.md` D43 记录 batch2/wbnet 例外；补 `audit_requirements.mjs` 门禁防再漂移 |
| G-R2-P1-04 | **看板/台账滞后**：`impl_tasks.csv` 无 V0 行（39 行旧表）；i5-atlas 状态仍 done_pending_review（已合 8b3d26e）；i6-realdriver commit 仍 f963a40（实际 06f570d）；`game_merge_status.md` 落后 2 合并；`queue.md` 未登记 v0-12/v0-18；`ARCH_HEALTH_PATROL_LEDGER.md` main 观测 1a8754d、H-10 未更 | state-steward 重建 `impl_tasks.csv` 为 12 列并登记全部 V0 任务；每合并自动刷新状态文件；ledger 同步 H-10→FIXED、H-12/H-13 待复验 |
| G-R2-P1-05 | **内容"合了但运行时读不到"**：`wb_data::load_dir` 不读根级 `biomes.ron/powers.ron/goods.ron/recipes.ron`（仅 `content_pack.rs` 测试映射）；7 类扩展域（weather/hazards/buildings/tech/jobs/onboarding/lore/species 等）无 Rust schema（`W-UNKNOWN-FILE`）；无 `validate-content` CLI；`v0-04`（ContentSource/build_bundle）仍 WIP 未提交 | 催促 v0-04 提交并审校合入；明确"根文件布局修复（扩 read_dir 或移子目录）"归属；为 V0 最小加载集（creatures/powers/biomes/rules/goods/recipes）补 schema 或明确忽略并记录 `[MVP 简化]` |
| G-R2-P1-06 | **D43 冻结口径与已合内容冲突**（batch2 60 物种已合、i3-wbnet 已合，见 §6.2） | 主进程明文登记例外/修正冻结表述（如"batch2 仅作数据冻结、不接运行时"），并确认 i3-wbnet 产品面继续冻结 |
| G-R2-P1-07 | **合并门禁的审校红线出现缺口**：`m1-gen-spinup-preview`（6e43b77）与 `v0-slice-scenarios`（3d59423）已合 main，但 `synthesis/qa/` 无对应 `impl-review-*` 报告（亦无豁免记录）；另有 11 个已提交关键分支尚未审校（i5-first-screen、i6-powers-handlers、i6-real-assets-a1、arch-sim-composition-root、v0-05、arch-passgrid-cell-fix、i0-verify-entry、fix/patrol-e-ci、v0-14、i6-audio-kira、v0-04 待提交） | 补追认审校（m1/v0-slice）或登记主进程豁免；为待审 11 分支按"越接近合并越先审"派审校，优先 i5-first-screen / powers / real-assets / arch-sim |

### 7.3 P2（5 条）

| 编号 | 问题 | 建议 |
|---|---|---|
| G-R2-P2-01 | 审校发现报告/测试计数多处与实测不一致（v0-01 报告 1365 vs 实测 1391；perf-regress 报告/阈值日期 2026-12-18 而 commit 为 12-17；merge-train-summary 中 8b3d26e 与 6e43b77 顺序倒置为 #9/#8） | 报告由脚本抓取实测；合并列车汇总按 first-parent 排序修正 |
| G-R2-P2-02 | `v0-16-verify-scaffold` 分支已随 `3d59423` 祖先并入而"伪 merged"（head=f5fba43 成为 main 祖先），但其 `scripts/`、`tests/screenshots/v0/` 仍在 worktree 未提交——分支状态在 git 图中不可见 | 改在基于最新 main 的新分支提交；`impl_tasks.csv` 记录 worktree 状态；避免"看起来已合" |
| G-R2-P2-03 | 陈旧/已合 worktree 未清理（`content-registry-addendum` dirty~14、`i6-fonts-ui-assets` dirty~2、`fix-m14-hash-patrol-c` dirty~30–73、`i1-*`/`i4-*`/`i6-worldgen` 等空壳） | 按 D20 精确清理（保留 `i6-eco`/`v0-*`/审校临时树）；清理前确认无未提交价值 |
| G-R2-P2-04 | `full_stack.rs` 头注仍写"feat/i1-wbhash 的 WBH2 统一尚未合入 main"（实际 d7f7d78 已合），文档/注释漂移 | 由 owner 子进程小修；或在下一批 hardening 统一扫旧注释 |
| G-R2-P2-05 | 迁移/兼容：`wb_net` 合并引入 open 项（时间控制未进 CommandBatch、根 Cargo overflow-checks 未改）；v0-01 P2×13（`PowerHandler::apply` 移除但 R0 TYPE-05 仍写 `apply`、`EventView` 跨 crate 同名、`TickClock` 控制状态双份等）未裁决 | 在 R0 v0.4 登记；`fix-m14-hash` 合入时一并处理 `wb_api::HashCadence` 重导出 |

---

## 8. 给主进程的 5 条可执行建议（含 Iter-0/Iter-1 判定）

1. **把合并队列头锁定为 8 个 V0 关键分支（建议顺序）**：① `feat/v0-01-wbapi-contracts`（45353a2，已审可合，立即）→ ② `fix/arch-passgrid-cell-fix`（f9c6a06，V0-06 前置）→ ③ `feat/i6-powers-handlers`（b65b427，先派审校；或审校合并并行）→ ④ `feat/i6-realdriver`（06f570d，复验已建议合并；合并前先定"改 `GameSession` 适配"还是先合后改）→ ⑤ `feat/i5-first-screen`（e41b7fb，先派审校 + 裁决 wb_app 依赖白名单/bevy feature）→ ⑥ `feat/i6-real-assets-a1`（9061d24，派审校/美术审校）→ ⑦ `feat/i0-verify-entry`（a4889f6）+ `fix/patrol-e-ci`（4527786，两分支改同一 CI 文件，选一 rebase）→ ⑧ `feat/i6-audio-kira`（88c5648，V0 Null 路径）。**暂停把审校/合并槽位给 `i6-eco`/`i6-baseline`/`i6-perf-regress`/`i6-evo-observatory-p0`/`i3-m5-custody-jobs-build`/`fix-m14-hash-patrol-c`**（D43 收尾照常，但排在 V0 之后）；同时撤回/后置 `content-registry-addendum` 等陈旧 worktree。
2. **裁决唯一组合根并拆掉重复栈（G-R2-P1-01）**：明文规定 `wb_api::GameSession`（v0-01）为唯一契约，`wb_sim::session::SimSession`（arch-sim 050fb27 + v0-05 4efbb70 合并为 V0-02 单一任务，先做 `review-simroot-merge` 的冲突/接口对齐）为唯一组合根；`i6-realdriver` 的 RealDriver 改为 `Box<dyn GameSession>` 驱动壳（不保留第二套循环）；`i5-first-screen` 的 wb_app 内部 `GameSession` 改为 `SessionBridge` 消费 `wb_sim::session`，其 `TestEntity` 最小存档在 V0-03 合入后替换。可为这一裁决发一个 0.5–1 人日的 `v0-composition-converge` 小任务（或直接并入审校合并）。
3. **更新总账与看板（一次清账）**：派 `game-dev-requirements` 按本报告 §4.2 的 53 条建议刷新 `GAME_DEV_REQUIREMENTS.md`（同时修 §7.1 计数/§7.3 真实 21 未合表/基线 `3d59423`、§2.3/§2.8 标题、NFR 状态列、WON'T 附录、D43 例外）；派 state-steward 重建 `workspace/state/impl_tasks.csv`（12 列含 worktree/branch/status/review/merged_at/tag；登记全部 V0 任务与 21 个未合分支的当前状态/审校/commit），刷新 `game_merge_status.md`（到最新 main）、`queue.md`（在飞列表补 v0-12/v0-18 等）、`ARCH_HEALTH_PATROL_LEDGER.md`（H-10 → FIXED；H-12/H-13 待复验；H-22 状态更新）。建议把 `audit_requirements.mjs`（r1 P2-02 已提）与"合并后状态文件自动刷新"落进门禁，杜绝再漂移。
4. **以 Iter-0b 收口并设 Iter-1 进入闸门**：**现在不宣布 Iter-0 完成/不正式进入 Iter-1**（Iter-0 DoD 7 项仅 1 项完整满足：tests 绿；content 部分满足；wb_api::session 合入 / CI 绿 / `verify_v0 --fast` 可跑 / 无新增 V0 阻塞 未满足）。建议宣布 **Iter-0b（1–2 个波次）**：合并上述 8 个分支 + 跑 `cargo test --locked` 全绿 + `wb_scenario_check v0_slice.ron --strict` 在真驱动下（`i6-realdriver`+`v0-05`+`i6-powers-handlers`）退出 0 + `artqa` 0 hard fail + 3 张首屏截图入仓。**Iter-1 进入条件（建议明文化）**：v0-01 已合且下游 rebase 完成；`SimSession`（V0-02）已合；i5-first-screen 已合（无 DemoWorld 发布路径）；i6-real-assets-a1 已合；`i0-verify-entry`+`fix/patrol-e-ci` 已合且 CI 绿；`wb_data` 经 `ContentSource` 加载 content 0 error。Iter-1 期间并行收口 v0-06/v0-03/v0-17/v0-12 并在 Iter-1 末做第一次 1 分钟 playtest（脚本 `v0_flow.json` + 人工 3 人内测的预演）。
5. **裁决/记录三个口径，避免规则空转**：① batch2 60 物种已合入与 D43 冻结冲突 → 明文改为"数据已入库但 V0 期间冻结扩展（不接运行时行为、不扩规则、不新增批量）；PL-12 对'内容广度'的约束转为'不接入、不扩写'"；i3-wbnet 已合 → 产品面继续冻结、不进 V0/V1。② `i5-first-screen` 的 `wb_app → wb_world/wb_sim/wb_save` 与自绘 UI 抽象 → 在 R0 v0.4 / GATE-02 / TOOLCHAIN 授予表中登记并更新 `ARCHITECTURE_LAYERING_GUIDELINES.md`（或在合并前改为经 `wb_sim` 门面）；若不启用 `bevy_ui`，需明确 UI 后端可替换契约以 `UiBackend`/`UiFrame` 为现行口径。③ 审校覆盖缺口（m1/v0-slice 已合无审校，11 分支待审）→ 补追认审校/豁免记录，并规定"合并前必须有独立审校报告或主进程书面豁免"的门禁。

---

## 9. 下一轮（r3）复检指标（可逐项对比）

1. main hash 与本轮快照 `3d59423` 的 first-parent 差；未合分支数（本轮 21）与列表变化；`v0-01`/`arch-sim`/`v0-05`/`i6-realdriver`/`i5-first-screen`/`i6-powers-handlers`/`i6-real-assets-a1` 是否已合。
2. 测试数（本轮 1652 passed @6e43b77；`3d59423` 待实测）；`verify_all` 门禁状态；CI（dependency-gate）是否已绿。
3. 18 项 V0 阻塞逐项状态（本轮 1/6/7/2/2/0）；目标：下一轮 `已完成 ≥3`、在飞 WIP ≤1、未派 0。
4. U40 8 步 PASS 数（本轮 0/8；半通 3 步）；`wb_scenario_check v0_slice.ron --strict` 是否退出 0 且无 `pending`；`wb_headless scenario v0_slice --driver real ...` 是否可用。
5. `wb_app` 是否仍有 `DemoWorld` 在发布路径；`bevy_ui`/`bevy_text` feature 是否启用或 UI 抽象口径已裁；`tests/screenshots/` 数量（本轮 1，目标 ≥8 张 V0 基线）；`assets/` 文件数（本轮 0）；`scripts/` 文件数（本轮 0）。
6. 总账状态分布：建议后 F 96/5/90/5、ART 7/0/33、AUD 2/25/1、PLY 1/1/28、UI 0/5/26（`[已实现]` 仍 0）；总账基线是否为最新 main；§7.1 与逐行是否一致；NFR 是否已有状态列；WON'T 附录是否已加。
7. `impl_tasks.csv` 是否含 V0 任务行（本轮 0）；`game_merge_status.md`/ledger 是否追平 main；`queue.md` 在飞列表是否与 worktree 一致。
8. 审校覆盖：待审 11 分支中已审数（目标 ≥8）；m1/v0-slice 追认审校/豁免是否记录。
9. 非 V0 在飞数（本轮 7 项）是否下降；D43 例外是否已登记；`i6-eco`/`i6-baseline`/`i6-perf-regress`/`i6-evo-observatory-p0`/`i6-audio-kira`/`i3-m5-custody-jobs-build` 是否已合或冻结。
10. Iter-0b 出口项：`cargo test --locked` 绿、`wb_api::session` 已合、`ContentSource` 加载 content 0 error、`verify_v0 --fast` 可跑、CI 绿、`artqa` 0 hard fail。

---

## 10. 局限与证据索引

### 10.1 局限
- **快照会继续变化**：观测窗口内 main 从 `46f4fda` 推进到 `3d59423`（4 次合并/提交），worktree 分支头亦持续提交；本报告以 `3d59423`（23:13:33）与 23:19 的 git 观测为准，之后若有合并请按 §9 复检。
- 本轮**未运行** `cargo test`/`clippy`/`verify_all`/`wb_scenario_check`（只读 G 线，不写 game 仓/不建 target）；测试数来自 `merge-*.md`/`main-health-check-r1` 的实测报告与 `merge-train-summary-46f4fda.md` 链条（1372→1386→1414→1433→1471→1478→1577→1629→1652，与 main-health 在 `46f4fda` 实测 1478 一致）。
- `3d59423`（v0-slice）合并报告已落盘但测试数/审校状态未记录；`6e43b77`/`8b3d26e` 的独立审校未见。
- 需求状态重算基于对 `GAME_DEV_REQUIREMENTS.md` 表格行的脚本解析（处理 `\|` 转义）与逐项 grep main；"建议新状态"为巡检判定，最终以主进程/需求子进程裁决为准。
- 未访问 `repos/`；未改任何蓝图/总账/状态文件；唯一写入为本报告、SUMMARY 与 INBOX 追加 1 条。

### 10.2 证据索引
- `synthesis/qa/patrol-g-requirements-r1.md` / `-SUMMARY.md`（r1 基线、P0×8/P1×10/P2×6、复检清单）。
- `synthesis/blueprint/MVP_SCOPE_TRIAGE.md`（§0 统计、§1.1–1.8 逐条分级、§2.2 V0 阻塞 18 项、§4 Iter-0…5、§6 建议）。
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（v2.2，1177 行，22:43；§0 基线、§1 UI-SCR、§2 F-01…196、§3 ART、§4 AUD、§5 PLY、§6 NFR/ARCH、§7 差距矩阵、§8.7 D43 裁决）。
- `synthesis/blueprint/V0_PLAYABLE_SLICE.md`（§1.2 V0-P01…P18、§1.5 自动化产物、§4.2 V0-00…V0-18、§4.3 关键路径、§7.1 M9 出口 11 条）。
- `synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（§0.0 D43 口径、§4 FHE-T01…T20、§5.1 FHE-R01…R05、§5.2 FHE-R06…R14）。
- `synthesis/qa/main-health-check-r1.md` / `-SUMMARY.md`（46f4fda：1478 passed/0 failed/10 ignored；verify_all fast PASS 25/WARN 1/SKIP 10；绿核心/黄台账）。
- `synthesis/ops/game_merge_status.md`（23:07 版，main `8b3d26e`，20 合并）；`synthesis/ops/merge-train-summary-46f4fda.md`；`synthesis/ops/merge-{i2-wbmod,i6-poli,i1-wbhash,i6-timeline,fix-patrol-d-p0,i6-seedshare-v2,i6-pipeline-roundtrip,i6-wx,i6-content,i3-wbnet,i5-atlas,m1-gen-spinup-preview,v0-slice-scenarios}-2026-12-17.md`。
- `synthesis/qa/impl-review-v0-01-wbapi-contracts-SUMMARY.md`（8.5/10、P0=0、可合并）、`impl-review-i6-realdriver-SUMMARY.md`（复验 06f570d P1×3 关闭、建议合并）、`impl-review-i5-atlas-SUMMARY.md`、`impl-review-i6-content-SUMMARY.md`、`impl-review-i6-perf-regress-SUMMARY.md`、`impl-review-i6-eco.md`。
- `synthesis/qa/v0-01-wbapi-contracts.md`（QA 速记）。
- `workspace/state/impl_tasks.csv`（22:56，40 行）；`workspace/state/queue.md`（D42/D43；"已派/在飞"节）；`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（22:45，main 观测 `1a8754d`）。
- `game` 只读：`main` `3d59423`（first-parent 14 提交；tags 22 个含 `impl-v0-slice-scenarios-v1` 等）；21 个 `--no-merged` 分支；44 个 worktree；`crates/wb_api/src/{command,power,lib}.rs`、`crates/wb_app/{Cargo.toml,src/lib.rs,src/main.rs,tests/screenshot_regression.rs}`、`crates/wb_headless/src/{cli,driver,gen_progress,scenario_runner}.rs`、`crates/wb_headless/scenarios/{v0_slice,first-minute}.ron`、`crates/wb_headless/tests/{full_stack,v0_scenarios}.rs`、`crates/wb_sim/src/lib.rs`、`crates/wb_render/src/{lib,atlas.rs,atlas/*,anim.rs,lighting.rs,tiles.rs,audio/*}.rs`、`crates/wb_world/src/{lib,eco.rs,gen/progress.rs,gen/seed_share/*}.rs`、`crates/wb_save/src/{lib,container.rs,terrain.rs,timeline/*}.rs`、`crates/wb_mod/src/{reload.rs,manager.rs}`、`content/manifest.ron`、`content/README.md`、`crates/wb_data/tests/content_pack.rs`；分支 `feat/i5-first-screen` @ `e41b7fb`（`crates/wb_app/Cargo.toml` diff + `src/{app_shell,session,state,screens/*,ui/*,raster,scene,headless,metrics,atlas,tour}.rs` + 10 张截图）、`feat/i6-powers-handlers` @ `b65b427`、`feat/i6-real-assets-a1` @ `9061d24`、`feat/arch-sim-composition-root` @ `050fb27`、`feat/v0-05-session-bootstrap` @ `4efbb70`、`feat/v0-14-input-script` @ `6257bd1`、`feat/i6-realdriver` @ `06f570d`、`feat/i6-audio-kira` @ `88c5648`、`feat/i6-eco` @ `a4f65de`、`feat/i3-m5-custody-jobs-build` @ `256dbb5`、`fix/arch-passgrid-cell-fix` @ `f9c6a06`、`fix/patrol-e-ci` @ `4527786`、`feat/i0-verify-entry` @ `a4889f6`、`feat/v0-slice-scenarios` 已合 `3d59423`、`feat/m1-gen-spinup-preview` 已合 `6e43b77`、`feat/i5-atlas` 已合 `8b3d26e`。
