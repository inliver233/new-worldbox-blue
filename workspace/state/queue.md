# 调研待办队列（主进程内部用）

## 2026-12-21 恢复基线（现状快照；主进程会话恢复）

> 来源：`E:/新worldbox项目调查/tmp/recovery/A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`（只读盘点；A2/A3/A4 落盘时点未见独立文件，有则以后出者为准）；详版 `synthesis/ops/recovery-baseline-2026-12-21.md`；关联笔记 `.agents/notes/implemented/process/2026-12-21-recovery-baseline-snapshot.md`。诚实纪律：未合分支成果不计已满足；静态口径与实测口径并列、不混用。

- **恢复盘点快照（2026-12-21 01:30–01:40）**：`game` main = **`f67303a`**（2026-12-18 04:16 `merge(chore): hardening S batch 1`；= `9933317` + `ed70654` 修 `state_payload_meta` v2 偏移）；`git -C E:/新worldbox项目调查/game branch --no-merged main` = **24** 条；docs 仓 main = **`c443b4f`**（已推，远端 `ls-remote` == 本地 HEAD）；E 盘清理后可用 **~293 GB**（`df` 观测 ~291G / 1.9T，85% 已用）；代码规模 13 crate / 418 `.rs` / ~300,496 行 / 2,213 `#[test]` / 0 `todo!`。
- **写时观测（game main 仍高速推进，以 `git -C E:/新worldbox项目调查/game log --oneline -1` 为准）**：main 已由 `f67303a` → `9dc0e00`（01:44 `merge(i6): evolution observatory P0`）→ `785dd4d`（`merge(app): default features empty; bevy_view opt-in (D49)`，`fix/bevy-default-gate`）；未合分支动态 **29** 条（02:20 观测；见「在飞与待派」）。
- **V0 验收实测（`verify-v0-live-run` @ `9933317`，`verify_v0 --skip-cargo`）**：V0-P01…P18 **已满足 0 / 部分 14 / 未满足 3（P05、P08、P15）/ 未运行 1（P14）**（静态口径对照：r2 清单 0/18/0/0、patrol-g-r3 0/16/1/1；基线采用最保守实测口径）；**U40 八步闭环端到端 0/8**（实现级 3 通 ①②④ / 4 半通 ③⑤⑥⑦ / 1 未通 ⑧）。
- **verify_v0 FAIL 原因（exit 1 / overall=FAIL / complete=false；PASS 4 / FAIL 2 / PENDING 11 / SKIP 3）**：A `SKIP`（`--skip-cargo`）；B `PENDING`（`scenario_runner_wired=false`，legacy runner exit 2：`v0_slice` 20 断言 0 pass / 2 fail（tick 240 vs 239、截图缺）/ 18 未求值；`first_minute` exit 2）；C `PENDING`（`dual_run` legacy PASS `0x964f6e22f91e50dd`；`save_resume_hash` 无 `--save/--load`）；D `PENDING`（DA-06 断言未求值、无 `.wbs`、population=0 / events=43）；**E `FAIL`**（`tests/screenshots/v0/` 规范基线 0 张（仅 README）；`capture_compare` FAIL：`wb_app --screenshot-script v0` → exit 2 `expected hud|screens`）；**F `FAIL`**（`wb_app --soak` 缺；`F.longrun` p99 55–59 ms@512² / 158.6 ms@1024² > 4/8 ms 预算、33/2000 tick 超预算，与 `8ac356d` 合并报告 p99 0.933 ms 冲突待复测）；G `PENDING`（`docs/benchmarks/thresholds.json`、`perf_regress.json` 缺；`G.budget` 依赖 T7 真实 metrics）。
- **关键缺口（A1/A5）**：双组合根——`wb_app::session::GameSession`（`crates/wb_app/src/session/mod.rs:398`）不消费 `SimSession`（`wb_sim::session/ports.rs:109` 才实现 `wb_api::session::GameSession`）；神力空转（`wb_sim/src/session/tick.rs:444-462` 仅 `set_moist` + `PowerEffects::default()`；wb_app 点击只弹 `CAST: V0-07 PENDING` toast）；存档回放式（段 16 唯一 `WSIM v2` 而非 wb_save 16F/G/H/I 规范段）；`wb_app` 仍 `FirstAtlas` 程序化图集、中文只探测不绘制（`ui/font.rs` 内建 5×7 ASCII）；`wb_headless` 无 `gen`/`validate-content` 子命令、scenario 默认 toy driver；`content/` 153 文件（101 物种 = batch1 41 + batch2 60；52 神力 = 41 必装 + 10 E + nuclear 可选）；`wb_app` default `["bevy_view"]` 触发 `check_layering.mjs` LAY-DEP-03 P0（`default` 含 bevy 必须关闭）→ 已由 D49 裁决 `default = []` + `--features bevy_view`（`fix/bevy-default-gate` 已合 main `785dd4d`）。
- **恢复裁决（2026-12-21，`directives.csv` D48–D50；另 D51 子进程授权由并行进程落盘）**：**D48** V1_SCOPE_PLAN 裁决（D-V1-01…08 全部采纳推荐 A：V1a/V1b 门控；V1-P01…P14 14 条出口；神力 V1a ≥20 项 → V1b 41+10 全谱；守 40 T0 + 26 生境、content-batch2 维持冻结；Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；只承诺 zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲 + ≥40 SFX；只承诺 Windows 离线单包；**V1 执行一律在 V0/M9 关闭后（D43）**）；**D49** `wb_app` default features 为空、bevy 仅可选 feature `bevy_view`（LAY-DEP-03 门禁保持 P0 不变；可玩桌面构建 `cargo build -p wb_app --release --features bevy_view` / `scripts/build_playable.sh`；不放宽门禁）；**D50** 并发口径：最多 40 子进程（主进程自限；项目 `.claude/settings.local.json` 并发 env 37→40，全局 settings.json 不改）、在飞保持 30+、大量并行分配任务。
- **r3 巡检未关闭项（正在 `fix/hardening-r3` 等处理）**：patrol-c-r3 P0×2（新增生产 `expect` 6 处：`wb_app` 5 + `wb_save::SessionState::new` 1；`default=["bevy_view"]` 门禁 P0 → D49）；patrol-c-r3 P1×9（allow 缺 reason 13、pub 面/大文件/宽参/JSON 5 套等）；patrol-d-r3 P1×3（D-36 wb_app 读档 tick 无上界 → 打开即挂死；D-37 powers Drag `to` 未裁剪 → `PowerRuntime::resolve_op` >4 s 挂起；D-38 `MAX_RESTORE_TICKS` 尺寸感知）；patrol-f-r3 P0×2（bevy_view 默认；Chunk 168 B 文档 vs 152/156 实现）+ P1×14（v0.4 候选 V04-48/49、`WB_API_VERSION=2` 口径等）；patrol-b-r3（r2 P0×6 全部「部分」；P1/P2 见报告）；patrol-e-r3（P0-E3 verify_all 部分；`check_layering` LAY-DEP-03 是 `verify_all` 唯一 FAIL）；patrol-g-r3（V0 0/14/3/1；八步 0/8）。
- **A7 待裁清单速览**：D-V1-01…08（8）+ INBOX 末 150 行 R-01…R-23（23）+ V1 建议 S-01…S-05（5）；其中 21 条主项属 V0 内可做、1 条（R-21）主项延后 V1；早期 Q-01…Q-12 已闭合。主进程本轮已落盘 D48–D50；其余建议裁决见 `recovery-baseline-2026-12-21.md` §A7 与 `.agents/notes/`。

## 敏捷迭代协议（D42，2026-12-18，现行）

> 依据：用户原话 U42「不断往游戏能玩这个目标推荐 敏捷开发 不要因为细节牛角尖陷入死局 保证代码结构 性能等等的优良 这样可以更快开发 必要的mvp 最小实现等等 加快推进获取到一个可玩版本 不是降低质量和目标 是为了从全局考虑开始开发游戏的一些思想 你可以分配子进程去联网搜索学习等等」。本节与 U40/D40 可玩性铁律并用。

