# 09-goblin-camp 详实附录（APPENDIX）

> 配套 `REPORT.md`、`ESSENCE.md`、`READING_LOG.md`。所有 `路径:行号` 相对 `repos/09-goblin-camp/`；符号名以源码为准。

## A. 核心数据结构字段表（字段/类型/语义/布局/容器）

### A.1 `Game`（全局世界状态，`Include/Goblin/Util/Game.hpp:63-165`）

| 字段 | 类型 | 语义 | 布局/容器 | 锚点 |
|---|---|---|---|---|
| `instance` | `static Game*` | 单例指针 | 裸指针懒初始化 | `Game.hpp:89`；`Game.cpp:110-119` |
| `season` / `time` / `age` | `Season` / `int` / `int` | 当前季（12 值）、月内 tick、年数 | 值字段 | `Game.hpp:90-92, 47-61` |
| `currentProgressionLevel` | `uint32_t` | 上次播报的进度等级 | 值 | `Game.hpp:94` |
| `peacefulFaunaCount` | `unsigned int` | 良性动物计数（上限 20） | 值 | `Game.hpp:96`；`Events.cpp:169` |
| `paused` / `toMainMenu` / `running` / `gameOver` | `bool` | 运行状态 | 值 | `Game.hpp:97-99, 111` |
| `safeMonths` | `int` | 开局安全月（初值 3） | 值 | `Game.hpp:100`；`Game.cpp:89` |
| `marks[12]` | `Coordinate[12]` | 相机书签 | 定长数组 | `Game.hpp:104`；`Game.cpp:2365-2373` |
| `events` | `shared_ptr<Events>` | 内置世界事件 | 共享指针 | `Game.hpp:106` |
| `delays` | `list<pair<int, function<void()>>>` | 一次性延迟回调队列 | `std::list` | `Game.hpp:108`；`Game.cpp:1283-1299, 2621-2624` |
| `renderer` | `shared_ptr<MapRenderer>` | 当前渲染器（字符/瓦片集） | 抽象指针 | `Game.hpp:110`；`Game.cpp:716-748` |
| `staticConstructionList` / `dynamicConstructionList` | `map<int, shared_ptr<Construction>>` | 静态/动态建筑注册表（动态=门/陷阱/农田/刷怪池/带被动效果者） | `std::map` 以 uid 为键 | `Game.hpp:113-114`；`Construction.cpp:517-543, 650-656` |
| `npcList` | `map<int, shared_ptr<NPC>>` | NPC 注册表 | `std::map` | `Game.hpp:122` |
| `itemList` / `freeItems` / `flyingItems` / `stoppedItems` | `map<int, shared_ptr<Item>>` / `set<shared_ptr<Item>>`×2 / `list<shared_ptr<Item>>` | 全部物品 / 未入容器 / 飞行中 / 刚落地 | map + set + list | `Game.hpp:136-142`；`Game.cpp:1199-1215` |
| `natureList` | `map<int, shared_ptr<NatureObject>>` | 树木/植物/冰 | `std::map` | `Game.hpp:144` |
| `waterList` / `fireList` / `filthList` / `bloodList` | `list<weak_ptr<Node>>` | 瞬时环境节点弱引用表（节点真正所有者是 `Tile`） | `std::list` | `Game.hpp:146-161`；`Map.cpp:170-183, 241-280` |
| `spellList` | `list<shared_ptr<Spell>>` | 飞行法术 | `std::list` | `Game.hpp:150` |
| `squadList` / `hostileSquadList` | `map<string, shared_ptr<Squad>>` / `list<shared_ptr<Squad>>` | 玩家小队（名字为键）；后者的敌对小队列表从未使用 | map / list | `Game.hpp:155-157`；`Game.cpp:2205-2208, 2906, 2987` |
| `statistics` | `Goblin::Statistics` | 统计与进度 | 值成员 | `Game.hpp:165`；`Statistics.hpp:13-138` |
| `buffer` | `TCODConsole*` | 离屏绘图控制台 | 裸指针（`~Game` delete） | `Game.hpp:163`；`Game.cpp:104-108, 706` |

### A.2 `Tile` 与 `CacheTile`（`Include/Goblin/Entity/Tile.hpp:43-171`）

| 字段 | 类型 | 语义 | 备注/取值 |
|---|---|---|---|
| `type` | `TileType` | 地形 | 8 值枚举（`Tile.hpp:30-41`） |
| `vis` | `bool` | 光是否通过（`BlocksLight = !vis`） | `Tile.cpp:169-170` |
| `walkable` / `buildable` | `bool` | 可走/可建 | `Tile.cpp:172-203` |
| `moveCost` | `int` | 地形基础代价 | 草地默认 1；沟/河床 `Random(3,5)`；沼泽 `Random(6,10)`；泥 5（`Tile.cpp:97-131`） |
| `construction` | `int` | 覆盖建筑 uid；-1 无 | `Tile.cpp:220-228` |
| `low` / `blocksWater` | `bool` | 低洼（水流优先）/挡水 | `Tile.cpp:191-192, 240-248` |
| `water` | `shared_ptr<WaterNode>` | 水节点 | `Tile.cpp:230-238` |
| `graphic` | `int` | 字符/瓦片图形 | 随机 `.` `,` `:` `'` 等（`Tile.cpp:85-96`） |
| `foreColor/originalForeColor/backColor` | `TCODColor` | 前景（随踩踏/腐败/燃烧变化）、原始前景、背景 | `Tile.cpp:321-342, 361-383` |
| `natureObject` | `int` | 自然物 uid；-1 无 | `Tile.cpp:271-279` |
| `npcList` / `itemList` | `std::set<int>` | 同格 NPC/物品 uid 集合 | 每格常驻，内存开销大（`Tile.hpp:62-63`） |
| `filth`/`blood`/`fire` | `shared_ptr<Node>` | 污物/血/火节点 | `Tile.cpp:281-309` |
| `marked` | `bool` | 设计区/预定标记（挖掘、砍树、沼泽、水区） | `Tile.cpp:311-319`；`Job::MarkGround`，`Job.cpp:286-291` |
| `walkedOver` | `int` | 踩踏计数（变色、>300 变泥） | `Tile.cpp:321-333` |
| `corruption` | `int` | 腐败度（0–300） | `Tile.cpp:335-342`；`Map.cpp:342-367` |
| `territory` | `bool` | 领地 | `Map.cpp:394-408` |
| `burnt` | `int` | 燃烧程度 0–10 | `Tile.cpp:361-383` |
| `flow` | `Direction` | 流向八方向或 `NODIRECTION` | `Map.cpp:510-732` |
| `CacheTile.walkable/moveCost/construction/door/trap/bridge/moveSpeedModifier/waterDepth/npcCount/fire/x/y` | 混合 POD | 寻路快照；`operator=(const Tile&)` 时查询 `Game::GetConstruction` 填门/陷阱/桥/减速 | `Tile.hpp:153-171`；`Tile.cpp:453-486` |
| `CacheTile::GetMoveCost()` | 方法 | `!walkable→0`；`fire +500`；桥忽略地形；`+moveSpeedModifier`；非桥加 `min(20, waterDepth)` | `Tile.cpp:511-528` |
| `CacheTile::GetMoveCost(void* npc)` | 方法 | 门且无手 `+50`；陷阱可见 100/不可见 1；隧道者穿建筑 50 | `Tile.cpp:488-509` |

### A.3 `Job`、`Task`、`JobManager`（`Include/Goblin/Task/`、`Source/Task/`）

