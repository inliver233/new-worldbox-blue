# KeeperRL 专项深挖（下篇）：地牢/Z 层、建造生产、装备与属性 Buff、字段表、迁移模式与避坑

> 接 `DEEP_DIVE_ai_ecology_squads.md`。本篇覆盖任务书第 4、5 项：地牢/Z 层地图与建造挖掘、生产与资源、装备/特性/Buff/技能；以及关键数据结构字段表、可迁移到自研 WorldBox-like 的 AI/生态模式、避坑清单与坏味道。锚点口径同前：`路径:行号` 均指 `repos/07-keeperrl` 实际源码，推断标 `[推断]`/`[归纳]`。

## 4. 地牢/Z 层地图、建造与挖掘、生产与资源、装备与属性

### 4.1 多模型、Z 层与屋顶传播

**模型拓扑**（`model.h:41-75`、`model.cpp:175-200, 258-299`）：

- 一个 `Model` = 一张地表/地牢平面（`groundLevel` + 多个 `Level`）。`Model` 字段含 `levels: vector<PLevel>`、`mainLevels: vector<Level*>`（`Model::buildMainLevel` 建）、`upLevels`（`buildUpLevel` 建，用于“向上”地牢，坐标 `Position(z)` 为负深度）、`terrain`、`stairNavigation`（`unordered_map<StairKey, unordered_set<StairKey>>`）、`collectives`、`timeQueue`、`externalEnemies`、`moveCounter`、`uniqueId`、`currentlyActive`。
- `Model::buildMainLevel(w, d, ...)`（`model.cpp:175-188`）：建 `groundLevel`（`Position(0,0,0)` 平面）及若干 `upLevels`（`z` 为负）；`buildUpLevel`（190-200）为每个 `z` 调 `levelMaker`。
- `zlevel.cpp` 提供 `getLevelMaker`（按 `zLevelGroups` 合并层组）、`getUpLevel`（按 `biomeInfo.mountainEnemies` 的 depth/probability 生成山体敌人，`zlevel.cpp:86-101`）。
- **`Level` 层结构**（`level.h:150-233`）：`FurnitureLayer { FLOOR, MIDDLE, CEILING }`；每格是 `FurnitureArray`（每层一个 `Furniture*`）；`Position::z` 为层号（负数向上），`Level::getPosition()` 是 `(0,0,z)`；`above()`/`below()` 通过 `model` 找相邻层（`position.cpp:17-25` 附近）。
- **屋顶传播**（`level.cpp:617-637`）：每 tick，对每个 `FurnitureLayer::FLOOR` 的已占格，若其 `above()` 位置 `unavailable` 则 `ROOF` 标记并 `claimSquare`——[归纳] 这是“被挖空的区域自然生成屋顶”的简化模型：上层不可达/未揭示的地方不会漏光，屋顶仅用于 `canSeeThru`/光照判断，并不是实体墙。
- **楼梯与连通**（`model.cpp:258-299`）：`createStairConnections` 遍历所有 `StairKey`（`Position` 与 `StairKey` 绑定），用并查集（`DSU`）合并同 `StairKey` 的多个位置到 `stairNavigation`；`areConnected(a, b)` 查同一集合。`Creature::moveTowards` 跨层时用 `getStairsTo` 找楼梯格，走到后 `applySquare(MIDDLE)` 切层（`creature.cpp:2660-2697`）。`Model::tick` 末 `stairNavigation.clear()`，因为本 tick 内可能有建造/破坏改变楼梯（`model.cpp:162`）。[推断] 每 tick 清空重建并查集，说明 `stairNavigation` 被当作“易变缓存”，这是为了在多层/大量楼梯时避免维护增量连通性的复杂度。
- **跨模型传送**：`Model::transferCreature(c, fromModel)`（`model.cpp:388-398`）把生物从 `fromModel->timeQueue` 摘除、加进本模型 `timeQueue`（`localTime + 1_visible`）、更新 `level->addCreature`；`Game::transferCreature`（`game.cpp:534-552`）选择目标模型的落点（`getTransferPos`，楼梯/边界），并让生物 `setController` 不变；`transferLanding` 在 `StairKey` 里是特殊 key，表示“从别处来”的落点。

### 4.2 建造、挖掘与任务经济

**家具/建筑数据**（`construction_map.h:17-72`）：

```cpp
struct FurnitureInfo { PTask task; CostInfo cost; FurnitureType type; };
struct ConstructionMap {  // 字段节选
  unordered_map<Position, FurnitureInfo> furniture;
  vector<Position> builtPositions;  // 已建成
  vector<Position> storagePositions; // 仓库位置（BFS 从 storage 家具扩展）
  EntitySet<Furniture> ...;
};
```

- `Collective::addFurniture(pos, type, layer, cost)`（`collective.cpp:1196-1250` 附近）：先 `canAddFurniture`（位置合法、未被占、`cost` 可负担）；创建 `Construction` 任务（`Task::construction(pos, type, layer, cost, taskMap.getCompletionCost())`）；`taskMap->addTask(task, pos, MinionActivity::CONSTRUCTION)`；`addTaskCost(task, cost)` 预扣资源（`task_map.cpp:126-129`）——**预扣**机制：资源在任务创建时就从 `resources` 扣除并记入 `completionCost`，任务完成时 `onConstructed` 消费该记录，取消时 `freeFromTask`/`removeTask` 会退回（`task_map.cpp:136-142` 里 `returnResource(completionCost)`）。
- `Collective::updateConstructions()`（`collective.cpp:1328-1343`）：只做两件事——对每个未延迟且 `Random.roll` 通过（`PROB` 见下）的建造任务，若 `!taskMap.isTaskBeingPerformed` 且该位置仍可建，则调 `taskMap->addTaskFor(creature, task)` 分配给最近可做的生物；`addTaskFor` 内部 `CHECK(!previousTask)`。`delayDangerousTasks`（1345-1377）在敌人在附近时把建造任务推迟（见 §3.4）。
- `onConstructed(pos, layer)`（`collective.cpp:1293-1310`）：`constructions->addFurniture`、`Furniture::onConstructed`、`claimSquare`、若是 `DIG` 目标则 `claimSquare`（挖穿后格子归属本集体）、若是 `CUT` 树则生成 `FETCH_ITEMS`（木材自动回收）、若家具带 `onConstructedEffect` 则 `apply`；并 `taskMap->removeTask` 清任务。
- `onDestructed(pos, layer, action, by)`（1313-1326）：`constructions->onFurnitureDestroyed`；`Furniture::onDestructed`；`unclaimSquare`；若被拆的是 `PILLAGE` 类/资源则发 `ItemsPillaged`；对 `DIG` 目标完成时若下方有楼梯/其他层则更新 `stairNavigation` 缓存失效。
- **破坏动作 `DestroyAction`（6 种，`destroy_action.h:4-12`）**：`BOULDER`（推石）、`BASH`（砸门/家具）、`CUT`（砍树/植被）、`DIG`（挖墙/地板）、`HOSTILE_DIG`（敌方挖掘）、`FILL`（填坑）。`Destruction` 任务按 `action` 调 `Creature::destroy(dir, action)`（`creature.cpp:2301-2315`）：检查 `canDestroy`（`DestroyAction` 与 `MovementType` 的 `destroyActions` 匹配、所需 `DIGGING` 技能/`strength`），`spendTime` 后 `position.destroy(action)`，可能触发 `onDestructed`。
- `DestroyAction` 的 `canDestroy` 代价：`Position::getNavigationCost` 中“可拆墙”成本为 `1 + strength/10`（`position.cpp:1158-1172`）——拆得动的墙寻路时按强度加权；玩家标记的挖掘/砍伐通过 `TaskMap::markSquare(pos, highlightType, task)` 进入任务表（`task_map.cpp:197-203`），`player_control` 的拖拽/框选会批量生成 `Destruction` 任务（`player_control.cpp` 的 `addDestruction` 段）。
- **资源模型**（`collective.cpp:986-1062`）：`numResource(resource)` 扫描所有 `StorageInfo` 位置上的物品并累加（不是缓存值）；`getDebt()`（1004-1011）= 未完成建造任务的 `completionCost` + 未完成 `Task::getCompletionCost` + 工坊队列的 `workshops.getDebt()`；`takeResource(resource, count)`（1021-1046）从库存扣减，不足时 `FATAL`（**直接崩溃**，不做返回 false）；`returnResource` 逆操作；`credit(resource, count)` 用于退款/掠夺记入。物品放入/取出通过 `PickUpItem`/`DropItems` 任务与 `storagePositions`（`ConstructionMap` 的仓库扩展集合，`construction_map.cpp`）完成。

