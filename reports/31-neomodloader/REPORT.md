# 31-neomodloader 深度调研报告：WorldBox NeoModLoader

## 0. 元信息与仓库速览

- 项目 / 仓库：WorldBox NeoModLoader（简称 NML） / https://github.com/WorldBoxOpenMods/ModLoader / 本地路径 `repos/31-neomodloader`
- commit：`b7f41407ebf30080ccc17cd2c722a3ebdd254a6e`（提交时间 2026-12-12T08:58:42+08:00；仓库内嵌 `resources/commit` 为构建时由 `before_build.sh`/`before_build.ps1` 写入的 `git rev-parse HEAD`，当前内容 `17c7aa59e67d7b8eecf451070fe3efc09a0a0532`，与 HEAD 不同，说明内嵌值来自更早一次构建）
- 许可证：MIT（`LICENSE:1-3`，Copyright 2023 WorldBoxOpenMods）
- 构建信息：`NeoModLoader.csproj:4-17` 目标框架 `net48`、`LangVersion 14`、`AllowUnsafeBlocks=true`、`Version 1.2.1.1`、Release 配置以 `wbopenmods.snk` 强签名；`global.json:3-5` 要求 .NET SDK 10.0.100；CI 为 `.github/workflows/build.yml`（windows-2025 上 `dotnet restore` + `dotnet build` 并上传 `bin\Debug\net48\NeoModLoader.*`）
- 规模（排除 `.git`）：283 个文件，其中 170 个 `.cs`、47 个 `.dll`、39 个 `.json`（含 38 个 locale）、14 个 `.png`、2 个 `.md`。C# 代码共 25,662 行；`resources/assemblies` 约 22 MB、`assembly-dependencies` 约 8.2 MB，DLL 占仓库体积绝大部分。核心目录代码量：`utils` 21 文件/6,471 行、`services` 25 文件/6,174 行、`ui` 14 文件/3,346 行、`api` 28 文件/2,951 行、`general`（含子目录）约 3,800 行、`ncms_compatible_layer` 约 1,300 行；根目录 `WorldBoxMod.cs` 377 行。无独立测试工程。
- 维护状态：活跃。最近提交在 2026-12；代码中包含大量近期特性（Mod Hub 统一窗口、AI 内容披露与缩略图徽章合成、Workshop 下载队列、运行时编译缓存、IL 级热重载、公共化程序集引用、PC 输入模拟）。README 的 "Future roadmap"（`README.md:105-112`）列 4 项：自动布局窗口、多平台一键安装、管理原版 tab 按钮、Assembly-CSharp mod 支持；其中前两项已有部分落地实现（`ui/ModHubWindow.cs`、`services/ModDownloadService.cs`），后两项仍未完成 [归纳]。
- 一句话定位：面向商业游戏 WorldBox（Unity + Mono，Steam AppID 1206560，`constants/CoreConstants.cs:41`）的社区 Mod 加载器与开发生态工具链，继承并替代 NCMS（`README.md:18`），在**不修改宿主源码**的前提下，提供运行时 C# 编译、依赖求解与启用计划、资源/本地化/资产覆盖、UI 与 GodPower 扩展、Steam Workshop 浏览/下载/上传、开发者热重载以及 NCMS 兼容层。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

WorldBox 本体是闭源 Unity 游戏，官方只提供"实验模式"：把 DLL 放进 `StreamingAssets/mods` 后由游戏原生加载器 memload。NML 在 README 中明确定位为 NCMS 的继任者（`README.md:18`、`README.zh` 见 `README.cz.md:14`），其工程目标可归纳为：

1. **免编译安装**：mod 作者只需在 `mod.json` 旁放 `.cs` 源码，加载器用 Roslyn 在游戏内编译（`services/ModCompileLoadService.cs:452-473`、`1051-1071`）。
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

| 目录 | 职责 | 代表文件 |
|---|---|---|
| 根 | 加载器入口与全部注册表 | `WorldBoxMod.cs:19-377` |
| `api/` | 公开 API：声明、mod 基类、窗口、配置、特征、接口与特性 | `ModDeclare.cs`、`BasicMod.cs`、`ModConfig.cs`、`ModFeatureManager.cs` |
| `api/features/` | 面向"声明式资产/按钮/窗口"的特征类（6 个文件） | `ModGodPowerButtonFeature.cs`、`ModAssetFeature.cs` |
| `constants/` | 路径、核心常量、平台判断 | `Paths.cs`、`CoreConstants.cs`、`Others.cs` |
| `general/` | 游戏无关/游戏相关的通用工具与 UI 重建（本地化、Tab、按钮、窗口、资源查找） | `LM.cs`、`PowerButtonCreator.cs`、`WindowCreator.cs`、`ui/tab/*` |
| `general/game/extensions/` | 宿主数据的扩展方法（资产库遍历、存档自定义数据） | `DataExtension.cs`、`AssetExtension.cs` |
| `services/` | 发现、编译、依赖、启用、下载、上传、热重载、输入、原生库、日志、调试 | `ModCompileLoadService.cs`、`ModDepenSolveService.cs`、`ModDownloadService.cs` |
| `ui/`、`ui/prefabs/` | NML 自有窗口页面与预fab（Mod Hub、配置、上传、确认、信息） | `ModHubWindow.cs`、`ModManagerPage.cs`、`ModConfigureWindow.cs` |
| `utils/` | 资源补丁、资产链接、反射、忽略规则、音效、精灵/AssetBundle、集合、热重载核心 | `ModReloadUtils.cs`、`ResourcesPatch.cs`、`AssetLinker.cs`、`RF.cs` 相关 |
| `ncms_compatible_layer/` | 用同名命名空间/类型"伪装"旧 NCMS API，编译期注入全局 `Mod` 类 | `NCMSCompatibleLayer.cs:17-85` |
| `resources/` | 内嵌程序集（Harmony、Mono.Cecil、Roslyn、Steamworks、publicized 游戏程序集）、38 语言本地化、图片与 commit | `NeoModLoader.csproj:136-218` |
| `assembly-dependencies/` | 仅编译期引用的游戏/Unity 程序集 | `NeoModLoader.csproj:72-127` |

### 1.4 入口与模块依赖方向

仓库没有 BepInEx 的 `BaseUnityPlugin` 入口。真正入口是 `WorldBoxMod : MonoBehaviour`（`WorldBoxMod.cs:19`）：它依赖宿主"实验模式"把 `NeoModLoader.dll` 作为原生 mod 载入并实例化组件。所有模块依赖方向为 `WorldBoxMod → services → utils/general/api/constants`，`api` 层反过来只依赖 `constants`、`services`（少量如 `LogService`、`ModCompileLoadService`）与宿主类型，形成"mod 开发者只面向 `api/` + `general/` + `utils/` 公共类"的边界。

关键启动事实：
- `Paths.NativeModsPath = StreamingAssets/mods`（移动端为 `persistentDataPath/mods`，`constants/Paths.cs:28`），NML 自身 dll 放在此；NML 管理的 mod 目录是 `GamePath/Mods`（`Paths.cs:73-74`，编辑器下 `Assets/Mods`）；编译缓存 `StreamingAssets/mods/NML/CompiledMods`（`Paths.cs:84`）；配置在 `persistentDataPath/mods_config`（`Paths.cs:62`）。由此可知宿主把 DLL 当"原生 mod"加载，而 NML 把"逻辑 mod"放到游戏根目录。
- `WorldBoxMod.Start()`（`WorldBoxMod.cs:68-85`）做：`Others.unity_player_enabled = true`、建立 `Inactive` 子物体、`LogService.Init()`、若已加载 `0Harmony` 则 `UnityExplorerFix()`（`WorldBoxMod.cs:57-66`，反向补丁 `Assembly.LoadFrom(string)`，代码未写动机，[推断] 是规避 UnityExplorer 对 `Assembly.LoadFrom` 的劫持）、`fileSystemInitialize()`。