| 字段 | 类型 | 语义 | 默认/范围 | 锚点 |
|---|---|---|---|---|
| `Job::name` | `string` | 显示名，也被 AI 用 `find("Drink"/"Eat"/"Sleep"/"Get rid of"/"Heal")` 匹配 | — | `Job.hpp:74`；`NPC.cpp:572-579` |
| `Job::tasks` | `vector<Task>` | 顺序步骤 | 可为空 | `Job.hpp:75` |
| `Job::_priority` | `JobPriority` | VERYHIGH/HIGH/MED/LOW | 构造参数，默认 MED | `Job.cpp:37`；`JobPriority.hpp:6-13` |
| `Job::completion` | `JobCompletion` | ONGOING/SUCCESS/FAILURE | ONGOING | `JobCompletion.hpp:6-11` |
| `Job::preReqs` / `parent` | `list<weak_ptr<Job>>` / `weak_ptr<Job>` | 前置作业与父作业 | 空 | `Job.hpp:51-52` |
| `Job::npcUid` | `int` | 已指派 NPC；-1 未指派 | -1 | `Job.hpp:53`；`Job.cpp:41` |
| `Job::menial` | `bool` | 杂工/专家分流 | 默认 true | `Job.cpp:43` |
| `Job::paused` / `waitingForRemoval` | `bool` | 等待前置/等待清理 | false | `Job.cpp:44-45` |
| `Job::reservedEntities` | `list<weak_ptr<Entity>>` | 预留实体（物品、动物、容器等） | 空 | `Job.cpp:46, 186-203` |
| `Job::reservedSpot` | `tuple<weak_ptr<Stockpile>, Coordinate, ItemType>` | 堆积区格位预留 | (null, zero, -1) | `Job.cpp:47-48, 205-219` |
| `Job::attempts/attemptMax` | `int` | 尝试计数与上限（默认 5） | 0 / 5 | `Job.cpp:49-50, 161-169` |
| `Job::connectedEntity` | `weak_ptr<Entity>` | 关联建筑（析构触发 `CancelJob`） | 空 | `Job.cpp:51, 68, 261-264` |
| `Job::reservedContainer/reservedSpace` | `weak_ptr<Container>` / `int` | 容器容量预留 | 空/0 | `Job.cpp:52-53, 266-274` |
| `Job::tool` | `ItemCategory` | 所需工具类别；-1 不需要 | -1 | `Job.cpp:54, 281-284` |
| `Job::markedGround` | `Coordinate` | 作业标记的地面格 | undefined | `Job.cpp:55, 286-291` |
| `Job::obeyTerritory` / `fireAllowed` / `internal` | `bool` | 是否受领地限制 / 是否允许目标格有火 / 是否内部作业 | true / false / false | `Job.cpp:56-57, 60` |
| `Job::statusEffects` | `list<StatusEffectType>` | 作业期间施加给执行者的效果（如倒水 `BRAVE`） | 空 | `Job.hpp:157`；`Job.cpp:390`；`NPC.cpp:530-535` |
| `Task::target` / `entity` / `action` / `item` / `flags` | `Coordinate` / `weak_ptr<Entity>` / `Action` / `ItemCategory` / `int` | 任务步最小数据 | — | `Task.hpp:27-31` |
| `JobManager::availableList[PRIORITY_COUNT]` | `list<shared_ptr<Job>>[4]` | 各优先级可派作业 | 4 个列表 | `JobManager.hpp:29` |
| `JobManager::waitingList` | `list<shared_ptr<Job>>` | 前置未完成/被取消作业 | — | `JobManager.hpp:30` |
| `JobManager::menialNPCsWaiting` / `expertNPCsWaiting` | `vector<int>` | 空闲 NPC uid | — | `JobManager.hpp:31-32` |
| `JobManager::toolJobs` | `vector<vector<weak_ptr<Job>>>` | 按物品类别统计在途需工具作业 | 初始化时按类别数建 | `JobManager.cpp:28-34` |
| `JobManager::failList` | `list<shared_ptr<Job>>` | 待统一 `Fail()` 的作业 | — | `JobManager.hpp:34`；`JobManager.cpp:245-248` |

### A.4 实体/物品/建筑/小队/阵营核心字段

| 结构 | 字段 | 语义 | 锚点 |
|---|---|---|---|
| `Entity` | `pos/uid/zone/reserved/name/faction/velocity/nextVelocityMove/velocityTarget/flightPath/bulk/strobe/map` | 所有实体基类；`flightPath` 为 `list<FlightPath{coord,height}>` | `Entity.hpp:33-96` |
| `NPC`（关键） | `type/timeCount/jobs(deque<shared_ptr<Job>>)/taskIndex/orderIndex/path(TCODPath*)/pathIndex/nopath/findPathWorking/pathIsDangerous/timer/nextMove/lastMoveResult/run/taskBegun/jobBegun/expert/carried/mainHand/offHand/armor/quiver/thirst/hunger/weariness/thinkSpeed/statusEffects/health/maxHealth/foundItem/inventory(Container)/nearNpcs/adjacentNpcs/nearConstructions/needsNutrition/needsSleep/hasHands/isTunneler/isFlying/FindJob/React/baseStats/effectiveStats/baseResistances/effectiveResistances/aggressive/coward/aggressor/dead/squad/attacks/escaped/traits/damageDealt/damageReceived/statusEffectsChanged/factionPtr/map` | 厚实体；`jobs` 是“作业栈”（可前插工具任务、可内插入库作业） | `NPC.hpp:104-229` |
| `ItemPreset` | `graphic/color/name/specificCategories/categories/components/nutrition/growth/fruits/organic/container/multiplier/fitsin/containIn/decays/decaySpeed/decayList/attack/resistances/bulk/condition/addsEffects/removesEffects` | 物品静态定义；加载后字符串解析为索引 | `Item.hpp:52-90` |
| `Item` | `type/categories/flammable/decayCounter/resistances/attemptedStore/attack/condition/color/graphic/container/internal` | 运行时物品；`internal` 表示属于 NPC 内部容器不入瓦片 itemList | `Item.hpp:95-165` |
| `Container` | `items(set<shared_ptr<Item>>)/capacity/reservedSpace/listeners(vector<ContainerListener*>)/listenersAsUids(vector<int>)/water/filth` | 继承 Item；容量按 bulk 扣减 | `Container.hpp:36-46`；`Container.cpp:52-137` |
| `ConstructionPreset` | `maxCondition/graphic/walkable/materials/producer/products/name/blueprint/tags[TAGCOUNT]/productionSpot/dynamic/spawnCreaturesTag/spawnFrequency/category/placementType/blocksLight/permanent/color/tileReqs/tier/description/fallbackGraphicsSet/graphicsHint/chimney/trapAttack/trapReloadItem/moveSpeedModifier/passiveStatusEffects` | 建筑定义；`blueprint = (graphic[0], (size-1)/graphic[0])` | `Construction.hpp:67-97`；`Construction.cpp:664-665` |
| `Construction` | `condition/maxCondition/graphic/color/type/walkable/materials/producer/products/jobList(deque<ItemType>)/progress/container/materialsUsed/stockpile/farmplot/dismantle/time/built/flammable/smoke/repairJob/map` | 运行时建筑；`condition` 初始为 `-maxCondition`，需 BUILD 任务逐点累加到正并消耗材料才算建成 | `Construction.hpp:112-137`；`Construction.cpp:83-114, 201-270` |
| `Stockpile` | `symbol/a/b/capacity/amount(map<ItemCategory,int>)/allowed(map<ItemCategory,bool>)/reserved(map<Coordinate,bool>)/containers(map<Coordinate,shared_ptr<Container>>)/colors/limits/demand/lastDemandBalance` | 堆放区账本与每格内部容器 | `Stockpile.hpp:32-111` |
| `Squad` | `name/memberReq/members(list<int>)/generalOrder/orders(vector<Order>)/targetCoordinates/targetEntities/priority/weapon/armor` | 小队命令与装备类别 | `Squad.hpp:31-101` |
| `Faction` | `members(list<weak_ptr<NPC>>)/membersAsUids(list<int>)/trapVisible(map<Coordinate,bool>)/friends(set<FactionType>)/friendNames/name/index/trapVisibleMutex/jobs(unused)/goals(vector<FactionGoal>)/goalSpecifiers(vector<int>)/currentGoal/activeTime/maxActiveTime/active/aggressive/coward` | 阵营目标机与共享知识 | `Faction.hpp:48-125` |
| `NPCPreset` | 见 REPORT 表 6.2 | 生物定义 | `NPC.hpp:77-102` |

## B. 关键常量与参数表（阈值/周期/上限/迭代次数）

