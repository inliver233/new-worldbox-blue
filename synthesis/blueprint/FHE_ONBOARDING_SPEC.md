# 《新世界盒》首小时体验与新手引导规格（FHE_ONBOARDING_SPEC）

> 版本：v1.0（2026-12-18，任务 `fhe-onboarding-spec`）｜性质：**FHE 体验规格 + 新手引导规格 + 可执行验收层**（补充规格；不替换 owner 文档，不改写蓝图正文）。
> 权威顺序：蓝图 00–27（尤其 11/13/16/26）> `CONTRACTS-R0.md` v0.3.2 > `CONTENT_ONBOARDING_TUTORIAL.md` v1.0（FHE 文案与 `ONB-01…ONB-12` 的 owner）> `GAME_DEV_REQUIREMENTS.md` v2.0（§1 UI-SCR / §2 F / §3 ART / §4 AUD / §5 PLY / §7 T-next）> `PERF_BUDGET.md` / `AUDIO_PLAN.md` / `V0_PLAYABLE_SLICE.md`（V0 垂直切片研究稿）> 本稿。
> 本稿只做六件事：① 把 FHE（First Hour Experience，首小时体验）拆成 **5 段时间线**（0–1、1–5、5–15、15–30、30–60 分钟），每段给出「玩家看到 / 能做什么 / 系统发生什么 / 情感目标 / 成功可观察信号 / 失败困惑信号」；② 把 `ONB-01…ONB-12` 落成表（引导方式、触发、文案键与示例、跳过/重访、无障碍与本地化），并补 4 张**可选延展卡** `ONB-E1…ONB-E4`（读档、事件中心、回放、故事卡）；③ 给出当前 `game` main 的**“无假 demo”最小可观察证据路径**及依赖任务；④ 给出 20 条可执行验收 `FHE-T01…FHE-T20` 与 `ONB-T01…ONB-T22`、26 章用例族、16 章 M9 的挂钩；⑤ 给出 P0/P1/P2 可玩性风险与改进清单；⑥ 给出精确回填建议（11 §7.3、16 M9、26、29 章/新章、01/14/27/00/17）。
> 口径纪律：不新造与 13/16/26/PERF_BUDGET 冲突的阈值；性能/时间数字一律引用或带状态戳；未运行项一律标 `[未运行]`；`[设计初值]` 只用于节拍与文案。

---

## 0.0 主进程口径（4 项已裁，MVP 优先；2026-12-18，任务 `apply-fhe-backfill`）

> 依据主进程 D42（敏捷 MVP 优先）与 `apply-fhe-backfill` 任务口径。以下裁决解决本稿 §0 待裁 4 项；**本稿正文不逐处改写，冲突处以本节为准**；版本号不变（仍 v1.0）。

1. **V0 范围以 `V0_PLAYABLE_SLICE.md` 为第一权威**：V0/M9 的 FHE/ONB 子集必须与 `V0_PLAYABLE_SLICE.md` 对齐；若冲突以 `V0_PLAYABLE_SLICE.md` 为准（含其 §6.2 #8「V0 不做完整教程 12 步/帮助 50 条/无障碍全套，V0 只做最少提示与键位；V1 补」与 V1-P08「教程 Overlay（ONB 最小 6 步）」），FHE/ONB 其余内容进 `[V1]`。
   - V0/M9 落地 = **最少提示 + 最小键位**（左下提示条、回执/拒绝原因 toast、空态提示、`Space`/`1`/`2`/`3`/`T`/`F1` 等键位提示），**不做** 12 步提示卡链、50 条帮助、无障碍全套、英文/伪本地化矩阵。
   - V0/M9 的 FHE 验收子集（与 `V0_PLAYABLE_SLICE.md` V0-P01…P18 对齐）= `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`（T04=`ONB-T01`、T05=`ONB-T22`、T16=`ONB-T18` 的断言保留，按 V0 最少提示形态执行）。
   - `[V1]`：`FHE-T06`（口径 B 三操作组体验链）、`FHE-T13`（`--play onboarding_full.ron` 12 步链）、`FHE-T14`（`onboarding_full`/`first-year` 等完整场景汇总）、`FHE-T17`（5 人可用性走查）、`FHE-T18`（真音频后端/资产；V0 只要求音频接口与 `--audio-null` 就位，对齐 V0-15）、`FHE-T19`（六视口/伪本地化/字号缩放/无障碍全套）、`FHE-T20`（全量汇总）；以及 `ONB-01…ONB-12` 完整 12 步教学、`ONB-E1…ONB-E4`、`ONB-09/ONB-10`、帮助 50 条、英文/伪本地化全量、字号缩放 150% 矩阵；V0b/M10 前关闭。
   - 16 章 M9 卡已回填的「ONB-01…ONB-12 / ONB-T01…ONB-T22 交付与验收 + `ONB-T17` 必测」按此缩到 V0 子集（16 M9 验收段已加注）；`ONB-T01/T22/T05/T18` 断言仍属 V0 子集。
2. **toast 同屏上限（3 vs 5）**：V0 取最小可行 = **同屏 3 条**（`CONTENT_ONBOARDING_TUTORIAL.md` §7.1 / `ONB-T13`；125 ms 节流、同类同目标 5 s 去重、优先级 ≥4 停留 6 s、其余 3 s）；`GAME_DEV_REQUIREMENTS.md` UI-SCR-15 的「上限 5 条」标 `[V1]`（V0 不作验收断言）。
3. **首条编年史时窗（60 s vs ONB B8 22–40 min）**：V0 取**游戏时间口径** = 进入世界后首个 **600 tick**（= 60 s @1×；暂停不计、倍速按 tick 折算）内 `ChronicleView::recent()` 非空且含 ≥1 条可读条目（`WorldCreated` 自 tick 0 起可读，与 `V0_PLAYABLE_SLICE.md` V0-17 `chronicle_feed` 600 tick 断言一致）；`FHE-T08` 的「墙钟 60 s」收紧口径与 ONB-11/B8「22–40 min 引导查看编年史」均标 `[V1]`；「事件存在（600 tick）」与「引导查看（V1）」分离。
4. **「3 次点击」单一口径**：V0 只采用 `CONTENT_ONBOARDING_TUTORIAL.md` §1.5 口径 A（与 `V0_PLAYABLE_SLICE.md` V0-P08/V0-12 的底栏工具栏→点/拖地图路径一致）：投放 = 底栏「投放」→「人」→ 点合法陆地（3 次以内）；神力降雨 = 底栏「神力」→「天气」→「降雨」→ 点/拖地图（3 次以内）；验收 = `ONB-T01`/`ONB-T22`（=`FHE-T04`/`FHE-T05`）。口径 B 不作 V0 独立验收门，并入 `FHE-T06` 标 `[V1]`。

- **裁定落点**：01 §2.2 P6 / §2.7 注 / §8.2 / §11.3；11 §1.2 / §2.5 / §6.3 / §6.4 / §9.4；14 §1.3 / §10.4 / §14.4；16 M9 与 V0b；26 §1.4 / §2.2 / §3.4 / §9；27 §1.3.10 / §2.2 / §6 / §9.4 / 调研依据；00 §3.2；17 §2.3；`GAME_DEV_REQUIREMENTS.md` UI-SCR-14/15、PLY-02/03、F-168、T-next 注；`CONTRACTS-R0.md` §8.4（验收条目候选 `V04-ONB-01`）。日志：`synthesis/qa/apply-fhe-backfill-log.md`。
- **不新设第 28/29 章**（盘上 00–27 共 28 章；本稿作为补充规格稿登记于 00/17/27 索引；`FHE-T*` 落 14/26，16 M9 挂点）。

---

## 0. 一句话结论与范围

**一句话**：首小时的第一性指标仍是「**3 次点击内看到活着**」——默认 1024²、种子 3271、火种 S0、世界名「初火界」的**真实生成世界**里，玩家双击启动后 **≤3 s** 进入可交互状态，**首帧即见**河谷火种一户在动，**3 次点击**投放出一个有名字、会走会吃的新生命，**再 3 次点击**施放第一场雨并看到预览→回执→世界变化，**60 秒内**编年史/事件流出现首条可读条目；随后 5→15 分钟被一次可追因的意外（地震/野火/赤龙）勾起牵挂，15→30 分钟加速看聚落成长、查编年史、第一次存档，30→60 分钟形成「我的一小时世界故事」。12 步非模态教学 `ONB-01…ONB-12` 只负责把「看点 → 认视图 → 时间控制 → 投放 → 观察 → 神力 → 撤销 → 灾害/救援 → 神话 → 编年史/加速/存档 → 帮助与重开」串起来，全部可跳过、可重开、不冻结世界、不拦截点击、不发 `Command`、不进存档与 `world_hash`。

**与既有文档的关系（只读核对，2026-12-18）**：

- FHE 目标玩家、情绪曲线、B0–B9 节拍、3 次点击定义、新手预设、12 步文案、帮助 8 节 50 条、51+1 神力 tooltip、29 个键位动作、20 条 toast、12 条 `NarrativeLog` 模板、22 条 `ONB-T01…ONB-T22`：**均已在 `CONTENT_ONBOARDING_TUTORIAL.md` v1.0（下称 ONB 稿）定义**，本稿不另造第二套；本稿把它们**操作化**为可观察时间线、可执行 FHE 级测试与依赖任务。
- R2 `fix-r2-d`（2026-12-18）已把 `P/I/T/F2`（11 §7.3，29 动作）、`icon_power_cancel_hazard`（11 §5.4.2）、`ONB-T01…T22`（14 §1.3、26 §1.1/§1.4/§2.1/§2.2/§3.4）、`--play onboarding_full.ron` 与 16 M9「首小时/教学」交付与验收回填进 11/14/16/26。**仍未接入**：`01`（§2.2/§2.7/§8.2/§11.3）、`27`（术语/决策/索引）、`00` §3 与 `17` 的文件索引、`14` §10.4 官方三入口断言，以及「FHE 体验级测试 `FHE-T*`」。
- **关于“29 章”**：盘上草案为 `00–27` 共 28 章（`synthesis/qa/R2_REVIEW_PLAN.md` §1.1 已注明任务口径“29 章”比盘上多 1 章、**预留 1 章槽位**，本稿不假设存在第 29 章）。§6 的“回填建议”同时给出 **若新设第 28/29 章（可玩性与首小时体验章）** 的骨架与精确条目，以及**不新设章节时**落 01/11/14/16/26/27/00/17 的条目。
- 代码现状快照（只读）：`game` main HEAD `f888a23`（`merge(I6): wb_save::timeline …`，2026-12-17 21:59 +0800；已合 `wb_core/wb_api/wb_data/wb_world(gen/edit/elem/eco/hash)/wb_path/wb_sim(sched/econ/life/ai/poli/story)/wb_save(timeline)/wb_mod/wb_narrative/wb_render(camera/tiles/lighting/audio 数据)/wb_app(I0+I5 骨架)/wb_headless(scenario/bench+ToyDriver)`；16 §1.6 快照记 main=`390dd67` 含同一批合并，**以 `git log -1 main` 为准**）。**未合 main**：`feat/i6-wx`（天气/灾害 FSM）、`feat/i6-eco`（`wb_world::ecol`）、`feat/i6-content`（`content/` 78 个 RON：41 物种/96 规则/52 神力/26 群系等）、`feat/i5-atlas`、`feat/i6-realdriver`、`feat/content-batch2`。**在飞 worktree（无提交或未审）**：`feat/arch-sim-composition-root`（空）、`feat/i5-first-screen`（未提交 WIP：`app_shell.rs`/`scene.rs`/`session.rs`/`state.rs`/`atlas.rs`/`raster.rs`/`tour.rs`/`ui/`）、`feat/i6-powers-handlers`（空）、`feat/m1-gen-spinup-preview`（空）、`feat/i0-verify-entry`（空）、`feat/i3-m5-custody-jobs-build`（空）；`docs/I5_FIRST_SCREEN_REPORT.md` **尚未产出**（`game/docs` 仅有 `I5_WBRENDER_REPORT.md`）。

---

## 1. FHE（首小时体验）定义

### 1.1 定义、起止与“看懂世界并上手”

- **起点**：玩家双击可执行文件 `wb_app`（可玩构建）。**终点**：`min(60 分钟墙钟, 首次“看懂世界并上手”)`。
- **“看懂世界并上手”的操作化判据**（5 条全满足；对应 ONB 稿 §1.1/§1.4 与 16 M9）：
  1. **看见活着**：首帧 5 s（50 tick @1×）内看到至少 1 名具名成人完成可辨动作，且 `display_count_equals_roster`；
  2. **能造一个活物**：3 次点击内投放出可点选、有名字、会动的新生命（`Receipt::Applied`，1 tick 内入名册）；
  3. **能改变世界并反悔**：3 次点击内施放一次神力（雨）并看到预览→回执→可见后果；`Ctrl+Z` 可撤销；
  4. **能看懂一个人/一件事**：≤2 次点击打开观察器读懂「动作 / 原因 / 目标」；悬停 80 ms 出现提示条「姓名 · 动作 · 原因」；
  5. **能留下与找回**：看到 ≥1 条可读编年史/事件（首条 ≤60 s 出现），并完成 1 次存档与读档续跑（`DA-06` `world_hash` 一致）。
- **目标玩家**（引用 ONB 稿 §1.1）：沙盒/上帝模拟 45%、叙事/模拟经营 35%、新上帝游戏/轻度 20%。
- **三条设计承诺**（验收总闸）：**不打断**（提示卡非模态、不冻结世界、不锁输入、不拦截点击，11 §2.2）；**不空转**（每次点击有回应：预览圈/Toast/音效/世界变化；失败必有 `RefuseReason` 人类可读原因）；**不越界**（首小时只用视图层状态；教学状态存本地偏好，不进存档、不进 `world_hash`、不进回放、不发 `Command`）。
- **时间口径**（引用 13/01/R0，不另立）：10 tick/s = 1×；400 tick = 1 年；100 tick = 1 季；40 tick = 账期月；240 tick = 昼夜日。首小时是**墙钟 60 分钟、混合 1×/2×/5× 与暂停观察**的体验，通常跨 5–30 个模拟年；60 s @1× = 600 tick。

