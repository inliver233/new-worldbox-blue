# w03-keeperrl-wiki 附录：规则 / 对象模型 / 证据锚点速查（APPENDIX）

> 本附录与 `REPORT.md` 配套。所有表项均来自 `web_refs/w03-keeperrl-wiki/repo/`（KeeperRL Wiki 仓库，HEAD `5babcdc`，2026-10-13）；带 `⚠` 的是页面标注或作者自述存在不确定/已过时的条目。行号指 `repo/<路径>` 原始文件行。
> 多篇页面相互矛盾时（例如王座价格 500 金 vs 800 金），以标注"较新版本/Alpha 36 页"为准并同时列出冲突。

---

## A. 资源与常量速查

| 资源/常量 | 值/规则 | 锚点 |
|---|---|---|
| 初始随从 | Keeper + 4 Imp（前 4 只 Imp 免费，之后金价指数增长） | `Gameplay/RTS/Quick_Start_Walkthrough.md:64,249`；`Creature/Bestiary/Imp.md` |
| 初始人口上限 | 10（含 Keeper），另有不计入上限的劳动力（Imp/农民/囚犯） | `Gameplay/RTS/Quick_Start_Walkthrough.md:315` |
| 基础资源 | 金、木、石、铁、精金(adamantium)、adoxite、infernite、尸体(corpses)、天使/恶魔虔诚(隐藏) | `Gameplay/RTS/Resources.md:30-120`；`Quick_Start_Walkthrough.md` Resources 节 |
| 资源有限性 | 树不复生、矿脉全显式；熔炉回收铁/精金/Adoxium/Infernite 装备 50% 矿石 | `Gameplay/RTS/Resources.md:9-12` |
| 金→资源 | 需 `Alchemical Conversion` 科技（前置 Alchemy），在 Brewery 兑换 | `Dungeon/Technology/Advances/Alchemical_Conversion.md` |
| 人口上限来源 | 金雕像 +1（50 金）、石雕像 +1 最多 +4（250 石）、王座 +10（800 金，须已征服至少一个主反派）、猪舍 +4 等；农场 16 格/科技 | `Dungeon/Construction/Structures_And_Installations.md`；`Dungeon/Construction/Throne.md`；`Dungeon/Construction/Statue.md`；`Gameplay/Farming.md:8` |
| 王座冲突 ⚠ | `Gold.md` 写"万恶等级 10 后 500 金"；`Throne.md` 写 800 金且需征服一个主要反派——版本差 | `Gameplay/RTS/Gold.md`；`Dungeon/Construction/Throne.md` |
| 囚犯配额 | 每 Prison 格 1 名；15 铁/格；免建前 4 名；Torture table 20 铁；Prison Bars 5 铁/格；转化率约 50% | `Prisoner_Guide.md:19,23`；`Dungeon/Construction/Prison.md:20-27`；`Releases/Alpha25.md` |
| 倒地→捕获窗口 | 300 回合（从倒地时刻算） | `Gameplay/RTS/Quick_Start_Walkthrough.md:390`；`Gameplay/Team_Strategy.md:50-52` |
| 训练设施档位 | 木/铁/精金假人 12 木/铁/精金；木/铁/金书架 +3/+7/+99 法术训练；箭靶 12 木；原版法术训练上限 12 | `Dungeon/Construction/Training_Room.md`；`Creature/Spell/Spell_Guide.md:14-20` |
| 工位容量 | 任一制作站最多 8 个生物协作，可跨站协作 | `Dungeon/Forge.md:16`；`Dungeon/Crafting.md:20-30` |
| 工艺技能门槛 | 精金 50；Adoxium/Infernite 80；传说级（可做肢体/符文）45 或 50 | `Dungeon/Forge.md:23-30`；`Creature/Skill/Forging.md` |
| 岩浆熔炉加成 | 相邻岩浆的熔炉/珠宝台可产出 +40% 属性 | `Dungeon/Forge.md:19`；`Dungeon/Jeweler.md` |
| 进门/传送 | 传送门 2 个自动配对；地图区块间移动零耗时；基地在客场期间 Stasis | `Gameplay/RTS/Quick_Start_Walkthrough.md` Installations 节；`Raiding For Beginners.md:56-70`；`Counter-Attacks.md:18` |
| Z 层资源深度 | 铁/石 3–14~24 层；金 3 层起；精金 ~14 层起（挤占铁/石）；Adoxium/Infernite ~24 层起 | `Dungeon/Underground Features.md:18-21` |
| 无尽模式 | 波次约至 turn 100k 后停止，守住即胜；守卫波次可按内置 28 种波次名（`a curious bandit`…`a pack of trolls`） | `Gameplay/RTS/Endless_Mode.md:13-16,30-60` |
| 伏击概率 | 抵达敌方区块时 5–10%（视反派）；作者查代码称无法降低 | `Gameplay/Counter-Attacks.md:22-24` |

---

## B. 配置 DSL 文件与对象模型速查

