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
