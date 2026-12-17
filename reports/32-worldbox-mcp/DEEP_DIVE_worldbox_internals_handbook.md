# DEEP DIVE：WorldBox 内部架构与扩展点手册（跨 31 / 32 / 33 / 34 四仓库证据汇编）

> 产出位置：`reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md`（独立专项文档，不改动任何主报告）。
> 证据来源仅限四个已调研仓库（只读）：`repos/31-neomodloader/`、`repos/32-worldbox-mcp/`、`repos/33-zhulu-rebuild/`、`repos/34-worldbox-multiplayer/`，辅以 `web_refs/w06-modloader-wiki/`（NML wiki 摘录）与四份历史报告作为交叉线索。
> 观测版本基线：WorldBox **0.51.2**（build 549），Unity **2022.3.60f1**，Mono 脚本后端；`Assembly-CSharp.dll` SHA256 `51d275f0168be2f6ca26341ab292406714e694e0270eafcb25b999d5df6dd69f`（`repos/32-worldbox-mcp/docs/game-api-notes.md:5-11`）。

---

## 0. 阅读指南、证据口径与一句话结论

### 0.1 四个仓库各自能看到 WorldBox 内部的哪一面

| 仓库 | 与 WorldBox 的接触方式 | 能提供的内部证据 | 典型锚点 |
|---|---|---|---|
| **31-neomodloader（NML）** | 公共化并加载 `Assembly-CSharp`，在游戏进程内做插件宿主、Roslyn 重编译、Harmony 补丁与资源重定向 | 生命周期/加载顺序、资源与资产链接契约、加载器自身补丁的宿主方法、Mod 注册资产的方式 | `repos/31-neomodloader/WorldBoxMod.cs:87-212`、`repos/31-neomodloader/utils/AssetLinker.cs:181-244` |
| **32-worldbox-mcp** | BepInEx 5 插件，**不静态引用游戏程序集**，纯反射访问；另附一份对 0.51.2 的逐字段反编译笔记 | 最系统的对象模型字段表、`AssetManager`/`CoreSystemManager` 双注册表、速度目录、笔刷机制、11 条实测 gotcha | `repos/32-worldbox-mcp/docs/game-api-notes.md:15-361` |
| **33-zhulu-rebuild（逐鹿）** | NML 源码模式大型玩法 Mod（C# / net48，直引 `Assembly-CSharp` 与 NML），Harmony 补丁 + 自建年度调度 + 快照存档 | 原版行为方法的真实签名与语义（税收/忠诚/兵员/外交/立王/继承/存档/世界钩子）、资产注册写法、补丁静默失效的教训 | `repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluYearDriverPatch.cs:17-149`、`repos/33-zhulu-rebuild/Scripts/Core/ZhuluPatchRegistry.cs:25-109` |
| **34-worldbox-multiplayer（MP）** | NML 编译型 Mod（net48，直引 publicized DLL）+ Harmony 镜像层；另有独立服务端 | 约 50 处直接 `harmony.Patch` 覆盖原版写入入口、`updateSimulation` 的子步骤顺序、12 类结构对象的 Data/保存/加载协议、世界快照与代际 | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:24-391`、`repos/34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:578-632` |

**一句话结论**：WorldBox 0.51.2 是「全局静态 `Config` + `MapBox` 单例 + `AssetManager` 模板库 + `CoreSystemManager` 活体管理器 + Unity 帧内 `updateSimulation(float)`」的经典 OOP 沙盒。它的扩展面大量是 `internal/private` 与静态可变全局，因此四个仓库分别演化出「加载器型公共化（NML）」「纯反射控制面（MCP）」「运行时编译的玩法重写（逐鹿）」「写入口拦截 + 状态镜像（MP）」四条互不相同的注入路线；任何一条路线都留下了可复用的失败案例。

### 0.2 证据口径与标签

- 本文所有 `路径:行号` 均指工作根 `E:\新worldbox项目调查\参考项目\` 下的相对路径；行号来自对仓库文件的逐行读取或项目文档内的自述锚点。
- 证据强度分四级，正文以显式标签标注：
  - **[源码]**：来自 31/33/34 的 C# 源码或 32 的插件源码（可直接复核）。
  - **[笔记]**：来自 32 的 `docs/game-api-notes.md` 等对 0.51.2 反编译的二手整理（文档称逐字段核对，但本身不是反编译产物）。
  - **[wiki]**：来自 `web_refs/w06-modloader-wiki/` 的官方 wiki 摘录。
  - **[推断]**：由上文证据推理得出、仓库中无直接断言的结论；**[未知]** 表示四仓库证据均未覆盖。
- 不把「报告摘要」当一手证据；当报告摘要与源码/笔记冲突时，以底层的源码或笔记为准并在 §9 单列冲突。

### 0.3 核心判断（先给结论）

1. **WorldBox 没有可用的面向 Mod 的官方扩展点**：四仓库中任何正向能力都靠「反射 + Harmony 补丁 + 静态重置」实现；NML 只是把反射与补丁做成了通用基础设施，并未改变游戏本体封闭的事实。
2. **活体层与模板层严格分离**：`AssetManager.*` 下是只读模板库（`AssetLibrary<T>`，有 `list/dict/get/has/add`），活体由 `CoreSystemManager<TObject,TData>` 的 `_hashset` 承载；两者之间靠 `id` 字符串/整数关联，而不是对象引用。这既是 Mod 的入口（往模板库 `add`），也是 Mod 最大的坑（引用字符串写错/重名/未 link 就会崩或静默无效）。
3. **模拟只有一条主循环**：`MapBox.updateSimulation(float)`；暂停/倍速由静态 `Config.paused` 与 `Config.time_scale_asset` 决定，**不存在独立逻辑 tick 计数器**可订阅；「年」只是 `MapBox.updateObjectAge` 内部的边界分支，所有按年玩法都挤在 `Kingdom.updateAge` 前后（33 与 34 都直接挂在这里）。
4. **凡是 Mod 想「接管写入」的方法，必须打 Prefix 并拦下原方法**：34 的 `GameHooks` 给出了一份实测清单（AI、die、getHit、terraformTile、addFire、Drop.land、addBuilding、updateStats、addStatusEffect、弹道命中、`updateSimulation`）。不拦写入入口而只做事后差分，会被原版逻辑反复覆盖（34 的 `TryBuildActorState` 字段级 patch 就是补丁式解法）。
5. **跨仓库一致的时间与身份锚点**：`Date.getCurrentYear()` 是权威年份；`tiles_map` 数组引用或 `world_id` 字符串是「是否换了世界」的身份判据；`MapStats.custom_data.custom_data_string` 是第三方持久化唯一被三仓库验证过的落点（33 的 `zlr_world_id` 双写即此）。

---

## 1. 对象模型总表

### 1.1 五层分层总览

```
┌─────────────────────────────────────────────────────────────────────┐
│ L4 全局静态层   Config(...paused, time_scale_asset, current_brush)   │  ← 跨世界存活，Mod 直接改
├─────────────────────────────────────────────────────────────────────┤
│ L3 世界单例层   MapBox.instance / World.world（同一对象）             │  ← 读档/新世界时重建或 reset
│   ├── MapStats / MapLayers / EraManager / WorldAgeManager            │
│   ├── tiles_map: WorldTile[,]，tiles_list: WorldTile[]               │
│   └── CoreSystemManager 活体集合（units/kingdoms/cities/...）        │
├─────────────────────────────────────────────────────────────────────┤
│ L2 活体对象层   Actor, Kingdom, City, War, Alliance, Plot, ...       │  ← 每个活体有 .data（XxxData: BaseSystemData）
├─────────────────────────────────────────────────────────────────────┤
│ L1 模板资产层   AssetManager（TileLibrary, ActorAssetLibrary,        │  ← 只读为主，Mod 用 add 注入新资产
│                 GodPowerLibrary, WarTypeAsset, PlotAsset, ...）       │
├─────────────────────────────────────────────────────────────────────┤
│ L0 引擎层       Unity 2022.3 MonoBehaviour/Time/Resources/           │
│                 PlayerLoop（32 的注入点）                             │
└─────────────────────────────────────────────────────────────────────┘
```

分层依据：32 的笔记把 `MapBox` 与 `AssetManager` 单列（`repos/32-worldbox-mcp/docs/game-api-notes.md:15-66`），把 `CoreSystemManager` 单列（同文件 `:151-183`），并强调「two registry / 两套注册表」（同文件 `:351-361`）；33 的快照与 `MapStats.custom_data` 存档路径（`repos/33-zhulu-rebuild/Scripts/Persistence/ZhuluSaveCore.cs:55-86`）属 L3/L4 交界；34 的 `PassiveSim_Prefix` 从 `MapBox.updateSimulation` 截停模拟（`repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861`）证明 L2 的更新全部挂在 L3 单例上。

### 1.2 MapBox / World（世界单例）

**身份**：`MapBox.instance`、`World.world` 是同一对象的两个访问名（`repos/32-worldbox-mcp/docs/game-api-notes.md:18-23`）；34 用 `World.world` 并按 `tiles_map` 数组引用判定「是否同一个世界」（`repos/34-worldbox-multiplayer/src/Client/Mirror/WorldSync.cs:13-40`、`repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`）。

| 字段 / 成员 | 类型 | 语义与证据 | 来源 |
|---|---|---|---|
| `instance` | `static MapBox` | 全局单例；构造即世界存在 | `docs/game-api-notes.md:18-22` |
| `width`, `height` | int | 世界格数 = zone × 64（默认 4×4 zone = 256×256） | `docs/game-api-notes.md:24-29`；`repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-100` |
| `tiles_map` | `WorldTile[,]` | 二维地图，索引 `[x,y]`；Tiles 文档明确 x 在前 | `docs/game-api-notes.md:25-29` |
| `tiles_list` | `WorldTile[]` | 一维平坦化，长度 width×height；有专门 `GetTile(x,y)` 访问器 | `docs/game-api-notes.md:25-29` |
| `map_stats` | `MapStats` | 世界统计 + `custom_data` 持久化袋 | `repos/33-zhulu-rebuild/Scripts/Persistence/ZhuluSaveCore.cs:55-86` |
| `world_laws` | 世界法则集合 | 被 34 的 `WorldSync` 快照/同步 | `repos/34-worldbox-multiplayer/src/Client/Mirror/WorldSync.cs:13-40` |
| `era_manager` | 时代管理器 | 有 `updateEffects`；世界年龄 `WorldAgeManager.loadAge/updateEffects` | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861` |
| `units`, `kingdoms`, `cities`, `wars`, `alliances`, `plots`, `religions`, `cultures`, `languages`, `clans`, `families`, `armies`, `buildings`, `subspecies`, `statuses` | `CoreSystemManager<...>` | 活体管理器（见 §1.4） | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:395-439`（PatchMember 注册表） |
| `drop_manager`, `projectiles`, `stack_effects` | 管理器 | 掉落物/弹道/叠层效果；`updateSimulation` 内依次 update | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861` |
| `player_control` | `PlayerControl` | 有 `click_interval`（按住/拖动节流） | `docs/game-api-notes.md:207-244` |
| `tiles_map` 相邻 `TileLibrary.array_tiles` | 256 槽 | 世界地形类型按索引缓存，见 §1.5 | `repos/32-worldbox-mcp/Reflection/AssetCatalog.cs:46-153` |

