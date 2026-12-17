# 32-worldbox-mcp 附录：数据结构、常量、算法、调用链与证据索引

> 本附录与 `REPORT.md` 配套，路径基准为 `repos/32-worldbox-mcp/`。内容全部来自源码与仓库文档；标注 `[推断]` 的条目是基于命名或反射用法的推断，非反编译确认。

## A. 核心数据结构字段表

### A.1 WorldBox 侧（来自 `docs/game-api-notes.md` 反编译记录与命令反射用法）

| 类型 | 字段/成员 | 类型（证据） | 布局/容器 | 说明 |
|---|---|---|---|---|
| `MapBox : MonoBehaviour` | `instance` | `MapBox`（static） | 单例静态引用 | 世界唯一入口；`WorldAccess.MapBoxInstance` 反射 `GetField("instance", Static\|NonPublic\|Public)`（`mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:50-65`） |
| `MapBox` | `width`, `height` | `int`（static） | 静态值 | 地图格数；生成时 `zone × 64`（`docs/game-api-notes.md:21-22`；`mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:23`） |
| `MapBox` | `current_world_seed_id` | `int`（static） | 静态值 | 世界种子（`WorldAccess.cs:101-116`） |
| `MapBox` | `tiles_map` | `WorldTile[,]`（internal 实例） | 矩形二维引用数组，`[x,y]`；`GetLength(0/1)` | O(1) 坐标访问；数组引用代表世界身份（`WorldAccess.cs:168-189`；`mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:593-616`） |
| `MapBox` | `tiles_list` | `WorldTile[]`（internal 实例） | 平坦引用数组 | 顺序遍历视图（`docs/game-api-notes.md:25`；桥未使用） |
| `MapBox` | `units` / `kingdoms` / `cities` | `ActorManager` / `KingdomManager` / `CityManager` | 各为 `CoreSystemManager<,>` 子类，底层 `HashSet<T>`，实现 `IEnumerable<T>` 与 `Count` | 活体实体集合（`docs/game-api-notes.md:151-183`；`WorldAccess.cs:118-121`） |
| `MapBox` | `map_stats` | `MapStats` 引用 | 对象；字段 `population`/`kingdomsCreated`/`citiesCreated` 均读为 `long` | 终身计数（`mod/src/WorldBoxBridge/Commands/Read/GetWorldStateCommand.cs:55-73`） |
| `MapBox` | `world_laws` | `WorldLaws` 引用 | 对象 | 世界法则；字段细节未记录（`docs/game-api-notes.md:27`） |
| `MapBox` | `world_era`（经 `World.world_era`） | `era_manager.getCurrentAge()` 返回 `WorldAgeAsset` | 静态属性/对象 | 当前时代（`docs/game-api-notes.md:32-36`） |
| `WorldTile` | `main_type` | 资产引用（`TileType`/`TileTypeBase`） | 对象引用 → `.id` 字符串 | 地面类型（`mod/src/WorldBoxBridge/Commands/Read/GetTileCommand.cs:70`） |
| `WorldTile` | `top_type` | 资产引用（`TopTileType`） | 对象引用 → `.id` 字符串 | 覆盖装饰（`GetTileCommand.cs:71`；`mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:189-200`） |
| `WorldTile` | `Height` | 整数（代码 `as int?`） | 值字段或属性（`Read` 先字段后属性） | 高度，与地面类型正交（`GetTileCommand.cs:72`；`WorldAccess.cs:372-386`） |
| `WorldTile` | `x`, `y` | 整数（代码 `as int?`） | 值字段 | tile 坐标（`mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:187-194`） |
| `WorldTile` | `_units` | 集合（按 `IEnumerable` 遍历） | 私有集合；`[推断]` 为 `List<Actor>` | 格内演员（`GetTileCommand.cs:75-96`） |
| `Actor` | `asset` | `ActorAsset` 引用 | 对象引用 → `.id` | 种族/模板（`QueryActorsCommand.cs:168-173`） |
| `Actor` | `kingdom` | `Kingdom` 引用 | 对象引用 → `.id`（long?） | 所属势力（`QueryActorsCommand.cs:175-185`） |
| `Actor` | `current_tile` | `WorldTile` 引用 | 对象引用 → `.x/.y` | 所在格（`QueryActorsCommand.cs:187-194`） |
| `Actor` | `isAlive()` / `getName()` | 方法 → `bool` / `string` | 反射无参重载 | 存活与显示名（`QueryActorsCommand.cs:156-166`；`WorldAccess.cs:356-363`） |
| `ActorAsset` | `id`/`race`/`subspecies`/`asset_type`/`base_health`/`base_damage`/`base_speed`/`water_walking`/`kingdom_id_wild` | 资产字段（`list_actors` 只序列化基础类型） | 资产对象字段 | 模板属性；`kingdom_id_wild` 用于生成归属（`mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs:15-24`；`docs/game-api-notes.md:192`） |
| `Kingdom` | `id`/`name`/`wild` | `long`/`string`/`bool` | 字段 | 标识、名称、野生标记（`mod/src/WorldBoxBridge/Commands/Read/ListKingdomsCommand.cs:84`、`104-115`） |
| `Kingdom` | `asset` | 资产引用 → `.id` | 对象引用 | 实际是种族定义（`ListKingdomsCommand.cs:97`、`106`；`docs/game-api-notes.md:57`） |
| `Kingdom` | `king`/`capital` | `Actor`/`City` 引用 | 对象引用 | 国王（`getName()`）、首都（`id`）（`ListKingdomsCommand.cs:98-112`） |
| `Kingdom` | `cities`/`units` | `ICollection` | 集合引用 → `.Count` | 城市/单位计数（`ListKingdomsCommand.cs:100-114`） |
| `Kingdom` | `isAlive()` | 方法 → `bool` | 反射 | 活体过滤（`ListKingdomsCommand.cs:76-80`） |
| `City` | `id`/`name`/`kingdom`/`leader`/`buildings`/`units`/`isRekt()` | 字段/集合/方法 | 引用与集合 | `isRekt()` 过滤已毁城市；`buildings`/`units` 读 `.Count`（`mod/src/WorldBoxBridge/Commands/Read/ListCitiesCommand.cs:70-111`） |
| `GodPower` | `click_action`/`click_power_action`/`click_brush_action`/`click_power_brush_action`/`toggle_action`/`click_special_action` | `Delegate`（`PowerActionWithID`/`PowerAction`/`PowerToggleAction` 等） | 实例字段；`PowerDelegateFields` 按具体类型缓存 | 神力驱动面；最后一个未驱动（`mod/src/WorldBoxBridge/Commands/Action/PowerDelegateFields.cs:72-87`；`docs/game-api-notes.md:193`、`308-316`） |
| `Config` | `paused`/`worldLoading`/`current_brush` | static `bool`/`bool`/`string` 属性 | 静态属性 | 暂停、载入中、当前笔刷（`mod/src/WorldBoxBridge/Commands/Control/PauseCommand.cs:59-72`；`WorldAccess.cs:128-144`；`mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:41-55`） |
| `Config` | `current_brush_data` | 笔刷数据对象 | 静态 | setter 经 `Brush.get(id)` 填充，委托内部读取（`docs/game-api-notes.md:210-218`） |
| `Config` | `time_scale_asset` | 静态引用 → `.id`、`.multiplier` | 静态字段 | 当前速度（`mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs:31-61`） |
| `Config` | `disable_startup_window` | static `bool` | 静态字段 | 抑制欢迎窗（`mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs:120-157`） |
| `WorldTimeScaleAsset` | `id`/`multiplier`/`ticks`/`conway_ticks`/`sonic`/`render_skip` | `string`/`float`/其他基础类型 | 资产字段 | 速度档（`mod/src/WorldBoxBridge/Commands/Discovery/ListSpeedsCommand.cs:20-26`；`docs/game-api-notes.md:251`） |
| `ScrollWindow` | `isWindowActive()`/`getCurrentWindow()`/`screen_id`/`hideAllEvent(bool)` | static 方法/实例字段 | 窗口栈 | 有效暂停依据与关闭入口（`GameUiAccess.cs:42-98`） |
| `Brush` | `Brush.get(int,string)`、`Brush.get(id)`、`BrushData.pos` | 方法/数组 | 预计算偏移数组 | 圆形笔刷克隆与扩展（`docs/game-api-notes.md:216-222`；`BrushAccess.cs:78-109`） |

