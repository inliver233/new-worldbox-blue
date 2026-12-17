# 07-keeperrl 附录：数据结构、常量、算法与证据索引

> 本附录是 `REPORT.md` 的证据底稿。所有 `路径:行号` 均对应 `repos/07-keeperrl` 下 commit `95d2be4e97db2243210a71918e36a533ad94dcd1` 的工作树；行号可能因后续提交略偏移，但符号名均可 `rg` 定位。正文为简体中文，标识符保留原文。

## A. 核心数据结构字段表

### A.1 `TimeQueue`（`time_queue.h:35-85`、`time_queue.cpp`）

| 字段 | 类型 | 语义 | 布局/容器选型 |
|---|---|---|---|
| `creatures` | `vector<PCreature>` | 本队列拥有的全部生物（所有权） | 向量保存 `OwnerPointer`（内部 `shared_ptr`），`removeCreature` 线性查找后 `removeIndexPreserveOrder` |
| `queue` | `map<ExtendedTime, Queue>` | 按“下次行动时间（含 extraTurn 半回合标志）”分桶 | 有序 `std::map`，`begin()` 即最早行动者；每桶有独立 `players/nonPlayers` 两个 `deque` 与 `orderMap` |
| `timeMap` | `EntityMap<Creature, ExtendedTime>` | 生物 → 当前时间戳的反查（O(1) 哈希） | 基于 `UniqueEntity<Creature>::Id` 的开放寻址哈希表 |
| `Queue::players` / `nonPlayers` | `deque<Creature*>` | 同时间桶内玩家优先于非玩家；`orderMap` 存稳定顺序号 | `deque` 支持 `push_front`（`moveNow`）与 `push_back`（`postponeMove`）；`erase` 置 `nullptr` 后由 `clearNull()` 惰性裁剪 |
| `ExtendedTime` | `{LocalTime time; bool extraTurn}` | 逻辑时间 + “额外行动”半回合 | 比较规则：同时间先于 `extraTurn`；`getDouble()` 对 `extraTurn` 加 0.5 |

### A.2 `Model`（`model.h:99-160`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `levels` | `vector<PLevel>` | 该模型全部层级（地面、地牢、上/下层、分支） |
| `mainLevels` / `upLevels` | `vector<Level*>` | 主地牢（depth≥0）与地上高地（depth<0）的索引 |
| `cemetery` | `PLevel` | 100×100 的“墓地”层，死亡生物统一转移至此（`model.cpp:200-204`） |
| `collectives` | `vector<PCollective>` | 阵营（玩家/村庄/野生动物）列表 |
| `timeQueue` | `HeapAllocated<TimeQueue>` | 生物行动调度 |
| `deadCreatures` | `vector<PCreature>` | 死亡但未销毁的生物（延迟回收/统计） |
| `lastTick` | `LocalTime` | 已 tick 到的逻辑时间 |
| `currentTime` | `double` | 模型局部时钟（`getLocalTimeDouble`） |
| `stairNavigation` | `HashMap<MovementType, HashMap<StairKey,int>>` | 按移动类型缓存的楼梯连通分量，每 tick 清空（`model.cpp:162`） |
| `eventGenerator` | `OwnerPointer<EventGenerator>` | 事件总线（监听者存弱指针） |
| `externalEnemies` | `heap_optional<ExternalEnemies>` | 无尽模式/延长战役的波次表 |
| `portals` | `HeapAllocated<Portals>` | 传送门配对 |
| `position` | `Vec2` | 大地图坐标（决定站点间距离、突袭方向） |
| `biomeId` | `BiomeId` | 站点群系 |

### A.3 `Level` 与地图表示（`level.h:90-234`、`square.h`、`square_array.h`、`furniture_array.h`）

| 字段 | 类型 | 语义/布局 |
|---|---|---|
| `squares` | `HeapAllocated<SquareArray>` | `Table<PSquare> modified` 稀疏表 + 共享 `readOnly` 默认方格；未修改格不分配（`square_array.h:8-37`） |
| `furniture` | `HeapAllocated<FurnitureArray>` | `EnumMap<FurnitureLayer, ReadWriteArray<Furniture, FurnitureParams>> built` + 每层 `HashMap<Vec2, Construction>` 施工中计划（`furniture_array.h:12-37`） |
| `territory` | `Table<Collective*>` | 格子 → 领地归属，每 tick 全表重建（`model.cpp:149-158`） |
| `renderUpdates` / `memoryUpdates` | `Table<bool>` | 脏标记；`renderUpdates` 不序列化且初值全 `true`，`memoryUpdates` 参与存档（`level.h:186-188`） |
| `tickingSquares` | `set<Vec2>` | 需要每 tick 更新的格子（气体、燃烧、物品） |
| `tickingFurniture` | `HashMap<pair<Vec2,FurnitureLayer>, double>` | 值=概率；≤0 时从家具 `tickType` 解析（`level.cpp:588-602`） |
| `burningFurniture` | `HashSet<pair<Vec2,FurnitureLayer>>` | 着火/有血迹的家具有序集合 |
| `fieldOfView` | `mutable EnumMap<VisionId, FieldOfView>` | 按视野类型（NORMAL/ELF/ARCHER）缓存的可见格 bitset |
| `blocking`（FieldOfView） | `Table<bool>` | 不可透视表，每格变动 `squareChanged` 时重算受影响视野 |
| `sectors` | `mutable HashMap<MovementType, Sectors>` | 按移动类型惰性生成连通分量（`level.cpp:661-676`） |
| `lightAmount` / `lightCapAmount` / `sunlight` / `covered` | `Table<double/bool>` | 光照模型：`getLight = min(1, max(0, min(covered?1:lightCap, lightAmount + sunlight*sunlightAmount)))`（`level.cpp:267-271`） |
| `creatures` + `creatureIds` | `vector<Creature*>` + `EntitySet<Creature>` | 有序列表 + ID 哈希集合 |
| `bucketMap` | `HeapAllocated<CreatureBucketMap>` | 区域/分桶空间索引，供 `getAllCreatures(Rectangle)` 快速范围查询 |
| `landingSquares` | `unordered_map<StairKey, vector<Position>>` | 楼梯键 → 落点列表 |
| `depth` / `mainDungeon` / `below` / `above` / `mountainLevel` | `int/bool/Level*/Table<int>` | Z 层链与“挖穿到上一层露天空洞”的每格山体高度 |

方格本体 `Square`（`square.h:93-109`）：`HeapAllocated<Inventory> inventory`（物品索引）、`Creature* creature`、`optional<StairKey> landingLink`、`HeapAllocated<TileGas> tileGas`、`mutable optional<Creature::Id> lastViewer`、`unique_ptr<ViewIndex> viewIndex`（渲染缓存）、`optional<TribeId> forbiddenTribe`、`bool onFire`。

### A.4 `Creature` 关键状态（`creature.h:360-480`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `attributes` | `HeapAllocated<CreatureAttributes>`（`creature_attributes.h:149-189`） | `attr: HashMap<AttrType,int>`、`expLevel: HashMap<AttrType,double>`、`maxLevelIncrease`、`permanentEffects: EnumMap<LastingEffect,int>`、`lastingEffects: EnumMap<LastingEffect,GlobalTime>`、`body`、`spellSchools/spells`、`minionActivities`、`inventory`、`specialAttr` |
| `position` | `Position{Vec2 coord; Level* level; bool valid}`（`position.h:177-183`） | 值类型句柄；`Position` 可通过 `level` 访问 `Square/Furniture` |
| `equipment` | `HeapAllocated<Equipment>`（`equipment.h:52-56`） | `Inventory inventory`；`EnumMap<EquipmentSlot, vector<Item*>> items`；`vector<Item*> equipped`；11 个槽位枚举见 `equipment_slot.h:5-17` |
| `shortestPath` | `heap_optional<LevelShortestPath>` | 上一次寻路缓存；`getCurrentPath` 保留供 UI 显示 |
| `controllerStack` | `vector<PController>` | 可推/弹的控制器栈（AI→玩家附身→Warlord 指令等） |
| `buffs` / `buffCount` / `buffPermanentCount` | `vector<pair<BuffId,GlobalTime>>` + 两个哈希计数 | 带时限的 Buff 与永久层数（`processBuffs` 每 tick 遍历，`creature.cpp:1440-1490`） |
| `visibleEnemies` / `visibleCreatures` | `mutable optional<pair<MoveId, vector<Creature*>>>` | 以 `(moveCounter, LevelId)` 为键的每回合可见缓存 |
| `privateEnemies` | `EntityMap<Creature, GlobalTime>` | 私人仇恨，超时 `50_visible` 自动过期（`creature.cpp:1407-1409`） |
| `combatExperience` / `teamExperience` / `leadershipExp` | `double/double/bool` | 战斗经验与团队经验（`updateTeamExperience` 把队伍最高经验分给队员，`collective.cpp:497-513`） |
| `companions` | `vector<CompanionGroup>` | 召唤/随从组（`summonFreq` 概率补员，`creature.cpp:1512-1545`） |
| `kills` / `killTitles` / `points` | 向量与整数 | 击杀记录、击杀头衔、难度积分 |
| `duelInfo` / `lastCombatIntent` / `phylactery` / `automatonParts` / `butcherInfo` | 各类 `optional` | 决斗、最近战斗意图（供撤退/追击）、命匣、自动机部件、屠村记录 |

