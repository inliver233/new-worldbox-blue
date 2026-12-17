# 扩展调研：可玩优先的敏捷开发、MVP 与"先做出真正可玩版本"——世界模拟 / 上帝模拟 / 殖民地模拟方法论（ext-research-agile-mvp-playable）

> **元信息**：任务 `research-agile-mvp-gamedev`（U42：敏捷开发、避免细节牛角尖、必要 MVP/最小实现、尽快拿到可玩版本但不降质量与目标）。成稿 2026-12-18。来源 50+ 条（编号 S01–S57，见 §8 与 `web_refs/agile-mvp/SOURCES.md`；网页快照在 `web_refs/agile-mvp/raw/`）。不读 `repos/`；案例只用公开网页、开发者公告/博客、GDC 演讲与百科/媒体。
> **证据标记**：`[原文]`＝直接抓到的网页/公告/博客原文；`[二手]`＝百科/媒体/第三方教程；`[摘要]`＝演讲的第三方/AI 摘要（lectern.tv）；`[搜索摘要]`＝页面直连被墙，仅引搜索引擎摘要；`[推断]`＝本报告的外推；`[建议]`＝给《新世界盒》的具体建议。
> **用途**：供主进程裁决/规划、任务书作者改写 V0/V1 任务、审校与合并 runner 执行 P0–P3 分级、冷启动试玩子进程按脚本验收。不改任何其他蓝图正文。

---

## 0. 一页结论（TL;DR）

1. **"可玩优先"不等于"降质量"，而是"固定时间、护住质量红线、用优先级砍范围"**。Agile Business Consortium 的定义句是 "fix the time, protect quality and use priority to manage scope"（固定时间、保护质量、用优先级管理范围）`[原文 S51]`；Shape Up 的说法是 "fixed time, variable scope"（时间固定、范围可变）`[原文 S46 Ch.3]`。因此 U42 的"尽快可玩但不降质量与目标"可以落成一句可执行纪律：**砍的是"做什么"（scope），不是"做多好"（red lines）**。
2. **三个词必须分开用**：*prototype/MVP* 回答"这游戏该不该做 / 核心循环好不好玩"；*vertical slice（垂直切片）* 回答"我们能不能按成品质量标准做出来"；*content expansion* 才是"加量"。Rami Ismail：`"The Vertical Slice, instead of proving out that the game works, proves that you can create that game."` `[搜索摘要 S40]`；GDC 2015 的 Volition 讲稿把垂直切片定位为 **pre-production → production 的闸门**：`能否交付预期 Player Experience？技术债是否可接受？` `[原文 S37/S38]`。`[建议]` 我们的 V0（M9）= "首次可玩 + 薄垂直切片"，V1（M10）= 内容版；两者之间必须有一道明确的闸门（§3.6）。
3. **垂直切片按"玩家体验 → 核心循环 → 功能 → 系统"倒推**，不是功能清单；并把交付拆成三段：**Get it working → Get it working right → Polish it**；同时**量化技术债**（含性能预算）`[原文 S38]`。`[建议]` V0 的 4 个波次直接映射为"能跑（walking skeleton）→ 跑对（真实数据/存档/确定性）→ 打磨（美术/反馈/试玩）"。
4. **最小闭环的判断标准是"进不进玩家脑子"**。Tynan Sylvester（RimWorld 作者，2013 年写于《The Simulation Dream》）：`"anything in the Game Model that doesn't copy into the Player Model is worthless"`；并提出 **Story-Richness**（互动中"对玩家有趣"的比例）、**minimum representation**（用支持你要讲的故事的最少表示）与 **Option 0 – Skip it**（永远把"不做"列为候选）`[原文 S08]`。`[建议]` 我们 D40"可观察因果 / 反馈闭环"与这条完全同向：**凡是在屏幕上不可见、在观察器/事件流里读不到的系统，在 V0 一律按"不存在"处理**。
5. **案例的共同节奏是"先一个能反复玩的小闭环，再按主题扩更新"**：RimWorld 2013-09 公布、先做了 5 个方向原型（Prototype Pack）`[原文 S06]`，2013-11-04 首个公开 pre-alpha，2014-01-27 Alpha 1 仍是"存储/搬运/导师/美术/部分 Mod"，2016-07-15 才上 Steam EA（Alpha 14），2018-10-17 1.0（团队 2–3 人）`[原文 S01/S02；二手 S05]`。Dwarf Fortress 2002 开工、2006-08-08 公开 ASCII alpha、2007 才加 z 轴、**16 年后**（2022-12-06）才在 Steam 出图形版`[二手 S11/S13]`。Rain World 首个原型只有三种生物：蝙蝠、吃蝙蝠的蛞蝓猫、吃蛞蝓猫的蜥蜴`[原文 S14]`。WorldBox 从 2011 Flash 玩具 → 2012 Newgrounds → 2018-12 Android → 2021-12-02 Steam EA → 0.8 "Civilization Update"（2021-04-20）才成体系`[二手 S15；原文 S16]`。
6. **Early Access 的成功样本都满足三条**（Prison Architect 是教科书）：① 首个 alpha 本身就是"可玩的 4–5 小时体验"（Mark Morris：`"What we delivered even with alpha 1 was an enjoyable four- to five-hour game experience. That's critical to making early access work."`）；② 固定节奏更新（3 年几乎每月一更；Factorio 从 2013-09-27 起每周五 FFF `[原文 S30]`；Caves of Qud 每周更新 `[二手 S34]`）；③ 不承诺超出能力的东西（Morris：`"Never promise anything at all."`）`[二手 S26/S25]`。
7. **对《新世界盒》V0/V1/M9 的总判断**：V0_PLAYABLE_SLICE 的方向（单一 `GameSession` 真相、V0-P01…P18 玩家可见清单、明确 WON'T、先闭环后广度）与上述方法论一致，**不需要推翻**；需要补的是 **执行机制**：① "walking skeleton" 先行（比 V0-12 更早的端到端细线）；② 垂直切片的"成品美术"只覆盖窄样本，其余降为"可辨识但简化"；③ 预置砍单顺序与断路器；④ P2 审校项默认进 backlog、不阻塞合并；⑤ 每 wave 一次冷启动试玩 + 自动可玩门禁；⑥ 三本台账（可玩 / 质量 / 代码架构）每 wave 各报一行。详见 §3.6、§4、§6。
8. **本项目当前最大风险不是"没想法"，而是"P2 完美主义 + 内容广度先行 + 多分支集成"**：近期审校单条就挂 8–17 个 P2（如 seedshare-v2 P2×8、i5-atlas P2×17），而 V0 关键路径仍有 10 个任务、19 个任务总表；`[建议]` 用 P0–P3 分级 + "P2 默认 backlog、机械且 <15 分钟的才顺手修"把审校从"完美闸门"改为"风险闸门"，把主进程注意力留给"可玩闭环"。

---

## 1. 可玩优先的开发方法论

### 1.1 概念对齐（先统一语言）

| 概念 | 一句话定义 | 回答的问题 | 常见误用 | 出处 | 对《新世界盒》的落点 |
|---|---|---|---|---|---|
| Prototype（原型） | 便宜、可丢弃、为回答**一个问题**而做 | "这个机制好玩吗/可行吗？" | 把原型当产品直接堆功能 | `[原文 S35/S36/S41]`、Rami Ismail `[搜索摘要 S40]` | 在各系统"逻辑测试"阶段用；用完归档，不背着走 |
| MVP（最小可行产品） | 用最少投入获得最多"已验证学习"的版本（Eric Ries，经 Lean Startup 普及） | "值不值得做？核心循环成立吗？" | 把"半成品/删减版"叫 MVP，或当成质量借口 | `[二手 S52]`；`[二手 S42/S44]` | V0 的"最小可玩闭环"（V0-P01…P12 的子集） |
| Vertical Slice（垂直切片） | 取游戏的一小段，让**所有层**（输入/玩法/美术/音频/UI/存档/性能/打包）按**接近成品质量**合在一起跑通 | "我们能不能按成品标准做出来？成本多少？" | 做成 10 分钟"演示特供"（demo-itis）；或只做玩法不接管线 | `[原文 S37/S38]`、`[二手 S42/S44]`、`[搜索摘要 S40]` | V0 = 首次可玩垂直切片（M9）；美术只对窄样本达到成品线 |
| First Playable（首次可玩）/ Walking Skeleton | 第一条端到端可玩的细线（能启动→看到世界→时间流动→做一个动作→存读档） | "整条管线通了吗？" | 等到所有模块完美才集成 | `[原文 S38]`（Player Experience 优先）、`[推断]` | **建议新增**：V0 的第一道子闸门（§4.2） |
| Greybox / Blockout | 用简单形/色验证布局、节奏、尺寸，不做美术 | "结构对吗？" | 长期停在灰盒；或跳过灰盒直接堆美术导致返工 | `[二手 S42]`、`[原文 S38]`（"Representative of Final Quality"） | 本项目的"程序化/占位"阶段；但 V0 出口画面按 D40/V0 要求必须是真实像素美术 |
| Art Pass / Polish | 在已验证结构上做美术、动效、音效、手感（juice） | "看得懂、看得爽吗？" | 先打磨后验证（在错误结构上抛光大返工） | `[原文 S39]`、`[原文 S38]`（第三段 Polish it） | A1-lite / V0 美术包；只在"跑对"之后全面铺开 |
| Alpha / Beta / Gold | 业界里程碑：Alpha≈主要系统齐但占位；Beta≈内容完、修 bug；Gold≈可发布 | "离可发布还有多远？" | 把"能编译"当 Alpha | `[二手 S43]` | 对应 M10（内容版）/V2 / V4 |
| Demo | 面向外部展示的切片；**不等同**垂直切片 | "怎么卖相？" | 为 Demo 写假数据/特供分支 | `[原文 S38]` | 明令禁止（D40；V0 §6.2 #10） |

**要点**：本项目把 V0 叫做"最小可玩垂直切片"，实际上同时承担了 *first playable* 与 *vertical slice* 两个职责。`[建议]` 在文档里把两件事分开验收：**"能玩"**（V0-A 级）先过，**"切片质量"**（V0-B 级与质量门）随后补齐到 M9 出口——否则会出现"因为海量美术/面板任务未完成，所以第一次可玩被无限推迟"的典型卡死。

### 1.2 有出处的方法论清单（每条：原文要点 → 对本项目的用法）

#### M-1 固定时间、可变范围；appetite 而不是 estimate（Shape Up，2019）`[原文 S46/S47]`

- 原意：`"Estimates start with a design and end with a number. Appetites start with a number and end with a design."`（估算是先有设计再算数；appetite 是先定时间盒，再倒逼设计）。时间盒只有两档：**Small Batch**（1 设计 + 1–2 程序，1–2 周）与 **Big Batch**（同等人力 6 周）；Basecamp 用 **6 周 cycle + 2 周 cooldown**。每个 cycle 是"下注（bet）"而非"从 backlog 里挑单"。
- 防失控机制：
  - **Circuit breaker（断路器）**：6 周做不完，项目默认"不发生"；不靠加班硬塞。`"Without a deadline, they could easily delay the project for changes that don't actually deserve the extra time."`
  - **Scope grows like grass**：`"Scope creep isn't the fault of bad clients, bad managers, or bad programmers."` 范围是自然长出来的，必须主动问：`"Is this a must-have for the new feature? Could we ship without this? What happens if we don't do this?"`
  - **Scope hammering（锤范围）**：把"必须"与"nice-to-have（~）"分开；`"The act of marking them as a nice-to-have is the scope hammering."`
  - **Cutting scope isn't lowering quality**：把比较基准从"完美理想"换成"基线"；砍掉的是范围，不是把已选范围做糙。
  - **No backlogs**：`"Backlogs are a big weight we don't need to carry."` 大量积压项制造"永远落后"的错觉并消耗 grooming 时间；Basecamp 只保留"少数潜在 bet"。
  - **Pitch 五要素**：Problem、Appetite、Solution、Rabbit holes（预判的坑）、**No-gos**（明确不做）`[原文 S46 Ch.6]`。
- `[建议]` 直接映射到本项目：
  - 把"子进程一轮（1 个子进程会话）"当作 Small Batch 的原子单位；**任务书必须写 Appetite 与 No-gos**（模板见 §6.7）；超过 M 的任务必须先切分，**禁止无切分的 L/XL 任务书**。
  - "wave" = 我们的 cycle；每 wave 末尾留 10–20% 时间做 cooldown（修 P0/P1、清 backlog、写下一 wave 任务书），对应 6 周/2 周的 25% 但压缩到半天级。
  - "no backlogs" 不要照搬到我们的缺陷/审校 P2 台账（工程上需要可检索），但要学它的精神：**backlog 只保留 P0–P3 四档、每个条目带一行处置理由与阶段；不搞每周全量 groom**。

#### M-2 Timeboxing（Agile Business Consortium，2026）`[原文 S51]`

- 原文金句：`"Timeboxing is a simple but powerful agile technique: fix the time, protect quality and use priority to manage scope."` 以及 `"Instead of asking, 'How long will it take to finish everything?', timeboxing asks, 'What is the most valuable outcome we can deliver in the time available?'"`
- Scrum 里所有事件都是 timeboxed 的（Sprint、Daily、Review、Retro）`[二手 S48]`。
- `[建议]` 这是 U42 最直接的依据：**到点先以最小实现合入，后续优化入 backlog**——这在敏捷里不是妥协，而是 timeboxing 的标准操作："护住质量（红线），用优先级（P0/P1/P2/P3）砍范围"。

#### M-3 Definition of Done 与"可用的增量"（Scrum Guide 2020）`[原文 S48]`

- 原文：`"Work cannot be considered part of an Increment unless it meets the Definition of Done."`；`"In order to provide value, the Increment must be usable."`；未达 DoD 的条目"不能发布，甚至不能在 Sprint Review 展示，回到 Product Backlog"。
- `[建议]` 把 DoD 写成"可运行、可玩、可验证"三条硬线（§6.4），且**"该增量必须 usable"** → 每个合并的任务必须"能被玩家通过 `wb_app` 或 `wb_headless scenario` 实际碰到"，与 V0_PLAYABLE_SLICE §4.1"禁止只被单测调用的演示模块"同义。

#### M-4 工作软件是首要进度度量（Agile Manifesto，2001）`[原文 S49]`

- 四条价值：`Individuals and interactions over processes and tools / Working software over comprehensive documentation / Customer collaboration over contract negotiation / Responding to change over following a plan`；原则 7：`Working software is the primary measure of progress`；原则 10：`Simplicity—the art of maximizing the amount of work not done—is essential`。
- `[建议]` 我们的"进度"口径应改为 **"主分支上可玩 build 的 V0-P 通过数 + 连续可玩分钟数 + 冷启动试玩评分"**，而不是"合并了多少报告/任务"。这与 D40"不以 demo 数量充当进度"一致，但给出了可量化指标。

#### M-5 7 天原型法与"剪得只剩玩具"（Experimental Gameplay Project，Gamasutra 2005-10-26）`[原文 S35/S36]`

- 规则：`1. Each game must be made in less than seven days, 2. Each game must be made by exactly one person, 3. Each game must be based around a common theme`（Juul 转述 `[原文 S36]`）。
- Cut-Out List（可直接引用的规则名）：`Embrace the Possibility of Failure`；`Enforce Short Development Cycles (More Time != More Quality)`；`Constrain Creativity to Make You Want it Even More`；`Gather a Kickass Team and an Objective Advisor`；`Develop in Parallel for Maximum Splatter`；`Formal Brainstorming Has a 0% Success Rate`；`Simulate in Your Head – Pre-Prototype the Prototype`；**`Build the Toy First`**；**`If You Can Get Away With it, Fake it`**；**`Cut Your Losses and "Learn When to Shoot Your Baby in the Crib"`**；`Heavy Theming Will Not Salvage Bad Design ("You Can't Polish a Turd")`；`But Overall Aesthetic Matters! Apply a Healthy Spread of Art, Sound, and Music`；**`Nobody Cares About Your Great Engineering`**；`Complexity is Not Necessary for Fun`；`Create a Sense of Ownership to Keep 'em Crawling Back for More`；`"Experimental" Does Not Mean "Complex"`；`Build Toward a Well Defined Goal`；`Make it Juicy!`
- Juul 的补丁：`"it is easier to prototype the basic mechanics and controls in such a short time, but that it's harder to get to the 'game'"`；他建议把两周拆成"第一周机制/操作，第二周玩法调优与进程"`[原文 S36]`。这正是 **"能跑 → 跑对"** 两段式的早期版本。
- `[建议]` 对 1 人 + AI 子进程团队：**1 个子进程 = 1 个 prototype slot**（一个任务只回答一个"可玩问题"）；"Fake it" 允许用 mock/临时常量/最小数据表先把闭环打通，但必须标注 `FAKE:` 并建一个 P1/P2 的替换条目，**不得进入 M9 出口**（与 D40 不冲突）。"Nobody Cares About Your Great Engineering"提醒我们：漂亮的抽象如果没让游戏更可玩，在 MVP 期优先级应低于"进主循环 + 可见反馈"。

#### M-6 垂直切片：玩家体验优先、三段式、量化技术债（GDC 2015，Volition 的 Greg Donovan）`[原文 S37/S38]`

