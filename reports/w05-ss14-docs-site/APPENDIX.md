# w05-ss14-docs-site 附录：API / 规则 / 对象模型速查表与证据索引

> 本附录所有条目均来自 `web_refs/w05-ss14-docs-site/page-NN.txt`（2026-12-17 快照）的在线文档自述 [自述]；用于快速检索机制名、API 名、YAML 标签与规则。

## A. ECS 与事件总线速查

| 项 | 内容 | 锚点 |
|---|---|---|
| 组件声明 | `[RegisterComponent] public sealed partial class FooComponent : Component`，数据字段 `[DataField]`；YAML 中类型名去掉 `Component` 后缀 | `page-01.txt:209-216`、`page-42.txt:263-293` |
| 系统基类 | `public sealed class FooSystem : EntitySystem`，引擎自动创建单例 | `page-01.txt:140-145, 240-244` |
| 依赖注入 | `[Dependency] private readonly BarSystem _barSystem = default!;`（系统或 IoC 接口）；只有系统内可依赖其他系统 | `page-01.txt:252-290` |
| 订阅事件 | `SubscribeLocalEvent<FooComponent, ComponentInit>(OnFooInit)`；`SubscribeLocalEvent<FooComponent, InteractUsingEvent>(Handle)`；`SubscribeLocalEvent<MoveEvent>(OnEntityMove)` | `page-01.txt:145-156` |
| 定向事件 | `RaiseLocalEvent(ent, new FooInteractCounterChangedEvent(old, new))`，第三参 broadcast=false | `page-01.txt:202-205` |
| 广播事件 | `RaiseLocalEvent(ev)` 单参重载为广播；带实体重载可选 `broadcast: true` | `page-01.txt:429-435` |
| 生命周期事件 | `ComponentAdd`、`ComponentInit`、`ComponentStartup`、`ComponentShutdown`、`ComponentRemove`（不可自建、必为定向） | `page-01.txt:317-324` |
| 可取消事件 | 继承 `CancellableEntityEventArgs`，字段 `Cancelled`（Attempt 事件） | `page-01.txt:334-340` |
| 已处理事件 | 继承 `HandledEntityEventArgs`，字段 `Handled` | `page-01.txt:342-348` |
| Ensuring 模式 | directed 先于 broadcast；directed 设 handled 并操作；broadcast 若未 handled 则补加组件再手动调用 directed 处理器 | `page-01.txt:350-359` |
| Method Event | 有 input/output/in-out 字段；「DO NOT USE unless you know what you're doing」；被 `page-71` 禁止直接使用 | `page-01.txt:361-371`、`page-71.txt:499-519` |
| 排序事件 | 订阅时可指定 before/after 类型列表；走慢路径 | `page-01.txt:305-309` |
| 事件命名 | 类名以 `Event` 结尾；处理器 `OnXEvent`；struct by-ref `[ByRefEvent]`，`RaiseLocalEvent(ref ev)` | `page-71.txt:527-553` |
| 客户端系统生命周期 | 随连接创建、断开销毁；服务端≈进程寿命 | `page-01.txt:246-251` |
| 组件/系统修改规则 | 组件无逻辑；`StackSystem.Use/Split` 等公开方法统一处理 dirty、appearance、事件 | `page-01.txt:104-113` |
| 组件访问限制 | `[Access(typeof(SomeSystem))]` 限制只有对应系统可写字段 | `page-49.txt:726-728` |

## B. 序列化与原型（YAML）速查

| 项 | 内容 | 锚点 |
|---|---|---|
| API 族 | Read / Write / Validate / Copy(CopyTo, CreateCopy) / Composition；各有泛型与装箱变体 | `page-03.txt:6-62` |
| 常用参数 | `notNullableOverride`（bool）、`SerializationContext`、`skipHook`（将废弃）、`alwaysWrite`、`instanceProvider`（不可返回 null） | `page-03.txt:12-48` |
| 数据定义声明 | `[DataDefinition]` + `partial`；或基类/接口 `[ImplicitDataDefinitionForInheritors]`；或自定义特性标 `[MeansDataDefinition]`（如 `[Prototype]`） | `page-03.txt:78-118` |
| 字段 | `[DataField]`（默认 camelCase 键，可 `[DataField("colorValue")]`）；`[IncludeDataField]` 整节点读写 | `page-03.txt:124-150` |
| 自定义序列化器 | `[DataField(customTypeSerializer: typeof(ConstantSerializer<DrawDepthTag>))]`、`FlagSerializer<CollisionLayer>`；或 `[TypeSerializer]` 全局生效 | `page-03.txt:152-202, 214-223` |
| 继承控制 | `[AlwaysPushInheritance]`（列表/集合合并）、`[NeverPushInheritance]`（不继承） | `page-03.txt:204-209` |
| 原型继承规则 | 可多父；DataField 取首个在 YAML 中设置它的父；子重设会整体替换（列表不合并）；不能删除继承来的组件 | `page-53.txt:117-129` |
| 抽象与隐藏 | `abstract: true` 不可生成、不出现在 F5、被集成测试忽略；`categories: [HideSpawnMenu]` 仅隐藏菜单 | `page-53.txt:131-191` |
| 自定义可继承原型 | 实现 `IInheritingPrototype`：`[IdDataField]` ID、`[ParentDataField(typeof(AbstractPrototypeIdArraySerializer<T>))]` Parents、`[AbstractDataField]` Abstract | `page-53.txt:193-263` |
| Partial Prototypes 标签 | `!PartialOnly`、`!Partial:0`、`!Clear`、`!Remove`、`!Index:N`、`!CombineIndex:N`、`!PartialModified`（内部用） | `page-10.txt:244-252` |
| Partial 管理 API | `IPrototypeManager.PartialFile`、`PartialDirectory`（带 index，小者先应用）、`ValidateDirectory(partialNoOriginalError)` | `page-10.txt:290-313` |
| Partial 目录配置 | `/Resources/PartialPrototypes/partialPrototypes.yml` 列出目录/文件，按序应用（fork of fork） | `page-10.txt:12-50` |
| 实体 components 特例 | 按字典处理，可 `!Remove type: MyComponent` 删除、追加、按 `type` 修改（不存在则添加） | `page-10.txt:216-238` |
| 原型变体 | 与 `!type:CreateVariants` 组合批量修改 | `page-10.txt:268-278` |
| YAML 解析细节 | 标量先读为字符串，再由 C# 按目标类型解析（`true/false` 依调用方类型而定） | `page-76.txt:160-168` |