### A.5 `Collective` 与生产/任务（`collective.h:199-350`、`collective_config.h`、`task_map.h`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `creatures` / `byTrait` / `populationGroups` | 向量 + `EnumMap<MinionTrait, vector<Creature*>>` | 成员列表按 `MinionTrait`（FIGHTER/LEADER/WORKER/PRISONER/AUTOMATON/NO_LIMIT/NO_AUTO_EQUIPMENT/SUMMONED/FARM_ANIMAL 等）建索引 |
| `currentActivity` | `EntityMap<Creature, CurrentActivity{activity, finishTime}>` | 当前活动与活动时长锁定；切换活动需 `freeFromTask`（`collective.cpp:327-337`） |
| `taskMap` | `HeapAllocated<TaskMap>` | 任务池（见下） |
| `minionEquipment` | `HeapAllocated<MinionEquipment>` | 装备归属与自动分配 |
| `workshops` | `unique_ptr<Workshops>` | `map<WorkshopType, Type>`，`Type` 持 `options: vector<Item>`、`queued: vector<QueuedItem>`、`debt`（`workshops.cpp:22-27`） |
| `furnace` / `zones` / `dancing` / `immigration` / `technology` | 各自堆对象 | 熔炉、区域（`ZoneId` 9 种：FETCH_ITEMS、PERMANENT_FETCH_ITEMS、STORAGE_EQUIPMENT、STORAGE_RESOURCES、QUARTERS、LEISURE、GUARD1-3，`zones.h:10-20`）、舞蹈、移民、科技 |
| `territory` / `knownTiles` | `Territory`（`PositionSet allSquares` + `vector` + `centralPoint` + 扩展半径缓存）；`KnownTiles{known, border}` | 领地与已探索格 |
| `constructions` | `ConstructionMap` | `EnumMap<FurnitureLayer, PositionMap<FurnitureInfo>>` + `furniturePositions` + `unbuiltCounts` + `debt`（`construction_map.h:64-72`） |
| `config` | `CollectiveConfig` | `immigrantInterval`、`maxPopulation`、`conquerCondition`（`KILL_LEADER/KILL_FIGHTERS_AND_LEADER/DESTROY_BUILDINGS/NEVER`，`conquer_condition.h`）、`canEnemyRetire`、`requireQuartersForExp` 等 |
| `villainType` / `enemyId` / `discoverable` | `VillainType`/`optional<EnemyId>`/`bool` | 大地图角色分类（MAIN/LESSER/MINOR/ALLY/PLAYER/NONE/RETIRED） |

`TaskMap`（`task_map.h:60-79`）字段：`tasks: vector<PTask>`、`taskById: EntityMap<Task,Task*>`、`positionMap: EntityMap<Task,Position>`、`reversePositions: HashMap<Position, vector<Task*>>`、`taskByCreature` 与 `creatureByTask`（一一对应，`freeTask` 用 `CHECK` 校验）、`taskByActivity: EnumMap<MinionActivity, vector<Task*>>`、`priorityTaskByActivity: EnumMap<MinionActivity, IndexedVector<Task*, Id>>`、`priorityTasks: EntitySet<Task>`、`delayedTasks: EntityMap<Task,LocalTime>`、`completionCost: EntityMap<Task,CostInfo>`、`marked`/`highlight`。

### A.6 内容与活动数据（`content_factory.h:47-118`、`buff_info.h`、`campaign.h`）

| 结构 | 关键字段 | 说明 |
|---|---|---|
| `ContentFactory` | `furniture: FurnitureFactory`、`creatures: CreatureFactory`、`itemFactory`、`technology`、`workshopGroups`、`immigrantsData`、`buildInfo`、`villains`、`zLevels`、`resources`、`enemies`、`externalEnemies`、`biomeInfo`、`randomLayouts: map<RandomLayoutId, LayoutGenerator>`、`mapLayouts`、`attrInfo`、`buffs`、`bodyMaterials`、`achievements`、`worldMaps` 等约 40 个成员 | 既是数据注册表也是可序列化存档；`merge()` 合并退休模型/其他 mod 的工厂（`content_factory.cpp:475-492`） |
| `BuffInfo`（`buff_info.h:28-55`） | `name/adjective/description`、`startEffect/tickEffect/endEffect: optional<Effect>`、`consideredBad`、`combatConsumable`、`stacks`、`canWishFor`、`defenseMultiplier`、`specialAttr`、`hiddenPredicate`、`efficiencyMultiplier` | 数据驱动 Buff 完全不写 C++ 逻辑，靠 `Effect` 变体组合 |
| `Campaign`（`campaign.h:22-106`） | `sites: Table<SiteInfo>`、`playerPos`、`baseModel`、`defeated: Table<bool>`、`influencePos: set<Vec2>`、`mapZoom`、`expIncrease`（默认 3） | 大地图是 `100×65` 的 `SiteInfo` 格（`campaign_info.txt`），每格 `dweller` 是 `variant<VillainInfo, RetiredInfo, KeeperInfo>` |
| `SiteInfo` | `viewId`、`biome`、`dweller`、`blocked`、`inhabitants` | 站点最小单位；`RetiredInfo{SavedGameInfo, SaveFileInfo}` 指向一份 `.sit` 存档 |

## B. 关键常量与参数表