### 4.3 工坊与生产

`Workshops`（`workshops.h:18-137`、`workshops.cpp`）：

- `Workshops::Type`（18-48）是工坊类型枚举（如 `WORKSHOP`、`FORGE`、`LABORATORY`、`JEWELER`、`MORGUE` 等，与 `AttrType` 同名属性绑定），`TypeInfo` 含 `attr`、`speed`、`usageTime` 等。
- 每类工坊有 `vector<WorkshopQueueInfo>` 队列（`queue: EnumMap<Type, vector<WorkshopQueueInfo>>`）；`WorkshopQueueInfo{ itemId, number, state, paid, workDone, workNeeded, totalWork, work, ... }`。`addWork(type, itemId, number)`（104-137）：检查资源（`paid`）、加入队列、设置 `workNeeded`、`workDone=0`、`state=NOT_STARTED`。
- `updateState(collective)`（53-61）：对每个队列项，找有 `WORKER` 且 `getEfficiency` 的工坊格，累加 `workDone`；`prodMult = 0.15`（77 行），`workDone = amount * prodMult / workNeeded`（`addWork` 里 `workNeeded = amount * getWorkNeeded(type)`）；工坊格的 `getEfficiency` 受 `speedBoost`（8 邻域工坊加成）与 `skill` 影响（`skill*0.02`）。
- `Collective::onAppliedSquare`（`collective.cpp:1517-1655`）的 `WORKSHOP` 分支：当生物在工坊格 `applySquare(WORKSHOP)` 时，计算 `efficiency = usageTime * getEfficiency(c) * luxury * lighting`；`workshops->addWork(type, itemId, ...)` 推进进度。**产出不是“立刻生成物品”**，而是队列完成时 `popFinished` 把物品放到工坊格（`WorkshopQueueInfo::paid` 防止重复扣料）；`getDebt()`（`workshops.cpp` 末尾）= 所有 `!paid` 队列项所需资源的成本之和，供 `Collective::getDebt` 汇总。
- `Collective::getEfficiency(c)`（`collective.cpp:922-931`）：`getAttr("WORKSHOP"/"FORGE"/...)` 相关的属性乘 `buff` 的 `efficiencyMultiplier`（`HIGH_MORALE` 1.3、`SLOWED` 1/1.4、`SPEED` 1.4 等，`lasting_effect.cpp` 里 `modifyEfficiency` 与 `buff_info.cpp`）。`onAppliedSquare` 中其他活动：`TRAIN` 训练 `0.012 * eff * trainingSpeed`；`STUDY` 学术；`PRAY`/`DEMON_RITUAL`（`1/500` 概率生成 `DEMON`，`collective.cpp` 的 `applySquare` 分支）；`FURNACE` 熔炼；`WITCH_CAULDRON` 炼药；`ARCHERY` 射箭训练。家具的 `usageTime`、`luxury` 来自 `FurnitureType` 数据；`lighting` 由 `Level::getLight` 给出（受昼夜/火把/阳光影响，见 `vision.cpp` 与 `level.cpp`）。

### 4.4 装备与自动分配

`MinionEquipment`（`minion_equipment.h:26-56`、`minion_equipment.cpp`）：

- 字段：`autoAssign: EntitySet<Creature>`、`owners: EntityMap<Item, Creature>`、`locked: EntitySet<Creature>`、`discarded: EntitySet<Item>`、`equipmentGroup: EntityMap<Creature, EnumSet<EquipmentGroup>>`。
- `needsItem(creature, item, canEquip)`（93-141）：按槽位（`ItemClass`/`EquipmentSlot`）判断：武器只给有 `FIGHTER` 或 `LEADER`；盔甲/戒指/护符按 `EquipmentGroup` 限制；`BODY` 装备按体型/种类（`canEquipIfEmptySlot`）；带 `RING` 的物品可有多个但受 `ringEffects` 限制；背包 `CONSUMABLE` 不占装备槽；对 `NO_EQUIPMENT` 一律 false。
- `tryToOwn(creature, item)`（227-245）：只给 `item->getMinionEquipmentValue()` 不为 0 的物品建立 owner 关系；`autoAssign` 标记待分配。
- `autoAssign(creature)`（277-307）：对 `autoAssign` 里的生物，遍历背包 `MINION_EQUIPMENT` 物品，若 `!isOwner` 且 `needsItem` 且 `getItemValue(creature, item) > currentValue` → `tryToOwn`；对已拥有但 `discarded` 的释放。
- `updateOwners()`（151-165）：每 40 tick 由 `Collective::tick` 调：删除不在集体/已丢弃的 owner；重新分配空槽；`sortByEquipmentValue`（206-213）按 `getItemValue` 降序分配。
- `getItemValue(creature, item)`（309-318）：所有 `item->getModifier` 之和 + 若为武器则加 `getRawAttr(weapon.meleeAttackAttr)`；[推断] 即“装备分”= 属性增益总和，而非 DPS 模拟。
- `ByCollective::equipOwnedItems` 与 `newEquipmentTask` 的 `pickAndEquipItem`/`pickUpItem` 配合，把“拥有关系”变成实际 `EquipItem`/`PickUpItem` 任务（见 §1.6）。
- 坐骑配对 `Collective::autoAssignSteeds`（`collective.cpp:666-702`）：每 tick 按 `isSteedGoodSize` 与 `getBestAttack` 排序 `STEED` 和 `RIDER` 列表，贪心配对；`Creature::mount/dismount`（`creature.cpp` 的 `mount` 段）设置 `steed`/`rider` 指针并把骑手的位置/模型同步到坐骑。

### 4.5 属性（AttrType / AttrInfo）、经验与修饰

`AttrType` 是 `ContentId` 字符串（`attr_type.h`），`AttrInfo`（`attr_info.h`）字段：`name, viewId, adjective, absorptionCap, modifierVariation, wishedItemIncrease, isAttackAttr, meleeFX, help, bodyPartInjury, onAttackedEffect`。数据文件 `data_free/game_config/attributes.txt` 定义 21 个基础属性（统计）：`DAMAGE, SPELL_DAMAGE, RANGED_DAMAGE, FIRE_DAMAGE, ACID_DAMAGE, COLD_DAMAGE, DEFENSE, PARRY, SPELL_SPEED, DIGGING, MULTI_WEAPON, FURNACE, WORKSHOP, FORGE, LABORATORY, JEWELER, MORGUE, DIVINITY` 等（`attributes.txt:1-140`）。`isAttackAttr` 决定 `getDifficultyPoints` 与 `getBestAttack` 的参与；`onAttackedEffect` 让“被打时”按伤害类型触发效果。

