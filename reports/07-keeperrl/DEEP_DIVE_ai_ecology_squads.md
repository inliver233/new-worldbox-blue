# KeeperRL 专项深挖：个体 AI、任务调度、小队编成与敌对生态

> 对象：`repos/07-keeperrl`（commit `95d2be4e97db2243210a71918e36a533ad94dcd1`）。本文是独立专项文档，不改动主报告 `REPORT.md`。凡与主报告重合处只做一行引用，重点补充主报告未展开的源码级细节、精确参数、字段表与坏味道证据。
> 证据口径：所有 `路径:行号` 均来自本仓库实际源码；推断/归纳一律标 `[推断]` 或 `[归纳]`；未查证的猜测不写。本文精读的核心文件约 50 个（含全文与分段精读），清单见 §0.2。

## 0. 定位、方法与术语纠偏

### 0.1 与主报告的分工

主报告 §2（时间调度）、§4（实体/AI/任务）、§5（宏观）、§16（属性/装备/身体）已给出机制概览与若干锚点。本文的增量是：

1. **个体 AI 的完整行为族谱**：`MonsterAI`/`Behaviour` 的每个子类、评分与剪枝精确规则、`Fighter` 的距离分档决策表、`ByCollective` 的九步首命链与活动状态机。
2. **任务系统的一手细节**：`Task` 的 3 值 `TaskPerformResult` 语义、40 个 `Task` 子类的职责矩阵、`TaskMap` 的 12 个索引与一致性不变量、`getClosestTask` 的抢任务条件、50 tick 冷却。
3. **敌对生态**：`VillageBehaviour` 13 种触发器公式、`VillageControl` 的完整 update 顺序与 4 条隐蔽缺陷、`CollectiveTeams` 结构、`ExternalEnemies` 波次生成、`Campaign` 影响圈/侵略上限算法、`Tribe` 外交的真实边界（基本是静态的）、野怪生成与“生态平衡”的真实程度。
4. **时间与调度**：`TimeQueue` 分桶与玩家优先的精确条件、`Model::tick` 五阶段、`Collective::tick` 的随机分帧节流表、暂停/离屏模型的推进规则、延迟任务的 7 种实现。
5. **地牢/Z 层、建造/挖掘、生产/资源、装备/Buff/技能**：Z 层屋顶传播、建造预算与债务、`Workshops` 的 0.15 生产率、`MinionEquipment` 自动分配算法、`LastingEffect`(61) 与数据 Buff(76+) 双轨、`Effect`(107 变体) 的 AI 意图协议、`Spell`/`SpellMap` 升级链。
6. **可迁移模式与避坑清单**：面向自研 WorldBox-like 的接口级设计建议，以及带行号的 30+ 条坏味道。

### 0.2 术语纠偏：三个“查无此物”的名字

主进程任务书中出现的几个符号在本版本仓库里**并不存在**，阅读前必须纠偏，否则会搜不到、写错：

| 任务书用词 | 本仓库实际对应物 | 证据 |
|---|---|---|
| `EventTrigger` | 没有名为 `EventTrigger` 的类。有两套“触发”：① 数据驱动的事件总线 `GameEvent`（24 种）+ `EventGenerator`/`EventListener` 同步广播；② 村庄侵略触发器 `AttackTrigger`（13 种变体）+ `TriggerInfo` | `grep -rn "EventTrigger"` 无命中；`game_event.h:120-147`；`attack_trigger.h:45-75`；`event_generator.cpp:5-9` |
| `Invasion` / `Retreat` | 没有 `Invasion`/`Retreat` 类。侵略 = `VillageControl::launchAttack` + `Task::attackCreatures`/`killFighters`/`stealFrom`/`campAndSpawn`/`duelTask`/`allianceAttack`；撤退 = `TeamOrder::FLEE` + `VillageControl::considerCancellingAttack` + `Creature::CombatIntentInfo::Type::RETREAT` + `Fighter::getPanicMove` | `village_control.cpp:185-217`、`310-329`；`team_order.h:4-7`；`creature.h:308`；`monster_ai.cpp:415-425` |
| `collectCreatures` | 无此函数。每 tick 的全生物遍历是 `TimeQueue::getAllCreatures()`；按矩形查询是 `Level::getAllCreatures(Rectangle)`（走 `CreatureBucketMap`） | `time_queue.cpp:191-193`；`level.cpp:423-433` |
| `Team` | 实体是 `CollectiveTeams`（`map<TeamId, TeamInfo>`），`TeamId` 是自增整数别名 | `collective_teams.h:23-57` |
| `Settlement` | 数据实体是 `SettlementInfo`；运行时是 `Collective` + `VillageControl` + `Immigration` 组合 | `settlement_info.h:76-123`；`enemy_factory.cpp:36-51` |
| `Modifier` | 没有独立 `Modifier` 类。属性修饰来自 5 条分散渠道：`Item::getModifier`（物品）、`Item` 的 `specialModifiers`、`CreatureAttributes::specialAttr`、`BuffInfo` 的 `defenseMultiplier/modifyDamageAttr/efficiencyMultiplier/specialAttr`、`LastingEffects` 的硬编码 bonus | `creature.cpp:1153-1194`、`1618-1628`；`item.h:97-100`；`buff_info.h:30-56` |

### 0.3 本文精读的核心文件（节选，约 50 个）

`creature.h/.cpp`、`monster.h/.cpp`、`monster_ai.h/.cpp`、`controller.h/.cpp`、`move_info.h/.cpp`、`creature_action.h`、`task.h/.cpp`、`task_map.h/.cpp`、`collective.h/.cpp`、`collective_config.h/.cpp`、`collective_control.h/.cpp`、`collective_teams.h/.cpp`、`team_order.h/.cpp`、`village_control.h/.cpp`、`village_behaviour.h/.cpp`、`attack_trigger.h`、`attack_behaviour.h`、`collective_attack.h/.cpp`、`external_enemies.h/.cpp`、`tribe.h/.cpp`、`campaign.h/.cpp`、`campaign_builder.cpp`、`model_builder.cpp`、`zlevel.cpp`、`enemy_info.h`、`enemy_factory.cpp`、`immigration.h/.cpp`、`shortest_path.h/.cpp`、`field_of_view.h/.cpp`、`vision.h/.cpp`、`sectors.h/.cpp`、`level.h/.cpp`、`position.cpp`（寻路/连通性段）、`time_queue.h/.cpp`、`model.h/.cpp`、`game.h/.cpp`、`main_loop.cpp`、`creature_attributes.h/.cpp`、`lasting_effect.h/.cpp`、`buff_info.h/.cpp`、`effect.h/.cpp`、`effect_type.h`、`spell.h/.cpp`、`spell_map.cpp`、`equipment.h`、`minion_equipment.h/.cpp`、`workshops.h/.cpp`、`construction_map.h/.cpp`、`minion_activity.h/.cpp`、`minion_activity_map.h/.cpp`、`territory.h/.cpp`、`known_tiles.h/.cpp`、`zones.h/.cpp`、`content_factory.h/.cpp`、`player.h/.cpp`（相关段）、`player_control.cpp`（队伍/攻击/事件段）、`warlord_controller.cpp`、`tile_gas.cpp`、`data_free/game_config/{attributes,buffs,enemies,biomes,campaign_villains,campaign_info,immigration,spells,world_maps}.txt`。

---

## 1. 个体 AI 与任务系统

### 1.1 从主循环到一次行动的完整调用链

```text
MainLoop::playGame (main_loop.cpp:273-356)
  └─ Game::update(timeDiff, endTime) (game.cpp:388-409)
       ├─ updateInput() → 玩家输入
       ├─ while (currentTime >= lastTick+1) Game::tick(GlobalTime) (game.cpp:396-402)
       │     ├─ updateSunlightMovement() (game.cpp:478)
       │     ├─ for col: col->update(currentlyActive) (game.cpp:480-483) → 队伍经验/leader 外观/VillageControl::update/Immigration
       │     └─ considerAllianceAttack() (game.cpp:484)
       └─ Game::updateModel(currentModel, localTime[id]+timeDiff, endTime) (game.cpp:404, 427-443)
            └─ Model::update(totalTime) (model.cpp:116-141)
                 ├─ timeQueue->getNextCreature(totalTime) (time_queue.cpp:195-216)
                 ├─ while (totalTime > lastTick) { lastTick += 1; Model::tick(lastTick); } (model.cpp:125-128)
                 │     ├─ ① for c in timeQueue: c->tick() (model.cpp:144-146)
                 │     ├─ ② for l in levels: l->tick() (model.cpp:147-148)
                 │     ├─ ③ for col in collectives: col->tick() (model.cpp:149-150)
                 │     ├─ ④ 重建 level->territory 表（PLAYER 领地不可覆盖）(model.cpp:151-159)
                 │     ├─ ⑤ externalEnemies->update(groundLevel, time) (model.cpp:160-161)
                 │     └─ stairNavigation.clear() (model.cpp:162)
                 └─ creature->makeMove() (model.cpp:132)
                      └─ Creature::makeMove() (creature.cpp:588-607)
                           ├─ vision->update(this, time)
                           ├─ if (LastingEffects::doesntMove(this)) { controller->sleeping(); spendTime(); return; }
                           ├─ controller = controllerStack.back() 的 shared_ptr 保活
                           ├─ controller->makeMove()   // Monster::makeMove → MonsterAI::makeMove
                           ├─ updateViewObject(factory); unknownAttackers.clear(); vision->update
```

`Monster::makeMove()` 先尝试 `dragTask`（玩家拖拽的临时任务），成功执行则直接 `perform` 并返回；否则 `monsterAI->makeMove()`（`monster.cpp:39-50`）。`MonsterAI::makeMove()` 依次求值行为栈，选最高分 `MoveInfo`，最后 `winner.getMove().perform(creature)`（`monster_ai.cpp:1224-1266`）。`CreatureAction` 是 `function<void(Creature*)>` + 失败文案（`creature_action.h:8-25`），`perform` 时才真正改状态；`prepend/append` 用于组合（例如攻击后追加 `addCombatIntent`）。

**关键设计**：AI 决策是纯函数式的“先构造动作、后执行”，所有 `Creature::move/attack/equip/...` 只做合法性检查并返回 `CreatureAction`；时间只在 `perform` 回调里由 `spendTime` 推进。这样 `Task::getMove`、`Fighter`、`ByCollective` 可以自由地“试算多个候选动作”而不产生副作用。代价是每个动作都分配 `std::function` 和捕获闭包。

### 1.2 Controller 家族与控制器栈

`Controller` 是纯虚基类（`controller.h:30-56`），关键接口：

- `makeMove()`：一次行动；`sleeping()`：无法行动时被调用（默认空）；`onKilled(Creature* attacker)`、`onItemsGiven(items, from)`、`grantWish`、`setDragTask/getDragTask`、`dontReplaceInCollective()`。
- 字段只有一个 `Creature* creature`（`controller.h:53`）。

实现者（全仓）：

| 类 | 位置 | 行为 |
|---|---|---|
| `Player` | `player.h:42` | 人类输入；带 `MapMemory`、`MessageBuffer`、`VisibilityMap`、`UnknownLocations`、`Tutorial`；`makeMove()` 先更新视野/记忆/渲染再 `getView()->getAction()`（`player.cpp:679-820`） |
| `MinionController : Player` | `minion_controller.cpp:27` | 玩家附身单个仆从时叠在 `Monster` 之上；支持 `TOGGLE_CONTROL_MODE`（全队接管）、`TEAM_MEMBER_ACTION`、`TOGGLE_TEAM_ORDER`、`ABSORB` |
| `WarlordController : Player` | `warlord_controller.cpp:25` | 快速战斗模式（Quick Map）的队长控制；监听 `CreatureKilled` 自动从 `team` 移除；阵亡后弹出“选新队长” |
| `Monster` | `monster.h:25`、`monster.cpp:32-69` | 包装 `MonsterAI`，持有可选 `dragTask` |
| `DoNothingController` | `controller.h:60-76` | `makeMove()` 只 `wait()`；死亡后被 `dieWithAttacker` 换上（`creature.cpp:2082`） |
| 局部控制器 | `creature_factory.cpp:63,200,355,494` | `BoulderController`、`SokobanController`、`KrakenController`、`ShopkeeperController`、`IllusionController` 等继承 `Monster` 覆写 `makeMove` |

控制器栈：`Creature::controllerStack` 是 `vector<PController>`（`creature.h:404`），`getController()` 返回栈顶（`creature.cpp:568-573`），`pushController/popController/setController` 见 `creature.cpp:289-322`。玩家附身仆从就是 `pushController(MinionController)`；`leaveControl` 时 `popController()`（`player_control.cpp:367-397`）。`Monster::makeMove` 中的 `dragTask` 绕过 `MonsterAI`，用于“玩家拖动”或“调试命令”。

### 1.3 MonsterAI 效用行为栈与工厂装配表

`MonsterAI` 字段只有 `vector<PBehaviour> behaviours`、`vector<int> weights`、`Creature* creature`、`bool pickItems`（`monster_ai.h:33-49`）。`Behaviour` 基类（`monster_ai.cpp:60-79`）提供：

- `getMove()` 默认 `NoMove`；`onAttacked(attacker)`；`itemValue(Item*)`（物品对行为的价值）；
- `getClosestCreature()`：在 `getVisibleCreatures()` 里找最近者（`monster_ai.cpp:89-102`）；
- `getBestWeapon()`：按 `item->getModifier(AttrType("DAMAGE"))` 取最大武器（`104-113`）；
- `tryEffect<Effect>()`：先遍历 `spellMap->getAvailable(creature)` 找含该 Effect 的法术并 `castSpell`，再找背包里含该 Effect 且 `applyTime <= maxTurns` 的物品（`116-127`）；
- `addCombatIntent(attacked, type)`：若对方能看到自己则双向记录（`129-133`）。

