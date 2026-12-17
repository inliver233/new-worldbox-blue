# 敏捷可玩迭代执行协议（AGILE_PLAY_PROTOCOL，PWP v1.1）

> **性质**：本项目「可玩优先、敏捷迭代、不降质量」的**可执行协议**（D42/U42 的落地操作手册）。不是需求总账、不改任何需求/契约/任务编号；与既有文件互补：需求分级看 `synthesis/blueprint/MVP_SCOPE_TRIAGE.md`、V0 玩家可见判定/任务看 `synthesis/blueprint/V0_PLAYABLE_SLICE.md`、首小时体验看 `synthesis/blueprint/FHE_ONBOARDING_SPEC.md`、架构与健康度巡检看 `synthesis/ops/ARCH_HEALTH_PATROL.md`、需求总账/治理看 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §8。
> **依据**：用户原话 U42/D42（敏捷开发、避免细节牛角尖、必要 MVP/最小实现、尽快拿到可玩版本但不降质量与目标）+ 主进程裁决 D43（冻结 24 条、Iter-0…5、质量红线不降）+ U40/D40（真可玩闭环铁律）+ U38/D38（分层可替换）+ U39/D39（巡检）+ 外部调研 `synthesis/blueprint/ext-research-agile-mvp-playable.md`（805 行，来源 S01–S58，2026-12-18；以下用 `S51`、`AM-01` 等引用）+ `workspace/state/queue.md`「敏捷迭代协议（D42）」「D42 冻结与优先级」。
> **工作根**：`E:\新worldbox项目调查\参考项目`（文档仓，本协议所在）；游戏实现仓 `E:/新worldbox项目调查/game`（main）与 `E:/新worldbox项目调查/game-worktrees/<task-id>`。
> **权威顺序**（冲突时）：① 用户指令/`queue.md` D42–D43 主进程裁决与硬红线 → ② R0 契约（`CONTRACTS-R0.md`）与 `V0_PLAYABLE_SLICE.md` M9 出口 → ③ 本协议 → ④ 调研报告建议（标 `[建议]` 的条目未获主进程追认前按"执行默认、可被主进程否决"处理）。
> **版本**：PWP v1.1（2026-12-18，任务 `apply-agile-research-protocol`，从 `ext-research-agile-mvp-playable.md` §4/§5/§6 转写并适配本项目）。协议带版本号；每次 Retro 后修订并在此记一行。

---

## 0. 一页速查（TL;DR）

1. **一句话纪律**：**固定时间、护住质量红线、用优先级砍范围**——"fix the time, protect quality and use priority to manage scope"（S51）；"fixed time, variable scope"（S46）。**砍的是"做什么"（scope），不是"做多好"（red lines）**。
2. **三层节拍**：任务（Appetite S/M，L/XL 必须拆薄）→ 波次 Wave（1–2 工作日或按主进程会话节拍缩放；`T+1.5` 冻结、`T+2` 验收、10–20% cooldown）→ 迭代 Iter-0…Iter-5（`MVP_SCOPE_TRIAGE.md` §4）→ 里程碑闸 M9（V0 垂直切片）/ M10（V1a/V1b）。
3. **每 wave 必须产出可玩 build 增量 + 证据**（§1.3）：main 可构建 `wb_app`/`wb_headless`、`verify_v0`（或 Iter-0 的 `--fast`）可跑、≥2 张新/更新截图、自动门禁 JSON、V0-P 进度变化、Wave Facts 1 页、tag/双仓推送（D35）。
4. **Walking Skeleton 先行**（§2）：先把 `wb_app ↔ GameSession ↔ wb_sim ↔ wb_save ↔ wb_world` 最短端到端细线通电（调研 V0-A 的 `V0-00b` 提案，S/M 级），再把它加厚；V0 三子闸门 **G1 能跑 → G2 跑对 → G3 成品**（"Get it working → Get it working right → Polish it"，S38）。
5. **最小闭环看"进不进玩家脑子"**（S08）：V0 每个系统过三问——能在玩家脑内形成可读因果吗？是支持该故事的最小表示吗？**Option 0（不做）**会怎样？答不上来的入 V1/V2 backlog。
6. **任务分级**：P0 阻塞可玩（当轮修、抢占）> P1 必须（本 wave/本迭代）> P2 打磨（**默认入 backlog，不阻塞合并**）> P3 可砍/延后（WON'T/概念库）。
7. **预提交砍单顺序**（§3.2）：现在写死 10 刀顺序（从 P18 多余截图 → V0-15 Kira → 小地图/定位 → 非雨天气 → 祝福/陨石 → 次要瓦片变体 → 自动存档 → 故事卡模板 → 动物种类 → 后台线程/10× 上限），砍到仍保留「看世界→施放→因果→存读档→继续」闭环；**5 条永不砍**（§3.2/§5）。
8. **P2 默认 backlog、非阻塞不阻塞合并**（§4）：仅"机械性、零风险、<15 分钟、不碰契约/哈希"的 P2 可在合并时顺手修；审校 1 轮 + 修复 1 轮，第 2 次仍 FAIL 触发断路器，**禁止第 3 轮**；存量债冻结、新增零容忍（HB 台账记账）。
9. **质量红线不可砍**（§5）：fmt / clippy `-D warnings` / `cargo test --workspace --locked` / 确定性 L1（DA-06、双跑哈希）/ 依赖方向 `cargo tree` 门禁 / `#![forbid(unsafe_code)]` + 新代码无生产 `unwrap/expect/panic` / 接入主循环无非 demo 拼接（D40）/ 独立审校（含架构分层小节 + 可玩闭环贡献）/ 截图与带状态戳证据 / 内容校验与 artqa / 许可合规 / 巡检 P0=0 才可进里程碑 / 性能稳定红线。
10. **每 wave 冷启动试玩 10 问**（§6）：新鲜上下文子进程、不读源码/任务书、10 分钟任务 + 10 问评分卡 + 第一困惑 Top3；≥7/10 且无阻断级困惑 = 过；5–6 = 有条件过；≤4 或阻断 = 不过（不加新功能，先修再试）。
11. **决策闸**（§7）：到点三步——MUST 过→交付+余项入 backlog；未过→按预写降级阶梯降级（标 `[MVP-DEGRADED]`/`FAKE:` 并建恢复条目）；仍失败或第 2 次失败→停、标 `BLOCKED(rabbit-hole)`、5 行复盘。**延长时间只可由主进程书面批准**，且必须写明占用下一 wave 哪项槽位；**任何情况下不许以降质量换时间**。
12. **角色一页表**（§8）+ **复盘模板**（§9）：主进程只做投注/裁决/确认；Shaping、Builder、Reviewer、Merge runner、State steward、巡检线、Cold Playtester 各司其职；每 Iter 结束按 §9 填复盘。

---

## 1. 节拍（Wave / Iteration）

### 1.1 三层节拍定义

| 层 | 定义 | 长度/时间盒（默认，可调并记录） | 产出 | 出处 |
|---|---|---|---|---|
| **任务 Task** | 1 个 worktree + 1 个子进程会话（1 任务 = 1 问题/1 可合并薄片） | **Appetite S** = ≤1 会话；**M** = ≤2 会话（允许 1 次自修正）；**L/XL 不允许直接派发**，必须由 Shaping 切成 ≥2 个可独立合并/验收的 S/M 薄片（如 V0-10 → 10a 地形 / 10b 实体 sprite / 10c 相机拾取） | 分支 + ≤1 页报告（玩家可见增量、证据、`DEBT:`、相关 V0-P） | S46 Ch.3/Ch.6；AM-02；§4.9 |
| **波次 Wave** | 主进程的"下注"单位：每 wave 开头只下 **1–3 个 wave 目标句**；一次合并列车 + 每合并自动门禁 + wave 末 1 次冷启动试玩/演示 | **1–2 个工作日**（或按主进程会话节拍压缩；先试跑 2–3 wave 再按 Retro 定死，Q-AM-01）；`T+1.5` 冻结、`T+2` 验收；wave 末留 **10–20% cooldown**（只修 P0/P1 尾巴、清 backlog/债务台账、写下一 wave 任务书，不排新功能） | wave `plan.md`（目标句、任务书列表、WIP 表）、合并记录、门禁 JSON、试玩评分卡、**Wave Facts 1 页**、可选 tag `wave-v0-<N>` | S46/S47；AM-03；§6.2 |
| **迭代 Iter** | 项目既定节拍：**Iter-0…Iter-5**（`MVP_SCOPE_TRIAGE.md` §4；`queue.md`「迭代节拍」）；每迭代 = 若干 wave | Iter-0 预备 0.5 迭代；Iter-1…Iter-5 各 1–2 wave | **1 个可运行可玩 build 增量** + 出口 DoD 证据 + 迭代末 playtest/FHE 检查 + **复盘（§9）** | `MVP_SCOPE_TRIAGE.md` §4/§4.1；D43 |
| **里程碑闸 Gate** | **M9 = V0 可玩垂直切片**（= G1+G2+G3 全过 + `V0_PLAYABLE_SLICE.md` §7.1 出口 11 条）；**M10 = V1 内容/打磨**（V1a 可玩深度 → V1b 宽度润色） | 里程碑前必做 Deep 巡检（U39）；未关闭 P0 / 阻塞可玩 P1 不得进入下一里程碑 | tag `m9-v0-playable` / `m10-v1-playable` + 双仓推送（D35）+ 回填 | `V0_PLAYABLE_SLICE.md` §7；S38/S43；D43 |

### 1.2 Wave 时间线模板（半日粒度，可按实际压缩）

