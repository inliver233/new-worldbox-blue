# 31-neomodloader 详实附录（APPENDIX）

> 本附录补充主报告的证据密度：A 核心数据结构字段表、B 关键常量参数表、C 核心算法伪代码/公式、D 端到端调用链、E 证据锚点索引、F 术语/枚举速查、G 未验证项与待核验清单。所有 `路径:行号` 均指向 `repos/31-neomodloader/` 下的真实文件（版本 commit `b7f41407`）。

## A. 核心数据结构字段表

### A1. `ModDeclare`（`api/ModDeclare.cs:49-414`，清单模型；`Newtonsoft.Json` 序列化到 `mod.json`）

| 字段 / 属性 | 类型 | JSON 键 | 语义 | 布局 / 容器 / 备注 |
|---|---|---|---|---|
| `Name` | string | `name` | 显示名；`{Name}_{lang}` 可本地化覆盖（`:300-306`） | 不可变 private set |
| `UID` | string | `GUID` | 唯一 ID；默认 `{Author}.{Name}`，经 `ParseDepenNameToPreprocessSymbol` 归一化（`:84`、`113-114`） | 也被用作编译产物文件名与预处理符号 |
| `Author` | string | `author` | 作者；`{Author}_{lang}` 可本地化（`:307-313`） | — |
| `Version` | string | `version` | 版本字符串，仅显示用（`GetDisplayVersion`，`:315-320`），无依赖约束语义 | `ParseVersion` 扩展无调用者（`:421-436`） |
| `Description` | string | `description` | 描述；`{Description}_{lang}` 可本地化（`:322-328`） | — |
| `RepoUrl` | string | `RepoUrl` | 仓库/Workshop 页面 URL；Workshop 发现时自动补 `https://steamcommunity.com/sharedfiles/filedetails/?id={id}`（`:274-277`） | — |
| `Dependencies` | string[] | `Dependencies` | 硬依赖 UID 数组（归一化后） | 空数组兜底（`:79`、`:164`） |
| `OptionalDependencies` | string[] | `OptionalDependencies` | 可选依赖 UID 数组；存在时既是编译引用也是预处理符号 | 同上 |
| `IncompatibleWith` | string[] | `IncompatibleWith` | 互斥 mod UID 数组；注释写 "Not implemented yet"（`:225`）但实际被 `ModDepenSolveService.cs:202-224` 检查 | 同上 |
| `ModType` | `ModTypeEnum` | `ModType` | 加载路径枚举（见 F 节），默认 `NEOMOD`（`:250-251`） | 运行期可被 `SetModType` 改为 `COMPILED_NEOMOD`（`:279-284`、`ModCompileLoadService.cs:801`） |
| `UsePublicizedAssembly` | bool | `UsePublicizedAssembly` | 编译时是否附加 `Assembly-CSharp-Publicized.dll` 引用，默认 true（`:256-257`） | 编译期行为开关 |
| `TargetGameBuild` | int | `targetGameBuild` | 目标游戏构建号；注释 "Not implemented yet"（`:235-239`），仅透传 NCMS（`NCMSCompatibleLayer.cs:115`） | 无校验 |
| `IconPath` | string | `iconPath` | 相对 mod 目录的图标路径；`GetIcon()` 无路径或文件缺失时回退内嵌图标（`:294-299`） | — |
| `AIAttribution` / `AIBadgeCorner` / `AIBadgeStyle` | string | `ai_attribution` / `ai_badge_corner` / `ai_badge_style` | AI 声明：`ai_made`/`ai_assisted`/`not_ai`；徽章位置 `top_left/top_right/bottom_left/bottom_right`；样式 `standard/icon_only/watermark/none`（`:330-338`、`ModWorkshopService.cs:324-333`） | 默认 `"not_ai"`/`"bottom_right"`/`"standard"` |
| `AICheckCode/Art/Translation/Audio` | bool | `ai_check_*` | AI 内容清单（`:339-359`） | — |
| `SteamId` | ulong | `steam_id` | Workshop 文件 ID（`:372-373`），上传窗口可编辑（`ui/ModUploadWindow.cs:134-145`） | — |
| `Tags` | `List<string>` | `tags` | 分类标签（`CoreConstants.ModCategories`） | 延迟初始化 `_tags ??= new()`（`:375-382`） |
| `FolderPath` | string | —（不序列化） | mod 目录绝对路径，由清单文件路径推导（`:123-124`） | 运行期字段 |
| `IsNCMSMod` / `IsWorkshopLoaded` | bool | — | 运行期识别结果（`:262`、`:272`） | 由编译/发现阶段写入 |
| `FailReason` | `StringBuilder` | — | 加载/编译失败原因累积（`:267`），UI 截断显示 600 字符（`ui/prefabs/ModManagerRow.cs:23-24`、`:146-149`） | — |

### A2. `ModDependencyNode` 与 `ModDependencyGraph`（`utils/ModDependencyUtils.cs:9-202`）

| 字段 | 类型 | 语义 | 容器选型 / 备注 |
|---|---|---|---|
| `depend_on` | `HashSet<ModDependencyNode>` | 本节点依赖的 mod（硬 + 可选） | HashSet 去重；用于拓扑分层入度计算（`:256`） |
| `necessary_depend_on` | `HashSet<ModDependencyNode>` | 仅硬依赖 | 与可选依赖分开保存，便于区分缺失硬依赖与软依赖 |
| `depend_by` | `HashSet<ModDependencyNode>` | 依赖本节点的反向边 | `RebuildEdges` 从零重建（`:166-201`） |
| `DesiredEnabled` | bool | 跨会话启用意图（`!isModDisabled(uid)`） | 由 `registerOrUpdateNode` 写入（`ModDepenSolveService.cs:281-287`） |
| `Loaded` | bool | 本会话是否已加载（`IsModLoaded(uid)`） | — |
| `mod_decl` | `ModDeclare`（只读） | 对应声明，`UpdateDeclaration` 可替换 | 节点身份即 `mod_decl.UID` |
| `ModDependencyGraph.nodes` | `HashSet<ModDependencyNode>` | 全部节点 | 全量遍历用 |
| `ModDependencyGraph.node_map` | `Dictionary<string, ModDependencyNode>` | UID → 节点 | O(1) 查找（`TryGetNode`） |

补充：节点还提供 `GetAdditionReferences(bool recursive = true)` 收集各依赖目录 `Assemblies/*.dll` 作为额外编译引用（`:62-103`）；`GetAdditionReferences(Func<string,bool> pIsAvailable)` 用于编译会话中只收集可用依赖。

### A3. `ModEnablePlan`（`services/ModEnablePlan.cs:5-20`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `RequestedRoots` | `HashSet<string>` | 本次请求启用的根 mod UID |
| `AutoEnabledNodes` | `HashSet<string>` | 为满足依赖而自动加入、原本未启用的 UID（`ModDepenSolveService.cs:251-256`） |
| `PlannedEnabledNodes` | `HashSet<string>` | 计划启用的全部 UID（含根与传递依赖） |
| `LoadOrder` | `List<ModDependencyNode>` | 计划节点的拓扑展平顺序（`ModDependencyUtils.SortModsCompileOrderFromDependencyTopology`） |
| `DesiredEnabledSnapshot` | `Dictionary<string,bool>` | 计划开始时全图 `DesiredEnabled` 快照，回滚依据 |
| `FailureReason` / `HasFailure` | string / bool | 计划失败原因（首个失败即停，`buildEnablePlan:174-177`） |

### A4. `ModCompilationCache`（`api/ModCompilationCache.cs:3-37`，落盘 `NML/mod_compile_records.json`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `mod_id` | string | UID（即字典键） |
| `dependencies` / `optional_dependencies` | `List<string>` | 上次成功编译时的可用依赖集合快照，用于集合比较（`ModInfoUtils.cs:722-728`） |
| `disabled` | bool | 用户禁用意图；`isModDisabled/setModDisabled` 读写（`ModInfoUtils.cs:662-678`） |
| `compile_environment` | string | 平台 + 游戏版本预处理符号签名（`ModCompileLoadService.cs:925-928`） |
| `timestamp` | long | 源目录最新修改时间（含目录自身、NML dll 写入时间、受 `.gitignore`/忽略目录过滤，`ModInfoUtils.cs:771-790`） |
| `compile_timestamp` | long | 上次成功编译的 UTC Ticks；依赖更晚编译会触发重编（`:734-744`） |

### A5. 配置模型（`api/ModConfig.cs`、`ModConfig.SchemaEntries.cs`、`ModConfig.StateEntries.cs`）