**评分算法**（`monster_ai.cpp:1224-1266`）逐行语义：

1. 对每个 behaviour `i` 调 `getMove()`；`value = clamp(value, 0, 1) * weights[i]`；把 `MoveInfo` 加入 `moves`。
2. **权重必须单调不增**：`CHECK(weights[i] >= weights[i + 1])`（1233 行）——这是运行时断言，不是编译期约束。若 `i < n-1` 且 `moves.back().getValue() > weights[i+1]`，则 `skipNextMoves = true` 并跳出循环（后续低权重行为根本不求值）。这是“**支配剪枝**”：一个高分动作可以直接封杀后面所有低权重行为。
3. 若 `pickItems` 为真，**在每一轮行为求值后**都把当前格可拾取物 `Item::stackItems(...)` 逐个生成 `pickUp(stack)` 动作，分值 `behaviour[i]->itemValue(item) * weights[i]`（1237-1242）。注意这是 O(行为数 × 物品堆数) 的重复构造（见 §7 坏味道）。
4. 取 `moves` 中最大值为 `winner`；`CHECK(winner.getValue() > 0)`（1261）——因此每个工厂必须保证至少有一个正分兜底行为（`Rest`/`Wait`/`MoveRandomly` 都给 0.1~0.0001 的正分）。
5. `winner.getMove().perform(creature)`。

`MoveInfo` 的构造：`MoveInfo(double val, CreatureAction m)` 在 `m` 无效时把 value 置 0（`move_info.cpp:4-6`）；`orWait()` 在无动作时返回 `{1.0, wait()}`（`move_info.cpp:27-32`）。

**MonsterAIFactory 工厂全表**（`monster_ai.cpp:1275-1390`）：

| 工厂 | 行为（权重） | pickItems | 使用场景（调用点） |
|---|---|---|---|
| `monster()` | AvoidFire(10), EffectsAI(5), Fighter(3), GoldLust(1), MoveRandomly(1) | true | 野生怪、地牢散怪、竞技场（`creature_factory.cpp:166,193,952` 等） |
| `collective(col)` | AvoidFire(10), AdoxieSacrifice(9), EffectsAI(6, col), ByCollective(2), ChooseRandom(Rest(3)/MoveRandomly(1))(1) | false | 所有集体成员（`collective.cpp:189`、`immigration.cpp:557,561,638`） |
| `stayInLocation(area, moveRandomly)` | AvoidFire(10), EffectsAI(5), Fighter(3), GoldLust(1), GuardArea(1), MoveRandomly 或 Wait(1) | true | 商店/守卫区域（`creature_factory.cpp:494`） |
| `singleTask(task, chaseEnemies=true)` | EffectsAI(6), Fighter 或 FighterStandGround(5), SingleTask(2), ChooseRandom(Rest/MoveRandomly)(1) | true | 外部波次、被放逐者、逃狱囚犯、召唤/巢穴攻击者（`external_enemies.cpp:118`、`collective.cpp:245,546`、`task.cpp:888`） |
| `wildlifeNonPredator()` | Wildlife(6), FighterStandGround(5), MoveRandomly(1) | true（默认） | 生物群系野生动物（`level.cpp:607`） |
| `idle()` | Rest(1) | true | 石球、Sokoban、幻象等（`creature_factory.cpp:63,200`） |
| `scavengerBird()` | BirdFlyAway(3)(maxDist=3), MoveRandomly(1) | true | 食腐鸟（`item_type.cpp:142`） |
| `summoned(leader)` | Summoned(6), AvoidFire(5), EffectsAI(4), Fighter(3), MoveRandomly(1), GoldLust(1) | true | `Effect::summon`（`effect.cpp:112`） |
| `warlord(team, orders)` | WarlordBehaviour(6), AvoidFire(5), EffectsAI(4), MoveRandomly(1), GoldLust(1) | true | Quick Map 玩家战队（`model.cpp:424`） |

### 1.4 行为（Behaviour）族谱逐类精读

`Behaviour` 子类全部注册在 `monster_ai.cpp:1198-1215`（`REGISTER_TYPE`，用于存档反序列化）。下表给出每个子类的策略与隐藏条件：

| Behaviour | 行号 | 核心逻辑 | 备注 / 陷阱 |
|---|---|---|---|
| `EffectsAI` | 145-229 | 遍历可用法术 `spell->getAIMove`；遍历背包物品：对自己 `shouldAIApply` >0 就 `applyItem`，对相邻友军 `shouldAIApply` >0 且对方没有同类物品就 `give`；对可见敌人计算投掷弹道（`drawLine` + `isObstructed` + `shouldAIChase`）后 `throwItem`；返回 `ret.withValue(1.0)` | 若 `CIVILIAN` 状态则不使用物品（防工人吃掉搬运物）；`canUseItem` 要求 `minionEquipment.isOwner(item, creature)` |
| `Rest` | 231-241 | `{0.1, wait()}` | 兜底 |
| `MoveRandomly` | 243-294 | 50% 概率原地等待；在 `neighbors8(Random)` 找未访问（`deque` 记忆最近 3 格）可走格；10% 概率 `pet(other)`；全失败则 wait | `memSize = 3`（293）；低权重噪声 |
| `BirdFlyAway` | 296-313 | 1/15 概率或最近敌人 < maxDist 时 `flyAway()` | 权重 2 或 3 |
| `GoldLust` | 315-328 | 对 `ItemClass::GOLD` 的 `itemValue = 1` | 与 `pickItems` 配合，让怪物主动捡金 |
| `Wildlife` | 330-350 | 取最近可见生物：距离 1 则攻击；距离 <7 则 `moveAway(other, other->isPlayer())` 并记录 `RETREAT` 意图 | 注释明确“pathfinding 很贵，只在躲玩家时启用”；草食动物也会对最近生物攻击 |
| `AdoxieSacrifice` | 352-374 | 对 `BLIND && IMMOBILE` 的生物沿 8 方向 `push` | 特定彩蛋 |
| `Fighter` | 376-694 | 见 §1.5 | 最复杂 |
| `FighterStandGround` | 696-710 | 复用 `Fighter::getMove(false)`（不追击） | 远程/守家 |
| `GuardTarget` | 712-735 | `dist<=minDist` 不动；否则权重 `pow((dist-minDist)/(maxDist-minDist), 1.5)` 追目标 | 被 `Summoned` 继承 |
| `GuardArea` | 737-769 | 若不在本层或不在 `area` 集合，找邻格或 `moveTowards(Random.choose(area))` | 记忆 `myLevel`，跨层会拉回 |
| `Wait` | 771-781 | `{1.0, wait()}` | 权重 1 |
| `Summoned` | 783-809 | 目标死亡/眩晕/囚禁则自杀；否则 `GuardTarget(1,3)`，距离 <7 权重 0.3 否则 0.5 | 目标引用是裸指针 |
| `ByCollective` | 811-1109 | 见 §1.6 | 所有集体成员的核心 |
| `WarlordBehaviour` | 1111-1132 | `fighter->getMove(orders->isEmpty())`；若 `STAND_GROUND` 或 fighterMove 分值 >0.1 则 `orWait`；否则 `moveTowards(team[0])` | 与 `WarlordController` 共享 `team`/`orders` 的 `shared_ptr` |
| `ChooseRandom` | 1134-1149 | 按权重 `Random.get(weights)` 随机选一个子行为 | 用 `Random.get(weights)` 加权（`util.h:884`） |
| `SingleTask` | 1151-1164 | 直接 `task->getMove(creature)` | 任务完成前一直返回 |
| `AvoidFire` | 1166-1196 | 脚下着火且无 `FIRE_IMMUNITY` 时随机移动到不燃格（不行则 `forceMove`）；`ON_FIRE` 时在 7 格矩形找最近水体 `moveTowards(..., requireStepOnTile)` | 权重最高 10，压过一切 |

### 1.5 Fighter 的战斗决策树（精读）

入口 `Fighter::getMove(bool chase)`（`monster_ai.cpp:384-413`）：

1. `getClosestEnemy()`（`creature.cpp:2990-3005`）：遍历 `getVisibleEnemies()`，跳过 `dontChase()`（野生动物族或 `attributes->noChase`）且距离≠1 者、`STUNNED` 者；`meleeOnly` 时还要求 `other->shouldAIAttack(this)`。
2. `chaseThisEnemy = chase && creature->shouldAIChase(other)`。`shouldAIChase`（`creature.cpp:2857-2860`）= 有 `getFirstWeapon()` 且 `getBestAttack().value < 5 * enemy->getBestAttack().value`——**面对攻击力 5 倍以上的敌人不追**。
3. 若 `!shouldAIAttack(other)`：先算可用法术里 `range>1 && shouldAIApply>0` 的 `minSpellRange`；若 `dist < 7 && chase`：`minSpellRange >= dist` 时先试 `getPanicMove`（`tryEffect<Effects::Escape>()` 或 `moveAway(other, true)` 并记录 `RETREAT` 与 `lastSeen{PANIC}`），否则 `getAttackMove(other, chaseThisEnemy)`；若有进攻法术且 chase，则 `getAttackMove`；否则 `NoMove`。
4. 若 `shouldAIAttack(other)`：直接 `getAttackMove(other, chaseThisEnemy)`。
5. 无可见敌人且 `chase`：`getLastSeenMove()`——20 秒内的 `lastSeen`：ATTACK 型则 `moveTowards(lastSeen->pos)`（0.5 分）；PANIC 型且距 <4 则继续 `moveAway`；超时/跨层/到点即清空（`monster_ai.cpp:427-445`）。

`shouldAIAttack(other)`（`creature.cpp:2849-2855`）：`PANIC` 或 `CIVILIAN` 一律 false；否则 `doesntMove(other)` 或 `attributes->getAIType() == AIType::MELEE` 或 `getDefaultWeaponDamage() > other->getDefaultWeaponDamage()`。`AIType` 只有 `MELEE/RANGED` 两个枚举（`ai_type.h:4`），数据文件里绝大多数怪物是 MELEE，因此“近战怪对任何人都会打”。

`getAttackMove(other, chase)`（`monster_ai.cpp:619-668`）按距离分档：

| 条件 | 动作 | 备注 |
|---|---|---|
| `fighterPosition == HEALER` | `chase = false` | 治疗者不追 |
| `chase` 且 `considerFormationMove(fighterPosition)` 命中 | 按阵型移动/等待/后撤 | 见下 |
| `other->isBoulder()` | `NoMove` | 不攻击石球 |
| `considerEquippingWeapon(other, distance)` | 空手且有更好武器 → `equip`，分值 `3.0/(2.0+distance)` | 只对人形 |
| `distance == 1` 且 `considerCircularBlast()` | 周围敌人 ≥3 时放 `Effects::CircularBlast` | 447-458 |
| `distance > 1` 且 `chase && !other->dontChase() && !isChaseFrozen(other)` | `moveTowards(other->getPosition())`；`distance < 20` 时返回分值 `max(0, 1 - distance/20)`，并记录 `lastSeen{ATTACK}` 与 `chaseFreeze[other] = (t+20, t+20)` | `chaseFreeze` 是 `EntityMap<Creature, pair<GlobalTime,GlobalTime>>`（687），`isChaseFrozen` 为 `first <= now <= second`（689-693）。**每追一次强制冷却 20 tick 再追**，防无限追击/抖动；`distance >= 20` 直接 NoMove |
| `distance == 2` 且 `considerBreakingChokePoint(other)` | 若自己与敌人之间有“己方夹在中间”的窄口，找可破坏的邻格 `destroy`；若有友军夹在中间则先试 `DestroyWalls` 法术 | 471-500；`isChokePoint1/2` 判断两侧不可通行（502-512） |
| `distance == 1` | `attack(other)`，分值 1.0，prepend `addCombatIntent(ATTACK)` | |

**阵型**（`FighterPosition { MELEE, HEALER, RANGED }`，514-518）：

- `getFighterPosition()`（603-617）：有 `Effects::Heal` 法术 → HEALER；否则有远程武器且 `RANGED_DAMAGE >= DAMAGE` → RANGED；但只有在**看到友军里有人 `DAMAGE` 比自己高**时才保持 HEALER/RANGED，否则退回 MELEE（保证最肉的人顶前面）。
- `considerFormationMove(position)`（557-601）：仅当 `LastingEffects::obeysFormation(creature, other)` 且有脑（`hasBrain`）才生效。`getEnemyDistance = dist8 - (shouldAIAttack? 0 : 2)`。HEALER 先 `getHealerFormationMove`（找受伤 <0.7 友军的安全邻格，`520-548`）；非 MELEE：距离 1 时 `moveAway` + `RETREAT`，距离 2 时 `wait`；距离 <2 不移动；非 choke point 时若“有友军在更前面、且没有友军在更后面”则 `wait`（让前排先上）；判断“友军是否这回合会行动”用 `timeQueue->willMoveThisTurn(ally)`（`time_queue.cpp:147-151`）。
- 治疗者 `getHealerFormationMove` 用 `getHealingPosition` 选目标邻格中 8 邻域无敌人的安全格。

**其他 Fighter 细节**：`considerCircularBlast` 只在相邻敌人 ≥3 时用；`lastSeen` 的 `getLastSeen()` 在目标不在本层时自动清空（`monster_ai.cpp:682-686`）；`chaseFreeze` 不清空（会随目标数量增长，见 §7）。