| 时刻 | 事件 | 主进程动作 | 产出 |
|---|---|---|---|
| `T-0`（上一 wave 末 / cooldown） | **Shaping + 投注** | 选 1–3 个 wave 目标句；签 MVP 化任务书（附录 A）；确认本 wave 砍单顺序与红线；按 WIP 限派发 | `wave-N/plan.md`（目标句、任务书清单、WIP 表、砍单顺序确认） |
| `T+0` | **派发** | 先派"最不确定/风险最高"的薄片（V0-02 `SimSession` 接口、V0-10 渲染绑定等）；合并列车先清历史分支/解热点冲突 | 任务书 → 子进程；队列快照 |
| `T+0 ~ T+1.5` | **实现 ↔ 审校 ↔ 修复** | 只看 P0/P1 与关键路径摘要；合并列车滚动合入（1 列、每列 ≤5 PR、合一个验一个）；每合并跑 `verify_v0_lite` / `verify_v0 --fast`（§6.4）；每日（或每 12h）一次自动可玩门禁 | 合并记录、门禁 JSON、审校报告 |
| `T+1.5`（**冻结**） | **冻结派发** | 不再派新实现任务；剩余槽位转审校/修复/试玩；未完成分支 rebase 到下一 wave 或砍 | WIP 清点 |
| `T+2`（**验收**） | **合并列车收口 + 冷启动试玩 + 演示 + 砍单** | 看 10 问评分卡 + V0-P 进度 + 红线状态 + 债务台账；决定砍单/延期（延期须显式书面批准）；主持 15 分钟演示日（只看四样：`v0_slice` 指标 JSON、截图 diff、试玩评分卡、V0-P 进度表） | `Wave Facts` 1 页；V0-P 新状态；tag；双仓推送；砍单/延期记录 |
| `T+2 下半` | **cooldown** | 修 P0/P1 尾巴；对 backlog Top 10 做三选一（fix-now / defer / drop）；写下一 wave 任务书 | 下一 wave `plan.md`；backlog/债务台账更新 |
| Retro（一句话） | "本 wave 哪条规则帮了忙 / 哪条害了事" | 更新本协议（PWP 版本号 +1，记入 §变更记录 与 `iteration-log.md`） | 1–3 行记入 `synthesis/blueprint/iteration-log.md`（或主进程指定的 iteration log 文件） |

**"每轮必须有可玩 build"的落地**：wave 结束时的 tag（如 `wave-v0-03`）必须指向一个通过 `verify_v0_lite` 且**从 tag 可复现**的 main 提交；`Wave Facts` 必须贴该 tag 的 `v0_slice` `metrics.json` 摘要与 ≥1 张新截图。**M9 之前不允许出现"只合了内核没有可见变化"或"只合了 UI 没有真实数据"的 wave 而无显式理由**（理由须写入 Wave Facts 并经主进程确认）。

### 1.3 每 wave 必须产出的「可玩 build 增量与证据」

**Wave DoD（最低，全部满足才算一个合格 wave）**：

1. `cargo build --release -p wb_app --features bevy_view`（或当前给定构建命令）成功；main 永远是绿的、可启动的；
2. `wb_app` 可启动进入世界并保持运行 10 分钟（`--soak` 或脚本路径）+ 时间流动；Iter-0 例外：允许"可编译 `GameSession` 契约 + content `errors=0` + CI 绿 + `verify_v0 --fast` 可跑"作为该 wave 增量（`MVP_SCOPE_TRIAGE.md` Iter-0 出口 DoD），但 Iter-1 起必须回到可玩 build；
3. 上一 wave 已有的 V0-P 不回归（自动截图 diff + `v0_slice` 断言）；
4. 至少 1 个 V0-P 条目由 FAIL→PASS 或 PARTIAL→PASS，或关键路径任务合入且回答了"对可玩闭环贡献了哪一步"（D40）；
5. **证据入仓**（缺一不可）：
   - **截图**：≥2 张新/更新截图入 `game/tests/screenshots/v0/`（或 `docs/evidence/screens/`，按 V0-16 脚本产物路径），文件名带状态戳/版本；
   - **JSON 指标**：`wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --out out/v0 --json`（或当阶段等价场景，Iter-0 为 `verify_v0 --fast`）退出码 0 + `metrics.json`（`step_ms` P50/P95、`speed_achieved`、`pop`、`events` 数、RSS 若可，与上一 wave 对比）；
   - **确定性**：双跑 `world_hash`/`state_hash` 一致；涉及存档的 wave 附 `save@120 → load → 续跑 120 tick` 与连续跑 `world_hash` 一致（DA-06）；
   - **截图冒烟**：`wb_app --screenshot-script v0_smoke`（主菜单 → 新世界 → 等待 → 施放一次点燃 → 截图 → 退出）产出 ≥2 张截图且无 panic（Iter-1 起）；
6. **Wave Facts 1 页**（附录 B）+ V0-P 进度表更新 + 砍单/延期决策记录 + Retro 一句话；
7. tag（可选 `wave-v0-<N>`）+ 双仓推送记录（D35：文档仓 `new-worldbox-blue` main / 游戏仓 `new-worldbox-game` main）。

**每 wave 收尾清单（印在 Wave Facts 顶部）**：

- [ ] 合并列车清空；main 绿；tag 已打并推送双仓（D35）；
- [ ] `verify_v0_lite` / `verify_v0`（当阶段）全绿（含双跑哈希、save@load 续跑、截图冒烟）；
- [ ] 冷启动试玩完成，评分卡入 `synthesis/qa/playtest-wave-N.md`（Iter-1 起每 wave；Iter-0 可 5 问简版或豁免并记录）；
- [ ] V0-P 进度表更新（PASS/PARTIAL/FAIL 计数，由 Steward 维护）；
- [ ] P0=0；P1 全关或已书面接受（列清单）；本 wave 新增 P2 已入 backlog（带 fix-cost/stage_due）；
- [ ] 技术债 / 性能差距 / 证据台账（`HARDENING_BACKLOG.md` HB-xxx、`PERF_BUDGET.md` 差距项、`evidence-ledger.md`）已更新；
- [ ] 砍单/延期决策已记录（砍了什么、为什么、下次何时重评）；
- [ ] Wave Facts 1 页 + Retro 一句话（协议修订号）；
- [ ] 下一 wave 目标句（≤3 条）+ 任务书（≤WIP 限）+ 砍单顺序确认。

### 1.4 进度度量口径（"working software is the primary measure of progress"，S49）

**唯一进度口径 = 主分支上可玩 build 的玩家可见进展**，不是合并数、报告数、字数、模块数（D40/D42；AM-09/AM-29）：

| 指标 | 来源 | 说明 |
|---|---|---|
| V0-P PASS / PARTIAL / FAIL 计数 | `V0_PLAYABLE_SLICE.md` §1.2 判定清单；Steward 维护 | 每 wave/迭代更新；M9 出口要求全 PASS |
| `verify_v0` / `verify_v0_lite` 结果 | 自动门禁 JSON（§6.4） | 绿/红 + 指标数值（带状态戳） |
| 冷启动试玩 10 问得分（X/10）+ 阻断级困惑 | `synthesis/qa/playtest-wave-N.md`（§6） | 每 wave 末；M9 体验门要求 ≥7/10 且无阻断 |
| 连续可玩分钟数 | `--soak` / 试玩记录 | V0-P14 要求 10 分钟不崩不卡不泄漏 |
| FHE-T 通过数（V0 子集） | `FHE_ONBOARDING_SPEC.md` §4；D43 口径 | 核心：FHE-T01…T09/13/16（按 D43 裁决子集） |
| 技术债/新增 P2 数 | `HARDENING_BACKLOG.md`（HB-xxx） | 记账可增，但须显式、不得隐性遗留 |

**反例（不得作为进度）**：合并了 N 个分支、写了 M 万字、模块/原型数量、单测数本身（单测数是质量证据而非可玩进度）、"作者自己点了一遍没崩"（须由冷启动试玩 10 问替代）。

---

## 2. Walking Skeleton 优先原则（V0 最短端到端闭环 = 现存 V0-P01…P18 映射）

### 2.1 原则

- **先通细线，再加厚**（S38：`Get it working → Get it working right → Polish it`；AM-17）：在把 V0-11（7 屏 UI 框架）与 V0-12（完整 HUD/面板）做厚之前，先用最薄的方式把 `wb_app ↔ GameSession ↔ wb_sim ↔ wb_save ↔ wb_world` 全链路通电，让 D40"非拼接"从第一天就可验证。
- **V0 三子闸门**（对应 Iter 与 G1/G2/G3，调研 §4.1/§6.4；M9 = 三闸全过 + 出口 11 条）：

| 子闸门 | 含义 | 对应 Iter | 出口证据（最低） |
|---|---|---|---|
| **G1 能跑**（walking skeleton） | 一条最薄的端到端可玩细线通电：启动→世界（最小尺寸）→时间流动→1 个神力→点选个体→单槽存读档→双跑哈希一致 | Iter-0 末 / Iter-1 前段（`V0-00b` 提案） | `wb_app --walking-skeleton --frames 600` 退出 0；`wb_headless scenario v0_slice --ticks 240` 退出 0；双跑 hash 一致；≥1 张截图 |
| **G2 跑对**（真实数据/非拼接/确定性） | 真实 1024² 生成与内容包、真实 `SimView` 渲染、真实神力/生物/编年史、真实存档往返（DA-06）、无非 demo 数据 | Iter-1 → Iter-3 | V0-P01…P12（A 级）PASS；`v0_slice` 四类产物；DA-06 逐字节一致；独立审校"不是 demo 拼接" |
| **G3 成品**（打磨/试玩/性能/截图矩阵） | 真实像素美术 A1-lite、反馈/粒子/toast、artqa、≥8 张截图基线、soak/性能、冷启动试玩 10 问过门、技术债量化表 | Iter-4 → Iter-5 | V0-P13…P18 PASS；FHE-T 子集；artqa 0 hard fail；试玩 ≥7/10；性能红线达标或登记差距 |

- **垂直切片"成品质量"只覆盖窄样本**（S38：`Representative of Final Quality`；AM-20；V0-B）：V0-13 拆 **13A 切片样本包（M 级，100% 成品线）**＝ 1 个群系族 8–12 类瓦片 + 过渡、人形 3 动画（idle/walk/work）、2–3 动物、5 神力图标、UI 九宫格 + 字体；**13B 其余瓦片/图标/物种** 用"可辨识的简化版"临时顶住（**不是**彩色方块/占位色块），M10 补齐。`[建议，待主进程/美术审校确认]`

### 2.2 Walking Skeleton 最小范围（`V0-00b` 提案；调研 §4.2，`[建议]` 待主进程追认/并入）

