
## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`Program.Main`（`DwarfCorp/Program.cs`）构建 `DwarfGame` → XNA `Initialize`（`DwarfGame.cs:198-209`）创建 `SpriteBatch` → `LoadContent`（`:211-265`）调 `AssetManager.Initialize(Content, GraphicsDevice, GameSettings.Current)`（`:214`），按 `GameSettings.Current.DisplayIntro` 压入 `IntroState` 或 `MainMenuState`（`:251-258`）→ 每帧 `DwarfGame.Update`（`:272-320`）先 `DwarfTime.LastTime.Update(time)`（`:309`）再 `GameStateManager.Update(DwarfTime.LastTime)`（`:310`）→ `GameStateManager` 把 `NextState` 提为 `CurrentState`（`GameStateManager.cs:57-71`）→ `PlayState.Update`（`PlayState-Input.cs:36`）→ `World.Update(gameTime)`（`:360`）→ `WorldManager.Update`（`WorldManager.cs:190`）。`WorldManager` 自身在 `WorldManager-Loading.cs:72-84` 的 `LoadThreaded` 中由 `CreateNewWorld`/`LoadFromFile` 创建并启动各线程，完成后才 `LoadStatus=Success`，`PlayState` 进入第一帧完整模拟。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
没有固定 tick，每帧依次：`IndicatorManager/AmbientSound` → `TaskManager.Update`（任务巡检/完成移除）→ 食物告警 timer → `GamblingState` → `EventScheduler.Update`（小时触发的难度衰减/弹事件/补预告）→ `Time.Update`（推进日期、触发 `Dawn/NewNight/NewDay`，`NewDay` 的回调是 `PayEmployees`）→（未暂停）`ParticleManager` → `TutorialManager` → `UpdateSystems`（mod 钩子，含电梯）→ `UpdateZones` → 哀悼/释放卡住矮人/清理预留 → `Designations.Cleanup` → `Factions.Update`（清死亡成员、每秒 `HandleThreats`、推进商队/战团）→ 新员工到岗 `HireImmediately` → `ComponentManager.Update`（相机 128 格内根实体 `Update`，内含每个 `CreatureAI`/`DwarfAI` 的 `Tick`，`Physics.Update` 也在组件树中被调用）→ `MonsterSpawner.Update` →（无论暂停）`Splasher.Splash`、`ChunkManager.Update`（派发体素变化事件）、`SoundManager.Update`、`Weather.Update`（`WorldManager.cs:190-343`）。组件树内部的顺序是：`ComponentManager.Update` 只对相机附近根实体调用 `body.Update`（`ComponentManager.cs:253-265`）；`GameComponent.Update` 定义在 `Components/Body.cs:128-141`——先处理自身 `AnimationQueue`，再按 `Children` 顺序递归调用未标 `DontUpdate` 的子组件；`Physics.Update` 先 `base.Update`（即先更新子组件 `Creature`/`DwarfAI`），再执行自身的固定子步物理（`Physics.cs:109-111`）。因此在同一帧内，一个矮人的 AI 决策先于它这一帧的物理位移结算。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
绝大多数只需加 JSON：
- 新方块：在 `DwarfCorpContent/World/Voxels/` 放 `<Name>.json`（字段见 `VoxelType.cs:22-68`），`Library.GetVoxelType(name)` 自动加载并分配 ID（`VoxelLibrary.cs:73-110`）。
- 新群系：`World/Biomes/*.json`（`BiomeData` 字段如 `SoilLayer/SubsurfaceLayers/GrassDecal/Vegetation`，`Grassland.json` 为样例）；生成器按 `GetBiomeForConditions` 选群系（`OverworldGenerator.cs:233-237`）。
- 新物种/职业/生物：`World/Species/<name>.json`、`World/Classes/<name>.json`（`CreatureClass` 字段 `Actions/Levels/Weapons/StartingEquipment`）；实体工厂在 `Entities/` 的 C# 中加 `[EntityFactory("Name")]` 方法（`EntityFactory.cs:35-46`），或由 mod 的 .cs 提供（`ModCompiler.cs:13-70`）。
- 新物品/资源：`World/ResourceItems/*.json`（`ResourceType`）；组合产物加 `[MetaResourceFactory("…")]` 静态方法（`ResourceLibrary.cs:106-197`）。
- 新建筑（房间）：`World/Rooms/*.json`（`ZoneType` 含 `RequiredResources`、`Outline` 等，`Zone.cs:222-249`、`BuildZoneOrder.cs:48-56`）；逻辑子类可继承 `Stockpile/Zone` 并用 `[ZoneFactory("…")]` 注册（`Stockpile.cs:20-24`）。
- 新事件：`World/Events/<name>.json`（含 `$type`，如 `SendTradeEnvoy.json`）映射到 `World/Events/*Event.cs` 子类；调度器按 `Likelihood/Difficulty/AllowedTime/CooldownHours` 抽取（`Scheduler.cs:82-119`）。
- 新任务/行为：在 `TaskManagement/Tasks` 或 `LeafActs` 新增 `Task`/`Act` 子类并在触发处 `AddTask`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以矮人挖矿为例：`DwarfAI.Update`（每帧）→ `DeleteBadTasks` 清除失效 → `PreEmptTasks`（每 4 真实秒）检查更高优先级任务 → 需求检查（火/血/精力/饥饿/欠薪/无聊）→ `CurrentTask` 为空则 `GetEasiestTask(Tasks)` → `TaskManager.GetBestTask(this)` → 选中 `KillVoxelTask` → `CreatureAI.ChangeTask` 调 `task.CreateScript(Creature)` 得 Act 树 → 每帧 `currentAct.Tick()`（`DwarfAI.cs:399-455`）；Act 树里 `PlanAct` 异步寻路（`PlanService` → `AStarPlanner.FindPath` → `CreatureMovement.GetMoveActions`），成功后 `FollowPathAct` 沿 `MoveAction` 逐步 `yield` 移动；到达后 `KillVoxelAct` 播放挥镐、按 `BaseDigSpeed` 扣 `VoxelHealth`（`VoxelHandle.Type.StartingHealth` 起算），扣到 0 时把体素类型设为空，`VoxelHandle.OnTypeSet`（`VoxelHandle.cs:387-456`）触发光照/揭示/事件；`KillVoxelTask.IsComplete` 变真后 `TaskManager.Update` 移除任务并 `OnDequeued` 清标记（`TaskManager.cs:122-133`）。感知侧：`EnemySensor` 把附近敌人回调入 `Faction.Threats`（`CreatureAI.cs:147-158`），`DwarfAI` 每秒 `OrderEnemyAttack` 转成 `KillEntityTask`（`:357, 503-517`）；`FightOrFlight` 由血量/敌方伤害/敌我数量决定战或逃（`:608-651`）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`ComponentManager.Components: Dictionary<uint, GameComponent>`（`ComponentManager.cs:31`），ID 单调递增；每个实体是树，根通常是 `Physics` 或夹具组件（`Dwarf.cs:20-38`）。索引：`VoxelChunk.Components` 与 `RootEntities` 两个 `HashSet<GameComponent>`（`VoxelChunk.cs:27-28`），在包围盒变化时由 `WorldManager.AddGameObject/RemoveGameObject/AddRootGameObject/RemoveRootGameObject` 维护（`WorldManager-OctTree.cs:11-82`），用于视锥/包围盒/碰撞查询（`WorldManager-OctTree.cs:84-140`）。查找：按 ID `FindComponent`（`ComponentManager.cs:322-328`）、按类型 `GetRoot().GetComponent<T>()`、按标签 `EnumerateAll().OfType<T>()` 或 `Faction.FindNearestItemWithTags`（`Faction.cs:124-152`）。销毁：`component.Die()` 置 Dead 标志并触发 `OnDestroyed` 事件（`Zone.cs:113-116`），`ComponentManager.RemoveComponent` 入延迟队列、帧末 `RemoveComponentImmediate` 递归移除子组件并通知各 `EngineModule.ComponentDestroyed`（`ComponentManager.cs:199-226, 292-308`）；`WorldManager.Update`/`Faction.Update` 周期清理死实体引用（`Faction.cs:52-58`），`Zone.Update` 清死 `ZoneBodies`（`Zone.cs:251-254`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：`PlanService` 请求池（2 线程）→ `AStarPlanner.Path`（`AStarPlanner.cs:168-360`）：闭集 `HashSet<MoveState>`、开集 `PriorityQueue<MoveState>`、`cameFrom`/`gScore` 字典；每扩展一次调 `mover.GetMoveActions` 取 3×3×3 邻域内的可行边（`CreatureMovement.cs:321-421`），边代价 `GetDistance`=欧氏距离²×动作成本+动作成本（`:713-719`）；`weight` 加权（`PlanAct` 每次随机 1–3，`PlanAct.cs:55`）；最多 `MaxExpansions=10000`、等待超时 4 次（`PlanAct.cs:49, 53`）；每 10 次扩展检查订阅是否仍有效以取消（`AStarPlanner.cs:255-261`）。空间查询：以区块为桶，先由 `GlobalVoxelCoordinate.FromVector3` 求出覆盖的区块范围，仅遍历这些区块的 `HashSet`（`WorldManager-OctTree.cs:84-140`）；`WorldManager.EnumerateIntersectingObjects(frustum, filter)` 用于每帧渲染收集（`WorldRenderer.cs:290-292`）。缓存：`Cover` 了 `SliceCache`（网格）与 `VoxelHandle` 的块/下标缓存；寻路结果不跨任务缓存（每次重新规划）[推断：`PlanAct` 每次 Run 重置 Path 为 null，`PlanAct.cs:169-172`]。

