# 07-keeperrl 精华提炼卡（ESSENCE）

> 每条包含：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。锚点均在 `repos/07-keeperrl`。

---

### 精华 1：按“下次行动时间”分桶的时间队列（`TimeQueue`）

- **机制**：`map<ExtendedTime, Queue>` 分桶，`ExtendedTime{LocalTime time; bool extraTurn}`；桶内分玩家/非玩家两个 `deque`，`orderMap` 保序；`getNextCreature(maxTime)` 只消费 ≤ maxTime 的最早桶，玩家桶优先（`time_queue.h:35-76`、`time_queue.cpp:195-216`）。`makeExtraMove` 用 `extraTurn=true` 的半回合（`getDouble()+0.5`）表达加速，第二次才推进 `1_visible`（`time_queue.cpp:117-128`、`time_queue.cpp:222-232`）。
- **设计洞察**：把“速度”从生物字段变成时间戳差值，回合制与实时制共享同一队列：回合制时 `step` 恒为 1 且只有玩家有行动权（`Game::isTurnBased` = `!players.empty()`，`game.cpp:210-212`），实时制时由帧时间累积出 step。整数 `LocalTime/GlobalTime` 标签类型让时间值不可混用，且序列化无浮点误差。
- **可迁移模式**：事件驱动调度器 `priority_map<TimeKey, Bucket>` + `EntityMap<Entity, TimeKey>` 反查；`extraTurn` 位避免浮点速度。伪代码：`next = bucket.begin(); if !extraTurn && nextSameTimeHasPlayer: return player.front()`。
- **边界与代价**：`contains()/removeCreature()` 线性扫描（`time_queue.cpp:165-185`）；每 tick 每生物 `erase+push`；`TimeQueue::Queue` 用 `nullptr` 占位 + `clearNull()` 懒清理。单图几百至上千生物可用，上万需换堆/索引堆。
- **对自研落点**：WorldBox-like 的单位移动/攻击间隔/成长计时可直接复刻：所有“每 N tick 执行”改为“下次执行时刻”，世界实体（王国、军队、气候）另建一条大粒度时间轮。

### 精华 2：双层 tick 与“模型局部时钟”（`Model::tick` / `Game::tick`）

- **机制**：`Game::tick(GlobalTime)` 管太阳、全体 `Collective::update()`、联盟总攻与埋点（`game.cpp:462-485`）；`Model::tick(LocalTime)` 固定顺序：`creatures.tick()` → `levels.tick()` → `collectives.tick()` → 重建 `Level::territory` 表 → `externalEnemies.update()` → 清 `stairNavigation`（`model.cpp:143-163`）。`Model::update` 在生物行动前补齐所有错过的整数 tick（`model.cpp:124-127`）。
- **设计洞察**：所有“慢系统”挤在整 tick 边界而非每个生物行动之间，保证本 tick 内世界状态一致；模型各有时钟，`Game::update` 只推进当前模型，其余站点通过 `Game::initializeModels` 的 `initialModelUpdate = 2_visible` 偏移错开，避免同步尖峰（`game.cpp:351-375`）。领地表每 tick 整表清空重建，用 O(格数) 换取无增量 bug。
- **可迁移模式**：`World.tick()` 里用阶段函数数组 `[update_time, update_territory, update_ai, update_events]`，大世界分片/分模型各自时钟；派生索引能整表重建就整表重建。
- **边界与代价**：`Model::tick` 每 tick 遍历 `timeQueue->getAllCreatures()` 与所有 level 的 `territory` 全表；领地重建是 `levels × bounds` 量级（`model.cpp:149-158`），大地图多站点时是固定成本。
- **对自研落点**：把“每 tick 全量重建便宜索引（领地/光照/可达性聚合）”作为默认策略，只有 profiling 证明是热点时才做增量。

### 精华 3：效用行为栈 + 权重降序支配剪枝