| 项 | 最小范围 |
|---|---|
| 启动 | `wb_app --auto-start --walking-skeleton`：跳过主菜单，256²（或 512²）seed 3271 生成 → 用 `SimView` 以纯色/最简单 tile 贴图渲染 → 每 100 ms 推进 1 tick → 屏幕一角打印 tick/年份/人口（调试文字层即可，允许无 `bevy_ui`） |
| 神力 | 仅 1 个：点击/按键在鼠标格 `set_fire`（走 `CommandKind::Power` → `PowerService` → `EditState` → 事件）→ 火焰色块 + toast/日志一行 |
| 个体 | 仅 1 类：预置 20 个"人"（可不动或极简随机游走）——只为验证视图/拾取/观察器数据通路（点选后屏幕打印 `EntityExtView` 字段） |
| 持久化 | 单槽：F5 存 → 重启 → F9 读回 → 再跑 100 tick 哈希与前次一致（`wb_headless` 断言，app 侧打印哈希） |
| 验收命令 | `cargo run -p wb_app --features bevy_view -- --walking-skeleton --frames 600` 退出 0；`wb_headless scenario v0_slice --ticks 240` 退出 0；双跑 hash 一致；截图 1 张 |
| 拆片（可 3 并行） | ① `wb_app` 最小视图绑定（依赖 V0-02 `SimView` 可先 mock）；② `PowerService` 单神力垂直实现（点燃薄片）；③ `wb_save` 单槽往返（先对现有 `TestEntity` 跑） |
| 临时替换点纪律 | 调试文字层、纯色贴图必须写成 `FAKE:` 注释 + P2 替换条目（HB 台账），并在 **G2/G3 前被真实现替换，禁止进 M9 出口** |
| 关键路径位置 | 建议 `V0-01 → V0-02 → V0-00b → V0-05 → V0-07(点燃→降雨→…) → V0-03 → V0-06 → V0-08 → V0-10 → V0-12(最小 HUD) → V0-11(其余屏幕) → V0-17 → V0-13A(样本包) → V0-14 → V0-16 → V0-18`；`V0-00b` 可并入 Iter-0 末尾或 Iter-1 前半（S 级、1 任务/2 子进程） |

### 2.3 V0-P01…P18 与 Iter / Walking Skeleton 映射（本地既有清单，不改编号）

> 来源：`V0_PLAYABLE_SLICE.md` §1.2 / §4.2 / §4.3；Iter 落点来自 `MVP_SCOPE_TRIAGE.md` §4 与 `queue.md`「迭代节拍」。**A/B 分级为调研 V0-C `[建议]`**（主进程尚未明示追认；现行出口仍以 V0-P 全部 PASS 为 M9 口径）。

| V0-P | 玩家可见判定（简） | 建议级别（V0-C） | Iter 落点 | walking skeleton 最小对应（`V0-00b`） |
|---|---|---|---|---|
| P01 | 启动→主菜单（继续/新世界/读取/设置/退出）≤3 s、中文正常 | A | Iter-1 | 跳过主菜单（调试直启）→ G2/G3 替换为真主菜单 |
| P02 | 新世界页（种子 3271/1024²/默认参数）+ 生成进度 | A | Iter-1 | 固定 seed 3271 直启 → G2/G3 替换 |
| P03 | 首屏真实像素世界（≥8 类生境、植被、生物精灵、火种聚落） | A | Iter-1 | 256²/512² 纯色 tile + 20 人 → G2 换真地形/内容 → G3 真美术 |
| P04 | 时间流动：年/季/日/时段、1×/2×/5×/10×、暂停、逐步、HUD 实测倍率 | A | Iter-2 | 固定 1× + 屏幕角落调试文字 tick → G2/G3 替换 |
| P05 | 昼夜四时段色偏 + 至少「雨」视觉并影响湿度/火 | B | Iter-2（最小）/ Iter-4（完整） | —（G2 起） |
| P06 | 生物行为 ≥3 类（移动/觅食/躲捕/出生死亡） | A | Iter-2 | 20 人可不动 → G2 起真行为（V0-06） |
| P07 | 观察器：点选个体显示姓名/性别/年龄/动作/原因/目标/需求/健康/位置 | A | Iter-2 | 点选打印 `EntityExtView` 字段（调试文字层）→ G2/G3 真面板 |
| P08 | 神力 5 项 + 预览圈 + 回执 toast + 可见后果 + 非法落点拒绝并说明原因 | A | Iter-2 | 仅「点燃」1 项 + 色块 + 日志一行 → G2 5 项 + 真预览/回执 |
| P09 | 编年史/事件面板（出生/死亡/神力/天气/世界创建）+ toast + 可点定位 | A（"可点定位"为 B） | Iter-2（最小）/ Iter-3（定位） | —（G2 起） |
| P10 | 手动保存 + 自动存档 + 元数据 | A | Iter-3 | 单槽 F5 → G2 真段编码/元数据 |
| P11 | 读档/继续回到同一 tick；续跑 200 tick 与不中断 `world_hash` 一致（DA-06） | A | Iter-3 | 单槽 F9 + 再跑 100 tick 哈希一致 → G2 扩到 200–400 tick |
| P12 | 存读档后人物/地形改动/冷却/事件都在 | A | Iter-3 | 仅人 + 火格 → G2 全量 |
| P13 | 相机：平移/连续缩放锚点保持/近中远 | B（远景档） | Iter-2/Iter-4 | —（G2） |
| P14 | 连续游玩 10 分钟不崩不卡不泄漏 | A | Iter-4 | —（G3 soak） |
| P15 | 性能红线：1× ≥60 FPS、单步 P95 ≤4 ms@1024²、RSS ≤512 MiB | B（完整矩阵；红线条常开） | Iter-4 | 256²/512² 不作数，仅链路验证 → G3 1024² 实测 |
| P16 | 同 seed + 同命令序列双跑 `world_hash`/截图一致 | A（自动门禁常开） | Iter-1 起常开 | **G1 即要求**双跑 hash 一致 |
| P17 | `wb_headless scenario v0_slice` 退出码 0、四类产物齐全 | A（自动门禁常开） | Iter-1 起常开 | **G1 即要求** `--ticks 240` 退出 0 |
| P18 | 截图矩阵子集 ≥8 张入仓并过容差 | B（完整矩阵） | Iter-4 | G1 要求 ≥1 张；G3 ≥8 张 |

> **A 级（首次可玩评审，建议 12 条）**：P01/02/03/04/06/07/08/10/11/12/14 + P16/17 自动门禁常开；**B 级（M9 出口前补齐）**：P05、P09 的"可点定位"、P13 远景档、P15/P18 完整矩阵。首次可玩评审在 A 级全绿、P15/P16/P17 达标时即可进行（对应 G2 末）。`A/B 分级待主进程确认后回填 V0_PLAYABLE_SLICE.md；未确认前，Iter/出口仍按 V0-P 全列口径汇报。`

### 2.4 新系统/新功能准入三问（S08；AM-13）+ 两把刀

1. **Player Model**：它能在玩家脑内形成可读的因果/故事吗？"Game Model 里没进玩家脑内的东西一文不值"——凡在屏幕上不可见、在观察器/事件流里读不到的系统，V0 一律按"不存在"处理。
2. **最小表示（minimum representation）**：它是讲故事所需的最小表示吗？（"lean on the simple side"）——食物分几类、物种几类、神力几项，先取支持当前故事的最小档。
3. **Option 0（不做）**：不做会怎样？答不上来 → 入 V1/V2 backlog，不占 V0 槽位。
4. **一句话体验（PX → Core → Features → Systems，S38；AM-18）**：任务书第一行写"玩家可见增量/一句话体验"；没有它不许开工。
5. **Ship-necessary razor（S10；AM-11）**：每个 V0-P 条目过一遍"没有它 V0 还能不能叫可玩？"——不能的才是 Must；答"不是"的降为 B 级/Should。

---

## 3. 任务分级与预先提交的砍单顺序

### 3.1 任务/缺陷分级 P0–P3（与 `queue.md` D42、`ARCH_HEALTH_PATROL.md` §7 一致）

| 级别 | 定义（判据） | 本项目示例 | 处置 | 时限 | 阻塞合并？ |
|---|---|---|---|---|---|
| **P0 阻塞可玩** | 让可玩 build/核心门禁变红，或破坏不可砍红线：编译/测试红；main 不可玩；崩溃/存档损坏；确定性 L1 哈希破；D40 拼接（假数据进发布路径）；安全/数据丢失；性能红线大幅击穿（如 1× 掉到 <30 FPS@1024²） | `i6-content` 41 生物解析失败/12 配方整文件失败；`seedshare-v2` `from_wb2` panic；生产 `unwrap/expect`（红线）；`wb_api`/`SimSession` 缺口导致闭环 0/8 步 | **立即修，阻塞合并**；可抢占其他槽位；当 wave 内 | 当 wave 内 | 是 |
| **P1 必须** | 当前里程碑（M9）DoD / 当前 wave 目标句 / V0-P A 级 所必需；或确定性风险、系统性错误、会让玩家卡住的 bug | 关键路径任务缺一个验收断言；观察器字段错；存档某段不往返；`RefuseReason` 文案缺失 | 阻塞本任务/本 wave 合并或 M9 出口；本 wave 修完或显式降级 | 本 wave 内 | 是（或主进程书面接受并挂账，不阻塞 M9） |
| **P2 打磨/加固** | 不影响"可玩/正确/确定性/预算"的健壮性、边界用例、代码整洁、文档偏差、性能余量、测试缺口 | 命名、死代码、报告小误差、额外边界、未覆盖 fuzz、注释/文档偏差、可选健壮性（历史单审校常 8–17 条） | **默认入 backlog，不阻塞合并**；仅当同时满足"机械性、零风险、<15 分钟、不碰契约/哈希"才可在合并时顺手修 | 进 backlog；M9 后按 `stage_due` 清理 | 否 |
| **P3 可砍/以后** | nice-to-have、V1+ 内容广度、观感加分项、未验证需求总账条目 | 26 生境全套美术、第 40 个物种、小地图、更多截图、双语、成就 | 不建实现任务；写进 WON'T / cut list；M10 后重评 | 无 | 否 |

**巡检分诊对齐**（`ARCH_HEALTH_PATROL.md` §7）：巡检发现一律分「阻塞可玩（当轮修）/ 非阻塞（入 hardening backlog）」，P0 默认阻塞可玩，P1/P2 由巡检人按上表判定并注明理由；台账 `ARCH_HEALTH_PATROL_LEDGER.md` 带 `triage` 列。

**审校报告格式硬约束**（给 Reviewer；S47；AM-05）：