### A.2 桥侧

| 类型 | 关键成员（类型） | 布局/容器 | 说明 |
|---|---|---|---|
| `RequestContext` | `Agent`（`Agent`）、`ScenarioPreset`（`string`）、`PartialIntel`（`bool`）；派生 `AgentId/Role/ClaimedKingdomId/Permissions` | `readonly struct`，按值传递，无堆分配 | 每请求身份+范围；`Require`/`RequireAnyOf`/`CanSeeKingdom`（`mod/src/WorldBoxBridge/Session/RequestContext.cs:15-113`） |
| `Agent` | `Id`/`Token`（string）、`Role`（`AgentRole`）、`ClaimedKingdomId`（`long?`）、`Permissions`（`[Flags] Permission`）、`Objectives`（`ObjectiveSet`）、`LastSeenUtc`（`DateTime`） | 引用类型 | `AgentRegistry` 用 `List<Agent>` 与 `FixedTimeEquals` 鉴权（`mod/src/WorldBoxBridge/Session/Agent.cs:5-31`；`AgentRegistry.cs:38-70`） |
| `Session` | `Agents`、`ScenarioPreset`、`PartialIntel`、`TurnBased`、`TurnOrder?`、`MessageBus`、`CreatedUtc` | 单例类 | 构造时自动建 `MessageBus`；`turn_based` 无 `TurnOrder` 抛异常（`mod/src/WorldBoxBridge/Session/Session.cs:14-68`） |
| `MessageBus` | `_lock`（object）、`_inboxes`（`Dictionary<string, Queue<Message>>`，队列初始容量 16、上限 200）、`_seq`（long） | 单锁；每代理有界队列 | `Send` 广播扇出除发送者；`Recv` 非破坏、按 `seq` 游标（`mod/src/WorldBoxBridge/Session/MessageBus.cs:20-161`） |
| `Message` | `Seq`（long）、`From`/`To`/`Kind`/`Content`（string）、`SentUtc`（DateTime） | 引用类型 | 入队与 drop-oldest（`MessageBus.cs:107-127`、`163-171`） |
| `MainThreadDispatcher`（static） | `Queue`（`ConcurrentQueue<PendingAction>`）、`IncomingJobs`（`ConcurrentQueue<PerFrameJob>`）、`ActiveJobs`（`List<PerFrameJob>` 仅主线程）、`JobSlots`（`ConcurrencyGate(32)`）、`LastTick`（int）、`UpdateCount`（long） | 无锁并发队列入队 + 主线程独占出队 | 每帧先 job 后动作；`maxPerFrame=32`（`mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-91`、`280-351`） |
| `PendingAction` | `Run`（Action）、`IsAlreadyDone`（Func<bool>）、`OnTimeout`（Action）、`Deadline`（DateTime） | `readonly struct` | 排队超 30s 丢弃（`MainThreadDispatcher.cs:451-470`） |
| `PerFrameJob` | `_step`（Func<bool>）、`_complete`（Action）、`_fail`（Action<Exception>）、`_isAlreadyDone`、`_onTimeout`、`_deadline` | 私有 sealed class | 每帧 step 一次，结束/异常/超时/取消均归还槽（`MainThreadDispatcher.cs:396-449`） |
| `ConcurrencyGate` | `_slots`（`SemaphoreSlim`）、`Capacity`（int） | 非 IDisposable 信号量 | `TryEnterAsync(timeout, ct)` / `TryEnter()` / `Exit()`（`mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:26-70`） |
| `AssetCatalog.LibraryView` | `_libField`/`_listField`/`_dictField`/`_getMethod`、`_idFieldByItemType`（`Dictionary<Type,FieldInfo?>`）、`_arbitraryFields`（`Dictionary<TypeFieldKey,FieldInfo?>`）、`LastKnownCount`（int） | 每库一实例的反射缓存 | `TypeFieldKey` 自定义 struct 替代 ValueTuple（`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:217-332`） |
| `GameRefs` | 4 个 `ConcurrentDictionary<string, Type?/MethodInfo?/FieldInfo?/PropertyInfo?>` | 并发字典 | 键不含 `BindingFlags` 是已知缺陷（`mod/src/WorldBoxBridge/Reflection/GameRefs.cs:27-30`；`TODOS.md:198-206`） |
| `CommandRegistry` | `_byName`（`Dictionary<string,ICommand>`，Ordinal） | 字典，启动注册 | 重复名抛异常，`All` 按名排序（`mod/src/WorldBoxBridge/Commands/CommandRegistry.cs:10-35`） |
| `BridgeConfig` | `Enabled`/`Host`/`Port`/`Token`/`MaxConcurrentRequests`/`SuppressStartupWindow`（`ConfigEntry<T>`） | BepInEx ConfigFile | token 48 字符随机（`mod/src/WorldBoxBridge/BridgeConfig.cs:16-117`） |
| `PowerDelegateFields.Snapshot` | `ClickAction`/`ClickPowerAction`/`ClickBrushAction`/`ClickPowerBrushAction`/`ToggleAction`（`Delegate?`） | `readonly struct` | 一次读取五个委托（`PowerDelegateFields.cs:22-70`） |
| `PowerDelegateSelector.Choice` | `Path`（`PowerDelegatePath`）、`BrushRadius`（`int?`） | `readonly struct` | 纯函数选择结果（`mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:31-43`） |
| `UiStateReport` | `WindowActive`/`CurrentWindow`/`ConfigPaused`/`EffectivePaused`/`WorldLoading` | `readonly struct` | 缺失符号时 coalesce 规则（`mod/src/WorldBoxBridge/Commands/Read/UiStateReport.cs:15-68`） |
| `DismissResult` | `Dismissed`/`Window`/`Unsupported` | `readonly struct` | 先读窗口 id 再关闭（`mod/src/WorldBoxBridge/Commands/Control/WindowDismissal.cs:10-65`） |

## B. 关键常量参数表

