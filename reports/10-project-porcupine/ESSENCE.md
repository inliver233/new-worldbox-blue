# 10-project-porcupine 精华提炼卡（ESSENCE）

> 每条：机制（带真实锚点）→ 设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。路径相对 `repos/10-project-porcupine/`。

### 精华 1：以“房间”而非“瓦片”作为环境模拟单元

- **机制**：`Tile.Room` 引用 + `RoomManager.DoRoomFloodFill/ActualFloodFill` 的 BFS 泛洪识别房间（`Assets/Scripts/Models/Area/RoomManager.cs:203-389`、`456-556`）；墙/门/气闸门/气泵/通风口的 `EnclosesRooms=true`（`Furniture.xml` 的 `<EnclosesRooms>`，读取于 `Assets/Scripts/Models/Buildable/Furniture.cs:718-721`）阻断 BFS（`RoomManager.cs:473-478`、`523`）；碰到“向下直通底部的 Empty 瓦片”即判定漏气并整片归还 `OutsideRoom`（`RoomManager.cs:506-538`、`Assets/Scripts/Models/Buildable/Tile.cs:473-488`）。房间内气体在 `AtmosphereComponent`、温度在 `TemperatureDiffusion` 以房间对稀疏矩阵模拟（`Assets/Scripts/Models/Area/TemperatureDiffusion.cs:21`、`145-179`）。
- **设计洞察**：玩家直觉里的“房间/密封”是离散事件（封墙、拆墙），不是每帧的格点物理；把模拟粒度对齐到玩法粒度，复杂度从 O(瓦片) 降到 O(房间+边界)，同时让“气闸/失压/控温”这些玩法自然成立。
- **可迁移模式**：`Tile.roomId`（稳定 ID，非对象引用/下标）+ `room.tiles`；`enclosesRoom` 属性；`floodFill(sourceTile, splitting)`；房间增删事件驱动温度/寻路/气体数据失效。
- **边界与代价**：房间内无压力梯度与温度梯度；封/拆墙时 BFS 可能 O(连通区域)；本项目房间 ID 用 List 下标（`Room.cs:32-38`），存档易错位；拆分分气依赖已移除的旧房间数据（`RoomManager.cs:222-224`）。
- **自研落点**：WorldBox 若做“王国/建筑内部”可借用“区域泛洪 + 边界属性”；把房间 ID 改为稳定整数或 UUID；气体/温度/光照等“区域级场”挂在区域上，并预留“区域内热点瓦片覆盖”的扩展口。

### 精华 2：气体总量与内能分离——1 个额外标量换来的热力学守恒

- **机制**：`AtmosphereComponent` 保存 `Dictionary<string,float> gasses`、`TotalGas`、`ThermalEnergy`（`Assets/Scripts/Models/Area/AtmosphereComponent.cs:21-32`）；温度由 `ThermalEnergy / TotalGas` 导出（`202-211`）；`CreateGas/DestroyGas/MoveGasTo` 均按“质量×当前温度”同步内能，`MoveGasTo` 按组分占比搬运（`92-176`）；压力 = 总气量 / 房间瓦片数（`Assets/Scripts/Models/Area/Room.cs:53-61`）。
- **设计洞察**：如果直接存温度，混合两房间气体、或抽走一半气体时温度会算错；把“内能”作为守恒量，混合自动加权、抽气自动带热，代码量与直接存温度相当。
- **可迁移模式**：
  ```
  temperature(): return mass == 0 ? 0 : energy / mass
  createGas(type, amount, T): addGas(type, amount); energy += amount * T
  moveGasTo(dst, amount):
      amount = min(mass, amount); dE = amount * temperature()
      energy -= dE; dst.energy += dE
      for each type: part = amount * fraction(type); remove(type, part); dst.add(type, part)
  ```
- **边界与代价**：仅物种级（不模拟分压/相变）；浮点大量原子操作可能积累误差（`DestroyGas` 用 `Mathf.Min` 兜底，`AtmosphereComponent.cs:117-123`）；`GetTemperature` 对 NaN 只打日志仍返回计算值（`202-211`）。
- **自研落点**：任何“温度 + 质量”耦合的场（大气、水体热量、生物体温）都可用“守恒量：能量 + 质量/数量”模式，配合 `MoveXTo(dst, amount)` 原子操作；WorldBox 中若加“天气/气候/温度带”，可在格子/区块层复用同构公式。

### 精华 3：“XML 原型 + 字符串参数树 + 可组合组件 + Lua 事件钩子”四件套