| 结构 | 字段 | 类型 | 语义 |
|---|---|---|---|
| `ModConfigItem` | `Type` | `ConfigItemType` | `SWITCH/SLIDER/TEXT/SELECT/INT_SLIDER`（`ModConfig.cs:12-44`） |
| | `Id`、`IconPath`、`CallBack` | string | 键、图标资源路径、静态回调 `"Type:Method"`（`AccessTools.Method` 解析，`:121-124`） |
| | `BoolVal` / `FloatVal` / `TextVal` / `IntVal` | bool/float/string/int | 依 `Type` 取用 |
| | `MinFloatVal` / `MaxFloatVal`、`MinIntVal` / `MaxIntVal` | float / int | 范围；`SELECT` 下 `MaxIntVal` 表示选项数（`:109-112`） |
| `ModConfig` | `_config` | `Dictionary<string, Dictionary<string, ModConfigItem>>` | 分组 → 项 Id → 项；`this[string group]` 返回组（`:348`、`:418`） |
| `ModConfig` | `_path` | string | 持久化路径（`persistentDataPath/mods_config/{UID}.config` 或 mod 目录 `default_config.json`） |
| `ConfigSchemaEntry`（`ModConfig.SchemaEntries.cs:5-14`） | `Id/IconPath/CallBack` + 子类默认值/范围 | 抽象类及其 5 个子类 | 只描述"有哪些项、默认值、范围"；`NormalizeState` 对越界值夹取（如 `FloatSliderSchemaEntry:53-62`）、`SelectSchemaEntry` 夹取索引（`:115-122`） |
| `ConfigStateEntry`（`ModConfig.StateEntries.cs:5-44`） | `Type`、`BoxedValue` | 抽象 + `BoolStateEntry/FloatStateEntry/IntStateEntry/TextStateEntry/SelectStateEntry` | 只描述"用户当前值"，供持久配置回填 |

### A6. 资源与资产容器

| 结构 | 字段 | 类型 | 语义 / 选型 |
|---|---|---|---|
| `ResourcesPatch.ResourceTree`（`utils/ResourcesPatch.cs:247-384`） | `direct_objects` | `Dictionary<string, UnityEngine.Object>` | 小写路径 → 对象 直查缓存；被 `GetAllPatchedResources()` 暴露（`:26-29`） |
| | `root` | `ResourceTreeNode` | 根节点；`parent` 指向自身（`:252-255`） |
| `ResourceTreeNode`（`utils/ResourcesPatch.cs:387-426`） | `children` | `Dictionary<string, ResourceTreeNode>` | 路径分段树，支持 `..`/`.`（`:264-301`） |
| | `objects` | `Dictionary<string, Object>` | 键为小写"无扩展名文件名"（`:313`、`:327`） |
| | `parent` | `ResourceTreeNode` | 回退解析 `..` 用 |
| `WrappedAssetBundle`（`utils/AssetBundleUtils.cs:10-201`） | `assetBundle` | `AssetBundle` | 底层 bundle |
| | `direct_visit` | `Dictionary<string, AssetNode>` | 路径前缀 → 节点缓存（`:14`、`:116-132`） |
| | `root` | `AssetNode` | 按 `GetAllAssetNames()` 的 `/` 分段建树（`:16-33`） |
| `AssetNode`（`:196-200`） | `children`、`resources_full_names` | `Dictionary<string, AssetNode>`、`List<string>` | 前缀查询时遍历该节点全部全名加载（`:139-149`） |
| `AssetLinker`（`utils/AssetLinker.cs:12-16`） | `Assets`、`CustomLinkers`、`AssetFilePaths` | `List<Asset>`、`Dictionary<Type, Linker>`、`List<string>` | 待入册资产、自定义链接器、待反序列化资产文件 |
| `ModAssetFeature<TAsset>`（`api/features/ModAssetFeature.cs:10-27`） | `Object`（继承自 `ModObjectFeature<TObject>`） | `TObject` | 特征产出对象；`AddToLibrary` 默认 true |
| `ModFeatureRequirementList`（`api/ModFeatureRequirementList.cs`） | `RequiredFeatureList` | `List<Type>` | 包装 `IEnumerable<Type>`，重载 `+` 与隐式转换便于声明 |

### A7. Workshop / Mod Hub 模型

| 结构 | 字段 | 类型 | 语义 |
|---|---|---|---|
| `DownloadEntry`（`services/WorkshopDownloadQueue.cs:31-59`） | `Listing` | `ModListing` | 下载对象 |
| | `State` | `DownloadState` | `Queued/Downloading/Installing/Completed/Failed/Cancelled`（`:18-26`） |
| | `Progress` | float | 0–1，整百分比才触发通知（`:287-293`） |
| | `Error` | string | 失败时的本地化 key（`ErrorSubscribe/ErrorStart/ErrorNoProgress/ErrorUnexpected`，`:71-74`） |
| | `SubscribedByQueue`、`CancelRequested` | bool | 是否由队列代为订阅（取消/失败时需退订）、是否请求取消 |
| `ModListing`（`services/ModListing.cs:22-71`） | `Id/Title/AuthorId/Tags/PreviewUrl/Subscriptions/VotesUp/VotesDown/Score/Created/Updated` | ulong/string/string[]/float/... | 与平台无关的展示条目；`AIContent` 由标签推断（`:51-59`），`Categories` 按 `ModCategories` 过滤（`:64-65`） |
| `WorkshopItemState`（`:85-105`） | `Subscribed/Installed/NeedsUpdate/Downloading/DownloadPending/Progress/Directory` | bool/float/string | 每次从 Steam 读取的机器状态；`IsUpToDate`/`IsBusy` 派生属性 |
| `ModHubSettings`（`services/ModHubSettings.cs:14-116`，落盘 `NML/mod_hub_settings.json`） | `ManagerFilter/ManagerSort/ManagerSearchMode/BrowserSort/BrowserUpdatedWithin/BrowserInstall/BrowserAIContent/BrowserSearchMode` | 枚举（`StringEnumConverter`） | 见 F 节枚举；搜索文本不落盘（`:11-12`） |
| | `BrowserCategories`、`PendingDownloads`、`SecurityNoticeAccepted` | `List<string>`、`List<ulong>`、bool | 分类过滤、未完成下载 ID、安全提示确认（`:49-75`） |
| `InstalledMod`（`services/InstalledMod.cs:41-93`） | `Declaration/Name/Author/Status/Enabled/Source/LastChanged` | `ModDeclare`/string/`InstalledModStatus`/bool/`ModSource`/DateTime | 管理页的快照对象；`ResolveStatus` 统一推导状态（`:76-93`），`DetectSource` 区分 Workshop/ModsFolder/NativeModsFolder/BepInEx/Other（`:100-108`） |

## B. 关键常量与参数表（阈值/周期/上限/迭代次数）

| 参数 | 值 | 锚点 | 说明 |
|---|---|---|---|
| Harmony ID | `"wbom.nml"` | `constants/Others.cs:9` | NML 全部静态 Harmony 补丁 |
| AssetExtension Harmony ID | `"NeoModLoader.ForEach"` | `general/game/extensions/AssetExtension.cs:49` | 每个 `(TAsset,TLibrary)` 泛型实例一条补丁 |
| 游戏 AppID / NML Workshop ID | `1206560` / `3080294469` | `constants/CoreConstants.cs:41`、`:36` | Workshop 路径识别与上传目标 |
| NML 版本 | `1.2.1.1` | `NeoModLoader.csproj:13-15` | — |
| 默认语言 | `"en"` | `constants/CoreConstants.cs:46` | 缺失词条兜底 |
| 并行编译度 | `min(stage.Count, max(1, CPU-1))` | `services/ModCompileLoadService.cs:639` | 阶段内并行 |
| 依赖额外引用目录 | `<mod>/Assemblies/*.dll` | `utils/ModDependencyUtils.cs:85-89` | 硬/可选依赖递归收集 |
| 编译忽略目录 | 8 项（bin/obj/Properties/packages/... + GameResources/GameResourcesReplace/AssetBundles） | `constants/Paths.cs:153-157` | 源码与时间戳扫描排除 |
| 上传忽略目录 | 5 项（bin/obj/Properties/packages/...） | `constants/Paths.cs:146-149` | 上传打包排除 |
| 新 Tab 检查周期 | 1 秒 | `general/ui/tab/TabManager.cs:15` | `_checkTabs` 定时器 |
| Tab 每行上限 | 14 | `general/ui/tab/TabManager.cs:14` | 多行折返 |
| Tab 行收缩系数 | 0.79 | `general/ui/tab/TabManager.cs:16` | 高度/图标按 `coef^row` 缩小 |
| Tab 基准尺寸/位置 | 宽 43、高 18、图标 33×11、y 2.0082 | `TabManager.cs:17-21` | — |
| WrappedPowersTab 布局 | `space=4`、`tab_start_x=87.4`、`assumed_button_size=32`、`available_y={18,-18}` | `general/ui/tab/WrappedPowersTab.cs:9-16` | 双行交错排布，遇到占位区则跳过 |
| 下载轮询 | 250ms / 停滞 90s / 空闲 15s | `services/WorkshopDownloadQueue.cs:100-110` | 进度签名变化重置计时 |
| 目录最大页数 | 40 页（每页 ≤50 条） | `services/WorkshopCatalog.cs:34`、`IPlatformSpecificModWorkshopService.cs` 注释 | 超出置 `ReachedPageCap` |
| 趋势查询窗口 | 7 天 | `services/ModWorkshopServiceWindows.cs:297` | `RankedByTrend().WithTrendDays(7)` |
| 物品状态缓存 | 5 秒 | `services/WorkshopItemStateCache.cs:8` | `lifetime` |
| 作者名批次 | 8 个/批 | `services/WorkshopAuthorNames.cs:14` | 串行批请求、批间 `Changed` |
| 作者资料超时 | 5 秒 | `services/ModWorkshopServiceWindows.cs:359-367` | `Task.WhenAny(request, Task.Delay(5000))` |
| 缩略图并发/内存/大小/超时 | 4 / 512 张 / 2 MB / 15s；请求 128×128 | `utils/WorkshopThumbnails.cs:18-24`、`:134` | FNV-1a 64 位键；磁盘缓存 `.img` |
| 并发日志池 / 每帧回放 | 100 / 32 | `services/LogService.cs:40`、`:47` | 主线程 `Update` 排空 |
| 描述截断 | 8000 字符 | `ui/ModInfoWindow.cs:21-22` | Unity Text 限制 |
| 错误原因截断 | 600 字符 | `ui/prefabs/ModManagerRow.cs:24`、`:148` | — |
| 上传隐藏入口 | 图标点击 8 次 + 停 3 秒 | `ui/prefabs/ModManagerRow.cs:23`、`:113-130` | `upload_click_count = 8`、`WaitForSeconds(3f)` |
| 服务器端输入 | `UpdatedWithin` 7/30/90/365 天 | `services/ModListingQuery.cs:128-135` | — |
| BepInEx 下载版本 | 5.4.22 | `utils/ModInfoUtils.cs:354-363` | win x64 / unix zip |
| MP3/音频默认 | `Stereo3D`, 音量 50 | `utils/ResourcesPatch.cs:103` | 无 `.json` 时的 `WavContainer` 默认 |
| 资源路径大小写 | 全部转小写 | `utils/ResourcesPatch.cs:266`、`:324`、`:338` | 路径树键 |
| 资源加载缓存上限 | 无上限（会话内静态字典） | `services/AssetBundleUtils.cs:208-209`、`general/ResourcesFinder.cs:11` | 需重启释放 |
| 库监听补丁 | `AssetLibrary<T>.add` Postfix | `general/game/extensions/AssetExtension.cs:49-53` | 未来资产自动触发 |