- 定义：`"A section (level, gameplay duration, X number of missions, whatever) of the full game that successfully communicates the team's intended PLAYER EXPERIENCE by having major systems and features proved out in preproduction, working together. Assets are typically not final, but they are or should be - as best as possible - Representative of Final Quality"`。
- 作为闸门的两个问题：`Is the game delivering on intended player experience?` 与 `Do you have an acceptable level of Technical Debt?`（注意：`"Tech Debt here refers to establishing performance budgets in addition to correctly architecting systems and features."`——性能预算就是技术债的一部分）。
- 做法：`"Focus on a Player Experience. Not a list of features. If you define the Player Experience first, the features, core gameplay, and tech needed to support these will necessarily follow."`；顺序 `PX → Core → Features → Systems`。
- 拆成多阶段里程碑：`"Make the vertical slice multiple milestones... Get it working, Get it Working Right, and then Polish it"`；`"This deliverable will take longer than you think."`
- 三条典型失败：`Too Big / Too Many Questions / Too Many Things`；`"You're going to miss some things and you're going to fail in some areas. That's okay."`
- 历史数字：Saints Row 1 的垂直切片做了 5 个 phase（"Phase 5"），只是城市 4 个街区；Saints Row IV 的"ETD"做到 7 小时可玩内容、花掉 100+ 人月，被定性为"ideal model but unrealistic"——**切片不是越完整越好**。
- `[建议]` ① V0 的出口条件应写成"Player Experience 句"（V0_PLAYABLE_SLICE §0 已有一句定义，保持）；② V0 内部的三个子闸门：`能跑`（walking skeleton）→ `跑对`（真实数据/存档/确定性/不拼接）→ `打磨`（美术/反馈/试玩）；③ 在 V0 出口评审里加一栏"技术债量化表"（性能差距、mock 残留、缺测模块、待替换实现），作为 M10 的输入，而不是当阻塞项。

#### M-7 "Find the fun"：最小原型 + 持续 playtest（Jane Friedhoff，2016）`[原文 S41]`

- 原文：`"You cut absolutely everything and build the tiniest thing possible first"`；`"if you think your prototype is the simplest it can be, it probably isn't"`（她的 Slam City Oracles 直到删掉"投掷"只剩"一键 + 一摇杆"才真正好玩）；`"Playtest it constantly"`；`"it's very unlikely that you'll be correct about your guesses with regard to where people will have fun"`。
- `[建议]` 对应到"上帝模拟"：不要把"41 神力 + 26 群系 + 文明政治"一次性摆上来；先用"火 + 水 + 一群会饿会死的小人 + 一个会吃人的动物 + 一条可读事件"验证"看世界被自己改变并读懂因果"是否好玩、愿不愿意再看 10 分钟"。

#### M-8 Player Model Principle、Story-Richness 与"最小表示"（Tynan Sylvester，2013）`[原文 S08]`

- Player Model Principle：`"The whole value of a game is in the mental model of itself it projects into the player's mind."`；`"anything in the Game Model that doesn't copy into the Player Model is worthless."` 反例：Ultima Online 的虚拟生态被玩家杀光、无人察觉，最终被整段删除；BioShock 早期生态同样被砍。
- Story-Richness（他自造词）：`"The percentage of interactions in a game that are interesting to the player."` 结论：`"a simulation game can't be a faithful simulation of its subject matter! It has to be a narratively condensed, intensified version"`。
- 方法：`"Choose the minimum representation that supports the kinds of stories you want to generate."`（食物分几类？数百种/按类/按品质/一种/零种——按你要讲的故事选最少的那档，`"In general, lean on the simple side"`）；`"hair complexity"`（不影响其他系统的装饰性复杂度：DF 的外貌、PA 的犯罪史，便宜且有味道，可以后加）。
- 决策纪律：`"Option 0 – Skip it ... Option 0 should always be there."`；`"You have to be sure that what you're doing is actually somewhere near the top of that gigantic priority list, because it's easy to get tunnel vision."`；他做作物系统的触发条件是"已在 playtest 中直接而现实地困扰我"。
- `[建议]` 这是本报告对《新世界盒》*最有价值*的一条：我们的蓝图很容易在"数百种生物 × 数万条规则 × 26 群系 × 13 天气 × 9 灾害 × 政治/经济/文化/宗教"上失控。V0 每一个系统都先过三问：**它能在玩家脑内形成可读的因果吗？它是支持哪一类故事的最小表示吗？Option 0（不做）会怎样？** 答不上来的，进 V1/V2 backlog。

#### M-9 Fun-first 与 Juice：可感知后果（Juice It or Lose It，GDC 2012）`[原文 S39]`

- 原意：`"neat little tricks you can apply to any game to make it more satisfying to play"`——粒子、缩放、缓动、音效、屏幕震动等"让已有动作更爽"的层。
- `[建议]` 在上帝模拟里，"反馈闭环"（预览圈、回执 toast、粒子、音效、事件条目、编年史）不是可选的润色，而是 V0 必须项（V0_PLAYABLE_SLICE 判定总则 #3 已写"不允许点下去没反应"）；但它必须由**真实事件/状态变化驱动**，禁止为演示硬编码（V0 §6.2 #10）。Juice 可以排进 V0 的 "Polish" 子闸门，而不是和核心逻辑抢第一批工期。

#### M-10 里程碑与闸门（Indie 里程碑定义）`[二手 S43]`

- 序列：Concept → Prototype → Vertical Slice → Alpha → Beta → Release Candidate → Gold；每个阶段用"能否回答一个明确问题"做闸门（例如垂直切片 gate：是否交付预期体验？技术债是否可接受？）`[原文 S38]`。
- `[建议]` 把 M9（V0）明确定义为 **Vertical Slice gate**，M10（V1）定义为 **Alpha gate**（主要系统齐 + 内容版 + 可反复玩），不把"内容量"当成 M9 的条件。

#### M-11 范围控制工具箱：MVP 三问、MoSCoW、预提交砍单顺序、Ship-Necessary Razor

- **MVP 三问**（Click.[Bam!]，2026-04-29）`[原文 S44]`：`What is the CORE experience?`（一句话："A game where the player [verb] to [goal]"）；`What do players NEED to have fun?`；`What can be added AFTER they're playing?`；`"The most dangerous word in game development isn't 'feature'. It's 'eventually'."`
- **Vertical Slice Test 三问**（同上）：`Can a player experience your complete core loop? Is that experience genuinely compelling? Is everything in the slice actually working (no placeholders standing in for critical functional systems, nothing fundamentally broken)?`；若有人总说 `"it'll be better when X is added"`，把 X 记下来当作 backlog，而不是继续扩切片。
- **MoSCoW**（Must / Should / Could / Won't）与**预提交砍单顺序**（`"decide in advance what you will cut when — not if — you run out of time... a pre-committed cut order turns a panic into a procedure"`）`[二手 S42]`；该文还建议估算时"把直觉数字乘以系数"（`[二手 S42]`，教程建议，非实验数据）。
- **Ship-necessary razor**（Tynan GDC 2017，lectern 摘要）：`"A decision razor that asks whether it is truly impossible to ship a product without a given feature."` `[摘要 S10]`；同一演讲还给了 **Ludeon method**（`"replaces fixed plans with a massive sorted ideas reservoir and short-term to-do lists"`）与 **future knowledge advantage**（`"delaying decisions until necessary, allowing a more knowledgeable future self to make the choice"`）。
- **Feature creep**（Wikipedia）：`"the excessive ongoing expansion or addition of new features"`；`"considered the most common sources of cost and schedule overruns... endangers and can even kill products"` `[二手 S53]`。
- `[建议]` 三件套落地：每个 V0-P 条目过一遍 ship-necessary razor（"没有它 V0 还能不能叫可玩？"——不能的才是 Must）；每个 wave 任务书带 WON'T；在 V0 文档里**现在就写死一张砍单顺序表**（§6.8 给出建议表）。

#### M-12 节奏与 WIP：Kanban 限流 + 固定节奏

- Kanban：`visualize work, limit work in progress, and improve flow`；`WIP limits` 让瓶颈显性化、迫使先完成再开始 `[原文 S50]`。
- Shape Up：6 周 cycle 内"一次整合一个 scope，避免半成品躺着"`[原文 S47]`。
- `[建议]` 子进程团队天然高并发，**瓶颈不在写代码，而在审校与合并**。WIP 限应加在"审校队列"和"合并列车"上（§6.5），并用"没有空余审校槽就不开新实现任务（拉动式）"来避免"40 个分支同时完不成"。

#### M-13 游戏 jam 原型商业化的经验（Game Developer，2015-08-25）`[原文 S54]`

- SUPERHOT 来自 7DFPS 一周 jam：`"time only progresses when you move"`——单一规则高概念、一句话可解释、浏览器可玩带来传播；Double Fine 的 Amnesia Fortnight 用两周内部 jam 生成原型，主项目搁浅后从中挑出 Costume Quest 商业化。
- `[建议]` ① 每个 V0 特性要能用一句话说清"玩家做了什么、世界怎么回应"；② 定期用"内部 jam 模式"（一个新神力/一个新物种在 1 个任务内做到可见可玩）验证管线边际成本；③ 原型阶段就考虑"可分享"（我们的 `--screenshot` / `wb_headless` JSON 即内部传播货币）。

#### M-14 Early Access 节奏的经验（Prison Architect / ONI / Factorio）

- PA：`2012-09-26` 进 EA（`Steam Early Access` 首批，2013）；`"monthly updates for the entire duration"`；`"What began as a fairly simple Theme Prison game now has complicated systems for logic circuits, drugs..."` `[二手 S25]`；Mark Morris：`"We delivered even with alpha 1 an enjoyable four- to five-hour game experience."`、`"We thought that if we picked up 100 players in a couple of weeks... The opposite happened; we did 100,000 in three days"`、Alpha 3 的 fog of war `"made the game unplayable"`，社区即时反馈让他们立刻修正 `[二手 S26]`。
- ONI：先在 Klei 论坛放 Alpha：`"we'd hoped for a few dozen people to try it out and give feedback, but instead over a hundred thousand of you played the game"`；EA（2017-05-18）与 "Agricultural Upgrade" 同发，并先与一小撮社区玩家测实验分支 `[原文 S27]`；2019-07-30 1.0 `[二手 S28]`。
- Factorio：2013-09-27 起 `Every friday we will sum up our weekly progress here` `[原文 S30]`；EA 2016-02-25 → 1.0 2020-08-14 `[二手 S29]`。
- `[建议]` 我们的"EA 前阶段"就是 M9：**M9 的第一个可玩 build 就应该让冷启动试玩子进程像"外部玩家"一样玩 10 分钟并给结构化反馈**，而不是等 M10。更新节奏：每 wave 至少一次可玩 build + 一份试玩/指标记录（§4.7）。

### 1.3 哪些做法对"1 人 + AI 子进程团队"适用（适配表）

| 做法 | 原始场景 | 对我们的适配 | 注意事项 |
|---|---|---|---|
| Scrum（2 周 Sprint、每日站会） | 人类团队 | **不照搬**。我们的"事件"是子进程完成通知；用 **wave（1–2 个工作日）** 作为 Sprint；"站会"=状态表+巡检子进程 | 保留 DoD / Increment 可用 / Review / Retro 内核；不要仪式感 |
| Kanban WIP 限 | 持续流动 | **核心采用**：写者上限、审校队列上限、合并列车 1 列 | 子进程并发 ≠ 有效 WIP；在制品=未合并分支 |
| Shape Up（6 周 + 2 周 cooldown、betting、pitch） | 小产品团队 | **强烈适配**：appetite 记法、pitch 五要素、circuit breaker、no-gos、scope hammering；周期压缩为 wave；cooldown 压成半天 | 不要把 6 周原样套在 1 天 wave 上；保留原则不保留数字 |
| Timeboxing | 通用 | **核心采用**：任务 Appetite S/M；wave 时间盒；到点行为写进任务书 | 时间盒必须提前写、不能事后追认 |
| 垂直切片 | 主机/AAA 制作 | **采用**：V0=M9 切片闸门；美术只对窄样本到成品线；"能跑/跑对/打磨"三段 | 防止切片过大（GDC 的"Too Big"） |
| 7 天原型规则 | 单人 jam | **采用为子进程任务原则**：1 任务 1 问题、Build the Toy First、Fake it(标注)、Shoot your baby | "Fake it" 在 D40 下只能用于中间态，不得在 M9 出口冒充完成 |
| "Find the fun" playtest | 设计者 | **采用但换人**：用"冷启动试玩子进程"充当外部玩家；每 wave 1 次 | 试玩者不读源码、只看构建产物/README/脚本；输出结构化评分卡 |
| 一对一人类文档（GDD 全量） | 传统 | **改为**：单一真源（`V0_PLAYABLE_SLICE.md` + `CONTRACTS-R0.md` + `SHARED_CONTEXT.md`）+ 短任务书；蓝图大部头只做参考 | "Working software over comprehensive documentation"——但契约/验收/证据仍要写入仓库 |
| 面对面评审 | 人类 | **改为**：审校子进程只读审校 + 分级清单 + 合并门禁脚本；主进程只看裁决所需摘要 | 审校时间盒 1 轮；P2 默认 backlog |

---

## 2. 案例研究（10 个 + 横向对比）

> 读法：每个案例只看三件事——**（a）首个公开可玩版本做了什么、没做什么；（b）后来按什么顺序加东西；（c）付出/避免了什么代价**。所有日期与数字均引自 §8 来源；标注 `[原文]/[二手]`。

### 2.1 RimWorld（Ludeon，Tynan Sylvester）

- **时间线**：2012-02 离开 Irrational，先做了若干原型（"resembling Project Zomboid, Smash TV, Football Manager, and Hitman"；一次朋友试玩"两个人玩到凌晨 2 点还不想走——`People were falling asleep but they still wanted to play`"）`[二手 S05]`；2013-09-15 公布；2013-10-02–11-01 Kickstarter 筹得 **CA$268,132（9,498 人）**；**2013-11-04 首个公开 pre-alpha（build 250）**`[原文 S02；二手 S05]`；2014-01-27 **Alpha 1（0.1.334）**；2016-07-15 **Alpha 14 登陆 Steam Early Access**（Tynan 公告转引 `[搜索摘要 S58]`）；2017-11-18 Beta；2018-10-17 1.0；2013–2018 团队 2–3 人`[二手 S05；原文 S01]`。官网至今仍附赠 **"Prototype Pack of five early game designs that eventually became RimWorld"**`[原文 S06]`。
- **Alpha 1 的重点（可玩核心）**：Alpha 1 发布文列的内容是——**Stockpiling（把"天上数字仓库"改成地面上真实物品+储存区+优先级）**、**Adaptive tutor（自适应导师）**、**Modding 起步（部分 XML 外置、开发模式）**、**菜单/角色/服装/发型美术**、大量修复调优与创意内容`[原文 S01]`。注意两点：① 核心是"殖民者—物品—搬运—优先级—事件（Cassandra 袭击者）"闭环，而不是内容量；② 发布文自述：`"Putting everything on the map required re-jiggering a lot of existing systems (which is why we did it now, so we won't have to re-jigger even more systems to do it later)"`——**在系统还少时做结构性重构，比以后便宜**`[原文 S01]`。
- **方法论要点**：① 先做 5 个原型选方向，再公布/众筹；② 早期付费 alpha（自有渠道）→ 近 3 年后才上 Steam EA；③ "story generator" 定位（GDC 2017）：把游戏框成"故事生成器"而非"技能测试"，用 `elastic failure`（渐进失败而非一墙撞死）、`apophenia`（玩家自己补全情感）、`symbolic graphics`、**Ludeon method（海量想法库 + 冒泡排序 + 短期待办）**、`ship-necessary razor` `[摘要 S10；原文 S09]`；④ Tynan 2013 的《The Simulation Dream》已把"最小表示 / 故事丰富度 / 玩家模型"讲透 `[原文 S08]`。
- **教训**：`[建议]` ① 我们的"5 个原型"等价物已经做过（`prototype/sim-core`、`render-demo` 等）——但**原型要收敛成一个可玩方向**，不要长期并行十几个原型；② Alpha 1 的"把资源搬到地图上"像极了我们当前"各模块状态岛 → 统一 `SimSession`"的重构（V0-02）：**现在做，正是最便宜的时候**；③ RimWorld 的"自适应导师"提醒我们：**新手第一分钟的引导/提示是 MVP 可玩性的一部分**（V0 至少要有 toast/帮助最小集）。

### 2.2 Dwarf Fortress（Bay 12，Tarn & Zach Adams）

- **时间线**：2002 年起开发（前作 *Slaves to Armok* 是 3D）`[二手 S11；原文 S12]`；**2006-08-08 公开 Alpha（v0.21.93.19a），默认 ASCII、双人靠捐赠维生**`[二手 S11]`；2007 年加入 z 轴（此前只能在山坡上挖、单层 2D）`[二手 S11]`；2012 年收入 MoMA 展；**2022-12-06 才在 Steam/Itch 发布带像素图与教程的图形版（与 Kitfox 合作）**`[二手 S11/S13]`；社区口号 **"Losing is Fun!"**。
- **Tarn 的原话**（约 2011 年访谈，archive 2013 快照）：`"The earlier game I mentioned, Slaves to Armok, was 3D (such as it was, anyway), and that slowed development quite a bit. It's not just a matter of the time taken adding art to the game either — 3D graphics can really constrain what you do fundamentally. We wouldn't have the fluid simulation we do with any system that departs from a grid."` `[原文 S12]`；维基转述其不用 3D/图形瓦片的原因：流体模拟等特性易做、无版权包袱、不被美术束缚`[二手 S11]`。
- **方法论要点**：① **先让"系统深度 + 可分享的故事"成立，画面可以晚 16 年**（但注意：这适合有独特社区与捐赠模式的两人项目，不适合以"一流像素画面"为卖点的我们）；② 以"故事写作清单"驱动系统：Tarn 与 Zach 先写想看的事件章节，再实现`[二手 S11]`——与 Tynan 的"先定义想生成的故事，再选最小表示"同构；③ **z 轴的教训**：单层 2D 先跑通，但事后加维度会牵动流体/坍塌等系统（重大重构成本）。`[建议]` 映射到我们：**D24 的 1024²/2048²/多层规划属于"z 轴级"决策，必须在 V0 之前用契约/数据布局定死（R0 已做 16B 热层等），而不能等以后再加**。
- **教训**：`[建议]` 不要学 DF 的"画面无限期后置"（我们 D40 明确要成品像素美术），但要学它的"**游戏性靠可理解的小规则相互作用**"与"**允许失败/无终局目标也能好玩**"。

### 2.3 WorldBox（Maxim Karpenko）