| 文件 | 根结构 | 关键字段 | 锚点 |
|---|---|---|---|
| `details.txt` | 模组元信息 | 作者、描述、依赖/提示 | `Modding/ModTutorialChapter1.html:120-135` |
| `creatures.txt` | `"ID" { ... }` | `viewId`、`attr = { DAMAGE ... }`、`body = { type FourLegged HUGE corpseIngredientType addBodyPart intrinsicAttacks { HEAD {{{ Intrinsic ... }}} } drops droppedPartUpgrade }`、`permanentEffects`、`spells`、`hatedByEffect`、`inventory`（可含 `Glyph`）、`steedAchievement`/`killedAchievement` | `Modding/ModTutorialChapter2.html:290-340` |
| `keeper_creatures.txt` / `player_creatures.txt` | `{ { ... } { ... } }`（Keeper 段 + Adventurer 段） | `creatureId = { M F }`、`tribeAlignment = EVIL|LAWFUL`、`immigrantGroups`、`technology`、`initialTech`、`buildingGroups`、`workshopGroups`、`description`；新式另含 `baseName`、`villainGroups`、`zLevelGroups`、`minionTraits`、`maxPopulation`、`startingBase = { w h } "layout"`、`prisoners`、`requireQuartersForExp` | `Modding/ModTutorialChapter1.html:137-165`；`Modding/Modding_Old/Player_Creatures.txt.md` |
| `technology.txt` | 双层 `{ { ... } }` | `"techId" { "描述" { "前置techId" } }`（前置可省） | `Modding/Modding_Old/Understanding_the_file_formats_for_KeeperRL.md:16-45`；`Modding_Technology.md` |
| `build_menu.txt` | 顶层为分组名（`"structure"` 等） | `{ Dig ... }`、`{ Furniture {{ MOUNTAIN }} STONE 5 } "名称" "子菜单" "描述" 0 { TechId "..." }`、`{ Trap ALARM ALARM_TRAP } ...` | `Modding/Modding_Old/Build_Menu.txt.md:5-24`；`Build_Requirements.md` |
| `workshops_menu.txt` | 分组 × 4 子表（Workshop/Forge/Lab/Jeweller） | `{{ ItemType [Variant] }} Speed Resource Amount ["techId"]` | `Understanding_the_file_formats_for_KeeperRL.md:48-95`；`Item_Types.md`；`Modding_Effect_Types.md` |
| `immigration.txt` | 分组（`"imps"`, `"dark_keeper"`, `"white_keeper"`, `"tutorial"`…）→ 条目列表 | `ids`、`traits`、`frequency`、`spawnLocation`（NearLeader/Pregnancy/FurnitureType X）、`keybinding`、`noAuto`、`invisible`、`initialRecruitment`、`consumeIds`、`groupSize = {3 9}`、`autoTeam`、`requirements = { {...} }`、`specialTraits = { { p { ... } } }`、`tutorialHighlight`、`hiddenInHelp` | `Modding/Modding_Old/Modding_Immigration.md:1-130` |
| `immigration.txt` 的 requirement 类型 | 加权元组 `{ 权重 类型 参数 }` | `AttractionInfo <k> {FurnitureType X ...}`、`MinTurnRequirement N`、`CostInfo CORPSE 1` / `GOLD 20`、`FurnitureType X`、`SunlightState DAY|NIGHT`、`TechId "x"`、`Pregnancy`、`RecruitmentInfo {ENEMY_GROUP} 3 FIGHTER`、`TutorialRequirement X`、`NegateRequirement`（Alpha 27 新增）、`Flag`（Alpha 32） | `Modding_Immigration.md:53-120`；`Releases/Alpha27.md`；`Releases/Alpha32.md:52` |
| `immigration.txt` 的 specialTraits 类型 | 概率 + 效果块 | `SkillId X`、`LastingEffect X`、`AttrBonus X n`、`ExtraTraining ARCHERY|MELEE|SPELL n`、`OneOfTraits { ... }` | `Modding_Immigration.md:60-80` |
| `campaign_villains.txt` | 组 → 反派列表 | `ViewID GroupName "显示名" MAIN|LESSER|ALLY [true]`；`inherit ... append { ... }` | `Modding_Enemies.md`；`Villain_Types.md`；`Modding/ModTutorialChapter3.html:436-462` |
| `enemies.txt` | `"ENEMY_ID" { settlement = { type Builtin ... tribe inhabitants = { leader fighters = { count {a b} all { ... } } } locationNameGen race stockpiles furniture outsideFeatures } config = { immigrantInterval maxPopulation ghostProb spawnGhosts prisoners } behaviour = { ambushChance minPopulation minTeamSize triggers = { RoomTrigger "THRONE" 0.0003 ... } attackBehaviour = KillLeader } immigrants = { { ids traits frequency } } }` | 同上；`inherit "RED_DRAGON" { settlement = append { tribe = DARK_KEEPER } }` | `Modding/ModTutorialChapter3.html:455-462` |
| `SkillIDs` | 枚举 | AMBUSH, STEALING, SWIMMING, DIGGING, NAVIGATION_DIGGING, DISARM_TRAPS, SORCERY, CONSUMPTION, COPULATION, CROPS, SPIDER, STEALTH, WORKSHOP, FORGE, LABORATORY, JEWELER, FURNACE, EXPLORE, EXPLORE_NOCTURNAL, EXPLORE_CAVES | `Creature/Skill/SkillIDs.md:24-44` |
| `Traits`（移民 trait） | 枚举 | LEADER, FIGHTER, WORKER, PRISONER, NO_EQUIPMENT, NO_LIMIT, FARM_ANIMAL, SUMMONED, NO_AUTO_EQUIPMENT, DOESNT_TRIGGER, INCREASE_POPULATION；另有 `CAPTURE_RESISTANCE`（Alpha 34）、`CIVILIAN`（ModTutorial 注释） | `Modding_Traits.md`；`Releases/Alpha34.md` |
| `FurnitureType` 枚举 | 约 110 个 | TRAINING_WOOD/IRON/ADA、ARCHERY_RANGE、WORKSHOP、FORGE、LABORATORY、JEWELLER、FURNACE、BOOKCASE_WOOD/IRON/GOLD、THRONE、DEMON_SHRINE、GRAVE、BED1-3、IMPALED_HEAD、TREASURE_CHEST、MINION_STATUE、STONE_MINION_STATUE、EYEBALL、BARRICADE、TORTURE_TABLE、COFFIN1-3、VAMPIRE_COFFIN、WOOD/IRON/ADA_DOOR、PRISON、BRIDGE、MOUNTAIN、GOLD/IRON/ADAMANTIUM_ORE、BOULDER_TRAP、POISON_GAS_TRAP、ALARM_TRAP、WEB_TRAP、SURPRISE_TRAP、TERROR_TRAP、PORTAL、METEOR_SHOWER、PIT 等 | `Dungeon/Construction/Furniture_Types.md:12-125` |
| `ItemType` 枚举 | 56 个 | Knife, Spear, Sword, AdaSword, ElvenSword, BattleAxe, AdaBattleAxe, WarHammer, AdaWarHammer, Club, HeavyClub, WoodenStaff, IronStaff, GoldenStaff, Scythe, Bow, ElvenBow, Leather/Iron/Ada 装备件, Robe, Scroll, FireScroll, Potion, Mushroom, Amulet, DefenseAmulet, Ring, FirstAidKit, Rock, IronOre, AdaOre, GoldPiece, WoodPlank, Bone, RandomTechBook, TechBook, TrapItem, AutomatonItem, UnicornHorn, Torch 等 | `Dungeon/Items/Item_Types.md:13-70` |
| `EffectTypes`（物品变体） | 25 个 | Teleport, Heal, Fire, DestroyEquipment, EnhanceArmor, EnhanceWeapon, Suicide, EmitPoisonGas, CircularBlast, Deception, Summon, SummonElement, Acid, Alarm, TeleEnemies, SilverDamage, CurePoison, Lasting, Permanent, PlaceFurniture, Damage, InjureBodyPart, LooseBodyPart, RegrowBodyPart, DestroyWalls | `Modding_Effect_Types.md` |
| `Effect` 动词（Alpha 30+） | 可组合 | `Filter`（按血量/敌我/体型材质/隐身/囚犯平民/自动机/室内外/昼夜/种族/持物/全局 flag）、`ChainUntilFail`、`AddMinionTrait`、`ChooseRandom`、`FirstSuccessful`、`IncreaseSkill`、`IncreaseWorkshopSkill`、`TakeItems`、`RemoveFurniture`、`Psychiatry`、`AIBelowHealth`、`SpecialAttr`、`SetCreatureName`、`SetViewId`、`Unlock`、`RemovePermanent`、`AddSpellSchool`、`IncreaseMaxLevel`、`GrantAbility`、`TriggerTrap`、`Audience`、`Wish`、`Chance`、`Message`、`Enhance`、`Ice`、`Lasting`（Alpha 33 增可选时长） | `Releases/Alpha30.md:99-112`；`Alpha31.md:30-38`；`Alpha32.md:52-62`；`Alpha33.md` Modding 节 |
| 顶层玩家角色字段（新式） | 28 项 | 另有 `buildingGroups`、`workshopGroups`、`zLevelGroups = { "basic" }`、`startingBase` | `ModTutorialChapter1.html:137-165` |
| 部落对齐 | `EVIL` / `LAWFUL` | 仅两个值，决定可得移民与反派组 | `Villain_Types.md` 旁 `Tribe_Alignments.md` |

