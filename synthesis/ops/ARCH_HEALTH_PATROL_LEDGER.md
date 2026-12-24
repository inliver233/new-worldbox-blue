# 架构 / 健康度巡检台账（ARCH_HEALTH_PATROL_LEDGER）

> 依据：U39/D39 常设巡检制度 + `synthesis/ops/ARCH_HEALTH_PATROL.md`（维度 A–G、节奏、轮值、分诊）+ U42/D42 敏捷迭代协议（`workspace/state/queue.md`）。
> 首轮巡检（2026-12-17 晚）：A/B/C/D/E/F/G 七线报告落盘 `synthesis/qa/`（见下表）。本台账按 **H-01…** 编号逐条登记 **P0 / P1** 的转派任务与关闭状态。
> 状态图例：`OPEN`（未派/待派）｜`FIXING`（已派子进程/在飞 worktree）｜`FIXED`（修复落地，待复验）｜`VERIFIED`（复验通过关闭）｜`WONTFIX`（主进程裁决不做）｜`DEFERRED`（有理由延后并定复检点/到期）。
> 分诊（D42/D43）：`阻塞可玩`（当轮修；P0 默认）/ `非阻塞`（入 **hardening backlog**，不阻塞可玩节拍）。存量债冻结、新增零容忍（V0 期间只守不增）。
> 最新 game main 观测：`f67303a`（2026-12-18T04:16:17+08:00，`merge(chore): hardening S batch 1`；2026-12-21 恢复盘点 A1/A5 快照；写时 main 已继续前进 `9dc0e00`→`785dd4d`，高频推进，以 `git -C E:/新worldbox项目调查/game log --oneline -1` 为准）。
> **健康度快照（main-health-check-r1 @46f4fda）**：**绿（核心）** fmt/clippy/test 全绿 1478 passed / 0 failed / 10 ignored、冒烟全过、git 干净、0 冲突标记；**黄（台账）** 台账/报告曾滞后（本轮已补）、真实 driver 仍缺（i6-realdriver 未合）、H-11/H-14 未闭。
> **恢复盘点快照（2026-12-21，A1/A5/A7 @f67303a）**：`verify_v0 --skip-cargo` exit 1 / FAIL（PASS 4 / FAIL 2 / PENDING 11 / SKIP 3）；V0-P01…P18 实测 **0 已满足 / 14 部分 / 3 未满足（P05/P08/P15）/ 1 未运行（P14）**；U40 八步端到端 **0/8**；r3 巡检未关闭 P0/P1 见 §2.4（正在 `fix/hardening-r3` 等处理）。

## 0. 首轮巡检总览（A–G）

| 线 | 任务 | 报告（`synthesis/qa/`） | P0 | P1 | P2 | 快照 main | 状态 |
|---|---|---|---:|---:|---:|---|---|
| A 架构分层与依赖方向 | `arch-layering-u38` | `arch-layering-u38.md` / `-SUMMARY.md` | 6 | 14 | 9 | `d422a0c` | 完成（综合 6.0/10 基线） |
| B 模块边界与接口可替换性 | `patrol-b-api-interfaces-r1` | `patrol-b-api-interfaces-r1.md` / `-SUMMARY.md` | 4 | 11 | 12 | `d422a0c` | 完成 |
| C 代码质量与规范 | `patrol-c-code-quality-r1` | `patrol-c-code-quality-r1.md` / `-SUMMARY.md` | 1 | 10 | 10 | `f888a23` | 完成 |
| D 稳定性与健壮性 | `patrol-d-stability-r1` | `patrol-d-stability-r1.md` / `-SUMMARY.md` | 2 | 7 | 11 | `d422a0c` | 完成；P0×2 已修（`01bcad4`） |
| E 测试与门禁 | `patrol-e-tests-gates-r1` | `patrol-e-tests-gates-r1.md` / `-SUMMARY.md` | 3 | 4 | 9 | `a74f142` | 完成 |
| F 文档-契约-实现一致性 | `patrol-f-consistency-r1` | `patrol-f-consistency-r1.md` / `-SUMMARY.md` | 5 | 19 | 14 | `5e37b6e`→`d422a0c` | 完成 |
| G 需求覆盖与可维护性/UI 可替换 | `patrol-g-requirements-r1` | `patrol-g-requirements-r1.md` / `-SUMMARY.md` | 8 | 10 | 6 | `d422a0c` | 完成（U40 真可玩闭环 0/8 步） |
| **合计** | — | — | **29** | **75** | **71** | — | — |

**复检时间点**：Standard 巡检每 3–5 轮；**下一轮复检：下一里程碑（M1 / V0）前 Deep 巡检**，届时逐条核验本台账 P0/P1 关闭状态并更新状态列。未关闭 P0（及判为「阻塞可玩」的 P1）不得进入下一里程碑。

## 1. P0 台账（H-01…H-29；29 条）

