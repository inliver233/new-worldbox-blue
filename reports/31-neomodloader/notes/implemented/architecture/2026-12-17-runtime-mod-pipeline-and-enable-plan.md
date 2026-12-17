# Agent Note: 两段式运行时编译管线与依赖求解的启用计划

Status: implemented

## Problem

WorldBox 只提供"把 DLL 放进 `StreamingAssets/mods` 由实验模式加载"这一条原生 mod 通道，社区 mod 数量多、作者多为脚本级开发者，且 mod 之间存在硬依赖、可选依赖、互斥声明与编译期程序集引用。若启动时直接逐个加载 DLL：源码 mod 无法免编译分发；先加载的 mod 引用后加载的 mod 类型会失败；一个 mod 编译或加载失败会污染全局启用状态；运行期重新启用一个 mod 也无法保证依赖闭包被一起拉起或整体回滚。加载器必须在不改宿主源码的前提下，给出一条可预测、可回滚、可缓存的从清单到实例化的链路。

## Decision

入口 `WorldBoxMod` 是宿主原生 mod 通道加载的 `MonoBehaviour`（`WorldBoxMod.cs:19`），它在 `Config.game_loaded` 之后把加载拆成两段：先"发现 + 计划"，再"编译 + 资源 + 实例化 + 两阶段初始化"，每段以 `SmoothLoader.add` 任务串在主线程上（`WorldBoxMod.cs:87-212`）。

第一段由 `ModInfoUtils.findAndPrepareMods` 扫描 `GamePath/Mods`、`StreamingAssets/mods` 与 Steam Workshop 内容目录，解压归档并构造 `ModDeclare`（`utils/ModInfoUtils.cs:142-268`、`constants/Paths.cs:28`、`73`、`133`）；`ModDepenSolveService.InitializeGraph` 建图后由 `BuildStartupEnablePlan` 为每个 `DesiredEnabled` 的根计算启用闭包（`services/ModDepenSolveService.cs:10-67`）。计划写入 `ModEnablePlan`：`RequestedRoots`、`AutoEnabledNodes`、`PlannedEnabledNodes`、`LoadOrder` 与 `DesiredEnabledSnapshot`（`services/ModEnablePlan.cs:5-20`）。

第二段由 `ModCompileLoadService.CompileModNodes` 执行：`ModDependencyUtils.PartitionModsCompileStagesFromDependencyTopology` 用 Kahn 算法按依赖分层、同层按 UID 排序（`utils/ModDependencyUtils.cs:247-304`），每个阶段以 `Parallel.ForEach` 并发度 `Math.Min(stage.Count, Math.Max(1, Environment.ProcessorCount - 1))` 编译（`services/ModCompileLoadService.cs:619-691`）。源码 mod 通过 Roslyn `CSharpCompilation.Create` + `Emit` 输出 `CompiledMods/{UID}.dll/.pdb`（`services/ModCompileLoadService.cs:930-1107`），引用集合包含宿主 Managed 目录、NML 解包的程序集、`Assembly-CSharp-Publicized.dll`、已成功编译的依赖产物以及依赖目录 `Assemblies/*.dll`（`services/ModCompileLoadService.cs:693-717`、`utils/ModDependencyUtils.cs:62-103`）。

`ModEnablePlan` 是事务：启动加载完成后仅当 `RequestedRoots.All(IsModLoaded)` 才 `CommitEnablePlan`，否则 `RollbackEnablePlan`（`WorldBoxMod.cs:165-175`、`services/ModDepenSolveService.cs:84-109`）。运行期启用走 `TryEnableMod` → `TryCompileAndLoadModAtRuntime`，任一节点编译/加载失败即回滚并恢复 `DesiredEnabled` 与禁用记录（`services/ModCompileLoadService.cs:480-574`）。启用计划的三色 DFS 同时检查环、已安装/已启用/计划中的互斥 mod 与缺失硬依赖，并把未启用但被依赖的 mod 记入 `AutoEnabledNodes`（`services/ModDepenSolveService.cs:185-259`）。

实例化阶段要求 mod 程序集内的入口类型同时满足 `MonoBehaviour`、非抽象且实现 `IMod` 或带 `[ModEntry]`，对象挂在宿主 `Services/ModLoader` 下，先 `SetActive(false)` 再 `AddComponent`、`LoadLocales`、`OnLoad`，最后 `SetActive(true)`（`services/ModCompileLoadService.cs:233-278`）。宿主支持 `IStagedLoad` 时，全部 mod 先跑 `Init` 再跑 `PostInit`，由入队顺序形成全局栅栏（`WorldBoxMod.cs:180-196`、`api/IStagedLoad.cs:1-17`）。

