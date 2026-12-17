## 3. 世界生成与环境模拟

### 3.1 发现 1：地表 `topLevel` 是一条显式的“生成器队列”管线，所有子步骤都是 `LevelMaker` 对象

`LevelMaker` 是只有一个 `virtual void make(LevelBuilder*, Rectangle area)` 的抽象类，30 多个具体生成器（`RoomMaker`、`Connector`、`Furnitures`、`Inhabitants`、`Creatures`、`Items`、`River`、`MountainRiver`、`Blob`/`UniformBlob`/`FurnitureBlob`/`Lake`、`Buildings`、`Mountains`、`Roads`、`SetSunlight`、`RandomLocations`、`PlaceCollective`、`Stairs`、`ShopMaker`、`LevelExit`、`Division`、`DestroyRandomly`、`AddWildlife` 等，`level_maker.cpp:274-1956`）。`MakerQueue` 把多个 `LevelMaker` 顺序组合（`level_maker.cpp:1053-1072`），失败通过 `LevelGenException`/`failGen()` 抛出并由上层 `CHECK` 或重试处理（`level_maker.cpp:60-67`）。

`LevelMaker::topLevel(...)`（`level_maker.cpp:2868-2986`）的固定顺序（摘要）：

1. 创建 `MakerQueue queue` 与 `RandomLocations locations`；若在 Keeper 模式，把 `StartingPos`（必要时包一层 `RandomLayoutMaker` 使用 `keeperInfo.layout` 与 `layoutMapping["default"]`）加入 `locations`，`size = keeperInfo.size`，并把 `minMargin` 设为 `20 - 10 = 10`（`level_maker.cpp:2870-2902`）。
2. 对每个 `SettlementInfo`：用 `getSettlementMaker()` 生成村庄/城堡/矿镇等；若 `settlement.closeToPlayer` 则与 `startingPos` 距离 `20..40`，否则 `>= 40`（`level_maker.cpp:2904-2942`）。
3. 放置 `crops`（田地图养成块，强制清空居民/楼梯/商店后铺布局）与湖泊 `Lake`（水类型可被 biome 覆盖，`mapWidth < 100` 时限制湖泊数与大小，`level_maker.cpp:2943-2965`）。
4. `generateResources(...)` 在 `mountainType`（默认 `MOUNTAIN2`）上生成资源斑块（`level_maker.cpp:2966-2971`）。
5. 依次追加：`Empty(WATER)` 全图水底 → `getMountains(biomeInfo.mountains, …)` → `MountainRiver`（山间河）→ 给低地/丘陵加 `CONNECT_CORRIDOR` 属性 → `getForrest(biomeInfo)` → 随机地形家具 `Furnitures(…, 0.003, "randomTerrain")` → `Margin(locationMargin, locations)` → `Roads` → `TransferPos(transferLanding)` → `DestroyRandomly(RUIN_WALL, 0.3)` → `Connector(dig=5, CONNECT_CORRIDOR && !NO_DIG, 标记 CONNECTOR)` → `Items` → `AddMapBorder(2)` → `AddWildlife`（`level_maker.cpp:2972-2985`）。

[归纳] 这种“先生成内容物（村庄/资源），再生成背景（山/河/林），最后用 `Connector`/`Roads` 把彼此连通、加边界与野生生物”的顺序，保证了连通性修正在地形定型之后执行；`Margin` 是最后才把内容区域与不可用边缘隔开的保险。

### 3.2 发现 2：`Mountains` 用 Perlin 噪声 + 分位数切分三分地形，并回填山体高度以支持 Z 层

`Mountains::make`（`level_maker.cpp:1433-1492`）：`genNoiseMap(random, area, noiseInit, varianceM=0.45)` → `raiseLocalMinima()`（按高度优先队列做“注水”式抬升，消除局部极小值，`level_maker.cpp:1362-1384`）→ `sortedValues()` 排序 → 以 `hillRatio + lowlandRatio` 的分位数作为 `cutOffHill`、`lowlandRatio` 分位作为 `cutOffLowland`；`cutOffDarkness = (hillRatio + lowlandRatio + 1.0) * 0.5` 分位决定山内光照衰减终点；再按 `numMountainLevels` 在 `[cutOffHillIndex, last]` 之间线性插值出每一级 `mountainLevelCutoffs`：

- `wys[v] >= cutOffHill`：铺 `mountainFloor` 与 `mountain`（带 `SquareAttrib::MOUNTAIN`），`setSunlight = max(0, 1 - (wys - cutOffHill)/(cutOffDarkness - cutOffHill))`，`setCovered(true)`，并按 `mountainLevelCutoffs` 写 `setMountainLevel(v, i+1)`；
- `>= cutOffLowland`：`HILL`；否则 `LOWLAND`；
- 最后 `removeEdge(isMountain, 20)` 去掉山缘过薄的 `MOUNTAIN2` 深岩（BFS 距离 ≤20 的边界层），再把剩余山体改铺 `mountainDeep`。