| H-id | 线/原编号 | 摘要 | 分诊 | 转派任务 | 状态 | 备注/复验 |
|---|---|---|---|---|---|---|
| H-01 | A-P0-1 | 契约空转 + 无 `Simulation` 组合根（wb_api 7 trait 生产实现=0） | 阻塞可玩 | `feat/arch-sim-composition-root` 已合 `53b5d43`（`wb_sim::Simulation` composition root 实现 wb_api traits + shared `SimDriver` in wb_api） | FIXED | 2026-12-18 深夜合并；待下一轮巡检/审校复验（端口接线完整性、wb_v0 装配） |
| H-02 | A-P0-2 | 哈希/BLAKE3 多源（M-14 ①） | 阻塞可玩 | `i1-wbhash`（已合 `d7f7d78`）+ 余项 `fix-m14-hash-patrol-c` | FIXING | wb_core blake3 已入 main；wb_save/wb_data 收敛待 `fix-m14-hash-patrol-c` 复验 |
| H-03 | A-P0-3 | 类型多源（Layer/Phase/Q12/Cell/Command/FirstDivergence） | 非阻塞 | `v0-01-wbapi-contracts`（分支 `45353a2` 未合）+ 类型统一任务 | FIXING | 与 B-P0-3、B-P1 同源 |
| H-04 | A-P0-4 | `wb_sim::ai` 平行 DSL（与 wb_data::dsl 同名异义） | 非阻塞 | 待派（wb_sim::ai 收敛 wb_data DSL） | OPEN | 入 backlog `[D42 非阻塞]` |
| H-05 | A-P0-5 | `PassGrid` 归属死锁（wb_world↔wb_path 禁止依赖） | 阻塞可玩 | `bbbaabe` fix(arch) resolve PassGrid ownership + `78c5320` merge(arch) P0 passgrid merge | FIXED | 2026-12-18 凌晨合入；待复验签 VERIFIED |
| H-06 | A-P0-6 | UI 抽象缺位（UiBackend/UiFrame/UiAction/UiState/ScreenRegistry） | 阻塞可玩 | 第一屏/UI 任务（`i5-first-screen` + UI 契约） | FIXING | 与 B-P0-2、G-P0-02 同源 |
| H-07 | B-P0-1 | 生产模拟聚合根/端口接线缺失（ViewSource/PowerHandler/HookHost/SnapshotSource/SaveSectionProvider/SectionWriter 零生产实现） | 阻塞可玩 | `feat/arch-sim-composition-root` 已合 `53b5d43`（Simulation root + shared SimDriver）+ 各端口实现随分支 | FIXED | 2026-12-18 深夜合并；部分端口（PowerHandler 等）仍需 `i6-powers-handlers` 等收尾，联检复验 |
| H-08 | B-P0-2 | UI 模块化完全缺失（AppShell/Screen 栈/Panel 注册表/Theme/i18n/InputMap） | 阻塞可玩 | `i5-first-screen` / T-next-08/09/10 | FIXING | 与 H-06 同源 |
| H-09 | B-P0-3 | 类型/哈希/常量多口径（StateHash 5 口径、时间常量 6 处、Cell 排序相反、Layer 3/6/4 套） | 非阻塞 | `v0-01-wbapi-contracts` / `fix-m14-hash-patrol-c` / 类型统一 | FIXING | Cell 排序须改后重录 golden |
| H-10 | B-P0-4 | 分支结构冲突（`feat/i5-atlas` atlas/ 目录 vs main atlas.rs E0761、Anim*/Palette 类型重复等） | 非阻塞 | `feat/i5-atlas` 已合 `8b3d26e`（`impl-i5-atlas-v1`，`merge-i5-atlas-2026-12-17.md`；总 1629/0/10） | FIXED | 2026-12-18 深夜：i5-atlas review fixes 合并，冲突消除；待下一轮巡检复验签 VERIFIED |
| H-11 | C-01 | 生产库代码 `unwrap/expect` 违纪（含公共 API `serialize_ron` expect、`try_smoke_scenarios` 文档与实现矛盾） | 阻塞可玩（红线） | 待派 `fix-patrol-c-p0`（建议） | OPEN | 可以 `fix-m14-hash-patrol-c` 批次或新 worktree；9.5 前关闭；**main-health-check-r1 复核仍 OPEN**（layering 报 unwrap=2/expect=18，`serialize_ron` expect 仍在 main） |
| H-12 | D-01 | `wb_headless` scenario_file/json 递归解析无深度上限（4KB 深嵌套→栈溢出 exit 127） | 阻塞可玩 | `fix/patrol-d-p0` → main `01bcad4`（`fix-patrol-d-p0-v1`） | VERIFIED | 已加 MAX_DEPTH + 回归；main-health-check-r1（46f4fda）1478/0/10 绿，签 VERIFIED |
| H-13 | D-02 | `wb_data::Index::pair_cache` 跨两次加锁 TOCTOU（可 panic） | 阻塞可玩 | `fix/patrol-d-p0` → main `01bcad4`（`fix-patrol-d-p0-v1`） | VERIFIED | 单锁 get + 并发压力测试；main-health-check-r1 门禁全绿，签 VERIFIED |
| H-14 | E-P0-E1 | GitHub Actions `dependency-gate` 连续 14 次推送全红（ci.yml 传递闭包误判 + 无 cache/offline 缺包） | 阻塞可玩 | `fix-patrol-e-ci` 已直接提交 main `1f5be7e`（dependency-gate forbid closure false positives + offline fetch + patrol-E quick fixes） | FIXED | 2026-12-18 深夜；待下一轮 CI 实跑复验（绿）后签 VERIFIED |
| H-15 | E-P0-E2 | `gen→sim→save→replay→load` 端到端 0 自动化测试（唯一 SimDriver 是 ToyDriver） | 阻塞可玩 | `i6-realdriver` + `i6-pipeline-roundtrip` + `v0-slice-scenarios` | FIXING | 同步打通 G-P0-01；i6-pipeline-roundtrip 已合 `bef6e66`（full_stack 16 pass）；`i6-realdriver` @ `44a8742` 与 `v0-slice-scenarios` 仍未合（部分关闭） |
| H-16 | E-P0-E3 | `verify_all.mjs` 对 game 仓 0 检查且可静默通过（WARN/SKIP 不阻断） | 阻塞可玩 | `gate-tooling-arch` / verify_all 增强（+CI） | FIXING | 待派/并入 `fix-patrol-e-ci` 或 gate-tooling-arch；`266ac74` 已接入 `verify_all`+`check_layering.mjs`（main-health-check-r1 实测 arch.layering 已跑，P0=0/WARN=65）；game test/门禁全量接入待 `fix/patrol-e-ci` |
| H-17 | F-P0-01 | R0 `C-04/GATE-03` 仍写“每 50 tick world_hash/StateHash”与 SYS-0086/TYPE-17/M-08-2 矛盾 | 阻塞可玩（契约） | `fix-r2-c`（V04-R7① 候选）+ `fix-patrol-f-r1`（2026-12-18：GATE-03/GATE-15 字面已按 M-08-2 限定为 StateHash@50 / world_hash@400 或命令驱动，并注 V04-R7①） | FIXED | 待复验；14 章 O-14-11 已关闭，16 章 O-16-14 已登记 V04-R7①；详见 `fix-patrol-f-r1-log.md` P0-01 |
| H-18 | F-P0-02 | `GAME_DEV_REQUIREMENTS` 基线（`7ccccd7`/18 未合）与状态列失真 | 阻塞可玩（规划） | 需求基线更新（本 steward 已改 §0/§7 基线为 `1a8754d`/12 未合）+ `game-dev-requirements` 重算状态 + `fix-patrol-f-r1`（F-22/F-57/UI-SCR-07/F-143/ART-02/33/音频/F-135/NFR-24 状态与 §0 权威版本 v0.3.2 已修） | FIXED | §7.1 计数与逐行状态待子进程重算回填；**本轮 steward 再刷新基线至 `6e43b77` / 23 未合** |
| H-19 | F-P0-03 | `TOOLCHAIN_DECISIONS` 仍称 main“10 crate/stable/零第三方” | 阻塞可玩（文档） | `fix-patrol-f-r1`（2026-12-18：文件头“当前仓库事实”、§1 行、§2.3、§4.1 D-01/D-02、§4.2 已按 main 13 active crate / Rust 1.100.1 / wb_data serde+ron+blake3 / wb_app optional bevy 刷新） | FIXED | 待复验；详见 `fix-patrol-f-r1-log.md` P1-05 |
| H-20 | F-P0-04 | M-14 哈希/blake3 单源契约 vs main 三份 blake3、wb_save 自建 HashCadence/StateHash | 阻塞可玩 | `fix-m14-hash-patrol-c` 已合 main `9a12f0e`（`wb_api` 重导出 HashCadence、WBH2 旧回放显式拒绝、`wb_data`→`wb_core::blake3`、Hasher256→blake3 + `GEN_VERSION=3`；195a3c5 重录金值） | FIXED | 残余 `wb_net` 同名异型 HashCadence 见 H-55/wbnet-hashcadence |
| H-21 | F-P0-05 | R0 v0.3.2 新勘误（18C 子块/16B ecology_state/GEN_HISTORY 槽 16）无实现承接；F-22 误标 `[已实现-最小]` | 非阻塞 | `fix-r2-c` / owner 章回改（需求基线更新）+ `fix-patrol-f-r1`（F-22 改 18C 并标 `[缺口]`） | OPEN | 文档侧已改；实现缺口（StageSlot 0–15 无 GEN_HISTORY、18C 占位、无 ecology_state/段10 游标）转派生任务 i6-worldgen/i4-wbsave |
| H-22 | G-P0-01 | 真可玩闭环 0/8 步打通（main 无装配入口/无真实 SimDriver/wb_app 仅 DemoWorld） | 阻塞可玩 | V0 任务（`V0_PLAYABLE_SLICE.md` + `v0-slice-scenarios`/T-next-15 + `i6-realdriver`） | FIXING | 最高优先；与 H-01/H-15 同源 |
| H-23 | G-P0-02 | UI 页面 0/31 编码；wb_app 未启用 bevy_ui/bevy_text；无 UiPlugin/页面契约 | 阻塞可玩 | 第一屏 / `i5-first-screen` / T-next-08/09/10 | FIXING | 与 H-06/H-08 同源 |
| H-24 | G-P0-03 | 玩家干预链路无实现（CommandKind 仅 Power；PowerHandler 无实现；powers.ron 在分支；i6-wx 未合） | 阻塞可玩 | `i6-powers-handlers`（worktree）+ i6-content/i6-wx 合入 | FIXING | T-next-06；i6-content（46f4fda）/i6-wx（096e541）已合；PowerHandler 仍待 `i6-powers-handlers` @ `b65b427` |
| H-25 | G-P0-04 | 世界生成→游戏未接线（wb_world::gen 无调用方；无 `gen`/`map-preview`；火种开局/预热无实现） | 阻塞可玩 | `m1-gen-spinup-preview`（worktree）+ i6-realdriver | FIXING | T-next-03；`feat/m1-gen-spinup-preview` 已合 `6e43b77`（增量 gen job/headless gen-progress）；真实 driver 仍待 i6-realdriver |
| H-26 | G-P0-05 | 内容/生物活动链路断（content/ 不在 main；wb_sim 各模块无调用方；i6-eco 未合） | 阻塞可玩 | i6-content / i6-eco / i6-wx / T-next-07 | FIXING | content-batch2 属非阻塞（见 H-30 备注）；content-batch2/i6-content 已合 `46f4fda`（content/ 150 文件入 main）、i6-wx 已合 `096e541`；i6-eco @ `7ebd3a1` 仍未合 |
| H-27 | G-P0-06 | 07 章劳动/建造/物流整章无实现无任务（custody/Job/Reservation/Blueprint/Stockpile/载具） | 阻塞可玩（V1） | `i3-m5-custody-jobs-build`（worktree） | FIXING | T-next-05 |
| H-28 | G-P0-07 | 画面与音频无真实资产（全分支 assets/ 0 文件；wb_app 程序化图集；kira 未接入） | 阻塞可玩 | `i6-real-assets-a1` + `i6-audio-kira`（worktree） | FIXING | T-next-13/14 |
| H-29 | G-P0-08 | V0 垂直切片没有任务化/规格化（queue 仅 1 条复选框；无 V0_PLAYABLE_SLICE.md；T-next 未进看板） | 阻塞可玩 | `V0_PLAYABLE_SLICE.md`（已落盘 2026-12-18）+ queue/T-next 登记 | FIXED | 后续由主进程拆分任务入 impl_tasks/queue |

## 2. P1 台账（H-30…H-36 按线分组；逐条清单见各线报告 §问题清单）

