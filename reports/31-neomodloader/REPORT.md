# 31-neomodloader 深度调研报告：WorldBox NeoModLoader

## 0. 元信息与仓库速览

- 项目 / 仓库：WorldBox NeoModLoader（简称 NML） / https://github.com/WorldBoxOpenMods/ModLoader / 本地路径 `repos/31-neomodloader`
- commit：`b7f41407ebf30080ccc17cd2c722a3ebdd254a6e`（提交时间 2026-12-12T08:58:42+08:00；仓库内嵌 `resources/commit` 为构建时由 `before_build.sh`/`before_build.ps1` 写入的 `git rev-parse HEAD`，当前内容 `17c7aa59e67d7b8eecf451070fe3efc09a0a0532`，与 HEAD 不同，说明内嵌值来自更早一次构建；`resources/commit` 在运行时由 `InternalResourcesGetter.GetCommit()` 读出并写到 `NML/commit`，`WorldBoxMod.cs:84`、`:359`）
- 许可证：MIT（`LICENSE:1-3`，Copyright 2023 WorldBoxOpenMods）
- 构建信息：`NeoModLoader.csproj:4-17` 目标框架 `net48`、`LangVersion 14`、`AllowUnsafeBlocks=true`、`Version 1.2.1.1`、DebugType portable；Release 配置以 `wbopenmods.snk` 强签名（`:20-23`）；`global.json:3-5` 要求 .NET SDK 10.0.100（`rollForward: latestFeature`）；CI 为 `.github/workflows/build.yml`（windows-2025 上 `dotnet restore` + `dotnet build`，上传 `bin\Debug\net48\NeoModLoader.*`）；构建前脚本 `before_build.sh`/`before_build.ps1` 只写 `resources/commit`，构建后 `prepare_debug.ps1/.sh` 把产物复制到 Steam 版 WorldBox 的 `StreamingAssets/Mods`（`prepare_debug.sh:12-18`）。`NeoModLoader.csproj:136-218` 把 0Harmony、Mono.Cecil(+Pdb)、MonoMod.RuntimeDetour/Utils、Roslyn（Microsoft.CodeAnalysis.CSharp）、YamlDotNet、Steamworks（Win64/Posix 各用 extern alias）、`Assembly-CSharp-Publicized.dll`、locale JSON 与图标全部作为 `EmbeddedResource` 打进单个 DLL。
- 规模（排除 `.git`）：283 个文件，其中 170 个 `.cs`、47 个 `.dll`、39 个 `.json`（含 38 个 locale）、14 个 `.png`、2 个 `.md`。C# 代码共 25,662 行；`resources/assemblies` 约 22 MB、`assembly-dependencies` 约 8.2 MB，DLL 占仓库体积绝大部分。核心目录代码量：`utils` 21 文件/6,471 行、`services` 25 文件/6,174 行、`ui` 14 文件/3,346 行、`api` 28 文件/2,951 行、`general`（含子目录）约 3,800 行、`ncms_compatible_layer` 约 1,300 行；根目录 `WorldBoxMod.cs` 377 行。无独立测试工程。
- 维护状态：活跃。最近提交在 2026-12；代码中包含大量近期特性（Mod Hub 统一窗口、AI 内容披露与缩略图徽章合成、Workshop 下载队列、运行时编译缓存、IL 级热重载、公共化程序集引用、PC 输入模拟）。README 的 "Future roadmap"（`README.md:105-112`）列 4 项：自动布局窗口、多平台一键安装、管理原版 tab 按钮、Assembly-CSharp mod 支持；其中前两项已有部分落地实现（`ui/ModHubWindow.cs`、`services/ModDownloadService.cs`），后两项仍未完成 [归纳]。
- 一句话定位：面向商业游戏 WorldBox（Unity + Mono，Steam AppID 1206560，`constants/CoreConstants.cs:41`）的社区 Mod 加载器与开发生态工具链，继承并替代 NCMS（`README.md:18`），在**不修改宿主源码**的前提下，提供运行时 C# 编译、依赖求解与启用计划、资源/本地化/资产覆盖、UI 与 GodPower 扩展、Steam Workshop 浏览/下载/上传、开发者热重载以及 NCMS 兼容层。

### 0.1 关键常量与参数总表

| 常量 / 参数 | 值 | 源码锚点 | 作用 |
|---|---|---|---|
| Harmony 补丁 ID | `"wbom.nml"` | `constants/Others.cs:9` | NML 自身全部 Harmony 补丁的命名空间，便于与其他 mod 隔离/卸载定位 |
| WorldBox Steam AppID | `1206560` | `constants/CoreConstants.cs:41` | 定位 Workshop 内容目录 `workshop/content/1206560/<id>` 与 mod.json 路径识别 |
| NML 自身 Workshop ID | `3080294469` | `constants/CoreConstants.cs:36` | 上传 NML 自身更新；Workshop 列表过滤自身（`WorkshopCatalog.cs:176`） |
| 默认语言 | `"en"` | `constants/CoreConstants.cs:46` | `LM.ApplyLocale` 的兜底语言 |
| 分类标签集 | `Gameplay/Traits/Civilizations/Items/Creatures/Buildings/Visuals/UI & QoL/Worldgen/Library / API` | `constants/CoreConstants.cs:56-68` | 上传标签与 Browse 分类过滤 |
| NML 版本 | `1.2.1.1` | `NeoModLoader.csproj:13-15` | 程序集版本/文件版本 |
| 清单文件名 | `mod.json` | `constants/Paths.cs:104` | 每个 mod 的强制声明文件 |
| 默认配置文件 | `default_config.json` | `constants/Paths.cs:109` | `BasicMod<T>` 用它做配置 schema 与默认值 |
| 资源目录名 | `GameResources`（编辑器 `Resources`）、`GameResourcesReplace`、`AssetBundles`、`Native` | `constants/Paths.cs:114-128` | mod 内容布局约定 |
| 编译忽略目录 | `bin, obj, Properties, packages, packages.config, packages-lock.json, packages-lock.xml, GameResources, GameResourcesReplace, AssetBundles` | `constants/Paths.cs:153-157` | 源码收集与时间戳扫描排除项 |
| 编译并行度 | `Math.Min(stage.Count, Math.Max(1, Environment.ProcessorCount - 1))` | `ModCompileLoadService.cs:639` | 阶段内并行编译上限 |
| 默认 source 限制 | `.cs` 且文件名不以 `.` 开头、目录不以 `.` 开头且不在忽略表、不被 mod `.gitignore` 忽略 | `ModCompileLoadService.cs:993-997` | 参与编译的文件集合 |
| 新 Tab 检查周期 | `1` 秒（`check_new_tabs_interval`） | `general/ui/tab/TabManager.cs:15` | `_checkNewTabs` 的 Timer |
| Tab 布局常量 | `14` 列/行、`shrink_coef=0.79`、宽 `43`、高 `18`、图标 `33×11`、基准 y `2.0082` | `general/ui/tab/TabManager.cs:14-21` | 多行 Tab 的指数收缩布局 |
| WrappedPowersTab 常量 | `space=4`、`tab_start_x=87.4`、`assumed_button_size=32`、`available_y={18,-18}` | `general/ui/tab/WrappedPowersTab.cs:9-16` | 分组按钮双行自动排布 |
| 下载轮询参数 | `PollInterval=250ms`、`StallTimeout=90s`、`IdleTimeout=15s` | `services/WorkshopDownloadQueue.cs:100-110` | Steam 下载进度轮询与停滞判定 |
| 目录分页上限 | `MaxPages=40` | `services/WorkshopCatalog.cs:34` | 单次会话最多拉取页数（每页约 50 条） |
| 缩略图缓存参数 | 并发 `4`、内存上限 `512` 张、单图 ≤ `2 MB`、请求 `128×128`、`HttpClient` 超时 `15s` | `utils/WorkshopThumbnails.cs:18-24`、`:134` | Workshop 预览图下载与缓存 |
| 并发日志参数 | 对象池 `100`、每帧最多回放 `32` 条 | `services/LogService.cs:40`、`:47` | 后台线程日志回放到 Unity 主线程 |
| 描述文本上限 | `8000` 字符 | `ui/ModInfoWindow.cs:21-22` | 规避 Unity `Text` 约 16k 字符限制 |
| 行 UI 常量 | 图标点击 `8` 次触发隐藏、原因文本截断 `600` | `ui/prefabs/ModManagerRow.cs:23-24` | 上传入口入口的隐藏触发与错误原因显示 |
| BepInEx 自动安装版本 | `5.4.22`（win x64 / unix zip） | `utils/ModInfoUtils.cs:354-363` | 发现 BepInEx 插件但本机无 BepInEx 时下载 |
| 时间筛选天数 | 7 / 30 / 90 / 365 | `services/ModListingQuery.cs:128-135` | `UpdatedWithin` 过滤 |

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

