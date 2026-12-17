# 08-dwarfcorp 精华提炼卡（ESSENCE）

> 每条按"机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（结构/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点"展开。共 14 条；宁深勿浅。

### 精华 1：Task（全局工作）+ Act（协程行为树）的两级 AI 分层

- **机制**：`Task` 只描述"该不该做、谁做更划算、怎么判定完成"——`Category/Priority/MaxAssignable/ComputeCost/IsFeasible/IsComplete/CreateScript`（`DwarfCorp/TaskManagement/Task.cs:9-55`）；`Act` 是 C# 迭代器协程行为树——`Run()` 返回 `IEnumerable<Status>`，`Tick()` 即一次 `MoveNext`（`TaskManagement/Act.cs:20-70`），组合节点见 `ControlFlow/Select.cs:37-59`（顺序尝试到 Success）。`CreatureAI.ChangeTask` 把选中任务经 `CreateScript(Creature)` 变成行为树（`Components/AI/CreatureAI.cs:673-693`），每帧只 `Tick` 一次（`DwarfAI.cs:399-455`）。
- **设计洞察**：把"全局稀缺资源分配"（很多生物 × 很多任务）与"单个体的时序执行"（可能挂起等寻路/等动画/等电梯）拆开，二者可以独立扩展与调参；C# `yield return` 让"等待"零成本且可读，相当于自带状态机序列化点（无需手写 enum+switch）。
- **可迁移模式**：
  ```csharp
  abstract class Task { TaskCategory Cat; TaskPriority Pri; int MaxAssignable;
      float ComputeCost(Creature c); Feasibility IsFeasible(Creature c);
      bool IsComplete(World w); Act CreateScript(Creature c); }
  class Act { IEnumerator<Status> Enumerator;
      Status Tick(){ if(Enumerator==null) Init(); Enumerator.MoveNext(); return Enumerator.Current; } }
  ```
- **边界与代价**：`TaskManager.GetBestTask` 是 O(任务数) 线性扫描（`TaskManager.cs:63-99`），`AddTask` 以 `Name` 作去重键（`TaskManager.cs:33-38`）；行为树节点用 `Task.Name`/`Blackboard` 字符串键通信，重构易失配；`CreatureAI.Chat` 把 `HasValue` 条件写反（`CreatureAI.cs:787`）说明宽松的动态结构容易藏错。
- **对自研落点**：WorldBox-like 的小人/军队/国家可用"两层"：国家/村庄层 `Task`（建设、征兵、迁徙），个体层协程 `Act`（走到、采集、返回）。给任务加显式 `ulong Id`、按地块/类别分桶 + 增量代价缓存替代线性扫描。

### 精华 2：值类型 VoxelHandle + 5 字节 SoA 体素 + 位域打包

- **机制**：16³ 区块，每体素 5 个 `byte`（Types/Grass/Decal/Liquid/RampsSunlightExploredPlayerBuilt），`DataIndexOf = Y*256+Z*16+X`（`World/Voxels/VoxelData.cs:16-40`；`VoxelConstants.cs:10-67`）。`VoxelHandle` 是 `struct{Coordinate; _cache_Chunk; _cache_Index; _cache_Local_Y}`，构造时把"全局坐标→区块下标→体素下标"全部内联移位算出（`VoxelHandle.cs:26-72`），所有属性读写只做一次数组下标；写入 Type 时连带清草/清贴花、维护 `VoxelsPresentInSlice`、向下传播阳光、按需揭示与入队事件（`:387-456`）。
- **设计洞察**：体素是"每帧被读写几十万次"的热数据，SoA + 位打包 + 缓存句柄三件套让"遍历切片建网格"和"随机改一格"都局部化；`InvalidateVoxel` 只失效本层 y 与相邻区块的边界切片（`:463-507`），把"改一格"的重建成本从整区块降到 1/16 层。
- **可迁移模式**：2D 可退化为 `Chunk(16×16)` + `byte[] Terrain/Overlay/Liquid/Flags`；句柄 `struct TileRef{ushort x,y; TileChunk chunk; int idx;}` 或纯坐标+世代校验；保留"每层非空计数"让草/水/网格遍历跳过空行（`ChunkUpdate.cs:32-35`；`WaterManager.cs:159`）。
- **边界与代价**：句柄持有裸区块引用，存档反序列化需 `[OnDeserialized]` 重建（`VoxelHandle.cs:114-118`）；区块被重建/换位后旧句柄失效；`VoxelType` ID 重排会让旧 ID 错位（`VoxelLibrary.cs:79-108`；`ChunkFile.Remap` 只按名字尽力修，`ChunkFile.cs:54-71`）。
- **对自研落点**：WorldBox-like 地块以 2D 为主，建议 `Tile + TileType + liquid/plant/flag` 位域；保留"按行跳过空行"与"改格只失效该层/该块"的缓存策略，句柄要带世代或只在执行期短生命周期使用。

### 精华 3：切片级网格缓存 + 可见区块 LRU 的体素渲染三层缓存