- **时间线**：2011 年开始做并在同年发布 Flash 原型，2012 年上 Newgrounds——此时的 WorldBox 就是一个 "God powers + 造物/毁灭" 的玩具`[二手 S15]`；**2018-12 Android、2019-02 iOS、2019-10 Windows**；**2021-12-02 Steam Early Access**（0.12 "STEAMy Biomes"）`[二手 S15；原文 S16/S18]`；之后按**命名大更新**推进：0.5（2020，"Start of Named Updates"，含 Diplomacy 2020-02-22）→ 0.6 Boats（2020-12）→ 0.7 Crabs and Sorcery（2021-03）→ 0.8 **Civilization Update（2021-04-20）**→ 0.10 Culture（2021-09-12）→ 0.12 Steam（2021-12-02）→ 0.14 Everythingbox（2022-05-26）→ 0.21 **MegaBox**（2023-03-12，Ages/Alliances/Clans/War/Plot/Music）→ 0.22 Memorybox → 0.50 Awakening the Monolith → 0.51 Armybox → 0.51.4（2026-05-25）`[原文 S16/S17]`；截止抓取时 Steam 英文评测 **30,453 条、96% 好评**`[原文 S18]`。
- **早期版本里能看到"最小闭环如何长出来"**（官方 changelog `[原文 S16]`）：
  - `0.1.40`（2019-02-27）：`NEW city system. Villages grow huge now`；`farms are built only after village have 10+ population`；新增熊/僵尸；村民从房屋出生；`units will build animation` 等——**先从"神造物/造灾难"跨到"会自己长的小社会"**。
  - `0.1.50`（2019-03-17）：`new power: display village borders`；`select village / change village name`；皮肤/武器/游泳动画；**给玩家"可读性工具"（边界、村名、单位信息）**。
  - `0.8.0 Civilization Update`（2021-04-20）：新建筑精灵、废墟精灵、`spectator mode! You can now watch your units work and live their lives. If they die, you'll follow their killer automatically`——**"旁观者模式/跟随"直接服务"看故事"**。
- **方法论要点**：① 起步是**纯沙盒玩具（神力→可见即时反馈）**，文明/政治是 7–9 年后才加深的系统；② 用**命名主题更新**（Boats / Civilization / Culture / Armybox）组织迭代，每个更新有一个"可一句话说清的卖点"；③ 界面/可读性工具（边界、选择面板、旁观者）与模拟深度同等重要；④ 评价（RPS/PC Gamer `[二手 S21/S22/S23]`）强调的是"看边界伸缩、文明崩塌"的**可观察戏剧性**，而不是数值复杂度。
- **教训**：`[建议]` 我们的 V0 应先拿回 WorldBox 在 2012 年就有的东西——"**神力→即时可见后果→想看下一眼**"，再加"观察器/编年史"这两个比 WorldBox 早期更强的可读性工具；文明/政治/文化/宗教永远排在"火、水、生物、人、事件"这些直接反馈之后。

### 2.4 Rain World（Videocult）

- **时间线**：2011 年 Joar Jakobsson 在首尔交换时开始做程序化动画原型；最初设想只有**三种生物**：`"the little bat, and the slugcat that eats the bat, and then the lizard which eats the slugcat"`；这套"三位一体"本身已经足够有趣，他才开始搭小世界；**Kickstarter（2014）筹得 $63,255 之后 scope 才真正膨胀**（更多生物、更大更多样的世界）；2017-03-28 前发售`[原文 S14]`。
- **AI 哲学**：`"Instead of thinking 'how can I make this creature act and serve as an obstacle in the game', I went at it from the angle of 'how can I make this creature behave in such a way that it can find food and move around and get back to its home before the night comes'"`；生物在玩家视野外也照常活着`[原文 S14]`。
- **代价**：太自主的生态系统会产出"无解局面"；团队事后必须加 karma 符号做区域门控，并在发售前发现部分主播开局连续遭遇无解 RNG 直接流失（`"dice rolls"`）`[原文 S14]`。
- **教训**：`[建议]` ① "**生态三位一体**"（生产者/猎物/捕食者）就是生态 MVP 的最小表示——我们的 V0-06 应以"人 + 2–4 种动物（含至少一组捕食关系）"为限，而非 12+ 物种；② **生态优先先于内容量**；③ 自主 AI 的副作用（无解/不公平/开局劝退）必须在 V0 用"出生点附近安全窗 + 事件可控"规避，并在冷启动试玩里专门观察前 3 分钟是否被随机劝退。

### 2.5 Prison Architect（Introversion）

- **时间线**：**2012-09-26 进入 Early Access**（2013 年 Steam EA 首批之一）；**几乎每月更新，持续 3 年**；**2015-10-06 正式发售**`[二手 S25]`；据 Slate 转引 Eurogamer，发售前销量 125 万份、收入 1,900 万美元+`[二手 S26]`；发售时用户破百万。
- **关键引语**（Slate 对 Mark Morris 的访谈）`[二手 S26]`：
  - `"What we delivered even with alpha 1 was an enjoyable four- to five-hour game experience. That's critical to making early access work."`
  - `"We thought that if we picked up 100 players in a couple of weeks, that would be an audience that would justify continued development. The opposite happened; we did 100,000 in three days."`
  - `"Never promise anything at all."`
  - Alpha 3 的 fog of war `"made the game unplayable"`，社区近乎一致的即时反馈让公司马上回滚/修正。
- **RPS 的观察**：`"Where many early access games stumble or go long periods without updates, Prison Architect has had monthly updates for the entire duration of its development. What began as a fairly simple Theme Prison game now has complicated systems for logic circuits, drugs, and a situation by which your own avatar can be sent to your prison for criminal negligence."` `[二手 S25]`
- **教训**：`[建议]` ① **首个可玩版本要"本身就是一个能玩几小时的小游戏"**，而不是"各系统钩子"——对应我们的 V0 必须"从主菜单到存读档一条龙 + 10 分钟不崩 + 愿意再看 10 分钟"；② **固定节奏的可见更新**（我们对内=每 wave 一个可玩 build；对外未来=命名更新）；③ **不承诺**：V1/V2 的需求总账不要变成对玩家的承诺；④ 社区/试玩反馈能在早期救你一命（fog of war），所以要尽早做冷启动试玩。

### 2.6 Oxygen Not Included（Klei）

- **时间线**：先在 Klei 论坛放出 Alpha，本想着"几十个人试玩反馈"，结果 `"over a hundred thousand of you played the game"`；**2017-05-18 进入 Steam Early Access**（$24.99），与 "Agricultural Upgrade" 同发，并先与一小撮社区玩家在实验分支测试新内容`[原文 S27]`；**2019-07-30 1.0**`[二手 S28]`。
- **方法论要点**：① 用"公开 Alpha → EA"的低成本方式验证"这游戏大家爱不爱玩"；② **内容更新与 EA 同日发布**（第一个更新就有名字、有主题）；③ 社区实验分支。
- **教训**：`[建议]` 我们虽然不对外发售，但可照搬"**实验分支 = 每个 wave 的 main 可玩 build**"、"**一个命名更新 = 一个 wave 主题**"（如 "Wave-3: 第一次能玩"、"Wave-5: 存档与续跑"），降低沟通成本。

### 2.7 Factorio（Wube）

- **时间线**：2013 Indiegogo；**2013-09-27 FFF #1**：`"Every friday we will sum up our weekly progress here"`，起因是论坛批评他们"进度沟通做得差"`[原文 S30]`；**2016-02-25 Steam EA**；**2020-08-14 1.0**`[二手 S29]`；FFF #349（2020-05-29）宣布为避开《赛博朋克 2077》把 1.0 提前 5 周`[原文 S31]`。
- **方法论要点**：① **每周固定节奏的进度公开**（FFF 持续 400+ 期）；② 长期 EA 中"完成度"优先于"赶日期"，但日期一旦定了会为发布质量与注意力环境做调整；③ 扩展包（Space Age，2024-10-21）在 1.0 四年后才出——**先把基础游戏做到 1.0 再谈广度**`[二手 S29]`。
- **教训**：`[建议]` 我们不写公开 FFF，但可以有一个**每 wave 的 "Wave Facts"**（1 页：本 wave 玩家可见增量、指标、遗留 P2、下 wave 赌注）作为主进程与用户的沟通货币；内容广度（batch2、扩展包级内容）永远在主干可玩之后。

### 2.8 Stardew Valley（Eric Barone）——"打磨优先 + 有限范围"的特例

- **时间线**：2011 年开始，**1 人 5 年**（程序、像素美术、音乐、音效全包），2013 Greenlight 后被 Chucklefish 接触发行；**2015-04 明确"内容完整才发售"并拒绝预购**；2016-02-26 发售`[二手 S32]`。
- **为什么它能成立**：① 类型范围明确（Harvest Moon 式农场生活），设计和内容边界可枚举；② 没有外部资金/排期压力；③ 美术/音乐/玩法全由同一人控制风格一致性。
- **教训**：`[建议]` 不要把这个案例当"慢慢打磨"的借口：**上帝模拟 + 生态 + 文明 + 叙事的系统边界不可枚举**，正是伸展性最大的类型（Tynan 的"Simulation Dream"失败案例全在这类）。对我们：**学其"内容完整才标 1.0"的出口纪律，不学其"无止损时间盒"的过程**。

### 2.9 Terraria（Re-Logic）

- **时间线**：2011-01 开始开发，**2011-05 就在 Steam 发售**（约 4–5 个月）`[二手 S33]`；之后十余年持续大更新（1.1/1.2/1.3/1.4…），加物品、NPC、Boss、难度、QoL、联动；"原本 2012 年打算停止开发，2013 年又恢复"`[二手 S33]`。
- **方法论要点**：① **极短的首发周期 + 以"内容更新"代替"首发即完整"**；② 早期体量小但"探索—战斗—建造—Boss 推进"核心循环完整。
- **教训**：`[建议]` 适合"内容可增量叠加"的管线型游戏；我们是系统型游戏，**不能靠"内容堆叠"掩盖核心循环不成立**——先走 RimWorld/WorldBox 路线（循环成立 → 再扩内容）。

### 2.10 Caves of Qud（Freehold Games）

- **时间线**：2007 年开始开发；2010 首个公开 beta；**2015 Steam Early Access**，`Content was gradually added through weekly updates`；**2024-12-05 1.0**（Kitfox 发行）`[二手 S34]`——**17 年**。
- **方法论要点**：① 超长 EA 中"每周更新"作为节奏；② 世界观/程序化历史（与 DF 同类）是其卖点——但这是 1.0 前十余年积累的结果。
- **教训**：`[建议]` "程序化历史/叙事"（我们的编年史、故事卡、神话）是**长线护城河而不是 MVP 前置条件**：V0 只需要"可读的事件流 + 个体可追溯"，V1 才需要故事卡/编年史页/目标引导（V0_PLAYABLE_SLICE 已如此划分，正确）。

### 2.11 横向对比表

| 游戏 | 首个公开可玩 | 何时 1.0 / 现状 | 首版核心（MVP） | 后来才加 | 到"成熟"用时 | 最值得学的一条 |
|---|---|---|---|---|---|---|
| RimWorld | 2013-11-04 pre-alpha build 250（自有渠道） | 2016-07-15 Steam EA；2018-10-17 1.0 | 殖民者—物品—搬运/优先级—事件（Cassandra）；Alpha 1 加储存区/自适应导师/部分 Mod | 大量系统与内容（5 年） | ~5 年 | 先把"物理实在的物品流+ storyteller 事件"做成闭环；系统少时重构 |
| Dwarf Fortress | 2006-08-08 ASCII alpha | 2022-12-06 Steam 图形版 | 单层 2D 矮人要塞（挖掘/建造/流体/历史） | 2007 z 轴、2012 吸血鬼、2022 图形/教程 | 16 年（图形） | 先系统深度；但"画面后置"不适合我们 |
| WorldBox | 2012 Newgrounds Flash 原型 | 2021-12-02 Steam EA；至今 0.51（2026） | 神力造物/毁灭的沙盒玩具 | 城市系统(0.1.40, 2019)、Boats(0.6)、Civilization(0.8, 2021)、Culture(0.10)、Ages(0.21, 2023) | 7–9 年 | 先反馈闭环与可读性工具（边界/旁观/面板），系统后长 |
| Rain World | 2011 原型（三生物） | 2017-03 发售 | 蝙蝠→蛞蝓猫→蜥蜴 的食物链 | KS(2014) 后扩生物/区域；karma 门控 | ~6 年 | 生态系统先于内容量；警惕自主 AI 的无解局面 |
| Prison Architect | 2012-09-26 EA | 2015-10-06 1.0 | Alpha 1 即"可玩的 4–5 小时"简易监狱模拟 | 逻辑电路、药物等复杂系统 | 3 年 | 首版就要"像一个游戏"；月度节奏；不承诺 |
| Oxygen Not Included | 2017 年（Steam EA 前）在 Klei 论坛放出 Alpha | 2017-05-18 EA；2019-07-30 1.0 | 氧气/温度/复制人求生基础循环 | 农业/更多系统与 DLC | 2.3 年 EA | 公开 Alpha 验证需求；更新与 EA 同日 |
| Factorio | 2013 Indiegogo 原型 | 2016-02-25 EA；2020-08-14 1.0 | 采矿→传送→组装→科研的基础自动化 | 大量系统与 Space Age(2024) | 4.5 年 EA | 固定节奏公开进度；1.0 之后才扩展 |
| Stardew Valley | —（2016-02-26 直接发售） | 同日 1.0 | 完整农场生活循环 | 后期补丁/多人 | 5 年单人 | 范围可枚举时才适用"打磨到底" |
| Terraria | 2011-05 发售 | 同上 | 探索/战斗/建造/首个 Boss | 十余年内容更新 | 4–5 个月首版 | 管线型内容可增量；不能掩盖循环不成立 |
| Caves of Qud | 2010 beta；2015 EA | 2024-12-05 1.0 | Roguelike 探索+程序化历史 | 每周更新十余年 | 17 年 | 程序化历史是长线护城河 |

**跨案例五条共性**：
1. **没有一个成功案例是"先铺满内容再可玩"**——首版都窄，且首版都"已经是个游戏"（PA 4–5 小时；WorldBox 的玩具已能反复玩；Rain World 三生物已自成循环）。
2. **从首版到"系统成熟"普遍 2–5 年，内容全面开花 5–16 年**——不要用 2018 年的 RimWorld 或 2026 年的 WorldBox 反推 V0 的体量。
3. **可读性/反馈层（UI、提示、旁观、事件日志）与模拟层同期出现**，而不是最后才做（WorldBox 的 borders/select/spectator；RimWorld 的自适应导师）。
4. **重构要趁早**：RimWorld Alpha 1 把物品搬上地图；DF 的 z 轴之痛；Rain World 的 KS 后膨胀——结构决策越早越便宜。
5. **自主系统必须配"安全阀"**：Rain World 的无解 RNG、PA 的 fog of war——试玩反馈是唯一可靠的探测器。

---
## 3. 对"上帝模拟 + 生态 + 文明 + 叙事"项目的 MVP 建议

### 3.1 最小可玩闭环（minimal fun loop）拆解

上帝模拟的"好玩"不是来自单个机制，而是来自一个**闭环**：玩家改变世界 → 世界按自己的规律回应 → 回应以可读的因果回到玩家眼前 → 玩家想再试一次。把它拆成 5 步（`[推断]`，综合 Tynan 的 Player Model、WorldBox 的沙盒反馈、V0_PLAYABLE_SLICE 判定总则）：

| 步 | 玩家体验到什么 | 最小实现（V0 级别） | 失败症状（闭环断在哪） |
|---|---|---|---|
| ① 看得到 | 一张活的世界：地形、植被、生物、聚落、昼夜/天气在动 | 1024² 生成、真实 `SimView` 渲染、时钟与速度条、四时段 tint、雨 | 只有配色块；时间不动；画面像静态图 |
| ② 动得了 | 我点/拖一下，世界立刻有回应：预览圈、回执、粒子、地形/状态变化 | 3–5 个神力（点燃/降雨/闪电/投放/祝福）+ 悬停预览 + `Receipt` + `FxEvent` | 点下去没反应；只有调试日志变化；非法落点无解释 |
| ③ 世界会自己演 | 我不操作，它也在变：个体会饿/吃/逃/斗/生/死；火会蔓延；雨会灭火；狼追鹿 | 8–12 种可观察个体（含人）+ 最小需求/状态机 + 火/湿度耦合 + 生态一位捕食者 | 只有玩家动作才有变化；生物原地不动；动作原因不可知 |
| ④ 因果读得懂 | 我能回答"刚才发生了什么、为什么"：点谁看谁；事件列表/编年史；toast | 观察器（姓名/动作/原因/目标/需求/健康）+ 事件流（出生/死亡/神力/天气/世界创建）+ 模板文案 | "世界在动但没人看得懂"（V0 §1.4 已列为对照项） |
| ⑤ 能继续/重来 | 存/读档续跑一致；换种子再来一局；10 分钟不崩 | 手动+自动存档、DA-06 哈希一致、`--soak`、60 FPS、确定性双跑 | 读档变空世界；跑一半崩；第二局没兴趣 |

**"能否叫可玩"的 10 问（MVP 判定）**（`[建议]` 直接作为 M9 审校/试玩的 10 个 yes/no）：
1. 从 `wb_app` 启动到进入世界并看到时间流动，是否 ≤3 步、≤60 秒、无英文乱码、无死路？
2. 不看任何文档，玩家 2 分钟内能否找到并成功施放至少 1 个神力，且看到、听到（或读到 toast）明确后果？
3. 不操作 60 秒，世界是否仍在变化（生物在做事、天气/火/水在动），且不是随机噪声？
4. 点开任意一个个体，能否读到"它现在在做什么、为什么、要去哪、健康状况"？
5. 发生一次死亡/火灾/捕食后，能否在事件/编年史里找到对应条目，并点回现场？
6. 存档 → 退出 → 读档 → 再跑 200 tick，是否与不中断续跑 `world_hash` 一致、人物/改动/冷却/事件都在？
7. 连续 10 分钟混合操作（神力、缩放、面板、存读档），是否不崩、不卡死、内存不持续涨？
8. 1× 是否 ≥60 FPS、单步 P95 ≤4 ms（1024²，R0 `C-04`）、RSS ≤512 MiB？
9. 同一 seed + 同命令序列双跑，`world_hash` 与截图是否一致？
10. 换一个种子开新局，是否出现过至少一个"我没预料到但说得通"的现象（涌现故事的小苗）？