WorldBox 本体是闭源 Unity 游戏，官方只提供"实验模式"：把 DLL 放进 `StreamingAssets/mods` 后由游戏原生加载器 memload（`README.md:35-38`）。NML 在 README 中明确定位为 NCMS 的继任者（`README.md:18`、`README.cz.md:14`），其工程目标可归纳为：

1. **免编译安装**：mod 作者只需在 `mod.json` 旁放 `.cs` 源码，加载器用 Roslyn 在游戏内编译（`services/ModCompileLoadService.cs:452-473`、`:1051-1071`）。
2. **依赖与兼容性治理**：声明的 `Dependencies` / `OptionalDependencies` / `IncompatibleWith` 形成图，编译顺序、启用顺序、冲突检测与回滚集中处理（`services/ModDepenSolveService.cs`、`utils/ModDependencyUtils.cs`）。
3. **对宿主能力的统一封装**：资源替换、本地化、资产表（Actor/Kingdom/SubspeciesTrait 等）、UI 窗口与 GodPower 按钮、音效、反射与表达式树缓存（`api/`、`general/`、`utils/`）。
4. **跨平台与发行**：Windows/Linux/macOS/Android/iOS 的路径与原生库适配，Steam Workshop 作为分发与更新渠道。
5. **开发者体验**：热重载（Mono.Cecil + MonoMod Detour）、调试与剖析包装器、失败原因回显。
6. **向后兼容**：NCMS 旧 mod 可通过兼容层直接编译运行（`ncms_compatible_layer/NCMSCompatibleLayer.cs`）。

### 1.2 顶层模块图

```
                       WorldBox (Assembly-CSharp, Mono, Steam AppID 1206560)
                                     ▲  (publicized 引用 + Harmony/MonoMod 补丁 + Unity 生命周期)
                                     │
┌────────────────────────────── WorldBoxMod.cs (MonoBehaviour, 入口) ─────────────────────────────┐
│ Start(): 环境/路径/解包内嵌程序集   Update(): 首次 game_loaded 后按 SmoothLoader 分阶段初始化      │
└───────┬───────────────────────────────┬───────────────────────────────┬─────────────────────────┘
        │                               │                               │
        ▼                               ▼                               ▼
  services/ (流程编排)            api/ (对 mod 开发者的公开契约)     general/ & utils/ (能力库)
  ├ ModCompileLoadService        ├ ModDeclare / IMod / BasicMod<T>   ├ LM (本地化+补丁)
  ├ ModDepenSolveService         ├ ModConfig (配置 schema/state)     ├ TabManager/WrappedPowersTab
  ├ ModInfoUtils                 ├ IModFeature / ModFeatureManager   ├ PowerButtonCreator/WindowCreator
  ├ ModManagerService            ├ features/* (资产/按钮/窗口特征)    ├ ResourcesPatch/AssetLinker
  ├ ModReloadService             ├ IStagedLoad / IReloadable / ...   ├ RF/ReflectionHelper
  ├ ModWorkshopService(+Win/Unix)├ attributes/ (hotfixable/exp)      ├ SoundUtils(CustomAudioManager)
  ├ ModDownloadService/Queue     └ AbstractWindow / AbstractListWindow├ AssetBundleUtils/SpriteLoadUtils
  ├ NativeLibraryManager                                              ├ GitIgnoreUtils/SystemUtils
  ├ PCInputSystem (移动端键鼠模拟)                                     └ ncms_compatible_layer/ (NCMS 兼容壳)
  ├ DebugService / LogService
  └ ExternalModInstallService
        │
        ▼
  ui/ (Mod Hub、管理页、配置页、上传页、信息页等)
```

### 1.3 目录职责表

| 目录 | 职责 | 代表文件与锚点 |
|---|---|---|
| 根 | 加载器入口与全部注册表 | `WorldBoxMod.cs:19-377` |
| `api/` | 公开 API：声明、mod 基类、窗口、配置、特征、接口与特性 | `ModDeclare.cs`、`BasicMod.cs`、`ModConfig.cs`、`ModFeatureManager.cs` |
| `api/features/` | 面向"声明式资产/按钮/窗口"的特征类（6 个文件） | `ModGodPowerButtonFeature.cs:10-29`、`ModAssetFeature.cs:5-27` |
| `constants/` | 路径、核心常量、平台判断 | `Paths.cs`、`CoreConstants.cs`、`Others.cs` |
| `general/` | 通用工具与 UI 重建（本地化、Tab、按钮、窗口、资源查找） | `LM.cs`、`PowerButtonCreator.cs`、`WindowCreator.cs`、`ui/tab/*` |
| `general/game/extensions/` | 宿主数据的扩展方法（资产库遍历、存档自定义数据） | `DataExtension.cs:8-150`、`AssetExtension.cs:18-64` |
| `services/` | 发现、编译、依赖、启用、下载、上传、热重载、输入、原生库、日志、调试 | `ModCompileLoadService.cs`、`ModDepenSolveService.cs`、`ModDownloadService.cs` |
| `ui/`、`ui/prefabs/` | NML 自有窗口页面与预制体（Mod Hub、配置、上传、确认、信息） | `ModHubWindow.cs:10-68`、`ModManagerPage.cs:17-100`、`ModConfigureWindow.cs:13-49` |
| `utils/` | 资源补丁、资产链接、反射、忽略规则、音效、精灵/AssetBundle、集合、热重载核心 | `ModReloadUtils.cs`、`ResourcesPatch.cs`、`AssetLinker.cs`、`WorkshopThumbnails.cs` |
| `ncms_compatible_layer/` | 用同名命名空间/类型"伪装"旧 NCMS API，编译期注入全局 `Mod` 类 | `NCMSCompatibleLayer.cs:17-85` |
| `resources/` | 内嵌程序集（Harmony、Mono.Cecil、Roslyn、Steamworks、publicized 游戏程序集）、38 语言本地化、图片与 commit | `NeoModLoader.csproj:136-218` |
| `assembly-dependencies/` | 仅编译期引用的游戏/Unity 程序集 | `NeoModLoader.csproj:72-127` |

### 1.3.1 全模块覆盖表（每个顶层模块/目录一行）