依赖名字同时被归一化为 C# 预处理符号（非字母数字且码点 ≤256 的字符替换为 `_`，其余大写的规则在 `utils/ModDependencyUtils.cs:206-215`），可选依赖在可用时既进编译引用也进 `preprocessorSymbols`，带可选依赖编译失败则去掉它们重试一次（`services/ModCompileLoadService.cs:809-844`、`:978-989`）。

编译缓存记录在 `NML/mod_compile_records.json` 的 `ModCompilationCache` 中，含 `dependencies`、`optional_dependencies`、`disabled`、`compile_environment`、`timestamp`、`compile_timestamp`（`api/ModCompilationCache.cs:3-37`）；`doesModNeedRecompile` 在缓存缺失、产物缺失、环境签名（平台与游戏版本宏）变化、依赖集合变化、源码变新或依赖更晚编译时触发重编（`utils/ModInfoUtils.cs:715-790`、`services/ModCompileLoadService.cs:847-928`）。

加载计划的回滚边界见配套的资源与资产链路 [resource-overlay-and-asset-linking](../architecture/2026-12-17-resource-overlay-and-asset-linking.md)。

## Alternatives considered

- **只支持预编译 DLL（把编译交给作者本地 MSBuild）** — 最强论据是加载器不必内置 Roslyn、启动更快、编译失败在作者侧暴露更早，且能直接沿用 Visual Studio 生态。被否的原因是 WorldBox mod 作者群体以脚本级修改为主，免编译安装与"改源码即时重载"是 NML 相对 NCMS 的核心体验；同时游戏版本更新频繁，运行时编译能用 `NML_GAME_VERSION_*` 符号与 `compile_environment` 自动失效缓存，避免作者反复手动重编。
- **直接依赖 BepInEx 作为唯一加载器** — 最强论据是 BepInEx 已提供插件发现、Harmony 预装与配置框架，省掉大量基础设施。被否的原因是 BepInEx 对 WorldBox 并非默认存在，需要额外安装或注入；NML 把自己放进宿主原生 mod 通道即可运行，同时保留对 BepInEx 插件的"识别并包装为 `VirtualMod`/`BepinexMod`"兼容路径，而不是反过来依赖它（`services/ModCompileLoadService.cs:584-618`、`api/BepinexMod.cs:7-27`）。
- **不做依赖图，按目录顺序加载并在加载时抛错** — 最强论据是实现最简单、无需维护图与计划对象。被否的原因是运行时启用一个 mod 必然要连带拉起未启用依赖并在失败时撤回，否则会留下"启用了一半"的状态和错误的禁用记录；计划对象加快照回滚正是为消除这种半成品状态（`services/ModDepenSolveService.cs:84-109`、`185-259`）。
- **对所有节点一次性 `Parallel.ForEach` 编译** — 最强论据是吞吐最高、没有阶段栅栏等待。被否的原因是 mod 间存在编译期引用：后编译者需要前者的 `MetadataReference`，只能在拓扑同层内并行，阶段间必须栅栏（`services/ModCompileLoadService.cs:634-667`）。

## Consequences

- **收益**：源码与预编译 mod 遵循同一套清单/依赖/启用模型；编译按拓扑分层并行且带内容与环境感知缓存；启用操作具备事务语义，失败回滚可解释（`FailReason` 回显到 `ErrorWindow`，`services/ModCompileLoadService.cs:385-395`）。
- **代价与已知上限**：加载器内置 Roslyn、Mono.Cecil 等大体积 DLL（`resources/assemblies` 约 22 MB），启动首帧要解包并加载程序集（`WorldBoxMod.cs:253-357`）。阶段栅栏意味着同层内一个慢 mod 拖慢整层；最大并行度为 `ProcessorCount - 1`。编译环境签名含游戏版本宏，游戏更新后首次启动会全量重编（`utils/ModInfoUtils.cs:721`）。当宿主目录结构或 `Assembly-CSharp-Publicized` 不匹配当前游戏版本时，只有真正运行时才会暴露，清单层没有最低游戏版本约束，`targetGameBuild` 也未校验（`api/ModDeclare.cs:235-239`）。重访信号：若 mod 数量使启动编译成为瓶颈，应引入更细粒度的依赖缓存键；若开始支持非 Mono 宿主（IL2CPP），运行时 Roslyn 管线不可用，需要改为预编译分发。