**(7) 世界如何生成、随机性/种子如何管理？**
两阶段见 §3.1。随机性：`Overworld.Create` 以 `r.Name.GetHashCode()` 作 `Seed`（`Overworld.cs:41-55`）；`OverworldGenerator.Random = new Random(Overworld.Seed)`（`OverworldGenerator.cs:38`），用于火山/侵蚀起点/文明落子/群系等；`OverworldMap.heightNoise.Seed = Overworld.Seed`（`:167`）；体素生成 `ChunkGeneratorSettings(MathFunctions.Random.Next(), 0.02f, Overworld)`（`WorldManager-Loading.cs:360`）——体素层的噪声种子来自全局 `MathFunctions.Random`，**不随 Overworld.Seed 固定**，因此同一个 Overworld 名称重新开局时体素洞穴/矿脉可能不同[推断]；`new Random(voxelType.ID)` 作为矿脉噪声偏移种子以稳定每种矿形态（`GenerateOres.cs:49`）。选择/命名随机走全局 `MathFunctions.Random`，`Dwarf` 有 `RandomSeed` 用于性格与外观（`CreatureStats.cs:113`；`CreatureAI.cs:781-783`）。没有种子快照/回放系统。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：Overworld 宏观文件（`NewOverworldFile`，`WorldManager-Saving.cs:35-36`）、`Metadata.json`（版本、时间、`RendererSettings`、相机、公司等）、`World.json`（`PlayData`：全部 `ShouldSerialize` 组件树与根 ID、`TaskManager` 及其 `Tasks`、`PersistentData`（Zones/Designations/SelectedMinions/NewArrivals/Cached*）、`Factions`、`Stats`、`ConversationMemory`、`TutorialSaveData`）、每区块 `Chunks/X_Y_Z.chunk`（五个体素数组 + 三张 ID 名字表）、以及 `screenshot.png`、`WorldManager` 重新创建 `ChunkManager`、`ComponentManager`、`TaskManager`、`PlanService` 并重建 `PlanSubscriber`（`CreatureAI.OnDeserialize`，`CreatureAI.cs:47-51`）。一致性：`ComponentManager.GetSaveData` 只序列化 `ShouldSerialize` 组件并写 `SerializableChildren`（`ComponentManager.cs:57-72, 61-72`），反序列化时按 ID 重建父子（`GameComponent.PostSerialization`，`GameComponent.cs:67-72`）；`SaveGame.WriteFile` 写完 Metadata 与 World 后再继续；版本仅 `Program.Version`/`CompatibleVersions` 白名单（`WorldManager-Loading.cs:106-107`）；内容迁移靠 `ChunkFile.Remap` 按名映射（`ChunkFile.cs:54-71`）。未覆盖/风险：正在执行的 Act 不序列化（`Enumerator` `[JsonIgnore]`），读档后由 `currentTask.CreateScript` 重建（`DwarfAI.cs:406-418`）；`TaskManager.AddTask` 用 Name 去重；`MaxLiveChunks` 丢弃的 GPU 缓存在读档后按需重建。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
证据显示作者主要担心三类：
- **体素网格重建**：用 `SliceCache[16]` 切片缓存 + 邻区块边界失效（`VoxelHandle.cs:463-507`）、只重建 `Visible` 区块、`MaxLiveChunks=10` 淘汰（`ChunkManager.cs:177-192`）、单独重建线程（`:147-211`）、`ChunkUpdate` 每 0.1 游戏秒 1 区块的草更新（`ChunkManager.cs:98, 232-246`）。但每体素扫描 Designation 仍是热点（见 §12-7）。
- **任务与寻路**：`TaskManager.Update` 每帧只巡检 2048 条（`TaskManager.cs:110-136`）；`GetBestTask` 线性扫描但在 `DwarfAI` 只在无任务时调用（`DwarfAI.cs:514-517`）；寻路面下放到 2 线程池并允许取消与 `weight` 权宜（`PlanService.cs:75`；`AStarPlanner.cs:255-261, 343`）。
- **实体与渲染**：`ComponentManager.Update` 只更新相机附近 128 格内根实体（`ComponentManager.cs:253-265`）；`Physics` 低速休眠 5 秒（`Physics.cs:130-155`）；实例化渲染合批（`FixedInstanceArray.cs:204-214, 289-304`）；动态光只取最近 15 盏（`WorldRenderer.cs:237-267`）；`Drawer3D`/`Drawer2D` 队列化绘制；`PerformanceMonitor` 指标（`GameStateManager.cs:73-84` 控制台 STATS）。
- **水**：独立线程自适应频率 + `LiquidPresent[y]==0` 跳过空切片（`WaterManager.cs:142-160`），但 `UpdateWater` 每次遍历**所有**区块（`:147`）且每次 `RebuildLiquids`，大世界时是隐性 O(世界体积) 成本。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
- **纯数据**：新增 JSON（方块/物品/群系/事件/房间）即可进入内容库，无需改 C#（见 (3)）。
- **事件导演**：`World/Events/*Event.cs` 继承 `ScheduledEvent` 覆盖 `Trigger/Update/Deactivate/ShouldKeep`（`ScheduledEvent.cs:193-222`），配 JSON `$type` 即被 `Scheduler` 抽取，可做"上帝降灾/赐福"事件；`Event` 基类已有 `GetSpawnLocation/GetFaction` 辅助（`:146-190`）。
- **mod 钩子**：`[EntityFactory]` 生成新实体、`[UpdateSystemFactory]`（`EngineModule`）每帧系统、`[ContextCommand]` 右键命令（`PlayState-Input.cs:100-121`）；内置 `GodMenu`/`GodModeTool` 已演示"工具模式"（`PlayState-Input.cs:262-271`；`Player/Tools/GodModeTool.cs`）。
- **任务/行为**：新增 `Task` 子类 + `Act` 树，挂到 `World.TaskManager.AddTask` 或 `CreatureAI.AssignTask`，利用 `Task.Priority` 抢占现有工作。
- **最小侵入的"神迹"**：在 `UpdateSystems` 里注册一个每帧模块，直接改 `VoxelHandle.Type`/`Liquid`/`Creature.Stats`/`Faction.Economy.Funds` 并 `World.MakeAnnouncement`；或加一个 `ScheduledEvent` 子类调用同一批 API。注意 `WorldManager.UpdateSystems` 里异常被吞（`WorldManager.cs:227-231`），给系统加日志。

