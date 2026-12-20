# I-11 议题辩论记录：「第一分钟魔法（First-Minute Magic / Juice）」——把 V0 从启动到前 3 分钟做成「真活、真好看、想再玩一局」

> - 议题：I-11（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-21｜子进程：`debate-i11`（正方 / 反方 / 中立裁判 三视角在一份文档内呈现，由同一子进程分戴三顶帽子、各自按最强论据立论，再由裁判逐条交锋）
> - 主要依据：`synthesis/ideas/I-11-first-minute-magic/exploration.md`（下称“探索”，v1.0，来源 S01–S25；18 条候选 C-01…C-18 + 附条 C-19/C-20；冷感诊断 J-01…J-14；决策请求 DR-1…DR-4）；同目录 `notes/implemented/feature/2026-12-21-first-minute-magic.md`（探索结论 Agent Note 基线）；`synthesis/ops/AGILE_PLAY_PROTOCOL.md` §3.1（P0–P3）、§3.2（预提交砍单 10 刀 + 永不砍 5 条）、§6（冷启动试玩 10 问与判分）；`synthesis/blueprint/V0_PLAYABLE_SLICE.md` §1.2（V0-P03/P05/P07/P08/P09）、§5（画面质量最低线「光照/昼夜：HUD 时段与画面一致」）；`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（FHE-S1、FHE-T02/03/05/07/08/11/12/19）；`synthesis/qa/playtest-wave1-2026-12-21-SUMMARY.md`（实测 3.0/10）；`synthesis/qa/artqa-v0-r2-2026-12-21-SUMMARY.md`（综合 6.6/10；wb_app 绑定 main 4.0 vs v0-app-three 7.0）；`synthesis/ideas/I-10-art-pack-swap/debate.md` 与 `verdict.md`（格式与裁决口径先例）；`workspace/state/directives.csv` D26/D38/D40/D42/D43/D44/D46/D48/D49/D50/D51。
> - 只读核查：`game` 仓 `E:/新worldbox项目调查/game` main 写时 **`01bda43`**（`merge(sim): V0-T2 SimSession real section save/restore + WBH2 world_hash`），并只读查看了在飞 worktree `game-worktrees/{daynight-tint, life-names, p07-entity-ext, shots-baseline-v0, onboarding-v0-min, app-menu-v0, v0-T8d-app-bridge, v0-T4-chronicle-producers, v0-T6b-powers, cjk-font-render, life-births, content-balance-v0}` 的分支 tip 与 diff。本辩论只说有锚点的事实，行号以 main `01bda43` 或在飞分支 tip 为准并注明分支；推断/推算/待实测分别标 `[推断]`/`[推算]`/`[待实测]`；不把探索的「会话数」估算当验收阈值；外部来源沿用探索 S01–S25（2026-12-21 快照），只作设计先例，不拷贝任何素材或数值。
> - 范围声明：子进程只写本文件与 Agent Note（`notes/implemented/process/2026-12-21-first-minute-magic-debate.md`）；不改 `verdict.md`、不改代码、不 git commit、不动任何状态文件。

---

## 0. 裁判速览

### 0.1 一句话建议裁决

**建议主进程裁决：`adopted_partial`（部分采纳）——采纳「第一分钟魔法 = 只读表现层的 Juice（即时反馈、人话可读、活感）」的方向，并给出 DR-1…DR-4 的明确答复（DR-2/DR-3/DR-4 按在飞事实改写）；V0 必做收窄为 8 条「合前修正 / 挂靠组装 / 新薄片」（其中 3 条是对在飞分支的合前修正、2 条是挂靠组装、3 条是真正的新薄片）；V1 做点光、事件卡、水面/风摆、音效、英文编年史与完整生平；明确拒绝「固定开场剧本、震屏 >2 RT px、全屏 Bloom/CRT、表现层写模拟、用特效掩盖玩法缺位、在 wb_app 再造一套派生名」。** 一句话：**juice 是「让已存在的东西被看见」，不是「让不存在的东西看起来存在」——第一顺位永远是 T2/T6b/T8d/life-births 这些让世界可玩、可施放的合入，juice 只准搭车、不准抢跑、更不准替代。**

### 0.2 三方立场与最锋利论据

**正方（Pro：第一印象是第一生产力，且 V0 的「冷感」是廉价可修的）**

1. **实测证据已经证明「不是内容少，是没被看见」**：冷启动试玩 wave1（main `01bda43`）3.0/10——Q2（神力可施放）no、Q3（不操作 60 s 世界仍在变）no、Q4（读懂个体）partial、Q5（编年史可读）partial、Q10 no；玩家原话「**不是画面不行，是无事可做**」「最想关掉：看到 `CAST: V0-07 PENDING` 的一秒」「进世界第一眼灰噪点，2 分钟兴趣归零」（`playtest-wave1-2026-12-21.md` §3）。janky 的反馈与裸开发文案是**第一分钟劝退点**；它们与模拟深度无关，属于呈现层欠账。
2. **感知阈值的硬证据**：Nielsen 的 0.1 s / 1 s / 10 s 三阈值（S07）与 NN/g 的进度指示研究（S08）说明「0.1 s 内要有响应、>1 s 要有反馈」；「Juice It or Lose It」（S01/S02）与 Vlambeer《The art of screenshake》（S04）证明**同一套规则**换一种反馈就能把「像技术骨架」变成「像游戏」。WorldBox 的卖点高度依赖同屏运动像素与神力颜色/粒子签名（S12/S12b/S12c）；RimWorld 把自己定义为 story generator、用事件驱动 Learning helper（S13/S13b/S14）；Rain World 的「活感」来自不依赖玩家的生物（S15）；DF Legends 让每个小人物的一生可追（S18）；星之海/星露谷证明像素一致的光照是「魔法感」的主要来源（S16/S17）。
3. **能力已就位、只差消费（零新依赖）**：`wb_render::lighting::SunState::at_phase`（`lighting.rs:325`）、`build_lighting_uniforms`（`:515`）、`apply_lighting`（`:558`）、`EMISSIVE_NIGHT_MIN_RATIO = 1.8`（`:34`）、`palette` 的 `BAYER_4X4`/`FLASH_DURATION_MS`、`anim::DISPLAY_CLOCK_CAP = 4.0`（`anim.rs:29`）、`ui::world_clock`（`ui/mod.rs:109`）、`PowerPreviewVm`/`UiFrame::ring`（`ui/mod.rs:447/:755`）、toast 队列（`ui/toast.rs`，同屏 3 条、30/60 tick、去重 50 tick）都在 main；`raster.rs:315 render_world_rt` 之后只差一个后处理与粒子绘制。四时段色偏在 `feat/daynight-tint` 已写 434 行 `daynight.rs` + 5 个单测 + 7 张截图；人名在 `fix/life-names` 已写 `Person.name`（1047 行 `life/names.rs` + 10 个单测）；编年史生产者 `feat/v0-T4-chronicle-producers` 已写 921 行 `ChronicleBridge`；`feat/v0-T8d-app-bridge` 已把观察器/编年史/神力回执 toast 接到 `SimSession`/`ChronicleView`/`LocBundle`。**这些都不是「从零造」，而是「合入 + 收口」。**
4. **成本低、确定性零风险、可截图 diff**：探索逐条估了 S/M/L 与 0.1–1.0 ms/帧；所有增强都可由 `(逻辑 tick, display_ms, hash(seed,id,salt))` 纯函数决定，可进 `verify_v0` 截图基线；`world_hash` 在「特效开/关 × 减少动效开/关」下逐字节一致。
5. **回报直接落在 V0 必达门上**：V0-P05（四时段色偏+HUD 一致）、V0-P07（首屏七问）、V0-P08（预览圈/回执 toast/可见后果）、V0-P09（编年史可读）与 FHE-T03/05/07/08/11/12 全部与「第一分钟」同构；修完后 10 问里 Q4/Q5 可从 partial 到 yes，Q2 由 T8d/神力合入即可从 no 到 yes。

**反方（Con / 红队：方向可认，但「第一分钟魔法」在 V0 现在的时点上是第二顺位，且探索版 Top 8 与在飞分支大面积重叠、多处口径互相打架）**

1. **「juice 掩盖玩法空洞」不是假想，而是 wave1 的实测结论**：wave1 的 Q10 = no，理由「不是画面不行，是无事可做」；人口 30 秒归零（64→31→0，之后 1700 tick 空世界）；神力只能预览不能施放；全英文 0 个中文字；`longrun` p99 尖峰 45.8–130.9 ms 四跑全 FAIL；1024 debug 43 FPS。在这些 P0 之前上 Top 8，等于给一栋没通水电的样板间做软装：截图变好看了，玩家进窗口仍然是「30 秒死光 + 点了没反应 + 4K 字里的 PENDING」。探索 §5.6 预测 Top 8 后 10 问 7.5–9/10，前提是「V0-07 已合入 + V0-06/V0-17 投影可用」；实测说明**分数由模拟与集成决定，不由 juice 决定**。
2. **Top 8 里大头已经在飞，探索方案会造成重复派发与双轨真相**：
   - **C-01**：`feat/daynight-tint` 已实现 `apply_scene_lighting`（消费 `LightingUniforms`：ambient+sun_color+season+weather+tonemap）与 `apply_rain_overlay`，7 张截图 + 5 个单测；探索还在写「在 `raster.rs:315` 后接 `grade_rt`、`ui/mod.rs` 加 `day_phase`」的 1 会话新派方案——重派即第二套实现。
   - **C-08**：探索建议「表现层 `default_name(seed,id)` 派生」，但 `fix/life-names` 已在 `wb_sim::life::Person` 上落权威确定性姓名（`derive_name(seed, PersonId, sex)`，不入 `state_hash`/存档、金值零变化），并接了 `snapshot_names`/`resolve_name`——两套命名 = 第二套真相，且 V1 迁并时必定换名。
   - **C-09**：`wb_sim::chronicle::templates` 的 67 条内置中文模板（含 32 条分类兜底） + `SimChronicle` 已存在（main `01bda43`），`feat/v0-T4-chronicle-producers` 已建生产者桥，`feat/v0-T8d-app-bridge` 已把编年史面板切到 `ChronicleView`；探索的「新增 `ui/chronicle_text.rs` + 模板表 + 开篇条目派生」是第三套模板。
   - **C-06 / C-18**：`feat/v0-T8d-app-bridge` 已在 `submit_power` 回执处弹 Applied/Refused toast（`app_shell.rs:850-860`），`content/lang/{en,zh_cn}.ron` 已有 `power.*.desc` 无 PENDING 的文案；`fix/content-balance-v0` 已在改神力参数/效果、`feat/v0-T6b-powers` 已接 `PowerRuntime`。
   - **C-04 / C-15 / C-05**：`feat/v0-app-three`（=`app-menu-v0`/`onboarding-v0-min` 同一 tip `738d719`）已绑真实美术、菜单按钮图标化、`tests/scripts/first_minute.json`；`feat/shots-baseline-v0` 已加 `--screenshot-script v0` 与 10 张规范基线图（含 `03_world_near_day/04_world_near_night/07_power_effect/08_observer_panel`）。
3. **在飞实现本身就有「HUD 与画面打架」的反相 bug，正好犯 V0-P05 的忌**：`feat/daynight-tint` 的 `display_phase(tick) = (tick % 240)/240 + 0.30`（`lighting.rs:267-274`），但 HUD 仍走 `world_clock(sess.tick)`（分支 `app_shell.rs:1072`；main `1068`）——`hour = tick%240 * 24 / 240` 无偏移。于是分支截图实测：**tick 30 → HUD `03:00` 而画面是白昼**（`v0_daynight_01_day.png` 实为 T30/03:00 亮灰）；**tick 110 → HUD `11:00` 而画面是深蓝夜晚**（`v0_daynight_03_night.png` 实为 T110/11:00 夜色）；黄昏 `02_dusk` 显示 `07:48`、黎明 `04_dawn` 显示 `17:00`。J-01「03:00 是正午」并未被修好，只是换了个方向反相，直接违背 `V0_PLAYABLE_SLICE` §5「HUD 时段与画面一致」。`feat/shots-baseline-v0` 的 `v0` 脚本又用旧钟选了 `tick 120 = 12:00`（新相位 0.80 = 夜晚）与 `tick 230 = 23:00`（新相位 0.26 = 白昼）——**两个在飞分支一合，基线日夜图会整体反相**。
4. **窗口玩家看不到 juice（D49 下的窗口/无头双渲染路径）**：main 上 `render_world_rt` 只被 `headless.rs:44` 调用；可玩窗口 `bevy_view` 走 Bevy `Sprite` 自绘（`main.rs` 的 `Sprite {...}` 多处）。`feat/daynight-tint` 的 agent note 自己承认「Bevy 视图路径只做了 `Sprite.color` 乘色与 `SetWeather`，未接入 `weather.wgsl` 全屏雨丝 pass（雨丝只在 CPU 光栅/headless 可见）」。探索 DR-4 假设「窗口与无头同一状态机、同一 `compose_frame`」——实测不成立：**合入 daynight-tint 后，截图里的雨丝/粒子/微震在窗口里一样都看不到**。不先解决「窗口 == 截图」的同源渲染，Top 8 就是「给截图做戏，不是给玩家做游戏」（D40 单一真相）。
5. **确定性/性能风险被低估**：`feat/daynight-tint` 的 `apply_scene_lighting` 对 640×360×3 通道逐像素做 `f32` 乘法 + `soft_light_channel` + `1 - exp(-exposure·v)`（每帧 ≈69 万次 `exp`），`apply_rain_overlay` 对全屏每像素做 `sin` 哈希（≈23 万次 `sin`）+ 仅 `>=0.985` 的稀疏条纹（截图 `05_rain_day` 可见只有零星几道淡丝）——两条都未用探索 §4.2 建议的「相位量化 1/48 LUT + 整型乘色（<0.25 ms）」；每帧开销 `[待实测]`，与 `PERF_BUDGET` 的渲染帧余量（wave1 debug 1024 窗口 43 FPS）叠加有风险。微震/缓动若用 `display_ms`（帧累加）而非 tick，截图脚本必须 `WaitFrames` 后截，否则基线假红（探索 RI-04 已列，但 Top 8 未把「截图脚本等动画结束」写成验收前置）。
6. **观感不可量化、审校易变成主观争论**：`artqa-v0-r2` 综合 6.6/10、main 4.0 vs v0-app-three 7.0 已是「绑定差异」，wave1 综合画面 4.5–5/10；「像游戏」「好看」只能靠 4 张时段图 + 首帧 + 神力前后 + 独立美术审校主观分。探索给了像素不等式（夜 < 白昼 0.65×、蓝>红、雨区 diff>0.5%、火区 R 上升）是好的，但「世界名淡出」「镜头落位」「主菜单背景」这类只能靠人看。
7. **依赖排序未写进 Top 8**：C-06 要等 `v0-T6b-powers`+`content-balance-v0`+`v0-T8d-app-bridge` 合入（T8d 的 merge-base 是 `4f5525d`，落后 main `01bda43` 两条集成合并，且 T8d 分支本身 **不含** `life/names.rs` 与 `SimView::resolve_name`——合入后观察器 NAME 仍会回到 `—`）；C-10「一生故事」依赖 `ChronicleView::person_timeline` 且个人事件在 V0 事件流里稀疏；`fix/life-births`（人口 30 秒归零）未合时，Q3/Q10 怎么加特效都救不回来。探索的 Top 8 没有把「等谁合入」写进排序与止损。
8. **已经把胶水/粒子拆出去做过的预算**：`artqa-v0-r2` 已判「main 未绑定真实美术（`first_atlas()`）、中文不可绘制、四时段+雨未渲染」为 V0 美术出口 P0；`feat/v0-app-three` 已覆盖「真实美术绑定 + 输入脚本 + 图标按钮」；I-11 再加一套独立 `fx/`、`ui/names.rs`、`ui/chronicle_text.rs`、`grade_rt`，与在飞分支的重叠面 >60%（探索 18 条中 11 条在飞已有部分或完整实现）——**I-11 的正确姿势是「裁决 + 合前修正清单 + 少量增量薄片」，不是「18 条新派」。**

**中立裁判（最锋利的一句）**

> 两方不在同一个问题上交锋：正方证明了「第一分钟魔法是 V0-P05/P07/P08/P09 的呈现面、成本低、数据已就位」（**价值与可行性问题**），反方证明了「探索版 Top 8 在 V0 当前时点是第二顺位、且 11/18 条与在飞分支重叠、还带着两个会合出反相/双轨的口径」（**时机、单一真源与集成顺序问题**）。所以结论既不是全盘采纳也不是驳回，而是**「采纳方向、改为合前修正 + 3 条新薄片、把窗口==截图与 HUD==画面写成 P0 前置、把 juice 排在 T2/T6b/T8d/life-births 合入之后」**。

**最锋利的正方论据（一行）**：wave1 的 3.0/10 里 Q1/Q4/Q5 的 partial 与 Q3/Q10 的 no 有一半是「呈现欠账」——数据都在 `WorldView`/`Receipt`/`ChronicleView` 里，只差按 0.1 s 的时序送到玩家眼前，且 11/18 条已有在飞实现，边际成本接近零。

**最锋利的反方论据（一行）**：把探索 Top 8 当新派清单，会和 daynight-tint、life-names、T4、T8d、shots-baseline-v0 造出两套色偏/两套名字/两套模板/两套截图脚本，而且 in-flight 的 daynight-tint 已经造出「HUD 03:00=白昼、11:00=夜晚」的反相、雨丝只在 headless 可见——先合前修正、先让窗口==截图、先让世界别在 30 秒死光，再谈魔法。

### 0.3 核心判断速览（供主进程裁决）

| # | 判断 | 建议 |
|---:|---|---|
| 1 | 方向是否采纳 | **采纳（部分）**：只读表现层 Juice 方向 + DR-1…DR-4 答复；**不做** 18 条新派 |
| 2 | V0 做什么 | **8 条**（见 §4.3）：3 条「在飞分支合前修正」（C-01/C-18/C-07/C-08/C-09 的口径修正）、2 条「挂靠组装」（C-06+C-12 挂 T8d/T6b；C-03 雨丝挂 daynight）、3 条「新薄片」（C-04+C-17 首帧钩子；C-10 观察器一生故事轻版 + C-11；C-05/C-15 加载页与主菜单静态背景）；C-14 炊烟/波光并入 C-06/C-03 粒子薄片 |
| 3 | V0 前置 P0（不可被 juice 绕过） | ① 窗口（`bevy_view`）与截图同源（DR-4 升级：CPU `compose_frame` 上传单纹理或同源调用）；② HUD 时钟↔光照相位单一真源（修 daynight-tint 反相）；③ 先合 `fix/life-births`/`v0-T6b-powers`/`content-balance-v0`/`v0-T8d-app-bridge`/`fix/life-names`/`feat/v0-app-three` 再谈「第一分钟」验收（否则 Q2/Q3/Q10 无法过） |
| 4 | V1 做什么 | C-02 点光/自发光、C-16 事件卡（I-05 B-lite 读口）、C-19 水面/风摆、C-20 音效（V1-P10）、C-13 数字滚动/浮字、完整生平时间线/因果跳转、英文编年史（`chron.*` key 切换）、季节三层色偏、其余 11 种天气视觉、完整 ONB-01…12（FHE-T13）、WGSL 单 pass 光照替换 CPU 合成 |
| 5 | 拒绝 | R-1 固定开场剧本、R-2 震屏>2 RT px/持续抖动/色差/CRT、R-3 全屏 Bloom/景深/体积雾、R-4 非最近邻平滑、R-5 新语言/未本地化特效文案、R-6 商业素材、R-7 表现层写模拟/哈希、R-8 V0 新渲染依赖（`bevy_light_2d`）；**新增** R-9 在 `wb_app` 再造 `default_name` 派生名（与 life-names 双轨）、R-10 用 juice 替代 P0 可玩缺口/抢跑合入、R-11 新增 `fhe_first_frame`/第二套截图脚本名（统一入 `v0` 脚本）、R-12 V0 常态路径用 f32 逐像素 `exp` 光照（须 LUT/整型或实测 ≤0.6 ms） |
| 6 | 确定性 | juice 随机性一律 `hash(seed, id, index, salt)`；输入只读 `WorldView`/`Receipt`/`Fact`/`ChronicleView`/`tick`/`display_ms`；`world_hash` 在「特效开/关 × 减少动效 on/off × 音效 on/off」下逐字节一致；微震只改相机局部整数偏移、不改 `camera` 本体、≤2 RT px、`减少动效` 归零 |
| 7 | 性能 | 不占模拟 4 ms 单步预算；渲染帧增量为 `compose_frame` 内一次遍历（LUT 乘色 + ≤300 粒子）`[目标 ≤1.0 ms/帧，待实测]`；`quality` 降级阶梯只降视觉不改模拟；把「四时段+粒子+雨丝」合入后 `metrics.json` 的帧时间对比写入 Wave Facts |
| 8 | 单一真源（D46） | 四时段相位唯一来自 `wb_render::display_phase`（`world_clock` 由它派生）；人名唯一来自 `wb_sim::life::names` 的 `Person.name`（`wb_app` 不派生）；编年史唯一来自 `SimChronicle` 模板 + `ChronicleView`（删 `panels/chronicle.rs::template_text` 遗留）；截图唯一入口 `--screenshot-script v0`（daynight 脚本仅作 P05 诊断，不进 `verify_v0` 基线）；文案统一 `i18n.rs`/`content/lang` 双语，新 key 补齐 `pwr.*`/`tip.place.*` |
| 9 | 不做什么 | 不新增 crate、不新增 SystemId/8 阶段/存档段（`fix/life-births` 的 forage config 与 `fix/life-names` 的 name 均为其分支自带、不入哈希）；不在 V0 做点光/WGSL 单 pass/音频资产/事件卡/Mod 化 |
| 10 | 主进程需裁决 | DR-1 边界改写、DR-2 采用 `fix/life-names` 权威名 + 文化按语言、DR-3 单一相位（offset 1/3 → tick 0 = 08:00）、DR-4 升级为「窗口==截图」P0 前置并让 `bevy_view` 显示 CPU 合成 RT 纹理 |

### 0.4 探索报告需收紧 / 改写的口径（只读核查后新增，10 条）

1. **「零模拟改动」不能作为 V0 全局口号**：`feat/daynight-tint` 为 V0-P05 改了 `wb_sim::wx`（`WeatherSink::burning/extinguish` + `WeatherCounters.fire_extinguished`，codec 改 1 行、不入 `world_hash`），`fix/life-names` 改 `wb_sim::life::Person.name`，`v0-T6b-powers` 改 session power phase——这些都是 V0-P05/P07/P08 的模拟侧必需，不是 juice。**收紧为**：juice 元素零模拟改动、只读消费；模拟侧变化归各自功能分支并走确定性 L1 门禁。
2. **C-01 已被 `feat/daynight-tint` 实现且实现口径与探索不同**：探索的 `grade_rt`（整型乘色/LUT、`ui/mod.rs::day_phase`）在分支里变成 `wb_app::daynight::lighting_for`（`SunState::at_phase(display_phase(tick))`+`SeasonTint`+`WeatherTint`）→ `raster::apply_scene_lighting`（f32 + tonemap）。**裁决以分支语义为准、性能与 HUD 一致做合前修正**，不再新派 `grade_rt`。
3. **HUD↔画面相位反相**：分支 offset 0.30 与 main `world_clock(0)==00:00`（`ui/mod.rs:1129` 单测）打架；探索 DR-3 说「默认开局 08:00–10:00」，实现时未落。**这一条不修，C-01 不能算过 V0-P05**。
4. **C-08 派生名与 `fix/life-names` 冲突**：探索 `default_name(world_seed, person_id)` 基于 `hash`；分支用 `derive_name(seed, PersonId, sex)` + `content/names/person_names.ron`（文化按 seed 选：seed 3271 → `hearth_en` 英文名，seed 0 → `hearth_zh` 中文名）。**否决派生名；采纳分支；补「文化按当前语言」修正**。
5. **C-09「新增 `ui/chronicle_text.rs`」与 `SimChronicle`/`ChronicleView` 冲突**：main `wb_sim/src/chronicle/templates.rs` 已有 67 条 `text_zh` 模板（含 32 条分类兜底）与 `render_template_text`；T8d 已改 `collect_rows(&dyn ChronicleView, filter)`；但 `display_actor` 无名字兜底为 `人物#{id}`/`地点#{id}`（`templates.rs:1212-1232`），且 T4 桥和 T8d 都**没有调用 `register_name`**（main `chronicle.rs:344` 已有该 API）。**收紧为**：删 app 遗留模板、在 T4/T8d 合入时把 `snapshot_names` 灌进 `SimChronicle::register_name`，而不是新写 `chronicle_text.rs`。
6. **C-18「去 PENDING」在 T8d 下仍会残留**：T8d 的 `t()` 先查 `LocBundle`（`content/lang`），再回退静态表；`content/lang/{en,zh_cn}.ron` 有 `power.rain.desc` 等（无 PENDING）但**没有 `pwr.*` 键**（grep 0）——`pwr.subtitle`/`pwr.hint` 仍落回静态表里的 `V0 SUBSET 12 / CONTENT PENDING`、`... (CAST: V0-07 PENDING)`；静态表 `i18n.rs` 仍有 19 行含 `PENDING`，`tip.place.*` 3 条同病。**收紧**：补 `pwr.*`/`tip.place.*` 的 `content/lang` 键或直接改静态表双语；`ACH --`/`DET TILES DETERMINISTIC`/`V0.1 FIRST SCREEN`/`FHE DEFAULT`/`HH #`/`SET #` 裸 token 进「玩家可读化」清单（Q1）。
7. **DR-4 前提不成立（窗口不是 CPU raster）**：main `render_world_rt` 只被 `headless.rs:44` 调用；`bevy_view` 走 `Sprite`；分支笔记自承 Bevy 无雨丝 pass。**升级为 P0**：V0 内让可玩窗口显示 `compose_frame` 的 CPU RT（单纹理），或至少把同一 `FrameFx` 参数喂给两条路径；否则 juice 只存在于截图。
8. **性能路径要收**：分支 `apply_scene_lighting` 的 f32 `exp` 与 `apply_rain_overlay` 的全屏 `sin` 未走 LUT；`v0_daynight_05` 雨丝过稀、且为全屏而非神力请求半径 6 格；火/烟/火星/点光/自发光 1.8× 未做。**收紧**：C-01 合前改为相位量化 LUT 或实测 ≤0.6 ms；C-03 雨区化 + 火系粒子作为 fx 薄片补齐。
9. **截图脚本多套并存**：`shots-baseline-v0` 的 `v0`（10 张，verify_v0 阶段 E 识别）、`daynight-tint` 的 `daynight`（7 张，仅诊断）、探索的 `fhe_first_frame.png`/4 时段图——**统一**：`v0` 为唯一入仓基线（含 03 昼/04 夜），`daynight` 保留为 P05 诊断脚本不进基线；不再新增 `fhe_first_frame` 脚本名，`fhe_first_frame.png` 由 `v0` 的 03 号图承担或由独立美术审校另存。
10. **探索 §5.6「Top 8 后 7.5–9/10」的预测需加条件**：以 wave1 实测 3.0/10 为基线，Q2 取决于 T6b+content-balance+T8d 合入，Q3/Q10 取决于 `fix/life-births`（人口 240 tick 54→57）与 `cjk-font-render`（中文可读），juice 只负责 Q4/Q5 的一半与「看得下去」；不得把 juice 当 M9 体验门的充分条件。