| 常量/参数 | 值 | 位置 | 作用 |
|---|---|---|---|
| `Level::getMaxBounds()` | `Rectangle(360, 360)` | `level.cpp:175-177` | 全游戏地图/静态表上限，寻路/脏表按此预分配 |
| `Level::sightRange` | `100` | `level.h:173` | `isWithinVision` 的最大视线距离 |
| `FieldOfView::sightRange` | `30` | `field_of_view.h:33` | 可见性 bitset 半径（`(2×30+1)²`） |
| `darkViewRadius` | `5` | `vision.cpp:12` | 无光也能看见的半径 |
| `getDarknessVisionThreshold()` | `0.8` | `vision.cpp:24-26` | 光照 ≥0.8 才可在黑暗中看见远处 |
| `getCreatureLightRadius()` | `5.5` | `level.cpp:179-181` | 发光生物/火把光照半径 |
| `getFogVisionCutoff()` | `0.2` | `tile_gas.cpp:26-28` | 气体浓度跨此阈值才更新可见性/连通性 |
| `pauseAnimationRemainder` | `0.99` | `game_time.h:96` | 暂停时把局部时钟推进到小数 0.99 以冻结动画 |
| `DarkView`/`darkViewRadius` 之外：`initialModelUpdate` | `2_visible` | `game.cpp:352` | 所有模型初始化时统一偏移 2 个时间单位 |
| `revShortestLimit` | `15` | `shortest_path.cpp:31` | 反向寻路初始种子半径 |
| `margin`（寻路裁剪） | `15` | `shortest_path.cpp:72` | 反向寻路包围盒外扩 |
| `GameSpeed`（SLOW/NORMAL/FAST/VERY_FAST） | `0.015/0.025/0.04/0.06` | `window_view.cpp:1168-1175` | 主循环每毫秒时间换算系数 |
| `stepTimeMilli` | `3 ms` | `main_loop.cpp:273`、`main_loop.cpp:998` | `Intervalometer` 频率；`Game::update` 的 20ms 预算是 `Clock::getRealMillis()+20`（`main_loop.cpp:322`） |
| `AUTOSAVE2` 默认 | `1500`（visible 时间单位） | `options.cpp:40`、`main_loop.cpp:343-348` | 自动存档间隔；`maxTurns` 传入时退出 |
| `mapBorderUnavailableWidth` | `2` | `level_maker.cpp:2866` | 地图边缘不可用带宽度 |
| `locationMargin` / 玩家出生 `minMargin` | `10` / `20` | `level_maker.cpp:2874`、`level_maker.cpp:2897` | 站点放置边距与距玩家最小距离 |
| `closeToPlayer` 站点距离 | `20..40` | `level_maker.cpp:2932-2936` | 近处村庄距离区间 |
| 出生点资源最大距离 | `30` / `mapWidth/2` | `level_maker.cpp:2487-2505` | 近/远资源斑块约束 |
| `Mountains::varianceM` | `0.45` | `level_maker.cpp:1434` | 山脉噪声倍率；`removeEdge(isMountain, 20)`（`level_maker.cpp:1478`） |
| `campaign_info.txt` | `size={100 65}`、`mapZoom=2`、`minimapZoom=2`、`maxMainVillains=12`、`maxLesserVillains=12`、`maxMinorVillains=16`、`maxAllies=8`、`initialRadius=14` | `data_free/game_config/campaign_info.txt:1-10` | 世界地图规模与反派上限 |
| 反派放置 | `numLesser` 前 3 个距离 `Range(1, initialRadius)`；`endGameVillains` 距离 `(width-margin)/2-5 .. 1000` | `campaign_builder.cpp:220-235` | 大地图难度分层 |
| `ExternalEnemies` | `firstAttackDelay=1800`、`attackInterval=1200`、`attackVariation=450`、`afterWinTurn=15000`、生成 500 波 | `external_enemies.cpp:26-34` | 无尽敌人波次 |
| `VillageBehaviour` 触发器上界 | Power `1/10000`、SelfVictims `1/500`、EnemyPopulation `1/500`、Resource `1/1000`、StolenItems `1/300`、MiningInProximity `1/20`、FinishOff `1/1000`、Proximity `1/5000`、Timer `1/3000`、NumConquered `1/3000`、AggravatingMinions `1/5000` | `village_behaviour.cpp:176-187` | 村庄攻击触发概率 |
| `VillageControl::update` 更新频率 | `0.1`（概率按 `1/updateFreq` 放大） | `village_control.cpp:439-446` | 村庄每 tick 的抽样式判定 |
| 退休村庄硬编码行为 | `minPopulation=24`、`minTeamSize=5`、`RoomTrigger{THRONE, 0.0003}`、`ransom=(0.8, 500..700)` | `game.cpp:280-291` | 玩家退休后成为 AI 反派 |
| 危险任务延迟 | 半径 `10`、延迟 `20_visible`、每 `Random.roll(5)` 检查 | `collective.cpp:630-636`、`collective.cpp:1355` | 敌人靠近时暂停危险区劳工任务 |
| 装备自动分配频率 | 人数 `<10 → 5`、`<50 → 10`、否则 `40` | `monster_ai.cpp:920-928` | 按阵营规模调低重算频度 |
| 私人仇恨超时 | `50_visible` | `creature.cpp:1407` | 私有敌人过期 |
| 守卫任务时长 | `400_visible`；玩家拖动“站岗”任务 `15_visible` | `collective.cpp:570`、`player_control.cpp:2624` | 守卫点 |
| 气体浓度阈值 | 每 tick 效果触发需 `total>0.01` 且 `Random.chance(total)`；低于 `0.1` 直接回落到 permanent | `tile_gas.cpp:59-64` | 毒气/烟雾伤害概率 |
| 伤害曲线 | `minRatio=0.3`、`maxRatio=2.2`、`damageAtOne=0.12` | `creature.cpp:1708-1722` | `getDamage(strength/defense)` 分段线性 |
| 侧翼修正 | `pow(1.07, min(0, cnt))`，`cnt = 1 + PARRY − 敌方邻接 + 友方邻接` | `creature.cpp:1745-1759` | 被包围减防 |
| 战斗经验曲线 | `maxLevelGain=3.0`、`minLevelGain=0.02`、`equalLevelGain=0.5`、`maxLevelDiff=10` | `creature.cpp:1250-1263` | `expIncrease = clamp((3.0−0.5)*attackDiff/10 + 0.5, 0.02, 3.0)` |
| 击杀奖励难度 | `getDifficultyPoints()` 每 `Random.roll(30)` 缓存一次 | `creature.cpp:1413` | 避免每 tick 重算 |
| 存档版本 | `save_version=8104`、`mod_version=Alpha37`；兼容条件 `loadedVersion/100 == saveVersion/100`，退休站点另需 `>=8101` | `appconfig.txt:2-3`、`main_loop.cpp:96-98`、`main_loop.cpp:1311` | 版本迁移 |
| 存档压缩 | `ogzstream` / `igzstream`（gzip）+ cereal 二进制 | `parse_game.h:10-11` | 存档与解锁/高分共用 |
| 制作速度乘数 | `prodMult = 0.15` | `workshops.cpp:77` | `workDone = amount * 0.15 / workNeeded` |
| 光照/效率 | `EFFICIENCY = luxuryEfficiencyMultiplier * lightingEfficiency`，光照 `<0.99` 高亮 `INSUFFICIENT_LIGHT` | `player_control.cpp` `getViewIndex` | 房间质量反馈 |
| 单位精灵格 | `Renderer::nominalSize = 24`、`textSize=19`、`smallTextSize=14` | `renderer.h:28-44` | 渲染统一尺度 |

## C. 核心算法伪代码 / 公式

### C.1 主循环 → 模型 → 时间队列（`main_loop.cpp:273-354`、`game.cpp:388-441`、`model.cpp:116-163`、`time_queue.cpp:195-237`）

```
# 真实时间换算（每帧）
count   = meter.getCount(view.getTimeMilli())        # 每 3ms 计 1
step    = min(1.0, count * (view.getGameSpeed() / 3)) # 非回合制；回合制恒为 1
if maxTurns: step = 1
if isClockStopped(): step = min(step, 0.99 - frac(localTime))  # 冻结动画

# Game::update(step, now+20ms)
while not lastTick or currentTime >= lastTick + 1:
    lastTick += 1; tick(GlobalTime(lastTick))
if not updateModel(currentModel, localTime[curId] + step, deadline):
    localTime[curId] += step; increaseTime(step)   # 同步所有 creature.globalTime

# Game::tick(t): 埋点 turnEvents → updateSunlightMovement() → 遍历 collective.update(active) → considerAllianceAttack()
# Model::update(total):
c = timeQueue.getNextCreature(total)                # 只取 time <= total 的最早桶（玩家桶优先）
if c: while total > lastTick: lastTick += 1; tick(lastTick)
      c.makeMove(); return true
# Model::tick(t): creatures.tick() → levels.tick() → collectives.tick() → 重建 territory → externalEnemies.update() → stairNavigation.clear()

# TimeQueue 桶比较：ExtendedTime(a, extra) < ExtendedTime(b, extra')
#   a < b 或 (a == b 且 extra' == true 且 extra == false)
# makeExtraMove(c): 第一次 -> extraTurn=true（getDouble 加 0.5）；第二次 -> time += 1, extraTurn=false
```

### C.2 效用行为栈与剪枝（`monster_ai.cpp:1224-1262`）

```
moves = []
for i in 0..behaviours.size-1:
    mv = behaviours[i].getMove()
    mv.value = clamp(mv.value, 0, 1) * weights[i]
    moves.push(mv)
    skip = false
    if i < n-1:
        assert(weights[i] >= weights[i+1])
        if mv.value > weights[i+1]: skip = true      # 支配剪枝
    if pickItems:
        for stack in stackItems(creature.getPickUpOptions()):
            moves.push(MoveInfo(behaviours[i].itemValue(stack[0]) * weights[i], pickUp(stack)))
    if skip: break
winner = argmax(moves.value); assert(winner.value > 0); winner.perform(creature)
# 例：monster() 权重 {AvoidFire:10, EffectsAI:5, Fighter:3, GoldLust:1, MoveRandomly:1}
#     collective() {10, 9, 6, 2, 1}, pickItems=false；ByCollective::getMove 采用固定首命链：
#     equipOwnedItems → getFighterMove → steedOrRider → followTeamLeader → priorityTask
#     → goToAlarm → normalTask → newEquipmentTask → newStandardTask
```

### C.3 双向/带启发式最短路与寻路代价（`shortest_path.cpp:110-187, 259-302`；`position.cpp:1158-1170`）

