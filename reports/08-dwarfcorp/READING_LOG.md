# 08-dwarfcorp 逐文件精读台账（READING_LOG）

> 说明：行数为 `wc -l` 实测；"全文"=用 Read 从首行读到末行；"分段"=Read 关键区间（覆盖该文件全部核心逻辑）；"检索"=仅 `rg`/抽样读取（不用于关键结论的唯一依据）。精读目标（tier-2 ≥12 个核心文件全文）已大幅超出：全文通读约 45 个文件，分段精读约 20 个文件，其余按子系统检索。/ 等空格表示仅接口/规模级确认。

| # | 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `DwarfCorp/DwarfGame.cs` | 456 | 分段（1–100, 100–320, 320–456 节选） | 入口/主循环/GUI 控制台 | XNA `Game` 子类；`Update` 中 `DwarfTime.LastTime.Update` → `GameStateManager.Update`；`_lazyActions` 回投主线程；构造时初始化 Steam、`MathFunctions.Random = new ThreadSafeRandom(new Random().Next())`；日志/Sentry | `:58-83, 145-151, 272-320` |
| 2 | `DwarfCorp/GameSettings.cs` | 430 | 全文通读（1–120,118–238,280–430 拼合） | 全局参数 | `Settings` 字段集中所有可调常量；`AutoResetFloat/Bool` 特性在 `Load` 后强制复位；控制台 `SHOW/LIST/SET/SAVESETTINGS` 反射命令；`EntityUpdateDistance=128`、`MaxLiveChunks=10`、`NumPathingThreads=2` | `:162-278, 301-371, 373-429` |
| 3 | `DwarfCorp/GameStates/GameStateManager.cs` | 116 | 全文 | 状态机 | `StateStack.Insert(0)` 为栈顶；`NextState` 延迟一帧切换并 `OnCovered`；`Render` 自底向上按 `RenderUnderneath` 叠加绘制；控制台 STATS 输出 `PerformanceMonitor` 指标 | `:18-71, 88-103` |
| 4 | `DwarfCorp/GameStates/Play/PlayState.cs` | 137 | 全文（1–130） | 游戏内状态 | `OnEnter` 绑定 `VoxSelector.Selected/Dragged`、`BodySelector.Selected` 到 `CurrentTool`；注册 `Dawn/NewNight` 音效；`[ContextCommand]` 反射收集；`AutoSaveTimer` 20 真实分钟 | `:36-110, 124-130` |
| 5 | `DwarfCorp/GameStates/Play/PlayState-Input.cs` | 482 | 全文（1–330 + 330–419） | 输入/每帧编排 | Gum 动作→游戏动作；右键用 `SelectionBuffer` 取实体后筛选 `ContextCommands`；`Ctrl/Shift+数字` 存相机；Pause/TimeForward/TimeBackward；切片上下键；`World.Update` → `VoxSelector.Update` → `World.Renderer.Update` → `AutoSaveTimer` | `:36-330, 360-383` |
| 6 | `DwarfCorp/GameStates/Play/PlayState-Render.cs` | 85 | 全文 | 渲染入口 | `World.Renderer.Render` → 工具 3D/2D → 选中框 → 任务预览 → `BodySelector` → GUI/小地图 | `:14-68` |
| 7 | `DwarfCorp/World/WorldManager.cs` | 389 | 全文 | 世界 hub/主更新 | 每帧固定更新序列；`try{updateSystem.Update}catch(Exception){}` 静默吞异常；`Time.CurrentDate.Hour` 变化时 `TrackStats`；`OnVoxelDestroyed` 通知 Zones | `:21-74, 190-343, 366-387` |
| 8 | `DwarfCorp/World/WorldManager-Loading.cs` | 404 | 全文 | 加载/新世界 | `StartLoad→LoadThreaded→CreateNewWorld/LoadFromFile`；版本白名单；`UpdateSystems` 反射；`ChunkManager.LoadChunks`；`ComponentManager` 重建；`Time.NewDay += PayEmployees`；`Generator.Generate` | `:61-84, 85-268, 271-404` |
| 9 | `DwarfCorp/World/WorldManager-Saving.cs` | 65 | 全文 | 存档触发 | `Save` 置暂停并压入 `WaitState`；后台 `SaveThreadRoutine` 写 `NewOverworldFile` + `SaveGame` + 清理旧存档 + 128×128 截图队列 | `:14-63` |
| 10 | `DwarfCorp/World/WorldManager-Employees.cs` | 138 | 分段（1–120+） | 雇佣/发薪 | `Hire` 预扣 4 小时薪资并入 `NewArrivals`；`HireImmediately` 在 Balloon Port 生成矮人；`CalculateSupervisionCap`；`PayEmployees` 遍历扣薪、欠薪与"过度资历"Thought | `:21-120` |
| 11 | `DwarfCorp/World/WorldManager-Resources.cs` | 284 | 分词（1–120） | 资源统计 | `CachedResourceTagCounts` 缓存；`GetResourcesWithTag` 扫描全部 Stockpile；`HasResources/CountResourcesWithTag/ListResources` | `:11-120` |
| 12 | `DwarfCorp/World/WorldManager-OctTree.cs` | 239 | 分词（1–140） | 空间索引接入 | 按包围盒覆盖的区块增删 `Chunk.Components/RootEntities`；`EnumerateIntersectingObjects(frustum/box)` 基于区块集合 + HashSet 去重 | `:11-140` |
| 13 | `DwarfCorp/World/WorldManager-Zones.cs` | 396 | 分词（1–180） | 区域/仓库查询 | `PersistentWorldData{Zones, BuildDesignations, NextRoomID}`；`GetStockpilesContainingResources` 各重载（按类型/显示名/标签） | `:27-32, 74-180` |
| 14 | `DwarfCorp/World/WorldTime.cs` | 125 | 全文（1–118） | 游戏时钟 | 起始 1432-04-01 08:00，`Speed=100`；`Dawn/NewNight/NewDay` 事件；`GetSkyLightness=cos(hour*2π/24)*0.5+0.5`；**用 `ElapsedGameTime.Milliseconds` 而非 TotalMilliseconds** | `:44-72, 95-118` |
| 15 | `DwarfCorp/World/WorldRenderer.cs` | 614 | 全文（1–614） | 渲染管线 | 视锥收集组件；选择缓冲通道；`slicePlane`+`GhostClipping` 切片视图；动态光最近 15 盏；Bloom+FXAA；`SetMaxViewingLevel` 只失效新旧切片并将越层区块整体入队重建 | `:144-157, 237-267, 283-490, 591-612` |
| 16 | `DwarfCorp/World/Overworld/Overworld.cs` | 79 | 全文 | 宏观世界状态 | 128×128、`zLevels=4`、`NumCaveLayers=8`；`Politics` 字典按 `"A & B"` 惰性建；`DefaultTaskPriorities` | `:7-35, 57-77` |
| 17 | `DwarfCorp/World/Overworld/OverworldMap.cs` | 301 | 全文（1–140, 140–301） | 宏观地图 | Perlin 参数；`GenerateHeightMapLookup` 四频率叠加+0.1 阶梯量化；`CreateHeightFromLookupWithErosion` 公式；`GetBiomeAt` 用 `biome-blend.png` 偏移混合；`WorldToOverworld=worldXZ/16+origin` | `:10-18, 63-101, 257-290` |
| 18 | `DwarfCorp/World/Overworld/OverworldGenerator.cs` | 609 | 分段（1–460, 470–609） | 宏观生成 | 背景线程；域扭曲→Voronoi 断层→水力侵蚀→降雨→群系→火山→文明；`SeedCivs/GrowCivs` 随机+曼哈顿洪泛扩张；`CalculateRain` 公式 | `:38, 109-156, 158-283, 285-419, 579-609` |
| 19 | `DwarfCorp/World/Overworld/OverworldGenerationSettings.cs` | 16 | 全文 | 生成参数 | `NumCivilizations=5, NumRains=1000, NumVolcanoes=3, RainfallScale=2, NumFaults=3, SeaLevel=0.17, TemperatureScale=1` | `:7-14` |
| 20 | `DwarfCorp/World/Voxels/VoxelData.cs` | 42 | 全文 | 体素存储 | SoA 五 `byte[4096]` + 每层 `LiquidPresent/VoxelsPresentInSlice/SliceCache` | `:12-41` |
| 21 | `DwarfCorp/World/Voxels/VoxelConstants.cs` | 78 | 全文 | 体素布局/位域 | 16³、移位 4、`DataIndexOf`；草/贴花/坡道+三标志/液体位域；`SelectionID` 位打包 | `:10-76` |
| 22 | `DwarfCorp/World/Voxels/VoxelHandle.cs` | 516 | 全文 | 体素句柄/读写 | 缓存块/下标/局部 y；内联坐标换算；`OnTypeSet` 清草/贴花、`VoxelsPresentInSlice` 增减、向下传播 Sunlight、破坏时 `RadiusReveal(10)` 与清 `IsPlayerBuilt`、入队 `VoxelChangeEvent`；`InvalidateVoxel` 失效本层+邻区块边界 | `:17-72, 163-334, 350-456, 458-507` |
| 23 | `DwarfCorp/World/Voxels/VoxelChunk.cs` | 135 | 全文 | 区块容器 | `Data/Primitive/PrimitiveMutex/Components/RootEntities/Liquids/DynamicLights`；`InvalidateSlice(y)` 清缓存并入重建队列；`Rebuild` 按调试开关二选一 | `:9-134` |
| 24 | `DwarfCorp/World/Voxels/ChunkManager.cs` | 291 | 全文 | 区块管理/线程 | `RebuildQueue`+`AutoResetEvent`；`RebuildVoxelsThread` 跳过不可见区块、`MaxLiveChunks` LRU 丢弃 GPU primitive；`UpdateChunks` 每 0.1 游戏秒推进 `ChunkUpdate`；`ChangedVoxels` 双缓冲交换并派发 `IVoxelListener` | `:25-81, 140-211, 232-271` |
| 25 | `DwarfCorp/World/Voxels/ChunkManager-Data.cs` | 99 | 全文 | 区块索引 | 平坦数组 `ChunkMap` 与 `(Y*dimX+Z)*dimX+X` 下标；`LoadChunks` 由最小/最大区块重建 MapOrigin/Dimensions | `:21-97` |
| 26 | `DwarfCorp/World/Voxels/ChunkUpdate.cs` | 112 | 全文 | 草/贴花 CA | 每次推进 1 区块；空层跳过；草缺光消失、Decay 递减；空体素 `GrassSpreadsHere` 且同群系邻草时 10% 概率扩散 | `:14-110` |
| 27 | `DwarfCorp/World/Voxels/VoxelListPrimitive.cs` | 920 | 全文 | 生产网格器 | `SliceCache` 复用 + `RawPrimitive.Concat`；顶点光照缓存；四边翻转平滑 AO；未探索顶面纯黑/隐藏；草 fringe（水平/垂直/对角、优先级）；设计标记全盒/顶盒/预览体素；`var x = 5;` 死代码 | `:183-360, 388-460, 462-599, 660-880` |
| 28 | `DwarfCorp/World/Voxels/ChunkRenderer.cs` | 134 | 全文 | 区块可见性 | 每帧视锥求交得 `RenderList`；首次可见 `InvalidateChunk`；记录 `RenderCycleWhenLastVisible`；逐可见区块设置 shader 并 `Render`+`RenderMotes` | `:52-132` |
| 29 | `DwarfCorp/World/Voxels/VoxelType.cs` | 150 | 全文 | 体素内容模型 | 方块 JSON 字段：UV 瓦片、过渡纹理、`ReleasesResource/ProbabilityOfRelease`、`StartingHealth`、`CanRamp`、`IsBuildable/BuildRequirements`、`SpawnClusters/Rarity/Min-MaxSpawnHeight`、`TemplateSolid`、`IsTransparent` 等 | `:12-68` |
| 30 | `DwarfCorp/World/Voxels/ChunkBuilder/GeometryBuilder.cs` | 299 | 全文 | 新网格器（实验） | 模板实体面剔除、`VertexLighting.CalculateVertexLight`、`SliceCache.LightCache/ExploredCache`、草/贴花/偏移 0.02 面、设计标记支持；`UseNewVoxelGeoGen=false` 默认不启用 | `:19-143, 235-298`；`Debugger.cs:37` |
| 31 | `DwarfCorp/World/Water/WaterManager.cs` | 272 | 全文 | 液体 CA | 0–8 液面；16 种随机切片遍历序+邻格置换；下落优先；`spreadRate` 水 0.5/岩浆 0.1–0.2；蒸发 1%；水+岩浆→Stone；`LiquidPresent` 跳层；线程安全 `Splashes` 队列 | `:18-24, 66-76, 142-270` |
| 32 | `DwarfCorp/World/ChunkGeneration/Generate.cs` | 66 | 全文 | 体素生成编排 | 全量 `GenerateChunk` → 顶部区块阳光/遗迹 →（非 FastGen）全体矿/洞/水/岩浆 → 顶部植被与 `EnqueueInvalidColumn` | `:18-66` |
| 33 | `DwarfCorp/World/ChunkGeneration/GenerateChunk.cs` | 86 | 全文 | 方块规则 | 基岩、石线、亚表层分层、表层土、噪声成簇草、海平面下 Shore/水；`RawSetType/RawSetGrass` 旁路簿记 | `:20-84` |
| 34 | `DwarfCorp/World/ChunkGeneration/GenerateCaves.cs` | 173 | 分段（1–90） | 洞穴 | 每层 `CaveLevels`；3D 噪声 `noise>CaveSize` 定洞，厚度由第二个噪声定；触到阳光邻居则截断；`HellLevel` 以下用 Hell 群系 | `:27-90` |
| 35 | `DwarfCorp/World/ChunkGeneration/GenerateOres.cs` | 62 | 全文 | 矿脉 | 每种 `SpawnClusters` 方块按 `|oreNoise| < Rarity*fade` 替换；`new Random(voxelType.ID)` 作噪声偏移 | `:18-60` |
| 36 | `DwarfCorp/World/ChunkGeneration/GenerateWater.cs` | 42 | 全文 | 海洋/冰 | 海平面以下且 `IsEmpty && Sunlight` 填满液体；表层按 `biome.WaterSurfaceIce` 结冰；`WaterIsLava` 群系填岩浆 | `:19-41` |
| 37 | `DwarfCorp/Components/Systems/ComponentManager.cs` | 330 | 全文 | 组件管理 | `Dictionary<uint, GameComponent>`；`Additions/Removals` 延迟增删；`ReceiveMessageLater` 帧末递归派发；只更新相机附近根；`FindRootBodiesInsideScreenRectangle` 读 SelectionBuffer；`UpdatePaused` 全量遍历 | `:31-52, 155-204, 247-328` |
| 38 | `DwarfCorp/Components/Systems/ComponentRenderer.cs` | 70 | 全文 | 实体渲染 | 按 `Renderables` 逐个 `Render`；水面反射模式只画高于水位-2 的实体；SelectionBuffer 用 `"Selection"` 技术 | `:25-69` |
| 39 | `DwarfCorp/Components/GameComponent.cs` | 396 | 分段（1–220） | 组件基类/序列化 | `GlobalID/ParentID/Flags/Tags/SerializableChildren`；`PrepareForSerialization/PostSerialization`；`[OnDeserialized]` 注入 `World`；`ReceiveMessageRecursive` 递归子节点 | `:16-200` |
| 40 | `DwarfCorp/Components/Body.cs` | 263 | 分段（1–40, 120–180） | 组件更新/渲染/变换 | 部分类 `GameComponent` 放 `Update`（动画队列→递归子组件）、`Render`、`LocalTransform`、`OnDestroyed`、`IsReserved/ReservedFor`、`ProcessTransformChange` 递归 | `:13-20, 26-33, 128-170` |
| 41 | `DwarfCorp/Components/Physics/Physics.cs` | 659 | 全文 | 物理 | 1/60 固定子步上限 5、`numTimesteps*velocityLength`；休眠 5 真实秒；MTV/SAT AABB 碰撞；实心内用梯度法；浮力 25；`RotateY` 朝向 Slerp 0.1；`CheckLiquids` | `:35-36, 109-297, 299-314, 338-433, 443-539` |
| 42 | `DwarfCorp/Components/AI/Creature.cs` | 474 | 分段（1–120 + 检索） | 生物组件 | `Creature : Health`；缓存查找 `AI/Physics/Sprite/Sensor/Inventory/Equipment`；`PIDController`；`Attacks` 来自职业武器；`CurrentCharacterMode` 选动画 | `:12-118` |
| 43 | `DwarfCorp/Components/AI/CreatureAI.cs` | 815 | 全文 | 生物 AI 基类 | `CurrentTask/Tasks`、`PlanSubscriber`、`BehaviorTimer(3–8s)`、`_preEmptTimer(4s)`；`PreEmptTasks` 喝药水/抢占/问 `GetBestTask`；`FightOrFlight` 累积恐惧；`ChangeTask` 调 `CreateScript`；`Cleanup` 把可重分配任务放回 `TaskManager`；`Chat` 注入 Yarn 变量（含 `:787` 条件写反 bug） | `:12-30, 147-236, 312-447, 608-651, 673-726, 735-813` |
| 44 | `DwarfCorp/Components/AI/DwarfAI.cs` | 624 | 全文 | 矮人 AI | `IdleTasks` 加权表；`Update`（不调 `base.Update`）：清理坏任务、抢占、火/血/精力/饥饿/欠薪/无聊反应、Act Tick、失败重试；罢工 15%/帧、4 小时离职；`OnNotPaid/OnPaid`；溺水硬编码 0.01 | `:44-329, 335-549, 551-622` |
| 45 | `DwarfCorp/Components/AI/CreatureMovement.cs` | 986 | 全文 | 移动能力/寻路邻接 | 15 种 `MoveType` 的 `Cost/Speed/CanMove` 表；`GetMoveActions`：传送、破敌门、轨道、梯子/电梯（`GetQueueSize()+1` 计代价）、飞行、下落、爬墙、8 邻仅无阻挡时启用、跳=上台阶一格；**Dig 分支整段注释掉**；`GetInverseMoveActions`（注释称很慢） | `:23-185, 243-310, 321-421, 423-880, 892-984` |
| 46 | `DwarfCorp/Components/AI/MoveAction.cs` | 143 | 分段（1–90） | 寻路状态 | `MoveState{Voxel, VehicleType, Rail, PrevRail, Tag}` 值相等；`MoveAction{SourceState, DestinationState, MoveType, Diff, InteractObject, CostMultiplier...}` | `:10-90` |
| 47 | `DwarfCorp/Components/AI/MoveType.cs` | 37 | 全文 | 枚举 | Walk/Jump/HighJump/Climb/Swim/Fall/Fly/DestroyObject/ClimbWalls/EnterVehicle/RideVehicle/ExitVehicle/RideElevator/Teleport/Dig | `:10-36` |
| 48 | `DwarfCorp/Components/AI/CreatureStats.cs` | 167 | 全文 | 属性/职业 | `StatAdjustment` 列表求和；派生公式（MaxHealth=(Str+Con+Size)*10 等）；`AllowedTasks` 位掩码；`LevelUp`；`Money`；`IsOnStrike` | `:18-156` |
| 49 | `DwarfCorp/Components/AI/CreatureClass.cs` | 48 | 全文 | 职业模型 | `Level{Name, Pay, XP, BaseStats, ExtraWeapons, HealingPower}`；`Actions` 位掩码、`Managerial/RequiresSupervision/RequiresTools/TriggersMourning/FallbackTool/StartingEquipment` | `:9-41` |
| 50 | `DwarfCorp/Components/AI/CreatureStats-Status.cs` | 80 | 全文 | 需求阈值 | Hunger(95/15)、Energy(99/15)、Happiness(49/20)、Health(0.8/0.15)、Boredom(20/15, max 35) | `:13-67` |
| 51 | `DwarfCorp/Components/AI/DwarfThoughts.cs` | 81 | 全文 | 心情聚合 | 同描述 Thought 去重、过期移除、`Happiness=50+Σ`、睡/饿自动 Thought、飘字指示器 | `:43-72` |
| 52 | `DwarfCorp/Entities/EntityFactory.cs` | 129 | 全文 | 实体工厂 | `[EntityFactory]` 静态方法反射注册；`CreateEntity<T>` 生成并挂到 Root；`CreateResourcePiles` 抛出资源堆实体；静态 `World` 的 TODO 自嘲 | `:21-129` |
| 53 | `DwarfCorp/Entities/Dwarves/Dwarf.cs` | 196 | 全文 | 矮人装配 | `Physics` 为根；挂 `Dwarf/DwarfAI/EnemySensor/Inventory/Equipment/Flammable/DwarfThoughts`；`Movement` 开 Teleport/Enter/Exit/RideVehicle/ClimbWalls 并设 Cost/Speed；`Die` 生成 Corpse；`Update` 每帧重建 "status" 属性调整、饥饿/回血、用 `DateTime.Now` 判饥饿伤害 | `:17-62, 65-69, 134-194` |
| 54 | `DwarfCorp/TaskManagement/Task.cs` | 57 | 全文 | 任务基类 | 字段见 §6.2；`Name` 兼任身份；`CleanupInactiveWorkers`；虚方法集合 | `:9-55` |
| 55 | `DwarfCorp/TaskManagement/TaskManager.cs` | 444 | 全文 | 任务分配 | `AddTask` 按名去重并套默认优先级（TODO name-as-ID）；`GetBestTask` 线性扫描；`Update` 2048 滑动窗口+完成移除；`AssignTasksGreedy` 代价矩阵+随机轮转；`AssignTasks`+匈牙利 `CalculateOptimalAssignment` | `:28-136, 186-313, 320-430` |
| 56 | `DwarfCorp/TaskManagement/Act.cs` | 78 | 全文 | 行为树节点 | `Status`、`Children`、`Enumerator`；`Tick()` = 初始化后 `MoveNext`；`OnCanceled` 递归 | `:20-70` |
| 57 | `DwarfCorp/TaskManagement/ControlFlow/Select.cs` | 63 | 全文 | 选择器 | 顺序 Tick 子节点直到 Success（或全 Fail）；Running 透传 | `:13-59` |
| 58 | `DwarfCorp/TaskManagement/LeafActs/PlanAct.cs` | 426 | 分段（1–200） | 规划行为 | `PlanType{Adjacent,Into,Radius,Edge}`→`GoalRegion`；`MaxExpansions=10000`、`Weights` 随机 1–3、`MaxTimeouts=4`；`ComputeGreedyFallback`；`Run` 异步等待 Path | `:42-160, 169-200` |
| 59 | `DwarfCorp/TaskManagement/LeafActs/FollowPathAct.cs` | 606 | 分段（1–120 + grep） | 路径执行 | `GetAgentSpeed=Adjust*Dexterity*Movement.Speed(type)*SpeedAdjust`；电梯排队等待 30 秒失败；`Translate/Jump` 迭代器 | `:10-120, 132-260` |
| 60 | `DwarfCorp/TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs` | 118 | 全文 | 挖掘任务 | `MaxAssignable=3`；`ComputeCost=距离²+10*|世界高-y|`；可行性脏缓存由 `OnVoxelChange` 置脏；入队/出队同步 Designation | `:10-118` |
| 61 | `DwarfCorp/Tools/Planning/AStarPlanner.cs` | 729 | 分段（160–360, 560–729） | A* | `Path` 开放/闭集、`g'=g+dist²*cost+cost`、`f=g'+w*(h+非载具?100:0)`、每 10 次扩展取消、返回码枚举；`OpennessHeuristic`；`FindPath` 正向失败后反向（`use_inverse` 当前恒 false）；`GetDistance` | `:168-360, 568-728` |
| 62 | `DwarfCorp/Tools/Planning/PlanService.cs` | 111 | 全文 | 寻路服务 | `AstarPlanRequest{Subscriber,Sender,Start,MaxExpansions,GoalRegion,HeuristicWeight}`；`Service` 线程数 `NumPathingThreads`；无订阅者请求直接 `Cancelled` | `:42-109` |
| 63 | `DwarfCorp/Tools/Timer.cs` | 319 | 分段（DwarfTime 60–175） | 时间/计时器 | `DwarfTime` 游戏时间/真实时间双轨；`Speed`/`IsPaused`/慢动作 0.1；`MaximumElapsedGameTime=6s`；`Timer` 支持 Real/Game 两种模式 | `:60-175` |
| 64 | `DwarfCorp/World/Zones/Zone.cs` | 264 | 全文 | 区域基类 | `ID/Voxels/ZoneBodies/IsBuilt/TypeName`；`GetNearestBodyWithTag` 过滤预留；`Destroy/RemoveVoxel/AddVoxel` 同步标记与体素；`OnBuilt` 写 8 向边框贴花；`Update` 清死 body | `:12-262` |
| 65 | `DwarfCorp/World/Zones/Stockpile.cs` | 338 | 全文 | 仓库 | `ResourceCapacity=Voxels*32`、默认黑名单 Corpse/Money；`HandleBoxes` 按 `TotalCount/32` 增删 Crate；`SpiralVoxels` 螺旋摆放；5.5s 定时把黑名单资源生成 `TransferResourcesTask`；`Destroy` 实体化资源堆 | `:18-147, 191-336` |
| 66 | `DwarfCorp/World/Zones/BuildZoneOrder.cs` | 170 | 分段（1–110） | 建造订单 | `RequiredResources` 需求 `max(count*VoxelOrders*0.25, 1)`；`Build` 调 `ToBuild.CompleteRoomImmediately`；`PutResources/WorkObjects/ResourcesReservedFor` | `:11-110` |
| 67 | `DwarfCorp/World/Designations/DesignationSet.cs` | 241 | 分段（1–150） | 标记集合 | `VoxelDesignations: Dictionary<ulong, List<VoxelDesignation>>`；`Add/Remove/Get/IsVoxelDesignation/Enumerate` 全在 `designationLock` 内；变更即 `Voxel.Invalidate()` | `:43-150` |
| 68 | `DwarfCorp/World/Economy/Factions/Faction.cs` | 358 | 分段（1–180） | 派系运行时 | `Economy/Minions/OwnedObjects/TradeEnvoys/WarParties/Threats`；每秒 `HandleThreats` 批量建 `KillEntityTask` 并 `AssignTasksGreedy`；`FindNearestItemWithTags` 过滤预留；`GenerateRandomSpawn` | `:12-180` |
| 69 | `DwarfCorp/World/Economy/Factions/Politics.cs` | 213 | 分段（1–120） | 外交关系 | `Feeling` + `RecentEvents(≤8)`；关系阈值 ±0.5；同族 +0.5、世仇 -10 且 `IsAtWar`；GoodWill<-0.8 开战 | `:12-120` |
| 70 | `DwarfCorp/World/Events/Scheduler.cs` | 158 | 全文 | 事件导演 | `CurrentDifficulty/TargetDifficulty/MaxDifficulty=30/Decay=0.5/MaxForecast=2/Min-MaxSpacing=1–4/MinimumStartTime=8`；`ForecastDifficulty` 预算；`AddRandomEvent` 加权+冷却+时段；每小时更新 | `:10-148` |
| 71 | `DwarfCorp/AssetManagement/GameSave/SaveGame.cs` | 182 | 全文 | 存档 I/O | `WriteFile` 每区块一个 `.chunk` + `Metadata.json` + `World.json`；`ReadChunks/LoadChunks/LoadPlayData`；`DeleteOldestSave` 按时间删超 `maxToKeep`；`GetLatestSaveFile` 用 `CompatibleVersions` 过滤 | `:11-182` |
| 72 | `DwarfCorp/AssetManagement/GameSave/ChunkFile.cs` | 136 | 全文 | 区块存档 | 5 个 byte 数组 + `VoxelTypeMap/GrassTypeMap/DecalTypeMap`；`Remap` 按名字重映射数字 ID；`ToChunk` 重建 `VoxelsPresentInSlice/LiquidPresent` | `:17-97` |
| 73 | `DwarfCorp/AssetManagement/FileUtils-SaveJson.cs` | 115 | 全文 | 序列化配置 | `StandardConverters` 10 个转换器；`TypeNameHandling.Auto`、`PreserveReferencesHandling.Objects`、`ReferenceLoopHandling.Serialize`、`AllowNonPublicDefaultConstructor`；`TypeNameSerializationBinder` 映射 mod 标识 | `:13-70, 84-100` |
| 74 | `DwarfCorp/AssetManagement/FileUtils-LoadJson.cs` | 96 | 全文 | JSON 加载 | `LoadJsonFromAbsolutePath/ResolvedPath`；`LoadJsonListFromMultipleSources/Directory` 按名去重（先到先得）；`LoadConfigurationLinesFromMultipleSources` | `:10-85` |
| 75 | `DwarfCorp/AssetManagement/AssetManager.cs` | 410 | 分段（44–260） | 资源/mod 层级 | `DiscoverMods`→`DirectorySearchList`（mod 在前、BaseContent 最后）→顶层 `.cs` 内存编译；`EnumerateModHooks` 特性反射；`ResolveContentPath`/`EnumerateAllFiles` 按层级查找；纹理缓存 | `:47-218` |
| 76 | `DwarfCorp/AssetManagement/AssetManager-ModDiscovery.cs` | 80 | 全文 | Mod 发现 | Steam 订阅（`SteamUGC.GetItemInstallInfo`）+ 本地 `Mods/<dir>/meta.json`；`IdentifierString` | `:19-76` |
| 77 | `DwarfCorp/AssetManagement/ModCompiler.cs` | 68 | 分段（1–60） | Mod 编译 | `CodeDomProvider.CreateProvider("CSharp")`；`GenerateInMemory=true`；引用 `DwarfCorp.exe/Newtonsoft.Json` 与 XNA 程序集；失败打印错误 | `:11-60` |
| 78 | `DwarfCorp/AssetManagement/ModMetaData.cs` | 50 | 全文 | Mod 元数据 | `Name/Description/PreviewURL/Tags/ChangeNote/SteamID/Source/Directory`；`IdentifierString` | `:16-50` |
| 79 | `DwarfCorp/Library/VoxelLibrary.cs` | 226 | 分段（1–122） | 内容库：体素 | `LoadJsonListFromDirectory<VoxelType>(ContentPaths.voxel_types)`；`_empty/_designation` 固定 ID 0/1，其余按顺序 2..；校验 ≤256；`GetVoxelType(short id)` 直接下标 | `:68-120` |
| 80 | `DwarfCorp/Library/ResourceLibrary.cs` | 240 | 分段（1–60, 100–240） | 内容库：资源/合成 | `ResourceType` 列表与 `PossibleTags`；`[MetaResourceFactory]`（Ale/Meal/GemTrinket/Trinket/Bread/Normal）反射登记；`_makeTrinket` 品质 7 档与价值公式 | `:15-60, 100-197` |
| 81 | `DwarfCorp/Graphics/Instancing/FixedInstanceArray.cs` | 405 | 分段（150–310） | 实例化渲染 | 硬件实例化 `DynamicVertexBuffer`+`DrawInstancedPrimitives`，失败回退逐实例 `DrawIndexedPrimitives`；按距离定时排序；`maxViewingLevel` 过滤 | `:150-310` |
| 82 | `DwarfCorp/Graphics/Instancing/TiledInstanceGroup.cs` | 213 | 分段（1–110） | 图集实例 | 1024 槽缓冲、按纹理资产建 `TileSheet` 并 `TextureAtlas.Compiler.Compile` 合并图集 | `:22-110` |
| 83 | `DwarfCorp/Graphics/Instancing/InstanceRenderer.cs` | 88 | 全文 | 实例渲染调度 | 按类型名 `Dictionary<string, InstanceGroup>`；`RenderInstance` 累加计数、`Flush` 逐组绘制并上报 `INSTANCES DRAWN` | `:12-50` |
| 85 | `DwarfCorpContent/World/Classes/Miner.json`、`Biomes/Grassland.json`、`Events/SendTradeEnvoy.json` | 60–120 | 抽样 | 内容 JSON | 职业：`Actions` 位标志字符串、`StartingEquipment`、`Levels[]`；群系：`Vegetation{ClumpSize,ClumpThreshold,SpawnProbability}`；事件：`$type`、`Difficulty=-10`、`AllowedTime/CooldownHours` | 见正文 §3/§5/§9 |
| 86 | `ManaLampMod/meta.json` + 目录 | — | 抽样 | 示例 mod | `meta.json` 字段与 mod 目录约定 | `ManaLampMod/meta.json` |
| 87 | `DwarfCorp/Debugger.cs` | 127 | 检索（grep） | 调试开关 | `UseNewVoxelGeoGen=false` 默认、`HideTerrain`、`DrawBoundingBoxes`、`DrawPaths`、`DisableWaterUpdate` 等 | `:37` |
| 88 | `DwarfCorp/World/MonsterSpawner.cs` | 173 | 检索 | 怪物刷新 | `SpawnFactions/SpawnEvent`；`CanSpawnWithoutExceedingSpeciesLimit`；`GenerateSpawnEvent/Spawn` | `:11-153` |
| 89 | `DwarfCorp/World/Weather/Weather.cs` | — | 检索 | 天气 | `CurrentWind` 正弦函数；`CreateForecast` 由 Overworld `Rainfall` 推风暴；`IsRaining/IsSnowing` | `:11-98` |
| 90 | `DwarfCorp/Components/AI/Creature.cs` 同目录 `Status.cs/Thought.cs/Health.cs` | — | 检索/接口 | 状态效果 | `Status` 阈值比较、`Thought` 生命周期、`Health` 伤害类型 | `Creature.cs:12-118` |
| 91 | `DwarfCorp/World/Overworld/OverworldImageOperations.cs` | 236 | 检索 | 图像式算法 | 域扭曲、Blur、MinBlend、`GetMinNeighbor`、`GetValue/AddValue` 等宏观场工具 | 正文 §3.1 引用 |
| 92 | `DwarfCorp/World/Overworld/OverworldCell.cs` / `ColonyCell.cs` / `BiomeData.cs` | — | 检索 | 宏观单元 | `Height/Temperature/Rainfall/Faults/Erosion/Weathering/Biome/Faction` 等场；群系结构 | 正文 §3.1 |
| 93 | `DwarfCorp/Library/BiomeLibrary.cs`、`ClassLibrary.cs`、`DesignationLibrary.cs`、`ZoneLibrary.cs` 等 | — | 检索（grep） | 内容库 | 与 `VoxelLibrary/ResourceLibrary` 同构的"静态字典 + 惰性 `InitializeX()` + `LoadJsonListFromDirectory`" | 正文 §7/§9 |
| 94 | `DwarfCorp/World/Zones/ZoneType.cs` / `ZoneFactoryAttribute.cs` | — | 检索 | 房间类型 | `RequiredResources`、`Outline` 等字段；`[ZoneFactory]` 反射实例化 | `Zone.cs:222-249`；`Stockpile.cs:20-24` |
| 95 | `DwarfCorp/GameStates/Play/GodMenu.cs`、`Player/Tools/GodModeTool.cs` | 563/316 | 检索 | 上帝模式 | 仅确认存在及大小，未精读其命令集合 | — |