## C. 网络 / 预测 / PVS 速查

| 项 | 内容 | 锚点 |
|---|---|---|
| NetEntity 迁移 | `EntityManager`：`GetEntity/GetNetEntity/GetCoordinates/GetNetCoordinates/TryGetEntity/TryGetNetEntity/EnsureEntity<T>`（含 HashSet/List 版本）；`EntityUid` 不再是 NetSerializable | `page-04.txt:30-44` |
| 组件状态 | `ComponentGetState`（服务端写 `args.State`）/`ComponentHandleState`（客户端读 `args.Current`），均为 `ref` 值类型事件 | `page-43.txt:75-147` |
| 自动联网 | `[RegisterComponent, NetworkedComponent]` + `[AutoGenerateComponentState]` + `[AutoNetworkedField]`；`[AutoGenerateComponentState(true)]` 触发 `AfterAutoHandleStateEvent`；`[AutoNetworkedField(true)]` 克隆引用类型 | `page-43.txt:38-73` |
| 脏标记 | `Dirty(EntityUid, Component)` 或 `Dirty(ent)`；`DirtyField(uid, comp, nameof(Field))` | `page-43.txt:23-25`、`page-71.txt:678-692` |
| 字段增量 | `[AutoGenerateComponentState(fieldDeltas: true)]`；3+ 字段且独立变化时用 | `page-71.txt:653-695` |
| 网络事件 | `RaiseNetworkEvent(ev[, session])`、`SubscribeNetworkEvent<T>(handler)`；不绑定实体；`NetMessage` 为底层 | `page-43.txt:172-194` |
| 连接握手消息 | `MsgLoginStart/MsgEncryptionRequest/MsgEncryptionResponse/MsgLoginSuccess/MsgStringTableEntries/MsgMapStrServerHandshake/MsgMapStrClientHandshake/MsgMapStrStrings/MsgConVars/MsgConCmdReg/MsgSyncTimeBase/MsgPlayerListReq/MsgPlayerList`；`NetworkResourceUploadMessage`、`GamePrototypeLoadMessage` | `page-05.txt:19-68` |
| 预测 Checklist | 移至 Shared；标 Networked/自动状态；系统 shared 或抽象+子类；依赖先预测化；改字段必 dirty；大组件用 DirtyField；用预测 API；随机可预测；实测 | `page-49.txt:23-38` |
| 预测 API | `PlayPredicted(sound, ent, user)`、`PopupPredicted`、`PopupClient`、`PredictedSpawnAtPosition`、`PredictedSpawnAttachedTo`、`PredictedDeleteEntity`、`PredictedQueueDeleteEntity` | `page-49.txt:284-352` |
| 时间守卫 | `IGameTiming.IsFirstTimePredicted`（服务端恒 true）；`IGameTiming.ApplyingState`（应用服务器状态时为 true） | `page-49.txt:353-432` |
| 容器类事件（需 ApplyingState 守卫） | `EntInsertedIntoContainerMessage`、`EntGotInsertedIntoContainerMessage`、`EntRemovedFromContainerMessage`、`EntGotRemovedFromContainerMessage`、`ContainerIsInsertingAttemptEvent`、`GotEquippedEvent`、`GotEquippedHandEvent`、`DroppedEvent`、`DamageChangedEvent`、`SolutionChangedEvent` 等 | `page-49.txt:410-432` |
| 暂停与时间 | `[AutoGenerateComponentPause]` + `[AutoPausedField]`；`TimeOffsetSerializer`；`MapInitEvent` 设首次 `NextUpdate`；`NextUpdate += UpdateInterval` | `page-49.txt:481-552`、`page-71.txt:715-763` |
| PVS 范围 | 默认客户端周围 25×25；出范围实体客户端暂停并移入 nullspace | `page-49.txt:555-558` |
| PVS 覆盖 | `AddSessionOverride`、`AddGlobalOverride`、`AddViewSubscriber` | `page-49.txt:564-568` |
| 按会话过滤 | 组件 `SendOnlyToOwner`（bool）、`SessionSpecific`（bool，触发 `ComponentGetStateAttemptEvent` 可取消） | `page-49.txt:573-588` |
| 共享随机 | `SharedRandomExtensions.PredictedProb(_timing, p, GetNetEntity(uid))`、`PredictedRandom(_timing, GetNetEntity(uid))` | `page-49.txt:598-621` |
| netsync | 组件基类 `netsync` 字段，false 则 dirty 无效 | `page-49.txt:660-666` |
| 预测 BUI | 组件状态替代 BUI 状态 + `AfterAutoHandleStateEvent` 更新；`SendPredictedMessage`；Shared 空虚 `UpdateUi` | `page-49.txt:668-697`、`page-50.txt:424-466` |

