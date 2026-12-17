## 9. 存档、序列化、数据驱动与 Mod

本仓库本身就是"商业游戏的 Mod 子系统"，其数据流可逐项对照通用 Mod 框架需求：

### 9.1 Mod 发现与安装
- `findAndPrepareMods()`（`utils/ModInfoUtils.cs:172-268`）依次扫描 `Paths.ModsPath`（除非检测到 NCMS——其 `NCMSHere()` 实现恒返回 `false`，`:183-187`）、`Paths.NativeModsPath`、Steam Workshop 目录 `GamePath/../../workshop/content/1206560`（`constants/Paths.cs:133-134`）。遇到 `.zip/.7z/.rar/.tar/.tar.gz/.mod` 自动解压：解到临时目录，递归找 `mod.json`，以 `ModDeclare.UID` 为目录名复制到 `ModsPath` 并删除压缩包（`ModInfoUtils.cs:72-140`、`142-170`）。重复 UID 只保留第一个（`:160-164`）。Workshop 中 `NEOMOD` 纳入 mod 列表并补 `RepoUrl`，`BEPINEX` 则排队建立到 `BepInEx/plugins/<Name>` 的目录链接（`:217-245`）。
- NCMS 兼容：若某 mod 源码任意类声明含 `ModEntry` 特性，编译期追加注入的全局 `Mod` 类源码并把 `EmbededResources/` 打成清单资源（`ModCompileLoadService.cs:1013-1047`、`NCMSCompatibleLayer.cs:119-131`）；加载时若类型有 `[ModEntry]`，为其加 `AttachedModComponent` 并把全局 `Mod.Info`、`Mod.GameObject` 填好（`ModCompileLoadService.cs:249-256`）。
- BepInEx 插件识别细节：`recogBepInExMods` 先枚举 `BepInEx/plugins/*/` 子目录的第一个 dll（`ModInfoUtils.cs:494-511`），再遍历 `AppDomain.CurrentDomain.GetAssemblies()`，按 `assembly.Location` 匹配（`:513-544`）；`recogBepInExMod` 要求程序集引用 `"Assembly-CSharp, Version=0.0.0.0, Culture=neutral, PublicKeyToken=null"`，从 `AssemblyTitle/Company/AssemblyVersion（缺失回退 GetName().Version）/Description` 构造 `ModDeclare` 并设 `ModType=BEPINEX`（`:550-579`）。`loadInfoOfBepInExPlugins` 再通过 `GameObject.Find("BepInEx_Manager")` 的 `MonoBehaviour` 类全名包含 `mod.Name` 找到对应组件，包装成 `BepinexMod`（`ModCompileLoadService.cs:584-618`）。
- 外部安装：启动参数可被 `ACmdModInstaller` 子类处理（`services/ExternalModInstallService.cs:7-26`、`utils/installers/GBModInstaller.cs`），反射收集所有非抽象子类逐个 `CheckInstall(param)`，成功则从参数列表移除。

### 9.2 持久化文件一览

| 文件 | 位置 | 写入方 / 内容 |
|---|---|---|
| `mod.json` | 每个 mod 目录 | `ModDeclare` JSON（`Paths.cs:104`）；`ModDeclare.Save()` 在编辑 SteamId/标签时回写（`api/ModDeclare.cs:401-413`、`ui/ModUploadWindow.cs:134-145`） |
| `mod_compile_records.json` | `NML/` | `Dictionary<UID, ModCompilationCache>`（含 `disabled`、`compile_environment`、时间戳、依赖快照，`ModInfoUtils.cs:29-70`、`680-712`） |
| `mod_hub_settings.json` | `NML/` | `ModHubSettings`：筛选/排序/搜索模式、分类、`security_notice_accepted`、`pending_downloads`（`services/ModHubSettings.cs:16-116`） |
| `mods_config/{UID}.config` | `persistentDataPath/mods_config` | `ModConfig` 分组 JSON（`BasicMod.cs:154-171`、`ModConfig.cs:759-786`） |
| `disabled_mods.txt` | `NML/` | 旧版禁用列表，启动时迁移后删除（`Paths.cs:99`、`ModInfoUtils.cs:54-69`） |
| `tab_order_records.json` | `NML/` | 样式/布局记录路径（`Paths.cs:89`；本版 `WrappedPowersTab` 以运行时重排替代） |
| `commit` | `NML/` | 内嵌构建 commit（`WorldBoxMod.cs:359`、`InternalResourcesGetter.GetCommit`） |
| `PCInputConfig.json` | `persistentDataPath` | `PCButtonSettings` 虚拟按键配置（`Paths.cs:64`、`PCInputSystem.cs:583`、`896`） |
| `Locales/*.json|*.csv` | mod 目录 | 键值本地化（`ModCompileLoadService.cs:102-142`） |
| `default_config.json` | mod 目录 | 配置 schema 与默认值（`Paths.cs:109`） |
| `.asset`/`.trait` | `GameResources/` | `SerializableAsset` JSON，反序列化为宿主 `Asset` 子类（`AssetLinker.cs:119-131`、`utils/SerializableAsset.cs:8-102`） |
| `sprites.json`、`*.meta` | 资源目录 | NCMS 风格精灵切分设置 / Unity `TextureImporter` YAML（`utils/SpriteLoadUtils.cs:68-268`） |
| `*.wav` + `*.json` | `GameResources/` | 自定义音频与 `WavContainer` 参数（`utils/ResourcesPatch.cs:87-106`、`utils/SoundUtils.cs:45-62`） |
| `Native/order.json` | mod 目录 | 原生库加载顺序（`NativeLibraryManager.cs:204-222`） |
| `workshop_thumbnails/{hash}.img` | `NML/` | 预览图磁盘缓存（`utils/WorkshopThumbnails.cs:34`、`:78-89`） |

### 9.3 配置 Schema/State 合并算法（`api/ModConfig.cs:355-550`）