### 1.5 一次典型的启动/加载数据流

1. `Start` → `fileSystemInitialize()`（`WorldBoxMod.cs:227-376`）：创建 `Mods/CompiledMods/mods_config/NMLAssemblies` 目录，从内嵌资源解包 `resources/assemblies/*.dll` 到 `<StreamingAssets>/mods/NML/Assemblies`（跳过 `Assembly-CSharp-Publicized` 单独处理），再从内嵌流写出 `Assembly-CSharp-Publicized.dll` 到 `NML/`；随后 `LoadFrom` 加载 `NMLAssemblies` 中尚未加载的程序集（同 `NeoModLoader.csproj:136-218` 内嵌的 Harmony、Mono.Cecil、Roslyn、Steamworks 等）；写 commit 文件；删除遗留的自动更新模块 `NeoModLoader.AutoUpdate_memload.dll`（`WorldBoxMod.cs:361-375`，注释说明内置更新器已移除）。若 `NeoModLoader.dll` 比缓存目录新则整目录重新解包（`WorldBoxMod.cs:278-292`、`299-317`，后者对隐藏文件 `UnauthorizedAccessException` 先删后写）。
2. `Update()`（`WorldBoxMod.cs:87-212`）等到 `Config.game_loaded` 为真后执行一次性初始化：`HarmonyUtils._init()`，对 `LM`、`ResourcesPatch`、`CustomAudioManager` 执行 `Harmony.CreateAndPatchAll(..., Others.harmony_id)`（`Others.harmony_id = "wbom.nml"`，`constants/Others.cs:9`）；若游戏未在加载则 `SmoothLoader.prepare()`（`SmoothLoader` 来自宿主程序集，代码中未定义，[推断] 为游戏加载界面任务调度器）。
3. 向 `SmoothLoader` 追加 6 个顶层任务（`WorldBoxMod.cs:107-210`）：
   - 初始化 NML：`ResourcesPatch.Initialize()`、`LoadLocales()`（读取内嵌 `resources/locales.*.json`）、`LM.ApplyLocale()`、`TabManager._init()`、`WindowCreator.init()`、`WrappedPowersTab._init()`、`NCMSCompatibleLayer.PreInit()`、`ModInfoUtils.InitializeModCompileCache()`、`PCInputSystem.Init()`。
   - 加载 mod 信息：`ModCompileLoadService.loadInfoOfBepInExPlugins()` → `ModInfoUtils.findAndPrepareMods()` → `ModDepenSolveService.InitializeGraph(AllRecognizedMods.Keys)` → `BuildStartupEnablePlan()`，取 `plan.LoadOrder` 作为 `mod_nodes`。
   - 编译与资源：`CompileModNodes(mod_nodes)`；为每个节点动态追加资源加载子任务（原生库 + `GameResources`/`GameResourcesReplace` + `AssetBundles`，并检查依赖是否资源失败）；再追加"加载 mod"任务：`loadMods(...)` → `Linker.AddAssets()` → 若启动计划的根全部加载成功则 `CommitEnablePlan` 否则 `RollbackEnablePlan` → `SaveModRecords()` → `NCMSCompatibleLayer.Init()` → 对每个 `IStagedLoad` 追加 `TryInitMod` 和（成功的）`PostInitMod` 子任务。
   - 后置：`ModWorkshopService.Init()`、`UIManager.init()`、`DealWithBepInExModLinkRequests()`、`LM.ApplyLocale()`、置 `initialized_successfully`；最后 `ExternalModInstallService.CheckExternalModInstall`。
4. 此后每帧 `Update` 在 `initialized_successfully` 时调用 `TabManager._checkNewTabs()`（`WorldBoxMod.cs:90-93`），周期 1 秒扫描新出现的外来 Tab 并重排。

## 2. 核心模拟循环与时间调度

**不适用：NML 是宿主游戏的加载器与工具链，不包含世界模拟循环、tick 调度或暂停/倍速逻辑。**

但与"时间/调度"相关且值得记录的加载器自身调度机制：

- **Unity 生命周期驱动**：初始化只有一个闸门 `initialized`（`WorldBoxMod.cs:95-100`），且先等待宿主 `Config.game_loaded`（`WorldBoxMod.cs:89`），保证不会在世界尚未创建时碰 `CanvasMain`、`LocalizedTextManager`、`AssetManager` 等单例。
- **分层跨帧任务（SmoothLoader）**：每个任务带可读名称（如 `"Compile Mods And Load resources"`、`"Load Resources From Mod " + mod.mod_decl.Name`），在任务回调内部还能继续 `SmoothLoader.add` 追加子任务（`WorldBoxMod.cs:139-154`、`180-196`）。NML 借宿主加载界面把耗时操作（解压、编译、加载资源、初始化 mod）拆成细粒度任务，避免卡死主线程——代价是任务必须始终在主线程执行，不能在回调里阻塞。
- **Mod 生命周期时序**：`api/IMod.cs:10-13` 与 `api/BasicMod.cs:13-16` 注释明确顺序为 `OnLoad → Awake → OnEnable → Start → Update`。`BasicMod<T>` 另实现 `IStagedLoad`：`OnLoad` 帧执行 `OnModLoad()` 并实例化特征（`BasicMod.cs:102-114`）；`Init()` 在"依赖宿主但不依赖其他 mod"阶段调用（`BasicMod.cs:120-123`）；`PostInit()` 在"依赖其他 mod 已加载"阶段调用（`BasicMod.cs:129-132`、`api/IStagedLoad.cs:6-16` 注释称为构造后第 2、3 帧）。注意启动代码里所有 `Init` 子任务先于所有 `PostInit` 子任务入队（`WorldBoxMod.cs:180-196`），从而保证全局两阶段栅栏。
- **Feature 内的拓扑调度**：`ModFeatureManager<T>` 把 mod 程序集内所有 `IModFeature` 按 `RequiredModFeatures`/`OptionalModFeatures` 构造成特征树，再展平为单链 `FeatureLoadPathNode`（`api/ModFeatureManager.cs:80-169`、`217-222`），沿链依次 `Init`（`190-206`）与 `PostInit`（`208-216`）。`Init` 时若必需特征未就绪则记错跳过（`281-304`）。
- **异步 I/O 队列（非模拟循环）**：`WorkshopDownloadQueue`（`services/WorkshopDownloadQueue.cs:69-120`）用 `async/await` 在 Unity 主线程串行处理下载，轮询间隔 `PollInterval = 250ms`、停滞超时 `StallTimeout = 90s`、空闲超时 `IdleTimeout = 15s`（`100-110`）；注释强调"只在主线程使用、无需锁"（`64-68`）。
- **并发日志回放**：后台编译线程写 `ConcurrentQueue`，主线程 `ConcurrentLogHandle.Update()` 每帧最多排空 32 条（`services/LogService.cs:42-68`），本质上是把多线程日志"对齐"到 Unity 主线程。

## 3. 世界生成与环境模拟

**不适用：NML 不实现地图/噪声/水文/气候/元胞自动机等世界生成与环境模拟。**

与宿主世界内容相关的扩展点集中在"资源与原型数据覆盖"而非修改生成算法：

