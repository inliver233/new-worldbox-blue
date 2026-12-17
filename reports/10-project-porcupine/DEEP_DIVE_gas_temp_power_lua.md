# 10-project-porcupine 专项深挖：房间/气密性 · 气体与内能守恒 · 温度扩散 · 电力/流体网络 · Lua/C# 双脚本与 Mod

> **文档定位**：主报告 `REPORT.md` 已对 Project Porcupine 做 14 章全景调研，`BUG_CATALOG.md` 已列出 30 条缺陷，`DEEP_DIVE_JOBS_AND_AI.md` 已深挖任务与 AI。本文是**子系统级追加深挖**，只聚焦五个相互耦合的环境/脚本子系统：① 房间泛洪与气密性；② 气体扩散与房间级气体/内能守恒；③ 温度扩散与热源；④ 电力/流体网络与家具连接（`PowerNetwork`/`FluidNetwork`/`Grid`/`PowerConnection`/`FluidConnection`/`GasConnection`/`Workshop`）；⑤ Lua Mod 与 MoonSharp + Mono.CSharp 双脚本运行时。目标是补齐主报告未展开的**逐行级逻辑、公式推导、缺陷放大分析、数据结构字段表与可迁移到自研 WorldBox-like 的施工清单**。
>
> **阅读范围（全部为仓库只读源码，真实 `路径:行号`）**：
> - 房间/气体/温度（`Assets/Scripts/Models/Area/`）：`RoomManager.cs`（557 行，全文）、`Room.cs`（266 行，全文）、`AtmosphereComponent.cs`（249 行，全文）、`TemperatureDiffusion.cs`（272 行，全文）、`RoomBehavior.cs`（504 行，全文）、`World.cs`（604 行，全文）、`WorldGenerator.cs`（324 行，全文）；
> - 瓦片/家具/组件（`Assets/Scripts/Models/Buildable/`）：`Tile.cs`（728 行，全文）、`Furniture.cs`（1447 行，精读构建/更新/删除/卸载段）、`FurnitureManager.cs`（236 行，全文）、`TileType.cs`（255 行，全文）、`Utility.cs`（716 行，全文）、`UtilityManager.cs`（163 行，全文）、`Components/GasConnection.cs`（139 行，全文）、`Components/PowerConnection.cs`（430 行，全文）、`Components/FluidConnection.cs`（326 行，全文）、`Components/BuildableComponent.cs`（411 行，全文）、`Components/Workshop.cs`（640 行，精读关键段）；
> - 网络（`Assets/Scripts/UtilityNetwork/`）：`Grid.cs`（345 行，全文）、`PowerNetwork.cs`（203 行，全文）、`FluidNetwork.cs`（186 行，全文）、`Connection.cs`（195 行，全文，已废弃遗留）、`IPluggable.cs`（64 行，全文）；
> - 脚本/Mod（`Assets/Scripts/Models/Functions/`、`Models/InputOutput/`、`Models/Events/`、`Models/Prototypes/`、`Utilities/`）：`Functions.cs`（154 行，全文）、`FunctionsManager.cs`（160 行，全文）、`LuaFunctions.cs`（160 行，全文）、`CSharpFunctions.cs`（296 行，全文）、`IFunctions.cs`、`Parameter.cs`（286 行，全文）、`EventAction.cs`（130 行，全文）、`ModsManager.cs`（245 行，全文）、`ModUtils.cs`、`PrototypeMap.cs`（191 行，全文）、`MathUtilities.cs`、`AtmosphereUtils.cs`（45 行，全文）、`TimeManager.cs`（359 行，全文）；
> - 数据与脚本（`Assets/StreamingAssets/`）：`LUA/Furniture.lua`（723 行，全文）、`LUA/RoomBehavior.lua`（70 行，全文）、`LUA/Need.lua`、`LUA/Overlay.lua`、`LUA/Tiles.lua`、`LUA/ConsoleCommands.lua`、`LUA/GameEvent.lua`、`LUA/Quest.lua`、`LUA/ScheduledEvent.lua`、`LUA/Utility.lua`、`Data/Furniture.xml`（1191 行，精读全部环境/能源相关条目）、`Data/Utility.xml`、`Data/RoomBehavior.xml`、`Data/Overlay.xml`、`Data/Need.xml`、`Data/Tiles.xml`、`Data/ConsoleCommands.xml`、`CSharp/CommandFunctions.cs`、`CSharp/OverlayFunctions.cs`、`CSharp/FurnitureFunctions.cs`、`WorldGen/default.xml`、`WorldGen/DefaultStartArea.sav`（节选）、`UI/DialogBoxes/`；
> - 测试（`Assets/Editor/UnitTests/`）：`AtmosphereComponentTest.cs`（217 行，全文）、`PowerGridTest.cs`（369 行，全文）、`PowerNetworkTest.cs`（196 行，全文）、`CSharpFunctionsTest.cs`（77 行，全文）、`LuaFunctionsTest.cs`（121 行，全文）、`FunctionsTest.cs`（全文）；
> - 控制器/UI 调用点：`WorldController.cs`（261 行，全文）、`SceneController.cs`（108 行，全文）、`GameController.cs`（107 行，全文）、`MainMenuController.cs`（全文）、`MouseOverRoomDetails.cs`（全文）、`CharacterAnimation.cs`（164 行，全文）、`BuildModeController.cs`（节选压力墙守卫段）、`OverlayMap.cs`（节选 `SetOverlay` 段）。
>
> 与主报告的边界：`REPORT.md` §3.2–3.4 已给出房间/气体/温度的高层摘要与少量公式，`BUG_CATALOG.md` #11/#13/#17/#23/#24/#30 已点名部分缺陷。本文对上述条目**逐行复核并给出完整推导、补充新发现**（下文标注「新」的是主报告/缺陷目录未收录的条目）。

---

## 1. 房间系统与气密性（RoomManager / Room / Tile / Furniture）

### 1.1 数据模型总览：Tile 引用 → Room 对象 → RoomManager 列表

房间不是独立的网格层，而是**每个 `Tile.Room` 持有的对象引用**（`Assets/Scripts/Models/Buildable/Tile.cs:70`：`public Room Room { get; set; }`），`World.FillTilesArray()` 把新世界所有格默认指向同一个 `RoomManager.OutsideRoom` 对象（`Assets/Scripts/Models/Area/World.cs:484`）。`RoomManager` 内部只有一个 `List<Room> rooms`，构造时先 `OutsideRoom = new Room()` 并 `rooms.Add(OutsideRoom)`（`Assets/Scripts/Models/Area/RoomManager.cs:25-34`），因此**室外房间恒为 `rooms[0]`，`ID == 0`**；`Room.ID` 并不是字段，而是每次访问时 `World.Current.RoomManager.GetRoomID(this)` → `rooms.IndexOf(room)` 的 O(n) 线性查找（`Assets/Scripts/Models/Area/Room.cs:32-38`、`RoomManager.cs:117-120`）。这一点在主报告已提示，但在本文后续讨论「存档 `RoomBehaviors` 用下标」「调试命令 `SetRoomGas(roomID)`」时是关键前提。

**`RoomManager` 的事件与订阅现状**（`RoomManager.cs:40-75`、`World.cs:448-450`）：
- `Adding`、`Added`、`Split`、`Joined`、`Removing`、`Removed` 六个 `Action<Room>` / `Action<Room,Room>` 事件；
- 全库唯一订阅者：`World.SetupWorld` 中 `RoomManager.Adding += (room) => roomGraph = null; RoomManager.Removing += (room) => roomGraph = null;`（`World.cs:448-450`），即房间增删只把 `world.roomGraph` 置空、等下次寻路惰性重建（`Path_AStar.cs:49-52`）；
- `Split`/`Joined`/`Added`/`Removed` **没有任何订阅者**（全库 grep 仅 `World.cs` 两处）。也就是说，**房间合并/拆分事件体系搭好了但未接线**——`TemperatureDiffusion` 并不听房间事件，它另走「封闭家具增删 → 脏标记」路径（见 §3.1）。迁移时这是很典型的「事件定义了但消费方缺失」坑，应在自研中明确"房间拓扑变更"是唯一真源事件，温度矩阵/房间图/警报都订阅它。

**`Room` 的字段**（`Assets/Scripts/Models/Area/Room.cs:17-61`，类标 `[MoonSharpUserData]` 供 Lua 访问）：

| 成员 | 类型 | 语义 | 备注/锚点 |
|---|---|---|---|
| `tiles` | `private List<Tile>` | 房间成员格 | 无 HashSet，`AssignTile` 用 `tiles.Contains` 线性查重（`Room.cs:82-95`） |
| `Atmosphere` | `AtmosphereComponent` | 房间气体与内能 | `Room.cs:51`，构造时 `new`（`:27`） |
| `RoomBehaviors` | `Dictionary<string, RoomBehavior>` | 如 airlock 房间行为 | `Room.cs:49`，key 为 `Type`（如 `"airlock"`） |
| `deltaGas` | `private Dictionary<string,string>` | **死字段** | 构造时初始化（`:20,28`），全文件再无读写，属遗留 |
| `ID` | `int`（只读属性） | `GetRoomID(this)` 列表下标 | `Room.cs:32-38`，O(n) 且随增删漂移 |
| `TileCount` | `int`（只读属性） | `tiles.Count` | `Room.cs:40-46` |
| `GetGasPressure()` | `float` | `IsOutsideRoom() ? 0 : TotalGas / TileCount` | `Room.cs:53-56`；**室外恒 0** |
| `GetGasPressure(string gasName)` | `float` | `IsOutsideRoom() ? 0 : 该气体量 / TileCount` | `Room.cs:58-61` |

**关键语义细节（新）**：`IsOutsideRoom()` 是**引用比较** `this == World.Current.RoomManager.OutsideRoom`（`Room.cs:121-124`），不是 ID/标志位。`GetGasPressure()` 对室外恒返回 `0`，**不论 `OutsideRoom.Atmosphere` 中是否真的存了气**。而 `OutsideRoom` 的 `Atmosphere` 是普通 `AtmosphereComponent`，`RoomManager.ToJson` 跳过它（`RoomManager.cs:411-416`），`RoomManager.FromJson` 反序列化存档的 `Rooms` 数组时新建 `Room` 依次 `Add`（`:424-432`），存档第 1 个房间成为 `rooms[1]`。但 `DefaultStartArea.sav` 里出现 `RoomID: -1` 的瓦片（`Assets/StreamingAssets/WorldGen/DefaultStartArea.sav:38` 等处），`Tile.FromJson` 执行 `Room = World.Current.RoomManager[-1]`（`Tile.cs:586`），`RoomManager` 索引器对越界返回 `null`（`RoomManager.cs:99-110`），**随后 `if (Room != null) Room.AssignTile(this);` 跳过**——于是这些瓦片的 `Room` 字段是 **`null`** 而不是 `OutsideRoom`（「新」：主报告仅说用 `-1` 表示，未点明反序列化后实际为 `null`）。后果是：
- `Tile.GetGasPressure(gas)` 在 `Room == null` 时走"取四邻中最低压力"的兜底（`Tile.cs:311-345`），并处理了 `North()`/`East()`/`South()`/`West()` 为 null 时的边界——注意 `North().Room != null` 在 `North()` 为 null 时会 NRE（地图边缘瓦片），实际因 `GetTileAt` 越界返回 null，`tile.North().Room` 直接空引用；这是边缘越界潜在 NRE（前提是有 `Room==null` 的边缘格，而 `ResizeWorld` 后四周正是 `OutsideRoom` 对象而非 null，所以按时序存档加载后才会触发）[推断]；
- `Tile.ToJson` 对 `Room == null` 写 `-1`（`Tile.cs:580`）；
- `RoomManager.EqualiseGasByTile` 的 `if (t.Room == null) continue;`（`RoomManager.cs:179-182`）**对 `Room==null` 的格直接跳过**，对 `OutsideRoom` 引用却不跳过（因 `OutsideRoom` 是非 null 对象），作者 TODO 写「跳过 null room（即 outside）… Verify that gas still leaks to the outside somehow」——实际两条路径语义不同，是 BUG_CATALOG #17 的根因（`DefaultStartArea.sav` 加载后恰好有大量 `Room==null` 的 `floor` 格可在室内墙旁"吞掉"泄漏），本文复核确认并补充：由于 `OutsideRoom.GetGasPressure()==0` 且 `OutsideRoom.TileCount==0`，一旦真的把 `OutsideRoom` 传入 `EqualizeRooms`（不跳过），`targetPressure = (g1+0)/(t1+0)`，`gasNeeded = (P1 - g1/t1)*t1 = 0`，**结果是不移动任何气体**——所以"泄漏到真空（室外）"的路径在数值上实际是无效的，详见 §2.3 推导。

### 1.2 房间泛洪 `ActualFloodFill`：算法、终止条件、气密判定