**方法 / 生命周期事件**：

| 方法 | 语义 | 证据 |
|---|---|---|
| `setMapSize(int,int)` | 设置世界大小（2–16 zone 范围） | `docs/game-api-notes.md:24-29` |
| `generateNewMap()` | 异步生成，经 `SmoothLoader`；**0.51.2 主菜单「新世界」不触发它** | 34 `docs/ARCHITECTURE.md:86-131`；32 `Commands/Control/GenerateWorldCommand.cs:93-137` |
| `finishMakingWorld()` | 世界就绪回调；启动时也触发，不区分「新档/读档」 | 34 `docs/ARCHITECTURE.md:86-131` |
| `clearWorld()` | 每次读档/新世界都经过；MP 在其前后做 epoch 与 snapshot 重置 | 同 `docs/ARCHITECTURE.md:86-131`；34 `MirrorManager.cs:367-445` |
| `updateSimulation(float)` | **唯一帧模拟主入口**；子步骤见 §2.1 | 34 `GameHooks.cs:786-861` |
| `updateObjectAge()` | 每年边界触发一次 | 33 `ZhuluYearDriverPatch.cs:17-45` |
| `updateMapLayers()` / `updateBuildings()` | 地图层刷新；`updateBuildings` 是 debug-gated no-op | 34 `GameHooks.cs:786-861` |
| `isPaused()` | 返回 `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()` | `docs/game-api-notes.md:252-264` |
| `loopWithBrush(centerTile, brushData, perTileAction, power)` | 笔刷遍历骨架，委托内部再展开 | `docs/game-api-notes.md:207-244` |
| `getCurWorldTime()` | 当前世界时间（累计值） | 33 `ZhuluTime.cs:10-25` |
| `GetTile(x,y)` | 按坐标取 `WorldTile` | `repos/32-worldbox-mcp/Reflection/WorldAccess.cs:48-386` |