### 1.2 完整体验流程图（双击启动 → 60 分钟）

```text
[双击 wb_app]
   │ 冷启动 ≤1 s(512²)/≤3 s(1024²)/≤8 s(2048²)/≤15 s(压力)  (13 §1.3 PB-01…04)
   ▼
[启动/加载画面 UI-SCR-01]  标题+进度条+阶段文本(初始化→加载内容→生成/读档→首帧)+版本戳；首次运行语言选择
   ▼
[主菜单 UI-SCR-02]       继续 / 新世界(默认高亮) / 读取 / 世界画廊 / 设置 / 退出；无存档时「继续」禁用且给原因
   ▼
[新世界创建 UI-SCR-03/29] 新手预设「初火界」：1024² · seed 3271 · 火种 S0 · Watershed · 预热 150 · presim 800
   │ 高级项折叠（种子/尺寸/模式/预设），新手无需改任何参数；点「开始」
   ▼
[生成/加载]               Loading 封面+进度(125 ms 节流)+提示文案轮播；不冻结窗口；Esc 可取消生成
   │ 真实 wb_world::gen 17 步 → 火种布置(2–4 处×3–6 户×2 成人) → 首帧
   ▼
[第一屏 B0] 镜头落在最近火种聚落河谷一户旁(近景 ≥16 px/格) · 顶栏 5 区块有值 · 左下提示条一句 · 无模态
   │
   ├─ 0:00–0:15 好奇：看(拖动/滚轮/悬停)                         ← FHE-S1 / ONB-01
   ├─ 0:15–1:00 发现：点开一个人 → 观察器「动作/原因/目标」        ← FHE-S1 / ONB-02/03
   ├─ 1:00–3:00 掌控：3 次点击投放一个新生命                       ← FHE-S2 / ONB-04/05/06
   ├─ 3:00–5:00 惊喜：3 次点击降第一场雨 → 预览/回执/粒子/湿度；Ctrl+Z ← FHE-S2 / ONB-07/08
   ├─ 5:00–15:00 牵挂：第一次意外(地震/野火/赤龙) → 暂停查因果 → 救援 ← FHE-S3 / ONB-09/10
   ├─ 15:00–30:00 拥有感：2×/5× 看营地→村落 → 编年史 → 第一次存档 ← FHE-S4 / ONB-11
   └─ 30:00–60:00 叙事与分享：出生/死亡/分家/迁居/冲突/灾害；F2 截图；F1 帮助；读档续玩 ← FHE-S5 / ONB-12/ONB-E1…E4
   ▼
[自由玩耍循环] 新世界 / 读档 / 重开教学 / 换种子再来一局（可反复游玩，非一次性演示 — D40）
```

> 与 ONB 稿 §1.4 的 B0–B9 的对应：B0–B1 → FHE-S1；B2–B5 → FHE-S2（B5 跟随观察跨入 S3 前段）；B6–B7 → FHE-S3；B8 → FHE-S4；B9 → FHE-S5。节拍以墙钟标注，模拟侧用 tick 窗口校验（`first-minute` = 600 tick @1× 说明，`v0_slice` 240 tick，`first-year` 400 tick，`onboarding_full` ≤3,600 tick，26 §1.4）。

### 1.3 时间线五段（0–1 / 1–5 / 5–15 / 15–30 / 30–60 分钟）

#### FHE-S1 ｜ 0:00–1:00 ｜「入场与第一眼：世界是活的」

| 维度 | 规格 |
|---|---|
| 玩家看到什么 | **0:00–0:10** 启动/加载画面：标题、进度条、阶段文本（初始化→加载内容→生成/读档→首帧）、构建戳角标；首次运行语言选择（简体中文/English）。**0:10–0:30** 主菜单：继续（无存档禁用并给原因）/ 新世界（默认高亮）/ 读取 / 设置 / 退出；最近世界 ≤3 条。**0:30–0:55** 点「新世界」→ 预填新手预设「初火界」1024²·3271·火种·初火界·预热 150；点「开始」→ Loading 封面 + 进度（125 ms 节流）+ 提示文案轮播（不冻结窗口）。**0:55–1:00** 首帧：近景（≥16 px/格）真实像素地形（≥8–12 类生境可辨、海岸/河流/湖/山/森林/雪）+ 火种聚落（浆果/营地/火堆/3–6 户）+ 人/动物在动 + 四时段色调 + 水面 2–4 帧动画；顶栏 5 区块有值（世界名·种子·模式；年/季/日/时段；人口/统计；建筑完工+在建；动物/物种）；底栏三组（观察/投放/神力）+ 速度条 + 小地图；左下提示条「拖动看看四周 · 滚轮缩放 · 点一下那个人」；**无居中模态**。音效：环境床淡入（若有音频）；无音频可完整游玩。 |
| 能做什么 | 拖拽/中键/`WASD`/方向键平移；滚轮锚定缩放（1.1 倍/格，平滑 120 ms）；悬停 80 ms 看提示条「姓名 · 动作 · 原因」；左键点选一个人打开观察器（≤2 次点击）；`0` 全图、`+`/`-` 缩放；`F1` 帮助；`Space` 暂停；`Esc` 暂停菜单。 |
| 系统发生什么 | 1× 恒速 10 tick/s 推进；火种 S0 2–4 处×3–6 户×2 成人（01 P1）预热 150 周期后处于稳定态；`NEEDS`(4 tick)/`MOOD`(8)/`LIFE_EVENT`(100)/`RELATION`(40) 按分频运行；AI 阶段 4 决策；昼夜相位（240 tick）；初值时气候/湿度/风；相机落点取「最近聚落中有户外劳动个体」的河谷格（ONB §2.3）。 |
| 情感目标 | **好奇 + 安心**：「这是一个真的活着的世界，而且我看得懂。」 |
| 成功可观察信号 | 启动→主菜单可交互 ≤3 s（1024²，PB-02；512² ≤1 s PB-01）；确认新世界→首帧 ≤3 s（冷启动预算内，Loading 不冻结：UI 帧连续、输入响应 ≤1 帧；进度 125 ms 节流）；首帧 5 s（50 tick）内屏幕内 ≥1 名具名成人完成一次可辨动作（走动/采集/建造/生火）；HUD 人口/生物 == 名册（`display_count_equals_roster`）；悬停 80 ms 内出提示条；≤2 次点击开观察器且首屏七问有值（姓名/性别/年龄/动作/原因/目标/健康/位置）。 |
| 失败 / 困惑信号 | 黑屏或卡在加载 >3 s（1024²）/ >1 s（512²）；加载冻结、无进度、窗口无响应；首帧空旷无人（「没人可看」）；画面是纯色块/程序化占位；中文豆腐块/缺字/裸 key；点了没反应；弹模态挡住操作；HUD 数字与画面不符；相机落在海/雪地/无人区；提示条不出现或显示 `人 · ??? · ???`。 |

#### FHE-S2 ｜ 1:00–5:00 ｜「第一次掌控：3 次点击多一个活物 + 第一场雨 + 撤销」

| 维度 | 规格 |
|---|---|
| 玩家看到什么 | **投放**：底栏「投放」高亮 →「人」（首格默认选中，或「动物」→ 物种表首屏 6 种：人/鹿/狼/羊/野牛/鹰）→ 地图出现淡绿合法预览/红色非法预览（附 `Refused(NotOnLand)` 原因）→ 点击后选中环/新个体出现、名册计数 +1、toast「投放成功」类、`pwr_spawn_person` 音效。**神力**：底栏「神力」→「天气」展开 →「降雨」首格高亮（悬停 tooltip：`power.rain.name/desc/tip`）→ 地图预览圈（命中范围/合法范围/影响估算数字/失败原因）→ 松手后雨丝粒子（3 帧）+ 水花（4）+ 涟漪（2）、地面变湿、火被浇灭、`pwr_rain_start`/`ui_confirm` 音效、`Fact::PowerUsed`、冷却 8 段环开始。**撤销**：`Ctrl+Z` → toast「已撤销：降雨」、`ui_undo`、世界恢复。速度条显示「暂停 / ▶ / 1× 2× 5×」与实测倍率。 |
| 能做什么 | `Space` 暂停/继续；`.` 逐步；`1`/`2`/`3` 切 1×/2×/5×；投放：投放→人/动物→点陆地（3 clicks）；神力：`P` 或底栏→天气→降雨→点/拖地图（3 clicks；松手即执行）；`F` 跟随、`I` 观察器、`G` 定位、`H` 隐藏 HUD、`Esc` 取消当前工具、`Ctrl+Z` 撤销、`Ctrl+Y` 重做。 |
| 系统发生什么 | 命令走 `CommandQueue`（`CommandKind::Power(PowerOp{power,center,radius,target,strength,aim,params})`、`Undo(n)`、`Pause/Step/Speed(n)`）；`PowerHandler::preview` 纯 `resolve` = 执行同源；1 tick 内新 `PersonId` 入名册；`moist`/火状态变化；`Receipt::{Applied,Refused}` 回流；`Fact::PowerUsed/PowerRefused/PowerUndone` 写事件流；冷却计时；快照 125 ms 节流 + `FrameDelta`；`HUD` 实测倍率（60 s 滑窗）。 |
| 情感目标 | **掌控感**：「我随手一投/一施就有后果」；**安全感**：「我可以反悔。」 |
| 成功可观察信号 | `ONB-T01`：投放 3 次点击内 `Receipt::Applied`，1 tick 内新 `PersonId` 出现在名册与提示条，`display_count_equals_roster`；落水 → `Refused(NotOnLand)` 且不扣冷却、不写 `History` 根。`ONB-T22`：降雨 3 次点击内预览显示命中/范围/影响估算，`Fact::PowerUsed(rain)` 恰 1 条，5 tick 内出现可见后果（湿度/火灭/粒子）。`FHE-T07`：每次合法或非法操作在 1 帧 UI 或 125 ms HUD 节流内有可见反馈；`FHE-T12`：`Ctrl+Z` → `Receipt::Undone` + toast + 状态回滚。 |
| 失败 / 困惑信号 | 点击无反馈/无 toast/无音效；预览与实际效果不一致（预览=执行被破坏）；落水/冷却中/太远无原因；撤销无效或撤销后状态错乱/冷却错扣；冷却剩余不可见；快捷键被焦点/IME 吞掉；切倍率不生效或实测倍率造假；新生物 1 tick 后「找不到」；3 次点击之外还要打开设置或输入文字。 |

#### FHE-S3 ｜ 5:00–15:00 ｜「牵挂：跟随、第一次意外（灾害/赤龙）与救援」

| 维度 | 规格 |
|---|---|
| 玩家看到什么 | 跟随镜头下的新个体/新兽群：走动、觅食、吃、躲、捕食/逃跑，提示条随动作变化；**第一次意外**（玩家主动施放地震/引火，或召赤龙）：危险神力 tooltip 必带 `warn` 文案 + 红色预览 + 二次确认（`doom_start` 标「不可撤销」）；灾害 FSM `Pending→Warning→Active` 警示；赤龙 6 状态（盘旋/休息/觅食/追逐/进食/离去）动画可辨；火蔓延/烟（6 帧）/焦土、受灾者受伤/房屋受损、动物逃离；**救援**：治愈/降雨/丰饶 → 火灭/瘟疫结束/粮食增加 → 受灾者恢复；观察器因果链（刺激→感知→决定→目标→结果→失败理由→下一步）；toast 灾害类（优先级 5，停留 6 s，可点击跳转）；音乐切换灾害/战斗状态（若有）。 |
| 能做什么 | 悬停/点选新个体与受灾者；`F` 跟随、`G` 定位；神力→「灾变」→ 地震/引火（警示红预览）；神力→「生物/文明」→ 召神话生物→`red_dragon`；救援：治愈/丰饶/降雨；`Space` 暂停后点开受灾者/龙查因果；`Ctrl+Z` 撤销可撤销神力；`Esc` 取消。 |
| 系统发生什么 | `Hazard` FSM（`Pending→Warning→Active→Waning→Recover→Done`）；火蔓延按 `SPREAD_LUT` + 风 + 湿度 + 坡度；天气体 ≤24；健康/伤害/死亡/`LifeEvent`；信仰 `favor`（若附近有信徒 `Fact::MiracleWitnessed`）；事件写 `EventLog` → 编年史晋升/重要性/故事筛选；自动存档按时间轮；`Cue::Hazard`。 |
| 情感目标 | **牵挂 + 敬畏 + 责任**：「他们真的会受伤/会死，而我能救他们。」 |
| 成功可观察信号 | `ONB-09`：600 tick 窗口内先 1 次灾变 `Applied` 后 1 次救援 `Applied`（`heal`/`abundance`/`rain`/`fund`）；`ONB-10`：`Fact::MythSummoned(red_dragon)` 且观察器打开过该神话；`first-accident`（OE-02）：龙 6 状态可辨、龙过自身画宽 ≤2 s、山后的人继续干活、暂停可查到「刺激→感知→决定→目标→结果→失败理由→下一步」；受灾者可在观察器读到原因与下一步。 |
| 失败 / 困惑信号 | 只能看到「龙在飞」而查不到因果（26 §1.5 明示不算通过）；灾害无预警/无警示红/误触无确认；救援无反馈；火不蔓延或瞬间失控；观察器无原因/无因果链；toast 被同类淹没/被点击拦截；暂停后世界仍在动或暂停后面板不可用；危险神力导致不可逆损失却无提示。 |

#### FHE-S4 ｜ 15:00–30:00 ｜「拥有感：加速、编年史、第一次存档」

