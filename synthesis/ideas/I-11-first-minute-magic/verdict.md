# I-11 裁决 — 第一分钟魔法（First-Minute Magic / Juice）

- **裁决编号**：D54
- **裁决日期**：2026-12-21
- **裁决人**：主进程（Master Orchestrator）
- **状态**：`adopted_partial`（部分采纳）——「先可玩、后魔法」
- **输入**：`exploration.md`（737 行；外部来源 S01–S25；18 条候选 C-01…C-18 + 附条 C-19/C-20；冷感诊断 J-01…J-14；决策请求 DR-1…DR-4；探索方向 V0 Top 8 / V1 / 拒绝 8 项）、`debate.md`（369 行，约 1.49 万汉字；正方 / 反方 / 裁判；裁判建议 `adopted_partial`；DR-1…DR-4 明确答复；V0 8 条、V1 清单、拒绝 R-1…R-12、砍单与止损）、`notes/implemented/feature/2026-12-21-first-minute-magic.md`（探索结论基线）、`notes/implemented/process/2026-12-21-first-minute-magic-debate.md`（辩论裁判结论）
- **关联**：在飞 `feat/v0-app-stack`（=`feat/v0-T8d-app-bridge`/`feat/v0-app-three`/`feat/app-menu-v0`/`feat/onboarding-v0-min`，含 T8d 接线、`feat/cjk-font-render`、`feat/daynight-tint`、`app-menu` 等）；`fix/life-names`（`wb_sim::life::names` 权威姓名 + `content/names/person_names.ron`）；`feat/p07-entity-ext`；`feat/v0-T6b-powers` + `fix/content-balance-v0`；`feat/v0-T4-chronicle-producers`；`feat/shots-baseline-v0`（`--screenshot-script v0` 10 张基线）；`fix/life-births`；**D40**（真可玩 / 单一真相）、**D42**（敏捷可玩优先）、**D43**（V0 冻结）、D44（依赖白名单）、**D46**（单一真源：相位 / 名字 / 模板 / 截图脚本）、**D48**（V1 范围：V1 在 V0/M9 关闭后执行）、**D49**（`wb_app` 默认 feature 为空，bevy 仅 `bevy_view`）；I-05（B-lite 事件卡入口）、I-10 裁决 D52（同类形态先例：不新增 V1-P、V0 挂靠）；`synthesis/blueprint/V1_SCOPE_PLAN.md`、`synthesis/blueprint/V0_PLAYABLE_SLICE.md` §1.2/§5、`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（FHE-T02/03/05/07/08/11/12/19）、`synthesis/ops/AGILE_PLAY_PROTOCOL.md` §3.2/§6、`synthesis/qa/playtest-wave1-2026-12-21-SUMMARY.md`

## 一、裁决结论（逐项）

| 方向 | 内容 | 裁决 | 阶段 / 时点 | 说明 |
|---|---|---|---|---|
| **总方向** | 第一分钟魔法 = 只读表现层的 Juice（即时反馈、人话可读、活感），让已存在的真实数据（`WorldView`/`EntityExtView`/`Receipt`/`Fact`/`ChronicleView`/tick/`display_ms`）按正确时序在 0.1 s 内送到玩家眼前；**先可玩、后魔法**，服务于 V0-P05/P07/P08/P09 与 FHE-T03/05/07/08/11/12 | **采纳（收窄版）** | V0（随 V0 关闭包）→ V1 | 采纳裁判建议 `adopted_partial`；**不按探索 Top 8 原单新派 8 个任务**，改为「合前修正 + 挂靠组装 + 新薄片」三种形态进入合并列车；juice 不得替代 P0 可玩缺口、不得写假事件/假粒子 |
| **V0 必做 8 条**（V0-1…V0-8） | 见 §三：3 条在飞分支「合前修正」、2 条「挂靠组装」、3 条「新薄片」 | **采纳，全部纳入 V0 关闭包** | V0 关闭包；**V0-1 与 V0-8 优先**（daynight 相位 / 窗口==截图一致性），**V0-6 紧随**；其余 5 条（V0-2/V0-3/V0-4/V0-5/V0-7）按 `V1_SCOPE_PLAN.md` 既有排期与合并列车顺序推进 | 先合 `v0-T6b-powers` → `fix/content-balance-v0` → `v0-T8d-app-bridge`（含 `fix/life-names`/`p07-entity-ext` 合入冲突解决）→ `v0-T4-chronicle-producers` → `daynight-tint`（带 V0-1 修正）→ `v0-app-three` → `shots-baseline-v0`（重标 tick）→ `cjk-font-render` + `fix/life-births`；不新增 V1-P 编号、不新增 crate、不引入 `bevy_light_2d` 等新依赖（D43/D44/D49） |
| **V1 清单** | 按 debate §4.4 记录：C-02 点光/自发光、C-16 事件卡（I-05 B-lite 入口）、C-19 水面 2–4 帧动画 + 树风摆、C-20 音效（V1-P10，≥6 SFX）、hit-stop（C-12b）、C-13 顶栏数字滚动/建筑闪金、C-14b 萤火/落叶/飞鸟、完整「一生故事」时间线 + 因果跳转 + 分享、英文编年史（`chron.*` 67 条 key 映射）、其余 11 种天气视觉、季节三层色偏、完整 ONB-01…12 教学（FHE-T13）、WGSL 单 pass 光照替换 CPU 后处理、toast/神力冷却环等打磨 | **延后 V1** | V0/M9 关闭后（D48） | 不占 V0 资源、不提前派发；V0 只保留 `FxDirector` 的浮字通道（`-2 火` 类）与 `FrameFx` 接缝 |
| **拒绝清单** | 按 debate §4.5 记录：R-1 固定开场剧本；R-2 震屏 >2 RT px / 持续随机抖动 / 全屏色差/CRT/扫描线/镜头失真；R-3 全屏高斯 Bloom / 体积雾 / 景深；R-4 非最近邻平滑/渐变抗锯齿；R-5 中英之外再扩语言或未本地化特效文案；R-6 商业游戏截图/GIF 做背景或参考贴图；R-7 表现层写模拟状态/影响 `world_hash`/预测环承诺结果；R-8 V0 接 `bevy_light_2d`/新渲染依赖；R-9 `wb_app` 内 `default_name` 派生名（与 `fix/life-names` 双轨）；R-10 juice 掩盖 P0 / 抢跑在飞合入前按新单派发 / 写假事件假粒子；R-11 新增 `fhe_first_frame` 或第二套截图脚本名 / 把 `daynight` 脚本产物当基线；R-12 V0 常态路径保留 f32 逐像素 `exp` 光照 / 全屏 `sin` 雨丝不做量化 | **驳回** | — | R-1…R-8 沿用探索拒绝清单；R-9…R-12 为辩论新增（只读核查在飞分支后补） |

**一句话裁决**：**`adopted_partial`（部分采纳）——先可玩、后魔法**：DR-1 采纳但改写措辞（juice 元素零模拟改动，功能性模拟侧改动归各功能分支）；DR-2 采纳 `fix/life-names` 权威名、命名文化随 UI 语言决定、否决 `default_name`；DR-3 采纳单一相位 `display_phase`（`world_clock` 由它派生）；DR-4 升级为 P0 前置（`compose_frame` 同源、窗口==截图）；V0 必做 8 条以「合前修正 + 挂靠组装 + 新薄片」进入 V0 关闭包，其中 V0-1 与 V0-8 优先、V0-6 紧随；V1 做点光 / 事件卡 / 水面风摆 / 音效 / 完整生平 / WGSL 单 pass 光照；拒绝 `default_name` 双轨、固定剧本、>2 RT px 震屏、juice 掩盖 P0 与多套截图脚本。

## 二、对 DR-1…DR-4 的答复

| DR | 探索提问 | **主进程裁决（D54）** |
|---|---|---|
| **DR-1** | 是否接受「V0 的 juice 全部在 `wb_app/src/fx/` 纯 CPU 表现层、零模拟改动、不进存档」的边界？ | **采纳，改写措辞**：**juice 元素**（四时段色偏后处理、粒子/雨丝、微震/闪白、选中环/提示条、一生故事、开场动画、加载页/主菜单观感、toast 视觉）**零模拟改动、只读消费、不进存档 / `world_hash`**；**V0-P05/P07/P08 的功能性模拟侧改动归各自功能分支**（`feat/daynight-tint` 的 `wb_sim::wx` 灭火计数、`fix/life-names` 的 `Person.name`、`feat/v0-T6b-powers` / `fix/content-balance-v0` 的 power phase 与参数），随各自分支过确定性 L1 门禁——「零模拟改动」不得再作为 V0 全局口号。`wb_app` 不新增 crate，`wb_render` 不反向依赖上层（D38/D44）。 |
| **DR-2** | C-08 人名走「表现层确定性派生 `default_name(seed,id)`」还是立即在 `wb_sim::life::Person` 加权威 `name` 字段？ | **否决 `default_name`；采纳 `fix/life-names` 权威名**：`derive_name(seed, PersonId, sex)` 纯函数 + `content/names/person_names.ron`，`Person.name` 不入 `state_hash`/存档、金值零变化、10 个单测。**V0 附加（生效）**：**命名文化随 UI 语言决定**——`Lang::Zh → hearth_zh`、`Lang::En → hearth_en`（同一 seed 不再因文化随机落到英文名表而出 `Kaeloth Crawford` 之类）；`T8d` 的 `SimView::resolve_name` 必须接 `snapshot_names`（T8d 分支不含 `life/names.rs`，不接会退回 `—`）；T8d 的 TARGET `PERSON #`/`AGENT #`/`{other:?}` 改成本地化名字/「某聚落」/「（x,y）」。V0 不再有表现层派生名（R-9）。 |
| **DR-3** | 默认开局时刻是否定为白昼 `08:00–10:00`？ | **采纳，但实现为「单一相位、两只钟都从它派生」**：唯一相位 = `wb_render::display_phase(tick)`；`ui::world_clock` 的 hour/minute **由 `display_phase` 派生**（`hour = floor(phase*24)`、`minute = floor(frac(phase*24)*60)`），全仓不得有第二个 `tick % 240` 的 hour 计算（除单测旧值同步改）。相位偏移**保留在飞的 `DISPLAY_PHASE_OFFSET = 0.30`**（tick 0 → 相位 0.30 = **07:12**，在 08:00–10:00 附近，并保留 `feat/daynight-tint` 已有 7 张截图与 5 个单测口径）；若合前评审偏好整点，只改这一处为 `1/3`（→ 08:00），不得两处并存。`shots-baseline-v0` 的 `V0_DAY_TICK=120` / `tick 230` 必须按新相位重选：昼 `tick 30`（10:12）、暮 `tick 78`（15:00）、夜 `tick 110`（18:12）、晨 `tick 170`（00:12）。 |
| **DR-4** | 是否把 `compose_frame` 抽为窗口/无头共用函数列为 V0-10/V0-14 必查项？ | **采纳并升级为 V0 前置 P0**：① 抽出 `wb_app::raster::compose_frame(&AppRuntime, ...) -> FrameImage`（世界 RT → `FxDirector` 粒子/色偏 → UI 合成 → 放大 → 编码），`headless.rs`、`tour` 与窗口共用；② V0 内 `bevy_view` 窗口路径改为**显示 `compose_frame` 的 CPU 合成结果（单个全屏纹理，最近邻放大）**，或至少在 Bevy 侧实现同一 `FrameFx`（tint + 粒子）；③ 验收：同 seed/tick 窗口截图与 headless 截图 `fnv1a64` 一致，或 MAD ≤2/255、差异像素 ≤0.5%；④ 列为 `verify_v0_lite` 与 `v0-T8d`/`v0-app-three`/`shots-baseline-v0` 合并的必查项。**未达成前，任何「只在 headless 可见」的特效不得计入 V0 验收。** |