## C. 核心算法伪代码 / 公式

### C1. 依赖拓扑分层与阶段并行编译（`utils/ModDependencyUtils.cs:247-311`、`services/ModCompileLoadService.cs:619-691`）

```
function PartitionStages(selected_nodes):
    in_degree[n] = count(dep in selected_nodes where dep ∈ n.depend_on)
    current = sort_by_UID({ n : in_degree[n] == 0 })
    stages = []
    while current non-empty:
        current = sort_by_UID(current); stages.append(current)
        next = []
        for curr in current:
            for dependent in sort_by_UID(curr.depend_by ∩ selected_nodes):
                in_degree[dependent] -= 1
                if in_degree[dependent] == 0: next.append(dependent)
            remove in_degree[curr]
        current = next
    if in_degree not empty: stages.append(sort_by_UID(keys(in_degree)))  // 环：作为最后阶段
    return stages

function CompileModNodes(nodes, force):
    context = CreateCompileSessionContext(nodes)   // 默认引用 + publicized 引用 + 已加载 mod 引用
    for stage in PartitionStages(nodes):
        dop = min(stage.Count, max(1, ProcessorCount - 1))
        Parallel.ForEach(stage, dop, n => stage_results[n] = CompileNodeInSession(n, ...))
        for n in stage:                                // 阶段栅栏
            if success: context.ModReferences[uid] = produced_reference
                        RecordMod(...) if should_record
            else:       clearModCompileTimestamp(uid); AllRecognizedMods[decl] = FAILED
```

### C2. 启用计划的三色 DFS 与事务提交/回滚（`services/ModDepenSolveService.cs:144-259`、`:84-109`）

```
function BuildEnablePlan(roots):
    plan = new Plan; snapshot = { n.uid: n.DesiredEnabled for n in graph.nodes }
    visit_state = {}
    for root in sort_by_UID(roots):
        if not Visit(root, plan, visit_state): return plan (HasFailure)
    plan.LoadOrder = SortModsCompileOrderFromTopology(plan.PlannedEnabledNodes)
    return plan

function Visit(node, plan, state):
    if state[node] == 2: return true
    if state[node] == 1: fail("circular dependencies"); return false
    state[node] = 1
    if ∃ uid ∈ node.IncompatibleWith:
         other = graph.tryGet(uid)
         other ≠ null and (other.Loaded or other.DesiredEnabled or uid ∈ planned
                           or uid ∈ requestedRoots or state[uid] == 1):
        fail("incompatible"); return false
    for dep_uid in node.Dependencies:
        dep = graph.tryGet(dep_uid) or (TryFindMod(dep_uid) → register & rebuild) 
        if dep == null: missing.add(dep_uid); continue
        if not Visit(dep, plan, state): return false
    if missing non-empty: fail("missing dependencies"); return false
    state[node] = 2; plan.PlannedEnabledNodes.add(node.uid)
    if node.uid not in roots and snapshot.get(node.uid) == false:
        plan.AutoEnabledNodes.add(node.uid)
    return true

Commit(plan):   for uid in plan.PlannedEnabledNodes: node.DesiredEnabled = true; setModDisabled(uid, false)
Rollback(plan): for (uid, old) in plan.DesiredEnabledSnapshot: node.DesiredEnabled = old; setModDisabled(uid, !old)
```

### C3. 编译缓存重编判定（`utils/ModInfoUtils.cs:715-747`）

```
function DoesModNeedRecompile(decl, available_deps, available_optional_deps):
    if !cache.exists(decl.UID): return true
    if !File.Exists(CompiledMods/{decl.UID}.dll): return true
    if cache.compile_timestamp <= 0: return true
    if cache.compile_environment != CurrentEnvSignature(): return true     // 平台 + Application.version 规范化
    if set(available_deps) != set(cache.dependencies): return true
    if set(available_optional_deps) != set(cache.optional_dependencies): return true
    if cache.timestamp < NewestSourceWriteTime(decl.FolderPath): return true  // 含 NML dll 自身写入时间
    for dep in (available_deps ∪ available_optional_deps):
        if 0 < cache_of(dep).compile_timestamp and cache.compile_timestamp < cache_of(dep).compile_timestamp:
            return true
    return false

CurrentEnvSignature = join(";", [NML_WINDOWS | NML_LINUX+NML_UNIX | NML_MACOS+NML_UNIX | NML_ANDROID | NML_IOS,
                                  "NML_GAME_VERSION_" + Normalize(Application.version),
                                  "NML_GAME_VERSION_" + MAJOR + "_" + MINOR])
```

补充：`Normalize` 把非字母数字连续段折成单个 `_` 并大写（`ModCompileLoadService.cs:902-923`）；预处理符号还包括可选依赖 UID 归一化后的符号（`ModCompileLoadService.cs:988`）。

### C4. 热重载：方法体指纹 → 目标收集 → IL 重发射 → Detour（`utils/ModReloadUtils.cs:804-866`、`1008-1265`、`1427-1518`）

```
function PatchHotfixMethodsNT():
    new_asm = Assembly.Load(dll_bytes, pdb_bytes); new_def = Cecil.ReadAssembly(...)
    roots = [ m in new_def.Methods where HasBody(m) and IsHotfixable(m)
              and (old missing or Fingerprint(old(m)) != Fingerprint(m)) ]
    foreach m in roots where IsGeneric(m): TryGenericDefinitionDetour(m); remove from roots
    WarnChangedAsyncStateMachines(...)
    targets = CollectHotfixTargets(roots)   // BFS: 方法体内调用的同程序集编译器生成方法（非构造、有方法体）
    for t in targets:
        if generic: skip
        if old exists:
            if Fingerprint(old) == Fingerprint(t): continue
            replace_list.add((old_runtime_method(t), t))
        else if declaring type exists in loaded mod assembly: create_list.add(t)
    generated = GenerateHotfixMethods(create_list ∪ replace_list.NewMethod)
        for each: DynamicMethod(access module = old method's module, skipVisibility=true)
                  EmitMethodBody(m, il)  // 成员引用 ResolveRuntimeMember: 旧程序集优先 → 新程序集
                  CreateHotfixWrapperMethod → 动态程序集里的 delegate 类型 + 静态包装方法（可被 Detour 引用）
    for (old, new) in replace_list:
        if old is static and new not re-emittable: ApplyReplacement(old, new_runtime_method)  // 直接 detour 到新程序集
        else: ApplyReplacement(old, generated[new])
    on any failure: dispose 本次已应用的 Detour 并回滚
function ApplyReplacement(old, new):
    if existing detour for old: dispose
    detours[old] = new MonoMod.RuntimeDetour.Detour(old, new)
```

指纹组成（`:807-847`）：`init` 标志；每个局部变量的类型身份；每条指令的 `OpCode + 操作数指纹`（跳转目标为相对指令索引、方法/字段身份为 `DeclaringType::Name|g=元数|margs=[..]|ret=..|params=..`、字符串字面量、参数/变量索引与类型）；异常处理器的 `HandlerType|TryStart|TryEnd|HandlerStart|HandlerEnd|FilterStart|CatchType`（按指令索引）。

### C5. 资源覆盖匹配（`utils/ResourcesPatch.cs:182-245`、`:303-328`、`:399-425`）

```
function Get(path):
    if direct_objects.TryGetValue(lower(path)): return it
    node = Find(path, create=true, visitLast=false)   // 按 '/' 分段，处理 ".." 回到 parent、"." 跳过
    if node.objects.TryGetValue(FileNameWithoutExtension(lower(path))): cache & return
    return null

function Resources.Load(path, T) Postfix(original):
    r = tree.Get(path)
    return (r != null and T.IsInstanceOfType(r)) ? r : original

function Resources.LoadAll(path, T) Postfix(original):
    node = tree.Find(path); if null: return original
    append = BFS(node).objects where T.IsInstanceOfType(obj)
    names = set(append.name)
    return original.Where(x => x.name ∉ names).Concat(append)
```

