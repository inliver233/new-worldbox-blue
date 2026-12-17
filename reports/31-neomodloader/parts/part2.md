## 4. 实体、AI 与任务系统

**不适用：NML 不包含实体表示、需求/行为树、任务队列、寻路或群体行为。**

NML 对宿主实体与模拟对象的接触面停留在**原型资产表与序列化数据**，可视为其"对 WorldBox 内部类的封装"主体：

- **资产链接器分派机制**：`AssetLinker.LinkAsset` 用反射按资产运行时类型名查找静态方法 `Link{TypeName}`，找不到再查用户注册的 `CustomLinkers`（`utils/AssetLinker.cs:91-105`）。已有链接器覆盖：`GenerateZombie`、`LinkWithAchievment`、`LinkActorAsset`、`LinkArchitectureAsset`（含为文明自动生成 `order_*` 建筑资产与 `BuildingFundament`）、`LinkPhenotype`、`LinkEquipmentAsset`、`LinkItemModAsset`、`LinkAugmentationAsset`、`LinkSubspeciesTrait`、`LinkBaseTrait<A>`、`LinkActorTrait`、`LinkClanTrait`、`LinkCultureTrait`、`LinkKingdomAsset`、`LinkBuildingAsset`、`LinkBiomeAsset`、`LinkSpellAsset`、`LinkStatusAsset`、`LinkHotkeyAsset`、`LinkWorldBehaviourAsset`（`AssetLinker.cs:133-714`）。链接器把反序列化资产里的"ID 引用"解析为运行期对象、补派生字段/布尔快捷标记、把资产加入各 `AssetManager.*` 库。
- **典型链接器内部流程（`LinkArchitectureAsset`，`utils/AssetLinker.cs:245-341`）**：若 `spread_biome_id` 非空则置 `spread_biome=true`；非模板资产先 `architecture_library.loadAutoBuildingsForAsset(Asset)`、把 `shared_building_orders` 转为 building order key；若 `generate_buildings`，遍历 `styled_building_orders`，从 `generation_target` 的 `BuildingAsset` 模板克隆出 `civ_building` 组的 `BuildingAsset`，设置 `mini_civ_auto_load`、`civ_kingdom`、`main_path`、`can_be_upgraded`、`has_sprite_construction`、`spread_biome`、`material`（`jelly` 则绑图集 `buildings_wobbly`）、`shadow/burnable/affected_by_acid`，再按 `order_library/order_temple/order_hall_0/order_tent/order_house_0/order_watch_tower/order_docks_0/order_docks_1` 等硬编码名设置 `BuildingFundament` 尺寸与升级链（`:288-338`）。这既是"用数据新增文明建筑"的捷径，也说明链接器内部硬编码了大量宿主建筑 ID 约定，属于版本脆弱面。
- **实体属性扩展（`LinkActorAsset`，`utils/AssetLinker.cs:181-244`）**：`loadTexturesAndSprites` → `GenerateZombie`（若 `zombie_auto_asset && can_turn_into_zombie`，克隆僵尸变体、复制 `ActorTextureSubAsset` 的阴影/蛋/幼体路径、必要时开 `dynamic_sprite_zombie`）→ 阴影/动画/`generateFmodPaths`、`base_asset_id` 继承 `units`、`is_humanoid && !unit_zombie` 计数、`avatar_prefab`/`override_sprite`/`override_avatar_frames` 布尔标记、`architecture_id` 解析、`spell_ids` 合并为 `SpellHolder`、`color_hex` 转 `Color32`（`#if !IL2CPP` 下）等。这些字段大多来自宿主 `ActorAsset`，NML 只做"把字符串 ID 变成对象引用"的链接工作。
- **库的动态监听**：`AssetExtension.ForEach<TAsset, TLibrary>` 先遍历当前 `pLibrary.list`，再用 Harmony 给 `AssetLibrary<TAsset>.add` 挂 Postfix，使之后新增资产也触发回调（`general/game/extensions/AssetExtension.cs:18-64`）。Harmony ID 为 `"NeoModLoader.ForEach"`，对每个 `(TAsset, TLibrary)` 泛型组合各打一次（`:49-53`），并用 `LibraryState.done` 防止重复回调（`:56-64`）。
- **实体/系统级自定义数据**：`DataExtension` 扩展宿主 `BaseSystemData`，以 `custom_data_string` 的 key/value 存 JSON，外层为 `SerializedCustomData{ModId, DataVersion, Data}`，要求实现 `ICustomData`（`general/game/extensions/DataExtension.cs:8-103`）；`BasicCustomData<T>` 明确标注无版本支持、不推荐复杂场景（`105-150`）。这把 mod 数据持久化嵌入宿主存档机制，而不改存档格式。
- **资产自动入册**：`ModAssetFeature<TAsset>` 在 `Init` 后从 `AssetManager._instance._list` 中按 `AssetLibrary<TAsset>` 类型查找库并 `add`（`api/features/ModAssetFeature.cs:18-27`）；`ModFeature` 以依赖类型约束 `ModGodPowerButtonFeature<TGodPowerFeature, TPowersTabFeature>`、`ModWindowButtonFeature` 等组合（`api/features/ModGodPowerButtonFeature.cs:10-29`、`api/features/ModWindowButtonFeature.cs:11-39`）。
- **运行期实体/AI 边界**：NML 源码本身几乎不读写 `Actor`/`WorldTile` 等运行期实体（对全仓做标识符统计：`Actor`/`Kingdom` 作为独立类型名 0 次，`World.world` 1 次、`MapBox` 1 次；宿主访问集中在 `AssetManager`、`LocalizedTextManager`、`PowerButton`、`PowersTab`、`ScrollWindow` 等资产与 UI 类型）。实体/AI 逻辑的扩展由 mod 通过编译期引用 `Assembly-CSharp-Publicized.dll` 直接完成，而非 NML 封装；需要每帧干预的 mod 自行用 Harmony 补丁或继承宿主组件。