| 名称 | 值 | 位置 | 作用/触发 |
|---|---|---|---|
| `UPDATES_PER_SECOND` | 25 | `Include/Goblin/Util/GCamp.hpp:18` | 逻辑帧率；`MainLoop` 每帧目标时长 `1000/25=40ms`（`GCamp.cpp:154`） |
| `MONTH_LENGTH` | 6000 tick ≈ 4 分钟 | `Include/Goblin/Util/Game.hpp:43` | 月度结算、季节推进、1 年 = 12 月 ≈ 48 分钟 |
| `BFS_MAX_DISTANCE` | 20 | `Game.hpp:41` | 仅定义，[归纳] 未见引用（死常量） |
| `LOS_DISTANCE` | 12 | `Include/Goblin/Entity/NPC.hpp:38` | `ScanSurroundings` 探测盒半径 |
| `MAXIMUM_JOB_ATTEMPTS` | 5 | `NPC.hpp:39` | 与 `Job` 默认 `attemptMax(5)` 数值一致（`Job.cpp:50`）；宏本身未见引用 |
| `THIRST_THRESHOLD` | `25*60*10 = 15000` | `NPC.hpp:41` | 口渴效果；>2 倍渴死（`NPC.cpp:446`） |
| `HUNGER_THRESHOLD` | `6000*6 = 36000` | `NPC.hpp:42` | 饥饿效果；>48000 打断/同类相食，>72000 饿死（`NPC.cpp:314, 449`） |
| `WEARY_THRESHOLD` | `25*60*12 = 18000` | `NPC.hpp:43` | 疲劳；睡眠每 tick 减 25（`NPC.cpp:1199`） |
| `DRINKABLE_WATER_DEPTH` | 2 | `NPC.hpp:44` | 直接饮水所需水深（`NPC.cpp:885`） |
| `WALKABLE_WATER_DEPTH` | 1 | `NPC.hpp:45` | 超过则 `SWIM`（`NPC.cpp:466`） |
| `ENTITYHEIGHT` | 5 | `Include/Goblin/Entity/Entity.hpp:29` | 弹道低于此高度可命中；`GetHeight` 飞行/高地时 +2（`NPC.cpp:3251`） |
| `thinkSpeed` | `25/5 = 5` | `NPC.cpp:109` | 任务决策约 5Hz |
| 初始背包容量 | 30 | `NPC.cpp:115` | `new Container(pos, 0, 30, -1)` |
| `moveCost` 地形默认 | 草 1；沟/河床 `Random(3,5)`；沼泽 `Random(6,10)`；泥 5 | `Tile.cpp:97-131` | 寻路代价基础 |
| 门/陷阱/隧道惩罚 | 无手门 +50；陷阱可见 100/不可见 1；隧道穿建筑 50；火 +500 | `Tile.cpp:488-528` | `CacheTile::GetMoveCost` |
| 移动速度 | 兽人 17、地精 22 | `Library/gcamp_core/creatures.dat:10, 44` | 与 `nextMove > 100` 累积联动（`NPC.cpp:1675-1682`） |
| 指派矩阵上限 | 20（menial/expert 各） | `JobManager.cpp:392-402` | 每次 `AssignJobs` 收集的作业数 |
| 指派分值 | `10000 - Distance`；工具不符 `-2000`；空位 1 | `JobManager.cpp:429-438` | Hungarian 最大权 |
| 寻路并发上限 | 12 | `NPC.cpp:1724, 1736` | 全局 `pathingThreadCount` |
| KILL 重寻路 | 约 2 秒（`Random::Generate(49)==0`，25Hz） | `NPC.cpp:1150` | 追击节拍 |
| `Job` 默认尝试 | 5 | `Job.cpp:50` | 超过则 `Fail()` |
| 建造材料 | 同预设 `materials` 数量（如 Totem pole 5×Log；Pontoon bridge 4 Barrel+4 Plank+2 Rope） | `constructions.dat:38-60` | `Construction::Build` 校验 `materials.size() == materialsUsed->size()`（`Construction.cpp:209`） |
| 建造材料回收率 | 80% 不可回收（`Random(9)<8`） | `Construction.cpp:219-222` | BUILD 时生成 debris |
| 修理速度 | 每次 `Repair()` 条件 +1，满返回 100 | `Construction.cpp:1079-1082` | 每月 `SpawnRepairJob`（`Game.cpp:1089-1093`） |
| 建造伤害系数 | 斩 0.5 / 刺 0.25 / 毒 0.1 / 其余 1.0 | `Construction.cpp:986-999` | 火伤 1/5 概率点燃（`Construction.cpp:1004-1006`） |
| 农田生长 | > `MONTH_LENGTH*2` 且 1/4 概率推进；1/10 枯死 | `Farmplot.cpp:98-110` | 成熟发 HIGH 收获作业 |
| 水抽样 | 1/50 + 末尾 10 | `Game.cpp:1152, 1166-1178` | 每节点约 2 秒一次 |
| 蒸发 | 水 1/100（非河床）；渗入 `TILEGRASS` 1/10、`TILEBOG` 永不（soakage 0） | `Water.cpp:97, 307-314` | `Random::Generate(soakage)==0` |
| 水面蒸发（depth≤1） | 草地 1/10、沼泽 0、否则 1/500 | `Water.cpp:306-314` | — |
| 火温度上限 | 800 | `Fire.cpp:74` | — |
| 火自然衰减 | 1/10 概率 `--temperature` 并 `Map::Burn` | `Fire.cpp:89-92` | — |
| 火花间隔 | `150 - max(0,(T-50)/8)`，抽 0 触发 | `Fire.cpp:100-102` | 温度越高间隔越小（150→57） |
| 火点燃物品加温 | +250 | `Fire.cpp:160` | 生成 ash 并统计 |
| 污物/血单格容量 | 污 5；血 255 | `Game.cpp:1961, 1969, 2070, 2078` | 溢出沿 flow 扩散 |
| 污物/血扩散迭代上限 | 1000 | `Game.cpp:1947, 2063` | 超出停止 |
| 腐烂（DecayItems） | 每月 `--decayCounter` | `Game.cpp:1889-1898` | 归零按 `decayList` 生成或变污物 |
| 血月衰减 | `Depth -= 50`/月 | `Game.cpp:1924` | ≤0 移除 |
| 存档压缩 | zlib level 6（`io::zlib_params params(6)`） | `Serialization.cpp:191-194` | `compressSaves` 控制 |
| 存档格式 | 魔术 `0x47434d50` + 格式版本 `0x01` + 压缩标志 | `Serialization.cpp:94-97, 175-188` | — |
| 自动存档 | 每年 EarlySpring 写 `autosave1/autosave2` 交替 | `Game.cpp:1103-1110` | `autosave` cvar |
| 安全月 | 初始 3 个月 | `Game.hpp:85, 89` | 不刷敌对怪 |
| 敌袭抽签 | 1/(25·60·15)；超 `25·60·25` 强制 | `Events.cpp:58-59` | 期望约 15 分钟，硬上限 25 分钟 |
| 良性动物 | 1/(25·60·2)；总数 <20；距营地 ≥100；生成 1–10 只 | `Events.cpp:65, 169, 177-183` | localwildlife |
| 移民 | `existingImmigrants < OrcCount/7`；1/(25·60·30) | `Events.cpp:78-79` | immigrant 标签 |
| 迁徙 | 春夏秋 1/(25·60·30)；数量 ×3 | `Events.cpp:84-92, 223-229` | migratory 标签 |
| 初始生成 | 15 地精、6 兽人、30 Bloodberry 种子、5 Blueleaf、30 Nightbloom、20 Bread、2 尸 | `GCamp.cpp:241-267` | New Game |
| 营地疾病修正 | `int(pow((pop-20)/10, 2))` | `Camp.cpp:135` | 从玩家友方 `DISEASE_RES` 扣除（`NPC.cpp:544`） |
| 状态效果：狂暴/恐慌 | PANIC 冷却 5s、传染 75%；RAGE 7s、力量×2、闪避×0.5 | `StatusEffect.cpp:59-65, 130-138` | — |
| 状态效果：疾病 | 3 个月、传染 50%、力量×0.5、移速×0.75、疾病抗性 | `StatusEffect.cpp:263-305` | COLLYWOBBLES/DROOPS/RATTLES/CHILLS |
| 状态伤害节拍 | 每 `UPDATES_PER_SECOND`(25 tick) 结算 `damage.second` | `NPC.cpp:556-567` | 如 BLEEDING 4/次、BURNING 7/次 |
| 疾病传染抽签 | 每 tick 1/1000，然后 `Random(100) < contagionChance` | `NPC.cpp:608-620` | 对 `adjacentNpcs` |
| 自然恢复 `Naturify` | 1/25 抽一格；邻域阈值 6（腐败<100）或 1 | `Map.cpp:749, 382-384` | — |
| `Partial` 构造函数/观察者 | `Naturify` 阈值 5×5 | `Map.cpp:375-381` | — |
| 鼠标/键位 | `m` Squads、`s` StockManager、`j` Jobs、`t` TerrainOverlay、` ` Pause 等 | `Config.cpp:88-106` | 可重绑（`KeysMenu`，`GCamp.cpp:998-1066`） |
| 默认 cvar | `riverWidth=30, riverDepth=5, resolution=800x600, halfRendering=0, compressSaves=0, autosave=1, pauseOnDanger=0` | `Config.cpp:71-88` | — |

## C. 核心算法伪代码/公式

### C.1 匈牙利指派（`JobManager::AssignJobs` + `FindBestMatching`）

```text
每 tick 执行一次 AssignJobs():
  maxToolJobs[c] = CategoryQuantity(c) - toolJobs[c].size()      # 由现有库存工具数限流
  for p in [VERYHIGH, HIGH, MED, LOW]:
    if available[p] 为空或没有空闲 NPC: continue
    menialJobs=[]; expertJobs=[]
    for job in available[p]:
      if job.assigned != -1 or job.Removable(): continue
      if job.RequiresTool() and maxToolJobs[job.tool] <= 0: continue
      if job.RequiresTool(): --maxToolJobs[job.tool]
      if job.menial  and menialJobs.size() < 20: menialJobs.push(job)
      if !job.menial and expertJobs.size() < 20: expertJobs.push(job)
    for group in [(menialJobs, menialWaiting), (expertJobs, expertWaiting)]:
      n = max(group.jobs.size(), group.npcs.size())
      if n == 0: continue
      M = n×n matrix filled 1
      for x in npcs, y in jobs:
        if jobs[y].tasks 空或 target==(0,0): M[x][y] = 1
        else: M[x][y] = 10000 - Distance(jobs[y].tasks[0].target, npcs[x].pos)
        if jobs[y].RequiresTool() and npcs[x] 未持该类工具: M[x][y] -= 2000
      match = FindBestMatching(M)          # 匈牙利，O(n^3)，返回每个 npc 对应的 job 下标
      for x, y in match:
        if y < jobs.size(): job.Assign(npc.uid); npc.StartJob(job); 从等待表移除;
                            if job.RequiresTool(): toolJobs[job.tool].push(job)
```