- **机制**：`PrototypeMap<T>` 从 XML 载入原型并按 `type` 覆盖（`Assets/Scripts/Models/Prototypes/PrototypeMap.cs:147-190`）；`Furniture.PlaceInstance` 调 `Clone()` 生成实例（`Assets/Scripts/Models/Buildable/Furniture.cs:427-483`）；`Parameters` 是字符串值树（`Assets/Scripts/Models/Functions/Parameter.cs:16-54`、`97-143`）；`BuildableComponent` 子类以特性反射发现并 XML 反序列化（`Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:304-325`、`108-131`）；`EventActions` 按事件名列表调用 Lua/C# 函数（`Assets/Scripts/Models/Events/EventAction.cs:102-111`）。`oxygen_generator` 与 `fission_reactor` 全部由 XML 组合 3~4 个组件 + Lua 回调实现（`Assets/StreamingAssets/Data/Furniture.xml:199-276`、`320-402`）。
- **设计洞察**：把“横切能力”做成组件、把“设备个性”做成脚本、把“数值与文案”做成数据，C# 只维护协议。这是让社区在无 Unity 编辑器情况下扩展游戏的关键。
- **可迁移模式**：`prototypeRegistry[type] = def; instance = clone(def)`；`[ComponentName("Power")] class PowerComponent : IComponent { CanFunction(); FixedUpdate(dt); }`；`events[eventName] -> [scriptFnName...]`；脚本按类型名路由。
- **边界与代价**：字符串契约无编译期检查；`Parameter.ToJson()` 只输出首键的 bug（`Parameter.cs:242-255`）；`HasComponents` 逻辑写反（`Furniture.cs:386-392`）；组件状态寄存在字符串参数里导致类型不安全。
- **自研落点**：WorldBox-like 若要做“元素/生物/建筑/法术”模板，优先用 JSON/YAML + 强类型 schema 校验 + “组件注册表”；脚本层可用 Lua/WASM，但必须做加载期函数存在性校验与版本号。

### 精华 4：组件状态寄存在家具参数里，一套序列化/Lua 读写两条通道

- **机制**：每个组件用 `ParameterDefinitions` 指定参数名（如 `PowerConnectionParameterDefinitions` 常量 `pow_accumulator_charge/pow_is_running/pow_efficiency`，`Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:394-428`），运行时读写 `FurnitureParams[name]`（`PowerConnection.cs:47-117`）；存档只序列化 `Parameters`（`Furniture.cs:817-831`）；Lua 用 `furniture.Parameters["openness"].ToFloat()`（`Furniture.lua:21-39`）。
- **设计洞察**：组件不单独持久化，一切可变状态都是“家具实例的参数”——存档只需要 `Furniture.ToJSon` 一把梭，Lua 也能无门槛读写同一状态；调试面板与条件触发（`RunConditions` 的 `Param name=... condition=IsTrue`）也复用这套参数。
- **可迁移模式**：`component.state -> parent.params`（键名走常量定义，可重定义）；条件系统：`RunConditions: [{param, condition∈{IsZero,IsGreaterThanZero,IsLessThanOne,IsTrue,IsFalse}}]`（`BuildableComponent.cs:223-256`）；`Visuals` 组件用同一参数驱动动画状态（`Furniture.xml` 的 `<Component type="Visuals"><UseAnimation ...><RunConditions>`）。
- **边界与代价**：缺字段静默创建（`Parameter.cs:78-95`）；参数全字符串、`ToFloat` 解析失败返回 0；顶层序列化 bug；参数名拼写错误运行时才暴露。
- **自研落点**：用“组件状态 → EAV/键值袋”时，键名应由代码常量生成并做 schema 校验；序列化必须覆盖多键并加 round-trip 测试（本项目已有 `BuildableComponentTest` 但未覆盖 `Parameter.ToJson` 多键）。

### 精华 5：三路分流的 JobQueue——优先级、等待库存、不可达三层

- **机制**：`JobQueue` 维护 `SortedList<JobPriority, Job>`（`High/Medium/Low`）、`jobsWaitingForInventory[missingType]`、`Queue<Job> unreachableJobs`（`Assets/Scripts/Models/Job/JobQueue.cs:16-27`、`47-94`）；`InventoryCreated` 触发 `ReevaluateWaitingQueue`（`231-264`），家具移除触发 `ReevaluateReachability`（`195-207`、`FurnitureManager.cs:227-235`）；任务记录 `CharsCantReach` 防止同一角色反复尝试（`Job.cs:225-231`、`JobQueue.cs:215-229`）。
- **设计洞察**：基地里的任务“暂时做不了”很常见（材料还没炼出来、工地被墙围住），等待表与不可达表把“能不能做”从“任务是否存在”里拆开，让一次地图或库存变化即可批量恢复，而不是轮询重试。
- **可迁移模式**：`enqueue(job)`: 立即完成 → 缺料挂起（按缺失物类型索引，acceptsAny 用 `"*"`）→ 不可达挂起 → 否则入优先级队列；事件驱动重评。
- **边界与代价**：`GetJob` 的“扫描即出队”会丢任务（`JobQueue.cs:122-150`）、线性扫描 O(n)、同优先级顺序处理脆弱（`Reverse` 无效，`266-271`）、任务无技能/职业约束、`tile==null` 守卫缺失。
- **自研落点**：保留三路分流思想，但落成显式状态机（queued/blocked_inventory/blocked_path/claimed/working）+ 索引；对“缺料”类任务按物品类型建反向索引；对“不可达”按区域/房间划分脏区重评。

