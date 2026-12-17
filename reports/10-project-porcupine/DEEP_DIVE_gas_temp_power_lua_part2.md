# 10-project-porcupine 专项深挖（下篇，Part 2）：电力/流体网络与组件 · Lua/C# 双脚本运行时与 Mod · 可迁移设计与避坑清单

> 这是 `DEEP_DIVE_gas_temp_power_lua.md` 的续篇，承接上篇 §1–§3（房间/气密、气体守恒、温度扩散），本篇聚焦：
> - §4 电力/流体网络与家具连接组件（`PowerNetwork`、`FluidNetwork`、`Grid`、`IPluggable`、`PowerConnection`、`FluidConnection`、`GasConnection`、`Workshop`、`Utility`、`UtilityManager` 与遗留 `Connection`）；
> - §5 Lua Mod 与双脚本运行时（`Functions`/`FunctionsManager`/`LuaFunctions`/`CSharpFunctions`/`EventAction`/`Parameter`/`ModsManager`/`PrototypeMap`/`ModUtils` 与全部 `.lua`/`.cs` 热脚本）；
> - §6 关键数据结构字段总表与常量参数表；
> - §7 可迁移到自研 WorldBox-like 的房间/气体/温度/公用设施/脚本设计；
> - §8 避坑清单（含上、下篇全部新发现）；
> - §9 端到端调用链与证据锚点索引；
> - §10 未验证项与局限。
>
> 与主报告边界：`REPORT.md`/`APPENDIX.md` 已有高层摘要，`BUG_CATALOG.md` #23/#24/#29/#30 已点名流体网络半成品、GasConnection 半成品、热编译安全等。本篇给出**逐行复核、补充新缺陷、完整公式与可施工方案**。路径均相对 `repos/10-project-porcupine/`。

---

## 4. 电力/流体网络与家具连接组件

### 4.1 网络拓扑模型：`Utility`（瓦片上的线/管）+ `Grid`（网络实例）+ `IPluggable`（家具的端口）

Project Porcupine 的"公用设施"分两层：
1. **地面管线** `Utility`（`Assets/Scripts/Models/Buildable/Utility.cs`）：占单格（`Width=1, Height=1`，`:115-126`），放在 `Tile.Utilities` 字典里（`Tile.cs:81`：`Dictionary<string, Utility> Utilities`，按 `Utility.Type` 键，如 `"power_cable"`、`"fluid_pipe"`），每格可同时有不同类型但同键重复 `Add` 会抛 `ArgumentException`（`Tile.PlaceUtility` `Tile.cs:245-261`；`UnplaceUtility` 按 `utility.Type` 移除 `:231-243`）。`Utility.xml` 只定义两个原型：`power_cable`（`TypeTag=Power`，建造成本 copper_wire ×2，`Utility.xml:3-21`）和 `fluid_pipe`（`TypeTag=Fluid`，steel_plate ×2，`:23-38`）。
2. **家具上的端口组件** `PowerConnection` 与 `FluidConnection`，都实现 `IPluggable`（`Assets/Scripts/UtilityNetwork/IPluggable.cs:14-63`），作为 `BuildableComponent` 挂在有对应 `<Component>` 的 `Furniture` 上（`Furniture.cs:780-788` 用 `BuildableComponent.Deserialize` 反射找 `[BuildableComponentName]` 类型，`BuildableComponent.cs:304-325`）。

**`IPluggable` 契约**（`IPluggable.cs:14-63`）—— 网络模拟对"任意插头"的全部要求：

| 成员 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `Reconnecting` | `event Action` | 要求重新接入网络 | `Utility.UpdateGrid` 变化时触发 `grid.Split()` → `connection.Reconnect()` |
| `InputRate` | `float {get;}` | 消费功率（消费者） | `PowerConnection` 取 `Requires.Rate` |
| `OutputRate` | `float {get;}` | 输出功率（生产者） | `PowerConnection` 取 `Provides.Rate` |
| `IsProducer` | `bool {get;}` | 生产者（运行中、无储能容量） | `Provides!=null && IsRunning && Rate>0 && !IsStorage` |
| `IsConsumer` | `bool {get;}` | 消费者 | `Requires!=null && Rate>0 && !IsStorage` |
| `IsStorage` | `bool {get;}` | 储能（蓄电池/水箱） | `Provides.Capacity > 0` |
| `StoredAmount` | `float {get;set;}` | 当前储能 | 写入时刷新阈值索引（`PowerConnection.cs:131-150`） |
| `StorageCapacity` | `float {get;}` | 容量 | |
| `IsFull` / `IsEmpty` | `bool {get;}` | 满/空 | `IsStorage && ...` |
| `UtilityType` | `string {get;}` | `"Power"` / `"Fluid"` | 用来匹配 `Utility` 的 `TypeTag`（`Utility.SeekConnection` + `Furniture.GetPluggable`） |
| `SubType` | `string {get;set;}` | 流体子类型（`"water"`） | 电力为空串 |
| `InputCanVary` | `bool {get;}` | 输入可降效率运行 | 电力 `Requires.CanUseVariableEfficiency` |
| `OutputCanVary` | `bool {get;}` | 输出按需启停 | 电力 `Provides.CanUseVariableEfficiency` |
| `OutputIsNeeded` | `bool {get;set;}` | 电网通知生产者"当前需要你发电" | 供 `fission_reactor` 的 RunConditions 使用 |
| `AllRequirementsFulfilled` | `bool {get;}` | 全部运行前置条件满足（如燃料参数条件） | `AreParameterConditionsFulfilled(RunConditions.ParamConditions)` |
| `Reconnect()` | `void` | 重新查找网格并 `PlugIn` | |

**`Grid`**（`Assets/Scripts/UtilityNetwork/Grid.cs`，namespace `ProjectPorcupine.PowerNetwork`——**FluidNetwork 也复用同一个 `Grid` 类**，只是通过 `UtilityType` 区分）：`HashSet<IPluggable> connections`（`:19`）、`UtilityType`（`"Power"`/`"Fluid"`，`PlugIn` 时取首个连接的类型，`:103-106`）、`SubType`（流体 `"water"` 等，`:108-115`，**注意 `PlugIn` 里若有 `connection.SubType == string.Empty` 会把它改写为网格的 `SubType`**，这对 FluidConnection 是实际使用的）、`bool IsOperating`、`float Efficiency`（默认 1，`:26`；仅对可变输入消费者计算 0..1）。\\n\\n**`PowerNetwork`**（`PowerNetwork.cs`）与 **`FluidNetwork`**（`FluidNetwork.cs`）结构几乎完全对称：
- 都是 `HashSet<Grid> ...Grids` + `float secondsToTick = 1.0f` + `float secondsPassed`（`PowerNetwork.cs:17-19`、`FluidNetwork.cs:17-19`）；
- `Update(deltaTime)` 累加 `secondsPassed`，`< 1.0s` 直接 return，满 1 秒 `secondsPassed=0; Tick()`（`PowerNetwork.cs:173-183`、`FluidNetwork.cs:156-166`）——**注意 `secondsPassed = 0.0f` 是清零而非 `-= secondsToTick`**，dt 步长 0.2s（`FixedFrequency` 间隔）时每 5 步 tick 一次，丢不掉太多但若 dt 不稳定会有相位抖动；`Tick()` 遍历每个 `Grid.Tick()`（`PowerNetwork.cs:190-201`、`FluidNetwork.cs:173-184`）；
- 都由 `World.TickFixedFrequency` 每 0.2 游戏秒调用 `PowerNetwork.Update(deltaTime); FluidNetwork.Update(deltaTime);`（`World.cs:548-554`）；即**电网/液网每 1 秒（5 个定频 tick，约 5 个 0.2s）真正结算一次**，而家具组件的 `CanFunction`/`FixedFrequencyUpdate` 是每慢更周期（~10 帧）执行一次，介于其间；
- `PlugIn(IPluggable)`：**新连接总是尝试 `powerGrids.First(grid => grid.CanPlugIn(connection))`**，若空则新建 `Grid`（`PowerNetwork.cs:41-55`）；`Grid.CanPlugIn` 只检查 `UtilityType`（为空则接受）与 `SubType`（双方非空且不等则拒）两个条件（`Grid.cs:63-83`）——**"同网"的判断完全靠 `Utility==` 的网格对象引用，而不是连接性 BFS**：连接关系是通过 `Utility.UpdateGrid` 在放置/删除管线时把邻格的 Grid 对象合并（`Utility.cs:598-661`）实现的；
- `IsPluggedIn(connection, out grid)` 线性遍历所有 grid 找；`Unplug(connection)` 从所在 grid 移除（**不移除空 Grid**！空 Grid 留在 `HashSet` 里直到 `RemoveGrid`——`Unplug`/`RemoveGrid` 语义见下）；`IsConnected(connection)` = 所在 grid 有任意生产者（`HasAnyProducer`）；`HasPower(connection)` = 所在 grid `IsOperating`；`GetEfficiency(connection)` = 所在 grid `Efficiency`（`PowerNetwork.cs:146-171`）；`FluidNetwork` 没有 `IsConnected`/`GetEfficiency` 方法（`FluidNetwork.cs` 只到 `HasPower` `:149-154`）；
- `FindId(Grid)` 返回 `grids.ToList().IndexOf(grid)`（`PowerNetwork.cs:126-129`、`FluidNetwork.cs:129-132`）——**O(n) 分配 List**，供 `OverlayFunctions.PowerGridAt/FluidGridAt` 每格每帧 Overlay 烘焙调用（`OverlayFunctions.cs:11-35`，`world.PowerNetwork.FindId(ut.Grid) + 1`）——Overlay 每格一个 Lua/C# 调用 + 每次 `ToList()`，性能差（`OverlayMap` 每 `updateInterval` 秒重烘一张整图，见 `OverlayMap.cs:370-384`，`updateInterval` 值见 §6）。

### 4.2 管线连通与拆分：`Utility.UpdateGrid` / `Deconstruct` / `PlaceInstance`

**放置 `Utility.PlaceInstance(proto, tile, skipGridUpdate=false)`**（`Utility.cs:219-272`）：
1. `proto.IsValidPosition(tile)`（`Utility.IsValidPosition`：`HasTypeTag("OutdoorOnly")` 则必须 `tile.Room.IsOutsideRoom()`；`tile.Type != Floor && !tileTypeBuildPermissions.Contains(tile.Type.Type)` 则 false，`Utility.cs:574-591`）→ 失败 `LogError` 返回 null；注意 `power_cable`/`fluid_pipe` 都没有 `<CanBeBuiltOn>`，所以**只能建在 `Floor` 上**；
2. `obj = proto.Clone(); obj.Tile = tile; tile.PlaceUtility(obj)`；失败返回 null；
3. 通知四邻同类 `Utility.Changed`（`:244-254`）；
4. 若 `!skipGridUpdate` → `obj.UpdateGrid(obj)`；否则 `obj.Grid = new Grid(); World.Current.PowerNetwork.RegisterGrid(obj.Grid); obj.SeekConnection();`（`:256-266`）——**注意 `FluidNetwork` 也被塞进 `PowerNetwork.RegisterGrid`**？是的，`Utility.cs:264` 硬编码 `World.Current.PowerNetwork.RegisterGrid(obj.Grid)`；但 `FluidNetwork` 的 grid 是在 `FluidConnection.OnReconnecting` → `World.Current.FluidNetwork.PlugIn(this)` 时通过 `PlugIn(connection, grid)` 把同一 `Grid` 实例注册进 `FluidNetwork.fluidGrids`（`FluidNetwork.cs:60-73`）——**同一个 Grid 对象可能同时登记在 PowerNetwork.powerGrids 和 FluidNetwork.fluidGrids 两个集合里**（`Utility.cs:264` + `FluidConnection.cs:299`）！这造成 `OverlayFunctions.FluidGridAt`/`PowerGridAt` 与 `FindId` 的 ID 空间混用/重复；`PowerNetwork.Tick` 会 Tick 一个 fluid grid（其 connections 是 FluidConnection，Tick 走同一算法），`FluidNetwork.Tick` 也会 Tick 同一 grid → **若流体管线下的 Grid 被同时注册到 PowerNetwork，则会被 Tick 两次/秒**（若该网格只含 FluidConnection，`IsProducer/IsConsumer/IsStorage` 照常计算并把 `IsOperating` 写入，实际是"流体用同一套供需模型"——这解释了 TODO"Universal Fluid system"）；不过 `FluidNetwork` 里的 Grid 与 `PowerNetwork` 共享同一实例对功能影响需结合 `PlugIn` 时机看：`Utility.UpdateGrid` 对 `fluid_pipe` 会 `World.Current.PowerNetwork.RemoveGrid(utilityToUpdate.Grid)`、`RegisterGrid(...Grid)`（`Utility.cs:609,646`）——用 `PowerNetwork` 的方法管理 Fluid 网格，**`FluidNetwork.fluidGrids` 没有在 UpdateGrid 里同步**；于是拆/建 fluid_pipe 时 `FluidNetwork.fluidGrids` 仍持旧 Grid 引用（`RemoveGrid(oldGrid)` 只从 `PowerNetwork.powerGrids` 删除，`FluidNetwork` 未知情）→ 旧 Grid 空置/重复 Tick；新建的 `utilityToUpdate.Grid = new Grid()` 也未 `FluidNetwork.RegisterGrid`；直到 `SeekConnection` → `pluggableComponent.Reconnect()` → `FluidConnection.OnReconnecting` → `FluidNetwork.PlugIn(this)` → 新建/并入一个 `fluidGrids` 中的 Grid——但 `FluidNetwork.PlugIn` 的合并逻辑是 `fluidGrids.FirstOrDefault(g => g.CanPlugIn(connection))`，**对已存在网格只是 `grid.PlugIn(connection)`，不会像 `Utility.UpdateGrid` 那样合并邻格网格**。这套"PowerNetwork 管全部网格对象、FluidNetwork 另存一份 fluidGrids"的双重登记是半成品，存在重复 Grid/孤儿 Grid/ID 漂移[新·复核]；
5. `EventActions.Trigger("OnInstall", obj)`（`:269`）。

**`Utility.UpdateGrid(Utility utilityToUpdate, Grid newGrid = null)`**（`Utility.cs:598-661`）——管线网格合并/传播的核心：
- 防重入：`gridUpdatedThisFrame` 置 true，并用 `TimeManager.Instance.RunNextFrame(() => gridUpdatedThisFrame = false)`（`:600-606`）——**注意此标志是实例字段 `bool gridUpdatedThisFrame`（非 static，`:27`）**，递归调用 `utility.UpdateGrid(utility, ...)` 是**不同 Utility 实例**，各自有自己的标志，所以"每帧只更新一次"的防重入只在同一实例自身上生效？看流程：`utilityToUpdate.UpdateGrid(utilityToUpdate, ...)` 入口检查 `(this = utilityToUpdate).gridUpdatedThisFrame`（this 是被调用的 Utility 对象；递归里 `utility.UpdateGrid(utility, ...)` 的 `this` 是邻居 Utility）→ 每个 Utility 对象一帧内首次 UpdateGrid 会执行并把自身标志置 true，再通过 `RunNextFrame` 下帧复位；**同一对象一帧内再次被调用直接 return**（避免环/重复），这是 BFS 传播的 visited 机制；
- 保存 `oldGrid = utilityToUpdate.Grid`；`World.Current.PowerNetwork.RemoveGrid(utilityToUpdate.Grid)`（`RemoveGrid` 只是 `powerGrids.Remove(grid)`，`PowerNetwork.cs:185-188`）；
- `newGrid==null` 分支：遍历四邻 `utilityToUpdate.Tile.GetNeighbours()`（无对角无垂直，`Tile.cs:367`）找同类 Utility 的网格，取第一个非 null 的作为 `utilityToUpdate.Grid`，没有则 `new Grid()`；
- `else`（递归传播）：`utilityToUpdate.Grid = newGrid`；
- 若 `newGrid != null && oldGrid != null && newGrid != oldGrid` → `newGrid.Merge(oldGrid)`（`Grid.Merge`：`connections.UnionWith(otherGrid.connections)`，`Grid.cs:270-273`；但 oldGrid 里的 connections 仍指向 oldGrid 本身，未改 Grid 引用！——`IPluggable` 没有 `Grid` 属性，Grid 持有 connection，connection 不持有 grid；后续 `IsPluggedIn` 通过 `powerGrids.FirstOrDefault(g => g.IsPluggedIn(connection))` 找，**但 `PowerNetwork.RemoveGrid(oldGrid)` 已把 oldGrid 从集合里删掉，新 Grid 已包含所有 connection（UnionWith）→ 找得到新 Grid**；`oldGrid` 对象被回收）；
- `World.Current.PowerNetwork.RegisterGrid(utilityToUpdate.Grid)`；对四邻同类 Utility 递归 `utility.UpdateGrid(utility, utilityToUpdate.Grid)`（`Utility.cs:648-658`）；最后 `SeekConnection()`（`:660`）；
- 注意 `newGrid==null` 的"服务端"调用（玩家建线/拆线）：当 `newGrid==null` 时第 641 行条件 `if (oldGrid != null && newGrid != null)` false → 不 Merge；但 `utilityToUpdate.Grid` 可能从邻格借来已有 Grid（`:621`），并把 `oldGrid` 从 `PowerNetwork` `UnregisterGrid(oldGrid)`（`:636-639`）——若 oldGrid 有其它成员，它们丢失网格？它们会被后续 `SeekConnection`/邻居传播重新 `UpdateGrid` 修复[归纳]；
- **缺陷（复核）**：① `gridUpdatedThisFrame` 每实例每帧只跑一次，但 `RunNextFrame` 把复位推迟到下一帧开头（`TimeManager.cs:182-190`，在 `EveryFrame` 之后 `nextFrameActions` 立刻执行），实际同一帧多次改线时第二个动作会被吞（因标志还 true）——需等下一帧才更新（设计如此，可接受，但若一帧内建两段相邻管线，只有第一段触发传播，第二段可能有遗漏？第二段自身标志 false 会执行并把所在网格与邻居合并，第一段已被标 true 不再递归，可能网格割裂[推断]）；② `UpdateGrid` 不是 BFS 而是递归 DFS，对于长管线（城市规模长线）**深度=线长**，递归深度大时栈溢出风险（C# 默认 1MB 栈，数千节管线就可能爆）[新·中]；③ 发 `Changed` 通知不含 `Grid` 变化；④ `Utility.Deconstruct` 里对每个邻格 `neighborUtility.Grid = new Grid(); neighborUtility.UpdateGrid(neighborUtility); neighborUtility.Grid.Split();`（`Utility.cs:445-452`）——`Grid.Split()`：`tempConnections = connections.ToArray().Clone(); connections.Clear(); foreach connection.Reconnect()`（`Grid.cs:278-286`）→ **每个 connection 的 `Reconnect()` 会走 `PowerConnection.OnReconnecting`：遍历 `ParentFurniture.GetAllTiles().SelectMany(tile => tile.Utilities.Values)` 找第一个 `util.Grid.PlugIn(this)` 成功的 Grid**（`PowerConnection.cs:382-392`）——注意 `ParentFurniture.GetAllTiles()` 与 `tile.Utilities.Values` 取的 grid 是邻居 Utility 的（可能已被 `UpdateGrid` 改新 Grid），`PlugIn` 成功后 break；如果家具跨多格（width*height>1）只接一个 Utility 即停；
- **`Utility.Deconstruct` 的 `PowerNetwork.RemoveGrid(Grid)`（`Utility.cs:413`）**：移除整条网格对象（即使同网还有其它管线/连接）→ 其它管线再被 `UpdateGrid` 修复（通过 `RemoveGrid`/`RegisterGrid`）——但 `PowerNetwork.Tick` 时该 Grid 已不在集合中，**其余连接会丢电 1 tick** 直到邻居 UpdateGrid 重新注册；`Utility.Deconstruct` 也 `Tile.UnplaceUtility(this)`、`EventActions.Trigger("OnUninstall", this)`、`Removed(this)`、按 Deconstruct OrderAction 返还材料、邻居 `Changed` + 重建 Grid/Split（`:405-457`）；
- `UtilityManager.FromJson`（`UtilityManager.cs:135-153`）：逐个 `PlaceUtility(type, tile, skipGridUpdate: true)`（建临时 Grid 并 Register 到 PowerNetwork + SeekConnection），最后 `foreach (Utility u in Utilities) u.UpdateGrid(u);` 重连；这时 `gridUpdatedThisFrame` 初始 false，逐个自更新——但 `UpdateGrid` 一帧内会递归传播把多个 Utility 置 true，**同一个 `UpdateGrid` 循环里后续 Utility 若已被前者递归标记为 true 会直接 return（跳过）**——因为 `RunNextFrame` 要到下帧才复位，读档时所有 Utility 在一个循环里只需首次触发即可传播整网，后面的跳过没问题；但若某个 Utility 与已传播网不相邻（独立管线）也会在循环里被访问时执行（它标志还是 false）→ 正常；唯一问题是读档时 `SeekConnection` 已经 `FluidNetwork.PlugIn` 过，后面 `UpdateGrid` 又可能改 Grid 导致 `FluidNetwork` 里旧 grid 残留（同上）；
- **`Utility.IsValidPosition` 对 `tile.Room == null`**：`if (HasTypeTag("OutdoorOnly")) { if (tile.Room == null || !tile.Room.IsOutsideRoom()) return false; }`（`:576-582`）——对 `Room==null`（读档 -1 格）拒绝了 `OutdoorOnly` 管线，其它管线不查 Room；目前 `power_cable`/`fluid_pipe` 无 OutdoorOnly。

### 4.3 `Grid.Tick()` 供需算法逐步推导（电力/流体共用）

`Grid.Tick()`（`Grid.cs:162-264`）是整个公用设施的核心；**每 1 秒执行一次**（`PowerNetwork.Update`/`FluidNetwork.Update`）。下面逐段推导（`IPluggable` 名称简写为 conn）：