## 三、V0 必做 8 条：落点与负责分支

| # | 条目 | 形态 | 负责分支 / 落点 | 最小内容 | 不做什么 | 优先级 |
|---|---|---|---|---|---|---|
| **V0-1** | **四时段色偏合前修正 + 单一相位** | 合前修正（在飞） | `feat/daynight-tint`（worktree `game-worktrees/daynight-tint`）；`wb_render/src/lighting.rs`、`wb_app/src/{daynight.rs,raster.rs,ui/mod.rs,app_shell.rs,scene.rs}`；`v0` 基线 tick 重标挂 `feat/shots-baseline-v0` | 修 HUD↔光照反相（`world_clock` 由 `display_phase` 派生，`ui/mod.rs` 单测同步，DR-3）；`apply_scene_lighting` 改相位量化 LUT（1/48 或 1/24）或实测 ≤0.6 ms/帧@640×360；`apply_rain_overlay` 去全屏 `sin`、只画雨区（与 V0-5 合并落地）；保留 4 张时段图断言「夜 < 昼 0.65×、夜 B>R、晨/暮 R>B」+ 双跑 `fnv1a64` 一致；夜压暗下限夹紧 | 不新派 `grade_rt` / `ui::day_phase`；不做点光/自发光/季节三层色偏 | **优先** |
| **V0-2** | **神力回执「六件套」+ 微震/闪白** | 挂靠组装 + 新薄片 | 挂靠 `feat/v0-T6b-powers` + `fix/content-balance-v0` + `feat/v0-T8d-app-bridge`（`submit_power→Receipt→toast` 为唯一回执路径）；新薄片 `wb_app/src/fx/{mod.rs,shake.rs}`（`FxDirector`，`VecDeque` 上限 256） | 预览圈已有（`UiFrame::ring`），补非法落点红圈 `#ff3b30` + 人话原因（复用 T8d `refuse_label`/`reason.*`）；松手 ≤1 tick：冲击环（0.25 s）+ 回执 toast（T8d）；粒子（V0-5）+ 地面变化（模拟）；微震 ≤2 RT px（重神力）/ 0–1 RT px（轻神力）、0.25 s 指数衰减、`MotionScale::Off` 恒 `(0,0)`，只加相机局部整数偏移副本；闪白仅闪电/爆炸（≤100 ms、≤20% 白、≤3 Hz、`Off` 关闭）；编年史一行由 `Fact::PowerUsed` → T4 `ChronicleBridge` 产出；非法落点 0 粒子 0 微震、`world_hash` 不变；`MotionScale { Full, Soft, Off }` 同批 | 不做预测环、hit-stop（V1）、音效（V1）、微震 >2 RT px；不另写 `FxDirector.on_receipt` 第二套回执 | 按 `V1_SCOPE_PLAN` 排期（待人轨合入后） |
| **V0-3** | **人名 + 人话原因/目标 + 观察器「一生故事」轻版 + 选中/悬停** | 合前修正（在飞）+ 新薄片 | `fix/life-names` + `feat/p07-entity-ext` 合入 `feat/v0-T8d-app-bridge`（接 `resolve_name`、`human_ext_view_with_home`）；新薄片 `panels/inspector.rs` 小节 + `fx/overlay.rs`（或 `raster.rs::draw_ring`） | 名字文化随 UI 语言（DR-2）；TARGET 本地化（去 `PERSON #`/`AGENT #`/`{other:?}`）；`REASON_NONE` 显示人话；观察器底部「他的一生」最近 3 条 `person_timeline(id)` + 空态「平生尚无大事，正在河谷过活」+「查看全部」（死者显示「享年 N 岁 · M 条生平」）；选中环 1 px 鎏金 `#ffe9b4`（不做呼吸脉动）；悬停 80 ms 提示条「姓名 · 动作 · 原因」不拦命中；文案进 i18n | 否决 `default_name`；不做徽章/因果跳转/ETA/分享 | 按 `V1_SCOPE_PLAN` 排期 |
| **V0-4** | **编年史人话模板接线 + 删遗留英文模板** | 挂靠组装（在飞） | `feat/v0-T4-chronicle-producers` + `feat/v0-T8d-app-bridge`；`wb_sim/src/session/chronicle_bridge.rs`、`wb_app/src/panels/chronicle.rs` | 合 T4 + T8d；把 `snapshot_names` 灌进 `SimChronicle::register_name`（`chronicle.rs:344`，V0 关键一行）；删 `panels/chronicle.rs::template_text`（含 `PERSON #`）与旧断言；`WorldCreated` 开篇条目（`ensure_world_created`）；`v0` 基线 09 号图无 `PERSON #`/裸 key、点条目可定位、600 tick 内非空 | 不新写 `ui/chronicle_text.rs`；英文界面 `chron.*` 模板切换列 V1；不做折叠/过滤（V1） | 按 `V1_SCOPE_PLAN` 排期 |
| **V0-5** | **雨区化 + 火/烟/火星/白汽粒子（+ 炊烟/波光）** | 新薄片（小） | 新 `wb_app/src/fx/particles.rs`（`ambient.rs` 合并其中）；雨丝部分改 `feat/daynight-tint` 的 `apply_rain_overlay` | 纯函数 `particle_frame(tick, display_ms, cam, &WeatherView, &fire_cells, seed)`，V0 只 5 类（`RainStreak`/`Splash`/`Flame`/`Smoke`/`Ember` + 白汽 `Steam`），颜色只用 `palette_rgb` 索引，画在 `render_world_rt` 世界层（地形/装饰/实体之上、UI 之下、受 V0-1 色偏影响）；雨只画神力/天气雨区半径 6 格、`low` 档上限 128 条；炊烟自聚落/房屋 ≤16 缕、波光 ≤32 点；验收：雨前/后 diff >0.5% 且全在雨区、点火前后火区 R 通道上升、静止 60 s 有运动像素、双跑一致 | 不做火区暗角/低频抖动；不做萤火/落叶/飞鸟（V1） | 按 `V1_SCOPE_PLAN` 排期 |
| **V0-6** | **去开发态 + 神力面板图标化 + toast 移位/语义色 + 裸 token 可读化** | 合前修正（在飞）+ 新薄片（S） | `feat/v0-T8d-app-bridge` 的 `I18n`/`LocBundle` + `content/lang/{zh_cn,en}.ron`（补 `pwr.title/subtitle/hint/close/none`、`tip.place.*`，或直接改静态表双语）+ `panels/power_picker.rs`、`hud/toast.rs`、`ui/i18n.rs`、`screens/mod.rs`；衔接 `feat/v0-app-three` 的菜单/图标绑定 | 清 19 行 PENDING（静态表 + lang 双补）；12 神力按钮用 `art_icon_power_*`（`atlas.json` 50 帧：rain/fire/lightning/quake/tsunami/volcano/heal/harm/fund/mediate/undo + `spawn_person` 回退首字或 `art_icon_person`）+ 类别色条 + 悬停 `power.*.desc`；未实装置灰写「尚未开放」；toast 从顶部居中 `TOAST_Y0=30` 移出画面正中（右下或顶部靠右，避小地图/观察器）+ 左侧 2 px 语义色条（成功 `#6fc7aa` / 拒绝 `#ff3b30` / 事件 `#ffe9b4`）+ 可选图标，滑入 120 ms 淡出 0.2 s 只跑 `display_ms` 且 `MotionScale::Off` 关闭，同屏 3 条/30/60 tick/去重 50 tick/不拦点击不变；裸 token（`V0.1 FIRST SCREEN`、`FHE DEFAULT TEMPERATE LAND`、`ACH --`、`DET TILES DETERMINISTIC`、`HH #1`、`SET #1`、`ENT`/`DC`）中文 UI 下改人话或收进 `F3` 调试层 | 不做冷却环动画（V1）；不新画图标；不改 toast 队列语义 | **紧随 V0-1/V0-8** |
| **V0-7** | **首帧 3 秒钩子 +「世界醒了」标题/三句引导 + 加载页 + 主菜单静态真实背景** | 新薄片（S–M，四小件一包） | `wb_app/src/screens/mod.rs`（`MainMenuScreen`/`LoadingScreen`/`WorldHudScreen`）、`app_shell.rs`（`IntroAnim`/世界名）、`tour.rs`；依赖 `feat/v0-app-three`（真实美术/菜单图标/`first_minute.json`）与 `feat/cjk-font-render` | ① `IntroAnim { WorldAwake }`：进世界 0–0.4 s 暗→亮 + 0.2–1.4 s 镜头从 0.75× 偏上 24 px 落到最近一户（`FocusSettlement` 逻辑 + `PixelCamera` 取整插值），任意输入立即结束、期间模拟照常推进，落点断言「3×3 格内 ≥1 名活人且非水」；② 居中「初火界 · 第 1 年 春」淡入 0.3 s/停 1.6 s/淡出 0.3 s + 左下 1 句提示条（3 s 换一句），世界名用 `初火界`（`content/onboarding.ron:30`/LocBundle）而非 `WORLD {seed}`；③ 加载页分段刻度（按 `params_step_ms` 权重）+ 中文人话阶段名（绑定真实 `step_index/17`）+ Esc 可取消 + 100% 闪金 120 ms 衔接 C-04；④ 主菜单背景 = 本项目自产真实渲染截图（`tests/screenshots/v0/03_world_near_day.png` 裁 640×360），先静态；`v0` 脚本在入场结束后 `WaitFrames` 截首帧 | 不做创世小景新美术（用现有图标/几何，时间紧按砍单第 2 刀砍）；不做主菜单动效（可选）；不做 12 步教学；不新建 `fhe_first_frame` 脚本名（R-11） | 按 `V1_SCOPE_PLAN` 排期 |
| **V0-8** | **`compose_frame` 同源 + 窗口==截图 + `MotionScale` 基础设施** | 前置 P0 + 工具薄片 | `wb_app/src/raster.rs`（抽 `compose_frame`）、`headless.rs:44`、`bevy_view` 窗口 `main.rs`、`ui/mod.rs`（`MotionScale`/`ReduceMotion` 开关）；`verify_v0_lite` 与 T8d / app-three / shots-baseline-v0 合并必查 | 见 DR-4；`MotionScale { Full, Soft, Off }` 为视图状态（`L` 键或设置项切换，持久化不进存档段/`world_hash`），`FxDirector`/`IntroAnim`/toast 位置动画共用；默认 feature（无 bevy，D49）下 `cargo test -p wb_app` 可测 `compose_frame`/`MotionScale`；验收：同 seed/tick 窗口截图与 headless 截图 `fnv1a64` 一致（或 MAD ≤2/255、差异像素 ≤0.5%）；`Off` 下 `shake_offset==(0,0)`、无粒子/无淡入 | 不引入 `bevy_light_2d`/新依赖；不把 `MotionScale` 写进模拟/`world_hash` 或存档段 | **优先（最先落地）** |

