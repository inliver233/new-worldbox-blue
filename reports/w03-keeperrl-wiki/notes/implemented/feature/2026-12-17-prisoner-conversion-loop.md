# Agent Note: 借鉴 KeeperRL 的"俘虏—转化—逃逸"闭环设计世界模拟中的非致命收服系统

Status: implemented

## Problem

WorldBox-like 的世界模拟里，"战斗"若只产生"死亡"，国家/部落之间的冲突会退化为人口清零竞赛：赢家拿走一切、输家人口被永久删除，既没有谈判/勒索/赎金等中间态，也没有"强者收编弱者"的成长路径。KeeperRL（一款把"地牢经营 RTS"与"类 Rogue 角色扮演"缝合在一起的游戏）用一套**可被玩家显式标记的俘虏系统**把"打赢"与"杀光"解耦，Wiki 多篇页面（`Prisoner_Guide.md`、`Gameplay/RTS/Quick_Start_Walkthrough.md`、`Gameplay/Raiding For Beginners.md`、`Gameplay/RTS/Endless_Mode.md`、`Releases/Alpha24.md`）完整记录了它的状态机与数值口径，可作为自研引擎"收服/奴役/转化"子系统的蓝本。

## Decision

自研引擎采用 KeeperRL 已验证的 **"下标记 → 倒地—计时—收容 → 转化掷骰 → 逃逸平衡"** 五段式俘虏状态机：

1. **显式标记（Order Capture）**：战斗中玩家对目标下达"捕获"指令（右键菜单），该目标被打至倒地态而非死亡态（`Gameplay/Raiding For Beginners.md:74` 附近；`Gameplay/RTS/Quick_Start_Walkthrough.md:390`："Once knocked out, they will appear on your immigration panel, and you have 300 turns to capture them, before they die"）。**倒地 ≠ 已俘**：若 300 回合内未在移民面板确认收容（或取消/超时），目标直接死亡（`Gameplay/Raiding For Beginners.md` 末尾 Raiders 节；`Gameplay/Team_Strategy.md` 第 10-11 条："downed enemies will die if not formally captured … in 300 turns *from the time they went down*"）。这一设计让"活捉"成为需要承担风险的主动选择。
2. **收容硬约束**：监狱每格（Prison tile）收容 1 名囚犯；未用墙/铁栅/牢门围合的 Prison 格显示红色且不计入配额（`Gameplay/Raiding For Beginners.md:74`；`Prisoner_Guide.md:19`："15 Iron per tile"；`Dungeon/Construction/Prison.md:20-27`）；前 4 名囚犯免建牢房（`Releases/Alpha25.md`："Up to 4 prisoners are allowed without having a prison built"；`Dungeon/Construction/Prison.md`）。囚犯无需宿舍/ Luxury，但**会**在空闲时回到牢房（`Releases/Alpha30.md`："Prisoners go back to prison when idle"），且**可为玩家提供劳动**（挖矿更快、能做工、能手工制作，`Releases/Alpha24.md:16-20`）。
3. **转化掷骰与不可见种子**：酷刑台（Torture table，20 铁，`Dungeon/Construction/Prison.md:27`）转化，Wiki 多处给出约 50% 存活/加入率（`Gameplay/RTS/Endless_Mode.md:55`："only 50% of prisoners survive torture and will join your team"；`Dungeon/Construction/Prison.md:26`："The survival rate is about 50%"）；关键实现细节是**是否转化由生物创建时生成、玩家不可见的 `creatureId` 决定**，因此对同一种族需多抓几只（`Prisoner_Guide.md:50`："whether a creature converts or not is based on their internal creatureId, which is generated when the game first created them and is NOT player-visible"）。转化后**保留原属性与技能**（`Gameplay/RTS/Quick_Start_Walkthrough.md:396` 附近："Converted prisoners keep their stats"）并在满员时无法转化（`Releases/Alpha32.md` 的"torture unavailable due to reached population limit"提示）。
4. **逃逸与镇压平衡**：囚犯数量超过战士数量时可能暴动越狱（`Releases/Alpha24.md:21`："Prisoners can escape if there are too many compared to fighter units"），HUD 的 Villain 条给出暴动风险（`Gameplay/RTS/Quick_Start_Walkthrough.md:404`），单囚室隔断可延缓暴动蔓延但成本更高（`Prisoner_Guide.md:23`：3x5 公共牢房 255 铁 vs 15 间单人间 675 铁）。
5. **转化之外的处置分支**：处决后头颅挂在木桩上可提升被村庄进攻概率（`Gameplay/RTS/Quick_Start_Walkthrough.md:398`；`Dungeon/Construction/Structures_And_Installations.md` Prisoner Head 条）；doppelganger 可吸收囚犯继承其属性（`Gameplay/RTS/Quick_Start_Walkthrough.md:399`）；也可纯当矿工/匠人使用（`Prisoner_Guide.md:40`：Gnome Chief 基础 50 Jeweller）。
6. **非人类也可捕获**：Alpha 34 起所有非人形肉身生物可被捕获，部分 Boss 带 `CAPTURE_RESISTANCE`（`Releases/Alpha34.md`："All non-humanoids made from flesh can now be captured… Added a 'resistant to capture' trait to some bosses"）；Alpha 32 起转化改用 Effect 系统（`Releases/Alpha32.md`："Prisoners can be converted using the Effect system"），Mod 可自定义其他转化方式。