这套 `mountainLevel` 被上层生成器 `UpLevelMaker` 直接消费：`if (ground->mountainLevel[v] < thisHeight)` 则设为不可用/露空，`== thisHeight` 铺丘陵，`>` 铺山体与 `mountainDeep`（`level_maker.cpp:3263-3303`）。也就是说地表的“山高”不是装饰，而是**挖穿后上方高层露天地形的每格高度图**——这是 `Level::tick` 中 `above->unavailable[v]` 变可用时给上层补 `ROOF` 家具的原因（`level.cpp:611-636`）。

### 3.3 发现 3：`Connector` 用“带改造代价的 `ShortestPath` + Dijkstra 补连”保证生成关卡连通

`Connector::getValue`（`level_maker.cpp:373-393`）给格子赋通行代价：可走 1；`NO_DIG` 为 ∞；`LAKE`/`RIVER` 为 15；若邻接 8 邻域中只有一个对角可走（`numCorners == 1`）返回 1000（避免锯齿单格连接）；`numTotal - numCorners > 1` 返回 `diggingCost + 5`；否则 `diggingCost`（默认 3，村庄门 1，跨区域 5 或 18）。`connect(p1, p2)` 调用 `ShortestPath(area, entryFun=getValue, lengthFun=p2.dist4, directions4, p1, p2)`，沿路径拆除阻碍家具：若墙在 `ROOM_WALL` 且 `door->prob` 命中则放门，若地面有 `defaultBridge` 则架桥，最后 `CHECK(canNavigate)` 并 `failGen()` 兜底（`level_maker.cpp:395-420`）。`make()` 先随机选 30 对点连接，再循环 `Dijkstra(area, {p1}, 10000, …)` 找未连通的可连接点逐个连上，直到全部连通（`level_maker.cpp:421-448`）。`Roads` 用类似但以 `1 + pow(1 + heightMap, 2)` 为代价、可走/可游泳为条件，沿 `CONNECT_ROAD` 点连路或桥（`level_maker.cpp:1494-1545`）。

### 3.4 发现 4：随机布局 DSL（`random_layouts.txt` → `LayoutGenerator`）与两种建筑布局来源

建筑/村庄布局有三种来源（`getSettlementMaker`，`level_maker.cpp:2812-2864`）：

1. **`RandomLayout`**：`ContentFactory::randomLayouts.at(id)` 得到的 `LayoutGenerator`（`level_maker.cpp:2801-2809` 外面包 `AddAttrib(NO_DIG)`、`RandomLayoutMaker`、`PlaceCollective`、`Inhabitants`）。`LayoutGenerator` 是 19 种组合子的 `gen_variant`（`layout_generator.h:115-150`）：`Set/SetFront/Reset/Remove` 改格子的 token 列表；`Filter(predicate, gen, alt)` 条件生成；`Margins/MarginImpl/SplitH/SplitV/Position` 切分区域；`Place` 在区域内随机摆放若干子生成器（占用位图 + 最多 10 万次尝试，`layout_generator.cpp:202-244`）；`NoiseMap` 生成噪声图后按值排序，用 `lower/upper` 分位区间派发子生成器（`layout_generator.cpp:246-277`）；`Chain` 顺序执行；`Connect` 用 `ShortestPath` 按代价把 `predicate` 匹配的区域连到 `toConnect`（`layout_generator.cpp:355-368`）；`Repeat/Choose/FloodFill/Fail`。DSL 本身用 `Def Name(args) body End` 宏（如 `AnyWall()`、`Connector()`、`Building(WallType, FloorType)`，`data_free/game_config/random_layouts.txt:1-60`）。
2. **`Predefined`**：`ContentFactory::mapLayouts`，由 `readMapLayouts()` 读取 `map_layouts/<id>/*.png`，用 `SDL_IMG_Load` 逐像素把颜色映射为 `LayoutPiece`：白=走廊、黑=墙、绿=室内地板、棕(80,40,0)=室外地板、蓝=水、品红=装饰地板、橙(160,80,0)=桥、红=门、黄=上楼梯、青=下楼梯、灰(128)=忽略，其它颜色报错（`content_factory.cpp:228-262`）。
3. **`Builtin`**：`village2/village/castle2/cottage/temple/tower/mineTownMaker/antNestMaker/vaultMaker/spiderCaveMaker/islandVaultMaker/cemetery/mountainLake/emptyCollective` 等 C++ 手工生成器（`level_maker.cpp:2018-2445`、`2812-2864`）。

### 3.5 发现 5：资源分布、Z 层配置校验、地下层生成与气体/光照环境模拟