### 生物身体模型（`Body`）

| 材质 | 特性（页面原文归纳） |
|---|---|
| FLESH | 有脑、可被交配、掉头即死 |
| UNDEAD_FLESH | 有脑、亡灵、畏阳光、免疫毒/瘟疫/流血 |
| SPIRIT | 受影响于酸；免疫毒/瘟疫/流血/睡眠/休息/饱腹；免疫捆绑与缠绕 |
| FIRE | 受影响于酸；免疫活物病痛、捆绑、冻结/燃烧、缠绕 |
| WATER | 免疫活物病痛 |
| BONE | 亡灵、免疫毒/瘟疫/流血 |
| ROCK / CLAY / IRON / GOLD / ADOXIUM | 受影响于火；免疫活物病痛 |
| WOOD | 易燃；免疫活物病痛 |
| LAVA / INFERNITE | 免疫火与活物病痛 |
| ICE | 免疫寒冷与活物病痛 |

锚点：`Creature/Body/Body.md:9-26`。体型四档 small/medium/large/huge，决定骑乘匹配、受伤部位概率、尸体/元素碎裂物体积（`Creature/Body/Body_Size.md:3-5`）。

---

## C. 生物数值表（摘自 `data/bestiary_stats.md`，全量 144 行）

> 取自 `Creature/Bestiary/*.md` 的 Base Stats（页面自述来自 2018 年代码抽取 + 2026 年复核）；空白=页面未列或未按同格式记录（如龙类页面用不同模板）。完整表见 `reports/w03-keeperrl-wiki/data/bestiary_stats.md`。

| 生物 | 防御 | 伤害 | 法术伤害 | 远程伤害 | 体型 | 近战/法术/弓术训练上限 | 工匠技能 | 招募概率 |
|---|---|---|---|---|---|---|---|---|
| Imp | 15 | 5 | — | — | Small | — | Digging 0.4 | — |
| Goblin | 13 | 12 | — | — | Medium | — | Forge/Workshop/Jeweler/Furnace 0.9, Lab 0.3 | 1（概率字段） |
| Orc | 14 | 16 | — | — | Large | 7 / — / — | Forge 0.3, Workshop 0.3 | 0.7 |
| Orc Shaman | 8 | 12 | 16 | — | Large | 4 / 7 / — | Laboratory 0.7 | 0.15 |
| Bandit | 13 | 15 | — | — | Large | 2 / — / — | — | — |
| Dwarf | 25 | 21 | — | — | Medium | 2 / — / — | Forge 0.8, Furnace 0.8 | — |
| Dwarf Baron | 32 | — | — | — | Medium | 10 / — / — | — | — |
| Knight | 28 | 36 | — | — | Large | 4 / — / — | — | — |
| Duke | 32 | 43 | — | — | Large | 3 / — / — | — | — |
| Cyclops | 40 | 34 | — | — | Large | 5 / — / — | — | — |
| Minotaur | 45 | 35 | — | — | Large | 5 / — / — | — | — |
| Hydra | 45 | 27 | — | — | Large | — | — | — |
| Ghost | 35 | — | 30 | — | Large | — | — | 0.3 |
| Vampire | 17 | 17 | 17 | — | Large | 7 / 7 / — | — | 0.3 |
| Vampire Lord | 17 | 17 | 27 | — | Large | 12 / 12 / — | — | — |
| Harpy | 16 | 13 | — | 15 | Large | 4 / — / 7 | Laboratory 0.3 | 0.3 |
| Skeleton | 13 | 17 | — | 5 | Large | 3 / — / 4 | — | — |
| Zombie | 17 | 14 | — | — | Large | 3 / — / — | — | 0.5 |
| Werewolf | 7 | 20 | — | — | Large | 12 / — / — | — | 0.1 |
| Doppleganger | 25 | — | 5 | — | Large | — | — | 0.2 |
| Gnome | 13 | 12 | — | — | Medium | — | Jeweler 0.5 | — |
| Gnome Chief | 16 | 15 | — | — | Medium | — | Jeweler 1.0 | — |
| Adventurer | 20 | 15 | — | — | Large | 16 / 8 / 8 | — | — |
| Demon Lord | 45 | 40 | 50 | — | Large | — / 7 / — | — | — |
| Elementalist | 20 | 15 | — | — | Large | — / 9 / — | Laboratory 1.0 | — |
| Adamantium Golem | 36 | 36 | — | — | Large | — | — | — |
| Clay Golem | 19 | 17 | — | — | Large | — | — | — |
| Ant Queen | 26 | 30 | — | — | Medium | — | — | — |
| Cave Bear | 18 | 20 | — | — | Medium | — | — | 0.1 |
| Boar | 10 | 10 | — | — | Medium | — | — | — |
| Bat | 16 | 3 | — | — | Small | — | — | 1.0 |
| Angel | 22 | — | 20 | — | Large | — | — | — |

---

## D. 法术学校与法术速查（`Creature/Spell/Spell_Guide.md`）

