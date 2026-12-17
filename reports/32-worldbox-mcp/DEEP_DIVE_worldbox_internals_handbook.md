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
  - **[笔记]**：来自 32 的 `repos/32-worldbox-mcp/docs/game-api-notes.md` 等对 0.51.2 反编译的二手整理（文档称逐字段核对，但本身不是反编译产物）。
  - **[wiki]**：来自 `web_refs/w06-modloader-wiki/` 的官方 wiki 摘录。
  - **[推断]**：由上文证据推理得出、仓库中无直接断言的结论；**[未知]** 表示四仓库证据均未覆盖。
- 不把「报告摘要」当一手证据；当报告摘要与源码/笔记冲突时，以底层的源码或笔记为准并在 §9 单列冲突。
- 正文表格与链式叙述中偶见裸文件名（如 `GameHooks.cs:786-861`）：它们指代上文或相邻行已给出完整路径的同一文件；完整锚点索引见 §8。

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
| `instance` | `static MapBox` | 全局单例；构造即世界存在 | `repos/32-worldbox-mcp/docs/game-api-notes.md:18-22` |
| `width`, `height` | int | 世界格数 = zone × 64（默认 4×4 zone = 256×256） | `repos/32-worldbox-mcp/docs/game-api-notes.md:24-29`；`repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-100` |
| `tiles_map` | `WorldTile[,]` | 二维地图，索引 `[x,y]`；Tiles 文档明确 x 在前 | `repos/32-worldbox-mcp/docs/game-api-notes.md:25-29` |
| `tiles_list` | `WorldTile[]` | 一维平坦化，长度 width×height；有专门 `GetTile(x,y)` 访问器 | `repos/32-worldbox-mcp/docs/game-api-notes.md:25-29` |
| `map_stats` | `MapStats` | 世界统计 + `custom_data` 持久化袋 | `repos/33-zhulu-rebuild/Scripts/Persistence/ZhuluSaveCore.cs:55-86` |
| `world_laws` | 世界法则集合 | 被 34 的 `WorldSync` 快照/同步 | `repos/34-worldbox-multiplayer/src/Client/Mirror/WorldSync.cs:13-40` |
| `era_manager` | 时代管理器 | 有 `updateEffects`；世界年龄 `WorldAgeManager.loadAge/updateEffects` | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861` |
| `units`, `kingdoms`, `cities`, `wars`, `alliances`, `plots`, `religions`, `cultures`, `languages`, `clans`, `families`, `armies`, `buildings`, `subspecies`, `statuses` | `CoreSystemManager<...>` | 活体管理器（见 §1.4） | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:395-439`（PatchMember 注册表） |
| `drop_manager`, `projectiles`, `stack_effects` | 管理器 | 掉落物/弹道/叠层效果；`updateSimulation` 内依次 update | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861` |
| `player_control` | `PlayerControl` | 有 `click_interval`（按住/拖动节流） | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| `tiles_map` 相邻 `TileLibrary.array_tiles` | 256 槽 | 世界地形类型按索引缓存，见 §1.5 | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153` |

**方法 / 生命周期事件**：

| 方法 | 语义 | 证据 |
|---|---|---|
| `setMapSize(int,int)` | 设置世界大小（2–16 zone 范围） | `repos/32-worldbox-mcp/docs/game-api-notes.md:24-29` |
| `generateNewMap()` | 异步生成，经 `SmoothLoader`；**0.51.2 主菜单「新世界」不触发它** | 34 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`；32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:93-137` |
| `finishMakingWorld()` | 世界就绪回调；启动时也触发，不区分「新档/读档」 | 34 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131` |
| `clearWorld()` | 每次读档/新世界都经过；MP 在其前后做 epoch 与 snapshot 重置 | 同 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`；34 `MirrorManager.cs:367-445` |
| `updateSimulation(float)` | **唯一帧模拟主入口**；子步骤见 §2.1 | 34 `GameHooks.cs:786-861` |
| `updateObjectAge()` | 每年边界触发一次 | 33 `ZhuluYearDriverPatch.cs:17-45` |
| `updateMapLayers()` / `updateBuildings()` | 地图层刷新；`updateBuildings` 是 debug-gated no-op | 34 `GameHooks.cs:786-861` |
| `isPaused()` | 返回 `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()` | `repos/32-worldbox-mcp/docs/game-api-notes.md:252-264` |
| `loopWithBrush(centerTile, brushData, perTileAction, power)` | 笔刷遍历骨架，委托内部再展开 | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| `getCurWorldTime()` | 当前世界时间（累计值） | 33 `ZhuluTime.cs:10-25` |
| `GetTile(x,y)` | 按坐标取 `WorldTile` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-386` |

**数组布局**（[源码]/[笔记] 交叉）：
- 坐标顺序 `tiles_map[x,y]`，x 为行主序的第一维；32 的 `GetTileCommand` 明确校验 `x/y` 范围（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Read/GetTileCommand.cs:57-110`）。
- 尺寸换算是「zone × 64」：zone 取值 2–16，默认 `4×4`（256×256），最大 `16×16`（1024×1024）→ `1024×1024 = 1,048,576` 个 `WorldTile` 引用（`repos/32-worldbox-mcp/docs/game-api-notes.md:24-29`；34 `ARCHITECTURE.md:86-100`）。
- 世界身份 = `tiles_map` 引用（34 `WorldSync.cs:13-40`）：`clearWorld` 后该引用变化，因此 34 用 `SnapshotMark` + epoch 门控丢弃跨世界的过期消息（`MirrorManager.cs:272-289`、`:367-445`）。

### 1.3 WorldTile（地图格）

`WorldTile` 是值/引用混用的格对象（在 `tiles_list` 中被缓存复用），所有地形写入都经它。字段来自 `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` 与 32 的 `WorldAccess.cs`。

| 字段 / 方法 | 类型 | 语义 | 证据 |
|---|---|---|---|
| `main_type` | `TileTypeBase`（或 id） | 主地形（深度/底层） | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |
| `top_type` | `TopTileType` | 表层地形（草/路/火/熔岩等） | 同上 |
| `Height` | 数值 | 高度层，与地形正交 | 同上 |
| `x`, `y` | int | 坐标 | 同上 |
| `pos` | `Vector2`（世界/格坐标） | 逻辑位置 | 同上 |
| `_units` | 单位列表（私有） | 本格上的 Actor 缓存，靠 `doUnits` 访问 | 同上 |
| `setTileType(string)` | **地形写入唯一入口** | 内部做资产查找、脏标记、邻接墙重算、统计更新；受 `[Hotfixable]` 无关，直接封住 | 34 `GameHooks.cs:618-705`（`terraformTile` hook 与其调用）；`repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |
| `setTopTileType(TopTileType, bool)` | 表层写入 | 第二参数控制刷新 | 同上 |
| `setFireData` / `startFire` / `stopFire` | 火状态 | 34 在 `addFire` 上打 Prefix 拦截 | `GameHooks.cs:618-705` |
| `doUnits()` | 迭代本格单位 | 与 `_units` 配套 | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |
| `setRoad` / `setBurnedStage` | 表层贴图状态 | 无行为语义，只改视觉 | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |

**写入纪律**：直接给 `main_type` 赋值会跳过 `setTileType` 的邻接墙与统计重算（[推断]，依据是 `setTileType` 被 34 列为必须拦截的写入入口、且 `MapAction.terraformTile` 是其统一封装：`GameHooks.cs:618-705`）。因此所有 Mod 改地形应走 `MapAction.terraformTile(tile, TileType, TopTileType, TerraformOptions, bool)` 或 `WorldTile.setTileType(string)`。

### 1.4 活体对象层：Actor / Kingdom / City / 及其它 Meta 对象

#### 1.4.1 容器：`CoreSystemManager<TObject,TData>`

| 成员 | 语义 | 证据 |
|---|---|---|
| `_hashset` | 内部存储（HashSet 风格，去重 + 无序） | `repos/32-worldbox-mcp/docs/game-api-notes.md:151-183` |
| `IEnumerable`（foreach） | 迭代活体；顺序不保证稳定 | 同上 |
| `Count` | 数量 | 同上 |
| `list` | **懒重建缓存**，由 `checkLists()` 覆盖重建；不是直接存储 | 同上 |
| `getSimpleList()` | 仅 `SimSystemManager` 有；`MetaSystemManager` 没有 | `repos/32-worldbox-mcp/docs/game-api-notes.md:156-183`（11 条 gotcha 之一） |
| `checkLists()` / `beginChecksUnits()` | 重建缓存 / 刷新成员 units 列表 | 同上 |

→ 合规读取：遍历活体用 `foreach` 或 `list`（每帧之后才保证最新），**不要缓存 `checkLists` 前的 `list` 引用跨帧使用**（[推断]，因为 `list` 是缓存而非存储）。

#### 1.4.2 Actor（单位）与 ActorData

| 字段 | 语义 | 证据 |
|---|---|---|
| `id` | 唯一整数 id（**来自 `BaseSystemData.id`，是属性不是字段**） | `repos/32-worldbox-mcp/docs/game-api-notes.md:318`（gotcha 8）；33 `ZhuluSaveSchema.cs:25-39` |
| `data` | `ActorData`（`BaseSystemData` 子类），承载持久字段 | 33 `ActorAccess.cs:28-53`、`:61-118`（缓存反射 `Actor.data`） |
| `asset` | `ActorAsset` 模板 | `repos/32-worldbox-mcp/docs/game-api-notes.md:43-66` |
| `kingdom`, `city` | 所属王国/城市（可为 null） | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`、33 `WorldBoxReadOnlyAdapter.cs:107-144` |
| `current_tile` | 当前格 `WorldTile` | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |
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
| `setParent1/2(Actor, bool)` | 亲子关系 | `repos/32-worldbox-mcp/docs/game-api-notes.md:318`（gotcha 9） |
| `execute` | 返回 `BehResult`（`ref bool __result` 的 IL 编译会失败） | `repos/32-worldbox-mcp/docs/game-api-notes.md:326`（gotcha 10） |

**未观测 / 待定**：`Actor` 完整字段集（只在 32 的反编译笔记 + 33/34 的实际使用面覆盖，未覆盖战斗/背包/装备细分），标 **[未知]**。

#### 1.4.3 Kingdom / KingdomData

| 字段 / 方法 | 语义 | 证据 |
|---|---|---|
| `id`, `name`, `data` | 王国活体 + `KingdomData` | 33 `ZhuluYearDriverPatch.cs:17-45` |
| `data.custom_data_string/long/float` | 私有扩展袋（33 的 `zlr_*` 前缀写这里） | `KingdomDataExt.cs:10-57` |
| `updateAge()` | **每国每年调用一次**；33 在此 Postfix 入队、34 在此驱动年度 | 33 `ZhuluYearDriverPatch.cs:52-102`、34 `GameHooks.cs:456-468` |
| `getOpinion` | 王国间好感，`total` 字段 | `repos/32-worldbox-mcp/docs/game-api-notes.md:326` |
| 税收/忠诚/兵员/外交等 | 33 的 `NativeModifierPatches` 在读取侧做修饰器注入 | 33 `NativeModifierPatches.cs:37-166` |
| `custom_name` | 玩家改名标记 | 33 `WorldBoxReadOnlyAdapter.cs:156-237` |

