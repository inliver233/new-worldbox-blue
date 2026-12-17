# w03-keeperrl-wiki 精华提炼（ESSENCE）

> 每条：编号｜标题｜一句话结论｜证据锚点（`repo/<路径>:<行>`）｜对 WorldBox-like 的启示。共 20 条，均为页面/仓库实读所得；`[自述]` 表示来自作者/玩家攻略的说法，`[推断]` 为跨页归纳。

## 一、玩法与机制

**E01 双模式时间观：实时经营 + 回合制 Roguelike 同一份对象数据**
KeeperRL 把"实时 RTS 经营地牢"和"类 Rogue 回合制角色扮演"编织在同一款游戏里：俯视角实时推进（4 档速度 + 暂停 `Shortcut_Keys.md`），玩家随时可接管任意一个或一队随从，接管后进入回合制；切换模式不推进游戏时钟（`Releases/Alpha27.md`："Switching between real-time and turn-based modes doesn't advance the game clock"）；两种模式共用同一套部落/怪物/武器/护甲/法术/家具对象数据（`Gameplay/Roguelike_Realtime_Strategy_Concept.md`）。
锚点：`repo/Gameplay/Roguelike_Realtime_Strategy_Concept.md:9-17`；`repo/Gameplay/RTS/Shortcut_Keys.md:53-57`
启示：WorldBox-like 若要做"上帝视角 + 附身单个角色"的双层体验，可让实时模拟冻结于"切层"瞬间，接管层走回合制，避免性能与一致性的双重负担。

**E02 永久死亡（Permadeath）贯穿两层，且是"存档删除"级别的**
失去被控随从=永久死亡；杀死敌人=永久死亡；Keeper 死亡=整局失败且存档消失（`Gameplay/Roguelike_Realtime_Strategy_Concept.md` Permadeath 节）。
锚点：`repo/Gameplay/Roguelike_Realtime_Strategy_Concept.md:51-57`
启示：高风险模式用"存档删除"制造张力，但必须与普通模式分开，且 WorldBox-like 更适合用在"冒险者模式"而非世界模拟主体。

**E03 五段式俘虏—转化—逃逸闭环**
显式标记"Order Capture"→倒地→300 tick 内收容（否则死）→酷刑台约 50% 转化（由生物创建时生成的不可见 `creatureId` 决定）→转化者保留全部属性与技能、可当劳力/矿工/匠人，但囚犯多于战士时会暴动越狱。
锚点：`repo/Gameplay/RTS/Quick_Start_Walkthrough.md:390-404`；`repo/Prisoner_Guide.md:19-23,50`；`repo/Gameplay/RTS/Endless_Mode.md:55`；`repo/Releases/Alpha24.md:16-21`
启示：把"打赢"与"杀光"解耦，是给国家间冲突增加"收编/奴役/赎金"中间态的最省力办法。

**E04 移民系统是"多条件加权吸引模型"而非"固定招募表"**
能否出现某类移民取决于 14 项因素：Keeper 类型、已有家具/建筑、同名随从数量、已研科技、资源种类与数量、建城时长、昼/夜、盟友交易、是否有孕妇、可用武器弓、有无生成点、尸体/坟墓、运气等；配置层用 `AttractionInfo`、`MinTurnRequirement`、`CostInfo`、`SunlightState`、`FurnitureType`、`TechId`、`Pregnancy`、`RecruitmentInfo`、`NegateRequirement`、`TutorialRequirement` 等要求项组合表达（`immigration.txt`）。
锚点：`repo/Gameplay/RTS/Immigration_Requirements.md:9-23`；`repo/Modding/Modding_Old/Modding_Immigration.md:55-120`
启示：世界模拟里的"移民/人才流入"可直接照搬：条件表 + 概率权重 + 特殊特质掷骰（见 E14）。

