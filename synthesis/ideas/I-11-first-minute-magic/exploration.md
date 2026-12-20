# I-11 探索报告：「第一分钟魔法（First-Minute Magic / Juice）」——让 V0 从启动到前 3 分钟「真活、真好看、想再玩一局」

> - 议题：I-11（天马行空实验室 / IDEAS LAB）｜阶段：exploration｜日期：2026-12-21｜子进程：`ideas-i11-first-minute`
> - 范围：在**不违背确定性（`world_hash`/双跑截图一致）、性能预算（1024² 单步 P95 ≤4 ms、1× ≥60 FPS、UI ≤1 ms/帧）、D38 分层（表现层只读、不反向依赖、不写模拟）、D40 单一真相（禁止假 demo 数据）、D46 单一真源（UI 图标/字体/令牌）**的前提下，研究如何让 V0 玩家从双击启动到前 3 分钟产生「这游戏真活、真好看、想再玩一局」的体验；给出 10–20 条可落地候选增强、优先级与六项专项评估。
> - 只读依据：`synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（FHE-S1…S5、FHE-T01…T20、ONB-01…12）、`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（V0-P01…P18、§5 画面质量、§7 M9 出口）、`synthesis/ops/AGILE_PLAY_PROTOCOL.md`（§6 冷启动试玩 10 问、§3.2 预提交砍单）、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（§1 UI-SCR、§3 ART-01…40、§5 PLY-01…30）、`synthesis/blueprint/PERF_BUDGET.md` 口径；游戏仓 `E:/新worldbox项目调查/game` 当前 main `785dd4d`（2026-12-21，`merge(app): default features empty; bevy_view opt-in (D49)`）的 `crates/wb_app`、`crates/wb_render` 源码与 `tests/screenshots/` 现有截图；`IDEAS_REGISTRY.md`。
> - 外部资料：真实 URL + 日期，见 §8 来源清单（S01–S25 共 36 行，含子条目；均于 2026-12-21 经代理访问并核对页面标题/日期/摘要；视频类核对的是视频页标题、频道、发布日期、简介与公开摘要，未逐帧观看，引用处标 `[网页摘要 2026-12-21]`）。推断/估算/初值分别标 `[推断]`/`[推算]`/`[设计初值]`；未实测处标 `[待验证]`。
> - 约束声明：本报告**不修改任何 R0 契约**，不新增 `SystemId`、不改 8 阶段、不改存档段；凡涉及 `wb_app` 新增模块/枚举/命令行开关的建议均为「提议」，由主进程裁决后另行派发。所有外部商业游戏（WorldBox / RimWorld / Rain World / Sea of Stars / Stardew Valley / Dwarf Fortress）只学**设计原则与公开信息**，不下载、不解包、不描摹其素材（ART-20）。

---

## 0. 结论速览

### 0.1 一句话判断

V0 的「第一分钟魔法」**不是再加一堆特效**，而是把已经存在的东西**按正确的时间顺序、以可读的方式、在 0.1 秒内**送到玩家眼前。

现在（main `785dd4d`）画面里已经有真实像素地形、树、16×24 的小人、顶栏/底栏/观察器/编年史面板与真实 `GameSession`（`crates/wb_app/src/app_shell.rs:132` `AppRuntime`）——但现有截图暴露了第一分钟的「冷感」：**顶栏写着 `Y1 SPRING D8 03:00`（深夜），画面却是一片正午的亮绿**（`tests/screenshots/04_world_hud_z1.png`）；**观察器 `NAME/REASON/TARGET` 三行是「—」**（`tests/screenshots/v0_12_02_observer.png`）；**编年史只有 `PERSON #39 DIED`、`PERSON #41 INHERITED` 这样的裸 ID 英文**（`tests/screenshots/v0_12_03_chronicle.png`）；**神力面板大字写着 `CAST: V0-07 PENDING`**（`tests/screenshots/v0_12_04_powers.png`）；**主菜单与加载页是纯文字**（`01_main_menu.png`、`03_loading.png`）。玩家第一分钟收到的信号因此是「一个能跑的技术骨架」，而不是「一个活着的世界」。

同样的真实数据换一种呈现，就能在**不新增任何模拟规则**的前提下把观感抬一个量级：四时段色偏直接用 `wb_render::lighting::SunState::at_phase`（`crates/wb_render/src/lighting.rs:325`，已有黎明 `#6a5a7a`、白昼 `#ffffff`、黄昏 `#8a5a6a`、夜晚 `#2a3a6a` 关键帧）；`wb_render::build_lighting_uniforms`/`apply_lighting`（`lighting.rs:515`、`:558`）与 `palette::FLASH_DURATION_MS`、`BAYER_4X4`（`palette.rs:120`、`:125`）已就位，只差在 `wb_app` 的 CPU 合成路径（`raster.rs:315` `render_world_rt` → `headless.rs:44` → `composite_alpha`）里**消费**它们。

### 0.2 十条核心原则（详细证据见 §1）

1. **反馈必须「即时、夸张、可预期」**——0.1 s 内可见（Nielsen 1993，S07），「juice」是让每个输入都有超出预期的响应（Jonasson & Purho 2012，S01/S02；Vlambeer 2013，S04）。
2. **反馈要分层但同源**——预览圈、回执、粒子、微震、toast、编年史一行是**同一个 `Fact::PowerUsed` 的六种投影**，不是六套数据。
3. **表现可以「假」，状态必须「真」**——震屏、命中停顿、粒子、色偏只跑在**表现时钟**上（`wb_render::anim::DISPLAY_CLOCK_CAP = 4.0`，`anim.rs:29`），永远不改 `world_hash`（ART-14、D38）。
4. **第一帧要「有人、有光、有动静」**——Rain World 的「活感」来自生物**不依赖玩家、各自奔忙**（S15）；RimWorld 是一个故事生成器（S13）；DF 的 Legends 让每个小人物的一生可追（S18）。
5. **Show, don't tell**——教学藏在场景里（GMTK 2015，S19；2021，S20）；RimWorld 的 Learning helper 只在「事情发生」时弹出对应一课（S14）。
6. **进度条不是装饰**——>1 s 必须有反馈，>2–10 s 用百分比进度，>10 s 给时间估计（S07/S08）；同时必须「可取消、不冻结」。
7. **Juice 有上限**——过度 juice 会伤沉浸（S03 的反方观点，2014-10-17）；必须有「减少动效」开关，震屏 ≤2 px（FHE-T19）。
8. **一切色偏/粒子/光照由**世界状态（时段、天气、是否着火）**纯函数决定**——同一 tick 截图像素级一致，才能进 `verify_v0` 截图基线。

### 0.3 推荐路线（一句话）

**先把「冷感」的 8 个硬伤补掉（V0 必做 Top 8：C-01 四时段色偏、C-06 神力六件套+微震、C-08 人名与人话原因、C-09 编年史人话模板、C-04 首帧 3 秒钩子、C-03 雨/火粒子、C-10 观察器「一生故事」入口、C-07/C-13 toast 与数字微反馈），全部只改 `wb_app`/`wb_render` 表现层、不碰模拟；V1 再做点光/水面/风摆/音效/天气过渡/故事推送卡；明确拒绝「为镜头写剧本」「全屏色差/CRT」「震屏 >2 px」等 6 项。**

### 0.4 为什么不是「全都要」或「都不要」

- 不做：V0 的 10 问试玩里 Q3（世界在变）、Q4（观察器读懂原因）、Q5（编年史可读）、Q10（想再玩）至少 3 项为 no/partial——「世界不活」不是靠加内容解决，是靠把已有数据讲清楚。
- 全做：点光、天气 pass、水面动画、风摆、音频、故事卡一起上，会撞 V0 的砍单顺序（`AGILE_PLAY_PROTOCOL.md` §3.2 第 4/2 刀：天气 >雨、音频真实资产归 V1）并挤压 M9 关键路径（V0-02/05/07/09/10/11/12）。因此按「**零模拟改动、只读视图、CPU 路径可验证、截图可 diff**」为硬筛子，筛出 Top 8。

---

## 1. 外部调研：十条可迁移原则与真实来源

> 说明：每条给「来源（URL+日期）→ 原话/公开摘要要点 → 对新世界盒的迁移」。外部游戏画面/视频未逐帧观看，涉及具体游戏表现的描述标 `[网页摘要 2026-12-21]` 或 `[归纳]`。

### 1.1 原则 P1：Juice = 每个输入都有「超出预期」的即时响应

- **来源**：GDC Vault《Juice It or Lose It》（Jonasson & Purho，Independent Games Summit / GDC Europe 2012；S01，`https://www.gdcvault.com/play/1016487/Juice-It-or-Lose`）；YouTube 版上传于 2012-05-24（S02，`https://www.youtube.com/watch?v=Fy0aCDmgnxg`）。GDC 摘要原文：「Martin and Petri will demonstrate the neat little tricks you can apply to any game to make it more satisfying to play… cranking a boring old game up to eleven… There will be particles, children cheering, and you get the source code too!」。
- **要点 `[网页摘要 2026-12-21]`**：两位作者从打砖块起步，逐层叠加缓动（tweening）、粒子、音效、屏幕效果、缩放/挤压，使每个简单交互都「有生命」。GMTK《Secrets of Game Feel and Juice》（2015-02-17，S06）把 game feel/juice 拆为输入、响应、镜头、音效、粒子等可单独调参的层。
- **反方来源**：Game Developer《Video: Indies, resist the urge to 'juice it or lose it'》（2014-10-17，S03）摘要：「why developers might want to avoid the temptation to "juice up" their games, especially when it comes at the expense of player immersion」——juice 过度会挤掉沉浸与可读性。
- **迁移**：新世界盒的「输入」只有三类——点击地图（神力/投放/选中）、点 UI、拖/滚轮镜头。每类都必须有 ≤0.1 s 的视觉+听觉响应；同时设三档强度（全开/轻柔/减少动效），默认「全开但克制」。

### 1.2 原则 P2：屏幕震动与命中停顿是「短、定向、可关」的

- **来源**：Jan Willem Nijman（Vlambeer）《The art of screenshake》，INDIGO Classes 2013，YouTube 上传 2013-12-16（S04，`https://www.youtube.com/watch?v=AJdEqssNZ-U`），简介：「Why is it that one game plays great and another, similar game feels terrible?」。樱井政博《Eight Hit Stop Techniques》（2022-12-09，S05，`https://www.youtube.com/watch?v=tycbMSjDDLg`）讲 Smash Bros. Ultimate 的 8 种命中停顿手法。
- **要点 `[网页摘要 2026-12-21]`**：Vlambeer 的做法是「每次开火都给一点震动/后坐/停顿/音高变化」，幅度小、衰减快、方向与动作一致；樱井把 hit stop 按强度/时长/对象分成数类，并强调停顿要「短到不打断操作节奏」。
- **迁移**：本项目的显示分辨率是 640×360 RT（窗口 1280×720 为 2× 最近邻），**1 个 RT 像素 = 窗口 2 px**。所以「微震」在 RT 坐标里应是 `ceil(amp)=1.0 RT px`、12–18 帧（200–300 ms）指数衰减、只在表现时钟上偏移相机偏移量（不写 `PixelCamera` 持久状态，不改世界坐标）；重神力（点燃/闪电/陨石/地震）用 2 RT px，轻神力（降雨/治愈/投放）用 0–1 RT px；`减少动效` 时归零（FHE-T19）。

### 1.3 原则 P3：0.1 s / 1 s / 10 s 三阈值与进度条

- **来源**：Jakob Nielsen《Response Times: The 3 Important Limits》（1993-01-01，S07，`https://www.nngroup.com/articles/response-times-3-important-limits/`）；Katie Sherwin《Progress Indicators Make a Slow System Less Insufferable》（NN/g，2014-10-26，S08，`https://www.nngroup.com/articles/progress-indicators/`）。
- **原话锚点（S07）**：「0.1 second is about the limit for having the user feel that the system is reacting instantaneously… 1.0 second is about the limit for the user's flow of thought to stay uninterrupted… 10 seconds is about the limit for keeping the user's attention focused… percent-done progress indicators should be used for operations taking more than about 10 seconds」。
- **原话锚点（S08）**：「wait animations… explain >1 s response times」「looped animation: use only for fast actions… percent-done indicators… reserved for actions that take between 2–10 seconds」「If the result will take more than 10 seconds to appear, you should also show users an estimate」。
- **迁移**：① 神力施放的回执/粒子必须落在第 1 档（≤0.1 s，即 ≤1 tick 或立即的本地预测反馈）；② 1024² 生成在 release 实测约 695.5 ms（`V0_PLAYABLE_SLICE.md` §2.1），落在 0.1–1 s 之间——已够快到「可以不给进度条」，但**给了更安心**且 FHE-T02 要求 Loading 不冻结；③ 2×/5× 后世界跟随、读档等 >1 s 的操作必须有进度/占位，>10 s 才给 ETA；④ S07 的「loop 动画只用于 1 s 内快动作」提醒我们：Loading 的 17 步文本轮换必须**真实反映步骤**（现在 `03_loading.png` 的 `STEP 9/17 CLIMATE` 已做到），不要做成假的循环动画。

### 1.4 原则 P4：WorldBox 的观感拆解——「密集的小东西 × 大场面 × 即时着色」

- **来源**：Steam 商店页《WorldBox - God Simulator》（S12，`https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/`，2026-12-21 访问）；Steam 公告：2025-06-12《Monoliths have awakened! Update 0.50.5 is live!》、2025-09-11《0.51.0 - ArmyBox》、2026-06-07《Dev Update: Meta Control and ChessBox》（Steam News API appid 1206560）；官方 Trailer 2021-01-02（S12b，`https://www.youtube.com/watch?v=9RzAgcnK-fU`）；Wikipedia《WorldBox》（S25）。
- **原文锚点**：Steam 商店页描述「WorldBox is the ULTIMATE god simulator and sandbox game. A petri dish for your fantasy civilizations. Create your own world or destroy it using many powers. Watch civilizations grow, form kingdoms, colonize new lands, sail to far continents, wars to ignite, empires to fall and towns to burn!」；2025-06-12 公告列出「Subspecies / Genes / Languages / Religions / Families / Tons of new powers / New sounds / Ages upgrade / Graphs / Unit possession / New biomes / Walls / New illustrations / Easter eggs」；2025-09-11 公告「Armies are now a meta object: favorite, select, and overview them! Captains now rally troops more effectively {gif}{gif}」；2026-06-07 公告「some sneaky gifs from the upcoming update!」。
- **拆解 `[归纳]`**：
  1. **像素密度极高且每格都在动**：地图上同时有几百个 1–2 px 的小人、火、烟、炮弹、尘埃——「活」的第一观感来自**同屏运动像素的数量**，不是单体美术精度。
  2. **每个神力有专属的颜色签名与粒子签名**：雨=蓝白斜线+水花，火=橙红+黑烟，闪电=白闪+折线，核弹=白闪+冲击波环+蘑菇云（本项目 ART-13 已规划同款：火苗 4/火星 4/烟 6/焦土 2、闪电/陨石「预警 2/爆炸 6/冲击波 4」）。
  3. **战争/火焰自带「烟火」**：开火即火花、建筑冒出烟柱——这是玩家愿意截图分享的画面。
  4. **更新公告 = 大量 GIF**：WorldBox 团队把「动图能一眼看懂」当成发布语言，说明其卖点高度依赖**短时动态表现**。
  5. **镜头永远看向事件**：Taiga/WorldBox 的「大事件镜头跟随」在玩家社区是默认期望 `[待验证]`。
- **迁移**：V0 不可能同屏几百个带粒子的实体的前提下，用**环境粒子**补「运动像素密度」：萤火虫/炊烟/飘叶/雨丝/火星/水波六类**零模拟成本**的表现层粒子（`hash(world_seed, cell, tick_bucket, salt)` 确定性生成），把静止的画面「填满动的东西」。

### 1.5 原则 P5：RimWorld 的 storyteller 与 Learning helper——「先给故事，再给课」

