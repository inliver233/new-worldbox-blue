# w03-keeperrl-wiki 深度调研报告：KeeperRL 社区 Wiki（keeperrl_wiki）

> 模板 0–14 章结构。本目标不是源码仓库而是一个**玩法/规则/数据配置文档站点**，因此第 2/6/8/10/13 章按"Wiki 页面揭示的规则与配置事实 + 与源码调研的互补点"来写，页面未涉及的底层实现细节写明"页面未涉及，留待源码调研（07-keeperrl）对照"。
> 事实标注：`[自述]` = 作者/玩家攻略页面上的说法；`[推断]` = 跨页归纳或对设计意图的推断；无标注=页面直接陈述的规则条目。所有锚点为 `repo/<路径>:<行号>`（仓库 HEAD `5babcdc`，2026-10-13），纯文本副本位于 `web_refs/w03-keeperrl-wiki/text/`。

---

## 0. 元信息与仓库速览

- **项目/来源**：KeeperRL 社区 Wiki，线上 `https://miki151.github.io/keeperrl_wiki/`；源仓库 `https://github.com/miki151/keeperrl_wiki.git`，本地 `web_refs/w03-keeperrl-wiki/repo`；HEAD `5babcdc988336248d5ea9ac9ad55b82d6262ad20`（2026-10-13T21:30:43-04:00，"Merge pull request #45 from KA101/GuideProofread"）；`--depth 1` 浅克隆仅 1 个 commit，无法统计完整提交史。
- **许可证**：仓库根目录未见 LICENSE 文件；README 仅说明"Contribute to the wiki here… The KeeperRL wiki is recompiled from this repository"（`repo/README.md`）。`[推断]` 内容版权随 KeeperRL 项目（作者 Michał Brzozowski / miki151），引用时按社区 wiki 对待。
- **规模**：636 个内容页 = 620 个 `.md` + 18 个 `.html`（排除 `_layouts/` 2 个 Jekyll 模板）；md 原始 2,838,943 字节 / 57,460 行，html 253,023 字节；图片 134 png + 3 gif + 1 jpg；仓库约 29 MB（含 `.git`）。去除导航/模板后的纯文本 865,646 字符（`web_refs/w03-keeperrl-wiki/text/`）。
- **目录分布**：`Creature/` 241 页、`Dungeon/` 155、`Idea/` 66、`Missing/` 48、`Modding/` 36、`Gameplay/` 31、`Releases/` 24、`Unfinished/` 20、`FAQ/` 4、`Admin/` 4、`Community/` 2、`Discussions/` 1、根目录 4。按 `tools/inventory.py` 机械分类：可读 `ok` 522、`missing`（正文"This article has gone missing."或位于 `Missing/`）94、空壳 `stub` 8、极短 `tiny` 12（明细见 `reports/w03-keeperrl-wiki/data/inventory.tsv` 与 `READING_LOG.md`）。
- **维护状态**：活跃的社区维护站点——最新发布日志到 Alpha 36（`repo/Releases/Alpha36.md`），`Creature_Guide.md:1` 自述"rechecked in October 2026"，`Creature/Gameplay Guide` 与 `Prisoner_Guide.md` 大量引用"KeeperRL 1.0"口径（`repo/Gameplay/RTS/Quick_Start_Walkthrough.md:256` 起、`repo/Gameplay/Roguelike/Experience.md:1` 起）。但站点也带有明显历史沉渣：94 个断链存根、`Missing/` 整目录、个别页面混入 2015 年 MediaWiki XML 导出残留（如 `repo/Creature/Spell/Summon_Spirit.md` 尾部）。
- **一句话定位**：KeeperRL 官方主站之外、由玩家与作者共同维护的"规则手册 + 攻略百科 + Mod 配置参考"；KeeperRL 本身是一款**实时地牢经营 RTS + 回合制 Roguelike 突袭/冒险**的混合体（`repo/index.md`、`repo/README.md` 均以该句开篇）。

**获取与核验**：先 `git clone --depth 1`（走代理 `127.0.0.1:7892`）成功；再用 `curl` 抽抓线上站点 6 页（首页、Quick_Start_Walkthrough、Gameplay、Creatures_Guide、Technologies、Modding/ModTutorialChapter1.html），均 HTTP 200，页面标题与本地仓库重编译内容一致（记录见 `web_refs/w03-keeperrl-wiki/INDEX.md`、`site/`）。发现线上 permalink 是 `/Quick_Start_Walkthrough/` 这类带尾斜杠目录形式（frontmatter `permalink`），直链 `.html` 返回 404——如实记录，未用第三方 fandom wiki。

---

## 1. 项目定位与架构总览

**它解决的问题**：KeeperRL 是闭源商业版 + 开源代码（免费 ASCII 版）的独立游戏（`repo/index.md` 末尾"Written by Michał Brzozowski… publicly available code"）。面对 30+ Alpha 版本的机制膨胀，社区需要一个随仓库重编译、可被玩家 PR 修订的规则文档站。`repo/Admin/Contribute.md` 说明"wiki is recompiled from this repository and then deployed to this site about every 10 minutes"，即 **GitHub 仓库 = 内容源，Jekyll = 渲染器**（`repo/_config.yml: theme: jekyll-theme-midnight`；`repo/_layouts/wiki.html`、`repo/_layouts/tagpage.html`）。

**站点顶层信息架构（按目录职责）**：

| 目录 | 职责 | 代表页面 |
|---|---|---|
| `index.md`（MainPage） | 入口导航：Gameplay / Creature / Dungeon / Modding / Release History 五大区 | `repo/index.md` |
| `Gameplay/` | 玩法指南：RTS 经营、Roguelike 突袭/冒险、快速上手、团队战术、反击、种田、Banner 移动 | `Quick_Start_Walkthrough.md`、`Raiding For Beginners.md`、`Team_Strategy.md`、`Roguelike_Realtime_Strategy_Concept.md` |
| `Creature/` | 生物体系：`Bestiary/`（144 页单生物数值）、`Body/`（材质/特性/体型/种族）、`Buffs_And_Nurfs/`（buff 清单）、`Injury/`、`Role/`（领导者/战士/平民/工人/囚犯）、`Skill/`（属性 vs 二进制技能）、`Spell/`（法术学校）、`Tribe/`（部落生态） | `Creature/Creatures_Guide.md`、`Spell/Spell_Guide.md`、`Tribe/Tribe.md` |
| `Dungeon/` | 地下城经营：`Construction/`（房间/家具/结构/安装/陷阱）、`Technology/`（科技树）、`Items/`（武器/护甲/珠宝/药水/卷轴/蘑菇）、`Crafting.md`、`Forge.md`、`Luxury.md`、`Underground Features.md` | `Construction/Constructions.md`、`Technology/Technologies.md`、`Crafting.md` |
| `Modding/` | Mod 教程与配置参考：`ModTutorialChapter1–3.html`、`Modding_Old/`（`Understanding_the_file_formats…`、`Modding_Immigration.md`、`Build_Menu.txt.md`、`Modding_Technology.md` 等）、`UMG.html`、`Structs.html`、`ModBuilder.html` 等工具页 | `Modding_Old/Understanding_the_file_formats_for_KeeperRL.md` |
| `Releases/` | Alpha15–Alpha36 更新日志 + `Historical_Mythos.md` | `Releases/Alpha36.md`、`Alpha30.md`、`Alpha24.md` |
| `Idea/` / `Missing/` / `Unfinished/` | 历史玩家点子和请求（大多未采纳）、断链存根、未完成草稿 | `Idea/…`、`Unfinished/…` |
| `FAQ/`、`Admin/`、`Community/`、`Discussions/` | 常见问题、贡献说明、社区活动、Mod 作者档案、Discord 点子记录 | `FAQ/FAQ.md` |