## D. 时间 / 物理 / 坐标 / 格网速查

| 项 | 内容 | 锚点 |
|---|---|---|
| 世界坐标 | 2D 右手系，+X 东、+Y 北、绕 Z 旋转；1 tile=1m²；32 texels/m；默认视图缩放 0.5（Zoom 2） | `page-06.txt:7-31` |
| 屏幕/UI 坐标 | UI 为 2D 左手系（原点左上，+Y 向下） | `page-06.txt:41-42` |
| EntityCoordinates | `EntityUid + X + Y`，相对父实体；无父指向自身 (0,0)；`GetGridId()` 对 grid 实体/太空实体返回 `GridId.Invalid`；低层方法需显式传 `IEntityManager`/`IMapManager` | `page-08.txt:5-40` |
| 格网 | chunk 按左下角为键存 hashmap；每 chunk 生成并合并 fixture（16×16 满=1 fixture）；分裂用 chunk 节点 floodfill | `page-07.txt:5-27` |
| 物理组件 | `PhysicsComponent`、`FixturesComponent`、`JointsComponent`；fixture 有 `layer`/`mask`（A.mask ∩ B.layer 则碰撞）；非 hard fixture 不碰撞但发事件 | `page-09.txt:13, 66-91` |
| 物理字段 | Mass/InvMass/Inertia/InvI/LocalCenter/FixedRotation/LinearDamping/AngularDamping/Restitution/Friction | `page-09.txt:41-64` |
| 物理性能组件 | `CollideOnAnchorComponent`（锚定状态变化时切换碰撞）、`CollisionWakeComponent`（睡眠且无 joint 时关碰撞） | `page-09.txt:93-98` |
| 物理事件 | `MoveEvent`、`RotateEvent`、`EntParentChangedMessage`、`CollisionChangeEvent`、`PreventCollideEvent`（仅单实体，不用于组过滤）；事件不递归 raise | `page-09.txt:109-122` |
| 物理 CVar | `angsleeptol`、`linsleeptol`、`sleepallowed`；CCD 暂不支持 | `page-09.txt:30-39` |
| 调试命令 | `physics <overlay>`、`showchunkbb`、`showgridnodes`、`showbb`、`physics shapes`、`showrays`、`showpos` | `page-07.txt:29-35`、`page-09.txt:24-28`、`page-74.txt:169-188` |

## E. 内容系统（SS14）速查