- **来源**：Steam 商店页《RimWorld》（S13，`https://store.steampowered.com/app/294100/RimWorld/`）：「A sci-fi colony sim driven by an intelligent AI storyteller. Generates stories by simulating…」；YouTube GDC 2017《RimWorld: Contrarian, Ridiculous, and Impossible Game Design Methods》（上传 2019-05-16，S13b，`https://www.youtube.com/watch?v=VdqhHKjepiE`）简介：「defined RimWorld not as a game, but as a story generator, and how forcing the team into this frame of mind opened up entirely new mechanisms for creating compelling play」；RimWorld Wiki《AI Storytellers》（S13c，`https://rimworldwiki.com/wiki/Storyteller`）；RimWorld Wiki《Learning helper》（S14，`https://rimworldwiki.com/wiki/Learning_helper`）；Steam 公告 2026-10-21《Pick your storyteller!》（S13d）；Wikipedia《RimWorld》（S13e）。
- **原文锚点**：RimWorld Wiki Storyteller 页面：「The player must choose either Cassandra Classic, Phoebe Chillax, or Randy Random to act as their "unseeable God." They will periodically create events for your colony… The AI Storyteller does not have an in-game body, location, or manifestation」；Learning helper 页面：「Learning helper sits in the top right of the screen. If something happens relating to a concept the player hasn't learned, that lesson will be activated and shown on the learning helper」。
- **要点 `[归纳]`**：① 玩家 POV 里 RimWorld 的开局是「3 个人 + 一个讲述者」——**第一分钟就有名字、有性格、有故事**；② 教学不靠前置弹窗，而挂在「事件发生」上（Learning helper 事件驱动）；③ 讲述者给玩家的是**节奏**而不是任务。
- **迁移**：新世界盒 V0 没有完整 storyteller（I-05 的 Director 是 V1 后），但**「事件驱动的课」可以零成本做**：当玩家第一次点开一个人、第一次看到火、第一次降雨、第一次有人死亡时，左下提示条/右侧一行小卡给一句对应的「他为什么这样 / 发生了什么」；不强塞 12 步教学。`WorldCreated`、`PersonDied` 等事件进编年史时**必须带名字与地名**而不是 `PERSON #39`。

### 1.6 原则 P6：Rain World 的「活感」= 不依赖玩家的生物 + 会失败的 AI + 程序化动画

- **来源**：Wikipedia《Rain World》（S15，`https://en.wikipedia.org/wiki/Rain_World`，2026-12-21 取全文）；GDC 2016 Animation Bootcamp《The Rain World Animation Process》（YouTube 上传 2017-07-15，S15b，`https://www.youtube.com/watch?v=sVntwsrjNe4`）；AI and Games Conference 2024《Rain World: An AI Post-Mortem》（YouTube 上传 2025-04-24，S15c，`https://www.youtube.com/watch?v=7wZmOEovSdc`）简介：「In Rain World, we used AI as an fundamental building block for our core game loop. The game is essentially about interacting with AI and AI agents interacting with each other.」
- **Wikipedia 原文锚点**：「The two-man team intended to simulate a unique, realistic ecosystem, in which creatures act independently from the player and perpetually roam the environment. Rain World uses real-time procedural animation and conveys much of its narrative through environmental storytelling, adopting an adaptive low-fi and electronic soundtrack.」；「Primate described procedural animation as a necessary factor to Rain World's natural and "believable" ecosystem. It allowed the game's artificial intelligence to create unintentional behaviors like creatures appearing "frustrated" when failing to hunt the slugcat, personifying them.」；「Enemies perpetually and dynamically wander without a set path… some players became more or less interested in the game based on how lucky they were with enemy behavior.」；Downpour DLC 的 Safari mode「allows the player to spectate the ecosystem and control any living creature」。
- **要点 `[归纳]`**：Rain World 的「活」不是画面最精细，而是**每个生物有自己的意图，且意图会失败**——失败的动作（扑空、够不着、被困）比成功的动作更像生命。
- **迁移**：① 观察器的「原因/目标」里必须允许出现**失败与重试**（`V0_PLAYABLE_SLICE.md` §1.4 提「失败理由→下一步」）；② 首屏 3 秒内要有**一次不完美的小动作**（比如小人走到河边蹲下、起身空手返回），而不是原地待机；③ 远景时用「群体代理」也保持运动（鸟群/鱼影/烟），这是「不操作 60 秒世界也在变」的直观保证（试玩 Q3）。

### 1.7 原则 P7：星之海 / 星露谷的像素光照——「发光要像从像素里长出来」

- **来源**：Wikipedia《Sea of Stars》（S16，`https://en.wikipedia.org/wiki/Sea_of_Stars`）开发段原文：「As sun and moon-based magic was a large part of the story, Sabotage felt that it was important to have lighting effects integrated into the game, and so spent the first six months of development creating dynamic lighting capabilities that appeared visually consistent with the pixel art.」；Steam 页《Sea of Stars: Sunset Edition》（S16b）；Escapist 纪录片《The Making of Sea of Stars》（2023-08-15，S16c，`https://www.youtube.com/watch?v=NvsDBAcKFDw`）。Wikipedia《Stardew Valley》（S17，`https://en.wikipedia.org/wiki/Stardew_Valley`）：「Barone spent five years developing the game before its official release. He was the sole developer of the game, including all of its pixel art, music and sound effects.」；评论摘录「described the visual atmosphere, particularly the lighting effects, as magical」。
- **要点 `[归纳]`**：① 像素光照的难点不是「有光」，而是**光与像素画风一致**——低分辨率、色阶受限、暖冷对比明确；② 星露谷证明了**单人也能做出「按季节/天气/时段变化的氛围」**，因为环境色偏是系统化复用而非逐帧手绘。
- **迁移**：本项目的 `SunState` 关键帧（黎明冷紫 `#6a5a7a` + 暖橙 `#ffb880`；白昼 `#ffffff`；黄昏 `#8a5a6a` + `#ff9a5a`；夜晚 `#2a3a6a` + 月光 `#8fa8d8`）与 ART-11 的「夜景发光像素 ≥ 同位置环境 1.8×」（`EMISSIVE_NIGHT_MIN_RATIO = 1.8`，`lighting.rs:34`）就是这条原则的规格化。**V0 先做 CPU 乘色版**，V1 再上 WGSL 单 pass。

### 1.8 原则 P8：Show, don't tell——隐形教学与「事件驱动的帮助」

- **来源**：GMTK《Half-Life 2's Invisible Tutorial》（2015-01-26，S19，`https://www.youtube.com/watch?v=MMggqenxuZc`）；GMTK《Can we Improve Tutorials for Complex Games?》（2021-05-31，S20，`https://www.youtube.com/watch?v=-GV814cWiAw`）；GDC 2017《From Rational to Emotional: Designs that Increase Player Retention》（Epic 的 Jim Brown，上传 2017-04-03，S21，`https://www.youtube.com/watch?v=_Hjm9LLSICg`）；《ThursDev: First Time User Experience》（2017-10-05，S22，`https://www.youtube.com/watch?v=Ti9eXM7tvm4`）；GMTK《How to Keep Players Engaged (Without Being Evil)》（2018-04-06，S23，`https://www.youtube.com/watch?v=hbzGO_Qonu0`）；Dwarf Fortress Wiki《Legends》（S18，`https://dwarffortresswiki.org/index.php/Legends`）。
- **原文锚点**：S20 简介「Games in complex genres, like strategy and simulation, can be really hard to learn. So are there ways to make the tutorials for these games more enjoyable and more effective?」；S18 Legends：「players can view maps, histories of each civilization and any figure who has lived or died in the generated world… A list of all historical events in chronological order… battle reports from various wars, or… megabeasts amongst the peasants.」
- **要点 `[归纳]`**：① 复杂模拟游戏的教学「第一次成功体验」要**先于**文字说明——先让玩家撞见一件事，再解释它；② DF 的 Legends 之所以迷人，是它把每个小人物的一生（出生/死亡/战绩）变成可读清单；③ 首因效应：前几分钟的情绪（好奇、掌控、惊喜）决定玩家是否愿意给复杂系统第二次机会（S21/S22）。
- **迁移**：ONB 提示卡（V0 仅做最少提示）的文案优先写「**你刚才看到的那件事是什么**」而不是「请点击 X」；观察器要能一句话说出「他是谁、在干嘛、为什么」，这就是 V0 的「Legends 入口」。

### 1.9 原则 P9：确定性固定步长与表现时钟分离

- **来源**：Glenn Fiedler《Fix Your Timestep!》（2004-06-10，S09，`https://gafferongames.com/post/fix_your_timestep/`）；Bevy `bevy::time::Fixed` 文档（S10，`https://docs.rs/bevy/latest/bevy/time/struct.Fixed.html`）。
- **原文锚点（S09）**：「accumulator += frameTime; while ( accumulator >= dt ) { integrate( state, t, dt ); accumulator -= dt; t += dt; } render( state, … )」「spiral of death… when your physics simulation can't keep up with the steps it's asked to take」；**原文锚点（S10）**：「The fixed timestep clock advances in fixed-size increments, which is extremely useful for writing logic (like physics) that should have consistent behavior, regardless of framerate… This schedule is run a number of times between PreUpdate and Update according to the accumulated overstep() time divided by the timestep()… may run 0, 1 or more times during a single update」。
- **迁移**：本项目已经是「逻辑 tick（10 Hz）与表现帧解耦」：`app_shell.rs:589` `advance_realtime(dt_secs)` 用 `TickClock` 把帧时间累加为 tick 数；`wb_render::anim` 以 `DISPLAY_CLOCK_CAP = 4.0` 封顶显示时钟。**所有 juice 元素（粒子、微震、toast 滑入、色偏缓动）必须只读「逻辑 tick + 表现时钟」，绝不读墙钟或线程 RNG**（与 ART-14 C 类「确定性：禁线程 RNG/系统时钟；`hash(seed,id,index,salt)`」一致）。无头截图脚本（`headless.rs:199` `run_headless_with`，`TourStep::WaitTicks` 显式推进）因此能逐像素复现每一帧特效。

### 1.10 原则 P10：像素光照/后处理的轻量实现路径

- **来源**：`bevy_light_2d`（GitHub，`https://github.com/jgayfer/bevy_light_2d`，MIT，2026-12-21 访问：320 stars、165 commits，「General purpose 2D lighting for the Bevy game engine」）；Lospec《Pixel Art Tutorials》索引（S24，`https://lospec.com/pixel-art-tutorials`，含 shading / colors / animation / tiles / dithering 等标签）；Bevy Fixed 文档（S10）。
- **迁移**：V0 走 CPU（640×360 RT 只有 230,400 像素，做一次乘色/调色板查找成本极低，§4.2 推算 <0.5 ms `[推算]`），不引入新依赖、不触发 `bevy_view` 默认门禁（D49）；V1 才考虑把 `wb_render::shaders::LIGHTING_SHADER`/`WEATHER_SHADER`（`shaders.rs:15`、`:17`，`include_str!("../shaders/*.wgsl")`）真正接进 Bevy 或 `bevy_light_2d` 式点光。

### 1.11 原则 → 本项目映射总表

| # | 原则 | 代表来源 | 外部证据强度 | 对本项目 V0 的落点 |
|---|---|---|---|---|
| P1 | 即时、夸张、可预期的响应（Juice） | S01/S02/S06；反方 S03 | 高（GDC 经典 + 多方转述） | C-06 神力六件套、C-11 选中/悬停、C-13 数字微动效 |
| P2 | 微震/命中停顿短、定向、可关 | S04/S05 | 中（演讲摘要） | C-06/C-12（≤2 RT px、减少动效归零） |
| P3 | 0.1 s / 1 s / 10 s 阈值 + 进度条 | S07/S08 | 高（数十年可用性研究） | 神力回执 ≤1 tick；Loading 进度；C-05 加载页 |
| P4 | 密集运动像素 × 神力颜色/粒子签名 | S12/S12b/S25 | 中（商店页/公告/预告） | C-03/C-14 环境粒子与天气、C-06 各神力签名 |
| P5 | 故事生成器 + 事件驱动的 Learning helper | S13/S13b/S14 | 高（官方页 + 维基 + GDC） | C-08/C-09/C-16 人味文本；ONB「刚发生了什么」卡 |
| P6 | 不依赖玩家的生物、会失败、程序化动画 | S15/S15b/S15c | 高（维基全文 + GDC + 会议） | C-04/C-10 首帧动作与一生故事；观察器失败/重试 |
| P7 | 像素一致的光照与色偏 | S16/S17 | 高（维基开发段 + 评论） | C-01 四时段色偏、C-02 火光/点光 |
| P8 | Show, don't tell；Legends 式可追一生 | S18/S19/S20/S21/S22/S23 | 高 | C-10 观察器一生故事；C-16 重要时刻卡 |
| P9 | 固定步长 + 表现时钟分离 | S09/S10 | 高（权威文档） | §5 合规分析；`FxDirector` 只吃 tick/display_time |
| P10 | 轻量像素光照路径 | S10/S11/S24 | 中 | V0 CPU 乘色 → V1 WGSL/点光 |

---

## 2. 本项目现状：第一屏「冷感」诊断（证据均来自 main `785dd4d` 截图与源码）

> 证据路径均相对 `E:/新worldbox项目调查/game`。截图来自 `tests/screenshots/`（`01`–`10`）与 `tests/screenshots/v0_12_*.png`。这些是只读观察，不代表最新 main 的全部行为；若分支已改以最新为准。

### 2.1 截图里玩家实际看到的（逐张）

| 截图 | 玩家看到 | 冷感点 |
|---|---|---|
| `tests/screenshots/01_main_menu.png` | 深青底 + 星点 + 像素标题「NEW WORLD BOX / A LIVING WORLD SIMULATION」+ 4 个按钮 + `NO SAVE FOUND` + `V0.1 FIRST SCREEN` | 纯文字海报，**没有任何世界画面/活物/光**；副标题下的「A LIVING WORLD SIMULATION」没有视觉证据 |
| `tests/screenshots/02_new_world.png`（未贴图，脚本输出） | 种子/尺寸/风格表单 | 无生成预览缩略图（UI-SCR-03 的「生成预览/生境缩略」未做） |
| `tests/screenshots/03_loading.png` | 「GENERATING WORLD / SEED 3271 SIZE 1024 STYLE WATERSHED」+ 进度条 + `STEP 9/17 CLIMATE` + 8 个小方块 + TIP 一行 | 有真实步骤名（好），但**没有画面渐现**、没有「正在长出一块大陆」的意象；8 个方块像调试指示 |
| `tests/screenshots/04_world_hud_z1.png` | 顶栏 `WORLD 3271 / SEED 3271 / 1024 WATERSHED`、`Y1 SPRING D8 03:00`、`1X T30`、`POP 48 / ENT 999 / DC 3`；地图满屏亮绿草地 + 树 + 小人 + 少量黄点；toast `WORLD READY SEED 3271`；底栏键位提示与速度条 | **顶栏 03:00 但画面是正午**（无昼夜色偏）；满屏同一种草地绿、**无地形层次/阴影/水**（相机落在内陆）；小人是纯色块风，缺「动作感」；顶部居中 toast 挡住世界中央 |
| `tests/screenshots/v0_12_02_observer.png` | 右侧 360 宽观察器：`NAME —`、`ID #1`、`SEX MALE`、`AGE 26 Y ADULT`、`ACTION WALKING`、`REASON —`、`TARGET —`、`HEALTH 20%`、`MOOD 500/1000`、`POS 296,35`、`HOME HH #1`、`SETTLE SET #1` + 5 条需求条 + `LOCATE/FOLLOW` | **没有名字**（`NAME —`）、**没有原因**（`REASON —`）、**没有目标**（`TARGET —`）——FHE-T11/V0-P07 首屏七问里三问是空的；`PERSON #1` 这种编号毫无「人味」 |
| `tests/screenshots/v0_12_03_chronicle.png` | `CHRONICLE (39)` + 分栏 ALL/LIFE/WORLD/DISASTER + 一列 `Y1 AUTUMN D10 23:54 LIFE DEATH / PERSON #39 DIED`、`LIFE FAMILY / PERSON #41 INHERITED` | 全是**英文裸 ID 模板**，且 39 条里大半是同一类 `DIED`；没有出生、没有「初火界」、没有「世界被创造」的开篇条目；玩家读不出故事 |
| `tests/screenshots/v0_12_04_powers.png` | `POWERS (12) V0 SUBSET 12 / CONTENT PENDING`、12 个神力按钮（SPAWN PERSON、RAIN、FIRE、LIGHTNING、EARTHQUAKE、VOLCANO、TSUNAMI、HEAL、HARM、FUND、MEDIATE、UNDO）、详情 `RAIN: BRING RAIN OVER AN AREA (V0-07 PENDING) / SELECT POWER / CLICK LAND TO PREVIEW (CAST: V0-07 PENDING)`、世界里有青色预览圈 + `RAIN: LAND OK` | **预览圈已存在**（`UiFrame::ring`，`ui/mod.rs:755`），这是好基础；但**没有可施放的神力、没有回执/粒子/微震/编年史一行**，详情文字直接暴露开发状态 |
| `tests/screenshots/v0_12_06_paused.png`、`v0_12_05_save.png`、`v0_12_01_hud.png`、`v0_12_07_minimap_overview.png` | 暂停徽标、存档面板、HUD、小地图 | 面板齐全（V0-12 已合），属**能力就位但表现未打磨** |