> 这 10 问与 V0_PLAYABLE_SLICE 的 V0-P01…P18 一致，只是把"玩家视角的验收"抽成更短的口径；`[建议]` 冷启动试玩子进程直接按这 10 问打分（§6.9）。

### 3.2 Must-have 清单（V0 必须；每项可追溯到 V0-P）

| # | 能力 | 为什么是 must（闭环位置） | 最小验收 | 对应 V0 项 |
|---|---|---|---|---|
| 1 | 主菜单/新世界/加载/错误恢复的最小屏幕流 | ① 入口 | 启动 ≤3 s、中文正常、无死路 | V0-P01/02、V0-11 |
| 2 | 世界生成（1024²，可 512²）+ 首屏可辨识 ≥8 类生境 | ① | 截图 3 张；生成进度 | V0-P02/03、V0-05 |
| 3 | 时间：年/季/日/时段、1×/2×/5×/10×、暂停、逐步、实测倍率 | ①③ | 截图 + `speed_achieved` | V0-P04、V0-09 |
| 4 | 昼夜 + 至少"雨"（视觉 + 影响湿度/火） | ①③ | 四时段截图；weather 事件 | V0-P05、V0-07 |
| 5 | 生物行为：人 + 动物（≥3 类行为：移动/觅食/躲避或捕食/出生或死亡） | ③ | scenario 断言计数 + 确定性 | V0-P06、V0-06 |
| 6 | 观察器：点击任何个体看 8 个字段 | ④ | 截图 + 断言 | V0-P07、V0-12 |
| 7 | 神力 5 项（点燃/降雨/闪电/投放/祝福）+ 预览圈 + 回执 + 拒绝原因 + 可见后果 | ②④ | 每神力合法/非法用例；app 前后截图 | V0-P08、V0-07 |
| 8 | 编年史/事件面板：按时间列事件 + toast | ④ | 截图 + 事件 JSON | V0-P09、V0-17 |
| 9 | 存档（手动 + 自动 + 元数据）与读档续跑（DA-06 哈希一致；人物/地形改动/冷却/事件都在） | ⑤ | 往返测试 + 续跑 200 tick 相同 | V0-P10/11/12、V0-03 |
| 10 | 相机：平移 + 连续缩放锚点保持 + 近/中/远三档 | ① | 相机单测 + 截图 | V0-P13、V0-10 |
| 11 | 10 分钟 soak 不崩不卡不泄漏 | ⑤ | `--soak` JSON | V0-P14、V0-18 |
| 12 | 性能红线（60 FPS、单步 P95 ≤4 ms、RSS ≤512 MiB） | 质量红线 | 性能日志（带状态戳） | V0-P15 |
| 13 | 确定性双跑一致（哈希 + 截图） | 质量红线 | 双跑 diff | V0-P16 |
| 14 | `wb_headless scenario v0_slice` 四类产物 | 自动化验收 | CLI 退出码 0 + 产物齐全 | V0-P17、V0-08 |
| 15 | 成品像素美术最低线（非占位色块、64 色板、16 px/格、10 fps 动画、主题 UI、中文字体） | D40 品质目标 | artqa + 截图 + 审校 | V0-P18、V0-13 |
| 16 | 单一 `GameSession` 真相（禁止 DemoWorld 进发布路径；每个展示来自真实会话） | D40 铁律 | 审校项 + 代码检查 | 判定总则 #1 |

### 3.3 Nice-to-have / demo trap 清单（V0 明确不做或降级）

| 陷阱 | 为什么诱人 | 真实代价 | 正确阶段 | 处置（V0） |
|---|---|---|---|---|
| 41 神力全谱 | "上帝模拟"的招牌 | 每个神力要 UI+预览+回执+Fx+事件+平衡+测试 | 12–20 项在 V1；全谱 V2+ | V0 只 5–8 个（V0 §1.2 已定 5 项） |
| 26 群系全套美术 | 截图好看 | 瓦片+过渡+物件+群落，拖死 A1-lite | V1 铺满；V0 只需 ≥8 类可辨 + 1 个"成品质量"的样本区 | 落实"窄而精"（§3.6） |
| 40–150 物种 + 数万条规则 | 内容量=卖点 | 行为/美术/生态位/平衡的乘数成本 | V1 先 12+ 物种；V2+ 扩 | V0 8–12 种可观察 + 人（V0 §1.2） |
| 完整经济/政治/外交/文化/宗教/神话 | 蓝图主线 | 每个都是独立大系统；且 V0 看不见 | V1 骨架，V2+ 深化 | V0 只留火种聚落标记与最小需求（WON'T 已写） |
| 13 天气 + 9 灾害全谱 | 视觉冲击 | 耦合测试爆炸 | V1 8 种/4 类；V2+ 全谱 | V0：晴/云/雨（+可选雪/雾），只做火灾蔓延 |
| 31 个屏幕 / 196 条功能 | 总账完整 | UI 工作量大、互相牵连 | 随对应系统逐版补齐 | V0 只做 7–8 个最小屏幕 |
| Mod 管理 UI / 脚本层 / 联机 / LLM 叙述 | "未来感" | 契约、序列化、安全、网络同步全是深坑 | V2+/P2 预留接口 | V0 不做；接口保留（WON'T 已写） |
| 时间轴/回放剪辑/成就/编辑器 | 看起来很酷 | 依赖回放与编辑器底层 | V2+ | V0 不做 |
| 2048²/4096²、多线程模拟、自研 wgpu 批 | 性能面子 | 把关键路径从"可玩"拉走 | V1 末以后按预算实测决定 | V0 不做（WON'T 已写；仅性能记账） |
| 72 张截图矩阵 / 跨 GPU / 多语言 / 无障碍全套 | 完成度强迫症 | 矩阵维护成本 | V4/发布前 | V0 只需 ≥8 张子集 + 简中 |
| 为演示写特供剧本/假数据/演示页面 | 最快出效果 | 直接违反 D40；维护两套真相 | 永远不做 | 禁止；发布路径移除 `DemoWorld` |
| 完美平衡与"涌现故事调优" | 设计者的执念 | 调参黑洞、无底洞 | 1.0 前后持续 | V0 只保证"不劝退、可读、不崩" |

"**MVP 三问**"（`[原文 S44]`）在这里最好用：核心体验是什么（一句话）？玩家"为了好玩"**最少**需要什么？哪些可以等玩家已经在玩了再加？——把 V0 清单里每一项拿去问第三问，答"可以等"的，进 V1。

### 3.4 内容量 vs 系统深度：先窄后深

**结论：先窄后深，再宽。** 依据：

- **Tynan 的"最小表示"**：内容不是越多越好，而是"支持你想生成的故事的最少表示"；超出部分要么是噪声，要么是"hair complexity"（便宜的装饰，可后加）`[原文 S08]`。
- **Rain World 的三生物原型**：生态的最小闭环=生产者/猎物/捕食者三层，先成立再扩`[原文 S14]`。
- **DF 的单层 2D 起步**：先让"规则相互作用"成立，z 轴与图形都是之后的事`[二手 S11]`。
- **WorldBox 的 7–9 年**：玩具（神力即时反馈）→ 城市 → 文明 → 文化 → 时代；每一步都在已有可玩基础上叠加`[原文 S16]`。
- **反证**：Tynan 文中 Ultima Online / BioShock 的生态系统因"复杂到玩家看不见"而被删除`[原文 S08]`——**深而不可读 = 浪费**。

**给《新世界盒》的配比建议**（`[建议]`，与 V0/V1 划分对齐）：

| 版本 | 系统（规则/行为/交互） | 内容（物种/群系/神力/图标/文本） | 原则 |
|---|---|---|---|
| V0（M9） | 100% 集中在一条故事闭环：需求→工作/觅食→捕食/逃→火/水→事件→观察 | 最小集：人 1 类 + 动物 2–4 种（至少 1 组捕食链）+ 神力 5 个 + 天气 2–3 种 + ≥8 类生境可辨 | 深在"因果可读 + 确定性 + 反馈"；窄在"物种/神力/群系/屏幕" |
| V1（M10） | 加宽 1 层：聚落/家庭/继承/基础经济/8 天气/4 灾害/12–20 神力 | 12+ 动物、40 T0 物种（按 V1-P09）、26 生境 tileset、≥128 图标 | 内容扩张走已证明管线（V1-P14：新物种 ≤4 文件 0 行 Rust） |
| V2+ | 政治/文化/宗教/神话/LLM 可选层/编辑器 | 全谱 | 每加一层先过"故事丰富度"与"可读性"检查 |

**一个粗配比规则**（`[推断]`）：在 V0，每个"新系统"必须配套至少 3 种可观察后果（否则不可读）；每个"新内容"（物种/神力）必须绑定至少 1 条现有系统规则或 1 个决策点（否则只是装饰）。到 V1，内容新增数可以 > 系统新增数（2–3 倍），因为管线已证明边际成本；**禁止在 V0 出现"内容新增数 ≫ 系统闭环进度"**——目前 `i6-content` / `content-batch2`（41→101 物种）属于 V1 预备内容，`[建议]` 不占 V0 关键槽位、不阻塞 M9（V0 文档已写"poli/timeline/wbmod/net 不阻塞 V0"，可把 batch2 一并列入该名单）。

### 3.5 常见失败模式清单（12 条）与对策

| # | 失败模式 | 典型症状 | 出处/案例 | 对策（本项目可执行） |
|---|---|---|---|---|
| F-1 | 技术 demo 大拼接 | 各子系统各自漂亮，合起来不是游戏；"演示页面"与真实引擎两套数据 | D40 铁律；RimWorld Alpha 1 前的"状态岛"类比 | 单一 `GameSession`；每个任务 DoD 写"接入点"；walking skeleton 先行；发布路径移除 `DemoWorld` |
| F-2 | 过度架构 / 提前抽象 | 13 个 crate、12 个端口、每个都配 mock，但没一个玩家可见 | M-5 "Nobody Cares About Your Great Engineering" `[原文 S35]` | V0 期端口只保留真实消费者需要的；接口只增不改（R0 规则）；"第二次出现再抽象" |
| F-3 | 过早优化 | 8 线程/ SIMD / 自研批处理 / 4096² 抢占关键路径 | 我们 INBOX 已有 keyframe@2048² 81–94 ms、8T、perf-regress 等条目 | 只对 V0 目标（1024²、60 FPS、P95 ≤4 ms、RSS ≤512 MiB）设红线；其余进 `PERF_BUDGET`/债务台账，不阻塞 |
| F-4 | 内容膨胀 | 先做 60 个物种、41 个神力、26 套瓦片，玩法闭环没通 | WorldBox/RimWorld 时间线反证 `[二手 S15/S05]` | 广度冻结至 M9 出口；V0 WON'T 清单；内容新增须绑定规则 |
| F-5 | 完美主义卡死 | 审校挂 8–17 个 P2 就回炉；为 pixel 对齐/命名/死代码反复返工 | 本项目 INBOX：seedshare-v2 P2×8、i5-atlas P2×17；M-1 scope hammering | P2 默认 backlog；机械且 <15 分钟零风险的才顺手修；审校 1 轮、修复 1 轮 |
| F-6 | 范围失控 / 需求总账=愿望单 | 31 屏、196 功能、V1-P01…P14 全部平权 | feature creep `[二手 S53]`；M-11 | MoSCoW + P0–P3 + 预提交砍单顺序 + appetite + "ship-necessary razor" |
| F-7 | 无限审校/返工循环 | 修一轮又审一轮，任务长期不合入；分支漂移冲突 | 本项目 INBOX：atlas.rs vs atlas/ 冲突、多个分支"落后 16 个提交" | 审校 1 轮 + 修复 1 轮 + 断路器；单写者热点；合并列车小步快跑 |
| F-8 | 集成地狱（末期才集成） | 接口漂移、lib.rs 冲突、各分支各写一套 AnimState/调色盘 | i5-atlas 审校发现 main 与分支"两套 AnimState/两套 64 色盘" | walking skeleton；契约冻结（V0-01 先合）；热点文件单一真源；每 wave 全量门禁 |
| F-9 | 没有真实外部反馈 | 设计者自嗨；"我觉得好玩" | PA 的 fog of war；Rain World 的无解 RNG `[二手 S26；原文 S14]` | 每 wave 冷启动试玩子进程（不读源码）+ 10 问评分卡；`wb_headless` 指标 |
| F-10 | 用 demo 数量/报告数冒充进度 | "合并了 N 个模块""写了 M 万字"但 10 分钟不能玩 | M-4 "Working software is the primary measure of progress" | 进度口径=V0-P 通过数 + 可玩分钟数 + 试玩评分；每 wave 演示日 |
| F-11 | 只盯局部、不顾整体 | 每个审校都 PASS，但拼起来没有"整体感" | V0 §1.4 的"整体感六要素"；M-6 "PX→Core→Features→Systems" | 指定"垂直切片 owner"角色（主进程或指定子进程）每周对 V0-P 清单与 10 问负责；审校必答"对可玩闭环贡献了什么" |
| F-12 | 不敢砍 / 期限无限延 | 每项都"再做一点就好"；wave 永远收不了口 | Shape Up circuit breaker `[原文 S47]`；"eventually is where games die" `[原文 S44]` | 预提交砍单顺序；wave 末 100% 切单，禁止口头延期；延期需主进程显式裁决并记录理由 |

### 3.6 对《新世界盒》V0 / V1 / M9 计划的校验

**总评**：`V0_PLAYABLE_SLICE.md`（678 行）已经是本报告见过的"相对成熟"的垂直切片设计：单一 `GameSession` 真相（判定总则 #1）、可观察因果/反馈闭环（#2/#3）、V0-P01…P18 玩家可见清单、明确 WON'T（§6.2 十条）、Pareto 取舍原则（先闭环后广度、先真实数据后美观、先契约后并行）、V0-00…V0-18 任务表与关键路径。**它不需要重写，只需要加"执行护栏"与"窄化美术范围"。**

**逐项校验与建议**（`[建议]` 编号 V0-A…V0-H，可直接转成主进程裁决项）：

| 编号 | 现有设计 | 校验结论 | 建议改动 |
|---|---|---|---|
| V0-A | 关键路径：V0-01→02→05→07→09→10→11→12→14→16（10 项）；首次真正能玩≈V0-01…V0-12 | 方向对；但"首次能玩"要等 8 个任务（含完整 UI 框架与 7 屏），集成风险集中在后半段 | **新增 V0-00b "walking skeleton"（S 级）**：256²/512²、仅人+1 动物、仅"点燃"1 神力、极简 HUD（文字调试层）→ 存读档单槽 → `wb_app` 可见。走通 V0-01→02→05→07(仅火)→03(单槽)→09→10(最小渲染)→12(极简 HUD) 的细线，**先证明整条链路通，再把它加厚**（见 §4.2） |
| V0-B | V0-13 A1-lite：26 生境基础瓦片、≥8 物种、人形 16×24 全套动画、图标、字体（L，拆 2 子进程） | **垂直切片的"成品质量"铺得太宽**，容易拖关键路径或降质；GDC 2015 反例"Too Big" | 把 V0-13 拆成 ① **切片样本包（M）**：1 个群系族（草/林/水/山/沙/雪 8–12 类瓦片 + 过渡）+ 人形 3 动画（idle/walk/work）+ 2–3 动物 + 5 神力图标 + UI 九宫格/字体 —— **这部分的 100% 达到成品线**；② **其余瓦片/图标（V1）** 用"可辨识的简化版"临时顶住（不是彩色方块，但不是终稿），进 M10 补齐 |
| V0-C | V0-P01…P18 全部为出口 Must | 18 条全平权会让"首次能玩"被尾部条目拖住 | 把 V0-P 分两级：**A 级（首次可玩演示，建议 12 条）**：P01/02/03/04/06/07/08/10/11/12/14 + P16/17 自动门禁常开；**B 级（M9 出口前补齐）**：P05（天气全表现）、P09 的"可点定位"、P13 远景档、P15/P18 完整矩阵。首次可玩评审在 A 级全绿、P15/P16/P17 达标时即可进行 |
| V0-D | V0 §6.2 WON'T 十条已很克制 | 缺少"如果快超时，先砍什么"的**有序**清单 | 在主文档或 state 中加入**预提交砍单顺序**（见 §6.8 表）：从尾部砍，砍到仍有"看世界→施放→因果→读档→继续"闭环为止；三条红线永不在砍单内（可玩闭环、真实 `GameSession` 真相、确定性/存读续跑） |
| V0-E | V0-P08 神力 5 项（点燃/降雨/闪电/投放/祝福+可选陨石） | 合理；但若走 V0-00b walking skeleton，第一刀只做"点燃" | 神力按"反馈闭环难度"排序落地：点燃（火/蔓延/烧毁）→ 降雨（湿/灭火/生长）→ 投放（spawn 进名册）→ 闪电（瞬时+起火）→ 祝福（增益）→ 陨石（可选）。每加一个都要过 10 问答第 2 条 |
| V0-F | 审校标准：审校子进程列 P0/P1/P2（历史 P2 8–17 项/单） | 审校产出信息过多、默认全"待修"会拖慢合并 | 审校报告强制分级定义（§4.4）+ 每条 P2 标 `fix-cost: trivial/normal/large` 与建议（fix-now / backlog / won't）；**P2 默认不阻塞合并**；主进程只裁决 P0/P1 与"是否阻塞 M9" |
| V0-G | V1（M10）14 条清单（V1-P01…P14） | V1-P01"3 个种子各 20–30 分钟，愿意再开一局"是**真正的 fun 检验**，很好；但 V1 同时塞了内容、美术、音频、系统、可扩展演练，体量≈V0 的 2–3 倍 | 建议拆成 **V1a（可玩深度：12–20 神力、12+ 物种、8 天气、4 灾害、聚落/继承、故事卡/编年史页、教程/帮助最小）→ 过 V1-P01**；**V1b（宽度与润色：40 物种/26 生境全 tileset/音频全量/设置/无障碍/多语言/回放只读）**。V1a 完成前不启动 V1b 内容批量 |
| V0-H | M9 出口 = V0-P + DA-06 + 截图/artqa + 可玩审校 + 巡检 | 缺"外部玩家"的体验门槛 | 增加 **M9 体验门**：冷启动试玩 2–3 人（子进程）完成 10 问 ≥7 yes、10 分钟任务无阻断级困惑、"愿再玩 10 分钟"≥2/3；并附一份"技术债量化表"（mock 残留/性能差距/缺测/待替换）给 M10，**不阻塞 M9 但必须登记** |

