
## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（直接决定世界模拟的骨架）

1. **16³ SoA 区块 + 位打包体素 + 值类型句柄**
   - 为什么：WorldBox-like 需要大范围可编辑地形；SoA 让"按切片扫描网格"与"按字段读写"都缓存友好，位打包把每体素压到 5 字节，`VoxelHandle` 缓存区块指针后每次访问 O(1)（`World/Voxels/VoxelData.cs:16-40`；`VoxelHandle.cs:26-72, 163-334`；`VoxelConstants.cs:10-76`）。
   - 落地要点：`struct VoxelHandle { Coord; VoxelChunk chunk; int index; byte localY; }`；区块存储用 `byte[] Types/Grass/Decal/Liquid/Flags`；维护每层 `LiquidPresent[]/VoxelsPresentInSlice[]` 让下游跳过空层（`ChunkUpdate.cs:32-35`；`WaterManager.cs:159`）。对 2D WorldBox-like 可退化为 `Chunk(16×16)`+单层数组，但句柄缓存与空层跳过应保留。
   - 适配代价：低；需改坐标/切片为 2D 或 2.5D。
   - 注意：WorldBox-like 实体远多于 DwarfCorp（成百上千单位），应把 `VoxelHandle` 的 `[OnDeserialized]` 重建缓存替换为"句柄只存全局坐标、访问时查区块"或引入世代/版本号校验，避免悬垂缓存 [推断]。

2. **"体素数据 → 切片网格缓存 → 可见区块"三级渲染缓存**
   - 为什么：挖掘/建造必须只重建受影响切片；`VoxelData.SliceCache[16]` 按 y 层缓存 + 邻区块边界切片失效（`VoxelHandle.cs:463-507`；`VoxelListPrimitive.cs:183-242`），渲染端只画视锥内的 `RenderList`（`ChunkRenderer.cs:87-132`）。
   - 落地要点：`InvalidateVoxel` 只失效 (chunk, y) 与边界邻居的同层；重建线程只处理 `Visible` 区块；GPU 缓冲数量上限 `MaxLiveChunks`（`ChunkManager.cs:177-192`）。2D 可简化为"每区块一块网格 + 改一格重建整块，配合 LRU/脏列表合并"。
   - 适配代价：低—中。关键是把重建放工作线程，但**GPU 上传回到主线程**（见第 12 章对 DwarfCorp 做法的警示）。

3. **"任务 + 标记"与"行为树（协程）"的分层 AI**
   - 为什么：全局决策（去哪、做什么）与局部执行（怎么走过去、怎么挥镐）频率与失败模式完全不同。`Task` 负责 `IsFeasible/ComputeCost/IsComplete/CreateScript`（`TaskManagement/Task.cs:9-55`）；`Act` 是 C# 迭代器协程，`Tick()` 即 `MoveNext`，可任意挂起等待寻路/动画/计时（`Act.cs:20-70`；`Select.cs:37-59`）。
   - 落地要点：`class Task { Category; Priority; MaxAssignable; Assigned; ComputeCost(); IsFeasible(); CreateScript() }`；`class Act { IEnumerable<Status> Run() }` + `Select/Sequence/Parallel/Repeat/Wait`；`Blackboard` 在节点间传路径与目标。WorldBox-like 的大规模"小人"可保留该结构，但把 `GetBestTask` 的 O(N) 扫描换成"按类别/地块分桶 + 优先队列 + 缓存成本"。
   - 适配代价：低（纯代码模式，无引擎依赖）。

4. **异步、可取消、加权 A* 寻路服务（3D 邻域 + 动作代价）**
   - 为什么：体素世界的寻路慢且必须可被打断；`PlanService` 用固定 2 线程池处理 `AstarPlanRequest`，搜索每 10 次扩展检查订阅是否仍有效（`AStarPlanner.cs:255-261`；`PlanService.cs:73-109`），`weight` 控制最优/速度权衡（`:162-165, 343`）。
   - 落地要点：节点=`VoxelHandle`(+载具状态)；`MoveType` 枚举扩展动作；邻居由 `CreatureMovement.GetMoveActions` 从 3×3×3 邻域生成；`GoalRegion` 抽象目标（相邻/进入/半径/边界，`PlanAct.GetGoal`）；失败后回退贪心局部步进 `ComputeGreedyFallback`（`PlanAct.cs:104-160`）。2D 版可直接用 8 邻域 + 跳/爬能力表。
   - 适配代价：中；但收益大。