### 2.2 源码层面「能力已存在、未被消费」的清单

| 已有能力 | 落点（文件:行） | 现在谁在消费 | 第一分钟魔法需要它做什么 |
|---|---|---|---|
| 四时段光照采样 `SunState::at_phase(phase)` | `crates/wb_render/src/lighting.rs:325`（`PhaseSample` 在 `:207`） | 仅 `wb_app/src/lib.rs:708` 构造 `LightingUniforms` 放进 `WorldScene.lighting`，**CPU 合成路径 `raster.rs:315` 未读** | 按 `tick % DAY_TICKS`（`DAY_TICKS = 240`，`lighting.rs:22`）取 `ambient`/`sun_color`，对 RT 乘色 |
| `apply_lighting(albedo, light, emissive, gain)` | `lighting.rs:558` | 仅测试 | 同一函数用于 CPU 合成，保证「V0 CPU 版」与「V1 WGSL 版」同公式 |
| `palette::BAYER_4X4`、`FLASH_DURATION_MS=100` | `palette.rs:125`、`:120` | 仅测试 | 神力的「闪白」/夜空抖动过渡/受击闪白 |
| `wb_render::anim` 显示时钟（`DISPLAY_CLOCK_CAP`） | `anim.rs:29` | `AnimPlayer` | 粒子/微震/toast 滑入的表现时钟 |
| `world_clock(tick)` | `wb_app/src/ui/mod.rs:109` | 顶栏时间显示（`app_shell.rs:1068`） | 导出 `day_phase(tick) -> f32` 供色偏使用（不新造第二套时钟） |
| `PowerPreviewVm` + `UiFrame::ring` | `ui/mod.rs:447`、`:755` | 神力面板预览圈 | 已有预览圈，只需加「预期效果数字/颜色语义/松手即执行」 |
| toast 队列（同屏 3、30/60 tick、去重 50 tick） | `wb_app/src/ui/toast.rs:9-17`；绘制 `hud/toast.rs:10` | 回执/通知 | 加类别图标/色彩语义/滑入淡出（表现时钟） |
| `EventLog`/`ChronicleIndex`（`wb_sim::story`） | `wb_sim::story`（已合） | 编年史面板（`panels/chronicle.rs`） | 文本模板改人话（C-09）、个人事件按人过滤（C-10） |
| 帧合成：`render_world_rt` → `bake_ui_frame` → `composite_alpha` → `upscale_nearest` → `encode_png_rgba` | `raster.rs:315/:143/:383/:365/:461`；`headless.rs:28-56` | 无头截图路径（与窗口 Bevy 路径**同一状态机**，`tour.rs` 头注释） | 后处理插入点：`render_world_rt` 返回 RT 后、`composite_alpha` 前 |

> **关键观察**：`wb_app/src/raster.rs:315` 的 `render_world_rt` 目前只做「缩略图采样 + `blit_instance`」，没有任何全屏调色/粒子/后处理；`headless.rs:44` 直接拿它的返回值与 UI 合成。这意味着**只要在 `render_world_rt` 之后加一个纯函数 `post_process_rt(&mut rt, rw, rh, &FrameFx)`，窗口路径与无头截图路径就能同时获得色偏/粒子/微震，并天然逐像素确定**（`[推断]`，需在实现时核对 Bevy 窗口路径是否复用同一函数——D49 后默认构建走 CPU 路径，`bevy_view` 为可选 shell）。

### 2.3 「冷感」问题清单 J-01…J-14

| ID | 玩家看到的问题 | 证据 | 根因 | 违反/拖累 | 对应增强 |
|---|---|---|---|---|---|
| J-01 | 深夜 03:00 画面是正午亮绿 | `04_world_hud_z1.png`；`raster.rs:315` 无色偏 | `SunState` 未被 CPU 路径消费 | V0-P05、FHE-S1「四时段色调」、ART-11 | C-01 |
| J-02 | 满屏单一草地绿，无层次/阴影/水 | `04_world_hud_z1.png` | 相机落点+无地形明暗/Vignette+无环境粒子 | V0-P03、FHE-S1「≥8–12 类生境可辨」 | C-01、C-04、C-14 |
| J-03 | 观察器 NAME/REASON/TARGET 为「—」 | `v0_12_02_observer.png` | `Person` 无姓名（G-09）；`action/reason/target` 未导出到视图 | V0-P07、FHE-T11、试玩 Q4 | C-08 |
| J-04 | 编年史 `PERSON #39 DIED` 裸 ID 英文 | `v0_12_03_chronicle.png` | 模板未本地化/未带姓名地名；事件生产者只写 LifeEvent 原始字段 | V0-P09、FHE-T08、试玩 Q5 | C-09、C-08 |
| J-05 | 神力无法施放（`CAST: V0-07 PENDING`） | `v0_12_04_powers.png` | V0-07 未合（内容/管线） | V0-P08、FHE-T05/T07、试玩 Q2 | C-06（依赖 V0-07 先行） |
| J-06 | 主菜单/加载页纯文字、无世界画面 | `01_main_menu.png`、`03_loading.png` | UI-SCR-01/02 仅最小实现 | FHE-S1「情感目标：好奇」 | C-05 |
| J-07 | 首帧只显示「WORLD READY」toast，无「世界醒了」瞬间 | `04_world_hud_z1.png` | 无淡入/无镜头落点动画/无开场标题 | FHE-T03、ONB-01「世界醒了」 | C-04、C-17 |
| J-08 | 顶栏数字无变化感（POP 48 → 49 无提示） | `hud/top_bar.rs` | 无数字滚动/浮字 | PLY-02「每次点击有回应」 | C-13 |
| J-09 | 昼夜无过渡（时间跳变时画面突变） | 同上 | 未做 1–2 s 缓动 | ART-11 | C-01 |
| J-10 | 无雨/火/烟/水花任何粒子 | `v0_12_04_powers.png` | V0-10 Fx 未接 | V0-P05/P08、ART-12/13 | C-03、C-14 |
| J-11 | 选中/悬停无高亮反馈（截图无选中环） | `v0_12_02_observer.png` | 选中环未画或仅 1 px | FHE-T11「悬停 80 ms 出提示条」 | C-11 |
| J-12 | 观察器只有「此刻」，没有「他是谁、从哪来、经历过什么」 | `v0_12_02_observer.png` | 无个人事件查询入口 | PLY-08/PLY-17、S18 Legends 对照 | C-10 |
| J-13 | 小地图/面板全英文（中文靠 L 键切换） | 各截图 | i18n 默认英文 key | FHE-S1「中文可读」 | C-09（文本层）、V1 全量 |
| J-14 | 世界没有「环境呼吸」：树不动、水不流、无萤火/炊烟 | `04_world_hud_z1.png` | 无环境粒子/风摆 | P4/P6「活感」 | C-03、C-14、C-20 |

---

## 3. 候选增强 C-01…C-18（10–20 条，逐条给落点/成本/合规/风险/验收/贡献）

> 统一约定：
> - **成本**：S（≤1 人会话/1 个薄片）、M（≤2 会话）、L（≥3 会话或需新管线）。均按 `AGILE_PLAY_PROTOCOL.md` §1.1 的 Appetite 口径 `[估算]`。
> - **确定性**：`✓` = 只读视图/表现层，不碰模拟、不改 `world_hash`、无墙钟/线程 RNG；`✓*` = 满足条件时 ✓（写明条件）。
> - **性能**：给「每帧/每 tick」估算（`[推算]`，未实测）；以 640×360 RT = 230,400 像素为基准。
> - **贡献**：对应 V0-Pxx / FHE-Txx / 试玩 Qx / ART-xx / UI-SCR-xx / PLY-xx。
> - **层级**：全部落 `wb_app`（L4）或 `wb_render`（L1 表现库，纯数据/纯函数）；**不得**让 `wb_render` 依赖 `wb_sim`/`wb_world`/`wb_save`（D38），**不得**让 `wb_app` 把表现状态写回 `GameSession`（D40）。

### C-01 四时段色偏 + 光照氛围后处理（CPU 版 `SunState` 消费）——V0 必做

- **玩家可见效果**：同一块地图在黎明是冷紫带暖橙边、白昼清亮、黄昏橙红、夜晚深蓝压暗且火光/窗灯亮出；顶栏时间从 `03:00` 走到 `12:00` 时画面颜色跟着走；时段切换在 1–2 s 内平滑过渡而不是跳变。
- **实现落点**：
  - `crates/wb_app/src/raster.rs` 新增 `pub fn grade_rt(rt: &mut [u8], w: u32, h: u32, g: &GradeParams)`（纯函数：对每像素 `albedo × light`，`light = ambient × sun_lerp`，可直接复用 `wb_render::lighting::apply_lighting` 的语义，但为 u8 路径做整数近似，避免 f32 逐像素开销）；
  - `crates/wb_app/src/ui/mod.rs` 加 `pub fn day_phase(tick: u64) -> f32 { (tick % DAY_TICKS as u64) as f32 / DAY_TICKS as f32 }`（复用 `wb_render::lighting::DAY_TICKS`，`lighting.rs:22`；不新造常数）；
  - `crates/wb_app/src/headless.rs:44` 之后、`bake_ui_frame` 之前调用 `grade_rt`；窗口路径（`bevy_view` shell）若独立合成，同样在 CPU RT 上调用；
  - 新增 `crates/wb_app/src/fx/mod.rs`（或 `post.rs`）集中放 `GradeParams`/`FxDirector`/`FrameFx`，避免继续膨胀 `raster.rs`（现 724 行）。
- **参数（设计初值，来自 `lighting.rs` `KEYS`）**：`phase∈[0,1)`；黎明 0.00–0.12 `#6a5a7a`/`#ffb880`；白昼 0.12–0.62 `#ffffff`/`#fff2d0`；黄昏 0.62–0.75 `#8a5a6a`/`#ff9a5a`；夜晚 0.75–1.0 `#2a3a6a`/`#8fa8d8`（月光强度 0.25）。V0 先只用 `ambient`（乘色）与 `sun_intensity` 做明暗压缩；不做方向光/法线。
- **成本**：S–M（纯函数 + 接线 + 4 张时段截图回归）。
- **确定性**：`✓`（`tick` 纯函数；无墙钟）。**性能**：230,400 像素 × 约 8 次整数乘移位 ≈ 0.3–0.6 ms/帧 `[推算]`；只在 RT 合成时做一次（30/60 FPS 下无压力），计入渲染帧预算而非模拟单步预算（模拟单步 P95 ≤4 ms 不受影响）。
- **风险**：① 过暗导致夜间看不清小人——用「夜景发光像素 ≥ 环境 1.8×」（`EMISSIVE_NIGHT_MIN_RATIO`，`lighting.rs:34`）+ 夜间上限压暗不超过 55% `[设计初值]`；② 与 UI 叠加顺序错误会把 HUD 也染蓝——必须**在 UI 合成前**只对世界 RT 乘色（`headless.rs:44` 之后、`composite_alpha` 之前）；③ 截图基线全量更新（一次性，预期内）。
- **验收**：`wb_app --screenshot-script v0` 在 `tick=12/120/180/230`（四个相位）各截一张，像素断言：夜间平均亮度 < 白昼 0.65×、夜间蓝通道 > 红通道、黎明/黄昏红通道 > 蓝通道；双跑 PNG `fnv1a64` 一致；`tests/screenshots/v0/` 入 4 张。
- **贡献**：**V0-P05**、FHE-T03、FHE-S1「四时段色调」、ART-11、试玩 Q3/Q10。

### C-02 点光与自发光（火光/营火/窗灯，CPU 版）——V1 做（V0 末可选）

- **玩家可见效果**：夜晚或黄昏时，火格周围 2–3 格有暖橙色光晕；火种聚落的营火/房屋窗在夜里亮；闪电瞬间照亮周围一圈。
- **落点**：`wb_app/src/fx/` 的 `grade_rt` 内加「点光数组」：从 `WorldView` 读取活跃火格/火源（`wb_render::lighting::PointLight::from_cells`，`lighting.rs:377` 已有）+ 光照选择 `select_lights`（`:397`）；CPU 每像素加 1–2 个邻近光源的 `1/(1+d²)` 衰减（只算屏幕内可见光源，上限 8 盏 `MAX_POINT_LIGHTS_LOW`，`lighting.rs:30`）。
- **成本**：M。**确定性**：`✓`。**性能**：每帧至多 8 盏 × 可见格→近似 0.5–1.0 ms `[推算]`；可在 `quality` 档关。
- **风险**：光晕「脏」会破坏像素风（星之海教训：光要与像素一致，S16）——用调色板内暖色（P 系列）做加色并 Bayer 抖动，不要真高斯模糊。
- **验收**：夜晚营火截图与无火对照：火周围 48 px 内平均亮度 ≥ 外围 1.8×；帧时间增量 ≤1.5 ms。
- **贡献**：ART-11（点光/夜景发光）、V0-P05 加分、FHE-S3「火烧起来」观感、试玩 Q10。

### C-03 雨/火粒子与天气视觉（V0 只做「雨 + 火 + 烟 + 火星」）——V0 必做

- **玩家可见效果**：降雨神力松手后 1 tick 内，云层压暗、蓝白斜雨丝（3 帧循环）+ 落点水花（4 帧）+ 涟漪（2 帧）+ 地面逐格变深（湿度）；点燃后火苗（4 帧）+ 火星（4 帧）+ 黑烟柱（6 帧）升起、焦土（2 帧）留下；远处可见烟柱。
- **落点**：`wb_app/src/fx/particles.rs`（新模块）：
  - 纯函数 `particle_frame(tick: u64, display_ms: u32, view_cam: &PixelCamera, weather: &WeatherView, fire_cells: &[Cell], seed: u64) -> Vec<Particle>`；
  - 粒子种类 V0 仅 5 类：`RainStreak`（屏幕空间，落在视口内；随 `hash(tick_bucket, i)` 抖动）、`Splash`、`Ember`、`Smoke`、`Flame`；
  - 颜色只用 `wb_render::palette` 内索引（ART-03 64 色约束），通过 `palette_rgb(index)`（`palette.rs:129`）取色；
  - 绘制插入 `render_world_rt` 的 `blit_instance` 之后（世界层，受 C-01 色偏影响→夜景里的雨更冷、火更亮）。
- **参数（初值，与 ART-12/13 帧数对齐）**：雨丝屏幕内上限 128 条（low 档）、每 tick 由 `weather.rain_intensity` 决定密度；火苗每火格 1 个 sprite（4 帧 @10 fps，`100 ms/帧`）；烟每 3 火格 1 柱（6 帧，向上 0.6 px/帧）；火星每火格 每 400 ms 产生 1 个（寿命 0.5 s）。
- **成本**：M（粒子纯函数 + 5 类绘制 + 截图）。**确定性**：`✓`（全部由 `tick`/表现时钟与 `hash(seed,…,salt)` 决定，ART-14 C 类）。**性能**：≤300 粒子 × 精灵 blit ≈ 0.1–0.3 ms/帧 `[推算]`。
- **风险**：① 粒子位置若用墙钟会在无头截图与窗口路径产生差异——必须只用 tick/累加表现时钟；② 与地形层 z 序错误（烟应在树后/建筑后还是前）——V0 统一画在世界层之上、UI 之下；③ 粒子颜色越出 64 色板（用 `palette_rgb` 强制）。
- **验收**：施放雨：`tick+1` 截图与 `tick` 截图 diff 像素 > 0.5% 且全部在雨区内；`--audio-null`/双跑 `fnv1a64` 一致；`FxEvent` 日志与粒子数一致；ART-12 帧数表断言。
- **贡献**：**V0-P05/P08**、FHE-T05「5 tick 内可见后果」、FHE-T07、ART-12/13、试玩 Q2/Q3。