**入口**：`RoomManager.DoRoomFloodFill(Tile sourceTile, bool splitting, bool floodFillingOnTileChange = false)`（`RoomManager.cs:203-389`）。调用点：
1. `FurnitureManager.PlaceFurniture(Furniture prototype, Tile tile, bool doRoomFloodFill = true)`：成功后若 `doRoomFloodFill && furniture.RoomEnclosure` → `DoRoomFloodFill(furniture.Tile, true)`（第三参用默认 `false`），并 `jobQueue.ReevaluateReachability()`（`Assets/Scripts/Models/Buildable/FurnitureManager.cs:88-92`）；
2. `Furniture.Uninstall()` 与 `Furniture.Deconstruct()`：`if (RoomEnclosure) DoRoomFloodFill(Tile, false)`（`Assets/Scripts/Models/Buildable/Furniture.cs:924-927`、`:1029-1032`）；
3. `Tile.SetTileType(TileType newTileType, bool doRoomFloodFill = true)`：`splitting = (newTileType != TileType.Empty)`，然后 `DoRoomFloodFill(this, splitting, true)`（`Tile.cs:156-183`）；
4. 读档时 `Tile.FromJson` 调 `SetTileType(..., false)` **刻意跳过泛洪**（`Tile.cs:593`）；
5. DevConsole 命令 `FloodFillRoomAt(pos)` → `DoRoomFloodFill(t, false, false)`（`Assets/StreamingAssets/CSharp/CommandFunctions.cs:225-234`）。

**`DoRoomFloodFill` 的四条分支**（`RoomManager.cs:210-388`）：

| 条件 | 场景 | 行为 | 锚点 |
|---|---|---|---|
| `floodFillingOnTileChange && splitting` | 瓦片从 Empty/Floor 变为 Floor/Ladder（`SetTileType` 到非 Empty） | 保存 `sizeOfOldRoom = oldRoom.TileCount`；`Remove(oldRoom)`；对 `{sourceTile, sourceTile.Down()}` 两处分别 `ActualFloodFill(t, oldRoom, sizeOfOldRoom)`，每个非 null 结果触发 `Split(oldRoom, newRoom)`；若 `oldRoom` 非室外且仍有 `TileCount>0` 打错误日志；再 `Remove(oldRoom)`、`oldRoom.UnassignTile(sourceTile)` | `:213-262` |
| `floodFillingOnTileChange && !splitting` | 瓦片类型变为 `Empty`（拆地板/梯子） | 收集 `{sourceTile, sourceTile.Down()}` 当前所属的非室外房间并 `Remove`；若 `sourceTile.Down()` 是室外则 `sourceTile.Room.ReturnTilesToOutsideRoom()` 整房送室外；否则 `ActualFloodFill(sourceTile, oldRoom, sizeOfOldRoom)` 并触发 `Joined(r, newRoom)` | `:263-310` |
| `!floodFillingOnTileChange && splitting` | 在已有房间内放置 `RoomEnclosure` 家具 | 对 `sourceTile.GetNeighbours()`（4 邻）各自 `ActualFloodFill(t, oldRoom, sizeOfOldRoom)` 触发 `Split`；`sourceTile.Room = null` 后 `oldRoom.UnassignTile(sourceTile)`；移除 `oldRoom` | `:312-354` |
| `!floodFillingOnTileChange && !splitting` | 拆除 `RoomEnclosure` 家具 | 收集 `sourceTile.GetNeighbours()` 中所有非室外房间并 `Remove`；`ActualFloodFill(sourceTile, null, 0)`；对每个旧房间触发 `Joined(r, newRoom)` | `:355-388` |

> 注意第 3 分支 `sourceTile.Room = null; oldRoom.UnassignTile(sourceTile)`：`UnassignTile` 内部 `tile.Room = null`（`Room.cs:106`），故被放置的家具格 `Room==null`；`Tile.GetGasPressure` 对 `Room==null` 取邻格最小压力，`Tile.GetNearestRoom` 也兜底找邻/`Pathfinder.FindNearestRoom`（`Tile.cs:524-541`）。因此**墙/门/家具所在瓦片本身不属于任何房间**（除室外引用外），其气体压力来自"相邻房间中最低压者"[归纳]。

**`ActualFloodFill(Tile sourceTile, Room oldRoom, int sizeOfOldRoom)` 核心 BFS**（`RoomManager.cs:456-556`）：
1. `sourceTile==null` 直接返回 null（`：458-463`）；
2. `sourceTile.Room != oldRoom` → 返回 null（`:465-471`，已被分到别的"新房"说明方向不孤立）；
3. `sourceTile.Furniture != null && sourceTile.Furniture.RoomEnclosure` → 返回 null（`:473-478`，墙/门/气闸门/气泵/通风口/`astro_wall` 均带 `<EnclosesRooms>true</EnclosesRooms>`，读取于 `Furniture.cs:718-721`）；
4. 建 `newRoom = new Room()`、`Queue<Tile> tilesToCheck` 入队 `sourceTile`，`connectedToSpace=false`、`processedTiles=0`；
5. `while (tilesToCheck.Count>0)`：
   - 出队 `currentTile`，`processedTiles++`；
   - 若 `currentTile.Room != newRoom`：
     - 若 `currentTile.Room != null && !listOfOldRooms.Contains(currentTile.Room)` → 记入 `listOfOldRooms`，并立刻 `AtmosphereUtils.MovePercentageOfAtmosphere(currentTile.Room.Atmosphere, newRoom.Atmosphere, 1.0f)`（`:498-502`）——**把该格原属房间的 100% 气体搬到 `newRoom`**（注意：如果原房间被多次"扫到"，只搬第一次，因为 `listOfOldRooms` 去重；若此前同一个旧房间已经搬空过一次，第二次搬就是 0）；
     - `newRoom.AssignTile(currentTile)`（`Room.cs:80-96`：从原 `tile.Room.tiles` 移除、设 `tile.Room=newRoom`、加入自身列表）；
     - 取 `Tile[] neighbors = currentTile.GetNeighbours(false, true)` —— **四邻 + 垂直邻**（`Tile.cs:367-399`：`[0]=N, [1]=E, [2]=S, [3]=W, [8]=up, [9]=down`，`nullOkay=false` 时过滤 null 返回）；
     - 对每个 `neighborTile`：
       - **`neighborTile == null || neighborTile.HasClearLineToBottom()` → `connectedToSpace = true`**（不立即 break，循环继续把剩余瓦片也处理完，见 `:509-517` 注释"可以立刻结束但还要处理清理"——实际代码并没有 break，而是继续完整 BFS[新]：注释写"immediately end the flood fill (which would otherwise take ages)"但**没有 `break`**，只是在最后检查 `connectedToSpace` 并整房归还室外，所以对"大片连通室外区域"的 BFS 仍然是整片、耗时可能 O(整个室外连通域) 的！这是性能与注释不符的真实细节）；
       - 否则若 `neighborTile.Room != newRoom && (neighborTile.Furniture == null || neighborTile.Furniture.RoomEnclosure == false)` → 入队（`:522-526`，**穿墙条件**：只能穿过非封闭家具；普通家具不阻断；`RoomEnclosure==true` 阻断）；
6. 循环结束：若 `connectedToSpace` → `newRoom.ReturnTilesToOutsideRoom()`（把 `newRoom.tiles` 全部 `Room = OutsideRoom` 并 `Clear()`，`Room.cs:110-119`），返回 `null`；
7. 否则若 `oldRoom != null`（拆分路径）：`ratio = oldRoom.IsOutsideRoom() ? 0 : newRoom.TileCount / (sizeOfOldRoom - 1)`，`MovePercentageOfAtmosphere(oldRoom.Atmosphere, newRoom.Atmosphere, ratio)`（`:541-550`）；`sizeOfOldRoom - 1` 扣掉被家具占用的那格「防止气体丢失」——但**若 `sizeOfOldRoom == 1` 会除零**，且 `oldRoom` 在进入拆分分支前可能已被 `Remove(oldRoom)`，Room 对象仍可读 `Atmosphere`（引用没变），这正是作者 FIXME "requires using stale data" 的来源（`:222-224`、`:378-379`）；
8. `Add(newRoom)`（触发 `Adding` → `roomGraph=null`）并返回 `newRoom`。

**气密性判定的本质**（「新」：主报告说"仅当与通向底部空瓦片连通即漏气"，这里补全精确规则）：
- `HasClearLineToBottom()`（`Tile.cs:473-488`）：`type != TileType.Empty` → false；`Down()==null`（z+1 越界，即最底层）→ true；否则递归 `Down().HasClearLineToBottom()`。也就是说**一个格只要自己是 `Empty` 且从该格往下直到 z 底全是 `Empty`，就视为"直通太空"**。`Floor` 瓦片（`Tiles.xml` 里 `type="floor"`）不是 `Empty`，因此地板能挡住漏气；`Empty` 没有地板则漏气；
- 四邻+垂直邻中任一邻格为 `Empty`-直通底部即 `connectedToSpace=true`。**注意：这意味着垂直邻（Up/Down）也参与连通**——`GetNeighbours(false, true)` 含 `up/down`，且 `GetVerticalNeighbors` 的条件是：`tileup = GetTileAt(X,Y,Z-1)`，若 `tileup != null && tileup.Type == TileType.Empty` 则加 `up`；若 `Type == Empty` 则加 `down`（`Tile.cs:401-423`）。多 Z 层世界里，上一层是 Empty 空间即可连通到 Room 里；
- **对角不参与房间连通**（`diagOkay=false`），所以斜放墙之间的对角缝隙不算漏气（房间视角）；但 `Tile.IsEnterable`/寻路有独立的对角规则（`Tile.cs:437-471`）。

**值得注意的边界（新/复核）**：
- `ActualFloodFill` 开头判断 `sourceTile.Furniture != null && RoomEnclosure` → 返回 null，但 `GetNeighbours` 在 BFS 内部不检查 `neighborTile.Furniture.Width/Height`，`Tile.PlaceFurniture` 把大件家具（width*height>1）的引用写到 `t.Furniture` 上（`Tile.cs:219-226`），所以 2×2 的 `oxygen_generator` 若被误配 `RoomEnclosure` 会占据 4 格全部阻断——目前它没有 `EnclosesRooms`（`Furniture.xml:199-276`），安全；
- `DoRoomFloodFill` 在 `!floodFillingOnTileChange && splitting` 分支（放墙/门）只对 `sourceTile.GetNeighbours()` 四邻泛洪（`RoomManager.cs:322-333`），而 `floodFillingOnTileChange && splitting` 分支（地板变更）对 `{sourceTile, sourceTile.Down()}` 两处泛洪（`:232-243`）——前者不含 `Down()`；墙放在上层时，下层格可能仍是原 room（若上层地板阻挡了 z 连通？实际上 `GetNeighbours(false,true)` 的 down 邻把上下层连起来，所以下层通常已被包含在某个新房里，但放墙格本身 `sourceTile.Room=null` 后其 `Down()` 邻下一轮是否会被再泛洪？）——这里逻辑不对称，可能导致上层墙下方瓦片归属与预期不同[推断，未运行验证]；
- **空房间泄漏到室外的气体去向**：`ActualFloodFill` 中若 `connectedToSpace=true`，`newRoom` 的 `Atmosphere` 已被原瓦片房气体 `MovePercentageOfAtmosphere(...,1.0)` 灌满，随后 `ReturnTilesToOutsideRoom()` 只搬瓦片引用，**`newRoom.Atmosphere` 对象被直接丢弃**——也就是说当拆墙/拆地板打通到太空时，被泛洪区域原房间的那部分气体**直接消失（真空抽走）**，不进入 `OutsideRoom.Atmosphere`。这在太空主题（"漏气进太空")语义上说得通，但属于物理上的「销毁而非保留」，写自研文档要说清。此外：若拆的是室外连通的房间，`DoRoomFloodFill` 的 `!splitting` 分支在 `sourceTile.Down().Room.IsOutsideRoom()` 时直接 `ReturnTilesToOutsideRoom()`（`:292-296`），同样直接丢弃 `sourceTile.Room.Atmosphere` 而**不调用 `DestroyGas`**——只是对象引用被挪到 `OutsideRoom`，旧 `Room` 对象的一切数据（气体、内能、RoomBehaviors）被 `Remove` 后再无引用，`RoomBehaviors` 也没卸载回调[推断]。

### 1.3 墙 / 门 / 家具对气密与房间图的影响

**`RoomEnclosure`（XML `<EnclosesRooms>true</EnclosesRooms>`）是"是否封闭房间"的唯一字段**（`Furniture.cs:301-303`、`:718-721`）。全库带该字段的家具（`Assets/StreamingAssets/Data/Furniture.xml`）：
- `steel_wall`（`:10`）、`door`（`:53`）、`airlock_door`（`:117`）、`astro_wall`（`:1174`）、`air_pump`（`:895`）、`vent`（`:943`）。
- 不封闭但影响行走/气体的：`oxygen_generator`、`metal_smelter`、`heater`、`oxygen_compressor`、`fission_reactor` 等都不 `EnclosesRooms`；`door` 与 `airlock_door` 虽然 `EnclosesRooms=true`（阻断 BFS），但 `MovementCost=1`，所以 `IsExit()` 为真（`Furniture.cs:604-612`：`RoomEnclosure && MovementCost > 0f`），因此是**房间出口**而不是死墙；`air_pump`/`vent` 的 `MovementCost=0`（`Furniture.xml:892`、`:940`）→ `IsExit()` 假（不可穿越的封闭件）；`steel_wall` `MovementCost=0` → 同样不是出口。

