# Agent Note: 区分资产模板库与活体实体管理器，统一用 IEnumerable 遍历

Status: implemented

## Problem

WorldBox 内部存在两类同名易混的注册表：`AssetManager` 上的静态资产库（`tiles`、`actor_library`、`powers`、`kingdoms` 等，存的是模板/定义）与 `MapBox.instance` 上的活体管理器（`units`、`kingdoms`、`cities`，存的是世界里当前存在的实例）。桥需要用同一套反射代码解答“这个版本有哪些 tile/actor/power id”（发现）以及“世界现在有多少演员/王国/城市”（观察）。项目早期通过反射调用 `getSimpleList()` 遍历管理器，但该方法只存在于 `SimSystemManager`（演员）一支，`MetaSystemManager`（王国/城市）没有定义它，导致 `list_kingdoms`、`list_cities`、`get_world_state` 的计数恒为 0，而王国实际上活着（`docs/compatibility.md:14` 记录 0.1.0 的缺陷）。同时，不同资产库的实例类型各异，需要一种不按类特化的遍历与字段提取方式。

## Decision

**资产侧**：`AssetCatalog` 把 `AssetManager` 的静态字段名当作字符串参数，通过 `GameRefs.Type("AssetManager")` 取类型、`GetField(name, Static|Public|NonPublic)` 取库对象；所有库遵循统一契约 `AssetLibrary<T>`：`List<T> list` 存全部资产、`[NonSerialized] Dictionary<string,T> dict` 做 id 查找、`get(string)` 未命中返回 null、`total_items => list.Count`；每个资产继承 `Asset` 并有 `string id`（`docs/game-api-notes.md:70-115`）。`LibraryView` 每个库缓存 `list` 字段、`dict` 字段、`get(string)` 方法、按具体 item 类型缓存 `id` 字段与任意附加字段（`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:217-332`）。`ListAssets/ListIds` 过滤 `id` 以 `$` 或 `_` 开头的模板/内部资产，附加字段只保留 `string/bool/int/long/float/double/Enum` 等可 JSON 序列化的基础类型（`AssetCatalog.cs:46-128`、`194-210`）；`Resolve` 优先调 `get(string)`，失败再走 `dict`（`AssetCatalog.cs:274-298`）。

**活体侧**：`CoreSystemManager<TObject,TData>` 实现 `IEnumerable<TObject>` 与非泛型 `IEnumerable`，`Count` 是基类属性，底层存储为私有 `HashSet<TObject>`；`SimSystemManager`（演员）与 `MetaSystemManager`（王国/城市）都继承它（`docs/game-api-notes.md:151-183`）。`WorldAccess.GetSimpleList` 将被管对象转为非泛型 `IEnumerable` 枚举并快照为 `List<object>`；`GetManagerCount` 缓存并读取 `Count` 属性（`mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:216-257`）。所有读取命令（`list_kingdoms`、`list_cities`、`query_actors`、`objective_status`、`get_world_state`）一律走这两个方法，不再反射 `getSimpleList()`。

**模板与实例严格分家**：`AssetManager.kingdoms` 是王国模板（实际是种族定义），活体王国在 `MapBox.instance.kingdoms`；`AssetManager.actor_library` 是演员模板，活体演员在 `MapBox.instance.units`；`AssetManager.tiles` 是瓦片模板，活体瓦片在 `MapBox.instance.tiles_map[x,y]`。`list_tiles/list_actors/list_powers/list_speeds` 读资产侧，`list_kingdoms/list_cities/query_actors/get_world_state` 读活体侧（`docs/game-api-notes.md:351-361`；`mod/src/WorldBoxBridge/Commands/Read/ListKingdomsCommand.cs:61-92`；`Commands/Read/QueryActorsCommand.cs:117-142`）。

## Alternatives considered

- **继续反射 `getSimpleList()` 并按管理器类型分别处理** — 对 `SimSystemManager` 可用，但 `MetaSystemManager` 没有该方法，必须为两支写分支并在世界更新时重新猜方法名；统一走 `IEnumerable` 是游戏两个管理器家族共同实现的契约，代码更少且覆盖全部（`docs/game-api-notes.md:291-295`）。
- **通过反射 `_hashset` 私有字段直接拿 `HashSet`** — 能得到泛型集合，但字段名与类型在游戏更新时更易变，且把内部存储细节写死；`IEnumerable`+`Count` 是公开契约，成本只是每次快照一份 `List<object>`。
- **为每个资产库写专门的反射访问器（如 `ActorCatalog`、`PowerCatalog`）** — 可读性好，但要复制 list/dict/get/id/模板过滤/序列化白名单逻辑，且新增或改名的库都要改代码；`AssetCatalog.ListAssets(libraryFieldName, extraFields)` 让“一个字段名即可列举任意库”（`docs/game-api-notes.md:85-98`；`AssetCatalog.cs:10-22`）。
- **把 live 对象也包一层 DTO 再输出** — 需要为每条命令手写映射并随字段变化维护；当前命令直接匿名对象投影所需字段，缺失字段失败即返回 null（`ListKingdomsCommand.cs:95-117`）。

## Consequences

- **收益**：新增资产库或 Mod 新增资产无需改发现代码；`list_powers` 的 `supports_radius`/`is_toggle` 标志与 `invoke_power` 共用 `PowerDelegateFields` 和 `PowerDelegateSelector`，发现与行为不会漂移（`mod/src/WorldBoxBridge/Commands/Discovery/ListPowersCommand.cs:66-116`）；管理器遍历对 `SimSystemManager` 与 `MetaSystemManager` 一视同仁，`list_kingdoms` 在 0.1.1 修复后不再恒 0。
- **代价与已知上限**：`GetSimpleList` 每次调用都把整个 `HashSet` 拷进 `List<object>`，`query_actors` 在演员很多时是 O(N) 内存与时间开销，并依赖 `isAlive()`/`getName()` 等反射调用（`QueryActorsCommand.cs:144-246`）；`AssetCatalog` 缓存按 `(Type, fieldName)`，若 Mod 动态替换了资产库实例或字段类型变化，需重启桥；模板过滤只按 `$`/`_` 前缀，游戏若新增其他内部前缀会漏出。
- **必须重访的信号**：若游戏将管理器存储从 `HashSet` 改为不实现 `IEnumerable` 的结构，或 `AssetLibrary<T>` 不再暴露 `list`/`get`，对应命令会记警告并返回空列表/`GAME_REJECTED`，需更新 `WorldAccess`/`AssetCatalog` 的适配路径（`WorldAccess.cs:228-247`；`AssetCatalog.cs:155-180`）。