| 项 | 内容 | 锚点 |
|---|---|---|
| 化学-代谢 | `MetabolizerComponent`（`maxReagents`、`metabolizerTypes`、`groups` 如 Food/Drink/Poison/Narcotic）；`OrganType` 条件区分物种；默认约每秒一次 | `page-57.txt:9-57` |
| 试剂 | `type: reagent`，字段 id/name/parent/desc/color/spritePath/physicalDesc/boilingPoint/meltingPoint/metabolisms；效果如 `SatiateThirst`、`HealthChange`、`MovespeedModifier`；条件如 `ReagentThreshold(min)` | `page-59.txt:5-101` |
| 反应 | `type: reaction`，reactants(amount/catalyst)/products/effects（如 `ExplosionReactionEffect` 带 devastationRange 等与 scaled/maxScale） | `page-58.txt:5-51` |
| 溶液容器 | `SolutionContainerManager.solutions.<name>.maxVol/reagents[{ReagentId,Quantity}]`；能力组件 `DrainableSolutionComponent`、`DrawableSolutionComponent`、`ExaminableSolutionComponent`、`FitsInDispenserComponent`、`InjectableSolutionComponent`、`RefillableSolutionComponent`（各带 `solution` 字段指定目标） | `page-60.txt:5-95` |
| 可破坏 | `Damageable` + `Destructible.thresholds[].trigger(!type:DamageTrigger damage:N)/behaviors(!type:SpawnEntitiesBehavior, !type:DoActsBehavior acts:["Destruction"])`；接口 `IThresholdTrigger`、`IThresholdBehavior` | `page-62.txt:6-80` |
| 构造图 | `type: constructionGraph`（id/start/nodes/edges）；节点可换原型并迁移容器；步骤 Tool/Material/Component/Tag/MultipleTags(allTags=AND, anyTags=OR)；`IGraphAction`、`IEdgeCondition` | `page-61.txt:25-118` |
| 实体表 | `type: entityTable` + `table: !type:AllSelector/GroupSelector/NestedSelector/EntSelector/NoneSelector`；字段 `children/id/weight/prob/rolls/amount/tableId`；`!type:ConstantNumberSelector`/`RangeNumberSelector`；`EntityTableSystem.GetSpawns(selector, Random?)` | `page-64.txt:5-215` |
| 设备网络 | `DeviceNetwork` 组件字段：deviceNetId/receiveFrequency/receiveFrequencyId/transmitFrequency/transmitFrequencyId/address/customAddress/prefix/receiveAll/autoConnect/sendBroadcastAttemptEvent；连接组件 `WirelessNetworkConnection(range)` 等；包事件 `DeviceNetworkPacketEvent`，负载 `NetworkPayload`（Dictionary<string,object>）；`DeviceNetIdDefaults`：Private=0、Wired=1、Wireless=2、Apc=3、AtmosDevices=4 | `page-63.txt:4-130` |
| 节点网络 | `NodeContainer.nodes`（如 `!type:AdjacentNode nodeGroupID: Apc/WireNet`）、`Node`（`NodeGroupID`、`GetReachableNodes`、`RefreshNodeGroup`、`GetReachableCompatibleNodes`）、`INodeGroup`/`BaseNodeGroup`、`NodeGroupFactory.MakeNodeGroup`；组 ID：Apc→ApcNetNodeGroup、MVPower/HVPower→PowerNetNodeGroup | `page-65.txt:9-178` |
| NPC/HTN | `HTNComponent`、`NPCBlackboard`（Dictionary<string,object>）；YAML `type: htnCompound`（branches[].tasks[].id）、`type: htnPrimitive`（operator: !type:XxxOperator、preconditions: - !type:KeyExistsPrecondition）；规划时间切片 | `page-66.txt:4-112` |
| 寻路 | `PathfindingSystem`；chunk 内 4×4 breadcrumbs 合并多边形；portal 连图；A*+BFS；`pathflags`；图更新约 0.45s；命令 `npc`、`showhtn`、`pathfinder` | `page-66.txt:121-148`、`page-74.txt:178-179` |
| Body | `BodyComponent`、`VisualBodyComponent`、`body_organs` 容器；器官 `VisualOrganComponent`/`VisualOrganMarkingsComponent`；缺 relations 系统 | `page-55.txt:16-43` |
| 本地化 | `.ftl` 于 `Resources/Locale/<lang>`；`Loc.GetString(id, ("k", v))`；函数 `CAPITALIZE/GENDER/PROPER/THE/INDEFINITE/SUBJECT/OBJECT/POSS-PRONOUN/POSS-ADJ/REFLEXIVE/CONJUGATE-BE/CONJUGATE-HAVE/CONJUGATE-BASIC`；实体 `ent-<Id>` + `.desc` | `page-45.txt:12-264` |

## F. 调试工具与约定速查

