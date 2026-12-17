# 31-neomodloader 精华提炼卡（ESSENCE）

> 每条：机制（带锚点）→ 设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。共 18 条，按"加载器—扩展面—工程化"排序。

### 精华 1：运行时 Roslyn 编译 + 内容/环境感知的编译缓存

- **机制**：源码 mod（`ModType.NEOMOD`）由加载器在游戏内用 Roslyn `CSharpCompilation.Create(...).Emit(...)` 编译为 `CompiledMods/{UID}.dll/.pdb`，`deterministic: true`、`allowUnsafe: true`（`services/ModCompileLoadService.cs:1051-1071`）；`ModCompilationCache` 记录依赖快照、`compile_environment`、`timestamp`、`compile_timestamp`（`api/ModCompilationCache.cs:3-37`），`doesModNeedRecompile` 在缓存缺失、产物缺失、环境变化、依赖集合变化、源码变新、依赖更晚编译时重编（`utils/ModInfoUtils.cs:715-747`）。环境签名由平台宏与游戏版本宏拼成（`services/ModCompileLoadService.cs:847-928`）。
- **设计洞察**：把"源码→程序集"变成宿主进程内的一个可缓存步骤，使 mod 分发可以只发源码；环境签名把"宿主更新/跨平台"自动折算为缓存失效，不用作者声明最低版本。
- **可迁移模式**：`CompileCacheKey = (uid, deps[], optionalDeps[], envSignature, newestSourceMtime)`；`envSignature = join(";", platformSymbols ∪ versionSymbols)`。
- **适用边界与代价**：依赖内置 Roslyn/System.Collections.Immutable 等约 10+ MB 程序集；只适用于 Mono/JIT，IL2CPP/AOT 不可用；`Application.version` 不可解析时只回退主次版本家族符号（`ModCompileLoadService.cs:881-900`）。无版本约束（依赖只有 UID）。
- **对自研 WorldBox-like 的落点**：若引擎支持 C# 脚本（如 .NET 宿主或 Godot Mono），直接复刻该缓存键；若用 Lua/JS，则对应"字节码/脚本缓存 + 引擎版本哈希 + 依赖图哈希"三元组。

### 精华 2：拓扑分层 + 阶段内并行编译

- **机制**：`PartitionModsCompileStagesFromDependencyTopology` 用 Kahn 算法逐层剥离入度为 0 的节点，同层按 UID 排序（`utils/ModDependencyUtils.cs:247-304`）；`CompileModNodes` 每层 `Parallel.ForEach`，并发度 `min(stage.Count, max(1, CPU-1))`，层间硬栅栏并把本层产物 `MetadataReference` 注入下一层（`services/ModCompileLoadService.cs:619-691`）。
- **设计洞察**：编译依赖只能在同层并行，层间必须等引用齐全；留下一个 CPU 核给主线程是隐含的响应性预算。
- **可迁移模式**：`stages = Kahn(selectedNodes)`；`for stage: Parallel.ForEach(stage, dop, compile); refs += producedRefs`。
- **适用边界与代价**：环不会死锁——`Partition...` 把剩余入度非零节点作为最后阶段返回（`:298-301`），真正的环拒绝发生在启用计划的 DFS。最慢节点拖慢整层。
- **对自研落点**：任何"插件间可互相引用"的脚本/动态库加载都适用；把"阶段"概念暴露到日志，可定位谁拖慢启动。

### 精华 3：事务式启用计划（三色 DFS + 快照 + Commit/Rollback）

- **机制**：`ModEnablePlan` 保存 `RequestedRoots`/`AutoEnabledNodes`/`PlannedEnabledNodes`/`LoadOrder`/`DesiredEnabledSnapshot`（`services/ModEnablePlan.cs:5-20`）；`buildEnablePlan` 用状态 1/2 的 DFS 检测环、按 `IncompatibleWith` 对照已加载/已启用/已计划/正在访问节点、递归硬依赖，缺失则尝试磁盘重扫（`services/ModDepenSolveService.cs:144-279`）；`CommitEnablePlan` 写盘，`RollbackEnablePlan` 按快照恢复并回写 disabled（`:84-109`）。启动与运行期启用共用同一计划（`WorldBoxMod.cs:165-175`、`services/ModCompileLoadService.cs:480-554`）。
- **设计洞察**：启用一个插件 = 修改"启用意图"的图闭包；只有算清闭包后才动磁盘/内存，失败即整体撤销。
- **可迁移模式**：`plan = Plan(roots); if all(plan.loadOrder loaded/compiled) commit(plan) else rollback(plan.snapshot)`。
- **适用边界与代价**：每次计划全量复制 `DesiredEnabled`（O(N)）；只覆盖"启用失败回滚"，不覆盖运行期停用（宿主无法卸载，`services/InstalledMod.cs:80-84`）。
- **对自研落点**：自研引擎应顺势把"停用/卸载"也纳入计划（逆操作列表），并给依赖条目增加版本约束字段。