**`Village` 不存在独立类**：33/32 的注释里出现的 `Village Info/city_select` 与 `createBabyActorFromData(..., City)` 表明 **`Village` = `City`**（同一类两种叫法），转写时直接按 `City` 处理（[笔记+源码]，见 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Read/ListCitiesCommand.cs:55-112` 与 33 `ZhuluYearDriverPatch.cs` 的 `City` 用法）。

#### 1.4.4 City / 其它 Meta 对象

| 对象 | 关键入口 | 证据 |
|---|---|---|
| `City` / `CityData` | `updateCityStatus`（在 `updateSimulation` 内被调）；`City.updateCityStatus` 每帧状态刷新 | 34 `GameHooks.cs:786-861`；`repos/32-worldbox-mcp/docs/game-api-notes.md:151-183` |
| `War` | `WarTypeAsset` 注册到 `war_types_library`；`WarGateway` 是 33 的写入口封装 | 33 `WarGateway.cs:13-45,78-150`；`WarfareManager.cs:24-130` |
| `Alliance` / `Plot` | `PlotAsset` 注册到 `plots_library.add` 并同步 `basic_plots.Add` | 33 `WarfareManager.cs` / `Plots` 注册段（`repos/33-zhulu-rebuild/Scripts/Domain/WarfareManager.cs`） |
| `Religion` / `Culture` / `Language` / `Clan` / `Family` | 各自 `CoreSystemManager`；`ClanTrait` 注册到 `clan_traits` | 33 `RoyalClanTraitManager.cs:20-70`；34 `GameHooks.cs:395-439` |
| `Army` / `Building` / `Subspecies` | 各自 `CoreSystemManager`；`BuildingZonesSystem` 负责建筑区 | 34 `GameHooks.cs:786-861`（`BuildingManager.update`、`BuildingZonesSystem.update`） |
| `Item` | `World.world.items.diagnostic()` 无世界时 NRE | `repos/32-worldbox-mcp/docs/game-api-notes.md:338`（gotcha 11） |
| `Game` 类 | **四仓库证据中未出现**；全局入口实为 `MapBox.instance`/`World.world` 与静态 `Config` | 标 **[未知]**（不编造） |

### 1.5 资产模板层：`AssetManager` / `AssetLibrary<T>` / `Asset`

| 类型 | 关键成员 | 语义 | 证据 |
|---|---|---|---|
| `AssetManager` | `tiles`、`actors`、`powers`（`GodPowerLibrary`）、`traits`、`war_types_library`、`plots_library`、`clan_traits`、`statuses`、`subspecies`、`items`、`buildings`、… | 全部模板库的静态根 | `repos/32-worldbox-mcp/docs/game-api-notes.md:43-66`；33 `WarfareManager.cs`；33 `RoyalClanTraitManager.cs:20-70` |
| `AssetLibrary<T>` | `list`（有序）、`dict`（按 id）、`get(id)`、`has(id)`、`add(asset)` | 模板增删查；`add` 在 NML 中被 Harmony 补丁用于扩展扫描 | `repos/32-worldbox-mcp/docs/game-api-notes.md:70-115`；`repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64` |
| `Asset` | `id`、`name`、`description`、`sprites`、`color` | 模板基类；id 约定：`$`/`_` 前缀用于隐藏/内部模板（`AssetLibrary` 迭代时会按前缀过滤） | `repos/32-worldbox-mcp/docs/game-api-notes.md:70-115` |
| `TileTypeBase` | `unit_death_action`、`step_action`、`step_action_chance`、`force_edge_variation`、`lava` 系列、`grey_goo` | 地形的行为钩子：单位踏入时按概率触发 `step_action` | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`；32 `AssetCatalog.cs:258-316` |
| `ActorAssetLibrary` | 单位模板库 | 单位 `asset` 来源 | `repos/32-worldbox-mcp/docs/game-api-notes.md:43-66` |
| `TileLibrary` | 静态字段 + `array_tiles` 256 槽 | 地形 id ↔ 索引映射；`lava0..lava3`、`grey_goo` 为特殊地形 | 32 `AssetCatalog.cs:46-153` |
| `TileZone` | 世界分区 | 每 zone 64 格；`BuildingZonesSystem` 消费 | 34 `ARCHITECTURE.md:86-100` |

**注册契约（33 的实证写法）**：
- Trait：`AssetManager.traits.add(new ActorTrait{...})` + `traits_to_remove` 互斥链（33 `TraitManager.cs:302-330,465-522`）。
- WarType：注册到 `war_types_library`（33 `WarfareManager.cs:24-130`）。
- Plot：`plots_library.add(...)` 且 `basic_plots.Add(...)`（33 `WarfareManager.cs`）。
- ClanTrait：`clan_traits`（33 `RoyalClanTraitManager.cs:20-70`）。
- NML 的统一做法是 `AssetLinker`：`AddToLibrary` 用反射找到目标 library 的**私有字段 `t`**，再以 `Link{TypeName}` 静态分派完成 link（`repos/31-neomodloader/utils/AssetLinker.cs:181-244,550-577,593-616`）；`AssetExtension.ForEach` 则通过 Harmony 补丁 `AssetLibrary<T>.add` 枚举新增资产（`repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64`）。

### 1.6 GodPower（神权/工具）与五委托

`GodPower` 是「一个按钮 = 一个可执行动作」的原型；`PowerLibrary` 存全部神权（`repos/32-worldbox-mcp/docs/game-api-notes.md:189-199`，以及 32 的 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:27-94`、`PowerDelegateFields.cs:48-87`）。

**五个可驱动委托**（32 的 `PowerDelegateSelector` 纯函数矩阵按顺序挑选）：

| 委托字段 | 签名 | 何时驱动 | 证据 |
|---|---|---|---|
| `click_action` | `bool (WorldTile, string id)`（`PowerActionWithID`） | 点击目标格 | `PowerDelegateSelector.cs:45-94` |
| `click_power_action` | `bool (WorldTile, GodPower)`（`PowerAction`） | 带 power 对象的点击 | 同上 |
| `click_brush_action` | `bool (WorldTile, string id)` | 笔刷范围遍历时 | 同上 |
| `click_power_brush_action` | `bool (WorldTile, GodPower)` | 笔刷 + power 对象 | 同上 |
| `toggle_action` | `void (string id)`（`PowerToggleAction`） | 开关型（如暂停/重力） | 同上 |
| `click_special_action` | — | **不可由 MCP 驱动**（32 显式排除） | `PowerDelegateFields.cs:48-87` |

**字段**：`type`（power 类型枚举）、`unselect_when_window`、`terraform`、`drop_id`、`tile_type`、`actor_asset_id`、`tab_id`、`target_type`、`click_interval`（在 `PlayerControl` 而非委托）、`sound` 等（`PowerDelegateFields.cs:48-87`；`repos/32-worldbox-mcp/docs/game-api-notes.md:189-199`）。

**笔刷与委托的耦合**：单点点击与笔刷点击走不同委托；`Config.current_brush`（默认 `"circ_5"`）的 setter 会填充 `Config.current_brush_data`；`Brush.get(pSize, pID="circ_")` 通过克隆 `circ_1` 生成 `circ_N`（半径 1–50）；`BrushData.pos` 预计算偏移；`MapBox.loopWithBrush(centerTile, brushData, perTileAction, power)` 负责遍历，而委托内部再按 `Config.current_brush_data` 展开（`repos/32-worldbox-mcp/docs/game-api-notes.md:207-244`；32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:78-109,127-168,174-194`）。→ **推断**：给 Mod 暴露「对某格施加某 power」时不能只调单项委托，必须同时处理 `click_action`/`click_brush_action` 的分派与 `current_brush_data` 的临时替换（[推断]，依据是 32 的 `PulsePath` 与 `InvokePowerCommand` 都做了两层处理）。

### 1.7 Config、模拟速度与世界尺寸

`Config` 是**静态类**，跨世界存活；因而 34 必须在换世界时人工重置相关字段（[推断]，依据是 `clearWorld` hook 清单）。

| 静态成员 | 语义 | 证据 |
|---|---|---|
| `Config.paused` | 暂停开关（bool） | `repos/32-worldbox-mcp/docs/game-api-notes.md:252-264` |
| `Config.time_scale_asset` | 当前 `WorldTimeScaleAsset` | 同上 |
| `Config.setWorldSpeed(string, bool)` | 设置速度档（第二参可能为「静默/强制」） | 32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs:30-62` |
| `Config.current_brush` / `current_brush_data` | 当前笔刷 id 与预计算数据 | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| `Config.worldLoading` | `SmoothLoader.isLoading()` | 34 `ARCHITECTURE.md:86-131` |
| `Config.time_scale_asset` 档位表 | 10 档：`slow_mo`、`x1`、`x2`、`x3`、`x4`、`x5`、`x10`、`x15`、`x20`、`x40` | `repos/32-worldbox-mcp/docs/game-api-notes.md:252-264`；32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Discovery/ListSpeedsCommand.cs:20-26` |

**`WorldTimeScaleAsset` 字段**：`multiplier`、`ticks`、`conway_ticks`、`sonic`、`render_skip`。**注意**：`x40` 档的 `multiplier` 实际是 20（不是 40），`x20` 档是 15 等——以 `ListSpeeds` 的实测表为准（`repos/32-worldbox-mcp/docs/game-api-notes.md:258-264`；`ListSpeedsCommand.cs:20-26`）。

**有效暂停**（三条件或）：`Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`（`repos/32-worldbox-mcp/docs/game-api-notes.md:255-264`）。→ **[推断]** 只把 `Config.paused=true` 并不能保证模拟停住（窗口激活/广告仍会挡）；反过来广告弹出会「假暂停」，MCP/MP 的时间判断必须用这个复合判定或直接用 `Date.getCurrentYear()` 观察变化。

**世界尺寸**：`zone × 64`，zone ∈ [2,16]，默认 4×4 = 256×256，最大 16×16 = 1024×1024（`repos/32-worldbox-mcp/docs/game-api-notes.md:24-29`；`SetMapSize` 相关命令 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:84`）。

### 1.8 时间、存档与全局单例

| 符号 | 语义 | 证据 |
|---|---|---|
| `Date.getCurrentYear()` | **权威年份**（不是 `world_time`） | 33 `ZhuluTime.cs:10-25`；33 `ZhuluYearDriverPatch.cs:17-45` |
| `MapBox.getCurWorldTime()` | 当前世界时间（累计） | 33 `ZhuluTime.cs:10-25` |
| `MapStats.world_time` | 存档里的世界时间；与 `getCurrentYear` 不同步 | 33 `ZhuluTime.cs:10-25` |
| `SaveManager.saveWorldToDirectory(string, bool, bool)` | 存档写盘 | 32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SaveWorldCommand.cs:87-132` |
| `SaveManager.loadWorld(string, bool)` | 读档（**internal**） | 32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-56` |
| `SaveManager.loadMapFromBytes(byte[])` | 从字节载入地图 | 32 `LoadWorldCommand.cs:176-205` |
| `MapBox.currentWorldToSavedMap().toZip()` | 当前世界 → 存档对象 → zip（**zlib 压缩 JSON**） | 32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SaveWorldCommand.cs:37,116-132` |
| `MapStats.custom_data.custom_data_string` | 世界级自定义持久化（`SaveCustomData` / `CustomDataContainer<string>`，`dict` 为 internal） | 33 `ZhuluSaveCore.cs:55-86`；`MapStats` 相关 `ZhuluSnapshotV5.cs:11-40` |
| `BaseSystemData.custom_data_string/long/float` | 活体级自定义持久化（private） | 33 `KingdomDataExt.cs:10-57` |
| `BaseSystemData.id` | **属性**（不是字段）；`MapStats.id_<type_id>` 与 `id_status`（statuses 特判） | `repos/32-worldbox-mcp/docs/game-api-notes.md:318`；33 `ZhuluSaveSchema.cs:25-39` |
| `SmoothLoader` | 异步加载/世界生成进度 | 34 `ARCHITECTURE.md:86-131` |
| `ScrollWindow.isWindowActive()`、`RewardedAds.isShowing()` | 暂停原因输入 | `repos/32-worldbox-mcp/docs/game-api-notes.md:255-264` |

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

> 说明：以上顺序按 34 `PassiveSim_Prefix` 里逐行保留的「允许子集」反推；原方法体未在四仓库中逐行出现，故个别调用顺序为 **[推断]**（见 `GameHooks.cs:786-861` 的注释与 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131` 的叙述）。但「`updateSimulation` 是唯一模拟总入口」「其内部以 ActorManager → statuses → building → city → drop/projectile → era 的次序推进」有 34 源码直接支持。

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

- 设置速度：`Config.setWorldSpeed(string, bool)`，底层替换 `Config.time_scale_asset`（32 `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs:30-62`；`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SetSpeedCommand.cs:79-121`）。
- 10 档见 §1.7；注意 `x40` 档 `multiplier=20` 这类「名字与数值不一致」的坑（`repos/32-worldbox-mcp/docs/game-api-notes.md:258-264`）。
- 暂停：`Config.paused` 只是三个暂停源之一；有效暂停 = `Config.paused || ScrollWindow.isWindowActive() || RewardedAds.isShowing()`（`repos/32-worldbox-mcp/docs/game-api-notes.md:255-264`）。32 的 `PauseCommand` 直接写 `Config.paused`（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/PauseCommand.cs:32,50,58-67`）。
- 倍速不是「加速循环次数」，而是改变 `WorldTimeScaleAsset.ticks`/`multiplier`/`render_skip` 后由游戏自己换算（[推断]，依据是 32 只改 `Config.time_scale_asset` 就能生效，且 `GameSpeedAccess` 不触碰 `updateSimulation` 调用频率）。
- 34 的**时间同步节拍**：King 每 **4s** 推送时间（`MirrorManager.cs:2121-2246` 附近的常量），Follower 的本地时间由 `PassiveSim` 冻结（见 §3.4）。