5. **数据驱动的 JSON 内容库 + 名称重映射存档**
   - 为什么：WorldBox-like 的核心卖点是海量内容组合；DwarfCorp 的 Voxel/Biome/Resource/Class/Race/Species/Event/Difficulty 全部是 `Library` 加载的 JSON（`Library/*.cs`；`FileUtils-LoadJson.cs:62-84`），而存档只存数字 ID + "ID→名字"映射表（`ChunkFile.cs:26-33, 54-97`），使内容库调整后旧存档仍能尽量迁移。
   - 落地要点：内容目录 + `Dictionary<string,T>`；存档时写名称映射，读档时 `Remap`；配合"按名覆盖"的 mod 层级（先 mod 后 base，同名先到先得，`AssetManager.cs:55-62, 207-218`；`FileUtils-LoadJson.cs:62-84`）。
   - 适配代价：低。

6. **带难度预算与冷却的世界事件导演（Director）**
   - 为什么：`Scheduler` 用 `TargetDifficulty/CurrentDifficulty/DifficultyDecayPerHour/MaxForecast` 排队事件，使"商队/袭击/瘟疫"既不扎堆也不缺席（`World/Events/Scheduler.cs:12-30, 82-148`）。
   - 落地要点：每小时/每回合更新一次；预测时先按时间衰减已有预告再加新事件难度；按 `Likelihood` 加权抽样并过滤 `Difficulty` 超预算者；事件内容写在 JSON（`DwarfCorpContent/World/Events/*.json`）。可直接作为 WorldBox-like 的"宏观事件引擎"。
   - 适配代价：低。

### Should（显著提升质量或省力）

7. **需求-心情-想法聚合**：`Status` 五个需求（Hunger/Energy/Happiness/Health/Boredom）带 `Satisfied/Dissatisfied/Critical` 阈值（`CreatureStats-Status.cs:13-67`）；`DwarfThoughts` 用 `Happiness = 50 + Σ 到期 Thought` 计算（`DwarfThoughts.cs:58-66`），并驱动罢工/离职（`DwarfAI.cs:458-528`）。实现极简但可解释、可测试；迁移时给每个 Thought 加来源标签与衰减曲线即可。
8. **实体组件树 + 帧末批量增删与消息队列**：`ComponentManager` 把 `AddComponent/RemoveComponent` 延迟到 `AddRemove()`（`ComponentManager.cs:188-204, 292-308`），避免修改遍历集合；`ReceiveMessageLater` 递归派发。任何"实体很多且会互相影响"的模拟都需要这种延迟变更。
9. **空间索引挂在区块上**：`VoxelChunk.Components/RootEntities` 哈希集 + 包围盒迁移（`VoxelChunk.cs:27-28`；`WorldManager-OctTree.cs:11-82`），配合 `EntityUpdateDistance` 只更新相机附近（`ComponentManager.cs:253-265`）。WorldBox-like 可改为每 8×8/16×16 地块的实体桶 + 区域活跃 LOD。
10. **占位/预留机制**：`GameComponent.IsReserved/ReservedFor`（`WorldManager.cs:267-269` 清理死者的预留；`Zone.GetNearestBodyWithTag` 过滤预留 `Zone.cs:86-105`）。这是避免多个矮人同时抢同一张桌子/床/材料的最小手段；WorldBox-like 里对应"多单位争抢资源/配偶/床位"。
11. **3D 世界的 2.5D 切片视图**：`MaxViewingLevel` + 裁剪平面 + 幽灵半透明（`WorldRenderer.cs:336-345, 389-408`；`PlayState-Input.cs:337-358`）。如果我们的世界是 3D 但玩家按 2D 心智游玩，这是比"真 3D 相机"更可读的方案。
12. **SelectionBuffer GPU 拾取**：把 ID 编码为颜色渲染到离屏 RT，再按像素读 ID（`WorldRenderer.cs:327-364`；`ComponentManager.cs:155-174`）。对大量可选实体的点击/框选极省 CPU 遍历。
13. **实例化渲染 + 降级路径**：`FixedInstanceArray` 在有硬件实例化时用 `InstancedVertex`/`DrawInstancedPrimitives`，否则逐实例绘制（`FixedInstanceArray.cs:204-244, 255-310`）；`InstanceRenderer` 以类型名分组 `Flush`（`InstanceRenderer.cs:12-50`）。
14. **物理休眠 + 固定子步上限**：低速 5 秒休眠（`Physics.cs:97, 130-155`），每帧最多 5 个 1/60 子步（`Physics.cs:35-36, 165`）。2D 版可把物理改成自写简单积分，但保留"休眠"与"子步上限"。
15. **内容派生工厂**：`[MetaResourceFactory]` 把"原料+规则→产物"从数据表提升为代码工厂（品质、价格、姓名、图形组合，`ResourceLibrary.cs:106-197`）。适合 WorldBox-like 的"武器/料理/饰品"组合系统。

### Nice（有启发但不必照搬）

