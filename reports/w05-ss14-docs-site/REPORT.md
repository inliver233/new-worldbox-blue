# w05-ss14-docs-site 深度调研报告：Space Station 14 官方文档站（docs.spacestation14.com）

> 性质：在线文档站快照调研（网页/Wiki 资料）。所有页面事实均以 `web_refs/w05-ss14-docs-site/page-NN.txt:行` 为锚点；页面为项目官方自述，故正文事实默认标记 [自述]，跨页归纳或向自研引擎迁移的判断标记 [推断]/[归纳]。抓取时间 2026-12-17 17:11 (+0800)，共 82 个正文页 + 首页 + 404 sitemap（见 `web_refs/w05-ss14-docs-site/INDEX.md`）。

## 0. 元信息与仓库速览

- 站点：https://docs.spacestation14.com ，标题 "The Robust Book - Space Wizards Development Wiki"，由 mdBook 生成（`web_refs/w05-ss14-docs-site/home.html`；`page-01.html` 头部 `<!-- Book generated using mdBook -->`）。[自述]
- 源仓库：每页 HTML 内嵌 `git-repository-url`，例如 `https://github.com/space-wizards/docs/blob/master/src/en/robust-toolbox/ecs.md`（`page-01.html` 源码链接）。在线站由 docs 仓库 master 构建。[自述]
- 规模：首页侧栏列出 325 条 `.html` 链接（`all_links.txt`）；本次抓取 82 个正文页，纯文本合计约 51 万字符（`pages_meta.tsv` 逐页统计，最长 `page-49.txt` 预测指南 47267 字符，其次 `page-71.txt` Conventions 33499、`page-01.txt` ECS 25884、`page-29.txt` UI 24271、`page-50.txt` UI and You 23761）。[归纳]
- 维护状态：站点内容随 docs 仓库更新，页面包含 2025–2026 年的新特性说明（如 field deltas、TimeOffsetSerializer，`page-71.txt:653-763`；`page-01.txt` 提到 Sorted events 后期加入）。部分页面自行标注 Out of Date / Work in Progress / Placeholder（见第 12 章）。[自述]
- 一句话定位：面向 Robust Toolbox 引擎与 Space Station 14 内容开发的官方技术文档站，覆盖 ECS 架构、事件总线、序列化/原型 YAML、网络同步与预测、渲染/光照/UI、调试工具链、内容系统（body/化学/构造/设备网络/NPC）以及团队开发约定。[自述]

抓取异常记录：`https://docs.spacestation14.com/sitemap.xml` 返回 HTTP 404（mdBook 无 sitemap）；首页与 82 个正文页全部 HTTP 200。未抓取 admin-meetings、maintainer-meetings、departments、wizden-staff、community 政策类页面（非引擎/架构技术内容）。

## 1. 项目定位与架构总览

页面事实：
- 站点把知识分为五大块：Robust Toolbox 引擎（`en/robust-toolbox/*`）、Space Station 14 内容与玩法（`en/space-station-14/*`）、SS14 By Example 教程（`en/ss14-by-example/*`）、General Development（约定与工具）、社区/管理（`home.html` 侧栏）。
- 引擎/游戏代码切分为 Client / Shared / Server 三个 .NET 程序集；Shared 不允许引用 Client 或 Server，Client 与 Server 可引用 Shared；Shared 的用途是「让客户端和服务端运行同一份代码以支持网络预测，以及承载共享数据类/网络消息」（`page-70.txt:6-29`）。[自述]
- 提速与工具链支柱：`[Dependency]` 字段注入的 IoC 容器（`page-02.txt:114-157`）、`ISerializationManager` 数据定义体系（`page-03.txt`）、基于 YAML 原型的内容系统（`page-10.txt`、`page-53.txt`）、事件总线（`page-01.txt:293-385`）、Toolshed/SCSI/VV 调试三轮车（`page-12.txt:7-10`、`page-74.txt:28-65`）。[归纳]

ASCII 模块依赖图（依据 `page-70.txt:6-29`、`page-01.txt`、`page-03.txt`）：

```
            +-----------------------------+
            |  Robust.Shared (引擎共享)    |  IoC / Serialization / Prototypes / ECS / NetCore
            +--------------+--------------+
                           | 被引用
        +------------------+------------------+
        v                                     v
  Content.Shared (游戏共享：            (引擎侧)
   Components/Systems/Data)  <---- 仅可引用 Shared
        ^                 ^
        |                 |
  Content.Client      Content.Server
  (UI/Visualizer/      (Atmos/Power/Botany 等
   Client Systems)      权威模拟、管理命令)
```

一次典型数据流（以「交互→组件状态复制」为例，`page-43.txt:149-171`、`page-01.txt:140-207`）：玩家输入 → 客户端预测执行 Shared 系统（若可预测）→ 服务端权威模拟 → 系统修改组件字段并 `Dirty()` → 下一 tick 服务端触发 `ComponentGetState` 打包 → 经 PVS/连接发送 → 客户端 `ComponentHandleState` 应用 → 客户端 Appearance/Visualizer 系统更新 Sprite（`page-47.txt:56-108`）。

## 2. 核心模拟循环与时间调度