- **资源**：`generateResources`（`level_maker.cpp:2473-2506`）对每种 `ResourceCounts::Elem`：在 `mountainType && !NO_RESOURCES` 上用 `FurnitureBlob` 放 `countStartingPos` 个、`maxDist=30` 的斑块；对 `surroundWithResources` 的村庄强制在附近放 1 个（可用 `extraResources` 指定或按顺序循环 `resourceCounts`，并加 `addTerritory(collective)`）；剩余 `countFurther` 以 `mapWidth/2` 为上限散布。
- **Z 层**：`getFullZLevel`（`level_maker.cpp:3061-3083`）以 `Floor + MOUNTAIN2` 为底，叠加 `underground()`（随机洞穴、河流或湖泊、对应水/冰/熔岩生物组，`level_maker.cpp:2989-3036`），再放 `settlement`（若配置）与 `generateResources`；`ContentFactory::readZLevels` 在加载时强制每个 keeper 的 `zLevelGroups` 展开后对 `depth = 0..999` 都能找到层与资源分布（`content_factory.cpp:298-327`），否则拒绝启动——这是把“无限深地牢”的规则做成启动期约束的典型做法。
- **气体**：`TileGas::tick`（`tile_gas.cpp:54-86`）每 tick 对每种气体：`total > 0.01 && Random.chance(total)` 时应用 `TileGasInfo::effect`；若 `total - permanent < 0.1` 直接回落；否则按 `info.spread` 随机顺序向 8 邻域扩散（正交传 `spread`，对角 `spread/2`，转移量 `min(total-permanent, t, (total - v.total)/2)`），最后 `total = max(permanent, permanent + (total-permanent) * decrease)`；跨越 `getFogVisionCutoff() = 0.2` 时触发 `pos.updateVisibility()` 与 `pos.updateConnectivity()`。`tile_gas_types.txt` 定义了 `FOG`（`blocksVision=true`、spread 0.95、decrease 0.0）、`POISON_GAS`、`BLACK_SMOKE` 等并内嵌 Effect 链。
- **光照/太阳**：`Level::getLight(pos)` 合成 `covered ? 1 : lightCapAmount` 与 `lightAmount + sunlight * sunlightInfo.getLightAmount()`（`level.cpp:267-271`）；`addLightSource` 对 `getVisibleTilesNoDarkness(pos)` 中距离 ≤ radius 的格子按 `min(1, 1 - dist/radius) * numLight` 增减（`level.cpp:195-218`）；`SunlightInfo` 状态变化时 `Game::updateSunlightMovement` 遍历所有模型调用 `m->updateSunlightMovement()` 并让 `PlayerControl::onSunlightVisibilityChanged()`（`game.cpp:450-460`），`Level::updateSunlightMovement` 只擦除“受阳光影响”的 `sectors` 缓存（`level.cpp:683-687`）。

## 4. 实体、AI 与任务系统

### 4.1 发现 1：实体是 OOP 对象 + 强类型 ID + 哈希索引，不是 ECS

- 所有“可被引用”的实体继承 `UniqueEntity<T>`，内部 `Id{GenericId key; int hash}`（`unique_entity.h:24-54`）；`EntitySet<T>`/`EntityMap<T,V>` 是用 `Id` 做键的开放寻址哈希容器（`entity_set.h:21-58`）。`Creature` 同时继承 `Renderable`、`UniqueEntity<Creature>`、`OwnedObject<Creature>`、`EventListener<Creature>`（`creature.h:63`）。
- 所有权约定：`OwnerPointer<T>` 内部是 `std::shared_ptr<T>`（可 `giveMeSharedPointer()` 在回调中保活，`owner_pointer.h:9-100`），`WeakPointer<T>` 基于 `OwnedObject` 的弱引用；`P*` 别名（如 `PCreature`、`PTask`）均为 `OwnerPointer`。`Creature::makeMove` 特意在栈上持有 `shared_ptr<Controller>`，防止控制器在生物自杀时被销毁（`creature.cpp:597-604`）。
- 空间索引：`Level` 维护 `creatures: vector<Creature*>` 与 `creatureIds: EntitySet<Creature>`，另用 `CreatureBucketMap bucketMap` 做范围查询（`Level::getAllCreatures(Rectangle)`，`level.cpp:437-439`），以及 `swarmMaps` 给 `SWARMER` 特性做“虫群”计数。`Position::getCreature()` 走 `Square::creature` 指针；`Level::placeCreature/unplaceCreature` 同步更新 bucketMap、光照、`onEnter` 效果、flanking 缓存与 `moveCounter`（`level.cpp:483-528`）。
- 生物的状态容器 `CreatureAttributes` 使用 `HashMap<AttrType,int>` 等稀疏映射（`creature_attributes.h:149-189`），属性名是字符串 `AttrType`（数据 `attributes.txt` 定义，`attr_info.h`），因此 mod 可新增属性并自动进入 `getAttr`/`getBestAttack`/`updateViewObject` 的属性列表。

### 4.2 发现 2：控制器与三层决策（Controller → Behaviour 效用栈 → Task 对象）

`Controller` 只有 `makeMove()` 与 `isPlayer()` 两个纯虚函数以及 `sleeping/onKilled/onItemsGiven/giveWish/setDragTask/getDragTask` 钩子（`controller.h:26-56`）。实现有：`PlayerControl`（玩家附身/经营）、`Monster`（包装 `MonsterAI`）、`DoNothingController`、`WarlordController`、`Spectator`、`Player` 等。

