# Agent Note: I-11 第一分钟魔法（Juice）结构化辩论的裁判结论——部分采纳、先可玩后魔法、V0 收窄为 8 条（合前修正 + 挂靠 + 新薄片）

Status: implemented

## Problem

I-11 探索报告（`synthesis/ideas/I-11-first-minute-magic/exploration.md`，v1.0，来源 S01–S25）把「第一分钟魔法」定义为只读表现层的 Juice，给出 18 条候选（C-01…C-18 + 附条 C-19/C-20）、Top 8 V0 必做、V1 与拒绝清单，并提出 DR-1…DR-4。它面对四组现实约束：① 冷启动试玩 wave1（main `01bda43`）实测 **3.0/10 不可玩**——神力只能预览不能施放（`CAST: V0-07 PENDING`）、人口约 30 秒内 64→0、全英文 0 中文字、观察器 `NAME/REASON/TARGET` 为 `—`、编年史 39 条 `PERSON #39 DIED`；按 `AGILE_PLAY_PROTOCOL.md` §6.4「≤4/10 且阻断级困惑 → 停新功能派发、转修 P0/P1」。② 探索 Top 8 与在飞分支大面积重叠：`feat/daynight-tint`（`daynight.rs` 434 行 + `apply_scene_lighting`/`apply_rain_overlay` + 7 截图 + 5 单测）已做 C-01 与雨丝；`fix/life-names`（`Person.name`、`names.rs` 1047 行、`derive_name`）与 `p07-entity-ext`（`human_ext_view_with_home` 补 `reason`/`target`）已做 C-08；main `wb_sim::chronicle::templates`（67 条中文模板含 32 条分类兜底）+ `feat/v0-T4-chronicle-producers`（`ChronicleBridge` 921 行）+ `feat/v0-T8d-app-bridge`（编年史面板切 `ChronicleView`）已做 C-09；`feat/v0-T8d-app-bridge` 已有 `submit_power → Receipt → toast`（`app_shell.rs:850-860`）；`feat/v0-app-three` 已绑真实美术与菜单图标；`feat/shots-baseline-v0` 已有 `--screenshot-script v0` 10 张规范基线。③ 在飞实现暴露出两处会「合出来就反」的口径 bug：`feat/daynight-tint` 的 `display_phase(tick) = (tick % 240)/240 + 0.30` 与 HUD `world_clock`（无偏移）打架，实测截图 T30 显示 `03:00` 却是白昼、T110 显示 `11:00` 却是深蓝夜晚（违背 `V0_PLAYABLE_SLICE.md` §5「HUD 时段与画面一致」；`shots-baseline-v0` 的 `v0` 脚本按旧钟选 tick 120/230，两分支一合日夜图整体反相）；main 上 `render_world_rt` 只被 `headless.rs:44` 调用，`bevy_view` 窗口走 Bevy `Sprite`，daynight note 自承 Bevy 未接雨丝 pass——**窗口玩家看不到 juice**。④ 探索的 `default_name` 派生名与 `fix/life-names` 双轨；`content/lang` 没有 `pwr.*` 键（T8d 走 LocBundle 后 `pwr.subtitle/hint` 仍回退静态表 PENDING）；静态表仍有 19 行 PENDING（含 `tip.place.*`）；main 上「减少动效」0 行实现。需要一场结构化辩论给出可裁决结论。

## Decision

I-11 辩论的裁判结论（`synthesis/ideas/I-11-first-minute-magic/debate.md`，2026-12-21，约 1.48 万汉字）建议主进程裁决为 **`adopted_partial`（部分采纳）**，现在生效的边界如下：