> **编号与顺序**：V0-8 编号最后但**最先落地**——它是 V0-1…V0-7 的验收前提（没有同源合成，「窗口==截图」无从验证；没有 `MotionScale`，「可关」是空话）。主进程裁定的 V0 关闭包优先级：**V0-1 与 V0-8 优先 → V0-6 紧随 → V0-2/V0-3/V0-4/V0-5/V0-7 按 `V1_SCOPE_PLAN.md` 排期**。I-11 的薄片在合并列车上以「小 PR」挂靠推进，**V1 项（§一 V1 清单）一律在 V0/M9 关闭后（D48）**。

**砍单与止损（时间盒紧时按序砍，从尾部砍；沿用 debate §4.6）**：① 砍主菜单背景动效（留静态真实世界图）→ ② 砍加载页「创世小景」（留分段刻度 + 中文阶段名 + Esc）→ ③ 砍炊烟/波光（留雨区化 + 火/烟/火星/白汽）→ ④ 砍 toast 滑入/图标（留移位 + 语义色条）→ ⑤ 砍「查看全部」过滤跳转 → ⑥ 砍第二句引导。**永不砍**：V0-8（窗口==截图/`MotionScale`）、V0-1 的 HUD↔相位一致、V0-2 的「非法落点 0 粒子 0 微震 + 原因」、V0-3 的「NAME 非 `—` 且不双轨」、V0-4 的「无 `PERSON #`/裸 key」、确定性双跑与 `world_hash` 一致。若 M9 前 1 个 wave 仍无法合入 T6b/T8d/T4/daynight，I-11 只保留 V0-8 与 V0-1 两项基础修正，其余顺延 V0b/V1。

