# 冷启动试玩报告 — playtest-wave1（2026-12-21）

> 角色：冷启动试玩员（Cold Playtester，`AGILE_PLAY_PROTOCOL.md` §6.1）：只以新玩家身份看构建产物，不读源码/任务书；只写报告不改代码。
> 试玩对象：`game` main 的只读 worktree `game-worktrees/cold-playtest`（试玩期间合并列车推进，依次实测 main @ `9dc0e00` → `cd4809f` → `e8ee520` → `01bda43`；**最终一轮全套在 `01bda43` 上跑**，核心结论在四个 hash 上一致）。
> 构建：`cargo build -p wb_app --locked --offline`（默认，无 bevy）与 `--features bevy_view`（D49 可玩窗口构建）、`cargo build -p wb_headless --locked --offline`，均**编译成功**；`CARGO_TARGET_DIR=E:\rust\target-cold-playtest`，跑完已删 target 并 `git worktree remove` 清理。

---

## 0. 一句话结论

**不可玩（3.0 / 10）**：界面骨架已经是"一款像样的像素游戏"，世界能生成、能出画面、时间在走、双跑确定性通过；但**神力不能施放（UI 自己写着 `CAST: V0-07 PENDING`）**、**人口约 30 秒内死光（64→0，之后 1700 tick 空世界）**、**全英文且观察器姓名/原因/目标都是 "—"**。V0 八步走到第 5 步（生物活动，partial），第 6 步「玩家干预」阻断。

---

## 1. 启动与可构建性（能启动吗）

| 项 | 实测（player 视角） | 结论 |
|---|---|---|
| 编译 | `cargo build -p wb_app --locked --offline`（9dc0e00 默认含 bevy，2m57s；D49 后默认不含 bevy）与 `--features bevy_view`（e8ee520 冷编 9m24s，01bda43 增量 1m37s）、`wb_headless` 1m19s，**均 0 错** | ✅ 无编译失败 |
| CLI | `wb_app --help`：`--screen menu|new|loading|world --seed --size 512|1024 --style continent|watershed|archipelago|atoll --zoom --frames --ticks --headless --screenshot-dir --screenshot-script hud|screens --save-path --metrics`；`wb_headless --help`：`scenario / bench / gen-progress / longrun / soak / list` | ✅ 参数可用 |
| 无参开窗 | `wb_app`（bevy_view 构建）无参启动：窗口 `New World Box - wb_app (V0 first screen)` 创建成功（Vulkan / RTX 3060 Laptop），存活 10 s 被 timeout 杀掉（exit 124），**期间落盘 `saves/slot1.wbsv`（4,829,716 B）** | ✅ 能开窗、能自动存档 |
| 窗口化直入世界 | `--screen world --seed 3271 --size 1024 --frames 120`：gen 1.75 s / load 1.75 s / 首帧 2.4 ms，**43 FPS（debug，avg frame 23.2 ms）**，ticks=30，pop=48，TILES LOD，999 instances | ✅（1024 下低于 60 FPS 红线，见 §5） |
| 1024 窗口化崩溃 | **9dc0e00 上一次 1024 窗口化启动崩溃**：`Caught DeviceLost error: Unknown Unexpected error variant` → `Quitting the application due to DeviceLost RenderError`；`Caused by: In Queue::write_buffer Buffer with '' label is invalid`（`E:/新worldbox项目调查/tmp/recovery/playtest-wave1/bevy-1024/run.log`）。同参数重跑成功，后续 cd4809f/e8ee520/01bda43 各 1 次 1024 窗口化均成功；512 从未复现 | ⚠️ 间歇性 GPU 崩溃（P0/P1 待查） |
| 加载页 | `screens` 脚本：主菜单 → 新世界（seed 3271 / 1024×1024 / WATERSHED 预选）→ 加载页 `STEP 9/17 CLIMATE` 进度条 | ✅ 页面在，但全程英文 |
| 退出/交互 | 无自动化点击手段（冷试玩不读源码、无输入脚本可用）——窗口内鼠标点击"新世界→开始→点地图→点神力"的**交互链路本人无法验证**，只能验证各页面渲染与 CLI 路径 | ⚠️ 交互未验证 |

---

## 2. V0 八步逐条（player 视角）