**V0 期三条"不可砍"红线**（`[建议]` 写进 V0 文档与任务书模板）：① 单一 `GameSession` 真相（无 DemoWorld/假数据发布路径）；② 存读档往返一致 + 确定性双跑（DA-06/L1）；③ 端口性能红线（1024² 60 FPS、单步 P95 ≤4 ms、RSS ≤512 MiB、10 分钟 soak）。其余一切——神力数量、物种数、生境美术、面板功能、天气种类——皆可按砍单顺序降级。

---

## 4. 可操作的执行建议（面向"主进程 + 几十个子进程 + worktree + 审校合并"）

### 4.1 里程碑与迭代节奏

- **三层节拍**（`[建议]`）：
  1. **任务（Task）**：1 个 worktree + 1 个子进程会话，**Appetite = S（≤1 会话）或 M（≤2 会话）**；L 必须拆成 ≤M 的子任务（V0-10/V0-12 这类 L–XL 任务书应先切成 2–3 个可独立合并的薄片：如 V0-10a 真实地形渲染 / V0-10b 实体 sprite+动画 / V0-10c 相机与拾取）。
  2. **波次（Wave）**：**1–2 个工作日**（约 10–20 个并行任务 + 1 列合并列车 + 1 次试玩/演示 + 2–4 小时 cooldown）。wave 是主进程的"下注台"：每 wave 开头只下 1–3 个"wave 目标句"（例："Wave-2 目标：从 main 启动 `wb_app` 能看到 1024² 真实世界并让时间流动"）。
  3. **里程碑（Gate）**：M9（V0 垂直切片）= 3 个子闸门 **G1 能跑（walking skeleton）/ G2 跑对（真实数据、存档、确定性、非拼接）/ G3 完成品（美术、反馈、试玩、性能、截图矩阵）**；M10（V1 内容版）= V1a → V1b。
- **wave 时间线模板**（半日粒度，可按实际压缩）：
  - `T-0`（上一 wave 末）：cooldown——修 P0/P1、合并列车清空、P2 入 backlog、写本 wave 的 1–3 个目标句与任务书（Shaping）。
  - `T+0`：派发（WIP 限制内）；merge runner 首发；已有分支先 rebase/合入。
  - `T+0.5 ~ T+1.5`：实现 ↔ 审校 ↔ 修复 循环；每日（或每 12h）一次"可玩门禁"自动跑；主进程只看 P0/P1 与关键路径摘要。
  - `T+2`：**冻结**（不再接新实现）；合并列车全量门禁（fmt/clippy/test/deps/content/确定性/`v0_slice`/截图）；冷启动试玩；"Wave Facts" 1 页 + 演示；更新 V0-P 进度表；决定砍单；打 tag 推送；Retro 一句话。
- **cooldown 的硬用途**（学 Shape Up 的 2 周 cooldown）：只做三类事——修上一 wave 的 P0/P1 尾巴、清 backlog/更新债务台账、写下一 wave 的任务书（shaping）。**不排新功能**。
- **每 wave 必须产出的"可玩 build"**（DoD-wave，见 §6.3）：main 分支上的 `wb_app` 可执行 + `cargo run -p wb_app --features bevy_view -- --auto-start` 能进世界 + `wb_headless scenario v0_slice` 退出码 0 + ≥2 张新/更新的截图入 `game/tests/screenshots/v0/` + 一份自动门禁 JSON。M9 之前任何 wave 都不允许"只合了内核没有可见变化"或"只合了 UI 没有真实数据"的 wave 若无显式理由。

### 4.2 Walking Skeleton：最短端到端路径（`[建议]` 新增 V0-00b）

**目的**：在把 V0-11（7 屏 UI 框架）与 V0-12（完整 HUD/面板）做厚之前，先用最薄的方式把 `wb_app ↔ GameSession ↔ wb_sim ↔ wb_save ↔ wb_world` 全链路通电，让"D40 非拼接"从第一天就可验证。GDC 2015 的"Get it working → Get it Working Right → Polish it"与 clickbamboom 的"Vertical Slice Test 第三问（切片里没有占位顶替关键功能）"都指向这一点。

**V0-00b 范围（S–M 级，建议 1 个任务/2 个子进程）**：
- `wb_app`：`--auto-start --walking-skeleton`：跳过主菜单，直接 256²（或 512²）seed 3271 生成 → 用 `SimView` 以纯色/最简单的 tile 贴图渲染 → 每 100 ms 推进 1 tick → 屏幕一角打印 tick/年份/人口（调试文字层即可，允许无 bevy_ui）。
- 仅 1 个神力：点击/按键在鼠标格 `set_fire`（走 `CommandKind::Power` → `PowerService` → `EditState` → 事件）→ 屏幕上火焰色块 + toast/日志一行。
- 仅 1 类个体：预置 20 个"人"（可不动或极简随机游走）——只为验证视图/拾取/观察器数据通路（点选后在屏幕打印 `EntityExtView` 字段）。
- 仅 1 条持久化：F5 存单槽 → 重启 → F9 读回 → 再跑 100 tick 哈希与前次一致（可先用 `wb_headless` 断言，app 侧只打印哈希）。
- 验收：`cargo run -p wb_app --features bevy_view -- --walking-skeleton --frames 600` 退出 0；`wb_headless scenario v0_slice --ticks 240` 退出 0；双跑 hash 一致；截图 1 张。
- **完成即意味着**：后续所有 V0 任务都只需"把某一段替换成真东西"，而不再是"等最后才集成"。

**关键路径重排建议**（在 V0 文档 §4.3 基础上）：
`V0-01 → V0-02 → V0-00b(walking skeleton) → V0-05 → V0-07(点燃→降雨→…) → V0-03 → V0-06 → V0-08 → V0-10 → V0-12(最小 HUD) → V0-11(其余屏幕) → V0-17 → V0-13A(切片样本包) → V0-14 → V0-16 → V0-18 → V0-13B(V1)`。
其中 V0-00b 可拆为 3 个并行薄片：`wb_app` 最小视图绑定（依赖 V0-02 的 `SimView` 接口可先 mock）、`PowerService` 单神力垂直实现、`wb_save` 单槽往返（可对现有 `TestEntity` 先跑）。**注意**：V0-00b 的"临时替换点"（调试文字层、纯色贴图）必须写成 `FAKE:` 注释与 P2 替换条目，并在 G2/G3 前被真实现替换，禁止进 M9 出口。

### 4.3 角色、槽位与 WIP 限

**角色（适配 34 槽位、37 子进程上限，D41/D34）**：

| 角色 | 谁担任 | 职责 | 输出 | 默认槽位 |
|---|---|---|---|---|
| 投注台 / PO | 主进程 | 定 wave 目标句、下注、裁决 P0/P1、砍单、验收 | wave 任务书、裁决记录、INBOX 回复 | —（主进程） |
| Shaping（任务书作者） | 规划子进程或实现子进程轮值 | 把蓝图/缺口改写成 **MVP 化任务书**（§6.7）：Problem/Appetite/MUST/WON'T/验收/降级/接入点 | `<task>.brief.md` + 验收命令 | 1–2 |
| Builder（实现） | 实现子进程 | 在 worktree 内实现 + 自测 + 自跑门禁；到点按降级方案交付 | 分支 + 报告（≤1 页）+ 自测证据 | **12–16** |
| Reviewer（审校） | 独立只读审校子进程 | 1 轮 timebox 审校：P0/P1/P2 分级 + 每条 P2 标 fix-cost + "是否接入主循环" + "是否 demo 拼接" + 门禁复跑 | 审校报告（P0/P1≤10 条，P2 表） | **6–8** |
| Merge runner（集成） | 合并子进程 1 个 | 合并列车：rebase/冲突裁决建议/全量门禁/标签/推送/清理 worktree/更新 state CSV | merge 记录、门禁 JSON、tag | **1–2** |
| Cold Playtester（冷启动试玩） | 新鲜上下文的子进程（不读源码） | 按 §6.9 脚本试玩 10 分钟 + 10 问评分卡 + 截图 + "第一困惑"清单 | 试玩报告 1 页 | **1–2**（wave 末） |
| Steward / Patrol（状态与巡检） | 状态管家 + 架构/健康巡检子进程 | 维护 tasks/impl_tasks/backlog/debt 台账；跑巡检；盯 WIP 与超时；Cron 式报"卡住的分支/超时任务" | 状态报告、超时告警、巡检报告 | **2–3** |
| 内容/美术支线 | 内容、美术、音频子进程 | 只做不阻塞 V0 的 V1 预备（batch2、tileset 扩充、SFX 样带）；每 wave 至多 1 个产出投喂 V1 backlog | 资产/清单/artqa 报告 | **2–4**（M9 前不占关键路径） |
| 备用 | — | 补位：P0 修复、评审高峰、突发 | — | **2–4** |

**WIP 限制（`[建议]` 写入 queue 调度口径）**：
- **写者单点**：同一 crate/热点文件同一时间只有 1 个"即将合并"的写者；热点（`wb_sim/src/lib.rs`、`wb_app/Cargo.toml`、`wb_render/src/lib.rs`、`content/**` 清单）改动必须由 merge runner 排序。当前 INBOX 已出现 `atlas.rs` vs `atlas/`、两套 `AnimState`/调色盘、`lib.rs` 冲突——都是"并行写同一热点"的直接后果。
- **审校队列 ≤ 8**：审校槽满时不再派发新实现任务（拉动式）；优先审"关键路径上的"与"放久了会冲突的"。
- **合并列车 = 1 列**：同一时刻只有一条合并线在跑全量门禁；小步快跑（每列 ≤5 个 PR），合一个验一个；main 永远绿。
- **每个 wave 在飞实现任务 ≤ 16**：其余槽位给审校/合并/试玩/巡检/内容/备用；**在制品 ≠ 并发度**——未合并的分支都是负债。
- **热点"并行度"**：`wb_app`、`wb_sim::session`、`wb_save` 在 V0 关键路径期间各自**最多 2 个并行分支**，且必须先在 `wb_api`/契约里对齐接口。

### 4.4 优先级 P0–P3 与"P2 默认 backlog"规则

**问题**（回顾 INBOX）：i6-content 审校给出 P0×2/P1×2/P2×9；i6-seedshare-v2 P0×1/P1×1/P2×8；i5-atlas P0×0/P1×4/P2×17；i6-realdriver P1×3/P2×15。这些审校是**高质量的**（发现了真 P0），但若把 P2 也当阻塞项，每个分支的"最后一公里"会吃掉大量槽位并让 main 迟迟拿不到可玩增量。`[建议]` 统一采用下列分级与处置（可作为审校模板与主进程裁决口径）：

| 级别 | 定义（判据） | 例子（来自当前项目） | 处置 | 时限 |
|---|---|---|---|---|
| **P0 阻塞可玩** | 让"可玩 build/核心门禁"变红，或破坏不可砍红线：编译/测试红；main 不可玩；崩溃/存档损坏；确定性/L1 哈希破；D40 拼接（假数据进发布路径）；安全/数据丢失；性能红线大幅击穿（如 1× 掉到 <30 FPS @1024²） | i6-content P0：41 生物解析失败、12 配方整文件失败（内容包进不了游戏）；seedshare-v2 P0：`from_wb2` 崩溃 | **立即修，阻塞合并**；可抢占其他槽位；当天处理 | 当 wave 内 |
| **P1 必须** | 当前里程碑（M9）DoD / 当前 wave 目标句 / V0-P A 级 所必需；或审校发现的确定性风险、系统性错误、会让玩家卡住的 bug | V0 关键路径任务缺一个验收断言；观察器字段错；存档某段不往返 | **阻塞本任务/本 wave 合并或 M9 出口**；必须在当前 wave 修完或显式降级 | 本 wave 内 |
| **P2 打磨/加固** | 不影响"可玩/正确/确定性/预算"的健壮性、边界用例、代码整洁、文档偏差、性能优化余量、测试缺口 | "P2 points：…"（命名、死代码、报告小误差、额外边界、未覆盖 fuzz、注释/文档偏差、可选健壮性） | **默认入 backlog，不阻塞合并**；仅当同时满足"机械性、零风险、<15 分钟、不碰契约/哈希"才可在合并时顺手修；其余建条目（含 measured 影响与 fix-cost） | 进 backlog；M9 后按阶段清理 |
| **P3 可砍/以后** | nice-to-have 功能、V1+ 内容广度、观感加分项、未验证的需求总账条目 | 26 生境全套美术、第 40 个物种、小地图、更多截图、额外神力、双语、成就 | **不建实现任务**；写进 WON'T/cut list；M10 之后重评 | 无 |

**审校报告格式要求**（`[建议]` 给 Reviewer 的硬约束，写进审校任务书）：
1. 结论三选一：`PASS / CONDITIONAL PASS（仅因 P0/P1 条件）/ BLOCKED（列 P0）`；
2. **P0/P1 总数 ≤10 条**，每条：文件:行、复现/证据、影响、最小修复、修复成本（trivial/normal/large）；**不得夹带风格偏好**；
3. P2 放单独表，每条带 `fix-cost` 与 `建议: fix-now | backlog | won't`；**审校者自己也做 scope hammering**（Shape Up："QA generates discovered tasks that are all nice-to-haves by default"`[原文 S47]`）；
4. 必答两问：**"本分支的代码被主循环哪一处真实消费？"**（贴调用链/测试名）与 **"是否引入假数据/演示分支/第二套真相？"**；
5. 只审 1 轮（timebox 1 会话）；修复子进程只做 1 轮（timebox 1 会话）；第 2 次仍 FAIL → 触发断路器（§4.9），主进程裁决：换方案/降级切薄/回 shaping，而不是第 3 轮。

### 4.5 "够用即合（MVP）+ 加固项进 backlog"

- **合并的必要条件（"够用即合"五条，全满足即合）**：
  1. 任务的 **MUST 验收命令**通过（不是"所有能想到的都做了"）；
  2. 进入主循环/被真实消费（DoD 的"可玩增量"检查）；
  3. 无 P0；无未处理的 P1（或主进程书面接受并登记到本 wave 的 P1 清单且不阻塞 M9）；
  4. 全量门禁绿（fmt/clippy/`test --workspace --locked`/deps/content/确定性快测/`v0_slice` 冒烟/截图脚本不崩）；
  5. 产出了一条"玩家可见/可验证增量"（截图、JSON 指标、事件计数或新 UI 元素之一），并写进 PR 描述。
- **合并的充分条件（任一触发可暂缓合并）**：P0 未修；与 main 热点冲突且无法在 1 次内解决；改动超出任务书范围（scope creep，退回切分）；引入了新的契约变更未走 R0 评审。
- **Backlog 条目字段**（统一格式，写进 `workspace/state/backlog.csv` 或等价表）：
  `id, source(审校/试玩/巡检/作者), title, 描述(1–3 行), severity(P2/P3 或 P1-followup), fix_cost(trivial/normal/large), measured_impact(线索:行号/数值), stage_due(V1a/V1b/V2/任意), 关联任务, 创建日期, 状态`。
- **"债不过夜"仅限 P0/P1**；P2/P3 每周做一次 15 分钟的"三选一"：`fix-now（并入下一波小任务）/ defer（标 stage_due）/ drop（won't）`。主进程不需要逐条看 P2——Steward 出汇总即可。

### 4.6 技术债与性能预算："记账但不阻塞 MVP"

GDC 2015 把"技术债"定义为**"quantify and track… 包括性能预算 + 正确架构"**`[原文 S38]`；Shape Up 说"scope hammering 要问：这对核心用例影响多大"`[原文 S47]`。`[建议]` 我们采用"**三本账 + 一条红线 + 一条出口**"：

- **三本账**（可放 `workspace/state/` 或 `game/docs/evidence/`）：
  1. **`tech_debt.csv`（技术债）**：来自 P2 审校与作者自报；列：id、模块、描述、**量化影响**（如"每 tick 多 0.4 ms@1024²"、"缺 fuzz，已知 2 个 panic 输入"、"临时 mock 的 3 个函数"）、fix_cost、due（V1a/V1b/V2）、状态。
  2. **`perf_debt.csv` / 更新 `PERF_BUDGET.md` 差距项**：只登记**实测数字**（带日期、机器、命令、状态戳）；例：keyframe hash @2048² 81–94 ms（当前不算 V0 红线，记为 V1 前必须分帧/后台化）；8 线程模拟、SIMD、自研 wgpu 批同理。
  3. **`evidence-ledger.md`**：所有对外/对审校引用的数字与状态戳的唯一来源（既有约定）。
- **一条红线（V0 期性能/稳定性红线，不谈判）**：1024² 默认、1× ≥60 FPS、模拟单步 P95 ≤4 ms（R0 `C-04`）、RSS ≤512 MiB（`GATE-10`）、10 分钟 soak 无泄漏、双跑哈希一致、存档 ≤8 MiB@1024²。**只有击穿这些才算 P0/P1**；其余性能问题（2048²、8 线程、SIMD、warmup、纹理压缩）一律"记账不阻塞"。
- **一条出口（M9）**：出口评审附"**技术债量化表**"（GDC 2015 的闸门第二问：`Do you have an acceptable level of Technical Debt?`）——列出：mock 残留数、`FAKE:` 标记数、缺测模块、性能差距、已知 P2 数；主进程确认"M10 能吸收"即可过闸，**不要求清零**。
- **任务书里的"债务申报"**：Builder 在报告末尾必须写一行 `DEBT: 无 | <条目>`，Reviewer 复核；这样债务是"显式记账"而不是"隐藏的完美主义缺口"。

### 4.7 每 wave 的 playtest 与可玩检查