```
# 前向：从 target 出发的 A*（priority_queue 按 dist + lengthFun）
init(entryFun, lengthFun, directions, target, from, limit):
    dist[target] = 0; push(target)
    while q not empty:
        pos = pop min; if from == pos or (limit and dist[pos] >= limit): constructPath(); return
        for dir in directions(pos):
            next = pos + dir
            if next in bounds and dist[pos] + entryFun(next) < dist[next]:
                dist[next] = dist[pos] + entryFun(next); push(next)

# 反向（mult != 0）：先从 target 精确搜到距离 ≤ revShortestLimit(=15) 的区域，
# 再以 mult*dist 为初值反向搜索到 from；包围盒裁剪为起终点外扩 margin(=15)。
# 长度函数（前向）：lengthFun(to) = 2 * min(from.dist8(to) + 0.01*from.distD(to), distToPortal(from)+distToPortal(to))
# 入口代价 entryFun(v)（LevelShortestPath）：
#    v == from          -> 1.0
#    !sectors.contains  -> ∞
#    否则 getNavigationCost(movement, movementSectors):
#        sector 内且无生物 -> 1.0；有生物 -> 5.0
#        可拆墙 -> 1 + strength / 10
#        可架桥且地面敌方 -> 10
#        否则 -> ∞
# Sectors：八邻域 union-find 式增量维护；add(pos) 取最小邻居扇区并 join 其余；remove(pos) 用多源 BFS + DisjointSets 判分裂，
#   分裂时 join 到新扇区；传送门作为 extraConnections 附加边。
```

### C.4 气体扩散 / 光照 / 伤害公式

```
# TileGas::tick(pos)（tile_gas.cpp:54-86）
for (type, value) in gas.amount:
    if info.effect and value.total > 0.01 and Random.chance(value.total): info.effect.apply(pos)
    if value.total - value.permanent < 0.1: value.total = value.permanent
    else:
        if info.spread > 0:
            for v in random permutation of 8 neighbors:
                if v.canSeeThruIgnoringGas(NORMAL) and v.gas(type) < value.total and value.total > permanent:
                    t = info.spread * (cardinal ? 1 : 0.5)
                    t = min(value.total - permanent, t, (value.total - v.gas)/2)
                    value.total -= t; v.addGas(type, t)
        value.total = max(permanent, permanent + (total - permanent) * info.decrease)
    if crossed 0.2 cutoff: updateVisibility(); updateConnectivity()

# 光照（level.cpp:267-271）
light(pos) = min(1, max(0, min(covered ? 1 : lightCapAmount[pos], lightAmount[pos] + sunlight[pos] * sunlightAmount())))
# addLightSource: 对可见格 v: lightAmount[v] += min(1, 1 - dist(v,pos)/radius) * numLight
# 伤害（creature.cpp:1708-1722, 1761-1815）
defense = (ATTR("DEFENSE") + specialAttrAgainst(attacker)) * getFlankedMod() * lastingEffectsMod * buffsDefenseMultiplier
ratio   = attack.strength / defense
damage  = 0                        if ratio <= 0.3
        = 0.12 * (ratio-0.3)/0.7   if ratio <= 1
        = 0.12 + 0.88*(ratio-1)/1.2 if ratio <= 2.2
        = 1.0                      otherwise
```

## D. 端到端调用链（≥1 条，实际 3 条）

### D.1 输入“在格子放一个施工计划” → 任务生成 → 行动 → 渲染（实时模式）

1. 输入：`WindowView` 的 SDL 事件把点击/框选封装为 `UserInput(UserInputId::RECT_SELECTION, BuildingClickInfo{...})` 压入 `SyncQueue<UserInput> inputQueue`（`window_view.cpp:98`、`window_view.cpp:183`）。
2. 消费：`MainLoop::playGame` 每帧调 `game->update(step, …)` → `Game::updateInput()` 调 `view->getAction()`（`game.cpp:328-349`）→ `Game::updateInput` 在非回合制下 `playerControl->processInput(view, input)`（`game.cpp:337-347`）。
3. 下单：`PlayerControl::processInput` 的 `RECT_SELECTION`/`TILE_CLICK` 分支 → `handleSelection(pos, BuildInfo::BuildType&, …)` → `Collective::addFurniture(pos, type, cost, noCredit)`，在 `ConstructionMap` 登记 `FurnitureInfo{task=0, cost, type}` 并记资源债务（`player_control.cpp:3199-3320`、`collective.cpp:1328-1343`）。
4. 生成任务：下一次 `Model::tick` → `Collective::tick()` → `updateConstructions()`（`collective.cpp:616-660`、`collective.cpp:1328-1343`）：若该处无任务、`canConstruct`、未建成、`hasResource(cost)`，则 `taskMap->addTaskCost(Task::construction(this, pos, type), pos, cost, MinionActivity::CONSTRUCTION)` 并 `takeResource(cost)`。
5. 认领：仆从行动时 `MonsterAI::makeMove()` → `ByCollective::getMove()` → `getFirstGoodMove(...)` 中 `priorityTask`/`normalTask`/`newStandardTask`（`monster_ai.cpp:1081-1096`）→ `TaskMap::getClosestTask(c, CONSTRUCTION, …)`（`task_map.cpp:64-123`）按优先/距离/可达性选中任务 → `taskMap.takeTask` 绑定生物。
6. 执行：`Task::construction` 返回的 `Construction` 任务 `getMove(c)` 追踪“到目标格→消耗工时→`callback->onConstructed`”：`Collective::onConstructed` 更新 `ConstructionMap`、`Position::construct` 放置 `Furniture`（`level.cpp` 的 `setFurniture` 登记 ticking）并触发 `EventInfo::FurnitureRemoved/onEvent` 等事件；工时与资源通过 `Collective::returnResource` 回调释放（`task.cpp:113-252`、`task.h:56`）。
7. 渲染：`Level::placeCreature/setFurniture` 设置 `renderUpdates[pos]=true`（`level.cpp:712-714`）；`MainLoop::playGame` 每帧 `view->refreshView()` → `WindowView::refreshScreen` → `drawMap()` → `MapGui::render()` → `updateObjects()` 仅对 `needsRenderUpdate(pos)` 或超过 1 秒未更新的屏幕格重算 `ViewIndex`（`map_gui.cpp:1508-1560`、`map_gui.cpp:1432-1450`）→ `renderMapObjects()/renderHighObjects()` 按 ViewLayer 行优先顺序把精灵经 `Renderer::drawSprite()` 追加进 `deferredSprites`，按纹理分批在 `renderDeferredSprites()` 一次 `glDrawArrays(GL_TRIANGLES)`（`renderer.cpp:32-82`、`renderer.cpp:88-93`）。

### D.2 生物行动 → 伤害 → 死亡 → 事件广播（单 tick 内）

`Model::update` 取到 c → `c->makeMove()`（`creature.cpp:588-608`）→ 控制器 `MonsterAI::makeMove` 选 `Fighter::getMove` → `Creature::attack(enemy)` 返回 `CreatureAction` → `perform` 执行 `Creature::takeDamage(Attack)`（`creature.cpp:1761-1815`）→ `Body::takeDamage`（`body.cpp:?`，`bleed` + `injureBodyPart`）→ 可致死：`Creature::dieWithAttacker`（`creature.cpp:2033-2090`）→ 掉落装备、生成尸体、血迹、统计、`game->addEvent(EventInfo::CreatureKilled{this, attacker})` → `EventGenerator::addEvent` 同步遍历监听者：`Collective::onEvent`（`collective.cpp:763-860`，处理士气、`MinionTrait` 清理、`ConqueredEnemy`）、`PlayerControl::onEvent`（消息/声望）、`VillageControl::onEvent`；`Model::killCreature` 把尸体移入 `cemetery`。

### D.3 存档/读档/退休站点

`MainLoop::playGame` 退出分支（`main_loop.cpp:322-354`）→ 普通存档 `saveUI(game, type)`（`main_loop.cpp:215-241`）→ `saveGame()` 打开 `CompressedOutput`（`ogzstream`）写 `saveVersion`、名称、`SavedGameInfo`，再 `<< game`（`main_loop.cpp:135-146`）；读档 `loadFromFile<PGame>` 先读头再读对象（`main_loop.cpp:115-132`）；退休站点走 `prepareSiteRetirement` → `saveMainModel` 写 `RetiredModelInfoWithReference{shared_ptr<Model>, ContentFactory*}`（`main_loop.cpp:167-182`）→ 可选 `uploadFile` → `FileSharing::uploadSite`；新战役 `prepareCampaignModels` 反序列化 `.sit` 成 `PModel`（`main_loop.cpp:1284-1343`）。