| 步骤 | 结果 | 证据 |
|---|---|---|
| 1 新游戏 | ⚠️ partial | 主菜单/新世界页渲染正常（NEW WORLD / CONTINUE / SETTINGS / QUIT；seed/尺寸/风格可选项），CONTINUE 无存档时灰显并提示 `(NO SAVE TO CONTINUE)`；有存档后变 `SAVE FOUND`；但点击链路未验证，且左上角挂着开发标签 `V0.1 FIRST SCREEN` |
| 2 生成世界 | ✅ yes | `wb_app --headless --screenshot-script hud --size 1024`：gen 1.54–2.46 s（debug），load ≈ gen+5 ms；窗口化 1024 gen 1.75–1.94 s、512 gen 0.7–1.1 s；加载页 17 阶段进度条 |
| 3 看到画面 | ✅ yes | 窗口化 bevy_view 真画面：1280×720，像素人物/树/花/水/地面 + 顶部状态栏 + 底部两排按钮 + 小地图（见 §4、截图清单）。headless-cpu 也能出无窗口 1280×720 截图 |
| 4 时间流动 | ✅ yes | 窗口化无 `--ticks` 跑 77 帧 → ticks=30（10 Hz 实时推进），HUD 显示 `Y1 SPRING D8 03:00 / 1X T30`；有 `|| >| 1X 2X 5X 10X` 速度按钮；`--screenshot` tour 模式固定 T30 自动退出。**变速按钮交互未验证** |
| 5 生物活动 | ⚠️ partial | 观察器显示 PERSON #1 `ACTION WALKING`、POS 71,69；编年史 39 条全是 `PERSON #NN DIED / INHERITED`；**但 sim driver 下人口 64（tick 1/101）→30（tick 201）→0（tick 240）→ 此后 1700 tick 恒 0**（longrun 512，2000 tick）；窗口化路径只观察到 T30（pop 48），长时走势未验证；画面里没见到动物 |
| 6 玩家干预 | ❌ **no（阻断）** | 神力面板 12 项（SPAWN PERSON / RAIN / FIRE / LIGHTNING / EARTHQUAKE / VOLCANO / TSUNAMI / HEAL / HARM / FUND / MEDIATE / UNDO），可选中 RAIN 并出现绿色预览圈与 `RAIN: LAND OK`，但面板原文：`(V0-07 PENDING)`、`SELECT POWER / CLICK LAND TO PREVIEW (CAST: V0-07 PENDING)` → **只能预览，不能施放** |
| 7 存读档 | ⚠️ partial | 存档面板：SLOT1.WBSV / SEED 3271 / 1024X1024 / TICK 240 / Y1 AUTUMN D11 00:00 / POP 16 / 4,829,716 BYTES，toast `WORLD SAVED: 4829716 BYTES`，磁盘确有 `saves/slot1.wbsv`（magic `WBSV`）；主菜单出现 `SAVE FOUND`。**读档无法验证**：`wb_app` 无 `--load-path`（报 `unknown argument: --load-path`），CONTINUE/LOAD 按钮点击无法自动化 → 读档续跑/hash 一致未由玩家侧确认 |
| 8 连续游玩循环 | ❌ no | 没有神力可施放 + 人口 30 秒归零 + 1024 窗口化出现过一次 DeviceLost 崩溃 → 不存在可循环的游玩闭环 |

**走到第 5 步（partial）；第 6 步阻断。**

---

## 3. §6.2 十问评分卡