- **节拍**：每轮/每波必须产出**可运行可玩 build 或更接近可玩的增量**（服务 V0 真可玩闭环），不接受只产文档/demo 不为可玩闭环服务的整轮。
- **任务分级**：**P0 阻塞可玩**（当轮修，优先派）> **P1 必须**（本轮/下一批）> **P2 打磨**（入 backlog 不阻塞）> **P3 可砍/延后**（直接入 backlog，必要时主进程裁决驳回/延后）。
- **MVP 化任务书**：每项任务写清「最小实现先合入」；P2/P3 细节入 backlog，不阻塞 MVP 合入与可玩节拍；允许先合最小实现再迭代增强。
- **时间盒**：单任务超时/超范围时，先交付 MVP 合入（或可合并补丁），剩余打磨入 backlog；禁止在细枝末节上牛角尖导致卡死。
- **DoD（完成定义）**：测试 + 门禁（fmt/clippy/test）+ **接入主循环** + 审计/截图证据；不得以"独立 demo"充当完成（D40 严禁 demo 拼接）。
- **质量保障（不降低目标）**：MVP 不等于降质——靠①分层/可替换（D38）②清楚的技术债记账（backlog/台账标注 `[MVP 简化]` 与后续加固任务）③后续加固迭代。
- **避免 demo 拼接**：每个合并必须说明对整体可玩闭环的贡献；不以 demo/原型/模块数量充当进度。
- **playtest / FHE 检查**：每 3–5 轮或每波次做一次 playtest/FHE（First Hour Experience：第一分钟/第一场意外/第一年到数代）检查，按结果调整下一轮 P0/P1 优先级。
- **允许联网调研**：可派子进程联网搜索/学习游戏开发方法论（敏捷/MVP/垂直切片/里程碑/风险驱动等），用调研得到的思想指导主进程开发规划（结论回写本队列 / GAME_DEV_REQUIREMENTS / SHARED_CONTEXT）。
- **执行协议**：`synthesis/ops/AGILE_PLAY_PROTOCOL.md`（PWP v1.1，2026-12-18；依据 `ext-research-agile-mvp-playable.md`）：wave 节拍/时间盒、Walking Skeleton 优先（G1/G2/G3）、P0–P3 分级与预提交砍单顺序（10 刀 + 永不砍 5 条）、P2 默认入 backlog 不阻塞合并、质量红线、每 wave 冷启动试玩 10 问、决策闸、角色一页表、复盘模板；调研回填见 `MVP_SCOPE_TRIAGE.md` §8。

## D42 冻结与优先级（D43 主进程裁决，2026-12-18；采纳 `synthesis/blueprint/MVP_SCOPE_TRIAGE.md`）

> 依据：MVP_SCOPE_TRIAGE.md（372 条逐条分诊）+ 用户指令 U42/D42 + U40/D40。**V0 前冻结非 V0 新派，集中资源打通 V0 垂直切片**。

### 分级总览（v2.2 现行 372 条）

| 标签 | 条数 | 定义 | 处置 |
|---|---:|---|---|
| **MVP-V0** | 174 | 阻塞 V0 可玩垂直切片 / M9 出口（UI-SCR 01/02/03/04/05/06/09/12 + HUD 子集 toast/提示条；V0-P01…P18、V0-00…V0-18） | 优先派发、当轮推进 |
| **V1** | 142 | 首个可发布版本（M10/V1）必备：广度/打磨/全套神力/13 天气视觉/故事卡/设置/教学/双语/无障碍/Kira 音频等 | V0 后再排（不新派 V1 任务） |
| **V2** | 32 | 延后/门控（I-05 B-lite、I-06 P1、I-07 P1、I-08 P1、联机、Mod 闭环、文化/信仰/王朝、交通、编辑器接口等） | 门控/R0 v0.4 通过前不启动 |
| **CUT/冻结** | 24 | 本轮冻结/不做（见下「24 条冻结集」） | 标记 `[冻结/延后]`，可砍 |
| 合计 | 372 | v2.0 折算：MVP-V0 174 / V1 140 / V2 30 / CUT 18 | — |

### 24 条冻结集（V0 前冻结，标 `[冻结/延后]` 可砍）

- I-09 竞技场 F-192…F-196（5 条，V2 门控/离线 spike 不排主线）；I-08 P2 铸造器 F-191；I-05 D-lite F-121；F-14 4096² 档位；F-127 内容规模阶梯（content batch2/3 扩展）；F-183 SHOULD 玩法扩展；F-184 MAY 扩展；F-129 钩子 H01–H19；F-130 热重载三档；F-180 Mod/内容分发；UI-SCR-13 Mod 管理；UI-SCR-20 多人/联机大厅；UI-SCR-23 回放剪辑/影片导出；UI-SCR-24 成就/统计/世界档案；UI-SCR-31 地图/场景编辑器；PLY-20 Mod 玩法；PLY-21 多人合作；PLY-22 LLM 叙述；F-186 地图/场景编辑器接口；F-81 货币 Coin（待裁）；F-12 的 P2（每日种子/搜索等）；content batch2/3 扩展与规模阶梯（PL-12）；Mod UI/钩子/热重载/分发等。完整 24 条以 `MVP_SCOPE_TRIAGE.md` §0.3/§1 逐条 CUT/冻结 标记为准。
- **已在进行/已完成的收尾分支照常合入**（不再新派 V1/V2 任务）：`content-batch2` 已修好则合（仅取 batch1 修复不引入 batch2 60 物种）；`i3-m5-custody-jobs-build`、`i6-audio-kira`、`i6-evo-observatory-p0`、`i6-perf-regress`、`i6-baseline` 等在飞继续收尾 → 合入后入 backlog/V1；其余非 V0 新任务不派。

### 迭代节拍（Iter-0…Iter-5，每迭代产出 1 个可运行可玩 build 增量 + 迭代末 playtest/FHE 检查）

| 迭代 | 可玩增量（一句话） | 出口 DoD（关键） |
|---|---|---|
| Iter-0（预备 0.5） | 解阻与冻结：`wb_api::session` 合入、content batch1 加载 errors=0、CI 绿、缺口派发 | `cargo test --locked` 绿、`cargo tree` 门禁绿、`verify_v0 --fast` 可跑、无新增 V0 阻塞 |
| Iter-1「生成→看见世界」 | 启动→主菜单→新世界→Loading→首帧真实像素世界（≥12 类生境、可燃植被/聚落/人形/≥8 物种、四时段色偏）；平移/滚轮锚点缩放 | V0-P01/02/03；`wb_headless gen` 与 `wb_app` content_hash 一致；artqa 0 hard fail；3 张截图入仓；FHE-T01/02 |
| Iter-2「时间流动+生物活动+神力」 | 8 阶段 SimSession 在真实世界跑（1×/2×/5×/10×）；人/动物可见移动觅食逃捕生亡；点选开观察器；5–8 项神力；编年史首条 | V0-P04…P09；FHE-T03…T08/10/11/12；`wb_headless scenario v0_slice ... --ticks 240` 退出 0 |
| Iter-3「编年史+存读档续跑」 | 手动存档+自动存档；读档回到同一 tick；续跑 200–400 tick 与不中断跑 `world_hash` 一致（DA-06）；≤8 MiB@1024² | V0-P10/11/12；FHE-T13/15/16；DA-06 逐字节一致；1 字节损坏→ChecksumMismatch 且原档不变 |
| Iter-4「首分钟 FHE+截图/artqa+soak」 | A1-lite 资产齐全（≥8 物种、≥12 生境、30 图标、6 组 fx、字体）；≥8 张 V0 截图基线；`verify_v0` 全量；soak/性能降级 | V0-P13…P18；FHE-T01…T09；artqa 0 hard fail；独立美术审校 PASS；soak 在预算内或登记差距 |
| Iter-5「V0 验收审校+M9 出口」 | 独立可玩性审校（V0-P01…P18 + D40 专项）+ U39 Deep 巡检 A–G（P0=0）+ 回填总账/impl_tasks + tag `m9-v0-playable` + 双仓推送 | `V0_PLAYABLE_SLICE` §7.1 出口 11 条全过；FHE-T17 5 人走查排期已定（V0b 前）；状态回填 |

### 主进程裁决（D43，写入 `GAME_DEV_REQUIREMENTS.md` §8.7 与本节）
- **FHE-R07**：M9 必测 **ONB-01…08/11/12 子集**；ONB-09/10、全量英文/无障碍归 V0b→V1。
- **FHE-R14**：toast 同屏 **3** 条（5 条归 V1）。
- **V0_PLAYABLE_SLICE §7.1 出口口径**：龙版 `first-accident`/`first-year`/12 神力/`dragon` 移 **M9 收尾 → M10 早期**；V0 用 MVP 威力子集 + 现有内容即可。
- **试玩**：M9 前 3 人内测、V0b 前 5 人走查（闭合 G-8）。
- **质量红线不降**（D26/D42）：fmt/clippy/test/独立审校/确定性 L1/分层门禁/防 panic/截图证据/许可合规每轮必做；存量债入 **hardening backlog**，新增零容忍；非阻塞 P1/P2 不阻塞可玩节拍。