| 维度 | 规格 |
|---|---|
| 玩家看到什么 | 速度条 `2×`/`5×` 与**实测倍率**（玉 ≥0.8× / 金 0.5–0.8× / 珊瑚 <0.5× + 原因）；聚落从营地→村落（建筑完工/在建、人口/仓库、道路/农田）；**编年史/时间轴**（`T`）：世界/文明/个人/故事/物种分栏、时间刻度、条目带年份/地点/摘要、空态「暂无条目」；**存档**：槽位卡（缩略图 + 世界名 + 种子 + 日期 + 人口 + 大小 + 版本 + 校验）、保存成功 toast、自动存档提示；首次 Important 编年史 toast（`ui_notify`）；时间轴只读回放入口（若已可用，否则不显示/置灰并给原因）。 |
| 能做什么 | `1`/`2`/`3`（1×/2×/5×；10× 为 `4` 键）；`T` 开关时间轴/编年史；点编年史条目 ≤3 次点击定位到地图/tick/当事人；搜索（`Ctrl+F`）；`F5` 或底栏存档入口 → 选槽保存；看到自动存档提示；立部/资助/启智（`fund`/`mediate`，若在 V0 神力集内）；`F1` 帮助。 |
| 系统发生什么 | 模拟跨季/年（100/400 tick）；`REPRO`(40)/`RELATION`(40/100/400)/`LIFE_EVENT`(100) 产生出生/死亡/分家/迁居；`econ` T0–T3-lite 库存/市场/税；`poli` 聚落 tier/领地/政权（数据级）；`story`：`ChronicleIndex` 晋升（≥40 / Permanent）、十年裁剪、`ObserverView` 1 跳投影、`salience`/重要性；自动存档排进时间轮（`SYS-0078`，禁墙钟）；`wb_save` 段 0–22 写入；`DA-06` 哈希。 |
| 情感目标 | **拥有感 + 成就**：「这是我的世界，时间会记住它。」 |
| 成功可观察信号 | `ONB-11` 完成判定：使用过 ≥2× 倍率、打开过时间轴/编年史、触发过 1 次手动存档或看到自动存档提示；编年史非空且至少 1 条为真实事件（首条在进入世界 ≤60 s 内已存在）；条目 3 点击内定位；存档回执 + 元数据正确、存档 ≤8 MiB@1024²（默认档，NFR-15）；读档续跑与连续跑 `world_hash` 一致（DA-06）。 |
| 失败 / 困惑信号 | 加速后画面卡顿/跳帧/静默丢步或实测倍率造假；编年史为空/全是模板 key/事件无 tick 无地点；点条目跳不过去；存档失败无提示/槽位无元数据/读档后世界变空（「假存档」）；自动存档按墙钟；时间轴入口不可用却无说明；聚落 30 分钟毫无变化。 |

#### FHE-S5 ｜ 30:00–60:00 ｜「叙事与分享：我的一小时世界故事」

| 维度 | 规格 |
|---|---|
| 玩家看到什么 | 世界走过 5–30 个模拟年：出生/死亡/分家/迁居/第一条贸易/第一次冲突/第一次天气灾害；编年史/故事卡/「值得看的故事」（UI-SCR-30，P1，只读）可读；观察器个人传记（一生事件可追溯）；`F2` 截图提示；帮助页 8 节 50 条；「重新打开教学」入口；暂停菜单（继续/设置/保存/读取/返回主菜单/退出）。 |
| 能做什么 | 自由玩耍：平移/缩放/跟随/图层切换、投放、神力（V0 集 5–12 项）、观察、加速；`F1` 帮助搜索；`F2` 截图；`Esc` 暂停→保存/读档/回主菜单；从主菜单「读取/继续」回到同一 tick（`DA-06`）；换种子开新世界；`Enter` 确认 / `Tab` 焦点 / 全键可重绑。 |
| 系统发生什么 | 长线演化：`life` 多代（出生/婚配/生育/继承/死亡）；`poli` 聚落/政权/战争/迁徙（数据级，V1 起逐步接入）；`story` `StoryPattern` 12 模式 sift 出 `StoryCard`；`NarrativeLog` 模板 fallback（`--no-llm` 默认）；自动存档继续；只读回放（NWRP，若可用）；`world_hash` 周期校验。 |
| 情感目标 | **叙事感 + 分享欲 + 再玩一次**：「我的一小时世界有故事可讲。」 |
| 成功可观察信号 | 30–60 min 内出现 ≥1 条可追溯的「故事」事件（出生/死亡/迁居/冲突/灾害任一）；`FHE-T17` 5 人走查通过（≥4/5 在 5 min 内完成 ①–③，≥4/5 无需帮助完成 ④，≥3/5 在 15 min 内完成 ⑤）；`FHE-T16` 存读档续跑一致；`ONB-12` 毕业 + 帮助可重开教学；`FHE-T18` 音频/无音频均可玩；不再需要引导也能独立操作。 |
| 失败 / 困惑信号 | 世界停滞（无新事件、无出生死亡）；人物查不到一生；事件文本为裸 key 或 LLM 关闭后无 fallback；不知道还能做什么（无目标感）；找不到帮助/重开教学/退出；新世界/读档流程卡住；10 分钟后崩溃、内存持续增长、帧掉到 <30 FPS。 |

### 1.4 「3 次点击内看到活着」的精确定义（两口径并行，不冲突）

> **口径 A（ONB 稿 §1.5，权威，验收以它为准）**：从全新档进入世界后，不打开任何二级设置、不输入文字、不查帮助，**最多 3 次指针点击**让世界上多出一个可点选、有名字、会动的生命（投放：底栏「投放」→「人」→ 点合法陆地格）；**再 3 次点击**施放一次改变世界的神力（底栏「神力」→ 分类「天气」→「降雨」→ 点/拖地图）。对应 `ONB-T01`、`ONB-T22`。降级：若物种表/神力网格需滚动，**默认首项必须是「人」/「雨」且首行 4 列内可见**；键盘可用 `P` → `Enter` → 点地图（2 键 + 1 点击）。

> **口径 B（本稿 FHE 证据链，用于首屏体验层验收 `FHE-T06`）**：把「3 次点击看到活着」理解为**首屏叙事线的 3 个操作组**，每一组 ≤3 次点击：

| 证据 | 操作组（≤3 次点击/操作） | 玩家期望看到 | 对应测试 |
|---|---|---|---|
| ① 新世界生成后看到地形与**已有活动** | 进入世界首屏（新世界默认预设→「开始」；或继续/读取 1 次点击） | 真实生成地形 + ≥8 类生境可辨 + 植被/聚落 + 首帧 5 s 内至少 1 名具名成人可见动作 + 动物/水面动画 + 昼夜色彩 | `FHE-T02`、`FHE-T03` |
| ② 施加一个神力看到**即时反馈** | 神力→（点燃或降雨）→ 点/拖地图（≤3 次） | 预览圈（命中/范围/影响估算/失败原因）→ 松手 `Receipt::Applied` → 粒子/音效/toast → **5 tick 内**世界状态改变（火格/湿度/生物反应） | `FHE-T05`、`FHE-T06`、`FHE-T07`（= `ONB-T22` 或 V0 点燃等价用例） |
| ③ 时间流逝看到**生物/生态响应** | 推进时间（`Space` 暂停/继续或切倍率 1 次）或点选/跟随一个生物（1–2 次） | ≥50 tick 内至少 1 个生物/生态状态变化（移动/觅食/躲雨/灭火/健康或饥饿变化），且可在观察器或编年史读到；**60 s 内 ≥1 条可读编年史/事件** | `FHE-T06`、`FHE-T08`、`FHE-T11` |

> **不冲突声明**：口径 A 是「玩家亲手造出活物 / 放出一场雨」的**主动证明**；口径 B 是「世界本来就活着、我的干预会改变它」的**被动证明**。V0 垂直切片（D40 闭环）要求两者都成立；`FHE-T06` 是体验级汇总断言，不替代 `ONB-T01`/`ONB-T22`。

---

## 2. 新手引导 ONB-01…ONB-12 设计（对齐 ONB 稿 v1.0）

### 2.1 系统约定（不变式）

- **状态归属**：`OnboardingState` 是 `wb_app` 本地偏好（`profile/onboarding.ron` 或设置同文件）：`Pending / Active / Done / Skipped`、`skipped_all: bool`、`reopen_count: u32`；**不进存档、不进 `world_hash`、不进回放**（11 §1.3）。
- **触发与完成**：只读视图事件（选中变化、面板开合、`Receipt`、`Fact` 投影、相机平移/缩放、工具切换）；**不发 `Command`、不改模拟状态**；完成判定在 UI 线程。
- **引导方式**：① 非模态提示卡（停靠左下，宽 ≤420 px，可上移避让提示条；标题 ≤10 汉字、正文 ≤56 汉字、提示 ≤16 汉字；`done`/`skip` 两按钮）；② 2 px 鎏金高亮外框 `#ffe9b4`（复用焦点环视觉，不遮罩全屏、不脉动当「减少动效」开启）；③ 锚定控件键帽（`Space`/`1`/`2`/`3`/`P`/`T`/`F1`，Fusion Pixel 12 px）；④ 可选教程（设置/帮助可关；首次启动默认 `on`）；⑤ toast（回执/拒绝/重要事件，右下堆叠，不拦截点击，125 ms 节流，同类同目标 5 s 去重，**同屏上限按 ONB §7.1/`ONB-T13` 取 3 条**；优先级 ≥4 停留 6 s 可点击跳转，其余 3 s）；⑥ 提示条（悬停 80 ms，不拦截点击）；⑦ 帮助页 `F1`（8 节 50 条 + 12 个 `RefuseReason` 人类可读原因 + 「重新打开教学」）。
- **跳过策略**：每步可「跳过本步」；任意时刻可「跳过全部教学」（置 `Skipped` 并 toast 一次 `ui.onboarding.skipped_hint`「按 F1 可随时查帮助」）；帮助/设置 →「重新打开教学」重置为 `Pending` 回到 `ONB-01`（**当前世界不重开、不丢进度** `ONB-T04`）；已完成步骤不再自动弹出。
- **绝不教**：Mod 制作、LLM/叙述层配置、联机、脚本、存档格式（`ONB-T06`；帮助页只保留只读「Mod 入门」一节，不被教学引用）。
- **文案与 key 规范**：`ui.onboarding.step.NN.{title,body,hint,done,skip}`（NN=01…12）；简中 `zh_cn` 为源语言与默认，英文 `en` 同 key；缺 key 回退 `zh_cn` 且 debug 告警，不显示裸 key；`{arg}` 占位与 `args` 一一对应，禁止字符串拼接。
- **无障碍与本地化**：正文对比度 ≥4.5:1、非文字 ≥3:1（WCAG 2.1 SC 1.4.3/1.4.11）；色盲（deuteranopia/protanopia）下 toast 类别/危险警示靠「图标 + 文字 + 形状/明度」仍可分；「减少动态效果」关闭镜头平滑/选中环脉动/抖动；字号缩放 100/125/150% × 六视口（1440×900 / 1024×768 / 760×1024 / 390×844 / 320×640 / 740×360）不溢出/不截断/不重叠；焦点环 2 px `#ffe9b4` 永不移除；`Tab` 顺序=视觉顺序；语义树每个交互节点 role/name/value 非空（读屏可朗读提示卡/toast）；触控目标 ≥44×44 px；触控设备文案「单指拖动 · 双指捏合」；IME 组合态不触发快捷键；伪本地化 `qps_ploc` +30%（`ONB-T12`/`ONB-T14`/`ONB-T08`/`ONB-T13`）；字形覆盖 CI（Fusion Pixel → Ark Pixel → Noto 子集，`ART-36`）。

### 2.2 步骤总表与逐步设计（ONB-01…ONB-12）