页面事实：
- 系统可按「per-tick update」工作：`EntitySystem.Update(float frameTime)` 中用 `EntityQueryEnumerator<TComp>()` 遍历组件（`page-49.txt:458-477`）。[自述]
- 官方明确反对在可预测系统里累加 frameTime（会每 tick dirty 造成网络负载），推荐存「下次更新时间戳 `NextUpdate`（`TimeSpan`）」，在 Update 里与 `_timing.CurTime` 比较，并用 `NextUpdate += UpdateInterval` 而不是 `curTime + Interval`，以免吃掉余量造成长期漂移；更新后必须 `Dirty(uid, comp)` 让客户端在预测回滚时能重放该字段（`page-49.txt:479-553`）。[自述]
- 暂停语义：`[AutoGenerateComponentPause]`（组件级）+ `[AutoPausedField]`（字段级）让 `TimeSpan` 计时字段在实体暂停/恢复时自动顺延；`TimeOffsetSerializer` 把绝对时间序列化为相对当前时间，避免读档时刻影响结果；`MapInitEvent` 时设置首次 `NextUpdate`，否则会每 tick 触发直到追上当前时间（`page-49.txt:481-524`、`page-71.txt:710-763`）。[自述]
- 服务器游戏循环栈帧可见：`BaseServer.Input` → `SetupMainLoop` → `GameLoop.Run()` → `BaseServer.MainLoop()`（Toolshed 报错栈，`page-12.txt:239-242`）。[自述]
- PVS 范围外被暂停的实体，客户端不再运行其 update 循环（`page-49.txt:555-558`）。[自述]

[归纳] 该文档没有给出 tick 率常量（仅在 `page-43.txt:365` 提到 PVS「快得足以在 20 ticks-per-second 下支撑 >250 名玩家」），也没有公开 `Update` 系统间的执行顺序表；但从「事件优先、update 循环用于低频维护」的约定（`page-71.txt:602-604`）可以推断其调度哲学是：高频变化走事件，周期性逻辑走 TimeSpan 时间戳比较，暂停通过时间基准顺延实现，而非冻结独立计时器。

## 3. 世界生成与环境模拟

页面事实：
- 站点不提供程序化世界生成章节（无噪声/板块/水文/气候类文档）；与"环境模拟"最接近的是引擎的物理、光照/视野、地图格网与 SS14 的大气/化学。Robust 世界是 2D 右手坐标系（+X 东、+Y 北、旋转绕 Z，默认相机俯视 -Z），1 格=1m²，精灵 32 texels/m（`page-06.txt:7-18`）。[自述]
- 格网（Grids）即引擎级 tilemap（SS14 中对应空间站/穿梭机）：按 chunk 存储并放在以 chunk 左下角为键的哈希表中，tile 更新只影响所在 chunk；每个 chunk 生成 Box2D fixture 并尽量合并成大块（16×16 全满仅 1 个 fixture）；格网分裂时在 chunk 节点图上 floodfill 找断开连通分量再拆成新 grid，并重锚/重挂父实体（`page-07.txt:5-27`）。[自述]
- 物理：基于 Box2D 的 C# 改写（源自 Farseer 移植），多线程求解 contact constraints 与 manifold 生成，broadphase 自定义；每步流程为控制器（外力）→ broadphase → 窄相 → StartCollide/EndCollide → awake body 划 island → 求解 → 写回 `TransformComponent` 并统一发 MoveEvent（`page-09.txt:5-22`）。[自述]
- 光照/视野：3D 深度投影做 2D 阴影与 FoV，极坐标 1D 阴影图（GL3 2 通道 / GLES2 4 通道），VSM + 7 点软阴影采样，光缓冲先画光再叠 FoV 再高斯模糊做 wall bleed，最后再做一次 front-face culled FoV pass（`page-27.txt:14-83`）。[自述]
- 星球地图（planetmaps）光照：扩展 light target、自上而下绘制屋顶（rooves）颜色、tile 发射光、模糊、按太阳方向拉伸实体阴影多边形并先写 stencil（`page-67.txt:5-25`）。[自述]
- SS14 内容侧环境系统：设备网络（有线/无线/Apc/AtmosDevices 分网，`page-63.txt:20-47`）、节点网络（管道/电网，`page-65.txt:9-105`）、化学试剂/代谢/反应（`page-57.txt`–`page-60.txt`）。[自述]

[推断] 对 WorldBox-like 而言，本站在"世界生成"上几无可用材料；可借鉴的是格网 chunk 化 + 连通分量分裂算法（`page-07.txt`）、2D 阴影/FoV 管线（`page-27.txt`）与物理 island/sleeping 思路（`page-09.txt:137-143`）。

## 4. 实体、AI 与任务系统