### 1.6 仆从的九步首命链与活动状态机（ByCollective）

`ByCollective::getMove()`（`monster_ai.cpp:1085-1101`）是固定优先级瀑布，先命中先返回：

1. 若被骑（`getRider()`）→ 直接 `getFighterMove()`；
2. `considerHealingActivity()`（1050-1071）：1/5 概率且（领地内或配置允许）且受伤且无 POISON 且当前活动不是 `SLEEP` → `freeFromTask` + `setMinionActivity(SLEEP)`；
3. 然后依次：`equipOwnedItems` → `getFighterMove` → `steedOrRider` → `followTeamLeader` → `priorityTask` → `goToAlarm` → `normalTask` → `newEquipmentTask` → `newStandardTask`。

各步要点：

- **`equipOwnedItems`**（904-915）：只穿 `minionEquipment.isOwner(it, creature)` 且 `canEquipIfEmptySlot` 的装备；若身上有“非自己所有”的已装备物则先 `unequip`。
- **`getFighterMove`**（841-849）：若在活跃队伍中且队令含 `FLEE` 或 `STAND_GROUND`，用 `fighter->getMove(false)`（不追），否则 `getMove(true)`。
- **`steedOrRider`**（869-882）：`RIDER` 且有 `STEEDS_EQUIPMENT_GROUP` 权限，在 `riderNeedsSteed`（体型 SMALL、在领地外、或配置 `alwaysMountSteeds`）时走向配对坐骑并 `mount`；`STEED` 时若骑手需要则走向骑手。`riderShouldDismount` 在坐骑不属于本集体、或（不需要坐骑且周围没有可离开领地的格子）时为真。
- **`followTeamLeader`**（884-902）：有活跃队伍且无 `STAND_GROUND` 时，非队长若与队长不在同模型则不动作；距离 >1 则 `moveTowards(leader)`（队长在异层且 `level->aiFollows` 为真时也跟），否则 `wait`。
- **`priorityTask`**（816-831）：若自己有 priority 任务（`taskMap.getTask(creature)` 且 `isPriorityTask`）→ 直接 `task->getMove(creature).orWait()`；否则遍历 `ENUM_ALL(MinionActivity)`，对 `isAvailable` 的活动用 `getClosestTask(creature, activity, /*priorityOnly=*/true, collective)` 抢一个优先任务并 `freeFromTask` + `takeTask`。
- **`goToAlarm`**（1017-1023）：`FIGHTER` 且 `alarmInfo.finishTime > globalTime` → `moveTowards(alarmInfo.position)`，1.0 分。
- **`normalTask`**（1025-1029）：若 `taskMap.getTask(creature)` 存在 → `task->getMove(creature).orWait()`。
- **`newEquipmentTask`**（926-951, 1031-1038）：`usesEquipment(creature)` 时以 `getEquipmentAutoAssignFreq()`（人口 <10→5、<50→10、否则 40，917-924）概率调 `autoAssignEquipment(creature)`；然后扫描 `getAllStoragePositions()` 里属于自己（`isOwner`）且可携带的 `MINION_EQUIPMENT` 物品：可装备的生成 `pickAndEquipItem(v, item)`，消耗品打包成 `pickUpItem(v, consumables)`，组成 `Task::chain` 返回。
- **`newStandardTask`**（1040-1048）：`LastingEffects::cantPerformTasks(creature)` 时直接 `NoMove`；否则 `getStandardTask()` 成功就 `getMove`，失败就 `creature->wait()`（1.0 分兜底）。

**`getStandardTask()` 状态机**（`monster_ai.cpp:978-1015`）：

1. 取当前活动 `current = collective->getCurrentActivity(creature)`（缺省 `IDLE`，`collective.cpp:337-340`）。
2. 若 `current.activity == IDLE` 或 `!collective->isActivityGood(creature, current.activity)`：`setMinionActivity(IDLE)`，再 `setRandomTask()`（953-973）：遍历全部 34 个 `MinionActivity`，筛 `canChooseRandomly && isActivityGoodAssumingHaveTasks`；收集两类候选——已有任务或 IDLE（task 为空）与 `getMinionActivities().generate(...)` 返回非空的生成任务；`Random.choose(goodTasks)` 选一个并 `setMinionActivity`（若是 `PREACHING` 记录 `lastMass`）。
3. 重取 `current`；若 `current.finishTime < localTime` → 重置为 `IDLE`。
4. 依次尝试：`generateDropTask`（非 `HAULING` 且背包里有不属于自己的物品时生成 `dropItems`）→ `MinionActivities::getExisting`（在 `TaskMap` 里找同活动最近任务，`taskMap.takeTask`）→ `generate(activity)` 新建 → 返回 `nullptr`。

**活动可用性与时长**：

- `MinionActivityMap::isAvailable`（`minion_activity_map.cpp:62-151`）逐活动判定：`TRAIN` 要求 `DAMAGE` 未练满且非囚犯；`STUDY` 要求 `SPELL_DAMAGE` 未满；`ARCHERY` 还要有远程武器；`CRAFT` 要求 `workshopInfo` 里任一工坊的 `attr > 0`；`SLEEP` 要求不免疫睡眠且无 POISON；`EAT` 要求非囚犯；`RITUAL` 要求 `canPerformRituals` 且非 WORKER；`GUARDING1/2/3` 要求 FIGHTER；`COPULATE/CROPS/SPIDER/EXPLORE*/DISTILLATION/PREACHING` 要求对应 BuffId 技能；`CONSTRUCTION/WORKING/HAULING` 要求 WORKER 且能拾取物品；`DIGGING` 要求 `DIGGING>0`；`MINION_ABUSE` 要求 LEADER 且是玩家集体；`CONFESSION` 要求 `SINNED/MORTAL_SINNED`。
- 锁：`MinionActivityMap` 持 `EnumSet<MinionActivity> locked`；`isActivityGroupLocked` 额外按 `MinionGroupName`/`AutomatonGroupNames` 与 `groupLockedAcitivities` 异或；`GUARDING1/2/3` 是 auto-locked（需显式开），`IDLE` 不能锁。
- 时长（`minion_activity.cpp:389-411`）：`IDLE/COPULATE/BE_WHIPPED/BE_TORTURED/CONFESSION/SLEEP` = 100 tick；`EAT/MINION_ABUSE` = 30±10；`RITUAL` = 150；`HEARING_CONFESSION` = 50；`PREACHING/MASS` = 300；其余默认 `500 + Random(0..250)`。
- `MinionActivities::generate`（`minion_activity.cpp:261-387`）按 `CollectiveConfig::getActivityInfo(activity).type` 分派：`FURNITURE` → 收集所有已建家具位置（`getAllPositions` 过滤可导航/宿舍优先，148-178）→ `Task::applySquare(collective, squares, info.searchType, APPLY)`；`ARCHERY` → `Task::archeryRange`；`EXPLORE*` → `getTileToExplore` + `Task::explore`；`IDLE` → 跳舞/夜里回室内 `stayIn`/`followLeader`/`idle`；`COPULATE` → `Task::copulate(..., 20)`；`CONFESSION` → 连续 `applySquare(CONFESSION)` + `wait(10)` + `activitySuccess`；`EAT` → `Task::eat(pigsty)`；`SPIDER` → `Task::spider`。`getActivityInfo` 的家具谓词在 `collective_config.cpp:281-368`（如 `TRAIN` 用 `getTrainingPredicate(DAMAGE)`，`SLEEP` 按 `getBedType(c)` 匹配床/棺材/笼子/马厩，`CRAFT` 的工坊空闲判定 `isIdle(col, skill)`）。

### 1.7 Task 体系、TaskMap 与抢任务算法

**Task 接口**（`task.h:43-132`、`task.cpp:66-118`）：

- `enum class TaskPerformResult { NEVER, YES, NOT_NOW }`（43）：`canPerform()` 只有 YES 才算可做；默认 `canPerformImpl` 返回 `canPerformByAnyone() ? YES : NOT_NOW`。
- `isBogus()`：任务“对象已失效”（如 `Construction::isBogus = !position.canConstruct(type)`，`task.cpp:127-129`）；`isDone()` = `isBogus() || done`（108-110）。
- `canTransfer()`：是否允许被别的生物“抢走”（`transfer` 构造参数，`Task(true)` 为可转移，如 `Construction/Destruction/Kill/PickUpItem`）。
- `cancel()`：任务被移除时的清理（`Destruction::cancel` 释放 `PositionMatching` 目标，234-237；`Chain::cancel` 级联取消未完成子任务，673-677）。
- `getPosition()` / `getStorageId(dropOnly)`：供 `TaskMap` 索引与搬运判定；`getViewId()` 用于 UI。

**Task 子类职责矩阵**（`task.cpp`，按行号）：

| 类（行） | 语义 / 关键参数 | 备注 |
|---|---|---|
| `Construction`(122-162) | 走到目标邻格 `construct(dir, type)`，回调 `onConstructed`；`isBogus=!canConstruct` | 需 `isConstructionReachable(position)` |
| `Destruction`(171-249) | `destroy(dir, action)`；`PositionMatching` 可指定站位匹配点；完成后 `onDestructed` | `canPerformByAnyone` 检查可达与匹配 |
| `EquipItem`(259-284) | 从装备里找 item 并 `equip` | |
| `GoToAnd`(322-366) | 先走到 `targets` 任一格（`chooseRandomClose`，`LAZY`），再委派 `task` | 常与 `ApplySquare` 组合 |
| `ApplySquare`(369-466) | 从 `(Position, FurnitureLayer)` 列表选最近可达格执行 `applySquare` 或 `wait`；`SearchType`：`LAZY`（不跳过占位生物）/`RANDOM_CLOSE`（最小距离+3 内随机）/`CONFESSION`（须相邻）；`invalidCount=5` 次失败后放弃 | 家具使用/训练/仪式/进食/忏悔的通用载体 |
| `ArcheryRange`(476-560) | 找射箭位（同层、可站、射程内目标、无友军挡线）；1/50 概率重置 `shootInfo`；1/3 概率 wait；用 `range>1 && !isEndOnly` 法术 `castSpell` | 目标来自 `targets` 列表 |
| `Kill`(564-607) | `execute/torture/disassemble`；`canPerformImpl`：目标是自己或自己受限移动则 NEVER | `WeakPointer<Creature>` |
| `Chain`(648-700) | 顺序执行；`canPerformImpl` 若后续任何子任务 NEVER 则整体 NEVER；`canTransfer` 只看当前子任务 | 组合子核心 |
| `Explore`(718-744) | 1/3 概率移动，距目标 <5 完成；失败 1/3 概率放弃 | |
| `AbuseMinion`(754-785) | 走到目标邻格 `whip` 后给 `SPEED 10_visible` | |
| `AttackCreatures`(795-823) | 依次 `moveTowards` 列表中未死生物 | **可见性判断被注释掉（807-809）→ 全知追踪** |
| `stealFrom`(831-845) | 遍历目标集体某资源的 storage 位置，生成 `pickUpItem` 链并 `Random.shuffle` | 资源不存在返回空 `PTask` |
| `CampAndSpawnTask`(849-911) | 在目标领地 `getStandardExtended()` 随机营地驻扎；`attackCountdown = Random.get(30,60)`；到点用 `CreatureList::generate(..., MonsterAIFactory::singleTask(Task::attackCreatures(target->getLeaders())))` 召唤 `attackTeam`；重复 `numAttacks` 次 | 召唤者死则 `cancel` 杀光 `attackTeam` |
| `KillFighters`(922-961) | 追踪目标集体 FIGHTER/LEADER，统计自己 kills 中命中 `targets` 的数量 ≥ `numCreatures` 完成 | 可见性判断同样被注释（930-931） |
| `ConsumeItem`(970-989) | wait 后移除背包匹配物品 | |
| `Copulate`(997-1035) | 目标须 SLEEP；相邻时 1/2 概率换位、`copulate` 重复 `numTurns=20` | |
| `Eat`(1081-1151) | 找有 FOOD 物品的 `positions`（猪圈）；能 `eat` 就吃；邻格有 farm animal 就攻击 | |
| `GoTo`(1160-1192) | 走到目标或相邻不可入格；`tryForever=false` 时不可达即完成 | `goToTryForever` 版本不因不可达而完成 |
| `Dance`(1204-1229) | 立即完成，向 `dancing.getTarget(c)` 移动并 1/10 概率放 MUSIC FX | |
| `StayIn`(1237-1279) | 在目标集合内随机游荡；1/15 概率完成（若在集合内） | 夜间回屋/放牧 |
| `Idle`(1288-1302) | 立即 `setDone` + `wait` | |
| `ActivitySuccess`(1310-1325) | 施加 `SetMinionActivity{IDLE}` Effect 并完成 | 把活动结束写成数据 Effect |
| `AlwaysDone`(1334-1375) | 包装任务，完成谓词为 `always()` → 永不完成 | `follow` 常用 |
| `Follow`(1387-1418) | 距目标 <3 时 1/15 概率随机走一步否则不动，否则 `moveTowards` | |
| `TransferTo`(1423-1458) | 走到 `game->getTransferPos(model, from)`，可转移时 `transferCreature`；序列化时重置 `target`（1445-1448） | 跨模型回归/转移 |
| `GoToAndWait`(1463-1517) | 到达后等待 `waitTime`；30 tick 内无法接近则放弃 | 守卫点用 `400_visible` |
| `WaitTask`(1525-1549) | 原地等待 `waitTime` | |
| `Whipping`(1557-1589) | 对 `TIED_UP` 目标 `whip` | |
| `DropItemsAnywhere`(1594-1611) | 立即丢指定物品并完成 | 放逐时用 |
| `DropItems`(1619-1701) | 走向 `StorageInfo` 或位置列表并丢物品；`isBogus` 检查物品是否已被拾起；`canPerformImpl` 要求持有物品 | `origin`/`pickedUpCreature` 协作 |
| `PickUpItem`(1714-1800) | 走到位置 `pickUp`；`tries=10`；`isBogus=!inventory.containsAnyOf(items)`；`canPerformImpl` 检查负重与可达 | 与 `DropItems` 共享 `dropTask` |
| `Spider`(1814-1853) | 在路径上放 `SPIDER_WEB`；有被缠绕敌人时去攻击位置 | |
| `WithTeam`(1858-1896) | 非队长：距队长 <10 时执行内部 task，否则 `moveTowards(leader)`；1/15 概率随机走一步；队长直接执行 | 队伍协同 |
| `AllianceTask`(1911-1936) | 若自己在敌方领地扩展 10 格内且仍有盟军队长未进入该区 → `wait()`；否则执行内部 task | 联盟同步 |
| `DuelTask`(1944-2025) | 状态机 `DuelState::INACTIVE/ACTIVE/CANCELLED`；队长进入目标区后调 `target->getControl()->acceptDuel(attackLeader)`；ACCEPT 时把 `conquerCondition` 改为 `KILL_LEADER`、给双方全员 `setDuel(..., timeout=now+500)`；`maxShowTime` 超时 → `YOU_ARE_A_COWARD`、改回 `KILL_FIGHTERS_AND_LEADER`、`CANCELLED`；ACTIVE 时非队长与敌队长保持 `minTeamDist=3` | `shared_ptr<DuelState>` 在两队任务间共享 |