16. **Mod 内嵌 C# 编译与 `$type` 绑定**：`ModCompiler` 用 CodeDom 内存编译（`ModCompiler.cs:13-70`），`TypeNameSerializationBinder` 按 mod 标识解析类型（`FileUtils-SaveJson.cs:25-45`）。现代项目应换成 Lua/WASM/数据驱动脚本，而不是信任任意程序集。
17. **`EngineModule`/`UpdateSystemFactory` 钩子列表**：`World.UpdateSystems` 每帧顺序调用（`WorldManager.cs:134, 225-232`；`WorldManager-Loading.cs:163-164`），可做 mod 级系统扩展，但应加异常隔离与耗时统计。
18. **Yarn 对话与变量注入**：`CreatureAI.Chat` 把员工状态映射为对话变量（`CreatureAI.cs:735-808`），启发"用剧情脚本驱动可复用的 NPC 交互"。
19. **分层 2D 精灵拼装角色外观**：`DwarfBuilder.CreateDwarfCharacterSprite`（`Dwarf.cs:144`；`Components/Graphics/LayeredSprites/`）。WorldBox-like 若大量单位用像素小人，可借鉴"装备/职业/调色板分层叠加"而无需每单位一张图。
20. **`Service<TReq,TRes>` 通用请求池**：`Tools/ServiceArchitecture/Service.cs` 可作为"把重计算从主线程剥离"的轻量模板（本仓库仅 `PlanService` 采用）。

## 12. 避坑、失败教训与未竟之处

以下每条都给出真实锚点、触发条件与"迁移时的正确做法"。

1. **`catch (Exception) { }` 静默吞掉更新系统异常**
   - 证据：`World/WorldManager.cs:225-232` 中 `foreach (var updateSystem in UpdateSystems) { try { updateSystem.Update(gameTime); } catch (Exception) { } }`；另有 `Program` 级捕获与 Sentry 上报，但此循环连日志都没有。
   - 触发条件：任一 `EngineModule`（电梯更新系统等）抛异常时表现为"系统悄悄停摆"，无堆栈。
   - 对策：至少记录一次并限频；每个系统独立 try 且带名字与耗时。

2. **后台线程直接创建/销毁 GPU 资源**
   - 证据：`ChunkManager.RebuildVoxelsThread`（`World/Voxels/ChunkManager.cs:147-211`）在后台线程调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（`:178`），内部 `new GeometricPrimitive()`、`Primitive.Dispose()`（`VoxelChunk.cs:105-127`），仅用 `PrimitiveMutex`（`VoxelChunk.cs:19, 87-92, 122-126`）与渲染互斥。`Physics.cs:123` 的注释也在质疑游戏线程模型。
   - 触发条件：多区块同时重建时与主线程渲染/Dispose 竞争；在 DX11/OpenGL 核心模式或现代 .NET 上大概率崩溃/闪烁。
   - 对策：工作线程只产出顶点/索引数组（`RawPrimitive`），GPU 缓冲的创建与上传放主线程或渲染线程队列（WorldBox-like 2D 网格量小更应直接主线程）。

3. **`WorldTime.Update` 使用 `TimeSpan.Milliseconds` 而非 `TotalMilliseconds`**
   - 证据：`World/WorldTime.cs:63-71`：`CurrentDate.Add(new TimeSpan(0,0,0,0,(int)(t.ElapsedGameTime.Milliseconds * Speed)))`。`Milliseconds` 是 0–999 的毫秒分量，当 `ElapsedGameTime` ≥1 秒（卡顿恢复或高倍速+大 dt）时丢失整秒部分。
   - 触发条件：单帧 dt 超过 1 秒（加载后首帧、窗口拖拽、`Speed` 高且帧率低），游戏时钟会"倒车/跳变"。
   - 对策：用 `TotalMilliseconds`（取 double 再截断）。

4. **任务用 `Name` 当唯一 ID**
   - 证据：`TaskManagement/TaskManager.cs:33-34` 的 TODO 明说 "do not depend on task name as ID"，随后 `if (!Tasks.Any(t => t.Name == task.Name))`；`Task.cs:27-30` 的 `Equals/GetHashCode` 也基于 `Name`。
   - 触发条件：两个不同体素的同类挖掘任务名 `"Mine Block " + 坐标` 尚可区分，但任何未填唯一 Name 的任务互相覆盖；`Tasks.Contains(task)`/`CancelTask` 可能误删同名任务。
   - 对策：任务用显式 `Id`（或对象引用相等），名称仅用于显示。