```
新实例 ModConfig(path, persistent):
  若文件不存在: 若 !persistent 记警告; 返回空配置
  读文本 → TryLoadLegacyConfig(json) 成功则返回（旧格式：Dictionary<string, List<ModConfigItem>>）
BasicMod.LoadConfig():
  persistent = new ModConfig(ModsConfigPath/{UID}.config, persistent=true)
  if !File.Exists(mod/default_config.json): return persistent
  default_cfg = new ModConfig(mod/default_config.json)
  persistent.MergeWith(default_cfg); persistent.ApplyCallbacks(); return persistent
MergeWith(default):
  schema = ExtractSchema(default)   // 每项 → ConfigSchemaEntry(默认值/范围/选项数/图标/回调)
  state  = ExtractState(this)       // 每项 → ConfigStateEntry(仅当前值)
  _config = ComposeConfig(schema, state):
     对每个 schema 组/项:
       旧值存在且类型同 → NormalizeState(夹取范围)
       类型不同 → TryConvertStateValue(宽松转换) 成功则归一化，否则用 schema 默认
       无旧值 → CreateDefaultState
```

- 保存：`Save()` 把 `_config` 重新序列化为 `Dictionary<string, List<ModConfigItem>>`，写 `.tmp` 后 `File.Replace`（否则 `File.Move`，再失败 `File.Copy`+删除临时文件），保证原子性（`:759-786`）。
- 打开配置窗口时 `OnNormalEnable` 清空 `_modifiedItems` 并按组从对象池取 `ModConfigGrid` 填充；用户改值时 `mark_modified` 记录原值并以 `pSkipCallback=true` 写 `SetValue`（由 UI 回调驱动）；窗口关闭 `OnNormalDisable` 时对每个已修改项以 `SetValue(current)` **触发回调**，再 `_config.Save()`（`ui/ModConfigureWindow.cs:302-340`、`:628-634`）。这是"编辑期间不触发副作用、确认关闭才生效"的批量提交模式。

### 9.4 本地化管线
`LM`（Localization Manager）维护 `Dictionary<string, Dictionary<string,string>> locales`。支持 JSON（`{"key":"value"}`）与 CSV（首行为语言列，`str2esc` 支持 `\n\r\t\"\\` 等转义，`:152-186`）；`ApplyLocale(language, updateTexts)` 把该语言词条和缺失的默认语言（`en`）词条写入宿主 `LocalizedTextManager.instance._localized_text`，可选 `updateTexts()`（`:285-332`）。NML 自身 38 个语言包作为程序集资源内嵌并在启动时 `LoadLocales`（`WorldBoxMod.cs:214-225`）。`LocalizedTextManager` 的两个 Harmony Postfix 保证切换语言后 mod 翻译不被冲掉（`LM.cs:337-354`）。mod 侧：实现 `ILocalizable` 的 `GetLocaleFilesDirectory` 返回 `Locales` 目录（`api/BasicMod.cs:77-80`），加载时 `ModCompileLoadService.LoadLocales` 递归读取 `.json`/`.csv`（可用 `ICsvSepCustomized` 自定义分隔符，`services/ModCompileLoadService.cs:102-142`）。

### 9.5 版本检查现状（研究重点核对）
- **编译期**：只有平台与宿主版本宏（8.4 节），没有最低版本语义。
- **清单层**：`Version` 仅用于显示（`ModDeclare.GetDisplayVersion`）与 `ParseVersion` 扩展方法；全仓无 `ParseVersion` 调用点（grep 仅定义于 `api/ModDeclare.cs:421-436`），因此**依赖项没有版本约束/冲突校验**，`Dependencies` 只匹配 UID。
- **目标游戏构建**：`targetGameBuild` 未校验。
- **缓存失效**：通过 `compile_environment`（含 `Application.version` 规范化符号）实现"游戏更新后自动重编译"（`ModInfoUtils.cs:721`、`ModCompileLoadService.cs:881-900`）。
- **mod 自身数据**：`SerializedCustomData` 有 `ModId` 与 `DataVersion` 字段，但只作用于存档内自定义数据，与 mod 版本升级无关（`DataExtension.cs:60-103`）。
- **结论**：NML 的"版本检查"本质是"编译环境感知重编 + 缺依赖阻断"，不是语义化版本求解；对依赖版本/API 兼容性的治理是空白。

### 9.6 启用/禁用与加载阶段语义
- 禁用仅持久化：`DisableMod` → `ModDepenSolveService.SetModDesiredEnabled(false)`，写 `disabled` 标记与 `ModState.DISABLED`（未加载时）（`ModCompileLoadService.cs:576-579`、`ModDepenSolveService.cs:118-135`；`ModManagerService.cs:75-85`）。**已加载 mod 不会被卸载**——`InstalledMod.ResolveStatus` 明确注释"NML cannot unload a mod, so disabling a loaded one takes effect at the next start"（`services/InstalledMod.cs:80-84`）。
- 启用：若尚未加载，`TryEnableMod` → `TryCompileAndLoadModAtRuntime`：`BuildRuntimeEnablePlan`（含自动拉起依赖）→ 编译计划内全部节点 → 逐个加载（已加载则跳过并 `MarkModLoaded`）→ 任一失败即 `RollbackEnablePlan` → 全部成功 `CommitEnablePlan` 并保存记录（`ModCompileLoadService.cs:480-574`、`556-574`）。若已加载则只提交启用计划（处理依赖冲突检查）（`:559-571`）。
- 启动时：`BuildStartupEnablePlan` 对所有 `DesiredEnabled` 的节点逐一构造计划并合并，单个失败记录 `FailReason` 但不阻断其他（`ModDepenSolveService.cs:21-67`）；加载完成后校验所有 `RequestedRoots` 已加载才 `CommitEnablePlan`（`WorldBoxMod.cs:165-175`）。
- 启用全部/禁用全部：`ModManagerService.EnableAll` 只清 `disabled` 标记、不编译不加载（下次启动生效）；`DisableAll` 对每个未禁用 mod 调 `SetModDesiredEnabled(false,false)` 后统一保存（`services/ModManagerService.cs:100-121`）。

### 9.7 资源与资产数据驱动
- `AssetLinker` 在 `AddAssets()` 中先反序列化 `AssetFilePaths`（`LoadFile`：`JsonConvert` → `SerializableAsset.ToAsset(..., GetAssetFromName(扩展名))`，类型解析为 `Type.GetType(Name + ", Assembly-CSharp, Version=0.0.0.0, ...")`），再对所有资产 `AddToLibrary`（遍历 `AssetManager._instance._list`，按库的泛型字段 `t` 的 `FieldType` 匹配资产类型并反射调用 `add`），最后 `LinkAssets()` 触发每个 `Link<TypeName>`（`AssetLinker.cs:20-115`、`119-131`）。`SerializableAsset` 把委托字段序列化为字符串、反序列化时 `AsDelegate(Type)` 还原（`utils/SerializableAsset.cs:28-100`）。
- 配套的 `ModFeature` 家族让 mod 以"声明依赖 + 实现 `InitObject`"的方式创建资产/GodPower 按钮/窗口按钮，不必手写注册顺序（`api/features/*.cs`）。