```csharp
float producers = 0f;              // 声明后只用于最终赋值，never read except assignment (死变量)
float producersVarying = 0f;       // 同上，赋值后未再读（死变量）
float producersStable = 0;
float consumersVarying = 0f;
float consumersStable = 0;

foreach (IPluggable connection in connections)
{
    if (connection.IsProducer && connection.AllRequirementsFulfilled)
        producersStable += connection.OutputRate;          // 看着像"稳定生产者"，实为所有满足条件且 IsProducer 的求和；没有区分 OutputCanVary！
    if (connection.IsConsumer && connection.AllRequirementsFulfilled)
    {
        if (connection.InputCanVary) consumersVarying += connection.InputRate;
        else                         consumersStable  += connection.InputRate;
    }
}
float currentLevel = producersStable - consumersVarying - consumersStable;
```
- **坑 1（复核+新）**：`producersStable` 累加的是**所有** `IsProducer && AllRequirementsFulfilled` 的 `OutputRate`，**包括 `OutputCanVary==true` 的按需生产者**（如 `fission_reactor` 的 PowerConnection `Provides rate=5 canUseVariableEffiency=true`、`Furniture.xml:388-400`；其 `IsProducer` 依赖 `IsRunning`，而 `IsRunning` 在 `FixedFrequencyUpdate` 里由 `RunConditions`（`workshop_is_running`）决定；`CanFunction` 时若消费者才置 IsRunning——`PowerConnection.CanFunction` 仅对 `IsConsumer` 计算 `IsRunning` 并赋值（`PowerConnection.cs:250-274`）——对纯生产者 `fission_reactor` 的 `IsRunning` 来自 `FixedFrequencyUpdate` 的 `RunConditions`（`workshop_is_running`），这与是否被电网需要无关）。所以 `OutputCanVary` 的按需启停/停机在 `Tick` 中靠后面的 `OutputIsNeeded` 标记走 `else` 分支静默关断，但**求和时已算进 producersStable**——即按需生产者的"按需"在 `currentLevel` 计算中始终作为常供处理（若 `IsRunning==true` 且条件满足），后面 `else` 分支的关断只改 `OutputIsNeeded` 标志不改本 tick 的 `currentLevel`——语义混乱：`producersStable` 名字有误导，作者意图可能是"稳定输出的生产者"，但代码没有按 `OutputCanVary` 分开统计（声明了 `producersVarying` 但从未累加）；`producers = producersStable + producersVarying;`（`:239`）也就永远等于 `producersStable`；
- `if (producersStable > 0f && currentLevel.IsZero()) { IsOperating = true; return; }`（`:192-196`）——**特判：若有生产者且供需刚好平衡 → 直接 `IsOperating=true`，跳过储能充放电与效率计算**（意味着此情况下 `Efficiency` 保持上一次值，若之前是 0 就永远是 0？`Efficiency` 在初始化/上次 tick 被设置；此早退分支不重置 `Efficiency`，若上一次 tick 计算 Efficiency=0.5 而本 tick 恰好平衡，Efficiency 仍 0.5——潜在残留[新]）；
- 若 `currentLevel < 0`（**供电不足**）：`float curLevelWithVaryingOutput = currentLevel;`（**声明后未用**，死变量）然后 `foreach connection` 若 `connection.OutputCanVary` → `connection.OutputIsNeeded = true`（`:205-211`）——**注意：不检查 `IsProducer`/`AllRequirementsFulfilled`/`IsRunning`，所有 `OutputCanVary` 连接（包括消费者？消费者无 Provides，`PowerConnection.OutputCanVary` 为 `Provides != null && ...`，消费者 Provides 为 null → false）被标记需求**；这通知 `fission_reactor` 之类的 Workshop `RunConditions` 满足 `pow_out_needed=IsTrue` 从而开始运行；
- 否则（**供电富余或正好**）：`curLevelWithVaryingOutput = currentLevel;` 对每个 `IsProducer && OutputCanVary && OutputIsNeeded && AllRequirementsFulfilled` 的连接：`curLevelWithVaryingOutput -= connection.OutputRate; if (curLevelWithVaryingOutput >= 0) connection.OutputIsNeeded = false;`（`:213-228`）——逐个尝试关闭按需生产者，若去掉其出力后仍不亏电就关闭（保持至少不亏）；
- `if (currentLevel > 0) FillStorage(ref currentLevel); else EmptyStorage(ref currentLevel);`（`:230-237`）——**注意**：这里的 `currentLevel` 是**未把按需生产者/关闭后的真实出力重算的旧值**；在 `currentLevel<0` 分支只是设置了 `OutputIsNeeded=true` 而未把新开机生产者出力加回 `currentLevel` → 本 tick 的 `currentLevel` 仍是负数 → 走 `EmptyStorage`（先用储能补足），不亏空；下 tick 生产者 `IsRunning` 由 `RunConditions` 生效后其 `OutputRate` 才进 `producersStable`；
- `producers = producersStable + producersVarying;`（死赋值）
- `Efficiency = 1f;` 然后 `if (currentLevel < 0 && consumersVarying > 0)`：`curLevelWithoutVary = currentLevel + consumersVarying;`（把可变消费者全去掉后的余额）；若 `>0`：`efficiency = curLevelWithoutVary / consumersVarying; Efficiency = Mathf.Clamp(efficiency, 0, 1f); currentLevel = 0f;` 否则 `Efficiency = 0f`（`:244-260`）——**可变效率消费者在缺电时按比例降效，效率=(可供电量)/(可变消费总需求)**；**注意此时 `currentLevel` 被强置 0**（`Efficiency` 非 1），故 `IsOperating` 末句 `currentLevel >= 0 && Efficiency == 1` 为 false → **即使部分效率供电，整网 `IsOperating=false`**（注释"Efficiency==1f condition prevents flickering of machines without varying input"）——也就是同一电网上只要有任何缺口（哪怕可变消费者还能半速跑），所有稳定消费者都被视为没电（`HasPower` false）→ 稳定消费者停工！设计上只有"可变效率"的消费者拿到 `GetEfficiency()` 的部分效率（`PowerConnection.FixedFrequencyUpdate`：`if (IsConsumer && Requires.CanUseVariableEfficiency) Efficiency = World.Current.PowerNetwork.GetEfficiency(this)`，`PowerConnection.cs:292-295`），其它消费者只看 `CanFunction` 的 `PowerNetwork.HasPower(this)`（`IsOperating`）→ false 停机。这导致混合电网上部分负荷时（可变消费 > 0 且缺口存在），**无变效率的消费者（如 heater、cloning_pod、air_pump）会被饿死，哪怕电网有部分电**——可解释但需在自研中明示；
- `IsOperating = currentLevel >= 0.0f && Efficiency == 1f;`（`:263`）；
- `FillStorage`（`:288-309`）：对 `IsStorage && !IsFull` 的每个连接：`inputRate = (StoredAmount + InputRate > Capacity) ? Capacity - StoredAmount : InputRate`（不超容量）；若 `currentLevel - inputRate < 0` → `inputRate = currentLevel`；`currentLevel -= inputRate; connection.StoredAmount += inputRate;` 满则 break。**储能充电速率取 `InputRate`**（蓄电池 `accumulator` `Provides rate=10 capacity=50, Requires rate=5`，`Furniture.xml:1054-1062`——`InputRate=Requires.Rate=5`，`OutputRate=Provides.Rate=10`；`StorageCapacity=Provides.Capacity=50`）；
- `EmptyStorage`（`:311-333`）：`possibleOutput = connections.Where(IsStorage && !IsEmpty).Sum(GetOutputRate)`（注意 `GetOutputRate(connection)` 默认 `outputRate=0` → 走 `if (outputRate.IsZero()) outputRate = connection.OutputRate` → 返回 `min(StoredAmount, OutputRate)`）；若 `currentLevel + possibleOutput < 0` → return（储能不能填平缺口 → 不改储能、不置满，**注意此时 `currentLevel` 保持负值 → 末句 `IsOperating=false` → 全停**，即储能耗尽缺口仍大时全停，即便还能部分供电）；否则遍历 `IsStorage && !IsEmpty`：`outputRate = connection.OutputRate > |currentLevel| ? |currentLevel| : connection.OutputRate; outputRate = GetOutputRate(connection, outputRate); currentLevel += outputRate; connection.StoredAmount -= outputRate; if (currentLevel >= 0) break;`——**逐个电池放电，按 `OutputRate` 放，直到补平**；
- `Grid.Merge(otherGrid)`：`connections.UnionWith(otherGrid.connections)`——只是集合合并；**不合并 `Efficiency/IsOperating`**（下一 tick 重算）；
- `Grid.Split()`：清空后逐个 `connection.Reconnect()`（让各连接自行寻找/新建 Grid，见 §4.2）；
- `Grid.PlugIn` / `CanPlugIn` 类型/子类型兼容性：`UtilityType` 为空则取首个连接；`SubType` 对流体生效：`FluidConnection.SubType` 来自 XML `<FluidType>water</FluidType>`（`FluidConnection.cs:134-136`、`Furniture.xml:257,470`）；`Grid.SubType` 为空则取首个非空；`CanPlugIn` 若双方 SubType 都非空且不等 → false（`Grid.cs:76-80`）——**注意 `Grid.CanPlugIn` 用于 `PowerNetwork.PlugIn(connection)` 与 `FluidNetwork.PlugIn` 的 `FirstOrDefault(g => g.CanPlugIn(connection))`**；如果网格里 `water` 流体与 `Power` 电力共存同一 `Grid`（因 `Utility.PlaceInstance` 把新 Grid 无条件 `RegisterGrid` 到 `PowerNetwork`，而 `PowerConnection.OnReconnecting` 只找带对应 TypeTag 的 `Utility`（`SeekConnection` 按 `typeTags` 匹配 `Tile.Furniture.GetPluggable(typeTags)`，`Utility.cs:689-701`；`GetPluggable` 用 `utilityTags.Contains(pluggable.UtilityType)`，`Furniture.cs:1147-1162`）——`power_cable` 的 `TypeTags={Power}`、`fluid_pipe={Fluid}`，所以电力组件只插到 power_cable 的 grid，流体同理）→ **Grid 的 UtilityType 由首个连接决定，一个 Grid 只服务一种类型**——那 `Utility.UpdateGrid` 中 `neighborTile.Utilities.ContainsKey(this.Type)` 按 Utility.Type 匹配邻线（`power_cable` 只连 `power_cable`）不会跨类型合并；`FluidConnection` 的 `OnReconnecting` 是 `World.Current.FluidNetwork.PlugIn(this)`（无 grid 参数版本，`FluidConnection.cs:296-300`），`FluidNetwork.PlugIn` 找 `fluidGrids.FirstOrDefault(CanPlugIn)`——**流体管线上的 Grid 根本不在 `fluidGrids` 里（`Utility.UpdateGrid` 只 `PowerNetwork.RegisterGrid`）**！所以 `FluidNetwork.PlugIn` 找不到兼容 grid → `if (IsEmpty || !Any(CanPlugIn)) { fluidGrids.Add(new Grid()); }` 新建一个**空的独立 Grid** 并 `grid.PlugIn(connection)`——这个新 Grid 与 `Utility` 管线上的 Grid 完全脱节！**也就是说：流体管网当前是"每个流体设备各自一个 Grid"，根本不会沿 `fluid_pipe` 连通**（BUG_CATALOG #23 说"会产生通用流体系统"，本文复核更精确：**`FluidConnection.OnReconnecting` 走 `FluidNetwork.PlugIn(this)`，而管线 Grid 只注册在 `PowerNetwork`，两者是不同集合 → 设备永远插不进管线网格，流体网络是断的**）。直到 `World.ReadJson` 的 `UtilityManager.FromJson` 末尾 `foreach utility in Utilities: utility.UpdateGrid(utility)` → `SeekConnection` → `tile.Furniture.GetPluggable(Fluid)` → `FluidConnection.Reconnect()` → `FluidNetwork.PlugIn(this)`——仍然找不到管线 Grid（管线 Grid 在 PowerNetwork 集合，不在 fluidGrids）；`Utility.UpdateGrid` 调用 `World.Current.PowerNetwork.RegisterGrid(utilityToUpdate.Grid)` 不会进 `fluidGrids`。**所以液网永远断成单设备网格，`water_tank` 的储能/放水、`water_generator` 的出水互不连通**（除非恰好同 `Grid` 实例被 `FluidNetwork.PlugIn(connection, grid)` 显式带入——唯一调用点 `FluidNetwork.PlugIn(connection, grid)` 来自 `FluidConnection.OnReconnecting`？不，它调用的是单参数版；`FluidNetwork.PlugIn(connection, grid)` 无调用者[复核]）——这是重量级半成品缺陷[新]，应写入避坑。
- **`PowerConnection` 的完整行为**（`PowerConnection.cs`）：
  - 参数代理：`pow_accumulator_charge`、`pow_accumulator_index`、`pow_is_running`、`pow_is_connected`、`pow_efficiency`、`pow_out_needed`（常量为 `PowerConnectionParameterDefinitions` 的 `const`，`:399-404`；默认名称见 `:406-415`）；`ParameterDefinitions` 可通过 XML 覆盖参数名（`Furniture.xml:247-252` 只给了 4 项，缺 `IsConnected`/`OutputNeeded` → 用默认名 `pow_is_connected`/`pow_out_needed`；`oxygen_generator` XML 未定义 `OutputNeeded` 与 `IsConnected` 节点，`PowerConnection.Initialize` 里 `CurrentAccumulatorCharge.SetValue(0)` 等会在 `FurnitureParams` 索引器中自动新建 Parameter——因 `Parameter.this[key]` 缺键会 `contents.Add(key, new Parameter(key))`（`Parameter.cs:78-95`），所以**读取不存在的参数会静默创建空参数**，`ToFloat` 返回 0、`ToBool` 返回 false——这就是 BUG #20 的坏味道，在电力系统里被用作"隐式默认值"；注意 `IsRunning = false` 写入也是自动建键）；
  - 属性：`IsRunning`/`IsConnected`/`Efficiency`/`OutputIsNeeded` 都是 `FurnitureParams[ParamsDefinitions.X.ParameterName]` 的读写包装（`:47-117`）；`StoredAmount` 写入时算 `curIndex = (int)((Provides.CapacityThresholds - 1) * (value / Provides.Capacity))`，写入 `pow_accumulator_index`（`:131-150`）——`capacityThresholds` 来自 XML `capacityThresholds="5"`（`accumulator`/`water_tank`）→ 索引 0..4，与视觉动画帧对应（`accumulator` 动画 5 帧 `accumulator_0/25/50/75/100`，`Furniture.xml:1040-1048`）；但 `StoredAmount` 的 `Provides.Rate`/`Provides.Capacity` 来自 `Info` 类（`BuildableComponent.cs:386-401`：`rate/capacity/capacityThresholds/canUseVariableEffiency`；注意 XML 属性名拼写 `canUseVariableEffiency` 少个 i，`BuildableComponent.cs:399-400` 属性名 `CanUseVariableEfficiency` 但 `[XmlAttribute("canUseVariableEffiency")]`）；
  - `CanFunction()`（`:250-274`）：`if (IsConsumer) { canFunction = InputCanVary ? PowerNetwork.GetEfficiency(this) > 0f : PowerNetwork.HasPower(this); }`；`IsRunning = canFunction;`；`isConnected = PowerNetwork.IsConnected(this)`（有生产者）；`IsConnected = isConnected; canFunction |= isConnected;`——**最后一行 `canFunction |= isConnected` 意味着：纯消费者只要电网上有生产者（哪怕电网因缺电 `IsOperating=false`）`CanFunction` 也返回 true**！这会让供电不足时消费者仍被判定可运行（`Furniture.IsOperating=true`，脚本 `OnUpdate` 照常执行）——矛盾：`IsConsumer && !InputCanVary` 的 `HasPower` false 但 `isConnected` true → `canFunction = false | true = true`。**这使 `PowerNetwork.HasPower` 对消费设备实际上失效**（只要有发电机连在线上，设备就永远 CanFunction true），`devices like air_pump/heater/metal_smelter` 在电网缺电（电池耗尽/发电机停止）时不会停机！唯一例外是 `IsProducer`（`IsConsumer` false）或未接线的设备：未连线 `isConnected=false` → canFunction=false。**检查 `PowerConnection.CanFunction` 的语义意图**：若 `IsConsumer` 必须供电；但 `canFunction |= isConnected` 本意可能是"生产者/储能只要能连接到电网就能运行"（`canFunction` 初值 true 其实对生产者已成立，无须 `|=`）；这一行让消费者绕过了 `HasPower`。是真实逻辑 bug[新·高]（影响：heater 在缺电时仍工作，air_pump 缺电仍泵气，进一步掩盖了 §3.3 的 heater 不受供电影响？——其实 `Furniture.FixedFrequencyUpdate` 调 `component.CanFunction()`，因 `canFunction=true` 不触发 `OnPowerOff`/`Jobs.PauseAll`；虽 heaters 的产热本来也不看 IsOperating，但 `air_pump` 的 `OnUpdate` 由 `Furniture.FixedFrequencyUpdate` 的 `if(canFunction==false) return` 门控——**`air_pump` 缺电仍能运转**（在 `IsConsumer` 且联网有发电机时）；没有发电机的独立电网 `isConnected=false` 才停）。*验证*：`CanFunction` 先算 `canFunction` 仅对消费者赋值；`IsRunning = canFunction`（对生产者来说 `canFunction` 初值 true → IsRunning=true，即使没有任何电网/未连接？未连接时 `isConnected=false`，`canFunction|=false` 仍 true → 生产者 `IsRunning=true` 但 `IsProducer` 不要求 `IsConnected`——`IsProducer` = `Provides!=null && IsRunning && Rate>0 && !IsStorage`（`:192-195`）→ 未接线的发电机也 `IsProducer=true`，但只有在某个 Grid 的 connections 里才被统计；不在网格里无影响）；**结论**：`canFunction |= isConnected` 应为对生产者的特判，或消费者用 `HasPower` 强制；
  - `FixedFrequencyUpdate(deltaTime)`（`:276-296`）：`areAllParamReqsFulfilled` 由 `RunConditions` 算；`if (IsStorage) areAll &= StoredAmount > 0;`；`IsRunning = areAllParamReqsFulfilled;`——**注意**：这会把 `CanFunction` 刚算出的 `IsRunning` 覆盖！对消费者，`CanFunction` 里 `IsRunning = canFunction`（可能是基于电力的结果），随后 `FixedFrequencyUpdate` 又设 `IsRunning = RunConditions 满足`（默认 RunConditions 为 null → `true`）→ **消费设备 `pow_is_running` 参数永远被覆盖为 true**（除非存了油/参数条件）；对 `Workshop` 的 `RunConditions` 要求 `param cur_processed_inv` 等，消费者机器如 `metal_smelter` 的 `PowerConnection.RunConditions` 是 `cur_processed_inv > 0`（`Furniture.xml:608-610`）→ 只在加工时运行；否则 `IsRunning=true`。而 `Visuals`/`Animation` 通过 `pow_is_running` 决定动画（`oxygen_generator` `Furniture.xml:232-243`）→ 断电时动画可能仍显示 running[新·中]；同时 `Efficiency = PowerNetwork.GetEfficiency(this)` 仅对 `IsConsumer && Requires.CanUseVariableEfficiency` 写入；
  - `Initialize()`（`:341-374`）：默认 `ParamsDefinitions`；若 `Provides != null && Provides.Capacity>0`（储能）→ `CurrentAccumulatorCharge=0; CurrentAccumulatorChargeIndex=0;`；`if (OutputCanVary) OutputIsNeeded=false;`；`IsRunning=false; Efficiency=1f;`；`OnReconnecting()`（找所在瓦片 Utility 的 Grid 并 `PlugIn`）；`ParentFurniture.Removed += PowerConnectionRemoved`（`Unplug` 并退订）；
  - `OnReconnecting()`（`:382-392`）：`foreach (Utility util in ParentFurniture.GetAllTiles().SelectMany(tile => tile.Utilities.Values)) if (util.Grid.PlugIn(this)) break;`——`util.Grid`s 来自 `Utility.UpdateGrid`；若家具放在无管线的格子上，`Utilities.Values` 为空 → 未接入任何 Grid → `PowerNetwork.IsPluggedIn` 查不到 → `IsConnected=false`；之后铺管线时 `Utility.UpdateGrid → SeekConnection → furniture.GetPluggable(typeTags) → pluggable.Reconnect()` → `PowerConnection.Reconnecting` → `OnReconnecting()` 才接入；**如果 `Utility.PlaceInstance` 的 `SeekConnection` 只检查 `this.Tile.Furniture`**（`Utility.cs:692-700`）：管线格本身没有家具（家具在别的格）就找不到；此时靠 `Utility.UpdateGrid` 递归/邻居或家具放置时 `Create` 再 `OnReconnecting` 在 `Initialize` 时（家具放置发生在管线之后或之前都走对应的 hook）——即**家具与管线同格才连接**！`Furniture.GetAllTiles()` 覆盖多格家具的每个 tile 上 `Utilities.Values`（`Furniture.cs:1301-1313`）→ 多格家具只要任一占用格有管线即可接入；单格家具必须与管线同格（一个 tile 可同时有 Furniture 与 Utility，`Tile` 有独立字段）；`PowerConnection.ParentFurniture.GetAllTiles()` 用 `Width/Height` 遍历 `GetTileAt(Tile.X + x, Tile.Y + y, Tile.Z)`；
  - `ModUtils.GetPlugablePowerConnectionForTile(tile)`（`ModUtils.cs:142-150`）：供 `Overlay.lua` 的 `powerValueAt` 调用（`Overlay.lua:38-47`），取 `tile.Furniture.GetComponent<PowerConnection>("PowerConnection")` 返回给 Lua 检查 `IsConsumer/IsProducer/InputRate/OutputRate`；**`Overlay.lua:28` 的 `multiplier = 12,8`** 是 Lua 逗号表达式（等价 `multiplier = 8`，BUG_CATALOG #27 已列）；`zero = 128` 中点，加减 `Rate*multiplier`。
- **`FluidConnection` 半成品清单**（`FluidConnection.cs`）：
  - `InputCanVary => false`、`OutputCanVary => false`（`TODO implement for fluids` `:176-183`）、`AllRequirementsFulfilled => true`（`TODO` `:187-194`）→ 流体的 `Requires/Provides` 区间/效率未实现；
  - `CanFunction()`（`:201-210`）：`bool hasPower = true; if (IsConsumer) hasPower = World.Current.FluidNetwork.HasPower(this); return hasPower;`——**没给 `IsRunning` 赋值**（与 PowerConnection 不同）；`FixedFrequencyUpdate` 才设 `IsRunning = RunConditions满足 && (IsStorage→StoredAmount>0)`（`:212-226`）——**`water_generator` 的 FluidConnection `<RunConditions><Param name="cur_processed_inv" condition="IsGreaterThanZero"/>`（`Furniture.xml:469-475`）会工作**；
  - `OnReconnecting()`（`:296-300`）：`World.Current.FluidNetwork.PlugIn(this);`（单参数）→ 见 §4.3 断网 bug；`FluidConnectionRemoved → FluidNetwork.Unplug(this)`；
  - `GetDescription()`（`:228-251`）：`if (IsProducer && Requires != null) ... 需 ` Requires.Rate` 显示；`if (IsConsumer && Requires != null)`；`IsStorage` 显示 `fluid_accumulated_fraction`；**注释 `// Debugging info, should be removed` 输出 `"Fluid Type: " + SubType`**（`:234-235`）；
  - `water_tank` 的 FluidConnection：`Provides rate=10 capacity=50 capacityThresholds=5`、`Requires rate=5`（`Furniture.xml:519-527`）与 `accumulator` 电力参数完全平行；
  - **`FluidNetwork.IsPluggedIn` 的 `First(...)`**（`FluidNetwork.cs:88`）：`fluidGrids.First(fluidGrid => fluidGrid.IsPluggedIn(connection))`——**如果集合非空但都不含该 connection 会抛 `InvalidOperationException`**（`PowerNetwork.IsPluggedIn` 用 `FirstOrDefault` 返回 null 更安全，`PowerNetwork.cs:85`）→ `FluidNetwork.Unplug`/`HasPower`/`IsPluggedIn` 可能崩溃[新]：例如对一个未插入任何网格的 FluidConnection 调 `Unplug`（`FluidConnectionRemoved` 在任何情况下都会调 `FluidNetwork.Unplug(this)` → `IsPluggedIn(connection, out grid)` → 若 `fluidGrids` 非空（有别的流体设备）且该 connection 不在里面 → `First` 抛异常 → 家具移除时崩溃）——只要流体网络里至少存在一个设备、再移除另一个未接入/已脱离的设备即触发[新]；`PowerNetwork.IsPluggedIn` 有 `IsEmpty` 早返回 + `FirstOrDefault`（安全）；
  - `FluidNetwork.PlugIn(connection)`（`:41-58`）：若 `IsEmpty || !Any(CanPlugIn)` 则 `fluidGrids.Add(new Grid())` 并日志 `Adding new Fluid Grid`；然后 `FirstOrDefault(CanPlugIn)` 找到（新建的 grid UtilityType 为空 → 可接入任何类型！）——**新的空 Grid 的 `UtilityType == string.Empty`，`CanPlugIn` 判断 `UtilityType != string.Empty && ...`（Grid.cs:70）→ 空类型接受任何流体类型**，所以 `water` 与未来其它流体都会并入同一个空类型的 Grid，这就是 TODO"会产生 Universal Fluid system"的直接原因（第一个连接进来后 `PlugIn` 才把 `UtilityType="Fluid"`、`SubType` 设为 connection 的 SubType——所以第二个流体类型不同 SubType 的就会被挡？`CanPlugIn` 检查 SubType：如果网格已有 `SubType="water"` 而新连接 `SubType="oil"` → false → 新建空 Grid；所以其实 SubType 分流在首次接入后是生效的；TODO 的"Universal"指的是没有按流体网络物理连通，所有同 SubType 设备都进第一张可兼容网格 → 不论位置是否通过管道相连，全都是同一个大网——**即流体网络是"全局无空间图"**；而 `Utility.UpdateGrid` 又只对 `PowerNetwork` 操作 → 流体的空间管线不参与 `fluidGrids`，退化为"同类型所有设备共用一个全局电网式网格"；若未来修复 `FluidNetwork` 注册，仍需把 `Utility.UpdateGrid` 里 `PowerNetwork.` 硬编码替换成按 `utility.Type` 选择 `PowerNetwork`/`FluidNetwork`；
  - **`Utility.UpdateGrid` 中 `World.Current.PowerNetwork.RemoveGrid`/`RegisterGrid` 写死**（`Utility.cs:609,638,646`）+ `Utility.PlaceInstance` 的 `PowerNetwork.RegisterGrid`（`:264`）——对 `fluid_pipe` 全部走 `PowerNetwork` 的方法；`FluidNetwork.RegisterGrid` 无调用者（`rg` 只有定义）→ 确认流体管线网格不进 `fluidGrids`。
- **`Connection.cs`（旧版遗留）**：`[MoonSharpUserData]` `Connection : IXmlSerializable`，有 `InputRate/OutputRate/Capacity/AccumulatedPower/CurrentThreshold` 与阈值事件 `NewThresholdReached`（`capacityThresholds = {0, 0.25, 0.5, 0.75, 1.0}`，`:29`）；**全库无任何代码 `new Connection` 或使用它**（grep 只有 `Connection.cs` 自身与 `LuaFunctions.RegisterGlobal(typeof(Connection))` 注册给 Lua，`LuaFunctions.cs:41`；`Furniture.cs:1407` 的 `OnNewThresholdReached(Connection connection)` 是私有空壳回调从未被订阅）→ 遗留死代码，仅通过 `LuaFunctions` 暴露给 Lua 全局 `Connection`；自研不该照它。

### 4.4 `Workshop` 组件与能源的耦合（简述）

`Workshop`（`Components/Workshop.cs`，`[BuildableComponentName("Workshop")]`，`RequiresSlowUpdate => true`）承载 `fission_reactor`、`water_generator`、`metal_smelter`、`power_cell_press` 的加工循环：
- 数据：`ProductionChain` 列表（`Input`/`Output` 的 `Item` 槽位 + `ProcessingTime`）、`RunConditions`/`HaulConditions`、`Efficiency`（`SourceDataInfo`）；
- `CanFunction()`（`:167-201`）：若没选生产链（`CurrentProductionChainName` 空）→ `componentRequirements = Requirements.Production`；返回 `canWork=false`（导致 `Furniture.IsOperating=false`、`Jobs.PauseAll`）；选了链后 `canWork=true`；若 `HaulConditions != null` 调用 `AreParameterConditionsFulfilled(RunConditions.ParamConditions)`——**BUG CATALOG #7：可能 `RunConditions==null` 空引用 + 用错条件字段**；然后 `HaulingJobForInputs(prodChain)` 创建搬运任务；
- `FixedFrequencyUpdate`（`:203-268`）：若 `RunConditions` 不满足 → `IsRunning=false; return`；`efficiency = Efficiency!=null ? RetrieveFloatFor(...) : 1`；无加工时检查输入槽位是否齐全 → `ConsumeInventories`、`InputProcessed=1`、`IsRunning=true`、清零进度、`MaxProcessingTime=ProcessingTime`；加工中：`CurrentProcessingTime += deltaTime * efficiency`，达到 `MaxProcessingTime` 后检查输出槽位 → `PlaceInventories`、`InputProcessed=0`、`IsRunning=false`；`efficiency` 来自 XML `fromParameter="pow_efficiency"`（`metal_smelter`/`power_cell_press`，`Furniture.xml:640,750`）→ 与电力效率耦合：断电或效率为 0 时加工时间不前进（但 `PowerConnection.CanFunction` 的 `|= isConnected` bug 让 `pow_efficiency` 变为 0 时仍进 `FixedFrequencyUpdate`，只是 `deltaTime*0` 不推进进度——视觉/节拍慢但不会出错）；
- `fission_reactor` 是 `Workshop` + `PowerConnection` 的耦合例子：Workshop `ProductionChain` "Power generation" `processingTime=60`、输入 `power_cell×1`、`RunConditions: pow_out_needed IsTrue`；`PowerConnection` `Provides rate=5 canUseVariableEffiency=true`、`RunConditions: workshop_is_running IsTrue`；`Visuals` 依 `workshop_is_running` 切换动画（`Furniture.xml:353-407`）——构成一个"电网缺电 → `OutputIsNeeded=true` → Workshop RunConditions 满足 → 开始烧燃料 60 秒 → `workshop_is_running=true` → PowerConnection `IsRunning=true` → `IsProducer` 生效、OutputRate=5"的**闭环需求响应**；缺陷：`AllRequirementsFulfilled` 的 `RunConditions` 检查 `workshop_is_running` 这个 Parameter（由 Workshop 写）——两个组件互相依赖，同一帧的 `CanFunction` 遍历顺序（HashSet 无序遍历）可能导致一个 tick 的振荡/顺序敏感性[推断]；
- `Workshop.GetContextMenu` 依赖 `WorkshopMenuActions`（`PossibleProductions.Count > 1` 时 Initialize 生成），`ChangeCurrentProductionChain` 等——只对多链的 `metal_smelter` 有意义；`water_generator` 单链无菜单。

### 4.5 电力/流体网络测试现状与缺口

`Assets/Editor/UnitTests/Models/Power/PowerGridTest.cs`（369 行）与 `PowerNetworkTest.cs`（196 行）用 `MockConnection : IPluggable`（`PowerGridTest.cs:296-368`）覆盖：`PlugIn`/`IsPluggedIn`/`Unplug`、`UpdateEnoughPowerTest`、`UpdateNotEnoughPowerTest`、蓄电池充放电（`ChargeAccumulatorsTest`/`DischargeAccumulators*`/`ChargeAccumulatorsCapacityTest`/`ChargeAccumulatorsInputRateTest`/`DischargeAccumulatorsOutputRateTest`）、`UpdateIntervalTest`（0.2×5=1.0s 才 tick，`PowerNetworkTest.cs:100-121`）。
- **未被测试的**：`OutputCanVary`/`OutputIsNeeded` 路径、`Efficiency` 可变输入路径（`InputCanVary=true` 的消费者）、`ProducersWithZeroPower` 平衡早退、`PowerConnection.CanFunction` 的 `|= isConnected`、`FluidNetwork` 全类、`FluidConnection`、`Utility.UpdateGrid`/`Deconstruct`、`UtilityManager.FromJson` 管线恢复、`PowerConnection` 与 `Workshop` 的 `RunConditions` 组合、`MonoBehaviour` 依赖（`MockConnection` 的 `Reconnect()` 直接 `throw new NotImplementedException()`，`:364-367`，证明从未测过 `Reconnect`/`Split`）；
- `PowerGridTest` 的 `MockConnection` 把 `IsConsumer`/`IsProducer` 用 `!IsStorage` 排除储能（与生产代码 `PowerConnection` 一致）；`Grid` 的 `connections` 通过反射取得（`PowerGridTest.cs:24-27`）——反射访问私有字段，改名字会断，属于测试坏味道。

---

## 5. Lua Mod 与双脚本运行时（MoonSharp + Mono.CSharp）

### 5.1 脚本子系统总览：三层分发结构

```
WorldController.OnEnable / MainMenuController.Start
  └─ new FunctionsManager()            // 建 13 个命名容器 Dictionary<string, Functions>（FunctionsManager.cs:15-32）
  └─ new PrototypeManager()            // 建 18 个 PrototypeMap<T>（PrototypeManager.cs:24-45）
  └─ new ModsManager()
        ├─ GetModsFiles()              // StreamingAssets/Data/Mods 下每个子目录 = 一个 mod（ModsManager.cs:36-40）
        ├─ LoadSharedFiles()           // 共享脚本/原型/资源（:111-128）
        └─ LoadMainSceneFiles() / LoadIntroFiles()  （按当前场景，:23-30）
              └─ LoadFunctions(fileName, functionsName) / LoadPrototypes(fileName, loader)
                    └─ LoadTextFile(folder, fileName, readText)   // 先基准目录再各 mod 目录（:204-221）
                          └─ FunctionsManager.Get(functionsName).LoadScript(text, functionsName, type)
                                ├─ Lua   → new LuaFunctions().LoadScript(...)    // MoonSharp Script
                                └─ CSharp→ new CSharpFunctions().LoadScript(...) // Mono.CSharp Evaluator
```

