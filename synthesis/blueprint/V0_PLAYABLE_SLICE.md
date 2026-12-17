# V0 可玩垂直切片总体设计（V0_PLAYABLE_SLICE）

> 任务：`v0-playable-slice-design`（总体设计 / 架构规划子进程）｜日期：2026-12-18｜依据：用户 U37 / U38 / U40（D37 / D38 / D40）与 `GAME_DEV_REQUIREMENTS.md` §0（目的声明、质量与架构声明、D40 可玩性铁律）、§1（UI-SCR-01…31）、§2（F-01…F-186）、§3（ART-01…40）、§5（PLY-01…30）、§7（差距矩阵与 T-next-01…16）。
> 只读依据：`从零开始的全新worldbox文档大全（也是最初的草案）/` 00 / 01 / 02 / 10 / 11 / 16 / 25 / 26 / 27 章；`CONTRACTS-R0.md` v0.3.1（含 v0.3.2 勘误）；`SHARED_CONTEXT.md`（M-01…M-14）；`IMPLEMENTATION_PHASE_PLAN.md`；`COLLAB_WORKFLOW.md`；`PERF_BUDGET.md`；`ART_CONTENT_PIPELINE_PLAN.md`、`AUDIO_PLAN.md`、`DEMO_VALIDATION_PLAN.md`；`ext-research-bevy-ui-stack.md`；`synthesis/ops/ARCH_HEALTH_PATROL.md`；game 仓库 `docs/I0…I6_*_REPORT.md`、`docs/BASELINE_METRICS.md`（在 `feat/i6-baseline` 分支）、各 crate `src/lib.rs` 与关键模块签名、`tests/screenshots/i5_wbrender.png`。
> **快照口径**：写作期间 `game` 仓库 `main` 持续推进：任务书写作时 main ≈ `e557e4f`，随后依次推进到 `7ccccd7`（wb_core BLAKE3）、`4122a55`（合并 i5-wbrender：wb_render 12 模块 + wb_app 骨架 + `tests/screenshots/i5_wbrender.png`）、`5bc164b`（i6-audio）、`a74f142`（i3-wbai）、`4d45329`（i6-story）、`d422a0c`（i1-wbedit）、`3442e42`（Cargo.toml URL 修正，写作时 main HEAD）。本文所有「main 已有」以 `3442e42` 为基线；未合分支以各分支 tip 为准（`git log -1`）；分支会继续前进，合并前以最新头复核。

---

## 0. 一句话结论（V0 定义句）

**V0（最小可玩垂直切片）**：玩家打开统一客户端 `wb_app` → 经主菜单进入「新世界」（选种子 / 1024² / 默认参数）→ 生成并在屏幕上看到同一张由 `wb_world::gen` 产出的像素世界（地形 / 海洋 / 植被 / 生物 / 火种聚落）→ 时间以 10 tick/s 流动、有昼夜与天气、生物有自己的可观察行为（觅食 / 迁徙 / 战斗 / 繁殖 / 死亡）→ 玩家以 3–5 个神力干预（点燃 / 降雨 / 创造生物 / 祝福 / 陨石）并得到即时预览、回执与可见后果 → 事件编年史可读、观察器可点开任何个体看它在干什么/为什么 → 存档 / 读档 / 继续且续跑与不中断跑的哈希一致 → 连续游玩 10 分钟不崩不卡。

**关键约束**：以上全部由**同一个 `GameSession`（模拟宿主）+ 统一命令总线 + 统一存档 + 统一事件流**驱动；`wb_headless` 与 `wb_app` 是两个前端壳体，跑的是同一段会话代码。**不是技术 demo 拼接**——任何任务若产出无法进入该闭环、不能存读、不能被渲染/UI 消费，则不算 V0 进度。

---

## 1. 「真正可玩」的定义与验收

### 1.1 判定总则（D40 铁律落成可检验规则）

1. **单世界单真相**：屏幕上每一格地形、每一个生物、每一个数字都来自同一个 `GameSession` 的只读视图（`wb_api::WorldView` / `ViewSource`）；不允许「渲染一份 Demo 数据、模拟另一份数据、UI 再编一份数字」。当前 main 的 `wb_app::DemoWorld` 是 128×128 程序化假世界，V0 必须把它从发布路径移除（仅可留作单测夹具）。
2. **可观察因果**：任何玩家的操作（神力、镜头、暂停）与任何世界事件（出生、死亡、火灾、下雨、收获）都写入事实事件流（`wb_sim::story::EventLog` 或 V0 最小事件流），可在编年史/观察器/toast 中读到「何时、何地、谁、做了什么、为什么」。
3. **反馈闭环**：每一次有效点击都有回应——悬停显示落点/半径预览，点击后给出回执（`Applied`/`Refused` 及原因）、画面变化（粒子/地形/生物）、toast、事件记录、自动存档；不允许“点下去没反应”或“只有调试图标变化”。
4. **目标与叙事感**：V0 不要求任务系统，但必须让人“愿意看下去”——火种聚落、个体出生/成家/觅食/死亡、编年史条目、世界名与种子；V1 加入故事卡/编年史页/目标引导/教程。
5. **UI 完整度**：启动 → 主菜单 → 新世界 → 加载 → 游戏（HUD/工具栏/观察器/编年史/速度控制）→ 存档/读档 → 退出/继续，一条龙无死路、无英文乱码、无未接线按钮。
6. **视听品质**：V0 的画面必须是**成品的像素美术**（64 色板、16 px/格、10 fps 像素动画、四时段光照、天气与粒子、主题 UI 与中文字体），不是彩色方块占位；音频在 V0 为可选项但接口必须就位（可静默运行）。

### 1.2 V0（最小可玩垂直切片 / M9）玩家可见判定清单

> 每条都是「玩家能看到/做到的现象 + 可脚本化验收手段」。V0 出口 = 全部 PASS。

| 编号 | 玩家可见判定 | 验收手段（对应文件/用例） |
|---|---|---|
| V0-P01 | 启动 `wb_app`（可玩构建）→ 主菜单出现：继续/新世界/读取/设置/退出；≤3 s、不黑屏、中文正常 | `--screenshot-script menu` 截图；`OE-01` 子集 |
| V0-P02 | 新世界页：可改种子（默认 3271）、地图 1024²（可选 512²）、默认参数；点「开始」有生成进度 | 截图 + `wb_app` 交互脚本（ScriptedInput） |
| V0-P03 | 1024² 世界生成完成并进入第一屏：可见像素地形（大陆/海洋/河流/山脉/森林/雪等 ≥8 类生境可辨）、植被、生物精灵、火种聚落 | 首屏截图（近/中/远 3 缩放） |
| V0-P04 | 世界活着：HUD 显示 年/季/日/时段 与速度；1×/2×/5×/10×、暂停、逐步可用；HUD 实测倍率 | 截图 + `speed_achieved` 指标 |
| V0-P05 | 昼夜与天气：白昼/黄昏/夜晚/黎明 色偏可见；至少「雨」有视觉表现并影响湿度/火 | 四时段截图；`weather` 事件日志 |
| V0-P06 | 生物有行为：见到人/动物移动、觅食/吃、躲避/捕食、出生或死亡中的 ≥3 类 | `v0_slice` 场景断言计数；录屏或逐帧截图 |
| V0-P07 | 观察器：点击任何个体显示 姓名/性别/年龄/当前动作/原因/目标/需求/健康/位置 | 截图 + `first-accident` 子集断言 |
| V0-P08 | 神力 5 项：点燃、降雨、雷暴（`lightning_storm`）、创造生物（投放人；`spawn_herd` 延后）、祝福（+可选陨石）；悬停有预览圈，点下有回执 toast 与可见后果；非法落点被拒并说明原因 | `wb_headless` 神力用例；app 截图（施放前后） |
| V0-P09 | 编年史/事件面板：按时间列出生/死亡/神力/天气/世界创建等条目，可点定位；toast 提示新事件 | 截图 + 事件 JSON |
| V0-P10 | 存档：手动保存到槽位、自动存档；显示成功与元数据（种子/时间/人口） | 存档文件 + 截图 |
| V0-P11 | 读档/继续：退回主菜单或重启 → 继续/读档 → 恢复到同一世界同一 tick；继续跑 200 tick 与不中断跑 `world_hash` 一致（DA-06） | `wb_headless` 场景 + app 脚本 |
| V0-P12 | 存读档后人物、地形改动、神力冷却、事件日志都在（不是空世界） | 状态比对 JSON + 截图 |
| V0-P13 | 镜头：拖拽/键盘平移、滚轮连续缩放锚点保持、近景看清个体、远景看到全图或概览 | 相机单测（锚点漂移 ≤1 RT 像素）+ 截图 |
| V0-P14 | 连续游玩 10 分钟（1× 混合 2×/5×/10×、神力、缩放、UI 面板、存读档）不崩、不卡死、无内存持续增长 | `scripts/soak` 输出 JSON 指标 |
| V0-P15 | 1× ≥60 FPS、模拟单步 P95 ≤ 4 ms（1024²，R0 `C-04`）、RSS ≤ 512 MiB（`GATE-10` 口径） | 性能日志（同机实测，标注状态戳） |
| V0-P16 | 同一 seed + 同命令序列两次启动：`world_hash` / 截图逐像素一致（同机） | 双跑哈希 + 截图 diff |
| V0-P17 | `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks … --out ...` 退出码 0，四类产物齐全（trace/events/metrics/截图或 shot 占位 + asserts/manifest） | CLI 命令输出 |
| V0-P18 | 截图矩阵子集（≥8 张：主菜单、新世界、近景白昼、近景夜晚、中景、远景、神力效果、观察器、编年史、存档面板）入仓并过容差 | `wb_app --screenshot-script v0` + 对比脚本 |

**V0 不要求（明确不做）**：41 神力全谱（V0 只 5–8 个）、41 物种全行为（V0 只需 8–12 种可观察 + 人）、经济/政权/外交完整系统（V0 仅保留最小或只读）、13 天气全谱（V0 至少雨/晴/云 + 可选雪/雾）、灾害 9 类（V0 只火灾与火焰蔓延）、Mod/联机/LLM/时间轴分支 UI、72 张截图全矩阵、可本地化双语、2048² 默认、4096²。

### 1.3 V1（可反复游玩的内容版 / M10）玩家可见判定清单

| 编号 | 玩家可见判定 |
|---|---|
| V1-P01 | 连续开 3 局不同种子各玩 20–30 分钟：每局有不同的聚落、贸易/冲突/灾害/家族事件，愿意再开一局 |
| V1-P02 | 火种开局按规格（2–4 处 × 3–6 户 × 2 成人）、家庭/分家/迁居/生育/继承在观察器与编年史可追溯 |
| V1-P03 | 生态链可观察：≥12 种动物有觅食/群聚/追逃/繁殖行为，种群曲线与食物网面板（UI-SCR-10 最小）可读 |
| V1-P04 | 神力 12–20 项可用（含地形笔刷、风/雨/雪/雾、闪电、地震/火山/海啸/洪水、陨石、投放人/兽/树/建筑、治愈/祝福/诅咒），预览=执行、冷却/限额可见、撤销可用 |
| V1-P05 | 13 种天气中 ≥8 种有视觉表现，12 类可生成灾害（`HazardKind` 14 判别值）至少 4 类可触发并可恢复；天气/灾害与火/水/植被/生物耦合 |
| V1-P06 | 编年史/故事卡页（UI-SCR-09）：世界史/文明史/个人传可读，因果链可 3 次点击内查到；事件通知中心（UI-SCR-17） |
| V1-P07 | 存档多槽 + 自动存档 + 缩略图/元数据 + 损坏档拒载提示；读档续跑一致；存档 ≤8 MiB@1024² |
| V1-P08 | 设置页（画质/音量/键位/语言/分辨率）、教程 Overlay（ONB 最小 6 步）、帮助页（8 节）、小地图与全景概览、图层切换 7 类、时间轴只读回放 |
| V1-P09 | 美术达标：26 生境完整 tileset + 过渡、40 T0 物种 + 建筑/地貌精灵与动画、图标注册表派生 ≥128、UI 主题一致、单 pass 光照 + 法线（high）、四时段 + 季节、天气/灾害/元素视觉、PF-01…24 子集；艺术审校通过 |
| V1-P10 | 音频：Kira 后端 + 1 首主题/环境 + ≥20 SFX（UI/神力/出生死亡/天气/火）经 AudioDirector 事件驱动；`--audio-null` 与开音频 `world_hash` 一致 |
| V1-P11 | 官方三入口 `first-minute` / `first-accident`（狼版+龙版）/ `first-year` 与 `v1_first_power` 场景通过（四产物齐全） |
| V1-P12 | 性能：1024² 1× 稳定 60 FPS，10× 稳定且实测倍率如实显示；20,000 tick 长跑无崩溃/无守恒违例（S-01…S-05 子集） |
| V1-P13 | 内容门禁：`wb_data` 校验 0 error、未读字段审计通过、`content_hash` 稳定、图标/图集/调色板 artqa 通过 |
| V1-P14 | 可扩展性演练：新增 1 个物种（≤4 文件 0 行 Rust）与 1 个神力（数据 + 注册）不改内核；替换 UiBackend/Renderer/AudioBackend 的 mock 演练通过 |

### 1.4 对照 RimWorld / Rain World / WorldBox / Dwarf Fortress 的「整体感」六要素

| 要素 | 参照游戏的可借鉴点 | 本项目的 V0 落地判据 | 反例（不算） |
|---|---|---|---|
| 世界一致性 | RimWorld 的地图/人物/工作/库存共享同一状态；WorldBox 的缩放始终指向同一世界 | 单一 `GameSession` + `ViewSource`；HUD 人口 == 名册数（铁律 2）；渲染/UI/存档/里程碑都读同一世界 | 渲染 DemoWorld、UI 写死数字、存档后又变回地形空图 |
| 可观察因果 | Rain World 每个生物有独立行为逻辑；RimWorld 事件有「为何」；DF 可查一个矮人的一生 | 点击个体见 动作/原因/目标；神力回执 `Applied/Refused`；事件写入编年史带 tick/位置；火灾从点燃到蔓延可追 | 只有视觉粒子、世界状态没变；回执和实际效果不符 |
| 反馈闭环 | WorldBox 笔刷点击立即有反馈；DF 的命令队列有结果 | 预览圈 → 点击 → 回执 toast → 世界变化 + 粒子 + 事件 + 自动存档 | 点空地无提示；按钮禁用无原因 |
| 目标/叙事 | DF 的世界史与传奇；RimWorld 的随机事件故事 | 火种聚落与个体生命周期；V0 有可读事件流，V1 有故事卡/编年史/目标引导 | 世界在动但没人看得懂发生了什么 |
| UI 完整度 | RimWorld/DF 有完整菜单、面板、存档 UI；WorldBox 有工具栏与速度条 | 主菜单→新世界→游戏 HUD→观察器→编年史→存读档→退出 全通；无死按钮 | 只有命令行参数能进游戏；存档只能靠复制文件 |
| 视听品质 | Rain World/WorldBox 的像素动画与配色；星之海级美术标准 | 64 色板、16 px/格、10 fps 动画、四时段光照、天气粒子、主题 UI、CJK 字体；截图能当“游戏宣传图” | 纯色方块、无动画、UI 默认白底黑字、缺中文字形 |

### 1.5 自动化验收产物（V0 出口必须可复现）

- `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --out <dir>`：产出 `trace.jsonl`、`events.jsonl`、`metrics.json`、`asserts.txt`、`manifest.json` 与至少 1 张截图；退出码 0；双跑 `world_hash` 一致；save@120 → load → 继续到 240 与连续跑 `world_hash` 一致（DA-06）。
- `wb_app --screenshot-script v0`（无头/窗口自动化脚本）：按脚本走完「主菜单→新世界→生成→施放点燃/降雨/投放→打开观察器/编年史→保存→退出→继续」全流程；截 ≥8 张图到 `game/tests/screenshots/v0/`，对比容差（同机逐像素；跨机 MAD ≤2/255、差异像素 ≤0.5%，见 26 §5）写入 `metrics.json`。
- **10 分钟 soak**：`wb_app --soak 600`（或 `wb_headless --soak`）输出 FPS P50/P95、模拟 step_ms P50/P95/P99、peak RSS、事件计数、panic 计数 = 0。
- **独立可玩性审校**：独立审校子进程逐条走 V0-P01…P18，并回答「这是一个能玩的整体游戏，还是 demo 拼接？每个模块对闭环贡献了什么？」；结论必须 PASS；U39 深度巡检 P0 = 0，P1 全部 FIXED / WONTFIX（主进程裁决理由）/ DEFERRED（含期限）。