- **怪物/野兽**：`MonsterAIFactory::monster()` 组装 `{AvoidFire(10), EffectsAI(5), Fighter(3), GoldLust(1), MoveRandomly(1)}`（`monster_ai.cpp:1275-1289`）；`wildlifeNonPredator()` = `{Wildlife(6), FighterStandGround(5), MoveRandomly(1)}`（`monster_ai.cpp:1339-1348`）；`summoned(leader)` 加 `Summoned(6)`；`warlord(team, orders)` 用 `WarlordBehaviour(6)`（`monster_ai.cpp:1367-1390`）。评分/剪枝算法见 §2 与精华 3：`value = clamp(getMove().value, 0, 1) * weights[i]`，若 `value > weights[i+1]` 跳过后续行为；物品拾取由每个行为的 `itemValue(item)` 额外计分（`monster_ai.cpp:1224-1262`）。`Fighter`（376-695 行）负责：选最近可见敌人、近战/远程攻击（`archeryRangeDistance = 5`，`task.h:74`）、追击/撤退（`shouldAIChase`/`shouldAIAttack`）、`addCombatIntent` 供对方做“被攻击记忆”，并在 `WarlordBehaviour` 里受 `TeamOrder = STAND_GROUND/FLEE` 约束（`team_order.h`）。
- **仆从**：`MonsterAIFactory::collective(col)` = `{AvoidFire(10), AdoxieSacrifice(9), EffectsAI(6), ByCollective(2), ChooseRandom(Rest/MoveRandomly, {3,1})(1)}`，`pickItems=false`（`monster_ai.cpp:1290-1301`）。`ByCollective::getMove()` 用 `getFirstGoodMove` 固定顺序：先 `equipOwnedItems`（自动穿戴归属于自己的装备）、`getFighterMove`（有队伍时优先战斗/按队令）、`steedOrRider`（上下马）、`followTeamLeader`、`priorityTask`、`goToAlarm`、`normalTask`、`newEquipmentTask`、`newStandardTask`（`monster_ai.cpp:817-1108`）。`newStandardTask` 在 `cantPerformTasks(creature)` 为真时直接 `return NoMove`，否则 `getStandardTask()`：
  - 当前活动为 `IDLE` 或不再合法 → `setMinionActivity(IDLE)` → `setRandomTask()`：遍历 `canChooseRandomly` 的活动，收集“已有任务或 IDLE”及 `generate()` 结果，`Random.choose` 一个并切换活动；
  - 当前活动 `finishTime < localTime` → 重置为 IDLE；
  - 先尝试 `MinionActivities::generateDropTask()`（非 HAULING 活动且背包有该存回的物品时优先）→ `getExisting()` → `generate(activity)`；失败则 `creature->wait()`（`monster_ai.cpp:960-1040`）。
- **敌对村庄**：`VillageControl`（见 §4.4），其成员也走 `MonsterAIFactory::collective` 的同一套 `ByCollective`，只是被 `Collective::setPriorityTask` 注入 `Task::withTeam/duelTask/allianceAttack` 等长任务。

### 4.3 发现 3：`Task` 组合子与 `TaskMap` 多索引是“矮人要塞式工作调度”的核心

- 任务工厂（`task.h:52-135`、`task.cpp`）：`construction(166)`、`destruction(253)`、`pickAndEquipItem(288)`、`equipItem(292)`、`applySquare(468)`（按 `SearchType = LAZY/RANDOM_CLOSE/CONFESSION` 在候选家具中搜索并执行 `APPLY/NONE`）、`archeryRange(558)`、`kill(611)`、`torture(615)`、`disassemble(619)`、`sacrifice`、`disappear(642)`、`chain(704/708/712)`、`explore(748)`、`abuseMinion(789)`、`attackCreatures(827)`、`stealFrom(831)`、`campAndSpawn(916)`、`killFighters(965)`、`consumeItem(992)`、`copulate(1038)`、`consume(1075)`、`eat(1155)`、`goTo(1195)`、`goToTryForever(1199)`、`dance(1232)`、`stayIn(1282)`、`idle(1305)`、`activitySuccess(1329)`、`alwaysDone(1378)`、`doneWhen(1382)`、`follow(1418)`、`transferTo(1458)`、`goToAndWait(1520)`、`wait(1552)`、`whipping(1589)`、`dropItems*(1614-1708)`、`pickUpItem(1803)`、`spider(1853)`、`withTeam(1899)`、`allianceAttack(1939)`、`duelTask(2028)`。每个任务返回 `MoveInfo{ double value; function<void(Creature*)> action; }`，`value` 默认 1，特殊任务可能给出更低分以便等待。
- 关键组合语义：`Chain` 顺序执行并在某步 `isDone()` 后推进；`AlwaysDone` 永远不标记完成（用于持续跟随）；`DoneWhen(task, predicate)` 用 `TaskPredicate`（`outsidePositions`/`always`）判定完成；`WithTeam(col, teamId, task)` 让队员受队伍状态约束；`AllianceTask` 在盟军全部进入 `targetArea`（敌方领地扩展 10 格）前原地 `wait()`，之后才委派主任务（`task.cpp:1906-1953`）；`DuelTask` 用 `DuelState` 同步双方是否接受决斗；`CampAndSpawnTask` 在目标领地外沿选营地，等 `attackCountdown`（30–60）后 `CreatureList::generate` 召唤 `attackTeam` 去打 `target->getLeaders()`，可重复 `numAttacks` 次（`task.cpp:840-963`）。`AttackCreatures::getNextCreature` 里可见性判断被“Temporarily disabled”（`task.cpp:807`、`task.cpp:930`），攻击者会朝任何已知目标位置寻路。
- `TaskMap`（`task_map.h:60-79`、`task_map.cpp`）：`addTask` 同时写 `positionMap`、`taskById`、`taskByActivity`、`activityByTask`、`tasks`；`addTaskFor` 额外绑定 `taskByCreature/creatureByTask`；`removeTask` 必须清理全部索引并用 `CHECK(taskByCreature.getSize() == creatureByTask.getSize())` 防漏；`tick()` 移除 `isDone()` 任务，对 `!canPerformByAnyone()` 的任务在 `taskByActivity` 与 `cantPerformByAnyone` 之间迁移（例如资源不足/条件消失），恢复后再迁回（`task_map.cpp:39-62`）。`getClosestTask`（`task_map.cpp:64-123`）在 `priorityOnly` 时只扫 `priorityTaskByActivity[activity]`，否则扫 `taskByActivity[activity]`；候选必须 `canPerform(creature, movementType)`、未完成、非延迟、`pos->canNavigateToOrNeighbor(...)`，且若已有 owner，必须 `task->canTransfer() && 新距离 < 旧距离 && 新距离 <= 6` 才能抢。