| 模块 / 目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 / 迁移提示 |
|---|---|---|---|---|---|
| 根（`WorldBoxMod.cs` 等） | 加载器入口、内嵌程序集解包、SmoothLoader 分阶段初始化、编译产物/构建脚本 | `WorldBoxMod.cs`、`NeoModLoader.csproj`、`before_build.*`、`prepare_debug.*` | 是（全文） | 宿主原生 mod 通道上的 MonoBehaviour；`Config.game_loaded` 闸门；`SmoothLoader.add` 任务链 | 入口只做编排，重活拆任务；自研引擎应有自己的"加载任务队列" |
| `api/` | 公开契约：清单、基类、配置、窗口、特征、接口 | `ModDeclare.cs`、`BasicMod.cs`、`ModConfig.cs`、`ModFeatureManager.cs`、`AbstractWindow.cs` | 是（全文，含 Schema/State 子文件） | `IMod`/`BasicMod<T>`/`IStagedLoad`/`IFeatureLoadManaged` 组合；Schema/State 配置合并 | 接口分层清晰，可直接映射为自研插件 SDK 的公开头文件 |
| `api/features/` | 声明式资产/按钮/窗口特征（6 个文件） | `ModObjectFeature.cs`、`ModAssetFeature.cs`、`ModButtonFeature.cs`、`ModGodPowerButtonFeature.cs`、`ModWindowButtonFeature.cs`、`ModPowerTabFeature.cs` | 是（全文/头 80 行覆盖全部） | 特征依赖 `Type` 列表 + `GetFeature<T>` 校验；`ModAssetFeature` 自动入 `AssetLibrary<TAsset>` | 把"mod 内容包"拆成可组合特征，减少作者样板 |
| `api/attributes/`、`api/exceptions/` | `[Hotfixable]`、`[Experimental]` 与两个资源异常类型 | `HotfixableAttribute.cs`、`ExperimentalAttribute.cs`、`UnrecognizableResourceFileException.cs`、`UnsupportedFileTypeException.cs` | 是（属性类全文；异常类按文件名/引用确认） | 特性驱动热重载目标；异常用于资源读取分派 | 小特性也能成为子系统开关，但需文档化 |
| `constants/` | 路径表、核心常量、平台判定 | `Paths.cs`、`CoreConstants.cs`、`Others.cs`、`Setting.cs` | 是（全文） | `GamePath` 按 `Application.platform` 推导；忽略目录集；Harmony ID | 平台路径集中管理是跨平台移植最便宜的投资 |
| `general/`（顶层） | 本地化、Tab/窗口/按钮构建、资源查找、反射门面、UI 工具 | `LM.cs`、`PowerButtonCreator.cs`、`WindowCreator.cs`、`ResourcesFinder.cs`、`RF.cs`、`OT.cs`、`PowerTabNames.cs` | 是（全文） | `LM` 覆写宿主字典 + 补丁；`PowerButtonCreator` 克隆预制体；`RF` 表达式树缓存 | UI/本地化"寄宿式扩展"范例；自研引擎若有一等 UI API 则更稳 |
| `general/game/extensions/` | 宿主数据扩展：资产库遍历、存档自定义数据 | `AssetExtension.cs`、`DataExtension.cs` | 是（全文） | `AssetLibrary<T>.add` Postfix 监听；`BaseSystemData.custom_data_string` JSON 槽 | 把 mod 数据嵌入宿主存档、把资产库事件化的轻量手段 |
| `general/ui/`（tab/prefabs/window/layout/utils） | Tab 重建与布局、UI 预制体、自动布局窗口、多 Tab 窗口 | `ui/tab/TabManager.cs`、`WrappedPowersTab.cs`、`ReconstructedVanillaTab.cs`、`TabMain.cs` 等、`ui/prefabs/APrefab.cs`、`SimpleButton.cs`、`ui/window/AutoLayoutWindow.cs`、`MultiTabWindow.cs` | 部分精读（Tab 三件套全文；prefabs/window 仅读 `SimpleButton` 前 50 行、`AutoLayoutWindow` 前 50 行、`MultiTabWindow` 前 120 行） | Tab 容器硬编码路径 + 1 秒巡检 + 指数收缩布局；`WrappedPowersTab` 分组双行排布；`SimpleButton` 预制体 | "可借鉴布局算法与分组思想，不要照抄硬编码路径" |
| `services/`（25 文件） | 发现、编译、依赖、启用、下载、上传、热重载、输入、原生库、日志、调试、外部安装 | `ModCompileLoadService.cs`、`ModDepenSolveService.cs`、`ModInfoUtils.cs`、`ModReloadService.cs`、`ModDownloadService.cs`、`WorkshopDownloadQueue.cs`、`WorkshopCatalog.cs`、`ModListingQuery.cs`、`ModManagerService.cs`、`ModWorkshopService(+Win/Unix).cs`、`NativeLibraryManager.cs`、`PCInputSystem.cs`、`LogService.cs`、`DebugService.cs`、`ExternalModInstallService.cs` | 是（绝大多数全文；`ModWorkshopServiceUnix.cs` 前 130 行、`PCInputSystem.cs` 分段） | 事务式启用计划、阶段并行编译、Workshop 串行下载状态机、并发日志、补丁包装 | 本仓库最核心的工程资产；可直接迁移"加载器服务层"设计 |
| `ui/`（14 文件） | NML 自有窗口页面（Mod Hub、管理、浏览、配置、信息、上传、确认、AI 披露）与行预fab | `ModHubWindow.cs`、`ModHubListPage.cs`、`ModManagerPage.cs`、`ModBrowserPage.cs`、`ModConfigureWindow.cs`、`ModInfoWindow.cs`、`ModUploadWindow.cs`、`UIManager.cs`、`ui/prefabs/ModManagerRow.cs`、`ModBrowserRow.cs`、`ModHubRow.cs` | 是（Mod Hub/列表/管理/浏览/行预fab 全文；配置/信息/上传分段；其余按引用与本地化键确认） | 复用宿主 `ScrollWindow`/`WindowMetaTabButtonsContainer`；对象池行 + `needs_refresh` 合并重绘；滚动恢复协程 | 适合参考"游戏内 Mod 管理器"的信息架构与状态显示 |
| `utils/`（21 文件） | 资源补丁、资产链接、热重载核心、反射、忽略规则、音效、精灵/AB、缩略图、集合、内部资源、安装器/指令预测器 | `ModReloadUtils.cs`、`ResourcesPatch.cs`、`AssetLinker.cs`、`ModDependencyUtils.cs`、`ModInfoUtils.cs`、`SoundUtils.cs`、`SpriteLoadUtils.cs`、`AssetBundleUtils.cs`、`WorkshopThumbnails.cs`、`GitIgnoreUtils.cs`、`HarmonyUtils.cs`、`ReflectionHelper.cs`、`PriorityQueue.cs`、`HashList.cs`、`WorkshopThumbnails.cs` | 是（主体全文；`GitIgnoreUtils` 前 70 行、`InternalResourcesGetter` 前 60 行、`instpredictors/BaseInstPredictor` 前 60 行） | 资源覆盖树、反射链接、Cecil IL 重发射、FMOD 接管、FNV 缓存键、.gitignore 子集 | 跨项目复用度最高的一组"工具类"；迁移时需替换宿主 API 访问 |
| `ncms_compatible_layer/` | 旧 NCMS API 的同名壳、COMPAT 注入全局 `Mod` 类、旧模块清单 | `NCMSCompatibleLayer.cs`、`NCMS/*`、`BepInEx/BaseUnityPlugin.cs`、`ModDeclaration/Info.cs`、`ReflectionUtility/Reflection.cs` | 是（`NCMSCompatibleLayer.cs` 全文；`NCMS.ModLoader`/`NCMod`/`ModEntry`/`PowerButtons` 头 70 行、`Windows`/`Reflection`/`Info`/`BaseUnityPlugin` 头 70 行） | 源码语法树检测 `[ModEntry]`、注入 `modGlobalObject`、`AttachedModComponent` 桥接 | 旧生态兼容的标准做法（壳 + 检测 + 注入），但维护成本高且已标废弃 |
| `resources/` | 内嵌程序集、38 个语言 JSON、图标与 commit | `resources/assemblies/*`、`resources/locales/*.json`、`NeoModLoader.csproj:136-218` | 部分（`en.json` 键统计与前 40 键；38 个 locale 仅确认存在；DLL 未反编译） | 全部打包为资源，启动时按需解包/加载；本地化内嵌 | 单文件分发（一个 DLL 带全部依赖）降低安装门槛，代价是体积与启动解包 |
| `assembly-dependencies/` | 仅编译期引用的游戏/Unity 程序集（含 publicized 版） | `Assembly-CSharp-Publicized.dll` 等 20 个 DLL（8.2MB） | 否（二进制未反编译） | 编译 `HintPath` 引用；运行时绑定宿主程序集 | 闭源宿主的"编译期视图"手段，迁移到自研应改为公开 API |
| `.github/`、根构建脚本 | CI 构建（windows-2025）与本地调试脚本 | `workflows/build.yml`、`before_build.sh/.ps1`、`prepare_debug.sh/.ps1`、`global.json`、`.gitignore` | 是（全文） | 构建前写 commit、构建后复制到 Steam Mods 目录；`dotnet build` | 简单直接；发布流水线需替换 `prepare_debug` 的覆盖行为 |

