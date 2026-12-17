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

---

## 2. 模拟循环与时间

### 2.1 唯一主循环：`MapBox.updateSimulation(float pElapsed)`

四仓库中**唯一**被观测到的逐帧模拟入口。34 通过在 `MapBox.updateSimulation` 上打 Prefix 并返回 `false` 来「停掉原版模拟、只保留视觉/移动子集」，其源码同时暴露了原方法的**子调用顺序**（`repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861`）：

```
MapBox.updateSimulation(pElapsed)        // 34 在此 Prefix 拦截
 ├─ EnemiesFinder.clear()
 ├─ AnimationHelper.updateTime(pElapsed, fixedDeltaTime)
 ├─ updateMapLayers()
 ├─ units.ActualManager... 路径：
 │    ActorManager.checkContainer()
 │    ActorManager.prepareForMetaChecks()
 │    ActorManager.calculateVisibleActors()
 │    ActorManager.update(pElapsed)       // 逐 Actor：AI/移动/动画
 │    ActorManager.checkObjectsToDestroy()
 ├─ statuses.checkDead()
 ├─ buildings ... BuildingManager.update()
 ├─ BuildingZonesSystem.update()
 ├─ cities ... City.updateCityStatus()
 ├─ drop_manager.update()
 ├─ projectiles.update()
 ├─ stack_effects.update()
 └─ era_manager.updateEffects()           // 世界时代效果
```

> 说明：以上顺序按 34 `PassiveSim_Prefix` 里逐行保留的「允许子集」反推；原方法体未在四仓库中逐行出现，故个别调用顺序为 **[推断]**（见 `GameHooks.cs:786-861` 的注释与 `docs/ARCHITECTURE.md:86-131` 的叙述）。但「`updateSimulation` 是唯一模拟总入口」「其内部以 ActorManager → statuses → building → city → drop/projectile → era 的次序推进」有 34 源码直接支持。

**`updateBuildings` 是 debug-gated no-op**（`GameHooks.cs:786-861` 旁注），不要把它当作建筑更新钩子。