**`Functions`**（`Assets/Scripts/Models/Functions/Functions.cs`）：一个函数名容器，内部 `List<IFunctions> FunctionsSets`（`:29`）——每次 `LoadScript` 都会 `new LuaFunctions()` / `new CSharpFunctions()` 并**追加**到列表（`:36-58`），不是覆盖。调用 `Call(name, args)` → `GetFunctions(name)` 返回**第一个** `HasFunction(name)==true` 的 `IFunctions`（`:143-154`），然后调用它。由此推出一个**重要的 Mod 语义结论[新]**：
- **脚本函数：基准脚本先加载，先命中**。mod 的 `Furniture.lua` 与基准 `Furniture.lua` 各自成为一个 `LuaFunctions`（各有独立 MoonSharp `Script` 实例），`FunctionsSets` 里基准在前；`GetFunctions(name)` 从头扫描，所以**mod 只能"新增"基准里没有的函数，无法重定义（覆盖）同名事件函数**（如 `OnUpdate_Door`、`IsEnterable_AirlockDoor`）。mod 里与基准同名的函数会进入后面的 script 实例，永不被调用；反之若 mod 想替换某事件，必须改 XML 的 `<Action functionName="MyOnUpdate">`——但那也会撞原型覆盖（见下），或者新增家具类型；
- **原型 XML：后加载覆盖**。`PrototypeMap.LoadPrototypes` 对每个 `<Furniture>` 元素调 `LoadPrototype` → `Set(prototype)` → `prototypes[proto.Type] = proto`（`PrototypeMap.cs:176-190`、`:120-127`），同名 `type` 被 mod 的版本直接替换（`Add()` 还会打覆盖警告 `:133-141`，但 `LoadPrototype` 用 `Set` 无警告）；因此 mod 的 `Furniture.xml` 里重新定义 `door` 会替换基准 `door` 原型——**XML 可覆盖、Lua 不可覆盖、C# 函数静态方法按同名 `methods.Add` 会抛异常**（§5.4），三种资源语义不一致，是 Mod 系统最容易踩的坑；
- `Functions.LoadScript` 的返回值 bug：`bool result = false;` 全程没有再赋值，**永远返回 false**（`Functions.cs:36-58`）；`ModsManager` 不检查返回值，`LoadScript` 内部失败只打日志（Lua `ScriptRuntimeException`/`SyntaxErrorException`、C# 编译错误）。自研应让加载返回明确结果并汇总到 Mod 诊断面板；
- `FunctionsManager` 的 13 个容器名（`FunctionsManager.cs:19-31`）：`Furniture`、`Utility`、`RoomBehavior`、`Need`、`GameEvent`、`TileType`、`Quest`、`ScheduledEvent`、`Overlay`、`DevConsole`、`ModDialogBox`、`SettingsMenu`、`PerformanceHUD`；静态属性仅暴露其中部分，`Get(name)` 通用（`:146-159`）。注意 **`FunctionsManager` 构造器把静态字段 `static Dictionary<string, Functions> actions` 整个重建**（`:13,17`）——在 `MainMenuController` 与 `WorldController` 两个场景各 `new FunctionsManager()` 一次会清空上一场景的已加载函数（旧脚本随场景销毁需重新 `new ModsManager()`，**两个场景都各自加载 ModsManager 正是为此**：`MainMenuController.Start` `MainMenuController.cs:28` 与 `WorldController.OnEnable` `WorldController.cs:68`）；
- `IFunctions` 接口（`IFunctions.cs`）：`RegisterType(Type)`、`HasFunction(name)`、`LoadScript(text, scriptName)`、`Call(name, params object[])`、`Call<T>`、`CallWithError`。注意接口没有 `CallWithInstance`（该方法在 `Functions` 类上另有定义 `:90-113`——但查看 `Functions.CallWithInstance` 它循环 `functionNames`，构造 `instanceAndParams`，调用 `Call(functionName, instanceAndParams)`，然后若返回 `DynValue` 且是 String 就 `LogError(result.String)`——**约定：脚本函数返回字符串视为错误信息**；Lua 侧 `Furniture.lua:193` `Stockpile_UpdateAction` 返回 `"Stockpile has a zero-size stack. This is clearly WRONG!"` 即走此路径报错）。

### 5.2 MoonSharp（`LuaFunctions`）绑定与调用约定

`Assets/Scripts/Models/Functions/LuaFunctions.cs`（160 行，全文精读）：
- 构造器（`:19-47`）对**每个脚本实例**执行：
  - `UserData.RegisterAssembly()`——把全程序集所有 `[MoonSharpUserData]` 类注册给 MoonSharp（`AtmosphereComponent`、`Room`、`RoomBehavior`、`TemperatureDiffusion`、`World`、`WorldController`、`Tile`、`TileType`、`Furniture`、`Utility`、`Parameter`、`EventActions`、`Need`、`ModUtils`、`Connection`、`PowerConnection`、`FluidConnection` 等）；
  - `new Script()`——**每个脚本集合独立 Lua 状态**（因此基准 `Furniture.lua` 里的全局如 `ENTERABILITY_YES` 在 `RoomBehavior.lua`/`Need.lua` 的另一个 `LuaFunctions` 实例里**不可见**；`ConsoleCommands.lua` 的 `isNumeric`/`tobool` 也只在它自己的 script 里）；
  - `UserData.RegisterType<Vector3/Vector2/Vector4/UnityEngine.UI.Text>()`（`:28-31`）；
  - `RegisterGlobal(typeof(...))` 把 11 个类型挂为 Lua 全局（方法名 `script.Globals[type.Name] = type`，`:156-159`）：`Inventory`、`Job`、`ModUtils`、`World`、`WorldController`、`Connection`、`Scheduler`、`ScheduledEvent`、`RequestedItem`、`DevConsole`、`Settings`（`:36-46`）。这些全局使用户可以 `Inventory.__new(...)`、`Job.__new(...)`（MoonSharp 的静态类型 `__new` 构造语法，见 `Furniture.lua:215,219`、`Furniture.lua:292,316`、`Quest.lua:18`）、`Job.JobPriority.Low` 枚举、`World.Current.xxx` 静态属性访问（`World.Current` 是 `World` 的 `public static World Current`，`World.cs:90`）；
- `LoadScript(text, scriptName)`（`:59-73`）：`try { script.DoString(text); } catch (SyntaxErrorException e) { LogError("Lua", "[" + scriptName + "] LUA Parse error: " + e.DecoratedMessage); return false; } return true;`——**只捕获 `SyntaxErrorException`**；`DoString` 执行时若脚本顶层运行时异常（如 `ModUtils.ULog` 调用出错）抛 `ScriptRuntimeException`/其它会穿出→冒泡到 `ModsManager`→`ModsManager` 不捕获→可能中断后续文件加载（`LoadTextFile` 的 `readText` 调用无 try/catch，`ModsManager.cs:204-221`）[新·中]；`DoString` 顶层副作用：文件末尾 `ModUtils.ULog("Furniture.lua loaded"); return "LUA Script Parsed!"`——每个脚本都用 `return` 返回值被 `DoString` 忽略；
- `Call(functionName, throwError=false, args)`（`:137-150`）：`object func = script.Globals[functionName]; try { return script.Call(func, args); } catch (ScriptRuntimeException e) { LogError("Lua", ...DecoratedMessage); return null; }`——**运行时异常被吞并打日志**，调用方拿到 `null`/`DynValue.Nil`，继续运行（Lua 失败不会崩溃游戏，只是该帧该函数无效）；`Call<T>` → `Call(...).ToObject<T>()`——若 `Call` 返回 null 这里会 NRE（`:85-88`），`Call<T>` 的调用点 `Furniture.GetSpriteName`/`Utility.GetSpriteName`/`TileType.CanBuildHere` 都是用 `DynValue ret = ...Call(...)` 非泛型版再取 `.String`/`.Number`/`.Boolean`，若返回 null 可能 NRE（`Furniture.cs:626-627`、`Utility.cs:285-286`、`TileType.cs:148-152` 检查了 null）；
- `CallWithInstance(string[] functionNames, object instance, params object[] parameters)`（`:96-125`）：把 `instance` 插到参数表第 0 位、其余参数后移，逐函数调用；**instance==null 时只打日志 `"Instance is null, cannot call LUA function (something is fishy)."` 却仍然继续**（不 return）——`ScriptRuntimeException` 被捕获打日志；
- `Functions.CallWithInstance(List<string>, ...)`（`Functions.cs:90-113`）：核心分发——`Call(functionName, instanceAndParams)` 走的仍是 `Functions.Call(name, bool, params)` 私有重载（`:123-141`）：找不到函数时打 `"'X' is not a LUA nor is it a CSharp function!"` 并 return null（`throwError=true` 才抛异常；`CallWithError` 用于 DevConsole `InvokeCommand` `InvokeCommand.cs:167-176`）。

**Lua 侧可调用 API 实例**（对照脚本源码，列出环境/能源/房间域的全部绑定面）：

| Lua 表达式 | C# 承载 | 定义锚点 | 用途/备注 |
|---|---|---|---|
| `furniture.Parameters["x"].ToFloat()/ToInt()/ToBool()/SetValue()/ChangeFloatValue()/Value` | `Parameter` | `Parameter.cs:72-211` | 家具参数系统，XML `<Params><Param name value>` 注入 |
| `furniture.Tile` / `furniture.Tile.Room` / `.GetNeighbours(false)` | `Furniture.Tile` → `Tile` | `Furniture.cs:272`（`Tile` 属性）、`Tile.cs:70,367` | `IsEnterable_AirlockDoor` 用 `furniture.Tile.GetNeighbours(false)` 找两邻房（`Furniture.lua:59,63`） |
| `tile.Room.GetGasPressure()` / `.GetGasPressure("O2")` | `Room` | `Room.cs:53-61` | 室外返回 0 |
| `room.Atmosphere.CreateGas(name, amountPerTile, temp)` / `.DestroyGas(name, amount)` / `.MoveGasTo(targetAtmo, flow)` / `.GetTemperature()` / `.SetTemperature(t)` / `.GetGasAmount(name)` | `AtmosphereComponent` | `AtmosphereComponent.cs:49-229` | **注意**：Lua 调 `room.Atmosphere.CreateGas("O2", gasAmount / room.TileCount, 0.0)`（`Furniture.lua:452`）传每瓦片量=总量/瓦片数；`AirPump_OnUpdate` 调 `sourceRoom.Atmosphere.MoveGasTo(targetRoom.Atmosphere, flow)`（`Furniture.lua:527`）直接搬 `gas_throughput*dt` 总量；`OxygenCompressor_OnUpdate` 调 `room.Atmosphere.DestroyGas("O2", gasAmount / room.TileCount)`（`:459`） |
| `tile.EqualiseGas(factor)` | `Tile.EqualiseGas` → `RoomManager.EqualiseGasByTile` | `Tile.cs:306-309` | 门/通风口泄漏 |
| `room.RoomBehaviors["roombehavior_airlock"].CallEventAction("PumpIn", pressure)` | `RoomBehavior.CallEventAction` `[MoonSharpVisible(true)] private` | `RoomBehavior.cs:416-420` | 气闸泵控制（`Furniture.lua:94,96,102`） |
| `room.HasRoomBehavior("roombehavior_airlock")` | `Room.HasRoomBehavior` | `Room.cs:262-265` | `IsEnterable_AirlockDoor` 判断 |
| `pump.Parameters["out_direction"]` / `pump.Tile.South().Room == roomBehavior.room` | `RoomBehavior.room`（`Room` 属性） | `RoomBehavior.cs:138`（`public Room Room { get; private set; }`）→ Lua 小写 `.room` | MoonSharp 用户数据成员小写访问？——`RoomBehavior.lua:22` 写 `roomBehavior.room` 与 `roomBehavior.ControlledFurniture` 混用；大小写兼容性见 §5.9 待核验 |
| `pump.UpdateOnChanged(pump)` / `pressureDoor.UpdateOnChanged(pressureDoor)` | `Furniture.UpdateOnChanged` `[MoonSharpVisible(true)] private` | `Furniture.cs:1389-1396` | 触发 `Changed` 事件刷新精灵（`RoomBehavior.lua:18,29,43,58,69`、`Furniture.lua:453,460,472,592`） |
| `furniture.IsOperating` | `Furniture.IsOperating`（get/set） | `Furniture.cs:504-545` 附近 | `AirPump_OnUpdate` 先查 `if (furniture.IsOperating == false) return;`（`Furniture.lua:485`） |
| `furniture.SetAnimationState(s)` / `SetAnimationProgressValue(cur,max)` | `Furniture` | `Furniture.cs:569-596` | 动画 |
| `furniture.PowerConnection.OutputRate = ...` | `PowerConnection.OutputRate`（get/set） | `PowerConnection.cs:157-160` | `SolarPanel_OnUpdate`（已注释停用，`Furniture.xml:885`） |
| `furniture.Deconstruct()` | `Furniture.Deconstruct` | `Furniture.cs:990-1060` | `CloningPod_JobComplete`/`OreMine_OreMined`（`Furniture.lua:406,668`） |
| `furniture.verticalDoor` | `Furniture.VerticalDoor` | `Furniture.cs:207` | `OnUpdate_Door`/`Door_GetSpriteName` 旋转朝向 |
| `World.Current.temperature.RegisterSinkOrSource(furniture)` / `.DeregisterSinkOrSource` | `TemperatureDiffusion` | `TemperatureDiffusion.cs:51-67`；字段 `World.temperature` `World.cs:28` | `Heater_InstallAction`/`Rtg_InstallAction`（`Furniture.lua:432,683`） |
| `World.Current.GetTileAt(x,y,z)` | `World.GetTileAt` | `World.cs:187-195` | `AirPump_OnUpdate` 取四邻（`Furniture.lua:491-494`） |
| `World.Current.CharacterManager.Create(tile)` | `CharacterManager` | `CharacterManager.cs`（`CharacterManager.Create`） | `CloningPod_JobComplete`（`Furniture.lua:405`）、`GameEvent.lua:16` |
| `World.Current.inventoryManager.PlaceInventory(tile, inv)` | `World.InventoryManager` | `World.cs:111`；`InventoryManager` | `Furniture.lua:246,292,316,370,664`、`Quest.lua:22`——**Lua 写小写 `inventoryManager`，C# 属性为 `InventoryManager`**（大小写待核验，见 §5.9） |
| `World.Current.shipManager` / `World.Current.ShipManager`、`World.Current.shipManager.AddShip/IsOccupied/...` | `World.ShipManager` | `World.cs:164` | `Furniture.lua:605/613/618/620/704/714` 混用大小写 |
| `World.Current.FurnitureManager.CountWithType(type)` | `FurnitureManager.CountWithType` | `FurnitureManager.cs:160-163` | `Quest.lua:9`、`NeedState`（C#） |
| `World.Current.Width/Height/Depth` | `World` | `World.cs:93-99` | `GameEvent.lua:15` |
| `Inventory.__new(type, amount[, maxStack])`、`Job.__new(...)`、`RequestedItem.__new(...)` | `RegisterGlobal` 类型 | `LuaFunctions.cs:36-46` | `Furniture.lua:215-227,275-283,292,316,347-358,383-391,635-646`、`Quest.lua:17`、`Furniture.lua:514` |
| `Job.RegisterJobWorkedCallback / RegisterJobCompletedCallback / CancelJob`、`job.Description/acceptsAny/canTakeFromStockpile` | `Job` 公开成员 | `Job.cs` | `Furniture.lua:228-236` 等 |
| `ModUtils.ULog/ULogWarning/ULogError/ULogChannel/Round/Clamp01/Clamp/GetTileAt/GetPlugablePowerConnectionForTile` | `ModUtils` 静态工具 | `ModUtils.cs:17-150` | `Overlay.lua:24,40,44`、`Furniture.lua:492`、`RoomBehavior.lua:35,64` |
| `WorldController.Instance.dialogBoxManager.ShowDialogBoxByName("Filter")` | `WorldController` | `WorldController.cs:33,37` | `Furniture.lua:156-158` |
| `WorldController.Instance.TradeController.CallTradeShipTest(furniture)` | `WorldController` | `WorldController.cs:35` | `Furniture.lua:425-427` |
| `os.clock()` | MoonSharp 标准库 | — | `RoomBehavior.lua:35,50,64` 气闸泵冷却计时（2 秒），**用墙钟而非游戏时间**——暂停/加速游戏时气闸冷却时间不随游戏时间缩放[新] |

**Lua 全局变量污染**：`RoomBehavior.lua` 用 `roomBehavior.Parameters["pump_off_time"].SetValue(os.clock())` 存时间戳（`RoomBehavior.lua:64`）；`Overlay.lua` 的 `oxygenValueAt` 里 `room = tile.room`（无 `local`，污染全局）；`powerValueAt` 的 `zero`/`multiplier` 也是全局（`Overlay.lua:21,27-28`）；每个 `LuaFunctions` 独立 Script 实例所以污染不跨文件，但同一文件内多次调用会互相覆盖——小问题但值得提醒 Mod 作者。

### 5.3 `CSharpFunctions`：Mono.CSharp 现场编译与反射调用

`Assets/Scripts/Models/Functions/CSharpFunctions.cs`（296 行，全文精读）：
- 构造器（`:24-33`）：`script = new Script()`（仅用于 `DynValue.FromObject(script, ret)` 转返回值）、`methods = new Dictionary<string, MethodInfo>()`、`CompilationResult = new CompilingResult()`、`evaluator = null`；
- `LoadScript(text, scriptName)`（`:63-114`）：
  1. `evaluator = new Evaluator(new CompilerContext(new CompilerSettings(), CompilationResult));`
  2. 遍历 `AppDomain.CurrentDomain.GetAssemblies()`，除 `FullName.Contains("System.Core")` 外全部 `evaluator.ReferenceAssembly(asm)`（`:71-80`）——注释理由"跳过 System.Core 防止脚本里 using System.Linq 时的歧义"；
  3. 先查"是否已存在"：`GetCompiledAssembly(scriptName)`（内部 `evaluator.Evaluate("typeof(MonoSharp_DynamicAssembly_" + name + ");")`），**如果已存在则不再编译**（`:83-89`）——字面意思是"脚本名相同的 C# 脚本已编译过就复用旧程序集"（如果同一名字再次加载改过的源码，**不会重新编译**——名义上的热重载对 C# 实际不生效[推断]：新 Evaluator 的 `Evaluate` 能解析到 AppDomain 里此前编译出来的动态程序集类型吗？若不能则返回 null 并重新编译；若自己的动态程序集已加入 AppDomain 则可能解析成功。因此"同名 C# 脚本第二次加载走复用"是作者意图，效果依赖 Mono.CSharp 行为，未运行验证）；
  4. 否则 `evaluator.Compile(text + GetConnectionPointClassDeclaration(scriptName))`，其中 `GetConnectionPointClassDeclaration` 追加 `public struct MonoSharp_DynamicAssembly_<name> {}`（`:172-175`）——作为该脚本所属动态程序集的"定位锚点类型"；
  5. `GetCompiledAssembly(scriptName)` 再次 `typeof(MonoSharp_DynamicAssembly_<name>)` 拿到 `Assembly`；失败则 `if (CompilationResult.HasErrors) LogError("CSharp", "[name] CSharp compile errors (N): ...")`；
  6. `CreateDelegates(assembly)`（`:182-201`）：遍历 `assembly.GetTypes()` 的所有 `BindingFlags.Public | Static` 方法，`methods.Add(method.Name, method)`——**同名静态方法（重载或跨类）会抛 `ArgumentException`**（被外层 catch 捕获→LogError→`return false`），因此热脚本内不能有重载/同名方法（`OverlayFunctions.cs` 两个方法名不同 OK；`CommandFunctions.cs` 36 个 `public static` 方法名全唯一）；
  7. `catch (Exception ex)` → LogError `"Problem loading functions from CSharp script: ..."` 返回 false；
- `Call(functionName, args)`（`:121-125`）：`object ret = methods[functionName].Invoke(null, args); return DynValue.FromObject(script, ret);`——`Invoke` 抛出的异常（TargetInvocationException）不捕获，向上冒泡到 `Functions.Call`（它也不捕获，只有 Lua 路径捕获 `ScriptRuntimeException`）→ **C# 热函数内部未捕获异常会一路冒到 UI 调用方**（如 `OverlayMap.valueAt`、`Furniture.GetSpriteName`）[新]；`Call<T>` 直接 `(T)methods[functionName].Invoke(null, args)`（`:132-135`）；`CallWithError` 委托 `Call`（`:167-170`）；`RegisterType` 空实现（C# 函数不获 userdata）；
- `CompilingResult : ReportPrinter`（`:228-296`）：`Print` 把非 warning 放 `Errors`、warning 放 `Warnings`，带 `CSxxxx` 错误码格式化；`Errors` 不清空（`Reset` 未被调用，每个实例只 LoadScript 一次）；`GetErrorsLog()` 拼多行；
- **已加载的热 C# 脚本**（`Assets/StreamingAssets/CSharp/`，5 个文件，共 `public static` 方法：CommandFunctions 36、SettingsMenuFunctions 22、PerformanceHUDFunctions 5、FurnitureFunctions 4、OverlayFunctions 3）：
  - `FurnitureFunctions.cs`：`GetWorkshopPercentageProgress`、`PowerCellPress_StatusInfo`、`WaterGenerator_StatusInfo`——用于 `GetProgressInfo fromFunction=...`（`Furniture.xml:403,477,757`）；
  - `OverlayFunctions.cs`：`PowerGridAt(tile, world)`、`FluidGridAt(tile, world)`——**文件头部有 `using System.Linq;` 且使用 `.FirstOrDefault(...)`**（`OverlayFunctions.cs:1,14,25`）——如果第 2 步真的排除了 System.Core，此文件可能编译失败 → `power_network`/`fluid_network` 两个 Overlay 报 `"Couldn't find a function named ..."`（`OverlayMap.cs:268-272`）[推断·待运行验证]；
  - `CommandFunctions.cs`：DevConsole 命令实现（`SetFontSize`、`SetTimeStamp`、`ChangeCameraPosition`、`Run_LUA`、`SetCharacterHealth`、`DamageCharacter`、`PlaceFurniture`、`DoBuild`、`FloodFillRoomAt`、`GetTemperature`、`SetRoomGas`、`FillRoomWithAir`、`EmptyRoom`、`GetAllRoomIDs` 等，还有 `SetRoomGas/SetAllRoomsGas/FillRoomWithAir/FillAllRoomsWithAir/EmptyRoom/EmptyAllRooms` 环境作弊命令 `:334-410`；`Run_LUA` `:25-34`）；
  - `SettingsMenuFunctions.cs`（22 个方法）、`PerformanceHUDFunctions.cs`（5 个）——设置与性能面板。
- **C# 热函数调用无沙箱**：`CommandFunctions.cs` 可直接操作 `World.Current`、`CharacterManager`、`Settings`；任意 mod 的 `.cs` 可 `using System.IO/Reflection` 等；`CommandFunctions.cs` 头部还有 `using UnityEngine.UI` 等。只适合单机可信 Mod，见 §8。

### 5.4 `EventAction`：XML 声明的事件回调注册表

`Assets/Scripts/Models/Events/EventAction.cs`（130 行，全文）：
- `protected Dictionary<string, List<string>> actionsList`（`:24`）：事件名 → Lua/C# 函数名列表；
- `ReadXml(XmlReader reader)`（`:43-64`）：读当前 `<Action>` 的 `event`、`functionName` 属性，`Register(name, functionName)`——缺属性打 LogError 但仍继续（`name`/`functionName` 为 null 时 `Register` 会建 `actionsList[null]` 或加 null 函数名，运行期 `CallWithInstance` 打 `"' is not a LUA nor is it a CSharp function!"`——`Functions.cs:100-103` 对 null functionName 有判空日志，`name == null` 的 key 在 `Trigger` 里查 `actionsList.ContainsKey(actionName)` 不会命中，安全）；
- `Trigger<T>(actionName, target, params object[] parameters)`（`:102-111`）：若事件在列表且非 null → `FunctionsManager.Get(target.GetType().Name).CallWithInstance(actionsList[actionName], target, parameters)`——**用 `target` 的运行时类型名找函数容器**（`Furniture`→`"Furniture"`，`RoomBehavior`→`"RoomBehavior"`，`Need`→`"Need"`，`Utility`→`"Utility"`）；`GameEvent`、`ScheduledEvent`、`Quest` 的调用走各自类的直接 `FunctionsManager.X.Call(...)`（未走 Trigger）——实际 grep：`GameEvent` 2 处、`Quest` 2 处、`ScheduledEvent` 1 处都是直接调用；
- `Clone()`（`:30-37`）：**浅拷贝 `actionsList = new Dictionary<string, List<string>>(actionsList)`**——value 是同一个 `List<string>` 引用！对克隆后的家具原型 `Register`/`Deregister`（运行期）会同时改原型与所有实例；目前运行期代码不调 `Register`，但一旦 mod/自研这么做就会互相污染[新·低]；
- **全库 Trigger 调用点与事件表**（grep + 逐文件核对）：

| 事件名 | 触发者/位置 | 目标类型 | 绑定脚本示例 | 状态 |
|---|---|---|---|---|
| `OnInstall` | `Furniture.PlaceInstance` `Furniture.cs:480`；`Utility.PlaceInstance` `Utility.cs:269` | Furniture/Utility | `Heater_InstallAction`、`Rtg_InstallAction`、`Vent_SetOrientationState` | 有效 |
| `OnUninstall` | `Furniture.Uninstall/Deconstruct` `Furniture.cs:905,1007`；`Utility.Deconstruct` `Utility.cs:416`；`RoomBehavior.Deconstruct` `RoomBehavior.cs:291` | Furniture/Utility/RoomBehavior | `Heater_UninstallAction`、`Rtg_UninstallAction` | 有效（**`Furniture.Uninstall` 与 `Deconstruct` 先 `UnplaceFurniture`/`Removed` 后才 `DoRoomFloodFill`**，顺序见下） |
| `OnUpdate` | `Furniture.FixedFrequencyUpdate` `Furniture.cs:552`（仅当 `canFunction==true`）；`RoomBehavior.Update` `RoomBehavior.cs:183`；`Need.Update` `Need.cs:105`（`EventActions.HasEvent("OnUpdate")` 时） | Furniture/RoomBehavior/Need | `OnUpdate_Leak_Door`、`OnUpdate_Leak_Airlock`、`AirPump_OnUpdate`、`Vent_OnUpdate`、`OxygenCompressor_OnUpdate`、`Stockpile_UpdateAction`、`CloningPod_UpdateAction`、`OnUpdate_Oxygen`（Need） | 有效（`RoomBehavior.Update` 无调用者→气闸 `OnUpdate` 死） |
| `OnFastUpdate` | `Furniture.EveryFrameUpdate` `Furniture.cs:495`（每帧，若 `RequiresFastUpdate` 已注册） | Furniture | `OnUpdate_Door`、`OnUpdate_AirlockDoor`（门开合动画） | 有效 |
| `OnPowerOff` | `Furniture.FixedFrequencyUpdate` `Furniture.cs:537-540`（从 `prevUpdatePowerOn==true` 变 `canFunction==false` 的首帧触发一次） | Furniture | `OxygenCompressor_OnPowerOff`（但 `oxygen_compressor` 无 PowerConnection，永不触发） | 半有效 |
| `OnChange` | **无 `Trigger("OnChange")`**（grep 无） | — | `Vent_SetOrientationState` 在 `Furniture.xml:968` 声明但只靠 `OnInstall` 调用一次 | 死声明 |
| `OnUpdateTemperature` | **无 Trigger** | — | `Rtg_UpdateTemperature` 声明于 `Furniture.xml:1154`，Lua 函数不存在 | 死声明 |
| `OnControl` | `RoomBehavior.Control(room)` `RoomBehavior.cs:405` | RoomBehavior | `OnControl_Airlock` | 有效 |
| `PumpIn`/`PumpOut`/`PumpOff` | `RoomBehavior.CallEventAction`（Lua `IsEnterable_AirlockDoor` 调用）`RoomBehavior.cs:416-420` | RoomBehavior | `PumpIn_Airlock`/`PumpOut_Airlock`/`PumpOff_Airlock` | 有效（被动触发） |
| `OnEmptyNeed`/`OnSevereNeed`/`OnCriticalNeed`/`OnModerateNeed` | `Need.Update` `Need.cs:112-141`（按 `Amount` 阈值分级） | Need | 无绑定（`Need.xml` 仅 `oxygen` 有 `OnUpdate`） | 预留钩子 |
| 其他（`OnFastUpdate`/`OnPowerOff` 之外） | — | — | `Overlay` 的 `oxygenValueAt` 等不是事件而是 Overlay 原型直接点名函数 | — |