- **资源查找拦截**：`ResourcesPatch`（`utils/ResourcesPatch.cs`）维护一棵路径树 `ResourceTree`，用 Harmony 对 `Resources.Load(string, Type)` 与 `Resources.LoadAll(string, Type)` 打 Prefix/Postfix（`157-245`）。Postfix 在宿主原生结果上追加/替换树中对象，Prefix 归一化含 `..` 的路径。树在 `Initialize()` 时先收集 `SpriteAtlasUI` 全部精灵到 `ui/special/{name}`，并反射调用 `InternalResourcesGetter` 中所有返回 `Sprite` 的无参方法（`41-62`）。这意味着**任何使用该路径的宿主资源查询都能被 mod 覆盖**，等效于不改游戏文件的"资源虚拟文件系统"。
- **mod 资源布局**：`GameResources`（编辑器下 `Resources`）与 NCMS 的 `GameResourcesReplace` 目录下的文件按相对路径加入资源树（`ModCompileLoadService.cs:420-424`、`ResourcesPatch.cs:115-124`、`constants/Paths.cs:118-123`）：图片按 `SpriteLoadUtils.LoadSprites` 加载（读取 `.meta` 的 SpriteSheet YAML，`utils/SpriteLoadUtils.cs:44-80`），`.wav` 进 `CustomAudioManager` 的 `AudioWavLibrary`（可带同名 `.json` 的 `WavContainer` 描述音量/循环/3D 模式，`ResourcesPatch.cs:87-106`），`.asset`/`.trait` 文件收集到 `AssetLinker.AssetFilePaths` 稍后反序列化（`ResourcesPatch.cs:345-349`）。
- **AssetBundle**：`AssetBundles/{win,linux,osx,android/and,ios}/` 按平台加载（`ResourcesPatch.cs:126-155`、`utils/AssetBundleUtils.cs:10-40`；文件内 `TODO: Read from manifest file and load in order.`，`AssetBundleUtils.cs:256`）。
- **世界级行为资产**：`AssetLinker.LinkWorldBehaviourAsset` 为 `WorldBehaviourAsset` 创建 `WorldBehaviour` 实例（`utils/AssetLinker.cs:710-714`）；`LinkBiomeAsset` 调用 `AssetManager.biome_library.addBiomeToPool`（`635-638`）。这些是 NML 触及"世界规则/群系"层面的少数入口。
- **若要改生成算法**：NML 当前不提供专门钩子，mod 只能自行 Harmony 补丁宿主方法；README 路线图第 4 项"Assembly-CSharp mod support(modify game code)"正说明直接替换/修补游戏程序集尚未成为一等能力（`README.md:112`）。

## 4. 实体、AI 与任务系统

**不适用：NML 不包含实体表示、需求/行为树、任务队列、寻路或群体行为。**

NML 对宿主实体与模拟对象的接触面停留在**原型资产表与序列化数据**，可视为其"对 WorldBox 内部类的封装"主体：

- **资产链接器分派机制**：`AssetLinker.LinkAsset` 用反射按资产运行时类型名查找静态方法 `Link{TypeName}`，找不到再查用户注册的 `CustomLinkers`（`utils/AssetLinker.cs:78-105`）。已有链接器覆盖：`GenerateZombie`、`LinkWithAchievment`、`LinkActorAsset`、`LinkArchitectureAsset`（含为文明自动生成 `order_*` 建筑资产与 `BuildingFundament`）、`LinkPhenotype`、`LinkEquipmentAsset`、`LinkItemModAsset`、`LinkAugmentationAsset`、`LinkSubspeciesTrait`、`LinkBaseTrait<A>`、`LinkActorTrait`、`LinkClanTrait`、`LinkCultureTrait`、`LinkKingdomAsset`、`LinkBuildingAsset`、`LinkBiomeAsset`、`LinkSpellAsset`、`LinkStatusAsset`、`LinkHotkeyAsset`、`LinkWorldBehaviourAsset`（`AssetLinker.cs:133-714`）。链接器做的事是把反序列化资产里的"ID 引用"解析为运行期对象、补派生字段/布尔快捷标记、把资产加入各 `AssetManager.*` 库。
- **库的动态监听**：`AssetExtension.ForEach<TAsset, TLibrary>` 先遍历当前 `pLibrary.list`，再用 Harmony 给 `AssetLibrary<TAsset>.add` 挂 Postfix，使之后新增资产也触发回调（`general/game/extensions/AssetExtension.cs:18-64`）。这是"事件化"游戏资产库的轻量做法。
- **实体/系统级自定义数据**：`DataExtension` 扩展宿主 `BaseSystemData`，以 `custom_data_string` 的 key/value 存 JSON，外层为 `SerializedCustomData{ModId, DataVersion, Data}`，要求实现 `ICustomData`（`general/game/extensions/DataExtension.cs:8-103`）；`BasicCustomData<T>` 明确标注无版本支持、不推荐复杂场景（`105-150`）。这把 mod 数据持久化嵌入宿主存档机制，而不改存档格式。
- **资产自动入册**：`ModAssetFeature<TAsset>` 在 `Init` 后从 `AssetManager._instance._list` 中按 `AssetLibrary<TAsset>` 类型查找库并 `add`（`api/features/ModAssetFeature.cs:18-27`）；`ModFeature` 以依赖类型约束 `ModGodPowerButtonFeature<TGodPowerFeature, TPowersTabFeature>`、`ModWindowButtonFeature` 等组合（`api/features/ModGodPowerButtonFeature.cs:10-29`）。
- NML 源码本身几乎不读写 `Actor`/`WorldTile` 等运行期实体（对全仓做标识符统计：`Actor`/`Kingdom` 作为独立类型名 0 次，`World.world` 1 次、`MapBox` 1 次；宿主访问集中在 `AssetManager`、`LocalizedTextManager`、`PowerButton`、`PowersTab`、`ScrollWindow` 等资产与 UI 类型）。实体/AI 逻辑的扩展由 mod 通过编译期引用 `Assembly-CSharp-Publicized.dll` 直接完成，而非 NML 封装。

## 5. 宏观系统

**不适用：NML 不实现国家/文明/文化/宗教/经济/人口/战斗等宏观规则。**

可观察到的宿主宏观系统接口仅限资产与名称引用：

- `LinkKingdomAsset`：为新 `KingdomAsset` 添加 `everyone` 标签；若 `friendship_for_everyone && !brain`，向库内所有资产 `addFriendlyTag(Asset.id)`；默认颜色回退到 `Library._shared_default_color`（`utils/AssetLinker.cs:593-616`）。
- `LinkCultureTrait`/`LinkClanTrait`/`LinkSubspeciesTrait` 通过 `LinkBaseTrait<A>` 统一处理"默认给哪些 `ActorAsset`""对立特质""移除特质""随机池权重"（`AssetLinker.cs:437-592`）。
- 宿主宏观数据结构名从链接器可窥见一斑：`AssetManager.actor_library`、`architecture_library`、`buildings`、`subspecies_traits`、`traits`、`clan_traits`、`culture_traits`、`kingdoms`、`biome_library`、`decisions_library`、`hotkey_library`、`items_modifiers`、`achievements`、`options_library`、`power_tab_library`、`window_library`（`utils/AssetLinker.cs`、`general/PowerButtonCreator.cs:187-236`、`general/WindowCreator.cs:53-56`、`general/ui/tab/TabManager.cs:219-226`）。这些是"商业游戏内部数据表通过 publicized 程序集对 mod 开放"的直接证据。
- NML 自身唯一针对宏观/世界流程的补丁是 `MapBox.clearWorld` 的 Prefix，用于在清空世界时停止并清空自定义音效通道（`utils/SoundUtils.cs:266-275`）。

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

`ModDeclare(string pFilePath)`（`:102-138`）用 `Newtonsoft.Json` 反序列化后 `UpdateFrom`，并通过路径分段识别 Workshop 目录结构 `workshop/content/1206560/{itemId}`，自动设置 `IsWorkshopLoaded` 与 `SteamId`。`Save()` 会把对象写回 `mod.json`（`:401-413`，用于上传时刷新标签等，见 `ModWorkshopService.cs:59`）。

### 6.2 `ModDependencyNode` / `ModDependencyGraph`（`utils/ModDependencyUtils.cs:9-202`）

