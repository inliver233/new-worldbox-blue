# Agent Note: 用“房间泛洪 + 房间级气体与内能”做太空环境模拟底座

Status: implemented

## Problem

太空基地玩法需要“气密房间—失压—供气—温度”这条因果链：墙和门决定哪些瓦片构成一个房间，房间内气体可被设备产生、消耗、泵送或在开门时泄漏，温度在房间之间通过墙/门传导。若直接做瓦片级元胞自动机（每格存气体与热量），100×100×5 的地图每 tick 需更新数万格，教程项目难以保持可读性与可接受的帧成本；反过来若只做“全局氧气条”，又没有气闸、通风、温度隔离的玩法。

## Decision

Project Porcupine 把**房间（`Room`）作为环境模拟的最小单元**，瓦片只负责归属：

- **气密与房间识别**：每个 `Tile` 持 `Room Room` 引用，默认全部指向 `RoomManager.OutsideRoom`（`Assets/Scripts/Models/Area/World.cs:484`、`Assets/Scripts/Models/Area/RoomManager.cs:29-34`）。当 `RoomEnclosure == true` 的家具被放置/拆除或瓦片类型改变时，`RoomManager.DoRoomFloodFill` 触发 `ActualFloodFill` 的 BFS（`RoomManager.cs:203-389`、`456-556`）：只穿过 `RoomEnclosure == false` 的瓦片（`RoomManager.cs:523`）；邻接为 `null` 或 `neighborTile.HasClearLineToBottom()`（当前瓦片为 Empty 且向下直到 z 底都是 Empty，`Assets/Scripts/Models/Buildable/Tile.cs:473-488`）即判定“连通太空”，整片归还 `OutsideRoom`（`RoomManager.cs:506-538`）。拆分时按新房间占旧房间瓦片比例搬运气体：`ratio = newRoom.TileCount / (sizeOfOldRoom - 1)`（`RoomManager.cs:547-549`）。
- **房间气体与内能**：`AtmosphereComponent` 存 `Dictionary<string, float> gasses`、`TotalGas`、`ThermalEnergy`（`Assets/Scripts/Models/Area/AtmosphereComponent.cs:21-32`）。不变量是温度 `T = ThermalEnergy / TotalGas`（`AtmosphereComponent.cs:202-211`）；`CreateGas`/`DestroyGas`/`MoveGasTo` 每次改气体量都同步改 `ThermalEnergy`（`amount × 当前温度`），搬运气体按组分占比 `GetGasFraction` 分摊（`AtmosphereComponent.cs:92-176`、`232-249`）。压力定义为 `气体量 / 房间瓦片数`（`Assets/Scripts/Models/Area/Room.cs:53-61`）。
- **泄漏与泵送由 Lua 驱动**：门每个慢更新调 `furniture.Tile.EqualiseGas(deltaTime * 10.0 * (openness + 0.1))`，气闸门用 `openness`（`Assets/StreamingAssets/LUA/Furniture.lua:124-130`）；`EqualiseGasByTile` 对相邻房间两两调用 `AtmosphereUtils.EqualizeRooms(room1, room2, maxGasToMove)`，目标压力 `(gas1+gas2)/(tiles1+tiles2)`、最多搬 `min(maxGasToMove, 高压房需搬量)`（`RoomManager.cs:171-194`、`Assets/Scripts/Utilities/AtmosphereUtils.cs:16-35`）；`air_pump` 每慢更新按朝向找源/目标房间，当 `sourcePressure > source_pressure_limit && targetPressure < target_pressure_limit` 时 `MoveGasTo(flow=gas_throughput×deltaTime)`（`Furniture.lua:484-530`）；`vent` 调 `Tile.EqualiseGas`（`Furniture.lua:560-563`）；气闸门 `IsEnterable_AirlockDoor` 比较两侧压力（容差 0.005），通过 `RoomBehavior` 的 `PumpIn/PumpOut/PumpOff` 事件驱动气泵（`Furniture.lua:46-111`、`Assets/StreamingAssets/LUA/RoomBehavior.lua:33-71`、`Assets/StreamingAssets/Data/RoomBehavior.xml:3-21`）。
- **温度扩散在房间对上**：`TemperatureDiffusion` 用稀疏邻接 `Dictionary<Room, Dictionary<Room, float>> diffusion`（`Assets/Scripts/Models/Area/TemperatureDiffusion.cs:21`）。封闭家具增删只置 `recomputeOnNextUpdate` 脏标记（`TemperatureDiffusion.cs:131-143`）；下一次定频 tick 扫描全图重建矩阵（`145-179`），传热系数来自家具参数 `thermal_diffusivity`（正对 0.5×、斜角 0.25×，连室外降到 0.02/0.01，`190-207`），每 tick 能量转移 `k · ΔT · sqrt(P1) · sqrt(P2) · deltaTime`（`240-252`）。热源（heater/rtg）`OnInstall` 时 `RegisterSinkOrSource`（`Furniture.lua:430-441`、`681-690`），产热 `base_heating × clamp01(P/pressure_threshold) × deltaTime`（`TemperatureDiffusion.cs:255-271`）。
- **驱动频率**：`World.TickFixedFrequency` 每 0.2 游戏秒调用 `temperature.Update / PowerNetwork.Update / FluidNetwork.Update`（`World.cs:548-554`、`Assets/Scripts/Models/Time/TimeManager.cs:21`、`207-218`）。