**房间图（`Path_RoomGraph`）的构建依赖出口**：`Room.FindExits()` 遍历 `tiles` 的所有四邻瓦片（`tile.GetNeighbours()` 默认 `diagOkay=false, vertOkay=false`，`Tile.cs:367`），若邻居 `Furniture != null && Furniture.IsExit()` 则加入 exits（`Room.cs:126-146`）——注意它把**邻居格上的家具**记为"本房间的出口"；`Room.GetNeighbours()` 再遍历这些 exits 的 `GetNeighbours()` 找 `neighbor.Room != this && != null` 的房间（`Room.cs:148-174`），key 是 `Tile`、value 是邻近房间。因此**门所在格 `Room==null`**（被 `UnassignTile`），`FindExits` 从门格两侧的房间格都能看到门（`IsExit()==true`）；`Path_RoomGraph.GenerateEdgesByRoom` 把普通门边 cost=1、室外边 cost=10（`Path_RoomGraph.cs:57-118`）——这是"房间级最短路"图，主报告 §4.4 已讲，本文不重复。

**`air_pump`/`vent` 的气密与通风语义**：它们是 `RoomEnclosure`（阻断房间泛洪），通过 Lua `OnUpdate` 做房间间气体搬运（`AirPump_OnUpdate`、`Vent_OnUpdate`），`vent` 的 `thermal_diffusivity=1`（`Furniture.xml:964`）让它是唯一高导热封闭件；`steel_wall` 0.1、`door` 0.2、`airlock_door` 0.15，`astro_wall`/`air_pump` 未填 `thermal_diffusivity` → `wall.Parameters["thermal_diffusivity"].ToFloat(0)` 默认 **0**（`TemperatureDiffusion.cs:192`）！也就是说**小行星天然 `astro_wall` 与 `air_pump` 在当前数据下导热系数是 0（完全绝热）**[新：主报告未提 `astro_wall` 默认 0]，而 `door` 开度变化时的导热仍然是常量 0.2（只靠压力因子 `sqrt(P1)*sqrt(P2)` 调节，见 §3）。

**`RoomBehavior`（房间行为，如气闸）**：`Room.DesignateRoomBehavior(RoomBehavior objInstance)` 校验 `objInstance.IsValidRoom(this)`，`Control(this)`，再 `RoomBehaviors.Add(Type, instance)`（`Room.cs:197-220`）。`RoomBehavior.DefaultIsValidRoom` 要求 `room.TileCount >= requiredSize` 且遍历 `requiredFurniture`：把 `innerTiles.Union(borderTiles)` 合并后按 `Furniture.Type == requirement.type || HasTypeTag(requirement.typeTag)` 计数，不足 requirement.count 返回 false（`RoomBehavior.cs:422-443`）。`borderTiles` 来自 `Room.GetBorderingTiles()`——遍历房间内格子的四邻，凡是带 `RoomEnclosure` 的家具收集（`Room.cs:240-260`）——注意它收集的是**邻居格上的封闭家具**（比如门/墙），所以气闸要求"2 个 Pressure Door + 1 个 air_pump + Size≥3"（`RoomBehavior.xml:4-8`）就是在这个集合里数出来的；`Control(room)` 把匹配到的家具放进 `ControlledFurniture[key]` 并触发 `OnControl`（`RoomBehavior.cs:387-406`、`RoomBehavior.lua:14-31` `OnControl_Airlock` 设置压力门 `pressure_locked=true`、`airlock_controlled=true`，并给气泵设置 `out_direction` 与 `active=false`）。
- `RoomBehavior.Update(deltaTime)` 会触发 Lua `OnUpdate`（`RoomBehavior.cs:178-185`），但**全库无调用者**（BUG_CATALOG #6 已列，本文复核 grep `RoomBehavior` 只有创建/序列化/Dialog 等，无 Update 调用）——即气闸的 `OnUpdate` 事件流未接线；实际气闸只能靠 `IsEnterable_AirlockDoor` 在角色尝试进门时直接 `CallEventAction("PumpIn"/"PumpOut"/"PumpOff")` 驱动（`Furniture.lua:46-111`），因此**不进门的时刻气闸不泵气**——门是被动响应式，不是持续状态机[归纳]。
- `RoomBehavior.CallEventAction` 是 `[MoonSharpVisible(true)] private` 方法（`RoomBehavior.cs:416-420`），Lua 侧可直接调用；`UpdateOnChanged` 同样 `[MoonSharpVisible(true)] private`（`:450-457`），用于 `RoomBehavior.lua:18/29/43/58/69` 与 `Furniture.lua:453/460/472/592` 调用 `furniture.UpdateOnChanged(furniture)` / `pressureDoor.UpdateOnChanged(...)`——C# 侧 `UpdateOnChanged` 触发 `Changed` 事件，表现层 `FurnitureSpriteController.OnChanged` 刷新精灵（`Furniture.cs:1389-1396`）。`Furniture.UpdateOnChanged` 同样是 `[MoonSharpVisible(true)] private`。

### 1.4 房间泛洪的复杂度与坑（本节汇总）

1. **`ActualFloodFill` 每次创建新 `Room`**，含 `AtmosphereComponent`（内部 new `Dictionary`）与 `RoomBehaviors` 字典；拆分一次房间建 N 个；`oldRoom` 被 `Remove` 但对象继续被读取（`stale data` 作者 FIXME）——建议改为快照（`oldAtmosphere` 拷贝 + `oldTileCount`）后再 `Remove`；
2. **`connectedToSpace` 时不 `break`**（复核 `:509-517` 无 break）——对"从室内拆墙后整个连通到室外"的大区域，BFS 会遍历全连通域后才归还，实际开销可能 O(全场连通 Empty 域)，不是注释说的"立刻结束"[新]；若自研，建议在第一次触底标记后立即停止扩展（但需保留已入队瓦片清理），或先做"室外域预标记"（BFS 到边界则整房视为室外，不必遍历完）：其实 Room 清理只涉及已入队 `newRoom.tiles`，立刻 `break` 后 `ReturnTilesToOutsideRoom()` 也能正确归还已入队瓦片——因为不需要把剩余瓦片也归入 `newRoom`（它们本来就是 `OutsideRoom` 或旧房）。但注意：若 break 后不处理已入队但未出队的瓦片，它们仍 `Room == oldRoom`，而 `oldRoom` 也会被 `Remove`，旧对象残留引用——因此这些瓦片仍指向被移除的 Room 对象（`oldRoom` 从 `rooms` 列表移除但对象仍被 Tile 引用，直到再次泛洪）。当前完整 BFS 版本顺带把它们 `AssignTile` 到 `newRoom` 再一并 `ReturnTilesToOutsideRoom`，其实 `oldRoom` 的瓦片在 `Remove(oldRoom)` 之前已被 `AssignTile` 移走/清空了——这也解释了单测里 `oldRoom.TileCount > 0` 报错条件几乎不触发的原因。两步走风险都高，**正确做法是把"室外判定"独立成区域标签遍历（pre-pass）或每个房间维护"parents 到室外的连通标记"**；
3. **`EqualiseGasByTile` 跳过 `t.Room == null` 而非室外**（BUG #17 复核）——见 §2.3；
4. **`DoRoomFloodFill` 放家具时只泛洪 `sourceTile.GetNeighbours()`，而改瓦片类型时泛洪 `{sourceTile, sourceTile.Down()}`**——不对称[新]；`sourceTile.Down()` 若为 null（最底层 z=Depth-1）`DoRoomFloodFill` 在 `floodFillingOnTileChange` 分支用 `t != null` 判空（`:234`），但 `!floodFillingOnTileChange` 分支直接 `sourceTile.Down().Room`（`:292`）——底层的家具拆/放若 `Down()` 为 null 会 NRE（在 z=Depth-1 层放/拆 `RoomEnclosure` 家具时！）[新]——这是真实潜在崩溃点：`RoomManager.cs:292`：
   ```csharp
   if (sourceTile.Down() != null && sourceTile.Down().Room.IsOutsideRoom())
   ```
   实际该行有 `sourceTile.Down() != null` 判断，后面 `&&` 短路的 `sourceTile.Down().Room.IsOutsideRoom()` 若 `Down()` 非 null 但 `Room` 为 null（拆地板后下层未归属？）会 NRE——`Room` 在正常情况下不会 null（除家具格/读档 -1 格），但 `Down()` 若恰是家具格（其上放了墙/门）`Room==null` → NRE[新]。同理 `floodFillingOnTileChange && !splitting` 分支 `t != null && t.Room != null` 有判空（`:284`）更稳；
5. **`Room.ID` 列表下标漂移**：`RoomManager.Remove` 后 `rooms` 顺序变，`RoomBehaviors` 存档写的是 `Room.ID` 下标值（`RoomBehavior.ToJson` `RoomBehavior.cs:408-414`）；`BehaviorsFromJson` 用 `this[roomId].DesignateRoomBehavior(behavior.Clone())`（`RoomManager.cs:445-454`）——拆分/合并后如果存读，房间下标与存档不一致会错位到别的房间[主报告已提，复核确认]。此外 `RoomManager.FromJson` **没恢复 OutsideRoom 的引用**（存档 Rooms 数组无室外，室外固定 rooms[0]），但 `Tile.FromJson` 的 `RoomID=-1` 会得到 `null` 而不是 OutsideRoom（见 §1.1），导致读档后"室外格 Room 为 null"——`Room.GetGasPressure` 等对室外判断基于 `IsOutsideRoom()` 引用，`null.Room` 在 `Tile.GetGasPressure` 走兜底；`Room.HasRoomBehavior` 等不可用。**读档与新建世界（`FillTilesArray` 设 `OutsideRoom`）状态不一致**是结构级隐患[新/复核]；
6. **`RoomManager.Count` 包含 `OutsideRoom`**（`rooms.Count`，`RoomManager.cs:81-87`），`ActualFloodFill` 返回 null 的"室外连通"情况不 `Add`，所以 `rooms` 只含 0 号室外 + 真实室内房。但 `GetRoomID(OutsideRoom) == 0`、`GetRoomID(null) == -1`（`List.IndexOf` 对 null 返回 -1）——`Tile.ToJson` 对 `Room == null` 就写 -1，但对 `Room == OutsideRoom` 写 0，与 `DefaultStartArea.sav` 中 `RoomID:-1` 的语义一致（`-1 == null`，不是室外对象）。**所以存档里的 -1 任何时候都会被 `FromJson` 读成 `null` 而不是 `OutsideRoom`**——这是一个设计自洽性问题：除非读档后再次泛洪，否则室外瓦片 `Room` 永远 null；`RoomManager.FromJson` 之后没有重新泛洪（`World.ReadJson` 仅 `RoomManager.FromJson` + `TilesFromJson`，`World.cs:352-353`），所以 **读档后所有 -1 瓦片的 Room 恒为 null**，直到 `DoRoomFloodFill` 手工触发。带来的连带：`Tile.GetNeighbours`、`Room.FindExits` 等认为 `neighbor.Room==null` 就跳过，`Room.GetNeighbours` 遇 `neighbor.Room == null` continue（`Room.cs:160-163`）——**读档后房间图/临时路径图与新建世界的室外语义不一致**，某些门邻格若 `Room==null` 会被视为无邻接房间。迁移教训：**不要把"室外/无主"编码为同一个 -1**，或者读档必须把所有 -1 还原成 `OutsideRoom` 单例，并使用稳定的 `RoomId` 值类型。

---

## 2. 气体扩散与房间级气体/内能守恒（AtmosphereComponent / AtmosphereUtils / Room / RoomManager）

### 2.1 `AtmosphereComponent` 数据结构与守恒不变量

`AtmosphereComponent`（`Assets/Scripts/Models/Area/AtmosphereComponent.cs`，类 `[MoonSharpUserData]`）是整个环境模拟的原子单元，挂在每个 `Room.Atmosphere` 上（含 `OutsideRoom`）：

| 字段 | 类型 | 语义 | 单位/备注 | 锚点 |
|---|---|---|---|---|
| `gasses` | `private Dictionary<string, float>` | 气体名→**总量** | 键如 `"O2"`、`"N2"`；缺键视为 0 | `:21` |
| `TotalGas` | `float { get; private set; }` | 全部气体总量（缓存） | 每次 `ChangeGas` 同步增减；在键被移除时用 `TotalGas -= gasses[gasName]` 回退 | `:30`、`:232-249` |
| `ThermalEnergy` | `float { get; private set; }` | 内能（守恒量） | 单位≈"气体量×开尔文"；`T = ThermalEnergy / TotalGas` | `:32`、`:202-211` |

