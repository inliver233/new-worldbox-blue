# 14-space-station-14 深度调研报告：Space Station 14（RobustToolbox 上的 ECS 多人空间站模拟）

## 0. 元信息与仓库速览

- 项目：Space Station 14（SS14）| 仓库：https://github.com/space-wizards/space-station-14 | 本地路径：`E:\新worldbox项目调查\参考项目\repos\14-space-station-14`
- 本地 commit：`e283f8c306a0e4a610d14007e46834db434040ff`（2026-12-17T08:07:00Z，提交信息 `Snap separated viewport to chat (#44349)`），即抓取当天仍在持续合入主干；引擎源码以子模块形式放在 `RobustToolbox/`（`.gitmodules` 指向 space-wizards/RobustToolbox，branch=master），本轮已额外克隆可只读。
- 规模（以 `find` 与 `wc -l` 实测，排除 `.git`）：文件总数约 4.3 万；按扩展名排序为 `.png` 25,208、`.cs` 10,642、`.json` 3,257、`.yml` 2,819、`.ogg` 1,343、`.ftl` 1,281、`.xaml` 402、`.xml` 210、`.svg` 169、`.swsl` 48（着色器）、`.csproj` 48。代码行数估算：`Content.Shared` 281,431 行、`Content.Client` 145,310 行、`Content.Server` 195,161 行、`RobustToolbox` 373,870 行；原型 YAML `Resources/Prototypes` 约 351,702 行，本地化 `.ftl` 约 36,097 行。美术资源（2.5 万个 PNG）占比最高，但本文只把注意力放在代码、原型数据与引擎机制上。
- 内容规模实测：`Content.Server` 下 316 个 `EntitySystem` 派生类、`Content.Shared` 下 776 个、`Content.Client` 下 79 个；`[RegisterComponent]` 在 Server 侧 251 个文件、Shared 侧 160 个文件；使用 `[AutoGenerateComponentState]` 的源码文件 778 个；`[SubscribeLocalEvent]` 方法级特性 439 个文件共 1,464 处，而传统 `SubscribeLocalEvent<...>(...)` 调用约 4,179 处；`Resources/Prototypes` 中 `- type: entity` 原型条目 11,537 个，分布在 1,191 个 YAML 文件中（另有 2,218 个 `.yml` 原型文件覆盖反应、试剂、配方等非实体原型）。
- 许可证：内容仓库代码为 MIT（`LICENSE.TXT:1`，Copyright (c) 2017-2026 Space Wizards Federation）；美术资源多为 CC-BY-SA 3.0，且 README 明确提示部分资源为 CC-BY-NC-SA 等非商用许可（`README.md` 末尾 License 段）。引擎 RobustToolbox 自带 MIT/GPLv3 等多份许可文件（`RobustToolbox/LICENSE-MIT.TXT`、`RobustToolbox/LICENSE-GPLv3.TXT`）。
- 构建与语言：`global.json` 锁定 .NET SDK `10.0.100`；`MSBuild/Content.props` 设置 `LangVersion=14`、`Nullable=enable`，Release 配置 `TreatWarningsAsErrors=true`（仅豁免 CS0618 等过时 API 警告）；包版本集中在 `Directory.Packages.props` 并继承 `RobustToolbox/Directory.Packages.props`。
- 维护状态与社区规范：`.github/workflows` 下 20 余条 CI，包含 `build-test-debug.yml`、`yaml-linter.yml`、`validate-rsis.yml`、`validate-mapfiles.yml`、`rsi-diff.yml` 等；`CONTRIBUTING.md:1` 直接要求遵循文档站上的 codebase conventions 与 PR guidelines（最后大版本更新 2025-12-06）；`README.md` 还明确声明不接受低投入或整体 AI 生成贡献，也不在主仓库接收翻译（翻译需 fork）。
- 一句话定位：它是 SS13 的现代重制版——一个 2D 网格空间站世界里的多人“系统模拟沙盒”，玩家与 NPC 在由大气、电力、化学反应、人体器官、伤害、机械、建造等数百个相互触发的子系统组成的世界里互动；游戏逻辑全部写在自研引擎 RobustToolbox 的内容包（content pack）中，引擎本身不包含任何玩法代码。

对自研 WorldBox-like 而言，SS14 的价值不在“上帝视角世界生成”（它几乎没有程序化世界生成），而在于它用十余年工程积累解决的同一个问题：**当模拟规则多到数百个系统时，如何让它们彼此不耦合、可预测、可并行、可被社区规模化贡献**。

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标

SS14 要同时满足三组相互拉扯的约束：

1. **深度涌现**：一个场景往往同时牵动大气（气体混合、压力、温度、火焰）、电力网络、管道节点、化学溶液、身体器官与代谢、伤害与状态、机械与门禁等；例如“门被炸开”会依次影响气密性、房间大气、压力差伤害、电网连通、寻路图与 NPC 行为。
2. **多人权威服务器 + 客户端预测**：服务器以 30 TPS 运行权威模拟（`RobustToolbox/Robust.Shared/CVars.cs:368`），客户端要在网络往返延迟下通过“预测 + 回滚重放”保持操作手感，同时用 PVS（Potentially Visible Set）限制每个客户端可见实体集合以控制带宽。
3. **大规模社区协作**：数千名贡献者提交 YAML 原型、C# 系统与美术资源，必须用编译期分析器、源码生成器和自动化测试把“约定”变成机器可检查的门禁。

支撑这三点的核心选择是：**引擎与内容彻底分家**（`README.md` 中“content pack”一节）、**实体组件系统（ECS）**、**定向事件总线（Directed Events）+ 广播事件总线**、**YAML 原型驱动 + C# 组件注册**、**Shared/Server/Client 三份程序集**以及**全套代码生成与静态分析**。

### 1.2 顶层模块图

```text
                    ┌───────────────────────────── RobustToolbox（引擎，子模块）─────────────────────────────┐
                    │ Robust.Shared（ECS/原型/序列化/物理/地图/网络协议/本地化/JobQueue/数学）                 │
                    │ Robust.Server（ServerEntityManager、PvsSystem、ServerGameStateManager、PhysicsSystem…） │
                    │ Robust.Client（ClientGameStateManager、预测、渲染/输入/UI、ClientGameTiming…）          │
                    │ Robust.LoaderApi / Robust.UnitTesting / Robust.Analyzers / 各种 Source Generator         │
                    └──────────────────────────────────────────────────────────────────────────────────────────┘
                                               ▲ 被所有 Content 程序集引用（MSBuild Imports）
        ┌──────────────────────────────┼──────────────────────────────────────────────┐
        │                              │                                              │
┌───────▼────────┐          ┌──────────▼──────────┐                        ┌──────────▼─────────┐
│ Content.Shared │◀─────────│   Content.Client    │                        │   Content.Server   │
│ 组件/共享系统/ │          │ 客户端界面、渲染、  │                        │ 权威玩法系统、数据库│
│ 原型类型/事件  │          │ 输入、预测性预测界面 │                        │ 管理、GameTicker     │
└───────┬────────┘          └─────────────────────┘                        └──────────┬─────────┘
        │                                                                              │
┌───────▼──────────────┐                                          ┌───────────────────▼──────────┐
│ Content.Shared.Database │                                       │ Content.Server.Database       │
└───────────────────────┘                                         │（EF Core / SQLite / Postgres）│
                                                                   └───────────────────────────────┘

工具与测试：Content.Tests（单元测试）、Content.IntegrationTests（真实起服起客的集成测试/PoolManager）、
Content.Benchmarks（BenchmarkDotNet）、Content.YAMLLinter（原型校验）、Content.MapRenderer、Content.Packaging、
Content.Replay、Content.Tools、Content.Docfx。
运行时数据：Resources/Prototypes（YAML 原型）、Resources/Locale（Fluent .ftl）、Resources/Maps（YAML 地图）、
Resources/Textures（.rsi 元数据）、Resources/Audio、Resources/ConfigPresets。
```

### 1.3 目录职责表（带锚点）

| 目录/程序集 | 职责 | 关键证据 |
|---|---|---|
| `RobustToolbox/Robust.Shared` | 引擎共享层：ECS、原型、序列化、物理、地图网格、网络协议、本地化、IoC、JobQueue | `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:25`、`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:33` |
| `RobustToolbox/Robust.Server` | 服务器实现：权威实体管理、PVS 与游戏状态序列化、服务器物理、玩家会话、主循环宿主 | `RobustToolbox/Robust.Server/BaseServer.cs:726`、`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:29` |
| `RobustToolbox/Robust.Client` | 客户端实现：状态应用、预测重放、输入、渲染与 UI | `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:36`、`RobustToolbox/Robust.Client/Timing/ClientGameTiming.cs:13` |
| `Content.Shared` | 双端共享的组件、事件、`Shared*System`（预测友好的逻辑）、原型类（如 `DamageSpecifier`、`Solution`） | `Content.Shared/Damage/Systems/DamageableSystem.cs:14`、`Content.Shared/Chemistry/Components/Solution.cs:17` |
| `Content.Server` | 只在服务器执行的权威系统：大气、电力求解、HTN AI、GameTicker、数据库与管理员工具 | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:29`、`Content.Server/NPC/HTN/HTNSystem.cs:19` |
| `Content.Client` | 界面（XAML + 代码）、输入映射、渲染 Overlay、本地 UI 状态机 | `Content.Client/Entry/EntryPoint.cs`（客户端入口） |
| `Resources/Prototypes` | 1.1 万余个 YAML 实体原型以及气体反应、试剂、配方、建造图、NPC HTN、游戏规则等数据原型 | `Resources/Prototypes/Entities/Objects/Tools/crowbars.yml:1`、`Resources/Prototypes/Atmospherics/reactions.yml:1` |
| `Resources/Locale` | Fluent `.ftl` 文本，1,250 个文件、约 3.6 万行 | `RobustToolbox/Robust.Shared/Localization/LocalizationManager.cs:39` |
| `Content.YAMLLinter` | 启动服务端/客户端实例，对全部原型执行字段与静态字段引用校验 | `Content.YAMLLinter/Program.cs:81`、`Content.YAMLLinter/Program.cs:90` |
| `Content.IntegrationTests` | 真实起服起客的集成测试，覆盖 310 个测试文件与池化管理 | `Content.IntegrationTests/PoolManager.cs:75` |

### 1.4 模块依赖方向与分层边界

依赖方向被 csproj 严格约束：`Content.Client/Content.Client.csproj:22` 只引用 `Content.Shared`；`Content.Server/Content.Server.csproj:20` 到 `:23` 引用 `Content.Packaging`、`Content.Server.Database`、`Content.Shared.Database`、`Content.Shared`；`Content.Shared/Content.Shared.csproj:17` 只引用 `Content.Shared.Database`。也就是说：**Client 与 Server 互不引用，业务逻辑只能沉淀到 Shared；Shared 不能反向依赖任一端的网络或数据库实现**。这是“同一套系统既能在服务器跑也可在客户端预测重放”的结构前提。

引擎侧同样对称：`BaseServer` 与客户端主循环共享 `EntityManager`、`EntitySystemManager`、`EventBus` 与 `GameLoop`；区别在于 `ServerEntityManager` 负责发送 `MsgEntity`/游戏状态（`RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs:32`），客户端 `ClientGameStateManager` 负责接收和应用状态并驱动预测（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:36`）。

### 1.5 入口与启动顺序

- 服务器入口 `Content.Server/Entry/EntryPoint.cs` 继承 `GameServer`：`PreInit()`（`:81`）先调用 `ServerContentIoC.Register(Dependencies)` 注册管理器级依赖；`Init()`（`:94`）里 `Dependencies.BuildGraph()` 后注入依赖，随后 `_factory.DoAutoRegistrations()`（`:105`）用反射扫描所有 `[RegisterComponent]` 类型、`IgnoreMissingComponents("Visuals")`（`:106`）忽略客户端专用组件、`GenerateNetIds()`（`:108`）冻结网络 ID 映射；再初始化本地化、数据库、连接、投票等管理器。
- 共享入口 `Content.Shared/Entry/EntryPoint.cs` 的 `Init()` 读取 `/IgnoredPrototypes/` 下的清单并把对应目录/文件标记为抽象原型（`:33`、`:49`），用于在特定构建/测试中裁掉不需要的内容；Debug 构建下还会注入 75ms 假延迟、0.5% 丢包与重复包（`:43` 附近），让预测问题在开发期暴露。
- 客户端入口 `Content.Client/Entry/EntryPoint.cs` 继承 `GameClient`，注入界面、资源、回放、视口等管理器并注册状态机。
- 实体系统无需手工注册：`EntitySystemManager.Initialize()` 通过 `_reflectionManager.GetAllChildren<IEntitySystem>()`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:154`）发现全部系统并注册进依赖容器，再逐个调用 `Initialize()` 与源码生成的 `AutoSubscriptions()`（`:212`）。

### 1.6 一次典型运行的数据流

以“玩家在客户端按下交互键”为例（端到端链路详见附录 D）：

1. 客户端输入系统把按键编码为 `MsgInputCmds` 发送（`RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs:161` 注册消息处理）；服务器在 `TickUpdate` 中只派发 `SourceTick <= CurTick` 的消息（`:170` 附近）。
2. 服务器进入 `EntitySystemManager.TickUpdate`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326`）按拓扑序执行各系统 `Update`；交互在 Shared 的 `SharedInteractionSystem` 中处理（`Content.Shared/Interaction/SharedInteractionSystem.cs:326`、`:1040`），并可能启动预测化的 `DoAfter`（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:248`）。
3. 状态变化通过 `Dirty(uid, comp)` 写入组件与实体的 `LastModifiedTick`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`），并触发 `EntityDirtied` 事件被 `PvsSystem` 的环形脏缓冲收集（`RobustToolbox/Robust.Server/GameStates/PvsSystem.Dirty.cs:50`）。
4. 同一 tick 末尾 `BaseServer.Update` 调用 `_stateManager.SendGameStateUpdate()`（`RobustToolbox/Robust.Server/BaseServer.cs:764`）→ `PvsSystem.SendGameStates`（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）→ 对每个玩家按可见性裁切并序列化组件状态；组件通过订阅 `ComponentGetState`/`ComponentHandleState` 提供快照与增量（例如 `Content.Shared/Damage/Systems/DamageableSystem.Events.cs:189`、`:198`）。
5. 客户端 `ClientGameStateManager` 收到状态后先 `ResetPredictedEntities()` 把被预测改动过的组件回滚到服务器最后状态（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704`），再应用状态并重放输入 tick（`:637`），最终驱动渲染与 UI。

### 1.7 全模块覆盖表（每个顶层模块一行）

| 顶层模块/目录 | 职责 | 关键文件 | 本轮阅读深度 | 核心机制 | 对自研的可借鉴点 |
|---|---|---|---|---|---|
| `RobustToolbox/`（引擎子模块） | 游戏无关引擎：ECS、原型、序列化、物理、地图、网络、本地化、IoC、JobQueue、分析器与生成器 | `Robust.Shared/GameObjects/EntityEventBus.Directed.cs`、`Robust.Server/BaseServer.cs`、`Robust.Client/GameStates/ClientGameStateManager.cs` | 精读（20+ 核心文件分段全文） | ECS + 定向事件 + 状态同步 + 预测 + 物理/地图 | 直接作为架构蓝本；可复用其分发器/生命周期/时间片思想 |
| `RobustToolbox/Robust.Shared` | 共享引擎层 | `GameLoop.cs`、`GameTiming.cs`、`EntitySystemManager.cs`、`ComponentFactory.cs`、`PrototypeManager` | 精读 | 固定 tick 累加器、拓扑排序系统顺序、原型加载校验 | 主循环与系统调度可直接照搬 |
| `RobustToolbox/Robust.Server` | 服务器实现 | `BaseServer.cs`、`ServerEntityManager.cs`、`GameStates/PvsSystem*.cs`、`PhysicsSystem.cs` | 精读 | 权威模拟、PVS/游戏状态、服务器物理 | 状态裁剪与带宽预算 |
| `RobustToolbox/Robust.Client` | 客户端实现 | `ClientGameStateManager.cs`、`ClientGameTiming.cs`、`ClientDirtySystem.cs` | 分段精读（预测/状态部分） | 状态应用、预测重放、回滚、渲染 | 若做多人/回放可复用预测模型 |
| `RobustToolbox/Robust.Analyzers` | Roslyn 诊断分析器（30+ 个） | `ByRefEventAnalyzer.cs`、`EntitySystemNameAnalyzer.cs`、`AccessAnalyzer.cs` | 已读关键分析器 | 编译期强制事件按引用、命名、访问权限 | 把团队约定机器化 |
| `RobustToolbox/Robust.Shared.CompNetworkGenerator` | 组件网络状态源码生成器 | `ComponentNetworkGenerator.cs` | 已读结构 | `[AutoGenerateComponentState]` 生成 State/DeltaState | 消除网络同步样板 |
| `RobustToolbox/Robust.Shared.EntitySystemSubscriptionsGenerator` | `[SubscribeLocalEvent]` 自动订阅生成器 | `EntitySystemSubscriptionGenerator.cs` | 已读全文 | 方法特性 → `AutoSubscriptions()` | 降低订阅样板与遗漏 |
| `RobustToolbox/Robust.Serialization.Generator` | `[DataDefinition]` 序列化/复制/暂停生成器 | `ComponentPauseGenerator.cs`、`Generator.cs` | 已读结构 | 生成 Copy/Equals/暂停时间平移 | 数据驱动对象的代码生成 |
| `RobustToolbox/Robust.Xaml` / `Avalonia.Base` | 客户端 XAML UI 框架与解析 | `Robust.Xaml/` | 未读（仅知其存在） | XAML 描述界面 | WorldBox-like 的 UI 层可参考其与游戏逻辑分离 |
| `RobustToolbox/Lidgren.Network` / 网络层 | UDP 可靠/不可靠通道 | `Lidgren.Network/`、`Robust.Shared/Network/` | 未深读 | 可靠/不可靠消息、Ack | 自研网络可选用成熟库而非重写 |
| `RobustToolbox/Robust.UnitTesting` | 引擎测试宿主 | `Robust.UnitTesting/` | 未读 | 集成测试配对与池化 | 参考 `Content.IntegrationTests/PoolManager.cs` 的用法 |
| `Content.Shared` | 双端共享组件/事件/共享系统/原型数据类型 | `Damage/Systems/DamageableSystem.cs`、`Atmos/GasMixture.cs`、`Chemistry/Reaction/ChemicalReactionSystem.cs`、`Body/BodySystem.cs` | 精读多个子系统 | 预测友好逻辑、数据模型 | 模拟规则应优先写成“端无关共享逻辑” |
| `Content.Server` | 服务器权威系统 | `Atmos/EntitySystems/AtmosphereSystem*.cs`、`Power/EntitySystems/PowerNetSystem.cs`、`NPC/HTN/HTNSystem.cs`、`GameTicking/ServerGameTicker*.cs` | 精读核心子系统，其余索引级扫描 | 大气/电力/化学/身体/AI/回合 | 各子系统的时间片、图结构、事件管线可逐个移植 |
| `Content.Client` | 客户端界面、渲染、输入、本地预测表现 | `Entry/EntryPoint.cs`、各 `*Overlay.cs`/`*Window.xaml.cs` | 仅入口与少量文件 | 消费状态、本地 UI 状态机 | 表现与模拟分离 |
| `Content.Shared.Database` | 共享日志/封禁枚举与模型 | `LogType.cs`、`LogImpact.cs`、`Bans.cs` | 未读 | 日志分类枚举 | 管理审计日志分类思路 |
| `Content.Server.Database` | EF Core 数据层（SQLite/Postgres） | `Model.cs`、`ModelSqlite.cs`、`ModelPostgres.cs`、`Migrations/` | 未读 | 玩家偏好/封禁/回合统计持久化 | 业务数据与地图存档分离 |
| `Content.Tests` | NUnit 单元测试（31 个文件） | `Shared/Atmos/GasMixtureTest.cs`、`Shared/Chemistry/SolutionTests.cs`、`Shared/DamageTest.cs` | 索引级 | 纯数据/算法单测 | 纯函数与数据模型单测成本低 |
| `Content.IntegrationTests` | 真实起服起客的集成测试（310 个文件） | `PoolManager.cs`、`Pair/TestPair.cs`、`Tests/Linter/StaticFieldValidationTest.cs`、`Tests/DoAfter/`、`Tests/Atmos/` | 索引级 + 关键文件 | 池化服务器/客户端实例、真实 tick 断言 | “起真实模拟跑 N tick”式测试 |
| `Content.Benchmarks` | BenchmarkDotNet 基准套件 | `PvsBenchmark.cs`、`ComponentQueryBenchmark.cs`、`DeltaPressureBenchmark.cs`、`GasReactionBenchmark.cs` | 已读部分 | 真实地图基准、组件/网络/模拟热点测量 | 性能回归量化 |
| `Content.YAMLLinter` | YAML 原型字段与引用校验器 | `Program.cs` | 精读 | 起真实实例 `ValidateDirectory`/`ValidateStaticFields` | 数据驱动项目的必要门禁 |
| `Content.MapRenderer` | 离屏地图渲染为 PNG | `Program.cs`、`RenderMap.cs` | 未读 | 不启动游戏渲染地图 | 内容审阅/差异检查 |
| `Content.Packaging` | 客户端/服务器发布包构建 | `ClientPackaging.cs`、`ServerPackaging.cs` | 未读 | 内容包打包 | 资源打包与分发 |
| `Content.Replay` | 回放播放客户端入口 | `EntryPoint.cs`、`Menu/` | 未读（仅接口核对） | 网络消息流回放 | 回放/观战系统参考 |
| `Content.Tools` | 地图/原型 YAML 合并工具 | `MappingMergeDriver.cs`、`YamlTools.cs` | 未读 | Git 合并驱动保护 YAML 结构 | 大数据文件协作合并策略 |
| `Content.Docfx` | 文档站生成配置 | `docfx.json`、`articles/` | 未读 | Docfx 文档管线 | — |
| `Content.PatreonParser` | Patreon 赞助者数据解析 | `Program.cs` | 未读 | 外部数据导入 | — |
| `Pow3r/`（根目录） | 电力求解器独立可视化/实验程序 | `Program.Simulation.cs`、`Program.OpenGL.cs` | 未读 | 用 OpenGL/Veldrid 单独跑电力模拟 | 求解器可脱离游戏单独调试的设计 |
| `BuildChecker/` | 构建环境检查工具 | `git_helper.py`、`hooks/` | 未读 | 贡献者环境检查 | — |
| `Tools/` | 贡献者脚本（changelog、贡献者统计、Aseprite 插件） | `actions_changelog_*.py`、`SS14 Aseprite Plugins/` | 未读 | 自动化发布说明与美术工具 | 社区运营自动化 |
| `MSBuild/` 与 `BuildFiles/` | 公共构建属性与平台文件 | `Content.props` | 已读 | `LangVersion=14`、nullable、Release 警告即错误 | 严格编译选项 |
| `Resources/` | 原型 YAML、Fluent 本地化、地图、贴图、音频、配置预设 | `Prototypes/`、`Locale/`、`Maps/`、`migration.yml`、`IgnoredPrototypes/` | 抽样精读 | 数据驱动内容与迁移 | 内容即数据 |
| `.github/` | CI 工作流与 PR/Issue 模板 | `workflows/yaml-linter.yml`、`workflows/build-test-debug.yml`、`PULL_REQUEST_TEMPLATE.md` | 已读 | PR 门禁、标签、地图/RSI 校验 | 贡献流程机器化 |
| 根构建/配置文件 | 解决方案与依赖版本 | `SpaceStation14.slnx`、`Directory.Packages.props`、`global.json`、`.editorconfig`、`.gitmodules` | 已读 | 集中包版本、编码规范、子模块引擎 | 多程序集仓库组织 |

## 2. 核心模拟循环与时间调度

### 2.1 主循环：固定步长累加器 + 可变帧更新

引擎主循环在 `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:55` 的 `GameLoop.Run()`（`:140`）中实现，结构是经典的“固定 tick 累加器 + 渲染插值”：

- 时间基准由 `IGameTiming` 提供：`TickRate`（`RobustToolbox/Robust.Shared/Timing/GameTiming.cs:134`）默认 30（`RobustToolbox/Robust.Shared/CVars.cs:368`），`TickPeriod => 1/TickRate`（`:145`），`CurTime` 是“被暂停与 TimeScale 影响的模拟时间”（`:58`），`TimeScale` 默认为 1（`:140`）。
- 累加器上限 `MaxQueuedTicks = 5`（`GameLoop.cs:91`）：`maxTime = TickPeriod * MaxQueuedTicks`（`:162`）；当 `accumulator > maxTime` 时截断并每 15 秒打一条 `MainLoop: Cannot keep up!` 警告（`:162` 到 `:180` 区间），以“拖慢模拟”而非“债务雪球”应对卡顿。这对应 `CalcAdjustedTickPeriod`（`GameTiming.cs:163`）在服务器落后时的动态拉长 tick 周期。
- 每个 tick 内执行 `while (accumulator >= tickPeriod)`（`GameLoop.cs:213`），未暂停时触发 `Tick?.Invoke(this, simFrameEvent)`（`:243`/`:248`），随后自增 `CurTick`（`:263` 附近）并允许重算 `tickPeriod`。`SingleStep` 可在每个 tick 后自动暂停，便于调试与回放。
- 帧级工作 `Update?.Invoke`（`:298`）与渲染 `Render?.Invoke`（`:315`）在模拟 tick 之外执行，使用真实帧时间 `FrameEventArgs`；`InSimulation` 标志区分二者（`GameTiming.cs:37`）。这解释了为何引擎把 `EntitySystem.Update(float)`（模拟 tick）与 `EntitySystem.FrameUpdate(float)`（每渲染帧）分成两套入口（`RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:107`、`:111`）。
- 异常容错：仅在定义 `EXCEPTION_TOLERANCE` 时捕获 tick 内异常；连续 10 次异常且 `DetectSoftLock` 打开时强制停机（`GameLoop.cs:98`、`:260`）。

服务器侧把 tick 回调挂到主循环：`_mainLoop.Tick += (sender, args) => Update(args)`（`RobustToolbox/Robust.Server/BaseServer.cs:555`）。`Update`（`:726`）的固定顺序是：`ServerCurTick/ServerCurTime` 指标 → PreEngine mod 更新 → 网络 CVar 消息处理 → 控制台命令缓冲与计时器 → 异步任务队列 → **`_entityManager.TickUpdate(...)`**（`:755`）→ PostEngine mod 更新 → **`_stateManager.SendGameStateUpdate()`**（`:764`）。`FrameUpdate`（`:768`）则只做心跳、文件传输与指标采集。

### 2.2 一个 tick 的四个阶段

`EntityManager.TickUpdate`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272`）把一次逻辑 tick 明确切成四段，并用 Prometheus 直方图分别计时：