| # | 判定 | 一句理由 |
|---:|---|---|
| Q1 | partial | 启动→窗口→（CLI 跳过菜单）生成→进入世界 ≤60 s（1024 gen 1.75 s，首帧 2.4 ms），页面 3 个；但**全英文**，且界面裸露开发 token：`V0.1 FIRST SCREEN`、`FHE DEFAULT TEMPERATE LAND 58%`、`ACH --`、`DET TILES DETERMINISTIC`、`DC 3`、`ENT 995`、`HH #1`、`SET #1`、`V0-07 PENDING` |
| Q2 | no | 神力面板可点选、有预览圈 `RAIN: LAND OK`，但施放未实现（`CAST: V0-07 PENDING`），无回执、无世界变化、无粒子 |
| Q3 | no | 不操作：前 ~30 s 有行走/死亡/继承（编年史 39 条）；~tick 300 起人口 0，之后 1700 tick 完全静止（64→31→0），不是噪声而是停滞 |
| Q4 | partial | 观察器 1 个面板齐了：NAME `—`、ID #1、SEX MALE、AGE 26Y、ACTION WALKING、REASON `—`、TARGET `—`、HEALTH 20%、POS 71,69、HOME/SETTLE + 5 条需求条；**姓名/原因/目标为空**，说不出"它为什么在做这件事"；全英文 |
| Q5 | partial | 编年史 39 条（ALL/LIFE/WORLD/DISASTER 页签），条目带游戏时间 + 人名编号 + `DIED/INHERITED`，有 `DETAIL` 与 `LOCATE CELL 958,69`；但全是死亡/继承，无出生/神力/天气/火灾，人物是 `PERSON #41` 无姓名；点 LOCATE 是否真能回到现场未验证 |
| Q6 | partial | 写档真实成功（4,829,716 B、`WBSV`、toast、主菜单 `SAVE FOUND`）；但 `wb_app` 没有读档参数，读档→续跑→同 tick / world_hash 一致玩家侧无法验证 |
| Q7 | no | 神力根本不能施放，谈不上非法操作被拒/红色预览/人类可读原因；无"第一次意外" |
| Q8 | no | 无法做 10 分钟混合操作（无神力、UNDO 只是面板里一个未实现项）；实测：1024 窗口化 debug 43 FPS（<60 红线）、512 约 71 FPS（9dc0e00）；`wb_headless longrun --size 512 --ticks 2000 --driver auto` 在 4 个 main hash 上**全部 verdict=FAIL（exit 2）**：p50 0.02 ms、p95 0.08 ms 正常，但 **p99 尖峰 45.8 / 53.1 / 63.4 / 130.9 ms**（上限 4 ms），32–37 个 tick 超预算，max 58.8–174.8 ms，panics=0 errors=0；RSS 不可测（`rss_supported=false`，non-Linux）；另 1024 窗口化崩溃 1 次（见 §1） |
| Q9 | yes | `wb_headless scenario v0_slice --driver real --dual --seed 3271 --size 1024 --ticks 240`：01bda43 hash `0xfa990a5c4ad24142` 两次一致（1 assertion PASS；cd4809f `0x18895e661f5d4108`、e8ee520 `0x5eaeab086251db78` 同样 PASS）；headless-cpu hud 的 state_hash `5d2b791a270c7104` 在 4 个 hash 上一致；窗口化 `world1024.png` 在 cd4809f/e8ee520/01bda43 三次 269,700 B 且 state_hash `4ce0117edb1ed162` 一致（同 seed 同 tick 画面一致）。UI/音频不改 hash 未测 |
| Q10 | no | 换 seed 42 窗口化启动：state_hash `e5fa45e43c59ab5f`、地形不同（世界确实随种子变）；但 2 分钟内无可做的事（无神力），只看到小人走路和死亡，没有"意料之外但说得通"的现象；**愿不愿意再玩 10 分钟：N**（不是画面不行，是无事可做） |

**得分：yes=1（Q9），partial=4（Q1/Q4/Q5/Q6）×0.5，no=5 → 3.0 / 10**（若按 yes 个数计：1/10）。按 §6.4：**≤4/10 且出现阻断级困惑 → 不过**；建议下一 wave **停新功能派发，转修 P0/P1**。

---

## 4. 画面目检（一流像素游戏标准，客观评价）

看过全部截图（用 Read 目视），分项：