---

## 1. 正方论证（最强论据）

### 1.1 第一印象对可玩性、留存与口碑的价值

- **首因效应是复杂模拟游戏的「第二次机会」**：GDC 2017《From Rational to Emotional》（S21）与《ThursDev: FTUE》（S22）都把「前几分钟的情绪」视为留存的前置条件；V0 面对的是「没看过任何文档、点开构建就玩 10 分钟」的冷启动试玩员（`AGILE_PLAY_PROTOCOL.md` §6.1），wave1 的结论正是「第一印象：菜单像正经像素游戏，进世界第一眼灰噪点，2 分钟兴趣归零；最想关掉：看到 `CAST: V0-07 PENDING` 的一秒」（`playtest-wave1-2026-12-21.md` §0/摘要）。**这句话本身就是「第一分钟魔法」的需求说明书。**
- **反馈延迟是硬阈值，不是口味**：Nielsen 1993（S07）「0.1 s 像即时反应、1 s 不打断思路、10 s 才需要百分比进度」；NN/g（S08）「>1 s 用进度指示、2–10 s 百分比、>10 s 给估计」。wave1 的 Q2 是 no（点了没反应，只有预览圈 + `CAST: V0-07 PENDING`），Q7 是 no（非法操作无原因无红圈）。**神力六件套（C-06）就是把 Q2/Q7 从 no 拉回 yes 的最短路径**：预览圈已在（`UiFrame::ring`，`v0_12_04_powers.png` 可见青色圈 + `RAIN: LAND OK`），T8d 已弹 Applied/Refused toast，只差世界变化/粒子/微震/编年史一行 + 去掉 PENDING 文案。
- **「同一套规则换个反馈」的经典证据**：Jonasson & Purho 2012（S01/S02）把打砖块逐层加上缓动、粒子、音效、屏幕效果后，规则一字未变而「像换了一个游戏」；Vlambeer（S04）用「小幅度、快衰减、与动作同向」的震屏让开火有分量；樱井政博（S05）的命中停顿强调「短到不打断节奏」；GMTK（S06）把 game feel 拆成输入/响应/镜头/音效/粒子可独立调参的层——**这与 I-11「只改表现层、每条独立可关、可回滚」的形态完全同构**。同时必须引用反方来源 S03（Game Developer 2014）：「过度 juice 会挤掉沉浸与可读性」——所以本辩论把「可关 + 上限 + 不遮挡」写进每条候选。
- **「活的世界」有可偷的先例**：RimWorld 把自己定义为 story generator（S13b），Learning helper 只在事件发生时弹一课（S14）；Rain World 的「活感」来自不依赖玩家的生物、以及会失败的 AI 与程序化动画（S15/S15b/S15c）；DF 的 Legends 让每个小人物的一生可追（S18）；WorldBox 的商店描述与更新公告用大量 GIF 讲话（S12/S12d/S12e），其画面卖点是「密集的小东西 × 大场面 × 即时着色」。**迁移到 V0**：explore 已把机制收敛为 C-08/C-09/C-10（人名+人话原因+人话编年史+一生故事 = DF Legends 的 V0 入口）、C-04（首帧就会动）、C-14（环境粒子补运动像素密度）。
- **「好看」可以直接变成可验证的验收**：V0 `PLY` 的 Q10 是「愿不愿意再玩 10 分钟」；wave1 的答案 N 的理由是「无事可做」，但 Q4/Q5 的 partial 理由都是「读不懂 / 裸 ID / 全英文」。**把已存在的数据用中文人话讲出来，是唯一不增加模拟内容就能改善 Q4/Q5/Q10 的手段**，且与 V0-P05/P07/P08/P09 的验收项一一对应（`V0_PLAYABLE_SLICE.md` §1.2）。