**数组布局**（[源码]/[笔记] 交叉）：
- 坐标顺序 `tiles_map[x,y]`，x 为行主序的第一维；32 的 `GetTileCommand` 明确校验 `x/y` 范围（`repos/32-worldbox-mcp/Commands/Read/GetTileCommand.cs:57-110`）。
- 尺寸换算是「zone × 64」：zone 取值 2–16，默认 `4×4`（256×256），最大 `16×16`（1024×1024）→ `1024×1024 = 1,048,576` 个 `WorldTile` 引用（`docs/game-api-notes.md:24-29`；34 `ARCHITECTURE.md:86-100`）。
- 世界身份 = `tiles_map` 引用（34 `WorldSync.cs:13-40`）：`clearWorld` 后该引用变化，因此 34 用 `SnapshotMark` + epoch 门控丢弃跨世界的过期消息（`MirrorManager.cs:272-289`、`:367-445`）。

### 1.3 WorldTile（地图格）

`WorldTile` 是值/引用混用的格对象（在 `tiles_list` 中被缓存复用），所有地形写入都经它。字段来自 `docs/game-api-notes.md:122-144` 与 32 的 `WorldAccess.cs`。

| 字段 / 方法 | 类型 | 语义 | 证据 |
|---|---|---|---|
| `main_type` | `TileTypeBase`（或 id） | 主地形（深度/底层） | `docs/game-api-notes.md:122-144` |
| `top_type` | `TopTileType` | 表层地形（草/路/火/熔岩等） | 同上 |
| `Height` | 数值 | 高度层，与地形正交 | 同上 |
| `x`, `y` | int | 坐标 | 同上 |
| `pos` | `Vector2`（世界/格坐标） | 逻辑位置 | 同上 |
| `_units` | 单位列表（私有） | 本格上的 Actor 缓存，靠 `doUnits` 访问 | 同上 |
| `setTileType(string)` | **地形写入唯一入口** | 内部做资产查找、脏标记、邻接墙重算、统计更新；受 `[Hotfixable]` 无关，直接封住 | 34 `GameHooks.cs:618-705`（`terraformTile` hook 与其调用）；`docs/game-api-notes.md:122-144` |
| `setTopTileType(TopTileType, bool)` | 表层写入 | 第二参数控制刷新 | 同上 |
| `setFireData` / `startFire` / `stopFire` | 火状态 | 34 在 `addFire` 上打 Prefix 拦截 | `GameHooks.cs:618-705` |
| `doUnits()` | 迭代本格单位 | 与 `_units` 配套 | `docs/game-api-notes.md:122-144` |
| `setRoad` / `setBurnedStage` | 表层贴图状态 | 无行为语义，只改视觉 | `docs/game-api-notes.md:122-144` |