### 精华 6：链式 NextState 状态机 + globalStates/stateQueue 双层

- **机制**：`State` 基类持 `NextState`，`Finished()` → `character.SetState(NextState)`，`Interrupt()` 递归（`Assets/Scripts/State/State.cs:14-61`）；`Character` 每帧先跑 `globalStates`（`NeedState`），再处理 `stateQueue`，空闲则 `jobQueue.GetJob` → `JobState` → 否则 `IdleState`（`Assets/Scripts/Models/Character/Character.cs:326-364`）；`JobState → HaulState → MoveState` 通过构造注入 `nextState` 串成链（`JobState.cs:44-74`、`HaulState.cs:37-108`）。
- **设计洞察**：把“主目标”和“打断全局状态”分两层：全局状态每帧都能插手但只能排队或抢占；链式状态用构造时给定的 `NextState` 表达“干完 A 继续 B”，比行为树更易读。
- **可迁移模式**：
  ```
  EveryFrame(dt):
    foreach g in globalStates: g.Update(dt)      // 可 Interrupt/Queue
    if state == null: state = stateQueue.pop() ?? new JobState(GetJob()) ?? new IdleState()
    state.Update(dt)
  ```
- **边界与代价**：`NeedState` 的需求阈值逻辑因变量从未赋值而失效（`NeedState.cs:21-46`）；`PrioritizeJob` 与 `AbandonJob` 可能重复入队（`Character.cs:266-274`、`JobState.cs:100-122`）；`MoveState` 对中途出现的墙不会即时重寻路（作者 FIXME，`MoveState.cs:84-90`）；无行为优先级/并发目标。
- **自研落点**：WorldBox 的生物/文明单位可先上“全局状态（饥饿/生命周期）+ 任务链状态机”；需要多目标权衡时再升级 Utility AI，但要保留“全局打断层”。

### 精华 7：库存预留 Claim——用时间窗把“已分配”做成无锁软预留

- **机制**：`Inventory.Claim(character, amount)` 记录 `InventoryClaim{time, character, amount}`，`AvailableInventory = stackSize - Σ(120 秒内未过期 claim)`（`Assets/Scripts/Models/Inventory/Inventory.cs:23`、`102-108`、`131-143`）；`HaulState.FindMaterial` 搬运前 `inv.Claim(character, min(AvailableInventory, AmountDesired))`（`HaulState.cs:57-60`）；`ReleaseClaim` 在无可用量变为有可用量时调用 `jobQueue.ReevaluateWaitingQueue`（`Inventory.cs:145-153`）；`MoveState.Interrupt` 里释放 claim（`MoveState.cs:152-164`）。
- **设计洞察**：不必为库存加“已预留”硬字段并处理各种崩溃泄漏，用带 TTL 的认领记录让过期自动回收；任何认领/释放还能顺带触发等待队列重评。
- **可迁移模式**：`claims: [{who, amount, createdAt}]`；`available() = size - Σ(now - t < TTL)`；`claim()` 前先清理过期记录；释放事件广播。
- **边界与代价**：`Inventory.Clone()` 不复制 claims（合理）；`CanBePickedUp` 里调用 `CanClaim()` 会顺带清理过期记录（有副作用，`Inventory.cs:249-258`）；以 `Character` 引用为身份且不随存档序列化（读档后重新认领）；TTL 基于 `TimeManager.GameTime`（暂停时不计时）。
- **自研落点**：资源/工作位/建筑工地的预留都可用“TTL Claim + 事件重评”；在确定性回放中要保证 TTL 基于模拟时间而非真实时间。

### 精华 8：时间管线——5 个相位事件 + 定频 tick + 10 桶慢速更新

- **机制**：`TimeManager.Update` 依次触发 `EveryFrame`、`EveryFrameNotModal`、`EveryFrameUnpaused`、`FixedFrequency`、`FixedFrequencyUnpaused`（`Assets/Scripts/Models/Time/TimeManager.cs:175-221`）；倍率 `{0.1,0.5,1,2,4,8}`（`30`）；慢更 10 桶轮转，每桶拿累计 deltaTime（`19`、`223-250`）；`GameTickPerSecond=5`（`21`）；`WorldTime = GameTime × 90`（`23`、`118-129`）；`World.TickEveryFrame` 跑 `GameEventManager/ShipManager`，`TickFixedFrequency` 跑温度/电网/液网（`Assets/Scripts/Models/Area/World.cs:538-554`）。
- **设计洞察**：把“暂停/模态/倍速”和系统频率做成正交的两个维度；慢更分桶让家具脚本更新成本与实体数脱钩，且累计 deltaTime 保证低频更新的积分仍正确。
- **可迁移模式**：`phase events + fixed accumulator + N-bucket round-robin updatables`；`IUpdatable{EveryFrameUpdate(dt), FixedFrequencyUpdate(accumulatedDt)}`（`Assets/Scripts/Models/Time/IUpdatable.cs:11-18`）；`RunNextFrame(Action)` 用于延迟一帧的状态复位（`TimeManager.cs:327-330`，`Utility.UpdateGrid` 用来复位 `gridUpdatedThisFrame`，`Utility.cs:598-609`）。
- **边界与代价**：`ProcessUpdatables` 每帧 `CopyTo` 新数组造成 GC 分配；定频语句先触发 `FixedFrequency`（传上一轮累计 `TotalDeltaTime`）再清零，语义略反直觉；`RegisterSlowUpdate` 用 LINQ `OrderBy` 找最少桶，注册成本 O(10)；没有真正的“离屏/后台模拟”。
- **自研落点**：WorldBox-like 的“帧内相位 + 低频系统分桶”非常值得照搬；把房屋/生物 AI 按 5~10 桶分摊，并按累计时间积分；避免每帧复制列表，改用代序号或版本数组。