**A. 自动可玩门禁（每合并必跑，`verify_v0_lite`，≤3 分钟）**：
1. `cargo fmt --check`、`clippy --workspace --all-targets -D warnings`、`cargo test --workspace --locked`（快筛）；
2. `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --out out/v0` 退出 0，四类产物齐全；双跑 `world_hash`/`state_hash` 一致；
3. save@120 → load → 续跑 120 tick，`world_hash` 与连续跑一致（DA-06）；
4. `wb_app --screenshot-script v0_smoke`（主菜单 → 新世界 → 等待 → 施放一次点燃 → 截图 → 退出）产出 ≥2 张截图且无 panic；
5. 指标 JSON：`step_ms` P50/P95、`speed_achieved`、`pop`、`events` 数、RSS（若可）；对比上一 wave 的 `metrics.json`，任何红线变红 → 合并列车停，P0 修复优先。

**B. 冷启动试玩（每 wave 末 1 次，1–2 个子进程，30–45 分钟）**：见 §6.9 脚本。要点：
- 试玩者**不读源码、不读任务书**，只拿：`wb_app` 构建产物/启动命令、`README_QUICKSTART`（≤10 行）、10 分钟任务清单；
- 必须截图 + 按 10 问打 yes/no/partial + 写"第一困惑 Top3" + "最想再玩一次的时刻" + "最想关掉的时刻"；
- 试玩报告直接进 `synthesis/qa/playtest-wave-N.md`；主进程只看 1 页摘要 + 阻断级问题；
- **不是 QA 替代**：功能正确性仍靠单测/场景断言；试玩只看"可玩性/可理解性/第一印象/劝退点"。

**C. 演示日（wave 末 15 分钟，主进程主持）**：只看四样——`v0_slice` 指标 JSON、截图 diff、试玩评分卡、V0-P 进度表（`PASS/PARTIAL/FAIL` 计数）。每个 wave 的"Wave Facts"（1 页）含：本 wave 可玩增量 3 条、V0-P 变化、红线状态、技术债新增/清除、cut 决策、下 wave 目标句。

### 4.8 可玩性 / 画面 / 代码质量"三位一体"不偏废

`[建议]` 每 wave 的 Wave Facts 顶层固定三行，任何一行变红都必须有 P0/P1 负责人：

| 维度 | 台账/证据 | 本 wave 绿色条件 | 红了怎么办 |
|---|---|---|---|
| **可玩** | V0-P 进度表 + 冷启动试玩 10 问 + `v0_slice` 指标 | 至少 1 个 V0-P 由 FAIL→PASS 或 PARTIAL→PASS；试玩无"阻断级困惑"；关键路径无停滞 | 停新功能派发，P0/P1 修复优先；必要时启动砍单 |
| **画面** | `artqa` 报告（调色板/锚点/风格）+ 截图基线 diff + 审校（美术项） | 新资产过 artqa；截图无回归；"切片样本包"验收项按计划推进 | 美术任务返工/降级到"可辨识简化版"，不得拖过 wave |
| **代码/架构** | 全量门禁 + 审校 P0/P1 + 架构/健康巡检（D39）+ 债务台账 | 无 P0；P1 全关或书面接受；契约无未批变更；巡检无新增"结构违规"红线 | 架构问题若影响后续并行 → 提升为 P1；否则登记债务 |

**防止"三位一体"失衡的三条小规则**：
- **不让"画面"独自定义进度**：每个美术资产必须绑定到一个玩家可见功能（如"火粒子→神力反馈"）；纯装饰（hair complexity）一律 V1+。
- **不让"架构"独自定义进度**：任何抽象/重构若不能回答"它让哪个 V0-P 更早通过/更不容易坏"，就是 P2；V0 期冻结契约（除 V0-01 与 `[CONTRACT-CHANGE]` 流程）。
- **不让"可玩"掩盖烂代码**：可玩门禁之外，审校的 P0/P1 定义里保留"D40 拼接/确定性/类型安全/unsafe"等代码类红线；体检巡检（D39）按既有制度继续每轮跑，但**只把影响"可替换/可并行/可维护"的问题升 P1**。

### 4.9 时间盒与超时处理

- **Appetite 定义**：`S` = 1 个子进程会话内可完成（含自测）；`M` = 2 个会话（允许 1 次自修正）；`L/XL` = **不允许直接派发**，必须由 Shaping 切成 ≥2 个 S/M 薄片（切分对照：能独立合并 + 能单独验收）。
- **时间盒到点三步走（断路器）**：
  1. **检查核心**：MUST 验收命令是否已经通过？通过 → **立刻交付审校/合并**，未完成项写成 P2 backlog（`build-the-toy-first` 的合法结局）。
  2. **未通过 → 按任务书预写的"降级阶梯"降级**（每张任务书必须写）：例如 `多人/多物种→单人/单物种`；`真实寻路→直线+碰撞`；`UI 面板→调试文字层/headless JSON`；`全量数据→内置最小表`；`2048²→1024²`；`动画→静态帧`；`多槽存档→单槽`。降级版必须仍满足 MUST 的"玩家可见/可验证"，且标 `FAKE:`/`[MVP-DEGRADED]` 并生成 P2 替换条目。
  3. **降级后仍失败，或同一任务第 2 次失败** → **立即停止**，标 `BLOCKED(rabbit-hole)`，写 5 行复盘（卡点/假设错在哪/建议切分），主进程在下一 wave 重排或换方案。**不允许第 3 轮"再试试"**。
- **Wave 时间盒**：到 `T+2` 冻结；未完成分支一律 rebase 到下一 wave 或砍；不允许"口头延期"。延期仅主进程可批，且需写明"为什么值得占用下一 wave 的哪项槽位"。
- **审校/修复时间盒**：审校 1 轮；修复 1 轮；合并冲突解决 1 次（超 30 分钟未决 → merge runner 退回分支作者或主进程裁决）。
- **越早发现越便宜**：GDC 2015 的"rabbit holes"与 Shape Up 的"unknowns 先做"`[原文 S38/S46]` → wave 内先做"最不确定/风险最高"的薄片（如 V0-02 的 `SimSession` 接口、V0-10 的渲染绑定），把 routine 工作放后面。

### 4.10 反模式：本项目"不要做"的 10 条

1. **不要**在 M9 出口前派发 V1 宽度内容（batch2 物种、26 生境全套美术、poli/timeline/wbmod/net）占用关键槽位——把"内容预备"限到 ≤2–4 个槽位且不阻塞。
2. **不要**让审校 P2 阻塞合并；不要写"修复全部 P2"的任务书。
3. **不要**为了"一次到位"给 L/XL 任务书；不要开"大而全"的重构分支（如"统一全部动画系统"要拆成可独立合并的小步并先过契约）。
4. **不要**在 main 上留下"不可玩的 wave"（哪怕它合了很多内核代码）：所有波次的 DoD 必须有"可玩 build"。
5. **不要**为通过验收把演示路径/假数据写进 `wb_app`（例如 `DemoWorld`、硬编码事件流）。
6. **不要**在没有冷启动试玩的情况下宣布"可玩"；不要用"作者自己点了一遍没崩"代替 10 问。
7. **不要**在 V0 期做 2048²/多线程/SIMD/自研渲染批的优化（只测量、记账、进 `PERF_BUDGET`）。
8. **不要**让超过 1 个合并列车同时跑；不要让 2 个以上分支长期（>2 wave）活在 main 之外。
9. **不要**把 `[推断]`、"演示脚本"、"报告里的理想数字"写进验收；一切以"命令可复跑 + 带状态戳的实测"为准（沿用证据台账规则）。
10. **不要**把 V1-P01 的"3 局 × 20–30 分钟愿意再开"拖到全部内容做完才第一次测：在 M9 末和 V1a 中段各做一次"提前版"试玩（用现有关卡/参数），尽早知道"好不好玩"。

---
## 5. 可引用做法清单（AM-01…AM-30）

> 每条：**规则（可一句引用）** ｜ **出处** ｜ **如何用于本项目** ｜ **优先级/阶段**。优先级：P0=立刻采用（V0 期强制）；P1=V0 期建议；P2=V1 及以后。

| 编号 | 规则 / 启示 | 出处（URL，访问 2026-12-18） | 如何用于本项目 | 优先级/阶段 |
|---|---|---|---|---|
| AM-01 | "fix the time, protect quality and use priority to manage scope."（固定时间、保护质量、用优先级管理范围） | Agile Business Consortium, What is Timeboxing? https://www.agilebusiness.org/resource/what-is-timeboxing/ `[原文 S51]` | 作为 U42 执行总纲：每个任务/波次设时间盒；红线不降；用 P0–P3 砍范围 | P0 · V0 全程 |
| AM-02 | "Estimates start with a design and end with a number. Appetites start with a number and end with a design."（先定时间盒再倒逼设计） | Shape Up Ch.3 https://basecamp.com/shapeup/1.2-chapter-03 `[原文 S46]` | 任务书只允许 appetite：S/M；L 必拆；不写"预计要 X 天" | P0 · V0 |
| AM-03 | Circuit breaker：时间盒到点做不完，默认切范围/砍单，不靠加班硬塞；scope grows like grass，必须主动锤 | Shape Up Ch.14 https://basecamp.com/shapeup/3.5-chapter-14 `[原文 S47]` | wave `T+2` 冻结；超时走 §4.9 三步（交付/降级/停）；预提交砍单顺序 | P0 · V0 每 wave |
| AM-04 | "Cutting scope isn't lowering quality"：砍范围≠降质量；比较基准从"完美理想"改为"基线/不做会怎样" | Shape Up Ch.14 同上 `[原文 S47]` | 审校与任务书写清："可砍的是范围；红线（确定性/存读档/单一真相/性能门）不可砍" | P0 · V0 |
| AM-05 | Scope hammering：发现的新工作先问"must-have？能否不发布它？不做会怎样？"；nice-to-have 标 `~`，默认不做 | Shape Up Ch.14 同上 `[原文 S47]` | 审校 P2 与任务中新增点一律先过这组问题；`~` 项入 backlog | P0 · V0 |
| AM-06 | No-gos + Rabbit holes + Appetite 写进每个 pitch（任务书） | Shape Up Ch.6 https://basecamp.com/shapeup/1.5-chapter-06 `[原文 S46]` | MVP 化任务书模板固定 5 字段（§6.7） | P0 · V0 |
| AM-07 | "Bets, not backlogs"：不要让大量积压项制造"永远落后"与 grooming 消耗；只保留少数待下注项 | Shape Up Ch.7 https://basecamp.com/shapeup/2.1-chapter-07 `[原文 S46]` | backlog 只留 P0–P3 四档 + 一行理由 + 阶段；不每周全量 groom；每 wave 只对 top 项做三选一 | P1 · V0 起 |
| AM-08 | Definition of Done 是"Increment 成立的唯一条件"；Increment 必须 usable；未达 DoD 不得发布/展示 | Scrum Guide 2020 https://scrumguides.org/scrum-guide.html `[原文 S48]` | 任务级/波次级/里程碑级 DoD（§6.4）；"usable"落成"可从 `wb_app` 或 `v0_slice` 真实触达" | P0 · V0 |
| AM-09 | "Working software is the primary measure of progress"；"Simplicity—the art of maximizing the amount of work not done—is essential" | Agile Manifesto https://agilemanifesto.org/ `[原文 S49]` | 进度口径 = V0-P 通过数 + 可玩分钟数 + 试玩评分；不是合并数/字数 | P0 · V0 起 |
| AM-10 | "Every round must end with a playable build"的工程化版本：wave 末必须产出 main 上的可玩 build（app + v0_slice + 截图 + 指标） | `[建议]` 综合 AM-03/AM-08/AM-09 | Wave DoD 硬性要求（§6.3/§6.4） | P0 · V0 每 wave |
| AM-11 | "Why should we ship without this?"：ship-necessary razor——没有它是否真的发不了？ | Tynan Sylvester, GDC 2017 演讲摘要（lectern）https://lectern.tv/watch/rimworld-contrarian-ridiculous-and-impossible-game-design-methods `[摘要 S10]`；GDC Vault https://www.gdcvault.com/play/1024232/ `[原文 S09]` | 每个 V0-P 条目过一遍；答"不是"的降为 B 级/Should | P0 · V0（M9 前） |
| AM-12 | Ludeon method：用"大量按优先级排好序的想法库 + 短期待办"替代固定长计划；把决定留给更懂的未来自己 | 同上 `[摘要 S10]` | 保留全局 ideas 库（排序 + 阶段标签），但每 wave 只展开 1–3 个目标句的短期待办；不写年计划 | P1 · V0 起 |
| AM-13 | Player Model Principle："Game Model 里没进玩家脑内的东西一文不值"；Story-Richness；最小表示；Option 0 永远在候选里 | Tynan Sylvester, The Simulation Dream（2013-06-02）https://www.gamedeveloper.com/design/the-simulation-dream `[原文 S07/S08]` | 新系统准入三问；V0 只做"可见、可读、玩家能自己解释"的部分；每 wave 问 Option 0 | P0 · V0 全程 |
| AM-14 | 最小闭环："cut absolutely everything and build the tiniest thing possible first"；"if you think your prototype is the simplest it can be, it probably isn't" | Jane Friedhoff, Finding the fun（2016-02-19）https://jfriedhoff.medium.com/finding-the-fun-5efac56c092b `[原文 S41]` | V0 最小闭环（§3.1）；walking skeleton；每个新神力先问"能不能先不要" | P0 · V0 |
| AM-15 | 持续试玩："Playtest it constantly"；设计者对自己"玩家会在哪觉得好玩"的猜测多半是错的 | 同上 `[原文 S41]` | 每 wave 冷启动试玩子进程；10 问评分卡（§6.9） | P0 · V0 每 wave |
| AM-16 | 7 天原型三规则（<7 天、1 人、共同主题）+ "Build the Toy First / If You Can Get Away With it, Fake it / Cut Your Losses / Nobody Cares About Your Great Engineering / Make it Juicy" | Gamasutra 2005（isegoria 转载）https://www.isegoria.net/2007/01/how-to-prototype-a-game-in-under-7-days/ `[原文 S35]`；Jesper Juul https://www.jesperjuul.net/ludologist/2005/10/29/how-to-prototype-a-game-in-under-7-days/ `[原文 S36]` | 子进程任务原则：1 任务 1 问题；允许 `FAKE:` 但须标替换条目；不使用"大工程"当延迟理由 | P1 · V0 |
| AM-17 | "Get it working → Get it working right → Polish it"；垂直切片要拆成多阶段里程碑，且"会比你想的更久" | GDC 2015 Greg Donovan, The Vertical Slice Challenge（archive 文本）https://archive.org/stream/GDC2015Donovan/GDC2015-Donovan_djvu.txt `[原文 S38]`；GDC Vault https://www.gdcvault.com/play/1022328/ `[原文 S37]` | V0 三子闸门 G1/G2/G3；wave 重排（§4.1/§4.2） | P0 · V0 |
| AM-18 | "Focus on a Player Experience. Not a list of features."（PX → Core → Features → Systems） | 同上 `[原文 S38]` | 任务书第一行写"玩家可见增量/一句话体验"；没有它不许开工 | P0 · V0 |
| AM-19 | 量化技术债（含性能预算）并作为 vertical slice gate 的第二问；**不要求清零** | 同上 `[原文 S38]` | 技术债台账 + M9 出口"技术债量化表"（§4.6） | P1 · V0 末/M10 初 |
| AM-20 | 垂直切片≠功能齐："Too Big / Too Many Questions / Too Many Things" 是最常见失败；Assets 只需 "Representative of Final Quality" | 同上 `[原文 S38]`（Saints Row IV ETD 7 小时、100+ 人月被称"unrealistic"） | 切片样本包（窄而精）约 12 类瓦片 + 人 + 2–3 动物，而非 26 生境/8 物种全套（§3.6 V0-B） | P0 · V0 |
| AM-21 | Prototype 证明"该不该做"，Vertical Slice 证明"能不能做" | Rami Ismail, Prototypes & Vertical Slice https://ltpf.ramiismail.com/prototypes-and-vertical-slice/ `[搜索摘要 S40]` | 区分 G1（玩具即可）与 G3（成品质量）验收；别拿原型标准要求 UI，也别拿成品标准要求原型 | P1 · V0 |
| AM-22 | MVP 三问 + Vertical Slice Test 三问 + "最危险的不是 feature 而是 eventually" | Click.[Bam!] Think Small, Ship Fast（2026-04-29）https://clickbamboom.beehiiv.com/p/think-small-ship-fast-what-mvp-actually-means-for-games `[原文 S44]` | V0 准入与"何时停止扩切片"；"it'll be better when X"里的 X 记入 backlog | P1 · V0 |
| AM-23 | 预提交砍单顺序（"decide in advance what you will cut when — not if — you run out of time"）+ MoSCoW | Generalist Programmer, How to Scope an Indie Game（2026-06-24）https://generalistprogrammer.com/tutorials/how-to-scope-an-indie-game `[二手 S42]` | 在 V0 文档/state 写死砍单顺序表（§6.8）；Wave Facts 末栏"本 wave 砍了什么" | P0 · V0 |
| AM-24 | Early Access 三铁律：首版本身是可玩数小时的体验；固定节奏更新；不承诺 | Slate（2015-10-20）https://slate.com/technology/2015/10/prison-architects-crowdfunding-proves-the-kickstarter-model-for-video-games-can-thrive.html `[二手 S26]`；RPS（2015-09-21）https://www.rockpapershotgun.com/prison-architect-release-date `[二手 S25]` | M9 首 Build 要过 10 问；每 wave 一份 Wave Facts；不把 V1+ 写进用户承诺 | P1 · V0/M10 |
| AM-25 | 固定节奏公开进度（FFF 每周五；Qud 每周更新；ONI 更新与 EA 同日） | Factorio FFF #1（2013-09-27）https://www.factorio.com/blog/post/fff-1 `[原文 S30]`；Wikipedia Caves of Qud https://en.wikipedia.org/wiki/Caves_of_Qud `[二手 S34]`；Klei 论坛 `[原文 S27]` | 建立"Wave Facts"（1 页/wave）；命名 wave/更新主题 | P2 · V0 起轻量 |
| AM-26 | 用"最小生态系统"（生产者/猎物/捕食者）先跑通生态，再扩物种；警惕自主 AI 的无解局面 | Game Developer, Rain World（2017-03-28）https://www.gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i- `[原文 S14]` | V0-06 限"人 + 2–4 动物（1 条捕食链）"；出生点安全窗；试玩专查前 3 分钟劝退 | P1 · V0 |
| AM-27 | 系统少时重构最便宜：把"天上数字"搬上地图（RimWorld Alpha 1）；沙盒玩具先做"神力→反馈"，文明后长（WorldBox 7–9 年） | Ludeon Alpha 1（2014-01-27）https://ludeon.com/blog/2014/01/alpha-1-released/ `[原文 S01]`；WorldBox Wikipedia https://en.wikipedia.org/wiki/WorldBox `[二手 S15]`；changelog https://www.superworldbox.com/changelog `[原文 S16]` | 现在做统一 `SimSession`（V0-02）是"最便宜窗口"；文明/政治/文化排 V1–V2 | P1 · V0（V0-02 决策） |
| AM-28 | 可读性工具（边界、选择、旁观者、观察器、导师）与模拟同等重要，要在早期出现 | WorldBox 0.1.50 / 0.8.0 changelog `[原文 S16]`；RimWorld Alpha 1 Adaptive tutor `[原文 S01]` | V0-P07 观察器、P09 事件/编年史、toast、预览圈视为 MUST；V0 至少 3 条新手指引提示 | P1 · V0 |
| AM-29 | 可玩增量是唯一的"做了什么"：每任务一个可截图/可断言的新增；没有则不入库 | Agile Manifesto `[原文 S49]` + D40 + V0 §4.1 | PR/任务报告强制"玩家可见增量"一栏；merge runner 缺此栏退回 | P0 · V0 |
| AM-30 | 内容规模化靠管线：新内容边际成本 ≤ 数据文件（如 V1-P14 的"≤4 文件 0 行 Rust"）；内容新增必须绑定规则或决策点 | V0_PLAYABLE_SLICE V1-P14（本地蓝图）；Tynan 最小表示 `[原文 S08]` | V1 内容批量前先用 1–2 个新物种演练管线并计时；V0 不做内容广度批量 | P1 · V1a |