| 学校 | 法术（等级 / 冷却 base-min / 效果要点） |
|---|---|
| Healer | Healing（初始/法师4/矮人2；31-10；回满自身）；Advanced Healing（1；31-10；自身或相邻友方）；Expert Healing（2；31-10；直线 4 格含敌）；Group Healing（7/矮人12；51-25；2 格半径友方）；Cure Poison（3/法师6；51-25）；Advanced Cure Poison（4）；Cure Blindness（5）；Poison Resistance（6；101-50；约 30 回合） |
| Mage | Directed Blast（1；21-5；直线击退不伤血、不会推入危险地形）；Escape（2；101-50；传 6 格远离已知敌人）；Haste Self（8；61-30；额外移动）；Magic Missile（3；21-5；4 格穿透、会误伤友军）；Advanced Magic Missile（7；8 格、越过友军）；Expert Magic Missile（11；12 格）；Teleport（5；201-50；3 格）；Advanced Teleport（10；8 格）；Defense Bonus（9/矮人1；81-30；+3 防 40 回合）；Invisibility（12/Illusion4；301-100；15 tick） |
| Spiritualist | Heal Spirit（1；31-10；回满 Materialization）；Advanced Heal Spirit（4；直线 4 格）；Heal Spirit Group（7；51-25） |
| Illusion | Deception（1；61-30；召 3–7 幻象 5–10 tick）；Panic（2；51-25；5 格直线）；Fog Cloud（3；61-30；4 格半径雾，挡视线与远程）；Pacify（5；61-20；2 格单体 Peaceful）；Advanced Invisibility（6；301-100；与基础版代码相同）；Blink（8；冷却 1；2 格 Escape） |
| Chickenmancy | Summon Chicken（1；5）；Summon More Chickens（2；10-3；3–5 只）；Chickenmorph（5；101-30；自身变鸡 10 回合无敌）；Advanced Chickenmorph（7；101-30；5 格单体）；Chickengeddon（7；301-150；20 格半径全体变鸡 10 回合无敌） |
| Dwarf | Damage Bonus（3；81-30；+近战 40 回合）；Advanced Defense Bonus（5/僵尸法师2）；Dig（6；10；直线 7 格拆墙）；Advanced Damage Bonus（7/僵尸法师3）；Earth Elemental（8；81-30；100 回合）；Mass Defense Bonus（9/僵尸法师6；10 格友方）；Advanced Earth Elemental（10；2–4 只）；Mass Damage Bonus（11/僵尸法师7） |
| Zombie Mage | Summon Flies（1；61-30；3–7 只 100 tick）；Animate Corpses（4；201-50；3–5 尸体 10–20 回合）；Blindness（5；21-10；直线 5 格 5 回合）；Advanced Animate Corpses（8；6–5（sic）；30–50 回合） |

其他零散法术名（`Creature/Spell/Spell.md` 全表 90+ 个，含火/冰/酸/龙息/召唤/`grant wish`/`double trouble`/`adoxie_*`/`shapeshift` 等）；`Creature/Spell/Spells.md` 还列了 Fighter/Archer/Vampire 校（shove、swap positions、bypass-allies、ennoblement 已淘汰）。
锚点：`Creature/Spell/Spell_Guide.md:30-330`；`Creature/Spell/Spells.md:1-60`；`Creature/Spell/Spell.md`。

---

## E. 科技树（`Dungeon/Technology/Technologies.md:9-40`）

| 科技 | 前置 | 解锁/作用 |
|---|---|---|
| Alchemy | — | 实验室，基础药水 |
| Incendiary Alchemy / Advanced Alchemy | Alchemy | 燃烧药水 / 强效药水 |
| Embalming → Advanced Embalming → Master Embalming | 链式 | 尸体防腐香膏三档 |
| Necromancy → Advanced Necromancy → Master Necromancy | 链式 | 停尸台/亡灵三档 |
| Alchemical Conversion | Alchemy | 金 ↔ 资源 |
| Humanoid Mutation / Beast Mutation | Alchemy | 培育传说人形/兽类 |
| Chicken Breeding → Pig Breeding → Cow Breeding | 链式 | 鸡舍/猪圈/牛栏（各 16 格动物房） |
| Iron Working | — | 熔炉、铁假人 |
| Jewellery | Iron Working | 珠宝台 |
| Two-Handed Weapons | Iron Working | 战锤/战斧 |
| Traps → Advanced Traps | 链式 | 陷阱与机关 |
| Archery | — | 弓与箭靶 |
| Sorcery → Advanced Sorcery → Master Sorcery / Demonology / Magical Weapons | 链式 | 法系三档、恶魔shrines、魔法武器 |
| Worship | — | 天使神龛 |
| Automatons → Advanced Automatons → Automaton Brains / Aerodynamics | 链式 | 自动机四档 |

另：Alpha 26 起金币/法力改为"地牢等级"经验（`Releases/Alpha26.md:18`）；每项研究 100 法力（首项免费除外，`Technology.md`）；`Book of Master/Advanced Alchemy/Beast/Humanoid Mutation` 1000 金可直解（`Consumables.md` Books 节）。部分科技还存在于更早页面（如 `Worship`、`Automatons`、`Incendiary Alchemy` 仅在总表出现）。

---

## F. 建筑/设施价格速查

| 建筑/家具 | 成本 | 作用 | 锚点 |
|---|---|---|---|
| Wooden door / Iron door / Ada door | 各材质 5；Gate 16（2 段×8） | 阻挡/可锁 | `Dungeon/Construction/Door.md` |
| Bridge | 5 木或石（另一页写 20 木 ⚠） | 跨水/岩浆；木桥在岩浆上会烧 | `Dungeon/Bridge.md`；`Structures_And_Installations.md` |
| Barricade | 20 木（需 Crafting） | 挡人不挡气 | `Structures_And_Installations.md` |
| Torch / Standing Torch | 0 / 木 | 光照 8.2，提效 | 同上 |
| Eyeball | 10 mana（旧）/ 消耗资源（Alpha 23） | 视野 30 格 | 同上 |
| Workshop | 15 木 | 急救包/弓/非金属武器/陷阱 | `Manufactories.md` |
| Forge | 20 铁（Iron Working） | 金属武器/护甲 | 同上；`Forge.md` |
| Laboratory | 10 石（Alchemy） | 魔法药水 | 同上 |
| Jeweller | 12 木（Jewellery） | 戒指/护符 | 同上 |
| Bed / Beast Cage | 12 木 / 8 木 | 人形睡眠 / 野兽兽栏 | `Bed.md`；`Beast_Cage.md` |
| Graveyard | 15 石 | 存尸体、亡灵生成/睡眠 | `Graveyard.md` |
| Prison | 15 铁/格；Torture Table 20 铁 | 收容/转化 | `Prison.md` |
| Demon Shrine | 30 金（Demonology 前置） | 恶魔系移民 | `Ritual_Room.md` |
| Throne | 800 金（或旧页 500 金） | +10 人口，激怒邻邦 | `Throne.md`；`Gold.md` |
| Gold/Stone Statue | 50 金 / 250 石（石像最多 +4） | 各 +1 人口 | `Structures_And_Installations.md` |
| Treasure Chest | 5 木 | 存金，无限容量 | `Treasure_Chest.md`；`Storage.md` |
| Archery target | 12 木 | 弓术训练 | `Training_Room.md` |
| 动物围栏/鸡舍猪圈牛栏 | 木（Farm plot 同价） | 人口上限 | `Gameplay/Farming.md` |

房间 UI 说明：1.0 版"房间"不再是划区，而是放家具+铺地板+火把照明（`Dungeon/Construction/Rooms.md`）；Storage 分 material / equipment 两类，单格无上限（`Storage.md`）；Add "furniture layers" 标记为 Not used。