**依赖方向与入口**：页面间通过 MediaWiki 风格链接 `[X](/keeperrl_wiki/X "wikilink")` 互相引用（如 MainPage → `Quick_Start_Walkthrough` → `Resources`/`Constructions`），分类靠 frontmatter `permalink:` 与 `Creature/`、`Dungeon/`、`Gameplay/`、`Modding/` 四个"栏目目录"。**一次典型浏览路径** `[推断]`：MainPage → Gameplay Guide → Quick Start Walkthrough（含资源/建造/人口/随从/囚犯/装备/探索/胜利全流程）→ 用 `Technologies`/`Constructions` 查表 → 遇 Mod 问题进 `Modding/Modding.md` → `ModTutorialChapter1–3.html` 学配置 DSL。

**Wiki 的独特价值（相对源码仓库）**：`[推断]` 源码告诉你怎么实现，Wiki 告诉你**设计口径与平衡意图**——例如"为什么前 4 只 Imp 免费、之后指数涨价"（`Quick_Start_Walkthrough.md:249`）、"50% 转化率是有意的不可见随机"（`Prisoner_Guide.md:50`）、"农田只刷动物不逐只宰杀是为了省 CPU 与存档体积"（`Farming.md:5`）、"木桥架在岩浆上会烧"（`Bridge.md`）。这些"设计理由"是源码里读不到的。

---

## 2. 核心模拟循环与时间调度

> Wiki 不是源码，以下均为页面/更新日志陈述的"时间与循环口径"，实现细节留待 07-keeperrl 对照。

- **双时间轴共存**：实时 RTS 模式下"俯视角随时间推进，玩家不必逐回合操作"；接管单个随从或队伍后切到回合制 Roguelike 层，"切换实时↔回合不推进游戏时钟"（`repo/Gameplay/Roguelike_Realtime_Strategy_Concept.md:9-17`；`repo/Releases/Alpha27.md:46`）。Alpha 24 把时间系统改为"显式回合与半回合（explicit turns and 'half-turns'）"以便战斗控制，并把生物速度收敛为三档：半速、正常、双倍（`repo/Releases/Alpha24.md:35-38`）。Alpha 32 起 speed/slowness 只影响移动，不影响战斗/挖掘等动作（`repo/Releases/Alpha32.md:23`）。
- **速度与暂停**：4 档速度键 `1/2/3/4`（Slow/Normal/Fast/Very Fast），`Space` 暂停（`repo/Gameplay/RTS/Shortcut_Keys.md:53-57`）；`Gameplay/RTS.md` 把"Manage your clock ticks"列为经营要诀，提醒用底部时钟与调速兼顾观察与效率。
- **游戏内时钟**：底部状态栏同时显示人口上限、当前 turn、白昼/夜晚剩余时间（`Quick_Start_Walkthrough.md` Resources 节末尾小字）；昼夜影响夜视、亡灵日光化灰（`Roguelike_Realtime_Strategy_Concept.md:25-26`）、移民概率（`Modding_Immigration.md` 的 `SunlightState DAY|NIGHT`）、狼群夜间出没等。
- **"土地/相位"与半回合**：Alpha 23 起"生物有独立的战斗经验与训练"；Alpha 24 战斗改为半回合制（`Alpha24.md:35`）；Alpha 32 阵型 AI 会让法系/治疗站后排（`Alpha32.md:17`）。单次 tick 的 CPU 预算在 Alpha 36 被硬限："limiting single gameplay ticks to 20ms"（`repo/Releases/Alpha36.md:101`）——`[推断]` 说明其主循环是"每 tick 至多跑 20ms 逻辑，其余让给渲染/输入"。
- **探索与突袭的异步性**：玩家带队去别的地图区块时，移动**零游戏时间**（`Raiding For Beginners.md:56`）；离开后自家基地处于 **Stasis**，"time-of-day moves on but that's it"，回来时再结算（`Counter-Attacks.md:18`）。无尽模式中 "adventuring missions … occur in a moment… Your dungeon will not be attacked while you are away"（`Endless_Mode.md:20`）。`[推断]` 这是一套"离屏冻结 + 瞬间切换"的伪并发方案，没有后台线程模拟别处的地图。
- **事件/延迟任务**：页面仅见"敌人波次 / 无尽波次 / 触发条件（triggers）"这类定时/条件事件（`Endless_Mode.md`、`Modding/Modding_Old/Modding_Enemies.md` 等），没有协程或 ECS 系统调度细节——源码调研应补这一块。

---

## 3. 世界生成与环境模拟

- **地图层级结构**：一块"战役地图（campaign map）"由多个 map sector（区块）组成主地图，另有单地图模式（single map：所有敌人都在同一区块内，区块比战役里的更大，不能退休上传，仅限 Keeper，`repo/Gameplay/RTS/Campaign_mode.md:1-6`）。Alpha 27 引入 **Z-levels 垂直层**：玩家可在同一列挖上/挖下，Alpha 34 起所有 Z 层对齐、上下楼梯笔直对应，主基地层缩小以与各 Z 层同尺寸（`Releases/Alpha27.md:15`、`Alpha34.md`、`Alpha34.md` "All Z-levels are aligned"）。
- **资源在地下的深度分布**：铁/石在山上 2 层与地下约 3–24 层常见；金自第 3 层起；精金约自第 14 层起出现，且出现时会"挤占"铁/石；Adoxium/Infernite 约自第 24 层起（`repo/Dungeon/Underground Features.md:18-21`）。地表树/灌木可砍，巨型蘑菇树在地下前两层很常见（`Underground Features.md:15`；`Resources.md` Wood 节）。
- **地下特征（兴趣点）**：主要特征会在地图上标出——小矮人聚落（会挖进你的地牢）、鼠人、地下吸血鬼窝、废弃地牢、走火入魔的亡灵、深层"不想被打扰者"；次要特征只在有主特征的层出现且不标记——侏儒工坊、遗忘监狱（囚犯还活着）、旧王座、地下雾（`Underground Features.md:27-45`）；还有 4x4 的**魔法池**（引水出去会变普通水、会刷 Kraken）（`Underground Features.md:43-45`）。
- **生物群系（6 种）**：草原、森林、山地、雪原、沙漠、沼泽；各有代表野生动物、敌人和可采资源（如森林木材多、沼泽能见度差且有九头蛇、雪原有雪人和爱斯基摩人、沙漠有游牧民与蛇/蝎/蜥蜴）；Alpha 30 起可选起始 biome，Alpha 36 改为默认随机（`repo/Gameplay/RTS/Campaign_mode.md:24-60`；`Releases/Alpha30.md`、`Alpha36.md`）。
- **世界生成的变化**：Alpha 28 合并 campaign/free play/endless 三个模式为"同一局可选波次"；Alpha 31 起"Moddable map generation"、Alpha 31 起 UMG 脚本（`Modding/UMG.html`：一种"生成任意随机地图的轻量脚本语言"，可作为 `.umg` 插入 Mod）；Alpha 30 允许 Mod 自定义 biome、自定义地图尺寸与敌人数量；Alpha 34 起野外生物会重生（`Alpha34.md`："Wildlife respawns"）——`Resources.md` 说"树不再生"，两者对比说明**可再生的是动物、不可再生的是木石矿**。
- **环境危害与元素**：深水需 Swimmer/Flying/桥；岩浆只能石桥（木桥会烧）；火会蔓延、生物着火损失生命并照亮周围（`Injury.md` 的 `on fire`）；毒气在陷阱释放后会向邻格扩散并"随扩散而稀释、伤害降低"（`Construction/Traps.md`）；Alpha 29 有"水体大战后变红"、可传染的瘟疫（`Releases/Alpha29.md`）。
- `[推断]` 与自研 WorldBox-like 的对应：KeeperRL 是"基于区块 + 垂直层 + 手工安全阀（魔法池/地下特征）"的点名式生成，而不是连续大陆模拟；其"距离难度曲线"（离基地越远高级工匠/强怪越多，见 `Forge.md:23-30`、`Underground Features.md`）是把"探索半径"换成"难度与收益半径"的廉价手段。