1. 结论三选一：`PASS / CONDITIONAL PASS（仅因 P0/P1 条件）/ BLOCKED（列 P0）`；
2. **P0/P1 总数 ≤10 条**，每条：文件:行、复现/证据、影响、最小修复、修复成本（trivial/normal/large）；**不得夹带风格偏好**；P2 不得混入 P0/P1 计数；
3. P2 放单独表，每条带 `fix-cost` 与 `建议: fix-now | backlog | won't`；审校者自己也做 scope hammering；
4. 必答两问：**"本分支的代码被主循环哪一处真实消费？"**（贴调用链/测试名）与 **"是否引入假数据/演示分支/第二套真相？"**；另加「架构分层与扩展性检查」小节（D38/§6.2 ARCH）；
5. 只审 1 轮（timebox 1 会话）；修复子进程只做 1 轮（timebox 1 会话）；第 2 次仍 FAIL → 触发断路器（§7.2），主进程裁决换方案/降级切薄/回 shaping，**不做第 3 轮**。

### 3.2 预先提交的砍单顺序（V0 预提交砍单表；S42；AM-23）

> 规则："decide in advance what you will cut when — not if — you run out of time"——预提交砍单把恐慌变成程序。**按序砍，从尾部砍，砍到仍保留「看世界→施放→因果→存读档→继续」闭环为止**。每刀由主进程在 wave 验收时确认并记入 Wave Facts；砍后降级版仍须满足 MUST 的"玩家可见/可验证"；已砍项标注"下次重评点"（下一 Iter 或 M10）。

| 序 | 可砍项（先砍上面的） | 砍后降级为 | 影响 | 对应 Iter/条目 |
|---:|---|---|---|---|
| 1 | V0-P18 截图矩阵多余张数（>8 张）、跨分辨率 | 保留 ≥6 张核心（主菜单/世界近景/神力效果/观察器/编年史/存档） | 验收覆盖变薄 | Iter-4；V0-14/16 |
| 2 | V0-15 音频 Kira 后端 | `NullBackend` + `--audio-null` JSONL + 最小事件映射 | V0 音频静默（接口仍在） | Iter-2；V0-15（Kira 本已归 V1） |
| 3 | V0-12 小地图、编年史"可点定位" | 小地图留空框；编年史纯列表 | 可读性略降，闭环不受影响 | Iter-2/3；V0-12；UI-SCR-07/09 |
| 4 | 天气除「雨」外的表现（雪/雾）、昼夜之外的季节 tint | 仅雨 + 四时段 tint | ③ 略降 | Iter-2/4；V0-P05 |
| 5 | V0-08 祝福神力（第 5 个）、可选陨石 | 保留 4 神力（点燃/降雨/闪电/投放） | ② 仍成立 | Iter-2；V0-07/V0-08 |
| 6 | V0-13 样本包中"次要群系族"瓦片变体、非核心图标 | 保留 ≥8 类可辨瓦片 + 人 + 2 动物 + 5 神力/6 工具/导航图标 | 画面仍过"成品质量"样本线 | Iter-4；V0-13A |
| 7 | 自动存档（保留手动存档） | 手动保存/读取 + 元数据 | ⑤ 仍成立（DA-06 不砍） | Iter-3；V0-03/V0-12 |
| 8 | V0-17 编年史模板文案（故事卡） | 纯文本事件行 | ④ 仍成立 | Iter-2/3；V0-17 |
| 9 | V0-06 动物种类从 8–12 降到 3–4（人 + 1 组捕食链） | 人 + 捕食者 + 猎物 | ③ 仍成立 | Iter-2；V0-06 |
| 10 | V0-09 后台线程/倍率上限 10× | 单线程固定步，倍率上限 5×，如实显示 | 性能压力下降（`speed_achieved` 如实） | Iter-2；V0-09 |

**永不砍（5 条；砍任何一条即违反 D40/U42/D43）**：

| # | 永不砍项 | 依据 |
|---|---|---|
| ① | **单一 `GameSession` 真相与真实渲染绑定**（无 `DemoWorld`/假数据发布路径；禁止 demo 拼接） | D40；V0 判定总则 #1；V0_PLAYABLE_SLICE §7.1 #3 |
| ② | **存读档往返一致 + 确定性双跑**（DA-06 / 确定性 L1 / `world_hash` 一致） | D26；V0-P11/P12/P16；NFR-20 |
| ③ | **性能/稳定红线**（1024² 默认、1× ≥60 FPS、单步 P95 ≤4 ms、RSS ≤512 MiB、10 分钟 soak、存档 ≤8 MiB@1024²） | R0 `C-04`/`GATE-10`；V0_PLAYABLE_SLICE §7.1 #4；D43 |
| ④ | **观察器 + 事件/编年史最小集 + toast/拒绝原因**（可读性工具与模拟同期） | S01/S16；AM-28；V0-P07/P08/P09 |
| ⑤ | **真实像素美术最低线**（非占位色块：64 色板、16 px/格、10 fps 动画、主题 UI、中文字体、artqa 过闸） | D40；V0_PLAYABLE_SLICE §7.1 #6；V0-P18 |

> 与 `MVP_SCOPE_TRIAGE.md` §3.2「可砍/可延后功能决策表」的关系：§3.2 是**范围级**裁决（content-batch2、4096²、联机、Mod UI、LLM、I-05/I-06/I-07/I-08/I-09 等 24 条 CUT/冻结 + V1/V2 大项），由 D43 冻结、**不派任务不占槽位**；§3.2 本表是 **V0 内部降级级联**（已在 V0 计划内的项，超时按序砍小砍薄）。两者叠加：先冻结集 → 再本表 10 刀 → 永不砍 5 条。
> 与 D43 已裁口径的一致性：龙版 `first-accident`/`first-year`/12 神力/`dragon` 已移 M9 收尾→M10 早期；FHE-R07 取 ONB-01…08/11/12 子集；FHE-R14 toast 同屏 3 条；以上无须在砍单表重复。

### 3.3 每 Iter 的可砍项（来自 `MVP_SCOPE_TRIAGE.md` §4.1，与 §3.2 表配合使用）

| Iter | 可砍项（优先从此列起砍） | 不可砍的 Iter 出口（关键） |
|---|---|---|
| Iter-0 | 各分支 P2（i6-content P2×9、i6-wx P2×18、i5-atlas P2×17、i6-baseline 全部） | `wb_api::session` 合入、content `errors=0`、CI 绿、`verify_v0 --fast` 可跑、无新增 V0 阻塞 |
| Iter-1 | 水/树动画帧、远景聚合、LOD 三档细节（先固定 2 档）、≥12 生境中的 4 类变体、图标 hover 状态；小地图/概览（V1） | V0-P01/02/03、`wb_headless gen` 与 `wb_app` 的 `content_hash` 一致、artqa 0 hard fail、3 张截图入仓、FHE-T01/02 |
| Iter-2 | 除 5 项外的其余神力（V1）；13 天气/9 灾害（只留雨/火）；动物种类（8 种够用）；观察器 tabs「关系/经历/所知 vs 事实」先只做首屏七问；音频真实资产（V1） | V0-P04…P09、FHE-T03…T08/10/11/12、`wb_headless scenario v0_slice --ticks 240` 退出 0 |
| Iter-3 | 世界画廊/多槽缩略图/导入导出（V1）；时间轴只读回放（V1）；自动存档多档轮转（保留 1–2 自动槽）；压缩算法优化（先满足 ≤8 MiB） | V0-P10/11/12、FHE-T13/15/16、DA-06 逐字节一致、1 字节损坏→`ChecksumMismatch` 且原档不变 |
| Iter-4 | 季节专属帧、天气 >雨、距离步态、事件帧（V1）；音频资产（V1）；ONB-09/10/11/12（V1/M9 收尾）；六视口全量（V1，V0 只验 1280×720/1440×900/1024×768） | V0-P13…P18、FHE-T01…T09、artqa 0 hard fail、独立美术审校 PASS、soak/性能在预算内或登记差距 |
| Iter-5 | V0b 收尾项（龙版 `first-accident`、`first-year`、12 神力、ONB-09/10/11/12、72 截图矩阵）→ 明确移入 V1 早期（M10 前关闭 V0b） | `V0_PLAYABLE_SLICE` §7.1 出口 11 条全过、FHE-T17 5 人走查排期已定（V0b 前）、状态回填、tag `m9-v0-playable` |

### 3.4 任务书 MVP 化要求

- 每个任务书写清「最小实现先合入」；P2/P3 细节入 backlog，不阻塞 MVP 合入与可玩节拍；允许先合最小实现再迭代增强（`queue.md` D42）。
- 任务书模板见 **附录 A**（含 Appetite、MUST ≤5、WON'T ≥3、Rabbit holes ≥2、降级阶梯、接入点、红线、预置 P2）。
- **禁止无切分的 L/XL 任务书**（AM-02/AM-06）；现有 L–XL 任务（V0-02、V0-10、V0-12、V0-13）必须由 Shaping 切成可独立合并 + 可单独验收的薄片。
- 每个任务必须回答 D40 一问：「这对'新游戏→看到→时间→生物→神力→编年史→存读档→继续'贡献了哪一步？」（`V0_PLAYABLE_SLICE.md` §4.1）。

---

## 4. P2 默认入 backlog 的规则与「非阻塞不阻塞合并」

### 4.1 P2 处置规则

1. **默认入 backlog**：审校/巡检/试玩/作者自报的 P2 一律先入非阻塞台账（`synthesis/blueprint/HARDENING_BACKLOG.md`，HB-xxx 编号；与 `ARCH_HEALTH_PATROL_LEDGER.md` 双向映射），**不阻塞合并**、不写"修复全部 P2"任务书（S47；AM-05；V0-F；`MVP_SCOPE_TRIAGE.md` §5.3）。
2. **顺手修的唯一豁免**：同时满足 ① 机械性 ② 零风险 ③ <15 分钟 ④ 不碰契约/哈希/类型/行为，才可在合并时顺手修（并在审校报告标注 `fix-now (mechanical)`）；其余一律 `backlog` 或 `won't`。
3. **每条 P2 必带字段**：`fix-cost`（trivial/normal/large）、`measured-impact`（线索:行号/数值）、`建议`（fix-now/backlog/won't）、`stage_due`（Iter-N/V0 后 hardening/V1a/V1b/V2）。
4. **P2 的裁决权**：Steward 汇总，主进程每 wave 只看 Top 10 做三选一（`fix-now 并入下一波小任务 / defer 标 stage_due / drop won't`），**不逐条看 P2**（Q-AM-03 建议口径）。`[待主进程确认]`
5. **P2 不得"隐性遗留"**：任何 `[MVP 简化]` / `FAKE:` / `[MVP-DEGRADED]` 必须同时生成 backlog 条目并标 stage_due；Builder 报告末尾必须写一行 `DEBT: 无 | <条目>`，Reviewer 复核。