### C6. Tab 与按钮布局公式

- `TabManager._updateTabEntryRectAs`（`general/ui/tab/TabManager.cs:147-175`）：令 `r = index / 14`（行号，向下取整），`pos_x = (index % min(14, N)) - min(14, N)/2`，`scale = 0.79^r`；`width = 43 * scale`，`height = 18 * scale`，图标 `33 * scale × 11 * scale`；`new_y = 2.0082 + (scale*18 - 18)/2 + (1 - scale)/(1 - 0.79) * 18`；`localPosition = (pos_x * 43, new_y, z)`。含义：第一行保持基准尺寸，后续行按 0.79 等比缩小并向上堆叠。
- `WrappedPowersTab.UpdateLayout`（`general/ui/tab/WrappedPowersTab.cs:97-199`）：分组顺序遍历；每组若含按钮或自定义矩形，先 `group_start_x += 4*2`，非首行调用 `_add_line(group_start_x)` 画分隔线（克隆 `_line`，`localScale=(1,48.3,1)`，`y=37.2`）；按钮按双行 `y ∈ {18,-18}` 交替排布，每放一个按钮横向推进 `assumed_button_size/2` 或 `space + assumed_button_size/2`，若与占位矩形相交（`PlaceholdRegions.Overlap` 用四角包含测试）则继续换行/推进；最后重建 `Tab._power_buttons` 并调用每个 `PowerButton.findNeighbours`。
- `PCInputSystem.MouseSystem` 状态推进（`services/PCInputSystem.cs:412-477`）：`Update` 读取 `Input.touches`，命中虚拟按键手指则按 `TouchPhase.Began→Pressed / Moved|Stationary→Hold / Ended|Canceled→LetGo` 更新；未更新且处于 `Hold/Pressed` 的按钮转 `LetGo`；`LateUpdate` 中 `LetGo→None`（释放 FingerID）、`Pressed→Hold`。

### C7. Workshop 目录分页与排序（`services/WorkshopCatalog.cs:81-179`、`services/ModListingQuery.cs:90-192`）

```
function LoadAsync():
    request = ++generation; clear Items/known_ids/TrendingRank
    list = await FetchAllAsync(request, ranked=false, page => AddItems(page.Items))
    if request != generation: return            // 被新一轮加载/取消取代
    Status = (list == null) ? Failed : Ready
function FetchAllAsync(request, ranked, onPage):
    for page_number = 1, 2, ...:
        if page_number > 40: ReachedPageCap = true; return all
        page = await fetch_page(page_number, ranked)
        if request != generation: return null
        if page == null: return null
        if !ranked: TotalCount = page.TotalCount
        all += page.Items; onPage(page); Changed?.Invoke()
        if page.Items.Count == 0 or all.Count >= page.TotalCount: return all
function AddItems(items):
    foreach item: if item.Id == 3080294469 or not known_ids.Add(item.Id): skip
                  Items.Add(item)
```

排序规则（`ModListingQuery.cs:177-192`）：`MostSubscribed`: `Subscriptions` 降序；`Trending`: `TrendingRank` 升序（缺失记 `int.MaxValue`）再按订阅数降序；`TopRated`: `Score` 降序、`VotesUp` 降序；`Newest`: `Created` 降序；`Name`: `Title` 忽略大小写升序；默认 `RecentlyUpdated`: `Updated` 降序。

## D. 端到端调用链（带锚点）

### D1. "在 Mod Hub 启用一个未加载的 mod"（输入 → 状态变更 → 存档 → UI）

1. 按钮事件：`ModManagerRow.Awake` 中 `status.Button.onClick.AddListener(Toggle)`（`ui/prefabs/ModManagerRow.cs:40-44`）。
2. `Toggle` → `ModManagerService.Toggle`（`ui/prefabs/ModManagerRow.cs:76-80`、`services/ModManagerService.cs:75-85`）。
3. `ModCompileLoadService.TryEnableMod` → `TryCompileAndLoadModAtRuntime`（`services/ModCompileLoadService.cs:556-574`、`:480-554`）。
4. `ModDepenSolveService.BuildRuntimeEnablePlan` → `buildEnablePlan` → `visitNode`（三色 DFS + 冲突/缺失检查）→ `SortModsCompileOrderFromDependencyTopology`（`services/ModDepenSolveService.cs:69-82`、`:144-259`、`utils/ModDependencyUtils.cs:306-311`）。
5. `CompileModNodes`（阶段并行 Roslyn 编译，写出 `CompiledMods/{UID}.dll/.pdb` 并记录缓存）（`services/ModCompileLoadService.cs:619-691`、`:1051-1096`、`utils/ModInfoUtils.cs:691-712`）。
6. 逐节点 `TryLoadCompiledModAtRuntime`：`TryLoadModResources`（原生库 / `GameResources` / `AssetBundles`）→ `LoadMod`（`AddComponent` → `OnLoad` → `SetActive(true)`）→ `linker.AddAssets()`（`services/ModCompileLoadService.cs:404-444`、`:185-309`、`utils/AssetLinker.cs:53-74`）。
7. 成功：`CommitEnablePlan` 写入 `DesiredEnabled=true`、清 `disabled`（`services/ModDepenSolveService.cs:84-96`）；`ModInfoUtils.SaveModRecords()` 序列化 `ModCompilationCache` 字典到 `mod_compile_records.json`（`utils/ModInfoUtils.cs:680-689`）。失败：`RollbackEnablePlan` 按 `DesiredEnabledSnapshot` 恢复并 `ShowRuntimeLoadError`（`services/ModDepenSolveService.cs:98-109`、`services/ModCompileLoadService.cs:385-395`）。
8. UI 重绘：`ModManagerPage.Instance.Refresh()` → `ModManagerService.GetInstalledMods()`（`InstalledMod.ResolveStatus`）→ `InstalledModQuery.Apply` → `ModHubListPage.ShowItems`（对象池行复用、`SetAsLastSibling`、恢复滚动）（`services/ModManagerService.cs:28-54`、`services/InstalledMod.cs:76-93`、`ui/ModManagerPage.cs:64-75`、`ui/ModHubListPage.cs:67-85`）。

### D2. "Workshop 下载一个 mod 并在下次启动生效"（网络 → 状态 → 存档 → 启动加载）

1. `ModBrowserRow.OnDownloadClicked` → `ModBrowserPage.Download`（首次弹安全提示）→ `ModDownloadService.Download`（`ui/prefabs/ModBrowserRow.cs:86-96`、`ui/ModBrowserPage.cs:86-101`、`services/ModDownloadService.cs:58-69`）。
2. `SetPending(id, true)` 写入 `ModHubSettings.PendingDownloads` 并保存（`services/ModDownloadService.cs:190-199`、`services/ModHubSettings.cs:100-115`）；`WorkshopDownloadQueue.Enqueue`（`services/WorkshopDownloadQueue.cs:133-144`）。
3. `ProcessAsync`：订阅/启动下载 → `WaitUntilInstalledAsync` 轮询（`services/WorkshopDownloadQueue.cs:186-266`）。
4. `Install(directory)`：`recogMod` 解析 `mod.json`；新 UID → `ModInfoUtils.setModDisabled(uid, true)` → `EnsureRecognizedMod` 登记 `AllRecognizedMods`（`services/ModDownloadService.cs:204-227`、`utils/ModInfoUtils.cs:662-678`、`:595-604`）。
5. 事件 `Changed` → `ModBrowserRow.UpdateStatus` 与 `ModManagerPage` 的 `needs_refresh` 延迟刷新（`ui/prefabs/ModBrowserRow.cs:65-84`、`ui/ModManagerPage.cs:37-45`）。
6. 下次启动：`findAndPrepareMods` 发现该目录（若 Steam 在游戏关闭期间完成，则经 `pending_downloads` → `DisablePendingDownload` 同样标记禁用），`registerOrUpdateNode` 读取 `!isModDisabled` 得 `DesiredEnabled=false`，不进入 `BuildStartupEnablePlan`（`utils/ModInfoUtils.cs:172-285`、`services/ModDepenSolveService.cs:281-287`）；玩家再次启用才走 D1 链。

### D3. "mod 贴图覆盖宿主 UI"（文件 → 资源树 → 渲染）