- **机制**：`MonsterAI::makeMove()` 对每个 `Behaviour` 取 `getMove()`，`value = clamp(0,1) * weights[i]`；若当前 `moves.back().value > weights[i+1]` 则跳过剩余行为；同时按 `itemValue * weight` 追加拾取候选；最后取 argmax 执行（`monster_ai.cpp:1224-1262`）。角色模板由工厂拼装权重，如 `monster()` = {AvoidFire:10, EffectsAI:5, Fighter:3, GoldLust:1, MoveRandomly:1}（`monster_ai.cpp:1275-1289`）。
- **设计洞察**：权重同时是“打得过的阈值”和“上限”：高分行为天然否决低权重行为，不需要额外 if 优先级链，也保证行为之间无状态耦合——每回合重新决策。对 Roguelike 来说，这比行为树少一个数量级的配置。
- **可迁移模式**：`Behaviour { MoveInfo getMove(); double itemValue(Item*); }`；`MoveInfo{ double value; CreatureAction action; }`；工厂返回 `Behaviour[] + weight[]`（必须降序）。给每个行为提供“分数”，而不是“优先执行”。
- **边界与代价**：剪枝依赖权重严格降序（代码 `CHECK(weights[i] >= weights[i+1])`）；`CHECK(winner.getValue() > 0)` 表示必须至少有一个行为给出正分，否则崩溃；多个同分行为靠列表顺序；行为内部仍需自己写可见性/寻路缓存（`Fighter` 696 行）。
- **对自研落点**：WorldBox-like 的动物/怪物/NPC 可用“每 tick 重新评分的 3–6 个行为”，人类王国单位再叠加“任务拉取”层（见精华 4）。

### 精华 4：仆从的“首命链 + 惰性任务拉取”（`ByCollective` + `TaskMap`）

- **机制**：`ByCollective::getMove()` 用 `getFirstGoodMove` 固定顺序尝试：`equipOwnedItems → getFighterMove → steedOrRider → followTeamLeader → priorityTask → goToAlarm → normalTask → newEquipmentTask → newStandardTask`（`monster_ai.cpp:1081-1096`）。`priorityTask()` 先抢 priority 任务，否则遍历全部 `MinionActivity`，用 `TaskMap::getClosestTask` 选最近/可执行/可转移任务（他人任务在距离 ≤6 且更近时可抢）；`getClosestTask` 还跳过 `delayedTasks` 冷却中的任务（`monster_ai.cpp:817-835`、`task_map.cpp:64-123`）。`Task` 是返回 `MoveInfo` 的组合对象（`chain/withTeam/allianceAttack/duelTask/alwaysDone/doneWhen`），由 `MinionActivities::generate()` 按活动类型现场生成（`task.cpp:166-2028`、`minion_activity.cpp:261-…`）。
- **设计洞察**：任务不是预先全量生成再分配，而是“有生物想要活动时才生成一个候选”；活动由 `FurnitureType → MinionActivity` 映射驱动（`minion_activity.cpp:196-220`），新增家具即新增活动。`TaskMap` 用多索引（生物↔任务、位置→任务、活动→任务、优先级 IndexedVector）支撑 O(1) 查任务与近邻扫描。
- **可迁移模式**：`Activity` 枚举 + `Furniture → Activity` 表 + `generate(collective, creature, activity)` 惰性工厂；任务对象实现 `getMove(actor)`、`canPerform(actor, movement)`、`isDone()`；每 tick `TaskMap::tick()` 清理 done 与不可达任务。
- **边界与代价**：`getClosestTask` 线性扫任务表并逐个做可达性检查；`TaskMap` 索引多，`freeTask/removeTask` 用 `CHECK` 防失配；`ByCollective::getMove` 每回合都先调 `considerHealingActivity()`（每 5 回合抽样，可能打断当前活动，注释警告会取消睡眠任务，`monster_ai.cpp:1043-1066`）。
- **对自研落点**：WorldBox-like 世界实体可借鉴“每个需要工作的单位挂一个活动 + 任务池”，不要做全局集中式调度；把“活动切换要释放任务/归还资源”做成统一函数（对应 `Collective::setMinionActivity`，`collective.cpp:327-337`）。

