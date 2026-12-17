# 07-keeperrl 逐文件精读台账（READING_LOG）

> 仓库：`repos/07-keeperrl`，commit `95d2be4e97db2243210a71918e36a533ad94dcd1`（2025-10-27，git 历史仅 1 个提交）。行数为 `wc -l` 实测。阅读方式：**全文**=用 `cat`/`Read` 通读整个文件；**分段**=按关键区段精读（≥50% 或覆盖全部关键函数）；**检索**=`rg`/`sed` 定点取证。
> 核心文件精读（全文+分段）合计 46 个，其中全文 26 个、分段 20 个。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `main.cpp` | 547 | 分段 | 入口/启动/命令行 | `--run_tests`、`--worldgen_test`、`--battle_level` 批量回归入口；音频与 Logo 在独立线程加载；`data_free` 与付费 `data/` 分离 | `main.cpp:130`、`main.cpp:276-281`、`main.cpp:456-486`、`main.cpp:525` |
| `main_loop.h` | 141 | 全文 | 主循环接口/存档/Mod API | `playGame(PGame, …, milliseconds stepTimeMilli=3)`；mod 列表/下载/上传接口；`useSingleThread()` 控制读档容错 | `main_loop.h:69-72`、`main_loop.h:84-136` |
| `main_loop.cpp` | 1541 | 分段 | 主循环/存档/读档/Mod/退休站点 | `Intervalometer(3ms)` + `getGameSpeed()` 换算 `step`；暂停冻结动画余数 0.99；`saveGame`=gzip+cereal；`isCompatible` 主版本窗口；退休 `.sit` 加载与下载 | `main_loop.cpp:96-98`、`main_loop.cpp:273-354`、`main_loop.cpp:921-948`、`main_loop.cpp:1284-1343` |
| `game.h` | 182 | 全文 | 全局 Game 状态 | 60+ 字段列出 `models/localTime/tick` 关系；`turnEvents` 埋点；`allianceAttackPossible` | `game.h:131-182` |
| `game.cpp` | 1004 | 分段 | 全局 tick/战斗/退休/统计/联盟 | `Game::tick` 五件事；`updateModel` 20ms 预算+死亡停表；`prepareSiteRetirement` 转 VillageControl；`considerAllianceAttack` 1/1000 协同总攻 | `game.cpp:210-212`、`game.cpp:270-322`、`game.cpp:388-441`、`game.cpp:462-485`、`game.cpp:901-923` |
| `model.h` | 160 | 全文 | 模型（站点）状态 | `levels/mainLevels/upLevels/cemetery/timeQueue/deadCreatures/stairNavigation/externalEnemies` | `model.h:131-152` |
| `model.cpp` | 443 | 全文 | 模型更新/关卡构建/退休 | `Model::update` 补 tick→makeMove；`Model::tick` 固定五阶段；`prepareForRetirement` 清空外部敌人/生物信息；`cemetery` 100×100 收尸 | `model.cpp:76-90`、`model.cpp:116-163`、`model.cpp:200-210` |
| `level.h` | 234 | 全文 | 关卡/地图容器 | `squares/furniture/territory/renderUpdates/memoryUpdates/sectors/fieldOfView/light*`；`CEREAL_CLASS_VERSION(Level,1)` | `level.h:160-234` |
| `level.cpp` | 762 | 分段（约 80%） | 关卡 tick/光照/可见性/移动/Z 层 | `Level::tick` 处理 tickingSquares/tickingFurniture/burningFurniture/野生生物/上层 ROOF；`getLight` 公式；`addLightSource` 半径衰减；`getSectors` 惰性建扇区；`updateVisibility` 增量重算+广播 | `level.cpp:175-181`、`level.cpp:237-271`、`level.cpp:498-528`、`level.cpp:583-676`、`level.cpp:712-714` |
| `square.h` | 110 | 全文 | 方格数据 | 稀疏方格的字段：Inventory/TileGas/lastViewer/viewIndex/forbiddenTribe/onFire | `square.h:93-109` |
| `square_array.h` | 45 | 全文 | 稀疏地图存储 | 未写格共享 `readOnly` 默认实例；`getNumTotalSquares()` 实际返回 `numModified` | `square_array.h:8-37` |
| `furniture_array.h` | 36 | 全文 | 家具存储 | `EnumMap<FurnitureLayer, ReadWriteArray>` + 每层施工计划 `HashMap<Vec2, Construction>` | `furniture_array.h:12-37` |
| `furniture.h` | 290 | 分段 | 家具语义/字段 | 200+ 行字段：viewObject/type/layer/fire/destroyedInfo/movementSet/tickType/usageTime/storageIds/luxury/requiredSupport 等；`Furniture::tick` | `furniture.h:185-289` |
| `furniture_layer.h` | 10 | 全文 | 层枚举 | `GROUND/FLOOR/MIDDLE/CEILING` | `furniture_layer.h:5-10` |
| `position.h` | 186 | 全文 | 位置句柄 | `{Vec2 coord; Level* level; bool valid}`；`Position` 方法即地图 API（导航、光线、建造、气体、传送门） | `position.h:177-183` |
| `position.cpp` | 1374 | 分段 | 位置/连通性/导航代价 | `updateConnectivity` 遍历所有 sector 并广播 `MovementChanged`；`getNavigationCost` 代价 1/5/拆墙/桥/∞；`updateSupport` 支撑破坏 | `position.cpp:1050-1077`、`position.cpp:1158-1170` |
| `time_queue.h` | 85 | 全文 | 时间队列结构 | `ExtendedTime{time,extraTurn}`、`Queue{players,nonPlayers,orderMap}`、`map<ExtendedTime,Queue>` | `time_queue.h:35-76` |
| `time_queue.cpp` | 239 | 全文 | 时间队列算法 | `getNextCreature(maxTime)` 玩家优先；`makeExtraMove` 半回合；`compareOrder`；`contains` 线性 | `time_queue.cpp:117-128`、`time_queue.cpp:153-176`、`time_queue.cpp:195-232` |
| `game_time.h` / `game_time.cpp` | 96 / 213 | 全文 | 时间类型 | `GameTime<Tag>` 模板 + `_visible/_local/_global` 字面量；`pauseAnimationRemainder=0.99` | `game_time.h:41-83`、`game_time.cpp:120-150` |
| `clock.h` / `clock.cpp` | 48 / 87 | 全文 | 真实时钟/节拍器 | `Intervalometer::getCount` 固定频率不漏 tick；`Clock` 可暂停 | `clock.cpp:25-81` |
| `shortest_path.h` | 119 | 全文 | 寻路接口 | `ShortestPath` 模板构造、`LevelShortestPath`、`Dijkstra`、`BfSearch` | `shortest_path.h:22-119` |
| `shortest_path.cpp` | 430 | 全文 | A*/反向搜索/代价 | 前向 A* + 误差启发式 + 传送门项；反向 `revShortestLimit=15`、`margin=15`；静态 `DistanceTable`/`navigationCostCache` | `shortest_path.cpp:31-57`、`shortest_path.cpp:110-187`、`shortest_path.cpp:256-301`、`shortest_path.cpp:350-399` |
| `field_of_view.h` / `.cpp` | 62 / 164 | 全文 | 可见性算法 | 四象限递归 `calculate`；`array<bitset<61>,61>` 可见位图；`squareChanged` 失效受影响缓存；`sightRange=30` | `field_of_view.h:33`、`field_of_view.cpp:58-142` |
| `vision.h` / `vision.cpp` | 36 / 31 | 全文 | 黑暗视觉 | `canSeeAt(light, dist)`：夜视/光照≥0.8/距离≤5；`VisionId` 随 DEBUFF 切换 | `vision.cpp:12-27` |
| `sectors.h` / `sectors.cpp` | 56 / 215 | 全文 | 连通分量 | 并查集式 `add/join`、`remove` 的 BFS+DisjointSets 分裂检测；`extraConnections`（传送门）；`SectorId=short` | `sectors.cpp:38-135`、`sectors.cpp:198-209` |
| `tile_gas.h` / `.cpp` | 50 / 89 | 全文 | 气体模拟 | 八邻域随机顺序扩散、正交/对角差异、`decrease` 衰减、阈值 0.2 触发可见性/连通性刷新 | `tile_gas.cpp:26-86` |
| `creature.h` | 483 | 全文 | 生物模型/接口 | 属性、装备、buff、companion、controllerStack、visibleEnemies 缓存、lastCombatIntent；`CEREAL_CLASS_VERSION(Creature,2)` | `creature.h:360-482` |
| `creature.cpp` | 3061 | 分段 | 生物行为/战斗/成长/死亡 | `makeMove` shared_ptr 保活控制器；`tick` 顺序；`takeDamage` 防御链+`getDamage` 分段；`getFlankedMod` 1.07^min；击杀经验公式；`dieWithAttacker` 事件广播；`spendTime` 速度修正 | `creature.cpp:390-430`、`creature.cpp:588-608`、`creature.cpp:1167-1278`、`creature.cpp:1389-1438`、`creature.cpp:1708-1815`、`creature.cpp:2033-2090` |
| `creature_attributes.h` | 184 | 全文 | 属性模板 | `CATTR(...)` 函数式构造宏；attr/expLevel/permanentEffects/lastingEffects/body/minionActivities/inventory | `creature_attributes.h:55-184` |
| `creature_status.h` | 24 | 全文 | 展示状态枚举 | PRISONER/CIVILIAN/LEADER/FIGHTER | `creature_status.h:4-9` |
| `lasting_effect.h` | 160 | 分段 | 内置效果枚举 | 60 个 `LastingEffect` 与静态钩子 `getAttrBonus/modifyCreatureDefense/tick/doesntMove…` | `lasting_effect.h:5-117` |
| `buff_info.h` | 60 | 全文 | 数据驱动 Buff | `startEffect/tickEffect/endEffect`、`consideredBad`、`stacks`、`defenseMultiplier`、`specialAttr`、`hiddenPredicate` | `buff_info.h:28-55` |
| `effect.h` / `effect_type.h` | 63 / 562 | 分段 | 效果 DSL | `Effect` 包装 `HeapAllocated<EffectType>`；80+ 变体列表 `EFFECT_TYPES_LIST`；`apply/applyToCreature/shouldAIApply/scale` | `effect.h:34-63`、`effect_type.h:435-543` |
| `creature_predicate.h` | 241 | 分段 | 条件 DSL | `Enemy/Humanoid/Name/Not/And/Or/Distance/BodyMaterial/HatedBy/Kills/Health` 等变体 | `creature_predicate.h:24-120` |
| `controller.h` | 77 | 全文 | 控制器接口 | `Controller{makeMove/sleeping/onKilled/onItemsGiven/grantWish/setDragTask}`；`ControllerFactory` | `controller.h:26-77` |
| `monster_ai.h` | 70 | 全文 | AI 接口/工厂 | `MonsterAIType` 四类；`MonsterAIFactory` 的 monster/collective/singleTask/wildlife/warlord 等工厂 | `monster_ai.h:25-70` |
| `monster_ai.cpp` | 1390 | 分段 | 效用行为栈 | `MonsterAI::makeMove` 评分+剪枝；`ByCollective` 首命链与任务拉取；`Fighter/EffectsAI/Wildlife/WarlordBehaviour`；工厂权重表 | `monster_ai.cpp:122-160`、`monster_ai.cpp:811-1108`、`monster_ai.cpp:1111-1150`、`monster_ai.cpp:1224-1262`、`monster_ai.cpp:1275-1390` |
| `task.h` | 138 | 全文 | 任务接口 | 30+ 任务工厂（construction/destruction/applySquare/archeryRange/pickUp/chain/withTeam/allianceAttack/duelTask/…） | `task.h:44-132` |
| `task.cpp` | 2118 | 分段 | 任务实现 | `Construction/Destruction/ApplySquare/Explore/StealFrom/CampAndSpawn/AllianceTask/DuelTask/WithTeam`；`AllianceTask` 等待盟军进入目标区；`AttackCreatures` 可见性检查被禁用 | `task.cpp:113-252`、`task.cpp:748-835`、`task.cpp:916-963`、`task.cpp:1899-1953` |
| `task_map.h` / `task_map.cpp` | 81 / 334 | 全文（cpp 约 70%） | 任务池索引 | 8 个索引同步；`getClosestTask` 抢占/冷却/可达；`tick` 维护 `cantPerformByAnyone`；序列化时临时合并该分组 | `task_map.h:60-69`、`task_map.cpp:16-62`、`task_map.cpp:64-123`、`task_map.cpp:131-168` |
| `minion_activity.h` / `.cpp` | 67 / 约 400 | 分段 | 活动枚举/生成 | 34 种活动；`MinionActivities::generate` 按 `MinionActivityInfo::Type` 分支生成任务；`getAllPositions` 找家具 | `minion_activity.h:8-42`、`minion_activity.cpp:196-315` |
| `collective.h` | 351 | 全文 | 阵营数据模型 | 成员/任务/建造/生产/科技/移民/队伍/监狱/士气/附魔等 60+ 方法；`lockedEquipmentGroups`、`stunnedMinions`、`CurrentActivity` | `collective.h:55-350` |
| `collective.cpp` | 1861 | 分段 | 阵营 tick/事件/建造/危险 | `tick` 维护节奏（每 5/40 tick）；`updateConstructions` 生成施工任务并扣资源；`delayDangerousTasks` 半径 10 BFS；`onEvent` 处理 8 种事件；`considerRebellion`；`makeConqueredRetired`；`setMinionActivity` | `collective.cpp:327-337`、`collective.cpp:413-480`、`collective.cpp:515-660`、`collective.cpp:763-860`、`collective.cpp:1328-1372` |
| `collective_config.h` | 133 | 全文 | 阵营配置 | `keeper()`/`noImmigrants()`；`ConquerCondition`；`MinionActivityInfo` 类型；`GuardianInfo` | `collective_config.h:34-133` |
| `village_behaviour.h` / `.cpp` | 44 / 256 | 全文 | 村庄攻击策略 | `getTriggerValue` 概率表与分段函数 `powerClosenessFun/victimsFun/populationFun/goldFun`、`finishOff`、`numConquered`；`getAttackTask` | `village_behaviour.h:10-36`、`village_behaviour.cpp:73-154`、`village_behaviour.cpp:169-256` |
| `village_control.h` / `.cpp` | 75 / 464 | 分段 | 村庄控制 | `update` 抽帧 0.1、组队 `getAttackers`；`launchAttack` 跨模型突袭/赎金/队伍；`considerVillainAmbush` 环形伏击；`launchAllianceAttack`；`return` 疏漏 | `village_control.cpp:116-184`、`village_control.cpp:185-310`、`village_control.cpp:380-462` |
| `external_enemies.h` / `.cpp` | 52 / 153 | 全文 | 无尽波次 | 500 波生成（首攻 1800、间隔 1200±450、战后 15000）；波次任务 `KillLeader/KillMembers/StealResource/CampAndSpawn` | `external_enemies.h:12-52`、`external_enemies.cpp:25-129` |
| `attack_trigger.h` | 72 | 全文 | 触发器变体 | 13 种触发器的 `gen_variant`；`RoomTrigger{type, probPerSquare}` | `attack_trigger.h:9-72` |
| `conquer_condition.h` / `villain_type.h` | 12 / 13 | 全文 | 征服/反派枚举 | 4 种征服条件；7 种 VillainType | `conquer_condition.h:4-9`、`villain_type.h:4-12` |
| `game_event.h` / `event_generator.*` / `event_listener.h` | 183 / 80 / 47 | 全文 | 事件系统 | 24 种事件变体；同步分发弱监听者；`EventListener<T>` 自动订阅 | `game_event.h:143-170`、`event_generator.cpp:5-17`、`event_listener.h:8-42` |
| `campaign.h` | 107 | 全文 | 战役/大地图 | `SiteInfo{viewId, biome, dweller(variant<VillainInfo,RetiredInfo,KeeperInfo>), blocked, inhabitants}`；`influencePos` | `campaign.h:22-106` |
| `campaign_builder.h` / `.cpp` | 49 / 417 | 全文（cpp 约 95%） | 世界地图生成 | `getTerrain` 用随机布局定地形；`placeVillains` 分层距离；`prepareCampaign` 交互循环/重掷/位置选择；`getPet`… | `campaign_builder.h:17-49`、`campaign_builder.cpp:68-91`、`campaign_builder.cpp:201-249`、`campaign_builder.cpp:292-412` |
| `level_maker.h` / `.cpp` | 58 / 3331 | 分段 | 关卡生成算法 | 40+ 内部 `LevelMaker`（RoomMaker/Connector/River/MountainRiver/Blob/Lake/Buildings/Mountains/Roads/DestroyRandomly/Sokoban/Battle…）；`topLevel` 管线顺序；`generateResources`；`makeRandomLayout`；`getFullZLevel`；`upLevel` | `level_maker.h:32-58`、`level_maker.cpp:287-365`、`level_maker.cpp:366-448`、`level_maker.cpp:1433-1545`、`level_maker.cpp:2473-2506`、`level_maker.cpp:2868-2986`、`level_maker.cpp:3061-3083`、`level_maker.cpp:3263-3331` |
| `layout_generator.h` / `.cpp` | 213 / 403 | 全文（cpp 约 70%） | 随机布局 DSL | 19 种组合子；`Place` 占用位图 10 万次尝试；`NoiseMap` 分位数派发；`Connect` 用 `ShortestPath`；`Repeat/FloodFill/Choose/Split/Margins` | `layout_generator.h:111-150`、`layout_generator.cpp:56-130`、`layout_generator.cpp:202-277`、`layout_generator.cpp:355-403` |
| `content_factory.h` / `.cpp` | 122 / 512 | 全文（cpp 约 80%） | 数据加载/校验/合并 | 约 40 个注册表字段；`readData` 39 类顺序读取与交叉校验；`readMapLayouts` PNG 像素映射；`merge` 合并工厂 | `content_factory.h:47-118`、`content_factory.cpp:62-95`、`content_factory.cpp:228-266`、`content_factory.cpp:329-492` |
| `game_config.h` / `.cpp` | 68 / 86 | 全文 | 配置分层 | 39 个 `GameConfigId → 文件名`；`readObject` 收集多目录同名文件 | `game_config.h:51-66`、`game_config.cpp:6-84` |
| `pretty_archive.h` / `.cpp` | 541 / 567 | 分段 | 文本 DSL 解析器 | 去注释/拆 token/位置追踪；`Def…End` 宏；`inherit/append` 与字段必填校验；`PrettyException` 带行列 | `pretty_archive.h:55-110`、`pretty_archive.cpp:130-259`、`pretty_archive.cpp:378-436` |
| `pretty_printing.cpp` | 120 | 全文 | 文本解析入口 | `parseObject<T>` 捕获 `PrettyException` 返回错误字符串；显式实例化各类型 | `pretty_printing.cpp:67-80` |
| `serialization.h` | 195 | 全文 | 序列化宏 | `SERIALIZE_ALL/SERIALIZE_DEF/SERIALIZE_TMPL/SUBCLASS/NAMED/OPTION/SKIP`；`StreamCombiner<ogzstream, OutputArchive>` | `serialization.h:41-155` |
| `parse_game.h` | 60 | 分段 | 存档流 | `CompressedOutput=StreamCombiner<ogzstream, OutputArchive>`；`getNameAndVersionUsing` | `parse_game.h:10-45` |
| `renderer.h` / `.cpp` | 189 / 1037 | 分段 | 渲染器 | `nominalSize=24`；`deferredSprites` 按纹理 flush；`renderDeferredSprites` 客户端顶点数组；FPS 限制 `SDL_Delay`；OpenGL 2.1 上下文；`lodepng` 仅截图 | `renderer.h:28-44`、`renderer.cpp:32-93`、`renderer.cpp:691-726`、`renderer.cpp:837-855` |
| `map_gui.h` / `.cpp` | 238 / 1598 | 分段 | 地图渲染/缓存 | `objects: Table<optional<ViewIndex>>`、`lastSquareUpdate`、`connectionMap`；`updateObjects` 脏格+1 秒刷新；`renderHighObjects` 按层/行；`drawObjectAbs` 叠加血条/裂纹/动作 | `map_gui.h:118-140`、`map_gui.cpp:1134-1198`、`map_gui.cpp:1432-1560` |
| `window_view.cpp` | 1183 | 分段 | 窗口/输入/时间 | `SyncQueue<UserInput> inputQueue`；`getGameSpeed` 四档；`refreshView→refreshScreen→drawMap`；`getTimeMilli`（可暂停）与 `getTimeMilliAbsolute` | `window_view.cpp:98`、`window_view.cpp:575-622`、`window_view.cpp:920-938`、`window_view.cpp:1168-1175` |
| `player_control.h` / `.cpp` | 312 / 4033 | 分段 | 玩家控制/UI/输入 | `processInput` 分发 100+ `UserInputId`；`minionDragAndDrop` 把拖动映射为活动/任务；`getViewIndex` 合成记忆+高亮；`tick` 消息新鲜度/警告/袭击提示；`refreshGameInfo` 填充 HUD | `player_control.cpp:399-440`、`player_control.cpp:2606-2650`、`player_control.cpp:2667-…`、`player_control.cpp:3849-3885` |
| `task.h`+`task.cpp` 已列；`scripted_ui.h` | 100 | 分段 | 数据驱动 UI | `ScriptedUIInterface{render/getSize/onClick/onScroll/onKeypressed}`；`REGISTER_SCRIPTED_UI` 注册子类 | `scripted_ui.h:27-70` |
| `craft`/`workshops.cpp` | 约 150 | 全文 | 生产队列 | `Type::{options,queued,debt}`；`addWork` 工时/`prodMult=0.15`/runes 升级；`updateState` 延后付款 | `workshops.cpp:22-133` |
| `immigration.h` / `.cpp` | 105 / 685 | 分段 | 移民系统 | `Available` 候选、吸引力占用、`candidateTimeout`、`autoState`、`update` | `immigration.h:22-95`、`immigration.cpp:487-590`、`immigration.cpp:652-685` |
| `furniture_layer.h` / `equipment.h` / `equipment_slot.h` / `item_type.h` | 10 / 56 / 18 / 40 | 全文 | 装备/物品模型 | 装备槽 11 个；`Equipment{Inventory, EnumMap<Slot, vector<Item*>>, equipped}`；`ItemType` 持 `ItemTypeVariant` | `equipment_slot.h:5-17`、`equipment.h:45-56`、`item_type.h:15-45` |
| `main.cpp`、`options.cpp` | 547 / 约 400 | 分段 | 选项默认值 | `AUTOSAVE2=1500`、`SINGLE_THREAD=0`、`MAIN_VILLAINS=12`、`ENDLESS_ENEMIES=2`、`ENEMY_AGGRESSION=1` 等 | `options.cpp:24-66` |
| `test.cpp` | 1384 | 分段 | 测试 | `testAll()` 手写清单约 80 个测试；`testTimeQueue` 整段被注释（腐化）；`#else testAll(){}` 发布裁剪 | `test.cpp:59-82`、`test.cpp:1298-1378` |
| `check_serial.sh` / `gen_version.sh` | 40 / 12 | 全文 | 构建期门禁 | `SERIAL` 与 `ar/SERIALIZE_ALL` 字段集合 diff；`HASH` 同理；版本注入 | `check_serial.sh:1-32`、`gen_version.sh:1-12` |
| `util.h` | 1919 | 分段 | 基础容器/随机/数学 | `RandomGen`（mt19937）+`extern Random` 单例；`Table<T>` 列主序（x 为主序）一维数组；`DirtyTable` 版本号；`SyncQueue`/`AsyncLoop`；`Rectangle/Vec2` | `util.h:702-888`、`util.h:896-1050`、`util.h:1709-1777` |
| `owner_pointer.h` / `unique_entity.h` / `entity_set.h` | 332 / 55 / 65 | 分段 | 所有权与 ID | `OwnerPointer` 包 `shared_ptr`、`WeakPointer`、`UniqueEntity::Id{key,hash}`、`EntitySet` 哈希集合 | `owner_pointer.h:9-100`、`unique_entity.h:24-54`、`entity_set.h:21-58` |
| `data_free/game_config/*.txt` | 37115（41 文件中的文本） | 分段 | 数据内容 | 268 生物、284 家具、153 物品、117 法术、76 Buff、42 科技、128 敌人；`creatures.txt` 用 `Def`/`inherit`；`random_layouts.txt` 1–60 行、`buffs.txt`、`spells.txt`、`zlevels.txt`、`resources.txt`、`biomes.txt`、`campaign_info.txt` | `data_free/game_config/creatures.txt:1-120`、`buffs.txt:1-30`、`spells.txt:1-30`、`random_layouts.txt:1-60` |
| `data_free/ui/exit_menu.txt` | 38 | 全文 | UI 脚本示例 | 图标按钮宏 `Def IconButton(Id, Text)`、焦点键、窗口布局 | `data_free/ui/exit_menu.txt:1-38` |