### 精华 4：分阶段生命周期 `OnLoad → Init → PostInit`

- **机制**：`IMod` 仅要求 `GetDeclaration/GetGameObject/GetUrl/OnLoad`（`api/IMod.cs:14-33`）；`BasicMod<T>` 的 `OnLoad` 执行 `OnModLoad` 并实例化特征（`api/BasicMod.cs:102-114`），`Init()/PostInit()` 默认转交特征管理器（`:120-132`）；启动时全部 `Init` 子任务先于全部 `PostInit` 子任务入队（`WorldBoxMod.cs:180-196`），注释称对应构造后第 2、3 帧（`api/IStagedLoad.cs:6-16`）。
- **设计洞察**：把"依赖宿主"和"依赖其他插件"拆成两个全局栅栏，插件间耦合不再靠作者写延时；`OnLoad` 阶段连 `Awake` 都未触发（`LoadMod` 先 `SetActive(false)`，`services/ModCompileLoadService.cs:247-276`）。
- **可迁移模式**：`interface IStagedPlugin { void OnLoad(); void Init(); void PostInit(); }`，宿主按阶段批处理。
- **适用边界与代价**：只保证"所有 Init 已返回"，不保证其他插件的帧回调次序；对热重载而言阶段不会重跑（热重载只重发射方法，`ModReloadService.cs:45-54`），需要插件在 `Reload()` 里自处理。
- **对自研落点**：任何插件/模组系统都建议提供至少两段初始化；单段 `OnLoad` 在插件数 >5 时几乎必然出现顺序 bug。

### 精华 5：Mod 内功能块的依赖 DAG（`IModFeature` / `ModFeatureManager<T>`）

- **机制**：mod 程序集内所有非抽象 `IModFeature` 被反射实例化（要求无参构造，`api/ModFeatureManager.cs:223-269`）；每个特征声明 `RequiredModFeatures`/`OptionalModFeatures`（`Type` 列表），`FeatureTreeNode` 按依赖构树，`FeatureLoadPathNode` 展平成单链，按链 `Init` 再 `PostInit`（`:80-169`、`:190-216`）。`GetFeature<T>`/`TryGetFeature<T>` 强制要求已声明（`:45-78`）。异常/缺依赖只影响单特征（`:281-304`）。
- **设计洞察**：插件内部也会"系统爆炸"；把"资产 → 按钮 → 窗口"等组合关系建模为特征依赖，而不是构造函数里互相 new。
- **可迁移模式**：`abstract class ModFeature { required: Type[]; optional: Type[]; bool Init(); bool PostInit(); }`；`GetFeature<T>()` 做声明校验。
- **适用边界与代价**：特征图是"必需的静态依赖"而非事件总线；`FeatureLoadPathNode` 的展平算法用线性回溯处理共享依赖（`:132-168`），复杂度高于拓扑排序但实现短；Optional 特征只在 `Required` 之外影响加载顺序。
- **对自研落点**：适合把"内容包 = 资产 + UI + 规则"的声明式 mod 写法做成特征组合；需补测共享依赖三角形的顺序正确性。

### 精华 6：可选依赖 = 编译引用 + 预处理符号 + 失败降级重试

- **机制**：可选依赖若可用，既作为 `MetadataReference` 加入编译，又把其 UID 归一化（非字母数字→`_`，大写）为 `preprocessorSymbols` 里的符号（`services/ModCompileLoadService.cs:978-989`、`utils/ModDependencyUtils.cs:206-215`）；若带可选依赖编译失败，去掉它们再编译一次并记警告（`:809-844`）。硬/可选依赖的 `Assemblies/*.dll` 也被递归收集为额外引用（`utils/ModDependencyUtils.cs:62-103`）。
- **设计洞察**：把"可选集成"从运行期反射探测前移到编译期条件编译，作者可用 `#if SOME_MOD_UID` 写兼容代码，且缺依赖时退化为不含该代码的编译单元。
- **可迁移模式**：`if optionalDep present: refs.add(dep); symbols.add(toSymbol(dep)); compile; if fail and optional present: retry without`。
- **适用边界与代价**：UID 归一化会碰撞（不同 UID 映射到同一符号）；两次编译让首次失败稍慢；可选依赖缺失时 `#if` 分支不会提示。
- **对自研落点**：自研引擎若用脚本预处理或特性开关，可做同样的"可选插件自动开关"；应在日志明确打印实际启用的符号集。