### 2.4 可观测的模拟粒度

| 粒度 | 入口 | 说明 | 证据 |
|---|---|---|---|
| 帧 | `MapBox.updateSimulation(pElapsed)` | 每帧；`pElapsed` 是帧耗时 | 34 `GameHooks.cs:786-861` |
| 单位 AI | `Actor.b6_updateAI(float)` | 每个 Actor 每帧（或按 `render_skip` 节流）调用；34 在 `b6_updateAI` 拦写入 | `GameHooks.cs:24-120` |
| 单位移动 | `u10_checkSmoothMovement(float)`、`updatePathMovement()` | 沿 `current_path` 逐格；`next_step_position` 为下一格目标 | 32 `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`；34 `GameHooks.cs`（被动模式保留移动） |
| 单位数据刷新 | `updateStats()` | 属性/装备汇总刷新；34 拦截该写入 | `GameHooks.cs:864-869` |
| 单位死亡 | `die`、`getHit` | 34 拦截写入入口 | `GameHooks.cs:24-120` |
| 状态 | `addStatusEffect`、`StatusManager.checkDead` | 状态写入与死亡清理 | `GameHooks.cs:24-120,786-861` |
| 建筑 | `BuildingManager.update`、`BuildingZonesSystem.update` | 建筑与建筑区 | `GameHooks.cs:786-861` |
| 城市 | `City.updateCityStatus` | 城市状态刷新 | `GameHooks.cs:786-861` |
| 年 | `MapBox.updateObjectAge` / `Kingdom.updateAge` | 见 §2.2 | 33 `ZhuluYearDriverPatch.cs:17-45` |
| 外部轮询 | 32 的读命令；34 的 100ms/500ms/1s/4s/30s 差分 | 见 §2.5 | 32 `repos/32-worldbox-mcp/docs/command-reference.md:7-16`；34 `ARCHITECTURE.md:86-131` |

**重要**：`checkLists()` 与 `beginChecksUnits()` 只保证在特定调用点刷新成员列表；`list` 是缓存（`repos/32-worldbox-mcp/docs/game-api-notes.md:151-183`）。→ 跨帧持有 `manager.list` 引用是未定义行为（[推断]）。

### 2.5 帧 vs tick：32 与 34 的两种「外部时间」

- **32（MCP）**：没有 tick 概念，命令即时（主线程队列内执行），另提供 `PulsePath` 把一次 power 调用重复成 1–200 个脉冲、25s 预算、四类停止 reason（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-13,33-45`）；`InvokePowerCommand` 每帧最多 32 动作（`MainThreadDispatcher.cs:119-165`）。轮询侧由调用方（智能体）决定频率。
- **34（MP）**：把模拟「事件化 + 差分化」，三档轮询（`repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`，`MirrorManager.cs:2121-2246,2335-2407,2429-2448,2453-2469`）：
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
  → ICommand.Execute（repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/ICommand.cs:28-55；需主线程的标注 RequiresMainThread）
  → MainThreadDispatcher.Enqueue（ConcurrentQueue；每帧≤32 动作；MainThreadDispatcher.cs:119-165）
  → Unity PlayerLoop.Update → WorldBoxBridgeTick（MainThreadDispatcher.cs:42-116,280-351）
  → InvokePowerCommand.Execute（repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:342-425,459-590）
      ├─ PowerDelegateSelector.Select（纯函数：按委托矩阵选 click_action / click_brush_action / toggle_action…；PowerDelegateSelector.cs:45-94）
      ├─ 若带笔刷：BrushAccess 读 Config.current_brush_data（repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:78-109）
      │               → 预计算偏移（BrushData.pos）→ 逐格调用
      └─ 对每格：委托(WorldTile, id/power) → 原版逻辑
                  → 如为地形：MapAction.terraformTile(...) → WorldTile.setTileType(...)
  → 返回结构化结果（含实际执行格数 / reason）
```

