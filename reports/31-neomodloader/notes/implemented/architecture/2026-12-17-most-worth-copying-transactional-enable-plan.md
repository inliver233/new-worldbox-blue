# Agent Note: 本项目最值得抄的架构决策：事务式启用计划 + 分阶段初始化

Status: implemented

## Problem

一个可扩展的游戏插件系统在"启用/加载"这一步同时面对四个互相拉扯的目标：依赖必须按拓扑顺序就绪（含被依赖的可选组件）；任何一环失败都不能留下"启用了一半"的磁盘与内存状态；插件之间、插件内部功能块之间都存在"只依赖宿主"和"依赖其他插件"两类初始化，先后顺序不能靠作者自觉；同时运行期启停、启动期批量加载、开发者热重载都要复用同一套规则。多数简单加载器把这些混成一个 `foreach load()`，结果是：启动失败后禁用记录被写脏；mod A 在 `Awake` 里取 mod B 的注册表拿不到；热重载后与正常启动行为不一致。

## Decision

NML 把"加载"拆成算计清楚再动手的事务：`ModEnablePlan` 持有 `RequestedRoots`、`AutoEnabledNodes`、`PlannedEnabledNodes`、`LoadOrder` 与操作前的 `DesiredEnabledSnapshot`（`services/ModEnablePlan.cs:5-20`）。计划由 `ModDepenSolveService.buildEnablePlan` 用三色 DFS 生成：状态 1 表示正在访问，遇到即为环依赖；访问每个节点时先比对 `IncompatibleWith` 是否与已 `Loaded`/`DesiredEnabled`/已计划/请求中/正在访问的 mod 冲突，再递归硬依赖（缺图节点会通过 `TryFindMod` 重新扫描磁盘并注册），最后按后序把节点加入 `PlannedEnabledNodes`；被依赖但原本未启用的节点记入 `AutoEnabledNodes`（`services/ModDepenSolveService.cs:144-259`）。计划内的节点再用 `PartitionModsCompileStagesFromDependencyTopology` 的 Kahn 分层展平得到 `LoadOrder`（`services/ModDepenSolveService.cs:63-65`、`179-181`、`utils/ModDependencyUtils.cs:247-311`）。

计划只有两种结局：`CommitEnablePlan` 把所有 `PlannedEnabledNodes` 的 `DesiredEnabled` 置真并清除禁用记录；`RollbackEnablePlan` 严格按 `DesiredEnabledSnapshot` 恢复每个节点的启用意图并写回 `disabled` 标记（`services/ModDepenSolveService.cs:84-109`）。启动路径在全部 `RequestedRoots` 均 `IsModLoaded` 后才提交，否则回滚（`WorldBoxMod.cs:165-175`）；运行期路径在校验 `plan.RequestedRoots.All(IsModLoaded)` 后提交，任一节点编译或加载失败立即回滚并回显错误（`services/ModCompileLoadService.cs:480-554`）。

加载后的生命周期是分阶段的：`OnLoad` 只做与宿主无关的注册与钩子准备并实例化特征（`api/IMod.cs:14-33`、`api/BasicMod.cs:102-114`）；所有 mod 先依次 `Init()`（可依赖宿主与已加载 mod 的类型，但不保证其他 mod 的 `Init` 完成），再依次 `PostInit()`（此时全部 mod 的 `Init` 已完成）（`api/IStagedLoad.cs:6-16`、`WorldBoxMod.cs:180-196`）。mod 内部功能块使用同一思想的小型版本：`IModFeature` 声明 `RequiredModFeatures`/`OptionalModFeatures`，`ModFeatureManager<T>` 把特征组织成树并展平为单链，按链 `Init`、再按链 `PostInit`，缺失必需特征或抛异常都只跳过该特征而不影响其他特征（`api/ModFeatureManager.cs:80-169`、`190-216`、`281-304`）。

三条不变量必须成立：其一，任何一次启用/加载的磁盘状态变更只发生在提交阶段；其二，计划阶段的图计算不得修改运行中 mod 的加载状态；其三，`PostInit` 的可见性保证是"所有已加载 mod 的 `Init` 均已返回"，不保证其他 mod 已进入 `Update`。同目录的两段式编译管线见 [runtime-mod-pipeline-and-enable-plan](2026-12-17-runtime-mod-pipeline-and-enable-plan.md)。