页面事实：
- 实体模型：`EntityUid` 是唯一整数 ID（`page-42.txt:20`）；组件按需组合（示例：人类=Damageable+Buckleable+PlayerControllable，机器人=Damageable+PlayerControllable+Buckle+PowerReceiver，`page-01.txt:53-98`）；组件类必须 `sealed partial` 并带 `[RegisterComponent]`，YAML 中省略 `Component` 后缀（`page-42.txt:263-293`）。[自述]
- NPC：SS14 NPC 用层次任务网络（HTN）。`HTNComponent` 挂到 NPC 并给一个 root compound 任务；黑板书 `NPCBlackboard`（`Dictionary<string,object>`）；compound 任务含多分支，分支可带前置条件、内含若干 compound/primitive 任务；primitive 的 `Plan` 只用于规划且可失败，operator 才是执行代码；任务与 operator 是单例、可跨 NPC 复用、高度组合；规划会被时间切片、跨多个 tick（`page-66.txt:4-50`）。[自述]
- 规划语义：递归展开 compound 直到只剩原始任务，记录分支遍历路径的整数列表；plan 无效则回滚到上一个 compound 试下一分支；分支遍历字典序更小者视为更优 plan；`HTNOperator.Plan` 返回的 effects 在 update 时再交给同一 operator 复用/丢弃，可作用于黑板的临时字典（`page-66.txt:16-37`）。[自述]
- YAML 示例：炮塔的 `TurretCompound → PickRangedTargetPrimitive + RangedAttackTargetPrimitive`，否则分支 `IdleSpinCompound → WaitIdleTimePrimitive / PickRandomRotationPrimitive+RotateToTargetPrimitive+SetIdleTimePrimitive+WaitIdleTimePrimitive`；primitive 用 `operator: !type:PickRandomRotationOperator`、`preconditions: - !type:KeyExistsPrecondition` 等（`page-66.txt:51-109`）。[自述]
- 避障：context steering——12 个方向各有权重，Interest 数组减 Danger 数组得到移动方向；也用于避免同类堆叠与近战冷却时的后撤（`page-66.txt:114-119`）。[自述]
- 寻路：`PathfindingSystem` 接收异步或事件请求，延迟到下一 Update、并行计算后同步分发；仅支持 grid；图由 chunk 内 4×4 子块「breadcrumbs」合并成多边形、与旧数据比对后失效相关路径；portal 连接不同图（如对接端口）；路径搜索用 A*，BFS 向外扩展；按 `pathflags`（能否撬门等）改变节点代价；图更新节流约 0.45 秒（`page-66.txt:121-143`）。[自述]
- Body 系统：实体由多器官子实体组成，器官存于 `body_organs` 容器，事件经 body 中继给器官（如 Respiratator 的 `Inhale()` → 器官存气体 → 肺代谢）；`VisualBodyComponent` + 器官上的 `VisualOrganComponent`/`VisualOrganMarkingsComponent` 拼装精灵；缺少 relations 系统来定义器官结构与顺序（`page-55.txt:16-43`）。[自述]
- 交互与任务类：`DoAfter` 被文档要求用事件而非 async（`page-71.txt:562-565`）；集成测试以交互（hug）为例演示 `InteractionPopupSystem` 与 `Interact()` 模拟（`page-54.txt:36-50, 178-220`）。[自述]

## 5. 宏观系统

页面事实：
- 本站不含国家/文明/经济等世界模拟宏观系统文档。SS14 内容侧宏观系统包括：回合流（Round Flow，仅占位，`page-82.txt`）、部门与角色、化学/医疗/代谢（`page-57.txt`–`page-59.txt`）、构造图（`page-61.txt`）、设备网络与节点网络（`page-63.txt`、`page-65.txt`）、实体表刷怪/容器填充（`page-64.txt`）、NPC 与炮塔（`page-66.txt`）。[自述]
- 化学系统：器官即实体，带 `MetabolizerComponent` 定义可代谢的「代谢组」（Food/Drink/Poison/Narcotic 等）；`maxReagents` 限制同时处理数量以避免堆叠毒药伤害爆炸；器官带 organ types 作为物种标记，用 `OrganType` 条件区分物种反应（`page-57.txt:9-57`）；试剂 prototype 字段含 color/boilingPoint/meltingPoint/metabolisms（`page-59.txt:5-42`）；反应 prototype 定义 reactants（可标 `catalyst: True`）/products/effects（`page-58.txt:5-51`）。[自述]
- 设备网络：实体入网获地址，每条包是 `DeviceNetworkPacketEvent` 事件，负载 `NetworkPayload` 为 `Dictionary<string,object>`；`deviceNetId` 分 Private/Wired/Wireless/Apc/AtmosDevices；连接方式由 `WirelessNetworkConnection(range)` / `WiredNetworkConnection` / `ApcNetworkConnection` 等组件决定；有 `receiveFrequency`/`transmitFrequency`、`prefix`、`receiveAll`、`autoConnect`、`sendBroadcastAttemptEvent` 等字段（`page-63.txt:4-130`）。[自述]
- 节点网络（管道/电线）：`Node`/`NodeContainer`/`INodeGroup` 三层；`NodeContainer` 挂在实体上，`Node` 定义连接行为与 `NodeGroupID`，`INodeGroup` 由 `NodeGroupFactory` 按 ID 创建（`page-65.txt:9-173`）。[自述]
- 构造图：把复杂建造表示为状态图（节点/边/步骤）；节点可指定切换后的实体原型并迁移容器；步骤分 Tool/Material/Component/Tag/MultipleTags；条件实现 `IEdgeCondition`，动作实现 `IGraphAction`（`page-61.txt:25-118`）。[自述]
- 实体表：`EntityTableSystem.GetSpawns` 接受 `EntityTableSelector` 和可选 `System.Random` 以支持确定性；选择器有 EntSelector/None/All/Group/Nested 及 Constant/Range NumberSelector，均含 Rolls/Weight/Prob（`page-64.txt:5-215`）。[自述]

## 6. 关键数据模型与数据结构