### 精华 7：资源覆盖树（Harmony 拦截 `Resources.Load/LoadAll`）

- **机制**：`ResourceTree` 以路径分段树 + 小写直查字典保存 mod 资源（`utils/ResourcesPatch.cs:247-384`）；`Resources.Load/LoadAll` 的 Prefix 归一化 `..`、Postfix 查树命中即返回/以同名去重后追加（`:157-245`）。来源目录 `GameResources`/`GameResourcesReplace`，`LoadResourceFile` 按扩展名分派图片/文本，`.wav` 进音频库，`.asset/.trait` 交给 `AssetLinker`（`:75-124`、`:336-383`）。
- **设计洞察**：把"覆盖"收口到引擎统一的资源读取 API 上，是侵入最小的虚拟文件系统；树结构支持子目录前缀查询与 `..`。
- **可迁移模式**：`ResourceOverlay { Map<string,Object> direct; Node root }`；`load(path) => overlay.get(path) ?? native.load(path)`。
- **适用边界与代价**：只覆盖经过 `Resources.Load/LoadAll` 的访问；不拦截 `LoadAsync`/图集直读；路径大小写不敏感（全部小写）导致大小写敏感资源名冲突；mod 覆盖顺序 = 加载顺序（后加载覆盖前者）。
- **对自研落点**：从第一天让所有资源访问走唯一入口（`Assets.load(path)`），并给路径规范化/覆盖优先级（如按 mod 加载顺序与显式 `override` 列表）留策略。

### 精华 8：资产链接器反射分派 + 资产库动态监听

- **机制**：`AssetLinker.LinkAsset` 以运行时类型名拼 `Link{TypeName}` 静态方法反射调用，否则查 `CustomLinkers`（`utils/AssetLinker.cs:91-105`）；`AddAssets` 先反序列化 `.asset/.trait`（`SerializableAsset.ToAsset` + `Type.GetType("... , Assembly-CSharp, ...")`），再 `AddToLibrary`（按库泛型字段 `t` 的 `FieldType` 反射 `add`），最后 `LinkAssets`（`:20-131`）；链接器负责 ID→对象解析、派生资产克隆（如 `GenerateZombie`、`LinkArchitectureAsset` 自动生成 `order_*` 文明建筑）、随机池/快捷位（`:133-714`）。`AssetExtension.ForEach` 用 Harmony Postfix 挂 `AssetLibrary<T>.add` 使之后新增资产也触发回调（`general/game/extensions/AssetExtension.cs:18-64`）。
- **设计洞察**：资产体系 = "反序列化 → 入册 → 链接"三段，第三段依赖前两段完成；用"命名约定 + 反射"避免为每个资产类型写大 switch。
- **可迁移模式**：`Link(Asset a) => (FindStatic("Link"+a.Type) ?? custom[a.Type])(a)`；`Library.add` 后触发扩展回调。
- **适用边界与代价**：依赖宿主 `AssetManager` 私有结构与字段名；类型改名/新增字段需同步链接器；反射 `Invoke` 有开销但只在加载期；`GenerateZombie` 等方法复制了宿主内部逻辑，宿主行为变化时会漂移。
- **对自研落点**：自研引擎可把"链接器"做成资产类型注册的回调表（编译期可查）；资产生命周期明确分 `load → register → link` 并作为 mod 钩子。

### 精华 9：配置 Schema / State 分离与自动迁移