| H-id | 线 | 数量 | 摘要（清单出处） | 分诊 | 转派/建议任务 | 状态 |
|---|---|---:|---|---|---|---|
| H-30 | A | 14 | 空壳边清单、`ContentSource`（wb_data 去 fs）、内容表迁 wb_data、wb_headless 占位 driver、gen hash 切 BLAKE3+重录金值、wb_narrative 去 wb_save::blake3、wb_render 冲突/feature 化、wb_save 夹具 public、SaveError 统一、wb_api 42 TODO/通配导出、在飞类型碰撞、wb_path Instant、文档漂移、pub 面收窄（`arch-layering-u38.md` §P1） | 非阻塞（除 gen hash/哈希相关为阻塞可玩） | 随 `fix-m14-hash-patrol-c` / `arch-sim-composition-root` / `v0-01` / 各 owner 小修；其余 backlog | OPEN（部分 FIXING） |
| H-31 | B | 11 | 数据驱动未闭环（硬编码表 vs wb_data 双真源）、UI 契约、适配 trait 缺、pub 面过大、模块树等（`patrol-b-api-interfaces-r1.md` §问题） | 非阻塞 | 随 UI/第一屏、`v0-01`、`arch-sim-composition-root`、T-next 系列 | OPEN |
| H-32 | C | 10 | C-02…C-11：`allow` 缺 reason 31 处（27 生产）、TOO_MANY_ARGUMENTS 32 处、巨型文件/函数、TODO(merge)/(v0.3) 65 处、多套同构数值/解析实现、API 全公开等（`patrol-c-code-quality-r1.md` §5） | 非阻塞 | backlog（3–5 轮内）；建议 `patrol-c-fix` 批次 | OPEN |
| H-33 | D | 7 | D-03 IO/UTF-8 静默吞错、D-04 `Instant::now()` + TickStats PartialEq 含墙钟、D-05 尺寸无上限、D-06 非法 kind debug/release 行为不一致、D-07 overflow-checks 缺 wb_narrative、D-08 symlink/深度、D-09 `--threads/--batch` 无上界（`patrol-d-stability-r1.md` §P1） | 非阻塞（D-04/D-06/D-07 涉确定性/红线→优先） | `fix/patrol-d-p0` 同批 P1 quick fixes（`01bcad4`）已含部分；余入 backlog | FIXING/OPEN |
| H-34 | E | 4 | P1-E1 `docs/TESTING.md` 漂移；P1-E2 性能回归 harness 未合并/未接 CI；P1-E3 合并 runbook 门禁缺 deps/unsafe/CI/bench 四项；P1-E4 确定性/金值缺口（`patrol-e-tests-gates-r1.md` §P1） | 非阻塞（P1-E2/E3 与 E-P0 同源） | `fix-patrol-e-ci` + `gate-tooling-arch` + runbook 更新 | OPEN |
| H-35 | F | 19 | 事实源冲突（TOOLCHAIN 漂移、GAME_DEV 计数、M-14、R0 v0.3.2、themes/27 残留、DIRECTIVES 列数等）与文档-契约-实现一致性项（`patrol-f-consistency-r1.md` §五 P1-01…P1-19）；`fix-patrol-f-r1` 已逐条复核/修复（见 `fix-patrol-f-r1-log.md`） | 非阻塞 | `fix-r2-c` / `fix-r2-residuals` / `wbhash` / 需求基线更新；逐条登记 R2_ISSUES_REGISTRY | OPEN（部分已随 fix-r2-* 关闭） |
| H-36 | G | 10 | 状态文件滞后 main、总账计数不一致、NFR 无状态列、缺 WON'T 附录、FHE 证据缺、存档闭环未验证、合并队列瓶颈、资源错配（content-batch2/i3-wbnet 排在 V0 前）、集成/可替换契约缺、可验证性缺口（`patrol-g-requirements-r1.md` §P1-01…P1-10） | 非阻塞 | 状态文件由 steward/merge runner 刷新；NFR 状态列/需求重算交 `game-dev-requirements`；资源错配由主进程调度裁决 | OPEN（部分 FIXING） |

> 注：P1 明细共 75 条（A14+B11+C10+D7+E4+F19+G10），逐条原文见各线报告；后续由巡检复检子进程按本台账 H-30…H-36 拆分逐条更细编号（必要时升 H-37…）。P2（合计 71 条）不在此台账主表，保留在各线报告 P2 清单，按 D42 非阻塞 backlog 管理。


## 2.1 本轮新发现（main-health-check-r1，2026-12-18 深夜；H-37…H-41）

| H-id | 来源/级别 | 摘要 | 分诊 | 转派/处置 | 状态 | 备注/复验 |
|---|---|---|---|---|---|---|
| H-37 | main-health P1 | 台账滞后：`game_merge_status.md` 停在 `f888a23`、`ARCH_HEALTH_PATROL_LEDGER.md` 停在 `1a8754d`（漏 4+ 次合并，已合并分支仍列未合） | 非阻塞（管理项） | 本轮 state steward：`game_merge_status.md` 刷新至 `6e43b77`；本台账同步；`merge-train-summary-46f4fda.md` 落盘 | FIXED | 本轮提交落盘；待下轮复检确认 |
| H-38 | main-health P1 | 可玩链路缺真实驱动：`wb_headless` 仅 ToyDriver，`wb_app` 仅 `--smoke`/无 bevy_view 默认构建（U42 可玩 build 的真实内核 512²×100t 冒烟不可验证） | 阻塞可玩 | `feat/i6-realdriver` @ `44a8742` + `v0-slice-scenarios` @ `6016367` 合入；合并后加真实驱动 512²×100t 冒烟为每轮健康项 | FIXING | 与 H-15/H-22 同源 |
| H-39 | main-health P1 | `46f4fda`（content-batch2）缺 merge 报告（health check 落盘时） | 非阻塞 | `merge-i6-content-2026-12-17.md` 已于 22:51 落盘 + `merge-train-summary-46f4fda.md` | FIXED | 报告内容对应 46f4fda；tests 1478/0/10 与实测一致 |
| H-40 | main-health P2 | `01bcad4` 与 `9820324` 重复 patch 提交（patrol-D P0 fix）共存 main 历史 | 非阻塞 | hardening backlog（不改写已推送历史；记录即可） | OPEN | 功能无害，历史整洁度 |
| H-41 | main-health P2 | 已合并分支 worktree 仍挂在 `game-worktrees/`（列表 40+ 行）；`game/docs/` 报告测试数为分支时刻快照 | 非阻塞 | merge runner 清理已合并 worktree/分支；报告口径以 `game_merge_status.md` 最新口径为准（可加“分支时刻快照”注） | OPEN | hardening backlog |

## 3. 分诊汇总（D42）

- **阻塞可玩（当轮修）**：在途/未闭 H-01/02/05/06/07/08/11/14/15/20/22/23/24/25/26/27/28（17 条）+ 新增 H-38（真实驱动）；已 VERIFIED：H-12/H-13；已 FIXED：H-10/H-17/H-18/H-19/H-29/H-37/H-39。其余非阻塞 P1/P2 入 hardening backlog，不阻塞可玩节拍。
- **技术债记账**：MVP 简化项在各任务/需求行标注 `[MVP 简化]` + 后续加固任务；存量 non-blocking P1/P2 入 **hardening backlog**（V0 关闭后 1–2 轮批量处理；不影响可玩节拍）；严禁隐性遗留（D42）。
- **D43 冻结**：V0 前冻结 24 条 CUT/冻结项（见 `MVP_SCOPE_TRIAGE.md` 与 `GAME_DEV_REQUIREMENTS.md` §8.7），非 V0 新派冻结；已进行中的收尾分支照常合入后入 backlog/V1。
- **复检节奏**：下一轮 Standard 巡检（3–5 轮后）或 M1/V0 前 Deep 巡检逐条复核本台账；P0 未清零（或阻塞可玩 P1 未关闭）不得进入下一里程碑。

## 4. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-18 | 建册：登记 A–G 首轮巡检 P0×29（H-01…H-29）与 P1×75（H-30…H-36 分组）；D 线 P0×2 已随 `01bcad4` 修复待复验；G-P0-08 随 `V0_PLAYABLE_SLICE.md` 落盘关闭；新增 D42 阻塞/非阻塞分诊列 |
| 2026-12-18 | `fix-patrol-f-r1`：F 线首轮 P0×5/P1×19/P2×14 逐条复核处置（H-17/H-19 → FIXED；H-18/H-20 补注；H-21 文档侧已改+转派生；H-35 见 `synthesis/qa/fix-patrol-f-r1-log.md`） |
| 2026-12-18 深夜 | steward 按 `main-health-check-r1` 刷新：main 观测 → `6e43b77`；H-10 → FIXED（i5-atlas 8b3d26e）、H-12/H-13 → VERIFIED、H-16 → FIXING（verify_all 已接 arch.layering）、H-18 → FIXED（基线刷新至 6e43b77 / 23 未合）；新增 H-37（台账滞后，FIXED）/H-38（真实 driver，FIXING）/H-39（46f4fda 报告，FIXED）/H-40、H-41（P2 backlog） |

## 2.2 第二轮巡检（r2）登记（2026-12-18 深夜开始；第一轮 r1 A–G 见 §0–§2.1）