### 在飞与待派（2026-12-21 02:20 快照；game main 写时 `785dd4d`；以 `git -C ../game branch --no-merged main` 实际为准）
- **未合 main（29 条，`git branch --no-merged main` 实测 @02:20）**：
  - **V0 主线/集成**：`feat/v0-integ-t34`（T3+T4 并集；分支头仍 `f67303a`、worktree 冲突未提交）、`feat/v0-integ-t56`（T5+T6a 并集 `0bbecbd`）、`feat/v0-integ-t2`（T2 rebase 后 `29e2389`）、`feat/v0-T7-port`（`dc9c27e`，T7 WIP 救回）、`feat/v0-T7-real-scenario`（`cc9d50e`，旧 WIP 已保全留档）、`feat/v0-T8d-app-bridge`＝`feat/v0-app-three`＝`feat/app-soak`（`738d719`，v0-10b+v0-14+v0-12 三合，待 rebase）、`feat/v0-08-slice-run`（`c9acc18`）、`feat/v0-10b-assets-bind`（`99c987f`）、`feat/v0-14-input-script`（`6257bd1`）、`feat/v0-T2-session-save`（`202fa68`）、`feat/v0-T3-content-bootstrap-driver`（`1cc7f9f`）、`feat/v0-T4-chronicle-producers`（`86c62de`）、`feat/v0-T5-fauna-save-view`（`f602f94`）、`feat/v0-T6a-powerruntime-borrow`（`d6e7bc6`）、`feat/v0-16-verify-scaffold`（`e1e2367`，废弃/过时）。
  - **本轮新起分支/小修**（多为 main tip 0 提交、worktree 已开工）：`fix/hardening-r3`（`785dd4d`，r3 未关闭 P0/P1：6 处新增生产 expect、D-36/D-37/D-38 等）、`fix/life-births`（`f67303a`）、`fix/life-names`（`9dc0e00`）、`fix/perf-spike`（`9dc0e00`，longrun p99 尖峰）、`fix/content-balance-v0`（`9dc0e00`）、`fix/verify-v0-calibration`（`9dc0e00`）、`feat/cjk-font-render`（`9dc0e00`）、`feat/daynight-tint`（`9dc0e00`，worktree 已建、开发中）。
  - **非 V0 收尾**（D43 冻结，不新派，收尾合入后入 backlog/V1）：`chore/hardening-s-batch-2`（`f8c8c7d`）、`chore/hardening-s-batch-3`（`49ac7d8`）、`feat/arch-ai-dsl-unify`（`66ef19a`）、`feat/content-registry-addendum`（`13b9df9`）、`feat/i0-verify-entry`（`a4889f6`）、`feat/i3-m5-custody-jobs-build`（`35cec72`）、`feat/i6-art-polish-r2`（`099a732`）、`feat/i6-audio-assets-mvp`（`5551636`）、`feat/i6-audio-kira`（`3510428`）、`feat/i6-baseline`（`ba33787`）、`feat/i6-headless-validate-content`（`f0ad109`）、`feat/i6-perf-regress`（`036b4bd`）、`feat/i6-realdriver`（`06f570d`）。
- **已合入 main（近批，按 git log 实际）**：`f67303a` hardening-s-batch-1（`455ef23`，2026-12-18 04:16）；`9dc0e00` feat/i6-evo-observatory-p0（`44bfee2`，2026-12-21 01:44，+7,914 行、改 `wb_sim/src/lib.rs`；非 V0 增量须登记 D43 范畴）；`785dd4d` fix/bevy-default-gate（`201ecf5`，D49：`wb_app` default 空 + `bevy_view` opt-in；verify_all `arch.layering` 恢复）。
- **计划/待派**：T6b 神力端到端、T8d 会话桥（`AppSession→SimSession`）、T9 soak/截图/验收收口；依据 `synthesis/ops/v0-closure-plan-2026-12-21.md`（Wave-1→Wave-2→V0 关闭）与 `synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`。
- **下一步**：按 `v0-closure-plan-2026-12-21.md` 推进；`WB_API_VERSION=2` v0.4 注记；r3 巡检建议出后更新总账（后出者为准）。

## Wave-1 在飞（32）——完成后从下列队列补位，保持 32 在飞

## 队列 A：剩余目标（11）
1. `w06-modloader-wiki`（web_refs/w06-modloader-wiki，已克隆 modloader.wiki.git 44 篇 md；用 AGENT_BRIEF_WEB.md，tier2，聚焦 Mod 开发教程：入口、Harmony 补丁、生命周期、常用 API）
2. `37-procgen-links`（repos/37-procgen-links；tier2；链接分类与高价值条目要点摘要，可 WebFetch 3–6 篇关键外部文章；写 reports/37-procgen-links/）
3. `33-zhulu-rebuild`（repos/33-zhulu-rebuild；tier2；WorldBox 政治/王朝重构 Mod）
4. `34-worldbox-multiplayer`（repos/34-worldbox-multiplayer；tier2；联机架构/状态同步）
5. `11-porcupine-fork`（repos/11-porcupine-fork；tier3；与 10 原版差异清单）
6. `30-worldbox-llm`（repos/30-worldbox-llm；tier3；极简 LLM 文字上帝模拟）
7. `w01-gleba-itch`（web；calandiel.itch.io/gleba）
8. `w02-stella-dei-itch`（web；zenith391.itch.io/stella-dei）
9. `w03-keeperrl-wiki`（web；miki151.github.io/keeperrl_wiki/，可先试 clone miki151/keeperrl_wiki）
10. `w04-widelands-site`（web；widelands.org + wiki/设计文档页）
11. `w05-ss14-docs-site`（web；docs.spacestation14.com，重点 /en/robust-toolbox/ecs.html 等）

## 队列 B：二次深挖探针（写 reports/<id>/DEEP_DIVE_<topic>.md + DEEP_DIVE_<topic>_SUMMARY.md，不覆盖主报告）
- D1 14-space-station-14：大气/化学/电网/人体器官/医疗等子系统实现 + 预测/网络同步
- D2 13-widelands：经济线程剥离 + Lua 部落数据驱动 + 多人同步
- D3 17-project-alice：POP/经济数据导向多线程 + 规则脚本
- D4 18-cataclysm-dda：submap/overmap/多 Z 与温度光照性能 + 数据校验加载
- D5 16-veloren：rtsim/economy/worldsim 深度
- D6 12-mindustry：确定性网络同步 + Entityc 注解处理
- D7 07-keeperrl：AI/小队/敌对部落生态深度
- D8 20-powder-toy：空气压力/热传导/线程分区深度
- D9 24-alien：CUDA kernel/神经控制器/演化深度
- D10 23-thrive：Auto-Evo 深度
- D11 27-neighborly：Story Sifting/GOAP 深度
- D12 25-fantasy-map-generator：政治/文化/宗教/命名深度
- D13 36-df-structures + 35-dfhack：DF 核心对象模型速查（合并探针）
- D14 02-gaia-maker / 06-rim-rs：Bevy ECS 模式对比
- D15 04-songs-of-foss / 26-worldengine / 05-stella-dei：科学化世界生成算法对比

## 专题阶段（20）见 workspace/state/themes.json
## 分册阶段（7）见 synthesis/MASTER_OUTLINE.md

## 2026-12-17 更新
- 用户反馈后已向全部在飞/复跑子智能体下发两轮追加指令：①深度强化（精读 8–12 核心源码文件、tier-1≥10000/tier-2≥5500 字、端到端调用链、数据结构字段表、证据化避坑）；②用 `write-notes-like-deepseek` Skill 在各自沙盒写 2–4 篇 Agent Note（`reports/<id>/notes/`，需通过 verify 脚本）+ `APPENDIX.md`。
- 宿主硬上限：同时 32 个子智能体（含复跑第 2 轮者）。33-zhulu-rebuild / 34-worldbox-multiplayer / 37-procgen-links 已在队列等待，任一槽位释放立即派发。
- 已完成初稿：21-sandspiel、05-stella-dei、15-ss14-docs、26-worldengine（正在做深度强化+notes 追加轮）。

## 2026-12-17 第三阶段（蓝图融合）待派发队列（槽位满时排队）
- P1 `prototype/sim-core` 微基准原型（Rust 1.100.1 已装 E:\rust；env: PATH=/e/rust/cargo/bin, CARGO_HOME=E:\rust\cargo, RUSTUP_HOME=E:\rust\rustup, CARGO_TARGET_DIR=E:\rust\target；代理 7892；写 prototype/sim-core + synthesis/blueprint/prototype-results.md）
- P2 `prototype/render-demo` 像素渲染 demo（等 ext-research-rendering 结论）
- P3 专题阶段 20 个专题（synthesis/themes/NN-<slug>.md，待 43 摘要齐备 + 术语/冲突预扫描完成）
- P4 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2 审校 → R3 验证 → R5 定稿