### 4.4 发现 4：敌对村庄的“触发器概率 → 组队 → 跨模型突袭 → 伏击/赎金/决斗”完整链路

`VillageBehaviour`（`village_behaviour.h:18-44`）持 `minPopulation/minTeamSize/triggers/attackBehaviour/ransom/ambushChance/duelChance`。`getTriggerValue(trigger, self)`（`village_behaviour.cpp:169-241`）先用 `game->passesMaxAggressorCutOff(self->collective->getModel())` 与“MAIN 反派需先击败 3 个 LESSER”做节奏闸门（`SelfVictims/StolenItems` 可越过），然后按触发器返回概率上界 × 分段响应：`powerClosenessFun`（比值 <0.4 为 0，0.4–1 立方上升，1–2 三次下降，>2 为 0.5/(a-1)；`village_behaviour.cpp:73-86`）、`victimsFun`（1/2/≤3/≤5/>5 → 0/0.1/0.3/0.7/1.0）、`populationFun`（超出 `minPopulation` 比例分档）、`goldFun`、`finishOff`（`maxEnemyPower` 与当前 power 比值）、`roomTrigger = probPerSquare × 已建数量`、`MiningInProximity = entryMaxProb(1/20) × entries`、`Proximity` 仅当两模型 `dist8 == 1`、`Timer` 比较全局时间、`NumConquered` 按已征服的 LESSER/MAIN 数。`getAttackProbability` 取所有触发器最大值（`village_behaviour.cpp:243-256`）。

`VillageControl::update`（`village_control.cpp:413-462`）每 tick 做：非 active 时把领外成员拉回领地；`considerAcceptingPrisoners()`（领地内被 STUN 的敌人转为囚犯，否则中止）；`considerCancellingAttack()`；`acceptImmigration()`；`healAllCreatures()`；给所有人形战士挂 `BRIDGE_BUILDING_SKILL` 永久 Buff；清理已无任务的队伍（注意此处 `return` 在循环体内，只处理第一个队伍，见 §12）；对 `DEMON_DEN` 的特殊脱困；最后以 `Random.chance(updateFreq=0.1)` 抽帧，`prob = behaviour->getAttackProbability(this) / updateFreq`，命中后 `Random.chance(prob)`，再判 `duel = 有 LEADER && 敌方只有 1 个 LEADER && Random.chance(duelChance)`，`getAttackers()` 返回 `minTeamSize` 到 `min(空闲战士数, 总人数 - minPopulation)` 的随机子集。`launchAttack(attackers, duel)`（`village_control.cpp:185-217`）：对骑手强制上马 → `game->transferCreature(c, enemy->getModel())` 传送 → 若 `ransom` 且敌方金币达标则计算 `max(ransom.second, Random.getDouble(ransom.first*0.6, ransom.first) * hisGold)` → 建 `TeamId`、`activate`、`freeTeamMembers` → 每人 `Task::withTeam(col, team, behaviour->getAttackTask(this))`（必要时包 `Task::duelTask`）并 `setPriorityTask` → 向敌方 `control->addAttack(CollectiveAttack{attackTasks, collective, attackers, ransom})`。`considerVillainAmbush(travellers)`（`village_control.cpp:219-283`）以 `ambushChance` 在旅行者周围 `maxDist=3` 的 BFS 环上选“在旅行者视野内且可站”的格子，要求格子数 ≥ 攻击者数，把攻击者直接 `moveCreature`/`transferCreature` 到环上并给一个旅行者 `addCombatIntent(CHASE)`。`launchAllianceAttack` 用 `Task::allianceAttack(allies, enemy, getKillLeaderTask(enemy))` 给全员派任务（`village_control.cpp:285-308`）。