**写入纪律**：直接给 `main_type` 赋值会跳过 `setTileType` 的邻接墙与统计重算（[推断]，依据是 `setTileType` 被 34 列为必须拦截的写入入口、且 `MapAction.terraformTile` 是其统一封装：`GameHooks.cs:618-705`）。因此所有 Mod 改地形应走 `MapAction.terraformTile(tile, TileType, TopTileType, TerraformOptions, bool)` 或 `WorldTile.setTileType(string)`。

### 1.4 活体对象层：Actor / Kingdom / City / 及其它 Meta 对象

#### 1.4.1 容器：`CoreSystemManager<TObject,TData>`

| 成员 | 语义 | 证据 |
|---|---|---|
| `_hashset` | 内部存储（HashSet 风格，去重 + 无序） | `docs/game-api-notes.md:151-183` |
| `IEnumerable`（foreach） | 迭代活体；顺序不保证稳定 | 同上 |
| `Count` | 数量 | 同上 |
| `list` | **懒重建缓存**，由 `checkLists()` 覆盖重建；不是直接存储 | 同上 |
| `getSimpleList()` | 仅 `SimSystemManager` 有；`MetaSystemManager` 没有 | `docs/game-api-notes.md:156-183`（11 条 gotcha 之一） |
| `checkLists()` / `beginChecksUnits()` | 重建缓存 / 刷新成员 units 列表 | 同上 |