### 精华 5：稀疏 Table + 版本号脏表 + 按 MovementType 惰性扇区

- **机制**：`SquareArray` 未写格共享 `readOnly` 默认格（`square_array.h:8-37`）；`DirtyTable<T>` 用 `counter` 实现 O(1) 清空（`util.h:1023-1050`）；`Level::sectors` 按 `MovementType` 惰性生成，`Sectors` 以 `Table<SectorId>` + `vector<PosSet>` 做并查集式 add/join 与 BFS 分裂检测（`level.cpp:661-676`、`sectors.cpp:38-135,198-209`）；格子变化时 `Position::updateConnectivity()` 对所有已有 sector 做增量更新（`position.cpp:1062-1077`）。
- **设计洞察**：把“谁和谁连通”变成按移动能力划分的派生索引，寻路前 O(1) 剪枝；`Sector` 也是“房间/区域”事实来源（`Zones::getQuartersPositions` 复用 `Sectors`，`zones.h:45-48`）。
- **可迁移模式**：`SparseGrid<T>` + `DirtyTable<T>` + `ConnectivityIndex<MovementProfile>`；单位穿过门/拆墙/架桥时只需更新受影响格并重判扇区。
- **边界与代价**：`Sectors::SectorId = short`；`remove()` 可能扫整个连通分量；全局静态 `bfsTable`/`distanceTable` 不可重入；每次拆墙要遍历全部 `MovementType`。
- **对自研落点**：WorldBox 地形/建筑/道路/船桥同样有“多种通行剖面”（陆军/海军/飞行/两栖），这套惰性扇区可省掉大量寻路失败尝试；注意预留 32 位 SectorId 与并发隔离。

### 精华 6：误差启发式寻路 + 反向受限搜索

- **机制**：`ShortestPath::init` 是从目标出发的 A*（`shortest_path.cpp:110-157`）；`LevelShortestPath::makeShortestPath` 的 `lengthFun = 2 * min(from.dist8(to) + 0.01*distD, distToPortal(from)+distToPortal(to))`，注释直言 “Use a suboptimal, but faster pathfinding.”（`shortest_path.cpp:283-290`）；`mult != 0` 时先精确搜 `revShortestLimit = 15` 再反向搜，包围盒为起终点外扩 `margin = 15`（`shortest_path.cpp:31,72,159-187,295-300`）；入口代价 `getNavigationCost`：空地 1、有生物 5、可拆墙 `1+strength/10`、架桥 10、不可达 ∞（`position.cpp:1158-1170`）。
- **设计洞察**：寻路代价直接编码“打墙/架桥/绕人”的玩法权衡；寻路失败不用异常而是 ∞ 剪枝；`getSectors` 判不可达，因此 A* 实际只在可达扇区展开。
- **可迁移模式**：带“环境改造代价”的加权 A*；对远距离目标先用“粗启发式 + 传送/道路节点”估下界；缓存用版本号表 O(1) 复位。
- **边界与代价**：路径非最优；`ShortestPath` 不可重入；`Creature` 的 `shortestPath` 缓存只按目标重算，目标移动频繁时会退化；每回合完整重算而非增量重寻。
- **对自研落点**：大地图宏观迁徙用粗网格/节点图 + 局部 A*；微观单位用 A* + 改造代价；把“路径缓存以目标 + 地形版本号失效”做成硬规则。

### 精华 7：文本 DSL + 同构二进制的双序列化内容管线