| 线 | 任务 | 报告（`synthesis/qa/`） | 状态 | 快照 main | 计数 / 摘要 |
|---|---|---|---|---|---|
| B | `patrol-b-api-interfaces-r2` | `patrol-b-api-interfaces-r2.md` / `-SUMMARY.md` | 完成 | `4a61c4c` | P0=6 / P1=14 / P2=12；首轮 P0×4 → 部分 3/仍 1；首轮 P1×11 → 部分 6/仍 5 |
| G | `patrol-g-requirements-r2` | `patrol-g-requirements-r2.md` / `-SUMMARY.md` | 完成（建议已采纳） | `3d59423` | P0=2 / P1=7 / P2=5；建议改状态 53 条已采纳（F 96/5/90；ART 7/0/33；AUD 2/25/1；PLY 1/1/28）；Iter-0b 收口波建议 |
| A | `patrol-a-layering-r2` | `patrol-a-layering-r2.md` / `-SUMMARY.md` | 完成（待合项在 H-62） | `53b5d43` | main 新 P0=0；新 P1=6 / P2=5；首轮 P0 复核：2 实质推进、1 部分、1 仍在 |
| D | `patrol-d-stability-r2` | `patrol-d-stability-r2.md` / `-SUMMARY.md`；修复 `patrol-d-r2` 在飞 | 完成（新 P0×3 分诊 H-59） | `9a12f0e` | 首轮 P0×2/P1×7 全部已修；新 P0=3 / P1=4 / P2=8（D-21 test red、D-22 think_period 无上界 OOM、D-23 瞬时 main 编译红） |
| E | `patrol-e-tests-gates-r2` | `patrol-e-tests-gates-r2.md` / `-SUMMARY.md`；`fix/patrol-e-r2` 在进行 | 完成（修复在进行 H-60） | `1f5be7e` | 新 P0=1 / P1=6 / P2=10；首轮 P0-E1 已修（1f5be7e）、P0-E2 部分、P0-E3 仍开 |
| F | `patrol-f-consistency-r2` | `patrol-f-consistency-r2.md` / `-SUMMARY.md`；修复日志 `fix-patrol-f-r2-log.md` | 完成（修复已落盘） | `96a9a4a`→`9a12f0e` | P0=3 / P1=10 / P2=9；首轮 P0×5 → 闭 3/部分 2；首轮 P1×19 → 已修 12/滚动 2/部分 3/仍开 2；文档侧修复见 `fix-patrol-f-r2-log.md` |
| C | `patrol-c-code-quality-r2` | `patrol-c-code-quality-r2.md` / `-SUMMARY.md`；修复 `fix-patrol-c-r2-log.md` | 完成（P0 已修） | `53b5d43`→`a84e261` | P0=2 / P1=12 / P2=11；`fix/patrol-c-r2` abcab95 → main a84e261：P0 2/2（pairs.rs 无 panic、allow 49/49 带 reason）、P1 7 项、测试全绿（H-58） |

### r2 新条目（H-42…H-52）