**取舍对照（该做什么 / 不要照抄）**：该做的是"反序列化 → 入册 → 链接"三段式（`utils/AssetLinker.cs:53-74`），把 ID 解析与派生逻辑集中在链接阶段，加载文件阶段只做纯数据；不要照抄的是在链接器里硬编码宿主建筑 ID（`order_library` 等，`AssetLinker.cs:288-338`）与依赖私有字段名的 `Link{TypeName}` 约定——一旦宿主改动 ID/类型名，既不会编译报错也不会被清单检查发现，只会在加载日志里留下一行警告（`AssetLinker.cs:99`）。自研引擎应把链接器注册做成显式表和可校验的数据 schema。代价分析：集中式链接器减少了 mod 作者样板代码，但把宿主内部约定固化为加载器代码，每次宿主更新都需要人工核对全部链接器。

## 5. 宏观系统

**不适用：NML 不实现国家/文明/文化/宗教/经济/人口/战斗等宏观规则。**

可观察到的宿主宏观系统接口仅限资产与名称引用：

- **`LinkKingdomAsset`（`utils/AssetLinker.cs:593-616`）**：为新 `KingdomAsset` 添加 `everyone` 标签；若 `friendship_for_everyone && !brain`，向 `AssetManager.kingdoms.list` 中所有资产 `addFriendlyTag(Asset.id)`；`default_kingdom_color` 为占位 `"ASSET_ID"` 时改为 `"kingdom_library_color_" + id`，为空时回退 `Library._shared_default_color`。这是一种"数据联动式宏观规则"——新王国原型会被纳入宿主的友好标签体系与颜色库。
- **特质与种族宏观联动**：`LinkSubspeciesTrait`（`:437-497`）与 `LinkBaseTrait<A>`（`:508-549`）把特质加入随机池（`_pot_allowed_to_be_given_randomly`、`_pot_mutation_traits_add/remove` 按 `rarity.GetRate()` 加权）、设置 `opposite_traits`/`traits_to_remove` 引用数组、决定 `default_for_actor_assets`（遍历 `AssetManager.actor_library.list` 用 `Library.getDefaultTraitsForMeta`）；`LinkCultureTrait`/`LinkClanTrait`/`LinkActorTrait` 分别写入对应 `AssetManager.culture_traits/clan_traits/traits` 库的专属池（`:550-592`）。
- **宿主宏观数据结构名**（从链接器与工具类可窥见）：`AssetManager.actor_library`、`architecture_library`、`buildings`、`subspecies_traits`、`traits`、`clan_traits`、`culture_traits`、`kingdoms`、`biome_library`、`decisions_library`、`hotkey_library`、`items_modifiers`、`achievements`、`options_library`、`power_tab_library`、`window_library`、`phenotype_library`、`resources`（`utils/AssetLinker.cs`、`general/PowerButtonCreator.cs:187-236`、`general/WindowCreator.cs:53-56`、`general/ui/tab/TabManager.cs:219-226`）。这些是"商业游戏内部数据表通过 publicized 程序集对 mod 开放"的直接证据。
- **世界级行为入口**：`LinkWorldBehaviourAsset` 为新 `WorldBehaviourAsset` 创建 `WorldBehaviour(worldBehaviourAsset)` 实例并赋给 `worldBehaviourAsset.manager`（`utils/AssetLinker.cs:710-714`），推测为宿主世界级剧本/行为对象的注册方式 [推断]；NML 自身不调用它，仅提供链接。
- **NML 自身唯一针对宏观/世界流程的补丁**：`MapBox.clearWorld` 的 Prefix，在清空世界时停止并清空自定义音效通道（`utils/SoundUtils.cs:266-275`，`ClearAllCustomSounds`）。这暴露了 NML 对世界生命周期的介入方式——通过宿主"清空世界"方法定位"世界重置"时机，而不是订阅事件。