- **机制**：同一 `serialize(Archive&, unsigned)` 模板既服务 cereal 二进制存档又服务 `PrettyInputArchive` 文本配置（`serialization.h:41-44`、`pretty_printing.cpp:67-77`）；`pretty_archive.cpp` 做去注释/拆 token/记录行列、`Def…End` 宏展开（`:130-226`）、`inherit` + `append`（`:366-430`）；`KeyVerifier` 校验引用键；`GameConfig` 按 `GameConfigId` 映射 39 个 `.txt` 并跨 mod 目录叠加（`game_config.h:51-66`、`game_config.cpp:6-84`）。
- **设计洞察**：内容与存档共用结构体定义，省掉两套 schema 的漂移；文本层只配置、不执行逻辑（无脚本注入面），错误带 `file:line:column`；`Def` 宏与 `inherit` 让 5600 行 `creatures.txt` 保持可维护。
- **可迁移模式**：`struct X { T f; SERIALIZE_ALL(f) }` + 文本 archive；`Read(paths[])` 顺序叠加后解析；`KeyVerifier<T>` 延迟校验；构建/加载时校验（zlevels 覆盖 0..999 层、资源分布存在、科技/keeper 引用有效，`content_factory.cpp:298-327`）。
- **边界与代价**：宏展开在 vector 上 O(n²)（`pretty_archive.cpp:127-131,178-226`）；无热重载；无 schema 版本号，只能靠字段可选性兼容旧 mod；`GameConfigId` 与文件名手工 switch。
- **对自研落点**：Mod 系统就用“同名文本文件按目录顺序覆盖 + 同结构体解析 + 键校验 + 加载后交叉引用检查”；不要一开始就上 Lua 脚本。

### 精华 8：效果（Effect）与条件（Predicate）的数据驱动变体 DSL

- **机制**：`Effect` 是 `HeapAllocated<EffectType>`，`EffectType` 是 80+ 变体的 `gen_variant`（`effect_type.h:435-543`），可组合 `Chain/ChooseRandom/Area/Filter/Chance/Lasting/Permanent/Summon/IncreaseAttr/AddMinionTrait/SetMinionActivity/UI` 等；`buffs.txt` 用 `startEffect/tickEffect/endEffect` 写逻辑（`buff_info.h:28-55`、`data_free/game_config/buffs.txt:1-12`），`spells.txt`/`furniture.txt`/`creatures.txt` 复用同一 Effect；`CreaturePredicate` 变体（`Not/And/Or/Distance/BodyMaterial/LastingEffect/Name/Flag/Kills` 等，`creature_predicate.h:24-120`）用于过滤目标。
- **设计洞察**：一套可序列化的“函数组合树”覆盖法术、Buff、陷阱、装备触发、气体效果与 UI 弹窗——新内容不改 C++。`Effect::apply(Position)` 与 `applyToCreature` 两种入口让地面/生物共用。
- **可迁移模式**：`variant<Atom, Chain, Filter, Area, Chance, …>` + `serialize(PrettyInputArchive&)`；所有“规则”存为数据，执行器解释；Predicate 与 Effect 共享位置/生物上下文。
- **边界与代价**：单文件 `effect.cpp` 达 2999 行；变体索引 `X(Name, idx)` 手工编号（`effect_type.h:435-543`）需保证单调；错误在运行期才暴露（除了解析期类型/键检查）；复杂组合可读性差。
- **对自研落点**：WorldBox-like 的“神力/事件/祝福/诅咒/生物特性”正适合 Effect+Predicate 树；给每个 Effect 定义 `isOffensive/scale/getColor/getPrice` 等元数据，便于 AI 评分与 UI。

### 精华 9：退休地牢——把“玩家作品的冻结状态”变成他人世界里的 AI 站点