## 2026-12-17 第四段待派发（槽位满排队，按此顺序补位）
1. 专题 01–20（synthesis/themes/NN-<slug>.md + notes/ + EXTRA_INDEX），首批 01 worldgen-terrain、03 cellular-automata-grid-physics、06 agent-ai-jobs、04 architecture-paradigms、12 save-determinism-replay、10 evolution-artificial-life（证据已齐）
2. Ideas Lab I-02 探索（极小快速决策模型）→ I-01/I-02/I-03 debate 与裁决
3. prototype/render-demo（等 ext-research-rendering-animation）
4. 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2/R3/R5

## 2026-12-18 待办登记（U38/D38 架构分层与扩展性审计/门禁）
- [ ] **架构分层与扩展性审计**（子进程）：按 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §8 NFR/ARCH 检查 game 仓库——依赖方向（wb_core→wb_api→wb_data/wb_world→wb_sim→装配层，禁反向/环依赖）、模块边界、接口 trait/适配层（渲染/音频/LLM/存档/Mod）、内容与表现解耦、UI 模块（UI-SCR-01…20）可维护可替换；产出 `synthesis/qa/arch-layering-audit.md` + 问题清单。
- [ ] **review 门禁升级**：在实现审校检查清单/模板中加入「架构分层与扩展性检查」必检小节（NFR-03…08），后续 impl-review 子进程执行；由主进程裁决后回写 `synthesis/qa/R2_ISSUES_REGISTRY` 或新 ARCH 台账。
- [ ] **替换演练/扩展样例**：新增一个内容包条目与一个 UI 页面/适配层替换样例，验证不改内核即可扩展（排入 I5/I6 后续批次）。

## 2026-12-18 常设巡检（U39/D39，经常进行）
- [ ] **架构/健康度巡检（Quick，每次合并后）**：按 `synthesis/ops/ARCH_HEALTH_PATROL.md` 维度 A/B/D/E 抽查 + 门禁实跑 → `synthesis/ops/patrols/quick-<date>-<n>.md` + 台账。
- [ ] **架构/健康度巡检（Standard，每 3–5 轮）**：A–G 全类（代码仓 / 文档仓 / 稳定性专项并行）→ `synthesis/ops/patrols/patrol-<date>-<n>.md`。
- [ ] **架构/健康度巡检（Deep，里程碑前必做）**：A–G 全量 + 依赖图/模块度量/替换演练/压力/文档全量审计 → `synthesis/ops/patrols/deep-<milestone>-<date>.md`；**未关闭 P0/P1 不得进入下一里程碑**。
- [ ] 维护 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（ARCH-YYYYMMDD-nn 台账：OPEN→FIXING→FIXED/WONTFIX/DEFERRED，含复验）。

## 2026-12-18 V0 垂直切片（U40/D40 可玩性铁律，最高优先）
- [ ] **V0 真可玩垂直切片**：打通「新游戏 → 生成世界 → 看到画面（wb_app 第一屏：地形+相机缩放+HUD 骨架）→ 时间流动（sim 8 阶段在真实世界跑起来）→ 生物活动（content/ 生物+AI 在画面中可见活动）→ 玩家干预（至少一个神力/命令生效并有可见反馈）→ 存读档（wb_save 往返 + 读回继续跑）→ 连续游玩循环（重复运行不崩、哈希一致、可截图/录屏验收）」。
  - 依赖：i5-wbrender 合入、wb_data + content/ 加载接入、wb_headless 真实 driver（gen→world→sim→save→replay）、wb_sim（econ/life/ai）合入、wb_save 合入。
  - 验收：一份端到端脚本/场景 + 截图矩阵 + 无头指标（tick/哈希/耗时）+ 独立审校「这确实是一个能玩的整体，而不是 demo 拼接」。
  - 门禁：每个后续合并必须说明其对 V0 可玩闭环的贡献；不以 demo/原型数量充当进度。

## 2026-12-21 调度口径（D50，现行；U41/D41 的 34、D34 的 37 口径作废）
- 主进程**自设并发上限 40 子进程**（主进程自限；项目 `.claude/settings.local.json` 的 `env.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` / `CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` 已由 37→40，全局 `C:/Users/inliver/.claude/settings.json` 不改）；**在飞保持 30+**；大量并行分配任务、提高效率（用户消息 2026-12-21，`directives.csv` D50；已同步 D50 行）。
- 旧口径留档：D41（2026-12-18）自设 34 子进程、D34（37 槽位）自 2026-12-21 起作废。

## 2026-12-18 调度口径（U41/D41，~~现行~~ → 2026-12-21 起作废，改见上节 D50）
- ~~主进程**自设并发上限 34 子进程**（由 37 减少 3 个槽位；**不改** `settings.json` / `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`=37 设置）；在飞任务自然完成，不再按 37 补满，后续按 34 槽位调度，优先保留编码 / 审校 / 合并 / 巡检等关键任务。~~（已作废）

## 2026-12-18 巡检轮值与在飞巡检线（U39/D39，架构/健康度巡检）
- 规则/维度/台账见 `synthesis/ops/ARCH_HEALTH_PATROL.md`；报告落 `synthesis/ops/patrols/`，台账 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`。
- 轮值：Quick 巡检按合并批次轮换 A/B、C/D、E/F/G 三组；Standard 巡检三组并行；Deep 巡检（里程碑前必做）全组 + 主进程裁决。
- **首轮巡检（A–G 七线）结果登记（2026-12-18；报告均在 `synthesis/qa/`）**：
  | 线 | 任务 | 报告 | P0 | P1 | P2 | 状态 |
  |---|---|---|---:|---:|---:|---|
  | A 架构分层与依赖方向 | `arch-layering-u38` | `arch-layering-u38.md` / `-SUMMARY.md` | 6 | 14 | 9 | 完成（首轮基线 6.0/10；P0 转派 arch-sim-composition-root / arch-passgrid-cell-fix / i1-wbhash / v0-01 等） |
  | B 模块边界与接口可替换性 | `patrol-b-api-interfaces-r1` | `patrol-b-api-interfaces-r1.md` / `-SUMMARY.md` | 4 | 11 | 12 | 完成（P0：聚合根/端口缺失、UI 模块化缺失、类型/哈希多口径、分支结构冲突） |
  | C 代码质量与规范 | `patrol-c-code-quality-r1` | `patrol-c-code-quality-r1.md` / `-SUMMARY.md` | 1 | 10 | 10 | 完成（P0-01 生产 unwrap/expect 违纪等） |
  | D 稳定性与健壮性 | `patrol-d-stability-r1` | `patrol-d-stability-r1.md` / `-SUMMARY.md` | 2 | 7 | 11 | 完成；P0×2 已修（`fix/patrol-d-p0` → main `01bcad4`） |
  | E 测试与门禁 | `patrol-e-tests-gates-r1` | `patrol-e-tests-gates-r1.md` / `-SUMMARY.md` | 3 | 4 | 9 | 完成（P0-E1 CI 红 / P0-E2 端到端 0 测试 / P0-E3 verify_all 不检 game；转派 fix-patrol-e-ci / gate-tooling-arch / i6-realdriver / pipeline） |
  | F 文档-契约-实现一致性 | `patrol-f-consistency-r1` | `patrol-f-consistency-r1.md` / `-SUMMARY.md` | 5 | 19 | 14 | 完成（转派 fix-r2-c / wbhash / 需求基线更新） |
  | G 需求覆盖与可维护性/UI 可替换 | `patrol-g-requirements-r1` | `patrol-g-requirements-r1.md` / `-SUMMARY.md` | 8 | 10 | 6 | 完成（U40 真可玩闭环 0/8 步；转派 V0 任务 / 第一屏 / powers 等） |
  - 台账：`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01… 逐条 P0/P1 转派与关闭状态，见台账）。
  - **待整改项汇总与下一轮复检**：各线 P0（合计 29 条）+ P1（合计 75 条）见台账；**下一轮复检时间点：每 3–5 轮或下一里程碑（M1/V0）前**做 Standard/Deep 巡检并复检首轮 P0/P1 关闭情况。
  - **D42 分诊**：巡检发现分「**阻塞可玩（当轮修）** / **非阻塞（入 backlog）**」；非关键 P1/P2 不得阻塞可玩节拍（详见台账 §分诊）。