1. **系统更新**：`_entitySystemManager.TickUpdate(frameTime, noPredictions)`（`:279`）。
2. **排队事件处理**：`EventBusInternal.ProcessEventQueue()`（`:285`，实现于 `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`），把本 tick 内 `QueueLocalEvent` 的事件在系统更新结束后统一派发，避免在遍历中途改状态导致重入。
3. **延迟删除**：`ProcessQueueudDeletions()`（`:291`，方法定义 `:313`），把 `QueueDel` 的实体真正删除，保证删除不会发生在系统迭代同一实体的过程中。
4. **组件回收**：`CullRemovedComponents()`（`:297`）。

服务器派生类 `ServerEntityManager.TickUpdate`（`RobustToolbox/Robust.Server/GameObjects/ServerEntityManager.cs:170`）先派发到期的 `MsgEntity` 网络消息队列（`SourceTick <= CurTick`），再调用基类四阶段并更新 `robust_entities_count` 指标。

### 2.3 系统执行顺序：声明式拓扑排序

`EntitySystemManager` 并不按反射顺序执行系统，而是从 `EntitySystem.UpdatesAfter`（`EntitySystem.cs:73`）与 `UpdatesBefore`（`:77`）这两张类型列表构建有向依赖图，`CalculateUpdateOrder`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244`）对每个节点把 `UpdatesAfter` 指向的系统加依赖、把 `UpdatesBefore` 指向的系统加反向依赖，再调用 `TopologicalSort.Sort(allNodes)`（`:283`）得到线性顺序。排序后拆成两份数组：只有真正重写了 `Update(float)` 的系统进入 `_updateOrder`，只有重写 `FrameUpdate(float)` 的进入 `_frameUpdateOrder`（由 `NeedsUpdate`/`NeedsFrameUpdate` 反射判断，`:407` 附近），从而避免每个 tick 调用空实现。

内容侧对顺序的声明很少但都很关键（全仓库仅 30 处 `UpdatesBefore/After.Add`），例如：

- `Content.Server/Power/EntitySystems/PowerNetSystem.cs:43`：`UpdatesAfter.Add(typeof(NodeGroupSystem))`，确保节点组（电网连通性）先于潮流求解刷新；
- `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:60`：`UpdatesAfter.Add(typeof(NodeGroupSystem))`，因为大气管道网建立在节点容器之上；
- `Content.Server/Body/Systems/RespiratorSystem.cs:52`：`UpdatesAfter.Add(typeof(MetabolizerSystem))`，让肺在吸入新气体前先代谢掉旧试剂；
- `Content.Server/NPC/Systems/NPCSteeringSystem.cs:108`：`UpdatesBefore.Add(typeof(SharedPhysicsSystem))`，让 NPC 转向给物理步进写入速度；
- `Content.Server/Power/Generator/GeneratorSystem.cs:32`：`UpdatesBefore.Add(typeof(PowerNetSystem))`；`Content.Server/Electrocution/ElectrocutionSystem.cs:89` 与 `Content.Server/Power/SMES/SmesSystem.cs:24` 则 `UpdatesAfter` 电力网。

这是一种“**只声明相对顺序、由框架拓扑排序**”的治理方式：单个系统不需要知道全局序号，插入新系统也不会破坏既有先后关系。

### 2.4 分频、时间片预算与“跨 tick 状态机”

SS14 的多数系统并非每 tick 全量运转，而是采用三类调度策略：

**（1）按 `CurTime` 节流的查询循环。** 典型如呼吸系统：`RespiratorSystem.Update`（`Content.Server/Body/Systems/RespiratorSystem.cs:75`）遍历 `RespiratorComponent`，若 `CurTime < respirator.NextUpdate` 直接跳过（`:82`），否则 `NextUpdate += AdjustedUpdateInterval`（`:85`）并执行吸气/呼气；`NextUpdate` 首次在 `MapInitEvent` 中设为 `CurTime + AdjustedUpdateInterval`（`:72`）。代谢系统 `MetabolizerSystem.Update`（`Content.Shared/Metabolism/MetabolizerSystem.cs:85`）同构。这种写法简单但仍是 O(带组件实体数)；系统规模扩大时可用“活跃集合”替代全量查询（本仓库中 DoAfter、NPC 使用 `ActiveDoAfterComponent`/`ActiveNPCComponent` 做了这层过滤）。

**（2）自带预算的时间切片。** 大气系统是教科书式案例：`AtmosphereSystem` 以 `atmos.tickrate=15`（`Content.Shared/CCVar/CCVars.Atmos.cs:129`）计算 `AtmosTime = 1/AtmosTickRate`，每帧在 `UpdateProcessing(frameTime)`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`）里给每个网格累加 `atmosphere.Timer += frameTime`，未到 `AtmosTime` 直接返回（`ProcessAtmosphere`，`:682` 起）；到点后减去一个 `AtmosTime`，再按 `atmosphere.State` 状态机只推进一步 `Revalidate → TileEqualize → ActiveTiles → ExcitedGroups → HighPressureDelta → DeltaPressure → Hotspots → Superconductivity → PipeNet → AtmosDevices → Revalidate`（`:700` 到 `:812`）。每一步都用 `Stopwatch` 对照 `atmos.max_process_time=3f`（`Content.Shared/CCVar/CCVars.Atmos.cs:123`）毫秒预算，每处理 30 个瓦片检查一次（`LagCheckIterations = 30`，`AtmosphereSystem.Processing.cs:24`），一旦超时就把当前网格标记 `ProcessingPaused = true` 并保存进度，下一次调用从断点继续（例如 `ProcessActiveTiles` 中 `:337` 的返回）。全局 `_simulationPaused` 与 `_currentRunAtmosphereIndex` 让多个网格可以跨帧轮转，保证大气永不超出单帧预算（`:632` 到 `:671`）。

**（3）独立 JobQueue 的后台时间片。** HTN 规划通过 `JobQueue` 实现：`HTNSystem` 构造 `new JobQueue(0.004)`（`Content.Server/NPC/HTN/HTNSystem.cs:26`），`JobQueue.Process()` 在每 tick 最多消耗 `MaxTime` 秒（`RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs:55` `while (_stopwatch.Elapsed.TotalSeconds < MaxTime ...)`），把未完成的 Job 重新入队（`JobQueue.cs:55` 到 `:63`）。每个 `HTNPlanJob` 又被赋予 20ms 的 `maxTime` 并在任务分解循环中 `await SuspendIfOutOfTime()`（`Content.Server/NPC/HTN/HTNPlanJob.cs:39` 起），使单个复杂 NPC 的规划也可以挂起续算。`JobQueue.cs:49` 到 `:51` 的作者注释还记录了一次失败尝试：“曾尝试把寻路队列改成多线程但效果不好，可能以后重试”。

**（4）物理子步进。** `SharedPhysicsSystem.UpdateSubsteps`（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:150`）按 `ceil(physics.target_minimum_tickrate / net.tickrate)` 计算每 tick 内的子步数，默认 `60/30=2`（`CVars.cs:1513` 与 `:368`）。`SimulateWorld`（`SharedPhysicsSystem.cs:256`）把 `frameTime / _substeps`（`:258`）送入每个子步的“预求解事件 → broadphase 新接触 → `CollideContacts()` → `Step()` → 后求解事件 → 末子步 `FinalStep()`”（`:261` 到 `:319`）。

**（5）显式慢速调度器。** 例如爆炸系统自建队列：`Update`（`Content.Server/Explosion/EntitySystems/ExplosionSystem.Processing.cs:77`）在 `explosion.tiles_per_tick=100`（`Content.Shared/CCVar/CCVars.Explosion.cs:15`）与 `explosion.max_tick_time=7f`（`:68`）双重预算内处理；面积超过 `explosion.single_tick_area_limit=400`（`:100`）的爆炸会在 `:117` 主动让出本 tick。

### 2.5 暂停与时间缩放

暂停分为两层：全局 `GameTiming.Paused`（`GameTiming.cs:42`）让主循环继续消耗时间但不执行 tick；地图级暂停由 `SharedMapSystem.SetPaused`（`RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Pause.cs:36`）递归调用 `RecursiveSetPaused`（`:52`）为实体设置 `MetaDataComponent.PauseTime`（`RobustToolbox/Robust.Shared/GameObjects/Components/MetaDataComponent.cs:181` 的 `EntityPaused`）。被暂停的实体在 `EntityQueryEnumerator.MoveNext` 中被跳过（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2739`检查 `metaComp.EntityPaused`），各系统也会显式跳过暂停实体（如 `ApcPowerReceiverPaused` 把负载设为 Paused）。此外引擎还为每个组件提供“暂停恢复时间戳自动平移”的源码生成：`[AutoGenerateComponentPause]` + `[AutoPausedField]`（`RobustToolbox/Robust.Shared/Analyzers/ComponentPauseGeneratorAttributes.cs:20`、`:38`），由 `ComponentPauseGenerator` 生成 `EntityUnpausedEvent` 处理器，避免每个系统手写 `StartTime += pausedTime`。

## 3. 世界生成与环境模拟

### 3.1 世界生成：以“手工/半程序化关卡 + 网格地图”为主

SS14 没有 WorldBox 式的“从零生成星球与文明”。它的世界形态是：**地图（Map 实体）→ 网格（Grid 实体，承载 `MapGridComponent` 瓦片）→ 网格上的实体**，站点地图由贡献者用关卡编辑器手工搭建并保存为 YAML（`Resources/Maps`；序列化实现见 `RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38`，地图格式版本 `MapFormatVersion = 7`，`:43`）。程序化生成只用于特定内容：

- ** Salvage/遗迹地牢**：`Content.Shared/Procedural/Dungeon.cs`、`DungeonConfig.cs`、`DungeonGenerators/`（`NoiseDunGen`、`PrefabDunGen`、`PrototypeDunGen`、`ReplaceTileDunGen`、`ExteriorDunGen`）、`DungeonLayers/`（`FillGridDunGen`、`OreDunGen`、`MobsDunGen`、`EntityTableDunGen`）与 `PostGeneration/`（`AutoCablingDunGen`、`BiomeDunGen`）组成分层管线，服务端 `Content.Server/Procedural/DungeonSystem.cs:25` 及 `DungeonJob/` 下的切片作业（如 `DungeonJob.Biome.cs`、`DungeonJob.Corridor.cs`、`DungeonJob.DunGenNoiseDistance.cs`）把每一层拆成可在 JobQueue 中分帧执行的任务。其数据驱动原型位于 `Resources/Prototypes/Procedural/`（`biome_templates.yml`、`dungeon_configs.yml`、`dungeon_presets.yml`、`salvage_loot.yml` 等）。
- **星图/星球等背景数据**：`Resources/Prototypes/Entities/Stations`、`Resources/Prototypes/Maps` 与 `Resources/Prototypes/Catalog` 等为 YAML 数据表；`Resources/migration.yml:1` 注释说明它把旧实体原型 ID 映射到新 ID（或 `null` 表示删除），使旧地图在原型改名后仍能加载，这是“内容长期演化不改旧存档”的轻量迁移机制。

因此“世界生成”一章在 SS14 中应读作：**瓦片网格世界、大气/流体/热/火等环境物理，以及 REACT 化学**。

### 3.2 瓦片与网格：16×16 分块、按块缓存碰撞

地图基础单元是 `Tile` 只读结构（`RobustToolbox/Robust.Shared/Map/Tile.cs`）：`int TypeId`、`byte Flags`、`byte Variant`、`byte RotationMirroring`，共 7 字节载荷（结构体实际按 4 字节对齐约为 8 字节）；`IsEmpty => TypeId == 0`。`MapGridComponent`（`RobustToolbox/Robust.Shared/Map/Components/MapGridComponent.cs:34`）默认分块边长 `DefaultChunkSize = 16`（`:36`），`TileSize = 1`（`:55`），`Chunks` 是 `Dictionary<Vector2i, MapChunk>`（`:85`），`CanSplit = true`（`:95`）允许大网格被切割成多个物理网格。每个 `MapChunk`（`RobustToolbox/Robust.Shared/Map/MapChunk.cs:18`）内部用二维数组 `Tile[,] Tiles`（`:27`）与 `SnapGridCell[,] _snapGrid` 存储瓦片与网格吸附格，并维护 `FilledTiles`（`:37`）、`LastTileModifiedTick`、`SuppressCollisionRegeneration`（`:58`，批量改瓦片时抑制逐块碰撞重建）与 `CachedBounds`。

写瓦片走 `SharedMapSystem.SetTile`（`RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Grid.cs:868`），批量修改后在 `:948` 统一抛出一次 `TileChangedEvent`（单瓦片版本在 `:414`、`:1840`）。这个事件同时被大气系统（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:87` 附近的 `OnTileChanged` 调用 `InvalidateTile`）、碰撞重建、地图渲染与寻路图监听——**瓦片修改通过一条事件驱动多个派生系统，而不是各系统轮询网格**。

### 3.3 大气系统：GasMixture + LINDA + Monstermos + 状态机

大气是 SS14 最有工程参考价值的底层环境模拟。它由 9,000 行左右的 `AtmosphereSystem` 分部类（`Content.Server/Atmos/EntitySystems/` 下 17 个文件）和共享数据模型组成。

**（1）气体混合物模型 `GasMixture`**（`Content.Shared/Atmos/GasMixture.cs:18`）：`float[] Moles` 长度固定为 `Atmospherics.AdjustedNumberOfGases`，`float Volume`（升），`private float _temperature`（开尔文，setter 夹在 `[TCMB, Tmax]` 内），`bool Immutable`（太空/地图默认大气用不可变实例防止误改）。压强按理想气体状态方程计算（`:50` 到 `:56`）：

```
Pressure = TotalMoles * Atmospherics.R * Temperature / Volume   // Volume <= 0 时返回 0
TotalMoles = TensorPrimitives.Sum(Moles)                        // SIMD 求和
```

关键常量位于 `Content.Shared/Atmos/Atmospherics.cs`：`R = 8.314462618f`（`:15`）、`OneAtmosphere = 101.325f`（`:20`）、`TCMB = 2.7f`（`:36`）、`T20C = 293.15f`（`:46`）、`Tmax = 262144`（`:61`，注释解释为 1/64 的安全整数上限、防止小热容房间数值爆炸）、`CellVolume = 2500f` 升（`:66`）、`MolesCellStandard = OneAtmosphere * CellVolume / (T20C * R)`（`:77`，约 104.0 mol——玩家一个标准格空气的摩尔数）、`MinimumAirToSuspend = MolesCellStandard * 0.1`（`:154`）、`ExcitedGroupBreakdownCycles = 4`（`:204`）、`MonstermosHardTileLimit = 2000`（`:216`）、`MonstermosTileLimit = 200`（`:221`）。气体常量（摩尔质量、比热、燃料/氧化剂位掩码）缓存在 `AtmosphereSystem.Gases` 分部中，通过 `TensorPrimitives.Multiply/Sum` 在 `stackalloc` 缓冲上向量化计算（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs:37` 的 `GetMass` 与 `:49` 的 `GetHeatCapacityCalculation` 即示例）。

**（2）瓦片大气 `TileAtmosphere`**（`Content.Shared/Atmos/TileAtmosphere.cs:13`）：属于 `GridAtmosphereComponent.Tiles` 的字典值，持有 `GasMixture? Air`（`:146`）、`GasMixture? AirArchived`（`:154`）、`ExcitedGroup? ExcitedGroup`（`:138`）、`TileAtmosphere?[] AdjacentTiles`、`AtmosDirection AdjacentBits`、`Temperature`（结构自身温度，用于超导）、`HeatCapacity`、`ThermalConductivity`、`MonstermosInfo MonstermosInfo`、`Hotspot Hotspot`、`bool Space`、`bool MapAtmosphere`、`bool NoGridTile` 与 `AirtightData AirtightData` 等。`AdjacentBits` 把“本瓦片可流向的方向”和“邻居可接受的方向”合并缓存，使热循环里不需要反复查询气密实体。

**（3）LINDA 单格扩散**：`ProcessCell`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11`）对每个活跃瓦片遍历四个方向：若未归档则 `Archive(tile, fireCount)` 复制当前空气到 `AirArchived`（`:117`）；随后调用 `CompareExchange` 判断邻居是否需要交换，需要时把邻居加入活跃集合并（若开启 ExcitedGroups）合并入同一兴奋组；再调用 `Share(tile, enemyTile, adjacentTileLength)` 做实际扩散并返回压差，释放前用 `Archive` 的旧值而不是被本次更新过的值计算，从而**使 LINDA 的计算结果与瓦片处理顺序无关**（`TileAtmosphere.cs:154` 的注释明确说明这一点——这对并行化与可重放都至关重要）。之后 `React(tile.Air, tile)` 触发气体反应，若温度高于超导阈值则尝试 `ConsiderSuperconductivity`，必要时保留在活跃集合。`Archive` 里有一条直白的性能自白：`// TODO ATMOS: This is an extremely large hotspot in LINDA, accounting for 1/5th of its time. Please make GasMixture a struct or use a FauxGasMixture with an InlineArray ...`（`AtmosphereSystem.LINDA.cs:121`）——即每次归档都 `new GasMixture(...)` 拷贝导致 1/5 的大气耗时花在这里。

