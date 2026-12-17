# 15-ss14-docs 附录（APPENDIX）：规则速查、页面索引与证据锚点

> 配套主报告：`REPORT.md`；路径均相对 `repos/15-ss14-docs/`。本附录为速查与索引用途，所有锚点均经本次阅读核对（行号可能因仓库版本略有偏移，符号名更稳）。

## A. 规则速查表

### A.1 ECS 与事件规则
| 主题 | 规则 | 反例/触发条件 | 锚点 |
|---|---|---|---|
| 组件职责 | 组件只存数据或作标记；逻辑全部在 EntitySystem | 在 `StackComponent.amount` 属性里做变更（会漏 dirty/外观/事件） | `ecs.md:119-142` |
| 组件语法 | 继承 `Component`，`[RegisterComponent]`，`sealed partial`；YAML 组件名=类名去掉 `Component` | 在 YAML 写 `PlaySoundOnUseComponent` | `adding-a-simple-bikehorn.md:155-174` |
| 逻辑入口 | 优先事件订阅；系统公共方法作为 API；`Resolve(ent, ref comp)` 在首行 | 用 Method Event 代替系统方法 | `conventions.md:407-440,461-480` |
| 系统依赖 | `[Dependency]` 注入其他系统/管理器；不能循环依赖（IoC 字段注入解决） | 在方法里 `IoCManager.Resolve` | `ecs.md:270-308`；`conventions.md:446-459` |
| 系统生命周期 | 自动创建单例；服务端≈进程；客户端随连接创建、断开 shutdown/移除 | 客户端系统未做关闭清理 | `ecs.md:258-268` |
| 定向 vs 广播 | 定向事件优先（更高效，支持生命周期事件）；广播事件所有订阅者收 | 对所有实体用广播 | `ecs.md:313-325` |
| 排序事件 | 订阅时声明 before/after 系统类型；慢路径 | 无排序需求也用 | `ecs.md:326-331` |
| 事件模式 | 不可变：Lifestage（ComponentAdd/Init/Startup/Shutdown/Remove，仅引擎产生、总是定向）、信息事件；可变：Cancellable（`Cancelled`）、Handled（`Handled`）、Ensuring（定向+广播兜底）、Method Event（禁用，除非系统方法内部包装） | 直接 `RaiseLocalEvent(uid, new ChangeDamageEvent(10))` | `ecs.md:333-403`；`conventions.md:463-480` |
| 事件实现规范 | struct + `[ByRefEvent]` + `RaiseLocalEvent(ref ev)`；处理器 `OnXxxEvent`；类名以 `Event` 结尾；输入在构造设；广播事件带实体字段 | 用 class 事件/未标 ByRefEvent；用 C# event 做模拟内通信 | `conventions.md:485-511`；`ecs.md:405-409` |
| 组件访问控制 | 字段 public，用 `[Access(typeof(System))]`/`[Friend]` 限改；setter 禁止逻辑 | 组件属性 setter 里 `Loc.GetString(value)` 或副作用 | `conventions.md:129-137,362-379` |
| 可选实体 | 用可空 `EntityUid?`/`Entity<T?>`，禁止 `EntityUid.Invalid` 表示缺失 | 用 Invalid 当哨兵 | `conventions.md:357-360,407-415` |
| 禁止扩展方法 | 不得在 `EntityUid`、组件、系统上写扩展方法 | `public static void Foo(this EntityUid uid)` | `conventions.md:442-444` |
| 组件弊病 | 禁止共享抽象组件（旧代码例外）；共享组件整体放 `Content.Shared` | 为少量服务端字段抽象 Shared 组件 | `prediction-guide.md:670` |

### A.2 数据字段、原型与 YAML 规则
| 主题 | 规则 | 反例/注意 | 锚点 |
|---|---|---|---|
| DataField | `[DataField]` 标字段；键名默认 camelCase，可不写 `[DataField("x")]`；默认值省略写入（`alwaysWrite` 可强制） | 把 `Sound` 写成 `sound` 时忽略自动规则 | `serialization.md:104-133`；`adding-a-simple-bikehorn.md:224-227` |
| DataDefinition | `[DataDefinition]` 或继承带 `[ImplicitDataDefinitionForInheritors]` 的类型，或被 `[MeansDataDefinition]` 的注解（`[Prototype]`）标记；需无参构造；需 `partial` | 忘记无参构造 | `serialization.md:52-102` |
| IncludeDataField | 以整个 MappingDataNode 合并；写入最后、已有键不覆盖 | 误以为按某键读写 | `serialization.md:135-141` |
| 继承开关 | `[AlwaysPushInheritance]`：映射条目也下推；List/HashSet/Dictionary 合并（无法删条目）。`[NeverPushInheritance]`：不下推（如 `abstract`） | 以为子原型可删父列表项 | `serialization.md:200-205`；`yaml-inheritance-guide.md:256-291` |
| 原型继承 | 单/多父；字段取首个在 YAML 设置该字段的父；重设=整体替换（列表不合并）；不能删父组件；抽象父须无该组件 | 子原型只写新 tag 导致旧 tag 丢失 | `yaml-inheritance-guide.md:116-130` |
| abstract 与 HideSpawnMenu | `abstract: true` 不可生成、不进 F5、被集成测试忽略；`categories: [HideSpawnMenu]` 仅隐藏生成菜单、仍可代码生成 | 用 HideSpawnMenu 当抽象父 | `yaml-inheritance-guide.md:132-185` |
| 自定义可继承原型 | 实现 `IInheritingPrototype`：`Parents`（`[ParentDataField(typeof(AbstractPrototypeIdArraySerializer<T>))]`）、`Abstract`（`[NeverPushInheritance][AbstractDataField]`） | 漏标 `[Prototype]`/`[IdDataField]` | `yaml-inheritance-guide.md:187-239` |
| Partial 标记 | `!PartialOnly`、`!Partial:0`、`!Clear`、`!Remove`（可带值）、`!Index:n`（负索引从尾）、`!CombineIndex:n`（不推荐）、`!PartialModified`（内部禁止） | 用 `!CombineIndex` 改上游列表；用 `!Clear` 屏蔽未来新项 | `partial-prototypes.md:241-261` |
| Partial `components` | 内部按字典：`- !Remove type: X` 删除；`- type: X` 追加；给字段合并修改 | 以为 partial 可删整个原型 | `partial-prototypes.md:209-239,315-316` |
| Partial 加载顺序 | `partialPrototypes.yml` 列目录/文件顺序；`PartialFile/PartialDirectory(index)` 小 index 先应用 | `parent` 未 `!Clear` 致重复父→加载卡死 | `partial-prototypes.md:13-21,300-314` |
| YAML 解析 | 标量一律先读字符串，数字/布尔由 C# 目标类型现场解析 | 以为 YamlDotNet 做类型推断 | `yaml-crash-course.md:151-155` |
| YAML 规范 | 字段顺序 `type > abstract > parent > id > categories > name > suffix > description > components`；组件间无空行、原型间一空行；ID/组件名 PascalCase，type 名与字段 camelCase；禁止 `prefix.Something` | 为抽象父写 `sprite:` | `conventions.md:702-781` |
| 原型引用 | 不缓存原型对象，按 ID 查 `PrototypeManager`；C# 字段用 `ProtoId<T>`；避免用 enum 表示游戏内类型 | `[DataField] public SomeProto Proto;` | `conventions.md:220-232` |