页面事实：
- 实体-组件引用采用 `Entity<T>`（含 Owner 与 Comp 的可空包装），系统 API 首参约定为 `Entity<T?>`，先 `Resolve(ent, ref ent.Comp)`（`page-71.txt:424-474`、`page-01.txt:179-206`）。[自述]
- 组件数据定义：`[DataDefinition]` 类型（必须 partial，供源生成器生成复制代码）、`[DataField]` 字段、`[IncludeDataField]`（整节点读写、写出时最后序列化且不覆盖已有键）、`[AlwaysPushInheritance]`（List/HashSet/Dictionary 合并继承）、`[NeverPushInheritance]`（不继承）；字段键默认 camelCase，可显式命名（`page-03.txt:64-209`）。[自述]
- 自定义类型序列化：`customTypeSerializer: typeof(ConstantSerializer<DrawDepthTag>)`、`FlagSerializer<CollisionLayer>`，类型序列化器实现若干细粒度接口而不必实现 `ITypeSerializer`（`page-03.txt:152-202, 214-223`）。[自述]
- `EntityCoordinates` 由 `EntityUid + X + Y` 组成，表示相对父实体位置，可为无效（父实体删除/无父时指向自身 0 偏移，`GetGridId()` 返回 `GridId.Invalid`）；其方法要显式传 `IEntityManager`/`IMapManager` 以避免高频 IoC 解析（`page-08.txt:4-40`）。[自述]
- 物理数据：`PhysicsComponent` 存 Mass/InvMass/Inertia/InvI/LocalCenter/FixedRotation/LinearDamping/AngularDamping/Restitution/Friction；`FixturesComponent` 存 fixture（layer/mask 决定碰撞矩阵，硬 fixture 才真碰撞，非硬只发事件）；`JointsComponent` 存关节（`page-09.txt:13, 41-91`）。[自述]
- 外观数据：`AppearanceComponent` 以 `Dictionary<object,object>` 存键值，键只支持 enum 或 string；服务端 `SetData`，客户端 `TryGetData`（`page-47.txt:42-54`）。[自述]
- 工具变量系统：Toolshed 值为强类型 C# 值（`int`、`EntityUid`、`IEnumerable<T>` 等），命令签名按管道输入类型动态解析；`IEnumerable<T>` 赋值时装箱为 `List<T>`（`page-20.txt:4-133`）。[自述]
- 序列化 API 族：Read/Write/Validate/Copy（CopyTo/CreateCopy）/Composition，均有泛型与装箱变体；`skipHook` 计划废弃；`notNullableOverride` 用于可空覆盖（`page-03.txt:6-62`）。[自述]

精炼片段（`page-49.txt:485-507`，可暂停计时字段）：

```csharp
[RegisterComponent, NetworkedComponent]
[AutoGenerateComponentState, AutoGenerateComponentPause]
public sealed partial class UpdateLoopExampleComponent : Component
{
    [DataField(customTypeSerializer: typeof(TimeOffsetSerializer))]
    [AutoNetworkedField, AutoPausedField]
    public TimeSpan NextUpdate = TimeSpan.Zero;
    [DataField]
    public TimeSpan UpdateInterval = TimeSpan.FromSeconds(1);
}
```

## 7. 架构范式与解耦机制

页面事实：
- 文档明言「ECS+Events 优于 Unity 式 E/C」「组件去逻辑、可全部变为 struct」「系统可并行执行并由依赖解析」是目标设计（`page-01.txt:119-127, 392-427`）。[自述]
- 解耦手段清单：IoC `[Dependency]` 字段注入（`page-02.txt:114-157`）；EntitySystem 间 `[Dependency]`，且只有系统内可依赖其他系统（`page-01.txt:252-256`）；EventBus 定向/广播事件与 Sorted events（指定 before/after 类型，但走慢路径，`page-01.txt:305-309`）；事件模式 Attempt/Handled/Ensuring（`page-01.txt:334-371`）；组件数据访问限制 `[Access(typeof(SomeSystem))]`（`page-49.txt:726-728`）；源生成（`AutoGenerateComponentState`、XAML `[GenerateTypedNameReferences]`，`page-43.txt:38-57`、`page-29.txt:422-462`）。[自述]
- 原型配置：YAML 原型支持多继承、`abstract` 隐藏不可生成、`categories: [HideSpawnMenu]` 仅隐藏生成菜单、`IInheritingPrototype` 让自定义原型可继承（`page-53.txt:117-263`）；Partial Prototypes 允许 fork 在不改上游文件的情况下以 `!Remove`/`!Clear`/`!Index`/`!CombineIndex` 等标签修改 YAML（`page-10.txt:5-296`）。[自述]
- 插件/模块：Robust Modules（如 `Robust.Client.WebView`）在 `manifest.yml` 声明，启动器按引擎版本匹配安装（`page-31.txt:8-24`、`page-11.txt:5-16`）。[自述]
- 事件 vs C# event、事件 vs async 的边界见 `page-71.txt:555-565`；Method Event 被禁止（`page-71.txt:499-519`）。[自述]

## 8. 性能优化、并发与 GPU

页面事实：
- 物理：求解器与 manifold 生成内部多线程；island 划分使堆叠体同时睡眠更稳定；`CollideOnAnchorComponent`、`CollisionWakeComponent`（睡着且在 grid 上且无 joint 时关闭碰撞）是性能组件（`page-09.txt:10-13, 93-98, 140-143`）。[自述]
- 光照：光缓冲分辨率可随画质设置降低；GPU 做深度计算"非常高效"但 2D 精度差；建议「同一 draw call 渲染多光源」以利用 GPU（尚未实现）；限定色缓冲 + VSM 的选择（`page-27.txt:55-96`）。[自述]
- 网络：PVS 多线程，文档称 20 tick 下可支撑 >250 玩家（`page-43.txt:365`）；字段增量可减少 80–90% 流量（`page-71.txt:693`）；建议电池/饥饿等只发速率+时间戳让客户端推算（`page-49.txt:702-706`）。[自述]
- 序列化/原型：Partial prototypes 与 YAML linter 有助于校验；`dotnet test` 集成测试通过 PoolManager 复用 server/client 以加速（`page-54.txt:222-258`）；开启 `COMPlus_gcServer=1` 可使集成测试时间减半（`page-74.txt:98-105`）。[自述]
- Toolshed「extreme」示例说明其可对全服实体批量操作（`page-24.txt:114-136`），但属调试工具非生产性能路径。[自述]