- **机制**：`VoxelData.SliceCache[16]` 按 y 层缓存 `RawPrimitive`；重建时命中即复用、未命中只重算该层并 `RawPrimitive.Concat`（`VoxelListPrimitive.cs:183-242`）。`ChunkRenderer.Update` 每帧视锥求交维护 `RenderList`，新可见区块 `InvalidateChunk`，不可见区块置 `Visible=false`、记 `RenderCycleWhenLastVisible`（`ChunkRenderer.cs:87-132`）；重建线程跳过 `!Visible`，`liveChunks > MaxLiveChunks(10)` 时按最久可见排序丢弃 GPU primitive（`ChunkManager.cs:177-192`）。`WorldRenderer.SetMaxViewingLevel` 在切片层改变时只失效旧/新两层（`WorldRenderer.cs:591-612`）。
- **设计洞察**：把"数据（VoxelData）→ 网格（SliceCache/Primitive）→ 绘制列表（RenderList）"拆成三级缓存，每级有自己的失效规则与容量限制；游戏确实能在 3D 体素上跑 2.5D 切片体验，靠的就是"切片 y 是独立缓存单元"。
- **可迁移模式**：`dirtyRows: Set<int>` + `rowMeshCache: RowMesh[16]`；`Visible && Dirty` 才重建；`maxLiveChunks` 限制常驻网格；视锥/屏幕外直接丢弃。伪代码：
  ```
  onVoxelChanged(c,x,y,z): cache[y]=null; if border: neighbor.cache[y]=null; enqueue(c)
  rebuildThread: pop c; if !c.visible continue; for y in 0..maxViewing: if cache[y]==null cache[y]=buildRow(c,y); c.primitive=concat(cache)
  evict: while live > maxLiveChunks: discard least-recently-visible not-visible chunk primitive
  ```
- **边界与代价**：DwarfCorp 在后台线程直接创建/销毁 GPU primitive（`ChunkManager.cs:178`；`VoxelChunk.cs:105-127`），依赖 `PrimitiveMutex`，在现代渲染 API 下风险高；新网格器 `GeometryBuilder` 默认未启用（`Debugger.cs:37`），旧 920 行网格器承担了光照/AO/草 fringe 全部复杂度。
- **对自研落点**：2D 中网格构建很快，可单主线程分帧（每帧预算 N 行/块）；仍建议保留 `rowDirty` 标记、每块网格缓存与"屏幕外不建"；GPU 上传一律主线程。

### 精华 4：顶点光照缓存 + 四边翻转平滑 AO + 草边缘的"程序化体素质感"

- **机制**：`VoxelListPrimitive` 用 `Cache.LightCache`（key=体素顶点偏移后的邻格坐标，`GetCacheKey` `:258-272`）缓存每个顶点的 `VertexColorInfo{Sun/Ambient/Dynamic}`（`:417-431`）；当 `Ambient[0]+Ambient[2] > Ambient[1]+Ambient[3]` 时对四边形换用 `FlippedIndexes` 剖分来让 AO 梯度沿另一条对角线（`:449-459`）；顶面按"邻接已探索顶点数"决定是否画纯黑遮罩或完全隐藏（`exploredVerts`，`:496-598`）；草边缘按四方向画水平/垂直 fringe，用 `FringePrecedence` 决定谁覆盖谁，并处理四个对角（`:660-842`）；所有位置都会加 `VertexNoise.GetNoiseVectorFromRepeatingTexture` 做轻微扰动避免机械感（`:437-439`）。
- **设计洞察**：在无光照贴图、无 SSAO 的硬件上，用"每顶点 3 色 + 四边剖分翻转 + UV 瓦片过渡 + 草 fringe 几何"这套纯 CPU 工序做出层次感；"探索遮罩"用顶点色而非贴花（节省一个 draw）。注释还保留了对设计的自省："Apparently being unexplored hides all grass and decals. Is that the behavior we actually want?"（`:574`）。
- **可迁移模式**：2D tile 版的等价物是"四角 AO 位掩码 + 自动过渡贴图（Wang tiles）+ 边缘覆盖物（草/雪）的优先级表"；把"邻接状态 → 图块变体"做成 16 或 256 项的查表，渲染时零逻辑。
- **边界与代价**：代码量大（920 行）且与 `BoxPrimitive` 顶点分类强耦合；新 `GeometryBuilder` 的模板面方案更可维护但未接全（`GeometryBuilder.cs:19-143`）；顶点字段多（`ExtendedVertex` 含 Position/Color/Tint/UV/Bounds）。
- **对自研落点**：用 `autotile` 邻接位掩码查表生成 tile 变体（16/47/256 图块方案），边缘叠加独立层（草、花、路）并按优先级覆盖；位置加轻微噪声/变体选择。

### 精华 5：0–8 液面的逐体素液体 CA（带随机访问序与跳层）