| 量 | 值 | 位置 | 作用 |
|---|---|---|---|
| `MainThreadDispatcher.DefaultTimeout` | 30 s | `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:59` | 主线程排队 deadline（仅排队阶段） |
| `MainThreadDispatcher.MaxActiveJobs` | 32 | `MainThreadDispatcher.cs:69` | per-frame job 并发上限 |
| `maxPerFrame` | 32 | `MainThreadDispatcher.cs:326` | 每帧排空动作上限 |
| `PulseRunBudget` | 25 s | `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:38` | 脉冲软预算 |
| `CommandBackstop` | 60 s | `mod/src/WorldBoxBridge/Http/HttpBridge.cs:77` | 命令总兜底 |
| `AdmissionTimeout` | 2 s | `HttpBridge.cs:70` | 准入等待 |
| `ReadTimeout` | 35 s | `HttpBridge.cs:56` | 连接读写超时 |
| `MaxHeaderBytes` / `MaxBodyBytes` | 16 KiB / 4 MiB | `HttpBridge.cs:78-79` | HTTP 请求上限 |
| `max_concurrent_requests` | 8（1–32） | `mod/src/WorldBoxBridge/BridgeConfig.cs:57-73` | 在途命令上限 |
| `DefaultTimeout`（Python） | 35.0 s | `server/src/worldbox_mcp/client.py:25` | MCP→桥 HTTP 超时 |
| `DefaultMaxBytes` | 256 MiB | `mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:49` | 存档读取上限 |
| `ChunkSize` | 81,920 B | `SaveFileReader.cs:51` | 无长度流分块缓冲 |
| 收件箱初始容量/上限 | 16 / 200 | `mod/src/WorldBoxBridge/Session/MessageBus.cs:27`、`39` | 消息总线有界队列 |
| `RecvMessages` 默认/硬上限 | 50 / 500 | `mod/src/WorldBoxBridge/Commands/Bus/RecvMessagesCommand.cs:19-20` | 拉取上限 |
| `QueryActors` 默认/最大 limit | 500 / 5000 | `mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:19-20` | 演员分页上限 |
| `spawn` count | 1–100 | `mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs:70-72`、`129-139` | 批量生成上限 |
| 笔刷半径 `MinRadius/MaxRadius` | 1 / 50 | `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:27-28` | 神力半径 |
| 脉冲 `MinPulses/MaxPulses` | 1 / 200 | `mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:13-14` | 脉冲次数 |
| `paint_tile` radius | 0–200 | `mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:78-86` | 圆盘半径 |
| 生成 zone 范围/每 zone 格数 | 2–16 / 64 | `mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:55-71`、`23` | 默认 256×256，最大 1024×1024 |
| 截图默认 | 1280 px / JPEG q80 | `mod/src/WorldBoxBridge/Commands/Read/ScreenshotScaler.cs:11-17` | 给 LLM 的降采样默认值 |
| 默认笔刷 id | `"circ_5"` | `docs/game-api-notes.md:217`；`InvokePowerCommand.cs:422` | 恢复笔刷兜底 |
| 默认存档目录 | `<persistentDataPath>/saves` | `mod/src/WorldBoxBridge/Commands/Control/GameSavePaths.cs:43` | 与游戏 `generateMainPath("saves")` 一致 |

## C. 算法伪代码/公式

### C.1 主线程帧调度（有界队列 + 双原语）

```text
Tick():                                   # 每 Unity Update 帧由 PlayerLoop 调用一次
  UpdateCount += 1; LastTick = Time.frameCount
  while (job = IncomingJobs.TryDequeue()): ActiveJobs.Add(job)   # 先收新 job
  for i = ActiveJobs.Count-1 downto 0:                            # 再 step 旧 job
    try: finished = !ActiveJobs[i].RunStep()                      # 每帧一次 step
    catch: log; finished = true
    if finished: ActiveJobs.RemoveAt(i); JobSlots.Exit()          # 必归还槽
  for k = 0 .. 31:                                                # maxPerFrame = 32
    if !Queue.TryDequeue(p): return
    if p.IsAlreadyDone(): continue
    if now > p.Deadline: p.OnTimeout(); continue                 # 仅排队超时
    try: p.Run() catch: log
```

来源：`mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:280-351`。`RunPerFrameOnMainThreadAsync` 注册前 `JobSlots.TryEnter()`，满则返回 `DispatcherSaturatedException`（`192-221`）。

### C.2 神力委托选择、半径设置与脉冲路径

```text
Select(hasClick, hasClickPower, hasBrush, hasPowerBrush, hasToggle, radius):
  if radius != null:
    if hasPowerBrush: return (ClickPowerBrushAction, radius)
    if hasBrush:      return (ClickBrushAction, radius)
    return RejectRadiusUnsupported
  if hasClick:      return (ClickAction, null)
  if hasClickPower: return (ClickPowerAction, null)
  if hasPowerBrush: return (ClickPowerBrushAction, MinRadius=1)
  if hasBrush:      return (ClickBrushAction, MinRadius=1)
  if hasToggle:     return (ToggleAction, null)
  return RejectNoDelegates
```

来源：`mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-94`。与游戏内 `PlayerControl.clickPower` 优先级一致：power 委托族优先于 id 委托族，brush 变体优先于非 brush（`docs/game-api-notes.md:213-215`）。

```text
PulsePath.At(index, pulses, x, y, x2, y2):
  if pulses <= 1: return (x, y)
  t  = index / (pulses - 1)            # 0..1 线性
  px = Round(x + (x2 - x) * t)
  py = Round(y + (y2 - y) * t)
  return (px, py)
```

来源：`mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:35-45`。端点先验边界即可覆盖所有插值点，因为舍入插值不超出两端点包围盒（`InvokePowerCommand.cs:248-260`）。

```text
DoPulse(tile):
  if brushId != null: prev = Config.current_brush; Config.current_brush = "circ_" + radius  # setter 更新 current_brush_data
  try: return DynamicInvoke(delegate, args)   # 委托内部按 Config.current_brush_data 遍历 BrushData.pos
  finally: if overrode: Config.current_brush = prev ?? "circ_5"
```

来源：`InvokePowerCommand.cs:360-425`；笔刷内部机制见 `docs/game-api-notes.md:203-236`。

### C.3 资产反射枚举与模板过滤

```text
ListAssets(libraryFieldName, extraFields):
  libField = AssetManager.GetField(libraryFieldName, Static|Public|NonPublic)
  lib      = libField.GetValue(null)
  list     = lib.GetType().GetField("list").GetValue(lib) as IEnumerable
  for item in list:
    id = item.GetType().GetField("id").GetValue(item) as string
    if id == null or id.Length == 0 or id[0] in {'$','_'} : continue      # 模板/内部资产
    entry = { "id": id }
    for f in extraFields:
      v = cachedField(item.GetType(), f).GetValue(item)
      if v != null and v is string|bool|int|long|float|double|Enum: entry[f] = v
    emit entry

Resolve(lib, id):
  return lib.get(id)                                    # 方法反射
  else lib.dict[id] if dict contains id else null
```

来源：`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-128`、`258-298`、`194-210`。

### C.4 Levenshtein 编辑距离（`did_you_mean` 建议）

```text
Levenshtein(a, b):                      # 两行滚动数组，O(|a|*|b|) 时间、O(min(|a|,|b|)) 空间
  if a == b: return 0
  if len(a) < len(b): swap(a, b)        # 令 b 更短
  prev[j] = j for j=0..len(b)
  for i=1..len(a):
    curr[0] = i
    for j=1..len(b):
      cost = (a[i-1] == b[j-1]) ? 0 : 1
      curr[j] = min(curr[j-1]+1, prev[j]+1, prev[j-1]+cost)
    swap(prev, curr)
  return prev[len(b)]
Suggest(input, candidates, limit=5):
  sort candidates by (Levenshtein(input,c) asc, c ordinal asc), take limit
```

来源：`mod/src/WorldBoxBridge/AssetSuggester.cs:12-78`；调用点 `AssetCatalog.Suggest`（`AssetCatalog.cs:149-153`）与各 Action 命令的 `UNKNOWN_ASSET` 分支。

### C.5 截图等比缩放与路径包含判定

```text
Fit(width, height, maxDimension):
  if maxDimension <= 0 or width <= 0 or height <= 0: return (width, height, false)
  longest = max(width, height)
  if longest <= maxDimension: return (width, height, false)
  scale = maxDimension / longest
  return (max(1, Round(width*scale)), max(1, Round(height*scale)), true)
```

来源：`mod/src/WorldBoxBridge/Commands/Read/ScreenshotScaler.cs:45-60`；降采样经 `Graphics.Blit` 到临时 `RenderTexture` 后 `ReadPixels`（`ScreenshotCommand.cs:153-182`）。

```text
ResolveFolder(folder, savesRoot):
  t = trim(folder); if t empty: BAD_ARGS
  if IsFullyQualified(t):
     return Path.GetFullPath(t)                          # Unix 以 '/' 开头；Windows 盘符+分隔符或 UNC
  root = Path.GetFullPath(savesRoot)
  resolved = Path.GetFullPath(Path.Combine(root, t))     # 规范化并折叠 .. 与混合分隔符
  if !(resolved == root or resolved startsWith root + sep): throw BAD_ARGS
  return resolved
```