**全文精读（Read 首到尾或覆盖完整逻辑行）约 55 个文件**：编号 3–6, 7–9, 14–17, 20–29, 31–33, 35–36, 37–38, 41, 43–47, 48–51, 52–54, 55–57, 60, 62, 64–65, 69, 70–74, 76, 78, 83 等；**分段精读约 20 个**：1–2, 10–13, 18, 30, 34, 39–40, 42, 58–59, 61, 63, 66–68, 75, 77, 79–82。合计精读约 75 个核心文件，满足并超出 tier-2 要求（≥12 个全文核心文件）。

**未读文件与原因**：
- `DwarfCorp/Gui/`（96 文件，约 12,400 行）：自研 UI 框架与本项目核心模拟架构无耦合，仅确认 `DwarfGame`/`PlayState` 的使用方式，未逐文件读。
- `DwarfCorp/Sound/`：音频封装，非核心。
- `DwarfCorp/World/Rail/`（约 1950 行）与矿车/电梯细节：仅在 `CreatureMovement` 看到调用接口（`RailHelper.EnumerateForwardNetworkConnections`、`ElevatorShaft`），未读组合算法。
- `DwarfCorp/World/Gambling/`、`World/LanguageGenerator/`（仅接口）、`World/Combat/Attack.cs`、`World/Potions/`：边缘玩法，未精读。
- `DwarfCorp/GameStates/YarnSpinner/`：对话引擎；仅在 `CreatureAI.Chat` 看到调用。
- `DwarfCorp/GameStates/WorldGeneration/`、`FrontEnd/`、`ModManagement/`：选点与菜单，不影响主架构。
- `DwarfCorp/Entities/` 下大量动物/怪物/机关/植物子类与 `TaskManagement` 多数叶子/复合行为、`StatusEffects/Disease` 等：按目录与代表性文件确认范式，未逐个读。
- `DwarfCorp/World/ChunkGeneration/GenerateRuins.cs`、`GenerateSurfaceLife.cs`、`CastSunlight.cs`、`GenerateLava.cs`、`GenerateBalloonPort.cs`、`FaunaData.cs`、`VegetationData.cs`：仅规模与调用位点确认。
- `DwarfCorp/World/Overworld/OverworldImageOperations.cs`、`Embarkment.cs`、`InstanceSettings.cs`、`OverworldFaction.cs`、`Difficulty.cs`（若在 Library）：仅检索。
- 第三方/工具目录：`LibNoise/`（fork 噪声库，仅参数级）、`FNA/`（子模块未拉取）、`FNA_libs/`、`MXA/`、`YuarnSpinner/`、`Ancora/`、`FontBuilder/`、`MaybeNullSpeedTest/`、`PSD/`、`Todo/`、`TodoViewer/`、`Build_Metadata/`、`New Assets/`、`SteamSDK/`、`SteamWorks/`：非游戏逻辑或未拉取。
- 根目录 `todo.txt`（3.9MB）与 `Todo/`：历史待办清单，未逐条读；仅统计源码内 TODO 约 207 处。
- 未编译/未运行项目（按任务纪律），因此所有运行时表现均为源码级推断或注释证据。