**取舍对照**：该做的是让 mod 只通过声明式资产（`.trait`/`.asset` JSON）进入宏观体系（`utils/AssetLinker.cs:437-616`、`utils/SerializableAsset.cs:8-102`）；不要照抄的是用"清空世界"这类宿主方法补丁来推断生命周期事件（`utils/SoundUtils.cs:267`）——自研引擎应显式发出 `WorldCreated/WorldCleared/SimulationTick` 事件，省去脆弱的方法匹配。代价：NML 的做法零改动宿主即可工作，但语义是"猜"的，宿主新增清空世界的其他入口时就会漏清理。

## 6. 关键数据模型与数据结构

### 6.1 `ModDeclare`（mod 清单模型，`api/ModDeclare.cs:49-414`）

| JSON 键 / 属性 | 类型 | 语义与来源 |
|---|---|---|
| `name` / `Name` | string | 显示名；支持 `{Name}_{language}` 本地化键（`:300-306`） |
| `GUID` / `UID` | string | 唯一 ID，默认 `${Author}.${Name}`，经 `ParseDepenNameToPreprocessSymbol` 归一化（`:84`、`113-114`） |
| `author`、`version`、`description`、`RepoUrl`、`iconPath` | string | 元数据；`GetDisplayVersion` 统一补 `v` 前缀（`:315-320`） |
| `Dependencies` / `OptionalDependencies` / `IncompatibleWith` | string[] | 依赖 UID 列表，构造时统一归一化为预处理符号（`:116-121`）；`IncompatibleWith` 注释称 "Not implemented yet"（`:225`）但实际已被 `ModDepenSolveService.cs:202` 检查 |
| `ModType` | `ModTypeEnum` | `NEOMOD`/`COMPILED_NEOMOD`/`BEPINEX`/`RESOURCE_PACK`（`:15-36`），默认 `NEOMOD`（`:250-251`） |
| `UsePublicizedAssembly` | bool | 默认 `true`，编译时是否附加公共化宿主程序集引用（`:256-257`、`ModCompileLoadService.cs:962-965`） |
| `targetGameBuild` | int | 注释 "Not implemented yet"（`:235-239`），仅透传给 NCMS `NCMod.targetGameBuild`（`NCMSCompatibleLayer.cs:115`），未做校验 |
| `ai_attribution`、`ai_badge_*`、`ai_check_*` | string/bool | AI 生成内容披露元数据（`:330-359`），用于 Workshop 上传标签、描述与缩略图徽章 |
| `steam_id`、`tags` | ulong / List<string> | Workshop 关联与分类标签（`:372-399`） |
| 非 JSON 字段 | — | `FolderPath`、`IsNCMSMod`、`IsWorkshopLoaded`、`FailReason(StringBuilder)`、`ModState` 由运行期维护 |

`ModDeclare(string pFilePath)`（`:102-138`）用 `Newtonsoft.Json` 反序列化后 `UpdateFrom`，并通过路径分段识别 Workshop 目录结构 `workshop/content/1206560/{itemId}`，自动设置 `IsWorkshopLoaded` 与 `SteamId`。`Save()` 会把对象写回 `mod.json`（`:401-413`，用于上传时刷新标签与 SteamId 等，见 `ModWorkshopService.cs:59`、`ui/ModUploadWindow.cs:134-145`）。

### 6.2 `ModDependencyNode` / `ModDependencyGraph` / `ModEnablePlan`

| 结构 | 字段 | 类型 | 说明 |
|---|---|---|---|
| `ModDependencyNode`（`utils/ModDependencyUtils.cs:9-104`） | `mod_decl` | `ModDeclare` | 关联声明（`UpdateDeclaration` 可替换） |
| | `depend_on` / `necessary_depend_on` / `depend_by` | `HashSet<ModDependencyNode>` | 硬+可选依赖 / 硬依赖 / 反向边；HashSet 去重，`RebuildEdges` 每次全量重建（`:166-201`） |
| | `DesiredEnabled` / `Loaded` | bool | 跨会话启用意图 / 本会话是否已加载 |
| `ModDependencyGraph`（`:109-202`） | `nodes` / `node_map` | `HashSet<ModDependencyNode>` / `Dictionary<string, ModDependencyNode>` | 全量遍历 / O(1) 查找 |
| `ModEnablePlan`（`services/ModEnablePlan.cs:5-20`） | `RequestedRoots`、`AutoEnabledNodes`、`PlannedEnabledNodes` | `HashSet<string>` | 请求根 / 自动拉起的未启用依赖 / 全部计划启用 UID |
| | `LoadOrder` | `List<ModDependencyNode>` | 拓扑展平顺序 |
| | `DesiredEnabledSnapshot` | `Dictionary<string,bool>` | 回滚快照 |
- `ParseDepenNameToPreprocessSymbol`：非字母数字且 `(int)ch <= 256` 的字符替换为 `_`，其余 `ToUpper`（`:206-215`）。同一函数既生成 UID 也生成 C# 预处理符号，所以 `OptionalDependencies` 的名称可直接在 mod 源码中作为 `#if <UID>` 条件编译符号（`ModCompileLoadService.cs:988`）。
- 拓扑分层 `PartitionModsCompileStagesFromDependencyTopology`（`:247-304`）：Kahn 算法逐层剥离入度为 0 的节点；同层按 UID 排序保证确定性（`:254`、`:267`、`:273`）；若仍有剩余（环）则把它们作为一个额外阶段返回（`:298-301`），而启用计划阶段的 DFS 会先检测并拒绝环（`ModDepenSolveService.cs:185-197`）。