### 1.4 入口与模块依赖方向

仓库没有 BepInEx 的 `BaseUnityPlugin` 入口。真正入口是 `WorldBoxMod : MonoBehaviour`（`WorldBoxMod.cs:19`）：它依赖宿主"实验模式"把 `NeoModLoader.dll` 作为原生 mod 载入并实例化组件。所有模块依赖方向为 `WorldBoxMod → services → utils/general/api/constants`，`api` 层反过来只依赖 `constants`、`services`（少量如 `LogService`、`ModCompileLoadService`）与宿主类型，形成"mod 开发者只面向 `api/` + `general/` + `utils/` 公共类"的边界。

关键启动事实：
- `Paths.NativeModsPath = StreamingAssets/mods`（移动端为 `persistentDataPath/mods`，`constants/Paths.cs:28`），NML 自身 dll 放在此；NML 管理的 mod 目录是 `GamePath/Mods`（`Paths.cs:73-74`，编辑器下 `Assets/Mods`）；编译缓存 `StreamingAssets/mods/NML/CompiledMods`（`Paths.cs:84`）；配置在 `persistentDataPath/mods_config`（`Paths.cs:62`）。由此可知宿主把 DLL 当"原生 mod"加载，而 NML 把"逻辑 mod"放到游戏根目录。`Paths.GamePath` 按平台推导：Windows/Linux 为 `StreamingAssets/../..`，macOS 多退三级到 `.app` 外，Android/iOS 为 `persistentDataPath/..`（`Paths.cs:177-185`）。
- `WorldBoxMod.Start()`（`WorldBoxMod.cs:68-85`）做：`Others.unity_player_enabled = true`、建立 `Inactive` 子物体、`LogService.Init()`、若已加载 `0Harmony` 则 `UnityExplorerFix()`（`WorldBoxMod.cs:57-66`，对 `Assembly.LoadFrom(string)` 做 ReversePatch，代码未写动机，[推断] 是规避 UnityExplorer 对 `Assembly.LoadFrom` 的劫持/为外部探针提供可调用原体）、`fileSystemInitialize()`。

### 1.5 典型启动/加载数据流（分步）

1. `Start` → `fileSystemInitialize()`（`WorldBoxMod.cs:227-376`）：创建 `Mods/CompiledMods/mods_config/NMLAssemblies` 目录，从内嵌资源解包 `resources/assemblies/*.dll` 到 `<StreamingAssets>/mods/NML/Assemblies`（跳过 `Assembly-CSharp-Publicized` 单独处理，`:253-270`），再从内嵌流写出 `Assembly-CSharp-Publicized.dll` 到 `NML/`（`:294-326`）；随后 `LoadFrom` 加载 `NMLAssemblies` 中尚未加载的程序集（按 `AssemblyName` 去重，`:328-357`）；写 commit 文件；删除遗留的自动更新模块 `NeoModLoader.AutoUpdate_memload.dll`（`:361-375`，注释说明内置更新器已移除）。若 `NeoModLoader.dll` 比缓存目录新则整目录重新解包（`:278-292`），隐藏文件 `UnauthorizedAccessException` 时先删后写（`:318-326`）。
2. `Update()`（`WorldBoxMod.cs:87-212`）等到 `Config.game_loaded` 为真后执行一次性初始化：`HarmonyUtils._init()`，对 `LM`、`ResourcesPatch`、`CustomAudioManager` 执行 `Harmony.CreateAndPatchAll(..., Others.harmony_id)`（`:100-104`）；若游戏未在加载则 `SmoothLoader.prepare()`（`SmoothLoader` 来自宿主程序集，仓库中未定义，[推断] 为游戏加载界面任务调度器）。
3. 向 `SmoothLoader` 追加 5 个顶层任务（`WorldBoxMod.cs:107-210`）：
   - 初始化 NML：`ResourcesPatch.Initialize()`、`LoadLocales()`（读取内嵌 `resources/locales.*.json`）、`LM.ApplyLocale()`、`TabManager._init()`、`WindowCreator.init()`、`WrappedPowersTab._init()`、`NCMSCompatibleLayer.PreInit()`、`ModInfoUtils.InitializeModCompileCache()`、`PCInputSystem.Init()`（`:107-118`）。
   - 加载 mod 信息：`ModCompileLoadService.loadInfoOfBepInExPlugins()` → `ModInfoUtils.findAndPrepareMods()` → `ModDepenSolveService.InitializeGraph(AllRecognizedMods.Keys)` → `BuildStartupEnablePlan()`，取 `plan.LoadOrder` 作为 `mod_nodes`（`:120-131`）。
   - 编译与资源：`CompileModNodes(mod_nodes)`；为每个节点动态追加资源加载子任务（原生库 + `GameResources`/`GameResourcesReplace` + `AssetBundles`，并检查依赖是否资源失败，`:132-155`）；再追加"加载 mod"任务：`loadMods(...)` → `Linker.AddAssets()` → 若启动计划的根全部加载成功则 `CommitEnablePlan` 否则 `RollbackEnablePlan` → `SaveModRecords()` → `NCMSCompatibleLayer.Init()` → 对每个 `IStagedLoad` 追加 `TryInitMod` 和（成功的）`PostInitMod` 子任务（`:157-197`）。
   - 后置：`ModWorkshopService.Init()`、`UIManager.init()`、`DealWithBepInExModLinkRequests()`、`LM.ApplyLocale()`、置 `initialized_successfully`；最后 `ExternalModInstallService.CheckExternalModInstall`（`:199-210`）。
4. 此后每帧 `Update` 在 `initialized_successfully` 时调用 `TabManager._checkNewTabs()`（`WorldBoxMod.cs:90-93`），周期 1 秒扫描新出现的外来 Tab 并重排。

### 1.6 端到端调用链