---

## 2. 现状缺口图（main `3442e42` 快照 + 分支盘点）

### 2.1 已有能力盘点（crate / 分支 / commit / 报告）

| 能力域 | main 已有（crate·模块·证据） | 在飞 / 待合分支（tip） | 从“真正可玩”看仍缺什么 |
|---|---|---|---|
| 基础类型 | `wb_core`（ids/slotmap/rng/hash/blake3/q12/math/sys 74 SystemId/time）；`docs/I0_FIX_REPORT.md` | `feat/i1-wbhash`（`749a285`） | 哈希单源未完成（`wb_save::blake3`、`wb_world::gen::hash` 与 `wb_core::blake3` 三处口径，M-14）；非 V0 阻塞但影响存档/世界哈希一致口径 |
| 纯类型契约 | `wb_api`（view/power/command/ui/ids/content）；`IMPLEMENTATION_PHASE_PLAN` | — | **无 `GameSession`/`SessionDriver`/`ContentSource`/`SaveCodec`/`ChronicleView`/`TickDriver` 契约**；`CommandKind` 仅 `Power(PowerOp)` 一个变体；`PowerHandler::apply(&self, &dyn WorldView, …)` 只读签名无法写世界；`EntityView` 只有 `{id,kind,pos,hp_q,flags}`（缺 物种/动作/动画/朝向）；`WorldView` 无个体详情/编年史查询 |
| 世界生成 | `wb_world::gen` 17 步（`85801d1`，`I6_WORLDGEN_REPORT`）：512² / 1024² 金值（seed 135 / 3271），`GenOutput{world, header, stats, climate, shadow, soil, sites, regions, ore_veins, content_hash, world_hash_draft}` | — | 无「火种开局」布置（F-37）；无 spin-up 150 周期（F-06）；无 `wb_headless gen`/`map-preview`；1024² release 695.5 ms（超 BUD-GEN 串行 300 ms 约 2.3 倍，V0 用 Loading 封面吸收）；无 26 生境→美术色/帧绑定 |
| 地形 / 元素 / 编辑 | `wb_world`（terrain 16B、chunk、grid、eco 暖层、elem、edit `EditState`/`apply`/`rehydro`、`d422a0c`） | — | 运行期气候/风/季节/火蔓延/植被演替（2a）未实现（gen 期只有初值）；elem 未接进 sim 调度；`rehydro` 尚未由编辑触发的调度器驱动 |
| 路径 | `wb_path`（`a7c7d46`：PassGrid、CSR、A*、流场、PathQueue） | — | 无任何 sim 模块调用；个体 AI 不移动（`Person.cell` 只是缓存） |
| 个体 / 家庭 | `wb_sim::life`（`e557e4f`：`Person`/`Roster`/`Household`/`Needs`/`HealthState`/`MoodState`/`RelGraph`/`LifeEvent`；`tick_life(state, tick)`） | — | `Person` **无姓名**（NAMING 仅 SystemId）；无移动/寻路接线；`LifeEvent` 不写入 `StoryState::EventLog`；食物/物品 custody 缺；无开局生成逻辑 |
| AI / 决策 | `wb_sim::ai`（`a74f142`：utility/Needs/规则 40 条/JobBoard/claim/GroupAgent/MacroLife/`planning_phase_step(&mut AiState, &mut Scheduler, tick, &mut BudgetGuard)`） | — | `AiState` 未和 `Roster`/世界/路径绑定；规则来自 const 表不是 `wb_data` 内容；无 Phase Move 执行；无「动作/原因/目标」输出给观察器 |
| 经济 | `wb_sim::econ`（`68ad7c2`：`EconState`、T0–T3-lite、`step_economy`） | — | 独立状态，未与聚落/生活绑定；V0 可不接 |
| 天气 / 灾害 | —（main 无 `wb_sim::wx`） | `feat/i6-wx`（`a8074d7`，落后 main 62 提交，P1×2 待修）：13 WeatherKind、14 HazardKind、`step_weather`/`step_hazards`、Wheel 调度 | 未合；未与 Session/存档/渲染/神力绑定；无天气→视觉投影（render 侧无天气快照消费）；V0 需要至少 rain/云/晴 + 火 hazard 接入 |
| 生态 | `wb_world::eco`（暖层基础） | `feat/i6-eco`（`6936fdf`，落后 26，P1 待裁）：`wb_world::ecol` 24 const 物种、PFT/NPP、`step_ecology` | 未合；24 const 物种与 `content/` 41 物种双源；512² 单 tick 尖峰 5.3 ms；V0 需要最小「放牧/捕食/植被恢复」或降级为简单生态 |
| 聚落 / 政治 | — | `feat/i6-poli`（`46a0b23`，落后 16）：`PoliWorld` settlement/territory/realm/diplomacy/war | V0 不阻塞，V1 视需要接入 |
| 历史 / 编年史 | `wb_sim::story`（`4d45329`：`EventLog`/`HistoryEvent`/`ChronicleIndex`/`ObserverView`/`StoryPattern`/`StoryCard`、`tick_story(state, tick)`） | — | 没有任何事件生产者（life/wx/power 均未写 EventLog）；`ChronicleView` 视图端口未定义；客户端无消费；模板文案在未合 content pack 的 `lore/chronicle_templates.ron` |
| 存档 / 回放 | `wb_save`（`1736fc8`：WBSV TOC、段 0–22、18A 地形 RLE、18D gen 参数、`world_hash`/`StateHash`/`HashCadence`、NWRP 回放、迁移）；`I4_WBSAVE_REPORT` | `feat/i6-timeline`（`33815e5`） | **只编码地形 + `TestEntity` + 最小 `EventRecord`**；真实 `Roster`/`LifeState`/`EconState`/`AiState`/`StoryState`/`Weather` 未有编码；`SaveSectionProvider` 零实现；`Snapshot.entities` 是测试结构；自动存档未接时间轮；无槽位管理/UI |
| 渲染（CPU 契约） | `wb_render`（`4122a55` + `5bc164b`）：camera（PixelCamera/SmoothZoom/锚点）、instance（48B/基数排序/BatchPlan）、tiles（`build_chunk_mesh`/LOD/聚合/缩略图）、lighting（Uniforms/SunState/季/天气色）、palette（64 色）、anim（AnimPlayer/T0–T2 帧表）、atlas（帧矩形/预算）、ui（布局/字体度量/预算）、shaders（WGSL 文本）、quality、layer、audio（AudioDirector/270 cue/`AudioBackend` trait/`NullBackend`） | `feat/i5-atlas`（`6661e8a`，落后 46）：`atlas/` 目录模块（AtlasMeta/ArtDef/AnimPlayer/SpriteRegistry/IconRegistry） | **`atlas.rs`（main）与 `atlas/`（分支）模块名冲突**，合并需统一为目录模块；无真实图集 PNG/字体/音频资产；`BIOME_BASE_COLORS`/`detail_frame` 是占位；WGSL 只是字符串常量、未在 Bevy 侧接入；无 overlay LUT 渲染；无 Bevy 侧 chunk mesh/实例批/光照/粒子/天气的消费实现 |
| 客户端骨架 | `wb_app`（`4122a55`，main 仍为 `i5-wbrender` 版本）：`AppConfig`/`parse_args`（`--screenshot/--frames/--zoom/--seed/--width/--height/--smoke`）、`DemoWorld`（128×128 程序化假世界，160 实体，实现 `WorldView`）、`default_atlas`（程序化 512×512：26 生境色块 + 8 演示实体）、`build_scene_with_atlas`、`run_smoke`、可选 `bevy_view` feature：1280×720 窗口、`Camera2d` scale=0.5、Startup 一次性 spawn Bevy `Sprite`、`--screenshot` `save_to_disk`；`tests/screenshot_regression.rs`（`#[ignore]`）；`tests/screenshots/i5_wbrender.png`（1280×720、991 精灵、2 draw、过绘 1.051×） | `feat/i6-real-assets-a1`（占位，与 main 同步点） | 依赖仅 `wb_core/wb_api/wb_render`（**缺 wb_sim / wb_save 依赖边**，R0 已允许但 Cargo.toml 未声明）；**无主循环**（不步进模拟）、无屏幕/状态机、无 `bevy_ui`/`bevy_text`/`bevy_input` feature、无输入、无 UI、无存档/读档、无音频后端、无字体、无真实资产；`bevy_view` 默认关（默认构建只会打印 smoke 文本） |
| 无头运行 | `wb_headless`（`d99793a`）：CLI `scenario`/`bench`/`version`/`list`、`ScenarioFile`、`SimDriver` trait、`ToyDriver`、`MetricsReport`/`TraceEvent` JSON | `feat/i6-realdriver` **worktree 未提交**：`crates/wb_headless/src/real_driver.rs`（997 行新文件）+ 6 文件修改（gen+scheduler+timewheel+command+budget+hash+save 的 WIP，业务系统仅计数） | main 只有玩具驱动；real driver 未完成/未提交/未审；无 `v0_slice` 场景；无 `gen`/`map-preview`/`validate-content`/`longrun`/`--eco-run`；无截图产出 |
| 内容数据 | `wb_data`（`5e37b6e`：schema/load/validate/index/hash/dsl/patch） | `feat/i6-content`（`0f4eb17`，落后 58）：`content/` 78 个 .ron（41 物种、96 规则 + 8 模板、26 群系、16 商品、12 配方、52 神力、13 天气、14 灾害、12 建筑、12 科技、12 职业、14 lore、41 谱系）；`feat/content-batch2`（`e691d3c`，+60 物种） | **目录布局不匹配**：`wb_data::load_dir` 只读 `schema.ron`/`registry.ron` 与 `creatures/ rules/ biomes/ powers/ reactions/ goods/ recipes/ species_prototypes/ patches/ interactions/` 子目录；content pack 的 `biomes.ron / powers.ron / goods.ron / recipes.ron` 在根层会被判 `W_UNKNOWN_FILE`（不会加载）；`lore/`、`species/_lineage.ron`、`weather.ron`、`hazards.ron`、`buildings.ron`、`tech.ron`、`jobs.ron`、`onboarding.ron` 在 `wb_data` 无 schema（content README §6 已注明）；无内容加载到运行期 `ContentBundle` 的桥；无 `--validate/--lint/--stats` CLI |
| 音频 | `wb_render::audio`（`5bc164b`：AudioDirector/总线/270 cue/AudioBackend trait/NullBackend） | 真实资产不存在 | 无 Kira 后端（bevy_kira_audio 0.27.1/kira 0.12.6）、无 OGG/WAV 资产、未接 `wb_app`、无事件→cue 接线、无 `--audio-null` |
| 美术 / 字体 | 仅程序化图集（512×512 色块） | `feat/i6-real-assets-a1` 刚建 | `game/assets/` 不存在；无 PNG/TTF/OGG；无 `tools/art`（pack_atlas/artqa）；无图标注册表资产 |
| 测试 / 门禁 | `.github/workflows/ci.yml`（fmt/clippy/test/nextest/deps）；`docs/BASELINE_METRICS.md`（585 测试@`d99793a`，在 `feat/i6-baseline`） | — | 无 `verify` 一键；无真实场景入 CI；Bevy 构建不在默认 CI；无截图脚本；V0 验收脚本未建 |

### 2.2 真实阻塞缺口（G-xx，按“对真正可玩的阻塞度”排序）

| ID | 缺口 | 阻塞的可玩环节 | 证据 |
|---|---|---|---|
| **G-01** | **没有统一 `GameSession` / 模拟宿主**：`wb_world::WorldMap`、`wb_sim::{life,econ,ai,story,wx,…}` 各自是独立状态 + 独立 `tick_*`/`step_*` 自由函数；`Scheduler` 69 条 `FreqSpec` 没有真实系统映射；`ViewSource` / `WorldView` / `PowerHandler` / `SaveSectionProvider` / `SnapshotSource` 在 main 上只有 `wb_api` 测试 dummy 与 `wb_app::DemoWorld`（WorldView）实现 | 生成→时间→生物活动→神力→存读档 全部 | `git grep "impl ViewSource\|impl PowerHandler\|impl SaveSectionProvider" main` 仅测试/demo；`wb_sim/src/lib.rs` 无 `Simulation` 结构 |
| **G-02** | **`wb_app` 是静态 Demo 截图器**：`DemoWorld` 128×128 假数据、程序化色块图集、Startup spawn 一次 `Sprite`、无 Update 步进、无输入/相机交互、无 UI（`bevy_ui`/`bevy_text`/`bevy_input` feature 均未启用）、无屏幕/主菜单/新世界、无 `wb_sim`/`wb_save` 依赖 | 第一屏→时间→干预→UI | `crates/wb_app/src/lib.rs`、`main.rs`、`Cargo.toml`（main `4122a55`） |
| **G-03** | **存档不含真实模拟状态**：`wb_save::SaveBuilder` 只写 `WorldMeta`+`WorldMap`（18A）+ `TestEntity`（段 7）+ 最小 `EventRecord`（段 14）+ 18D；`LifeState/Roster/Econ/Ai/Story/Wx` 无编码、无 `SaveSectionProvider` 实现；自动存档未接时间轮 | 存档/读档/续跑（DA-06） | `crates/wb_save/src/{container,entities,terrain}.rs`；`Snapshot{entities:Vec<TestEntity>}` |
| **G-04** | **内容包未合并 + 目录布局错位 + 缺 schema**：`content/` 在未合分支；根级 `biomes.ron/powers.ron/goods.ron/recipes.ron` 不被 `load_dir` 读取；`weather/hazards/buildings/tech/jobs/onboarding/lore/lineage` 无 Rust schema；物种双源（`wb_world::ecol::SPECIES` 24 const vs content 41） | 神力列表/物种/群系/编年史模板/开局生物 | `crates/wb_data/src/load.rs:read_dir`；`content/README.md` §6；`crates/wb_data/src/schema/content.rs` |
| **G-05** | **神力管线零实现**：`PowerHandler` 无实现、`PowerOp.power: PowerId(u16)` 与 content `PowerDef.id: String` 无映射、无 preview=resolve/apply、无 `Receipt`/`RefuseReason` 回流、无 `FxEvent` 发射、无冷却、无 `PowerUsed` 事实事件 | 点燃/降雨/投放/祝福/陨石 与反馈闭环 | `crates/wb_api/src/power.rs`；`git grep PowerHandler` 仅 dummy |
| **G-06** | **渲染数据绑定未闭环**：`wb_render::tiles::build_chunk_mesh(&dyn WorldView)` 只有 `DemoWorld` 喂；`biome_base_color` 占位；真实图集/字体/图标/动画/光照 shader/天气/粒子/overlay 全未在 Bevy 侧消费 | 画面质量 / “看到世界” | `wb_render/src/tiles.rs`、`wb_app/src/main.rs` |
| **G-07** | **输入 / UI / 字体 / 资产 / 音频 零实现**：无 `assets/`、无中文字体、无 `bevy_ui` 路径、无输入映射、无 Kira 后端、无音频文件 | UI 完整度 / 视听品质 | `ls game/assets` 不存在；`crates/wb_app/Cargo.toml` bevy features 列表 |
| **G-08** | **合并列车与冲突**：`feat/i6-wx` 落后 main 62 提交、`i6-content` 落后 58、`i6-eco` 落后 26、`i6-poli` 落后 16；`wb_sim/src/lib.rs`、`wb_render/src/lib.rs` 多处并集冲突；`i5-atlas` 的 `atlas/` 目录 vs main 的 `atlas.rs`；`i6-realdriver` 是未提交 worktree | 集成速度与回归风险 | 各分支 `git rev-list --count`；`git ls-tree` |
| **G-09** | **个体无姓名、无动作/原因/目标对外数据**：`Person` 无 `name`；`AiState`/`LifeState` 无 `action/reason/target/abandon` 导出；观察器（V0-P07）缺数据源 | 观察器 / 可观察因果 | `crates/wb_sim/src/life/roster.rs:Person` |
| **G-10** | **事件生产者断链**：`StoryState/EventLog/ChronicleIndex` 已有，但 life 出生/死亡、神力使用、天气/灾害、世界创建均未写入 `HistoryEvent`；无 `ChronicleView` 端口；无模板文案（在未合 lore） | 编年史 / 事件流 | `crates/wb_sim/src/story/mod.rs`；`wb_sim::life::LifeEvent` 输出队列无人消费 |
| **G-11** | **无头真实驱动缺失**：main 仅 `ToyDriver`；`ScenarioFile::Command` 是名称字符串占位，`power_command` 映射没有语义；无 `v0_slice`；`gen/map-preview/validate-content/longrun` 子命令缺 | V0-P17 与确定性验收 | `crates/wb_headless/src/{toy,driver,cli}.rs`；`i6-realdriver` worktree |
| **G-12** | **运行期 2a 系统缺**：火蔓延、雨/湿度反馈、植被演替无运行时实现（仅 gen 初值）；V0 的「点燃/降雨」要有真实后果必须补最小火/湿/植被状态机 | 生物行为 / 神力效果 | `wb_world/src/gen/*`；无 runtime climate/eco |