### 1.2 哪些候选成本低、收益高（基于切片实据，而非万能论）

| 候选 | 探索成本 | 切片实据（在飞分支已做多少） | 直接撬动的门 | 阈值/风险 |
|---|---|---|---|---|
| C-01 四时段色偏 | S–M | `feat/daynight-tint`：`daynight.rs` 434 行、`apply_scene_lighting`+`apply_rain_overlay`、5 单测、7 张 1280×720 截图、双跑一致 | V0-P05、FHE-T03、Q3/Q10 | 只需修 HUD 相位 + 性能路径（反方 2.3/2.5） |
| C-06+C-12 神力六件套+微震 | M | `feat/v0-T8d-app-bridge` 已有 `submit_power → Receipt → toast`（`app_shell.rs:850-860`）；`feat/v0-T6b-powers` 已接 `PowerRuntime`；`fix/content-balance-v0` 已改火/陨石生命周期与参数 | V0-P08、FHE-T05/07/12、Q2/Q7 | 缺粒子/微震/编年史一行/red-refusal 复制；微震上限 2 RT px、`减少动效` 归零 |
| C-08 人名+人话原因/目标 | S | `fix/life-names`：`Person.name`+`names.rs` 1047 行+10 单测+`resolve_name`；`p07-entity-ext`：`human_ext_view_with_home` 补 `reason/target`（迁居→`TargetRef::Settlement`）；T8d 已把 `reason.*`/`action.*` 映射到 LocBundle（`content/lang` 各 15 条 reason） | V0-P07、FHE-T11、Q4 | 合入 T8d 后 `name_key` 需接 `names`；`hearth_en` 文化要跟语言走 |
| C-09 编年史人话模板 | S–M | main 已有 `chronicle/templates.rs` 67 条内置中文模板（含 32 条分类兜底） + `SimChronicle`；T4 已有 `ChronicleBridge`（921 行）；T8d 已把面板切到 `ChronicleView`；`content/lore/chronicle_templates.ron` 20 条 | V0-P09、FHE-T08、Q5 | 需 `register_name` 灌名 + 删 app 遗留 `template_text` |
| C-10 观察器「一生故事」轻版 | M | `ChronicleView::person_timeline(id)` 已有实现（`chronicle.rs:896`），`SimChronicle.by_actor` 已建索引；`inspector.rs` 145 行最小面板 | V0-P07/P09 增强、Q4/Q5/Q10 | 事件稀疏→空态文案；唯一需要在 app 侧新写的面板小件 |
| C-03 雨/火粒子 | M | 雨丝骨架已有（`apply_rain_overlay`，但全屏、稀疏、仅 CPU 路径）；`assets/art` 资源名 `fx_raindrop_00..03`、`fx_wx_rain_00..` 已在 `atlas.json`（artqa 记 29 组 fx 130 帧） | V0-P05/P08、FHE-T05、Q2/Q3 | 需粒子纯函数（只用 tick/display_ms/hash）、火系 4 类 + 雨区化、z 序 |
| C-18+C-07 去开发态+toast 升级 | S | `content/lang` 已有 `power.*.desc`（无 PENDING）；T8d 已走 LocBundle；`ui/toast.rs` 已有同屏 3/30/60/50 tick；`hud/toast.rs` 43 行 | Q1/Q2、UI-SCR-05/15 | 补 `pwr.*`/`tip.place.*` 键、静态表 19 行 PENDING、裸 token 清单 |
| C-11 选中环/悬停提示条 | S | `app_shell.rs:829-847` 已有 `selected_entity`/hover 状态；`raster.rs:114 draw_ring` 已有环绘制；FHE-T11 要 80 ms 提示条与「姓名 · 动作 · 原因」 | V0-P07、ONB-02/06、FHE-T07 | `减少动效` 关脉动；提示条不挡命中 |
| C-04+C-17 首帧 3 秒钩子 | S–M | `tour.rs:42 FocusSettlement`、`WaitFrames` 已有；`app_shell.rs:1222 build_ui_frame`；world_name 目前是 `WORLD {seed}`（`app_shell.rs:486/564`），`content/onboarding.ron:30` 有 `初火界` | FHE-T03、V0-P03、ONB-01、Q1/Q10 | 落点必须 3×3 有活人；任意输入可跳过；期间模拟照常 |
| C-05 加载页观感 | S | `screens/mod.rs:289 LoadingScreen`、`tick_loading`（`app_shell.rs:442`）分步推进；`content/onboarding.ron` 有 tips | FHE-T02、UI-SCR-01、Q1 | 进度绑定真实 `step_index/17`；1024 gen ~0.7–2.5 s |
| C-15 主菜单活背景 | S（轻） | `screens/mod.rs:75 MainMenuScreen`；`tests/screenshots/v0/01_main_menu.png`；需 1 张自产 640×360 场景图 | UI-SCR-02、Q1/Q10 | ART-20 自产；可退化为真实世界截图 |
| C-13 数字微动效 | S | `hud/top_bar.rs` 74 行；`display_count_equals_roster` 约束 | FHE-T07、Q2 | 125 ms 节流协调 |
| C-14 环境粒子（炊烟/波光） | S | `assets/art` 有 `fx_*` 资源；`WorldScene` 已有聚落/房屋（`settlement_summary`） | Q3、V0-P03/06 | ≤64 粒子 <0.05 ms；并入粒子薄片 |

> 结论：**真正需要新写代码的不是 Top 8 的全部，而是「C-04/C-17 首帧钩子、C-10+C-11 观察器一生故事与选中反馈、C-05/C-15 加载页与主菜单、以及 C-03 的火系粒子+雨区化+炊烟/波光」这四件套**；其余 5 条是给已在飞分支的「合前修正 + 组装」。这正好支持「部分采纳」而非「按探索原单派发」。

### 1.3 正方对既有约束的回应

- **确定性（D26/NFR-20、ART-14 C 类）**：所有 juice 组件都是纯函数——输入 `(tick, display_ms, WorldView/ChronicleView 投影, hash(seed,id,salt))`，输出像素或整数偏移。`world_hash` 只来自模拟；`display_ms` 仅用于微震/滑入/淡出等**不写入模拟**的表现量。在飞 `daynight-tint` 已证明「RAIN 覆盖层只由 `(seed, tick)` 驱动、双跑截图 `fnv1a64` 一致」（`v0_daynight_metrics.json` 7 张各不同 hash 且两跑一致）是可行的。
- **性能（P95 ≤4 ms@1024²、1× ≥60 FPS、UI ≤1 ms/帧）**：juice 不进 8 阶段、不占模拟预算；RT 只有 230,400 像素，一次遍历的 LUT 乘色 `[推算 0.3–0.6 ms]` + ≤300 粒子 `[推算 0.1–0.3 ms]` 在 16.6 ms 帧预算内；`quality` 阶梯关视觉不改模拟（ART-40）。**正方接受反方对此提出的「必须先实测再合」条件**（见 §4.2）。
- **D38 分层**：`wb_render` 只被只读消费（`lighting`/`palette`/`anim`/`camera` 都是纯数据/纯函数，不反向依赖 `wb_sim`）；`wb_app`（L4）持有 `FxDirector`/`IntroAnim`/`ToastQueue` 等视图状态，不调用 `GameSession::submit`、不写 `WorldMap`、不写存档段。
- **D40 单一真相**：所有效果由真实数据驱动（色偏来自 tick、雨来自 `WeatherVisual`、火来自火格、烟来自聚落/房屋、浮字来自 `FrameDelta` 人口差、编年史行来自 `ChronicleView`）；`IntroAnim` 期间模拟照常推进，可被任意输入打断；**没有任何「10 秒后世界才动」的演出**。
- **D46 单一真源**：图标只用 `assets/ui/atlas_ui.*` 与 `assets/art` 的 `art_icon_power_*`（`atlas.json` 中 50 帧，含 rain/fire/lightning/quake/tsunami/heal/harm/fund/mediate/volcano/undo 与全部 12 个 V0 神力）；颜色只用 `wb_render::palette` 64 色 + `theme` 令牌；字体只用 `assets/fonts/`。
- **D48/D43（V1 才做）**：点光、事件卡、水面/风摆、音效、完整生平、WGSL 单 pass 一律列 V1，不在 V0 派发。

---

## 2. 反方论证（质疑与风险，最强论据）

### 2.1 时点错位：wave1 的 P0 未清，「第一分钟魔法」是第二顺位

- **实测基线**：`playtest-wave1-2026-12-21-SUMMARY.md`（main `01bda43`）：结论**不可玩 3.0/10**（yes 1 / partial 4 / no 5），八步走到第 5 步；阻断级困惑 Top3：① 神力只能预览不能施放；② 世界 30 秒死光（64→31→0 之后 1700 tick 恒 0）；③ 全英文 + 开发占位语 + NAME/REASON/TARGET 为 `—`。`longrun` p99 45.8/53.1/63.4/130.9 ms 四跑全 FAIL；1024 debug 43 FPS；`tests/screenshots/v0/` 0 张。
- **按 §6.4 规则**：≤4/10 且出现阻断级困惑 → **不过 → 下一 wave 不加新功能：停新功能派发，转修 P0/P1**。探索的 Top 8 大半是「新功能/新薄片」——C-04 开场动画、C-05 加载页观感、C-15 主菜单背景、C-10 一生故事、C-03 火系粒子——若当作新派清单发下去，直接违背 wave1 的处置规则与 D43（V0 冻结非 V0 新派，只挂靠/合前修正）。
- **「分数由模拟决定，不由 juice 决定」的算术**：wave1 的 3.0 来自 Q9=yes、Q1/Q4/Q5/Q6=partial。修完 T6b+content-balance+T8d+life-names+life-births+cjk 后，**即使不加一条 juice**，Q2（神力可施放）、Q3（世界不死光）、Q4（NAME/REASON/TARGET 有值）、Q5（编年史有中文模板）已有 4 条从 no/partial 抬到 yes 的现实路径（前提是这些分支合入且接线正确）——10 问从 3.0 到 ≥6 基本是「集成收益」，juice 负责的是把 Q4/Q5 的 partial 推到 yes 与让首帧「有动静」。**先合集成、再谈魔法，顺序不能反。**
- **「juice 掩盖玩法空洞」有实测先例**：wave1 Q10「不是画面不行，是无事可做」；如果此时把精力投到开场动画/主菜单背景/一生故事，截图会好看，但玩家 2 分钟内仍然点不出一个神力、30 秒后世界死光——**「juicy 的死世界」比「朴素的活世界」更糟**，因为它消耗了信任然后把玩家摔下来。

### 2.2 与在飞分支的重复与双轨（逐条对照 in-flight 实证）

| 探索候选 | 在飞分支已有实现 | 冲突/双轨风险 |
|---|---|---|
| C-01 四时段色偏（`grade_rt`/`ui::day_phase`） | `feat/daynight-tint`：`wb_app::daynight::lighting_for`+`raster::apply_scene_lighting`+`wb_render::{TimeOfDay, DayNightTint, display_phase, DISPLAY_PHASE_OFFSET}`；7 截图+5 单测；`wb_sim::wx` 灭火计数 | 两套相位（探索 `(tick%240)/240` vs 分支 `+0.30`）；两套实现（LUT 整型 vs f32）；两套截图（`v0` vs `daynight`） |
| C-08 人名（`default_name` 派生） | `fix/life-names`：`Person.name`（`derive_name(seed,id,sex)`，`content/names/person_names.ron` 93 行、`names.rs` 1047 行）；`p07-entity-ext`：`human_ext_view_with_home` 补 `reason`/`target`（`TargetRef::Settlement`） | 两套命名=第二套真相；seed 3271 为 `hearth_en` 英文名，与「中文可读」目标冲突；T8d 不含 names.rs |
| C-09 编年史人话模板（`ui/chronicle_text.rs`） | main `chronicle/templates.rs`（67 条内置中文模板（含 32 条分类兜底））+`SimChronicle`；`feat/v0-T4-chronicle-producers`（`ChronicleBridge` 921 行，`sync_life/fauna/power/wx`）；`feat/v0-T8d-app-bridge` 把面板切到 `ChronicleView` | 第三套模板；`template_text` 遗留 `PERSON #` 未删；T4/T8d 未调用 `register_name` → 名字落为 `人物#{id}`/`地点#{id}` |
| C-06 神力六件套（`FxDirector`+toast+编年史） | `feat/v0-T8d-app-bridge`：`submit_power` 回执 → Applied/Refused/Duplicate/Undone toast（`app_shell.rs:850-860`）；`feat/v0-T6b-powers`：`PowerRuntime` 合 main；`fix/content-balance-v0`：火/陨石生命周期+参数 | 探索的 `FxDirector.on_receipt` 需与 T8d 的 toast 路径合流，不能各弹一套 |
| C-18 去 PENDING + 图标 | `content/lang` 已有 `power.*.desc`；`atlas.json` 有 50 帧 `art_icon_power_*`；T8d 走 LocBundle | `content/lang` 缺 `pwr.*`（0 条）→ `pwr.subtitle`/`pwr.hint` 仍出 PENDING；静态表 19 行 PENDING |
| C-04/C-17 首帧钩子、C-15 主菜单、C-05 加载页 | `feat/v0-app-three`（`app-menu-v0`/`onboarding-v0-min` 同 tip `738d719`）：真实美术绑定、菜单按钮带图标（`icon_panel_world`/`icon_speed_play`）、`tests/scripts/first_minute.json`（input script 首分钟）；`feat/shots-baseline-v0`：`v0` 脚本 + 10 张规范基线（03/04 昼/夜、07 神力、08 观察器、09 编年史） | 多套截图脚本；两条线对 `v0` 基线图 tick 的约定未统一（见 2.3） |
| C-03 雨粒子 | `feat/daynight-tint`：`apply_rain_overlay`（全屏 `sin` 哈希，稀疏条纹） | 只在 CPU/headless 路径；未按雨区半径 6 格裁剪；火/烟/火星完全未做 |
| C-12 微震 | 无（0 行） | 真正的新薄片；但依赖 `display_ms` 与截图 `WaitFrames` 口径 |

> 统计划算 `[推断，可逐行核对]`：18 条候选中 **11 条**（C-01、C-03 雨、C-04 部分、C-05 部分、C-06 部分、C-07 部分、C-08、C-09、C-12 无但依赖、C-15 部分、C-18、C-11 部分、C-14 资源）在飞已有部分或完整实现；真正空白的新增只有 C-10 一生故事轻版、C-04 的 `IntroAnim`/世界名、C-05 的创世小景、C-15 的背景图、C-03 火系粒子、C-12 微震、C-13 数字滚动、C-14 炊烟/波光。

### 2.3 两处「合出来就反」的口径 bug（比重复更危险）