**链 A：游戏启动 → NML 初始化 → mod 编译加载 → 状态落盘**
1. 宿主原生加载器实例化 `WorldBoxMod`（[推断] 依据安装说明 `README.md:35-38` 与 `Paths.NativeModsPath` `Paths.cs:28`）。
2. `WorldBoxMod.Start()`（`WorldBoxMod.cs:68-85`）→ `LogService.Init()` 在自身 GameObject 上添加 `ConcurrentLogHandle`（`services/LogService.cs:95-98`）→ `fileSystemInitialize()` 解包并 `LoadFrom` 依赖程序集（`WorldBoxMod.cs:328-357`）。
3. `Update()` 首次跨过 `Config.game_loaded`（`:89`）→ 置 `initialized=true`（`:100`）→ 打 `LM`/`ResourcesPatch`/`CustomAudioManager` 补丁（`:101-104`）→ 排队 `SmoothLoader` 任务。
4. `SmoothLoader` 任务 2：`loadInfoOfBepInExPlugins` → `findAndPrepareMods` 扫描目录、解压、构造 `ModDeclare` 写入 `AllRecognizedMods`（`ModInfoUtils.cs:172-268`）→ `InitializeGraph`/`BuildStartupEnablePlan` 得到 `LoadOrder`（`ModDepenSolveService.cs:10-67`）。
5. 任务 3：`CompileModNodes` 按拓扑阶段 `Parallel.ForEach` 调用 `CompileNodeInSession` → `CompileModFromSource` → `CSharpCompilation.Create` + `Emit` 写 `CompiledMods/{UID}.dll/.pdb`（`ModCompileLoadService.cs:1051-1096`）→ 成功节点 `RecordMod` 写编译缓存（`ModInfoUtils.cs:691-712`）。
6. 逐 mod 资源子任务：`TryLoadModResources`（`ModCompileLoadService.cs:404-426`）→ `NativeLibraryManager.LoadLibraries`（`NativeLibraryManager.cs:127-185`）、`ResourcesPatch.LoadResourceFromFolder`（`utils/ResourcesPatch.cs:115-124`）、`LoadAssetBundlesFromFolder`（`:126-155`）。
7. "Load Mods"：`loadMods` → `LoadMod` 在 `GameObject.Find("Services/ModLoader")` 下建 GameObject、`AddComponent`、`OnLoad`（`ModCompileLoadService.cs:233-278`）→ `Linker.AddAssets`（`AssetLinker.cs:53-74`）→ `Commit/RollbackEnablePlan`（`WorldBoxMod.cs:165-175`）→ `SaveModRecords()`（`ModInfoUtils.cs:680-689`）→ `NCMSCompatibleLayer.Init()` → 给每个 `IStagedLoad` 追加 `TryInitMod`/`PostInitMod` 子任务（`WorldBoxMod.cs:180-196`）。
8. 任务 4：`ModWorkshopService.Init()` 反射取 `SteamSDK.steamInitialized`（`ModWorkshopService.cs:26-37`），`UIManager.init()` 建窗口并把 `NML_ModsList` 挂到 main Tab（`ui/UIManager.cs:9-26`），置 `initialized_successfully`（`WorldBoxMod.cs:199-209`）。
9. 稳态：每帧仅 `TabManager._checkNewTabs()`（`WorldBoxMod.cs:90-93`）。

**链 B：在 Mod Hub 点击启用 → 编译加载 → 存档 → UI 重绘**
1. 玩家点行内状态按钮：`ModManagerRow.Awake` 里绑定 `status.Button.onClick.AddListener(Toggle)`（`ui/prefabs/ModManagerRow.cs:40-44`）。
2. `Toggle()` → `ModManagerService.Toggle`（`services/ModManagerService.cs:75-85`）：`isModDisabled(uid)` 为真则 `TryEnableMod`，否则 `DisableMod`。
3. `TryEnableMod`（`ModCompileLoadService.cs:556-574`）未加载 → `TryCompileAndLoadModAtRuntime`（`:480-554`）：`BuildRuntimeEnablePlan`（`ModDepenSolveService.cs:69-82`，内部 `registerOrUpdateNode` 读 `!isModDisabled`、`IsModLoaded` 并 `RebuildEdges`，DFS 计算自动启用集合）→ `CompileModNodes(plan.LoadOrder)` → 逐节点 `TryLoadCompiledModAtRuntime`（`:428-444`）→ 任一失败 `RollbackEnablePlan`（`ModDepenSolveService.cs:98-109`，恢复 `DesiredEnabled` 快照与禁用记录）；全部成功 `CommitEnablePlan`（`:84-96`，写 `DesiredEnabled=true`、清 disabled 标记）→ `ModInfoUtils.SaveModRecords()` 写 `mod_compile_records.json`（`ModInfoUtils.cs:680-689`）。
4. 出错时 `ShowRuntimeLoadError` 写入 `ErrorWindow.errorMessage` 并 `ScrollWindow.get("error_with_reason").clickShow()`（`ModCompileLoadService.cs:385-395`）。
5. 返回 UI：`Toggle()` 末尾调用 `ModManagerPage.Instance.Refresh()`（`ModManagerRow.cs:76-80`）→ `ModManagerService.GetInstalledMods()` 为每个认识到的 mod 生成 `InstalledMod` 快照（`ModManagerService.cs:28-54`）→ `InstalledModQuery.Apply` 过滤排序（`ModManagerPage.cs:64-75`）→ `ModHubListPage.ShowItems` 重排对象池行并恢复滚动（`ui/ModHubListPage.cs:67-85`）→ Unity 下一帧渲染。整个链覆盖"输入事件 → 状态变更 → 存档 → 表现层"。

**链 C：Workshop 浏览/下载/安装**
1. `ModHubWindow.Init` 把 `ModManagerPage` 与 `ModBrowserPage` 挂到原生 `ScrollWindow` 的 `WindowMetaTabButtonsContainer`（`ui/ModHubWindow.cs:16-38`）。首次打开 `ModBrowserPage.OnNormalEnable` → `StartLoading`（`ModBrowserPage.cs:62-66`、`108-119`）→ `ModDownloadService.CheckSteam()` 检查 `steamInitialized` promise 已 resolve、Steam 在线（`ModDownloadService.cs:44-53`）。
2. `LoadAsync`（`ModBrowserPage.cs:121-127`）→ `WorkshopCatalog.LoadAsync`（`WorkshopCatalog.cs:81-95`）→ `FetchAllAsync` 逐页 `fetch_page` 直到空页、`all.Count >= page.TotalCount` 或 `MaxPages=40`（`:134-169`）；`generation` 令牌丢弃过期页（`:83`、`:149`）；`AddItems` 用 `known_ids` 去重并过滤 NML 自身（`:171-179`）；每页 `Changed?.Invoke()`，页面只置 `needs_refresh`，由 `Update()` 合并成一次刷新（`ModBrowserPage.cs:37-42`、`:74`、`:129-141`）。
3. 点击下载：`ModBrowserRow.OnDownloadClicked`（`ui/prefabs/ModBrowserRow.cs:86-96`）→ `ModBrowserPage.Download` 首次弹 `ConfirmWindow` 安全提示，确认后写 `ModHubSettings.SecurityNoticeAccepted`（`ModBrowserPage.cs:86-101`、`ModHubSettings.cs:60-64`）。
4. `ModDownloadService.Download`（`ModDownloadService.cs:58-69`）：未订阅/未安装则 `SetPending(id,true)` 记入 `pending_downloads`，`Queue.Enqueue`（`WorkshopDownloadQueue.cs:133-144`）→ `RunAsync` 串行 `ProcessAsync`（`:158-228`）→ 必要时 `SubscribeAsync`、`StartDownload` → `WaitUntilInstalledAsync` 每 250ms 轮询，用 `Downloading|DownloadPending|Installed|Progress` 签名判断是否停滞，超 90s/15s 判失败（`:234-266`）→ `Installing` → 回调 `Install(directory)`（`ModDownloadService.cs:204-227`）：`recogMod` 解析；**新 mod 直接 `setModDisabled(uid,true)` 保存为禁用**；已存在则 `UpdateFrom` 并 `EnsureNode`；已加载则标记 `restart_pending`。
5. `Changed` 事件 → `ModBrowserRow.UpdateStatus`（`ModBrowserRow.cs:65-84`）改行内状态/进度/按钮图标；`ModManagerPage.OnDownloadChanged` 置 `needs_refresh`（`ModManagerPage.cs:37-45`）。下次启动 `findAndPrepareMods` 发现它，由于 `disabled=true` 不进入启用计划（`ModDepenSolveService.cs:281-287`）。
6. 缩略图：`ModBrowserRow.RequestPreview`（`ModBrowserRow.cs:53-63`）→ `WorkshopThumbnails.Request`（`WorkshopThumbnails.cs:40-65`）→ 内存命中即回调；否则 `LoadAsync` 先读磁盘 `NML/workshop_thumbnails/{fnv1a}.img`，再按"128×128 缩略参数 → 原图"两次下载，`SemaphoreSlim(4)` 限并发、单图 ≤2MB、`HttpClient` 超时 15s，`Trim` 在超过 512 张时销毁无主贴图（`WorkshopThumbnails.cs:18-34`、`:74-105`、`:107-136`、`:169-214`）。