### 9.8 热重载
仅当游戏处于开发者模式且 mod 实现 `IReloadable`（`ModManagerService.CanReload`：`Config.isEditor && ModReloadService.CanReload`，`services/ModManagerService.cs:138-141`；`ModReloadService.cs:16-19`）。流程 `ModReloadService.HotfixMethods`：`Prepare`（备份旧 dll 为 `.bak` 并以 Cecil 读取，`ModReloadUtils.cs:44-92`）→ `CompileNew`（强制重编并建立旧方法/字段身份表，`:94-110`）→ `PatchHotfixMethodsNT`（加载新程序集，筛选 `[Hotfixable]` 且方法体变化的方法，收集其调用的同程序集编译器生成方法，重发射 IL 生成替换方法并 `Detour`，`:1070-1265`）→ 成功后 `ReloadResources` + `ReloadLocales` + `pMod.Reload()`（`ModReloadService.cs:45-54`）。限制：泛型热修复仅做定义级 Detour 且值类型实例化可能仍用旧 JIT 体（`ModReloadUtils.cs:721-751`）；async/迭代器状态机方法体变化无法热修（`:753-782`）；闭包类等无法重发射的非静态方法需重启（`:1181-1221`）。详见 `notes/implemented/feature/2026-12-17-hotfixable-il-hot-reload.md`。

### 9.9 分发：Steam Workshop
- `ModWorkshopService.Init` 从宿主 `SteamSDK.steamInitialized` 反射取初始化 `Promise`，按平台选 `ModWorkshopServiceWindows`/`Unix` 后端（`ModWorkshopService.cs:26-37`；Windows 用 `extern alias winsteamwork`，Unix 用 `unixsteamwork`，`NeoModLoader.csproj:48-55`）。
- 上传：`UploadMod` 把 mod 文件（遵守 `.gitignore` 与内置忽略目录）复制到 `SaveManager.generateMainPath("workshop_upload_mod") + UID`，写 `mod.json`，生成缩略图（可选叠加 AI 徽章），用 Facepunch `Editor.NewCommunityFile` + `WithTag`（AI 标签与分类标签）+ `SubmitAsync(progress)` 上传或编辑（`ModWorkshopService.cs:47-78`、`ModWorkshopServiceWindows.cs:76-129`）。AI 披露会同步写入描述（`BuildAIDisclaimer`、`UpdateDescriptionDisclaimer` 用正则替换旧段落，`ModWorkshopService.cs:80-175`）。更新已有 mod 时先 `FetchUpdatedDescriptionAsync` 拉取原描述再重写披露段（`ModWorkshopServiceWindows.cs:131-225`）。
- 浏览/下载：`WorkshopCatalog` 每会话拉取全部页（`MaxPages=40`，约 4 页 × 50）后在本地过滤排序（`services/WorkshopCatalog.cs:27-46`）；`ModListingQuery` 提供排序（`RecentlyUpdated/MostSubscribed/Trending/TopRated/Newest/Name`）、更新时间、安装状态、AI 内容过滤（`services/ModListingQuery.cs:3-62`）；下载队列串行 subscribe/start/poll/install，取消或失败会退订（`WorkshopDownloadQueue.cs:53-68`）。**新下载的 Workshop mod 一律保存为禁用**，由玩家在 Mod Hub 手动启用；已加载 mod 被更新/退订则标记 `RestartRequired`（`ModDownloadService.cs:204-227`、`112-126`、`InstalledMod.cs:76-93`）。详见 `notes/implemented/feature/2026-12-17-workshop-mod-hub-with-disabled-downloads.md`。
- 查询过滤条件：只取 `ItemsReadyToUse` + `tag Mod | Unverified Mod`（`MatchAnyTag`）+ `WithoutTag ModLoader`，按趋势（`RankedByTrend().WithTrendDays(7)`）或发布时间排序（`ModWorkshopServiceWindows.cs:292-324`）；`FindSubscribedMods` 用 `WhereUserSubscribed` 分页拉取已安装且非下载中的订阅项（`:245-285`）。

### 9.10 确定性 / 快照 / 回放
不适用：NML 不参与宿主模拟或存档快照。可迁移的确定性实践是 UID 排序与 `deterministic: true` 编译（见 6.4/8.2 与 `ESSENCE.md` 精华 13）。

**取舍对照（版本与同步）**：NML 选择"编译环境签名自动失效 + 依赖只按 UID 匹配"来避免实现 semver 求解器；该做的自研取舍是：若插件生态需要版本约束，应把依赖从 `string[]` 升级为 `{uid, minVersion, maxVersion?}` 并在计划阶段校验（NML 的 `visitNode` 天然可扩展）；不要照抄的是"注释写着未实现、代码里靠约定"的隐式版本治理（`ModDeclare.cs:225`、`:235-239`）。

## 10. 表现层与交互/网络