### 6.3 `ModCompilationCache` 与配置模型

`ModCompilationCache`（`api/ModCompilationCache.cs:3-37`）持久化到 `NML/mod_compile_records.json`，字段：`dependencies`、`optional_dependencies`、`disabled`、`mod_id`、`compile_environment`、`timestamp`（源文件最新修改时间）、`compile_timestamp`（最近成功编译时间，UTC Ticks）。`ModInfoUtils.doesModNeedRecompile`（`utils/ModInfoUtils.cs:715-747`）在以下任一情况返回真：无缓存、编译产物不存在、`compile_environment` 变化（平台 + 游戏版本符号签名）、硬/可选依赖集合变化、源码更新时间变新、任一依赖的 `compile_timestamp` 晚于自身编译时间。旧版 `disabled_mods.txt` 在初始化时迁移进缓存的 `disabled` 字段并删除旧文件（`ModInfoUtils.cs:54-69`）。

`ModConfigItem` 字段：`Type`（`SWITCH`/`SLIDER`/`TEXT`/`SELECT`/`INT_SLIDER`，`api/ModConfig.cs:12-44`）、`Id`、`IconPath`、`BoolVal`/`TextVal`/`FloatVal`/`IntVal` 及各自 Min/Max、`CallBack`（"Type:Method" 字符串，用 `AccessTools.Method` 解析并反射调用静态回调，`:121-124`、`:166-178`）。`SetValue` 调用回调失败会回滚旧值并记日志（`:157-313`）。`ModConfig` 为 `Dictionary<string, Dictionary<string, ModConfigItem>>` 分组结构（`:345-348`）。`MergeWith(default)` 把"默认配置只当 schema、持久配置只当 state"重新组合：`ExtractSchema`/`ExtractState`/`ComposeConfig`/`ComposeItem`/`ResolveState`/`TryConvertStateValue`（`:423-550`），从而**删除默认中已不存在的项、保留仍存在项的用户值，并支持类型变化时的宽松转换**；越界值由 `FloatSliderSchemaEntry.NormalizeState`/`IntSliderSchemaEntry.NormalizeState`/`SelectSchemaEntry.NormalizeState` 夹取（`api/ModConfig.SchemaEntries.cs:40-129`）。兼容旧格式（整个 `List<ModConfigItem>` 含 schema 与值，`:377-411`）。`Save` 用临时文件 + `File.Replace`/`File.Move` 原子替换（`:759-786`）。

### 6.4 资源、下载与设置模型

- `ResourceTree`：`Dictionary<string, Object> direct_objects`（小写路径直查缓存）+ 根节点 `ResourceTreeNode{children, objects, parent}`（`utils/ResourcesPatch.cs:247-426`）。路径按 `/` 分段、支持 `..` 与 `.`；`GetAllObjects` 用 BFS 收集子树并按 `Type.IsInstanceOfType` 过滤（`:399-425`）。
- `WrappedAssetBundle`：`assetBundle`、`direct_visit`（路径前缀→`AssetNode` 缓存）、`root`（由 `GetAllAssetNames()` 建树）；`AssetNode{children, resources_full_names}`（`utils/AssetBundleUtils.cs:10-48`、`:112-194`、`:196-200`）。
- `DownloadEntry`：`Listing`、`State`（`Queued/Downloading/Installing/Completed/Failed/Cancelled`）、`Progress`、`Error`、`SubscribedByQueue`、`CancelRequested`（`services/WorkshopDownloadQueue.cs:18-59`）；`ModListing` 字段 `Id/Title/AuthorId/Tags/PreviewUrl/Subscriptions/VotesUp/VotesDown/Score/Created/Updated`（`services/ModListing.cs:22-71`）；`WorkshopItemState` 字段 `Subscribed/Installed/NeedsUpdate/Downloading/DownloadPending/Progress/Directory`（`:85-105`）。
- `ModHubSettings`：落盘 `NML/mod_hub_settings.json`，含已装列表与浏览列表的过滤/排序/搜索模式、`BrowserCategories`、`SecurityNoticeAccepted`、`PendingDownloads`（`services/ModHubSettings.cs:14-116`）；搜索文本刻意为会话级不落盘（`:11-12`）。
- `AssetLinker`：`List<Asset> Assets`、`Dictionary<Type, Linker> CustomLinkers`、`List<string> AssetFilePaths`（`utils/AssetLinker.cs:14-16`）。
- 容器选型：[归纳] 多线程会写的缓存全部使用 `ConcurrentDictionary`（`ModInfoUtils` 的 `mod_compilation_caches`、`mod_last_update_timestamps`；`NativeLibraryManager.Libraries`；`GitIgnoreUtils.rule_set_cache`；`CompileSessionContext.ModReferences`），遍历/去重集合多为 `HashSet`，队列用 `Queue`/`ConcurrentQueue`，并配 `PriorityQueue<T>`（二叉堆，初始容量 8、倍增扩容，`utils/PriorityQueue.cs:9-142`）与 `HashList<T>`（`List + HashSet`，O(1) Contains 且保序，`utils/Collections/HashList.cs:7-192`）小工具。