- **机制**：`WaterManager` 常量 `maxWaterLevel=8, inWaterThreshold=5, threeQuarter=6, half=4, quarter=2`（`WaterManager.cs:18-24`）。每轮对所有区块逐 y；`LiquidPresent[y]==0` 跳过整层（`VoxelHandle.cs:298-334` 维护计数）；(x,z) 遍历顺序取 16 种预洗牌排列之一（`WaterManager.cs:66-76, 161`）；规则：液面 ≤1 以 1% 蒸发；下方空则下落（能全装就全下，装不下补满下方）；否则液面 >1 时按随机置换的 4 邻找更低液面的空格，搬 `level * spreadRate`（水 0.5、岩浆 0.1–0.2）并 `break` 每轮只流一格；水/岩浆相遇成 Stone（`HandleLiquidInteraction` `:78-87`）；每次更新后 `RebuildLiquids`。
- **设计洞察**：用极简规则 + 随机构序获得近似各向同性的流动，避免固定扫描方向造成的"水往一边跑"；液面 0–8 用 6 bit 存进体素字节，天然与体素数据一体；所有更新在独立线程，飞溅事件通过线程安全队列交回主线程（`:48-59, 89-127`）。
- **可迁移模式**：
  ```
  for y in activeRows: for (x,z) in shuffled(16×16):
    if empty && liquid>0:
      if level<=1 && rand<0.01: evaporate/lava→stone
      if below empty: pour down (fill below, carry remainder) ; splash
      else if level>1: for n in perm(4-neighbors): if neighbor.empty && neighbor.level<level: move=floor(level*rate); break
  ```
- **边界与代价**：无压强/连通器概念，横向搬运取整会损失少量水（`(int)(level*0.5)`）；每轮遍历**所有区块**（`UpdateWater` `:147`）且 `RebuildLiquids` 每块每轮重建液体网格，大图是隐性瓶颈；水线程与主线程对 `SliceCache` 仅靠 `lock`（`VoxelChunk.cs:35-39`）。
- **对自研落点**：WorldBox-like 的 2D 水更简单（单层水位+流速），但同样应"只跳过无液体块、随机或交错更新序、加蒸发/扩散率、把视觉重建合并到主线程"；避免每轮全图遍历，改用活跃块集合/队列。

### 精华 6：Overworld 两阶段世界生成（宏观场 → 体素规则）

- **机制**：宏观 128×128 `OverworldCell[,]` 存 `Height/Temperature/Rainfall/Faults/Erosion/Weathering/Biome/Faction`。`OverworldGenerator.GenerateWorld`（`OverworldGenerator.cs:158-283`）：`GenerateHeightMapLookup`（四频率 Perlin 叠加 + 0.1 悬崖量化，`OverworldMap.cs:63-91`）→ 温度域扭曲 → `Voronoi` 3 条断层线 → `Erode` 1000 场雨、每场 3 采样起点、最长 250 步、速度 `0.1*g+0.7*v+0.2*rand`（`:365-419`）→ `h = lookup * Faults * Erosion + Weathering` clamp[0,1]（`OverworldMap.cs:93-101`）→ `CalculateRain` 行扫描水汽（`:285-313`）→ `GetBiomeForConditions(temp,rain,height)` → 火山 → 派系落子与洪泛扩张（`SeedCivs/GrowCivs` `:579-609`）。微观阶段 `GenerateChunk` 对每 (x,z) 用 `WorldToOverworld = worldXZ/16 + origin`（`OverworldMap.cs:257-260`）插值高度/群系，`biome.SubsurfaceLayers` 分层、`SoilLayer` 表层、噪声成簇撒草、海平面下水/冰；再用 3D 噪声生成洞/矿（`GenerateCaves.cs:27-90`；`GenerateOres.cs:18-60`）。
- **设计洞察**：把"大陆尺度气候/侵蚀/文明"放在低分辨率 2D 场里用图像算法（Distort/Blur/Voronoi）解决，再作为参数喂给高分辨率体素生成；群系 JSON（`BiomeData`）把"土/亚表层/草/植被/岸/冰/岩浆"全部数据化，同一套生成器即可生成十余种群系；`GetBiomeAt` 甚至用 `biome-blend.png` 图做边界混合（`OverworldMap.cs:274-290`）。
- **可迁移模式**：`macroField[N][N]`（高度/温度/湿度/文明归属）+ `macroToWorld(x,z)=world/scale+origin`；群系表 `Biome{soil, subsurf layers[], grassDecal, vegetation[], shore, ice}`；侵蚀用 N 场随机雨滴 walk；文明扩张用邻接洪泛/元胞自动机。对 WorldBox-like 正合适：**宏观历史层和微观地块层用同一套坐标映射但不同分辨率**。
- **边界与代价**：侵蚀 1000×250 步在 128² 网格上是 O(10⁵) 级且串行（作者因此开后台线程，`:77-94`）；体素层种子来自全局 `MathFunctions.Random`（`WorldManager-Loading.cs:360`），同一世界名重开不保证一致；`GenerateSurfaceLife/GenerateRuins` 等仅抽样，具体分布未全读。
- **对自研落点**：直接采用"宏观场（政治/气候/群系）+ 微观地块"的分层；宏观层可 256²~512²，事件/国家演变只更新宏观场并下发少量差分给地块层；世界名/种子显式存入 Overworld 并驱动全部随机流（含微观），以便分享与回放。

### 精华 7：需求—状态—想法—罢工/离职的可解释心情链