`CreatureAttributes`（`creature_attributes.h:55-184`）：稀疏映射 `attr: EnumMap<AttrType, int>`、`expLevel`、`maxLevelIncrease`（默认 10? 见数据）、`permanentEffects`、`lastingEffects`、`permanentBuffs`、`minionActivities`（初始可做活动）、`specialAttr`、`fixedAttr`（不随经验成长）、`companions`、`spells`/`spellSchools`、`body`、`aiType`、`tribe`、`noChase`、`grantsExperience`、`canLevelUp` 等。核心方法：`getRawAttr(type)`（基础 + 经验等级，`DEFENSE` 取全经验最大值）、`increaseExpLevel`（176-179）、`isAffected`（258-264）、`considerTimeout`（275-282）、`consume`（325-341）。

- **经验等级与成长**：`expLevel` 是浮点，`combatExperience` 累积后整数部分变化触发 `increaseExpLevel`；每级 `maxLevelIncrease` 上限（`getCombatExperienceCap = 5 * maxPromotion`，`creature.cpp:1239-1241`）；`getRawAttr` 对 `DEFENSE` 取所有经验中的最大 `expLevel`（`creature_attributes.cpp:148-157`）——即防御只按最高战斗等级算，不会多属性叠加。
- **`getSpecialAttr(type, other)`**（`creature.cpp:1177-1194`）：依次检查 `attributes->specialAttr` 的谓词（如 `SWARMER` 按周围同类数 `countSwarmers()-1`、`SPYING` -99），加已装备物品的 `specialModifiers`（按谓词），加 Buff 的 `specialAttr`。
- **`getAttrBonus(type)`**（1153-1165）：击杀头衔（`min(killTitles.size(), rawAttr)`） + 物品 `getModifier`（武器仅当 `type==meleeAttackAttr` 且 `includeWeapon`） + `LastingEffects::getAttrBonus`。最终 `getAttrWithExp = max(0, raw + bonus)`（1171-1175）。

### 4.6 LastingEffect（61 种硬编码）与 Buff（数据驱动 76+）

KeeperRL 有两套并行的状态效果系统，**不能混用**：

**A. `LastingEffect`**（`lasting_effect.h:7-68`，61 个枚举；`lasting_effect.cpp` 实现）——硬编码在 C++，用于底层/永久/不可叠加的状态。代表项：

| 效果 | 语义 / 关键代码 |
|---|---|
| `SLEEP` | 不行动（`doesntMove`）；受击 10 格内叫醒（`creature.cpp:1768-1776`） |
| `PANIC` | 逃跑（`shouldAIAttack=false`、`Fighter::getPanicMove`）；与 `RAGE` 互斥 |
| `RAGE` | 敌我不分攻击（`modifyIsEnemyResult`） |
| `PEACEFULNESS` | 不主动攻击（`shouldAIAttack=false`）；与 `INSANITY` 互斥 |
| `INSANITY` | 随机攻击（`modifyIsEnemyResult` 对友军也判敌） |
| `STUNNED` | 不能行动、被俘判定 |
| `TIED_UP` | 被绑（`Whipping` 目标） |
| `ENTANGLED` | 每 tick 伤害 `0.002 * max(15, DAMAGE)`（`lasting_effect.cpp:759` 附近） |
| `ON_FIRE` | 每 tick 流血 `0.03`（`bleed`），可被水/雨熄灭 |
| `PLAGUE` | 相邻友军按概率传染 |
| `POISON` | 禁止 SLEEP/EAT 活动（`minion_activity_map.cpp`） |
| `FROZEN` | 与 `ON_FIRE` 互斥 |
| `COLLAPSED` | 被 `FLYING` 抑制（`getSuppressor`，`lasting_effect.cpp:282-293`） |
| `SUNLIGHT_VULNERABLE` | 被 `DARKNESS_SOURCE` 抑制；`VillageControl::canPerformAttack` 检查 |
| `FLYING` | 被 `SLEEP` 抑制；`obeysFormation=false` |
| `STEED` / `RIDER` | 互斥（`lasting_effect.cpp:270-280`） |
| `SWARMER` | `getAttrBonus`：`countSwarmers()-1` 加成 |
| `SPYING` | `getAttrBonus` -99（伪装成他人）；`modifyIsEnemyResult` |
| `LEADERSHIP` | 全队共享经验（`getCombatExperience`） |
| `CAPTURE_RESISTANCE` | 捕获令防御 ×1.3 |
| `TURNED_OFF` | 自动机停机（人口 0） |
| `SUMMONED` | 召唤物；有 TTL 与 `MonsterAIFactory::summoned` |
| `NIGHT_VISION/ARCHER_VISION/ELF_VISION` | 视野修正（`vision.cpp`） |
| `FIRE_IMMUNITY` | 免疫 `ON_FIRE`（`AvoidFire` 检查） |
| `HATED_BY`/`WITCH` 等 | `modifyIsEnemyResult` 分支 |

- 互斥/抑制：`getSuppressor(effect)`（282-293）单向抑制；`mutuallyExclusive`（`lasting_effect.h` 的静态表）四对（STEED/RIDER、PANIC/RAGE、PEACEFULNESS/INSANITY、FROZEN/ON_FIRE）。
- `LastingEffects::tick`（`lasting_effect.cpp:759` 附近）每 tick 对所有生效效果调 `tick(creature)`（ENTANGLED/ON_FIRE/PLAGUE 等）；`getAttrBonus`（540-574）给硬编码加成；`canSee`（1077）、`modifyIsEnemyResult`（1084-1103）、`getPrice`（1105）、`crafting/training` 速度 1.3×（1154-1170）、`canConsume`（1172）、`canWishFor`（1198）、`obeysFormation`（1312）、`getDuration`（1358）。每个 `Creature::tick` 遍历全部 61 个效果做 `considerTimeout`（`creature.cpp:1418-1425`），即便绝大多数未激活。

**B. `Buff`（数据驱动）**（`buff_info.h:30-56`、`buffs.txt`）——`BuffId` 是 `ContentId`，`BuffInfo` 22 个字段：`name, messages, startEffect/tickEffect/endEffect, description, adjective, consideredBad, combatConsumable, stacks, canAbsorb, canWishFor, inheritsFromSteed, efficiencyMultiplier, price, color, hatedGroupName, defenseMultiplier, defenseMultiplierAttr, fx, modifyDamageAttr, specialAttr, hiddenPredicate`。`buffs.txt` 共 76 个顶层定义（含 13 个 `Def` 宏、10 个宏实例；实际生成约 60+ 个 BuffId）。典型：

| Buff | 效果 |
|---|---|
| `LEADERSHIP` | 团队经验共享（`Creature::getCombatExperience` 检查） |
| `HIGH_MORALE` | `efficiencyMultiplier=1.3`（工作效率 +30%） |
| `SUPER_BONUS` / `DAM_BONUS` | `specialAttr` / `modifyDamageAttr` 增伤 |
| `BRIDGE_BUILDING_SKILL` | 可架桥（`Creature::moveTowards` 检查） |
| `AGGRAVATES` | 使敌对村庄 `AggravatingMinions` 触发器计数 +1/5000 |
| `SINNED` / `MORTAL_SINNED` | 可做 `CONFESSION` |
| `COPULATION` / `CROPS` / `SPIDER` / `EXPLORE` 等 | `MinionActivityMap::isAvailable` 的活动前置技能 |
| `NIGHT_VISION` / `ELVEN_SIGHT` 等 | 视野 |
| `CANNIBAL` 等 | 食物/行为谓词 |