- **UI 复用宿主预制体而非自绘**：`WindowCreator.CreateEmptyWindow` 实例化 `Resources.Load<ScrollWindow>("windows/empty")` 到 `CanvasMain.instance.transformWindows`，设置标题本地化键并注册进 `ScrollWindow._all_windows` 与 `AssetManager.window_library`（`general/WindowCreator.cs:25-59`）。`AbstractWindow<T>` 以静态 `Instance`/`WindowId` 管理单例，提供 `Init`/`OnFirstEnable`/`OnNormalEnable`/`OnNormalDisable` 生命周期与 `ContentTransform`/`BackgroundTransform`（`api/AbstractWindow.cs:10-105`）；`AbstractWideWindow<T>` 调整宽尺寸布局（`api/AbstractWideWindow.cs:10-35`）；`AbstractListWindow<T,TItem>` 提供带对象池的自动列表（`api/AbstractListWindow.cs:31-80`）；另有 `AutoLayoutWindow<T>`、`MultiTabWindow<T>`、布局组扩展（`general/ui/window/*`）。
- **Mod Hub 统一窗口**：`ModHubWindow` 在原生 `ScrollWindow` 上隐藏原始内容，挂入 `ModManagerPage`（已装 mod 管理）与 `ModBrowserPage`（Workshop 浏览），重建宿主 `WindowMetaTabButtonsContainer` 并添两个 `WindowMetaTab`（`ui/ModHubWindow.cs:10-68`）；入口按钮 `NML_ModsList` 由 `UIManager.init` 加到 `PowerTabNames.Main`（"main" Tab）第 22 位（`ui/UIManager.cs:21-25`、`general/PowerTabNames.cs:7`）。
- **Mod Hub 的列表与刷新模型**：`ModHubListPage<T,TItem>` 在 `OnNormalEnable` 时 `Frame.Activate` + `Refresh()` 并启动 `RestoreScroll` 协程（等一帧后 `Canvas.ForceUpdateCanvases` 再恢复 `verticalNormalizedPosition`，`ui/ModHubListPage.cs:51-56`、`:103-111`）；`ShowItems` 先记录当前滚动位置、`ClearList`、逐项 `AddItemToList` 并 `SetAsLastSibling`（对象池复用顺序与排序可能不同），再在可见时恢复滚动（`:67-85`）。`ModBrowserPage` 用 `needs_refresh` 合并 `Changed` 事件、在 `Update` 里至多重绘一次（`ui/ModBrowserPage.cs:34-42`、`:74`、`:129-141`）；底部状态条显示加载进度（按 `Items.Count / TotalCount` 计算 anchorMax，`:178-180`）、未完成下载数、页数上限提示（`:160-186`）。
- **管理页交互**：`ModManagerRow` 行内提供状态开关、信息、配置、重载（仅 `CanReload` 时显示）、删除（仅 `CanDelete` 时显示）按钮（`ui/prefabs/ModManagerRow.cs:56-74`）；点击已加载 mod 图标 8 次并停 3 秒打开 `ModUploadModeWindow`（`:113-130`）；`StatusTooltip` 根据状态给出操作提示，`MissingDependency` 列出缺失 UID，`Failed` 显示截断到 600 字符的 `FailReason`（`:132-153`）。`ModManagerPage` 工具栏含 Filter/Sort/SearchMode，底部 Enable All/Disable All/Open Mods Folder，以及可点击跳转仓库的版本行（`ui/ModManagerPage.cs:82-153`）。
- **配置与上传窗口**：`ModConfigureWindow` 的列表项按 `ConfigItemType` 切换四种布局区域，SELECT 选项按 `{Id}_{index}` 本地化 key 生成 2–3 列按钮并高亮选中项（`ui/ModConfigureWindow.cs:375-400`、`:515-585`）；`ModUploadWindow.ShowWindow` 填入 mod 图标/名称/作者/版本/描述与 SteamId，上传/更新由 `ModUploadModeWindow`、`AIDisclosureWindow`、`AIConfirmWindow` 配合完成（`ui/ModUploadWindow.cs:29-73`、`ui/UIManager.cs:12-19`）。
- **Tab 重建与补丁**：`TabManager` 通过硬编码层级路径 `CanvasBottom/BottomElements/BottomElementsMover/TabsButtons` 与 `.../Content/Power Tabs` 定位容器（`general/ui/tab/TabManager.cs:23-28`）；`_checkNewTabs` 每 1 秒比对子按钮数，用名称模糊清洗（`newtab/new_tab/tab/...`，`:45-48`、`111-131`）把外来 Tab 与按钮配对，再按 `shrink_coef=0.79`、`tab_count_each_line=14`、`default_tab_width=43`、`default_tab_height=18` 的指数收缩公式重排成多行（`:138-175`）。`CreateTab` 克隆 `Button_Other` 与 `PowersTab` 预制体，注册进 `AssetManager.power_tab_library`，清空按钮并重建邻接（`:202-267`）。`WrappedPowersTab` 以分组（`ButtonGroups`/`CustomRectGroups`）实现自动换行双列排布（`general/ui/tab/WrappedPowersTab.cs:97-199`），各原版 Tab 映射到分组名（如 `TabMain` 的 `world_info/rebuild/game_setting/others/custom`，`general/ui/tab/TabMain.cs:5-18`）。`ReconstructedVanillaTab.Init()` 在 `InitTab()` 后直接 `return;`（`ReconstructedVanillaTab.cs:20-23`），因此原先追踪并重排原版按钮的逻辑处于停用状态。
- **GodPower 按钮构造**：`PowerButtonCreator` 从宿主预制体 `world_laws`（窗口按钮/简单按钮）、`inspect`（GodPower）、`map_kings_leaders`（开关按钮）克隆并改 `PowerButtonType`（`Window`/`Library`/`Active`/`Special`），开关按钮维护 `PlayerConfig.dict`/`PlayerOptionData`、`AssetManager.options_library` 与 `PowerLibrary.disableAllOtherMapModes`（`general/PowerButtonCreator.cs:28-271`）。`GetTab` 先试旧层级路径，失败后在 `Resources.FindObjectsOfTypeAll<PowersTab>()` 中按名称查找，注释标明 "Fast path (valid up to 0.51.0)" 与 "Fallback (0.51.1+)"（`:278-298`）——这是宿主 UI 变更导致补丁易碎的直观证据。
- **输入适配**：`PCInputSystem`（命名空间 `NeoModLoader.AndroidCompatibilityModule.PCInputSystem`）在移动端用可编辑矩形虚拟按键 + `MouseSystem` 模拟 PC 输入，状态机 `KeyState{Pressed, Hold, LetGo, None}`，模式 `Mode{None, Editing, Mouse}`，配置持久化到 `PCInputConfig.json`（`services/PCInputSystem.cs:194-256`、`535-566`、`583`、`892-896`）。`MouseSystem.Update` 把 `Input.touches` 映射到左/右/中键（`FingerID` 绑定，手指移入 UI 窗口时不转发并重置滚轮），`LateUpdate` 推进 Pressed→Hold、LetGo→None（`:412-477`）；`MoveCamera.updateMobileCamera` 被 Prefix 拦截，在鼠标模式下禁用触摸相机移动（`:91-95`）。
- **音频**：`CustomAudioManager` 通过 FMOD Core（`RuntimeManager.StudioSystem.getCoreSystem`）建立 SFX/Music/UI 三个 ChannelGroup，接管宿主 `MusicBox.playSound`/`playDrawingSound`，在后缀中按 `SoundMode`（Basic/Stereo3D/Mono3D）设置位置/音量/循环，`RuntimeManager.Update` 中维护活跃通道（`utils/SoundUtils.cs:100-225`）；音量从 `PlayerConfig.getIntValue("volume_music/volume_sound_effects/volume_ui/volume_master_sound")/100f` 相乘得到（`:303-320`）。
- **网络**：仅 Steamworks（浏览/订阅/下载/上传/作者名/缩略图缓存），无多人同步、无回滚网络代码。`WorkshopThumbnails` 负责预览图下载与内存/磁盘缓存（`utils/WorkshopThumbnails.cs:40-105`、`:169-214`）；`WorkshopAuthorNames` 每批 8 个请求（`services/WorkshopAuthorNames.cs:14-59`）；`WorkshopItemStateCache` 5 秒缓存（`services/WorkshopItemStateCache.cs:8-37`）；上传走 `RSG.Promise` 回调（`ModWorkshopServiceWindows.cs:76-129`）。
- **外部安装入口**：启动参数可由 `ACmdModInstaller` 子类处理（`services/ExternalModInstallService.cs:7-26`、`utils/installers/GBModInstaller.cs`），把"游戏启动参数 → 安装 mod"做成可扩展点。