## 共享契约：房间级模型的隐含边界

- 房间内压力均匀、无局部压差与温度梯度；跨房间只经“封闭家具”twin 传导；`OutsideRoom` 也是 `Room` 对象（`TileCount` 为归还到室外的瓦片总数），`EqualizeRooms` 把室外当无限低压端。
- 新增环境玩法（如每格气体、燃烧、辐射）会击穿“房间内均匀”假设，需另建瓦片级场。
- 房间 ID 是 `RoomManager.rooms` 的下标（`Room.cs:32-38`、`RoomManager.cs:117-120`），拆分/合并会改变 ID；存档的 `RoomID` 依赖恢复时的 `Add` 顺序（`RoomManager.cs:424-432`）。

## Alternatives considered

- **瓦片级元胞自动机 / 简化 CFD（每格存气体种类、分压、温度）** — 最强论据：能表达通风、烟囱效应、局部泄漏与爆炸，物理细节远胜房间级。为何没选：100×100×5 世界每 tick 数万格，在 Unity 5.4 单线程下成本高且需额外扩散核；教程目标是让读者读懂，房间级把复杂度从瓦片数降到房间数，同时门/气泵/气闸已足够支撑“太空基地”的核心叙事。作者仍把接口留成 `AtmosphereComponent`（每房间一个），未来可换成每格一个 [推断]。
- **只存温度标量、不做内能分离** — 最强论据：字段更少、公式更简单（`T += delta`）。为何没选：气体量与温度强耦合，抽走一半气体会带走一半内能；用 `ThermalEnergy` 与 `TotalGas` 分离后，混合与抽气天然满足热量守恒，温度自动按质量加权（`AtmosphereComponent.cs:145-211`）。这是用 1 个额外标量换来的正确性。
- **瓦片级温度扩散而气体用房间级（混合粒度）** — 最强论据：墙边温场更自然。为何没选：气体压力是温度扩散的权重（`sqrt(P)`），两者粒度不一致会出现“无气房间仍导热”或需要特判；统一在房间粒度使 `TemperatureDiffusion` 只需订阅封闭家具事件。
- **在 C# 里实现门/气闸泄漏** — 最强论据：有编译期检查、性能更稳。为何没选：`openness`、压力锁、气闸状态是设备个性玩法，放 Lua 才能让 Mod 自定义某类门怎么漏气；C# 只提供 `EqualiseGas/GetGasPressure` 原语。

## Consequences

- **收益**：用约 3 个类（`Room/AtmosphereComponent/TemperatureDiffusion`）+ 少量 Lua 就得到可玩的气密、失压、气闸循环、供暖与温度隔离；任意房间组合都走同一套 BFS，无需逐设备规则；单元测试覆盖了气体量与内能守恒（`Assets/Editor/UnitTests/Models/Area/AtmosphereComponentTest.cs:31-68`、`144-184`）。
- **代价与已知上限**：房间内无梯度；拆分/合并依赖“已删除的旧房间”数据（源码自认 `FIXME: requires using stale data`，`RoomManager.cs:222-224`、`298-301`）；`EqualiseGasByTile` 注释说跳过“null room（即室外）”，但室外瓦片实际指向 `OutsideRoom` 对象（`RoomManager.cs:176-178` 对照 `World.cs:484`），外部泄漏语义待核；`TemperatureDiffusion` 的四个对角邻居下标 `neighbours[4..7]` 与 `Tile.GetNeighbours(true,...)` 的 `[4]=NE,[5]=SE,[6]=SW,[7]=NW` 组合存在错位嫌疑（`TemperatureDiffusion.cs:161-166` 对照 `Tile.cs:367-381`）；`RoomBehavior.Update` 无调用点、`OnUpdateTemperature` 事件无触发点。
- **重访信号**：当玩法需要“房间内局部失压/火焰/流体分层”、或房间数接近瓦片数导致 BFS 不再划算时，应把 `AtmosphereComponent` 下沉到瓦片/区块并用稀疏活跃集驱动。