5. **未定义/越界的体素 ID 会直接抛异常或读错类型**
   - 证据：`Library/VoxelLibrary.cs:116-120` `GetVoxelType(short id)` 直接返回 `VoxelTypeList[id]`，不检查范围；`VoxelHandle.Type` getter 在库查不到时抛 `InvalidOperationException`（`VoxelHandle.cs:201-208, 455`）。
   - 触发条件：加载删除了某体素类型的旧存档（`ChunkFile.Remap` 对已不存在的名字保留旧数字 ID，`ChunkFile.cs:54-71`），或 mod 改动 ID 顺序。
   - 对策：存档按名字存、加载时对缺失类型回退到安全类型并记录日志；`GetVoxelType` 做越界检查。

6. **渲染路径两套并存，生产走旧实现**
   - 证据：`VoxelChunk.Rebuild`（`VoxelChunk.cs:105-127`）按 `Debugger.Switches.UseNewVoxelGeoGen` 选择；默认值为 `false`（`Debugger.cs:37`），即线上走 920 行的旧 `VoxelListPrimitive`（其中 `VoxelListPrimitive.cs:310` 还留有 `var x = 5;` 死代码）；新 `GeometryBuilder` 只在调试开关下使用，两套光照/斜坡/过渡纹理逻辑重复且分叉。
   - 触发条件：任何只在新网格器修的功能（如坡道/过渡）在正常游玩中不生效；性能优化投错版本。
   - 对策：迁移时只保留一套网格生成器；用"数据驱动模板 + 面剔除"重写。

7. **每次网格重建逐体素扫描全部 Designation**
   - 证据：`VoxelListPrimitive.cs:334-335` `// Todo: Store designations per chunk.` 后 `foreach (... Designations.EnumerateDesignations(v).ToList())`；新 `GeometryBuilder.cs:158-159` 同样有该 TODO。`DesignationSet.EnumerateDesignations(Voxel)` 查字典再 `ToList()`。
   - 触发条件：玩家一次性下达大量挖掘/建造标记时，每次切片重建对 4096 体素各做一次字典查找 + 列表分配。
   - 对策：Designation 挂到区块（`VoxelChunk`）或体素句柄相邻表中，标记变更只失效对应切片。

8. **设计标记/任务/体素的一致性靠手工 `OnEnqueued/OnDequeued`**
   - 证据：`KillVoxelTask.OnEnqueued/OnDequeued` 增删 `Designations`（`KillVoxelTask.cs:101-114`）；`WorldManager.OnVoxelDestroyed` 在体素被销毁时遍历所有已建 `Zones` 调用 `RemoveVoxel`（`WorldManager.cs:366-387`）。一旦任务被 `CancelTask` 之外路径直接移除或异常中断（如 `DwarfAI.Update` 异常捕获后 `ChangeTask(null)`，`DwarfAI.cs:448-453`），标记可能残留或任务悬空。
   - 触发条件：行为抛异常、任务被替换/取消、存档中途。
   - 对策：把"标记 ↔ 任务 ↔ 世界状态"做成同一实体的不同视图（或状态机 + 一致性校验器每 N 秒对账）。

9. **`DwarfAI.Update` 不调用 `base.Update`**
   - 证据：`Components/AI/DwarfAI.cs:337` 注释掉了 `//base.Update(gameTime, chunks, camera);`，而基类 `CreatureAI.Update`（`CreatureAI.cs:312-447`）负责 `BehaviorTimer` 驱动的种族善恶转化、附近资源自动拾取进食（`:343-356`）、繁殖 `HandleReproduction`、`DrownChance` 设置项等。矮人自身另写了部分逻辑（如溺水硬编码 `0.01f`，`DwarfAI.cs:532`，而非 `GameSettings.Current.DrownChance`，`CreatureAI.cs:432`）。
   - 触发条件：修改基类 AI 行为后矮人"不跟着变"；矮人不会自动吃地上食物（只靠饿时的任务）。注释说明这是有意覆写，但两处逻辑重复且参数分叉。
   - 对策：用组合（Behaviour 列表/策略注入）替代继承覆写；参数统一走配置。

10. **"罢工几乎立刻发生"的数值失控**
    - 证据：`DwarfAI.cs:499-509` 注释自承："This can probably be tweaked. As it stands, dorfs go on strike almost immediately every time." Happiness 不满时每帧以 0.15 概率触发罢工（注意是**每帧**，不是每秒，dt 无关——高帧率下更快）。
    - 触发条件：任意不满事件（欠薪/饥饿/朋友死亡）立即把 Happiness 压到阈值以下；帧率越高越容易罢工。
    - 对策：概率类事件用 `1 - exp(-rate*dt)` 或固定在周期 tick 掷骰；对"重大负面"给宽限期。