---

## 4. 实体、AI 与任务系统

**实体表示（从配置侧观察）**：每个生物是一个命名条目，字段分 bucket（`ModTutorialChapter2.html:290-335` 的 `BLUE_DRAGON` 示例）：
`viewId`（雪碧+配色变体）、`attr`（若干属性，如 `DAMAGE 45 SPELL_DAMAGE 50 DEFENSE 47`）、`body = { type FourLegged HUGE corpseIngredientType addBodyPart = { WING 2 } intrinsicAttacks = { HEAD {{{ Intrinsic { "bite_attack" } "fangs" 12 { attackType = BITE attackMsg = BITE victimEffect = {...} } }}} } drops droppedPartUpgrade deathSound }`、`permanentEffects`（如 `MAGIC_RESISTANCE 1 RANGED_VULNERABILITY 1 STEED 1 REGENERATION 1`）、`name = { name stackName firstNameGen }`、`spells = { ... }`、`hatedByEffect`、`inventory`（可含 `GoldPiece` 与 `Glyph` 词缀，带概率）、成就字段。`[推断]` 这是一个"字符串键表驱动 + 属性包"的结构，而非强类型 class 树；Mod 能新增/覆写条目（Alpha 27 起"Creatures and their inventories can be modded"，`Alpha27.md`）。

**属性与技能两层模型**：
- **属性（有数值、可被装备/法术提升）**：DAMAGE、SPELL_DAMAGE、RANGED_DAMAGE、FIRE_DAMAGE、ACID_DAMAGE、COLD_DAMAGE、DEFENSE、PARRY、SPELL_SPEED、DIGGING、MULTI_WEAPON、FURNACE、WORKSHOP、FORGE、LABORATORY、JEWELER、MORGUE（`repo/Creature/Skill/Attribute/Attribute.md:9-30`）。公式极简：Ranged/Spell Damage 决定命中与闪避；Melee Damage = 固有 + 近战训练 + 武器；Defense = 固有 + 近战训练 + 护甲（`Attribute/Attributes.md:1-35`）。Alpha 35 把"Workshop 等技能"统一成属性（`Alpha35.md:15`）。
- **二进制技能（有/无）**：Ambush、Consumption（吸收高属性尸体并按身体部位拼出人形）、Copulation、Crops、Disarm Traps、Digging（有数值，属属性但列在 Skills_Guide）、Exploring / Exploring Caves / Exploring Nocturnally、Forging、Jewellery、Laboratory、Navigational Digging、Stealth（暗杀不惊醒他人）、Swimming、Spider（织网）、Workshop（`Creature/Skill/Skills_Guide.md`、`SkillIDs.md:24-44`）。Alpha 36 起**不能 Mod 新二进制技能**（`Creature/Skill/Binary Skill.md` 末段）。
- **特性（traits）**：Flying、Slow、Fast、Light/Darkness Source、Blind、Summoned、Elf Vision、Night Vision、Animal、Brainless（不逃跑不投降）、Carry Anything、Courage、Humanoid（只有人形能用装备）、Not Breathing、Innocent、Stationary、Uncorporal、Undead（掉肢更易损、断头致盲、日晒化灰，骷髅与吸血鬼领主除外）（`Creature/Body/Trait_Guide.md:5-88`）。
- **职业/角色（role）**：Leader（杀敌部落领袖阻止其移民；己方领袖死=败）、Fighter（杀死全部 fighter+leader 才算征服）、Civilian（不用杀）、Worker（挖/砍/建）；另有 Ally/Enemies/Prisoner（`Creature/Role/Minion/Minion.md`）。

**AI 行为（Wiki 披露的片段）**：
- **战术层**：Alpha 32 每个生物可切换 'melee'/'ranged' AI；阵型 AI 把法系/治疗放后排；施法 AI 追求投射/范围法术收益最大化；Alpha 27 起 AI 在开阔地尝试结阵、治疗/弓手躲近战、AI 寻路绕开火格、夜里回室内（`Releases/Alpha32.md:16-22`、`Alpha27.md:22-28`）。
- **经济层**：工人 AI 会一次多格拾取再运回（Alpha 25）；受威胁/受伤时的撤退；Alpha 30 "Insane minions with the absorption skill are still allowed to absorb"、Alpha 32 "Prevented the leader from running after minions outside his base to abuse them"——说明**虐待（whip）与士气**驱动工作速度（`Alpha30.md`、`Alpha23.md:44` "Imp morale affects their speed. Imps can be whipped."）。
- **决策/触发层**：反派行为是**触发条件表**而非行为树——`RoomTrigger "THRONE" 0.0003`、`IMPALED_HEAD` 0.0001、`SelfVictims`、`NumConquered 2`、`StolenItems`、`FinishOff`、`Proximity`、`AggravatingMinions` 等（`ModTutorialChapter3.html:448-500` DRAGON_BASE 示例），另有 `attackBehaviour = KillLeader`、`ambushChance`、`minPopulation`、`minTeamSize`、`immigrantInterval`。`Alpha27.md` 新增 `NegateRequirement`，`Alpha30.md` 给 AI 增加 `Filter`/`AIBelowHealth` 等谓词化 Effect（`Alpha32.md:59` 把 `AITarget/AIDistance/AIBelowHealth` 重写为"通用 AI Effect + 生物谓词"）。
- **任务分配与寻路**：页面只零散提到"优先任务（Prioritize task）让 Imp 立刻放下手头活"（`Alpha24.md`）、"多任务按技能与 trait 决定而非硬编码"（`Alpha23.md:38`）、"Alpha 36 修复了 'creatures trying to pathfinding to different maps' 的 FPS 问题"（`Alpha36.md`）、"AI 会用传送门/会造桥以免被水困住"（`Alpha25.md`、`FAQ.md`）。**没有**关于任务队列/工作池/寻路算法（A*、流场）的页面；这是源码调研必须补的空缺。
- **群体与队伍（Team）**：可把随从编队，选队长并直接操控；按 `g` 切换"只控队长、其余靠 AI"或"逐个全控"；队伍指令有 Don't chase / Stop（固守）/ 无限制 / 全控；治疗者与护卫可"原地固守"。玩家直接操控的队伍给低级成员**临时战斗 XP**（`Gameplay/Roguelike/Experience.md:38`；`Team_Strategy.md`；`Shortcut_Keys.md` "Minion Control Mode"）。
- **骑乘（Steeds，Alpha 34）**：生物按体型匹配（small 骑 small，如 Imp 骑 rat/bat/raven；medium 骑 wolf/deer；large 骑 large 或 huge；huge 不能骑人），骑手列表与坐骑列表见 `Team_Strategy.md`；`Creature/Body/Body_Size.md`。

---

## 5. 宏观系统