## E. 证据锚点索引（符号 + `路径:行号`，均真实存在）

| # | 符号 | 锚点 | 说明 |
|---|---|---|---|
| 1 | `MainLoop::playGame` | `main_loop.cpp:273` | 主循环、步长换算、自动存档、退出 |
| 2 | `Intervalometer::getCount` | `clock.cpp:71-81` | 固定频率计数累积（不漏 tick） |
| 3 | `Game::update` | `game.cpp:388-409` | 全局 tick 驱动与输入消费 |
| 4 | `Game::updateModel` | `game.cpp:427-441` | 单模型循环与 20ms 预算 |
| 5 | `Game::tick` | `game.cpp:462-485` | sunlight、collective.update、alliance 检查 |
| 6 | `Game::considerAllianceAttack` | `game.cpp:901-923` | 多反派协同总攻 |
| 7 | `Game::prepareSiteRetirement` | `game.cpp:270-322` | 退休时把玩家阵营改成 VillageControl |
| 8 | `Model::update` | `model.cpp:116-141` | 取生物→补 tick→makeMove |
| 9 | `Model::tick` | `model.cpp:143-163` | 五阶段 tick 顺序 |
| 10 | `Model::prepareForRetirement` | `model.cpp:81-90` | 清外部敌人与生物信息 |
| 11 | `Level::tick` | `level.cpp:583-640` | 方格外围/家具/燃烧/野生动物/上层 ROOF |
| 12 | `Level::updateVisibility` | `level.cpp:237-254` | 光照与 FOV 增量重算、广播 VisibilityChanged |
| 13 | `Level::getLight` | `level.cpp:267-271` | 光照合成公式 |
| 14 | `Level::placeCreature` | `level.cpp:498-528` | 桶索引、光照、领地效果、flanking 刷新 |
| 15 | `Level::getSectors` | `level.cpp:661-676` | 按 MovementType 惰性生成扇区 |
| 16 | `Position::updateConnectivity` | `position.cpp:1062-1077` | 格子变化时对所有 sector 增量 add/remove |
| 17 | `Position::getNavigationCost` | `position.cpp:1158-1170` | 寻路入口代价 |
| 18 | `Sectors::add` / `Sectors::remove` | `sectors.cpp:38-63` / `sectors.cpp:198-209` | 扇区并查集增量维护与分裂检测 |
| 19 | `ShortestPath::init` | `shortest_path.cpp:110-157` | A* 主循环与路径回溯 |
| 20 | `LevelShortestPath::makeShortestPath` | `shortest_path.cpp:259-302` | 误差启发式、传送门、裁剪 |
| 21 | `FieldOfView::Visibility::Visibility` | `field_of_view.cpp:126-142` | 四象限递归可见性计算 |
| 22 | `FieldOfView::squareChanged` | `field_of_view.cpp:67-76` | 方块变化时失效受影响可见性缓存 |
| 23 | `Creature::makeMove` | `creature.cpp:588-608` | 控制器调用与 shared_ptr 保活 |
| 24 | `Creature::tick` | `creature.cpp:1389-1438` | 永久 Buff、视野、装备、时限效果、身体 |
| 25 | `Creature::takeDamage` | `creature.cpp:1761-1815` | 防御修正、伤害曲线、capture/body |
| 26 | `Creature::getFlankedMod` | `creature.cpp:1745-1759` | 侧翼 1.07 幂 |
| 27 | `Creature::dieWithAttacker` | `creature.cpp:2033-2090` | 掉落、坟墓、事件广播、控制器替换 |
| 28 | `Creature::updateCombatExperience` | `creature.cpp:1250-1263` | 击杀经验公式 |
| 29 | `Creature::tickCompanions` | `creature.cpp:1512-1545` | 召唤物补员与属性同步 |
| 30 | `MonsterAI::makeMove` | `monster_ai.cpp:1224-1262` | 效用评分与支配剪枝 |
| 31 | `class ByCollective` | `monster_ai.cpp:811-1108` | 仆从决策首命链与任务拉取 |
| 32 | `MonsterAIFactory::monster` | `monster_ai.cpp:1275-1289` | 行为权重模板 |
| 33 | `TaskMap::getClosestTask` | `task_map.cpp:64-123` | 任务选择与抢占 |
| 34 | `TaskMap::tick` | `task_map.cpp:39-62` | 完成任务清理与不可达分组 |
| 35 | `Task::construction` | `task.cpp:166-252` | 施工任务 |
| 36 | `Task::campAndSpawn` | `task.cpp:916-963` | 营地周期召唤 |
| 37 | `Task::allianceAttack` | `task.cpp:1939-1953` | 盟军同步等待逻辑 |
| 38 | `Collective::tick` | `collective.cpp:616-660` | 每 tick/每 5 tick/每 40 tick 维护 |
| 39 | `Collective::updateConstructions` | `collective.cpp:1328-1343` | 施工计划→任务→扣资源 |
| 40 | `Collective::delayDangerousTasks` | `collective.cpp:1345-1372` | 半径 10 BFS 延迟危险任务 |
| 41 | `Collective::setMinionActivity` | `collective.cpp:327-337` | 活动切换与时长锁定 |
| 42 | `Collective::onEvent` | `collective.cpp:763-860` | 事件→士气/抓捕/奴隶/领地逻辑 |
| 43 | `Collective::considerRebellion` | `collective.cpp:540-556` | 囚犯暴动逃逸 |
| 44 | `VillageBehaviour::getTriggerValue` | `village_behaviour.cpp:169-241` | 触发器概率表与分段函数 |
| 45 | `VillageControl::update` | `village_control.cpp:413-462` | 村庄抽帧判定与组队 |
| 46 | `VillageControl::launchAttack` | `village_control.cpp:185-217` | 跨模型突袭与任务派发 |
| 47 | `ExternalEnemies::ExternalEnemies` | `external_enemies.cpp:25-52` | 500 波生成与经验递增 |
| 48 | `ExternalEnemies::update` | `external_enemies.cpp:102-129` | 波次落地与 CollectiveAttack 注册 |
| 49 | `LevelMaker::topLevel` | `level_maker.cpp:2868-2986` | 地表生成管线 |
| 50 | `Mountains::make` | `level_maker.cpp:1433-1492` | 噪声地形三分 + 分位数切分 |
| 51 | `Connector::make` | `level_maker.cpp:421-448` | 30 次随机连 + Dijkstra 补连 |
| 52 | `generateResources` | `level_maker.cpp:2473-2506` | 玩家附近/远处资源斑块 |
| 53 | `makeRandomLayout` | `level_maker.cpp:2801-2809` | 随机布局 → 建筑 → 居民 |
| 54 | `LevelMaker::getFullZLevel` | `level_maker.cpp:3061-3083` | 地牢层生成 |
| 55 | `LayoutGenerators::Place::make` | `layout_generator.cpp:202-244` | 占用位图 + 10 万次尝试 |
| 56 | `LayoutGenerators::NoiseMap::make` | `layout_generator.cpp:246-277` | 分位数区间派发 |
| 57 | `LayoutGenerators::Connect::make` | `layout_generator.cpp:355-368` | DSL 内最短路连通 |
| 58 | `CampaignBuilder::prepareCampaign` | `campaign_builder.cpp:292-412` | 世界地图生成/重掷/确认循环 |
| 59 | `CampaignBuilder::placeVillains` | `campaign_builder.cpp:201-235` | 反派/退休站点放置 |
| 60 | `getTerrain` | `campaign_builder.cpp:68-91` | 用随机布局生成世界地图地形 token |
| 61 | `ContentFactory::readData` | `content_factory.cpp:329-470` | 39 类数据按序加载与校验 |
| 62 | `ContentFactory::merge` | `content_factory.cpp:475-492` | 合并退休/mod 内容工厂 |
| 63 | `readMapLayouts` | `content_factory.cpp:228-266` | PNG 像素→LayoutPiece |
| 64 | `PrettyInputArchive::preprocess` | `pretty_archive.cpp:178-226` | Def 宏展开 |
| 65 | `prettyEpilogue` | `pretty_archive.cpp:378-436` | inherit/append 与字段校验 |
| 66 | `GameConfig::readObject` | `game_config.h:56-66` | 多目录叠加读取 |
| 67 | `MainLoop::isCompatible` | `main_loop.cpp:96-98` | 存档版本兼容窗口 |
| 68 | `MainLoop::saveGame` | `main_loop.cpp:135-146` | gzip+cereal 存档 |
| 69 | `MainLoop::saveMainModel` | `main_loop.cpp:167-182` | 退休主模型序列化 |
| 70 | `MainLoop::prepareCampaignModels` | `main_loop.cpp:1284-1343` | 加载本地/在线退休站点 |
| 71 | `MainLoop::createContentFactory` | `main_loop.cpp:926-948` | mod 加载失败回退 vanilla |
| 72 | `MainLoop::getGameConfig` | `main_loop.cpp:921-924` | vanilla + mods 目录顺序 |
| 73 | `TileGas::tick` | `tile_gas.cpp:54-86` | 气体扩散与效果 |
| 74 | `Renderer::renderDeferredSprites` | `renderer.cpp:32-82` | 按纹理批量 `glDrawArrays` |
| 75 | `Renderer::drawSprite` | `renderer.cpp:88-93` | 换纹理即 flush |
| 76 | `Renderer::drawAndClearBuffer` | `renderer.cpp:837-855` | fps 限制与 Swap |
| 77 | `MapGui::updateObjects` | `map_gui.cpp:1508-1560` | 脏格与 1 秒刷新策略 |
| 78 | `MapGui::updateObject` | `map_gui.cpp:1432-1450` | `getViewIndex` 与连接/阴影缓存 |
| 79 | `MapGui::renderHighObjects` | `map_gui.cpp:1134-1198` | 按 y 行→x 列、再按层绘制 |
| 80 | `PlayerControl::getViewIndex` | `player_control.cpp` 同名函数 | 视野/记忆/高亮合成 |
| 81 | `PlayerControl::processInput` | `player_control.cpp:2667-…` | 输入分发 |
| 82 | `PlayerControl::minionDragAndDrop` | `player_control.cpp:2606-2650` | 拖拽指派活动/任务 |
| 83 | `PlayerControl::tick` | `player_control.cpp:3849-3885` | 消息新鲜度、警告、袭击提示、音乐 |
| 84 | `WindowView::getGameSpeed` | `window_view.cpp:1168-1175` | 四档速度 |
| 85 | `WindowView::refreshView` | `window_view.cpp:575-589` | UI 刷新与渲染调用 |
| 86 | `WindowView::refreshScreen` | `window_view.cpp:608-622` | `drawMap` + bug 按钮 + Swap |
| 87 | `Collective::updateTeamExperience` | `collective.cpp:497-513` | 队伍经验共享（Leadership） |
| 88 | `Workshops::Type::addWork` | `workshops.cpp:104-133` | 制作进度与成品生成 |
| 89 | `Immigration::update` | `immigration.cpp:652` | 移民候选生成 |
| 90 | `EventGenerator::addEvent` | `event_generator.cpp:5-8` | 同步事件分发 |
| 91 | `Level::serialize` | `level.cpp:53-90` | 存档字段、版本 0→1 迁移、加载后重建 sectors |
| 92 | `Game::serialize` | `game.cpp:52-68` | 版本 1 迁移 `enemyAggressionLevel` |
| 93 | `Creature::makeMove` | `creature.cpp:588-608` | （与 #23 同） |
| 94 | `Level::prepareForRetirement` | `level.cpp:678-681` | 清家具修改标记压缩存档 |
| 95 | `main.cpp:keeperMain` | `main.cpp:254-560` | 入口、数据目录、渲染/音频线程、MainLoop 启动 |