### A.3 网络与预测规则
| 主题 | 规则 | 反例/陷阱 | 锚点 |
|---|---|---|---|
| 自动状态 | 共享组件 `[NetworkedComponent, AutoGenerateComponentState]`；字段 `[AutoNetworkedField]`；修改后 `Dirty`；需要先写字段再跑逻辑时用 `AutoGenerateComponentState(true)` + 订阅 `AfterAutoHandleStateEvent` | 给 Server 专属组件加 `[NetworkedComponent]`（静默破坏网络） | `basic-networking-and-you.md:21-27`；`prediction-guide.md:693-697` |
| 手工状态 | `ComponentState` 子类标 `[Serializable, NetSerializable]`；`ComponentGetState` 服务端填 `args.State`，`ComponentHandleState` 客户端读 `args.Current`；处理器参数必须 `ref` | 漏写 `ref` | `basic-networking-and-you.md:46-138` |
| 字段增量 | `AutoGenerateComponentState(fieldDeltas: true)` + `DirtyField(uid, comp, nameof(...))`；3+ 字段且各自独立变化时用（-80–90% 流量） | 每 tick 全量 `Dirty` | `conventions.md:587-630` |
| 减少 dirty | 值未变不 Dirty；高频值用“时间戳+变化率”；不要每帧改累加器字段 | `Accumulator += frameTime` | `prediction-guide.md:388-433,604-623` |
| PVS | 默认 25×25 方格；离开→客户端暂停并移入 nullspace；覆盖 API：`AddSessionOverride`/`AddGlobalOverride`/`AddViewSubscriber` | 依赖 PVS 外信息的预测（大气/电力不可预测） | `prediction-guide.md:511-530` |
| 会话裁剪 | `SendOnlyToOwner`（仅所有者）、`SessionSpecific`（逐玩家 `ComponentGetStateAttemptEvent` 可取消，开销大） | 把反派身份/违禁品默认发给所有人 | `prediction-guide.md:532-540` |
| 预测改造 | 组件/系统移 Shared；客户端空子类也要有；依赖可预测；用预测 API；随机可预测；实测 | 只把代码放 Shared 而不改事件/随机/API | `prediction-guide.md:27-38` |
| 预测副作用 | `PlayPredicted`/`PopupPredicted`/`PopupClient` 必须传 user；不能在 Update 循环或容器事件中用；服务端不能非预测调用 | `PopupEntity` 导致弹窗 10 次或不显示 | `prediction-guide.md:292-306` |
| 回卷守卫 | `IsFirstTimePredicted` 仅防视听重复（被滥用，不要信旧代码）；`ApplyingState` 跳过同状态重复应用的逻辑；`IRobustCloneable` 深拷贝引用字段 | 在 `EntInsertedIntoContainerMessage`/`GotEquippedHandEvent` 里改状态不做 ApplyingState 守卫 | `prediction-guide.md:323-387,633-636` |
| 预测随机 | `SharedRandomExtensions.PredictedProb/PredictedRandom(_timing, GetNetEntity(uid))`；同 tick 复用实例；重大随机保持不预测 | 直接 `_random.Prob` | `prediction-guide.md:542-570` |
| 预测生成/删除 | `PredictedSpawnAtPosition/AttachedTo`（无 `Spawn` 预测版）；`PredictedDeleteEntity/Queue`；v1 生成不和解 | 共享代码直接 `Spawn` 或 `DeleteEntity` | `prediction-guide.md:307-321` |
| `netsync` | 组件继承的 datafield，设 `false` 关闭网络同步 | 预测之外还希望客户端本地改字段却不关 netsync | `prediction-guide.md:587-590` |
| 网络事件 | `RaiseNetworkEvent/SubscribeNetworkEvent`，不可定向；服务端必须验证权限与转义；底层 `NetMessage` 少用 | 信任客户端发来的 `ChannelId`/`Text` | `basic-networking-and-you.md:140-310` |
| NetEntity | `EntityUid` 不可直接网络序列化；`GetNetEntity/TryGetEntity/EnsureEntity<T>`；不长期存 `NetEntity` | 把 `NetEntity` 存进组件或 YAML | `net-entities.md:11-42` |
| 弱引用缺失 | 自动网络化的 `EntityUid` 指向已删实体会报错（>2 万/天） | 不把字段置 null | `prediction-guide.md:572-585` |

### A.4 时间、暂停与序列化规则
| 主题 | 规则 | 锚点 |
|---|---|---|
| 周期表示 | 用 `TimeSpan` 而非 `float`；更新循环比较 `CurTime` 而非累积 `frameTime` | `conventions.md:632-636` |
| 定时循环 | `NextUpdate += Interval`（不吃余量）；mapinit 初始化 `CurTime + Interval`；`Dirty` | `prediction-guide.md:473-505` |
| 暂停 | `[AutoGenerateComponentPause]` + `[AutoPausedField]` 自动平移运行时改动的 `TimeSpan` | `conventions.md:640-665` |
| 时间偏移 | `TimeOffsetSerializer` 用于绝对时间；暂停以暂停时刻为基准；映射时原型写零 | `conventions.md:667-684` |

### A.5 NPC / 实体表 / 施工 / 可破坏 / 网络设备速查
| 系统 | 关键数据/接口 | 关键数字/约定 | 锚点 |
|---|---|---|---|
| HTN | `HTNComponent`、根 compound task、`NPCBlackboard: Dictionary<string,object>`、`List<int>` 分支序列、`htnCompound`/`htnPrimitive`、operator `!type:` | 12 方向 Context Steering；寻路 4×4 面包屑；图刷新 0.45s；A*+BFS | `npcs.md:3-147` |
| EntityTable | `entityTable` 原型 + `table: !type:All/Group/Ent/Nested/NoneSelector`；`prob/weight/rolls`；`Constant/RangeNumberSelector` | `GetSpawns(selector, Random?)` | `entity-tables.md:8-146,194-201` |
| 施工图 | `constructionGraph`（`start`、`graph[{node, entity, actions, edges[{to, completed, conditions, steps}]}]`）；`construction`（`graph/startNode/targetNode/objectType/placementMode/conditions`） | 初始建造禁 tool 步骤、不查边条件 | `construction.md:23-180,329-413` |
| 可破坏 | `Damageable` + `Destructible.thresholds[{trigger, behaviors}]`；`IThresholdTrigger`/`IThresholdBehavior` | `DamageTrigger{damage:300}` 示例 | `destructible.md:3-76` |
| 设备网络 | `DeviceNetworkComponent`（`deviceNetId/receiveFrequency(Id)/transmitFrequency(Id)/address/customAddress/prefix/receiveAll/autoConnect/sendBroadcastAttemptEvent`）；连接组件；`DeviceNetworkPacketEvent`、`BeforeBroadcastAttemptEvent`；`QueuePacket` | 子网：Private/Wired/Wireless/Apc/AtmosDevices；前缀如 `Vnt-` | `device-network.md:5-285` |
| 节点网络 | `Node`（`PipeNode`/`AdjacentNode`）、`NodeContainer`、`INodeGroup`、`NodeGroupID`、`NodeGroupFactory.MakeNodeGroup` | 同实体节点不会自动互连 | `node-networks.md:6-73` |
| 化学 | `reaction`（reactants/catalyst/products/effects）；`MetabolizerComponent{maxReagents, metabolizerTypes, groups}`；`SolutionContainerManager.solutions{name:{maxVol, reagents[{ReagentId, Quantity}]}}` | 代谢默认每秒一次；`maxReagents: 3` | `chemistry/reactions.md:3-45`、`metabolism.md:3-44`、`solution-containers.md:3-64` |