### 4.2 Backlog 与非阻塞台账（存放约定）

| 台账 | 路径（现行） | 内容 | 维护者 |
|---|---|---|---|
| 非阻塞 hardening backlog | `synthesis/blueprint/HARDENING_BACKLOG.md`（HB-001…HB-111 现行统一台账；`-SUMMARY.md`） | 架构/质量/稳定/测试门禁/文档/性能/内容/美术/音频/V1 功能/资产 等 P2/P3 与 P1-followup 条目（带波次/难度/关联任务） | 汇总：Steward；裁决：主进程 |
| 架构巡检问题台账 | `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-xx / ARCH-YYYYMMDD-nn） | 巡检发现 P0/P1（含 triage 列）；P2 留各线报告清单 | 巡检线 + Steward |
| 性能差距 | `PERF_BUDGET.md` 差距项 / `evidence-ledger.md` | 只登记带日期/机器/命令/状态戳的实测数字 | 实现/巡检 |
| 试玩/砍单/技术债量化 | `synthesis/qa/playtest-wave-N.md`、Wave Facts、`iteration-log.md` | 每 wave/迭代记录 | Cold Playtester / Steward |

> 不新建第二套 `tech_debt.csv`/`backlog.csv`（Q-AM-07 未裁前，统一并入上述现行台账；若主进程决定拆表再迁移）。

### 4.3 "非阻塞不阻塞合并"判定

**合并的必要条件（"够用即合"五条，全满足即合；AM-08/AM-29）**：

1. 任务的 **MUST 验收命令**通过（不是"所有能想到的都做了"）；
2. **进入主循环/被真实消费**（被 `wb_app` / `wb_headless scenario` / 真实 `GameSession` 路径消费；报告写明调用链或测试名）；
3. **无 P0**；**无未处理的 P1**（或主进程书面接受并登记到本 wave 的 P1 清单且不阻塞 M9）；
4. **全量门禁绿**：`fmt` / `clippy -D warnings` / `test --workspace --locked` / deps 白名单 / 内容校验（若碰内容）/ 确定性快测（若涉及写入世界或存档）/ `v0_slice` 冒烟 / 截图脚本不崩；
5. 产出一条**玩家可见/可验证增量**（截图、JSON 指标、事件计数或新 UI 元素之一），并写进 PR/合并记录。

**合并的充分条件（任一触发可暂缓合并）**：P0 未修；与 main 热点冲突且 1 次内无法解决；改动超出任务书范围（scope creep，退回切分）；引入未走 R0 `[CONTRACT-CHANGE]` 的契约变更。

**非阻塞例外（必须写书面接受）**：P1 中不影响 V0 可玩闭环者，主进程可按「是否阻塞 V0 闭环」二分：阻塞→当轮修；不阻塞→登记 backlog + 给定 `WONTFIX/DEFERRED` 期限，允许先合最小实现（D42 时间盒），但**不得把 `[未运行]` 写成通过**（NFR-35）。

### 4.4 存量债冻结、新增零容忍

- **V0 期间不回头清存量 P1/P2**（除阻塞可玩或阻塞合并的）；新代码必须过「无 unsafe、无生产 `unwrap/expect`、无新反向依赖、无新多源类型、`#[allow]` 必带 reason」。
- 存量债入 hardening backlog（如 HB-027 生产 `unwrap/expect` 20 行、类型多源收口、大文件拆分等），V0 关闭后集中 1–2 轮清理（`MVP_SCOPE_TRIAGE.md` §5.2）。
- **"债不过夜"仅限 P0/P1**；P2/P3 只在 wave 末 Top 10 做三选一。

---

## 5. 质量红线（不可砍；D26/U26/D42/D43）

### 5.1 每轮/每合并**必须做**（红线，明细表见 `MVP_SCOPE_TRIAGE.md` §5.1）

| 质量措施 | 频次 | 依据 |
|---|---|---|
| `cargo fmt --all -- --check` | 每 PR/合并 | NFR-03 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 每 PR/合并 | NFR-03 |
| `cargo test --workspace --locked` | 每 PR/合并 | NFR-03/36 |
| `#![forbid(unsafe_code)]` + 新代码无生产 `unwrap/expect/panic` | 每 PR/合并 | NFR-26；存量 20 行入 HB，新增零容忍 |
| 独立审校子进程（含「架构分层与扩展性检查」+ D40「对可玩闭环贡献了什么」） | 每 PR/合并 | D38/D40；§6.2 ARCH |
| 确定性 L1（双跑 `world_hash`/`state_hash`；save@N→load→续跑 DA-06） | 每个碰模拟/存档/渲染/UI 的合并 | NFR-20；GATE-03/05/06；V0-P16/P17 |
| 架构分层/依赖方向（`cargo tree` 门禁：`wb_sim` 不依赖 `wb_save/wb_render/bevy`；`wb_render` 不依赖 `wb_sim/wb_world/wb_save`；`wb_app` 只允许 `wb_sim/wb_save`） | 每 PR/合并 | NFR-05/06；arch-layering P0-1 |
| 防 panic / 健壮性（损坏档拒载、输入边界、fuzz 回归） | 每 PR/合并（触碰对应模块） | NFR-33；patrol-D P0 |
| 截图/证据（每个可玩增量 ≥1 张截图或 JSON 指标入仓，带状态戳） | 每迭代/每 wave | NFR-35；V0-P18 |
| 接入主循环验证（`verify_v0` 子集 / `wb_headless scenario` 退出码 0；禁 `DemoWorld`/假数据进发布路径） | 每迭代末 / 每合并 | D42 DoD；D40 |
| 状态回填（`impl_tasks.csv`、`iteration-log.md`、INBOX、Wave Facts） | 每合并/迭代 | NFR-09；§8.3 |
| 内容校验（`wb_data validate` 0 error；`artqa` 自动闸；`palette_lint`） | 每碰内容/资产合并 | F-123；ART-T01…T26 |
| 许可/AI 合规（原创/OFL/CC0；CREDITS/SOURCES；AI 登记） | 每引入资产 | NFR-30；ART-20/21 |
| 架构/健康度巡检（Quick 每次合并后；Standard 每 3–5 轮；Deep 里程碑前；`ARCH_HEALTH_PATROL.md`） | 按制度 | D39；未关闭 P0（及判为阻塞可玩的 P1）不得进入下一里程碑 |
| 性能/稳定红线（1024² 1× ≥60 FPS、单步 P95 ≤4 ms、RSS ≤512 MiB、10 分钟 soak、存档 ≤8 MiB@1024²） | 每迭代末实测；击穿即 P0/P1 | R0 `C-04`/`GATE-10/11`；V0_PLAYABLE_SLICE §7.1 #4 |

### 5.2 红线执行说明

- **红线不因时间盒/砍单降级**：只能"登记差距并走主进程裁决"（V0_PLAYABLE_SLICE §7.1 #4："不达标时走降级并登记差距，不静默"），不得把不达标写成通过（NFR-35）。
- **红线与范围分离**：砍单表只有"范围"列；任何"为了按时把测试/审校/确定性/分层/unsafe 跳过"的提议直接按 P0 拒绝。
- **既有红线不改口径**：性能数字唯一来源 13 §1.3 / R0 `C-04`（不造第二套数字，C-16）。

---

## 6. 每 wave 冷启动试玩 10 问（世界模拟适配版）

### 6.1 规则（Cold Playtester）

- **谁**：新鲜上下文的子进程（1–2 个，wave 末），**不参与实现/审校**；与真人 5 人走查（FHE-T17，M9 前 3 人内测 / V0b 前 5 人走查，G-8）**并存不替代**：子进程冷启动试玩是每 wave 工程门，真人走查是里程碑验收门。
- **只拿**：构建产物/启动命令、`README_QUICKSTART`（≤10 行：怎么开窗口/怎么新世界/怎么点神力/怎么存档）、`--screenshot` 输出目录、本评分卡。**禁止**读源码/任务书/审校报告/INBOX（可读用户可见的快捷键提示）；其他子进程不得在试玩时提示。
- **多久**：30–45 分钟/次（含 10 分钟任务 + 填卡）；Iter-1 起每 wave 末 1 次；cooldown wave 可只做 5 问简版（Q1/Q2/Q4/Q6/Q10）；Iter-0 可豁免并记录（无真实可玩 build 时不伪造试玩）。
- **产出**：`synthesis/qa/playtest-wave-N.md` 1 页（评分卡 + 截图清单 + 第一困惑 Top3 + 阻断级问题）；主进程只看 1 页摘要 + 阻断级问题。
- **不是 QA 替代**：功能正确性仍靠单测/场景断言/`verify_v0`；试玩只看"可玩性/可理解性/第一印象/劝退点"（S41；AM-15）。

### 6.2 10 问（每项 yes / partial / no + 一句理由；来自调研 §3.1，并映射 FHE-T / ONB / V0-P / PLY）