### 6.5 精炼代码：依赖符号、启用 DFS 与重编判定

```csharp
// utils/ModDependencyUtils.cs:206-215
public static string ParseDepenNameToPreprocessSymbol(string pDepenName)
{
    StringBuilder sb = new StringBuilder();
    foreach (var ch in pDepenName)
        sb.Append((!char.IsLetterOrDigit(ch) && (int)ch <= 256) ? '_' : char.ToUpper(ch));
    return sb.ToString();
}
```

```csharp
// services/ModDepenSolveService.cs:185-258（节选语义）
visitNode(node):
  if visit_state[uid]==2: return true
  if visit_state[uid]==1: fail("circular dependencies"); return false
  visit_state[uid]=1
  if any IncompatibleWith 已 Loaded/DesiredEnabled/Planned/Requested/正在访问: fail; return false
  foreach dep in Dependencies:
      dep_node = graph 查找，否则 TryFindMod(磁盘扫描) 注册；找不到 → missing
      if !visitNode(dep_node): return false
  if missing: fail; return false
  visit_state[uid]=2; planned.Add(uid)
  if 非根 且 快照中此前未启用: auto_enabled.Add(uid)
```

```csharp
// utils/ModInfoUtils.cs:715-747（判定摘要）
bool need = !cacheExists || !dllExists || compile_ts <= 0
         || cache.compile_environment != GetCompileEnvironmentSignature()
         || !set(deps).SetEquals(cache.dependencies)
         || !set(optDeps).SetEquals(cache.optional_dependencies)
         || cache.timestamp < NewestSourceWriteTime(folder)
         || any(dep: cache.compile_timestamp < compile_ts(dep));
```

## 7. 架构范式与解耦机制

### 7.1 范式组合与五层扩展面

[归纳] 这是"**面向对象 + 插件宿主 + 运行时编译管线 + 依赖图规划 + 声明式特征 + 资源覆盖 + 运行时方法补丁**"的混合体，而非 ECS/Actor 模拟架构。可拆成 5 层扩展面：

1. **数据/资源层**：`ResourcesPatch`（`Resources.Load/LoadAll` 补丁）+ `SpriteLoadUtils`/`AssetBundleUtils`/`CustomAudioManager`。
2. **资产注册与链接层**：`AssetLinker` + `AssetExtension.ForEach` + `ModAssetFeature<TAsset>`。
3. **API/UI 层**：`BasicMod<T>`、`IModFeature*`、`WindowCreator`/`AbstractWindow<T>`、`PowerButtonCreator`、`TabManager`、`LM`。
4. **方法补丁层**：Harmony（NML 自身 64 处 Harmony 相关标记分布在 7 个文件）与 MonoMod `Detour`（热重载替换方法）。
5. **兼容/适配层**：`ncms_compatible_layer` 提供旧 NCMS 命名空间与类型，并在编译期注入全局 `Mod` 类源码（`NCMSCompatibleLayer.cs:17-85`）。

### 7.2 宿主补丁点完整清单