1. **HUD 时钟 ↔ 光照相位反相（实测截图）**：`feat/daynight-tint` 的 `display_phase(tick) = (tick % 240)/240 + 0.30`（`wb_render/src/lighting.rs:267-274`）；`wb_app::daynight::phase_for_tick` 返回 `display_phase(tick)`；但 HUD 仍 `world_clock(sess.tick)`（分支 `app_shell.rs:1072`；main `app_shell.rs:1068`），`ui/mod.rs:109-121` 的 `hour = (tick % 240) * 24 / 240` 无偏移，单测钉死 `world_clock(0) == (1,"SPRING",1,0,0)`、`world_clock(12) == 01:12`（`ui/mod.rs:1129-1134`）。于是分支截图：
   - `v0_daynight_01_day.png`（tick 30）：HUD `03:00`，画面是**白昼**（J-01 反相复现）；
   - `v0_daynight_03_night.png`（tick 110）：HUD `11:00`，画面是**深蓝夜晚**；
   - `v0_daynight_02_dusk.png`（tick 78）：HUD `07:48`，画面是黄昏；`v0_daynight_04_dawn.png`（tick 170）：HUD `17:00`，画面是黎明。
   - 后果：违反 `V0_PLAYABLE_SLICE.md` §5「光照/昼夜：HUD 时段与画面一致」，探索 J-01 未修好只是反向；`feat/shots-baseline-v0` 的 `v0` 脚本按旧钟选 `V0_DAY_TICK=120`（新相位 0.80=夜）与 `V0_NIGHT_TICK_DELTA=110 → tick 230`（新相位 0.258=昼），两分支一合，`03_world_near_day.png`/`04_world_near_night.png` 会整体反相。
2. **窗口玩家看不到 juice（D49 下窗口≠截图）**：main `render_world_rt` 只被 `headless.rs:44` 调用（grep 全仓 `crates/wb_app/src` 仅 `headless.rs:44` 与 `lib.rs:55` 的 re-export 及测试）；`bevy_view` 窗口路径是 Bevy `Sprite`（`main.rs` 中 `Sprite { ... }` 多处，`main.rs` 937 行）。`feat/daynight-tint` 的 note 明文写「Bevy 视图路径只做了 `Sprite.color` 乘色与 `SetWeather`，未接入 `weather.wgsl` 全屏雨丝 pass（雨丝只在 CPU 光栅/headless 可见）」。**也就是说，按探索原方案做完 Top 8，无头截图会变好看，但 wave1 的窗口玩家看到的仍然是灰噪点+无雨无粒子**——D40「单一真相」与「每个合并服务于整体可玩闭环」都要求先解决这个分裂，否则 juice 只是给验收看的。

### 2.4 观感不可量化、审校容易变成口味争论

- `artqa-v0-r2` 的综合 6.6/10 是「资产本体 7.0–7.6、工程/许可 8.8、wb_app 绑定 main 4.0 vs v0-app-three 7.0」的混合分；wave1 的「画面约 4.5–5/10（主菜单 6.5、世界主画面 4.5、光照/昼夜 2.0、中文 0）」是目检主观分。「世界名淡出」「镜头 1.2 s 落位」「主菜单活背景」「创世小景」这类只能靠人看；若验收写成「美术审校 PASS」，I-11 可能在 M9 前引入无法辩护的主观回合（「像游戏」标准由谁定？）。**反方要求**：凡进入 V0 验收的 juice 项，必须给**可机械断言的像素/哈希不等式**（夜亮度 < 昼 0.65×、夜 B>R、雨区 blue 比例上升、火区 R 上升、双跑 `fnv1a64` 一致），主观项只作加分不进 M9 硬门。
- 探索给的像素不等式本身是好的（§5.2/§5.3），但「微震截图位移」会打穿截图像素基线：微震在 `display_ms` 上跑，若截图脚本恰在震动帧捕获，基线差 1–2 px 整屏平移，`verify_v0` 阶段 E 会假红（探索 RI-04 已列，但 Top 8 未把「`v0` 脚本在无活跃震动帧捕获 / `FxDirector.idle` 断言」写成硬条件）。

### 2.5 性能与确定性风险（在飞代码已暴露）

- **f32 光照 + `exp` + 全屏 `sin`**：分支 `apply_scene_lighting` 对每个像素 3 通道做 `soft_light_channel` + `1 - exp(-exposure·v)`（`raster.rs:380-430`），`apply_rain_overlay` 对每像素调用 `sin` 哈希（`raster.rs:434-475`），均未走探索 §4.2 的「相位量化 1/48 LUT + 整型乘色 <0.25 ms」；`[待实测]` 每帧开销，叠加 wave1 的 1024 debug 43 FPS 与 `longrun` p99 尖峰，渲染帧余量不是「余量充足」而是「未量」。
- **微震与表现时钟**：`display_ms` 在窗口路径来自真实帧累加 dt（封顶 `DISPLAY_CLOCK_CAP=4.0`），在无头路径来自 `WaitFrames` → 两条路径的 `display_ms` 不同源但都确定；微震幅度必须 `hash(tick, salt)`、上限 2 RT px、`减少动效` 归零，且**只改局部相机偏移副本**，不得写 `AppRuntime.camera`。
- **粒子数量上限与 RGB 越界**：`assets/art` 有 29 组 130 帧 fx，但 `palette_rgb` 只允许 64 色内索引；粒子若用独立 `[u8;3]` 颜色会在 artqa 闭合扫描里报错。上限 low 128/medium 512 要由 `quality` 实现，且粒子位置用 `hash(world_seed, cell, tick_bucket, salt)`（同 ART-28），不得用 `HashMap` 迭代序。
- **`world_hash` 契约不能靠「计划」保证**：`fix/life-names` 已证明姓名可做到不入 `state_hash`（金值零变化）；但 `fix/life-births` 的 `forage_period`/`enable_forage` 显式写进了 `LifeState::state_hash`（`hash_config`），`SimSession::new` 夹具改动使所有 `new` 路径 `state_hash` 变化（其 note 自承）。**这些是模拟侧分支的账**，但 I-11 若在同一批 wave 里推进，验收「特效开/关 `world_hash` 一致」必须与「life-births 合入后的新金值重录」分开记，不能混为一个数字。

### 2.6 「juice 掩盖玩法空洞」的结构性风险

- wave1 的 Q10 原话：「**不是画面不行，是无事可做**」「愿不愿意再玩 10 分钟：N」。如果 V0 的「第一分钟」被 C-04 开场动画 + C-15 主菜单背景 + C-10 一生故事包装成「像成品」，而神力施放仍不稳定、人口仍会死光、存档仍不可读，玩家会在第 2 分钟以更快的速度流失——**这是比「朴素但诚实」更差的结局**。
- 更隐蔽的是「特效驱动的假反馈」：若 `FxDirector` 在客户端松手瞬间先画「预测环」而回执迟迟不到（T8d 的 `submit_power` 是同步返回，但未来若走命令队列跨 tick），玩家会看到「环炸了、世界没变」——这正是 D40 禁止的「看起来发生了但其实没发生」。**边界**：预测环必须在回执到达前消失且不承诺结果；`Refused` 绝不出现粒子/微震，只红圈 + toast 原因 + （V1）`ui_refuse` 音效。
- 「减少动效」在 main 上是 **0 行实现**（grep `reduce_motion|reduced_motion|动效` 在 `crates/wb_app/src` 无结果）——探索所有「可关」承诺是纸面的。反方要求：任何微震/闪白/呼吸环落地时，必须同批引入一个 `MotionScale`（`Full/Soft/Off`）视图状态并单测 `Off` 下 `shake_offset == (0,0)`、无粒子、无脉动，否则 FHE-T19 走查必挂。

### 2.7 依赖与排期：Top 8 没写「等谁合入」

- **T8d 的基线与缺口**：`feat/v0-T8d-app-bridge` 的 merge-base 是 `4f5525d`（落后 main `01bda43` 的 T5+T6a 与 T2 两条集成合并）；T8d `git ls-tree` **不含** `crates/wb_sim/src/life/names.rs` 与 `content/names/person_names.ron`，其 `SimView`（`session/view_source.rs`）**没有 `resolve_name`** 实现（默认 trait 返回 `None`，`wb_api/src/view.rs:532-535`）——T8d 合入后 `app_shell.rs:1046` 的 `sess.view.resolve_name(ext.name_key)` 会得到 `None`，观察器 NAME 退回 `—`。`fix/life-names` 的 note 已写「与 T5/T8d 合并时 `SimView::new` 需同时带 `names` 与 `ext_entities` 两个参数」，这是合入期必解冲突。
- **T8d 的 `target` 仍出英文裸词**：`TargetRef::Person(p) => format!("PERSON #{}", p.raw())`、`TargetRef::Agent(a) => format!("AGENT #{}", a.raw())`、`other => format!("{other:?}")`（T8d `app_shell.rs:1051-1053`）——TARGET 非空但与 Q4「人话」要求仍有距离，需要 `NameResolver`/本地化。
- **C-06 依赖链**：`v0-T6b-powers`（`PowerRuntime` 进 session）→ `fix/content-balance-v0`（神力参数/火生命周期）→ `v0-T8d-app-bridge`（app 接 `SimSession`/回执 toast）→ 才谈「粒子+微震+编年史一行」；任一未合，C-06 都是空转。
- **C-10 依赖**：`person_timeline` 的数据来自 `SimChronicle.by_actor`，必须有 T4 的 `ChronicleBridge`（life/fauna/power/wx 进 `StoryState.log`）灌入；`fix/life-births` 的事件桥（Birth/Death）在 T4 合入后要删掉，由 T4 独占。**若 T4 未合，一生故事只有 bootstrap 的 23 条基础事件**。
- **C-01 依赖**：`feat/daynight-tint` 自身带的 `wb_sim::wx` 改动（`WeatherCounters.fire_extinguished`）改了 `wx::codec` 1 行，与 `fix/life-births`（`life`）、`v0-T6b-powers`（session）都有相邻冲突面；合并顺序应是 T6b → T8d → daynight → life-names → life-births（或由集成方统一解），不是各自直接合。

---

## 3. 逐条交锋（C-01…C-18 + 附条 C-19/C-20；采纳 / 修改后采纳 / 延后 V1 / 拒绝）

> 判定口径：**采纳** = 照探索原意做；**修改后采纳** = 方向对，但须按本辩论收窄口径/改挂靠/改实现源；**延后 V1** = 不在 V0；**拒绝** = 不做。每条给「正方最强一句 / 反方最强一句 / 裁判判定 + 落点与切法」。

### 3.1 候选逐条