- **机制**：`Status` 五阈值（Hunger 95/15、Energy 99/15、Happiness 49/20、Health 0.8/0.15、Boredom 20/15，`CreatureStats-Status.cs:13-67`）；`DwarfThoughts.Update` 清过期思想并 `Happiness = 50 + Σ modifier`（`DwarfThoughts.cs:58-66`）；`DwarfAI.Update` 对不满做出反应：饥饿→`SatisfyHungerTask`、精力→`SatisfyTirednessTask`、无聊→`IdleTasks` 加权表（`DwarfAI.cs:352-397`）；无任务时若 Happiness 满足则解除罢工，若不满每帧 15% 概率进入 `IsOnStrike`，罢工累计 `HoursUnhappyBeforeQuitting=4` 小时（真实分钟推进 `UnhappinessTime`）则打印"最后一根稻草"并离职（`:458-528`）；欠薪通过 `OnNotPaid` 加 -25×天数 Thought（`:609-622`）；朋友死亡给全员 -25（`WorldManager.cs:243-244`）；`Dwarf.Update` 把"精力/饥饿不满"映射为临时属性减益（`Dwarf.cs:168-191`）。
- **设计洞察**：心情不是黑箱函数而是"若干可读的 Thought 的线性和"——UI 可直接显示原因（"最后一根稻草: <thought.Description>"），平衡时只调 Thought 数值；需求→行为是"任务生成"而非硬编码状态机，因此能与全局任务队列竞争优先级。
- **可迁移模式**：`thoughts: List<{text, expiresAt, delta}>`；`happiness = base + Σ delta`，取负向 top-1 作为"离职理由"；每个需求用 `Satisfied/Dissatisfied/Critical` 三档生成不同优先级任务；把"减益"作为按需求动态计算的临时属性修正而非永久修改。
- **边界与代价**：罢工概率按**帧**掷骰（`:501`），帧率与倍速会影响触发率；`Dwarf.Update` 每帧重建 "status" 调整（`Dwarf.cs:155-191`）产生 GC；`DwarfAI.Update` 不调 `base.Update`（`:337`），与基类需求逻辑分叉且溺水参数硬编码 `0.01f`（`:532` vs `CreatureAI.cs:432` 用设置值）；`Dwarf.Update` 饥饿伤害用 `DateTime.Now`（`Dwarf.cs:183-187`）不受游戏时间/暂停约束。
- **对自研落点**：WorldBox-like 可把"Thought"用于国家/村庄/角色三层（如"赋税过重 -5""被邻国羞辱 -20""近期胜利 +10"），配阈值事件（抗议/叛乱/宣战）；所有概率事件改成 `1 - exp(-rate*dt)` 或每周期 tick 掷骰。

### 精华 8：难度预算式世界事件导演（Director）

- **机制**：`Events.Scheduler`（`World/Events/Scheduler.cs:10-148`）维护 `CurrentDifficulty=5 / TargetDifficulty=5 / MaxDifficulty=30 / DifficultyDecayPerHour=0.5 / MaxForecast=2 / MinSpacingHours=1 / MaxSpacingHours=4 / MinimumStartTime=8`。每游戏小时：`TargetDifficulty = 0.1*Max + 0.9*Target`（缓慢收敛到 3）；`Current = max(Current-0.5, 0)`；到期预告 `PopEvent → ActivateEvent` 时 `Current += event.Difficulty`（可为负，如商队 -10）并 `Trigger(world)`；`AddRandomEvent` 用 `ForecastDifficulty(now)` 对未来每项按小时衰减再累加，筛选 `forecast + ev.Difficulty <= TargetDifficulty` 后按 `Likelihood` 加权抽签；排除与上一条同名；`AllowedTime` 仅白天/仅夜晚会顺延小时；冷却 `CooldownHours`。事件内容由 JSON `$type` 指定子类（`DwarfCorpContent/World/Events/SendTradeEnvoy.json`）。
- **设计洞察**：把"事件强度"连成能量预算：冲突事件消耗预算（+Difficulty），和平商队反而充值（-10），所以打完仗后更容易来商队，而和平久了会自动攒出大袭击；既防止随机扎堆也保证长期均值；预测函数与显示面板（控制台 FORECAST，`PlayState-Input.cs:415-418`）共用同一套逻辑，透明度高。
- **可迁移模式**：
  ```
  hourly: target = 0.1*max + 0.9*target; current = max(current - decay, 0)
          while forecast.Count < 2: ev = weightedPick(events where forecastD(now)+ev.diff <= target)
          if forecast[0].date < now: current += ev.diff; ev.trigger()
  forecastD(now): d = current; t = now
          for e in forecast: d = max(d - decay*(e.date-t).hours, 0); d += e.diff; t = e.date
  ```
- **边界与代价**：事件是"预告式"（最多 2 条），玩家可预知；事件行为全在 C# 子类（`ScheduledEvent.cs:193-222`），JSON 不能表达新逻辑；随机来自全局 `MathFunctions.Rand`，不保证确定性。
- **对自研落点**：这是 WorldBox-like"世界导演"的现成模板：把战争、瘟疫、天灾、商队、移民潮、宗教复兴都作为 JSON 事件，用难度/繁荣/人口预算调节；可进一步把预算拆成多个通道（军事/经济/生态）。