| H-id | 来源/级别 | 摘要 | 分诊 | 转派/处置 | 状态 | 备注/复验 |
|---|---|---|---|---|---|---|
| H-42 | G-R2-P0-01 | U40 真可玩闭环仍 0/8 端到端 PASS（3 步测试级/数据级半通） | 阻塞可玩 | 与 H-22/H-15/H-38 同源；按 Iter-0b 收口波合并 8 个 V0 关键分支 | FIXING | 复检：U40 8 步 PASS 数 |
| H-43 | G-R2-P0-02 | `v0-01-wbapi-contracts` 已审 8.5 P0=0 可合未合 + 合并优先级倒挂 | 阻塞可玩 | `v0-01` 修复中（并入合并队列头）；暂停非 V0 合并/审校槽 | FIXING | 见 queue.md 在飞与待派 |
| H-44 | B-R2-P0-1 | 组合根哈希口径断裂：`SimSession` 自建 `WB-SIM-WORLD-v1`/`WB-SIM-TERRAIN-v1` ≠ `wb_save` WBH2/`wb_world::hash`；RealDriver state_hash 截断 | 阻塞可玩 | `49924ed` simroot-p1-fix r2 + `8ac356d` perf/sim-tick-spike（cadence 状态哈希缓存）+ T2 在飞（467f9bd）收口到 WBH2 | FIXING | 主体已修；T2 合入后复验 |
| H-45 | B-R2-P0-2 | 哈希多源未收敛：`wb_net::PlaceholderDigest32`、`wb_data` 外部 blake3、`wb_world::gen::hash::Hasher256`、`wb_narrative` 绕 `wb_save::blake3` | 非阻塞（V0 后） | `9a12f0e`（wb_data→wb_core blake3、Hasher256→blake3、GEN_VERSION=3）+ `6e26b9f` wbnet-hashcadence-fix（wb_net 改用 wb_api::HashCadence） | FIXED | wb_net PlaceholderDigest32 仍作协议层占位（登记 v0.4/V1）；哈希实现已单源 |
| H-46 | B-R2-P0-3 | 类型/常量多口径（Cell/Layer/时间常量/StateHash/Phase/Q12 残余；`fix/arch-passgrid-cell-fix` 待合） | 非阻塞 | `44de2d6` arch-p0-types-unify（Phase/Q12/Command/Layer 别名单源）+ `bbbaabe`/`78c5320` passgrid（Cell 排序统一+时间常量入 wb_core） | FIXED | 待复验签 VERIFIED（D45 C-03/C-04/C-05/C-06） |
| H-47 | B-R2-P0-4 | UI 骨架 0 + 分支 UI 冲突（i5-first-screen ↔ v0-14 input mod add/add；i5-first-screen ↔ i6-audio-kira audio mod add/add；第三组合根 `wb_app::session::GameSession`） | 阻塞可玩 | `a074593` first-screen + `112b557` v0-12 HUD + `767dedc` fonts-ui merge 入 main；input/audio 冲突合并前已解 | FIXED | 2026-12-18 凌晨合入；UI 页面开始有实现，待复验 |
| H-48 | B-R2-P0-5 | 组合根/驱动/PowerHandler 三方分叉（i6-realdriver 1,658 行独立 RealDriver 与 arch-sim real_driver.rs add/add 5 文件冲突；PowerHandler 三套签名） | 阻塞可玩 | `b4563fb` i6-powers-handlers（PowerRuntime/PowerHost/52 meta/12 handlers）+ `49924ed` simroot-p1-fix + T3/T7 在飞（1cc7f9f 等）收敛唯一 `GameSession` | FIXING | D45 C-08 口径已定；T7 合入后复验 |
| H-49 | B-R2-P0-6 | 存档可替换性未闭环（`wb_save` 绑 `WorldMap/TestEntity/EventRecord`；`SaveSectionProvider` 零消费；`SaveCodec` 仅 v0-01 分支） | 阻塞可玩 | `4cf6d20` v0-03 session save roundtrip（WbsvCodec/SaveCodec/SaveStore/段 5/7/8/11/14/16/18A/18D）+ `cc376d6` T1 seg encoding 单源 | FIXED | 2026-12-18 凌晨合入；T2 会话存档在飞（467f9bd） |
| H-50 | G-R2-P1-01/02 | 总账失准（基线/未合数/§7.1 计数）+ 看板滞后（`impl_tasks` 无 V0 行、queue 未登记 v0-12/v0-18、ledger 观测旧） | 非阻塞（管理项） | 本轮 steward：采纳 53 条状态建议、刷新 §0/§7 基线与 §7.1、补 impl_tasks V0 行、queue 在飞/待派、ledger 观测 | FIXED | 本轮落盘 |
| H-51 | G-R2-P1-05/06 | D43 例外需登记：`content-batch2` 60 物种随 46f4fda 已合（与 D43 仅取 batch1 字面冲突）、`i3-wbnet`（CUT）已合 | 非阻塞 | 在 queue/ledger/GAME_DEV 记录例外（V0 用 batch1；batch2 内容随包入 main 不扩运行时消费）；主进程裁决追认 | FIXED（记录） | 见 queue D43 块与 GAME_DEV §8.7 |
| H-52 | G-R2-P1-07 | `m1-gen-spinup-preview`/`v0-slice-scenarios` 已合无审校；11 分支待审（部分已审） | 非阻塞 | 审校追认批次（不阻塞合并）；巡检复检 | OPEN | 见 patrol-g r2 §5 |
| H-53 | F2-P0-01 | D44 `wb_app` 依赖白名单未同步到门禁/工具链（`check_layering.mjs`、`game/scripts/check_deps_gate.sh`、`TOOLCHAIN_DECISIONS.md`）；`feat/i5-first-screen` 合并将触发 P0/CI 红 | 阻塞可玩 | `3463d19` 文档侧 + `7140b7b`/`6362339` patrol-e-r2（check_layering D44 wb_app 允许依赖/transitive、verify_all arch.gate_config、runbook 门禁矩阵）已合 main | FIXED | D44 gate sync 已落地；待 r3 巡检复验 |
| H-54 | F2-P0-02 | `Chunk` 元数据口径：**D45 C-15/Q-13 已裁 168 B/块（v0.4 生效；旧 156 B 名义、旧实测 152 B 均为名义值）**；原 R0/02/13/PB 156 B、03 `162→168`、game main 旧实测 152 B 三方冲突 | 阻塞可玩 | `08ab97b` docs-chunk168-sync（02/03/13/PB/CONTRACTS-R0/卷册/草案同步为 168 B）+ v0.4 注记 | FIXED（文档侧） | game `wb_world::chunk` 实现仍 156/152（D45 C-15 实现待 game 侧任务；见 H-46/派生） |
| H-55 | F2-P0-03 | M-14 哈希单源残余重开：`wb_net` 同名异型 `HashCadence` struct（+ `wb_data` 外部 blake3 + `Hasher256`） | 阻塞可玩 | `9a12f0e` m14 收口 + `6e26b9f` wbnet-hashcadence-fix（wb_net 改用 wb_api::HashCadence） | FIXED | 2026-12-18 凌晨合入；待复验 |
| H-56 | F2-P1-01…10 | GAME_DEV 基线/状态列/§7.2–7.3 旧表、game 入口文档 I0、v0.3.2 实现承接、I-07/08/09 余章、看板/queue/impl_tasks 滚动、草案状态句式、TOOLCHAIN 快照、PB 候选对照、verify_all 覆盖、CSV 枚举 | 非阻塞（文档/门禁） | 文档侧已修：GAME_DEV（§0/§7/F-28/85/125/134/145/223/256/T-next-02/NFR-24）、13/16/18/22/26/27/00 章、TOOLCHAIN、PB §0.4、IDEAS_REGISTRY；game README、steward/scripts 项交 owner（跳过） | FIXING（文档已修） | 见 `fix-patrol-f-r2-log.md` |
| H-57 | F2-P2-01…09 | 内容口径（9 类灾害/51 vs 52/lore 14 条）、V04 双轨编号、27 T250/K2-62、00 字数、themes/20 GAP-P20、v0.4 草案/backlog 快照头等 | 非阻塞 | 文档侧已修；steward（tasks.csv/queue）、scripts、game 分支项跳过 | FIXING（文档已修） | 见 `fix-patrol-f-r2-log.md` |
| H-58 | C-R2-P0 | C2-01（`serialize_ron`/`index.rs` 旧 expect 残留）+ C2-02（`seed_share/pairs.rs` 新增无标注 `expect` + 2 unreachable） | 阻塞可玩 | `fix/patrol-c-r2`（abcab95 → main `a84e261`） | VERIFIED | **P0 2/2 关闭**：pairs.rs 全程无 expect/unwrap/unreachable；`allow reason` 全仓 49/49 带 reason；P1 7 项；fmt/clippy/test 全绿（`fix-patrol-c-r2-log.md`） |
| H-59 | D-R2-P0 | D-21 main `9a12f0e` 测试红（5 金值失败）；D-22 `SimConfig::validate` think_period 无上界（变异载荷 → 36 GiB OOM abort）；D-23 瞬时 main `96a9a4a` 编译红（PowerHandler 冲突，已 reset） | 阻塞可玩 | D-21 随 `195a3c5`/`a84e261` 关闭；`fix/patrol-d-r2`（2e41d23 → main `9933317`）关闭 D-22 及其余 P0/P1 | FIXED | 2026-12-18 凌晨合入；待 r3 复验 |
| H-60 | E-R2-P0 | P0-R2-1 main `96a9a4a` 编译失败（i6-powers-handlers 合并后 wb_sim 6 errors）；E r2 新 P0×1 / P1×6 / P2×10 | 阻塞可玩 | `fix/patrol-e-r2` 已合 `6362339`（+ 800a110/a1340dc 复验附录：P1×3 关闭、P2 6/6、门禁绿） | FIXED | 待 r3 巡检复验；P0-E3 verify_all 仍按 E r2 条目跟踪 |
| H-61 | B-R2 新 P0×6/P1×14 | B r2 新边界债：组合根哈希口径断裂（WB-SIM-WORLD-v1 vs WBH2）、哈希多源残余、类型/常量多口径、UI 骨架 0 + 分支 UI 冲突、组合根/驱动/PowerHandler 三方分叉、存档可替换性未闭环（另 P1×14/P2×12） | 非阻塞（backlog；与 H-44…H-49 对应） | 待派 backlog：收敛任务（SimSession 用 WBH2/wb_world::hash；统一组合根）、`arch-p0-types-unify`、UI 冲突解、`v0-03` 存档端口、`i6-powers-handlers`/`v0-01` 收敛 | OPEN | V0 期间只守不增；hardening backlog 记录（`patrol-b-api-interfaces-r2.md`） |
| H-62 | A-R2 新 P1×6/P2×5 | A r2 待合/待派项：main 新 P0=0；新增 P1 6 项（含 `wb_world/src/gen/progress.rs` `Instant::now()` 墙钟越界、空壳边 8、跨 crate 同名类型 36 等）与 P2 5 项 | 非阻塞 | 待合/待派：`wb_world` 墙钟修正任务、空壳边清理（HB-011）、类型统一（`arch-p0-types-unify`） | OPEN | 见 `patrol-a-layering-r2.md` / `-SUMMARY.md` |
| H-63 | F-R2 修复 | F r2 缺陷（P0×3/P1×10/P2×9）文档侧修复：`fix-patrol-f-r2` 3463d19（D44 白名单/Toolchain、Chunk 168 注、M-14 残余加注、GAME_DEV/文档快照；H-53/H-54/H-55 部分闭环） | 非阻塞（文档侧） | `fix-patrol-f-r2`（已落盘 3463d19）；残余门禁/game 侧转 H-53/H-54/H-55 与派生任务 | FIXED（文档侧） | 文档侧见 `fix-patrol-f-r2-log.md`；game/脚本侧由对应在飞任务收口 |
| 2026-12-18 深夜 r2 | rsteward：H-14 → FIXED（1f5be7e CI fix）；登记 r2 轮开始（B/G 完成；A/D/E/F/C 在跑）+ r2 新条目 H-42…H-52；采纳 patrol-g-r2 53 条状态建议并刷新总账/基线；新建 HB↔H 映射 `synthesis/qa/hardening-ledger-map.md` |
| 2026-12-18 深夜 | `fix-patrol-f-r2`：F 线 r2 修复（P0×3/P1×10/P2×9 逐条核对，文档侧修复/加注；m14 已合 `9a12f0e` 登记收口）；新增 H-53…H-57；见 `synthesis/qa/fix-patrol-f-r2-log.md` |
| 2026-12-18 | `docs-chunk168-sync`：D45 C-15/Q-13 落文档——Chunk 元数据统一 **168 B/块**（v0.4 生效，旧 156/152 B 名义值）并换算 512²/1024²/2048² = 42/168/672 KiB（02/03/13/PB/CONTRACTS-R0/卷册 02/05/草案）；同步 C-01/Q-01 `TYPE-36/37/38`（R0 `V04-03`→`TYPE-38`、02 登记簿注、03/27/GAME_DEV）、C-22 DetL 旧称过期注（27 T189/T205/V-21）、C-09/Q-06 `wb_net` `TimeCtrl` 已登记偏差（23 §2.2/§2.5）、H-55「修复中」注；H-54 文档侧 FIXED；见 `synthesis/qa/docs-chunk168-sync-log.md` |
| 2026-12-18 凌晨 r2 收口 | steward：main 观测 → `a84e261`；r2 表 A/C/D/E 更新（全部报告落盘）；H-20 → FIXED（9a12f0e）；H-53/H-54/H-55 → FIXING 补修（3463d19/docs-chunk168-sync/wbnet-hashcadence）；新增 H-58（C r2 P0 关闭，abcab95/a84e261，allow 49/49）、H-59（D r2 P0）、H-60（E r2 P0/fix-patrol-e-r2 在进行）、H-61（B r2 backlog）、H-62（A r2 待合项）、H-63（F r2 修复 3463d19）；D46 单一真源记录 |

## 2.3 r2→r3 进展登记（2026-12-18 凌晨；main 写时 `9933317`）

> 按 `git log --first-parent a84e261..main` 核对；已合 = FIXED/VERIFIED，待 r3 巡检复验状态列。

| 合并/修复 | main commit | 对应 H / 说明 |
|---|---|---|
| v0-05 session bootstrap | `5d1bc45` | H-22/H-42 部分；V0 开局闭环推进 |
| v0-17 chronicle feed | `b26aa54`/`dbcdf0e` | H-42 部分；编年史生产者接入 |
| i5-first-screen | `a074593` | H-06/H-08/H-23/H-47 → FIXED（第一屏：主菜单→新世界→世界视图+相机/缩放/HUD 骨架+截图） |
| passgrid（bbbaabe + merge） | `78c5320` | H-05/H-46 → FIXED（PassGrid 归属死锁解 + Cell 排序统一 + 时间常量入 wb_core） |
| v0-03 session save roundtrip | `4cf6d20` | H-15/H-49 → FIXED；段 5/7/8/11/14/16/18A/18D、SaveCodec/SaveStore |
| v0-04 content bundle | `860ef8f` | H-26/H-42 部分；ContentSource/ContentTables/PowerRegistry |
| content-lang-pack | `782161b` | 本地化 zh_cn/en + wb_data loc loader |
| v0-16b verify_v0 upgrade | `bff651d` | H-16/H-42 部分；verify_v0 阶段 B–G |
| v0-18 soak/longrun | `cf199bf` | V0 长跑 harness |
| v0-06 fauna behavior | `3474e3c` | H-24/H-26/H-42 部分；fauna 行为 + EventLog bridge |
| i6-powers-handlers | `b4563fb` | H-24/H-48 部分；52 power metas + 12 demo handlers + PowerRuntime/State/Undo |
| i6-eco | `f7b8e3d` | H-26 → FIXED（生态模块 + review fixes） |
| i6-real-assets-a1 / -extra | `f90f873`/`7241d83` | H-28 → FIXED；tiles/creatures/icons/fx/palette + 101/101 species sprites、135 icons、2907 frames |
| i6-fonts-ui-assets | `767dedc` | H-28/D46 单一真源；pixel bitmap font + Fusion Pixel OFL + 9-slice + HUD icons |
| wbnet-hashcadence-fix | `6e26b9f` | H-45/H-55 → FIXED 补完（wb_net 改用 wb_api::HashCadence） |
| arch-p0-types-unify | `44de2d6` | H-46 → FIXED（Phase/Q12/Command/Layer 单源化） |
| perf/sim-tick-spike | `8ac356d` | H-44 部分（cadence 状态哈希按 chunk revision 缓存） |
| content-alignment-fix | `b364a6e` | r2 内容对齐（P0×4/P1×5/P2；read-only PowerHandler 契约） |
| fix/patrol-e-r2 | `6362339` | H-60 → FIXED；H-53 → FIXED（D44 gate sync） |
| v0-T1 seg encoding | `cc376d6` | H-49/H-42 部分（wb_api::save::seg records/SectionBuffer/SegError 下沉） |
| simroot-p1-fix (r2) | `49924ed` | H-44/H-48 部分 |
| v0-12 HUD panels | `112b557` | H-23/H-47 补完（HUD 面板） |
| fix/patrol-d-r2 | `9933317` | H-59 → FIXED（D-22 think_period 上界等） |
| fix/patrol-c-r2 | `a84e261` | H-58 → VERIFIED（pairs.rs/allow 49/49） |
| m14 收口 + GEN_VERSION=3 | `9a12f0e`/`195a3c5` | H-20/H-55 → FIXED |