### 精华 9：两级寻路（房间图 + 瓦片图）与可组合 GoalEvaluator

- **机制**：`Path_TileGraph` 为每瓦片建节点，8 邻 + 垂直邻上 `PathfindingCost>0` 且不切角的边（`Assets/Scripts/Pathfinding/Path_TileGraph.cs:71-101`）；`Path_RoomGraph` 以房间为节点、出口瓦片为边（`Path_RoomGraph.cs:55-79`），室外边代价 10（`81-110`）；`Pathfinder.FindPathToInventory/FindPathToFurniture` 先在房间图做 A*，在目标房间内枚举库存/家具并取离出口最近的，再做瓦片级 A*（`Assets/Scripts/Pathfinding/Pathfinder.cs:74-135`、`200-236`）；启发式与目标用委托注入：`GoalEvaluator/PathfindingHeuristic`，`GoalTileEvaluator(tile, adjacent)` 支持“相邻即可”（`302-346`）；`Path_AStar` 边代价=`PathfindingCost × Dist_between`（`Path_AStar.cs:110`、`208-236`）。
- **设计洞察**：基地被墙分成许多小房间，跨房间搜索放在房间图上几乎 O(房间数)；把“远近/是否到达/能否切角/是否相邻”都做成委托组合子，使同一个 A* 服务搬运、施工、拆墙、找床等全部目标。
- **可迁移模式**：`Goal = (tile) => bool`；`Heuristic = (tile) => float`；两级图 + 惰性重建 + `RegenerateGraphAtTile(tile & neighbours)` 增量失效（`Path_TileGraph.cs:57-69`、`World.cs:589-603`）。
- **边界与代价**：`tileGraph==null` 时在首次寻路里全量重建，可能卡顿一帧（`Path_AStar.cs:48-51`）；未接入 `Cache.cs`（容量 20 的 LRU 写了没用）；`Path_AStar` 中 `Duration` 用 `Time.realtimeSinceStartup` 不利于无头确定性；室外房间节点 `TileCount` 巨大时房间启发式 `RoomHeuristic` 退化为按大小猜（`Pathfinder.cs:284-287`）。
- **自研落点**：WorldBox 的“单位在聚落/地形间移动”同样可分层：宏观节点（聚落/区域/航道）+ 微观瓦片；目标是“到任意相邻格/任意同类型实体”时用 Goal 委托而非写多种寻路。

### 精华 10：房间行为（RoomBehavior）——把“一个房间”变成可被脚本编程的复合设备

- **机制**：`RoomBehavior` 原型在 XML 声明所需家具（按 `type` 或 `typeTag` 与 `count`）、最小面积 `Size tiles`、以及 `Action event="OnControl|PumpIn|PumpOut|PumpOff"` 脚本（`Assets/StreamingAssets/Data/RoomBehavior.xml:3-21`、`Assets/Scripts/Models/Area/RoomBehavior.cs:459-489`）；`DefaultIsValidRoom` 校验房间包含的瓦片（内部 + 边界）满足家具数量与面积（`RoomBehavior.cs:422-443`）；`Control(room)` 收集 `ControlledFurniture[key]` 并触发 `OnControl`（`387-406`）；`CallEventAction` 供 Lua 主动调用（`416-420`）；气闸门 Lua 检查两侧房间 `HasRoomBehavior("roombehavior_airlock")` 并驱动泵（`Furniture.lua:73-108`）。玩家在 `BuildMode.ROOMBEHAVIOR` 下点房间指派（`BuildModeController.cs:122-133`）。
- **设计洞察**：一间“气闸”不是单个建筑，而是“2 扇压力门 + 1 个气泵 + ≥3 格空间”的复合体；把复合体做成房间级脚本对象，家具仍可独立存在，检定通过后才“接管”。
- **可迁移模式**：`RoomBehaviorPrototype{requirements[], minSize, events{}}`；`validate(room)`；`control(room) -> controlledFurnitureByTag`；脚本通过系统事件驱动。
- **边界与代价**：`RoomBehavior.Update` 在仓库中没有任何调用点，`OnUpdate` 不会自动执行（仅 `CallEventAction` 的 PumpIn/PumpOut/PumpOff/OnControl 可用）；取消指派/拆家具后 `ControlledFurniture` 无重算；`RoomBehavior.Clone` 对 `funcRoomValidation` 用 `Delegate.Clone()` 属多余；只支持一个 airlock 原型。
- **自研落点**：WorldBox 的“城市/神庙/军团营地”可作为区域级 Behavior：校验所需建筑、控制其成员建筑、用事件脚本驱动；务必把 `Update` 接入主循环并处理建筑增删时的重校验。