### 4.5 发现 5：寻路、空间查询与视野——代价感知 A* + 惰性扇区 + 四象限 FOV

- **寻路**：`LevelShortestPath::makeShortestPath`（`shortest_path.cpp:259-302`）在 `Level` 上按 `MovementType` 取 `sectors` 与“去掉架桥/拆墙能力”的 `movementSectors`，构造 `entryFun`：`from` 格 1.0；不在扇区 ∞；否则 `Position::getNavigationCost`：扇区内有生物 5.0、无生物 1.0；可拆墙 `1 + strength/10`；可架桥且地面非己方 10；其余 ∞（`position.cpp:1158-1170`）。`directionsFun` 在 8 方向外，若当前格有 `PORTAL` 用途家具且配对传送门在同层，则追加“跳到传送门”的额外方向（`shortest_path.cpp:276-282`）。前向 `lengthFun = 2 * min(dist8 + 0.01*distD, dist1 + dist2)`（到最近传送门距离），`mult != 0` 时先精确搜到 `revShortestLimit = 15`，再以 `mult * dist` 为初值反向搜到 `from`，搜索区域裁剪为起终点外扩 `margin = 15` 的矩形（`shortest_path.cpp:283-300`、`shortest_path.cpp:159-187`）。A* 用 `priority_queue<QueueElem>`（按 `value` 小顶、同值按坐标字典序保证确定性），`DistanceTable` 用版本计数器实现 O(1) 清空（`shortest_path.cpp:34-57`、`shortest_path.cpp:110-157`）。`Dijkstra`（多源，带 `maxDist`）用于 `Connector`、`RandomLocations` 等生成与“附近可达点”查询（`shortest_path.cpp:350-399`），`BfSearch` 用于布尔可达集。
- **空间索引**：`CreatureBucketMap`（`bucket_map.h`）按格子分桶支持矩形范围取生物；`Territory` 维护 `PositionSet` 与 `extendedCache`（半径区间 → 扩展点集，`territory.h:11-37`）；`PositionMatching` 给工作点/物品找匹配位置；`KnownTiles` 维持 `known` 与 `border`（战争迷雾边缘）两个集合（`known_tiles.h:26-38`）。
- **视野**：`FieldOfView` 按 `VisionId`（NORMAL/ELF/ARCHER）各存一张 `blocking: Table<bool>` 与每格的 `Visibility`（61×61 bitset + `visibleTiles: vector<SVec2>`，`field_of_view.h:34-60`）。`Visibility` 构造对 4 个象限各调用一次递归 `calculate()`（DDA 式扫描，处理阻挡后递归下一行，`field_of_view.cpp:88-124`），`canSee(from,to)` 先判 `(from-to).lengthD() > 30` 再查位图，按需懒创建（`field_of_view.cpp:58-66`）。`squareChanged(pos)` 更新 `blocking[pos]`，并让周围 `sightRange` 内能看到该格的 `Visibility` 缓存失效重建（`field_of_view.cpp:67-76`）。`Level::canSee` = `isWithinVision`（距离 ≤ `Level::sightRange=100` 且 `vision.canSeeAt(getLight(to), dist)`，其中 `light>=0.8 || dist<=5 || nightVision`，`vision.cpp:12-27`）且 `FOV.canSee`。
- **扇区与连通性**：见精华 5 与 §3。`Position::updateConnectivity()` 在每次可通行性变化（建/拆墙、门、桥、气体跨阈值、传送门）后被调用，遍历 `level->sectors` 中所有已有 `MovementType`，`canNavigateCalc(elem.first)` 真则 `add(coord)` 否则 `remove(coord)`；`WALK` 扇区成员资格变化时广播 `EventInfo::MovementChanged`，`Collective::onEvent` 借此调用 `positionMatching->updateMovement(info.pos)` 刷新“可达工作点”缓存（`position.cpp:1062-1077`、`collective.cpp:838-840`）。

### 4.6 发现 6：AI 从感知到完成任务的完整决策链（以“矿工在领地内挖墙”为例）

1. `Model::update` 从 `TimeQueue` 取出该矿工 → `Creature::makeMove` 调栈顶 `Controller`（`Monster`）→ `MonsterAI::makeMove`。
2. 行为评分：`ByCollective::getMove()` 先 `equipOwnedItems`（把归属自己的镐穿上）→ 无骑乘、非战斗、无队伍 → `priorityTask` 检查该生物是否有 priority 任务（通常无）→ 遍历 `ENUM_ALL(MinionActivity)` 找 `isAvailable` 且 `getClosestTask` 命中者（如 `DIGGING`）→ `takeTask` → `task->getMove(creature)`。
3. 任务生成：`MinionActivities::generate(col, c, DIGGING)` 在 `CollectiveConfig::getActivityInfo` 的 `FURNITURE` 分支里找家具位置，生成 `Task::applySquare(col, squares, searchType, APPLY)` 或施工/挖掘专用任务（`minion_activity.cpp:261-300`）；若 `TaskMap` 中已有同活动任务则由 `getClosestTask` 直接复用。
4. 每回合的执行：`Task::getMove` 内部可能需要 `moveTowards(target)`（触发 `LevelShortestPath` 寻路）或对相邻墙调用 `destroy(direction, DestroyAction)`；`CreatureAction::perform` 执行，`spendTime` 推进时间，`Level::destroy` 移除家具并触发 `FurnitureRemoved`/`Position::updateConnectivity`/`renderUpdates`，`Collective::onEvent` 回收建造计划并按条件完成/取消任务（`task.cpp`、`collective.cpp:763-860`、`position.cpp:1062`）。