## 9. 存档、序列化、数据驱动与 Mod

页面事实：
- 数据驱动基线：`DataDefinition`/`DataField` + `SerializationManager` 的 Read/Write/Validate/Copy/Composition API；DataDefinition 必须有参构造（`page-03.txt:64-76`）；YAML 由 YAML 解析器先把标量读为字符串，再由 C# 代码按目标类型解析，所以 `true/false` 等是否生效取决于调用方类型（`page-76.txt:160-168`）。[自述]
- 校验工具：YAML Linter 序列化并校验所有 .yml 原型，作为 `dotnet run --project Content.YAMLLinter` 运行（`page-74.txt:72-78`）；`IPrototypeManager.ValidateDirectory` 的 `partialNoOriginalError` 可检测过期 partial（`page-10.txt:290-296`）。[自述]
- 可继承原型接口 `IInheritingPrototype` 要求 `[IdDataField]` ID、`[ParentDataField]` Parents、`[AbstractDataField]` Abstract（`page-53.txt:193-263`）。[自述]
- 存档/回放：`TimeOffsetSerializer` 用于运行时修改的 `TimeSpan` 绝对时间字段，防止不同读档时刻造成结果不同，且原型中总序列化为 0（`page-71.txt:744-763`）；无专门存档格式章节。[自述]
- 连接与资源下发：连接序列图中包含 `UploadedContentManager` 发送上传资源（`NetworkResourceUploadMessage`）与上传原型（`GamePrototypeLoadMessage`），随后才开始发游戏状态（`page-05.txt:55-68`）；ACZ（Automatic Client Zip）让服务器直接以 Delta Updates 提供客户端资产，有 Magic/Hybrid/Full Hybrid 三种模式（`page-32.txt:4-44`）。[自述]
- Mod/沙盒：沙盒通过加载前对内容程序集做 IL 可验证性检查 + 成员白名单；禁用 `Activator.CreateInstance`（改用 `IDynamicTypeFactory.CreateInstance` / `ISandboxHelper.CreateInstance`），`stackalloc` 不可验证不可用（`page-35.txt:8-56`）。[自述]
- 本地化：Fluent `.ftl` 文件放 `Resources/Locale/<lang>`，代码与原型不写英文原文；`Loc.GetString("id", ("var", val))`；Fluent 函数 `GENDER/SUBJECT/OBJECT/CONJUGATE-*/THE/INDEFINITE/CAPITALIZE` 等；实体原型默认用 `ent-<Id>` 消息与 `.desc` 属性（`page-45.txt:12-264`）。[自述]
- 翻译流程：上游目前不接受正式翻译 PR，翻译经 Weblate 提交（`page-79.txt:5-20`）。[自述]
- 版本与兼容：SemVer-ish；主版本无兼容保证；次版本不保证 ABI 与网络兼容（客户端/服务端必须同次版本）；补丁版一般网络与 ABI 兼容（`page-38.txt:7-33`）。[自述]

## 10. 表现层与交互/网络