**Unity 侧注入**：32 不碰游戏循环，而是往 Unity `PlayerLoop` 的 `Update` 阶段塞入自己的 `WorldBoxBridgeTick`（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-116,280-351`）；其队列每帧最多执行 **32 个动作**、最多 **32 个 per-frame job**（`:119-165,192-252`）。→ 这意味着 MCP 的指令执行发生在 Unity 的 Update 调度中，而 `updateSimulation` 本身则挂在游戏 MonoBehaviour 的 Update/udi 上，两者谁先取决于脚本执行顺序（[推断]）。

### 2.2 「年」与「世界时间」

WorldBox **没有独立的逻辑 tick 常量**；「年」是 `MapBox.updateObjectAge()` 内的边界分支（33 `repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluYearDriverPatch.cs:17-45`）：

- **`MapBox.updateObjectAge`**：每年一次的总年推进（33 在其 Prefix/Postfix 上做世界级年度动作）。
- **`Kingdom.updateAge()`**：每个王国每年调用一次（33 用 Postfix + O(1) 入队，`ZhuluYearDriverPatch.cs:52-102`；34 也在同一方法挂年驱动，`GameHooks.cs:456-468`）。33 的入队结构是 `Dictionary` 覆盖合并，避免同一王国同一年重复处理。
- **`Date.getCurrentYear()`** 是权威年份；**`MapBox.getCurWorldTime()`** 是累计世界时间；**`MapStats.world_time`** 只是存档统计，三者不等价（33 `ZhuluTime.cs:10-25`）。
- **年份回退检测**：33 的 `Main.Update` 每帧检测年份是否小于上次（换世界/读档），据此重置年度队列与全局阶段状态（`repos/33-zhulu-rebuild/Scripts/Main.cs:125-184`）。
- **时代/世界年龄**：`era_manager.updateEffects` 在 `updateSimulation` 尾部；`WorldAgeManager.loadAge/updateEffects` 负责世界年龄档（34 `GameHooks.cs:786-861`）。

**33 的年度时钟设计（重要）**：不依赖 `updateSimulation`，而是把「年边界回调」当作事件源，把重活异步化到 `Main.Update`：
- `Kingdom.updateAge` Postfix 只做 O(1) 入队（`ZhuluYearDriverPatch.cs:52-102`）。
- `Main.Update` 每帧最多处理 **4ms** 或 **8 个王国**（预算保护），另有每 **3s** 的低频任务（`Main.cs:125-184`）。
- 全局 5 阶段 × 3s 的节拍（`ZhuluYearDriverPatch.cs:106-149`）。
- 由于世界/original 调用顺序无保证，年度队列按「年 + 王国 id」幂等（[推断]，来自 `Dictionary` 覆盖合并与年份回退检测的组合行为）。

### 2.3 速度控制与暂停

- 设置速度：`Config.setWorldSpeed(string, bool)`，底层替换 `Config.time_scale_asset`（32 `Reflection/GameSpeedAccess.cs:30-62`；`Commands/Control/SetSpeedCommand.cs:79-121`）。
- 10 档见 §1.7；注意 `x40` 档 `multiplier=20` 这类「名字与数值不一致」的坑（`docs/game-api-notes.md:258-264`）。
- 暂停：`Config.paused` 只是三个暂停源之一；有效暂停 = `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`（`docs/game-api-notes.md:255-264`）。32 的 `PauseCommand` 直接写 `Config.paused`（`Commands/Control/PauseCommand.cs:32,50,58-67`）。
- 倍速不是「加速循环次数」，而是改变 `WorldTimeScaleAsset.ticks`/`multiplier`/`render_skip` 后由游戏自己换算（[推断]，依据是 32 只改 `Config.time_scale_asset` 就能生效，且 `GameSpeedAccess` 不触碰 `updateSimulation` 调用频率）。
- 34 的**时间同步节拍**：King 每 **4s** 推送时间（`MirrorManager.cs:2121-2246` 附近的常量），Follower 的本地时间由 `PassiveSim` 冻结（见 §3.4）。

### 2.4 可观测的模拟粒度

| 粒度 | 入口 | 说明 | 证据 |
|---|---|---|---|
| 帧 | `MapBox.updateSimulation(pElapsed)` | 每帧；`pElapsed` 是帧耗时 | 34 `GameHooks.cs:786-861` |
| 单位 AI | `Actor.b6_updateAI(float)` | 每个 Actor 每帧（或按 `render_skip` 节流）调用；34 在 `b6_updateAI` 拦写入 | `GameHooks.cs:24-120` |
| 单位移动 | `u10_checkSmoothMovement(float)`、`updatePathMovement()` | 沿 `current_path` 逐格；`next_step_position` 为下一格目标 | 32 `docs/game-api-notes.md:122-144`；34 `GameHooks.cs`（被动模式保留移动） |
| 单位数据刷新 | `updateStats()` | 属性/装备汇总刷新；34 拦截该写入 | `GameHooks.cs:864-869` |
| 单位死亡 | `die`、`getHit` | 34 拦截写入入口 | `GameHooks.cs:24-120` |
| 状态 | `addStatusEffect`、`StatusManager.checkDead` | 状态写入与死亡清理 | `GameHooks.cs:24-120,786-861` |
| 建筑 | `BuildingManager.update`、`BuildingZonesSystem.update` | 建筑与建筑区 | `GameHooks.cs:786-861` |
| 城市 | `City.updateCityStatus` | 城市状态刷新 | `GameHooks.cs:786-861` |
| 年 | `MapBox.updateObjectAge` / `Kingdom.updateAge` | 见 §2.2 | 33 `ZhuluYearDriverPatch.cs:17-45` |
| 外部轮询 | 32 的读命令；34 的 100ms/500ms/1s/4s/30s 差分 | 见 §2.5 | 32 `docs/command-reference.md:7-16`；34 `ARCHITECTURE.md:86-131` |

**重要**：`checkLists()` 与 `beginChecksUnits()` 只保证在特定调用点刷新成员列表；`list` 是缓存（`docs/game-api-notes.md:151-183`）。→ 跨帧持有 `manager.list` 引用是未定义行为（[推断]）。

### 2.5 帧 vs tick：32 与 34 的两种「外部时间」

- **32（MCP）**：没有 tick 概念，命令即时（主线程队列内执行），另提供 `PulsePath` 把一次 power 调用重复成 1–200 个脉冲、25s 预算、四类停止 reason（`Commands/Action/PulsePath.cs:12-13,33-45`）；`InvokePowerCommand` 每帧最多 32 动作（`MainThreadDispatcher.cs:119-165`）。轮询侧由调用方（智能体）决定频率。
- **34（MP）**：把模拟「事件化 + 差分化」，三档轮询（`docs/ARCHITECTURE.md:86-131`，`MirrorManager.cs:2121-2246,2335-2407,2429-2448,2453-2469`）：
  - **100ms**：动画/移动脉冲；
  - **500ms**：结构对象轮询（每 2s/5s 分流）；
  - **1s**：vitals + actor 轮转（每轮 60 个 actor，`_actorFullPeriod = max(30, N/10)` 秒，`MirrorManager.cs:2540-2585`）；
  - **4s**：时间同步；
  - **30s**：全量基线重置 + `ActorRoster` 校正（`MirrorManager.cs:2668-2693`）。
- **结论**：在 WorldBox 内做外部可观测性，「帧」不可靠（无公开帧事件），「年」是唯一稳定的逻辑边界；因此 33 走「年事件 + 自建 Update 泵」，34 走「事件钩子 + 时间节拍轮询」，32 走「命令驱动、无后台同步」。三种策略的共同点是**都不订阅原版 tick**（因为不存在）。

### 2.6 端到端调用链（≥1 条，实为 3 条）

#### 链 A：MCP「点一下神权」从 HTTP 到 WorldTile（32）

```
HTTP 请求（127.0.0.1，HttpBridge.cs:527-560）
  → HttpBridge 准入闸（8 槽并发 / 2s 等待；60s backstop；4MB body；HttpBridge.cs:70,77,79,100,584,626,727）
  → ICommand.Execute（Commands/ICommand.cs:28-55；需主线程的标注 RequiresMainThread）
  → MainThreadDispatcher.Enqueue（ConcurrentQueue；每帧≤32 动作；MainThreadDispatcher.cs:119-165）
  → Unity PlayerLoop.Update → WorldBoxBridgeTick（MainThreadDispatcher.cs:42-116,280-351）
  → InvokePowerCommand.Execute（Commands/Action/InvokePowerCommand.cs:342-425,459-590）
      ├─ PowerDelegateSelector.Select（纯函数：按委托矩阵选 click_action / click_brush_action / toggle_action…；PowerDelegateSelector.cs:45-94）
      ├─ 若带笔刷：BrushAccess 读 Config.current_brush_data（Reflection/BrushAccess.cs:78-109）
      │               → 预计算偏移（BrushData.pos）→ 逐格调用
      └─ 对每格：委托(WorldTile, id/power) → 原版逻辑
                  → 如为地形：MapAction.terraformTile(...) → WorldTile.setTileType(...)
  → 返回结构化结果（含实际执行格数 / reason）