**取舍对照**：该做的是复用宿主 UI 框架（`ScrollWindow`、`WindowMetaTabButtonsContainer`、`SimpleButton` 风格、`TipButton`）让 NML 界面与游戏视觉一致；不要照抄的是用硬编码 Canvas 路径 + 名称模糊匹配定位 UI（`TabManager.cs:23-48`、`PowerButtonCreator.cs:282-296`）与按 8 次点击隐藏上传入口（`ModManagerRow.cs:113-130`）。代价：零美术成本、无侵入样式，但每次宿主 UI 改版都需要改路径/加回退分支，且隐藏入口对用户不可发现。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **清单驱动的两段式插件管线（发现 → 依赖计划 → 编译 → 资源 → 实例化 → 分阶段初始化）**
   - 为什么：把"找到插件"与"能否安全加载"解耦，失败可以精确定位到阶段并在 UI 显示 `FailReason`。
   - 落地要点：manifest schema（id/name/author/version/type/deps/optional/conflicts/icon）；统一 `ModState{DISABLED, LOADED, FAILED}`；每个阶段只做一件事并记录失败原因；参考 `WorldBoxMod.cs:107-212`、`ModCompileLoadService.cs:148-360`。
   - 适配代价：低。自研引擎若为 C# 可直接照搬结构；若为 C++/Rust 则用脚本/动态库加载流程复刻同样的阶段划分。
   - 锚点：`services/ModCompileLoadService.cs:148-360`、`WorldBoxMod.cs:107-212`。

2. **依赖图 + 事务式启用计划（Commit/Rollback + 状态快照）**
   - 为什么：启用一个 mod 可能连带启用依赖、触发冲突或编译失败；没有事务会留下半启用的脏状态和错误的禁用记录。
   - 落地要点：`ModDependencyGraph`（硬/可选边、`RebuildEdges` 全量重建）；三色 DFS 检测环与缺失/不兼容（`visitNode`）；`ModEnablePlan` 保存 `DesiredEnabledSnapshot`、`PlannedEnabledNodes`、`LoadOrder`（拓扑分层排序）；成功后写盘、失败回滚。
   - 锚点：`utils/ModDependencyUtils.cs:166-311`、`services/ModDepenSolveService.cs:144-259`、`services/ModEnablePlan.cs:5-20`。

3. **按拓扑阶段并行编译 + 内容/环境感知缓存**
   - 为什么：mod 间存在编译依赖（A 引用 B 的程序集），只能同层并行；每次启动全量重编太慢，缓存失效条件必须覆盖源码、依赖、平台、游戏版本与 NML 自身版本。
   - 落地要点：Kahn 分层 + 阶段栅栏 + `Parallel.ForEach`（DOP = CPU-1）；每层产物 `MetadataReference` 注入下一层；缓存键含 `dependencies`/`optional_dependencies`/`compile_environment`/`timestamp`/`compile_timestamp`；忽略 `.gitignore` 与构建目录。
   - 锚点：`ModCompileLoadService.cs:619-691`、`utils/ModInfoUtils.cs:715-790`、`ModCompileLoadService.cs:847-928`。
   - 适配代价：中（需引入 Roslyn 或等价脚本编译能力）。

4. **多阶段插件生命周期（OnLoad → Init → PostInit）与"特征 DAG"**
   - 为什么：mod 之间、mod 内部功能块之间都有"只依赖宿主"与"依赖其他插件"两类初始化，混在一起会迫使作者写脆弱的延迟逻辑。
   - 落地要点：`IMod`/`BasicMod<T>` 提供 `OnLoad` 钩子；`IStagedLoad` 由宿主在全局阶段栅栏后统一调用 `Init` 再 `PostInit`；用 `IModFeature` + `RequiredModFeatures`/`OptionalModFeatures` 做 mod 内功能块的拓扑排序与依赖合法性检查；异常隔离（单个特征/阶段失败不影响其他）。
   - 锚点：`api/IMod.cs:14-33`、`api/IStagedLoad.cs:1-17`、`api/ModFeatureManager.cs:175-304`。

5. **统一资源查找层 + 路径覆盖（资源虚拟文件系统）**
   - 为什么：可以让 mod 替换贴图/文本/音效而无需改游戏包；同时避免每个系统各自实现"先从 mod 目录找"。
   - 落地要点：自研引擎所有资源加载都走同一个 `Load(path)`；插件加载器维护 `path → object` 树并支持前缀/子路径覆盖、通配与 `..` 归一化；后加载的插件可覆盖前者；素材支持图集切分、文本、音频等类型分派。
   - 锚点：`utils/ResourcesPatch.cs:157-245`、`247-426`；`utils/SpriteLoadUtils.cs:44-80`。

6. **数据驱动资产 + 链接阶段 + 动态库监听**
   - 为什么：商业游戏内部大量"先反序列化、再按 ID 互相链接、再派生"的流程，mod 只需写数据即可新增生物/建筑/特质；但新增 ID 的引用解析必须晚于全部资产读入。
   - 落地要点：资产文件（JSON）→ 反序列化 → 入 `AssetLibrary` → `LinkAssets`（按类型分派 ID→对象、补布尔快捷标记、生成派生资产）→ 之后任何新加入库的资产由 `Library.add` 回调自动处理。
   - 锚点：`utils/AssetLinker.cs:20-131`、`133-714`；`general/game/extensions/AssetExtension.cs:18-64`。
   - 适配代价：中（取决于自研资产体系的 ID/引用设计）。