**链 D：资源覆盖 → 宿主渲染**
1. mod 提供 `GameResources/ui/special/xxx.png`；启动时 `ResourcesPatch.LoadResourceFromFolder` → `SearchFileRecursive` → `tree.AddFromFile(relativePath, absPath, Linker)`（`utils/ResourcesPatch.cs:115-124`、`:336-383`）。
2. `LoadResourceFile` 按扩展名分派：`.png/.jpg/.jpeg` → `SpriteLoadUtils.LoadSprites`，其余当 `TextAsset`（`:75-83`）。
3. `SpriteLoadUtils.LoadSprites`：有 `.meta` 则用 YamlDotNet 解析 `TextureImporter.spriteSheet.sprites` 并按 rect/pivot/border 切图（`SpriteLoadUtils.cs:68-111`、`:186-201`）；否则向上逐级找 NCMS 风格 `sprites.json`（`NCMSSpritesSettings`，`:113-175`）；再否则整图一张 `Sprite`（`:177-184`）。
4. 对象以路径小写进入 `ResourceTree.direct_objects` 与节点 `objects[name]`（`utils/ResourcesPatch.cs:322-328`、`:350-382`）。
5. 宿主或 mod 调用 `Resources.Load<Sprite>(path)`：Prefix 归一化 `..`（`:206-229`），Postfix 查 `tree.Get(path)` 且类型匹配则返回 mod 对象（`:231-245`）；`Resources.LoadAll` 则以同名去重、把 mod 对象追加到结果数组（`:182-204`）。
6. 宿主 UI 的 `Image.sprite` 拿到该对象并在下一帧渲染——全程不改游戏文件。

## 2. 核心模拟循环与时间调度

**不适用：NML 是宿主游戏的加载器与工具链，不包含世界模拟循环、tick 调度或暂停/倍速逻辑。**

但与"时间/调度"相关且值得记录的加载器自身机制：

- **Unity 生命周期驱动与单次闸门**：初始化只有 `initialized` 一个闸门（`WorldBoxMod.cs:95-100`），且先等待宿主 `Config.game_loaded`（`WorldBoxMod.cs:89`），保证不会在世界尚未创建时碰 `CanvasMain`、`LocalizedTextManager`、`AssetManager` 等单例。初始化成功后进入稳态，每帧 `Update` 只做 `TabManager._checkNewTabs()`（`:90-93`）。`TabManager` 内部用 `_check_timer` 按 `Time.deltaTime` 倒计时，间隔 `check_new_tabs_interval = 1` 秒（`general/ui/tab/TabManager.cs:15`、`:96-105`）。
- **分层跨帧任务（SmoothLoader）**：每个任务带可读名称（如 `"Compile Mods And Load resources"`、`"Load Resources From Mod " + mod.mod_decl.Name`），在任务回调内部还能继续 `SmoothLoader.add` 追加子任务（`WorldBoxMod.cs:139-154`、`:180-196`）。NML 借宿主加载界面把耗时操作（解压、编译、加载资源、初始化 mod）拆成细粒度任务，避免卡死主线程——代价是任务必须始终在主线程执行，回调里不能阻塞等待后台线程。
- **Mod 生命周期时序**：`api/IMod.cs:10-13` 与 `api/BasicMod.cs:13-16` 注释明确顺序为 `OnLoad → Awake → OnEnable → Start → Update`。`BasicMod<T>` 另实现 `IStagedLoad`：`OnLoad` 执行 `OnModLoad()` 并实例化特征（`BasicMod.cs:102-114`）；`Init()` 在"依赖宿主但不依赖其他 mod"阶段调用（`:120-123`）；`PostInit()` 在"依赖其他 mod 已加载"阶段调用（`:129-132`、`api/IStagedLoad.cs:6-16` 注释称为构造后第 2、3 帧）。启动代码里所有 `Init` 子任务先于所有 `PostInit` 子任务入队（`WorldBoxMod.cs:180-196`），形成全局两阶段栅栏。
- **Task → Mod 对象创建 → 激活的同步时序**：`LoadMod` 先 `mod_instance.SetActive(false)`，再 `AddComponent`/`AttachedModComponent`、`LoadLocales`、`OnLoad`，最后 `SetActive(true)` 触发 `Awake/OnEnable`（`ModCompileLoadService.cs:240-276`）。这解释了为何 `OnLoad` 中不能假设 `Awake` 已执行。
- **Feature 内的拓扑调度**：`ModFeatureManager<T>` 把 mod 程序集内所有 `IModFeature` 按 `RequiredModFeatures`/`OptionalModFeatures` 构造成特征树，再展平为单链 `FeatureLoadPathNode`（`api/ModFeatureManager.cs:80-169`、`:217-222`），沿链依次 `Init`（`:190-206`）与 `PostInit`（`:208-216`）。`Init` 时若必需特征未就绪则记错跳过（`:281-304`）。
- **异步轮询与协程**：`WorkshopDownloadQueue`（`services/WorkshopDownloadQueue.cs:69-120`）用 `async/await` 在 Unity 主线程串行处理下载，轮询间隔 `PollInterval = 250ms`、停滞超时 `StallTimeout = 90s`、空闲超时 `IdleTimeout = 15s`（`:100-110`）；注释强调"只在主线程使用、无需锁"（`:64-68`）。`ModHubListPage.RestoreScroll` 用 `StartCoroutine` 等一帧再 `Canvas.ForceUpdateCanvases()` 后恢复滚动位置，以绕开宿主 `ScrollWindow` 的复位（`ui/ModHubListPage.cs:51-56`、`:103-111`）。`PCInputSystem.MouseSystem` 在 `Update`/`LateUpdate` 推进触摸→键鼠状态机（`services/PCInputSystem.cs:412-477`）。
- **并发日志回放**：后台编译线程写 `ConcurrentQueue`，主线程 `ConcurrentLogHandle.Update()` 每帧最多排空 32 条（`services/LogService.cs:42-68`），本质是把多线程日志"对齐"到 Unity 主线程。

## 3. 世界生成与环境模拟

**不适用：NML 不实现地图/噪声/水文/气候/元胞自动机等世界生成与环境模拟。**

与宿主世界内容相关的扩展点集中在"资源与原型数据覆盖"而非修改生成算法：