1. **方向采纳**：第一分钟魔法 = 只读表现层的 Juice（即时反馈、人话可读、活感），服务 V0-P05/P07/P08/P09 与 FHE-T03/05/07/08/11/12；**先可玩、后魔法**——I-11 任何 V0 项不得抢在 `fix/life-births`、`feat/v0-T6b-powers`、`fix/content-balance-v0`、`feat/v0-T8d-app-bridge`、`fix/life-names`、`feat/v0-app-three` 的合入/接线之前作为新派发出；juice 以「挂靠 + 合前修正 + 新薄片」三种形态进入合并列车，不得替代 P0 可玩缺口，不得写假事件/假粒子。
2. **DR-1 采纳并改写措辞**：juice 元素（色偏后处理、粒子、微震/闪白、选中环/提示条、一生故事、开场动画、加载页/主菜单观感、toast 视觉）零模拟改动、只读消费、不进存档/`world_hash`；V0-P05/P07/P08 的功能性模拟侧改动归各自分支（`feat/daynight-tint`、`fix/life-names`、`feat/v0-T6b-powers`、`fix/content-balance-v0`）并过确定性 L1。
3. **DR-2 不采纳探索派生名，采纳 `fix/life-names` 权威名**：`derive_name(seed, PersonId, sex)` + `content/names/person_names.ron`，不入 `state_hash`/存档；**附加**：命名文化随 UI 语言（`Zh→hearth_zh`、`En→hearth_en`），因为 seed 3271 默认落 `hearth_en` 会出英文名 `Kaeloth Crawford` 之类；T8d 的 `SimView::resolve_name` 必须接 `snapshot_names`（T8d 分支不含 `life/names.rs`，且 `SimView` 无 `resolve_name`，合入时不解会退回 `—`）。
4. **DR-3 采纳但单一相位**：唯一相位 = `wb_render::display_phase(tick) = (tick % 240)/240 + 0.30`（tick 0 → 07:12；若偏好整点可把 `DISPLAY_PHASE_OFFSET` 改 `1/3` → 08:00，只改这一处）；`ui::world_clock` 的 hour/minute 由它派生（`ui/mod.rs:109-121` 与 `:1129-1134` 单测同步改）；`v0` 基线 tick 重标：昼 30（10:12）、暮 78（15:00）、夜 110（18:12）、晨 170（00:12）；`shots-baseline-v0` 的 `V0_DAY_TICK=120` / `tick 230` 必须重选。
5. **DR-4 采纳并升级为 V0 前置 P0**：抽出 `wb_app::raster::compose_frame(&AppRuntime, ...)` 供 `headless.rs`/`tour`/`bevy_view` 共用；V0 内 `bevy_view` 窗口改为显示 CPU 合成结果（单纹理全屏最近邻）或实现同一 `FrameFx`；验收：同 seed/tick 窗口截图与 headless 截图 `fnv1a64` 一致（或 MAD ≤2/255、差异像素 ≤0.5%）；未达成前「只在 headless 可见」的特效不得计入 V0 验收。
6. **V0 收窄为 8 条**（V0-1…V0-8，详见 debate §4.3）：
   - **V0-1 四时段色偏合前修正 + 单一相位**（挂 `feat/daynight-tint`）：修 HUD↔光照反相；`apply_scene_lighting` 改相位量化 LUT 或实测 ≤0.6 ms@640×360；`apply_rain_overlay` 去全屏 `sin`、只画雨区；不新派 `grade_rt`/`ui::day_phase`。
   - **V0-2 神力回执「六件套」+ 微震/闪白**（挂 `feat/v0-T6b-powers` + `fix/content-balance-v0` + `feat/v0-T8d-app-bridge`；新 `wb_app/src/fx/{mod,shake}.rs`）：以 T8d `submit_power→Receipt→toast` 为唯一回执路径；非法落点红圈 `#ff3b30` + 人话原因 + 0 粒子 0 微震；微震 ≤2 RT px、0.25 s 衰减、`MotionScale::Off` 恒 `(0,0)`；闪白仅闪电/爆炸（≤100 ms、≤20% 白、≤3 Hz）；不做 hit-stop/预测环/音效。
   - **V0-3 人名 + 人话原因/目标 + 观察器「一生故事」轻版 + 选中/悬停**（`fix/life-names` + `p07-entity-ext` 合入 T8d；新 `panels/inspector.rs` 小节 + 选中环/提示条）：TARGET 本地化（去 T8d 的 `PERSON #`/`AGENT #`/`{other:?}`）；`REASON_NONE` 说人话；观察器底部「他的一生」最近 3 条 `person_timeline` + 空态 +「查看全部」；`draw_ring` 选中环 + 悬停 80 ms 提示条「姓名·动作·原因」（不做呼吸脉动/徽章/因果跳转/ETA/分享）。
   - **V0-4 编年史人话模板接线 + 删遗留英文模板**（挂 `feat/v0-T4-chronicle-producers` + `feat/v0-T8d-app-bridge`）：把 `snapshot_names` 灌进 `SimChronicle::register_name`（`chronicle.rs:344`）；删 `panels/chronicle.rs::template_text`（`PERSON #`）与旧断言；不新写 `ui/chronicle_text.rs`；英文界面 `chron.*` 切换列 V1。
   - **V0-5 雨区化 + 火/烟/火星/白汽粒子（+ 炊烟/波光）**（新 `wb_app/src/fx/particles.rs`）：5 类粒子纯函数，颜色只用 `palette_rgb` 索引，画在世界层；雨前/后 diff >0.5% 且全在雨区；火区 R 通道上升；不做暗角/萤火/落叶/飞鸟。
   - **V0-6 去开发态 + 神力面板图标化 + toast 移位/语义色 + 裸 token 可读化**（挂 T8d `I18n`/`LocBundle`）：在 `content/lang` 补 `pwr.*`/`tip.place.*` 或改静态表，清 19 行 PENDING；神力按钮用 `art_icon_power_*`（`atlas.json` 50 帧，含 rain/fire/lightning/quake/tsunami/volcano/heal/harm/fund/mediate/undo）；toast 从顶部居中 `TOAST_Y0=30` 移出画面正中 + 左色条 + 图标（队列语义/同屏 3 不变、不拦点击）；裸 token（`V0.1 FIRST SCREEN`/`FHE DEFAULT`/`ACH --`/`DET TILES`/`HH #`/`SET #`）中文 UI 下可读化或收进 `F3` 调试层。
   - **V0-7 首帧 3 秒钩子 + 「世界醒了」标题/三句引导 + 加载页 + 主菜单静态真实背景**（`screens/mod.rs`/`app_shell.rs`/`tour.rs`）：`IntroAnim { WorldAwake }` 0–0.4 s 暗→亮 + 1.2 s 镜头落到最近一户（任意输入立即结束、模拟照常）；居中「初火界 · 第 1 年 春」+ 左下 1 句提示条；世界名用 `初火界`（`content/onboarding.ron:30`）而非 `WORLD {seed}`；加载页分段刻度 + 中文阶段名（绑定 `step_index/17`）+ Esc；主菜单背景 = 自产真实世界截图 640×360（先静态）；不新建 `fhe_first_frame` 脚本名。
   - **V0-8 `compose_frame` 同源 + 窗口==截图 + `MotionScale` 基础设施**（`raster.rs`/`headless.rs:44`/`bevy_view`/`ui/mod.rs`）：见第 5 条；`MotionScale { Full, Soft, Off }` 为视图状态（不进存档段/`world_hash`），默认 feature 下可测；同批单测 `Off` 下 `shake_offset == (0,0)`、无粒子/无淡入。