## 四、关键边界条件（6 条，写入裁决文本）

1. **先可玩、后魔法（顺序不可反）**：I-11 的任何 V0 项都不得抢在 `fix/life-births`、`feat/v0-T6b-powers`、`fix/content-balance-v0`、`feat/v0-T8d-app-bridge`、`fix/life-names`、`feat/v0-app-three` 的合入/接线之前作为「新派」发出；I-11 的 V0 工作以「合前修正 + 挂靠组装 + 新薄片」进入合并列车。juice 不得替代 P0 可玩缺口，不得为了让截图好看而写假事件/假粒子（粒子必须来自真实火格/雨区/聚落；编年史行必须来自真实 `Fact`）。
2. **窗口 == 截图（P0 前置）**：`compose_frame` 为唯一帧合成路径（`headless.rs`/`tour`/`bevy_view` 共用）；`bevy_view` 窗口在 V0 内显示 `compose_frame` 结果（全屏纹理）或实现同一 `FrameFx`；同 seed/tick 窗口与 headless 截图一致（`fnv1a64` 或 MAD ≤2/255、差异像素 ≤0.5%）。未达成前，任何「只在 headless 可见」的特效不得计入 V0 验收。
3. **单一相位、单一名字、单一模板、单一截图脚本（D46 精神）**：
   - 相位唯一：`wb_render::display_phase(tick)`；`ui::world_clock` 由它派生；`daynight::phase_for_tick` 只是薄封装；全仓不得有第二个 `tick % 240` 的 hour 计算（单测旧值同步改）。
   - 名字唯一：`wb_sim::life::names` 的 `Person.name`（文化随 UI 语言：Zh→`hearth_zh`、En→`hearth_en`）；`wb_app` 不写 `default_name`；`SimView::resolve_name` 由 `snapshot_names` 填充。
   - 模板唯一：`wb_sim::chronicle::templates`（67 条 `text_zh` 含 32 条分类兜底）+ `SimChronicle` + `ChronicleView`；删 `panels/chronicle.rs::template_text` 与旧断言；`ChronicleBridge`/`SimView` 必须调用 `SimChronicle::register_name`。
   - 截图唯一：`--screenshot-script v0`（`feat/shots-baseline-v0`，10 张规范基线，含 03 昼/04 夜）为唯一入仓基线；`daynight` 脚本（7 张）仅作 V0-P05 诊断、不进 `verify_v0` 基线；不新建 `fhe_first_frame` 脚本名（`v0` 的 03 号图承担或独立美术审校另存）。
