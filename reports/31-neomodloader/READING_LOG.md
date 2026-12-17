# 31-neomodloader 逐文件精读台账（READING_LOG）

> 统计口径：`行数` 为 `wc -l` 结果；`阅读方式` 中"全文"表示用 Read/一次性输出覆盖全文件，"分段"表示分段读取覆盖主要逻辑但仍有未读行，"检索"表示仅按关键词定位。`关键锚点` 均为 `repos/31-neomodloader/` 下真实位置。commit `b7f41407`。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `WorldBoxMod.cs` | 377 | 全文 | 入口/启动 | ① 自身即宿主原生 mod（MonoBehaviour），`Start` 解包内嵌程序集、`Update` 等 `Config.game_loaded` 后按 SmoothLoader 分阶段初始化；② 首次任务内含资源/本地化/Tab/配置缓存初始化；③ 加载后仅在 `initialized_successfully` 后每帧检查新 Tab | `WorldBoxMod.cs:19`、`:68-85`、`:87-212`、`:227-376` |
| `services/ModCompileLoadService.cs` | 1212 | 全文 | 编译/加载/启用 | ① Roslyn 编译、拓扑阶段并行与三档失败降级（预编译/可选依赖/NCMS 注入）；② 类型筛选 `MonoBehaviour + IMod/[ModEntry]` 与 `Services/ModLoader` 挂载；③ 运行期启用事务与 BepInEx 虚拟 mod 登记 | `:148-360`、`:480-618`、`:619-691`、`:930-1107` |
| `services/ModDepenSolveService.cs` | 302 | 全文 | 依赖求解/启用计划 | ① 三色 DFS 检测环/互斥/缺失；② `ModEnablePlan` 快照 + Commit/Rollback；③ 自动启用被依赖节点并记录 `AutoEnabledNodes` | `:21-135`、`:144-259` |
| `services/ModEnablePlan.cs` | 20 | 全文 | 依赖求解 | 计划对象 6 组字段即事务状态 | `:5-20` |
| `utils/ModDependencyUtils.cs` | 312 | 全文 | 依赖图/排序 | ① 节点三边（硬/可选/反向）与 `RebuildEdges` 全量重建；② 预处理符号归一化规则；③ Kahn 拓扑分层 | `:9-202`、`:206-215`、`:247-311` |
| `utils/ModInfoUtils.cs` | 791 | 全文 | 发现/缓存/记录 | ① 三目录扫描 + 归档解压 + BepInEx 插件识别；② 编译缓存判定与环境签名比较；③ 旧禁用列表迁移、时间戳扫描含 `.gitignore` 与 NML 自身 mtime | `:29-70`、`:72-268`、`:482-579`、`:715-790` |
| `api/ModDeclare.cs` | 523 | 全文 | 数据模型/清单 | ① JSON 声明全字段（含 AI 披露、Workshop 路径识别）；② UID/依赖归一化；③ `TryGetDeclaration` 程序集→声明启发式匹配 | `:15-138`、`:178-269`、`:421-522` |
| `api/BasicMod.cs` | 201 | 全文 | Mod 基类/生命周期 | ① 泛型 CRTP 风格 `BasicMod<T>`；② `OnLoad→OnModLoad→InstantiateFeatures`；③ 持久配置 + `default_config.json` 合并 | `:18`、`:102-132`、`:154-171` |
| `api/IMod.cs` | 33 | 全文 | 契约 | 生命周期注释 `OnLoad → Awake → OnEnable → Start → Update` | `:10-33` |
| `api/IStagedLoad.cs` | 22 | 全文 | 契约 | Init/PostInit 分阶段语义（第 2、3 帧） | `:6-16` |
| `api/ModFeatureManager.cs` | 304 | 全文 | 特征系统 | ① 特征反射发现与无参构造；② 特征树→线性加载链；③ 依赖校验与异常隔离 | `:80-169`、`:175-216`、`:223-304` |
| `api/ModFeature.cs` | 52 | 全文 | 特征系统 | 特征基类与 `TryGetFeature/GetFeature/IsFeatureLoaded` 封装 | `:6-52` |
| `api/IModFeature.cs` | 32 | 全文 | 特征系统 | 特征接口与依赖列表契约 | `:6-32` |
| `api/ModFeatureRequirementList.cs` | 60 | 全文 | 特征系统 | `+` 重载与隐式转换便于声明依赖 | 全文 |
| `api/ModConfig.cs` | 934 | 全文 | 配置系统 | ① Schema/State 分离与 `MergeWith` 迁移；② 回调 `"Type:Method"` 反射调用与失败回滚；③ 原子保存与 5 类配置项构造 API | `:12-332`、`:345-550`、`:759-934` |
| `api/ModConfig.SchemaEntries.cs` | 130 | 全文 | 配置系统 | 5 个 schema 子类的默认值/夹取/元数据应用 | `:5-129` |
| `api/ModConfig.StateEntries.cs` | 45 | 全文 | 配置系统 | 5 个 state 子类与 `BoxedValue` | `:5-44` |
| `api/ModCompilationCache.cs` | 40 | 全文 | 编译缓存 | 缓存 6 字段与构造 | `:3-37` |
| `api/BepinexMod.cs` | 27 | 全文 | BepInEx 兼容 | 虚拟 mod 包装并保存 `MonoBehaviour` 组件 | `:7-27` |
| `api/VirtualMod.cs` | 32 | 全文 | 兼容 | 非 NML 加载 mod 的 `IMod` 空实现 | 全文 |
| `api/AttachedModComponent.cs` | 31 | 全文 | NCMS 兼容 | 为无 `IMod` 的 NCMS 入口提供声明载体 | 全文 |
| `api/AbstractWindow.cs` | 105 | 全文 | UI 框架 | 单例窗口、`CreateAndInit`、OnFirstEnable/OnNormalEnable 生命周期 | `:10-105` |
| `api/AbstractListWindow.cs` | 145 | 分段（1-80） | UI 框架 | 对象池列表 ItemMap 与增删逻辑 | `:31-80` |
| `utils/ModReloadUtils.cs` | 1764 | 全文 | 热重载 | ① Cecil 读取与身份表；② 方法体指纹与目标闭包；③ DynamicMethod 重发射 + 包装 + MonoMod Detour 及泛型/async/闭包降级 | `:44-110`、`:804-866`、`:1070-1265`、`:1329-1518` |
| `services/ModReloadService.cs` | 78 | 全文 | 热重载 | `HotfixMethods`/`ReloadMod`/资源与本地化重载 | `:16-78` |
| `utils/ResourcesPatch.cs` | 426 | 全文 | 资源覆盖 | ① `Resources.Load/LoadAll` Prefix/Postfix；② `ResourceTree` 路径树与 `direct_objects`；③ 文件类型分派与资源目录加载 | `:41-245`、`:247-426` |
| `utils/AssetLinker.cs` | 716 | 全文 | 资产系统 | ① 反射 `Link{TypeName}` 分派；② `AddToLibrary` 按库泛型字段匹配；③ 20+ 类资产链接逻辑（含文明建筑自动生成、僵尸派生） | `:20-131`、`:133-714` |
| `general/LM.cs` | 355 | 全文 | 本地化 | JSON/CSV 加载、`ApplyLocale` 覆写宿主字典、两个本地化补丁 | `:55-354` |
| `general/PowerButtonCreator.cs` | 320 | 全文 | UI/GodPower | 四种按钮克隆、开关按钮与 `PlayerConfig` 选项联动、`GetTab` 两代路径兼容 | `:28-271`、`:278-320` |
| `general/ui/tab/TabManager.cs` | 267 | 全文 | UI/Tab | 硬编码 Canvas 路径、`PowerTabController` 补丁、1 秒巡检、指数收缩布局、`CreateTab` | `:23-267` |
| `general/ui/tab/WrappedPowersTab.cs` | 290 | 全文 | UI/Tab | 分组按钮双行排布、占位避让、行对象复用、重建 `findNeighbours` | `:97-199` |
| `general/ui/tab/ReconstructedVanillaTab.cs` | 107 | 全文 | UI/Tab | `Init()` 在 `InitTab()` 后直接 `return;`，旧版追踪逻辑停用 | `:20-23` |
| `general/WindowCreator.cs` | 59 | 全文 | UI 窗口 | 克隆 `windows/empty`、注册 `ScrollWindow._all_windows` 与 `window_library` | `:25-59` |
| `general/ResourcesFinder.cs` | 67 | 全文 | 资源查找 | `FindResources/FindResource` 与按类型缓存 | `:16-67` |
| `general/RF.cs` | 257 | 全文 | 反射工具 | 三级委托缓存（方法/getter/setter）与静态字段读写 | `:29-257` |
| `general/OT.cs` | 53 | 全文 | UI 工具 | 文本创建与字体初始化 | `:12-52` |
| `services/PCInputSystem.cs` | 984 | 分段（1-490 部分） | 输入适配 | ① `Input.GetKey*` Prefix 拦截；② 触摸→虚拟按键 MouseSystem 状态机；③ 配置持久化与模式机 | `:11-183`、`:360-566` |
| `utils/SoundUtils.cs` | 323 | 全文 | 音频 | ① FMOD 三通道组初始化；② `MusicBox.playSound/playDrawingSound` 接管；③ `RuntimeManager.Update` 维护通道与音量、`MapBox.clearWorld` 清理 | `:100-225`、`:266-323` |
| `services/LogService.cs` | 222 | 全文 | 日志/并发 | 并发队列 + 对象池 + 每帧 32 条回放 | `:38-98`、`:103-146` |
| `services/DebugService.cs` | 231 | 全文 | 调试 | `Debugger<T>` 补丁包装（Transpiler 误赋 Postfix）与 `HarmonyPatcher` 选择性打补丁 | `:12-126`、`:69`、`:127-231` |
| `utils/SystemUtils.cs` | 118 | 全文 | 系统工具 | `CmdRunAs`（runas）、`BashRun`、`SearchFileRecursive`、`CopyDirectory` | `:15-118` |
| `utils/ReflectionHelper.cs` | 162 | 全文 | 反射底层 | 表达式树编译字段 getter/setter 与方法委托 | `:14-162` |
| `utils/HarmonyUtils.cs` | 103 | 全文 | 补丁辅助 | `FindCodeSnippet` 等 Transpiler 工具与 `HasPatches` | `:19-103` |
| `constants/Paths.cs` | 187 | 全文 | 路径 | 跨平台 `GamePath/ModsPath/NativeModsPath/CompiledModsPath`、忽略目录集 | `:19-185` |
| `constants/CoreConstants.cs` | 68 | 全文 | 常量 | AppID、Workshop ID、默认语言、分类标签 | `:11-68` |
| `constants/Others.cs` | 33 | 全文 | 常量/平台 | Harmony ID `wbom.nml`、`IsMobile`、`is_editor` | `:9-33` |
| `utils/GitIgnoreUtils.cs` | 215 | 分段（1-70） | 忽略规则 | 简化 `.gitignore` 解析并缓存（按文件 mtime 失效） | `:19-60` |
| `utils/SpriteLoadUtils.cs` | 268 | 全文 | 资源/图片 | 三分支加载：`.meta` YAML / `sprites.json` / 整图 | `:68-266` |
| `utils/AssetBundleUtils.cs` | 273 | 全文 | 资源/AB | `WrappedAssetBundle` 路径树与按前缀加载；`LoadFromFolder` 跳过 manifest（TODO） | `:10-273` |
| `utils/WorkshopThumbnails.cs` | 241 | 全文 | 网络/缓存 | 并发 4、512 张上限、2MB 限制、FNV-1a 键、磁盘 `.img` 缓存、owner 引用与 Trim | `:18-241` |
| `utils/SerializableAsset.cs` | 102 | 全文 | 资产序列化 | 反射遍历字段，委托转字符串再 `AsDelegate` 反序列化 | `:8-102` |
| `utils/PriorityQueue.cs` | 142 | 全文 | 数据结构 | 二叉堆（初始容量 8、倍增扩容、SiftUp/Down） | `:9-142` |
| `utils/Collections/HashList.cs` | 192 | 全文 | 数据结构 | List + HashSet 双结构，O(1) Contains、保序 | `:7-192` |
| `utils/InternalResourcesGetter.cs` | 167 | 分段（1-60） | 内嵌资源 | 读取内嵌图片/commit、缓存 | `:11-60` |
| `utils/OtherUtils.cs` | 81 | 全文 | 工具 | 栈回溯与 `CalledBy` 调用栈检查 | 全文 |
| `services/ModListingQuery.cs` | 193 | 全文 | Workshop 查询 | 本地过滤/搜索/排序（趋势排名回退订阅数） | `:66-193` |
| `services/WorkshopCatalog.cs` | 186 | 全文 | Workshop 查询 | `MaxPages=40`、`generation` 令牌、逐页通知、去重与过滤自身 | `:32-186` |
| `services/WorkshopDownloadQueue.cs` | 301 | 全文 | Workshop 下载 | 串行状态机、超时/停滞判定、整百分比进度、失败退订 | `:31-301` |
| `services/ModDownloadService.cs` | 228 | 全文 | Workshop 安装 | 新下载默认禁用、已加载更新需重启、待下载持久化、BBCode 清洗 | `:17-228` |
| `services/InstalledMod.cs` | 139 | 全文 | Mod 管理 | 状态推导（RestartRequired 等）、来源识别、Workshop ID 提取 | `:41-139` |
| `services/InstalledModQuery.cs` | 91 | 全文 | Mod 管理 | 已装 mod 过滤/搜索/排序 | 全文 |
| `services/ModListing.cs` | 105 | 全文 | Workshop 模型 | `ModListing`/`WorkshopItemState`/AI 内容枚举 | `:8-105` |
| `services/ModHubSettings.cs` | 116 | 全文 | 设置 | `mod_hub_settings.json` 字段与读写容错 | `:14-116` |
| `services/ModManagerService.cs` | 223 | 全文 | Mod 管理 | 快照描述、Toggle、EnableAll/DisableAll、热重载门控（`Config.isEditor`）、删除边界 | `:26-223` |
| `services/ModWorkshopService.cs` | 382 | 全文 | Workshop 上传 | 上传打包、AI 披露描述与徽章合成、缩略图合成 | `:26-382` |
| `services/ModWorkshopServiceWindows.cs` | 376 | 全文 | Workshop 平台 | Steamworks 查询/上传/编辑/物品状态/作者名/描述；`DownloadAmount` 进度 | `:76-376` |
| `services/ModWorkshopServiceUnix.cs` | 376 | 分段（1-130） | Workshop 平台 | Unix 版上传/编辑骨架与 Win 对称 | `:18-130` |
| `services/WorkshopItemStateCache.cs` | 37 | 全文 | Workshop 缓存 | 5 秒短缓存 | `:8-37` |
| `services/WorkshopAuthorNames.cs` | 63 | 全文 | Workshop 作者名 | 8 个一批请求、会话缓存、批间事件 | `:14-63` |
| `services/WorkshopTags.cs` | 22 | 全文 | Workshop 标签 | `Mod`/`Unverified Mod`/`Mod Loader` | 全文 |
| `services/IPlatformSpecificModWorkshopService.cs` | 38 | 全文 | Workshop 抽象 | 平台后端接口 | 全文 |
| `services/NativeLibraryManager.cs` | 223 | 全文 | 原生库 | 跨平台 `dlopen/LoadLibraryW`、`order.json`、重复路径拒绝 | `:71-223` |
| `services/ExternalModInstallService.cs` | 26 | 全文 | 启动参数 | 反射实例化 `ACmdModInstaller` 处理命令行参数 | `:7-26` |
| `utils/installers/ACmdModInstaller.cs` | 5 | 全文 | 启动参数 | 安装器抽象 | 全文 |
| `utils/instpredictors/BaseInstPredictor.cs` | 86 | 分段（1-60） | 补丁辅助 | IL 指令预测器基类与等价 OpCode 映射 | `:6-60` |
| `ncms_compatible_layer/NCMSCompatibleLayer.cs` | 133 | 全文 | NCMS 兼容 | 注入全局 `Mod` 源码、`IsNCMSMod` 语法树检测、NCMS mod 列表填充 | `:17-131` |
| `ui/ModHubWindow.cs` | 68 | 全文 | UI/Mod Hub | 原生 `ScrollWindow` 上重建双页签 | `:10-68` |
| `ui/ModHubListPage.cs` | 112 | 全文 | UI/Mod Hub | 对象池列表与滚动位置恢复协程 | `:14-112` |
| `ui/ModManagerPage.cs` | 178 | 全文 | UI/Mod Hub | 刷新、工具栏筛选/排序、启用全部/禁用全部、版本行 | `:17-178` |
| `ui/ModBrowserPage.cs` | 347 | 全文 | UI/Mod Hub | 首次加载、合并刷新、安全提示确认、进度条、UpdateAll/Cancel | `:34-346` |
| `ui/ModConfigureWindow.cs` | 661 | 分段（1-50、200-661） | UI/配置 | 对象池网格；修改项记录后 `OnNormalDisable` 统一应用并保存；SELECT 按钮网格 | `:302-340`、`:515-585`、`:628-634` |
| `ui/ModInfoWindow.cs` | 157 | 分段（1-60） | UI/信息 | 描述截断 8000 字符；详情页结构 | `:21-22`、`:29-60` |
| `ui/ModUploadWindow.cs` | 481 | 分段（1-180） | UI/上传 | 上传/更新窗口构建；SteamId 编辑并回写 `mod.json` | `:29-73`、`:134-145` |
| `ui/UIManager.cs` | 27 | 全文 | UI/入口 | 创建全部窗口并挂载 `NML_ModsList` 按钮 | `:9-26` |
| `ui/prefabs/ModManagerRow.cs` | 222 | 全文 | UI/行 | 管理行交互、8 次点击延迟 3 秒触发上传、状态提示、错误截断 600 | `:21-222` |
| `ui/prefabs/ModBrowserRow.cs` | 177 | 全文 | UI/行 | 浏览行状态/下载取消按钮、缩略图请求与所有者校验、年龄文案 | `:20-177` |
| `ui/prefabs/ModHubRow.cs` | 94 | 全文 | UI/行 | 共享卡片布局（Icon/Title/Controls 序列化字段） | `:13-94` |
| `api/features/ModAssetFeature.cs` | 29 | 全文 | 特征/资产 | 自动按 `AssetLibrary<TAsset>` 入册 | `:5-29` |
| `api/features/ModGodPowerButtonFeature.cs` | 29 | 全文 | 特征/按钮 | GodPower 按钮特征组合 | `:10-29` |
| `api/features/ModWindowButtonFeature.cs` | 39 | 全文 | 特征/按钮 | 窗口按钮特征组合 | `:11-39` |
| `general/game/extensions/AssetExtension.cs` | 70 | 全文 | 宿主扩展 | `AssetLibrary<T>.add` Postfix 使 `ForEach` 覆盖后续资产 | `:18-70` |
| `general/game/extensions/DataExtension.cs` | 150 | 全文 | 宿主扩展 | `BaseSystemData.custom_data_string` 存 `{ModId,DataVersion,Data}` JSON | `:8-150` |
| `api/attributes/HotfixableAttribute.cs` | 8 | 全文 | 特性 | `[Hotfixable]` 标记 | 全文 |
| `general/ui/window/MultiTabWindow.cs` | 180 | 分段（1-120） | UI 框架 | 多 Tab 窗口骨架构建 | `:13-120` |
| `README.md` / `README.cz.md` | 113 / 84 | 全文 | 文档 | 安装方式（实验模式）、Mono 限制、路线图 | `README.md:35-42`、`:105-112` |
| `NeoModLoader.csproj` | 245 | 全文 | 构建 | net48/LangVersion 14、内嵌资源清单、强签名、extern alias | `:4-23`、`:48-55`、`:136-218` |
| `resources/locales/en.json` | — | 检索 | 本地化 | 214 个键，覆盖 Mod Hub/上传/AI 披露/错误提示 | `resources/locales/en.json` |
| `.github/workflows/build.yml`、`before_build.*`、`prepare_debug.*` | — | 全文 | 构建/发布 | Windows CI 构建；构建前写 commit；构建后复制到游戏 Mods 目录 | `build.yml:1-32`、`before_build.sh:3`、`prepare_debug.sh:12-18` |
| `resources/assemblies/*`、`assembly-dependencies/*` | 二进制 | 未反编译 | 依赖 | 目录清单与文件大小统计（22MB + 8.2MB），具体类型签名未检查 | `NeoModLoader.csproj:136-218` |