### r3 在飞/剩余（H-64…H-66）

| H-id | 摘要 | 分诊 | 状态 | 备注 |
|---|---|---|---|---|
| H-64 | V0 集成期剩余接线：T2（v0-T2-session-save 467f9bd）、T3（1cc7f9f）、T4（86c62de）、T5/T6a/T7/app-three 在飞；`feat/v0-08-slice-run`、`i6-realdriver`、`v0-10b-assets-bind`、`v0-14`、`v0-16-verify-scaffold`、`arch-ai-dsl-unify`、`i6-headless-validate-content` 待合；V0 仍按 Iter-0b/W1–W9 收口 | 阻塞可玩 | FIXING | 见 `V0_INTEGRATION_WIRING_PLAN.md` 与 queue.md 在飞/待派 |
| H-65 | r3 巡检/审校队列：patrol-g-r3、patrol-c-r3（在飞）、各 review（v0-03-04-17、v0-06-18、v0-12、content-lang-pack、v0-10b、real-assets-extra）、verify-v0-live、hardening-s-batch-3 | 非阻塞 | OPEN/FIXING | r3 出建议后更新总账（后出者为准） |
| H-66 | 非 V0 在飞：chore/hardening-s-batch-1(455ef23)/batch-2(f8c8c7d)、i6-audio-kira(3510428)、i6-baseline、i6-evo-observatory-p0、i6-perf-regress、i3-m5-custody-jobs-build、content-registry-addendum、i0-verify-entry | 非阻塞（backlog/V1） | FIXING/OPEN | 按 D43 冻结：不新派 V1/V2，收尾入 backlog |
| 2026-12-18 凌晨 r2→r3 | steward：main 观测 → `9933317`；登记 r2→r3 合并列车（v0-05/17/first-screen/passgrid/v0-03/04/12/06/18/16b、powers、eco、real-assets(+extra)、fonts-ui、wbnet-hashcadence、arch-p0-types-unify、perf、content-alignment、patrol-e-r2、T1、simroot-p1-fix、patrol-c-r2、patrol-d-r2、m14/GEN_VERSION=3 等）；H-05/H-44…H-49/H-53…H-55/H-58…H-60 状态更新；新增 H-64…H-66（r3 在飞/剩余/非 V0）；D47 记录 |


## 2.4 2026-12-21 恢复盘点（A1–A7 只读盘点 + D48–D50；r3 未关闭 P0/P1）

> 来源：`E:/新worldbox项目调查/tmp/recovery/A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`（A2/A3/A4 落盘时点未见独立文件）；详版 `synthesis/ops/recovery-baseline-2026-12-21.md`。恢复盘点快照 game main = `f67303a` / 未合 24 / docs `c443b4f` 已推 / E 盘 ~293GB；写时 main 已 `9dc0e00`（i6-evo-observatory-p0）→ `785dd4d`（fix/bevy-default-gate, D49）。

| H-id | 来源/级别 | 摘要 | 分诊 | 转派/处置 | 状态 | 备注/复验 |
|---|---|---|---|---|---|---|
| H-67 | patrol-c-r3 P0×2 | R3-P0-01 新增生产 `expect` 6 处（`wb_app` app_shell 454/813、headless 42、main 557/602 无 `// invariant:`；`wb_save` `SessionState::new` 公开夹具 `# Panics`）；R3-P0-02 `wb_app default=["bevy_view"]` → `check_layering` LAY-DEP-03 P0（`verify_all` 唯一 FAIL） | 阻塞可玩 | R3-P0-02 → **D49**：`default = []` + `--features bevy_view`（`fix/bevy-default-gate` 201ecf5 → main `785dd4d`，`verify_all arch.layering` 恢复）；6 expect 清零 → `fix/hardening-r3`（进行中） | P0 1/2 FIXED；P0 1/2 FIXING | `patrol-c-code-quality-r3.md` / `-SUMMARY.md`；`fix/hardening-r3` 复验后签 VERIFIED |
| H-68 | patrol-c-r3 P1×9 | allow 缺 reason 13；体量/宽参/嵌套恶化；pub 面扩张；JSON 5 套 + 双内容树；同名类型 40+；错误口径；门禁缺口（doc -D warnings、layering 漏 bin）；`verify_code_quality.mjs` 未上线；结构债清单 | 非阻塞（门禁项优先） | `verify_code_quality.mjs` + 6 expect/allow reason 随 `fix/hardening-r3`；结构债入 hardening backlog / V1 | OPEN/FIXING | 见 `patrol-c-code-quality-r3-SUMMARY.md` |
| H-69 | patrol-d-r3 P1×3 | D-36 wb_app 读档 `plan.tick` 无上界（打开即挂死）；D-37 powers Drag `to` 未裁剪（`shape.rs:102-111`，`PowerRuntime::resolve_op` >4 s 挂起）；D-38 `MAX_RESTORE_TICKS` 尺寸感知 | 阻塞可玩（D-36/D-37） | `fix/hardening-r3` 当轮修（D-36→D-37→D-38）；另 `fix/perf-spike`（longrun p99）、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/daynight-tint` 并行 | FIXING | r2 P0×3 全关、r2 P1×4 3 关 1 转 D-37；D-35 P0 已由 `ed70654` 关闭 |
| H-70 | patrol-f-r3 P0×2 / P1×14 | ① `wb_app` 默认 `bevy_view` 与 LAY-DEP-03/文档冲突（verify_all fast/full 唯一 FAIL=arch.layering P0=1 WARN=65；→ D49）；② Chunk 168 B 文档 vs 代码 152/156 且无实现任务；P1：v0.4 候选 V04-48 判别码（0–14 vs 0x0001–0x000F）、V04-49 签名归属、`WB_API_VERSION=2`（D47）vs 文本 1、落地状态滞后、D46 未进蓝图、图标 ID 无单一解析 | 阻塞可玩（P0×2） | ① → D49 `785dd4d` FIXED；② Chunk 152/168 口径待主进程裁决/实现任务（或按 D45 C-15 实现）；P1 随 `doc-r0-v04-publish`（V0 后）与总账刷新 | P0 1/2 FIXED；P0 1/2 OPEN；P1 OPEN | 见 `patrol-f-consistency-r3-SUMMARY.md` |
| H-71 | patrol-b-r3 / patrol-e-r3 / patrol-g-r3 | B r3：r2 P0×6 全部「部分」（组合根哈希残余 WB-SIM-WORLD-v1、`wb_net::PlaceholderDigest32`、`wb_api::power::{WeatherKind,HazardKind}` vs wx 等）；E r3：P0-E3 verify_all 部分（37 项、FAIL-only、SKIP 不阻断、无 `game.*`）、P1-R2-3 perf harness 仍 OPEN、`verify_v0` 未接 CI；G r3：V0 0/16/1/1 静态（实测 0/14/3/1）、八步 0/8、T1 已合/T2 WIP/T3/T4 待审合 | 阻塞可玩（V0 主线） | 按 D47 / `V0_INTEGRATION_WIRING_PLAN.md` T1–T9 与 `synthesis/ops/v0-closure-plan-2026-12-21.md` 推进（T3→T4→(T5+T6a)→T2→T7→app-three→T8d→T9）；`verify_v0` 接 CI / perf harness 随 T9 | FIXING/OPEN | 见 `patrol-b-api-interfaces-r3` / `patrol-e-tests-gates-r3` / `patrol-g-requirements-r3` 报告与 SUMMARY |
| H-72 | 恢复盘点（A1/A5/A7） | V0 尚未可玩（V0-P01…P18 0/14/3/1；verify_v0 exit 1 FAIL；E 失败：规范截图 0 张 + `--screenshot-script v0` exit 2；F 失败：`--soak` 缺 + longrun p99 55–59/158.6 ms > 4/8 ms；B/C/D/G PENDING）；双组合根、神力空转、存档回放式、FirstAtlas/中文只探测；A7 待裁 31 条 + 5 建议 | 阻塞可玩 | 主进程已裁 **D48**（V1_SCOPE_PLAN：D-V1-01…08 全采纳 A；V1 执行在 V0/M9 关闭后）、**D49**（wb_app default 空 + bevy_view opt-in，不放宽门禁）、**D50**（并发上限 40、在飞 30+）；V0 最短路径见 `v0-closure-plan-2026-12-21.md` | FIXING | 详版 `synthesis/ops/recovery-baseline-2026-12-21.md` |
| 2026-12-21 恢复盘点 | steward：main 观测 → `f67303a`（写时已 `9dc0e00`→`785dd4d`）；新增 §2.4（H-67…H-72）；登记 D48/D49/D50；r3 未关闭 P0/P1 标注 `fix/hardening-r3` / `fix/bevy-default-gate` 处理状态；状态文件 queue/impl_tasks/ledger 回填 | — | — | — | — |

**r3 未关闭项处理状态（2026-12-21 02:2x）**：`fix/bevy-default-gate`（201ecf5 → `785dd4d`）已合 main，解决 R3-P0-02/F3-P0-01（D49）；`fix/hardening-r3` 在飞（6 处新增生产 expect 清零、D-36 读档 tick 上界、D-37 powers Drag 裁剪、D-38 `MAX_RESTORE_TICKS` 等）；`fix/perf-spike`（longrun p99 尖峰）、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/daynight-tint` 等本轮新起分支并行；其余 P1/P2 见各 r3 报告与 hardening backlog。