## 16. 精读补充：具体机制与代码级发现

以下为二次精读（`CreatureMovement.cs` 全文、`Physics.cs` 全文、`VoxelListPrimitive.cs` 全文、`Stockpile.cs` 全文、`PlayState-Input.cs` 1–330、`GameStateManager.cs`、`Dwarf.cs` 90–196、`GameSettings.cs` 全文）得到的细节，供实现时对照。

### 16.1 移动动作的生成规则（`Components/AI/CreatureMovement.cs:321-880`）

- **上下文四元组**：`inWater = LiquidLevel > inWaterThreshold(5)`；`standingOnGround = 下方非空`；`topCovered = 上方非空`；`hasNeighbors = 水平 8 邻中有实心`（`HasNeighbors`，`:300-311`）。这些决定可生成的边集合（`:337-341`）。
- **生成后统一校验**（`:365-420`）：目标体素必须 `(Dig || 载具状态 || 空 || 含液体)`；再对 `Storage.NeighborObjects` 中与目标包围盒相交的对象：若是 `Door` 且门所属派系与自身政治关系为 `Hateful`，且会 `DestroyObject`，则生成一条 `MoveType.DestroyObject` 边并**阻塞**普通移动；否则若 `LiquidType != Lava` 才放行。即寻路本身就知道"敌对的门可破门通过，岩浆格不可进"。
- **传送**：仅当 `Can(MoveType.Teleport)` 时，对 `teleportObjects` 中距离平方 `< TeleportDistanceSquared` 的对象生成 `Teleport` 边（`:347-360`）。矮人默认开启该能力（`Dwarf.cs:47-52`）。
- **轨道车**：若当前在轨（`VehicleType == Rail`），只生成 `ExitVehicle` 与沿 `RailHelper.EnumerateForwardNetworkConnections` 的 `RideVehicle` 边后 `yield break`（`:434-477`）。
- **梯子/电梯**：`CanClimb` 时，若当前体素里有 `Tags.Contains("Climbable")` 的对象，生成向上（与不在地面时向下）的 `Climb` 边（`:487-517`）；`RideVehicle` 能力同时开关电梯：对同高程的活跃 `ElevatorShaft`，遍历其所有出口生成 `RideElevator`，`CostMultiplier = elevator.GetQueueSize() + 1.0f`（`:550-573`）——**把排队人数计入代价**，是很少见的寻路细节。
- **飞行**：`CanFly && !inWater` 时枚举整个 3×3×3 邻域的空格生成 `Fly` 边（`:579-603`）。
- **下落**：不在地面且不在水，生成向下一格的 `Fall`（`:605-617`）。
- **爬墙**：`CanClimbWalls && !topCovered` 时，从水平四邻找一面实心墙作为 `ActionVoxel`，生成向上/向下的 `ClimbWalls`（`:620-660`）。
- **行走/游泳**：`(CanWalk && standingOnGround) || (CanSwim && inWater)` 时生成四邻 `Walk/Swim`；**仅当 `hasNeighbors == false`（周围没有实心阻挡）时**才额外生成四个对角 8 邻边（`:664-756`）。这条规则避免斜穿墙角。
- **跳跃**：`!topCovered && (standingOnGround || 水中可游 || isClimbing)` 时，对 8 个水平方向：若**同层**邻格是实心（即台阶），则生成跳到其**上方一层**的 `Jump` 边（`Diff=(dx,2,dz)`，`:761-795`）。`HighJump` 的代码被注释掉（`:773-782`）。跳跃只支持"上一格台阶"，不支持原地跳或跳远。
- **挖掘边被整体注释**：`CanDig` 分支 `/* … */`（`:797-869+`）。因此在当前版本里 A* **不会**生成 `MoveType.Dig` 边；`MoveType.Dig` 的 `Cost=50000` 配置（`:81-88`）与 `Dwarf.java` 式能力设置仍在，但寻路不会用——矮人的挖掘完全由 `KillVoxelTask` 驱动的 `DigAct/KillVoxelAct` 完成。迁移时应决定是"把挖掘纳入寻路"（代价高、路径可能穿墙破坏玩家建筑）还是"只作为任务"——DwarfCorp 明确选了后者且在代码里留下了被否的路线。