---

## G. 陷阱与状态数值

| 项 | 数值/公式 | 锚点 |
|---|---|---|
| Terror trap | 恐慌 15 tick | `Dungeon/Construction/Traps.md:18` |
| Gas trap | 毒气扩散并随距离稀释 | 同上 |
| Web trap | 力量 5→50 对应缠绕 27→5 tick（表见 Traps.md:44-45） | 同上 |
| Boulder trap | 直线 8 格、最多转向 3 次、碾过一切（不伤 huge） | 同上；`Releases/Alpha24.md` |
| Surprise trap | 传送 8 格内友军到入侵者旁 | 同上 |
| 位移/机关陷阱 | Gargoyle、Blast、Trap Trigger、Destroy Walls（Gnome，拆 2 格内墙） | `Constructions.md`；`Releases/Alpha30.md`；`Alpha33.md` |
| 毒（武器）| 20 tick，1.0/60 每 tick | `Modding/Modding_Old/Modding_Effects.md` |
| 毒（法术/蜥蜴人）| 60 tick，1.0/60 每 tick | 同上 |
| 火（武器/其他）| 6.0×0.5/Strength；6.0×1.0/Strength | 同上 |
| 银 | 对亡灵随机 0.0–0.15 | 同上 |
| 眩晕 | 武器 1 tick；法术 7 tick | 同上 |
| 阳光 | 亡灵每 tick 10% 化灰（骷髅与吸血鬼领主除外） | 同上；`Creature/Body/Trait_Guide.md:78` |
| 抗性/易伤 | 各 −30% / +30%；火焰抗性=完全免火 | `Creature/Buffs_And_Nurfs/Features.md:94-100` |
| 速度 | 2 动/回合；slowed 每 2 回合 1 动；Alpha 32 起 speed/slowness 仅影响移动 | `Features.md:56`；`Releases/Alpha32.md` |
| 失肢惩罚 | 断头：亡灵致盲/其他死亡，Str −3 Dex −3；一臂：不能用弓/双手武器，−2/−2；无臂：−4/−4；一腿：只能爬、更易被爆头，−5/−10；无腿：−10/−20；单翼：不能飞，−2/−3 | `Creature/Injury/Injury.md:1-40` |
| 转换/冷却口径 | 冷却 `{base min}` 由 spell speed 线性落于区间；原版法术训练 ≤12 | `Spell_Guide.md:14-20`；`Releases/Alpha35.md:53` |

---

## H. 证据锚点索引（≥30 条）

| # | 主题 | 锚点 | 要点 |
|---|---|---|---|
| 1 | 双模式共用对象数据 | `repo/Gameplay/Roguelike_Realtime_Strategy_Concept.md:41` | "the object data is the same as playing RTS" |
| 2 | 切换模式不推进时钟 | `repo/Releases/Alpha27.md:46` | 实时↔回合切换不推进游戏时钟 |
| 3 | 键位与 4 档速度 | `repo/Gameplay/RTS/Shortcut_Keys.md:53-57` | 1/2/3/4 调速、Space 暂停 |
| 4 | 初始人口 10 | `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:315` | 含 Keeper，另有劳工 |
| 5 | Imp 指数成本 | `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:249` | 4 只后金价指数增长 |
| 6 | 300 回合捕获窗 | `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:390` | 倒地后 300 回合 |
| 7 | 转化保留属性 | `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:396` | 转化后属性/技能保留 |
| 8 | 暴动风险条 | `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:404` | Villain bar 提示 |
| 9 | 囚犯转化不可见种子 | `repo/Prisoner_Guide.md:50` | creatureId 决定；约半数 |
| 10 | 监狱铁耗与隔断 | `repo/Prisoner_Guide.md:19,23` | 15 铁/格；公共牢房 255 vs 单人 675 |
| 11 | 50% 转化率 | `repo/Gameplay/RTS/Endless_Mode.md:55` | 无尽模式提示 |
| 12 | 资源有限+回收 50% | `repo/Gameplay/RTS/Resources.md:9-12` | 树不复生；熔炉回收 |
| 13 | 科技全表 | `repo/Dungeon/Technology/Technologies.md:9-40` | 30 余项及前置 |
| 14 | 岩浆熔炉 +40% | `repo/Dungeon/Forge.md:19` | 邻岩浆工位 |
| 15 | 精金 50 / 异金属 80 | `repo/Dungeon/Forge.md:23-30` | 工匠技能门槛 |
| 16 | 工位 8 人 | `repo/Dungeon/Forge.md:16` | 8 生物协作、可跨站 |
| 17 | 制作队列规则 | `repo/Dungeon/Crafting.md:37-52` | 绿条/+/−/X 退款/升级须先入库 |
| 18 | Luxury 双用途 | `repo/Dungeon/Luxury.md:20-22` | 工位最高 2x；10–14 级宿舍 |
| 19 | 经验与临时 XP | `repo/Gameplay/Roguelike/Experience.md:37-38` | 0.02 XP 下限；sidekick 临时经验 |
| 20 | 宿舍等级门槛 | `repo/Gameplay/Roguelike/Experience.md:46-54` | 0–5 / 5–10 / 10–15 |
| 21 | 法术全书架上限 | `repo/Creature/Spell/Spell_Guide.md:18-19` | 木 +3 铁 +7 金 +99；原版 ≤12 |
| 22 | 攻击触发示例 | `repo/Modding/ModTutorialChapter3.html:448-500` | DRAGON_BASE triggers/attackBehaviour |
| 23 | 部落示例 | `repo/Creature/Tribe/Tribe.md:8-90` | 人类村庄、矮人、精灵、龙穴… |
| 24 | 终局 Adoxie | `repo/Creature/Tribe/Tribe.md:90-93` | 击败黑暗之神 Adoxie |
| 25 | 伏击 5–10% | `repo/Gameplay/Counter-Attacks.md:22-24` | 作者称查代码不可降低 |
| 26 | 远征零耗时/Stasis | `repo/Gameplay/Raiding For Beginners.md:56-62` | 地图移动零游戏时间；Base Stasis |
| 27 | 奴隶头目掉落 | `repo/Gameplay/Raiding For Beginners.md:42` | Slayer 称号每属性 +1 |
| 28 | 农业 16 格 | `repo/Gameplay/Farming.md:8` | 每科技 16 格动物房 |
| 29 | 无尽模式波次与阶段 | `repo/Gameplay/RTS/Endless_Mode.md:13-45` | ~100k 回合后停波 |
| 30 | 9 大派系 | `repo/Gameplay/RTS/Alternative_keeper_characters.md:13-60` | Evil Wizard/Goblins/Necro/Dwarves/Gnomes/White Knight/Fallen Knight/Cyclops/Zombies |
| 31 | 阵营判定 | `repo/Gameplay/Roguelike/Tribe_Alignments.md:19-27` | EVIL / LAWFUL |
| 32 | 反派类型 | `repo/Gameplay/Roguelike/Villain_Types.md:18-27` | MAIN / LESSER / ALLY |
| 33 | 地形生物群系 | `repo/Gameplay/RTS/Campaign_mode.md:24-60` | Grassland/Forest/Mountain/Snow/Desert/Swamp |
| 34 | 地下层特征 | `repo/Dungeon/Underground Features.md:10-45` | 14 层精金、24 层异金属、4x4 魔法池 |
| 35 | 身体材质 | `repo/Creature/Body/Body.md:9-26` | 16 种材质规则 |
| 36 | 特性总表 | `repo/Creature/Body/Trait_Guide.md:5-88` | Flying/Slow/Fast/Blind/Humanoid/Not Breathing/Brainless/Stationary/Uncorporal/Undead |
| 37 | 属性定义 | `repo/Creature/Skill/Attribute/Attribute.md:9-30` | 17 个属性 |
| 38 | Buff 清单 | `repo/Creature/Buffs_And_Nurfs/LastingEffects.md:20-110` | 60+ 项 |
| 39 | 抗性 30% | `repo/Creature/Buffs_And_Nurfs/Features.md:94-100` | 内禀/药水 |
| 40 | 失肢减益 | `repo/Creature/Injury/Injury.md:1-40` | 各部位惩罚 |
| 41 | Mod 语法 inherit | `repo/Modding/ModTutorialChapter1.html:137-165` | 龙裔冒险者 + inherit |
| 42 | Mod 生物定义 | `repo/Modding/ModTutorialChapter2.html:290-335` | BLUE_DRAGON 全字段 |
| 43 | Mod 反派/append | `repo/Modding/ModTutorialChapter3.html:436-462` | DRAGON_COTTAGES inherit append |
| 44 | 文件格式总览 | `repo/Modding/Modding_Old/Understanding_the_file_formats_for_KeeperRL.md:5-12` | 空格归一、# 注释、表结构 |
| 45 | 移民配置 | `repo/Modding/Modding_Old/Modding_Immigration.md:1-130` | 7 类 requirement 实例 |
| 46 | UMG 地图脚本 | `repo/Modding/UMG.html:40-68` | 地图生成脚本语言与文档链接 |
| 47 | Alpha 36 性能条目 | `repo/Releases/Alpha36.md:23-100` | tick 限 20ms、AI FPS 优化、物品堆 2^16 |
| 48 | Alpha 35 全 moddable | `repo/Releases/Alpha35.md:14-54` | 属性/Buff/材质可 Mod、算术表达式 |
| 49 | Alpha 32 谓词 AI | `repo/Releases/Alpha32.md:52-62` | AITarget→通用 AI Effect + 谓词 |
| 50 | Alpha 30 多 Mod 并存 | `repo/Releases/Alpha30.md:90-108` | 多 Mod、自定义 biome/作坊、Filter Effect |
| 51 | Alpha 27 Z 层 | `repo/Releases/Alpha27.md:15-28` | Z-levels、glyph、阵型 AI |
| 52 | Alpha 26 地牢等级 | `repo/Releases/Alpha26.md:17-21` | 基础 Mod 支持；法力→地牢等级；Luxury |
| 53 | Alpha 24 回合与三档速度 | `repo/Releases/Alpha24.md:16-36` | 显式回合/半回合；3 档速度；quarters |
| 54 | Alpha 23 经验三型 | `repo/Releases/Alpha23.md:22-31` | 移除力/敏/命中；三经验；法术/远程属性 |