页面事实：
- 表现解耦：服务器只发 Appearance 数据（bool/enum），客户端 `VisualizerSystem<T>` 在 `OnAppearanceChange` 中修改 `SpriteComponent`；通用 `GenericVisualizer` 可直接用 YAML 把 Appearance 键映射到精灵层数据（`sprite/state/texture/shader/scale/rotation/offset/visible/color`）；`netsync` 应保持 false（`page-47.txt:16-207`）。[自述]
- 精灵/图标：`SpriteComponent` 多层绘制、`map: ["enum.XxxVisualLayers.Base"]` 映射枚举层键；RSI = BYOND DMI 的等价物（`page-26.txt:14-102`、`page-47.txt:160-207`）。[自述]
- 渲染细节：着色器 prototype `type: shader`、`kind: canvas|source`；SWSL 基于 Godot Shading Language，仅 fragment 阶段；Overlay 扩展 `Overlay` 类，`RequestScreenTexture`、`Space`、`Draw()`；`/rldshader` 可热重载（`page-28.txt:12-239`）。[自述]
- UI：Control 树 + XAML（`RobustXamlLoader.Load(this)`、`[GenerateTypedNameReferences]`、`{Loc 'key'}` 本地化扩展）；布局用 Box/Grid/Scroll/LayoutContainer；UI Controller 生命周期长于 EntitySystem，用 `[UISystemDependency]` 绑系统、`IOnSystemChanged`/`IOnStateEntered`；样式采用 Sheetlet + ColorPalette（OKLAB）体系，有 `[CommonSheetlet]` 属性要求（`page-29.txt:11-598`、`page-50.txt:20-370`）。[自述]
- 连接序列与网络消息：见 `page-05.txt` 全图；网络事件 `RaiseNetworkEvent`/`SubscribeNetworkEvent` 与本地事件分离，网络事件不绑定实体；`NetMessage` 是更底层等价物（`page-43.txt:172-194`）。[自述]
- 预测与 PVS：详见第 5 章速查与笔记《SS14 网络契约》——Shared 化、Dirty、字段增量、预测 API、`IsFirstTimePredicted`/`ApplyingState`、PVS 范围与 override、`SendOnlyToOwner`/`SessionSpecific`、共享随机（`page-49.txt:16-821`）。[自述]
- 调试工具：`~` 控制台、F3 调试覆盖、F5 实体生成、F6 tile 生成、VV/VVRead/VVWrite/VVInvoke、devwindow、YAML Linter、dotnet test、csi/scsi 脚本、`sudo`、`exec`、guidump/showbb/physics shapes/debugai/net_graph 等（`page-74.txt:6-198`）。[自述]
- Toolshed 管线 shell：命令可省略 `|` 串联，`entities with Item count`；子命令 `comp:get/add/rm/ensure`；`explain` 解释命令流；支持变量 `=>`、`var`/`val`、`emplace`/`do`、blocks、类型参数与 `[TakesPipedTypeAsGeneric]`；开发命令需继承 `ToolshedCommand` 并标 `[CommandImplementation]`（`page-12.txt:16-264`、`page-25.txt:7-347`）。[自述]

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 组件仅存数据 + System 持逻辑 + 事件总线 | 避免继承树爆炸与组件互耦合（文档给出 Borg/CoffeeMaker 反例） | 组件为纯字段结构（可 struct/AoS 内嵌）；系统按组件查询批处理；修改入口集中在 System 方法 | `page-01.txt:21-113, 105-127` | 中：需要搭建系统注册与事件分发 |
| 数据定义 + YAML 原型与继承 | 内容与代码解耦；多继承、abstract、HideSpawnMenu 便于策划配表 | `[DataDefinition]/[DataField]` 等价物；父原型先合并、子覆盖；列表默认替换（如需合并显式标注） | `page-03.txt:64-209`、`page-53.txt:6-129` | 中：写一个通用序列化/合并器 |
| 脏标记 + 增量状态同步（若有多端/存档） | 避免每 tick 全量同步；预测/回放的基础 | `Dirty(uid, comp)`、字段级 `DirtyField`、`AutoGenerateComponentState` 思路；"只在值变化时 dirty"守卫 | `page-43.txt:19-73`、`page-49.txt:30-38`、`page-71.txt:653-695` | 中高：与引擎网络/存档耦合 |
| 用事件订阅做交互扩展点（Attempt/Handled） | 不修改原系统即可拦截（锚定、用物、伤害等） | 可取消事件带 `Cancelled`；一次性事件带 `Handled`；定向优先于广播 | `page-01.txt:311-385` | 低 |
| 集成测试（模拟短场景）守护系统耦合 | 文档以「hug 更新 LastInteractTime」「Cargo 无限钱循环」为例 | 提供 TestPair(server/client)、可复用池、SpawnTarget/Interact/Assert；脏测试标记 Dirty | `page-54.txt:7-250` | 中 |

### Should

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 时间戳式 Update 循环（不累加 frameTime） | 可预测/可暂停/不漂移；避免每 tick 写字段 | `NextUpdate` TimeSpan + `CurTime` 比较；`+= Interval`；暂停字段顺延；存盘相对时间 | `page-49.txt:434-553`、`page-71.txt:697-763` | 低 |
| 表现与模拟解耦：Appearance 数据 + Visualizer | 少传数据、与服务端逻辑解耦、可回放/截图 | 服务端只写小键值；客户端 `VisualizerSystem<T>` 或 GenericVisualizer 映射到精灵层 | `page-47.txt:16-158` | 低中 |
| 组合式寻路图（chunk 节点 + 多边形 + portal） | 动态修改地形时增量更新；文档实测节流 0.45s | 4×4 子块合并为多边形；仅重建脏 chunk；A* 为主、BFS 扩展 | `page-66.txt:121-143` | 高 |
| HTN（层次任务网络）NPC 规划 | 可复用任务、可回滚、可时间切片；适合单位 AI 与城镇 NPC | compound/primitive 两类；黑板字典；分支索引路径比较；operator 规划/执行分离 | `page-66.txt:4-112` | 中高 |
| context steering 避障 | 轻量、可同时服务寻路/避障/队列避让/战斗走位 | 12 方向 Interest-Danger 权重数组 | `page-66.txt:114-119` | 低 |
| 构造图（Graph/Node/Edge/Step） | 把复杂建造变成数据；支持工具/材料/组件/标签条件 | 节点可换原型并迁移容器；条件/动作接口化 | `page-61.txt:25-118` | 中 |
| 实体表（嵌套 Group/All/Weight/Prob/rolls） | 容器填充、刷怪、掉落可配置且支持确定性随机种子 | `GetSpawns(selector, random)`；All/Group/Nested/None + NumberSelector | `page-64.txt:5-215` | 低 |
| 格网 chunk 化 + 连通分量分裂 | 世界可破坏/可变时的网格更新 | chunk 哈希表（按左下角键）+ 更新 chunk 时 floodfill 合并 fixture 与节点 | `page-07.txt:5-27` | 中 |
| Fluent 本地化 | 文本与代码分离、支持性别/复数/语序 | `.ftl` 文件 + 变量 + selector + 语法函数；实体用 `ent-<Id>`/`.desc` | `page-45.txt:12-264` | 低中 |
| 调试控制台 DSL（Toolshed 式管线） | 调试/策划/QA 批量查询与修改实体 | 强类型管道命令、`help/explain`、变量、块、类型参数 | `page-12.txt`–`page-25.txt` | 高 |
| YAML Linter + 原型校验 | 内容错误尽早暴露 | 强制序列化+校验所有原型；可开关「partial 无原版即报错」 | `page-74.txt:72-78`、`page-10.txt:290-296` | 低中 |