- 节点字段：`mod_decl`、`depend_on`（含可选依赖）、`necessary_depend_on`（仅硬依赖）、`depend_by`、`DesiredEnabled`（跨会话的启用意图）、`Loaded`（本会话是否已加载）。
- 图用 `HashSet<ModDependencyNode> nodes` + `Dictionary<string, ModDependencyNode> node_map`（`:109-139`）；`RebuildEdges()` 每次都清空并重建三类边（`:166-201`），避免增量维护出错。
- `ParseDepenNameToPreprocessSymbol`：非字母数字且 `(int)ch <= 256` 的字符替换为 `_`，其余 `ToUpper`（`:206-215`）。同一函数既生成 UID 也生成 C# 预处理符号，所以 `OptionalDependencies` 的名称可直接在 mod 源码中作为 `#if <UID>` 条件编译符号（`ModCompileLoadService.cs:988`）。
- 拓扑分层 `PartitionModsCompileStagesFromDependencyTopology`（`:247-304`）：Kahn 算法逐层剥离入度为 0 的节点；同层按 UID 排序保证确定性（`:254`、`267`、`273`）；若仍有剩余（环）则把它们作为一个额外阶段返回（`:298-301`），而启用计划阶段的 DFS 会先检测并拒绝环（`ModDepenSolveService.cs:185-197`）。

### 6.3 `ModEnablePlan`（`services/ModEnablePlan.cs:5-20`）

字段：`RequestedRoots`、`AutoEnabledNodes`、`PlannedEnabledNodes`（三个 HashSet）、`LoadOrder`（拓扑排序后的节点列表）、`DesiredEnabledSnapshot`（操作前每个 mod 的启用快照，用于回滚）、`FailureReason`/`HasFailure`。这是一个事务对象：计划阶段只计算，不落盘；成功后 `CommitEnablePlan` 才写 `DesiredEnabled` 与禁用记录（`ModDepenSolveService.cs:84-96`），失败则 `RollbackEnablePlan` 按快照恢复（`:98-109`）。

### 6.4 `ModCompilationCache`（`api/ModCompilationCache.cs:3-37`）

持久化到 `NML/mod_compile_records.json`，字段：`dependencies`、`optional_dependencies`、`disabled`、`mod_id`、`compile_environment`、`timestamp`（源文件最新修改时间）、`compile_timestamp`（最近成功编译时间，UTC Ticks）。`ModInfoUtils.doesModNeedRecompile`（`utils/ModInfoUtils.cs:715-747`）在以下任一情况返回真：无缓存、编译产物不存在、`compile_environment` 变化（平台 + 游戏版本符号签名）、硬/可选依赖集合变化、源码更新时间变新、任一依赖的 `compile_timestamp` 晚于自身编译时间。旧版 `disabled_mods.txt` 在初始化时迁移进缓存的 `disabled` 字段并删除旧文件（`ModInfoUtils.cs:54-69`）。

### 6.5 `ModConfig` 的 Schema/State 双结构（`api/ModConfig.cs`）

- `ModConfigItem` 字段：`Type`（`SWITCH`/`SLIDER`/`TEXT`/`SELECT`/`INT_SLIDER`，`:12-44`）、`Id`、`IconPath`、`BoolVal`/`TextVal`/`FloatVal`/`IntVal` 及各自 Min/Max、`CallBack`（"Type:Method" 字符串，用 `AccessTools.Method` 解析并反射调用静态回调，`:121-124`、`:166-178`）。`SetValue` 调用回调失败会回滚旧值并记日志（`:157-313`）。
- `ModConfig` 为 `Dictionary<string, Dictionary<string, ModConfigItem>>` 分组结构（`:345-348`）。`MergeWith(default)` 把"默认配置只当 schema、持久配置只当 state"重新组合：`ExtractSchema`/`ExtractState`/`ComposeConfig`/`ComposeItem`/`ResolveState`/`TryConvertStateValue`（`:423-550`），从而**删除默认中已不存在的项、保留仍存在项的用户值，并支持类型变化时的宽松转换**。兼容旧格式（整个 `List<ModConfigItem>` 含 schema 与值，`:377-411`）。`Save` 用临时文件 + `File.Replace`/`File.Move` 原子替换（`:759-786`）。

### 6.6 资源树与其它结构

- `ResourceTree`：`Dictionary<string, Object> direct_objects`（小写路径直查缓存）+ 根节点 `ResourceTreeNode{children, objects, parent}`（`utils/ResourcesPatch.cs:247-426`）。路径按 `/` 分段、支持 `..` 与 `.`；`GetAllObjects` 用 BFS 收集子树并按 `Type.IsInstanceOfType` 过滤（`:399-425`）。
- `AssetLinker`：`List<Asset> Assets`、`Dictionary<Type, Linker> CustomLinkers`、`List<string> AssetFilePaths`（`utils/AssetLinker.cs:14-16`）。
- 容器选型：[归纳] 多线程会写的缓存全部使用 `ConcurrentDictionary`（`ModInfoUtils` 的 `mod_compilation_caches`、`mod_last_update_timestamps`；`NativeLibraryManager.Libraries`；`GitIgnoreUtils.rule_set_cache`；`CompileSessionContext.ModReferences`），遍历/访问集合多为 `HashSet`（去重），队列用 `Queue`/`ConcurrentQueue`，并配 `PriorityQueue`/`HashList` 小工具（`utils/PriorityQueue.cs`、`utils/Collections/HashList.cs`）。

### 6.7 精炼代码：依赖符号与编译判定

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

## 7. 架构范式与解耦机制

### 7.1 范式组合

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

所有静态补丁统一使用 Harmony ID `"wbom.nml"`（`constants/Others.cs:9`）；`AssetExtension` 使用 `"NeoModLoader.ForEach"`（`AssetExtension.cs:49`）。

### 7.3 关键解耦手法

- **清单与实现分离**：`ModDeclare` 只描述"是什么"，`IMod`/`BasicMod<T>`/`VirtualMod`/`BepinexMod`/`AttachedModComponent` 各自描述"怎么加载"。BepInEx 插件并不由 NML 实例化，而是以 `VirtualMod`/`BepinexMod` 包装成只读条目（`api/BepinexMod.cs:7-27`、`ModCompileLoadService.cs:584-618`）。
- **三类 mod 发现路径**：NEOMOD（源码在 `Mods`/`NativeMods`/Workshop 目录，`mod.json` 驱动）、COMPILED_NEOMOD（目录里已有 `.dll` 时自动跳过编译，`ModCompileLoadService.cs:796-807`）、BEPINEX（扫描 `AppDomain` 中位置在 `BepInEx/plugins/<子目录>/` 且引用 `Assembly-CSharp` 的程序集，检查 `[AssemblyTitle]` 用 `AssemblyCompany`、`AssemblyVersion`、`AssemblyDescription` 构造声明，`ModInfoUtils.cs:482-579`）、RESOURCE_PACK（类型保留但 `LoadMod` 会抛异常，`:223-226`）。
- **publicized 程序集作为"隐式 ABI"**：`UsePublicizedAssembly=true` 时编译引用 `NML/Assembly-CSharp-Publicized.dll`（游戏私有成员公共化版本，4.5 MB，内嵌于 NML，`NeoModLoader.csproj:195-203`、`ModCompileLoadService.cs:713-714`、`962-965`）。mod 与 NML 自身因此可以写 `tab._power_buttons`、`window.titleText`、`ScrollWindow._all_windows`、`LocalizedTextManager.instance._localized_text`、`Config.game_loaded` 等直接强类型访问（`general/ui/tab/TabManager.cs:244-256`、`general/WindowCreator.cs:27-56`、`general/LM.cs:70`、`WorldBoxMod.cs:89`）。**运行时可见性如何放行在本仓库内无处理代码**（仅解包该 DLL）：[推断] 依赖 WorldBox 的 Mono 原生 mod 加载机制/运行时不对 mod 程序集做强名称可见性检查，或宿主原生加载器以该公共化程序集替代原程序集。
- **可选依赖 = 预处理符号 + 可降级编译**：存在且可用的可选依赖既作为编译引用，又把其 UID 变体加为预处理符号（`ModCompileLoadService.cs:978-989`）；若带可选依赖编译失败，则去掉它们再编译一次（`:809-844`）。这使 mod 能"有则集成、无则降级"。
- **特征依赖图替代硬编码顺序**：见 2 节 `ModFeatureManager`；特征可跨类型通过 `GetFeature<T>()` 取用，但必须先声明在 `RequiredModFeatures`（`ModFeatureManager.cs:45-50`、`ModFeatureRequirementList.cs`）。
- **命名空间与目录隔离**：所有 NML 类型位于 `NeoModLoader.*`；NCMS 兼容类型用 `NCMS`、`NCMS.Utils`、`ReflectionUtility`、`BepInEx`、`ModDeclaration` 等原命名空间，并全部标注 `[Obsolete("Compatible Layer will not be maintained and be removed in the future")]`。

