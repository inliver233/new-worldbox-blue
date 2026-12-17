## 6. 关键数据模型与数据结构

### 6.1 发现 1：`Table<T>` 是“带任意原点的列主序一维数组”，是全项目最底层的空间容器

```cpp
// util.h:896-1022（节选）
template <class T>
class Table {
  Table(const Rectangle& rect) : bounds(rect), mem(new T[rect.w * rect.h]) { ... }
  T& operator[](const Vec2& vAbs) {
    CHECK(vAbs.inRectangle(bounds)) << "Table index out of bounds " << bounds << " " << vAbs;
    return mem[(vAbs.x - bounds.px) * bounds.h + vAbs.y - bounds.py];   // x 为主序（列主序）
  }
  RowAccess operator[](int ind) {   // t[x][y]
    return RowAccess(mem.get() + (ind - bounds.px) * bounds.h, bounds.py, bounds.h);
  }
  ...
  Rectangle bounds;
  unique_ptr<T[]> mem;
};
```

- **布局**：`bounds` 记录原点 `(px, py)` 与 `w/h`；`mem` 是一段连续的 `unique_ptr<T[]>`，索引 `(x - px) * h + (y - py)`，即**先 x 后 y 的列主序**，同一列的格子连续。`Table<T>` 拷贝是深拷贝（`util.h:901-906`）；序列化 `save/load` 按 `bounds` 顺序逐格写读（`util.h:985-1005`），因此 `Table` 可以带负坐标原点（例如 `upLevel` 的 `depth` 为负、`Rectangle::centered` 扩展）而不必平移。
- **选型原因**：网格访问占绝对多数（`SquareArray.modified`、`Level::territory`、`renderUpdates`、光照、FOV blocking、sectors 表、`PositionMap` 内部表），连续数组比 `vector<vector>` 少一层指针、序列化简单、`memcpy` 友好；列主序对“按列扫描”的生成算法（`for x: for y`）更友好。代价是越界只靠 `CHECK`（发布版也保留，见 `debug.h` 的 `CHECK` 宏）。
- **派生结构**：`DirtyTable<T>{ Table<T> val; Table<int> dirty; T dirtyVal; int counter; }` 用版本号让 `clear()` 为 O(1)（`util.h:1023-1055`）；`PositionMap<T>` 是 `map<LevelId, Table<heap_optional<T>>>` + 少量 `outliers` 的按层稀疏表（`position_map.h:9-33`）；`EnumMap<T,U>` 是固定长度 `vector<U>`（按 `EnumInfo<T>::size` 下标，`util.h:441-500`），`EnumSet` 是位集；`HashMap` 是 `std::unordered_map` 配自定义 `CustomHash`（`hashing.h:105`）；`IndexedVector<T,Id>` 用于 `priorityTaskByActivity` 的 O(1) 增删。
- **家具存储**：`FurnitureArray` 用 `EnumMap<FurnitureLayer, ReadWriteArray<Furniture, FurnitureParams>>`（每层一个稀疏数组，内部是 `Table<optional<T>>` + `dirty` 风格，供 `ReadWriteArray<Furniture, FurnitureParams>` 模板复用），施工中的计划另存 `EnumMap<FurnitureLayer, HashMap<Vec2, Construction{type, time}>>`（`furniture_array.h:12-37`）。

### 6.2 发现 2：核心结构字段表（摘要；完整表见 `APPENDIX.md` §A）

**`TimeQueue`**（`time_queue.h:35-85`）：`vector<PCreature> creatures`（所有权）/ `map<ExtendedTime, Queue> queue` / `EntityMap<Creature, ExtendedTime> timeMap`；`Queue { deque<Creature*> players, nonPlayers; EntityMap<Creature,int> orderMap; }`。

**`Model`**（`model.h:131-160`）：`vector<PLevel> levels` / `vector<Level*> mainLevels, upLevels` / `PLevel cemetery` / `vector<PCollective> collectives` / `Game* game` / `LocalTime lastTick` / `HeapAllocated<TimeQueue> timeQueue` / `vector<PCreature> deadCreatures` / `double currentTime` / `HashMap<MovementType, HashMap<StairKey,int>> stairNavigation` / `OwnerPointer<EventGenerator> eventGenerator` / `heap_optional<ExternalEnemies> externalEnemies` / `HeapAllocated<Portals> portals` / `Vec2 position` / `BiomeId biomeId`。