### C-04 首帧 3 秒钩子（开场镜头落位 + 「世界醒了」开场 + 首帧动静）——V0 必做

- **玩家可见效果**：点击「开始」→ Loading 进度条走到 100% → 画面**从暗渐亮（0.4 s）**，镜头在 1.2 s 内从「略高一点的中景」平滑落到河谷最近的一户火种旁（≥16 px/格），同时顶部浮出世界名「初火界 · 第 1 年 春」并在 3 s 内淡出；3 秒内屏幕上至少有 2 个人在动（走/采集/生火）、有炊烟/鸟影在动；不弹任何模态。
- **落点**：
  - `wb_app/src/tour.rs` 已有 `FocusSettlement { zoom }` 与 `SetView` 步骤（`tour.rs:39-60`），默认开局镜头调用它并**在 `World` 屏入场动画里插值** `PixelCamera` 中心（`crates/wb_render/src/camera.rs` 的 `PixelCamera` 已支持 `zoom_by`/`pan_screen`）；
  - `wb_app/src/screens/mod.rs` `WorldHudScreen` 或 `app_shell.rs` 增加 `IntroAnim { t_ms: u16, kind: WorldAwake }`（表现层状态，1.2–3 s，可被任意输入跳过）；
  - `wb_app/src/fx/overlay.rs`：`draw_world_title(rt, "初火界", "第 1 年 · 春")` 用像素字体 + 淡入淡出。
- **成本**：S–M。**确定性**：`✓`（入场动画用表现时钟 `display_ms`，截图脚本 `WaitFrames(n)` 显式推进；双跑一致）。**性能**：忽略不计（一帧一次文本 blit）。
- **风险**：① 镜头落点若落在海/雪地/无人区，反而更冷（FHE-S1 失败信号）——加断言「落点 3×3 格内 ≥1 名活人、地表非水」；② 动画久等于「玩家不能操作」——任何输入立即结束入场动画，且入场期间模拟照常推进；③ `--screenshot-script` 的确定性：必须等 `IntroAnim` 结束再截首屏图（脚本加 `WaitFrames(72)`）。
- **验收**：`fhe_first_frame.png`：进入世界 3 s 内（脚本 30 tick）截图含 ≥2 名可见小人 + 标题文字；脚本内「首帧可辨动作」60 tick 计数 ≥1；无模态遮挡。
- **贡献**：**FHE-T03、V0-P03**、ONB-01「世界醒了」、试玩 Q1/Q10。

### C-05 开场世界生成进度条观感（Loading 封面 + 画面渐现 + 阶段小插画）——V0 必做

- **玩家可见效果**：Loading 页不再是 17 行纯文字：左侧/上方是按阶段切换的**像素风「创世小景」**（用 6–8 张 64×64 像素小图标或程序化几何拼出：种子→大陆轮廓→河流→气候→植被→聚落→「世界醒了」），进度条有分段刻度（17 段按真实权重，如 gen 各步耗时 `params_step_ms`，`app_shell.rs:1318` 已有 17 步耗时数据），下方一行随步骤切换的**人话阶段名**（如「正在雕刻山脉…」「正在播种森林…」），以及「按 Esc 取消」。
- **落点**：`wb_app/src/screens/mod.rs` `LoadingScreen`（`:289`）改为消费 `LoadingVm` 里新增的 `step_index/step_count/step_label/elapsed_ms/tip`；`app_shell.rs` `tick_loading`（`:442`）已分步推进，只需把当前步骤中文名与提示暴露给 VM；**不**在 UI 线程做任何生成计算（沿用现有分帧作业模型，遵守 UI ≤1 ms/帧）。
- **成本**：S（改 `LoadingScreen` 绘制 + 文案表；插画可先用程序化几何/现有 `atlas_ui` 图标，不新画资产）。
- **确定性**：`✓`（只读加载状态；进度节流 125 ms 保持）。**性能**：UI 预算内。
- **风险**：① 进度条若「假进度」（与真实步骤无关）会伤信任——必须绑定真实 `step_index/17`；② 1024² 生成 ~700 ms，进度条跑得快，动画不能拖慢完成判定；③ 不要引入新的 II 级资产依赖——先用 `assets/ui/atlas_ui.*`（D46 单一真源）。
- **验收**：截图 `03_loading.png` 更新：显示分段刻度 + 中文阶段名 + 小景；加载期间连续帧间隔 ≤33.3 ms；`Esc` 可取消（回到主菜单）。
- **贡献**：**FHE-T02、UI-SCR-01**、S07/S08 进度条原则、试玩 Q1。

### C-06 神力施放即时反馈「六件套」：预览圈 → 回执 → 粒子 → 微震 → toast → 编年史一行——V0 必做（V0-07 落地后第一时间接）

- **玩家可见效果**（以「降雨」为例，逐拍）：
  1. **选中**（悬停/点底栏）：光标进入世界时出现预览圈（已有 `UiFrame::ring`）+ 圈内半透明色（雨=青蓝、火=橙红、闪电=黄白）+ 一行预览信息「降雨 · 半径 6 格 · 影响 21 格 · 浇灭 2 处火」；非法落点（海/冷却中/太远）→ 圈变 `#ff3b30`（P60）+ 原因「不能落在水面」。
  2. **松手（≤1 tick）**：`Receipt::Applied` 回流 → **圈心扩散一个 2 帧冲击环（0.25 s）** → toast「降雨」+ 轻量数字浮字「-2 火」(可选) → 音效 cue（V0 可 null）。
  3. **0–0.3 s**：微震 0–1 RT px（雨如此，点燃/闪电 2 RT px）、闪电时全屏 1 帧白闪（`FLASH_DURATION_MS=100` 的残留亮度）。
  4. **0–1.5 s**：粒子（C-03）+ 地面湿度变深 + 火被浇灭/焦土变泥。
  5. **≤1 tick**：编年史写入一行「第 1 年 春 8 日 03:00 · 初火界河谷降下第一场雨，浇灭了 2 处火」。
  6. **拒绝也有戏**：非法点击不震不粒子，只红圈 + toast 原因 + `ui_refuse` 音效；**绝不**出现「点了没反应」。
- **落点**：
  - `wb_app/src/fx/mod.rs`：`FxDirector { rng_seed: u64, shakes: VecDeque<Shake>, rings: Vec<Ring>, flashes: Vec<Flash>, floats: Vec<FloatText> }`；`on_receipt(&Receipt, tick, display_ms)` 生成对应效果；**只读 `Receipt`/`Fact`/`FxEvent`**；
  - `wb_app/src/app_shell.rs` 在 `click_world` 收到回执处调用 `fx.on_receipt`（现有 `UiAction::PowerSelect` 测试在 `app_shell.rs:1766` 附近可作接线参照）；
  - 相机微震：在 `render_world_rt` 调用前给 `camera` 加 `shake_offset()`（`PixelCamera` 的临时拷贝或 `origin + (dx,dy)` 整数像素），**不改** `AppRuntime.camera` 本体；
  - toast：`wb_app/src/ui/toast.rs` 增加 `kind: ToastKind`（Info/Applied/Refused/Event）与可选 `icon`，`hud/toast.rs` 绘制图标与左色条（不改队列语义与 3 条上限）。
- **成本**：M（`FxDirector` + 六处接线 + 截图/断言；**依赖 V0-07 神力管线合入**）。**确定性**：`✓`（`Receipt`/`Fact` 来自模拟；表现只消费；震屏幅度由 `hash(power_id, tick)` 决定）。
- **性能**：`FxDirector::update` O(活跃效果) ≈ 10–30 项；绘制 ≤0.2 ms/帧 `[推算]`。
- **风险**：① 微震放在 RT 坐标而放大 2× 后变成 2 窗口像素——可接受但需在 1×/2× 窗口下看一遍；② 若神力回执延迟（命令队列跨 tick）玩家会感到「慢」——预览圈在客户端松手瞬间先给「预测环」，回执到达再给正式效果；③ 动画时长不可阻塞下一次操作；④ 闪电全屏白闪需遵守光敏安全（≤3 Hz、单次 ≤100 ms、强度 ≤ 20% 白）。
- **验收**：`--play`/脚本：选中雨 → 预览圈出现 tick 与点击 tick 差 ≤1；松手后 5 tick 内出现粒子像素 diff + toast + 编年史新条目（文本含「雨」）；非法落点：无粒子、无微震、toast 含原因、`world_hash` 不变；`Ctrl+Z` 后 toast「已撤销：降雨」（FHE-T12）。双跑截图一致。
- **贡献**：**V0-P08、FHE-T05/T07/T12、ONB-T22、试玩 Q2**、PLY-02「不空转」、ART-14。

### C-07 Toast 视觉升级（图标 + 语义色 + 滑入淡出；同屏仍 3 条）——V0 可做（顺手）

- **玩家可见效果**：toast 出现在右下、带类别小图标与左侧 2 px 色条（成功=玉绿 `#6fc7aa`、拒绝=珊瑚 `#ff3b30`、事件=鎏金 `#ffe9b4`、普通=深底），新 toast 从下方 8 px 滑入（表现时钟 120 ms），到期前 0.2 s 淡出；不再盖住屏幕正中的世界（现在是顶部居中，`hud/toast.rs:10` `TOAST_Y0 = 30`）。
- **落点**：`wb_app/src/ui/toast.rs`（加 `kind`）、`wb_app/src/hud/toast.rs`（绘制位置/动画）、`wb_app/src/ui/themes` 取色。
- **成本**：S。**确定性**：`✓`（动画用表现时钟；队列仍按逻辑 tick 到期）。**性能**：忽略不计。
- **风险**：① 位置改动会影响 `tester` 的命中/快照；② 不能破坏「不拦截点击」——toast 不加 `hit`；③ 无障碍：颜色 + 图标双编码（FHE-T19）。
- **验收**：截图：成功/拒绝两种 toast 颜色与图标可辨；同屏 ≤3；`TOAST_TICKS_NORMAL/HIGH` 单测保持通过。
- **贡献**：UI-SCR-15、FHE-T07、ART-19（图标）。

### C-08 人名系统与「人话原因」（首屏七问补齐 NAME/REASON/TARGET）——V0 必做

- **玩家可见效果**：点开任意小人，面板顶部是「**石禾 · 农夫 · 26 岁**」而不是 `PERSON #1`；`动作：走向河湾的浆果丛`、`原因：饿了（需求 23/100），最近的成熟浆果丛在 14 格外的河湾`、`目标：采集浆果（约 9 秒后到达）`；悬停提示条「石禾 · 赶路 · 去摘浆果」；不出现「—」和 `PERSON #`。
- **落点**：
  - 姓名：`wb_sim::life` 的 `Person` 目前无姓名（G-09）。**归属讨论**：若把姓名放进模拟状态则进存档/哈希，需要 `wb_sim` 侧改动（不在本 idea 的表现层范围）；**V0 折中方案（表现层派生）**：`wb_app/src/ui/names.rs` 用 `hash(world_seed, person_id, salt)` 从内置字表（姓 32 × 名 32，中文 2–3 字）**确定性派生显示名**——同一存档/同一种子永远同名，不入存档、不改哈希；V1 再由 `wb_sim::life` 权威 `name` 字段替换（保留同一派生函数作为默认生成器，使读档前后名字一致）。
  - 原因/目标：由 `EntityView`/`ObserverView` 投影出的 `action`/`reason`/`target` 字段映射到中文模板表（`assets/ui/observer.ron` 或 `ui/i18n.rs`）；若模拟侧尚未导出，则以 `action`（WALKING → 「赶路」）为最小原因（「饿了，正去觅食」）并明确标「待 V0-06 补全」。
  - 悬停提示条：`app_shell.rs` 已有的悬停逻辑 + `ui/widgets.rs`。
- **成本**：S（表现层派生名 + 模板映射）；若由 `wb_sim` 权威落名则 M（需存档段变更，走 `[CONTRACT-CHANGE]`）。**确定性**：`✓`（派生名是 `hash(world_seed,id)` 纯函数；模板映射只读）。**性能**：O(1)。
- **风险**：① 派生名与未来模拟权威名不一致导致「读档换名」——提前把派生函数定为 `default_name(seed,id)` 并约定 V1 迁移时沿用；② 重名——字表 32×32=1024 组合，按 `id` 步进错开，重名率 `[推算]` 48 人时 <5%，可接受（V1 加 `id` 后缀「小/二」消歧）；③ 中文与英文界面都要有模板（`i18n.rs` 已有 `zh_cn`/`en` 两表，`ui/i18n.rs:115` 附近）。
- **验收**：观察器截图 NAME≠「—」、REASON≠「—」、TARGET≠「—」；同一 seed 两次进入同名；`world_hash` 双跑一致（证明名字不进模拟）；悬停 80 ms 内出提示条。
- **贡献**：**V0-P07、FHE-T11、试玩 Q4**、ONB-02/03、S13/S18 人味叙事。

### C-09 编年史「人话模板」与开篇条目（去裸 ID、去英文、按重要度着色）——V0 必做

- **玩家可见效果**：进入世界第一秒，编年史已有开篇条目「**第 1 年 春 1 日 · 初火界诞生了**」与「**火种在河谷点燃：3 户人家，6 位成人**」；之后每条是「第 1 年 春 8 日 03:00 · 石禾（26 岁）在河谷病逝」「石禾的遗物由长子石岩继承」「河谷降下第一场雨，浇灭 2 处火」；图标分栏（出生=绿、死亡=灰、神力=金、天气=蓝、灾害=红）；点一条 ≤3 次可定位。
- **落点**：`wb_app/src/panels/chronicle.rs`（已有分栏与定位按钮 `LOCATE`，`:235/:283`）+ 新增 `wb_app/src/ui/chronicle_text.rs`（或 `formatters.rs`）：`format_event(&HistoryEvent, &NameResolver, &Lang) -> String`；模板与词表放 `assets/ui/` RON 或 `i18n.rs`；`WorldCreated`/`WorldBootstrap` 条目由视图层在进入世界时从 `WorldView` 只读派生（不写模拟）。
- **成本**：S–M。**确定性**：`✓`（只读 `EventLog`/视图；文本不入模拟）。**性能**：O(条目数) 仅面板打开时。
- **风险**：① 缺事件类型时的兜底文案（不能显示裸 key）；② 死亡事件洪峰（截图里 39 条大半 DIED）——编年史按「重要度 + 合并同类」折叠（如「同一日 3 人病逝」）+ 默认过滤 `salience` 低的条目；③ 模板里拼 `{name}` 等占位符要单测。
- **验收**：编年史首屏截图无 `PERSON #`、无裸英文 key；开篇 2 条存在；死亡条目含姓名/地点；点击定位至人物/格；`FHE-T08` 600 tick 内非空且可读。
- **贡献**：**V0-P09、FHE-T08、试玩 Q5**、UI-SCR-09、S18 Legends 对照。

### C-10 观察器「一生故事」入口（个人传时间线 + 关键事件徽章）——V0 必做（只做轻版）

- **玩家可见效果**：观察器底部多一行「**他的一生**」：最近 3 条事件（`出生 · 第 1 年 春 1 日`、`迁居至河谷 · 第 1 年 春 6 日`、`开始挨饿 · 第 1 年 春 8 日`），点「展开」进入按人过滤的时间线（出生/成家/分家/迁居/受伤/神力波及/死亡），当前动作写「正在：赶路去摘浆果（因为饿了）」；若此人已有死亡，显示「享年 26 岁 · 3 条生平」。这就是 V0 版的「Legends / DF 一生」。
- **落点**：`wb_app/src/panels/inspector.rs`（现 145 行，最小实现）+ `wb_app/src/panels/chronicle.rs`（复用行绘制）；数据来自 `wb_sim::story` 的 `EventLog` 按 `subject_id` 过滤（若 `ObserverView` 1 跳投影已可用则直接读）；`NameResolver`（C-08）。
- **成本**：M（面板布局 + 过滤 + 跳转）。**确定性**：`✓`（只读）。**性能**：仅选中时 O(该人事件数)。
- **风险**：① 个人事件在 V0 事件流里可能稀疏——空态写「平生尚无大事，正在河谷过活」而不是空白；② 面板 360 px 宽文字换行（Noto 子集 13 px，`assets/fonts/noto-sans-sc-subset.otf` 已存在）；
- **验收**：选中一名成人：截图见「他的一生」≥1 条；选中死者：见「享年/生平」；点条目 ≤3 次定位；空态文案存在。
- **贡献**：**V0-P07/P09 增强、FHE-T11、试玩 Q4/Q5/Q10**、PLY-08/PLY-17 前身、S18。