11. **每帧遍历全图找水面与 UpdatePaused 全量遍历**
    - 证据：`WorldRenderer.Render` 中 `if (lastWaterHeight < 0)` 才扫，但随后 `WaterRenderer.GetVisibleWaterHeight` 每帧计算（`WorldRenderer.cs:306-319`，注释 "Seriously, every single frame??"）；`ComponentManager.UpdatePaused` 遍历全部 `Components.Values`（`ComponentManager.cs:310-320`），暂停时所有实体仍每帧 `UpdatePaused`。
    - 触发条件：世界变大、实体变多时暂停态反而掉帧。
    - 对策：缓存全局最高水面；暂停时只更新 UI/被选中实体。

12. **`WorldManager.Update` 内的空指针风险与"~ 每帧重复广播"**
    - 证据：`WorldManager.cs:249-252` 直接对 `minion == null` 抛 `InvalidProgramException`；`:251-253` 每帧遍历所有员工并调用 `IsTaskAllowed(Dig)` 设置 `Movement.SetCan(MoveType.Dig, ...)`；`:237-245` 对每个死亡员工向所有员工 `AddThought("A friend died recently.", -25)`（依赖 `DwarfThoughts.AddThought` 按描述去重 `DwarfThoughts.cs:43-51`）。
    - 触发条件：任何意外的空 `minion` 使整帧 `World.Update` 崩溃（而非跳过该实体），且异常会冒泡到 `DwarfGame.Update` 的 `#if !DEBUG` try 块上方。
    - 对策：防御式空检查 + 事件化（死亡事件 → 订阅者加 Thought），而非每帧轮询。

13. **`CreatureAI.Chat` 的三元表达式条件写反**
    - 证据：`CreatureAI.cs:787`：`CurrentTask.HasValue(out var currentTask) ? "Nothing" : currentTask.Name`。有任务时传 "Nothing"，无任务时对 null/无效 structure 解引用 `.Name`（`MaybeNull<T>` 语义下 `currentTask` 为空，运行时会抛或被 catch 吞掉，`:809-812`）。
    - 触发条件：与任何 NPC 对话且当前无任务时抛 `NullReferenceException`，被 catch 后对话初始化失败（表现为"点了对话没反应"）。
    - 对策：条件取反并先判空。

14. **静态全局状态与 `EntityFactory` 静态 `World`**
    - 证据：`EntityFactory.cs:31-32` `// Todo: Dear god. Kill these statics!`；`Library` 全是静态字典与静态 `Initialized` 标志（`VoxelLibrary.cs:68-71` 等），`GameSettings.Current` 也是全局（`GameSettings.cs:275`）。单次游玩进程没问题，但无法同时加载两个世界/做无头测试（[推断] 需重启进程或反射重置静态字段）。
    - 触发条件：自动化测试、服务器同时跑多个世界实例、热重载 mod。
    - 对策：把 Library/Settings/World 作为显式依赖注入；若保留静态，至少提供 `Reset()`。

15. **序列化依赖 `TypeNameHandling.Auto` + 反射 binder**
    - 证据：`FileUtils-SaveJson.cs:47-69` 允许 JSON 中的 `$type` 决定实例化类型，`GetTypeFromMod` 找不到则 `Type.GetType(T, true)` 回退（`AssetManager.cs:106-121`）。
    - 触发条件：存档被手改/来自不可信来源可触发任意类型实例化与反序列化 gadget 风险（[推断] 单机存档威胁较小，但网络/云存档共享场景需警惕）；重命名类/程序集即破坏旧档。
    - 对策：显式类型注册表（白名单）+ 稳定类型标识符，不用 `AssemblyQualifiedName`。

16. **`GameStateManager` 堆积与 `WaitState` 阻塞存档**
    - 证据：`WorldManager.Save` 压入 `WaitState` 并设 `Paused = true`（`WorldManager-Saving.cs:14-21`），存档期间整个游戏暂停；`DwarfGame.DoLazyAction` 用 `_lazyActions` 把需要在主线程做的事回投（`DwarfGame.cs:145-151`），`WorldManager-Loading` 大量 `while (!actionComplete) Thread.Sleep(10)` 忙等（`WorldManager-Loading.cs:130-138`）。
    - 触发条件：存档/加载时的线程编排脆弱，加载线程忙等主线程执行 lazy action；如果主线程同时卡住则死等。
    - 对策：加载用 `await`/帧驱动状态机，而非跨线程 `Thread.Sleep` 忙等。

17. **`DwarfAI` 里若干"魔法数"与 TODO 化行为**
    - 证据：`DwarfAI.cs:501` `MathFunctions.Rand(0,1) < 0.15f` 罢工概率；`DwarfAI.cs:532` 溺水 `0.01f`；`DwarfAI.cs:396` 仅在 `!Tasks.Any(t => t.BoredomIncrease < 0)` 时才加休闲任务；`IdleTasks` 的 `Chance` 为权重（`GameSettings.cs:228-259` 集中了一批 `IdleBehavior_*`、`Boredom_*`、`Energy_*` 参数）。大部分可调但部分硬编码。
    - 触发条件：调平衡时需在代码与设置两处改。
    - 对策：全部参数进配置表。