## 2.5 patrol A/B 线 r4 登记（2026-12-21；main 快照 `785dd4d`）

> 来源：`synthesis/qa/patrol-a-b-r4-2026-12-21.md`（详版）+ `-SUMMARY.md`；`tmp/recovery/PATROL-r4-a-b.md`（P0/P1 清单）。快照：开工 `9dc0e00`，巡检中 main → `785dd4d`（D49 后 `check_layering --json --no-baseline` **P0=0 / WARN=66**；`9dc0e00` 时 P0=1=LAY-DEP-03 已清零）。只读巡检。

| 编号 | 线/级别 | 摘要 | 分诊 | 状态 | 报告 |
|---|---|---|---|---|---|
| H-73 | A/B r4 P0×3（`ARCH-20261221-01/02/09`） | ① 双组合根仍在（`wb_app::session::GameSession` 直接调 `wb_sim::life/econ/ai/story`；`SessionBridge` 死代码；`SimSession` 仅 `wb_headless::RealDriver` 用）→ T8d；② PowerRuntime 未接 SimSession（`pending_powers` 仅暂存；`tick.rs` Power 分支只写 moist；`PowerRuntime` 自持 WorldMap）→ T6a/T6/T8d；③ 存档生产路径 + world_hash 契约断裂（`wb_app`/`wb_headless` 生产零 `WbsvCodec/SaveStore/SaveCodec`；`host.rs` 仍 `WB-SIM-WORLD-v1`/`WB-SIM-TERRAIN-v1`；`real_driver.rs:278` state_hash→u64）→ T2/T7/T8d | 阻塞可玩（与 r3 三项一一对应，r3→r4 未关闭） | FIXING（T2 已合本地 main 01bda43 但测试红灯待修；T8d/T6/T7 在飞） | `patrol-a-b-r4-2026-12-21.md` / `-SUMMARY.md` |
| H-74 | A/B r4 P1×7（`ARCH-20261221-03/04/10/11/12/13/14`） | 03 UI 越层直引 `wb_sim` 内部；04 `wb_sim::observatory` 7,914 行未接线且非 V0；10 内容数据驱动未接生产（`ContentSource`/`build_bundle` 仅测试调用）；11 内容读盘双入口 + `wb_api/src/content.rs:181` 文档漂移；12 美术/字体/主题/文案资产未集中、不可替换（D38 重点；`assets/` 56 文件 14M 零消费；`FirstAtlas` 贯穿；`ui/font.rs:385` 仅探测）→ 建议 `wb_app::assets` + AtlasProvider/FontProvider/ThemeProvider/LocProvider；13 音频双 `AudioBackend` trait；14 跨 crate 重名类型 40/22 | 非阻塞（D42；12 为 D38 重点） | OPEN（12 部分被 `feat/cjk-font-render`/`feat/art-pack-swap` 在飞覆盖） | 同上 |
| H-75 | A/B r4 P2×9（`ARCH-20261221-05/06/07/08/15/16/17/18/19`） | 05 文件规模；06 空壳边 4；07 内核墙钟/IO；08 Command→Sim 通道窄；15 wb_narrative 孤岛；16 wb_mod 孤岛；17 wb_api 通配导出 + `WB_API_VERSION=2` 注释陈旧；18 wb_save 夹具无 fixtures feature；19 `check_layering.mjs:788` `\.expect\(` 误计 `self.expect(`（真实生产 expect 4，假阳性 13） | 非阻塞 | OPEN（19 随 `fix/hardening-r3` 修） | 同上 |
| 2026-12-21 r4 | steward：登记 patrol A/B r4（P0=3/P1=7/P2=9，`ARCH-20261221-01…19`）；快照 `785dd4d`；`check_layering` P0=0/WARN=66 | — | — | — | — |

**r4 计数**：P0=3 / P1=7 / P2=9（共 19 条）；正向确认：D44 白名单内 13 crate DAG 无反向/环、`wb_sim` 不依赖 `wb_save/render/app/headless`、`wb_headless` 不依赖 `wb_app/bevy`、bevy 仅 `wb_app` optional 且默认关（D49 `785dd4d`）、I-09 竞技场/wasmi 未入主线。下轮复检（r5）要点见 SUMMARY 末节。

| 2026-12-21 04:5x | steward（wave2 同步）：无新 r4 条目（磁盘仅 patrol-a-b-r4，已见 §2.5）；登记 wave2 合并对 §2.4/§2.5 的推进——`3932014`/`d259265` 修复 T2 16E 解码（`01bda43` 红灯关闭，TRAIN-wave2 2309 passed/0/15）；`db43093` 合入 T3+T4 r2（8 系统并集，2349 passed/0/15）；`d2f0531` verify_v0 校准（不改阈值）；`ecfd0ba` perf-regress-port（G.perf_regress 暂 FAIL 不阻塞 V0）；`c36aebb` art-polish R2；`81a9918` ci-workflow；`fe52f15`+`1eb7c13` validate-content。H-69/H-73 状态以各合并报告为准 |


## 2.6 patrol C/D 线 r4 登记（2026-12-21；开工快照 `9dc0e00`，最新 main `ecfd0ba`）

> 来源：`synthesis/qa/patrol-c-d-r4-2026-12-21.md`（详版，79 KB）+ `-SUMMARY.md`（P0/P1 清单另见 `tmp/recovery/PATROL-r4-c-d.md`）；只读巡检子进程 `patrol-r4-cd`；编号自 `ARCH-20261221-20` 起，与 A/B 线 r4 `01…19` 不碰撞；双快照并列（开工 `9dc0e00` / 最新 `ecfd0ba`）。报告在 wave2 提交推送后落盘（04:5x），由 state-steward-3 追加纳入（见 `state-steward-log.md` §18 补记）。