- 叠加：`Buff::stacks`（`buffs.txt` 可设）；`Creature::addEffect(BuffId, time, permanent)`（`creature.cpp:1053-1078`）累加/刷新时长；`addPermanentEffect`（1109-1128）对 `isIntrinsicallyAffected` 的永久 buff 不重复添加；`removeBuff`（1086-1100）。`processBuffs`（1440-1478）每 tick 执行 `tickEffect`、到期移除、`buffPermanentCount` 递减。`Creature::tick` 对 `buffCount` 个 buff 每个都处理——[推断] 相比 `LastingEffect` 的 61 次空循环，Buff 只遍历实际存在的，代价与数量成正比。
- `Effect`（`effect_type.h:435-542`，107 个变体）是数据层效果，与 `LastingEffect`/`Buff` 交叉：例如 `AddLastingEffect`、`AddBuff`、`Summon`、`Damage`、`Teleport`、`Heal`、`ApplySquare`、`SetMinionActivity`、`Destroy`、`SetDuel` 等。`Effect::shouldAIApply`（`effect.cpp:2838-2860`）：模板按 `LastingOrBuff` 类型，比较目标（友军/敌军）与“是否危险/有益”，返回 `+1`（想施加）、`-1`（想避免）、`0`（不关心）；`shouldAIApply(int)` 是意图协议的核心——AI 不硬编码每个效果的用法，而是问效果本身“对谁该用”。
- `Effect::apply`（`effect.cpp:2812-2821`）把效果作用到 `Creature*`；`summon`（108-131）生成生物时设置 `combatExp`、`SUMMONED` TTL、`MonsterAIFactory::summoned(leader)`；`isOffensive`（2930）判断是否敌对法术（供 AI 选择目标）。

### 4.7 法术与技能

- `Spell`（`spell.h:32-80`）：`range`、`cooldown: Range`（最大/最小冷却）、`blockedByWall`、`maxHits`、`endOnly`、`projectile`、`effect: Effect`、`target`（`SpellTarget`：`ENEMY`/`ALLY`/`SELF`/`POSITION` 等）、`sorcery` 等。`Spell::apply`（`spell.cpp:90-136`）按目标类型收集目标并调 `effect.apply`；`checkTrajectory`（144）判断弹道是否被挡；`getAIMove`（162-179）扫描矩形内可施法目标，累加 `checkTrajectory` 命中数，选最优。
- 冷却：`calculateSpellCooldown` = `start + (len-1) * (100 - min(100, SPELL_SPEED)) / 100`（`spell.cpp` 的 `Spell::getCooldown` 段）——`SPELL_SPEED` 越高，冷却越接近 `start`。
- `SpellMap`（`spell_map.cpp`）：`add(spell)` 入队；`getAvailable(creature)`（82-104）按 `expLevel` 过滤可学法术（`spell->getMinExpLevel`）；`onExpLevelReached`（105-141）在升级时解锁新法术并提示；`SpellSchool` 把法术分组；物品可携带 `spell`（`Item::getSpell`）；`Creature::castSpell`（`creature.cpp:242-272`）检查 `isReady`、扣冷却、`apply`、`spendTime`。
- 技能主要不叫 “skill”，而是：① `MinionActivity` 活动（34 种）由 `MinionActivityMap` 门控；② `Buff` 作为技能旗标（如 `BRIDGE_BUILDING_SKILL`、`COPULATION`）；③ `AttrType` 数值（`DIGGING`、`SPELL_SPEED`、`MULTI_WEAPON` 等）；④ `LastingEffect` 特殊能力；⑤ `Workshops` 的工坊类型（`FURNACE/WORKSHOP/FORGE/LABORATORY/JEWELER/MORGUE` 等属性决定可做哪些工坊）。`ContentFactory::readData`（`content_factory.cpp:329-483`）从 `data_free/game_config/*.txt` 读入全部表并 `merge()`（475-483）合并 mod 的 `ContentFactory`；`KeyVerifier` 校验未知键。

### 4.8 数据表规模（本仓库统计）

| 文件 | 统计 | 备注 |
|---|---|---|
| `creatures.txt` | 268 个顶层定义 | 怪物/居民/动物/元素 |
| `enemies.txt` | 128 个顶层定义；28 个 `behaviour = {` | 18 KillLeader / 5 KillMembers / 4 StealResource / 1 CampAndSpawn；8 ambushChance、1 duelChance、14 ransom |
| `buffs.txt` | 76 个顶层定义（13 Def 宏 + 10 宏实例） | 数据驱动 Buff |
| `spells.txt` | 117 个顶层定义 | 法术 |
| `attributes.txt` | 21 个基础属性 | AttrType |
| `campaign_info.txt` | 100×65 站点 | 世界地图 |
| `campaign_villains.txt` / `endless_enemies.txt` | 反派/无尽模式敌人表 | 站点 `dweller` 引用 |
| `biomes.txt` | 含 `wildlife`、`mountainEnemies` | 生态刷新数据 |
| `immigration.txt` | 12 种 requirement 变体 | 移民条件 |
| `world_maps.txt` | 世界地图生成参数 | `LayoutGenerator` |

---

## 5. 关键数据结构字段表

### 5.1 `Creature`（`creature.h:69-483`，节选）

| 字段 | 类型 | 说明 |
|---|---|---|
| `uniqueId` | `UniqueId` | 全局唯一 |
| `attributes` | `PCreatureAttributes` | 属性/经验/效果/技能/Body |
| `position` | `Position` | 层+坐标 |
| `controllerStack` | `vector<PController>` | 栈顶为当前控制器 |
| `timeQueue` / `model` | 裸指针 | 所在模型 |
| `equipment` | `PEquipment` | 装备槽 |
| `shortestPath` / `lastStairsNavigation` | 缓存 | 寻路与跨层缓存 |
| `visibleCreatures` + `MoveId` | 缓存 | 以 `{moveCounter, modelId}` 为键 |
| `buffs: vector<pair<BuffId, GlobalTime>>`、`buffCount`、`buffPermanentCount` | | 数据 Buff 计时 |
| `permanentEffects/lastingEffects` | 位集 | 61 种硬编码效果（在 `CreatureAttributes`） |
| `lastAttacker`、`unknownAttackers`、`privateEnemies` | | 仇恨与可见性 |
| `CombatIntentInfo`（`ATTACK/CHASE/RETREAT`，`creature.h:307-313`） | | 战斗意图 |
| `steed` / `rider` | `Creature*` | 坐骑双向 |
| `duelInfo`（`creature.h:464-470`） | `optional` | 决斗对手/时限 |
| `butcherInfo` / `phylacteryInfo` / `companionGroup` | | 屠宰/命匣/随从 |
| `speedModifier`（`SpeedModifier{FAST,SLOWED}`，365-369） | | 速度倍率 |
| `combatExperience`、`highestAttackValueEver`、`points`、`kills`、`killTitles` | | 经验/战力/击杀 |
| `status`（`CreatureStatus`） | | `CIVILIAN/FIGHTER/LEADER/PRISONER` |
| `CEREAL` version 2（`creature.h:482`） | | 存档兼容 |

### 5.2 `Collective`（`collective.h:58-351`，节选）