→ 合规读取：遍历活体用 `foreach` 或 `list`（每帧之后才保证最新），**不要缓存 `checkLists` 前的 `list` 引用跨帧使用**（[推断]，因为 `list` 是缓存而非存储）。

#### 1.4.2 Actor（单位）与 ActorData

| 字段 | 语义 | 证据 |
|---|---|---|
| `id` | 唯一整数 id（**来自 `BaseSystemData.id`，是属性不是字段**） | `docs/game-api-notes.md:318`（gotcha 8）；33 `ZhuluSaveSchema.cs:25-39` |
| `data` | `ActorData`（`BaseSystemData` 子类），承载持久字段 | 33 `ActorAccess.cs:28-53`、`:61-118`（缓存反射 `Actor.data`） |
| `asset` | `ActorAsset` 模板 | `docs/game-api-notes.md:43-66` |
| `kingdom`, `city` | 所属王国/城市（可为 null） | `docs/game-api-notes.md:122-144`、33 `WorldBoxReadOnlyAdapter.cs:107-144` |
| `current_tile` | 当前格 `WorldTile` | `docs/game-api-notes.md:122-144` |
| `current_position`, `next_step_position` | 当前位置与下一格目标位置 | 同上 |
| `current_path`, `current_path_index`, `is_moving` | 寻路路径与游标 | 同上 |
| `ai.action`, `ai.task` | AI 当前行为/任务（`b6_updateAI` 更新） | 34 `GameHooks.cs:24-120`（`b6_updateAI` 拦截） |
| `stats` | `BaseStats`（生命/伤害等） | 34 `GameHooks.cs:864-869`（`updateStats`） |
| `intelligence`, `diplomacy`, `warfare`, `stewardship`, `renown`, `level` | 六维属性 | 33 `ZhuluYearDriverPatch.cs:211-275`（年度行为挂点读取） |
| `_profession` | 职业（私有字段） | 33 `ZhuluYearDriverPatch.cs:211-275` |
| `timer_jump_animation`, `animation_container` | 动画计时/容器（视觉） | 34 `GameHooks.cs:786-861`（被动模式只跑视觉子集） |
| `data.custom_data_string/long/float` | `BaseSystemData` 私有扩展袋 | `repos/33-zhulu-rebuild/Scripts/Persistence/KingdomDataExt.cs:10-57` |
| `data.custom_name` | 玩家是否改过名 | 33 `WorldBoxReadOnlyAdapter.cs:156-237` |
| `getOpinion` | 返回 `KingdomOpinion`（含 `public int total`） | `repos/32-worldbox-mcp/docs/game-api-notes.md:326`（gotcha 10） |
| `setParent1/2(Actor, bool)` | 亲子关系 | `docs/game-api-notes.md:318`（gotcha 9） |
| `execute` | 返回 `BehResult`（`ref bool __result` 的 IL 编译会失败） | `docs/game-api-notes.md:326`（gotcha 10） |

**未观测 / 待定**：`Actor` 完整字段集（只在 32 的反编译笔记 + 33/34 的实际使用面覆盖，未覆盖战斗/背包/装备细分），标 **[未知]**。

#### 1.4.3 Kingdom / KingdomData

| 字段 / 方法 | 语义 | 证据 |
|---|---|---|
| `id`, `name`, `data` | 王国活体 + `KingdomData` | 33 `ZhuluYearDriverPatch.cs:17-45` |
| `data.custom_data_string/long/float` | 私有扩展袋（33 的 `zlr_*` 前缀写这里） | `KingdomDataExt.cs:10-57` |
| `updateAge()` | **每国每年调用一次**；33 在此 Postfix 入队、34 在此驱动年度 | 33 `ZhuluYearDriverPatch.cs:52-102`、34 `GameHooks.cs:456-468` |
| `getOpinion` | 王国间好感，`total` 字段 | `docs/game-api-notes.md:326` |
| 税收/忠诚/兵员/外交等 | 33 的 `NativeModifierPatches` 在读取侧做修饰器注入 | 33 `NativeModifierPatches.cs:37-166` |
| `custom_name` | 玩家改名标记 | 33 `WorldBoxReadOnlyAdapter.cs:156-237` |