| # | 问题（玩家视角） | 对应验收/依据 | 判定提示 |
|---:|---|---|---|
| **Q1** | 从启动到进入世界并看到时间流动，是否 **≤3 步、≤60 秒、无死路、无英文乱码/裸 key**？ | FHE-T01/T02；ONB-T17；V0-P01/02；PLY-02 | 记录启动→可交互、确认新世界→首帧耗时（PB-01/02/03） |
| **Q2** | 不看任何文档，玩家 **2 分钟内**能否找到并成功施放 **≥1 个神力**，并在 **1 tick / ≤125 ms** 内看到或读到明确后果（预览圈→回执 toast→世界变化/粒子）？ | FHE-T04/T05/T07；ONB-T01/T22；V0-P08；PLY-02（口径 A：3 次点击） | "3 次点击" = 底栏「投放/神力」→ 选目标 → 点/拖地图；记录首次反馈延迟 |
| **Q3** | **不操作 60 秒**（或 600 tick），世界是否仍在变化（生物做事、火/水/雨/生态在动），且**不是随机噪声/停滞**？ | FHE-T03/T06；V0-P06；PLY-03 | 写下你看到的 3 条变化 |
| **Q4** | 点开任意一个个体（**≤2 次点击**），能否读到 **姓名/性别/年龄/动作/原因/目标/需求/健康/位置**，并说出"它为什么在做这件事"？ | FHE-T11；V0-P07；ONB-02/03；PLY-03 | 点 3 个个体抄下六项字段（首屏七问） |
| **Q5** | 发生一次 **死亡/火灾/捕食/天气** 后，能否在事件/编年史里找到对应条目并点回现场（≤3 次点击），且**无裸 key**？ | FHE-T08；V0-P09；ONB-11；FHE-R06（600 tick 游戏时间口径） | 对照现场与条目（地点/人物/tick） |
| **Q6** | **存档→退出→重开→读档→续跑**：是否回到同一 tick 且人物/地形改动/冷却/事件都在；续跑 200 tick 与不中断 `world_hash` 一致（DA-06）？ | FHE-T16；V0-P10/11/12；DA-06；ONB-T18 | 记下读档后你注意到的差异；1 字节损坏→`ChecksumMismatch` 且原档不变 |
| **Q7** | **非法操作**（点海/冷却中/无目标）是否被拒并给出**人类可读原因**、红色预览、不扣冷却、不改 `world_hash`？是否出现过一次"意料之外但说得通"的**第一次意外**？ | FHE-T07；FHE-R09；FHE-R13；ONB-T15/16；V0-P08 | 做 3 次非法尝试；记录"最意外的时刻"是否可追溯原因 |
| **Q8** | 连续 **10 分钟混合操作**（神力、缩放、面板、`Ctrl+Z` 撤销、存读档）是否**不崩、不卡死、无内存持续增长**；1× ≥60 FPS、单步 P95 ≤4 ms@1024²、RSS ≤512 MiB？ | FHE-T09/T12；V0-P14/P15；V0-18 | 写"最想关掉的时刻"；对照 `--soak` / `metrics.json` |
| **Q9** | 同一 seed + 同命令序列**双跑**，`world_hash` 与截图是否一致？UI/音频不改变 `world_hash`？ | V0-P16；AUD-T10 子集；NFR-20 | 由 `verify_v0` 证据核对；玩家侧看两次开局的同一 tick 画面是否一致 |
| **Q10** | 换一个种子开新局玩 2 分钟，是否出现过 **≥1 个"我没预料到但说得通"** 的现象（涌现故事的小苗）？并且：**愿不愿意再玩 10 分钟**？ | V1-P01 提前版（M9 末做一次）；FHE-S5；PLY-30 | 记"Top1 惊喜"与"最想再玩一次的时刻"；Y/N + 一句理由 |

> 与 `FHE_ONBOARDING_SPEC.md` §1.4 口径 A/B 的关系：Q2 采用 V0 单一口径 A（3 次点击投放/降雨 = `ONB-T01/T22`）；口径 B（`FHE-R06` 三操作组）标 `[V1]`（D43；`GAME_DEV_REQUIREMENTS.md` §0.0/PLY-02）。

### 6.3 试玩任务脚本（10 步，逐条 ✅/❌/⚠ 并截图；调研 §6.9 适配）

1. 启动 `wb_app` → 看到主菜单（计时 ≤3 s）；点"新世界"→ seed 3271、1024² → 开始；记录生成耗时；进入世界截图（近/中/远各 1）。
2. 不做任何操作，观察 60 秒：世界是否在变？你看到了什么？写 3 条。
3. 找到至少 2 个神力：对草地施放"点燃"，再对火施放"降雨"；截图"施放前/中/后"；记录你是否第一时间知道"生效了/被拒绝了及原因"。
4. 放 1 次"闪电"打在一只动物/人附近；放 1 次"投放人"；观察 30 秒并截图。
5. 点任意 3 个个体：抄下观察器里的 姓名/动作/原因/目标/健康；判断"它为什么在做这件事"是否读得懂。
6. 等（或加速）直到发生一次死亡/捕食/火灾：能否在事件/编年史里找到？与现场是否对应？
7. 存档 → 退出 → 重开 → 读档：世界是否恢复？你注意到什么差异？
8. 换一个种子再开一局，玩 2 分钟：有没有出现"意料之外但说得通"的事？记录下来。
9. 连续操作到 10 分钟：是否崩溃/卡顿/黑屏/中文乱码/按钮无反应？写"最想关掉的时刻"。
10. 回答 10 问（§6.2），每项 yes/partial/no + 一句理由；"愿不愿意再玩 10 分钟"（Y/N）；"第一困惑 Top3"。

### 6.4 评分卡与判定

**输出评分卡（1 页）**：10 问得分（X/10）、⏱ 启动/生成耗时、阻断级问题（无/有+复现）、Top3 困惑、Top1 惊喜、最想再玩/最想关掉的时刻、截图清单、结论（可玩/勉强/不可玩）。

| 结果 | 判定 | 主进程动作 |
|---|---|---|
| **≥7/10 且无阻断级困惑** | **过** | 下一 wave 可继续按计划推进；失败项进 P1/P2 |
| **5–6/10** | **有条件过** | 问题进 P1/P2；下一 wave 目标句需含 ≥1 条针对性修复 |
| **≤4/10 或出现阻断级困惑** | **不过**（wave 目标未达成） | 下一 wave **不加新功能**：停新功能派发，转修 P0/P1；主进程调整下一 wave 目标句；必要时启动砍单 |

### 6.5 自动可玩门禁（与冷启动试玩互补；每合并/每 wave 末）

| 层 | 何时 | 内容（命令名以 game 仓现行脚本为准） |
|---|---|---|
| `verify_v0 --fast` | Iter-0；合并列车每合并快筛 | `fmt --check` + `clippy -D warnings` + `test --workspace --locked` 快筛 + `cargo tree`/deps 门禁（+ 空 scenario） |
| `verify_v0_lite`（≤3 分钟） | Iter-1 起每合并 / 每 wave 末 | ① fmt/clippy/test 快筛；② `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --out out/v0` 退出 0、四类产物齐全、双跑 `world_hash`/`state_hash` 一致；③ save@120 → load → 续跑 120 tick 与连续跑 `world_hash` 一致（DA-06）；④ `wb_app --screenshot-script v0_smoke`（主菜单→新世界→等待→点燃→截图→退出）≥2 张截图无 panic；⑤ `metrics.json`（`step_ms` P50/P95、`speed_achieved`、`pop`、`events` 数、RSS）对比上一 wave，任何红线变红 → 合并列车停，P0 修复优先 |
| `verify_v0`（全量） | Iter-4 起每 wave；M9 出口 | `M9` 出口 11 条对应脚本：scenario + 双跑 + DA-06 + 截图基线比对 + soak + 汇总 JSON/HTML |

### 6.6 M9 体验门（加在 M9 出口；调研 V0-H，`[建议]` 待主进程确认）

- **冷启动试玩 2–3 人（子进程）**：10 问 ≥7 yes、10 分钟任务无阻断级困惑、"愿再玩 10 分钟"≥2/3；
- **技术债量化表**（附录 C/§7.5）：mock 残留数、`FAKE:` 标记数、缺测模块、性能差距、已知 P2 数——主进程确认"M10 能吸收"即可过闸，**不要求清零**；
- **真人走查**（D43）：M9 前 3 人内测、V0b 前 5 人 FHE 走查（G-8），与子进程试玩并存。

---

## 7. 决策闸（继续 / 砍范围 / 延长时间，不许降低质量）

### 7.1 三道闸

| 闸 | 时点 | 判定依据 | 不过怎么办 |
|---|---|---|---|
| **Wave 闸** | `T+2`（验收） | Wave DoD（§1.3）+ 冷启动试玩 10 问 + 红线状态 | 到点三步（§7.2）；不加新功能直到修好/砍清 |
| **Iter 闸** | 每 Iter 末 | 该 Iter 出口 DoD（`MVP_SCOPE_TRIAGE.md` §4.1 / `queue.md`） | 复盘（§9）→ 调整下一 Iter 目标句与砍单；不允许"口头延期" |
| **里程碑闸** | M9 / M10 前 | M9 出口 11 条（`V0_PLAYABLE_SLICE.md` §7.1）+ U39 Deep 巡检 P0=0、阻塞可玩 P1 全关 + M9 体验门 | 推迟里程碑或主进程显式裁决豁免并记录（`ARCH_HEALTH_PATROL.md` §3 第 6 条） |

### 7.2 时间盒到点三步走（断路器）

1. **检查核心**：MUST 验收命令是否已经通过？通过 → **立刻交付审校/合并**，未完成项写成 P2 backlog（`build-the-toy-first` 的合法结局）。
2. **未通过 → 按任务书预写的「降级阶梯」降级**（每张任务书必须写；如：多人/多物种→单人/单物种；真实寻路→直线+碰撞；UI 面板→调试文字层/headless JSON；全量数据→内置最小表；2048²→1024²；动画→静态帧；多槽存档→单槽）。降级版必须仍满足 MUST 的"玩家可见/可验证"，且标 `FAKE:`/`[MVP-DEGRADED]` 并生成 P2 替换条目（HB 台账）。
3. **降级后仍失败，或同一任务第 2 次失败** → **立即停止**，标 `BLOCKED(rabbit-hole)`，写 5 行复盘（卡点 / 假设错在哪 / 建议切分），主进程下一 wave 重排（换方案/拆更小/改契约/砍）。**不允许第 3 轮"再试试"**。

**时间盒上限**：任务 S≤1 会话 / M≤2 会话；审校 1 轮；修复 1 轮；合并冲突解决 1 次（超 30 分钟未决 → merge runner 退回分支作者或主进程裁决）；wave 1–2 工作日、`T+1.5` 冻结 / `T+2` 验收。**禁止**：口头延期、无限轮次修复、为赶时间把红线项降级（红线不可降；范围可砍）。

### 7.3 决策矩阵（情形 → 决策）