| 项 | 内容 | 锚点 |
|---|---|---|
| 快捷键 | `~` 控制台；F3 调试覆盖；F5 实体生成；F6 tile 生成；B sandbox；Shift+F4 UI | `page-74.txt:6-26` |
| VV | `vv <path>`、`vv IPlayerManager`、`vv SIPlayerManager`、`vv CEPhysicsSystem`、`vv SE…`、`vv <EntityUid>`、`vv guihover`；`vvread/vvwrite/vvinvoke` | `page-74.txt:28-65` |
| 工具 | `devwindow`（副控制台 + UI 树）、`dotnet run --project Content.YAMLLinter`、`dotnet test [--filter]`、`csi`/`scsi`、`watch`、`guidump`、`net_graph 1`、`togglelight`、`tp`、`aghost`、`restartroundnow`、`deadmin` | `page-74.txt:66-198` |
| Toolshed 语法 | 省略 `|` 的管线；`help`/`explain`；变量 `=> $x`、`var`/`val`；`$self`/`$more`/`$marked`；`;` 终止符；blocks `{ ... }`；`emplace`（`$value/$wx/$wy/$proto/$name/$desc/$paused`）与 `do`（`$ID/$PID/$WX/$WY/$LX/$LY/$SELF`）；类型参数 `comp:get<T>`；`IAsType<T>` 自动转换；`T -> IEnumerable<T>` | `page-12.txt:16-264`、`page-17.txt`、`page-18.txt`、`page-19.txt`、`page-20.txt` |
| Toolshed 命令族 | 源 `entities/ent/spawn:at/spawn:on/spawn:attached/self`；过滤 `with/prototyped/paused/nearby/named`；变换 `comp:has/pos/mappos/count/…`；修改 `delete/replace/tp:coords/tp:to/tp:into/comp:add/comp:ensure/comp:rm` | `page-14.txt:8-75`、`page-15.txt` |
| 自定义 Toolshed 命令 | 继承 `ToolshedCommand`、类名以 `Command` 结尾、`[ToolshedCommand]`、方法 `[CommandImplementation]`；`[PipedArgument]`、`[CommandInverted]`（not 前缀）、`IInvocationContext`（`ReadVar/WriteVar/WriteLine/WriteMarkup/WriteError`）、`TakesPipedTypeAsGenericAttribute`、`TypeParameterParsers`、`CommandArgument(typeof(Parser))`；权限 `AnyCommandAttribute/AdminCommandAttribute`；本地化键 `command-description-<name>`、`command-help-<name>`、`command-arg-hint-<cmd>-<arg>` | `page-25.txt:7-436` |
| Toolshed 环境 | `ToolshedEnvironment`（昂贵，应缓存）；默认环境 `ToolshedManager.DefaultEnvironment` 含所有 `[ToolshedCommand]`；`IInvocationContext.CheckInvokable` 是安全边界；`tsh(...)` 可从 scsi 调用 | `page-21.txt`、`page-22.txt`、`page-23.txt` |
| 约定-系统 API | 公开方法 `Entity<T?>` 在前；首步 `Resolve(ent, ref ent.Comp)`（DEBUG 检查归属；`logMissing` 可关）；`Resolve` 支持 2–4 个组件重载 | `page-71.txt:424-474` |
| 约定-事件 | Method Event 禁止（除非被系统方法包装）；Event 后缀；`OnXEvent`；struct by-ref；EventBus 优先于 C# event；DoAfter 用事件不用 async | `page-71.txt:499-565` |
| 约定-性能 | 迭代器 vs 返回集合；sealed 类；事件优于 Update；变量捕获注意；字段增量；守卫后再 Dirty | `page-71.txt:573-695`、`page-49.txt:707-725` |
| 约定-时间 | 静态周期用 `TimeSpan` 而非 float；比较 `CurTime` 而非累加 frameTime | `page-71.txt:697-708` |
| 约定-命名 | 仅当类型存在于 client/server 程序集才加 `Client`/`Server` 前缀 | `page-71.txt:765-775` |
| 构建配置 | Debug / DebugOpt / Tools / Release；`TOOLS` 预处理器宏控制 csi 等工具 | `page-34.txt:15-32`、`page-39.txt:14-18` |
| 预处理器宏 | `DEBUG`、`TOOLS`、`RELEASE`、`FULL_RELEASE`、`DEVELOPMENT`、`WINDOWS/UNIX/LINUX/MACOS`、`EXCEPTION_TOLERANCE`、`CLIENT_SCRIPTING`、`USE_SYSTEM_SQLITE` | `page-39.txt:14-26` |
| 配置/CVar | TOML 文件 `server_config.toml` / `client_config.toml`；`cvar` 命令；`--cvar foo.bar=123`；`ROBUST_CVARS`（分号）；`ROBUST_CVAR_` 前缀（`__`→`.`） | `page-73.txt:5-58` |
| 服务器 HTTP API | `GET /status`、`GET /info`、Watchdog `POST /shutdown`、`POST /update`（`WatchdogToken` 头匹配 `watchdog.token`）；tags：`18+`、`lang:`、`rp:none/low/med/high`、`region:`、`no_tag_infer` | `page-36.txt:15-183` |
| 用户数据目录 | 服务器 `--data-dir` 或可执行旁 `data`；客户端 `--self-contained` → `user_data`，否则 `%APPDATA%/$UserDataDirectoryName/data` 等；`IResourceManager.UserData` | `page-37.txt:5-23` |
| 版本兼容 | SemVer-ish；major 无保证；minor 不保 ABI/网络兼容；patch 兼容 | `page-38.txt:7-33` |
| 构建/模块 | `manifest.yml`：modules、assemblyPrefix、windowIconSet、splashLogo、defaultWindowTitle、multiWindow、clientAssemblies；`Robust.Client.WebView` 模块（CEF） | `page-11.txt:5-27`、`page-31.txt:8-24` |
| 沙盒 | 加载前校验 IL 可验证 + 成员白名单；禁用 `Activator.CreateInstance` → `IDynamicTypeFactory.CreateInstance` / `ISandboxHelper.CreateInstance`；`stackalloc` 不可用 | `page-35.txt:8-56` |

## G. 证据锚点索引（≥15 条）