### 2.3 “各模块独立、缺少统一会话”的拼接风险专节

1. **两个假世界**：`wb_app::DemoWorld`（128²）与 `wb_world::WorldMap`（真实 1024²）互不相干；若不把渲染切到 `SimView`，就会变成“演示客户端 + 无头内核”两条船。
2. **两套循环**：`wb_headless` 的 `ToyDriver`（以及与 main 分离的 `i6-realdriver` WIP）和「未来 `wb_app` 自己的循环」如果不共享同一个 `SimSession`，必然各自长出一套 tick/命令/哈希逻辑，破坏 CRATE-14「同种子 2000 tick 哈希一致」。
3. **状态岛**：`LifeState`、`EconState`、`AiState`、`StoryState`、(Wx/Eco/Poli) 各持状态与 `tick_*`，没有共同所有者与共同帧序；不聚合就永远不会在同一个 tick 里交互（例如火→死亡→编年史→观察器）。
4. **双份物种/规则表**：`wb_data` 的 content 41 物种 + 96 规则 vs `wb_world::ecol::SPECIES`（24 const）vs `wb_sim::ai::RULES`（40 const）；V0 必须定一个真源（content pack；const 仅测试 fallback）。
5. **存档只存地形**：若只接现有 `SaveBuilder`，读档后世界变回空地——这是最容易被误判为“支持存档”的假象（必须 DA-06 验）。
6. **渲染契约与 Bevy 实现分家**：`wb_render` 的 48B 实例/网格/光照契约目前只在 `build_scene`/smoke 里用；Bevy 侧实际是逐个 `Sprite` 一次性 spawn；V0 必须打通“`WorldView` → wb_render 数据 → Bevy 实体（每帧/脏块更新）”。
7. **内容包格式 vs 加载器**：不解决根文件/子目录与缺失 schema，`wb_data::load_dir("content")` 会报警告且几乎不加载任何东西，神力/物种/群系全是空表。
8. **契约缺口被“绕过”的风险**：`wb_api` 缺 `GameSession`/`ContentSource`/`SaveCodec` 等，执行者可能各写各的临时结构（如 `real_driver` 自己定义参数、app 自己定义回调），审校必须禁止——先在 `wb_api` 落契约。
9. **跨 crate 限权**：R0 `CRATE-13` 允许 `wb_app → wb_sim / wb_save`（但 main 的 `wb_app/Cargo.toml` 未声明）；`wb_app → wb_data` 不在允许列（内容加载应经 `wb_sim` 门面或申请 R0 v0.4 增边）；`wb_app → wb_world / wb_path` 禁止；`wb_render` 不得依赖 `wb_sim/wb_world/wb_save`；`wb_sim` 不得依赖 `wb_save/wb_render/bevy`。
10. **资产缺失导致返工**：现在所有截图都是程序化色块；若 V0 末才引入真实 atlas/字体，会同时打翻渲染绑定与 UI 布局——资产线（V0-15）必须并行前置，而非收尾。

### 2.4 `wb_app`（Bevy）当前骨架离可玩差什么（逐项）

| 现有（main `4122a55`） | 缺什么（V0 必须补齐） |
|---|---|
| `AppConfig` 解析 CLI；`--smoke` 文本；可选 `bevy_view` 最小窗口 | 可玩的默认入口（游戏构建默认开渲染）；`--screenshot-script` / `--soak` / `--seed` / `--size` / `--auto-start` |
| `DemoWorld`（128×128 假世界）+ `WorldView` | 真实 `SimSession` 的 `SimView`（`WorldView`/`ViewSource`）；世界生成（Loading 不冻结 UI） |
| `generate_atlas()` 程序化 512×512 色块 | `assets/` 真实图集（PNG + RON 元数据）、字体（Fusion Pixel + Noto 子集）、图标、音频；`AssetSource` 抽象 |
| `build_scene_with_atlas`（CPU 侧 batch/排序/过绘） | 每帧同步：可见 chunk 裁剪、`build_chunk_mesh` 或 sprite 地形、实体增删改（`PermId`↔Bevy Entity）、`AnimPlayer` 驱动帧、`FxEvent` 粒子、光照/天气 tint |
| Startup 一次性 spawn `Sprite`（991 实例） | Update 系统：相机拖拽/滚轮缩放锚点（`PixelCamera`+`SmoothZoom`）、LOD 切换、选中/悬停、拾取 |
| `Camera2d` 固定 `scale=0.5` | 可变缩放、视口 RT（640×360 最近邻整数放大）、`UiScale` 独立相机 |
| 无 UI | `bevy_ui` 启用 + 主题令牌 + 像素字体 + HUD 顶栏/底栏工具栏/速度条/Toast/观察器/编年史/存档面板/主菜单/新世界/设置/Pause |
| 无输入 | `InputBackend`（Bevy + Scripted 脚本）；UI 命中优先于世界；快捷键（空格暂停、1/2/5/0 倍速、WASD 平移、F 跟随等） |
| 无模拟 | `SessionBridge`：持有 `GameSession`（单模拟线程或主线程固定步），10 Hz 累加器 × 倍速、暂停/逐步、命令发送、事件/回执回流 |
| 无存档 | `SaveCodec`（wb_save）对接、手动槽/自动存档、读档后重建 Session + 视图；损坏档提示 |
| 无音频 | `AudioBackend` 实现（V0 可 `NullBackend`；V1 Kira）；`AudioDirector` 接 `SessionEvent` |
| 无屏幕状态机 | `AppShell`：Boot → MainMenu → NewWorld → Loading → InGame ⇄ Paused / SaveLoad / Settings / Error |
| `bevy_view` 默认关；CI 不编译 | 游戏构建 profile/feature 明确；可选 CI job 编译+截图子集（不破坏默认零第三方依赖门禁） |

### 2.5 合并/依赖的即时风险（执行者必读）

- **`atlas.rs` vs `atlas/`**：main `crates/wb_render/src/atlas.rs`（`AtlasFrame`/`AtlasPageSpec`/`frame_uv`）与 `feat/i5-atlas` 的 `crates/wb_render/src/atlas/{mod,atlas_meta,artdef,anim,palette,registry,json}.rs` 同时以 `pub mod atlas;` 声明；合并须把 main 的 `atlas.rs` 内容并入 `atlas/` 目录（如 `atlas/frame.rs` 并 `pub use` 原符号），保留原导出名不破坏 `wb_app`。
- **`wb_sim/src/lib.rs` 多处并集**：`wx`、`poli` 分支基于旧的 `feat/i3-wbsim`（落后数十提交），合并前需 rebase/merge main，解决 `lib.rs` 导出并集与 `econ/life/ai/story` 共存。
- **`feat/i6-content` 落后 58**：合并需同步 `wb_schema` 变化（wb_data 5e37b6e 之后）并处理内容布局（V0-05/V0-15 的 content-fix）。
- **`i6-realdriver` 未提交**：位于 `game-worktrees/i6-realdriver`，`real_driver.rs` 997 行为 untracked；V0 应把它**收编进统一 `SimSession`**（见 V0-08/任务拆分），不要作为第二套循环合并。
- **bevy 依赖门禁**：`wb_app` 增加 `bevy_ui`/`bevy_text`/`bevy_ui_render`/`bevy_picking` 等 feature 与 `bevy_ui_widgets` crate 时，需同步 `TOOLCHAIN_DECISIONS` 依赖授予表与 CI `deps` job 的正常依赖白名单（默认 feature 下仍保持 0 第三方包）。

---

## 3. 分层架构与可替换性（D38 / D40）

### 3.1 最终分层与依赖方向（R0 `C-03/CRATE-*` 对齐）

```text
L4 前端壳体（可执行）：  wb_app（Bevy GUI）        wb_headless（CLI 场景/基准/回放）
        │ 只做：输入、渲染绑定、UI 模型、驱动外壳；不写世界规则
        ▼
L3 会话层（编排，无引擎）：  wb_sim::session（GameSession / SimSession：世界+子系统+调度+命令+视图+存档段）
        │ 只依赖 L0–L2；不碰 wb_save / wb_render / bevy / std::fs
        ▼
L2 模拟内核：  wb_sim（phase/schedule/freq/timewheel/command/budget + life/econ/ai/story/wx/poli…）
               wb_world（terrain/chunk/grid/eco/ecol/elem/gen/edit/hash）   wb_path
L2 持久化：    wb_save（WBSV 编解码、迁移、回放、world_hash/StateHash）   ← 只依赖 wb_core/wb_api/wb_world/wb_data
L2 表现契约：  wb_render（CPU：camera/instance/tiles/lighting/palette/anim/atlas/ui 布局/audio 导演/shaders/quality）
L2 数据：      wb_data（schema/DSL/load/validate/index/hash）      wb_mod（overlay）
L1 契约：      wb_api（纯类型 + traits：ViewSource/WorldView/PowerHandler/SaveSectionProvider + 本设计新增的会话/内容/编年史端口）
L0 基础：      wb_core（ids/rng/hash/blake3/q12/math/time/sys）
横切（V0 不接）： wb_net、wb_narrative
```

**依赖方向规则（硬规则，CI `deps` job 与审校检查）**

1. 箭头只能向下：`wb_core ← wb_api ← {wb_data, wb_world, wb_path, wb_mod, wb_save, wb_sim} ← {wb_app, wb_headless}`；`wb_render → {wb_core, wb_api}` 仅此两条。
2. 禁止边：`wb_sim` 不得依赖 `wb_save / wb_render / wb_net / wb_mod / wb_narrative / bevy / std::fs`；`wb_save` 不得依赖 `wb_sim / bevy / wb_render / wb_app / wb_headless`；`wb_render` 不得依赖 `wb_sim / wb_world / wb_save / wb_path`；`wb_app` 不得直接依赖 `wb_world / wb_path / wb_script`；`wb_headless` 不得依赖 `bevy / wb_render / wb_app`；`wb_script` 不创建。
3. **本设计新增的边界（需在 R0 v0.4 补登记）**：
   - `wb_app → wb_sim / wb_save`：R0 `CRATE-13` 已经允许（「wb_sim（启动/驱动单模拟线程）、wb_save」），但 main 的 `wb_app/Cargo.toml` 尚未声明；V0 声明即合法，需同步 CI 白名单检查。
   - `wb_app → wb_data`：**不在** `CRATE-13` 允许列表。推荐**不增边**：由 `wb_sim::content` 暴露内容加载门面（`wb_sim → wb_data` 已有），wb_app 只接收 `Arc<dyn ContentSource>` / `ContentBundle`（WB_API 纯类型）；若主进程认为直接增边更简单，则走 `[CONTRACT-CHANGE]` 在 R0 v0.4 允许 `wb_app → wb_data`（只读数据层，无环）。
   - `wb_app` 需要 `bevy_ui`/`bevy_text`/`bevy_ui_widgets`（以及可选 `bevy_kira_audio`/`kira`）：纳入依赖授予表；默认 workspace 依赖门禁（0 第三方）保持通过。
4. **会话层放 `wb_sim::session` 的原因**：它要同时持有 `wb_world::WorldMap`、`wb_data` 注册表、`wb_world::edit`、各子系统状态；`wb_sim` 已拥有 `wb_world/wb_path/wb_data/wb_api` 依赖；`wb_app` 与 `wb_headless` 都能依赖 `wb_sim`（而 `wb_headless` 不能依赖 `wb_app`，`wb_app` 不能依赖 `wb_headless`）；`wb_save` 不依赖 `wb_sim`，因此**存档字节的组装/解析用 `wb_api` 的 `SaveCodec`/`SessionSaveSource` 端口解耦**（见 3.2 第 6 条）。
5. 内容加载 I/O 归宿主驱动：`wb_sim` 不做磁盘 I/O；`wb_app`（或 `wb_headless`）读文件/嵌入字节，经 `ContentSource`（`wb_api` 纯端口）交给 `wb_sim::content::build_bundle`（内部调 `wb_data::load_sources`/`load_dir` 的纯数据接口）。

### 3.2 层接口 trait / 契约总表（12 个端口 + 关键说明）

> 原则：端口类型放 `wb_api`（纯类型、无实现依赖）；实现放各自 crate；每个端口配一个 Mock/Null 实现供测试与替换演练。签名是设计草案（v0.4 契约增量），实现时可微调但须保持语义与对象安全。

**① Session / GameSession（`wb_api::session`，新增模块）**

```rust
pub struct SessionConfig {
    pub seed: u64, pub size: u32, pub style: u8,      // 1024 / Watershed
    pub mode: StartMode,                               // Fireseed | Blank | Pressure
    pub content_hash: [u8; 32],
}
pub enum SessionPhase { Preparing, Running, Paused, Ended }
pub struct TickReport { pub tick: Tick, pub due_systems: u32, pub deferred: u32, pub fx: Vec<FxEvent>, pub events: Vec<SessionEvent> }

pub trait GameSession: Send {
    fn config(&self) -> &SessionConfig;
    fn tick(&self) -> Tick;
    fn phase(&self) -> SessionPhase;
    fn step_one(&mut self) -> TickReport;              // 推进 1 tick（内部 8 阶段）
    fn submit(&mut self, cmd: Command) -> Receipt;      // 写世界唯一入口（入 CommandQueue，下一 tick 阶段 1 生效）
    fn next_command_seq(&self) -> u64;
    fn view(&self) -> Arc<dyn WorldView>;               // 当前发布快照（只读）
    fn view_source(&self) -> &dyn ViewSource;           // snapshot/frame_delta/epoch
    fn state_hash(&self) -> StateHash;                  // 轻量 StateHash@50 / world_hash@400 由内部 cadence 维护
    fn chronicle(&self) -> &dyn ChronicleView;          // 编年史/事件流只读视图
    fn drain_session_events(&mut self) -> Vec<SessionEvent>; // toast/回执/重要事件（派生，不入 hash）
    fn save_source(&self) -> &dyn SessionSaveSource;    // 交给 SaveCodec
    // 会话控制（非世界命令，不改 hash、不入命令日志）：由宿主 TickClock 读/调
    fn set_speed(&mut self, speed: u8);  fn set_paused(&mut self, paused: bool); fn request_step(&mut self);
}
pub trait SessionDriver { fn new_session(cfg: SessionConfig, content: Arc<dyn ContentSource>) -> Result<Box<dyn GameSession>, SessionError>; }
```

- 实现：`wb_sim::session::SimSession`（真实）；`wb_app::session::MockSession` / `wb_headless` 的测试用内存会话（无子系统的极简状态机，跑同样协议）。
- 替换价值：换模拟实现只需提供另一个 `GameSession` 实现；壳层不变。`wb_headless::RealDriver` 是 `SimSession` 的薄适配（实现 `wb_headless::driver::SimDriver`），不是另一套循环。

**② WorldSnapshot / View（现有 `wb_api::view`：`ViewSource` + `WorldView` + `FrameDelta`）**

- 现有契约：`ViewSource::{snapshot(tick)->Arc<dyn WorldView>, frame_delta(since_seq)->Option<FrameDelta>, epoch()->u64}`；`WorldView::{tile(Cell)->TerrainView, entity(PermId,EntityKind)->Option<EntityView>, in_rect, in_radius, settlement_summary, visible_chunks}`；`FrameDelta{epoch,seq,prev_seq,from_tick,to_tick,dirty_chunks,entity_changes,fx}`。
- **增量（只增不改）**：`EntityView` 增加渲染/观察器所需字段（建议新结构 `EntityExtView { id, kind, species: u16, action: u8, anim: u8, facing: u8, age_years: u16, needs: [u8;4], health_q12: u16 }` + `WorldView` 提供默认方法 `fn entity_ext(&self, id, kind) -> Option<EntityExtView> { None }`，避免破坏既有实现）；`WorldView` 追加默认方法 `fn chronicle()` 不需要（chronicle 独立端口）。`ChunkDelta` 加 `revision`/脏字段掩码（实现 `FrameDelta` 时用）。
- 实现：`wb_sim::view::{SimView, SimViewSource}`（真实）；`wb_app::DemoWorld`（现有 demo，仅测试）；`wb_render::tiles::TestWorld`（测试）。
- 发布：`SimSession` 在 Phase 8 `Event` 末尾发布新 `Arc<SimView>`（双缓冲/`Arc<Mutex<Arc<...>>>` 或 `std::sync::atomic` 指针封装——零第三方依赖；`ArcSwap` 非必需）；对 UI/渲染只暴露 `Arc<dyn WorldView>`。