### A.6 物理/网格/渲染/工具链速查
| 主题 | 规则/数字 | 锚点 |
|---|---|---|
| 单位与坐标 | 1 瓦片 = 1 m²；1 m = 32 texels；世界右手系（+X 东、+Y 北、+Z 出屏）；默认视图矩阵缩放 0.5；UI 左手系 | `coordinate-systems.md:10-37` |
| 物理步 | 控制器 → 宽相位 → 剔除 → 窄相位（`ManifoldManager`）→ 建岛 → 逐岛求解 → 写回 `TransformComponent` 并统一抛 `MoveEvent` | `transform/physics.md:13-20` |
| 物理要点 | 事件不递归；无 CCD；`PreventCollideEvent` 仅单实体对单实体；休眠 cvar `sleepallowed/angsleeptol/linsleeptol` | `transform/physics.md:28-42,102,116-117` |
| 网格 | chunk 哈希表按左下角；fixture 按 chunk 合并（16×16 满=1）；分裂用 chunk 连通块节点泛洪 | `transform/grids.md:3-29` |
| 光照/FOV | 1D 极坐标阴影图 2 draw call；GL3 2 通道 / GLES2 RGBA8；VSM 用于抗锯齿；7 点软阴影；光照 HDR 离屏可降分辨率；墙漏光高斯模糊 | `rendering/lighting-and-fov.md:11-109` |
| Shader | canvas（`blend_mode/light_mode`）或 source（SWSL，必须 `highp/lowp`，仅 `fragment()`）；变量 `FRAGCOORD/COLOR/lightMap/modulate/SCREEN_PIXEL_SIZE/TIME`；stencil 参数默认 `Keep/Always/全1`；`/rldshader`、`display.compat=true` | `rendering/shaders.md:6-110,181-197` |
| Sprite | `layers` 顺序绘制（后者在上）；主 `sprite` 为层的默认 RSI；`drawdepth` 高者恒上；`directional` 控方向切换；`shader: unshaded` 不受光照；`netsync` 默认应为 false（视觉由 visualizer 做时） | `rendering/sprites-and-icons.md:27-64`、`making-a-sprite-dynamic.md:95-146` |
| 控制台 | `help` 签名语法；`explain` 只对合法命令；`;` 丢弃管道值；`|` 可选；`not` 取反；`=>` 赋值；`$self/$more/$marked` | `toolshed.md:29-222`；`toolshed/variables.md:3-56` |
| 主循环堆栈 | `Program.Main → Start → ParsedMain → BaseServer.MainLoop → GameLoop.Run → BaseServer.Input(FrameEventArgs) → NetManager.ProcessPackets → DispatchNetMessage` | `maintenance/debugging-server-lockups.md:103-137,190-221` |
| Watchdog | 游戏每 15s ping；超过 `TimeoutSeconds` 即杀并重启；默认抓 core dump（`TimeoutDumpType` 可调） | `debugging-server-lockups.md:9-44` |
| 回放 | `replay.auto_record=true`；`max_compressed_size` 默认 256MB；`replay.directory=replays/`；`auto_record_name={year}_{month}_{day}-{hour}_{minute}-round_{round}.zip`；`auto_record_temp_dir` | `server-replay-recording.md:13-25` |
| 服务器网络 | UDP 1212 主游戏（`net.port`）；TCP 1212 HTTP 状态（`status.bind`）；`tickrate` 推荐 30；metrics 端口 44880；DB 默认 SQLite `preferences.db` | `server-hosting-tutorial.md:39-41,72-75,249-282` |
| 内容分发 | manifest 文本：`Robust Content Manifest 1` + 每行 BLAKE2b-256 大写十六进制 + 路径，路径排序；协议 v1（OPTIONS 协商 + POST 32 位 LE 索引）；约 13k 文件/450+KiB | `delta-updates-and-manifests.md:43-148` |
| RSI | `meta.json`：version/size/states/license/copyright/load/metaAtlas；state：name/flags/directions(1/4/8)/delays；方向序 South,North,East,West,SE,SW,NE,NW | `robust-station-image.md:3-112` |
| 发布/评审 | 月度发布，`master/stable/staging`；非紧急热修 3 维护者；1 批准=轻量清理/小 bugfix（不触关键路径）/小影响；2 批准=重构/预测化/关键 bugfix | `releases.md:3-23`、`content-review-procedure.md:64-81` |

## B. 文档页面索引（按主题）

- **入门/总览**：`src/index.md`、`README.md`、`src/SUMMARY.md`、`src/en/meta/guide-to-editing-docs.md`、`src/en/meta/docs-are-for-discoverability.md`、`src/en/general-development/codebase-info/acronyms-and-nomenclature.md`。
- **ECS/架构/规范**：`src/en/robust-toolbox/ecs.md`、`ioc.md`、`serialization.md`、`partial-prototypes.md`、`content-manifests.md`、`robust-modules.md`、`sandboxing.md`、`versioning-compatibility.md`；`src/en/general-development/codebase-info/conventions.md`、`codebase-organization.md`；`src/en/general-development/tips/yaml-crash-course.md`、`config-file-reference.md`。
- **网络/预测**：`src/en/ss14-by-example/basic-networking-and-you.md`、`prediction-guide.md`、`src/en/robust-toolbox/netcode/net-entities.md`、`connection-sequence.md`、`server-http-api.md`、`other-projects/launcher/delta-updates-and-manifests.md`、`content-bundles.md`。
- **表现层（UI/精灵/Shader）**：`src/en/ss14-by-example/making-a-sprite-dynamic.md`、`making-a-sprite-dynamic/porting-appearance-visualizers.md`、`ui-and-you.md`、`ui-survival-guide.md`、`src/en/robust-toolbox/user-interface.md`、`rendering/sprites-and-icons.md`、`rendering/shaders.md`、`rendering/lighting-and-fov.md`、`src/en/space-station-14/core-tech/planet.md`、`src/en/specifications/robust-station-image.md`、`robust-generic-attribution.md`。
- **物理/网格/坐标**：`src/en/robust-toolbox/transform/physics.md`、`grids.md`、`entity-coordinates.md`、`coordinate-systems.md`。
- **核心游戏系统**：`src/en/space-station-14/core-tech/npcs.md`、`entity-tables.md`、`construction.md`、`destructible.md`、`device-network.md`、`node-networks.md`、`body.md`、`chemistry/{reactions,metabolism,solution-containers}.md`；`departments/atmos/atmos-design-choices.md`、`departments/engineering/pow3r.md`。
- **调试/测试/工具**：`src/en/general-development/tips/debugging-tools.md`、`src/en/ss14-by-example/your-first-integration-test.md`、`src/en/robust-toolbox/toolshed.md` 与 `toolshed/**`（`development.md`、`types.md`、`blocks.md`、`variables.md`、`invocation-contexts.md`、`environments.md`、`toolshed-and-scsi.md`、`toolshed-examples.md`、`commands/entity-control.md`、`commands/general.md`、`commands/emplace.md`）、`src/en/robust-toolbox/acz.md`、`asset-packaging.md`、`server-hosting/maintenance/debugging-server-lockups.md`。
- **设计/治理/运维**：`src/en/space-station-14/core-design.md`、`core-design/design-principles.md`（Outdated）、`src/en/general-development/game-area-design-doc.md`、`codebase-info/releases.md`、`src/en/wizden-staff/maintainer/content-review-procedure.md`、`src/en/general-development/setup/server-hosting-tutorial.md`、`src/en/server-hosting/server-replay-recording.md`、`src/en/server-hosting/*`、`src/en/community/**`、`src/en/meta/docs-example-page.md`。
- **模板/站点**：`src/en/templates/{outdated,wip,stub,legacy,porting,proposal,department-design-template,toolshed-command-head}.md`、`book.toml`、`tests/test_summary.py`、`tests/test_image_links.py`、`.github/workflows/{test,deploy,test-summary,test-image-links}.yml`。