7. **诊断隔离与可观测性**
   - 为什么：第三方代码不可信；加载器不能因一个 mod 崩溃/抛异常而中断整条加载链。
   - 落地要点：每个 mod/特征/阶段 `try-catch` 记录 `FailReason` 与堆栈；并发日志队列回放到主线程；失败原因在 Mod Hub 行/详情页可见；加载结果有明确状态机（Enabled/Disabled/Failed/MissingDependency/UpdateAvailable/RestartRequired）。
   - 锚点：`ModCompileLoadService.cs:280-290`、`323-331`、`services/InstalledMod.cs:76-93`、`services/LogService.cs:42-68`。

### Should

8. **配置 Schema 与用户 State 分离 + 自动迁移**：默认配置提供 schema，用户配置只保存值；`MergeWith` 删除废弃项、保留用户值、支持类型变更转换；回调以 `"Type:Method"` 字符串声明可避免序列化委托。锚点 `api/ModConfig.cs:423-550`、`759-786`。代价低。
9. **可选依赖降级**：把可选依赖同时体现为编译引用、预处理符号（`#if DEP_UID`）与"失败后去掉重试"策略。锚点 `ModCompileLoadService.cs:809-844`、`978-989`。代价低。
10. **本地化覆写与语言切换回调**：统一 key/value 表（JSON/CSV），在语言变更/加载后重新叠加；自研引擎应提供 `OnLocaleChanged` 事件或可补丁的入口。锚点 `general/LM.cs:285-354`。代价低。
11. **插件数据命名空间化嵌入宿主存档**：`custom_data_string` 槽 + `{ModId, DataVersion}` 包装，避免每个 mod 私开存档文件，也便于迁移/清理。锚点 `general/game/extensions/DataExtension.cs:18-103`。代价低。
12. **开发模式热重载**：最少做"资源重载 + 回调"；进阶做方法级热修（IL 重发射/Detour）并明确告知限制（泛型、async、闭包、静态状态）。锚点 `services/ModReloadService.cs:16-78`、`utils/ModReloadUtils.cs:44-110`、`1070-1265`。代价高，需作为 v2 功能。
13. **确定性排序与可复现构建**：同层与图遍历全部按 UID 排序（`ModDependencyUtils.cs:254-300`、`ModDepenSolveService.cs:29-33`、`160`）；编译设置 `deterministic: true`。自研加载器应同样避免依赖目录枚举顺序。代价低。
14. **原生库加载约定**：`Native/{platform}/` + 可选 `order.json`，重复加载同一库不同路径直接报错防止冲突。锚点 `services/NativeLibraryManager.cs:127-222`。代价低。
15. **分发渠道与"新下载默认禁用"安全策略**：Workshop 新下载不自动运行，需用户确认启用；更新已加载 mod 标 `RestartRequired`。锚点 `services/ModDownloadService.cs:204-227`、`InstalledMod.cs:76-93`。代价中。
16. **日志主线程回放 + 对象池**：并发队列 + 每帧限额 + 对象池复用，避免跨线程触碰 Unity API。锚点 `services/LogService.cs:38-68`。代价低。
17. **缩略图/预览图的"受控缓存"**：并发信号量、内存上限、按 owner 引用保护可见项、FNV 稳定哈希做磁盘缓存键。锚点 `utils/WorkshopThumbnails.cs:18-34`、`:169-214`。代价中。

### Nice

18. **AI 生成内容披露**：manifest 字段 + 上传标签/描述/缩略图徽章 + 商店过滤（`ModDeclare.cs:330-359`、`ModWorkshopService.cs:131-175`、`ModListingQuery.cs:24-38`）。属于合规性设计。
19. **移动端 PC 输入模拟层**：以补丁拦截 `Input` 静态方法（`services/PCInputSystem.cs:11-183`）。仅在"PC 游戏移植移动端且不改源码"时有意义。
20. **Harmony 调试/剖析包装器**：`DebugService.Debugger<T>` 可批量给方法挂日志/计时/异常处理器，`HarmonyPatcher` 可逐类隔离补丁（`services/DebugService.cs:12-231`）。注意其中 `Transpiler` 构造参数被错赋为 `Postfix`（`:69`），迁移时修正。
21. **NCMS 兼容层**：若新引擎有前代加载器，可保留命名空间壳 + 源码语法检测 + 全局对象注入（`ncms_compatible_layer/NCMSCompatibleLayer.cs`）。代价中，长期维护成本高。
22. **命令行安装器接口**：`ACmdModInstaller.CheckInstall(param)` 允许从启动参数安装/更新 mod（`services/ExternalModInstallService.cs:17-25`）。

## 12. 避坑、失败教训与未竟之处