**③ SimTick 驱动（`wb_sim::Scheduler` + `SimSession::step_one` + 宿主 `TickClock`）**

- 内核：`wb_sim::schedule::Scheduler::run_tick(tick, &mut executor, &mut observer)`（8 阶段固定顺序；阶段内 `(sys, variant)` 全序）；执行器在 `SimSession` 内按 `FreqSpec.sys` 映射到子系统（`tick_life`/`step_economy`/`planning_phase_step`/`tick_story`/`step_weather`/`step_hazards`/`step_ecology`/`step_poli`…）；`BudgetGuard` 固定工作量 + 降级；`PhaseObserver` 采阶段 checksum。
- 宿主：`TickClock`（纯整数，放 `wb_app::session` 或 `wb_sim::session`）：

```rust
pub struct TickClock { acc_us: u64, speed: u8 /*1,2,5,10*/, paused: bool, step_pending: u32 }
impl TickClock {
    pub fn plan(&mut self, real_dt_us: u64) -> u32; // 1×=10 tick/s；每帧最多补 MAX_CATCHUP=4 tick；暂停除 step 外为 0
    pub fn speed_achieved(&self, committed: u32, due: u32) -> SpeedReport;
}
```
- 无头：`wb_headless::driver::SimDriver` 保留为 CLI/基准适配 trait（`init/step/state_hash/metrics`），由 `RealDriver` 包装 `Box<dyn GameSession>`；不另造 tick 循环。
- 替换价值：换调度/系统编排只改 `wb_sim::session` 内部；`wb_app`/`wb_headless` 只依赖 `GameSession`。

**④ Command / Intent 总线（现有 `wb_api::command` + `wb_sim::command`）**

- 现有：`Command{seq,commit_tick,issuer,kind}`、`CommandKind::Power(PowerOp)`（`#[non_exhaustive]`）、`Intent/IntentKind`（脚本预留）、`CommandQueue::{submit,drain_ordered}`、`Issuer::{Local,Player,Mod,Narrative,Replay}`；`wb_sim::command::power_command(seq,tick,PowerOp)`。
- V0 结论：**5 个神力全部可用 `CommandKind::Power(PowerOp)` 表达**（content `powers.ron` 有 `fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake/…`（V0 demo 8 项；`spawn_herd` 延后）），V0 **无需扩展 `CommandKind`**；速度/暂停/逐步是**会话控制**（`GameSession::set_speed/set_paused/request_step`），不是世界命令、不改 `world_hash`（12 §10.2）。
- `PowerId(u16)` ↔ `PowerDef.id: String`：由 `ContentBundle.power_index()`（确定性排序后编号，随 `content_hash` 入档）绑定；存档保存 `content_hash`，读档验证一致。
- 回执链：`UI → session.submit(cmd) → Phase Command drain → PowerService.resolve/apply → Receipt` 回到宿主：`Receipt::Applied{affected,…}`/`Refused{reason}` → `SessionEvent::PowerUsed/PowerRefused` → toast + 编年史 + 音频 cue。
- 端口 trait（供 UI/测试 mock）：`pub trait CommandSink { fn submit(&mut self, kind: CommandKind, target: Option<TargetRef>) -> Receipt; }`（wb_app 用它封装 seq/commit_tick/issuer）。

**⑤ ContentSource（`wb_api::content` 纯端口 + `wb_sim::content` 桥 + `wb_data` 加载）**

```rust
pub struct ContentFile { pub path: String, pub text: String }
pub struct ContentFiles { pub files: Vec<ContentFile> }   // 宿主导入（dir 或 embedded 或测试内存）
pub trait ContentSource: Send + Sync {
    fn read(&self) -> Result<ContentFiles, ContentError>;
    fn pack_id(&self) -> &str;
}
pub struct ContentBundle { /* 纯数据：powers: Vec<PowerDefView>+id->PowerId, species: Vec<SpeciesView>, biomes:[BiomeView;26], chronicle_templates, names, content_hash, diagnostics(ok) */ }
```
- 实现：`wb_app::assets::DirContentSource`（dev：`content/` 目录，std::fs 读取，仅宿主）、`EmbeddedContentSource`（发布单二进制，`include_str!` 或构建生成表）、`wb_sim::content::MockContentSource`（测试）。转换：`wb_sim::content::build_bundle(files: &ContentFiles) -> Result<ContentBundle, ContentDiagnostics>`（内部构造 `wb_data::SourceSet` 调 `load_sources` 纯函数——**不用 `load_dir` 的 fs 路径**，或经 `wb_headless` 调 `load_dir`）。
- 必须同时修复布局：V0-05 把 `content/` 的根级文件移/读到 `biomes/`、`powers/`、`goods/`、`recipes/` 子目录（或扩展 `wb_data::read_dir` 识别根级 `BiomeFile/PowerFile/GoodFile/RecipeFile`）；V0 最小加载集：`creatures/`、`rules/`、`biomes/`、`powers/`、`species_prototypes/`、`schema.ron`、`registry.ron` + `lore/chronicle_templates.ron`（若 schema 未补则 V0 内置同款模板到 `wb_sim::content::default_templates` 过渡，并登记欠账）。
- 替换价值：换内容包（C0/C1/C2/Mod 包）只增 `ContentSource` 实现；内核通过 `ContentBundle` 查表；测试用小型 `MockContentSource`（3 物种 3 神力）秒跑。

**⑥ SaveCodec（`wb_api::session` 端口 + `wb_save` 实现 + `wb_sim::session` 的 `SessionSaveSource`/`SaveSectionProvider`）**

```rust
pub trait SessionSaveSource {                 // SimSession 实现
    fn meta(&self) -> SaveMetaView;            // seed/tick/world_id/gen_version/gen_t/content_hash/size/style
    fn write_sections(&self, out: &mut dyn SectionWriter) -> Result<(), SaveError>; // 段 5/7/14/16/18/18D…真实编码
}
pub struct SaveMetaView { pub seed: u64, pub tick: u64, pub world_id: u128, pub size: u32, pub style: u8, pub gen_version: u32, pub gen_t: u32, pub content_hash: [u8; 32], pub population: u32 }
pub struct LoadedSession { pub meta: SaveMetaView, pub terrain: TerrainPlane, pub sections: BTreeMap<u8, Vec<u8>> } // 纯数据
pub trait SaveCodec: Send + Sync {
    fn encode(&self, src: &dyn SessionSaveSource) -> Result<Vec<u8>, SaveError>;
    fn decode(&self, bytes: &[u8]) -> Result<LoadedSession, SaveError>;   // 校验 magic/TOC/hash；损坏拒载
    fn peek(&self, bytes: &[u8]) -> Result<SaveMetaView, SaveError>;      // 存档列表元数据
}
```
- 实现：`wb_save::WbsvCodec`（封装 `SaveBuilder`/`SaveReader` + 18A 地形 RLE + 新段编码；WB_SV 现有 `SectionWriter`/段号不改）；Mock：`wb_save::MemoryCodec`（测试）。
- 段建议（沿用 0–22，不新造段号）：段 5 clock；段 7 roster（把 `TestEntity` 换成真实 `Person`/`Household`/`LifeState` 编码，新旧以段版本号区分）；段 8 kin_edges；段 11 jobs_ops（冷却/时间轮项）；段 14 facts（`HistoryEvent`）；段 16 world_state（+16C weather、16B ecology）；段 18 terrain；段 18D gen_meta；段 19/20 mod。
- 宿主：`wb_app::session::SaveStore`（槽位文件读写、自动存档，`FsSaveStore`/`MemorySaveStore`）；自动存档排进 `TimingWheel`（`AUTO_SAVE`），不读墙钟。
- 替换价值：换存档格式/压缩只换 `SaveCodec` 实现；`SimSession` 与前端不变。

**⑦ Renderer（`wb_render` 定义端口 trait；`wb_app::render` 实现）**

```rust
pub struct RenderFrameInput<'a> {
    pub view: &'a dyn WorldView, pub camera: &'a PixelCamera, pub delta: Option<&'a FrameDelta>,
    pub fx: &'a [FxEvent], pub selection: Option<PermId>, pub tick: Tick, pub lod: RenderLod, pub lighting: &'a LightingUniforms,
}
pub trait SceneRenderer {
    fn prepare(&mut self, frame: &RenderFrameInput) -> RenderStats; // CPU：可见块、网格/实例、排序合批（可用 wb_render 现有函数）
    fn submit(&mut self);                                           // GPU 上传/绘制（Bevy 实现）
    fn screenshot(&mut self, path: &str) -> Result<(), RenderError>;
    fn stats(&self) -> RenderStats;                                 // draw_calls/instances/overdraw
}
```
- 实现：`wb_app::render::BevySceneRenderer`（V0：地形 chunk mesh 或 sprite 瓦片 + 实体 sprite + 粒子 + 昼夜 tint；V1：48B 实例批 / 单 pass 光照 WGSL）；`wb_render::backend::NullRenderer`（CPU 统计，供无头/测试）。
- 替换价值：渲染不好只看 `wb_app::render` + `wb_render`，模拟/存档/UI 完全不动；反过来换 GPU 后端（如自研 wgpu）只换 `SceneRenderer` 实现。
- 注意：`wb_render` 不管 Bevy；`wb_app::render` 把 `ChunkMeshData` 转 Bevy `Mesh2d` 或用 `Sprite` 渲染；`TerrainArt` 由 `ContentBundle`（biomes + palette）生成，替换占位 `BIOME_BASE_COLORS`。

**⑧ UiBackend（`wb_app::ui` 端口 trait + 纯数据 `UiModel`）**

```rust
pub struct UiFrameModel { pub screen: ScreenId, pub panels: Vec<PanelModel>, pub widgets: Vec<WidgetModel>, pub toasts: Vec<ToastModel>, pub cursor_tool: Option<Tool>, pub hover: Option<UiHitId>, pub scale: f32 }
pub enum UiAction { NewGame{…}, Load{slot: u32}, Save{slot: u32}, SetSpeed(u8), TogglePause, Step, SelectTool(ToolKind), PickEntity(PermId), PickCell(Cell), OpenPanel(PanelId), ClosePanel, Quit, … }
pub trait UiBackend {
    fn present(&mut self, model: &UiFrameModel) -> Vec<UiAction>;   // 渲染并收集本帧动作（Bevy 实现按 model 重建/更新节点）
    fn hit_test(&self, pos: Vec2) -> Option<UiHit>;                  // 供命中优先：UI 命中→不传世界工具
    fn debug_rects(&self) -> Vec<UiRect>;                            // 响应式重叠与截图验收
}
```
- 实现：`wb_app::ui::BevyUiBackend`（`bevy_ui` + `bevy_ui_widgets` + 自研 Theme/IconAtlas）；`wb_app::ui::NullUiBackend`（无 GPU：录制 model/动作序列，供 `--screenshot-script` 与 UI 逻辑单测）；未来 `EguiDebugBackend`（仅 debug）。
- 模型构建：`wb_app::ui::model::build(&SessionView, &mut UiState) -> UiFrameModel` 是**纯函数**（无 Bevy），可单测屏幕状态机与面板字段；这样“UI 不好→换 UiBackend（或改 model），不动模拟”。

**⑨ AudioBackend（已有 `wb_render::audio::backend::AudioBackend`）**

- 现有：`trait AudioBackend { start(voice, asset_key); stop(voice); set_volume(bus, q12); fade(voice, target_q12, ticks) }`；`NullBackend`（记录调用）；`AudioDirector::{play_cue, on_event, update_music, flush}` + 270 cue 表 + 4 总线 + 24 声部。
- 实现：`wb_app::audio::KiraAudioBackend`（bevy_kira_audio 0.27.1 + kira 0.12.6，关闭 Bevy 默认 `audio` feature）；V0 可先 `NullBackend` + `--audio-null` JSONL 验证事件→cue；替换/静默不碰模拟（不进 `world_hash`）。

**⑩ InputBackend（`wb_app::input` 端口 trait）**

```rust
pub struct InputFrame { pub pointer_px: [f32; 2], pub buttons: u8, pub wheel: f32, pub keys_down: Vec<u16>, pub keys_pressed: Vec<u16>, pub modifiers: u8, pub text: Option<String>, pub viewport: [u32; 2] }
pub trait InputBackend { fn poll(&mut self) -> InputFrame; }
```
- 实现：`BevyInputBackend`（winit 事件聚合）、`ScriptedInputBackend`（按脚本注入点击/按键/滚轮，供 `--screenshot-script`、自动化 UI 测试、录屏演示）、`NullInputBackend`。
- `InputRouter`（纯逻辑）：`InputFrame → (UiAction | WorldToolAction)`：先 `UiBackend::hit_test`，UI 消费则不落世界（11 §2.2 命中优先）；再将世界操作转为 `Tool` 状态 / `Command`。

**⑪ EventStream / Chronicle（`wb_api::chronicle` 端口 + `wb_sim::story` 数据）**

```rust
pub struct EventView { pub id: u64, pub tick: u64, pub category: u16, pub importance: u8, pub actor: Option<PermId>, pub cell: Option<Cell>, pub text_key: String, pub args: Vec<i64>, pub narrative: bool }
pub struct ChronicleRowView { pub tick: u64, pub text: String, pub category: u16, pub importance: u8, pub cell: Option<Cell> }
pub trait ChronicleView: Send + Sync {
    fn recent(&self, limit: usize) -> Vec<EventView>;               // 最近事实/事件（编年史面板、toast 源）
    fn entries(&self, kind: u8, limit: usize) -> Vec<ChronicleRowView>; // 0=全部/1=世界/2=聚落/3=个人
    fn person_timeline(&self, id: PermId) -> Vec<ChronicleRowView>;
    fn story_cards(&self) -> Vec<StoryCardView>;                    // V0 可空；V1 接 Sift
}
```
- 实现：`wb_sim::session::SimChronicle`（薄封装 `StoryState`：`EventLog` + `ChronicleIndex` + 模板填词 `text_key + args → String`）；模拟内部的生产者：Phase Event 把 `LifeEvent`/`PowerUsed`/`WeatherChange`/`Hazard`/`WorldCreated` 转 `HistoryEvent` 写入 `EventLog`。
- 宿主：HUD toast / 编年史面板 / 观察器个人史 / 音频导演（`SessionEvent` → `AudioEvent`）只读此端口；测试 mock `Vec<EventView>`。

**⑫ AssetSource（`wb_app::assets` 端口 trait）**

```rust
pub trait AssetSource: Send + Sync {
    fn read(&self, path: &str) -> Result<Vec<u8>, AssetError>;
    fn exists(&self, path: &str) -> bool;
    fn list(&self, dir: &str) -> Result<Vec<String>, AssetError>;
}
```
- 实现：`FsAssetSource(root: PathBuf)`（dev：`game/assets/`）、`EmbeddedAssetSource`（`include_bytes!` 生成的静态表，发布单二进制，V1/V4）、`MockAssetSource`（测试内存）；`ProceduralAssetSource` 仅保留给 unit test/smoke（**不得作为 V0 发布资产**）。
- 消费者：`wb_app::assets`（atlas PNG+RON、字体 TTF/OTF、音频 OGG、图标）、主题、`wb_render::atlas` 元数据解析、`UiBackend`。

**附加端口**：`Theme`（9 令牌常量来自 `wb_render::palette::UI_TOKENS` + `theme.ron`）；`SaveStore`（槽位/自动存档/列表/删除，见 ⑥）；`DebugPanel`（`wb_api::ui::DebugPanel`，F1/F3 dev feature）。

### 3.3 每层可独立 mock / 替换 / 快速修改（替换演练）