### 精华 11：电力网络——稳定/可变生产者 + 可变消费者效率 + 储能充放的一趟式 Tick

- **机制**：电缆把家具的 `PowerConnection` 插进 `Grid`（`Utility.PlaceInstance → UpdateGrid` 用 BFS 合并邻接同类型电缆并 `Merge` 旧 Grid，`Assets/Scripts/Models/Buildable/Utility.cs:598-660`、`Grid.cs:270-286`）；`Grid.Tick` 汇总稳定发电 `producersStable`、稳定耗电 `consumersStable`、可变耗电 `consumersVarying`（`Grid.cs:162-188`）；缺电时打开 `OutputCanVary` 的生产者 `OutputIsNeeded=true`，富余时逐个关掉（`198-228`）；有盈余 `FillStorage`、有缺口 `EmptyStorage`（`288-333`）；可变消费者效率 `Efficiency = clamp((currentLevel+consumersVarying)/consumersVarying, 0, 1)`（`241-260`）；`PowerNetwork.Update` 每 1 秒调用所有 Grid.Tick（`Assets/Scripts/UtilityNetwork/PowerNetwork.cs:18`、`173-201`）；组件 `CanFunction()` 决定家具 `IsOperating`，失电时暂停其任务（`PowerConnection.cs:250-274`、`Furniture.cs:509-548`）。
- **设计洞察**：不追踪每度电从哪台发电机流向哪台机器，而是用“全网总量 + 储能缓冲 + 可变消费降效”做集总平衡，简单且足以支撑“断电停摆/电池撑多久/反应堆按需启停”的玩法。
- **可迁移模式**：`gridTick(): level = ΣstableProd − ΣstableCons − ΣvaryCons; toggle varyProducers by need; charge/discharge storage; efficiency = ...`；每 1 秒一次而非每帧。
- **边界与代价**：`Grid.Tick` 中 `producers`、`producersVarying` 两个局部变量未真正参与电量计算（`Grid.cs:164-166`、`239`），`OutputCanVary` 生产者对 `currentLevel` 的修正只用于关停判断、未在打开时补入（[推断] 可能低估缺电时的供给）；液网复用了 `Grid` 导致 `FluidNetwork` 只有一个“通用流体网”的 TODO（`FluidNetwork.cs:48-57`）；`Grid.IsOperating` 的抖动靠 `currentLevel>=0 && Efficiency==1` 条件避免；`PowerConnection.FixedFrequencyUpdate` 用 `RunConditions`/`StoredAmount>0` 决定 `IsRunning`。
- **自研落点**：任何“基础设施网络”（电力、供水、道路运力）都可用“全网总量 + 储能 + 可变效率”的集总模型；若需要分区/损耗，把 Grid 保留为“连通分量”，在边上加损耗与容量即可。

### 精华 12：工坊组件——以“输入/输出槽位瓦片 + 生产链 + 搬运任务”表达生产

- **机制**：`Workshop` 组件在 XML 定义多个 `ProductionChain{name, processingTime, Input[], Output[]}`，每个 `Item` 有 `objectType/amount/slotPosX/slotPosY/hasHopper`（`Furniture.xml:320-402`、`624-640`、`Workshop.cs:559-587`）；`CanFunction` 调 `HaulingJobForInputs` 为每个缺料输入生成 `Medium` 优先级的搬运任务，任务 `OnJobWorked` → `PlaceInventoryToWorkshopInput` 把货放到输入槽并 `Locked=true`（`Workshop.cs:430-495`、`371-382`）；`FixedFrequencyUpdate` 每慢帧：未在加工时检查输入槽是否齐→`ConsumeInventories`、`InputProcessed=1`、`CurrentProcessingTime=0`、`MaxProcessingTime=chain.processingTime`；加工中 `CurrentProcessingTime += dt×efficiency`，到点时检查输出槽可放置→`PlaceInventories` 并复位（`209-288`、`348-369`、`497-552`）；效率来自 `SourceDataInfo`（`fromParameter="pow_efficiency"`，`BuildableComponent.cs:281-302`）。
- **设计洞察**：生产不必写专门状态机，全部状态都在参数里（`cur_processing_time/max_processing_time/cur_processed_inv/cur_production_chain`），进度显示与存档自动获得；输入输出用“世界瓦片上的库存格子”表达，使搬运与普通仓储完全同构。
- **可迁移模式**：`slots = 家具周围相对坐标`；`haulJob → inputSlot(In locked)`；`process(dt*eff)`；`output → PlaceInventory`；`visualEval(params)`。
- **边界与代价**：`CanFunction` 的 `HaulConditions` 分支误用 `RunConditions.ParamConditions`（若 `RunConditions==null` 会空引用，`Workshop.cs:188-191`）；`InputProcessed` 以 int 当 bool；`HaulConditions` 未被实际用来过滤；多配方切换 `ChangeCurrentProductionChain` 需暂停中（`412-428`）；`Workshop.FixedFrequencyUpdate` 依赖家具先通过 `CanFunction`（`Furniture.cs:511-545`），组合顺序耦合较深。
- **自研落点**：WorldBox 的“工坊/熔炉/农田加工”可直接采用“槽位 = 相邻格、状态 = 参数、进度 = value-based 动画”的模式；注意把配方校验与依赖关系显式化，避免用 A 条件读 B 字段。