| 字段 | 说明 |
|---|---|
| `creatures`、`populationGroups`、`byTrait: EnumMap<MinionTrait, vector<Creature*>>` | 成员与分类索引 |
| `control: PCollectiveControl` | `PlayerControl` 或 `VillageControl` |
| `tribe: HeapAllocated<TribeId>` | 部落 |
| `territory: Territory`、`knownTiles`、`zones` | 领地/已知格/区域 |
| `taskMap: PTaskMap`、`constructions: PConstructionMap` | 任务与建造 |
| `workshops`、`furnace`、`minionEquipment`、`minionActivities` | 生产/装备/活动 |
| `teams: CollectiveTeams` | 小队 |
| `config: CollectiveConfig` | KEEPER/VILLAGE 差异 |
| `immigration: PImmigration` | 移民（可为 null） |
| `currentActivity: EntityMap<Creature, CurrentActivity>` | 活动状态机 |
| `resources`（经 `StorageInfo` 间接） | 资源库存 |
| `dungeonLevel`、`leader`、`hadALeader`、`killed`、`banished` | 地牢等级/领袖/放逐 |
| `alarmInfo`、`enemyPositions`、`delayedPos`、`dangerLevelCache` | 警报/敌人/延迟缓存 |
| `minionAttraction`、`nextImmigrantTime` | 移民吸引 |

### 5.3 `Task` / `TaskMap` / `VillageControl` / `VillageBehaviour`

`Task` 字段：`id`、`position`、`creature`（owner）、`priority`、`transfer`、`activity`、`done`、`startTime`（`task.h:46-68`）。`TaskMap` 见 §1.7 表。`VillageControl` 字段（`village_control.h:50-75`）：`collective`、`behaviour`、`victims`、`entries`、`stolenItemCount`、`maxEnemyPower`、`enemyId`、`lastAttack`、`attackCooldown`、`cancelledAttacks`、`victims`、`allianceAttack`、`ransom`、`updateFreq=0.1`、`currentlyActive`。`VillageBehaviour` 字段见 §2.3。`CollectiveConfig` 字段（`collective_config.h:92-141`）：`type`、`immigrantInterval`、`maxPopulation`、`conquerCondition`、`prisoners`、`minionAttraction`、`stripSpawns`、`keepUpgrades`、`prisonerHandling`、`hasImmigrantion`、`getEnemyPositions` 等。

### 5.4 `BuffInfo` / `AttrInfo` / `Effect` / `Spell`

| 结构 | 字段（节选） |
|---|---|
| `BuffInfo`（`buff_info.h:30-56`） | `name, messages, startEffect, tickEffect, endEffect, description, adjective, consideredBad, combatConsumable, stacks, canAbsorb, canWishFor, inheritsFromSteed, efficiencyMultiplier, price, color, hatedGroupName, defenseMultiplier, defenseMultiplierAttr, fx, modifyDamageAttr, specialAttr, hiddenPredicate` |
| `AttrInfo`（`attr_info.h`） | `name, viewId, adjective, absorptionCap, modifierVariation, wishedItemIncrease, isAttackAttr, meleeFX, help, bodyPartInjury, onAttackedEffect` |
| `Effect`（`effect.h:34-70`） | `variant<107 types>`；`EffectType` 枚举；`shouldAIApply` 意图协议 |
| `Spell`（`spell.h:32-80`） | `range, cooldown, blockedByWall, maxHits, endOnly, projectile, effect, target, minExpLevel, sorcery, ...` |
| `TeamInfo`（`collective_teams.h:44-51`） | `creatures, teamOrders, active` |
| `SiteInfo`/`VillainInfo`（`campaign.h:45-58`） | `dweller: variant<VillainInfo, RetiredInfo, KeeperInfo>`，`VillainType` 7 值 |

---

## 6. 可迁移到自研 WorldBox-like 的 AI/生态模式

以下按“模式 → KeeperRL 证据 → 对 WorldBox-like 的落法”组织，只取可独立复用的思想，不照搬其 OOP 结构。

### 6.1 效用行为栈 + 支配剪枝（`monster_ai.cpp:1224-1266`）

- **模式**：每个行为返回 0..1 的“意愿值”，乘以静态权重后取最大；权重单调不增，若高权重行为分值 > 下一行为权重则直接跳过剩余低权重行为；兜底行为（Rest/MoveRandomly）保证分值 > 0。
- **迁移**：WorldBox 的个体 AI（村民/士兵/怪物）可用“`Behaviour { priority: int, evaluate(ctx): float, execute(ctx): Action }` + 预算上限（每个个体每 tick 最多评估 N 个行为）”实现。注意 KeeperRL 的剪枝规则要求权重表严格单调且兜底分值 > 0，否则触发 `CHECK` 崩溃——自研时应改为“取最大、允许并列、无正分则 IDLE”，避免断言型崩溃。
- **陷阱**：KeeperRL 在每次行为评估后都重复构造 `pickUp` 候选（`monster_ai.cpp:1237-1242`），O(行为×物品堆)。自研应把“可拾取物”在循环外计算一次。

### 6.2 任务黑板（TaskMap）+ 抢任务与冷却

- **模式**：任务不是绑定给某个单位，而是挂在“活动桶 + 位置”上，任何满足条件的单位每 tick 扫描最近的、可做的任务；允许“抢走”别人已认领但更远的任务（`canTransfer && dist<ownerDist && dist<=6`）；被释放的任务有 50 tick 冷却；任务可声明“此刻无人可做”并从桶里移出。
- **迁移**：WorldBox-like 的“集体任务板”（建造/搬运/挖掘/守卫/采集）可直接采用此结构：`Map<Activity, List<Task>>` + 空间索引（网格/四叉树） + `owner/cooldown/transferable` 三个字段。用 `canPerformByAnyone()` 区分“暂时无人可做（环境依赖）”与“此人暂不可做（能力/位置）”。
- **注意**：KeeperRL 的 `getClosestTask` 对每个候选任务都调 `canPerform(creature)`（会执行任务自定义逻辑，如 `Destruction` 的可达/匹配检查），且遍历整个活动桶，O(候选数)。自研应先用空间索引过滤距离，再调 `canPerform`；把 `canPerform` 做成纯函数/缓存结果。

### 6.3 小队（Team）与队令 + 任务组合树

- **模式**：队伍 = `{members, leader=members[0], orders: set<FLEE|STAND_GROUND>}`；队长死亡轮换；队令互斥；协同通过**任务包装器**而不是全局状态：`withTeam`（掉队者先归队）、`allianceTask`（等所有盟军队长进入敌区）、`duelTask`（决斗期豁免其他敌人，超时变卦）。
- **迁移**：WorldBox-like 的军队/战团可复用“任务树”思路：`Task { canPerform, getMove, perform, cancel, isDone }` 组合子（`chain`/`goToAnd`/`applySquare`/`withTeam`/`alliance`/`duel`）。关键是每个子任务必须能独立取消并做清理（KeeperRL 的 `cancel()` 级联）。队令用互斥枚举而非布尔组合，避免 `FLEE && STAND_GROUND` 同时为真。

### 6.4 触发器式村庄侵略（13 种 AttackTrigger + 概率上界）

- **模式**：村庄不靠“AI 思考”，而靠一组**数据驱动触发器**计算攻击概率：受害者数、敌方人口、资源、偷窃累计、拆墙/挖矿邻近、距离、已征服数量、时间、即时、激怒者；每个触发器有固定上界概率；取最大值；再由“节奏闸门”（未过侵略上限时仅保留 SelfVictims/StolenItems）与 `Random.chance(0.1)` 采样节流；最终按 `minTeamSize/minPopulation` 编队。
- **迁移**：WorldBox 的“国家宣战/入侵”可直接照搬这个“触发器 + 概率 + 闸门 + 编队”四段式，尤其适合事件驱动而非每帧评估。注意 KeeperRL 把大量概率写死在 `.cpp`（`1/5000` 等），数据不可调；自研应把上界放进配置表。
- **陷阱**：`RoomTrigger` 的 `probPerSquare` 未 clamp，`getAttackProbability` 的 `CHECK(val<=1)` 可能触发（`village_behaviour.cpp:246-247`）——自研要 clamp。