| ID | 候选（简） | 正方最强一句 | 反方最强一句 | 裁判判定 | 收窄后口径 / 落点 / 切法 |
|---|---|---|---|---|---|
| **C-01** | 四时段色偏（CPU 后处理） | 一屏之中「时间→光」的直接证据，数据与色表都在 `wb_render::lighting`，截图立刻「像游戏」 | `feat/daynight-tint` 已实现且 **HUD 与画面反相**（T30 显示 03:00 白昼、T110 显示 11:00 夜），两套相位必打架 | **修改后采纳（V0 必做；以在飞为唯一实现）** | 以 `feat/daynight-tint` 为唯一实现合入（不新派 `grade_rt`/`ui::day_phase`）。合前必修：① `world_clock` 的 hour/minute 改由 `wb_render::display_phase(tick)` 派生（单一相位；`ui/mod.rs:109-121` 与 `:1129` 单测同步改），HUD 与光照不再两个钟；② `apply_scene_lighting` 改相位量化 LUT（1/48 或 1/24）或实测 ≤0.6 ms/帧@640×360，`apply_rain_overlay` 改 `hash(seed,tick)` 无 `sin`；③ 与 P0-1（窗口==截图）绑定验收；④ 保留「夜亮度 < 昼 0.65×、夜 B>R、晨/暮 R>B、双跑 fnv1a64 一致」截图断言；夜压暗下限夹紧防看不清。 |
| **C-02** | 点光与自发光（火/窗灯） | 夜晚火光让世界有温度，`PointLight::from_cells`/`select_lights` 已在 `lighting.rs:360/397` | V0 连昏暗夜景才刚上，点光每帧 0.5–1.0 ms 且易「脏」；`EMISSIVE_NIGHT_MIN_RATIO` 需要材质 mask | **延后 V1** | 同意探索。V0 只做：夜景色偏 + 火格由粒子（C-03）表现；V1 随 WGSL 单 pass 光照/点光数组做（`MAX_POINT_LIGHTS_LOW=8`）。 |
| **C-03** | 雨/火/烟/火星粒子 | 试玩 Q2/Q3「5 tick 内可见后果」与「不操作也在动」的肉眼证据；fx 资产 29 组 130 帧已在库 | 雨丝分支已做（但全屏 + 稀疏 + `sin` + 只 CPU 路径）；火系完全没做；粒子 220 万像素级别性能与色板闭合未验 | **修改后采纳（V0 收窄：雨区化 + 火系 4 类）** | ① 雨：合前修 `apply_rain_overlay` → 只画神力/天气雨区半径 6 格（与 `WeatherVisual` 半径/中心绑定）、`low` 档上限 128 条、密度按 `rain`、纯 `(seed,tick)`；② 火/烟/火星/白汽：新薄片 `wb_app/src/fx/particles.rs` 纯函数 `particle_frame(tick, display_ms, cam, &WeatherView, &fire_cells, seed)`，V0 只 5 类（`RainStreak`/`Splash`/`Flame`/`Smoke`/`Ember` + 浇灭火的 `Steam`），颜色只用 `palette_rgb` 索引，画在 `render_world_rt` 世界层（受 C-01 色偏影响），z 序在地形/装饰/实体之上、UI 之下；③ V0 **不做** 火区暗角/低频抖动；④ 验收：雨前/雨后 diff >0.5% 且落在雨区；点火前后火区 R 通道上升；双跑一致。 |
| **C-04** | 首帧 3 秒钩子（镜头落位+淡入） | FHE-T03「首帧 5 s 内 ≥1 名具名成人完成 ≥1 次可辨动作」；wave1 首帧灰噪点缺少「世界醒了」瞬间 | 若落点冷/动画拖慢/挡操作，反伤第一印象；`FocusSettlement` 已有，这是小薄片不是大工程 | **采纳（V0 必做，新薄片 S）** | 新薄片：`IntroAnim { t_ms: u16, kind: WorldAwake }` 放视图状态（`screens/` 或 `app_shell.rs`），0–0.4 s 暗→亮（对 world RT 亮度乘子）、0.2–1.4 s 镜头从 0.75× 偏上 24 px 落到最近一户（`FocusSettlement` 逻辑 + `PixelCamera` 取整插值，≥16 px/格）；**任意输入立即结束，期间模拟照常推进**；落点断言「3×3 格内 ≥1 名活人且非水」；`v0` 脚本在入场结束后 `WaitFrames` 截首帧（不新建 `fhe_first_frame` 脚本名）。依赖 `app-three` 真实美术合入。 |
| **C-05** | 加载进度条观感 | >1 s 要有反馈（S08）；`STEP 9/17 CLIMATE` 有真实步骤名是良底子，缺的是仪式感 | 1024 gen 仅 0.7–2.5 s，装饰过头反拖慢；8 张「创世小景」等于新美术资产 | **修改后采纳（V0 小）** | 只做：分段刻度（按 `params_step_ms` 权重）+ 中文人话阶段名（如「正在塑造气候…」）+ Esc 可取消 + 100% 闪金 120 ms 衔接 C-04；「创世小景」用 `atlas_ui` 现有图标/`PALETTE` 几何拼（不新画资产）；**进度必须绑定真实 `step_index/17`**；不拖慢完成判定；时间盒紧按砍单第 2 刀只留分段条 + 中文阶段名。 |
| **C-06** | 神力六件套（预览→回执→粒子→微震→toast→编年史一行） | 试玩 Q2 从 0 到 1 的唯一路径；预览圈、回执 toast、模板、`Fact::PowerUsed` 都已有零件 | 依赖 T6b+content-balance+T8d 三者合入；T8d 已有一份 toast 回执，另写 `FxDirector.on_receipt` 会两套 | **修改后采纳（V0 必做；挂 T8d/T6b，不另起回执路径）** | 以 T8d 的 `submit_power → Receipt → toast` 为**唯一回执路径**；新增 `FxDirector`（`wb_app/src/fx/mod.rs`，`VecDeque` 上限 256）只订阅 `Receipt`/`Fact`/`FrameDelta` 生成 ring/flash/float/shake 条目；六件套逐项：① 预览圈已有（`UiFrame::ring`），补非法红圈 `#ff3b30` + 人话原因（复用 T8d `refuse_label`/`reason.*`）；② 松手 ≤1 tick：冲击环（0.25 s）+ 回执 toast（T8d）；③ 粒子（C-03）+ 地面变化（模拟）；④ 微震/闪白（C-12）；⑤ 编年史一行由 `Fact::PowerUsed` → T4 `ChronicleBridge` → `SimChronicle` 产出（不另写）；⑥ 撤销 toast 已有（T8d `Receipt::Undone`）。**拒绝也必须有戏**：非法落点 0 粒子 0 微震，只红圈 + toast 原因 + `world_hash` 不变。V0 不做「预测环」（回执是同步的，无需客户端抢跑）。 |
| **C-07** | Toast 视觉升级（图标+语义色+滑入淡出） | 语义色 + 图标双编码，toast 不再是一行白字 | 顶部居中 `TOAST_Y0=30` 盖画面（wave1 画面里 `WORLD READY` 挡在正中）；滑入淡出又是表现时钟/基线抖动面 | **修改后采纳（V0 顺手，并入 C-18/C-06 薄片）** | V0 最小：**位置移出画面正中**（右下或顶部靠右，避开小地图/观察器矩形），加左侧 2 px 语义色条（成功=玉绿 `#6fc7aa`、拒绝=珊瑚 `#ff3b30`、事件=鎏金 `#ffe9b4`）+ 可选小图标；滑入 120 ms 淡出 0.2 s 只跑 `display_ms` 且 `MotionScale::Off` 关闭；同屏 3 条、30/60 tick、去重 50 tick **不变**；不拦点击（不加 `hit`）。时间盒紧可砍到只移位+色条。 |
| **C-08** | 人名 + 人话原因/目标 | 观察器 NAME/REASON/TARGET 三行 `—` 是 Q4 的失分点；`fix/life-names` 已给出确定性权威名且不入哈希 | 探索的 `default_name` 派生与 `life-names` 双轨；seed 3271 是英文文化 `hearth_en`，中文 UI 下出英文名；T8d 不接 `resolve_name` 会退回 `—` | **修改后采纳（V0 必做；以 `fix/life-names`+`p07-entity-ext` 为唯一实现）** | **否决 `default_name`**；合 `fix/life-names`（`Person.name`、`derive_name(seed,PersonId,sex)` 不入 `state_hash`/存档）并把 T8d `SimView`/`lives` 接上 `snapshot_names → resolve_name` 与 `human_ext_view_with_home`（`reason`/`target`）；**文化随 UI 语言**：`Lang::Zh → hearth_zh`、`Lang::En → hearth_en`（或至少在中文界面用 zh 名表，英文界面用 en 名表）——同一 seed 在中国/英文界面显示同一文化，不随语言变人；T8d TARGET 的 `PERSON #`/`AGENT #`/`{other:?}` 改成本地化名字/「某聚落」/「（x,y）」；`REASON_NONE`（`Move`/`Die`）显示「赶路」/「离世」或 `reason.none`「无特殊原因」；V0 不做「约 9 秒后到达」ETA（V1）。 |
| **C-09** | 编年史人话模板 + 开篇条目 | 39 条 `PERSON #39 DIED` 英文裸 ID 是 Q5 的失分点；模板引擎与 `SimChronicle` 已在 main | 探索要新写 `ui/chronicle_text.rs`，等于第三套模板；T4/T8d 没调用 `register_name`，模板会把名字落成 `人物#12` | **修改后采纳（V0 必做；不新写模板表）** | 合 T4（`ChronicleBridge`：life/fauna/power/wx/world → `StoryState.log` → `SimChronicle`）+ T8d（面板改读 `ChronicleView`）；**删** `panels/chronicle.rs::template_text`（现模板含 `PERSON #`）与旧断言；在 `ChronicleBridge`/`SimView` 组装时把 `snapshot_names` 灌进 `SimChronicle::register_name`（`chronicle.rs:344`，V0 关键一行）；`WorldCreated` 开篇条目已有（`ensure_world_created`）；死亡洪峰由 `fix/life-births`+T4 的多事件类型解决，C-09 不再做折叠/过滤（V1）；**英文界面显示中文模板**是已知限制（`chron.*` 67 条英文已在 `content/lang/en.ron`，模板 id↔key 映射做 V1）；V0 默认中文后编年史可读即达标。 |
| **C-10** | 观察器「一生故事」入口（轻版） | DF Legends 的 V0 入口：把「编号小人」变成「有经历的人」，`ChronicleView::person_timeline` 已有实现 | 个人事件在 V0 稀疏；探索的「徽章/因果/分享」是 V1；这是少数真正需要新写 UI 的薄片 | **修改后采纳（V0 轻版，新薄片 M）** | `inspector.rs` 底部加「他的一生」：最近 3 条 `person_timeline(id)`（只读 `ChronicleView`）；空态「平生尚无大事，正在河谷过活」；「查看全部」打开编年史并预置该人过滤；死者显示「享年 N 岁 · M 条生平」；**依赖 T4 合入**（未合时只显示空态、不崩）；V0 不做徽章/因果跳转/复制分享。 |
| **C-11** | 选中环 / 悬停提示条 | 「点一下那个人」的最直接反馈；FHE-T11 要 80 ms 提示条与「姓名 · 动作 · 原因」 | 悬停状态在 `app_shell.rs:665-687` 已有，但提示条内容依赖 C-08；呼吸脉动又要 `减少动效` | **修改后采纳（V0 小，新薄片 S，与 C-10 同批）** | `raster.rs:114 draw_ring` 复用：选中脚下一圈 1 px 鎏金 `#ffe9b4` + 4 角刻度（**不做呼吸脉动**）；悬停 80 ms 提示条「石禾 · 赶路 · 去摘浆果」（姓名/动作/原因由 `EntityExtView` + `resolve_name` 投影）；提示条不拦命中；跟随（F）环变青；文案进 i18n。 |
| **C-12** | 微震 / 闪白 / 命中停顿 | 神力「有分量」的最便宜手段；Vlambeer/樱井的「短、定向、可关」 | 震屏超 2 RT px 会晕；`display_ms` 截在震动帧会让基线假红；main 上 `减少动效` 是 0 行 | **修改后采纳（V0 必做，随 C-06；新薄片 S）** | `wb_app/src/fx/shake.rs`：`shake_offset(tick, display_ms, kind) -> (i32,i32)`，`hash(tick,salt)` 方向，幅度 0.25 s 指数衰减（12–18 帧），重神力（点燃/闪电/地震/陨石）≤2 RT px、轻神力（降雨/治愈/投放）0–1 RT px，**硬上限 2 RT px**，`MotionScale::Off` 恒 `(0,0)`；只加在 `render_world_rt` 入参相机的局部整数偏移副本，不改 `AppRuntime.camera`；闪白仅闪电/爆炸：≤100 ms、≤20% 白、≤3 Hz、`Off` 关闭；**hit-stop 延后 V1**（冻结表现时钟会与逻辑 tick/截图脚本产生错位，收益低）；`v0` 脚本在 `FxDirector.idle`（无活跃震动）帧捕获或用 `WaitFrames` 跳过；同批落地 `MotionScale { Full, Soft, Off }` 视图状态（`FxDirector`/`IntroAnim`/toast 位置动画共用）。 |
| **C-13** | 顶栏数字微动效 / 浮字 | 投放后「POP 48→49」滚动 + 落点「+1 石禾」让操作有回声 | 125 ms 节流协调 + 数字滚动是纯装饰；V0 有更缺的东西 | **延后 V1**（仅「+1」浮字可并入 C-06 的 float 通道） | V0 最多在 `FxDirector` 里保留 `FloatText` 通道给神力（如「-2 火」）；顶栏滚动/建筑闪金 V1。 |
| **C-14** | 环境粒子（炊烟 / 水面波光 / 萤火 / 落叶 / 飞鸟） | 静止 60 s 也有东西在动（Q3），补「运动像素密度」（WorldBox 观感拆解） | 全做五类超预算；「依 biome 生成」要读 `WorldView`，未知区/色板闭合要守 | **修改后采纳（V0 只做 2 类：炊烟 + 波光；并入 C-03 薄片）** | `fx/ambient.rs` 纯函数 `ambient_particles(tick, cam, view) -> SmallVec`：火种聚落/房屋上方 1 缕细烟（`PALETTE` 灰白 2 色，≤16 缕）、水面每 1–2 s 一个白波光（≤32 点）；位置 `hash(world_seed, cell, tick_bucket, salt)`；只读 `biome`/`settlement_summary`；≤64 粒子 <0.05 ms；萤火/落叶/飞鸟 V1。 |
| **C-15** | 主菜单「活的背景」 | 主菜单是「文字海报」（wave1：主菜单 6.5，但「没有世界/活物/光」）；一层真实世界画面就把「A LIVING WORLD SIMULATION」兑现了 | 新画 640×360 场景图是资产工作量；动效又是基线抖动面 | **修改后采纳（V0 轻量）** | 背景图用**本项目自产**真实渲染截图（`tests/screenshots/v0/03_world_near_day.png` 裁 640×360 或世界生成缩略图），标题压上方 + 按钮半透明底；动效可选（每 4 s 平移 1 px / 火光 2 帧）且 `MotionScale::Off` 关闭；时间盒紧按探索砍单第一刀退化为**纯静态真实世界图**。ART-20 严禁商业素材。 |
| **C-16** | 「刚发生了什么」事件卡 / 故事推送 | RimWorld Learning helper / I-05 B-lite 的只读入口，让「事情发生」被看见 | 依赖完整事件生产者与 `story_cards`（V0 可空）；同屏卡片会打扰 | **延后 V1** | 同意探索：V1 随 I-05 B-lite 与 `ChronicleView::story_cards`（V0 可返回空）一起做；V0 用 toast（高优先级 60 tick）+ 编年史承担。 |
| **C-17** | 「世界醒了」开场标题 + 3 句引导 | 世界名「初火界」让首屏有归属感（`content/onboarding.ron:30` 已定名），提示条把「下一步做什么」压成一句 | 12 步教学是 V1；提示条文案双语 + 不能挡操作 | **修改后采纳（V0 顺手，并入 C-04 薄片）** | 世界名改用 `初火界`（或 LocBundle 的本地化名）而非 `WORLD {seed}`；居中「初火界 · 第 1 年 春」淡入 0.3 s/停 1.6 s/淡出 0.3 s；左下提示条 1 句「拖动看看四周 · 滚轮缩放 · 点一下那个人」3 s 后切「试试底栏的「神力」→「降雨」」；文案进 `ui/i18n.rs` 双语（缺则补，`ui.onboarding.*` 可复用）；不做 12 步教程。 |
| **C-18** | 神力面板「去开发态」+ 图标化 | `CAST: V0-07 PENDING` 是 wave1「最想关掉的一秒」；`art_icon_power_*` 50 帧已在 `atlas.json` | T8d 走 LocBundle 后 `content/lang` **没有 `pwr.*` 键**（0 条）→ `pwr.subtitle/pwr.hint` 仍回退到静态表出 PENDING；静态表 19 行 PENDING | **修改后采纳（V0 必做，hygiene，挂 T8d/C-06 同批）** | ① 在 `content/lang/{zh_cn,en}.ron` 补 `pwr.title/subtitle/hint/close/none` 与 `tip.place.*` 键（或直接改 `ui/i18n.rs` 静态表双语），清掉全部 19 行 PENDING；② 神力面板按钮用 `art_icon_power_*`（rain/fire/lightning/quake/tsunami/volcano/heal/harm/fund/mediate/undo 11 个同名；`spawn_person` 回退首字或 `art_icon_person` 核对后使用）+ 类别色条 + 悬停 80 ms 工具提示（用 `power.*.desc`）；未实装神力置灰并写「尚未开放」；③ **裸 token 可读化**（并入 Q1）：`V0.1 FIRST SCREEN`、`FHE DEFAULT TEMPERATE LAND`、`ACH --`、`DET TILES DETERMINISTIC`、`HH #1`、`SET #1`、`ENT`/`DC` 在中文 UI 下改人话或折叠到调试层（`F3`）；④ V0 不做冷却环动画（V1）。 |
| **C-19**（附） | 水面 2–4 帧动画 + 树风摆 | 让静态世界「呼吸」的 V1 级画面目标 | V0 色板/帧表封闭，动画帧已存在但绑定在 wb_app 未消费 | **延后 V1** | 同意探索：随 V1 WGSL/精灵动画绑定做（ART-08/28、`FLAG_SWAY`）。 |
| **C-20**（附） | 音效接线（≥6 SFX，`--audio-null` 一致） | 听觉反馈是 juice 的一半（S01/S06） | V0 砍单第 2 刀已定音频 null；I-05 需完整音频后端与许可 | **延后 V1** | 同意探索：V1-P10（≥4 曲 + ≥40 SFX）；V0 保持 `NullAudioBackend` 与 `--audio-null` JSONL；C-06 的回执在 V0 只有视觉/toast 通道。 |

### 3.2 对决策请求 DR-1…DR-4 的明确答复