| 文件 | 被补丁的宿主/Unity 成员 | 类型 | 目的 |
|---|---|---|---|
| `general/LM.cs:337-354` | `LocalizedTextManager.loadLocalizedText(string)`、`setLanguage(string)` | Postfix | 语言切换/加载后重新叠加 mod 翻译 |
| `general/ui/tab/TabManager.cs:69-94` | `PowerTabController.getNext(string)`、`getPrev(string)` | Prefix（返回 false 跳过原方法） | 用自有 `tab_entries` 顺序计算相邻 Tab，兼容动态新增 Tab |
| `services/PCInputSystem.cs:13-183` | `Input.GetKey/GetKeyDown/GetKeyUp`（`KeyCode` 与 `string` 重载）、`MoveCamera.updateMobileCamera` | Prefix | 移动端用虚拟按键模拟 PC 键鼠输入；移动模式时阻止相机触摸移动（注释说明 `get_touchCount` 等因 ICALL 不可用，已注释，`:96-140`） |
| `utils/ResourcesPatch.cs:157-245` | `Resources.LoadAll(string, Type)`、`Resources.Load(string, Type)` | Prefix + Postfix | 归一化路径、叠加/替换 mod 资源 |
| `utils/SoundUtils.cs:106-153` | `RuntimeManager.Update`（Postfix）、`MusicBox.playSound(string,float,float,bool,bool)`、`MusicBox.playDrawingSound` | Postfix/Prefix（Priority.Last） | 音量同步、通道维护；自定义 wav 接管播放 |
| `utils/SoundUtils.cs:266-275` | `MapBox.clearWorld` | Prefix | 清空世界时停止自定义音效 |
| `general/game/extensions/AssetExtension.cs:49-53` | `AssetLibrary<TAsset>.add`（通过 `new Harmony(...).Patch` 动态创建） | Postfix | 新资产加入库时触发 `ForEach` 回调 |
| `WorldBoxMod.cs:57-66` | `Assembly.LoadFrom(string)` | ReversePatch | UnityExplorer 兼容（见 1.4） |

所有静态补丁统一使用 Harmony ID `"wbom.nml"`（`constants/Others.cs:9`）；`AssetExtension` 使用 `"NeoModLoader.ForEach"`（`AssetExtension.cs:49`）。除上表外，`utils/HarmonyUtils.cs` 提供 Transpiler 指令查找工具（`FindCodeSnippet` 等，`:19-103`）与 `HasPatches(Type)` 检测（`:88-103`），`services/DebugService.cs` 的 `HarmonyPatcher` 可按类型逐个/随机打补丁以隔离问题补丁（`:127-231`）。

### 7.3 关键解耦手法

- **清单与实现分离**：`ModDeclare` 只描述"是什么"，`IMod`/`BasicMod<T>`/`VirtualMod`/`BepinexMod`/`AttachedModComponent` 各自描述"怎么加载"。BepInEx 插件并不由 NML 实例化，而是以 `VirtualMod`/`BepinexMod` 包装成只读条目（`api/BepinexMod.cs:7-27`、`ModCompileLoadService.cs:584-618`）。
- **三类 mod 发现路径**：NEOMOD（源码在 `Mods`/`NativeMods`/Workshop 目录，`mod.json` 驱动）、COMPILED_NEOMOD（目录里已有 `.dll` 时自动跳过编译，`ModCompileLoadService.cs:796-807`）、BEPINEX（扫描 `AppDomain` 中位置在 `BepInEx/plugins/<子目录>/` 且引用 `Assembly-CSharp` 的程序集，检查 `[AssemblyTitle]` 用 `AssemblyCompany`、`AssemblyVersion`、`AssemblyDescription` 构造声明，`ModInfoUtils.cs:482-579`）、RESOURCE_PACK（类型保留但 `LoadMod` 会抛异常，`:223-226`）。
- **publicized 程序集作为"隐式 ABI"**：`UsePublicizedAssembly=true` 时编译引用 `NML/Assembly-CSharp-Publicized.dll`（游戏私有成员公共化版本，4.5 MB，内嵌于 NML，`NeoModLoader.csproj:195-203`、`ModCompileLoadService.cs:713-714`、`962-965`）。mod 与 NML 自身因此可以写 `tab._power_buttons`、`window.titleText`、`ScrollWindow._all_windows`、`LocalizedTextManager.instance._localized_text`、`Config.game_loaded` 等直接强类型访问（`general/ui/tab/TabManager.cs:244-256`、`general/WindowCreator.cs:27-56`、`general/LM.cs:70`、`WorldBoxMod.cs:89`）。**运行时可见性如何放行在本仓库内无处理代码**（仅解包该 DLL）：[推断] 依赖 WorldBox 的 Mono 原生 mod 加载机制/运行时不对 mod 程序集做强名称可见性检查，或宿主原生加载器以该公共化程序集替代原程序集。
- **可选依赖 = 预处理符号 + 可降级编译**：存在且可用的可选依赖既作为编译引用，又把其 UID 变体加为预处理符号（`ModCompileLoadService.cs:978-989`）；若带可选依赖编译失败，则去掉它们再编译一次（`:809-844`）。这使 mod 能"有则集成、无则降级"。
- **特征依赖图替代硬编码顺序**：见 2 节 `ModFeatureManager`；特征可跨类型通过 `GetFeature<T>()` 取用，但必须先声明在 `RequiredModFeatures`（`ModFeatureManager.cs:45-50`、`ModFeatureRequirementList.cs`）。
- **命名空间与目录隔离**：所有 NML 类型位于 `NeoModLoader.*`；NCMS 兼容类型用 `NCMS`、`NCMS.Utils`、`ReflectionUtility`、`BepInEx`、`ModDeclaration` 等原命名空间，并全部标注 `[Obsolete("Compatible Layer will not be maintained and be removed in the future")]`。