1. **对宿主 UI 层级/预制体名的硬编码极脆弱**：`TabManager` 写死 `CanvasBottom/BottomElements/...`（`TabManager.cs:23-28`）；`PowerButtonCreator.GetTab` 保存了两代路径的兼容分支（`PowerButtonCreator.cs:282-296`）；`WrappedPowersTab` 构造函数对找不到 Tab 的情况做空保护并注释"hierarchy changed in a newer WorldBox build"（`WrappedPowersTab.cs:34-40`）；`TabManager._checkNewTabs` 甚至用名字模糊匹配来识别新 Tab（`:45-48`、`111-131`）。**不要照抄**：自研引擎应提供语义化的 UI 注册表/节点 ID，插件通过 ID 而非路径/名字操作 UI。触发条件：宿主 UI 改版或另一个 mod 创建了命名不同的 Tab。代价：每次宿主更新都要加回退分支。
2. **依赖 publicized 程序集 + Harmony 意味着没有 ABI 契约**：任何私有字段改名都会让补丁在运行时静默失效或抛异常；代码中散布"up to 0.51.0 / 0.51.1+"之类的版本分支即为代价。自研引擎应把"扩展点"设计成公开、稳定、带版本号的接口，而不是鼓励补丁私有成员。
3. **不能卸载 mod 是结构性限制**：`InstalledMod.cs:80-84` 明确"无法卸载"，禁用只能下次启动生效；热重载又受限于 `[Hotfixable]` 非泛型非 async 方法。触发条件：用户想禁用已加载 mod 或替换文件。自研引擎若想支持运行期禁用/替换，必须从插件隔离边界（例如可卸载的脚本运行时或独立进程/AppDomain 式隔离）开始设计。
4. **启用/禁用语义分裂**：运行中启用会立即编译并加载，禁用却只落盘下次生效；加载失败会留下 `FAILED` 状态与半写入记录（靠 `clearModCompileTimestamp` 与删 dll 兜底，`ModCompileLoadService.cs:163-176`、`306-308`）。自研引擎应给出统一、可解释的插件状态机并暴露给 UI。
5. **全局静态状态与单例**：`WorldBoxMod.LoadedMods/AllRecognizedMods/Transform`、`TabManager.tab_entries`、`ModReloadUtils._replacement_detours`、`AssetExtensionInternal._states` 都是静态的，测试与多实例/热重载隔离困难；`ModInfoUtils.findAndPrepareMods` 中 `NCMSHere()` 恒为 `false`（`ModInfoUtils.cs:183-187`）。迁移时应用依赖注入/上下文对象替代静态服务定位器。
6. **自动提权与安全边界**：链接 BepInEx 插件需要 `cmd.exe` `runas` 执行 `mklink /D`（`ModInfoUtils.cs:293-348`、`utils/SystemUtils.cs:15-23`），缺 BepInEx 时会从 GitHub 下载并解压 BepInEx 5.4.22（`ModInfoUtils.cs:350-425`）；同时任何放入 mods 目录的源码都会被编译执行。自研引擎必须明确权限模型、签名/来源校验与沙箱（至少默认禁用未签名插件、限制文件系统/网络权限）。
7. **过时注释与死代码**：`ModDeclare.IncompatibleWith` 注释称未实现但实际在 `ModDepenSolveService.cs:202-224` 生效；`TargetGameBuild` 确实未用；`IUnloadable` 标记 `[Obsolete("...useless...")]`（`api/IUnloadable.cs:6`）；`ReconstructedVanillaTab.Init()` 提前 `return` 使后续追踪逻辑不可达（`ReconstructedVanillaTab.cs:20-23`）；`DebugService.Debugger<T>` 构造中 `Transpiler = new HarmonyMethod(Postfix)` 写错参数（`DebugService.cs:69`）；`ModDeclareExtensions.ParseVersion` 无调用者；`SmoothLoader`/publicized 程序集运行机制依赖宿主而不在本仓。阅读时不能只信注释。
8. **并发注意事项**：编译在 `Parallel.ForEach` 中进行，所有共享状态必须线程安全；日志不能直接调 `UnityEngine.Debug.Log`（需经队列回放）；源码注释也承认冷缓存会重复扫描（`ModInfoUtils.cs:774-776`）。触发条件：mod 数量多导致并行编译并发写同一缓存。
9. **文本与 UI 限制**：`ModInfoWindow` 把描述截到 8000 字符以避开 Unity `Text` 约 16k 上限（`ui/ModInfoWindow.cs:21-22`）；大量 UI 代码在运行时创建 GameObject、手动布局，注释含中文乱码（`api/AbstractWindow.cs:41` 等 GBK 残留），说明编码与维护卫生问题。
10. **游戏类型限制**：README 说明标准移动版是 IL2CPP 不能正常注入，只有 Mono 版可用（`README.md:42`、`README.cz.md` 同义），iOS 还需越狱/启用 JIT（`README.md:49-54`）。依赖 Mono 反射与 IL 重写决定了其无法覆盖 IL2CPP 宿主。
11. **TODO 未竟**：`AssetBundleUtils.cs:256`（按 manifest 顺序加载）、`ModInfoUtils.cs:484`（BepInEx 重复检测）、`ModInfoUtils.cs:570`（`AssemblyVersionAttribute` 读取异常现象未明）、README 路线图第 3/4 项（管理原版 Tab 按钮、Assembly-CSharp mod 支持）。
12. **崩溃/卡死风险点**：`AssetLinker.LinkAsset` 的 `Function.Invoke` 未 try-catch（`utils/AssetLinker.cs:104`），单个链接器抛异常会中断 `AddAssets` 循环并可能阻断后续 mod 资产入册；`AssetExtension.ForEach` 为每个泛型组合永久挂 Postfix 且不做去重卸载；`ModReloadUtils` 的静态 `_replacement_detours` 跨多次重载持有 `Detour` 引用（`utils/ModReloadUtils.cs:39`、`:68-74`）。
13. **发布流程风险**：`prepare_debug.sh`/`.ps1` 构建后直接覆盖 Steam 版游戏目录的 `StreamingAssets/Mods/NeoModLoader.dll`（`prepare_debug.sh:12-18`），适用于开发机但不适合 CI/发布流水线。

## 13. 关键源码导读路径