**不变量与推导**（`AtmosphereComponent.cs` 逐方法）：
- **`GetTemperature()`**：`TotalGas.IsZero() ? 0.0f : ThermalEnergy / TotalGas`（`:202-211`）；`IsZero` 是 `Math.Abs(value) < double.Epsilon`（`Utilities/MathUtilities.cs:59-62`），**`double.Epsilon` ≈ 4.94e-324，float 精度下等价于 `== 0`**（极小浮点不会被当零），所以真空房 T=0，而非真零残余也是极小值。注意该函数内部**重复求值两次** `TotalGas.IsZero() ? ...`、且在非法 NaN 时只打日志（`:204-210`）——性能小瑕疵；
- **`SetTemperature(T)`**：`ThermalEnergy = TotalGas * T`（`:217-220`）——不改变气体量；
- **`ChangeEnergy(amount)`**：`ThermalEnergy += Mathf.Max(-ThermalEnergy, amount)`（`:226-229`）——对负增量钳制到当前内能的相反数，确保内能不为负（但**若 amount 为负且绝对值超过内能，只减到 0 而不是比例扣减**；这会使"房间被抽真空但内能残留？不，内能归零"；混合场景下对温度的影响需注意：内能 0 但 TotalGas>0 ⇒ T=0K）；
- **`CreateGas(name, amount, T)`**：`if (amount<0 || temperature<0) logError; return;` 否则 `ChangeGas(name, amount)` 再 `ThermalEnergy += amount * T`（`:92-103`）。**注意调用方普遍传 `temperature=0.0f`**——`GasConnection`（`GasConnection.cs:100`）、`OxygenCompressor_OnUpdate`（`Furniture.lua:452`）都传 0 ——即新气体内能为 0（0 K），会**拉低房间温度**！这是一个隐藏的热力学坑[新/复核]：氧气发生器/氧气压缩机向房间注气会"制冷"（把平均温度往 0K 稀释），而 `GasConnection` TODO 写了"Implement gas networks as their own AtmosphereComponent so temperature is consistent"（`GasConnection.cs:99`），但本质是**所有产气调用都用 0K**。自研时应对注入气体传 `room.Atmosphere.GetTemperature()` 或"新气体温度=房间当前温度/设备工作温度"；
- **`DestroyGas(amount)`**：`amount = Mathf.Min(TotalGas, amount)`；遍历 `GetGasNames()` 对每种 `ChangeGas(gasName, -amount*GetGasFraction(gasName))`；`ThermalEnergy -= amount * GetTemperature()`（`:109-124`）。**浮点顺序问题**：`GetGasFraction` 是遍历时实时算的（分母 `TotalGas` 在每次 `ChangeGas` 后会变化！）——`foreach (var gasName in GetGasNames())` 拿到的是调用前的键数组，但循环体里 `GetGasFraction(gasName)` 用的是**已变化后的 `TotalGas`**（第一次 `ChangeGas` 减了该组分后 `TotalGas` 变小）→ 第二次组分的比例基于更小的分母，导致**销毁的气体总量少于 `amount`**（除非只剩一种气）！这是一个真实数值缺陷[新]：例如 `O2=1,N2=1, Total=2`，`DestroyGas(1)`：先 `O2: frac=1/2=0.5 → ChangeGas(O2,-0.5)` → Total=1.5；再 `N2: frac=GetGasAmount(N2)/GetGasFraction? 1/1.5=0.667 → ChangeGas(N2,-0.667)` → Total 最终 0.833（应 1.0）；`ThermalEnergy -= 1*T` 却按 1.0 扣，**总气量少销毁 0.167、内能多扣**，温度漂移。**修复**：先快照 `frac_i = g_i/TotalGasOld` 再逐个 `ChangeGas(-amount*frac_i)`。`DestroyGas(string gasName, amount)` 单气体版本无此问题（`:131-143`）；
- **`MoveGasTo(destination, amount)`**（通用混合）：`if (destination==null/amount<0/NaN) 打日志 return；amount = Mathf.Min(TotalGas, amount)；thermalDelta = amount * GetTemperature()；this.ThermalEnergy -= thermalDelta; destination.ThermalEnergy += thermalDelta；foreach (gasName in GetGasNames()) { partialAmount = amount * GetGasFraction(gasName); ChangeGas(-partialAmount); destination.ChangeGas(+partialAmount); }`（`:150-176`）。**同样有"遍历时 TotalGas 变化"问题**：`GetGasFraction` 在第一次 `ChangeGas` 后分母变小，后续气体搬走更多 → 源房 TotalGas 减少量 ≠ amount（且 `thermalDelta` 按 amount 算）；空源时 `TotalGas` 可能剩一点"幽灵"或 Key 提前移除。举例 `O2=1,N2=1, Total=2, move 2`：O2 frac=1/2→搬1→Total=1；N2 frac=1/1=1→搬1（实际 N2=1）→Total=0，恰好正确（因为 amount=Total）；但 `move 0.5`：O2 搬0.25→Total=1.75；N2 frac=1/1.75=0.571→搬0.286→Total=1.464，应搬0.5实际搬0.536，**搬运量多了 7%**（多搬走=总量守恒破坏，因两房总量一加一减，源少 0.536，目的多 0.536，总守恒仍成立！**气体总量守恒**维持，但**组分比例不一致**：源房 N2 比例被多扣，目的房 N2 被多加 → 两个房间的温度、配比都失真）。且由于 `ChangeGas` 里 `if (gasses[gasName] <= -amount)` 在把键删掉前只扣到恰好 0，不会负；但 `TotalGas` 会累计误差。**修复**：先对 `gasNames` 快照各自的 `partialAmount = amount * gasName / TotalGas_old`，再逐项 `ChangeGas`；
- **`MoveGasTo(destination, gasName, amount)`**（单一气体）：`amount=min(GetGasAmount(gasName), amount)`；`thermalDelta=amount*GetTemperature()`（用**源房整体温度**）→ 减源加目的内能 → `ChangeGas(gasName, -amount)` / `+amount`（`:178-194`）。语义：抽某一种气时，带走的内能按源房当前混合温度算（即"理想混合气体"，合理）；
- **`ChangeGas(name, amount)`**：若不存在键则先 `gasses[gasName]=0`；若 `gasses[gasName] <= -amount` → `TotalGas -= gasses[gasName]; gasses.Remove(gasName);`（**把剩余量从 TotalGas 中剔掉**，余额视为 0；但如果 amount 超过余量，**并未把多扣部分归还**，即超额部分被静默丢弃，TotalGas 不变——`gasses[gasName]` 的正确余额是 0 且已移除）；否则 `TotalGas += amount; gasses[gasName] += amount;`（`:232-249`）。**坑**：`TotalGas` 是增量维护的缓存，`gasses` 与 `TotalGas` 理论上应始终一致，但 `SetGas` 走 `delta = value - GetGasAmount` 再 `ChangeGas`（`:78-84`），`MoveGasTo` 遇到"键不存在"时会 `gasses[gasName]=0` 后 `gasses[gasName] <= -amount` 分支：`0 <= -amount` 对 amount>0 为假→走 else `TotalGas += amount; gasses[gasName] += amount`（新值 = amount，但值应为 0+amount=amount）OK；但 `SetGas` 到 0 时 `delta = -existing`，`existing <= -delta` 即 `existing <= existing` 真→移除键，TotalGas 减去 existing，正确；
- **`GetGasFraction(name)`**：`TotalGas > 0 ? GetGasAmount(name)/TotalGas : 0`（`:59-62`）；
- **`GetGasNames()`**：`gasses.Keys.ToArray()`（`:68-71`）——每次分配新数组，调用频繁的场景（UI/Overlay/每帧）有 GC 压力；Lua `Overlay.lua` 的 `oxygenValueAt` 直接访问 `room.GetGasAmount("O2")`（`Overlay.lua:14-24`）——**注意**：`GetGasAmount` 在 `AtmosphereComponent` 上，而 `Overlay.lua` 写的是 `room.GetGasAmount("O2")`，**`Room` 类并没有 `GetGasAmount` 方法**（只有 `GetGasPressure` 与 `Atmosphere` 属性）→ Lua 调 `room.GetGasAmount` 会报 null/不存在，返回 0[新：复核 `Room.cs` 确无 `GetGasAmount` 方法，只有 `GetGasPressure`；`Overlay.lua:21` 的 `room.GetGasAmount("O2")` 是一个潜在 Lua 运行时错误，被 `OverlayMap.valueAt` 的 `CastToNumber` null 检查吞掉返回 0]。应改为 `room.Atmosphere.GetGasAmount("O2")` 或 `room.GetGasPressure("O2")`；
- **`MoveGasTo` 的 `thermalDelta` 与 `ChangeGas` 超额**：若 `amount` 在 `GetGasNames` 循环期间分母变化导致 `partialAmount` 超过该气体现有量，`ChangeGas` 的 `<= -amount` 分支会移除键并 `TotalGas -= gasses[gasName]`（扣掉真实余量），**而不是扣 `-amount`**，所以本次移动的组分总量 < 名义；`destination` 却 `+= partialAmount`（全额加）→ **两房总量之和增加**（守恒被破坏！）[新]：即当 `partialAmount > 源该气体量` 时，源只被扣实际余量、目的加全额 → **凭空多出气体**。虽然通常是"TotalGas 未变但组分比被改变"导致 partialAmount 与源余量错位，具体触发需要 `GetGasFraction` 变大（分母变小），正是上述顺序 bug 的触发方式。**结论：当前 `MoveGasTo`/`DestroyGas` 遍历中实时用 `GetGasFraction` 是守恒破坏源，必须快照**。这也意味着 `AtmosphereComponentTest`（`Assets/Editor/UnitTests/Models/Area/AtmosphereComponentTest.cs`）只测单气体 `"gas"`，**完全没有覆盖多组分混合**，所以测试没抓出来[新/复核]；
- **`SetGas`**：`delta = value - GetGasAmount(name); ThermalEnergy += delta * GetTemperature(); ChangeGas(name, delta);`（`:78-84`）——`delta<0` 时 `ChangeGas` 到 0 为止可能超过实际量（`SetGas(name, 0)` 时 `delta=-existing`，`ChangeGas` 里的分支 `existing <= existing` 真 → `TotalGas -= existing; remove`，正确）；`SetGas` 让 `TotalGas` 可能临时的 `gasses[name]` 负转正？不，`existing <= -delta` 恰等号走移除分支；**热量**按 `delta * 当前温度` 维护；如果设置温度不变语义正确（README 注释"Temperature will stay constant."，`:73-77`）。

**`AtmosphereComponent` 的序列化**：`Room.ToJson` 写 `{气体名: 总量}` 的扁平 `JObject`（`Room.cs:176-185`），`Room.FromJson` 遍历 `SetGas(k, v)`（`:187-195`）——**不保存温度/内能！** 这是重要缺口[新]：存档只存每种气体的**总量**，`ThermalEnergy` 丢失 → 读档后所有房间 `ThermalEnergy=0` → `GetTemperature()` 除 `TotalGas` = **0 K**（若 TotalGas>0），新世界 `DefaultStartArea.sav` 里也确实没有任何温度字段（`DefaultStartArea.sav:5-31` 只有 `O2`/`N2`）。也就是说**读档后温度系统归零**；存档里的 `Room` 没有 `ThermalEnergy`；`World.ToJson` 也没有别的温度输出（`World.cs:308-329` 列出字段无 temperature）。这是"温度系统半成品"的直接证据；自研必须在房间存档里保存 `ThermalEnergy` 或温度。

### 2.2 房间压力与温度推导规则

- **压力定义**：`Room.GetGasPressure()` = `TotalGas / TileCount`（`Room.cs:53-56`）；单气体 `GetGasPressure(gasName)` = `Atmosphere.GetGasAmount(gas) / TileCount`（`:58-61`）。
- **单位**：`DefaultStartArea.sav` 里第一个房间 `O2:2.6, N2:10.4`（总和 13.0），结合房间瓦片数可反推压力 ≈ 0.2/0.8 atm 标准混合（`ConsoleCommands.xml` 的 `FillRoomWithAir` 也设置 `O2=0.2*TileCount, N2=0.8*TileCount`，`CommandFunctions.cs:353-364`）。所以「压力」= 每瓦片气体量（接近 atm 的 1/1 归一）；`Need.lua:8` 用 `GetGasPressure("O2") < 0.15` 判断缺氧；`CharacterAnimation.cs:92-97` 用 `>= 0.15` 决定摘头盔 → **0.15 是 O2 压力阈值**（与 `Need.xml` 的 `oxygen` 默认无关，`Need.lua` 硬编码 0.15）；UI `MouseOverRoomDetails` 显示为 `{gas}: {pressure:0.000} atm ({fraction*100:0.0}%)`（`MouseOverRoomDetails.cs:31-34`）——备注中的 "atm" 其实只是每格总量，非真实分压（分压应除总压；这里两个数各自是 amount/TileCount 与占比）。
- **`Room.GetGasPressure()` 对 `OutsideRoom` 恒 0**，因此任何 `EqualizeRooms` 遇室外都被视为 0 压库；而 `Tile.GetGasPressure(gas)` 对 `Room==null`（墙/读档格）取四邻最低压力（见 §1.1）。

### 2.3 房间间气体交换：`AtmosphereUtils.EqualizeRooms` / `EqualiseGasByTile`（泄漏、门、通风口）

**`EqualiseGasByTile(Tile tile, float leakFactor)`**（`RoomManager.cs:171-194`）：
```csharp
HashSet<Room> roomsDone = new HashSet<Room>();
foreach (Tile t in tile.GetNeighbours())          // 四邻（默认 diagOkay=false, vertOkay=false）
{
    if (t.Room == null) continue;                 // 跳过 null（注释自称 outside）
    if (!roomsDone.Contains(t.Room))
    {
        foreach (Room r in roomsDone)
            AtmosphereUtils.EqualizeRooms(t.Room, r, leakFactor);
        roomsDone.Add(t.Room);
    }
}
```
- 作用：从某个瓦片（通常是门/通风口家具所在格，`Room==null` 或被放在房间边缘格）看它的四邻房间，把「不同房间两两配对」做气体均压；如果 tile 的四邻属于 k 个不同房间，做 C(k,2) 次 `EqualizeRooms`；
- **`leakFactor` 语义**：注释叫"leaky"，但传下去是 `maxGasToMove`（`AtmosphereUtils.cs:16` 参数名 `maxGasToMove`）——**是上限量，不是比率**。调用方：
  - `OnUpdate_Leak_Door`：`furniture.Tile.EqualiseGas(deltaTime * 10.0 * (openness + 0.1))`（`Furniture.lua:124-126`）——门全关也恒漏 `deltaTime*1.0` 的"气体量"（0.1 因子+10），全开 `deltaTime*11.0`；
  - `OnUpdate_Leak_Airlock`：`deltaTime * 10.0 * openness`（`Furniture.lua:128-130`）——气闸门完全关闭 0 漏；
  - `Vent_OnUpdate`：`deltaTime * gas_throughput * openness`（`Furniture.lua:560-563`）——默认 `gas_throughput=0.5, openness=1` → 每秒 0.5；
  - 这些是 **slow update**（默认每 10 帧轮一次，累计 deltaTime，见 `TimeManager.cs:232-241`），所以实际每 ~10 帧调一次，`deltaTime` 是累计的 10 帧时间（`~0.17s` 正常速度）——等式里 `deltaTime` 已经是累计值。