---

## I. 未验证项与局限

1. **站点文本与当前 Steam 1.0 版的差异**：Wiki 最新发布日志停在 Alpha 36（`Releases/Alpha36.md`），而 `Gameplay/RTS/Quick_Start_Walkthrough.md:256` 提到"KeeperRL 1.0"，多处页面（Forge.md、Luxury.md、Crafting.md、Experience.md）也已按 1.0 口径写。两者并存，且 `Resources.md` 仍写"Adoxite"、`Quick_Start_Walkthrough.md` 仍写"Adoxium"，个别价格（王座 500 vs 800 金、Bridge 5 vs 20 木）不一致，无法从 Wiki 单独裁决。
2. **数值表时效**：`Creature/Creatures_Guide.md:9` 明确"extracted from the game-code in February 2018"，`Creature/Bestiary/*.md` 的 Base Stats 更早；`Creature/Role/Minion/Minions.md` 自标"stats are out of date"。只能作为历史/结构性参考，不能当作当前数值。
3. **未读/未覆盖**：94 个 missing 存根页（含 `Missing/` 整目录 46 个）与 20 个 stub/tiny 页未提供事实；`Idea/` 66 页中约一半为 missing（32 个），其余 34 个为早期玩家点子，只有少量被采纳（`FAQ/FAQ.md` 承认"Most of them are not"）。
4. **动态 HTML 页**：`Modding/VanillaConfigs.html`、`Modding/Mods.html` 系列、`Modding/Structs.html`、`Modding/ModBuilder.html`、`Modding/GithubModDownloader.html` 依赖浏览器端 JS/GitHub API，静态文本只有骨架；其中 VMG/Structs 的说明文字可读，实际配置内容未取得。
5. **源码仓库未访问**：本次严格只读 `web_refs/w03-keeperrl-wiki/`；凡涉及"代码里到底怎么实现"的判断（如 `Counter-Attacks.md:24` 作者自述"quick code-check"、`Spell_Guide.md` 提到"per code"）均为转述，未独立验证。与源码仓库（07-keeperrl）的对照留待主进程做。
6. **第三方资料**：未使用 keeperrl.fandom.com 等外部 Wiki；若需补充 1.0 后的最新内容，需另行抓取并标注域名与可信度。
7. **行号漂移**：所有行号为 HEAD `5babcdc` 的 `repo/` 原始文件行号；仓库后续提交会漂移，届时以标题/关键词检索为准。

---

## J. 版本时间线：机制里程碑速查（`Releases/Alpha*.md`）