### 精华 13：存档 = 全量场景 JSON + 种子/随机状态/时间/调度器；地图模板复用同一格式

- **机制**：`World.ToJson` 输出 `Seed/RandomState/Width/Height/Depth/Rooms/Tiles/Inventories/Furnitures/Utilities/RoomBehaviors/Characters/CameraData/Skybox/Wallet/Time/Scheduler`（`Assets/Scripts/Models/Area/World.cs:308-329`）；`RandomState` 用 `JsonUtility` 序列化 `UnityEngine.Random.state`（`293-306`）；只写非空瓦片（`259-277`）；`DefaultStartArea.sav` 是同一结构的子集，被世界生成器 `ReadJson` 载入（`WorldGenerator.cs:286-289`、`DefaultStartArea.sav`）；`Scheduler` 按原型名与冷却/重复次数存（`Scheduler.cs:194-233`）；`AutosaveManager` 用 Scheduler 每 N 分钟触发并存 `Autosave###.sav`，超上限覆盖最旧（`AutosaveManager.cs:30-44`、`85-119`）；`WorldController.SaveWorld` 在主线程 `ToJson` 后起线程写盘（`WorldController.cs:192-215`）。
- **设计洞察**：把“可复现性三要素”（种子、随机状态、模拟时间）与实体全量写进同一 JSON，使任意时刻读档能延续随机与调度；地图模板复用存档结构，省掉一套地图脚本解析器。
- **可迁移模式**：`snapshot = {version, seed, rngState, simTime, entities...}`；`template.sav` 作为“初始快照”；子系统各自 `ToJson/FromJson`，父对象按固定顺序恢复。
- **边界与代价**：无版本号与迁移（`GameVersion="Someone_will_come_up_with_a_proper_naming_scheme_later"`，`World.cs:24`）；`Parameter.ToJson` 多键丢失（`Parameter.cs:242-255`）；`Character.ToJSon` 把 stats 写进 needs 对象且不存需求/属性恢复（`Character.cs:380-401`、`CharacterManager.cs:119-160`）；`RoomID` 为房间列表下标且 `RoomBehaviors` 也用下标（`RoomBehaviorsToJson` 写 `Room.ID`，`RoomBehavior.cs:408-414`）；后台线程只写了磁盘、序列化仍在主线程。
- **自研落点**：强制 `saveVersion` + 迁移函数表；实体用稳定 ID（不要数组下标）；组件状态与实体状态统一走 `ISerializable` schema 并做 round-trip 测试；模板与存档分版本号；异步存档可在主线程拷贝快照后序列化，避免 JSON 读写竞争。

### 精华 14：视图层——事件驱动 SpriteController + 邻居后缀自动拼接 + 值驱动帧动画 + 网格覆盖层