**`Village` 不存在独立类**：33/32 的注释里出现的 `Village Info/city_select` 与 `createBabyActorFromData(..., City)` 表明 **`Village` = `City`**（同一类两种叫法），转写时直接按 `City` 处理（[笔记+源码]，见 `repos/32-worldbox-mcp/Commands/Read/ListCitiesCommand.cs:55-112` 与 33 `ZhuluYearDriverPatch.cs` 的 `City` 用法）。

#### 1.4.4 City / 其它 Meta 对象

| 对象 | 关键入口 | 证据 |
|---|---|---|
| `City` / `CityData` | `updateCityStatus`（在 `updateSimulation` 内被调）；`City.updateCityStatus` 每帧状态刷新 | 34 `GameHooks.cs:786-861`；`docs/game-api-notes.md:151-183` |
| `War` | `WarTypeAsset` 注册到 `war_types_library`；`WarGateway` 是 33 的写入口封装 | 33 `WarGateway.cs:13-45,78-150`；`WarfareManager.cs:24-130` |
| `Alliance` / `Plot` | `PlotAsset` 注册到 `plots_library.add` 并同步 `basic_plots.Add` | 33 `WarfareManager.cs` / `Plots` 注册段（`repos/33-zhulu-rebuild/Scripts/Domain/WarfareManager.cs`） |
| `Religion` / `Culture` / `Language` / `Clan` / `Family` | 各自 `CoreSystemManager`；`ClanTrait` 注册到 `clan_traits` | 33 `RoyalClanTraitManager.cs:20-70`；34 `GameHooks.cs:395-439` |
| `Army` / `Building` / `Subspecies` | 各自 `CoreSystemManager`；`BuildingZonesSystem` 负责建筑区 | 34 `GameHooks.cs:786-861`（`BuildingManager.update`、`BuildingZonesSystem.update`） |
| `Item` | `World.world.items.diagnostic()` 无世界时 NRE | `docs/game-api-notes.md:338`（gotcha 11） |
| `Game` 类 | **四仓库证据中未出现**；全局入口实为 `MapBox.instance`/`World.world` 与静态 `Config` | 标 **[未知]**（不编造） |

### 1.5 资产模板层：`AssetManager` / `AssetLibrary<T>` / `Asset`

| 类型 | 关键成员 | 语义 | 证据 |
|---|---|---|---|
| `AssetManager` | `tiles`、`actors`、`powers`（`GodPowerLibrary`）、`traits`、`war_types_library`、`plots_library`、`clan_traits`、`statuses`、`subspecies`、`items`、`buildings`、… | 全部模板库的静态根 | `docs/game-api-notes.md:43-66`；33 `WarfareManager.cs`；33 `RoyalClanTraitManager.cs:20-70` |
| `AssetLibrary<T>` | `list`（有序）、`dict`（按 id）、`get(id)`、`has(id)`、`add(asset)` | 模板增删查；`add` 在 NML 中被 Harmony 补丁用于扩展扫描 | `docs/game-api-notes.md:70-115`；`repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64` |
| `Asset` | `id`、`name`、`description`、`sprites`、`color` | 模板基类；id 约定：`$`/`_` 前缀用于隐藏/内部模板（`AssetLibrary` 迭代时会按前缀过滤） | `docs/game-api-notes.md:70-115` |
| `TileTypeBase` | `unit_death_action`、`step_action`、`step_action_chance`、`force_edge_variation`、`lava` 系列、`grey_goo` | 地形的行为钩子：单位踏入时按概率触发 `step_action` | `docs/game-api-notes.md:122-144`；32 `AssetCatalog.cs:258-316` |
| `ActorAssetLibrary` | 单位模板库 | 单位 `asset` 来源 | `docs/game-api-notes.md:43-66` |
| `TileLibrary` | 静态字段 + `array_tiles` 256 槽 | 地形 id ↔ 索引映射；`lava0..lava3`、`grey_goo` 为特殊地形 | 32 `AssetCatalog.cs:46-153` |
| `TileZone` | 世界分区 | 每 zone 64 格；`BuildingZonesSystem` 消费 | 34 `ARCHITECTURE.md:86-100` |

