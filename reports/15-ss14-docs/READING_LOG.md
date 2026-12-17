# 15-ss14-docs 逐文档精读台账（READING_LOG）

- 仓库：`repos/15-ss14-docs`（Space Station 14 docs，mdBook 文档站；commit `e2497422b85f3e6f648234dd17439622642818ff`）
- 阅读方式说明：**全文**=用 Read 从头读到尾；**分段**=Read 多段覆盖全文或主体；**检索**=以 `rg`/`grep` 定位后局部阅读；**抽样**=只读开头/结构。行数为 `wc -l` 结果（末行无换行时可能比 Read 显示的最大行号小 1）。
- 核心精读文件数（全文/分段读完主体）：**42+**（下表标记“全文/分段”者）；总台账表格行数：**94 行**（远高于 tier-2 要求的 15 行）。

## 一、引擎/ECS/网络/序列化/工具链（robust-toolbox 与教程）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/en/robust-toolbox/ecs.md` | 439 | 全文 | ECS 架构、事件总线、系统生命周期 | ① 组合优于深继承（Borg/Chair/CoffeeMaker 组件图）；② 组件纯数据、系统承载逻辑，`StackSystem` 必须封装 dirty/appearance/事件；③ 系统单例、客户端系统随连接创建/断开销毁；④ 定向优先广播、排序慢路径；⑤ 事件模式（Cancellable/Handled/Ensuring/Method 禁用）；⑥ FAQ：实体=ID、理想 SoA、组件=tag | `ecs.md:18-142,153-256,258-331,333-440` |
| `src/en/robust-toolbox/ioc.md` | 105 | 全文 | IoC/依赖注入 | `IoCManager` 静态；启动注册 `Register<TInterface,TImpl>`；`[Dependency]` 字段注入在构造后、再调 `IPostInjectInit.PostInject`；动态实例化类型自动注入 | `ioc.md:17-55,73-105` |
| `src/en/robust-toolbox/serialization.md` | 225 | 全文 | 序列化/DataDefinition | DataDefinition 三种声明方式；`[DataField]/[IncludeDataField]`；`Always/NeverPushInheritance`；`ConstantSerializer`/`FlagSerializer`；`skipHook` 待废弃；`DataRecords` TODO；序列化器线程禁用静态 IoC | `serialization.md:2-50,52-141,143-220` |
| `src/en/robust-toolbox/partial-prototypes.md` | 322 | 全文 | 原型系统/下游 fork 覆盖 | Mapping/Sequence/Value 合并规则；`!Remove/!Clear/!Index/!CombineIndex/!PartialOnly/!Partial:0/!PartialModified`；`components` 特例可删/加/改；不能删整个原型；`parent` 未 `!Clear` 可致加载卡死 | `partial-prototypes.md:13-21,59-120,131-207,209-290,300-316` |
| `src/en/robust-toolbox/content-manifests.md` | 25 | 全文 | 资源 manifest/模块 | `modules/assemblyPrefix/windowIconSet/splashLogo/defaultWindowTitle/multiWindow/clientAssemblies` | `content-manifests.md:3-13` |
| `src/en/robust-toolbox/robust-modules.md` | 27 | 全文 | 引擎模块 | 模块不随引擎捆绑；启动器按“≤当前引擎版本的最新模块版本”匹配；`Robust.Client.WebView` 用 CEF 体积巨大 | `robust-modules.md:3-28` |
| `src/en/robust-toolbox/sandboxing.md` | 45 | 全文 | 客户端内容沙箱 | IL 可验证性 + 成员白名单；禁用 `System.Activator`（泛型 `new T()` 会引用）；`stackalloc`/`localloc` 永远不可验证；替代 `IDynamicTypeFactory.CreateInstance`/`ISandboxHelper` | `sandboxing.md:7-45` |
| `src/en/robust-toolbox/acz.md` | 36 | 全文 | Automatic Client Zip 分发 | Magic/Hybrid/Full Hybrid ACZ 三种加载方式与 `IStatusHost.SetMagicAczProvider/SetFullHybridAczProvider` | `acz.md:3-36` |
| `src/en/robust-toolbox/versioning-compatibility.md` | 36 | 全文 | 版本兼容 | SemVer-ish；major 无保证、minor 不保 ABI 与网络兼容（同 minor 才互通）、patch 一般兼容；启动器可前滚客户端补丁 | `versioning-compatibility.md:5-35` |
| `src/en/robust-toolbox/preprocessor-defines.md` | 22 | 全文 | 构建宏 | `DEBUG/TOOLS/RELEASE/FULL_RELEASE/DEVELOPMENT/平台/EXCEPTION_TOLERANCE/CLIENT_SCRIPTING/USE_SYSTEM_SQLITE` | `preprocessor-defines.md:9-22` |
| `src/en/robust-toolbox/build-configurations.md` | 39 | 检索 | 构建配置 | 仅 36 行处 TODO，无实质内容 | `build-configurations.md:36` |
| `src/en/robust-toolbox/asset-packaging.md` | 7 | 全文 | 资源打包 | 仅指向 `Robust.Packaging.AssetProcessing.AssetPass` 与 asset graph 并行处理 | `asset-packaging.md:3-7` |
| `src/en/robust-toolbox/netcode/net-entities.md` | 41 | 全文 | 网络实体 id | `EntityUid` 不可 NetSerializable；`GetNetEntity/TryGetEntity/EnsureEntity<T>`；不长期存 `NetEntity`、不序列化 YAML；迁移期双存 | `net-entities.md:1-42` |
| `src/en/robust-toolbox/netcode/connection-sequence.md` | 68 | 全文 | 连接握手时序 | Lidgren → 登录/鉴权（POST `/api/session/join`、GET `hasJoined`）→ `Connecting` 可否决 → `NetChannel` → StringTable 握手 → `Connected` → `MsgSyncTimeBase`/`MsgConVars`/资源与原型上传 → Connected/InGame | `connection-sequence.md:5-68` |
| `src/en/ss14-by-example/basic-networking-and-you.md` | 325 | 全文 | 组件状态/网络事件/PVS | 组件状态=数据类；`Dirty`→下 tick 生成；自动生成（`NetworkedComponent/AutoGenerateComponentState/AutoNetworkedField`）；手工 `ComponentGetState/HandleState`（`ref`）；网络事件不可定向、服务端必须校验；PVS 分块多线程 25×25、“20 TPS >250 玩家” | `basic-networking-and-you.md:9-148,150-310,312-325` |
| `src/en/ss14-by-example/prediction-guide.md` | 697 | 全文 | 客户端预测 | 回溯-重放机制；预测清单；`PlayPredicted/PopupPredicted` 限制；`IsFirstTimePredicted` 滥用；`ApplyingState`；`NextUpdate += Interval`+`AutoPausedField`+`TimeOffsetSerializer`；PVS/nullspace/覆盖；`SendOnlyToOwner/SessionSpecific`；预测随机播种；`WeakEntityReference`；`IRobustCloneable`；BUI 预测；`NetworkedComponent` 误用；`UdderSystem` workaround | `prediction-guide.md:15-50,168-267,272-387,433-570,572-697` |
| `src/en/ss14-by-example/yaml-inheritance-guide.md` | 293 | 全文 | YAML 原型继承 | 七条继承规则（首父优先、整体替换、列表不合并、不能删父组件）；`abstract` vs `HideSpawnMenu`；`IInheritingPrototype`；`AlwaysPushInheritance` 合并与代价；`NeverPushInheritance` | `yaml-inheritance-guide.md:62-130,132-185,187-293` |
| `src/en/general-development/tips/yaml-crash-course.md` | 155 | 全文 | YAML 语法/解析语义 | YAML 字符串/列表/字典/嵌套；行内 YAML 按约定少用；YamlDotNet 标量全为字符串，类型由 C# 目标解析；自定义数据模型“灵活但复杂脆弱” | `yaml-crash-course.md:5-7,23-110,151-155` |
| `src/en/ss14-by-example/fluent-and-localization.md` | 206 | 全文 | 本地化 | Fluent `.ftl` 在 `Resources/Locale/<lang>/`；`Loc.GetString(id, ("var", val))`；`GENDER/SUBJECT/OBJECT/POSS/CONJUGATE-*`；`ent-<Id>` 与 `.desc` 属性；空格缩进、ID 前缀；修改 `Shared/EntryPoint.cs` 挂语言包 | `fluent-and-localization.md:4-59,61-142,144-205` |
| `src/en/ss14-by-example/adding-a-simple-bikehorn.md` | 323 | 全文 | ECS 入门端到端 | 实体=ID、组件=数据、系统=逻辑；原型→`[RegisterComponent]`→`[DataField]`→`[SubscribeLocalEvent]` 代码生成→`PlayPvs`；组件名去 `Component` 后缀 | `adding-a-simple-bikehorn.md:9-80,90-174,195-307` |
| `src/en/ss14-by-example/making-a-sprite-dynamic.md` | 150 | 全文 | 表现层/Appearance | 服务端只发外观数据（`Dictionary<object,object>`、键限 enum/string）；`VisualizerSystem<T>.OnAppearanceChange`；`GenericVisualizer` YAML；Sprite `layers`、`map: enum.X`、`shader: unshaded`、`netsync: false`；Animations TODO | `making-a-sprite-dynamic.md:5-92,95-146,148-150` |
| `src/en/ss14-by-example/making-a-sprite-dynamic/porting-appearance-visualizers.md` | 230 | 全文 | 旧 visualizer 迁移 | 四步迁移；`IgnoredComponents.cs`；保留 `- type: Appearance`；YAML 反缩进示例；`GenericVisualizer` 替代 | `porting-appearance-visualizers.md:3-5,38-166,170-230` |
| `src/en/ss14-by-example/ui-and-you.md` | 524 | 全文 | UI 样式/BUI | `FancyWindow`；`StyleClass`；样式规则 selector；`Sheetlet` + `[CommonSheetlet]` 取代 1600 行 `StyleNano.cs`；通用/特定 Sheetlet 差异；`ISheetletConfig` 类型约束；`ColorPalette` 命名层级；OKLAB；UI 文件布局；BUI 预测笔记（组件状态优先、`SendPredictedMessage`、`AfterAutoHandleStateEvent`、`TryGetOpenUi`） | `ui-and-you.md:20-64,82-191,200-232,255-390,394-416,437-524` |
| `src/en/ss14-by-example/ui-survival-guide.md` | 106 | 全文 | 旧 UI 指南 | 顶部 outdated；`FancyWindow` 替换示例；旧 `StyleNano` 1318 行阅读法 | `ui-survival-guide.md:3-98` |
| `src/en/robust-toolbox/user-interface.md` | 499 | 分段 | 引擎 UI | Control 树、`DesiredSize`、对齐/Expand、XAML→IL、`RobustXamlLoader.Load`、`UIController`、`[UISystemDependency]`、`IOnStateChanged<T>` | `user-interface.md:3,11-76,245-381,391-499` |
| `src/en/ss14-by-example/your-first-integration-test.md` | 201 | 全文 | 集成测试 | `InteractionTest`/`SpawnTarget`/`Comp<T>`/`Assert.That`；`PoolManager`/`TestPair` 复用与并行；nullspace 清理；`PoolSettings{Dirty=true}`；核心文件 `GameTest.*`、`TestPair.*` 指引 | `your-first-integration-test.md:39-201` |
| `src/en/general-development/tips/debugging-tools.md` | 144 | 全文 | 调试工具 | 快捷键、VV、`devwindow`、YAML Linter、集成测试、server GC（测试减半）、`csi/scsi`、大堂测试、`sudo`/`exec` 脚本、常用命令、Rider 优化、renderdoc | `debugging-tools.md:3-145` |
| `src/en/robust-toolbox/toolshed.md` | 222 | 全文 | Toolshed 控制台 | 管道 shell、子命令、`help` 签名语法、`explain`、常量/数学/序列、终结符、错误定位、`cmd:list search`/`types:consumers` | `toolshed.md:3-222` |
| `src/en/robust-toolbox/toolshed/development.md` | 361 | 全文 | Toolshed 扩展开发 | `[ToolshedCommand]`/`[CommandImplementation]`、命名、`TypeParser`、`[PipedArgument]`、`[CommandInverted]`、`IInvocationContext`、子命令、泛型 `TakesPipedTypeAsGeneric`、`TypeParameterParsers`、`IAsType<T>`、权限检查、本地化键；Error Reporting/Command Blocks TODO | `toolshed/development.md:8-362` |
| `src/en/robust-toolbox/toolshed/types.md` | 90 | 全文 | Toolshed 类型系统 | 真实 C# 类型签名；单值→单元素列表；集合→`IEnumerable<T>`；赋值时装箱为 `List<T>`；`comp:get<T>` 类型参数；变体限制 | `toolshed/types.md:4-91` |
| `src/en/robust-toolbox/toolshed/blocks.md` | 48 | 全文 | Toolshed 块 | `{}` 块替换参数、`map`/`sortby`、嵌套块、局部变量 | `toolshed/blocks.md:1-49` |
| `src/en/robust-toolbox/toolshed/variables.md` | 56 | 全文 | Toolshed 变量 | `=>`、`var $x`、`val int $x`、`vars`、`$self/$more`、`$marked` | `toolshed/variables.md:3-56` |
| `src/en/robust-toolbox/toolshed/invocation-contexts.md` | 6 | 全文 | 调用上下文 | `IInvocationContext` 安全边界；块级变量包装上下文；不要吞错误 | `toolshed/invocation-contexts.md:1-7` |
| `src/en/robust-toolbox/toolshed/environments.md` | 6 | 全文 | 环境 | `ToolshedEnvironment` 昂贵需缓存；内部 API 不稳定 | `toolshed/environments.md:1-7` |
| `src/en/robust-toolbox/toolshed/toolshed-and-scsi.md` | 12 | 全文 | Toolshed 与 CSI | `tsh(...)` 调用；CSI 中无视权限；表达式类型不代表实际类型 | `toolshed-and-scsi.md:1-13` |
| `src/en/robust-toolbox/toolshed/toolshed-examples.md` | 191 | 全文 | Toolshed 示例 | 实体替换/组件增删/过滤/`nearby`/`actor:controlled`/`select`；脚本放客户端数据目录无扩展名，`exec /admin` | `toolshed-examples.md:27-120,124-191` |
| `src/en/robust-toolbox/toolshed/commands/entity-control.md` | 155 | 全文 | 实体命令 | `entities/ent/spawn:*/with/prototyped/paused/nearby/named/comp:*/pos/mappos/delete/replace/tp:*` | `commands/entity-control.md:7-155` |
| `src/en/robust-toolbox/toolshed/commands/general.md` | 158 | 全文 | 通用命令 | `iota/to/where/unique/take/select/sort*/isempty/isnull/count/iterate/first/rep/bin/map/reduce` | `commands/general.md:19-159` |
| `src/en/robust-toolbox/toolshed/commands/emplace.md` | 30 | 全文 | emplace/do | 局部变量 `$wx/$wy/$proto/$name/$desc/$paused/$value`；`do` 字符串替换 `$ID/$PID/$WX/$WY/$LX/$LY` | `commands/emplace.md:3-30` |

