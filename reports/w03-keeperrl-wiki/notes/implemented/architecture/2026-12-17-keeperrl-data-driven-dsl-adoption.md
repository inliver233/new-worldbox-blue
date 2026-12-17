# Agent Note: 移植 KeeperRL"数据驱动+效果链"配置范式到 WorldBox-like 引擎的决策

Status: implemented

## Problem

自研《WorldBox》式世界模拟游戏需要一套"开发者可改、Mod 可加"的规则描述层：生物属性、法术、移民条件、部落触发、建筑配方、特效都要求在不改 C++/引擎代码的前提下增删改。KeeperRL 的 Wiki 资料（`web_refs/w03-keeperrl-wiki/repo/Modding/` 与 `Modding/Modding_Old/`）完整暴露了它 10 余年演化出的配置 DSL：`creatures.txt`、`technology.txt`、`build_menu.txt`、`workshops_menu.txt`、`immigration.txt`、`campaign_villains.txt`、`enemies.txt`、`player_creatures.txt`、`spells` 等，以及 Alpha 26/27/28/30/31/32/33/35 连续迭代出的语法糖（`inherit`、`append`、宏、算术表达式、可过滤 Effect 链）。如果不把这套范式的边界条件记录清楚，自研引擎很容易退回到"每种生物一个硬编码类"或"纯 JSON 表 + 固定枚举"的旧路，重走 KeeperRL 早期 (Alpha 20 前)"技能/任务硬编码、Mod 几乎不可能"的弯路。

## Decision

自研引擎的规则层采用 **"命名条目表 + 继承覆盖 + Effect 链 + 谓词过滤器"** 四件套，直接对标 KeeperRL 配置 DSL 已验证的语义：

1. **文件即表、多处空格换行等同一个空格**：每个 `.txt` 是一组 `NAME { ... }` 条目表；`#` 行注释（`Understanding_the_file_formats_for_KeeperRL.md:5-12`）。每条记录以**字符串名**为主键，引用方用名而非 ID 数字（如 `creatureId = { "RED_DRAGON" }`）。
2. **继承与增量修改**：支持 `"Child" inherit "Parent" { 覆盖字段 }`（ModTutorialChapter1 `9.2 Green Dragon Adventurer inherit "9.1 Red Dragon Adventurer"`）与 `DRAGON_COTTAGES inherit COTTAGES append { ... }`（`Modding/ModTutorialChapter3.html:436` 的 `campaign_villains.txt` 示例）；支持"修改既有元表"与"自定义新表"并存（Alpha 30 `Releases/Alpha30.md:99`："Existing mod or vanilla game elements can be modified or appended to"）。
3. **Effect 链作为统一动词**：所有"发生什么"由有序 Effect 列表表达，Effect 可嵌套、可带概率、可带时长，并可用 Filter 谓词做条件分支（Alpha 30 `Releases/Alpha30.md:102-108`；Alpha 32 `Releases/Alpha32.md:55-61`）。类型枚举覆盖 `Lasting / Permanent / Attach / Damage / Heal / Enhance / Filter / ChooseRandom / FirstSuccessful / Summon / ...`（`Modding/Modding_Old/Modding_Effect_Types.md`、`Releases/Alpha30.md`）。
4. **数值表达式与宏**：数字位置允许算术表达式（Alpha 35 `Releases/Alpha35.md:54`："Arithmetic expressions can be used wherever the game expects numbers in the game files"），并支持宏（Alpha 31 `Releases/Alpha31.md:31`）。法术冷却写成范围 `{min base}`，由 `spell speed` 属性在区间内求值（Alpha 35 `Releases/Alpha35.md:53`："Spell cooldowns should now be assigned a range, with exact value calculated based on creature's spell speed"）。
5. **属性与 Buff 同样数据化**：Alpha 35 起 Attributes / Buffs / Body materials 皆可 Mod（`Releases/Alpha35.md:49-51`：Attributes、Buffs/Lasting effects、Body materials are moddable）；此前仅二进制技能与部分 Effect 可加。新内容不是"加类"，而是"往表里加一行"。
6. **对象引用统一为谓词/过滤器**：移民条件写作 `{ 0.1 AttractionInfo 1 {FurnitureType TRAINING_IRON} }` 或 `{ 0.0 CostInfo CORPSE 1 }`、`{ 0.0 MinTurnRequirement 1000 }`、`{ 0.0 SunlightState NIGHT }`（`Modding/Modding_Old/Modding_Immigration.md:53-120`）；AI 目标从硬编码 `AITarget/AIDistance/AIBelowHealth` 重构为通用 AI Effect + 生物谓词（Alpha 32 `Releases/Alpha32.md:60`）。
7. **内容解锁走 Unlock Effect**：新英雄/新种族先锁后解，由游戏内成就或 Effect 触发（Alpha 31 `Releases/Alpha31.md:32`），WorldBox-like 可复用为"新种族解锁"。
8. **向后兼容靠版本化与"能跑就不崩"**：Mod 加载顺序兼容通过多 Mod 并存（Alpha 30 `Releases/Alpha30.md:90`）+ "building id 拼错也不崩"（Alpha 31 `Releases/Alpha31.md:59`）+ "指定技能等级越界不崩"（`Releases/Alpha29.md:56`："Game doesn't crash when mod specifies skill level outside of [0;1] range"）。对自研引擎的落点是：**解析阶段宽容（warning 而非 fatal），运行阶段兜底默认值**。