| DR | 探索提问 | 正方立场 | 反方立场 | **裁判答复（建议主进程采纳）** |
|---|---|---|---|---|
| **DR-1** | 是否接受「V0 的 juice 全部在 `wb_app/src/fx/` 纯 CPU 表现层、零模拟改动、不进存档」？ | 接受；纯表现层是低风险可回滚的关键 | 接受 juice 边界，但「零模拟改动」作为全局口号不成立（V0-P05 的 wx 灭火、P07 的 `Person.name`、P08 的 power phase 都在模拟侧） | **接受，改写措辞**：**juice 元素（色偏后处理、粒子、微震/闪白、选中环/提示条、一生故事、开场动画、加载页/主菜单观感、toast 视觉）零模拟改动、只读消费、不进存档/`world_hash`**；V0-P05/P07/P08 的功能性模拟侧改动归各自分支（`feat/daynight-tint`、`fix/life-names`、`feat/v0-T6b-powers`、`fix/content-balance-v0`），须过确定性 L1；`wb_app` 不新增 crate；`wb_render` 不反向依赖。 |
| **DR-2** | C-08 人名走「表现层确定性派生 `default_name(seed,id)`」还是立即在 `wb_sim::life::Person` 加权威 `name`？ | 派生名先落地、零模拟改动 | `fix/life-names` 已在 `Person.name` 落了权威派生（不入 `state_hash`/存档，金值零变化，10 单测）——再写派生名就是双轨 | **不采纳探索的派生方案；采纳 `fix/life-names` 权威名**（`derive_name(seed, PersonId, sex)` 纯函数、用 `content/names/person_names.ron`、不入哈希/存档）。**V0 附加**：命名文化跟 UI 语言走（`Zh→hearth_zh`、`En→hearth_en`），因为 seed 3271 默认落 `hearth_en` 会出 `Kaeloth Crawford` 这类英文名，与「中文可读」冲突；T8d 的 `SimView::resolve_name` 必须接 `snapshot_names`。V0 不再有「表现层 `default_name`」。 |
| **DR-3** | 默认开局时刻是否定为白昼 `08:00–10:00`（`Y1 SPRING D1 08:00`），使首屏最亮并在 20–30 s 内自然走到黄昏/夜晚？ | 是；首屏最亮眼 | 是，但必须**单一相位**：分支 offset 0.30 与 `world_clock` 无偏移打架，已实测反相 | **是，但实现为「一个相位、两只钟都从它派生」**：唯一相位 = `wb_render::display_phase(tick) = (tick % 240)/240 + 0.30`（保留 daynight 分支已有 7 张截图与单测；tick 0 → 相位 0.30 = **07:12**，在 08:00–10:00 附近；若主进程偏好整点可把 `DISPLAY_PHASE_OFFSET` 改 `1/3` → 08:00，但只能改这一处）；`ui::world_clock` 的 `hour/minute` 改由 `display_phase` 派生（`hour = floor(phase*24)`、`minute = floor(frac(phase*24)*60)`），`world_clock(0)` 单测同步改为 `07:12`；`v0` 基线 tick 按相位重选：昼 `tick 30`（10:12）、暮 `tick 78`（15:00）、夜 `tick 110`（18:12）、晨 `tick 170`（00:12）；`shots-baseline-v0` 的 `V0_DAY_TICK=120`/`tick 230` 必须重标。 |
| **DR-4** | 是否把 `compose_frame` 抽为窗口/无头共用函数列为 V0-10/V0-14 必查项？ | 是；共用合成保证截图=画面 | 不止「抽函数」：main 的 `bevy_view` 是 `Sprite` 自绘、**不走 `render_world_rt`**；分支自承 Bevy 无雨丝 pass——不解决窗口渲染，juice 只在 headless 存在 | **采纳并升级为 V0 前置 P0**：① 抽出 `wb_app::raster::compose_frame(&AppRuntime, ...) -> FrameImage`（世界 RT → `FxDirector` 粒子/色偏 → UI 合成 → 放大 → 编码），`headless.rs`、`tour` 与窗口共用；② `bevy_view` 窗口路径在 V0 内改为「显示 `compose_frame` 结果（单个全屏纹理，最近邻放大）」，或至少在 Bevy 侧实现同一 `FrameFx`（tint + 粒子）；③ 验收：同一 seed/tick，窗口截图与 headless 截图的 `fnv1a64` 一致或 MAD ≤2/255、差异像素 ≤0.5%；④ 列为 `verify_v0_lite` 与 `v0-T8d`/`v0-app-three` 合并的必查项。 |

---

## 4. 裁判结论建议

### 4.1 裁决建议

**`adopted_partial`（部分采纳）**：
- **采纳方向**：第一分钟魔法 = 只读表现层的 Juice（即时反馈、人话可读、活感），驱动 V0-P05/P07/P08/P09 与 FHE-T03/05/07/08/11/12；DR-1 采纳（改写措辞）、DR-2 改采 `fix/life-names` 权威名、DR-3 采纳但单一相位（`display_phase` 唯一）、DR-4 采纳并升级为 P0 前置。
- **V0 收窄为 8 条**（§4.3）：3 条对在飞分支的「合前修正」、2 条「挂靠组装」、3 条「新薄片」；不再按探索 Top 8 原单新派 8 个任务。
- **V1 承接**：C-02、C-16、C-19、C-20、C-13、hit-stop、完整生平/因果跳转/分享、英文编年史、季节三层色偏、其余 11 种天气视觉、完整 ONB-01…12、WGSL 单 pass 光照。
- **明确拒绝**：§4.5 的 R-1…R-12。

### 4.2 关键边界条件（6 条，写进裁决文本）

1. **先可玩、后魔法（顺序不可反）**：I-11 的任何 V0 项都**不得抢在** `fix/life-births`、`feat/v0-T6b-powers`、`fix/content-balance-v0`、`feat/v0-T8d-app-bridge`、`fix/life-names`、`feat/v0-app-three` 的合入/接线之前作为「新派」发出；I-11 的 V0 工作以「挂靠 + 合前修正 + 新薄片」三种形态进入合并列车。**juice 不得替代 P0 可玩缺口，不得为了让截图好看而写假事件/假粒子**（粒子必须来自真实火格/雨区/聚落；编年史行必须来自真实 `Fact`）。
2. **窗口 == 截图（P0 前置）**：`compose_frame` 为唯一帧合成路径（`headless.rs`/`tour`/`bevy_view` 共用）；`bevy_view` 窗口在 V0 内显示 `compose_frame` 结果（全屏纹理）或实现同一 `FrameFx`；窗口与 headless 同 seed/tick 截图一致（`fnv1a64` 或 MAD ≤2/255、差异像素 ≤0.5%）。**未达成前，任何「只在 headless 可见」的特效不得计入 V0 验收。**
3. **单一相位、单一名字、单一模板、单一截图脚本（D46 精神）**：
   - 相位唯一：`wb_render::display_phase(tick)`；`ui::world_clock` 由它派生；`daynight::phase_for_tick` 只是薄封装；全仓不得有第二个 `tick % 240` 的 hour 计算（除单测旧值同步改）。
   - 名字唯一：`wb_sim::life::names` 的 `Person.name`（文化随 UI 语言）；`wb_app` 不写 `default_name`；`SimView::resolve_name` 由 `snapshot_names` 填充。
   - 模板唯一：`wb_sim::chronicle::templates` + `SimChronicle` + `ChronicleView`；删 `panels/chronicle.rs::template_text` 遗留与旧断言；`ChronicleBridge`/`SimView` 必须调用 `SimChronicle::register_name`。
   - 截图唯一：`--screenshot-script v0`（`feat/shots-baseline-v0`，10 张规范基线，含 03 昼/04 夜）为唯一入仓基线；`daynight` 脚本仅作 V0-P05 诊断；不新建 `fhe_first_frame` 脚本名。
4. **确定性红线（不可谈判）**：juice 随机性一律 `hash(seed, id, index, salt)`（同 ART-14 C 类/ART-28）；输入只读 `WorldView`/`EntityExtView`/`Receipt`/`Fact`/`ChronicleView`/`tick`/`display_ms`；不读墙钟/线程 RNG/`HashMap` 迭代序；`world_hash` 在「特效开/关 × MotionScale Full/Soft/Off × 音效 on/off」下逐字节一致；微震只加相机局部整数偏移副本、≤2 RT px、`Off` 恒 `(0,0)`；`IntroAnim` 不暂停模拟、任意输入立即结束。**同批必须有 `MotionScale { Full, Soft, Off }` 视图状态与单测**（当前 main 0 行实现，FHE-T19 走查前必落）。
5. **性能边界（实测为准）**：不占模拟单步 P95 ≤4 ms@1024² 预算；CPU 后处理（色偏/粒子/雨丝）总增量目标 `≤1.0 ms/帧@640×360`（`[待实测]`），`apply_scene_lighting` 走 LUT 或实测 ≤0.6 ms，`apply_rain_overlay` 去全屏 `sin` 且只画雨区；`quality` 降级阶梯（点光→粒子减半→4 档离散色偏）只降视觉不改模拟；合并后 `metrics.json` 帧时间写入 Wave Facts，超预算按 P1 处理。
6. **观感验收分两层**：机械层（进 `verify_v0` 阶段 E/单测：像素不等式 + 双跑哈希 + 无 PENDING/裸 key 断言）；主观层（独立美术审校/走查：只作加分与重访信号，不进 M9 硬门）。凡无机械判据的主观项（背景图、创世小景、世界名淡出）时间盒紧可砍（砍单顺序见 §4.6）。

### 4.3 V0 必做清单（8 条；含「在飞挂靠」标注，避免重复派发）

| # | 条目 | 形态 | 挂靠 / 落点 | 做什么（最小） | 不做什么 | 来源候选 |
|---:|---|---|---|---|---|---|
| **V0-1** | **四时段色偏合前修正 + 单一相位** | 合前修正（在飞） | `game-worktrees/daynight-tint`（`feat/daynight-tint`）；`wb_render/src/lighting.rs`、`wb_app/src/{daynight.rs,raster.rs,ui/mod.rs,app_shell.rs,scene.rs}` | 修 HUD↔光照反相（`world_clock` 由 `display_phase` 派生，单测同步）；`apply_scene_lighting` 改 LUT/实测 ≤0.6 ms；`apply_rain_overlay` 去 `sin`、只画雨区；`v0` 基线 tick 按新相位重选；验收：4 张时段图 + 双跑 `fnv1a64` 一致 + 「夜 < 昼 0.65×、夜 B>R、晨/暮 R>B」 | 不新派 `grade_rt`/`ui::day_phase`；不做点光/自发光/季节三层 | C-01 |
| **V0-2** | **神力回执「六件套」+ 微震/闪白** | 挂靠组装 + 新薄片 | `feat/v0-T6b-powers` + `fix/content-balance-v0` + `feat/v0-T8d-app-bridge`（回执 toast 已有）；新 `wb_app/src/fx/{mod.rs,shake.rs}` | 以 T8d `submit_power→Receipt→toast` 为唯一回执路径；`FxDirector` 订 `Receipt`/`Fact` 生成冲击环/微震/闪白/浮字；非法落点红圈 `#ff3b30` + 人话原因（0 粒子 0 微震）；编年史一行由 T4 产出；`MotionScale` 同批；验收：松手后 ≤1 tick 回执 + 粒子/微震可见 + 编年史新增含「雨/火」的条目 + 非法 `world_hash` 不变 | 不做预测环；不做 hit-stop（V1）；不做音效；不做微震>2 RT px | C-06、C-12（+C-13 的浮字通道） |
| **V0-3** | **人名 + 人话原因/目标 + 观察器「一生故事」轻版 + 选中/悬停** | 合前修正（在飞）+ 新薄片（小而完整） | `fix/life-names` + `p07-entity-ext` 合入 `feat/v0-T8d-app-bridge`（接 `resolve_name`、`human_ext_view_with_home`）；新 `panels/inspector.rs` 小节 + `fx/overlay.rs`（或 `raster.rs` 环） | 名字文化随 UI 语言；TARGET 本地化（去 `PERSON #`/`{other:?}`）；`REASON_NONE` 显示人话；观察器底部「他的一生」最近 3 条 `person_timeline` + 空态 + 「查看全部」；选中环 `draw_ring` + 悬停 80 ms 提示条「姓名·动作·原因」；验收：NAME/REASON/TARGET 无 `—`（Mov 迁居有 `Settlement` 目标）、一生故事 ≥1 条或空态、双跑同名、`world_hash` 不变 | 否决 `default_name`；不做徽章/因果跳转/ETA/分享；不做脉动呼吸 | C-08、C-10、C-11 |
| **V0-4** | **编年史人话模板接线 + 删遗留英文模板** | 挂靠组装（在飞） | `feat/v0-T4-chronicle-producers` + `feat/v0-T8d-app-bridge`；`wb_sim/src/session/chronicle_bridge.rs`、`wb_app/src/panels/chronicle.rs` | 合 T4+T8d；把 `snapshot_names` 灌进 `SimChronicle::register_name`（关键一行）；删 `template_text` 旧模板与 `PERSON #` 断言；验收：`v0` 基线 09 号图无 `PERSON #`/裸 key、有 `WorldCreated` 开篇 + 名字/地点、点条目可定位；600 tick 内非空 | 不新写 `ui/chronicle_text.rs`；英文界面 `chron.*` 切换列 V1；不做折叠/过滤（V1） | C-09 |
| **V0-5** | **雨区化 + 火/烟/火星/白汽粒子（+ 炊烟/波光）** | 新薄片（小） | 新 `wb_app/src/fx/particles.rs`（+ `ambient.rs` 合并其中）；雨丝部分改 `feat/daynight-tint` 的 `apply_rain_overlay` | 5 类粒子纯函数（`(tick, display_ms, cam, WeatherView, fire_cells, seed)`）；颜色只用 `palette_rgb` 索引；画在世界层（受色偏影响）；炊烟自聚落/房屋 ≤16 缕、波光 ≤32 点；验收：雨前/后 diff >0.5% 且全在雨区；点火前后火区 R 上升；静止 60 s 有运动像素；双跑一致 | 不做火区暗角/低频抖动；不做萤火/落叶/飞鸟（V1）；不做粒子对象池以外的新依赖 | C-03、C-14（V0 两类） |
| **V0-6** | **去开发态 + 神力面板图标化 + toast 移位/语义色（+ 裸 token 可读化）** | 合前修正（在飞）+ 新薄片（S） | `feat/v0-T8d-app-bridge` 的 `I18n`/`LocBundle` + `content/lang/{zh_cn,en}.ron`（补 `pwr.*`/`tip.place.*`）；`panels/power_picker.rs`、`hud/toast.rs`、`ui/i18n.rs`、`screens/mod.rs` | 清 19 行 PENDING（静态表 + lang 双补）；神力按钮用 `art_icon_power_*` + 类别色条 + 悬停 `power.*.desc`；未实装置灰写「尚未开放」；toast 从顶部居中移到不挡画面处 + 左色条 + 图标（滑入可选）；裸 token（`V0.1 FIRST SCREEN`/`FHE DEFAULT`/`ACH --`/`DET TILES`/`HH #`/`SET #`）中文 UI 下可读化或收进 `F3` 调试层；验收：`grep -c PENDING` 截图/文案断言为 0；12 神力按钮均有图标或色块；toast 不挡小地图/面板 | 不做冷却环动画；不做 toast 图标新画（缺则用现有 `ui_icon_*`/`art_icon_power_*`）；不改队列语义/同屏 3 | C-18、C-07 |
| **V0-7** | **首帧 3 秒钩子 + 「世界醒了」标题/三句引导 + 加载页 + 主菜单静态真实背景** | 新薄片（S–M，四小件一包） | `wb_app/src/screens/mod.rs`（`MainMenuScreen:75`/`LoadingScreen:289`/`WorldHudScreen:355`）、`app_shell.rs`（`IntroAnim`/世界名）、`tour.rs` | ① 进世界 0–0.4 s 暗→亮 + 1.2 s 镜头落到最近一户（`FocusSettlement` 插值、可被任意输入跳过、模拟照常）；② 居中「初火界 · 第 1 年 春」淡入淡出 + 左下 1 句提示条（3 s 换一句）；世界名用 `初火界`（LocBundle）而非 `WORLD {seed}`；③ 加载页分段刻度 + 中文人话阶段名（绑定 `step_index/17`）+ Esc；④ 主菜单背景 = 自产真实世界截图 640×360（先静态），动效可选；验收：首帧（入场后）≥2 名可见小人 + 标题不再 `WORLD READY` 居中遮挡；加载页 2 帧不同阶段名；`01_main_menu.png` 非纯文字海报 | 不做创世小景新美术（用现有图标/几何，时间紧按砍单第 2 刀砍）；不做主菜单动效（可选）；不做 12 步教学；不新建 `fhe_first_frame` 脚本名 | C-04、C-17、C-05、C-15 |
| **V0-8** | **`compose_frame` 同源 + 窗口==截图 + `MotionScale` 基础设施** | 前置 P0 + 工具薄片 | `wb_app/src/raster.rs`（抽 `compose_frame`）、`headless.rs:44`、`bevy_view` 窗口 `main.rs`、`ui/mod.rs`（`MotionScale`/`ReduceMotion` 开关） | 抽 `compose_frame(&AppRuntime, ...)` 供 headless/tour/窗口共用；`bevy_view` 窗口显示 CPU 合成结果（单纹理全屏、最近邻）；`MotionScale { Full, Soft, Off }` 视图状态（`L` 键或设置项切换，持久化不进存档段）；验收：同 seed/tick 窗口截图与 headless 截图 `fnv1a64` 一致（或 MAD ≤2/255、差异像素 ≤0.5%）；`Off` 下 `shake_offset==(0,0)`、无粒子/无淡入；`cargo test -p wb_app` 默认 feature 可测 | 不引入 `bevy_light_2d`/新依赖；不把 `MotionScale` 写进模拟/`world_hash` | DR-4、C-12 的基础、FHE-T19 |