4. **确定性红线（不可谈判）**：juice 随机性一律 `hash(seed, id, index, salt)`（同 ART-14 C 类 / ART-28）；输入只读 `WorldView`/`EntityExtView`/`Receipt`/`Fact`/`ChronicleView`/`tick`/`display_ms`；不读墙钟/线程 RNG/`HashMap` 迭代序；`world_hash` 在「特效开/关 × MotionScale Full/Soft/Off × 音效 on/off」下逐字节一致；微震只加相机局部整数偏移副本、≤2 RT px、`Off` 恒 `(0,0)`；`IntroAnim` 不暂停模拟、任意输入立即结束。`MotionScale { Full, Soft, Off }` 视图状态与单测同批落地（当前 main 0 行实现，FHE-T19 走查前必落）。
5. **性能边界（实测为准）**：不占模拟单步 P95 ≤4 ms@1024² 预算；CPU 后处理（色偏/粒子/雨丝）总增量目标 `≤1.0 ms/帧@640×360` `[待实测]`；`apply_scene_lighting` 走 LUT 或实测 ≤0.6 ms，`apply_rain_overlay` 去全屏 `sin` 且只画雨区；`quality` 降级阶梯（点光→粒子减半→4 档离散色偏）只降视觉不改模拟；合并后 `metrics.json` 帧时间与 `--soak` 写入 Wave Facts，超预算按 P1 处理。
6. **观感验收分两层**：机械层（进 `verify_v0` 阶段 E/单测：像素不等式 + 双跑哈希 + 无 PENDING/裸 key 断言）；主观层（独立美术审校/走查：只作加分与重访信号，不进 M9 硬门）。凡无机械判据的主观项（背景图、创世小景、世界名淡出）时间盒紧可按上文砍单顺序砍。

## 五、V1 清单与拒绝清单（按 debate 记录）

**V1（M10 前后；V0/M9 关闭后，D48）**