- 注意 `Furniture.FixedFrequencyUpdate` 里事件触发顺序：先 `component.CanFunction()` 全量 → 置 `IsOperating` → 若 `canFunction==false`：`prevUpdatePowerOn` 为真才 `Trigger("OnPowerOff")`；`Jobs.PauseAll()`；return；否则 `prevUpdatePowerOn=true; Jobs.ResumeAll(); EventActions.Trigger("OnUpdate", this, deltaTime); foreach component FixedFrequencyUpdate(deltaTime); Animation.Update(deltaTime)`（`Furniture.cs:509-564`）——**组件的 `FixedFrequencyUpdate` 在 Lua `OnUpdate` 之后**，而 `CanFunction` 在 `OnUpdate` 之前；`OnPowerOff` 之后直接 return，不再调组件更新（所以 `PowerConnection` 的 `Efficiency`、`Workshop` 的 `IsRunning` 等都不更新）——注意 `GasConnection`/`PowerConnection` 的 `CanFunction` 在每个慢更周期先跑，再由 `FixedFrequencyUpdate` 写 `IsRunning`；
- `Furniture.Uninstall` vs `Deconstruct`：`Uninstall` 触发 `OnUninstall` → `UnreserveTileAsWorkSpot` → `Tile.UnplaceFurniture()` → `Removed(this)`（`FurnitureManager.OnRemoved` 移除列表、取消 fast/slow 更新）→ 若 `RoomEnclosure` 则 `DoRoomFloodFill(Tile, false)` → `RegenerateGraphAtTile` → 通知邻居 `Changed`（`Furniture.cs:888-956`）；`Deconstruct` 类似但多返还材料并少 `UnplaceFurniture` 差异（`:990-1060`）——两者都在 `Tile.UnplaceFurniture()` 后访问 `Tile` 字段做泛洪：`Tile.UnplaceFurniture` 把 `tile.Furniture = null`（`Tile.cs:194-201`），`DoRoomFloodFill(Tile, false)` 以已无家具的格为源，`ActualFloodFill` 判断 `sourceTile.Furniture` 为 null 可正常泛洪；**`OnUninstall` 发生时 `furniture.Tile` 仍指向旧 tile、`furniture.Tile.Furniture` 还是旧家具（因为 `UnplaceFurniture` 之后才置 null？看 `Uninstall` 顺序：`EventActions.Trigger("OnUninstall", this)`（`:905`）→ `Tile.UnplaceFurniture()`（`:910`）**——`OnUninstall` 时 `Tile.Furniture` 还在；`Heater_UninstallAction` 调 `DeregisterSinkOrSource(furniture)` 没问题；**但 `FurnitureManager.OnRemoved` 中 `TimeManager.Unregister[Fast/Slow]Update` 在 `Removed(this)` 里**（`FurnitureManager.cs:227-235`），而 `DoRoomFloodFill` 在 `Removed` 之后 → 若 `DoRoomFloodFill` 里触发的 `RoomManager` 事件没人订阅，安全；`Uninstall` 里 `Tile` 属性仍指旧 tile 但 `Room` 可能已被泛洪改变——`GenerateHeatFromFurniture` 若 `sinksAndSources` 残留已卸载的 heater 会怎样？`OnUninstall` 已注销，安全。

### 5.5 `Parameter`：字符串化参数树与 Lua/C# 数据契约

`Assets/Scripts/Models/Functions/Parameter.cs`（286 行，全文）：
- 数据结构：`name`（string）、`value`（string，**唯一存储值类型，按需 `ToFloat/ToInt/ToBool` 解析**）、`contents: Dictionary<string, Parameter>`（嵌套参数组）（`:19-25`）；**所有数值都以字符串保存**——XML、存档、脚本读写全走字符串，造成浮点累计精度漂移（`ChangeFloatValue` 用 `string.Empty + (ToFloat() + value)` 再 `float.TryParse`，`Parameter.cs:208-211`）和比较困难（`ToBool` 把 `"true"` 或 `ToFloat().AreEqual(1)` 认作 true，`:175-185`——`"1"` 算 true，`"True"` 也算，但 `"yes"` 不算；`Pow`/`Workshop` 的 `RunConditions` 条件值依赖此转换）；
- 索引器 `this[key]`（`:78-95`）：**读取不存在的键会自动新建空 Parameter 并插入**（BUG #20）——在电力组件中这被用来隐式初始化 `pow_*` 参数，但副作用：任何拼写错误的 `furniture.Parameters["typo"].ToFloat()` 静默返回 0 并污染参数表（存档时多出 `"typo": null` 键）；
- XML 读取 `ReadXml(reader)`（`:97-143`）：从 `<Params>`/`<Param name>` 递归读，单层空元素 `<Param name="x" value="y" />` 建标量；嵌套元素递归成 Parameter 组；
- 序列化缺陷（BUG #2 `:242-255`：`foreach` 里第一轮就 `return contentsJson;`，多键首层只输出第一个；BUG #19 `:257-277`：`FromJson` 以 `valueToken.Children().Count() > 1` 判断嵌套组，单子键的嵌套组会被当成标量字符串）——**直接影响**：存档中带多个 `Parameters` 子键的家具（门、电源、工坊、氧气机、热源等所有有 `<Params>` 多键的家具！）在 `Furniture.ToJSon` 时只会写 `Parameters` 的第一个键；读档时`furniture.FromJson` `Parameters.FromJson` 用 `Children().Count()>1` 判断：若存档 `Parameters` 只有一个键 `{"openness": "0.5"}` → 作为标量字符串赋值给一个 `Parameter("openness")`？看 `Furniture.FromJson`（`Furniture.cs:833-842`）：`Parameters.FromJson(furnitureJObject["Parameters"])` → `Parameter.FromJson` 对每个 property 建 `new Parameter(key)` → `valueToken` 是字符串 JValue，`Children().Count()==0`（字符串无子）→ `parameter.SetValue((string)valueToken)`，再 `AddParameter` 到根 `Parameters`——okay；多键则只存了第一个键，读档只恢复第一个键，**其余参数丢失回退到原型默认值**（`PlaceFurniture` 先 `Clone()` 原型，`Clone` 深拷贝原型参数（`Parameter(Parameter other)` 深拷贝，`:57-70`），然后 `FromJson` 只覆盖存档中的键）——所以**家具读档后所有多键参数中除第一个外全部回退到原型默认值**：例如 `door` 的 `openness`/`is_opening`/`thermal_diffusivity` 只剩第一个 `openness` 被恢复，`is_opening`/`thermal_diffusivity` 变回原型默认（0/0.2）；`heater` 的 `base_heating`/`pressure_threshold` → 只 `base_heating` 恢复，`pressure_threshold` 回默认 0.5；`rtg` 同样；`accumulator`/`water_tank` 的 `pow_accumulator_charge` 只第一个恢复？——**且 `Parameter.ToJson` 的首键顺序取决于 `Dictionary` 遍历顺序（.NET 中一般按插入顺序，但不保证）**——这是存档可靠性的硬伤，主报告已列，这里补"回退原型默认值"的后果与温度/气体/电力的关联；尤其 `pow_is_running`/`pow_efficiency`/`fluid_stored_amount` 等由组件写入的参数若不在首键，储能读档即清零（`accumulator` 的 `pow_accumulator_charge` 是 `<ParameterDefinitions>` 的第一个，其值是 `FurnitureParams["pow_accumulator_charge"]`——是否成为 `Parameters` 的插入顺序首键？`PowerConnection.Initialize` 在 `PlaceInstance` 的 `component.Initialize(furnObj)` 时调用 `CurrentAccumulatorCharge.SetValue(0f)` 会建键 `pow_accumulator_charge`；`FromJson` 时 `Clone()` 的原型 `Parameters` 由 `ReadXml` 读 XML `<Params>`（`accumulator` 的 XML `<Params>` 只有没有 `<Params>` 段！`Furniture.xml:1019-1066` 无 `<Params>`，只有 `<ParameterDefinitions>` 内的名字定义）——参数是 `Initialize` 时创建的：`pow_accumulator_charge`（index 0）、`pow_accumulator_index`、`pow_is_running`、`pow_is_connected`、`pow_efficiency`、`pow_out_needed`，加 `pow_is_running`/`pow_efficiency` 等——但 `accumulator` 的 `Provides != null && Capacity>0` 时 `Initialize` 写 `CurrentAccumulatorCharge.SetValue(0f); CurrentAccumulatorChargeIndex.SetValue(0);`（`:354-361`）在 `ParamsDefinitions` 默认创建之后（`:345-349`）→ 键插入顺序：先读取 `IsRunning`? `Initialize` 顺序：`FurnitureParams[ParamsDefinitions.CurrentAcumulatorCharge.ParameterName]`→建 `pow_accumulator_charge`（键1）、`CurrentAccumulatorChargeIndex`（键2）、`IsRunning`（键3）、`Efficiency`（键4）、`OutputIsNeeded`（若 OutputCanVary，不适用）、`OnReconnecting` 中 `FurnitureParams`...；`CanFunction` 中 `IsRunning`/`IsConnected`；`Accumulator` 的储能 `pow_accumulator_charge` 是键 1 → 多键序列化只写键 1 = **储能电荷恰好能保存**，而 `pow_accumulator_index` 等可由它派生（但 `FromJson` 只 `Parameters.FromJson` 写回一个标量 `pow_accumulator_charge`，不调用 `StoredAmount` setter → **`pow_accumulator_index` 不更新**（视觉索引不刷新）——细节[推断]）。总之，Parameter 的两处 bug 让所有环境/能源家具的存档往返丢失多键参数，必须在自研中改为结构化可自描述格式（JSON object 带类型 tag 或固定 schema）。
- `Parameter.HasContents()`：`contents.Count > 0`（`:237-240`）；`Parameter.Keys()` 返回数组（供 Lua）；`ToString(defaultValue)` 等。

### 5.6 `ModsManager`：目录追加与加载细节

`Assets/Scripts/Models/InputOutput/ModsManager.cs`（245 行，全文）：
- 路径：`Path.Combine(Application.streamingAssetsPath, "Data", "Mods")`（`:63-66`），只取**第一层子目录** `GetDirectories()`（不递归、无排序、**未按 `DirectoryInfo.Name` 过滤 `.meta` 或 `.git`**——`StreamingAssets/Data/Mods/` 下若有 `README.md` 不是目录不影响；当前只有 `README.md` 所以 `mods` 为空数组）；
- 构造器（`:17-31`）：`mods = GetModsFiles()` → `LoadSharedFiles()` → 若 `SceneController.Instance.IsAtIntroScene()` `LoadIntroFiles()`，否则 `IsAtMainScene()` `LoadMainSceneFiles()`。**在 `WorldController.OnEnable` 调用时场景是 `_World`（`IsAtMainScene()==true`），所以主加载链有效；`MainMenuController.Start` 时场景 `MainMenu`（`IsAtIntroScene()==true`）**；`SceneController.IsAtIntroScene/IsAtMainScene`（`SceneController.cs:80-92`）用 `SceneManager.GetActiveScene().name` 字符串比较；
- `LoadTextFile(directoryName, fileName, readText)`（`:204-221`）：
  ```csharp
  string filePath = Path.Combine(StreamingAssets, directoryName, fileName);
  if (File.Exists(filePath)) readText(filePath);
  foreach (DirectoryInfo mod in mods)
  {
      filePath = Path.Combine(mod.FullName, fileName);   // 注意：不是 mod.FullName/directoryName/fileName
      if (File.Exists(filePath)) readText(filePath);
  }
  ```
  - **mod 目录布局是"平铺"**：mod 目录根部放 `Furniture.xml`、`Furniture.lua`、`FurnitureFunctions.cs` 等，而不是 `mod/Data/Furniture.xml`；但 `LoadDirectoryAssets(directoryName, ...)` 走 `Path.Combine(mod.FullName, directoryName)`（`:228-244`）→ mod 内图片/音频在 `<mod>/Images/...`、`<mod>/Audio/...`、`<mod>/Shared/Images/...`、`<mod>/MainMenu/Images/...`（`Data/Mods/README.md` 也写 "Add Furniture.xml, Furniture.lua, and Images folder"）——**同一 mod 目录里 XML/Lua 在根、资源在子目录**，文档和实现一致但容易与"Data 目录结构"混淆；
  - **base 先、mod 后**（按 `GetDirectories()` 返回顺序，NTFS 上通常按字母，未显式排序）——原型后者覆盖前者；Lua 函数后者只能追加新名（见 §5.1）；C# 同名脚本先编译并加入 `methods`——**若两个 mod 都提供同名 C# 函数（如都定义 `FurnitureFunctions.cs` 的 `PowerCellPress_StatusInfo`），第二次 `methods.Add` 抛异常 → 整个第二个 C# 文件加载失败**（LogError），不是覆盖[新]；
- `LoadFunctions(fileName, functionsName)`（`:135-162`）：由扩展名决定 `LUA` 或 `CSharp` 子目录；基准文件路径 `StreamingAssets/<LUA|CSharp>/<fileName>`，mod 文件 `<mod>/<fileName>`；若基准文件不存在只 `LogError`；`LoadScript(text, functionsName, scriptType)`；
- `LoadPrototypes(fileName, loader)`（`:169-179`）：基准 `StreamingAssets/Data/<fileName>`，mod 为 `<mod>/<fileName>`；**与 `LoadFunctions` 不同，它对 `File.Exists` 失败静默跳过**（`LoadTextFile` 的 `File.Exists` 守卫在 `readText` 外，没文件就不调用 loader，也**无错误日志**）→ 当前仓库 `ModsManager.cs:92` 调 `LoadPrototypes("ScheduledEvents.xml", ...)` 但 `StreamingAssets/Data/` 下的文件是 `SheduledEvents.xml`（少一个 c，`ls` 已核）→ **`ScheduledEvents.xml` 实际未加载且无任何报错**（`ScheduledEvent.lua` 已加载但原型 Map 为空）[新]。同样 `ModsManager.cs:127` 的 `LoadFunctions("PerfanceHUDCommands.lua", "PerformanceHUD")` 拼错（磁盘 `PerformanceHUDCommands.lua`）→ 打 LogError "file not found"（BUG #16），`PerformanceHUD` 只剩 `PerformanceHUDFunctions.cs`（5 个 C# 方法）；
- `LoadFunctionsInFile(FileInfo file, functionsName)`（`:47-58`）：给 `DialogBoxManager.LoadModdedDialogBoxes` 用（`DialogBoxManager.cs:162-186`）：遍历 `StreamingAssets/UI/DialogBoxes/` 下 `.xml`（`ModDialogBox.LoadFromXML`）与 `.lua`（`LoadFunctionsInFile(fileInfo, "ModDialogBox")`）——**只扫基准目录不扫 mod 目录**（`DialogBoxManager.cs:164-167` 无 mods 循环），与"mod 覆盖"无关，是内置"Mod 对话框"示例；`file.Extension == ".lua" ? Lua : CSharp`；
- `LoadMainSceneFiles()` 清单（`:68-103`）：`Furniture.lua`→`Furniture`、`Utility.lua`→`Utility`、`RoomBehavior.lua`→`RoomBehavior`、`Need.lua`→`Need`、`GameEvent.lua`→`GameEvent`、`Tiles.lua`→`TileType`、`Quest.lua`→`Quest`、`ScheduledEvent.lua`→`ScheduledEvent`、`Overlay.lua`→`Overlay`；`FurnitureFunctions.cs`→`Furniture`、`OverlayFunctions.cs`→`Overlay`；14 个 XML 原型（`Tiles`、`Furniture`、`Utility`、`RoomBehavior`、`Inventory`、`Need`、`Trader`、`Currency`、`GameEvents`、`ScheduledEvents`、`Stats`、`Quest`、`Headlines`、`Overlay`、`Ships`，其中 `ScheduledEvents.xml` 缺失）、`CharacterNames.txt`、`Images`/`Audio` 资源目录；
- `LoadSharedFiles()`（`:111-128`）：`Shared/Images`、`Shared/Audio`；`CommandFunctions.cs`/`ConsoleCommands.lua`→`DevConsole`；`ConsoleCommands.xml`→`DevConsole`；`SettingsTemplate.xml`、`PerformanceHUDTemplate.xml`；`SettingsMenuFunctions.cs`/`SettingsMenuCommands.lua`→`SettingsMenu`；`PerformanceHUDFunctions.cs`/`PerfanceHUDCommands.lua`（拼错）→`PerformanceHUD`；
- **热重载结论**：没有文件监听、没有"重新加载脚本"命令；要生效只能：
  1. 切场景重进（`WorldController.OnEnable`/`MainMenuController.Start` 重建 `FunctionsManager`/`PrototypeManager`/`ModsManager`——但 `World` 世界对象重建，等于重开游戏；`Interlude` 保留存档 `SaveWorld`）；
  2. `Run_LUA` 控制台命令一次性执行（`CommandFunctions.cs:25-34`）：`new LuaFunctions().LoadScript(code, "User Script")`——**每次 `new LuaFunctions()` 执行 `UserData.RegisterAssembly()`（全程序集反射扫描）+ `new Script()` + 注册类型/全局**，开销不小；且这个 `LuaFunctions` 不加入 `FunctionsManager` 的 `FunctionsSets`、脚本里的函数定义丢失，只能直接跑有副作用的语句（如 `World.Current.RoomManager[1].Atmosphere.CreateGas("O2",10,300)`——需 `World.Current` 全局在临时 `LuaFunctions` 构造中已 `RegisterGlobal(typeof(World))` 所以可用）；DevConsole `InvokeCommand` 机制（`ConsoleCommands.xml` 的 `FunctionName` 找 `FunctionsManager.DevConsole` 的 C#/Lua 函数，`InvokeCommand.cs:167-176` `CallWithError`）——热脚本调试的另一入口；
  3. `DialogBoxManager` 的 `LoadFunctionsInFile` 只在其初始化时调用一次；无运行期触发入口；
  - 因此 README/主报告所称"热编译"应理解为"源码即用的现场编译"（C# 无需 Unity 工程编译，修改 `StreamingAssets/CSharp/*.cs` 后**重启游戏**生效，而非运行中热重载）。

### 5.7 与 `[MoonSharpUserData]` 相关的暴露面

全库 `[MoonSharpUserData]` 标记的类（grep）：`AtmosphereComponent`、`Room`、`RoomBehavior`、`TemperatureDiffusion`、`World`、`WorldController`、`Tile`、`TileType`、`Furniture`、`Utility`、`Parameter`、`EventActions`、`Need`、`ModUtils`、`Connection`、`PowerConnection`、`FluidConnection`、`RoomManager`?（无：`RoomManager` 未标，`World.Current.RoomManager` 从 Lua 访问需要……`World.RoomManager` 属性是 `public RoomManager RoomManager`，但 `RoomManager` 类无 `[MoonSharpUserData]` → MoonSharp 默认不暴露无标记类型成员，Lua `World.Current.RoomManager` 可能返回 nil/受限？——`Furniture.lua` 等没直接用 `World.Current.RoomManager`，但 DevConsole `Run_LUA` 若要访问会受限[推断]；`Grid`/`PowerNetwork`/`FluidNetwork` 未标 `[MoonSharpUserData]`（`PowerConnection` 标了，但 Lua 只能调它暴露的公开属性/方法，如 `furniture.PowerConnection.OutputRate`（`PowerConnection.cs:157-160`）；`Grid` 未标则 `util.Grid` 从 Lua 不可达）。
- **私有方法暴露**：`[MoonSharpVisible(true)] private void UpdateOnChanged(...)` 在 `Furniture.cs:1389`、`Utility.cs:708`、`RoomBehavior.cs:450`；`RoomBehavior.CallEventAction` `:416`——MoonSharp 的 `MoonSharpVisible` 特性专门用来把 private 方法/字段暴露给脚本（`using MoonSharp.Interpreter.Interop;`）。
- `LuaFunctions` 注册的全局类型里 `Connection`、`Scheduler`、`ScheduledEvent`、`RequestedItem`、`DevConsole`、`Settings` 等并不都是 `[MoonSharpUserData]`（`Scheduler.Scheduler` 有？`Scheduler.cs` 头部是否标 `[MoonSharpUserData]`？`ScheduledEvent` 有？——未在本文核对，属于次要；`RegisterType` 与 `RegisterGlobal` 是两条路：`UserData.RegisterType<T>()` 注册实例代理，`script.Globals[type.Name] = type` 允许静态调用/`__new`）。

### 5.8 现有脚本文件职责速览（全部 13 个 `.lua` + 5 个 `.cs` 热脚本）

| 文件（行数） | 函数容器 | 关键函数/职责 |
|---|---|---|
| `LUA/Furniture.lua`（723） | `Furniture` | 门/气闸门开关动画与泄漏、`IsEnterable_AirlockDoor`、气泵 `AirPump_OnUpdate`、通风口 `Vent_OnUpdate`、氧气压缩机、热源注册、`Stockpile_UpdateAction`、`MiningDroneStation_*`、`MetalSmelter_*`、`CloningPod_*`、`OreMine_*`、`Berth_*`、`PowerGenerator_FuelInfo`、若干 GetSpriteName；**含重复函数定义**：`Berth_TestSummoning`/`Berth_SummonShip`/`Berth_DismissShip` 各定义两次（`:601-624` 与 `:692-720`），Lua 后定义覆盖前定义（无 `local`），后者调用 `World.Current.ShipManager`（Pascal）而前者用 `shipManager`（小写）——`Furniture.lua` 文件内全局函数表以最后一次为准[新]：`Berth_TestSummoning` 第二次（`:692-700`）引用 `Berth_SummonShip`（第二份 `:702-711`，大小写 `ShipManager`） |
| `LUA/RoomBehavior.lua`（70） | `RoomBehavior` | `OnControl_Airlock`、`PumpOut_Airlock`/`PumpIn_Airlock`/`PumpOff_Airlock`（气闸泵控制；`os.clock()` 2 秒冷却） |
| `LUA/Need.lua`（17） | `Need` | `OnUpdate_Oxygen`（氧需求随 O2 压力增长/恢复） |
| `LUA/Overlay.lua`（73） | `Overlay` | `oxygenValueAt`、`roomNumberValueAt`、`powerValueAt`、`temperatureValueAt`、`thermalDiffusivityValueAt`（恒 255）、`heatGenerationValueAt`（恒 0） |
| `LUA/Tiles.lua`（14） | `TileType` | `CanBuildHere_Ladder`（只能建在室外） |
| `LUA/Quest.lua`（38） | `Quest` | `Quest_Have_Furniture_Built`、`Quest_Spawn_Inventory` |
| `LUA/GameEvent.lua`（24） | `GameEvent` | `Precondition_Event_NewCrewMember`、`Execute_Event_NewCrewMember`（每 30s 给中心格刷一个角色） |
| `LUA/ScheduledEvent.lua`（14） | `ScheduledEvent` | `ping_log_lua` |
| `LUA/ConsoleCommands.lua`（83） | `DevConsole` | `isNumeric`、`tobool`、`Set_FontSize`、`Clear`（帮助函数） |
| `LUA/Utility.lua`（20） | `Utility` | `UtilityContextTest1/2`（示例） |
| `LUA/SettingsMenuCommands.lua`（15） | `SettingsMenu` | 示例命令（未全文精读，文件小） |
| `LUA/PerformanceHUDCommands.lua`（6） | 应为 `PerformanceHUD` | **因拼写 `PerfanceHUDCommands.lua` 未加载**（ModsManager.cs:127） |
| `UI/DialogBoxes/TestDB.lua`（28） | `ModDialogBox` | 示例对话框 Lua（`DIALOGRESULT_YES/NO/CANCEL/OKAY`、`Filter_YesClicked`、`Prompt_Closed`） |
| `CSharp/FurnitureFunctions.cs`（4 方法） | `Furniture` | `GetWorkshopPercentageProgress`、`PowerCellPress_StatusInfo`、`WaterGenerator_StatusInfo` |
| `CSharp/OverlayFunctions.cs`（3 方法） | `Overlay` | `PowerGridAt`、`FluidGridAt`（返回 gridId+1 着色；`int?` 返回类型→MoonSharp `DynValue` 转换） |
| `CSharp/CommandFunctions.cs`（36 方法） | `DevConsole` | DevConsole 全部 C# 命令（含 `Run_LUA`、房间气体作弊、温度查询等） |
| `CSharp/SettingsMenuFunctions.cs`（22 方法） | `SettingsMenu` | 设置菜单函数（未全文精读） |
| `CSharp/PerformanceHUDFunctions.cs`（5 方法） | `PerformanceHUD` | 性能 HUD 数据（未全文精读） |

### 5.9 脚本系统的待核验与设计注意

- **大小写一致性 [待核验]**：C# 侧属性名为 PascalCase（`World.InventoryManager`、`World.ShipManager`、`RoomBehavior.Room`），而 Lua 脚本里写 `World.Current.inventoryManager`（`Furniture.lua:246,292,316,370,664`、`Quest.lua:9,20,22`）、`World.Current.shipManager`（`Furniture.lua:605,618,620,713-716`）、`roomBehavior.room`（`RoomBehavior.lua:22,64`）小写；`World.Current.ShipManager`（Pascal，`Furniture.lua:704,708`）与 `roomBehavior.ControlledFurniture`（Pascal）也出现。MoonSharp 对 userdata 成员查找默认是否大小写不敏感取决于版本/配置（一般 2.x 的 `Descriptor` 默认区分大小写，除非设置 `MoonSharpUserData` 的 `CaseInsensitive`）；若区分大小写，这些调用会取到 nil → 运行时报错被 `ScriptRuntimeException` 吞掉 → 搬运/造船/气闸逻辑静默失效[未运行验证→标推断]。自研时 API 命名必须**一个规范**，并给脚本层做静态校验（启动时扫描脚本引用的成员名）；
- **同名脚本实例隔离**：每个 Lua 文件一个 `Script`，全局常量（`ENTERABILITY_YES` 等）不跨文件——`RoomBehavior.lua`/`Need.lua` 没用到 `ENTERABILITY_*` 所以没事，但 Mod 作者若假设另一文件的全局可用就会错；
- **`ModsManager` 构造依赖场景**：`SceneController.Instance.IsAtIntroScene()` 拿 `SceneManager.GetActiveScene()`，若在场景切换瞬间调用（例如 `MainMenuController.Start` 前 `OnEnable` 里 new）可能取错场景；`MainMenuController.OnEnable` 先 `new PrototypeManager(); new FunctionsManager();`，`Start` 才 `new ModsManager()`——顺序正确；
- **`GameEvent` 邀约**：`GameEvent.lua:9-17` 用 `World.Current.GetTileAt(World.Current.Width / 2, ...)`——Lua 数字除法结果为浮点（`100/2=50.0`），MoonSharp 调 C# `GetTileAt(int,int,int)` 自动转换 double→int 需精确整值，50.0 可转；但若是偶数宽度 101/2=50.5 会怎样？（`Width=100` 默认，可自定义 101）MoonSharp 转换浮点 50.5 到 int 可能报错或截断[推断]。

---

## 6. 关键数据结构字段表与常量参数表

### 6.1 环境/能源/脚本相关字段总表（补充上篇表）