- **机制**：默认配置 `default_config.json` 只取 schema（`ConfigSchemaEntry` 子类含默认值、范围、选项数），持久配置 `mods_config/{UID}.config` 只取值（`ConfigStateEntry`），`MergeWith` 执行 `ExtractSchema(default)` + `ExtractState(persistent)` → `ComposeConfig`：删去默认中已不存在的项、保留仍存在项的用户值、类型变化时宽松转换（bool↔数字↔字符串）、越界值夹取（`api/ModConfig.cs:423-550`、`api/ModConfig.SchemaEntries.cs:40-70`、`api/ModConfig.StateEntries.cs`）。回调以 `"Type:Method"` 字符串声明、`AccessTools.Method` 解析并在异常时回滚旧值（`api/ModConfig.cs:121-124`、`:157-313`）。`Save` 用 `.tmp` + `File.Replace` 原子写（`:759-786`）。
- **设计洞察**：mod 升级后默认配置会变，若直接读取旧 JSON 会出现"已删项残留/类型失配"；schema 与 state 分离让 UI 永远以最新默认定义渲染、用户选择只按 key 迁移。
- **可迁移模式**：`merge(schema=default, state=user)`；`resolveState = sameType? normalize : convert? normalize : default`。
- **适用边界与代价**：`SELECT` 的选项文本走 `{Id}_{index}` 本地化 key，重排选项会让旧索引指向新含义；`Callback` 反射依赖静态方法命名；无配置版本号，迁移靠 schema 差异隐式完成。
- **对自研落点**：适合所有"玩家可调设置"的 DLC/Mod；建议额外加 `config_version` 字段做显式迁移钩子。

### 精华 10：插件数据以命名空间包装嵌入宿主存档

- **机制**：`DataExtension` 扩展宿主 `BaseSystemData`，`Set<T>` 把 `ICustomData.Serialize()` 返回的 `SerializedCustomData{ModId, DataVersion, Data}` 序列化为 JSON 写入 `BaseSystemData.set(key, json)`（`custom_data_string` 存储），`TryGet<T>` 解析并校验后 `Deserialize`（`general/game/extensions/DataExtension.cs:18-103`）。`BasicCustomData<T>` 明确标注无版本支持、不推荐复杂场景（`:105-150`）。
- **设计洞察**：不另开存档文件，把 mod 数据嵌进宿主已序列化的对象（实体/系统数据）里，随宿主存档一起读写与清理；用 `ModId` 防他 mod 误读、`DataVersion` 供作者自行迁移。
- **可迁移模式**：`data.set(key, json({modId, dataVersion, data}))`；`tryGet(key) → check modId → deserialize`。
- **适用边界与代价**：宿主只提供字符串 value 槽，JSON 体积与解析开销落在存档读写；`DataVersion` 迁移逻辑需作者实现；`BasicCustomData` 用 `"UNKNOWN"/"NO-VERSIONING-SUPPORT"` 哨兵，容易误用（代码注释已自警）。
- **对自研落点**：自研存档从一开始就给 mod 预留 `custom_data: map<namespace, map<key, json>>` 槽，并在读档时过滤未安装 mod 的命名空间（保留而非丢弃）。

### 精华 11：`[Hotfixable]` 方法级 IL 重发射 + MonoMod Detour 热重载

- **机制**：开发者模式下 `IReloadable` mod 可触发 `ReloadMod`（`services/ModReloadService.cs:16-54`）；`Prepare` 备份并用 Cecil 读旧程序集，`CompileNew` 强制重编并建旧方法/字段身份表（`utils/ModReloadUtils.cs:44-110`、`:155-260`）；`PatchHotfixMethodsNT` 对 `[Hotfixable]` 且 IL 指纹变化的方法及其调用的编译器生成方法，逐条重发射到 `DynamicMethod`（成员引用优先解析回旧运行期成员以保持静态状态连续），包成动态程序集中的静态包装方法，再用 `new Detour(old, new)` 替换旧入口（`:721-782`、`:804-866`、`:1008-1042`、`:1070-1265`、`:1329-1518`）。泛型、async 状态机、闭包类变化显式降级为"需重启"。
- **设计洞察**：Mono 不能卸载程序集，所以"热重载"只能是"方法入口重定向 + 旧类型身份保留"；用显式特性限定影响面，失败按方法粒度跳过。
- **可迁移模式**：`fingerprint(old,new) → changedRoots → closure(compilerGenerated callees) → re-emit IL → detour`。
- **适用边界与代价**：仅开发模式；需逐方法 `[Hotfixable]`；IL 重发射对泛型/异常处理/闭包非常复杂（`EmitMethodBody` 470 余行）；新增类型引用的静态字段在重启前属于新程序集副本；不适用于 IL2CPP。
- **对自研落点**：若自研引擎用托管脚本，可提供同样的"开发模式热补丁"；更稳妥的路线是脚本解释层（Lua/JS）天然可重载，把 IL 级热修作为可选增强。

