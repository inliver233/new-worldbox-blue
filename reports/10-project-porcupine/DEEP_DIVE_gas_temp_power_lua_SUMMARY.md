# 10-project-porcupine 专项深挖摘要：房间/气密 · 气体与内能守恒 · 温度扩散 · 电力/流体网络 · Lua/C# 双脚本与 Mod

> 正文：`DEEP_DIVE_gas_temp_power_lua.md`（上篇 §1–§3）+ `DEEP_DIVE_gas_temp_power_lua_part2.md`（下篇 §4–§10）。与主报告 `REPORT.md`/`BUG_CATALOG.md`/`DEEP_DIVE_JOBS_AND_AI.md` 不重复；带「新」为本次复核新增发现。全部基于源码静态精读，未运行验证，推断处已标 [推断]。

## 一、子系统速览

- **房间**：`Tile.Room` 对象引用 + `RoomManager.rooms`（`List<Room>`，0 号恒为 `OutsideRoom`）+ `RoomEncloses` 布尔；`ActualFloodFill`（`RoomManager.cs:456-556`）以四邻+垂直邻 BFS 泛洪，遇 `Furniture.RoomEnclosure` 阻断、遇 `HasClearLineToBottom()`（`Empty` 且向下直通底部）判漏到太空并整片归还室外。`Room.ID` 是列表下标（O(n)、会漂移）；`Split/Joined` 事件定义后无人订阅；`RoomBehavior.Update` 全局无调用者。
- **气体**：`AtmosphereComponent` 用 `Dictionary<string,float> gasses` + `TotalGas` + `ThermalEnergy`，`T = ThermalEnergy/TotalGas`，房间压力 = `TotalGas/TileCount`。门/气闸/通风口靠 `Tile.EqualiseGas` → `EqualiseGasByTile` → `AtmosphereUtils.EqualizeRooms`；气泵/氧气机/压缩机走 Lua `OnUpdate`；`GasConnection` 组件产气。
- **温度**：`TemperatureDiffusion` 房间对稀疏矩阵 `diffusion[Room][Room]`，`OnFurnitureCreated/Removed` 置脏，全图 O(W·H·D) `RecomputeDiffusion`；传热 `k·ΔT·sqrt(P1·P2)·dt`；热源由 Lua `OnInstall` 注册进 `sinksAndSources`。
- **电力/流体**：`Utility`（`power_cable`/`fluid_pipe`）在 `Tile.Utilities`，`Utility.UpdateGrid` 递归合并邻格 `Grid`；`IPluggable` 由 `PowerConnection`/`FluidConnection` 实现；`PowerNetwork`/`FluidNetwork` 每 1 秒 `Tick` 一次做"产能−需求−储能"平衡（`Grid.Tick`）。
- **脚本/Mod**：`FunctionsManager` 13 个命名容器 → `Functions.FunctionsSets`（每次 `LoadScript` 追加新 `LuaFunctions`/`CSharpFunctions`，先加载先命中）；Lua 用 MoonSharp（每文件独立 `Script`，`[MoonSharpUserData]` + `RegisterGlobal` 11 类），C# 用 Mono.CSharp `Evaluator` 现场编译 `StreamingAssets/CSharp/*.cs` 并反射调用；XML `<Action event functionName>` 声明事件 → `EventAction.Trigger` 按目标类型名分发；`ModsManager` 扫描 `StreamingAssets/Data/Mods/*` 平铺追加同名文件，原型 XML 后加载覆盖。**无文件监听/热重载**（只有切场景重建或 DevConsole `Run_LUA` 一次性执行）。

## 二、10 条核心发现