| 类 | 字段/属性 | 类型 | 语义 | 容器选型与理由/代价 | 锚点 |
|---|---|---|---|---|---|
| `World` | `tiles` | `Tile[,,]` | 3D 密集瓦片 | 多维数组，O(1) 索引；`GetTileAt` 带边界检查 | `World.cs:41,187-195` |
| `World` | `temperature` | `TemperatureDiffusion` | 温度系统（小写字段，public） | 动态另建 | `World.cs:28` |
| `World` | `PowerNetwork`/`FluidNetwork` | 网络管理器 | 电力/流体各一个 | 字段 `private set` | `World.cs:140,146` |
| `World` | `RoomManager` | `RoomManager` | 房间列表 | `private set` | `World.cs:152` |
| `World` | `jobQueue`/`tileGraph`/`roomGraph` | 引用 | 任务队列/寻路图（惰性） | `null` 表示失效 | `World.cs:31-38` |
| `RoomManager` | `rooms` | `List<Room>` | 所有房间（含 0 号室外） | `List`：O(1) 索引、`IndexOf` O(n)（`Room.ID`） | `RoomManager.cs:23-33` |
| `RoomManager` | `OutsideRoom` | `Room` | 室外单例 | 永不 Remove | `:93,147-150` |
| `Tile` | `Room` | `Room` | 所在房间（可 null） | 对象引用；不是 ID | `Tile.cs:70` |
| `Tile` | `Furniture`/`Inventory`/`Characters` | 引用/List | 实体挂载 | 单格单家具（多格家具重复写同一引用） | `Tile.cs:68-75` |
| `Tile` | `Utilities` | `Dictionary<string, Utility>` | 类型→管线 | 按 `Utility.Type` 键，同格可多类型 | `Tile.cs:81` |
| `Tile` | `ReservedAsWorkSpotBy`/`PendingBuildJobs` | `HashSet<...>` | 工作位/施工预留 | 手工增删，作者 FIXME | `Tile.cs:65,110-112` |
| `Furniture` | `RoomEnclosure` | `bool` | 是否封闭房间 | XML `<EnclosesRooms>` | `Furniture.cs:303,718-721` |
| `Furniture` | `MovementCost`/`PathfindingWeight`/`PathfindingModifier` | `float` | 移动/寻路成本 | `MovementCost=0` 不可走但 `IsExit` 需 >0 | `Furniture.cs:187-298,604-612` |
| `Furniture` | `components` | `HashSet<BuildableComponent>` | 组件（Gas/Power/Fluid/Workshop/Visuals） | `HashSet` 无序→`CanFunction` 调用顺序不确定 | `Furniture.cs:45,115-119,514` |
| `Furniture` | `EventActions` | `EventActions` | 脚本事件表 | 克隆时 List 浅拷贝 | `Furniture.cs:72,133-136`；`EventAction.cs:30-37` |
| `Furniture` | `Parameters` | `Parameter` | 参数树 | 字符串值 + 嵌套字典 | `Furniture.cs:75,370` |
| `Furniture` | `RequiresSlowUpdate`/`RequiresFastUpdate` | `bool` | 是否加入 TimeManager 慢/快更新 | 在拷贝构造时按原型计算 | `Furniture.cs:154-156`、`FurnitureManager.cs:77-85` |
| `Furniture` | `prevUpdatePowerOn` | `bool` | 上帧是否供电，用于只触发一次 `OnPowerOff` | 实例字段 | `Furniture.cs:60,535-548` |
| `Furniture` | `IsOperating` | `bool` | 综合 `CanFunction` 结果 | set 触发 `IsOperatingChanged` | `Furniture.cs:504-545` 附近 |
| `Utility` | `Grid` | `Grid` | 所在网络 | 由 `UpdateGrid` 维护 | `Utility.cs:209,598-661` |
| `Utility` | `gridUpdatedThisFrame` | `bool` | 每帧防重入标志（实例级） | `RunNextFrame` 复位 | `Utility.cs:27,600-606` |
| `PowerConnection` | `Provides`/`Requires` | `Info` | `{Rate,Capacity,CapacityThresholds,CanUseVariableEfficiency}` | XML 属性反序列化 | `PowerConnection.cs:119-129`、`BuildableComponent.cs:386-401` |
| `PowerConnection` | `ParamsDefinitions` | `PowerConnectionParameterDefinitions` | 参数名映射（6 个 `ParameterDefinition`） | 默认 + XML 覆盖 | `:43-45,394-428` |
| `PowerConnection` | `RunConditions` | `Conditions` | `List<ParameterCondition>`（5 种 ConditionType） | 参数条件 | `:127-129`、`BuildableComponent.cs:54-61,223-256` |
| `FluidConnection` | `SubType` | `string` | 流体类型（`<FluidType>water`） | 要求与 Grid 的 SubType 匹配 | `FluidConnection.cs:134-136` |
| `GasConnection` | `Provides`/`Requires` | `List<GasInfo>` | `{Gas,Rate,MinLimit,MaxLimit}` | `MaxLimit` 默认 1 | `GasConnection.cs:33-43,111-138` |
| `Workshop` | `PossibleProductions` | `List<ProductionChain>` | 生产链（输入/输出槽位、ProcessingTime） | 单链或多链 | `Workshop.cs:82-86` |
| `Grid` | `connections` | `HashSet<IPluggable>` | 网络成员 | HashSet 无序遍历→`FillStorage`/`EmptyStorage` 的先后取决于迭代顺序（蓄电顺序不稳定）[新] | `Grid.cs:19,170,290,321` |
| `Grid` | `UtilityType`/`SubType` | `string` | 网格类型/子类型 | `""` 通配 | `Grid.cs:55-57,63-83` |
| `Grid` | `IsOperating`/`Efficiency` | `bool`/`float` | 供电状态/可变效率 | 每 tick 覆盖 | `Grid.cs:32,53,241-263` |
| `PowerNetwork` | `powerGrids`/`secondsToTick`/`secondsPassed` | `HashSet<Grid>`/`float`/`float` | 网络集合与 1s 节拍 | `HashSet` 无序遍历→`FindId` 含义随迭代序 | `PowerNetwork.cs:17-19` |
| `Functions` | `FunctionsSets` | `List<IFunctions>` | 同名脚本的多个版本（先加载先命中） | `List` 顺序即优先级 | `Functions.cs:29,143-154` |
| `FunctionsManager` | `actions` | `static Dictionary<string, Functions>` | 13 个命名容器 | 静态字段、构造时整体重建 | `FunctionsManager.cs:13-32` |
| `LuaFunctions` | `script` | `MoonSharp.Interpreter.Script` | 每脚本独立 Lua 虚拟机 | `DoString` 加载 | `LuaFunctions.cs:16,25,64` |
| `CSharpFunctions` | `methods`/`evaluator` | `Dictionary<string, MethodInfo>`/`Evaluator` | 编译产物中的静态方法表 | 同名冲突抛异常 | `CSharpFunctions.cs:20-22,182-191` |
| `Parameter` | `value`/`contents` | `string`/`Dictionary<string, Parameter>` | 字符串化值+嵌套组 | 无类型 schema；索引器自动建键 | `Parameter.cs:19-25,78-95` |
| `EventActions` | `actionsList` | `Dictionary<string, List<string>>` | 事件→函数名列表 | 克隆浅拷贝 List | `EventAction.cs:24,30-37` |
| `ModsManager` | `mods` | `DirectoryInfo[]` | `Data/Mods/*` 子目录 | 未排序 | `ModsManager.cs:15,36-40` |
| `TimeManager` | `fastUpdatables`/`slowUpdatablesLists[]`/`accumulatedTime[]`/`timePos` | `List<IUpdatable>`/`10 桶`/`float[10]`/`int` | 快/慢更新调度 | 慢更 10 桶轮转（~10 帧/轮） | `TimeManager.cs:19,32-37,223-250` |

### 6.2 关键常量与参数总表

| 常量/参数 | 值 | 来源/锚点 | 作用/备注 |
|---|---:|---|---|
| `FramesInSlowUpdateCycle` | 10 | `TimeManager.cs:19` | 慢更新分 10 桶轮转，家具 `OnUpdate`/组件每 ~10 帧一次（累计 dt） |
| `GameTickPerSecond` / `GameTickDelay` | 5 / 0.2s | `TimeManager.cs:21,139-142` | `FixedFrequency` 触发间隔（`TotalDeltaTime >= 0.2` 游戏秒） |
| `RealTimeToWorldTimeFactor` | 90 | `TimeManager.cs:23` | `WorldTime = GameTime × 90`；1 世界日 = 1/?? 秒（`WorldTime` 另有 `SecondsPerDay` 常量，本文不展开） |
| `possibleTimeScales` | `{0.1,0.5,1,2,4,8}` | `TimeManager.cs:30` | 游戏倍速；`deltaTime = time * TimeScale`（`TimeManager.cs:177`） |
| `PowerNetwork.secondsToTick` / `FluidNetwork.secondsToTick` | 1.0s | `PowerNetwork.cs:18`、`FluidNetwork.cs:18` | 电网/液网每 1 秒结算一次（5 个定频 tick）；`secondsPassed=0` 归零 |
| 默认世界尺寸 | 100×100×5 | `WorldController.cs:236-238` | 新建世界宽/高/深；起始区域存档 18×15×1（`DefaultStartArea.sav`） |
| `WorldGenerator` asteroid | `AsteroidSize=10, AsteroidDensity=0.5, ResourceChance=0.15`，矿 weights 30/20/15/35 | `WorldGen/default.xml`、`WorldGenerator.cs:64-66,175-185` | 小行星生成（另有 `GeneratePoints` 循环变量 bug，见 BUG #4） |
| `WorldGenerator.GrowAsteroid` | `minSize=AsteroidSize-5=5`，`maxSize=15`，`Random.value < minSize/depth` | `WorldGenerator.cs:153-163` | 递归生长概率 `5/depth`，最大深度 15 |
| `PlaceAsteroidChunk.NeededNeighbors` | 3 | `WorldGenerator.cs:175` | 同小行星邻居数≥3 才落 `astro_wall` |
| 降温/升温气体注入温度 | 0.0 K | `GasConnection.cs:100`、`Furniture.lua:452` | **产气会冷却房间**（§2.1） |
| `oxygen_generator` GasConnection | O2 `rate=0.032, maxLimit=0.2`；N2 `rate=0.128, maxLimit=0.8`；`Efficiency fromParameter=pow_efficiency` | `Furniture.xml:265-272` | 总产 0.16/s；需电 1（可变效率） |
| `metal_smelter` GasConnection | `Requires O2 minLimit=0.1` | `Furniture.xml:613-615` | O2<0.1 停工 |
| `oxygen_compressor` Params | `max_gas_content=5, gas_content=0, give_threshold=0.005, take_threshold=0.01, flow_rate=0.1` | `Furniture.xml:834-841` | Lua `OnUpdate` 充放 O2；**无 PowerConnection**；出租 0.1/s |
| `air_pump` Params | `gas_throughput=1, source_pressure_limit=0, target_pressure_limit=1, flow_direction_up=1, active=true` | `Furniture.xml:914-920` | 气泵：源压力>0 且目标<1 时每秒搬 1；需电 1；`EnclosesRooms=true` |
| `vent` Params | `gas_throughput=0.5, openness=1, thermal_diffusivity=1` | `Furniture.xml:961-965` | 通风口每秒泄漏 0.5（默认）；`Updat`e 无能耗；`EnclosesRooms=true, MovementCost=0` |
| `door` Params | `openness=0, is_opening=0, thermal_diffusivity=0.2` | `Furniture.xml:94-98` | 泄漏 `dt*10*(openness+0.1)`；开合 `OnUpdate_Door` 用 `is_opening` 与 `openness±4*dt`（`Furniture.lua:21-39`） |
| `airlock_door` Params | `openness=0, is_opening=0, thermal_diffusivity=0.15, pressure_locked=0` | `Furniture.xml:159-164` | 泄漏 `dt*10*openness`；`IsEnterable_AirlockDoor` 容差 `tolerance=0.005`；压差比较四舍五入 3 位（`Furniture.lua:58,92`） |
| `steel_wall` | `MovementCost=0, thermal_diffusivity=0.1, EnclosesRooms` | `Furniture.xml:3-39` | 墙 |
| `astro_wall` | `MovementCost=0, EnclosesRooms, ore_type` | `Furniture.xml:1165-1190` | **未设 `thermal_diffusivity` → 0（绝热）** |
| `heater` | `base_heating=50, pressure_threshold=0.5`，Power `Requires rate=4` | `Furniture.xml:673-711` | `OnInstall/OnUninstall` 注册/注销热源；`GenerateHeatFromFurniture` |
| `rtg` | `base_heating=500, pressure_threshold=0.2`，Power `Provides rate=2` | `Furniture.xml:1123-1163` | 自发电 2；`OnUpdateTemperature` 死声明 |
| `fission_reactor` | Power `Provides rate=5 canUseVariableEffiency`，Workshop 链 "Power generation" `processingTime=60`，输入 `power_cell×1`，`RunConditions pow_out_needed IsTrue` | `Furniture.xml:320-407` | 需求响应发电；`AllRequirementsFulfilled` 看 `workshop_is_running` |
| `accumulator` | Power `Provides rate=10 capacity=50 capacityThresholds=5`，`Requires rate=5` | `Furniture.xml:1019-1066` | 储能 50；充电上限 5/s，放电上限 10/s |
| `water_tank` | Fluid `Provides rate=10 capacity=50 capacityThresholds=5`，`Requires rate=5` | `Furniture.xml:483-531` | 水箱（流体网络当前断开，见 §4.3） |
| `solar_panel` | Power `Provides rate=3`，`base_output=3, efficiency=1` | `Furniture.xml:850-889` | 3 电；`OutdoorOnly`；`OnUpdate` 注释停用 |
| `water_generator` | Workshop "Ice melting" `processingTime=60` 输入 `ice×1`，Fluid `Provides rate=5`，`RunConditions cur_processed_inv IsGreaterThanZero` | `Furniture.xml:409-481` | 产水 5/s（需加工） |
| `power_cell_press` | Workshop "Power Cell Pressing" `processingTime=5` 输入 `raw_uranium×3 + steel_plate×2` 输出 `power_cell×1`，Power `Requires rate=2` | `Furniture.xml:713-761` | 造电池 |
| `cloning_pod` | Power `Requires rate=1`；`OnUpdate CloningPod_UpdateAction`（Job 10 秒后 `CharacterManager.Create`） | `Furniture.xml:533-580`、`Furniture.lua:377-407` | 克隆人 |
| 气体交换权重 | 正对 `0.5×d`（实际累加 2 次 = `1.0×d`）；斜角 `0.25×d`（室外 0.01）；正对室外 `0.02×d` | `TemperatureDiffusion.cs:190-207` | 见 §3.1 下标 bug 分析 |
| 房间拆分气体比 | `newRoom.TileCount / (sizeOfOldRoom - 1)`（叠加 `1.0f` 预搬运 bug） | `RoomManager.cs:496-502,547-549` | 见 §2.3 |
| 门/气闸/通风口泄漏系数 | 10.0（门 `+0.1`）、10.0（气闸 `openness`）、`gas_throughput`（通风口 0.5） | `Furniture.lua:124-130,560-563` | 每秒每对房间最大搬气量 |
| O2 阈值（角色） | 0.15（压力） | `Need.lua:8`、`CharacterAnimation.cs:94` | 低于 0.15 缺氧/戴头盔；`Need.xml` 氧气 GrowthRate 0.3 |
| 气闸泵设置 | `PumpOut`: source_limit=targetPressure, target_limit=3, flow_direction_up=out_direction；`PumpIn`: source=0, target=targetPressure, direction=1-out_direction | `RoomBehavior.lua:33-61` | 泵冷却 `os.clock()-pump_off_time > 2` 秒；`pump_off_time` 存墙钟 |
| 气闸 RoomBehavior 需求 | 2× `Pressure Door`（typeTag）、1× `air_pump`、Size≥3 | `RoomBehavior.xml:4-8` | `DefaultIsValidRoom` |
| 气体初始浓度 | 标准空气 O2 0.2 / N2 0.8（每格量） | `CommandFunctions.cs:353-364`、`DefaultStartArea.sav` | `FillRoomWithAir`；起始区 7 个有气房间 |
| 命令作弊 `SetRoomGas` | `SetGas(gas, pressure * room.TileCount)` | `CommandFunctions.cs:334-351` | pressure 是"每格量"，乘格数得总量 |
| 默认层数/存档 | 起始区 `Depth=1`；`RoomID:-1` 表示 null | `DefaultStartArea.sav:5-31,38` | 读档后 `Room==null`（§1.1） |
| Overlay 刷新间隔 | `updateInterval = 5f` 秒 | `OverlayMap.cs:33,373` | 每 5 秒把整图每个瓦片的 Lua 函数重算一遍并重烘纹理（`Bake`） |
| `powerValueAt` 魔法数 | `zero=128`, `multiplier=12,8`（Lua 逗号式→8） | `Overlay.lua:27-28` | 1 电 = 8 像素级（注释说 40）；BUG #27 |
| 温度转华氏/摄氏 | `K-273.15` / `K*1.8-459.67` | `TemperatureDiffusion.cs:82-90` | UI 显示用 |
| 温度 overlay 缩放 | `clamp(T/3, 0, 254)` | `Overlay.lua:56` | 0..254 色阶 |
| 门窗开合速度 | `openness += dt*4`（全开 0.25s 游戏时间） | `Furniture.lua:22-28` | `OnUpdate_Door` 每帧 `OnFastUpdate` |
| 角色 O2 需求公式 | `Amount += (0.3 - 0.3*(P*5)) * dt`（P<0.15）/ `Amount -= GrowthRate(0.3)*dt` | `Need.lua:7-13`、`Need.xml:5` | `Amount` 0→100，>50/>75/>90/>100 分级（`Need.cs:110-140`） |
| `NeedState` 阈值 | `needPercent > 50 && < 100`、`==100 && CompleteOnFail` | `NeedState.cs:30,40` | 已知死代码 bug（BUG #5） |
| Lua 气闸容差 | `tolerance = 0.005` | `Furniture.lua:58` | 压差 ≤0.005 视为平衡 |
| 门/气闸/通风口 `EnclosesRooms` | true | `Furniture.xml:10,53,117,895,943,1174` | 全部阻断房间泛洪 |

---

## 7. 可迁移到自研 WorldBox-like 的房间 / 气体 / 温度 / 公用设施 / 脚本设计

> 下面的建议均从本项目源码的正反两面提炼：每条给出「本项目做法 + 问题 → 自研怎么改 → 数据结构/接口/伪代码 → 代价」。

### 7.1 房间与气密性

**本项目可借鉴**：`Tile.Room` 引用 + `EnclosesRooms` 布尔 + BFS 泛洪 + `HasClearLineToBottom` 的"漏到太空"判定，这是极轻量的区域划分法（`RoomManager.cs:456-556`、`Tile.cs:473-488`、Furniture.cs:718-721），适合作为"建筑内部空间"的底座。

**必须改的**：
1. **稳定 RoomId**：用 `int`/UUID 取代 `List<Room>` 下标；`Tile.roomId`（或紧凑数组 `int[] roomIdByTile`）；`Room` 存 `tiles` 集合、`tileCount` 缓存（避免 `TileCount` 每次 `List.Count` 被频繁读取——本项目 `TileCount` 是字段属性还好，但 `Room.ID` 是 O(n) `IndexOf`，`Room.ID` 在存档与调试中被反复调用，非常浪费）；
2. **室外 = 显式枚举/哨兵，不用 null 混用**：读档后 `RoomID=-1` → `Room==null` 与新建世界 `Room == OutsideRoom` 两种语义在本项目造成大量 `IsOutsideRoom()`/`Room==null` 分叉（§1.1）；自研用 `RoomId.Outside = 0` 并在读档时把 `-1` 规范化为 `Outside` 对象/ID；
3. **单一真源事件**：`RoomManager` 的 `Added/Removed/Split/Joined` 事件在本项目定义了却几乎无人订阅（只 `roomGraph=null`）。自研让 `TemperatureMatrix`、`RoomGraph`、GasView、AI 区域索引、存档版本号全部订阅 `RoomChanged(roomId, changeType)`；任何"房间拓扑变化→派生数据失效"走事件而不是"封闭家具增删"这种间接代理（本项目 `TemperatureDiffusion` 只监听 `FurnitureManager.Created/Removed`，导致地板类型变化引起的房间合并/拆分不会触发温度矩阵重算）；
4. **性能：局部泛洪**：本项目 `RecomputeDiffusion` 全图 O(W·H·D)、放/拆一个 `RoomEnclosure` 就全图重算（`TemperatureDiffusion.cs:145-179`），`ActualFloodFill` 遇到室外连通时仍遍历完整个连通域（§1.4）。自研做法：
   - 房间 BFS 只在 `dirtyTiles`/变更点触发，且**第一次触底立即停止扩展**并把已访问集合整体并入 outside（可配合"outside 预标定"：世界初始化时一次 BFS 把与地图边界相通的非封闭 Empty 格标成 outside；之后拆墙/拆地板只从变更点局部传播，若触到 outside 标记则整片退为 outside）；
   - 房间拓扑/温度矩阵用**按房间粒度的脏集合**：`dirtyRooms: HashSet<RoomId>`，每次只重建脏房间与相邻房间的边（O(受影响房间)），而不是全图；
   - 2D 时横截面 `Tile` 数量级小（如 100×100=1 万），`int` 稠密 `roomId[][]` 比对象引用数组缓存更友好；若 3D，用 `int index = x + W*(y + H*z)` 一维数组平坦化；
5. **气密性规则参数化**：本项目 `HasClearLineToBottom` 硬编码"Empty 且向下直通世界底 = 真空"；自研若做"室内/室外"与"水密/气密"多套封闭脏位，用每格 `flags` 位域（`Solid`/`OpaqueGas`/`OpaqueLiquid`/`Walkable`）+ 每类封闭件声明阻断哪些 flag，而不是布尔 `RoomEnclosure` 一刀切；
6. **拆/合房间的气体守恒**：见 7.2——拆分必须先快照再按面积/格数比例分配。

### 7.2 气体与内能守恒

**本项目可借鉴**：
- **"总量 + 内能"而非直接存温度**（`AtmosphereComponent`）——混合、抽气、注气都按质量×当前温度搬运内能，数学简单且自动加权（ESSENCE 已赞）；保留这一点；
- 房间级气体而非每瓦片气体——极大降低存储与模拟成本；若需要局部热点，用瓦片级稀疏覆盖（如"本房间内某格有泄漏源/热点"）作为插件；
- 用 `Dictionary<string,float>` 稀疏存气体种类——天然支持 mod 新增气体（如 CO2、氦气），不写死数组。

**必须改的（本项目实证 bug 直接带来的设计要求）**：
1. **原子搬运必须先快照组分比例**：
   ```
   MoveGas(dst, amount):
       amount = clamp(amount, 0, src.total)
       if amount == 0: return
       let fractions = src.gas.map(g -> g.amount / src.total)     // 快照
       let thermal  = src.energy * (amount / src.total)            // 或 amount * src.temperature
       src.energy -= thermal; dst.energy += thermal
       for each (name, frac) in fractions:
           move = amount * frac
           src.gas[name] -= move (清零则删键)
           dst.gas[name] += move
       src.total -= amount; dst.total += amount
   ```
   本项目在循环内动态 `GetGasFraction` 导致多组分比例漂移，甚至 `amount==total` 时**凭空造气**（§2.1 例：O2=1,N2=1 搬 2 → 目的得 O2=1,N2=2=3）——自研必须用快照；
2. **删气也要快照**：`DestroyGas(amount)` 同样要先快照比例，内能按实际移除的质量比例扣减；
3. **能量、气体同源**：温度 `T = energy / total`，`total==0` 时温度定义为 `0` 或"无效"，`SetGas/SetTemperature` 明确语义；注入气体必须带温度（不能像本项目所有产气都传 0K，把房间"制冷"到趋近 0K）；建议 `CreateGas(name, amount, temperature = room.Temperature)` 默认取房间当前温度，或设备指定"注入温度"（例如氧气机注 293K）；
4. **压力/单位明确**：本项目 `GetGasPressure = total / tileCount`（每格气体量，近似 atm）；自研若做 2D 1 格=1 单元，可直接用"每格量"作为压力；若格尺寸不同/多层，需固定"每格体积"系数，并把"总气体量"与"压力"的换算集中在一个函数中，**禁止在 Lua/多处脚本里直接乘除 TileCount**（本项目 `OxygenCompressor` 在 Lua 里做 `/ room.TileCount`，而 `GasConnection` C# 里不除，各设备单位不一致，§2.4）；
5. **连通/扩散模型**：本项目只有"房间级均压（门/通风口/气泵）"和"拆房整块搬"两种气体运动，没有逐格扩散；对 WorldBox-like 这已够用（用事件驱动、房间内均匀混合），但需补上"向室外/真空泄漏"：本项目 `EqualizeRooms` 对 `OutsideRoom` 因 `TileCount==0` 永搬 0（§2.3），等于没有"漏到太空"；自研应把室外当作**无限容量、0 压汇**：`gasMoved = min(maxFlow, (p_in - 0) * tiles_in * leakRatio)` 或 `MoveGas` 到 `outsideSink` 并直接销毁（外太空吸收），并让"拆墙/破窗通向真空"走同一 sink 通道（本项目直接扔 `newRoom.Atmosphere` 对象，物理上相当于销毁，可接受但应有明确日志/事件）；
6. **存档**：房间气体 + **内能（或温度）** 都要存；本项目 `Room.ToJson` 只存气体量，读档 `ThermalEnergy=0` → 全图 0K（§2.1/§2.2）；自研存档结构 `{ gases: {O2:2.6,N2:10.4}, energy: 3900.0 }`，并带版本号；
7. **浮点容差**：本项目 `IsZero/AreEqual` 用 `double.Epsilon`（`MathUtilities.cs:20-62`），在 float 精度下几乎等于精确 `==`；自研比较压力/气体量用 `1e-5` 量级 epsilon，避免浮点残渣导致"看起来是 0 却不是 0"（如 `EqualizeRooms` 的 `gasMoved` 极小正值反复搬运）。

### 7.3 温度系统

**可借鉴**：
- 房间级温度而非逐格温度（同样挂在 Room 上，共享气体总量/内能）；
- 热传导 `k · ΔT · sqrt(P1)·sqrt(P2) · dt` 与真空不导热的语义，适合太空/高空气压主题；
- `thermal_diffusivity` 作为家具的原型参数（墙低、门中、通风口高），把"材料导热"放进数据而不是代码。

**必须改的**：
1. **对称且几何正确的邻接矩阵**：本项目 `left/right` 斜角下标错位、正对系数重复累加、斜角单向（§3.1）；自研实现：
   - 对每个 `RoomEnclosure` 家具所在格 `(x,y)`（2D），明确其四邻 N/E/S/W 所在房间与四角 NE/SE/SW/NW 所在房间；
   - **直连** `(N,S)` 与 `(E,W)` 传热系数 = `k_direct = diffusivity`（一次，不重复）；**斜角** `(N,NE),(N,NW),(E,NE),(E,SE),(S,SE),(S,SW),(W,NW),(W,SW)` 系数 = `k_diag = 0.25*diffusivity`（或按物理模型调），**每一对写双向**：`diffusion[a][b] += w; diffusion[b][a] += w`（或遍历无序对取 `(a<b)`）；
   - 外侧（通向室外/未封闭）边权乘以 `0.01/0.02` 之类衰减——但若室外无气体（P=0），`sqrt(P1P2)=0` 已天然阻断，需明确"太空中热量只靠辐射"是否单独建模；
   - 用单元测试验证 2×2 房间对的系数矩阵（本项目 `AtmosphereComponentTest` 只测气体、`TemperatureDiffusion` 完全无测试，这是缺陷长期潜伏的原因）；
2. **能量守恒**：`energyTransfer = min(k*ΔT*sqrt(P1P2)*dt, highRoom.energy)`，高温房实际扣 `actual`，低温房只加 `actual`（本项目 `ChangeEnergy` clamp 到 0 但另一边仍加全额 → 总内能增加，§3.2）；`ChangeEnergy` 返回实际变更量；
3. **热源与设备状态耦合**：`GenerateHeatFromFurniture` 要检查 `furniture.IsOperating`（供电/燃料/是否被拆），并把 `sinksAndSources` 的注册改为**由组件生命周期管理**（`PowerConnection`/`HeatSourceComponent` 的 `Initialize`/`OnRemoved` 内增删），不要把注册放在 Lua `OnInstall`/`OnUninstall` 里（本项目 `ResizeWorld` 清空 `sinksAndSources` 导致 6 个 rtg 失热，§3.3；Lua 缺失时热源全失效）；同时 `Resize` 不要重建已有热源列表；
4. **温度持久化**：`Room.ToJson` 加 `energy`（或 `temperature` + `energy` 二选一，以 energy 为准）；`FromJson` 直接恢复 `ThermalEnergy`（不要用 `SetGas` 在 `TotalGas=0` 时乘 0）；
5. **脏集合增量重算**：不用全图 O(WHD) 扫墙；维护每房间的邻接边表，只在 `RoomEnclosure` 增删、房间增删、瓦片类型变更（影响房间）时重算受影响房间的边；
6. **热源参数**：`pressure_threshold` 防止除零（本项目若为 0 则 NaN）；去掉内层日志（本项目每 tick 每热源 `Log`，`TemperatureDiffusion.cs:268`）；`base_heating` 单位写成"内能每秒"；
7. **真空=0 温问题**：本项目初始/读档房间 `ThermalEnergy=0` → `T=0K`；自研新建世界/新房间应初始化室温（如 293K × 总气体量），新造房间拆出的房间按比例继承内能（与气体分拆一致）。