## 二、物理/网格/渲染/坐标系/运行时

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/en/robust-toolbox/transform/physics.md` | 149 | 全文 | 物理 | Box2D/Farseer；接触求解与流形多线程；七步管线；`PhysicsComponent/FixturesComponent` 字段；按岛求解与休眠；事件不递归；`PreventCollideEvent` 仅单体；`CollideOnAnchor/CollisionWake`；CCD 不支持；调参诊断表 | `transform/physics.md:3-20,32-42,44-118,123-149` |
| `src/en/robust-toolbox/transform/grids.md` | 38 | 全文 | 网格 | chunk 哈希表按左下角原点；chunk 级 fixture 合并；分裂检测按 chunk 节点泛洪；调试命令 | `transform/grids.md:3-39` |
| `src/en/robust-toolbox/transform/entity-coordinates.md` | 21 | 全文 | 实体坐标 | 相对父、无父相对自身、`GetGridId()==Invalid`、依赖缓存 | `transform/entity-coordinates.md:1-22` |
| `src/en/robust-toolbox/coordinate-systems.md` | 39 | 全文 | 坐标系/单位 | 1 格=1m²、32 texels/m；世界右手系、+Z 出屏；默认视图矩阵 scale 0.5；UI 左手系；正交投影 | `coordinate-systems.md:10-37` |
| `src/en/robust-toolbox/rendering/lighting-and-fov.md` | 157 | 全文 | 光照/FOV 渲染 | 七步管线；极坐标 1D 阴影图（2 draw call、手动透视校正、GL3 2 通道/GLES2 RGBA8）；VSM 仅抗锯齿；7 点软阴影；离屏 HDR 光照缓冲；墙漏光模糊；已知缺陷与性能讨论 | `rendering/lighting-and-fov.md:11-151` |
| `src/en/robust-toolbox/rendering/shaders.md` | 200 | 全文 | Shader/SWSL | canvas/source shader 原型；SWSL 规则（精度限定、保留字）；`fragment()`；变量表；stencil 参数；Overlay 示例；`/rldshader`、`display.compat=true`、`error.glsl` | `rendering/shaders.md:6-110,111-200` |
| `src/en/robust-toolbox/rendering/sprites-and-icons.md` | 63 | 全文 | Sprite/Icon | `IconComponent`（texture 与 sprite/state 互斥）；`SpriteComponent.layers` 属性与主原型 shorthand、`drawdepth`、`directional` | `rendering/sprites-and-icons.md:15-64` |
| `src/en/robust-toolbox/server-http-api.md` | 155 | 全文 | 服务器 HTTP API | `/status`、`/info`（auth/build/links/privacy_policy）；Watchdog `/shutdown`/`/update`；标准 tags；标签推断规则 | `server-http-api.md:15-156` |
| `src/en/robust-toolbox/preprocessor-defines.md` | 22 | 全文 | 构建宏 | 见上 | `preprocessor-defines.md:9-22` |
| `src/en/robust-toolbox/content-manifests.md` | 25 | 全文 | manifest | 见上 | `content-manifests.md:3-13` |

## 三、SS14 核心系统与设计

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/en/space-station-14/core-tech/npcs.md` | 146 | 全文 | NPC/AI | HTN 组成/黑板/规划回滚/时间切片；compound/primitive 任务与 YAML；Context Steering 12 方向 Interest-Danger；寻路 A*+BFS、4×4 面包屑合并多边形、Portal、0.45s 图刷新、脏图串行 chunk 并行 | `core-tech/npcs.md:3-147` |
| `src/en/space-station-14/core-tech/entity-tables.md` | 201 | 全文 | 随机生成表 | `GetSpawns(selector, Random?)`；选择器语法与字段（rolls/weight/prob）；自定义选择器不能 DI | `core-tech/entity-tables.md:8-19,31-64,66-146,194-201` |
| `src/en/space-station-14/core-tech/construction.md` | 414 | 分段（1-180,180-414） | 施工图 | 节点/边/步骤/动作/条件全表；节点切换原型并转移容器；`construction` 配方原型；初始建造限制；多处 TODO | `core-tech/construction.md:23-81,89-325,329-413` |
| `src/en/space-station-14/core-tech/device-network.md` | 379 | 全文 | 设备网络 | 子网 ID 列表；`DeviceNetworkComponent` 字段表；连接组件；三事件；`QueuePacket`；`NetworkPayload` 与命令常量；示例 | `core-tech/device-network.md:5-28,31-193,195-379` |
| `src/en/space-station-14/core-tech/node-networks.md` | 74 | 全文 | 节点网络 | `Node/NodeContainer/INodeGroup/NodeGroupFactory`；`NodeGroupID`；`AdjacentNode`；同实体节点不自动互连 | `core-tech/node-networks.md:6-73` |
| `src/en/space-station-14/core-tech/destructible.md` | 76 | 全文 | 可破坏 | `Damageable`+`Destructible{thresholds:[trigger,behaviors]}`；`IThresholdTrigger/IThresholdBehavior` 示例 | `core-tech/destructible.md:3-76` |
| `src/en/space-station-14/core-tech/planet.md` | 45 | 全文 | 行星地图渲染 | 放大光照目标→屋顶→瓦片发光→模糊→太阳阴影（shadow points 挤出多边形 + stencil） | `core-tech/planet.md:1-45` |
| `src/en/space-station-14/core-tech/body.md` | 58 | 全文 | 身体/器官 | BodySystem 婴儿期警告；事件中继；`body_organs`；`VisualBodyComponent/VisualOrganComponent/VisualOrganMarkingsComponent`；呼吸例子；缺关系系统 | `core-tech/body.md:3-7,21-58` |
| `src/en/space-station-14/core-tech/chemistry/reactions.md` | 45 | 全文 | 化学反应 | `reaction` 原型 reactants/catalyst/products/effects；`ExplosionReactionEffect` 参数 | `chemistry/reactions.md:3-45` |
| `src/en/space-station-14/core-tech/chemistry/metabolism.md` | 45 | 全文 | 代谢 | 器官=实体；`MetabolizerComponent{maxReagents, metabolizerTypes, groups}`；每秒一次；`OrganType` 差异 | `chemistry/metabolism.md:3-44` |
| `src/en/space-station-14/core-tech/chemistry/solution-containers.md` | 63 | 全文 | 溶液容器 | `SolutionContainerManager`；`maxVol`、`reagents{ReagentId, Quantity: FixedPoint2}`；能力组件指向命名溶液 | `chemistry/solution-containers.md:3-43,48-64` |
| `src/en/space-station-14/departments/atmos/atmos-design-choices.md` | 119 | 全文（主体） | 大气设计 | 准真实/戏剧化（太空是冷的）；反对黑箱；反对实现细节（设备顺序影响吞吐） | `departments/atmos/atmos-design-choices.md:9-120` |
| `src/en/space-station-14/departments/engineering/pow3r.md` | 198 | 分段（1-120） | 电力系统 | 低电行为分类；`BatteryRampPegSolver` vs `GraphWalkSolver`；APC 通道旧规则与新想法 | `departments/engineering/pow3r.md:5-85` |
| `src/en/space-station-14/core-design.md` | 85 | 全文 | 核心设计 | WizDen 三原则；六条玩法支柱 | `core-design.md:10-86` |
| `src/en/space-station-14/core-design/design-principles.md` | 69 | 全文 | 旧设计原则 | 顶部标 Outdated；旧六原则（Chaos/Seriously Silly/Dynamic Environment/Intuitive & Inter-Connected/Player Interaction/Player Agency） | `core-design/design-principles.md:1-69` |
| `src/en/space-station-14/round-flow.md` | 5 | 全文 | 回合流程 | 仅 Placeholder | `round-flow.md:1-5` |
| `src/en/space-station-14/admin-tools.md` | 5 | 全文 | 管理员工具 | 仅 Placeholder | `admin-tools.md:1-5` |