## 2026-12-18 V2 评估门控（I-09 可编程竞技场裁决，非 V0/V1 范围）
- 可编程竞技场**不进 V1 主线**；P0 离线 spike（A-lite + B，共享 Arena IR，不建 crate / 不排主线）。
- P1 五道门控全部满足后才可进入 V2 候选实现（独立 `wb_arena` crate、8 条硬约束、确定性计数裁决、3 个新哈希角色进 R0 v0.4）：
  1. V0/V1 可玩闭环已达成且稳定；
  2. R0 v0.4 已发布且明确竞技场类型 / 命名空间 / 哈希角色；
  3. 闭集规则语言与内容沙箱通过审校（不复活 `wb_script`；若需 wasm 另行裁决）；
  4. 性能配额 / 确定性回放 / 共享包内容哈希（3 个新哈希角色）通过测试与审校；
  5. U38/D38 分层与 U40/D40 可玩性门禁通过（独立 `wb_arena` 只读 `wb_api`，不污染 `wb_sim`/`wb_world` 主路径）。
- 其他：C（wasmi 脚本）延后；D 仅离线解说可选 P2（在线代理玩家驳回）；在线赛季/云排行驳回；本地 ELO/关卡/观战/社区数据包 P2（默认禁用）。
- 落地：P0 离线 spike 设计稿（`prototype/arena-spike/` 或设计稿，不写入 `wb_*` crate）；R0 v0.4 候选增量登记；张望门控（每次架构巡检 A 线复查竞技场是否误带入主线）。
- 裁决文件：`synthesis/ideas/I-09-arena-programming/verdict.md`。

## 2026-12-18 V0 垂直切片（U40/D40）补充
- V0 真可玩垂直切片任务见上节；**细化已落盘**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（+`-SUMMARY.md`，2026-12-18）；按其中任务拆分/验收脚本/截图矩阵执行，产出后更新本队列状态。

## 2026-12-18 D44 依赖白名单/分层裁决（主进程）
- 批准 `wb_app`（L4 表现层）依赖下层 L0–L3 crates：`wb_world`/`wb_sim`/`wb_save`/`wb_data`/`wb_path`/`wb_api`/`wb_core`/`wb_render`/`wb_headless`（用于 `i5-first-screen` 真实会话/生成/存档接线）。
- 方向规则：**L4 可依赖下层；下层不得反向依赖 L4**；`wb_headless→wb_app` 仍禁止；`wb_render`/`wb_audio` 等表现层内部依赖规则保持。
- 同步：`CONTRACTS-R0.md` §8.5（`V04-CRATE-01`，v0.4 候选：CRATE-13 依赖列 + 允许边 + CRATE-15/CI 白名单禁止边更新）；`GAME_DEV_REQUIREMENTS.md` NFR-05/06 注；来源 `i5-first-screen` + `arch-layering-u38` + 主进程裁决。

## 2026-12-18 D45 R0 v0.4 草案裁决（主进程；`synthesis/qa/master-rulings-r0-v04.md`）
- 采纳 `CONTRACTS-R0-v0.4-DRAFT.md` 的 C-01…C-24 / Q-01…Q-20 全部建议；现行权威仍 v0.3.2。
- 总则 3 条：① `PowerHandler` = `preview` + `resolve` + `apply(&mut dyn PowerHost)` 同源（`V04-40` 移除 apply 标 superseded）；`WB_API_VERSION` 保持 1（走 `[CONTRACT-CHANGE]`）；② `wb_net` `TimeCtrl` 允许登记偏差保留 23 章 §2.2/§2.5，迁移到 `CommandKind::{Pause,Step,Speed}` 后续；③ v0.4 发布在 V0 垂直切片合并稳定后由专门任务执行，当前仍 v0.3.2。
- **派生任务（V0 后/V1 待派）**：`arch-p0-types-unify`（wb_api::Layer 六层/Phase/Q12 等类型统一）、`gen-history-slot16`（StageSlot 16 GEN_HISTORY）、`water-flag-unify`（set_water 清 FRESH|BRACKISH|LAKE_OUTLET 同源）、`doc-r0-v04-publish`（v0.4 发布时更新 CONTRACTS-R0/各章/台账）、docs 同步项（C-02/C-03/C-04/C-07/C-11/C-14/C-15/C-18/C-22 等文档回填）。
- 状态：`v0-03-save-roundtrip`（e5d3b1e）与 `v0-17` 已入合并队列；`v0-05` 修复中。

## 2026-12-18 D46 单一真源裁决（UI/字体）
- UI 图标/九宫格/光标/令牌：**`assets/ui/atlas_ui.*` 唯一权威**；`assets/art` icons 仅世界/物种/物品并加 `art_` 前缀（不与 UI 图标混源）。
- 字体：**`assets/fonts/` 唯一真源**；art 位图字体 deprecated；回退链 Fusion Pixel → Noto 子集 → bitmap8。
- 落点：`content-ui-strings-audit.md`、`i6-fonts-ui-assets`、`v0-10b-assets-bind`、`i6-real-assets-a1(-extra)`；后续 UI/资产任务按此执行。

## 2026-12-18 D47 V0 集成接线计划（主进程裁决；`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`）
- 采纳 V0 集成接线计划：实现子任务 **T1–T9**（T1 段编码单源 `wb_api::save::seg`、T2 会话存档/组合根、T3 内容/bootstrapping driver、T4 编年史生产者、T5 生态/fauna 接线、T6a PowerRuntime 借用化、T7 真实驱动/场景、T8 截图/verify、T9 soak/发布）；**V0 集成期按计划 W1–W9 波次推进**。
- `WB_API_VERSION=2` 接受并记入 R0 v0.4 注记。
- 进展：T1（cc376d6）、simroot-p1-fix（49924ed）、patrol-e-r2（6362339）、content-alignment（b364a6e）、perf/sim-tick-spike（8ac356d）、v0-03/04/05/06/12/16b/17/18、first-screen、powers、eco、real-assets(+extra)、fonts-ui、wbnet-hashcadence、arch-p0-types-unify、passgrid 等已合 main；在飞 T2（467f9bd）、T3（1cc7f9f）、T4（86c62de）、T5/T6a/T7/app-three、各 review/巡检 r3/verify-v0-live/hardening-s-batch-3/content-lang review。

## 2026-12-21 02:45 进度（wave1 同步；写时回填 03:25，game main 观测 `01bda43`，docs 写前 `cb93664`）

- **game main 已合（本轮，含合并报告）**：
  - `9dc0e00` feat/i6-evo-observatory-p0（44bfee2；合并报告 `synthesis/ops/merge-i6-evo-observatory-p0-2026-12-21.md`；非 V0 增量，D43 范畴登记）
  - `785dd4d` fix/bevy-default-gate（201ecf5；D49：`wb_app` default 空 + `bevy_view` opt-in；后继 `968c43b` = 15332f8 D49 agent note；报告 `merge-fix-bevy-default-2026-12-21.md`）
  - `cd4809f` feat/content-registry-addendum（13b9df9；报告 `merge-content-registry-addendum-2026-12-21.md`；2263 passed/0 failed/15 ignored）
  - `e8ee520` feat/v0-integ-t56（0643417 = T5 fauna save view f602f94 + T6a PowerRuntime borrow d6e7bc6；报告 `merge-v0-integ-t56-2026-12-21.md`；2293 passed/0 failed/15 ignored；tag impl-v0-integ-t56-v1）
  - `01bda43` feat/v0-integ-t2（29e2389；T2 SimSession real section save/restore + WBH2 world_hash；**注意**：`tmp/recovery/TRAIN-wave1.md` 记合并后 `cargo test --workspace --locked` 12 failed（16E 解码硬编码 6 系统 → 含 powers/fauna 时 `E-SAVE-SIM-SYSTEM-UNKNOWN`；`session_codec_roundtrip` 2、`wb_sim --lib` 1、`save_v0_roundtrip` 8、`session_root` 1）→ 本地 main 未 tag 未推送；03:14 观测 game 工作树 `M crates/wb_sim/src/session/v0_save.rs`（+fauna/powers 解码臂）修复中；`feat/v0-integ-t2-fix @7452b7f` 与 `fix/t56-audit-fixes @4fd6e71` 未含该修复）