### 6.5 大地图影响圈 + 侵略上限（多源 Dijkstra + 噪声）

- **模式**：世界地图由 `SiteInfo` 网格构成；玩家初始圈 + “与已击败站点相邻的势力地块”构成可进入影响圈；影响圈用多源 Dijkstra + 固定种子噪声边权计算（保证确定性）；用“已征服最高等级 + 10”限制可攻击站点，防止越级。
- **迁移**：WorldBox 的“王国扩张/可攻击范围”可用同样方法：势力范围 = 图上的连通分量 + 噪声扰动；解锁条件 = 已征服节点等级 + 差值；把 `refreshInfluencePos` 做成增量更新（KeeperRL 每次征服都全图重算，O(W×H)）。

### 6.6 时间与调度：tick 与行动分离、优先级队列、延迟表

- **模式**：慢系统（生物 tick、层 tick、集体 tick、领地重建、外部波次）按整 tick 批处理；行动按 `TimeQueue` 分桶，玩家优先、额外行动 +0.5、行动时间可加速/减速；延迟用显式字段/表（冷却、延迟格、波次倒计时）而不是定时器线程。
- **迁移**：WorldBox-like 可保留“每 tick 批处理 + 行动优先队列”，但应把 `TimeQueue::contains/removeCreature` 的线性扫描改为 `unordered_map<Creature, iterator>`；把 61 个 `LastingEffect` 的空循环改为位集 + 活跃列表（`bitset<61>` 先 `any()` 再迭代 set bits）。

### 6.7 装备自动分配：拥有关系 + 物品价值分

- **模式**：物品与单位通过 `owners` 映射建立“归属”，不直接占装备槽；每 40 tick 按价值分重排；`needsItem` 做槽位/职业/体型/戒指效果门控；`getItemValue` 只是属性增益求和（不做战斗模拟）。
- **迁移**：WorldBox 的单位装备可复用“价值分 + 槽位门控 + 周期重排”，实现简单且稳定；避免每 tick 为每个单位做 DPS 模拟。注意 KeeperRL 的 `autoAssign` 只处理 `autoAssign` 集合中的生物，且 `tryToOwn` 不检查负重——自研要补上负重与冲突（同物品被两人认领）。

### 6.8 效果的双轨制与“AI 意图协议”

- **模式**：底层硬编码状态（`LastingEffect`，有互斥/抑制表、tick 行为、属性加成）+ 数据 Buff（`BuffInfo`，可叠加、有 `efficiencyMultiplier/defenseMultiplier/specialAttr`）+ 数据 Effect（107 变体，含 `shouldAIApply` 意图查询）。AI 不写“每种效果怎么用”，而是问 `effect.shouldAIApply(target)` 得到 +1/-1/0，再决定施放/避免/给友军。
- **迁移**：WorldBox 的“状态/增益/减益”可抽象为同一张数据表（Buff），把“谁能驱散、谁怕、AI 是否想施加”作为字段；`shouldAIApply` 的意图协议特别适合法术/诅咒类 AI，避免每个法术在 AI 里写死分支。注意 KeeperRL 的 `LastingEffect` 与 `Buff` 功能重叠（例如 `LEADERSHIP` 两处都有痕迹），自研应只保留一套可叠加效果系统。

### 6.9 同步事件总线 + 按需订阅

- **模式**：`GameEvent` 24 种变体，`EventGenerator` 同步广播给 `EventListener<T>`（弱引用），订阅者按需过滤；没有全局轮询。村庄靠 `ItemStolen/ItemsPickedUp/FurnitureRemoved/CreatureKilled` 等事件更新触发计数。
- **迁移**：WorldBox-like 可用“类型化事件 + 弱引用监听”解耦“玩家行为”与“AI 反应”；但要注意 KeeperRL 的同步广播会让一次 `addEvent` 调用链变深（订阅者里做重逻辑），自研应把重逻辑延后到 tick 末的批处理队列。

### 6.10 生态的教训：KeeperRL 没有真正的“生态平衡”

- KeeperRL 的“生态”= 固定上限的野怪刷新（`count.getStart()`）+ 村庄按间隔/需求/吸引力刷移民 + 预生成的外部波次 + 静态部落矩阵 + 单向恶化事件。**没有**食物链、繁殖、迁徙、种群调节、资源-人口反馈。对 WorldBox-like 的启示：若要做“活的生态”，至少需要：① 种群容量由“领地/食物/宜居度”动态给出（KeeperRL 的 `minionAttraction` 只影响移民概率，不影响上限）；② 捕食者-猎物/竞争关系用关系表驱动而非硬编码；③ 关系随时间和事件双向变化（KeeperRL 的 `Tribe` 只有 `addEnemy` 没有 `addFriend`，standing 不衰减）。
- 可复用的“轻量生态”部分：`BiomeInfo` 的 `wildlife{count, creatures}` 与 `mountainEnemies{depth, probability, count}` 数据驱动、`Immigration` 的“需求×吸引力×间隔+随机相位”生成器、`ExternalEnemies` 的确定性时间表。

---

## 7. 避坑清单与坏味道（均带行号）

### 7.1 确认的逻辑缺陷

1. **`VillageControl::update` 的队伍清理循环提前 `return`**（`village_control.cpp:431-438`）：
   ```cpp
   for (auto team : getAll()) {
     for (Creature* c : team->getMembers())
       if (!hasTask(c)) { cancel(team); break; }
     return;          // ← 只检查第一个队伍
   }
   ```
   后果：后续队伍的“任务全空”清理永远不执行；被 `cancel` 的队伍也只清第一个。与 `PlayerControl::leaveControl`（`player_control.cpp:391`）同型。