- **国家/派系（Keeper 可选九大派系 + Adventurer）**：Evil Wizard（均衡、法系强、缺 multi-attack）、Goblins（数量与繁殖，需找 goblin matron，"chickenmancer/kaboomer"，首领本身不擅战）、Necromancers（亡灵、用尸体造兵，但无法招募/修活物，多数单位怕日晒）、Dwarves（固定 12 个矮人、不能招募/繁殖、可晋升，死光即败）、Gnomes（5 个侏儒，固定人口，靠自动机部队）、White Knight（近战+训练+骑兵，专属箭缝墙 arrow-slit walls，农民干活效率最低，开局无 Sorcery 故无书架/治疗）、Fallen Knight（起始 Iron Working，不能学魔法，有限死灵/恶魔）、Cyclops（单英雄，无其他单位）、Zombies（数量即战力，单体弱）；Endless 只有 Evil Wizard / White Knight / Fallen Knight 三系可玩，且必须会转化囚犯（`repo/Gameplay/RTS/Alternative_keeper_characters.md:13-60`）。
- **部落/NPC 政治**：地图上分布村庄、孤屋、城堡、洞穴、矿井、龙穴、神庙、废墟、黑市、Death 巢穴、Hell 等（`Creature/Tribe/Tribe.md:8-95` 全景描述）：人类村庄由 knight 守卫；城堡由 duke 或 teuton boss 领导；元素师塔、强盗/沙漠盗贼（可勒索、可伏击）、哥布林/精灵/黑暗精灵/蜥蜴人/矮人/侏儒/鼠人/吸血鬼/独角兽群/树精/树妖/恶魔巢/鼠王/巫师塔/黑市守卫；终局必须击败黑暗之神 **Adoxie**（其双脚雕像在主地图，`Tribe.md:90`）。部落关系靠**部落对齐**（EVIL / LAWFUL，`Roguelike/Tribe_Alignments.md:19-27`）与**反派分组**（campaign_villains.txt 里的 MAIN/LESSER/ALLY，`Roguelike/Villain_Types.md:18-27`）决定。国王与外交：部分部落可付赎金/贡品暂缓进攻（`Quick_Start_Walkthrough.md` "Tribes" 节；`Alpha16.md` "Ransoms"）；对盟友偷窃会变敌对（`Alpha35.md:16`）。
- **经济**：9 类资源（金、木、石、铁、精金、adoxite、infernite、尸体、天使/恶魔虔诚）；全部有限且可见；金是人口上限与特殊招募的"硬通货"（囤金会引强盗，`Resources.md` Gold 节）；制作站最多 8 人协作；Luxury 同时是"工位效率"和"老兵宿舍要求"（见 §6 与 E08）。Alpha 22 把除 mana 外所有资源数值"缩水 5 倍"（`Alpha22.md`）；Alpha 26 起 mana 改为"地牢等级"（征服部落/守波获得经验，`Alpha26.md:18`、`Alpha23.md:19-20`）。
- **人口与士气**：人口上限=10 + 雕像/王座/农场等加成；移民按 14 项条件加权（`Immigration_Requirements.md:9-23`）；士气影响工作速度与训练效率，宿舍 Luxury 影响 XP 折算与老兵战力；Alpha 26 起士气"重要性下降"但高士气仍有收益（`Quick_Start_Walkthrough.md:329`）。**繁殖**：Alpha 21 起移民系统统一了"移民/招募/繁殖/imp 召唤"（`Alpha21.md:4`），自然繁殖者仅 succubus 与 goblin matron（`Body/Breeder.md`），怀孕者可生 goblin/orc/orc shaman/harpy/ogre/werewolf 或（研究 Humanoid/Beast Mutation 后）传奇人形/兽类（`Skills_Guide.md` Population 条）。
- **战斗宏观**：派系大规模战斗有阵型与前后排；Alpha 35 重新平衡"开阔地利于军团"（`Alpha35.md:3-5`）；Alpha 35 降"破防所需最小伤害/防御比"；Alpha 35 起"偷盟友物品会敌对"、"敌人可能在你抵达其领地后伏击"；亡灵白天不能出征（`Alpha25.md`："Villains won't launch attacks with undead minions during the day"）。**反击/远征**：敌方来袭时你可不理它直接突袭其空城；敌方会 5–10% 概率在落点伏击（`Counter-Attacks.md:22-24`）。
- **健康/伤病**：失肢与状态表（断头/断臂/断腿/单翼各有属性惩罚，`Injury.md:1-40`）；毒/流血/着火/冻结；尸体会降士气（Alpha 27 起改"corpses decrease morale instead of emitting poison gas"）；"太阳灼烧"每 tick 10% 概率让亡灵化灰（`Modding_Effects.md`）。
- **宏观—微观耦合点**：`[推断]` KeeperRL 的宏观层几乎全部通过"**移民概率 + 触发条件概率 + 库存/家具计数**"与微观实体耦合——没有单独的"国家 AI 求解器"；人口上限、资源、科技、家具数量同时驱动移民、触发、生产与战力折算。

---

## 6. 关键数据模型与数据结构

> Wiki 暴露的是**配置数据模型**而非内存数据结构。以下字段名均为页面原文。

- **生物条目（creatures.txt）**：见 §4；`body` 子结构含 `type`（如 FourLegged）、`addBodyPart = { WING 2 }`、`intrinsicAttacks = { HEAD {{{ Intrinsic { "bite_attack" } "fangs" 12 { attackType BITE attackMsg BITE victimEffect = {0.3 Lasting INSANITY} } }}} }`、`drops = { {"BlackDragonScales"} 1 }`、`droppedPartUpgrade = Permanent TELEPATHY`（`ModTutorialChapter2.html:290-335`）。`[推断]` 三层花括号 `{{{...}}}` 对应"随机攻击池 × 权重 × 效果块"的嵌套列表结构。
- **身体材质表**（16 种）：FLESH / UNDEAD_FLESH / SPIRIT / FIRE / WATER / BONE / ROCK / CLAY / WOOD / IRON / LAVA / ADAMANITE / GOLD / ICE / INFERNITE / ADOXIUM——每种都定义"有无脑、是否亡灵、怕不怕阳光、免疫哪些病症、怕不怕火/酸/冷、能否被捆绑缠绕"等布尔标签（`Creature/Body/Body.md:9-26`）；掉落资源随材质（打铁魔像掉铁）。Alpha 35 起材质可 Mod。
- **体型**：small / medium / large / huge——决定骑乘匹配、命中部位概率、尸体/碎裂物体积（`Body/Body_Size.md:3-5`）。
- **持久效果（LastingEffects）**：约 60+ 个命名效果，分"普通 buff/nurf"（damage、defense、regeneration、bleeding、spell damage、fire damage、king's charge、ambushing、swimming、trap disarming、absorption、copulation、farming、spider web weaving、exploring×3、bridge building、distillation、hate×6、resistance×6、vulnerability×6、immunity×6）与"特殊"（slowed、sleep、wakefulness、panic、rage、speed、hallucination、blind、invisible、poisoned、entangled、tied up、stunned、flying、collapsed、insanity、peacefulness、light/darkness source、pregnant、elf vision、night vision、warning、telepathy、sunlight vulnerability、satiated、rested、summoned、fast/slow crafting、fast/slow training）（`Creature/Buffs_And_Nurfs/LastingEffects.md:20-110`）。戒指/护符/蘑菇/药水都可由"任意持久效果"生成（多数只能在许愿法术下出现）（同页 5-12）。
- **战斗伤害公式（页面口径）**：各伤害类型有 `× 30%` 抗性/易伤（`Features.md:94-106`）；毒/火/银/眩晕/阳光数值见附录 G；蛛网陷阱"力量 5→50 → 缠绕 27→5 tick"是一张显式查表（`Dungeon/Construction/Traps.md:44-45`）。
- **`FurnitureType` 枚举**（约 110 项）与 **`ItemType` 枚举**（56 项）、**`ItemVariant`/EffectTypes 枚举**（25 项）见附录 B；这些枚举同时是 `build_menu.txt`、`immigration.txt`、`workshops_menu.txt` 的公共词表——`[推断]` 源码里应有一张"字符串→枚举"的映射表，Mod 写错即"不崩但无效"（Alpha 31："won't crash if a building id is misspelled"）。
- **精炼样例（保持原文，来自 `Modding/Modding_Old/Modding_Immigration.md:53-66`）**：