## C. 证据锚点索引（≥25 条，逐条真实）

| # | 锚点 | 证据内容 | 用途 |
|---|---|---|---|
| 1 | `src/en/robust-toolbox/ecs.md:120-122` | `StackComponent`/`StackSystem` 必须封装改动（dirty、appearance、`StackCountChanged`） | 组件纯数据论证 |
| 2 | `src/en/robust-toolbox/ecs.md:258-268` | 系统单例；客户端系统随连接创建、断开移除 | 生命周期 |
| 3 | `src/en/robust-toolbox/ecs.md:326-331` | 排序事件走更慢路径 | 事件性能 |
| 4 | `src/en/robust-toolbox/ecs.md:369-375` | Ensuring 事件依赖“定向先于广播” | 事件模式 |
| 5 | `src/en/robust-toolbox/ecs.md:422-431` | 理想实体=ID、组件按类型数组存储、组件=带数据 tag | 数据模型 |
| 6 | `src/en/robust-toolbox/ioc.md:77-105` | 字段注入在构造后；`IPostInjectInit`；`InjectDependencies` | IoC |
| 7 | `src/en/robust-toolbox/serialization.md:55-62` | 数据定义需无参构造、`partial`、源码生成 Copy | 序列化 |
| 8 | `src/en/robust-toolbox/serialization.md:135-141` | `[IncludeDataField]` 写入最后、已有键不覆盖 | 序列化 |
| 9 | `src/en/robust-toolbox/serialization.md:200-205` | `[AlwaysPushInheritance]`/`[NeverPushInheritance]` | 继承 |
| 10 | `src/en/robust-toolbox/serialization.md:215` | 类型序列化器不得用静态 `IoCManager.Resolve`（可能无 IoC 上下文线程） | 线程坑 |
| 11 | `src/en/robust-toolbox/partial-prototypes.md:209-239` | 实体 `components` 特例：`!Remove`/追加/合并修改 | partial |
| 12 | `src/en/robust-toolbox/partial-prototypes.md:241-251` | Partial 全部标签及 `!PartialModified` 内部禁止 | partial |
| 13 | `src/en/ss14-by-example/yaml-inheritance-guide.md:118-130` | 七条继承规则（首父优先、列表替换、不能删组件） | YAML |
| 14 | `src/en/ss14-by-example/yaml-inheritance-guide.md:256-279` | `AlwaysPushInheritance` 合并 List/HashSet/Dictionary 及不可删代价 | YAML |
| 15 | `src/en/ss14-by-example/basic-networking-and-you.md:21-27` | `NetworkedComponent/AutoGenerateComponentState/AutoNetworkedField` 及 `(true)` | 网络 |
| 16 | `src/en/ss14-by-example/basic-networking-and-you.md:312-325` | PVS 分块、多线程、减少作弊；20 TPS >250 玩家 | PVS |
| 17 | `src/en/ss14-by-example/prediction-guide.md:21-25` | 回卷到过去 tick、应用状态、重放输入、服务器只发差异 | 预测 |
| 18 | `src/en/ss14-by-example/prediction-guide.md:493-497` | `NextUpdate += Interval` 而非 `= curTime + interval`（吃余量） | 定时精度 |
| 19 | `src/en/ss14-by-example/prediction-guide.md:512` | PVS 默认 25×25 方格；离开范围暂停并移入 nullspace | PVS |
| 20 | `src/en/ss14-by-example/prediction-guide.md:562-564` | `SharedRandomExtensions.PredictedProb/PredictedRandom(_timing, GetNetEntity(uid))` | 预测随机 |
| 21 | `src/en/ss14-by-example/prediction-guide.md:583` | WizDen 每天 >20000 条弱引用类报错 | 已知缺陷 |
| 22 | `src/en/ss14-by-example/prediction-guide.md:693-697` | `[NetworkedComponent]` 误用静默破坏其他组件网络化 | 陷阱 |
| 23 | `src/en/general-development/codebase-info/conventions.md:587-630` | fieldDeltas/`DirtyField` 与 80–90% 流量降幅经验法则 | 网络优化 |
| 24 | `src/en/general-development/codebase-info/conventions.md:797-832` | 模拟内/外分层判据与对照表 | 架构边界 |
| 25 | `src/en/general-development/codebase-info/codebase-organization.md:5-16` | Client/Server/Shared 程序集与依赖方向 | 分层 |
| 26 | `src/en/robust-toolbox/transform/physics.md:13-20` | 物理管线七步（控制器→宽相位→剔除→窄相位→岛→求解→写回+MoveEvent） | 物理/调度 |
| 27 | `src/en/robust-toolbox/transform/grids.md:5-29` | chunk 哈希表、fixture 合并（16×16=1）、节点泛洪分裂 | 网格 |
| 28 | `src/en/robust-toolbox/rendering/lighting-and-fov.md:27-47` | 极坐标 1D 阴影图、2 draw call、VSM、7 点软阴影 | 渲染 |
| 29 | `src/en/space-station-14/core-tech/npcs.md:21-30` | HTN 规划、`List<int>` 分支序列、回滚、时间切片、非多线程 | AI |
| 30 | `src/en/space-station-14/core-tech/npcs.md:128-135` | 图更新 0.45s、脏图串行/chunk 并行、4×4 面包屑合并多边形 | 寻路 |
| 31 | `src/en/space-station-14/core-tech/npcs.md:112-120` | Context Steering 12 方向 Interest−Danger、避免堆叠/近战后撤 | 局部避障 |
| 32 | `src/en/space-station-14/core-tech/entity-tables.md:8-9` | `GetSpawns` 接受可选 `System.Random` 用于确定性 | 随机 |
| 33 | `src/en/space-station-14/core-tech/device-network.md:41-53` | `DeviceNetworkComponent` YAML 字段清单 | 数据表 |
| 34 | `src/en/space-station-14/core-tech/construction.md:47-51` | 节点换原型并转移 `ConstructionComponent` 容器；新原型须含正确 graph/node | 施工 |
| 35 | `src/en/space-station-14/core-tech/construction.md:387-391` | 初始建造不允许 tool 步骤、不检查边条件、完成动作一次执行 | 施工限制 |
| 36 | `src/en/space-station-14/departments/atmos/atmos-design-choices.md:85-120` | 串联 Filter 设备更新顺序导致吞吐差异；应消除实现细节 | 调度/设计 |
| 37 | `src/en/space-station-14/departments/engineering/pow3r.md:65-85` | `BatteryRampPegSolver` 设计（输出地板=输入；O(n)；尖峰/双稳态） | 电力求解 |
| 38 | `src/en/space-station-14/core-tech/chemistry/metabolism.md:13-23` | `maxReagents: 3`、`metabolizerTypes`、`groups`；限制同时处理试剂原因 | 化学 |
| 39 | `src/en/space-station-14/core-tech/chemistry/reactions.md:12-28` | `ExplosionReactionEffect` 范围参数与 `scaled/maxScale: 30` | 反应 |
| 40 | `src/en/robust-toolbox/toolshed/development.md:8-25` | `[ToolshedCommand]`/`[CommandImplementation]` 命令定义与类名映射 | 工具链 |
| 41 | `src/en/robust-toolbox/toolshed/development.md:336-343` | 所有 Toolshed 命令须声明权限；`AdminTest.AllCommandsHavePermissions` 检查 | 安全/测试 |
| 42 | `src/en/robust-toolbox/user-interface.md:391-411` | `UIController` 单例、`[Dependency]` 与 `[UISystemDependency]` 区别 | UI |
| 43 | `src/en/ss14-by-example/ui-and-you.md:91-95` | 旧 `StyleNano.cs` 1600 行“不要再次发生”；Sheetlet 聚合 | 样式架构 |
| 44 | `src/en/ss14-by-example/making-a-sprite-dynamic.md:20` | Appearance 数据为 `Dictionary<object, object>`，键只支持 enum/string | 数据结构 |
| 45 | `src/en/ss14-by-example/making-a-sprite-dynamic/porting-appearance-visualizers.md:170-204` | 新客户端组件须进 `IgnoredComponents.cs`；保留 `- type: Appearance` | 迁移 |
| 46 | `src/en/other-projects/launcher/delta-updates-and-manifests.md:29-43` | ContentDB：SQLite WAL、BLAKE2b blob、ZSTD、`Content/ContentVersion/ContentEngineDependency`；13k 文件 | 分发 |
| 47 | `src/en/other-projects/launcher/delta-updates-and-manifests.md:51-60,102-122` | Manifest 文本格式、BLAKE2b 哈希、协议 v1、32 位 LE 索引 | 分发 |
| 48 | `src/en/server-hosting/maintenance/debugging-server-lockups.md:9-11` | Watchdog 15 秒 ping 与 `TimeoutSeconds` 判定 | 主循环/运维 |
| 49 | `src/en/server-hosting/maintenance/debugging-server-lockups.md:103-137` | 托管堆栈：`GameLoop.Run → BaseServer.Input(FrameEventArgs) → NetManager.ProcessPackets → DispatchNetMessage` | 主循环链 |
| 50 | `src/en/server-hosting/server-replay-recording.md:15-23` | 回放 CVar 默认值（256MB、`replays/`、文件名模板、临时目录） | 回放 |
| 51 | `src/en/specifications/robust-station-image.md:40-65` | RSI `directions` 1/4/8 与方向排列顺序、PNG 排列规则 | 资源规范 |
| 52 | `src/en/general-development/codebase-info/releases.md:3-23` | 月度发布、三分支模型（master/stable/staging）、热修 3 维护者、staging 发布前 2 天切出 | 治理 |
| 53 | `src/en/wizden-staff/maintainer/content-review-procedure.md:64-81` | 1/2 批准分级；预测化需 2 批准；关键路径点名 | 治理 |
| 54 | `src/en/general-development/setup/server-hosting-tutorial.md:171-185` | `DOTNET_TieredPGO` 等环境变量与 `ROBUST_NUMERICS_AVX` | 性能/运维 |
| 55 | `src/en/general-development/tips/debugging-tools.md:57-74` | server GC 使集成测试时间减半（`COMPlus_gcServer=1`） | 性能/测试 |
| 56 | `tests/test_summary.py:17-23,72-82` | 检查全部 md 被 SUMMARY 链接，豁免 assets/templates，缺失返回 1 | CI |
| 57 | `tests/test_image_links.py:19-21,60-61` | 仅允许两个官方域名外链图片，否则报错 | CI |
| 58 | `book.toml:9-20,45-51,54-75` | 预处理插件链、linkcheck ignore、Wiki.js 重定向表 | 文档工程 |
| 59 | `src/en/templates/outdated.md:2` | “information in this page is likely outdated…” | 过时标记 |
| 60 | `src/en/space-station-14/core-design/design-principles.md:1-3` | 顶部 Outdated admonish，旧原则仅存档 | 过时标记 |