### 精华 9：TaskManager 的代价式分配（贪心 + 匈牙利 + 抢占）

- **机制**：`GetBestTask` 过滤职业/满员/完成/可行性/优先级后按 `cost*(1+已分配数)` 选（`TaskManager.cs:63-99`）；`AssignTasksGreedy(newGoals, creatures, maxPerDwarf=100, maxToAssign)` 为"每个生物×每个目标"算代价（不可行 +1e10；目标代价 + 自己已有任务代价之和）并各自排序，随机轮转生物取当前最优可行者，直至没有或达上限（`:186-313`）；另有 `AssignTasks` 每轮用 `CalculateOptimalAssignment` 构建 `max(agents,goals)²` 代价矩阵（`cost*100 + 不可行99999 + 睡眠99999 + 已有任务数`）并调匈牙利算法 `FindAssignments()`（`:320-430`）；`CreatureAI.PreEmptTasks` 每 4 真实秒检查更高优先级任务并抢占（当前若可重试则先 `ReassignCurrentTask`），同时喝药水（`CreatureAI.cs:185-236`）。
- **设计洞察**：DwarfCorp 提供了三种分配算法并明确取舍——在线每帧用 O(T) 的 `GetBestTask`（只在无任务时调，`DwarfAI.cs:514-517`），批量事件（威胁→击杀）用贪心 `AssignTasksGreedy`（`Faction.cs:108-122`），需要最优的旧接口留了匈牙利法；成本以"距离² + 类型特性"为主，鼓励就近与"浅层优先"（`KillVoxelTask.cs:83-86`）。
- **可迁移模式**：WorldBox-like 的"很多村民 × 很多工作"可照搬"分桶（按职业/距离网格）+ 贪心代价"，每 N 帧重算一次；批量军队/国家任务用贪心即可；真正需要最优匹配（如婚配、配送）再上匈牙利（O(n³) 只适合小规模）。
- **边界与代价**：`GetBestTask` 无空间索引，任务数大时是 O(N×生物) 量级；`AddTask` 用 `Name` 去重（`:33-38`）而非 ID；`IsFeasible` 每任务各自实现、可能重复计算（`KillVoxelTask` 才加了脏缓存）；`TaskManager.Update` 2048 窗口在任务数千时会有"多帧才巡检一轮"的延迟。
- **对自研落点**：保留"代价 = 距离项 + 类别项 + 拥挤项"的可读公式；把任务按地块/类别建索引；优先级抢占要有冷却避免抖动（DwarfCorp 用 4 秒周期）。

### 精华 10：加权可取消的体素图 A*（能力表驱动邻接 + 服务线程池）

- **机制**：图节点 `MoveState{Voxel, VehicleType, Rail, PrevRail, Tag}`，边 `MoveAction{SourceState, DestinationState, MoveType, Diff, InteractObject, CostMultiplier}`（`MoveAction.cs:11-90`）；邻接由 `CreatureMovement.GetMoveActions` 读取 3×3×3 邻域并按该生物 `Actions[MoveType]{CanMove, Cost, Speed}` 生成（`CreatureMovement.cs:321-421`）；代价 `GetDistance = |a-b|²*actionCost + actionCost`（`AStarPlanner.cs:713-719`）；`f = g' + weight*(heuristic + (非载具?100:0))`（`:343`），`PlanAct` 每次随机权重 1–3（`PlanAct.cs:55`）；`MaxExpansions=10000`、每 10 次扩展调 `continueFunc` 可取消、订阅失效即 `Cancelled`（`AStarPlanner.cs:252-261`；`PlanService.cs:81-92`）；目标用 `GoalRegion` 四实现（`PlanAct.cs:86-102`）；`PlanService` 用 `Service<,>` 工作池（`NumPathingThreads=2`）。
- **设计洞察**：把"生物能怎么走"完全参数化（矮人开 `Teleport/ClimbWalls/EnterVehicle/RideVehicle` 并改 Cost/Speed，`Dwarf.cs:47-60`；电梯边按队列长度加价 `CreatureMovement.cs:571`；敌门可 `DestroyObject`，`CreatureMovement.cs:383-407`），同类寻路就能服务矮人、动物、飞行怪、乘矿车者；规划完全不阻塞主线程，失败还能退化为贪心局部步（`PlanAct.ComputeGreedyFallback` `:104-160`）。
- **可迁移模式**：`MoveType` 枚举 + `ActionStats{CanMove,Cost,Speed}` 字典；`GoalRegion{IsInGoalRegion, Heuristic, IsReversible}`；请求带 `Subscriber` 与 `maxExpansions/weight`；工作池 `Service<TReq,TRes>`；取消检查按扩展步数摊销。
- **边界与代价**：`Dig` 与 `HighJump` 邻接代码被注释（`CreatureMovement.cs:773-782, 797-880`），所以 A* 不会挖穿地形；`GetInverseMoveActions` 自述"Very, very slow"（`:892-984`）；`FindPath` 中反向搜索开关被硬置 `use_inverse=false`（`AStarPlanner.cs:674-675`）；`OpennessHeuristic` 现为死代码（`:568-652`）；`AStarPlanner.Path` 每次请求重建传送门局部 OctTree（`:179-184`）。
- **对自研落点**：2D WorldBox-like 若要"可破坏地形寻路"，建议把"破墙"作为高代价边（或干脆只作任务，学 DwarfCorp 现在的结果），并为稠密大地图加分层/跳跃点搜索（HPA*）或流场（flow field）以支持成百上千单位。