| 维度 | 分（/10） | 观察 |
|---|---:|---|
| 主菜单 / 新世界 / 加载页 | 6.5 | 深青底 + 米金像素字 + 细金边框，配色统一、留白舒适、有氛围（星点底纹）；但全英文、左上角 `V0.1 FIRST SCREEN` 出戏、设置页未看 |
| 世界主画面（窗口化 bevy_view，1024 Watershed seed 3271） | 4.5 | **默认世界是一大片灰色"雪花噪点"地面**（像雪/岩石），点缀蓝水块、绿色松树/圆树、小方头小人（有脸、彩衣）、花与草丛；对比度低、色彩单调，看不出 8–12 类生境——与"活世界"第一印象差距大 |
| 世界主画面（512 Continent / Archipelago / Atoll / seed 42） | 5.5 | Archipelago/Atoll 出现成片绿色植被 + 浅蓝浅滩，明显更好看；Continent 海洋有波纹噪声但陆地仍灰；seed 42 同灰 |
| 角色与物件 | 5.0 | 人物 16 px 方头色衣、树/花/草有辨识度，但**看不到建筑、聚落、动物、火光/烟/粒子**；人物全同姿态、截图中无动画/朝向；近景 64 px 人物是纯色块+两个黑点眼 |
| 缩放与小地图 | 5.5（小地图 7） | 小地图是全屏最漂亮的元素（绿/棕/白大陆 + 深蓝水系）；主画面 FIT 概览（0.6 px/格）为灰白大陆 + 深蓝河网，可读；但**主画面 25%/100% 下陆地几乎是单色灰**，与 minimap 的丰富色彩反差强烈 |
| 光照 / 昼夜 / 天气 | 2.0 | 任何截图都没有色偏/夜晚压暗/雨雪 FX；HUD 显示 `Y1 SPRING D8 03:00`（凌晨 3 点）画面却与白天完全一样 |
| HUD 信息 | 5.0 | 顶栏（WORLD 3271 / 1024 WATERSHED / 时间 / POP 48 / ENT 999 / DC 3）与底栏两排按钮齐全；但**底部按键提示条（`WASD/DRAG: PAN WHEEL: ZOOM SPACE: PAUSE ...`）压在世界画面上并钻到小地图下面，首尾被裁切**；`ENT/DC/DET/ACH` 无解释；按钮缺图标全是英文点阵字 |
| 中文 | 0 | **所有截图 0 个中文字**；`content/lang/zh_cn.ron`（89 KB、约 1400 条）与 `assets/fonts/{fusion-pixel-12px.ttf, noto-sans-sc-subset.otf}` 都在仓库里，但运行时没接 |
| **综合** | **约 4.5–5 / 10** | 菜单与 UI 框架有 7 分底子；游戏内画面目前是"可辨认的早期原型"，离星之海/WorldBox ProMax 级（8–9 分）差在：默认世界灰噪点、无生境色彩分区、无光照昼夜、无动画、无建筑/动物、无中文 |

---

## 5. 其他玩家侧发现（非阻断，但值得登记）

1. **两套渲染路径数值不一致**：headless-cpu `--screenshot-script hud` 的 `metrics.json` 写 `lod=OVERVIEW zoom=0.039 px_per_cell=0.625 instances=0 draw_calls=1`，但同次截出的 `v0_12_01_hud.png` 明显是 TILES 近景（有小人/树）+ minimap；且 headless hud 为 pop=16 @ T240、窗口化 bevy_view 为 pop=48 @ T30——两条 app 路径的初始人口/世界状态不同。
2. **`--screenshot-script screens` 的 metrics 是空壳**：`gen_ms=0.0 load_ms=0.0 ticks=0 pop=0 state_hash=0000000000000000`，但截图是真实主菜单/新世界/加载页（3 张）。
3. **`--screenshot` tour 模式固定 T30 自动退出**：`--frames 600` 仍只跑到 frames=74、ticks=30（`bevy-flow/flow600.png` 与 `bevy-noticks/noticks.png` 字节完全相同 301,459 B）——无法用它做"60 秒不操作"观察；无参窗口运行可一直存活（我用 timeout 10 s 验证）。
4. **主菜单截图随存档状态变化**：无存档时 `NO SAVE FOUND`（fnv `f54edc37…`），有 `saves/slot1.wbsv` 后 `SAVE FOUND`（fnv `bf31352c…`）——做截图基线时要固定存档目录状态。
5. **`--save-path` 在 9dc0e00 headless 下被接受但未落盘**（`savepath/` 只有 png+metrics）；01bda43 未再测该参数。
6. **POWER 面板里 `UNDO` 列在神力列表中**（12 项之一），与"撤销"语义混在一起，玩家会困惑。
7. **`scenario v0_slice` 的 events.jsonl 只有 3 条 `TickMilestone`**（tick 1 pop=64、tick 101 pop=64、tick 201 pop=30）+ 1 条 AssertionPassed；`metrics` 里 `population=0 events=0`（tick 240 时世界已空）。
8. 试玩时段合并列车与其他子进程同时在高负载编译，longrun 的 p99 绝对数值可能被放大；但 p99 尖峰在 4 个 hash、多次运行都出现（45.8–130.9 ms），且 01bda43 单跑 scenario 也见 p99 93.6 ms / 605 ticks/s（9dc0e00 同期单跑为 12744 ticks/s），趋势需要主进程用 release 构建复核。

---

## 6. 阻断级困惑 Top 3