```
{ 0.1 AttractionInfo 1 {FurnitureType FORGE FurnitureType WORKSHOP FurnitureType JEWELLER} }
{ 0.0 MinTurnRequirement 500 }
{ 1.0 CostInfo GOLD 20 }
{ 0.0 SunlightState NIGHT }
{ 0.0 FurnitureType BEAST_CAGE }
{ 0.0 TechId "humanoid mutation" }
{ 0.0 Pregnancy }
{ 0.0 RecruitmentInfo {ORC_VILLAGE} 3 FIGHTER }
{ 0.05 { ExtraTraining ARCHERY 2 } }
{ 0.03 { AttrBonus DAMAGE 7 LastingEffect INSANITY } }
{ 0.1 { OneOfTraits { LastingEffect FAST_CRAFTING LastingEffect SLOW_CRAFTING } } }
```

  `[推断]` 其结构是"`概率` 或 `权重` + `谓语/效果令牌` + 参数"，其中 `requirements` 是"加权求和的门槛"（权重 0.1 的 AttractionInfo 是加分项，0.0 的 MinTurnRequirement 是硬门槛），`specialTraits` 是"独立掷骰的特质"（概率 + `{ 种类 参数 }`）。
- **AI 谓词与 Effect 链（Alpha 30–36 演进）**：`Filter`、`ChainUntilFail`、`ChooseRandom`、`FirstSuccessful`、`SpecialAttr`、`SetCreatureName`、`SetViewId`、`Unlock`、`AddSpellSchool`、`IncreaseMaxLevel`、`GrantAbility`、`TriggerTrap` 等（见附录 B）；Alpha 35 起数字位允许算术表达式、Alpha 31 起支持宏（`Alpha35.md:54`、`Alpha31.md:31`）。

---

## 7. 架构范式与解耦机制

> 从 Wiki 可观察到的"范式"集中在**数据驱动**；源代码级架构（OOP/ECS/事件总线占比）本 Wiki 不覆盖，须由 07-keeperrl 给出。

- **数据驱动占比**：几乎所有内容——生物、物品、建筑、科技、法术、部落、移民、事件、地图生成（UMG）——都是可改写的文本表（`Modding/Modding.md`："modding support … accessed just by changing text files"）。初始 26 个 Alpha 版本之前并非如此：Alpha 23 才把"技能/任务从硬编码改为数据驱动"（`Alpha23.md:38`），Alpha 26 才有"Basic modding support"（`Alpha26.md:17`），Alpha 27 起可 Mod 生物及库存、Alpha 28 起全部家具/陷阱可 Mod、Alpha 30 起可自定义建筑/资源/粒子/生物群系、Alpha 31 起可 Mod 地图生成与宏、Alpha 32 起 Effect 支持谓词与 SpecialAttr、Alpha 33 起气体与晋升系统可 Mod、Alpha 35 起属性/Buff/材质可 Mod。**演化本身是一条"逐步把硬编码搬到表里"的路线**。
- **继承/覆写机制**：`"Child" inherit "Parent" { ... }`（Keeper/Adventurer 条目）与 `NAME inherit BASE append { ... }`（反派组）；多 Mod 同时加载（`Alpha30.md:90`）；"原版元素可修改或追加"（`Alpha30.md:99`）；Mod 可 `append` 到既有工坊列表（`Alpha31.md:33`）。`[推断]` 实现上应是"按名注册 + 加载期合并"，具体合并策略（浅/深、冲突顺序）Wiki 未讲。
- **"系统爆炸"的规避**：KeeperRL 的答案是把"新能力"写成 Effect 组合而不是新系统：武器/护甲升级是 `Glyph`（`Alpha27.md:16`）；附魔/模仿是 Spell；附身/变形（polymorph）是 Effect（`Alpha32.md:19`）；AI 目标是 Effect + 谓词；建筑交互（入口/每 tick/使用/移出物品）都有自定义 Effect 钩子（`Alpha30.md:106-112`）。**钩子点清单**（Alpha 30）：`itemsRemovedEffect`（Furniture）、楼梯自定义 Effect（可加 Filter 当门禁）、`onChat` Effect、`onDeath` Effect、家具 entry/tick/usage Effect（`Alpha31.md`、`Alpha30.md`）。
- **解耦范式**：`[推断]` 内容层（txt 表）与引擎层（C++ 解释器）分离；内容层内部靠"名称引用"互相解耦（生物表引用 `SkillID`/`LastingEffect`/`ItemType` 名称，部落表引用 `creatureId` 名称）；UI 帮助系统也可 Mod（`Alpha34.md`："New moddable help system with images and links"）——说明连"帮助文本"也被数据化。
- **对自研引擎的结论**：见 Agent Note `notes/implemented/architecture/2026-12-17-keeperrl-data-driven-dsl-adoption.md`（四件套：命名条目表 + 继承覆盖 + Effect 链 + 谓词过滤器）。

---

## 8. 性能优化、并发与 GPU

> Wiki 不是性能文档；本章只摘录更新日志与页面里零星披露的工程事实，且多为 `[自述]`。

- **Tick 预算**：Alpha 36 "made the game run more smoothly at given FPS by limiting single gameplay ticks to 20ms"（`Releases/Alpha36.md:101`）；同版 "General optimizations in various gameplay processing code"、"Optimized handling of large item stacks"、"Multiple FPS optimizations in AI code"、"Fixed an FPS issue caused by an NPC holding a potion of amok"、"Fixed an FPS issue caused by creatures trying to pathfinding to different maps"、"Optimized the 'show all messages' window"（`Alpha36.md` Fixes 节）。
- **历史优化**：Alpha 19 从 SFML 切到 SDL2+OpenGL+OpenAL，并"Decreased RAM usage by about 50% by reusing objects for identical map tiles"、渲染逻辑优化让早期帧率提升约 50%（`Releases/Alpha19.md:16-21`）；Alpha 22 "Saving and loading times, as well as save files sizes, decreased 2-3 times"；Alpha 24 "Decreased the 'unavailable zone' width on the map border to reduce memory usage"；Alpha 28 "Multiple optimizations for larger dungeons"；Alpha 31 "Game executable size on Steam reduced from 700mb to 140mb"；Alpha 29 "Gameplay loop optimizations"。
- **"为性能/存档体积牺牲真实感"的显式设计**：农田只刷动物而不逐只宰杀——"to save processor time and file size"（`Farming.md:5`）；Alpha 36 物品堆超过 2^16 会显示回绕但不再崩溃（`Alpha36.md`）；`FAQ.md` 第一条解释"存档越玩越大"是因为实体与掉落物单调增长——`[推断]` 说明存档是"全量实体快照"式而非事件溯源的压缩式。
- **并发/线程/GPU**：页面完全未提及多线程任务并行、SIMD、GPU 计算或渲染管线细节——**不适用/未涉及**，需由 07-keeperrl 源码调研补足。可间接推断的只有：离屏地图在远征期间完全冻结（Stasis），所以不需要并发模拟多张地图（`Counter-Attacks.md:18`）。
- **LOD/聚合**：`[推断]` KeeperRL 不做 LOD——所有生物都是逐个体模拟；只有"动物不实际被吃""远征时基地冻结"这类"省掉模拟"的折中。

---

## 9. 存档、序列化、数据驱动与 Mod