### 7.4 公用设施网络（电力/流体）

**可借鉴**：
- `IPluggable` 把"生产/消费/储能/可变效率/按需启停"抽象为统一接口，`Grid` 每秒一次做供需平衡（`Grid.cs:162-264`）；这是很干净的"产能—需求—储能"三要素模型，适合复制到 2D 世界（电线/管道、区域电网、市场供需都可用）；
- 管线是放在 `Tile.Utilities` 的独立实体（不是家具），与地板/家具解耦；放置时递归合并相邻同类型 `Grid`（`Utility.UpdateGrid`）；
- 设备通过组件（`PowerConnection`/`FluidConnection`/`GasConnection`）声明需求和产出，XML 配置参数与 `RunConditions` 条件（`cur_processed_inv > 0`、`pow_out_needed == true`），数据驱动。

**必须改的**：
1. **显式分网**：本项目 `Utility.UpdateGrid`/`PlaceInstance` 写死 `World.Current.PowerNetwork`，导致 fluid 管线没进 `FluidNetwork`（§4.3）→ 自研用 `Dictionary<UtilityKind, UtilityNetwork>`，`Utility` 按 `typeTag` 找到自己的 `UtilityNetwork`；`Grid` 类型/子类型匹配做严格校验；
2. **网格生命周期**：`RemoveGrid` 只在网格为空时调用、拆线用"邻接传播 + 并查集/迭代 BFS"（不要把递归 DFS 用于长管线，本项目 `Utility.UpdateGrid` 递归有栈溢出/帧标记失效风险）；`Unplug` 后若网格空则从集合移除；`FindId` 维护稳定编号或字典缓存（不要 `ToList().IndexOf`）；
3. **修复 `CanFunction` 的"联线即运行"**：`canFunction |= isConnected` 让消费者只要有发电机就连通即运行（§4.3）；自研分离 `HasPower`（电网 `IsOperating`）与 `IsConnected`（连线状态），后者只用于图标/提示；
4. **效率/缺电策略清晰**：
   - 可变效率消费者（`InputCanVary`）在缺口时按 `Efficiency = (供给 - 稳定需求) / 可变需求` 降效运行；
   - 稳定消费者要么全供要么停（本项目 `IsOperating` 仅在 `Efficiency==1 && currentLevel>=0` 为真，导致任何缺口时稳定消费者全停，即便有部分电；这可以是设计选择，但要写进文档并用 UI 提示）；
   - 储能充放电按"稳定生产 − 稳定消费 − 可变消费"顺序；本项目 `Grid.Tick` 有 `producersVarying` 未累加、`curLevelWithVaryingOutput` 未使用、`producersStable` 名字误导、`IsOperating` 早退不重置 `Efficiency` 等小 bug（§4.3），重写时保持 `tick` 函数纯函数化、加单元测试覆盖按需生产/可变消费/储能组合（本项目测试只覆盖基础供需与储能）；
5. **流体子类型**：`SubType`（水/油/气）应作为独立维度（`Dictionary<FluidKind, Network>`），不要把 `UtilityType` 与 `SubType` 混在一个 `Grid` 里；`FluidConnection` 的 TODO（`OutputCanVary`、`InputCanVary`、`AllRequirementsFulfilled`）补全；
6. **时间步**：`secondsToTick` 累加用 `secondsPassed -= secondsToTick` 而不是归零（本项目丢余数）；电网 tick 与温度/气体 tick 的相位解耦；大规模世界用事件驱动的"脏网络集合"只 Tick 有变化的电网（本项目每 1s 遍历全部 grid，Grid 内每连接遍历多次——`Tick` 内 `connections` 被遍历 4 次，`Fill/EmptyStorage` 又各遍历一次；对几百设备尚可，上万就紧）；
7. **组件初始化顺序**：`Furniture.PlaceInstance` 的 `components.Initialize(furnObj)` 是 `HashSet` 遍历，顺序不定（`Furniture.cs:450-453`）；组件间有依赖（`fission_reactor` 的 Workshop 与 PowerConnection 通过 `pow_out_needed`/`workshop_is_running` 参数互相依赖）时，顺序不影响最终稳态但会影响同帧首 tick 的 CanFunction 结果——自研用显式顺序（固定组件列表）或延迟一帧生效。

### 7.5 Lua / 双脚本 / Mod

**可借鉴**：
- **XML 原型 + Lua/C# 钩子**四件套（主报告已提炼）：`<Action event="..." functionName="..."/>` 让数据文件声明事件绑定，`EventActions` 按目标类型名分发到 `FunctionsManager` 对应容器；脚本函数首参固定为宿主对象（`furniture, deltaTime`），C# 侧只传宿主对象（`MoonSharpUserData` 自动代理）；
- **同一函数名可由 Lua 或 C# 实现**：`Functions.FunctionsSets` 先 Lua 后 C#（按加载顺序），便于渐进把热点函数从 Lua 迁到 C#；
- **Mod 目录**：`StreamingAssets/Data/Mods/<任意目录>`，文件平铺追加，原型可覆盖、脚本可新增函数、图片/音频按子目录合并——简单直接，无需清单；
- **DevConsole 命令表** XML 驱动（`ConsoleCommands.xml` 的 `Title/FunctionName/Parameters/Tags`），`InvokeCommand` 用反射解析类型——开发期调试很高效。

**必须改的**：
1. **统一的优先级/覆盖语义**：本项目 Lua 同名函数"先加载先命中"（基准屏蔽 mod）而 XML 原型"后加载覆盖"，C# 重复加载 `methods.Add` 抛异常；自研应定义 **Mod 覆盖规则**（建议：后加载的 mod 覆盖同名函数/原型，并在加载日志中打出"由 X 替换 Y"），或者显式 `priority`/`load_order` 清单；
2. **可重载（真热重载）**：本项目无文件监听/热重载（§5.6），自研若坚持脚本，应提供 `reload_script(module)` 命令：重建 Lua `Script`、清旧 `FunctionsSets` 对应项、重建事件绑定与房间脚本参数；C# 热编译应仅限开发模式（`#if UNITY_EDITOR`/`DEV_CONSOLE`），用 `AssemblyLoadContext` 卸载旧程序集或独立进程；
3. **沙箱与权限**：本项目 Lua 注册了 `World`、`WorldController`、`DevConsole`、`Settings` 等全局类型，`[MoonSharpUserData]` 全量注册；`CommandFunctions.Run_LUA` 可执行任意字符串；C# 热编译直接 `using System.IO/Reflection` 无限制。自研分级：信任的内置脚本 vs 不可信 mod；至少禁用 `io/os.execute/loadstring` 等 MoonSharp 标准库危险函数、给 userdata 白名单、限制脚本写全局；发行版关闭热编译与控制台；
4. **脚本错误隔离与诊断**：本项目 Lua `LoadScript` 只捕 `SyntaxErrorException`（顶层运行时异常会中断加载流程，§5.2），运行期只捕 `ScriptRuntimeException` 返回 null，C# `Invoke` 异常不捕（§5.3）；自研统一在脚本边界 try/catch 并按 mod/文件汇总错误日志，错误不能阻断基准游戏；
5. **数据模型**：`Parameter` 的字符串存储 + `ToJson`/`FromJson` bug 是反面教材；自研用强类型/带类型标签的 JSON（`{"type":"float","value":0.5}` 或直接 JSON number），禁止索引器自动建键（读缺失返回默认并打警告；写要显式 `Set`）；
6. **命名规范与静态检查**：本项目 C# `PascalCase` 与 Lua 混用小写（`inventoryManager`/`shipManager`/`room`），大小写兼容性依赖 MoonSharp 行为（§5.9）；自研文档化 API 命名，并在加载后做"脚本引用的成员存在性"校验；
7. **性能**：每个 Lua 脚本文件一个 `Script` 实例并 `UserData.RegisterAssembly()` 重复扫描（§5.2）；自研共享一个 Lua state + 模块表（按文件名 `require` 隔离），避免加载 N 个虚拟机；高频路径（每帧/每格 Overlay）尽量走 C#，Lua 仅事件钩子；
8. **覆盖测试**：为本项目这套系统的单元测试缺口（`TemperatureDiffusion` 无测试、流体网络无测试、`Utility.UpdateGrid` 无测试、`LuaFunctions.HasFunction` 无测试）在自研中补：房间拆分分气守恒、多组分气体搬运守恒、温度矩阵对称/守恒、电网可变效率、Mod 覆盖顺序、脚本重载——每条都能直接命中本文列出的 bug。

### 7.6 与本项目的"取舍对照"（该做什么 / 不该照抄什么）

| 主题 | 该做什么（借鉴） | 不该照抄（本项目实证） | 代价/边界 |
|---|---|---|---|
| 房间 | `Tile.roomId` + 封闭件 flag + 局部 BFS + 单一变更事件 | List 下标 Room.ID；Room==null 与 Outside 混用；Split/Joined 事件无人订阅；全图重算 | 局部泛洪 + 事件维护需要 scope 管理（房间级缓存失效）；复杂度中 |
| 拆分合并气体的守恒 | 先快照总量，再按格数比例分配 + 明确"通向真空时销毁"事件 | `ActualFloodFill` 首遇旧房 `MovePercentageOfAtmosphere(1.0)` 搬空 + 之后 `ratio` 为 0（多块拆分除首块全 0） | 快照对象每次拆分多一次分配；可复用缓冲 |
| 气体组分搬运 | 快照比例数组后逐项搬运；`MoveGasTo` 允许 `amount==total` 不造气 | 循环内动态 `GetGasFraction`（多组分漂移/造气）；`DestroyGas` 实时分母 | 一次小数组分配/循环；可 inline 优化 |
| 温度扩散 | 对称、几何正确的边 + 能量钳制双侧 + 脏房间增量 | 对角下标错位、正对累加 2 次、斜角单向阀、`ChangeEnergy` 单侧 clamp、全图重算、resize 清空热源 | 增量维护要处理房间拆分/合并的边重建，复杂度中 |
| 热源 | 组件生命周期注册 + 运行状态门控 | Lua OnInstall 注册、Resize 清空 sinksAndSources、断电仍加热、内层日志 | 组件化更清晰但需组件基类支持 |
| 电网 | `IPluggable` 三要素 + 显式分网 + 去 `canFunction|=isConnected` | `producersVarying` 死变量、早退不重置 Efficiency、混合电网部分效率时稳定负载全停、流体管线不入 FluidNetwork、`FluidNetwork.IsPluggedIn` First() 抛异常 | 重写 Grid.Tick 需保留储能测试语义；复杂度中 |
| 脚本 | 事件名→函数名 XML 绑定；宿主对象首参；Lua+C# 双后端 | 同名 Lua 不可覆盖、`Functions.LoadScript` 恒 false、每脚本一个 Script 实例、无沙箱、C# `methods.Add` 冲突抛异常 | 统一覆盖语义会改变 mod 行为，需文档化 |
| 存档 | 气体量+内能+房间 ID 稳定、参数强类型 schema | `Parameter.ToJson` 首键即 return、`FromJson` 子键数启发、无温度字段 | 迁移旧存档要写转换器 |

---

## 8. 避坑清单（实证化：本项目代码/数据中的真实坑，按严重度）

> 标注「新」= 主报告/`BUG_CATALOG.md` 未收录（本文复核新增）；「复核」= 主报告已列、本文补充推导或修正。所有行号均为仓库真实锚点；未运行验证的结论标注 [推断]。

### 8.1 高严重度（数据/守恒/崩溃/功能失效）

| # | 位置 | 类型 | 现象与触发条件 | 证据 | 建议 |
|---:|---|---|---|---|---|
| G1 | `Assets/Scripts/Models/Area/RoomManager.cs:496-502` + `:541-550` | 气体守恒/分配 | **新**·拆分房间时 `ActualFloodFill` 第 5 步把旧房气氛 100% 搬给第一个新房间（`MovePercentageOfAtmosphere(...,1.0f)`），随后第 7 步的 `ratio = newRoom.TileCount/(sizeOfOldRoom-1)` 从已空旧房再搬为 0；拆成 ≥2 个房间时除首块外全部 0 气体；单块拆分则=全搬（碰巧对） | `MovePercentageOfAtmosphere(currentTile.Room.Atmosphere, newRoom.Atmosphere, 1.0f);` 与 `ratio` 两处叠加 | 拆分前快照 `oldAtmosphere` 总量与组分，按每块 `TileCount/(oldCount-1)` 分配；删掉第 5 步的 1.0 搬运（合并路径才需要） |
| G2 | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:150-194` | 守恒/造气 | **新**·`MoveGasTo` 在 `foreach (GetGasNames())` 内实时调 `GetGasFraction`（分母 `TotalGas` 随每次 `ChangeGas` 减少）：多组分（O2/N2）时第二、三种气体搬运量偏大；**当 `amount == TotalGas`（如 `MovePercentageOfAtmosphere(...,1.0f)`）时第二组分 `partialAmount` 超过源现有量，源只扣真实余量、目的加全额 → 总气量凭空增加**（O2=1,N2=1 搬 2 → 目的得 3）；`DestroyGas(amount)` 同理且多扣内能 | `foreach (var gasName in GetGasNames()) { float partialAmount = amount * GetGasFraction(gasName); ... }` | 先快照 `Dictionary<string,float> fractions` 再循环；补多组分单测 |
| G3 | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:109-124` | 守恒/温度 | **新**·`DestroyGas(amount)` 循环中实时分母 + `ThermalEnergy -= amount * GetTemperature()`（循环后按已缩小总量算的温度）→ 多组分销毁量不足、内能多扣（O2=1,N2=1 销毁 1：实销毁 1.167、内能按 1.0 扣、剩余 0.833 质量 + TEMP 升高 20%） | 同上 | 先快照 fractions 与 `temperature`；按实际移除质量扣内能 |
| G4 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:161-166` + `:190-226` | 温度扩散错误 | **复核**·`GetNeighbours(true,false,true)` 槽位 `[4..7]=NE,SE,SW,NW`；4 条 `AddDiffusionFromSource(wall, tile.North(), neighbours[5], tile.South(), neighbours[6])` 等把 `left/right` 配成"对侧斜角"而非同侧斜角；且 N-S 与 E-W 的 0.5 权重在 4 条中各出现两次（`source=N,middle=S` 与 `source=S,middle=N` 各加一次）= 实际 `1.0×diffusivity`（参数注释预期 0.5×）；斜角对（如 S↔NE）只添加单方向 → 温度反转后不回流（热单向阀） | `AddDiffusionFromSource(tile.Furniture, tile.North(), neighbours[5], tile.South(), neighbours[6])` 等 4 行与 `Tile.cs:375-381` 槽位定义 | 按 `(N,E,S,W,NE,SE,SW,NW)` 明确配对、双向写系数、直连只加一次；加矩阵对称/单测 |
| G5 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:244-250` + `AtmosphereComponent.cs:226-229` | 能量守恒 | **新**·传热 `r1.Atmosphere.ChangeEnergy(-energyTransfer); r2.Atmosphere.ChangeEnergy(energyTransfer);`：`ChangeEnergy` 内部 `Mathf.Max(-ThermalEnergy, amount)` 把 r1 的扣减钳到 0，但 r2 仍加全额 → 总内能增加（能量凭空产生），尤其在高温房气体少（`ThermalEnergy` 小）或 `k·ΔT` 大时 | 两侧 `ChangeEnergy` 不对称处理 | `actual = min(energyTransfer, r1.ThermalEnergy)`，双侧同用 `actual`；或 `ChangeEnergy` 返回实际变化量 |
| G6 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:125-129` + `World.cs:421` + `WorldGenerator.cs:54-55,286-289` | 功能失效/时序 | **新**·`WorldGenerator.Generate` 先 `ReadXML`→`ReadStartArea`（`world.ReadJson` 内 `FurnitureManager.FromJson` 触发各家具 `OnInstall` → `Heater_InstallAction`/`Rtg_InstallAction` 注册进 `temperature.sinksAndSources`），随后 `ResizeWorld` → `temperature.Resize()` → `sinksAndSources = new List<Furniture>()` 清空；`DefaultStartArea.sav` 有 6 个 `rtg` → 新开局 6 个 rtg 的热源注册被抹掉，不再产热（直到重装/重载？） | `Resize()` 两行；`Generate` 调用顺序；`grep '"Type": "rtg"'`=6 | `Resize()` 不要清空 `sinksAndSources`；热源注册放组件 `Initialize`（与 `Removed` 配对），不要依赖 Lua OnInstall |
| G7 | `Assets/Scripts/Models/Area/Room.cs:176-195` + `World.cs:308-329` | 存档温度丢失 | **新**·`Room.ToJson` 只写 `{气体名: 总量}`，不写 `ThermalEnergy`；`World.ToJson` 无温度字段；读档 `Room.FromJson` 用 `SetGas(k,v)`，在 `TotalGas==0` 时 `GetTemperature()==0`，`ThermalEnergy += delta*0 = 0` → 所有房间读档后 0 K（除被重新加热的）；`DefaultStartArea.sav` 也无温度字段 | `Room.ToJson` 只遍历 `Atmosphere.GetGasNames()` | 存档加 `ThermalEnergy`（或精确温度+质量）；`FromJson` 先设 gas 再设 energy/温度 |
| G8 | `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:95-101` | 设备逻辑/热力学 | **复核**·① 消耗路径 `Rate<0` 仍调 `CreateGas(gas, Rate*dt, 0.0f)` → `CreateGas` 对 `amount<0` 直接日志返回 → **消耗永不到账**（应 `DestroyGas`）；② 所有产气温度写死 `0.0f` → 注入 0K 气体，拉低房间平均温度（`T = (E+0)/(G+ΔG)`）；同坑 `OxygenCompressor_OnUpdate`（`Furniture.lua:452` `CreateGas(...,0.0)`）；③ `Efficiency` 只在 `CanFunction` 里读、`FixedFrequencyUpdate` 算出 `efficiency` 却**没有乘进 `CreateGas` 的量**（死变量，`GasConnection.cs:82-86,100`） | `room.Atmosphere.CreateGas(provGas.Gas, provGas.Rate * deltaTime, 0.0f);` | 负 Rate 调 `DestroyGas`；默认注入温度取房间当前温度/设备温度；产量乘 `efficiency` |
| G9 | `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:250-274` | 供电判定失效 | **新**·`CanFunction` 末行 `canFunction |= isConnected;`（`IsConnected = 电网有任意生产者`，非 `IsOperating`）→ 消费者只要有发电机连通就 `CanFunction=true`，绕过 `HasPower`/`GetEfficiency`；缺电/电池耗尽时 `heater`、`air_pump`、`metal_smelter` 等仍被判定可运行（`Furniture.IsOperating=true`、Lua `OnUpdate` 照常执行）；另 `FixedFrequencyUpdate` 的 `IsRunning = areAllParamReqsFulfilled` 会覆盖 `CanFunction` 刚写的 `IsRunning`（`pow_is_running` 与真实供电脱钩） | `canFunction |= isConnected;`、两处 `IsRunning = ...` | 生产者/储能才用 `isConnected`；消费者以 `HasPower`/`Efficiency` 为准；`IsRunning` 语义拆分"连接/运行/按需" |
| G10 | `Assets/Scripts/UtilityNetwork/FluidNetwork.cs:88,149-154` + `FluidConnection.cs:296-300` | 崩溃/功能失效 | **新**·`FluidNetwork.IsPluggedIn` 用 `fluidGrids.First(...)`（非 `FirstOrDefault`）→ 只要 fluidGrids 非空且该连接不在其中就抛 `InvalidOperationException`；`FluidConnection.FluidConnectionRemoved` 无条件调 `FluidNetwork.Unplug(this)` → 移除一个已脱离/未接入的流体设备可能崩；另 `Utility.UpdateGrid/PlaceInstance` 硬编码 `PowerNetwork` 注册/移除网格（`Utility.cs:264,413,609,638,646`），`FluidNetwork.RegisterGrid` 全库无调用 → 流体管线 Grid 从不进入 `fluidGrids`，`FluidConnection.OnReconnecting` 只调 `FluidNetwork.PlugIn(this)` 找不到管线网格就新建空 Grid（每个设备自己的网格，或同 SubType 全部并进第一个全局网格）→ **流体管线不连通、流网退化为全局同 SubType 共网** | `Grid fluidGrid = fluidGrids.First(...)`；`World.Current.PowerNetwork.RegisterGrid(...)` | `FirstOrDefault`；按 utility typeTag 路由到对应网络；`FluidNetwork.RegisterGrid` 接到 `Utility.UpdateGrid`；移除空 Grid |
| G11 | `Assets/Scripts/UtilityNetwork/Grid.cs:162-264` | 经济模型缺陷 | **新/复核**·① `producersVarying` 声明后从未累加（`Tick` 里恒 0，最终 `producers = producersStable + producersVarying` 死赋值）；② `currentLevel<0` 分支的 `curLevelWithVaryingOutput` 未用，只置 `OutputIsNeeded=true`，本 tick 供电未改善；③ 早退 `producersStable>0 && currentLevel.IsZero() → IsOperating=true; return;` 不重置 `Efficiency`（残留上次值）、不结算储能；④ `Efficiency` 计算中 `currentLevel<0 && consumersVarying>0` 时把 `currentLevel=0` 且 `IsOperating` 要求 `Efficiency==1f` → 任何缺口下无变效率消费者全停（即便可变消费者拿到部分效率）；⑤ `FillStorage`/`EmptyStorage` 顺序依赖 `HashSet` 遍历序（储能充放电先后不确定）；⑥ `secondsPassed = 0` 归零不扣 `secondsToTick`（丢余量） | `float producersVarying = 0f;` 后无赋值；`curLevelWithVaryingOutput` 未用；`IsOperating = currentLevel >= 0.0f && Efficiency == 1f;` | 重写 `Tick`：先分类稳定/可变产出与消费、按需开关迭代至收敛（或明确一帧延迟）；效率与 `IsOperating` 语义分开；储能排序稳定；累减 tick 时间 |
| G12 | `Assets/Scripts/Models/Area/RoomManager.cs:171-194` + `Utilities/AtmosphereUtils.cs:16-35` + `Room.cs:53-56` + `World.cs:484` | 气体泄漏失效 | **复核/新**·① `EqualiseGasByTile` 跳过 `t.Room == null`（注释称即 outside），但 `FillTilesArray` 把初始房间设为 `OutsideRoom` 对象（非 null）→ 语义不一致（读档 `RoomID:-1` 变 null 后才被跳过）；② 对 `OutsideRoom` 做 `EqualizeRooms`：`OutsideRoom.TileCount==0`（`ReturnTilesToOutsideRoom`/`FillTilesArray` 只改 `tile.Room` 不 `AssignTile`），`targetPressure = (g1+0)/(t1+0)=P1` → `gasNeeded=0` → **泄漏到太空恒搬 0**；若两邻房均为 `OutsideRoom` → 分母 `0+0` → `targetPressure=NaN` → `gasNeeded=NaN` → `Mathf.Min(max,NaN)` → `MoveGasTo(NaN)` 被 `IsNaN` 守卫拒绝（日志刷屏，不崩）；③ 门/通风口 `GetNeighbours()` 默认无垂直邻（无 diag）→ 多层建筑上下层不交换气体；④ `leakFactor` 名字掩盖了"maxGasToMove"语义 | `targetPressure = (room1.Atmosphere.GetGasAmount() + room2.Atmosphere.GetGasAmount()) / (room1.TileCount + room2.TileCount);` | 室外用显式"真空汇"（无限容量、0 压，压力按 `max(0.02,P)` 等小系数泄到 sink）；`OutsideRoom.TileCount` 用真实瓦片数或特殊分支；多层考虑垂直邻 |
| G13 | `Assets/Scripts/Models/Area/RoomManager.cs:506-538` | 性能/逻辑 | **复核**·`connectedToSpace=true` 后**没有 break**，继续把整个连通域 BFS 完（注释说"immediately end the flood fill ... otherwise would take ages"，实际没有）；大室外连通域拆一格墙会遍历整片 | `:509-517` 注释与代码 | 首次触底即 `break`/清空队列；或在 BFS 前先做"室外域标记"预判 |
| G14 | `Assets/Scripts/Models/Area/RoomManager.cs:292` + `Tile.cs:586` + `World.cs:350-353` | 空引用/语义不一致 | **新**·① 读档后 `RoomID:-1` 瓦片 `Room==null`（`RoomManager[-1]` 返回 null），而新建世界这些瓦片是 `OutsideRoom` 引用；`RoomManager.FromJson` 后不重新泛洪 → 读档后 `Tile.Room==null` 的格子上：`Tile.GetGasPressure(gas)` 取四邻最低压（边缘 `North()` 为 null 时 `North().Room` 空引用[推断]）、`Furniture.IsValidPosition` 的 `OutdoorOnly` 检查 `tile.Room == null` 通过不了（室外设备无法放在这些格？）、`Tiles.lua` 的 `tile.Room.IsOutsideRoom()` 在 Lua 抛 nil 错误、`TileType.CanBuildHere` 返回 null/false；② `RoomManager.cs:292` `sourceTile.Down() != null && sourceTile.Down().Room.IsOutsideRoom()`——`Down()` 非 null 但 `Room==null`（读档 -1 格/家具格）时空引用；③ `TemperatureDiffusion.GenerateHeatFromFurniture` `furniture.Tile.Room.IsOutsideRoom()` 对 `Room==null` 的格子空引用（如读档后玩家在 `-1` 的 `floor` 上放 heater） | `Room = World.Current.RoomManager[(int)tileToken["RoomID"]];`；`:292`；`TemperatureDiffusion.cs:257` | 读档把 -1 映射为 `OutsideRoom`；所有 `tile.Room` 访问先判空或用 `GetRoomOrOutside()` |
| G15 | `Assets/Scripts/Models/InputOutput/ModsManager.cs:56`、`Functions.cs:36-58`、`CSharpFunctions.cs:63-114,182-191` + `OverlayFunctions.cs:1,14,25` | 脚本系统 | **新/复核**·① `Functions.LoadScript` 的 `bool result` 恒 `false` 返回（未赋值）；② C# 加载跳过 `System.Core` 程序集但 `OverlayFunctions.cs` 使用 `using System.Linq; ...FirstOrDefault`（`OverlayFunctions.cs:1,14,25`）→ 可能编译失败，`power_network`/`fluid_network` Overlay 报缺函数[推断，需运行验证]；③ `CreateDelegates` 的 `methods.Add(method.Name, method)` 对重载/同名同文件方法抛 `ArgumentException` → 整个 C# 文件加载失败；④ 同名 Lua 函数基准先加载先命中 → mod 无法覆盖；同名原型后加载覆盖 → 三类资源覆盖语义不一致；⑤ 顶层 Lua 运行时异常（非语法错误）穿出 `LoadScript`、`ModsManager` 不捕获 → 中断后续加载[推断]；⑥ 无任何热重载/文件监听（`grep reload|watch|FileSystemWatcher` 皆无），只有 `Run_LUA` 一次性执行 | 见左 | 统一加载/覆盖策略；C# 编译只引用受控白名单并收集完整诊断；Lua 顶层异常 try/catch；提供 reload 命令 |
| G16 | `Assets/StreamingAssets/Data/SheduledEvents.xml` vs `ModsManager.cs:92`；`ModsManager.cs:127` | 资源加载缺失 | **新**·`LoadPrototypes("ScheduledEvents.xml", ...)` 但磁盘文件名为 `SheduledEvents.xml`（拼写少 c）→ `LoadTextFile` 的 `File.Exists` 静默跳过，无日志，ScheduledEvent 原型不加载；`PerfanceHUDCommands.lua` 拼错（磁盘 `PerformanceHUDCommands.lua`）→ 仅 LogError（BUG #16） | 文件名与调用对照 | 文件名用常量清单/资源清单校验；加载失败必须报错 |
| G17 | `Assets/StreamingAssets/Data/Furniture.xml:1131-1133` + `Furniture.cs:537-545` + `Furniture.lua:467-475` + `Furniture.xml:798-848` | 半成品/死路径 | **新**·`oxygen_compressor` 在 XML 中**没有 `PowerConnection` 组件**（`:798-848` 只有 Params 与 Actions），因此 `Furniture.IsOperating` 恒 true、`OnPowerOff` 永不触发（`OxygenCompressor_OnPowerOff` 死函数）；`heater` 因 G9 与温度系统不查 `IsOperating` → 断电也产热；`rtg` 的 `OnUpdateTemperature`（`Furniture.xml:1154`）无 Trigger 且 `Rtg_UpdateTemperature` Lua 函数不存在 | 见左 | 设备加电/功耗检查；温度源与设备运行状态绑定；清理死声明或接线 |
| G18 | `Assets/Scripts/Models/Functions/Parameter.cs:242-255,257-277` + `Furniture.cs:817-842` | 存档数据丢失 | **复核**·`ToJson` 在 `foreach` 第一次迭代即 `return contentsJson;`（多键参数组只存 1 个键）；`FromJson` 以 `Children().Count()>1` 判嵌套组（单子键组当标量）；读档后多键家具参数除首键外全部回退到原型默认值（如 door 的 `is_opening`/`thermal_diffusivity`、heater 的 `pressure_threshold`、rtg 的 `pressure_threshold`、`accumulator` 的 `pow_accumulator_index` 等）；`Parameter` 全部字符串化存储 + 索引器自动建键 | `return contentsJson;` 在循环体内；`if (valueToken.Children().Count() > 1)` | 循环结束后 return；用显式类型 schema；`ToJson/FromJson` 往返单测 |
| G19 | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-114` + `CommandFunctions.cs:25-34` + `LuaFunctions.cs:19-47` | 安全（开发工具） | **复核**·C# 热脚本在进程内编译并反射调用任意 `public static`，可访问 `World/WorldController/Settings/CharacterManager` 及 `System.IO/Reflection`；Lua 注册 `WorldController`、`DevConsole`、`Settings` 等全局；`Run_LUA` 可执行任意 Lua 字符串；仅适用于可信 mod/开发环境 | 见左；`ConsoleCommands.xml:14`（`Run_LUA` 标签 `LUA, Modding, Compile`） | 发行版禁用热编译/控制台；mod 权限分级；独立进程沙箱 |
| G20 | `Assets/Scripts/Models/Area/RoomManager.cs:545-549` | 除零 | **新**·`sizeOfOldRoom - 1` 当旧房只有 1 格（墙放在 1 格房间里）→ 除零，`ratio=Infinity`；`MovePercentageOfAtmosphere` 的越界检查只 `Log` 不 clamp，随后 `MoveGasTo(ratio*GetGasAmount())` 被 `Mathf.Min(TotalGas, amount)` 截为 TotalGas（即概率性清空旧房，但 `ratio` 为 `Infinity` 时日志刷屏；若旧房 0 格则 `0/ -1`=0）；虽不崩但逻辑错 | `float ratio = ... newRoom.TileCount / (sizeOfOldRoom - 1)` | 用 `max(1, sizeOfOldRoom - 1)` 或按实际可用瓦片数分配 |