**E05 人口上限是"建筑—经济"驱动的硬约束**
初始人口上限 10（含 Keeper），金雕像 +1（50 金）、石雕像 +1（上限 +4，250 石）、王座 +10（征服一个主要反派后可建，800 金，且激怒邻邦）、鸡/猪/牛舍各支持 16 格动物房并随科技升级提供更多食物；农场在 Alpha 36 只刷动物不实际宰杀（省 CPU 与存档体积）。
锚点：`repo/Gameplay/RTS/Quick_Start_Walkthrough.md:315-322`；`repo/Dungeon/Construction/Structures_And_Installations.md`（Gold/Stone Statue 条）；`repo/Dungeon/Construction/Throne.md`；`repo/Gameplay/Farming.md:5-9`；`repo/Releases/Alpha15.md`
启示：人口上限绑定建筑与资源（而非简单等级），能让"经济—军事—声望"自然耦合；"省掉逐个体宰杀"的抽象手法值得借鉴。

## 二、战斗与数值

**E06 四类训练上限 + 训练设施三档封顶**
每个生物有三类训练上限：melee / spell / archery；对应设施三档：木/铁/精金假人（12 木/铁/精金）、木/铁/金书架（+3/+7/+99 法术训练，但原版生物法术训练不超过 12）、箭靶与弓术场（12 木）。训练效率受光照、士气、Luxury 影响；"训练时会在所有可训练家具间轮转"。
锚点：`repo/Creature/Spell/Spell_Guide.md:14-20`；`repo/Dungeon/Construction/Training_Room.md`；`repo/Dungeon/Construction/Library.md`；`repo/Gameplay/Roguelike/Experience.md:5-20`
启示：用"上限 + 三档设施 + 环境修正"替代复杂天赋树，简单却能撑起长线成长。

**E07 经验值：每杀至少 0.02 XP + 受控队伍给低级成员临时 XP + 宿舍等级门槛**
杀强者 XP 更多；每杀至少 0.02 XP（屠弱者也终会升级）；玩家直接操控的队伍给低级成员**临时**战斗 XP（脱离操控即消失，且不需 Luxury），类似"sidekick"；XP 计算按"应得宿舍等级下的最强潜力输出"折算；等级 0–5 几乎免费、5–10 需指定宿舍（1 张床）、10–15 需 Luxury（1x4 小间+地毯+豪华床+烛台）。
锚点：`repo/Gameplay/Roguelike/Experience.md:36-54`
启示："临时经验/带练"机制 + 宿舍 Luxury 门槛，可用于让"名将带新兵"与"老兵要待遇"成为两股拉力。

**E08 训练/装备/Luxury 协同：Luxury 提升工位效率最高 2x，并决定老兵的可用战力**
Luxury 数值来自家具/地板/喷泉/烛台/金雕像等；对工位：地毯+蜡烛+加固墙可到 2x 效率（通常 1.2–1.7x）；对宿舍：1x4 小间可满足 10–14 级生物的 Luxury 需求；未给足宿舍=带"未实现经验"（unrealized experience），战力打折。
锚点：`repo/Dungeon/Luxury.md:1-23`；`repo/Gameplay/Roguelike/Experience.md:44-54`
启示：一个"Luxury 标量"同时驱动"生产效率"和"老兵战力"，是把美学装修与硬核数值挂钩的极简耦合点。

**E09 属性公式极简：4 类伤害 = intrinsic + 训练 + 武器；防御 = intrinsic + melee 训练 + 护甲**
Ranged/Spell Damage 同时决定命中与闪避；Defense = intrinsic defence + melee training + armor；另有 PARRY（防被围殴的防御惩罚）、SPELL_SPEED（法术冷却）、MULTI_WEAPON（多武器连击倍率）、DIGGING、各工位技能（FURNACE/WORKSHOP/FORGE/LABORATORY/JEWELER/MORGUE）。
锚点：`repo/Creature/Skill/Attribute/Attributes.md:1-35`；`repo/Creature/Skill/Attribute/Attribute.md:9-30`
启示：属性数控制在十几个以内、公式全是加法，便于配表与平衡；Alpha 35 把"技能"统一为"属性"（`Releases/Alpha35.md:15`）是重要的简化先例。