## D. 术语速查

| 术语 | 全称/含义 | 备注 |
|---|---|---|
| SS14 | Space Station 14，SS13 的重制 | `acronyms-and-nomenclature.md:3-26` |
| RobustToolbox / Engine | SS14 的自研 C# 引擎 | 物理基于 Box2D、网络 Lidgren |
| Content | 跑在引擎上的“游戏”内容程序集（Client/Shared/Server） | 三个程序集边界 |
| ECS | Entity Component System | 组件纯数据、系统纯逻辑 |
| E/C | 旧式“组件内含逻辑”架构 | 被本代码库拒绝（`ecs.md:120-122,411-413`） |
| `EntityUid` / `Entity<T>` | 实体唯一整数 ID / 带强类型组件的包装 | `Entity<T?>` 可空 |
| `NetEntity` | 网络上的实体标识（客户端/服务端本地 UID 不同） | 不可序列化到 YAML |
| `ComponentState` | 组件网络状态数据类 | `[Serializable, NetSerializable]` |
| PVS | Potentially Visible Set，按范围同步实体 | 默认 25×25；nullspace 用于无位置实体 |
| Nullspace | 默认空地图，用于无位置抽象实体 | 反派目标/mind 等 |
| `Dirty` / `DirtyField` | 标记组件或字段需同步 | 值未变不应调用 |
| Field deltas | 字段级增量同步 | 80–90% 带宽节省经验值 |
| Prediction | 客户端预测：本地先模拟，收状态后回卷重放 | `prediction-guide.md` |
| `ApplyingState` | 客户端应用服务端状态阶段为 true | 用于跳重复副作用 |
| `IsFirstTimePredicted` | 首次预测执行为 true、重放为 false、服务端恒 true | 滥用严重 |
| DataDefinition / DataField | 可序列化数据定义 / 字段注解 | 需无参构造、`partial` |
| Prototype | YAML 原型（entity/reaction/construction/htnTask/entityTable…） | `- type: <kind>` + `id` |
| Partial Prototype | 单独文件中修改已有原型的机制 | `!Remove/!Clear/!Index/!PartialOnly` |
| `IInheritingPrototype` | 可继承自定义原型的接口 | `Parents` + `Abstract` |
| Fluent / `.ftl` | Mozilla 的本地化格式 | `Loc.GetString`；`ent-<Id>`/`.desc` |
| HTN | Hierarchical Task Network | compound/primitive task + operator |
| `NPCBlackboard` | NPC 黑板 `Dictionary<string, object>` | 规划期可回滚 |
| Context Steering | 方向 Interest−Danger 的局部避障 | 12 方向（写作时） |
| EntityTable | 递归选择器组成的随机生成表 | `All/Group/Ent/Nested/NoneSelector` |
| Construction Graph | 施工/合成状态图 | 节点/边/步骤/条件/动作 |
| Destructible | 阈值触发行为（`DamageTrigger` 等） | `IThresholdTrigger/Behavior` |
| DeviceNetwork | 设备子网/频率/地址/包事件 | Private/Wired/Wireless/Apc/AtmosDevices |
| Node Network | 管道/电线连通分量网络 | `Node/NodeContainer/INodeGroup` |
| Appearance / Visualizer | 服务端外观数据 + 客户端派生视觉 | `Dictionary<object,object>` |
| BUI | Bound User Interface | 预测化用组件状态 + `SendPredictedMessage` |
| RSI | Robust Station Image（`.rsi` 文件夹 + `meta.json` + PNG） | 方向/延迟/许可字段 |
| RGA | Robust Generic Attribution（`attributions.yml`） | files/copyright/license/source |
| ACZ | Automatic Client Zip，服务器自行分发客户端文件 | Magic/Hybrid/Full Hybrid |
| ContentDB | Launcher 的 SQLite 内容存储（按哈希去重） | BLAKE2b + 可选 ZSTD |
| CVar | 控制台/配置变量 | TOML 配置，`--cvar`/环境变量可覆盖 |
| Watchdog | 服务器托管守护进程（心跳、自动更新、重启、dump） | 15s ping；`TimeoutSeconds` |
| Toolshed | Robust 的类型化管道调试 shell | `help/explain`；权限声明 |
| `(S)CSI` | 客户端/服务端 C# 交互 REPL | 发布客户端禁用 `csi` |
| 模拟内/外 | in-simulation / out-of-simulation 分层 | 判据：暂停时该不该停止 |
| `TimeOffsetSerializer` | 绝对 `TimeSpan` 相对游戏时间序列化 | 防读档漂移 |