### 精华 12：Mod Hub 的 Steam 目录全量拉取 + 串行下载队列 + 新下载默认禁用

- **机制**：`WorkshopCatalog` 一次性拉取最多 40 页、每页到达即通知，`generation` 令牌丢弃过期页，`known_ids` 去重并过滤 NML 自身（`services/WorkshopCatalog.cs:32-186`）；`ModListingQuery` 本地过滤/搜索/排序（`services/ModListingQuery.cs:66-193`）；`WorkshopDownloadQueue` 在主线程串行处理订阅→下载→轮询→安装，进度整百分比通知、停滞/空闲超时判失败、失败或取消退订（`services/WorkshopDownloadQueue.cs:69-301`）；新下载 mod 一律 `setModDisabled(uid,true)` 并在首次点击前弹安全提示（`services/ModDownloadService.cs:204-227`、`ui/ModBrowserPage.cs:86-101`、`services/ModHubSettings.cs:60-64`）。
- **设计洞察**：把"浏览/安装/执行"拆成三段并让执行默认关闭，是对"下载即执行任意代码"风险的最低限度工程缓解；全量拉取 + 本地过滤是用空间换正确性。
- **可迁移模式**：`Catalog { generation; Items; FetchAll(page→emit) }`；`Queue { entries; RunAsync → ProcessAsync }`；`Install → if new: disabled=true`。
- **适用边界与代价**：目录仅会话内加载一次、需手动刷新；`MaxPages` 截断；主线程串行下载；依赖 Steam 客户端在线且 `steamInitialized` promise resolve（`services/ModDownloadService.cs:44-53`）；Linux/macOS 的纯 Steam 路径与权限需另测。
- **对自研落点**：自研引擎若做创意工坊/Mod 浏览器，直接采用"下载完成=禁用、显式启用才编译"；下载队列状态机（Queued/Downloading/Installing/Completed/Failed/Cancelled）可直接复用。

### 精华 13：确定性排序与可复现构建

- **机制**：拓扑分层的节点遍历全部 `OrderBy(node => node.mod_decl.UID)`（`utils/ModDependencyUtils.cs:254`、`:267`、`:273`）；启动计划根按 UID 排序（`services/ModDepenSolveService.cs:29-33`）；启动计划处理根的顺序 `OrderBy(uid)`（`:160`）；Roslyn 编译设置 `deterministic: true`（`services/ModCompileLoadService.cs:1055-1056`）；`ModInfoUtils.SaveModRecords` 用 `DefaultContractResolver` + `Formatting.Indented` 保证输出稳定（`utils/ModInfoUtils.cs:680-689`）。
- **设计洞察**：目录枚举顺序与哈希集合遍历次序在不同文件系统/运行时上不稳定；加载器把顺序显式固定，日志与复现问题才有可比性。
- **可迁移模式**：`sorted(nodes, by=uid)`；编译选项 `deterministic=true`。
- **适用边界与代价**：UID 排序不是语义顺序（用户可能期望目录名顺序）；确定性只覆盖"给定相同输入与依赖"的编译产物，`Assembly.Load` 时间、本地化文件枚举顺序等仍未完全固定（如 `Directory.GetFiles` 在 `LoadLocales` 中未排序，`ModCompileLoadService.cs:115`）。
- **对自研落点**：自研加载器/存档/网络同步若需要复现，应把所有遍历与序列化顺序显式排序，并把该约束写进测试。

### 精华 14：并发边界——主线程回放日志、主线程串行下载、表达式树缓存