**`Level`**（`level.h:160-234`）：`HeapAllocated<SquareArray> squares` / `HeapAllocated<FurnitureArray> furniture` / `Table<bool> memoryUpdates` / `Table<bool> renderUpdates(init=true)` / `Table<bool> unavailable` / `unordered_map<StairKey, vector<Position>> landingSquares` / `set<Vec2> tickingSquares` / `HashMap<pair<Vec2,FurnitureLayer>, double> tickingFurniture` / `HashSet<...> burningFurniture` / `vector<Creature*> creatures` / `EntitySet<Creature> creatureIds` / `Model* model` / `mutable EnumMap<VisionId, FieldOfView> fieldOfView` / `Table<double> sunlight, lightAmount, lightCapAmount` / `Table<bool> covered` / `HeapAllocated<CreatureBucketMap> bucketMap` / `mutable HashMap<MovementType, Sectors> sectors` / `Table<Collective*> territory` / `Level *below, *above` / `Table<int> mountainLevel`。

**`Creature`**（`creature.h:360-480`）：`HeapAllocated<CreatureAttributes> attributes` / `Position position` / `HeapAllocated<Equipment> equipment` / `heap_optional<LevelShortestPath> shortestPath` / `TribeId tribe` / `vector<PController> controllerStack` / `EnumSet<CreatureStatus> statuses` / `HeapAllocated<Vision> vision` / `HeapAllocated<SpellMap> spellMap` / `vector<pair<BuffId, GlobalTime>> buffs` + 两个计数哈希 / `double combatExperience, teamExperience` / `vector<CompanionGroup> companions` / `vector<KillInfo> kills` / `optional<CombatIntentInfo> lastCombatIntent` / `optional<DuelInfo> duelInfo` / `optional<PhylacteryInfo> phylactery` / `PCreature steed`。

**`Collective`**（`collective.h:227-350`）：`vector<Creature*> creatures` / `EnumMap<MinionTrait, vector<Creature*>> byTrait` / `EntityMap<Creature, CurrentActivity> currentActivity` / `HeapAllocated<TaskMap> taskMap` / `HeapAllocated<MinionEquipment> minionEquipment` / `HeapAllocated<ConstructionMap> constructions` / `HeapAllocated<Technology> technology` / `unique_ptr<Workshops> workshops` / `HeapAllocated<Zones> zones` / `PImmigration immigration` / `HeapAllocated<Territory> territory` / `HeapAllocated<KnownTiles> knownTiles` / `PCollectiveControl control` / `HeapAllocated<CollectiveConfig> config` / `EntitySet<Creature> kills, banished` / `HashMap<Position, LocalTime> delayedPos` / `VillainType villainType` / `optional<EnemyId> enemyId`。

**`TaskMap`**（`task_map.h:60-79`）：`EntityMap<Creature, Task*> taskByCreature` ↔ `EntityMap<Task, Creature*> creatureByTask`；`EntityMap<Task, Position> positionMap` ↔ `HashMap<Position, vector<Task*>> reversePositions`；`vector<PTask> tasks`；`EntityMap<Task, Task*> taskById`；`HashMap<Position, Task*> marked`；`HashMap<Position, HighlightType> highlight`；`EntityMap<Task, CostInfo> completionCost`；`EntityMap<Task, LocalTime> delayedTasks`；`EntitySet<Task> priorityTasks`；`EnumMap<MinionActivity, vector<Task*>> taskByActivity`；`EnumMap<MinionActivity, IndexedVector<Task*, UniqueEntity<Task>::Id>> priorityTaskByActivity`；`EnumMap<MinionActivity, vector<Task*>> cantPerformByAnyone`；`EntityMap<Task, MinionActivity> activityByTask`。

**`Campaign`**（`campaign.h:96-105`）：`Table<SiteInfo> sites` / `Vec2 playerPos, originalPlayerPos` / `string worldName` / `Table<bool> defeated` / `set<Vec2> influencePos` / `CampaignType type` / `int mapZoom, minimapZoom` / `Table<bool> belowMaxAgressorCutOff` / `int expIncrease=3`。

### 6.3 发现 3：强类型 ID、`OwnerPointer` 与“全对象图可序列化”的内存/所有权约定