## 8. 性能优化、并发与 GPU

- **阶段内并行编译**：`CompileModNodes` 把节点按依赖拓扑分成阶段，每阶段用 `Parallel.ForEach`，并发度 `Math.Min(stage.Count, Math.Max(1, Environment.ProcessorCount - 1))`（`services/ModCompileLoadService.cs:634-645`）；阶段间是硬栅栏，前一阶段产物 `MetadataReference` 汇入 `context.ModReferences` 供下一阶段使用（`:636-637`、`647-667`）。选择 `ProcessorCount - 1` 显然是为了给主线程留一个核。
- **共享编译会话**：`CompileSessionContext` 缓存默认引用（`ManagedPath/*.dll` + `NMLAssemblies/*.dll` + `NeoModLoader.dll`，`:695-711`）、公共化引用、`ModReferences`（ConcurrentDictionary）与 `LoadedAdditionalReferences`（避免重复 `Assembly.LoadFrom` 同一文件名，`:1109-1140`）。
- **增量重编译判定**：见 6.4；`getModNewestUpdateTimestamp` 扫描时排除 `.` 开头文件/目录、`CompileIgnoreSearchDirectories`（`bin/obj/Properties/packages/...`、`GameResources`、`GameResourcesReplace`、`AssetBundles`，`constants/Paths.cs:153-157`）和 mod 自身 `.gitignore` 规则（`utils/ModInfoUtils.cs:771-790`、`utils/GitIgnoreUtils.cs:1-60`），并以 `NMLModPath` 的写入时间作为下限（NML 更新会触发全量重编）。结果按目录缓存到 `ConcurrentDictionary<string,long> mod_last_update_timestamps`；源码注释明确"并行编译下宁愿冷缓存重复扫描也不愿竞态"（`ModInfoUtils.cs:774-776`）。
- **编译环境签名**：`GetCompileEnvironmentSignature()` 串接平台符号（`NML_WINDOWS`/`NML_LINUX`/`NML_UNIX`/`NML_MACOS`/`NML_ANDROID`/`NML_IOS`）与游戏版本符号（`NML_GAME_VERSION_<规范化版本>` 及 `NML_GAME_VERSION_<主>_<次>`，`ModCompileLoadService.cs:847-928`）。平台或游戏版本变化会自动失效缓存。
- **Roslyn 产物写盘**：`Compilation.Emit` 先输出到 `MemoryStream`，成功后再写入 `CompiledMods/{UID}.dll` 与 `.pdb`（PortablePdb），设置 `deterministic: true`、`allowUnsafe: true`（`:1051-1096`）。
- **反射热路径缓存**：`RF` 用三层 `Dictionary<Type, Dictionary<string, Delegate>>` 缓存表达式树编译出的方法委托、字段 getter/setter（`general/RF.cs:29-31`、`utils/ReflectionHelper.cs:28-162`）；`ResourcesFinder` 按类型缓存已实例化对象（`general/ResourcesFinder.cs:11-67`）；`SpriteLoadUtils` 缓存单图；`WorkshopItemStateCache` 按状态失效（`ModDownloadService.cs:24-27`、`83-95`）。
- **并发日志与对象池**：`LogService` 用 `ConcurrentQueue<WrappedMessage>` + 容量 100 的 `ConcurrentBag` 对象池，后台线程调用 `LogInfoConcurrent` 等；主线程每帧最多 32 条（`services/LogService.cs:38-68`、`103-146`）。单元测试环境用 `PullAllConcurrentLogToCurrentThread()` 同步排空（`:73-94`）。
- **对象池 UI**：`AbstractListWindow` 用 `ObjectPoolGenericMono<AbstractListWindowItem<TItem>>` 复用列表行（`api/AbstractListWindow.cs:39-65`）；`ModConfigureWindow` 对配置网格与项建池（`ui/ModConfigureWindow.cs:17-18`、`47-48`）。
- **热重载的 IL 重写**：`ModReloadUtils` 用 Mono.Cecil 读新旧程序集、对方法体做指纹（`GetMethodBodyFingerprint`：局部变量、每条指令 OpCode 与操作数指纹、异常处理器，`utils/ModReloadUtils.cs:804-866`），仅对带 `[Hotfixable]` 且指纹变化的方法及其调用的编译器生成方法重新生成 `DynamicMethod`/包装委托（`:1008-1042`、`1427-1499`），再以 `new Detour(oldMethod, newMethod)` 替换（`:1501-1518`）。为保持静态状态连续，重发射时把旧程序集内的成员引用解析回旧运行期成员（`:897-929`）。
- **GPU**：不涉及 GPU 计算/渲染管线；唯一 GPU 用途是用 `RenderTexture` + `Graphics.Blit` 缩放并合成 Workshop 缩略图上的 AI 徽章（`services/ModWorkshopService.cs:237-371`）。UI 文本有 8000 字符上限注释（Unity `Text` 约 16k 限制，`ui/ModInfoWindow.cs:21-22`）。

## 9. 存档、序列化、数据驱动与 Mod

本仓库本身就是"商业游戏的 Mod 子系统"，其数据流可逐项对照通用 Mod 框架需求：

### 9.1 Mod 发现与安装
- `findAndPrepareMods()`（`utils/ModInfoUtils.cs:172-268`）依次扫描 `Paths.ModsPath`（除非检测到 NCMS——其 `NCMSHere()` 实现恒返回 `false`，`:183-187`）、`Paths.NativeModsPath`、Steam Workshop 目录 `GamePath/../../workshop/content/1206560`（`constants/Paths.cs:133-134`）。遇到 `.zip/.7z/.rar/.tar/.tar.gz/.mod` 自动解压：解到临时目录，递归找 `mod.json`，以 `ModDeclare.UID` 为目录名复制到 `ModsPath` 并删除压缩包（`ModInfoUtils.cs:72-140`、`142-170`）。重复 UID 只保留第一个（`:160-164`）。Workshop 中 `NEOMOD` 纳入 mod 列表并补 `RepoUrl`，`BEPINEX` 则排队建立到 `BepInEx/plugins/<Name>` 的目录链接（`:217-245`）。
- NCMS 兼容：若某 mod 源码任意类声明含 `ModEntry` 特性，编译期追加注入的全局 `Mod` 类源码并把 `EmbededResources/` 打成清单资源（`ModCompileLoadService.cs:1013-1047`、`NCMSCompatibleLayer.cs:119-131`）；加载时若类型有 `[ModEntry]`，为其加 `AttachedModComponent` 并把全局 `Mod.Info`、`Mod.GameObject` 填好（`ModCompileLoadService.cs:249-256`）。

### 9.2 持久化文件一览