1. mod 目录 `GameResources/...` 下的图片 → `ResourcesPatch.LoadResourceFromFolder` → `ResourceTree.AddFromFile` → `SpriteLoadUtils.LoadSprites`（`.meta` / `sprites.json` / 整图三分支）→ 写入 `direct_objects` 与节点 `objects`（`utils/ResourcesPatch.cs:115-124`、`:336-383`、`utils/SpriteLoadUtils.cs:68-201`）。
2. 宿主执行 `Resources.Load<Sprite>(path)` → Prefix 归一化 `..` → 原方法返回宿主资源 → Postfix 查树命中即返回 mod 精灵（`utils/ResourcesPatch.cs:206-245`）。
3. 宿主 UI 使用返回的 `Sprite` 渲染；`Resources.LoadAll` 以同名去重后追加（`:182-204`）。若 mod 提供 `AssetBundles/{platform}/`，`LoadAssetBundlesFromFolder` 加载后 `WrappedAssetBundle` 可按路径查询（`:126-155`、`utils/AssetBundleUtils.cs:10-201`）。

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号 / 事实 | 锚点 |
|---|---|---|
| 1 | `WorldBoxMod : MonoBehaviour` 入口 | `WorldBoxMod.cs:19` |
| 2 | `WorldBoxMod.Start`（初始化/解包/日志） | `WorldBoxMod.cs:68-85` |
| 3 | `WorldBoxMod.Update`（`Config.game_loaded` 闸门与 SmoothLoader 任务） | `WorldBoxMod.cs:87-212` |
| 4 | `UnityExplorerFix`（ReversePatch `Assembly.LoadFrom`） | `WorldBoxMod.cs:57-66` |
| 5 | `fileSystemInitialize` / `extractAssemblies` | `WorldBoxMod.cs:227`、`:253` |
| 6 | 自动更新器移除注释 | `WorldBoxMod.cs:361-375` |
| 7 | `ModCompileLoadService.LoadMod`（类型筛选 `MonoBehaviour + IMod/[ModEntry]`） | `services/ModCompileLoadService.cs:233-237` |
| 8 | 实例挂载点 `GameObject.Find("Services/ModLoader")` | `services/ModCompileLoadService.cs:244` |
| 9 | `OnLoad` 调用与 `SetActive(true)` | `services/ModCompileLoadService.cs:274-276` |
| 10 | `TryInitMod` / `PostInitMod` | `services/ModCompileLoadService.cs:315`、`:343` |
| 11 | `TryEnableMod` / `TryCompileAndLoadModAtRuntime` | `services/ModCompileLoadService.cs:556`、`:480` |
| 12 | `loadInfoOfBepInExPlugins` | `services/ModCompileLoadService.cs:584` |
| 13 | `CompileModNodes` 并行度公式 | `services/ModCompileLoadService.cs:639` |
| 14 | `force_recompile` 条件（热重载） | `services/ModCompileLoadService.cs:775` |
| 15 | 预编译 DLL 检测（`COMPILED_NEOMOD`） | `services/ModCompileLoadService.cs:796-807` |
| 16 | 可选依赖编译失败回退 | `services/ModCompileLoadService.cs:809-844` |
| 17 | 环境预处理符号 | `services/ModCompileLoadService.cs:847-900` |
| 18 | 源码收集（`.cs` + `.gitignore` + 忽略目录） | `services/ModCompileLoadService.cs:993-997` |
| 19 | NCMS 源码注入与 `EmbededResources` | `services/ModCompileLoadService.cs:1019-1047` |
| 20 | `CSharpCompilation.Create` + `Emit` | `services/ModCompileLoadService.cs:1051`、`:1065` |
| 21 | `BuildStartupEnablePlan` | `services/ModDepenSolveService.cs:21` |
| 22 | `visitNode`（三色 DFS） | `services/ModDepenSolveService.cs:185-259` |
| 23 | `CommitEnablePlan` / `RollbackEnablePlan` | `services/ModDepenSolveService.cs:84`、`:98` |
| 24 | `IncompatibleWith` 实际检查 | `services/ModDepenSolveService.cs:202-224` |
| 25 | `ModEnablePlan` 字段 | `services/ModEnablePlan.cs:5-20` |
| 26 | `ParseDepenNameToPreprocessSymbol` | `utils/ModDependencyUtils.cs:206-215` |
| 27 | `PartitionModsCompileStagesFromDependencyTopology` | `utils/ModDependencyUtils.cs:247-304` |
| 28 | `InitializeModCompileCache`（旧禁用列表迁移） | `utils/ModInfoUtils.cs:29-70` |
| 29 | `TryToUnzipModZip` | `utils/ModInfoUtils.cs:72-140` |
| 30 | `findAndPrepareMods`（三目录扫描；`NCMSHere()` 恒 false） | `utils/ModInfoUtils.cs:172-268`、`:183-187` |
| 31 | `InstallBepInEx`（下载 5.4.22） | `utils/ModInfoUtils.cs:350-425` |
| 32 | `recogBepInExMod`（引用 `Assembly-CSharp` 判定） | `utils/ModInfoUtils.cs:550-579` |
| 33 | `doesModNeedRecompile` | `utils/ModInfoUtils.cs:715-747` |
| 34 | `getModNewestUpdateTimestamp`（并发注释） | `utils/ModInfoUtils.cs:771-790` |
| 35 | `ModDeclare` 的 `UID` 生成与 Workshop 路径识别 | `api/ModDeclare.cs:84`、`:125-137` |
| 36 | `BasicMod<T>` 继承列表（`IMod, ILocalizable, IConfigurable, IFeatureLoadManaged, IStagedLoad`） | `api/BasicMod.cs:18` |
| 37 | `BasicMod.OnLoad` → `OnModLoad` → `InstantiateFeatures` | `api/BasicMod.cs:102-114` |
| 38 | `BasicMod.LoadConfig`（持久配置 + 默认合并） | `api/BasicMod.cs:154-171` |
| 39 | `ModFeatureManager` 特征发现与加载链 | `api/ModFeatureManager.cs:175-216`、`:223-232` |
| 40 | `ModFeatureRequirementList` `operator +` | `api/ModFeatureRequirementList.cs`（`+` 重载） |
| 41 | `ModConfig.MergeWith`（schema/state 重组） | `api/ModConfig.cs:423-498` |
| 42 | `ModConfig.Save`（临时文件原子替换） | `api/ModConfig.cs:759-786` |
| 43 | `ResourcesPatch` 对 `Resources.Load` 的 Prefix/Postfix | `utils/ResourcesPatch.cs:206-245` |
| 44 | `ResourceTree.Add` / `AddFromFile` | `utils/ResourcesPatch.cs:322-383` |
| 45 | `AssetLinker.LinkAsset` 反射分派 | `utils/AssetLinker.cs:91-115` |
| 46 | `LinkActorAsset` / `LinkArchitectureAsset` / `LinkSubspeciesTrait` / `LinkKingdomAsset` | `utils/AssetLinker.cs:181`、`:245`、`:437`、`:593` |
| 47 | `AssetExtension.ForEach` 的 Harmony 补丁 | `general/game/extensions/AssetExtension.cs:49-53` |
| 48 | `DataExtension.Set` → `BaseSystemData.set` | `general/game/extensions/DataExtension.cs:51-54` |
| 49 | `ModReloadUtils.PatchHotfixMethodsNT` | `utils/ModReloadUtils.cs:1070-1265` |
| 50 | 方法体指纹 `GetMethodBodyFingerprint` | `utils/ModReloadUtils.cs:804-866` |
| 51 | `ApplyReplacement` 的 `new Detour(...)` | `utils/ModReloadUtils.cs:1501-1518` |
| 52 | `ModReloadService.HotfixMethods` / `ReloadMod` | `services/ModReloadService.cs:24-54` |
| 53 | `LM.ApplyLocale` 写 `LocalizedTextManager._localized_text` | `general/LM.cs:285-332` |
| 54 | `LM` 对 `LocalizedTextManager.loadLocalizedText/setLanguage` 补丁 | `general/LM.cs:337-354` |
| 55 | `TabManager` 硬编码 Canvas 路径 | `general/ui/tab/TabManager.cs:24-28` |
| 56 | `TabManager` 补丁 `PowerTabController.getNext/getPrev` | `general/ui/tab/TabManager.cs:69-94` |
| 57 | `TabManager.CreateTab`（克隆 `Button_Other`/`PowersTab`） | `general/ui/tab/TabManager.cs:202-267` |
| 58 | `PowerButtonCreator.GetTab` 两代路径分支 | `general/PowerButtonCreator.cs:278-298` |
| 59 | `PowerButtonCreator.CreateToggleButton`（`PlayerConfig`/`OptionAsset`） | `general/PowerButtonCreator.cs:184-271` |
| 60 | `WindowCreator.CreateEmptyWindow`（`Resources.Load<ScrollWindow>("windows/empty")`） | `general/WindowCreator.cs:25-59` |
| 61 | `PCInputPatches` 对 `Input.GetKey*` 的 Prefix | `services/PCInputSystem.cs:13-90` |
| 62 | `CustomAudioManager` 对 `MusicBox.playSound` 的 Prefix | `utils/SoundUtils.cs:123-153` |
| 63 | `MapBox.clearWorld` 补丁 | `utils/SoundUtils.cs:266-275` |
| 64 | `LogService` 并发队列与 `pool_size=100` | `services/LogService.cs:38-68` |
| 65 | `DebugService` 与 `Debugger<T>`（`Transpiler` 误赋 `Postfix`） | `services/DebugService.cs:50-79`、`:69` |
| 66 | `ModManagerService.Toggle` | `services/ModManagerService.cs:75-85` |
| 67 | `InstalledMod.ResolveStatus`（无法卸载注释） | `services/InstalledMod.cs:76-93` |
| 68 | `ModDownloadService.Install`（新下载禁用） | `services/ModDownloadService.cs:204-227` |
| 69 | `WorkshopDownloadQueue` 超时常量与轮询 | `services/WorkshopDownloadQueue.cs:100-110`、`:234-266` |
| 70 | `WorkshopCatalog.MaxPages = 40` 与 `generation` 令牌 | `services/WorkshopCatalog.cs:34`、`:39-40` |
| 71 | `ModListingQuery` 过滤与排序 | `services/ModListingQuery.cs:90-192` |
| 72 | `ModWorkshopService` `[Experimental]` | `services/ModWorkshopService.cs:15` |
| 73 | `ModWorkshopService.GetAISteamTag` | `services/ModWorkshopService.cs:131-136` |
| 74 | `ModWorkshopServiceWindows.QueryModsAsync`（`RankedByTrend` 7 天） | `services/ModWorkshopServiceWindows.cs:292-324` |
| 75 | `WorkshopItemStateCache` 5 秒缓存 | `services/WorkshopItemStateCache.cs:8-37` |
| 76 | `WorkshopThumbnails` 常量与 `Trim` | `utils/WorkshopThumbnails.cs:18-24`、`:176-198` |
| 77 | `ModHubWindow.Init` | `ui/ModHubWindow.cs:15-38` |
| 78 | `ModBrowserPage.Download` 安全提示 | `ui/ModBrowserPage.cs:86-101` |
| 79 | `ModConfigureWindow.OnNormalDisable`（应用并保存） | `ui/ModConfigureWindow.cs:324-340` |
| 80 | `ModInfoWindow.max_description_length = 8000` | `ui/ModInfoWindow.cs:21-22` |
| 81 | `PriorityQueue<T>` 二叉堆（上浮/下沉） | `utils/PriorityQueue.cs:9-142` |
| 82 | `HashList<T>`（List + HashSet） | `utils/Collections/HashList.cs:7-192` |
| 83 | `SpriteLoadUtils.LoadSprites` 三分支 | `utils/SpriteLoadUtils.cs:68-111` |
| 84 | `AssetBundleUtils.LoadFromFolder` 的 `TODO` | `utils/AssetBundleUtils.cs:256` |
| 85 | `Paths.NativeModsPath` / `ModsPath` / `CommonModsWorkshopPath` | `constants/Paths.cs:28`、`:73`、`:133` |
| 86 | `CoreConstants.GameId = 1206560` | `constants/CoreConstants.cs:41` |
| 87 | `Others.harmony_id = "wbom.nml"` | `constants/Others.cs:9` |
| 88 | `IUnloadable` 标记废弃 | `api/IUnloadable.cs:6` |
| 89 | `ReconstructedVanillaTab.Init` 提前 `return;` | `general/ui/tab/ReconstructedVanillaTab.cs:20-23` |
| 90 | `NativeLibraryManager.LoadLibraries` | `services/NativeLibraryManager.cs:127-185` |
| 91 | `ExternalModInstallService.CheckExternalModInstall` | `services/ExternalModInstallService.cs:7-26` |
| 92 | `NCMSCompatibleLayer.modGlobalObject` 注入源码 | `ncms_compatible_layer/NCMSCompatibleLayer.cs:17-85` |
| 93 | `MultiTabWindow<T>.CreateWindow` | `general/ui/window/MultiTabWindow.cs:20-100` |
| 94 | `ModHubListPage.RestoreScroll` 协程 | `ui/ModHubListPage.cs:103-111` |