| 编号 | 线/级别 | 摘要 | 分诊 | 状态 | 报告 |
|---|---|---|---|---|---|
| H-76 | C/D r4 P0×5（`ARCH-20261221-20…24`） | ① D-37 仍未修且 T6a 合入后进入生产 `SimSession` 公开 API：`PowerRuntime`/`SimSession` 神力路径对 `Aim::Drag{to}` 不裁剪/不校验 → 单次调用确定性 CPU 挂起（`shape.rs:102-111`）；② D-36 仍在：`wb_app` 读档 `plan.tick` 无上界（`wb_app/src/session/mod.rs:325,1017`，T2 `MAX_SAVE_TICK` 未覆盖 wb_app）；③ 新合入 `wb_sim::observatory::parse_lineage_ron` 的 `skip_value` 无递归深度上限 → 5,000 层 `Some(` 嵌套栈溢出 abort（`observatory/content.rs:394`，9dc0e00 新合）；④ 生产 `expect` 回潮+漏网：7 处（`wb_app` app_shell 454/813、headless 42、main 557/602、`wb_save` state.rs 178、`wb_sim` tick.rs 369；r3 6 处未修 + T6a 新增 1 处；allow 缺 reason 13→14）；⑤ `FaunaState::decode_snapshot`（T5，`pub`）对反序列化 `width/height` 零上限 → 214 B 伪造快照触发约 0.5–1 GiB 分配（`fauna/snapshot.rs:684-798`） | 阻塞可玩（5 条均「阻塞可玩」） | OPEN（r3 D-36/D-37/D-38 0 关闭；`fix/hardening-r3` @d69d02e 未合、`fix/t56-audit-fixes` @ab97deb 未合；待主进程派发/合并复验） | `patrol-c-d-r4-2026-12-21.md` §1/§5 |
| H-77 | C/D r4 P1×12（`ARCH-20261221-25…36`） | C：25 r3 门禁 P0 已由 D49 `785dd4d` 关闭（check_layering P0=0/WARN=65）；26 体量膨胀（>800 行 68→74、>1200 行 34→35，新 god file `v0_save.rs` 1584、`host.rs` 1893、`chronicle_bridge.rs` 960 等）；27 重复实现（observatory 第 6 套 JSON 子集/第 2 套 RON 子集、`v0_save.rs` 18A/18B RLE 重写、`state_codec.rs` Enc/Dec、`validate_content.rs` 自研 RON 扫描）；28 公共面扩张（`pub fn` 3,532→3,626）；29 `Result<_,String>` 119→123 + 夹具泄漏；30 质量门禁缺自动 ratchet（无 `verify_code_quality.mjs`/`quality_baseline.json`；check_layering 不含 bin、`self.expect(` 假阳性 13）；31 生产 println/eprintln 77→82 行。D：32 `MAX_RESTORE_TICKS=10M` 残余（r3 D-38）；33 整读无大小预检（r3 D-39）；34 r3 D-44 遗留（wb_mod parse 上限、StepReport PartialEq 等）；35 r3 D-43 validate-content 已合（`fe52f15`+`1eb7c13`）留痕（合并当时 2 测试红已由 1eb7c13 修正）；36 toy runner Save{path} 路径穿越 + fuzz 缺口 | 非阻塞（D-32/33/34 高优） | OPEN | 同上 §5 |
| H-78 | C/D r4 P2×14（`ARCH-20261221-37…50`） | 37 TODO 过时注释；38 `crates/*/results/*` 88 文件仍入库；39 根无 LICENSE；40 bench 在 `src/`；41 过时文档；42 observatory 无生产消费者/无大小上限；43 魔法数字；44 GOLDEN_GAMMA 字面量 64 处；45 LEGACY(T6a) apply_world_command 占位 + 40/52 Placeholder；46 `decode_sim_systems` 不校验重名/必备集合；47 跨 crate 同名类型 40/22；48 旧回放路径与 T2 真段并存；49 check_layering oversized 129/hollow 3/fs 52/clock 28；50 过程：2h50m 推进 10 次合并（巡检中途 2 次切快照） | 非阻塞 | OPEN（38/45/46/48 随 T6 收尾/清理） | 同上 §5 |
| 2026-12-21 C/D r4 | steward：登记 patrol C/D r4（P0=5/P1=12/P2=14，共 31；`ARCH-20261221-20…50`）；开工 `9dc0e00`、最新 main `ecfd0ba`；`check_layering --no-baseline` @ecfd0ba P0=0/WARN=65；同批新报告 `impl-review-daynight-tint`（7.5/10，P0=0/P1=2/P2=5） | — | — | — | — |

**r4 两线合计**：A/B 线 P0=3/P1=7/P2=9（§2.5）+ C/D 线 P0=5/P1=12/P2=14（§2.6）= **P0=8 / P1=19 / P2=23（共 50 条，`ARCH-20261221-01…50`）**；r3 未关闭的 D-36/D-37 在 r4 升级为 P0（T6a/T2 合入后进入生产路径）。下轮复检（r5）应逐条核验 H-76 五条 P0 与 `fix/hardening-r3`/`fix/t56-audit-fixes` 的修复对应关系。


## 2.7 patrol E/F/G 线 r4 登记（2026-12-21；开工快照 `7da4d06`，巡检中 main `7fad606`，cargo 证据 @`790bd4c`/`1f0f62d`/`b1728a5`/`6ce60fb`）

> 来源：`synthesis/qa/patrol-e-f-g-r4-2026-12-21.md`（详版，55 KB）+ `-SUMMARY.md`；清单 `tmp/recovery/PATROL-r4-e-f-g.md`；编号 `ARCH-20261221-51…73`（与 A/B r4 `01…19`、C/D r4 `20…50` 不碰撞）；只读巡检（复用 `tmp/recovery/patrol-r4-efg-*` 证据）。登记：state-steward-5（2026-12-24 恢复回填）。

| 编号 | 线/级别 | 摘要 | 分诊 | 状态 | 报告 |
|---|---|---|---|---|---|
| H-79 | E/F/G r4 P1×11（`ARCH-20261221-51…61`） | **E（3）**：51 verify_v0 真跑 @b1728a5 overall=FAIL exit 1（14 PASS/2 FAIL/1 PENDING/3 SKIP；E.capture_compare 10/10 超容差基线过期、G.budget 1024² step P99 97.09>8 ms）；52 CI verify-v0 job `--skip-cargo` 空转绿（PASS_WITH_WARNINGS exit 0，PASS 5/PENDING 12/SKIP 3）；53 release soak 60 s @1024² FAIL（step p95 4.3556>4.0 ms；600 s @6ce60fb p95 18.61 / growth 144.3 MiB）；**F（5）**：60 v0.4 DRAFT 未刷新（CommandKind 0–14 vs main 0x0001–0x000F；「WB_API_VERSION 保持 1」vs 2；PowerHandler::apply 旧签名）；61 R0 v0.3.2 缺 16F/16G/16H 与 tag 9（`seg.rs` SUB_16E_RULES=5…SUB_16E_SIM_SYSTEMS=9 16E 撞名；`SystemDecoders::builtin()` 8 系统无契约行）；62 game README/ARCHITECTURE 仍写 I0；63 状态文件滞后 git（GAME_DEV §0 写 01bda43/44 未合 vs 实测 7fad606/25 未合）；64 D54/D55 未回填 directives/ideas.json（本轮已回填）；**G（3）**：67 GAME_DEV §7.1 计数口径停在 01bda43 需按 7fad606 重算；68 D53 `PowerRegistry::replace_handler` 全分支 0 命中未落地；69 D54 部分落地（daynight/life-names/chronicle/T6b/onboarding 已合；无 `fx/` 粒子、无 `compose_frame`/MotionScale） | 阻断级 P1（阻塞可玩）：51、53、60、61；其余非阻塞（D42） | OPEN（51/53 随 `verify-rerun-3`/`fix/soak-perf-fix` 部分推进：verify_v0 实测 13 PASS/4 FAIL/3 SKIP @7fad606，600 s soak 仍 FAIL；64 本轮已闭；63/67 待 `game-dev-requirements` 重排） | `patrol-e-f-g-r4-2026-12-21.md` / `-SUMMARY.md` |
| H-80 | E/F/G r4 P2×12（`ARCH-20261221-52…73` 中的 P2 项：54/55/56/57/58/59、65/66、70/71/72/73） | E：54 verify_all 2 WARN + cargo SKIP；55 TESTING v1.4 过期；56 17 ignored/bench 无 CI 入口；57 计数漂移+缺 onboarding 报告；58 expect 正则误计；59 peak_rss 缺+perf 噪声。F：65 WB_API_VERSION 注释矛盾+R0 无值行；66 merge 报告位置不统一。G：70 D55 未落地（无 balance_sweep；`feat/balance-static-tools` 无提交）；71 D52 缺 world_hash 逐字节一致测试；72 UI 直引 wb_sim/app_shell 2,714 行/theme 硬编码；73 D43 例外登记+未合分支 triage | 非阻塞 | OPEN（65/66/70/71/72/73 待派） | 同上 |
| 2026-12-24 E/F/G r4 | steward：登记 patrol E/F/G r4（**P0=0 / P1=11 / P2=12，共 23 条**；E 3/6、F 5/2、G 3/4）；开工 `7da4d06`、巡检中 main `7fad606`；cargo 证据 @`790bd4c`/`1f0f62d`/`b1728a5`/`6ce60fb`；同批新报告 `visual-review-v0`（6.3/10 有条件通过）、`verify-v0-rerun`（@6ce60fb） | — | — | — | — |

**r4 总计（A–G 三线）**：A/B 线 P0=3/P1=7/P2=9（§2.5）+ C/D 线 P0=5/P1=12/P2=14（§2.6）+ E/F/G 线 P0=0/P1=11/P2=12（§2.7）= **P0=8 / P1=30 / P2=35（共 73 条，`ARCH-20261221-01…73`）**。r4 之后新增实测：`verify-rerun-3 @7fad606`（2026-12-22，`--skip-cargo`）overall=FAIL exit 1、检查 20 项 **PASS 13 / FAIL 4 / SKIP 3**（FAIL：E.capture_compare、F.app_soak 600 s、G.budget、G.perf_regress；SKIP：A.fmt/clippy/test）；`fix/soak-perf-fix` 合入 `13002b9` 后 60 s soak PASS（p95 2.498 ms）、600 s 仍 FAIL（p95 11.33 ms）。下轮复检（r5）应逐条核验 H-76 五条 P0 与 H-79 四条阻断 P1 的关闭状态（`fix/hardening-r3`@`7feebc8`、`fix/t56-audit-fixes`@`2cf6963`、`fix/t2-audit-port`@`0816a42`、`fix/verify-v0-fix`@`b1728a5`、`fix/soak-perf-fix`@`13002b9` 已合）。