- `UniqueEntity<T>::Id{GenericId key; int hash}`（`unique_entity.h:24-54`），`GenericId = long long`；`EntityMap/EntitySet` 以 `Id.getHash()` 为桶。`offsetForSerialization(offset)` 为退休模型里的生物/物品 ID 统一加随机偏移，避免与目标存档已有 ID 冲突（`unique_entity.h:44-46`、`game.cpp:319-321`）。
- 所有权：`OwnerPointer<T>`（`P*`）内部 `shared_ptr<T>`（`owner_pointer.h:9-100`）；`OwnedObject<T>` 提供 `getThis()` 弱引用；`HeapAllocated<T>` 是 `unique_ptr<T>` 的包装，用于必须序列化的值成员（如 `attributes`、`equipment`、`vision`）；`heap_optional<T>` 是可序列化的 `optional`。
- 序列化：每个类手写 `template<class Archive> void serialize(Archive&, unsigned)` 并用 `SERIALIZE_ALL(...)`/`SERIALIZE_DEF(...)`/`SERIALIZE_TMPL(...)` 显式实例化（`serialization.h:94-118`）；`OwnerPointer` 与 `unique_ptr` 都通过 cereal 的 `shared_ptr` 支持保存对象图（注意循环引用由 `WeakPointer` 打破，例如 `Collective::control` 持 `PlayerControl*` 不拥有、`Model::game` 裸指针）。`CHECK(!serializationLocked)` 在 `Model/Level/Collective::serialize` 开头，`discardForRetirement` 之后禁止再保存（`model.cpp:67`、`level.cpp:54-55`、`collective.cpp:61-62`）。
- `CEREAL_CLASS_VERSION` 出现在 `Level(1)`、`Creature(2)`、`ContentFactory(1)`、`Campaign(1)`、`BuffInfo(2)`、`CreatureAttributes(2)`、`LayoutGenerators::Place(1)`、`Effects::Summon(1)` 等（`level.h:234`、`creature.h:482`、`content_factory.h:118`、`campaign.h:106`、`buff_info.h:60`、`creature_attributes.h:184`）；版本分支写在 `serialize` 内（如 `Game::serialize` 的 `version == 1` 读 `enemyAggressionLevel`，否则默认 `NONE`，`game.cpp:56-60`；`Level::serialize` 的 `version == 0` 迁移旧 `tickingFurniture` 集合，`level.cpp:61-64`）。

### 6.4 发现 4：`RICH_ENUM` 与 `gen_variant.h` 两套代码生成宏是“枚举/变体”的基础设施

- `RICH_ENUM(Name, A, B, …)` 生成 `enum class Name : int` 与特化 `EnumInfo<Name>`：`size`、`getString`、`fromString/fromStringSafe/fromStringWithException`，并提供 `ENUM_ALL(Name)` 遍历（`util.h:356-389`）。所有 `MinionActivity`/`LastingEffect`/`VillainType`/`ZoneId`/`FurnitureLayer` 等都用它，因此数据文件里可直接写枚举名的字符串。
- `gen_variant.h`/`gen_variant_serialize.h`/`gen_variant_serialize_pretty.h`：通过 `VARIANT_TYPES_LIST`（`X(Type, index)` 列表）生成 `variant` 式的 `AttackTrigger`、`GameEvent`、`EffectType`、`LayoutGenerator`、`AttackBehaviour`、`VillainGroup` 等，并生成 `visit<Ret>(lambda…)` 与 `contains<T>()` 以及文本/二进制序列化。新增一个事件或效果只需在列表加一行并实现其结构体——这是项目“低仪式感扩展”的关键。

## 7. 架构范式与解耦机制

### 7.1 发现 1：范式配比——OOP 对象图（约 70%）+ 数据驱动表（约 20%）+ 变体/回调（约 10%），ECS 缺席

- **OOP**：`Creature/Level/Model/Collective/Game/Task/Controller` 都是带虚函数或 RTTI 风格的类；继承层次很浅（`Controller`、`Behaviour`、`Task`、`LevelMaker`、`CollectiveControl`、`PlayerControl : CreatureView, CollectiveControl, EventListener`），主要靠组合与工厂。
- **数据驱动**：内容层全部在 `ContentFactory` 的约 40 个表里（`content_factory.h:47-118`），运行时代码通过 `getGame()->getContentFactory()` 访问；`Effect`/`CreaturePredicate`/`LayoutGenerator`/`AttackTrigger`/`BuffInfo` 把规则写进数据；`tiles.txt`/`glyphs.txt`/`ui/*.txt`/`translations` 把表现与本地化也数据化。
- **变体/回调**：`std::function` 在 `CreatorAction`、`Task` 回调、`ScriptedUIData::Callback`、`Breed` 等随处可见；`variant` 用于事件/效果/触发器/布局。
- **无 ECS**：没有组件类型注册表、没有 archetype、没有系统调度表；`Creature` 的“组件”是 `attributes/equipment/vision/spellMap/companion` 等强类型成员。