### 7.4 状态机与不变量

| 状态机 | 取值 | 迁移触发 |
|---|---|---|
| `ModState`（`api/ModDeclare.cs:38-43`） | `DISABLED / LOADED / FAILED` | 发现时 `DISABLED` 或 `FAILED`（`ModInfoUtils.cs:258-262`）；加载成功 `LOADED`（`ModCompileLoadService.cs:301`）；编译/计划失败 `FAILED`（`:1210` 等）；禁用未加载 mod 置 `DISABLED`（`ModDepenSolveService.cs:126-129`） |
| `InstalledModStatus`（`services/InstalledMod.cs:8-24`） | `Enabled / Disabled / Failed / MissingDependency / UpdateAvailable / RestartRequired` | `ResolveStatus`（`:76-93`）：需要重启优先；`LOADED` 且被禁用 → `RestartRequired`；`LOADED` 且有更新 → `UpdateAvailable`；未加载且禁用 → `Disabled`/`UpdateAvailable`；已保存启用但本会话 `DISABLED` → `RestartRequired`；否则缺失依赖或 `Failed` |
| `DownloadState`（`services/WorkshopDownloadQueue.cs:18-26`） | `Queued → Downloading → Installing → Completed / Failed / Cancelled` | `Enqueue` → `ProcessAsync`（`:133-144`、`:186-228`）；取消请求在下一次状态检查处理（`:149-156`、`:241-246`） |
| `CatalogStatus`（`services/WorkshopCatalog.cs:5-21`） | `Empty → Loading → Ready / Cancelled / Failed / SteamUnavailable / Offline` | `LoadAsync`（`:81-95`）、`LoadTrendingAsync`（`:101-118`）、`Cancel`（`:123-129`）、`SetUnavailable`（`:71-76`） |

关键不变量：① 计划阶段的图计算不写盘；② 提交之前 `disabled` 标记不变；③ `CompileModNodes` 阶段栅栏保证依赖产物先于被依赖者可用；④ 加载失败节点不进入 `LoadedMods`（`ModCompileLoadService.cs:276` 仅在 `OnLoad` 成功后添加）；⑤ 热重载只改方法入口，不重建 `IMod` 实例。

### 7.5 取舍对照：依赖图 + 特征图 vs 事件总线

NML 用"静态依赖声明 + 拓扑顺序"而不是事件总线/发布订阅来组织 mod 之间的初始化：优点是可预先校验冲突/缺失/环、可回滚、可确定性排序；代价是动态发现关系（mod 在运行期才知道依赖谁）无法表达，且依赖声明必须写进 `mod.json`/特征属性。对自研 WorldBox-like 而言：**初始化阶段用依赖图，运行阶段用事件/钩子**——NML 自己对"世界清空""语言切换"也是用补丁/回调而非事件系统，这提示自研引擎应把"生命周期事件"做成引擎一等公民，替代补丁推断。

## 8. 性能优化、并发与 GPU