18. **"不要照抄"清单**
    - 不要照抄 16×16×16 区块 + 多后台线程 + `Mutex` 的原生 D3D9 渲染方式（现代 2D WorldBox-like 用单线程主循环 + 双缓冲网格足够）。
    - 不要照抄 `WorldManager` 这个"上帝对象 + 静态 Library + 全局 Random"的组合；保留其分层思想（任务/行为/内容/渲染缓存），换掉依赖注入与可测性差的壳。
    - 不要照抄 `TypeNameHandling.Auto` 存档、`Name` 当主键、`catch {}`、继承覆写而非组合的 AI 组织方式。
    - 不要照抄"两套网格器并存"。若要重构，先删旧再上新的。

## 13. 关键源码导读路径

1. `DwarfCorp/DwarfGame.cs:272-320` — XNA 主循环入口：`Update` 驱动 `GameStateManager.Update(DwarfTime.LastTime)`、`_lazyActions` 回投主线程。
2. `DwarfCorp/Tools/Timer.cs:60-175` — `DwarfTime` 的可暂停/倍速时间模型与 `MaximumElapsedGameTime=6s` 钳制。
3. `DwarfCorp/World/WorldManager.cs:190-343` — 每帧世界更新顺序（任务→事件→时间→系统→区域→派系→组件→区块事件）。
4. `DwarfCorp/World/WorldManager-Loading.cs:85-268` — 读档全流程：Metadata 版本校验、ChunkManager.LoadChunks、ComponentManager 重建、TaskManager 恢复、启动线程。
5. `DwarfCorp/World/WorldManager-Saving.cs:14-63` — 存档流程与 `WaitState` 线程、`NewOverworldFile`、每区块文件、自动存档清理。
6. `DwarfCorp/World/Voxels/VoxelData.cs:12-41` + `VoxelConstants.cs:8-78` — 体素 SoA 字段与位域打包常量。
7. `DwarfCorp/World/Voxels/VoxelHandle.cs:26-130, 163-334, 387-507` — 缓存句柄、属性位读写、`OnTypeSet` 的光照传播/揭示/事件与切片失效。
8. `DwarfCorp/World/Voxels/ChunkManager.cs:147-271` — 网格重建线程、LRU 可见区块、`ChangedVoxels` 事件派发；`ChunkUpdate.cs:14-110` 草衰变/扩散。
9. `DwarfCorp/World/Water/WaterManager.cs:142-270` — 0–8 液面离散液体 CA（下落/横流/蒸发/水岩反应）。
10. `DwarfCorp/World/Voxels/VoxelListPrimitive.cs:183-360` — 生产路径网格构建：切片缓存、坡道、设计标记、草边缘/过渡纹理；对照 `World/Voxels/ChunkBuilder/GeometryBuilder.cs:19-143, 235-298` 的模板面剔除新路径。
11. `DwarfCorp/World/Overworld/OverworldGenerator.cs:158-283, 365-419, 579-609` — 宏观世界管线：高度查表→断层→侵蚀→降雨→群系→火山→文明落子与扩张。
12. `DwarfCorp/World/ChunkGeneration/GenerateChunk.cs:20-84` + `GenerateCaves.cs:27-90` + `GenerateOres.cs:18-60` — 用 Overworld 场与 3D 噪声把宏观转成体素（分层、草、水、洞、矿）。
13. `DwarfCorp/Components/Systems/ComponentManager.cs:92-308` + `Components/GameComponent.cs:16-200` — 组件树、ID 地图、帧末批量增删/消息、相机邻近更新。
14. `DwarfCorp/Components/AI/DwarfAI.cs:335-549` — 矮人每帧 AI：需求反应、预付/欠薪、罢工/离职、任务获取、行为 Tick、失败重试、溺水。
15. `DwarfCorp/Components/AI/CreatureStats.cs:18-156` + `CreatureClass.cs:9-41` + `CreatureStats-Status.cs:13-67` + `DwarfThoughts.cs:43-72` — 属性调整器栈、职业等级、五需求阈值与心情求和。
16. `DwarfCorp/TaskManagement/TaskManager.cs:28-313` — 任务去重、`GetBestTask` 代价式、贪心批量分配 `AssignTasksGreedy`、匈牙利算法 `CalculateOptimalAssignment`（`HungarianAlgorithm.cs`）。
17. `DwarfCorp/Tools/Planning/AStarPlanner.cs:168-360, 670-728` + `PlanService.cs:73-109` — 体素图加权 A*、取消检查、动作代价、线程化寻路服务。
18. `DwarfCorp/TaskManagement/Act.cs:20-70` + `ControlFlow/Select.cs:13-59` + `LeafActs/PlanAct.cs:13-200` + `LeafActs/FollowPathAct.cs:10-200` — 协程行为树与"规划→执行"叶子。
19. `DwarfCorp/World/Events/Scheduler.cs:12-148` — 难度预算/预告/冷却的事件导演。
20. `DwarfCorp/World/WorldRenderer.cs:283-490` + `ChunkRenderer.cs:87-132` + `Graphics/Instancing/FixedInstanceArray.cs:150-310` — 渲染管线顺序、选择缓冲、视锥区块更新、实例化与降级。
21. `DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97` + `SaveGame.cs:24-34` + `FileUtils-SaveJson.cs:13-69` — 按名字重映射的区块存档与 Newtonsoft 引用/类型序列化配置。
22. `DwarfCorp/AssetManagement/AssetManager.cs:47-218` + `FileUtils-LoadJson.cs:62-84` + `ModCompiler.cs:13-70` — 内容层叠顺序、JSON 列表加载、mod 代码内存编译。