## E. 未验证项与文档过时标记（汇总）

1. **无法从文档仓验证的源码级问题**：主循环 tick 内系统更新顺序与执行细节；实体存储布局（稀疏集/字典/SoA）；对象池与 GC 指标；存档文件格式/版本迁移脚本；Lidgren 包格式与预测回卷缓冲结构；`Atmospherics`/`Power` 求解器当前实现是否与设计文档一致；`BodySystem` 当前进度与手术缺口；地图原型生成管线（噪声/气候/生物群系）完全无文档。
2. **文档自标未完成/占位**：`ecs.md:113` “TODO: finish this”；`serialization.md:207-209` DataRecords TODO；`build-configurations.md:36`；`toolshed/development.md:358-362`；`shaders.md:70-76`；`making-a-sprite-dynamic.md:148-150` Animations TODO；`construction.md:327,393-413` 多处 TODO；`ui-and-you.md:420-425,465-470` TODO；`round-flow.md:1-5` 与 `admin-tools.md:1-5` Placeholder；`content-bundles.md:3-5` “In progress, not final yet”。
3. **文档自标过时**：`user-interface.md:3`（outdated 模板）、`ui-survival-guide.md:3`、`core-design/design-principles.md:1-3`（Outdated!）、19 个提案/页面带 Outdated 类 admonish（如 `atmos-rework.md`、`power-generation.md`、`game-director.md` 等）。
4. **文档自述的“仍待改进”**：`ecs.md:116` “Edit all this text into something proper”；`docs-are-for-discoverability.md:35` “a lot of them are very, very old”；`prediction-guide.md:11` 大量旧代码未预测、`:328` `IsFirstTimePredicted` 被滥用、`:572-585` 每天 >20000 条报错；`lighting-and-fov.md:111-151` 软 FOV 未实现、低墙角落、高斯墙漏光取舍；`physics.md:30` 无 CCD；`partial-prototypes.md:316` 不能删除原型；`module/versioning` 的“experimental 版本非 semver”；`sandboxing.md:41-45` `stackalloc` 无解。
5. **本项目证据链性质**：所有“运行行为”证据来自官方文档叙述、代码片段或锁死文章的堆栈摘录（`debugging-server-lockups.md`），不是本仓库内可执行代码；引用 C# 类名/属性名亦来自文档，若与当前 SS14/RobustToolbox 不一致，以源码仓为准。


## F. 补充速查卡（UI、调试、迁移、排障）