**E10 30% 抗性/易伤 + 二进制度化效果表（buff/nurf 清单）**
所有伤害类型（火/冷/酸/近战/魔法/远程）都有 resistance（-30%）与 vulnerability（+30%）两档；状态如 slowed（每 2 回合 1 动）、speed（2 动）、entangled、tied up、collapsed、insanity、peacefulness、pregnant、summoned 等；由戒指/护符/蘑菇/药水/固有特性获得。
锚点：`repo/Creature/Buffs_And_Nurfs/Features.md:55-150`；`repo/Creature/Buffs_And_Nurfs/LastingEffects.md:20-110`
启示：用"固定 30% 的抗性/易伤 + 状态枚举"替代百分比自由加减，规则清晰且易做 UI 提示。

**E11 法术学校与冷却区间：冷却 = f(spell speed) 在 {min base} 区间内取值**
法术分 Healer / Mage / Spiritualist / Illusion / Chickenmancy / Dwarf / Zombie Mage / Fighter-Archer-Vampire 等校；学法取决于 Magic Damage 训练层数，每层"替代"前一版本（如 Magic Missile 4→8→12 格射程，Advanced 起可越过友军）；冷却写成 `{base min}`，由 SPELL_SPEED 在区间内求值；Blink 冷却 1 比 Escape 更强（`Spell_Guide.md` 作者吐槽）。
锚点：`repo/Creature/Spell/Spell_Guide.md:1-60`；`repo/Creature/Spell/Spells.md:80-120`；`repo/Releases/Alpha35.md:53`
启示：法术升级用"替代"而非"叠加"，避免技能栏爆炸；冷却区间 + 速度属性让"堆法速"有平滑收益。

**E12 战斗站位：正面有 flanking 惩罚；远程/治疗/施法者自动靠后；阻挡与"越过友军"**
Alpha 32 改进阵型 AI（法系/治疗在阵后）、每个生物可设 melee/ranged AI 类型、远程投射物可按训练"越过友军"；正面推入敌方房间会吃 flanking 惩罚（`Raiding For Beginners` 建议"让敌人到你走廊来"）；倒地的待俘者仍可被远程误伤。
锚点：`repo/Releases/Alpha32.md:16-21`；`repo/Gameplay/Raiding For Beginners.md`（`Going In to Play` 节，约 L100-130）；`repo/Gameplay/Team_Strategy.md:30-50`
启示：只需"朝向/包围修正 + 三档 AI 类型 + 穿透开关"就能让大量单位战斗产生可读的战术深度。

## 三、经济与科技

**E13 资源全有限、以物易物：金↔资源通过炼金转换，熔炉回收半价**
树不再生、矿藏全显式可见；`Alchemical Conversion` 科技允许金换资源；铁/精金/Adoxium/Infernite 装备在熔炉回收一半矿石；Adoxium（深层 24 层以下）与 Infernite 是"法系金属"（降冷却/火伤）。
锚点：`repo/Gameplay/RTS/Resources.md:9-12`；`repo/Dungeon/Technology/Advances/Alchemical_Conversion.md`；`repo/Dungeon/Underground Features.md:18-21`
启示：资源"有限 + 可回收 + 可转换"三件套能避免无限囤积并把金币做成万能中间物，但"金换资源"必须晚到中期科技。

**E14 冶炼门槛与"距离难度调节"：精金需 50 锻造、Adoxium/Infernite 需 80，远端敌人技能更高**
熔炉/岩浆熔炉：岩浆熔炉 40% 属性加成；锻造 50 才能做精金、80 才能做 Adoxium/Infernite；野外敌人技能随离基地距离缩放（难度曲线同样作用于制作技能），所以"远征抓高阶矮人铁匠/雇佣盟友铁匠（基础 50+）"是正统路线；工位最多 8 人协作、可跨工位协作。
锚点：`repo/Dungeon/Forge.md:16-30`；`repo/Dungeon/Crafting.md:20-30`
启示："高阶工艺需要远方才有的高技能工匠"能把探索、俘虏、制作三条线绑在一起，比"科技解锁一切"更有张力。