来源：`mod/src/WorldBoxBridge/Commands/Control/SavePathResolver.cs:49-142`。注意 `GetFullPath` 是词法的，不解析 symlink/junction（同文件 `25-47` 注释）。

```text
ReadBounded(path, maxBytes=256MiB):
  declared = FileInfo(path).Length
  if declared == 0: throw ArgumentException               # FIFO/字符设备//proc 都报 0，打开可能永久阻塞
  if declared > maxBytes: throw ArgumentException
  open FileStream(path, Open, Read, FileShare.ReadWrite)
  data = ReadExactly(declared) or chunked with running-total check
  if stream.Length != declared: throw SaveFileChangedException   # 撕裂读，可重试 → GAME_REJECTED
  return data
```

来源：`mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:61-104`、`122-214`。

## D. 端到端调用链（完整版）

### D.1 `worldbox_invoke_power("fire", x, y, radius=5, pulses=30, x2, y2)`

1. **MCP 输入**：`server/src/worldbox_mcp/tools/action.py:54-72` 把参数打包为 `{power_id, x, y, radius, pulses, x2, y2}`，`BridgeClient.call`（`client.py:75-105`）加 `Authorization: Bearer <token>` 发 `POST /cmd`，HTTP 超时 35s（`client.py:25`）。
2. **认证**：`HttpBridge.RouteAsync` 先检查 `Config.Enabled`（关闭返回 `503 DISABLED`），`Authenticate` 取 Bearer 或 `X-WB-Token`，`AgentRegistry.TryAuthenticate` 用常量时间比较命中 `Agent`，`Session.ContextFor(agent)` 生成 `RequestContext`（`HttpBridge.cs:415-434`、`848-876`；`AgentRegistry.cs:38-53`）。
3. **准入/回合/权限**：`ConcurrencyGate.TryEnterAsync(2s)` 取槽，失败 `503 BUSY` 且不回显 args（`HttpBridge.cs:527-551`）；回合制下 `TurnGate.IsTurnGated` 限制 Action/Control 给当前回合 agent，非 `ActionGlobal` 者被 `409 TURN_NOT_YOURS`（`HttpBridge.cs:560-578`）；命令体内 `ctx.Require(Permission.ActionGlobal)`（`InvokePowerCommand.cs:165`；`ActionPermissions.cs:30`）。
4. **主线程调度**：`RequiresMainThread=true` → `RunOnMainThreadAsync(() => command.ExecuteAsync(...))` 入 `ConcurrentQueue<PendingAction>`（`HttpBridge.cs:584-597`）；handler 不阻塞等待，而是拿到 `Task` 后继续。
5. **下一帧执行**：`MainThreadDispatcher.Tick` 从队列弹出（`MainThreadDispatcher.cs:327-350`），此时动作运行在主线程。
6. **解析与校验**：radius 1–50、pulses 1–200、x2/y2 成对且要求 `pulses>1`；`_catalog.Resolve("powers","fire")` 反射 `AssetManager.powers.get("fire")`；失败则 `UNKNOWN_ASSET` 附 Levenshtein `did_you_mean`（`InvokePowerCommand.cs:180-246`）；`PowerDelegateFields.Read` 读出五个委托（`PowerDelegateFields.cs:60-70`）；`PowerDelegateSelector.Select` 选出 `ClickBrushAction`/`ClickPowerBrushAction`（`PowerDelegateSelector.cs:54-67`）。
7. **笔刷准备**：`Brush.get(5, "circ_")` 克隆 `circ_1` 为 `circ_5` 并重建偏移数组；`BrushAccess` 构造 `"circ_5"` 作为 asset id，仅告警不一致（`BrushAccess.cs:78-109`、`127-168`）。
8. **注册跨帧任务**：`RunPerFrameOnMainThreadAsync` 占 `JobSlots`（上限 32）并把 `PerFrameJob` 放入 `IncomingJobs`；下一帧起进入 `ActiveJobs`，每帧 step 一次（`InvokePowerCommand.cs:476-590`；`MainThreadDispatcher.cs:192-252`、`288-323`）。
9. **逐帧状态变更**：每步先做四类守护——回合是否结束（`turn_ended`）、`Config.worldLoading` 或 `tiles_map` 引用是否变化（`world_changed`）、是否超过 25s（`deadline`）、是否抛异常（`error`）；然后 `PulsePath.At` 取本帧坐标，`DoPulse` 围绕委托调用切换/恢复 `Config.current_brush`，委托内部对 `BrushData.pos` 每个偏移格施加火焰效果，修改 `WorldTile.main_type/top_type`、可能生成/杀伤 `Actor`、更新 `MapStats` 与各管理器集合（`InvokePowerCommand.cs:477-555`；`docs/game-api-notes.md:207-215`）。
10. **聚合返回**：完成或提前停止时 `onCompleted` 输出 `{power_id,x,y,pulses,pulses_applied,accepted_count,via,stopped?,error_code?,x2?,y2?,radius?,brush?}`（`InvokePowerCommand.cs:556-588`）；`HttpBridge.SuccessResponse` 加 `ok:true, result, tick=LastTick`（`HttpBridge.cs:763-776`）；Python 侧解码返回 MCP 客户端（`client.py:122-129`）。
11. **渲染/观察/存档**：世界变化由 Unity 渲染循环在后续帧显示；AI 可用 `worldbox_screenshot` 抓最后一帧（主线程 `ScreenCapture.CaptureScreenshotAsTexture` → 最长边 1280 等比缩放 → JPEG q80/base64，`ScreenshotCommand.cs:112-150`；`tools/read.py:135-149`）或用 `worldbox_get_tile`/`worldbox_get_world_state` 读取新状态（`GetTileCommand.cs:70-109`；`GetWorldStateCommand.cs:37-91`）；需要落盘时 `worldbox_save_world(folder)` 解析路径后 `SaveManager.saveWorldToDirectory` 在主线程写出 `<persistentDataPath>/saves/<folder>/map.wbox`（`SaveWorldCommand.cs:79-149`）。

### D.2 `worldbox_paint_tile(x, y, tile_id="lava0", radius=10)`

`tools/action.py:116-128` → `POST /cmd` → 认证/准入/回合门 → 主线程 `PaintTileCommand`：`ctx.Require(ActionPermissions.PaintTile=ActionGlobal)` → 预校验 tile/top_tile 资产（失败 `UNKNOWN_ASSET`+建议）→ 读 `MapBox.width/height` → 双重循环 `dy∈[-r,r]`、`dx∈[-r,r]` 且 `dx²+dy²≤r²`，`GetTileAt` 从 `tiles_map[x,y]` 取对象（越界/空跳过并计 `skipped`）→ 反射调用 `WorldTile.setTileType(string)`（可选 `setTopTileType(asset,true)`），游戏内部完成查找、脏标记、邻接重算与统计更新 → 返回 `{center,radius,tile_id,top_id,painted,skipped}`（`PaintTileCommand.cs:94-215`；`WorldAccess.cs:168-189`）。下一渲染帧网格按新地形绘制；`get_tile` 与 `save_world` 立即可见新状态。

## E. 证据锚点索引（符号 + 路径:行号）