匈牙利 `FindBestMatching` 要点（`Source/Task/KuhnMunkres.cpp:19-147`）：初始化 `lx[x]=max_y costs(x,y)`、`ly=0`、`xy/yx=-1`；对每个未匹配行 BFS 增广，维护 `slack[y] = lx[x]+ly[y]-costs(x,y)`；无增广边时 `delta = min slack`，更新 `lx[S]-=delta, ly[T]+=delta, slack[非T]-=delta`；用 `prev` 回溯翻转匹配，复杂度 O(n³)。

### C.2 库存驱动的生产/采集派单（`StockManager::Update`，`StockManager.cpp:130-322`）

```text
for type in all Items:
  difference = minimums[type] - typeQuantities[type]
  if type ∉ producables or minimums[type] <= 0 or difference <= 0:
     goto dump_check
  difference = max(1, difference / Item::Presets[type].multiplier)
  if type ∈ fromTrees:
     difference -= treeFellingJobs.size()
     for tree in designatedTrees while difference > 0:
        if type ∈ tree.components:
           AddJob(Fell tree: MOVEADJACENT, FELL; requires Axe; Attempts 50; DisregardTerritory)
           treeFellingJobs.push((job, tree)); erase tree; --difference
  else if type ∈ fromEarth:                      # Bog iron
     difference -= bogIronJobs.size()
     for i in [bogIronJobs.size(), max(1, designatedBog/100)) while difference>0:
        AddJob(Gather bog iron: MOVE, BOGIRON, STOCKPILEITEM); --difference
  else if type == "Water":
     difference -= barrelWaterJobs.size()
     if difference > 0 and FindWater(Camp.Center) valid:
        AddJob(Fill barrel: FIND Barrel(EMPTY), MOVE, TAKE, FORGET, MOVEADJACENT(water), FILL, STOCKPILEITEM)
  else:
     range = workshops.equal_range(producers[type])
     k = distance(range)
     if k > 0:
        jobCount = min(max(1, difference / k), 10)
        for workshop in range while difference > 0:
           found = count(jobList 中 == type)
           difference -= found; 
           for i in [found, jobCount): workshop.AddJob(type); if rand(10)<8: --difference
  dump_check:
  if type ∈ dumpables and difference < -(minimum<=0 ? 100 : minimum) * 2 and rand(60)==0:
     if spawningPool alive: AddJob(Dump type: MOVE, TAKE, MOVEADJACENT(pool), PUTIN(pool), LOW)
# 末尾清理 treeFellingJobs/bogIronJobs/barrelWaterJobs 失效弱引用；被取消的砍树把树放回 designatedTrees
```

### C.3 工坊生产作业拆分（`Construction::AddJob` / `SpawnProductionJob`）

```text
AddJob(item):
  if dismantle: return
  jobList.push_back(item)
  if jobList.size() == 1: SpawnProductionJob()

SpawnProductionJob():
  if reserved(建筑被其他作业预留): return false
  compList = []
  for c in Item::Components(jobList.front()):
     it = Game.FindItemByCategoryFromStockpiles(c, Center(), APPLYMINIMUMS)
     if !it: 解预留 compList; jobList.pop_front(); return false
     it.Reserve(true); compList.push(it)
  for it in compList: it.Reserve(false)         # 交给子作业各自预留
  parent = Job("Produce X", MED, menial=false); parent.ConnectToEntity(this); parent.ReserveEntity(this)
  for c in Components(jobList.front()):
     pick = Job("Pickup c for 建筑", MED, menial=true)
     pick.tasks = [FIND(c, APPLYMINIMUMS|EMPTY), MOVE, TAKE, MOVE(container.pos, container), PUTIN(container.pos, container)]
     pick.Parent(parent); parent.PreReqs().push(pick); JobManager.AddJob(pick)
  parent.tasks = [MOVE(生产位), USE(生产位, this)]
  JobManager.AddJob(parent)
  return true
```

### C.4 战斗伤害与命中公式（`NPC::Hit/Damage`，`NPC.cpp:2260-2431`）

```text
Hit(target, careful):
  for atk in attacks:
    if atk.cooldown > 0: continue
    atk.resetCooldown()
    if target is NPC and rand(100) < target.effectiveStats[DODGE]: continue      # 闪避
    a = atk
    if a.type == WIELDED: a = GetMainHandAttack(a); if rand(10)==0: 磨损主手
    if target is NPC and !careful and attacker.STRENGTH >= target.SIZE:
        if a.type == BLUNT or rand(4)==0:                                      # 击飞
            dx = (target.x - self.x) * max((STRENGTH - target.SIZE)/2, 1)
            target.CalculateFlightPath(target.pos + (dx,dy), speed=rand(25, 44))
    target.Damage(&a, attacker)

Damage(attack):
  res = map(damage type -> PHYSICAL/MAGIC/FIRE/COLD/POISON)
  resistance = (100 - effectiveResistances[res]) / 100
  damage = int(DiceToInt(attack.amount) * resistance)
  health -= damage
  for (effect, chance) in attack.statusEffects: if rand(100) < chance: TransmitEffect(effect)
  if health <= 0: Kill(...)
  if damage > 0:
     if res == PHYSICAL and rand(100) > effectiveResistances[BLEEDING]: 喷 blood(75 + damage*20);
         if rand(10)==0 and type in {SLASH,PIERCE}: 生成 Gib 抛射物
         if damage >= maxHealth/3 and type == BLUNT and rand(10)==0: AddTrait(CRACKEDSKULL)
     else if res == FIRE and rand(max(2, 10-damage))==0: AddEffect(BURNING)
     aggressor = attacker; 打断 Sleep
```

### C.5 世界生成高度阈值与水流扩散（`Game::GenerateMap`、`WaterNode::Update`）

```text
GenerateMap(seed):
  river: 4 控制点（起/中1/中2/终，起终距离 >=100），digBezier(width=riverWidth, -depth)
  hills = 0; while hills < Width()/66 and tries < 1000:
     c = 随机点; 四向 70 格内距水 <35 则跳过
     对 3 个中心（c 与两处 radius-7 随机点）: addHill(h=rand(15,35), r=rand(1,3)); ++hills
  rainErosion(Width*Height*5, 0.005, 0.30)
  kernelTransform(dx={-1,1,0}, dy={0,0,0}, w={0.33,0.33,0.33})
  for each tile:
     h = heightMap(x,y)
     if h < waterlevel(-0.8): tile = (附近 ±3 有 >= waterlevel 则 DITCH 否则 RIVERBED); 创建 Water(RIVERDEPTH)
     elif h < 4.5: GRASS else ROCK
  一个 BOG（距河 >30，椭圆半径 25 ± 游走 5）
  每格 Naturify; RandomizeWind; CalculateFlow; UpdateCache

WaterNode::Update():
  if 在 RIVERBED: timeFromRiverBed=1000; depth = max(depth, RIVERDEPTH)
  if depth > 1:
     if timeFromRiverBed == 0 and rand(100)==0: --depth
     if timeFromRiverBed > 0 and depth < RIVERDEPTH: depth += 10
     邻域 = 同高度或低洼(onlyLowTiles) 或 depth > RIVERDEPTH*3 且 !blocksWater 的格
     divided = 邻域 water depth 之和 / 邻域数（整数）
     for each 邻域水格: water.depth = divided; 污物按 flow 方向传递（--filth, ++neighbor.filth）; 物品按 rand(bulk)==0 顺流移动
     否则（邻格无水）CreateWater(coord, divided, timeFromRiverBed)
     if onlyLowTiles: depth = 1
  else: soakage = grass?10 : bog?0 : 500; if rand(soakage)==0: depth=0; return true(蒸发)
```

## D. 端到端调用链（≥1 条，带锚点）

### D.1 从“玩家划砍树区”到“原木入库”