- **机制**：`Game::prepareSiteRetirement()` 把玩家 `Collective` 的 `VillainType` 改 `RETIRED`，换 `VillageControl` + 硬编码 `VillageBehaviour`（THRONE 房间触发 0.0003、SelfVictims、StolenItems、KillLeader、赎金 0.8 且 500–700 金），清 `playerControl`，跨模型转移生物，ID 加随机偏移；`saveMainModel()` 把 `shared_ptr<Model> + ContentFactory*` 压缩成 `.sit`；上传到服务器/Steam Workshop；新战役 `prepareCampaignModels()` 反序列化成站点 `PModel`（`game.cpp:270-322`、`main_loop.cpp:160-189,1284-1343`）。
- **设计洞察**：零服务器算力的异步 UGC：服务器只存文件；保留玩家建造/仆从/领地，让“遗迹”成为真实可攻打对象。`events`/宇宙观上它把单机存档变成了可分发内容。
- **可迁移模式**：`Serialize(subset of world state + content schema)` → 文件 → 另一局作为 `Dweller` 挂到宏观地图；加载前校验版本并支持舍弃。对“世界模拟”项目可推广到“存档片段/文明快照交换”。
- **边界与代价**：兼容窗口按 `saveVersion/100` 硬切，Alpha 更新常失效；`TribeId::switchForSerialization` 全局切换是 hack；退休行为硬编码在 C++；加载要求同主版本且 `≥8101`。
- **对自研落点**：若要“玩家世界互访”，采用“冻结对象图 + 内容版本”比实时托管便宜得多；但应从第一天就给快照格式加显式迁移函数与版本表。

### 精华 10：敌对村庄的触发器概率生态（无全局 AI 导演）

- **机制**：`VillageBehaviour::getTriggerValue` 对 13 种 `AttackTrigger` 各给概率上界（Power 1/10000、SelfVictims 1/500、EnemyPopulation 1/500、Resource 1/1000、StolenItems 1/300、MiningInProximity 1/20、FinishOff 1/1000、Proximity 1/5000、Timer 1/3000、NumConquered 1/3000、AggravatingMinions 1/5000、RoomTrigger=probPerSquare×已建数），总概率取最大值；`powerClosenessFun/victimsFun/populationFun/goldFun` 做分段响应（`village_behaviour.cpp:73-241`）。`VillageControl::update()` 以 `updateFreq=0.1` 抽帧、按 `prob/updateFreq` 判定，`getAttackers()` 约束 `minTeamSize` 与不动用低于 `minPopulation` 的留守人口（`village_control.cpp:380-462`）；`Game::considerAllianceAttack()` 以 1/1000 概率让多个已触发 MAIN 反派联合总攻（`game.cpp:901-923`）。
- **设计洞察**：每个村庄只看自己触发器与“敌我 dangerLevel”（战士 `getDifficultyPoints` 之和 + 150× `IMPALED_HEAD` 数，`collective.cpp` `getDangerLevel`），没有中央调度器，形成涌现式压力曲线；`EnemyAggressionLevel` 只做触发器的增删（NONE 清空、EXTREME 加 Timer{1000}，`village_control.cpp:170-184`）。
- **可迁移模式**：每个派系挂 `Behaviour { triggers[]; attackBehaviour; minTeamSize; minPopulation; ransom; ambushChance; duelChance }`，在低频抽样 tick 里只计算 `max(triggerValue)`；突袭前按 `dangerLevel` 阈值筛选；攻击目标用 `campaign` 上的影响范围/侵略上限（`passesMaxAggressorCutOff`）做节奏阀门。
- **边界与代价**：概率硬编码在 C++ 中，mod 只能改触发器参数；`VillageControl::update` 第一个 team 循环就 `return` 的逻辑疏漏（`village_control.cpp:433-440`）；`getAttackers` 不做兵种搭配与路径评估；`FinishOff` 只记 `maxEnemyPower`，在敌人强时反而不会补刀。
- **对自研落点**：WorldBox 的王国宣战机制可“触发器概率 + 抽样 tick + 阈值”三件套；把数值放进数据表；攻击编队独立成 `ArmyTemplate`。

### 精华 11：任务/事件/消息统一为可序列化对象，UI 也是数据