> **为什么 V0-8 放最后编号但最先落地**：它是 V0-1…V0-7 的验收前提（没有同源合成，「窗口==截图」无从验证；没有 `MotionScale`，「可关」是空话）。建议合并顺序：先合 `v0-T6b-powers` → `fix/content-balance-v0` → `v0-T8d-app-bridge`（含 `fix/life-names`/`p07-entity-ext` 的合入冲突解决）→ `v0-T4-chronicle-producers` → `feat/daynight-tint`（带 V0-1 修正）→ `feat/v0-app-three` → `feat/shots-baseline-v0`（重标 tick）→ `cjk-font-render`+`fix/life-births`；I-11 的薄片（V0-8/V0-2 的 fx/V0-3 的一生故事与选中环/V0-5 粒子/V0-7 首帧/加载/主菜单）在合并列车上以「小 PR」挂靠推进。

### 4.4 V1 清单（M10 前后；V0/M9 关闭后，D48）

| ID | 条目 | 理由 / 门槛 |
|---|---|---|
| C-02 | 点光与自发光（火光/窗灯/闪电照明；`PointLight::from_cells`/`select_lights`、`EMISSIVE_NIGHT_MIN_RATIO=1.8`） | 需 WGSL/单 pass 光照（V1-P09）；CPU 版作为 `quality=low` 回退 |
| C-16 | 事件卡/故事推送（只读 `ChronicleView::story_cards`，I-05 B-lite 入口） | 需完整事件生产者与故事卡；同屏 1 张、不拦点击 |
| C-19 | 水面 2–4 帧动画 + 树风摆（`FLAG_SWAY`） | ART-08/28；精灵动画绑定 |
| C-20 | 音效接线（UI 点击/神力/火/雨/出生/死亡 ≥6 SFX；`--audio-null` 一致） | V1-P10（≥4 曲+≥40 SFX）；Kira 后端 |
| C-12b | hit-stop（表现时钟 60–90 ms 冻结） | 需 `display_ms` 与逻辑 tick 在暂停文案/截图脚本上的一致性设计 |
| C-13 | 顶栏数字滚动 / 建筑完工闪金 | 125 ms 节流插值协调 |
| C-14b | 萤火 / 落叶 / 飞鸟 | 运动像素密度；按 biome 生成 |
| — | 完整「一生故事」时间线 + 因果跳转（`caused_by`）+ 人物卡分享 + 死者「享年/关键词」 | V1-P06/PLY-08 |
| — | 英文编年史（`chron.*` 67 条 key 与 `TemplateDef.key` 的 id↔key 映射切换）、其余 11 种天气视觉（雪/雾/雷暴/风/沙尘）、季节三层色偏（`SeasonTint` 接 `grade_rt`） | ART-11/12；D-V1-06 双语 |
| — | 完整 ONB-01…12 教学与事件驱动 Learning helper（FHE-T13）、ONB-09/10/11/12 无障碍全套 | FHE-T13；V1 |
| — | WGSL 单 pass 光照替换 CPU 后处理（`LIGHTING_SHADER`/`WEATHER_SHADER` → `bevy_view`） | V1-P09；CPU 合成保留为 low 档/无头基线 |
| — | toast 冷却环/图标全套、神力面板冷却环动画、创世小景手绘插画 | UI-SCR-05 打磨 |

### 4.5 拒绝清单（WON'T）

| 项 | 为什么拒绝 |
|---|---|
| R-1 为「第一分钟」写固定开场剧本（10 秒后才开模拟/脚本化演出） | 违反 D40 单一真相；`IntroAnim` 期间模拟照常推进、可被打断 |
| R-2 震屏 >2 RT px、持续随机抖动、全屏色差/CRT/扫描线/镜头失真 | 晕动、破坏像素完美（ART-26）、FHE-T19 可关要求；S03 反方来源 |
| R-3 全屏高斯 Bloom / 体积雾 / 景深（V0/V1） | 与像素风一致性成本高、性能紧（ART-27 仅 high 档允许 ≤1 pass） |
| R-4 为「好看」给所有颜色加渐变/抗锯齿（非最近邻） | 违反 ART-26 像素完美采样与 64 色板闭合 |
| R-5 中英双语之外再扩语言，或为特效文案新造未本地化文本 | D48 只承诺 zh-CN/en；新文案必须进 `i18n.rs`/`content/lang` 双语表 |
| R-6 用商业游戏截图/GIF 做菜单背景或参考贴图 | ART-20 严禁 |
| R-7 让表现层（粒子/色偏/震屏/预测环承诺结果）写模拟状态或影响 `world_hash`；客户端「预测环」承诺结果 | 违反 D38/D40/确定性；所有 juice 只能是 `Fact`/`Receipt` 的投影；回执是同步的，V0 不做预测环 |
| R-8 V0 接 `bevy_light_2d`/新渲染依赖 | D49 默认 feature 为空；新依赖走 `[CONTRACT-CHANGE]` 与依赖授予表 |
| **R-9** 在 `wb_app` 写 `default_name(seed,id)` 表现层派生名 | 与 `fix/life-names` 的 `Person.name` 双轨；V1 必换名；违反 D46 单一真源 |
| **R-10** 用 juice 掩盖 P0 可玩缺口 / juice 抢跑在飞合入前按新单派发 / 写假事件假粒子让截图好看 | wave1 3.0/10 实测「不是画面不行，是无事可做」；§6.4「≤4/10 停新功能」；D40 |
| **R-11** 新增 `fhe_first_frame`/第二套截图脚本名或把 `daynight` 脚本产物当基线 | 截图唯一入口 `--screenshot-script v0`；多套脚本 = `verify_v0` 阶段 E 假红/漏检 |
| **R-12** 在 V0 常态路径保留 f32 逐像素 `exp` 光照 / 全屏 `sin` 雨丝不做量化 | 性能未量、与 60 FPS/UI ≤1 ms 叠加风险；须 LUT/整型或实测 ≤0.6 ms（§4.2 条 5） |

### 4.6 砍单与止损（时间盒紧时按序砍，从尾部砍）

1. 砍 V0-7 的主菜单背景动效（留静态真实世界图）→ 保留 `01_main_menu.png` 非纯文字即可；
2. 砍 V0-7 的加载页「创世小景」（只留分段刻度 + 中文阶段名 + Esc）；
3. 砍 V0-5 的炊烟/波光（保留雨区化 + 火/烟/火星/白汽）；
4. 砍 V0-6 的 toast 滑入/图标（只留移位 + 语义色条）；
5. 砍 V0-3 的一生故事「查看全部」过滤跳转（只留最近 3 条 + 空态）；
6. 砍 V0-7 的「三句引导」第二句（只留第一句提示条）；
**永不砍**：V0-8（窗口==截图/`MotionScale`）、V0-1 的 HUD↔相位一致、V0-2 的「非法落点 0 粒子 0 微震 + 原因」、V0-3 的「NAME 非 `—` 且不双轨」、V0-4 的「无 `PERSON #`/裸 key」、确定性双跑与 `world_hash` 一致。

- **重访信号（任一触发主进程复核）**：① wave 试玩 Q4/Q5 仍为 partial/no（说明呈现欠账不是主因）；② 任一截图基线出现整屏平移（震动/入场未等 `idle`）；③ `apply_scene_lighting`/粒子合入后 `metrics.json` 帧时间 >16.6 ms 或 `longrun` p99 再恶化；④ 出现第二套相位/名字/模板/截图脚本；⑤ `bevy_view` 窗口与 headless 截图不一致；⑥ T8d/T4 合入后观察器 NAME 或编年史名字退回 `—`/`人物#`；⑦ 任何把 `MotionScale`/特效状态写进 `world_hash`/存档的提案；⑧ 美术审校把「像游戏」当硬门否决可机械验证的 V0 项。
- **止损**：若合并列车在 M9 前 1 个 wave 仍无法合入 T6b/T8d/T4/daynight，I-11 的 V0-2/V0-4/V0-3 的一生动线全部停止新写代码，只保留 V0-8/V0-1（窗口==截图与相位一致）两项作为「不拖后腿」的基础修正；其余顺延 V0b/V1。

---

## 5. 与既有决议/契约的冲突核查

| 已有决议/约束 | 关键口径 | 本辩论建议如何遵守 | 冲突？ |
|---|---|---|---|
| D38（分层/接口） | 模块边界、内容与表现解耦、方便替换 | juice 只落 `wb_app`（L4）+ 只读消费 `wb_render`（L1）；`wb_render` 不反向依赖；`fx/` 纯函数可 mock（`NullFx`） | 不冲突（正向） |
| D40（可玩性铁律） | 真可玩、无 demo 拼接、单一真相 | 拒绝固定剧本/预测环承诺；所有效果由真实 `Fact`/`Receipt`/`ChronicleView` 驱动；验收含窗口==截图 | 不冲突（正向） |
| D42/D43（敏捷可玩/V0 冻结） | MVP 优先、V0 前冻结非 V0 新派 | V0 只做 8 条（3 合前修正 + 2 挂靠 + 3 薄片）；V1 项不派 | 不冲突（需主进程确认挂靠） |
| D44（依赖白名单） | `wb_app`→下层只读；`wb_render` 不依赖 `wb_sim`；不移除白名单 | 不新增 crate/依赖边；不引入 `bevy_light_2d` | 不冲突 |
| D46（单一真源） | UI 图标/字体唯一权威 | 神力图标用 `art_icon_power_*`（`assets/art` 50 帧）；无新增图标集；相位/名字/模板/截图脚本各唯一 | 不冲突（需落实「唯一」边界） |
| D48（V1 范围） | V1 在 V0/M9 关闭后；V1-P10 音频 ≥4 曲+≥40 SFX | V1 清单全在 V0/M9 之后；C-20 对齐 V1-P10 | 不冲突 |
| D49（bevy 默认关） | `wb_app` default=[]；bevy 仅 `bevy_view` | V0-8 的 `compose_frame`/`MotionScale` 在默认 feature 可测；窗口纹理显示只在 `bevy_view` 分支 | 不冲突（V0-8 须两 feature 都过） |
| D26/质量红线 | 确定性 L1、性能实测、独立审校 | §4.2 条 4/5 + 双层验收；juice 合入跑确定性快测与截图脚本 | 不冲突（须实测补数） |
| 确定性（NFR-20/ART-14 C 类/ART-28） | 禁墙钟/线程 RNG；`hash(seed,id,index,salt)` | 全部纯函数 + `display_ms` 仅表现量；`Off` 恒零 | 不冲突 |
| 性能（PERF_BUDGET/P95≤4 ms/1× ≥60 FPS/UI ≤1 ms） | 模拟单步与渲染帧预算 | juice 不进 8 阶段；渲染增量 `≤1.0 ms` 目标待实测；quality 阶梯 | 不冲突（待实测） |
| `V0_PLAYABLE_SLICE` §5 | 「光照/昼夜：HUD 时段与画面一致」 | DR-3 单一相位 + V0-1 修正直接兑现 | **在飞 `feat/daynight-tint` 当前违背** → 合前修 |
| `V0_PLAYABLE_SLICE` V0-P05/P07/P08/P09 | 四时段/观察器/神力/编年史 | V0-1/V0-3/V0-2/V0-4 一一对应 | 不冲突（正向） |
| `AGILE_PLAY_PROTOCOL` §3.2 砍单 10 刀 + 永不砍 5 条 | 天气只留雨 + 四时段 tint；音频 null；永不砍 ④观察器+编年史+toast/拒绝原因、③性能 | 砍单顺序 §4.6 在其之内；V0 只做雨 + 四时段；音频 V1；C-06 兑现 ④ | 不冲突 |
| `AGILE_PLAY_PROTOCOL` §6.2–6.4（10 问/判分） | ≤4/10 不过→停新功能 | 反方论据采纳：先合 P0 集成；§4.6 止损与重访信号 | 不冲突（顺序约束） |
| FHE-T03/05/07/08/11/12/19 | 首帧活动/神力 5 tick/反馈/编年史/提示条/撤销/无障碍 | V0-1…V0-8 对应；`MotionScale` 同批 | 不冲突 |
| I-10 裁决（D52） | 表现层独立、单一格式、不新增 V1-P | 同类形态：不新增 V1-P 编号；V0 挂靠 | 不冲突（借鉴） |
| 在飞分支事实（`daynight-tint`/`life-names`/`p07-entity-ext`/`v0-T6b-powers`/`v0-T8d-app-bridge`/`v0-T4-chronicle-producers`/`shots-baseline-v0`/`app-three`/`cjk-font-render`/`life-births`/`content-balance-v0`） | 已实现 C-01/C-08/C-09/C-06 大部 | 不重派；逐条给「合前修正」（§0.4/§4.3） | **探索原单有 11/18 条重叠** → 收窄后不冲突 |

---

## 6. 证据锚点索引与局限声明

### 6.1 本项目锚点（精选；行号以 main `01bda43` 或在飞分支 tip 为准）