2. **`Immigration::update` 对未插入的 `available` 用 `operator[]`**（`immigration.cpp:675-676`）：`available` 是 `vector<ImmigrantData>`，条件为 `available.size() < 10 || immigrantInterval > 10_visible` 时 `available[idCnt] = ...`，但 `idCnt` 可能 ≥ `size()`（`idCnt` 来自组索引/迭代而非刚 `emplace_back`）——[推断] 会越界/写入空槽。正确做法是 `push_back` 或先 `resize`。
3. **`VillageControl` 计数永不重置**：`entries`（`village_control.cpp:120`）、`stolenItemCount`（148）、`maxEnemyPower`（451）只增不减；`entries` 一旦因拆墙置 true 就永远为 true，`MiningInProximity` 触发器此后恒按 `entryMaxProb` 概率触发；`maxEnemyPower` 记录历史最高敌方战力，`FinishOff` 的 `currentPower*2 >= maxPower` 条件可能长期不成立。
4. **`VillageBehaviour` 的 `RoomTrigger` 概率未 clamp**（`village_behaviour.cpp:246-247`）：`getAttackProbability` 里 `CHECK(val >= 0 && val <= 1)`，而 `probPerSquare * builtCount` 可 >1（如 `THRONE 0.0003` 在 5000 格时=1.5）。当前数据未触发，但 mod 可触发。
5. **`TaskMap::serialize` 带副作用**（`task_map.cpp:17-37`）：序列化时把 `cantPerformByAnyone` 合并回 `taskByActivity`，加载时重建 `priorityTaskByActivity`。存档/读档会改变内存索引顺序，且若在存档期间有并发访问（虽单线程）可能丢任务。
6. **`TaskMap::removeTask` 线性查找**（`task_map.cpp:161-166`）：`tasks.removeIndex` 在 `vector<PTask>` 上按 `find` 线性扫描；大集体（数百任务）每 tick 多次调用（`isDone` 清理）→ O(n²) 量级。
7. **`AttackCreatures` / `KillFighters` 的可见性检查被注释掉**（`task.cpp:807-809, 930-931`）：侵略者对目标位置“全知”，即使看不见也能持续追踪；对潜行/战争迷雾玩法是漏洞，但也可能是性能妥协。
8. **`Player::pickUp/drop` 的 `spendTime` 被注释**（`creature.cpp:724, 744`）：玩家拾取/丢弃不消耗时间（`spendTime` 调用被注释），而 NPC 同样代码路径会消耗——玩家可无限快速搬物品；[推断] 是有意或调试遗留。
9. **`Creature::attack` 中 `modifyDamageAttr` 在伤害计算之后**（`creature.cpp:1644-1650`）：`damage` 先按原 `damageAttr` 算出，再调用 `modifyDamageAttr(damageAttr, factory)` 只改 `damageType`。若某个 Buff/物品期望“改变伤害类型的同时改变伤害数值”（例如把物理转火焰并加成），不会生效。需确认设计意图。
10. **`hitPenalty = 0.95` 未使用**（`creature.cpp:1745` 附近 `getFlankedMod` 内）：死代码；类似还有 `Tribe::attackPenalty=0.2`（`tribe.cpp:56`）、`CampaignBuilder::numBlocked`（`campaign_builder.cpp:297`）。
11. **`Game::prepareSiteRetirement` 硬编码 `VillageBehaviour`**（`game.cpp:281-293`）：退休地牢的行为（人口 24、队伍 5、THRONE 0.0003、ransom 0.8、500-700）写死在 C++，不走数据表；mod 无法定制。
12. **`Tribe::getMultiplier` 恒返回 1**（`tribe.cpp:59-61`）：`onMemberKilled` 的惩罚乘数形同虚设；`standing` 永不衰减，杀一个人就永久敌对（`standing=-0.5` 后 `isEnemy` 为真，之后不再变）。
13. **`Creature::getVisibleCreatures` 缓存键 `MoveId` 每步失效**（`creature.cpp:2803-2807, 2825-2847`）：`moveCounter` 在 `spendTime`/`displace` 递增，导致视野缓存只在两次行动之间有效；[推断] 设计意图是防止“同一 tick 内多次查询”，但实际收益有限。
14. **`TimeQueue::contains/removeCreature` 线性扫描**（`time_queue.cpp:170-189`）；`getAllCreatures()` 每次复制 vector（191-193）。
15. **`Creature::tick` 遍历全部 61 个 `LastingEffect`**（`creature.cpp:1418-1425`）+ `processBuffs` 遍历所有 buff：每个生物每 tick 固定 61 次 `considerTimeout`，对 500+ 生物是 3 万次/ tick。
16. **`MonsterAI` 的 `CHECK(weights[i] >= weights[i+1])` 与 `CHECK(winner.getValue() > 0)`**（`monster_ai.cpp:1233, 1261`）：工厂装配错误（权重乱序、兜底行为返回 0）会在运行时崩溃而非降级；mod 行为不可控。
17. **`TaskMap::addTaskFor` 的 `CHECK(!previousTask)`**（`task_map.cpp:249-262`）：若某生物已有任务（如 UI 快速连点分配），直接崩溃；KeeperRL 依赖调用方先 `freeFromTask`。
18. **`VillageControl::healAllCreatures` 的 `0.1 × 0.002/0.1`**（`village_control.cpp:366-372`）：数学上等于 0.002/tick，但写法隐晦；且对所有成员无条件（包括敌方间谍？[推断] 成员列表内）。
19. **`EventGenerator::addEvent` 同步直接分发**（`event_generator.cpp:5-9`）：无队列/无重入保护；订阅者若在 `onEvent` 中触发新事件（如 `Collective::onEvent` 的 `onMinionKilled` 可能发 `ConqueredEnemy`），会形成递归调用链，需保证订阅者幂等。
20. **`Campaign::refreshInfluencePos` 每次征服 O(W×H) 全图 Dijkstra**（`campaign.cpp:217-301`），且固定噪声种子 2134（若地图大小/站点变化，噪声结果仍确定但不再“随机”）；[推断] 可增量更新。
21. **`Level::tick` 的 `ROOF` 传播**（`level.cpp:617-637`）每 tick 遍历所有 FLOOR 已占格检查 `above()->unavailable`——大层 O(格数)；应只在挖掘/破坏事件时局部更新。
22. **`Immigration::considerRespawningHorses`**（`immigration.cpp:625-650`）：对 `INCREASE_POPULATION` 移民每次 `Random.roll(30)` 克隆马；若生成点不可用可能静默失败。
23. **`TaskMap::getClosestTask` 无空间索引**（`task_map.cpp:64-114`）：线性扫活动桶 + 每个候选 `canPerform`；大规模村庄（数百任务、数十工人）每 tick 每人一次 → O(工人×任务)。
24. **`Task::getMove` 与 `TaskMap` 的“位置”可以是多格集合**（`ApplySquare`/`GoToAnd` 用 `vector<Position>`）：`positionMap` 只索引 `getPosition()` 的第一个位置？[推断] `TaskMap::getPosition` 若返回空则任务不进位置索引（见 `task_map.cpp` 的 `addTask` 路径），多格任务只能靠活动桶扫描。
25. **`Collective::takeResource` 资源不足直接 `FATAL`**（`collective.cpp:1021-1046`）：调用方若计算错债务/库存，游戏崩溃而非返回失败；`getDebt` 与 `numResource` 不是原子快照，并发（同 tick 多任务）下可能超扣。
26. **`VillageControl::launchAttack` 传送落点**：`game->transferCreature` 把攻击者传到敌方模型的 `transferLanding` 楼梯；若敌方模型没有可用楼梯/落点，行为未显式检查 [推断，需验证 `transferCreature` 的 `getTransferPos` 回退]。
27. **`DuelTask` 的 `shared_ptr<DuelState>` 跨队共享**（`task.cpp:1944-2025`）：若一方队长在决斗中死亡，状态机由谁推进/清理依赖 `cancel()`；`getAll` 遍历队伍时可能访问已释放的 `DuelState`（有 `shared_ptr` 保活，但 `opponent` 是裸指针）。
28. **`MonsterAI` 的 `chaseFreeze` 不清空**（`monster_ai.cpp:687-693`）：`EntityMap<Creature, pair<time,time>>` 随遭遇过的目标数增长，长局内存缓慢上涨（[推断] 目标死亡后不清理，除非 `Creature` 被回收）。
29. **`PlayerControl::leaveControl` 的 `break` 在循环末尾**（`player_control.cpp:391`）：同 #1，只处理第一个队伍。
30. **`Game::considerAllianceAttack` 一个 MAIN 不满足就 `return`**（`game.cpp:901-925`）：任何 MAIN 村庄处于 `canPerformAttack()==false`（如非当前模型、白天且怕光）都会阻止本次联盟攻击判定；[推断] 是“全体就绪”语义，但 `return` 在遍历中会让顺序靠后的候选没机会触发。
31. **`Buffs.txt` 的宏定义**：13 个 `Def` + 10 个宏实例，数据层展开逻辑依赖 `ContentFactory::readData` 的宏解析；mod 作者若写错宏参数不会报错而是静默缺字段 [推断]。
32. **`Collective::onEvent` 的 `CreatureTortured` 分支用 `Random.roll(30)` 且用 `id % 2` 决定处死/转化**（`collective.cpp:787-801`）：结果依赖实体 ID 奇偶，不可复现地偏向某一结果；[推断] 是调试/占位逻辑。
33. **`Game::updateModel` 的 20ms 预算**（`game.cpp:427-443`）：超时后未完成的行动留到下一帧，但 `localTime` 已推进——若某帧因预算跳过 `Model::tick`，tick 会累积到下一帧一次性补齐（`while totalTime > lastTick`），可能造成帧尖峰；[推断] 可改为每帧最多补 K 个 tick。
34. **`Level::getAllCreatures(Rectangle)` 走 `CreatureBucketMap`**（`level.cpp:423-433`）：桶大小固定；视野查询 `sightRange=30` 会查 60×60 区域；盲/视野外的 `unknownAttackers` 特判（`creature.cpp:2830-2845`）绕过了正常可见性——若攻击者不在桶内但记录了 `unknownAttackers`，仍会返回 [推断，需验证 `unknownAttackers` 是否直接查实体表]。