| 文件 | 位置 | 内容 / 格式 |
|---|---|---|
| `mod.json` | 每个 mod 目录 | `ModDeclare` JSON（`Paths.cs:104`） |
| `mod_compile_records.json` | `NML/` | `Dictionary<UID, ModCompilationCache>`（含 `disabled`、`compile_environment`、时间戳、依赖快照，`ModInfoUtils.cs:29-70`、`680-712`） |
| `mods_config/{UID}.config` | `persistentDataPath/mods_config` | `ModConfig` 分组 JSON（`BasicMod.cs:154-171`、`ModConfig.cs:759-786`） |
| `disabled_mods.txt` | `NML/` | 旧版禁用列表，启动时迁移后删除（`Paths.cs:99`、`ModInfoUtils.cs:54-69`） |
| `tab_order_records.json` | `NML/` | 样式/布局记录路径（`Paths.cs:89`；本版 `WrappedPowersTab` 以运行时重排替代） |
| `commit` | `NML/` | 内嵌构建 commit（`WorldBoxMod.cs:359`） |
| `PCInputConfig.json` | `persistentDataPath` | `PCButtonSettings` 虚拟按键配置（`Paths.cs:64`、`PCInputSystem.cs:583`、`896`） |
| `Locales/*.json|*.csv` | mod 目录 | 键值本地化（`ModCompileLoadService.cs:102-142`） |
| `default_config.json` | mod 目录 | 配置 schema 与默认值（`Paths.cs:109`） |
| `.asset`/`.trait` | `GameResources/` | `SerializableAsset` JSON，反序列化为宿主 `Asset` 子类（`AssetLinker.cs:119-131`、`utils/SerializableAsset.cs`） |
| `*.wav` + `*.json` | `GameResources/` | 自定义音频与 `WavContainer` 参数（`ResourcesPatch.cs:87-106`） |
| `Native/order.json` | mod 目录 | 原生库加载顺序（`NativeLibraryManager.cs:204-222`） |

### 9.3 本地化管线
`LM`（Localization Manager）维护 `Dictionary<string, Dictionary<string,string>> locales`。支持 JSON（`{"key":"value"}`）与 CSV（首行为语言列，`str2esc` 支持 `\n\r\t\"\\` 等转义，`:152-186`）；`ApplyLocale(language, updateTexts)` 把该语言词条和缺失的默认语言（`en`）词条写入宿主 `LocalizedTextManager.instance._localized_text`，可选 `updateTexts()`（`:285-332`）。NML 自身 38 个语言包作为程序集资源内嵌并在启动时 `LoadLocales`（`WorldBoxMod.cs:214-225`）。`LocalizedTextManager` 的两个 Harmony Postfix 保证切换语言后 mod 翻译不被冲掉（`LM.cs:337-354`）。

### 9.4 版本检查现状（研究重点核对）
- **编译期**：只有平台与宿主版本宏（9 节 8.2），没有最低版本语义。
- **清单层**：`Version` 仅用于显示（`ModDeclare.GetDisplayVersion`）与 `ParseVersion` 扩展方法；全仓无 `ParseVersion` 调用点（grep 仅定义于 `api/ModDeclare.cs:421-436`），因此**依赖项没有版本约束/冲突校验**，`Dependencies` 只匹配 UID。
- **目标游戏构建**：`targetGameBuild` 未校验。
- **缓存失效**：通过 `compile_environment`（含 `Application.version` 规范化符号）实现"游戏更新后自动重编译"（`ModInfoUtils.cs:721`、`ModCompileLoadService.cs:881-900`）。
- **mod 自身数据**：`SerializedCustomData` 有 `ModId` 与 `DataVersion` 字段，但只作用于存档内自定义数据，与 mod 版本升级无关（`DataExtension.cs:60-103`）。

### 9.5 启用/禁用与加载阶段语义
- 禁用仅持久化：`DisableMod` → `ModDepenSolveService.SetModDesiredEnabled(false)`，写 `disabled` 标记与 `ModState.DISABLED`（未加载时）（`ModCompileLoadService.cs:576-579`、`ModDepenSolveService.cs:118-135`；`ModManagerService.cs:75-85`）。**已加载 mod 不会被卸载**——`InstalledMod.ResolveStatus` 明确注释"NML cannot unload a mod, so disabling a loaded one takes effect at the next start"（`services/InstalledMod.cs:80-84`）。
- 启用：若尚未加载，`TryEnableMod` → `TryCompileAndLoadModAtRuntime`：`BuildRuntimeEnablePlan`（含自动拉起依赖）→ 编译计划内全部节点 → 逐个加载（已加载则跳过并 `MarkModLoaded`）→ 任一失败即 `RollbackEnablePlan` → 全部成功 `CommitEnablePlan` 并保存记录（`ModCompileLoadService.cs:480-574`、`556-574`）。若已加载则只提交启用计划（处理依赖冲突检查）（`:559-571`）。
- 启动时：`BuildStartupEnablePlan` 对所有 `DesiredEnabled` 的节点逐一构造计划并合并，单个失败记录 `FailReason` 但不阻断其他（`ModDepenSolveService.cs:21-67`）；加载完成后校验所有 `RequestedRoots` 已加载才 `CommitEnablePlan`（`WorldBoxMod.cs:165-175`）。

### 9.6 资源与资产数据驱动
- `AssetLinker` 在 `AddAssets()` 中先反序列化 `AssetFilePaths`（`LoadFile`：`JsonConvert` → `SerializableAsset.ToAsset(..., GetAssetFromName(扩展名))`，类型解析为 `Type.GetType(Name + ", Assembly-CSharp, Version=0.0.0.0, ...")`），再对所有资产 `AddToLibrary`（遍历 `AssetManager._instance._list`，按库的泛型字段 `t` 的 `FieldType` 匹配资产类型并反射调用 `add`），最后 `LinkAssets()` 触发每个 `Link<TypeName>`（`AssetLinker.cs:20-115`、`119-131`）。
- 配套的 `ModFeature` 家族让 mod 以"声明依赖 + 实现 `InitObject`"的方式创建资产/GodPower 按钮/窗口按钮，不必手写注册顺序（`api/features/*.cs`）。

### 9.7 热重载
仅当游戏处于开发者模式且 mod 实现 `IReloadable`（`ModManagerService.CanReload`：`Config.isEditor && ModReloadService.CanReload`，`services/ModManagerService.cs:138-141`；`ModReloadService.cs:16-19`）。流程 `ModReloadService.HotfixMethods`：`Prepare`（备份旧 dll 为 `.bak` 并以 Cecil 读取，`ModReloadUtils.cs:44-92`）→ `CompileNew`（强制重编并建立旧方法/字段身份表，`:94-110`）→ `PatchHotfixMethodsNT`（加载新程序集，筛选 `[Hotfixable]` 且方法体变化的方法，收集其调用的同程序集编译器生成方法，重发射 IL 生成替换方法并 `Detour`，`:1070-1265`）→ 成功后 `ReloadResources` + `ReloadLocales` + `pMod.Reload()`（`ModReloadService.cs:45-54`）。限制：泛型热修复仅做定义级 Detour 且值类型实例化可能仍用旧 JIT 体（`ModReloadUtils.cs:721-751`）；async/迭代器状态机方法体变化无法热修（`:753-782`）；闭包类等无法重发射的非静态方法需重启（`:1181-1221`）。