**TaskMap 字段表**（`task_map.h:49-69`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `tasks` | `vector<PTask>` | 拥有所有任务对象（所有权） |
| `taskByCreature` / `creatureByTask` | `EntityMap<Creature,Task*>` / `EntityMap<Task,Creature*>` | 双向绑定；`CHECK` 两者 size 相等（`task_map.cpp:150,256`） |
| `positionMap` / `reversePositions` | `EntityMap<Task,Position>` / `HashMap<Position, vector<Task*>>` | 任务 ↔ 位置双向索引 |
| `taskById` | `EntityMap<Task, Task*>` | 按 `UniqueEntity<Task>::Id` 查（`removeTask(id)`、`getTask(id)`） |
| `taskByActivity` | `EnumMap<MinionActivity, vector<Task*>>` | 按活动分桶（`getClosestTask` 主扫描表） |
| `priorityTaskByActivity` | `EnumMap<MinionActivity, IndexedVector<Task*,Id>>` | 优先任务分桶（`priorityOnly` 时用） |
| `cantPerformByAnyone` | `EnumMap<MinionActivity, vector<Task*>>` | 当前无人可做（`canPerformByAnyone()==false`）的任务暂存区 |
| `activityByTask` | `EntityMap<Task, MinionActivity>` | 任务 → 活动 |
| `marked` / `highlight` | `HashMap<Position, Task*>` / `HashMap<Position, HighlightType>` | 玩家标记格（如挖掘/砍树高亮） |
| `completionCost` | `EntityMap<Task, CostInfo>` | 完成任务返还的资源（`addTaskCost` 预扣，见 §4.2） |
| `delayedTasks` | `EntityMap<Task, LocalTime>` | 被释放任务的可再取时间（50 tick 冷却） |
| `priorityTasks` | `EntitySet<Task>` | 优先任务集合 |

**`TaskMap::getClosestTask` 伪代码**（`task_map.cpp:64-114`）：

```
输入: creature, activity, priorityOnly, collective
1. 若背包里有物品的存储任务且 dropOnly 的 StorageId 匹配 → 记 storageDropTask（只接受同 StorageId 的任务）
2. 遍历 taskList = priorityOnly ? priorityTaskByActivity[activity] : taskByActivity[activity]:
   - 若存在 storageDropTask，任务 getStorageId(false) 必须等于它
   - task->canPerform(creature, movementType)  // 注意：每次调用都会执行任务自定义条件
   - pos = getPosition(task) 非空
   - 距离 dist = pos.dist8(creature->getPosition())
   - 拥有者 owner = getOwner(task)
   - 延迟 delayed = delayedTasks.getMaybe(task)
   - 接受条件：
       !task->isDone()
       && ( !owner
            || (task->canTransfer() && dist && pos.dist8(owner->getPosition()) > dist && dist <= 6) )
       && isBetter(task, dist)     // 优先任务 > 非优先；同级比距离
       && pos->canNavigateToOrNeighbor(creature->getPosition(), movementType)
       && (!delayed || *delayed < *creature->getLocalTime())
3. 返回最近/最优的 task（不做 takeTask，调用方再 takeTask）
```

- `isBetter`（73-84）：`priority` 优先，其次 `dist`（跨层/无距离按 10000）。
- `freeFromTask`（313-323）：若任务已完成或 `!canTransfer()` → `removeTask`；否则 `freeTask` 并把 `delayedTasks[task] = localTime + 50_visible`，防止刚被释放就被同一生物/别人立即抢回造成抖动。
- `TaskMap::tick()`（39-62）：先删 `isDone()`；然后遍历每个活动，把 `!canPerformByAnyone()` 的任务从 `taskByActivity`/`priorityTaskByActivity` 移到 `cantPerformByAnyone[activity]`；再反向检查 `cantPerformByAnyone`，恢复可做的任务回 `taskByActivity`。**注意**：这里只迁移 `canPerformByAnyone()` 为 false 的任务（如 `Destruction` 依赖可达/匹配），`canPerform(creature)` 为 NOT_NOW 的任务仍留在原桶里，由 `getClosestTask` 每轮过滤。
- `addTaskFor`（249-262）用 `CHECK(!previousTask)` 强制“一个生物最多一个任务”；`addTask`（264-272）要求位置已知。
- `markSquare`（197-203）同时写入 `marked`、`highlight`、`tasks` 并标脏渲染。
- 序列化（17-37）在**保存时**把 `cantPerformByAnyone` 合并回 `taskByActivity`，加载时重建 `priorityTaskByActivity`——序列化带副作用。

### 1.8 寻路、视野与空间查询

**寻路**（`shortest_path.h:27-122`、`shortest_path.cpp`）：

- `LevelShortestPath::makeShortestPath(from, movementType, to, mult)`（256-301）：
  - 取 `sectors = level->getSectors(movementType)` 与 `movementSectors = level->getSectors(movementType.setCanBuildBridge(false).setDestroyActions({}))`；
  - `entryFun(v)`：起点 1.0；不在 `sectors` → `infinity`；否则 `Position::getNavigationCost(movementType, movementSectors)`：`movementSectors` 内有生物 → 5.0，无 → 1.0；可拆墙 → `1 + strength/10`；可架桥且地面非己方 → 10；否则 ∞（`position.cpp:1158-1172`）。**“有生物占道”的格成本 5 倍**，让寻路自然绕开人流，减少互堵。
  - `directionsFun`：8 方向 + 若当前格有 `PORTAL` 用途家具且配对传送门在同层，追加“跳传送门”的边（`shortest_path.cpp:276-282`）。
  - 前向（`mult==0`）：`lengthFun = 2 * min(from.dist8(to) + 0.01*from.distD(to), dist1 + dist2)`，其中 `dist1/dist2` 是起点/终点到最近传送门的距离（286-294）。这是**近似 A* 启发式**（故意“次优但快”）。
  - 反向（`mult != 0`，用于逃跑 `moveAway` 的 `-1.5`）：先精确搜到 `revShortestLimit=15`（31），以 `mult*dist` 为初值反向搜回起点，并把搜索框裁剪到起终点外扩 `margin=15` 的矩形（296-300）。
  - `DistanceTable` 用 `dirty` 版本号实现 O(1) 清空（33-57）；但 `distanceTable` 与 `navigationCostCache` 都是**文件级静态全局**（56-57），每次构造还会 `navigationCostCache.clear()`，不可重入/不可并行。
  - `ShortestPath::getNextMove(pos)` 会消费路径尾部（`path.pop_back()`，235-240）；`getNextNextMove` 用来给 `Creature::move(pos2, nextNext)` 设置 `nextPosIntent`（`creature.cpp:2736-2738`），配合 `posIntentsConflict`（495-497）解决两人迎面互换的“礼让”问题。
- `Creature::moveTowards(pos, away, flags)`（`creature.cpp:2711-2765`）：缓存 `shortestPath`；仅在 `!currentPath || Random.roll(10) || isReversed()!=away || currentPath->getTarget().dist8(pos) > *position.dist8(pos)/10` 时重算（10% 概率每步重算 + 目标漂移超过当前距离 1/10 才重算）；最多重试 `Range(2)` 两次；下一格被占且 `flags.destroy` 时尝试 `destroy` 或（有 `BRIDGE_BUILDING_SKILL` Buff 且地面有默认桥）`construct`；若目标格是 `PORTAL` 则 `applySquare`。`moveAway`（2767-2781）：距离 <6 且有 `pathfinding` 时用反向搜索（`moveTowards(pos, true, noDestroying)`），否则 `getDir(...).approxL1()` 的随机方向。
- `Creature::moveTowards(Position pos, NavigationFlags flags)`（2660-2697）：同层连通则走同层；否则用 `lastStairsNavigation` 缓存或 `position.getStairsTo(...)` 找楼梯；走到楼梯格 `applySquare(MIDDLE)` 切换层。
- 空间连通：`Sectors` 是每个 `MovementType` 一张 `Table<SectorId>` + `vector<PosSet> allPos`（`sectors.h:20-56`）；`add` 合并邻居扇区（`sectors.cpp:38-57`），`remove` 时 `getDisjoint` BFS 把分裂出的连通块重新编号（`join`，81-96、198-206）。`Position::updateConnectivity`（`position.cpp:1062-1077`）在每次可通行性变化时遍历所有已存在扇区 `add/remove`，并在 WALK 扇区成员变化时广播 `EventInfo::MovementChanged`。

**视野**（`field_of_view.h/.cpp`、`vision.cpp`、`level.cpp:439-453`）：

- `FieldOfView::sightRange = 30`（`field_of_view.h:33`），每格 `Visibility` 是 `61×61` bitset + `vector<SVec2> visibleTiles`（41-56）。构造时对四个象限各调用一次递归 `calculate()`（`field_of_view.cpp:88-143`，类 DDA 阴影投射：按行 h 推进、处理阻挡后递归下一行、裁剪到圆内 `x*x+y*y <= sightRange²`），只在 `canSee/getVisibleTiles` 时懒创建；`squareChanged(pos)` 让能看见该格的周围 `sightRange` 内缓存失效（67-76）。
- `Level::isWithinVision`：`dist <= sightRange(100)` 且 `Vision::canSeeAt(getLight(to), dist)`；`Vision::canSeeAt`（`vision.cpp:12-16`）= `nightVision || light >= 0.8 || dist <= 5`；`Vision::update` 根据 `NIGHT_VISION/ARCHER_VISION/ELF_VISION/FLYING` 设置 `nightVision` 与 `VisionId`（21-27）。`Level::canSee` = 距离+光照 且 FOV `canSee`（`level.cpp:450-453`）。
- `Creature::getVisibleCreatures`（`creature.cpp:2825-2847`）从 `position.getAllCreatures(FieldOfView::sightRange)`（走 `CreatureBucketMap` 桶）筛选 `canSeeIfNotBlind || isUnknownAttacker`；盲则用 `canSeeOutsidePosition || isUnknownAttacker`。结果按 `MoveId = {model->getMoveCounter(), model->getUniqueId()}` 缓存（`creature.cpp:2803-2807, 2809-2847`）——`moveCounter` 在**每次 `spendTime`/`displace` 都递增**（`creature.cpp:397, 415, 522, 526`），所以这个缓存实际上只在一个“行动周期”内有效，跨生物行动立即失效。`getVisibleEnemies` 在此基础上再过滤 `isEnemy`。
- `shouldAIAttack`/`shouldAIChase`/`dontChase`/`getClosestEnemy` 见 §1.5；`getFlankedMod`（`creature.cpp:1745-1759`）：`cnt = 1 + PARRY + 相邻友军数 - 相邻未失控敌人数`，返回 `pow(1.07, min(0, cnt))`——即**只有净敌人数超过 1+PARRY 时才吃防御惩罚**，每多一个净敌人防御 ×0.9346（pow(1.07,-1)），并写入渲染属性 `FLANKED_MOD`（1837-1845）。

### 1.9 战斗数值链与经验