- **机制**：后台编译线程只能 `LogService.LogInfoConcurrent` 入 `ConcurrentQueue`，主线程 `ConcurrentLogHandle.Update()` 每帧最多 32 条回放（`services/LogService.cs:38-68`、`:103-146`）；`WorkshopDownloadQueue` 与 `WorkshopThumbnails` 注释明确只在 Unity 主线程使用，靠 `await` 回主线程而不加锁（`services/WorkshopDownloadQueue.cs:64-68`、`utils/WorkshopThumbnails.cs:12-15`）；反射委托按 `(Type, name)` 三级字典缓存（`general/RF.cs:29-31`），`getModNewestUpdateTimestamp` 用 `ConcurrentDictionary` 缓存并注明"冷缓存重复扫描优于竞态"（`utils/ModInfoUtils.cs:771-789`）。
- **设计洞察**：Unity 对象只能在主线程触碰，所以并发被隔离在"纯数据计算/编译"和 I/O，所有 Unity API 通过队列或 `await` 回到主线程。
- **可迁移模式**：`ConcurrentQueue<Log>` + 主线程 `Update` 限流排空；`async Task` + 主线程同步上下文替代锁。
- **适用边界与代价**：日志队列无背压（池只复用对象、不限制队列长度）；每帧 32 条在错误风暴时会延迟显示；`RF` 缓存不失效（宿主类型不会变，但 mod 热重载若类型替换会命中旧委托——按当前设计旧类型身份被刻意保留）。
- **对自研落点**：任何 Unity/多线程引擎的插件系统都应提供"跨线程日志队列"和"主线程调度器"两个基础设施，避免插件作者直接踩 `UnityEngine.Object` 跨线程异常。

### 精华 15：用"统一补丁清单"列出所有宿主耦合点（可审计的脆弱面）

- **机制**：NML 自身 64 处 Harmony 相关标记集中在 7 个文件：`LM.cs`（本地化 2 处）、`TabManager.cs`（`PowerTabController.getNext/getPrev`）、`PCInputSystem.cs`（`Input.GetKey*/GetMouse*`、`MoveCamera.updateMobileCamera` 等 20+ 处，部分因 ICALL 被注释）、`ResourcesPatch.cs`（`Resources.Load/LoadAll` 4 处）、`SoundUtils.cs`（`RuntimeManager.Update`、`MusicBox.playSound/playDrawingSound`、`MapBox.clearWorld`）、`HarmonyUtils.cs`（仅为辅助 API/检测）、`WorldBoxMod.cs`（`Assembly.LoadFrom` ReversePatch）；另加动态创建的 `AssetLibrary<T>.add` Postfix（`AssetExtension.cs:49`）。
- **设计洞察**：对闭源宿主的扩展里，"打了哪些补丁"本身就是架构契约；集中列举可让维护者评估每次宿主更新的风险面。
- **可迁移模式**：维护 `PATCH_SURFACE.md`/清单（目标类型.成员 × 补丁类型 × 目的 × 已知版本分支）。
- **适用边界与代价**：补丁面越广，宿主更新越易碎；`TabManager` 硬编码 Canvas 路径（`TabManager.cs:23-28`）与 `PowerButtonCreator.GetTab` 的两代路径分支（`PowerButtonCreator.cs:282-296`）证明已发生多次宿主 UI 变化。自研引擎若能提供一等事件/钩子，应把补丁作为最后手段。
- **对自研落点**：在自研引擎中为"脚本/插件可 Hook 的公开事件"建注册表，并把内部补丁（如调试用）纳入自动回归测试。

### 精华 16：NCMS 兼容层——同命名空间伪装 + 源码属性检测 + 全局类注入

- **机制**：`ncms_compatible_layer/` 以原命名空间定义 `NCMS.ModLoader`/`NCMod`/`ModEntry`/`NCMS.Utils.*`/`ReflectionUtility.Reflection`/`BepInEx.BaseUnityPlugin`/`ModDeclaration.Info`，全部 `[Obsolete("Compatible Layer will not be maintained and be removed in the future")]`；编译时用 Roslyn 语法树扫描类特性名是否含 `ModEntry`（`NCMSCompatibleLayer.cs:119-131`），是则追加注入的全局 `Mod` 类源码并把 `EmbededResources` 打成清单资源（`services/ModCompileLoadService.cs:1019-1047`）；加载时若类型带 `[ModEntry]`，加 `AttachedModComponent` 并填充其程序集内全局 `Mod.Info/GameObject`（`:249-256`）。`Init` 时把所有已加载 mod 转成 `NCMod` 列表（`NCMSCompatibleLayer.cs:93-117`）。
- **设计洞察**：兼容旧生态的最短路径是"类型级同名壳 + 源码级探测 + 注入桥接类"，不用改旧 mod 一行代码。
- **可迁移模式**：`if sourceDeclares([ObsoleteOldEntry]) → inject adapter types & global class`。
- **适用边界与代价**：兼容层标注"不再维护并将移除"；注入类会污染 mod 编译单元（命名可见性）；旧 mod 若依赖 NCMS 更深的内部行为（非这些壳类型）仍会失败。
- **对自研落点**：若新引擎要接旧格式 mod，优先做"读取旧清单 → 适配到新接口"的加载期适配器，而不是注入源码（注入源码仅适合旧插件是源码分发时）。