- **资源查找拦截**：`ResourcesPatch`（`utils/ResourcesPatch.cs`）维护一棵路径树 `ResourceTree`，用 Harmony 对 `Resources.Load(string, Type)` 与 `Resources.LoadAll(string, Type)` 打 Prefix/Postfix（`:157-245`）。`Initialize()` 先 `CustomAudioManager.Initialize()`，再收集 `SpriteAtlasUI` 全部精灵到 `ui/special/{name}`（去掉 `(Clone)` 后缀，`:45-54`），并反射调用 `InternalResourcesGetter` 中所有返回 `Sprite` 的无参方法预加载内嵌图标（`:56-61`）。Postfix 在宿主原生结果上追加/替换树中对象，Prefix 归一化含 `..` 的路径（`:162-180`、`:211-229`）。任何走该 API 的资源查询都能被 mod 覆盖，等效于不改游戏文件的资源虚拟文件系统。
- **mod 资源布局**：`GameResources`（编辑器下 `Resources`）与 NCMS 的 `GameResourcesReplace` 目录按相对路径加入资源树（`ModCompileLoadService.cs:420-424`、`utils/ResourcesPatch.cs:115-124`）；`.meta` 与 `sprites.json` 被跳过不当作资源（`utils/ResourcesPatch.cs:339`）；`.wav` 进 `CustomAudioManager.AudioWavLibrary`（可带同名 `.json` 的 `WavContainer` 描述 `Mode/Volume/Type/LoopCount/Ramp`，`utils/ResourcesPatch.cs:87-106`、`utils/SoundUtils.cs:45-62`），找不到 json 时默认 `Stereo3D`、音量 50；`.asset`/`.trait` 只记路径给 `AssetLinker` 稍后处理（`utils/ResourcesPatch.cs:345-349`）。
- **AssetBundle**：`AssetBundles/{win,linux,osx,android/and,ios}/` 按平台选择（`utils/ResourcesPatch.cs:126-155`），`WrappedAssetBundle` 建立"路径→资源全名"树并按前缀查询（`utils/AssetBundleUtils.cs:10-48`、`:112-194`）；`LoadFromFolder` 跳过 `.manifest` 并逐个 `AssetBundle.LoadFromStream`，带 `TODO: Read from manifest file and load in order.`（`:250-273`，`TODO` 在 `:256`）。
- **世界级行为资产**：`AssetLinker.LinkWorldBehaviourAsset` 为 `WorldBehaviourAsset` 创建 `WorldBehaviour` 实例（`utils/AssetLinker.cs:710-714`）；`LinkBiomeAsset` 调用 `AssetManager.biome_library.addBiomeToPool`（`:635-638`）；`LinkBuildingAsset` 根据 `biome_tags_growth/biome_tags_spread` 设置 `has_biome_tags` 快捷位（`:617-634`）。这些是 NML 触及"世界规则/群系"层面的少数入口。
- **精灵切分与 NCMS 兼容设置**：`SpriteLoadUtils.LoadSprites` 三路分支——`.meta` 的 Unity `TextureImporter.spriteSheet`（YAML）、向上目录搜索的 `sprites.json`、整图（`utils/SpriteLoadUtils.cs:68-111`、`:113-175`、`:177-201`）；`loadSpriteWithMeta` 用 `Sprite.Create(texture, sprite.rect, sprite.pivot, 1, 0, SpriteMeshType.FullRect, sprite.border)` 切图（`:195-197`），`NCMSSpritesSettings.SpecificSetting` 支持 `Alias/BorderL/BorderB/BorderR/BorderT/PivotX/PivotY/PixelsPerUnit/RectX/RectY/RectW/RectH`（`:238-266`）。
- **若要改生成算法**：NML 当前不提供专门钩子，mod 只能自行 Harmony 补丁宿主方法；README 路线图第 4 项 "Assembly-CSharp mod support(modify game code)" 正说明直接替换/修补游戏程序集尚未成为一等能力（`README.md:112`）。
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
## 15. 架构自测：十个必须能回答的问题

> 说明：NML 是宿主 WorldBox 的 Mod 加载器而非模拟游戏本体，模拟相关问题的"答案"落在加载器与宿主的交界面上；凡宿主内部实现不在本仓库源码内的，均注明 [推断/未验证]。

**(1) 入口到第一帧模拟的完整调用链？**
宿主"实验模式"原生 mod 加载器把 `StreamingAssets/mods/NeoModLoader.dll` 实例化为 `WorldBoxMod : MonoBehaviour`（[推断] 依据 `README.md:35-38` 与 `Paths.NativeModsPath` `constants/Paths.cs:28`）→ `WorldBoxMod.Start()`（`WorldBoxMod.cs:68-85`）做环境置位、`LogService.Init()`、`fileSystemInitialize()` 解包并 `LoadFrom` 内嵌依赖程序集（`:227-376`）→ 每帧 `Update()` 等宿主 `Config.game_loaded`（`:89`），首次跨过后打 `LM`/`ResourcesPatch`/`CustomAudioManager` 补丁（`:101-104`），向 `SmoothLoader` 依次追加"初始化 NML → 加载 mod 信息 → 编译与加载资源 → 加载 mods → 后置初始化 → 外部安装检查"五个任务（`:107-210`）→ 加载 mods 任务内 `loadMods` 实例化 mod 并调用 `OnLoad`（`services/ModCompileLoadService.cs:148-309`）、`Linker.AddAssets`、`CommitEnablePlan`、`SaveModRecords`、`NCMSCompatibleLayer.Init`，再为每个 `IStagedLoad` 追加 `Init`/`PostInit` 子任务（`WorldBoxMod.cs:157-197`）→ 任务全部完成后 `initialized_successfully=true`；此后每帧只做 `TabManager._checkNewTabs()`（`:90-93`）。宿主何时开始模拟本身由宿主控制，NML 只在 `game_loaded` 后介入。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
不适用：NML 没有模拟 tick。加载器自己的"帧内调度"为：`WorldBoxMod.Update` 每帧检查已初始化标志与 Tab 巡检（`WorldBoxMod.cs:87-100`）；`ConcurrentLogHandle.Update` 每帧最多回放 32 条后台日志（`services/LogService.cs:42-68`）；`PCInputSystem.MouseSystem` 在 `Update`/`LateUpdate` 推进触摸→键鼠状态（`services/PCInputSystem.cs:412-477`）；`ModHubListPage.RestoreScroll` 协程在 `OnNormalEnable` 后等一帧再恢复滚动（`ui/ModHubListPage.cs:51-56`、`:103-111`）；`WorkshopDownloadQueue` 用 250ms 轮询而非帧回调（`services/WorkshopDownloadQueue.cs:100-110`、`:234-266`）。系统依赖顺序由 `SmoothLoader` 入队顺序 + `Init`/`PostInit` 全局栅栏 + 依赖拓扑分层共同决定（`WorldBoxMod.cs:180-196`、`services/ModCompileLoadService.cs:619-691`）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
不改 NML 源码：在 mod 目录放 `.asset`/`.trait` JSON（或由 mod 代码构造宿主 `Asset` 子类）→ `AssetLinker.AddAssets` 反序列化（扩展名即宿主类型名，`utils/AssetLinker.cs:37-40`、`119-131`）→ `AddToLibrary` 按 `AssetLibrary<TAsset>` 泛型字段 `t` 匹配入册（`:20-32`）→ `LinkAssets` 调 `Link{TypeName}`（`:91-115`），如 `LinkActorAsset`（`:181-244`）、`LinkArchitectureAsset`（`:245-341`）、`LinkSubspeciesTrait`（`:437-497`）、`LinkBuildingAsset`（`:617-634`）、`LinkSpellAsset`（`:639-652`）。配图标/贴图放 `GameResources/`（`utils/ResourcesPatch.cs:115-124`、`utils/SpriteLoadUtils.cs:68-111`）；需要 GodPower 按钮用 `PowerButtonCreator.CreateGodPowerButton` 并把 `GodPower` 加入 `AssetManager.powers`（`general/PowerButtonCreator.cs:132-166`）或走 `ModGodPowerButtonFeature`。事件/玩法规则扩展需 mod 自行 Harmony 补丁宿主或继承宿主 MonoBehaviour（NML 不提供事件系统）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
不适用：NML 不包含 AI/智能体；宿主 `Actor`/王国 AI 的实现在闭源 `Assembly-CSharp` 中。加载器侧最接近"决策链"的是管理操作流：`ModManagerRow.Toggle` → `ModManagerService.Toggle`（`ui/prefabs/ModManagerRow.cs:40-44`、`services/ModManagerService.cs:75-85`）→ 计划（三色 DFS，`services/ModDepenSolveService.cs:144-259`）→ 编译/加载（`services/ModCompileLoadService.cs:480-554`）→ 存档/刷新（`utils/ModInfoUtils.cs:680-689`、`ui/ModManagerPage.cs:64-75`）；以及 `ModBrowserRow.OnDownloadClicked` → `ModBrowserPage.Download`（安全提示）→ `ModDownloadService.Download` → `WorkshopDownloadQueue.ProcessAsync` → `Install`（`ui/prefabs/ModBrowserRow.cs:86-96`、`ui/ModBrowserPage.cs:86-101`、`services/WorkshopDownloadQueue.cs:186-228`、`services/ModDownloadService.cs:204-227`）。