- **属性合成**：`getAttr(type, includeWeapon, includeTeamExp)` = `getAttrWithExp(type, getCombatExperience(true, includeTeamExp), includeWeapon)`（`creature.cpp:1167-1169`）；`getRawAttr(type, combatExp)` = `attributes->getRawAttr(type)`（基础 `attr` + `expLevel`，`DEFENSE` 另加所有 `expLevel` 的最大值，`creature_attributes.cpp:148-157`）+ 条件加 `combatExp`（`maxExpLevel` 含该属性、或 `DEFENSE`、或 `ret>0 && !fixedAttr.count(type)`，`creature.cpp:1200-1208`）；`getAttrBonus`（1153-1165）= `min(killTitles.size(), rawAttr)`（击杀头衔封顶为基础值）+ 已装备物 `item->getModifier(type)`（非武器或非近战攻击属性全部加，武器仅当 `type == weaponInfo.meleeAttackAttr` 且 `includeWeapon` 时加）+ `LastingEffects::getAttrBonus(this, type)`；最终 `max(0, raw + bonus)`。
- **攻击**（`creature.cpp:1630-1678`）：`getRandomWeapons()` 取本次随机武器（多武器生物按 `MULTI_WEAPON` 随机 1..n 把）；对每把武器 `damage = max(1, int(weapon.second * (getAttr(damageAttr, false) + getSpecialAttr(damageAttr, other) + weapon->getModifier(damageAttr))))`；`attackLevel = Random.choose(getBody().getAttackLevels())`；`victimEffect` 按 `chance` 抽样；**随后才 `damageAttr = modifyDamageAttr(damageAttr, factory)`**——注意它只改变 `Attack.damageType`（影响对方防御修正与触发效果），不改已算出的 `damage`（`1646-1649`）。`Attack` 交给 `other->takeDamage(attack)`；`attackerEffect` 对自身位置 `apply`；循环在自身/目标死亡、目标眩晕或距离 >1 时中断；最后 `spendTime()` 并记录 `MovementInfo::ATTACK` 与 `victim`。
- **受击**（`creature.cpp:1761-1821`）：`steed && Random.roll(10)` 时伤害转移给坐骑（1/10 概率）；`onAttackedBy` 记录 `unknownAttackers/privateEnemies/lastAttacker/CombatIntent`，并叫醒 10 格内可见生物的睡眠；`defense = getAttr("DEFENSE") + getSpecialAttr("DEFENSE", attacker)`；乘 `getFlankedMod()`；遍历 `LastingEffect` 的 `modifyCreatureDefense`（`CAPTURE_RESISTANCE` 在被捕获令时 ×1.3）；再乘所有 Buff 的 `defenseMultiplier`（若 `defenseMultiplierAttr` 指定则只对该 `damageType` 生效）；`damage = getDamage(attack.strength / defense)`（1708-1720）：`ratio <= 0.3 → 0`；`0.3..1` 线性到 `0.12`；`1..2.2` 线性到 `1.0`；`>=2.2 → 1.0`。伤害 >0 时：若 `capture` 且 `captureDamage` 成功（`body.bleed` 后血 ≤0 → `instantPrisoner` 改部落，否则 `STUNNED 300_visible` 并 `heal(1.0)`，`1722-1743`）；否则 `body.takeDamage`。随后应用 `attrInfo[damageType].onAttackedEffect`、`attack.effect` 列表、以及各 `LastingEffect::afterCreatureDamage`（如 `SLEEP` 被打醒，`lasting_effect.cpp:750-756`）。
- **经验**（`creature.cpp:1250-1269`）：仅当攻击者有脑且 `victim->attributes->grantsExperience`；`attackDiff = victim->highestAttackValueEver - highestAttackValueEver`；`expIncrease = clamp((3.0-0.5)*attackDiff/10 + 0.5, 0.02, 3.0)`；`combatExperience += expIncrease`；整数部分变化即触发升级提示/音效/`CIRCULAR_SPELL`。`highestAttackValueEver` 在 `Creature::tick` 每 tick 用 `getBestAttackWithExp(factory, getCombatExperience(false,false)).value` 更新（1397），所以经验曲线不受临时 Buff 影响。`getCombatExperienceCap = 5 * maxPromotion`（1239-1241）；`getCombatExperience(respectMaxPromotion, includeTeamExp)`：`LEADERSHIP` Buff 时用 `teamExperience`，否则 `(teamExperience + combatExperience)/2`（1210-1221）。`Collective::updateTeamExperience`（`collective.cpp:497-513`）每 tick 重算：每个活跃队伍若有人带 `LEADERSHIP` 则全队取该人经验（`leadership=true`），否则取队内最大。击杀奖励：`onKilledOrCaptured`（1279-1298）增加 `points += victim->getDifficultyPoints()`（`DEFENSE + Σ isAttackAttr` 属性，`2644-2652`），非农场动物/非幻象才计；若击杀 `LEADER` 状态者则追加 `KILL_TITLE` 头衔。

### 1.10 事件触发器与事件总线（无 `EventTrigger` 类）

**两套机制的真实形态**：

1. **`GameEvent` 同步事件总线**：`GameEvent` 是 24 种 `EventInfo::*` 的 variant（`game_event.h:120-147`：CreatureMoved、CreatureKilled、ItemsPickedUp/Dropped/Appeared、Projectile、ConqueredEnemy、WonGame、TechbookRead、Alarm、CreatureTortured、CreatureStunned、MovementChanged、LeaderWounded、TrapDisarmed、FurnitureRemoved、ItemsOwned、CreatureEvent、VisibilityChanged、RetiredGame、CreatureAttacked、FX、ItemStolen、ItemsPillaged）。`EventGenerator::addEvent(e)` **不是队列**，而是直接遍历 `listeners` 调 `onEvent(e)`（`event_generator.cpp:5-9`）；`Game::addEvent` 对 `CreatureMoved` 走 `playerControl->onEvent` 快捷路径（只有它关心），其余分发给**所有 model** 的 `EventGenerator`（`game.cpp:969-975`）。订阅者用 `EventListener<T>::subscribeTo(Model*)` 注册（`event_listener.h:15-26`），弱引用 `WeakPointer<T>`。当前订阅者：`Collective`（`collective.cpp:96`）、`Player`（`player.cpp:685`）、`PlayerControl`（`player_control.cpp:144`）、`VillageControl`（`village_control.cpp:59,68`）、带命匣的 `Creature`（`creature.cpp:1395,3010`）、`WarlordController`（`warlord_controller.cpp:55`）、`ShopkeeperController`（`creature_factory.cpp:513`）。
   - `Collective::onEvent`（`collective.cpp:763-845`）处理：`Alarm`（领地内 → `alarmInfo = {now+100_visible, pos}` 并叫醒 FIGHTER 的睡眠）、`CreatureKilled`（→ `onMinionKilled`/`onKilledSomeone`）、`CreatureTortured`（1/30 概率：按 id 奇偶决定处死或“转化”：去 PRISONER/WORKER/NO_LIMIT 加 FIGHTER，`787-801`）、`CreatureStunned`（保存 `stunnedMinions` 原 traits、去掉 FIGHTER/LEADER、取消队伍/坐骑/任务；若 `isConquered()` 且是需击杀的战士 → 发 `ConqueredEnemy{this, attackedByPlayer}`）、`TrapDisarmed`、`MovementChanged`（刷新 `positionMatching`）、`FurnitureRemoved`（回滚建造计划、重算人口上限）。
   - `VillageControl::onEvent`（`village_control.cpp:116-168`）处理 `ItemStolen`/`ItemsPickedUp`（累计 `stolenItemCount`，偷 `myItems` 的玩家生物会收到 “YOU_ARE_GOING_TO_REGRET” 并在第一次偷窃时调用 `tribe->onItemsStolen`）、`FurnitureRemoved`（若被拆的是墙且邻格有敌人 → `entries = true`，用于 `MiningInProximity` 触发器）。
   - `Creature::onEvent`（`creature.cpp:3048-3061`）只关心 `FurnitureRemoved` 与命匣位置匹配 → 记录 `killedBy`。
2. **`AttackTrigger`（村庄行为触发器，13 种）**：见 §2.3，是 `VillageBehaviour::getTriggerValue` 的分支对象，不是事件监听器。

**调用方视角的“触发点”**：`Creature::dieWithAttacker` 发 `CreatureKilled`（`creature.cpp:2076`）；`Creature::attack` 发 `CreatureAttacked`（1659）；`Creature::pickUp/drop` 发 `ItemsPickedUp/Dropped`（723、742）；`Position::updateConnectivity` 发 `MovementChanged`（1076）；`Collective::onAppliedSquare` 里的陷阱/家具会发 `TrapDisarmed` 等；`Game::addEvent` 还会对 `ConqueredEnemy` 做站点征服与 `numLesserVillainsDefeated` 递增（`game.cpp:977-999`）。[归纳] 这套“同步事件 + 弱引用订阅 + 每 Model 一个广播器”让 AI 村庄无需全局扫描就能感知玩家偷窃/拆墙/杀人，但也意味着**一次 `addEvent` 会同步调用所有订阅者**，订阅者里的重逻辑（如 `Collective::onEvent` 的 `isConquered()` 判定）会放大主线程开销。

---

## 2. AI 小队与敌对生态

### 2.1 Collective：玩家与 AI 村庄的统一抽象

`Collective`（`collective.h:58-351`）同时继承 `TaskCallback`、`UniqueEntity<Collective>`、`EventListener<Collective>`。核心字段（详见 §5 表）：`creatures`、`populationGroups`、`byTrait: EnumMap<MinionTrait, vector<Creature*>>`、`control: PCollectiveControl`、`tribe: HeapAllocated<TribeId>`、`model`、`territory: Territory`、`taskMap`、`constructions`、`knownTiles`、`zones`、`workshops`、`furnace`、`immigration`、`teams: CollectiveTeams`、`config: CollectiveConfig`、`dungeonLevel`、`minionActivities`、`minionEquipment`、`markedItems`、`currentActivity: EntityMap<Creature, CurrentActivity>`、`killed/banished` 等。

- **`CollectiveConfig`** 用 `CollectiveType { KEEPER, VILLAGE }` 区分两种模式（`collective_config.h:118-141`）：`getManageEquipment/getFollowLeaderIfNoTerritory/allowHealingTaskOutsideTerritory/hasImmigrantion(currentlyActive)/getStripSpawns/getEnemyPositions/getWarnings/getConstructions` 只在 KEEPER 为真；`stayInTerritory/hasVillainSleepingTask` 只在 VILLAGE 为真（`collective_config.cpp:136-183`）。村庄的 `immigrantInterval`、`maxPopulation`、`conquerCondition`、`prisoners` 来自数据文件 `enemies.txt`。
- **成员管理**：`addCreature`（`collective.cpp:177-214`）：已在图上的生物加 `RESTED/SATIATED 500_visible`；带 `SUMMONED` 的自动加 `NO_LIMIT+SUMMONED`；非 `FARM_ANIMAL` 且控制器不拒绝替换时 `setController(Monster(..., MonsterAIFactory::collective(this)))`；`LEADER` 时 `hadALeader=true` 且若 `config->isLeaderFighter()` 加 `FIGHTER`；改部落；从其他 collective 移除；加入 `creatures/populationGroups/byTrait`；对非囚犯 `minionEquipment->tryToOwn`；清除与现有成员的 `privateEnemies` 互仇。`removeCreature`（216-230）逆操作并 `returnResource(taskMap->freeFromTask(c))`、从所有 teams 移除。
- **`MinionTrait`（13 种，`minion_trait.h:5-21`）**：`LEADER, FIGHTER, WORKER, PRISONER, NO_EQUIPMENT, NO_LIMIT, FARM_ANIMAL, SUMMONED, NO_AUTO_EQUIPMENT, DOESNT_TRIGGER, INCREASE_POPULATION, AUTOMATON, NO_LEISURE_ZONE`。`CreatureStatus` 由 `updateCreatureStatus` 派生：`CIVILIAN`（人形、非 FIGHTER、非 LEADER、非 STUNNED 且在集体内）、`FIGHTER`、`LEADER`、`PRISONER`（`collective.cpp:159-169`）。
- **`Collective::tick()`（`collective.cpp:616-664`）顺序**：
  1. `updateBorderTiles`（首次 `knownTiles->limitBorderTiles`）
  2. `considerRebellion()`（仅玩家集体，`Random.chance(getRebellionProbability()/1000)`，`526-556`：概率 = 囚犯超出 4 名后的比例映射，`ratio=(P-4)/F`，`allowedPrisonerRatio=0.5`，`maxPrisonerRatio=1.5`；触发时所有 PRISONER 被移出、改成 `singleTask(chain(goToTryForever(escapeTarget), disappear()))`、`setTribe(Monster)`、解除 SLEEP/ENTANGLED/TIED_UP、`toggleCaptureOrder`）
  3. `updateGuardTasks()`（把 `GUARD1/2/3` 区域同步为 `goToAndWait(pos, 400_visible)` 任务，删除不再对应区域的守卫任务；若无 FIGHTER 可用则设 `GUARD_POSTS` 警告，`565-586`）
  4. `updateMinionPromotions()`（`config->minionsRequireQuarters()` 时按宿舍 `getQuartersLuxury` 设 `setMaxPromotion`，`608-614`）
  5. `dangerLevelCache = none`
  6. `control->tick()`（`VillageControl::tick` 为空；`PlayerControl::tick` 处理监狱缓存/债务一致性/消息/新攻击/音乐等，`player_control.cpp:3849-3960`）
  7. `zones->tick()`
  8. `taskMap->tick()`（见 §1.7）
  9. `constructions->clearUnsupportedFurniturePlans()`
  10. `dancing->setArea(LEISURE, localTime)`
  11. `Random.roll(5)` → `warnings->considerWarnings(this)`
  12. `Random.roll(5)` 且 `config->getEnemyPositions()` → `getEnemyPositions()`（领地扩展 10 格内敌对部落且非 STUNNED 的生物）；非空则 `delayDangerousTasks(enemyPos, localTime + 20_visible)`，否则清 `alarmInfo`（`470-478, 630-636, 1345-1377`；BFS 从敌人位置在领地内扩张半径 10，把 `delayedPos[pos] = delayTime`；`isDelayed` 被 `updateConstructions`/`fetchItems` 使用）
  13. `config->getConstructions()` → `updateConstructions()`
  14. 每个工坊 `updateState(this)`
  15. `Random.roll(5)` → 遍历领地内非延迟、可进入且非空的格子 `fetchItems(pos)`；再遍历 `FETCH_ITEMS`/`PERMANENT_FETCH_ITEMS` 区域
  16. `config->getManageEquipment() && Random.roll(40)` → `minionEquipment->updateOwners/getAllItems(MINION_EQUIPMENT)/discard` 不可用装备组
  17. `updateAutomatonEngines()`（人口 ≤0 时给 AUTOMATON 加 `TURNED_OFF` 永久效果，否则移除）
  18. `autoAssignSteeds()`（每 tick 排序 `STEED` 与 `RIDER` 并配对，按 `isSteedGoodSize` 与 `getBestAttack` 值）