### C-11 选中环 / 悬停高亮 / 悬停提示条 80 ms——V0 必做（小）

- **玩家可见效果**：鼠标悬停到小人/动物 80 ms 后出现 1 行提示条「石禾 · 赶路 · 去摘浆果」；点选后脚下 1 px 鎏金（`#ffe9b4`）选中环 + 4 角小刻度（0.6 s 呼吸脉动，可关）；跟随（`F`）时环变青并在相机移动时保持贴合。
- **落点**：`wb_app/src/fx/overlay.rs`（屏幕空间覆盖绘制：选中环、悬停圈、提示条气泡）；`app_shell.rs` 拾取已有；`ui/theme.rs` `highlight = #ffe9b4`。
- **成本**：S。**确定性**：`✓`（脉动相位 = `display_ms % 600`）。**性能**：忽略不计。
- **风险**：`减少动效` 时脉动关闭（FHE-T19）；提示条不能挡 UI 命中。
- **验收**：截图见选中环与提示条；悬停 80 ms 出条；FHE-T11。
- **贡献**：V0-P07、ONB-02/06、FHE-T07。

### C-12 微震 / 闪白 / 命中停顿（表现层）——V0 必做（随 C-06）

- **玩家可见效果**：点燃/闪电 落地：画面轻震 2 RT px、0.25 s 衰减；降雨/治愈/投放：0–1 RT px；全屏闪白仅闪电/爆炸 1 帧、≤100 ms、强度 ≤20%（光敏安全）。命中停顿（hit-stop）用于「生物死亡/建筑倒塌」瞬间 60–90 ms 的**表现时间**冻结（逻辑 tick 不停）。
- **落点**：`wb_app/src/fx/shake.rs`：`shake_offset(tick, display_ms, kind) -> (i32, i32)`；在 `render_world_rt` 入口对 `camera.visible_origin()` 加整数偏移（不改相机状态）；`Flash` 由 `grade_rt` 混白；hit-stop 用 `AnimPlayer` 的表现时钟暂停（`wb_render::anim::DISPLAY_CLOCK_CAP`）。
- **成本**：S。**确定性**：`✓`（幅度/方向 = `hash(tick, salt)`；`display_ms` 由 `WaitFrames` 驱动）。**性能**：0。
- **风险**：震屏超 2 RT px 会晕、且 2× 放大后是 4 px——硬上限 2 RT px；`减少动效` 归零；截图中若恰好震在偏移帧会与基线差 1–2 px（截图脚本等 `FxDirector` 无活跃震动再截，或断言时允许整屏平移 ±2 px）。
- **验收**：单测：`shake_offset` 在 `display_ms=0` 为 `(0,0)`、在 2× 上限为 ≤2；`减少动效` 恒 `(0,0)`；截图脚本在震动结束后截。ART-14。
- **贡献**：V0-P08、FHE-T07、S04/S05。

### C-13 顶栏/计数器微动效（数字变化滚动、人口浮字「+1」）——V0 可做（顺手）

- **玩家可见效果**：投放一个人后，顶栏 `POP 48 → 49` 数字向上滚动 150 ms，并在地图落点冒出一个小「+1 石禾」浮字（上升 10 px，0.6 s 淡出）；死亡时 `-1` 灰色浮字；建筑完工时顶栏「建筑」格闪金一次。
- **落点**：`wb_app/src/hud/top_bar.rs`（现 74 行）+ `wb_app/src/fx/float_text.rs`；数据来自 `FrameDelta`/`WorldView` 人口差。
- **成本**：S。**确定性**：`✓`。**性能**：忽略不计。
- **风险**：HUD 125 ms 节流与滚动动画协调（动画期间用插值显示）；`减少动效` 时直接切数字。
- **验收**：投放后 0.2 s 截图见浮字与数字变化；`display_count_equals_roster` 仍成立。
- **贡献**：FHE-T07、ONB-05、S01 Juice。

### C-14 环境粒子：萤火 / 炊烟 / 落叶 / 飞鸟 / 水面波光——V0 可做 2 类（炊烟 + 水面波光），其余 V1

- **玩家可见效果**：火种聚落每户烟囱（或营火）冒 1 缕细烟；水面每 1–2 s 出现 1 个白色小波光；夜晚森林边有 3–5 只萤火虫；白天偶尔 2–3 只鸟影掠过（纯像素，3×2 px）。静止 60 秒也能看到东西在动（试玩 Q3）。
- **落点**：`wb_app/src/fx/ambient.rs`：`ambient_particles(tick, cam, view) -> SmallVec`；位置 `hash(world_seed, cell, tick_bucket, salt)` 纯函数；只读 `WorldView` 的 `biome` 与聚落/房屋。
- **成本**：S（每类）；V0 两类 = S。**确定性**：`✓`。**性能**：≤64 粒子 `[推算]` <0.05 ms。
- **风险**：粒子不能「泄漏未知区」（未探索区）——V0 无战争迷雾可忽略；不要与实体 z 序冲突。
- **验收**：静止 60 s 截图 diff 显示有运动像素；双跑一致。
- **贡献**：V0-P03/06 观感、试玩 Q3、S15/S12。

### C-15 主菜单「活的背景」与加载页同一画面（V0 轻量：静态像素场景 + 轻微动效）——V0 可做（轻）

- **玩家可见效果**：主菜单背景不是星空色块，而是一幅**用真实渲染器生成的**「初火界河谷」近景（从 `assets/art/preview/scene_mock_640x360.png` 或真实生成的 512² 世界截取 + 慢速镜头平移/火光闪动），标题压在画面上方；菜单按钮半透明深底。
- **落点**：`wb_app/src/screens/mod.rs` `MainMenuScreen`（`:75`）绘制背景图（`atlas_ui` 或 `wb_app` 启动时从预生成缩略图 decode）；动效为每 4 s 平移 1 px + 火光 2 帧闪烁（表现时钟）。
- **成本**：S。**确定性**：`✓`（不涉模拟；`fnv1a64` 依赖 `display_ms` 需在截图脚本固定帧）。**性能**：1 张 640×360 blit。
- **风险**：背景图必须是**本项目自产**（ART-20：不得用商业游戏画面）；若不生成真实场景而用 `scene_mock`，需在 FRESH 检查时确认它来自真实 `WorldMap`（`assets/art/preview/scene_mock_640x360.png` 存在，来源需核）。
- **验收**：`01_main_menu.png` 更新；截图稳定；首屏「这游戏真好看」抽查。
- **贡献**：FHE-S1「情感目标：好奇」、UI-SCR-02、试玩 Q1/Q10。

### C-16 「刚发生了什么」事件卡 / 故事推送（右上角 1 张卡，V0 只做 3 类事件）——V1 做

- **玩家可见效果**：当 `PersonDied`/`FirstRain`/`FirstFire`/`Birth` 等事件发生时，右上角滑出一张小卡（图标 + 姓名 + 一句原因 + 「看看他」按钮），6 s 后自动收起；点击镜头跳过去。即 RimWorld Learning helper（S14）与 I-05 Director B-lite 的 V1 入口。
- **落点**：`wb_app/src/hud/event_card.rs`；只读 `EventLog` 新条目；不替代 toast（toast 是回执，事件卡是「值得一看」）。
- **成本**：M。**确定性**：`✓`。**风险**：打扰/遮挡——同屏 1 张，优先级过滤，不拦截点击。
- **验收**：首次死亡后出现卡片，点击定位成功；不影响 125 ms 节流。
- **贡献**：V1-P06、FHE-S3「牵挂」、I-05 B-lite（只读）。

### C-17 「世界醒了」开场标题动画 + 首次进入 3 句引导——V0 可做（随 C-04）

- **玩家可见效果**：进入世界时居中淡入「初火界 · 第 1 年 春」1.5 s；下方左下提示条只给一句「拖动看看四周 · 滚轮缩放 · 点一下那个人」，3 s 后切到「试试底栏的「神力」→「降雨」」；不做 12 步教程。
- **落点**：`wb_app/src/screens/mod.rs` `WorldHudScreen` 左下提示条（`hud/mod.rs` 已有坐标）+ `app_shell.rs` 提示条状态机（只读视图事件）。
- **成本**：S。**确定性**：`✓`。**风险**：提示条文案需中英双份（`i18n.rs`）。
- **验收**：进入世界 0–3 s 截图见世界名；提示条 3 s 内切换一次。
- **贡献**：ONB-01/02 最小形态、FHE-S1。

### C-18 神力面板「去开发态」与图标化（去掉 `V0-07 PENDING`/`CONTENT PENDING` 字样，改图标+类别色+冷却环）——V0 必做（文案/视觉 hygiene）

- **玩家可见效果**：神力面板顶部不再写 `V0 SUBSET 12 / CONTENT PENDING`；按钮是 28×28 图标 + 名称（来自 `assets/ui/atlas_ui.*` 的 `icon_power_*`，D46 单一真源）+ 类别色条（天气=蓝、灾变=红、生物=绿、信仰=金）；悬停 80 ms 显示名称/描述/冷却/影响估算；未实装的神力置灰并给原因「尚未开放」而不是 `PENDING`。
- **落点**：`wb_app/src/panels/power_picker.rs`（现 219 行）+ `wb_app/src/content_hud.rs`（`:148` 起有群系/神力中文表）+ `ui/powers.rs`。
- **成本**：S。**确定性**：`✓`。**风险**：图标是否已在 `atlas_ui` 中存在需核对（`assets/ui/atlas_ui.json`）；缺图标时用首字/色块临时。
- **验收**：截图无 `PENDING`/`CONTENT PENDING` 字样；12 个神力按钮均有图标或类别色；禁用态有原因。
- **贡献**：UI-SCR-05、ART-19、FHE-T07、试玩 Q2。

### 3.1 候选汇总表

| ID | 名称 | 档位 | 成本 | 确定性 | 性能增量（帧） | 主要风险 | 贡献（V0-P/FHE-T/Q） |
|---|---|---|---|---|---|---|---|
| C-01 | 四时段色偏 CPU 后处理 | **V0 必做** | S–M | ✓ | 0.3–0.6 ms | 过暗/顺序错 | P05 / T03 / Q3,Q10 |
| C-02 | 点光/自发光（火/窗灯） | V1 | M | ✓ | 0.5–1.0 ms | 光晕脏 | P05+ / ART-11 / Q10 |
| C-03 | 雨/火/烟/火星粒子 | **V0 必做** | M | ✓ | 0.1–0.3 ms | z 序/越色 | P05,P08 / T05,T07 / Q2,Q3 |
| C-04 | 首帧 3 秒钩子（镜头落位+开场+动静） | **V0 必做** | S–M | ✓ | ~0 | 落点冷/挡操作 | P03 / T03 / Q1,Q10 |
| C-05 | 加载进度条观感 | **V0 必做** | S | ✓ | UI 内 | 假进度 | T02 / UI-SCR-01 / Q1 |
| C-06 | 神力六件套（预览→回执→粒子→微震→toast→编年史） | **V0 必做** | M | ✓ | ≤0.2 ms | 依赖 V0-07、回执延迟 | P08 / T05,T07,T12 / Q2 |
| C-07 | Toast 图标/语义色/滑入 | V0 顺手 | S | ✓ | ~0 | 遮挡/无障碍 | T07 / UI-SCR-15 |
| C-08 | 人名 + 人话原因/目标 | **V0 必做** | S（派生名） | ✓ | 0 | 与权威名不一致 | P07 / T11 / Q4 |
| C-09 | 编年史人话模板 + 开篇条目 | **V0 必做** | S–M | ✓ | ~0 | 死亡洪峰/缺 key | P09 / T08 / Q5 |
| C-10 | 观察器「一生故事」入口 | **V0 必做（轻版）** | M | ✓ | ~0 | 事件稀疏 | P07,P09 / T11 / Q4,Q10 |
| C-11 | 选中环/悬停高亮/提示条 | V0 必做（小） | S | ✓ | ~0 | 减少动效 | P07 / T11 / Q4 |
| C-12 | 微震/闪白/hit-stop | V0 必做（随 C-06） | S | ✓ | 0 | 晕/截图位移 | P08 / T07 / S04,S05 |
| C-13 | 数字微动效/浮字 | V0 顺手 | S | ✓ | ~0 | 节流协调 | T07 / Q2 |
| C-14 | 环境粒子（炊烟/波光先做） | V0 两类 / 余 V1 | S | ✓ | <0.05 ms | 未知区 | P03,P06 / Q3 / S15 |
| C-15 | 主菜单活背景 | V0 轻量 | S | ✓ | ~0 | 自产素材 | UI-SCR-02 / Q1,Q10 |
| C-16 | 事件卡/故事推送 | V1 | M | ✓ | ~0 | 打扰 | V1-P06 / FHE-S3 / I-05 |
| C-17 | 开场标题 + 3 句引导 | V0 顺手 | S | ✓ | ~0 | 文案双语 | T03 / ONB-01 |
| C-18 | 神力面板去开发态 + 图标 | **V0 必做（hygiene）** | S | ✓ | ~0 | 缺图标 | UI-SCR-05 / T07 / Q2 |
| （附）C-19 | 水面 2–4 帧动画 + 树风摆（`FLAG_SWAY`） | V1 | M | ✓ | 0.1–0.2 ms | 色板封闭 | V1 / ART-08/28 |
| （附）C-20 | 音效接线（UI 点击/神力/火/雨/出生死亡 ≥6 SFX） | V1（V0 只 null） | M | ✓*（`--audio-null` 一致） | 独立音频线程 | 许可/AI | V1-P10 / AUD-14/15 / Q10 |

---

## 4. 合规与可行性分析（确定性 / 性能 / 分层 / 单一真源 / D40）

### 4.1 确定性（world_hash、双跑、`--audio-null`）

**结论**：C-01…C-18 全部可以做到 `✓`。约束只有三条，落到代码评审清单：

1. **输入只来自 (a) 只读的 `WorldView`/`FrameDelta`/`Receipt`/`Fact`/`EventLog` 投影，(b) 逻辑 `tick`，(c) 表现时钟 `display_ms`（由固定帧步 `WaitFrames` 或真实帧累加 dt 得到，封顶 `DISPLAY_CLOCK_CAP=4.0` 秒）。**永不**读 `SystemTime::now()`、线程 RNG、`rand::thread_rng()`、哈希表迭代顺序。
2. **随机性一律 `hash(seed, id, index, salt)`**：与 ART-14 C 类、ART-28（装饰 `hash(world_seed, cell, salt)`）同口径；在 `wb_app/src/fx/` 里只需要一个 64 位混合函数（建议直接复用 `wb_app/src/raster.rs:419` 的 `fnv1a64` 或 `wb_core` 已有的确定性 hash，不新造算法）。
3. **表现层不写回**：`FxDirector`、`IntroAnim`、`ToastQueue`、`NameResolver`、`grade_rt` 全部在 `wb_app` 的视图状态里；不调用 `GameSession::submit`，不修改 `WorldMap`，不写存档段。`world_hash` 在「开特效 vs 关特效」「减少动效 on/off」「音效 on/off」四种组合下必须逐字节一致（现有 `AUD-T10`/`ONB-T05` 口径）。

**截图确定性**：`wb_app --screenshot-script v0` 用 `TourStep::WaitTicks(n)`/`WaitFrames(n)` 显式推进，粒子/微震/入场动画/标题淡出全部由这两个值决定 → 同机双跑 PNG `fnv1a64` 一致（`headless.rs:395` 附近已有 `h1 == h2` 先例）。**注意**：截图脚本需在「入场动画结束且无活跃震动」的帧截图，否则断言要么等 `WaitFrames(72+)`，要么在对比时允许整屏平移 ≤2 RT px（不推荐，优先等）。