| 版本 | 页面标注时间 | 关键机制（页面原文要点） | 锚点 |
|---|---|---|---|
| Alpha15 | 2015-07-02 | 人口上限（初始 10）+ 王座 +10 + 猪圈 +4 + 雕像 +1；取消随从工资；Forbid zone；队伍 go-to 取代 guardpost | `Releases/Alpha15.md:8-20` |
| Alpha16 | — | 墓园/地下墓穴；矿镇；友好村庄招募；赎金；商店；牛头人/九头蛇/巨蛛/巨蚁反派；程序化推箱子关；Elementalist 反派 | `Releases/Alpha16.md` |
| Alpha17 | — | 传说随从预生成（16 个）；缩放 1x/2x | `Releases/Alpha17.md` |
| Alpha18 | 2016-05 | 战役模式含 Keeper 对 Keeper；geology 科技；换队长；王座产 mana | `Releases/Alpha18.md` |
| Alpha19 | 2016-07 | 冒险者战役；SFML→SDL2/OpenGL/OpenAL；内存 −50%（复用相同地图格对象）；帧率 +50%；留言板；小聚落 | `Releases/Alpha19.md:15-25` |
| Alpha20 | 2016-10 | 钢资源/熔炉；自由铺地板与家具；手动排产；自动机/合并制作任务；新技能影响工坊与法力 | `Releases/Alpha20.md` |
| Alpha21 | — | 新移民系统与 UI（统一移民/招募/繁殖/imp 召唤）；"新战役"模式（固定 Keeper 位置与反派）；旧战役改名 free play；邪恶度触发 → 已征服反派数 | `Releases/Alpha21.md:1-12` |
| Alpha22 | — | 教程模式；存档时间/体积减 2–3 倍；传送门变建筑；资源缩 5 倍 | `Releases/Alpha22.md` |
| Alpha23 | — | 无尽模式；法术伤害/远程伤害属性；移除力/敏/命中与 miss；3 类经验（近战/法术/远程）；木/铁/金三档图书馆；技能/任务不再硬编码；抗性/易伤改效果 | `Releases/Alpha23.md:16-45` |
| Alpha24 | — | 囚犯保留身份、可转化、可做工、可越狱；矿脉被守卫；geology 移除；steel→adamantium；quarters；硬岩；铁/精金门；显式回合/半回合；3 档速度；hand torch；王座/铁匠等 | `Releases/Alpha24.md:16-50` |
| Alpha25 | — | 黑暗骑士；挖护城河；ego 物品；门/镜子/魔抗；工具 AI 多格拾取；stand ground/ignore enemies；狼群占 1 人口；石雕像（最多 +4）；impossible 移除 cyclops proximity 触发；最多 4 囚犯免牢房 | `Releases/Alpha25.md` |
| Alpha26 | — | 白骑士；室外建筑；基础 Mod 支持；地牢等级替代 mana；Luxury 系统替代格子效率；亡灵睡棺材；细/豪华床；木乃伊；王座召敌；racist traits | `Releases/Alpha26.md:10-35` |
| Alpha27 | — | Z-levels；glyph 升级物品；神庙/遗迹；龙火焰 AI；leisure 区；无方向投掷/远程；阵型 AI；trap disarm；entertainer/bad breath 特质；Hydra 7 头；僵尸啃咬等 | `Releases/Alpha27.md:14-48` |
| Alpha28 | — | 合并 campaign/free play/endless；多法术学校；demon ritual 由普通随从执行；spirit 有 materialization 血条；新 Mod 菜单+在线下载；自定义 sprite；campaign 与 endless 敌人可 Mod；全部家具/陷阱可 Mod；magical floor | `Releases/Alpha28.md:8-30` |
| Alpha29 | — | Steam Workshop；传染瘟疫；Z 层敌人发现即攻；elite 设置；间谍；格挡（parry）；诗；尸体血水；随机词缀；Adoxie 实体；黑鼠瘟疫层；净化等 | `Releases/Alpha29.md:8-30` |
| Alpha30 | — | 侏儒；自动机拼装 4 种机身×头×臂；新陷阱（destroy walls/trap trigger）；retired enemy 复用玩家基地；slayer 称号；绘画/诗；multi-weapon；Swarmer；Filter Effect；多 Mod 并存；自定义 biome/作坊/资源；`--worldgen_test` | `Releases/Alpha30.md:8-60` |
| Alpha31 | — | Warlord 模式；Adoxie 冒险者；重做 Demon Den/城堡；可 Mod 地图生成；宏；Unlock Effect；Vec2 规则；append 工坊；itemsRemovedEffect | `Releases/Alpha31.md:15-40` |
| Alpha32 | 2021-04 | 阵型 AI 排后；melee/ranged AI 每生物可选；polymorph；bypass allies；spell AI 求最大收益；speed 只影响移动；3 组守卫；vampire lord/blink；companion 系统；Effect 转化；SpecialAttr；predicate AI；远程武器=法术；maxHits | `Releases/Alpha32.md:14-62` |
| Alpha33 | — | 可选矮人派系；Adoxium/Infernite；经验按"唯一击杀数"；专门存储；flanking/parry 重做；熔炉回收；石像鬼/爆炸陷阱；箭缝墙；监狱必须栅栏围合；Z 层敌人 | `Releases/Alpha33.md` |
| Alpha34 | — | 坐骑（steed）自动分配；多楼梯/跨层传送门；Z 层对齐；屋顶只需 building interior；自动机组装简化；非人形肉身可俘；捕获抗性；野生动物重生；牛鸡育种；djinn 挪位 | `Releases/Alpha34.md` |
| Alpha35 | — | 军团开阔地增强；spell speed 属性；技能→属性；偷盟友变敌对；旅行后伏击；infernite 火伤；自动机必须带升级；冷/酸/火伤与免疫；属性/Buff/材质可 Mod；算术表达式；冷却区间 | `Releases/Alpha35.md:3-54` |
| Alpha36 | — | Steam Deck；训练提速 70%；AI 不再对友军扔治疗药；移除火把另立命令；起始 biome 随机；Z 层敌人再平衡；Mod 菜单重做；所有 build item 必须进组；单 tick ≤20ms；物品堆 2^16 | `Releases/Alpha36.md:20-105` |

---

## K. 部落/定居点与触发速查（`Creature/Tribe/Tribe.md`、`Modding/Modding_Old/Modding_Enemies.md`）