- **在飞分支（`git -C ../game log --oneline -1 <branch>` 03:21 实测；`--no-merged main` = 46）**：
  - 集成链：`feat/v0-integ-t34` @8f6313b（T3+T4 集成 + agent note；03:10 train 合入 attempt 冲突 5 文件 6 hunk 已 abort，改派 `integ-t34-r2`）、`feat/v0-integ-t2-fix` @7452b7f（与 main 01bda43 树逐字节相同，TRAIN 记无独有提交）、`feat/v0-T6b-powers` @8ec59dd、`feat/v0-T7-port` @96a2af8（无审校结论）、`feat/v0-T7-real-scenario` @cc9d50e（WIP 救回）、`feat/v0-T8d-app-bridge` @5b607ea（WIP）、`feat/v0-app-three` @738d719、`feat/app-assets-wire`/`feat/art-pack-swap`/`feat/app-menu-v0`(=8450667)/`feat/onboarding-v0-min`/`feat/v0-flow-script` @738d719（app-three 别名）
  - 应用/表现：`feat/cjk-font-render` @2fc8d2f、`feat/daynight-tint` @fb74a48、`feat/app-soak` @e958fb0、`feat/shots-baseline-v0` @b8f2e08、`feat/validate-content-port` @16f8242（移植报告 `tmp/recovery/PORT-validate-content.md`；TRAIN-wave1 03:16 记审校中，docs 仓尚未见审校报告）、`feat/ci-workflow` @8926384
  - 修复/加固：`fix/hardening-r3` @d69d02e（D-36/D-37/生产 expect 清零/wb_save SessionState::new 去 panic/verify_all gate_config D49 断言留 docs 工作树）、`fix/perf-spike` @920df95、`fix/life-births` @bd99430、`fix/life-names` @010f34b、`fix/content-balance-v0` @3cc7ae8、`fix/verify-v0-calibration` @c643064
  - 非 V0/旧分支：`feat/i6-perf-regress-port` @55dedbe、`feat/i6-art-polish-r2` @099a732（artqa PASS 待合）、`chore/hardening-s-batch-2` @f8c8c7d、`chore/hardening-s-batch-3` @49ac7d8、`feat/arch-ai-dsl-unify` @66ef19a、`feat/i6-audio-assets-mvp` @5551636、`feat/i6-audio-kira` @3510428、`feat/i3-m5-custody-jobs-build` @35cec72、`feat/i6-headless-validate-content` @f0ad109、`feat/i0-verify-entry` @a4889f6、`feat/i6-baseline` @ba33787、`feat/i6-realdriver` @06f570d（旧 V0 收尾见 `synthesis/ops/branch-triage-2026-12-21.md`）
- **审校结论摘要（`synthesis/qa/`，本轮 docs 已落盘）**：
  - `impl-review-v0-app-three`：有条件通过 7.8/10，P0=0/P1=3/P2=12，0 冲突可合，合前须落 4 条必改（D49 default=[] 已满足、CJK 开关、报告/指标修订、CLI 校验+OPEN 记录）
  - `impl-review-v0-T2-session-save`：有条件通过 8.0/10，P0=0/P1=4/P2=13，可合；P1-1（16E 解码硬编码 6 系统）为集成必改（01bda43 后 12 failed 即此项）
  - `impl-review-v0-T5-fauna-save-view`：有条件通过 7.0/10，P0=2/P1=3/P2=9（集成必改项）；`impl-review-v0-T6a-powerruntime-borrow`：有条件通过 7.4/10，P0=0/P1=6/P2=13（作为 T6 收尾基线与 T5 集成输入）
  - `artqa-v0-r2-2026-12-21`：有条件 6.6/10，P0=3/P1=4/P2=8；资产本体 PASS（main A1x 7.0 / +polish R2 7.6）、wb_app 绑定观感 7.0、V0 美术出口未通过；P1① 合 `feat/i6-art-polish-r2`（零冲突、净改进 7.0→7.6）
  - `patrol-a-b-r4-2026-12-21`：A/B 线 r4，P0=3/P1=7/P2=9（P0：双组合根仍在 / PowerRuntime 未接 SimSession / 存档生产路径 + world_hash 契约断裂）；`check_layering --no-baseline @785dd4d` P0=0/WARN=66（D49 后 LAY-DEP-03 清零）
  - `playtest-wave1-2026-12-21`：冷启动试玩 3.0/10 不可玩（yes 1/partial 4/no 5），V0 八步走到第 5 步，第 6 步玩家干预阻断（CAST: V0-07 PENDING）、30 秒人口归零、全英文、1024 DeviceLost 崩溃
  - `branch-triage-2026-12-21`：旧分支处置 A 直接合 3 / B 需修后合 7 / D 废弃归档 12 + 在飞保留 1（app-three）
- **IDEAS LAB**：I-10 Art Pack（探索 `exploration.md` + 辩论 `debate.md` → **D52** `adopted_partial`，`verdict.md`）；I-12 Logic Swap（探索 → **D53** `adopted_partial`，辩论待补，`verdict.md`）；I-11 第一分钟魔法（`exploration.md`，exploring 待辩论/裁决）
- **状态文件**：`impl_tasks.csv` 已合/在飞 tip 回填（118 行）；`ideas.json` 增 I-10/I-11/I-12；`ARCH_HEALTH_PATROL_LEDGER.md` §2.5 r4 登记；`state-steward-log.md` §17。

## 2026-12-21 04:10 进度（wave2 同步；写时回填 04:55，game main 观测 `ecfd0ba`，docs 写前 `ae9b07d`）

> 口径：只记可确认事实（`git -C ../game log --first-parent`、`git branch --no-merged main`、`synthesis/ops/merge-*-2026-12-21.md`、`tmp/recovery/TRAIN-wave2.md`）；`game` main 仍在高速推进，以 `git` 实际为准。

- **game main 已合（wave2，自 `d259265` 起，均带合并报告 + tag + 已推送 ls-remote MATCH）**：
  - `81a9918` feat/ci-workflow（8926384；报告 `merge-ci-workflow-2026-12-21.md`；tag impl-ci-workflow-v1；2308 passed/0 failed/15 ignored）
  - `c36aebb` feat/i6-art-polish-r2（099a732；报告 `merge-i6-art-polish-r2-2026-12-21.md`；tag impl-i6-art-polish-r2-v1；审校 8.4/10 P0=0/P1=2/P2=7；2308 passed；validate_assets 13 组 0/0；P1-1/P1-2 → V1 美术债务）
  - `fe52f15` feat/validate-content-port（16f8242）+ `1eb7c13` 审校落改（P0-1 测试 20/13、P1-1 报告/note 数字、P2-1/P2-3）；报告 `merge-validate-content-port-2026-12-21.md`；tag impl-validate-content-port-v1 → 1eb7c13；审校 7.7/10 修后可合 P0=1/P1=2/P2=10；2322 passed/0 failed/15 ignored；CLI exit 0 errors=0 warnings=44
  - `db43093` feat/v0-integ-t34-r2（69238ee；T3 content/bootstrap driver 1cc7f9f + T4 chronicle producers 86c62de 二次集成；报告 `merge-v0-integ-t34-r2-2026-12-21.md`；tag impl-v0-integ-t34-r2-v1；无独立审校，作者 2335/0/15 + 2 回归测试；合并门禁 2349 passed/0 failed/15 ignored；from_bootstrapped 8 系统含 fauna+powers；WSIM v3；B-P1-4 桥重播种）
  - `d2f0531` fix/verify-v0-calibration（c643064；报告 `merge-verify-v0-calibration-2026-12-21.md`；tag impl-verify-v0-calibration-v1；无独立 impl-review，node 自测 38/38；2349 passed；不改 LIMITS 阈值）
  - `ecfd0ba` feat/i6-perf-regress-port（6a0d3ea；报告 `merge-i6-perf-regress-port-2026-12-21.md`；tag impl-i6-perf-regress-port-v1；主进程裁决只合工具+thresholds，G.perf_regress 暂 FAIL 为旧基线+共享机负载，不阻塞 V0；2364 passed/0 failed/16 ignored）
  - 早前同轮：`01bda43` T2 + `3932014` 16E 解码修复 + `d259265` note（TRAIN-wave2 基线 2309 passed/0 failed/15 ignored）