```

- 端到端失败点（均有源码）：无世界时 `World.world` 为 null；`Brush.get` 半径超 1–50；委托为空（`PowerDelegateSelector` 返回 null → 明确报错而非静默，见 `PowerDelegateSelector.cs:27-28,45-94`）。
- 32 的「反射三原语」贯穿全链：`GameRefs` 缓存类型/字段/方法（`Reflection/GameRefs.cs:34-167`）、`WorldAccess`（`Reflection/WorldAccess.cs:48-386`）、`AssetCatalog`（`Reflection/AssetCatalog.cs:46-153,258-316`）；全部 fail-soft：找不到就返回 `null`/false 并让命令层报 `NotFound`（[笔记]，见 `docs/command-reference.md:7-16`）。

#### 链 B：逐年 GDP/忠诚等的「年边界 → 修饰器 → 读取侧」全链（33）

```
游戏帧（Unity Update）
  → MapBox.updateSimulation(...) → Actor/Kingdom 更新 → MapBox.updateObjectAge()
      → Kingdom.updateAge()                       // 每国每年一次
          → [Prefix/Postfix] ZhuluYearDriverPatch（ZhuluYearDriverPatch.cs:52-102）
              → O(1) 入队（Dictionary<（年,王国id）,…> 覆盖合并）
  → Main.Update()（每帧，4ms/8 国预算；Main.cs:125-184）
      → 取出当年任务 → ZhuluYearEvents（ZhuluYearEvents.cs:13-47）
          → 全局 5 阶段 × 3s（ZhuluYearDriverPatch.cs:106-149）
          → 具体领域 Manager（税收/兵员/外交…）
              → 写值：ModifierPipeline 计算 (base + ΣAdd) × ΠMult
                  （ModifierPipeline.cs:38-102；写时复制 AggSnapshot :151-217；15 通道见 ModifierChannels.cs:8-52）
                  → 写 ModifierValues；读取侧由 NativeModifierPatches 在游戏方法 Postfix 应用到最终返回值或字段
                      （NativeModifierPatches.cs:37-166）
              → 持久化：King 侧写 Kingdom.data.custom_data_*（前缀 zlr_）；年度快照在 ZhuluSaveCore（见 §3.3）
  → 年度结果通过快照（v5, gzip，原子写 .tmp + File.Replace，BackupDepth=3）落盘
      （ZhuluSaveCore.cs:163-242,407-444）
```

- **为什么不是直接改原版值**：`NativeModifierPatches` 只做**读取侧应用**（Postfix 修改返回值/字段），原版值保持干净；撤下修饰器 = 弹栈即可（`ModifierPipeline` 的 `Suspended` 软回滚，`ModifierPipeline.cs:104-118`）。这是「不污染原版状态」的教科书做法。
- 确定性骰：`DeterministicRandom` 以 FNv-1a + 年份 + 盐生成（`DeterministicRandom.cs:16-56`），保证重算/读档一致。

#### 链 C：MP「King 生成了一个单位」到 Follower 镜像（34）

```
King 侧：
  原版逻辑 spawnActor（或任意写入入口）
    → GameHooks 的 Prefix/Postfix（GameHooks.cs:24-391）
        → MirrorManager 捕获（MirrorManager.cs:578-632 的 actor 事件）
            → 构造 MirrorMessage{Kind, SenderId4, Epoch, Payload}（NetProtocol.cs:20-36；Packets.cs:267-279）
            → NetPump 发送（NetPump.cs:24-52）