### 精华 11：自写 AABB 物理：固定子步、休眠、SAT MTV 与梯度脱困

- **机制**：`Physics` 是 `GameComponent`，AABB 质点（`Dwarf` 0.5³、质量 1、重力 (0,-10,0)、线性阻尼 0.999，`Dwarf.cs:20-21`）。每帧 `dt=ElapsedGameTime`，`numTimesteps=min(5,max((int)(dt/FixedDT),1))`，循环 `numTimesteps*velocityLength` 次：`Move(FixedDT/velocityLength)` → 碰撞 → 越界反弹/死亡 → 摩擦（`|Vy|<0.1`）→ `ApplyForce(Gravity)` → 阻尼（`Physics.cs:162-240`）；低速（|v|²<0.05）持续 5 真实秒即休眠（`:130-155`）；与体素碰撞用 SAT 三轴求 MTV（`TestStaticAABBAABB` `:443-539`），`Collide` 推 0.5 穿透并加 60 倍法向冲量（`:338-364`）；若中心已在实心内改用"邻域空/实梯度"推离（`:412-433`）；液体中给 25 向上浮力并压速度（`:299-314`）；`RotateY` 朝向用 `atan2` + `Slerp 0.1`（`:268-287`）。
- **设计洞察**：对体素世界而言，碰撞体只用 AABB 与"曼哈顿 7 邻域"体素查询（`HandleCollisions` `:366-407`）成本极低，并有两个后备路径处理穿透；用速度放大子步数（`numTimesteps*velocityLength`）是保证高速物体不穿墙的廉价技巧；休眠让大量静止实体零成本。
- **可迁移模式**：
  ```
  steps = clamp(dt/FixedDT, 1, 5) * max(|v|,1)
  repeat steps: pos += v*FixedDT/max(|v|,1); collide AABB with neighboring voxels; gravity; damping
  if |v|² < eps for 5s -> sleep; wake on force/transform change
  ```
- **边界与代价**：仍会穿透（作者自注"Assume that if velocity is small, we're standing on ground (lol bad assumption)" `:209-214`）；`Collide` 的 `Friction` 乘在 X/Z 上而不含 Y（`:359`）；`CheckLiquids` 每次 `new VoxelHandle`；物理更新混在组件树递归里（先子后己），依赖顺序不显式可见。
- **对自研落点**：WorldBox-like 单位多但物理简单（格点/连续混合），可用"位置积分 + 格子查障 + 休眠"；若做角色 AABB 物理，保留子步上限与休眠；不要照抄真实时间休眠计时（`TimerMode.Real`）——应与游戏时间/暂停一致。

### 精华 12：JSON 内容库 + 名称重映射存档 + 覆盖式 Mod 挂载

- **机制**：所有规则对象（Voxel/Biome/Resource/Class/Race/Species/Craft/Zone/Designation/Event/Difficulty/Equipment）位于 `DwarfCorpContent/World/**/*.json`（424 个 JSON），由 `Library` 的 `partial` 静态类在首次使用时 `FileUtils.LoadJsonListFromDirectory<T>(dir, null, x => x.Name)` 装入 `Dictionary<string,T>`（`VoxelLibrary.cs:68-111`；`ResourceLibrary.cs:15-32`）。`AssetManager` 构造 `DirectorySearchList`：已启用 mod 在前、`BaseContent` 最后（`AssetManager.cs:55-62`），`EnumerateAllFiles` 按此顺序产出（`:207-218`），`LoadJsonListFromDirectory` 对重名"先到先得"、后者忽略（`FileUtils-LoadJson.cs:62-84`）→ mod 覆盖基础内容。存档的每区块 `ChunkFile` 存 5 个 byte 数组 + `Dictionary<int,string>` 名字表，读档时 `Remap` 把旧数字 ID 映射到当前库的新 ID（`ChunkFile.cs:17-97`）。`PlayData`/`Metadata` 存运行时对象图（Newtonsoft `TypeNameHandling.Auto + PreserveReferencesHandling.Objects`，`FileUtils-SaveJson.cs:47-69`），mod 类型通过 `TypeNameSerializationBinder` 以 `IdentifierString` 绑定（`:25-45`）。
- **设计洞察**：这是"数据定义规则、代码只做解释器、存档尽量抗内容更新"的完整闭环：名字做稳定 ID，数字 ID 只是运行时缓存；mod 既覆盖数据也通过 `[EntityFactory]/[UpdateSystemFactory]/[ContextCommand]` 注入代码（`AssetManager.cs:136-151`）；内容调整后旧档仍可读（前提是名字未改）。
- **可迁移模式**：`Content/<Category>/<Name>.json` + 静态 `Library` 字典（名称主键）；`ModSearchList = [enabled mods..., base]`，同名先到先得；存档 `{idMap: [[id,"Name"],...], bytes: base64}`；对象图存档改为"显式 ID 引用 + 类型注册表"（不要用 `AssemblyQualifiedName`）。
- **边界与代价**：`Library` 静态全局不可多实例；`VoxelType.ID` 在加载时重排（顺序=目录枚举顺序，跨平台/文件系统不保证一致，[推断]），只能靠存档名字表兜底；`GetVoxelType(short id)` 无越界检查（`VoxelLibrary.cs:116-120`）；`TypeNameHandling.Auto` 有安全与重构风险；mod 代码以完整 .NET 权限在进程内 `CodeDom` 内存编译运行（`ModCompiler.cs:11-60`）。
- **对自研落点**：优先做"名称/字符串 ID + 显式注册表"的存档，避免数字 ID 依赖；mod 采用数据优先（JSON/脚本），代码 mod 用沙箱或插件程序集按需加载；内容覆盖顺序在启动日志中打印出来，便于排查"谁覆盖了谁"。