**（4）Monstermos 压力均衡**：`EqualizePressureInZone`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29`）在检测到相邻瓦片摩尔数差超过 `MinimumMolesDeltaToMove` 时，用预分配的数组做广度遍历（`_equalizeTiles` 容量 `MonstermosHardTileLimit=2000`，`:21`；进入队列上限 `MonstermosTileLimit=200`），累计总摩尔数并在发现相邻太空瓦片且允许减压时直接转入 `ExplosivelyDepressurize`（`:96`）。数组字段全部在系统构造时预分配（`:21` 到 `:27`），热循环零分配；这是“用固定上限换取 O(1) 最坏情形与零 GC”的取舍。

**（5）兴奋组 `ExcitedGroup`**（`Content.Shared/Atmos/ExcitedGroup.cs`）：把互相交换空气的小群瓦片捆成一个组，LINDA 逐步降低交换量；当组内交换量低于 `MinimumAirToSuspend` 且经过 `DismantleCooldown`/`BreakdownCooldown` 后，对整组做一次均衡并解散（`AtmosphereSystem.Processing.cs` 的 `ProcessExcitedGroups` 调用 `ExcitedGroupSelfBreakdown`/`DeactivateGroupTiles`）。其文档（`ExcitedGroup.cs:4` 到 `:13`）说明：这是 LINDA 的优化例程，用小群聚合代替逐个瓦片反复微调。

**（6）火焰热点与气体反应**：`Hotspot` 结构体（`Content.Shared/Atmos/Hotspot.cs:8`）保存 `Valid`、`SkippedFirstProcess`、`Bypassing`、`Temperature`、`Volume`、`State`。`ProcessHotspot`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Hotspot.cs:60`）在热点未点燃/熄灭时重置，点燃后先调用 `PerformHotspotExposure` 逐步吸出瓦片空气的一小部分进行反应，达到阈值后 `Bypassing=true` 直接对整格空气反应并开始向相邻瓦片辐射热量、转换贴花与播放声音（声音冷却 `HotspotSoundCooldownCycles = 200`，`:43`）。气体反应本身是数据驱动的 `GasReactionPrototype` 列表，按 `priority` 降序排序（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs:27` 的 `CacheGases`）；`Resources/Prototypes/Atmospherics/reactions.yml:1` 展示等离子火（`priority: -1`、`minimumTemperature: 373.149`、要求 `Oxygen: 0.01` 与 `Plasma: 0.01`）、氚火、Frezon 冷却/合成、氨-氧反应、N2O 分解等；效果类（`Content.Server/Atmos/Reactions/PlasmaFireReaction.cs` 等）实现 `IGasReactionEffect`。热力学常量还有 `atmos.speedup=8`（`Content.Shared/CCVar/CCVars.Atmos.cs:138`，全局加速管内流速）与 `atmos.heat_scale=8`（`:154`，只用于显式热交换设备，使气体反应放热不被人为放大，注释解释这一区分）。超导默认关闭（`atmos.superconduction=false`，`:96`，注释直言“Disabled by default, superconduction is awful”），开启后按 `TileAtmosphere.ThermalConductivity/HeatCapacity` 在相邻瓦片间传热（实现于 `AtmosphereSystem.Superconductivity.cs`）。

**（7）并行 DeltaPressure**：`ProcessDeltaPressure`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:472`）把带 `DeltaPressureComponent` 的实体按批交给 `_parallel.ProcessNow(job, toProcess)`（`:493`），批大小与每轮处理量由 `atmos.delta_pressure_parallel_batch_size=10`、`..._process_per_iteration=1000` 控制（`CVars.Atmos.cs` 尾部）。批处理函数 `ProcessDeltaPressureEntityBulk`（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs:46`）用 `ArrayPool<T>` 租借数组、用 `Span` 收集每实体的邻格压力并以 SIMD（`System.Numerics.Tensors`）批量计算，然后 `GetBulkTileAtmospherePressures(tiles, pressures)`；因为并行期间不能修改实体列表，非法实体通过 `ConcurrentQueue` 延迟移除（`:28`、`:99` 附近）。注释里写明动机：“否则这会像核弹一样把 GC 炸掉”（`:54` 附近原话）。

### 3.4 电力网络：节点容器 + 世代索引 + 分层并行求解

电力模拟不在 EntitySystem 的每 tick 循环里逐导线遍历，而是“**事件驱动的拓扑维护 + 每 tick 一次数值求解**”：

- **节点与节点组**：`NodeContainerComponent`（`Content.Shared/NodeContainer/NodeContainerComponent.cs:10`）持有 `Dictionary<string, Node> Nodes`（`:13`，`serverOnly`）；`Node`（`Content.Shared/NodeContainer/Node.cs:11`）声明 `NodeGroupID`（`:18`），同组且相邻可达的节点由 `NodeGroupSystem`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:22`）通过 `QueueRemakeGroup`/`QueueReflood`（`:99`、`:118`）延迟到帧首统一重建。`NodeGroupSystem` 的 `Update` 才实际重建组、重刷网络并给调试用 `NodeVis` 广播可视化；`PauseUpdating`（`:56`）是给大爆炸等场景的“暂停图重建”开关（爆炸系统在开始处理时会把它与寻路 `PauseUpdating` 一起置真，见 `ExplosionSystem.Processing.cs` 的 `SleepNodeSys` 分支）。
- **电网对象**：`PowerNet`（`Content.Server/Power/NodeGroups/PowerNet.cs:26`）继承 `BasePowerNet` 并标记 `[NodeGroup(NodeGroupID.HVPower, NodeGroupID.MVPower)]`，维护 `Chargers`/`Dischargers` 列表；任何增减都会 `QueueNetworkReconnect()`，把网络推入 `_powerNetReconnectQueue`。`PowerNetSystem`（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:21`）在 `Initialize` 中订阅 `ComponentInit/ComponentShutdown/ComponentRemove/EntityPausedEvent/EntityUnpausedEvent` 来分配或归还求解器里的 `Load`/`Supply`/`Battery` 槽位（`:46` 到 `:66`），并在 `Update`（`:276`）中只做四件事：重连队列 → `RaiseLocalEvent(new NetworkBatteryPreSync())` 同步电池组件到网络电池（`:283`）→ `_solver.Tick(frameTime, _powerState, _parMan)`（`:286`）→ `RaiseLocalEvent(new NetworkBatteryPostSync())` 再同步回去 → 遍历组件按变化与否 `Dirty` 组件并抛 `PowerChangedEvent`/`PowerConsumerReceivedChanged`（`:301` 到 `:420` 附近）。作者在 `:300` 留了 TODO：不应每 tick 查询所有电力组件，应在求解步骤中收集发生变化的实体列表。
- **求解器数据结构**：`PowerState`（`Content.Server/Power/Pow3r/PowerState.cs:12`）用四个 `GenIdStorage<T>`（`:20` 起）分别存 `Supplies`/`Networks`/`Loads`/`Batteries`，`NodeId`（`:26`）由 `(Index, Generation)` 组成——“世代索引”存储用一次数组读取加世代比较完成 O(1) 查找，并用递增世代检测悬空引用（`:84` 起的长注释解释优缺点：快、不可缩容、稀疏存储浪费空间）。
- **分层并行**：`BatteryRampPegSolver.Tick`（`Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37`）先 `GroupByNetworkDepth(state)` 按网络高度分层，然后逐层用 `parallel.ProcessNow(_networkJob, group.Count)`（`:66`）并行求解；注释给出真实站点的层分布：“Saltern: 1477, 11, 2, 2, 3；Box: 3308, 20, 1, 5”（`:54` 到 `:56`），并承认不知道各层 `Parallel.ForEach` 开销与收益的精确对比，留了按层总规模决定是否并行的 TODO。电池充放电用斜坡（ramp）模型 `PowerSolverShared.UpdateRampPositions(frameTime, state)`（`:72` 附近）平滑过渡，以每 tick 的 `FrameTime` 推进。
## 4. 实体、AI 与任务系统

### 4.1 实体与组件存储：句柄 + 位掩码原型 + 泛型索引

**实体句柄。** 实体不是对象，而是 `EntityUid` 值类型（`RobustToolbox/Robust.Shared/GameObjects/EntityUid.cs:36` 的 `Id` 字段，`FirstUid = 1` 见 `:46`，`IsValid()` 见 `:82`）；跨网络引用用独立的 `NetEntity`，服务器用 `Dictionary<NetEntity, (EntityUid, MetaDataComponent)> NetEntityLookup` 做双向映射（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Network.cs:17`、`:25`）。`MetaDataComponent` 上缓存 `NetEntity`（`RobustToolbox/Robust.Shared/GameObjects/Components/MetaDataComponent.cs:79`）、`NetComponents`（`:72`，`Dictionary<ushort, IComponent>`，网络 ID 到组件实例）、`EntityLastModifiedTick`（`:89`）、`Flags`（`:155`）与暂停状态（`:181`）。

**组件类型索引。** 每个组件类型在首次静态访问时通过 `CompIdx.Store<T>.Index = new(Interlocked.Increment(ref _CompIdxMaster))` 获得一个连续整数（`RobustToolbox/Robust.Shared/GameObjects/CompIdx.cs:57`、`:59` 的静态构造）；`CompIdx` 静态构造函数先强制初始化 `MetaData/Transform/Physics` 三个组件，使它们固定占据前三个索引（`:61` 的注释与代码）。这样 `CompIdx.Value` 就是紧凑数组下标，可直接用于 `Dictionary<EntityUid, IComponent>[] _entTraitArray`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:46`）与逐事件处理器数组。仅有 `[DenseComponent]` 标注的组件（整个内容与引擎只有 `MetaDataComponent` 与 `TransformComponent` 两处）额外进入 `SparseJaggedArray<IComponent>` 按整数 `EntityUid.Id` 直接寻址（`EntityManager.Components.cs:41` 的 `DenseBucketSize = 256`；`RobustToolbox/Robust.Shared/GameObjects/DenseComponent.cs` 维护全局 `DenseComponent.Index`）。

**原型（Archetype）位掩码。** `Archetype`（`RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9`）表示“拥有完全相同组件集合的实体类型”：`ulong[] Mask` 按 `CompIdx.Value` 每个位表示一个组件（`:16`），`CompIdx[] Components` 按位升序列出组件（`:21`），`AddEdges`/`RemoveEdges` 是 `Dictionary<int, int>`（`:26`）实现组件增删时的原型迁移缓存。`EntityManager` 用 `JaggedArray<int> _entArchetypes` 以实体 ID 直接索引原型号（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Archetypes.cs:15` 的桶大小 256、`:17` 的 `NoArchetype = -1`），`GetDispatchIndex`（`:42`）按需给原型分配稀疏的“分发表下标”，让事件分发表不必为每个中间原型都分配槽位。

**查询。** 业务代码使用 `EntityQuery<TComp>`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2086`）或 `EntityQueryEnumerator<T...>`（`:2698`）。当前实现本质上是“每组件类型一个 `Dictionary<EntityUid, IComponent>` 的全部枚举 + 检查 `Deleted`、`MetaData` 是否存在与 `EntityPaused`”（`:2698` 起的 `MoveNext`），多组件查询对第 2 个字典做 `TryGetValue`。注意这不是按原型过滤的列式迭代器：`Archetype.cs:11` 的注释直言“将来会用 Arch；现在只是轻量实现，以便先干掉 EntityEventTable 而不用大迁查询”。

**组件生命周期。** `Component.LifeStage` 枚举定义于 `RobustToolbox/Robust.Shared/GameObjects/Component.cs` 尾部：`PreAdd → Adding → Added → Initializing → Initialized → Starting → Running → Stopping → Stopped → Removing → Deleted`。`EntityManager.LifeCycle.cs` 的五个方法严格推进并抛定向组件事件：`LifeAddToEntity`（`:16`，`ComponentAdd`，创建时 `CreationTick/LastModifiedTick = CurrentTick`）、`LifeInitialize`（`:35`，`ComponentInit`）、`LifeStartup`（`:49`，`ComponentStartup`）、`LifeShutdown`（`:66`，`ComponentShutdown`，未启动的组件直接置 `Stopped`）、`LifeRemoveFromEntity`（`:87`，`ComponentRemove`）。实体级则是 `EntityLifeStage`：`PreInit → Initializing → Initialized → MapInitialized → ... → Terminating`。实体生成链路为：`AllocEntity`（分配 `EntityUid`、`NetEntity`、抛 `EntityAdded` 并加 `MetaData`/`Transform`）→ `EntityPrototype.LoadEntity`（逐组件反序列化并 `AddComponent`）→ `InitializeAndStartEntity`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:1025`）依次 `InitializeEntity`、`StartEntity`、`RunMapInit`（`:1084`，提升到 `MapInitialized` 并在该实体上抛 `MapInitEventInstance`）。这一顺序保证“所有组件都完成 `ComponentStartup` 后才统一触发地图初始化事件”，使跨组件初始化逻辑可以放心放在 `MapInitEvent` 处理器里。

### 4.2 定向事件总线：用“组件类型 × 事件类型”定位处理器

**订阅模型。** 事件分两类：`SubscribeLocalEvent<TComp, TEvent>(handler)` 是定向（directed）订阅——只在该实体拥有 `TComp` 时调用；`SubscribeLocalEvent<TEvent>(handler)` / `SubscribeNetworkEvent<TEvent>` 是广播订阅（`EntitySystem.cs:127` 起的 `RaiseLocalEvent` 与 `EntitySystem.Subscriptions.cs`）。全仓库传统写法 4,179 处 `SubscribeLocalEvent<`，而方法级特性 `[SubscribeLocalEvent]` 已在 439 个文件出现 1,464 处（例如 `Content.Shared/Metabolism/MetabolizerSystem.cs:39` 起 6 个处理器），由源码生成器自动在 `AutoSubscriptions()` 中补上订阅调用。

**数据结构。** `EntityEventBus`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:104`）把处理器按 `DirectedEventHandler?[]?[] _compEventHandlersById` 二级数组存放：第一维是 `EventIdx.Of<TEvent>()`（事件类型的紧凑 ID），第二维是 `CompIdx.Value`；广播处理器单独按事件类型存。每个事件注册信息 `EventData` 里带 `Archetypes` 数组，缓存“该原型下有哪些组件订阅了此事件，按顺序排好”。

**构建分发表。** 首次在某原型上抛某事件时 `BuildArchetypeEntries`（`EntityEventBus.Directed.cs:533`）遍历该原型的 `Components`，查出每个组件对该事件的 `DirectedRegistration`，生成 `ArchetypeEventEntry(CompIdx Component, int DenseIndex, DirectedRegistration Registration)` 数组并按 `Registration.Order` 稳定排序（`:552` 附近），写入 `EventData.Archetypes[dispatchIndex]`。之后每次抛事件就是一次数组索引 + 线性遍历：

```csharp
// RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:562（EntDispatch 精简）
private void EntDispatch(EntityUid euid, EventData data, ref Unit args)
{
    var archetype = _entMan.GetArchetypeIndex(euid);
    if (archetype == EntityManager.NoArchetype) return;
    var entries = GetArchetypeEntries(data, archetype);   // 命中缓存；未命中则 BuildArchetypeEntries
    // 表是共享且不可变的，处理器在循环中增删组件不会破坏迭代：
    // 每个处理器按需取组件，已删除的跳过，新加的不会在本轮被调用
    foreach (var entry in entries)
        if (_entMan.TryGetComponentForEvent(euid, entry.Component, entry.DenseIndex, out var comp))
            entry.Registration.Handler(euid, comp, ref args);
}
```

这一段是整份源码最值得抄的机制：**事件分发的定位成本从“运行时查组件集合”变成“按原型查一次并缓存”，同时通过“循环中永不直接持有组件引用”保证处理器可以安全地增删组件**（注释 `:570` 到 `:572` 明说该表共享且不可变）。此外 `EntDispatchMerged`（`:583`）在 `broadcast=true` 时把定向处理器与广播处理器按 `Order` 归并成一次有序遍历（同序号时定向先于广播），避免同一事件两次遍历。

**排序与冲突检测。** 带顺序的订阅通过 `SubscribeLocalEvent<TComp,TEvent>(handler, orderType, before, after)` 声明；`UpdateOrderSeq`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14`）以 `orderType`（通常是系统类型）分组，先验证“同一系统对同一事件的所有订阅必须给出相同 before/after”，再 `TopologicalSort.FromBeforeAfter(..., allowMissing: true)`（`:52`）求序并给每个注册分配递增 `Order`。`LockSubscriptions`（`EntityEventBus.Directed.cs:395`）在服务器/客户端启动完成后冻结所有字典为 `FrozenDictionary` 并预计算排序；`EntAddSubscription`（`:430`）对“同组件同事件重复订阅”直接抛 `InvalidOperationException`，把冲突提前到启动期。

**按值 vs 按引用事件。** 大多数事件是结构体并通过 `ref` 传递（声明 `[ByRefEvent]`，分析器 `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17` 强制按引用订阅与抛出，否则报编译错误），避免每次伤害/查询事件都在堆上分配。例如 `BeforeDamageChangedEvent`、`DamageDealtEvent`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:252`、`:294`）。`RaiseLocalEvent(uid, ref ev)` 通过 `Unsafe.As<TEvent, Unit>` 把任意结构体当统一 `Unit` 引用传递，使核心分发无需为每个事件类型 JIT 一份方法（`EntityEventBus.Broadcast.cs:108` 附近注释）。`QueueLocalEvent`（`EntitySystem.cs:156`）把事件放入队列，在 tick 末 `ProcessEventQueue`（`EntityEventBus.Broadcast.cs:134`）统一派发，切断重入链。

**直接组件事件的重击警告。** `RaiseComponentEvent`（`EntityEventBus.Directed.cs:89` 与 `:158`）的接口注释写道：它只应给组件网络源码生成器用，`DO NOT USE THIS IN CONTENT UNLESS YOU KNOW WHAT YOU'RE DOING`，可能随时被收回 internal——这是团队对“绕过实体直接唤醒单个组件”的统一态度。

### 4.3 AI：HTN 规划 + 异步时间片 + 睡眠/唤醒

SS14 的 NPC 不用行为树或效用 AI，而是 **HTN（Hierarchical Task Network）+ 原型化任务域 + 效用查询（utility queries）**：

- **组件与原型**：`HTNComponent : NPCComponent`（`Content.Server/NPC/HTN/HTNComponent.cs:8`）持有 `HTNCompoundTask RootTask`（`:14`，来自 YAML）、`HTNPlan? Plan`（`:26`）、`PlanCooldown = 0.45f`（`:33`）、`ConstantlyReplan = true`、`PlanningJob/PlanningToken`。任务域写在 `Resources/Prototypes/NPCs/*.yml`：`root.yml` 定义 `TurretCompound`、`SimpleHumanoidHostileCompound` 等 `htnCompound`，分支内是 `HTNPrimitiveTask`（带 `preconditions`、`operator`、`services`、`effects`）或嵌套 `HTNCompoundTask`；`follow.yml` 展示跟随行为（`MoveToOperator`、`PickAccessibleOperator`、`WaitOperator`、`RandomOperator`）。操作符与前置条件（`Preconditions/`、`PrimitiveTasks/`，共 79 个 HTN 相关源文件）通过 `[DataDefinition]` 从 YAML 反序列化，并在 `OnLoad()` 中注入依赖（`Content.Server/NPC/HTN/HTNSystem.cs:69` 到 `:120`）。
- **调度与睡眠**：`NPCSystem.Update`（`Content.Server/NPC/Systems/NPCSystem.cs:146`）每 tick 只调用 `_htn.UpdateNPC(ref _count, _maxUpdates, frameTime)`（`:154`），`_maxUpdates` 来自 `npc.max_updates=128`（`Content.Shared/CCVar/CCVars.NPC.cs:8`），用轮转游标保证每 tick 最多推进 128 个活跃 NPC；`ActiveNPCComponent` 的存在即“醒着”（`WakeNPC`/`SleepNPC` 增删该组件，`:100` 起到 `:130`），玩家接管 `PlayerAttachedEvent`、死亡/昏迷、初始化失败都会让 NPC 睡眠，从而把 CPU 留给真正需要决策的个体。`ActiveGauge` 指标记录 `npc_active_count`。
- **规划器**：`HTNSystem.UpdateNPC` 先 `_planQueue.Process()`（`:180`，4ms 预算），再遍历活跃 NPC；`RequestPlan`（`:478`）把 `HTNPlanJob(0.02, ProtoMan, RootTask, Blackboard.ShallowClone(), branchTraversal, token)` 入队（`:493`）。`HTNPlanJob.Process`（`Content.Server/NPC/HTN/HTNPlanJob.cs:39`）是一个显式栈的深度优先分解：遇到复合任务就按分支顺序找第一个所有前置条件满足的分支；选分支前把当前黑板快照、复合任务、分支号、已生成原始任务数压入 `decompHistory` 栈，一旦后续原始任务的前置条件或 `Operator.Plan()` 失败就 `RestoreTolastDecomposedTask` 回滚到上一个分解点并把分支号加一再试（`:111` 到 `:119`、回滚实现 `:199` 到 `:225`）。原始任务通过 `PrimitiveConditionMet`（`:137`）先检查 `Preconditions` 再 `await primitive.Operator.Plan(blackboard, Cancellation)`，其返回的 `effects` 写入黑板并记入计划，供运行时 `StartupTask` 应用（`Content.Server/NPC/HTN/HTNSystem.cs:439` 附近：规划时做的昂贵结果如寻路结果可直接复用到执行阶段）。规划过程中 `await SuspendIfOutOfTime()` 允许在任意任务边界挂起，`_planQueue` 下次继续。
- **执行**：`HTNSystem.Update(comp, frameTime)`（`Content.Server/NPC/HTN/HTNSystem.cs:342`）在计划冷却到期且 `ConstantlyReplan` 时重新请求计划；有旧计划就继续执行：必要时先做 `services`（如 `UtilityService` 通过 `NPCUtilitySystem.GetEntities` 重新选取目标并写黑板），再调用当前 `Operator.Update(blackboard, frameTime)`，返回 `Finished` 就 `ShutdownTask`、`Plan.Index++`、`StartupTask` 下一个原始任务，返回 `Failed` 则关停整个计划等下一次规划。调试时可把 `BranchTraversalRecord` 展开成文本经 `HTNMessage` 传给管理员客户端（`:258` 附近）。