### F.1 UI 与 BUI 规则速查
| 主题 | 规则 | 锚点 |
|---|---|---|
| 窗口 | 玩家向 UI 用 `FancyWindow`（带 `Stylesheet`：`Nanotrasen` 默认，`System` 管理/沙盒向但“currently not implemented”）；不要用 `DefaultWindow` 除非自建窗口 | `ss14-by-example/ui-and-you.md:22-36` |
| 样式类 | 用 `StyleClass` 常量，不硬编码颜色/资源；通用类如 `positive`、`OpenLeft/OpenRight/OpenBoth`、`LabelSubtext/LabelKeyText/LabelWeak` | `ui-and-you.md:37-64` |
| 选择器 | `Type`（含子类）、`StyleClasses`（须全含）、`StyleIdentifier`、`PseudoClasses`、`.ParentOf(...)`；越具体优先级越高 | `ui-and-you.md:116-146` |
| Sheetlet | 所有 Sheetlet 标 `[CommonSheetlet]`；通用 Sheetlet 放 `Content.Client/Stylesheets/Sheetlets`，用 `.Class` 选择、用 `GetTextureOr` 给回退根；特定 Sheetlet 与 XAML 同目录，偏好 `.Identifier`；`ISheetletConfig` 泛型约束既复用又当依赖检查（不满足会记录 error） | `ui-and-you.md:82-114,255-390` |
| 颜色 | 用 `ColorPalette`（Primary/Secondary/Positive/Negative/Highlight），层级名 `Text/Base`(+0)、`TextDark/Element`(-1)、`BackgroundLight/PressedElement`(-2)、`Background`(-3)、`BackgroundDark/DisabledElement`(-4)；新颜色用 OKLAB/OKLCH | `ui-and-you.md:200-232,394-416` |
| XAML | XAML 编译成 IL；`FooControl.xaml` + `FooControl.xaml.cs`，构造函数 `RobustXamlLoader.Load(this)`；代码隐藏需 `partial` + `[GenerateTypedNameReferences]` 或 `x:Class`；命名空间默认 `https://spacestation14.io` | `robust-toolbox/user-interface.md:245-381` |
| 控制器 | `UIController` 由 `UserInterfaceManager` 自动实例化单例；IoC 服务用 `[Dependency]`，**实体系统用 `[UISystemDependency]`**；实现 `IOnStateChanged<T>`/`IOnSystemChanged<T>` 接收回调 | `user-interface.md:391-499` |
| BUI 预测 | 优先把 BUI 状态迁到组件状态；客户端在 `AfterAutoHandleStateEvent` 中 `TryGetOpenUi<...>` 并 `Reload()`；按钮用 `SendPredictedMessage`；共享处 `TryOpenUi`；优先 `EntityUid` 重载而非 `ICommonSession` | `ui-and-you.md:469-524`；`prediction-guide.md:592-599` |
| 视觉解耦 | 服务端只 `AppearanceSystem.SetData(enumKey, value)`；客户端 `VisualizerSystem<T>.OnAppearanceChange` 或 YAML `GenericVisualizer`；简单映射不要自写 visualizer；新客户端组件须进 `IgnoredComponents.cs` 且保留 `- type: Appearance` | `making-a-sprite-dynamic.md:5-92`；`porting-appearance-visualizers.md:170-230` |

### F.2 调试与测试命令速查
| 命令/工具 | 用途 | 锚点 |
|---|---|---|
| `~` / `F3` / `F5` / `F6` / `B` / `Shift+F4` | 调试控制台 / 调试叠加 / 实体生成 / 瓦片生成 / 沙盒 / 隐藏 UI | `debugging-tools.md:3-9` |
| `vv <path|IoC|S<IoC>|CE<System>|SE<System>|EntityUid|guihover>`、`vvread/vvwrite/vvinvoke` | 查看/修改对象变量；`vv <EntityUid>` 同时开客户端与服务端 | `debugging-tools.md:11-24` |
| `devwindow` | 第二调试控制台 + UI 树视图 | `debugging-tools.md:26-31` |
| `dotnet run --project Content.YAMLLinter` | 反序列化并校验所有 `.yml` 原型字段 | `debugging-tools.md:33-37` |
| `dotnet test` / `--filter` | 集成测试；推荐 `-e COMPlus_gcServer=1` | `debugging-tools.md:39-74` |
| `csi` / `scsi` / `watch` | 客户端/服务端 C# REPL、逐帧表达式输出；发布客户端禁用、服务端需 host | `debugging-tools.md:76-84` |
| `sudo` / `exec <file>` | 以服务端控制台执行（需 `+HOST`）；执行数据目录脚本（如 `lobby`） | `debugging-tools.md:99-107` |
| `guidump`/`showrays`/`showbb`/`physics shapes`/`dumpentities`/`debugai`/`pathfinder`/`togglelight`/`net_graph`/`tp`/`aghost`/`restartroundnow`/`launchauth`/`deadmin` | 常用排障命令 | `debugging-tools.md:109-127` |
| `showchunkbb` / `showgridnodes` | 网格 fixture 与分裂节点可视化 | `transform/grids.md:33-39` |
| `physics <overlay>` / `physics com` | 物理叠加与质心 | `transform/physics.md:24,60` |
| `npc` / `showhtn` | NPC 与 HTN/寻路调试 | `core-tech/npcs.md:145-147` |
| `/rldshader`、`--cvar display.compat=true` | Shader 热重载与兼容模式测试 | `rendering/shaders.md:183-189` |
| `net.fakelagmin 0.5`、`quickinspect` | 增加假延迟、快速打开服务端/客户端组件 VV 对比预测 | `prediction-guide.md:43-45` |
| `golobby` / `forcepreset sandbox` / `game.lobbyenabled=true` | 测试大厅与跳过计时 | `debugging-tools.md:86-97` |
| `cmd:list search "awn"`、`types:consumers` | 搜索 Toolshed 命令/可接收某类型的命令 | `toolshed.md:211-222` |

### F.3 常见迁移/改造清单
- **把旧 visualizer 迁到 ECS**：① 拆数据到新组件（`sealed`、`[RegisterComponent]`、`[DataField]` public 字段）、逻辑到 `VisualizerSystem<T>`；② `OnChangeData` → `OnAppearanceChange`，`InitializeEntity` → `ComponentInit` 订阅，依赖改 `[Dependency]`，`IEntityManager` 改 `EntityManager` 或代理，`TryGetComponent<SpriteComponent>` 改 `args.Sprite`；③ YAML：保留 `Appearance`，把 `visuals:` 反缩进为新组件；④ 仅客户端组件加入 `Content.Server/Entry/IgnoredComponents.cs`；⑤ 若只是简单映射，改用 `GenericVisualizer`（`porting-appearance-visualizers.md:38-230`）。
- **把 Server 系统改造成可预测**：① 组件/系统移 Shared；② 加 `NetworkedComponent, AutoGenerateComponentState`，变化字段加 `AutoNetworkedField`，大组件用 `fieldDeltas: true` + `DirtyField`；③ 共享抽象系统 + Server/Client 非抽象子类（空客户端类也要）；④ 可预测化全部依赖；⑤ 每次改字段 `Dirty`；⑥ 换用 `PlayPredicted/PopupPredicted/PopupClient`、`PredictedSpawn*/PredictedDelete*`、`SendPredictedMessage`；⑦ 随机用 `PredictedProb/PredictedRandom`；⑧ 容器/装备/伤害/溶液事件加 `ApplyingState` 守卫；⑨ 双开客户端 + `net.fakelagmin` + `quickinspect` 实测（`prediction-guide.md:27-50,330-387,592-636`）。
- **把定时器改造成可预测/可存档**：`float Accumulator` → `TimeSpan NextUpdate`，字段加 `AutoNetworkedField, AutoPausedField`，`customTypeSerializer: typeof(TimeOffsetSerializer)`；`MapInitEvent` 初始化；`Update` 取一次 `CurTime`，`NextUpdate += Interval` 后 `Dirty`；组件标 `AutoGenerateComponentPause`（`prediction-guide.md:433-507`；`conventions.md:632-684`）。
- **为下游 fork 覆盖上游内容**：不要改上游文件；在 `partialPrototypes.yml` 注册目录/文件；YAML 中写 `- type: entity` + 同 `id`，用 `!Remove` 删组件/键、`!Clear` 清列表/字典后重写、`!Index` 插入、`!PartialOnly` 防新增；`parent` 修改前先 `!Clear`；必要时开启 `ValidateDirectory(partialNoOriginalError)` 查悬空 partial（`partial-prototypes.md:13-21,209-314`）。
- **接入新随机生成内容**：新建 `entityTable` 原型，根 `AllSelector`/`GroupSelector`；权重/概率/次数分别用 `weight/prob/rolls`；数量用 `ConstantNumberSelector`/`RangeNumberSelector`；需要复用时 `NestedSelector`；在组件中填 `!type:EntSelector` 或表引用；调用 `GetSpawns(selector, random)` 传入固定种子（`entity-tables.md:31-146`）。