1. **设计区**：UI 调 `Game::DesignateTree(Coordinate a, Coordinate b)`（`Source/Util/Game.cpp:1749-1765`）→ 对范围内树 `natObj->Mark()` 并 `StockManager::UpdateTreeDesignations(natObj, true)`（`StockManager.cpp:391-417`）把树加入 `designatedTrees`、`Map::Mark(p)`。
2. **需求出现**：玩家或初始状态设定 `minimums["Wood log"] > 0`。每秒 `Game::Update` 第 1257 行调 `StockManager::Update()`（`Game.cpp:1257`），读到 `difference > 0` 且 `type ∈ fromTrees` → 取 `designatedTrees` 中组件含该木材的树，生成 `Job("Fell tree", MED, 0, menial=true)`：`Attempts(50)`、`ConnectToEntity(tree)`、`DisregardTerritory()`、`SetRequiredTool("Axe")`、tasks=`MOVEADJACENT(tree) → FELL(tree)`（`StockManager.cpp:136-174`），`JobManager::AddJob(fellJob)`，并记入 `treeFellingJobs`。
3. **入队与匹配**：`JobManager::AddJob`（`JobManager.cpp:44-62`）检查 Attempt/领地/火 → `availableList[MED]` 入队；同一 tick `AssignJobs()`（`JobManager.cpp:376-518`）把空闲 menial NPC 与 MED 作业做 Hungarian 匹配。
4. **执行**：NPC `Think` 中 `MOVEADJACENT` 找相邻格并 `findPath`（`NPC.cpp:756-781, 1726-1746`）→ `Move()` 逐 tick 推进（`NPC.cpp:1675-1722`）→ 到达后执行 `FELL`：每 tick 调 `tree->Fell()`（约 100–150 次），`mainHand` 每 300 次磨损一次；`Fell()<=0` 时按 `NatureObject::Presets[tree].components` 生成物品，若下一任务是 `STOCKPILEITEM` 则边生成边 `PickupItem`，并 `statistics.RegisterNewItemBuilt`（`NPC.cpp:1056-1090`），随后 `RemoveNatureObject(tree)`。
5. **入库**：`STOCKPILEITEM` 调 `Game::StockpileItem(carried, returnJob=true, disregardTerritory=true)`（`NPC.cpp:1310-1333`）→ `Game::StockpileItem`（`Game.cpp:1349-1462`）遍历 `staticConstructionList` 中 `stockpile` 建筑，匹配 `Allowed(categories)` 且 `!Full(type)` 的最近者，`FindItemByCategory(fitsin, NOTFULL, bulk)` 找内部容器，`ReserveSpot/ReserveSpace/ReserveEntity` 后生成 `Move→TAKE→MOVE(target)→PUTIN` 作业，并从 `jobs` 中间插入执行（`NPC.cpp:1323-1328`）。
6. **账本更新**：`PUTIN` 调 `Container::AddItem`（`NPC.cpp:834-867`；`Container.cpp:52-68`）→ 通知 `Stockpile::ItemAdded` 更新 `amount/demand`（`Stockpile.cpp:596-645`）→ 新物品在 `CreateItem` 构造时已通过 `SetFaction(PLAYERFACTION)` 触发 `StockManager::UpdateQuantity(type, +1)`（`Item.cpp:540-547`；`Game.cpp:792-850`）；同时 `Item::Reserve(false)`/`PutInContainer` 也会触发 `StockpileItem` 兜底（`Item.cpp:160-182`）。下一轮 `StockManager::Update` 看到数量增加，砍伐派单减少直至缺口为 0。
7. **渲染**：`Game::Draw` → `renderer->DrawMap` 遍历 `staticConstructionList/dynamicConstructionList` 与瓦片 `itemList` 绘制库存物品（`TCODMapRenderer.cpp:120-140`）。

### D.2 从“新建小队 + Guard 命令”到“兽人远程登高警戒”