1. **【新·高】拆分房间分气重复叠加**：`ActualFloodFill` 首遇旧房即 `MovePercentageOfAtmosphere(…, 1.0f)` 搬空旧房（`RoomManager.cs:496-502`），随后第 7 步按 `TileCount/(sizeOfOldRoom-1)` 再搬已空旧房=0 → 拆成 ≥2 块时除首块全 0 气体（`RoomManager.cs:541-550`）。
2. **【新·高】多组分气体搬运/销毁破坏守恒**：`MoveGasTo` 在 `foreach (GetGasNames())` 内实时用 `GetGasFraction`（分母 `TotalGas` 随搬运缩小）；`amount==TotalGas` 时后序组分 `partialAmount` 超出实际存量→**凭空造气**（O2=1,N2=1 搬 2 得 3）；`DestroyGas(amount)` 同病且多扣内能（`AtmosphereComponent.cs:109-176`）。
3. **【复核·高】温度矩阵对角下标错位 + 正对系数 2 倍 + 斜角单向**：`GetNeighbours(true,false,true)` 槽位 `[4..7]=NE,SE,SW,NW`，4 条 `AddDiffusionFromSource` 把 `left/right` 配成对侧斜角；N-S/E-W 的 0.5 权重各加两次实为 1.0×d；斜角对只写单方向（`TemperatureDiffusion.cs:161-166,190-226`）。
4. **【新·高】传热能量不守恒**：`ChangeEnergy(-energyTransfer)` 把高温房钳到 0，低温房仍加全额 → 总内能增加（`TemperatureDiffusion.cs:244-250`、`AtmosphereComponent.cs:226-229`）。
5. **【新·高】世界生成 `ResizeWorld` 清空热源注册**：`Generate` 先读 StartArea（6 个 `rtg` 经 `OnInstall` 注册进 `sinksAndSources`），随后 `ResizeWorld→temperature.Resize()` 把 `sinksAndSources = new List<Furniture>()` 清空 → 开局不产热（`TemperatureDiffusion.cs:125-129`、`World.cs:421`、`WorldGenerator.cs:54-55`）。
6. **【新·高】产气温度写死 0K + 负 Rate 消耗失效**：`GasConnection`/`OxygenCompressor` 都 `CreateGas(..., 0.0f)` 稀释房间温度；`GasConnection` 负 Rate 仍调 `CreateGas`（负值被拒）永消耗不到账；`efficiency` 算了未乘（`GasConnection.cs:80-104`、`Furniture.lua:452`）。
7. **【新·高】供电判定被 `canFunction |= isConnected` 绕过**：`PowerConnection.CanFunction` 只要电网有任意生产者（`IsConnected`）即返回 true，`HasPower`/`GetEfficiency` 失效，缺电设备照常 `OnUpdate`（`PowerConnection.cs:250-274`）。
8. **【新·高】流体网络与管线断链 + 崩溃点**：`Utility.UpdateGrid/PlaceInstance` 硬编码 `PowerNetwork`，`FluidNetwork.RegisterGrid` 无调用者 → 管线 Grid 从不进 `fluidGrids`，流体设备各自/全局同 SubType 共网；`FluidNetwork.IsPluggedIn` 用 `First()` 而非 `FirstOrDefault`，移除未接入设备抛 `InvalidOperationException`（`FluidNetwork.cs:88`、`FluidConnection.cs:296-300`、`Utility.cs:598-661`）。
9. **【复核/新·高】气体/温度/参数存档丢失**：`Room.ToJson` 只存气体量不存 `ThermalEnergy` → 读档 0K；`Parameter.ToJson` 循环首轮即返回仅存多键参数第一个键、`FromJson` 单子键判错 → 多键家具参数回退原型默认；读档 `RoomID:-1` → `Room==null` 与新建世界 `OutsideRoom` 语义不一致，并埋 `Tile`/`GenerateHeatFromFurniture` 等空引用风险（`Room.cs:176-195`、`Parameter.cs:242-277`、`Tile.cs:586`、`World.cs:484`）。
10. **【复核/新·中】室外不泄漏 + 脚本/Mod 半成品**：`OutsideRoom.TileCount==0` 使 `EqualizeRooms` 对室外恒搬 0（室外泄漏是死路径），`EqualiseGasByTile` 跳过 null 而不跳过 `OutsideRoom` 且无垂直邻；`connectedToSpace` 后未 break 仍遍历完整个连通域；Mod 语义不一致（原型 XML 后覆盖、Lua 函数基准先命中不可覆盖、C# 同名 `methods.Add` 抛异常、`Functions.LoadScript` 恒返 false）；`ModsManager` 的 `ScheduledEvents.xml` 与磁盘 `SheduledEvents.xml` 拼写不匹配而静默不加载；`Overlay.lua` 调不存在的 `room.GetGasAmount`；无热重载，`Run_LUA` 为一次性临时 `Script`；C# 热编译/控制台无沙箱（`ModsManager.cs:92`、`Functions.cs:36-58`、`CSharpFunctions.cs:63-114`、`Overlay.lua:14-24`）。

## 三、迁移与避坑要点（详见正文 §7–§8）

- 房间用稳定 `roomId` + 显式 outside + 单一变更事件 + 局部 BFS/脏房间增量重算；
- 气体搬运/销毁先快照组分比例与温度、注入气体带温度、存档含内能、室外用显式真空汇；
- 温度矩阵对称/几何正确、能量双侧同量、热源由组件生命周期注册并受运行状态门控、消除全图重扫与内层日志；
- 电网显式分网、移除 `|= isConnected`、重写 `Grid.Tick` 可变效率/储能、迭代 BFS 替代递归；流体补全 `SubType` 分网；
- 脚本定义统一覆盖规则、共享/隔离状态、统一异常边界、强类型参数 schema、开发/发行权限分级；上篇 §8 列 G1–G20、下篇 §8 列 M1–M25 共 45 条真实锚点避坑。