1. `MapBox.instance` 单例与网格字段 — `docs/game-api-notes.md:18-29`
2. `World.world` / `World.world_era` 别名 — `docs/game-api-notes.md:31-36`
3. `AssetManager` 静态库清单（14 个已用 + future）— `docs/game-api-notes.md:45-66`
4. `AssetLibrary<T>` 的 `list`/`dict`/`get`/`total_items` — `docs/game-api-notes.md:70-83`
5. `Asset.id` 与 `isTemplateAsset()` 过滤约定 — `docs/game-api-notes.md:100-111`
6. `TileLibrary` 静态分带与 `array_tiles`(256) — `docs/game-api-notes.md:121-133`
7. `TileTypeBase` 的 `step_action`/`unit_death_action`/`force_edge_variation` — `docs/game-api-notes.md:137-144`
8. `CoreSystemManager<,>` 的 `HashSet` + `IEnumerable` + `Count` — `docs/game-api-notes.md:163-180`
9. 动作配方表（paint/spawn/power/pause/speed/generate/save/load/screenshot）— `docs/game-api-notes.md:187-199`
10. 笔刷委托内部扩展、优先级与 `circ_N` 克隆 — `docs/game-api-notes.md:203-236`
11. 速度目录 10 档与 `x40` 实际 20× — `docs/game-api-notes.md:248-267`
12. 11 条 gotcha（HttpListener、IPAddress.Parse、MonoBehaviour、getSimpleList、ValueTuple、GetMethod、委托、NRE、版本串、依赖升级、deadline）— `docs/game-api-notes.md:271-348`
13. 资产库 vs 活体管理器对照表 — `docs/game-api-notes.md:351-361`
14. `Plugin.Awake` 装配顺序 — `mod/src/WorldBoxBridge/Plugin.cs:34-106`
15. `Plugin.OnDestroy` 忽略与 `OnApplicationQuit` 释放 — `mod/src/WorldBoxBridge/Plugin.cs:108-133`
16. `RegisterCommands` 28 命令注册清单 — `mod/src/WorldBoxBridge/Plugin.cs:139-203`
17. `MainThreadDispatcher.Bootstrap` PlayerLoop 注入 — `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:94-116`
18. `MainThreadDispatcher.Tick` 每帧顺序与上限 — `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:280-351`
19. `RunPerFrameOnMainThreadAsync` 与 `JobSlots` — `mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:69-84`、`192-252`
20. `WorldAccess.MapBoxInstance` / `Width` / `Height` / `WorldSeed` — `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-116`
21. `WorldAccess.GetTileAt` 二维数组索引与边界 — `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:168-189`
22. `WorldAccess.GetSimpleList` / `GetManagerCount` — `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:228-257`
23. `WorldAccess.CachedField/Property/Method` 继承链查找 — `mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:263-370`
24. `AssetCatalog.ListAssets` 与模板过滤 — `mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-95`
25. `AssetCatalog.LibraryView` 缓存字段 — `mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:217-332`
26. `GameRefs.Type/Method/Field/Property` 并发缓存 — `mod/src/WorldBoxBridge/Reflection/GameRefs.cs:27-167`
27. `GameRefs.ResolveParameterless` 规避 AmbiguousMatch — `mod/src/WorldBoxBridge/Reflection/GameRefs.cs:84-113`
28. `BrushAccess.TryEnsureCircleBrush` 与 id 告警 — `mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:78-168`
29. `GameUiAccess.IsWindowActive/CurrentWindowId/HideAllWindows` — `mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs:42-98`
30. `GameUiAccess.SetDisableStartupWindow` — `mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs:115-157`
31. `GameSpeedAccess.CurrentSpeedId` — `mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs:31-62`
32. `VersionDetector.Detect` 与 `Assembly-CSharp.dll` SHA256 — `mod/src/WorldBoxBridge/Reflection/VersionDetector.cs:25-65`
33. `InvokePowerCommand.ExecuteAsync` 校验与解析 — `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-340`
34. `InvokePowerCommand` 脉冲运行与四类停止守护 — `mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:459-590`
35. `PowerDelegateSelector.Select` 决策矩阵 — `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:45-94`
36. `PulsePath.At` 线性插值 — `mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:35-45`
37. `PowerDelegateFields.Read` 五委托快照 — `mod/src/WorldBoxBridge/Commands/Action/PowerDelegateFields.cs:60-87`
38. `SpawnCommand` `spawnNewUnit` 8 参调用与重载匹配 — `mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs:173-269`
39. `PaintTileCommand` 欧氏圆盘与 `setTileType` 反射 — `mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:153-253`
40. `ActionPermissions` 权限常量 — `mod/src/WorldBoxBridge/Commands/Action/ActionPermissions.cs:16-39`
41. `GetWorldStateCommand` 快照与 `MapStats` 读取 — `mod/src/WorldBoxBridge/Commands/Read/GetWorldStateCommand.cs:37-91`
42. `GetTileCommand` 读取 `main_type/top_type/Height/_units` — `mod/src/WorldBoxBridge/Commands/Read/GetTileCommand.cs:70-109`
43. `ListKingdomsCommand` 投影字段 — `mod/src/WorldBoxBridge/Commands/Read/ListKingdomsCommand.cs:70-117`
44. `ListCitiesCommand` 投影与迷雾 — `mod/src/WorldBoxBridge/Commands/Read/ListCitiesCommand.cs:70-111`
45. `QueryActorsCommand` 过滤/分页 — `mod/src/WorldBoxBridge/Commands/Read/QueryActorsCommand.cs:92-247`
46. `GetUiStateCommand` 与 `UiStateReport.From` — `mod/src/WorldBoxBridge/Commands/Read/GetUiStateCommand.cs:48-67`；`UiStateReport.cs:52-67`
47. `ScreenshotCommand` 截图/降采样/销毁 — `mod/src/WorldBoxBridge/Commands/Read/ScreenshotCommand.cs:112-182`
48. `ScreenshotScaler.Fit` — `mod/src/WorldBoxBridge/Commands/Read/ScreenshotScaler.cs:45-60`
49. `PauseCommand`/`ResumeCommand` — `mod/src/WorldBoxBridge/Commands/Control/PauseCommand.cs:41-96`
50. `SetSpeedCommand` — `mod/src/WorldBoxBridge/Commands/Control/SetSpeedCommand.cs:88-129`
51. `GenerateWorldCommand` 生成入口与 zone 范围 — `mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:14-24`、`96-137`
52. `SaveWorldCommand` 预检与保存调用 — `mod/src/WorldBoxBridge/Commands/Control/SaveWorldCommand.cs:89-149`
53. `LoadWorldCommand` 线程归属与 `bytes_b64` — `mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-56`、`93-221`
54. `SavePathResolver.ResolveFolder/ResolveMapFile` — `mod/src/WorldBoxBridge/Commands/Control/SavePathResolver.cs:49-181`
55. `SaveFileReader.ReadBounded` — `mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:61-104`
56. `GameSavePaths.Capture` 主线程采样 — `mod/src/WorldBoxBridge/Commands/Control/GameSavePaths.cs:33-56`
57. `DismissWindowCommand` 与 `WindowDismissal.Run` — `mod/src/WorldBoxBridge/Commands/Control/DismissWindowCommand.cs:37-58`；`WindowDismissal.cs:53-64`
58. `ListPowersCommand` 标志推导 — `mod/src/WorldBoxBridge/Commands/Discovery/ListPowersCommand.cs:66-116`
59. `ListActorsCommand`/`ListTilesCommand`/`ListSpeedsCommand` 附加字段 — `mod/src/WorldBoxBridge/Commands/Discovery/ListActorsCommand.cs:15-24`；`ListTilesCommand.cs:15-21`；`ListSpeedsCommand.cs:20-26`
60. `HttpBridge.ExecuteCommandAsync` 准入/回合门/双分支/兜底 — `mod/src/WorldBoxBridge/Http/HttpBridge.cs:496-729`
61. `HttpBridge.RouteAsync` 认证与路由 — `mod/src/WorldBoxBridge/Http/HttpBridge.cs:410-458`
62. `HttpBridge.CapabilitiesResponse` — `mod/src/WorldBoxBridge/Http/HttpBridge.cs:731-761`
63. `BridgeConfig` 配置与 loopback 断言 — `mod/src/WorldBoxBridge/BridgeConfig.cs:25-107`
64. `SessionLoader.Load/ParseAgent` — `mod/src/WorldBoxBridge/Session/SessionLoader.cs:39-191`
65. `AgentRegistry.TryAuthenticate/FixedTimeEquals` — `mod/src/WorldBoxBridge/Session/AgentRegistry.cs:38-70`
66. `Permission` 位掩码与角色默认 — `mod/src/WorldBoxBridge/Session/Permission.cs:5-60`
67. `RequestContext.Require/CanSeeKingdom` — `mod/src/WorldBoxBridge/Session/RequestContext.cs:33-94`
68. `TurnGate.IsTurnGated` 与 `AlwaysAllowed` — `mod/src/WorldBoxBridge/Commands/TurnGate.cs:27-44`
69. `TurnOrder` 轮转锁 — `mod/src/WorldBoxBridge/Session/TurnOrder.cs:49-77`
70. `MessageBus.Send/Deliver/Recv` — `mod/src/WorldBoxBridge/Session/MessageBus.cs:67-160`
71. `SendMessageCommand`/`RecvMessagesCommand` — `mod/src/WorldBoxBridge/Commands/Bus/SendMessageCommand.cs:63-110`；`RecvMessagesCommand.cs:64-101`
72. `ObjectiveStatusCommand` 指标快照 — `mod/src/WorldBoxBridge/Commands/Meta/ObjectiveStatusCommand.cs:70-115`
73. `HealthCommand` 负载 — `mod/src/WorldBoxBridge/Commands/HealthCommand.cs:41-63`
74. `ConcurrencyGate` — `mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:26-70`
75. `AssetSuggester.Suggest/Levenshtein` — `mod/src/WorldBoxBridge/AssetSuggester.cs:12-78`
76. `ErrorCode` 全部常量 — `mod/src/WorldBoxBridge/Http/ErrorCode.cs:15-37`
77. `ICommand.RequiresMainThread` 线程注释 — `mod/src/WorldBoxBridge/Commands/ICommand.cs:28-55`
78. Python `build_server` — `server/src/worldbox_mcp/server.py:25-61`
79. Python `BridgeClient` 超时与错误解码 — `server/src/worldbox_mcp/client.py:25-129`
80. Python `load_settings`/自动发现 — `server/src/worldbox_mcp/config.py:65-106`
81. Python `load_settings` Windows 候选路径 — `server/src/worldbox_mcp/config.py:29-35`
82. Python `BridgeError`/TransportError 继承 `ToolError` — `server/src/worldbox_mcp/errors.py:21-77`
83. 工具注册 `tools/read.py`/`action.py`/`control.py`/`discovery.py`/`meta.py`/`bus.py` — 各文件
84. 测试链接源码清单 — `mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj:24-52`
85. 兼容矩阵 0.6.0 🔵 / 0.4.0 ✅ / 0.3.x ❌ — `docs/compatibility.md:5-14`
86. 每日 Steam build 监控说明 — `docs/compatibility.md:18-20`
87. 构建基线 build id `19962337` — `.github/worldbox-build-baseline.txt:1`
88. 债务与真机阻塞清单 — `TODOS.md:141-223`
89. 开发/测试/生成文档命令 — `docs/development.md:79-150`
90. 多智能体角色权限表与迷雾规则 — `docs/multi-agent.md:110-171`