一句话总结：**HTN 规划是“可中断的异步作业”，执行是“每 tick 有限配额的轮转”，睡眠由组件 Presence 表达**；这套组合让数百个 NPC 的规划峰值被摊平到帧预算中。

### 4.4 寻路：网格可达图 + 传送门 + 并行 A*

`PathfindingSystem`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:34`）的注释给出了选型理由：理想方案是分层网格寻路，但游戏有三角墙/斜墙/窗户等异形障碍，Recast 又过重且要引入新库，于是自研网格可达图。

- 每张网格挂 `GridPathfindingComponent`，以 16 瓦片区块为单位缓存 `PathPoly`/`PathPoly` 邻居与 `PathPortal`（跨网格/跨滑索的传送门，支持“闸门/滑杆”等跨图连接，见 `PathfindingSystem.Grid.cs`）。网格变更按区块 `DirtyChunk`，仅在查询时重建脏区块的可达图。
- 请求类型有 `AStarPathRequest` 与 `BFSPathRequest`（`:51` 的类型定义在 `PathRequest.cs`），请求在 `Update`（`:100`）中批量处理：`PathTickLimit = 256`（`:78`）、总时间上限 `PathTime = 3ms`（`:71`），用 `Parallel.For(0, amount, options, ...)`（`:118`）并行求解，`ArrayPool<PathResult>.Shared.Rent(amount)` 复用结果数组（`:114`）；超时未完成的请求返回 `PathResult.Continuing` 保留到下一 tick（`:120` 附近）。并发参数取 `_parallel.ParallelProcessCount`。
- 寻路结果是 `TaskCompletionSource` 异步返回给 `MoveToOperator` 等调用方，避免同步阻塞系统更新。

### 4.5 DoAfter：可预测的“带取消条件的计时动作”

`SharedDoAfterSystem`（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:19`）是交互与任务的统一原语（按门、打针、拆装、进食等都走它）：

- 数据：`DoAfterComponent`（`Content.Shared/DoAfter/DoAfterComponent.cs:8`，`[RegisterComponent, NetworkedComponent]`）持有 `Dictionary<ushort, DoAfter> DoAfters`；`DoAfter`（`Content.Shared/DoAfter/DoAfter.cs`）记录 `StartTime`、`CancelledTime`、`Completed`、`UserPosition`、`TargetDistance`、`InitialHand/InitialItem` 与 `DoAfterArgs`（`Delay`、`BreakOnMove`、`BreakOnDamage`、`DamageThreshold`、`NeedHand`、`Event` 等）。`ActiveDoAfterComponent` 是空标记组件，用于让 `Update` 只枚举有待办动作的实体。
- 流程：`TryStartDoAfter`（`SharedDoAfterSystem.cs:248`）校验后写组件并 `Dirty`。`Update`（`SharedDoAfterSystem.Update.cs:25`）枚举 `ActiveDoAfterComponent + DoAfterComponent`，过滤 `CurTime` 后把字典值拷到复用的 `DoAfter[] _doAfters` 数组（`:96` 到 `:99`，避免遍历时修改集合），逐个判断：已取消/已完成超过 `ExcessTime=0.5s`（`SharedDoAfterSystem.cs:30`）则移除；`ShouldCancel`（`:197`）为真则取消；否则计时到达 `Delay` 就 `TryComplete`（`:173`）→ `RaiseDoAfterEvents`（`SharedDoAfterSystem.cs:105`）向目标抛 `doAfter.Args.Event`。任一实体出错时在 `EXCEPTION_TOLERANCE` 下取消其全部 do-after 并记录日志（`SharedDoAfterSystem.Update.cs:37` 到 `:80`）。
- 预测与同步：`ComponentGetState` 直接发送整个 `DoAfters` 字典（`OnDoAfterGetState`，`SharedDoAfterSystem.cs:147` 附近），客户端收到后整体覆盖（`OnDoAfterHandleState`：注释解释“客户端可能正确预测了创建，但内容未必正确，所以暴力覆盖”）。服务端状态到达时 `GameTiming.ApplyingState` 为真，`OnDamage` 直接返回避免回放期间误取消（`:85` 附近）。伤害与“有效移动者变化”都会打断 `BreakOnDamage`/`BreakOnMove` 的动作（`SharedDoAfterSystem.cs:82`、`:46` 的 `OnEffectiveMoverChanged`）；暂停时由 `EntityUnpausedEvent` 平移 `StartTime/CancelledTime`（`:68`）。

### 4.6 交互与空间查询

点击交互由输入绑定进入 `SharedInteractionSystem.HandleUseInteraction`（`Content.Shared/Interaction/SharedInteractionSystem.cs:326`）；其核心可达性判断 `InRangeUnobstructed`（`:659` 起到 `:992` 多个重载）先用 `EntityLookupSystem.GetEntitiesInRange`（`:888`）与碰撞射线检查遮挡，距离常量 `InteractionRange = 1.5f`、`MaxRaycastRange = 100f`（`:91` 到 `:93`）。`InteractUsing`（`:1040`）构造 `InteractUsingEvent(user, used, target, clickLocation)`（`:1067`）并抛给目标实体，物品与服务端/共享的交互系统各自订阅该事件——**“用 A 对 B 做什么”被建模为一次定向事件，而不是 if-else 类型判断**。空间查询基础设施是 `EntityLookupSystem`（`RobustToolbox/Robust.Shared/GameObjects/Systems/EntityLookupSystem.cs:73`）：它维护物理宽相位 `DynamicTree`（静态树/动态树/无碰撞 Sundry 树，见 `:237`、`:328`）与 `LookupFlags`（`:23`，可按 dynamic/static/sundries/contained/sensors 过滤），把空间查询与物理 broadphase 复用同一套树，避免每系统各建索引。

## 5. 宏观系统

SS14 的“宏观”不是国家/文明演化，而是**站点级跨领域规则**：电网、气体、化学、身体/医疗、建造、游戏回合与随机事件。它们的共同模式是：**用少量“宏观状态持有者”收拢跨实体关系，再用事件把它广播给关心者**。

### 5.1 身体、器官与医疗：容器嵌套 + 事件中继 + 状态阈值

- **身体不是一个大组件，而是“容器 + 关系”**。`BodyComponent`（`Content.Shared/Body/BodyComponent.cs`）内部不是一个包含所有器官字段的类，而是由 `BodySystem`（`Content.Shared/Body/BodySystem.cs:18`）在 `ComponentInit` 时用容器系统建立名为 `BodyComponent.ContainerID` 的容器（`:36` 附近）；器官是独立实体，插入容器时 `OnBodyEntInserted`（`:52`）依次抛出 `OrganInsertedIntoEvent`、`OrganGotInsertedEvent` 并在器官组件上记 `organ.Body = ent`（`:66` 附近）；取出时对称抛出 `OrganRemovedFromEvent`、`OrganGotRemovedEvent`（`:73`）。`EnumerateOrgans<T>`（`:106`）按组件类型过滤器官。这样“器官被切断/植入/腐烂/更换”都自然落在容器与实体的增删上，不需要给身体结构写特例。
- **事件中继（Relay）**。呼吸系统 `RespiratorSystem`（`Content.Server/Body/Systems/RespiratorSystem.cs:31`）在初始化时订阅 `BodyComponent` 上的 `InhaledGasEvent`、`ExhaledGasEvent`、`CanMetabolizeGasEvent`、`SuffocationEvent`、`StopSuffocatingEvent`，处理器直接绑到 `_body.RelayEvent`（`:56` 到 `:61`）；事件到达 `BodyComponent` 后被转发为 `BodyRelayedEvent<T>` 抛给各器官（同时带原事件），于是 `LungComponent` 只需订阅 `BodyRelayedEvent<InhaledGasEvent>`（`:63`）。`RespiratorSystem` 还声明 `UpdatesAfter(typeof(MetabolizerSystem))`（`:52`），保证先代谢旧试剂再吸入新气体，体现了系统顺序声明在生理链路里的实际用途。
- **代谢与化学**。`MetabolizerSystem`（`Content.Shared/Metabolism/MetabolizerSystem.cs:25`）按 `MetabolizerComponent` 的器官/阶段原型（`MetabolismStagePrototype`，如 `Respiration`、`Bloodstream`）每 `AdjustedUpdateInterval` 执行一次：对每个溶液取可代谢试剂，每轮最多处理 `MaxReagentsProcessable` 个试剂（`:157`），按试剂原型 `metabolisms` 里对应阶段的效果列表调用 `SharedEntityEffectsSystem.ApplyEffect`（`:261` 到 `:268`）。`ReagentPrototype` 的 YAML 见 `Resources/Prototypes/Reagents/medicine.yml:1` 起（如 `Dylovene` 的 `HealthChange`、`Jitter`、`Vomit` 等效果各自可带 `conditions`）。
- **数据驱动的效果与条件**。`SharedEntityEffectsSystem`（`Content.Shared/EntityEffects/SharedEntityEffectsSystem.cs:16`）提供 `TryApplyEffect`（`:113`）：先检查 `MinScale` 与 `Probability`（用 `SharedRandomExtensions.PredictedProb` 以实体网络 ID 与 tick 作为预测随机种子，见 `:127` 附近注释“TODO 待真正的随机预测”），再调用效果对象；`EntityCondition` 条件（`Content.Shared/EntityConditions/`：`ReagentCondition`、`Temperature`、`Tags`、`Body` 等）作为可组合原型实现“只有试剂浓度>20 才呕吐”等规则。**化学与医疗因此几乎没有为每个试剂写 C# 类，而是“试剂原型 + 效果组件 + 条件组件”的组合**。
- **伤害事件管线**。所有伤害都经由 `DamageableSystem.ChangeDamage`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:120`）：
  1. 解析 `DamageableComponent`（`Content.Shared/Damage/Components/DamageableComponent.cs:23`：`DamageSpecifier Damage`（`:44`）、按组汇总 `DamagePerGroup`（`:55`）、`TotalDamage`（`:62`）、`DamageModifierSetId`）；
  2. 抛 `BeforeDamageChangedEvent`（`Content.Shared/Damage/Systems/DamageableSystem.API.cs:137` 到 `:138`），任何系统（如 `SharedGodmodeSystem`、护甲）可 `Cancelled=true`；
  3. 若未忽略抗性，应用 `DamageSpecifier.ApplyModifierSet(damage, modifierSet)`（`:147`）并抛 `DamageModifyEvent`（`:158` 附近，一种 `IInventoryRelayEvent`，会沿穿戴槽位中继给护甲）；
  4. 应用全局调试修正系数后抛 `DamageDealtEvent`（`:162` 到 `:163`）；
  5. `DamageableSystem.Events.cs:219` 的 `OnDamageDealt` 订阅读取 `InjurableComponent` 上的事件，把伤害按 `SupportsType(DamageContainer, type)` 过滤（`:227` 附近）、对每种类型取 `Max(0, old+value)` 写入 `DamageDict`，再调用 `OnEntityDamageChanged`（`DamageableSystem.cs:48`）：重算分组与总量、`Dirty(ent)`、更新外观数据、最后抛 `DamageChangedEvent`（`:85`，`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307` 已标 `[Obsolete]`，注释说将被按伤害模型细分的事件取代）。
  6. 下游联动：`MobThresholdSystem` 订阅 `DamageChangedEvent`（`Content.Shared/Mobs/Systems/MobThresholdSystem.cs:410` 的 `OnDamaged`）→ `CheckThresholds`（`:336`）比较阈值字典 → 调用 `MobStateSystem` 切换 `MobState` 并抛 `MobStateChangedEvent`；`SlowOnDamageSystem`、`DamagePopupSystem`、`DamageExamineSystem`、`DoAfter` 各自订阅同一事件或 `DamageDealtEvent` 做减速、飘字、检查描述与打断动作。**“造成伤害”和“伤害意味着什么”被事件彻底切开**：近战、子弹、爆炸、辐射、试剂只调用 `ChangeDamage`，不必知道血量阈值或 UI。
  7. 网络同步：`DamageableGetState`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:189`）在服务器侧直接传引用、客户端侧克隆（`_netMan.IsServer ? ent.Comp.Damage : ent.Comp.Damage.Clone()`），`DamageableHandleState`（`:198`）把新状态与本地做差得到 `delta`，非空才覆盖并调用 `OnEntityDamageChanged(ent, delta)`，从而在客户端正确触发预测中断与表现更新。

### 5.2 化学溶液：按试剂索引的反应图与“修改即重算”

- `Solution`（`Content.Shared/Chemistry/Components/Solution.cs:17`）用 `List<ReagentQuantity> Contents`（`:22`）而非字典存试剂，注释说明“列表增删更快，只是 contains 检查稍慢”；`Volume`、`MaxVolume`（`:39`）、`Temperature`（`:59`，默认 293.15K）、`CanReact`、热容缓存 `_heatCapacity` 与 `_heatCapacityDirty`（`:80` 附近）——热容最多每 `HeatCapacityUpdateInterval = 15` 次修改重算一次（`:107` 的 `CheckRecalculateHeatCapacity`），用少量漂移换热循环里的省算。
- `SharedSolutionContainerSystem`（`Content.Shared/Chemistry/EntitySystems/SharedSolutionContainerSystem.cs:66`）以 `SolutionComponent` 实体为溶液容器（溶液本身是独立实体，可被装进物品/器官）；所有修改最终调用 `UpdateChemicals`（`:403`）：若 `CanReact` 先 `ChemicalReactionSystem.FullyReactSolution`（`Content.Shared/Chemistry/Reaction/ChemicalReactionSystem.cs:273`），再处理溢出（`SolutionOverflowEvent`）、向溶液持有者抛 `SolutionChangedEvent`、`Dirty(solution)`，非状态应用期再更新外观。
- `ChemicalReactionSystem` 初始化时从原型构建两张冻结字典：`_reactionsSingle` 按单个反应物索引、`_reactions` 按反应物对索引（`ChemicalReactionSystem.cs:38`、`:43`，`:67`/`:78` 转 `FrozenDictionary`），使“混合 10 种液体”的反应查找代价与反应总数无关；`CanReact`（`:98`）检查反应物、温度区间（`minTemp`/`maxTemp`）、混合器类别（`requiredMixerCategories`，见 `Resources/Prototypes/Recipes/Reactions/cleaning.yml:16` 的 `Stir`）。反应原型是纯 YAML：`Resources/Prototypes/Recipes/Reactions/` 下 `biological.yml`、`medicine.yml`、`cleaning.yml` 等（示例 `Resources/Prototypes/Recipes/Reactions/cleaning.yml:1` 的 `Bleach`：`TableSalt 2 + SpaceCleaner 2 + SodiumHydroxide 1 → Bleach 5`）。
- 试剂对实体发生作用走 `ReactiveSystem`（`Content.Shared/Chemistry/ReactiveSystem.cs:10`）的 `DoEntityReaction`（`:14`）：遍历溶液内容抛 `ReactionEntityEvent`（`:31`、`:43`），带 `ReactionMethod`（`Touch/Injection/Ingestion`）；`SharedEntityEffectsSystem.OnReactive`（`SharedEntityEffectsSystem.cs:25` 起）根据 `ReactiveComponent` 的 `ReactiveGroups`/`Reactions` 匹配后批量 `ApplyEffects`。这使“把酸泼到门上”“把药注射进人”等交互只需调用一次事件，不用药剂系统知道门和人类的内部结构。

### 5.3 建造图：以原型描述的有向状态图

`ConstructionGraphPrototype`（`Content.Shared/Construction/Prototypes/ConstructionGraphPrototype.cs:8`）把“从材料到成品”的中间步骤建模为节点（`ConstructionGraphNode`，含名称、实体原型、动作步骤、条件）与边（`ConstructionGraphEdge`，含 `Steps`、`Conditions`）；反序列化钩子 `AfterDeserialization` 校验起点与节点名（`:34` 到 `:52`），并惰性缓存任意起终点的路径：`Path`（`:75`）用 BFS 预计算每个起点的前驱表 `Dictionary<ConstructionGraphNode, ConstructionGraphNode?>`，找到后反向回溯并把结果存入 `_paths`。节点上的动作（`IGraphAction`）与条件（`IGraphCondition`）同样是可序列化组件（如 `AnchorableSystem`、`TileNotBlocked`、`AgainstWall`），由 `ConstructionSystem` 的多个分部处理客户端与服务端交互。**“新建筑/新物品”于是主要变成 YAML 建造图 + 实体原型的数据编写**。

### 5.4 回合与站点事件：规则即实体

- 回合状态机在 `ServerGameTicker` 中：`RunLevel = GameRunLevel.InRound`（`Content.Server/GameTicking/ServerGameTicker.RoundFlow.cs:398`）、`PostRound`（`:451`）、`PreRoundLobby`（`:630`），`UpdateRoundFlow`（`:729`）处理自动重启计时。游戏模式/规则（`Content.Server/GameTicking/Rules/` 下 20 余个 `*RuleSystem`，如 `DynamicRuleSystem`、`SecretRuleSystem`、`ServerTraitorRuleSystem`）以实体组件形式挂载并在回合中运行，可被运行时加入或移除——同一套“规则实体”机制也用于随机站点事件。
- 站点事件调度 `EventManagerSystem`（`Content.Server/StationEvents/EventManagerSystem.cs:18`）：初始化时从所有带 `StationEventComponent` 的实体原型构建 `AllEventCache`，原型重载时刷新；`ListLimitedEvents` 按玩家人数（`:113` 起）与时间过滤并计算 `playerCount` 因子，把各事件权重与概率相乘后归一化；`FindEvent` 用 `_random.NextDouble(0, events.Weight)`（`:221`）轮盘赌选一个；`MaxOccurrences`（`:327`）与冷却等限制在候选列表阶段剔除。事件本体是 `Content.Server/StationEvents/Events/` 下的 `*Rule`（如 `GasLeakRule`、`PowerGridCheckRule`、`MeteorSwarmSystem`），复用规则实体与实体表（`EntityTableSystem`）生成内容。
- 爆炸系统（`Content.Server/Explosion/EntitySystems/ExplosionSystem.cs:36`）是宏观耦合的典型：先 PvsOverride 让视觉/爆炸对附近玩家可见，逐 tick 推进瓦片洪泛（`ExplosionGridTileFlood`/`ExplosionSpaceTileFlood`），对受影响实体调用 `_damageableSystem.ChangeDamage((entity, damageable), damage)`（`ExplosionSystem.Processing.cs:460`），并可在处理期间暂停 `NodeGroupSystem` 与寻路更新（`SleepNodeSys`）以免刚被炸毁的图结构被反复重建——这是“**大范围破坏期间临时关闭派生系统重建，结束后统一收敛**”的批处理思路。

## 6. 关键数据模型与数据结构

### 6.1 表 1：Archetype 与组件/事件索引（引擎核心）

| 结构/字段 | 类型 | 语义 | 布局/容器选择 |
|---|---|---|---|
| `Archetype.Mask` | `ulong[]` | 以 `CompIdx.Value` 为位的组件集合 | 位图，按需增长；配合 `ArchetypeMaskComparer` 做字典键（`Archetype.cs:16`、`:79`） |
| `Archetype.Components` | `CompIdx[]` | 原型内组件按索引升序 | 从 Mask 用 `BitOperations.TrailingZeroCount` 一次展开（`Archetype.cs:21`、`:37` 起） |
| `Archetype.AddEdges/RemoveEdges` | `Dictionary<int,int>` | 增删某组件后迁移到的原型号 | 缓存迁移避免重复查找 `_archetypeLookup`（`Archetype.cs:26`） |
| `EntityManager._entArchetypes` | `JaggedArray<int>` | 实体 ID → 原型号 | 分桶锯齿数组，按 ID 直接寻址；桶 256（`EntityManager.Archetypes.cs:15`） |
| `EntityEventBus._compEventHandlersById` | `DirectedEventHandler?[]?[]` | 事件 ID → 组件索引 → 处理器 | 惰性构建的二级数组（`EntityEventBus.Directed.cs:109`） |
| `EventData.Archetypes` | `ArchetypeEventEntry[]` | 原型 → 有序事件项 | 按原型分发表下标稀疏存储，首次分发时构建（`EntityEventBus.Directed.cs:533`） |
| `ArchetypeEventEntry` | `readonly record struct(CompIdx Component, int DenseIndex, DirectedRegistration Registration)` | 一次分发所需的组件与处理器 | 值类型数组；`DenseIndex` 让密集存储组件走直接寻址（`EntityEventBus.Directed.cs:501`） |
| `EntityManager._entTraitArray` | `Dictionary<EntityUid, IComponent>[]` | 组件索引 → 组件集合 | 每组件类型一个字典；仅 MetaData/Transform 走 `SparseJaggedArray<IComponent>`（`EntityManager.Components.cs:46`、`:109`） |

### 6.2 表 2：TileAtmosphere 与 GasMixture（大气模拟）