- **机制**：`BaseSpriteController<T>` 持有 `Dictionary<T, GameObject>`，子类订阅模型事件做 `OnCreated/OnChanged/OnRemoved`（`Assets/Scripts/Controllers/Sprites/BaseSpriteController.cs:13-37`、`TileSpriteController.cs:42-108`）；带 `LinksToNeighbour` 的家具按 8 邻拼接精灵名（`N/E/S/W` + 仅在相邻两侧都有邻居时加的斜角后缀，如 `steel_wall_NESWnesw`，`FurnitureSpriteController.cs:75-112`）；门会按南北/东西是否墙决定 `VerticalDoor`（`206-240`）；`SpritenameAnimation.SetProgressValue(percent)` 取 `Round((frameCount-1)*percent)` 帧（`Assets/Scripts/Models/Animation/SpritenameAnimation.cs:79-88`），`Visuals` 组件用参数条件选择动画状态（`Furniture.xml:232-243`、`BuildableComponent.cs:258-302`）；`OverlayMap` 用 Lua 函数逐格求值烘焙成 `sizeX×sizeY` 纹理，5 秒或换层才重烘焙并缓存色带采样（`Assets/Scripts/UI/Overlay/OverlayMap.cs:253-305`、`370-393`、`470-500`、`Assets/StreamingAssets/LUA/Overlay.lua:6-18`）。
- **设计洞察**：视图不轮询模型，完全由模型事件驱动；贴图组合规则（墙/仓储邻接、门朝向、磨损）都被外化为“名字后缀”，美术只需按命名规范出图；覆盖层把“数据可视化”做成脚本回调，新增图层零 C# 改动。
- **可迁移模式**：`viewMap[model] = GameObject`；`onChanged(model) -> resolveSpriteName(model, neighbours)`；`valueBasedAnimation(percent)`；`overlay(x,y,z) = scriptFn(tile, world)` + throttle bake + color LUT cache。
- **边界与代价**：每瓦片/家具一个 GameObject 在 100×100×5 世界即 5 万+（Unity 5.4 无 SRP Batcher）；`Character.OnCharacterChanged` 每帧都触发视角更新（`Character.cs:360-363`）；`TileSpriteController` 用 `WalkCount==10/30` 精确阈值切换，若一次跨两档会漏（`TileSpriteController.cs:81-98`）；覆盖层 `Debug.Assert(v>=0 && v<256)` 在非法返回值时仅开发期报警（`OverlayMap.cs:485`）；`PowerValueAt` 的 `multiplier = 12,8` 在 Lua 中是逗号表达式（`Overlay.lua:32`）。
- **自研落点**：WorldBox 网格大地图应使用 Tilemap/纹理图集合批/GPU 实例化而非每格 GameObject；保留“邻居后缀拼图”“值驱动帧”“脚本覆盖层”的接口设计；大图覆盖层分块增量烘焙。

### 精华 15：调度器 + 游戏事件 + 新闻——极简的宏观叙事脚手架

- **机制**：`Scheduler` 基于 `EveryFrameUnpaused` 推进一组 `ScheduledEvent`（冷却、等待、剩余次数、无限重复、Lua/C# 回调、存档）（`Assets/Scripts/Models/Scheduler/Scheduler.cs:32-38`、`77-102`、`164-184`、`194-233`；`ScheduledEvent.cs:97-115`、`223-232`）；`GameEvent` 由 XML 指定 `Precondition`/`OnExecute` Lua 与 `Repeats MaxRepeats`，每帧调用前置函数、满足则执行（`Assets/Scripts/Models/Events/GameEvent.cs:95-143`、`GameEvents.xml:3-7`、`GameEvent.lua:8-21` 的 30 秒计时生成新船员）；`HeadlineGenerator` 每 50~100 秒随机出一条 `Headlines.xml` 文本（`HeadlineGenerator.cs:15-88`）；`AutosaveManager` 用同一个调度器做定时存档（`AutosaveManager.cs:42`）。
- **设计洞察**：宏观事件不必是独立引擎：一个按“模拟时间”计时的通用调度器 + “前置条件 Lua + 执行 Lua” 的事件原型，就能表达“定时来客”“随机新闻”“周期存档”，且天然可存档。
- **可迁移模式**：`scheduledEvent{name, cooldown, timeToWait, repeatsForever, repeatsLeft, onFire}`；`event{name, preconditions[], onExecute[], maxRepeats, timer}`；C# 侧只做时钟与 JSON。
- **边界与代价**：`HeadlineGenerator` 随机下标有越界/错位 bug（`53-64`），且 `Events` 属性不含待添加事件（`Scheduler.cs:63`）；`GameEventManager` 只克隆第 0 个事件原型（`GameEventManager.cs:23`）；`Scheduler.Update` 每帧 O(n) 清理（`181-183`）；`ScheduledEvent.Update` 的 `while` 在大倍率/大延迟下可一次触发多次（设计允许）；`GameEvent` 的 `MaxRepeats` 与 `executed` 只支持“不重复一次/重复 N 次”，无并发/分支剧本。
- **自研落点**：WorldBox 的“纪元事件/天灾/来客/新闻/自动存档”可共用同一调度器；增加事件优先级、取消条件、并发限制与持久化版本；叙事文本外置为数据。

### 精华 16：反例精华——字符串契约与“扫描即出队”的代价

