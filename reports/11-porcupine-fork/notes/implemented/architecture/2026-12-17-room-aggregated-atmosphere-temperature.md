# Agent Note: 房间粒度大气与温度聚合（而不是逐格模拟）

Status: implemented

## Problem

在“类 Dwarf Fortress / RimWorld 太空基地建造”的网格世界里，玩家需要封闭房间才能呼吸、气闸才能加压泄压、加热器才能让房间变暖，以及氧气发生器等建筑的产出/消耗反馈。若对每格做气体与温度的元胞模拟，5 万格（100×100×5）世界每 0.2 秒全图更新一次的代价与状态存储都难以承受；若完全不做环境物理，门、墙、气泵、加热器、通风口这批家具就只剩贴图。需要一个“有封闭空间语义、可表达压差/气体比例/热能、计算量随房间数而不是格数增长”的最小模型。

## Decision

世界用 `Room`（连通瓦片集合）作为环境计算的原子单位，而不是 `Tile`。

- **房间由洪水填充维护**：`Tile.SetTileType`（`Assets/Scripts/Models/Buildable/Tile.cs:140-169`）、`FurnitureManager.PlaceFurniture`（`Assets/Scripts/Models/Buildable/FurnitureManager.cs:89-93`）与 `Furniture.Uninstall/Deconstruct`（`Assets/Scripts/Models/Buildable/Furniture.cs:856-860, 958-962`）在封/拆墙或瓦片变化时调用 `RoomManager.DoRoomFloodFill`。`ActualFloodFill`（`Assets/Scripts/Models/Area/RoomManager.cs:490-590`）从种子格 BFS，遇到 `EnclosesRoom` 家具不穿越，遇到空瓦片或 `HasClearLineToBottom()` 就判定“连到太空”并整房退回 `OutsideRoom`（ID 0）。
- **大气按房间聚合**：每个 `Room` 持有一个 `AtmosphereComponent`（`Assets/Scripts/Models/Area/AtmosphereComponent.cs:19-70`），含 `Dictionary<string,float> gasses`、`TotalGas`、`internalThermalEnergy`（热能 = 气量 × 开尔文温度），气压定义为 `TotalGas / TileCount`（`Assets/Scripts/Models/Area/Room.cs:55-63`）。`MoveGasTo(destination, amount)`（`AtmosphereComponent.cs:231-267`）按当前气体比例拆分并随带 `amount * Temperature.InKelvin` 的热能；`EqualizeRooms`（`Assets/Scripts/Utilities/AtmosphereUtils.cs:16-35`）对相邻房间以 `(G1+G2)/(N1+N2)` 为目标压力移动气体。
- **气体交换只发生在少数明确接口**：房间拆分时 `ActualFloodFill` 先暂存旧房间大气、再按 `newRoom.TileCount / (sizeOfOldRoom - 1)` 比例迁回（`RoomManager.cs:530-538, 574-584`）；门由 Lua `OnUpdate_Leak_Door` 调 `Tile.EqualiseGas(deltaTime * 10.0 * (openness + 0.1))`（`Assets/StreamingAssets/LUA/Furniture.lua:124-126`）；通风口/气泵用 `Vent_OnUpdate` / `AirPump_OnUpdate` 的 `MoveGasTo`（`Furniture.lua:488-534, 564-567`）；`GasConnection` 组件按房间气体压力与 Min/MaxLimit 决定 `CanFunction` 并 `CreateGas(rate * dt, 0.0f)`（`Assets/Scripts/Models/Buildable/Components/GasConnection.cs:58-110`）。
- **温度是房间图上的扩散矩阵**：`TemperatureDiffusion`（`Assets/Scripts/Models/Area/TemperatureDiffusion.cs:96-205`）为 `float[R,R] diffusion`，在 `FloodFillEnded`/`Resize` 后经 `TimeManager.RunNextFrame(RebuildMap)` 延迟重建；只遍历各房间 `GetBoundaryTiles()`（惰性缓存的 `EnclosesRoom` 家具格）对跨房间邻居累加 `系数 × 家具 Parameters["thermal_diffusivity"]`；每 0.2 秒（`FixedFrequency`）执行 `E = diffusion[i,j] * ΔT * sqrt(P1) * sqrt(P2) * dt`（仅 ΔT>0）与热源 `base_heating * clamp01(P / pressure_threshold) * dt`。
- **气体与需求/生存耦合**：`Need.lua` 的 `OnUpdate_Oxygen` 用 `character.CurrTile.GetGasPressure("O2") < 0.15` 决定氧气需求累积（`Assets/StreamingAssets/LUA/Need.lua:8-14`），`Tile.GetGasPressure` 在无房间时取四邻房间气压最小值、全无返回 0（`Assets/Scripts/Models/Buildable/Tile.cs:301-335`）。