| 字段 | 类型 | 语义 | 备注/锚点 |
|---|---|---|---|
| `TileAtmosphere.Air` | `GasMixture?` | 当前瓦片空气；null 表示完全气密封闭 | `Content.Shared/Atmos/TileAtmosphere.cs:146` |
| `TileAtmosphere.AirArchived` | `GasMixture?` | 本周期归档副本，LINDA 计算基准，保证结果与处理顺序无关 | `TileAtmosphere.cs:154`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117` 的 `Archive` 每次 `new GasMixture`，是 1/5 耗时热点 |
| `TileAtmosphere.AdjacentTiles` / `AdjacentBits` | `TileAtmosphere?[4]` / `AtmosDirection`(flags) | 四向邻格与“可流通方向”位 | `TileAtmosphere.cs` 中段；缓存气密查询结果 |
| `TileAtmosphere.ExcitedGroup` | `ExcitedGroup?` | 所属兴奋组 | `TileAtmosphere.cs:138`；`ExcitedGroup` 以 `List<TileAtmosphere>` 起步容量 100（`ExcitedGroup.cs:26`） |
| `TileAtmosphere.MonstermosInfo` | `MonstermosInfo` 结构 | 每周期 BFS 标记（`LastCycle`、`LastQueueCycle`、`MoleDelta`） | `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:38` 起 |
| `TileAtmosphere.Hotspot` | `Hotspot` 结构 | 火焰状态：`Valid/SkippedFirstProcess/Bypassing/Temperature/Volume/State` | `Content.Shared/Atmos/Hotspot.cs:8` |
| `TileAtmosphere.ThermalConductivity` / `HeatCapacity` / `Temperature` | `float` | 超导用瓦片物性；`Temperature` 不是气体温度 | `TileAtmosphere.cs` 中段 |
| `GasMixture.Moles` | `float[AdjustedNumberOfGases]` | 各气体摩尔数 | `Content.Shared/Atmos/GasMixture.cs:25`；`GasArraySerializer` 自定义 YAML 序列化 |
| `GasMixture.Volume` / `Temperature` / `Immutable` | `float` / `float`(钳制) / `bool` | 体积（升）、温度（K）、不可变（太空/地图默认大气） | `GasMixture.cs:73`（Volume）、`:31`（Temperature）、`:34`（Immutable） |
| `GridAtmosphereComponent` 的集合 | `Dictionary<Vector2i, TileAtmosphere> Tiles`、`HashSet<TileAtmosphere> ActiveTiles`、`Queue<TileAtmosphere> CurrentRunTiles` 等 | 瓦片表、活跃集合、跨帧续跑队列 | `AtmosphereSystem.Processing.cs:265` 起的 `QueueRunTiles`；`GridAtmosphereComponent` 另有 `ExcitedGroups`、`HotspotTiles`、`InvalidatedCoords` |

### 6.3 表 3：伤害与化学数据模型

| 结构/字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `DamageSpecifier.DamageDict` | `Dictionary<ProtoId<DamageTypePrototype>, FixedPoint2>` | 伤害类型 → 伤害量 | `Content.Shared/Damage/DamageSpecifier.cs:30`；定点数 `FixedPoint2`（`Shift=2`，即 0.01 精度，`Content.Shared/FixedPoint/FixedPoint2.cs:16`） |
| `DamageableComponent.Damage` | `DamageSpecifier` | 当前伤害（带 `[DataField]` 可被 YAML 初始化） | `DamageableComponent.cs:44` |
| `DamageableComponent.DamagePerGroup` | `Dictionary<ProtoId<DamageGroupPrototype>, FixedPoint2>` | 按组缓存汇总 | `DamageableComponent.cs:55` |
| `DamageableComponent.TotalDamage` | `FixedPoint2` | 总伤害缓存 | `DamageableComponent.cs:62` |
| `DamageableComponentState` | `ComponentState` | 网络状态：`Damage`、`ModifierSetId`、`Displacement` | `DamageableComponent.cs:77` |
| `Solution.Contents` | `List<ReagentQuantity>` | 试剂条目列表 | `Content.Shared/Chemistry/Components/Solution.cs:22`（选 List 而非字典的理由见 `:19` 到 `:21` 注释） |
| `Solution.Volume/MaxVolume/Temperature/CanReact` | `FixedPoint2`/`FixedPoint2`/`float`/`bool` | 当前体积、容量、温度（293.15K 默认）、是否允许反应 | `Solution.cs:26` 到 `:59` |
| `Solution._heatCapacity` / `_heatCapacityDirty` / `_heatCapacityUpdateCounter` | `float`/`bool`/`int` | 热容缓存与脏标记，每 15 次修改强制重算 | `Solution.cs:80` 附近、`:107` |
| `PowerState.NodeId` | `readonly struct(Index, Generation)` | 世代索引 ID（64 位组合键） | `Content.Server/Power/Pow3r/PowerState.cs:26`、`:30` |
| `PowerState` 的四个存储 | `GenIdStorage<Supply/Network/Load/Battery>` | O(1) 的世代数组槽位存储 | `PowerState.cs:20` 到 `:23`、`:84` 到 `:130` 注释 |

### 6.4 容器与内存布局的选型规律

通读这些核心类型，可以归纳出五条一致的选型规律：

1. **热路径用数组/位图，冷路径用字典。** 组件掩码、事件分发表、物理约束、大气 BFS 缓冲全部预分配数组；原型查找、组件名映射等启动期数据用 `FrozenDictionary`（`ComponentFactory.cs` 的 `_names`/`_types`、`ChemicalReactionSystem.cs:67`）。
2. **实体 ID 是稠密整数，就按 ID 建锯齿数组。** `EntityUid.Id` 从 1 递增，`JaggedArray<T>`/`SparseJaggedArray<T>`（Arch.LowLevel）在 O(1) 下标访问与稀疏桶之间折中（`EntityManager.Archetypes.cs:20`、`EntityManager.Components.cs:125`）。
3. **世代索引代替指针/裸 ID。** `PowerState.NodeId` 与 `NetEntity`、`NetComponents` 都带 generation 或在删除时清理映射，避免释放后重用导致的悬空引用。
4. **结构体 + `ref` 传递热事件，类承载大对象。** 事件多为 `[ByRefEvent] readonly record struct`；组件、原型、Solution、GasMixture 是类（引用语义方便 `Dirty`/状态同步）。
5. **零分配循环用池与复用。** `ArrayPool<T>`（大气 DeltaPressure、寻路结果）、`ObjectPool<List<...>>`（物理岛屿 `MaxIslands=256`，`SharedPhysicsSystem.Island.cs:127`、`:129`）、系统内预分配数组（Monstermos 的 7 个定长数组 `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:21` 到 `:27`）、`Stopwatch` 复用（`AtmosphereSystem.Processing.cs:26`、`ExplosionSystem.Processing.cs:26`）。
## 7. 架构范式与解耦机制

### 7.1 范式配比：ECS 为骨、事件总线为神经、数据驱动为肉、代码生成为胶水

SS14 不是“纯 ECS 原教旨”项目，而是几种范式的稳定混合：

- **ECS（实体-组件-系统）**：实体是 `EntityUid` 句柄；组件是只读/可序列化数据类（`Component` 注释明确“组件是数据，最好没有方法”，`RobustToolbox/Robust.Shared/GameObjects/Component.cs:11` 到 `:15`）；系统是 `EntitySystem` 单例，通过反射自动发现（`EntitySystemManager.cs:154`）并全部经 IoC 构造。组件数据在 YAML 原型中声明，字段用 `[DataField]` 标注，可被原型覆盖与继承。
- **定向事件总线（Directed Events）+ 广播事件总线**：系统之间的“业务调用”绝大多数不是方法调用，而是“在某实体上抛事件，让拥有对应组件的系统处理”。定向事件以 `(CompIdx, EventIdx)` 索引，原型缓存分发表（`EntityEventBus.Directed.cs:533`、`:562`）。全仓库 `SubscribeLocalEvent<` 调用约 4,179 处，方法级 `[SubscribeLocalEvent]` 特性 1,464 处，可见事件驱动是内容层的主要通信方式。
- **面向对象与依赖注入**：IoC 容器（`IDependencyCollection`）负责构造管理器、系统与原型；`[Dependency]` 字段注入。值得注意的是**内容层系统之间仍大量直接互相依赖**：`Content.Server` 中形如 `[Dependency] private XxxSystem _xxx = default!;` 的字段有 2,233 个（如 `AtmosphereSystem` 注入 `NodeGroupSystem` 之外的 `EntityLookupSystem`、`SharedPhysicsSystem`、`DamageableSystem` 等，`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36` 起；`RespiratorSystem` 注入 9 个系统，`Content.Server/Body/Systems/RespiratorSystem.cs:35` 起）。这是有意的务实妥协：**“实体—组件—行为”层用事件完全解耦，而“系统—系统”层允许显式依赖，用依赖注入保证可见与可测**；真正的边界靠“系统只依赖抽象能力，不直接摸别的系统的私有状态”维持（`[Access]` 分析器进一步限制字段可被谁读写）。
- **数据驱动（YAML 原型）**：`Resources/Prototypes` 约 35 万行 YAML，11,537 个实体原型与数百种非实体原型（试剂、反应、建造图、NPC 任务域、游戏规则、伤害容器等）。同一种机制（如“造成伤害”）在 YAML 里表现为效果组件与条件组件（`Content.Shared/EntityEffects/`、`Content.Shared/EntityConditions/`），而不是每种道具一个类。
- **静态分析与源码生成**：`Robust.Analyzers` 提供 30 余个诊断分析器（`RobustToolbox/Robust.Analyzers/`），三个 Roslyn 生成器（`Robust.Shared.CompNetworkGenerator`、`Robust.Shared.EntitySystemSubscriptionsGenerator`、`Robust.Serialization.Generator`）把“样板代码”变成编译期生成；这是本项目能在千人协作下保持 3,000 余个系统/组件不失控的关键。
- **预测/回滚（Client-side Prediction）**：Shared 系统在两端跑同一份逻辑，客户端在服务器状态到达前先行预测并在收到状态后回滚脏组件（见第 10 章）；`EntitySystem.UpdatesOutsidePrediction`（`EntitySystem.cs:83`）给必须在回填期间运行的逻辑（如渲染相关）留了逃生口。

### 7.2 “系统爆炸”的治理法则（从源码提炼的十条）

SS14 起源时系统只有几十个，如今 Server 316 + Shared 776 + Client 79 个 `EntitySystem`。把它的制度梳理成可迁移的法则：

1. **一个机制一个系统，但一个“领域”可以是一个 partial class 的多个文件。** `AtmosphereSystem` 拆为 `AtmosphereSystem.cs`、`.LINDA.cs`、`.Monstermos.cs`、`.Processing.cs`、`.Hotpipe.cs` 等 17 个 partial 文件（`Content.Server/Atmos/EntitySystems/`），共享私有字段与预算状态；`PowerNetSystem`、`DamageableSystem`、`SharedSolutionContainerSystem` 亦然。既避免了“大气一个 1 万行文件”，又避免了把领域状态拆碎到无法维护不变量。
2. **状态用组件，跨实体关系用容器或节点图，而不是新的管理类。** 身体 = 容器里的器官实体（`BodySystem.cs:36` 到 `:73`）；电网 = `NodeContainerComponent` 的 `Node` 图（`NodeContainerComponent.cs:13`）；溶液 = 独立实体 `SolutionComponent`。
3. **通信优先定向事件，优先按引用结构体，增减组件安全由引擎保证。** 抛事件时处理器顺序由 `orderType` 拓扑决定、重复订阅启动即抛错（`EntityEventBus.Directed.cs:430` 起）；需要“本 tick 内暂不派发”用 `QueueLocalEvent` 在 tick 末统一处理（`EntitySystem.cs:156`；`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`）。
4. **字段访问面显式收窄。** `[Access(typeof(SomeSystem), Other = AccessPermissions.None)]` 让组件字段只能被指定系统读写，例如 `DamageableComponent.Damage` 标注只允许 `DamageableSystem` 访问、其它系统禁止（`Content.Shared/Damage/Components/DamageableComponent.cs:40` 附近）；`AtmosphereSystem` 用 `[Access(typeof(SharedAtmosphereSystem), ...)]` 限制 `TileAtmosphere` 只能由大气系统触碰（`Content.Shared/Atmos/TileAtmosphere.cs:11`）。分析器在编译期拦截越权访问（`RobustToolbox/Robust.Shared/Analyzers/AccessAttribute.cs:53`）。
5. **逻辑放 Shared，两端差异用“同名前缀”系统覆写。** `SharedDoAfterSystem`（抽象）→ `Content.Server/DoAfter/DoAfterSystem` 几乎为空，因为逻辑全在共享基类；命名分析器强制规则：Shared 系统不得带 Side 前缀，Client/Server 若继承同名共享系统必须加 `Client`/`Server` 前缀（`RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:15` 到 `:20`）。
6. **初始化放进 `MapInitEvent`，资源分配/释放成对写在 `ComponentInit` 与 `ComponentShutdown`。** `PowerNetSystem` 在 `ComponentInit` 里向求解器分配 `Load/Supply/Battery` 槽位、在 `ComponentShutdown` 里归还（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`、`:85` 到 `:110`）；`DamageableSystem` 在 `ComponentInit` 中重算缓存（`DamageableSystem.Events.cs:161` 附近）；`BodySystem` 在 `ComponentShutdown` 关闭容器（`BodySystem.cs:44` 附近）。
7. **能写进数据就不要写代码。** 新试剂只需 YAML 写 `metabolisms` 与效果组合（`Resources/Prototypes/Reagents/medicine.yml`）；新气体反应只需 YAML + 一个 `IGasReactionEffect` 类（`Resources/Prototypes/Atmospherics/reactions.yml`）；新建筑只需建造图节点边 + 实体原型；新 NPC 只需在 `Resources/Prototypes/NPCs` 组合 `htnCompound`/操作符。`EntityTable` 原型系统（`Content.Shared/EntityTable/`，站点事件与地图生成共用）进一步把“随机掉落/随机生成列表”也数据化。
8. **顺序是声明式的，冲突在启动期暴露。** 系统级 `UpdatesAfter/UpdatesBefore`（`EntitySystemManager.cs:244` 拓扑排序）；事件级 `before/after` 与重复订阅检查（`EntityEventBus.Ordering.cs:14` 到 `:50`）；组件生命周期顺序由引擎固定（`EntityManager.LifeCycle.cs`）。
9. **源码生成替代模板代码，分析器替代 Code Review 口口相传。** `[SubscribeLocalEvent]` 自动生成 `AutoSubscriptions()`（`EntitySystemSubscriptionGenerator.cs:15` 起）；`[NetworkedComponent, AutoGenerateComponentState]` + `[AutoNetworkedField]` 生成 `ComponentState`/`DeltaState` 与 `GetState/HandleState` 订阅（`ComponentNetworkGenerator.cs`，一个 1,210 行的源码生成器）；`[AutoGenerateComponentPause]` 生成暂停恢复处理器；`[ByRefEvent]`、`[MustCallBase]`、`[Dependency]` 空值等由分析器强制。截至抓取时 `[AutoGenerateComponentState]` 已覆盖 778 个文件，成为新组件的默认写法。
10. **预算、暂停与验证是“一等公民”。** 所有大范围模拟都有 cvar 控制的毫秒/数量预算（大气 3ms、爆炸 7ms/100 格、寻路 3ms/256 请求、HTN 4ms 队列、PVS 50/200/250 实体预算）；地图与实体可暂停；CI 运行 YAML Linter、静态字段校验、单元/集成测试与基准（见 9 章、8 章与第 12 章）。

### 7.3 事件总线的“解耦边界”与代价

- **好处**：例如“门被炸开”只需门组件自己听 `Destructible`/伤害事件后删除门实体，门气密实体消失触发 `TileChangedEvent`/气密重算 → `AtmosphereSystem.OnTileChanged` 失效瓦片 → LINDA 下一周期把空气泄到太空（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:87` 附近，`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:57` 的 `ProcessRevalidate`）；电网 `NodeGroupSystem` 自动重连；寻路区块被标脏；`NPC` 因听不到门阻挡重新寻路。没有任何一方引用另一方。
- **代价**：事件链是隐式的，调试要靠 `EntitySystemManager` 的指标、HTN/节点可视化、`ToPrettyString` 与日志；事件处理器顺序若用错会引入难以复现的时序 bug，所以框架强迫显式声明并在启动期拓扑校验。另一个代价是**在热循环中“到处抛事件”会放大成本**，因此作者把“全量遍历”保留给查询型系统，把事件用于离散变化点（伤害、组件增删、地图瓦片变更、电力状态变化），并在 `UpdateApcPowerReceiver` 上留了“别每 tick 全量查询”的 TODO（`Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` 附近）。

## 8. 性能优化、并发与 GPU

### 8.1 可观测性先行：Prometheus 指标与剖析

项目把性能目标直接写进代码 instrumentation：

- `EntitySystemManager` 定义直方图 `robust_entity_systems_update_usage`，按系统名打标签（`EntitySystemManager.cs:52` 附近），每个系统每 tick 的耗时在 `MetricsEnabled` 时被记录（`:333`、`:353`）；`SharedEntityManager.TickUpdate` 还把一次 tick 拆成 `EntitySystems`、`EntityEventBus`、`QueuedDeletion`、`ComponentCull` 四段直方图（`EntityManager.cs:272` 到 `:298`）。
- `SharedPhysicsSystem` 有控制器前后求解耗时直方图（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:25` 到 `:43`）；`BaseServer` 有 `TickUsage` 标签计时器覆盖 PreEngine/NetworkedCVar/Timers/AsyncTasks/PostEngine/GameState/EntityNet（`BaseServer.cs:726` 到 `:765`）；`GameLoop` 有帧时间直方图 `robust_game_loop_frametime`；`PvsSystem` 用 `EventSource` “Robust.Pvs” 记录每个玩家序列化窗口（`ServerGameStateManager.cs:72` 起）；`NPCSystem` 用 `npc_active_count` 仪表；`Content.Server/GameTicking` 记录回合数与时长。
- 调试工具：`Content.Benchmarks`（BenchmarkDotNet）包含 `ComponentQueryBenchmark`、`PvsBenchmark`（参数 `PlayerCount = 1, 8, 80`）、`DeltaPressureBenchmark`、`GasReactionBenchmark`、`DynamicTreeBenchmark`、`MapLoadBenchmark`、`SpawnEquipDeleteBenchmark` 等，直接以真实地图（`Maps/saltern.yml`、`Maps/box.yml`）起服跑基准（`Content.Benchmarks/PvsBenchmark.cs` 的 `Setup`）。

### 8.2 并发：只并行“无共享写”的纯计算段

全仓库需要并发的地方都通过 `IParallelManager`（Robust.Shared.Threading）封装，内容层仅有 8 个文件注入它（大气、电力求解、寻路、气体覆盖层、Biome 等），说明**并行是例外而非常态**。几处代表性做法：

- **大气 DeltaPressure 批处理**（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:472` 到 `:530`；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.DeltaPressure.cs:46` 起）：按 10 实体一批、每轮最多 1000 实体提交 `_parallel.ProcessNow(job, toProcess)`；任务内部先用 `ArrayPool` 租借连续数组收集每个实体四向邻格压力，再用 `TensorPrimitives` SIMD 横向比较成对方向压力，计算与写回分离，发现非法实体只入 `ConcurrentQueue` 延后移除。作者注释解释：“不能在并行处理时修改列表，否则会与其它线程上的工作产生竞态；否则会像核弹一样把 GC 炸掉”。
- **电力分层并行**（`BatteryRampPegSolver.cs:37` 到 `:70`）：按网络高度分层，层内互不依赖才并行；注释承认各层规模极不均衡（绝大多数是叶子网络），并留 TODO 决定是否对顶层大网络改为串行或按层规模判定。
- **寻路并行**（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100` 到 `:150`）：每 tick 对最多 256 个请求 `Parallel.For`，共享 `Stopwatch` 作为软截止（`PathTime=3ms`），逐个结果回单线程清理队列，结果数组用 `ArrayPool`；超时请求保留到下 tick。
- **PVS 序列化与离开检测并行**：`PvsSystem` 持有 `IParallelManager` 并维护 `PvsThreadResources` 对象池（按并行度 ×2 预热，`PvsSystem.cs:233` 附近 `ResetParallelism`），`PvsLeaveJob` 等作为 `IParallelRobustJob` 执行（`PvsSystem.cs:84` 到 `:88`）。
- **物理求解的岛屿结构**：`SharedPhysicsSystem.Island.cs` 有 `MaxIslands = 256` 的 `ObjectPool<List<Entity<PhysicsComponent, TransformComponent>>>`（`:127` 到 `:130`），约束求解按岛屿批量处理；注释引用 Box2D 关于缓存局部性的说明（约束线性迭代、位置/速度放在紧凑临时数组）——不过该文件未见自行创建线程，并行度主要来自 `IParallelManager` 的物理/大气作业。

### 8.3 数据布局与零分配技巧

- **组件存储**：`Dictionary<EntityUid, IComponent>` 虽不是列式存储，但 `EntityQuery<T>` 缓存了字典引用避免每帧按类型查数组（`EntityManager.Components.cs:2086` 起）；热点组件 `MetaData/Transform` 用 `SparseJaggedArray` 按 `uid.Id` 直接寻址（`DenseComponent.cs`、`EntityManager.Components.cs:125`）。
- **原型分发与 `FrozenDictionary`**：事件分发表按原型缓存（`EntityEventBus.Directed.cs:533`），组件/原型名映射启动后冻结（`ComponentFactory.cs:513` 附近的 `ToFrozenDictionary`）。
- **生成计划（EntitySpawnPlan）**：`EntityPrototype.GetLoadPlan`（`EntityPrototype.cs:255`）缓存 `EntitySpawnPlan`，把原型的组件注册表预编译成“组件数组 + 每个组件的序列化数据 + 目标原型链”，使 `LoadEntityFromPlan`（`:320`）在批量生成（地图加载、爆炸碎片、NPC 生成）时无需逐字段解析 YAML。
- **对象复用**：`ArrayPool`、`ObjectPool`、系统字段复用的 `List/HashSet/Queue`（如 `AtmosphereSystem` 的 `_entSet`、`_currentRunAtmosphere`；`PvsSystem` 的 `_toAck` 等），以及 `Stopwatch.Restart` 复用。
- **SIMD**：`System.Numerics.Tensors` 的 `TensorPrimitives.Multiply/Sum` 用于气体摩尔质量/比热/燃料掩码（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Gases.cs:37` 到 `:80`）与 `GasMixture.TotalMoles`（`Content.Shared/Atmos/GasMixture.cs:43` 附近）；`GetBulkTileAtmospherePressures` 批量算压差（`AtmosphereSystem.DeltaPressure.cs`）。
- **避免每 tick 全量计算**：`MetaDataComponent.PauseTime`/`EntityPaused` 让暂停实体被查询跳过；`AutoGenerateComponentPause` 自动平移计时器避免“暂停时仍计时”的特殊判断；`ActiveNPCComponent`/`ActiveDoAfterComponent` 作为活跃集合标记；`MapComponent.MapPaused` 整图暂停（`SharedMapSystem.Pause.cs:20`）；`Dirty` 标记 + `LastModifiedTick` 让网络只同步改动组件（`EntityManager.cs:419` 到 `:462`）。
- **GPU**：本仓库不使用 GPU 做模拟计算；GPU 只用于客户端渲染（内容侧 `.swsl` 着色器 48 个与 `Robust.Client` 渲染后端）。因此“GPU 计算”在本项目不适用，可借鉴的只是其“渲染与模拟分离”：服务器不渲染，客户端只把 PVS 收到的状态插值渲染。

