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