- **在飞分支（写时 04:54 `git branch --no-merged main` = 41；按 `git rev-parse --short` 实测）**：
  - 集成链：`feat/v0-integ-t34` @8f6313b（已并入 db43093）、`feat/v0-integ-t2-fix` @f31ac32（T2 integ fixes）、`feat/v0-app-three-r1` @9183484（app-three 集成到 main + review P1/P2 跟进 + 多次 merge main）、`feat/v0-app-stack` @b71e05e（cjk/daynight/soak/shots/app-menu/T8d 集成 + T2 restore WIP）、`feat/v0-T6b-powers` @1887390（+ 别名 `feat/v0-T6b-powers-fix` @1887390；审校 7.2/10 修后可合 P0=1/P1=4/P2=9，main×T6b 5 文件冲突）、`feat/v0-T7-port` @39bceea、`feat/v0-T7-real-scenario` @cc9d50e、`feat/v0-T8d-app-bridge` @5ef63fc、`fix/t56-audit-fixes` @ab97deb（WBPW/WBPS codec + 16E powers decode arm + FaunaSystem 注册回归）
  - app-three 别名/派生：`feat/v0-app-three` @738d719、`feat/app-assets-wire` @738d719、`feat/onboarding-v0-min` @738d719、`feat/art-pack-swap` @35b25fc、`feat/v0-flow-script` @1e6d3fe、`feat/app-menu-v0` @585befb
  - 应用/表现：`feat/cjk-font-render` @1a2396f、`feat/daynight-tint` @fb74a48、`feat/app-soak` @e958fb0、`feat/shots-baseline-v0` @b8f2e08、`feat/p07-entity-ext` @f85752c（0bbecbd 祖先在 main，f85752c 未合）
  - 修复/加固：`fix/hardening-r3` @d69d02e、`fix/perf-spike` @b8005e5、`fix/life-births` @bd99430、`fix/life-names` @010f34b、`fix/content-balance-v0` @ecfe7ae
  - 非 V0/旧分支（D43 冻结/收尾）：`feat/i6-audio-assets-mvp` @5551636（审校 7.6/10；主进程裁决暂缓不合 → backlog/V1）、`feat/i3-m5-custody-jobs-build` @35cec72（复验 8.1/10 修后可合 P0=0/P1=1/P2=6）、`feat/i6-perf-regress` @036b4bd、`feat/i6-headless-validate-content` @f0ad109（均已被本波合入分支取代，待批清理）、`feat/i6-audio-kira` @3510428、`chore/hardening-s-batch-2` @f8c8c7d、`chore/hardening-s-batch-3` @49ac7d8、`feat/arch-ai-dsl-unify` @66ef19a、`feat/i0-verify-entry` @a4889f6、`feat/i6-baseline` @ba33787、`feat/i6-realdriver` @06f570d、`feat/v0-08-slice-run` @c9acc18、`feat/v0-10b-assets-bind` @99c987f、`feat/v0-14-input-script` @6257bd1、`feat/v0-16-verify-scaffold` @e1e2367、`feat/v0-T2-session-save` @202fa68
- **审校结论摘要（本轮 docs 已落盘）**：
  - `impl-review-i6-art-polish-r2`：8.4/10 有条件通过 P0=0/P1=2/P2=7（已合 c36aebb；P1-1 CVD 门 best-of-palette 口径夸大、P1-2 SIL-DUP 无最小阈值 → V1 美术债务）
  - `impl-review-i6-audio-assets-mvp`：7.6/10 有条件通过 P0=0/P1=3/P2=8（技术面可合；P1-1 62.9 MB WAV 体量待裁决 → 主进程裁决暂缓不合，backlog/V1）
  - `impl-review-validate-content-port`：7.7/10 修后可合 P0=1/P1=2/P2=10（已落改 1eb7c13 并合 fe52f15）
  - `impl-review-v0-T6b-powers`：7.2/10 修后可合（分支自身 8.1 / 合并就绪 6.2）P0=1/P1=4/P2=9（未合；main×T6b 5 文件冲突）
  - `impl-review-i3-m5-custody-recheck`：8.1/10（旧 7.6）修后可合 P0=0/P1=1（新 P1-6）/P2=6，零冲突（未合）
  - `impl-review-content-registry-addendum-recheck`：8.6/10（旧 7.5）Pass P0=0/P1=0/P2=1（已合 cd4809f）
  - 早前同轮口径：app-three 7.8 / T2 8.0 / T5 7.0 / T6a 7.4 / artqa 6.6 / playtest-wave1 3.0 / patrol-a-b-r4 AB P0=3/P1=7/P2=9（见上一节）
- **IDEAS LAB**：I-11 辩论落盘（`I-11-first-minute-magic/debate.md`，建议 adopted_partial，待主进程裁决）；I-12 辩论落盘（`I-12-logic-swap/debate.md`，与 D53 一致）；I-13 Auto-Balance 探索落盘（`I-13-auto-balance/exploration.md`，status=exploring，待辩论/裁决；已登记 `ideas.json` 与 `IDEAS_REGISTRY.md`）
- **状态文件**：`impl_tasks.csv` 122 行（新增 v0-integ-t34-r2 / v0-app-stack / v0-app-three-r1 / fix-t56-audit-fixes；已合 7 条 + 在飞 tip 刷新）；`ideas.json` 13 条；`state-steward-log.md` §18。

- **追补（04:5x 落盘，随追补 commit 纳入）**：`patrol-c-d-r4-2026-12-21.md`（C/D 线 r4：C P0=2/P1=6/P2=6 + D P0=3/P1=6/P2=8 = P0=5/P1=12/P2=14，31 条 `ARCH-20261221-20…50`；P0：D-37 Drag 未裁剪进生产 SimSession、D-36 wb_app plan.tick 无上界、observatory parse_lineage_ron 递归无上限栈溢出、生产 expect 7 处、FaunaState::decode_snapshot 宽高零上限；开工 9dc0e00 / 最新 main ecfd0ba；已登记 ledger §2.6）；`impl-review-daynight-tint`：7.5/10 有条件通过 P0=0/P1=2/P2=5（feat/daynight-tint @fb74a48；对 main ecfd0ba 零冲突、对 app-three 3 文件语义冲突；未合）；r4 两线合计 P0=8/P1=19/P2=23。

## 2026-12-24 恢复进度（state-steward-5 写时快照；game main `13002b9`，docs 写前 `d5767e3`）

> 口径：只记可确认事实（`git -C ../game log --first-parent -30 main`、`git branch --no-merged main`=24、`synthesis/ops/merge-*-2026-12-2{1,2}.md`、`tmp/recovery/TRAIN-wave{3,4,5}.md`、`WAVE5-finalize.md`、`verify-rerun3-out/v0_acceptance.json`）。

- **game main = `13002b9`**（`merge(sim): soak perf fixes — incremental EventLog::iter_since + chunk-granular COW terrain snapshot (16 KiB dirty chunk) (fix/soak-perf-fix)`，2026-12-22 01:59 合并，2026-12-24 wave5-finalize 补门禁/tag/推送）。已推送（ls-remote MATCH 见 `merge-soak-perf-fix-2026-12-22.md` §4）。
- **wave3（ecfd0ba → 6ce60fb，11 合，均为 --no-ff 合入 + tag）**：
  - `7feebc8`+`2434e6c` fix/hardening-r3（d69d02e；tag impl-hardening-r3-v1→2434e6c；2368 passed/0/16）
  - `94a9d82`+`b6582b8` fix/perf-spike（b8005e5；tag impl-perf-spike-v1→b6582b8；2373 passed/0/16）
  - `0292f58` fix/content-balance-v0（ecfe7ae；tag impl-content-balance-v0-v1；2382 passed/0/16）
  - `2cf6963` fix/t56-audit-fixes（be2fa00；tag impl-t56-audit-fixes-v1；2389 passed/0/16）
  - `7bdd596` feat/v0-app-stack（3c833cc；tag impl-v0-app-stack-v1；2484 passed/0/16）
  - `0816a42`+`78c41fb` fix/t2-audit-port（1f96360；tag impl-t2-audit-port-v1；2498 passed/0/16）
  - `1011ab4`+`153c02d` feat/v0-T7-port-fix（fd5cbda；tag impl-v0-T7-port-fix-v1→153c02d；2505 passed/0/16）
  - `7564bc5` feat/art-pack-swap（2192325；tag impl-art-pack-swap-v1；2515 passed/0/16）
  - `bc0caf3` fix/life-births（bd99430；tag impl-life-births-v1；2521 passed/0/16）
  - `1627c4d` fix/life-names（010f34b；tag impl-life-names-v1；2531 passed/0/16）
  - `6ce60fb` feat/v0-T6b-powers-fix（67f4241；tag impl-v0-T6b-powers-v1；2550 passed/0/16）