1. `web_refs/w05-ss14-docs-site/page-01.txt:21-113` — 继承树反例（Borg/CoffeeMaker）与组合方案、组件去逻辑。
2. `web_refs/w05-ss14-docs-site/page-01.txt:140-207` — `FooSystem`/`FooComponent`/`FooInteractCounterChangedEvent` 完整示例。
3. `web_refs/w05-ss14-docs-site/page-01.txt:293-385` — directed/broadcast、lifestage、cancellable、handled、ensuring、method event。
4. `web_refs/w05-ss14-docs-site/page-01.txt:392-435` — ECS FAQ：E/C vs ECS、为何组件无封装、接口为何被事件取代、`RaiseLocalEvent` 重载。
5. `web_refs/w05-ss14-docs-site/page-02.txt:38-157` — IoC 注册/解析、`[Dependency]`、`IPostInjectInit`、`InjectDependencies`。
6. `web_refs/w05-ss14-docs-site/page-03.txt:39-237` — 序列化 API 与 DataDefinition/DataField/自定义序列化器。
7. `web_refs/w05-ss14-docs-site/page-04.txt:6-44` — NetEntity 与 EntityUid 分离及迁移。
8. `web_refs/w05-ss14-docs-site/page-05.txt:8-69` — 连接握手时序全图。
9. `web_refs/w05-ss14-docs-site/page-07.txt:8-27` — 格网 chunk fixture 与 floodfill 分裂。
10. `web_refs/w05-ss14-docs-site/page-09.txt:13-143` — 物理管线、组件字段、事件、调试问题表。
11. `web_refs/w05-ss14-docs-site/page-10.txt:52-348` — Partial Prototypes 全部节点类型与标签、FAQ。
12. `web_refs/w05-ss14-docs-site/page-12.txt:16-264` — Toolshed 管线、help/explain、错误示例。
13. `web_refs/w05-ss14-docs-site/page-25.txt:7-436` — 自定义 Toolshed 命令全部属性与限制。
14. `web_refs/w05-ss14-docs-site/page-27.txt:14-131` — 光照/FoV 管线、VSM、wall bleed、未竟改进。
15. `web_refs/w05-ss14-docs-site/page-29.txt:11-598` — Control/布局/XAML/UI Controller。
16. `web_refs/w05-ss14-docs-site/page-43.txt:19-365` — 组件状态、自动联网、网络事件、PVS。
17. `web_refs/w05-ss14-docs-site/page-45.txt:12-264` — Fluent 语法、函数、实体本地化。
18. `web_refs/w05-ss14-docs-site/page-47.txt:16-207` — Appearance/Visualizer/GenericVisualizer、精灵层映射。
19. `web_refs/w05-ss14-docs-site/page-49.txt:16-821` — 预测指南全篇（Checklist、示例、PVS、随机、BUI、陷阱）。
20. `web_refs/w05-ss14-docs-site/page-53.txt:6-329` — YAML 继承规则、abstract、IInheritingPrototype、Always/NeverPushInheritance。
21. `web_refs/w05-ss14-docs-site/page-54.txt:7-258` — 集成测试结构与 PoolManager/TestPair。
22. `web_refs/w05-ss14-docs-site/page-61.txt:25-118` — 构造图节点/边/步骤。
23. `web_refs/w05-ss14-docs-site/page-63.txt:4-130` — 设备网络字段表。
24. `web_refs/w05-ss14-docs-site/page-64.txt:5-215` — 实体表选择器体系。
25. `web_refs/w05-ss14-docs-site/page-66.txt:4-148` — HTN、context steering、寻路图。
26. `web_refs/w05-ss14-docs-site/page-71.txt:424-763` — 系统 API/事件/字段增量/TimeSpan 约定。
27. `web_refs/w05-ss14-docs-site/page-74.txt:6-198` — 调试快捷键、VV、Linter、集成测试、csi/scsi、控制台命令。
28. `web_refs/w05-ss14-docs-site/page-76.txt:160-168` — YAML 标量字符串解析说明。
29. `web_refs/w05-ss14-docs-site/page-10.txt:290-296` — `partialNoOriginalError` 校验开关。
30. `web_refs/w05-ss14-docs-site/page-50.txt:87-94` — StyleNano 被 Sheetlet 取代的说明。

## H. 未验证项

- 所有 API 名/类名/字段名均取自在线文档，未对照 14-space-station-14 / RobustToolbox 源码验证是否存在或改名。
- 在线页与 `space-wizards/docs` 仓库 HEAD 是否逐字一致未验证（HTML 内 `git-repository-url` 指向 `blob/master/src/en/...`）。
- 性能与规模数字（>250 玩家@20 tick、字段增量省 80–90% 流量、GC server 测试时间减半、StyleNano 1318/1600 行）为文档自述，未复测。
- 文档引用的外部 PR/issue/视频链接未抓取。
- 未抓取社区/管理/会议页面，站点可能另有未纳入本次范围的架构讨论内容。

## I. 关键规则、阈值与数字汇总（全部为文档自述）