### 16.2 物理步进与碰撞（`Components/Physics/Physics.cs:120-297, 338-540`）

- 每帧取 `dt = ElapsedGameTime.TotalSeconds`；`velocityLength = max(|Velocity|, 1)`；`numTimesteps = min(5, max((int)(dt/FixedDT), 1))`；然后循环 `numTimesteps * velocityLength` 次：`Move(FixedDT / velocityLength)` → 重新取 `CurrentVoxel`（变了就置 `queryNeighborhood`）→ `HandleCollisions` → 出界则反弹/死亡 → 夹紧到世界包围盒 → `|Vy|<0.1` 时施加 `Friction` → `ApplyForce(Gravity, FixedDT/velocityLength)` → 阻尼 `Velocity += (-Velocity*(1-LinearDamping))*FixedDT`。`Dwarf` 的 `LinearDamping=0.999`、`Gravity=(0,-10,0)`（`Dwarf.cs:20-21`）。
- 若身体中心落在实心体素内部，走备用的梯度解法 `ResolveTerrainCollisionGradientMethod`：以体素中心方向的反向梯度 + 速度 + 曼哈顿邻居空/实符号之和，每次推 `localGradient * 0.01f`（`Physics.cs:412-433`），注释称"比盒碰撞便宜且问题更少，只在边缘有效"。
- 盒碰撞用分离轴（SAT）求最小平移向量 MTV：三轴 `TestAxisStatic` 取重叠较小的方向，`Penetration = sqrt(mtvDistance) * 1.001`（`:443-539`），然后把位置推 `NEnter * Penetration * 0.5`，并施加法向冲量 `dot(V,-N)*N*60*dt` 与摩擦（`Collide`，`:338-364`）。这是完整的"体素网格 AABB 角色控制器"的自写版本。
- 液体中每帧 `CheckLiquids`：`LiquidLevel > 5` 时给向上 `25` 的浮力并把速度压到 `(0.9x, 0.5y, 0.9z)`、标记 `IsInLiquid`（`:299-314`），并触发 `splat` 粒子。
- 旋转：`OrientMode.RotateY` 用 `atan2(Vx, -Vz)` 求朝向并用 `Quaternion.Slerp(…, 0.1f)` 平滑（`:268-287`）；`LookAt` 用于弹道/抛射物。