## Alternatives considered

- **杀死即结算（无俘虏态）** — 简单、无需额外实体状态；但会摧毁"转化强敌为战力、奴役劳力、索取赎金"三条核心策略线，且与 KeeperRL 同类游戏（Dwarf Fortress / RimWorld 的 downed + capture 体系）已有共识相悖，否决。
- **"全有或全无"确定性转化（抓了就一定转）** — 对玩家更友好可预期；但 KeeperRL 的不可见 `creatureId` 掷骰有意让玩家"多抓几只对冲方差"，确定性会消解这一资源决策，并让"50% 损失"的风险张力消失，否决。
- **囚犯不产生劳动产出（纯装饰/赎金）** — 减少经济与逃逸的耦合复杂度；但 KeeperRL 把"战俘劳工"作为非邪恶阵营（White Knight）都使用的核心经济来源（`Prisoner_Guide.md`："Even the 'less evil' Castle Keeper has need of cost-effective mining labor"），失去它会削弱"扩张—抓人—扩产"的正反馈，否决。

## Consequences

- **收益**：把"打赢"与"杀光"解耦，给自研世界模拟插入"收编、奴役、转化、勒索"等多种非致命结局；逃逸平衡让玩家必须在"多抓囚犯扩产"与"维持足够守卫"之间做权衡；不依赖隐藏信息的纯确定性系统可让 Mod 改写转化 Effect。
- **代价与已知上限**：俘虏状态需要额外字段（downed/capture-tagged/imprisoned/converted/torture-progress）与计时器（300 回合），并在实体数量大时成为性能热点（KeeperRL Alpha 36 仍有 AI 路径与物品堆优化）；"50% 转化率 × 不可见种子"需要存档记录该种子以保证读档一致，否则读档刷转化会破坏公平。**重访信号**：若自研世界模拟走"宏观聚合模拟"而非"个体实体"，则每名囚犯的 300 回合计时与逐个体转化掷骰应降级为同人口/同势力聚合层上的比例结算（见 `reports/w03-keeperrl-wiki/REPORT.md` 第 6 章对宏观—微观耦合的讨论）。

## Verification

对照 `web_refs/w03-keeperrl-wiki/repo/Prisoner_Guide.md:19,23,40,50`、`Gameplay/RTS/Quick_Start_Walkthrough.md:390-404`、`Gameplay/Raiding For Beginners.md:74`、`Gameplay/RTS/Endless_Mode.md:55`、`Dungeon/Construction/Prison.md:20-27`、`Releases/Alpha24.md:16-21` 逐条可比对。落地验收口径：在自研引擎中手动触发一次"标记捕获 → 倒地 → 300 tick 内收容 → 酷刑转化"全流程，并可在存档读档后复现同一转化结果。