### 9.8 分发：Steam Workshop
- `ModWorkshopService.Init` 从宿主 `SteamSDK.steamInitialized` 反射取初始化 `Promise`，按平台选 `ModWorkshopServiceWindows`/`Unix` 后端（`ModWorkshopService.cs:26-37`；Windows 用 `extern alias winsteamwork`，Unix 用 `unixsteamwork`，`NeoModLoader.csproj:48-55`）。
- 上传：`UploadMod` 把 mod 文件（遵守 `.gitignore` 与内置忽略目录）复制到 `SaveManager.generateMainPath("workshop_upload_mod") + UID`，写 `mod.json`，生成缩略图（可选叠加 AI 徽章），用 Facepunch `Editor.NewCommunityFile` + `WithTag`（AI 标签与分类标签）+ `SubmitAsync(progress)` 上传或编辑（`ModWorkshopService.cs:47-78`、`ModWorkshopServiceWindows.cs:76-129`）。AI 披露会同步写入描述（`BuildAIDisclaimer`、`UpdateDescriptionDisclaimer` 用正则替换旧段落，`ModWorkshopService.cs:80-175`）。
- 浏览/下载：`WorkshopCatalog` 每会话拉取全部页（`MaxPages=40`，约 4 页 × 50）后在本地过滤排序（`services/WorkshopCatalog.cs:27-46`）；`ModListingQuery` 提供排序（`RecentlyUpdated/MostSubscribed/Trending/TopRated/Newest/Name`）、更新时间、安装状态、AI 内容过滤（`services/ModListingQuery.cs:3-62`）；下载队列串行 subscribe/start/poll/install，取消或失败会退订（`WorkshopDownloadQueue.cs:53-68`）。**新下载的 Workshop mod 一律保存为禁用**，由玩家在 Mod Hub 手动启用；已加载 mod 被更新/退订则标记 `RestartRequired`（`ModDownloadService.cs:204-227`、`112-126`、`InstalledMod.cs:76-93`）。

## 10. 表现层与交互/网络

- **UI 复用宿主预制体而非自绘**：`WindowCreator.CreateEmptyWindow` 实例化 `Resources.Load<ScrollWindow>("windows/empty")` 到 `CanvasMain.instance.transformWindows`，设置标题本地化键并注册进 `ScrollWindow._all_windows` 与 `AssetManager.window_library`（`general/WindowCreator.cs:25-59`）。`AbstractWindow<T>` 以静态 `Instance`/`WindowId` 管理单例，提供 `Init`/`OnFirstEnable`/`OnNormalEnable`/`OnNormalDisable` 生命周期与 `ContentTransform`/`BackgroundTransform`（`api/AbstractWindow.cs:10-105`）；`AbstractWideWindow<T>` 调整宽尺寸布局（`api/AbstractWideWindow.cs:10-35`）；`AbstractListWindow<T,TItem>` 提供带对象池的自动列表（`api/AbstractListWindow.cs:31-80`）；另有 `AutoLayoutWindow<T>`、`MultiTabWindow`、布局组扩展（`general/ui/window/*`）。
- **Mod Hub 统一窗口**：`ModHubWindow` 在原生 `ScrollWindow` 上隐藏原始内容，挂入 `ModManagerPage`（已装 mod 管理）与 `ModBrowserPage`（Workshop 浏览），重建宿主 `WindowMetaTabButtonsContainer` 并添两个 `WindowMetaTab`（`ui/ModHubWindow.cs:10-69`）；入口按钮 `NML_ModsList` 由 `UIManager.init` 加到 `PowerTabNames.Main`（"main" Tab）第 22 位（`ui/UIManager.cs:21-25`、`general/PowerTabNames.cs:7`）。
- **Tab 重建与补丁**：`TabManager` 通过硬编码层级路径 `CanvasBottom/BottomElements/BottomElementsMover/TabsButtons` 与 `.../Content/Power Tabs` 定位容器（`general/ui/tab/TabManager.cs:23-28`）；`_checkNewTabs` 每 1 秒比对子按钮数，用名称模糊清洗（`newtab/new_tab/tab/...`，`:45-48`、`111-131`）把外来 Tab 与按钮配对，再按 `shrink_coef=0.79`、`tab_count_each_line=14`、`default_tab_width=43`、`default_tab_height=18` 的指数收缩公式重排成多行（`:138-175`）。`CreateTab` 克隆 `Button_Other` 与 `PowersTab` 预制体，注册进 `AssetManager.power_tab_library`，清空按钮并重建邻接（`:202-267`）。`WrappedPowersTab` 以分组（`ButtonGroups`/`CustomRectGroups`）实现自动换行双列排布（`general/ui/tab/WrappedPowersTab.cs:97-199`），各原版 Tab 映射到分组名（如 `TabMain` 的 `world_info/rebuild/game_setting/others/custom`，`general/ui/tab/TabMain.cs:5-18`）。`ReconstructedVanillaTab.Init()` 在 `InitTab()` 后直接 `return;`（`ReconstructedVanillaTab.cs:20-23`），因此原先追踪并重排原版按钮的逻辑处于停用状态。
- **GodPower 按钮构造**：`PowerButtonCreator` 从宿主预制体 `world_laws`（窗口按钮/简单按钮）、`inspect`（GodPower）、`map_kings_leaders`（开关按钮）克隆并改 `PowerButtonType`（`Window`/`Library`/`Active`/`Special`），开关按钮维护 `PlayerConfig.dict`/`PlayerOptionData`、`AssetManager.options_library` 与 `PowerLibrary.disableAllOtherMapModes`（`general/PowerButtonCreator.cs:28-271`）。`GetTab` 先试旧层级路径，失败后在 `Resources.FindObjectsOfTypeAll<PowersTab>()` 中按名称查找，注释标明 "Fast path (valid up to 0.51.0)" 与 "Fallback (0.51.1+)"（`:278-298`）——这是宿主 UI 变更导致补丁易碎的直观证据。
- **输入适配**：`PCInputSystem`（命名空间 `NeoModLoader.AndroidCompatibilityModule.PCInputSystem`）在移动端用可编辑矩形虚拟按键 + `MouseSystem` 模拟 PC 输入，状态机 `KeyState{Pressed, Hold, LetGo, None}`，模式 `Mode{None, Editing, Mouse}`，配置持久化到 `PCInputConfig.json`（`services/PCInputSystem.cs:194-256`、`535-566`、`583`、`892-896`）。
- **音频**：`CustomAudioManager` 通过 FMOD Core（`RuntimeManager.StudioSystem.getCoreSystem`）建立 SFX/Music/UI 三个 ChannelGroup，接管宿主 `MusicBox.playSound`/`playDrawingSound`，在后缀中按 `SoundMode`（Basic/Stereo3D/Mono3D）设置位置/音量/循环，`RuntimeManager.Update` 中维护活跃通道（`utils/SoundUtils.cs:100-225`）。
- **网络**：仅 Steamworks（浏览/订阅/下载/上传/作者名/缩略图缓存），无多人同步、无回滚网络代码。`WorkshopThumbnails`、`WorkshopAuthorNames`、`WorkshopItemStateCache` 负责缓存与限流（`services/`、`utils/WorkshopThumbnails.cs`）。
- **外部安装入口**：启动参数可由 `ACmdModInstaller` 子类处理（`services/ExternalModInstallService.cs:7-26`、`utils/installers/GBModInstaller.cs`），把"游戏启动参数 → 安装 mod"做成可扩展点。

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

### Nice

16. **AI 生成内容披露**：manifest 字段 + 上传标签/描述/缩略图徽章 + 商店过滤（`ModDeclare.cs:330-359`、`ModWorkshopService.cs:131-175`、`ModListingQuery.cs:24-38`）。属于合规性设计。
17. **移动端 PC 输入模拟层**：以补丁拦截 `Input` 静态方法（`services/PCInputSystem.cs:11-183`）。仅在"PC 游戏移植移动端且不改源码"时有意义。
18. **Harmony 调试/剖析包装器**：`DebugService.Debugger<T>` 可批量给方法挂日志/计时/异常处理器，`HarmonyPatcher` 可逐类隔离补丁（`services/DebugService.cs:12-231`）。注意其中 `Transpiler` 构造参数被错赋为 `Postfix`（`:69`），迁移时修正。
19. **NCMS 兼容层**：若新引擎有前代加载器，可保留命名空间壳 + 源码语法检测 + 全局对象注入（`ncms_compatible_layer/NCMSCompatibleLayer.cs`）。代价中，长期维护成本高。
20. **命令行安装器接口**：`ACmdModInstaller.CheckInstall(param)` 允许从启动参数安装/更新 mod（`services/ExternalModInstallService.cs:17-25`）。