### 8.4 预算与上限一览（真实 cvar 值）

| 子系统 | 预算/上限参数 | 默认值 | 锚点 |
|---|---|---|---|
| 主循环 | `max tickrate` / `MaxQueuedTicks` | 30 TPS / 5 tick | `CVars.cs:368`、`GameLoop.cs:91` |
| 物理 | `physics.target_minimum_tickrate` | 60（每 tick 2 子步） | `CVars.cs:1513`、`SharedPhysicsSystem.cs:150` 到 `:155` |
| 大气 | `atmos.tickrate` / `atmos.max_process_time` / 滞后检查步长 | 15 TPS / 3 ms / 每 30 瓦片 | `CCVars.Atmos.cs:129`、`:123`；`AtmosphereSystem.Processing.cs:24` |
| 大气 Monstermos | `MonstermosTileLimit` / `MonstermosHardTileLimit` | 200 / 2000 瓦片 | `Atmospherics.cs:221`、`:216` |
| 大气兴奋组 | `ExcitedGroupBreakdownCycles` / 最小悬挂量 | 4 周期 / 10% 标准格摩尔 | `Atmospherics.cs:204`、`:154` |
| 爆炸 | `tiles_per_tick` / `max_tick_time` / `single_tick_area_limit` / `max_area` / `max_iterations` | 100 / 7 ms / 400 / π·256² / 500 | `CCVars.Explosion.cs:15`、`:68`、`:100`、`:47`、`:57` |
| 寻路 | 每 tick 请求上限 / 时间上限 | 256 / 3 ms | `Content.Server/NPC/Pathfinding/PathfindingSystem.cs:78`、`:71` |
| HTN | 队列时间片 / 单 Job 上限 / 每 tick NPC 上限 / 规划冷却 | 4 ms / 20 ms / 128 / 0.45 s | `Content.Server/NPC/HTN/HTNSystem.cs:26`、`HTNPlanJob.cs:31`、`CCVars.NPC.cs:8`、`Content.Server/NPC/HTN/HTNComponent.cs:33` |
| PVS | 视野边长 / 优先视野 / 新实体预算 / 重入预算 / 未确认重入上限 / 压缩等级 / 强制 Ack | 25 / 32.5 / 50 / 200 / 250 / ZSTD 3 / 60 tick | `CVars.cs:288`、`:301`、`:316`、`:324`、`:336`、`:348`、`:307` |
| 物理岛屿池 | `MaxIslands` | 256 | `SharedPhysicsSystem.Island.cs:127` |

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 YAML 原型：加载、继承、校验、热重载

- **加载**：`PrototypeManager.LoadDirectory`（`RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.YamlLoad.cs:103`）遍历资源目录中的 `.yml`，用 YAML 解析为 DataNode 树，再按 `[Prototype]` 标注的类型反序列化；每个原型种类可以有独立的继承图（`kindData.Inheritance`，`:446`、`:552`），实体原型的继承图是多根（`IInheritingPrototype`，字段 `Parents`，见 `EntityPrototype.cs:145`），支持 `abstract: true` 的抽象父原型。
- **实体原型字段**：`EntityPrototype`（`EntityPrototype.cs:26`）包含 `ID`、`SetName/SetDesc/SetSuffix`（本地化前的原始键）、`Abstract`、`Parents`、`Components`（`ComponentRegistry`，`:157`）、`Categories`、`PlacementProperties`、`MapSavable`、`HideSpawnMenu` 等。构造函数默认给每个实体塞入 `Transform` 与 `MetaData` 两个组件（`:162`、`:164`）；`ComponentRegistry` 继承 `Dictionary<string, ComponentRegistryEntry>` 并实现 `IEntityLoadContext`（`:484`），因此它既能当原型组件表，又能当地图存档里对某实体的组件覆写上下文。YAML 示例：`Resources/Prototypes/Entities/Objects/Tools/crowbars.yml` 定义抽象父原型 `BaseCrowbar`（含 `Tag`、`MeleeWeapon`、`Tool`、`PhysicalComposition`、`Sprite`、`Clothing`、`Item`），再派生出 `Crowbar`/`CrowbarRed`/`CrowbarGreen` 等，子原型只写出差异字段（如颜色层、存储贴图），继承与字段覆盖由 `[DataField]`+`[AlwaysPushInheritance]`/`[NeverPushInheritance]` 控制。
- **序列化注解体系**：`[DataDefinition]`、`[DataField("name")]`、`[IncludeDataField]`、`[IdDataField]`、自定义 `ITypeSerializer`（如 `ProtoId<T>`、`EntProtoId`、`TimeOffsetSerializer`、`GasArraySerializer`），以及 `ISerializationHooks.AfterDeserialization` 做校验/缓存（如 `ConstructionGraphPrototype` 校验起点、`Solution` 校验）。`Robust.Serialization.Generator` 在编译期为 `[DataDefinition]` 类型生成快速 Copy/Equals/序列化代码（`RobustToolbox/Robust.Serialization.Generator/`），`EntitySpawnPlan` 的 `Generated` 数据即来自这里（`EntityPrototype.cs:370` 的 `serManager.CopyToGenerated(...)`）。
- **校验**：`Content.YAMLLinter`（`Content.YAMLLinter/Program.cs:23`）用 `PoolManager.GetServerClient` 起真实服务端与客户端实例，对 `/Prototypes` 与 `/EnginePrototypes` 调用 `protoMan.ValidateDirectory`（`:90` 到 `:91`）收集字段/类型/引用错误，再用 `protoMan.ValidateStaticFields` 检查 C# 静态字段里的原型 ID 引用（`:104` 附近）；CI 在每次 PR 上构建 Release 后执行（`.github/workflows/yaml-linter.yml:47` 到 `:48`）。另有集成测试 `StaticFieldValidationTest` 验证静态字段校验本身（`Content.IntegrationTests/Tests/Linter/StaticFieldValidationTest.cs:16` 起），以及 `validate-mapfiles.yml`、`validate-rsis.yml` 验证地图与 `.rsi` 元数据。
- **热重载**：`PrototypeManager` 提供 `ReloadPrototypes` 并广播 `PrototypesReloadedEventArgs`（`PrototypeManager.cs:341` 到 `:391`）；系统在初始化时按需订阅并刷新缓存，例如 `DamageableSystem.OnPrototypesReloaded` 重建伤害容器缓存（`DamageableSystem.Events.cs:138` 到 `:160`）、`AtmosphereSystem.OnPrototypesReloaded` 重载贴花与气体反应（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:88` 附近）、`HTNSystem.OnPrototypeLoad` 重建任务域（`Content.Server/NPC/HTN/HTNSystem.cs:69` 起）。热重载要求所有派生缓存都监听 `PrototypesReloadedEventArgs`——这是数据驱动系统的隐性契约，漏订就会读到旧数据。

### 9.2 地图与存档：YAML 实体组 + 原型差异压缩

- **格式**：`EntitySerializer`（`RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38`）当前 `MapFormatVersion = 7`（`:43`，注释记录了 v3 按原型分组、v5 瓦片 TypeId 从 ushort 改 int、v6 增加元数据等演化），整个序列化上下文实现了 `EntityUid`、`NetEntity`、`MapId` 的自定义节点类型。序列化输出按原型分组：`EntityData` 以 YAML uid 为键存 `MappingDataNode`（`:107`），`Prototypes` 按原型 ID 分组（`:110` 附近）；`PrototypeCache`（`:102`、`:686` 起）缓存“相对于原型而言未改动字段”，避免把原型默认值写进每张地图，从而压缩存档体积并让原型调整自动影响旧地图。
- **保存/加载入口**：`MapLoaderSystem.SerializeEntitiesRecursive`（`RobustToolbox/Robust.Shared/EntitySerialization/Systems/MapLoaderSystem.Save.cs:27`）在序列化前后抛 `BeforeSerializationEvent`/`AfterSerializationEvent`（允许系统修改待存实体或拒绝保存，如 `UnsavedComponentAttribute` 标记的组件不落盘），`TrySaveEntity`、`TrySaveMap`（`:65`、`:117` 起）分别封装实体/地图写入；加载在 `MapLoaderSystem.Load.cs`/`LoadMap.cs`，读入后走 `EntityPrototype.LoadEntity` 的同一套组件反序列化路径，地图实体与网格实体通过 `MapComponent`/`MapGridComponent` 重建瓦片区块（`MapChunkSerializer.cs`）。
- **ID 迁移**：原型改名通过 `Resources/migration.yml` 映射旧实体原型 ID 到新 ID 或 `null`（删除）（文件头注释说明）。这只覆盖实体原型 ID，不覆盖组件字段级迁移；字段级迁移依赖 `[DataField]` 的旧别名/`ISerializationHooks`/自定义 TypeSerializer 容错。[推断] 从 `MapFormatVersion` 注释与 `migration.yml` 的长期追加格式看，地图格式升级与原型 ID 迁移是两套独立机制。
- **存档覆盖范围**：只保存地图/网格/实体及“被 `[DataField]` 标注且未被 `[UnsavedComponent]`/`[Access]` 标记为不可存的组件字段”；运行时缓存（如 `HTNComponent.Plan`，`Content.Server/NPC/HTN/HTNComponent.cs:24` 处有 `// TODO FULL GAME SAVE serialize this?`）、`DoAfterComponent.AwaitedDoAfters`（非 `DataField`）与各类 `System` 的内存状态不落盘。持久化的玩家数据、封禁、偏好等走 `Content.Server.Database`（EF Core，SQLite/Postgres 双模型：`ModelSqlite.cs`、`ModelPostgres.cs`、`Migrations/`）。
- **回放**：`IReplayRecordingManager.RecordServerMessage`（`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`）在 `EntitySystem.RaiseNetworkEvent(..., recordReplay)`（`EntitySystem.cs:196`）与 `ServerEntityManager.SendSystemNetworkMessage`（`ServerEntityManager.cs:204`）处记录服务器发出的系统消息；`Content.Replay` 提供回放播放客户端。回放记录的是“网络消息流 + 初始状态”，不是确定性重算——与 lockstep 方案不同。

### 9.3 网络同步与序列化

- **状态同步**：服务器每 tick 末把游戏状态以 `MsgState` 发送（`ServerGameStateManager.cs:36` 起注册消息），内部是自研 `NetSerializer`（`Robust.Shared/Serialization` + `NetSerializer` 包）序列化后的字节流，并用 `net.pvs_compress_level=3` 的 ZSTD 压缩；客户端以 `MsgStateAck` 确认，滞后超过 `net.force_ack_threshold=60` tick 时服务器改为可靠发送并强制推进 Ack（`CVars.cs:307` 的量级，详见 `PvsSystem.Ack.cs`）。
- **组件状态**：有两种写法——手写 `ComponentGetState`/`ComponentHandleState` 处理器并用 `ComponentState`/`IComponentDelta` 表示（如 `DamageableComponentState`、`DoAfterComponentState`、`MapGridComponentState`/`DeltaState`）；或写 `[NetworkedComponent, AutoGenerateComponentState]` + `[AutoNetworkedField]` 让生成器产出 `Xxx_AutoState`/`Xxx_AutoDeltaState`。`ComponentNetworkGenerator`（`RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs:15`）支持字段级增量（`fieldDeltas`、`excludeReplays`），并在源码注释承认“这不是增量生成器，以后会修”（文件头 `:12` 的 `// Yes dude I know this source generator isn't incremental, I'll fix it eventually.`）。`ComponentFactory.RegisterNetworkedFields`（`ComponentFactory.cs:196`）另支持最多 32 个字段的位标志增量，`PhysicsComponent` 即用它注册 12 个网络字段（`SharedPhysicsSystem.cs:80` 到 `:96`）。
- **同步粒度**：`Component.NetSyncEnabled` 与 `[DataField("netsync")]`（`Component.cs:29` 到 `:36`）允许原型关闭某组件同步（`BatteryComponent` 注释建议每 tick 变化的电池关闭 netsync 以防每 tick 同步并说明会失去预测，见 `Content.Shared/Power/Components/BatteryComponent.cs:12` 到 `:22`）；`SendOnlyToOwner`/`SessionSpecific` 支持仅发给特定会话（`Component.cs:62` 到 `:66`）。

### 9.4 Mod 与内容包

- 引擎 `ModLoader`（`RobustToolbox/Robust.Shared/ContentPack/ModLoader.cs:21`）按 `ModUpdateLevel` 在 `BaseServer.Update`/`FrameUpdate` 的 PreEngine/PostEngine/FramePreEngine/FramePostEngine 等时机回调 mod 代码（`BaseServer.cs:735` 到 `:781`），并加载内容程序集与资源包；SS14 的 `Content.*` 本身就是引擎加载的“content pack”（`README.md`：防止 fork RobustToolbox，所以用 content pack 的形式加载）。
- 内容层通过 `EntryPoint` 的 `TestingCallbacks`、`ServerModuleTestingCallbacks`（`Content.Server/IoC/ServerModuleTestingCallbacks.cs`）与 `Content.Packaging`（`ClientPackaging.cs`/`ServerPackaging.cs` 生成发布包）支持测试与分发；`Resources/IgnoredPrototypes/` 文件列出要被排除的原型目录，由 `Content.Shared/Entry/EntryPoint.cs:49` 的 `IgnorePrototypes()` 读取。
- 稳定性约定：**引擎 API 与内容 API 都不承诺稳定**——仓库里大量 `[Obsolete]` 与迁移注释（如 `EntitySystem.Get<T>()` 标 `[Obsolete("Either use a dependency...")]`，`EntitySystem.cs` 末尾；`DamageChangedEvent` 被标 `[Obsolete]`，`DamageableSystem.Events.cs:307`），插件/Mod 需跟随主干编译。官方文档站与 `CONTRIBUTING.md` 强调贡献走 PR 与 codebase conventions，而不是对外 API 版本化。

## 10. 表现层与交互/网络

### 10.1 输入与交互的预测化路径

- 客户端输入被编码为输入命令，`ClientGameStateManager` 把命令放入 `_pendingInputs` 队列（`ClientGameStateManager.cs:41`、`:307`），预测期间按 `Tick <= CurTick` 逐条回放；服务器端 `ServerEntityManager` 注册 `MsgInputCmds` 并为每个会话维护按 tick 排序的输入队列，把早到的输入排到 `LastScheduledInputTick` 之后执行（`ServerEntityManager.cs:270` 到 `:305`、`:438` 到 `:454` 的 `InputQueueResult`），并支持冗余输入（`net.input_redundant` 默认 true，`CVars.cs`）抵抗丢包。
- 输入处理器绑定在 `SharedInteractionSystem.Initialize` 中：`CommandBinds.Builder.Bind(EngineKeyFunctions.Use, new PointerInputCmdHandler(HandleUseInteraction))`（`SharedInteractionSystem.cs:112` 到 `:121` 附近）。交互判定（距离、遮挡、手部物品）、`DoAfter` 启动、投掷、拖拽等都在 Shared 中实现，客户端因此可以立即给出反馈，服务器权威结果到达后回滚不一致的部分。

### 10.2 客户端预测与回滚（Client-side Prediction）

预测开关 `net.predict` 默认开启（`CVars.cs:219`，客户端专用 cvar）。核心逻辑在 `ClientGameStateManager`：

1. **预测目标 tick**：每帧（tick 后）计算 `predictionTarget = LastProcessedTick + TargetBufferSize + lagTickCount + PredictTickBias`（`ClientGameStateManager.cs:612` 到 `:615`），其中 `lagTickCount = ceil(TickRate * ping / TimeScale)`，`ping` 取网络往返一半并叠 `PredictLagBias`。`TargetBufferSize = MinBufferSize + BufferSize` 由插值设置决定（`GameStateProcessor.cs:42` 到 `:45`）。
2. **重放**：若 `IsPredictionEnabled`，先置 `PredictionNeedsResetting = true` 并调用 `PredictTicks(predictionTarget)`（`:618` 到 `:620`、`:637`）：在 `_timing.StartPastPredictionArea()` 作用域内，`CurTick` 从上一 tick 循环推进到目标 tick，每个 tick 先应用到期的输入命令与系统网络消息，再 `_entitySystemManager.TickUpdate(TickPeriod, noPredictions: false)`、`ProcessEventQueue()`、`ProcessQueueudDeletions()`（`:637` 到 `:700`）。`ClientGameTiming.InPrediction => !ApplyingState && CurTick > LastRealTick`（`ClientGameTiming.cs:13`）让系统能区分“预测中的未来 tick”与“应用服务器状态的过去 tick”。
3. **主 tick 更新**：预测循环之后，主循环用自己的 `_entities.TickUpdate(...)` 更新当前帧（`:626`），若预测关闭则 `noPredictions: true`，此时 `EntitySystemManager.TickUpdate` 会跳过所有 `UpdatesOutsidePrediction=false` 的系统（`EntitySystemManager.cs:329` 附近）。
4. **回滚（ResetPredictedEntities）**：服务器状态到达时 `ApplyGameState` 先对每个待应用状态调用 `ResetPredictedEntities()`（`ClientGameStateManager.cs:490` 到 `:500`、方法 `:704`）：
   - 先 `TransformSystem.Reset()`（注释自嘲“This is terrible, and I hate it. This also needs to run even when prediction is disabled.”）；
   - 删除所有预测生成的实体（带 `PredictedSpawnComponent` 的查询结果）（`:718` 到 `:730`）；
   - 遍历 `ClientDirtySystem.DirtyEntities`：读取该实体上一次服务器状态（`_processor.TryGetLastServerStates`）；把服务器状态下不存在的预测新增组件移除；对“客户端修改过（`LastModifiedTick > LastRealTick`）”的组件用 `ComponentHandleState` 填回服务器状态并复位 `LastModifiedTick`；把服务器状态下存在但客户端预测删除的组件重新补回（`:733` 到 `:840` 附近）；
   - 例外是在 PVS 外被弄脏的组件通过 `_detachedDirtyComponents` 记录，等实体重新进入视野时再发状态（`:797` 到 `:804`）。
5. **应用状态**：`ApplyGameState(curState, nextState)`（`:435` 到 `:560`）按状态缓冲区计算一次应用几个状态（`StateBufferMergeThreshold` 防抖动），应用前更新 `LastProcessedTick/CurTick`，对 `FromSequence == 0` 的全量状态做 `PartialStateReset`，随后调用 `ApplyGameState` 将状态写入实体与组件（`ComponentHandleState`），最后 `MergeImplicitData()` 处理插值。缺失元数据时请求全量状态（`RequestFullState`，带 1 秒冷却，`PvsSystem.cs:49`）。

这套预测不记录输入历史也不回滚物理世界，而是“**在实体/组件层面保留上一份服务器快照，每 tick 从头重放未确认输入，被服务器状态覆盖的组件由 `ComponentHandleState` 恢复**”。代价是每个可预测组件的状态必须可完整序列化且 `HandleState` 要幂等；收益是几乎全游戏的交互都能零延迟反馈，且不需要为每种动作编写专用预测逻辑。

### 10.3 PVS：按玩家视野裁切实体与分帧预算

- **视野与优先级**：`net.pvs_range=25`（`CVars.cs:288`）是“以客户端视点为中心的正方形边长（世界单位，瓦片 1 单位）”，`net.pvs_priority_range=32.5`（`:301`）给 `MetaDataFlags.PvsPriority` 实体（灯、遮挡器等）更大可见范围，避免玩家移动时明显 pop-in。`net.pv` 总开关 `NetPVS` 关闭时整图发送（`PvsSystem.CullingEnabled`，`PvsSystem.cs:61`）。
- **分块与脏缓冲**：PVS 以 `ChunkEntitySystem.ChunkSize = MapGridComponent.DefaultChunkSize = 16`（`RobustToolbox/Robust.Shared/GameStates/ChunkEntitySystem.cs:29`、`PvsSystem.Chunks.cs:22`）划分可见区块，`PvsSystem` 维护 `Dictionary<PvsChunkLocation, PvsChunk> _chunks` 与脏/净区块列表（`PvsSystem.Chunks.cs:24` 到 `:31`），按玩家位置收集可见区块并在区块脏时重建其包含的实体列表（`UpdateDirtyChunks`，`:44`）。实体脏变更用长度为 20 的环形缓冲（`DirtyBufferSize = 20`，`PvsSystem.cs:47`；`PvsSystem.Dirty.cs:21` 到 `:31`）按 tick 记录 `_addEntities`/`_dirtyEntities`，新实体从 tick 0 的状态生成；客户端确认的 tick 超过 20 就退化为“全当新实体发送”（`PvsSystem.cs:50` 注释警告高延迟客户端会因此压垮预算）。
- **发送预算**：`net.pvs_budget=50` 限制单次状态中“新进入实体”数量，`net.pvs_enter_budget=200` 限制“重新进入视野”的数量，`net.pvs_unacked_enter_budget=250` 限制高延迟客户端未确认的重入实体总量（`CVars.cs:316`、`:324`、`:336` 的注释解释：防止一次列车式爆发让每个未确认状态都重复携带全部新实体）。客户端侧还有 `NetPVSEntityExitBudget=75` 控制每 tick 处理离开实体数量。
- **每 tick 游戏状态流程**：`BaseServer.Update` 末尾调用 `_stateManager.SendGameStateUpdate()`（`BaseServer.cs:764`）→ `ServerGameStateManager.SendGameStateUpdate`（`ServerGameStateManager.cs:65`）筛出 `SessionStatus.InGame` 玩家并调用 `_pvs.SendGameStates(players)`（`:68`）→ `PvsSystem.SendGameStates`（`PvsSystem.cs:202`）：`ProcessDisconnections` → `CacheSessionData` → `BeforeSerializeStates`（更新脏区块与可见集）→ `SerializeStates`（每玩家并行序列化）→ 发送 → `AfterSerializeStates`（清理脏历史）→ `ProcessLeavePvs`（延迟离开的实体队列）。`PvsSystem.Update`（`:194`）本身只做 `ProcessDeletions()`，说明大部分工作挂在“状态发送”而非系统 tick 更新上。
- **强制可见**：`PvsOverrideSystem`（`RobustToolbox/Robust.Server/GameStates/PvsOverrideSystem.cs`）允许临时把实体加入某会话的可见集，例如爆炸系统通过它让爆炸视觉与声音效果被范围内玩家立即收到（`Content.Server/Explosion/EntitySystems/ExplosionSystem.cs:51` 注入，`ExplosionSystem.Processing.cs` 附近使用）。