| 症状（审校发现） | 只改哪里 | 不动哪里 | 替换演练（验收即测试） |
|---|---|---|---|
| 画面/渲染不好（性能、观感、shader） | `wb_app::render`（`SceneRenderer` 实现）+ `wb_render`（CPU 契约/调色板/图集） | `wb_sim`、`wb_save`、`wb_api` 类型、UI 模型 | 换 `NullRenderer` / 新的 `BevyInstanceRenderer` 跑同一 `v0_slice`，哈希不变；截图基线对比 |
| 模拟不好（行为不真实、卡顿、确定性） | `wb_sim::session` 子系统接线 / 对应 `wb_sim::{life,ai,...}` 模块；可替换为 `GameSession` 另一实现 | `wb_app`、`wb_headless` 外壳、`wb_save` 格式（只依赖 `SessionSaveSource`） | `MockSession` 驱动 app 全流程；`SimSession` 双实现同 seed 2000 tick 同 hash |
| UI 不好（布局、风格、交互、CJK） | `wb_app::ui`（`BevyUiBackend` 或换 `UiBackend`）/ `wb_app::screens` / `theme` | 模拟、渲染世界、存档 | `NullUiBackend` 跑 UI 逻辑单测；换后端只替换插件注册 |
| 音频不好 / 无设备 | `wb_app::audio`（`AudioBackend`/`KiraAudioBackend`） | 其余全部（音频只读事件流） | `--audio-null` 输出 JSONL；开/关音频 `world_hash` 相同 |
| 输入/平台 | `wb_app::input`（`InputBackend`） | 其余 | `ScriptedInputBackend` 复现 V0 全流程；`NullInputBackend` 冒烟 |
| 存档格式/压缩/迁移 | `wb_save::WbsvCodec` 或换 `SaveCodec` 实现 | `SimSession` 只实现 `SessionSaveSource` | `MemoryCodec` 单测；损坏样例拒载；DA-06 往返 |
| 内容/Mod 数据 | `ContentSource` 实现 + `content/` | 内核查表通过 `ContentBundle` | `MockContentSource`（3 物种 3 神力）；加 1 物种不改 Rust |
| 资产打包（目录 → 单文件） | `AssetSource` 实现 | 渲染/UI/音频 | `EmbeddedAssetSource` 与 `FsAssetSource` 产同一截图 |
| 表演层加新面板/页面 | `wb_app::screens` + `ui/model` + `screens/*.rs` | 内核/渲染/存档 | `NullUiBackend` 录 model；UI-SCR 页面状态枚举测试 |

**替换演练验收口径**：每个端口至少 1 个真实实现 + 1 个 Mock/Null；`cargo test` 覆盖“用 Mock 也能跑通 `wb_headless scenario v0_slice`（或 UI 流程）”与「替换实现不改其他 crate」。

### 3.4 `wb_app` 内部模块划分（AppShell / Screens / GameView / Hud / Panels / Input / Theme / Assets / Audio）

```text
crates/wb_app/src/
  main.rs                 入口：CLI（--screenshot/--screenshot-script/--soak/--seed/--size/--smoke/--frames…）→ AppShell::run
  lib.rs                  无 Bevy 纯逻辑再导出（保持可单测）
  app_shell.rs            AppShell：插件注册顺序、窗口/分辨率、AppState 状态机（Boot→MainMenu→NewWorld→Loading→InGame⇄Paused/SaveLoad/Settings/Error）、退出与自动存档钩子
  config.rs               AppConfig / GameStartParams（默认 1024² seed 3271 style Watershed）/ 用户设置读写（settings.ron）
  screens/
    boot.rs (UI-SCR-01)   main_menu.rs (UI-SCR-02)   new_world.rs (UI-SCR-03：种子/尺寸/风格/模式/预览)   loading.rs（生成进度）
    save_load.rs (UI-SCR-12)   settings.rs (UI-SCR-11 最小)   pause.rs   error.rs
  game_view/
    mod.rs                GameViewPlugin：每帧取 Arc<dyn WorldView> → RenderFrameInput → Renderer；选择/悬停
    camera_ctl.rs         滚轮缩放（锚点保持）、拖拽/键盘平移、LOD、边界钳制、跟随
    picking.rs            屏幕→世界→格/实体拾取（HitShape/坐标，不用像素 alpha）
    fx_player.rs          FxEvent → 粒子/闪光/震动（表现时钟，不冻结 sim）
  hud/
    top_bar.rs (UI-SCR-04)   bottom_bar.rs (UI-SCR-05 工具栏三组，powers.ron 派生)   speed_bar.rs（1×/2×/5×/10× + 实测倍率）
    toast.rs (UI-SCR-15)     minimap.rs (UI-SCR-07 最小：bake_thumbnail + 视口框)   notification.rs (UI-SCR-17 最小)
  panels/
    inspector.rs (UI-SCR-06)   chronicle.rs (UI-SCR-09 最小)   settlement.rs（V1）   power_picker.rs   help.rs（V1）
  session/
    mod.rs                SessionBridge：持有 Box<dyn GameSession>（或后台线程+通道）；提交 Command；回收 Receipt/事件
    tick_clock.rs         TickClock：10 Hz 固定步累加 × 倍速、暂停/逐步、MAX_CATCHUP、speed_achieved
    save_store.rs         SaveStore（槽位/自动存档/列表；FsSaveStore / MemorySaveStore）
  ui/
    mod.rs                UiBackend trait + NullUiBackend + UiFrameModel/UiAction
    model.rs              纯函数：SessionView + UiState → UiFrameModel（屏幕/面板/工具栏/观察器字段）
    bevy_ui.rs            BevyUiBackend（bevy_ui + bevy_ui_widgets；按 model 重建/更新；hit_test(ComputedNode)；debug_rects）
    widgets.rs            按钮/面板/九宫格/滚动区/输入框（像素主题）
    layout.rs             桌面 1440×900 基准 + 1280×720 + 响应式（顶栏 40、底栏 56、左栏 160、右栏 360）
  input/
    mod.rs                InputBackend trait + BevyInputBackend + NullInputBackend + ScriptedInputBackend
    router.rs             命中优先（UI 先于世界）、按键映射（keymap.ron）、Tool 状态机
  theme/
    mod.rs                9 令牌、UiScale、字体句柄（Fusion Pixel 12/24 + Noto 子集）、图标注册表
  assets/
    mod.rs                AssetSource trait + FsAssetSource/EmbeddedAssetSource/MockAssetSource
    atlas_loader.rs       PNG + atlas_*.ron → wb_render::atlas / 帧索引；palette.ron
  audio/
    mod.rs                AudioBackend 实现（NullBackend 先行；KiraAudioBackend）+ AudioDirector 桥（SessionEvent → cue）
  render/
    mod.rs                SceneRenderer trait + BevySceneRenderer（地形/实体/粒子/光照/天气）
    terrain.rs            可见 chunk → build_chunk_mesh → Bevy Mesh2d/Sprite（16 px/格）
    entities.rs           PermId↔Bevy Entity 映射、AnimPlayer、y 排序、选中/悬停高亮
    lighting_apply.rs     四时段/季节/天气 tint（V0 先 CPU/全局 tint；V1 单 pass WGSL）
  debug/
    mod.rs                F1/F3 调试面板（dev feature；performance HUD、实体跳转、时间轴调试）
```

**插件注册顺序**（Bevy）：`DefaultPlugins(ImagePlugin::default_nearest, Msaa::Off, Window 1280×720)` → `ThemePlugin` → `AssetsPlugin` → `InputPlugin` → `SessionPlugin`（SessionBridge + TickClock）→ `GameViewPlugin`（Renderer + camera + picking + fx）→ `UiPlugin`（BevyUiBackend + screens/hud/panels）→ `AudioPlugin` → `DebugPlugin`（dev）。宿主每帧：`poll input → UiBackend::present/hit → Tool/Command → SessionBridge::submit → TickClock::plan → step_one×n → 取新快照 → GameView/Render + HUD 更新`。

**数据流单一方向**：`Input → UiAction/Tool → Command → GameSession → (8 阶段) → WorldView 快照 + SessionEvent/Chronicle + FxEvent → Renderer / UiBackend / AudioBackend`；**反向只有 `SessionEvent`/`Receipt`**，任何视图层不得直接写世界（审校红线）。

### 3.5 契约增量与 R0 v0.4 建议（只增不改，走 `[CONTRACT-CHANGE]`）

1. `wb_api` 新增 `session` 模块（`SessionConfig/GameSession/TickReport/SessionEvent/SessionPhase/TickClock` 纯类型 + `GameSession` trait）、`chronicle` 模块（`EventView/ChronicleView/StoryCardView`）、`content` 扩展（`ContentFiles/ContentSource/ContentBundle` 视图）、`save` 端口（`SessionSaveSource/SaveCodec/SaveMetaView/LoadedSession`）、`render/audio/ui` 相关纯类型（`RenderFrameInput` 如果放 wb_render 则不需进 wb_api）。
2. `wb_api::EntityView` 增量字段或新增 `EntityExtView` 默认方法（见 ②）；`PowerHandler` 建议改为 `&mut self` 的 apply 或由 `wb_sim::session::PowerService` 承接并在文档注明 `PowerHandler` 为只读预览端口。
3. `wb_app` 依赖边：声明 R0 已允许的 `wb_app → wb_sim / wb_save`；`wb_app → wb_data` 推荐不增（走 `wb_sim::content` 门面），如需增走 R0 v0.4。
4. `wb_render::tiles::TerrainArt` 增加由内容驱动的构造（`from_content(biomes, palette, atlas)`），占位 `BIOME_BASE_COLORS` 仅测试用。
5. `wb_save` 段 7/14/16 真实编码结构：在 12 章 owner 处登记 v0 编码与版本号；段号 0–22 不变。
6. `wb_data::load::read_dir` 兼容根级 `biomes.ron/powers.ron/goods.ron/recipes.ron`（或 content pack 搬到子目录）；补 V0 所需最小 schema（`lore/chronicle_templates`、`weather` 若 wx 合入）。

---

## 4. V0 垂直切片任务分解（V0-00…V0-18）

### 4.1 拆分原则（每个任务都必须服从「不是 demo 拼接」）