**(5) 实体如何存储、索引、查找、销毁？**
不适用（模拟实体）。加载器管理的是 mod 与其数据对象：已加载 mod 实例存于 `WorldBoxMod.LoadedMods`（`List<IMod>`，`WorldBoxMod.cs:24`），加载/失败/禁用状态存于 `AllRecognizedMods`（`Dictionary<ModDeclare, ModState>`，静态，`WorldBoxMod.cs:50`；状态枚举 `api/ModDeclare.cs:38-43`）；`TryGetLoadedMod` 线性遍历按 `UID` 匹配（`WorldBoxMod.cs:32-48`），`ModCompileLoadService.IsModLoaded` 同样线性（`services/ModCompileLoadService.cs:367-378`）；运行期启用/依赖管理用 `ModDependencyGraph.node_map`（`Dictionary<string, ModDependencyNode>`，`utils/ModDependencyUtils.cs:117-119`）。销毁：NML **无法卸载 mod**（`services/InstalledMod.cs:80-84`），只能下次启动不加载；资源对象缓存在静态字典中随进程存活（`utils/ResourcesPatch.cs:249`、`utils/AssetBundleUtils.cs:208-209`），缩略图通过 `WorkshopThumbnails.Trim` 销毁无主 `Texture2D`/`Sprite`（`utils/WorkshopThumbnails.cs:176-198`），`ModConfigureWindow` 关闭时 `_gridPool.clear()/_itemPool.clear()` 回收 UI 对象（`ui/ModConfigureWindow.cs:324-328`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
不适用（无寻路/空间索引）。加载器内的"路径/成员查找"结构可对照：`ResourcesPatch.ResourceTree` 按 `/` 分段树 + `direct_objects` 小写路径直查字典，查找平均 O(路径段数)（`utils/ResourcesPatch.cs:247-328`）；`AssetLinker.LinkAsset` 用反射按类型名查静态方法（`utils/AssetLinker.cs:91-105`）；`RF` 用 `Dictionary<Type, Dictionary<string, Delegate>>` 缓存表达式树委托，首次编译后近似 O(1)（`general/RF.cs:29-87`、`utils/ReflectionHelper.cs:28-162`）；`WorkshopCatalog` 去重用 `HashSet<ulong> known_ids`（`services/WorkshopCatalog.cs:37`、`:176`）；`WrappedAssetBundle` 以 `AssetNode` 前缀树 + `direct_visit` 缓存做前缀查询（`utils/AssetBundleUtils.cs:112-150`）。

**(7) 世界如何生成、随机性/种子如何管理？**
不适用：NML 不做世界生成，也不管理宿主随机种子。与"内容生成"最接近的是 `LinkArchitectureAsset` 根据 `styled_building_orders` 为文明生成建筑资产（`utils/AssetLinker.cs:260-338`）与 `GenerateZombie` 派生僵尸资产（`:133-167`），以及 `LinkPhenotype` 调 `Library.createShades` 创建肤色变体（`:342-349`）；这些是确定性的资产派生，不使用随机数。可复现性措施仅限加载器侧：UID 排序、拓扑分层排序与 `deterministic: true` 编译（`utils/ModDependencyUtils.cs:254-273`、`services/ModCompileLoadService.cs:1055-1056`）。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
NML 不改宿主世界存档，只持久化自身状态：`mod_compile_records.json`（UID→`ModCompilationCache`，含禁用意图、依赖快照、环境签名、时间戳；`utils/ModInfoUtils.cs:29-70`、`680-712`）、`mods_config/{UID}.config`（配置值，经 schema/state 合并自动迁移，`api/ModConfig.cs:423-550`、`759-786`）、`mod_hub_settings.json`（`services/ModHubSettings.cs:14-116`）、`PCInputConfig.json`（`services/PCInputSystem.cs:583`、`896`）、`Native/order.json`；旧版 `disabled_mods.txt` 在初始化时迁移并删除（`ModInfoUtils.cs:54-69`）。一致性手段：临时文件 + `File.Replace` 原子写（`ModConfig.cs:759-786`）；启用计划的快照/回滚（`ModDepenSolveService.cs:84-109`）；加载失败时 `clearModCompileTimestamp` 并删除编译产物（`ModCompileLoadService.cs:163-176`）。mod 自身存档数据通过 `DataExtension` 写入宿主 `BaseSystemData.custom_data_string`，带 `ModId`/`DataVersion`（`general/game/extensions/DataExtension.cs:18-103`）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
① 启动时源码 mod 编译：作者用拓扑分层 + `Parallel.ForEach(CPU-1)`（`services/ModCompileLoadService.cs:639-641`）、共享 `CompileSessionContext` 引用缓存（`:693-717`）与增量缓存判定（`utils/ModInfoUtils.cs:715-747`）解决；② 主线程阻塞：所有重活拆进 `SmoothLoader` 分阶段任务（`WorldBoxMod.cs:107-210`）；③ 宿主资源查找：`ResourceTree.direct_objects` 直查 + `ResourcesFinder`/`SpriteLoadUtils` 缓存（`utils/ResourcesPatch.cs:303-320`、`general/ResourcesFinder.cs:11-67`）；④ 后台线程日志：`ConcurrentQueue` + 对象池 + 主线程每帧 32 条回放（`services/LogService.cs:38-68`）；⑤ 反射：表达式树委托缓存（`general/RF.cs:29-31`）；⑥ Workshop 浏览：一次会话全量拉取 + 本地过滤 + 5 秒物品状态缓存 + 缩略图并发 4/内存 512/磁盘 FNV 缓存（`services/WorkshopCatalog.cs:26-34`、`services/WorkshopItemStateCache.cs:8-37`、`utils/WorkshopThumbnails.cs:18-34`）。仍存在的热点：`AssetLinker.AddToLibrary` 的 O(资产×库) 反射遍历（`utils/AssetLinker.cs:20-32`）、时间戳扫描全目录（`utils/ModInfoUtils.cs:771-790`）。仓库无 bench 数据（未发现测试/基准输出），以上为代码结构证据。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
minimal-invasion 顺序：① 纯资产（GodPower/Spell/Actor/Architecture 等）→ 放 `.asset`/`.trait` JSON 到 `GameResources/` 或由 `ModAssetFeature<TAsset>` 构造，由 `AssetLinker` 自动入册并链接（`utils/AssetLinker.cs:20-131`、`api/features/ModAssetFeature.cs:5-27`）；② 按钮入口 → `PowerButtonCreator.CreateGodPowerButton` / `CreateToggleButton` / `CreateWindowButton`（`general/PowerButtonCreator.cs:28-271`）或 `ModGodPowerButtonFeature` / `ModWindowButtonFeature`，挂到 `PowerButtonCreator.GetTab(PowerTabNames.*)` 或 `TabManager.CreateTab`（`general/ui/tab/TabManager.cs:202-267`）；③ 自定义面板 → `AbstractWindow<T>` + `WindowCreator.CreateEmptyWindow`（`api/AbstractWindow.cs:10-105`）；④ 自定义逻辑 → 在 mod 的 `BasicMod<T>` 中 `OnLoad`/`Init`/`PostInit` 挂钩，必要时用 Harmony 补丁宿主方法（NML 自身补丁面可作为范例，见 7.2 节）；⑤ 无需改 NML 源码，mod 可被 `ModCompileLoadService` 在启动或运行期编译加载（`services/ModCompileLoadService.cs:185-309`、`:480-554`）。