- **`Collective::update(bool currentlyActive)`（`collective.cpp:515-524`）**：`updateTeamExperience()` → 每个 leader `upgradeViewId(getKeeperUpgradeLevel(dungeonLevel.level))` → `control->update(currentlyActive)` → 满足 `config->hasImmigrantion(currentlyActive) && (!leaders.empty() || !hadALeader) && !isConquered()` 时 `immigration->update()`。KEEPER 只在当前模型激活时才移民；VILLAGE 始终更新。

### 2.2 小队（CollectiveTeams）与队令

`CollectiveTeams`（`collective_teams.h:23-57`）：

```cpp
struct TeamInfo { vector<Creature*> creatures; set<TeamOrder> teamOrders; bool active; };
map<TeamId, TeamInfo> teamInfo;  TeamId nextId = 1;
```

- 队长约定 = `creatures[0]`（`getLeader`，`collective_teams.cpp:43-46`）；`setLeader` 把目标换到 0 位（29-33）；`rotateLeader` 轮转（35-41）。
- `create(c)` 分配自增 `TeamId`（80-84）；`cancel(team)` 直接 erase（110-112）；`remove` 后若空则自动 `cancel`（15-19）。
- `TeamOrder` 只有两个：`STAND_GROUND`、`FLEE`（`team_order.h:4-7`）；`conflict(o1,o2)` 即 `o1 != o2`（`team_order.cpp:31-33`），所以 `setTeamOrder` 设置一个会清掉另一个（`collective_teams.cpp:91-100`）。
- 语义：`FLEE` 让 `ByCollective::getFighterMove` 调 `Fighter::getMove(false)`（不追）；`followTeamLeader` 在 `STAND_GROUND` 时原地 wait；`WithTeam` 在非队长距队长 ≥10 时 `moveTowards(leader)`；`AllianceTask` 等盟军进敌方领区；`WarlordBehaviour` 用 `orders->isEmpty()` 决定是否追击。
- 玩家侧队伍：`PlayerControl::commandTeam(team)`（`player_control.cpp:2500-2508`）push `MinionController` 并 `activate`；`toggleControlAllTeamMembers` 全队接管；`leaveControl`（367-397）把跨模型队员传回并 `deactivate` 或 `cancel`——注意其中的 `break;` 写在 `for (auto team : allTeams)` 循环末尾（391 行），只处理第一个队伍（与 `VillageControl::update` 同型缺陷，见 §7）。

### 2.3 敌对村庄的攻击决策：触发器 → 编队 → 突袭

**`VillageBehaviour` 字段**（`village_behaviour.h:10-36`）：`minPopulation`、`minTeamSize`、`triggers: vector<AttackTrigger>`、`attackBehaviour: AttackBehaviour`、`ransom: optional<pair<double,int>>`、`ambushChance`、`duelChance`。数据文件 `data_free/game_config/enemies.txt` 里共 28 个 `behaviour = {` 块（统计自本仓库数据文件）：`KillLeader` 18、`KillMembers` 5、`StealResource` 4、`CampAndSpawn` 1；`ambushChance` 出现 8 次、`duelChance` 1 次、`ransom` 14 次。例：`ANTS_CLOSED` 为 `minPopulation=1, minTeamSize=4, triggers={SelfVictims}, attackBehaviour=KillLeader`（`enemies.txt:112-118`）；某恶魔类站点用 `CampAndSpawn { count={3,7}; all={WATER/AIR/FIRE/EARTH_ELEMENTAL} }`（`enemies.txt:963-983`）。

**13 种 `AttackTrigger`**（`attack_trigger.h:45-58`）与 `getTriggerValue` 的上界/响应（`village_behaviour.cpp:169-241`）：

| 触发器 | 概率公式（`getTriggerValue`） | 上界常量 |
|---|---|---|
| `Timer{value}` | 玩家全局时间 `getVisibleInt() >= value` → `timerProb` | 1/3000 |
| `RoomTrigger{type, probPerSquare}` | `probPerSquare * enemy->getConstructions().getBuiltCount(type)` | 由数据给定 |
| `Power` | `powerClosenessFun(self->getDangerLevel(), enemy->getDangerLevel())`，值 <0.5 归 0 | 1/10000 |
| `FinishOff` | `finishOffMaxProb * getFinishOffProb(self->maxEnemyPower, enemy->getDangerLevel(), self->getDangerLevel())` | 1/1000 |
| `SelfVictims` | `victimsMaxProb * victimsFun(self->victims, 0)`（0/1/2–3/4–5/>5 → 0/0.1/0.3/0.7/1.0） | 1/500 |
| `EnemyPopulation{value}` | `populationMaxProb * populationFun(enemy->getPopulationSize(), value)`（超出 min 比例 <0.1/0.2/0.33/> → 0.1/0.3/0.6/1.0） | 1/500 |
| `Resource{resource, value}` | `goldMaxProb * goldFun(enemy->numResource(r), r.value)`（比例 <0.1/0.4/1/> → 0.1/0.3/0.6/1.0） | 1/1000 |
| `StolenItems` | `stolenMaxProb * (stolenItemCount ? 1.0 : 0)` | 1/300 |
| `MiningInProximity` | `entryMaxProb * self->entries` | 1/20 |
| `Proximity` | 两模型 `dist8 == 1` → `proximityMaxProb`，否则 0 | 1/5000 |
| `NumConquered{value}` | `numConqueredMaxProb * getNumConqueredProb(game, value)`（已征服 LESSER/MAIN 数 ≥ value → `0.5*(1+min(1,(n-min)/min))`） | 1/3000 |
| `Immediate` | 恒 1 | — |
| `AggravatingMinions` | 敌方每有一个带 `AGGRAVATES` Buff 的生物 +1/5000 | 1/5000 |

**节奏闸门**（`169-175, 155-167`）：`game->passesMaxAggressorCutOff(model)` 为假，且不是“MAIN 反派且已击败 <3 个 LESSER”时，除 `SelfVictims`/`StolenItems` 外所有触发器归零。`getAttackProbability` 取所有触发器值的最大值（243-254），`CHECK(val >= 0 && val <= 1)`。`powerClosenessFun`（73-86）：`a=myPower/hisPower`，`a<0.4 → 0`；`0.4..1 → a³`；`1..2 → 1-(a-1)³*0.5`；`a≥2 → 0.5/(a-1)`。`getFinishOffProb`（136-141）：`maxPower < selfPower || currentPower*2 >= maxPower → 0`，否则 `1 - 2*(current/max)*(1-0.25)`。这些分段函数都写在 `.cpp` 里（数据不可调）。

**`VillageControl::update`（`village_control.cpp:413-463`）逐行**：

1. `!currentlyActive` 时，把不在领地内的成员拉回领地（随机找可站格）。
2. `considerAcceptingPrisoners()`（399-411）：遍历 `getPillagePositions()`，有敌人非 STUNNED 就直接 `return`；否则把 STUNNED 的敌人 `takePrisoner`。
3. `considerCancellingAttack()`（310-329）：对每个未取消的队伍，成员（过滤 POLYMORPHED）少于 `(初始人数+1)/2` 或仅剩 1 人且重伤 → 给成员派 `chain(transferTo(ownModel), goTo(random 领地格))`，`setTeamOrder(FLEE, true)`，向敌方记 `RESISTING_THE_ATTACK_OF` 事件，记入 `cancelledAttacks`。
4. `acceptImmigration()`：把所有移民 `setAutoState(AUTO_ACCEPT)`。
5. `healAllCreatures()`（366-372）：`Random.chance(0.1)` 时对每个成员 `heal(0.002/0.1)=0.02`——即平均 0.002 HP/tick/生物（数据上用 0.1×0.02 的写法表达“每秒 0.2%”的期望）。
6. 给人形战士加永久 `BRIDGE_BUILDING_SKILL`。
7. **队伍清理循环**（431-438）：`for (auto team : getAll()) { for (c : members) if (!hasTask(c)) { cancel(team); break; } return; }`——`return` 写在循环体末尾（见 §7 缺陷 #1）。
8. `currentlyActive && victims > 2 && enemyId == "DEMON_DEN"` 时把被封闭的成员挪出（440-447）。
9. 攻击判定（448-462）：`isEnemy() && canPerformAttack() && Random.chance(updateFreq=0.1) && behaviour`：
   - `maxEnemyPower = max(maxEnemyPower, enemy->getDangerLevel())`（只增不减）；
   - `prob = behaviour->getAttackProbability(this) / updateFreq`——因为外层 `Random.chance(0.1)` 已经把触发率压到 1/10，这里除以 0.1 还原成“每 tick 的原始概率”；
   - `duel = !leaders.empty() && enemy->leaders.size()==1 && Random.chance(duelChance)`；
   - `getAttackers()`：从 `FIGHTER` 中过滤掉已在队伍中的、`INSANITY`、`restrictedMovement`；若 `fighters.size() >= minTeamSize && allMembers.size() >= minPopulation + minTeamSize`，返回 `Random.permutation(fighters).getPrefix(Random.get(minTeamSize, min(fighters.size(), allMembers.size()-minPopulation)+1))`，否则空；
   - 若 `duel` 且队长不在攻击者中，插入队长到首位；`launchAttack(attackers, duel)`。

`canPerformAttack()`（346-359）：已征服返回 false；**玩家当前模型不是主模型时不攻击**（`getCurrentModel() != getMainModel()`）；若成员有 `SUNLIGHT_VULNERABLE` 则必须处于夜晚且距天亮 >300 tick。

**`launchAttack(attackers, duel)`（`village_control.cpp:185-217`）**：骑手先 `forceMount`；`game->transferCreature(c, enemy->getModel())`（落到敌方地面层 `transferLanding` 楼梯，方向由两模型坐标差决定）；若 `!duel && ransom && 敌方金币 >= ransom.second`，`ransom = max(second, Random.getDouble(first*0.6, first) * hisGold)`；`teams.create(attackers)`；若 `attackBehaviour` 是 `StealResource`（`isAttackBehaviourNonChasing`，34-39）则 `setTeamOrder(FLEE, true)`；`activate`；`freeTeamMembers`（只移除 SLEEP）；对每个攻击者 `Task::withTeam(col, team, behaviour->getAttackTask(this))`，决斗时再包 `Task::duelTask(...)`；`setPriorityTask(c, task)`；最后 `enemy->getControl()->addAttack(CollectiveAttack(tasks, collective, attackers, ransom))`（玩家侧 `PlayerControl::addAttack` 只把攻击加入 `newAttacks` 队列，`player_control.cpp:3953-3955`）。

**攻击任务链**（`village_behaviour.cpp:41-71`）：`attackBehaviour->visit` 生成主任务（`KillLeader` → `attackCreatures(enemy->getLeaders())` 或 `killFighters(enemy, 1000)`；`KillMembers{count}` → `killFighters(enemy, count)`；`StealResource r` → `stealFrom(enemy, r)`，失败回退 `KillLeader`/`killFighters`；`CampAndSpawn t` → `campAndSpawn(enemy, t, Random.get(3,7))`；`HalloweenKids` → `FATAL << "Not handled"`），再 `chain(主任务, transferTo(ownModel), goTo(Random.choose(own territory)))`——打完自动回家。

**赎金流程**（`player_control.cpp:3791-3816`）：`PlayerControl::considerNewAttacks` 对 `newAttacks` 中第一个 `isConsideredAttacking` 的攻击：若有 ransom 且玩家金币足够，弹 `DEMAND_GOLD` 确认框；玩家同意 → `collective->takeResource(GOLD)`、`attacker->onRansomPaid()`（`village_control.cpp:331-338`：对该集体所有队伍所有成员 `freeFromTask` 并 `teams.cancel`，即全体回家）、统计埋点；否则加窗消息与 `knownVillain`；切战斗音乐。**`VillageControl::onRansomPaid` 取消的是该集体“所有”队伍**，而不只是来袭那一队（[推断] 对多线作战村庄可能有副作用）。

**伏击**（`village_control.cpp:219-283`）：`Random.chance(ambushChance)` 且 `getAttackers()` 非空时，以 `travellers` 为多源做 8 邻域 BFS 到 `maxDist=3`，筛出“距离恰为 3 且能被至少一个旅行者 `canSee`”的格子，数量必须 ≥ 攻击者数；随机打乱后逐个为攻击者分配 `canEnter` 的格子；把攻击者 `moveCreature` 或 `transferCreature` 到目标格，并给随机一个旅行者 `addCombatIntent(c, CHASE)`。`considerVillainAmbush` 的调用点见 `player_control.cpp`（玩家旅行时）[推断：仅玩家旅行路径触发]。