## Alternatives considered

- **加载顺序由作者在清单里手写 `loadAfter`，失败即按已加载列表追加** — 最强论据是避免维护图和计划对象，作者显式声明顺序也便于排查。被否的原因是启用一个 mod 时仍要自动拉起其依赖并处理冲突与回滚，没有闭包计算就做不到"整体成功或整体撤回"；而且手写顺序无法检测环与缺失依赖，错误要等到运行时类型加载失败才暴露（`services/ModDepenSolveService.cs:185-247` 的 DFS 正是把这些检查前置到计划阶段）。
- **依赖缺失时自动从网上安装（类似包管理器）** — 最强论据是用户零操作，生态体验最好。被否的原因是商业游戏 mod 没有可信仓库与版本约束（`ModDeclare.Dependencies` 只有 UID，没有版本范围，`api/ModDeclare.cs:212-216`），自动安装无法校验来源；NML 只做缺失提示（`BuildMissingDependencyMessage`，`utils/ModDependencyUtils.cs:217-228`），把下载决策留给用户在 Mod Hub 中做出。
- **只提供单一 `OnLoad` 钩子，由 mod 自己延迟初始化** — 最强论据是 API 最小、学习成本最低。被否的原因是每个 mod 各自写协程/延时来等待其他 mod，行为不可预测且容易形成加载顺序的隐式耦合；用宿主统一的两个阶段栅栏把"独立于其他 mod"与"依赖其他 mod"分开，作者只需把代码放进 `OnLoad`/`Init`/`PostInit` 三个位置之一（`api/IStagedLoad.cs:6-16`）。
- **热重载与启动走不同路径（只重载资源/重新 `OnLoad`）** — 最强论据是实现简单、不需要 IL 级工具。被否的原因是热重载若绕过计划与编译管线，就会出现"重载后的行为与重启后不一致"——NML 选择让热重载复用强制重编 `TryCompileModAtRuntime(pModDeclare, true)` 与同一套启用语义（`services/ModReloadService.cs:24-30`、`services/ModCompileLoadService.cs:775`）。

## Consequences

- **收益**：启用/禁用成为可回滚事务，失败原因落到 `ModDeclare.FailReason` 并在 UI 展示（`ui/prefabs/ModManagerRow.cs:138-153`、`services/ModCompileLoadService.cs:385-395`）；mod 间与特征间的依赖顺序由宿主统一保证，作者不需要写等待；启动、运行期启用、热重载共享同一套图与计划规则。
- **代价与已知上限**：计划对象与快照在每次启用时复制全图状态（`DesiredEnabledSnapshot` 遍历 `graph.nodes`，`services/ModDepenSolveService.cs:147-150`），mod 数量极大时是 O(N) 内存与遍历开销；`RebuildEdges` 在每次节点变更时全量重建边（`utils/ModDependencyUtils.cs:166-201`）。宿主无法卸载已加载 mod，禁用运行中的 mod 只落盘、需重启生效（`services/InstalledMod.cs:80-84`），因此事务的"回滚"只覆盖启用失败的路径、不覆盖运行期停用。`IStagedLoad` 的时序承诺仅到"全部 `Init` 完成"，不保证 `Update` 帧次序；若未来要支持卸载或重排帧顺序，需要重新定义该不变量。重访信号：mod 依赖出现版本范围需求（需要把依赖条目从 UID 字符串升级为带约束的对象）；或出现运行期卸载/替换需求（计划对象必须扩展为含卸载步骤的逆操作）。

## Verification

计划与回滚的路径可在 `services/ModDepenSolveService.cs:21-135`、`services/ModCompileLoadService.cs:480-574` 直接核对；`ModEnablePlan` 字段定义见 `services/ModEnablePlan.cs:5-20`；特征加载顺序的实现见 `api/ModFeatureManager.cs:175-216`。仓库当前没有自动化测试工程，验证依赖代码走读与游戏内加载日志（`[NML]:` 前缀，`services/LogService.cs:188-198`）。