### 10.4 表现层组织

- 客户端内容有 79 个 `EntitySystem`（`Content.Client/*`）与大量 XAML 界面（402 个 `.xaml`），主要职责是消费同步后的组件状态并驱动 Sprite/Overlay/音频/UI；真正的玩法判断保持在 Shared/Server。`Content.Client/Entry/EntryPoint.cs` 组装状态管理器、视口、样式表、回放播放、调试面板。
- 调试表现：`NetEntityOverlay`、`NetGraphOverlay`、`ClientDirtySystem`（`RobustToolbox/Robust.Client/GameStates/`）用于显示网络实体、脏组件；服务端 `NodeGroupSystem` 的 `NodeVis` 广播需要 `AdminFlags.Debug`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:79`），HTN 调试消息同样要求管理员 Debug 权限（`Content.Server/NPC/HTN/HTNSystem.cs:47`）；大气有 `GasTileOverlaySystem` 与调试命令。
- 离线渲染：`Content.MapRenderer` 可以在不启动服务器的情况下把地图渲染成 PNG（`Content.MapRenderer/Program.cs`、`RenderMap.cs`），用于内容预览与差异检查（CI `build-map-renderer.yml`）。
## 11. 可直接迁移到自研 WorldBox-like 的设计清单

WorldBox-like 的核心风险不是“单点算法不会写”，而是“元素、物种、建筑、灾害、生态、外交、战争叠到几十上百种后，规则互相调用导致改一处崩十处”。下面按 Must/Should/Nice 给出可迁移清单；每条给出机制、原因、落地要点、来源锚点与适配代价。

### Must（强烈建议抄）

**M1. 定向事件分发表（原型缓存 + 按引用结构体事件）**
- 机制：订阅按“组件类型 × 事件类型”注册；首次在某组件组合（原型的位掩码）上触发事件时，把该组合下订阅的处理器按顺序固化成数组缓存；触发时只遍历该数组并逐个取组件（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；原型 `Archetype` 见 `Archetype.cs:9`）。
- 为什么有效：把“谁能处理这个事件”的判定从运行时查表变成一次缓存命中后的线性遍历；处理器可以安全增删组件；事件按 `ref` 传递零分配。
- 落地要点（WorldBox 自研 ECS）：组件类型 ID 用静态泛型计数器（`CompIdx.cs:57`）；实体→组件用 `ComponentId -> 容器`；为每个“组件组合（archetype）”缓存在此组合上的已排好序处理器数组；事件结构体标 `[ByRefEvent]`；增加 `broadcast` 合并遍历（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:583`）。
- 适配代价：需要从零实现或使用现成 ECS（如 Arch/DefaultEcs）；`[Access]` 访问控制与源码生成需额外投入，但核心分发约 200–400 行即可做出最小可用版。

**M2. 组件/实体生命周期 + 单一 `MapInit` 初始化点**
- 机制：组件 `LifeStage` 五步推进（Add→Init→Startup→Shutdown→Remove），实体在地图加载完毕统一点抛 `MapInitEvent`（`EntityManager.LifeCycle.cs:16` 到 `:87`；`EntityManager.cs:1084`）。
- 为什么有效：跨组件/跨系统的初始依赖只需等 `MapInitEvent`，避免“构造顺序依赖”；资源在 `ComponentInit` 申请、`ComponentShutdown` 释放，防止泄漏。
- 落地要点：组件生命周期枚举；生成时 `AllocEntity → LoadComponents → Initialize → Start → MapInit`；`MapInitEvent` 只抛一次并可在重载时重抛；`[UnsavedComponent]` 区分不存盘组件。
- 来源锚点：`EntityPrototype.cs:264`、`:320`；`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`。
- 适配代价：中；需要保证“删除延迟到 tick 末”。（`EntityManager.cs:313` 的 `ProcessQueueudDeletions`）

**M3. 组件脏标记 + 增量状态同步/存档**
- 机制：`Dirty(uid, comp)` 更新 `LastModifiedTick` 并触发 `EntityDirtied`；服务端只发送脏实体/组件，客户端 `ResetPredictedEntities` 按 tick 比较回滚（`EntityManager.cs:441`；`ClientGameStateManager.cs:704`）。
- 为什么有效：对“每 tick 只有少量实体变化”的模拟（WorldBox 的绝大多数时刻）能把网络/序列化成本压到与变化量成正比；也是回放、存档增量与 PVS 的数据基础。
- 落地要点：`LastModifiedTick` + 每 tick 环形脏集合；组件 `GetState/HandleState` 幂等；把状态定义成可序列化的 `State` 对象，生成器可选自动生成。
- 适配代价：单机游戏可简化掉网络层，但建议保留“脏标记 + 可序列化快照”用于存档、回放、LOD 更新与 Undo。

**M4. 领域级时间片预算状态机（用于瓦片/大气/生态模拟）**
- 机制：`AtmosTime = 1/15s` 的慢频更新 + `atmos.max_process_time=3ms` 的时间预算 + 每个网格的 `AtmosphereProcessingState` 跨帧状态机 + `Stopwatch` 每 30 步检查一次并在超时处保存进度（`AtmosphereSystem.Processing.cs:620`、`:682`、`:700` 到 `:812`；`Content.Shared/CCVar/CCVars.Atmos.cs:123`、`:129`）。
- 为什么有效：把“全地图每个 tick 都要算”改写成“每帧只花固定毫秒，跨帧续跑”，避免大地图后期掉帧；同时保证同一个网格的阶段顺序不被打乱。
- 落地要点（WorldBox 版）：把温度/湿度/风/水流/植被扩散做成“活跃格集合 + 每帧预算 + 阶段状态机（先收集变化源，再传播，再结算伤害/生长，再渲染脏标记）”；每个阶段用 `Stopwatch`/固定处理数检查预算；超时即 `Paused=true` 保存游标。
- 适配代价：低到中；注意状态机的状态必须可序列化进存档，否则读档会重算或卡顿。

**M5. 数据驱动 + 原型继承 + 生成计划缓存**
- 机制：YAML 原型带 `parent`/`abstract` 继承与组件字段覆写（`EntityPrototype.cs:145`、`:157`；`crowbars.yml`）；`EntitySpawnPlan` 预编译生成路径，`EntitySerializer.PrototypeCache` 只存与原型不同的字段（`EntityPrototype.cs:255`、`:320`；`EntitySerializer.cs:102`）。
- 为什么有效：新物种/建筑/元素绝大多数是数据条目；原型成为“唯一事实来源”；修改数值不需要重编译。
- 落地要点：定义 `EntityPrototype { id, parent, abstract, components[] }`、原型合并规则（字典深合并/字段覆盖）；在加载时预计算 spawn plan；为每个原型种类建立继承图并校验必填字段。
- 适配代价：中；需要配套 YAML Linter（见 M6）与字段类型校验，否则数据错误在运行期才暴露。

**M6. 编译期/CI 门禁：分析器 + 源码生成 + YAML 校验 + 集成测试**
- 机制：`Robust.Analyzers`（ByRef、MustCallBase、Access、EntitySystemName 等）与三个生成器；`Content.YAMLLinter` 起真实 server/client 实例执行 `ValidateDirectory`/`ValidateStaticFields`（`Content.YAMLLinter/Program.cs:81` 到 `:104`）；CI 在 PR 上运行 YAML Linter 与 `Content.Tests`/`Content.IntegrationTests`（`.github/workflows/yaml-linter.yml:48`、`.github/workflows/build-test-debug.yml:53` 到 `:61`）。
- 为什么有效：几千个系统/组件与上万原型时，口头约定必然腐化；机器检查把提交门槛前置。
- 落地要点（最小集）：① 原型验证器（字段名/类型/引用 ID/静态常量引用）；② 事件“按引用订阅/抛出”检查；③ 属性访问限制（若语言支持）；④ 可复现的集成测试池（起真实模拟 N tick 后断言）。
- 适配代价：中；YAML Linter 的“起游戏实例”做法较重，可先用静态 schema 校验代替，再逐步加“冒烟模拟”。

### Should（值得抄，按需裁剪）

**S1. 声明式系统顺序 + 事件顺序拓扑排序。** `UpdatesAfter/UpdatesBefore` 与 `orderType + before/after` 均由拓扑排序解析，冲突启动期抛错（`EntitySystemManager.cs:244`；`EntityEventBus.Ordering.cs:14` 到 `:60`）。代价是要做“商类型冲突校验”。

**S2. 活跃集合标记组件 + 暂停体系。** `ActiveNPCComponent`/`ActiveDoAfterComponent` 只用来让 `Update` 枚举“醒着”的实体（`Content.Server/NPC/Systems/NPCSystem.cs:100` 到 `:130`）；地图/实体暂停与 `[AutoGenerateComponentPause]` 自动平移计时器（`SharedMapSystem.Pause.cs:36` 到 `:52`；`ComponentPauseGeneratorAttributes.cs:20` 到 `:38`）。WorldBox 的动物/文明/军队很适合用“活跃集合”，远优于全量查询。

**S3. 世代索引句柄（Generational Handle）。** `NodeId(Index, Generation)` + `GenIdStorage<T>` 用数组+世代实现 O(1) 查找并防悬空（`Content.Server/Power/Pow3r/PowerState.cs:26`、`:84` 到 `:130`）。适合做“文明/村民/建筑 ID 池”，尤其在被销毁/重建频繁的模拟里。

**S4. 数据驱动的“效果 + 条件”组合（EntityEffects/EntityConditions）。** 试剂/魔法/事件不必每种写一个类，而是 YAML 组合效果组件与条件组件，并带预测随机（`SharedEntityEffectsSystem.cs:80`、`:113`）。WorldBox 的“神迹/诅咒/祝福/疾病”可完全照搬这种“效果条目 + 条件条目 + 概率 + 缩放”的 DSL。

**S5. 化学/反应图按反应物索引 + 修改即重算。** 溶液修改 → `UpdateChemicals` → `FullyReactSolution`；反应用 `FrozenDictionary<reactant, List<Reaction>>` 索引（`ChemicalReactionSystem.cs:38` 到 `:43`、`:273`；`SharedSolutionContainerSystem.cs:403`）。WorldBox 若要做“元素反应/生态演替规则”，这套“按反应物索引 + 反应原型 + 条件/产物”很直接。

**S6. HTN + 可中断 JobQueue（仅当需要复杂个体 AI 时）。** `HTNPlanJob` 显式栈 + 分支回溯 + 黑板副作用回滚 + 时间片挂起（`HTNPlanJob.cs:39` 到 `:205`；`Content.Server/NPC/HTN/HTNSystem.cs:26`、`:478`）。WorldBox 的“村民/士兵”若数量上千，不应每个都做完整 HTN 规划，建议只给英雄/队长用，普通单位用轻量状态机或效用评分。

**S7. 分层并行求解（仅限互不依赖的层）。** 电网按高度分层并行（`BatteryRampPegSolver.cs:37` 到 `:70`）；大气压力伤害按批并行 + SIMD（`AtmosphereSystem.DeltaPressure.cs:46` 起）。WorldBox 的“各区域独立气候/生态/人口统计”可按区域并行，但凡是共享全局状态（外交、全局事件）不要并行。

**S8. 向后兼容的“原型 ID 迁移表”。** `Resources/migration.yml` 把旧实体 ID 映射到新 ID/删除，使旧地图/旧存档继续可读。WorldBox 做长期内容更新时，元素/物种 ID 的改名迁移表是低成本高回报。

### Nice（锦上添花）

- **N1. 基准测试进仓库**：`Content.Benchmarks` 以真实地图实测 PVS、查询、大气反应（`Content.Benchmarks/PvsBenchmark.cs` 等），把性能回归变成可重复实验。WorldBox 可用它测“10 万人口 tick 耗时”“全图生态传播耗时”。
- **N2. 回放录制**：`IReplayRecordingManager.RecordServerMessage`（`IReplayRecordingManager.cs:29`）记录网络消息流 + 初始状态供回放调试；单机可记录“随机种子 + 输入事件流”做确定性回放。
- **N3. 热重载原型**：`PrototypesReloadedEventArgs` 驱动缓存刷新（`PrototypeManager.cs:341`；`DamageableSystem.Events.cs:138`）。适合改数值即见效的内容迭代。
- **N4. 调试可视化与管理员权限门控**：HTN 计划文本、NodeVis 电网图、GasTileOverlay 等只在 `AdminFlags.Debug` 下开放（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:79`；`Content.Server/NPC/HTN/HTNSystem.cs:47`）。WorldBox 应预留“上帝调试面板”展示事件流、系统耗时、AI 规划。
- **N5. 地图离线渲染**：`Content.MapRenderer` 不启动游戏即可出图，适合内容审阅与文档。

## 12. 避坑、失败教训与未竟之处

以下全部来自源码中的 TODO/FIXME、`[Obsolete]`、作者注释与显式限制；每条给出触发条件与应对建议。

### 12.1 真实踩坑与限制

1. **大气归档每瓦片分配是 LINDA 的已知最大热点。** `AtmosphereSystem.LINDA.cs:121` 的 `TODO ATMOS` 明说 `Archive` 的 `new GasMixture(tile.Air)` 占 LINDA 约 1/5 时间，建议把 `GasMixture` 改成 struct 或 InlineArray 的 FauxGasMixture。触发条件：活跃瓦片多（开火、破口、大房间换气）。迁移建议：WorldBox 的“瓦片环境”数据用值类型/池化数组，不要每周期 new 对象。
2. **组件状态生成器不是增量生成器。** `ComponentNetworkGenerator.cs:12` 自述“不是增量生成器，以后修”，`ComponentFactory.RegisterNetworkedFields` 还限制单组件最多 32 个网络字段（超过抛 `NotSupportedException`，`ComponentFactory.cs:201` 到 `:207`）。触发条件：组件/字段规模膨胀后编译变慢；字段超 32 需拆分组件。迁移建议：把状态生成限制在必要组件，优先手写/简单生成。
3. **查询仍基于组件字典，而非按原型过滤。** `Archetype.cs:11` 注释“将来会用 Arch”；`EntityQueryEnumerator`（`EntityManager.Components.cs:2698` 起）对第一组件枚举字典再逐个校验后续组件与暂停。触发条件：极多实体、宽泛查询、实体缺少第二组件的比例高时浪费迭代。迁移建议：WorldBox 人群模拟一定要做真正的按原型查询或 SoA 列存，不要原样照搬字典枚举。
4. **物理碰撞的预测误判不可避免。** `SharedPhysicsSystem.cs:277` 到 `:296` 的长注释解释：物理步进导致的位置变化与输入导致的位置变化，客户端无法判断碰撞是否已包含在服务器状态中，因此总会存在 mispredict。触发条件：预测玩家推入接触、多人碰撞。迁移建议：单机可忽略；若做多人，接受“碰撞事件只由服务器权威触发、表现层平滑”而不是强行预测。
5. **电力系统每 tick 全量查询组件。** `Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` 附近 TODO：应改为在求解器步骤中收集变化实体，而不是 `EntityQueryEnumerator` 全扫所有 `ApcPowerReceiverComponent` 再 `CloseToPercent` 比较。触发条件：大量用电设备（数千 APC/机器）。迁移建议：WorldBox 的“建筑/单位状态变化派发”应使用脏列表/变更队列。
6. **爆炸生成不可被时间预算中断，且全局暂停标志不是引用计数。** `ExplosionSystem.Processing.cs:92` 的 TODO：“允许爆炸生成被时间限制中断，目前只保证生成新爆炸前至少剩 1ms”；`NodeGroupSystem.PauseUpdating` 是单个公共 `bool`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56`），爆炸开始时置真、结束时置假；`Catastrophic` 并发场景（多个大爆炸交叠）可能提前恢复更新 [推断]。迁移建议：用引用计数/作用域令牌管理“临时暂停派生系统”，并在生成阶段也做预算切分。
7. **PVS 脏缓冲长度硬编码、不随 tickrate 调整。** `PvsSystem.cs:45` 到 `:47` 的 TODO 与注释：`DirtyBufferSize = 20` 且没做成 cvar；注释指出高延迟客户端（ping > Buffer/TickRate ≈ 0.67s）会退化为“每个实体都是首次进入”，而 PVS 预算很容易被压垮。触发条件：跨洲联机/高丢包。迁移建议：预算与缓冲随玩家延迟自适应，或用可靠增量基线。
8. **客户端“新进入实体预算”之所以只有 50，是因为实体生成/反序列化是卡顿热点。** `CVars.cs:312` 到 `:315` 注释原话：“If ever entity spawning isn't hot garbage, this can be increased.” 这提醒：**批量生成实体的成本（反序列化 + 组件 Init/Startup + 网络消息）是引擎级瓶颈**，WorldBox 的“一次生成上千村民/建筑/粒子”必须走池化/延迟批量，而不是逐个完整 Spawn。
9. **YAML Linter 对继承自抽象父原型的错误会报错文件名。** `Content.YAMLLinter/Program.cs:41` 到 `:42` 的 TODO 说明行/列正确但文件名可能指向子原型文件。触发条件：抽象父原型字段写错。迁移建议：校验输出同时给“定义所在原型 ID + 最终来源文件”。
10. **测试环境与真实网络路径不一致催生了 `#if !DEBUG` 补丁。** `DoAfterComponent.cs:35` 到 `:50` 的注释：集成测试不真正序列化网络消息而按引用拷贝对象，导致客户端缓存状态被服务器直接改写；Debug 下被迫拷贝整个 `DoAfters` 字典才能测取消动作。迁移建议：测试尽量走真实序列化往返，或明确区分“逻辑状态/网络状态”不可变对象。
11. **`EntitySystem.Get<T>()` 静态服务定位器已废弃。** `EntitySystem.cs:293` 起 `[Obsolete("Either use a dependency, resolve and cache IEntityManager manually, or use EntityManager.System<T>()")]`。迁移建议：系统依赖一律构造注入，避免热路径里 `IoCManager.Resolve`。
12. **直接组件事件 `RaiseComponentEvent` 被警告不得在内容中使用。** `EntityEventBus.Directed.cs:72` 注释：仅因组件网络源码生成器需要才非 internal，随时可能收回。迁移建议：WorldBox 不要把“直接唤醒某组件”当通用机制。
13. **当年把寻路队列改多线程失败了。** `JobQueue.cs:49` 到 `:51` 注释：“要么很慢，要么我当时用信号量用错了”。这说明并发收益依赖负载形态；先测量再并行。
14. **Monstermos 撕地板与超导默认关闭。** `CCVars.Atmos.cs:55` 附近 警告 `monstermos_rip_tiles` 会造成严重视觉对比问题并降低视障玩家可玩性；`:94` 直言超导默认关闭是因为“superconduction is awful”。迁移建议：物理真实感与可读性/性能冲突时默认选后者，并把真实感做成 cvar。
15. **HTN 计划的运行时状态不存档。** `Content.Server/NPC/HTN/HTNComponent.cs:24` 的 `// TODO FULL GAME SAVE serialize this?`；读档后 NPC 需重新规划。迁移建议：WorldBox 的 AI 状态尽量“可由黑板/世界状态重建”，不要存大块短期计划。
16. **伤害事件的 by-ref 迁移与过时事件并存。** `DamageableSystem.cs:83` 到 `:84` 与 `Content.Shared/Damage/Systems/DamageableSystem.API.cs:143` 到 `:145` 都留有 `// TODO DAMAGE: byref struct event`；`DamageChangedEvent` 已标 `[Obsolete]`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307`），但 `MobThresholdSystem` 等仍订阅它。迁移建议：新项目一开始就用稳定的事件契约和版本化字段。
17. **预测随机仍是占位。** `SharedEntityEffectsSystem.cs:118` 附近注释“TODO: Replace with proper random prediction when it exists”，当前用 `PredictedProb(tick, netEntity, user)` 派生伪随机，可能与服务器序列不一致。迁移建议：WorldBox 若需要可回放/联机，统一随机源（seeded PRNG per tick+entity 或 hash），不要混用系统 Random。
18. **爆炸/事件等巨型 YAML 的“slop”被作者自嘲。** `EventManagerSystem.cs` 在 `RunRandomEvent` 注释里说用实体表选事件会引入“massive amount of YAML slop”，但权衡后仍复用 `EntityTable`。迁移建议：数据驱动不等于所有逻辑都塞 YAML，复杂选择逻辑仍应留在代码。

### 12.2 “不要照抄”清单

- **不要把系统—系统依赖当成解耦。** 内容层 2,233 个 `[Dependency] ...System` 字段说明它并没有做到“系统之间零引用”。WorldBox 应把关系限制在少量门面系统（世界、指令、事件），让绝大多数系统只依赖组件存储与事件总线。
- **不要照抄“字典枚举式查询”**（见 12.1 第 3 条）；大地图大量单位必须上列式/原型迭代。
- **不要照抄 `PauseUpdating` 这种全局 bool 暂停**；用作用域引用计数。
- **不要照抄“每 tick 全量遍历组件再比较”**（PowerNetSystem TODO 的写法）；用脏列表。
- **不要照抄由代码生成的 `ComponentState` 的 DEBUG 特判**；保持状态对象不可变/深拷贝语义。
- **不要在没有度量前并行化**（JobQueue 寻路的失败尝试）；先做预算与单线程优化，再按独立层并行。
- **不要把“每 tick 每瓦片 new 对象”带进生产**（LINDA Archive 1/5 耗时的教训）。
- **不要过早引入 HTN 给所有单位**：SS14 的 HTN 配了 128/ tick 的轮转上限与 4ms 队列预算，说明其单 NPC 规划成本不低。

## 13. 关键源码导读路径

以下 20 条按“从引擎心脏到内容机制”的顺序排列，路径相对仓库根：

1. `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140` — 主循环：固定 tick 累加器、`MaxQueuedTicks=5`、`Tick/Update/Render` 三段、软锁检测。
2. `RobustToolbox/Robust.Server/BaseServer.cs:726` — 服务器一 tick 的完整编排（PreEngine → 计时器 → `EntityManager.TickUpdate` → `PostEngine` → `SendGameStateUpdate`）。
3. `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272` — tick 四阶段（系统更新 → 事件队列 → 删除队列 → 组件回收）与 `Dirty`（`:441`）。
4. `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:140` — 系统反射发现、`AutoSubscriptions`、拓扑排序执行顺序（`:244` 到 `:290`）与逐系统计时（`:326`）。
5. `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:25` — 系统基类：`UpdatesAfter/Before`、`Update/FrameUpdate`、事件 Proxy、`RaiseNetworkEvent`。
6. `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:430` — 定向订阅注册、重复检查与 `LockSubscriptions`（`:395`）；`BuildArchetypeEntries`（`:533`）与 `EntDispatch`（`:562`）。
7. `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` — 事件处理器序号的拓扑排序与同系统约束一致性校验（`:33` 到 `:50`）。
8. `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9` — 原型位掩码与增删边缓存（引擎事件分发的关键数据结构）。
9. `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16` — 组件五个生命周期阶段与 `ComponentAdd/Init/Startup/Shutdown/Remove` 事件。
10. `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:255` — 实体原型继承、组件注册表、`GetLoadPlan`/`LoadEntityFromPlan`（`:320`）与 `ComponentRegistry`（`:484`）。
11. `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:256` — 子步进 `SimulateWorld`（`:150` 的 `UpdateSubsteps`、`:275` `FindNewContacts`、`:307` `Step`）。
12. `RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Grid.cs:868` — 瓦片写入与 `TileChangedEvent` 批量抛出（`:948`）；配合 `MapChunk.cs:18` 与 `MapGridComponent.cs:34`。
13. `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202` — `SendGameStates` 全流程；`PvsSystem.Dirty.cs:50` 环形脏缓冲；`PvsSystem.Chunks.cs:44` 区块重建。
14. `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` — `PredictTicks` 输入重放；`ResetPredictedEntities`（`:704`）逐组件回滚；`ApplyGameState`（`:435`）。
15. `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` — 大气跨帧状态机与预算；`ProcessAtmosphere`（`:682`）；`AtmosphereSystem.LINDA.cs:11` 单格扩散与归档热点的 TODO（`:121`）。
16. `Content.Shared/Atmos/GasMixture.cs:18` — 气体模型与理想气体压强（`:50`）；`Content.Shared/Atmos/TileAtmosphere.cs:13` 瓦片大气字段；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29` 区域均衡。
17. `Content.Server/Power/EntitySystems/PowerNetSystem.cs:276` — 电网每 tick 求解编排；`Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37` 分层并行；`PowerState.cs:84` 世代索引存储。
18. `Content.Shared/Damage/Systems/DamageableSystem.API.cs:120` — `ChangeDamage` 事件管线的起点；`DamageableSystem.Events.cs:219` 伤害落账与 `:189`/`:198` 状态同步；`MobThresholdSystem.cs:410` 阈值联动。
19. `Content.Server/NPC/HTN/HTNSystem.cs:342` — 计划执行与重规划；`HTNPlanJob.cs:39` 规划器回溯；`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100` 寻路批处理与并行。
20. `Content.YAMLLinter/Program.cs:81` — 用真实服务端/客户端校验全部原型；配套 `RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:23`、`ByRefEventAnalyzer.cs:17` 与 `Content.IntegrationTests/PoolManager.cs:75`。