- **机制**：`GameEvent` 是 24 种变体（`game_event.h:143-170`），`EventGenerator` 同步遍历弱指针监听者（`event_generator.cpp:5-8`、`event_generator.h:43-50`）；`iostream` 式 `EventListener<T>` 自动订阅/取消（`event_listener.h:8-42`）。UI 用 `ScriptedUI`：`data_free/ui/*.txt` 39 个脚本经 `PrettyArchive` 解析成 `ScriptedUIData`/控件树，回调在代码里注入（`scripted_ui.h`、`main.cpp`、`data_free/ui/exit_menu.txt`、`game.cpp:490-520`）。
- **设计洞察**：事件让 `Collective/PlayerControl/VillageControl/Creature` 解耦，死亡/偷窃/拆墙/警报通过事件改变士气、任务与触发器计数；UI 脚本化让排版与按钮图标可热改，逻辑只留回调。
- **可迁移模式**：`variant<Event...>` + 同步 `EventBus<Listener>`（弱引用）；UI 定义与回调数据分离：`Record/List/Callback`。
- **边界与代价**：同步事件在 `apply` 路径中可重入（`CreatureTortured` 可能致死，注释强调 `task.cpp:2108`）；`EventGenerator::removeListener` 的 `CHECK` 被注释以容忍加载异常（`event_generator.cpp:11-14`）；大量事件在 `Collective::onEvent` 用 `visit` 匹配，漏分支静默走 `[](const auto&){}`（`collective.cpp:852-853`）。
- **对自研落点**：世界事件（战争、饥荒、灾难）用变体事件总线；Mod 可订阅；UI 配置与逻辑分离，为以后做“God Powers 面板”省事。

### 精华 12：单一 `Collective` 抽象统一玩家与 AI 村庄

- **机制**：`Collective` 同时是玩家阵营与 AI 村庄：拥有领地、任务池、生产、科技、移民、建造计划、装备、队伍、监狱、士气；差异只在 `CollectiveControl`（`PlayerControl`/`VillageControl`/`WarlordController`）与 `CollectiveConfig`（`keeper()` vs `noImmigrants()`，`collective_config.h:60-133`）。`VillageControl::copyOf` 与 `Collective::makeConqueredRetired` 让被征服的村庄可转制为玩家/退休站点（`collective.cpp:445-480`、`village_control.h:34`）。
- **设计洞察**：玩家能做什么，AI 也走同一套任务/生产/建造代码——避免“玩家机制与 AI 机制两套实现”的长期分叉；AI 只是不优化、按触发器运转的 `Collective`。
- **可迁移模式**：`Faction { territory, tasks, resources, buildings, technology, control }`，`Control` 接口只负责“本 tick 给谁派什么任务/是否开战/是否接受移民”。
- **边界与代价**：`Collective` 1861 行、60+ 公有方法，是明显 god class；`Collective::serialize` 手写 50 多个字段（`collective.cpp` 开头）；`VillageControl::update` 里为 DEMON_DEN 写了特判（`village_control.cpp:441-447`）。
- **对自研落点**：先立“阵营=共享数据 + 可替换 Control 策略”的骨架，但按数据分块拆成 `Territory/Economy/Military/BuildQueue` 子对象，避免重蹈 god class。

### 精华 13：生产、移民与资源债务闭环

- **机制**：`Workshops::Type` 以 `options`（可造物品）、`queued`（队列，含 `paid`/`state`/`runes`/`minSkill`）、`debt` 组成；`addWork(amount, skill)` 对首个 `canCraft` 项：未付款先 `takeResource` 并记负债务，`workDone = amount * prodMult(0.15) / workNeeded`，达 1 生成物品并 `upgrade(runes)`（`workshops.cpp:47-133`）。`Immigration` 维护 `available` 候选、`generated` 映射、`attraction` 占用、`autoState`、`candidateTimeout`；`Immigration::update` 每 tick 按吸引力/成本/要求增减候选（`immigration.h:55-95`、`immigration.cpp:652`）。资源由 `ResourceInfo`（存储区列表）与 `CollectiveResourceId` 统一索引，建造/研究/锻造都走 `CostInfo` 与 `takeResource/returnResource` 债务核对（`collective.cpp:328-345`、`construction_map.h:64-73`）。
- **设计洞察**：把“资源消耗”延后为“债务 `debt` + `checkDebtConsistency` 校验”，让取消任务/销毁建筑都能回滚；工作按“工时比例”推进而不是按固定配方 tick，使技能与效率乘数自然生效。
- **可迁移模式**：`JobQueue<Item{recipe, cost, paid, progress}>`；资源账本 `credit + debt`；每次状态变化后一致性校验。
- **边界与代价**：`Workshops::Type::addWork` 只在队首可制作项上累计（队首材料不足则阻塞后续）；`item.cost` 的支付延迟到 `canCraft` 时，期间可能被别的消费抢走资源（靠 `paid` 标记竞争）；`prodMult` 硬编码。
- **对自研落点**：WorldBox-like 的“村落生产链”可用相同 `paid/state/runes` 队列模型；把 `checkDebtConsistency` 发展成开发期断言。