> 说明：E 节共 94 条锚点（编号 1–94），每条均在对应模块目录 `repos/31-neomodloader/` 的文件中核对存在。

## F. 术语 / 枚举速查

### F1. 枚举

| 枚举 | 取值 | 定义位置 | 说明 |
|---|---|---|---|
| `ModTypeEnum` | `NEOMOD`, `COMPILED_NEOMOD`, `BEPINEX`, `RESOURCE_PACK` | `api/ModDeclare.cs:15-36` | 决定加载路径；`RESOURCE_PACK` 在 `LoadMod` 中抛异常（`ModCompileLoadService.cs:223-226`） |
| `ModState` | `DISABLED`, `LOADED`, `FAILED`（internal） | `api/ModDeclare.cs:38-43` | `AllRecognizedMods` 值 |
| `ConfigItemType` | `SWITCH`, `SLIDER`, `TEXT`, `SELECT`, `INT_SLIDER` | `api/ModConfig.cs:12-44` | 配置 UI 控件类型 |
| `InstalledModStatus` | `Enabled`, `Disabled`, `Failed`, `MissingDependency`, `UpdateAvailable`, `RestartRequired` | `services/InstalledMod.cs:8-24` | Manage Mods 行状态 |
| `ModSource` | `Workshop`, `ModsFolder`, `NativeModsFolder`, `BepInEx`, `Other` | `services/InstalledMod.cs:29-36` | 来源识别 |
| `DependencyState` | `Loaded`, `Installed`, `Missing` | `services/ModManagerService.cs:11-20` | 详情提示 |
| `DownloadState` | `Queued`, `Downloading`, `Installing`, `Completed`, `Failed`, `Cancelled` | `services/WorkshopDownloadQueue.cs:18-26` | 队列项状态 |
| `ListingStatus` | `NotInstalled`, `Queued`, `Downloading`, `Installed`, `UpdateAvailable`, `Failed` | `services/ModListingQuery.cs:53-61` | 浏览行状态 |
| `CatalogStatus` | `Empty`, `Loading`, `Ready`, `Cancelled`, `SteamUnavailable`, `Offline`, `Failed` | `services/WorkshopCatalog.cs:5-21` | 目录加载状态 |
| `ListingSort` | `RecentlyUpdated`, `MostSubscribed`, `Trending`, `TopRated`, `Newest`, `Name` | `services/ModListingQuery.cs:3-15` | — |
| `UpdatedWithin` | `Anytime`, `Week`, `Month`, `ThreeMonths`, `Year`（7/30/90/365 天） | `services/ModListingQuery.cs:17-24` | — |
| `InstallFilter` | `All`, `NotInstalled`, `Installed`, `UpdateAvailable` | `services/ModListingQuery.cs:26-32` | — |
| `AIContentFilter` | `Any`, `HideAIMade`, `HideAI`, `OnlyHumanAuthored` | `services/ModListingQuery.cs:34-48` | — |
| `ModAIContent` | `NotDeclared`, `HumanAuthored`, `AIAssisted`, `AIMade` | `services/ModListing.cs:8-17` | 由 Workshop 标签推断 |
| `InstalledModFilter` | `All`, `Enabled`, `Disabled`, `Problems`, `Updates` | `services/InstalledModQuery.cs:6-18` | — |
| `InstalledModSort` | `NameAscending`, `NameDescending`, `RecentlyChanged` | `services/InstalledModQuery.cs:20-30` | — |
| `ModSearchMode` | `Name`, `Author` | `services/InstalledModQuery.cs:32-37` | — |
| `KeyState` | `None`, `Pressed`, `Hold`, `LetGo` | `services/PCInputSystem.cs:194-200` | 虚拟键状态 |
| `PCInputSystem.Mode` | `None`, `Editing`, `Mouse` | `services/PCInputSystem.cs:535-548` | 输入模式 |
| `SoundMode` / `SoundType` | `Basic/Stereo3D/Mono3D`；`Music/Sound/UI` | `utils/SoundUtils.cs:12-44` | 自定义音效分类 |

### F2. 术语

| 术语 | 含义 |
|---|---|
| NML / NeoModLoader | 本加载器；也作为宿主 mods 目录中的原生 mod 名（`CoreConstants.ModName = "NeoModLoader"`） |
| NCMS | NML 之前的 WorldBox mod 加载器；NML 提供 `ncms_compatible_layer` 兼容层（`[ModEntry]`、全局 `Mod` 类、`NCMS.ModLoader.Mods` 等） |
| BepInEx | 通用 Unity Mono 插件框架；NML 可识别其插件为 `BepinexMod`（`VirtualMod`），并在需要时自动下载安装 5.4.22/link 插件目录 |
| Harmony | 运行时方法补丁库（Prefix/Postfix/Transpiler/Finalizer）；NML 自身与 mod 均可使用 |
| MonoMod Detour | 运行时方法入口替换库；用于热重载 `ApplyReplacement` |
| Publicized assembly | 私有成员被改为 public 的 `Assembly-CSharp` 副本，仅作编译引用（`NML/Assembly-CSharp-Publicized.dll`） |
| SmoothLoader | 宿主 Assembly-CSharp 中的加载任务队列（仓库仅调用 `prepare/isLoading/add`，`WorldBoxMod.cs:105-210`） |
| Mod Hub | NML 统一窗口：Manage Mods（已装） + Download Mods（Workshop） |
| GodPower / PowerButton / PowersTab | 宿主"上帝能力"、按钮与 Tab 模型（`general/PowerButtonCreator.cs`、`ui/tab`） |
| `GameResources` / `AssetBundles` / `Native` / `Assemblies` | mod 目录内容约定：资源覆盖、AB 包、原生库、额外编译引用 |
| 编译环境签名 | `compile_environment`：平台符号 + 游戏版本符号拼接，用于缓存失效 |
| 启用计划 / 回滚 | `ModEnablePlan` + `CommitEnablePlan`/`RollbackEnablePlan` |
| `[Hotfixable]` | 标记可被热重载重发射的方法或类型（`api/attributes/HotfixableAttribute.cs`） |
| `IStagedLoad` | `Init`/`PostInit` 两阶段初始化接口 |
| `IModFeature` | mod 内部可组合功能特征，带依赖声明，由 `ModFeatureManager<T>` 调度 |
| `Tracker` 未使用 | —（无此概念） |

### F3. 关键文件布局（运行时）