| 情形 | 决策 | 谁批 | 记录到 |
|---|---|---|---|
| MUST 通过、红线绿 | **继续**：交付审校 → 合并 → 下一任务 | 主进程确认 | Wave Facts / 合并记录 |
| 到点未过 MUST、降级阶梯可保"玩家可见/可验证" | **砍范围/降级**：交降级版 + 建恢复条目 | 主进程在 wave 验收确认 | Wave Facts 砍单栏 + HB 台账 + 下次重评点 |
| 到点未过且降级也失败 / 第 2 次失败 | **停 + 重排**：标 `BLOCKED(rabbit-hole)`，5 行复盘，下 wave 换方案/切分/砍 | 主进程 | 复盘（§9）+ `iteration-log.md` |
| 试玩 ≤4/10 或阻断级困惑 | **不加新功能**：停新派发，转修 P0/P1；调整下一 wave 目标句；必要时按 §3.2 砍单 | 主进程 | Wave Facts + 下一 wave `plan.md` |
| 红线击穿（门禁红/确定性破/性能红线击穿/拼接） | **P0 当轮修**；合并列车停；出问题的分支回退/rebase | 主进程 | 巡检查台账 + 合并记录 |
| 想在 `T+1.5` 后继续加功能 / 延期 | **延长时间**：仅主进程可书面批准，须写明"为什么值得占用下一 wave 的哪项槽位"；**不降质量**；每次延期记一行 | 主进程（唯一） | Wave Facts + `iteration-log.md` |
| 想"为了赶时间跳过某红线/降级测试/豁免审校" | **拒绝（P0）**；只能按 §3.2 砍范围或走 §7.2 降级阶梯（降级版仍守红线） | 主进程 | 记录拒绝理由 |
| 同一热点/分支在 main 外存活 >2 wave | Steward 标红 → 主进程裁决 rebase / 切小 / 关闭 | 主进程 | `queue.md`/Wave Facts |

### 7.4 升级信号（出现任一条 → 停新功能派发、转修 P0/P1）

- 红线变红（§5 任一）；CI 连续红；
- 冷启动试玩 ≤4/10 或阻断级困惑；
- 关键路径停滞（V0-01→…关键路径任务连续 1 wave 无进展且无书面延期）；
- 合并列车积压 >1 列 / 冲突 >1 次未决 / 热点冲突 >2 wave；
- U39 巡检新发现「阻塞可玩」P0 未清；测试/门禁形同虚设（`verify_all` 静默通过等）。

### 7.5 技术债量化表（M9 出口附件；GDC 2015 闸门第二问；S38；AM-19）

| 项 | 计数/数值（带状态戳） | 说明/去向 |
|---|---|---|
| `FAKE:` 标记残留 | N | 清单 + 替换条目（HB） |
| `[MVP 简化]` / `[MVP-DEGRADED]` 项 | N | 清单 + stage_due |
| mock/占位实现残留（端口未真实现） | N | 12 端口替换演练状态 |
| 缺测模块（无单测/场景断言的模块） | N | 清单 |
| 性能差距 vs `C-04`/`PB-*` | 数值 | 带日期/机器/命令/状态戳 |
| 已知 P2 数（HB 台账） | N | 分阶段计数 |
| 未关闭 P1（WONTFIX/DEFERRED） | N | 主进程裁决理由与期限 |

> 主进程确认"M10 能吸收"即可过闸，**不要求清零**；但必须登记，禁止隐性遗留。

---

## 8. 角色与职责一页表（按 U41/D41 自设 34 槽位口径；WIP 限为默认值，可随阶段调整并记录）

| 角色 | 谁担任 | 职责 | 产出 | 边界/不做什么 | 默认槽位 |
|---|---|---|---|---|---|
| **投注台 / PO / 终审** | 主进程 | 定 wave 目标句（≤3）；批准任务书；裁决 P0/P1 与砍单；批准延期；宣布冻结与放行；里程碑裁决 | wave `plan.md`、裁决记录、INBOX 回复、tag 批准 | 只看 1 页摘要 + 阻断级问题；不亲自写实现/不做逐条 P2 裁决（每 wave Top 10） | —（主进程） |
| **Shaping（规划/任务书）** | 规划子进程（或实现子进程轮值） | 把蓝图/缺口改写成 MVP 化任务书（附录 A）；维护砍单顺序；把新需求改写成 P0–P3；切 L/XL 薄片 | `<task>.brief.md` + 验收命令 | 不实现代码；不改契约（只提 `[CONTRACT-CHANGE]` 候选） | 1–2 |
| **Builder（实现）** | 实现子进程 | 1 worktree 1 分支；实现 + 自测 + 自跑门禁；到点按降级阶梯交付；报告 ≤1 页 | 分支 + 报告（玩家可见增量、证据、`DEBT:`、相关 V0-P） | 不改未批准契约；不新增 unsafe/生产 unwrap；不超任务书范围（scope creep 退回切分） | **≤16**（每 wave 在飞实现） |
| **Reviewer（审校）** | 独立只读审校子进程（不参与被审代码） | 1 轮 timebox 审校：P0/P1（≤10 条）+ P2 表（每条 fix-cost + 建议）；复跑门禁；必答"接入点"与"是否拼接" + 架构分层与扩展性检查小节 | 审校报告（`synthesis/qa/impl-review-*.md`） | **P2 默认 backlog 不阻塞合并**；不夹带风格偏好；不做第 2 轮（修复后仅复验） | **≤8**（待审校队列） |
| **Merge runner（集成）** | 合并子进程（1 个） | 唯一合并列车：rebase/冲突裁决建议/全量门禁/`verify_v0_lite`/按关键路径排序合入/打 tag/推送/清理 worktree/更新合并记录 | merge 记录、门禁 JSON、tag | 同一时刻只有 1 列（每列 ≤5 PR），合一个验一个；缺"玩家可见增量"栏退回 | **1–2** |
| **State steward（状态管家）** | 状态子进程 | 维护 `impl_tasks.csv`、`queue.md` 状态、INBOX 归档、V0-P 进度表、backlog/债务台账刷新；超时/卡住/热点冲突告警 | 状态报告、超时告警 | 不做技术裁决；不改 owner 正文 | 1–2（与巡检合计 1–3） |
| **巡检线（A–G）** | 独立审校子进程（`ARCH_HEALTH_PATROL.md` 轮值） | Quick（每次合并后 A/B/D/E 抽查+门禁实跑）/ Standard（每 3–5 轮 A–G）/ Deep（里程碑前全量）；每条问题给 `triage: 阻塞可玩 | 非阻塞` | 巡检报告 `synthesis/ops/patrols/*` 或 `synthesis/qa/patrol-*`；台账 H-xx / ARCH-日期-nn | 只读检查不改他人正文/代码 | 见上 |
| **Cold Playtester（冷启动试玩）** | 新鲜上下文的子进程（不读源码/任务书/审校/INBOX） | 按 §6 做 10 分钟任务 + 10 问评分卡 + 截图 + 第一困惑 Top3 | `synthesis/qa/playtest-wave-N.md`（1 页） | 不替代 QA；不看源码；不被其他子进程提示 | **1–2**（wave 末） |
| **内容/美术预备支线** | 内容、美术、音频子进程 | 只做不阻塞 V0 的 V1 预备（tileset 扩充、SFX 样带等）；每 wave 至多 1 个产出投喂 V1 backlog | 资产/清单/artqa 报告 | **M9 前不占关键路径**；不阻塞 V0 节拍 | **≤4** |
| **备用（补位/紧急）** | — | P0 修复、评审高峰、突发 | — | — | 2–4 |

**WIP 限（默认值；超出时不派新实现任务，先合入/砍单/停低优先级分支；"在制品 = 未合并分支"）**：

| 环节 | 上限 | 说明 |
|---|---|---|
| 在飞实现任务（Builder） | ≤16 | 关键路径优先；同 crate/热点 ≤2；1 任务 = 1 worktree = 1 分支 |
| 待审校队列（Reviewer） | ≤8 | 队列满 → 暂停派新实现（拉动式）；审校槽 ≥6 |
| 合并列车 | 1 列，每列 ≤5 PR | 同一时刻只有一个 merge runner；合一个验一个；main 永远绿 |
| 待修复 P0/P1 | 不限但抢占 | 优先级高于一切新实现任务 |
| 冷启动试玩 | 1–2（wave 末） | 不读源码 |
| 内容/美术预备支线 | ≤4 | M9 前不占关键路径 |
| Steward/Patrol | 1–3 | 状态、超时告警、债务、巡检 |
| 备用（补位/紧急） | 2–4 | 永远留出，用于 P0 与评审高峰 |

**热点文件（同一时间 1 个"即将合并"的写者，改动由 merge runner 排序）**：`wb_app/Cargo.toml`、`wb_sim/src/lib.rs`、`wb_sim/src/session/**`、`wb_save/**`、`wb_render/src/lib.rs`、`content/**` 清单、`wb_api/src/**`（V0-01 已提交待合期间冻结）。**任一分支在 main 之外存活 >2 wave → Steward 标红，主进程裁决 rebase/切小/关闭。**

**信息流**：Shaping/Builder/Reviewer/试玩/巡检 →（各自报告 + INBOX 条目）→ 主进程只看 1 页摘要 → 裁决写入 `queue.md`/`SHARED_CONTEXT.md`/`iteration-log.md`；Steward 刷新 `workspace/state/*.csv` 与 V0-P 进度表；merge runner 更新合并记录与 `game_merge_status.md`。

---

## 9. 复盘模板（每 Iter 结束填；`synthesis/qa/retro-iter-N.md` 或 `iteration-log.md` 追加）