## 14. 局限与未验证项

- **全文精读的核心文件（Read 通读完整文件）**：`DwarfGame.cs`（1–360 关键段）、`GameStateManager.cs`、`WorldManager.cs`、`WorldManager-Loading.cs`、`WorldManager-Saving.cs`、`WorldManager-Employees.cs`（1–120+）、`WorldManager-Resources.cs`（1–120）、`WorldManager-OctTree.cs`（1–140）、`WorldTime.cs`（1–120）、`WorldRenderer.cs`（1–490）、`Overworld.cs`、`OverworldMap.cs`、`OverworldGenerator.cs`、`OverworldGenerationSettings.cs`、`VoxelData.cs`、`VoxelConstants.cs`、`VoxelHandle.cs`、`VoxelChunk.cs`、`ChunkManager.cs`、`ChunkManager-Data.cs`、`ChunkUpdate.cs`、`VoxelListPrimitive.cs`、`GeometryBuilder.cs`、`WaterManager.cs`、`ChunkRenderer.cs`、`GenerateChunk.cs`、`Generate.cs`、`GenerateCaves.cs`（1–90）、`GenerateOres.cs`、`GenerateWater.cs`、`ComponentManager.cs`、`GameComponent.cs`（1–220）、`Body.cs`（1–40, 120–180）、`Physics.cs`、`CreatureMovement.cs`、`MoveType.cs`、`MoveAction.cs`、`CreatureAI.cs`、`DwarfAI.cs`、`CreatureStats.cs`、`CreatureClass.cs`、`CreatureStats-Status.cs`、`DwarfThoughts.cs`、`Dwarf.cs`、`EntityFactory.cs`、`Task.cs`、`TaskManager.cs`、`Act.cs`、`Select.cs`、`PlanAct.cs`（1–200）、`PlanService.cs`、`AStarPlanner.cs`（关键段 160–360, 560–729）、`KillVoxelTask.cs`、`FollowPathAct.cs`（1–120+）、`DesignationSet.cs`（1–150）、`Zone.cs`、`Stockpile.cs`、`BuildZoneOrder.cs`（1–110）、`Faction.cs`（1–180）、`Politics.cs`（1–120）、`Scheduler.cs`、`SaveGame.cs`、`ChunkFile.cs`、`FileUtils-SaveJson.cs`、`FileUtils-LoadJson.cs`、`AssetManager.cs`（44–260）、`AssetManager-ModDiscovery.cs`、`ModMetaData.cs`、`ModCompiler.cs`（1–60）、`VoxelLibrary.cs`（1–122）、`ResourceLibrary.cs`（1–60, 100–240）、`GameSettings.cs`、`GameStateManager.cs`、`PlayState.cs`（1–130）、`PlayState-Input.cs`、`PlayState-Render.cs`、`FixedInstanceArray.cs`（150–310）、`TiledInstanceGroup.cs`（1–110）、`InstanceRenderer.cs`、`ComponentRenderer.cs` 等约 60 个文件（其余为检索级阅读）。
- **已精读/大段精读的文件**（逐段或覆盖关键路径）：`DwarfGame.cs`（100–320 行）、`Timer.cs` 内 `DwarfTime`、`WorldManager.cs` 全文、`WorldManager-Loading.cs`、`WorldManager-Saving.cs`、`WorldManager-Employees.cs`(1-120)、`WorldManager-Resources.cs`(1-120)、`WorldManager-OctTree.cs`(1-140)、`VoxelData.cs`、`VoxelConstants.cs`、`VoxelHandle.cs` 全文、`VoxelChunk.cs`、`ChunkManager.cs`、`ChunkManager-Data.cs`、`ChunkUpdate.cs`、`WaterManager.cs`、`ChunkRenderer.cs`、`WorldRenderer.cs`（1–490）、`GeometryBuilder.cs`、`VoxelListPrimitive.cs`(1-360)、`GenerateChunk.cs`、`Generate.cs`、`GenerateCaves.cs`(1-90)、`GenerateOres.cs`、`GenerateWater.cs`、`OverworldGenerator.cs`（大部分）、`OverworldMap.cs`（大部分）、`Overworld.cs`、`OverworldGenerationSettings.cs`、`ComponentManager.cs`、`GameComponent.cs`(1-220)、`Physics.cs`(1-260 及 grep)、`CreatureMovement.cs`（构造表/代价/邻域）、`MoveAction.cs`、`MoveType.cs`、`CreatureAI.cs`(1-630, 630-815)、`DwarfAI.cs` 全文、`CreatureStats.cs`、`CreatureClass.cs`、`CreatureStats-Status.cs`、`DwarfThoughts.cs`、`Dwarf.cs`(1-90)、`Task.cs`、`TaskManager.cs` 全文、`Act.cs`、`Select.cs`、`KillVoxelTask.cs`、`PlanAct.cs`(1-200)、`AStarPlanner.cs`(160-360, 560-729)、`PlanService.cs`、`FollowPathAct.cs`(1-120 及 grep)、`DesignationSet.cs`(1-150)、`Zone.cs`、`Stockpile.cs`(grep)、`BuildZoneOrder.cs`(1-110)、`Faction.cs`(1-180)、`Politics.cs`(1-120)、`Scheduler.cs`、`ScheduledEvent.cs`(grep)、`Weather.cs`(grep)、`SaveGame.cs`、`ChunkFile.cs`、`FileUtils-SaveJson.cs`、`FileUtils-LoadJson.cs`、`AssetManager.cs`(44-260)、`AssetManager-ModDiscovery.cs`、`ModMetaData.cs`、`ModCompiler.cs`(1-60)、`VoxelLibrary.cs`(1-122)、`ResourceLibrary.cs`(1-60, 100-240)、`DwarfGame.cs` 部分、`PlayState-Render.cs`、`PlayState-Input.cs`(330-419)、`PlayState.cs`(1-130)、`FixedInstanceArray.cs`(150-310)、`TiledInstanceGroup.cs`(1-110)、`InstanceRenderer.cs`、`ComponentRenderer.cs`、`ResourceLibrary.cs`、`GameSettings.cs`(1-120, 150-290)。
- **未逐行读的子系统**：`Gui/`（96 文件自研 UI 框架）、`Sound/`、`World/Rail/`（铁轨组合与矿车寻路，约 2000 行）、`World/Gambling/`、`World/LanguageGenerator/`（仅接口级）、`GameStates/YarnSpinner/` 对话引擎、`Player/Crafting/` 具体工具、`Entities/` 下大量动物/怪物/机关实体、`TaskManagement/LeafActs` 与 `CompoundActs` 多数执行细节、`Generation/GenerateRuins.cs` & `GenerateSurfaceLife.cs`、`StatusEffects/` 与 `Diseases`、`World/Overworld/ColonyCell.cs` 等。这些不影响主架构结论，但具体数值/规则未核实。
- **推断项**：所有标 `[推断]` 的表述（如并发风险的实际崩溃概率、`ChunkFile.Remap` 对缺失类型的落点、`IsDirty` 缓存语义、静态状态对测试的影响等）为基于代码结构的分析，未经编译/运行验证；本次纪律不允许构建或运行项目。
- **文档与代码不一致处**：`README.md` 提及 `DwarfCorpFNA.sln`，实际仓库根仅见 `DwarfCorp.sln`（`ls` 结果）；`WorldManager-OctTree.cs` 名称暗示八叉树但实现以区块哈希桶为主；`ChunkManager-Data.cs:18` 留有 "Todo: Add Y axis" 但代码已支持 3D 区块。未发现 README 把未实现功能宣传为已实现的情况，但也未对 README 全部声明逐条核验。
- **行号漂移**：锚点行号基于 commit `45a1c39` 当前工作树；模板要求"符号名"优先，本文均已同时给出符号名与行号。数值（如 `NumCivilizations=5`、`MaxLiveChunks=10`、`NumPathingThreads=2`）均直接读自对应文件，但部分 UI 层默认值可能被 `GameSettings` 存档覆盖。
- **统计口径**：`.cs` 行数按 `find ... -exec cat | wc -l` 估算，包含空行与注释；"约 207 处 TODO"仅统计 `DwarfCorp/` 下的 `TODO|Todo|FIXME|HACK` 字面出现次数，未纳入全部 `##Todo` 变体；中文"字数"以 CJK 字符计。