### 16.3 旧网格器的光照/探索/草边缘细节（`World/Voxels/VoxelListPrimitive.cs`）

- `BuildVoxelGeometry`：先画 Designation（`BuildDesignationGeometry`），再 `if (IsExplored && IsEmpty) return; if (!IsExplored && Sunlight) return;`——即**未被探索但被阳光照到的体素不建网格**（战争迷雾外太空），已探索的空体素不建；未探索且无阳光的仍建（被"未探索邻格"染黑）（`:289-316`）。
- **顶点光照缓存**：`BuildVoxelFaceGeometry` 用 `GetCacheKey(V, voxelVertex)`（按顶点三向位偏移到相邻体素坐标，`GetCacheKey` `:258-272`）查 `Cache.LightCache`，未命中则 `CalculateVertexLight(V, voxelVertex, Chunk.Manager)` 缓存（`:417-431`）；`Cache` 每次 `InitializeFromChunk` 新建、按切片复用（`:188-189, 202`）。
- **四边翻转平滑 AO**：若对角顶点环境光之和 `Ambient[0]+Ambient[2] > Ambient[1]+Ambient[3]`，改用 `Primitive.FlippedIndexes`，用对角线剖分来平滑明暗渐变（`:449-459, 649-657, 872-880`）。
- **顶面**：`BuildVoxelTopFaceGeometry` 先判 `IsFaceVisible(Top)`，计算"4 个顶点中有几个邻接已探索体素"（`exploredVerts`，用了 `EnumerateVertexNeighbors2D` 与 `ExploredCache`）；`exploredVerts != 0` 才画顶面（基础贴图固定 UV 索引 `UVs.Uvs[11]`，`baseUVBounds` 内缩 0.001 防渗色），并追加草 `BuildGrassFringeGeometry`（`V.GrassType != 0`）与贴花 `BuildDecalGeometry`（`V.DecalType != 0`）；否则画"纯黑探索遮罩面"（若 `!HideSliceTop`）（`:462-599`）。代码注释自问："Apparently being unexplored hides all grass and decals. Is that the behavior we actually want?"（`:574`）。
- **草边缘（fringe）**：对四个方向，当邻格无遮挡（`!neighbor.Valid || aboveNeighbor 为空`）时画水平 fringe（用 `FringeIndicies` 重排 4 顶点，外扩 0.5 格，`slopeTweak.Y` 为 -0.5 或 +0.125 以贴合坡道）；若邻格被上方方块挡住则画竖直 fringe（抬高 0.5 格并内缩 0.05）；用 `FringePrecedence` 解决两格草纹理相邻时谁画边缘（`:660-842`）；随后处理 4 个对角角落（`:777-841`）。这是一套纯 CPU 的"风格化体素质感"管线，解释了为什么旧网格器有 920 行。