### 7.2 发现 2：避免“系统爆炸”的四种手段

1. **把慢系统集中到固定 tick 边界**：全局 `Game::tick`、模型 `Model::tick`、层 `Level::tick`、阵营 `Collective::tick` 各有固定职责；新增“每 tick 要做的事”优先往 `Level::tick`（tickingSquares/tickingFurniture）或 `Collective::tick`（按 `Random.roll(N)` 抽样）挂，而不是新建 System（`level.cpp:571-609`、`collective.cpp:616-660`）。
2. **内容与逻辑分离**：新增生物/物品/法术/家具/触发器/Buff/布局都是改 `.txt`（或加 Effect 变体），不改引擎；`ContentFactory::readData` 的加载顺序与校验集中在一处（`content_factory.cpp:329-470`）。
3. **工厂 + 模板方法**：`MonsterAIFactory` 的十余个静态工厂把行为数组与权重组合成“物种模板”；`LevelMaker::topLevel/settlementLevel/getFullZLevel` 把生成器组合成管线；`CollectiveConfig::keeper()`/`noImmigrants()` 把阵营行为模板化。
4. **惰性一切**：`Sectors` 按需生成、`FieldOfView` 按格按需生成、`Task` 在生物需要时由 `MinionActivities::generate` 现场生成、`ShortestPath` 在第一次 `moveTowards` 时计算并缓存到 `Creature::shortestPath`。

### 7.3 发现 3：真实存在的解耦接口/事件/存储边界

- **`Controller` / `CollectiveControl`**：`Controller::makeMove()` 让玩家、怪物、军阀、演示者互换；`CollectiveControl`（`collective_control.h`）把 `PlayerControl` 与 `VillageControl` 的差异隔离为 `tick/update/onMemberKilledOrStunned/onConquered/acceptDuel/canPerformAttack/launchAllianceAttack/getAllTriggers` 等虚接口。
- **`CreatureView`（`creature_view.h:35-75`）**：`MapGui`/`WindowView` 只依赖 `getViewIndex(Vec2, ViewIndex&)`、`getMemory()`、`refreshGameInfo(GameInfo&)`、`getPathTo(...)` 等只读接口；`PlayerControl` 与 `Spectator` 两种视图共享渲染。
- **`EventListener<T>` + `EventGenerator`**：`subscribeTo(Model*)` 在构造后调用，弱指针避免生命周期问题；`Collective`、`PlayerControl`、`VillageControl`、`Creature`、`GameListener` 订阅不同事件子集。
- **`TaskCallback`**：`Task` 不直接操作 `Collective` 的私有字段，而是通过 `onConstructed/onDestructed/onAppliedSquare/onCopulated/isConstructionReachable/containsCreature` 回调（`collective.h:55`、`collective.cpp` 中对应 override）。
- **`ContentFactory` + `GameConfig`**：模拟层唯一的“配置外设”。
- **`PrettyInputArchive` 与 cereal**：内容与存档共享 `serialize()`。

### 7.4 发现 4：真实存在的强耦合与“漏抽象”（迁移时应避免照抄）

- `Level` 直接依赖 `Game::getContentFactory()` 与 `PlayerControl::addToMemory()`（`level.cpp:628-629`：上层 ROOF 生成时直接调玩家控制器）；`Creature::dieWithAttacker` 直接调 `game->getStatistics()`、`getTribe()->onMemberKilled()`；`Game::prepareSiteRetirement` 直接写死 `VillageBehaviour` 字段（`game.cpp:280-291`）；`PlayerControl::getViewIndex` 内嵌大量玩法规则（监狱封闭、猪圈围栏、光照效率、可取用家具高亮，`player_control.cpp` `getViewIndex`）；`VillageControl::update` 对 `EnemyId("DEMON_DEN")` 有硬编码特判（`village_control.cpp:441-447`）。
- [归纳] 这些耦合让原型阶段非常高效，但也是 `creature.cpp` 3061 行、`player_control.cpp` 4033 行、`collective.cpp` 1861 行的直接原因；自研项目应保留其“短调用链 + 数据驱动”的优点，但把规则判定（如视野高亮、征服判定、退休行为）下沉到可测试的纯函数或数据表。