## 5. 宏观系统

### 5.1 发现 1：世界地图是 `100×65` 的站点表，地形由随机布局 DSL 的 token 生成

`Campaign`（`campaign.h:22-106`）的 `sites: Table<SiteInfo>` 大小来自 `campaign_info.txt`：`size = {100 65}`、`mapZoom = 2`、`minimapZoom = 2`、`maxMainVillains = 12`、`maxLesserVillains = 12`、`maxMinorVillains = 16`、`maxAllies = 8`、`initialRadius = 14`。`CampaignBuilder::getTerrain()`（`campaign_builder.cpp:68-91`）用 `ContentFactory::randomLayouts.at(worldMapId)`（来自 `world_maps.txt` 的 `WORLD_MAPS "world_map"` / `WORLD_MAPS1 "world_map_test"`）在 `LayoutCanvas` 上最多重试 20 次生成 token 表，再逐格解释：`blocked` → 不可通行；等于某个 `tilePaths.definitions` 的 `viewId` → 记录 `viewId`；等于某 `BiomeId` → 记录 `biome`。`setPlayerPos` 清空旧格的 `dweller` 并写入 `KeeperInfo{playerViewId, tribe}`，并 `updateInhabitants()` 生成该格“居民预览”（`campaign_builder.cpp:65-72`）。

### 5.2 发现 2：反派/盟友/退休站点按“类型 × 距离带”放置，形成难度梯度

`CampaignBuilder::placeVillains`（`campaign_builder.cpp:201-249`）与 `placeVillains(… villains, count, Range playerDist)`（`:144-190`）：先构造 `blocked` 表（地形 `blocked` + 玩家周围 5 格半径不可放），把 `allMainVillains` 分为 `alwaysPresent`（终局反派）与普通；若有 `RetiredGames`，把最多 `min(getNumActive(), min(numMain, maxRetired=10))` 个退休玩家地牢作为 `RetiredInfo` 追加进 `endGameVillains`。放置顺序与距离带：

- MAIN：从 `Range(0, 1000)` 随机（打乱后取 `counts.numMain - numAlwaysPresent`）；
- LESSER：前 3 个放在 `Range(1, initialRadius=14)`，其余放在 `Range(16, 1000)`；
- MINOR / ALLY：`Range(0, 1000)`；
- `endGameVillains`：距离 `Range((width - mapMargin)/2 - 5, 1000)`，即世界地图中线以后（`mapMargin=10`）。

每个站点放置时以 `Rectangle::centered(v, 5)` 标记占用，且要求该格有 `biome` 并与反派 `enemyInfo.getBiome()` 匹配（若指定）。`prepareCampaign`（`campaign_builder.cpp:292-412`）是一个大循环：生成地形 → 随机选 `isGoodStartPos` 的玩家起点（避开 `initialRadius+1` 边距）→ `placeVillains`（失败超过 300 次 `USER_FATAL`）→ 进入 `view->prepareCampaign(...)` 菜单交互，用户可 `REROLL_MAP`、`UPDATE_MAP`、`SET_POSITION`、`CHANGE_WORLD_MAP`、`UPDATE_OPTION`（改主/次/小反派与盟友数量、经验倍率、无尽敌人、侵略等级）、`CONFIRM`/`CANCEL`；每次重掷都重新 `getTerrain` 与 `refreshInfluencePos`。

### 5.3 发现 3：宏观与微观的耦合点是 `Model` 与 `campaign` 的“影响范围/侵略上限/战役难度”