### 16.4 仓库与区域（`World/Zones/Stockpile.cs`、`Zone.cs`）

- `Stockpile` 字段：`ResourceCapacity`（=体素数×`ResourcesPerVoxel=32`，`RecalculateMaxResources` `:289-294`）、`Resources: ResourceSet`、`BlacklistResources`（默认 `Corpse/Money`，`:51-55`）、`WhitelistResources`、`Boxes: List<GameComponent>`（视觉木箱）；`IsAllowed(type)` 的白/黑名单逻辑（`:63-80`）。
- 视觉：`HandleBoxes`（每帧由 `Update` 调）令 `numBoxes = clamp(Resources.TotalCount / 32, 1, Voxels.Count)`，总数为 0 时 0；少了按 `Voxels[i]` 位置 `EntityFactory.CreateEntity("Crate")` 并 `AddBody` + 下落缓动，多了 `KillBox` 播下沉缓动后 `Die`（`:108-147`）。`SpiralVoxels` 从区域中心按"右转优先"的螺旋把区域体素排成摆放顺序（遇空洞则回退原列表并补齐遗漏，`:191-248`），每次 `AddVoxel` 重算（`:296-301`）。
- `Update`：`HandleStockpilesTimer`（5.5 **真实**秒）检查黑名单物品仍在库存则创建 `TransferResourcesTask` 移出（避免重复任务），再 `HandleBoxes`（`:33, 315-336`）；`Destroy` 把库存资源实体化成地面 `ResourceEntity` 堆并逐个递减 `CachedResourceTagCounts`（`:264-287`）。
- `Zone` 基类：`Voxels: List<VoxelHandle>`、`ZoneBodies: List<GameComponent>`、`IsBuilt`、`TypeName`；`OnBuilt` 在区域四角与四边写 `zone-nw/ne/sw/s/e/w/n/s` 贴花（`Zone.cs:222-249`）；`Destroy` 先杀 `ZoneBodies` 再清体素贴花并 `RemoveVoxel`（`:118-141`）；`WorldManager.OnVoxelDestroyed` 会在体素被移除时通知每个已建 `Zone.RemoveVoxel`（`WorldManager.cs:366-387`）。`BuildZoneOrder` 是建造订单：`ToBuild`、`PutResources: ResourceSet`、`VoxelOrders`、`WorkObjects`、`BuildProgress`、`ResourcesReservedFor`；`MeetsBuildRequirements` 对每种 `RequiredResources` 要求 `max((int)(count*VoxelOrders.Count*0.25), 1)` 个对应标签材料（`BuildZoneOrder.cs:48-56`）。