**E15 科技树宽而浅、可以用"书"直接跳**
科技共约 30 项：Alchemy 系（Advanced Alchemy、Incendiary Alchemy、Embalming×3、Alchemical Conversion、Humanoid/Beast Mutation、Chicken/Pig/Cow Breeding）、Iron Working 系（Jewellery、Two-Handed Weapons、Traps/Advanced Traps、Archery）、Sorcery 系（Advanced/Master Sorcery、Magical Weapons、Demonology、Worship、Automatons×4）等；每项 100 法力起步；书（Book of Master Sorcery 等，1000 金）可直解锁；Alpha 26 后法力改为"地牢等级"。
锚点：`repo/Dungeon/Technology/Technologies.md:9-40`；`repo/Dungeon/Technology/Technology.md:15-100`；`repo/Dungeon/Consumables.md` Books 节；`repo/Releases/Alpha26.md:18`
启示：科技树"宽而浅 + 可被稀有道具跳过"，适合 WorldBox-like 的文明科技/魔法双轨；"文明等级替代法力"是把研究进度从资源改为事件驱动力（征服/守波）。

**E16 制作队列与"物件升级（glyph/balsam/肢体嫁接）"**
制作站 UI 点选配方加入队列，绿条满一格产一件，可 +/- 或 X 退款；武器/护甲可装 Glyph（提升属性/附带效果），死灵可调 Balsam、嫁接手臂/腿/头；自动机必须先做部件再组装（Alpha 30/34）；已造好的物品不能装升级——必须先放库存再下单。
锚点：`repo/Dungeon/Crafting.md:35-52`；`repo/Releases/Alpha30.md:16-21`；`repo/Releases/Alpha34.md`（Automaton assembling 条）
启示："制作队列 + 槽位升级 + 先部件后组装"三件套可直接复用于 WorldBox-like 的装备/造物系统。

## 四、世界、部落与建造

**E17 部落/反派模板：Settlement + Behavior + Immigrants 三件套（含触发条件表）**
`enemies.txt` 里每个反派是一个 settlement（类型、种族、leader/fighters 数量与种类、库存、家具、外形），外加 `config`（ immigrantInterval、maxPopulation、ghostProb、prisoners ）和 `behaviour`（ ambushChance、minPopulation、minTeamSize、triggers 如 RoomTrigger "THRONE" 0.0003 / IMPALED_HEAD / StolenItems / FinishOff / Proximity / AggravatingMinions，attackBehaviour = KillLeader），还有 `immigrants` 移民表；触发类型枚举见 `Modding/Modding_Old/Modding_Enemies.md`、`Fixed_Spawn_Locations.md`、`Immigration_Options.md`。
锚点：`repo/Modding/ModTutorialChapter3.html:440-462`（DRAGON_BASE / DRAGON_CAMPAIGN 示例）；`repo/Creature/Tribe/Tribe.md`；`repo/Gameplay/Counter-Attacks.md`
启示：这正是 WorldBox-like "国王/部落 AI 何时宣战、何时收手、派多少人"最需要的数据化结构；可把 Triggers 设计成"房间/物品/行为事件 → 概率"的声明式表。