## 精读统计

- 本台账登记 **99 行**（含 C# 源码、文档、构建脚本与资源行），其中 C# 源文件 **94 个**：`阅读方式=全文` **84 个**，`分段` **10 个**（`PCInputSystem`、`ModWorkshopServiceUnix`、`GitIgnoreUtils`、`InternalResourcesGetter`、`AbstractListWindow`、`BaseInstPredictor`、`ModConfigureWindow`、`ModInfoWindow`、`ModUploadWindow`、`MultiTabWindow`；其中 `ModConfigureWindow`、`ModInfoWindow`、`ModUploadWindow`、`PCInputSystem` 为大文件，核心函数均已读到）。另有文档/构建/资源行 5 行。
- 重点精读（全文覆盖且构成报告主证据链）的核心文件（≥20）：`WorldBoxMod.cs`、`services/ModCompileLoadService.cs`、`services/ModDepenSolveService.cs`、`services/ModEnablePlan.cs`、`utils/ModDependencyUtils.cs`、`utils/ModInfoUtils.cs`、`api/ModDeclare.cs`、`api/BasicMod.cs`、`api/ModFeatureManager.cs`、`api/ModConfig.cs`、`utils/ModReloadUtils.cs`、`services/ModReloadService.cs`、`utils/ResourcesPatch.cs`、`utils/AssetLinker.cs`、`general/LM.cs`、`general/ui/tab/TabManager.cs`、`general/ui/tab/WrappedPowersTab.cs`、`general/PowerButtonCreator.cs`、`utils/SoundUtils.cs`、`services/ModWorkshopService.cs`、`services/ModWorkshopServiceWindows.cs`、`services/WorkshopCatalog.cs`、`services/WorkshopDownloadQueue.cs`、`services/ModDownloadService.cs`、`services/ModManagerService.cs`、`services/WorkshopThumbnails.cs`（`utils/WorkshopThumbnails.cs`）、`ui/ModBrowserPage.cs`、`ui/ModConfigureWindow.cs`、`ui/ModManagerRow.cs`、`services/PCInputSystem.cs`（大部分）、`ncms_compatible_layer/NCMSCompatibleLayer.cs`。合计 **30+ 个核心文件**。