| 类别 | 成员（页面列举） | 要点 |
|---|---|---|
| 人类系 | 村庄（knight+archers+peasants+children+牲畜，大村有名字）、孤屋（peasant+牲畜+女巫人守卫）、铁匠铺（town+forge，可招传奇匠）、城堡（duke 领 knights/archers/priests；建王座或挂囚犯头会被攻；可接受赎金）、Teuton 城堡（teuton boss+teutons+friars）、强盗洞穴（bandit leader，会伏击/勒索/偷金）、沙漠盗贼（sandstone 城堡、骆驼、thief leader+独有 sorcerer，可被 throne/head 触发，地下有时有 Djinn） | `Tribe.md:13-33` |
| 精灵/蜥蜴/黑暗精灵/侏儒 | 精灵小屋（elven archers）；Dark Elf Caves / 矿镇（可招 dark elf warrior、dark elf lord、children，有移民，入口隐蔽）；侏儒矿镇（gnome chief，和平不入侵，商店好货）；蜥蜴人（森林小屋/泥屋/沙漠大泥村，lizard lord，商店蘑菇，可伏击、憎恨扩张的 Keeper，immunity 毒） | `Tribe.md:43-55` |
| 兽人系/哥布林 | goblin cottage（常在精灵旧址上）；goblin caves（greenskins 忠诚，可有 troll 领，地下多层）；goblin king 最大聚落（warriors/guards/wizards/archers/priests/kaboomers+troll）；orc 村庄/兽人系（warrior/shaman 领 warrior） | `Tribe.md:34-42` |
| 矮人 | Dwarf Vaults（Z 层，other dwarves 忠诚）、Dwarf Caves、矿镇（dwarf baron 领，有 shop/宝箱）；被挑衅/偷窃才攻，可赎金 | `Tribe.md:38-39` |
| Z 层怪物 | 鼠洞（rat king）、蝙蝠层、红龙+fire elemental 的熔岩层、僵尸城堡（swarmer）、黑龙城堡、Balrog 层（troll+goblin）、Kraken 层、空层 | `Tribe.md:40-42` |
| 其他 | 狼窝/蝙蝠洞/熊窝；蚁巢（ant queen/worker/soldier）；黑鼠（带瘟疫）；巨蛛洞/独眼巨人洞/雪人/九头蛇沼泽/牛头人迷宫；红/黑/绿龙洞、白龙冰窟；Adamantium Golems；墓园（zombies）；Harpy Caves；Vampire Vaults；独角兽群；Darkshrine（demon lord）；Ent Woods/Dryad Woods；Rat People；Wizard Towers；Dark Mages；黑市（隐藏，守卫）；Death's lair；Hell（Satan 领 devil） | `Tribe.md:55-95` |
| 非生物地点 | 散落尸体堆（可拾）、远古遗迹（幽灵夜出）、Sokoban 谜题、圣殿/邪殿（可破坏祭坛获利）、Adoxie 双脚雕像、终局 Adoxie 神庙（Adoxie priest+abomination+spider food） | `Tribe.md:86-94` |
| 触发类型（`campaign_villains.txt` / `enemies.txt` 配置） | `RoomTrigger "THRONE" 0.0003`、`RoomTrigger "THRONE_HUMAN" 0.0003`、`RoomTrigger "IMPALED_HEAD" 0.0001`、`SelfVictims`、`NumConquered 2`、`StolenItems`、`FinishOff`、`Proximity`、`AggravatingMinions`、`MinPopulation`、`Attack Trigger: 玩家金太多`（Bandit）、`Army size`（Cyclops） | `ModTutorialChapter3.html:455-500`；`Creature/Bestiary/Bandit.md`、`Cyclops.md` 的 Behavior 节 |
| 友好度/行动方式 | `ambushChance`（如 0.1）、`attackBehaviour = KillLeader`（或偷金/掳人）、可勒索赎金、可被盟友偷窃激怒、White Knight 阵营专属 allies（Teutons、Angels、dwarven blacksmiths） | `ModTutorialChapter3.html:490-500`；`Alternative_keeper_characters.md` |

---

## L. Endless 波次与早期设计素材（`Gameplay/RTS/Endless_Mode.md`、`Idea/` 抽样）

- 无尽波次名（28 条，从弱到强）：`a curious bandit`、`a lizardman scout`、`an ant patrol`、`a nest of lizardmen`、`a gang of bandits`、`an ant soldier patrol`、`an alchemist's clay golems`、`an alchemist's stone golems`、`an ant soldier patrol`、`an army of ants`、`a group of ents`、`a band of dwarves`、`an alchemist's iron golems`、`a dwarf tribe`、`a patrol of archers`、`a lonely knight`、`a group of warriors`、`an army of warriors`、`an army of knights`、`a cyclops`、`a witchman`、`a minotaur`、`an elementalist`、`a green dragon`、`a red dragon`、`a black dragon`、`a group of adventurers`、`a pack of trolls`（`Endless_Mode.md:58-90`）。
- 无尽三阶段：①从零建地牢、扛零星 bandit/lizardman，直到波次打不过、高级随从练满；②靠转化入侵者扩军，同时抓 goblin（做陷阱）、shaman/priest（治疗）、能管监狱不暴动的随从，并打 adamantium golem；③波次约 turn 100k 后停止，再击败 Adoxie 即胜（`Endless_Mode.md:28-45`）。
- 早期玩家点子（`Idea/`，多数未采纳，仅供 WorldBox-like 参考做"文明/生态扩展"脑洞）：Jungle/Ocean/Huge city/Mountain 等新 biome 需求；新触发（Disillusionment/Assassination/Arson/Betrayal/Greed/Defend the forest/Vampiric Influence）；新任务（Necromancy/Drinking/Brawling/Rebellion/Fishing/Alluring Dance）；新反派配置（Ant Hive/Grand Elvish City/Three cyclops/The forty thieves/Wolfville/The seven witches）；新资产管理（Map Editor Ideas 约 7KB）；新生物（Eagle/Red Scorpion/Red and black snake/Giant snake 等）。这些页是 2017 年前后的社区提案，页面自身声明"很多已过时"（`Idea/Idea.md`）。

---

## M. 与自研引擎的"最小可行规则集"（从本 Wiki 抽取的 12 条）

1. 每生物 = 名称 + 属性包（≤17 项）+ 二进制技能集 + 持久效果集 + 身体部位/材质 + 装备槽 + 库存表。
2. 每科技 = 名称 + 描述 + 1 个前置（链式树，宽而浅）。
3. 每建筑 = 家具类型枚举 + 资源×数量 + 所属菜单组 + 前置条件（TechId/DungeonLevel）+ 效果钩子（entry/tick/usage/itemsRemoved）。
4. 每部落 = settlement(种族/领袖/战士/库存/家具) + config(移民间隔/人口上限/囚犯开关) + behaviour(触发条件表/伏击率/攻击行为) + immigrants(可招表)。
5. 每移民 = ids + traits + frequency + spawnLocation + requirements(加权门槛) + specialTraits(概率特质)。
6. 每法术 = 学校 + 解锁等级 + 冷却区间 + 目标/范围 + Effect 链（替代关系）。
7. 每陷阱 = 触发范围 + Effect（恐慌/毒气/蛛网/巨石/传送/警报）。
8. 每状态 = 长效 Effect 枚举（60+），统一由装备/药水/法术/建筑/事件施加。
9. 每资源 = 有限矿藏 + 回收比 50% + 金兑换科技。
10. 每局 = 人口上限标量（10 + 建筑加成）；每 10–15 级老兵需 Luxury 配额；Luxury=工位效率倍率（≤2x）。
11. 每队 = 队长控制模式（跟随/固守/追击/全控）+ 临时 XP。
12. 每图 = 区块 + Z 层深度（资源带 3/14/24）+ 距离难度曲线 + 零星兴趣点（标记主特征/隐藏次特征）。