## F. 项目专有术语 / 枚举速查

- **`Model`**：一个“独立模拟单元”（主地牢或大地图上一个站点），含自己的 `levels`、`collectives`、`timeQueue`、`LocalTime`。
- **`GlobalTime` / `LocalTime` / `TimeInterval`**：模板 `GameTime<Tag>` 强类型整数时间；`_visible`、`_global`、`_local` 字面量（`game_time.h:64-94`）。
- **`Level` / `Position` / `Square` / `Furniture`**：层级与格子；“家具”承载地形、墙、楼梯、门、工作台、陷阱、植被等一切非生物静态物，分 `FurnitureLayer = GROUND, FLOOR, MIDDLE, CEILING` 四层（`furniture_layer.h:5-10`）。
- **`SquareAttrib`**：建图阶段的格子标签（`ROOM_WALL`、`NO_DIG`、`EMPTY_ROOM`、`MOUNTAIN`、`HILL`、`LOWLAND`、`RIVER`、`LAKE`、`CONNECT_CORRIDOR`、`CONNECTOR`、`ROAD_CUT_THRU`、`NO_ROAD` 等）。
- **`MinionTrait`**：阵营内身份（`FIGHTER`、`LEADER`、`WORKER`、`PRISONER`、`AUTOMATON`、`SUMMONED`、`FARM_ANIMAL`、`NO_LIMIT`、`NO_AUTO_EQUIPMENT` 等）；`CreatureStatus` 则是展示状态（`PRISONER/CIVILIAN/LEADER/FIGHTER`，`creature_status.h:4-9`）。
- **`MinionActivity`**：34 种活动（SLEEP、TRAIN、ARCHERY、EAT、CRAFT、STUDY、EXPLORE、EXPLORE_NOCTURNAL、EXPLORE_CAVES、COPULATE、RITUAL、CROPS、SPIDER、BE_WHIPPED、BE_TORTURED、BE_EXECUTED、CONSTRUCTION、DIGGING、WORKING、HAULING、IDLE、POETRY、DISTILLATION、MINION_ABUSE、GUARDING1-3、PHYLACTERY、PREACHING、MASS、PRAYER、HEARING_CONFESSION、CONFESSION、WITCH_CAULDRON，`minion_activity.h:8-42`）。
- **`Task` / `PTask` / `MoveInfo` / `CreatureAction`**：跨回合任务对象 / 本回合“动作+评分” / 惰性可执行闭包（`CreatureAction` 内部是 `function<void(Creature*)>`，`creature_action.h:9-28`）。
- **`Collective`**：玩家 Keeper 阵营或 AI 村庄；**`CollectiveControl`** 实现策略（`PlayerControl`、`VillageControl`、`WarlordController`、`DoNothing` 等）。
- **`VillainType`**：`MAIN/LESSER/MINOR/ALLY/PLAYER/NONE/RETIRED`（`villain_type.h:4-12`）；**`AttackTrigger`** 变体 13 种（RoomTrigger、Power、SelfVictims、StolenItems、MiningInProximity、FinishOff、Proximity、EnemyPopulation、Resource、Timer、NumConquered、Immediate、AggravatingMinions，`attack_trigger.h:41-55`）。
- **`LastingEffect`**（60 项，`lasting_effect.h:5-66`）与 **`BuffId`**：前者是引擎内置硬编码效果，后者是数据驱动 Buff（`buffs.txt` 共 76 条定义）；二者统一由 `LastingOrBuff` 处理。
- **`Effect` / `EffectType`**：80+ 变体的效果 DSL（`effect_type.h:435-543`），如 `Heal`、`Fire`、`Summon`、`Lasting`、`Area`、`Filter`、`Chain`、`Chance`、`Message`、`AddMinionTrait`、`SetMinionActivity`、`UI`、`Polymorph` 等，可在 `buffs.txt`/`spells.txt`/`furniture.txt`/`creatures.txt` 中直接书写。
- **`PrettyArchive` / `Def`-`End` / `inherit` / `append` / `KeyVerifier`**：文本配置格式与校验（见 §9）。
- **Retired site / `.sit` / `RetiredGames` / `RetiredInfo`**：退休地牢的存档文件、在线列表与大地图站点表示。
- **`Serious` 杂项**：`Fighter`（战斗行为）、`ByCollective`（仆从行为）、`WarlordBehaviour`（军阀队伍行为）、`TeamOrder = STAND_GROUND, FLEE`、`ConquerCondition = KILL_LEADER, KILL_FIGHTERS_AND_LEADER, DESTROY_BUILDINGS, NEVER`。

## G. 未验证项与待核验清单