## 未读文件与原因

1. **构建期二进制 DLL**（`resources/assemblies/*.dll`、`assembly-dependencies/*.dll`）：未反编译，仅通过引用面与字符串确认用途；宿主 `Assembly-CSharp` 内部实现（如 `SmoothLoader`、`AssetManager` 泛型库实现、`PowersTab.showTab`）不在仓库源码内。
2. **UI 细节文件**：`ui/AIDisclosureWindow.cs`、`ui/AIConfirmWindow.cs`、`ui/ConfirmWindow.cs`、`ui/InformationWindow.cs`、`ui/ModUploadModeWindow.cs`、`ui/ModUploadingProgressWindow.cs`、`ui/prefabs/CategoryFilterPanel.cs`、`ui/prefabs/ModHubFrame.cs`、`ui/prefabs/ModHubToolbar.cs`、`ui/prefabs/ModInfoPanel.cs`、`ui/ModHubListPage.cs` 基类细节（已读）、`general/ui/prefabs/*`（`APrefab/SimpleButton/SimpleStatBar/SliderBar/SwitchButton/TextInput` 仅读 `SimpleButton` 前 50 行）、`general/ui/window/*`（`AutoLayoutGroup/AutoLayoutElement/AutoLayoutWindow/SingleAutoLayoutWindow/layout/*` 仅读 `AutoLayoutWindow` 前 50 行与 `MultiTabWindow` 前 120 行）。原因是这些是 NML 自身 UI 的纯实现细节，不改变对扩展机制与宿主耦合的判断；仅在报告 10 章引用其模式与行号。
3. **工具/小文件**：`utils/BenchUtils.cs`、`utils/HttpUtils.cs`、`utils/MobileStuff.cs`、`utils/DelegateExtentions.cs`、`utils/InternalResourcesGetter.cs`（60 行后）、`utils/installers/GBModInstaller.cs`、`utils/instpredictors/`（仅 `BaseInstPredictor` 前 60 行）、`services/ModWorkshopServiceUnix.cs`（130 行后）、`api/AbstractWideWindow.cs`（仅前 40 行）、`api/AbstractListWindow.cs`（80 行后）、`api/exceptions/*`（仅按文件名确认）、`general/ui/tab/TabBombs/TabCreatures/TabDrawing/TabKingdoms/TabNature.cs`（仅确认继承 `ReconstructedVanillaTab` 与分组常量）、`general/ui/tab/TabManager` 已全文。
4. **locale 其他 37 个语言文件**：仅确认存在与 `en.json` 214 个键，未逐条比对翻译质量。
5. **未运行仓库脚本/未编译/未进入游戏**：所有结论为静态阅读；`prepare_debug.*`、CI 与游戏内行为未验证。