| ID | 条目 | 理由 / 门槛 |
|---|---|---|
| C-02 | 点光与自发光（火光/窗灯/闪电照明；`PointLight::from_cells`/`select_lights`、`EMISSIVE_NIGHT_MIN_RATIO=1.8`） | 需 WGSL/单 pass 光照（V1-P09）；CPU 版作 `quality=low` 回退 |
| C-16 | 事件卡/故事推送（只读 `ChronicleView::story_cards`，I-05 B-lite 入口） | 需完整事件生产者与故事卡；同屏 1 张、不拦点击 |
| C-19 | 水面 2–4 帧动画 + 树风摆（`FLAG_SWAY`） | ART-08/28；精灵动画绑定 |
| C-20 | 音效接线（UI 点击/神力/火/雨/出生/死亡 ≥6 SFX；`--audio-null` 一致） | V1-P10（≥4 曲 + ≥40 SFX） |
| C-12b / C-13 | hit-stop（表现时钟 60–90 ms 冻结）；顶栏数字滚动 / 建筑完工闪金 | 需 `display_ms` 与逻辑 tick 一致性设计；125 ms 节流协调 |
| C-14b | 萤火 / 落叶 / 飞鸟（按 biome 生成） | 运动像素密度 |
| — | 完整「一生故事」时间线 + 因果跳转（`caused_by`）+ 人物卡分享 + 死者「享年/关键词」 | V1-P06 / PLY-08 |
| — | 英文编年史（`chron.*` 67 条 key 与 `TemplateDef.key` 的 id↔key 映射切换）、其余 11 种天气视觉、季节三层色偏 | ART-11/12；D-V1-06 双语 |
| — | 完整 ONB-01…12 教学与事件驱动 Learning helper（FHE-T13）、ONB-09/10/11/12 无障碍全套 | FHE-T13 |
| — | WGSL 单 pass 光照替换 CPU 后处理（`LIGHTING_SHADER`/`WEATHER_SHADER` → `bevy_view`） | V1-P09；CPU 合成保留为 low 档/无头基线 |
| — | toast 冷却环/图标全套、神力面板冷却环动画、创世小景手绘插画 | UI-SCR-05 打磨 |

**拒绝（WON'T）**

| 项 | 为什么拒绝 |
|---|---|
| R-1 为「第一分钟」写固定开场剧本（10 秒后才开模拟/脚本化演出） | 违反 D40 单一真相；`IntroAnim` 期间模拟照常推进、可被打断 |
| R-2 震屏 >2 RT px、持续随机抖动、全屏色差/CRT/扫描线/镜头失真 | 晕动、破坏像素完美（ART-26）、FHE-T19 可关要求 |
| R-3 全屏高斯 Bloom / 体积雾 / 景深（V0/V1） | 与像素风一致性成本高、性能紧（ART-27 仅 high 档允许 ≤1 pass） |
| R-4 为「好看」给所有颜色加渐变/抗锯齿（非最近邻） | 违反 ART-26 像素完美采样与 64 色板闭合 |
| R-5 中英双语之外再扩语言，或为特效文案新造未本地化文本 | D48 只承诺 zh-CN/en；新文案必须进 `i18n.rs`/`content/lang` 双语表 |
| R-6 用商业游戏截图/GIF 做菜单背景或参考贴图 | ART-20 严禁 |
| R-7 表现层（粒子/色偏/震屏/预测环承诺结果）写模拟状态或影响 `world_hash` | 违反 D38/D40/确定性；所有 juice 只能是 `Fact`/`Receipt` 的投影；回执同步，V0 不做预测环 |
| R-8 V0 接 `bevy_light_2d`/新渲染依赖 | D49 默认 feature 为空；新依赖走 `[CONTRACT-CHANGE]` 与依赖授予表 |
| R-9 在 `wb_app` 写 `default_name(seed,id)` 表现层派生名 | 与 `fix/life-names` 的 `Person.name` 双轨；V1 必换名；违反 D46 单一真源 |
| R-10 用 juice 掩盖 P0 可玩缺口 / 抢跑在飞合入前按新单派发 / 写假事件假粒子 | wave1 实测 3.0/10「不是画面不行，是无事可做」；`AGILE_PLAY_PROTOCOL` §6.4；D40 |
| R-11 新增 `fhe_first_frame`/第二套截图脚本名，或把 `daynight` 脚本产物当基线 | 截图唯一入口 `--screenshot-script v0`；多套脚本 = `verify_v0` 阶段 E 假红/漏检 |
| R-12 V0 常态路径保留 f32 逐像素 `exp` 光照 / 全屏 `sin` 雨丝不做量化 | 性能未量、与 60 FPS/UI ≤1 ms 叠加风险；须 LUT/整型或实测 ≤0.6 ms |

## 六、回填动作（待回填清单；本 verdict 只列清单，不改蓝图正文）