---

## 6. 建议的敏捷迭代协议（Playable Wave Protocol，PWP v1）

> 定位：不另起一套流程，而是把 §1–§4 的结论写成 1 页可执行规则，补齐 V0_PLAYABLE_SLICE 缺少的"节拍/DoD/WIP/砍单/试玩"部分。主进程可将本节的 §6.4–6.8 直接写入 `workspace/state/` 的协议文件或任务书模板。

### 6.1 角色（最小集）

- **主进程 = 投注台 / PO / 终审**：定 wave 目标句；批准任务书；裁决 P0/P1 与砍单；宣布 wave 冻结与放行；只读 1 页摘要。
- **Shaping（规划）**：写 MVP 化任务书（§6.7）；维护砍单顺序；把"新需求"改写成 P0–P3。
- **Builder**：1 worktree 1 分支；自测；按降级阶梯交付；报告 ≤1 页（含 `DEBT:` 与"玩家可见增量"）。
- **Reviewer**：只读；1 轮；P0/P1（≤10 条）+ P2 表（每条 fix-cost + 建议）；复跑门禁；必答"接入点"与"是否拼接"。
- **Merge runner**：唯一合并列车；跑全量门禁；按关键路径排序合入；打 tag/推送；清 worktree；更新 state。
- **Cold Playtester**：新鲜上下文；不读源码；按 §6.9 做 10 分钟试玩并打分。
- **Steward / Patrol**：维护 V0-P 进度表、backlog、tech_debt、perf 差距；报"超时未交/卡住/热点冲突/红线变红"；跑架构巡检（D39 制度不变）。

### 6.2 节拍（Wave 时间线，默认 1–2 个工作日；可按主进程会话节拍缩放）

| 时刻 | 事件 | 主进程动作 | 产出 |
|---|---|---|---|
| Wave 开始前（cooldown） | Shaping + 投注 | 选 1–3 个目标句；签任务书；确认砍单顺序与红线 | `wave-N/plan.md`（目标句、任务书列表、WIP 表） |
| T+0 | 派发 | 按 WIP 限派发；先派"最不确定"的薄片；合并列车先清历史分支 | 任务书→子进程；队列快照 |
| T+0 ~ T+1.5 | 实现 ↔ 审校 ↔ 修复 | 只看 P0/P1 与关键路径；合并列车滚动合入；自动可玩门禁每合并必跑 | 合并记录、门禁 JSON、审校报告 |
| T+1.5（冻结） | 冻结派发 | 不再派新实现任务；剩余槽位转审校/修复/试玩 | WIP 清点 |
| T+2（验收） | 合并列车收口 + 冷启动试玩 + 演示日 + 砍单 | 看 10 问评分 + V0-P 进度 + 红线 + 债务表；决定砍单/延期（显式） | `Wave Facts` 1 页；V0-P 新状态；tag；推送 |
| T+2 下半 | cooldown | 修 P0/P1 尾巴；三选一处理 top backlog；写下一 wave 任务书 | 下一 wave `plan.md`；backlog/debt 更新 |
| Retro（一句话） | "本 wave 哪条规则帮了忙/哪条害了事" | 更新本协议（PWP 版本号 +1） | 1–3 行记入 `iteration-log` |

**"每轮必须有可玩 build"的落地**：wave 结束时的 tag（如 `wave-v0-03`）必须指向一个通过 `verify_v0_lite` 且**从 tag 可复现**的 main 提交；`Wave Facts` 必须贴该 tag 的 `v0_slice` metrics JSON 与 ≥1 张新截图。

### 6.3 每 wave 的"可玩 build"定义（最低）

1. `cargo build --release -p wb_app --features bevy_view` 成功（或给定 `verify_v0_lite` 命令产物）；
2. 可启动进入世界并保持运行 10 分钟（`--soak` 或手动路径）+ 时间流动；
3. 上一 wave 已有的 V0-P 不回归（自动截图 diff + `v0_slice` 断言）；
4. 至少 1 个 V0-P 条目由 FAIL→PASS/PARTIAL，或关键路径任务合入且回答了 D40 一问；
5. `Wave Facts` 1 页（可玩增量、V0-P 变化、红线状态、债务、砍单、下 wave 目标）；tag + 推送记录。

### 6.4 三级 DoD

**任务级 DoD（每条任务的硬约束，写进任务书）**：
- [ ] MUST 验收命令/v0_slice 断言通过（贴输出）；
- [ ] 接入主循环：被 `wb_app` 或 `wb_headless scenario` 或真实 `GameSession` 路径消费（报告写明调用链）；
- [ ] 全量门禁：`fmt`/`clippy -D warnings`/`test --workspace --locked`/deps 白名单/确定性快测（若涉及写入世界或存档）；
- [ ] 无 P0；P1 为 0 或有主进程书面接受；P2 已入 backlog 并带 fix-cost；
- [ ] 报告 ≤1 页：玩家可见增量、证据（命令+输出/截图/哈希）、`DEBT:`、相关 V0-P；
- [ ] 无 `DemoWorld`/假数据/硬编码演示路径进入发布路径；`FAKE:` 标记已建替换条目；
- [ ] 不改未批准契约；不新增 unsafe；不做未登记的 scope 扩张（超范围要拆任务）。

**Wave DoD**：§6.3 的 5 条 + 冷启动试玩完成（10 问评分卡）+ V0-P 进度表更新 + 砍单/延期决策记录 + Retro 一句话。

**M9（V0 出口）DoD**：V0-P（A 级 + B 级）全部 PASS；DA-06 哈希一致；`verify_v0` 全绿（scenario/双跑/截图/soak）；artqa 通过；性能红线达标或差距已登记并有主进程裁决；冷启动试玩 10 问 ≥7 yes 且无阻断级困惑、愿再玩 ≥2/3；审校报告 P0=0、P1 全关；技术债量化表提交；`GAME_DEV_REQUIREMENTS` 与 V0-P 状态回填；tag + 推送。

### 6.5 WIP 限（默认值，可随阶段调整并记录）

| 环节 | WIP 上限 | 说明 |
|---|---|---|
| 在飞实现任务（Builder） | ≤16 | 关键路径任务优先；同 crate/热点 ≤2；1 个任务=1 worktree=1 分支 |
| 待审校队列（Reviewer） | ≤8 | 队列满 → 暂停派新实现（拉动式）；审校槽 ≥6 |
| 合并列车 | 1 列，每列 ≤5 PR | 同一时刻只有一个 merge runner；合一个验一个 |
| 待修复 P0/P1 | 不限但抢占 | 优先级高于一切新实现任务 |
| 冷启动试玩 | 1–2（wave 末） | 不读源码 |
| 内容/美术预备支线 | ≤4 | M9 前不占关键路径；只产 V1 backlog 可消费项 |
| Steward/Patrol | 1–2 | 状态、超时告警、债务、巡检 |
| 备用（补位/紧急） | 2–4 | 永远留出，用于 P0 与评审高峰 |

**超限时**：不派新实现任务；主进程不做"加槽位"决定，而是先合入/砍单/停掉低优先级分支。**在制品 = 未合并分支**；任一分支在 main 之外存活 >2 wave → Steward 标红，主进程裁决 rebase/切小/关闭。

### 6.6 Backlog 分级（P0 阻塞可玩 / P1 必须 / P2 打磨 / P3 可砍）

| 级别 | 含义 | 谁能设 | 响应时限 | 是否阻塞合并 | 去哪 |
|---|---|---|---|---|---|
| P0 | 阻塞可玩（构建红/崩溃/存档坏/确定性破/拼接/红线击穿） | 任何人 | 立刻，抢占 | 是 | 当前 wave 修复任务 |
| P1 | 当前 wave 目标 / M9 DoD 必需；或系统性正确性风险 | Reviewer / 主进程 | 本 wave 内 | 是（或主进程书面接受并挂账） | 当前 wave 修复任务 |
| P2 | 打磨/加固：健壮性、边界、测试缺口、文档偏差、性能余量、代码整洁 | Reviewer / 试玩 / 巡检 / 作者 | M9 后或按 stage_due | **否** | `backlog.csv`（带 fix-cost/measured/stage_due） |
| P3 | 可砍/以后：V1+ 内容、附加功能、观感加分、未验证需求 | 任何人 | 无 | 否 | WON'T / concept 库（stage 标签） |

**示例判定**（基于本项目 INBOX 的真实类型，`[建议]`）：内容包字段解析失败导致 41 生物加载失败 → P0；某存档段缺 `seq` 致读档后命令落点不同 → P1（确定性风险）；报告里 run1 基准表与文件不一致 → P2（文档偏差）；某编码对非 UTF-8 边界 panic 但主路径不触发 → P1 或 P2 取决于是否可达（若外部输入可达则 P1）；"报告里数字差 3 是靠去重口径" → P2/文档勘误；"未覆盖 fuzz 的极端输入" → P2；"图标 `icon_brush_size` 命名与规范不符" → P2（除非阻断 UI 契约）。

### 6.7 MVP 化任务书模板（可直接复制）

```md
# 任务书 <ID>：<一句话标题>
- 类型：实现 / 修复 / 资产 / 试玩 / 审校 / 契约    里程碑：M9(V0) / M10(V1a)
- 一句话目的（玩家可见/可验证增量）：
  「玩家/验收者能 ______，并能通过 ______ 看到/验证。」
- 对应判定项：V0-P0x（或 V1-Pxx）    关键路径：是/否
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
- 质量红线（不可降）：红灯合入/确定性/存读档/单一真相/性能门/无 unsafe
- 审校重点（≤5 条；其余默认 P2 backlog）：
- 产出物路径 + 预置 P2（已知将留下的债务/替换项）：
- 结束条件：MUST 全过 → 交付审校；到点未过 → 按降级阶梯，禁止口头延期
```

**示例（V0-07 点燃，示意）**：
- 目的：「玩家点击草地/森林，看到火焰出现并按最小 2a 蔓延，烧毁植被，事件流写入一条 `PowerUsed(fire)`；结构化断言可复跑。」
- Appetite：M；MUST：① `cargo test -p wb_sim --test powers_v0 fire_*` 通过（合法→`Applied affected>0` + 格状态变火 + `FxEvent` + EventLog；非法落点→`Refused(reason)`；preview 与 apply 一致）；② `wb_headless scenario v0_slice --ticks 120` 断言火事件计数 ≥1；③ 双跑 hash 一致。WON'T：不接 wx 完整天气；不做 3 级火蔓延；不做音效；不做新粒子美术（用现有 `FxEvent` 最小映射）。降级阶梯：真实密度/湿度→常量湿度；多格扩散→4 邻格 1 步；仍不行→只保留"点燃 1 格 + 事件 + 回执"。
- 预置 P2：`fire` 用常量湿度（→ V1 接 wx）、蔓延参数未调优、粒子占位。

### 6.8 时间盒上限、砍单顺序与超时处理

**默认时间盒**：任务 S≤1 会话 / M≤2 会话；审校 1 轮；修复 1 轮；合并冲突解决 1 次；wave 1–2 工作日；wave 末冻结。**超时行为**（写进每个任务书 + 由 Steward 告警）：
1. 到点 → 看 MUST 是否通过：通过 → 立刻交付 + 未完成项入 backlog；
2. 未通过 → 按预写"降级阶梯"降级并标 `[MVP-DEGRADED]`，交付降级版 + 建"恢复原目标"的 P2/P1 条目；
3. 仍失败或第 2 次失败 → 停；写 5 行复盘（卡点/错误假设/切分建议）；标 `BLOCKED(rabbit-hole)`；主进程下一 wave 重排（换方案/拆更小/改契约/砍）。
4. **禁止**：口头延期、无限轮次修复、为赶时间把红线项降级（红线不可降；范围可砍）。

**V0 预提交砍单顺序（建议直接写入 V0 文档/state；`[建议]`，主进程可调整）**——按序砍，砍到仍保留"看世界→施放→因果→存读档→继续"闭环为止：

| 序 | 可砍项（先砍上面的） | 砍后降级为 | 影响 |
|---|---|---|---|
| 1 | V0-P18 截图矩阵多余张数（>8 张）、跨分辨率 | 保留 ≥6 张核心（主菜单/世界近景/神力效果/观察器/编年史/存档） | 验收覆盖变薄 |
| 2 | V0-15 音频 Kira 后端 | `NullBackend` + `--audio-null` JSONL + 最小事件映射 | V0 音频静默（接口仍在） |
| 3 | V0-12 小地图、编年史"可点定位" | 小地图留空框；编年史纯列表 | 可读性略降，闭环不受影响 |
| 4 | 天气除"雨"外的表现（雪/雾）、昼夜之外的季节 tint | 仅雨 + 四时段 tint | ③ 略降 |
| 5 | V0-08 祝福神力（第 5 个）、可选陨石 | 保留 4 神力（点燃/降雨/闪电/投放） | ② 仍成立 |
| 6 | V0-13 样本包中"次要群系族"瓦片变体、非核心图标 | 保留 ≥8 类可辨瓦片 + 人 + 2 动物 + 5 神力/6 工具/导航图标 | 画面仍过"成品质量"样本线 |
| 7 | 自动存档（保留手动存档） | 手动保存/读取 + 元数据 | ⑤ 仍成立（DA-06 不砍） |
| 8 | V0-17 编年史模板文案（故事卡） | 纯文本事件行 | ④ 仍成立 |
| 9 | V0-06 动物种类从 8–12 降到 3–4（人 + 1 组捕食链） | 人 + 捕食者 + 猎物 | ③ 仍成立 |
| 10 | V0-09 后台线程/倍率上限 10× | 单线程固定步，倍率上限 5×，如实显示 | 性能压力下降 |
| **永不砍** | ① 单一 `GameSession` 真相与真实渲染绑定；② 存读档往返一致 + 确定性双跑（DA-06/L1）；③ 1024² 60 FPS/单步 P95≤4 ms/RSS≤512 MiB/10 分钟 soak；④ 观察器 + 事件/编年史最小集；⑤ 真实像素美术最低线（非占位色块） | — | 砍任何一条即违反 D40/U42 |

### 6.9 冷启动试玩脚本（10 分钟任务 + 评分卡）

**准备**：试玩子进程只拿：构建/启动命令、`README_QUICKSTART`（≤10 行：怎么开窗口/怎么新世界/怎么点神力/怎么存档）、`--screenshot` 输出目录、本评分卡。**禁止**读源码/任务书/审校报告/INBOX（可读用户可见的快捷键提示）。**禁止**其他子进程在它试玩时提示。

**任务脚本（逐条打 ✅/❌/⚠ 并截图）**：
1. 启动 `wb_app` → 看到主菜单（计时 ≤3 s）；点"新世界"→ seed 3271、1024² → 开始；记录生成耗时；进入世界截图（近/中/远各 1）。
2. 不做任何操作，观察 60 秒：世界是否在变？你看到了什么？写 3 条。
3. 找到至少 2 个神力：对草地施放"点燃"，再对火施放"降雨"；截图"施放前/中/后"；记录你是否第一时间知道"生效了/被拒绝了及原因"。
4. 放 1 次"闪电"打在一只动物/人附近；放 1 次"投放人"；观察 30 秒并截图。
5. 点任意 3 个个体：抄下观察器里的 姓名/动作/原因/目标/健康；判断"它为什么在做这件事"是否读得懂。
6. 等（或加速）直到发生一次死亡/捕食/火灾：能否在事件/编年史里找到？与现场是否对应？
7. 存档 → 退出 → 重开 → 读档：世界是否恢复？你注意到什么差异？
8. 换一个种子再开一局，玩 2 分钟：有没有出现"意料之外但说得通"的事？记录下来。
9. 连续操作到 10 分钟：是否崩溃/卡顿/黑屏/中文乱码/按钮无反应？写"最想关掉的时刻"。
10. 回答 10 问（§3.1），每项 yes/partial/no + 一句理由；"愿不愿意再玩 10 分钟"（Y/N）；"第一困惑 Top3"。