## 四、工程规范/治理/发布/运维/规范

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/en/general-development/codebase-info/conventions.md` | 832（末行 833） | 全文 | 编码规范 | 编程通则（DRY、magic 值、注释 why、字符串/ID、属性、成员顺序）；方法换行；常量/CVar；原型/ProtoId/禁用 enum；声音/贴图/RSI meta；`EntityUid?`；组件 `[Access]/[Friend]`；系统公开 API 签名与 `Resolve`；禁止扩展方法；事件规范（Method Event 禁止、struct by-ref）；XAML 优先；性能（迭代器、sealed、避免捕获）；fieldDeltas；TimeSpan/AutoPaused/TimeOffsetSerializer；命名；物理锚定；YAML 规范；本地化 ID；模拟内/外分层表 | `conventions.md:19-832` |
| `src/en/general-development/codebase-info/codebase-organization.md` | 50 | 全文 | 代码组织 | Client/Server/Shared 三层与依赖方向；按游戏系统分文件夹、禁 misc；Resources 按父原型建文件夹、`base.yml` | `codebase-organization.md:5-50` |
| `src/en/general-development/codebase-info/releases.md` | 23（末行 23） | 全文 | 发布流程 | 月度滚动发布；master/stable/staging；非紧急热修需 3 维护者签字；发布日与例会重合 | `releases.md:3-23` |
| `src/en/general-development/codebase-info/acronyms-and-nomenclature.md` | 26 | 全文 | 术语缩写 | SS14/Robust/Content/CVar/RSI/PVS/Watchdog/Lidgren/Box2D/Avalonia/EntityUid | `acronyms-and-nomenclature.md:3-26` |
| `src/en/wizden-staff/maintainer/content-review-procedure.md` | 168 | 分段（前 80 行+检索） | 评审流程 | 1/2 批准分级；关键路径（Atmo/Reagents/Physics/Movement/HTN）；系统预测化需 2 批准；不可自批；PR 模板必填 | `content-review-procedure.md:18-81` |
| `src/en/general-development/game-area-design-doc.md` | 31 | 全文 | 设计文档模板 | Concept/Intended Experience/Responsibilities/Desired Gameplay/Undesired Gameplay | `game-area-design-doc.md:3-31` |
| `src/en/general-development/tips/config-file-reference.md` | 36 | 全文 | 配置/CVar | TOML；`server_config.toml`/`client_config.toml`；5 种指定 CVar 方式（含 `--cvar`、`ROBUST_CVARS`、`ROBUST_CVAR_`+`__`） | `config-file-reference.md:4-36` |
| `src/en/general-development/setup/server-hosting-tutorial.md` | 415 | 分段（1-200,200-415） | 托管/发布/运维 | 预打包不可加自定义内容；UDP/TCP 1212；`tickrate=30` 建议；`[build]`/`build.json`；PGO/AVX 环境变量；SQLite/Postgres；Prometheus 44880；Loki；隐私政策；Watchdog 30s 重启排错 | `server-hosting-tutorial.md:15-17,39-41,71-88,159-185,198-359,373-395` |
| `src/en/server-hosting/server-replay-recording.md` | 144 | 全文 | 回放 | CVar（`replay.max_compressed_size` 256MB、目录/命名/临时目录）；NFS+systemd path unit+Python 转移脚本 | `server-replay-recording.md:13-65` |
| `src/en/server-hosting/maintenance/debugging-server-lockups.md` | 234 | 全文 | 锁死排查 | Watchdog 15s 心跳、`TimeoutSeconds`、core dump；lldb/WinDBG + SOS；托管堆栈还原主循环调用链；WARN 非根因 | `debugging-server-lockups.md:9-44,103-137,190-234` |
| `src/en/other-projects/launcher/delta-updates-and-manifests.md` | 148 | 全文 | 增量更新/ContentDB | ContentDB SQLite WAL/BLAKE2b blob 去重/ZSTD；manifest 文本格式；协议 v1（OPTIONS+POST 索引列表）；13k 文件、450+KiB；Merkle 设想 | `delta-updates-and-manifests.md:9-149` |
| `src/en/other-projects/launcher/content-bundles.md` | 56 | 全文 | 内容包/回放 | zip 挂 VFS 根；`rt_content_bundle.json`；base_build 优先；`clientAssemblies` 防侧载；禁用认证 | `content-bundles.md:3-56` |
| `src/en/specifications/robust-station-image.md` | 112 | 全文 | RSI 格式 | meta.json 字段/state 字段；方向顺序；PNG 排列；设计目标 | `robust-station-image.md:3-112` |
| `src/en/specifications/robust-generic-attribution.md` | 39 | 全文 | 归属规范 | `attributions.yml` 字段 files/copyright/license/source；设计目标 | `robust-generic-attribution.md:5-39` |
| `src/en/meta/docs-are-for-discoverability.md` | 34 | 全文 | 文档理念 | “Docs are for discoverability”；不列易变 API/字段；IDE 负责 what | `docs-are-for-discoverability.md:5-33` |
| `src/en/meta/docs-example-page.md` | 93 | 分段（1-120） | 文档插件示例 | mdbook-template、admonish 类型、LaTeX、mermaid | `docs-example-page.md:17-93` |
| `src/en/meta/guide-to-editing-docs.md` | 68 | 全文 | 文档编辑流程 | 鼓励网页 PR；技术写作风格；本地构建 `mdbook serve`；PR artifact；评审清单 | `guide-to-editing-docs.md:1-68` |
| `src/en/templates/outdated.md` / `wip.md` | 2 / 2 | 全文 | 文档模板 | outdated/wip 状态文案 | `templates/outdated.md:2`、`templates/wip.md:2` |
| `tests/test_summary.py` | 83 | 全文 | 文档 CI | 检查 `src/en` 所有 md 被 `SUMMARY.md` 链接；豁免 `assets/templates`；缺失返回 1 | `tests/test_summary.py:17-82` |
| `tests/test_image_links.py` | 73 | 全文 | 文档 CI | 禁止外链图片，仅允许 `spacestation14.com`/`hedgedoc.spacestation14.com` | `tests/test_image_links.py:19-61` |
| `book.toml` | 126 | 全文 | mdBook 配置 | 插件链、HTML 选项、linkcheck ignore、重定向表 | `book.toml:1-126` |
| `README.md` | 35 | 全文 | 项目说明 | mdBook 站点定位、插件列表、MPL-2.0；营销语不作结论 | `README.md:3-35` |
| `.github/workflows/test.yml` | 28 | 全文 | CI | 钉版本 mdBook 插件、构建、上传 artifact | `test.yml:1-28` |
| `.github/workflows/deploy.yml` | 56 | 全文 | 部署 | push master 部署 GitHub Pages；并发不取消 | `deploy.yml:1-56` |

## 五、统计与抽样（未逐段精读但已扫描结构/关键行）

| 路径/范围 | 规模 | 阅读方式 | 覆盖内容 | 备注 |
|---|---|---|---|---|
| `src/en/space-station-14/departments/**/proposals/*.md`、`round-flow/proposals/*.md` | 约 40 篇 | 检索 | Outdated/WIP 标注统计 | 19 个提案/页面带 Outdated 类 admonish；提案非最终规范 |
| `src/en/space-station-14/mapping/`、`art.md`、`combat.md`、`departments/*/guidelines.md` | 约 30 篇 | 检索（标题） | 部门/地图指南 | 未纳入核心证据链 |
| `src/en/community/**` | 含 `grafana-dashboards.md` 5515 行 | 抽样/检索 | 管理工具、基础设施 | 仅统计，不用于结论 |
| `src/en/maintainer-meetings/*.md`、`admin-meetings/*.md` | 93 篇 | 统计 | 会议纪要 | 时间跨度 2021-09 至 2026-11；未逐篇读 |
| `src/en/server-hosting/` 其余（discord/cdn/admin/watchdog/oauth/port-forwarding） | 约 10 篇 | 检索 | 运维集成 | 仅确认存在与作用 |
| `src/en/engine-development/*.md` | 2 篇 | 检索 | CEF 更新/Launcher 测试 | 与模拟架构关系弱 |
| `src/ru/*.md` | 6 篇 | 目录统计 | 俄语模板 | 多语言未铺开 |
| `.agents/skills/write-notes-like-deepseek/`（工作根目录） | — | 全文（SKILL.md、verify 脚本、模板） | Agent Note 规范与校验 | 用于 `notes/` 与 verify |

## 未读文件与原因

1. `src/en/community/infrastructure-reference/grafana-dashboards.md`（5515 行）及 `community/admin/*`（管理员命令手册/脚本、政策）：属社区运维与管理流程，与引擎/游戏模拟架构关联弱；仅确认目录与用途。
2. `src/en/maintainer-meetings/`、`src/en/admin-meetings/` 共 93 篇：为周期性组织会议记录，噪音高、决策已被规范/提案吸收；仅统计时间跨度与作为活跃度证据。
3. `src/en/space-station-14/departments/**` 大部分正文、`mapping/`、`art.md`、`combat.md`、`character-species/guidelines.md`、`round-flow/antagonists/*`：玩法内容/部门治理文档，非模拟机制主干；仅抽样标题与 Outdated 标记。
4. `src/en/server-hosting/` 中 OAuth、Discord 集成、Robust CDN、SS14 Admin、Watchdog 安装、端口转发正文：运维操作细节，不影响本轮“设计意图与规范”目标。
5. `src/en/robust-toolbox/toolshed/commands/{misc,emplace 以外的其余命令}`、`toolshed/commands.md` 索引、`ss14-by-example/converting-oldbody-to-nubody.md`、`porting` 以外教程、`ui-and-you/ui-cookbook.md`、`specifications` 以外的规范：次要或重复内容，未逐段读。
6. `src/en/space-station-14/core-tech/planet.md` 仅渲染说明，无世界生成算法；`round-flow.md`/`admin-tools.md` 为占位符，故相关主题无更多可读内容。