```
<GameRoot>/
  Mods/                                  # Paths.ModsPath：NML 管理的 mod 目录（每个 mod 一个文件夹）
  worldbox_Data/StreamingAssets/
    mods/                                # Paths.NativeModsPath：宿主原生 mod；NML 自身 dll 在此
      NeoModLoader.dll
      NML/
        Assemblies/                      # 解包的内嵌依赖程序集
        Assembly-CSharp-Publicized.dll   # 公共化宿主程序集（编译引用）
        CompiledMods/{UID}.dll|.pdb      # 编译产物
        mod_compile_records.json         # ModCompilationCache 字典
        mod_hub_settings.json            # ModHubSettings
        workshop_thumbnails/             # FNV1a(url).img 缓存
        commit / tab_order_records.json  # 杂项
    workshop/content/1206560/<itemId>/   # Steam 订阅内容（由 Steam 管理）
<PersistentDataPath>/
  mods_config/{UID}.config               # ModConfig 持久值
  PCInputConfig.json                     # 虚拟键鼠配置
```

（说明：上表 `<GameRoot>` 在 Windows 为 `StreamingAssets/../..`；`mods_config` 与 `PCInputConfig.json` 位于 `Application.persistentDataPath`，见 `constants/Paths.cs:19`、`:62`、`:64`。）

## G. 未验证项与待核验清单

1. **`SmoothLoader` 的真实实现**：仓库只调用 `SmoothLoader.isLoading()/prepare()/add(...)`（`WorldBoxMod.cs:105-210`），其内部调度（是否逐帧、失败如何处理、是否显示进度）需反编译宿主 `Assembly-CSharp-Publicized.dll` 才能确认，本报告标注为 [推断]。
2. **公共化程序集在运行期的可见性放行机制**：`WorldBoxMod.cs:294-326` 只负责解包到 `NML/`，仓库中没有把该 DLL 加载进 `AppDomain` 或替换宿主 `Assembly-CSharp` 的代码；mod 与 NML 直接访问宿主私有成员在 Mono 上为何不抛 `FieldAccessException` 需结合宿主原生 mod 加载器与 Mono 运行时版本验证（[推断] 依赖宿主加载行为）。
3. **BepInEx 自动安装与 `mklink /D` 的实际路径**：`ModInfoUtils.cs:293-425` 依赖 Windows `cmd.exe /c mklink /D`（`Verb="runas"`）与 GitHub 下载；在无管理员权限/离线/非 Steam 目录布局下会失败（仅静态阅读，未执行）。
4. **Steamworks 调用的边界**：`ModWorkshopServiceWindows` 的 `Query.ItemsReadyToUse...`、`WorkshopItem`、`SteamUGC.Download`、`Friend.RequestInfoAsync` 等均来自 bundled `Facepunch.Steamworks.Win64.dll`，未在真实 Steam 环境下调用验证；Unix 后端同理（`ModWorkshopServiceUnix.cs` 仅读到 130 行，其上传/编辑/查询实现未逐行核对）。
5. **热重载在真实 .NET/Mono 运行时的覆盖率**：`ModReloadUtils` 对泛型、async 状态机、闭包类的降级路径已在代码中显式注释，但不同 Mono JIT 对 `DynamicMethod`/`Detour`/`skipVisibility` 的支持差异未验证；`ApplyReplacement` 对同一旧方法的多次重载依赖 Dispose 旧 Detour，未做压力测试。
6. **NCMS 兼容层的旧 mod 实测**：`NCMSCompatibleLayer.modGlobalObject` 注入的全局 `Mod` 类与 `AttachedModComponent` 的挂接（`ModCompileLoadService.cs:249-256`）只做了代码核对，未拿真实 NCMS mod 编译运行验证。
7. **旧注释/死代码**：`ModDeclare.IncompatibleWith` 注释与实现不一致；`TargetGameBuild` 未生效；`ParseVersion` 无调用者；`NCMSHere()` 恒 false；`ReconstructedVanillaTab.Init()` 提前 return；`DebugService.Debugger<T>` 构造中 `Transpiler` 误用 `Postfix`（`services/DebugService.cs:69`）。这些已按源码事实记录，但需确认是否为无意遗留。
8. **游戏版本兼容性**：公共化程序集与 0.51.x 系列宿主 UI 层级（`PowerButtonCreator.GetTab` 的 "valid up to 0.51.0" / "0.51.1+" 注释）相关；更高版本是否仍成立无法验证。
9. **性能数据**：仓库无基准测试（`utils/BenchUtils.cs` 存在但未读入细节，未发现测试工程），报告中的复杂度为代码结构推断，无实测耗时/内存数字。
10. **未读文件**：`utils/BenchUtils.cs`、`utils/HttpUtils.cs`、`utils/MobileStuff.cs`、`utils/DelegateExtentions.cs`、`utils/InternalResourcesGetter.cs` 后半、`utils/installers/GBModInstaller.cs`、`services/ModWorkshopServiceUnix.cs` 后半、`ui/AIDisclosureWindow.cs`、`ui/AIConfirmWindow.cs`、`ui/ConfirmWindow.cs`、`ui/InformationWindow.cs`、`ui/ModUploadModeWindow.cs`、`ui/ModUploadingProgressWindow.cs`、`ui/ModInfoPanel` 相关预fab、`general/ui/prefabs/*` 细部、`general/ui/window/*` 细部、38 个 locale 包全文；这些文件不影响报告主结论，但附录中的局部细节可能不覆盖。

## H. 补充算法、状态迁移与可迁移概念对照（A–G 的扩展）

### H1. 预处理符号生成与环境签名（`services/ModCompileLoadService.cs:847-923`）

```
function GetCompileEnvironmentPreprocessorSymbols():
    symbols = []
    switch Application.platform:
        WindowsPlayer/Editor → "NML_WINDOWS"
        LinuxPlayer/Editor   → "NML_LINUX","NML_UNIX"
        OSXPlayer/Editor     → "NML_MACOS","NML_UNIX"
        Android              → "NML_ANDROID"
        IPhonePlayer         → "NML_IOS"
        default              → "NML_PLATFORM_" + upper(platform)
    symbols += GetGameVersionPreprocessorSymbols(Application.version)
    return symbols

function GetGameVersionPreprocessorSymbols(version):
    gv = NormalizeGameVersion(version)          // 字母数字保留并大写；连续非字母数字折叠为一个 '_'；去首尾 '_'
    if gv != "": yield "NML_GAME_VERSION_" + gv  // 例："0.51.2-rc1" → "0_51_2_RC1"
    m = regex("^([0-9]+)\.([0-9]+)(?=\.|$|[-+])", trim(version))
    if m: yield "NML_GAME_VERSION_" + m[1] + "_" + m[2]   // 家族符号覆盖 0.51.* 补丁版本
```

调用方据此生成 `compile_environment = join(";", symbols)`（`:925-928`），写入 `ModCompilationCache.compile_environment`（`utils/ModInfoUtils.cs:707`）。可迁移含义：这是"用编译器预处理符号同时承担缓存键"的省事设计——同一组符号既是 mod 源码条件编译依据，又能精确标识"环境变了要重编"。

### H2. 热重载中成员引用回退链（`utils/ModReloadUtils.cs:874-1006`）

```
ResolveRuntimeMember(memberRef) 对 MethodReference:
  1. 若该 methodRef.Resolve() 命中本次已生成的热修 DynamicMethod → 返回它（调用同 mod 内的新方法走新实现）
  2. 计算 resolved_in_old_module = resolvedMethod.Module == 旧 Cecil 定义 MainModule
  3. 若在旧模块且非泛型实例引用、非泛型方法/类型，且能按身份找到旧 MethodDefinition：
       返回旧运行期方法（ResolveOldRuntimeMethod(oldDef)）   // 保持旧类型身份与静态状态连续
  4. 否则：按 methodRef.DeclaringType 在运行期解析类型 → MatchMethodReferenceOnType 找精确匹配（先生成类型 contextual 泛型实参闭合）；
     找不到时若新程序集有同名类型，再在新类型上找
  5. 仍找不到：用 resolvedMethod 的 MetadataToken 从"旧模块对应程序集（旧模块判定）或新运行期程序集"的 ManifestModule.ResolveMethod 解析
对 FieldReference:
  旧模块字段且能按身份找到旧 FieldDefinition → 返回旧运行期 FieldInfo；
  否则在声明类型上按名称+类型匹配 FieldInfo（沿 BaseType 向上查找），再不行用 MetadataToken 解析。
```

该回退链的意图有三种：同 mod 新调用走新代码；对旧类型/旧静态字段的引用保持旧身份；新增类型才落到新程序集。可迁移为"热更新时的符号解析策略"模板：**新→新、旧→旧、新增→新、缺失→报错/重启**。

### H3. NCMS 兼容编译注入流程（`services/ModCompileLoadService.cs:1000-1047`、`ncms_compatible_layer/NCMSCompatibleLayer.cs:119-131`）

```
is_ncms_mod = false
for code_file in collected .cs files:
    syntax_tree = CSharpSyntaxTree.ParseText(source, parse_options, relative_path)
    syntax_trees.add(syntax_tree)
    if !is_ncms_mod:
        is_ncms_mod = NCMSCompatibleLayer.IsNCMSMod(syntax_tree)
            // 遍历 ClassDeclarationSyntax，任一 AttributeLists 中特性名 ToString().Contains("ModEntry") 即真
if is_ncms_mod:
    for file in <mod>/EmbededResources/**: embed 为 "{mod.Name}.Resources.{relative with '/'→'.'}"
    syntax_trees.add(ParseText(NCMSCompatibleLayer.modGlobalObject, ..., $"{mod.Name}.GlobalObject.cs"))
    // 注入源码定义 internal class Mod { public static ModDeclaration.Info Info; public static GameObject GameObject;
    //   public static Action OnDebug; Initialize(Button); nested EmbededResources.LoadSprite/GetBytes }
pModDecl.IsNCMSMod = is_ncms_mod
```