## 8. 性能优化、并发与 GPU

### 8.1 发现 1：模拟单线程，线程只用于音频、加载/上传与进度条

- 搜索显示没有对模拟的并行化：`std::thread` 只出现在 `audio_device.cpp`（音频线程 + `recursive_mutex`/`atomic`）、`music.h`（`recursive_mutex`）、`view.cpp:39-60`（`doWithSplash` 把耗时 `fun` 放到线程里跑、主线程刷新进度条）、`file_sharing.h:69`（`AsyncLoop uploadLoop` 上传队列）、`main.cpp:458-486`（加载 SoundLibrary 的后台线程）、`util.cpp:1020-1030`（`makeThread`）。
- 选项 `SINGLE_THREAD` 默认 `0`（`options.cpp:58`），但它的作用只是 `MainLoop::loadFromFile` 是否用 `try/catch` 包住读档异常（`main_loop.cpp:110-132`），并非“单线程模拟开关”。
- 确定性与随机：全局 `RandomGen Random`（`util.h:888`）是单个 `std::mt19937`，`Random.init(int(time(nullptr)))`（`main.cpp:354`）按墙上时钟播种，且**其内部状态没有序列化进存档**（`RandomGen` 无 `serialize`，`util.cpp:22-36`）。因此本作是“逻辑值确定（整数时间、无并发写）”而非“可回放确定”：读档后随机序列与保存时不同。这是与“确定性锁步/回放”需求的明确差距（见 §12、§15）。

### 8.2 发现 2：渲染的批处理与缓存策略

- **按纹理批处理**：`Renderer::drawSprite` 记录 `currentTexture`，换纹理即调用 `renderDeferredSprites()`；后者把所有四边形展开为 6 顶点 × (x,y,u,v,r,g,b,a) 的客户端顶点数组，`glVertexPointer/glTexCoordPointer/glColorPointer` + 一次 `glDrawArrays(GL_TRIANGLES, 0, n)`（`renderer.cpp:32-93`）。使用 OpenGL 2.1 兼容上下文（`renderer.cpp:703-705`），没有 VBO/VAO/shader/instancing；顶点缓冲是函数内 `static vector` 复用。
- **每格视图缓存**：`MapGui::objects: Table<optional<ViewIndex>>` + `lastSquareUpdate: Table<optional<milliseconds>>`；`updateObjects` 仅对可见屏内 `level->needsRenderUpdate(pos)` 或超过 `1000ms` 未更新的格调用 `updateObject` → `view->getViewIndex(pos, index)` 并 `level->setNeedsRenderUpdate(pos, false)`（`map_gui.cpp:1432-1450`、`map_gui.cpp:1550-1556`）。`updateObject` 同时维护 `connectionMap[pos]`（自动拼接墙/路/河的图块连接）与 `shadowed` 集合（`tile.wallShadow` 向下投影一行）。
- **分层绘制**：`renderAndInitFoW` → `renderFloorObjects` → `renderHighObjects`（先 `FLOOR_BACKGROUND < layer < CREATURE`，再 `layer >= CREATURE`，按 `ypos` 外层、`xpos` 内层，使 2.5D 前后遮挡正确，`map_gui.cpp:1157-1198`）→ 高亮/动画/文字。每格最多 1 个 `Renderable` 对象按 `ViewLayer` 分层合成到 `ViewIndex`，`drawObjectAbs` 再叠加血条、家具裂纹、朝向、武器偏移（`map_gui.cpp:579-716`）。
- **降帧/节流**：`Renderer::drawAndClearBuffer` 若设置 `fpsLimit` 则用 `SDL_GetPerformanceCounter` 测耗时并 `SDL_Delay` 补足（默认 `FPS_LIMIT=0` 不限，`options.cpp:32`）；`setVsync(true)` 默认开启（`renderer.cpp:714`）。`Game::considerRealTimeRender()` 以 10ms 间隔节流 `playerControl->render(view)`（`game.cpp:411-419`）。

### 8.3 发现 3：寻路/可见性/扇区的素材级优化