## F. 术语 / 枚举速查

**Permission（`[Flags]`，`mod/src/WorldBoxBridge/Session/Permission.cs:5-47`）**

| 位 | 值 | 含义 |
|---|---|---|
| None | 0 | 无 |
| ReadAll | 1<<0 | 读取全部信息（绕过迷雾） |
| ReadOwnFaction | 1<<1 | 读取己方势力 |
| ActionGlobal | 1<<2 | 地图级动作（`invoke_power`、`paint_tile`） |
| ActionFaction | 1<<3 | 己方动作（`spawn` 的任一可选位） |
| ControlWorld | 1<<4 | 破坏性生命周期（generate/save/load），仅 God |
| SendMessage | 1<<5 | 1 对 1 发消息 |
| RecvMessage | 1<<6 | 收消息 |
| SendBroadcast | 1<<7 | 广播 `to="*"`（God/Narrator） |
| AdvanceTime | 1<<8 | 非破坏性时间流控（pause/resume/set_speed/dismiss_window；活跃玩家角色含 FactionPlayer，观众角色不含） |

角色默认：`God` = 全部；`FactionPlayer` = ReadOwnFaction\|ActionFaction\|SendMessage\|RecvMessage\|AdvanceTime；`Observer` = ReadAll\|ReadOwnFaction\|SendMessage\|RecvMessage；`Narrator` = ReadAll\|ReadOwnFaction\|SendMessage\|RecvMessage\|SendBroadcast（`Permission.cs:34-59`）。

**AgentRole**：`God`、`FactionPlayer`（JSON 别名 `faction`/`player`）、`Observer`、`Narrator`；线上字符串小写 snake_case（`AgentRole.cs:3-26`；`SessionLoader.cs:136-146`）。

**ErrorCode → HTTP**（`HttpBridge.cs:672-690`；`HttpBridge.cs:416-457`）：`UNKNOWN_COMMAND` 404、`BAD_ARGS` 400、`UNKNOWN_ASSET` 400（带 `did_you_mean`）、`OUT_OF_BOUNDS` 400、`GAME_REJECTED` 422、`GAME_CRASH` 500、`MAIN_THREAD_TIMEOUT` 504、`UNAUTHORIZED` 401、`DISABLED` 503、`BUSY` 503、`PERMISSION_DENIED` 403、`FACTION_SCOPE_VIOLATION` 403（保留永不抛）、`TURN_NOT_YOURS` 409；`ErrorCode.cs:27` 另有 `INTERNAL`。

**PowerDelegatePath**：`ClickAction`、`ClickPowerAction`、`ClickBrushAction`、`ClickPowerBrushAction`、`ToggleAction`、`RejectNoDelegates`、`RejectRadiusUnsupported`（`PowerDelegateSelector.cs:4-17`）。签名：`click_action`/`click_brush_action` 为 `bool (WorldTile, string powerId)`；`click_power_action`/`click_power_brush_action` 为 `bool (WorldTile, GodPower)`；`toggle_action` 为 `void (string powerId)`（`docs/game-api-notes.md:193`）。

**CommandCategory**：`Meta`、`Discovery`、`Action`、`Read`、`Control`、`Bus`（`Commands/CommandCategory.cs`）。

**HTTP 接口**：`GET /health`（需认证，走 `health` 命令，30 线程池执行）、`POST /cmd`（`{name,args}`）、`GET /capabilities`（需认证但不经准入/命令，读注册表）（`HttpBridge.cs:436-457`、`731-761`）；头：`Authorization: Bearer <token>` 优先、`X-WB-Token: <token>` 兼容（`HttpBridge.cs:863-876`）；响应：`{ok:true,result,tick}` 或 `{ok:false,error:{code,message,command,args,did_you_mean?,exception?}}`（`HttpBridge.cs:763-807`）。

**速度档**：`slow_mo`(0.5)、`x1`、`x2`、`x3`、`x4`、`x5`、`x10`、`x15`、`x20`、`x40`(实际 20)（`docs/game-api-notes.md:250-267`）。

**MCP 工具前缀**：全部工具名以 `worldbox_` 开头避免与其他 MCP server 冲突（`tools/meta.py:18-21`）。29 工具 = Meta 6 + Discovery 4 + Action 3 + Read 7 + Control 7 + Bus 2（`docs/index.md:25-34`）。

**模拟 vs 帧**：`tick` 在桥中等于 `Time.frameCount`（`MainThreadDispatcher.cs:51`、`283`）；`get_world_state.paused` 是 `MapBox.isPaused()` 有效暂停（`WorldAccess.cs:146-162`）；`get_ui_state` 拆分 `config_paused`/`window_active`/`effective_paused`/`world_loading`（`GetUiStateCommand.cs:56-66`）。

## G. 未验证项与局限