1. **编译与运行未验证**：仓库要求 C++14（`-std=c++1y`）、SDL2/SDL2_image/OpenGL/CURL/ZLIB/OpenAL/Vorbis/Theora/Steamworks；本次只读源码，未执行 `make` 或 `cmake`，CMake 中硬编码的 `/home/michal/keeperrl/extern/steamworks/...`（`CMakeLists.txt:8`）与实际构建路径可能不同。
2. **`effect.cpp`（2999 行）只做了检索级阅读**：其 80+ 效果的具体 `apply` 语义未逐条精读，故报告只描述效果 DSL 的“结构可组合性”，不对单个效果的具体数值做结论。
3. **`fx_*` 子系统（`fx_factory.cpp` 1914 行、`fx_renderer.cpp` 531 行、`fx_manager.cpp` 347 行）只读头文件与结构**：粒子系统、FBO 混合通道、有序/无序分层渲染的细节未逐行核实；“性能”章节关于 FX 的结论限于 `fx_renderer.h` 注释与 `fx_draw_buffers.h` 的 TODO。
4. **`scripted_ui.cpp`（1397 行）、`gui_builder.cpp`（5392 行）、`gui_elem.cpp`（3393 行）只抽样与 grep**：UI 宏/控件/脚本布局（`data_free/ui/*.txt` 39 个脚本已抽查 `exit_menu.txt`）的完整语义未精读。
5. **`unzip.cpp`、`theoraplay.cpp`、`fontstash.cpp`、`stb_truetype.h`、`extern/`** 为第三方/内嵌库，未审。
6. **`server/*.php`、`steam_ugc.cpp`、`steam_*.cpp`** 未精读：仅从 `file_sharing.h` 确认了上传/下载/列表/Mod/留言板接口，服务器端鉴权与数据库表结构未核验。
7. **`test.cpp` 部分用例被注释/陈旧**：如 `testTimeQueue()` 主体整体被 `/* ... */` 注释（`test.cpp:59-82`），实际断言以 `testAll()` 里引用的 `MinionEquipment`、`PrettyInput`、`Sectors` 等为准；80 个 `test*` 函数中若干可能已失效，未运行 `--run_tests` 验证。
8. **`README.md` 的“gcc-4.8.2 / Ubuntu 14.4”等说明明显过期**：以 `Makefile`/`CMakeLists.txt` 为准，但两者本身也包含开发者本机路径（`/home/michal/...`、`/home/michal/Downloads/osxcross/...`），上游是否另有发布脚本未核验。
9. **git 历史仅 1 个提交**（`git rev-list --count HEAD` = 1，提交信息 `Add witch adventurer`），无法从历史验证“哪些 TODO 是何时引入/哪些设计被替换”；所有“演化”判断均来自代码内注释与 `Remove after alpha 27` 等遗留标记。
10. **`data_free` 之外的内容**：`data/`（付费美术/音效/更多布局）不在仓库内，故“地图布局总数”“生物贴图数量”等统计只基于 `data_free/game_config` 文本与少量 `map_layouts/*.png`（8 个文件）。

## H. 补充字段表：成长、装备、身体、晋升与地下城等级

### H.1 `CreatureAttributes`（`creature_attributes.h:64-189`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `attr` | `HashMap<AttrType, int>` | 基础属性值（属性名是字符串 `AttrType`，由 `attributes.txt`/`AttrInfo` 定义，可扩展） |
| `expLevel` | `HashMap<AttrType, double>` | 训练/战斗经验带来的等级（整数部分直接加进 `getRawAttr`） |
| `maxLevelIncrease` | `HashMap<AttrType, int>` | 该属性可训练到的上限，`increaseExpLevel` 会按它截断 |
| `fixedAttr` | `HashSet<AttrType>` | 不随战斗经验增长的属性集合（`Creature::getRawAttr` 中排除） |
| `permanentEffects` | `EnumMap<LastingEffect, int>` | 永久 `LastingEffect` 计数（每 tick 由 `Creature::tick` 转成 `permanentEffects` 条目） |
| `lastingEffects` | `EnumMap<LastingEffect, GlobalTime>` | 有时限 `LastingEffect` 的到期时间 |
| `specialAttr` | `HashMap<AttrType, vector<pair<int, CreaturePredicate>>>` | 条件属性：满足 Predicate 时加值（如“对亡灵 +X 伤害”） |
| `body` | `HeapAllocated<Body>` | 身体（部位数量、材质、整体血量、体型） |
| `spellSchools` / `spells` | 向量 | 法术学校与初始法术 |
| `minionActivities` | `MinionActivityMap` | 该生物可执行/禁用的活动与随机选择策略 |
| `inventory` | `CreatureInventory` | 初始携带物品定义（数据 `inventory = { { "Sword" } ... }`） |
| `companions` | `vector<CompanionInfo>` | 随从/召唤配置（数量、频率、是否敌对、属性跟随） |
| `promotionGroup` / `promotionCost` / `maxPromotions` | `optional<string>` / `double=1.0` / `int=1000` | 晋升组、点数消耗、最多次数 |
| `permanentBuffs` | `vector<BuffId>` | 初始永久 Buff（`Creature::tick` 开头 `addPermanentEffect`） |
| `aiType` | `AIType`（`ai_type.h`，如 `MELEE`/`RANGED`） | 决定 AI 选近战/远程行为 |
| `deathEffect` / `afterKilledSomeone` / `passiveAttack` / `chatEffect` | `Effect` | 数据化触发效果（死亡、击杀后、被击、对话） |
| `copulationEffect` / `copulationClientEffect` | `Effect` | 交配效果（如 50% 概率怀孕 500 回合并广播消息） |
| `viewId` / `viewIdUpgrades` / `genderAlternatives` | `ViewId` / 向量 | 外观与升级外观（按 Keeper 升级/性别切换） |
| `killedAchievement` / `killedByAchievement` / `steedAchievement` | `optional<AchievementId>` | 成就触发点 |

### H.2 `Body` 与 `BodyMaterial`（`body.h:29-125`、`body_material.h:8-24`）

| 字段/概念 | 类型 | 语义 |
|---|---|---|
| `humanoid` / `size` | `bool` / `BodySize{SMALL,MEDIUM,LARGE,HUGE}` | 人形判定与体型（影响推挤、骑乘、涉水 `canWade` 对 LARGE/HUGE 为真） |
| `material` | `BodyMaterialId` | 决定免疫/固有受影响的 `LastingOrBuff`、能否掉落部位、被巨石击杀、能否交配、是否有脑、是否易燃、是否亡灵、`healthType`、死亡描述、部位物品 |
| `bodyParts` / `injuredBodyParts` / `lostBodyParts` | `EnumMap<BodyPart,int>` | 各部位（HEAD/TORSO/ARM/WING/LEG/BACK）总数、受伤数、失去数 |
| `health` | `double ∈ [0,1]` | 整体生命；部分生物（SPIRIT/无整体血量）用 `getBodyPartHealth()` 显示 |
| `intrinsicAttacks` | 按部位 | 爪/牙/喙/吐息等自带攻击（`IntrinsicAttack`），参与 `getBestAttack` |
| `carryLimit` / `weight` | `double` | 负重（`Body::getCarryLimit`） |
| `bodyPartItem` / `looseBodyPart` | 数据/函数 | 部位掉落物与“失去即死”判断 |
| 受伤后果 | 逻辑 | 失去 HEAD → `BLIND`；LEG → `COLLAPSED`；WING → 移除 `FLYING`；部位伤 → `BLEEDING 50_visible` 且 `health` 下限 0.1；`CUT/BITE` 且可断肢时直接致死并记录 `CHOPPED_LIMB/CHOPPED_HEAD` 统计 |

### H.3 装备、晋升与地下城等级