**注册契约（33 的实证写法）**：
- Trait：`AssetManager.traits.add(new ActorTrait{...})` + `traits_to_remove` 互斥链（33 `TraitManager.cs:302-330,465-522`）。
- WarType：注册到 `war_types_library`（33 `WarfareManager.cs:24-130`）。
- Plot：`plots_library.add(...)` 且 `basic_plots.Add(...)`（33 `WarfareManager.cs`）。
- ClanTrait：`clan_traits`（33 `RoyalClanTraitManager.cs:20-70`）。
- NML 的统一做法是 `AssetLinker`：`AddToLibrary` 用反射找到目标 library 的**私有字段 `t`**，再以 `Link{TypeName}` 静态分派完成 link（`repos/31-neomodloader/utils/AssetLinker.cs:181-244,550-577,593-616`）；`AssetExtension.ForEach` 则通过 Harmony 补丁 `AssetLibrary<T>.add` 枚举新增资产（`repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64`）。

### 1.6 GodPower（神权/工具）与五委托

`GodPower` 是「一个按钮 = 一个可执行动作」的原型；`PowerLibrary` 存全部神权（`docs/game-api-notes.md:189-199`，以及 32 的 `Commands/Action/PowerDelegateSelector.cs:27-94`、`PowerDelegateFields.cs:48-87`）。

**五个可驱动委托**（32 的 `PowerDelegateSelector` 纯函数矩阵按顺序挑选）：

| 委托字段 | 签名 | 何时驱动 | 证据 |
|---|---|---|---|
| `click_action` | `bool (WorldTile, string id)`（`PowerActionWithID`） | 点击目标格 | `PowerDelegateSelector.cs:45-94` |
| `click_power_action` | `bool (WorldTile, GodPower)`（`PowerAction`） | 带 power 对象的点击 | 同上 |
| `click_brush_action` | `bool (WorldTile, string id)` | 笔刷范围遍历时 | 同上 |
| `click_power_brush_action` | `bool (WorldTile, GodPower)` | 笔刷 + power 对象 | 同上 |
| `toggle_action` | `void (string id)`（`PowerToggleAction`） | 开关型（如暂停/重力） | 同上 |
| `click_special_action` | — | **不可由 MCP 驱动**（32 显式排除） | `PowerDelegateFields.cs:48-87` |

**字段**：`type`（power 类型枚举）、`unselect_when_window`、`terraform`、`drop_id`、`tile_type`、`actor_asset_id`、`tab_id`、`target_type`、`click_interval`（在 `PlayerControl` 而非委托）、`sound` 等（`PowerDelegateFields.cs:48-87`；`docs/game-api-notes.md:189-199`）。

**笔刷与委托的耦合**：单点点击与笔刷点击走不同委托；`Config.current_brush`（默认 `"circ_5"`）的 setter 会填充 `Config.current_brush_data`；`Brush.get(pSize, pID="circ_")` 通过克隆 `circ_1` 生成 `circ_N`（半径 1–50）；`BrushData.pos` 预计算偏移；`MapBox.loopWithBrush(centerTile, brushData, perTileAction, power)` 负责遍历，而委托内部再按 `Config.current_brush_data` 展开（`docs/game-api-notes.md:207-244`；32 `Reflection/BrushAccess.cs:78-109,127-168,174-194`）。→ **推断**：给 Mod 暴露「对某格施加某 power」时不能只调单项委托，必须同时处理 `click_action`/`click_brush_action` 的分派与 `current_brush_data` 的临时替换（[推断]，依据是 32 的 `PulsePath` 与 `InvokePowerCommand` 都做了两层处理）。

### 1.7 Config、模拟速度与世界尺寸

`Config` 是**静态类**，跨世界存活；因而 34 必须在换世界时人工重置相关字段（[推断]，依据是 `clearWorld` hook 清单）。

| 静态成员 | 语义 | 证据 |
|---|---|---|
| `Config.paused` | 暂停开关（bool） | `docs/game-api-notes.md:252-264` |
| `Config.time_scale_asset` | 当前 `WorldTimeScaleAsset` | 同上 |
| `Config.setWorldSpeed(string, bool)` | 设置速度档（第二参可能为「静默/强制」） | 32 `Reflection/GameSpeedAccess.cs:30-62` |
| `Config.current_brush` / `current_brush_data` | 当前笔刷 id 与预计算数据 | `docs/game-api-notes.md:207-244` |
| `Config.worldLoading` | `SmoothLoader.isLoading()` | 34 `ARCHITECTURE.md:86-131` |
| `Config.time_scale_asset` 档位表 | 10 档：`slow_mo`、`x1`、`x2`、`x3`、`x4`、`x5`、`x10`、`x15`、`x20`、`x40` | `docs/game-api-notes.md:252-264`；32 `Commands/Discovery/ListSpeedsCommand.cs:20-26` |