1. **接入统一会话**：除纯资产/工具任务外，每个任务交付的代码必须被 `GameSession` / `SessionBridge` / `SaveCodec` / 主循环中至少一处真实消费；禁止产出只被单测/示例调用的「演示模块」。
2. **可合入、可验证**：每任务 = 一个 worktree + 一个分支 + 明确验收命令（测试 / JSON 指标 / 截图），合并门禁 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked` 全绿 + 独立审校。
3. **不重复造循环**：`wb_app` 与 `wb_headless` 只能调用 `wb_sim::session`；`real_driver` 必须改为 `GameSession` 适配器。
4. **每个合并回答 D40 一问**：「这对‘新游戏→看到→时间→生物→神力→编年史→存读档→继续’贡献了哪一步？」
5. **确定性期限**：所有世界写入走 `Command`/`EditState`/`WbSim` 内部固定步；表现层（渲染/UI/音频/输入）不得写世界、不得消耗模拟 RNG。

### 4.2 任务总表

> 规模为粗略估算（S ≤ 1 人日、M = 2–3 人日、L = 4–6 人日、XL ≥ 7 人日；`[估算]`，仅用于派工排序与并行度，不作承诺）。「派发状态」：**立即** = 依赖已在 main；**待合** = 需等对应分支审校合并（可先做不依赖部分，标注 `可先起`）。

| ID | 目标（交付物） | 涉及 crate / 文件 | 接口 / 产出 | 依赖 | 验收命令 / 证据 | 规模 | 派发状态 |
|---|---|---|---|---|---|---|---|
| **V0-00** | 合并列车：i6-content（+content-batch2 按需）、i6-wx、i6-eco、i6-poli（可选）、i6-timeline（可选）、i5-atlas、i1-wbhash、i2-wbmod 审校修复后合入 main；解决 `atlas.rs` vs `atlas/`、`wb_sim/lib.rs`、`wb_render/lib.rs` 并集冲突；`i6-realdriver` WIP 留待 V0-08 收编（不直接合） | 主进程 + 合并 runner；`crates/wb_render/src/atlas/`、`crates/wb_sim/src/lib.rs`、`Cargo.lock` | main 上具备 `wb_sim::wx`、`wb_world::ecol`、`wb_sim::poli`、`wb_render::atlas`(AtlasMeta/ArtDef/registry)、`wb_data` content pack | 各分支 P1 修复 + 复验 | `cargo test --workspace --locked`；`git log main` 含各 merge；`cargo tree -p wb_render` 仍无 wb_sim/wb_world | —（并行合并） | 立即（主进程调度） |
| **V0-01** | `wb_api` V0 契约增量：新增 `session`（SessionConfig/GameSession/TickReport/SessionEvent/SessionPhase/TickClock）、`chronicle`（EventView/ChronicleView/StoryCardView）、`content` 扩展（ContentFiles/ContentSource/ContentBundle）、`save` 端口（SessionSaveSource/SaveCodec/SaveMetaView/LoadedSession）、`EntityExtView` + `WorldView::entity_ext` 默认方法；`PowerHandler` 说明/签名调整 | `crates/wb_api/src/{session.rs, chronicle.rs, content.rs, view.rs, power.rs, command.rs, lib.rs}` | 以上纯类型与 trait；`wb_api/src/lib.rs` 文档与 `tests/size_report.rs` 更新 | 无 | `cargo test -p wb_api --locked`；`cargo test -p wb_api --test size_report`；对象安全断言；`cargo clippy -p wb_api -D warnings` | S–M | **立即** |
| **V0-02** | `wb_sim::session` 会话宿主：`SimSession` 聚合 `WorldMap`+`GenOutput` 元数据+`LifeState`+`EconState`+`AiState`+`StoryState`(+`wx`/`ecol` 待 V0-00)+`Scheduler`+`TimingWheel`+`CommandQueue`+`BudgetGuard`+`EditState`；实现 `GameSession::step_one`（8 阶段经 `Scheduler::run_tick` 执行器映射到 `tick_life`/`step_economy`/`planning_phase_step`/`tick_story`/`step_weather`/`step_ecology`）；`SimView`/`SimViewSource` 实现 `WorldView`/`ViewSource`（tile/entity/in_rect/in_radius/visible_chunks/FrameDelta）；`StateHash@50`/`world_hash@400` cadence；`save_sections` 骨架 | `crates/wb_sim/src/session/{mod.rs, host.rs, tick.rs, systems.rs, view_source.rs}`、`crates/wb_sim/src/lib.rs` | `GameSession`、`ViewSource`、`SnapshotSource`、`SaveSectionProvider`；`step_one() -> TickReport` | V0-01；wx/ecol 接入选在 V0-00 之后（先 feature/可选字段 stub） | `cargo test -p wb_sim --test session_smoke`（双实例 2000 tick 同 `state_hash`；`tile(cell)`==`WorldMap` 单元格；`in_rect` 按 PermId 升序；dirty→FrameDelta）；`cargo test --workspace --locked` | L–XL | **立即**（可先起；wx/ecol 接线待 V0-00） |
| **V0-03** | 会话存档往返：`SimSession` 实现 `SessionSaveSource` + 真实段编码（段 5 clock、7 roster/life、8 kin、11 jobs/冷却、14 facts、16 world_state/16B eco/16C wx、18A terrain、18D gen_meta）；`wb_save::WbsvCodec` 实现 `SaveCodec`（encode/decode/peek；校验与损坏拒载）；`SaveStore`（Fs + Memory）；自动存档排进时间轮 | `crates/wb_sim/src/session/{save.rs, restore.rs}`、`crates/wb_save/src/{session_io.rs, container.rs, entities.rs(真实编码替代 TestEntity 待 12 章登记)}`、`crates/wb_app/src/session/save_store.rs` | `SessionSaveSource` + `SaveCodec`；DA-06 | V0-02；V0-01 | `cargo test -p wb_save --test session_roundtrip`（save@400→load→续跑 400 与连续跑 `world_hash` 一致；1 字节损坏→`ChecksumMismatch` 且原档不变；`save_bytes` ≤ 8 MiB@1024²）；`cargo test -p wb_sim --test save_restore` | L | V0-02 后（可先写编码器与测试夹具，立即起） |
| **V0-04** | 内容加载接入与布局修复：`ContentSource`（Dir/Embedded/Mock）+ `wb_sim::content::build_bundle`（经 `wb_data` 纯解析/校验/索引）；修 `content/` 布局（根级 `biomes.ron/powers.ron/goods.ron/recipes.ron` 移到子目录或扩 `wb_data::read_dir`）；V0 最小加载集 + `PowerId↔PowerDef.id` 映射表 + `SpeciesView/BiomeView`；`content_hash` 入 `SessionConfig`/存档 | `crates/wb_data/src/{load.rs, source.rs}`、`crates/wb_sim/src/content/{mod.rs, bundle.rs}`、`game/content/`（分支合入后） | `ContentSource`、`ContentBundle`、`PowerRegistry`、`SpeciesTable`、`BiomeTable` | V0-01；**待 V0-00（i6-content 合入）**；可先做 adapter+Mock | `cargo test -p wb_sim --test content_bundle`（加载 content/ 后 0 error：41 物种 / 52 神力 / 26 群系 / 96 规则计数≥；`content_hash` 稳定）；`wb_headless validate-content --dir content` 退出 0（若随 V0-08 提供 CLI） | M | **待合**（可先起 DTO/adapter） |
| **V0-05** | 火种开局与 Session 初始化（bootstrap）：`SessionBuilder::new(cfg, content)` → `wb_world::gen::generate(GenParams)` → `LifeState`/`AiState`/`StoryState`/（可选 eco）初始化 → 火种 2–4 处（`GenOutput.sites`）× 3–6 户 × 2 成人 `Roster::spawn` + 户/关系；按 content 在群系生成初始动物群（见 V0-06 或简版）；空白/压力模式；世界创建事实入 EventLog；时间轮预约 | `crates/wb_sim/src/session/bootstrap.rs`、`crates/wb_sim/src/content/` | `GameSession::new` 初始化路径；火种计数/位置可查 | V0-02、V0-04（可先用内置最小物种表） | `cargo test -p wb_sim --test bootstrap`（seed 3271 1024²：2–4 处、户数/成人计在区间；全海配置 `Err`；同 seed 两次一致）；`wb_headless scenario v0_slice` 首段断言 | M | V0-02 后；**立即**可起（站点/生成已备） |
| **V0-06** | 生物个体与可观察行为：复用/扩 `LifeState`（人）+ 新最小 `wb_sim::fauna`（动物个体表：物种/位置/需求/状态机：游荡/觅食/受惊/捕食/繁殖/死亡；`PassGrid` 移动经 `wb_path`）；人：活动/原因/目标字段（`EntityExtView` 数据源：觅食/吃/休息/回家/逃）；预测/寻路限预算；可接入 `AiState`/规则；动物 spawn 在群系 | `crates/wb_sim/src/{fauna/*.rs, session/systems.rs, life/*.rs(征用字段)}`、`crates/wb_path` 调用点 | `EntityExtView{species,action,anim,facing,age,needs,health}`；行为输出；事件（出生/死亡/捕食/进食）→ EventLog | V0-02、V0-05（物种表）；`i6-eco` 合入后可选升级 | `cargo test -p wb_sim --test behaviors`（600 tick 内至少发生移动/觅食/出生/死亡若干；`first-accident` 狼追鹿最小子集；确定性）；`wb_headless scenario` 断言计数 | L | V0-02/05 后（部分立即可起） |
| **V0-07** | 神力管线 V0：`PowerService`（`preview=resolve=apply` 纯核；`PowerRegistry` 按 `PowerId`）；V0 神力：`fire`（点燃：EditState/WorldMap 火状态 + 火蔓延最小 2a）、`rain`（WeatherCell/wx 或最小湿度+灭火）、`lightning_storm`（雷暴连击：击点+起火/伤害）、`spawn_person`（投放个体并入名册；`spawn_herd` 延后 V1）、`bless`/`heal`（增益/恢复）、可选 `meteor`；`RefuseReason`（越界/海/无目标/太快…）；`Receipt`；`FxEvent`；`PowerUsed/PowerRefused` 事实事件；冷却表 | `crates/wb_sim/src/session/{power.rs, cooldown.rs}`、`crates/wb_sim/src/wx/*`（合入后）、`crates/wb_world/src/edit/*` | `PowerService::{preview, resolve, apply}`；`CommandKind::Power(PowerOp)` 处理；`Receipt` 回流 | V0-02、V0-01；V0-04（PowerDef 表）；`i6-wx` 合入（或先用简单湿度+火焰状态） | `cargo test -p wb_sim --test powers_v0`（每神力：合法 → `Applied affected>0` + 世界状态变化 + Fx + EventLog；非法 → `Refused(reason)`；preview 与 apply 一致；双跑确定性）；`wb_headless scenario v0_slice` 神力断言 | L | V0-02 后；**可先起**（核心纯函数 + 最小火/湿） |
| **V0-08** | 真实无头驱动 `wb_headless`：`RealDriver` 包装 `Box<dyn GameSession>` 实现 `SimDriver`（替换 ToyDriver 默认）；`scenario v0_slice` + `first-minute`（最小）场景文件；`gen` / `map-preview` / `validate-content` 子命令；四类产物（trace/events/metrics/screenshots）、`MetricsReport` 必填字段；`--out/--json`；退出码 | `crates/wb_headless/src/{real_driver.rs(收编 WIP), driver.rs, cli.rs, runner.rs, scenario_file.rs}`、`crates/wb_headless/scenarios/v0_slice.ron` | `SimDriver` 适配 `GameSession`；`v0_slice` 场景 | V0-02、V0-05、V0-07；V0-03（save/load 断言） | `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --out out/v0 --json` 退出码 0；`metrics.json` 字段齐全；双跑 hash 一致；save@120+load 续跑 hash 一致 | M–L | V0-02 后；**可先起**（适配壳 + CLI） |
| **V0-09** | `wb_app` 会话桥 + 主循环：`wb_app/Cargo.toml` 加 `wb_sim/wb_save` 依赖（CI 白名单更新）；`session/` 模块：持有 `Box<dyn GameSession>`（V0 单线程固定步或 mpsc 后台线程，二者取一并在报告说明）；`TickClock`（10 Hz×倍速、暂停/逐步、MAX_CATCHUP=4、实测倍率）；命令通道与回执/事件流；快照发布与读取 | `crates/wb_app/src/session/{mod.rs, tick_clock.rs, save_store.rs}`、`crates/wb_app/Cargo.toml`、`crates/wb_app/src/app_shell.rs` | `SessionBridge`、`TickClock`、`save_store`；`AppConfig --seed/--size/--auto-start` | V0-01、V0-02；V0-04/05 做真实开局（先可 mock） | `cargo test -p wb_app --lib`（TickClock 纯单测：60 fps 墙钟 1 s→10 tick；10× 不丢步上限；暂停=0）；`cargo run -p wb_app --features bevy_view -- --auto-start --frames 120`（日志 tick>0）；`cargo test --workspace --locked` | M–L | **立即**（接口层 + 纯逻辑），接真会话待 V0-02 |
| **V0-10** | `wb_app` 真实世界渲染绑定 + 相机 + 输入：`GameView` 用 `SimView` 替换 `DemoWorld`；可见 chunk → `build_chunk_mesh` 或 sprite 瓦片（26 生境基色来自 `ContentBundle`/palette）；实体 sprite/动画（`EntityExtView`→`AnimPlayer`/图集帧）；`PixelCamera` 平移/鼠标轮缩放锚点/键盘；渲染 LOD（`RenderLodState`）三档 + 远景聚合（最小）；`FxEvent` 粒子（火/雨/闪电/选中环/预览圈）；四时段 tint；拾取（屏幕→格/实体）；每帧更新而非 Startup 一次性 | `crates/wb_app/src/game_view/*`、`crates/wb_app/src/render/*`、`crates/wb_render/src/tiles.rs`（TerrainArt 由内容构造） | `SceneRenderer` 实现 `BevySceneRenderer`；`RenderFrameInput`；`GameViewPlugin` | V0-02/03（SimView）、V0-09、V0-15（真实图集可回退程序图集先联调） | 截图 3 张（近/中/远）；`cargo test -p wb_app camera`（锚点保持、LOD 阈值）；`cargo test -p wb_app --lib`；帧率采样写入 metrics | L–XL | V0-09 后；可先以 `SimView`/adapter 起 |
| **V0-11** | `wb_app` AppShell 屏幕与主题框架：启用 bevy `bevy_ui/bevy_text/bevy_input/bevy_picking`（按 0.20.1 Cargo feature 实读；`bevy_ui_widgets` 视需加入授予表）；`AppState` 状态机（Boot→MainMenu→NewWorld→Loading→InGame→Paused/SaveLoad/Settings/Error）；`Theme`（9 令牌、`UiScale`、Fusion Pixel 12 + Noto 子集字体、九宫格）；`UiModel`/`UiBackend` trait + `BevyUiBackend` + `NullUiBackend`；`screens/{boot,main_menu,new_world,loading,error}`；加载画面在后台/非冻结（gen 1024² ≈0.70 s release） | `crates/wb_app/src/{ui/*, screens/*, theme/*, assets/*, app_shell.rs}`、`crates/wb_app/Cargo.toml` | `UiFrameModel`/`UiBackend`/`UiAction`；`AssetSource`；`Theme` | V0-09；V0-15（字体/图集）；T-01 可先做纯布局 | `cargo run -p wb_app --features bevy_view -- --screenshot-script screens`（主菜单/新世界/加载 3 张图）；`cargo test -p wb_app --lib ui_model`；`NullUiBackend` 状态机测试 | L | 可先起（纯模型 + 布局）；真 UI 待 bevy feature 授权 |
| **V0-12** | HUD + 工具栏 + 观察器 + 编年史 + 存读档面板（V0 最小 UI）：顶栏（世界名·种子 / 年季日时段 / 人口 / 倍率）；底栏三组工具栏（观察/投放/神力；神力由 `ContentBundle` 派生）；速度条（暂停/逐步/1×/2×/5×/10× + 实测倍率）；toast；观察器（点选人/动物→姓名/性别/年龄/动作/原因/目标/需求/健康/位置）；编年史/事件列表（`ChronicleView` 渲染模板）；存档面板（保存/读取/继续/元数据/错误提示）；小地图（`bake_thumbnail`+视口框）；悬停预览圈与落点合法性色 | `crates/wb_app/src/{hud/*, panels/*, ui/bevy_ui.rs, ui/model.rs}` | `UiModel` 面板模型；`UiAction` 全部接线到 `SessionBridge`/`SaveStore` | V0-11、V0-10、V0-07、V0-03、V0-06（观察器字段） | `wb_app --screenshot-script hud`（HUD/观察器/编年史/神力预览/存档 6 张）；`NullUiBackend` 流程测试；`cargo test --workspace --locked` | L–XL | V0-11 后（模型层可更早） |
| **V0-13** | 美术资产 A1-lite 与 `artqa`：`assets/art/{palette.ron, atlas_world.png+ron, atlas_entities.png+ron, atlas_ui.png+ron, icons/*}`、`assets/fonts/{fusion-pixel-12px.ttf, noto-sans-sc-subset.otf, OFL.txt}`；内容：26 生境基础瓦片（16×16；海洋/浅海/沙滩/草地/森林/丘陵/山/雪/荒漠/沼泽/河流/湖/冰等 ≥12 类可辨 + 2–3 变体）、人形 16×24（idle 4f/walk 6f/work 4f，e/n/s 三向 + w 翻转，10 fps，脚点锚定）、≥8 物种（鹿/狼/兔/羊/鱼/鸟/龙…）idle+walk、树/岩石/矿、5 神力 + 6 工具栏 + 导航图标（28×28 内容 + 2 px 留白 + 1 px `#2a1a12` 描边 ≤16 色）、UI 九宫格与令牌色块、选中环/预览圈；`tools/art/pack_atlas`（PNG+RON+manifest）与 `tools/art/artqa`（调色板 64 色/P60=`#ff3b30`、alpha 二值、四边透明、帧锚点脚线漂移 ≤1 px、24 px 可辨、图标唯一性、图集不重叠/gutter≥2）；许可：原创/OFL 字体 + `CREDITS` | 新目录 `game/assets/**`、`game/tools/art/**`、`crates/wb_render/src/atlas/` 元数据解析（V0-00 合入后） | `palette.ron`/`atlas_*.ron`/`manifest`；`artqa` 报告 | 无（纯资产/工具，可与代码并行；字体下载需联网/OFL） | `node tools/art/artqa/check.mjs`（或 Rust 版）0 hard fail；截图含真实美术；`palette_lint` 64 色唯一 | L（可拆 2 个子进程：世界/生物 + UI/图标/字体） | **立即**（最高优先并行支线） |
| **V0-14** | 输入与脚本自动化：`InputBackend`（Bevy + Scripted + Null）；`InputRouter`（UI 命中优先、快捷键：空格暂停、1/2/5/0 倍速、WASD/方向平移、滚轮缩放、点击/拖拽神力、Esc 面板、F 跟随）；`--screenshot-script <file>` 解析（步骤：等待/截图/点击坐标/点击世界格/按键/改速/保存/退出） | `crates/wb_app/src/input/*`、`crates/wb_app/src/session/script.rs` | `InputBackend`、`ScriptedInputBackend`、脚本格式 | V0-09、V0-11 | `cargo test -p wb_app --lib input_router`；`wb_app --features bevy_view -- --screenshot-script tests/scripts/v0_flow.ron` 产出全流程截图 + 动作日志 | M | 可先起（纯逻辑 + 脚本） |
| **V0-15** | 音频最小接线（可后置但接口必就位）：`wb_app::audio` 接 `AudioDirector`（main 已有 `wb_render::audio`），实现 `KiraAudioBackend`（feature 可选）或 V0 用 `NullBackend` + `--audio-null` JSONL；`SessionEvent`→`AudioEvent` 映射（UI 点击/神力/天气/出生死亡最小集合）；资产 `assets/audio/*.ogg`（原创/CC0） | `crates/wb_app/src/audio/*`、`crates/wb_app/Cargo.toml`（可选 feature）、`assets/audio/` | `AudioBackend` 实现；`--audio-null` | V0-09、V0-13（可选资产） | `wb_app --audio-null --frames 60` 输出 JSONL 含事件；开/关音频 `world_hash` 一致（AUD-T10 子集） | S–M | 可先起（Null 路径）；Kira 待依赖授予 |
| **V0-16** | V0 验收脚手架与审校：`scripts/verify_v0`（scenario v0_slice + 双跑 hash + DA-06 + 截图基线比对 + soak + HTML/JSON 汇总）；`wb_app --soak`；`tests/screenshots/v0/*.png` 基线；独立审校（D40 可玩性 + 非拼接 + 架构分层 NFR/ARCH）；U39 深度巡检；`GAME_DEV_REQUIREMENTS` 状态回填 | `game/scripts/**`、`game/tests/screenshots/v0/**`、`synthesis/qa/**`、`synthesis/ops/patrols/**` | 验收脚本与报告；审校清单 | V0-08/10/11/12/13/14 | `bash scripts/verify_v0` 全绿；审校报告 PASS；`deep-m9-*.md` P0=0/P1 关闭 | M | 最后（骨架可提前并行） |
| **V0-17** | 编年史/事件生产者接线（可与 V0-06/07 合并做）：`LifeEvent`/死亡/出生、`PowerUsed/PowerRefused`、`WeatherChange`、`HazardStarted/Ended`、`WorldCreated` → `HistoryEvent`（`wb_sim::story::EventLog`）；`SimChronicle` 实现 `ChronicleView`（recent/entries/person_timeline）；模板文案（`chronicle_templates.ron` 或内置默认）；`tick_story` 接入 Phase Event | `crates/wb_sim/src/session/{chronicle.rs, systems.rs}`、`crates/wb_sim/src/story/*` | `ChronicleView` 实现；`EventView`；模板填词 | V0-02、V0-05/06/07；i6-content（模板） | `cargo test -p wb_sim --test chronicle_feed`（600 tick 后 `recent()` 非空且含出生/神力/天气等类别；确定性）；app 编年史面板截图 | M | V0-02 后；可先起 |
| **V0-18** | 性能与稳定性门禁：`wb_app --soak 600` / `wb_headless longrun`（最小）；采样 FPS P50/P95、step_ms P50/P95/P99、peak RSS、draw_calls、tick 欠账；1024² 预算核对（`C-04` 1024² 常规 2.32/峰值 4.00 ms；`TIER-05` 60 FPS；`GATE-10` ≤512 MiB）；缓存/内存泄漏检查 | `crates/wb_app/src/debug/*`、`crates/wb_app/src/session/mod.rs`、`scripts/soak` | JSON 指标；dev overlay | V0-09/10/12 | `wb_app --soak 600 --metrics out.json` 无 panic；指标在预算内（或登记差距）；`cargo test --workspace --locked` | S–M | V0-09 后 |

### 4.3 关键路径（最短路径到「第一次真正能玩」）

```text
（可选前置：V0-00 合并 i6-content / i6-wx / i5-atlas，可与下列并行）
V0-01 (wb_api 契约)
  → V0-02 (SimSession 宿主 + SimView)
      → V0-05 (火种开局)  ─┐
      → V0-07 (神力管线)  ─┼→ V0-08 (wb_headless RealDriver/v0_slice 验证内核)
      → V0-03 (存档往返)  ─┘        │
      → V0-09 (wb_app SessionBridge/TickClock) → V0-10 (真实世界渲染+相机+输入) → V0-11 (UI 框架/屏幕) → V0-12 (HUD/工具栏/观察器/编年史/存读档面板)
                                                                                          ↓
      （并行：V0-13 资产、V0-14 输入/脚本、V0-15 音频、V0-17 编年史、V0-06 生物行为、V0-18 性能）
                                                                                          ↓
                                                                                    V0-16 (验收+审校+巡检)
```

- **关键路径任务数：10 个**（V0-01 → V0-02 → V0-05 → V0-07 → V0-09 → V0-10 → V0-11 → V0-12 → V0-14 → V0-16；其中 V0-03、V0-06、V0-08、V0-13、V0-17 为并行必要支线，若 V0-13 资产或 V0-03 存档未按时并行，会并入关键路径）。
- **首次「真正能玩」的最小闭环（可先验收的中间点，约 V0-01..V0-12 完成时）**：`wb_app` 主菜单→新世界→1024² 生成→真实 `SimView` 渲染→HUD 时间流动→点击人看观察器→施放点燃/降雨→toast+编年史→保存→退出→继续。**存档（V0-03）与真实镜像（V0-10）是“第一次能玩”的硬门槛**，缺一不可。
- **并行度**：V0-01 之后可同时开 6–10 个 worktree（V0-02/03/04/05/06/07/08/09/13/14/17），但 V0-02 的 `SimSession` 是最高耦合点：先冻结 `wb_api::session` 接口（V0-01）再并行派发其余任务，避免接口漂移返工。

### 4.4 派发建议（按波次）

- **第 1 波（立即，不依赖合并）**：V0-01（契约，最先合）、V0-13（资产，拆 2 个子进程：世界/生物图集、UI/字体/图标）、V0-09（wb_app 依赖 + TickClock 纯逻辑）、V0-14（输入端口 + 脚本解析）、V0-15（Null 音频）、V0-00 合并列车（主进程/merge runner）。
- **第 2 波（V0-01 落盘后）**：V0-02（SimSession，重点审校）、V0-04（内容 adapter，等 i6-content 合入）、V0-05（bootstrap）、V0-06（fauna/行为）、V0-07（神力）、V0-11（UI 模型/屏幕，等 bevy_ui feature 授予）、V0-17（编年史）。
- **第 3 波（V0-02 落盘后）**：V0-03（存档往返）、V0-08（RealDriver + v0_slice）、V0-10（真实渲染绑定）、V0-12（HUD/面板）。
- **第 4 波（收口）**：V0-16（验收脚手架/审校/巡检）、V0-18（性能）。
- **禁止**：另起炉灶写「演示页面」「假数据驱动图」「只跑 mock 的 UI」；每个 PR 在描述里写明接入的是哪条 `GameSession` 路径与验收命令。

---

## 5. 画面质量要求落地（V0 最低可接受 / V0 目标 / V1 目标）

> 依据：10 章《渲染与像素美术》、25 章《美术素材规格与像素动画管线》、11 章《UI 与图标设计规范》、`ART_CONTENT_PIPELINE_PLAN.md`（ART-T01…T26、M-01…M-28）、`ext-research-rendering-animation.md`、`ext-research-bevy-ui-stack.md`、`GAME_DEV_REQUIREMENTS.md` §3（ART-01…40）。**硬规格**：16 px/格（= 4 px/m）；640×360 虚拟世界画布（480×270 回退）整数倍最近邻放大；`Msaa::Off`；`nearest`；64 色唯一世界调色板（P60 = `#ff3b30`）；默认 10 fps（100 ms/帧）像素动画；320×240 以上不设第二套 LOD 阈值；纹理预算 low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体）；AI 直接像素 ≤30%、T0 关键轮廓 0%；许可白名单 CC0 / OGA-BY 3.0+ / CC-BY 4.0。

### 5.1 V0 最低可接受（M9 出口硬门槛——不是占位色块）

| 维度 | V0 最低可接受（必须达到） | 验收 |
|---|---|---|
| 画布与缩放 | 640×360 虚拟画布、窗口 1280×720 最近邻 2×（1920×1080 3×可选）；连续缩放（滚轮）锚点保持（漂移 ≤1 RT 像素）；整数倍用 `Nearest`；缩放范围至少覆盖「近景 48 px/格 ↔ 远景 ≤4 px/格（概览/缩略图）」 | 相机单测 + 3 档截图 |
| 地形 | 1024² 真实地图渲染；**≥12 类生境**有可辨的像素瓦片（深海/浅海/沙滩/草地/森林/松林/丘陵/山/雪山/荒漠/沼泽/河流/湖/冰 中至少 12 类）每格 16×16，含 ≥2 变体（避免大面积单调）；海岸/河流/湖可辨；水面 2–4 帧基础动画（可选）；非纯色块：w 至少有像素纹理/明暗 | 截图目检 + palette/artqa 检查 |
| 生物与人物 | 人形 16×24：`idle`(4f)/`walk`(6f)/`work`(4f)，e/n/s 三向（w 水平翻转），10 fps；≥8 物种（鹿、狼、兔、羊/野猪、鱼、鸟、龙等）至少 idle+walk（4–6f）；脚点锚定、y 排序、选中/悬停高亮 | 截图（近景可见人动作）+ 帧表检查 |
| 光照/昼夜 | 四时段（黎明/白昼/黄昏/夜晚）环境色偏 + 夜间压暗（可用 CPU 乘色或简单后处理/全局 tint 实现，V0 不强制单 pass 法线光照）；HUD 时段与画面一致 | 4 张截图（固定 tick/相机） |
| 天气/特效/粒子 | 至少「雨」的粒子/覆盖表现（配合降雨神力）；火（点燃/蔓延）、闪电、陨石（可选）、选中环、神力落点预览圈的可见表现；粒子用显示时钟，不冻结 sim | 截图 + Fx 日志 |
| UI/美术主题 | 像素 UI 主题（9 令牌：珐琅玻璃+黄铜双线+羊皮纸，或 V0 简化版但一致）；Fusion Pixel 12px + Noto Sans SC 子集可读（中文不豆腐块）；顶栏 40 / 底栏 56 / 右栏 360（1440×900 基准，1280×720 可用）；按钮 hover/press/disabled 状态；工具栏图标 ≥12 个 24 px 可辨、不重复；图标 32×32 网格 28×28 内容 + 2 px 留白 + 1 px `#2a1a12` 描边 ≤16 色 | 截图 + `artqa` 图标检查 |
| 商城级观感底线 | 首屏截图应“像一款游戏”：有层次的地貌、植被/生物点缀、光照氛围、完整 HUD；不允许出现「纯色方格地图 + 默认字体按钮」作为 V0 交付 | 独立美术审校 + 基线截图 |
| 音频（V0 可选） | 接口就位（`AudioBackend`/AudioDirector/`--audio-null`）；若有资产：≥1 环境音/主题 + 6 SFX（UI 点击、神力、出生、死亡、火、雨）；无音频设备/关闭时静默不报错 | `--audio-null` JSONL；`world_hash` 一致 |

### 5.2 V0 目标（V0 出口的加分项，尽量在 V0 末或 M10 初完成）

- 单 pass 2D 光照（WGSL，`Rgba16Float` → tonemap，法线由自动 Sobel 生成默认，关键资产手绘）；夜灯/火光点光（`PointLight`）；季节色偏。
- dual-grid 角块过渡（至少草/沙/水/石 4 组 16 帧掩码）；水岸/河流动画；树木风摆（`FLAG_SWAY`）。
- 13 种天气视觉中的 4–6 种（雨/雪/雾/雷暴/风/沙尘）；天气全屏 pass 走 WGSL（禁止烘焙 sheet）。
- 动画事件帧（`hit`/`work_impact`/`footstep`/`death`）、`AnimLod`（≥10× KeyframesOnly）、步态距离驱动。
- 小地图 200×200 + 远景聚合（`AggCell` → 可展开到真实成员 ID，`aggregate_count_equals_roster`）。
- 图标/工具栏由 `powers.ron` + `toolbar.ron` 派生（无硬编码按钮）。

### 5.3 V1 目标（M10 出口）

- 26 生境完整 tileset + 过渡帧（按 25 章 dual-grid 预算实算 ≈581 帧）；40 物种 T0 全套（idle/walk/work/eat/attack/death 等状态帧表）；建筑 10+ 族（四阶段外观）；地貌/植物/矿/装饰；`ArtDef`/`SpriteRegistry` 接线。
- 图标注册表派生 ≥128（目标 250–320+）；UI 主题完整 + 六视口响应式（1440×900 / 1024×768 / 760×1024 / 390×844 / 320×640 / 740×360 或 26 §5 的 6 视口）；色盲/对比度/字号缩放最小无障碍。
- 单 pass 光照 + 法线 + 阴影 + 季节 + 13 天气视觉 + 灾害/元素视觉（F-152）+ PF-01…24 子集；截图矩阵 72 张主体；`ART-T01…T26` 自动闸通过（palette_lint、color_count、outline、alpha binary、edge transparency、foot anchor drift ≤1 px、24 px 可辨、atlas bounds/gutter、texture budget）。
- 音频：Kira 后端、4 总线 24 声部、16 曲中首批（≥4 首）+ 10 stinger 子集 + 238 SFX 中的 ≥40 条（UI/神力/人类/生物/天气/环境）；响度/许可/AI 披露齐全。

### 5.4 美术资产管线与 artqa / 截图验收

1. **目录**（沿用 25 章）：`game/assets/art/src/`（可编辑源，Aseprite/PNG）、`assets/art/data/`（`palette.ron`、`species_art.ron`、`atlas_*.ron`、`anim_map.ron`）、`assets/art/atlas/`（生成物 PNG + RON + manifest + lock；禁止手改）、`assets/fonts/`、`assets/audio/`、`assets/ui/`。V0 允许直接手绘 PNG 放入 `src/` 由 `tools/art/pack_atlas` 打包（Aseprite 源可在 V1 补）。
2. **工具**：`tools/art/pack_atlas`（Rust/Node 零重依赖；读源 PNG + RON → 图集 PNG + 帧 RON + manifest，gutter ≥2、不旋转、不裁剪）、`tools/art/artqa`（检查：64 色调色板封闭/P60；单帧色数（人/生物 ≤16、建筑 ≤24、瓦片 ≤8、图标 ≤16）；alpha 二值 `{0,255}`；四边 2 px 透明；锚点在 rect 内且全帧一致；站立/作业脚底最低不透明 y 极差 ≤1 px；24 px 最近邻可辨；图标 RGBA/轮廓/24 px 三哈希唯一；图集不重叠；纹素预算；帧数/时长表合法）、`tools/art/make_preview`（contact sheet）。
3. **CI/验收**：合并门禁跑 `artqa`（自动闸：调色板/边界/图标唯一/锚点/帧表）；V0 截图脚本输出 `game/tests/screenshots/v0/`，比较策略：同机同驱动逐像素一致；跨机每通道 ≤2、差异像素 ≤0.5%、MAD ≤2/255（26 §5）；截图固定 `seed=65537` 或 `3271`、固定 tick/相机/时段/渲染 LOD（截图前显式 `set_lod_tier` 避开滞回边界 3.5/14/48 px/格）。
4. **V0 截图清单（≥8 张，入仓）**：① 主菜单；② 新世界创建页；③ 世界近景（48 px/格，白昼，能看清一户人+动物+地形）；④ 世界夜景（黄昏或夜晚，有火光/暗化）；⑤ 世界中景（16 px/格，看到聚落+森林+河流）；⑥ 世界远景（≤4 px/格，概览/缩略图）；⑦ 神力预览+施放后效果（点燃或降雨）；⑧ 观察器面板打开；⑨ 编年史/事件面板；⑩ 存读档面板。另附 soak 指标 JSON。
5. **反 AI/许可纪律**：资产必须原创或 CC0/CC-BY 4.0/OFL（字体）；AI 仅草稿并登记 `ai_assisted`，T0 关键轮廓 0% AI；`CREDITS.csv` / `SOURCES.csv` 随资产入库。

---

## 6. 风险与取舍（Pareto）

### 6.1 风险表

| ID | 风险 | 影响 | 缓解 / 取舍 |
|---|---|---|---|
| R-01 | `SimSession` 成为“上帝类”（聚合 8+ 子系统 + 视图 + 存档），接口频变导致并行任务返工 | 进度/质量 | 先落 `wb_api::session`（V0-01）并冻结语义；`SimSession` 内部拆 `tick.rs/systems.rs/view_source.rs/save.rs`；子任务只依赖 trait 不依赖内部字段 |
| R-02 | 合并列车冲突（`atlas.rs` vs `atlas/`、`wb_sim/lib.rs` 并集、落后 50+ 提交的分支） | 阻塞 V0-02/04 | V0-00 先行、分批合并（content/wx/eco 优先；poli/timeline/mod/net 可后置）；每合一次跑 `cargo test --workspace --locked`；冲突解决写审校报告 |
| R-03 | `wb_app` 依赖越界（直接 `wb_world`/`wb_data`）触发 CI `deps` 门禁 | 返工 | 只声明 R0 允许的 `wb_sim/wb_save`；内容经 `wb_sim::content` 门面；审校把依赖方向列必检 |
| R-04 | Bevy `bevy_ui` 等 feature 与 `bevy_ui_widgets` 引入后编译时长/CI 成本上升（首次编译约 101 s 已见） | CI 慢 | 默认 feature 不引入（保持 0 第三方门禁）；新增可选 `bevy_ui`/`v0` 或 `game` feature；CI 增可选 job 仅在相关路径变更时跑；依赖授予表登记 |
| R-05 | 存档只适配地形导致“假存档”；读档后人物/事件丢失 | 可玩闭环失败 | V0-03 为 V0 出口硬门槛；DA-06 测试（save@N→load→续跑 vs 连续跑 `world_hash`）必须进 `verify_v0` 与 CI |
| R-06 | 性能：1024² gen 695.5 ms release（超预算 2.3×）；ecol 5.3 ms 尖峰；Bevy 内置 Sprite 20k 不达 B4（原型实测 20k 最乐观 P50 18.69 ms） | 卡顿/帧低 | V0 用 Loading 封面吸收 gen（<3 s 总启动目标）；可见实体上限 5,000 + LOD 聚合；地形用 chunk mesh 而非逐格 Sprite；`ecol` 按需/降频或 V0 简化；热路径基准进 job |
| R-07 | 20k 精灵/大规模地图下的渲染路线：是否要自研 48B 实例批（wgpu） | 复杂度 | V0 用 Bevy `Sprite`/`Mesh2d` + 可见上限 + 聚合；仅当 1024² 1× 实测 <60 FPS 或 M10 需要时，在 `wb_app::render` 内替换为 48B 实例批（`SceneRenderer` 同契约）——不提前做 |
| R-08 | 内容双源/布局错误：`content/` 不修复则神力/物种表为空 | 功能缺失 | V0-04 前置；`load_dir` 0 error 断言；`content_hash` 入存档；const 表标 fallback |
| R-09 | 字体/许可：CJK 字体缺失→UI 豆腐块；Noto 全量 8–11 MB 过大 | 画面/体积 | 仅用 Fusion Pixel 12px（约 12px 像素风）+ Noto Sans SC 子集（仅所需字形）；OFL 随包；`OFL.txt` 入 `CREDITS`；离线打包 |
| R-10 | 确定性漂移：UI/渲染/音频/输入或墙钟进入模拟；`HashCadence` 全图哈希过频 | L1 回归失败 | 所有写入走 `Command`/固定步；表现层只读 `WorldView`/`FrameDelta`；`StateHash@50`/`world_hash@400` 在 Phase Event；测试双实例逐 tick 对拍；审校跑 L1 |
| R-11 | 线程模型：Session 单线程 vs 后台线程 | 简单性/卡顿 | V0 默认主线程固定步（1024² 预算 4 ms/step，10 Hz 宽裕）+ `MAX_CATCHUP`；若帧抖动再迁后台线程（`GameSession: Send` 已预留）；不让渲染线程改 sim |
| R-12 | 范围膨胀（想 V0 就做 V1 内容） | 拖慢“第一次能玩” | 严格按 §1.2 的 V0 清单；41 神力/41 物种/经济/政权/13 天气/9 灾害/音频/Mod/联机/LLM 全部 V1 后；V0 出口前不扩内容广度（PL-12） |
| R-13 | 资产量/工时（A1-lite 也要几十张像素图 + UI） | 关键并行支线 | V0-13 拆 2 子进程并行；先做「人形 base + 12 生境瓦片 + 8 物种 + 12 图标 + UI 九宫格 + 字体」最小集；风格统一优先，量次之；AI 仅草稿并登记 |
| R-14 | `wb_sim::story` 已合但无人写入 / `wb_sim::wx` `poli` `ecol` 未合 | 编年史/天气/生态空转 | V0-17 明确生产者；V0-07 可先用最小湿度/火焰状态（不依赖 wx）；wx/ecol 合入后替换实现，不改上层契约 |

### 6.2 明确不做（V0 的 Pareto WON'T）

1. **不做** 41 神力全谱、13 天气全谱、9 灾害全谱、41+ 物种全量行为/美术（V0 只做清单内最小集，V1 扩）。
2. **不做** 完整经济/市场/建造/交通/政权/外交/文化/信仰/神话系统在 V0 接入（接口保留；V0 只用火种、个体需求与简单聚落标记；V1 再开）。
3. **不做** Mod 管理 UI、联机、LLM 叙述层、时间轴分支（If-世界）UI、剪辑/成就、编辑器。
4. **不做** 2048² 默认 / 4096²；不承诺跨平台/Web；不做双语本地化（V0 简中 + key 化即可）。
5. **不做** 72 张截图全矩阵与跨 GPU 流程（V0 子集 ≥8 张；V4 再做全量）。
6. **不做** 自研 wgpu 48B 实例批/物理光照 pass，除非 V0 末性能/画面验收明确不达标（届时在 `SceneRenderer` 内替换）。
7. **不做** 多线程模拟并行、`INTEGRATE` 积分、`wb_script` 脚本层。
8. **不做** 完整教程 12 步/帮助 50 条/无障碍全套（V0 只做最少提示与键位；V1 补）。
9. **不做** 音频全量资产（V0 只接接口 + 可选少量 SFX；V1 再铺）。
10. **不做** 为“演示效果”的硬编码剧本/假数据——所有展示必须来自 `GameSession`。

### 6.3 取舍原则

- **先闭环、后广度**；**先真实数据、后美观**（但 V0 出口画面必须是真实像素美术，不允许灰盒）；**先契约、后并行**；**可替换性 > 单点最优**（任何层都可 mock/替换，局部审出问题只改该层）；**每步可回退**（里程碑 tag / 绿构建锚点）。

---

## 7. 里程碑：M9（V0 可玩）→ M10（V1 内容 / 打磨）

> 与 16 章 `M9`（最小可玩闭环）与 `V0b` 的口径对齐建议：**本设计的 M9 以「玩家真可玩 + 玩家可见判定清单 V0-P01…P18」为唯一出口**；16 章 M9 卡中要求的 `first-accident`（龙版）与 `first-year` 全量剧本、12 神力、`dragon` 示范神话在依赖内容/行为成熟度时，作为 **M9 收尾 → M10 早期**的必过项（不阻塞“第一次真正能玩”，但在 M10 出口前必须全过，V0b 正式关闭随之完成）。此口径调整建议主进程在 R0/16 章回填确认。

### 7.1 M9（V0 可玩 / 垂直切片）定义与出口条件

**定义**：最终用户通过 `wb_app` 完成「启动 → 主菜单 → 新世界（种子/1024²）→ 生成 → 看到像素世界 → 时间流动（昼夜/天气）→ 生物可观察行为 → 3–5 神力干预（预览/回执/可见后果/编年史）→ 观察器 → 存档 → 读档 → 继续且哈希一致 → 连续 10 分钟稳定」的单一 `GameSession` 驱动闭环；同一会话内核可被 `wb_headless scenario v0_slice` 复现。

**出口条件（全部满足才可关闭）**：
1. **V0 判定清单全过**：V0-P01…V0-P18 全部 PASS（独立审校逐条核对证据）。
2. **无头验收**：`wb_headless scenario v0_slice`（及 `first-minute` 最小版）退出码 0、四类产物齐全、`MetricsReport` 必填字段齐全；双跑 `world_hash` 一致；save@120 → load → 续跑到 240 与连续跑一致（DA-06）。
3. **客户端验收**：`wb_app`（可玩构建）全流程脚本通过并产出 ≥8 张基线截图（`game/tests/screenshots/v0/`）；无 `DemoWorld` 进入发布路径。
4. **稳定性与性能**：10 分钟 soak 无 panic/无卡死、peak RSS ≤ 512 MiB@1024²、1× ≥60 FPS、模拟单步 P95 ≤ 4 ms@1024²（本机实测并带状态戳；不达标时走降级并登记差距，不静默）。
5. **确定性**：同 seed + 同命令序列两次运行的 `world_hash`/截图同机一致；UI/音频/渲染不改变 `world_hash`（AUD-T10 子集）。
6. **画面与资产**：V0 最低可接受资产集通过 `artqa`（palette 64 色/alpha/锚点/图标唯一/图集边界）；首屏截图通过独立美术审校（“像游戏，不是色块占位”）。
7. **架构与可替换性（D38/D40）**：12 个端口均有真实实现 + Mock/Null；`wb_app`/`wb_headless` 共用 `wb_sim::session`；无越层依赖（CI `deps` 绿）；替换演练（`NullUiBackend`/`NullRenderer`/`NullBackend`/`MemoryCodec`）通过。
8. **独立审校（D40 专项）**：审校子进程回答并留证「这是完整统一的整体游戏，不是 demo 拼接；每个合并对可玩闭环的贡献有据可查」；结论 PASS。
9. **U39 巡检关闭**：里程碑前完成**深度巡检（Deep）**覆盖 A–G 全类；**P0 = 0**；**P1 全部 FIXED，或 WONTFIX/DEFERRED 有主进程裁决理由与期限**；记录在 `synthesis/ops/patrols/deep-m9-*.md` 与 `ARCH_HEALTH_PATROL_LEDGER.md`。
10. **状态回填**：`GAME_DEV_REQUIREMENTS.md`（UI-SCR / F / ART / PLY 状态）、`impl_tasks.csv`、`iteration-log.md` 更新；创建回滚 tag（如 `m9-v0-playable`）；双仓推送（D35）。
11. **PL-12 门**：V0 通过前不进入 C1 内容量产/多地图模板/多篇章/多神力广度（V0-13 资产与 V0-00 合并所需的批 1 内容除外）。

### 7.2 M10（V1 内容 / 打磨）定义与出口条件

**定义**：从“最小可玩”扩到“可反复游玩的内容版”——玩家可连开多局、每局 20–30 分钟有可读的家族/聚落/生态/事件故事；12–20 神力、8+ 天气视觉、4+ 灾害、≥12 物种可观察行为与 T0 美术、编年史/故事卡、多槽存档/自动存档、教程/设置最小集、音频与光照/天气/粒子打磨；所有官方 V0/V1 剧本与性能门禁稳定通过。

**出口条件**：
1. **V1 判定清单 V1-P01…P14 全过**；`first-minute` / `first-accident`（狼版）+ 龙版子集 / `first-year` / `v1_first_power` 四产物齐全；`V0b` 正式关闭（含 `dragon` 示范神话状态表的最小子集，若主进程维持 16 章口径）。
2. **内容与数据**：`content/` 全量校验 0 error；批次 1（41 物种 + 96 规则 + 26 群系 + 52 神力 + 13 天气 + 14 灾害 + 建筑/科技/职业/ lore）接入运行期；`content_hash` 入档；`wb_headless validate-content` 绿。
3. **美术**：26 生境 tileset + 过渡；40 T0 物种 art；≥128 图标；单 pass 光照/四时段/季节/夜晚可读；13 天气中 ≥8 视觉；PF-01…24 子集；`ART-T*` 自动闸通过；72 截图中提交级子集与主体通过容差。
4. **音频**：Kira 后端 + AudioDirector 全接线；≥4 首音乐 + ≥40 SFX；`--audio-null` 一致；响度/许可/AI 披露齐。
5. **存档/回放**：多槽 + 自动存档（时间轮）+ 缩略图/元数据 + 损坏拒载；`<=8 MiB@1024²`；DA-06 通过；回放 NWRP（只读时间轴可选）。
6. **稳定性/性能**：20,000 tick 长跑 ×3 种子无 panic、无守恒违例（S-01…S-05 子集）；1024² 1× 60 FPS、10× 稳定显示实测倍率；RSS/存档在预算内；`verify` 一键（含 V0/V1 场景）通过。
7. **可扩展性演练**：新增 1 物种（≤4 文件 0 行 Rust）+ 1 神力（数据注册）+ 1 UI 页面（`UiBackend`/model）不改内核；替换 Renderer/UiBackend/AudioBackend mock 通过。
8. **U39 巡检**：M10 前 Deep 巡检 A–G 全过，P0 = 0，P1 关闭/WONTFIX/DEFERRED 有裁决；状态回填 + tag `m10-v1-playable` + 双仓推送。
9. **独立审校**：可玩性复审（从“能玩”到“想再玩一局”）；架构分层 NFR/ARCH 复审 PASS。

### 7.3 与既有里程碑/编号的关系（不另起编号）

- **M9 / M10** 与 16 章 `M0–M9` 编号一致（M10 为新增的 V1 内容/打磨里程碑，对应 `V1` 验证门与 C1/C5/A1 的首批交付；若主进程以 16 章原表为准，则映射为「M9 收尾 + C1/C5/A1 首批 + V1 门」的聚合，不改既有编号语义）。
- 实现任务 ID `V0-xx` 为本设计新增的任务书编号，登记在 `workspace/state/impl_tasks.csv` 的 V0 波次组；与 `GAME_DEV_REQUIREMENTS.md` §7.5 的 `T-next-01…16` 对应关系：V0-01/02/03/05/07/08/09/10/11/12 分别覆盖 T-next-06/07/08/09/10/12/15 的关键路径，V0-13 对应 T-next-13，V0-15 对应 T-next-14，V0-00 对应「先修再审再合」队列。主进程可在回写时二选一（推荐保留 `V0-xx` 以体现“可玩闭环优先”的排序）。
- 与 26 章 `v0_slice` / `first-minute` / `EV-DEMO-01` / `OE-01` 的对应：V0-08 交付 `v0_slice`；V0-16 把 `first-minute` 最小版与截图纳入 verify。

### 7.4 主进程决策请求（同步写入 INBOX）

1. **口径确认**：M9 出口以 V0-P01…P18 为准（16 章 M9 卡中的 `first-accident` 龙版 / `first-year` / 12 神力 / dragon 神话移入 M10 出口前的 V0b 关闭项），是否采纳（建议采纳，避免首次可玩被内容广度拖住）。
2. **依赖边**：批准 `wb_app → wb_sim / wb_save` 加入 Cargo.toml 与 CI 白名单；`wb_app → wb_data` 建议不增边（走 `wb_sim::content` 门面），如需增则走 R0 v0.4 `[CONTRACT-CHANGE]`。
3. **Bevy UI 依赖**：批准 `wb_app` 引入 `bevy_ui`/`bevy_text`/`bevy_ui_widgets` 等 feature 与 crate（及可选 `bevy_kira_audio`/`kira`），并更新依赖授予表（默认门禁保持 0 第三方）。
4. **会话层落点**：确认 `GameSession` 契约放 `wb_api::session`、实现放 `wb_sim::session`（不新开 crate，保持 13 active）。
5. **V0-00 合并顺序**：建议优先 `i6-content`（+布局修复）→ `i6-wx` → `i6-eco` → `i5-atlas`（解决 atlas 冲突）→ 其余；`poli/timeline/wbmod/net` 不阻塞 V0。

---

## 8. 证据索引（供审校复核）

- 契约与裁决：`CONTRACTS-R0.md` v0.3.1 / v0.3.2（§2 调度/§3 crate 与类型/§4 预算与门禁 `C-04/GATE-07…12`、`TIER-05`）；`SHARED_CONTEXT.md` M-01…M-14；`IMPLEMENTATION_PHASE_PLAN.md`；`COLLAB_WORKFLOW.md`；`GAME_DEV_REQUIREMENTS.md`（§0 D40、§1 UI-SCR、§2 F-01…186、§3 ART、§5 PLY、§6 NFR/ARCH、§7 差距矩阵）。
- 蓝图：草案 `00-总纲要.md` §0/§5；`01-需求与约束.md` §2 MUST / §8 demo 定义；`02-技术栈与架构.md` §6 视图层与渲染接口边界；`10-渲染与像素美术.md` §4 LOD/连续缩放 / §5 光照与四时段色表 / §6 动画；`11-UI与图标设计规范.md` §2 布局 / §6 主题字体；`16-里程碑路线图.md` M9 卡 / V0–V4 卡；`25-美术素材规格与像素动画管线.md` §1 指标表 / §4–§6；`26-Demo与逻辑验证用例集.md` §1 V0–V4 与场景清单 / §5 截图矩阵 / §8 产物；`27-术语表与决策记录索引.md`。
- 计划/研究：`ART_CONTENT_PIPELINE_PLAN.md`（§0 不变量、§1.1 虚拟画布、§7 ART-T 清单、§8 分期）；`AUDIO_PLAN.md` §0 不变量；`DEMO_VALIDATION_PLAN.md`（V0–V4、反例）；`ext-research-bevy-ui-stack.md`（bevy_ui 0.20.1 + bevy_ui_widgets、API 漂移 UI-01…UI-12）；`synthesis/ops/ARCH_HEALTH_PATROL.md`（U39 巡检/关闭规则）。
- game main（`3442e42` 快照）关键事实：`crates/wb_app/src/{lib.rs,main.rs}`（`DemoWorld` 128×128、`generate_atlas` 512²、`build_scene_with_atlas`、`bevy_view` Startup 一次性 spawn、`--screenshot`）；`crates/wb_app/Cargo.toml`（仅 `wb_core/wb_api/wb_render` + 可选 bevy，features 未含 `bevy_ui`/`bevy_text`/`bevy_input`）；`crates/wb_api/src/{view.rs, power.rs, command.rs}`（`ViewSource`/`WorldView`/`EntityView{id,kind,pos,hp_q,flags}`、`PowerHandler`、`CommandKind::Power`）；`crates/wb_sim/src/{lib.rs, session 不存在, life/, ai/, story/, econ/}`；`crates/wb_save/src/{container.rs, entities.rs, terrain.rs}`（`Snapshot{entities: Vec<TestEntity>}`）；`crates/wb_data/src/load.rs:read_dir`（仅已知子目录）；`crates/wb_world/src/gen/mod.rs`（17 步 `GenOutput`、`SiteCandidate`）；`crates/wb_render/src/{tiles.rs, camera.rs, instance.rs, lighting.rs, atlas.rs, audio/}`；`crates/wb_headless/src/{driver.rs, toy.rs, cli.rs}`；`docs/I5_WBRENDER_REPORT.md`（wb_render 94 测试、wb_app 6 测试 + 截图 `tests/screenshots/i5_wbrender.png` 991 精灵/2 draw/过绘 1.051×、Bevy 首编约 101 s）；`docs/I6_WORLDGEN_REPORT.md`（1024² release 695.5 ms）；`docs/I6_*_REPORT.md`（econ/life/story/audio/poli/eco/wx/content）；`docs/I4_WBSAVE_REPORT.md`、`docs/I4_WBHEADLESS_REPORT.md`、`docs/I3_WBSIM_REPORT.md`、`docs/I2_WBDATA_REPORT.md`；`docs/BASELINE_METRICS.md`（`feat/i6-baseline`）；`tests/screenshots/i5_wbrender.png`。
- 分支（写作时 tip）：`feat/i6-eco 6936fdf`、`feat/i6-wx a8074d7`、`feat/i6-poli 46a0b23`、`feat/i6-timeline 33815e5`、`feat/i5-atlas 6661e8a`、`feat/i6-content 0f4eb17`、`feat/content-batch2 e691d3c`、`feat/i1-wbhash 749a285`、`feat/i2-wbmod 1c89032`、`feat/i3-wbnet 7d147ac`、`feat/i6-baseline ba33787`、`feat/i6-realdriver e557e4f`（worktree 含未提交 `real_driver.rs` 997 行）、`feat/i6-real-assets-a1`（占位）。
- 合并状态参考：`synthesis/ops/game_merge_status.md`（滞后于最新 main，以 `git log main` 为准）；`workspace/state/impl_tasks.csv`；`workspace/state/queue.md`「V0 垂直切片」节。