- `DistanceTable`（`shortest_path.cpp:34-55`）与 `DirtyTable` 的版本号复位让每次 A* 无需 `memset 130k` 级别数组；`navigationCostCache` 缓存 `entryFun` 结果，只在构造 `ShortestPath` 时 `clear()` 一次（`shortest_path.cpp:57-70`、`shortest_path.cpp:84-85`）。
- `FieldOfView` 把每个观察点的可见集合缓存为 `bitset<61>` × 61 行 + `vector<SVec2>`（`field_of_view.h:48-52`），`Level::updateVisibility` 只在格子变动时对周围可见点重算并刷新光照贡献（先减后加，`level.cpp:237-254`）；`vision.update()` 只在 `Creature::tick` 与 `makeMove` 调，不是每帧。
- `TileGas` 仅对 `tickingSquares` 中的格子执行；`Level::tick` 对 `tickingFurniture` 的 `chance` 缓存默认值，`Random.chance(chance)` 不命中便跳过 `f->tick`（`level.cpp:588-602`）。
- `Collective::tick` 用 `Random.roll(5)`/`Random.roll(40)` 把抓取物品、检查警告、敌人位置、装备分配的频率降到 1/5、1/40（`collective.cpp:628-656`）；`Creature::tick` 用 `Random.roll(30)` 缓存 `getDifficultyPoints()`（`creature.cpp:1413`）。
- `MonsterAI` 的权重剪枝使大多数回合只调用 1–2 个行为；`Creature::getVisibleEnemies/getVisibleCreatures` 以 `(moveCounter, LevelId)` 为键缓存（`creature.h:451-453`）。
- 构建期开关：`EASY_PROFILER` 编译定义启用 `EASY_FUNCTION/EASY_BLOCK`（`profiler.h:9-20`，`CMakeLists.txt:118-121`）；`PROFILE`/`PROFILE_BLOCK` 与 `MEASURE(exp, text)` 在 `debug.h:32-43`；`MEM_USAGE_TEST` 下 `MemUsageArchive` 可统计存档内存（`serialization.h:50-60`、`main_loop.cpp:263-270` 的 `dumpMemUsage`）。

### 8.4 发现 4：性能瓶颈与“作者已知的性能取舍”证据

- **线性扫描热点**：`TimeQueue::contains/removeCreature`（`time_queue.cpp:165-185`）；`TaskMap::getClosestTask` 对每个活动遍历全部任务并逐个 `pos->canNavigateToOrNeighbor`（最坏会做 BFS/寻路，`task_map.cpp:64-123`）；`Collective::getAllItems` 在 `Collective::tick` 的装备维护中每 40 tick 调一次（`collective.cpp:653-658`）；`Position::updateConnectivity` 对所有 `MovementType` 逐个 `Sectors::add/remove`（`position.cpp:1062-1077`）；`Level::getAllPositions()` 每次构造 `vector<Position>`（`level.cpp:561-566`），在 `getSectors` 生成与 `updateVisibility` 路径上被反复调用。
- **明确的取舍注释**：`shortest_path.cpp:290` “Use a suboptimal, but faster pathfinding.”；`game.cpp:361` “Ticking crashes if it's a player and it dies. It was most likely only an optimization”；`task_map.cpp:79-80` 的 `PROFILE_BLOCK("Task check")`；`fx_draw_buffers.h:25` “TODO: group elements by TextureName”；`fx_draw_buffers.cpp:24` “TODO: sort particles by texture?”；`fx_emission_source.h:26` “TODO(opt): sample multiple points at once”。
- **未使用的残留**：`creature.cpp:1765` 声明了 `const double hitPenalty = 0.95;` 却未参与任何计算；`time_queue.cpp` 的 `contains` 线性扫描在生物上千时是明显的 O(n) 热点；`Level::getMaxBounds()` 的 `360×360` 静态预分配（`shortest_path.cpp:56-57`、`sectors.cpp:98`）意味着 mod 无法超过该尺寸。

### 8.5 发现 5：FX 子系统的分层与 framebuffer 混合

`FXRenderer` 注释（`fx_renderer.h:17-30`）：**有序特效**（`orderedParticles`）分别画入 framebuffer 以便与游戏对象正确合成；**无序特效**画入屏幕大小的 framebuffer 后统一贴屏；`Layer` 提供额外分层（back layer 永远按无序处理）。`DrawBuffers` 存 `positions/texCoords/colors` 与按纹理的 `Element{firstVertex, numVertices, texName}`（`fx_draw_buffers.h:4-28`）。当前实现按 `TextureName` 分组仍是 TODO，说明粒子绘制尚未达到理想批处理。`fx_manager.cpp:127` 注释 `ss.randomSeed = ctx.randomSeed(); // TODO: save random state properly?` 再次印证“随机状态未正确入档”。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 发现 1：存档是“gzip 压缩的 cereal 二进制 + 头信息”，带主版本兼容窗口