| 编号 | 标题（中 / 英 key） | 引导方式 | 触发条件 | 完成判定（只读） | 示例文案（标题 / 正文 / 提示） | 跳过/重访 | 对应页面/测试 |
|---|---|---|---|---|---|---|---|
| **ONB-01** 世界醒了 | 世界醒了 / `ui.onboarding.step.01.title`（The World Wakes） | 提示卡 + 视口四向小箭头（200 ms 淡入）+ 提示条 | 世界加载完成且 `onboarding != Done` 且本步 `Pending` | 累计平移 ≥32 px 且缩放档变化 ≥1 次 | 「世界醒了」/「这是初火界。拖动看看四周，滚轮拉近——河谷里有一户人家正在生火。」/「拖动平移 · 滚轮缩放」 | 可跳过本步/全部；F1 重开 | UI-SCR-14/04；`HudState`；`ONB-T17`、`FHE-T01/02/03` |
| **ONB-02** 点开一个人 | 点开一个人 / `.02.title`（Pick a Person） | 提示卡 + 最近一户一名劳动成人脚下 1 px 鎏金选中环 + 底栏「观察」组高亮 | ONB-01 完成且存在可选中成人 | `SelectionChanged(Person)` 且 `PanelId::Observer` 打开 | 「点开一个人」/「点一下那个正在劳作的人。想知道他在干什么，就点开他。」/「左键点选 · 悬停看提示」 | 可跳过/重访 | UI-SCR-06；`ONB-T17`、`FHE-T11` |
| **ONB-03** 他为什么这样做 | 他为什么这样做 / `.03.title`（Why Are They Doing That?） | 提示卡 + 观察器「当前动作/原因」行 2 px 鎏金框 + 可展开小箭头 | ONB-02 完成且观察器已打开 | 原因行可见 ≥1 s 或展开 `MainReason`/`DetailedFormula` | 「他为什么这样做」/「观察器会告诉你：他在做什么、为什么、接下来要去哪。先看一眼「原因」。」/「点「为什么」展开依据」 | 可跳过/重访 | 11 §3.1/§3.7；`ONB-T17`、`FHE-T11` |
| **ONB-04** 让时间停下 | 让时间停下 / `.04.title`（Pause and Speed） | 提示卡 + 速度条高亮 + 键帽 `Space` `.` `1` `2` `3` | ONB-03 完成（或玩家已暂停过） | 暂停切换 ≥1 次且使用过任一倍率键（推荐 1/2/3） | 「让时间停下」/「按空格暂停，按句号走一步；按 1、2、3 切换 1×、2×、5×。暂停时世界静止，但镜头和面板照常可用。」/「Space 暂停 · . 逐步 · 1/2/3 倍率」 | 可跳过/重访；`Space`/`Esc` 可改不可空 | UI-SCR-04；`SpeedMeter`；`ONB-T09`、`FHE-T10` |
| **ONB-05** 三下，多一个活物 | 三下，多一个活物 / `.05.title`（Three Clicks to Life） | 提示卡 + 底栏「投放」主按钮高亮 + 合法格淡绿预览/非法格红色 `Refused(NotOnLand)` | ONB-04 完成（或已打开「投放」组） | `Receipt::Applied`（`spawn_person`/`spawn_herd` 任一）且 HUD 名册/生物计数增加 | 「三下，多一个活物」/「点「投放」→ 选「人」或「动物」→ 点一块陆地。三下之内，一个新生命就出现在世界上。」/「投放 → 人/动物 → 点陆地」 | 可跳过/重访 | UI-SCR-05 投放组；`ONB-T01`、`ONB-T15`、`FHE-T04` |
| **ONB-06** 看看它在做什么 | 看看它在做什么 / `.06.title`（Watch Them Live） | 提示卡 + 新个体选中环 + 「跟随」按钮高亮 + 提示条示例 | ONB-05 完成且新个体存在 ≥1 s | 悬停提示条出现在新个体上 ≥0.5 s，或 `follow` 激活且观察到其 `reason` 变化 ≥1 次 | 「看看它在做什么」/「把鼠标停在它身上，或按 F 跟随。它会饿、会找吃的、会躲开危险——原因都写在提示条里。」/「悬停看提示 · F 跟随」 | 可跳过/重访 | 11 §2.5/§3.4；`OE-01`；`ONB-T17`、`FHE-T06` |
| **ONB-07** 第一次神力：下雨 | 第一次神力：下雨 / `.07.title`（Your First Power: Rain） | 提示卡 + 底栏「神力」组高亮 + 「天气」分类展开、「降雨」首格高亮 + tooltip | ONB-06 完成（或已打开「神力」组） | `Receipt::Applied` 且 `Fact::PowerUsed{power: rain}` 恰 1 条（失败重试不计） | 「第一次神力：下雨」/「点「神力」→「降雨」→ 点或拖过一片土地。松手前你会看到范围与影响人数。」/「神力 → 天气 → 降雨 → 点地图」 | 可跳过/重访 | UI-SCR-05；`ONB-T22`、`T-PW-01…03`、`FHE-T05` |
| **ONB-08** 看懂预览与撤销 | 看懂预览与撤销 / `.08.title`（Preview and Undo） | 提示卡 + 预览圈四件套 + 撤销按钮与 `Ctrl+Z` 键帽高亮 | ONB-07 完成 | 出现 1 次 `Receipt::Undone`（`Undo(n)`）或 `Fact::PowerUndone` 投影 | 「看懂预览与撤销」/「红色表示落点不合法；圈里的数字是会影响多少格。施放后按 Ctrl+Z 可以撤销刚才的编辑。」/「Ctrl+Z 撤销 · 失败会写原因」 | 可跳过/重访 | 11 §7.5；`ONB-T15/16`、`FHE-T12` |
| **ONB-09** 灾害与救援 | 灾害与救援 / `.09.title`（Disaster and Rescue） | 提示卡 + 「灾变」分类高亮「地震/引火」+ `warn` 红色预览；施放后高亮「治愈/丰饶/降雨」 | ONB-08 完成；若 `DoomRun` 活跃则自动隐藏 | 600 tick 窗口内先 1 次灾变类 `Applied`（`quake/fire/volcano/flood/meteor/tornado/locust` 任一）后 1 次救援类 `Applied`（`heal/abundance/rain/fund`） | 「灾害与救援」/「试一次地震或引火，然后暂停看看：有人受伤、房屋受损。再用治愈或降雨帮他们一把。」/「灾变 → 地震/引火 → 暂停查看 → 治愈/降雨」 | 可跳过/重访（允许跳过，不强制步骤） | 21 §4.2-C/D；`OE-02`；`ONB-T16`、`FHE-T06` |
| **ONB-10** 龙来了 | 龙来了 / `.10.title`（Here Be Dragons） | 提示卡 + 「召神话生物」高亮（`icon_power_summon_myth`）；默认 `red_dragon`；龙出现后高亮状态提示与观察器入口 | ONB-09 完成（或已打开「生物/文明」分类） | `Fact::MythSummoned{species: red_dragon}` 且观察器打开过该神话，或已跑 `first-accident` | 「龙来了」/「召一条赤龙。按空格暂停，点开它：它在盘旋、休息、觅食、追逐、进食，还是会离开？龙会记住谁惹过它。」/「召神话生物 → 赤龙 → 暂停 → 点开它」 | 可跳过/重访（V0 可跳过） | 21 §5.4；`OE-02`；`T-MY-*`、`ONB-T17` |
| **ONB-11** 时间会记住一切 | 时间会记住一切 / `.11.title`（Time Remembers） | 提示卡 + 速度条 `2`/`3` 键帽 + `T` 时间轴/编年史入口高亮 + 存档按钮高亮 | ONB-10 完成 | 使用过 ≥2× 倍率、打开过时间轴面板、且触发过 1 次手动存档或看到自动存档提示（`Fact::Saved`/UI 事件） | 「时间会记住一切」/「把时间拨到 5×，让世界自己走一会儿。按 T 打开时间轴，看看编年史记下了什么。顺手存个档。」/「2×/5× · T 时间轴 · 存档」 | 可跳过/重访 | UI-SCR-08/09/12；`DA-06`；`ONB-T09/18`、`FHE-T13/15/16` |
| **ONB-12** 世界交给你了 | 世界交给你了 / `.12.title`（The World Is Yours） | 提示卡（两个按钮：「打开帮助」「开始自由玩耍」）+ `F1` 键帽高亮 | ONB-11 完成 | 点击「开始自由玩耍」/关闭卡片 → `Done` 并写本地偏好 | 「世界交给你了」/「教学到此为止。按 F1 随时查帮助；想再看一遍，可在帮助里重新打开教学。去造你的世界吧。」/「F1 帮助 · 帮助页可重开教学」 | 终步；`skip` 不适用 | UI-SCR-14/15；`ONB-T04/10`、`FHE-T13` |

### 2.3 可选延展卡 ONB-E1…ONB-E4（不计入 12 步主链；覆盖读档/事件/回放/首个故事）

> 说明：ONB 稿 12 步只串「投放→观察→神力→撤销→时间/历史→帮助」；本表补齐父任务要求的「读档、看事件中心、回放（若已可用）、发现首个故事」，全部**可选、可跳过、非模态、只读、V1+ 启用**，不改变 `ONB-01…12` 编号与计数。

| 编号 | 标题（中 / key） | 引导方式 | 触发条件 | 完成判定（只读） | 示例文案（标题 / 正文 / 提示） | 跳过/重访 | 对应页面/测试 |
|---|---|---|---|---|---|---|---|
| **ONB-E1** 读档续玩 | 读档续玩 / `ui.onboarding.ext.load.title`（Load and Continue） | 提示卡 + 暂停菜单/主菜单「读取」按钮高亮 | 首次完成手动存档后，或首次从主菜单点「读取/继续」 | 读档回到保存 tick 且 `world_hash` 与保存时一致（`DA-06`）、世界非空（人物/地形/冷却/事件在） | 「读档续玩」/「退出再进来，点「继续」或「读取」就能回到刚才那一刻——人、事、火都还在。」/「主菜单 → 继续 / 读取」 | 可跳过；设置里「重新打开教学」可重访 | UI-SCR-02/12；`ONB-T18`、`FHE-T16` |
| **ONB-E2** 事件与通知中心 | 事件与通知中心 / `ui.onboarding.ext.events.title`（Events & Alerts） | toast 露出 + 提示卡 + 顶栏未读徽标/`N` 键帽高亮 | 首次出现优先级 ≥4 的 toast 后（灾害/神话/战争/饥荒类） | 打开通知中心（`N` 或点击徽标）且点击 1 条事件 ≤3 次点击定位到地图/tick/当事人 | 「事件与通知中心」/「重要的事会在这里排队。按 N 打开，点一条就能跳过去，看看是谁、在哪、为什么。」/「N 通知中心 · 点一条跳转」 | 可跳过/重访 | UI-SCR-17；`OE-02`、`FHE-T08` |
| **ONB-E3** 时间轴回放 | 时间轴回放 / `ui.onboarding.ext.replay.title`（Replay） | 提示卡 + 时间轴抽屉高亮 + `[`/`]` 键帽 | ONB-11 完成且回放/时间轴功能 `enabled`（否则整卡不显示，不出现死按钮） | 拖动 scrub 或 `[`/`]` 跳到上一个关键帧并「返回实时」成功（只读；回放中神力/投放禁用） | 「时间轴回放」/「按 T 打开时间轴，拖回去看看刚才发生了什么；看完点「返回实时」。」/「`[`/`]` 关键帧 · Esc 返回实时」 | 可跳过/重访；功能未启用时隐藏 | UI-SCR-08；`DA-25…28`、`FHE-T15` |
| **ONB-E4** 第一个故事 | 第一个故事 / `ui.onboarding.ext.story.title`（Your First Story） | 故事卡提示卡 + 编年史「故事」分栏高亮 | 出现首张可读 `StoryCard`（`StoryPattern` 命中；V1+；无故事时不显示） | 打开该故事卡并点「跳转地图」/「引用事件」，≤3 次点击定位到 `cited_event_ids` | 「第一个故事」/「编年史替你记下了一段故事：点开它，能查到每个当事人和那一刻的地图。」/「故事卡 → 跳转地图 / 引用事件」 | 可跳过/重访 | UI-SCR-09/30；`T-HS-*`、`FHE-T15` |

### 2.4 教学状态机（视图层伪代码，与 ONB 稿 §3.4 一致）

```text
OnboardingState { current: OnbId, status: Pending|Active|Done|Skipped, skipped_all: bool, reopen_count: u32 }
每帧（UI 线程，只读视图事件）：
  if status == Pending and trigger(step) { status = Active; show_card(step); highlight(step.ui) }
  if status == Active and complete_when(step, view_events) { mark Done; advance(); save_profile() }
  if user.skip_step() { mark Skipped; advance(); save_profile() }
  if user.skip_all()  { skipped_all = true; status = Skipped; save_profile(); toast(ui.onboarding.skipped_hint) }
  if user.reopen()    { current = ONB-01; status = Pending; skipped_all = false; reopen_count += 1; save_profile() }
// 不变量：不调用任何 Command；不写 World；不改变 world_hash；提示卡/toast 不拦截点击；不冻结世界。
// 脚本：wb_app --play onboarding_full.ron 走完 ONB-01…ONB-12（ONB-T17）；末态 onboarding_step_reached=12。
```

---

## 3. 首个可观察“活着”的证据：当前 main 的真实系统 + 最小演示路径（无假 demo）

### 3.1 当前 main（`f888a23`）真实存在、可产生可观察活动的系统