**联盟攻击**：`Game::considerAllianceAttack`（`game.cpp:901-925`）每 tick 1/1000 概率且 `allianceAttackPossible` 时：对每个 `VillainType::MAIN` 且 `isVillainActive` 的集体，若 `!canPerformAttack()` 直接 `return`（一个不满足就整体放弃）；跳过无 `race` 的；收集 triggers 非空者，统计其中“有任意 trigger.value>0”的数量；若 `numTriggered >= candidates.size()-1 && candidates.size() >= 2` → 每个候选调用 `launchAllianceAttack(其他候选)`（`village_control.cpp:285-308`：leader+FIGHTER 传送到玩家模型，`Task::allianceAttack(allies, enemy, getKillLeaderTask(enemy))` 用 `setTask` 而非 priority），并通知玩家 `addAllianceAttack`；`allianceAttackPossible=false` 只触发一次。`allianceAttackPossible` 初始在 RELEASE 下 `Random.roll(3)`（`game.cpp:146-150`）。

**决斗 `DuelTask` 细节**：`duelChance=1.0` 仅 1 个数据站点；接受方 `PlayerControl::acceptDuel` 只有在攻击已被 `notifiedAttacks` 通知后才返回 ACCEPT/REJECT，否则 UNKNOWN（`player_control.cpp:3994-4008`）；ACCEPT 时 `controlSingle(leader)` 接管队长。`DuelTask` 在 `maxShowTime = now+500_visible` 超时后把攻方 `conquerCondition` 从 `KILL_LEADER` 改回 `KILL_FIGHTERS_AND_LEADER`（`task.cpp:1954-1960`）。`Creature::setDuel`（`creature.cpp:1701-1706`）给 `duelInfo{enemyTribe, opponent, timeout}`，`isEnemy` 中当 `duelInfo->timeout > now` 且对方同 `enemyTribe` 但不是指定 `opponent` 时返回 false（1324-1326）——即决斗期间双方小兵互不攻击，只打指定对手。

### 2.4 大地图、站点与征服

**数据结构**：`Campaign`（`campaign.h:25-104`）持 `Table<SiteInfo> sites`（默认 `100×65`，`data_free/game_config/campaign_info.txt:2`）、`playerPos`、`defeated: Table<bool>`、`influencePos: set<Vec2>`、`type`、`originalPlayerPos`、`belowMaxAgressorCutOff: Table<bool>`、`expIncrease`。`SiteInfo` 的 `dweller` 是 `variant<VillainInfo, RetiredInfo, KeeperInfo>`（`campaign.h:45-58`）；`VillainInfo{ dwellingId, enemyId, name, alwaysPresent, type }`，`VillainType` 有 `MAIN, LESSER, MINOR, ALLY, PLAYER, NONE, RETIRED`（`villain_type.h:4-12`）；只有 `MAIN/LESSER` 会 `blocksInfluence`（`villain_type.cpp:16-26`）。

**放置规则**（`campaign_builder.cpp:143-241`）：每个站点占据 `Rectangle::centered(v, 5)`（11×11）的 blocked 区；放置顺序：玩家起点 → `regularMainVillains`（距离 `Range(0,1000)`）→ `allLesser` 前 3 个放 `Range(1, initialRadius)`（`initialRadius=14`），其余 LESSER 放 `Range(initialRadius+2, 1000)` → `MINOR`/`ALLY` 任意 → `endGameVillains`（`alwaysPresent` 的 MAIN + 退休地牢）放远侧 `Range((width-10)/2-5, 1000)` = `Range(40,1000)`。世界地图地形由 `LayoutGenerator` 生成（最多重试 20 次，`81-103`），token 是 `blocked`/`ViewId`/`biomeId`。放置失败最多重试 300 次否则 `USER_FATAL`（`333-335`）。`getTerrain` 里有一个未使用变量 `numBlocked = 0.6*size.x*size.y`（297 行）。

**影响圈算法 `Campaign::refreshInfluencePos`（`campaign.cpp:217-301`）**：

1. 初始把 `originalPlayerPos` 半径 `initialRadius=14` 的菱形（`distD <= initialRadius+0.5`）加入 `influencePos`。
2. 多源 Dijkstra（`priority_queue<QueueElem>`，距离小的先出）：源 = 地图四条边的所有格（owner 记为 `Vec2(0,0)`，dist=0）+ 每个 `blocksInfluence` 且未被打败?——代码里对所有 `blocksInfluence` 的 dweller（无论是否已击败）都以 `dist=0` 压入（246-247）；边权 `3 * noiseTable[v]`，其中噪声表由**固定种子 2134** 的 `RandomGen` 生成（`gen.init(2134)`，253-254），`genNoiseMap(..., NoiseInit{1,1,1,1,1}, 0.65)`。即**每次重算都得到同一张噪声图**（不是随机），保证结果确定。
3. 每个格归属“先到达的源”；仅当 `owner != (0,0) || dist < 15` 时才向外扩展 4 邻格——即玩家周围 15 格内可归 (0,0)，地图边界向内渗透。
4. 汇总每个 owner 的 territory；对每个 territory，若其任一格邻居的 owner 是**已击败**站点（`defeated[*owner]`），则把整个 territory 加入 `influencePos`。
5. 因此“可旅行/可进入的站点” = 玩家初始圈 + 与任何已击败站点相邻的势力地块。

**侵略上限 `refreshMaxAggressorCutOff`（205-215）**：`maxAggressorDiff = 10`；先取所有已击败的 blocking 站点中最大的 `getBaseLevelIncrease(v)` 记为 `maxConquered`，然后 `belowMaxAgressorCutOff[v] = getBaseLevelIncrease(v) <= maxConquered + 10`。`getBaseLevelIncrease(pos)`（192-199）= `pos.distD(playerPos)` 内比它更近的 blocking 站点数 × `expIncrease`（2/3/5，由选项决定）。这把“打到哪里为止”做成了“只允许打不比你已征服的最高难度高 10 级的站点”，`VillageBehaviour::getTriggerValue` 用 `game->passesMaxAggressorCutOff(model)` 过滤触发器。

**击败与退休**：`Game::addEvent` 的 `ConqueredEnemy`（`game.cpp:977-999`）会 `campaign->setDefeated(...)`（刷新影响圈与上限）、`++numLesserVillainsDefeated`、若 MAIN 且 `gameWon()` 发 `WonGame`。`gameWon()`（927-932）= 所有非 `isConquered()` 的 MAIN 都不存在。`Game::prepareSiteRetirement`（`game.cpp:270-322`）：把非 base 模型的生物丢弃、非玩家集体 `setVillainType(NONE)`、玩家集体 `setVillainType(RETIRED)` 并**硬编码**一个 `VillageBehaviour`（`minPopulation=24, minTeamSize=5, triggers={RoomTrigger THRONE 0.0003, SelfVictims, StolenItems}, attackBehaviour=KillLeader, ransom={0.8, Random.get(500,700)}`，281-293）；`playerCollective->retire()`（`collective.cpp:1450-1459`：`knownTiles->limitToModel`、清 knownVillains、`discoverable=true`、`setConquerCondition(KILL_FIGHTERS_AND_LEADER)`、清理 byTrait 里的“bogus creatures”）；把中心点设在训练家具或领地包围盒中心；跨模型生物回迁；`UniqueEntity<Item/Creature>::offsetForSerialization(Random.getLL())` 防 ID 冲突。退休地牢随后作为 `RetiredInfo` 进入他人 `Campaign`。

**征服条件**（`collective_config.cpp:198-215`）：`KILL_LEADER` = 无 leader；`KILL_FIGHTERS_AND_LEADER` = 无 FIGHTER 且无 LEADER；`DESTROY_BUILDINGS` = 不再有任何 `isWall()` 家具；`NEVER`。`Collective::needsToBeKilledToConquer(c)` = `(FIGHTER && !wasDuel()) || LEADER`（`collective.cpp:753-755`）。`onMinionKilled`（847-886）在移除死者**之后**判断 `isConquered()`，若成立发 `ConqueredEnemy`；`makeConqueredRetired(conqueror)`（439-468）把被征服村庄的控制权替换为 `VillageControl::copyOf(this, dynamic_cast<VillageControl*>(conqueror->control.get()))` 并 `updateAggression(NONE)`（清空 triggers），复制征服者名字/config/移民/部落类型/EnemyId，把征服者生物搬入、旧生物 `dieNoReason()`，若没有 leader 则从 FIGHTER 或任意生物中随机指定一个。`updateAggression`（`village_control.cpp:170-183`）：`NONE` 清空 triggers；`EXTREME` 追加 `Timer{1000}`。

### 2.5 外部敌人波次（`ExternalEnemies`）与 Z 层敌军

**`ExternalEnemies`**（`external_enemies.h:10-50`、`external_enemies.cpp`）：

- 构造（25-60）：对 `i in Range(500)`，`attackTime = 1800 + max(0, i*1200 + random.get(-450, 451))`；打乱敌人索引，找到第一个 `attackRange.contains(attackTime)` 且 `maxOccurences > 0` 的 `ExternalEnemy`，`--maxOccurences`，记录 `EnemyEvent{enemy, LocalTime(attackTime), viewId}`，并把 `waves.back().enemy.creatures.setCombatExperience(max(0, attackTime/1000 - 10))`（每 1000 tick 约 +1 经验）。`AFTER_WINNING` 时所有 `attackRange` 左移 `afterWinTurn=15000`（即胜利后从 0 计时）。常量：`firstAttackDelay=1800, attackInterval=1200, attackVariation=450, afterWinTurn=15000`。
- `update(Level*, LocalTime)`（101-127）：若 `!startTime` 且 `gameWon()` 则 `startTime = localTime`；未开始直接返回；以 `localTime - *startTime` 查 `popNextWave`（146-151，`waves[nextWave].attackTime <= localTime` 就返回并 `++nextWave`）；`getAttackTask`（62-88）按 `AttackBehaviour` 生成任务（KillLeader/KillMembers/StealResource/CampAndSpawn/HalloweenKids——注意这里 `HalloweenKids` 被处理为 `goToTryForever` 到玩家领地扩展 2–4 格，而 `VillageBehaviour::getAttackTask` 对它 `FATAL`，两处不一致）；用 `MonsterAIFactory::singleTask(task, !HalloweenKids)` 生成生物，从 `StairKey::transferLanding()` 登陆；记录 `CollectiveAttack` 并加入 `currentWaves`；`updateCurrentWaves`（90-99）在整波死亡/眩晕后通知 `target->onExternalEnemyKilled(name)`。
- 波次是**预生成的确定性时间表**（种子来自全局 `Random`），不是运行时 AI 决策；`maxOccurences` 控制每类敌人总次数。

**Z 层敌军**（`zlevel.cpp:15-101`）：`getZLevelCombatExp(depth) = abs(depth)*3/2`（15-17）；`modifyAggression`：`NONE→0, MODERATE→原值, EXTREME→min(1, 2*value)`（26-32）；`EnemyZLevel`/`FullZLevel` 以 `Random.chance(attackChance * 侵略系数)` 决定是否给该层敌军 `triggers.push_back(Immediate{})`（47-49, 64-66）——即“该层敌人是否开局就视玩家为敌/立即触发攻击”在关卡生成时掷一次骰。`getLevelMaker` 按 `zLevelGroups` 合并 `contentFactory->zLevels` 组，按 `chooseZLevel(random, levels, depth)` 抽层（75-83）；`getUpLevel` 用 `biomeInfo.mountainEnemies` 的 `depth` 范围与 `probability/count` 在向上层生成山体敌人（86-101）。

### 2.6 野怪生成与“生态平衡”的真实程度

- **地表野生动物**：`Level::tick`（`level.cpp:603-616`）：`addedWildlife` 过滤掉已离开本层或已被玩家集体收编的；`Random.roll(50) && addedWildlife.size() < wildlife.count.getStart()` 时 `wildlife.generate(Random, ..., TribeId::getWildlife(), MonsterAIFactory::wildlifeNonPredator())` 生成 1 只，加 `CreatureStatus::CIVILIAN`，随机落到任意未覆盖格。`wildlife` 来自 `biomeInfo.wildlife`（`biomes.txt:50-60`：GRASSLAND `count={3}`、`DEER×4, FOX×2, BOAR×2, RAVEN×2`；FOREST `count={6}`，`biomes.txt:105`）。**只补到 `count.getStart()`（不是随机范围）**，所以每个群系野怪上限是常量；没有捕食者-猎物耦合、没有繁殖/饥饿/迁徙、没有按种群密度调节；`Wildlife` 行为也只是“看见最近的生物就靠近攻击或逃跑”。
- **山地/地下**：`biomeInfo.mountainEnemies`（如 GRASSLAND `WOLF_DEN/BAT_DEN/CAVE_BEAR_DEN` 各 `{1..8}` 概率 0.2，`KIRIN` 10，`biomes.txt:44-49`）在向上层生成；`enemyInfo` 的 `createOnBones`（`enemy_factory.cpp:73-110`）让一个站点有概率按“尸骨”变成另一敌人的遗址（或 RUINS），并把原住民生者转为 `corpses`、`inhabitants` 清空、`shopkeeperDead=true`——这是一种**静态“遗迹继承”**而非动态生态演替。
- **移民与人口**（`immigration.cpp`）：`update()`（652-681）清理过期候选；对 `AUTO_ACCEPT` 的候选 `accept`；`Random.roll(30)` 时 `considerRespawningHorses()`（625-650：对 `INCREASE_POPULATION` 类移民，若生成的个体已不在集体中则克隆一只到生成点，替换 `generated` 记录与 `minionAttraction`）；当 `!nextImmigrantTime || *nextImmigrantTime < globalTime` 时按 `getImmigrantChance(group) = frequency * getRequirementMultiplier(group)` 加权抽一组生成候选（675-676 有条件插入 `available`，`available.size() < 10 || immigrantInterval > 10_visible`，否则只更新 `createdTime`——见 §7 缺陷 #2）；`resetImmigrantTime`（616-623）以 `interval` 为步长加随机相位，避免所有村庄同 tick 刷人。候选有 `candidateTimeout`（`config.getImmigrantTimeout()`=500_visible），过期即不可用。**这就是 KeeperRL 的全部“生态”**：固定上限的野怪刷新 + 村庄按间隔、需求与吸引力加权生成移民 + 外部波次时间表；没有资源-人口-食物闭环（食物只通过 `EAT` 活动与 `PIGSTY` 家具存在），也没有跨物种的种群动态。