## 未读文件与原因

- **`effect.cpp`（2999 行）**：只读 `effect.h`/`effect_type.h` 与少量 `apply` 片段，未逐条精读 80+ 效果的实现（每个效果语义独立，量太大；对架构结论无影响）。
- **`fx_*` 系列（`fx_factory.cpp` 1914、`fx_manager.cpp` 347、`fx_renderer.cpp` 531、`fx_draw_buffers.*` 等）与 `framebuffer.*`**：只读头文件与结构注释；粒子系统细节未核验。
- **`gui_builder.cpp`（5392）、`gui_elem.cpp`（3393）、`scripted_ui.cpp`（1397）**：仅抽样与 `rg`；UI 控件库庞大，与核心模拟关系弱。
- **`unzip.cpp`、`theoraplay.cpp`、`fontstash.cpp`、`stb_truetype.h`、`extern/*`**：内嵌第三方库，未审。
- **`steam_*.cpp`、`file_sharing.cpp`、`server/*.php`**：只读头文件与关键调用点，未做网络协议/鉴权层精读。
- **`position.cpp`（1374）**：读了连通性/导航代价/建造与光线相关片段，未逐行读完；其余方法与 `Level`/`Square` 代理调用同构。
- **`body.cpp`（1083）、`item.cpp`/`item_type.cpp`/`item_factory.cpp`、`creature_factory.cpp`、`creature_predicate.cpp`、`furniture.cpp`**：按符号与关键函数分段，未全文通读。
- **`data_free/game_config` 其余文本（`names.txt` 14191 行、`enemies.txt` 2959 行等）**：只抽样，未逐行；统计数来自 `grep -c '^"'`。
- **`data/`（付费美术/音效/额外布局）**：不在仓库中，无法审阅。