### 8.2 中严重度（功能偏差/性能/维护）

| # | 位置 | 类型 | 现象/触发条件 | 证据 | 建议 |
|---:|---|---|---|---|---|
| M1 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:33-41,131-143,145-179` | 生命周期/性能 | 温度矩阵只在 `FurnitureManager.Created`（`RoomEnclosure` 家具）与 `Removed` 时置脏；`Tile.SetTileType`/房间拆分合并/房间行为（不产生家具事件）不会置脏 → 矩阵残留旧 `Room` 对象引用，之后 `UpdateTemperature` 对已移除房间仍遍历（旧房 `TotalGas` 已被搬空→T=0、`sqrt(0)=0` 多数无影响，但硬引用泄漏到下次重算）；`RecomputeDiffusion` 每次全图 O(W·H·D) 三重循环 + 每个 enclosure 一次 `GetNeighbours(true,false,true)`（分配 10 元数组）+ 末尾空双重 foreach 调试循环 | `World.Current.FurnitureManager.Created += OnFurnitureCreated;` `:172-178` 调试循环 | 订阅 `RoomManager` 事件 + 局部重算；删调试循环；缓存邻接表 |
| M2 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:28-41` | 性能 | 构造器先 `RecomputeDiffusion()`（`World.SetupWorld` 中 `FurnitureManager` 刚建为空、但全图 `W*H*D` 次 `GetTileAt` 仍照扫）→ 开局一次无意义全图扫描；`World.ResizeWorld`→`Resize()` 再扫一次 | `RecomputeDiffusion();` 在构造器首行 | 构造时只初始化空字典，不扫图 |
| M3 | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:255-271` | 日志/除零 | 每 tick 对每个热源 `UnityDebugger...Log("Atmosphere", "Generating heat: ...")`（热源多时日志刷屏/性能）；`pressure_threshold` 为 0 时除零 → NaN → `Mathf.Clamp01(NaN)` 得到 NaN → `ChangeEnergy(NaN)` 污染 `ThermalEnergy` | `:264,268` | 去掉或降级为 Verbose；参数校验 >0 |
| M4 | `Assets/Scripts/Models/Area/RoomManager.cs:213-262,312-354` | 重复逻辑/维护 | `floodFillingOnTileChange` 与普通拆分/合并分支大段复制粘贴（约 180 行），且放家具分支只泛洪四邻、改瓦片类型分支泛洪源格+`Down()`（不对称）；`oldRoom.TileCount > 0` 只日志；`Remove(oldRoom)` 与后续 `oldRoom` 访问靠"stale data"（作者 FIXME ×3） | `:222-224`、`:378-379` FIXME | 抽出统一 `SplitRoom/JoinRoom`；移除前快照 |
| M5 | `Assets/Scripts/Models/Area/Tile.cs:306-345` | 语义/空引用 | `Tile.GetGasPressure(gas)` 在 `Room==null` 时取四邻最低压——`North().Room` 在 `North()` 为 null（地图边缘）时 NRE；且"取最低压"用于 `Need.lua` 的 O2 判定（`CurrTile.GetGasPressure("O2")`）——墙格/读档 -1 格上的角色会读邻房最低 O2，可能被邻居拖累；此外 `GetNeighbours` 返回大小 10 固定数组并 LINQ `Where(...).ToArray()`（每次分配） | `Tile.cs:311-345,367-399` | `GetNeighbour` 判 null；气体压力查询统一走 `GetRoom()`；用池化/缓存数组 |
| M6 | `Assets/Scripts/Models/Area/RoomManager.cs:171-194` | 语义 | `EqualiseGasByTile` 对四邻去重收集房间，两两 `EqualizeRooms`；门格自身 `Room==null` 被跳过；`GetNeighbours()` 不含对角/垂直；`leakFactor` 名为系数实为最大量；无上下层泄漏 | `:174-193` | 见 G12；参数改名 `maxGasPerUpdate` |
| M7 | `Assets/Scripts/Models/Buildable/Furniture.cs:509-564` | 逻辑 | `FixedFrequencyUpdate` 对 `components`（HashSet，无序）逐个 `CanFunction`；`canFunction==false` 时 `OnPowerOff` 仅在 `prevUpdatePowerOn` 真时触发一次随后 `return`（组件 `FixedFrequencyUpdate` 不跑 → `GasConnection` 的 `IsRunning`/`PowerConnection` 的 `Efficiency` 不更新）；`IsOperating` 在组件 `CanFunction` 之后写、但 `OnUpdate` 在组件更新之前；`RequiresSlowUpdate` 在拷贝构造时一次性算好（`Furniture.cs:154-156`），若运行时动态 `EventActions.Register("OnUpdate", ...)` 不会自动注册到 TimeManager（本项目无此调用但 mod 可能） | `:154-156,514-558` | 组件列表改有序 `List`；显式生命周期；`RequiresSlowUpdate` 动态重算或提供 `SetXxxUpdate` |
| M8 | `Assets/Scripts/Models/Area/RoomBehavior.cs:178-185` + `Furniture.lua:46-111` | 未接线 | `RoomBehavior.Update` 全库无调用者（BUG #6）；气闸泵只在角色尝试进门时靠 `IsEnterable_AirlockDoor` 驱动 `PumpIn/PumpOut/PumpOff` → 不进门不泵气；若气闸房间因拆分/合并丢 `RoomBehaviors`（`Room` 新建默认空字典，`DoRoomFloodFill` 不迁移 `RoomBehaviors`）→ `HasRoomBehavior` false → `IsEnterable_AirlockDoor` 走到 `airlock_controlled=true` 但两行 `HasRoomBehavior` 分支都不进 → 函数无 `return` → Lua 返回 nil → C# `ret.Number` 为 0 → `(Enterability)0 == Yes` → **气闸门被当作可通行**（按压力锁无效）[推断]；另 `IsEnterable_AirlockDoor` 假定 `adjacentRooms[1]`/`[2]` 存在，门只邻 1 个房间时 Lua 索引 nil 运行时报错被吞 → `ret=null` → `Furniture.IsEnterable` 的 `ret.Number` NRE[推断] | `RoomBehavior.lua` 等；`Room.cs:29`（构造新字典）；`Furniture.cs:626-627` | `Update` 接入慢更；`RoomBehavior` 随房间拆分/合并迁移/失效通知；Lua 函数保证返回值且 C# 侧判 null |
| M9 | `Furniture.lua:34-37,50,79`；`RoomBehavior.lua:35,50,64` | 时间源 | Lua 用 `os.clock()` 存 `pump_off_time`（墙钟秒）并比较 >2s 冷却：游戏暂停/倍速/后台时冷却不随游戏时间缩放（8 倍速下实际冷却拉长 8 倍）；`pump_off_time` 初值 0、首次调用 `os.clock()` 可能很大 → 首次立即通过 | 见左 | 用游戏时间（`TimeManager.GameTime` 或 `WorldTime`）并在脚本注入 `Time` 全局 |
| M10 | `Furniture.lua:601-624` vs `:692-720` | 重复定义 | `Berth_TestSummoning`/`Berth_SummonShip`/`Berth_DismissShip` 在同文件定义两次，后者覆盖前者；两次里 `shipManager`（小写）与 `ShipManager`（Pascal）不一致 → 至少一份必为 nil（MoonSharp 大小写敏感时）[推断] | 见左 | 去重；统一命名 |
| M11 | `Assets/StreamingAssets/LUA/Overlay.lua:14-24,49-58,61-73` | 脚本错误/死实现 | `oxygenValueAt` 里 `tile.room.GetGasAmount("O2")`——`Room` 类无 `GetGasAmount`（只有 `Atmosphere.GetGasAmount`）→ 运行期 Lua 错被 `LuaFunctions.Call` 吞掉返回 null → `OverlayMap.valueAt` 对 null `CastToNumber` 记一次日志返回 0 → 氧气 Overlay 恒 0[推断]；`tile.room` 小写 vs C# `Tile.Room` 大小写问题[推断]；`multiplier = 12,8` 逗号式=8（BUG #27）；`thermalDiffusivityValueAt` 恒 255、`heatGenerationValueAt` 恒 0（dummy，`Overlay.xml:13-14` 原型仍在） | `Overlay.lua:21,27-28,56,61-73` | 修 `room.Atmosphere.GetGasAmount` 或 `GetGasPressure`；删 dummy 原型或实现 |
| M12 | `Assets/Scripts/Models/Functions/EventAction.cs:30-37` | 浅拷贝 | `Clone()` 的 `actionsList = new Dictionary<string, List<string>>(actionsList)` 共享 value `List<string>` → 克隆实例 `Register/Deregister` 会污染原型及其它实例 | 见左 | 深拷贝每个 List |
| M13 | `Assets/Scripts/Models/Functions/LuaFunctions.cs:51,59-73,85-88,137-150` | 健壮性 | `HasFunction` 用 `script.Globals[name] != null`——MoonSharp 取不存在全局返回 `DynValue`（Nil，非 C# null）→ 可能永远 true，`Functions.GetFunctions` 首命中后调用 nil 函数抛运行时错误被吞[推断，需验证 MoonSharp 版本行为]；`LoadScript` 只捕 `SyntaxErrorException`；`Call<T>` 对 `Call` 返回 null 时 `ToObject<T>` NRE；`throwError` 参数在 `Call` 的 catch 里未使用（运行时错误不会抛） | 见左 | 用 `.IsNil()` 判断；统一 catch `InterpreterException` |
| M14 | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-89,203-214` | 复现/缓存 | 先 `GetCompiledAssembly(scriptName)` 若同 `scriptName` 已有编译产物则复用而不重编译（`scriptName` 实际传 `functionsName` 如 `"Furniture"`，不是文件名）→ 同函数容器下的第二个 C# 文件或改动后的源码可能复用旧程序集（或与 `methods.Add` 冲突）；`GetCompiledAssemblyForScript` 死方法；`CompilingResult.Reset` 未被调用 | `var resAssembly = GetCompiledAssembly(scriptName); if (resAssembly == null) { evaluator.Compile(...); ... }` | 用文件哈希/版本命名连接点，不复用；记录编译结果 |
| M15 | `Assets/Scripts/Models/InputOutput/ModsManager.cs:36-40,204-244` | Mod 加载健壮性 | `GetDirectories()` 返回顺序未排序（依赖文件系统）→ 多 mod 覆盖/同名函数先后不确定；`LoadTextFile` 对 mod 根目录平铺查找、base 用子目录（`LUA/CSharp/Data`）不一致；`LoadDirectoryAssets` 对 mod 用 `<mod>/Images`；无 mod 开关/版本/依赖/白名单；`ModsManager` 每次场景加载重新全量读盘（无缓存）；`GameEvent.lua` 的 `World.Current.Width / 2` 浮点除传给 `int` 参数在奇数宽度下 MoonSharp 转换可能异常[推断] | 见左 | 显式排序/清单；统一 mod 目录约定；加载结果汇总 |
| M16 | `Assets/Scripts/Controllers/Sprites/...`、`OverlayMap.cs:372-384` | 性能 | Overlay 每 5 秒 `Bake()` 对**整张地图每格**调用一条 Lua（`FunctionsManager.Overlay.Call`）+ `Power/Fluid` overlay 每格调 C# `PowerNetwork.FindId`（`ToList().IndexOf` O(G)）→ 1 万格×每 5s×（Lua 调用 + 分配）成本高；温度/氧气 overlay 同 | `OverlayMap.cs:284,370-384`；`PowerNetwork.cs:126-129` | 批量 C# 侧填数组、只重算脏格、缓存 grid 索引 |
| M17 | `Assets/Scripts/Models/Time/TimeManager.cs:224-250,306-312` | 调度细节 | `ProcessUpdatables` 每帧 `new IUpdatable[count]` 两次拷贝（GC）；`RegisterSlowUpdate` 用 `OrderBy(list => list.Count).First()` 每次 LINQ 排序（注册时一次性，OK），但慢更桶按"当前最短"分配，不是轮转分桶——先注册的慢更对象落桶 0 后，后续填充桶 1..9 再回到桶 0，分布近似均匀（可接受）；`accumulatedTime.Sum()` 每帧 LINQ 求和（10 元素，开销小）；`FixedFrequency` 以 `TotalDeltaTime`（≥0.2 的累计）为 dt、随后 `TotalDeltaTime = 0` 再 `+= deltaTime`（顺序上把本帧 dt 计入下个周期）——dt 语义正确但事件触发相位偏一帧 | 见左 | 用环形缓冲存累计和；预分配数组 |
| M18 | `Assets/Scripts/Models/Buildable/Utility.cs:598-661` | 递归/重入 | `UpdateGrid` 用递归 DFS 传播网格（长线管线栈深度=线长）；`gridUpdatedThisFrame` 每帧只允许一次，`RunNextFrame` 复位；一帧内连续放两段相邻管线时第二段可能因第一段已传播而跳过/或反之（取决于顺序）[推断]；`Utility.Deconstruct` `RemoveGrid(Grid)` 直接整网移除（其它成员掉线到下一帧 `UpdateGrid` 修复） | 见左 | 迭代 BFS + 并查集/版本号；`RemoveGrid` 仅空网 |
| M19 | `Assets/Scripts/Models/Buildable/Furniture.cs:386-392` | 逻辑 | `HasComponents => components != null || components.Count != 0` 恒真（BUG #9） | 见 BUG #9 | `components.Count > 0` |
| M20 | `Assets/Scripts/UtilityNetwork/Connection.cs` 全文件；`Room.cs:20,28` `deltaGas`；`Grid.cs:164-168,201,216`；`TemperatureDiffusion.cs:172-178`；`CSharpFunctions.cs:216-226` | 死代码 | 旧 `Connection`（仅注册给 Lua 全局）、`Room.deltaGas`、`producersVarying` 等未使用变量、`GetCompiledAssemblyForScript`、`RecomputeDiffusion` 调试循环、`PowerGenerator_FuelInfo`/`SolarPanel_OnUpdate`（已注释）/`Rtg_UpdateTemperature`（未定义）等；增加阅读负担与误判风险 | 见左 | 清理或标注 |
| M21 | `Assets/Scripts/Models/Area/Room.cs:235-260` | 计算重复 | `GetBorderingTiles()` 每次调用对每个 tile 四邻扫 Furniture；`DefaultIsValidRoom` 与 `Control` 各调一次（`innerTiles.Union(borderTiles).ToList()` 再 LINQ）——放/查 RoomBehavior 时开销可接受，但无缓存 | 见左 | 缓存边界/需求满足结果，房间变化失效 |
| M22 | `Assets/Scripts/Models/Buildable/Components/Workshop.cs:182-191` | 空引用/错字段 | **复核**·`if (HaulConditions != null) areAllHaulParamReqsFulfilled = AreParameterConditionsFulfilled(RunConditions.ParamConditions);`——若只配 Haul 未配 Run → NRE；字段用错（应 `HaulConditions`）（BUG #7） | 见左 | 修字段与判空 |
| M23 | `Furniture.xml:1-39` 注释与 `TemperatureDiffusion.cs:192` | 注释误导 | `Furniture.xml:25-29` 注释"0 means NO temperature exchanged；Leave default (nothing) if furniture has no isolation effect"——实际未填时 `ToFloat(0)` 取默认 0 = 绝热（`astro_wall`/`air_pump` 中招），注释暗示的"缺省=无隔离=应有导热"相反；`thermal_diffusivity` 语义/取值无调参依据 | `Furniture.xml:25-29`、`TemperatureDiffusion.cs:192` | 文档写清默认值语义；对 `astro_wall` 明确设值 |
| M24 | `Assets/Scripts/Models/Area/World.cs:340-366` | 加载顺序 | 读档：`SetupWorld` 新建全部管理器（`temperature` 构造时全图空扫）→ `RoomManager.FromJson` → `TilesFromJson` → `FurnitureManager.FromJson`（`doRoomFloodFill=false` 不泛洪，靠存档 RoomID）→ ... → 只重建 `tileGraph` 不重建 `roomGraph`（惰性）；`temperature` 脏标记由 FromJson 放置 enclosure 家具触发；`RoomBehaviors.FromJson` 按 `RoomId` 下标 `this[roomId]` 若房间数/顺序不符会 NRE 或挂错房间；`Tile.FromJson` 的 `RoomID:-1` 变 null（G14） | `:350-365`；`RoomManager.cs:445-454` | 读档后统一重建派生数据 + 校验 RoomID 映射 |
| M25 | `Assets/Scripts/Models/Area/RoomManager.cs:408-432` | 存档缺字段 | `RoomManager.ToJson` 只写气体映射（`Room.ToJson`）；无 `RoomBehaviors` 的 `ControlledFurniture`（运行时重建）、无 `deltaGas`（本来死）、无房间瓦片数（从 `Tiles.RoomID` 重建）；`Rooms` 数组顺序即 ID；`RoomManager.FromJson` 直接 `new Room(); Add(r); r.FromJson(room)`——若 mod 删房间/合并房间导致下标变化，存档 `RoomBehaviors` 的 `Room` 下标与 `Tiles` 的 `RoomID` 全漂移 | 见左 | 稳定 `RoomId`；存档存 `rooms[{id, gases, energy}]` |

---

## 9. 端到端调用链与证据锚点索引

### 9.1 链 A：玩家在房间内建一堵 `steel_wall` → 房间拆分/气体分配/温度矩阵/渲染/存档

```
玩家左键/拖拽（BuildModeController.DoBuild → MouseController）
  → BuildModeController.TryPlaceFurnitureAt(tile) → 创建 Build 作业（Job）
  → 角色执行建造 Job 完成 → FurnitureManager.ConstructJobCompleted(job)            FurnitureManager.cs:106-114
      → FurnitureManager.PlaceFurniture(furn, tile)
          1) Furniture.PlaceInstance(proto, tile)                                    Furniture.cs:427-483
              • Tile.PlaceFurniture(furnObj) → 写入 tile.Furniture（1×1）           Tile.cs:206-229
              • foreach component.Initialize(furnObj)（PowerConnection 注册 Removed） BuildableComponent.cs:169-174
              • EventActions.Trigger("OnInstall", furnObj)  → Lua                     Furniture.cs:480
          2) furniture.Removed += OnRemoved；furnitures.Add；TimeManager.Register[Slow/Fast]Update   FurnitureManager.cs:74-85
          3) doRoomFloodFill && furniture.RoomEnclosure →                          FurnitureManager.cs:88-92
                RoomManager.DoRoomFloodFill(tile, splitting:true, tileChange:false) RoomManager.cs:312-354
                  ∀ neighbour t: ActualFloodFill(t, oldRoom, sizeOfOldRoom)         RoomManager.cs:456-556
                     BFS 四邻+垂直；遇 HasClearLineToBottom → connectedToSpace        :506-528
                     第 5 步 MovePercentageOfAtmosphere(oldRoom.Atmo, newRoom.Atmo, 1.0)  :501（G1 隐患）
                     第 7 步 ratio = newRoom.TileCount/(sizeOfOldRoom-1)             :547-549
                     Add(newRoom) → World.Adding → roomGraph = null                   World.cs:449
                sourceTile.Room = null; oldRoom.UnassignTile(sourceTile); Remove(oldRoom)  :335-353
                jobQueue.ReevaluateReachability()
          4) World.OnFurnitureCreated（MovementCost != 1 → tileGraph.RegenerateGraphAtTile(furniture.Tile)） World.cs:560-575
          5) FurnitureManager.Created → TemperatureDiffusion.OnFurnitureCreated → recomputeOnNextUpdate = true  TemperatureDiffusion.cs:131-138
          6) FurnitureSpriteController.OnCreated → 建 GameObject/Sprite                 FurnitureSpriteController.cs（Created 订阅）
    下一定频 tick（0.2s 游戏秒）World.TickFixedFrequency → temperature.Update → UpdateTemperature：
          recomputeOnNextUpdate → RecomputeDiffusion（全图 O(W·H·D) + 逐墙 AddDiffusionFromSource，含 G4 下标缺陷） TemperatureDiffusion.cs:145-179
          遍历 diffusion 传热能量（G5 单侧 clamp）                                          :240-252
    存档（AutosaveManager/Save）：World.ToJson → Rooms(gas only)/Tiles(RoomID)/Furnitures(Parameters bug G18)/Utilities ...  World.cs:308-329
```

### 9.2 链 B：角色通过压力锁气闸门（气闸泵循环）

```
角色状态机寻路到门格 → Tile.IsEnterable() → Furniture.IsEnterable()（Lua）   Tile.cs:543-558；Furniture.cs:619-628
  → Lua IsEnterable_AirlockDoor(furniture)                             Furniture.lua:46-111
      • pressure_locked==false → 普通门：is_opening=1 → ENTERABILITY_YES/SOON
      • pressure_locked==true：
          neighbors = furniture.Tile.GetNeighbours(false)（4 邻，过滤 nil）      :59-68
          airlock_controlled==false：比较 adjacentRooms[1]/[2].GetGasPressure()（Round 3 位） → YES/SOON/NO
          airlock_controlled==true 且 adjacentRooms[1]或[2].HasRoomBehavior("roombehavior_airlock")：
              inside/outside 判定 → |Ptr_in - Ptr_out| > tolerance(0.005)：    :92
                  inside < outside → inside.RoomBehaviors["roombehavior_airlock"].CallEventAction("PumpIn", outside.P)
                  else             → CallEventAction("PumpOut", outside.P)
                  return ENTERABILITY_SOON（门不开）
              否则若 openness>=1 → CallEventAction("PumpOff") → ENTERABILITY_YES    :100-103
  → RoomBehavior.CallEventAction → EventActions.Trigger("PumpIn"/"PumpOut"/"PumpOff", this, params)
      → FunctionsManager.Get("RoomBehavior").CallWithInstance([fn], roomBehavior, params)   EventAction.cs:102-111；Functions.cs:90-113
      → RoomBehavior.lua：PumpIn_Airlock/PumpOut_Airlock/PumpOff_Airlock        RoomBehavior.lua:33-71
          设置 ControlledFurniture["pump_air"] 各泵的 source_pressure_limit/target_pressure_limit/active/flow_direction_up
          （冷却：os.clock() - pump_off_time > 2s；pump_off_time 为墙钟 —— M9）
  → 下一慢更周期（~10 帧）：Furniture.FixedFrequencyUpdate（TimeManager 慢更桶）  Furniture.cs:509-564
      → components.CanFunction（PowerConnection：CanFunction=HasPower/GetEfficiency 被 |=isConnected 绕过 —— G9）
      → EventActions.Trigger("OnUpdate", pump, deltaTime) → Lua AirPump_OnUpdate  Furniture.lua:484-530
          • 取 N/S/W/E 四格；按 flow_direction_up 定 sourceRoom/targetRoom（优先 N/S 双非 null，否则 W/E）
          • if Psrc > source_pressure_limit && Ptgt < target_pressure_limit:
                 sourceRoom.Atmosphere.MoveGasTo(targetRoom.Atmosphere, gas_throughput*dt)   （含 G2 组分 bug）
      → Room 压力改变（GetGasPressure = TotalGas / TileCount）
  → 下一帧角色再次尝试进门 → IsEnterable_AirlockDoor 比较两房压力相等 → is_opening=1 → openness≥1 → YES
  → 温度：门/气闸 `thermal_diffusivity` 0.15/0.2 通过 TemperatureDiffusion 的（有缺陷的）矩阵在房间间传热
```

### 9.3 链 C：一个游戏 tick 的环境系统调用序

```
Unity 每帧 GameController.Update() → TimeManager.Instance.Update(Time.deltaTime)          GameController.cs:81-84；TimeManager.cs:175-221
  ├─ EveryFrame(time 未缩放): 输入/相机/... 
  ├─ nextFrameActions（如 Utility.gridUpdatedThisFrame 复位）
  ├─ EveryFrameNotModal(time): ...
  ├─ 若未暂停且非 Modal：GameTime += time*TimeScale；EveryFrameUnpaused(deltaTime):
  │     ├─ Scheduler.Update → AutosaveManager/HeadlineGenerator...
  │     └─ ProcessUpdatables(deltaTime)：TimeManager.cs:223-250
  │          • fastUpdatables 每个 EveryFrameUpdate（Character/门 OnFastUpdate：CharacterAnimation.Update）
  │          • slowUpdatablesLists[timePos] 每个 FixedFrequencyUpdate(accumulatedTime.Sum())
  │                家具：组件 CanFunction → IsOperating → Lua OnUpdate → 组件 FixedFrequencyUpdate → Animation
  │                角色：Character.FixedFrequencyUpdate 抛 NotImplementedException（未注册）
  ├─ TotalDeltaTime >= GameTickDelay(0.2) → FixedFrequency(TotalDeltaTime):
  │     World.TickFixedFrequency(deltaTime)（订阅 FixedFrequencyUnpaused 才在暂停时跳过）     World.cs:548-554
  │       ├─ temperature.Update(deltaTime) → TemperatureDiffusion.UpdateTemperature           TemperatureDiffusion.cs:228-253
  │       │      RecomputeDiffusion 若脏 → 热源 GenerateHeatFromFurniture → 房间对能量传递
  │       ├─ PowerNetwork.Update(deltaTime) → 累加 secondsPassed≥1.0 → Tick → 每个 Grid.Tick()  Grid.cs:162-264
  │       └─ FluidNetwork.Update(deltaTime) → 同上（FluidNetwork.cs）
  └─ TotalDeltaTime = 0; TotalDeltaTime += deltaTime（本帧 dt 计入下一周期）
```