**E18 多层次世界：Z-levels 垂直分层 + 地图区块（campaign map）+ 距离难度曲线**
地表以下分 Z 层：铁/石约 3–24 层常见；金 3 层以下；精金约 14 层起（会挤占铁/石）；Adoxium/Infernite 约 24 层以下；每层有主要特征（小矮人聚落、鼠人、吸血鬼、废弃地牢、魔法池 4x4 会刷 Kraken）与小特征（侏儒工坊、遗忘监狱、旧王座等）；地图按区块连接（campaign map），部落强度随离基地距离缩放；Alpha 34 后各 Z 层对齐。
锚点：`repo/Dungeon/Underground Features.md:10-45`；`repo/Gameplay/RTS/Campaign_mode.md`（biomes 节）；`repo/Releases/Alpha27.md:15`；`repo/Releases/Alpha34.md`
启示：WorldBox-like 的"地图区块 + 垂直层 + 距离难度曲线"比单纯的噪声地图更有"探索梯度"。

**E19 撤离/开战/突袭经济：地图间移动零耗时、被看见就不能退、可 Pillage 瞬间转移资源**
移动队伍到其他区块不耗时；只有敌人看不见你时才能退出区块返回；回家到达边界与离开位置相关（东南西北）；攻破部落后可 `Pillage` 零耗时把资源和装备转入己方仓库（需有对应存储，无 Grave 不能搬尸体）；远袭期间基地处于 Stasis（昼夜推进但不演算）；反击（Counter-Attack）时绕过敌方出征队直捣其空城，敌方带队者会 5–10% 概率伏击（`Counter-Attacks.md` 作者称查代码确认"无法降低被伏击概率"）。
锚点：`repo/Gameplay/Raiding For Beginners.md:56-70`；`repo/Gameplay/Counter-Attacks.md:18-24`
启示："出征时老巢冻结（stasis）"是让单机+网页异步入侵可实现的极简并发方案——WorldBox-like 若要做异步多人/分享世界，这是现成范式。

## 五、数据驱动与 Mod

**E20 Mod 即文本 DSL：inherit/append/宏/算术表达式/过滤 Effect/可 Mod 的属性与 Buff**
全部游戏内容是可编辑文本表（space-insensitive、`#` 注释）；`inherit` 继承覆写 + `append` 追加 + 多 Mod 并存；Alpha 30 起可改/追加原版元素，允许自定义 biomes/workshops/resources；Alpha 31 起支持宏；Alpha 32 起 Effect 带 Filter 谓词、AI 目标改为通用谓词；Alpha 35 起属性、Buff、体型材料皆可 Mod；UMG 脚本语言生成地图；同时提供 ModBuilder / Structs / VanillaConfigs / Notepad 片段等网页工具。
锚点：`repo/Modding/Modding_Old/Understanding_the_file_formats_for_KeeperRL.md:5-12`；`repo/Modding/ModTutorialChapter1.html:135-160`；`repo/Modding/ModTutorialChapter3.html:436-462`；`repo/Releases/Alpha30.md:90-108`；`repo/Releases/Alpha31.md:30-32`；`repo/Releases/Alpha32.md:53-62`；`repo/Releases/Alpha35.md:49-54`；`repo/Modding/UMG.html:38-68`
启示：见 Agent Note `notes/implemented/architecture/2026-12-17-keeperrl-data-driven-dsl-adoption.md`；这是本 Wiki 对自研引擎最高价值的单点。

---

补充公式/口径速记（详见 `APPENDIX.md`）：
- 蛛网陷阱：受害者力量 5/10/15/…/50 → 缠绕 27/25/22/20/17/15/12/10/7/5 tick（`repo/Dungeon/Construction/Traps.md:44-45`）
- 日光：亡灵每 tick 10% 概率化灰（`repo/Modding/Modding_Old/Modding_Effects.md` Sunlight 节）
- 毒（武器）：20 tick、1.0/60 每 tick；法术/蜥蜴人毒：60 tick、1.0/60 每 tick（`Modding_Effects.md`）
- 火：武器 6.0×0.5/victimStrength，其他来源 6.0×1.0/victimStrength
- 银：对亡灵随机 0.0–0.15 伤害
- 眩晕：武器 1 tick，法术 7 tick
- 告警：玩家被骷髅兵砍头统计"100 heads"包含被宰杀的猪（`FAQ.md`）