1. **神力只能预览不能施放**：面板明写 `CAST: V0-07 PENDING`，绿色预览圈 `RAIN: LAND OK` 给了"可以了"的错觉，点下去无事发生 → 玩家与世界的唯一交互通路断了。
2. **世界 30 秒内死光**：real/sim 驱动人口 64→31→0（tick≈300 后 1700 tick 恒 0）；编年史 39 条几乎全为 `PERSON #NN DIED / INHERITED`，无姓名、无出生、无神力/天气 —— "活世界"变成"空世界"。
3. **全英文 + 开发占位语 + 空字段**：主菜单到观察器到编年史没有一处中文；`NAME / REASON / TARGET` 全是 `—`（说不出它为什么在走路）；界面裸露 `V0.1 FIRST SCREEN`、`FHE DEFAULT`、`V0-07 PENDING`、`ACH --`、`DET TILES DETERMINISTIC`、`HH #1`、`SET #1`。

---

## 7. 第一印象 / 惊喜 / 最想关掉的时刻

- **第一印象**：主菜单与加载页"很像一款正经像素游戏"（配色、字、边框都在线），加载到 1024 世界 2 秒内完成；但进世界第一眼是**灰蒙蒙的噪点地面**，和右下角色彩丰富的小地图形成强烈反差；点开观察器发现 REASON 是 `—`；打开神力面板看到 `V0-07 PENDING`；翻编年史全是死亡。2 分钟内兴趣归零。
- **Top1 惊喜**：几乎没有涌现故事可记；唯一"有点意思"的是编年史里 `PERSON #41 INHERITED`（#39 死后由 #41 继承家户）——说明继承/家户逻辑在跑，但没有任何名字、地点、故事化描述把它变成一个"故事"。
- **最想再玩 10 分钟？** **N** —— 画面上有底子，但没得玩：不能施放神力、人 30 秒死光、看不到中文和姓名。
- **最想关掉的时刻**：看到神力面板里 `(CAST: V0-07 PENDING)` 的那一秒；以及 1024 窗口化第一次启动弹 `DeviceLost` 崩溃日志的那次。

---

## 8. 玩家最想修的 5 件事（按优先级）

1. **【P0】接上神力施放**（点燃 / 降雨 / 闪电 ≥3 个能量化到 `world_hash`/地形/实体），有回执 toast + 世界变化；同时把 `(V0-07 PENDING)`、`CAST:` 等开发占位从玩家可见 UI 去掉。
2. **【P0】修"世界 30 秒死光"**：real/sim 驱动下人口 64→0（tick≈300）后恒 0；请让出生/进食/生存平衡到至少 600–2000 tick 内人口稳定或波动，并让编年史出现出生/神力/天气/火灾等多样化条目（不再 39 条全是 DIED/INHERITED）。
3. **【P0/P1】中文化与真实字体**：全套 UI 走 `content/lang/zh_cn.ron` + `assets/fonts/{fusion-pixel-12px.ttf, noto-sans-sc-subset.otf}` 绘制；观察器 `NAME / REASON / TARGET` 填真人名与原因（不要 `—`）；清掉 `V0.1 FIRST SCREEN`、`FHE DEFAULT`、`ACH --`、`DET TILES DETERMINISTIC`、`ENT/DC/HH/SET` 等裸 token（改为可读中文或 tooltip）。
4. **【P1】稳定性与性能**：查 1024 窗口化首启的 wgpu `DeviceLost / Buffer with '' label is invalid`（9dc0e00 复现 1 次）；longrun 512 p99 尖峰 46–131 ms（上限 4 ms）→ FAIL，给出 release 构建基线并定位尖峰 tick（max_debt_tick 649–949）；窗口化 1024 debug 43 FPS 需过 60。
5. **【P1】默认世界观感**：默认 Watershed 1024 seed 3271 主画面是单色灰噪点 → 让默认种子/风格呈现绿/棕/白生境分区、降低地面高频噪声、接上昼夜色偏与雨/火 FX、人物动画/朝向与建筑/动物精灵，并统一主画面与小地图的色彩语义。

---

## 9. 截图与产物清单

根目录：`E:/新worldbox项目调查/tmp/recovery/playtest-wave1/`