加载期对应：`LoadMod` 检测类型带 `[ModEntry]` → `pMod.IsNCMSMod = true`；`mod_assembly.GetType("Mod")` 取注入类，把 `Info(new NCMSCompatibleLayer.GenerateNCMSMod(pMod))` 与 `GameObject` 填入静态字段；若类型未实现 `IMod`，先 `AddComponent<AttachedModComponent>()` 再 `AddComponent(type)`（`services/ModCompileLoadService.cs:249-271`）。这解释了为什么旧 NCMS mod 的入口只需标 `[ModEntry]`、继承 `MonoBehaviour` 即可运行——全局 `Mod` 类是编译期注入到其程序集里的。

### H4. 状态迁移补充表

| 当前状态 | 事件 | 目标状态 | 依据 |
|---|---|---|---|
| 未认知 | 发现目录含合法 `mod.json` | `DISABLED`（若 disabled 标记）或 `FAILED`（已启用但尚未加载） | `ModInfoUtils.cs:258-262` |
| `FAILED` | 成功编译并 `LoadMod` 成功 | `LOADED` | `ModCompileLoadService.cs:299-303` |
| 任意 | `TryEnableMod` 的计划失败 | `FAILED` + `FailReason` | `ModDepenSolveService.cs:74-80`、`294-301` |
| `LOADED` | `DisableMod`（仅写意图） | `LOADED`（会话内不变）+ 磁盘 `disabled=true`；UI 推导 `RestartRequired` | `services/InstalledMod.cs:80-84` |
| 未加载且 `disabled` | `setModDisabled(uid,false)` | 保持未加载，UI 推导 `RestartRequired`（下次启动生效） | `services/InstalledMod.cs:89-90` |
| `Queued` | `Cancel(id)` | `Cancelled`；若已订阅则退订 | `WorkshopDownloadQueue.cs:149-156`、`:241-246` |
| `Downloading/Installing` | 轮询超时或安装错误 | `Failed` + `Error` key；未安装则退订 | `WorkshopDownloadQueue.cs:258-275` |
| 任意下载态 | `Install` 成功 | `Completed`（Progress=1） | `WorkshopDownloadQueue.cs:219`、`:295-300` |

### H5. 额外证据锚点（续 E 节，全部核对存在）

| # | 符号 / 事实 | 锚点 |
|---|---|---|
| 95 | `NormalizeGameVersion`（非字母数字折叠规则） | `services/ModCompileLoadService.cs:902-923` |
| 96 | `is_ncms_mod` 语法树检测调用点 | `services/ModCompileLoadService.cs:1013-1017` |
| 97 | 注入 `NCMSCompatibleLayer.modGlobalObject` 到语法树 | `services/ModCompileLoadService.cs:1039-1046` |
| 98 | `ResolveRuntimeMember` 方法/字段回退 | `utils/ModReloadUtils.cs:874-1006` |
| 99 | `StripBBCode`（Steam 描述清洗） | `services/ModDownloadService.cs:170-177` |
| 100 | `ModManagerService.CanDelete` / `IsModsFolderEntry` | `services/ModManagerService.cs:147-196` |
| 101 | `WorkshopItemState.Progress` 用 `item.DownloadAmount` | `services/ModWorkshopServiceWindows.cs:326-342` |
| 102 | `WorkshopThumbnails.GetClient`（TLS1.2、15s 超时） | `utils/WorkshopThumbnails.cs:129-136` |
| 103 | `ModListingQuery.ResolveStatus`（队列优先于物品状态） | `services/ModListingQuery.cs:104-123` |
| 104 | `SearchFileRecursive` BFS 遍历 | `utils/SystemUtils.cs:45-86` |
| 105 | `Paths.GamePath` 平台分派 | `constants/Paths.cs:177-185` |
| 106 | `ModDeclareExtensions.TryGetDeclaration` | `api/ModDeclare.cs:445-522` |
| 107 | `ModReloadService.ReloadResources` / `ReloadLocales` | `services/ModReloadService.cs:59-77` |
| 108 | `WrappedPowersTab` 构造与空 Tab 保护 | `general/ui/tab/WrappedPowersTab.cs:24-45` |
| 109 | `ModManagerRow.CountIconClick`（8 次点击） | `ui/prefabs/ModManagerRow.cs:113-130` |
| 110 | `HarmonyPatcher` 逐类型/随机/排序打补丁 | `services/DebugService.cs:127-231` |

### H6. 可迁移概念对照（外部库/算法）

| 概念 | 在本项目中的用法 | 自研引擎可替换/对应物 |
|---|---|---|
| Roslyn (`Microsoft.CodeAnalysis.CSharp`) | 运行时编译 mod 源码、语法树检测 `[ModEntry]`、`CSharpCompilation.Create/Emit`（`services/ModCompileLoadService.cs:1051-1071`） | 若自研引擎用脚本语言可换 Lua/JS 解释器；若坚持 C# 可复刻 |
| Harmony | 补丁宿主/Unity 方法（`Resources.Load`、`Input.GetKey*`、`LocalizedTextManager` 等），Transpiler 指令查找（`utils/HarmonyUtils.cs:19-103`） | 自研引擎应提供事件/钩子 API 替代；保留补丁仅作调试/移植手段 |
| Mono.Cecil | 读取新旧程序集元数据、方法体、指令与异常处理器用于热重载指纹与重发射（`utils/ModReloadUtils.cs:44-92`、`:804-866`） | 对标"模块热更新差异比较"工具（如 .NET Hot Reload / Lua 函数重定义） |
| MonoMod.RuntimeDetour | `new Detour(oldMethod, newMethod)` 替换方法入口（`utils/ModReloadUtils.cs:1501-1518`） | 脚本层函数重绑定天然支持 |
| Facepunch.Steamworks | Workshop 查询/上传/订阅/下载状态/作者名（`services/ModWorkshopServiceWindows.cs`、`ModWorkshopServiceUnix.cs`） | 自研引擎可用自有创意工坊/Mod 仓库 HTTP API + 本地缓存 |
| BepInEx | 第三方插件框架；NML 识别其插件并包装为 `BepinexMod`，缺 BepInEx 时自动下载 5.4.22（`utils/ModInfoUtils.cs:350-425`） | 自研引擎不应对第三方注入框架形成强依赖 |
| Kahn 拓扑排序 / 三色 DFS | 编译分层与启用计划的环检测（`utils/ModDependencyUtils.cs:247-304`、`services/ModDepenSolveService.cs:185-197`） | 通用图算法，可直接移植 |
| FNV-1a 64 位 | 缩略图磁盘缓存键（`utils/WorkshopThumbnails.cs:204-214`） | 任意稳定内容/URL 哈希；注意 `string.GetHashCode` 跨进程不稳定（代码注释已说明） |
| 表达式树缓存 | `RF` 把反射字段访问编译为委托（`general/RF.cs:72-137`） | 高频反射访问的标准优化；更优方案是源生成器/公开 API |
| `Promise`（RSG） | 上传流程异步回调（`services/ModWorkshopServiceWindows.cs:76-129`） | 可用 `Task`/`UniTask`/协程替代 |
| NCMS 兼容 | 命名空间壳 + 源码注入（`ncms_compatible_layer/NCMSCompatibleLayer.cs`） | 旧格式适配器应优先"读取旧清单 → 适配新接口" |

### H7. 额外未验证项（续 G 节）

11. **`ModManagerService.GetLastChanged`** 读取目录与 `mod.json` 的最后写入时间，若文件系统时间精度或时钟回拨可能导致 `LastChanged`/`RecentlyChanged` 排序异常（`services/ModManagerService.cs:209-222`），未实测。
12. **`WorkshopAuthorNames` 与 `Steam` 限流**：每批 8 个并发请求、每个 `GetPersonaNameAsync` 内部 `Task.WhenAny(request, Task.Delay(5000))`（`services/ModWorkshopServiceWindows.cs:359-367`），大批作者（>500）时延迟与限流未验证。
13. **`ModReloadUtils` 的 `DynamicMethod` skipVisibility**：`GenerateHotfixMethods` 以 `ResolveHotfixAccessModule` 作为 owner 模块并传 `skipVisibility=true`（`utils/ModReloadUtils.cs:1437-1455`），在 Mono 上是否总能跳过私有成员访问检查未实测。
14. **`AssetLinker` 对所有 `.asset`/`.trait` 文件用 `GetAssetFromName(Path.GetExtension(FilePath))`**（`utils/AssetLinker.cs:119-123`），即"扩展名=宿主类型名"（`Path.GetExtension` 含点，如 `.ActorAsset`？），`GetAssetFromName` 直接拼 `", Assembly-CSharp, ..."`；实际约定可能是文件扩展名不带点或为类型名，需在真实资产文件上核验（`utils/AssetLinker.cs:37-40`）。
15. **`Paths.Combine` 用 `Aggregate("", Path.Combine).FullName`**（`constants/Paths.cs:187`）：首段为空串时 `Path.Combine("", p)` 返回 `p`，对相对路径会基于当前工作目录解析而非程序集目录；在非标准启动目录下路径可能偏移，未实测。