Server（纯中继）：
    King → 全员；Follower → King（GameServer.cs:327-349；RoomManager.cs:147-181）
Follower 侧：
  NetPump 收包 → MirrorManager 按 Kind 分派（MirrorManager.cs:912-1052）
    ├─ epoch 不匹配 → 丢弃（跨世界旧包）
    ├─ 处于快照缓冲期（SnapshotMark 后、MaxPostSnapshotBuffer=50000 内）→ 缓冲重放
    └─ ApplyingRemote=true 期间：GameHooks 的 Prefix 直通不回落（防回声，WbmpApi.ApplyingRemote，WbmpApi.cs:23-122）
  → 调用原版方法（但不触发本地网络发送）
  → 需要「没有对应原版调用」的字段级变化时：TryBuildActorState 字段级 JSON patch（每 actor 全量周期 max(30,N/10)s）
  → 30s 基线重置与 ActorRoster 校正漂移
```

---

## 3. 扩展点与注入方式对比

### 3.1 NeoModLoader（31）：宿主级基础设施

**3.1.1 加载生命周期与启动管线**

- `WorldBoxMod` 是入口：`Start()` 做 Harmony 补丁与 `SmoothLoader.add`（`repos/31-neomodloader/WorldBoxMod.cs:68-85`）；`Update()` 主循环（`:87-212`）：
  - `:100-118`：安装 Harmony 补丁 + 初始化 `SmoothLoader.add` 回调；
  - `:120-131`：读 mod 信息 + `startup_enable_plan`；
  - `:132-211`：Roslyn 编译/加载 mod；
  - `:163-175`：启用计划提交（`:169` commit）或回滚（`:173`）；
  - `:179-196`：`IStagedLoad.Init` / `PostInit` 两阶段。
- Mod 基类 `BasicMod<T>` 生命周期顺序：`OnModLoad → Awake → OnEnable → Start → Update`（`api/BasicMod.cs:102-114,154-171`，`api/IMod.cs:10-33`）。
- `IStagedLoad`：`Init`/`PostInit` 两个钩子（`api/IStagedLoad.cs:13-25`）。
- `IModFeature` + `ModFeatureManager`：特性依赖 DAG，`Init` 顺序与依赖解析（`api/IModFeature.cs:6-19`、`api/IModFeatureManager.cs:6,32`、`api/ModFeatureManager.cs:45-50,80-112,283-300`）。
- `ModDeclare`（mod 清单/JML）：`Dependencies`、`OptionalDependencies`、`IncompatibleWith`、`TargetGameBuild`、`UsePublicizedAssembly`（`api/ModDeclare.cs:15-36,178-239,251-257`）。
- 依赖求解：`ModDepenSolveService` 拓扑/可选/冲突（`services/ModDepenSolveService.cs:84-109,144-183,185-259`）。
- **事务式启用计划** `ModEnablePlan`：`services/ModEnablePlan.cs:5-20`；批量启用时先计划再 Commit，失败 Rollback——**这是 NML 最值得借鉴的工程决策**：「先 plan 校验、再 commit、失败可回滚」在同一帧内完成（[源码]，`WorldBoxMod.cs:163-175`）。
- 编译加载：`ModCompileLoadService` 用 Roslyn 在运行时编译 mod（`:148-178,315-360,404,452-463,619-641,1051-1056`）；publicized 程序集解包（`WorldBoxMod.cs:253-326`）。
- 运行时重载 `ModReloadService` + `ModReloadUtils`（见 3.1.2）。
- 下载/更新：`InstalledMod`（`services/InstalledMod.cs:82`）、`ModDownloadService:222-223`、`WorkshopDownloadQueue:100-110,258-264`；**NML 无法卸载已加载 mod**（附件/限制，报告自述）。

**3.1.2 `[Hotfixable]` 热重载（Mono.Cecil + MonoMod Detour）**

- 标记：`[Hotfixable]` 特性（`api/attributes/HotfixableAttribute.cs:5-8`），`IReloadable`（`api/IReloadable.cs:5-12`），`ModReloadService`（`services/ModReloadService.cs:16-30,45-54`），核心逻辑在 `utils/ModReloadUtils.cs:44-92,94-110,128-134,1070-1257,1199-1221,1501-1518`。
- 机制：用 Mono.Cecil 读取新旧 DLL → 对比方法 IL 体 → 对变化方法用 `DynamicMethod` 重发射 → `MonoMod.RuntimeDetour.Detour` 替换（`ApplyReplacement`）（`ModReloadUtils.cs:1070-1257`）。
- 限制（wiki + 源码）：
  - **只能改方法体，不能改签名**；泛型方法与 async 状态机降级；新程序集导致静态状态分裂；部分改动需重启游戏（`web_refs/w06-modloader-wiki/Mod进阶教程8-模组重载.md:5-23`）。
  - `ActorAsset` 覆盖被认为不安全；匿名函数可热更（同 wiki）。
- **为什么重要**：这是四仓库中**唯一**不改加载器而直接替换宿主 IL 的机制；对自研引擎的启示是「热更 = 方法体替换 + 版本/状态隔离」，而不是「重载整个 Mod」。

**3.1.3 资源重定向与资产链接**

- `ResourcesPatch`（`utils/ResourcesPatch.cs:25-33,115-122,157-204,206-245,247-330,336-380,390-420`）：Harmony 补丁 `Resources.Load` / `Resources.LoadAll`，用 `ResourceTree` 把 Mod 的 `GameResources/` 文件按类型接入（`.png` → `Sprite`，`.ab` → `AssetBundle`，其它 → `TextAsset`；`web_refs/w06-modloader-wiki/Mod制作教程6-资源加载.md:3-11,25-27`）；`sprites.json` 与 `.meta` 提供元数据（同 wiki）。
- `AssetLinker`（`utils/AssetLinker.cs:20-32,53-74,91-105,181-244,550-577,593-616`）：把 Mod 的资产对象装进游戏模板库；`AddToLibrary` 反射找 library 的**私有 `t`**；`Link{TypeName}` 静态分派做 `id` 回填（如 `string` id → 对象引用）。
- `AssetExtension.ForEach`：Harmony 补丁 `AssetLibrary<T>.add` 捕获新增资产（`general/game/extensions/AssetExtension.cs:33-64`）。
- `DataExtension`：`SerializedCustomData{ModId, DataVersion, Data}`，把 Mod 数据塞进游戏存档（`general/game/extensions/DataExtension.cs:18-54,60-103`）——与 33 的 `custom_data_*` 异曲同工（NML 为所有 Mod 提供了统一名字空间）。
- 本地化：`LM` 补丁 `LocalizedTextManager` + `AddToCurrentLocale`（`general/LM.cs:254,338-354`）；
- UI：`WindowCreator.CreateEmptyWindow`（`general/WindowCreator.cs:25-59`）；`PowerButtonCreator.CreateSimpleButton/CreateWindowButton/CreateGodPowerButton/CreateToggleButton`（`general/PowerButtonCreator.cs:28,83-110,132,184-212`）；`TabManager.CreateTab/SetLayout`（白名单）/`AddPowerButton/UpdateLayout`（`general/ui/tab/TabManager.cs:23-28,69-83,96-140,202-266`；`WrappedPowersTab.cs:34-44,62-73,97-130`；`ReconstructedVanillaTab.cs:20-23`；`PowersTabExtension.cs:9,27,56`）；`SpriteTextureLoader.addSprite/getSprite`。
- 配置：`ModConfig` 的 schema/state 合并（`api/ModConfig.cs:423-437,500-550,748`），`default_config.json` 默认值。

**3.1.4 Listener / Handler（版本漂移）**

- wiki 与 34 的 `docs/EVENTS.md` 仍列 `NeoModLoader.General.Event.Listeners.*`（AbstractListener/AbstractHandler、7 个 Listener 表、HarmonyTranspiler 注入；`web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:8-16,22-28,33`；`repos/34-worldbox-multiplayer/docs/EVENTS.md:8-11,16-26,28-85`）。
- **但当前快照 31（b7f41407）中 `general/event/` 目录不存在**（[源码缺失]）。→ 结论：这是**版本漂移**：监听体系在近期 NML 被移除/迁移，新 Mod 不应依赖；事件扩展应回到 Harmony 补丁或自建轮询（34 的做法）。

### 3.2 worldbox-mcp（32）：纯反射控制面

- **形态**：BepInEx 5 插件（`net462`），`Plugin.cs:38-104,139-206` 注册 `MainThreadDispatcher`，HTTP 在 `127.0.0.1` 上以 `TcpListener` 实现（**不是 HttpListener**：`HttpBridge.cs:70,77,79,100`，`HttpListener/Parse 失效坑`）。
- **不引用游戏程序集**：全部通过 `GameRefs`/`WorldAccess`/`AssetCatalog`/`BrushAccess`/`GameSpeedAccess`/`GameUiAccess` 缓存反射（`Reflection/GameRefs.cs:34-167` 等），fail-soft 返回 null/false，由命令层翻译为错误码（`Commands/ICommand.cs:28-55`）。
- **线程契约**：`RequiresMainThread` 标记；`MainThreadDispatcher` 以 `ConcurrentQueue` + Unity `PlayerLoop.Update` 执行；每帧动作上限 32、per-frame job 上限 32、**30s 排队 deadline（不是看门狗）**；`ConcurrencyGate` 8 槽并发/2s 等待（`Threading/ConcurrencyGate.cs:25-69`；`Http/HttpBridge.cs:527-560,584,626,727`）。
- **能力发现**：`ListPowers`/`ListSpeeds`/`ListTiles`/`ListTowers` 等只读目录（`Commands/Discovery/ListPowersCommand.cs:23-30,63-110`；`ListSpeedsCommand.cs:20-26`；`ListTilesCommand.cs:15-20`）——**先查询再执行**的控制面契约，这是自研系统应当内建的能力。
- **笔刷/脉冲合成**：`BrushAccess`（`Reflection/BrushAccess.cs:78-109,127-168,174-194`）、`PowerDelegateSelector` 纯函数矩阵（`Commands/Action/PowerDelegateSelector.cs:27-28,45-94`）、`PowerDelegateFields`（`:48-87`）、`PulsePath`（1–200 脉冲、25s 预算、四类停止 reason `Commands/Action/PulsePath.cs:12-13,33-45`），`InvokePowerCommand` 的脉冲循环（`:593-640`）与 `PaintTileCommand`（`:94-253`）、`SpawnCommand`（`:104-239,242-269`）。
- **控制类命令**：`PauseCommand`、`SetSpeedCommand`、`GenerateWorldCommand`、`LoadWorldCommand`、`SaveWorldCommand`（锚点见 §1.7/§1.8）。
- **存档读取**：`SaveFileReader` 256MiB 上限、stat-before-open（先 stat 再打开）、撕裂读检测（`Commands/Control/SaveFileReader.cs:43-104`）；`SavePathResolver` 用 `GetFullPath` 做包含判定防目录穿越（`SavePathResolver.cs:42-69,138`）。
- **读命令**：`GetWorldStateCommand:37-91`、`GetTileCommand:57-110`、`ListKingdomsCommand:59-117`、`ListCitiesCommand:55-112`、`QueryActorsCommand:17-28,102-103`、`GetUiStateCommand:10-17,48-67`。
- **多智能体会话层**：角色/权限/迷雾/回合/消息总线（32 的 Session 架构，见 `docs/architecture.md:123-146`；`docs/command-reference.md:113-127,131-145`）。
- 状态：`docs/compatibility.md` 的可靠/实验标记（🔵/✅）；v0.5.0/0.6.0 仅静态证据（未实测）。

### 3.3 ZhuluRebuild（33）：编译型玩法重写的接入方式

- **接入**：`BasicMod<Main>`；`Main.OnModLoad` 启动装配（`Scripts/Main.cs:44-123`）；`Main.Update` 每帧 4ms/8 国预算 + 每 3s 低频 + 年份回退检测（`:125-184`）；`ZhuluBootstrap` 装配各服务（`Scripts/Core/ZhuluBootstrap.cs:52-192,195-216,260-299,302-361`）。
- **补丁登记与兼容性**：`ZhuluPatchRegistry`（`Scripts/Core/ZhuluPatchRegistry.cs:25-109,136-180,183-253,258-298`）：Purposes 36 项 = 31 属性式 + 5 手挂；`Id = 外层 + 内层`；`patch_mask.txt` 可屏蔽；`InstallAll` 逐项 try/catch 隔离；`ZhuluCompatibilityReport` 用 `Harmony.GetPatchInfo` 回查实际补丁（`ZhuluCompatibilityReport.cs:29-129`）。**教训**：`[HarmonyPatch]` 属性式对 internal 方法可能静默失败，所以必须回查并报告。
- **年度驱动**：见 §2.2/§2.6 链 B。
- **修饰器管道**：`ModifierPipeline`：`(base + ΣAdd) × ΠMult`；写时复制 `AggSnapshot`；`ModifierChannels` 15 通道（`Scripts/Gameplay/ModifierPipeline.cs:20-36,38-102,104-118,151-217`；`ModifierChannels.cs:8-52`）；`Suspended` 软回滚。`NativeModifierPatches` 在读取侧 Postfix 应用（`NativeModifierPatches.cs:37-196`），`CombatChannelPatches` 战斗通道（`CombatChannelPatches.cs:9-52,55-66`）。
- **资产注册**：Trait（`TraitManager.cs:302-330,465-522`）、WarType（`WarfareManager.cs:24-130`）、Plot（`WarfareManager.cs`）、ClanTrait（`RoyalClanTraitManager.cs:20-70`）。
- **行为补丁集**：`DegenerateCityGuardPatch:9-16,19-114,118-134`、`NoHeirSuccessionPatch:29-95,101`、`KingTraitPatch:17-35`、`KingSapientGatePatch:13-64`、`FamilyInheritancePatches:12-36`、`SplitEventsPatch:13-61`、`ZhuluChineseNamePatches:13-123`、`ActorGetNamePrefixPatch:14-52`、`ZhuluChineseNameService.Objects.cs:18-70`。
- **只读适配**：`WorldBoxReadOnlyAdapter`（`Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:107-144,156-237`）、`ActorAccess`（缓存反射 `Actor.data`，`:28-53,61-118`）——只为读数据，不写原版。
- **存档/快照**：
  - 钩子：`ZhuluSavePatch`（`Scripts/Adapters/ZhuluSavePatch.cs:32-93,102-121,126-143,146-158,163-178`）挂在 `SaveManager`/`MapBox` 存档路径；
  - 核心：`ZhuluSaveCore.cs:55-86,89-120,128-158,163-242,245-263,306-323,407-444`；`ZhuluSaveSchema.cs:25-39,50-132`；`ZhuluSnapshotV5.cs:11-40`：
    - v5：`ISnapshotSection<TState>` 注册表 + `Sections` 字典（键 = 王国 id 或 `__global__`）；gzip 魔数校验；`.tmp` + `File.Replace` 原子写；`BackupDepth=3`；v<5 硬切换；缺段跳过、坏段隔离。
  - `world_id` 双写：`MapStats.custom_data.custom_data_string["zlr_world_id"]`（`ZhuluSaveCore.cs:55-86`），避免把 33 的数据错挂到别的世界；王国级持久化写 `Kingdom.data.custom_data_*`，前缀 `zlr_`（`KingdomDataExt.cs:10-57`）。
- **确定性**：`DeterministicRandom`（`DeterministicRandom.cs:16-56`）；`ZhuluConfig` 写/读 `Configs/FeatureFlags.json` 逐行解析（`Scripts/Core/ZhuluConfig.cs:13-60,85-146,149-193`；`ZhuluModConfig.cs:10-54`）。
- **写入口封装**：`WarGateway`（`WarGateway.cs:13-45,78-150`）；`ZhuluWarService:1357-1430`；`ClaimManager:41-95`；`VassalManager:871-935`；`KingdomCivilizationService:18,99-130,163`；`OrthodoxMandateManager:116-148`；`NomadicMandateManager:16,510`；`FactionManager:21,239,518`；`KejuManager:21,202`；`ZhuluTierService:180`；LLM 史官异步队列 + Pump（`Scripts/Main.cs:137-170` 附近）。
- 工程事实：`ZhuluRebuild.csproj:15-20`（net48，引用 `Assembly-CSharp`/`NML`）；仓库**无 LICENSE**（注意复用风险）；注释引用的 `docs/*.md` 不在仓库内（§9）。

### 3.4 True Multiplayer（34）：写入口拦截 + 事件 + 差分轮询

- **形态**：NML 编译型 Mod（`net48`，publicized DLL；`WorldboxMP.Client.csproj:41-49`），Harmony id `alizer.worldboxmp`；`ModMain.cs:17-63` + `NetPump.cs:24-52`；`MirrorManager` 是中心协调（2847 行）。
- **写入口 Prefix 清单**（`GameHooks.cs:24-391` 的直接 `harmony.Patch` 约 51 处，`PatchCreate/PatchRemove/PatchDirty/PatchMember` 循环注册 12 类结构对象 `:395-439`）：
  - `Actor.b6_updateAI`、`die`、`getHit`、`updateStats`、`addStatusEffect`；
  - `MapAction.terraformTile`、`addFire`、`Drop.land`、`addBuilding`；
  - `Projectile.checkHitOnNearbyUnits`；
  - `MapBox.updateSimulation`（`PassiveSim_Prefix`：Follower 返回 false 只跑视觉/移动子集，`:786-861`）；
  - 结构对象成员补丁 `:395-439`；`PatchCreate/PatchRemove/PatchDirty` 生成/删除/脏标记 `:456-468,618-705,864-869,871-895,899-909`。
- **消息**：`MirrorMessage{Kind, SenderId4, Epoch, Payload}`（`src/Shared/Protocol/NetProtocol.cs:20-36`、`Packets.cs:267-279`）；`MirrorKind` 0–37（`Enums.cs:31-183`）；`ConnectKey "WBMP/4"`；两通道（可靠 + 快照 48KB 分块 channel 1）。
- **角色与网络**：King 权威主机、Server 纯中继（King→全员、Follower→King；`src/Server/Net/GameServer.cs:327-349`；`RoomManager.cs:147-181`）。
- **防抖/一致性**：`SnapshotMark` + `MaxPostSnapshotBuffer=50000` 缓冲重放 + epoch 门控（`MirrorManager.cs:272-289,367-445`）；`PeriodicSnapshotSeconds=0`（周期快照被否，改为 30s 基线重置；`:209-265`）；`TryBuildActorState` 字段级 JSON patch（`:2588-2633`）；`_actorFullPeriod = max(30, N/10)`（`:2540-2585`）。
- **晋升自愈**：`CheckLeftFollower → RaiseIdCounters / PurgeStaleZoneBuildings / ResetActorAi / PurgeDestroyQueue / PurgeStaleSet / ClearVisualProjectiles / ClearDanglingLinks`（`MirrorManager.cs:1976-1985,1994-2017,2700-2751,2762-2801,2806-2827`）。
- **对象注册表**：`ObjReg` 12 类（Kind 1–9、20–22；`ActorRemoveKind=10`）（`Enums.cs:188-207`）。
- **对外 API**：`WbmpApi`（`IsAuthority/ApplyingRemote/RegisterChannel`；`src/Client/Api/WbmpApi.cs:23-122`）；`DevRestServer`（端口 8750+；`src/Client/Dev/DevRestServer.cs:20-58`）；`TestBridge.cs:15-35`。
- **文档漂移**：`docs/ARCHITECTURE.md`/`EVENTS.md` 与代码有漂移（net8/Mongo → net10/SQLite 等），以源码为准（§9）。

### 3.5 横向对比表

| 维度 | 31 NML | 32 MCP | 33 逐鹿 | 34 MP |
|---|---|---|---|---|
| 注入方式 | 加载器 + Harmony + Roslyn + 公共化程序集 + Mono.Cecil 热更 | BepInEx 插件 + Unity `PlayerLoop` 调度 + 反射 | NML 编译 mod + Harmony 补丁（登记表）+ 年事件 | NML 编译 mod + Harmony 写入口 Prefix + 事件/差分 |
| 是否改游戏程序集 | 是（publicized、热更 IL） | 否（纯反射） | 否（补丁） | 否（补丁） |
| 扩展面 | 资产库/资源/本地化/UI/配置 | 命令（读写/动作/控制/发现） | 玩法系统 + 存档 | 网络镜像 + 写入口 |
| 时间策略 | 生命周期事件 | 命令即时；调用方轮询 | 年边界 + 自建 Update 泵（4ms/8 国） | 事件 + 100ms/500ms/1s/4s/30s 轮询 |
| 一致性/事务 | `ModEnablePlan`（Commit/Rollback） | 并发闸 + 排队 deadline | 快照 v5 原子写 + 备份 | 快照标记 + 缓冲重放 + epoch + 30s 基线 |
| 失败隔离 | 加载器 try/catch；热更降级 | fail-soft 反射 + 错误码 | 逐补丁隔离 + 兼容性报告 | 自愈 + 晋升清理 |
| 主要坑 | 热更限制、无事件目录、无法卸载 | 重载/类型名/`getSimpleList` 等 11 条 | 属性式补丁静默失败、Village=City | 文档漂移、LiteNetLib 包复用 |

### 3.6 全仓 Harmony 补丁目标汇总（按目标方法）

| 目标方法/类型 | 31 | 32 | 33 | 34 | 用途 |
|---|---|---|---|---|---|
| `AssetLibrary<T>.add` | ✅（AssetExtension） | — | — | — | 捕获新增资产 |
| `Resources.Load/LoadAll` | ✅（ResourcesPatch） | — | — | — | Mod 资源重定向 |
| `LocalizedTextManager` | ✅（LM） | — | — | — | 本地化注入 |
| `MapBox.updateSimulation` | — | — | — | ✅ | 被动模拟（Follower） |
| `MapBox.updateObjectAge` | — | — | ✅ | — | 年边界入队 |
| `Kingdom.updateAge` | — | — | ✅ | ✅ | 年度/每国驱动 |
| `Actor.b6_updateAI` / `die` / `getHit` / `updateStats` / `addStatusEffect` | — | — | 部分（King/继承/家族） | ✅ | 写入口拦截/镜像 |
| `MapAction.terraformTile` / `addFire` / `addBuilding` / `Drop.land` | — | — | — | ✅ | 写入口拦截 |
| `Projectile.checkHitOnNearbyUnits` | — | — | — | ✅ | 弹道命中 |
| `SaveManager` / 存档相关 | — | — | ✅（ZhuluSavePatch） | — | 持久化钩子 |
| `Actor.getOpinion`/家族/新王 | — | — | ✅（多补丁） | — | 玩法语义修正 |
| `MapBox.clearWorld` / `finishMakingWorld` / `generateNewMap` | — | — | — | ✅（生命周期） | 世界切换/快照 |
| `DebugService` 等（NML 自身） | ✅ | — | — | — | 注：`DebugService.cs:69` 曾把 Transpiler 当 Postfix 用的已知 bug |

> 说明：「—」表示四仓库中未发现该仓库对目标方法的补丁锚点；「✅」列依据对应章节所列源码锚点，不代表穷举。

<!-- HANDBOOK_PART3 -->