- **Mod 加载与格式**：Mod 放在游戏目录 `mods/` 下（`Alpha30.md:97`），每个 Mod 是一组与 vanilla 同格式的 `game_config` 文本文件（`details.txt`、`keeper_creatures.txt`、`creatures.txt`、`campaign_villains.txt`、`enemies.txt`、`immigration.txt`、`buffs.txt`、`build_menu.txt` 等，见 `ModBuilder.html` 的文件清单）；Alpha 28 起内置"Mod 菜单"可在线下载，Alpha 29 起 Mod 与退休地牢可在 Steam Workshop 分享；Alpha 30 起多 Mod 并用；Alpha 34 起新帮助系统可 Mod；Alpha 35 起属性/Buff/材质可 Mod。
- **Mod 教程三章**（`ModTutorialChapter1–3.html`）：①加"红龙冒险者"（只写 `keeper_creatures.txt` 与 `details.txt`，展示 20+ 个 Keeper 字段：`baseName, creatureId, tribeAlignment, description, villainGroups, immigrantGroups, technology, zLevelGroups, initialTech, buildingGroups, workshopGroups, minionTraits, maxPopulation, startingBase, prisoners, requireQuartersForExp`）；②加"蓝龙"新生物并改写黑龙头去掉 `BLIND`（展示完整 `creatures.txt` 字段）；③做"龙战役"（改 `campaign_villains.txt` 的 `DRAGON_COTTAGES inherit COTTAGES append` 与 `DRAGON_CAMPAIGN` 表，写 `enemies.txt` 的 `DRAGON_BASE` settlement+config+behaviour+immigrants）。三章是**从"只组合 vanilla 零件"到"新生物"到"新反派/新战役"的渐进式教学**，每个教程网页自带一个"Mod 文件编辑器"可在线改并下载 `.zip`。
- **旧版配置参考**（`Modding_Old/`）：`Understanding_the_file_formats_for_KeeperRL.md`（technology/workshops_menu/player_creatures 格式）、`Modding_Immigration.md`（最完整的移民配置样例，含 imps/dark_keeper/white_keeper/tutorial 四组 40+ 条目）、`Build_Menu.txt.md`（约 20 KB 的 build_menu 原表）、`Player_Creatures.txt.md`（KEEPER_MAGE / KEEPER_KNIGHT / KEEPER_KNIGHT_WHITE 的预算与字段）、`Modding_Enemies.md`、`Modding_Traits.md`、`Modding_Views.md`、`Fixed_Spawn_Locations.md`、`Build_Requirements.md`、`Modding_Technology.md`。这些页面夹带明显过时字段（如 `intialTech` 拼写错、`tribeAlignment` 等）——是"旧版格式"，新教程（1.0）的字段应优先。
- **数据驱动规则的演进（语法）**：Alpha 31 起"所有 Vec2 值必须用 `{}` 包裹"、"单元素范围可只写数字"、"Chain 头可省"、"Simple 头可省"（`Alpha31.md`）；Alpha 35 起数字位可写算术表达式；Alpha 35 起法术冷却要写区间；Alpha 36 起"所有 build menu 项必须在组里"。`[推断]` 这些是解析器在"宽容－收紧"之间摆动的痕迹，自研引擎若要做 Mod 兼容必须版本化语法。
- **存档**：无 Wiki 专题；`FAQ.md` 解释存档变大原因（实体数量单调增长）；Alpha 22 存档时间/体积减 2–3 倍；Alpha 30/34/36 各修多处"retirement crash"（退休地牢崩溃）。**退休地牢**：通关后上传为静态地牢，加载时带"需要哪些 Mod"信息（`Alpha28.md`）；退休后仍会执行未完成订单并继续自动接收移民（`FAQ/Inter-campaign Interactions.md`）。Online 存档与"bones 文件"（被征服的老基地被复用为其他派系基地）见 `FAQ/Inter-campaign Interactions.md` 第 2 节。
- **确定性**：`[推断]` 游戏是单机、可存档/读档、有回合制层；Wiki 未讨论确定性种子/回放；Alpha 21 曾修"duplicate item ids due to a bug in RNG seeding"（`Alpha21.md`）——说明有 RNG 播种概念，但没有回放/联机同步文档。

---

## 10. 表现层与交互/网络

- **渲染与视角**：俯视 2D 瓦片（tile-based），RTS 与 RL 两种模式用同一套图；Alpha 17 起两档缩放 1x/2x；Alpha 27 起把黑暗/夜晚直接渲染到精灵上；Alpha 32 精灵按移动方向水平翻转、按"3D 感"重排渲染顺序（`Alpha32.md`）；Alpha 35 起手持武器随生物精灵一起渲染；ASCII 模式下火把画在其他符号之上。**性能相关**：Alpha 36 修复"重载全部图形按 F8"（Alpha 30 加入）、Mod 加 sprite 后可关闭。Sprite 缺失时渲染随机 sprite 而不是崩溃（`Alpha30.md`）；
- **UI 体系**：左上 4 个菜单页签（Construction/Minions/Research/Help），小地图下方 2 个按钮（Campaign Map / Find keeper）；底部资源条 9 格 + 人口上限/回合/昼夜；随从页（列表→个人→管理屏，可 banish/rename/指派/装备/锁定/控制，"unrealized experience" 提示）；队伍页（New team、队长、Control、`g` 切换控制模式）；订单条（Claim/Fetch/Fetch- persistently/Prioritize/Remove Construction/Forbid Zone）；Guards（3 组守夜区）、Leisure、Quarters、Forbidden 区；`Alpha32.md` 起 Guard 活动默认关闭、分成 3 组；`Alpha36.md` 把随从页操作移到顶部、增加"keeper 危险"阻塞式警告、地图选择改为矩形等。快捷键两套全表（Keeper Mode / Minion Control Mode）见 `Shortcut_Keys.md`。
- **控制模式细节**：控制单个生物后可用方向键/小键盘移动，`f` 远程攻击、`ALT+方向` 射箭、`CTRL+方向` 延伸攻击菜单、`h` 隐藏（Ambush）、`a` 吸收、`c` 对话、`t` 地图区块旅行、`u` 退出、`s` 切换随从、`g` 切换控制模式、`m` 消息历史；全控模式（Full control）逐人下令、`w` 等待（`Shortcut_Keys.md`、`Team_Strategy.md`）。
- **Mod 工具页**：`ModBuilder.html`/`ModTutorialChapter1–3.html` 是"网页 Mod 编辑器"（填 Mod 名→编辑多文件→下载 zip）；`Structs.html` 声称可连 GitHub 抽取 C++ struct 并转成文本视图（静态 HTML 只有骨架）；`VanillaConfigs.html` 动态列 vanilla 配置文件；`GithubModDownloader.html` 列 GitHub 上的公开 Mod；`Community/ModderProfileGenerator.html` 是 Mod 作者档案生成器。这些页依赖 JS/API，静态抓取拿不到数据（见 INDEX §4）。
- **网络/多人**：`[推断]` 非实时多人——只有异步的"退休地牢上传/下载 / Steam Workshop 分享 / 在线高分榜 / 在线排行榜不随启动下载（Alpha 28）"；长期无联机同步/预测回滚机制。**不适用**：确定性 lockstep 等。