- **写档**：`CompressedOutput`（`StreamCombiner<ogzstream, OutputArchive>`，`parse_game.h:10`）先写 `saveVersion`、`name`、`SavedGameInfo`，再 `<< game`（`std::shared_ptr<Game>`，cereal 自动遍历对象图），先写 `.tmp` 再 `copyTo` 目标并删除临时文件（`main_loop.cpp:135-146`、`main_loop.cpp:167-182`）。`SavedGameInfo` 记录 `minions`（最多 4 个最强者，含 `MinionInfo::get(factory, c)`）、`retiredEnemyInfo{enemyId, villainType}`、`name`、`progressCount`、`spriteMods`（`game.cpp:873-915`）。
- **读档**：`loadFromFile<T>` 读头并丢弃，再 `>> obj`（`main_loop.cpp:115-132`）；`loadGame` 用 `loadSavedGameInfo` 显示进度条（`main_loop.cpp:1346-1355`）；失败（非 `SINGLE_THREAD`）返回 `none`，由 `loadOrNewGame` 过滤。
- **后缀与目录**：`GameSaveType` → `.kep`（KEEPER）、`.sit`（RETIRED_SITE）、`.cam`（RETIRED_CAMPAIGN）、`.war`（WARLORD）、`.aut`（AUTOSAVE）；存档在 `userPath` 下以 `gameIdentifier + suffix` 命名（`main_loop.cpp:101-108`、`main_loop.cpp:208-213`）。`eraseAllSavesExcept` 在退出/读档后清理其余类型存档（`main_loop.cpp:358-363`）。
- **兼容性**：`isCompatible(loadedVersion)` 要求 `>2 && <= saveVersion && loadedVersion/100 == saveVersion/100`（`main_loop.cpp:96-98`）；退休站点额外要求 `version >= 8101`（`main_loop.cpp:1311`）；`getRetiredGames` 列出本地 `.cam`/`.sit` 与线上站点并用同一兼容判断（`main_loop.cpp:365-395`）。

### 9.2 发现 2：版本迁移靠 `serialize()` 内分支 + `CEREAL_CLASS_VERSION` + 加载后重建派生数据

- 分支迁移示例：`Game::serialize` 对 `version == 1` 读 `enemyAggressionLevel`，否则默认 `NONE` 并 `sunlightInfo.update(getGlobalTime() + sunlightTimeOffset)`（`game.cpp:52-68`）；`Level::serialize` 对 `version == 0` 读旧 `set<Vec2> tickingFurniture`（`level.cpp:61-64`），加载完成时强制 `getSectors({MovementType::WALK})` 并 `updateTickingFurniture()` 重建不序列化的派生索引（`level.cpp:77-84`）；`FieldOfView::serialize` 在加载时重建 `visibility` 表（`field_of_view.cpp:22-26`）；`TaskMap::serialize` 在保存时把 `cantPerformByAnyone` 合并回 `taskByActivity`，加载时重建 `priorityTaskByActivity`（`task_map.cpp:16-34`）；`Collective::serialize` 显式读写 `SUBCLASS(TaskCallback), SUBCLASS(UniqueEntity<Collective>), SUBCLASS(EventListener)`（`collective.cpp:59-72`）。
- 构建期门禁：`check_serial.sh` 对 `SERIAL(...)` 与 `ar/SERIALIZE_ALL/...` 做集合 diff，再对 `HASH` 与 `HASH_ALL/HASH_DEF` 做 diff，接入 `CMakeLists.txt:57-67` 的自定义命令；详见 notes `2026-12-17-build-time-serialization-guard.md`。
- `MainLoop::prepareTutorial`、`splashScreen`、`warlordGame` 等入口都会创建 `Game` 对象；`Game::warlordGame` 把军阀英雄转为 `WarlordController`，`getWarlordInfo()` 只导出 `leaders + fighters` 并 `removeGameReferences()` 后 `shared_ptr` 保存（`game.cpp:614-630`）——说明序列化边界可以是“子图”。

### 9.3 发现 3：文本配置管线（`PrettyArchive`）与数据目录叠加是 Mod 的全部机制