### 16.5 矮人组件逐帧更新与状态修正（`Entities/Dwarves/Dwarf.cs:147-194`）

- `Dwarf.Update` 每帧**移除再重建**名为 `"status"` 的 `StatAdjustment`：`Stats.FindAdjustment("status")` → `RemoveStatAdjustment("status")` → `Reset()` → 按状态填负值（精力不满：力量/智力/敏捷各 -2；饥饿：智力/敏捷各 -1）→ `if (!IsAllZero) Stats.AddStatAdjustment(statAdjustments)`（`:155-191`）。这实现了"状态→临时属性减益"的动态叠加，但每帧 `List.RemoveAll` + `Add` 会产生 GC 压力[推断]，更好的做法是原地改值。
- 饥饿：未睡时 `Hunger.CurrentValue -= dt * Stats.HungerGrowth`（`HungerGrowth=Size*0.025`，`CreatureStats.cs:69`）；睡着时回血 `+0.2/s`；`Health.CurrentValue = (Hp - MinHealth)/(MaxHealth - MinHealth)`（`:161-166`）。饥饿归零后每次以**真实时间** `(DateTime.Now - LastHungerDamageTime).TotalSeconds > HungerDamageRate (10s)` 扣血（`:183-187`）——注意用 `DateTime.Now` 而非游戏时间：暂停或低倍速时仍会扣血[推断，`Update` 在暂停时不调用，但高倍速时仍按真实秒]，也是应避免的模式。