### 9.4 链 D：Mod 加载与脚本调用

```
WorldController.OnEnable（场景 _World）                                                 WorldController.cs:47-81
  ├─ new FunctionsManager()（静态 actions 重建 13 个容器）                                  FunctionsManager.cs:15-32
  ├─ new PrototypeManager()（18 个 PrototypeMap）
  ├─ new CharacterNameManager/SpriteManager/AudioManager
  ├─ PrototypeManager.ScheduledEvent.Add(ping_log C# 事件)
  ├─ modsManager = new ModsManager()                                                      ModsManager.cs:17-31
  │     ├─ mods = GetModsFiles()（StreamingAssets/Data/Mods 的一级子目录）
  │     ├─ LoadSharedFiles()：CommandFunctions.cs/ConsoleCommands.lua→DevConsole、ConsoleCommands.xml、
  │     │     SettingsTemplate.xml、PerformanceHUDTemplate.xml、SettingsMenu*.cs/.lua、PerformanceHUD*.cs/PerfanceHUDCommands.lua(拼错 G16)
  │     └─ LoadMainSceneFiles()（_World 场景）：9 个 Lua + 2 个 C# + 15 个 XML + 名字表 + Images/Audio
  │           ├─ LoadFunctions("Furniture.lua","Furniture") → LoadTextFile("LUA","Furniture.lua", cb)
  │           │     ├─ base: StreamingAssets/LUA/Furniture.lua → FunctionsManager.Get("Furniture").LoadScript(text,"Furniture",Lua)
  │           │     │     → new LuaFunctions()（UserData.RegisterAssembly(); new Script(); RegisterGlobal×11）
  │           │     │     → script.DoString(text) → 全局函数入该 script → FunctionsSets.Add(luaFunctions)  LuaFunctions.cs:19-73
  │           │     │     （若 mod 提供 Data/Mods/<mod>/Furniture.lua：再次 LoadScript → 另一个 LuaFunctions 追加在后；
  │           │     │       Functions.GetFunctions 从索引 0 找 → base 先命中，mod 同名函数不覆盖 —— §5.1）
  │           │     └─ 每个 mod 目录：Path.Combine(mod.FullName, "Furniture.lua")（平铺）
  │           ├─ LoadFunctions("FurnitureFunctions.cs","Furniture") → CSharpFunctions.LoadScript
  │           │     → new Evaluator(CompilerContext(CompilerSettings, CompilingResult))
  │           │     → ReferenceAssembly(除 System.Core 外所有 AppDomain 程序集)                    CSharpFunctions.cs:69-80
  │           │     → evaluator.Compile(text + " public struct MonoSharp_DynamicAssembly_Furniture {}")
  │           │     → Evaluate("typeof(MonoSharp_DynamicAssembly_Furniture);").Assembly
  │           │     → CreateDelegates：所有 public static 方法 → methods.Add(name, MethodInfo)
  │           └─ LoadPrototypes("Furniture.xml", PrototypeManager.Furniture.LoadPrototypes)
  │                 → PrototypeMap.LoadPrototypes(xml)：每个 <Furniture> new Furniture().ReadXmlPrototype(reader)
  │                      → Set(prototype)：同名 type 覆盖（mod 覆盖 base）
  │                      → ReadXmlPrototype 内 "<Action event=.. functionName=..>" → EventActions.ReadXml → Register(event, fn)
  └─ CreateEmptyWorld / CreateWorldFromSaveFile → new World(100,100,5) → WorldGenerator.Generate → ReadXML → ReadStartArea → ResizeWorld

运行期事件：Furniture.FixedFrequencyUpdate → EventActions.Trigger("OnUpdate", this, dt)
  → FunctionsManager.Get(target.GetType().Name = "Furniture").CallWithInstance(actionsList["OnUpdate"], this, dt)
  → Functions.GetFunctions first-match → LuaFunctions.Call → script.Call(script.Globals["OnUpdate_Door"], [this, dt])
       catch ScriptRuntimeException → LogError 吞掉，返回 null
  → 或 CSharpFunctions.Call → methods["..."].Invoke(null, [this, dt]) → DynValue.FromObject(script, ret)

DevConsole 调试：ConsoleCommands.xml Command → InvokeCommand.ExecuteCommand → FunctionsManager.DevConsole.CallWithError(FunctionName, args)
  → Run_LUA(code) → new LuaFunctions().LoadScript(code, "User Script")（一次性 Script，代码副作用执行）  CommandFunctions.cs:25-34
```

### 9.5 证据锚点索引（符号 + `路径:行号`，本文新增/复核引用）

> 路径相对 `repos/10-project-porcupine/`。行号均对应本文写作时读到的文件。

| 符号/机制 | 路径:行号 |
|---|---|
| `RoomManager.rooms` / 构造（OutsideRoom=rooms[0]） | `Assets/Scripts/Models/Area/RoomManager.cs:25-34` |
| `RoomManager.GetRoomID`（`List.IndexOf`） | `Assets/Scripts/Models/Area/RoomManager.cs:117-120` |
| `RoomManager` 事件 `Adding/Added/Split/Joined/Removing/Removed` | `Assets/Scripts/Models/Area/RoomManager.cs:40-75` |
| `RoomManager.EqualiseGasByTile`（跳过 null room 的 TODO） | `Assets/Scripts/Models/Area/RoomManager.cs:171-194` |
| `RoomManager.DoRoomFloodFill` 四分支 | `Assets/Scripts/Models/Area/RoomManager.cs:203-389` |
| `RoomManager.ActualFloodFill`（BFS / connectedToSpace / ratio / Add） | `Assets/Scripts/Models/Area/RoomManager.cs:456-556` |
| `ActualFloodFill` `MovePercentageOfAtmosphere(...,1.0f)`（G1） | `Assets/Scripts/Models/Area/RoomManager.cs:496-502` |
| `ActualFloodFill` `connectedToSpace` 设置（无 break） | `Assets/Scripts/Models/Area/RoomManager.cs:506-517` |
| `ActualFloodFill` 穿墙条件（`Furniture.RoomEnclosure == false`） | `Assets/Scripts/Models/Area/RoomManager.cs:522-526` |
| `ActualFloodFill` 拆分比例 `TileCount/(sizeOfOldRoom-1)`（G20） | `Assets/Scripts/Models/Area/RoomManager.cs:541-550` |
| `DoRoomFloodFill` `sourceTile.Down().Room.IsOutsideRoom()`（G14） | `Assets/Scripts/Models/Area/RoomManager.cs:292` |
| `RoomManager.ToJson/FromJson`（跳过室外房；按顺序 Add） | `Assets/Scripts/Models/Area/RoomManager.cs:408-432` |
| `RoomManager.BehaviorsFromJson`（下标 `this[roomId]`） | `Assets/Scripts/Models/Area/RoomManager.cs:445-454` |
| `Room` 字段 `tiles/Atmosphere/RoomBehaviors/deltaGas` | `Assets/Scripts/Models/Area/Room.cs:17-51` |
| `Room.ID` / `TileCount` | `Assets/Scripts/Models/Area/Room.cs:32-46` |
| `Room.GetGasPressure()`（室外 0） | `Assets/Scripts/Models/Area/Room.cs:53-61` |
| `Room.AssignTile/UnassignTile/ReturnTilesToOutsideRoom` | `Assets/Scripts/Models/Area/Room.cs:80-119` |
| `Room.IsOutsideRoom`（引用比较） | `Assets/Scripts/Models/Area/Room.cs:121-124` |
| `Room.FindExits/GetNeighbours`（出口→房间图） | `Assets/Scripts/Models/Area/Room.cs:126-174` |
| `Room.ToJson/FromJson`（只存气体量，G7） | `Assets/Scripts/Models/Area/Room.cs:176-195` |
| `Room.DesignateRoomBehavior` / `GetBorderingTiles` | `Assets/Scripts/Models/Area/Room.cs:197-220,240-260` |
| `AtmosphereComponent.gasses/TotalGas/ThermalEnergy` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:21-32` |
| `AtmosphereComponent.GetGasAmount/GetGasFraction/GetGasNames` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:39-71` |
| `AtmosphereComponent.SetGas` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:78-84` |
| `AtmosphereComponent.CreateGas`（负值拒绝；`ThermalEnergy += amount*temperature`） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:92-103` |
| `AtmosphereComponent.DestroyGas(amount)`（循环实时分数，G3） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:109-124` |
| `AtmosphereComponent.DestroyGas(name,amount)` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:131-143` |
| `AtmosphereComponent.MoveGasTo(dest,amount)`（循环实时分数，G2） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:150-176` |
| `AtmosphereComponent.MoveGasTo(dest,name,amount)` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:178-194` |
| `AtmosphereComponent.GetTemperature/SetTemperature` | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:202-220` |
| `AtmosphereComponent.ChangeEnergy`（单侧 clamp，G5） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:226-229` |
| `AtmosphereComponent.ChangeGas`（归零删键） | `Assets/Scripts/Models/Area/AtmosphereComponent.cs:232-249` |
| `AtmosphereUtils.EqualizeRooms`（targetPressure / gasNeeded / MoveGasTo） | `Assets/Scripts/Utilities/AtmosphereUtils.cs:16-35` |
| `AtmosphereUtils.MovePercentageOfAtmosphere`（越界仅日志） | `Assets/Scripts/Utilities/AtmosphereUtils.cs:37-45` |
| `TemperatureDiffusion` 字段（diffusion/sinksAndSources/recompute） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:21-23` |
| `TemperatureDiffusion` 构造器（Recompute + Created/Removed 订阅） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:28-41` |
| `RegisterSinkOrSource/DeregisterSinkOrSource` | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:51-67` |
| `TemperatureDiffusion.Resize`（清空 sinksAndSources，G6） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:125-129` |
| `OnFurnitureCreated/OnFurnitureRemoved`（脏标记） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:131-143` |
| `RecomputeDiffusion`（全图扫描 + 4 次 AddDiffusionFromSource + 调试循环） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:145-179` |
| `AddDiffusionFromSource` / `AddDiffusionFromTo`（权重 G4） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:190-226` |
| `UpdateTemperature`（能量传递 G5） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:228-253` |
| `GenerateHeatFromFurniture`（efficiency / 日志 / 除零） | `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:255-271` |
| `Tile.Room` / `Tile.Utilities` / `Tile.PendingBuildJobs` | `Assets/Scripts/Models/Buildable/Tile.cs:70,81,112` |
| `Tile.SetTileType`（splitting = newType != Empty；DoRoomFloodFill） | `Assets/Scripts/Models/Buildable/Tile.cs:156-183` |
| `Tile.MovementCost` / `PathfindingCost` | `Assets/Scripts/Models/Buildable/Tile.cs:88-130` |
| `Tile.UnplaceFurniture/PlaceFurniture` | `Assets/Scripts/Models/Buildable/Tile.cs:185-229` |
| `Tile.PlaceUtility/UnplaceUtility` | `Assets/Scripts/Models/Buildable/Tile.cs:231-261` |
| `Tile.EqualiseGas/GetGasPressure`（Room==null 兜底） | `Assets/Scripts/Models/Buildable/Tile.cs:306-345` |
| `Tile.GetNeighbours`（槽位 N/E/S/W/NE/SE/SW/NW/up/down） | `Assets/Scripts/Models/Buildable/Tile.cs:367-399` |
| `Tile.GetVerticalNeighbors` | `Assets/Scripts/Models/Buildable/Tile.cs:401-423` |
| `Tile.HasClearLineToBottom`（气密判定核心） | `Assets/Scripts/Models/Buildable/Tile.cs:473-488` |
| `Tile.IsEnterable/OnEnter/OnTileClean` | `Assets/Scripts/Models/Buildable/Tile.cs:543-570` |
| `Tile.ToJson/FromJson`（RoomID=-1 → null） | `Assets/Scripts/Models/Buildable/Tile.cs:573-596` |
| `World.tiles/temperature/tileGraph/roomGraph` | `Assets/Scripts/Models/Area/World.cs:28-41` |
| `World` 构造（Seed + Generate + graph + character） | `Assets/Scripts/Models/Area/World.cs:49-68` |
| `World.SetupWorld`（管理器创建顺序、RoomManager 事件） | `Assets/Scripts/Models/Area/World.cs:436-471` |
| `World.FillTilesArray`（Room = OutsideRoom） | `Assets/Scripts/Models/Area/World.cs:473-488` |
| `World.TickEveryFrame/TickFixedFrequency` | `Assets/Scripts/Models/Area/World.cs:538-554` |
| `World.ToJson/ReadJson`（读档顺序、不重建 roomGraph） | `Assets/Scripts/Models/Area/World.cs:308-366` |
| `World.ResizeWorld`（`temperature.Resize()`，G6） | `Assets/Scripts/Models/Area/World.cs:373-434` |
| `WorldGenerator.Generate`（ReadXML → ResizeWorld 顺序） | `Assets/Scripts/Models/Area/WorldGenerator.cs:46-74` |
| `WorldGenerator.ReadXML/ReadStartArea`（`world.ReadJson`） | `Assets/Scripts/Models/Area/WorldGenerator.cs:210-289` |
| `WorldGenerator.GrowAsteroid/PlaceAsteroidChunk` | `Assets/Scripts/Models/Area/WorldGenerator.cs:140-208` |
| `Furniture.RoomEnclosure` / XML `EnclosesRooms` | `Assets/Scripts/Models/Buildable/Furniture.cs:303,718-721` |
| `Furniture.IsExit`（RoomEnclosure && MovementCost>0） | `Assets/Scripts/Models/Buildable/Furniture.cs:604-612` |
| `Furniture.IsEnterable`（Lua IsEnterable + `ret.Number`） | `Assets/Scripts/Models/Buildable/Furniture.cs:619-628` |
| `Furniture.EveryFrameUpdate`（OnFastUpdate + components） | `Assets/Scripts/Models/Buildable/Furniture.cs:491-502` |
| `Furniture.FixedFrequencyUpdate`（CanFunction→IsOperating→OnUpdate→组件→动画） | `Assets/Scripts/Models/Buildable/Furniture.cs:509-564` |
| `Furniture.PlaceInstance`（OnInstall 于 `:480`） | `Assets/Scripts/Models/Buildable/Furniture.cs:427-483` |
| `Furniture.Uninstall/Deconstruct`（OnUninstall + Removed + DoRoomFloodFill） | `Assets/Scripts/Models/Buildable/Furniture.cs:888-956,990-1060` |
| `Furniture.UpdateOnChanged`（MoonSharpVisible private） | `Assets/Scripts/Models/Buildable/Furniture.cs:1389-1396` |
| `Furniture.GetPluggable/GetComponent` | `Assets/Scripts/Models/Buildable/Furniture.cs:1147-1184` |
| `FurnitureManager.PlaceFurniture`（RegisterFast/SlowUpdate；floodfill；Created） | `Assets/Scripts/Models/Buildable/FurnitureManager.cs:64-100` |
| `FurnitureManager.FromJson/OnRemoved` | `Assets/Scripts/Models/Buildable/FurnitureManager.cs:207-235` |
| `Utility.PlaceInstance`（Grid 创建/Register PowerNetwork/OnInstall） | `Assets/Scripts/Models/Buildable/Utility.cs:219-272` |
| `Utility.Deconstruct`（RemoveGrid、邻居 Split） | `Assets/Scripts/Models/Buildable/Utility.cs:405-457` |
| `Utility.UpdateGrid`（递归/标志/Register/SeekConnection，G10/M18） | `Assets/Scripts/Models/Buildable/Utility.cs:598-661` |
| `Utility.SeekConnection` | `Assets/Scripts/Models/Buildable/Utility.cs:689-701` |
| `UtilityManager.FromJson`（逐个 UpdateGrid） | `Assets/Scripts/Models/Buildable/UtilityManager.cs:135-153` |
| `IPluggable` 接口全成员 | `Assets/Scripts/UtilityNetwork/IPluggable.cs:14-63` |
| `Grid.CanPlugIn/PlugIn`（UtilityType/SubType） | `Assets/Scripts/UtilityNetwork/Grid.cs:63-119` |
| `Grid.Tick`（供需/效率/储能；producersVarying 死变量） | `Assets/Scripts/UtilityNetwork/Grid.cs:162-264` |
| `Grid.Merge/Split/FillStorage/EmptyStorage/GetOutputRate` | `Assets/Scripts/UtilityNetwork/Grid.cs:270-343` |
| `PowerNetwork.PlugIn/Update/Tick`（secondsToTick=1） | `Assets/Scripts/UtilityNetwork/PowerNetwork.cs:41-70,173-201` |
| `PowerNetwork.IsConnected/HasPower/GetEfficiency/FindId` | `Assets/Scripts/UtilityNetwork/PowerNetwork.cs:126-171` |
| `FluidNetwork.PlugIn`（通用流体网 TODO） | `Assets/Scripts/UtilityNetwork/FluidNetwork.cs:41-58` |
| `FluidNetwork.IsPluggedIn`（`First` 抛异常，G10） | `Assets/Scripts/UtilityNetwork/FluidNetwork.cs:75-90` |
| `FluidNetwork.HasPower/Update/Tick` | `Assets/Scripts/UtilityNetwork/FluidNetwork.cs:149-184` |
| `Connection`（遗留，仅 Lua 注册） | `Assets/Scripts/UtilityNetwork/Connection.cs:21-194` |
| `PowerConnection` 参数代理/阈值/CanFunction/FixedFrequencyUpdate | `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:47-150,250-296` |
| `PowerConnection.OnReconnecting/Initialize` | `Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:341-392` |
| `FluidConnection.CanFunction/FixedFrequencyUpdate/OnReconnecting`（半成品） | `Assets/Scripts/Models/Buildable/Components/FluidConnection.cs:201-300` |
| `GasConnection.CanFunction/FixedFrequencyUpdate`（G8） | `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:58-104` |
| `GasConnection.GasInfo`（Gas/Rate/MinLimit/MaxLimit） | `Assets/Scripts/Models/Buildable/Components/GasConnection.cs:111-138` |
| `BuildableComponent.Conditions/ParameterCondition`（5 种 ConditionType） | `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:54-61,403-409` |
| `BuildableComponent.Info`（rate/capacity/capacityThresholds/CanUseVariableEfficiency） | `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:386-401` |
| `BuildableComponent.Deserialize/FindComponentsInAssembly` | `Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:108-155,304-325` |
| `Workshop.CanFunction/FixedFrequencyUpdate`（M22） | `Assets/Scripts/Models/Buildable/Components/Workshop.cs:167-268` |
| `Functions.FunctionsSets/LoadScript/Call/GetFunctions` | `Assets/Scripts/Models/Functions/Functions.cs:29-58,63-88,143-154` |
| `Functions.CallWithInstance`（instance 首参、返回字符串=错误） | `Assets/Scripts/Models/Functions/Functions.cs:90-113` |
| `FunctionsManager` 13 个容器/Get | `Assets/Scripts/Models/Functions/FunctionsManager.cs:13-32,146-159` |
| `LuaFunctions` 构造（RegisterAssembly/Script/RegisterGlobal×11） | `Assets/Scripts/Models/Functions/LuaFunctions.cs:19-47` |
| `LuaFunctions.LoadScript`（仅捕 SyntaxErrorException） | `Assets/Scripts/Models/Functions/LuaFunctions.cs:59-73` |
| `LuaFunctions.Call/CallWithInstance`（捕 ScriptRuntimeException） | `Assets/Scripts/Models/Functions/LuaFunctions.cs:96-150` |
| `CSharpFunctions.LoadScript`（Evaluator/引用程序集/Compile/连接点） | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:63-114` |
| `CSharpFunctions.CreateDelegates/Call`（methods.Add/Invoke） | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:121-135,182-201` |
| `CSharpFunctions.CompilingResult` | `Assets/Scripts/Models/Functions/CSharpFunctions.cs:228-296` |
| `EventAction.ReadXml/Trigger/Clone` | `Assets/Scripts/Models/Events/EventAction.cs:30-111` |
| `Parameter` 值/索引器/ReadXml/ToJson/FromJson | `Assets/Scripts/Models/Functions/Parameter.cs:19-25,78-143,242-277` |
| `ModsManager` 构造/LoadShared/LoadMainScene/LoadFunctions/LoadPrototypes/LoadTextFile | `Assets/Scripts/Models/InputOutput/ModsManager.cs:17-31,68-128,135-179,204-244` |
| `ModsManager.LoadFunctionsInFile` | `Assets/Scripts/Models/InputOutput/ModsManager.cs:47-58` |
| `PrototypeMap.LoadPrototypes/LoadPrototype/Set/Add` | `Assets/Scripts/Models/Prototypes/PrototypeMap.cs:120-141,147-190` |
| `PrototypeManager` 18 原型 Map 创建 | `Assets/Scripts/Models/Prototypes/PrototypeManager.cs:24-45` |
| `ModUtils`（ULog/Clamp/Round/GetPlugablePowerConnectionForTile） | `Assets/Scripts/Utilities/ModUtils.cs:17-150` |
| `MathUtilities.IsZero/AreEqual`（double.Epsilon） | `Assets/Scripts/Utilities/MathUtilities.cs:20-62` |
| `TimeManager` 常量/Update/ProcessUpdatables/RegisterSlowUpdate | `Assets/Scripts/Models/Time/TimeManager.cs:19-37,175-250,290-330` |
| `GameController.Update`（唯一 TimeManager 驱动） | `Assets/Scripts/Controllers/GameController.cs:81-84` |
| `WorldController.OnEnable`（管理器+ModsManager+世界创建顺序） | `Assets/Scripts/Controllers/WorldController.cs:47-81` |
| `MainMenuController.Start`（`new ModsManager()`） | `Assets/Scripts/Controllers/MainMenuController.cs:17-31` |
| `SceneController.IsAtIntroScene/IsAtMainScene` | `Assets/Scripts/Controllers/SceneController.cs:80-92` |
| `DialogBoxManager.LoadModdedDialogBoxes`（`LoadFunctionsInFile`） | `Assets/Scripts/UI/DialogBox/DialogBoxManager.cs:162-186` |
| `Furniture.lua` 门/气闸/泄漏/气泵/通风口/压缩机/热源 | `Assets/StreamingAssets/LUA/Furniture.lua:21-130,443-530,560-563,680-690` |
| `RoomBehavior.lua` 气闸 OnControl/PumpIn/PumpOut/PumpOff | `Assets/StreamingAssets/LUA/RoomBehavior.lua:14-71` |
| `Need.lua` OnUpdate_Oxygen | `Assets/StreamingAssets/LUA/Need.lua:7-13` |
| `Overlay.lua` oxygen/temperature/power/diffusivity/heat | `Assets/StreamingAssets/LUA/Overlay.lua:5-73` |
| `Tiles.lua` CanBuildHere_Ladder | `Assets/StreamingAssets/LUA/Tiles.lua:7-10` |
| `Furniture.xml` steel_wall/door/airlock_door | `Assets/StreamingAssets/Data/Furniture.xml:3-175` |
| `Furniture.xml` oxygen_generator/fission_reactor/metal_smelter/heater | `Assets/StreamingAssets/Data/Furniture.xml:199-276,320-407,582-711` |
| `Furniture.xml` oxygen_compressor/solar_panel/air_pump/vent/accumulator/rtg/astro_wall | `Assets/StreamingAssets/Data/Furniture.xml:798-987,1019-1066,1123-1190` |
| `RoomBehavior.xml` airlock 需求（2 Pressure Door + 1 air_pump + Size 3） | `Assets/StreamingAssets/Data/RoomBehavior.xml:3-21` |
| `Overlay.xml` 8 个 overlay 原型 | `Assets/StreamingAssets/Data/Overlay.xml:3-16` |
| `Need.xml` oxygen/sleep | `Assets/StreamingAssets/Data/Need.xml:3-23` |
| `Utility.xml` power_cable/fluid_pipe | `Assets/StreamingAssets/Data/Utility.xml:3-39` |
| `ConsoleCommands.xml` Run_LUA/GetTemperature/SetRoomGas/FillRoomWithAir 等 | `Assets/StreamingAssets/Data/ConsoleCommands.xml:14,30-43` |
| `CommandFunctions.cs` Run_LUA/GetTemperature/FloodFillRoomAt/SetRoomGas/FillRoomWithAir | `Assets/StreamingAssets/CSharp/CommandFunctions.cs:25-34,215-234,334-410` |
| `OverlayFunctions.cs`（using System.Linq + FirstOrDefault） | `Assets/StreamingAssets/CSharp/OverlayFunctions.cs:1-35` |
| `FurnitureFunctions.cs` GetWorkshopPercentageProgress 等 | `Assets/StreamingAssets/CSharp/FurnitureFunctions.cs:1-35` |
| `WorldGen/default.xml`（Asteroid/StartArea/Wallet） | `Assets/StreamingAssets/WorldGen/default.xml:1-19` |
| `DefaultStartArea.sav`（Rooms 气体数组、RoomID:-1 瓦片） | `Assets/StreamingAssets/WorldGen/DefaultStartArea.sav:5-31,38` |
| `AtmosphereComponentTest`（只测单气体，未覆盖多组分） | `Assets/Editor/UnitTests/Models/Area/AtmosphereComponentTest.cs:13-217` |
| `PowerGridTest`/`PowerNetworkTest`（MockConnection；未测可变效率/液网） | `Assets/Editor/UnitTests/Models/Power/PowerGridTest.cs:15-369`、`PowerNetworkTest.cs:15-196` |
| `FunctionsTest.CompareLUAvsCSharp`（只打日志不断言） | `Assets/Editor/UnitTests/Models/Functions/FunctionsTest.cs:55-95` |

---

## 10. 未验证项与局限

1. **全部结论为静态源码/数据阅读推导，未在 Unity 中运行项目**（禁区要求不 build/不运行仓库代码）：标注「[推断]」的条目（如 `ResizeWorld` 后 rtg 热源丢失的最终表现、MoonSharp 大小写匹配、`System.Core` 跳过导致 `OverlayFunctions.cs` 编译失败、`Tile.Room` 空引用触发路径、Lua nil 返回值在 `ret.Number` 的运行时行为、`HasFunction` 在 MoonSharp 下的 nil 语义）需要用最小运行/单测复核；
2. **`Furniture.lua` 未逐函数追踪所有调用者**（如 `Stockpile_*`/`MiningDroneStation_*`/`MetalSmelter_*`/`CloningPod_*`/`Berth_*` 的作业链），本文只对与气体/温度/电力/搬运相关的函数展开；
3. **`SettingsMenuFunctions.cs`、`PerformanceHUDFunctions.cs`、`SettingsMenuCommands.lua`、`PerformanceHUDCommands.lua`、`ConsoleCommands.lua` 其余部分** 未逐行精读（与主题弱相关）；
4. **`Workshop` 的 Haul/槽位/生产链细节** 只读关键段（`Workshop.cs:1-330`），`ConsumeInventories`/`PlaceInventories`/`HaulingJobForInputs` 等后半段未全文精读；
5. **`TimeManager` 的 `accumulatedTime` 从 0 起步、慢更桶初始化顺序** 与 `WorldTime` 的换算（`SecondsPerYear` 缺陷见 BUG #15）未展开验证；
6. **行号漂移**：本文 `路径:行号` 基于当前仓库快照（`.git` 仅 1 个提交 `6625ffe`）；若后续更新仓库，请以符号名搜索为准；
7. **数据表参数**：`Furniture.xml` 中部分数值（`thermal_diffusivity`、`base_heating`、各 `rate`）无设计文档/调参依据，仅能作为示例值；本文引用的数值均为 XML 原文；
8. **本文未修改主报告/`BUG_CATALOG.md`/`EXTRA_INDEX.md` 等主智能体正在写的文件**；新发现（G1–G20、M1–M25 中标「新」者）如需合并入主目录，请由主进程统一登记到 `EXTRA_INDEX.md`。