### 7.2 设计层面的坏味道（非缺陷但迁移时要避开）

- **深继承 + 裸指针 + 弱引用混用**：`Creature` 持有 `steed/rider/lastAttacker/duelInfo.opponent/phylacteryInfo` 等裸指针，`EventListener` 用 `WeakPointer`，`Task` 用 `WeakPointer<Creature>`；生命周期靠 `UniqueEntity`/`EntityMap` 和手动 `clearReferences` 维持。迁移建议：ID 句柄 + 集中回收/版本号。
- **字符串 ID 的 `ContentId` 到处哈希**：`AttrType`、`BuffId`、`ResourceId` 都是字符串；每次 `getAttr("DEFENSE")` 都会哈希/比较。自研应启动时 intern 为整数 ID。
- **魔法数字与硬编码表**：`VillageBehaviour` 触发器上界、`prepareSiteRetirement`、`ExternalEnemies` 波次参数、`Fighter` 的距离阈值（7/20/5 倍）、`ByCollective` 的概率（1/5、1/15、1/50）全在 `.cpp`。自研应配置化。
- **“事件 + 同步广播 + 重逻辑”**：见 #19。
- **序列化副作用**：`TaskMap::serialize`、`Creature::serialize`（`creature.cpp` 的 `serialize` 里有 `for (auto& b : buffs) ...` 等）；迁移时让 `serialize` 只读。
- **UI/控制与 AI 同层**：`PlayerControl` 4000 行，含攻击队列、音乐、教程、监狱缓存；`MinionController` 继承 `Player` 叠加在 `Monster` 之上。自研应把“命令输入”与“单位 AI”分离为两个系统。
- **单一 `MonsterAI` 工厂靠权重表拼装**：新增行为要同时改工厂表、权重单调性、`CHECK(winner>0)`；不如数据驱动行为列表。
- **`Random` 全局单例**：`Random.get/roll/chance` 是全局 `RandomGen`（`util.h`），所有 AI 决策共享同一 RNG；存档/回放确定性依赖固定调用顺序——一旦在某处插入一次 `Random.roll`，所有后续随机序列偏移，旧存档回放不一致 [推断，KeeperRL 通过 `Random` 序列化种子处理]。
- **`Fighter` 的 `chaseFreeze` 与 `lastSeen` 用 `GlobalTime`**：跨模型/暂停时全局时间与局部时间混用，易出时区 bug。
- **`CollectiveConfig` 用布尔 getter 拼 KEEPER/VILLAGE 差异**（`collective_config.cpp:136-183`）：10+ 个 `getX()` 返回值随类型切换；迁移用策略/组合。

---

## 8. 未验证项、不确定性与核对清单

### 8.1 明确未验证 / 存疑

1. `Immigration::update` 的 `available[idCnt]`（`immigration.cpp:675-676`）是否真会越界——取决于 `idCnt` 的来源（`Immigration::getImmigrantChance` 遍历的组索引）；本文标 [推断]，需读 `immigration.cpp:545-585, 652-681` 全段确认。
2. `Player::pickUp/drop` 注释 `spendTime`（`creature.cpp:724, 744`）是否为有意设计；未查 git blame。
3. `Game::considerAllianceAttack` 中 `return` 的语义（`game.cpp:901-925`）——是“全体必须就绪”还是误写；未查提交历史。
4. `VillageControl::onRansomPaid` 取消所有队伍是否会导致无关队伍被召回——取决于“是否同一村庄同时只能有一个攻击队”的设计；未验证。
5. `Level::tick` 屋顶传播是否仅在挖掘/破坏后需要（`level.cpp:617-637`）——未验证是否已有增量标记。
6. `Campaign::refreshInfluencePos` 里噪声表的固定种子 2134 是否会被 `CampaignBuilder` 的地图变化影响——`genNoiseMap` 的尺寸来自 `campaign` 的 `sites` 尺寸；若尺寸一致则结果一致。
7. `TaskMap::getPosition` 对多格任务的索引行为——未逐行确认 `addTask` 对空位置的处理。
8. `Creature::getVisibleCreatures` 中 `unknownAttackers` 是否绕过桶查询——未验证 `unknownAttackers` 的写入/查询全路径。
9. 数据表统计（`enemies.txt` 28 个 behaviour 等）由脚本按正则统计，可能与嵌套/宏定义有 ±1 偏差。
10. `Effect` 107 变体的完整清单与 `shouldAIApply` 对每个变体的具体返回值——只验证了模板与入口，未逐变体核对。

### 8.2 引用锚点抽样核对（写完后自查）

- `monster_ai.cpp:1224-1266`：`MonsterAI::makeMove` 评分/剪枝/物品拾取/`CHECK`。
- `monster_ai.cpp:384-413, 619-668, 557-601`：`Fighter` 决策/攻击分档/阵型。
- `monster_ai.cpp:811-1109`：`ByCollective`。
- `task_map.cpp:39-62, 64-114, 313-323`：`tick`/`getClosestTask`/`freeFromTask`。
- `village_behaviour.cpp:169-254`：触发器与 `getAttackProbability`。
- `village_control.cpp:185-217, 310-329, 413-463`：`launchAttack`/`considerCancellingAttack`/`update`。
- `campaign.cpp:192-215, 217-301`：侵略上限/影响圈。
- `external_enemies.cpp:25-60, 101-127`：波次生成/更新。
- `tribe.cpp:33-91, 102-154`：standing/外交/初始矩阵。
- `creature.cpp:1153-1221, 1630-1821`：属性/经验/攻击/受击。
- `collective.cpp:515-524, 616-664, 922-931, 1293-1377, 1517-1655`：更新/效率/建造/生产。
- `time_queue.cpp:195-232`：`getNextCreature`/`ExtendedTime`。
- `level.cpp:583-638`：`tick`（野怪/屋顶）。
- `game.cpp:388-409, 462-485, 901-925`：主循环/tick/联盟攻击。

### 8.3 结语（迁移视角的一句话总结）

KeeperRL 的 AI/生态子系统是“**效用行为栈 + 任务黑板 + 任务树 + 触发器式村庄侵略 + 全局事件总线 + 三层时钟**”的组合，优点是行为可组合、AI 与玩家共用同一套 `Task`/`Controller`、数据驱动程度高（creatures/enemies/buffs/spells/biomes/campaign 均可 mod）；缺点是生态本身很薄（无种群动力学、关系静态）、性能靠魔法常数与线性扫描硬扛、以及若干真实逻辑缺陷（`VillageControl` 循环提前 return、`Immigration` 的 `available` 越界风险、计数不重置等）。自研 WorldBox-like 应取其“任务黑板 + 触发器 + 小队任务树 + 意图协议”的骨架，重写调度/索引/效果系统，并补齐真正的生态反馈环与数据可配置性。