### 16.6 输入与状态机细节（`PlayState-Input.cs:36-330`、`GameStateManager.cs`）

- `PlayState.Update` 通过 `DwarfGame.GumInput.FireActions(Gui, …)` 把 GUI 事件转为游戏动作：左键单击双击阈值 0.25 真实秒内双击 → 相机 `ZoomTo(CursorLightPos)`（`:86-96`）；右键：`ComponentManager.FindRootBodiesInsideScreenRectangle(new Rectangle(x,y,1,1))`（读 SelectionBuffer）→ 过滤 `ContextCommands.Where(c => c.CanBeAppliedTo(body, World))` → 弹出 `ContextMenu`（`:98-122`）；`Ctrl/Shift+0..9` 存取相机快照（位置/目标/视图矩阵/切片层）（`:128-153`）；`Esc` 多级回退（取消教程 → 关面板 → 回"选择单位"工具 → 关暂停菜单 → 开暂停菜单）（`:160-177`）；`Pause` 键切换 `World.Paused` 并同步 `GameSpeedControls.Pause/Resume`，`TimeForward/TimeBackward` 加减速度（`:226-244`）；`SliceSelected` 把切片层设为鼠标体素 `Y+1`（进入"切面视图"），`Ctrl` 还原 `rememberedViewValue`；`Unslice` 恢复全高（`:282-302`）；长按上下键每 0.5 真实秒降/升一层（`:337-358`）。
- `GameStateManager`：`StateStack` 采用 `Insert(0)` 作为栈顶；`PushState` 立即 `OnEnter`；`PopState` 调 `OnPopped` 并让新的栈顶 `OnEnter`；`Update` 用 `NextState` 延迟一帧切换并通知 `CurrentState.OnCovered()`（`:18-71`）；`Render` 从栈底到栈顶遍历，`RenderUnderneath` 或栈顶/当前态才画（`:88-103`）——这让暂停菜单/读档可见于 `PlayState` 之上。
- `GameSettings.Load` 反序列化后遍历字段上的 `AutoResetFloat/Bool` 特性，把设计者不希望被玩家存档永久改掉的字段强制回默认（`GameSettings.cs:301-371`），并在 `ConsoleCommandHandler` 中提供 `SHOW/LIST/SET/SAVESETTINGS` 控制台命令（`:373-429`）。这是一种轻量的"调试可改、重启复位"的开关设计。