| 文档 | 回填内容 | 状态 |
|---|---|---|
| `synthesis/blueprint/V1_SCOPE_PLAN.md` | §4.3 增补 **I-11 行**：裁决摘要 `adopted_partial`「先可玩、后魔法」；V0 关闭包内 8 条（V0-1/V0-8 优先、V0-6 紧随，其余按排期）；V1 项（C-02/C-16/C-19/C-20 等）列 V1 不新增 V1-P；拒绝 R-1…R-12。§4.2 注「I-11 不恢复任何 CUT 面（F-130 热重载 / 音频真实资产 / 12 步教学等 V1 项维持原口径）」。文首时间线/版本号更新 | 待回填 |
| `synthesis/blueprint/V0_PLAYABLE_SLICE.md` | §5「光照/昼夜：HUD 时段与画面一致」注记单一相位 `display_phase`；V0-P05/P07/P08/P09 注记 V0-1…V0-8 落点；M9 出口注记「窗口==截图」为 V0 验收前置 | 待回填 |
| `GAME_DEV_REQUIREMENTS.md` §3 / §6 | §3 增补 ART/PLY 注记（juice 只读表现层边界、`compose_frame` 同源、单一相位/名字/模板/截图脚本）；§6 NFR 注记 `MotionScale` 视图状态不进存档/`world_hash`、渲染增量 ≤1.0 ms 目标；§7.1 状态同步 | 待回填 |
| `synthesis/blueprint/FHE_ONBOARDING_SPEC.md` | FHE-T03/05/07/08/11/12/19 注记对应 V0-1…V0-8 与 `MotionScale` 落点；FHE-T19「减少动效」落地为 `MotionScale { Full, Soft, Off }` | 待回填 |
| 次要文档 | `synthesis/blueprint/SHARED_CONTEXT.md` 同步一条（D54）；`workspace/state/ideas.json` 记 I-11 verdict（`adopted_partial`，2026-12-21）；`workspace/state/directives.csv` 追加 D54 行；`synthesis/ideas/IDEAS_REGISTRY.md` 文首更新行注明 | 待回填 |
| 本次已落盘 | `synthesis/ideas/I-11-first-minute-magic/verdict.md`（本文件）；`synthesis/ideas/IDEAS_REGISTRY.md` I-11 行 status=`adopted_partial`；Agent Note `synthesis/ideas/I-11-first-minute-magic/notes/implemented/architecture/2026-12-21-first-minute-magic-verdict-d54.md` | 已完成 |

## 七、验收条目（AC-1…AC-5，供回填 V1_SCOPE_PLAN / GAME_DEV_REQUIREMENTS）

1. **AC-1（窗口==截图与同源 P0）**：`wb_app::raster::compose_frame(&AppRuntime, ...)` 为 `headless.rs`/`tour`/`bevy_view` 共用的唯一帧合成路径；V0 内 `bevy_view` 窗口显示 CPU 合成结果（全屏纹理、最近邻）或实现同一 `FrameFx`；同 seed/tick 窗口截图与 headless 截图 `fnv1a64` 一致（或 MAD ≤2/255、差异像素 ≤0.5%）；默认 feature（无 bevy）`cargo test -p wb_app` 可测 `compose_frame` 与 `MotionScale`；`MotionScale::Off` 下 `shake_offset == (0,0)`、无粒子/无淡入；未达成前「只在 headless 可见」的特效不计入 V0 验收。
2. **AC-2（单一相位与 HUD↔画面一致）**：`ui::world_clock` 的 hour/minute 只由 `wb_render::display_phase(tick)` 派生（全仓无第二个 `tick % 240` 的 hour 计算）；tick 0 读 07:12（或唯一偏移改 `1/3` 后读 08:00）；`v0` 基线 03/04 号图按新相位重选 tick（昼 30 / 暮 78 / 夜 110 / 晨 170）重录；4 张时段图满足「夜亮度 < 昼 0.65×、夜 B>R、晨/暮 R>B」且双跑 `fnv1a64` 一致；`apply_scene_lighting` 走相位量化 LUT 或实测 ≤0.6 ms/帧@640×360；`apply_rain_overlay` 去全屏 `sin`、只画雨区。
3. **AC-3（确定性红线）**：`world_hash` 在「特效开/关 × MotionScale Full/Soft/Off × 音效 on/off」下逐字节一致；juice 随机性只用 `hash(seed, id, index, salt)`，不读墙钟/线程 RNG/`HashMap` 迭代序；`wb_sim`/`wb_world`/`wb_save` 不依赖任何 fx 代码；非法神力落点 0 粒子 0 微震、`world_hash` 不变；`IntroAnim` 不暂停模拟且任意输入立即结束；`MotionScale`/特效状态不进存档段与 `world_hash`；模拟侧功能性改动（`wx`/`Person.name`/power）随各自分支过 L1。
4. **AC-4（机械可读性断言与单一真源）**：玩家可见文案/截图中 `PENDING` 计数为 0（静态表 + `content/lang` 双补 `pwr.*`/`tip.place.*`），12 神力按钮均有 `art_icon_power_*` 图标或色块，未实装置灰写「尚未开放」；`v0` 基线 09 号图无 `PERSON #`/裸 key、有 `WorldCreated` 开篇与名字/地点，600 tick 内非空；观察器 NAME/REASON/TARGET 无 `—`（`REASON_NONE` 说人话、TARGET 本地化），名字来自 `wb_sim::life::names`、文化随 UI 语言，`wb_app` 无 `default_name`；观察器「他的一生」≥1 条或空态；`panels/chronicle.rs::template_text` 已删；`MotionScale` 可在无 bevy 构建下切换。
5. **AC-5（性能、范围与不回归）**：四时段+粒子+雨丝合入后 `metrics.json` 帧时间与 `--soak` FPS/step/RSS/longrun p99 写入 Wave Facts 且不劣于合入前（CPU 后处理增量目标 ≤1.0 ms/帧@640×360 `[待实测]`，超预算按 P1）；`--audio-null` 下哈希一致（V0 音频仍 null）；`quality` 降级阶梯只降视觉不改模拟；I-11 V0 项全部以合前修正/挂靠/新薄片进入 V0 关闭包：不新增 V1-P 编号、不新增 crate、不引入 `bevy_light_2d` 等新依赖、不新增 `SystemId`/8 阶段/存档段；冷启动试玩 10 问由新鲜上下文子进程实测记录于 `synthesis/qa/playtest-wave-N.md`（不伪造，juice 非 M9 体验门的充分条件）。

## 八、理由（要点）