- 模型间**距离**：`Game::getModelDistance(c1, c2) = c1->getModel()->position.dist8(c2->getModel()->position)`（`game.cpp:550-552`）；`Campaign::getBaseLevelIncrease(Vec2)` 与 `passesMaxAggressorCutOff(Vec2)` 基于 `belowMaxAgressorCutOff` 表，`refreshMaxAggressorCutOff()` 在确认战役时刷新（`campaign.h:82-96`、`campaign_builder.cpp:400`）。
- **站点活跃度**：`Game::isVillainActive(col)` = 该模型是主模型，或 `campaign->isInInfluence(m->position)`（`game.cpp:443-448`）；`campaign->refreshInfluencePos()` 维护 `influencePos: set<Vec2>`。只有活跃反派在 `Game::tick` 里执行 `Collective::update`；非活跃模型的村庄靠 `VillageControl::update(false)` 的降级逻辑维持。
- **突袭与同盟**：`Game::considerAllianceAttack()`（`game.cpp:901-923`）每 tick `Random.roll(1000)`，当 MAIN 反派 ≥2、且其中至少 `size-1` 个的触发器 `value > 0` 时，所有候选互相 `launchAllianceAttack(其他候选)` 并给玩家 `addAllianceAttack(candidates)` 播报；`allianceAttackPossible` 初始在 RELEASE 下 `Random.roll(3)` 才为真（`game.cpp:146-150`），每局最多一次。
- **全局太阳**：`Game` 持 `SunlightInfo` 与 `sunlightTimeOffset`（若 Keeper 有 `SUNLIGHT_VULNERABLE` 则偏移 `1501_visible` 让开局在夜晚，`game.cpp:166-170`），每个模型有 `defaultMusic` 与 `biomeId`，在 `Game::tick` 统一更新；`Game::getCurrentMusic` 根据昼夜/战斗切换（`game.cpp:570-576`、`main_loop.cpp:333-336`）。
- **无尽敌人**：`ExternalEnemies` 构造时预生成 500 波 `EnemyEvent{enemy, attackTime, viewId}`：`attackTime = 1800 + max(0, i * 1200 + random(-450, 451))`，对每个波次随机选一个 `maxOccurences > 0` 且 `attackRange.contains(attackTime)` 的敌人；`combatExperience = max(0, attackTime/1000 - 10)` 随波次提升（`external_enemies.cpp:25-52`）。`update` 在 `startTime` 后把 `localTime` 归一化，`popNextWave` 到达时刻即按 `behaviour`（`KillLeader/KillMembers/StealResource/CampAndSpawn/HalloweenKids`）生成生物在 `StairKey::transferLanding()` 落地、以 `MonsterAIFactory::singleTask(task)`（非 `HalloweenKids` 时）驱动并 `addAttack(CollectiveAttack)`（`external_enemies.cpp:102-129`、`external_enemies.cpp:54-86`）。

### 5.4 发现 4：村庄是“有经济、有领地、有领袖、有士气”的完整阵营

`Collective` 统一承载玩家与 AI（见 §1.2 与精华 12）：AI 村庄同样有 `workshops`、`immigration`、`technology`、`constructions`、`zones`、`minionEquipment`、`teams`、`dungeonLevel`、`config`。AI 不造东西？不：`Collective::tick` 的 `updateConstructions`（`collective.cpp:1328-1343`）和 `updateGuardTasks`（`:565-587`）对 AI 也生效，AI 的建造计划来自 `level_maker.cpp` 的 `CollectiveBuilder`（如堡垒/村庄布局会在建图时直接放好家具与 `ImmigrantInfo`）。AI 村庄的“经济”体现在 `Workshops::Type::updateState` 自动为队列中可支付的物品扣资源（`workshops.cpp:53-60`）、`Immigration::update` 根据吸引力/领地/家具/定居者产生候选（`immigration.cpp:652-685`）、`VillageControl::acceptImmigration` 自动接受（`village_control.cpp:361-365`）。士气与叛逃：`Collective::onEvent` 中 `CreatureKilled` → `decreaseMoraleForKill(killer, victim)` / `addMoraleForKill`（`collective.cpp:763-860`、`collective.cpp:860-905`）；`considerRebellion` 每 tick 以 `getRebellionProbability()/1000` 概率让玩家囚犯挣脱、改为 `Monster` 控制器朝 `transferLanding` 逃跑并 `disappear`（`collective.cpp:540-556`）。`Collective::getDangerLevel()` = 所有 `FIGHTER` 的 `getDifficultyPoints()` 之和 + 150 × 已建 `IMPALED_HEAD` 数，带缓存并在 `tick` 中清零（`collective.cpp:1374-1385`、`collective.cpp:621`）。

### 5.5 发现 5：政治/外交是极简的“阵营类型 + 触发器 + 同盟攻击”，没有持续外交状态机

`Tribe` 只有 `isEnemy`、`addEnemy`、`getFriendlyTribes`、`onMemberKilled`、`onItemsStolen`（`tribe.h:88-105`），`TribeSet` 是 `bitset<32>`；`TribeId` 是一组预定义常量（monster/pest/wildlife/human/elf/…/retiredKeeper 共 17 种，`tribe.h:26-43`）。`VillainType` 决定大地图身份（MAIN/LESSER/MINOR/ALLY/PLAYER/NONE/RETIRED），`EnemyAggressionLevel`（NONE/MODERATE/EXTREME）只是对 `VillageBehaviour::triggers` 做增删（`village_control.cpp:170-184`）；`ConquerCondition` 决定“怎样算征服一个阵营”（`KILL_LEADER`/`KILL_FIGHTERS_AND_LEADER`/`DESTROY_BUILDINGS`/`NEVER`，`conquer_condition.h`）。玩家与 AI 的“外交”通过 `PlayerControl::onEvent` 的 `ConqueredEnemy`/`Alarm`/`CreatureStunned` 等事件与 `CollectiveWarnings` 呈现，没有强制的停战/结盟协议——唯一的“同盟”是 `ALLY` 类型反派与 `allianceAttack`。