## Alternatives considered

- **逐格元胞/流体模拟（每格存 gas 与温度并做邻域扩散）** — 最强论据是表现力与局部性：可以表达火焰蔓延、毒气云、分层热对流、爆炸冲击波，且没有“房间重算”的突变；但 5 万格×每 0.2 秒×多气体×字典分配的内存与 CPU 成本在本项目 Unity/Mono 目标上不可接受，且洪水填充与门/墙的语义会退化成逐格阻挡，无法给出“房间气压”这种玩家一眼能懂的数值。故不采用逐格作为主模型。
- **不建房间模型，只在瓦片/家具上挂“房间标记”或按连通分量 ID 静态分区** — 最强论据是实现最简单，省掉 `DoRoomFloodFill` 的 O(面积) BFS 与旧房间 stale data 处理；但玩家频繁建墙/开门会改变连通性，静态标记无法反映气闸与“破墙泄压”的因果关系。
- **只做逐房间气体总量、不绑定热能** — 最强论据是少一层温度换算；但加热器、RTG、门漏热与氧气发生器需要温度/压力耦合，且 `GasConnection.Efficiency` 已预留从参数读取效率的接口。

## Consequences

- **收益**：环境计算量随房间数 R 而非格数 V 增长；`Room.Atmosphere` 让气闸压差、产氧、加热器、破墙泄压共享同一数据面；`Room.GetBoundaryTiles` 缓存把温度重建限制在边界格 × 10 邻；`RunNextFrame(RebuildMap)` 避免在 `FloodFillEnded` 回调里重入；`TemperatureValue` 统一 Kelvin 存储、多单位显示（`Assets/Scripts/Models/Area/TemperatureUnit.cs:19-81`）。
- **代价与已知上限**：房间内均匀，无法表达局部毒气云/热气上升/分层；`Room.ID => rooms.IndexOf(this)` 是 O(R) 且随房间增删重排（`Room.cs:34-40`），`TemperatureDiffusion` 以 ID 为矩阵下标、存档以 `RoomID` 引用，房间顺序变化会使扩散系数与房间引用错位（重访信号：读写档后温度行为异常或房间 ID 与气体不匹配）；`ActualFloodFill` 的 `ratio = TileCount/(sizeOfOldRoom-1)` 依赖“被家具占 1 格”的假设，多格/大门会分气偏差；`UpdateTemperature` 的重建条件 `RoomManager.Count != diffusion.Length`（`diffusion.Length = R²`）几乎恒真，导致每次固定频率都整表重建（`TemperatureDiffusion.cs:156-159`），是必须修复的性能缺陷；`MoveGasTo` 每次 `ChangeGas` 都 `UpdateTotalGas()` 全量求和与两遍字典循环是已知 HACK（`AtmosphereComponent.cs:249-267`）；只有 `EnclosesRoom` 家具与地板能围合房间，敞开的空瓦片直接连太空（`RoomManager.cs:543-551`），想要“无顶棚的露天探索区域”需要另建区域抽象。
- **重访信号**：房间数超过数千、需要同一房间内气体梯度、或需要多存档并发时，应把房间 ID 改为稳定自增 ID，把扩散矩阵改为邻接表（仅存非零房间对），并以 `GetLength(0)` 判定尺寸而非 `Length`。