| 系统（main 已有） | 可产生的真实可观察活动（数据级） | 现状 / 缺口 | 依赖任务（依赖名） |
|---|---|---|---|
| `wb_world::gen`（17 步，`85801d1`） | 512²/1024²/2048² 真实地形：大陆/山脉/河流/湖泊/海岸/群岛；26 生境（16 陆地 + 10 水/冰）；`GenStats.{biome_cells,land_cells,tree_cells,fish_cells,ore_cells,rivers…}`；森林/植被/矿/鱼分布；`ClimateGrid` 粗格气候、雨影、土壤、站点；确定性 `content_hash`（金值种子 135/3271） | **已在 main**；无窗口绑定、无火种布置、无 150 周期 spin-up（仅有植被预热松弛 `enable_prewarm`/`prewarm_passes`）；`wb_headless` 无 `gen`/`map-preview` 子命令；1024² 实测 release ≈695.5 ms（V0_PLAYABLE_SLICE §2.1）→ 需 Loading 封面吸收 | `V0-05`（bootstrap/火种）、`m1-gen-spinup-preview` / T-next-03、`V0-08`（`wb_headless gen/map-preview`）、`V0-10`（真实地形渲染绑定）、`i5-first-screen`（WIP）、`i6-real-assets-a1`/`i5-atlas`（图集） |
| `wb_world::edit`（`d422a0c`） | 19 种 `EditOp`、`EditLog`、脏块/影响、`rehydro` 局部重算（编辑后地形/河流变化） | 已在 main；尚未由 UI/神力调用（需 `PowerService` → `EditState` 接线） | `V0-07`（神力点燃/水域编辑）、`i6-powers-handlers`、`i3-m2-climate`（T-next-04） |
| `wb_world::elem`（6 元素稀疏层） | 火/水等活跃块状态、`HeatSources`/`water`/`Burns` 三接口（可驱动火蔓延/水/燃烧） | 已在 main；**未接进 sim 调度**，无运行期火/水（2a/2b 缺） | `i3-m2-climate` / T-next-04、`V0-07` 最小火/湿、`i6-wx`（合入后替换） |
| `wb_world::eco`（暖层 `EcoDynamic`） | 生成期生态初值（`eco_blocks_allocated`）；运行期 `step_ecology`（PFT/NPP、放牧、演替）在分支 | 运行期在 `feat/i6-eco`（P1×3 待裁，未合）；与 41 物种内容双源 | `i6-eco` 修复合入、`V0-06`（fauna/行为）、`i3-m2-climate` |
| `wb_sim::life`（`e557e4f`） | `Roster`/`Person`（需求/健康/死亡/情绪/关系）、`Household`/`Family`、`tick_life`：饥饿→进食、情绪脉冲、婚配/生育/迁居/分家/继承等 `LifeEvent`、死亡；双实例 10,000 tick 逐字节一致 | 已在 main；**Person 无姓名**（G-09）、无移动/寻路接线、`LifeEvent` 无人消费写 `EventLog`、无开局生成、食物 custody 占位 | `V0-05`（火种 bootstrap）、`V0-06`（动作/原因/目标 + 移动）、`V0-17`（事件生产者）、`i3-m5-custody-jobs-build` |
| `wb_sim::ai`（`a74f142`） | 效用打分、数据驱动 Job 规则（40 条 const）、`JobBoard`/claim、`MacroLife`、`planning_phase_step` | 已在 main；未绑定 `Roster`/世界/路径；无 Phase Move 执行；无对外「动作/原因/目标」 | `V0-02`（SimSession 8 阶段映射）、`V0-06`、`arch-sim-composition-root` |
| `wb_sim::econ`（`68ad7c2`） | T0 库存池/配方/派单、T1 Q12 市场、T2-lite 商队、T3-lite 税/国库/稳定度 `step_economy` | 已在 main；独立状态未与聚落/生活绑定（V0 可不接） | `V0-02`、V1 阶段接入 |
| `wb_sim::poli`（`6164961`） | 聚落/领地/政权/外交/战争/迁徙（`PoliWorld`） | 已在 main（数据级）；未接视图/`Roster` | V1 接入；`V0-02` 可选 |
| `wb_sim::story`（`4d45329`） | `EventLog`/`HistoryEvent`、`ChronicleIndex`（五级/晋升/十年裁剪）、`ObserverView`（1 跳）、重要性/`salience`、`StoryPattern` 12 模式 → `StoryCard`、`tick_story` | 已在 main（58 测试）；**无事件生产者**（life 出生/死亡、神力、天气/灾害均未写 `EventLog`）；`ChronicleView` 端口未定义；模板文案在未合 `lore/` | `V0-17`（事件生产者 + `SimChronicle`）、`V0-01`（`chronicle` 契约）、`i5-ui-panels-inspector`（编年史 UI） |
| `wb_path`（`a7c7d46`） | `PassGrid`/CSR/`A*`/流场/`PathQueue` | 已在 main；无调用方（个体不移动） | `V0-06` |
| `wb_save`（`1736fc8` + `f888a23` timeline） | TOC/段 0–22/18A 地形 RLE/18D/`world_hash`/`StateHash`/`HashCadence`/NWRP 回放/`timeline`（`KeyframeIndex`/`TimelineScrubber`/书签/因果链） | 已在 main；**只编码地形 + `TestEntity` + 最小 `EventRecord`**；真实 `Roster`/`Life`/`Econ`/`Ai`/`Story` 未编码；`SaveSectionProvider` 零实现；自动存档未接时间轮 | `V0-03`（会话存档往返 `DA-06`）、`i6-realdriver` 合入、`V0-12` 存档面板 |
| `wb_render`（`4122a55` + `5bc164b`） | 像素相机/连续缩放/裁剪/48B 实例/排序/合批/LOD/光照契约/64 色板/动画帧表/图集元数据/`audio` 270 cue/AudioDirector（数据）/WGSL 文本 | 已在 main；WGSL 未在 Bevy 接入、无真实图集/字体/音频资产、`BIOME_BASE_COLORS` 占位 | `i5-first-screen`（WIP 渲染绑定）、`i6-real-assets-a1`（A1 资产）、`i5-ui-hud-toolbar` / `i5-ui-panels-inspector`、`i6-audio-kira` |
| `wb_app`（I0+I5 骨架） | `DemoWorld`（128×128 程序化假世界、160 假实体）+ 程序化 512² 图集；`bevy_view`（默认关）一次性 spawn 991 Sprite 截图 `tests/screenshots/i5_wbrender.png` | **不是真实世界**（G-02）；无主循环/输入/bevy_ui/字体/中文/存档/音频；无 `wb_sim`/`wb_save` 依赖 | `V0-09…V0-12`（`feat/i5-first-screen` WIP：`app_shell.rs`/`scene.rs`/`session.rs`/`state.rs`/`atlas.rs`/`raster.rs`/`tour.rs`/`ui/`）、`arch-sim-composition-root` |
| `wb_headless`（`d99793a`） | `scenario`/`bench`/`version`/`list` + `ScenarioFile`/`SimDriver`/`ToyDriver`/`MetricsReport` | 仅 ToyDriver；无 `gen`/`map-preview`/`validate-content`/`longrun`/`--eco-run`；`feat/i6-realdriver` worktree 有未提交 WIP（未合/未审） | `V0-08`、`i6-realdriver` 合入、`i6-v0-slice` |

**诚实结论**：截至 `f888a23`，**`wb_app` 里看不到真实世界的任何活动**（窗口只画 `DemoWorld` 的 128×128 程序化地形与 160 个假实体，程序化图集）；`wb_sim` 各业务模块彼此独立、没有统一 `Simulation`/`GameSession` 装配；`wb_headless` 只有 ToyDriver；`content/`、`i6-wx`、`i6-eco` 未合 main；无 `PowerHandler` 实现。因此**当前 main 不能诚实展示任何“活着”画面**；下面的最小路径是「每步都来自真实系统、无硬编码演示数据」的**待合路径**，并逐环节标注依赖任务。

### 3.2 “无假 demo”最小演示路径（生成 → 看到地形 → 植被/聚落分布 → 时间推进 → 点燃 → 火势/生物反应 → 编年史）

| 步 | 玩家所见（真实系统来源） | 依赖任务（依赖名/现状） | 判定（可观察信号） |
|---:|---|---|---|
| 0 | 双击 `wb_app` → 启动/主菜单 → 新世界（预填 1024²/3271/火种/初火界）→ Loading → 首帧 | `V0-08/09/11/12`；`feat/i5-first-screen`（WIP，未提交）；`i5-ui-hud-toolbar`（T-next-09）；`arch-sim-composition-root`（空） | 可交互 ≤3 s（PB-02）；无黑屏；中文可读；Loading 不冻结 |
| 1 | 真实地形与生境（`wb_world::gen` 的 `WorldMap` 16B/格 + `GenOutput`） | gen 已在 main；`V0-10` 渲染绑定（`SimView` 替换 `DemoWorld`）；`i6-real-assets-a1`/`i5-atlas` 真实图集（≥12 类生境可辨、≥2 变体）；`i6-worldgen` 已合 | 首帧 1 s 内出现地形；≥8–12 类生境可辨；`content_hash` 与 `wb_headless` 一致 |
| 2 | 植被/河湖/聚落分布：`GenStats.tree_cells/fish_cells/river_cells/biome_cells` → 树/水/矿/鱼→ 火种聚落（2–4 处×3–6 户×2 成人） | `V0-05` bootstrap（火种布置，`GenOutput.sites`）；`m1-gen-spinup-preview` / T-next-03（`spin_up_cycles=150`、`presim_ticks=800`）；`i6-content` 合入（`content/` 26 群系/41 物种）；`wb_sim::life` 已在 main | 首屏可见火种聚落与 ≥1 名具名成人；`display_count_equals_roster` |
| 3 | 时间流动与生物活动：`tick_life`（饥饿/情绪/生活事件）+ `ai` 决策 + 移动（`wb_path`）+ `anim` 10 fps 帧 | `V0-02`（`SimSession` 聚合 `WorldMap`+`LifeState`+`AiState`+`StoryState`+`wx`/`ecol` + 8 阶段映射；`arch-sim-composition-root`）；`V0-06`（`fauna`/人动作/原因/目标 + `PassGrid` 移动 + 姓名）；`V0-17` 事件生产者；`i6-eco`/`i6-wx` 合入 | 1× 下 50 tick 内 ≥1 个可见动作切换；观察器可读「动作/原因/目标」 |
| 4 | 点击点燃（神力）：预览圈 → `PowerService` → `EditOp`/火状态 + 火蔓延（`SPREAD_LUT`+风+湿度）→ 粒子/烟/焦土 → `Receipt::Applied` → `Fact::PowerUsed` → 编年史条目 | `i6-powers-handlers`（空）；`i6-wx` 合入（天气/灾害 FSM；P1×2 待修）；`i6-content`（`powers.ron` 52 条 + `PowerId↔PowerDef.id` 映射，V0-04）；`V0-07`；`i3-m2-climate`（火/湿 2a）；`V0-10` Fx 粒子；`V0-17` | 3 次点击内 `Receipt::Applied`；5 tick 内火格/湿度变化可见；toast/音效；事件入 `EventLog` |
| 5 | 火势与生物反应：火蔓延/烟/焦土、受伤/死亡/逃散、`LifeEvent`、`Hazard` 状态、救援（雨/治愈） | 依赖 `V0-06`（fauna 逃散、健康）、`i6-wx`（Hazard FSM）、`i6-eco`（放牧/演替）或最小 2a；`i3-m5-custody-jobs-build`（建造受火损，V1） | 观察到 ≥1 个生物反应（逃/伤/死/被浇灭）；观察器可查原因 |
| 6 | 事件进编年史：`WorldCreated`/`PowerUsed`/`WeatherChange`/`HazardStarted`/`Birth`/`Death` → `HistoryEvent` → `ChronicleIndex` → 编年史 UI/toast（`N` 通知中心） | `wb_sim::story` 已在 main；缺生产者 → `V0-17`（`SimChronicle` 实现 `ChronicleView`、`tick_story` 进 Phase Event）；`i6-story` 已合；`i5-ui-panels-inspector`（UI-SCR-09/17）；`V0-01` `chronicle` 契约 | 进入世界 ≤60 s 内编年史 `recent()` 非空且含 ≥1 条可读条目（FHE-T08）；点击 ≤3 次定位 |
| 7 | 存读档续跑：save@120 → 退出 → 继续 → 续跑到 240 与连续跑 `world_hash` 一致（`DA-06`） | `wb_save` 已在 main（只存地形+TestEntity）→ `V0-03`（真实段编码 5/7/8/11/14/16/18A/18D + `SaveCodec` + 自动存档时间轮 `SYS-0078`）；`V0-12` 存档面板（UI-SCR-12） | `DA-06` 逐字节一致；读档后人物/地形/冷却/事件在；存档 ≤8 MiB@1024²（NFR-15） |
| 8 | 新手引导与提示：`ONB-01…12` 提示卡/高亮 + 20 条 toast + 50 条帮助 + 29 键位 | `i6-onboarding-l10n-a11y`（T-next-16）/ `i5-ui-hud-toolbar` + `i5-ui-panels-inspector`（T-next-09/10）；`assets/ui/{onboarding,keymap,help,toasts}.ron` 样例→正式（ONB 稿 §11）；`lang/zh_cn.ron`/`en.ron`；`V0-12` | `ONB-T17` `--play onboarding_full.ron` 走完 12 步；`ONB-T05` 教学开关 `world_hash` 一致 |

> **最小可见里程碑（关键路径，引 V0_PLAYABLE_SLICE §4.3）**：`V0-01 → V0-02 → V0-05 → V0-07 → V0-09 → V0-10 → V0-11 → V0-12`（另 V0-03 存档、V0-06 行为、V0-08 RealDriver、V0-13 资产、V0-17 编年史为并行必要支线）。在 `V0-12` 合入前，FHE 的**首屏/S2 段**都不可能出现真实画面。

---

## 4. 验收测试清单（FHE-T01…FHE-T20）

> 规则：`FHE-T*` 是**首小时体验层**测试，不替代 `ONB-T01…ONB-T22`（owner：ONB 稿 §9）；两者并行登记。阈值一律引用 13 §1.3 `PB-01…PB-04`、`PERF_BUDGET.md`、`11`、`26`，不造第二套数字；全部现状 `[未运行]`（无实现可跑）。命令形态：`wb_app --play onboarding_full.ron`、`wb_app --screenshot-script v0`、`wb_app --soak 600`、`wb_headless scenario …`（26 §1.1/§1.4）。
> 状态图例：`[未运行]` = 无实现/无执行记录；`[缺口]` = 依赖任务未合。