7. **V1 承接**：C-02 点光/自发光、C-16 事件卡、C-19 水面/风摆、C-20 音效（V1-P10）、hit-stop、C-13 顶栏数字滚动、萤火/落叶/飞鸟、完整生平/因果/分享、英文编年史（`chron.*` 67 条 key 映射）、其余 11 种天气视觉、季节三层色偏、完整 ONB-01…12、WGSL 单 pass 光照替换 CPU 后处理。
8. **拒绝**：R-1 固定开场剧本、R-2 震屏>2 RT px/持续抖动/色差/CRT、R-3 全屏 Bloom/景深/体积雾、R-4 非最近邻、R-5 扩语言/未本地化特效文案、R-6 商业素材、R-7 表现层写模拟或哈希/预测环承诺结果、R-8 V0 新渲染依赖（`bevy_light_2d`）；新增 R-9 `wb_app` 内 `default_name` 派生名（与 life-names 双轨）、R-10 juice 掩盖 P0/抢跑/写假事件假粒子、R-11 新增 `fhe_first_frame` 或第二套截图脚本名/把 `daynight` 脚本当基线、R-12 V0 常态路径保留 f32 逐像素 `exp` 光照/全屏 `sin` 雨丝不做量化。

## 逐条交锋摘要（C-01…C-20）

- **修改后采纳（V0）**：C-01（以 daynight 为唯一实现，合前修正）、C-03（雨区化 + 火系 4 类 + 白汽；不做暗角）、C-04（新薄片 `IntroAnim`）、C-05（分段刻度 + 中文阶段名，不新画资产）、C-06（挂 T8d/T6b 回执路径）、C-07（移位 + 语义色，滑入可选）、C-08（采 `fix/life-names`+`p07-entity-ext`；文化随语言；否决 `default_name`）、C-09（合 T4+T8d，不新写模板表）、C-10（轻版：最近 3 条 + 空态 + 查看全部）、C-11（选中环 + 80 ms 提示条，不做脉动）、C-12（微震/闪白；hit-stop 延 V1）、C-14（V0 两类：炊烟 + 波光）、C-15（自产真实世界图，静态优先）、C-17（并入 C-04）、C-18（补 `pwr.*`/`tip.place.*` 清 PENDING + `art_icon_power_*` + 裸 token）。
- **延后 V1**：C-02、C-13（仅「+1/-2」浮字通道可留 V0 的 `FxFloat`）、C-16、C-19、C-20、hit-stop。
- **数据核对修正**：main 常驻内存的编年史模板是 **67 条** `text_zh`（含 32 条分类兜底），不是「32 类」；`ui/mod.rs` 的 `world_clock(0)` 单测钉死 `00:00`；`content/lang/en.ron` 的 `chron.*` 67 条、`reason.*` 15 条、`action.*` 12 条、`pwr.*` 0 条；`ui_icon_*` 只有 `ui_icon_power_cancel` 属神力，神力图标在 `assets/art/atlas/atlas.json` 的 `art_icon_power_*`（50 帧）。