1. 玩家按 `m`（默认键位 `Config.cpp:92`）→ `SquadsDialog` 输入名字/人数/优先级点 Create（`SquadsDialog.cpp:160-168`）→ `Game::squadList` 插入 `Squad`。
2. 每秒 `Game::Update` 调 `squad->UpdateMembers()`（`Game.cpp:1248-1255`）→ 人数不足时 `Game::FindMilitaryRecruit()`（`Game.cpp:2185-2203`）挑未入队且生命最高的玩家兽人 → `members.push_back(uid)`、`npc->MemberOf(squad)`（`Squad.cpp:47-68`）。
3. 玩家在对话框点 Guard（`SquadsDialog.cpp:69, 230-237`）→ `UI::ChooseOrderTargetCoordinate` → `Game::SetSquadTargetCoordinate(GUARD, target, squad)`（`Game.cpp:2210-2219`）→ `squad->AddOrder(GUARD)` + `AddTargetCoordinate(target)` + 地图上 5 秒闪烁 marker。
4. 成员每轮 `Think`：`GetSquadJob`（`NPC.cpp:1895-2014`）先确保有对应武器（FIND→MOVE→TAKE→WIELD，从堆放区），若远程武器确保 Quiver 与弹药；然后 `squad->GetOrder(npc->orderIndex)` 返回 `GUARD`；远程武器则 `Map::FindRangedAdvantage(target)` 找 `RANGEDADVANTAGE`（`HIGHGROUND` 被动效果自动加标签，`Construction.cpp:655-656`）空格，生成内部作业 `MOVE(p) → WAIT(75)`；近战生成 `MOVENEAR(target) → WAIT(25)`；距目标 <10 时 `npc->run=false` 取消奔跑（`NPC.cpp:1995`）。
5. `Think` 的 `MOVENEAR` 分支随机在目标半径 5 内找可行走/无危险/LOS 格并替换为 `MOVE`（`NPC.cpp:729-753`）；`WAIT` 用 `timer > Coordinate.x` 编码延时（`NPC.cpp:783-786`），到期 `TaskFinished(TASKSUCCESS)` 后 `GetSquadJob` 再次取同一命令循环。
6. 挨打的敌对接近时 `PlayerNPCReact` 的 `aggressive` 分支会清空当前 Guard 作业生成 `Kill`（`NPC.cpp:2077-2100`），`KILL` 任务近战 `Hit` 或远程 `FireProjectile`（消耗箭袋弹药，`NPC.cpp:2310-2336`）。

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号/对象 | 路径:行号 | 说明 |
|---|---|---|---|
| 1 | `UPDATES_PER_SECOND` | `Include/Goblin/Util/GCamp.hpp:18` | 25Hz |
| 2 | `MONTH_LENGTH` | `Include/Goblin/Util/Game.hpp:43` | 6000 tick/月 |
| 3 | `Game::GCMain` | `Source/Util/GCamp.cpp:69` | 入口 |
| 4 | `MainLoop` | `Source/Util/GCamp.cpp:144-180` | 主循环与 sleep 对齐 |
| 5 | `StartNewGame` | `Source/Util/GCamp.cpp:182-283` | 开局生成 |
| 6 | `Game::Update` | `Source/Util/Game.cpp:1079-1347` | 系统调度 |
| 7 | `Game::GenerateMap` | `Source/Util/Game.cpp:1555-1718` | 地图生成 |
| 8 | `Game::PlaceConstruction` | `Source/Util/Game.cpp:133-243` | 建造作业与前置 |
| 9 | `Game::PlaceStockpile` | `Source/Util/Game.cpp:245-287` | 堆放区即时创建并 RefreshStockpiles |
| 10 | `Game::StockpileItem` | `Source/Util/Game.cpp:1349-1462` | 入库选择/优先级 |
| 11 | `Game::FindItemByCategoryFromStockpiles` | `Source/Util/Game.cpp:942-964` | 线性扫描所有堆积区（TODO 注） |
| 12 | `Game::ProgressScreen` | `Source/Util/Game.cpp:613-652` | 后台加载/存档线程（`XXX heavily experimental`） |
| 13 | `Game::Init` | `Source/Util/Game.cpp:673-714` | SDL 渲染器、srand、buffer |
| 14 | `Game::ResetRenderer` | `Source/Util/Game.cpp:716-748` | 字符/瓦片集渲染器切换 |
| 15 | `Game::save/load` | `Source/Util/Game.cpp:2882-3004` | 世界根对象序列化与读档迁移 |
| 16 | `Game::CreateItem` | `Source/Util/Game.cpp:792-850` | 物品构造/注册 |
| 17 | `Game::FindMilitaryRecruit` | `Source/Util/Game.cpp:2185-2203` | 小队按健康度补员 |
| 18 | `Map::Map` | `Source/Eden/Map.cpp:37-58` | 500×500、-0.8 水位 |
| 19 | `Map::getWalkCost` | `Source/Eden/Map.cpp:84-90` | 寻路代价入口 |
| 20 | `Map::IsWalkable` | `Source/Eden/Map.cpp:97-113` | 飞行/门规则 |
| 21 | `Map::CalculateFlow` | `Source/Eden/Map.cpp:510-726` | 流向场与 O(1) 水缓存 |
| 22 | `Map::UpdateCache` | `Source/Eden/Map.cpp:778-784` | 脏瓦片同步 |
| 23 | `Map::save/load` | `Source/Eden/Map.cpp:801-853` | 地图存档与版本迁移 |
| 24 | `Tile::ResetType` | `Source/Entity/Tile.cpp:70-151` | 地形参数与随机外观 |
| 25 | `Tile::SetWalkable` | `Source/Entity/Tile.cpp:175-189` | 不可走时 Bump 实体 |
| 26 | `Tile::WalkOver` | `Source/Entity/Tile.cpp:321-333` | 踩踏成泥 |
| 27 | `CacheTile::GetMoveCost(void*)` | `Source/Entity/Tile.cpp:488-509` | 门/陷阱/隧道代价 |
| 28 | `CacheTile::GetMoveCost()` | `Source/Entity/Tile.cpp:511-528` | 火/桥/水深/建筑代价 |
| 29 | `NPC::Think` | `Source/Entity/NPC.cpp:655-1654` | 任务执行状态机 |
| 30 | `NPC::StartJob` | `Source/Entity/NPC.cpp:1656-1673` | 工具任务前插 5 步 |
| 31 | `NPC::TaskFinished` | `Source/Entity/NPC.cpp:208-266` | 回滚/弹栈/取消 |
| 32 | `NPC::HandleHunger` | `Source/Entity/NPC.cpp:310-370` | 饥饿抢占与同类相食 |
| 33 | `NPC::HandleThirst` | `Source/Entity/NPC.cpp:268-308` | 饮水作业 |
| 34 | `NPC::UpdateStatusEffects` | `Source/Entity/NPC.cpp:528-651` | 属性倍率/疾病/自动找药/传染 |
| 35 | `NPC::GetSquadJob` | `Source/Entity/NPC.cpp:1895-2014` | 小队装备与 GUARD/FOLLOW |
| 36 | `NPC::FindPath` | `Source/Entity/NPC.cpp:1726-1746` | 12 线程寻路入口 |
| 37 | `tFindPath` | `Source/Entity/NPC.cpp:1872-1893` | 路径计算与危险预扫 |
| 38 | `NPC::ScanSurroundings` | `Source/Entity/NPC.cpp:2928-3012` | 射线阵感知（注释自承不精确） |
| 39 | `NPC::Damage` | `Source/Entity/NPC.cpp:2363-2431` | 抗性/状态/血/gib/颅骨 |
| 40 | `NPC::Hit` | `Source/Entity/NPC.cpp:2260-2308` | 闪避/击飞/武器磨损 |
| 41 | `NPC::save/load` | `Source/Entity/NPC.cpp:3495-3634` | 按类型名存档、缺失兜底 |
| 42 | `Item::Item` | `Source/Entity/Item.cpp:46-117` | 可燃性/颜色推导 |
| 43 | `Item::~Item` / `SetFaction` | `Source/Entity/Item.cpp:119-126, 540-547` | 库存生命周期钩子 |
| 44 | `Item::UpdateVelocity` | `Source/Entity/Item.cpp:591-639` | 弹道推进与命中 |
| 45 | `Item::Impact` | `Source/Entity/Item.cpp:645-657` | 落地掉耐久/变 debris |
| 46 | `Item::save/load` | `Source/Entity/Item.cpp:686-748` | 名称存档与 debris 兜底 |
| 47 | `Container::AddItem` | `Source/Entity/Container.cpp:52-68` | 容量/监听者/水计数 |
| 48 | `Container::TranslateContainerListeners` | `Source/Entity/Container.cpp:170-180` | uid 重建监听者 |
| 49 | `Entity::Entity` | `Source/Entity/Entity.cpp:36` | uid 递增 FIXME |
| 50 | `Job::Job` | `Source/Task/Job.cpp:37-62` | 默认 attemptMax=5 等 |
| 51 | `Job::~Job` | `Source/Task/Job.cpp:64-79` | 释放预留与标记 |
| 52 | `Job::Fail` | `Source/Task/Job.cpp:221-225` | 失败级联父作业 |
| 53 | `Job::CreatePourWaterJob` | `Source/Task/Job.cpp:344-394` | 倒水作业（带水容器优先） |
| 54 | `JobManager::AddJob` | `Source/Task/JobManager.cpp:44-62` | 入队/等待/失败 |
| 55 | `JobManager::Update` | `Source/Task/JobManager.cpp:172-249` | 解冻/清理 |
| 56 | `JobManager::AssignJobs` | `Source/Task/JobManager.cpp:376-518` | Hungarian 指派 |
| 57 | `FindBestMatching` | `Source/Task/KuhnMunkres.cpp:19-147` | 匈牙利算法 |
| 58 | `StockManager::Init` | `Source/Mechanism/StockManager.cpp:62-128` | 可生产物识别 |
| 59 | `StockManager::Update` | `Source/Mechanism/StockManager.cpp:130-322` | 最低库存自动派单 |
| 60 | `StockManager::UpdateQuantity` | `Source/Mechanism/StockManager.cpp:323-351` | 库存计数与种子解锁 |
| 61 | `Construction::Build` | `Source/Mechanism/Construction.cpp:201-270` | 材料消耗/地形/工坊登记 |
| 62 | `Construction::Use` | `Source/Mechanism/Construction.cpp:317-474` | 生产完成与产物 |
| 63 | `Construction::ResolveProducts` | `Source/Mechanism/Construction.cpp:761-793` | 配方→工坊绑定 |
| 64 | `Construction::SpawnProductionJob` | `Source/Mechanism/Construction.cpp:795-866` | 生产前置搬运作业 |
| 65 | `Construction::Build` 材料回收 | `Source/Mechanism/Construction.cpp:219-222` | 80% 变 debris |
| 66 | `Stockpile::ItemAdded` | `Source/Mechanism/Stockpile.cpp:596-645` | 需求/再平衡/重排 |
| 67 | `Stockpile::Full` / `FreePosition` | `Source/Mechanism/Stockpile.cpp:456-529` | 扩容语义 |
| 68 | `Squad::GetOrder` | `Source/Mechanism/Squad.cpp:70-75` | 订单轮转 |
| 69 | `Squad::UpdateMembers` | `Source/Mechanism/Squad.cpp:47-68` | 补员/裁撤 |
| 70 | `Faction::FindJob` | `Source/Mechanism/Faction.cpp:203-318` | 阵营目标机 |
| 71 | `Events::Update` | `Source/Mechanism/Events.cpp:55-93` | 世界事件节律 |
| 72 | `Events::SpawnHostileMonsters` | `Source/Mechanism/Events.cpp:133-166` | tier 加权刷怪 |
| 73 | `WaterNode::Update` | `Source/Mechanism/Water.cpp:70-318` | 水扩散/蒸发/流动 |
| 74 | `FireNode::Update` | `Source/Mechanism/Fire.cpp:67-200` | 火传播与点燃 |
| 75 | `Weather::SeasonChange` | `Source/Mechanism/Weather.cpp:146-209` | 季节地表翻面参数 |
| 76 | `StatusEffect::StatusEffect` | `Source/Mechanism/StatusEffect.cpp:28-310` | 状态效果硬编码表 |
| 77 | `Spell::UpdateVelocity` | `Source/Mechanism/Spell.cpp:85-149` | 法术弹道/命中 |
| 78 | `Statistics::GetProgressionLevel` | `Source/Util/Statistics.cpp:172-215` | 6 档进度阈值（workshops 未维护） |
| 79 | `Game::SaveGame` | `Source/Config/Serialization.cpp:169-204` | 存档头/压缩/后台写 |
| 80 | `Mods::LoadMod` | `Source/Config/Mods.cpp:135-181` | Mod 加载/覆盖/元数据 |
| 81 | `Mods::Load` | `Source/Config/Mods.cpp:210-226` | 加载顺序与 Resolve |
| 82 | `Random::Init` | `Source/Math/Random.cpp:267-271` | 时间播种 |
| 83 | `TCODMapRenderer::DrawMap` | `Source/Graphics/TCODMapRenderer.cpp:60-140` | 渲染热点（TODO） |
| 84 | `Menu::AddChoice` tier 判断 | `Source/User/Interface/Menu.cpp:191-199` | 建造分档门槛 |
| 85 | `Camp::UpdateTier`（仅声明） | `Include/Goblin/Mechanism/Camp.hpp:67` | 未实现 |
| 86 | `Game::hostileSquadList`（死字段） | `Include/Goblin/Util/Game.hpp:157` | 未使用 |
| 87 | `Script::Init`（被注释） | `Source/Util/GCamp.cpp:78` | 脚本停用 |
| 88 | `CMakeLists.txt` Python 2.7 | `CMakeLists.txt:26` | 遗留依赖 |

## F. 项目专有术语/枚举速查