### 精华 14：渲染缓存 + 延迟精灵批处理

- **机制**：`MapGui` 缓存每格 `optional<ViewIndex> objects`、`lastSquareUpdate`、`connectionMap`，`updateObjects` 只对 `needsRenderUpdate(pos)` 或超过 1 秒的格调用 `view->getViewIndex`（`map_gui.cpp:1508-1560`、`1432-1450`）；渲染按 `ViewLayer` 分层、行优先 `renderHighObjects` 排序（`map_gui.cpp:1134-1198`）；`Renderer::drawSprite` 把四边形追加到 `deferredSprites`，当前纹理变化时 `renderDeferredSprites()` 一次性 `glDrawArrays(GL_TRIANGLES)`（`renderer.cpp:32-93`）；`Renderer::nominalSize=24` 统一尺度，`drawTile` 按 `clock->getRealMillis()/200` 选动画帧（`renderer.cpp:738-746`）。FX 走独立 `FXRenderer`：有序特效分 Framebuffer 混合（`fx_renderer.h:17-30`）。
- **设计洞察**：视图层 `CreatureView::getViewIndex(Vec2, ViewIndex&)` 抽象让玩家视角与演示者视角共用渲染；`ViewObject` 把“显示属性/修饰符/血条/DEBUFF 列表”压实成一个每格对象，渲染只读 `ViewIndex` 不碰模拟对象。
- **可迁移模式**：`RenderCache<ViewIndex>` + 脏标记 + 周期性兜底刷新；2D 使用按纹理分批的顶点数组；用“逻辑坐标整数格 + 插值动画时间”做平滑移动。
- **边界与代价**：仍为立即模式 OpenGL 2.1 客户端顶点数组（无 VBO/实例化）；每帧 `updateObjects` 仍遍历屏幕格检查脏标记；`getViewIndex` 在 `PlayerControl` 里做了大量玩法高亮（监狱是否封闭、光照效率、动物围栏），耦合较重；`Renderer` 使用 `static vector<GLfloat>` 复用的全局缓冲。
- **对自研落点**：先做“每格 ViewIndex 缓存 + 脏标记 + 换纹理 flush”足够；规模更大时再升级到纹理图集/instancing；逻辑与视图之间坚持 `getViewIndex` 这种只读快照接口。

---

### 附：值得警惕的反面精华

- **god-file 与 god-class**：`gui_builder.cpp` 5392 行、`player_control.cpp` 4033 行、`gui_elem.cpp` 3393 行、`level_maker.cpp` 3331 行、`creature.cpp` 3061 行、`effect.cpp` 2999 行；`Collective` 1861 行、`Creature` 约 480 行头文件 + 3000 行实现。扁平根目录 250 个 `.cpp` 无命名空间划分，编译期与可读性成本高。
- **全局单例与静态暂存**：`RandomGen Random`（`util.h:888`）、`distanceTable`/`navigationCostCache`/`bfsTable` 静态表、`Level::progressMeter` 静态指针、`CreatureAttributes::CATTR` 宏——让并行化与测试隔离都困难。
- **注释掉的代码与“暂时禁用”**：`level.cpp:730-760` 的 `getPhylacteries` 整段注释；`game.cpp:361` 注释掉的 `c->tick()`；`test.cpp:59-82` 被注释的 `testTimeQueue`；`task.cpp:807/930` “Temporarily disabled” 的可见性检查；`creature.cpp:1765` 声明但未使用的 `hitPenalty`。