### 2.7 部落关系与随时间的演化

`Tribe`（`tribe.h:72-90`、`tribe.cpp:30-91`）：

- 18 个 `TribeId::KeyType`（`tribe.h:92-111`：MONSTER、PEST、WILDLIFE、HUMAN、ELF、DARK_ELF、DWARF、GNOME、WHITE_KEEPER、BANDIT、HOSTILE、PEACEFUL、DARK_KEEPER、RETIRED_KEEPER、LIZARD、GREENSKIN、ANT、SHELOB），`TribeSet` 是 `bitset<32>`（`tribe.h:69-90`）。
- `generateTribes()`（`tribe.cpp:102-154`）硬编码全部初始关系：每个部落 `friendlyTribes` 初始为全集，再按表 `addEnemy` 双向移除。例如 DWARF/GNOME 只与 BANDIT 敌对；ELF/DARK_ELF 与 DWARF、BANDIT 敌对；HUMAN 与 LIZARD、BANDIT、ANT、DARK_ELF、GREENSKIN 敌对；WHITE_KEEPER 与 MONSTER/PEST/BANDIT/DARK_ELF/GREENSKIN/ANT/RETIRED_KEEPER/LIZARD/WILDLIFE 敌对；`HOSTILE` 与除自己外的几乎所有部落敌对（含自身）；`SHELOB` 与所有其他部落敌对。**这些关系在运行期不可恢复**（`addEnemy` 只 `erase`，没有 `addFriend`）。
- 外交最小集：`diplomatic` 标志（只有居民族为 true：LIZARD/ELF/DARK_ELF/HUMAN/DWARF/GNOME/GREENSKIN/ANT/BANDIT 为 true，见 `tribe.cpp:104-121`）。`standing: EntityMap<Creature, double>` 是**按生物**而非按部落的记录；`getStanding(c)`：若对方部落不在 `friendlyTribes` → -1；同部落 → 1；有记录 → 记录值；否则 0（33-42）。`isEnemy(Creature*) = getStanding(c) < 0`；`isEnemy(Tribe*) = !friendlyTribes.contains(t->id)`（73-79）。
- `onMemberKilled(member, attacker)`（63-71）：仅 `diplomatic` 时对 `attacker` 执行 `standing[attacker] -= killPenalty(0.5) * getMultiplier(member)`，而 `getMultiplier` 恒返回 1（59-61）——即**杀一个该族成员，攻击者对该族的 standing 变 -0.5，从此该族视该攻击者为敌**；没有随时间恢复、没有对同族其他人连坐。`onItemsStolen(attacker)`（85-91）：`standing -= 0.5` 且 `addEnemy(attacker->getTribe())`——**全族永久敌对**（由 `VillageControl::onEvent` 的 `ItemsPickedUp` 触发，`village_control.cpp:153`）。`attackPenalty=0.2` 定义但全仓未使用（`tribe.cpp:56`）。
- 结论：**KeeperRL 的“部落关系随时间的演化”基本不存在**。关系是静态矩阵 + 两个单向恶化事件（偷窃→全族敌对；杀人→个人记恨）；没有联盟/和谈/贸易状态机。所谓“盟友”是 `VillainType::ALLY` 站点（`villain_type.h:4-12`），与 `Tribe` 外交无关，由 `campaign_villains.txt` 的数据与 `CampaignBuilder::placeVillains` 放置决定（`campaign_builder.cpp:232-235`）。`TribeId::switchForSerialization` 是退休前把部落 id 整体替换的全局 hack（`tribe.h:64-67`、`tribe.cpp:230-245`）。

---

## 3. 时间与调度（聚焦 AI 与延迟机制）

### 3.1 帧循环、步长与暂停

`MainLoop::playGame`（`main_loop.cpp:273-356`）：

- 实时模式（`!game->isTurnBased()`）：`gameTimeStep = view->getGameSpeed() / stepTimeMilli.count()`；`count = meter.getCount(view->getTimeMilli())`；`step = min(1.0, count * gameTimeStep)`。即每帧推进最多 1 个可见时间单位，多出来的时间留在 `Intervalometer` 里下一帧补。
- 暂停（`view->isClockStopped()`）：用 `pausingMeter` 继续推 `step`，但把 `localTime` 的小数部分钳在 `pauseAnimationRemainder = 0.99`（`game_time.h:83`）——让动画停在当前帧而不是任意位置。
- `game->update(step, Clock::getRealMillis() + milliseconds{20})`：每帧最多花 20ms 在模拟上（`game.cpp:427-443` 的 `endTime` 检查），防止大世界卡死渲染。
- 自动存档：`lastAutoSave < gameTime - AUTOSAVE2`（默认 1500 tick，`options.cpp:40`）。

### 3.2 三层时钟与 tick 边界

- `LocalTime`（每 Model 的局部时间，`Model::currentTime` 为 double）与 `GlobalTime`（`Game::currentTime`，int 取整）是带标签的 `GameTime<Tag>`（`game_time.h:41-80`）；`TimeInterval` 的 `_visible` 字面量就是整数（`game_time.cpp:187-189`），`getVisibleInt() == getInternal()`。
- `Game::update` 的整 tick 边界：`while (!lastTick || currentTime >= *lastTick + 1) { ... tick(GlobalTime(*lastTick)); }`（`game.cpp:396-402`）——全局时间每跨 1 个整数单位触发一次 `Game::tick`，与帧率无关。
- `Game::tick`（462-485）：埋点上传（turnEvents）、`updateSunlightMovement`（太阳状态变化时才遍历所有 model 刷新 `sunlight` 并通知 `PlayerControl`）、对每个 `isVillainActive(col)` 的 collective 调 `col->update(col->getModel() == getCurrentModel())`（`isVillainActive` = 在主模型或 `campaign->isInInfluence(model->position)` 内，`game.cpp:445-448`）、`considerAllianceAttack`。
- `Model::update(totalTime)`（`model.cpp:116-141`）：取 `timeQueue->getNextCreature(totalTime)`；若存在，先把 `totalTime` 之前所有整 tick 补齐（`while (totalTime > lastTick.getDouble()) { lastTick += 1; tick(lastTick); }`），再 `creature->makeMove()`，最后 `CHECK(creature 位置一致)`。**行动与 tick 分离**：生物行动发生在 tick 之间，tick 只做“慢系统”。
- `Model::tick(LocalTime)`（143-163）：① 所有生物 `c->tick()` → ② 所有 `Level::tick()` → ③ 所有 `Collective::tick()` → ④ 重建 `level->territory` 表（PLAYER 领地优先，不覆盖）→ ⑤ `externalEnemies->update(groundLevel, time)` → ⑥ `stairNavigation.clear()`。**顺序的隐含依赖**：生物 tick 里可能改变领地/死亡；Collective::tick 在本 tick 里标记的 `claimSquare` 要等 ④ 才反映到 `Level::territory` 查询表；`ExternalEnemies::update` 在最后，所以新登陆的外部敌人最早下一 tick 才行动（`addCreature` 用 `getLocalTime() + 1_visible` 延迟）。
- `Creature::tick()`（`creature.cpp:1389-1438`）顺序：`attributes->permanentBuffs` → `addPermanentEffect`；命匣未订阅则 `subscribeTo(model)`；刷新 `highestAttackValueEver`；命匣 `killedBy` 则 `dieWithAttacker`；坐骑与自己是敌人 → 下马；清除超过 `privateEnemyTimeout=50_visible` 的 `privateEnemies`；`considerMovingFromInaccessibleSquare()`；`vision->update`；`Random.roll(30)` 时刷新 `getDifficultyPoints()`；`equipment->tick`；`tickCompanions()`（召唤随从补员）；遍历 61 个 `LastingEffect`：`considerTimeout` + `onTimedOut` + `LastingEffects::tick`；`processBuffs()`（本体 `isIntrinsicallyAffected` 的永久效果 + 每个 buff 的 `tickEffect` + 过期移除 + `buffPermanentCount` 的 tick）；`updateViewObject`；`getBody().tick(this)`（死亡则 `dieWithAttacker(lastAttacker)`）；坐骑 `tick`；环境音。
- `Game::initializeModels`（`game.cpp:354-375`）：先对每个 collective `update(是否当前模型)`；然后对每个模型每个生物预创建 `getSectors(movementType)`/`forced`/`WALK+forced`/`FLY` 四种扇区；非当前模型的 `localTime` 初始化为 `(model->getLocalTime() + initialModelUpdate=2_visible)` 并 `updateModel(model, localTime, none)` 空跑若干行动，使离屏模型开局即完成初始化。

### 3.3 TimeQueue：分桶、玩家优先与额外行动

`TimeQueue`（`time_queue.h:34-75`、`time_queue.cpp`）：

- `map<ExtendedTime, Queue> queue`，`ExtendedTime{LocalTime time; bool extraTurn;}`，比较：时间小者先，同时间 `extraTurn=false` 先于 `true`（`time_queue.cpp:229-231`）；`getDouble()` 把 `extraTurn` 折算成 `+0.5`（222-227）。
- 每个 `Queue` 有 `deque<Creature*> players, nonPlayers` 与 `orderMap: EntityMap<Creature,int>`；`push` 时玩家从 0 递增，非玩家从 `1000000000` 递增（51-64）；`front()` 永远先取 `players`（82-88）；`erase` 把槽位置 `nullptr` 并靠 `clearNull` 惰性压缩（97-107）。
- `getNextCreature(maxTime)`（195-216）：跳过空桶；最早桶时间 `> maxTime` 返回 nullptr；若最早桶 `!extraTurn`，偷看下一个桶：若时间相同、非空且其队首是玩家 → **优先返回玩家**（保证同 tick 玩家先手）；否则返回最早桶 `q.front()`。
- `increaseTime(c, diff)`：从旧桶擦除、`time += diff`、`extraTurn=false`、压入新桶（109-115）。`makeExtraMove(c)`：第一次把 `extraTurn=true`（相当于多一次同时间行动），第二次才 `time += 1`（117-127）——配合 `Creature::spendTime` 的 FAST（`SPEED`）逻辑：若已有额外行动则 `tBegin += 0.5`，否则 `tEnd -= 0.5` 并 `makeExtraMove`（`creature.cpp:401-406`）。`SLOWED` 时 `t *= 2`（410-411）。
- `postponeMove(c)` 把生物移到同桶队尾；`moveNow(c)` 移到同桶队首（133-145）；`willMoveThisTurn(c)` 判断是否当前最早桶且（非 extraTurn 或当前桶 extraTurn）（147-151）；`compareOrder(c1,c2)` 用于回合制排序（153-163）：本回合行动者优先，否则按 `lastMoveCounter`，同时间按 `orderMap`。
- `contains(c)` 与 `removeCreature(c)` 都是对 `creatures` 向量的线性扫描（170-175、179-189）；`getAllCreatures()` 每次返回新 vector（191-193）。

### 3.4 延迟任务与“等待”的七种实现

KeeperRL 没有统一的调度器，延迟由各处常量/字段实现，迁移时需统一抽象：

| 机制 | 位置 | 参数 |
|---|---|---|
| `TaskMap::delayedTasks` | `task_map.cpp:313-323` | 可转移任务被 `freeFromTask` 后 `localTime + 50_visible` 内不可被抢 |
| `Collective::delayedPos` | `collective.cpp:1345-1377` | 发现敌人后，领地内敌人 BFS 半径 10 内格子延迟 `20_visible` 的建造/搬运 |
| `GoToAndWait` 超时 | `task.cpp:1488-1494` | 无法接近时 30 tick 后放弃 |
| `WaitTask` / `GoToAndWait` 的 `maxTime` | `task.cpp:1499-1501, 1529-1537` | 首次到达/首次调用时设 `localTime + waitTime` |
| `attackCountdown` | `task.cpp:877-892` | `Random.get(30, 60)` tick 后召唤一波攻击者，可重复 `numAttacks` 次 |
| `Immigration::nextImmigrantTime` | `immigration.cpp:616-623, 667-679` | 以 `immigrantInterval` 为步长 + 随机相位；候选 `candidateTimeout=500_visible` |
| `chaseFreeze` | `monster_ai.cpp:648-652, 689-693` | 每次追击后 20 tick 不再追同一目标 |
| `privateEnemies` 超时 | `creature.cpp:1406-1409` | 50 tick 后忘掉私人仇恨 |
| `lastSeen` 超时 | `monster_ai.cpp:429-434` | 20 tick 后忘掉最后目击位置 |
| `alarmInfo` | `collective.cpp:768-776` | `100_visible` 的集合警报 |
| `VillageControl` 攻击采样 | `village_control.cpp:439, 448-462` | `Random.chance(0.1)` 帧采样，概率除以 `updateFreq` 还原 |

---

（下接 `DEEP_DIVE_ai_ecology_squads_part2.md`：§4 地牢/Z 层/建造/生产/装备/Buff/技能；§5 字段表；§6 可迁移模式；§7 避坑与坏味道；§8 未验证项与核对表。）