## Alternatives considered

- **纯 C++/C# 类硬编码（每物种一个类）** — 最强论据是编译期类型安全、性能最好、调试友好；但 KeeperRL 的 Wiki 证据表明硬编码会让平衡调整与 Mod 生态无法维持（Alpha 23 才把"技能/任务从硬编码改为数据驱动" `Releases/Alpha23.md:38`："Available minion tasks based on skills and traits, and not hard-coded"；Alpha 26 才有基础 Mod 支持 `Releases/Alpha26.md:17`），且每次改数值都要发版。对自研引擎意味着放弃长期 Mod 生态，否决。
- **通用 JSON Schema + 强类型生成** — 强类型与 IDE 补全诱人；但 KeeperRL 的 DSL 需要"同名字段位置透明、可省略、可继承覆盖、Effect 可内嵌成树、宏/算术表达式"等弱类型特性（如 `MonsterAttack` 的 `Intrinsic { ... } 12 { attackType = BITE ... }` 混排），严格 JSON Schema 要么把语法冗长化，要么把 Effect 树编译成千层 `if`。保留自研文本 DSL（或宽松 JSON5）更贴近原范式，否决。
- **只做效果枚举、不做谓词过滤器** — 起初最省事，但 KeeperRL 自己的演化路径（Alpha 30 引入 Filter Effect、Alpha 32 引入 `SpecialAttr` + `InTerritory/Humanoid/Spellcaster` 谓词）表明，没有过滤器的 Effect 很快会退化为"每个场景复制一份魔改 Effect"，数据爆炸，否决。

## Consequences

- **收益**：新增生物/建筑/法术/移民条目无需改引擎代码；同一套 Effect 链复用于法术、陷阱、附身、装备词缀与建筑交互；Mod 可直接继承并覆写原版条目，与原版更新共存。
- **代价与已知上限**：文本 DSL 的语法错误（引号、括号、`{}` 空 Vec2）由工具或命令行列号报告，需自研校验器；Effect 链的触发顺序与"谁是谁的敌人"依赖运行时状态，无法静态穷举（KeeperRL 的 `SpecialAttr`/`Filter` 就引入了"按被攻击者类型变化"的非局部语义）；性能上 Effect 解释器比手写函数慢，需要缓存/编译（KeeperRL Alpha 36 仍要"Multiple FPS optimizations in AI code"）。
- **必须重访的信号**：当 Effect/谓词种类超过约 100 个仍无组合子（Composite/Predicate 复用）时，应引入"Effect 组合宏"；当自研引擎出现必须跨 Mod 解决冲突的字段时，应引入声明式 patch（`replace`/`remove`）而非简单 `append`。

## Verification

对照 `web_refs/w03-keeperrl-wiki/repo/Modding/ModTutorialChapter1.html`（`inherit` 示例）、`Modding/ModTutorialChapter3.html`（`append` 示例）、`Modding/Modding_Old/Modding_Immigration.md`（7 种 requirement）、`Releases/Alpha30.md`~`Alpha35.md` 的 Modding 小节，逐条核对上述语义存在且被官方发布说明确认。自研引擎落地时，以"能否不改引擎代码仅改 `data/*.txt` 新增一个带自定技能的生物并让其正确出现在某部落移民池"作为验收口径。