## 12. 避坑、失败教训与未竟之处

1. **对宿主 UI 层级/预制体名的硬编码极脆弱**：`TabManager` 写死 `CanvasBottom/BottomElements/...`（`TabManager.cs:23-28`）；`PowerButtonCreator.GetTab` 保存了两代路径的兼容分支（`PowerButtonCreator.cs:282-296`）；`WrappedPowersTab` 构造函数对找不到 Tab 的情况做空保护并注释"hierarchy changed in a newer WorldBox build"（`WrappedPowersTab.cs:34-40`）；`TabManager._checkNewTabs` 甚至用名字模糊匹配来识别新 Tab（`:45-48`、`111-131`）。**不要照抄**：自研引擎应提供语义化的 UI 注册表/节点 ID，插件通过 ID 而非路径/名字操作 UI。
2. **依赖 publicized 程序集 + Harmony 意味着没有 ABI 契约**：任何私有字段改名都会让补丁在运行时静默失效或抛异常；代码中散布"up to 0.51.0 / 0.51.1+"之类的版本分支即为代价。自研引擎应把"扩展点"设计成公开、稳定、带版本号的接口，而不是鼓励补丁私有成员。
3. **不能卸载 mod 是结构性限制**：`InstalledMod.cs:80-84` 明确"无法卸载"，禁用只能下次启动生效；热重载又受限于 `[Hotfixable]` 非泛型非 async 方法。自研引擎若想支持运行期禁用/替换，必须从插件隔离边界（例如可卸载的脚本运行时或独立进程/AppDomain 式隔离）开始设计。
4. **启用/禁用语义分裂**：运行中启用会立即编译并加载，禁用却只落盘下次生效；加载失败会留下 `FAILED` 状态与半写入记录（靠 `clearModCompileTimestamp` 与删 dll 兜底，`ModCompileLoadService.cs:163-176`、`306-308`）。自研引擎应给出统一、可解释的插件状态机并暴露给 UI。
5. **全局静态状态与单例**：`WorldBoxMod.LoadedMods/AllRecognizedMods/Transform`、`TabManager.tab_entries`、`ModReloadUtils._replacement_detours`、`AssetExtensionInternal._states` 都是静态的，测试与多实例/热重载隔离困难；`ModInfoUtils.findAndPrepareMods` 中 `NCMSHere()` 恒为 `false`（`ModInfoUtils.cs:183-187`）。迁移时应用依赖注入/上下文对象替代静态服务定位器。
6. **自动提权与安全边界**：链接 BepInEx 插件需要 `cmd.exe` `runas` 执行 `mklink /D`（`ModInfoUtils.cs:293-348`、`utils/SystemUtils.cs:15-23`），缺 BepInEx 时会从 GitHub 下载并解压 BepInEx 5.4.22（`ModInfoUtils.cs:350-425`）；同时任何放入 mods 目录的源码都会被编译执行。自研引擎必须明确权限模型、签名/来源校验与沙箱（至少默认禁用未签名插件、限制文件系统/网络权限）。
7. **过时注释与死代码**：`ModDeclare.IncompatibleWith` 注释称未实现但实际在 `ModDepenSolveService.cs:202-224` 生效；`TargetGameBuild` 确实未用；`IUnloadable` 标记 `[Obsolete("...useless...")]`（`api/IUnloadable.cs:6`）；`ReconstructedVanillaTab.Init()` 提前 `return` 使后续追踪逻辑不可达（`ReconstructedVanillaTab.cs:20-23`）；`DebugService.Debugger<T>` 构造中 `Transpiler = new HarmonyMethod(Postfix)` 写错参数（`DebugService.cs:69`）；`ModDeclareExtensions.ParseVersion` 无调用者；`SmoothLoader`/publicized 程序集运行机制依赖宿主而不在本仓。阅读时不能只信注释。
8. **并发注意事项**：编译在 `Parallel.ForEach` 中进行，所有共享状态必须线程安全；日志不能直接调 `UnityEngine.Debug.Log`（需经队列回放）；源码注释也承认冷缓存会重复扫描（`ModInfoUtils.cs:774-776`）。
9. **文本与 UI 限制**：`ModInfoWindow` 把描述截到 8000 字符以避开 Unity `Text` 约 16k 上限（`ui/ModInfoWindow.cs:21-22`）；大量 UI 代码在运行时创建 GameObject、手动布局，注释含中文乱码（`api/AbstractWindow.cs:41` 等 GBK 残留），说明编码与维护卫生问题。
10. **游戏类型限制**：README 说明标准移动版是 IL2CPP 不能正常注入，只有 Mono 版可用（`README.md:42`、`README.cz.md` 同义），iOS 还需越狱/启用 JIT（`README.md:49-54`）。依赖 Mono 反射与 IL 重写决定了其无法覆盖 IL2CPP 宿主。
11. **TODO 未竟**：`AssetBundleUtils.cs:256`（按 manifest 顺序加载）、`ModInfoUtils.cs:484`（BepInEx 重复检测）、`ModInfoUtils.cs:570`（`AssemblyVersionAttribute` 读取异常现象未明）、README 路线图第 3/4 项（管理原版 Tab 按钮、Assembly-CSharp mod 支持）。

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

## 14. 局限与未验证项

- **未读部分**：`ui/` 下大部分页面与预fab 实现细节（`ModUploadWindow.cs`、`ModUploadModeWindow.cs`、`ModBrowserPage.cs`、`ModHubListPage.cs`、`Meetprefab` 等）、`services/WorkshopCatalog.cs`/`WorkshopItemStateCache.cs`/`WorkshopAuthorNames.cs`/`WorkshopTags.cs`/`InstalledModQuery.cs` 后半、`utils/WorkshopThumbnails.cs`、`utils/HttpUtils.cs`、`utils/MobileStuff.cs`、`utils/SoundUtils.cs` 后半、`general/ui/window/*` 布局组细节、`api/ModConfig.SchemaEntries.cs`/`StateEntries.cs`/`ModConfigSelectOptionCodec.cs` 仅做结构确认、38 个语言包仅查了 `en.json` 键数（214）与前 40 键。`resources/assemblies` 与 `assembly-dependencies` 中的 DLL 为二进制，未反编译，因此宿主 WorldBox 的内部实现（`SmoothLoader`、`AssetManager`、`Assembly-CSharp-Publicized` 的生成方式等）只能按引用面推断。
- **推断项**（均已在正文标 `[推断]`/`[归纳]`）：`SmoothLoader` 是宿主加载界面任务队列；publicized 程序集在运行时的可见性放行机制；NML 由宿主"实验模式原生 mod 加载器"实例化为 MonoBehaviour；README 路线图已有部分落地；`UnityExplorerFix` 的动机。
- **文档与代码不一致**：`ModDeclare.IncompatibleWith` 与 `TargetGameBuild` 注释 "Not implemented yet"，前者实际已实现、后者仍未实现；README 所述"自动更新"相关文案已过时（代码中更新器被移除，仅删除遗留模块，`WorldBoxMod.cs:361-375`、`README.md:40`）；`ModWorkshopService` 标注 `[Experimental]`（`ModWorkshopService.cs:15`）但 Mod Hub 已作为主 UI 暴露。
- **未验证项**：未运行、未编译、未在游戏内验证任何行为；未验证 Steamworks 上传/下载、BepInEx 自动安装、Linux/macOS/Android/iOS 路径分支的实际表现；未验证 `Assembly-CSharp-Publicized.dll` 与当前游戏版本的匹配性；无官方 API 稳定性承诺文档（仅 Gitbook 外链 `README.md:19`）。本报告所有结论均来自静态源码阅读。