## 砍单与止损（时间盒紧时按序砍）

1) 砍主菜单背景动效（留静态图）→ 2) 砍加载页「创世小景」→ 3) 砍炊烟/波光（留雨区化 + 火系）→ 4) 砍 toast 滑入/图标（留移位 + 色条）→ 5) 砍「查看全部」过滤跳转 → 6) 砍第二句引导。**永不砍**：V0-8（窗口==截图/`MotionScale`）、V0-1 的 HUD↔相位一致、V0-2 的「非法落点 0 粒子 0 微震 + 原因」、V0-3 的「NAME 非 `—` 且不双轨」、V0-4 的「无 `PERSON #`/裸 key」、确定性双跑与 `world_hash` 一致。若 M9 前 1 个 wave 仍无法合入 T6b/T8d/T4/daynight，只保留 V0-8 与 V0-1 两项基础修正，其余顺延 V0b/V1。

## Alternatives considered

- **全盘采纳探索的 Top 8（按原单新派 8 个任务）** — 最强理由：方向完整、每条都有落点/成本/验收，按 10 问预测可到 7.5–9/10。否定原因：wave1 实测 3.0/10 且 §6.4 要求「≤4/10 停新功能派发」；18 条候选中约 11 条已在在飞分支部分/完整实现，重派会造成两套色偏/两套名字/两套模板/两套截图脚本；且探索的 `default_name`、`ui/chronicle_text.rs`、`grade_rt` 与在飞实现正面冲突。
- **驳回 I-11、V0 只做模拟与集成** — 最强理由：juice 掩盖不了「30 秒死光 / 点了没反应」，先把 P0 清完。否定原因：wave1 的 Q4/Q5 partial 与「看到 `CAST: V0-07 PENDING` 最想关掉」说明呈现欠账是真实存在的劝退源，且边际成本低（多数是在飞收口 + 3 个新薄片）；`V0_PLAYABLE_SLICE` §5 的「HUD 时段与画面一致」已是 V0 最低线，daynight-tint 不修反而违背它。
- **V0 直接上 `bevy_view` + WGSL 单 pass 光照 + 点光 + 音效** — 最强理由：一步到位达到 V1 画面目标。否定原因：D49 默认 feature 为空、新依赖/新 pass 需 `[CONTRACT-CHANGE]`；性能未实测（wave1 1024 debug 43 FPS）；且窗口/无头分裂更严重；列为 V1。
- **保留探索的「表现层 `default_name` 派生名」并让 V1 再迁并** — 最强理由：零模拟改动、可立即落地。否定原因：`fix/life-names` 已在 `wb_sim::life::Person` 落了权威确定性名（不入 `state_hash`/存档、金值零变化、10 单测），再写派生名就是第二套真相，V1 迁并必换名（违反 D46）。
- **把 `shots-baseline-v0` 的 `daynight` 脚本与 `v0` 脚本都作为基线、`fhe_first_frame.png` 另起脚本** — 最强理由：探索的六项专项评估按 `fhe_first_frame.png`/4 张时段图写验收。否定原因：`verify_v0` 阶段 E 只认 `v0` 脚本 10 张规范命名，多套脚本会造成缺图 PENDING/假红；统一用 `v0` 的 03/04 号图承担首帧与夜景，`daynight` 仅作 V0-P05 诊断。
- **把 `display_phase` 的偏移改成 0（保留 `world_clock(0)=00:00`）** — 最强理由：不改 `ui/mod.rs` 单测。否定原因：`feat/daynight-tint` 已有 7 张截图与 5 个单测按 offset 0.30 录制，改 0 会整体重录且首屏落在午夜（反 DR-3「首屏最亮」）；改为「一个相位、两只钟都从它派生」。

## Consequences