1. **价值成立、时点错位**：wave1 实测 3.0/10 里 Q4/Q5 partial 与「看到 `CAST: V0-07 PENDING` 最想关掉」说明呈现欠账真实存在且边际成本低（18 条候选中约 11 条已在飞分支部分/完整实现）；但同一实测也说明分数由模拟与集成决定（Q2 取决于 T6b + content-balance + T8d，Q3/Q10 取决于 `fix/life-births` 与 `cjk-font-render`）。因此「先可玩、后魔法」——收窄为「合前修正 + 挂靠组装 + 新薄片」，不按探索 Top 8 原单新派。
2. **两处「合出来就反」的口径 bug 必须先修**：`feat/daynight-tint` 的 `display_phase` 偏移 0.30 与 `world_clock` 无偏移打架（实测 T30 显示 03:00 却是白昼、T110 显示 11:00 却是深蓝夜晚），且 `shots-baseline-v0` 的 tick 120/230 按旧钟选点，两分支一合日夜图整体反相，直接违背 `V0_PLAYABLE_SLICE` §5「HUD 时段与画面一致」；`bevy_view` 走 `Sprite` 自绘、不走 `render_world_rt`，daynight note 自承 Bevy 未接雨丝 pass——不先做 `compose_frame` 同源，juice 只是给截图做戏。故 V0-1 与 V0-8 优先。
3. **单一真源（D46）**：探索的 `default_name` 与 `fix/life-names` 的 `Person.name` 双轨、`ui/chronicle_text.rs` 与 `SimChronicle` 67 条模板第三套、`grade_rt` 与 `apply_scene_lighting` 两套色偏、`fhe_first_frame` 与 `v0` 两套截图脚本——全部否决，改为各自唯一来源；命名文化随 UI 语言解决 seed 3271 默认落 `hearth_en` 出英文名的问题。
4. **确定性、性能与可关**：juice 随机性一律 `hash(seed,id,index,salt)`、只读消费、不进 `world_hash`/存档；`apply_scene_lighting` 的 f32 逐像素 `exp` 与 `apply_rain_overlay` 的全屏 `sin` 收紧为 LUT/整型或实测 ≤0.6 ms，雨只画雨区；`MotionScale { Full, Soft, Off }` 与微震 ≤2 RT px、闪白 ≤3 Hz、闪白/微震幅度上限同批落地（FHE-T19）。
5. **反方意见吸收**：juice 不掩盖 P0（R-10）、`intro` 不暂停模拟（R-1）、不制造「与在飞重复」的新派（11/18 重叠 → 挂靠）；观感验收分机械层（进 `verify_v0`）与主观层（只作加分），避免口味争论卡 M9；砍单顺序与止损明确。

## 九、重访信号与止损

- **重访信号（任一触发主进程复核）**：① wave 试玩 Q4/Q5 仍为 partial/no；② 任一截图基线出现整屏平移（震动/入场未等 `idle`）；③ `apply_scene_lighting`/粒子合入后 `metrics.json` 帧时间 >16.6 ms 或 `longrun` p99 再恶化；④ 出现第二套相位/名字/模板/截图脚本；⑤ `bevy_view` 窗口与 headless 截图不一致；⑥ T8d/T4 合入后观察器 NAME 或编年史名字退回 `—`/`人物#`；⑦ 任何把 `MotionScale`/特效状态写进 `world_hash`/存档的提案；⑧ 美术审校把「像游戏」当硬门否决可机械验证的 V0 项；⑨ 任何把 `default_name` 或表现层派生名重新引入 `wb_app` 的提案。
- **止损**：若合并列车在 M9 前 1 个 wave 仍无法合入 T6b/T8d/T4/daynight，I-11 的 V0-2/V0-4/V0-3 全部停止新写代码，只保留 V0-8/V0-1 两项基础修正（窗口==截图、相位一致），其余顺延 V0b/V1；时间盒紧时按 §三「砍单与止损」从尾部砍（主菜单动效 → 创世小景 → 炊烟/波光 → toast 滑入/图标 → 「查看全部」跳转 → 第二句引导），**永不砍**清单见 §三。

## 十、开放问题（转后续）

- **已由裁判落定、随本裁决生效**：辩论 §0.4 十条口径收紧（「零模拟改动」改写、以在飞为唯一实现、HUD↔相位修复、`default_name` 否决、编年史不新写模板、`pwr.*` 补键、DR-4 升级 P0、LUT/雨区化、截图脚本统一 `v0`、7.5–9/10 预测加条件）全部随 D54 生效。
- **待后续核对**：`DISPLAY_PHASE_OFFSET` 取 `0.30`（07:12）或 `1/3`（08:00）由 V0-1 合前评审按 `feat/daynight-tint` 已有 7 张截图/单测迁移成本定，只改这一处；`bevy_view` 窗口显示 CPU 合成纹理对性能/输入延迟的实测（`[待实测]`）；`fix/life-names` 的 `culture_for_world` 改为随 UI 语言后对既有单测与 `snapshot_names` 的影响；英文界面编年史在 V0 仍显示中文模板（已知限制，V1 做 `chron.*` id↔key 映射）；`feat/v0-T8d-app-bridge` merge-base 落后 main 两条集成合并、合入时 `world_clock`/`app_shell.rs` 行号以合入时为准。

## 附：关联 feat 分支（截至裁决落盘 2026-12-21，观测口径）

- 在飞集成：`feat/v0-app-stack`（= `feat/v0-T8d-app-bridge` / `feat/v0-app-three` / `feat/app-menu-v0` / `feat/onboarding-v0-min`，含 T8d 接线、`feat/cjk-font-render`、`feat/daynight-tint`、`app-menu` 等在飞）；`feat/v0-T6b-powers`、`fix/content-balance-v0`、`feat/v0-T4-chronicle-producers`、`feat/shots-baseline-v0`、`fix/life-names`、`feat/p07-entity-ext`、`fix/life-births`。
- 在飞分支可能在本裁决落盘后继续推进；行号/文件名以合入时为准（参见 debate §6.1 锚点索引）。