| ID | 前置 | 操作 / 输入 | 期望断言（可度量） | 阈值来源 | 挂钩（ONB-T / 26 / 16） | 现状 |
|---|---|---|---|---|---|---|
| **FHE-T01** | 可玩构建（`bevy_view` 默认开或游戏 feature）；无存档/有存档各 1 次 | 双击启动；计时至主菜单可交互（按钮 hover 有响应） | 启动→主菜单可交互 ≤3 s（1024² 默认档，PB-02）；512² 档 ≤1 s（PB-01）；2048² ≤8 s（PB-03）；无黑屏；中文可读；版本/构建戳可见；有存档时「继续」可用、无存档时禁用并给原因 | 13 §1.3 PB-01…04；UI-SCR-01/02 | `ONB-T17` 前置；`EV-DEMO-05`；16 M9（启动/加载）；V0-P01 | `[未运行]` |
| **FHE-T02** | 主菜单；新手预设 1024²/3271/火种 | 点「新世界」→「开始」；记录 Loading 封面首帧、世界首帧、帧间隔 | 确认新世界→真实地形首帧 ≤3 s（PB-02 冷启动预算内；Loading 封面吸收生成，不冻结窗口：连续 UI 帧间隔 ≤33.3 ms 或至少 ≤1 渲染帧；进度文本 125 ms 节流更新；Esc 可取消生成）；世界首帧 3 s 内出现；首帧非纯色块/占位（V0 最低美术） | PB-02；11 §1.5；RENDER-01 | `ONB-T17`；`OE-01`；V0-P02/P03 | `[未运行]`（依赖 `i5-first-screen`/`V0-10/11`） |
| **FHE-T03** | 进入世界首屏；1× 运行 | 不操作，观察 5 s；读 HUD 与名册；悬停最近成人 | 首帧 5 s（50 tick）内屏幕内 ≥1 名具名成人完成 ≥1 次可辨动作（移动/采集/建造/生火）；HUD「人口/生物」== 名册派生（`display_count_equals_roster`）；首帧截图 `docs/evidence/screens/fhe_first_frame.png` 入仓；相机落在河谷最近火种一户旁（近景 ≥16 px/格） | 01 P4；ONB §2.3；11 §3 | `OE-01`；`EV-DEMO-01`；16 M9（首小时门）；V0-P03/P06 | `[未运行]` |
| **FHE-T04** | 全新档 1024²/3271 火种 | `wb_app --play`：底栏「投放」→「人」→ 点合法陆地（3 次点击）；另做落水反例 | 3 次点击内 `Receipt::Applied`；1 tick 内新 `PersonId` 出现于名册与提示条；`display_count_equals_roster` 通过；落水 → `Refused(NotOnLand)` + toast 原因 + 不扣冷却、不写 `History` 根（5 tick 内） | ONB §1.5；21 §4.1/§4.7 | **= `ONB-T01`**；`T-PW-01`；V0-P08；16 M9 首小时门 | `[未运行]` |
| **FHE-T05** | 全新档；`powers.ron` 已加载；雨可用 | `wb_app --play`：底栏「神力」→「天气」→「降雨」→ 点/拖地图（3 次点击） | 预览显示命中/范围/影响估算；松手 `Receipt::Applied` 且 `Fact::PowerUsed(rain)` 恰 1 条；5 tick 内出现可见后果（`moist` 变化/火被浇灭/雨粒子）；`pwr_rain_start` 音效（或 `--audio-null` 记录）；`T-PW-01…03` 通过 | ONB §1.5/§9；21 §4.1/§4.6/§4.7 | **= `ONB-T22`**；`T-PW-01…03`；V0-P08；16 M9 首小时门 | `[未运行]` |
| **FHE-T06** | 全新档首屏 | 口径 B 三步：①确认首屏（FHE-T03）；②神力→点燃或降雨→点地图（≤3 次）；③推进 ≥50 tick 或点选/跟随一个生物（1–2 次） | ① 首帧 5 s 内见活动；② 5 tick 内世界状态改变（火格数/湿度/生物反应）且 1 tick 内 toast/回执；③ 50 tick 内 ≥1 个生物/生态状态变化（移动/觅食/躲雨/灭火/健康或饥饿）可在观察器或编年史读到；全程 ≤3 个操作组、无二级设置、无文字输入、无帮助 | ONB §1.5；V0-P06/P08；21 §4 | `ONB-T01/T22`；`OE-01`；`EV-DEMO-01`；16 M9 首小时门 | `[未运行]` |
| **FHE-T07** | 世界运行中；UI/提示条/toast 可用 | 分别做 10 次合法 + 10 次非法操作（投放/神力/选择/工具栏） | 合法：≥2 种反馈（预览/回执 toast/音效/世界变化）；非法：`RefuseReason` 人类可读文案 + 红色预览 + 不改 `world_hash`；从上一次输入到可见 UI 更新 ≤1 帧或 ≤125 ms（HUD 节流内）；0 次「点了没反应」 | 11 §1.5/§2.2；ONB §1.1「不空转」；21 §4.1 | `ONB-T15`；V0-P08；16 M9 | `[未运行]` |
| **FHE-T08** | 全新档进入世界；`--no-llm` 默认；编年史/事件流接线完成 | 1× 下运行 60 s（600 tick）或 5× 等量；读取编年史/事件流；点击首条 | 60 s 墙钟内 ≥1 条玩家可读编年史/事件（世界创建/第一场雨/出生/死亡/天气/灾害任一），带 tick 与地点，≤3 次点击定位地图/个体；模板 fallback 渲染无裸 key；无 LLM 也可读 | 22 章；ONB §7.3；11 §3.3；`V0-17` | `ONB-T19`；`T-HS-*`；`EV-DEMO-01`；16 M9（编年史） | `[未运行]`（依赖 `V0-17`） |
| **FHE-T09** | 可玩构建；默认 1024² | 运行首次 60 s + `--soak 600`（10 min，1× 混合 2×/5×/10×） | 零 panic、零卡死；帧间隔 P99 ≤33.3 ms（集显下限 ≥30 FPS 口径；独显 ≥60 FPS / 16.6 ms）；无单次卡顿 >200 ms；UI ≤1 ms/帧；模拟单步 P95 ≤4 ms/≤8 ms P99（1024² PB-02）；RSS ≤512 MiB@1024²；`soak` 输出 JSON 指标入仓 | 13 §1.3 PB-02、§7 RENDER-01/02；NFR-11/14 | V0-P14/P15；V0-18；`EV-DEMO-05` | `[未运行]` |
| **FHE-T10** | 进入世界；速度条可用 | 按 `Space`、`.`、`1`、`2`、`3`（`--play` 与手动） | 暂停后 `display_time` 不前进、UI 仍可操作；`. ` 走 1 tick 并保持暂停；1/2/5× 与 `SpeedMeter` 实测一致；不出现 4× 档；暂停切倍率后恢复正确 | 01 U5；11 §1.4/§7.3；ONB §6 | `ONB-T09`；`space_pauses_and_dot_steps`；V0-P04；16 M9 | `[未运行]` |
| **FHE-T11** | 世界运行中；至少 1 名成人 | 悬停一名成人 80 ms；左键点选（≤2 次点击打开观察器）；读首屏七问 | 80 ms 内出现提示条「姓名 · 动作 · 原因」；观察器首屏七问有值（姓名/性别/年龄/动作/原因/目标/健康/位置）；不泄漏个体未知信息（`belief_never_leaks_to_agent`）；`F` 跟随生效 | 11 §2.5/§3.1/§3.7；ONB §3 ONB-02/03 | `ONB-T17`；`OE-02`；`R-07`；V0-P07；16 M9 | `[未运行]` |
| **FHE-T12** | 已施放 1 次可撤销神力（雨/点燃等） | 按 `Ctrl+Z`；再 `Ctrl+Y` | `Ctrl+Z` → `Receipt::Undone` + toast「已撤销：{power}」+ 世界回到施放前 revision（12 §9 页历史）；冷却不误扣；`Fact::PowerUndone` 1 条；重做恢复正常 | 12 §9；11 §7.5；21 §4.5 | `ONB-T16`；`T-PW-06`；`undo_redo_ui_reflects_receipts`；V0-P08 | `[未运行]` |
| **FHE-T13** | 全新本地偏好；新手预设；`onboarding.ron` 已加载 | `wb_app --play onboarding_full.ron` 走完 ONB-01…ONB-12；再测「跳过全部」→ `F1` →「重新打开教学」 | 每步 ≤3 次点击完成（09/10 允许跳过）；末态 `onboarding_step_reached=12`；`F1` 重开回到 ONB-01 且世界不重开/不丢进度；跳过立即生效且不写世界；教学开/关跑 2,000 tick `world_hash` 逐字节一致；本地偏好持久化（读档后仍保留）；不出现 Mod/LLM/联机/脚本关键词 | ONB §3/§9；11 §2.2 | **= `ONB-T17` + `ONB-T04/05/06`**；`OE-01`；`first-minute` 截图入 `docs/evidence/screens/`；16 M9 首小时门 | `[未运行]` |
| **FHE-T14** | 完整内容/场景可用 | 跑 `v0_slice`/`first-minute`/`first-accident`/`first-year`/`onboarding_full`；两次生成新手预设 | 全部走正式 `wb_app`/`wb_headless` 入口（禁私有构造器）；新手预设 1024²/3271/火种/初火界/预热 150/presim 800 两次 `content_hash` 一致；`gen_params` 含 `spin_up_cycles`、`gen_version`；火种 2–4 处×3–6 户×2 成人 | ONB §2/§9；16 V0；26 §1.4 | `ONB-T20`；`OE-01…03`；`EV-DEMO-01`；16 M9/V0b | `[未运行]` |
| **FHE-T15** | 进入世界 30 min（墙钟，含暂停） | 脚本化走查：切 2×/5×、按 `T` 打开时间轴/编年史、手动存档 1 次、观察自动存档提示、查看 HELP | ONB-11 完成判定通过（用过 ≥2×、打开过时间轴、触发过 1 次手动存档或看到自动存档提示）；编年史非空；时间轴回放（若可用）scrub/`[`/`]`/返回实时成功，回放中神力/投放禁用；自动存档只在游戏时间轮触发（`SYS-0078`） | ONB §3 ONB-11；12 §6；13；`DA-25…28` | `ONB-T09/18`；`T-HS-*`；UI-SCR-08/09/12；16 M9 | `[未运行]` |
| **FHE-T16** | 教学进行到 ONB-05 后 | save@N → 退出 → 继续/读取 → 续跑 400 tick | 读档回到同一 tick 且世界非空（人物/地形/冷却/事件日志在）；读档续跑与连续跑 `world_hash` 一致（`DA-06`）；教学状态不随存档回退/前进；1 字节损坏 → `ChecksumMismatch` 且原档不变、不继续运行；存档 ≤8 MiB@1024² | 12；NFR-15/33/38；ONB-T18 | `ONB-T18`；`DA-06`；`FT-07/08/15`；V0-P11/P12；16 M9 | `[未运行]`（依赖 `V0-03`） |
| **FHE-T17** | 可玩构建（M9/V0b 前）；≥5 名首次接触测试者 | 5 人可用性脚本（≤30 min/人，见下）：①3 点击见活 ②开观察器读原因 ③施放雨并撤销 ④找到编年史 ⑤存档读档；记录卡点/困惑 | 成功标准：≥4/5 在 5 min 内完成 ①–③；≥4/5 无需帮助完成 ④；≥3/5 在 15 min 内完成 ⑤；无测试者因困惑在 1 min 内退出；产物 `docs/evidence/walkthrough/fhe_5p_YYYYMMDD.md`（含失败/困惑信号与改进项） | ONB §1.1/§9；GAME_DEV_REQUIREMENTS PLY-30；G-8 | V0-P（审校）；PLY-30；`ONB-T17` 补充 | `[未运行]`（G-8 未执行） |
| **FHE-T18** | `AudioDirector` 接入；`--audio-null` 可用；有/无设备各 1 次 | 施放雨/点燃、点击 UI、出生/死亡；对比 `--audio-null` 与开音频 | 有音频时：UI/神力/事件触发对应 cue（`ui_confirm`/`pwr_rain_start`/`ui_notify` 等，AUDIO_PLAN §4）；`--audio-null` 与开音频 `world_hash` 一致；无音频设备/关音频静默降级不报错；关键信息不依赖唯一音频通道（toast/字幕可读） | AUDIO_PLAN §4/§5/§6；AUD-02/13/21 | `AUD-T10/13/14`；`--audio-null`；16 M9（音频接口就位） | `[未运行]` |
| **FHE-T19** | 六视口 × 字号 100/125/150%；减少动效/色盲/重绑/IME 场景 | 走查教学卡/提示条/toast/帮助；重绑 `panel.power`；IME 组合态按 `H` | 六视口不溢出/不重叠/不截断/无裸 key；正文对比度 ≥4.5:1、非文字 ≥3:1；deuteranopia/protanopia 下 toast 类别仍可分；减少动效无镜头平滑/脉动；重绑生效并持久化；IME 不触发快捷键；焦点环可见；触控目标 ≥44×44 px | 11 §6.2–6.4；ONB §8；WCAG 2.1 | `ONB-T08/12/13/14`；`ART-T36`；`hud_does_not_overlap_in_six_viewports`；V0-P13 | `[未运行]` |
| **FHE-T20** | FHE-T01…T19 全部可执行 | 汇总运行；产出 `metrics.json`/截图/walkthrough/审校报告 | M9 首小时门：`FHE-T01/02/03/04/05/06/08/09/13/16` 全过（或按主进程门控裁决登记）；`ONB-T01…T22` 同批；`wb_app --play onboarding_full.ron` 退出码 0 且 metrics 含 `onboarding_step_reached=12`、`first_click_to_alive_ms`、`first_power_feedback_ms`、`first_chronicle_s`、`soak_fps_p95`、`soak_step_p95_ms`、`peak_rss_mib`；`docs/evidence/screens/fhe_first_frame.png` 入仓；独立可玩性审校 PASS | 16 M9/V0b；D40 真可玩闭环；01 §8.2 V0 | `ONB-T17`；`EV-DEMO-01`；`OE-01`；V0-P01…P18 | `[未运行]` |

**FHE-T17 5 人可用性脚本（执行模板，待执行）**：

1. **招募与准备**：5 名首次接触本作玩家（≥2 名非沙盒老玩家；≥1 名轻度玩家）；同一台机器、同一构建、干净用户目录；录像 + 出声思考（think-aloud）；记录 `git_sha`/`data_hash`/`screen`。
2. **任务脚本（每项最多 5 min，超时记「未完成」并问原因）**：
   - T-a：进入世界后，在不看帮助的情况下让世界上多一个你能点到的活物（考核 3 点击见活）；
   - T-b：点开一个人，说出他正在做什么、为什么（考核观察器/原因）；
   - T-c：下一场雨，然后撤销它（考核神力/预览/撤销）；
   - T-d：找到「编年史/事件」并说出第一条记录的时间与地点（考核编年史；不提示 `T` 键）；
   - T-e：保存游戏，退出，再读取继续（考核存档/读档）；
   - T-f（10 min，自由）：说出你这一局最想分享的一件事（考核「故事」/情感目标）。
3. **记录**：每项完成时间、点击次数、是否求助、卡点（截图/录屏时间戳）、原话引用、SUS-lite 5 题（1–5 分：知道下一步 / 看得懂原因 / 反馈及时 / 想再玩 / 会推荐）。
4. **通过标准**：见 FHE-T17 断言行；失败/困惑信号按 §1.3 各段清单归类，写入 `docs/evidence/walkthrough/fhe_5p_YYYYMMDD.md` 与 `INBOX.md`；不通过则调整文案/步序后再测（不降低门槛）。