- **格式**：`PrettyInputArchive` 构造时把多个文件内容拼接为 `allInput`：`removeFormatting()` 去 `#` 注释（引号内除外）、把 `{ } , ( ) +` 加空格分离、记录每个字符的 `{filename, line, column}`；`preprocess()` 展开 `Def Name(args) body End` 宏（支持参数替换，宏可嵌套调用但禁止定义在定义内），然后用 `std::istringstream` 解析 token 流（`pretty_archive.cpp:130-290`）。解析中 `prettyEpilogue()` 处理 `inherit "BASE"`（`loadInherited` 设 `inherited=true`，字段缺省时保留基类值，`append` 才追加）并校验字段存在性与重复定义（`pretty_archive.cpp:378-436`）。
- **键校验**：`KeyVerifier::verifyContentId<T>(pos, id)` 记录所有对 `CreatureId/EnemyId/TechId/ItemId/...` 的引用位置，解析结束后统一检查是否在对应表中存在或重复（`key_verifier.h:18-60`）。
- **目录叠加**：`GameConfig::readObject` 收集 `dirs` 中同名 `<name>.txt` 并按顺序拼接（`game_config.h:56-66`）；`MainLoop::getGameConfig(mods)` 顺序为 `{data_free/game_config} + {userPath/mods/<mod1>} + ...`（`main_loop.cpp:921-924`）。因此 mod 是“同名文件整体替换/追加”的覆盖模型：后列文件的值会覆盖前面的同名键（`prettyEpilogue` 中“值重复定义”错误在单文件内生效，跨文件则由 `parseObject` 的合并顺序决定）。`createContentFactory` 在加载失败时打印错误并回退到 vanilla（非 RELEASE），`RELEASE` 下直接 `USER_FATAL`（`main_loop.cpp:926-948`）。
- **加载顺序与交叉校验**（`ContentFactory::readData`，`content_factory.cpp:329-470`）：`storage_ids` → `technology` → `map_layouts`(PNG) → `world_maps` → `workshops_menu` → `immigration`(组数检查) → `build_menu` → `villains` → `intro_text` → `endless_enemies` → `keeper_creatures`(科技/工坊/移民/建造/无尽/反派类型齐备检查，`content_factory.cpp:150-185`) → `workshop_info` → `items` → `equipment_groups` → `resource_info` → `campaign_info`（唯一 `default`；`maxAllies/maxMainVillains/maxLesserVillains` 1..20；`initialRadius≥2`；`mapZoom 1..3`）→ `resources` → `zlevels`（0..999 全深度覆盖，`content_factory.cpp:298-327`）→ `building_info` → `enemies` → `help` → `creatures+spells+spell_schools+names` → `furniture` → `biomes` → `item_lists` → `tiles`（`tilePaths` 含 mod 名）→ `layout_mapping` → `random_layouts` → `tile_gas_types` → `attributes` → `buffs` → `body_materials` → `keys` → `promotions` → `dance_positions` → `achievements` 等。
- **Mod 分发**：`file_sharing` 通过 HTTP 或 Steam Workshop（`steam_ugc.cpp`）上传/下载 mod 压缩包到 `modsDir/<name>`，`ModInfo` 含 `versionInfo{version, steamId}`、`details{author, description}`、投票/评分、`isActive`、`actions`（`main_loop.cpp:589-606`、`file_sharing.h:48-76`）；本地 mod 目录含 `version_info` 文件（`main_loop.cpp:534-548`），`updateLocalModVersion` 以 `compatibilityTag == modVersion` 判断是否需迁移（`main_loop.cpp:536-543`）。

### 9.4 发现 4：UI 与本地化同样数据化

- `data_free/ui/*.txt` 39 个脚本定义菜单/对话/面板布局，语法是 `PrettyArchive` 的超集（`Def IconButton(Id, Text)`、`Vertical/Horizontal/Position/Using/Window/Height/Width/FocusKeysHorizontal` 等，`data_free/ui/exit_menu.txt:1-38`）；`ScriptedUI` 通过 `REGISTER_SCRIPTED_UI(CLASS)` 注册控件类并在解析时生成对象（`scripted_ui.h:52-70`）。`game.cpp` 的 `exitAction()` 把 `save/abandon/options/retire` 回调注入 `"exit_menu"` 脚本（`game.cpp:490-521`）。
- `Translations` 管理 `data_free/game_config/translations` 下的语言文件，`TString/TStringId/TSentence` 用于文本与参数化句子；`options.cpp` 的选项名/说明也是 `TStringId`。