### 精华 13：以区块为桶的实体空间索引 + 相机邻近更新

- **机制**：每个 `VoxelChunk` 持 `Components` 与 `RootEntities` 两个 `HashSet<GameComponent>`（`VoxelChunk.cs:27-28`）；包围盒变化或跨区块时由 `WorldManager.Add/RemoveGameObject(LastBounds)` 迁移（`WorldManager-OctTree.cs:11-82`）；查询按包围盒/视锥求出覆盖区块，仅遍历这些区块的集合并用 `HashSet` 去重（`:84-140`；`WorldRenderer.cs:290-292`）；`ComponentManager.Update` 只更新相机 `EntityUpdateDistance=128` 盒内的根实体（`ComponentManager.cs:253-265`），其余实体保持"冻结"。
- **设计洞察**：在体素世界里复用已有的区块划分做宽相碰撞/拾取/更新筛选，不需要独立空间哈希；"只更新相机附近"对模拟完整性是妥协（远处不上 AI/物理），但为单机殖民地游戏换来了稳定帧率，且"远处实体属于休眠背景"在语义上可接受——读档/回到视野时再恢复（`BehaviorTimer` 随机 3–8 秒错峰，`CreatureAI.cs:26`）。
- **可迁移模式**：`chunk.entities: Set<EntityId>`；`moveEntity(e): if chunkKey changed: remove old chunk(s), add new`；`query(box): for chunk in chunksIn(box): union chunk.entities filter intersects`；活跃集 `nearCamera` 按 LOD 分级（AI tick 频率随距离下降）。
- **边界与代价**：`HashSet<GameComponent>` 在实体迁移时需反复锁 `chunk`（`WorldManager-OctTree.cs:16-24`）；`WorldRenderer` 每帧为视锥查询新建 `HashSet` 并构造多个 LINQ 序列；`UpdatePaused` 却遍历全部 `Components.Values`（`ComponentManager.cs:310-320`）；`EnumerateAll().OfType<T>()` 的线性类型查找在组件树深/大时是隐性 O(n)。
- **对自研落点**：WorldBox-like 用"地块桶 + 每桶实体列表/ID 数组"，活跃区按相机或玩家交互区，远区降频到秒级 tick；避免每帧分配集合（对象池/复用缓冲）。

### 精华 14：3D 体素世界的 2.5D 切片视图 + GPU 选择缓冲拾取

- **机制**：`MaxViewingLevel` 决定一个水平裁剪平面（`WorldRenderer.cs:336-345, 389-408`）：`DefaultShader.ClipPlane/ClipPlane.ClippingEnabled` 裁掉上方，`GhostClippingEnabled` 给上方地形幽灵半透明；`SetMaxViewingLevel` 只失效新旧切片并把跨越层级的区块重新入队（`:591-612`）；玩家用 `SliceSelected` 直接把切面设到鼠标体素 `Y+1`（`PlayState-Input.cs:282-296`）。拾取用 `SelectionBuffer`：每帧把地形区块、组件、实例化物体以 ID 颜色绘到离屏 RT，右键/左键按屏幕坐标读 ID 再查 `ComponentManager.FindComponent`（`WorldRenderer.cs:327-364`；`ComponentManager.cs:155-174`；`PlayState-Input.cs:98-122`）。
- **设计洞察**：同一个 3D 世界通过"切片 + 幽灵"获得 DF 式的 2D 可读性而无需维护第二套数据；GPU 拾取把"成千上万实体点选"的复杂度交给显卡一帧，CPU 只处理命中 ID。
- **可迁移模式**：2D 世界可借鉴"分层/切面显示"（地表/地下/政治视图共用一份数据，渲染时按层过滤）；拾取在 2D 中可用"格子坐标→桶内实体"直接 O(1)，但 ID 颜色 RT 法对密集/重叠精灵仍适用（RenderTarget 颜色编码）。
- **边界与代价**：SelectionBuffer 每帧多画一遍世界（地形+组件+实例），低端机是固定开销；`SetMaxViewingLevel` 每次切层遍历所有区块失效切片（O(区块数)）；`WorldRenderer.Render` 每帧计算 `lastWaterHeight` 与 `WaterRenderer.GetVisibleWaterHeight`（`:306-319` 注释自嘲）；动态光只取最近 15 盏（`:237-267`）——超出范围的光源不显示且无提示。
- **对自研落点**：先做"一份数据、多种视图过滤"（政治/地形/资源/地下层），不要复制状态；拾取用空间桶查询即可，若单位 >数千再考虑 ID 颜色或实例化 ID 缓冲。