**输出评分卡**（1 页）：10 问得分（X/10）、⏱启动/生成耗时、阻断级问题（无/有+复现）、Top3 困惑、Top1 惊喜、最想再玩/最想关掉的时刻、截图清单、结论（可玩/勉强/不可玩）。

**判定建议**：≥7/10 且无阻断级困惑 = 过；5–6/10 = 有条件过（问题进 P1/P2）；≤4/10 或出现阻断级困惑 = 不过（wave 目标未达成，主进程调整下一 wave 目标句，不加新功能）。

### 6.10 每 wave 收尾清单（印在 Wave Facts 顶部）

- [ ] 合并列车清空；main 绿；tag `wave-<N>` 已打并推送双仓（游戏仓/文档仓，D35）；
- [ ] `verify_v0_lite` 全绿（含双跑哈希、save@load 续跑、截图冒烟）；
- [ ] 冷启动试玩完成，评分卡入 `synthesis/qa/`；
- [ ] V0-P 进度表更新（PASS/PARTIAL/FAIL 数，由 Steward 维护）；
- [ ] P0=0；P1 全关或已书面接受（列清单）；本 wave 新增 P2 已入 backlog（带 fix-cost/stage_due）；
- [ ] tech_debt / perf 差距 / evidence-ledger 已更新；
- [ ] 砍单/延期决策已记录（砍了什么、为什么、下次何时重评）；
- [ ] Wave Facts 1 页 + Retro 一句话（协议修订号）；
- [ ] 下一 wave 目标句（≤3 条）+ 任务书（≤WIP 限）+ 砍单顺序确认。

---

## 7. 开放问题与局限

- **Q-AM-01**：wave 的真实时长应按"主进程会话节拍"定为 1 天还是 2 天？本报告给的是默认 1–2 天 + 阶段可调；建议先以 V0 第一 wave 实测（合并周期、审校周期）再定。
- **Q-AM-02**：是否设立"垂直切片 owner"子进程（不做实现，只每周对 V0-P 与 10 问负责）？需要 1 个长期槽位；`[建议]` 在 V0 关键路径期间设 1 个（可由 Steward 兼任可玩性台账）。
- **Q-AM-03**：P2 backlog 由谁裁决 `fix-now`？本报告建议 Steward 汇总、主进程每 wave 只看 Top 10；否则 P2 会以另一种形式吃槽位。
- **Q-AM-04**："切片样本包"的边界（12 类瓦片 + 人 + 2–3 动物 + 5 神力图标）是否可接受？需主进程裁决并回填 V0-13/V0-P18。
- **Q-AM-05**：V1a/V1b 拆分是否改 `GAME_DEV_REQUIREMENTS` 的 V1-P 编号？建议只加分组不改编号。
- **Q-AM-06**：冷启动试玩 50 分钟/子进程是否值得每 wave 做？建议 wave 1–2 起每 wave 做；cooldown wave 可只做 5 问简版。
- **Q-AM-07**：`tech_debt.csv` / `backlog.csv` 放 `workspace/state/` 还是 `game/docs/`？建议状态表放文档仓（主进程维护），游戏仓只留 `evidence/` 与报告。
- **Q-AM-08**：M9 出口是否加入"试行版"V1-P01（提前版试玩）？建议 M9 末做 1 次"提前版"。

**局限说明**：
1. 本报告全部为案头研究，**未亲自试玩**任何案例；案例中的"好玩/可玩"判断来自公开报道与开发者/媒体描述。
2. lectern.tv 的 GDC 2017 演讲章节为 **AI 生成摘要**（页面明示），原演讲视频未逐字核对；引用时按 `[摘要]` 处理，主进程若需写入蓝图请以 GDC Vault/YouTube 原片复核（URL 已在 `SOURCES.md`）。
3. Rami Ismail 页面直连被 Cloudflare 拦截，仅引搜索摘要；Kickstarter、Rain World Wiki、部分 Wikipedia 页面在访问时被 403/429，已用其他来源替代并在 `SOURCES.md` 记录失败原因。
4. 各案例的时间/销量/版本号为来源自述或百科转引（如 Prison Architect "$19M/125 万份"来自 Slate 转引 Eurogamer；DF 销量未取到一手数字，故未写入数字）。
5. "wave 1–2 天、槽位数分配、审校/P2 规则"等为 `[建议]/[推断]`，未在本项目实测；建议先试运行 2–3 个 wave 后按 Retro 修订（协议带版本号，PWP v1 → v2）。
6. 字数口径：正文（§0–§7）约 2.0 万汉字（纯汉字计 20,400+；含标点/英文/数字合计约 7.5 万字符，805 行）。

---

## 8. 来源台账（访问日期均 2026-12-18）

> 完整表（含快照文件名、失败记录）见 `web_refs/agile-mvp/SOURCES.md`；此处列被本报告直接引用者。

**方法论 / 流程**
1. Agile Business Consortium — What is Timeboxing? https://www.agilebusiness.org/resource/what-is-timeboxing/
2. Basecamp — Shape Up（Ch.3 https://basecamp.com/shapeup/1.2-chapter-03 ；Ch.6 https://basecamp.com/shapeup/1.5-chapter-06 ；Ch.7 https://basecamp.com/shapeup/2.1-chapter-07 ；Ch.13 https://basecamp.com/shapeup/3.4-chapter-13 ；Ch.14 https://basecamp.com/shapeup/3.5-chapter-14 ）
3. Scrum Guide 2020 https://scrumguides.org/scrum-guide.html
4. Manifesto for Agile Software Development https://agilemanifesto.org/
5. Atlassian — Kanban https://www.atlassian.com/agile/kanban
6. Kyle Gabler 等 — How to Prototype a Game in Under 7 Days（Gamasutra 2005-10-26；转载）https://www.isegoria.net/2007/01/how-to-prototype-a-game-in-under-7-days/
7. Jesper Juul — How to Prototype a Game in Under 7 Days https://www.jesperjuul.net/ludologist/2005/10/29/how-to-prototype-a-game-in-under-7-days/
8. GDC Vault — The Vertical Slice Challenge（Volition, GDC 2015）https://www.gdcvault.com/play/1022328/The-Vertical-Slice ；讲稿文本 https://archive.org/stream/GDC2015Donovan/GDC2015-Donovan_djvu.txt
9. GDC Vault — Juice It or Lose It https://www.gdcvault.com/play/1016487/Juice-It-or-Lose
10. Rami Ismail — Prototypes & Vertical Slice https://ltpf.ramiismail.com/prototypes-and-vertical-slice/
11. Jane Friedhoff — Finding the fun https://jfriedhoff.medium.com/finding-the-fun-5efac56c092b
12. Generalist Programmer — How to Scope an Indie Game https://generalistprogrammer.com/tutorials/how-to-scope-an-indie-game
13. Click.[Bam!] — Draw the Map: Milestones for Indie Devs https://clickbamboom.beehiiv.com/p/draw-the-map-milestones-for-indie-devs-and-why-flying-blind-is-how-projects-die
14. Click.[Bam!] — Think Small, Ship Fast: What MVP Actually Means for Games https://clickbamboom.beehiiv.com/p/think-small-ship-fast-what-mvp-actually-means-for-games
15. Mind Studios — How to Build an MVP Game https://mindstudiosgames.com/post/how-to-build-an-mvp-game/
16. Wikipedia — Minimum viable product https://en.wikipedia.org/wiki/Minimum_viable_product
17. Wikipedia — Feature creep https://en.wikipedia.org/wiki/Feature_creep
18. Game Developer — Crucial lessons from 7 game jam prototypes that went commercial https://www.gamedeveloper.com/business/crucial-lessons-from-7-game-jam-prototypes-that-went-commercial

**案例**
19. Ludeon blog — Alpha 1 released https://ludeon.com/blog/2014/01/alpha-1-released/
20. Ludeon blog — RimWorld first pre-alpha released https://ludeon.com/blog/2013/11/rimworld-first-pre-alpha-released/
21. RimWorld Wiki — Version/0.1.334 https://rimworldwiki.com/wiki/Version/0.1.334 ；Version/0.0.254B https://rimworldwiki.com/wiki/Version/0.0.254B
22. Wikipedia — RimWorld https://en.wikipedia.org/wiki/RimWorld
23. rimworldgame.com https://rimworldgame.com/ ；tynansylvester.com https://tynansylvester.com/
24. Tynan Sylvester — The Simulation Dream https://www.gamedeveloper.com/design/the-simulation-dream
25. GDC Vault — 'RimWorld': Contrarian, Ridiculous, and Impossible Game Design Methods https://www.gdcvault.com/play/1024232/-RimWorld-Contrarian-Ridiculous-and ；Lectern 摘要 https://lectern.tv/watch/rimworld-contrarian-ridiculous-and-impossible-game-design-methods
26. Wikipedia — Dwarf Fortress https://en.wikipedia.org/wiki/Dwarf_Fortress
27. Stanford DH — An Interview with Tarn Adams（存档）https://web.archive.org/web/20130703193653/https://dhs.stanford.edu/algorithmic-literacy/an-interview-with-tarn-adams/
28. The Verge — Dwarf Fortress is no longer PC's most inscrutable game https://www.theverge.com/23498267/dwarf-fortress-steam-itch-release-interview
29. Game Developer — Crafting the complex, chaotic ecosystem of Rain World https://www.gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-
30. Wikipedia — WorldBox https://en.wikipedia.org/wiki/WorldBox
31. WorldBox Changelog https://www.superworldbox.com/changelog ；WorldBox Wiki Category:Versions https://the-official-worldbox-wiki.fandom.com/wiki/Category:Versions ；Steam 页 https://store.steampowered.com/app/1206560/WorldBox___God_Simulator/ ；GamesPress https://www.gamespress.com/WORLDBOX-EARLY-ACCESS-LAUNCHING-Q4-2021-ON-STEAM ；GamingOnLinux https://www.gamingonlinux.com/2021/12/god-simulator-worldbox-is-now-officially-live-in-early-access-on-steam/ ；RPS https://www.rockpapershotgun.com/worldbox-is-a-god-sim-too-smart-to-give-you-goals ；https://www.rockpapershotgun.com/in-worldbox-i-am-a-terrible-scientist-studying-the-collapse-of-fantastical-nations ；PC Gamer https://www.pcgamer.com/super-worldbox-impressions/
32. Rock Paper Shotgun — Prison Architect Will Leave Early Access On October 6 https://www.rockpapershotgun.com/prison-architect-release-date
33. Slate — How Prison Architect Could Liberate Gaming https://slate.com/technology/2015/10/prison-architects-crowdfunding-proves-the-kickstarter-model-for-video-games-can-thrive.html
34. Klei Forums — Oxygen Not Included Entering Early Access https://kleiforums.com/announcement/54-oxygen-not-included-early-access-coming-may-18/ ；Eurogamer https://www.eurogamer.net/kleis-space-colony-management-sim-oxygen-not-included-leaves-early-access-next-week
35. Wikipedia — Factorio https://en.wikipedia.org/wiki/Factorio ；Factorio Friday Facts #1 https://www.factorio.com/blog/post/fff-1 ；#349 https://www.factorio.com/blog/post/fff-349
36. Wikipedia — Stardew Valley https://en.wikipedia.org/wiki/Stardew_Valley ；Wikipedia — Terraria https://en.wikipedia.org/wiki/Terraria ；Wikipedia — Caves of Qud https://en.wikipedia.org/wiki/Caves_of_Qud

**本地依据（只读）**：`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（V0 定义、V0-P01…P18、V0-00…V0-18、WON'T）、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（页面/功能总账）、`synthesis/blueprint/INBOX.md`（近期审校 P0/P1/P2 实例）、`synthesis/blueprint/SHARED_CONTEXT.md`、`workspace/state/directives.csv`（D34/D38–D41）、`CLAUDE.md`。

---

## 附：用于本项目映射（`apply-agile-research-protocol` 追加，2026-12-18）

> 本节只追加映射，不改主稿 §0–§8 正文与来源台账。落地协议：`synthesis/ops/AGILE_PLAY_PROTOCOL.md`（PWP v1.1）；回填分诊：`synthesis/blueprint/MVP_SCOPE_TRIAGE.md` §8；状态引用：`workspace/state/queue.md`「敏捷迭代协议（D42）」。

| 调研章节 / 条目 | 内容 | 本项目落点（文件 / 节） | 状态 |
|---|---|---|---|
| §0 一页结论 ① | 固定时间 + 护住红线 + 优先级砍范围（S51/S46） | `AGILE_PLAY_PROTOCOL.md` §0/§1.1/§7；`MVP_SCOPE_TRIAGE.md` §8.1 #1 | 已落协议 |
| §0 ② / §1.1 | Prototype/MVP vs Vertical Slice；三段式 `Get it working → right → Polish`（S37/S38/S40） | 协议 §2.1（G1/G2/G3 与 Iter 对应）；`MVP_SCOPE_TRIAGE.md` §8.1 #4 | 已落协议 |
| §3.1 / §6.9 | 最小闭环 10 问 + 冷启动试玩 10 分钟任务脚本 + 评分卡 | 协议 §6（10 问世界模拟适配版、任务脚本、评分卡/判定）；回填 `MVP_SCOPE_TRIAGE.md` §8.1 #12 | 已落协议 |
| §3.1 / §4.7 | 自动可玩门禁 `verify_v0_lite`（≤3 分钟） | 协议 §6.5；附录 C；`MVP_SCOPE_TRIAGE.md` §8.2 D-7 | 已落协议（待任务实现脚本） |
| §3.2 Must-have 16 条 | V0 必须能力 ↔ V0-P 映射 | 协议 §2.3（V0-P01…P18 × Iter × walking skeleton 映射） | 已落协议 |
| §3.6 V0-A | 新增 `V0-00b` walking skeleton（256–512²、仅火+人+单槽存档） | 协议 §2.2；`MVP_SCOPE_TRIAGE.md` §8.2 D-1 / §8.4 V0-A | **待主进程追认**（协议作执行默认） |
| §3.6 V0-B | V0-13 拆 13A 切片样本包 / 13B 简化版 | 协议 §2.1；`MVP_SCOPE_TRIAGE.md` §8.2 D-3 / D-12 | **待美术审校 + 主进程追认** |
| §3.6 V0-C | V0-P 分 A 级（首次可玩 12 条）/ B 级（M9 前补齐） | 协议 §2.3；`MVP_SCOPE_TRIAGE.md` §8.2 D-2 | **待主进程追认** |
| §3.6 V0-D / §6.8 | 预提交砍单顺序 10 刀 + 永不砍红线 | 协议 §3.2（10 刀 + 永不砍 5 条）、§3.3（每 Iter 可砍）；`MVP_SCOPE_TRIAGE.md` §8.2 D-4 | 已落协议（默认执行） |
| §3.6 V0-F / §4.4 | P2 默认 backlog、审校 1+1 轮、P0/P1 ≤10 条、P2 表 fix-cost | 协议 §3.1（审校报告格式）、§4.1（P2 规则）、§4.4；`MVP_SCOPE_TRIAGE.md` §8.2 D-5 | 已落协议 |
| §3.6 V0-G | V1 拆 V1a（可玩深度）/ V1b（宽度润色），只加分组不改编号 | 协议 §7.3；`MVP_SCOPE_TRIAGE.md` §8.2 D-11；§8.4 Q-AM-05 | **待主进程追认** |
| §3.6 V0-H / §4.6 | M9 体验门（冷启动 2–3 人 10 问）+ 技术债量化表（不要求清零） | 协议 §6.6 / §7.5；`MVP_SCOPE_TRIAGE.md` §8.2 D-10；§8.4 V0-H | **待主进程追认** |
| §4.1 / §6.2 | Wave 时间线（`T+1.5` 冻结 / `T+2` 验收 / cooldown 10–20%）、Wave Facts 1 页、tag | 协议 §1.2、§1.3、附录 B；`MVP_SCOPE_TRIAGE.md` §8.2 D-8/D-13 | 已落协议（wave 时长待 Q-AM-01） |
| §4.3 / §6.5 | 角色表 + WIP 限（Builder ≤16、审校 ≤8、合并列车 1 列、热点同 crate ≤2、内容预备 ≤4、备用 2–4） | 协议 §8（角色一页表 + WIP 表 + 热点文件）；`MVP_SCOPE_TRIAGE.md` §8.2 D-9 | 已落协议（默认值） |
| §4.5 / §4.6 | "够用即合"五条 + 必要条件/充分条件；三本账收敛 | 协议 §4.2/§4.3（并入 `HARDENING_BACKLOG.md` HB-xxx，不新建第二本台账） | 已落协议（Q-AM-07 待裁） |
| §4.9 / §6.8 | 时间盒到点三步（交付→降级→停标 `BLOCKED(rabbit-hole)`，禁第 3 轮）；降级标 `[MVP-DEGRADED]`/`FAKE:` | 协议 §7.2/§7.3（决策矩阵）；§4.1 豁免条款 | 已落协议 |
| §4.10 反模式 10 条 | 不做 V1 宽度占关键槽位、P2 不阻塞、无 L/XL 任务书、main 不留不可玩 wave、不做假数据/demo 分支、不以"点一遍没崩"代试玩、V0 不做 2048²/多线程/SIMD、单合并列车、只认可复跑实测、愿再玩提前试测 | 协议 §3/§4/§5/§6/§8；`MVP_SCOPE_TRIAGE.md` §8.2 对应 D-* | 已落协议 |
| §5 AM-01…AM-30 | 30 条可引用规则（出处 + 用法 + 优先级） | 协议 附录 D（AM → 协议节映射）；`MVP_SCOPE_TRIAGE.md` §8.1（20 条最相关） | 已落协议 |
| §6.7 | MVP 化任务书模板（Appetite / MUST≤5 / WON'T≥3 / Rabbit holes / 降级阶梯 / 接入点 / 红线） | 协议 附录 A（含 V0-07 点燃示例） | 已落协议（供 Shaping/任务书作者使用） |
| §7 Q-AM-01…08 | 开放问题 8 条 | `MVP_SCOPE_TRIAGE.md` §8.4 待裁决表 | **待主进程裁决** |