### Nice

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| 视觉/光照管线（1D 阴影图 + VSM + wall bleed + 二次 FoV pass） | 2D 俯视遮挡与视野氛围；文档坦承 3D 深度投影在 2D 的局限 | 极坐标阴影图、软阴影采样、FOV 双 pass、低矮墙特殊 pass | `page-27.txt:14-131` | 高（且文档自己认为效果一般） |
| Partial Prototypes（fork 友好补丁 YAML） | Mod 生态按目录顺序叠加修改，不产生合并冲突 | `!Remove/!Clear/!Index/!CombineIndex/!PartialOnly`；按索引排序应用 | `page-10.txt:5-348` | 中 |
| 字段增量（field deltas） | 3+ 字段且独立变化时省 80–90% 流量 | `[AutoGenerateComponentState(fieldDeltas:true)]` + `DirtyField` | `page-71.txt:653-695` | 中（仅网络场景） |
| 预测（prediction）体系 | 高延迟下输入即时响应 | Shared 化 + 预测 API + 回滚/重放 +`ApplyingState` 守卫 + 共享随机 | `page-49.txt:16-821` | 极高（WorldBox-like 可暂缓） |
| Partial 原型 + 变体 (`!type:CreateVariants`) | 批量修改同类原型（如所有毛绒玩具） | `page-10.txt:268-278` | 低 |
| 声音字体自定义（MIDI soundfont 多阶段加载） | 自定义乐器/音频资产 | 5 阶段加载：fallback→OS→env→content→user | `page-41.txt:46-97` | 低（可选） |
| 服务器自托管客户端资产（ACZ） | 无额外基础设施分发客户端内容 | Magic/Hybrid/Full Hybrid 三模式 | `page-32.txt:4-44` | 高（仅多人） |

## 12. 避坑、失败教训与未竟之处

- **文档自认的过时/半成品**：`page-01.txt:100-113` 「TODO: finish this / Edit all this text into something proper」；`page-12.txt:5-6` Toolshed「Work in Progress」；`page-29.txt:5-6` 与 `page-52.txt:5-6` UI 页面「Out of Date」；`page-46.txt:5-6` SS14 By Example 简介「Out of Date」；`page-44.txt:6-8`「unofficial and incomplete guide」；`page-82.txt` Roundflow 为「Placeholder」；`page-03.txt:211-213` DataRecords 是「TODO」；`page-25.txt:438-441` Error Reporting/Command Blocks 是「TODO」。[自述]
- **旧方案残留**：`page-29.txt` 与 `page-52.txt` 仍教 `StyleNano.cs`（1318 行）硬写 style rule；`page-50.txt:87-94` 明说 StyleNano 是「1600 行绝望之坑」并被 Sheetlet 体系取代。`page-48.txt` 整篇是旧 `AppearanceVisualizer` → 新 `VisualizerSystem` 的迁移教程。[自述]
- **ECS 页自相矛盾处**：`page-01.txt:15` 引用 Stacks/Actors 为「solid real example」，而 `page-01.txt:104` 又写 StackSystem 内部改字段时要 dirty、设 appearance、raise `StackCountChanged`——即「组件无逻辑、System 统一处理」；但 `page-01.txt:367-369` 说 split 的 method event「不再用（2021 anti-method event revolt）」。[自述]
- **网络/预测陷阱清单**（`page-49.txt:699-821`）：每 tick dirty 大组件；忘 dirty → 客户端预测回滚不一致；忘 `ApplyingState` 守卫导致容器事件重放；引用类型字段未实现 `IRobustCloneable` 导致深层状态共享；给纯服务端组件加 `[NetworkedComponent]` 静默破坏其他组件联网；对服务端非预测代码使用预测 API 导致客户端看不到弹窗/听不到音效；`IsFirstTimePredicted` 被滥用掩盖缺陷；`WeakEntityReference` 未落地导致大量序列化报错；UdderSystem 在 PVS 边界触发 debug assert。[自述]
- **物理/预测调试速查**（`page-09.txt:124-135`）：移动变慢=TileFrictionController 顺序错；穿墙/橡皮筋/只能挪一点/输入延迟均为客户端-服务端碰撞或预测不一致的 mispredict。[自述]
- **沙盒限制**：泛型 `new T()` 编译为 `Activator.CreateInstance` 会违反沙盒，须用 `IDynamicTypeFactory`；`stackalloc` 永远不可验证（`page-35.txt:16-56`）。[自述]
- **版本/ABI 风险**：Robust 次版本不保证 ABI 与网络兼容，只有补丁版本兼容（`page-38.txt:25-33`）。[自述]
- **不要照抄的部分**：① 旧 AppearanceVisualizer 写法（已被 System 化取代，`page-48.txt`）；② StyleNano 单文件样式（`page-50.txt:87-94`）；③ Method Event 直用（`page-71.txt:499-519`）；④ 在组件放逻辑、用接口替代事件（`page-01.txt:405-407`）；⑤ 在可预测代码里累加 frameTime / 每 tick dirty（`page-49.txt:434-553, 702-706`）；⑥ 在 Shared 直接 `IRobustRandom`（`page-49.txt:590-604`）；⑦ 用 3D 深度投影做 2D 软阴影/FOV（`page-27.txt:96-131`，作者自述「probably not a great idea in hindsight」）。[自述]/[归纳]

## 13. 关键"源码"导读路径（文档锚点 → 对应源码符号）