| 结构 | 字段 | 语义 |
|---|---|---|
| `Equipment`（`equipment.h:45-56`） | `Inventory inventory`、`EnumMap<EquipmentSlot, vector<Item*>> items`、`vector<Item*> equipped` | 11 个槽位（`equipment_slot.h:5-17`）；`equip/unequip/addItem/removeItems` 维护；`getTotalWeight` 与 `Body::getCarryLimit` 比较 |
| `ItemUpgradeInfo`（`item_upgrade_info.h:25-35`） | `type: ItemUpgradeType`、`prefix: HeapAllocated<ItemPrefix>`、`diminishModifier: optional<pair<string,double>>` | 符文/宝石升级的类型、词缀与衰减 |
| `WorkshopItem`（`workshop_item.h:30-56`） | `type/name/cost/workNeeded/techId/upgradeType[]/maxUpgrades/requireIngredient/materialTab/requiresUpgrades/hideFromTech` | 工坊可造项定义；`upgradeType` 决定可镶嵌符文类型 |
| `WorkshopQueuedItem` | `item/indexInWorkshop/state/paid/runes/minSkill` | 队列中一件在制品：进度 `state`、是否已付款、已镶嵌符文、最低技能 |
| `PromotionInfo`（`promotion_info.h:6-16`） | `applied: Effect`、`name`、`viewId`、`message`、`descriptionUI` | 一次晋升实际施加的是一个 Effect（可加属性/部位/攻击/Buff 等） |
| `DungeonLevel`（`dungeon_level.h:6-25`） | `level`、`consumedLevels`、`consumedPromotions`、`progress` | 击杀反派/波次升级：`ALLY=3`、`MINOR/NONE=1.5`、`LESSER=6`、`RETIRED/MAIN=12` 进度点；升级阈值 `2*level+1`；`numResearchAvailable = level - consumedLevels`，`numPromotionsAvailable = level - consumedPromotions` |
| `CompanionInfo`（`creature_attributes.h:…`、`companion_info.h`） | `count/summonFreq/creatures/statsBase/spawnAway/getsKillCredit/hostile` | 随从数量上限、每 tick 生成概率、属性是否跟随主人、是否敌对 |

### H.4 补充常量表

| 常量/参数 | 值 | 位置 | 作用 |
|---|---|---|---|
| 战斗经验曲线 | `maxLevelGain=3.0`、`minLevelGain=0.02`、`equalLevelGain=0.5`、`maxLevelDiff=10` | `creature.cpp:1250-1263` | 击杀 `attackDiff = victim.highestAttackValueEver − self.highestAttackValueEver` 的收益 |
| 部位伤保底血 | `health = 0.1`；`BLEEDING 50_visible` | `body.cpp:790-802` | 部位受伤后不立即判死但进入流血 |
| 部位血条封顶 | `min(20, gone)/min(20, total)` | `body.cpp:844-851` | 丢失/受伤部位越多，身体完整度越低 |
| 身体尺寸涉水 | `LARGE/HUGE` 可涉水 | `body.cpp:901-908` | `canWade()` |
| 随从生成 | `Random.chance(summonFreq)` 每 tick，填到 `summonsInfo.count` | `creature.cpp:1512-1545` | 灵体/召唤物补员 |
| 晋升可用数 | `int(0.001 + numPromotionsAvailable()/promotionCost)`；`canAdvance` 需 `promotions.size() < maxPromotions` | `player_control.cpp:588-601` | 晋升点消耗 |
| 经验等级加成 | `getRawAttr = attr + (int)expLevel`，`DEFENSE` 额外加所有 `expLevel` 最大值；`getAttrBonus` 中 `min(killTitles.size(), rawAttr)` | `creature_attributes.cpp:148-158`、`creature.cpp:1153-1164` | 训练与击杀头衔对属性的影响 |
| 属性固定集 | `fixedAttr` 中的属性不吃战斗经验 | `creature.cpp:1200-1210` | 防止某些属性随击杀膨胀 |
| 战斗经验共享 | 有 `BuffId("LEADERSHIP")` 时全队取领袖经验，否则取队内最大 | `collective.cpp:497-513` | 队伍经验/领导力 |
| 训练上限 | 由家具 `maxTraining: HashMap<AttrType,int>` 与 `CreatureAttributes::maxLevelIncrease` 共同决定 | `furniture.h:120-123`、`creature_attributes.cpp:181-183` | 训练家具能练到多少级 |
| 装备槽数 | 11 个 `EquipmentSlot` | `equipment_slot.h:5-17` | 装备限制与 UI 槽位 |
| 自动机断电 | `getMaxPopulation()==0` 时 `TURNED_OFF`，恢复后移除 | `collective.cpp:588-606` | 自动机引擎与人口上限联动 |
| 不朽/命匣 | 死亡时 `considerPhylacteryOrSavingLife` 先判命匣/保命 | `creature.cpp:2033-2036` | 命匣复活与 `LIFE_SAVED` |

## I. 补充证据锚点（续 E 表，编号 96–120）

| # | 符号 | 锚点 | 说明 |
|---|---|---|---|
| 96 | `CreatureAttributes::getRawAttr` | `creature_attributes.cpp:148-158` | 属性 = 基础 + 经验等级，DEFENSE 取最高经验 |
| 97 | `Creature::getAttrBonus` | `creature.cpp:1153-1165` | 击杀头衔、装备修正、武器修正、持久效果加成 |
| 98 | `Creature::getSpecialAttr` | `creature.cpp:1180-1198` | 条件属性（属性表/装备/Buff 三来源） |
| 99 | `Creature::updateCombatExperience` | `creature.cpp:1250-1263` | 战斗经验曲线 |
| 100 | `Creature::getBestAttackWithExp` | `creature.cpp:2183-2195` | 遍历 `isAttackAttr` 取最大攻击属性 |
| 101 | `Creature::increaseExpLevel` | `creature.cpp:2163-2177` | 属性升级通知与特效 |
| 102 | `Creature::tickCompanions` | `creature.cpp:1512-1545` | 随从补员、属性跟随、敌对随从 |
| 103 | `Body::takeDamage` | `body.cpp:781-815` | 部位伤害、流血、保底血、致死分支 |
| 104 | `Body::injureBodyPart` | `body.cpp:374-415` | 断肢/掉头统计、部位物品、失明/瘫痪/失去飞行 |
| 105 | `Body::tick` | `body.cpp:835-842` | 失部位太多则身体崩解 |
| 106 | `Body::getBodyPartHealth` | `body.cpp:844-851` | 部位完整度公式 |
| 107 | `Body::bleed` | `body.cpp:890-899` | 扣整体血并广播 `LeaderWounded` |
| 108 | `Creature::captureDamage` | `creature.cpp:1724-1743` | 抓捕：改部落或 STUNNED 300_visible 并回血 |
| 109 | `Body::getCorpseItems` | `body.cpp:560` | 尸体部位物品与腐烂 |
| 110 | `PlayerControl::fillPromotions` | `player_control.cpp:588-601` | 晋升可用点与消耗 |
| 111 | `CREATURE_PROMOTE` 分支 | `player_control.cpp:2918-2931` | 晋升施加 Effect 并 `consumedPromotions += promotionCost` |
| 112 | `DungeonLevel::getProgress` | `dungeon_level.cpp:5-22` | 反派类型 → 升级进度（3/1.5/6/12） |
| 113 | `DungeonLevel::addAbsoluteProgress` | `dungeon_level.cpp:43-55` | 进度滚动与升级 |
| 114 | `DungeonLevel::numPromotionsAvailable` | `dungeon_level.cpp:35-37` | 可用晋升点 |
| 115 | `Collective::updateTeamExperience` | `collective.cpp:497-513` | 队伍经验共享（领导力） |
| 116 | `Collective::updateMinionPromotions` | `collective.cpp:608-614` | 按宿舍奢华度设置 `maxPromotion` |
| 117 | `Workshops::Type::addWork` | `workshops.cpp:104-133` | 生产工时、前缀、符文升级 |
| 118 | `Workshops::Type::updateState` | `workshops.cpp:53-60` | 队列物品自动付款 |
| 119 | `Body::isIntrinsicallyAffected` / `isImmuneTo` | `body.cpp:860-888` | 材质决定固有状态与免疫（无脑免疫 RAGE/PANIC/TELEPATHY/INSANITY） |
| 120 | `Creature::updateViewObject` | `creature.cpp:1847-1889` | 属性视图、修饰符、形容词、武器外观、自动机部件 |

## J. 补充未验证项

1. `promotions.txt`、`workshops_menu.txt`、`items.txt` 的具体条目数值未逐条核对；晋升/符文/前缀的实际强度曲线只能通过数据阅读，本报告只描述机制。
2. `body_material.h` 列出的 `BodyMaterial` 字段是否全部在 `body.cpp` 中生效未逐项验证；`Body::injury` 的概率公式（`isPartDamaged`/`getBodyPart`）未精读。
3. `MinionActivityMap`（`minion_activity_map.*`）的 `isAvailable/canChooseRandomly` 完整判定逻辑未全文精读；本报告关于“活动随机选择”的描述以 `ByCollective::setRandomTask` 与 `Collective::isActivityGood` 的调用为准。
4. 音频/特效/GPU 的实际性能与显存占用未测量；`FXRenderer` 的 framebuffer 数量与切换开销仅据头文件推断。