- **wave4（6ce60fb → 7da4d06，4 合）**：`790bd4c` feat/robustness-port（ada5aad；tag impl-robustness-port-v1；2576 passed/0/16，+26）；`1f0f62d` feat/i3-m5-custody-r2（2690308；tag impl-i3-m5-custody-r2-v1；2625 passed/0/17，+49）；`b1728a5` fix/verify-v0-fix（e7391ce；tag impl-verify-v0-fix-v1；2627 passed/0/17 + node 42/42）；`7da4d06` feat/v0flow-port-2（d656af6；tag impl-v0flow-port-v1；2630 passed/0/17）。
- **wave5（7da4d06 → 13002b9，3 合）**：`7fad606` feat/onboarding-port-2（74dca6e；tag impl-onboarding-port-v1；2648 passed/0/17，98 suites，+18）；`d9c08d6` feat/shots-rebaseline-2（8ae3395；tag impl-shots-rebaseline-v1；2648 passed/0/17，仅改 ui/mod.rs world_clock 派生 display_phase，10 张截图未入仓）；`13002b9` fix/soak-perf-fix（c878c8b；tag impl-soak-perf-fix-v1；2648 passed/0/17；60 s soak p95 4.741→2.498 ms PASS，600 s 仍 FAIL）。
- **verify_v0 实测（verify-rerun-3，2026-12-22 01:27–01:37，`--skip-cargo`，被测 main `7fad606`，工作树 `game-worktrees/verify-rerun-3`，证据 `tmp/recovery/verify-rerun3-out/`，out 共 51 MB）**：overall **FAIL** exit 1，`complete=false`，duration 625.9 s；阶段 A SKIP / B PASS / C PASS / D PASS / E FAIL / F FAIL / G FAIL；**检查 20 项：PASS 13 / FAIL 4 / SKIP 3**（PENDING 0）。
  - PASS 13：`B.capability`、`B.scenario_run`（19/19，hash 0x7bbc75138b2e4c94）、`B.first_minute`（13/13，hash 0x4c05532461850d52）、`C.dual_run`（修复后 PASS）、`C.save_resume_hash`（场景内 Save@120→Load@121 续跑一致）、`D.da06_assertion`、`D.preserved_state`、`D.save_artifact`（3 个 WBSV 全过）、`E.baselines_present`、`E.baseline_validation`、`F.longrun`（512² 2000 tick P95 0.5918 ms / P99 1.106 ms）、`G.longrun_thresholds`、`G.thresholds`。
  - FAIL 4：`E.capture_compare`（10 张截图超容差：01/02 changed 3.213%/1.863%，03–10 changed 93.8–95.0%；旧基线过期，待 shots-rebaseline-4 重录合入）；`F.app_soak`（600 s：step P95 17.7354 ms > 4 ms，ticks 5337/6000，peak RSS 140.4 MiB，growth 50.45 MiB，fps p50 49.98，panic 0）；`G.budget`（1024² 场景 step P99 128.87 ms > 8 ms，非稳态口径）；`G.perf_regress`（25 项回归，共享机负载噪声，探针 `verify-rerun3-probe/perf_regress-rerun.json` summary 33 total / 21 regression / 19 noisy）。
  - SKIP 3：`A.fmt` / `A.clippy` / `A.test`（`--skip-cargo`）。
  - 注：`verify-rerun-3` 的详版报告在 `tmp/recovery/` 未见独立 md（仅 `verify-rerun3-build.log`、`verify-rerun3-poll.log`、`verify-rerun3-out/`、`verify-rerun3-probe/`）；以上数字取自 `verify-rerun3-out/v0_acceptance.json` 与 `exit.txt`。
- **剩余缺口（V0 收口）**：① `E.capture_compare` — `feat/shots-rebaseline-4 @e76943c` 重录 10 张 v0 截图（2026-12-24 11:48 提交，未合）；② `F.app_soak` 600 s — `fix/soak-600`（worktree 有未提交 `crates/wb_sim/src/session/tick.rs` 改动）继续收；③ `G.budget` P99 口径 + `G.perf_regress` 基线/噪声裁决；④ `fix/bevy-playable-build`（`wb_app_bevy.exe` 2026-12-24 11:51 release 构建完成 6m29s，`tmp/recovery/playable/`）；⑤ D54 的 V0-8 `compose_frame` 同源 / `MotionScale`、V0-5 粒子（`feat/art-water-lod` / `feat/polish-no-proto` / `feat/menu-hook` 等 worktree 尚无提交）；⑥ D55 的 V0 静态平衡工具（`feat/balance-static-tools` worktree 尚无提交，`tmp/balance-proto/` 有原型）；⑦ R0 v0.4 草案未刷新、R0 缺 16F/G/H 与 tag 9 行、D53 replace_handler 未落地（patrol r4 F/G 线）。
- **在飞/未合分支（写时 `git branch --no-merged main` = 24）**：新增活跃 `feat/shots-rebaseline-4 @e76943c`（未合）；`fix/soak-600 @13002b9`、`fix/bevy-playable-build @13002b9`、`feat/menu-hook @7fad606`、`feat/polish-no-proto @7fad606`、`feat/art-water-lod @7da4d06`、`feat/balance-static-tools @7da4d06` 均为「= main 祖先」的 worktree 分支（尚无独有提交）；旧未合 24 支：`chore/hardening-s-batch-2`、`chore/hardening-s-batch-3`、`feat/app-assets-wire @f4900aa`、`feat/app-menu-v0 @585befb`（新 tip，app-stack 用的是旧 tip 8450667）、`feat/arch-ai-dsl-unify`、`feat/i0-verify-entry`、`feat/i6-audio-assets-mvp`、`feat/i6-audio-kira`、`feat/i6-baseline`、`feat/i6-headless-validate-content`、`feat/i6-perf-regress`、`feat/i6-realdriver`、`feat/onboarding-v0-min @0feed98`、`feat/p07-entity-ext @f85752c`、`feat/t8d-finish @edb2d1a`、`feat/v0-08-slice-run`、`feat/v0-14-input-script`、`feat/v0-16-verify-scaffold`、`feat/v0-T2-session-save`、`feat/v0-T7-real-scenario @cc9d50e`、`feat/v0-flow-script @6dd51cc`、`feat/v0-integ-t2-fix @f31ac32`、`fix/app-power-id @c45d9fe`、`feat/shots-rebaseline-4 @e76943c`。其中约半数已被 port 分支取代，待 triage。
- **已删分支/清理（wave5-finalize 2026-12-24）**：`feat/onboarding-port-2`、`fix/soak-perf-fix`、`feat/shots-rebaseline`、`feat/v0flow-port`、`feat/onboarding-port` 已 `worktree remove` + `branch -d`（均确认已合）。
- **审校/巡检新增（docs 已落盘待提交）**：`impl-review-*` wave3/4 审校报告（perf-spike/REVIEW-fixes-a、life-births/REVIEW-fixes-b、content-balance-v0、v0-T6b-powers、hardening-r3、T7-port、cjk-font、daynight-tint）；`patrol-e-f-g-r4-2026-12-21`（P0=0/P1=11/P2=12，23 条 `ARCH-20261221-51…73`；阻断级 P1：51、53、60、61）；`visual-review-v0-2026-12-21`（6.3/10 有条件通过，V0-13 未通过，Top 8 观感问题）；`verify-v0-rerun-2026-12-21`（@6ce60fb）；`playtest-wave1`（3.0/10 不可玩）；`merge-*-2026-12-21/22` 共 18 份；`I-11 verdict.md`（D54）、`I-13 debate.md + verdict.md`（D55）。
- **IDEAS**：I-11 → `adopted_partial`（D54）；I-13 → `adopted_partial`（D55）；`ideas.json` 状态已同步。
- **状态文件**：`directives.csv` +D54/D55（55 行）；`ideas.json` I-11/I-13 status=adopted_partial；`impl_tasks.csv` 139 行 + 表头（112 merged / 22 in_flight / 2 done / 1 done_pending_review / 1 in_review / 1 in_progress）；`ARCH_HEALTH_PATROL_LEDGER.md` §2.7（r4 E/F/G 登记，r4 总计 P0=8/P1=30/P2=35 共 73 条）；`state-steward-log.md` §19。
- **wave6 补记（提交前写时 20:34 后，`tmp/recovery/TRAIN-wave6.md`）**：game main `13002b9` → **`9839f4f`**（fix/bevy-playable-build @a63e063，tag impl-bevy-playable-build-v1；build_playable.sh 固定 RUSTUP_TOOLCHAIN=1.100.1/--locked/jobs=6；2648 passed/0/17）→ **`42a2ca5`**（feat/shots-rebaseline-4：e76943c 重录 10 张 v0 基线 + README + Agent Note，tag impl-shots-rebaseline-v2；2648 passed/0/17；报告 `merge-shots-rebaseline-v2-2026-12-24.md`、`merge-bevy-playable-build-2026-12-24.md`）。未合：`fix/soak-600 @a07f2ed`（临时探针 WIP）、`feat/content-balance-p1 @f6a657f`（待确认）；`--no-merged main` = 25。截图基线已入 main（`E.capture_compare` 待 verify_v0 复跑）；600 s soak 仍 FAIL（verify_v0 F.app_soak p95 16.95 ms、G.budget P99 79.42 ms、G.perf_regress PENDING 缺 perf_regress.json）。`impl_tasks.csv` 提交前更新为 **139 行**（112 merged / 22 in_flight）。
