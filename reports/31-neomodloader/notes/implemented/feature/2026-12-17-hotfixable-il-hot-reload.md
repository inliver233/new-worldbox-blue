# Agent Note: 用方法级 IL 重发射与 Detour 实现 [Hotfixable] 热重载

Status: implemented

## Problem

mod 作者在游戏运行中修改源码后，如果每次都要退出、重启、等宿主加载，再回到同一局存档，调试成本很高。C#/Unity Mono 运行时不能用 `Assembly.Load` 覆盖同名程序集，也不能卸载已加载程序集；而 NML 的 mod 是编译进 `CompiledMods/{UID}.dll` 后由 `Assembly.Load(byte[], byte[])` 加载的普通程序集。需求是：在不重启进程的前提下，让修改过的方法体生效，同时保留静态字段里已有的运行期状态（例如 mod 单例、缓存、注册表），且不能因为热修失败把正在运行的 mod 弄坏。

## Decision

热重载只对"开发者模式 + 实现 `IReloadable`"的 mod 开放：`ModManagerService.CanReload` 要求 `Config.isEditor && ModReloadService.CanReload`，后者检查已加载 mod 是否为 `IReloadable`（`services/ModManagerService.cs:138-141`、`services/ModReloadService.cs:16-19`）。入口 `ModReloadService.ReloadMod` 顺序执行：`HotfixMethods`（`Prepare` → `CompileNew` → `PatchHotfixMethodsNT`）→ `ReloadResources` → `ReloadLocales` → `pMod.Reload()` 回调（`services/ModReloadService.cs:24-54`）。

`Prepare` 把当前 `CompiledMods/{UID}.dll` 复制为 `.bak` 并用 Mono.Cecil `AssemblyDefinition.ReadAssembly` 打开旧程序集；`CompileNew` 调用 `TryCompileModAtRuntime(pModDeclare, true)` 强制重编，并为旧程序集的每个方法、字段建立以"声明类型::名称 + 泛型元数/泛型实参/返回类型/参数类型与 in/out 方向"为键的身份表（`utils/ModReloadUtils.cs:44-110`、`155-221`、`257-260`）。

`PatchHotfixMethodsNT` 加载新程序集并用 Cecil 读取其程序集定义；候选根是带 `[Hotfixable]`（标在方法或声明类型上）且 IL 指纹发生变化的方法。指纹由 `InitLocals`、局部变量类型序列、每条指令的 `OpCode` 与操作数（跳转目标相对索引、方法/字段/类型身份、字符串、变量索引、异常处理器区间）拼成（`utils/ModReloadUtils.cs:804-866`、`1008-1114`）。`CollectHotfixTargets` 从变化根出发，沿方法体中的 `MethodReference` 递归收集同一程序集内被调用的编译器生成方法（如闭包/迭代器辅助方法），把它们一并列为热修目标（`utils/ModReloadUtils.cs:1008-1042`）。

对每个目标方法：`GenerateHotfixMethods` 先创建 `DynamicMethod`（访问模块取旧运行期方法的模块，以便访问私有成员），再由 `EmitMethodBody` 用反射 `ILGenerator.Emit` 逐条重发射 IL——操作数中的成员引用通过 `ResolveRuntimeMember` 优先解析回旧程序集的运行期成员（保持静态状态与类型身份连续），旧程序集没有时才回退到新程序集（`utils/ModReloadUtils.cs:874-1006`、`1427-1499`、`1520-1747`）。由于 `Detour` 需要一个可引用的 `MethodInfo`，每个 `DynamicMethod` 再被包进动态程序集里的静态包装方法与委托类型（`CreateHotfixDelegateType`、`CreateHotfixWrapperMethod`，`utils/ModReloadUtils.cs:1329-1425`）。最后 `ApplyReplacement` 用 MonoMod `new Detour(oldMethod, newMethod)` 把旧方法入口指向新方法并保留旧 Detour 以便重复重载时释放（`utils/ModReloadUtils.cs:1501-1518`）。任一替换失败时回滚本次已应用的全部 Detour（`utils/ModReloadUtils.cs:1245-1257`）。

已知不支持并显式降级：泛型方法只尝试定义级 Detour（值类型实例在补丁前已 JIT 的仍执行旧体，`TryGenericDefinitionDetour`，`utils/ModReloadUtils.cs:721-751`）；async/迭代器状态机中 `MoveNext` 的方法体变化无法热修，只记警告要求重启（`WarnChangedAsyncStateMachines`，`:753-782`）；引用新闭包类、无法重发射的非静态方法跳过并提示重启，静态方法可退回直接 Detour 到新程序集实现（`:1181-1221`）；不能重发射的签名/类型解析失败也只跳过单个方法（`GenerateHotfixMethods` 内部逐方法 try-catch，`:1427-1499`）。

## Alternatives considered

- **通过委托/接口间接层让 mod 代码只在"可替换回调"里运行** — 最强论据是无需 IL 重写、跨运行时（含 IL2CPP）可用、行为完全可预测。被否的原因是它要求作者从第一天就按间接层写代码，无法覆盖"改一个已有方法里的逻辑"这种最常见的调试诉求；NML 选择对显式标注 `[Hotfixable]` 的方法做透明替换，作者只需加一个特性。
- **让热重载等价于"重启游戏 + 自动跳过加载界面"** — 最强论据是实现成本接近零、语义最干净（不可能出现"新代码 + 旧静态状态"混合）。被否的原因是重启会丢失当前世界与已进入的游戏局，而 mod 调试往往依赖同一局存档中的具体状态；NML 只在无法安全热修时（泛型/async/闭包）才回退到"要求重启"。
- **整程序集级替换（重新加载整个 mod 程序集并重建所有对象）** — 最强论据是语义完整、不依赖逐个方法的差异比较。被否的原因是 Mono 无法卸载旧程序集，静态字段与已注册到宿主（`AssetManager`、`PowersTab`、Harmony 补丁）的对象仍指向旧类型，整程序集替换会制造两份并存的类型身份；方法级重发射并把引用解析回旧程序集正是为避免类型身份分裂。

## Consequences

- **收益**：修改 `[Hotfixable]` 标注的方法体后无需重启即可生效，且静态字段连续；资源与本地化也会在同一流程中重建（`ModReloadService.cs:59-77`）；失败时逐方法降级并保留可用的部分，全部失败会撤销已应用的 Detour。
- **代价与已知上限**：只在开发者模式且 mod 实现 `IReloadable` 时可用，面向调试而非正式运行时；要求 `[Hotfixable]` 逐方法标注，未标注的方法即使变化也不会热修；`EmitMethodBody` 需要处理泛型上下文、异常处理器与闭包类映射，维护面大（`utils/ModReloadUtils.cs:1329-1747`）；值类型泛型实例、async/迭代器、跨程序集引用变化都不保证生效；新旧程序集同名加载意味着新程序集内新增类型引用的静态状态在重启前是"新副本"（`:1199-1214` 注释）。重访信号：若宿主迁移到 IL2CPP 或禁止 `DynamicMethod`/`Detour`，整条能力需删除；若热重载失败的"重启要求"在一局游玩中过于频繁，应考虑让作者显式声明可热修的范围或改用脚本解释器层。