1. **非权威来源**：`docs/game-api-notes.md:3-11` 自述是“working notes, not authoritative documentation”，基于 WorldBox 0.51.2、Unity 2022.3.60f1 Mono、`Assembly-CSharp.dll` SHA256 `51d275f0168be2f6ca26341ab292406714e694e0270eafcb25b999d5df6dd69f`、ilspycmd 8.2.0.7535，最后验证时间 2026-05-16（对 v0.1.1）；不是游戏官方 API 文档。
2. **缺失引用**：`docs/game-api-notes.md:66` 指向 `scratch/AssetManager.cs`（约 150 个静态字段的完整转储），该文件不在仓库中，无法核对 `AssetManager` 全集。
3. **WorldBox 内部未记录内容**：模拟 tick 频率与系统更新顺序；世界生成算法（噪声/板块/侵蚀/水文/气候/生物群系/资源）；Actor AI（需求/目标/计划/行为树/GOAP/寻路/群体）；文化、宗教、村庄、氏族、经济、贸易、外交、战争、健康、人口增长；`WorldLaws`、`WorldAgeAsset`、`BiomeLibrary`、`TerraformLibrary`、`BuildingLibrary`、`ItemLibrary`、`ProjectileLibrary`、`EffectsLibrary`、`SpellLibrary`、`DisasterLibrary` 的字段与规则；339 个 `GodPower` 的具体行为；`TileStepAction`/`WorldAction` 的规则；渲染与地图层实现。以上只能从桥的间接线索推断，均未验证。
4. **待真机确认项**（`TODOS.md:115-125`、`141-223`）：`load_world` 真实载入路径（path 与 bytes_b64）；`IsWorldLoading` 预检（load_world 缺失）；`Brush.get(int, string)` 的返回类型；`invoke_power` 的两处未测守护；`SaveFileReader` 拒绝逻辑只在 Linux/.NET 8 探针测量过，与插件 Mono net462 运行时不同；存档读取无 deadline；accept 循环无连接上限、`ReadAsync` 无读超时；权限/回合门晚于准入导致被拒者占槽；`GameRefs` 缓存键不含 flags；取消可能被误报为 60s 超时；`save_world` 仍在主线程阻塞。
5. **版本发布状态**：`v0.5.0`、`v0.6.0` 仅静态证据（🔵），最后一次真机 ✅ 为 0.4.0（`docs/compatibility.md:7-9`）；main 比 0.6.0 多 #68/#70，0.7.0 未发布（`CLAUDE.md` Status；`TODOS.md:8-12`）。0.3.0–0.3.3 发布 DLL 无法加载（❌）。
6. **文档/代码不一致**：`GetTileCommand.cs:26-27` 描述含 `kingdom_id, city_id` 但实现不返回；`docs/architecture.md:127` 写 `HttpListener` 实为 `TcpListener`；`docs/protocol.md:130` 称 Python server 启动时消费 `/capabilities`，实际 `server.py:25-61` 静态注册；`ErrorCode.INTERNAL` 未列入命令参考错误表。
7. **本次调研边界**：只读 `repos/32-worldbox-mcp`，未运行任何仓库脚本或构建，未联网；未逐行阅读全部 15 个测试类、安装脚本、`scripts/gen-docs.py` 实现与全部示例；git 历史仅 1 个提交，演化信息来自文档自述。

## H. 额外经验、反例与可迁移模式清单

以下条目是从源码注释、TODOS/CHANGELOG、文档限制中再提炼出的工程经验，按“现象—原因—做法/反例—锚点”记录，供自研项目避坑与选型参考。