### F.4 排障经验卡
| 症状 | 可能原因 | 处理 | 锚点 |
|---|---|---|---|
| 预测下弹窗/音效出现约 10 次或完全不出现 | 用了非预测 API、未传 user、在 Update/容器事件中预测、服务端以非预测方式调用 | 改用 `PopupPredicted/PlayPredicted` 并传 user；只在交互路径调用；`IsFirstTimePredicted` 仅作视听守卫 | `prediction-guide.md:292-328` |
| 客户端与服务器字段不一致、角色被拉回 | 字段变更未 `Dirty`、引用字段未深拷贝、随机不可预测、`ApplyingState` 缺失 | 值变才 Dirty；引用类型实现 `IRobustCloneable`；用 `PredictedRandom`；在状态同步触发的事件中加 `ApplyingState` 守卫 | `prediction-guide.md:330-387,542-570,604-636` |
| 其他组件突然无法网络化、UI 不填充 | 给非共享组件加了 `[NetworkedComponent]` | 移除该属性；仅在 `Content.Shared` 组件使用 | `prediction-guide.md:693-697` |
| 物理移动变慢/橡皮筋/穿过物体 | `TileFrictionController` 与 `MoverController` 顺序错误，或客户端/服务端碰撞状态不一致 | 调整物理控制器顺序；核对碰撞 layer/mask 与预测同步 | `transform/physics.md:123-138` |
| 服务器每 30 秒被 Watchdog 重启 | Watchdog `BaseUrl` 配错/不可达，不是锁死 | 修正 Watchdog 配置与网络可达性 | `server-hosting-tutorial.md:373-377` |
| 服务器锁死被杀且无明显日志 | 主循环被长时间占用（例如 `scsi` 的 `while(true)`） | 依赖默认 core dump + lldb/WinDBG + SOS 的 `clrstack`/`!clrstack` 还原托管堆栈 | `debugging-server-lockups.md:9-44,103-137,190-221` |
| YAML 修改后启动/加载异常 | 列表字段被覆盖导致 tag 丢失、partial `parent` 重复、组件名未去 `Component` 后缀、拼写错误 | 跑 YAML Linter；补全继承列表；`parent` 用 `!Clear`；核对组件命名 | `yaml-inheritance-guide.md:122-130`；`partial-prototypes.md:312-314`；`debugging-tools.md:33-37` |
| 链路/容器事件在客户端反复触发 | 容器事件会随状态同步在客户端触发，同时又被预测重放 | 用 `_timing.ApplyingState` 守卫 | `prediction-guide.md:333-387` |
| 浪费用电器/每 tick 网络拥塞 | 更新循环每 tick 改并 Dirty 所有字段 | 用时间戳+变化率或字段增量；仅变化时 Dirty | `prediction-guide.md:604-623`；`conventions.md:587-630` |

### F.5 额外证据锚点（续 C 节，61–80）
| # | 锚点 | 证据内容 | 用途 |
|---|---|---|---|
| 61 | `src/en/robust-toolbox/toolshed/development.md:145-211` | 同名命令+相同管道类型必须唯一；子命令 `[CommandImplementation("ent")]`；一旦命名全部须命名 | 工具链 |
| 62 | `src/en/robust-toolbox/toolshed/development.md:213-293` | `TakesPipedTypeAsGeneric`、`TypeParameterParsers`、`IAsType<T>` 转换 | 工具链 |
| 63 | `src/en/robust-toolbox/toolshed/types.md:74-91` | 单值→单元素列表、`IEnumerable<T>` 赋值为 `List<T>`、协变限制 | 工具链 |
| 64 | `src/en/robust-toolbox/toolshed/commands/emplace.md:3-30` | `emplace` 局部变量清单与 `do` 的字符串替换 `$ID/$PID/$WX/...` | 工具链 |
| 65 | `src/en/robust-toolbox/toolshed/environments.md:4-7` | `ToolshedEnvironment` 极贵需缓存；内部 API 不稳定 | 性能 |
| 66 | `src/en/robust-toolbox/user-interface.md:391-411` | `UIController` 单例、`[UISystemDependency]` 用于系统 | UI |
| 67 | `src/en/robust-toolbox/rendering/shaders.md:45-76` | SWSL 精度限定与 fragment 变量表；`projectionMatrix` 等为 TODO | 渲染 |
| 68 | `src/en/robust-toolbox/rendering/shaders.md:78-110` | Stencil 参数默认值（`ref 0`、`op Keep`、`func Always`、mask 全 1） | 渲染 |
| 69 | `src/en/robust-toolbox/coordinate-systems.md:10-14` | 1 格=1 m²、32 texels/m、世界右手系 | 单位 |
| 70 | `src/en/space-station-14/core-design.md:10-22` | WizDen 三原则（Vanilla/Stability/Mechanics Over Rules） | 治理 |
| 71 | `src/en/space-station-14/core-tech/body.md:21-33` | 事件中继：事件从 body 转发给器官；`body_organs` 容器 | 身体 |
| 72 | `src/en/space-station-14/core-tech/chemistry/solution-containers.md:26-43` | `maxVol/reagents{ReagentId,Quantity: FixedPoint2}`；能力组件指向命名溶液 | 化学 |
| 73 | `src/en/space-station-14/core-tech/device-network.md:195-285` | 三事件签名、`QueuePacket`、`NetworkPayload` 示例 | 网络设备 |
| 74 | `src/en/space-station-14/core-tech/node-networks.md:59-69` | `NodeGroupFactory.MakeNodeGroup`、反射属性映射实现 | 节点网络 |
| 75 | `src/en/space-station-14/core-tech/destructible.md:31-76` | `IThresholdTrigger`/`IThresholdBehavior` 示例与 `AudioHelpers.WithVariation(0.125f)` | 可破坏 |
| 76 | `src/en/ss14-by-example/fluent-and-localization.md:181-189` | `ent-<Id>` 为 name，`.desc` 属性为 description | 本地化 |
| 77 | `src/en/server-hosting/server-replay-recording.md:31-65` | NFS 共享、systemd path unit 触发 Python 脚本转移回放；游戏服务器无权删除 | 回放运维 |
| 78 | `src/en/space-station-14/departments/engineering/pow3r.md:11-26` | 欠压时各类负载的行为表（模拟/数字/白炽/荧光/加速器/内部电池） | 电力设计 |
| 79 | `src/en/general-development/tips/debugging-tools.md:99-127` | `sudo`/`exec <file>`、`guidump`、`showrays`、`physics shapes`、`net_graph`、`aghost`、`deadmin` 等 | 调试 |
| 80 | `src/en/meta/docs-example-page.md:33-75` | admonish 类型列表与模板用法 | 文档工程 |