---

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（高价值、低代价）
| 机制 | 为什么 | 落地要点 | 来源锚点 |
|---|---|---|---|
| **数据驱动 DSL（表 + 继承 + append）** | 一个人能长期维护上百种生物/科技/事件，且社区能 Mod | 命名条目表、`inherit` 覆盖、`append` 合并、解析期宽容；见 Agent Note | `Modding_Old/Understanding_the_file_formats…md:5-12`；`ModTutorialChapter1/3.html` |
| **事件驱动的触发条件表（triggers）** | 让国家 AI 的"何时宣战/收手/派谁"变成可调数据而非行为树 | 条件枚举：RoomTrigger(THRONE/IMPALED_HEAD)×概率、NumConquered、StolenItems、FinishOff、Proximity、AggravatingMinions、attackBehaviour=KillLeader | `ModTutorialChapter3.html:448-500`；`Tribe.md` |
| **俘虏—转化—逃逸闭环** | 把"打赢"和"杀光"解耦，增加收编/奴役/赎金中间态 | downed→300tick 窗口→囚室配额→50% 转化→逃逸=囚犯vs战士比 | `Quick_Start_Walkthrough.md:390-404`；`Prisoner_Guide.md:19-50`；见 Agent Note |
| **多条件加权移民模型** | 人口流入/人才结构是"文明状态"的函数，天然把经济、建筑、科技、时间串在一起 | requirements 列表：AttractionInfo 权重、MinTurnRequirement、CostInfo、SunlightState、TechId、Pregnancy…；specialTraits 概率掷骰 | `Modding_Immigration.md:53-120`；`Immigration_Requirements.md:9-23` |
| **带冷却区间的法术（spell speed 属性换算）** | 冷却 `{base min}` + 速度属性 → 堆法速平滑收益；法术"替代"而非"叠加"避免技能栏爆炸 | 每个解锁等级用 `supplants` 关系替代旧版；冷却=lerp(min,base,speed) | `Spell_Guide.md:14-20,30-330`；`Alpha35.md:53` |
| **统一 Effect 链** | 法术、陷阱、附身、词缀、物品词条、建筑交互共用一套动词 → 系统数不爆炸 | `Lasting/Permanent/Fire/Poison/Summon/Filter/ChooseRandom/…` 枚举 + 概率 + 时长 | `Modding_Effect_Types.md`；`Modding_Effects.md`；`Alpha30.md:99-112` |

### Should（值得做、需要设计）
| 机制 | 为什么 | 落地要点 | 来源锚点 |
|---|---|---|---|
| **Luxury 标量双用途** | 一个标量同时接"工位效率（至多 2x）"与"老兵宿舍门槛（10–15 级）"，把美学与数值绑在一起 | 地板/墙/家具/喷泉/烛台贡献 Luxury；宿舍区域 Luxury 阈值；"unrealized experience"提示 | `Luxury.md:20-22`；`Experience.md:46-54` |
| **三层经验上限 + 三档训练设施** | 简单长线成长：木/铁/精金三级上限 + 训练上限 × 环境修正 | 每生物三类上限(melee/spell/archery)；设施提供训练档位；光照/士气/Luxury 修正；轮转训练去重 | `Training_Room.md`；`Library.md`；`Spell_Guide.md:18-19` |
| **Luxury 门槛 + 临时带练 XP** | 让"老带新"与"老兵要待遇"并存 | 受控队伍临时 XP（脱队即失）；XP 按"应有宿舍的潜力输出"折算；每杀 ≥0.02 XP | `Experience.md:36-54` |
| **有限资源 + 熔炉回收 50% + 金→资源科技** | 抑制囤积、给金一个万能中间物角色 | 资源三通道；回收比例；Alchemy→Alchemical Conversion 门槛 | `Resources.md:9-12`；`Advances/Alchemical_Conversion.md` |
| **工艺技能门槛 + 距离难度曲线** | 让探索、俘虏、制作三条线相扣 | 精金 50 / 异金属 80；敌怪技能随离基地距离缩放；盟友铁匠/俘获 | `Forge.md:23-30`；`Prisoner_Guide.md:40,50` |
| **Z-level 垂直层 + 区块地图 + 距离难度** | 比单张噪声地图更有"探索梯度" | 深度→资源带（3/14/24 层）；主特征标记 / 次特征隐藏；区块间移动零耗时、远征时基地 Stasis | `Underground Features.md:18-45`；`Counter-Attacks.md:18` |
| **回合制接管层** | 实时经营 + 附身单角色，切换不推进时钟，共用对象数据 | 切层冻结时钟；接管层走回合/半回合；离屏冻结 | `Roguelike_Realtime_Strategy_Concept.md:9-17`；`Alpha27.md:46` |
| **阵营/声望对齐（EVIL/LAWFUL + MAIN/LESSER/ALLY）** | 简单的 2×3 表就能生成"谁打我/谁帮我/谁可招"的格局 | 玩家派系对齐 + 反派分组表 + 可勒索/偷窃变敌对的开关 | `Tribe_Alignments.md:19-27`；`Villain_Types.md:18-27`；`Alpha35.md:16` |

### Nice（锦上添花）
- **Slayer 称号**（杀部落领袖得 +1 全属性称号，同类称号每人只生效一次，`Raiding For Beginners.md:42`）。
- **Luxury 疲劳/战俘劳工**（囚犯可挖矿、做匠、不占宿舍 Luxury、不需训练，`Prisoner_Guide.md:40`）。
- **农田只刷不宰的抽象化**（省 CPU/存档；`Farming.md:5`）。
- **制成品不可再打升级部件（先做部件后组装）**（`Crafting.md:44-52`）。
- **Slayer/退休地牢/Bones 文件**（异步 UGC：被征服的基地复用为新派系基地；`Inter-campaign Interactions.md`）。
- **" preventable 的不可避免伏击"**：5–10% 落点伏击、无法降低（`Counter-Attacks.md:22-24`）。
- **Chickenmancy 学派**（纯娱乐但可用：变鸡无敌 + 召唤鸡挡箭 + 计入 flanking；`Spells.md` Chickenmancy 节）——说明数据驱动的上限是可以容纳"荒诞但合理的技能线"。

### 数值参考（可直接用作 WorldBox-like 的初始参数基准）
- 初始人口 10；金雕 +1/50 金；石雕 +1 上限 +4/250 石；王座 +10/800 金；前 4 Imp 免费后指数。
- 抗性/易伤 ±30%；日光 10% 每 tick；蛛网表；Luxury 工位 2x 上限；经验 0.02 保底。
- 初始随从 4 Imp；初始资源见 Resources；无（详见附录 A/G）。

---

## 12. 避坑、失败教训与未竟之处

1. **Wiki 自身的数据腐坏是反面教材**：新旧口径并存（王座 500 vs 800 金；Bridge 5 vs 20 木；`Adoxite` vs `Adoxium`；`intialTech` 拼写）；`Minions.md` 自标"stats are out of date"；`Creatures_Guide.md` 是 2018 年代码抽取。**教训**：自研引擎的规则文档必须能标注"适用版本/生成时间"，数值表应尽量从数据文件自动生成，而不是手抄。
2. **94 个 missing 存根 + 48 个 `Missing/` 残页 + 32 个 Idea missing**：说明社区 wiki 的"链接比内容长得快"。自研引擎若做 wiki，应有"红链检测/自动 stub 标注"。
3. **Mod 语法反复收紧**（Vec2 必须 `{}`、单元素范围可省、build menu 必须在组、技能越界不崩、building id 拼错不崩）：解析器的宽容与严格必须**版本化 + 报错可读**，否则老 Mod 一夜全坏。
4. **"不可见 `creatureId` 决定转化"**：对玩家不透明；虽是刻意设计，但在自研引擎里若沿用，必须保证读档一致（种子入档），否则读档刷转化。
5. **不要照抄的部分**：
   - 不要把"所有数值硬编码 + 之后逐模块重构数据化"当作起步方案（Alpha 23 之前 20 多个版本的白工）。
   - 不要在权威文档里留着 "This article has gone missing" 还保留导航链接。
   - 不要把"3 档速度 + 半回合"这种历史包袱直接搬来；WorldBox-like 的实时主循环更适合连续/离散 tick 统一，而不是叠一个半回合层。
   - 不要把"农田只刷不宰"当成必须；它是 KeeperRL 的工程折中，有真实食物经济时反而需要让动物被消耗。