1. **把主线程 API 的“第一次读取”移到启动期**：`Application.persistentDataPath` 与 `Application.unityVersion` 都只能在主线程读取，而 `load_world` 的路径解析要在 HTTP 线程做；解决方式是在 `Plugin.Awake` 采样后经 `GameSavePaths.Capture` 存入 `volatile` 静态字段（`Commands/Control/GameSavePaths.cs:23-56`；`Plugin.cs:42-46`）。反例：若在 HTTP 线程按需读取会抛 `get_persistentDataPath can only be called from the main thread`（`GameSavePaths.cs:9-13`）。
2. **排队 deadline 不能当执行看门狗**：`MainThreadDispatcher.Tick` 只在 `pending.Run()` 之前检查 `DateTime.UtcNow > Deadline`，动作一旦开始就不可中断；因此任何阻塞 I/O 放进主线程队列都会冻结游戏，且日志里无异常（`Threading/MainThreadDispatcher.cs:30-35`、`337-341`；`docs/game-api-notes.md:338-347`）。可迁移规则：队列超时只保护排队延迟，长任务必须自行限时（如 `PulseRunBudget=25s`）。
3. **`Task.Run` 包一层是为了让兜底覆盖同步段**：`RequiresMainThread=false` 的命令若内联调用，会在 handler 里同步跑完直到第一个 `await`；`load_world` 的整文件读取就在这一段，内联时 60s 兜底根本来不及建立（`Http/HttpBridge.cs:598-627`；`TODOS.md:22-33`）。教训：给“可能阻塞的同步代码”加超时，必须先让它运行在可被计时器观察的独立任务上。
4. **主线程命令内 `await` 的陷阱**：`RequiresMainThread=true` 只保证方法起始在线程；Unity 安装的 `UnitySynchronizationContext` 会把 `await` 续体泵回主线程，但该续体不受调度器 deadline 与 `maxPerFrame` 约束；`ConfigureAwait(false)`/`Task.Run` 则会离开主线程（`Commands/ICommand.cs:32-54`；`TODOS.md:57-63`）。规则：主线程命令写成同步体返回 `Task.FromResult`，跨帧等待统一用 `RunPerFrameOnMainThreadAsync`。
5. **反射不要用 `GetMethod(name, flags)` 的无参数类型重载**：遇到同名重载会抛 `AmbiguousMatchException`，而 `Actor.getName`、`WorldTile.setTileType` 都有重载；`WorldAccess.CachedMethod` 与 `GameRefs.ResolveParameterless` 都改为枚举候选、按参数类型或参数个数匹配（`Reflection/WorldAccess.cs:309-370`；`Reflection/GameRefs.cs:84-113`）。反例：早期只改 `WorldAccess` 而 `GameRefs` 仍可能返回 null/抛异常。
6. **缓存键必须包含查找条件**：`GameRefs` 以 `$"{owner.FullName}.{name}"` 作键、不含 `BindingFlags`，且 `FullName` 对某些构造类型为 null，会让不同 flags 的查找共享第一个结果（包括缓存的 null）；`TODOS.md:198-206` 记录该缺陷（`Reflection/GameRefs.cs:64-66`、`125-127`、`152-154`）。自研若做反射/序列化缓存，键应包含类型标识、成员名、flags 与参数类型列表。
7. **`System.ValueTuple` 在 Unity Mono/net462 上可能加载失败**：项目在 `WorldAccess.MapDimensions`、`AssetCatalog.TypeFieldKey`、`HttpBridge.HeaderReadResult`、`PowerDelegateSelector.Choice`、`DismissResult` 等多处自定义 `readonly struct` 替代元组（`Reflection/WorldAccess.cs:193-203`；`Reflection/AssetCatalog.cs:231-248`；`Http/HttpBridge.cs:339-351`；`Commands/Action/PowerDelegateSelector.cs:31-43`）。自研若面向 net462/Mono，签名、字段与字典键避免 `ValueTuple`。
8. **Unity Mono 下的网络监听坑**：`HttpListener` 与 `new TcpListener(IPAddress.Parse("127.0.0.1"), port)` 都可能“报告已监听但实际未绑定”；必须用 `TcpListener` + `IPAddress.Loopback` 常量，并在 35s 读写超时下只实现最小 HTTP/1.1 子集（`Http/HttpBridge.cs:20-34`、`101-117`；`docs/game-api-notes.md:276-289`）。
9. **Mod 依赖必须对齐宿主捆绑程序集**：游戏自带 `Newtonsoft.Json-for-Unity 13.0.2`，NuGet 13.0.4 新增 `JToken.ToString(Formatting)` 重载导致运行时 `MissingMethodException`；HarmonyX 2.16 引入的 `MonoMod.Backports` 不在 BepInEx 5.4.23 中导致 `Chainloader.Start` 抛 `FileNotFoundException`（`mod/Directory.Packages.props:24-28`；`docs/game-api-notes.md:326-336`；`docs/compatibility.md:10`）。规则：钉死版本、提交 lockfile、不引未用包、变更后检查 DLL 引用并做一次真实 `/capabilities`。
10. **跨进程长动作返回“部分聚合”而非整体报错**：`invoke_power(pulses)` 在回合结束/世界替换/25s 预算/异常时停止并返回 `{pulses_applied, accepted_count, stopped, error_code?, error_message?}`，因为世界可能已被修改一部分，整体 500 会丢失已完成计数（`Commands/Action/InvokePowerCommand.cs:459-590`）。自研的持续施法、时间轴、批量地形编辑都应返回已完成数量与停止原因。
11. **用引用身份判断“世界是否被替换”**：`generate_world`/`load_world` 会整体替换 `MapBox.tiles_map` 数组而非原地修改；多帧任务保存开始时数组引用并在每帧 `ReferenceEquals` 比较，配合 `Config.worldLoading` 识别世界切换（`InvokePowerCommand.cs:497-507`、`593-616`）。比比较尺寸或内容更便宜且不易误判。
12. **路径安全用解析后的包含判定，不用字符串规则**：`Path.IsPathRooted` 在 Windows 对 `C:foo` 返回 true、在 Linux 把 `C:` 当普通文件名，前缀规则两次被绕过；最终用 `Path.GetFullPath` 规范化后与根目录带尾分隔符做 `StartsWith(Ordinal)` 比较，并承认不解析 symlink（`Commands/Control/SavePathResolver.cs:25-47`、`49-142`）。自研做存档导入/导出或 Mod 路径校验应直接复用该模式。
13. **特殊文件先 `stat` 再打开**：`FileInfo(path).Length == 0` 可识别 FIFO、字符设备、`/proc` 项，避免 `open` 永久阻塞；同时用 `FileInfo.Length` 预判超大文件（256 MiB 上限），读取结束后再比对 `stream.Length` 检测并发写入造成的撕裂（`Commands/Control/SaveFileReader.cs:22-104`）。自研凡是“接受外部路径并读入内存”的接口都应加这三道检查。
14. **UI/窗口是隐式暂停源**：WorldBox 的有效暂停是 `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`，启动后的 `welcome` 窗会让模拟一直停着；桥在 `Awake` 写 `Config.disable_startup_window`，并提供 `get_ui_state` 区分 `config_paused`/`window_active`/`effective_paused`/`world_loading` 与 `dismiss_window` 解除（`Reflection/GameUiAccess.cs:12-15`、`115-157`；`Commands/Read/UiStateReport.cs:52-67`；`Commands/Control/WindowDismissal.cs:42-65`）。自研调试面板/无人值守模式要把“界面阻塞”与“用户暂停”分开建模。
15. **笔刷半径经全局 `Config.current_brush` 传递，必须成对保存/恢复**：委托内部读取 `Config.current_brush_data`，桥在调用前后设置并恢复玩家原选择，null 时回退 `"circ_5"`，且用独立 `overrodeBrush` 标志区分“未设置”与“原值为 null”（`Commands/Action/InvokePowerCommand.cs:360-425`；`docs/game-api-notes.md:216-236`）。反例：若直接信任 `Brush.get` 返回 id 或忘记恢复，玩家 UI 会停留在合成笔刷上。
16. **发现与执行共用同一决策函数**：`list_powers` 用 `PowerDelegateSelector.Select` 的两个探针推导能力标志，而 `invoke_power` 用同一函数选择委托，从结构上杜绝“文档说有、调用说无”的漂移（`Commands/Discovery/ListPowersCommand.cs:87-115`；`Commands/Action/PowerDelegateSelector.cs:45-94`）。自研做能力清单/技能栏/AI 工具描述时，应让能力描述与执行器引用同一策略函数。
17. **错误分类决定可恢复性**：`UNKNOWN_ASSET`（带 `did_you_mean`）、`BAD_ARGS`、`OUT_OF_BOUNDS`、`GAME_REJECTED`（游戏逻辑拒绝，如怪物落水/存档仍在加载）、`GAME_CRASH`、`MAIN_THREAD_TIMEOUT`、`BUSY`（可重试）、`PERMISSION_DENIED`、`TURN_NOT_YOURS` 各自映射 HTTP 状态，客户端只对 `BUSY`/`GAME_REJECTED`（部分）重试（`Http/HttpBridge.cs:672-690`；`docs/command-reference.md:95-128`；`server/src/worldbox_mcp/errors.py:21-77`）。自研控制面不要把所有失败都返回 500。
18. **把“未验证”显式写进发布物**：`docs/compatibility.md` 用 ✅/🔵/⚠️/❌ 区分“真机通过/仅静态证据/部分命令禁用/不可用”，0.3.0–0.3.3 因 DLL 不加载标 ❌，0.5.0/0.6.0 标 🔵，并说明空行会掩盖问题（`docs/compatibility.md:3-20`）。自研的 Mod/插件发布也应维护同等矩阵，避免“CI 绿=能加载”的误判。
19. **测试依赖边界用“链接源码”显式声明**：`WorldBoxBridge.Tests.csproj` 不引用 Mod 工程，逐条 `<Compile Include>` 26 个零 Unity 依赖文件；这既是测试清单也是“哪些逻辑可脱离引擎验证”的边界（`mod/tests/WorldBoxBridge.Tests/WorldBoxBridge.Tests.csproj:9-52`；`docs/development.md:86-88`）。自研若做 Unity Mod，可复用该策略在裸 CI 跑纯逻辑回归。
20. **文档计数与示例由脚本生成并 CI 校验**：工具数曾在 6 个文件手写并漂移 3 次，最终由 `scripts/gen-docs.py` 从 MCP server 注册表与 C# 源码推导并重写生成区，`--check` 拦截漂移（`docs/development.md:127-150`）。自研的工具/技能/命令数量、示例响应、版本号等“多处陈述的同一事实”应机器生成而非手抄。

## I. 阅读建议与复用路径

若时间有限，建议按以下顺序复用本仓库：

1. **先看决策与反例**：`notes/implemented/architecture/2026-12-17-most-worth-copying-decision-three-primitives-and-discovery.md`（三原语+发现）、`notes/implemented/architecture/2026-12-17-playerloop-main-thread-dispatcher.md`（调度器）、`notes/rejected/architecture/2026-12-17-main-thread-save-read-relying-on-queue-deadline.md`（把 I/O 放主线程的踩坑路线）、`notes/implemented/architecture/2026-12-17-two-registry-asset-vs-live-manager.md`（资产/活体双注册表）。
2. **再看 WorldBox 内部模型**：`REPORT.md` §1.4 推断架构图、§3–§6、本附录 A 表；原始证据优先读 `docs/game-api-notes.md`（注意它是第三方反编译笔记，非官方文档）。
3. **工程化模板**：主线程调度器 `MainThreadDispatcher.cs`、HTTP 桥与准入 `HttpBridge.cs`、安全存档读取 `SaveFileReader.cs`/`SavePathResolver.cs`、纯逻辑测试 `WorldBoxBridge.Tests.csproj`。
4. **对自研 WorldBox-like 的五支柱落点**：网格/环境 → 双层 tile + `zone×64` + `step_action` 数据驱动；实体/AI 调度 → `HashSet` 管理器 + `current_tile`/`_units` 双向引用 + 主线程帧预算；宏观演化 → 实时计数与终身上限、种族模板与活体王国分离、只读指标快照；数据驱动/存档/Mod → `AssetLibrary<T>` 统一契约 + 原生存档格式 + 字节流载入 + 有界读取；性能/并行 → 反射缓存、每帧上限、准入闸、截图降采样、把阻塞 I/O 移出主线程。