```md
# Iter-N 复盘（<日期>；PWP 版本号：v1.x）
- 窗口/波次：Wave <a>…<b>（<起止>）  里程碑：M9 / M10   协议：`AGILE_PLAY_PROTOCOL.md` v1.x
- 进入条件是否满足：是/否（<证据>）
- 出口 DoD 是否满足：是/否（逐条：<命令/截图/JSON 路径>）

## 1. 计划 vs 实际
| 项 | 计划（Iter 目标句 / MUST） | 实际 | 证据（命令/文件/截图/哈希） | 结论 PASS/PARTIAL/FAIL |
|---|---|---|---|---|
| 目标句 1 | | | | |
| 目标句 2 | | | | |
| … | | | | |

- V0-P 进度变化：PASS a→b；PARTIAL c→d；FAIL e→f（列出新 PASS/PARTIAL 条目）
- FHE-T 通过变化：…（按 D43 子集）
- 冷启动试玩：`playtest-wave-*.md` 得分 X/10；阻断级困惑：无/有（<复现>）；结论：可玩/勉强/不可玩
- 关键指标：`metrics.json` 摘要（step P50/P95、速度、pop、events、RSS、soak 分钟）

## 2. 砍了什么（Cut log）
| 序（§3.2） | 砍项 | 降级为 | 原因（时间盒/试玩/红灯/依赖） | 恢复条目（HB-xxx） | 下次重评点 | 主进程确认 |
|---|---|---|---|---|---|---|
| | | | | | | |

- 延期（如有）：项 / 批准人 / 占用下一 wave 哪项槽位 / 理由
- 冻结/未派（回归 D43 24 条）：无新增 / 新增说明

## 3. 质量红线状态（必须全绿或已书面处理）
| 红线 | 结果（实测命令） |
|---|---|
| fmt / clippy -D warnings / test --workspace --locked | |
| 确定性 L1（双跑 / DA-06） | |
| 依赖方向 cargo tree / 无 unsafe / 新增生产 unwrap=0 | |
| 独立审校（P0=0；P1 关闭或书面接受） | |
| 截图/证据入仓 + 带状态戳 | |
| 内容校验 / artqa / 许可合规 | |
| U39 巡检（Quick/Standard/Deep）：P0/P1 状态 | |
| 性能/稳定红线（60 FPS / P95 ≤4 ms / RSS ≤512 MiB / soak / 存档 ≤8 MiB） | |
| 技术债量化（FAKE:/[MVP 简化]/mock 残留/缺测/新增 P2） | 新增 N / 清除 M |

## 4. 学到的（What we learned）
- 哪条规则帮了忙：…
- 哪条规则害了事 / 要改：…（→ 是否修订 PWP：v1.x → v1.y，改哪一节）
- Rabbit holes 踩坑记录（卡点 / 错误假设 / 下次切分建议）：…
- 试玩 Top1 惊喜 / 最想关掉的时刻 / 第一困惑 Top3：…
- 意外与应对：…

## 5. 下轮调整
- 下一 wave 目标句（≤3 条）：1) … 2) … 3) …
- 下一波任务书清单（≤WIP 限；标注 Appetite、关键路径、V0-P 对应）：…
- 砍单顺序确认 / 调整：…
- 槽位与 WIP 调整（Builder/Reviewer/合并列车/预备支线）：…
- 升级信号（是否触发 §7.4）：…
- Retro 一句话：本 wave 哪条规则帮了忙 / 哪条害了事
```

---

## 附录 A：MVP 化任务书模板（可直接复制；调研 §6.7 适配）

```md
# 任务书 <ID>：<一句话标题>
- 类型：实现 / 修复 / 资产 / 试玩 / 审校 / 契约    里程碑：M9(V0) / M10(V1a)
- 一句话目的（玩家可见/可验证增量）：
  「玩家/验收者能 ______，并能通过 ______ 看到/验证。」
- 对应判定项：V0-Pxx（或 V1-Pxx / FHE-Txx / F-xxx）    关键路径：是/否
- Appetite（时间盒）：S（≤1 会话）/ M（≤2 会话）   —— L/XL 必须先拆薄片
- Problem（3 行内）：
- 最小闭环与接入点（证明非 demo 拼接）：
  接入：GameSession / wb_app / wb_headless scenario / 数据表（写清调用链或目标文件）
- MUST（≤5 条，每条带可复跑验收命令或证据）：
  1) ...
- WON'T（明确不做，≥3 条）：
  - ...
- Rabbit holes（预判的坑，≥2 条）：
  - ...
- 降级阶梯（到点未完成时按序降级；降级版仍须满足 MUST 的可见/可验证）：
  1) ... → 2) ... → 3) 停并标 BLOCKED(rabbit-hole)
- 质量红线（不可降）：红灯合入/确定性/存读档/单一真相/性能门/无 unsafe/新增无生产 unwrap
- 审校重点（≤5 条；其余默认 P2 backlog）：
- 产出物路径 + 预置 P2（已知将留下的债务/替换项，带 HB 编号与 stage_due）：
- 结束条件：MUST 全过 → 交付审校；到点未过 → 按降级阶梯，禁止口头延期
```

**示例（V0-07 点燃，示意）**：

- 目的：「玩家点击草地/森林，看到火焰出现并按最小 2a 蔓延，烧毁植被，事件流写入一条 `PowerUsed(fire)`；结构化断言可复跑。」
- Appetite：M；MUST：① `cargo test -p wb_sim --test powers_v0 fire_*` 通过（合法→`Applied affected>0` + 格状态变火 + `FxEvent` + EventLog；非法落点→`Refused(reason)`；preview 与 apply 一致）；② `wb_headless scenario v0_slice --ticks 120` 断言火事件计数 ≥1；③ 双跑 hash 一致。WON'T：不接 wx 完整天气；不做 3 级火蔓延；不做音效；不做新粒子美术（用现有 `FxEvent` 最小映射）。降级阶梯：真实密度/湿度→常量湿度；多格扩散→4 邻格 1 步；仍不行→只保留"点燃 1 格 + 事件 + 回执"。
- 预置 P2：`fire` 用常量湿度（→ V1 接 wx）、蔓延参数未调优、粒子占位。

## 附录 B：Wave Facts 1 页模板

```md
# Wave Facts — wave-<N>（<日期>；tag `<wave-v0-NN>`；commit `<sha>`）
- wave 目标句（≤3）：
- 本 wave 可玩增量 3 条：
- V0-P 变化：PASS __ / PARTIAL __ / FAIL __（新 PASS：…；回归：…）
- 红线三行：可玩（V0-P + 10 问 X/10 + v0_slice 指标）｜画面（artqa/截图）｜代码/架构（门禁+审校 P0/P1+巡检）
- 指标 JSON 摘要：step P50/P95 …；speed_achieved …；pop …；events …；RSS …
- 截图清单（入仓路径）：
- 冷启动试玩：`playtest-wave-N.md`（X/10；阻断级：无/有；Top3 困惑）
- 技术债：新增 HB __ 条 / 清除 __ 条 / FAKE: __ / [MVP 简化] __
- Cut 决策：本 wave 砍了 …（序 __）；下次重评点 …
- P0=__ P1 未关=__（书面接受清单：…）
- 下 wave 目标句（≤3）+ 任务书数 __ + 砍单顺序确认
- Retro 一句话：…
```

## 附录 C：证据与命令清单（按阶段；命令名以 game 仓现行脚本为准）

| 阶段 | 自动门禁 | 产物/证据 |
|---|---|---|
| Iter-0 | `verify_v0 --fast`：fmt / clippy / `cargo test --workspace --locked` / `cargo tree` 门禁 / CI `dependency-gate` | 绿构建记录；`wb_api::session` 合并记录；content `errors=0`；CI 绿 |
| Iter-1 起每合并 | `verify_v0_lite`（§6.5） | 门禁 JSON；`v0_slice` 四类产物；双跑 hash；截图冒烟 ≥2 张 |
| 每 wave 末 | `verify_v0_lite` + 冷启动试玩 10 问 | `playtest-wave-N.md`；Wave Facts；tag + 双仓推送（D35） |
| Iter-3 | + DA-06：save@120 → load → 续跑 240 vs 连续跑 `world_hash` 一致；1 字节损坏→`ChecksumMismatch` 且原档不变；存档 ≤8 MiB@1024² | 存档测试输出；状态比对 JSON |
| Iter-4 | `verify_v0` 全量：scenario + 双跑 + DA-06 + 截图基线比对 + `wb_app --soak 600` + artqa | ≥8 张截图基线；`metrics.json`；artqa 报告；独立美术审校 PASS |
| Iter-5 / M9 | `verify_v0` 全量 + 独立可玩性审校 + U39 Deep 巡检 A–G + 冷启动试玩 2–3 人 + 技术债量化表 | M9 出口 11 条逐条证据；`deep-m9-*.md` P0=0；tag `m9-v0-playable`；状态回填 |

## 附录 D：来源映射（调研 AM 规则 → 本协议节）

| 调研规则（AM） | 出处 | 本协议落点 |
|---|---|---|
| AM-01 固定时间、护住质量、用优先级管范围 | S51 | §0/§1.1/§7 |
| AM-02 先定 Appetite 再倒逼设计；L/XL 必拆 | S46 Ch.3 | §1.1/§3.4/附录 A |
| AM-03 断路器；scope grows like grass | S46 Ch.14 | §1.2/§7.2 |
| AM-04/05 砍范围≠降质量；scope hammering | S46 Ch.14 | §3.2/§4.1/§5 |
| AM-06 No-gos + Rabbit holes + Appetite 进任务书 | S46 Ch.6 | 附录 A |
| AM-08 DoD 是 Increment 唯一条件；必须 usable | S48 | §1.3/§4.3 |
| AM-09 Working software 是首要进度度量 | S49 | §1.4 |
| AM-10 每 wave 必须可玩 build | 综合 | §1.3 |
| AM-11 ship-necessary razor | S10 | §2.4 |
| AM-13 Player Model / 最小表示 / Option 0 | S08 | §2.4 |
| AM-15 持续试玩 | S41/S44 | §6 |
| AM-17 Get it working → right → Polish | S38 | §2.1/§2.3 |
| AM-18 先写 Player Experience 再排功能 | S38 | §2.4/附录 A |
| AM-19 量化技术债（含性能预算），不要求清零 | S38 | §7.5 |
| AM-20 切片成品质量只覆盖窄样本 | S38 | §2.1 |
| AM-23 预提交砍单顺序 + MoSCoW | S42 | §3.2 |
| AM-24/25 EA 三铁律 + 固定节奏 Wave Facts | S26/S30/S34 | §1.2/§1.5/附录 B |
| AM-28 可读性工具与模拟同期 | S01/S16 | §3.2 永不砍 ④/§6.2 Q4/Q5 |
| AM-29 可玩增量是唯一"做了什么" | S49/D40 | §1.4/§4.3 |
| AM-30 内容规模化靠管线（≤4 文件 0 行 Rust） | S08/V1-P14 | §2.4（V1 期） |

## 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| PWP v1.1 | 2026-12-18 | 首版落盘（任务 `apply-agile-research-protocol`）：从 `ext-research-agile-mvp-playable.md` §3.1/§3.6/§4/§5/§6 转写为九节协议（节拍、Walking Skeleton、分级与预提交砍单、P2 默认 backlog、质量红线、冷启动试玩 10 问、决策闸、角色一页表、复盘模板）+ 附录 A–D；与 `MVP_SCOPE_TRIAGE.md` §8 回填、`queue.md` D42 一行引用、`INBOX.md` 1 条同步。 |