| 规则/数字 | 说明 | 锚点 |
|---|---|---|
| 1 格 = 1m²；32 texels/m | 世界度量与精灵密度 | `page-06.txt:11-12` |
| 默认视图缩放 0.5（Zoom 2） | 相机默认矩阵，无旋转、居中于客户端附着的实体 | `page-06.txt:26-31` |
| 16×16 全满 chunk 仅 1 个 fixture | 格网碰撞体尽量合并；fixture 不跨 chunk | `page-07.txt:8-14` |
| 碰撞判定 | A 的 `mask` 与 B 的 `layer` 有交集才碰撞；非 hard fixture 不碰撞但发事件 | `page-09.txt:70-91` |
| 物理睡眠 CVar | `angsleeptol`、`linsleeptol`、`sleepallowed`（不建议关闭） | `page-09.txt:33-39` |
| 物理 island | 以 awake body 为起点沿接触与关节扩展成岛，整岛求解/睡眠以稳定堆叠 | `page-09.txt:20-22, 140-143` |
| 图更新节流约 0.45 秒 | 寻路图仅对脏 chunk 更新，脏 chunk 内并行 | `page-66.txt:130` |
| 避障方向数 12 | context steering 的 Interest 与 Danger 数组长度 | `page-66.txt:115-117` |
| 寻路子块 4×4 | 每 tile 细分为 breadcrumbs 再合并为多边形 | `page-66.txt:133` |
| 代谢频率约每秒 1 次 | 器官从血液中取化学物质；`maxReagents` 限制并发试剂数 | `page-57.txt:37-38` |
| PVS 默认 25×25 方形 | 以客户端附着实体为中心；出范围实体被暂停并移入 nullspace | `page-49.txt:555-558` |
| 字段增量阈值建议 | 3 个以上字段且经常独立变化时启用；可省 80–90% 流量 | `page-71.txt:671-695` |
| 软阴影 7 点采样 | 垂直光轴方向固定间距采样后取最近遮挡距离 | `page-27.txt:43` |
| 阴影图 2 draw call（极坐标） | 原为 4 个透视投影 draw call；GL3 用 2 通道浮点、GLES2 用 RGBA8 模拟 | `page-27.txt:26-30` |
| 粒子/渲染无关：`[CommonSheetlet]` | 所有 Sheetlet 必须带此属性，否则规则不会加入样式表 | `page-50.txt:100-106` |
| 字段命名转换 | C# PascalCase `Sound` → YAML camelCase `sound`；可显式改名 | `page-42.txt:358-365` |
| `MapInitEvent` 首次 `NextUpdate` | 不设会导致每 tick 触发直到追上当前时间 | `page-49.txt:518-524` |
| `NextUpdate += Interval` | 不用 `curTime + Interval`，避免每次吃掉余量导致漂移 | `page-49.txt:537-542` |
| 纯服务端组件禁加 `[NetworkedComponent]` | 不报错但会静默破坏其他组件联网 | `page-49.txt:812-821` |
| 每次预测 tick 重放 10+ 次 | 客户端断点/打印会看到代码执行 10+ 次，属正常 | `page-49.txt:52-53` |
| 20 tick 下 >250 玩家 | PVS 多线程性能自述 | `page-43.txt:365` |
| 集成测试 GC 加速 | `COMPlus_gcServer=1` 可使集成测试时间减半 | `page-74.txt:98-105` |
| 翻译与本地化 | 上游暂不接受翻译 PR；翻译走 Weblate，新用户只能提交建议 | `page-79.txt:5-20` |
| 服务器 HTTP API 默认端口 | 与游戏 UDP 端口相同，可用 `status.*` CVar 修改 | `page-36.txt:5-10` |
| 版本兼容 | major 无保证；minor 不保 ABI 与网络；patch 网络/ABI 兼容 | `page-38.txt:7-33` |
| 模块版本匹配 | 启动器取 ≤ 当前 Robust 版本的最新模块版本 | `page-31.txt:26-31` |
| 沙盒禁用项 | `Activator.CreateInstance`（泛型 `new T()` 会生成）、`stackalloc` | `page-35.txt:16-56` |
| `netsync` 默认建议 | 视觉化正确时保持 false，避免服务端操作覆盖客户端修改 | `page-47.txt:193-197` |

## J. 反模式清单（不要照抄）