- **收益**：把 I-11 从「18 条新派」收窄为「3 合前修正 + 2 挂靠组装 + 3 新薄片」，避免与 daynight-tint/life-names/T4/T8d/shots-baseline-v0 双轨；HUD↔光照反相与「窗口看不到 juice」两个 P0 级口径 bug 被显式写进 V0-1/V0-8；DR-1…DR-4 有明确答复，后续子进程无需重新论证；V0 的 juice 验收以机械像素不等式 + 双跑哈希 + 无 PENDING/裸 key 断言为主，主观项只作加分，M9 体验门不被口味争论拖住。
- **代价与风险**：V0-8（窗口显示 CPU 合成纹理 + `compose_frame` 重构）是 V0-8 之前不存在的结构性改动，会碰到 `bevy_view` 的 `main.rs`（`Sprite` 路径）与 `headless.rs:44`，且须在默认 feature（无 bevy，D49）与 `bevy_view` 两个构建下测试——若主进程不愿在 V0 改窗口渲染，则 V0-1…V0-7 的「窗口玩家可见」只能部分兑现（退化为：窗口至少接 `Sprite.color` 光照 + `MotionScale`，粒子/雨丝仅在 V1 的 WGSL pass 进窗口）；「文化随语言」会让同一 seed 的姓名随界面语言切换，需在 `fix/life-names` 的 `culture_for_world` 上做小改并同步单测；英文界面编年史仍显示中文模板（V0 已知限制）；`daynight-tint` 的 `wb_sim::wx` 改动与 `fix/life-births`（`forage_*` 写入 `state_hash`）、T2 新金值有合并冲突面，合入顺序不能颠倒；性能数字全为 `[待实测]`。
- **重访信号**：wave 试玩 Q4/Q5 仍为 partial/no；任一截图基线整屏平移（震动/入场未等 `idle`）；`apply_scene_lighting`/粒子合入后 `metrics.json` 帧时间 >16.6 ms 或 `longrun` p99 再恶化；出现第二套相位/名字/模板/截图脚本；`bevy_view` 窗口与 headless 截图不一致；T8d/T4 合入后观察器 NAME 或编年史名字退回 `—`/`人物#`；任何把 `MotionScale`/特效状态写进 `world_hash`/存档的提案；美术审校把「像游戏」当硬门否决可机械验证的 V0 项。
- **止损**：若合并列车在 M9 前 1 个 wave 仍无法合入 T6b/T8d/T4/daynight，V0-2/V0-4/V0-3 的一生动线停止新写代码，只保留 V0-8/V0-1 两项基础修正，其余顺延 V0b/V1。

## Verification

- 辩论全文 `synthesis/ideas/I-11-first-minute-magic/debate.md`（≈1.48 万汉字：裁判速览、正方、反方、C-01…C-20 逐条交锋、DR-1…DR-4 答复、裁判结论、V0 8 条 / V1 / 拒绝 / 砍单与止损、冲突核查、锚点索引与局限）已落盘。
- 本笔记通过 `write-notes-like-deepseek` 的 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=synthesis/ideas/I-11-first-minute-magic/notes`）校验；探索基线笔记见 [`../feature/2026-12-21-first-minute-magic.md`](../feature/2026-12-21-first-minute-magic.md)。
- 只读核查锚点（main `01bda43` / 在飞 tip）：`feat/daynight-tint` 截图 HUD 读数（T30 03:00 白昼、T78 07:48 黄昏、T110 11:00 夜、T170 17:00 黎明）；`raster.rs:315 render_world_rt` 唯一调用者 `headless.rs:44`；`ui/mod.rs:109-121/1129-1134`；`app_shell.rs:907-1022/1068/1222`；`panels/chronicle.rs:103-160`；`ui/i18n.rs` 19 行 PENDING；`content/lang` 的 `pwr.*` 0 条；`assets/art/atlas/atlas.json` 50 帧 `art_icon_power_*`；`chronicle/templates.rs` 67 条 `text_zh`（含 32 条兜底）、`display_actor:1212-1232`；`chronicle.rs:344/847/896`；T4 `ChronicleBridge` 未调 `register_name`；T8d 不含 `life/names.rs` 且 `SimView` 无 `resolve_name`；`shots-baseline-v0` `V0_DAY_TICK=120`/`V0_NIGHT_TICK_DELTA=110`。
- 后续可执行验证以辩论 §4.3 的 V0-1…V0-8 验收与 AC 为准：`v0` 脚本 4 时段图 + 双跑 `fnv1a64` 一致；窗口 vs headless 截图一致（`fnv1a64` 或 MAD ≤2/255、差异像素 ≤0.5%）；`grep -c PENDING` 为 0；编年史无 `PERSON #`/裸 key；`--soak`/`metrics.json` 帧时间对比；`synthesis/qa/playtest-wave-N.md` 实测 10 问（不伪造）。