1. `WorldBoxMod.cs:68-212` — 入口 MonoBehaviour、`Start` 文件系统/程序集解包、`Update` 的 SmoothLoader 分阶段初始化全流程。
2. `WorldBoxMod.cs:227-376` — 目录创建、内嵌程序集与 `Assembly-CSharp-Publicized.dll` 解包、加载与清理遗留更新器。
3. `services/ModCompileLoadService.cs:148-360` — `loadMods`/`LoadMod`/`TryInitMod`/`PostInitMod`：类型发现、MonoBehaviour 实例化、NCMS 注入、异常隔离。
4. `services/ModCompileLoadService.cs:480-618` — 运行期编译并加载/启用、`loadInfoOfBepInExPlugins`。
5. `services/ModCompileLoadService.cs:619-691` — 拓扑阶段并行编译与结果汇总。
6. `services/ModCompileLoadService.cs:930-1107` — Roslyn 编译核心：引用组装、可选依赖符号、源码收集、NCMS 全局类注入、Emit 写盘。
7. `services/ModDepenSolveService.cs:21-135`、`144-259` — 启动/运行期启用计划、Commit/Rollback、三色 DFS 的环/冲突/缺失依赖检查、自动启用依赖。
8. `utils/ModDependencyUtils.cs:9-311` — 依赖节点/图、预处理符号规则、Kahn 分层排序。
9. `utils/ModInfoUtils.cs:142-268` — 压缩包解压、多目录 mod 发现（Mods/NativeMods/Workshop）。
10. `utils/ModInfoUtils.cs:482-579` — BepInEx 插件识别（扫描 AppDomain、读程序集元数据）。
11. `utils/ModInfoUtils.cs:29-70`、`680-790` — 编译记录初始化（旧禁用列表迁移）、保存、重编判定与时间戳扫描。
12. `api/ModDeclare.cs:15-138`、`330-413` — 清单枚举/反序列化/Workshop 路径识别/AI 字段/回写。
13. `api/BasicMod.cs:18-201` — `BasicMod<T>` 生命周期、配置加载、本地化目录、特征管理器接入。
14. `api/ModFeatureManager.cs:80-304` — 特征树→线性加载路径、依赖校验、异常隔离初始化。
15. `api/ModConfig.cs:345-550`、`759-934` — Schema/State 合并迁移、原子保存、配置项添加 API。
16. `utils/ResourcesPatch.cs:41-245`、`247-426` — `Resources.Load/LoadAll` 补丁与资源覆盖树（含精灵图集初始化）。
17. `utils/AssetLinker.cs:20-131`、`181-714` — 资产入册/链接分派机制与各类型链接器（Actor/Architecture/Trait/Kingdom/WorldBehaviour 等）。
18. `general/LM.cs:285-354` — 本地化叠加与 `LocalizedTextManager` 补丁。
19. `general/ui/tab/TabManager.cs:23-267` — Tab 容器硬编码定位、外来 Tab 发现、指数收缩多行布局与 `PowerTabController` 补丁。
20. `utils/ModReloadUtils.cs:44-110`、`1070-1265`、`1501-1747` — 热重载：Cecil 读旧程序集、方法体指纹、IL 重发射、MonoMod Detour。
21. `services/ModDownloadService.cs:58-227` 与 `services/WorkshopDownloadQueue.cs:69-120` — Workshop 下载/更新/退订、队列状态机与"新下载默认禁用"。
22. `services/ModWorkshopService.cs:47-175`、`services/ModWorkshopServiceWindows.cs:23-129` — 上传打包、AI 披露、Steamworks 调用。
23. `services/PCInputSystem.cs:11-183`、`360-566` — 移动端键鼠模拟补丁与虚拟按键状态机。
24. `utils/SoundUtils.cs:100-275` — 自定义音频库、FMOD Core 通道组与宿主音频方法接管。
25. `ncms_compatible_layer/NCMSCompatibleLayer.cs:17-131` — 注入式 NCMS 全局 `Mod` 类源码与兼容层初始化。
26. `services/ModListingQuery.cs:66-193`、`services/WorkshopCatalog.cs:32-186` — Workshop 本地过滤/排序与目录分页状态。
27. `utils/WorkshopThumbnails.cs:18-241` — 并发受限的缩略图下载、FNV 缓存键与 owner 感知的内存淘汰。
28. `ui/ModBrowserPage.cs:86-186`、`ui/prefabs/ModBrowserRow.cs:29-96` — Mod Hub 浏览页交互与行状态更新。
29. `ui/ModConfigureWindow.cs:302-340`、`:628-634` — 配置窗口的"修改记录 + 关闭时统一触发回调并保存"。
30. `services/ModHubSettings.cs:14-116` — Mod Hub 偏好与 `pending_downloads` 的持久化。

## 14. 局限与未验证项

- **未读部分**：`ui/` 下部分页面与预fab 实现细节（`ModUploadWindow.cs` 后半、`ModUploadModeWindow.cs`、`ModUploadingProgressWindow.cs`、`AIDisclosureWindow.cs`、`AIConfirmWindow.cs`、`ConfirmWindow.cs`、`InformationWindow.cs`、`ModInfoWindow.cs` 后半、`CategoryFilterPanel.cs`、`ModHubFrame.cs`、`ModHubToolbar.cs`、`ModInfoPanel.cs`）、`utils/HttpUtils.cs`、`utils/MobileStuff.cs`、`utils/BenchUtils.cs`、`utils/DelegateExtentions.cs`、`general/ui/window/*` 布局组细节、`api/ModConfigSelectOptionCodec.cs`、38 个语言包仅查了 `en.json` 键数（214）与前 40 键、`resources/assemblies` 与 `assembly-dependencies` 中的 DLL 为二进制未反编译（因此宿主内部实现如 `SmoothLoader`、`AssetManager` 泛型库、`Assembly-CSharp-Publicized` 的生成方式只能按引用面推断）。
- **推断项**（均已在正文标 `[推断]`/`[归纳]`）：`SmoothLoader` 是宿主加载界面任务队列；publicized 程序集在运行时的可见性放行机制；NML 由宿主"实验模式原生 mod 加载器"实例化为 MonoBehaviour；README 路线图已有部分落地；`UnityExplorerFix` 的动机；`WorldBehaviourAsset` 为世界级剧本注册。
- **文档与代码不一致**：`ModDeclare.IncompatibleWith` 与 `TargetGameBuild` 注释 "Not implemented yet"，前者实际已实现、后者仍未实现；README 所述"自动更新"相关文案已过时（代码中更新器被移除，仅删除遗留模块，`WorldBoxMod.cs:361-375`、`README.md:40`）；`ModWorkshopService` 标注 `[Experimental]`（`ModWorkshopService.cs:15`）但 Mod Hub 已作为主 UI 暴露；`README.cz.md:24-26` 仍写"一键安装(仅限Windows) 百度网盘链接"，而 `README.md` 无此条。
- **未验证项**：未运行、未编译、未在游戏内验证任何行为；未验证 Steamworks 上传/下载、BepInEx 自动安装、Linux/macOS/Android/iOS 路径分支的实际表现；未验证 `Assembly-CSharp-Publicized.dll` 与当前游戏版本的匹配性；未验证热重载对泛型/async/闭包的降级在目标 Mono 运行时确实按预期工作；无官方 API 稳定性承诺文档（仅 Gitbook 外链 `README.md:19`）。本报告所有结论均来自静态源码阅读。
- **证据强度说明**：报告中所有 `路径:行号` 均在 commit `b7f41407` 的 `repos/31-neomodloader/` 目录核对存在（详见 `APPENDIX.md` E 节 94 条锚点与 `READING_LOG.md`）；因仓库无测试工程，行为性结论（运行时可见性、Steam 调用、IL 重发射）依赖代码意图而非实测。