6. **未竟/半成品**：`Unfinished/` 20 页（Basic_Spells、Body_Parts、Books、Deception、Fire、Immigration、Panic、Poison、Poison_Gas、Prisoner_Head、Rings、Scrolls、Short_Bow、Sword、Tasks、Word_Of_Power、Workshop 等）是旧草稿；`Idea/` 大量玩家请求（如 Map_Editor_Ideas、Requests_for_new_biomes 的 Jungle/Ocean/冰原/巨大城市）多数未实现（`FAQ.md` 承认"Most of them are not"）；`Creature/Characteristics.md`、`Tribe/TribeAlignments.md`、`Creature/Role/Role.md`、`Gameplay/Roguelike/How_To_Win_As_An_Adventurer!!!.md` 等均为 turn 后消失的页面。
7. **文档自相矛盾处**（应视为不可直接照抄）：`Resources.md`"树不再生" vs `Alpha34.md`"野生动物重生"（不矛盾，但容易被误读）；`Gold.md`"王座 500 金·万恶等级 10" vs `Throne.md`"800 金·需征服一个主要反派"；`Structures_And_Installations.md`"Bridge 20 木" vs `Bridge.md`"5 木或石"；`Quick_Start_Walkthrough.md`"Imps 用魔力召唤"旧句 vs 新页"金价指数"（`Imp.md`）——均为版本差。

---

## 13. 关键"源码/页面"导读路径

> 本目标无源码；以下为**高价值页面精读路径**（行号按 `repo/` 原始文件）。括号内为"看点"。

1. `repo/index.md:1-120` — MainPage 导航；五大栏目 + 版本历史一览。
2. `repo/Gameplay/RTS/Quick_Start_Walkthrough.md:1-120` — 开局、胜利条件（征服所有 Major Villains）、初始资源/随从、界面页签；`:200-330` 建造/存储/图书馆/地块/人口上限；`:380-440` 囚犯与捕获；`:440-560` 装备/训练/入侵者/探索/胜利。
3. `repo/Gameplay/Roguelike_Realtime_Strategy_Concept.md:9-60` — 双模式定义与 Permadeath。
4. `repo/Gameplay/Raiding For Beginners.md:1-160` — 早期单人突袭流程、Slayer 称号、地图移动零耗时、监狱建造。
5. `repo/Gameplay/Team_Strategy.md:1-160` — 队伍构成、角色分工（Night Scout/Aerial Scout/Trap Disarmer/Healer/Shaman/Spy/Rider/Steed）、4 种控制模式、陷阱对照表。
6. `repo/Gameplay/Counter-Attacks.md:1-30` — 反击、Stasis、5–10% 伏击。
7. `repo/Gameplay/Roguelike/Experience.md:1-70` — 训练效率、XP 公式口径、宿舍 Luxury 分级。
8. `repo/Prisoner_Guide.md:1-60` — 监狱铁耗、暴动、转化 50%、不可见 creatureId、好/坏转化对象表。
9. `repo/Creature/Bestiary/Bestiary.md` — 全生物名清单；`Creature/Creatures_Guide.md:1-200` — 生物一句话描述（附 `Creature/Creature.md` 种族概述）。
10. `repo/Creature/Tribe/Tribe.md:8-100` — 全地图定居点/部落/终局 Adoxie 生态。
11. `repo/Creature/Spell/Spell_Guide.md:1-330` — 七大学派全部法术、冷却与等级表。
12. `repo/Creature/Skill/Skills_Guide.md`、`Creature/Skill/Attribute/Attribute.md:9-30`、`Creature/Body/Body.md:9-26`、`Creature/Body/Trait_Guide.md:5-88` — 属性/技能/材质/特性。
13. `repo/Dungeon/Technology/Technologies.md:9-40` + `Technology/Technology.md:15-100` — 完整科技树；`Dungeon/Construction/Constructions.md` — 全部可建造项的分类描述。
14. `repo/Dungeon/Forge.md:1-35`、`Dungeon/Jeweler.md`、`Dungeon/Crafting.md:1-55`、`Dungeon/Luxury.md:1-25` — 制作/工位/岩浆工位/技能门槛/队列/Luxury。
15. `repo/Dungeon/Underground Features.md:1-50` — Z 层资源深度与地下兴趣点。
16. `repo/Dungeon/Construction/Traps.md:1-60` + `repo/Modding/Modding_Old/Modding_Effects.md` — 陷阱、状态、伤害公式。
17. `repo/Modding/Modding_Old/Understanding_the_file_formats_for_KeeperRL.md:1-190` — 配置格式总览；`repo/Modding/Modding_Old/Modding_Immigration.md:1-130` — 移民配置全样例。
18. `repo/Modding/ModTutorialChapter1.html:120-200`、`Chapter2.html:160-340`、`Chapter3.html:120-500` — Mod 三章（keeper_creatures / creatures / campaign_villains+enemies）。
19. `repo/Releases/Alpha36.md`、`Alpha35.md`、`Alpha34.md`、`Alpha33.md`、`Alpha32.md`、`Alpha31.md`、`Alpha30.md`、`Alpha27.md`、`Alpha26.md`、`Alpha24.md`、`Alpha23.md`、`Alpha21.md` — 现代机制的主要来源；`Alpha15–20.md` 为更早历史。
20. `repo/FAQ/FAQ.md`、`FAQ/Inter-campaign Interactions.md`、`Gameplay/Farming.md`、`Gameplay/RTS/Endless_Mode.md` — 设计口径与边缘规则。

---

## 14. 局限与未验证项

1. **不是源码**：主语是社区 Wiki。一切"底层实现、数据结构、并发、寻路、AI 调度、渲染管线、序列化格式"的细节在 Wiki 中缺失或仅转述（如 `Counter-Attacks.md:24` 的 "Based on a quick code-check"、`Spell_Guide.md` 的 "per code"），本报告标注为自述、未独立验证。这些应由 07-keeperrl 源码调研补齐并交叉核对。
2. **版本口径混杂**：站点同时存在 Alpha 15–36 的历史页与"KeeperRL 1.0"口径的新页（`Forge.md:19,23`、`Luxury.md:20`、`Crafting.md:26`、`Experience.md:46` 提到 1.0），部分价格/拼写/规则不一致（见 §12.7），无法只凭 Wiki 裁决当前版本。
3. **数值时效**：Bestiary 与 `Creatures_Guide` 的数值源为 2018 年代码快照（`Creatures_Guide.md:9`），`Minions.md` 自标过时；只可作结构参考。
4. **未覆盖的页面**：94 missing + 20 stub/tiny 无内容可读；`Idea/` 66 页中 32 个 missing、其余为未采纳玩家点子；`Modding/VanillaConfigs.html`、`Structs.html`、`ModBuilder.html` 等 JS 动态页静态抓取只有骨架（已在 INDEX 记录）。
5. **外部来源**：未使用 keeperrl.fandom.com 等第三方 Wiki（未验证其存在与质量）；线上仅抽样 6 页，其余 630 页以本地仓库为准（仓库 HEAD 与 2026-10-13 部署一致，但站点可能随后更新）。
6. **行号漂移**：全部 `path:line` 锚点基于 HEAD `5babcdc`；后续提交会漂移，需按关键词/标题重定位。
7. **未验证的设计判断**：本报告与 ESSENCE/APPENDIX 中标注 `[推断]` 的条目（如"加载期按名注册+合并""半回合实现""tick 20ms 预算"等）是跨页归纳，未读源码，需在 07-keeperrl 中逐条验证。
8. **证据分层**：页面事实分三类——作者/开发者自述（Releases、README）、玩家攻略（多数 Gameplay 页，如 `Team_Strategy.md`、`Raiding For Beginners.md` 的作者建议）、结构化配置参考（Modding_Old）；阅读时已尽量以 Releases 与配置样例为准，但玩家攻略中含有的经验判断（如"战士 Bear 变身在冷却好时会立刻变身导致效率低下"）属 `[自述]` 级别，不宜当硬规则。