**失败模式（会悄悄破确定性的写法，评审看到即打回）**：
- 用 `Instant::now()` 算粒子寿命或 toast 滑入；
- 用 `HashMap` 遍历顺序决定粒子索引（应 `BTreeMap`/排序后切片）；
- 在 `grade_rt` 里做浮点累加依赖 CPU 指令序（x86 确定，但为跨平台一致，建议整数定点移位近似：`(c as u32 * l as u32) >> 8`）；
- 渲染线程直接改 `AppRuntime.camera` 做震屏（应用局部偏移副本）；
- 入场动画期间暂停模拟（会改变 tick 与 `world_hash` 时序）。

### 4.2 性能预算（P95 ≤4 ms@1024²、1× ≥60 FPS、UI ≤1 ms/帧、RSS ≤512 MiB）

- **模拟单步 P95 ≤4 ms 完全不受影响**：本 idea 所有增强都在 `wb_app`/`wb_render` 表现层，不进 `wb_sim` 的 8 阶段，不新增 tick 系统。
- **渲染帧预算**（640×360 RT；1× 60 FPS 时每帧 16.6 ms；RT 合成已经是每帧一次全幅遍历）`[推算]`：

| 项 | 估算 | 说明 |
|---|---|---|
| 现状 `render_world_rt`（缩略图采样 + blit_instance） | 参考同仓 `wb_render` 原型：640×360 合成 1.49–2.03 ms（`GAME_DEV_REQUIREMENTS.md` ART-33 引 render-ext 原型） | 现状数据 `[待实测]` |
| C-01 `grade_rt` 整型乘色（230,400 px × 3 通道） | 0.3–0.6 ms | 一次顺序遍历；可合并进缩略图采样/精灵 blit 的写回处（零额外遍历）→ 更省 |
| C-03 粒子 ≤300 个（5–16 px 精灵 blit） | 0.1–0.3 ms | 上限由 `quality` 档控制（low 128 / medium 512） |
| C-12 微震 | 0 ms | 仅改变 `visible_origin` 的整数偏移 |
| C-02 点光 ≤8 盏（V1） | 0.5–1.0 ms | 若 CPU 超预算，降级为「仅火格自发光像素提亮」 |
| C-04/C-15/C-17 文本/背景 blit | <0.1 ms | — |
| **合计（V0 Top 8 全部）** | **+0.5–1.0 ms/帧** | 在 60 FPS 的 16.6 ms 帧预算内余量充足；且不占模拟 4 ms |
| **UI 预算 ≤1 ms/帧** | 新增仅 toast 图标/滑入与提示条，<0.1 ms | 遵守 125 ms 节流与 HUD 不每帧全量重建 |

- **RSS**：无新纹理页（粒子/覆盖层全部程序化绘制或复用 `atlas_ui`），增量为 KB 级；`FxDirector` 用定长 `VecDeque` 上限（`MAX_FX = 256`）。
- **降级阶梯**：若低配机 1× 帧时间 >16.6 ms，`quality` 档依次关闭「点光（V1）→ 粒子数量减半 → 色偏改用 4 档离散表（每 60 tick 才重算 LUT）」。**只降视觉，不改模拟**（ART-40）。
- **LUT 优化**：`grade_rt` 可按「时段相位量化到 1/48（每 5 tick 一档）」预计算 3×256 字节乘色表，像素只需 3 次查表，估算 <0.25 ms `[推算]`；相位仍由 tick 决定，完全确定。

### 4.3 D38 分层与可替换性（接口草图）

- **`wb_render`（L1 表现库，纯数据/纯函数，不依赖 `wb_sim`/`wb_world`/`wb_save`）**：
  - 已有：`SunState::at_phase`、`build_lighting_uniforms`、`apply_lighting`、`PointLight::from_cells`/`select_lights`、`palette_rgb`/`BAYER_4X4`/`FLASH_DURATION_MS`、`anim` 帧表与显示时钟、`shaders::WEATHER_SHADER`/`LIGHTING_SHADER`。**本 idea 不要求改 `wb_render` 公共契约**（若需要，仅新增纯函数，走评审）。
- **`wb_app`（L4 表现层）新增模块（提议，全部可在 V0 以无 `bevy_view` 依赖的纯 CPU 代码实现，保证 `cargo test -p wb_app` 默认 feature 可测，符合 D49）**：

```text
crates/wb_app/src/fx/mod.rs          FxDirector（持有 shakes/rings/flashes/floats/particles 的只读效果表）
crates/wb_app/src/fx/grade.rs        grade_rt(rt, w, h, &GradeParams) + day_phase(tick) + LUT 缓存（keyed by phase_q）
crates/wb_app/src/fx/shake.rs        shake_offset(tick, display_ms, ShakeKind) -> (i32, i32)
crates/wb_app/src/fx/particles.rs    particle_frame(tick, display_ms, cam, &WeatherView, &[Cell], seed) -> SmallVec<Pixel>
crates/wb_app/src/fx/ambient.rs      ambient_particles(...)（炊烟/波光/萤火/飞鸟）
crates/wb_app/src/fx/overlay.rs      选中环/悬停圈/提示条/浮字/世界名淡入淡出（屏幕空间）
crates/wb_app/src/ui/names.rs        default_name(world_seed, person_id) -> String（确定性；V1 可由 wb_sim name 替换）
crates/wb_app/src/ui/chronicle_text.rs  format_event(&HistoryEvent, &NameResolver, Lang) -> String
```

  每个模块一个 trait 或纯函数入口，便于 mock：`trait ShakeSource { fn offset(&self, tick: u64, display_ms: u32) -> (i32, i32) }`、`NullFx`（`减少动效` 或测试用）零效果实现——满足「替换演练（`NullRenderer`/`NullUiBackend`/`MemoryCodec`）」的同类要求（V0_PLAYABLE_SLICE §7.1 #7）。
- **依赖方向**：`wb_app`（L4）→ `wb_render`/`wb_sim`/`wb_world` 只读；`wb_render` 不新增依赖；`wb_sim` 零改动（C-08 的建议派生名在 `wb_app`；若主进程决定让 `wb_sim::life::Person` 增权威 `name`，属另一任务 + `[CONTRACT-CHANGE]` + 存档段增量，本 idea 不预设）。
- **`bevy_view` 窗口路径**：D49 后默认 feature 为空；可玩构建用 `cargo build -p wb_app --release --features bevy_view`（`scripts/build_playable.sh`）。窗口 shell 若直接渲染 `WorldScene`，**必须**同样调用 `grade_rt`/粒子，否则窗口与无头截图不一致（评审必查项：`app_shell`/Bevy 渲染入口是否共用 `render_frame` 函数）。建议把「世界 RT + UI 合成 + 放大 + 编码」抽成 `wb_app::raster::compose_frame(&AppRuntime, ...) -> Vec<u8>`，窗口、无头截图、`tour` 三处共用。

### 4.4 D46 单一真源与素材合规

- **UI 图标/九宫格/光标/令牌** → 只用 `assets/ui/atlas_ui.*`（`atlas_ui.png`/`atlas_ui.ron`/`atlas_ui.json` 已存在）；神力图标命名 `icon_power_*`（如 `icon_power_rain` 已在 `content_hud.rs:206` 出现）。**不新开第二套图标集**。
- **字体** → 只用 `assets/fonts/`（`fusion-pixel-12px.ttf`、`noto-sans-sc-subset.otf` 已存在）；新文案必须落在 Noto 子集/像素字体的字形覆盖内，否则要么用子集已有字、要么扩子集（走资产任务），不可渲染出豆腐块（ART-30/ART-36）。
- **颜色** → 世界粒子/色偏只用 `wb_render::palette::PALETTE`（64 色）与 `UI_TOKENS`（9 令牌）；P60 `#ff3b30` 仅用于拒绝/危险/警示红；鎏金 `#ffe9b4` 仅用于选中/高亮（与 `ui/theme.rs` 一致）。
- **AI/许可** → 本 idea 不引入任何外部图片/音频素材；主菜单背景若用预生成场景，必须由本项目 `wb_app --screenshot` 自产（或核对 `assets/art/preview/scene_mock_640x360.png` 的来源登记）。

### 4.5 D40 单一真相（禁止「假 demo」）

- 所有观感元素都必须**由真实 `GameSession` 数据驱动**：色偏来自 `tick`（真实世界时钟）；雨粒子由真实 `WeatherView.rain_intensity` 决定；火粒子来自真实火格；炊烟来自真实聚落/房屋；浮字来自真实 `FrameDelta` 人口差；编年史来自真实 `EventLog`；人名来自确定性派生（不写入模拟）。
- **不得**为了「好看」硬编码一段开场剧本（例如固定播放 10 秒动画后世界才动）；`IntroAnim` 期间模拟照常推进，玩家可随时打断。
- 所有演示效果在 `wb_headless scenario v0_slice` 里也要出现（因为走同一 `compose_frame`），这样 `verify_v0_lite` 的截图冒烟才真正覆盖观感。

---

## 5. 六项专项评估

### 5.1 首屏 3 秒视觉钩子

**目标**：`确认新世界 → 首帧 ≤3 s`（PB-02/FHE-T02），且首帧「一眼是活的世界」。

**现状**：`03_loading.png` 是 17 步文本进度；`04_world_hud_z1.png` 是亮绿午夜+居中 toast；`01_main_menu.png` 纯文字。

**改造分镜（全部表现层，`display_ms` 驱动）**：

| 时刻（进入 World 屏后） | 画面 | 数据来源 | 对应增强 |
|---|---|---|---|
| t=0 | 世界 RT 已就绪，整体压暗到 0 亮度 | `grade_rt` | C-01/C-04 |
| 0–0.4 s | 亮度/色温从暗到正常（`smoothstep`） | `display_ms` | C-04 |
| 0.2–1.4 s | 相机从 0.75× 目标缩放/偏上 24 px 平滑落到河谷火种户（≥16 px/格），像素完美取整 | `tour::FocusSettlement` 逻辑 + 插值 | C-04 |
| 0.4–2.6 s | 居中世界名「初火界 · 第 1 年 春」淡入 0.3 s、停留 1.6 s、淡出 0.3 s | `WorldView` 世界名/时钟 | C-17 |
| 1.2 s 起 | 粒子开始：炊烟、波光；小人动画已在走（10 fps 帧表） | `ambient_particles` | C-14 |
| 常驻 | 左下提示条 1 句；右下无 toast（去掉开局的 `WORLD READY` 居中 toast，改 C-07 的小 toast 或并入世界名） | — | C-07/C-17 |

**验收口径**：`fhe_first_frame.png` 在进入世界 2.0 s 时截取，要求：① 画面平均亮度在「黄昏/黎明」或「白昼」色偏区间内（非原始无调）；② 画面内 ≥2 名小人；③ 可见 1 处烟/波光粒子；④ 无居中遮挡；⑤ 双跑 `fnv1a64` 一致。若生成耗时 695 ms，则 `双击→首帧` ≈ 0.7 s（生成）+ 0.5 s（启动/菜单点击）≈ 1.2–2.0 s，满足 ≤3 s `[推算]`。

### 5.2 昼夜四时段色偏与雨/火粒子

**昼夜色偏（C-01）**：
- 相位：`phase = (tick % 240) / 240`（`DAY_TICKS = 240`，即 24 s 现实时间走完一天 @1×；4 个时段各约 60 tick = 6 s，FHE-S1「四时段色调」）。
- 乘色表（直接引用 `wb_render::lighting` `KEYS`，`lighting.rs:262-308`）：

| 时段 | 相位区间 | ambient（乘色） | 主光色 | 强度 | 画面观感 `[设计初值]` |
|---|---|---|---|---|---|
| 黎明 | 0.00–0.12 | `#6a5a7a`（冷紫） | `#ffb880` | 0.65 | 紫蓝底 + 品红高光；屋子窗户还亮着 |
| 白昼 | 0.12–0.62 | `#ffffff` | `#fff2d0` | 1.0 | 清亮、饱和；草地保持现有绿 |
| 黄昏 | 0.62–0.75 | `#8a5a6a`（橙紫） | `#ff9a5a` | 0.8 | 橙红长影氛围；最「出片」的时段，建议默认开局落在黄昏前 10 分钟 |
| 夜晚 | 0.75–1.00 | `#2a3a6a`（深蓝） | `#8fa8d8` | 0.25 | 深蓝压暗；火格/自发光像素保持 1.8× 亮（`EMISSIVE_NIGHT_MIN_RATIO`） |

  V0 简化：只用 `ambient` 做通道乘 `c' = (c * a) >> 8`，并把夜晚 `a` 的下限夹到 `[0.45, 0.6]` 之间避免全黑 `[设计初值/待调]`；时段过渡在 `tick` 之间本来就是线性插值（`SunState::at_phase` 在关键帧间 lerp），所以 1× 下每 tick 平滑变化，无需额外缓动。
- **默认开局落在「白天 08:00–10:00」**（`Y1 SPRING D1 08:00` 附近），让首屏最亮眼；黄昏/夜晚靠 `tick` 在 20 s 内自然到来，玩家不用等很久就能看到一天的变化 `[设计初值]`。

**雨粒子（C-03）**：
- 来源：`WeatherView`（若 `wb_sim::wx` 未合入，V0 用「降雨神力触发的局部天气体」：中心 + 半径 + 剩余 tick，来自 `PowerUsed(rain)` 的后果/`Hazard`/湿度变化）；粒子覆盖 = 以雨区中心为圆心、半径 6 格（96 px）的矩形与视口交集。
- 形态：屏幕空间斜线（`dx=+0.35, dy=+1.0` px/帧，速度 6–9 px/帧，长度 3–5 px，颜色 `PALETTE` 中亮青白 2 色），每滴寿命 ≤0.6 s；落地在雨区内产生 2–3 帧小水花（2×2 px）与扩散涟漪（4 px→8 px 环形，2 帧）；地面「变湿」用一个 0.3 透明度的深色叠加层（在 `grade_rt` 之后、UI 之前，仅雨区）；火格在雨区内被浇灭时额外冒 1 团白汽（6 帧，与 ART-13「蒸汽 6」对齐）。
- 下限：雨丝同屏 ≤128 条（low）；雨滴的每滴 `(x, y, phase)` 由 `hash(rain_id, drop_idx, tick_bucket)` 给出，`tick_bucket = tick / 2`（0.2 s 换一批）。

**火粒子（C-03）**：
- 来源：`WorldView` 活跃火格集合（V0 点然后火蔓延产生）。
- 形态：每火格 1 个 4 帧火苗（10 fps）+ 每 3 格 1 柱 6 帧烟（向上飘 0.04 px/帧并 2 帧一循环透明度）+ 每格每 400 ms 1 颗火星（寿命 0.5 s，上飘 + 随机横向 1 px）+ 烧完后的焦土 2 帧静态。火区在 `grade_rt` 中额外加暖色（+R 20%）并在夜晚作为点光（C-02）。
- 画面「烟火感」：火格密度 >8 格时，屏幕空间加一层轻微暗角（vignette）与 1 RT px 的持续低频抖动（0.1 Hz），这是 WorldBox 战场/火灾画面「有分量」的来源 `[归纳]`；抖动幅度计入 `减少动效`。

**验收**：4 张时段截图 + 雨前/雨后 2 张 + 点火前/后 2 张；像素断言：夜晚蓝>红、雨区蓝色像素比例上升、火区 R 通道上升；帧时间增量 ≤1.0 ms。

### 5.3 神力施放即时反馈全链路（预览圈→回执→粒子→微震→toast→编年史一行）

以「底栏神力→天气→降雨→点地图」为端到端时序（时间为 RT 像素/显示毫秒；逻辑 tick 为 10 Hz）：