### 精华 15（附加）：事件驱动的"公司现金流"经济与 Thought 反馈闭环

- **机制**：公司 `Company{Funds, Information}`（`World/Economy/Company.cs:5-17`）；玩家初始资金 300（`WorldManager-Loading.cs:342`）；`Hire` 预扣 4 小时工资、`HireImmediately` 生成矮人并给 4 小时工资（`WorldManager-Employees.cs:23-78`）；每日 `NewDay → PayEmployees` 逐人扣薪、没钱则欠薪 Thought（`-25×天数`，`DwarfAI.cs:609-622`）；员工 `CollectPay` 行为把钱从公司金库"取"到个人钱包并把 `Coins` 实体抛出（`World/Economy/Payroll/CollectMoney.cs:38-66`）；`FireEmployee` 退 4 小时工资；监管上限 `Σ(管理岗 Intelligence)+4`（`WorldManager-Employees.cs:87-95`）；交易使节带 `TradeMoney/TradeGoods/TributeDemanded` 并与 Yarn 对话集成（`TradeEnvoy.cs:16-34`）。
- **设计洞察**：把"发薪"做成货币在两个账本（公司 `Funds` 与个人 `Money`）间通过一个可中断行为移动，而不是抽象扣数；这样"缺钱→欠薪→心情→罢工/离职→缺人→产能下降"形成可见的闭环，玩家能从行为与飘字读出因果。
- **可迁移模式**：`Ledger` 分离"金库/个人钱包"；每日结算事件生成"取薪 Task"；Thought 记录经济委屈；用"预付 4 小时"降低刚招到人就跑/负资产的穿帮。
- **边界与代价**：`WorldTime.Update` 的 `.Milliseconds` bug 会让"每日"触发时机异常（`WorldTime.cs:71`）；`CollectMoney` 允许在无钱时失败并写 `FailureRecord`；个人 `Money` 目前几乎无消费出口（[推断]，仅交易/统计），经济闭环较浅。
- **对自研落点**：WorldBox-like 若做"国家/村庄经济"，可保留"薪/税每日结算 + 欠薪/重税→不满 Thought→事件"的最小闭环，先不做复杂市场；把"账本实体化"仅用于关键叙事，避免过度模拟。

### 精华 16（附加）：区域（Zone）= 体素集合 + 实体列表，及其库存/建造订单模型

- **机制**：`Zone{ID, Voxels: List<VoxelHandle>, ZoneBodies: List<GameComponent>, IsBuilt, TypeName}`（`World/Zones/Zone.cs:12-29`）；`Stockpile` 的容量=体素数×32、木箱数=`clamp(TotalCount/32,1,Voxels.Count)` 并按螺旋顺序摆放（`Stockpile.cs:27-28, 108-147, 191-248`）；`BuildZoneOrder{ToBuild, PutResources, VoxelOrders, WorkObjects, BuildProgress, ResourcesReservedFor}`，材料需求 `max(count*Voxels*0.25,1)`（`BuildZoneOrder.cs:11-63`）；标记 `DesignationSet` 以打包坐标键存 `{Voxel, Type, Tag, Task}`（`DesignationSet.cs:14-21, 43-90`）；`KillVoxelTask` 入队/出队同步标记（`KillVoxelTask.cs:101-114`）。
- **设计洞察**：没有"房间网格/寻路区域"的复杂系统，区域就是一组体素句柄；"库存"是纯逻辑 `ResourceSet`（随区域销毁才实体化成 `ResourceEntity` 堆），渲染与逻辑解耦；"建造"是订单对象带资源预留与进度，完成后一次性 `CompleteRoomImmediately` 写所有体素。
- **可迁移模式**：`Zone{voxels, bodies, isBuilt}`；`Stockpile{capacity=voxels*K, resources}`；`BuildOrder{zone, required, delivered, progress}`；designation 与 task 双向链接，取消/完成/体素被毁三处同步清理（`WorldManager.OnVoxelDestroyed` `WorldManager.cs:366-387`）。
- **边界与代价**：`DesignationSet.EnumerateDesignations(Voxel)` 在网格重建时被逐体素调用并 `ToList()`（`VoxelListPrimitive.cs:334-335` 的 TODO），应把标记挂到区块；`Stockpile.HandleBoxes` 每帧检查与增删；`SpiralVoxels` 每次 `AddVoxel` 重算 O(n²)（`Stockpile.cs:191-248, 296-301`）；库存计数 `CachedResourceTagCounts` 依靠人工增量维护（`:275-282`），易漂移。
- **对自研落点**：用小规模显式集合表示"建筑/领地/房间"即可，不必上网格连通性算法；但要给标记/订单建"每地块反查"索引并做周期对账（Checksum）防漂移。