| 术语/枚举 | 含义 | 取值/锚点 |
|---|---|---|
| `UPS` / `UPDATES_PER_SECOND` | 每秒逻辑更新次数 | 25（`GCamp.hpp:18`） |
| 月（`MONTH_LENGTH`） | 6000 tick ≈ 4 分钟；无日/时细分 | `Game.hpp:43` |
| `Season` | 一年 12 季（每季=1 月） | `EarlySpring…LateWinter`（`Game.hpp:47-61`） |
| 营地（Camp） | 玩家聚落中心/领地/等级/水区/刷怪池 | `Camp.hpp:30-98` |
| 等级（tier/progression） | 0 Clearing / 1 Camp / 2 Settlement / 3 Outpost / 4 Fort / 5 Stronghold / 6 Citadel | `Announce.cpp:214-244`；判定 `Statistics.cpp:172-215` |
| 堆（Pile/Stockpile） | 存储区，每格内部容器，可自动扩容，无类别限制的新版设计 | `Stockpile.hpp:32-111`；`Readme.txt` 0.2 节 |
| 设计区（designation） | 玩家划定的砍树/收获/挖掘/水区/沼泽采集范围，转为 `Mark` 与 Job | `Game.cpp:1740-1765, 1801-1856, 2408-2432` |
| Menial / Expert | 杂工（地精）/专家（兽人）任务分流；由 `Job.menial` 与 `NPC.expert` 决定 | `Job.hpp:55, 105`；`JobManager.cpp:156, 317-338` |
| `NPCPreset.ai` | `PlayerNPC / PeacefulAnimal / HungryAnimal / HostileAnimal` | `NPC.cpp:2643`；`InitializeAIFunctions` 2694-2702 |
| 内部作业 `Job.internal` | 不回流 JobManager 的 NPC 自发作业（吃/喝/睡/逃/打/守/搬） | `Job.hpp:129`；`NPC.cpp:1592-1648` |
| `Job::menial` | true 只给非专家，false 只给专家 | `JobManager.cpp:156, 399-402` |
| `ItemCategory` / `ItemType` | 类别（可继承 `parent`）与具体物品，二者均为 `int` 索引 | `Item.hpp:42-50, 52-90` |
| 配方字段 `constructedin` | 物品在哪个工坊生产 | `Item.hpp:71`；`Item.cpp:387-388` |
| `multiplier` | 批量产出系数，同时折算最低库存缺口 | `Item.cpp:381-382`；`StockManager.cpp:135` |
| `fitsin` / `containIn` | 物品应装入的容器类别 / 成品应装入的容器类别 | `Item.cpp:385-386, 524-538` |
| `fruits` | 消耗该物品/组件时返还的副产物（如种子） | `Item.cpp:270-277`；`Construction.cpp:424-436` |
| `demand` | 堆放区对“能容纳某类物品的容器”的需求计数 | `Stockpile.hpp:49`；`Stockpile.cpp:809-829` |
| `Action` 枚举 | 任务动作（35 项） | `Action.hpp:6-43` |
| `JobPriority` | VERYHIGH/HIGH/MED/LOW | `JobPriority.hpp:6-13` |
| `TaskResult` | TASKSUCCESS/TASKFAILNONFATAL/TASKFAILFATAL/TASKCONTINUE/TASKOWNDONE/PATHEMPTY | `TaskResult.hpp:6-14` |
| `Order` | NOORDER/GUARD/PATROL/FOLLOW | `Squad.hpp:31-36` |
| `FactionGoal` | destroy/kill/steal/patrol/idle | `Faction.hpp:39-46` |
| `TileType` | none/grass/ditch/riverbed/bog/rock/mud/snow | `Tile.hpp:30-41` |
| `DamageType` | slashing/piercing/blunt/magic/fire/cold/poison/wielded/ranged | `Attack.cpp:76-100` |
| `StatusEffectType` | HUNGER/THIRST/PANIC/CONCUSSION/DROWSY/SLEEPING/POISON/BLEEDING/FLYING/BADSLEEP/RAGE/SWIM/EATING/DRINKING/CARRYING/WORKING/BURNING/CRACKEDSKULLEFFECT/INVIGORATED/DRUNK/HEALING/HELPLESS/HIGHGROUND/TRIPPED/BRAVE/COLLYWOBBLES/DROOPS/RATTLES/CHILLS | `StatusEffect.hpp:48-75` |
| `Trait` | FRESH/CHICKENHEART/VETERAN/BOSS/CRACKEDSKULL | `NPC.hpp:51-57` |
| `Skill` | MASONRY/CARPENTRY | `NPC.hpp:59-63` |
| `ConstructionTag` | STOCKPILE/FARMPLOT/DOOR/WALL/BED/WORKSHOP/FURNITURE/CENTERSCAMP/SPAWNINGPOOL/BRIDGE/TRAP/RANGEDADVANTAGE/PERMANENT | `Construction.hpp:50-65` |
| `CursorType` | 各种光标模式（建造/堆放/砍树/收获/命令/挖掘/领地/收集等） | `MapRenderer.hpp:25-44` |
| `CacheTile` | 寻路只读快照 | `Tile.hpp:153-171` |
| `TCODParser` / `TCOD_dice_t` | libtcod 的文本结构解析器与骰子表达式（如 `1d10+5`） | `NPC.cpp:2626`；`creatures.dat` |
| `TCODNamegen` | 音节规则名字生成器 | `names.dat`；`GCamp.cpp` `TCODNamegen::generate`（`Game.cpp:394`） |

## G. 未验证项与待核验清单

1. **未构建/运行**：所有关于“运行时效果”的判断（tier 恒 0 导致菜单只能建 tier0、敌袭只刷 tier≤1、PATROL 退化为 Idle、DevConsole 链接断链、疾病修正实际数值）均为静态阅读推断；未编译验证 `Source/Scripting` 未参与链接后 `DevConsole.cpp:164-165` 是否真实链接失败（[推断] 会失败或依赖未定义符号）。
2. **`Random.hpp:22` 与 `Random.cpp:131` 不一致**：头文件 `typedef boost::rand48 GeneratorImpl`，注释写 “Mersenne Twister-based PNRG”；需以头文件实现为准（rand48）。
3. **`Tile::ResetType` 使用全局随机**：`Game::GenerateMap(seed)` 的局部 `Random::Generator` 只控制河道/山丘/侵蚀/沼泽/植物；瓦片外观与移动代价、`CreateWater` 等仍走全局 `Random::Generate`（`Tile.cpp:74-147`；`Game.cpp:1668`），[推断] 相同 seed 不能复现相同世界外观/路径代价，待实际运行核对。
4. **`Game::Update` 月度块 `EarlySpring` fall-through**：无 `break` 落入 `SpawnTillageJobs()`（`Game.cpp:1100-1113`）；是否有意需查原始 Bitbucket 仓库或版本说明（本仓库无历史）。
5. **`Camp::UpdateTier` 是否曾在旧版被调用**：本快照仅声明（`Camp.hpp:67`），`tier` 除存读档无赋值；[推断] 现代化迁移遗漏，需对照原版 `Stats`/`Camp` 代码（本仓库不含历史）。
6. **`Statistics::workshops/farmplots` 未递增**：`Statistics.cpp` 仅有 `RegisterNewConstructionBuilt` 写入 `constructionsBuilt` 映射，未更新私有 `workshops/farmplots`；是否由 `Statistics` 外友元/未包含文件访问需 grep 全仓库确认（已在 `Source Include` 检索无写入口）。
7. **`Construction::Use` 中 `allComponentsFound` 逻辑**：循环每轮重置 `allComponentsFound=false` 并检查，若某组件类别在容器中缺失会返回 -1；但依赖前置 Pickup 作业与 `Job::Reserved` 协同，异常时可能卡住/失败，未运行验证。
8. **`Container::GetItem`**：`return *items.find(item);`（`Container.cpp:87-90`）未检查 `end()`，[推断] 传入不存在指针会解引用未定义；未找到调用点触发路径。
9. **`Job::attempts` 与 `MAXIMUM_JOB_ATTEMPTS`**：宏出现在 `NPC.hpp:39`，Job 构造默认 5（`Job.cpp:50`）；是否有其他文件引用该宏（未全库检索）待核。
10. **`Game::Init` 采用 `TCOD_RENDERER_SDL`**（`Game.cpp:699-702`）忽略配置的 `renderer`；注释称 GLSL 在 ATI 驱动退出崩溃；实际各平台表现未验证。
11. **存档兼容性**：`Item/Construction/NPC` 类型用名称，但 `materials/products/jobList`、`StockManager` 的 `std::map<int,int>`、`Faction::goals` 等仍用整数；不同 `.dat` 版本/Mod 组合下读档错位风险未实测。
12. **`Mods::Load` 顺序**：`Mods.cpp:210-226` 先核心再遍历 `Paths::Get(Paths::Mods)`；目录遍历顺序依赖文件系统（`fs::directory_iterator`），同名覆盖的最终结果可能因平台而异，未实测。
13. **数值可疑点**：`NPC::Damage` 第 2409 行运算优先级 `Random::Generate(10) == 0 && attack->Type() == DAMAGE_SLASH || attack->Type() == DAMAGE_PIERCE` 使 PIEIRCE 总是触发 gib 判定（不受 1/10 限制），[推断] 逻辑 bug；未运行验证。
14. **`Game::Update` 火节点**：每 tick `Random::GenerateBool()` 后 `Update()`（`Game.cpp:1315`），火更新频率 50%，与 `Fire.cpp` 内部概率叠加后的实际传播速度未实测。
15. **`StatusEffect::StringToStatusEffectType` 默认返回 HUNGER**（`StatusEffect.cpp:401`），未知效果名会静默变为 HUNGER，未验证对 `.dat` 拼写错误的实际影响。
16. **`Tile::SetWalkable(false)` 的 bump**：`Game::BumpEntity` 只查 `npcList/itemList` 中的 uid 并移动实体（`Game.cpp:514-551`），未处理建筑/自然物占位，实际表现未测。
17. **`NPC::GetSquadJob` 的远程 GUARD `WAIT` 编码**：`Task(WAIT, Coordinate(5*15,0))` = 75 tick 即 3 秒（`NPC.cpp:1982`），近战 `WAIT(25 tick=1 秒)`（1990）；[推断] 与注释“5 sec”一致按 x/5 秒算。
18. **原始项目历史功能**：`Readme.txt` 所述 0.2/0.21 的疾病限制聚落、教程、Python 事件、移民等仅部分在当前代码中可见；教程脚本存在但脚本引擎停用，功能实际不可用。
19. **性能数字**：仓库无基准/帧率测量；`TCODMapRenderer.cpp:60`、`Map.cpp:643-647` 的性能说明均为作者注释，非实测。
20. **第三方依赖状态**：`vendor/libtcod` 版本、Python 2.7 依赖在目标环境能否构建未验证（`BUILD.using_cmake.md` 说明需 Debian chroot）。