1. **组件里放行为逻辑**：文档 FAQ 明确「组件不能有封装/私有成员，否则就有逻辑」，违反 ECS 原则；接口方案因性能差且迫使组件持逻辑而被事件+系统取代（`page-01.txt:396-407`）。
2. **直接使用 Method Event**：除被 EntitySystem 方法包装外一律禁止；99.9% 情况应使用系统方法（`page-01.txt:361-364`、`page-71.txt:499-519`）。
3. **每 tick 累加 frameTime 决定更新**：在预测系统中会每 tick dirty 造成网络负载；应改用时间戳比较（`page-49.txt:434-479`）。
4. **在 Shared 代码里直接使用 `IRobustRandom`**：服务端与客户端结果不同且每次预测 tick 都变，造成 mispredict（`page-49.txt:590-604`）。
5. **用 `IsFirstTimePredicted` 掩盖 mispredict**：文档指出它在代码库中被滥用，不能修根本问题，只应做音视频去重（`page-49.txt:353-366`）。
6. **在 Shared 预测路径调用普通 `Spawn`/`DeleteEntity`/`PopupEntity`/`PlayPvs`**：会产生重复实体、报错或重复弹窗/音频（`page-49.txt:284-311`）。
7. **给纯服务端或纯客户端组件标 `[NetworkedComponent]`**：静默破坏其他组件联网（`page-49.txt:812-821`）。
8. **继续写 StyleNano 式单文件样式**：1600 行巨型列表破坏 IDE 语法高亮，已被 Sheetlet 体系取代（`page-50.txt:87-94`）。
9. **照抄旧 `AppearanceVisualizer` 类**：应改为 Visualizer 组件 + `VisualizerSystem<T>`，从而可使用事件订阅等全部 ECS 能力（`page-48.txt:8-15`）。
10. **依赖 `[AlwaysPushInheritance]` 的列表试图删除元素**：合并后子类无法移除条目；需用 Partial Prototypes 的 `!Remove/!Clear`（`page-53.txt:303-309`、`page-10.txt:244-252`）。
11. **在 Partial 中未用 `!Clear` 就修改 `parent`**：可能导致父原型重复定义而卡加载（`page-10.txt:334-341`）。
12. **在 YAML 原型列表按索引修改上游条目**：`!CombineIndex` 在上游顺序变化时会静默出错；应整体 `!Clear` 重写并承担丢失上游新增项的风险（`page-10.txt:254-266`）。
13. **用 `string + Loc.GetString(...)` 拼句子**：不同语言语序/语法不同，必须用 Fluent 变量与函数（`page-45.txt:57-72`）。
14. **在游戏模拟代码用 async 做 DoAfter**：async 不可序列化且扩散；应使用事件（`page-71.txt:562-565`）。
15. **用扩展方法（`this`）扩展 EntityUid/组件/系统**：文档称这是坏实践，应改为 EntitySystem 公开方法（`page-71.txt:476-483`）。
16. **硬编码样式颜色/资源**：应使用 ColorPalette 与 Sheetlet 配置（`page-50.txt:166-240`）。

## K. 术语对照速查（中英）

| 英文/缩写 | 中文含义 | 备注 |
|---|---|---|
| EntityUid / Entity\<T\> | 实体唯一标识 / 带组件的实体包装 | `page-69.txt:49-50`、`page-01.txt:159` |
| Component / EntitySystem | 组件（纯数据）/ 实体系统（逻辑单例） | `page-01.txt:105-127` |
| Directed / Broadcast Event | 定向事件 / 广播事件 | `page-01.txt:295-303` |
| Lifestage Event | 生命周期事件（Add/Init/Startup/Shutdown/Remove） | `page-01.txt:317-324` |
| Attempt / Cancellable Event | 尝试事件（可取消，`Cancelled`） | `page-01.txt:334-340` |
| Handled Event | 已处理事件（单系统处理，`Handled`） | `page-01.txt:342-348` |
| Ensuring Event | 确保事件（无组件则补加后执行） | `page-01.txt:350-359` |
| Dirty / Component State | 脏标记 / 组件状态（同步单位） | `page-43.txt:19-36` |
| PVS (Potentially Visible Set) | 潜在可见集（范围同步） | `page-69.txt:29-30`、`page-43.txt:351-365` |
| Prediction | 客户端预测（本地先行模拟，服务端权威校正） | `page-49.txt:4-21` |
| Mispredict | 预测不一致（客户端被服务器纠正） | `page-49.txt:19` |
| Nullspace | 空默认地图（无位置实体的归属地） | `page-49.txt:560-562` |
| PVS Override | 对特定玩家/全局/视角订阅的可见性覆盖 | `page-49.txt:564-568` |
| DataDefinition / DataField | 数据定义类型 / 数据字段（YAML 映射） | `page-03.txt:64-150` |
| Prototype / Partial Prototype | 原型 / 局部修改原型（fork 友好） | `page-10.txt:4-7` |
| RSI (Robust Station Images) | Robust 图像格式（文件夹+元数据，等价 BYOND DMI） | `page-26.txt:16-17`、`page-69.txt:25-28` |
| Appearance / Visualizer | 外观数据 / 客户端视觉化系统 | `page-47.txt:16-54` |
| HTN (Hierarchical Task Network) | 层次任务网络（NPC 规划） | `page-66.txt:4-7` |
| Context Steering | 上下文转向（方向权重避障） | `page-66.txt:114-119` |
| IoC (Inversion of Control) | 控制反转 / 依赖注入 | `page-02.txt:9-24` |
| CVar | 控制台/配置变量 | `page-69.txt:15-16`、`page-73.txt:17` |
| ACZ (Automatic Client Zip) | 服务器自托管客户端资产包 | `page-32.txt:4-7` |
| BUI (BoundUserInterface) | 绑定用户界面（服务器-客户端 UI 交互） | `page-50.txt:417-466` |
| VV (View Variables) | 变量查看/修改工具 | `page-74.txt:28-65` |
| SCSI / CSI | 服务端 / 客户端 C# 交互式脚本 | `page-74.txt:122-140` |
| Toolshed | 强类型管线调试控制台 | `page-12.txt:7-18` |
| Sheetlet | 样式规则分片（替代单文件 StyleNano） | `page-50.txt:81-106` |
| SWSL | Space Wizard Shader Language（基于 Godot 着色语言） | `page-28.txt:59-78` |
| Organ / Metabolizer | 器官（实体）/ 代谢器组件 | `page-55.txt:16-25`、`page-57.txt:9-20` |