| 拍 | 时刻 | 玩家看到 | 数据/落点 | 失败时 |
|---|---|---|---|---|
| 0 选中 | 点击「降雨」按钮后 | 光标变为神力光标；按钮 2 px 鎏金框；鼠标在地图上移动时，预览圈跟随（半径 R 格 × 缩放） | `panels/power_picker.rs` → `UiAction::PowerSelect`；`ui/power_preview` 已有 `PowerPreviewVm` | 无可用神力时按钮禁用 + 原因 |
| 1 悬停 | 光标停在地图 0 帧内 | 预览圈（命中=青 `#6fc7aa`/危险=珊瑚/非法=红 `#ff3b30`）+ 圈内淡色填充 + 一行信息「命中：陆地 21 格 · 浇灭 2 处火 · 湿度 +35」 | `PowerHandler::preview`（与执行同源，`V0_PLAYABLE_SLICE` G-05）→ `PowerPreviewVm` | 红圈 + 「不能落在水面」 |
| 2 松手 | 0 ms | 点击处先出现一个「预测环」（0.25 s 扩散，即使回执未到也立即有反馈） | `fx.on_cast_intent`（表现层） | 非法：不发射预测环，红圈抖一下（1 px，120 ms）+ toast 原因 |
| 3 回执 | ≤1 tick（≤100 ms） | 正式冲击环（2 帧）+ 微震（雨 0–1 px/火 2 px）+ 闪电闪白 1 帧（≤100 ms）+ toast「降雨」+ 可选「-2 火」浮字 | `Receipt::Applied` → `fx.on_receipt`；`ui/toast.rs` | `Refused(reason)` → 红 toast + `ui_refuse` 音效（无粒子无震） |
| 4 粒子 | 0–1.5 s | 雨丝/水花/涟漪；火格熄灭冒白汽；地面变深 | `fx/particles.rs` | — |
| 5 世界 | 5 tick 内 | 湿度变化、火灭、生物躲雨（真实模拟后果，非表现层） | `wb_sim`（V0-07/wx） | — |
| 6 编年史 | ≤1 tick（异步同帧） | 编年史新增 1 行「第 1 年 春 8 日 03:00 · 河谷降下第一场雨，浇灭 2 处火」+ 顶栏未读点 | `EventLog` → `panels/chronicle.rs`；`chronicle_text.rs` | 只有 `Applied` 才写 |
| 7 撤销 | 按 `Ctrl+Z` | 反向冲击环（青→灰）+ 微震 1 px + toast「已撤销：降雨」+ 编年史一行「神力被收回」 | `Receipt::Undone` → `fx.on_receipt` | — |

**要点**：
- 「预览 = 执行同源」是 `V0_PLAYABLE_SLICE` 与 D45 的硬要求，所以预览圈里的「影响 21 格/浇灭 2 处火」必须来自 `PowerHandler::preview` 的返回，不允许表现层另算一份；
- 「预测环」只表达「我收到你的点击了」，不承诺结果（被拒绝时预测环不出现）；
- 六件套里每一件都独立可关（`减少动效`/`低画质`/`静音`），**信息不依赖单一通道**：toast 文本与编年史行永远在；
- 对应 FHE-T05（松手后 5 tick 内可见后果 + `Fact::PowerUsed(rain)` 恰 1 条）、FHE-T07（10 合法 + 10 非法无「点了没反应」）、FHE-T12（撤销）。

### 5.4 观察器「一生故事」入口

- **V0 形态**（C-10 轻版）：观察器首屏七问（姓名/性别/年龄/动作/原因/目标/健康/位置）下方加「**他的一生**」小节：最近 3 条个人事件（按 tick 倒序）、1 行「正在：…」、按钮「查看全部经历」→ 打开编年史面板并预置筛选 `subject = 此人的 PermId`。
- **数据链路（只读）**：`HistoryEvent` 若已有 `subjects`/`actors` 字段则直接过滤；若 V0 事件流缺 subject 字段，则用 `LifeEvent` 投影（`wb_sim::life` 产出、`wb_sim::story` 消费，`V0-17` 事件生产者负责写入）；表现层只做过滤与排版。
- **V1 形态**：完整「生平时间线」+ 因果跳转（`caused_by`/`parent_event_id`）+ 「享年/一生关键词」（如「农夫 · 育有 2 子 · 死于第一场野火」）+ 人物卡分享文本（复制到剪贴板，1 行「初火界 · 石禾（26 岁），农夫，第 1 年春 8 日死于野火」）。
- **为什么它是「第一分钟魔法」的关键**：S18（DF Legends）证明「能读一个小人物的一生」是这类模拟最独特的爽点；S15（Rain World）证明「注视一个有自己生活的生物」比任何教程都更能让玩家相信世界是活的。观察器是玩家**唯一**能进入「个体视角」的入口，它的文案质量直接决定试玩 Q4/Q10。
- **验收**：选 3 个不同个体（含 1 名死者在编年史点开后）→ 每人 ≥1 条生平；点击生平条目 ≤3 次定位到地图/编年史；无「—」；双跑一致。

### 5.5 开场世界生成进度条的观感

- **现状**：`03_loading.png`——`GENERATING WORLD / SEED 3271 SIZE 1024 STYLE WATERSHED` + 进度条 + `STEP 9/17 CLIMATE` + 8 个方块 + TIP。有真实步骤名（好底子），但观感像终端。
- **改造**：
  1. **进度条分段刻度**：17 段按真实步骤耗时权重（`params_step_ms`，`app_shell.rs:1318` 已有 17 步耗时数组可做归一化），细金色刻度线分隔；当前段高亮 `#6fc7aa`，已完成段羊皮纸色。
  2. **「创世小景」**：进度条上方 96×64 像素的框内，按步骤显示 8 个阶段的程序化小景（种子→大陆轮廓→河流→气候云→森林→站点→聚落火点→「世界醒了」小太阳），全部用 `PALETTE` 内 8 色绘制（不引入新素材；若时间不够可用现有 `icon_*` 图标放大 2×，仍走 `atlas_ui`）。
  3. **人话阶段名**：把 `STEP 9/17 CLIMATE` 改成两行：大字「正在塑造气候与雨影…」小字 `9 / 17 · CLIMATE`；右下或下方轮播 3 条提示（「滚轮缩放会以光标为中心」「夜里点一堆火，整个河谷都会亮起来」「按 Ctrl+Z 可以收回刚施放的神力」）。
  4. **不冻结**：`Loading` 屏每帧只读 `LoadingVm`（UI ≤1 ms）；生成仍在分帧作业里；`Esc` 取消保留（UI-SCR-01）。
  5. **完成瞬间**：100% 时进度条闪金光一次（120 ms）→ 直接切到 C-04 的「世界醒了」淡入，形成连贯的「创世→醒来」叙事。
- **何时用进度条**：1024² 约 0.7 s（<1 s）按 S07 其实不需要进度条，但 FHE-T02 要求「确认新世界→首帧 ≤3 s 且 Loading 不冻结、进度文本 125 ms 节流」，且 2048² 档会 2–3 s（PB-03 ≤8 s）——所以**保留并可取消**，只是让它好看、真实、不假。
- **验收**：加载中截 2 帧（25% 与 75%）显示不同阶段名与小景；`STEP` 计数与真实 `job.current_step_name()` 一致；连续帧间隔 ≤33.3 ms。

### 5.6 冷启动试玩 10 问得分预期（`AGILE_PLAY_PROTOCOL.md` §6.2）

> 口径：按「V0 完成态 + 本 idea Top 8 落地」预测；当前 main `785dd4d` 为「现状」。评分 = yes 1 / partial 0.5 / no 0。**这是预测不是实测**；实测以 `synthesis/qa/playtest-wave-N.md` 为准。

| # | 问题（简） | 现状估计 | Top 8 后估计 | 主要决定项 |
|---|---|---|---|---|
| Q1 | 启动→进入世界 ≤3 步、≤60 s、无乱码/裸 key | partial（0.5）：中途乱码/英文，Loading 纯文字 | **yes（1）**：C-04/C-05/C-18 去开发态英文、中文字体默认 | 启动耗时、中文默认 |
| Q2 | 2 分钟内找到神力并 ≤1 tick/125 ms 看到后果 | no（0）：`CAST: V0-07 PENDING` | **yes（1）**：C-06 六件套 + C-18 | V0-07 必须合入 |
| Q3 | 不操作 60 s 世界仍在变（非噪声/停滞） | partial（0.5）：有模拟但肉眼变化少、无昼夜 | **yes（1）**：C-01 昼夜 + C-03/C-14 粒子 | 昼夜周期 24 s/天够明显 |
| Q4 | ≤2 次点击读懂个体：姓名/…/原因/目标 | no（0）：NAME/REASON/TARGET 为「—」 | **yes（1）**：C-08 + C-10 + C-11 | 原因/目标需 V0-06 投影 |
| Q5 | 死亡/火灾/天气后能在编年史找到并点回现场、无裸 key | partial（0.5）：能点，但 `PERSON #39 DIED` | **yes（1）**：C-09 人话模板 + 开篇条目 | 事件生产者 V0-17 |
| Q6 | 存档→退出→重开→读档→续跑一致（DA-06） | partial（0.5）：V0-03 进行中 | yes（1）（非本 idea 贡献，但 C-08 派生名需保证读档同名） | V0-03 |
| Q7 | 非法操作被拒并给原因；一次「意料之外但说得通」 | partial（0.5）：红圈/原因机制已有；意外事件少 | **yes（1）**（配合 V0-07 拒绝原因 + 火/雨后果） | V0-07 + 火蔓延 |
| Q8 | 连续 10 分钟不崩不卡；1× 60 FPS、P95 ≤4 ms、RSS ≤512 MiB | partial（0.5）待实测 | partial–yes（0.5–1） | 性能预算（本 idea 每帧 +0.5–1 ms） |
| Q9 | 同 seed 双跑 `world_hash`/截图一致 | partial–yes（0.5–1） | **yes（1）**（C-12 需等震动结束再截） | 截图脚本 `WaitFrames` |
| Q10 | 换种子 2 分钟出现「没预料到但说得通」；愿意再玩 10 分钟 | no–partial（0–0.5）：世界「不活」 | **partial–yes（0.5–1）**：C-04/C-10/C-15/C-16 | 依赖 V0-06 行为与 V0-07 后果 |
| **合计** | | **≈ 3.5–4.5 / 10（不过）** | **≈ 7.5–9 / 10（过）** | — |

**关键判断**：Top 8 全部落地时，**Q2/Q3/Q4/Q5 四项从 no/partial 变为 yes**，这正是把分数从 ≤4 拉到 ≥7 的「过门线」（≥7 且无阻断级困惑）。Q10 是唯一高度依赖模拟内容（V0-06/V0-07）而非表现层的，不指望本 idea 单独解决。

---

## 6. 优先级与砍单（Top 8 / V1 / 拒绝）

### 6.1 V0 必做 Top 8（按落地顺序，前 3 条是「第一分钟」生死线）

| 排名 | 增强 | 为什么是 V0 必做 | 依赖 | 预估会话 |
|---|---|---|---|---|
| **1** | **C-01 四时段色偏（CPU `grade_rt`）** | 一屏之中「时间→光」的直接证据；成本最低、确定性零风险、截图立即「像游戏」；同时解锁 C-02 夜景/火光 | 无（`SunState` 已有） | 1 |
| **2** | **C-06 神力六件套 + C-12 微震/闪白** | 试玩 Q2 从 0 到 1 的唯一路径；「点了没反应」是最致命的劝退 | V0-07（神力管线） | 2 |
| **3** | **C-08 人名 + 人话原因 + C-09 编年史人话 + C-10 观察器一生故事（轻版）** | 把「一群编号小人」变成「有名字、有经历、会说话的人」；Q4/Q5 从 0/partial 到 yes | V0-06/V0-17 投影字段 | 2 |
| 4 | C-04 首帧 3 秒钩子（镜头落位+淡入+开场标题 C-17） | 第一印象；FHE-T03 | 无 | 1 |
| 5 | C-03 雨/火粒子（+ C-14 炊烟/波光两类） | 神力后果「看得见」；Q3 | V0-07 + `WeatherView`/火格 | 2 |
| 6 | C-05 加载进度条观感 | 「创世」仪式感；Q1；纯 UI | 无 | 1（可与 1 合并） |
| 7 | C-18 神力面板去开发态 + 图标（+ C-07 toast 升级） | 去掉 `PENDING` 字样，面板像成品；Q2 第一眼的信任 | `atlas_ui` 图标核对 | 1 |
| 8 | C-15 主菜单活背景（自产场景）+ C-11 选中环/提示条 | 启动第一屏不再是文字海报；Q1/Q10 | 需 1 张自产 640×360 场景图 | 1 |

> 说明：C-11、C-13、C-17 等 S 级小项可与相邻条目同一会话顺手完成；若时间盒紧，按 `AGILE_PLAY_PROTOCOL.md` §3.2 的砍单顺序执行——先砍 C-15（主菜单背景，退化为「从现有 v0 截图里选一张真实河谷图」）、再砍 C-05 插画（只留分段进度条 + 中文阶段名）、再砍 C-14；**C-01、C-06、C-08、C-09 不可砍**（它们分别对应 V0-P05、V0-P08、V0-P07、V0-P09）。

### 6.2 V1 做（M10 前后）

| ID | 增强 | 理由 |
|---|---|---|
| C-02 | 点光/自发光（火光/窗灯/闪电照明） | 需要 `PointLight` 选择 + 夜景；V1 画面目标（V0_PLAYABLE_SLICE §5.2 单 pass 光照） |
| C-16 | 事件卡/故事推送（只读，I-05 B-lite 入口） | 依赖完整事件生产者与故事卡；V1-P06 |
| C-19 | 水面 2–4 帧动画 + 树风摆（`FLAG_SWAY`） | 需要 vertex 动画或逐帧水面图（ART-08/28）；V0_PLAYABLE_SLICE §5.2 |
| C-20 | 音效接线（≥6 SFX：UI 点击、神力起手/命中、火、雨、出生、死亡）并保持 `--audio-null` 哈希一致 | V0 只要求接口就位（V0-15 已可在砍单表第 2 刀降级为 null）；V1-P10 |
| — | 其余 11 种天气视觉（雪/雾/雷暴/风/沙尘）、季节三层色偏（`SeasonTint` 已就位，接 `grade_rt` 即可） | ART-12、ART-11 |
| — | 完整 ONB-01…12 教学 + 事件驱动 Learning helper | FHE-T13（V1） |
| — | 观察器完整生平时间线 + 因果链 + 人物卡分享 | V1-P06/PLY-08 |

### 6.3 拒绝 / 不做（WON'T）

| 项 | 为什么拒绝 |
|---|---|
| R-1 为「第一分钟」写固定开场所见剧本（10 秒后才开模拟/脚本化演出） | 违反 D40 单一真相；世界必须一进来就在跑（`IntroAnim` 不暂停模拟） |
| R-2 震屏幅度 >2 RT px、持续式随机抖动、全屏色差/CRT 扫描线/镜头失真 | 晕动、破坏像素完美、P2 观感，且 `FHE-T19` 要求可关；S03 反方观点 |
| R-3 全屏高斯 Bloom / 体积雾 / 景深（V0/V1） | 与像素风一致性的成本高、性能预算紧（ART-27 仅 high 档允许 ≤1 pass） |
| R-4 为「好看」给所有颜色加渐变/抗锯齿（非最近邻） | 违反 ART-26 像素完美采样与 64 色板 |
| R-5 在中英双语之外再扩语言、或为特效文案新造一套未本地化文本 | V0 只承诺 zh-CN + key 化（D48）；新文案必须进 `i18n.rs` 双语表 |
| R-6 用商业游戏截图/GIF 做菜单背景或参考贴图 | ART-20 严禁 |
| R-7 让表现层（粒子/色偏/震屏）写模拟状态或影响 `world_hash`（如「点燃时先给模拟 +5 点伤害」） | 违反 D38/D40/确定性；所有 juice 只能是 `Fact` 的投影 |
| R-8 在 V0 接 `bevy_light_2d`/新渲染依赖 | D49 默认 feature 为空；新依赖走 `[CONTRACT-CHANGE]` 与依赖授予表，V0 预算不够 |

---

## 7. 风险、重访信号与验证计划

### 7.1 风险表