**与 ONB-T / 26 / 16 的挂钩方式**：

- **对 `ONB-T01…T22`**：FHE-T04 = ONB-T01，FHE-T05 = ONB-T22，FHE-T13 汇总 ONB-T04/05/06/17，FHE-T14 含 ONB-T20，FHE-T16 含 ONB-T18，FHE-T19 含 ONB-T08/12/13/14；其余 FHE-T 为首小时体验层新增（不替代、不重号）。
- **对 26 章**：`FHE-T` 族与 `ONB-T01…T22` 同登记于 26 §2.2/§3.4（建议随 §6 回填）；场景挂 `onboarding_full`（`wb_app --play`）与 `first-minute`/`v0_slice`/`first-accident`/`first-year`（OE-01…03、EV-DEMO-01/02、DA-06、T-PW-01…03、T-MY-*、AR-10/11/17/18）。
- **对 16 章**：M9 卡「首小时/教学」交付与验收增 `FHE-T01…T20` 引用；**M9 必测门**见回填建议 BF-02；V0b 门增「FHE 首小时门」；`FHE-T17` 在 V0b 前完成并回填 `docs/evidence/walkthrough/`（G-8）。

---

## 5. 可玩性风险 / 改进清单（P0 / P1 / P2）

> 视角：仅从 FHE「玩家能不能在 1 分钟内看到活着、5 分钟内完成第一次掌控、30 分钟内产生拥有感」审视现有设计/实现。P0 = 阻塞 FHE 或导致「假可玩」；P1 = 明显削弱 FHE 或验收链断裂；P2 = 打磨/后置。

### 5.1 P0（阻塞首小时闭环）

| ID | 缺口 | 证据/现状 | 对 FHE 的影响 | 建议 |
|---|---|---|---|---|
| **FHE-R01** | **首屏没有真实世界**：`wb_app` 仍用 `DemoWorld`（128×128 程序化假世界 + 程序化图集），无主循环/输入/bevy_ui/字体/中文；真实 `gen` 与渲染绑定未合（`feat/i5-first-screen` 仅未提交 WIP；`V0-02/09/10/11/12` 未合） | `wb_app/src/lib.rs`、`main.rs`；`V0_PLAYABLE_SLICE` §2.1–2.4（G-01/G-02） | FHE-S1 的「首帧看到活着的真实世界」不成立；任何截图为假 demo → 违背 D40 | 优先合 `arch-sim-composition-root`（`GameSession`/`SimView`）与 `i5-first-screen`（`SimView` 替换 `DemoWorld`），删除发布路径的 `DemoWorld`；`i6-real-assets-a1` 并行出真实图集/字体；M9 门禁以 `FHE-T01/02/03` 卡口 |
| **FHE-R02** | **玩家干预反馈链缺失**：`CommandKind` 仅 `Power(PowerOp)`；`PowerHandler` 无实现；`i6-wx` 未合；`i6-content`（`powers.ron` 52 条）未合；无 `PowerService`/冷却/回执/`RefuseReason` 回流/`FxEvent`；无最小火/湿 2a | `wb_api/src/command.rs`；`wb_api/src/power.rs`；G-05/G-12；`i6-powers-handlers` 空 | FHE-S2 的「3 次点击施放神力 → 预览 → 回执 → 5 tick 内可见后果」不成立；FHE-T05/06/07/12 不可跑 | 修 `i6-wx` P1 并合入；`i6-content` 审校合入并修复 `content/` 目录布局；起 `i6-powers-handlers`/`V0-07`（先做 `fire/rain/spawn_person/heal` 4 项 + `resolve` 预览=执行 + `Receipt/RefuseReason`）；补最小 2a 火/湿（`i3-m2-climate`） |
| **FHE-R03** | **世界不会自己动 / 编年史为空**：无 `Simulation`/`GameSession` 组装；`life/ai/poli/story/econ` 各自独立未接 8 阶段；`Person` 无姓名；无动作/原因/目标对外数据；无火种开局 bootstrap、无 `fauna`、无移动（`wb_path` 无调用方）；`content/` 未合；`story` 无事件生产者 | `wb_sim/src/lib.rs`（无 `Simulation`）；G-01/G-04/G-09/G-10；`arch-sim-composition-root` 空 | FHE-S1 的「首帧 5 s 内看到人在动」、FHE-S3 的「意外→因果」、FHE-S4 的「编年史」全部落空；FHE-T03/06/08/11 不可跑 | `V0-01/02`（`wb_api::session` + `SimSession` 8 阶段 → `tick_life`/`planning_phase_step`/`tick_story`）+ `V0-05`（火种）+ `V0-06`（姓名/动作/原因/目标 + `PassGrid` 移动 + 最小 fauna）+ `V0-17`（事件生产者 + `ChronicleView`）；`m1-gen-spinup-preview` 补 150 周期预热 |
| **FHE-R04** | **新世界/启动/教学/存档无页面承载**：UI 页面 0/31；`bevy_ui`/`bevy_text`/`bevy_input` 未启用；无字体/中文/图标；无输入路由/`keymap.ron`；无主菜单/新世界/加载/暂停/存档面板 | `wb_app/Cargo.toml`；`GAME_DEV_REQUIREMENTS` §1（UI 0/31）；`patrol-g` P0 | FHE-S1 的「双击→主菜单→新世界→首帧」、S4 的「存档面板」、ONB 的提示卡/高亮/keymap 均无落地 | `V0-11/12` + `V0-09`（`SessionBridge`/`TickClock`）+ `V0-14`（输入+脚本）；bevy feature 授予表登记；`i5-ui-hud-toolbar`（T-next-09）、`i5-ui-panels-inspector`（T-next-10） |
| **FHE-R05** | **存读档是“假存档”（只存地形 + TestEntity）**：`wb_save` 无真实 `Roster/Life/Econ/Ai/Story/Wx` 段编码；`SaveSectionProvider` 零实现；自动存档未接时间轮；`i6-realdriver` 未合 | `wb_save/src/{container,entities}.rs`；G-03；`V0_PLAYABLE_SLICE` §2.3 #5 | FHE-S4/S5 的「第一次存档→退出→继续」若读回空世界，直接摧毁信任；FHE-T16（=ONB-T18/DA-06）不可跑 | `V0-03`（真实段 5/7/8/11/14/16/18A/18D + `SaveCodec` + `SaveStore` + 自动存档 `SYS-0078`）与 `V0-12` 存档面板；M9 门禁以 `FHE-T16` 卡口 |

### 5.2 P1（削弱 FHE / 验收链断裂）

| ID | 缺口 | 证据/现状 | 对 FHE 的影响 | 建议 |
|---|---|---|---|---|
| **FHE-R06** | **“60 s 首条编年史” vs ONB 稿 B8「22–40 min 才看编年史」的时序差**：ONB §1.4 把「第一条编年史」放在 B8；本稿 FHE-T08 要求 60 s 内已有 ≥1 条可读事件 | ONB §1.4/§1.5；本稿 §1.3/§4 | 若无早事件，玩家前 5 分钟「没有任何被记住的感觉」；若强启编年史面板又打断节奏 | 把「事件存在」（60 s，FHE-T08）与「引导查看编年史」（ONB-11，15–30 min）分离：`WorldCreated`/`PowerUsed`/`Birth`/`Death` 等真实事件从首 tick 起写入 `EventLog`；重要事件以 toast 露出；ONB-11 仍引导打开面板。回填 16 M9 与 26 时写清 |
| **FHE-R07** | **范围口径冲突（V0 不做 12 步教学 vs 16 M9 已把 ONB 12 步列为 M9 交付/验收）**：`V0_PLAYABLE_SLICE` §6.2 #8 写「V0 不做完整教程 12 步/帮助 50 条/无障碍全套（V1 补）」；16 M9（fix-r2-d 后）把 `ONB-01…12`/`ONB-T01…22` 列为 M9 交付与验收 | `V0_PLAYABLE_SLICE.md` §6.2 #8；16 M9；ONB §10.1 | 两套口径会让实现/审校无所适从，FHE 验收门可能被当「V1 才做」而跳过 | 请主进程裁：建议 **M9 必测 = ONB-01…08/11/12 + 简中 + 对比度/焦点/语义/减少动效子集 + FHE-T01…T09/13/16**；ONB-09/10 可跳过、完整英文/50 帮助/伪本地化/字号缩放/全量六视口归 M9 收尾→M10 早期（V0b 关闭前全过）；同步改 `V0_PLAYABLE_SLICE` §6.2 #8 或 16 M9 的文字，二者只能留一个口径 |
| **FHE-R08** | **中后期目标感缺失**：沙盒无 win/lose（设计选择），但 30–60 min 后除自由玩耍外无阶段目标/软目标/成就/故事导演（UI-SCR-30 P1；PLY-29 长线） | 01 §5；`patrol-g` §1；UI-SCR-30 | 玩家「不知道接着做什么」；FHE-S5 的「叙事与分享」没有抓手 | V0/V1 加**只读软目标卡**（视图层、不入档）：如「让营地住满 12 人」「活过第一个冬天」「看到龙一次」；30–60 min 由故事导演（只读）推 1–2 张「值得看的故事」卡；不引入失败条件 |
| **FHE-R09** | **非法操作/拒绝原因与危险预警不完整**：12 个 `RefuseReason` 文案已有（ONB §5.8），但预览红色/原因 toast/`ui_error`+`pwr_refuse` 音效、危险神力 `warn` 与二次确认尚未实现；无 `PowerHandler` 何处拒绝 | ONB §5.8；`ONB-T15/16`；`i6-powers-handlers` 空 | 玩家点错落水/冷却中/太远时「不知道为什么失败」，破坏「不空转」承诺 | `PowerService::preview` 返回 `{命中, 合法范围, affected, RefuseReason}` 并驱动 UI 红色预览+原因+音效；危险神力 `PowerDef.warn` 非空 + 红色预览 + 二次确认；测试 `FHE-T07`/`ONB-T15/16` |
| **FHE-R10** | **教程可能“教成说明书”/未做 5 人可用性验证**：12 步虽非模态，但步序/文案未经过真实玩家验证；G-8 走查未执行 | G-8；本稿 `FHE-T17` | 玩家跳过教学或卡在 ONB-01/02；「3 次点击」指标看似达标但实际找不到按钮 | M9 前做 3 人内测 + V0b 前 5 人走查（FHE-T17），只改文案/步序/高亮，不降标准；步序可先「投放→观察→神力」优先（沙盒玩家 45%）再补 04 时间控制 |
| **FHE-R11** | **音频反馈与字幕未接入**：`wb_render::audio` 数据/状态机在 main，但 `wb_kira_audio` 未接入 `wb_app`（AUD-26 `[缺口]`），无真实 OGG/WAV 资产 | AUD-26；`feat/i6-audio-kira` 空；V0 音频可选 | 「每次点击都有回应」缺听觉通道，首小时偏“静默” | V0 先接 `AudioBackend`（Null + 事件 JSONL，`--audio-null` 确定性）；V1 起 Kira + 首批 ≥6 SFX（`ui_click/ui_confirm/ui_error/pwr_rain_start/birth/death/fire`）+ 1 环境音；关键信息永远有视觉通道（AUD-21 字幕） |
| **FHE-R12** | **本地化/无障碍未实跑**：英文仅 key+示例句（R4 全量）；伪本地化 +30%、字号缩放 150%、色盲、读屏未验；`ONB-T12/13/14` 全 `[未运行]` | ONB §8；GAME_DEV_REQUIREMENTS UI-SCR-26/27 | 英文玩家/色盲/低视力/读屏玩家首小时可能不可用 | M9 先过：对比度 4.5:1/3:1、焦点环、语义树、减少动效、CVD 类别可分（`ONB-T14`）；R4 补全英文/伪本地化矩阵/字号缩放 |
| **FHE-R13** | **“第一次意外”依赖玩家主动施放或赤龙**：ONB-09/10 是可跳过的；若玩家不施放灾变/不召龙，FHE 的「牵挂」节拍（5–15 min）缺失 | ONB §1.4 B6/B7；ONB-T17 允许 09/10 跳过 | 15 分钟前的体验变成“种田/看小人”，缺少情绪高点 | 设计**真实模拟的保底小事件**（如首次出生/第一窝幼兽/一场自然降雨/一小片野火/附近狼群捕鹿），由真实系统产生并经 `EventLog`/toast 露出，不写假数据；不强制教学施放灾害 |
| **FHE-R14** | **文档间口径小冲突（toast 同屏上限）**：ONB §7.1/`ONB-T13` 写「最多同时 3 条」；`GAME_DEV_REQUIREMENTS` UI-SCR-15 写「上限 5 条」 | ONB §7.1；GAME_DEV_REQUIREMENTS UI-SCR-15 | 审校/实现各取一套，测试断言打架 | 请主进程/11 owner 裁一个数（建议按 ONB §7.1/`ONB-T13` = 3 条，优先级 ≥4 停留 6 s；或按 11 新规统一）；同步 `GAME_DEV_REQUIREMENTS` §1 UI-SCR-15 与 ONB §7.1 |

### 5.3 P2（打磨 / 后置）

| ID | 缺口 | 建议 |
|---|---|---|
| **FHE-R15** | 手柄、触控文案细化、宏/快捷键组 | 按 ONB §6.4 留待 v0.1 后，`keymap.ron` 预留 `scope: "gamepad"`；触控文案（单指/双指）随 ONB-01 加载 |
| **FHE-R16** | 帮助页搜索/插图、术语内链 | R4 补；首版 `F1` 8 节 50 条 + 搜索可后置 |
| **FHE-R17** | 教学步序 A/B、完成率遥测 | 仅本地可选统计（默认关、不联网，NFR-41）；以 `--play` 脚本 + 5 人走查替代 |
| **FHE-R18** | 成就/统计/分享截图、回放剪辑 | UI-SCR-24/23 后置；`F2` 截图首版即可 |
| **FHE-R19** | 首小时「多语言混排/截断」边缘 | 按 ONB §8.2–8.3 上限与避头尾规则，CI 用 `ONB-T12` 伪本地化矩阵拦 |
| **FHE-R20** | `FHE-T*` 指标未入 `MetricsReport` | 建议在 `MetricsReport` 追加（不破坏 01 §8.1 必填）：`onboarding_step_reached`、`first_click_to_alive_ms`、`first_power_feedback_ms`、`first_chronicle_s`、`soak_fps_p95`、`soak_step_p95_ms`；由 metrics 子任务评估字段增量（属 14/26 owner） |