**`WorldTimeScaleAsset` 字段**：`multiplier`、`ticks`、`conway_ticks`、`sonic`、`render_skip`。**注意**：`x40` 档的 `multiplier` 实际是 20（不是 40），`x20` 档是 15 等——以 `ListSpeeds` 的实测表为准（`docs/game-api-notes.md:258-264`；`ListSpeedsCommand.cs:20-26`）。

**有效暂停**（三条件或）：`Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`（`docs/game-api-notes.md:255-264`）。→ **[推断]** 只把 `Config.paused=true` 并不能保证模拟停住（窗口激活/广告仍会挡）；反过来广告弹出会「假暂停」，MCP/MP 的时间判断必须用这个复合判定或直接用 `Date.getCurrentYear()` 观察变化。

**世界尺寸**：`zone × 64`，zone ∈ [2,16]，默认 4×4 = 256×256，最大 16×16 = 1024×1024（`docs/game-api-notes.md:24-29`；`SetMapSize` 相关命令 `Commands/Control/GenerateWorldCommand.cs:84`）。

### 1.8 时间、存档与全局单例

| 符号 | 语义 | 证据 |
|---|---|---|
| `Date.getCurrentYear()` | **权威年份**（不是 `world_time`） | 33 `ZhuluTime.cs:10-25`；33 `ZhuluYearDriverPatch.cs:17-45` |
| `MapBox.getCurWorldTime()` | 当前世界时间（累计） | 33 `ZhuluTime.cs:10-25` |
| `MapStats.world_time` | 存档里的世界时间；与 `getCurrentYear` 不同步 | 33 `ZhuluTime.cs:10-25` |
| `SaveManager.saveWorldToDirectory(string, bool, bool)` | 存档写盘 | 32 `Commands/Control/SaveWorldCommand.cs:87-132` |
| `SaveManager.loadWorld(string, bool)` | 读档（**internal**） | 32 `Commands/Control/LoadWorldCommand.cs:40-56` |
| `SaveManager.loadMapFromBytes(byte[])` | 从字节载入地图 | 32 `LoadWorldCommand.cs:176-205` |
| `MapBox.currentWorldToSavedMap().toZip()` | 当前世界 → 存档对象 → zip（**zlib 压缩 JSON**） | 32 `Commands/Control/SaveWorldCommand.cs:37,116-132` |
| `MapStats.custom_data.custom_data_string` | 世界级自定义持久化（`SaveCustomData` / `CustomDataContainer<string>`，`dict` 为 internal） | 33 `ZhuluSaveCore.cs:55-86`；`MapStats` 相关 `ZhuluSnapshotV5.cs:11-40` |
| `BaseSystemData.custom_data_string/long/float` | 活体级自定义持久化（private） | 33 `KingdomDataExt.cs:10-57` |
| `BaseSystemData.id` | **属性**（不是字段）；`MapStats.id_<type_id>` 与 `id_status`（statuses 特判） | `docs/game-api-notes.md:318`；33 `ZhuluSaveSchema.cs:25-39` |
| `SmoothLoader` | 异步加载/世界生成进度 | 34 `ARCHITECTURE.md:86-131` |
| `ScrollWindow.isWindowActive()`、`RewardedAds.isShowing()` | 暂停原因输入 | `docs/game-api-notes.md:255-264` |

### 1.9 未观测/未覆盖项（诚实清单）

- `Game` 全局类（若存在）：四仓库无任何锚点 → **[未知]**。
- `Actor` 的完整字段（装备/背包/战斗属性细分）→ **[未知]**（32 笔记仅覆盖行为相关面）。
- 世界生成算法本体（噪声/种子/预览管线）→ **[未知]**；只观测到入口 `generateNewMap`、`setMapSize`、`SmoothLoader` 与「主菜单新世界不触发 generateNewMap」（34 `ARCHITECTURE.md:86-131`；32 `GenerateWorldCommand.cs:93-137`）。
- `Brush.get(int, string)` 返回类型（`Brush` 还是 `BrushData`）→ 32 笔记未确定；按 `BrushData.pos` 预计算偏移与 `MapBox.loopWithBrush` 的形参推断为返回 `BrushData` 或由 ref 填充（[推断]）。
- `GodPower.click_special_action` 的签名与语义 → 32 仅注明「不可驱动」（`PowerDelegateFields.cs:48-87`）。

<!-- HANDBOOK_PART2 -->