1. `page-01.txt:140-207` — `FooSystem : EntitySystem` 完整骨架：`SubscribeLocalEvent<FooComponent, ComponentInit>`、`InteractUsingEvent`、`MoveEvent`、`Resolve`、`RaiseLocalEvent`、`[RegisterComponent]` 组件与 `EntityEventArgs` 事件。
2. `page-01.txt:293-385` — 事件模式速查：directed vs broadcast；`CancellableEntityEventArgs`、`HandledEntityEventArgs`、Ensuring 模式。
3. `page-02.txt:57-157` — `IoCManager.Register<TInterface,TImpl>`、`Resolve<T>`、`[Dependency]`、`IPostInjectInit`、`InjectDependencies`。
4. `page-03.txt:39-237` — `ISerializationManager` 读写/校验/复制/Composition API 与 `DataDefinition`/`DataField`/`ImplicitDataDefinitionForInheritors`/`MeansDataDefinition`。
5. `page-04.txt:6-44` — `NetEntity` 与 `EntityUid` 的迁移清单：`GetNetEntity/TryGetEntity/EnsureEntity<T>`。
6. `page-05.txt:8-69` — 连接握手 mermaid 时序：`MsgLoginStart`…`MsgPlayerList`、`NetManager.Connected`。
7. `page-07.txt:8-27` — 格网 chunk fixture 生成与 floodfill 分裂算法（`showchunkbb`、`showgridnodes`）。
8. `page-09.txt:13-143` — `PhysicsComponent`/`FixturesComponent`/`JointsComponent` 字段与物理管线、`PreventCollideEvent`、`MoveEvent` 不发递归事件。
9. `page-10.txt:244-296, 307-313` — Partial Prototypes 标签表与 `IPrototypeManager.PartialFile/PartialDirectory/ValidateDirectory`。
10. `page-12.txt:16-264` — Toolshed 管线语法、`help`/`explain`、`cmd:list search`、`types:consumers`。
11. `page-25.txt:7-347` — 自定义 Toolshed 命令：`[ToolshedCommand]`、`[CommandImplementation]`、`[PipedArgument]`、`[CommandInverted]`、`TakesPipedTypeAsGenericAttribute`、`TypeParameterParsers`。
12. `page-43.txt:59-190` — 自动/手动组件状态：`[AutoGenerateComponentState]`、`[AutoNetworkedField]`、`ComponentGetState/ComponentHandleState`。
13. `page-49.txt:23-38, 55-262, 434-553` — 预测 Checklist、完整改造示例、时间戳 Update 循环。
14. `page-49.txt:555-697` — PVS 与 `AddSessionOverride/AddGlobalOverride/AddViewSubscriber`、`SendOnlyToOwner`、`SessionSpecific`、共享随机、BUI 预测。
15. `page-61.txt:25-118` — 构造图 Graph/Node/Edge/Step 与 `IGraphAction`/`IEdgeCondition`。
16. `page-63.txt:4-130` — `DeviceNetworkComponent` 字段表与 `DeviceNetworkPacketEvent`/`NetworkPayload`。
17. `page-66.txt:4-143` — HTN 任务/operator/precondition YAML 与 context steering、`PathfindingSystem`。
18. `page-71.txt:424-565, 653-763` — 系统 API 签名、`Resolve`、事件命名、字段增量、`AutoPausedField`、`TimeOffsetSerializer`。
19. `page-45.txt:32-264` — Fluent 消息、变量、selector、语法函数、`ent-<Id>`/`.desc`。
20. `page-47.txt:56-158` — Server `SetData` + Client `VisualizerSystem<T>.OnAppearanceChange` + `GenericVisualizer` YAML。

## 14. 局限与未验证项

- **抓取局限**：未抓取 admin-meetings / maintainer-meetings / departments / wizden-staff 等非架构页面；`sitemap.xml` 404；页面内大量 GitHub PR/issue 外链未逐一抓取验证（如 `page-49.txt` 引用的 RandomPredicted PR、WeakEntityReference issue、UdderSystem PR、`page-50.txt` 引用的 JukeboxSystem 示例）。
- **在线版 vs docs 仓库 vs 源码**：在线站由 docs 仓库 master 构建（HTML 内含 `space-wizards/docs/blob/master/src/en/...`），本报告未比对 docs 仓库 HEAD 与在线页是否逐字一致（属 15-ss14-docs 交叉项）；亦未打开源码仓库核对符号是否存在或已改名，因此文中 API/类名/字段名均取自文档所述，可能落后于最新源码（文档自身多处标 Out of Date/TODO 即为证据）。
- **未验证数字**：PVS「>250 玩家 @20 tick」、字段增量「80–90% 流量节省」、GC server 使测试「时间减半」、StyleNano「1318/1600 行」等均为文档自述，未经独立复测。[自述]
- **推断项**：第 2 章关于 tick 率与系统执行顺序的推论、第 3 章「对 WorldBox-like 可用性」、第 11 章适配代价评级均为 [推断]/[归纳]，无页面直接陈述。
- **文档结构问题**：部分页面重复内容严重（`page-01.txt` 中段落/列表多次重复，`page-08.txt` 每个 gotcha 重复两遍，`page-06.txt`、`page-50.txt` 亦有重复段落），系烟网站抓取渲染或原文档复制所致；纯文本抽取已去重连续重复行，但跨段落重复仍保留，阅读时需注意。
- **与源码调研的互补关系**：本站在线文档补充了源码不易读出的「设计意图、约定理由、失败实验与反模式」（如 ECS FAQ、光学 3D-in-2D 的失败史、预测陷阱清单）；源码仓库则提供精确签名、执行顺序与当前真实实现。两者应交叉阅读，冲突时以源码为准。