| ID | 风险 | 影响 | 缓解 | 重访信号 |
|---|---|---|---|---|
| RI-01 | `bevy_view` 窗口 shell 与无头 CPU 路径各画一套 → 窗口与截图不一致 | 验收失真、双倍维护 | 抽出 `compose_frame` 共用（§4.3）；评审必查 | 窗口截图与 `--screenshot` diff 超容差 |
| RI-02 | 夜晚色偏过暗/过蓝，小人看不清 | 观感反降 | 夜晚乘色下限夹紧 + 自发光 1.8× + 实拍调参 | 试玩 Q3 出现「看不清」 |
| RI-03 | 粒子用墙钟/RNG 破确定性 | L1 门禁红 | 只用 tick/display_ms + `hash`；单测双跑 `fnv1a64` | 双跑截图不一致 |
| RI-04 | 入场动画/微震导致截图基线抖动 | 截图回归假红 | 脚本 `WaitFrames` 等动画结束后截；测试断言 `shake_offset` 归零 | 截图 diff 呈整屏平移 |
| RI-05 | 观察器原因/目标字段模拟侧未导出（V0-06 未完） | C-08 半成品 | 先以「动作→最小原因」兜底并标注；V0-06 合入后替换 | 观察器仍出现「—」 |
| RI-06 | 派生名与未来 `wb_sim` 权威名冲突 | 读档换名 | 派生函数命名 `default_name(seed,id)` 并约定 V1 沿用；名字不入哈希 | V1 引入 `Person.name` 时 |
| RI-07 | 闪白/闪烁触发光敏不适 | 无障碍问题 | ≤3 Hz、≤100 ms、≤20% 幅度；`减少动效` 关闭；FHE-T19 走查 | 走查反馈 |
| RI-08 | 编年史死亡洪峰刷屏 | 可读性 | 同类合并/按「重要度」过滤（C-09） | 试玩 Q5 说「找不到想看的」 |
| RI-09 | 性能：粒子+色偏叠加导致低配机 <60 FPS | 性能红线 | LUT + 上限 + `quality` 降级阶梯（§4.2） | `metrics.json` 帧时间 >16.6 ms |
| RI-10 | 范围膨胀（顺手做点光/音频/天气） | 拖慢 M9 | 严格按 §6.1 Top 8 与砍单表；V1 项明确不做 | 任务书出现 V1 项 |

### 7.2 验证计划（每个增强都要可执行证据）

1. **单测（`cargo test -p wb_app`，默认 feature 无 bevy）**：`day_phase` 周期/边界；`grade_rt` 在 4 个相位的通道不等式；`shake_offset` 上限与 `减少动效=0`；`particle_frame` 同输入同输出；`default_name` 同 seed 同 id 同名、不同 id 低碰撞率；`format_event` 无裸 key、含姓名/地点占位替换。
2. **无头截图脚本（`wb_app --screenshot-script v0` / `tour.rs`）**：新增步骤断言——`WaitWorld` → `WaitFrames(72)`（入场动画结束）→ 截 `fhe_first_frame.png`；4 时段（`WaitTicks` 到相位点）各 1 张；选神力 → `SetCursor` 预览 → 截「预览圈」→ `ClickWorld` → `WaitTicks(1)` 截「回执/粒子」→ `WaitTicks(5)` 截「后果」→ 打开观察器/编年史各 1 张；全部双跑 `fnv1a64` 一致。
3. **`wb_headless scenario v0_slice`**：由于共用 `compose_frame`，`metrics.json`/截图自动带观感；新增断言 `fx_particles_spawned>0`（神力后）、`chronicle_lines_readable=true`（无 `PERSON #`）。
4. **冷启动试玩 10 问**：按 `AGILE_PLAY_PROTOCOL.md` §6，`playtest-wave-N.md` 预期从 ≤4 升到 ≥7（§5.6 表）；**不伪造**试玩结果，由新鲜上下文子进程实测。
5. **美术审校**：4 张时段截图 + 首帧 + 神力效果图送独立美术审校（「像游戏，不是色块占位」）。

### 7.3 决策请求（给主进程；不预设结论）

- **DR-1**：是否接受「V0 的 juice 全部在 `wb_app/src/fx/` 纯 CPU 表现层、零模拟改动、不进存档」的边界（本文 §4）？建议接受。
- **DR-2**：C-08 人名是走「表现层确定性派生（`default_name(seed,id)`，V1 由 `wb_sim` 接管）」还是立即在 `wb_sim::life::Person` 加权威 `name` 字段（需 `[CONTRACT-CHANGE]` + 存档段增量）？建议前者先落地、后者 V1。
- **DR-3**：默认开局时刻是否定为白昼 `08:00–10:00`（`Y1 SPRING D1 08:00`），使首屏最亮、并在 20–30 s 内自然走到黄昏/夜晚？建议是。
- **DR-4**：是否把 `compose_frame` 抽为窗口/无头共用函数（RI-01 缓解）列为 V0-10/V0-14 的必查项？建议是。

---

## 8. 来源清单（真实 URL + 日期；2026-12-21 经代理访问核对）

| ID | 来源 | URL | 日期 | 核实内容 |
|---|---|---|---|---|
| S01 | GDC Vault《Juice It or Lose It》（Martin Jonasson, Petri Purho；Independent Games Summit / GDC Europe 2012） | https://www.gdcvault.com/play/1016487/Juice-It-or-Lose | 2012（GDC Europe，页面访问 2026-12-21） | 页面标题与摘要原文（particles, children cheering, source code） |
| S02 | YouTube《Juice it or lose it - a talk by Martin Jonasson & Petri Purho》（grapefrukt） | https://www.youtube.com/watch?v=Fy0aCDmgnxg | 上传 2012-05-24 | 标题/频道/发布日期/简介（juicy-breakout 源码链接） |
| S03 | Game Developer《Video: Indies, resist the urge to 'juice it or lose it'》 | https://www.gamedeveloper.com/design/video-indies-resist-the-urge-to-juice-it-or-lose-it- | 2014-10-17 | 摘要原文（juice 与 immersion 的张力） |
| S04 | YouTube《Jan Willem Nijman - Vlambeer - "The art of screenshake" at INDIGO Classes 2013》（Dutch Game Garden） | https://www.youtube.com/watch?v=AJdEqssNZ-U | 上传 2013-12-16 | 标题/频道/简介 |
| S05 | YouTube《Eight Hit Stop Techniques [Design Specifics]》（Masahiro Sakurai on Creating Games） | https://www.youtube.com/watch?v=tycbMSjDDLg | 上传 2022-12-09 | 标题/频道/简介（Smash Bros. Ultimate 的命中停顿） |
| S06 | YouTube《Secrets of Game Feel and Juice》（Game Maker's Toolkit） | https://www.youtube.com/watch?v=216_5nu4aVQ | 上传 2015-02-17 | 标题/频道/简介 |
| S07 | Jakob Nielsen《Response Times: The 3 Important Limits》（NN/g） | https://www.nngroup.com/articles/response-times-3-important-limits/ | 1993-01-01（页面标注） | 0.1 s / 1.0 s / 10 s 原文与进度条建议 |
| S08 | Katie Sherwin《Progress Indicators Make a Slow System Less Insufferable》（NN/g） | https://www.nngroup.com/articles/progress-indicators/ | 2014-10-26 | >1 s 用进度指示；2–10 s 百分比；>10 s 给估计 |
| S09 | Glenn Fiedler《Fix Your Timestep!》（Gaffer On Games） | https://gafferongames.com/post/fix_your_timestep/ | 2004-06-10（页面标注） | 固定步长累加器伪代码与 spiral of death |
| S10 | Bevy 文档 `bevy::time::Fixed` | https://docs.rs/bevy/latest/bevy/time/struct.Fixed.html | 访问 2026-12-21 | 固定时间步文档原文（overstep 累加、每帧 0/1/多次运行） |
| S11 | GitHub `jgayfer/bevy_light_2d`（MIT） | https://github.com/jgayfer/bevy_light_2d | 访问 2026-12-21（320 stars / 165 commits） | 通用 2D 光照 Bevy 库（V1 备选，V0 不引入） |
| S12 | Steam 商店页《WorldBox - God Simulator》 | https://store.steampowered.com/app/1206560/WorldBox__God_Simulator/ | 访问 2026-12-21 | 商店描述原文 |
| S12b | YouTube 官方《WorldBox - God Simulator Trailer》（Maxim Karpenko） | https://www.youtube.com/watch?v=9RzAgcnK-fU | 上传 2021-01-02 | 官方预告（简介） |
| S12c | Steam 公告（Steam News API appid 1206560）：《Monoliths have awakened! Update 0.50.5》 | https://store.steampowered.com/news/app/1206560/view/1802354289564347 | 2025-06-12 | 内容清单（Subspecies/Genes/Languages/Religions/Families/Tons of new powers/Unit possession 等） |
| S12d | Steam 公告《0.51.0 - ArmyBox》 | https://store.steampowered.com/news/app/1206560/view/1810503566418247 | 2025-09-11 | 公告正文与 showcase GIF 说明（Armies meta object） |
| S12e | Steam 公告《Dev Update: Meta Control and ChessBox》 | https://store.steampowered.com/news/app/1206560/view/1834602721196557 | 2026-06-07 | 「sneaky gifs from the upcoming update」正文 |
| S13 | Steam 商店页《RimWorld》 | https://store.steampowered.com/app/294100/RimWorld/ | 访问 2026-12-21 | 商店描述原文（intelligent AI storyteller） |
| S13b | YouTube《RimWorld: Contrarian, Ridiculous, and Impossible Game Design Methods》（GDC 2017，Tynan Sylvester；GDC 频道上传） | https://www.youtube.com/watch?v=VdqhHKjepiE | 上传 2019-05-16（演讲 2017） | 简介原文（story generator） |
| S13c | RimWorld Wiki《AI Storytellers》 | https://rimworldwiki.com/wiki/Storyteller | 访问 2026-12-21 | Cassandra/Phoebe/Randy、adaptation、无边界的「unseeable God」 |
| S13d | Steam 公告《Pick your storyteller!》 | https://store.steampowered.com/news/app/294100/view/1847286114029498 | 2026-10-21 | 三位 storyteller 的 Pin 公告（文化符号化） |
| S14 | RimWorld Wiki《Learning helper》 | https://rimworldwiki.com/wiki/Learning_helper | 访问 2026-12-21 | 「If something happens relating to a concept the player hasn't learned, that lesson will be activated」 |
| S15 | Wikipedia《Rain World》 | https://en.wikipedia.org/wiki/Rain_World | 访问 2026-12-21 | 生态独立于玩家、程序化动画、Safari 模式、开发段 |
| S15b | YouTube《The Rain World Animation Process》（GDC 2016 Animation Bootcamp；GDC 频道上传） | https://www.youtube.com/watch?v=sVntwsrjNe4 | 上传 2017-07-15（演讲 2016） | 标题/简介 |
| S15c | YouTube《Rain World: An AI Post-Mortem》（AI and Games Conference 2024，Joar Jakobsson & James Therrien） | https://www.youtube.com/watch?v=7wZmOEovSdc | 上传 2025-04-24 | 简介原文（AI as fundamental building block） |
| S16 | Wikipedia《Sea of Stars》 | https://en.wikipedia.org/wiki/Sea_of_Stars | 访问 2026-12-21 | 开发段原文（dynamic lighting consistent with pixel art，6 个月） |
| S16b | Steam 商店页《Sea of Stars: Sunset Edition》 | https://store.steampowered.com/app/1244090/Sea_of_Stars/ | 访问 2026-12-21 | 商店描述 |
| S16c | YouTube《The Making of Sea of Stars | Escapist Documentary》（The Escapist） | https://www.youtube.com/watch?v=NvsDBAcKFDw | 上传 2023-08-15 | 标题/简介 |
| S17 | Wikipedia《Stardew Valley》 | https://en.wikipedia.org/wiki/Stardew_Valley | 访问 2026-12-21 | 单人开发（美术/音乐/音效）、评论「lighting effects, as magical」 |
| S18 | Dwarf Fortress Wiki《Legends》 | https://dwarffortresswiki.org/index.php/Legends | 访问 2026-12-21 | Legends 模式原文（histories of each civilization / any figure / chronological events） |
| S19 | YouTube《Half-Life 2's Invisible Tutorial》（Game Maker's Toolkit） | https://www.youtube.com/watch?v=MMggqenxuZc | 上传 2015-01-26 | 标题/简介 |
| S20 | YouTube《Can we Improve Tutorials for Complex Games?》（Game Maker's Toolkit） | https://www.youtube.com/watch?v=-GV814cWiAw | 上传 2021-05-31 | 简介原文（strategy/simulation tutorials） |
| S21 | YouTube《From Rational to Emotional: Designs that Increase Player Retention》（GDC 2017，Jim Brown / Epic；GDC 频道上传） | https://www.youtube.com/watch?v=_Hjm9LLSICg | 上传 2017-04-03（演讲 2017） | 简介原文（enduring emotional ties） |
| S22 | YouTube《ThursDev: First Time User Experience - FTUE & Player retention through your crucial first minutes》 | https://www.youtube.com/watch?v=Ti9eXM7tvm4 | 上传 2017-10-05 | 标题/简介 |
| S23 | YouTube《How to Keep Players Engaged (Without Being Evil)》（Game Maker's Toolkit） | https://www.youtube.com/watch?v=hbzGO_Qonu0 | 上传 2018-04-06 | 标题/简介 |
| S24 | Lospec《Pixel Art Tutorials》索引 | https://lospec.com/pixel-art-tutorials | 访问 2026-12-21 | 像素画教程/调色板/抖动/动画分类索引 |
| S25 | Wikipedia《WorldBox》《RimWorld》《Dwarf Fortress》《Stardew Valley》摘要 | https://en.wikipedia.org/wiki/WorldBox 等 | 访问 2026-12-21 | 基本事实（2012 sandbox by Maxim Karpenko；RimWorld 2013 EA/2018 1.0 Ludeon；DF 2002 起开发 2006 alpha） |

> 说明：S12c/S12d/S12e/S13d 均为 Steam 新闻页 `store.steampowered.com/news/app/<appid>/view/<gid>` 形态（与 Steam News API `ISteamNews/GetNewsForApp` 返回的 gid 一致，已验证 200 且 `<title>` 为对应公告标题；原始 API JSON 落盘于 `web_refs/idea-i11-first-minute/search/steamnews_*.json`）。
> 抓取脚本与原始页面快照保存在 `E:/新worldbox项目调查/参考项目/web_refs/idea-i11-first-minute/`（`search/`、`pages/`、`yt.py`、`ytinfo.py`、`fetch.py`、`excerpt.py`、`ddg.py`）——DuckDuckGo/Bing 在多次请求后触发反爬挑战，实际来源定位改用 YouTube 搜索 JSON、Steam API、Wikipedia REST/API 与已知权威页面直接抓取。

---

## 9. 自检（证据纪律与局限）

1. **是否每条建议都给了落点文件/行号？** 是：全部落在 `crates/wb_app/src/{raster,headless,app_shell,tour,screens/,ui/,hud/,panels/}` 与 `crates/wb_render/src/{lighting,palette,anim,shaders}.rs`，行号经 2026-12-21 读取核对（main `785dd4d`）。
2. **是否与既有口径冲突？** 未新造阈值：时间阈值引 S07；性能引 `PERF_BUDGET.md`/V0-P15；toast 上限引 `ui/toast.rs`（3 条）；四时段色值引 `lighting.rs` `KEYS`；帧数引 ART-12/13。唯一「设计初值」为开局时刻（08:00–10:00）、夜晚压暗系数、粒子上限与微震幅度，均已标注 `[设计初值]`。
3. **是否量化了成本？** 是（S/M/L + 会话数 + 每帧 ms 推算 + 风险 + 重访信号）。
4. **是否可证伪？** 是：§7.2 给出单测、截图脚本、`v0_slice` 断言、试玩 10 问预期与美术审校五层证据；试玩分数为预测，未实测。
5. **主要局限**：① 外部视频未逐帧观看，游戏画面细节引用为公开文字摘要/归纳；② 未运行 `wb_app`/`cargo test`（本子进程只做探索，不改代码）；③ 每帧耗时与 1024² 加载耗时为推算/引既有记录，未在本机复测；④ 部分截图来自历史 commit（`tests/screenshots/`），最新 main 是否已修需实现任务开工前复核；⑤ 观察器原因/目标字段的模拟侧就绪度取决于 V0-06/V0-17 进度。

---

## 10. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-21 | 首版落盘（子进程 `ideas-i11-first-minute`）：外部来源 S01–S25（真实 URL+日期）、10 条原则、现状冷感诊断 J-01…J-14、候选增强 C-01…C-20、合规分析（确定性/性能/分层/D46/D40）、六项专项评估（首屏 3 秒/四时段色偏与粒子/神力六件套/观察器一生故事/加载进度条/10 问得分预期）、Top 8 与 V1/拒绝清单、风险与验证计划、决策请求 DR-1…DR-4。 |