### 精华 17：publicized 程序集——无公开 API 商业游戏的扩展捷径与其风险

- **机制**：NML 以 `assembly-dependencies/Assembly-CSharp-Publicized.dll` 作为编译引用（`NeoModLoader.csproj:73-75`、`ModCompileLoadService.cs:713-714`、默认 `UsePublicizedAssembly=true`），并把内嵌的同一 DLL 解包到 `NML/Assembly-CSharp-Publicized.dll`（`WorldBoxMod.cs:294-326`）；mod 与 NML 自身直接访问宿主私有字段（如 `tab._power_buttons`、`ScrollWindow._all_windows`、`LocalizedTextManager.instance._localized_text`）。运行期可见性放行的具体机制不在仓库内（[推断] 依赖宿主原生 Mono 加载行为）。
- **设计洞察**：对不提供 API 的闭源游戏，"编译期强类型视图"能用最小作者成本打开内部数据；但它把宿主内部实现当成事实 ABI。
- **可迁移模式**：`ReferenceAssembly = publicized(host.dll)`；mod 编译引用它但运行时绑定原宿主程序集。
- **适用边界与代价**：每次宿主更新必须重建公共化程序集，否则编译引用与运行期成员不匹配会在加载/调用时炸；没有编译期版本契约；鼓励 mod 依赖私有成员，提高宿主更新成本（已在 rejected 笔记 `notes/rejected/architecture/2026-12-17-replace-host-assembly-with-publicized-dll.md` 中记录为何不采用"直接替换宿主 DLL"的更激进路线）。
- **对自研落点**：自研引擎不要照抄"让插件访问私有成员"；应提供显式、带版本号的脚本/插件 API。若必须给内部数据，用"只读快照接口 + 版本号"暴露，而不是开放全量私有成员。

### 精华 18：平台与表现层的统一适配（路径表、原生库、输入补丁、FMOD 接管、本地化覆写）

- **机制**：`Paths` 按 `Application.platform` 推导 `GamePath`、`ManagedPath`、`NativeModsPath`、`Workshop` 目录（`constants/Paths.cs:28-35`、`:177-185`）；`NativeLibraryManager` 按平台 `win/linux/android` 子目录 `dlopen/LoadLibraryW`，支持 `order.json` 且同名库从不同路径二次加载直接抛错（`services/NativeLibraryManager.cs:71-125`、`:127-185`、`:204-222`）；`PCInputSystem` 用 Harmony Prefix 拦截 `Input.GetKey*` 与 `MoveCamera.updateMobileCamera`，在移动端用可拖拽虚拟键与 `MouseSystem` 模拟 PC 输入（`services/PCInputSystem.cs:11-183`、`:360-566`）；`CustomAudioManager` 通过 FMOD Core 创建 SFX/Music/UI ChannelGroup，Prefix 接管 `MusicBox.playSound`，Postfix `RuntimeManager.Update` 维护通道与音量（`utils/SoundUtils.cs:100-225`、`:237-320`），音量读取 `PlayerConfig.getIntValue("volume_*")`（`:303-319`）；`LM` 覆写 `LocalizedTextManager._localized_text` 并补丁 `loadLocalizedText/setLanguage`（`general/LM.cs:285-354`）。
- **设计洞察**：平台差异集中在路径/加载器/输入三处；表现层尽量复用宿主资产与单例（`CanvasMain`、`ScrollWindow`、`PlayerConfig`、`MusicBox`）而非重写渲染。
- **可迁移模式**：`Paths` 静态表按运行时平台分派；`NativeLoader { folder/platform; order.json }`；`Audio: patch playSound → if custom wav: play via own group & return false`。
- **适用边界与代价**：`PCInputSystem` 的触摸→键鼠模拟只在 Mono 移动端有意义，`Input.get_touchCount` 等因 ICALL 无法补丁而注释掉（`PCInputSystem.cs:96-140`）；FMOD 通道与宿主共享 `RuntimeManager.StudioSystem`，宿主升级 FMOD 版本时内部 API 可能变；音频/输入补丁均为宿主内部方法。
- **对自研落点**：自研引擎应把"平台路径表""原生库加载顺序""输入映射层""音频通道组""本地化覆写"做成引擎一等模块，而不是让每个插件自己打补丁。