- **`AtmosphereUtils.EqualizeRooms(room1, room2, maxGasToMove)`**（`AtmosphereUtils.cs:16-35`）：
  ```csharp
  if (room1.GetGasPressure() >= room2.GetGasPressure() || room2.IsOutsideRoom())
      { high = room1; low = room2; }
  else { high = room2; low = room1; }
  float targetPressure = (room1.Atmo.GetGasAmount() + room2.Atmo.GetGasAmount()) / (room1.TileCount + room2.TileCount);
  float gasNeededForTargetPressure = (high.GetGasPressure() - targetPressure) * high.TileCount;
  float gasMoved = Mathf.Min(maxGasToMove, gasNeededForTargetPressure);
  high.Atmosphere.MoveGasTo(low.Atmosphere, gasMoved);
  ```
  - 推导：`targetPressure = (g1+g2)/(t1+t2)`；只从高压房搬出到两房压力的加权平衡点；
  - **关键缺陷 1**：若 `low` 是 `OutsideRoom`，`room2.TileCount` 是 `OutsideRoom.tiles.Count`。**`OutsideRoom` 从不执行 `AssignTile`**（`ReturnTilesToOutsideRoom` 是把 `tiles[i].Room = OutsideRoom` 但**不往 `OutsideRoom.tiles` 里加**，`Room.cs:110-119`；`FillTilesArray` 也是直接 `Room = OutsideRoom` 而不 `AssignTile`，`World.cs:484`）→ **`OutsideRoom.TileCount == 0` 恒成立**[新/复核：`AssignTile` 从不被 `OutsideRoom` 调用；只有 `FillTilesArray`/`ReturnTilesToOutsideRoom`/`FromJson(Tile)` 直接设 `Room`]。
    - 于是 `targetPressure = (g1 + g_out)/(t1 + 0)`，而 `g_out` 一般为 0（因为室外房气体未保存也未收到泄漏——见下）；`gasNeededForTargetPressure = (P_high - targetPressure) * t_high`。由于 `high` 必须是 `room1` 当 `room2.IsOutsideRoom()`（条件 `room2.IsOutsideRoom()` 强制 high=room1、low=room2），此时 `g_high/t_high = P1 = P_high`，`targetPressure = (g1 + 0)/(t1+0) = P1 = P_high` → `gasNeeded = 0` → **`gasMoved = min(maxGasToMove, 0) = 0`**！**所以通过室外房泄漏在数值上永远搬 0 气体**（不是爆炸也不是丢气，而是**死路径**）。如果 `g_out>0`（比如 `OutsideRoom.Atmosphere` 被别的调用灌了气），则 `targetPressure > P_high` 可能有负 `gasNeeded` → `Mathf.Min(maxGasToMove, 负数) = 负数` → `MoveGasTo(neg)` 被 `amount<0` 的日志拒绝并 return（`AtmosphereComponent.cs:158-162`）→ 仍不搬。**结论：室外泄漏逻辑实际是 no-op**[新：比 BUG_CATALOG #17 的"可能除零"更精确——不会除零（t1+0>0），而是恒搬 0；但若两房都有 `TileCount==0` 的空房（`newRoom` 临时未 `AssignTile` 就调用）才会 0/0=NaN]；
    - 如果 `room1` 是室外、`room2` 室内：`room1.GetGasPressure()=0 >= room2.GetGasPressure()?` 若室内压力>0 则 false；`room2.IsOutsideRoom()` false → 走 else → high=room2（室内），low=room1（室外），targetPressure 同上 `(g_out + g2)/(0 + t2)=g2/t2=P2` → gasNeeded = 0 → 仍 no-op。即无论室外是 room1 还是 room2，`EqualizeRooms` 对室外恒不搬运[验证]；
  - **关键缺陷 2（新）**：`EqualizeRooms` 没有 `gasMoved` 不能为负的保护（已被 `MoveGasTo` 的负值日志拦住），且 `targetPressure` 用 `room1.Atmosphere.GetGasAmount() + room2...` 而不是 `high/low` 的量——同义；
  - **关键缺陷 3（性能/语义）**：`EqualiseGasByTile` 中若四邻只有 1 个房间，`roomsDone` 循环一次后仅 `Add` 无 `EqualizeRooms` 调用——门放在室外边上时另一侧是 `OutsideRoom` 引用，会选它但被 `IsOutsideRoom` 分支 0 搬运；若四邻包含两个以上房间（比如门在房间夹层、或 `tile.Room==null` 的家具格左右上下各一个房间），会做多对 `(t.Room, r)` 配对——**但配对只在 `roomsDone` 内两两，不是与"另一侧"**？实际 `foreach (Room r in roomsDone) EqualizeRooms(t.Room, r, ...)`，`t.Room` 是当前新遇到的那个房间，`r` 是之前已遇到的所有房间——正确穷举 C(k,2) 对；
  - **关键缺陷 4（新）**：`EqualiseGasByTile` 没有过滤"自身房间"——如果 `tile`（如门所在格）`Room != null` 且其四邻也同房间，`t.Room == r` 会 `EqualizeRooms(room, room)`：`targetPressure=(g+g)/(t+t)=g/t=P`；`gasNeeded=(P-P)*t=0`→ 安全（但白算）；真实情况是门格 `Room==null`（被 `UnassignTile`），所以 `t.Room` 是门四邻的房间；`GetNeighbours()` 默认不含对角与垂直——**门对上下层（Z 方向）不漏气**，只对同层四邻漏气；而 `ActualFloodFill` 连通用 `vertOkay=true`——两者对"垂直连通"处理不一致（多 Z 层场景里，上下楼的通风/泄漏不会被 `EqualiseGasByTile` 处理，除非有专门的气泵）[新]；
  - **关键缺陷 5**：`leakFactor` 名字误导（应为 `maxGasPerLeak`），且 `OnUpdate_Leak_Door` 中 `(openness + 0.1)` 意味着门关着也漏（系数 10×0.1=1 每秒，与通风口默认 0.5 同量级）；`OnUpdate_Leak_Door`/`OnUpdate_Leak_Airlock`/`Vent_OnUpdate` 都是 **slow updatable 的 `OnUpdate`**，与 `Furniture.FixedFrequencyUpdate` 的调用时机和 dt 见 §4。
- **`MovePercentageOfAtmosphere(source, dest, ratio)`**（`AtmosphereUtils.cs:37-45`）：越界 `ratio<0 || ratio>1` 只打日志（不 clamp），随后 `source.MoveGasTo(dest, ratio * source.GetGasAmount())`；`ratio>1` 会搬 `ratio*Total` 被 `MoveGasTo` 内部 `Mathf.Min(TotalGas, amount)` 截到 TotalGas（搬空），但日志先警告；`ratio=1` 搬空。**用于**：① 拆分房间按占比分气（`RoomManager.cs:547-549`，`ratio = newRoom.TileCount/(sizeOfOldRoom-1)`）；② 泛洪时把旧房间气体整包搬给 `newRoom` 用的 `1.0f`（`RoomManager.cs:501`）——但 `1.0f` 会把旧房搬空！问题：拆分房间时 `DoRoomFloodFill` 先 `Remove(oldRoom)`，然后对四邻逐个 `ActualFloodFill(t, oldRoom, sizeOfOldRoom)`；第一个方向泛洪时 `currentTile.Room` 是 `oldRoom` → `MovePercentageOfAtmosphere(oldRoom.Atmosphere, newRoom1.Atmosphere, 1.0)`，把 `oldRoom.Atmosphere` **搬空**；随后同一轮 BFS 后续瓦片若也属 `oldRoom`，`listOfOldRooms` 去重后不会再搬；BFS 结束后又执行 `ratio = newRoom1.TileCount/(sizeOfOldRoom-1)` 从 `oldRoom.Atmosphere` 搬 `ratio*剩余(0)` = 0！**也就是说：** 拆分第一块房间时 `step 5` 的 `1.0f` 搬走了全部旧房气体，然后 `step 7` 的按比例分配变成 0；第二个/第三个方向的新房间在 `step 5` 时 `currentTile.Room` 是 `oldRoom` 但 `listOfOldRooms` 已经含 `oldRoom`（`step` 中每次 `ActualFloodFill` 调用是新局部 `listOfOldRooms`！）——**注意 `listOfOldRooms` 是 `ActualFloodFill` 的局部变量**，每个新房间各有一份；第二个 `ActualFloodFill` 时既有 `currentTile.Room` 可能仍是 `oldRoom`（因为第一个 BFS 已经把瓦片 `AssignTile` 到 `newRoom1` 了！）——所以第二个方向若其瓦片已被 `newRoom1` 吃掉，`currentTile.Room != oldRoom` → 函数开头 `sourceTile.Room != oldRoom` 直接返回 null，不会再拆；如果确实被墙隔成独立块（真正拆分），第二块的瓦片仍是 `oldRoom` → `step 5` 又触发 `MovePercentageOfAtmosphere(oldRoom, newRoom2, 1.0)`，但 `oldRoom.Atmosphere` 已被第一块搬空 → 搬 0；随后 `step 7` 也是 0 → **第二块及以后的新房间全部得到 0 气体**！**这是一个重大守恒/分配 bug**[新]，主报告只说"按占比搬运"，未推演到「多块拆分时除第一块外全为 0」的惨状。仔细复核代码时序：`ActualFloodFill` 的 BFS 第 5 步对每个首次见到的 `currentTile.Room`（!=null 且不在 `listOfOldRooms`）搬 100%；对同一 `oldRoom` 仅搬一次（在同一次 `ActualFloodFill` 的 `listOfOldRooms` 集合内去重）；但跨多次 `ActualFloodFill` 不会持有已搬空的标记，`oldRoom.Atmosphere.TotalGas` 已是 0，所以第 2 块搬 0。**正确设计**：拆分前先拷贝 `oldRoom.Atmosphere` 快照，每个新房间在 `ActualFloodFill` 结束后按 `newRoom.TileCount * oldTotal/(sizeOfOldRoom-1)` 从快照分配——或者把 `MovePercentageOfAtmosphere(1.0f)` 改为**不搬**，只依赖 step 7。**也就是说 step 5 的 `1.0f` 搬运 + step 7 的 ratio 搬运是重复叠加，而 step 5 抢先搬空后 step 7 永远为 0；对单块拆分（只生成一个新房）结果恰好等于"全搬"而不是按比例（因为旧房就是新房，没有其他块要分）**。这解释了为什么默认存档/简单场景没暴露——拆成 1 块时全搬是正确结果，拆成 2 块以上就错。**这是本文最重要新发现之一**，对自研"拆墙分气守恒"有直接警示：必须**先快照总量，再按格数比例分配，且对每个新房间独立做**；
  - 顺带：`ReturnTilesToOutsideRoom` 后 `newRoom.Atmosphere` 被丢弃（见 §1.2），所以拆墙通向室外时那块区域原气体全灭，符合"泄漏"语义但**不是 `DestroyGas`**，温度内能一起消失。

### 2.4 气体产生/消耗：`GasConnection` 与 Lua 设备

**`GasConnection` 组件**（`Assets/Scripts/Models/Buildable/Components/GasConnection.cs`，`[BuildableComponentName("GasConnection")]`，`RequiresSlowUpdate => true`）：

| 成员 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `Provides` | `List<GasInfo>` | 持续产/耗气体列表 | `:33-35` |
| `Requires` | `List<GasInfo>` | 运行所需气体区间（`CanFunction` 判定） | `:37-39` |
| `Efficiency` | `SourceDataInfo` | 效率来源（`value`/`fromParameter`/`fromFunction`） | `:41-43` |
| `GasInfo.Gas` | `string` | 气体名 | `:121-122` |
| `GasInfo.Rate` | `float` | 每秒产量（负=消耗） | `:124-125` |
| `GasInfo.MinLimit` / `MaxLimit` | `float` | 允许区间（压力） | `:127-131` |

- `CanFunction()`：若 `Requires` 非空，取 `room = ParentFurniture.Tile.Room`（**若 `Room==null` 会 NRE**，但产气家具不在墙格一般非 null），对每个 req 判 `room.GetGasPressure(reqGas.Gas)` 是否在 `[MinLimit, MaxLimit]` 外 → false（`:58-78`）；
- `FixedFrequencyUpdate(deltaTime)`：`efficiency = Efficiency != null ? RetrieveFloatFor(Efficiency, ParentFurniture) : 1f`；取 `room`；对 `Provides` 每个 `provGas`：`cur = room.GetGasPressure(provGas.Gas)`；若 `(Rate>0 && cur<MaxLimit) || (Rate<0 && cur>MinLimit)` → `room.Atmosphere.CreateGas(provGas.Gas, provGas.Rate * deltaTime, 0.0f)`（`:80-104`）；
- **缺陷（新/复核）**：① 消耗路径 `Rate<0` 用 `CreateGas(... rate*dt)` 传负 amount → `CreateGas` 检查 `amount<0` 直接日志 return，**消耗永远不生效**！应调用 `DestroyGas`——BUG_CATALOG #24 只提了"无上限/舍入"，这里补充：**负 Rate 提供能力未实现**；② `CreateGas` 传温 0.0f 导致降温（详见 §2.1）；③ TODO 自认没有气体网络（气体直接注入所在房间，房间级）；④ `MaxLimit` 默认 1（`GasInfo()` 构造 `:115-119`），XML 的 `oxygen_generator` `O2 rate=0.032 maxLimit=0.2`、`N2 rate=0.128 maxLimit=0.8`（`Furniture.xml:269-270`）→ 总产率 0.16/s 模拟 20/80 空气；效率取自 `pow_efficiency`（`Furniture.xml:271` `<Efficiency fromParameter="pow_efficiency" />`）——注意 `RetrieveFloatFor` 对 `fromParameter` 返回 `furniture.Parameters[fromParameter].ToFloat()`（`BuildableComponent.cs:295-298`），而 `pow_efficiency` 默认 1f（`PowerConnection.Initialize` `:369` 设 `Efficiency=1f`），断电时 `pow_is_running=false` 会先被 `Furniture.FixedFrequencyUpdate` 的 `canFunction` 门控（PowerConnection 的 `CanFunction` 对消费者返回 `HasPower`/`GetEfficiency>0`，`PowerConnection.cs:250-274`），所以断电时 `OnUpdate` 与组件更新都被跳过（`Furniture.cs:535-545` 提前 return），产气停；
- **`metal_smelter`** 有 `GasConnection.Requires O2 minLimit=0.1`（`Furniture.xml:613-615`）→ 缺氧时 `CanFunction` false → 整台机器 `IsOperating=false`、`Jobs.PauseAll()`（`Furniture.cs:533-545`）——这是**气体影响生产**的唯一游戏内链路；
- **Lua `OxygenCompressor_OnUpdate`**（`Furniture.lua:443-465`）：取 `room = furniture.Tile.Room`；`pressure = room.GetGasPressure("O2")`；`gasAmount = flow_rate * deltaTime`（默认 0.1）；若 `pressure < give_threshold(0.005)` 且 `gas_content>0` → `room.Atmosphere.CreateGas("O2", gasAmount / room.TileCount, 0.0)`；若 `pressure > take_threshold(0.01)` 且 `gas_content < max_gas_content(5)` → `room.Atmosphere.DestroyGas("O2", gasAmount / room.TileCount)`（`:452`、`:459`）；`OnPowerOff` 失电时把 `gas_content` 砍半（`:467-475`）。**注意**：`CreateGas` 传的是 `gasAmount / TileCount`（正确把"总量"换算成"房间总量"），传温 0 降温坑同前；`DestroyGas` 单气体版正确。`oxygen_compressor` 在 `Furniture.xml` 中没有 `PowerConnection` 组件（查 `Furniture.xml:798-848` 只有 OnUpdate/OnPowerOff 与 Params，无 `<Component type="PowerConnection">`）→ 它永远 `IsOperating=true`，`OnPowerOff` 实际永不触发[新：复核 XML 无 PowerConnection]。这又是"半成品设备"。
- **`heater`/`rtg` 产热**走 `TemperatureDiffusion.RegisterSinkOrSource`（见 §3.2），**`heater` 没有供电时仍产热吗？** `Heater_InstallAction` 在 `OnInstall` 注册温度源（`Furniture.lua:430-433`），但 `heater` 只有 `PowerConnection.Requires rate=4`（`Furniture.xml:705-707`），`TemperatureDiffusion.GenerateHeatFromFurniture` 只遍历 `sinksAndSources` 不看家具 `IsOperating`/供电（`TemperatureDiffusion.cs:235-238`、`:255-271`）→ ** heaters 断电也持续放热**！[新]（`rtg` 没有 PowerConnection 的 Requires，自发电 2，`Furniture.xml:1131-1133`，但同样不受供电状态影响）；同样因 `sinksAndSources` 只在 `OnInstall`/`OnUninstall` 增删，家具被 `Deconstruct` 也会触发 `OnUninstall`（`Furniture.Deconstruct` `:1007` 触发 `OnUninstall`）→ 会注销；但**若家具被直接 `Tile.UnplaceFurniture` 之外路径销毁/读档重建**，列表可能残留悬空引用（`DeregisterSinkOrSource` 只 `List.Remove` 按引用，`TemperatureDiffusion.cs:60-67`；读档 `Resize` 时 `sinksAndSources = new List<Furniture>()` 清空（`:125-129`），但 **`OnInstall` 在读档重建家具时是否触发？** 读档 `FurnitureManager.FromJson` → `PlaceFurniture(..., false, rotation)`（`FurnitureManager.cs:218`）→ `Furniture.PlaceInstance` → `furn.EventActions.Trigger("OnInstall", furnObj)`（`Furniture.cs:480`）→ 会调 `Heater_InstallAction` → 注册到**此时 `World.Current.temperature`**——但 `World.ReadJson` 的顺序是 `RoomManager.FromJson` → `TilesFromJson` → `InventoryManager.FromJson` → `FurnitureManager.FromJson`（`World.cs:352-355`），`temperature` 何时创建？`World.SetupWorld` 里 `temperature = new TemperatureDiffusion()` 在 `World(width,height,depth)` 构造中（`World.cs:464`），但 `World.ReadJson` 路径用 `new World()` 默认构造（**不调用 SetupWorld**！）再看 `World.ReadJson`：`SetupWorld(Width, Height, Depth)` 在 `:350` **确实调用了**（并非没有），它 `new TemperatureDiffusion()` 时构造器内 `RecomputeDiffusion()` 还会全图扫（但此时 `FurnitureManager` 是空的新建，无墙），然后 FurnitureManager.FromJson 创建家具时 `OnInstall` 会注册 Heater/Rtg 到 `World.Current.temperature`（`sinksAndSources` 列表）——**读档后温度源可以正常注册**（因为 SetupWorld 在 ReadJson 中先于 FurnitureManager.FromJson 调用）；而 `Resize()`（生成时 `WorldGenerator.Generate` → `ResizeWorld` → `temperature.Resize()` → 清空 `sinksAndSources`，`World.cs:421`、`TemperatureDiffusion.cs:125-129`）发生在启动区加载之后还是之前？`WorldGenerator.Generate`：`ReadXML(world)` 先读 `StartArea` → `world.ReadJson(startAreaFilePath)`（`WorldGenerator.cs:54`、`:286-289`）**在 `ResizeWorld(width,height,depth)` 之前**（`:54` 然后 `:55`）！所以顺序是：StartArea 读档时 `SetupWorld` 建 temperature、FurnitureManager.FromJson 放墙/门/rtg 等 → `OnInstall` 注册 rtg 到 `sinksAndSources`；接着 `ResizeWorld` → `temperature.Resize()` **`sinksAndSources = new List<Furniture>()` 清空**！→ **小行星生成阶段（`ResizeWorld`）之后，启动区存档里 rtg 的加热源注册被抹掉**[新]——实际上 `DefaultStartArea.sav` 含 `6` 个 `rtg`（grep 结果），它们的 `Rtg_InstallAction` 在 `ReadJson` 时执行，然后被 `ResizeWorld` 清空 `sinksAndSources`，**之后不会再次调用 OnInstall** → 6 个 rtg 在新游戏开局全部不发热！这是非常隐蔽的时序 bug，严重度中高[新]。同时 `temperature.Resize()` 会 `RecomputeDiffusion()`（扫描当前瓦片建扩散矩阵），那一步和后面墙的创建/读取的脏标记如何配合？`TemperatureDiffusion` 构造器里订阅了 `FurnitureManager.Created`（`TemperatureDiffusion.cs:33`），而 `World.SetupWorld` 顺序：`FurnitureManager = new FurnitureManager(); FurnitureManager.Created += OnFurnitureCreated;`（`:454-455`，World 的路径图失效订阅）；`temperature = new TemperatureDiffusion()`（`:464`）后 `TemperatureDiffusion` 构造器再 `Created += OnFurnitureCreated`、扫描现有 `FurnitureManager` 给所有 `RoomEnclosure` 订阅 `Removed`（`:33-40`）。但 `World.ReadJson` 调用顺序：`SetupWorld`（`temperature` 构造器扫描时 FurnitureManager 空）→ `FurnitureManager.FromJson` 放家具时 `Created` 触发 `TemperatureDiffusion.OnFurnitureCreated`（`furn.RoomEnclosure`→ `furn.Removed += OnFurnitureRemoved; recomputeOnNextUpdate=true`，`Furniture.cs` 的 `PlaceFurniture` 在 `furnitures.Add` 之后 `Created(furniture)`，`FurnitureManager.cs:94-97`）→ 好；随后 `ResizeWorld` 调 `temperature.Resize()` 清空 sinksAndSources，并 `RecomputeDiffusion()`（`recomputeOnNextUpdate=false`）→ 矩阵按新尺寸重建；**但 `ResizeWorld` 重建后 `tiles[x+offsetX, y+offsetY, z] = oldTiles[x,y,z]`（`World.cs:429`）——旧 `Room` 对象的 `tiles` 列表还是旧引用、`Room.Tile` 坐标通过 `MoveTile` 改了（`:430`），`RoomManager` 未适配新尺寸（只是坐标偏移，房间对象未重建）→ `RecomputeDiffusion` 按新 grid 扫 `tile.Furniture.RoomEnclosure`，用 `tile.North()` 等取新坐标邻格，`tile.North().Room` 对象仍是旧 room 但对象引用一致，矩阵按 `Room` 引用做 key 能对上；问题不大但 `Room` 内 `Tile` 引用没问题（对象同一）。** 不过 `sinksAndSources` 被清空是确凿的（`TemperatureDiffusion.cs:128` 重新 `new List<Furniture>()`），所以 rtg 不加热——除非后续玩家重新放置/卸载重装（Uninstall 再 Install 不会自动发生）[推断：需运行验证 `ResizeWorld` 后 `sinksAndSources` 为空]。这一点非常值得写入避坑清单：**初始化/重排顺序破坏已注册订阅**。

### 2.5 端口/泄漏/设备一览表（气体相关）

| 机制 | 触发频率 | 公式/参数 | 锚点 | 备注 |
|---|---|---|---|---|
| 门泄漏 | 慢更 `OnUpdate`（~10 帧） | `EqualiseGas(tile, dt*10*(openness+0.1))` | `Furniture.lua:124-126` | 关着也漏（minimum 0.1 系数） |
| 气闸门泄漏 | 慢更 `OnUpdate` | `dt*10*openness` | `Furniture.lua:128-130` | 关死 0 漏；开门泄漏与门相同 |
| 通风口 | 慢更 `OnUpdate` | `dt*gas_throughput*openness`（默认 0.5×1） | `Furniture.lua:560-563`、`Furniture.xml:961-965` | 四邻房间两两均压 |
| 气泵 | 慢更 `OnUpdate`（且需 `IsOperating`） | `MoveGasTo(target, gas_throughput*dt)`，条件 `Psrc>source_limit && Ptgt<target_limit`（默认 0/1） | `Furniture.lua:484-530`、`Furniture.xml:914-920` | 南北或东西两房；方向由 `flow_direction_up`（1=从南到北/西到东）；`gas_throughput=1` |
| 氧气发生器 | 组件慢更（`FixedFrequencyUpdate`） | `CreateGas(O2, 0.032*dt*eff, 0)`、`N2 0.128*dt*eff, 0`，上限 O2<0.2、N2<0.8 | `GasConnection.cs:80-104`、`Furniture.xml:265-272` | 需供电（PowerConnection 1，可变效率），效率=`pow_efficiency` |
| 氧气压缩机 | Lua 慢更 `OnUpdate` | 低压(<0.005)放出 `0.1*dt/TileCount` O2；高压(>0.01)吸入至 `gas_content`≤5 | `Furniture.lua:443-465`、`Furniture.xml:834-844` | **无 PowerConnection**，永不断电；失电回调实际不触发 |
| 冶炼炉 | 组件 `Requires O2 min 0.1` | 缺氧则停工（`CanFunction` false） | `Furniture.xml:613-615`、`GasConnection.cs:58-78` | 氧气影响生产 |
| 角色氧气需求 | 每帧 `NeedState`→`Need.Update`→Lua | `O2<0.15` 时 `Amount += (0.3 - 0.3*(P*5))*dt` 否则 `Amount -= GrowthRate*dt` | `Need.lua:7-13`、`Need.xml:3-13` | `Amount` 100 即危急；`NeedState` 决定任务的 bug 见 BUG #5 |
| 角色头盔动画 | 每帧渲染 | `O2 >= 0.15` 摘头盔 | `CharacterAnimation.cs:92-97` | 纯表现，作者 TODO 说"暂借用 0.15" |
| 温度影响角色？ | — | **无**：`Character`/`Need`/`HealthSystem` 未读温度 | grep 温度引用仅 `MouseOverRoomDetails`/`Overlay`/`CommandFunctions`/`TemperatureDiffusion`/`World` | 温度目前对角色/设备零影响[新] |
| 拆墙/拆地板通向室外的气体 | 事件 | 直接丢弃（`newRoom.Atmosphere` 丢弃或 `ReturnTilesToOutsideRoom` 不搬气） | `RoomManager.cs:292-296`、`:532-538` | 不是 `DestroyGas` |
| 房间拆分分气 | 事件 | 见 §2.3 重大 bug：`MovePercentageOfAtmosphere(1.0f)` 先搬空，多块拆分除首块全 0 | `RoomManager.cs:496-502`、`:541-550` | 与主报告"按占比搬运"的乐观描述相悖，**复核实锤为重复叠加逻辑错误** |
| 室外泄漏 | 慢更门/通风口 | `EqualizeRooms` 对 `OutsideRoom` 因 `TileCount=0` 恒 `gasMoved=0` | `AtmosphereUtils.cs:30-32`、`Room.cs:53-56` | 死路径；TODO 自认 |
| 存档温度 | 存/读 | `Room.ToJson` 只写气体量，无 `ThermalEnergy` → 读档 T=0K | `Room.cs:176-195` | 温度持久化缺失 |

---

## 3. 温度系统（TemperatureDiffusion）

### 3.1 数据结构与重建机制

`TemperatureDiffusion`（`Assets/Scripts/Models/Area/TemperatureDiffusion.cs`，`[MoonSharpUserData]`，`World.temperature` 字段 `World.cs:28`、构造于 `:464`）：
- `private Dictionary<Room, Dictionary<Room, float>> diffusion`（`:21`）：**房间对→传热系数 k 的稀疏有向邻接表**（每对房间两条方向都记录，见下）；
- `private List<Furniture> sinksAndSources`（`:22`）：热源/热汇家具列表（`RegisterSinkOrSource`/`DeregisterSinkOrSource`，`:51-67`）；
- `private bool recomputeOnNextUpdate`（`:23`）：脏标记。

**构造**（`:28-41`）：`RecomputeDiffusion()`（先按当时的 world 扫一遍；此时 `World.Current` 已设置——`World.SetupWorld` 先 `Current = this`（`World.cs:440`）再 `temperature = new TemperatureDiffusion()`（`:464`）），再初始化 `sinksAndSources` 空表；订阅 `FurnitureManager.Created += OnFurnitureCreated`，并对已有 `furn.RoomEnclosure` 订阅 `Removed`。
- **`OnFurnitureCreated(Furniture furn)`**（`:131-138`）：若 `furn.RoomEnclosure` → `furn.Removed += OnFurnitureRemoved; recomputeOnNextUpdate = true`；
- **`OnFurnitureRemoved(Furniture furn)`**（`:140-143`）：`recomputeOnNextUpdate = true`（**不取消订阅**，也无需，因为家具已被 remove）；
- 注意**非 `RoomEnclosure` 家具不会引起重算**，也不会订阅 `Removed`——热源家具不在 `diffusion` 矩阵里，只影响 `sinksAndSources`。
- `Resize()`（`:125-129`）：`RecomputeDiffusion(); sinksAndSources = new List<Furniture>();`——会清空热源列表（§2.4 的 rtg bug）。

**`RecomputeDiffusion()`**（`:145-179`）：`recomputeOnNextUpdate=false; InitDiffusionMap();`（把 `World.Current.RoomManager` 中每个 `Room` 建空字典，`:181-188`），然后三重循环 `x,y,z` 遍历所有瓦片 `World.Current.GetTileAt(x,y,z)`，若 `tile.Furniture != null && tile.Furniture.RoomEnclosure`：
```csharp
Tile[] neighbours = tile.GetNeighbours(true, false, true);   // 对角 true，垂直 false，保留 null
AddDiffusionFromSource(tile.Furniture, tile.North(), neighbours[5], tile.South(), neighbours[6]);
AddDiffusionFromSource(tile.Furniture, tile.East(),  neighbours[6], tile.West(),  neighbours[7]);
AddDiffusionFromSource(tile.Furniture, tile.South(), neighbours[7], tile.North(), neighbours[4]);
AddDiffusionFromSource(tile.Furniture, tile.West(),  neighbours[4], tile.East(),  neighbours[5]);
```
末尾 `:172-178` 有一段无副作用的双重 `foreach` 调试循环（全注释掉的 `Debug.Log`）——纯浪费 O(房间对) 迭代（主报告已提）。

**`AddDiffusionFromSource(Furniture wall, Tile source, Tile left, Tile middle, Tile right)`**（`:190-207`）：`diffusivity = wall.Parameters["thermal_diffusivity"].ToFloat(0)`；对 `(source,left)`、`(source,middle)`、`(source,right)` 三对，若 `AreTilesInDifferentRooms`（两边非 null、Room 非 null 且 `!=`）则 `AddDiffusionFromTo(source.Room, other.Room, weight*diffusivity)`：
- 左右（斜角邻）：`(left.Room.IsOutsideRoom() ? 0.01f : 0.25f) * diffusivity`；
- 中间（正对邻）：`(middle.Room.IsOutsideRoom() ? 0.02f : 0.5f) * diffusivity`。
- `AddDiffusionFromTo(r1,r2,value)`（`:216-226`）：`diffusion[r1]` 若不存在 `r2` 则设 `value`，否则 `+= value`（多面墙在同一对房间间会累加）。
- **坐标/下标推演（用户点名"可能存在的对角下标 bug"，本文给出精确几何）**：`Tile.GetNeighbours(true,false,true)` 的槽位定义（`Tile.cs:369-389`）：
  - `[0]=GetTileAt(X, Y+1)`（North，04）
  - `[1]=GetTileAt(X+1, Y)`（East）
  - `[2]=GetTileAt(X, Y-1)`（South）
  - `[3]=GetTileAt(X-1, Y)`（West）
  - `[4]=GetTileAt(X+1, Y+1)`（东北 NE）
  - `[5]=GetTileAt(X+1, Y-1)`（东南 SE）
  - `[6]=GetTileAt(X-1, Y-1)`（西南 SW）
  - `[7]=GetTileAt(X-1, Y+1)`（西北 NW）
  调用处（以 `tile` 为墙位的 `sourceTile` 概念，但**函数第一个实参传的是墙所在的 `tile.Furniture`，`source` 参数传的是 `tile.North()` 而不是 `tile` 本身**！）逐个看：
  1. `tile.North()` 行的三个邻：`source=North(X,Y+1)`，`left=neighbours[5]=SE(X+1,Y-1)`，`middle=South(X,Y-1)`，`right=neighbours[6]=SW(X-1,Y-1)` —— **left/right 不是 North 行的斜邻（应为 NE/NW），而是与墙正对的 South 行的斜邻**；**并且 `source=North` 与 `middle=South` 在墙的两侧（北/南）**，把"墙体位于中间、两侧房间为 North/South"的传热配对——**这是唯一一对真正几何正确的**：`North` 与 `South` 隔着这面墙（中间就是墙自己 `tile`，但 `AddDiffusionFromSource` 用 `source=North, middle=South` 的直连表达"墙两侧传热"，权重 0.5×diffusivity）！但它们配的 left=SE、right=SW 是**南侧的两个斜角**，而按"墙的正对两侧直连 + 四角斜连"的理想模型，应该 North 的斜角是 NE/NW（即 `neighbours[4]`/`[7]`，但北侧斜格是 `(X±1,Y+1)` = `[4](NE)`、`[7](NW)`）。**代码用 `[5] SE`/`[6] SW` 作为北侧 `North` 的左右，明显错位**；
  2. `source=East(X+1,Y)`，`left=neighbours[6]=SW(X-1,Y-1)`，`middle=West(X-1,Y)`，`right=neighbours[7]=NW(X-1,Y+1)`：**East/West 这一对（东西直连）几何正确**（隔墙东西两侧），但 left/right 给的是 West 一侧的 SW/NW 斜邻（而 East 侧的斜邻应为 SE/NE 即 `[5]`/`[4]`）——**又是斜角错位**；
  3. `source=South(X,Y-1)`，`left=neighbours[7]=NW(X-1,Y+1)`，`middle=North(X,Y+1)`，`right=neighbours[4]=NE(X+1,Y+1)`：**南北直连（与第 1 条重复同一对 North/South，重复累加！）**，left/right 给的是 North 一侧的 NW/NE 斜邻；**这一条把第 1 条的直连又加了一次（North-South 对每个墙会加两次 0.5*diffusivity → 实际 1.0×diffusivity）**；
  4. `source=West(X-1,Y)`，`left=neighbours[4]=NE(X+1,Y+1)`，`middle=East(X+1,Y)`，`right=neighbours[5]=SE(X+1,Y-1)`：**东西直连重复（East-West 对再加一次 → 共 1.0×diffusivity）**，left/right 给的是 East 一侧的 NE/SE 斜邻；
  - **综合结果**：
    - (a) **正对房间对（N-S）与（E-W）各被累加两次**：每次 `0.5 × diffusivity` 加两次 = `1.0 × diffusivity`（而非注释/直觉的 0.5×）。所以 `steel_wall` 的 0.1 实际变成 0.2，门 0.2→0.4，通风口 1→2（但传热方向只取 `temperatureDifference > 0` 单向算，系数 2× 意味着速度翻倍，不是 bug 到不物理，但参数注释向用户承诺的 0.5 语义失效）；
    - (b) **斜角房间对**: 四个斜邻 `NE/SW/NW/SE`（对墙格 `(X,Y)` 的四个角）分别被 8 次 `AddDiffusionFromTo` 中**重复/错配**地访问：以一对「墙格四角中的斜格房间」为例，NE（[4]）出现在第 3 条 `source=South` 的 `right`（S vs NE）、第 4 条 `source=West` 的 `left`（W vs NE）——它与南房/S 与西房/W 的配对？理想上「墙格四角的斜格 NE」应与墙另一侧的对应斜格 SW? 不，物理上墙体是 1×1 格，两侧房间是"围绕墙格四邻的四个房间"，斜角传热应把「斜对角两格所在房间」（NE vs SW、NW vs SE）配对（热穿过墙的角对角）。当前实现把 NE 与 `South`（第 3 条：`source=South` 与 `right=NE`）以及 `West`（第 4 条 `source=West` 与 `left=NE`）配对——即 NE 斜格房间与 S 房、W 房配对，而 **NE 与 SW 对角对从未直接配对**，NW 与 SE 亦同；**传热图被错配成「每条边的 'source' 与其两个 '斜格' 配对」，丢失了对角对**，并且每个房间对可能累加多次；**这是真实算法/下标错位 bug**，主报告与 BUG #11 以"可疑"记录，本文复核给出精确结论：`GetNeighbours` 槽位 `[4..7]=NE,SE,SW,NW`，而成对使用的 `left/right` 应分别是"与 source 同侧的两个斜邻"，代码却错位成"对侧斜邻"，且东西/南北直连重复累加导致正对系数 2 倍；
    - (c) 由此，`RecomputeDiffusion` 产生的 `diffusion[r1][r2]` 矩阵并不是对称或按设计权重；**`diffusion` 每对（r1→r2）都加，`AddDiffusionFromTo` 对同一对可能写多次**；而且 `source.Room` 可能为 null（墙格自身 `Room==null`，这里 `source=North` 不是墙格而是邻居格所以 Room 通常非 null；`AreTilesInDifferentRooms` 做了 null 判断 `:209-214`——`t1.Room != null && t2.Room != null`——这保证不会把墙自身 null room 当一端）。
    - (d) **`GetNeighbours(true,false,true)` 返回长度 10 的数组**（`Tile.cs:369`），`[8]`/`[9]` 未用到（因为 `vertOkay=false`），NE 等四槽位只填 `diagOkay` 时；`new Tile[10]` 每次分配 10 元素数组，`RecomputeDiffusion` 对每个 `RoomEnclosure` 家具调用一次 → 每次重算为每个墙分配一个 10 元素数组，加上三重循环遍历 `W*H*D` 次 `GetTileAt`（含越界检查方法调用），复杂度 O(W·H·D + E_enclosure·neighbors)。**`RecomputeDiffusion` 每次 `RoomEnclosure` 家具增删都会在下一 tick 全图重算 O(W·H·D)**——建一堵墙/拆一堵墙即全图扫一遍，在 100×100×5=50,000 格世界里每次拆建都是 50k 次 `GetTileAt` + 对每面墙 4×3 对 `AddDiffusionFromTo`；批量建造（拖拽一排墙逐个 `PlaceFurniture` → 逐个 `Created` → 只置脏标记，一帧结束下一次 `UpdateTemperature` 才 All-At-Once 扫一遍 → 合理批处理）；但**每拆/建一个 `RoomEnclosure` 后下一 tick 全图重算**，玩家连续操作会产生多次 O(WH) 重算（最多每 tick 一次，因为 `recomputeOnNextUpdate` 合并）；`Resize()` 也会重算一次（世界生成时一次）。
    - (e) `RecomputeDiffusion` 里 `GetTileAt(x,y,z)` 的三重循环 `z` 在最内层，遍历顺序 x→y→z 与内存 `Tile[,,]` 布局（`tiles[x,y,z]`）一致（C# 多维数组行主序 x 最慢，z 最快），局部性一般[归纳]。

### 3.2 每 tick 传热公式与热源

**`Update(deltaTime)` → `UpdateTemperature(deltaTime)`**（`TemperatureDiffusion.cs:46-49`、`:228-253`）：
```csharp
if (recomputeOnNextUpdate) RecomputeDiffusion();
foreach (var furn in sinksAndSources) GenerateHeatFromFurniture(furn, deltaTime);

foreach (var r1 in diffusion.Keys)
    foreach (var r2 in diffusion[r1].Keys)
    {
        float temperatureDifference = r1.Atmosphere.GetTemperature() - r2.Atmosphere.GetTemperature();
        if (temperatureDifference > 0)
        {
            float energyTransfer = diffusion[r1][r2] * temperatureDifference
                                 * Mathf.Sqrt(r1.GetGasPressure()) * Mathf.Sqrt(r2.GetGasPressure()) * deltaTime;
            r1.Atmosphere.ChangeEnergy(-energyTransfer);
            r2.Atmosphere.ChangeEnergy(energyTransfer);
        }
    }
```
**物理量纲推导**：
- `ΔT = T1 - T2`（K，因为 T=ThermalEnergy/TotalGas，初始气体 T 未保存默认 0K）；
- `P_i = GetGasPressure() = TotalGas_i / TileCount_i`（无单位，近似 atm）；
- `energyTransfer = k · ΔT · sqrt(P1) · sqrt(P2) · dt`（单位 ≈ k·K·量·s，k 的量纲吸收在参数里）；
- `k = weight × thermal_diffusivity`，实际正对 2×weight（见上），斜角错配；
- 约束：真空房 `P=0 → sqrt(0)=0 → energyTransfer=0`（真空不导热，符合太空设定）；**但 `ChangeEnergy` 只对负增量有下限 `-ThermalEnergy`（`:228`），对正增量无上限**；`r1.ChangeEnergy(-energyTransfer)` 若 r1 的 `ThermalEnergy` 小于 `energyTransfer` 会被 clamp 到 0（内能归零，不出现负），此时 `r2` 却仍加全额 `energyTransfer` → **能量不守恒（可能凭空多能量）**！当高温房气体少（P1 小）但温差极大和/或 k 大时触发：r1 内能被扣到 0，r2 收满额——**系统总内能增加**。理想应 `actual = min(energyTransfer, r1.ThermalEnergy)` 再对称加减[新]；此 bug 与 `ChangeEnergy` 的 clamp 设计相关：若 r1 被 clamp 则 `r1.ThermalEnergy` 不再减为负，`r2` 加满，破坏守恒。`ChangeEnergy` 的 clamp 本意是防负，应改为返回实际变化量或由调方先算 min。
- **每 tick 的双向性**：只对 `temperatureDifference > 0` 做一次，且 `diffusion` 邻接表**双向都有**（`AddDiffusionFromTo(r1,r2)` 只在 `diffusion[r1][r2]` 加，不自动加 `[r2][r1]`；但从 4 条 `AddDiffusionFromSource` 重复调用看，对同一墙两侧的 (N,S) 与 (S,N) 都通过 `source=North` / `source=South` 加到了——所以恰好双向，但两方向的系数可能不同：`source=North` 与 `source=South` 的 `left/middle/right` 参数互换导致，`diffusion[N][S]` 的累加与 `diffusion[S][N]` 的累加是否相等取决于 left/right 的 outside 判定（`left.Room.IsOutsideRoom()` 对两个方向可能不同），会有**不对称**；若 `[S][N]` 缺失或为 0，则热只能单向（从 N 到 S），而温度翻转后（S>N）再也不会回流（因为 `temperatureDifference` 正为 S-N>0 时查 `diffusion[S][N]` → 可能没有该 key → 不传热）！**这是一个可能的热力学单向阀缺陷**[新]。具体地，对一对 N-S 房间：`source=North` 调用是 `AddDiffusionFromTo(source.Room=N, middle.Room=S, 0.5d)`，`source=South` 是 `AddDiffusionFromTo(S, N, 0.5d)`——都有，双向对称（除非 left/right 的 outside 修正只出现在某一方向，例如 N 一侧存在室外斜格时 `N→S` 的斜角 weight 0.01，而 `S→N` 时相应格是否室外不同则 0.25）。因为 (N,S) 这一对**正对**两项的 weight 都是 `(middle.Room.IsOutsideRoom()?0.02:0.5)*d`，与方向无关，所以 N↔S 双向对称；但**斜角配对**（如 NE 与 S、NE 与 W）也会加出 `diffusion[NE][S]` 和 `diffusion[S][NE]`？NE 出现在 `source=South` 的 right → `AddDiffusionFromTo(S, NE, 0.25d)`；有没有 `AddDiffusionFromTo(NE, S, ...)`？NE 作为 source 只在它是另一面墙的邻格时出现——所以对同一墙，`diffusion[NE][S]` 很可能**没有**（除非该墙的 `source=North` 的 left 是 NE——但代码 left 是 SE，不是 NE）！→ 对斜角对，**只有单方向条目**（如 `S→NE`），反向 `NE→S` 无条目 → 当 `T(S) > T(NE)` 时传热，当 `T(NE) > T(S)` 时**不传热**（单向阀）！这是弯曲热流/能量不对称的实锤推导[新]。修复：生成时对 `(a,b)` 同时写 `diffusion[a][b] += w` 与 `diffusion[b][a] += w`，或者计算时统一遍历无序对并取对称系数——并且重写下标逻辑使几何正确。
- **`GenerateHeatFromFurniture(Furniture furniture, deltaTime)`**（`:255-271`）：`if (furniture.Tile.Room.IsOutsideRoom()) return;`（室外不加热）；`pressure = room.GetGasPressure()`；`efficiency = ModUtils.Clamp01(pressure / furniture.Parameters["pressure_threshold"].ToFloat())`（注意若 `pressure_threshold==0` 则除零 → NaN/∞，`Clamp01` 对 NaN 行为未定义，`Mathf.Clamp01(float.NaN)` 返回 NaN → 内能 NaN！但现有 heater=0.5、rtg=0.2 非零）；`energyPerSec = base_heating * efficiency`；`energy = energyPerSec * deltaTime`；`Log(...)` **每 tick 对每个热源都打一条日志**（`:268`，`UnityDebugger.Debugger.Log("Atmosphere", ...)`）→ 性能/日志噪声；`tile.Room.Atmosphere.ChangeEnergy(energy)`；
- 热源参数：`heater` `base_heating=50, pressure_threshold=0.5`（`Furniture.xml:700-703`）；`rtg` `500/0.2`（`:1156-1159`）；`rtg` 还有 `OnUpdateTemperature` 事件指向 `Rtg_UpdateTemperature`（`:1154`），但 **`Rtg_UpdateTemperature` 函数在 `Furniture.lua` 中不存在**（grep 无匹配）且全库无 `Trigger("OnUpdateTemperature")` 调用——**死声明**（主报告已提"未见接线"，此处确认函数也不存在）[复核]；
- **`sinksAndSources` 仅由 Lua `Heater_InstallAction`/`Rtg_InstallAction` 调试（`Furniture.lua:430-433`、`681-684`）注册**：设计耦合是「XML `<Action event="OnInstall" functionName="Heater_InstallAction">` → 家具放置/读档时触发 → Lua 回调 C# 注册」。风险：① 依赖脚本按时加载成功（`Furniture.lua` 解析失败则永无热源且只有 Lua Parse error 日志）；② `ResizeWorld` 清空列表（§2.4）；③ `GenerateHeatFromFurniture` 不看家具是否 `IsOperating`/断电/被拆一半（只要在列表里）；④ `List.Furniture` 无 null 检查——`RegisterSinkOrSource` 时家具非 null，但若家具被移除而 `OnUninstall` 未触发（例如 `Tile.UnplaceFurniture()` 直接置空，`Tile.cs:185-204`，`Utility.Deconstruct` 等不会），列表残留指向“死家具”，`furniture.Tile.Room` 可能仍是旧格 → 仍加热！[推断]；`DeregisterSinkOrSource` 按引用 `List.Remove`，只移除第一个匹配。
- **读取接口**：`GetTemperature(x,y,z)` → `tile.Room == null ? 0 : room.Atmosphere.GetTemperature()`（`:76-80`）——墙格/`Room==null` 格返回 0K；`GetTemperatureInC = K - 273.15`、`InF = K*1.8 - 459.67`（`:82-90`，注意开尔文转华氏应为 `K*9/5 - 459.67`，`1.8 == 9/5` 正确）；`Room` 无温度字段，所有温度皆房间级。
- **UI/调试**：`MouseOverRoomDetails` 显示温度（`MouseOverRoomDetails.cs:29-30`）；`Overlay.lua` 的 `temperatureValueAt = clamp(T/3, 0, 254)`（`Overlay.lua:49-58`）——T 默认 0 K（"水冻结"级别）→ overlay 显示近 0；`thermalDiffusivityValueAt` 永远返回 255、`heatGenerationValueAt` 永远 0（`Overlay.lua:61-73`，dummy）；`debug_thermal_diffusivity`/`debug_heat_generation` 两个 Overlay 原型（`Overlay.xml:13-14`）永远是常数 = 未实现。

### 3.3 温度系统的问题清单（本节汇总，含新发现）

1. **【新·高】对角/邻接下标错位 + 正对系数重复累加 + 斜角对单向**（§3.1 逐条推演）：`AddDiffusionFromSource` 的 `left/right` 用了对侧斜格而非同侧；N-S 与 E-W 的 0.5 权重各累加两次变 1.0；斜角对只写入一个方向导致热单向；
2. **【新·高】`UpdateTemperature` 能量不守恒**：`ChangeEnergy(-energyTransfer)` 的 clamp 使高温房内能归零时低房仍收全额 → 总内能增加；
3. **【新·高】`ResizeWorld` → `temperature.Resize()` 清空 `sinksAndSources`** → 启动区预置的 6 个 `rtg` 等热源注册被抹掉；同时清空后 `OnInstall` 不会重放；
4. **【新·中】`Room.FromJson` 不存 `ThermalEnergy`** → 读档 T=0K（除被 `sinksAndSources` 加热的房间）；`DefaultStartArea.sav` 无温度字段；
5. **【复核·中】`Rtg_UpdateTemperature` 函数不存在 + `OnUpdateTemperature` 事件无人 Trigger**（`Furniture.xml:1154`）；
6. **【新·中】`heater` 断电仍加热**（`sinksAndSources` 无供电门控；`heater` 的 `PowerConnection.Requires rate=4` 在断电时只让 `Furniture.FixedFrequencyUpdate` 跳过家具自身脚本/组件，但温度系统独立遍历 `sinksAndSources`）——rtg 则本来就不需要电；
7. **【新·中】`GenerateHeatFromFurniture` 若 `pressure_threshold==0` 除零 NaN**；每 tick 每热源 `Log` 一行（性能/日志污染）；
8. **【复核】`RecomputeDiffusion` 全图 O(W·H·D) 重算 + 无副作用调试循环 + 每个墙 4 次 `GetNeighbours` 分配 10 元素数组**；
9. **【复核】`TemperatureDiffusion` 构造器在 `World.SetupWorld` 中 `new` 时 `RecomputeDiffusion()` 扫全图（此时 `FurnitureManager` 空）→ 无意义的一次全图扫描**（`W*H*D` 次空转）；
10. **【新·低】`GenerateHeatFromFurniture` 的 `efficiency = clamp01(pressure/threshold)`**：压力 ≥ threshold 时效率封顶 100%，压力 0 时效率 0——加热与压力挂钩的"真空不加热"语义合理（heater 在 0.5 压力阈值后满效），但 `pressure` 用 `Room.GetGasPressure()` 对 `Room==null`（若热源放墙格？不可能，热源不是 enclosure，`placeFurniture` 时 Tile 属于 room）——若家具所在 tile 为 `Room==null`（读档 -1 后又被放上 heater？），`furniture.Tile.Room.IsOutsideRoom()` 会 NRE——read 存档后放在 `-1` 格的家具其 `Tile.Room==null` → `GenerateHeatFromFurniture` 第 257 行 `furniture.Tile.Room.IsOutsideRoom()` 直接空引用崩溃[新·潜在]；正常新建世界上 `-1` 格的 Room 为 null 一样可能（默认存档 RoomID:-1 的 `floor` 上若有可加热家具，读档后 NRE）。实际上 `DefaultStartArea.sav` 的 `heater`? 查 Furniture 类型列表里无 heater（有 6 rtg、1 fission_reactor、1 metal_smelter、1 oxygen_generator、1 simple_bed、2 air_pump、4 airlock_door、2 door、6 stockpile、80 steel_wall、20 power_cable）。rtg 的位置在 `RoomID` 非 -1 的室内，安全；但玩家在 `-1` 格（地板在室外）放 heater 不合法？`heater` 无 `OutdoorOnly`，`IsValidPosition` 要求 tile.Type==Floor（`Furniture.cs:1355-1362`）→ `-1` 格多为 `floor` 会通过！→ 放上去后 `GenerateHeatFromFurniture` NRE（若 Room 为 null）[新·中]。

---

（下接 `DEEP_DIVE_gas_temp_power_lua_part2.md`：电力/流体网络与组件、Lua/C# 双脚本运行时与 Mod、可迁移设计与避坑清单）