## H. 补充公式与状态表（精读补充）

### H.1 状态效果硬编码表要点（`Source/Mechanism/StatusEffect.cpp:28-310`）

| 效果 | 冷却/持续 | 属性倍率（`statChanges`） | 持续伤害/其它 | 传染/抗性 | 锚点 |
|---|---|---|---|---|---|
| `PANIC` | 5 秒（`UPDATES_PER_SECOND*5`） | 无 | — | 传染 75% | `StatusEffect.cpp:59-65` |
| `CONCUSSION` | 5 秒 | 移速×0.5、闪避×0.5 | — | — | `StatusEffect.cpp:67-74` |
| `DROWSY` | 永久（-1） | 移速×0.8、闪避×0.8 | — | — | `StatusEffect.cpp:76-83` |
| `POISON` | 2 个月（`MONTH_LENGTH*2`） | 力量×0.5、移速×0.8、闪避×0.5 | — | — | `StatusEffect.cpp:92-100` |
| `BLEEDING` | 4 秒 | — | 每 25 tick 伤害 4（斩击） | 抗性=`BLEEDING_RES` | `StatusEffect.cpp:102-110` |
| `RAGE` | 7 秒 | 力量×2、闪避×0.5 | 正向效果 | — | `StatusEffect.cpp:130-138` |
| `SWIM` | 永久 | 闪避×0、力量×0.75 | 正向 | — | `StatusEffect.cpp:140-148` |
| `BURNING` | 10 秒 | — | 每 25 tick 伤害 7（火焰） | — | `StatusEffect.cpp:180-187` |
| `INVIGORATED` | 3 个月 | 力量/移速/闪避×1.25、毒抗×1.25 | 正向、不可见 | — | `StatusEffect.cpp:197-208` |
| `DRUNK` | 1 个月 | — | 醉酒乱走（`NPC.cpp:1589-1597`） | — | `StatusEffect.cpp:210-215` |
| `HEALING` | 1 个月 | — | 每 25 tick 治疗（`damage.second=-10`） | 正向 | `StatusEffect.cpp:217-225` |
| `HELPLESS` | 10 秒 | 移速×0、闪避×0 | — | — | `StatusEffect.cpp:227-234` |
| `TRIPPED` | 2 秒 | 移速×0.2、闪避×0.2 | — | — | `StatusEffect.cpp:245-252` |
| `COLLYWOBBLES/DROOPS/RATTLES/CHILLS` | 3 个月 | 力量×0.5、移速×0.75 | 疾病 | 传染 50%、`DISEASE_RES` | `StatusEffect.cpp:263-305` |

> 说明：`damage.first` 默认 `UPDATES_PER_SECOND`（25 tick），`damage.second` 为每次结算值（`StatusEffect.cpp:41-42`；`NPC.cpp:556-567` 用 `1d(second/5)+second` 骰子构造伤害攻击）；状态可被物品添加/移除（`Item::GoodEffectAdders/EffectRemovers`，`Item.cpp:661-679`），玩家友方 NPC 会在 `UpdateStatusEffects` 里自动寻找对应物品生成 `Get rid of <effect>` 作业（`NPC.cpp:569-605`）。

### H.2 天气季节参数表（`Source/Mechanism/Weather.cpp:146-209`）

| 季节 | `tileChange` | `changeAll` | `tileChangeRate` | `currentTemperature` | 说明 |
|---|---|---|---|---|---|
| `LateWinter` | true | false | 1 | 1 | 雪→草起步 |
| `LateFall` | true | false | 1 | -1 | 草→雪起步 |
| `EarlyWinter` | true | false | 200 | -1 | 快速转雪 |
| `Winter` | true | true | 500 | -1 | 按行全图翻面，从 `changePosition=0` 起 |
| `EarlySpring` | true | false | 100 | 1 | 融雪 |
| `Spring` | true | false | 200 | 1 | 融雪加速 |
| `LateSpring` | true | true | 500 | 1 | 按行全图翻面并重置 `changePosition=0` |

补充：`Weather::Update` 每月（`Random::Generate(MONTH_LENGTH)==0`）以 1/2 概率换风/换天气；雨天在随机格 `CreateWater(...,1)`（`Weather.cpp:71-83`）；非 `changeAll` 时每次最多改 `tileChangeRate` 个随机格（`Weather.cpp:98-131`），`changeAll` 时每 tick 改 `tileChangeRate` 行×500 列（`Weather.cpp:132-152`），低温在沿岸水格生成 `Ice` 自然物、回温时移除 `Ice`。

### H.3 农田与需求处理补充（`Source/Mechanism/Farmplot.cpp:89-185`、`Source/Entity/NPC.cpp:268-406`）

- 农田 `growth` 初始为 `-(MONTH_LENGTH/2)+Random(0,MONTH_LENGTH-1)`（`Farmplot.cpp:160`），成熟阈值 `growth > MONTH_LENGTH*2`（约 2 个月生长）且 1/4 概率推进阶段（`Farmplot.cpp:98`）；成熟时发 HIGH 优先级 `Harvest` 作业（`Farmplot.cpp:123-128`）；未成熟且有 `growth` 字段的物品则替换为下一阶段物品（`Farmplot.cpp:113-120`）。
- NPC 吃得顺序：先 `Prepared food`，再 `Food`（`MOSTDECAYED|AVOIDGARBAGE`），再考虑同类相食（`NPC.cpp:325-356`）；渴时先库存 `Drink` 物品，再 `FindWater(Position())`（`NPC.cpp:278-306`）；累时找 `BED` 建筑，否则原地睡（`NPC.cpp:380-405`）。

## I. 迁移自检清单（从本仓库学到的检查项）

1. **枚举一致性**：`Order`（`Squad.hpp:31-36`）、`Action`（`Action.hpp:6-43`）、`FactionGoal`（`Faction.hpp:39-46`）等枚举必须做“UI 入口 / 数据加载 / AI/执行分支”三端穷举测试；本仓库的 `PATROL` 仅存在于 UI 与枚举（`SquadsDialog.cpp:71`、`Squad.hpp:34`），`NPC::GetSquadJob` 无分支（`NPC.cpp:1970-2011`）。
2. **宏观数值链集成测试**：建工坊/农田 → 计数增加 → `GetProgressionLevel()` 升档 → `Camp::tier` 更新 → 菜单解锁与刷怪层级变化；本仓库在 `Statistics::workshops`（`Statistics.hpp:36`，无写入）与 `Camp::UpdateTier()`（`Camp.hpp:67`，无定义）处断链。
3. **随机源可复现**：全局 `Random` 须随存档保存或使用可序列化种子；本仓库 `Random::Init` 以时间播种（`Random.cpp:267-271`）、`Game::Init` 另调 `srand`（`Game.cpp:695`）、`Tile::ResetType` 用全局随机（`Tile.cpp:74-147`），导致 `GenerateMap(seed)` 无法完全复现。
4. **存档 schema 与预设 ID 解耦**：实体类型虽按名称存（`NPC.cpp:3501-3502`、`Item.cpp:686-690`、`Construction.cpp:1136-1137`），但建筑 `materials/products/jobList` 与 `StockManager`/`Item::categories` 仍用整数索引（`Construction.cpp:1139-1152`、`Item.cpp:692-700`、`StockManager.cpp:433-448`）。
5. **稀疏实体层**：不要在每个网格格子里放容器；本仓库 `Tile` 每格 `std::set<int> npcList/itemList`（`Tile.hpp:62-63`）。
6. **寻路并发预算**：用固定线程池与时间片预算替代“按需 `boost::thread` + 全局计数 12 + 超限同步”（`NPC.cpp:1736-1745`）。
7. **可选能力要么完整接入要么删除**：参考 `Source/Scripting` 停用状态与 `Mods.cpp:167-178`、`GCamp.cpp:78, 127` 的注释。
8. **日志与性能断言**：把 `TCODMapRenderer.cpp:60`、`Map.cpp:643-647` 这类“作者注释式性能结论”替换为可重复的基准脚本与帧时间统计。
9. **需求/紧急状态建模**：参考 `NPC::UpdateStatusEffects` 与 `HandleThirst/Hunger/Weariness` 的“内部作业+抢占”做法，但用显式优先级/效用值替代 `jobs` 双端队列与 `TaskFinished` 特例（`NPC.cpp:208-266, 1313-1329`）。
10. **文档与代码同步**：`Documentation/dev-guide.rst` 全部 TODO、`Readme.md` 与 `BUILD.using_cmake.md` 构建步骤不一致，迁移或引用前应以源码为准。