- **机制/现象**：行为与原型之间靠字符串函数名绑定（XML `functionName/fromFunction/onFire`、`Operation` 等，`Furniture.cs:619-628`、`TileType.cs:141-156`、`Functions.cs:123-141`）；`JobQueue.GetJob` 先 `RemoveAt(i)` 再判断、不满足条件的任务不回插（`JobQueue.cs:122-150`）；`Parameter.ToJson` 首键即返回（`Parameter.cs:242-255`）；`Job` 拷贝构造复制错回调列表（`Job.cs:131-132`）；`Character.ToJSon` 把 stats 写进 needs（`Character.cs:394-400`）；`NeedState` 阈值变量从未赋值（`NeedState.cs:21-46`）；`WorldGenerator.GeneratePoints` 循环变量写错（`WorldGenerator.cs:116`）；`ModsManager` 文件名拼写错（`ModsManager.cs:127`）；`RoomBehavior.Update`/`QuestController.Update` 无调用点；`HashSet` 判定写成 `||`（`Furniture.cs:386-392`）；`WorldTime.SecondsPerYear` 漏乘（`WorldTime.cs:25`）。
- **设计洞察**：数据驱动与脚本化的好处是扩展快，但**没有加载期校验 + 没有端到端测试的数据驱动，会把编译期错误推迟到运行期并静默化**；教程项目为了可读性牺牲了不变量保护，后来者复制结构时不应连带复制这些漏洞。
- **可迁移模式（反面清单）**：加载期 schema 校验与函数存在性检查；任务队列“先匹配、后删除”；所有 JSON 序列化做多键 round-trip 测试；布尔表达式写单元测试；`RoomID` 用稳定 ID；声明了的事件要 grep 触发点；每个 `TODO/FIXME` 标记为已知负债。
- **自研落点**：把“可观测性/测试”作为数据驱动的前置条件：启动时输出加载报告（未知函数、重复原型、解析失败），CI 跑 round-trip 与最小编译场景测试。

### 精华 17：飞船模板“展开/收起”——把二维蓝图瞬间合成进世界

- **机制**：`Ships.xml` 用 `width/height`、`<BerthPoint>`、`<Storages>`、`<Tiles>`、`<Furnitures>` 描述到港后要占用的格子与家具（`Assets/StreamingAssets/Data/Ships.xml`）；`Ship.UnwrapAtBerth()` 遍历模板对每个相对格 `tile.SetTileType(...)` 并 `PlaceFurniture(type, tile, false)`，坐标按停靠方向（N/S/E/W）旋转映射（`Assets/Scripts/Models/Ships/Ship.cs:289-314`、`388-427`）；`Wrap()` 反向 `Deconstruct()` 并设回 Empty（`316-333`）；`Ship.Update` 以 5 格/秒向泊位飞行，到港由 `ShipManager.BerthShip` 展开（`256-283`）。
- **设计洞察**：把“结构模板”作为世界状态的一部分一次性写入/撤销，比给飞船做独立的第二套世界模型简单得多——飞船落地后就是普通瓦片与家具，所有模拟规则自动适用。
- **可迁移模式**：`template{originOffset, tileTypes[][], furnitureTypes[][]}`；`instantiate(tile, orientation)` / `erase(tile)`；模板来源可为 XML/JSON/存档片段。
- **边界与代价**：展开前只检查格子是否为 Empty（`WouldFitInBerth`，`Ship.cs:373-390`），不检查家具/工作点/房间连通；`tile.SetTileType` 会触发多次房间 flood fill 与寻路失效（可能昂贵）；`ReadXmlStorages` 把 `y` 也解析为 `reader.GetAttribute("x")`（`Ship.cs:440-446`，[推断] 笔误）；目前仅 `essentia` 一艘船且由 `berth` 的 `OnUpdate` 每慢帧自动召唤/遣返（`Furniture.lua:601-624`）。
- **自研落点**：WorldBox 的“建筑蓝图/遗迹生成/事件建筑/方舟”可复用该模式；落盘前先做整体可行性检查（占地、连通、工作点），并在批量写入时挂起房间 BFS，写完统一重算一次。

### 精华 18：价值驱动的“教程式可读性”取舍——哪些值得学、哪些只适合教学

- **机制**：项目处处优先可读：每瓦片一个 GameObject（`TileSpriteController.cs:42-61`）、`Tile[,,]` 稠密数组（`World.cs:41`）、C# 事件直接驱动视图、XML `XmlTextReader` 手写 while-switch 解析、`[MoonSharpUserData]` 直接暴露模型对象给 Lua、`JobQueue.GetJob` 线性扫描。
- **设计洞察**：这些选择让一个初学者能顺着 1~2 个文件看懂完整链路（README 自述为“教学项目”），也使得社区贡献门槛低；但它们在万级实体、大地图、多线程与安全性上都有明确上限。
- **可迁移模式**：可抄“结构清晰度”（分层、命名、事件边界、原型-实例分离、参数集中）；不要抄“性能默认值”（每格 GameObject、每帧分配、O(n) 扫描、无缓存寻路）。
- **边界与代价**：100×100×5 世界下 `Tile` 对象 5 万、GameObject 5 万；`TimeManager.ProcessUpdatables` 每帧数组拷贝；`Path_AStar` 每次新建容器；Lua 每慢帧回调所有带 `OnUpdate` 的家具（作者自己提醒仓储在大量家具下开销过大，`Furniture.lua:166-172`）。
- **自研落点**：以本项目的“分层/边界/数据格式”作为第一版架构教材，从第一行起替换掉它的性能默认值（SoA/分块、Tilemap 合批、对象池、空间哈希、缓存寻路、批量脚本调用），并保留其“原型→实例→组件→脚本”的扩展方式。