## 14. 局限与未验证项

- **客户端表现层未深读。** `Content.Client` 的 1,563 个 C# 文件与 402 个 XAML 中，本轮只读了入口、预测相关与少量 UI 关键点；Sprite/Overlay/UI 控件/音频系统的实现细节、渲染批处理与客户端帧率优化未系统核验。
- **若干内容子系统只做了索引级扫描**：门与门禁（`Content.Server/Doors`）、机械（`Content.Server/Machines/EntitySystems`）、制造与研究（`Research`、`Lathe`）、物流（`Cargo`、`Delivery`）、航天飞机（`Shuttles`）、辐射（`Radiation`）、液体泼溅（`Fluids`）、Xenoarch、Rogue AI 等未逐文件精读，报告中的描述只在这些机制作为例子被其他已读源码引用时出现。
- **RobustToolbox 的渲染、音频、网络传输底层（Lidgren/NetSerializer）、XAML 编译器与 LoaderApi** 未深入；关于回放仅核对了 `IReplayRecordingManager` 与 `Content.Replay` 的存在，未验证回放文件的完整格式与确定性边界。
- **Mod 加载的真实行为**仅从 `ModLoader` 存在与 `BaseServer` 的 `ModUpdateLevel` 调用推断；未验证第三方 mod 如何声明、是否支持热加载、是否存在版本兼容检查。
- **服务器数据库与账号系统**（EF Core 模型、迁移）未深读；`Content.Server.Database` 的 `Migrations/` 存在但未核对版本迁移策略。
- **性能数字**：本报告只引用源码中的常量与作者注释（如 LINDA Archive 占 1/5 时间、Bayers 分层网络数量），没有运行基准测试，因此没有实测吞吐/FPS；`Content.Benchmarks` 的代码是“如何测”的证据，而非结果数据。
- **`[推断]` 标记项**：`PauseUpdating` 在并发大爆炸情形下的竞态风险（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56` 与 `ExplosionSystem.Processing.cs` 的 `SleepNodeSys` 交互）为推断，未构造场景验证；地图格式与原型迁移机制的独立性亦为归纳。
- **锚点时效**：行号基于 commit `e283f8c306a0e4a610d14007e46834db434040ff`，后续主干提交可能使行号漂移；本报告同时给出符号名以便复核。

## 15. 架构自测：十个必须能回答的问题

**（1）入口到第一帧模拟的完整调用链？**
服务端入口 `Content.Server/Entry/EntryPoint.cs:81` 的 `PreInit` 注册 IoC，`Init`（`:94`）调用 `Dependencies.BuildGraph()`、`_factory.DoAutoRegistrations()`（`:105`，反射扫描 `[RegisterComponent]`）、`GenerateNetIds()`（`:108`）。引擎侧 `BaseServer` 在启动时把 `GameLoop.Tick` 绑定到 `Update`（`RobustToolbox/Robust.Server/BaseServer.cs:555`）。主循环 `GameLoop.Run()`（`RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140`）按累加器进入 `while (accumulator >= tickPeriod)`（`:213`）并触发 `Tick`（`:243`/`:248`）→ `BaseServer.Update`（`BaseServer.cs:726`）；`Update` 先做 mod/计时器/异步任务，再调用 `_entityManager.TickUpdate`（`:755`）→ `EntitySystemManager.TickUpdate`（`EntitySystemManager.cs:326`）按拓扑序调用每个系统的 `Update(frameTime)`。第一帧模拟即在这一刻发生。

**（2）一次 tick/step 的状态变化顺序与系统依赖？**
`EntityManager.TickUpdate`（`EntityManager.cs:272`）固定四阶段：系统更新（`_entitySystemManager.TickUpdate`，`:279`）→ 排队事件 `ProcessEventQueue`（`:285`，`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`）→ 延迟删除 `ProcessQueueudDeletions`（`:291`、`:313`）→ 组件回收 `CullRemovedComponents`（`:297`）。系统之间先后由 `UpdatesAfter/UpdatesBefore` 拓扑排序决定（`EntitySystemManager.cs:244`、`:283`）；同一事件的多个处理器由 `orderType`+`before/after` 拓扑排序并缓存 `Order`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` 到 `:60`）；组件生命周期事件由 `LifeCycle.cs` 固定顺序推进；服务器在 `TickUpdate` 后调用 `SendGameStateUpdate`（`BaseServer.cs:764`）。物理子步、大气状态机、HTN 队列等则在各自系统的 `Update` 内按预算推进。

**（3）新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新组件：在 `Content.Shared`（双端需要）或 `Content.Server`/`Client` 写 `sealed partial class XxxComponent : Component`，标 `[RegisterComponent]`、`[NetworkedComponent]`；字段 `[DataField]`，公开给网络的字段用 `[AutoNetworkedField]` 并让类标 `[AutoGenerateComponentState]`（见 `Content.Shared/Power/Components/BatteryComponent.cs:23`）；字段敏感性用 `[Access(typeof(XxxSystem))]`（`AccessAttribute.cs:53`）。无需手工注册，`DoAutoRegistrations` 会扫到（`Content.Server/Entry/EntryPoint.cs:105`、`ComponentFactory.cs:465`）。
- 新行为：写 `XxxSystem : EntitySystem`，在 `Initialize` 中用 `SubscribeLocalEvent<...>`（或方法级 `[SubscribeLocalEvent]`，`MetabolizerSystem.cs:39`）；逻辑尽量放 `Content.Shared` 的 `SharedXxxSystem`，端侧差异按命名规则写 `ServerXxxSystem`/`ClientXxxSystem`（`EntitySystemNameAnalyzer.cs:15` 到 `:20`）。
- 新物品/建筑/物种数据：在 `Resources/Prototypes/Entities/...` 写 `- type: entity` 原型，用 `parent` 继承基础原型（`crowbars.yml:1` 到 `:45`）；名称与描述键放 `Resources/Locale/...ftl`（Fluent 由 `LocalizationManager.GetString` 解析，`LocalizationManager.cs:64`）。新试剂写 `Resources/Prototypes/Reagents/*.yml` 的 `metabolisms.effects`（`Resources/Prototypes/Reagents/medicine.yml:1`）；新化学反应写 `Resources/Prototypes/Recipes/Reactions/*.yml`（`Resources/Prototypes/Recipes/Reactions/cleaning.yml:1`）；新建筑写建造图原型（`ConstructionGraphPrototype.cs:8`）；新 NPC 行为写 `Resources/Prototypes/NPCs/*.yml` 的 `htnCompound`（`root.yml:1`）；新随机事件写事件规则实体 + `StationEventComponent` 权重（`EventManagerSystem.cs:113` 起）并挂到实体表。之后跑 `Content.YAMLLinter` 校验字段与引用（`Content.YAMLLinter/Program.cs:90`）。

**（4）典型智能体从感知到行动/完成任务的完整决策链？**
以敌对 NPC 为例：`MapInitEvent`/`MobStateChangedEvent` 触发 `NPCSystem.WakeNPC` 添加 `ActiveNPCComponent`（`Content.Server/NPC/Systems/NPCSystem.cs:100` 到 `:130`）→ 每 tick `NPCSystem.Update` 调 `HTNSystem.UpdateNPC`（`Content.Server/NPC/Systems/NPCSystem.cs:154`），轮转最多 128 个（`CCVars.NPC.cs:8`），先 `_planQueue.Process()`（`Content.Server/NPC/HTN/HTNSystem.cs:180`）→ 冷却到期后 `RequestPlan` 入队 `HTNPlanJob`（`:478`、`:493`）→ 规划器在 `HTNPlanJob.Process`（`HTNPlanJob.cs:39`）中深度优先分解 `root.yml` 的 `HTNCompoundPrototype` 分支：复合任务用 `TryFindSatisfiedMethod` 检查分支前置条件；原始任务经 `Preconditions.IsMet` 与 `Operator.Plan(blackboard, Cancellation)`（可能触发效用查询 `UtilityOperator` → `NPCUtilitySystem` 选目标，或 `MoveToOperator` 预先寻路）得到 `effects` 写黑板；失败则 `RestoreTolastDecomposedTask` 回溯下一条分支（`:111` 到 `:119`、`:199` 到 `:225`）。计划完成后 `HTNSystem.Update`（`:342`）按 `Plan.Index` 依次 `StartupTask`/`Operator.Update`/`ShutdownTask`，`MoveToOperator` 调用 `PathfindingSystem` 请求路径（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:379`、`:444`），`NPCSteeringSystem`（`UpdatesBefore(SharedPhysicsSystem)`，`Content.Server/NPC/Systems/NPCSteeringSystem.cs:108`）把移动意图写入物理/移动系统，动作完成抛出 `Finished` 推进下一个原始任务，全部完成则 `ShutdownPlan` 等待下次重规划（`HTNComponent.PlanCooldown=0.45s`）。

**（5）实体如何存储、索引、查找、销毁？**
存储：实体只有 `EntityUid`（`EntityUid.cs:36` 的 `Id`）；组件存在 `EntityManager._entTraitArray[CompIdx]` 的 `Dictionary<EntityUid, IComponent>`，`[DenseComponent]` 组件（MetaData、Transform）另存 `SparseJaggedArray<IComponent>` 按 `uid.Id` 直接寻址（`EntityManager.Components.cs:46`、`:125`）。索引：每个实体有原型索引 `_entArchetypes[uid.Id]`（`EntityManager.Archetypes.cs:20`），原型缓存 `Mask/Components/AddEdges/RemoveEdges`（`Archetype.cs:16` 到 `:26`）；组件查找走 `TryComp/Comp<T>`，业务迭代走 `EntityQueryEnumerator<...>`（`EntityManager.Components.cs:2698`）；空间查找走 `EntityLookupSystem` 的 `DynamicTree`（`EntityLookupSystem.cs:237`）。销毁：`QueueDel` 把实体放入 `QueuedDeletions` 队列与去重集合，在 tick 末 `ProcessQueueudDeletions`（`EntityManager.cs:313`）真正删除，删除过程中依次抛 `EntityTerminatingEvent`、组件 `ComponentShutdown/ComponentRemove` 并按原型清理索引，`MetaData.EntityLifeStage` 推进到 `Terminating`，网络侧 `PvsSystem` 在 `ProcessDeletions` 中把删除下发给客户端（`PvsSystem.cs:194`）。

**（6）寻路/空间查询怎么做、复杂度与缓存？**
寻路：`PathfindingSystem`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:34`）为每张网格建基于 16 瓦片区块的 `GridPathfindingComponent`（可达多边形/邻居/传送门）；瓦片或门状态变化只标脏区块，查询时重建；每 tick 最多处理 256 个请求（`:78`）、3ms 预算（`:71`），用 `Parallel.For`（`:118`）并行跑 A* 或 BFS，结果经 `TaskCompletionSource` 异步返回（`PathRequest.cs`）。空间查询：`EntityLookupSystem` 复用物理宽相位的静态/动态 `DynamicTree` 做 AABB 查询（`EntityLookupSystem.cs:23` 的 `LookupFlags`、`:237` 的树创建），`InRangeUnobstructed` 用 `GetEntitiesInRange` + 射线判定遮挡（`SharedInteractionSystem.cs:888`）。缓存：原型分发表、查询句柄 `EntityQuery<T>`、物理/寻路区块图均缓存。

**（7）世界如何生成、随机性/种子如何管理？**
世界主要是玩家/贡献者制作并保存为 YAML 的地图（`Resources/Maps`，序列化格式 `EntitySerializer.MapFormatVersion=7`，`EntitySerializer.cs:43`；加载在 `MapLoaderSystem.LoadMap`）。程序化生成只用于 Salvage/遗迹：`Content.Shared/Procedural/Dungeon.cs` 定义分层生成管线（`IDunGenLayer`：噪声、预制件、房间包、瓦片替换、矿脉、生物生成、自动布线、生态标记），`DungeonSystem` 用 `DungeonJob` 把每层拆成可时间片挂起的作业（`Content.Server/Procedural/DungeonJob/`）。随机性：引擎提供 `IRobustRandom`（`Robust.Shared/Random/RobustRandom.cs`，基准测试里用 `SetSeed(42)` 复现，`Content.Benchmarks/PvsBenchmark.cs` 的 `Setup`）；预测相关随机用 `SharedRandomExtensions.PredictedProb(_timing, prob, netEntity, user)`（`SharedEntityEffectsSystem.cs:118` 附近），但它是占位实现。整体不是 lockstep 确定性模拟，没有全局种子驱动的重算。

**（8）存档/读档/版本迁移覆盖哪些状态、如何一致？**
地图/网格/实体由 `EntitySerializer` 存为 YAML（`EntitySerializer.cs:38`），按原型分组并用 `PrototypeCache` 省略与原型相同的字段（`:102`、`:686`），`MapLoaderSystem.SerializeEntitiesRecursive` 前后抛 `Before/AfterSerializationEvent`（`MapLoaderSystem.Save.cs:27`）；`UnsavedComponentAttribute` 组件不落盘（`ComponentRegistration.cs:24` 的 `Unsaved`）。一致性依赖：反序列化后 `ComponentInit/Startup/MapInit` 重建缓存（如 `DamageableInit` 见 `DamageableSystem.Events.cs:161`），部分系统缓存必须从组件重建；`Resources/migration.yml` 负责旧实体原型 ID 到新 ID 的映射；`MapFormatVersion=7` 表示瓦片/元数据的格式迁移（`EntitySerializer.cs:43` 的注释记录 v3–v7 变更）。不覆盖：系统内部状态、HTN `Plan`（TODO 未序列化，`Content.Server/NPC/HTN/HTNComponent.cs:24`）、`DoAfter.AwaitedDoAfters`、玩家/封禁等业务数据（在 `Content.Server.Database` 的 SQLite/Postgres 中）。

**（9）最大性能瓶颈在哪、作者用什么手段解决（证据）？**
① 大气模拟：LINDA `ProcessCell` + `Archive` 的每瓦片 `new GasMixture` 已知占约 1/5 时间（`AtmosphereSystem.LINDA.cs:121`）；解决手段是 ExcitedGroups 聚合、15 TPS 慢频、3ms 预算跨帧暂停、Monstermos 固定上限 BFS、DeltaPressure 并行 + SIMD + ArrayPool。② 物理与实体规模：按 `MetaData/Transform` 密集存储、物理子步、岛屿池 `MaxIslands=256`；查询仍是字典枚举是已知上限（`Archetype.cs:11`）。③ 网络带宽：PVS（区块 + 视野 + 优先级 + 每 tick 实体预算）、脏缓冲、ZSTD 压缩、状态合并门限（`PvsSystem.cs:47`、`CVars.cs:288` 到 `:348`、`ClientGameStateManager.cs:452`）。④ 客户端卡顿：实体生成预算 50（`CVars.cs:315` 的“hot garbage”注释）；预测回滚每个脏组件都要 `ComponentHandleState`（`ClientGameStateManager.cs:704` 起）。⑤ CPU 规划峰值：HTN 的 4ms 队列 + 20ms 可挂起作业 + 128/ tick NPC 上限（`Content.Server/NPC/HTN/HTNSystem.cs:26`、`HTNPlanJob.cs:31`、`CCVars.NPC.cs:8`）。⑥ 可观测：Prometheus 直方图覆盖系统/物理/主循环/PVS（`EntitySystemManager.cs:52`、`SharedPhysicsSystem.cs:25`、`BaseServer.cs:69` 附近）。

**（10）若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **数据层**：新增 `ReagentPrototype`（带 `metabolisms` 与 `effects`）、`EntityCondition`/`EntityEffect` 组合（`SharedEntityEffectsSystem.cs:80`、`:113`）、`GasReactionPrototype`（`reactions.yml`）、建造图（`ConstructionGraphPrototype.cs:8`）、事件规则实体（`StationEvents/Events/*Rule`）。无需改引擎。
- **事件层**：在自己系统的 `Initialize` 中 `SubscribeLocalEvent<TComp, TEvent>` 监听现成事件（如 `DamageDealtEvent`、`PowerChangedEvent`、`TileChangedEvent`、`MobStateChangedEvent`、`EntityTerminatedEvent`），或定义新的 `[ByRefEvent]` 结构体并在需要处 `RaiseLocalEvent(uid, ref ev)`。
- **入口/权限层**：管理员命令通过 `Content.Server/Administration` 的 console command 注册（参考 `Content.Server/Atmos/Commands`、`Power/Commands`）；需要绕过距离/权限时可参考 `SharedInteractionSystem` 的 `BypassInteractionRangeChecks` 标签逻辑（`SharedInteractionSystem.cs:97` 附近）与 `GodmodeSystem`（`Content.Shared/Damage/Systems/SharedGodmodeSystem.cs:21` 订阅 `BeforeDamageChangedEvent`）。
- **生成/控制层**：用 `Spawn(protoId, coords)` 生成实体（`EntityManager.Spawn`，`EntityManager.Spawn.cs`）；用 `EntityTableSystem`/`EntityTableSelector` 做加权随机生成；用 `ExplosionSystem` 的队列模式做延迟/预算化的大范围效果；用 `SharedDoAfterSystem.TryStartDoAfter` 做带取消条件的引导动作。
- **最小侵入原则**：不改其他系统代码，只新增组件 + 系统 + YAML 原型，通过事件与 `Dirty` 接入现有同步/表现；若需新网络同步，按 `[NetworkedComponent, AutoGenerateComponentState]` 写；若需新存档字段，用 `[DataField]`。真正需要碰引擎的只有“新事件分发原语/新网络消息/新渲染层”，这也是 SS14 自身把新内容都放在 `Content.*` 的原因。