- 端到端失败点（均有源码）：无世界时 `World.world` 为 null；`Brush.get` 半径超 1–50；委托为空（`PowerDelegateSelector` 返回 null → 明确报错而非静默，见 `PowerDelegateSelector.cs:27-28,45-94`）。
- 32 的「反射三原语」贯穿全链：`GameRefs` 缓存类型/字段/方法（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameRefs.cs:34-167`）、`WorldAccess`（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-386`）、`AssetCatalog`（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153,258-316`）；全部 fail-soft：找不到就返回 `null`/false 并让命令层报 `NotFound`（[笔记]，见 `repos/32-worldbox-mcp/docs/command-reference.md:7-16`）。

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
- Mod 基类 `BasicMod<T>` 生命周期顺序：`OnModLoad → Awake → OnEnable → Start → Update`（`repos/31-neomodloader/api/BasicMod.cs:102-114,154-171`，`repos/31-neomodloader/api/IMod.cs:10-33`）。
- `IStagedLoad`：`Init`/`PostInit` 两个钩子（`repos/31-neomodloader/api/IStagedLoad.cs:13-25`）。
- `IModFeature` + `ModFeatureManager`：特性依赖 DAG，`Init` 顺序与依赖解析（`repos/31-neomodloader/api/IModFeature.cs:6-19`、`repos/31-neomodloader/api/IModFeatureManager.cs:6,32`、`repos/31-neomodloader/api/ModFeatureManager.cs:45-50,80-112,283-300`）。
- `ModDeclare`（mod 清单/JML）：`Dependencies`、`OptionalDependencies`、`IncompatibleWith`、`TargetGameBuild`、`UsePublicizedAssembly`（`repos/31-neomodloader/api/ModDeclare.cs:15-36,178-239,251-257`）。
- 依赖求解：`ModDepenSolveService` 拓扑/可选/冲突（`repos/31-neomodloader/services/ModDepenSolveService.cs:84-109,144-183,185-259`）。
- **事务式启用计划** `ModEnablePlan`：`repos/31-neomodloader/services/ModEnablePlan.cs:5-20`；批量启用时先计划再 Commit，失败 Rollback——**这是 NML 最值得借鉴的工程决策**：「先 plan 校验、再 commit、失败可回滚」在同一帧内完成（[源码]，`WorldBoxMod.cs:163-175`）。
- 编译加载：`ModCompileLoadService` 用 Roslyn 在运行时编译 mod（`:148-178,315-360,404,452-463,619-641,1051-1056`）；publicized 程序集解包（`WorldBoxMod.cs:253-326`）。
- 运行时重载 `ModReloadService` + `ModReloadUtils`（见 3.1.2）。
- 下载/更新：`InstalledMod`（`repos/31-neomodloader/services/InstalledMod.cs:82`）、`ModDownloadService:222-223`、`WorkshopDownloadQueue:100-110,258-264`；**NML 无法卸载已加载 mod**（附件/限制，报告自述）。

**3.1.2 `[Hotfixable]` 热重载（Mono.Cecil + MonoMod Detour）**

- 标记：`[Hotfixable]` 特性（`repos/31-neomodloader/api/attributes/HotfixableAttribute.cs:5-8`），`IReloadable`（`repos/31-neomodloader/api/IReloadable.cs:5-12`），`ModReloadService`（`repos/31-neomodloader/services/ModReloadService.cs:16-30,45-54`），核心逻辑在 `repos/31-neomodloader/utils/ModReloadUtils.cs:44-92,94-110,128-134,1070-1257,1199-1221,1501-1518`。
- 机制：用 Mono.Cecil 读取新旧 DLL → 对比方法 IL 体 → 对变化方法用 `DynamicMethod` 重发射 → `MonoMod.RuntimeDetour.Detour` 替换（`ApplyReplacement`）（`ModReloadUtils.cs:1070-1257`）。
- 限制（wiki + 源码）：
  - **只能改方法体，不能改签名**；泛型方法与 async 状态机降级；新程序集导致静态状态分裂；部分改动需重启游戏（`web_refs/w06-modloader-wiki/Mod进阶教程8-模组重载.md:5-23`）。
  - `ActorAsset` 覆盖被认为不安全；匿名函数可热更（同 wiki）。
- **为什么重要**：这是四仓库中**唯一**不改加载器而直接替换宿主 IL 的机制；对自研引擎的启示是「热更 = 方法体替换 + 版本/状态隔离」，而不是「重载整个 Mod」。

**3.1.3 资源重定向与资产链接**

- `ResourcesPatch`（`repos/31-neomodloader/utils/ResourcesPatch.cs:25-33,115-122,157-204,206-245,247-330,336-380,390-420`）：Harmony 补丁 `Resources.Load` / `Resources.LoadAll`，用 `ResourceTree` 把 Mod 的 `GameResources/` 文件按类型接入（`.png` → `Sprite`，`.ab` → `AssetBundle`，其它 → `TextAsset`；`web_refs/w06-modloader-wiki/Mod制作教程6-资源加载.md:3-11,25-27`）；`sprites.json` 与 `.meta` 提供元数据（同 wiki）。
- `AssetLinker`（`repos/31-neomodloader/utils/AssetLinker.cs:20-32,53-74,91-105,181-244,550-577,593-616`）：把 Mod 的资产对象装进游戏模板库；`AddToLibrary` 反射找 library 的**私有 `t`**；`Link{TypeName}` 静态分派做 `id` 回填（如 `string` id → 对象引用）。
- `AssetExtension.ForEach`：Harmony 补丁 `AssetLibrary<T>.add` 捕获新增资产（`repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64`）。
- `DataExtension`：`SerializedCustomData{ModId, DataVersion, Data}`，把 Mod 数据塞进游戏存档（`repos/31-neomodloader/general/game/extensions/DataExtension.cs:18-54,60-103`）——与 33 的 `custom_data_*` 异曲同工（NML 为所有 Mod 提供了统一名字空间）。
- 本地化：`LM` 补丁 `LocalizedTextManager` + `AddToCurrentLocale`（`repos/31-neomodloader/general/LM.cs:254,338-354`）；
- UI：`WindowCreator.CreateEmptyWindow`（`repos/31-neomodloader/general/WindowCreator.cs:25-59`）；`PowerButtonCreator.CreateSimpleButton/CreateWindowButton/CreateGodPowerButton/CreateToggleButton`（`repos/31-neomodloader/general/PowerButtonCreator.cs:28,83-110,132,184-212`）；`TabManager.CreateTab/SetLayout`（白名单）/`AddPowerButton/UpdateLayout`（`repos/31-neomodloader/general/ui/tab/TabManager.cs:23-28,69-83,96-140,202-266`；`WrappedPowersTab.cs:34-44,62-73,97-130`；`ReconstructedVanillaTab.cs:20-23`；`PowersTabExtension.cs:9,27,56`）；`SpriteTextureLoader.addSprite/getSprite`。
- 配置：`ModConfig` 的 schema/state 合并（`repos/31-neomodloader/api/ModConfig.cs:423-437,500-550,748`），`default_config.json` 默认值。

**3.1.4 Listener / Handler（版本漂移）**

- wiki 与 34 的 `repos/34-worldbox-multiplayer/docs/EVENTS.md` 仍列 `NeoModLoader.General.Event.Listeners.*`（AbstractListener/AbstractHandler、7 个 Listener 表、HarmonyTranspiler 注入；`web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:8-16,22-28,33`；`repos/34-worldbox-multiplayer/docs/EVENTS.md:8-11,16-26,28-85`）。
- **但当前快照 31（b7f41407）中 `repos/31-neomodloader/general/event/` 目录不存在**（[源码缺失]）。→ 结论：这是**版本漂移**：监听体系在近期 NML 被移除/迁移，新 Mod 不应依赖；事件扩展应回到 Harmony 补丁或自建轮询（34 的做法）。

### 3.2 worldbox-mcp（32）：纯反射控制面

- **形态**：BepInEx 5 插件（`net462`），`Plugin.cs:38-104,139-206` 注册 `MainThreadDispatcher`，HTTP 在 `127.0.0.1` 上以 `TcpListener` 实现（**不是 HttpListener**：`HttpBridge.cs:70,77,79,100`，`HttpListener/Parse 失效坑`）。
- **不引用游戏程序集**：全部通过 `GameRefs`/`WorldAccess`/`AssetCatalog`/`BrushAccess`/`GameSpeedAccess`/`GameUiAccess` 缓存反射（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameRefs.cs:34-167` 等），fail-soft 返回 null/false，由命令层翻译为错误码（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/ICommand.cs:28-55`）。
- **线程契约**：`RequiresMainThread` 标记；`MainThreadDispatcher` 以 `ConcurrentQueue` + Unity `PlayerLoop.Update` 执行；每帧动作上限 32、per-frame job 上限 32、**30s 排队 deadline（不是看门狗）**；`ConcurrencyGate` 8 槽并发/2s 等待（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:25-69`；`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Http/HttpBridge.cs:527-560,584,626,727`）。
- **能力发现**：`ListPowers`/`ListSpeeds`/`ListTiles`/`ListTowers` 等只读目录（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Discovery/ListPowersCommand.cs:23-30,63-110`；`ListSpeedsCommand.cs:20-26`；`ListTilesCommand.cs:15-20`）——**先查询再执行**的控制面契约，这是自研系统应当内建的能力。
- **笔刷/脉冲合成**：`BrushAccess`（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:78-109,127-168,174-194`）、`PowerDelegateSelector` 纯函数矩阵（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:27-28,45-94`）、`PowerDelegateFields`（`:48-87`）、`PulsePath`（1–200 脉冲、25s 预算、四类停止 reason `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-13,33-45`），`InvokePowerCommand` 的脉冲循环（`:593-640`）与 `PaintTileCommand`（`:94-253`）、`SpawnCommand`（`:104-239,242-269`）。
- **控制类命令**：`PauseCommand`、`SetSpeedCommand`、`GenerateWorldCommand`、`LoadWorldCommand`、`SaveWorldCommand`（锚点见 §1.7/§1.8）。
- **存档读取**：`SaveFileReader` 256MiB 上限、stat-before-open（先 stat 再打开）、撕裂读检测（`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`）；`SavePathResolver` 用 `GetFullPath` 做包含判定防目录穿越（`SavePathResolver.cs:42-69,138`）。
- **读命令**：`GetWorldStateCommand:37-91`、`GetTileCommand:57-110`、`ListKingdomsCommand:59-117`、`ListCitiesCommand:55-112`、`QueryActorsCommand:17-28,102-103`、`GetUiStateCommand:10-17,48-67`。
- **多智能体会话层**：角色/权限/迷雾/回合/消息总线（32 的 Session 架构，见 `repos/32-worldbox-mcp/docs/architecture.md:123-146`；`repos/32-worldbox-mcp/docs/command-reference.md:113-127,131-145`）。
- 状态：`repos/32-worldbox-mcp/docs/compatibility.md` 的可靠/实验标记（🔵/✅）；v0.5.0/0.6.0 仅静态证据（未实测）。

### 3.3 ZhuluRebuild（33）：编译型玩法重写的接入方式

- **接入**：`BasicMod<Main>`；`Main.OnModLoad` 启动装配（`repos/33-zhulu-rebuild/Scripts/Main.cs:44-123`）；`Main.Update` 每帧 4ms/8 国预算 + 每 3s 低频 + 年份回退检测（`:125-184`）；`ZhuluBootstrap` 装配各服务（`repos/33-zhulu-rebuild/Scripts/Core/ZhuluBootstrap.cs:52-192,195-216,260-299,302-361`）。
- **补丁登记与兼容性**：`ZhuluPatchRegistry`（`repos/33-zhulu-rebuild/Scripts/Core/ZhuluPatchRegistry.cs:25-109,136-180,183-253,258-298`）：Purposes 36 项 = 31 属性式 + 5 手挂；`Id = 外层 + 内层`；`patch_mask.txt` 可屏蔽；`InstallAll` 逐项 try/catch 隔离；`ZhuluCompatibilityReport` 用 `Harmony.GetPatchInfo` 回查实际补丁（`ZhuluCompatibilityReport.cs:29-129`）。**教训**：`[HarmonyPatch]` 属性式对 internal 方法可能静默失败，所以必须回查并报告。
- **年度驱动**：见 §2.2/§2.6 链 B。
- **修饰器管道**：`ModifierPipeline`：`(base + ΣAdd) × ΠMult`；写时复制 `AggSnapshot`；`ModifierChannels` 15 通道（`repos/33-zhulu-rebuild/Scripts/Gameplay/ModifierPipeline.cs:20-36,38-102,104-118,151-217`；`ModifierChannels.cs:8-52`）；`Suspended` 软回滚。`NativeModifierPatches` 在读取侧 Postfix 应用（`NativeModifierPatches.cs:37-196`），`CombatChannelPatches` 战斗通道（`CombatChannelPatches.cs:9-52,55-66`）。
- **资产注册**：Trait（`TraitManager.cs:302-330,465-522`）、WarType（`WarfareManager.cs:24-130`）、Plot（`WarfareManager.cs`）、ClanTrait（`RoyalClanTraitManager.cs:20-70`）。
- **行为补丁集**：`DegenerateCityGuardPatch:9-16,19-114,118-134`、`NoHeirSuccessionPatch:29-95,101`、`KingTraitPatch:17-35`、`KingSapientGatePatch:13-64`、`FamilyInheritancePatches:12-36`、`SplitEventsPatch:13-61`、`ZhuluChineseNamePatches:13-123`、`ActorGetNamePrefixPatch:14-52`、`ZhuluChineseNameService.Objects.cs:18-70`。
- **只读适配**：`WorldBoxReadOnlyAdapter`（`repos/33-zhulu-rebuild/Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:107-144,156-237`）、`ActorAccess`（缓存反射 `Actor.data`，`:28-53,61-118`）——只为读数据，不写原版。
- **存档/快照**：
  - 钩子：`ZhuluSavePatch`（`repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluSavePatch.cs:32-93,102-121,126-143,146-158,163-178`）挂在 `SaveManager`/`MapBox` 存档路径；
  - 核心：`ZhuluSaveCore.cs:55-86,89-120,128-158,163-242,245-263,306-323,407-444`；`ZhuluSaveSchema.cs:25-39,50-132`；`ZhuluSnapshotV5.cs:11-40`：
    - v5：`ISnapshotSection<TState>` 注册表 + `Sections` 字典（键 = 王国 id 或 `__global__`）；gzip 魔数校验；`.tmp` + `File.Replace` 原子写；`BackupDepth=3`；v<5 硬切换；缺段跳过、坏段隔离。
  - `world_id` 双写：`MapStats.custom_data.custom_data_string["zlr_world_id"]`（`ZhuluSaveCore.cs:55-86`），避免把 33 的数据错挂到别的世界；王国级持久化写 `Kingdom.data.custom_data_*`，前缀 `zlr_`（`KingdomDataExt.cs:10-57`）。
- **确定性**：`DeterministicRandom`（`DeterministicRandom.cs:16-56`）；`ZhuluConfig` 写/读 `Configs/FeatureFlags.json` 逐行解析（`repos/33-zhulu-rebuild/Scripts/Core/ZhuluConfig.cs:13-60,85-146,149-193`；`ZhuluModConfig.cs:10-54`）。
- **写入口封装**：`WarGateway`（`WarGateway.cs:13-45,78-150`）；`ZhuluWarService:1357-1430`；`ClaimManager:41-95`；`VassalManager:871-935`；`KingdomCivilizationService:18,99-130,163`；`OrthodoxMandateManager:116-148`；`NomadicMandateManager:16,510`；`FactionManager:21,239,518`；`KejuManager:21,202`；`ZhuluTierService:180`；LLM 史官异步队列 + Pump（`repos/33-zhulu-rebuild/Scripts/Main.cs:137-170` 附近）。
- 工程事实：`ZhuluRebuild.csproj:15-20`（net48，引用 `Assembly-CSharp`/`NML`）；仓库**无 LICENSE**（注意复用风险）；注释引用的 `docs/*.md` 不在仓库内（§9）。

### 3.4 True Multiplayer（34）：写入口拦截 + 事件 + 差分轮询

- **形态**：NML 编译型 Mod（`net48`，publicized DLL；`WorldboxMP.Client.csproj:41-49`），Harmony id `alizer.worldboxmp`；`ModMain.cs:17-63` + `NetPump.cs:24-52`；`MirrorManager` 是中心协调（2847 行）。
- **写入口 Prefix 清单**（`GameHooks.cs:24-391` 的直接 `harmony.Patch` 约 51 处，`PatchCreate/PatchRemove/PatchDirty/PatchMember` 循环注册 12 类结构对象 `:395-439`）：
  - `Actor.b6_updateAI`、`die`、`getHit`、`updateStats`、`addStatusEffect`；
  - `MapAction.terraformTile`、`addFire`、`Drop.land`、`addBuilding`；
  - `Projectile.checkHitOnNearbyUnits`；
  - `MapBox.updateSimulation`（`PassiveSim_Prefix`：Follower 返回 false 只跑视觉/移动子集，`:786-861`）；
  - 结构对象成员补丁 `:395-439`；`PatchCreate/PatchRemove/PatchDirty` 生成/删除/脏标记 `:456-468,618-705,864-869,871-895,899-909`。
- **消息**：`MirrorMessage{Kind, SenderId4, Epoch, Payload}`（`repos/34-worldbox-multiplayer/src/Shared/Protocol/NetProtocol.cs:20-36`、`Packets.cs:267-279`）；`MirrorKind` 0–37（`Enums.cs:31-183`）；`ConnectKey "WBMP/4"`；两通道（可靠 + 快照 48KB 分块 channel 1）。
- **角色与网络**：King 权威主机、Server 纯中继（King→全员、Follower→King；`repos/34-worldbox-multiplayer/src/Server/Net/GameServer.cs:327-349`；`RoomManager.cs:147-181`）。
- **防抖/一致性**：`SnapshotMark` + `MaxPostSnapshotBuffer=50000` 缓冲重放 + epoch 门控（`MirrorManager.cs:272-289,367-445`）；`PeriodicSnapshotSeconds=0`（周期快照被否，改为 30s 基线重置；`:209-265`）；`TryBuildActorState` 字段级 JSON patch（`:2588-2633`）；`_actorFullPeriod = max(30, N/10)`（`:2540-2585`）。
- **晋升自愈**：`CheckLeftFollower → RaiseIdCounters / PurgeStaleZoneBuildings / ResetActorAi / PurgeDestroyQueue / PurgeStaleSet / ClearVisualProjectiles / ClearDanglingLinks`（`MirrorManager.cs:1976-1985,1994-2017,2700-2751,2762-2801,2806-2827`）。
- **对象注册表**：`ObjReg` 12 类（Kind 1–9、20–22；`ActorRemoveKind=10`）（`Enums.cs:188-207`）。
- **对外 API**：`WbmpApi`（`IsAuthority/ApplyingRemote/RegisterChannel`；`repos/34-worldbox-multiplayer/src/Client/Api/WbmpApi.cs:23-122`）；`DevRestServer`（端口 8750+；`repos/34-worldbox-multiplayer/src/Client/Dev/DevRestServer.cs:20-58`）；`TestBridge.cs:15-35`。
- **文档漂移**：`repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md`/`EVENTS.md` 与代码有漂移（net8/Mongo → net10/SQLite 等），以源码为准（§9）。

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

---

## 4. 世界生成 / 地图层 / 笔刷工具

### 4.1 世界生成与生命周期

| 阶段 | 入口 | 已知行为 | 证据 |
|---|---|---|---|
| 设置尺寸 | `MapBox.setMapSize(int,int)` | zone×64；2–16 zone | `repos/32-worldbox-mcp/docs/game-api-notes.md:24-29`；`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/GenerateWorldCommand.cs:23,45,84` |
| 生成 | `MapBox.generateNewMap()` | 异步，经 `SmoothLoader`；**0.51.2 主菜单「新世界」不触发该函数** | 34 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`；32 `GenerateWorldCommand.cs:93-137` |
| 加载中判定 | `Config.worldLoading = SmoothLoader.isLoading()` | 加载期间不要派发写入命令 | 34 `ARCHITECTURE.md:86-131` |
| 就绪 | `MapBox.finishMakingWorld()` | 启动时也触发（不区分新档/读档），故必须配合 `tiles_map` 引用或 `world_id` 判重 | 34 `ARCHITECTURE.md:86-131` |
| 清理 | `MapBox.clearWorld()` | 每次读档/新世界都经过；MP 在此清 epoch/snapshot 状态 | 34 `ARCHITECTURE.md:86-131`；`MirrorManager.cs:367-445` |
| 读档 | `SaveManager.loadWorld(path, bool)`（internal）→ `loadMapFromBytes(byte[])` | **postfix 时 `World.world` 仍指向旧世界**（32 gotcha 4） | 32 `LoadWorldCommand.cs:40-56,176-205`；`repos/32-worldbox-mcp/docs/game-api-notes.md:291` |
| 存档 | `MapBox.currentWorldToSavedMap().toZip()`；`SaveManager.saveWorldToDirectory(...)` | zip = zlib 压缩 JSON；读归档有 256MiB 上限 | 32 `SaveWorldCommand.cs:37,87-132`；`SaveFileReader.cs:43-104` |

**生成算法本体**：四仓库没有任何噪声/种子/预览实现细节 → **[未知]**。已知的仅是「zone×64」「`SmoothLoader` 异步」「主菜单新世界不走 `generateNewMap`」三条行为约束（32 `GenerateWorldCommand.cs:93-137`；34 `ARCHITECTURE.md:86-131`）。→ 自研工程不要把「调用 `generateNewMap` 就能生成世界」当契约；要显式提供「新世界命令」与「世界就绪事件」并携带 `world_id`。

### 4.2 地图层（双层地形 + 高度 + 摘要）

- **双层**：`main_type`（主地形，深层）+ `top_type`（表层）+ `Height`，三者正交（`repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`）。→ 改「表层」与改「主地形」是两套入口（`setTopTileType` vs `setTileType`），底层墙体重算、单位可通行性由主地形决定（[推断]）。
- **唯一写入口**：`WorldTile.setTileType(string)`；内部做：资产查找 → 脏标记 → 邻接墙重算 → 统计更新（[笔记]，`repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`；34 在 `terraformTile` 与 `setTileType` 关联链上拦截：`GameHooks.cs:618-705`）。批量地形的官方封装是 `MapAction.terraformTile(WorldTile, TileType, TopTileType, TerraformOptions, bool)`。
- **地形行为钩子**：`TileTypeBase.unit_death_action`、`step_action`、`step_action_chance`、`force_edge_variation`（`repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`）。即：**站在某地形上按概率触发一个委托**——`lava0..lava3`、`grey_goo` 就是内置的「特殊 step 行为」地形（32 `AssetCatalog.cs:258-316`；`TileLibrary` 静态字段 + `array_tiles` 256 槽）。
- **火**：`setFireData`、`startFire`、`stopFire`；34 在 `addFire` 拦截（`GameHooks.cs:618-705`）。
- **建筑区**：`BuildingZonesSystem` 按 zone 管理；34 在晋升/清理时 `PurgeStaleZoneBuildings`（`MirrorManager.cs:1976-1985` 段）。
- **地图更新**：`updateMapLayers()` 在 `updateSimulation` 内调用；`updateBuildings()` 是 debug-gated no-op（`GameHooks.cs:786-861`）。
- **统计**：`MapStats`（`world_time`、`id_<type_id>`、`id_status`、`custom_data`）；`MapStats.custom_data.custom_data_string` 是 `CustomDataContainer<string>`，`dict` 为 internal（33 `ZhuluSaveCore.cs:55-86`）。

### 4.3 笔刷工具

| 概念 | 行为 | 证据 |
|---|---|---|
| `Config.current_brush` | 默认 `"circ_5"`；setter 填充 `Config.current_brush_data` | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| `Brush.get(pSize, pID="circ_")` | 克隆 `circ_1` 生成 `circ_N`；半径 1–50 | 32 `BrushAccess.cs:78-109,127-168`；`repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| `BrushData.pos` | 预计算偏移（相对中心格的 `Vector2Int` 数组） | 同上 |
| `MapBox.loopWithBrush(centerTile, brushData, perTileAction, power)` | 遍历骨架；委托内部再按 `Config.current_brush_data` 展开 | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| 点击 vs 笔刷委托 | 单点走 `click_action`/`click_power_action`；笔刷走 `click_brush_action`/`click_power_brush_action` | `PowerDelegateSelector.cs:45-94` |
| 节流 | `PlayerControl.click_interval`（在 `PlayerControl` 而非委托） | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| 拖动/按住 | 每帧重复调用（无内建防抖） | [推断]（依据 32 的 `PulsePath` 需自带预算与停止 reason） |
| 热键 | `HotkeyLibrary.many_mod`（批量） | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| MCP 脉冲 | `PulsePath`：pulses 1–200，25s 预算，四类停止 reason | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-13,33-45` |
| MCP 涂格 | `PaintTileCommand` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:94-253` |
| MCP 召唤 | `SpawnCommand` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/SpawnCommand.cs:104-239,242-269` |

**要点**：笔刷不是「一次函数调用」，而是「以 `current_brush_data` 为半径集合，逐格调用委托」；外部驱动时若只改半径而不重算 `current_brush_data`，半径会静默不生效（[推断]，来自 setter 与 `BrushAccess` 的双段结构）。

### 4.4 存档/快照格式对比

| 系统 | 格式 | 原子性/安全 | 证据 |
|---|---|---|---|
| 原版 | zip（zlib 压缩 JSON）；`loadMapFromBytes` | 无内置校验；32 侧做 256MiB 上限、stat-before-open、撕裂读检测 | 32 `SaveFileReader.cs:43-104`；`SaveWorldCommand.cs:37,116-132` |
| 33 快照 v5 | gzip 魔数 + JSON；`Sections` 字典（王国 id / `__global__`） | `.tmp` + `File.Replace`；`BackupDepth=3`；缺段跳过、坏段隔离；v<5 硬切 | `ZhuluSaveCore.cs:89-120,128-158,163-242,245-263,306-323,407-444`；`ZhuluSnapshotV5.cs:11-40`；`ZhuluSaveSchema.cs:50-132` |
| 34 世界快照 | 48KB 分块 channel 1；`SnapshotMark` + 50000 条缓冲重放 + epoch | 换世界丢弃旧 epoch；30s 全量基线重置 | `MirrorManager.cs:209-265,272-289,367-445`；`Enums.cs:31-183` |

---

## 5. 对自研 WorldBox-like 的启示

原则：**把四个仓库靠反射/补丁/轮询才勉强得到的每一样能力，做成引擎的一等公民**；否则将来任何 Mod、AI 代理、联机层都会重复付出同样的代价。

### 5.1 应内建的扩展点（按优先级）

**Must（没有就会被迫反射）**
1. **显式对象模型分层**：`Template(asset) / Live(entity) / World / GlobalRuntimeConfig` 四层，实体持有稳定 `EntityId`（64 位，永不复用）+ `Kind`，避免 WorldBox 的「`BaseSystemData.id` 是属性、`MapStats.id_<type>` 字符串键、`Village=City` 这类隐式约定」。
2. **类型安全事件总线**：`world_created/loaded/cleared`、`year_boundary`、`kingdom_year`、`actor_spawned/died`、`tile_changed`、`speed_changed`、`sim_paused(reason)`、`save_begin/end`。世界事件必须带 `world_id + epoch`（MP 的 epoch 教训）。只读观察者与可改写拦截器分开（不搞 Harmony）。
3. **单点写入守卫（write guards / interceptors）**：所有会改状态的方法只允许经「命令对象」执行，命令先过拦截器链（可短路、可替换）；默认拒绝直接字段写。对应 34 的 51 处 Prefix 拦截——若引擎内建，就只需实现一次。
4. **稳定命令控制面 + 能力发现**：`list_capabilities`（powers/tiles/speeds/commands 的 schema 与范围）+ 结构化错误码（而不是 32 的 fail-soft null）+ 幂等键。所有外部调用只走这一面，不暴露内部对象指针。
5. **主线程调度器**：单队列、按帧预算（动作数 + 时间片）、队列 deadline、取消令牌、**明确区分「排队超时」与「执行超时」**（32 的 30s deadline 不是看门狗就是教训）。
6. **时间模型**：区分 `frame` 与 `sim_tick`；`sim_tick` 由「暂停原因集合」裁决（用户暂停/窗口失焦/过场/调试断点），而不是单个 bool（WorldBox 三条件或的教训）；速度档位表要「名字 = 数值」；年边界是显式事件而非函数内分支。
7. **持久化分区注册表**：`ISaveSection`（key + schema_version + migrate + domain 绑定）；世界级/实体级自定义数据统一袋（类型化 API，不暴露 `dict` internal）；`save_id`/`world_id` 双写并写进每个分区；原子写（tmp + replace）、多代备份、坏段隔离、缺段跳过；存档/读档默认在主线程完成并带「写入批次」概念（33 的 `Sections`/`File.Replace` 做法）。
8. **世界身份与生命周期**：`world_id` 在创建时分配、读档时恢复、复制存档时可选重生成；`world_loaded` 事件在**新世界对象完全可用之后**才触发（避免 `World.world` 仍是旧世界的坑）。

**Should**
9. **资产注册三步协议**：`define → validate（id 唯一/引用存在/冲突检测）→ link（引用回填）`，并提供「资产库变更」事件（NML `AssetLinker` 的显式化）。
10. **可热替换的脚本层**：只允许替换纯函数/方法体，签名与状态变更走版本化迁移；热更单元带版本号，禁止「新程序集产生静态状态分裂」（NML `[Hotfixable]` 的教训）。
11. **修饰器管道**：`value = (base + ΣAdd) × ΠMult`，按通道（税收/兵员/忠诚/战斗…）隔离；读取侧应用、写时复制快照、可 Suspended 回滚；确定性骰子以 `(seed, year, salt)` 为键（33 的 `ModifierPipeline` + `DeterministicRandom`）。
12. **联机可选同步钩子**：所有写命令产出「变更集（delta）」而不是让同步层轮询；变更集带 authority epoch、可重放、仓储化（快照 + 增量）。（34 的差分轮询是被迫方案，自研不应照抄。）
13. **调试/代理接口**：状态快照 JSON、命令面、会话/权限/回合（32 的 Session 层）；调试接口与游戏逻辑同进程、同线程、同鉴权模型。

**Nice**
14. 资源重定向（按目录 & 清单）、本地化表合并、UI 扩展点（窗口/按钮/tab 的声明式注册）、配置 schema + 合并策略（NML 的 `ModConfig` 模型，特别是「默认配置与用户配置的合并规则要可预测」）。
15. 模组启用计划事务（plan → validate → commit/rollback）。
16. 补丁/扩展健康报告（安装后回查实际生效项并报告：33 的 `ZhuluCompatibilityReport` 思想）。

### 5.2 建议的最小数据模型

```
World { WorldId id; string saveId; ulong seed; int zoneX, zoneY; WorldConfig cfg;
        MapLayer mainLayer; MapLayer topLayer; HeightLayer height; TileZoneGrid zones;
        EntityStore<Actor> actors; EntityStore<Kingdom> kingdoms; ...;
        EventBus events; SavePartitionRegistry saves; MessageLog log; }

Entity<Data> { EntityId id; EntityKind kind; Data data; WorldId wid; bool alive; }

Command { string name; Schema args; IdempotencyKey key; ActorId issuer; Permission perm; }
→ InterceptorChain(before) → Handler → InterceptorChain(after) → DeltaSet → Events

ISaveSection { string key; int schema; Save(Writer, World); Load(Reader, World); Migrate(old, new); }

ValueRef { int baseValue; ModifierSet mods; }  // 修饰器挂读取侧
```

字段设计要点：
- 不用 `float` 存金钱/时间等累计值（避免 `dots` 语义的浮点漂移；33 的快照以 `long` 口径存经济/兵力，[推断] 来自 `ZhuluSaveSchema` 的 `long` 扩展袋）。
- 数据变更只经 `Command`；字段公开为只读视图 + `SetXxx(cmd)`。
- 每个跨帧缓存（如 `manager.list`）要么是值快照、要么标 `volatile/generation`，禁止裸暴露（WorldBox `list` 缓存的教训）。

### 5.3 该做什么 / 不该照抄什么（≥2 个取舍对照）

| 主题 | WorldBox 现状（事实 + 锚点） | 该做（借鉴） | 不该照抄 |
|---|---|---|---|
| 扩展机制 | 全 `internal/private`；四仓库靠反射/Harmony 补丁（`repos/32-worldbox-mcp/docs/game-api-notes.md:15-37`；`GameHooks.cs:24-391`） | 内建类型安全事件 + 写入拦截器 + 资产注册协议 | 让 Mod 去 Harmony 补丁 51 处、反射 `_hashset`/`list`、硬编码方法名字符串（重载即 `AmbiguousMatchException`，`game-api-notes.md:276`） |
| 时间与年度 | 「年」在 `updateObjectAge` 内；`getCurrentYear`/`getCurWorldTime`/`MapStats.world_time` 三值不等价（`ZhuluTime.cs:10-25`） | 单一仿真时钟 + 显式 tick/year 事件 + 暂停原因集合 | 用函数签名去猜「年」；把 `Config.paused` 当唯一暂停源；把 `world_time` 当年份 |
| 持久化 | `custom_data_string/long/float` 私有袋 + `MapStats.custom_data`；各 Mod 自建 schema（`KingdomDataExt.cs:10-57`；`ZhuluSaveCore.cs:55-86`） | 分区注册表 + 版本迁移 + 原子写 + 备份 + `world_id` | 直接塞进私有 `dict`；不校验魔数/不带版本号；用 `File.WriteAllText` 覆盖写 |
| 联机/外部同步 | 34：写入口 Prefix 拦截 + 差分轮询 + 30s 基线重置（`ARCHITECTURE.md:86-131`）；32：反射 + 主线程队列 | 权威端在写命令上产出 delta；客户端消费 delta；快照仅作 join 基线 | 对每个实体字段去反射轮询、按 JSON patch 修补；48KB 分块快照 + 50k 缓冲重放作为常态机制（自研应让快照便宜到随时可发） |
| 补丁/扩展加载 | NML：Harmony + 资产 link 反射私有字段 `t`；33：36 项补丁登记 + 回查 | 扩展声明（依赖/冲突/游戏版本）+ 事务化 plan/commit/rollback + 加载后健康检查 | 依赖字符串 id 去 `AssetLibrary.dict` 暗碰；属性式补丁失败静默；假设 `[Hotfixable]` 能改签名 |
| 资源加载 | `ResourcesPatch` 重定向 `Resources.Load`；`.png/.ab/其它` 三分流（wiki `Mod制作教程6-资源加载.md:3-11`） | 显式的资产根 + 清单 + 校验 | 绑死 Unity `Resources` 路径命名约定；用 `GetHashCode()` 做稳定 id（MP 教训：C# `string.GetHashCode()` 非稳定） |
| 版本耦合 | 32 对 0.51.2 逐字段笔记；版本一升即失效（`game-api-notes.md:5-11`）；34 文档与代码漂移 | 用公开 API + 版本协商；记「已知可用版本」 | 把反编译得到的字段名当稳定 API 写死在业务里；只写文档不校验漂移 |

---

## 6. 关键数据结构字段表与常量表

### 6.1 表 A：WorldTile（地图格，逐字段）

| 字段 | 类型（按笔记/用法） | 可写？ | 写入口 | 备注 |
|---|---|---|---|---|
| `main_type` | `TileTypeBase` / id | 只经 `setTileType(string)` | `WorldTile.setTileType` | 触发墙体重算/统计 |
| `top_type` | `TopTileType`（枚举/资产） | 经 `setTopTileType(TopTileType,bool)` | 同上 | 表层与主地形正交 |
| `Height` | 数值 | [未知] | [未知] | 与地形正交 |
| `x`,`y` | int | 否 | — | 与 `tiles_map[x,y]` 一致 |
| `pos` | `Vector2` | 否 | — | 逻辑位置 |
| `_units` | 私有列表 | 否 | `doUnits()` | 本格单位缓存 |
| `setTileType(string)` | — | 方法 | — | 唯一地形写入口 |
| `setTopTileType(TopTileType,bool)` | — | 方法 | — | 第二参为刷新控制 [推断] |
| `setFireData`/`startFire`/`stopFire` | — | 方法 | `MapAction.addFire` 被 34 拦截 | 火 |
| `setRoad`/`setBurnedStage` | — | 方法 | — | 视觉贴图 |
| `doUnits()` | 迭代器 | — | — | 遍历 `_units` |

锚点：`repos/32-worldbox-mcp/docs/game-api-notes.md:122-144`；`repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-386`；`repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:618-705`。

### 6.2 表 B：Actor / ActorData（单位，字段级）

| 字段 | 类型 | 语义 | 证据锚点 |
|---|---|---|---|
| `id` | int（`BaseSystemData.id` 属性） | 唯一 id；非字段，反射需取属性 | `repos/32-worldbox-mcp/docs/game-api-notes.md:318` |
| `data` | `ActorData` | 持久数据；33 用反射缓存访问 | `repos/33-zhulu-rebuild/Scripts/Naming/ActorAccess.cs:28-53,61-118`（`ActorAccess.cs`） |
| `asset` | `ActorAsset` | 模板 | `repos/32-worldbox-mcp/docs/game-api-notes.md:43-66` |
| `kingdom`,`city` | `Kingdom`,`City`（可空） | 归属 | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` |
| `current_tile` | `WorldTile` | 当前格 | 同上 |
| `current_position`,`next_step_position` | 位置 | 移动目标 | 同上 |
| `current_path`,`current_path_index`,`is_moving` | 路径/游标/标志 | 寻路状态 | 同上 |
| `ai.action`,`ai.task` | 行为/任务 | `b6_updateAI` 驱动 | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:24-120` |
| `stats` | `BaseStats` | 生命/伤害等 | `GameHooks.cs:864-869` |
| `intelligence/diplomacy/warfare/stewardship/renown/level` | 数值 | 六维 + 等级 | `repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluYearDriverPatch.cs:211-275` |
| `_profession` | 私有 | 职业 | 同上 |
| `timer_jump_animation`,`animation_container` | 视觉 | 动画 | `GameHooks.cs:786-861` |
| `data.custom_data_string/long/float` | 私有扩展袋 | 第三方持久化 | `repos/33-zhulu-rebuild/Scripts/Persistence/KingdomDataExt.cs:10-57` |
| `data.custom_name` | 标记 | 玩家是否改名 | `repos/33-zhulu-rebuild/Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:156-237` |

### 6.3 表 C：容器与注册表（双注册表核心）

| 结构 | 存储 | 访问 | 写 | 陷阱 |
|---|---|---|---|---|
| `AssetLibrary<T>` | `list` + `dict` | `get(id)`、`has(id)` | `add(asset)` | id 唯一性；`$`/`_` 前缀过滤；NML 用 Harmony 拦截 `add` |
| `CoreSystemManager<TObject,TData>` | `_hashset` | `foreach`、`list`（缓存）、`Count` | 原版方法 | `list` 为 `checkLists()` 重建的缓存；`getSimpleList()` 仅 `SimSystemManager` 有 |
| `MapStats` | 字典/字段 | `world_time`、`id_<type>`、`custom_data` | 原版 | `id_status` 特判；`custom_data.dict` internal |
| `SaveManager` | — | `loadWorld` internal；`loadMapFromBytes` | `saveWorldToDirectory` | 读档 postfix 时 `World.world` 仍旧世界 |
| `TileLibrary` | 静态字段 + `array_tiles[256]` | 按 id/索引 | 初始化 | 特殊地形 `lava0..3`、`grey_goo` |
| `Config` | 静态字段 | 直接读 | 直接写 | 跨世界存活，需手动重置 |

### 6.4 表 D：常量 / 阈值 / 预算表

| 常量 | 值 | 所属 | 意义 | 锚点 |
|---|---|---|---|---|
| zone 范围 | 2–16 | MapBox | 世界尺寸换算 | `repos/32-worldbox-mcp/docs/game-api-notes.md:24-29` |
| 默认世界 | 4×4 zone = 256×256 | MapBox | 默认尺寸 | 同上 |
| 最大世界 | 1024×1024 格 | MapBox | 数组规模 | 同上 |
| 默认笔刷 | `"circ_5"` | Config | 半径 5 | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| 笔刷半径 | 1–50 | Brush | 合法范围 | 32 `BrushAccess.cs:78-109` |
| 速度档 | 10 档（`slow_mo,x1,x2,x3,x4,x5,x10,x15,x20,x40`） | Config | `x40.multiplier=20` | `ListSpeedsCommand.cs:20-26` |
| MCP 每帧动作上限 | 32 | MainThreadDispatcher | 帧预算 | `MainThreadDispatcher.cs:119-165` |
| MCP 每帧 job 上限 | 32 | MainThreadDispatcher | 帧预算 | 同上 |
| MCP 排队 deadline | 30s | MainThreadDispatcher | 非看门狗 | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:192-252` |
| MCP 并发闸 | 8 槽 / 2s 等待 | ConcurrencyGate | HTTP 准入 | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:25-69` |
| MCP 回压 | 60s backstop | HttpBridge | 请求超时 | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Http/HttpBridge.cs:70,584,626,727` |
| MCP body 上限 | 4MB | HttpBridge | 请求体 | `HttpBridge.cs:584` |
| MCP 脉冲 | 1–200 次 / 25s 预算 | PulsePath | 批量 power | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-13,33-45` |
| 存档读上限 | 256MiB | SaveFileReader | 防 OOM | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` |
| 33 帧预算 | 4ms / 8 国 | Main.Update | 防卡顿 | `repos/33-zhulu-rebuild/Scripts/Main.cs:125-184` |
| 33 低频节拍 | 3s | Main.Update | 低频任务 | 同上 |
| 33 全局阶段 | 5 阶段 × 3s | ZhuluYearDriverPatch | 年度相位 | `ZhuluYearDriverPatch.cs:106-149` |
| 33 快照备份 | `BackupDepth=3` | ZhuluSaveCore | 多代备份 | `ZhuluSaveCore.cs:163-242` |
| 33 快照版本 | v5（v<5 硬切） | ZhuluSnapshotV5 | 版本门 | `ZhuluSnapshotV5.cs:11-40` |
| 34 快照分块 | 48KB（channel 1） | MirrorManager | 快照传输 | `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131` |
| 34 快照缓冲 | 50000 条 | MirrorManager | `MaxPostSnapshotBuffer` | `MirrorManager.cs:272-289` |
| 34 周期快照 | 0（禁用） | MirrorManager | `PeriodicSnapshotSeconds=0` | `MirrorManager.cs:209-265` |
| 34 时间同步 | 4s | MirrorManager | 节拍 | `MirrorManager.cs:2121-2246` |
| 34 结构轮询 | 100ms / 500ms / 1s / 4s / 30s | MirrorManager | 多档 | `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131` |
| 34 actor 轮转 | 60/轮；`_actorFullPeriod=max(30,N/10)` | MirrorManager | 全量周期 | `MirrorManager.cs:2540-2585` |
| 34 测试端口 | 8750+ | DevRestServer | 调试 | `repos/34-worldbox-multiplayer/src/Client/Dev/DevRestServer.cs:20-58` |
| 34 协议版本 | `"WBMP/4"` | 协议 | 连接键 | `repos/34-worldbox-multiplayer/src/Shared/Protocol/NetProtocol.cs:20-36`（`ConnectKey`） |
| 33 快照分区期望 | 23（自检）vs 25（摘要） | 冲突 | 见 §9 | `ZhuluCompatibilityReport.cs:29-129` |

> 注：34 的 100ms/500ms/1s/4s/30s 与「60/轮」来自 `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131` 与 `MirrorManager.cs:2121-2246,2540-2585` 的常数/注释；不同子系统的具体周期可能细分为 2s/5s（结构中段），已在 §2.5 标注。

---

## 7. 避坑清单（按类别；现象 → 原因 → 对策）

### 7.1 反射与类型（32 的 11 条 + 33/34 补充）

| # | 现象 / 触发 | 原因 | 对策 | 锚点 |
|---|---|---|---|---|
| 1 | `Type.GetMethod(name, flags)` 抛 `AmbiguousMatchException` | 目标方法有重载 | 用 `GetMethods` + 参数个数/类型精确筛选；缓存 `MethodInfo` | `repos/32-worldbox-mcp/docs/game-api-notes.md:276` |
| 2 | `[HarmonyPatch]` 属性式对 internal 方法静默不生效 | 属性式在 NML 动态程序集下解析到 0Harmony 或目标不可见 | 显式 `harmony.Patch(AccessTools.Method(...))` + `Harmony.GetPatchInfo` 回查 | `repos/32-worldbox-mcp/docs/game-api-notes.md:281`；33 `ZhuluPatchRegistry.cs:258-298`；`ZhuluCompatibilityReport.cs:29-129` |
| 3 | `AccessTools.Method` 参数个数写错 → 静默返回 null → 补丁未挂、无报错 | 工具方法不抛异常 | 每个 `MethodInfo` 断言非空；启动时打印补丁报告 | `repos/32-worldbox-mcp/docs/game-api-notes.md:286` |
| 4 | `loadWorld` 的 postfix 里 `World.world` 仍指向旧世界 | 新世界对象尚未替换静态单例 | 用 `finishMakingWorld`/`clearWorld` + `tiles_map` 引用比较；不在 postfix 直接读 `World.world` | `repos/32-worldbox-mcp/docs/game-api-notes.md:291` |
| 5 | `generateNewMap` 在 0.51.2 主菜单「新世界」不触发 | 菜单路径走了另一套流程 | 以 `clearWorld`/`finishMakingWorld` 为生命周期信号 | `repos/32-worldbox-mcp/docs/game-api-notes.md:297`；34 `ARCHITECTURE.md:86-131` |
| 6 | `getSimpleList()` 不存在 | 仅 `SimSystemManager` 有，`MetaSystemManager` 无 | 用 `foreach` 或 `list`（`checkLists()` 后） | `repos/32-worldbox-mcp/docs/game-api-notes.md:302` |
| 7 | 字符串类型名 `[HarmonyPatch("Docks",...)]` 在 NML 动态程序集下解析到 0Harmony | 程序集解析上下文 | 用 `Type` 或 `AccessTools.TypeByName` 获取后再 Patch | `repos/32-worldbox-mcp/docs/game-api-notes.md:308` |
| 8 | 反射 `id` 取不到 | `BaseSystemData.id` 是**属性**不是字段 | 用 `GetProperty` | `repos/32-worldbox-mcp/docs/game-api-notes.md:318` |
| 9 | `setParent1/2` 调用类型不匹配 | 签名是 `(Actor, bool)` | 按签名调用 | `repos/32-worldbox-mcp/docs/game-api-notes.md:323` |
| 10 | `getOpinion` 返回类型用 `int` 会失败；`execute` 用 `ref bool __result` 编不过 | 返回 `KingdomOpinion`（`.total`）；`execute` 返回 `BehResult` | `KingdomOpinion.total`；`__result` 用 `BehResult` 类型或 `object` | `repos/32-worldbox-mcp/docs/game-api-notes.md:326` |
| 11 | `World.world.items.diagnostic()` 在无世界时 NRE | `items` 或 `world` 未初始化 | 先判空；启动早期不访问 | `repos/32-worldbox-mcp/docs/game-api-notes.md:338` |
| 12 | `Village` 类型找不到 | 没有 `Village` 类，即 `City` | 直接用 `City` | §1.4.3；32 `ListCitiesCommand.cs:55-112` |
| 13 | `System.ValueTuple` 在 Unity Mono 不可靠 | Mono 程序集兼容 | 用自定义 struct/tuple 类 | 34/33 代码风格（`ValueTuple` 零使用，[推断]） |
| 14 | `string.GetHashCode()` 跨进程/跨版本不一致 | C# 实现不稳定 | 用 FNV-1a 等确定性哈希（33 的 `DeterministicRandom`） | `DeterministicRandom.cs:16-56` |

### 7.2 模拟、时间与写入

| # | 现象 / 触发 | 原因 | 对策 | 锚点 |
|---|---|---|---|---|
| 15 | 设 `Config.paused=true` 后模拟仍在动 | 有效暂停是三条件或 | 同时检查 `ScrollWindow.isWindowActive()`、`RewardedAds.isShowing()` | `repos/32-worldbox-mcp/docs/game-api-notes.md:255-264` |
| 16 | 外部只改 `Config.current_brush` 后半径无效 | 需重置 `Config.current_brush_data`（setter 填充） | 改笔刷后强制 setter 或经 `BrushAccess` | `repos/32-worldbox-mcp/docs/game-api-notes.md:207-244` |
| 17 | 直接赋值 `tile.main_type` 后墙/统计错乱 | 绕过 `setTileType` 的副作用 | 只走 `setTileType`/`terraformTile` | `GameHooks.cs:618-705` |
| 18 | Follower 侧再触发一次网络发送（回声风暴） | 远端应用也走了写入口 Prefix | `ApplyingRemote` 期间直通不记录/不发送 | `WbmpApi.cs:23-122`；`MirrorManager.cs:912-1052` |
| 19 | 换世界后旧包污染新世界 | 无 epoch 或未清缓冲 | 以 `tiles_map` 引用/epoch 丢弃；`SnapshotMark` 缓冲重放 | `MirrorManager.cs:272-289,367-445` |
| 20 | 每帧轮询全部实体卡顿 | 无差量/无基线重置 | 多档轮询 + 全量周期 max(30,N/10)s + 30s 基线 | `MirrorManager.cs:2540-2585,2668-2693` |
| 21 | 年度任务在同一王国同一年重复执行 | 年边界被多个入口触发 | 以「年+王国 id」幂等键覆盖合并；年份回退检测 | 33 `ZhuluYearDriverPatch.cs:52-102`；`Main.cs:125-184` |
| 22 | `world_time` 与「年份」不一致导致年度判定错位 | 三者不等价 | 只用 `Date.getCurrentYear()` | `ZhuluTime.cs:10-25` |
| 23 | 从 `loadWorld` 里做写入被覆盖或崩 | 读档期间世界未就绪 | 用 `Config.worldLoading`/`finishMakingWorld` 门控 | 34 `ARCHITECTURE.md:86-131` |
| 24 | 主线程外访问 `Application.persistentDataPath` 异常 | Unity API 仅主线程 | 路径解析提前在主线程完成并缓存（32 的 `SavePathResolver`） | 32 `SavePathResolver.cs:42-69` |

### 7.3 加载、补丁与持久化

| # | 现象 / 触发 | 原因 | 对策 | 锚点 |
|---|---|---|---|---|
| 25 | 热更后签名变化/静态状态分裂 | `[Hotfixable]` 只替换方法体 | 只改方法体；状态走迁移；跨程序集共享静态不热更 | `ModReloadUtils.cs:1070-1257,1501-1518`；wiki `Mod进阶教程8-模组重载.md:5-23` |
| 26 | 依赖 `NeoModLoader.General.Event.Listeners.*` 编译失败 | 当前 NML 快照无 `repos/31-neomodloader/general/event/` 目录 | 用 Harmony 或轮询；锁定 NML 版本 | §3.1.4；wiki `Mod进阶教程2-监听与处理.md:8-16` |
| 27 | 依赖升级后 Mod DLL 不加载 | HarmonyX→MonoMod.Backports、Newtonsoft 13.0.4 等 | 固定依赖版本；只引用 NML 暴露的 API | 34 报告自述；31 `WorldBoxMod.cs:57-64` |
| 28 | 无法卸载已加载 Mod | NML 无卸载路径 | 用「禁用 + 重启」；设计为幂等初始化 | 31 报告自述；`repos/31-neomodloader/services/ModReloadService.cs:16-30` |
| 29 | 用 Json.NET 合并补丁把配置字段重置 | 游戏 `JsonHelper.read_settings` 用 `DefaultValueHandling.IgnoreAndPopulate` | 合并时显式保留缺省；自写逐行解析（33 的 `FeatureFlags.json`） | `ZhuluConfig.cs:13-60` |
| 30 | 存档损坏 / 半截写 | 非原子写 | `.tmp` + `File.Replace`；多代备份；魔数校验 | `ZhuluSaveCore.cs:163-242,407-444` |
| 31 | 分区缺失/坏段导致整档失败 | 强耦合全量解析 | 缺段跳过、坏段隔离；版本硬门（v<5） | `ZhuluSnapshotV5.cs:11-40`；`ZhuluSaveCore.cs:89-120` |
| 32 | Mod 数据挂到别的世界 | 只按「存档槽」关联 | `world_id` 双写进 `MapStats.custom_data` 与分区 | `ZhuluSaveCore.cs:55-86` |
| 33 | 共享同一个 `MirrorMessage` 实例并发收包导致串包 | LiteNetLib 包处理器复用实例 | 收包即拷贝（`MirrorMessage` 复制后再入队） | 34 报告自述（LiteNetLib 坑） |
| 34 | 在 `updateSimulation` 里做重活导致掉帧 | 帧内同步 | 只入队 O(1)；重活进 33 式 `Update` 泵（4ms/8 国） | `ZhuluYearDriverPatch.cs:52-102`；`Main.cs:125-184` |
| 35 | UI 注入 tab 被拒 | `TabManager.SetLayout` 有白名单 | 用 `CreateTab`/`AddPowerButton` 走白名单路径 | `repos/31-neomodloader/general/ui/tab/TabManager.cs:96-140,202-266` |

---

## 8. 证据锚点索引（主题 → 符号 → 锚点 → 说明）

| # | 主题 | 符号 | 锚点 | 说明 |
|---|---|---|---|---|
| 1 | 版本 | 0.51.2 / SHA256 | `repos/32-worldbox-mcp/docs/game-api-notes.md:5-11` | 证据基线 |
| 2 | World 单例 | `MapBox.instance`/`World.world` | `repos/32-worldbox-mcp/docs/game-api-notes.md:15-37` | 同一对象 |
| 3 | 世界字段 | tiles_map/tiles_list/width/height | `repos/32-worldbox-mcp/docs/game-api-notes.md:24-29` | 数组布局 |
| 4 | 资产层 | `AssetManager` | `repos/32-worldbox-mcp/docs/game-api-notes.md:43-66` | 模板库根 |
| 5 | 资产库 | `AssetLibrary<T>` | `repos/32-worldbox-mcp/docs/game-api-notes.md:70-115` | list/dict/get/has/add |
| 6 | 地图格 | `WorldTile`/`TileTypeBase` | `repos/32-worldbox-mcp/docs/game-api-notes.md:122-144` | 字段与钩子 |
| 7 | 活体容器 | `CoreSystemManager` | `repos/32-worldbox-mcp/docs/game-api-notes.md:151-183` | `_hashset`/`list`/`getSimpleList` |
| 8 | 动作配方 | action recipes | `repos/32-worldbox-mcp/docs/game-api-notes.md:187-201` | 调用模式 |
| 9 | 笔刷 | `current_brush`/`Brush.get`/`loopWithBrush` | `repos/32-worldbox-mcp/docs/game-api-notes.md:203-245` | 半径 1–50 |
| 10 | 速度 | `time_scale_asset`/10 档 | `repos/32-worldbox-mcp/docs/game-api-notes.md:248-267` | x40=20 |
| 11 | 11 条 gotcha | 全部 | `repos/32-worldbox-mcp/docs/game-api-notes.md:276-347` | 逐条编号 1–11 |
| 12 | 双注册表 | two registry | `repos/32-worldbox-mcp/docs/game-api-notes.md:351-361` | 模板 vs 活体 |
| 13 | 主线程调度 | `MainThreadDispatcher` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:42-116,119-165,192-252,280-351,357-394` | 32/帧、30s deadline |
| 14 | 并发闸 | `ConcurrencyGate` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Threading/ConcurrencyGate.cs:25-69` | 8 槽/2s |
| 15 | HTTP | `HttpBridge` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Http/HttpBridge.cs:70,77,79,100,527-560,584,626,727` | TcpListener/Loopback |
| 16 | 反射缓存 | `GameRefs` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameRefs.cs:34-167` | fail-soft |
| 17 | 世界访问 | `WorldAccess` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/WorldAccess.cs:48-386` | 读写辅助 |
| 18 | 资产目录 | `AssetCatalog` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-153,258-316` | TileLibrary |
| 19 | 笔刷访问 | `BrushAccess` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/BrushAccess.cs:78-109,127-168,174-194` | 半径与偏移 |
| 20 | 速度访问 | `GameSpeedAccess` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameSpeedAccess.cs:30-62` | setWorldSpeed |
| 21 | UI 访问 | `GameUiAccess` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Reflection/GameUiAccess.cs:42-157` | 读 UI 状态 |
| 22 | 委托选择 | `PowerDelegateSelector` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PowerDelegateSelector.cs:27-28,45-94` | 五委托矩阵 |
| 23 | 委托字段 | `PowerDelegateFields` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PowerDelegateFields.cs:48-87` | 字段表 |
| 24 | 脉冲 | `PulsePath` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/PulsePath.cs:12-13,33-45` | 1–200/25s |
| 25 | 调用链 | `InvokePowerCommand` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:342-425,459-590,593-640` | 动作端到端 |
| 26 | 存档安全 | `SaveFileReader`/`SavePathResolver` | `repos/32-worldbox-mcp/mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`；`SavePathResolver.cs:42-69,138` | 256MiB/穿越防护 |
| 27 | NML 生命周期 | `WorldBoxMod.Update` | `repos/31-neomodloader/WorldBoxMod.cs:87-212` | 编译/加载/commit-rollback/Init-PostInit |
| 28 | NML 基类 | `BasicMod<T>` | `repos/31-neomodloader/api/BasicMod.cs:102-114,154-171` | 五阶段 |
| 29 | NML 依赖 | `ModDepenSolveService` | `repos/31-neomodloader/services/ModDepenSolveService.cs:84-109,144-183,185-259` | 拓扑/可选/冲突 |
| 30 | NML 事务 | `ModEnablePlan` | `repos/31-neomodloader/services/ModEnablePlan.cs:5-20` | Commit/Rollback |
| 31 | NML 热更 | `ModReloadUtils` | `repos/31-neomodloader/utils/ModReloadUtils.cs:1070-1257,1501-1518` | IL 对比+Detour |
| 32 | NML 资源 | `ResourcesPatch` | `repos/31-neomodloader/utils/ResourcesPatch.cs:157-330` | Load/LoadAll |
| 33 | NML 资产 | `AssetLinker` | `repos/31-neomodloader/utils/AssetLinker.cs:181-244,550-577,593-616` | AddToLibrary/Link |
| 34 | NML 扩展 | `AssetExtension`/`DataExtension` | `repos/31-neomodloader/general/game/extensions/AssetExtension.cs:33-64`；`DataExtension.cs:18-54` | add 拦截/自定义数据 |
| 35 | NML UI | `TabManager`/`PowerButtonCreator` | `repos/31-neomodloader/general/ui/tab/TabManager.cs:96-140`；`repos/31-neomodloader/general/PowerButtonCreator.cs:83-110,184-212` | 扩展 UI |
| 36 | wiki 监听 | Listener/Handler | `web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:8-16,22-28,33` | 版本漂移参照 |
| 37 | wiki 重载 | 热更限制 | `web_refs/w06-modloader-wiki/Mod进阶教程8-模组重载.md:5-23` | 只能改方法体 |
| 38 | wiki 资源 | png/ab/text | `web_refs/w06-modloader-wiki/Mod制作教程6-资源加载.md:3-11,25-27` | 资源分流 |
| 39 | 33 接入口 | `Main` | `repos/33-zhulu-rebuild/Scripts/Main.cs:44-123,125-184` | OnModLoad/Update 预算 |
| 40 | 33 年驱动 | `ZhuluYearDriverPatch` | `repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluYearDriverPatch.cs:17-45,52-102,106-149,211-275` | 年边界/阶段/单位 |
| 41 | 33 补丁登记 | `ZhuluPatchRegistry` | `repos/33-zhulu-rebuild/Scripts/Core/ZhuluPatchRegistry.cs:25-109,136-180,183-253,258-298` | 36 项/隔离/回查 |
| 42 | 33 兼容性 | `ZhuluCompatibilityReport` | `repos/33-zhulu-rebuild/Scripts/Core/ZhuluCompatibilityReport.cs:29-129` | GetPatchInfo 回查 |
| 43 | 33 时间 | `ZhuluTime` | `repos/33-zhulu-rebuild/Scripts/Core/ZhuluTime.cs:10-25` | 三时间源 |
| 44 | 33 修饰器 | `ModifierPipeline` | `repos/33-zhulu-rebuild/Scripts/Gameplay/ModifierPipeline.cs:20-36,38-102,104-118,151-217` | 公式/快照/回滚 |
| 45 | 33 通道 | `ModifierChannels` | `repos/33-zhulu-rebuild/Scripts/Gameplay/ModifierChannels.cs:8-52` | 15 通道 |
| 46 | 33 读取侧 | `NativeModifierPatches` | `repos/33-zhulu-rebuild/Scripts/Adapters/NativeModifierPatches.cs:37-166` | 不改原版值 |
| 47 | 33 存档钩子 | `ZhuluSavePatch` | `repos/33-zhulu-rebuild/Scripts/Adapters/ZhuluSavePatch.cs:32-93,102-121,126-143,146-158,163-178` | 挂存档路径 |
| 48 | 33 快照 | `ZhuluSaveCore`/`ZhuluSnapshotV5` | `repos/33-zhulu-rebuild/Scripts/Persistence/ZhuluSaveCore.cs:55-86,89-120,163-242,407-444`；`ZhuluSnapshotV5.cs:11-40` | 原子写/备份/v5 |
| 49 | 33 数据袋 | `KingdomDataExt` | `repos/33-zhulu-rebuild/Scripts/Persistence/KingdomDataExt.cs:10-57` | `zlr_` 前缀 |
| 50 | 33 确定性 | `DeterministicRandom` | `repos/33-zhulu-rebuild/Scripts/Core/DeterministicRandom.cs:16-56` | FNV-1a+年+盐 |
| 51 | 33 只读适配 | `WorldBoxReadOnlyAdapter` | `repos/33-zhulu-rebuild/Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:107-144,156-237` | 不写原版 |
| 52 | 33 反射 | `ActorAccess` | `repos/33-zhulu-rebuild/Scripts/Naming/ActorAccess.cs:28-53,61-118` | 缓存 `Actor.data` |
| 53 | 33 网关 | `WarGateway` | `repos/33-zhulu-rebuild/Scripts/Domain/WarGateway.cs:13-45,78-150` | 战争写封装 |
| 54 | 34 主入口 | `ModMain`/`NetPump` | `repos/34-worldbox-multiplayer/src/Client/ModMain.cs:17-63`；`NetPump.cs:24-52` | 生命周期/网络泵 |
| 55 | 34 钩子 | `GameHooks.Apply` | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:24-391` | ~51 处 Patch |
| 56 | 34 结构对象 | PatchMember 循环 | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:395-439` | 12 类注册 |
| 57 | 34 被动模拟 | `PassiveSim_Prefix` | `repos/34-worldbox-multiplayer/src/Client/Mirror/GameHooks.cs:786-861` | updateSimulation 子序 |
| 58 | 34 中心 | `MirrorManager` | `repos/34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:578-632,912-1052,2121-2246` | 事件/分派/节拍 |
| 59 | 34 快照 | `SnapshotMark`/缓冲 | `repos/34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:272-289,367-445` | epoch/重放 |
| 60 | 34 actor 轮转 | `_actorFullPeriod` | `repos/34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:2540-2585` | max(30,N/10) |
| 61 | 34 自愈 | 晋升清理 | `repos/34-worldbox-multiplayer/src/Client/Mirror/MirrorManager.cs:1976-1985,1994-2017,2700-2751` | 7 步清理 |
| 62 | 34 协议 | `NetProtocol`/`Packets`/`Enums` | `repos/34-worldbox-multiplayer/src/Shared/Protocol/NetProtocol.cs:20-36`；`Packets.cs:267-279`；`Enums.cs:31-183,188-207` | Kind 0–37/ObjReg |
| 63 | 34 服务端 | `GameServer`/`RoomManager` | `repos/34-worldbox-multiplayer/src/Server/Net/GameServer.cs:327-349`；`repos/34-worldbox-multiplayer/src/Server/Rooms/RoomManager.cs:147-181` | 纯中继 |
| 64 | 34 API | `WbmpApi` | `repos/34-worldbox-multiplayer/src/Client/Api/WbmpApi.cs:23-122` | IsAuthority/ApplyingRemote |
| 65 | 34 文档 | ARCHITECTURE/EVENTS | `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md:86-131`；`repos/34-worldbox-multiplayer/docs/EVENTS.md:16-26,28-85` | 生命周期/事件（注意漂移） |
| 66 | 34 扩展示例 | Extending-the-Mod | `repos/34-worldbox-multiplayer/docs/wiki/Extending-the-Mod.md:23-33,34-79,80-92` | 扩展点自述 |
| 67 | 34 世界同步 | `WorldSync` | `repos/34-worldbox-multiplayer/src/Client/Mirror/WorldSync.cs:13-40` | 世界身份/法则 |
| 68 | 34 调试 | `DevRestServer` | `repos/34-worldbox-multiplayer/src/Client/Dev/DevRestServer.cs:20-58` | 8750+ |

---

## 9. 未验证项、证据冲突与版本漂移

> 本节按「冲突 / 未验证 / 漂移」三类列出，供主报告引用时标注不确定性。

### 9.1 证据冲突（两处证据互斥，需以源码为准或标注）

| # | 冲突点 | 一方 | 另一方 | 处理 |
|---|---|---|---|---|
| 1 | 33 快照分区数量 | `ZhuluCompatibilityReport` 自检期望 **23** 个快照分区（`ZhuluCompatibilityReport.cs:29-129`） | 33 的 summary/报告称注册 **25** | 以 `ZhuluCompatibilityReport` 常量 23 为准并标注「可能漏注册 2 个，待验」 |
| 2 | NML 是否有 Listener/Handler | wiki（`Mod进阶教程2`）与 34 `repos/34-worldbox-multiplayer/docs/EVENTS.md:16-26` 列出 `NeoModLoader.General.Event.Listeners.*` | 当前 NML 快照 `b7f41407` 无 `repos/31-neomodloader/general/event/` 目录 | 判为版本漂移；新代码不要依赖 Listener |
| 3 | 34 文档 vs 代码 | `repos/34-worldbox-multiplayer/docs/ARCHITECTURE.md`/`EVENTS.md` 提到 net8 / Mongo / 事件清单 | 源码为 net48 客户端 + 独立服务端、SQLite 方向 | 以代码为准；文档漂移记入避坑 |
| 4 | `Village` 类型 | 注释/文案里写 Village | 无独立类，即 `City` | 已并入 §1.4.3 |
| 5 | `x40` 速度倍数 | 名字是 x40 | `WorldTimeScaleAsset.multiplier` 实测 20 | 以实测表为准 |
| 6 | 33 注释引用的 `docs/*.md` | 源码注释多处指向 docs 文档 | 仓库内不存在这些 docs | 标注为缺失；不据此下结论 |

### 9.2 未验证项

- 32 的 v0.5.0 / v0.6.0 功能仅静态证据（未实际运行）；`repos/32-worldbox-mcp/docs/compatibility.md` 的 🔵/✅ 为作者自评。
- `Brush.get(int, string)` 返回类型（`Brush` / `BrushData`）未定 → **[推断]**。
- `GodPower.click_special_action` 的签名与触发语义 → 仅知「不可由 MCP 驱动」→ **[未知]**。
- 世界生成算法本体与种子语义 → **[未知]**。
- `Game` 类（若存在）→ 四仓库无证据 → **[未知]**。
- 34 的 `MirrorKind` 0–37 逐项语义仅 Enums 有枚举名，未逐一与 32/33 交叉验证。
- 33/34 在「同一年同一王国」上的执行顺序：33 用队列幂等，34 用事件/轮询；两者若同时装在一个客户端是否冲突 → 未验证（二者都改 `Kingdom.updateAge`，属潜在补丁竞争，[推断]）。

### 9.3 版本漂移

- 32 的笔记基线是 0.51.2 build 549；任何游戏小版本更新都可能改签名，**必须回归 32 的 11 条 gotcha**（`repos/32-worldbox-mcp/docs/game-api-notes.md:276-347`）。
- NML 当前快照（`b7f41407`）与 wiki 不同步（见 9.1 #2）。
- 依赖版本漂移：HarmonyX → MonoMod.Backports、Newtonsoft 13.0.4；升级会导致旧 Mod DLL 不加载（31/34 报告自述）。
- 报告与源码可能再次不同步：凡本手册与四份主报告冲突处，以本手册列出的 `路径:行号` 回查源码为准。

---

*文档结束。本文为跨仓库二次深挖专项，不替代 `reports/31..34` 主报告；建议主进程将其登记为 32 的独立深挖附件（`reports/32-worldbox-mcp/EXTRA_INDEX.md` 由主进程维护）。*