**最终 main（01bda43）**
- `main-01bda43/hud/v0_12_01_hud.png` — TILES 主画面 + HUD（POP 16, T240, Y1 AUTUMN D11 00:00）
- `main-01bda43/hud/v0_12_02_observer.png` — 观察器 PERSON #1（NAME/REASON/TARGET = `—`）
- `main-01bda43/hud/v0_12_03_chronicle.png` — 编年史 39 条（全 DIED/INHERITED）
- `main-01bda43/hud/v0_12_04_powers.png` — 神力面板 12 项 + `CAST: V0-07 PENDING` + 绿色预览圈 `RAIN: LAND OK`
- `main-01bda43/hud/v0_12_05_save.png` — 存档面板 + `WORLD SAVED: 4829716 BYTES`
- `main-01bda43/hud/v0_12_06_paused.png` — PAUSED
- `main-01bda43/hud/v0_12_07_minimap_overview.png` — FIT 概览 0.6 px/格（灰白大陆 + 河网 + 小地图）
- `main-01bda43/hud/metrics.json`、`main-01bda43/hud/run.log`
- `main-01bda43/saveprobe/world.png` — 窗口化 bevy_view 1024 Watershed T30（真实可玩画面）
- `main-01bda43/saveprobe/run.log` / `metrics.json`
- `main-01bda43/scenario/`（`summary.txt` / `asserts.txt` / `events.jsonl` / `metrics.json` / `stdout.json`）— dual-run PASS `0xfa990a5c4ad24142`
- `main-01bda43/scenario-single/` — 单跑 605 ticks/s、p99 93.6 ms
- `main-01bda43/longrun/longrun_report.json` / `stdout.txt` — verdict FAIL（p99 130.9 ms），live_entities 64→0

**较早 main（9dc0e00 / cd4809f / e8ee520，用于对照与额外画面）**
- `main-e8ee520/hud/`（7 张，同 01bda43 逐字节一致）、`main-e8ee520/scenario/`（dual PASS `0x5eaeab086251db78`）、`main-e8ee520/longrun/`（FAIL p99 53.1 ms）
- `main-cd4809f/window/world1024.png`、`main-cd4809f/hud/`、`main-cd4809f/scenario/`（dual PASS `0x18895e661f5d4108`）、`main-cd4809f/longrun/`（FAIL p99 63.4 ms）
- `screens/v0_12_screens_01_main_menu.png`（旧态 `NO SAVE FOUND`）、`main-cd4809f/screens/v0_12_screens_01_main_menu.png`（`SAVE FOUND`）、`screens/v0_12_screens_02_new_world.png`、`screens/v0_12_screens_03_loading.png`
- `bevy-window/menu/menu.png`、`bevy-window/new/new.png`（窗口化菜单/新世界）
- `bevy-window/bevy_world.png`（窗口化 512 Watershed T240，71 FPS）
- `bevy-window/seed42/world_seed42.png`（seed 42 窗口化 512）
- `bevy-window/continent/world_continent.png`（512 Continent）
- `bevy-archipelago/world_archipelago.png`、`bevy-atoll/world_atoll.png`（512，绿色植被 + 浅滩，画面最好看的两张）
- `bevy-window/z4/world_z4.png`（64 px/格近景）、`bevy-window/z025/world_z025.png`、`bevy-1024-z025/world1024_z025.png`（25% 概览）
- `bevy-1024-r2/world1024.png` + `main-cd4809f/window/world1024.png` + `main-e8ee520/window/world1024.png` + `main-01bda43/saveprobe/world.png`（4 张逐字节相同 269,700 B，确定性旁证）
- `bevy-1024/run.log` — **1024 窗口化 DeviceLost 崩溃日志**
- `bevy-flow/flow600.png`（`--frames 600` 仍停在 T30）、`bevy-noticks/noticks.png`
- `world-continent/continent.png`、`savepath/shot.png`、`hud/`（9dc0e00 的 7 张）、`screens/`（3 张）
- 日志：`app-screens.log`、`app-hud.log`、`build-wb_app.log`、`scenario-real/`、`scenario-dual/`、`longrun/`（9dc0e00 的 longrun：FAIL p99 45.8 ms）

---

## 10. 评分卡（§6.4 一页格式）

- **10 问得分**：3.0 / 10（yes 1 / partial 4 / no 5）
- **⏱ 耗时**：窗口启动→首帧 <3 s；1024 生成 1.5–2.6 s（debug）；512 生成 0.7–1.1 s；加载页 17 阶段
- **阻断级问题**：有（① 神力不可施放 `CAST: V0-07 PENDING`；② 人口 tick≈300 归零后 1700 tick 空世界；③ 全英文 + 开发占位 + 观察器 NAME/REASON/TARGET 为 `—`；另 1024 窗口化 DeviceLost 崩溃 1 次）
- **Top3 困惑**：见 §6
- **Top1 惊喜**：无（最接近的是编年史 `PERSON #41 INHERITED` 的继承链条）
- **最想再玩 10 分钟**：N
- **结论**：**不可玩（≤4/10 且有阻断）** → 建议停新功能派发、转修 P0/P1