- **阶段内并行编译**：`CompileModNodes` 把节点按依赖拓扑分成阶段，每阶段用 `Parallel.ForEach`，并发度 `Math.Min(stage.Count, Math.Max(1, Environment.ProcessorCount - 1))`（`services/ModCompileLoadService.cs:634-645`）；阶段间是硬栅栏，前一阶段产物 `MetadataReference` 汇入 `context.ModReferences` 供下一阶段使用（`:636-637`、`:647-667`）。选择 `ProcessorCount - 1` 显然是为了给主线程留一个核。
- **共享编译会话**：`CompileSessionContext` 缓存默认引用（`ManagedPath/*.dll` + `NMLAssemblies/*.dll` + `NeoModLoader.dll`，`:695-711`）、公共化引用、`ModReferences`（ConcurrentDictionary）与 `LoadedAdditionalReferences`（避免重复 `Assembly.LoadFrom` 同一文件名，`:1109-1140`）。
- **增量重编译判定**：见 6.3；`getModNewestUpdateTimestamp` 扫描时排除 `.` 开头文件/目录、`CompileIgnoreSearchDirectories`（`bin/obj/Properties/packages/...`、`GameResources`、`GameResourcesReplace`、`AssetBundles`，`constants/Paths.cs:153-157`）和 mod 自身 `.gitignore` 规则（`utils/ModInfoUtils.cs:771-790`、`utils/GitIgnoreUtils.cs:1-60`），并以 `NMLModPath` 的写入时间作为下限（NML 更新会触发全量重编）。结果按目录缓存到 `ConcurrentDictionary<string,long> mod_last_update_timestamps`；源码注释明确"并行编译下宁愿冷缓存重复扫描也不愿竞态"（`ModInfoUtils.cs:774-776`）。
- **编译环境签名**：`GetCompileEnvironmentSignature()` 串接平台符号（`NML_WINDOWS`/`NML_LINUX`/`NML_UNIX`/`NML_MACOS`/`NML_ANDROID`/`NML_IOS`）与游戏版本符号（`NML_GAME_VERSION_<规范化版本>` 及 `NML_GAME_VERSION_<主>_<次>`，`ModCompileLoadService.cs:847-928`）。平台或游戏版本变化会自动失效缓存。
- **Roslyn 产物写盘**：`Compilation.Emit` 先输出到 `MemoryStream`，成功后再写入 `CompiledMods/{UID}.dll` 与 `.pdb`（PortablePdb），设置 `deterministic: true`、`allowUnsafe: true`（`:1051-1096`）。
- **反射热路径缓存**：`RF` 用三层 `Dictionary<Type, Dictionary<string, Delegate>>` 缓存表达式树编译出的方法委托、字段 getter/setter（`general/RF.cs:29-31`、`utils/ReflectionHelper.cs:28-162`）；`ResourcesFinder` 按类型缓存已实例化对象（`general/ResourcesFinder.cs:11-67`）；`SpriteLoadUtils` 缓存单图；`WorkshopItemStateCache` 5 秒短缓存（`services/WorkshopItemStateCache.cs:8-37`）；`WorkshopAuthorNames` 每批 8 个请求（`services/WorkshopAuthorNames.cs:14`）。
- **缩略图缓存的内存策略**：`WorkshopThumbnails` 并发下载上限 `SemaphoreSlim(4)`、内存上限 512 张、单图 ≤2MB、`HttpClient` 超时 15s、TLS1.2 强制（`utils/WorkshopThumbnails.cs:18-34`、`:107-136`）；内存中保留 `sprites`、`load_order` 队列、`waiting` 回调表、`owners_by_key`/`key_by_owner` 所有权映射；`Trim()` 在超限时按插入顺序淘汰"无 owner"的精灵并 `Destroy` 其 `Texture2D`，有 owner（可见行）的重新入队尾部（`:169-198`）；磁盘缓存键为 FNV-1a 64 位哈希 `hash = 14695981039346656037; hash ^= c; hash *= 1099511628211`（`:204-214`）。
- **并发日志与对象池**：`LogService` 用 `ConcurrentQueue<WrappedMessage>` + 容量 100 的 `ConcurrentBag` 对象池，后台线程调用 `LogInfoConcurrent` 等；主线程每帧最多 32 条（`services/LogService.cs:38-68`、`103-146`）。单元测试环境用 `PullAllConcurrentLogToCurrentThread()` 同步排空（`:73-94`）。
- **对象池 UI**：`AbstractListWindow` 用 `ObjectPoolGenericMono<AbstractListWindowItem<TItem>>` 复用列表行（`api/AbstractListWindow.cs:39-65`）；`ModConfigureWindow` 对配置网格与项建池（`ui/ModConfigureWindow.cs:17-18`、`47-48`）。
- **热重载的 IL 重写**：`ModReloadUtils` 用 Mono.Cecil 读新旧程序集、对方法体做指纹（`GetMethodBodyFingerprint`：局部变量、每条指令 OpCode 与操作数指纹、异常处理器，`utils/ModReloadUtils.cs:804-866`），仅对带 `[Hotfixable]` 且指纹变化的方法及其调用的编译器生成方法重新生成 `DynamicMethod`/包装委托（`:1008-1042`、`1427-1499`），再以 `new Detour(oldMethod, newMethod)` 替换（`:1501-1518`）。为保持静态状态连续，重发射时把旧程序集内的成员引用解析回旧运行期成员（`:897-929`）。
- **GPU**：不涉及 GPU 计算/渲染管线；唯一 GPU 用途是用 `RenderTexture` + `Graphics.Blit` 缩放并合成 Workshop 缩略图上的 AI 徽章（`services/ModWorkshopService.cs:237-371`）。UI 文本有 8000 字符上限注释（Unity `Text` 约 16k 限制，`ui/ModInfoWindow.cs:21-22`）。
- **性能陷阱（证据）**：`AssetLinker.AddToLibrary` 每次都遍历所有库并反射取 `t` 字段类型（`utils/AssetLinker.cs:20-32`），大量资产时是 O(资产×库)；`WrappedPowersTab.UpdateLayout` 对每个按钮做占位重叠测试（`WrappedPowersTab.cs:140-174`）；`ModInfoUtils.findAndPrepareMods` 对每个目录用 `SearchFileRecursive` 递归找 `mod.json`（`ModInfoUtils.cs:450-455`，大目录成本高）；`getModNewestUpdateTimestamp` 在 `.gitignore` 规则未命中/无缓存时遍历 mod 全部源码文件（`:771-790`）。这些在 mod 数量/文件数中等时可接受，规模大时需索引或哈希摘要替代 mtime 扫描。