- 探索与登记：`synthesis/ideas/I-11-first-minute-magic/exploration.md`（§0–§10；DR-1…DR-4 在 §7.3）；`notes/implemented/feature/2026-12-21-first-minute-magic.md`；`synthesis/ideas/IDEAS_REGISTRY.md` I-11 行（status=exploring）。
- 规则/门：`synthesis/ops/AGILE_PLAY_PROTOCOL.md` §3.1（P0–P3）、§3.2（砍单 10 刀 + 永不砍 5 条）、§6.2（10 问）、§6.4（判分）；`synthesis/blueprint/V0_PLAYABLE_SLICE.md` §1.2（V0-P05/P07/P08/P09）、§5（「光照/昼夜：HUD 时段与画面一致」）；`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（FHE-T02/03/05/07/08/11/12/19）。
- QA 实据：`synthesis/qa/playtest-wave1-2026-12-21-SUMMARY.md` 与 `.md`（3.0/10、八步到第 5 步、Q2/Q3/Q7/Q8/Q10 no、Top3 困惑、画面 4.5–5/10、中文 0）；`synthesis/qa/artqa-v0-r2-2026-12-21-SUMMARY.md`（6.6/10、main 4.0 vs v0-app-three 7.0、P0×3）；`synthesis/qa/verify-v0-live-run-SUMMARY.md`。
- main `01bda43` 源码锚点：`crates/wb_app/src/raster.rs:114`（`draw_ring`）、`:315`（`render_world_rt`，唯一调用者 `headless.rs:44`）；`crates/wb_app/src/headless.rs:44`；`crates/wb_app/src/app_shell.rs:442`（`tick_loading`）、`:486/:564`（`world_name = WORLD {seed}`）、`:665-687`（`update_hover`）、`:829-847`（`selected_entity`）、`:907-1022`（`build_inspector_vm`；`obs.name/reason/target` 占位在 `:961/:977/:978`）、`:1014`（标题 `PERSON #`）、`:1068`（`world_clock(sess.tick)`）、`:1222`（`build_ui_frame`）、`:1228`（`build_world_scene`）；`crates/wb_app/src/ui/mod.rs:109-121`（`world_clock`；`hour` 无偏移）、`:447`（`PowerPreviewVm`）、`:755`（`UiFrame::ring`）、`:1129-1134`（`world_clock(0)==(1,"SPRING",1,0,0)` 等单测）；`crates/wb_app/src/ui/i18n.rs:49`（默认 `En`）、`:123`（`V0.1 FIRST SCREEN`）、`:134`（`FHE DEFAULT`）、`:156`（`ACH`）、`:173`（`DETERMINISTIC`）、`:207-209`（`tip.place.*` PENDING）、`:284/:286`（`pwr.subtitle/hint` PENDING）、`:294-302`（`power.*.desc` PENDING）、全文 19 行含 `PENDING`；`crates/wb_app/src/panels/chronicle.rs:103-160`（`template_text`，`PERSON #` 在 `:106/:114/:115/:150`；旧断言 `:442/:446/:516`）；`crates/wb_app/src/panels/power_picker.rs:41/58/115`；`crates/wb_app/src/hud/toast.rs:10`（`TOAST_Y0=30` 顶部居中）；`crates/wb_app/src/ui/toast.rs:9-17`（同屏 3/30/60/50 tick）；`crates/wb_app/src/screens/mod.rs:75/289/355`（`MainMenuScreen/LoadingScreen/WorldHudScreen`）；`crates/wb_app/src/scene.rs:184` 与 `lib.rs:706`（`phase = tick%240/240 + 0.30` 但只构造 UBO 不消费）；`crates/wb_app/src/tour.rs:42`（`FocusSettlement`）、`:232-280`（`build_v0_12_hud_tour`）、`:100-110`（脚本名 `hud|screens`，main 无 `daynight`/`v0`）；`crates/wb_app/src/main.rs`（`Sprite` 自绘、`bevy_view`）；`crates/wb_app/src/ui/font.rs:412-414`（`cjk_font_available`）；`crates/wb_app/Cargo.toml:46-49`（`default = []`）。
- main `wb_render` / `wb_sim` / `wb_api` / assets：`crates/wb_render/src/lighting.rs:22`（`DAY_TICKS=240`）、`:34`（`EMISSIVE_NIGHT_MIN_RATIO=1.8`）、`:238-308`（`KEYS` 6 关键帧）、`:325`（`SunState::at_phase`）、`:360/:397`（`PointLight`/`select_lights`）、`:515`（`build_lighting_uniforms`）、`:558`（`apply_lighting`）；`crates/wb_render/src/anim.rs:29`（`DISPLAY_CLOCK_CAP=4.0`）；`crates/wb_render/src/palette.rs`（`BAYER_4X4`/`FLASH_DURATION_MS`/`palette_rgb`）；`crates/wb_sim/src/chronicle/templates.rs:5-40`（占位符）、`:175-587`（`DEFAULT_TEMPLATES` 67 条含 32 条分类兜底）、`:1212-1232`（`display_actor` 无名字兜底 `人物#{id}`/`地点#{id}`）；`crates/wb_sim/src/chronicle.rs:286/344`（`SimChronicle.names`/`register_name`）、`:847/896`（`impl ChronicleView`、`person_timeline`）；`crates/wb_api/src/chronicle.rs:102-150`（`ChronicleRowView`/`StoryCardView`）、`:156-182`（`ChronicleView` trait：`recent/entries/person_timeline/story_cards/event`）；`crates/wb_api/src/view.rs:304-375`（`REASON_*`/`REASON_KEYS`/`REASON_LABELS_ZH`）、`:532-535`（`resolve_name` 默认 `None`）；`crates/wb_api/src/ids.rs:303-317`（`TargetRef`）；`crates/wb_sim/src/fauna/view.rs:139-170`（`human_ext_view`，main 上 `target=None`/`name_key=0`）；`crates/wb_sim/src/wx/weather.rs`；`crates/wb_sim/src/content/bundle.rs:262-268`（onboarding 进 bundle）；`crates/wb_sim/src/session/view_source.rs:174`（`entity_ext`，main 无 `resolve_name`）。assets：`assets/ui/atlas_ui.json/ron`（`ui_icon_*` 39 个，仅 `ui_icon_power_cancel` 属 power）；`assets/art/atlas/atlas.json`（`art_icon_power_*` 50 帧、`art_icon16_power_*` 14 帧、`fx_raindrop_00..03`、`fx_wx_rain_00..`）；`content/lang/{zh_cn,en}.ron`（`power.*.desc` 无 PENDING；`pwr.*` 0 条；`reason.*` 15 条、`action.*` 12 条；`chron.*` 各 67 条；`ui.new.preset.hearth` = 初火界）；`content/names/person_names.ron`（在 `fix/life-names`）；`content/weather.ron`（rain: cloud 242、precip 190）；`content/onboarding.ron:30`（`world_name: "初火界"`）；`content/lore/chronicle_templates.ron`（20 条，8 条 `chron.*` 命中内置表）。
- 在飞分支锚点：`feat/daynight-tint`（tip `1dc57aa`/note `fb74a48`）：`crates/wb_app/src/daynight.rs` 434 行（`phase_for_tick`/`lighting_for`/`WeatherVisual`/`weather_visual`/`force_weather`/`rain_intensity`/`cloud_amount` + 5 `t0_` 单测）；`raster.rs:362`（`apply_scene_lighting(&mut rt, &scene.lighting)`）、`:365/:434`（`apply_rain_overlay`，`:380-430` f32 `exp` 光照、`:434-475` 全屏 `sin` 哈希雨丝）；`wb_render/src/lighting.rs:210/267/272/290/342/354`（`TimeOfDay`/`DISPLAY_PHASE_OFFSET=0.30`/`display_phase`/`DayNightTint`/`apply_day_night_tint`/`with_day_night_tint`）；`wb_sim/src/wx/{weather.rs,codec.rs,tests.rs}`（`WeatherSink::burning/extinguish`、`WeatherCounters.fire_extinguished`）；`tour.rs:283-330`（`build_daynight_tour` 7 张：tick 30/78/110/170/194/194/350）；`app_shell.rs:1072`（HUD 仍 `world_clock`）；截图 `tests/screenshots/v0_daynight_{01_day,02_dusk,03_night,04_dawn,05_rain_day,06_clear_day,07_rain_night}.png` + `v0_daynight_metrics.json`（实测 HUD：T30 03:00 白昼、T78 07:48 黄昏、T110 11:00 夜晚、T170 17:00 黎明）；note `docs/agent-notes/implemented/feature/2026-12-21-daynight-tint-rain-visual.md`（自承 Bevy 未接雨丝 pass）。
- `feat/v0-T8d-app-bridge`（tip `5ef63fc`；merge-base `4f5525d`；不含 `life/names.rs`/`person_names.ron`；`SimView` 无 `resolve_name`）：`app_shell.rs:850-860`（`Receipt::Applied/Refused/Duplicate/Undone` → toast）、`:992-1150`（`build_inspector_vm` 走 `entity_ext`；`name_value = sess.view.resolve_name(ext.name_key)` 在 `:1046`；`target_value` 在 `:1050-1054`，`PERSON #`/`AGENT #`/`{other:?}`）、`:1218`（`world_clock(sess.tick)`）；`panels/chronicle.rs` 改 `collect_rows(&dyn ChronicleView, filter)`（旧 `template_text` 仅剩单测引用）；`ui/i18n.rs`（`I18n` + `LocBundle` 单例 `install_loc_bundle/loaded_loc_bundle`；静态表仍 19 行 PENDING）；note `docs/agent-notes/implemented/architecture/2026-12-21-wb-app-session-bridge-simsession.md`。
- `feat/v0-T6b-powers`（tip `08c68c6`）：`wb_sim/src/session/{host.rs,ports.rs,tick.rs,story/mod.rs}`（`apply_power`/`apply_op`/`undo`、`Receipt::Applied{affected,..}`/`Refused{reason}`、`PowerRuntime` 借用）。
- `fix/content-balance-v0`（tip `3cc7ae8`）：`content/powers.ron`、`crates/wb_sim/src/powers/{handlers,runtime,registry,tests}.rs`（火/陨石生命周期 + 参数）。
- `feat/v0-T4-chronicle-producers`（tip `8f6313b`/`86c62de`）：`crates/wb_sim/src/session/chronicle_bridge.rs` 921 行（`ensure_world_created`/`sync_life`/`sync_fauna`/`sync_power_results`/`sync_wx`/`sync_poli`）；未调 `register_name`。
- `fix/life-names`（tip `010f34b`）：`crates/wb_sim/src/life/names.rs` 1047 行（`derive_name(seed, PersonId, sex)`、`culture_for_world`、`SALT_CULTURE`、10 单测）、`content/names/person_names.ron` 93 行（`hearth_zh`/`hearth_en` 各 48 姓）、`fauna/view.rs`（`name_key = person.name_key()`）、`session/host.rs`（`snapshot_names`、`person_name`）、`app_shell.rs:962-965`（`obs.name` 填 `p.name.full()`，旧断言 `reason/target` 仍为 `—`）；note `docs/agent-notes/implemented/feature/2026-12-21-deterministic-person-names.md`（seed 3271 → `hearth_en`，如 `Kaeloth Crawford`）。
- `game-worktrees/p07-entity-ext`（`feat/p07-entity-ext` tip `0bbecbd`，未提交 WIP）：`fauna/view.rs`（`human_ext_view_with_home`：`ACTION_MOVE` 且 `home.dest_settlement != 0` → `TargetRef::Settlement`；`reason` 派生 `Rest→Resting`/`Forage→Hungry`/`Idle→Safe`/`Move|Die→None`）、`session/view_source.rs`（`names: Vec<(u32,String)>`、`resolve_name` 二分、`ViewSource` 传 names）。
- `feat/shots-baseline-v0`（tip `b8f2e08`）：`tour.rs:145` `"v0" => build_v0_baseline_tour`；`V0_BASELINE_FILES` 10 张（`01_main_menu`、`02_new_world`、`03_world_near_day`、`04_world_near_night`、`05_world_mid`、`06_world_far`、`07_power_effect`、`08_observer_panel`、`09_chronicle_panel`、`10_save_load_panel`）；`V0_DAY_TICK=120`、`V0_NIGHT_TICK_DELTA=110`（`tick 230`）；`tests/screenshots/v0/README.md` §6 自承 04 图 HUD 23:00 但无昼夜色偏、07 图 toast 为 `POWER PIPELINE PENDING (V0-07)`。
- `feat/v0-app-three` / `feat/app-menu-v0` / `feat/onboarding-v0-min`（同 tip `738d719`）：真实美术绑定（`assets.rs ArtBank`）、菜单按钮图标、`tests/scripts/first_minute.json`、`input/` 脚本化输入；截图大小与 main 不同（10 张已重录）。
- `feat/cjk-font-render`（tip `2fc8d2f`）：`ui/font/{atlas,cff,raster,sfnt,bitmap8}.rs`（Fusion Pixel glyf + Noto CFF + bitmap8 回退）。
- `fix/life-births`（tip `bd99430`）：`life/mod.rs`（`forage_period`/`enable_forage` 入 `state_hash`）、`session/bootstrap.rs`（长辈/推定孕期）、`session/tick.rs`（`bridge_life_events_to_story`，T4 合入后删）；note `docs/agent-notes/implemented/bug-fix/2026-12-21-life-births-balance.md`（240 tick 人口 54→57、事件 23→37）。

### 6.2 外部来源（沿用探索 S01–S25，2026-12-21 快照）

S01/S02 Juice It or Lose It（GDC 2012）；S03 Game Developer「resist the urge to juice」（2014-10-17，反方）；S04 Vlambeer《The art of screenshake》（2013）；S05 樱井政博 Hit Stop（2022）；S06 GMTK Game Feel and Juice（2015）；S07 Nielsen 3 limits（1993）；S08 NN/g Progress Indicators（2014）；S09 Fix Your Timestep（2004）；S10 Bevy Fixed；S11 bevy_light_2d；S12/S12b-e WorldBox Steam/公告/Trailer；S13/S13b-e RimWorld Storyteller/GDC；S14 RimWorld Learning helper；S15/S15b-c Rain World；S16/S16b-c Sea of Stars；S17 Stardew Valley；S18 DF Legends；S19/S20 GMTK 隐形教学/复杂游戏教程；S21 GDC Retention；S22 ThursDev FTUE；S23 GMTK Engaged；S24 Lospec；S25 Wikipedia 摘要。**引用均为设计原则与公开摘要，不拷贝任何素材/数值。**

### 6.3 局限声明

1. 本辩论**未运行任何 `cargo test`/`wb_app`/`wb_headless`**，所有性能数字（0.3–0.6 ms、≤1.0 ms）是探索 `[推算]` 与本文 `[待实测]`；帧时间/`longrun` p99 以合入后 `metrics.json` 与 Wave Facts 为准。
2. 在飞分支均为只读查看工作树与 `git show`（未 `checkout`、未编译）；分支可能在本辩论落盘后继续推进，行号/文件名以合入时为准（例如 T8d 的 merge-base 落后 main 两条集成合并，合入时 `world_clock` 行号会变）。
3. 对 in-flight 重叠比例的统计（11/18）是基于逐条 grep/diff 的 `[推断]`，允许 ±1 条误差（C-11/C-13/C-14 为「部分」）。
4. 外部来源只作先例比较，未逐帧观看视频，不代表本项目玩家需求已被验证；「第一分钟魔法」的最终判据是冷启动试玩 10 问（新鲜上下文子进程，`synthesis/qa/playtest-wave-N.md`）与真人 5 人走查（G-8），本文的分数预测不冒充实测。
5. 本文为主进程裁决的输入建议：`verdict.md`、`IDEAS_REGISTRY.md`、`workspace/state/ideas.json`、蓝图回填（`V0_PLAYABLE_SLICE.md` §5 注记、`GAME_DEV_REQUIREMENTS.md` §3/§6、`FHE_ONBOARDING_SPEC.md` 注记）由主进程/后续任务完成。

---

*（本辩论记录完。建议主进程裁决关键词：**I-11 `adopted_partial`——先可玩后魔法；V0 只做 8 条（V0-1 daynight 合前修正含 HUD↔相位单一真源、V0-2 神力六件套+微震挂 T6b/T8d、V0-3 人名/人话原因/一生故事轻版/选中环、V0-4 编年史 T4+T8d 接线+register_name、V0-5 雨区化+火系粒子+炊烟波光、V0-6 去 PENDING+神力图标+toast 移位+裸 token、V0-7 首帧钩子/世界醒/加载页/主菜单静态背景、V0-8 `compose_frame` 同源+窗口==截图+MotionScale 前置）；DR-1 采纳改写、DR-2 采 `fix/life-names` 权威名+文化随语言、DR-3 单一相位 `display_phase`、DR-4 升级 P0；拒绝 `default_name` 双轨、固定剧本、>2 RT px 震屏、juice 掩盖 P0 与多套截图脚本**。）*