---

## 6. 回填建议表（精确建议文本；由后续回填任务统一落盘）

> 说明：本节不改任何在飞文件（`从零开始…/`、`CONTRACTS-R0.md`、`GAME_DEV_REQUIREMENTS.md`）；仅给“目标位置 → 建议插入/修改文本”。现状核对：11/14/16/26 的 ONB/FHE 主回填已由 R2 `fix-r2-d` 完成；下表以**残余缺口 + FHE-T 层**为主。

| 编号 | 目标位置 | 现状 | 建议条目 / 文本（可直接落盘） |
|---|---|---|---|
| **BF-01** | `11-UI与图标设计规范.md` §7.3 / §5.4.2 / §9.4 | ✅ 已回填：`P/I/T/F2`（29 动作）、`icon_power_cancel_hazard`、`ONB-T07`、`M-11-12` | 残余（≤6 行）：① §1.2/§2.5 提示条/吐司条后补一句：「吐司同屏上限 3 条、优先级 ≥4 停留 6 s、同类同目标 5 s 去重、125 ms 节流（`CONTENT_ONBOARDING_TUTORIAL.md` §7.1；`ONB-T13`）；`GAME_DEV_REQUIREMENTS` UI-SCR-15 的“5 条”以主进程裁决为准。」② §9.4 追加：「首小时引导（FHE）走查：`FHE-T01/02/03/06/08/09/17`（`FHE_ONBOARDING_SPEC.md` §4）；教学卡六视口/字号/伪本地化见 `ONB-T12`。」③ §6.3/§6.4 增引用「`ONB-T12/13/14`（减少动效/对比度/色盲/语义树）」。 |
| **BF-02** | `16-里程碑路线图.md` M9 卡验收 + V0b + §1.6 映射 | ✅ M9 已回填「首小时/教学（ONB-01…ONB-12、ONB-T01…ONB-T22）」交付与验收 | 残余（M9 验收段追加 3 句）：「**FHE 首小时门**：`FHE-T01…FHE-T20`（`synthesis/blueprint/FHE_ONBOARDING_SPEC.md` §4）与 `ONB-T01…ONB-T22` 同批验收；M9 必测 `FHE-T01`（≤3 s 可交互，PB-02）、`FHE-T02`（确认新世界→真实地形首帧 ≤3 s，Loading 不冻结）、`FHE-T03`（首帧 5 s 内可见动作 + `display_count_equals_roster`）、`FHE-T04/T05`（=`ONB-T01/T22` 3 次点击）、`FHE-T06`（3 操作“活着”证据链）、`FHE-T08`（进入世界 ≤60 s 首条可读编年史，模板 fallback）、`FHE-T09`（零 panic、无卡顿 >200 ms、1× 帧率按 `TIER-05`/PB-02）、`FHE-T13`（=`ONB-T17`）、`FHE-T16`（=`ONB-T18`/`DA-06`）；任一未过不得宣称 M9/V0b 完成。`FHE-T17`（5 人首小时可用性脚本）在 V0b 前完成并回填 `docs/evidence/walkthrough/`（闭合 G-8）。」；V0b 验收段追加「FHE 首小时门（`FHE-T01…T09/13/16/17`）通过」；§1.6 无需改（仅实现轴映射）。另请主进程裁 `V0_PLAYABLE_SLICE.md` §6.2 #8 与 M9 的范围口径（见 FHE-R07）。 |
| **BF-03** | `26-Demo与逻辑验证用例集.md` §1.2 / §1.4 / §2.2 / §3.4 / §9 | ✅ 已回填 `ONB-T01…T22`、`--play onboarding_full.ron`、`onboarding_full` 场景卡 | 残余：① §2.2 横切表 ONB 行后追加一行：「\| **FHE 首小时体验** \| `FHE-T01…FHE-T20`（`FHE_ONBOARDING_SPEC.md` §4） \| 启动≤3 s/首帧真实世界/首帧 5 s 见活动/3 操作活着证据链/60 s 首条编年史/无卡顿>200 ms/12 步可跳过/存读档续跑/5 人走查/音频-无音频/本地化无障碍/M9 汇总 \| `wb_app --play onboarding_full.ron`、`wb_app --screenshot-script v0`、`wb_app --soak 600` \| `[未运行]` \|」；② §3.4 登记 `FHE-T01…T20` 逐条见 `FHE_ONBOARDING_SPEC.md` §4；③ §1.4 可选增一行场景：「\| `fhe_first_60s`（可选；`wb_app --play` 或 `wb_headless scenario`） \| V0（首小时 FHE） \| 3271 / 1024² \| 600（60 s @1×） \| 11/16/wb_app \| `FHE-T01…T09` \| `[未运行]` \|」；④ §9 覆盖表加 `FHE-T*` 族。 |
| **BF-04** | `14-测试与验证策略.md` §1.3 命名空间表 / §10.4 官方三入口 / §14.4 | ✅ 已回填 `ONB-T01…ONB-T22` | 残余：① §1.3 增一行：「\| `FHE-T01…FHE-T20` \| 16/26 索引（`FHE_ONBOARDING_SPEC.md` §4 定义） \| 首小时体验层验收（启动/首帧/3 操作证据链/60 s 编年史/可用性走查）；全部 `[未运行]`，26 §2.2 登记 \|」；② §10.4 官方三入口段追加：「三入口 + `onboarding_full` 同批断言 `FHE-T01/02/03/06/08/09/13/14/16`；`FHE-T17` 5 人走查产物入 `docs/evidence/walkthrough/`」；③ §14.4 族表加 `FHE-T*`。 |
| **BF-05** | `01-需求与约束.md` §2.2 P / §2.7 U / §8.2 / §11.3 | ❌ 未接入（grep `ONB/FHE/onboarding` = 0） | ① §2.2 P 表末增一行（不改 MUST 编号）：「\| P6（首小时落点，非新增 MUST；引 ONB §2.3） \| 默认火种开局首帧镜头落在最近聚落河谷一户旁（近景 ≥16 px/格），能看清一户劳动；新手预设 1024²/3271/火种/初火界/预热 150 \| `first-minute` 首帧截图；`OE-01` \| M9 \| `OE-01`；`ONB-T20`；`FHE-T03` \|」——若不愿增行，则在 §2.7 U6 后注「另见 `FHE_ONBOARDING_SPEC.md`」。② §8.2 V0 行改：「V0 垂直切片门：`v0_slice` + 官方三入口 `first-minute`/`first-accident`/`first-year` + 首小时脚本 `onboarding_full`（`wb_app --play`）；FHE 首小时门 `FHE-T01…FHE-T20` + `ONB-T01…ONB-T22`」。③ §11.3 测试族表增：「`ONB-T01…T22`（`CONTENT_ONBOARDING_TUTORIAL.md` §9）、`FHE-T01…T20`（`FHE_ONBOARDING_SPEC.md` §4）」；§11.1 若列 `R-*` 不必改（R-23 已含 V0）。 |
| **BF-06** | `27-术语表与决策记录索引.md` 索引/术语/文件表 | ❌ 未接入 | ① 文件索引增 2 行：`CONTENT_ONBOARDING_TUTORIAL.md`（FHE/ONB/帮助/键位/toast/tooltip owner）、`FHE_ONBOARDING_SPEC.md`（FHE 时间线/ONB 表/FHE-T/回填）；② 术语表增 T（按 27 现有编号顺序追加）：「FHE（首小时体验）：双击启动至 60 min 或首次“看懂世界并上手”；五段 `FHE-S1…S5`；验收 `FHE-T01…T20`」「ONB：非模态新手引导 `ONB-01…ONB-12` + 可选延展 `ONB-E1…E4`；验收 `ONB-T01…T22`」「首个可观察活着证据链：口径 A（3 次点击投放/降雨）与口径 B（进入世界→神力→时间/观察）」；③ 27 的 K2/同义对增「`ONB` ≠ `onboarding.ron`（数据文件）」「`FHE-T` ≠ `ONB-T`（体验层 vs 教学层）」。 |
| **BF-07** | `00-总纲要.md` §3 文档地图 / `17-参考资料与学习清单.md` §2.3 | ❌ 未登记 | §3 / §2.3 增：「内容补充稿：`CONTENT_ONBOARDING_TUTORIAL.md` v1.0（FHE/ONB/帮助/键位/tooltip/toast）、`FHE_ONBOARDING_SPEC.md` v1.0（FHE 五段时间线/ONB 表/无假 demo 证据路径/FHE-T/回填）」。 |
| **BF-08** | **29 章 / 新设第 28–29 章（若主进程决定补预留章槽位）** | 盘上 00–27 共 28 章；`R2_REVIEW_PLAN.md` §1.1 预留 1 章槽位；无第 29 章 | 建议新章名《28/29 可玩性与首小时体验（FHE / ONB / 无障碍 / 本地化）》，owner 吸收 ONB 稿 + 本稿为正文；章骨架（建议）：§1 FHE 定义与五段时间线（引本稿 §1，引用 13/16/26 数字）；§2 3 次点击口径 A/B（引 ONB §1.5 + 本稿 §1.4）；§3 ONB-01…12 + ONB-E1…E4（引 ONB §3/§6/§7/§8 + 本稿 §2）；§4 无假 demo 最小证据路径与依赖任务（引本稿 §3 + `V0_PLAYABLE_SLICE`）；§5 验收 `ONB-T01…T22` + `FHE-T01…T20`（引 ONB §9 + 本稿 §4，挂 14/26/16 M9）；§6 风险与回填（引本稿 §5–§6）。若不新设章节：把 §1/§2 折入 01 §8、§4 折入 16 M9/`V0_PLAYABLE_SLICE`、§5 折入 26 §2.2，本稿即作为补充稿登记在 17/27 索引。 |
| **BF-09** | `GAME_DEV_REQUIREMENTS.md`（由 `game-dev-requirements` 子进程维护；本稿只建议） | 已有 UI-SCR-14/15、PLY-02/03/04/23/24、F-168、T-next-10/16 | ① PLY-02 注「3 次点击」双口径（ONB §1.5 口径 A 权威；`FHE-T06` 口径 B 体验链）；② UI-SCR-15 与 ONB §7.1 的 toast 同屏上限（5 vs 3）二选一并同步；③ PLY-03 的 B0–B9 映射到 FHE-S1…S5 与 `FHE-T*`；④ §7.5 T-next 备注：T-next-09/10/16 产出需过 `FHE-T01/02/03/04/05/06/08/09/13/16`；⑤ V0 页面优先级表把 UI-SCR-14（教学 Overlay）标注「M9 必测子集 = ONB-01…08/11/12（待主进程裁，见 FHE-R07）」。 |
| **BF-10** | `INBOX.md`（本次追加 1 条） | — | 见本任务追加的 INBOX 条目（FHE_ONBOARDING_SPEC 交付 + 需主进程裁决项：29 章/新章落点、V0_PLAYABLE_SLICE §6.2 #8 与 16 M9 口径、toast 同屏 3 vs 5、FHE-R06 60 s 编年史口径）。 |

---

## 7. 自检、诚实性与局限

- **未运行声明**：`FHE-T01…FHE-T20`、`ONB-T01…ONB-T22` 全部 `[未运行]`；本稿未执行任何代码/构建/截图；`wb_app` 目前仅 `DemoWorld` 程序化截图（`tests/screenshots/i5_wbrender.png`，非真实世界）；`docs/I5_FIRST_SCREEN_REPORT.md` 未产出。
- **只读来源**：`GAME_DEV_REQUIREMENTS.md` v2.0；草案 01/11/13/14/16/26/27；`CONTENT_ONBOARDING_TUTORIAL.md` v1.0；`V0_PLAYABLE_SLICE.md`；`PERF_BUDGET.md`；`synthesis/qa/r2-group-d-content-art-audio.md`（D-T01/D-A06）；`synthesis/qa/patrol-g-requirements-r1.md`；`synthesis/qa/R2_REVIEW_PLAN.md`；`synthesis/blueprint/SHARED_CONTEXT.md`；`game` 仓库 `main` 只读（`f888a23`）与 `game-worktrees/` 只读状态。未访问 `repos/`。
- **已知局限**：① 五段墙钟切分（0–1/1–5/5–15/15–30/30–60 min）与 ONB 稿 B0–B9 节拍为**典型玩家**估算（`[设计初值]`），极限速通/挂机不适用；② 阈值全部引用既有 owner（13/11/16/26），`1024²` 生成/冷启动实测受 `BUD-GEN` 旧值 vs R-2 候选影响，FHE-T02 只要求「≤PB-02 冷启动 3 s 内出首帧 + Loading 不冻结」，不把原型数字当阈值；③ 依赖任务名以 2026-12-18 盘上 `impl_tasks.csv`/分支/分支名（`V0-*` 为 `V0_PLAYABLE_SLICE` 建议编号，`T-next-*` 为 `GAME_DEV_REQUIREMENTS` §7.5 编号），分支头会前进，回填前以 `git log -1 main` 复核；④ “29 章”不存在于盘上（28 章 00–27），本稿按「预留槽位」处理并给骨架。

## 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-18 | 首版：FHE 五段时间线（FHE-S1…S5）、3 次点击双口径、ONB-01…12 + ONB-E1…E4、当前 main 真实系统盘点与无假 demo 最小路径、`FHE-T01…T20`、P0/P1/P2 风险 20 条、回填建议 BF-01…BF-10。全部测试 `[未运行]`。 |
