# 12-mindustry 深度调研报告：Mindustry（Anuken/Mindustry）

> 本报告只基于 `repos/12-mindustry` 源码与仓库内文档；未运行仓库代码、未构建。凡结论均给出 `相对路径:行号` 或符号锚点，推断处标注 `[推断]` / `[归纳]` / `[自述]`。文中“行号”以本仓库 commit `19a0f40d` 为准，随版本可能小幅漂移，符号名更稳定。

## 0. 元信息与仓库速览

| 项目 | 内容 |
|---|---|
| project_id | `12-mindustry` |
| 项目名 | Mindustry（自动化塔防 RTS / 工厂模拟，Java 编写） |
| 仓库 URL | https://github.com/Anuken/Mindustry |
| 本地路径 | `repos/12-mindustry` |
| commit | `19a0f40d44514f4802a8b79770456e7e32e34da0`，提交时间 `2026-11-18T14:30:03-05:00`，提交信息 `Fixed #12776`（本地为浅克隆，仅见 1 条提交） |
| 许可证 | GNU GPL v3（`LICENSE:1-5`） |
| JDK 要求 | Java 17 及以上；`settings.gradle:1-3` 在低版本 JDK 上直接抛异常终止构建 |
| 构建系统 | Gradle 多模块：`desktop`、`core`、`server`、`ios`、`annotations`、`tools`、`tests`（`settings.gradle:5`），检测到 Android SDK 时另含 `android`（`settings.gradle:13-18`） |
| 引擎/框架 | libGDX + Anuken 自研的 Arc 框架（`arc.*`，经 JitPack 或本地 `../Arc` 引入，`settings.gradle:35-42`）；JS 脚本依赖 Rhino（`core/src/mindustry/mod/Scripts.java:11` 导入 `rhino.*`） |
| 文件规模 | 4265 个文件（不含 `.git`，136MB 含 `.git`；`core` 目录 75MB、`annotations` 901KB）。类型分布：`.png` 2360、`.java` 871、`.json` 251、`.ogg` 221、`.msch` 210（蓝图）、`.msav` 120（地图/存档）、`.txt` 54、`.properties` 40、`.frag` 29、`.vert` 12 |
| 代码规模 | `core/src` 823 个 Java 文件、173,089 行；`annotations/src` 18 个 Java 文件、3,721 行；其余 Java 分布在 `desktop/`、`server/`、`tests/`、`tools/` |
| 最大单文件 | `core/src/mindustry/content/Blocks.java`（7036 行）、`content/UnitTypes.java`（4673）、`content/Fx.java`（2993）、`logic/LStatements.java`（2598）、`input/InputHandler.java`（2561）、`logic/LExecutor.java`（2425）、`entities/comp/BuildingComp.java`（2317）、`type/UnitType.java`（2065） |
| 维护状态 | 活跃开发中（`gradle.properties:32` 记录 `archash=7445105cd2`；版本号在构建时注入 `version.properties` 并由 `core/src/mindustry/core/Version.java:24-50` 读取；`.github/workflows/` 含 `pr.yml`、`push.yml`、`deployment.yml`） |

一句话定位：一款以“网格化工厂 + 物流传送带 + 电力网络 + 可编程逻辑块 + 波次塔防 + 星球战役”为核心玩法，支持桌面/移动/服务端无头运行与多人联机的即时战略游戏；工程上最突出的特点是**编译期注解处理器生成全部实体类与网络调用代码**、**服务端权威的“实体快照 + 强同步字段插值”帧同步**以及**高度数据驱动的 Block / UnitType / JSON Mod 内容体系**。

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标（从源码结构反推）

- **同一套模拟逻辑既跑客户端也跑服务端**：`core/src` 同时被 `desktop`（带渲染的客户端/本机房主）与 `server`（纯无头服务端）引用；权威判断在代码里俯拾皆是，例如 `Logic.update()` 中 `if(!net.client())` 才跑波次生成与 AI（`core/src/mindustry/core/Logic.java:520, 549, 599`），客户端只接受快照（`core/src/mindustry/core/NetClient.java:559-655`）。这意味着**不存在独立的“服务端模拟器”代码副本**，而是用 `net.server()/net.client()/headless` 等全局标志在同一份代码里分支。
- **实体种类多但共享大量行为**：48 个 `@Component` 组件被任意组合成约 50 种实体定义（`annotations/src/main/resources/classids.properties`），由注解处理器在编译期拼出 `mindustry.gen.*` 类，避免手写几十份重复的 `update/sync/read/write` 代码。
- **内容可扩展**：内置 498 个方块、65 种单位类型、54 种逻辑指令（用 `rg` 统计 `content/Blocks.java`、`content/UnitTypes.java`、`logic/LStatements.java` 得出），且方块与单位全部是 Java 对象字段（典型写法为 `new Conveyor("conveyor"){{ ...属性初始化... }}` 的匿名子类 + 实例初始化块，见 `core/src/mindustry/content/Blocks.java:1-40` 的导入与类声明、以及 `core/src/mindustry/world/blocks/distribution/Conveyor.java:26-60` 的构造器）；Mod 可通过 JSON/HJSON 内容文件、数据补丁（DataPatch）、JS 脚本或 Java 类扩展（`core/src/mindustry/mod/Mods.java:836-938`）。
- **多人可接受延迟但不接受作弊**：客户端通过高频 UDP 快照上报输入/位置（`NetServer.clientSnapshot`，`core/src/mindustry/core/NetServer.java:754-903`），服务端做速度与位置校验（`maxMove = elapsed/1000f * 60f * maxSpeed * 1.1f`，同文件 `848-851`）后广播实体快照。

### 1.2 顶层模块与目录职责

```
repos/12-mindustry
├─ annotations/                 编译期注解处理器（javapoet + javac 内部 API）
│   ├─ entity/EntityProcess     实体/组件/分组/池化/EntityMapping 生成（1070 行）
│   ├─ entity/EntityIO          实体二进制序列化、版本迁移、网络同步/插值生成（363 行）
│   ├─ remote/CallGenerator     @Remote → Call 方法 + *CallPacket 生成（395 行）
│   ├─ impl/StructProcess       @Struct → 位打包值类型
│   ├─ misc/LogicStatementProcessor  @RegisterStatement → LogicIO 读写生成
│   └─ resources/revisions/     43 个实体的历史版本 JSON（205 个文件）
├─ core/                        共享游戏逻辑
│   ├─ src/mindustry/core/      Logic(主循环)、World、Renderer、UI、NetServer、NetClient、ContentLoader
│   ├─ src/mindustry/entities/  组件 comp/、分组 GroupDefs、AI 控制器 types/、子弹 bullet/
│   ├─ src/mindustry/world/     Block/Tile/Build、blocks/（148 个方块实现类）、consumers/、modules/、draw/
│   ├─ src/mindustry/ai/        流场寻路 Pathfinder、HPA* 控制寻路 ControlPathfinder、BlockIndexer、WaveSpawner、RtsAI、BaseBuilderAI
│   ├─ src/mindustry/net/       Net、ArcNetProvider(LZ4+TCP/UDP)、Packets、NetworkIO、Administration
│   ├─ src/mindustry/io/        SaveIO/SaveVersion/SaveFileReader/TypeIO/JsonIO/MapIO 及 versions/Save1..13
│   ├─ src/mindustry/mod/       Mods、ContentParser、DataPatcher、Scripts(Rhino)、Plugin
│   ├─ src/mindustry/logic/     LExecutor、LAssembler、LStatements、LogicBlock
│   ├─ src/mindustry/maps/      planet/（Serpulo 755 行、Erekir 434 行生成器）、generators/、filters/
│   ├─ src/mindustry/game/      Rules、Team(s)、Universe、Saves、Schematic(s)、Waves、EventType
│   └─ assets/                  sprites/、bundles/(36 种语言)、shaders/、maps/(3 张内置地图/星球)、logicids.dat
├─ desktop/ ios/ android/ server/   平台壳（DesktopLauncher、ServerLauncher 等）
├─ tools/                       图集打包 ImagePacker、SchemaGenerator、ScriptMainGenerator、HeadlessSetup 等
└─ tests/                       JUnit 测试（10 个文件，含 PowerTests、PatcherTests、LogicTests、GenericModTest）
```

依赖方向是严格的单向：`annotations` 只依赖 javapoet/javac（`annotations/build.gradle`），其产物是 `mindustry.gen.*` 源码，被 `core` 的 `sourceSets.main.java.srcDirs` 追加进来参与同一轮编译（`core/build.gradle:1`）。`core` 不依赖各平台模块；平台模块依赖 `core`。README 也明言 `mindustry.gen` 在构建时生成、不在仓库中（`README.md:58-60`）。

### 1.3 入口与模块注册顺序

- 客户端入口 `desktop/src/mindustry/desktop/DesktopLauncher.java`（继承 `ClientLauncher`，实现 `Platform`），桌面 `SdlApplication` 启动时按 `glVersions` 从 OpenGL 4.6 一路回退到 2.0（Intel GPU 特判只允许 2.x，见同文件 `51-63`）。
- `ClientLauncher` 是真正的客户端装配者：在 `setup()` 里先注册计时器提供者 `Time.setDeltaProvider`，把帧时间换算为“60Hz 下的 delta”并夹在 `[0.0001, maxDeltaClient]`（`core/src/mindustry/ClientLauncher.java:84-87`，`maxDeltaClient = 4f` 见 `Vars.java:180`）；然后依次 `assets.load` 内容、加载 Mod 脚本、创建内容；最后按固定顺序注册六个 `ApplicationListener`：`logic → control → renderer → ui → netServer → netClient`（`ClientLauncher.java:177-182`）。
- 服务端入口 `server/src/mindustry/server/ServerLauncher.java`（`ServerLauncher.init()`，`40-84`）走同一套 `Vars.init()` 与内容加载，但 `headless = true`（`44`），并在监听器链上插入 `asyncCore.begin()` 与 `asyncCore.end()` 把物理异步任务包在 `Logic.update()` 之外：`asyncCore.begin() → logic → netServer → ServerControl → asyncCore.end()`（`ServerLauncher.java:75-79`）。客户端在 `ClientLauncher.update()` 里以同样方式包住 `super.update()`（`ClientLauncher.java:257-261`）。
- 全局状态容器是 `Vars` 的静态字段（`core/src/mindustry/Vars.java:266-303`）：`content`、`state`(GameState)、`world`、`logic`、`control`、`renderer`、`ui`、`net`、`netServer`、`netClient`、`pathfinder`、`controlPath`、`indexer`、`asyncCore`、`universe`、`mods` 等，在 `Vars.init()` 里按依赖顺序 new 出来（`Vars.java:311-394`）。这是典型的**全局服务定位器（Service Locator）**模式，代价是大量 `import static mindustry.Vars.*` 与静态可变状态，模块间的显式依赖边界很弱 `[归纳]`。

### 1.4 一次典型运行的控制流（高层）

每帧（客户端在 `ClientLauncher.update` 中，服务端由 `ApplicationCore` 驱动）：`asyncCore.begin()`（提交上一帧之后的物理/避让任务）→ `Logic.update()`（`Logic.java:502-621`）：触发 `Trigger.update` → `universe.updateGlobal()`（行星公转位置）→ 若 `state.isGame()` 且未暂停：累加模拟时钟 `state.tick += delta*60`（`527-528`）、`Time.update()`、`logicVars.update()`、天气/队伍 AI、波次计时、环境属性合成、`updateEntities()`（玩家→单位物理→效果→all→单位→电网→建筑→子弹/碰撞）→ `Trigger.afterGameUpdate`；随后 `Renderer.draw()`（排序绘制各层）、`NetServer.update()`（服务端广播快照）或 `NetClient.update()`（客户端收包/插值）；最后 `asyncCore.end()`。

**设计要点**：`Logic` 头部注释明确写着“不保存任何游戏状态；不应调用外部方法改状态，而应发事件”（`core/src/mindustry/core/Logic.java:29-36`）。但实际代码里 `Logic` 同时承担了事件订阅者（构造函数里大量 `Events.on(...)`，`39-249`）和每帧主动更新者，游戏状态集中在 `GameState`/`World`/`Tiles`/`Groups`。这是一个“事件总线 + 全局静态状态”的混合体，而不是严格 ECS。

### 1.5 全模块覆盖表（每个顶层模块/核心 package 一行）

| 模块 / 目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `core/src/mindustry/core/` | 主循环、全局状态、渲染/UI/网络/内容装配 | `Logic.java`(627)、`GameState.java`(122)、`NetServer.java`(1490)、`NetClient.java`(837)、`ContentLoader.java`(395)、`Renderer.java`(652)、`World.java`(696) | 是（Logic/GameState/ContentLoader 全文；NetServer/NetClient 分段覆盖主路径与全部快照/同步段） | 单线程变步长主循环；帧内固定阶段顺序；`PerfCounter` 分段计时 | 帧内阶段显式排序 + 分段计时器；`GameState.State` 三态 |
| `core/src/mindustry/annotations`（独立 `annotations/` 模块） | 编译期元编程：实体类、IO、网络 Call、Struct、逻辑语句、资源加载 | `EntityProcess.java`(1070)、`EntityIO.java`(363)、`CallGenerator.java`(395)、`StructProcess.java`(207)、`LogicStatementProcessor.java`(106)、`Annotations.java`(260) | 是 | javac 三轮注解处理 + javapoet 生成 `mindustry.gen.*` 与 `Call`；`classids.properties` 保持 ID 稳定；版本化 IO 由历史 revision JSON 驱动 | “编译期生成横切代码”替代运行时代理/反射；版本迁移由构建期代码生成 |
| `core/src/mindustry/entities/` | 实体组件、分组、工具（碰撞、索敌、预测、伤害） | `EntityGroup.java`(360)、`GroupDefs.java`(17)、`comp/*`(50 个组件，`BuildingComp` 2317、`UnitComp` 1007)、`units/AIController.java`、`units/UnitController.java`、`units/BuildPlan.java`、`EntityCollisions.java` | 是（EntityGroup/GroupDefs/SyncComp/PosComp/AIController/UnitController 全文；BuildingComp/UnitComp 分段精读） | 组件拼装生成类；连续数组 + swap-remove + IntMap + QuadTree；延迟池回收 | `@EntityDef`/`@Component` 编译期组合；EntityGroup 的索引/删除/池化细节 |
| `core/src/mindustry/ai/` | 寻路、索引、波次、敌方 AI | `Pathfinder.java`(747)、`ControlPathfinder.java`(1686)、`PathfindQueue.java`、`BlockIndexer.java`(664)、`WaveSpawner.java`(249)、`RtsAI.java`(365)、`BaseBuilderAI.java`(265)、`UnitGroup.java`(186)、`types/*`(17 个控制器) | 是（ControlPathfinder/Pathfinder/PathfindQueue/WaveSpawner 分段全覆盖；CommandAI 主流程；RtsAI/UnitGroup 头部） | 流场寻路（后台线程）与 HPA* 控制寻路（12×12 簇、12ms 预算）双轨；`BlockIndexer` 按 `BlockFlag` 索引 | 后台线程预算制（`maxUpdate`）+ `completeWeights` 双缓冲；请求缓存与失效降级 |
| `core/src/mindustry/world/` | 方块与瓦片模型、建造、148 个方块实现、消耗者、模块、绘制 | `Tile.java`(942)、`Block.java`(1709)、`Build.java`(321)、`blocks/*`(148 个类)、`consumers/Consume.java`、`modules/ItemModule|LiquidModule|PowerModule`、`draw/*`、`meta/BlockFlag` | 是（Tile/Build 分段，Conveyor/Router/GenericCrafter/PowerGraph/ItemModule 精读） | 单一 `Tile` 网格 + 中心/代理多方块；`Consume` 两级效率计算；可选模块位掩码 | `Consume.efficiency()` 组合式消耗模型；方块“数据即 Java 对象” |
| `core/src/mindustry/world/blocks/distribution/` 与 `liquid/` | 传送带、路由器、桥、质量发射器、管道 | `Conveyor.java`、`Router.java`、`Duct.java`、`StackConveyor.java`、`ItemBridge.java`、`MassDriver.java`、`Conduit.java` | 是（Conveyor、Router 精读） | 传送带用 0–1 归一化位置 `ys[]` + `itemSpace=0.4`、容量 3；路由器按物品 ID 轮转邻居 `cycles[id]` | 归一化槽位移动 + 邻接缓存 `proximity` 的物品交接协议 `acceptItem/handleItem` |
| `core/src/mindustry/world/blocks/power/` | 电网与发电/电池 | `PowerGraph.java`(389)、`PowerNode.java`、`PowerDistributor.java`、`Battery.java`、`SolarGenerator.java` 等 | 是（PowerGraph 全文） | 每个连通分量一个 `PowerGraph`，由 `PowerGraphUpdater` 实体每帧更新；缺口用电池按比例补，盈余按缺失比例充；`coverage = min(1, produced/needed)` | 图重建用 BFS `reflow/remove`；电池按百分比比例分配（无优先级队列） |
| `core/src/mindustry/world/blocks/production/`、`storage/`、`units/`、`defense/`、`logic/` | 生产链、核心/仓储、单位工厂、炮塔、逻辑块 | `GenericCrafter.java`、`CoreBlock.java`(987)、`UnitFactory.java`、`Turret.java`(886)、`LogicBlock.java`(953)、`UnitAssembler.java`(791) | 部分（GenericCrafter、LogicBlock 核心段精读） | `Consume[]` 驱动生产；`CoreBlock` 是物品汇聚点；`LogicBlock` 以 `LExecutor` 单步执行 40 条/帧 | `Consume` + `efficiency` 抽象；逻辑处理器算力上限 |
| `core/src/mindustry/ai/types/`（单位 AI 控制器） | 地面/飞行/矿工/建造/维修/自爆/指挥/逻辑 AI | `CommandAI.java`(608)、`BuilderAI.java`(265)、`GroundAI.java`、`FlyingAI.java`、`MinerAI.java`、`RepairAI.java`、`LogicAI.java`、`PrebuildAI.java`(250) | 部分（CommandAI/GroundAI/NoAI/逻辑 AI 片段 + AIController 全文） | `AIController.updateUnit()` 模板方法：visuals→targeting→movement；`Fallback` 机制 | 小控制器 + 有限状态、定时重索敌；命令/姿态用数据（`UnitCommand/UnitStance`） |
| `core/src/mindustry/net/` | 网络传输、包、流、管理 | `Net.java`(484)、`ArcNetProvider.java`(638)、`NetConnection.java`(138)、`NetworkIO.java`(254)、`Packets.java`(197)、`Administration.java`(772)、`Streamable.java` | 是（Net/ArcNetProvider 序列化器/NetConnection/NetworkIO 精读） | Arc 的 TCP+UDP；LZ4 压缩（<36 字节不压、StreamChunk 不压）；分块流 `StreamBegin/StreamChunk`（`maxTcpSize=1100`）；`@Remote` 生成的 `*CallPacket` | 按包大小自动选择压缩阈值；世界/资产用分块流分阶段握手 |
| `core/src/mindustry/io/` | 存档/地图 IO、版本迁移、类型序列化 | `SaveIO.java`(204)、`SaveVersion.java`(677)、`SaveFileReader.java`(222)、`TypeIO.java`(1469)、`JsonIO.java`(345)、`MapIO.java`(276)、`versions/Save1..13` | 是（SaveIO 全文，SaveVersion/TypeIO 关键方法精读） | MSAV 头 + 版本区段（meta/patches/content/map/entities/markers/custom）；内容按名字映射；实体按 `classId` + 各自 revision | 区域分块 + 名字重映射兼容 Mod；备份回读；自定义块钩子 |
| `core/src/mindustry/mod/` | Mod 加载、JSON 内容解析、数据补丁、JS 脚本 | `Mods.java`(1517)、`ContentParser.java`(1496)、`DataPatcher.java`(920)、`Scripts.java`、`ModClassLoader.java` | 部分（Mods.loadContent/loadModPatches、ContentParser.parse、Scripts 头部精读） | 先跑 Java 类 Mod，再按 `ContentType.all` 顺序扫描 `content/<folder>` 的 json/hjson；支持 `contentOrder`；补丁可改内置内容 | 内容注册表“按类型有序 + 名字即 ID”；补丁系统 |
| `core/src/mindustry/game/` | 规则、队伍、战役宇宙、存档槽、蓝图、波次 | `Rules.java`(443)、`Team.java`(183)、`Teams.java`(540)、`Universe.java`(303)、`Saves.java`(502)、`Schematic.java`(158)、`Schematics.java`(773)、`Waves.java`(443)、`EventType.java`(847) | 是（Universe/Team/Schematic 全文，Rules/Teams/Sector 主段） | 256 队伍；`Universe.runTurn()` 回合制宏观结算；蓝图用 `Stile[]` + `Base64Coder` | 宏观“回合结算”与微观实时模拟分层；`Rules` 数据化 |
| `core/src/mindustry/type/` | 内容类型：物品、液体、单位、星球、扇区、天气、状态等 | `Planet.java`(718)、`Sector.java`(304)、`UnitType.java`(2065)、`Weather.java`、`StatusEffect.java`、`Item.java` | 部分（Planet 头部、Sector 全文、UnitType 关键段） | `UnlockableContent` 体系；星球网格 `PlanetGrid`；`Sector` = 球面多边形 + 独立存档 | 星球-扇区-存档三级拆分 |
| `core/src/mindustry/maps/` | 星球生成器、通用生成器、后处理滤镜 | `planet/SerpuloPlanetGenerator.java`(755)、`planet/ErekirPlanetGenerator.java`(434)、`generators/BaseGenerator.java`(306)、`generators/BasicGenerator.java`(491)、`filters/*`(18 个) | 部分（Serpulo/Erekir 噪声段、BaseGenerator 基地生成） | 3D 球面噪声定生物群系 + 2D 多频噪声刷细节 + `Astar`/`brush` 挖洞铺路 | 噪声参数集中成公开字段便于调参；敌方基地由社区蓝图拼装 |
| `core/src/mindustry/logic/` | 逻辑处理器 VM、汇编器、指令集 | `LExecutor.java`(2425)、`LAssembler.java`、`LStatements.java`(2598)、`LStatement.java`、`LogicIO`(生成) | 部分（runOnce/UnitBindI/UnitLocateI 片段） | 每条指令一个 `LInstruction` 子类；`@RegisterStatement` 生成文本读写 | 文本 ↔ 指令对象的注解生成互转 |
| `core/src/mindustry/graphics/` | 分层渲染、缓存、光照、小地图、3D 星球 | `BlockRenderer.java`(973)、`FloorRenderer.java`、`LightRenderer.java`、`CacheLayer.java`、`BuildingCacheLayer.java`、`Layer.java`、`MultiPacker.java`、`g3d/*` | 部分（BlockRenderer/FloorRenderer/Layer/CacheLayer 核心段） | 地块层用 `ChunkMesh[chunks][30×30]` 网格缓存；静态建筑用 `SpriteCache` 分块缓存；固定 `Layer` z 序 | 30×30 分块 + 脏标记重缓存；层序集中为常量 |
| `core/src/mindustry/async/` | 异步物理与避让 | `AsyncCore.java`(92)、`PhysicsProcess.java`(262)、`AvoidanceProcess.java`(112) | 是（AsyncCore/PhysicsProcess 全文） | 四层独立 `PhysicsWorld` 并行 + `begin/end` 夹逼；主线程搬运位移 | “后台只算副本、主线程搬运结果”的无锁数据流 |
| `core/src/mindustry/ui/`、`input/` | 界面与输入 | `InputHandler.java`(2561)、`DesktopInput.java`(1044)、`MobileInput.java`(1121)、`fragments/*`、`dialogs/*` | 否（仅目录级与调用点） | Arc Scene UI；输入转换为 `BuildPlan`、`UnitCommand`、快照中的 `plans/pointer` | 输入→命令→快照上报的单一通道（见 10.4） |
| `core/src/mindustry/audio/`、`service/`、`editor/` | 音频、平台服务（Steam/成就）、地图编辑器 | `SoundControl.java`、`GameService.java`、`MapEditor.java` | 否 | 与核心循环弱耦合 | — |
| `core/assets/` | 图集、语言包（36 个 bundle）、着色器、内置地图/星球 | `bundles/bundle*.properties`、`sprites/`、`shaders/`、`maps/{serpulo,erekir,default}`、`logicids.dat` | 部分 | 资源经 `tools:pack` 打包为 `.aatls` 图集；地图即 MSAV | 语言包按 key 扁平化；逻辑 ID 表作为二进制资源 |
| `desktop/`、`server/`、`ios/`、`android/` | 平台壳 | `DesktopLauncher.java`、`server/.../ServerLauncher.java`、`ServerControl.java`、`ios/.../IOSLauncher`、`android/.../AndroidLauncher` | 部分（DesktopLauncher/ServerLauncher 头部） | 桌面 SDL+OpenGL，服务端纯无头 `headless=true` 复用全部 core 逻辑 | 同一模拟核心多平台壳；服务端只多挂 `ServerControl` |
| `tools/` | 开发工具 | `ImagePacker.java`、`IconConverter.java`、`SchemaGenerator.java`、`ScriptMainGenerator.java`、`HeadlessSetup.java`、`MapFixer.java` | 否 | 图集打包、Mod Schema 生成、脚本主类生成 | `SchemaGenerator` 可为内容型 Mod 生成 JSON Schema `[推断]` |
| `tests/` | JUnit 测试 | `power/PowerTests.java`、`PatcherTests.java`、`GenericModTest.java`、`LogicTests.java`、`DataAssetTests.java` 等 10 个文件 | 否（仅文件清单） | 用 `HeadlessSetup` 启动无头游戏后断言 | 无头模式可作集成测试宿主 |

## 2. 核心模拟循环与时间调度

### 2.1 主循环骨架：单线程“每帧一次”的变步长模拟

Mindustry 没有传统意义上的“固定步长逻辑 tick 循环”。游戏逻辑直接挂在渲染/应用帧回调上，用帧间隔换算出的 `Time.delta`（单位为“帧”，1 帧 = 1/60 秒）驱动所有模拟。`ClientLauncher.setup()` 把 Arc 的 `Time.setDeltaProvider` 设为 `graphics.getDeltaTime() * 60f`，并 `Mathf.clamp(result, 0.0001f, maxDeltaClient)`（`core/src/mindustry/ClientLauncher.java:84-87`）。这意味着：

- 正常 60FPS 时 `Time.delta == 1`；120FPS 时约 0.5；低帧率时被截断到 `maxDeltaClient = 4f`（`core/src/mindustry/Vars.java:180`），防止“一帧跳过 4 帧以上物理”，代价是游戏在极低帧率下会变慢而不是精确追上 `[归纳]`。
- 所有“每秒多少”的换算都以 60 为基准：例如生产进度 `progress += getProgressIncrease(craftTime)`（`core/src/mindustry/world/blocks/production/GenericCrafter.java:237-240`），效率乘 delta 的 `edelta() = efficiency * delta()`（`core/src/mindustry/entities/comp/BuildingComp.java:1933-1935`），传送带 `moved = speed * edelta()`（`core/src/mindustry/world/blocks/distribution/Conveyor.java:266`）。
- `state.tick` 是 `double` 累加器：`state.tick += delta * 60f`（`core/src/mindustry/core/Logic.java:527-528`），仅用于状态显示/模运算（如方块状态闪烁 `(state.tick / 30f) % 1f`，`BuildingComp.java:651`）与服务器状态同步（`NetworkIO.writeWorld` 写下 `state.tick`，`core/src/mindustry/net/NetworkIO.java:56`），**不是**逻辑步数。
- `EntityGroup` 里其实预留了 `fixedUpdate(int targetUps, int maxUpdatesPerFrame)`（`core/src/mindustry/entities/EntityGroup.java:101-145`），能把一个实体组以固定频率更新并临时切换 `Time.delta`，但用 `rg fixedUpdate\(` 全仓检索只有定义处出现，**当前未被任何系统调用**——属于“有固定步长基础设施但主循环没有采用”的现状，这一点对自研项目很有参考价值（见第 12 章）。

`Logic.update()` 的精确骨架（`core/src/mindustry/core/Logic.java:502-621`）：

```java
PerfCounter.frame.end(); PerfCounter.frame.begin();
PerfCounter.stateUpdate.begin();
Events.fire(Trigger.update);
universe.updateGlobal();                                  // 行星公转位置，每帧
if(Core.settings.modified() && !state.isPlaying()){ netServer.admins.forceSave(); Core.settings.forceSave(); }
boolean runStateCheck = !net.client() && !world.isInvalidMap() && !state.isEditor() && state.rules.canGameOver;
if(state.isGame()){
    if(!net.client()) state.enemies = Groups.unit.count(u -> u.team() == state.rules.waveTeam && u.isEnemy());
    if(!state.isPaused()){
        Events.fire(Trigger.beforeGameUpdate);
        float delta = Core.graphics.getDeltaTime();
        state.tick += Float.isNaN(delta) || Float.isInfinite(delta) ? 0f : delta * 60f;
        state.updateId ++;
        state.teams.updateTeamStats();                    // 按队伍重算单位/核心/玩家缓存
        MapPreviewLoader.checkPreviews();
        if(state.rules.fog) fogControl.update();
        if(state.isCampaign()){ state.rules.sector.info.update(); universe.update(); }
        Time.update();                                    // 推进 Time.time / delta / 延迟任务
        logicVars.update();                               // 全局逻辑变量（@time 等）
        if(!net.client() && !state.isEditor()){ updateWeather(); ...队伍 AI（BaseBuilderAI/RtsAI/prebuildAi）... }
        if(!state.isEditor()) state.rules.objectives.update();
        if(state.rules.waves && state.rules.waveTimer && !state.gameOver){ ...倒计时... }
        if(!net.client() && state.wavetime <= 0 && state.rules.waves) runWave();
        state.envAttrs.clear(); state.envAttrs.add(state.rules.attributes);
        Groups.weather.each(w -> state.envAttrs.add(w.weather.attrs, w.opacity));
        updateEntities();
        Events.fire(Trigger.afterGameUpdate);
    }
    if(runStateCheck) checkGameState();
}
PerfCounter.stateUpdate.end(PerfCounter.entityUpdate.latestValueNs());
```

几个值得注意的事实：

1. **暂停即“整段跳过”**：`state.isPaused()` 为真时上述整块都不执行（`Logic.java:524`），但 `else if(netServer.isWaitingForPlayers() ...)` 分支仍会跑了一个空状态检查。暂停是 `GameState.State` 三态之一（`core/src/mindustry/core/GameState.java:119-121`：`paused, playing, menu`）。
2. **客户端在 `Logic.update` 里几乎不模拟**：客户端只做 `updateEntities`（本地玩家单位预测/插值）与 UI 相关更新；`runWave`、天气、队伍 AI 都有 `!net.client()` 守卫（`Logic.java:520, 549, 599`），服务端通过快照把结果同步过来。
3. **`state.updateId` 每帧自增**（`Logic.java:529`），被用作缓存失效键，例如路径请求里判断是否本帧更新过（`ControlPathfinder.getPathPosition` 中 `request.lastUpdateId = state.updateId`，`core/src/mindustry/ai/ControlPathfinder.java:1202`）。

### 2.2 系统执行顺序（`updateEntities`）

`Logic.updateEntities()`（`core/src/mindustry/core/Logic.java:464-500`）把一帧内实体侧的更新顺序写死为：

| 阶段 | 调用 | 说明 |
|---|---|---|
| 池回收 | `Groups.updatePooling()` | 释放上一帧 `Groups.queueFree(...)` 入队的可池化实体（生成的 `Groups` 类里实现，见 `EntityProcess.java:693-718`） |
| 物理 | `Groups.bullet.updatePhysics(); Groups.unit.updatePhysics();` | 调 `EntityCollisions.updatePhysics`，对 `spatial=true` 的组做四叉树碰撞/分块物理（`EntityGroup.java:84-86`） |
| 玩家/效果 | `Groups.player.update(); Groups.effect.update();` | 玩家输入状态、特效 |
| 其余全部 | `if(!editor) Groups.all.update();` | `all` 组排除了 Unit/Bullet/EffectState/Player/PowerGraphUpdater（`core/src/mindustry/entities/GroupDefs.java:7`），所以这里主要是 Decal、Fire、Puddle 等 |
| 单位 | `Groups.unit.update()` | 每个单位 `type.update(self())` → `controller.updateUnit()`（`UnitComp.java:665, 859-861`） |
| 电网 | `Groups.powerGraph.update()` | 每个 `PowerGraph` 一个 `PowerGraphUpdater` 实体，执行 `PowerGraph.update()`（`core/src/mindustry/world/blocks/power/PowerGraph.java:31-35, 216-257`） |
| 建筑 | `Groups.build.update()` | 每个建筑 `updateConsumption()` → `updateTile()`（`BuildingComp.java:2270-2282`） |
| 子弹 | `Groups.bullet.update(); Groups.bullet.collide();` | 子弹移动与碰撞检测分开，便于先全移后统一碰撞 `[归纳]` |

编辑器中只更新玩家单位与核心生成单位（`Logic.java:479-483`）。每段都包在 `PerfCounter` 计时器里（如 `PerfCounter.buildingUpdate.begin()/end()`，`Logic.java:486-492`），客户端 UI 可显示各阶段耗时（`PerfCounter` 字段与 `ClientLauncher.java:274-282` 的 `other` 扣减逻辑）。这是很实用的“内置性能剖析”设计：**分段计时器常驻、按帧滑动平均**。

### 2.3 时间、延迟任务与倍速

- `Time.update()` 在 `Logic.update` 中推进 Arc 的 `Time.time/timeNanos` 并执行 `Time.run(...)` 调度的任务；全仓有 65 处 `Time.run/Time.runTask` 调用（`rg` 统计），典型如 `Logic.gameOver` 延迟 3 秒弹重开界面 `Time.run(60f * 3f, () -> ui.restart.show(winner))`（`Logic.java:438`），队伍毁灭时把单位死亡随机摊到 0–5 秒 `Time.run(Mathf.random(0f, 60f * 5f), ...)`（`core/src/mindustry/game/Teams.java:356`）。`Logic.reset()` 会 `Time.clear()` 清空全部延迟任务（`Logic.java:301`），防止旧局任务污染新局。
- 全局事件用 `Events.fire(Trigger.xxx)` + `Events.on(EventType.Xxx.class, ...)`，全仓约 181 处订阅/注册（`rg` 统计）。触发点包括 `Trigger.update / beforeGameUpdate / afterGameUpdate / draw / drawOver / preDraw / postDraw / newGame` 等，定义在 `core/src/mindustry/game/EventType.java`。事件总线让 `Logic` 与各子系统解耦（如 `BlockDestroyEvent` 触发计划重建、`SaveLoadEvent` 同步战役状态），但也形成了“隐式调用链”，读代码时必须全局搜索监听者 `[归纳]`。
- **建筑级倍速**：`BuildingComp` 有 `timeScale / timeScaleDuration`（`BuildingComp.java:99-100`），`delta()` 返回 `Time.delta * timeScale`（`1929-1932`），`update()` 里每帧 `timeScaleDuration -= Time.delta` 到期后恢复 1（`2273-2275`）。例如过载投影器/加速类效果只影响单个建筑而不是全局时间。
- **固定间隔任务（服务端网络）**：`NetServer` 用 `Timekeeper.ofSeconds(6f)` 等间隔器控制方块同步 6 秒一次、血量 0.5 秒一次、建造预览 0.5 秒一次（`core/src/mindustry/core/NetServer.java:41-44`），并在 `sync()` 里以 `snapshotInterval` 配置控制实体快照频率（`1310-1344`）。
- **后台线程任务**：`Vars.mainExecutor`（`Vars.java:264` 指向 `Core.executor`）用于音乐加载、寻路预计算、`UnitGroup.calculateFormation`、编队压缩等；`AsyncCore` 用固定线程池专门跑 `PhysicsProcess` 与 `AvoidanceProcess`（见 2.4 与第 8 章）。

### 2.4 异步物理与双缓冲：`AsyncCore`

`core/src/mindustry/async/AsyncCore.java:12-92` 定义每帧三拍：

1. `begin()`：对所有 `AsyncProcess` 同步调 `begin()`（主线程准备输入数据并提交任务到线程池，线程池大小为 `processes.size`，线程名 `"AsyncLogic-Thread"`，`AsyncCore.java:50-64`）。
2. 主线程 `super.update()` 跑 `Logic`、渲染等。
3. `end()`：`complete()` 用 `future.get()` 等待所有任务完成，再同步调 `end()` 刷回结果（`AsyncCore.java:68-91`）。

`PhysicsProcess`（`core/src/mindustry/async/PhysicsProcess.java`）把单位划为 4 个互不交互的碰撞层：`layerGround=0, layerLegs=1, layerFlying=2, layerUnderwater=3`（`20-25`），每层一个 `PhysicsWorld` 各自在 `mainExecutor` 上跑一次迭代（`desktopIterations = mobileIterations = 1`，`19`），用 `QuadTree<PhysicsBody>` 做圆-圆碰撞，按质量比例推开并以 `scl = 1.25f` 软化（`164-251`）。关键同步设计在 `begin()`（`52-120`）：它先等待上一帧提交的 futures（`futures.items[i].get()`），再把 `body.x - ref.startX` 的位移通过 `entity.move(dx, dy)` 写回单位，然后重置 `startX/startY = entity.x/y` 并重新提交本帧的 `world.update()`。也就是说**物理线程只读写自己拷贝的 `PhysicsBody`，主线程负责搬运位移**，避免并发读写实体。客户端上只有本地单位 `body.local = true`（`94, 203-204`），其他单位由服务器同步。`AvoidanceProcess` 同样用两个 `int[]` 缓冲区 + `volatile boolean swap` 做双缓冲，把单位避让势场在后台线程算出后整块替换（`core/src/mindustry/async/AvoidanceProcess.java:12-36`）。

## 3. 世界生成与环境模拟

### 3.1 网格世界模型

世界是二维 `Tiles` 网格，`Tile.array() = x + y * world.tiles.width`（`core/src/mindustry/world/Tile.java:77-79`）作为扁平索引。`Tile` 只有 8 个实例字段（`Tile.java:34-45`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `data, floorData, overlayData` | `byte` | 给特定方块的额外数据；只有 `Block#saveData` 为真才存档（注释 `Tile.java:32-38`） |
| `extraData` | `int` | “更多数据”，注释说明利用 Java 对象 8 字节对齐的空隙“不额外增加内存开销” |
| `build` | `Building`（可空） | 该格上的建筑实体；多方块只有中心格持有真实实体，其余格是同一引用的代理（`Tile.java:259-293`） |
| `x, y` | `short` | 坐标（short 限制地图边长 ≤ 32767） |
| `block` | `Block` | 墙/建筑层；无建筑时为 `Blocks.air` |
| `floor / overlay` | `Floor` | 地面层与地表覆盖层（矿石、苔藓等） |
| `changing` | `boolean` | 防止重入更新的标志（`setBlock` 里 `changing = true/false`，`240, 296`） |

`pos()` 返回 `Point2.pack(x, y)`（把两个 short 打包进一个 int，`Tile.java:73-75`），`world.build(pos)` 等接口直接用打包坐标定位，节省网络与存档带宽。`World.loadMap/loadSector` 负责加载并触发 `WorldLoadEvent`（`core/src/mindustry/core/World.java:261-265, 345-349`）。

### 3.2 瓦片变更事件链（世界模型的核心不变量）

`Tile.setBlock(Block type, Team team, int rotation, Prov<Building> entityprov)`（`Tile.java:240-299`）的流程是：

1. 若新旧任一方是 `isStatic()`（静态墙/环境块），先 `recache()` 与 `recacheWall()`（`243-246`）。
2. `preChanged()`（`609-643`）：对新方块发 `TilePreChangeEvent`（`BlockIndexer`、`Pathfinder` 监听它移除旧索引/旧近邻标志），调用旧建筑的 `onRemoved()`、`removeFromProximity()`，多方块的其余 3/8 格手动清空并各自触发 `firePreChanged()/fireChanged()`。
3. 赋值 `this.block = type`，`changeBuild(...)`（`645-670`）：旧建筑 `remove()` 并通知其四周边缘建筑重算 `updateProximity()`；新方块 `hasBuilding()` 时用 `entityprov.get().init(this, team, block.update && !state.isEditor(), rotation)` 创建并可能加入更新组。
4. 多方块两遍循环：第一遍把覆盖格 `setBlock(Blocks.air)`，第二遍把 `other.build = entity; other.block = block` 设成代理（`260-293`）。
5. `changed()`（`672-693`）：更新自身/邻近建筑的贴靠关系（`updateProximity()`），`fireChanged()` 发 `TileChangeEvent`，若为静态块再 `recache()`；最后 `block.blockChanged(this)`。

这意味着**每次放/拆方块都会广播两次事件**：`TilePreChangeEvent` 与 `TileChangeEvent`。订阅者包括 `BlockIndexer`（维护按队伍×`BlockFlag` 的方块索引、损毁方块列表、矿石象限表，`core/src/mindustry/ai/BlockIndexer.java:53-69`）、`Pathfinder`（把方块变化写进 packed tile 位图并标记 `needsRefresh`，`core/src/mindustry/ai/Pathfinder.java:150-213`）、`ControlPathfinder`（集群内外边重算，`core/src/mindustry/ai/ControlPathfinder.java:353-400`）和渲染层的 `BlockRenderer`（区块标脏）。代价是**任何一次建造都会触发四套索引更新**，所以 `Pathfinder` 特意把实际刷新节流到 `refreshIntervalMs = 100ms` 并合并到 `needsRefresh` 一个布尔标志（`Pathfinder.java:111, 188-195`）`[归纳]`。

### 3.3 程序化地形生成管线

Mindustry 的地图不是噪声直接铺满，而是分三层：

1. **星球尺度的程序化扇区**：`Planet` 持有 `PlanetGrid`（正二十面体/测地网格）与 `sectors` 数组（`core/src/mindustry/type/Planet.java:49-53, 228-235`），每个 `Sector` 对应球面上一块多边形（`core/src/mindustry/type/Sector.java:26-46`）。`PlanetGenerator` 基类提供 `generateSector/onSectorCaptured/onSectorLost/beforeSaveWrite` 钩子（`core/src/mindustry/maps/generators/PlanetGenerator.java:29-45`）以及 `generate(Tiles, Sector, WorldParams)` 入口（`182-201`）。
2. **高度/温度/湿度等球面噪声场**：例如 `SerpuloPlanetGenerator.rawHeight(Vec3)` 用 `Mathf.pow(Simplex.noise3d(seed, 7, 0.5f, 1f/3f, ...) * heightScl, 2.3f)` 再与水偏移归一（`core/src/mindustry/maps/planet/SerpuloPlanetGenerator.java:62-69` 附近），温度/焦油分别用 `Simplex.noise3d(seed, 7, 0.56, ...)` 与 `Ridged.noise3d(seed+1, ..., 2, 22) > 0.31` 判定（`187-205`）；`ErekirPlanetGenerator` 参数一栏写得很清楚：`heightScl=0.9, octaves=8, persistence=0.7, heightPow=3, heightMult=1.6`（`core/src/mindustry/maps/planet/ErekirPlanetGenerator.java:19`），用 `Simplex.noise3d(seed, octaves, persistence, 1f/heightScl, ...)`（`57`）。
3. **扇区内 2D 装饰**：`SerpuloPlanetGenerator.generate()` 先利用 `BaseGenerator` 的 `pathfind/brush` 画洞穴与道路（`SerpuloPlanetGenerator.java:243-300`，其中 `brush(pathfind(x1,y1,x2,y2, tile -> (tile.solid()?50f:0f) + noise(...)*500, Astar.manhattan), stroke)`），再用多个 `noise(x, y, octaves, falloff, scl, mag)` 阈值在 2D 坐标上刷地块、矿脉、液体（如 Erekir 的 `if(noise(x+782, y, 7, 0.8f, 280f, 1f) > 0.62f)`，`ErekirPlanetGenerator.java:131-142`）。扇区入口 `Sector` 的种子来自 `sector.id`，例如 `float rr = Simplex.noise2d(sector.id, 2f, 0.6f, 1f/7f, x, y) * 0.1f`（`SerpuloPlanetGenerator.java:434-435`），保证同一扇区可重复生成。

此外 `BaseGenerator`（`core/src/mindustry/maps/generators/BaseGenerator.java`）还负责生成敌方基地：按难度 `difficulty` 对 `BaseRegistry` 里由玩家社区/内置蓝图生成的 `Schematic` 部件做加权随机摆放（`BaseGenerator.java:47-100`），并用 `Astar.pathfind` 从基地铺一条到出生点的“可通行走廊”`[归纳]`（`157` 行附近可见 `Astar.pathfind(tile, spawn, ...)`）。地图文件本身也复用存档容器（`MSAV` 头 + 区域），`MapIO` 读元数据与预览（`core/src/mindustry/io/MapIO.java:38-47, 74-113`）。已有地图经 `filters/` 下的 18 个滤镜（`NoiseFilter`、`RiverNoiseFilter`、`OreFilter`、`MedianFilter`、`MirrorFilter`、`TerrainFilter`、`LogicFilter` 等）再做后处理。

### 3.4 环境因素（天气、环境属性、光照）

- 天气是`Rules.weather` 列表，`Logic.updateWeather()` 按冷却与时长随机触发生成事件：`entry.cooldown -= Time.delta`，到期后 `Call.createWeather(entry.weather, entry.intensity, duration, dirx, diry)`（`core/src/mindustry/core/Logic.java:376-391`）。天气实体（`WeatherStateComp`）在服务端更新，客户端只接收快照。
- 每帧环境属性合成：`state.envAttrs.clear(); add(rules.attributes); Groups.weather.each(w -> add(w.weather.attrs, w.opacity))`（`Logic.java:603-606`），单位/建筑读取 `envAttrs` 得到移动速度、飘浮、视野等修正 `[推断]`：基于 `Attributes` 的 `add(attrs, opacity)` 按权重混合。
- 光照和昼夜：`Universe.update()` 按扇区当前受到的光照 `state.getSector().getLight()` 映射到 `state.rules.ambientLight.a`，并开关 `rules.lighting`（`core/src/mindustry/game/Universe.java:87-96`）；星球公转位置由 `updateGlobal()` 每帧重算（`Universe.java:40-60`）。
- 摄像机黑暗度（战役的“无人区/未探索”）由 `World.getDarkness(x,y)` 提供（`core/src/mindustry/core/World.java:484`），会被建造合法性检查引用：`world.getDarkness(x, y) >= 3` 时不可建造（`core/src/mindustry/world/Build.java:228-231`）。
## 4. 实体、AI 与任务系统

### 4.1 实体表示：编译期“组件拼装类”（不是运行时 ECS）

Mindustry 的实体是**编译期生成的普通 Java 类**，不是运行时组件容器。每个 `@Component` 抽象类（48 个，均位于 `core/src/mindustry/entities/comp/`）只声明字段与方法（方法体写 `self()` 表示“宿主实体”），注解处理器 `EntityProcess` 在 3 轮注解处理中：

1. **第 1 轮**（`annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:65-229`）：为每个组件生成 `Xxxc` 接口（如 `Unitc`、`Buildingc`），把组件里所有字段生成 getter/setter 抽象方法，方法体文本暂存到 `methodBlocks` 并用正则把 `self()` 替换成 `this`（`91-97`）。
2. **第 2 轮**（`231-826`）：对每个 `@EntityDef` 定义，收集它声明的组件及其接口依赖闭包、匹配到的分组（`GroupDef` 的 value/exclude 过滤，`273-274`），把所有组件字段合并成一个类（`339-402`），把方法合并去重后从 `methodBlocks` 取出方法体拼成实现（`430-613`）；对有 `@SyncField` 的 float 字段额外生成 `_TARGET_` 与 `_LAST_` 两个 `transient` 字段（`386-401`）供网络插值；调用 `EntityIO` 生成 `write/read/writeSync/readSync/writeSyncManual/readSyncManual/interpolate/snapSync/snapInterpolation/afterSync`（`421-423`）；`pooled = true` 的实体实现 `Poolable` 并生成 `reset()` 与 `create()`（`616-646`），`remove()` 里追加 `Groups.queueFree(this)` 延迟到下一帧开头回收（`606-608`），保证本帧迭代安全；最后生成分组索引字段 `index__<group>`（`650-658`）。
3. **第 3 轮**（`827-...`）：生成最终的 `mindustry.gen.*` 实体类，实现接口与 `Entityc` 的 `add/remove/update` 等方法体。

举例：`@EntityDef({Unitc.class, Mechc.class}) UnitType mace, dagger, ...`（`core/src/mindustry/content/UnitTypes.java:34`）声明了一组“机甲类”单位的组件集合；`UnitComp` 是 `@Component(base = true)`（`core/src/mindustry/entities/comp/UnitComp.java:37`），`MechComp`、`Legsc`、`PayloadComp`、`TankComp`、`CrawlComp`、`WaterMovec`、`BlockUnitc` 等则按机型叠加（`UnitTypes.java:40-93`）。`BuildingComp` 较特殊：`@EntityDef(value = {Buildingc.class}, excludeGroups = {"all"}, isFinal = false, genio = false, serialize = false)`（`BuildingComp.java:52-53`），即建筑不序列化为普通实体、不走生成 IO，而是由存档瓦片格单独写（每个方块自定义 `write/read`，见 9.2）。

`@EntityDef` 还有 `legacy = true` 分支：对历史机型（如 `nova, pulsar, quasar`，`UnitTypes.java:37`）额外生成 `XxxLegacyYyy` 兼容类，保留旧的字段布局以读取旧存档/旧网络包（`EntityProcess.java:307-312`）。这体现了**“实体二进制兼容性由构建期代码生成统一保证”**的思路。

### 4.2 分组、ID 与索引

`GroupDefs` 用 10 个 `@GroupDef` 声明了全局实体组（`core/src/mindustry/entities/GroupDefs.java:7-16`）：

| 组 | 组件过滤 | `spatial`(四叉树) | `mapping`(id→对象) | `collide` | 每帧 `update` |
|---|---|---|---|---|---|
| `all` | `Entityc` 排除 Unit/PowerGraphUpdater/Bullet/EffectState/Player | 否 | 否 | 否 | 是 |
| `effect` | `EffectStatec` | 否 | 否 | 否 | 否 |
| `player` | `Playerc` | 否 | 是 | 否 | 否（`Logic` 单独 `player.update()`） |
| `bullet` | `Bulletc` | 是 | 否 | 是 | 否（`bullet.update()/collide()` 单独） |
| `unit` | `Unitc` | 是 | 是 | 否 | 否（`unit.update()` 单独） |
| `build` | `Buildingc` | 否 | 否 | 否 | 是 |
| `sync` | `Syncc` | 否 | 是 | 否 | 否 |
| `draw` | `Drawc` | 否 | 否 | 否 | 否（渲染时 `Groups.draw.draw(Drawc::draw)`） |
| `weather` | `WeatherStatec` | 否 | 否 | 否 | 否 |
| `powerGraph` | `PowerGraphUpdaterc` | 否 | 否 | 否 | 是（`Logic` 单独 `powerGraph.update()`） |

生成的 `Groups` 类把这些组实例化为 `EntityGroup<T>` 并注入一个 `IndexableEntity__<group>` 的索引回调，在实体数组位置交换时同步 `index__<group>`（`EntityProcess.java:675`）。`EntityGroup` 本体（`core/src/mindustry/entities/EntityGroup.java`）：

- 底层是 `Seq<T> array = new Seq<>(false, 32, type)`（无泛型下限的连续数组，初始容量 32，`51`）；`spatial` 时建 `QuadTree<>(new Rect(0,0,0,0))`（`53-55`），`mapping` 时建 `IntMap<T>`（`57-59`）。
- **O(1) 交换删除**：`removeIndex(T, position)` 把末尾元素搬到 `position` 并 `size--`，再调用 `indexer.change(head, position)` 修正被搬元素的索引，`map.remove(id)`，并修正迭代游标 `if(index >= position) index--`（`297-327`）。`remove(T)` 是线性查找版（`273-295`）。这正是“高频增删实体”的关键：避免 `ArrayList.remove` 的线性搬移。
- **延迟释放**：生成实体的 `remove()` 把对象放进 `Groups.freeQueue`，下一帧 `Groups.updatePooling()` 统一 `Pools.free`（`EntityProcess.java:694-718`）。
- **全局自增 ID**：`EntityGroup.lastId` 静态计数器，`nextId()` 到 `Integer.MAX_VALUE-2` 时回绕（`36-39`）；读档时 `checkNextId(id)` 确保未来 ID 不冲突（`41-44`，并在 `SaveVersion.readWorldEntities` 中对每个实体调用，`core/src/mindustry/io/SaveVersion.java:511`）。ID 是网络与存档里实体的主键（`TypeIO.writeUnit` 只写 unit id，`core/src/mindustry/io/TypeIO.java:500-511`）。
- **按 ID 映射**：`Groups.sync/unit/player` 开启了 `mapping`，`getByID` 直接查 `IntMap`；客户端读快照时 `Groups.sync.getByID(id)` 找不到就按 `typeID` 从 `EntityMapping.map(typeID & 0xFF).get()` 构造新实体（`core/src/mindustry/core/NetClient.java:523-546`）。`EntityMapping` 是生成的静态表 `Prov[256] idMap` + `ObjectMap<String,Prov> nameMap` + `IntMap<String> customIdMap`（`EntityProcess.java:776-810`），其中 `register(name, constructor)` 供 Mod 注册自定义实体 ID，`classids.properties` 则把实体名映射到固定数字，**新增实体只追加 ID，不改旧 ID**（`EntityProcess.java:748-767`）。

这套设计的本质是“**对象池 + 连续数组 + 交换删除 + IntMap 映射**”，兼顾缓存局部性与 O(1) 增删；代价是单实体字段是 AoS 平铺在不同类里（每个 `@EntityDef` 生成独立类），同类实体的字段不能 SoA 批处理，`Groups.unit` 迭代仍是一次虚调用 `update()` `[归纳]`。

### 4.3 单位 AI 与控制器

- 控制器分配在 `UnitType.controller` 函数：`u -> !playerControllable || (u.team.isAI() && !u.team.rules().rtsAi) ? aiController.get() : new CommandAI()`（`core/src/mindustry/type/UnitType.java:280-283`），即友军（若启用 RTS AI）和可玩单位默认 `CommandAI`，敌方 AI 用 `aiController` 构造器（`GroundAI`、`FlyingAI`、`MechAI` 等）。`type.update(self())` 在 `UnitComp.update` 里先调（`UnitComp.java:665`），而控制器只在服务端更新：`if(!net.client() && !dead && shouldUpdateController()) controller.updateUnit();`（`UnitComp.java:858-861`）。客户端单位行为完全由快照驱动（位置插值 + 写入 `CommandAI` 最小状态，见 10.4）。
- `AIController`（`core/src/mindustry/entities/units/AIController.java`）是大多数 AI 的基类：持有 `Interval timer = new Interval(4)`（每 4 tick 一次节拍），`updateUnit()` 顺序为 `fallback` 切换 → `updateVisuals()` → `updateTargeting()`（若 HAS weapons 则 `updateWeapons()` 扫每个 `mount`，`retarget()` 按 `timer.get(timerTarget, target == null ? 40 : 90)` 决定是否重新索敌，`findMainTarget(x,y,range,targetAir,targetGround)`，用 `Predict.intercept(unit, mount.target, weapon.bullet)` 算提前量，`mount.shoot/rotate`）→ `updateMovement()`（子类覆写）。`AIController` 提供 `pathfind(pathTarget, ...)`：`pathfinder.getField(unit.team, costType, pathTarget).getNextTile(tile, ...)` 取下一格后 `unit.movePref(vec)`（同文件 `pathfind` 方法）。行为风格是**轮询节拍 + 简单目标选择 + 子类策略**，没有行为树或 GOAP；例如 `GroundAI`/`FlyingAI`/`MinerAI`/`BuilderAI`/`RepairAI`/`SuicideAI` 各自覆写 `updateMovement/updateTargeting`，`CommandAI` 覆写整套以支持玩家命令。
- **玩家命令与编队**：`CommandAI`（`core/src/mindustry/ai/types/CommandAI.java:18-50`）保存 `Seq<Position> commandQueue`（上限 50）、`targetPos`、`attackTarget`、`UnitGroup group`、`groupIndex`、`Bits stances`（每个位一个 `UnitStance`，`44-47`）、`UnitCommand command`。`UnitCommand` / `UnitStance` 本身是数据驱动内容（`ContentType.unitCommand/unitStance`，见 `core/src/mindustry/ctype/ContentType.java:17-25`）。`UnitGroup.calculateFormation(Vec2 dest, int collisionLayer)`（`core/src/mindustry/ai/UnitGroup.java:22-...`）计算队伍质心与各单位相对位置，然后把整组塞进 `Vars.mainExecutor` 后台线程：反复“向质心压缩 0.3 倍 → 用 `IntQuadTree` 做圆-圆碰撞推开”直到面积占用 ≤ `maxSpaceUsage = 0.7f` 或达到 `totalIterations < 40`、`maxPhysicsIterations = min(1 + (int)(pow(n, 0.65)/10), 6)` 次物理迭代。这是**把昂贵的编队挤压放到非主线程**的典型手法。
- **建造任务**：`BuilderComp`（玩家操控的单位也实现它）维护 `Queue<BuildPlan> plans`，每帧 `buildCounter += edelta()`，`while((buildCounter >= 1 || instant) && count++ < maxPerFrame && plans.size > 0)`：若队列多于 1 个，按距离轮转找 `within finalPlaceDst` 且未卡住的计划（`BuilderComp.java:111-141`）；满足条件就 `Call.beginPlace(self(), block, team, x, y, rotation, instantBuild ? config : null)`（`173`）或 `Call.beginBreak(...)`（`191`）。`Call.beginPlace` 是 `@Remote(called = Loc.server)` 生成的方法（`core/src/mindustry/world/Build.java:24, 70-71`），意味着**本地直接调用，远端发送 `BeginPlaceCallPacket` 给服务端**；服务端校验 `validPlace` 后才 `tile.setBlock(...)`。
- **寻路双轨制**：`Pathfinder` 是**流场（flow field）**，用于 AI 大队单位与敌人生成波次：`costTypes` 按单位移动类型定义代价函数（ground/legs/naval/neoplasm/none/hover，`core/src/mindustry/ai/Pathfinder.java:36-92`），其中 `health(tile) * 3` 让单位倾向拆血薄墙，`impassable` 值大于阈值；`Flowfield` 持有 `int[] weights`（当前场）、`short[] searches`（搜索代数戳）、`int[] completeWeights`（已完成的稳定副本）、`int resolution`（`610-640`）。后台线程 `run()` 每次取 `nsToRun` 预算推进前沿（`updateFrontier(path, nsToRun)`，`498-...`），完成后把 `weights` 复制到 `completeWeights` 供主线程读取，主线程 `getNextTile` 在 8 邻域里挑代价最小的一格，并可叠加避让势场 `avoidance[packed]`（`382-437`）。`Pathfinder` 有两个 `tiles[]` 打包位图缓存——把每格“是否固体/近液体/近固体/队伍 ID/血量”等压进一个 `int`（`packTile`，`221-...`），专门为了线程安全（注释“kept as a separate array for threading reasons”，`95`）。刷新有 100ms 节流（`111, 188-195`）。
- **控制寻路（HPA*）**：`ControlPathfinder` 是给玩家手动控制单位用的**分层 A***：文件头部注释引用 HPA* 论文与 GameAIPro 的 flow-field 章节（`core/src/mindustry/ai/ControlPathfinder.java:24-26`）。它把地图切成 `clusterSize = 12` 的簇（`88`、`clusters[256][][]:113`），后台线程以 `updateFPS = 30`、每帧最多 `maxUpdate = 12ms` 的预算先算簇内边（`updateInnerEdges`）与簇间连接，再按单位请求做 A*（`PathfindQueue` 二进制堆，`core/src/mindustry/ai/PathfindQueue.java:10-80`），到达目标点后在目标簇内展开成 `FieldCache` 局部流场。代价常量写得直接：墙/深水重罚（`wallImpassableCap = 1_000_000`、`deep ? 6000`、`nearSolid ? 6`、`nearLiquid ? 8`、`damages ? 50`，`28-62`）。请求先做一次直线 `raycast`，能直达就直接返回目标（`1174-1192`）；`FieldCache` 以 `FieldIndex.get(destination, costId, team)` 打包成 `long` 做键存 `LongMap<FieldCache> fields`（`126-130, 1196`）；世界变化时通过 `TileChangeEvent` 只重算受影响簇，1 秒一次的失效检查把陈旧场标记为 `oldCache` 供请求平滑过渡（`1583-1627`）。`getPathPosition` 明显带有“先查缓存请求、限制每秒最多重算 2 次、仅当旧前沿完成才替换”的工程细节（`1196-1212, 1601-1604`）。

### 4.4 任务/波次/敌方 AI

- 波次定义是一个数据表 `Waves.get()`：`Seq<SpawnGroup>`，每组形如 `new SpawnGroup(dagger){{ begin=0; end=10; unitScaling=2f; max=30; }}`（`core/src/mindustry/game/Waves.java:13-40`）。`SpawnGroup` 字段（`core/src/mindustry/game/SpawnGroup.java`）控制起止波、数量缩放、间隔 `spacing`、护盾 `shields/shieldScaling`、状态效果等。`Logic.runWave()` 调 `spawner.spawnEnemies()` 再 `state.wave++`（`Logic.java:319-325`）；`WaveSpawner.spawnEnemies()`（`core/src/mindustry/ai/WaveSpawner.java:62-110`）遍历 `state.rules.spawns`，计算每波总量与护盾后从出生点（`getSpawns()`）或核心附近生成。
- 敌方阵营的“建造 AI”：`Rules.buildAi` 开时，每个 `TeamData` 惰性创建 `BaseBuilderAI` 每帧 `update()`（`Logic.java:563-566`）；`Rules.rtsAi` 开时创建 `RtsAI`（`568-571`），用 `Interval timer = new Interval(10)` 每 2 秒 `assignSquads(); checkBuilding();`（`core/src/mindustry/ai/RtsAI.java:29-30, 77-84`），常量表 `squadRadius = 60f`、`maxTargetsChecked = 15`、优先级 `flags = {generator, factory, core, battery, drill}`（`RtsAI.java:35-38`）。
- 玩家“工作”没有独立的任务系统：单位的 `mineTile`、`plans` 队列、`LogicAI` 的 `execCache`、`CommandAI.commandQueue` 各自内嵌在控制器里；`TypeIO.writeController` 只序列化控制器类型与玩家下达的命令队列/攻击目标/姿态（见 10.4），AI 内部状态不跨网络同步（客户端不需要）。

## 5. 宏观系统

### 5.1 队伍与阵营数据

`Team` 是固定 256 个的全局表：`Team.all = new Team[256]`，前 7 个硬编码：0 `derelict`（遗弃）、1 `sharded`（玩家默认）、2 `crux`、3 `malis`、4 `green`、5 `blue`、6 `neoplastic`，其余 249 个在静态块里用 `Mathf.rand` 生成 HSV 颜色占位（`core/src/mindustry/game/Team.java:22-64`）。注意静态块为“修复新增队伍造成的随机种子偏移”先 `setSeed(8)` 调 3 次 `Mathf.random()` 再恢复随机（`49-59`）——连随机数调用次数都被当成兼容性约束。

`TeamData`（`core/src/mindustry/game/Teams.java:270-...`）是每队的运行时聚合：`cores`（存活核心）、`units` / `unitsByType`（每帧 `updateTeamStats()` 重算，`181-233`）、`players`、`buildings`、`plans: Queue<BlockPlan>`（幽灵重建计划，`288`）、`buildAi` / `rtsAi`、`coreEnemies: Team[]`（`286`）、`coreUnitCount`、工厂/炮塔等统计。`Teams.updateTeamStats()` 在 `Logic.update` 每帧被调用（`Logic.java:530`），并 `updateEnemies()` 生成敌对关系（`Teams.java:252-266`）。核心存亡直接驱动胜负判定（`Logic.checkGameState()`，`Logic.java:327-374`）。

### 5.2 星球战役：回合制宏观推演与实时扇区的耦合

`Universe` 是战役宏观层的唯一状态机（`core/src/mindustry/game/Universe.java`）：

- `update()`（`63-97`）：非多人时 `secondCounter += Time.delta/60f; turnCounter += Time.delta;`，`turnCounter >= turnDuration` 就 `runTurn()`；每过 1 秒 `seconds += ...`，`seconds % 10 == 1` 时调用 `save()` 自动持久化战役（`76-84`）。`turnDuration = 2 * Time.toMinutes`、`baseInvasionChance = 1f/100f`、`invasionGracePeriod = 20`（`core/src/mindustry/Vars.java:127-131`）。
- `runTurn()`（`151-267`）是**宏观模拟的核心循环**：`turn++`；`newSecondsPassed = (int)(turnDuration / 60)`；只更新 `state.getPlanet()` 及其 `updateGroup` 内星球（`158-163`）。对每个有基地的扇区：
  - `minutesCaptured` 累加（被攻击时清零，`200-204`）；
  - 非当前游玩中的扇区按 `production.mean * newSecondsPassed` 把产出加到 `info.items` 并受 `storageCapacity` 上限截断（`213`）；旧发射台模式下先按 `export.mean * newSecondsPassed` 把物品转给 `destination` 扇区（`174-189`）；
  - 检查随机入侵：`count = sector.near().count(s -> s.hasEnemyBase() && !s.hasBase() && ...)`，`Mathf.chance(baseInvasionChance * (0.8f + (count - 1) * 0.3f))` 时触发，`waveMax = max(当前波, winWave) + Mathf.random(2, 4) * 5`，若该扇区正在游玩则直接改 `state.rules.winWave/waves` 并 `Call.setRules` 同步给联机客户端，否则写入 `sector.info` 并 `saveInfo()`（`232-257`）。
- 宏观数据落盘不走 `SaveIO`，而是 `Sector.saveInfo()` → `Core.settings.putJson(planet.name + "-s-" + id + "-info", info)`（`core/src/mindustry/type/Sector.java:101-103`），即**每个扇区一份独立 JSON 设置项**，扇区本身的地图/存档是独立 `.msav` 文件（`Sector.save` 字段 + `Saves.saveSector`，`core/src/mindustry/game/Saves.java:253-...`）。这是“**宏观状态按扇区拆分存储、按需加载**”的务实做法，避免了整颗星球所有扇区同时驻留 `[归纳]`。

### 5.3 科技/解锁与规则

- 内容解锁由 `UnlockableContent`（`core/src/mindustry/ctype/UnlockableContent.java`）与科技树 `TechNode` 表达；战役中研究状态存在 `state.rules.researched`（`UnlockableContent` 集合），服务端用 `@Remote` 方法 `Call.researched(e.content)` 广播（`core/src/mindustry/core/Logic.java:128-132, 443-453`）。`NetworkIO.writeWorld` 在发送世界数据前会把已解锁且挂在科技树上的内容重新收集进 `state.rules.researched`（`core/src/mindustry/net/NetworkIO.java:33-43`），保证加入的客户端看到相同的解锁状态。
- `Rules`（`core/src/mindustry/game/Rules.java:25-165`）是整局规则的大杂烩：波次（`waves/waveSpacing/winWave/waitEnemies`）、PvP、迷雾、AI（`buildAi/rtsAi/prebuildAi/unitCap`）、建造与伤害倍率、逻辑处理器权限（`logicUnitControl/logicUnitBuild/disableWorldProcessors`）、环境标志 `env`、加载区等，随存档以 JSON 写入（`SaveVersion.writeMeta`，`core/src/mindustry/io/SaveVersion.java:114-152`）。`Rules` 直接参与模拟判定（如 `Build.validPlaceIgnoreUnits` 多处读 `state.rules.*`，`core/src/mindustry/world/Build.java:185-270`），属于“**规则即数据**”而非硬编码模式。

### 5.4 可编程逻辑（游戏内脚本）作为玩家级自动化

`LogicBlock` 是游戏内可编程控制器：`instructionsPerTick = 1`、`maxInstructionScale = 5`、`maxInstructionsPerTick = 40`（`core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`）。每个 `LogicBuild` 持有 `LExecutor executor` 与 `float accumulator`（`256-258`），`updateTile()` 中按 `accumulator += edelta() * ipt` 累积、上限 `maxInstructionScale * ipt`，然后 `while(accumulator >= 1f){ executor.runOnce(); ... accumulator--; }` 每次只执行**一条**指令（`556-571`）；`LExecutor.runOnce()` 就是自增 `counter` 并调用 `instructions[(int)counter].run(this)`，越界回绕到 0（`core/src/mindustry/logic/LExecutor.java:110-121`）。这既限制了单个处理器的算力（40 条/帧），又把“可编程行为”统一进普通的建筑实体更新循环。指令本身是 `LStatement` 子类并用 `@RegisterStatement("read")` 等注解注册（`core/src/mindustry/logic/LStatements.java` 共 54 处），由 `LogicStatementProcessor` 生成 `LogicIO` 的文本互转代码（`annotations/src/main/java/mindustry/annotations/misc/LogicStatementProcessor.java:13-60`），玩家可在游戏内以文本编辑逻辑代码（汇编风格指令表）。`LExecutor.maxInstructions = 1000` 限制单程序长度（`LExecutor.java:40`）。

## 6. 关键数据模型与数据结构

### 6.1 全局静态容器与选择理由

代码里几乎不用 `java.util.*` 集合做热路径，而是使用 Arc 的 `arc.struct.*`：

| 容器 | 使用位置（示例） | 选型动因 `[归纳]` |
|---|---|---|
| `Seq<T>`（可设 `ordered=false`，带元素类型 token） | `EntityGroup.array`（`EntityGroup.java:51`）、`TeamData.cores/units`（`Teams.java:291-315`）、`PowerGraph.all`（`PowerGraph.java:15-18`） | 连续数组、可复用 `.clear()`、支持 `sort/select/count`，无装箱（配合 `IntSeq/LongSeq`） |
| `IntMap<T>` / `ObjectMap<K,V>` / `LongMap<V>` | `EntityGroup.map`（id→实体，`EntityGroup.java:57-59`）、`ControlPathfinder.fields`（`LongMap<FieldCache>`，`ControlPathfinder.java:130`）、`ContentLoader.contentNameMap`（`ContentLoader.java:28`） | 开放寻址/原始类型 key，避免 `HashMap<Integer>` 装箱；`fields` 用打包后的 `long` 键 |
| `IntSeq` / `IntSet` / `Bits` | `NetServer.hiddenIds/healthSeq`（`NetServer.java:48-49`）、`CommandAI.stances`（`CommandAI.java:46`）、`FloorRenderer.drawnLayers`（`FloorRenderer.java:57-58`） | 位图/稀疏标记，大量集合操作（`IntSet.add` 返回是否新加入）无分配 |
| `QuadTree<T>` | `EntityGroup.tree`（空间组）、`PhysicsWorld.tree`（`PhysicsProcess.java:168`）、`UnitGroup` 的 `IntQuadTree`（`UnitGroup.java:50`）、`BlockRenderer` 的 `BlockQuadtree/FloorQuadtree` 等 | 视口查询与邻近碰撞，动态重建（`tree.fill(bodies)` 每迭代重建，`PhysicsProcess.java:195`） |
| `WindowedMean` | `PowerGraph.powerBalance`（`PowerGraph.java:21`）、`ItemModule.flow`（`ItemModule.java:29`）、`ArcNetProvider.upload/download` | 固定窗口滑动平均，用于“发电-耗电缺口/物品流速”的平滑显示 |
| `Queue<T>`（环形队列） | `TeamData.plans`（`Teams.java:288`）、`PowerGraph.queue`（`PowerGraph.java:9`）、`CommandAI.commandQueue`（`CommandAI.java:24`） | 队列轮转（跳过后放回尾部），`ArrayDeque` 语义 |

### 6.2 核心表 1：`EntityGroup<T>` 字段表（`core/src/mindustry/entities/EntityGroup.java:18-35`）

| 字段 | 类型 | 内存/语义 |
|---|---|---|
| `lastId` | `static int` | 全局实体 ID 分配器 |
| `array` | `final Seq<T>` | 实体引用连续数组；删除用 swap-remove |
| `intersectArray` | `final Seq<T>` | 复用返回缓冲，避免每次 `intersect()` 分配 |
| `tree` | `QuadTree<T>`（可空） | `spatial=true` 时存在，供 `intersect(x,y,w,h)` |
| `map` | `IntMap<T>`（可空） | `mapping=true` 时存在，`getByID/removeByID` |
| `indexer` | `EntityIndexer` | 生成的分组索引回调 `(e,pos)->ix.setIndex__<group>(pos)` |
| `index` | `int` | 迭代游标；`removeIndex` 时回退，保证 foreach 中删除安全 |
| `fixedCounter, timeCounter, lastTimeAccess` | `double/float/long` | `fixedUpdate` 的时钟状态（当前未用） |
| `timeRuns` | `Seq<DelayRun>` | 一个组独立的延迟任务队列，与 `Time` 隔离（`fixedUpdate` 时替换 `Time.runs`，`130-136`） |

### 6.3 核心表 2：`BuildingComp` 关键字段与模块位掩码（`core/src/mindustry/entities/comp/BuildingComp.java:56-108, 274-282`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `tile` / `block` | `Tile` / `Block`（transient） | 所属瓦片与方块定义（不序列化，读档时由瓦片中心重建） |
| `proximity` | `Seq<Building>`（`new Seq<>(true, 6, Building.class)`） | 4/8 邻域内贴靠方块，由 `updateProximity()` 维护 |
| `power / items / liquids` | `@Nullable PowerModule / ItemModule / LiquidModule` | 按方块类型惰性分配；没有该能力时为 `null`，节省大量内存 |
| `efficiency / optionalEfficiency / potentialEfficiency` | `float`（transient，存档/快照以 `byte/255` 量化） | 效率：由所有必须消耗者效率取最小（`1950-2011`） |
| `enabled / lastDisabler` | `boolean` / `Building` | 逻辑或断电禁用；禁用者用于显示 |
| `sleeping / sleepTime` | `boolean/float`（transient） | 空闲 1 秒（`timeToSleep = 60f`）后 `remove()` 移出 `Groups.build`，有活动时 `noSleep()` 加回（`628-672`） |
| `timeScale / timeScaleDuration` | `float` | 单建筑倍速与剩余时间 |
| `cdump / dumpAccum / lastAccessed / rotation` | 各类 | 卸载轮转参数、上次访问者等 |
| `visibleFlags` | `transient long` | 每队 1 bit 的可见标记（仅 64 队有效，注释注明“不支持服务器”） |

`moduleBitmask()` 的 6 个位：`1<<0` items、`1<<1` power、`1<<2` liquids、`1<<3` 旧 consume 模块（保留占位）、`1<<4` timeScale、`1<<5` lastDisabler（`274-282`）。`writeBase/readBase`（`185-272`）据此按需读写模块，并带 `version = 0..4` 的演进：版本 1 增 `enabled`，2 增模块位掩码，3 用两个字节存效率（`efficiency`、`optionalEfficiency` 各 `/255f`），4 增可见标记 `visibleFlags`（`230-271`）。源码注释直言这段是“legacy mess，未来应换成 1 个整数模块位掩码 + 1 字节版本”（`186`）——但已经是**可选模块 + 位掩码 + 版本迁移**的务实方案。

三个模块的数据布局：`ItemModule` 用 `int[] items = new int[content.items().size]` 按物品 ID 直接索引、`int total`、`int takeRotation`（`core/src/mindustry/world/modules/ItemModule.java:26-28`）；`LiquidModule` 用 `float[] liquids` 同样按液体 ID 索引（`LiquidModule.java:26`）；`PowerModule` 持有 `float status`、`boolean init`、`PowerGraph graph`、`IntSeq links`（`core/src/mindustry/world/modules/PowerModule.java:24-27`）。注意 `ItemModule` 的 `items` 长度在构造时取 `content.items().size`——**加载 Mod 内容之后才创建的建筑才包含 Mod 物品槽位**；旧建筑在 `updateFlow` 等处检查长度差异后 `Arrays.copyOf` 扩容（`ItemModule.java:49-50`），属于用运行时防御弥补静态数组的容量假设 `[归纳]`。
## 7. 架构范式与解耦机制

### 7.1 范式占比：OOP 内容对象为主，编译期“组件拼装”为辅，事件总线做胶水

| 范式 | 占比与体现 | 评价 |
|---|---|---|
| 面向对象 + 继承 | 高。所有方块是 `Block` 子类，单位类型是 `UnitType` 子类/实例，实体内部类 `ConveyorBuild extends Building`、`RouterBuild extends Building`（`Conveyor.java:123`、`Router.java:33`） | 直观、易写新方块；代价是方块逻辑与渲染/UI/统计大量内聚在 1000–2000 行的巨型类里 `[归纳]` |
| 编译期组件组合（“静态 mixin”） | 48 个 `@Component` 抽象类通过 `@EntityDef` 拼成实体类，`EntityProcess` 生成接口 + 实现；方法同名同签名会合并，字段冲突直接报错（`EntityProcess.java:346-348`） | 避免 50 种实体手写重复代码；但本质仍是 AoS 继承外挂，不是运行时 ECS，不能动态增删组件 |
| 数据驱动 | 内容：`ContentLoader` 注册表 + Mod JSON；规则：`Rules`；蓝图：`Schematic`；波次：`Waves/SpawnGroup`；逻辑语句：`@RegisterStatement` | “新内容不改引擎代码”，但内置内容仍用 Java 对象写闭包（如 `Fx` 特效、`DrawPart`） |
| 事件总线 | `Events.on/fire`（约 181 处注册）、`Trigger` 固定帧事件、`TileChangeEvent/TilePreChangeEvent`、`BlockBuildBegin/End/DestroyEvent`、`SaveWriteEvent/SaveLoadEvent` 等 | 跨模块耦合最小化；缺点是调用链隐式，事件顺序依赖订阅顺序 |
| 远程过程（注解生成） | 约 166 个 `@Remote` 方法，由 `RemoteProcess`/`CallGenerator` 生成 `Call` 方法与 `XxxCallPacket`（`annotations/src/main/java/mindustry/annotations/remote/RemoteProcess.java:24-73`），支持 `targets/called/variants/forward/unreliable/priority` | 网络协议与业务方法同处一地，不易漂移；但参数顺序即协议，加字段需重新生成并保持两端版本一致 |
| 全局服务定位 | `Vars` 静态字段 + `import static mindustry.Vars.*` | 开发快、样板少；测试与模块隔离代价高 `[归纳]` |

### 7.2 如何避免“系统爆炸”：五道收缩阀

1. **统一建造/拆除入口与契约方法**：任何方块都只需要覆写 `BuildingComp` 提供的少量钩子：`updateTile()`、`shouldConsume()`、`consume()`、`handleItem/acceptItem`、`handleLiquid/acceptLiquid`、`outputItems/outputLiquids`、`draw()` 等（`BuildingComp.java:769-885, 1918-2020`）。`acceptItem` 默认值就是 `block.consumesItem(item) && items.get(item) < getMaximumAccepted(item)`（`869-871`），子系统（传送带、路由、核心）只依赖这个最小接口互相投递物品，无需知道对方类型。传送带的 `pass()` 即 `next.acceptItem(this, item)` → `next.handleItem(this, item)`（`Conveyor.java:300-306`），路由器对 `proximity` 列表轮询同样是 `other.acceptItem(this, item)`（`Router.java` 内 `getTileTarget`）。
2. **`Consume` 组合式消耗模型**：方块声明 `consumers[]`，每帧 `updateConsumption()` 对所有 `nonOptionalConsumers` 调用 `cons.efficiency(self())` 取**最小值**作为 `efficiency`，`optionalConsumers` 同理得到 `optionalEfficiency`；之后只有 `update && efficiency > 0` 才对 `updateConsumers` 调 `cons.update(self())`（真正扣物品/液体/电）（`BuildingComp.java:1950-2011`）；生产方块用 `getProgressIncrease(craftTime)`/`edelta()` 推进度（`1924-1935`），消耗时 `consume()` 触发 `cons.trigger(self())`（`1918-1921`）。新增一种消耗只需继承 `Consume` 并实现 `efficiency/update/trigger`（已有 `ConsumeItems/ConsumeLiquids/ConsumePower/ConsumeCoolant/ConsumeItemCharged/...` 约 30 个子类，见 `core/src/mindustry/world/consumers/` 目录）。这样**“什么算有投入、多快算快”被集中到一个接口**，GenericCrafter、Drill、Turret 等所有生产/防御方块共享同一套判定，不会每类方块复制一套“检查库存”逻辑。
3. **标志位索引替代全图扫描**：单位需要找“最近的敌方核心/己方炮塔/工厂/电池”，若每帧遍历全部建筑 O(N) 不可接受；`BlockIndexer` 维护 `Seq<Building>[][] flagMap = new Seq[Team.all.length][BlockFlag.all.length]`（`core/src/mindustry/ai/BlockIndexer.java:44-47`），方块在构造时声明 `flags`（`Block.java:254`），`Tile` 变更时增删索引（`BlockIndexer.java:56-80`），`AIController.targetFlag(...)` 直接 `Geometry.findClosest(x, y, indexer.getEnemy(...) / getFlagged(...))`（`AIController.java` 内 `targetFlag/targetFlagActive`）。同理矿石按 20×20 象限索引（`quadrantSize = 20`，`BlockIndexer.java:29`）。
4. **`@EntityDef` 组件复用**：`PosComp`、`RotComp`、`VelComp`、`HealthComp`、`TeamComp`、`StatusComp`、`ItemsComp`、`PayloadComp`、`TimedComp`、`FireComp`、`Puddlec` 等全部可独立组合；新增实体类型只需写一行 `@EntityDef({Unitc.class, Payloadc.class}) UnitType foo;`（如 `UnitTypes.java:61-68`），网络 classId、序列化版本、分组注册全自动。
5. **`@Remote` + 注解处理器消灭“协议样板”**：每个 `@Remote` 方法生成三部分代码（由 `RemoteProcess` 分析 `Loc targets/called/variants` 后交给 `CallGenerator.generate`，`RemoteProcess.java:61-72`）：静态 `Call.xxx(...)` 发送方法、客户端/服务端接收处理分支、`XxxCallPacket` 包类（继承 `Packet`，在静态块里 `Net.registerPacket` 得到固定包 ID，`Net.java:46-57`）。协议字段序列化统一走 `TypeIO`/生成的 `ClassSerializer`（`CallGenerator.java:138, 205` 调 `serializer.getNetWriter/getNetReader`）。`ValidateException` 在处理器生成的 `handleServer` 里被统一捕获并忽略无效操作（`Net.java:356-367`），因此服务端校验失败只需 `throw new ValidateException(player, "...")`，不会踢人也不会崩服。

### 7.3 插件与 Mod 钩子

对第三方扩展开放的稳定钩子（从代码可确认）：`Mods` 的 Java 类 Mod 接口（`Mod.loadContent()/init()/registerClientCommands`，`Mods.java:838-845` 调用 `mod.main.loadContent()`、`NetServer.init()` 调 `mod.registerClientCommands(clientCommands)`，`NetServer.java:341-344`）；`Scripts` 用 Rhino 的沙箱 `RequireBuilder().setSandboxed(true)` 提供 JS 脚本 Mod（`Scripts.java:28-37`）；`SaveVersion.addCustomChunk(name, chunk)` 让 Mod 向 `.msav` 添加自定义数据块，可选 `writeNet` 是否随世界流同步（`SaveVersion.java:41-48, 90-110`）；`ContentParser.addParseListener(hook)`（`Mods.java:962-965`）；`DataPatcher` 支持 `patches/` 目录下的 JSON 补丁修改方块/规则等（`Mods.java:940-956`），用于地图存档内嵌的规则修正与 Mod 改内置内容；`EntityMapping.register` 供 Mod 注册自定义实体 classId（`EntityProcess.java:792-800`）；网络侧 `NetServer.addPacketHandler/addBinaryPacketHandler/addLogicDataHandler`（`NetServer.java:589-607`）提供自定义可靠/不可靠消息通道（`ClientLauncher`/`NetClient` 对应 `customPacketHandlers`，`NetClient.java:218-262`）。

## 8. 性能优化、并发与 GPU

### 8.1 线程模型一览

| 线程/池 | 创建位置 | 工作内容 | 同步手段 |
|---|---|---|---|
| 主线程 | 引擎 | `Logic.update`、渲染、UI、网络收发处理 | — |
| `AsyncCore` 固定线程池（大小为进程数，当前 2） | `AsyncCore.java:50-57`（名为 `AsyncLogic-Thread`） | `PhysicsProcess`（各自 `mainExecutor` 再按 4 层分 4 个任务，`PhysicsProcess.java:116-119`）与 `AvoidanceProcess` | `begin()` 提交、`end()` 里 `future.get()` 等待；数据用 `PhysicsBody` 副本 + 每帧 `move(dx,dy)` 回写（`PhysicsProcess.java:71-80`） |
| `Vars.mainExecutor`（`Core.executor`） | `Vars.java:264` | 编队计算 `UnitGroup.calculateFormation`（`UnitGroup.java:45`）、音乐加载（`ClientLauncher.java:112-135`）、联机资产打包 `NetServer.requestAssets`（`NetServer.java:983-994`）、物理层任务 | 提交任务，主线程不等待（编队结果 volatile `positions`） |
| `Pathfinder` 线程 | `Pathfinder.start()`（`Pathfinder.java:284-292`，`Thread.MIN_PRIORITY` 守护线程） | 每 ~33ms（`updateInterval = 1000/30`）循环：`queue.run()` 处理注册/销毁，对每个 `Flowfield` 用 `updateFrontier(data, maxUpdate)` 推进最多 `maxUpdate = 12ms`（`Pathfinder.java:82, 324-355`） | 线程只写 `weights`/`searches`，主线程只读 `completeWeights`；`tiles[]` 单独数组；`targets` 用 `synchronized(path.targets)`（`Pathfinder.java:200`） |
| `ControlPathfinder` 线程 | `ControlPathfinder.start()`（`401-409`，`Thread.MIN_PRIORITY` 守护线程） | 簇内外边更新 + 请求的簇级 A*；1 秒一次失效检查（`1558-1627`） | 使用 `TaskQueue`；请求数据通过 `unitRequests`（主线程）与 `threadPathRequests`（线程）两个容器交换（`122-135`） |
| TCP/UDP 网络线程 | `ArcNetProvider`（`hostServer` 里 `new Thread(...).start()`，`ArcNetProvider.java:380-392`） | 读写 socket、序列化/反序列化（每条连接 `PacketSerializer`，ThreadLocal 复用缓冲 `483-485`） | 回调被投递到主线程处理（`Core.app.post`）`[归纳]` |

### 8.2 具体的性能手法（带证据）

1. **打包瓦片位图**：`Pathfinder.packTile(Tile)` 把“固体/近液体/近固体/近地面/全深水/近深水/腿可过/危险/队伍 ID/血量/可通行”等压进一个 `int` 存到独立的 `int[] tiles` 中（`Pathfinder.java:94-95, 221-278`），`PathTile.*` 位访问器读取。代价是每次 tile 变更都要重算该格及邻居的位（`Pathfinder.java:150-185` 在 `TilePreChangeEvent` 中清理邻居的 `bitMaskNearSolid`），换来寻路子系统的缓存友好和线程安全。
2. **后台预算制**：`Pathfinder`/`ControlPathfinder` 每帧处理时间都有硬上限 `maxUpdate = Time.millisToNanos(12)`（`Pathfinder.java:82`, `ControlPathfinder.java:82`），超过就留到下一轮，主线程从不会因为寻路“卡帧”。`ControlPathfinder` 的 `updateFPS = 30` 与 `invalidateCheckInterval = 1000`（`ControlPathfinder.java:84-85`）。`AIController.retarget()` 用 `Interval(4)` 节拍每 40/90 tick 才重选目标（`AIController.java`）。
3. **建筑休眠（sleeping）**：`BuildingComp.sleep()` 在持续 `timeToSleep = 60f`（1 秒）无活动后把建筑从 `Groups.build` 移除并计数（`BuildingComp.java:56, 655-662`），`noSleep()` 再加回（`665-672`）。传送带在 `len == 0 && timeScale == 1` 时直接 `sleep(); return;`（`Conveyor.java:258-263`）；有物品移动时 `noSleep()`（`297`）。这样一张大工厂里空转的传送带/管道不消耗每帧 `updateTile` 的虚调用。
4. **对象池与延迟释放**：空格/特效/子弹/贴花/水洼/火通过 `Pools.obtain(...)` 从池取（生成的 `create()`，`EntityProcess.java:644-646`），`remove()` 先入 `Groups.freeQueue` 下一帧统一 `Pools.free`（`EntityProcess.java:606-608, 715-718`），避免在遍历 `EntityGroup` 期间修改数组/池。`ItemModule` 的流速统计用静态 `WindowedMean[] cacheFlow` 共享给所有模块（`ItemModule.java:19-23`），`flowTimer` 全局限频（每 10 tick 采样、每 15 tick 刷新显示，`16-22`）。
5. **视口裁剪**：实体绘制遍历 `Groups.draw.draw(Drawc::draw)`（`Renderer.java:433`），`EntityGroup.draw(Cons)` 对每个实体计算 `clip = draw.clipSize()`，只有 `viewport.overlaps(draw.x() - clip/2, draw.y() - clip/2, clip, clip)` 才回调（`EntityGroup.java:168-178`）。建筑与地块走另一条分块缓存管线（见 8.3）。
6. **渲染分块缓存**：
   - `FloorRenderer`：地块层（地面/覆盖/墙/液体）按 `chunksize = 30`（30×30 格 = 240×240 像素）分块，每块每 `CacheLayer` 一个 `ChunkMesh`；顶点数组 `float[] vertices = new float[maxSprites * vertexSize * 4]` 复用（`maxSprites = 30*30*9`，`core/src/mindustry/graphics/FloorRenderer.java:35-45`），`cache` 是 `ChunkMesh[chunksx][chunksy][CacheLayer.all.length]`（`55`）。`Tile.recache()` 只把所在块标脏（`recacheTile`，`106-116`），绘制时检查 `dirty[x][y]` 重缓存（`148-152`）。类头注释直接写出算法（`20-30`）。`CacheLayer` 把“水/泥/焦油/岩浆/低温液/太空/普通/墙”做成有序静态层，液体层是 `ShaderLayer` 用离屏缓冲 + 着色器动画（`CacheLayer.java:11-14, 70-112`）。
   - `BlockRenderer`：静态方块层按 `chunkSize = 30` 分块、每块每 `BuildingCacheLayer`（`under`/`normal`，`BuildingCacheLayer.java:4-5`）一个 `SpriteCache`，容量向上取整为能放下 `chunkSize*chunkSize*maxSpritesPerCacheTile = 30*30*6 = 5400` 条 sprite 的块（`BlockRenderer.java:30, 171-186` 的 `16382 - (16382 % required)`）；`TileChangeEvent`/`TilePreChangeEvent` 时 `recacheBuilding(...)` 只标脏该块的层（`152-170`），渲染时先 `processBlocks()` 收集可见块与待重缓存块（`522-644`），再 `drawBlocks()` 按层批量 `SpriteCache.begin(false); draw(id); end()`（`667-706`）。可动/有状态方块（`drawCached=false`）仍逐个 `block.drawBase(tile)` 并处理裂纹/阴影（`715-`）。
   - **层序集中管理**：`Layer` 把 z 值定义为常量（`floor=0, block=30, turret=50, groundUnit=60, power=70, flyingUnitLow=90, bullet=100, effect=110, light=140, fogOfWar=155 ... end=220`，`core/src/mindustry/graphics/Layer.java`），`Renderer.draw()` 严格按 `Draw.draw(Layer.xxx, ...)` 顺序提交（`Renderer.java:335-443`）。阴影用独立 `FrameBuffer shadows`、暗度用 `FrameBuffer dark`、bloom 在 `Layer.bullet - 0.02f` 捕获并在 `Layer.effect + 0.02f` 渲染（`Renderer.java:391-397`）。
   - **光照降分辨率**：`LightRenderer.scaling = 4`，在 `width/4 × height/4` 的 framebuffer 上用加法混合 `Gl.blendEquationSeparate(Gl.funcAdd, Gl.max)` 累积灯光圆与自定义灯，再用 `Shaders.light` 叠加（`LightRenderer.java:17, 190-226`）。
7. **网络带宽控制**（详见 10）：快照按 800 字节切包（`NetServer.java:40`）、小块同步 6 秒一次、血量 0.5 秒批量、LZ4 压缩仅对 ≥36 字节的包启用（`ArcNetProvider.java:570-580`）、`clientSnapshot` 仅 15Hz（`NetClient.java:42`）。

### 8.3 代价与已知上限（源码自述）

- `NetServer` 的计划预览同步注释直言“this system is a big bandwidth waster, it would be nicer to have a diff system instead”（`NetServer.java:1379`）——每 0.5 秒把所有玩家预览计划整批重发。
- `ControlPathfinder.fields` 的注释写着“TODO: very dangerous usage; it is accessed from the main thread, it is written to on the pathfinding thread”（`ControlPathfinder.java:126-130`），`getPathPosition` 里 `fields.get(fieldKey)` 甚至包了 `catch(Exception ignored)` 并注明“TODO fix this, rare crash due to remove() elsewhere”（`1205-1210`）。这是该项目**已知的线程安全薄弱点**，不可照抄为范本。
- `EntityGroup` 仍是 AoS 数组 + 每实体虚调用；`EntityProcess` 生成代码在字段/方法冲突时只能报错，组件组合并非真正正交，例如 `BuildingComp` 与 `UnitComp` 各自有 `update()` 且 `@Replace/@Final` 注解决定覆盖关系（`Annotations.java:8-16`、`BuildingComp.java:2267-2282`）。
- 渲染依赖 OpenGL；`ClientLauncher.setup()` 明确警告 OpenGL 3 不可用“会导致性能问题”、最大纹理 <4096 “会严重性能问题”，对 Intel GPU 强制降级 GL 2.x 以规避内存损坏问题（`ClientLauncher.java:56-75`）。可见其性能模型深度绑定桌面 GPU 与图集尺寸 `[归纳]`。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 二进制格式与版本链

`SaveIO`（`core/src/mindustry/io/SaveIO.java`）是存档/地图统一的容器门面：

- 文件头 `{'M','S','A','V'}` + 一个 `int` 版本号（`21-23, 131-132`）；当前写版本是 `versionArray.peek()`，即 `Save13`（`23, 31-33`），但 `versions` 表保留 `Save1..Save13` 共 13 个 `SaveVersion` 实现（`core/src/mindustry/io/versions/`），按版本号分派读取（`96-102`）。
- 读档失败会回退到 `-backup.msav`：`save()` 前先把旧文件 `moveTo(backupFileFor(file))`（`43-51`）；`load(file)` 捕获 `SaveException` 后尝试备份文件（`147-160`）；`isSaveValid` 也会检查备份（`62-73`）。
- 流压缩：文件用 `FastDeflaterOutputStream`/`InflaterInputStream`（`118-120, 54-56`）。
- 最新版 `SaveVersion` 把内容切成 **7 个带长度的区段**并逐段读写（`core/src/mindustry/io/SaveVersion.java:64-88`）：

```java
// read
readRegion("meta", stream, counter, in -> readMeta(in, saveState));
if(version >= 12) readRegion("patches", stream, counter, in -> readDataPatches(in, saveState));
readRegion("content", stream, counter, this::readContentHeader);
readRegion("map", stream, counter, in -> readMap(in, saveState));
readRegion("entities", stream, counter, stream1 -> readEntities(stream1, saveState));
if(version >= 8) readRegion("markers", stream, counter, this::readMarkers);
readRegion("custom", stream, counter, this::readCustomChunks);
// write
writeRegion("meta", ...); writeRegion("patches", ...); writeRegion("content", ...); writeRegion("map", ...); writeRegion("entities", ...); writeRegion("markers", ...); writeRegion("custom", ...);
```

`readRegion` 用 `CounterInputStream` 统计实际读取字节并与块头长度校验，不匹配就报“read length mismatch”（`SaveFileReader.java:83-99`），形成对格式损坏的快速失败。

`SaveMeta`/`getMeta` 读 meta 区段的字符串表（`version, saved, playtime, build, mapname, wave, rules(JSON)`）用于存档列表展示而不必加载全图（`SaveVersion.java:47-60`）。

### 9.2 各区段存了什么、如何保持一致

- **meta**：`writeMeta` 写版本/时间/游玩时长/地图名/波次/规则 JSON/地图标签等（`SaveVersion.java:114-152`）；v13 起规则在数据补丁之后解析，注释说明“for versions >= 13, rules are parsed after data patches are loaded”（`164-166`）。
- **patches**：地图/存档可以内嵌“数据补丁 + 内容资产”（`DataPatch`），由 `DataPatcher` 在加载世界时应用，使旧地图/旧存档在内容被改版后仍可玩；`writeDataPatches(stream, forceEmbed)` 决定是嵌入资产字节还是只写 SHA-256 哈希引用缓存（`SaveVersion.java:604-625`，`NetworkIO.writeWorld` 也首先写 patches：`NetworkIO.java:47-48`）。
- **content（内容映射）**：不是写数字 ID 了事，而是写“每个内容类型下按 ID 顺序的一串名字”（`writeContentHeader`，`SaveVersion.java:656-676`），读时按名字在当前 `content` 中查找并构造 `temporaryMapper[type][oldId] → 新内容对象`（`readContentHeader`，`627-644`，`ContentLoader.getByID` 优先走 `temporaryMapper`，`ContentLoader.java:242-259`）。这使 **Mod 增删内容导致 ID 漂移时旧存档仍能按名字对上**；名字找不到时方块回退 `fallback` 表、其他类型回退到类型第 0 个默认内容（`readContentHeader:640`、`ContentLoader.java:250`）。
- **map（瓦片网格）**：先写 `short width/height`，然后 floors/overlays 以“`short floorID + short overlayID + byte 连续同值个数(≤255)`”游程编码写入（`SaveVersion.java:213-237`）；再写 blocks 网格：每格 `short blockID + byte packed`，`packed` 位 0 表示有建筑实体、位 2 表示有自定义数据（`248-251`）；有 `savedata` 时写 `byte data + byte floorData + byte overlayData + int extraData` 共 7 字节（`253-259`）；建筑只在**多方块中心格**写实体：`out.b(tile.build.version()); tile.build.writeAll(out);`（`261-271`），普通空格同样用 `byte 连续个数` 游程压缩（`272-288`）。`tile.shouldSaveData()` 由方块 `saveData` 与 `data!=0` 决定（`Tile.java:591`）。
- **entities**：依次写 `EntityMapping` 的自定义 ID 映射（`customIdMap`，供 Mod 实体跨版本对齐，`SaveVersion.java:449-455`）、`TeamData.plans`（各队未完成的幽灵重建计划：`x,y,rotation,block.id,config`，`398-417`）、以及世界实体：`Groups.all` 中 `serialize()==true` 的实体 + 全部 `Groups.unit`（`419-438`），每个实体写成块：`classId (byte) + id (int) + entity.write(out)`（`440-447`）。读时 `mapping[typeid]` 为空则跳过该块（兼容缺失的 Mod 实体，`502-506`）；重复 ID 会重新分配（`514-526`）；结束后调 `afterReadAll()` 钩子。
  实体的 `write/read` 本身由 `EntityIO` 编译期生成，带 `short REV = read.s()` 修订号，并按该实体在 `annotations/src/main/resources/revisions/<TypeName>/<rev>.json` 保存的全部历史字段布局生成 if/else 分支（`EntityIO.java:83-124`）：**旧存档按旧 revision 的字段表逐字段读，字段不在当前类里就“读出来丢掉”，未知 revision 直接抛异常**（`100-122`）。构建时若实体字段集合（排序后）与最新 revision 不同，注解处理器自动写出新的 `N.json` 并打印警告（`74-80`）。仓内有 43 个实体的 revision 目录、205 个 revision JSON。
- **markers / custom**：`MapMarkers`（世界标记）与 Mod 自定义块（`SaveVersion.addCustomChunk`，写入时 `writeChunk` 带长度，读取时未知块名走 `skipChunk`，`90-110`）；网络流中 `writeCustomChunks(stream, true)` 只写 `writeNet()` 为真的块（`NetworkIO.writeWorld` 调 `writer.writeCustomChunks(stream, true)`，`NetworkIO.java:71`）。

### 9.3 数据驱动内容与 Mod 加载

- **内置内容仍是代码**：`ContentLoader.createBaseContent()` 按固定顺序调用 `Items.load(); UnitTypes.load(); Blocks.load(); ...`（`core/src/mindustry/core/ContentLoader.java:58-74`），内容对象在构造器里 `this.id = (short)Vars.content.getBy(getContentType()).size` 并 `Vars.content.handleContent(this)` 自注册（`core/src/mindustry/ctype/Content.java:14-23`），因此 `ContentLoader.logContent()` 会校验 ID 必须与数组下标一致（`ContentLoader.java:84-93`）。`handleMappableContent` 检查重名并写入 `contentNameMap`/`nameMap`（`188-207`）。内容生命周期钩子：`init() → postInit() → loadIcon() → load()`（`104-115`）；`init` 在模拟两端都跑，`loadIcon/load` 只在客户端跑。
- **`ContentType` 枚举顺序即 ID 空间**：注释明确“Do not rearrange, ever!”（`core/src/mindustry/ctype/ContentType.java:10-11`），含 8 个已用类型（item/block/bullet/liquid/status/unit/weather/sector/planet/team/unitCommand/unitStance）与若干 `*_UNUSED` 占位，保证历史 ID 不漂移。
- **Mod 内容 JSON/HJSON 管线**：`Mods.loadContent()`（`core/src/mindustry/mod/Mods.java:836-938`）先把 Java 类 Mod 的 `loadContent()` 跑完，再对每个 Mod 扫描 `content/<type.folderName>`（同时兼容旧的复数/单数文件夹名，`878-897`），按 `meta.contentOrder` 指定的名字优先、其余按文件名排序，逐个调用 `ContentParser.parse(mod, name, json, file, type)`；解析失败会 `markError` 并生成 `ErrorContent` 占位而不是崩溃。`ContentParser` 内部用 Jval 读 JSON，然后经 `parser.fromJson` 映射到该类型的 Java 对象；`locate(type, name)` 用于“补丁式覆盖已有内容”（`ContentParser.java:1023-1051`）。随后 `parser.finishParsing()` 统一做跨内容字段解析（如引用的方块/物品名字符串 → 对象）。
- **数据补丁 DataPatcher**：`core/src/mindustry/mod/DataPatcher.java` 文件头自述“The current implementation is awful. Consider it a proof of concept.”（`core/src/mindustry/mod/DataPatcher.java:31`）。它允许地图/存档/Mod 在 JSON 中以路径+赋值的形式修改内容对象字段、增删内容（`addedContent/addedVars/resetters/afterCallbacks`），同样用 `ContentParser` 反射解析（`createParser()`，`61-80`）。`DataManager state.data` 负责加载地图内嵌补丁与外部资产（`DataAssetCache` 以 SHA-256 32 字节哈希寻址，随 `NetworkIO.writeAssets/loadAssets` 按需下发给客户端）。
- **蓝图（Schematic）**：`Schematic` = `Seq<Stile>`（`Block + short x,y + Object config + byte rotation`，`Schematic.java:120-140`）+ 标签 + 宽高；`Schematics.writeBase64/readBase64` 用 `Base64Coder` 编解码，二进制里带 `'m' 's' 'c' 'h'` 风格头与版本字节、方块名表、配置对象（`Schematics.java:454-458, 553-555, 570-625`）。蓝图被用于玩家间分享、核心发射 loadout、以及 `BaseGenerator` 生成敌方基地。

## 10. 表现层与交互/网络

### 10.1 渲染与模拟解耦

渲染器 `Renderer` 只读模拟状态：`draw()` 开头 `blocks.checkChanges(); blocks.processBlocks();`（`Renderer.java:323-324`），然后按 `Layer` 顺序执行绘制；`Groups.draw.draw(Drawc::draw)` 是所有“可绘制实体”的统一出口（`433`）。模拟侧不调用任何绘制 API，只在 `BuildingComp.draw()/drawLight()` 等方法里由渲染层回调（`GenericCrafter.java:196-204`）；`Tile.recache()` 是模拟侧唯一能触发渲染缓存的点（`Tile.java:357-360` 等）。按 `Layer` 划分使单位/建筑/子弹自动获得正确的遮挡次序；`SpriteBatch.totalDrawCalls` 等统计由 `BlockRenderer` 记录（`BlockRenderer.java:726`）。客户端无头模式下 `headless=true` 跳过渲染与 UI（`ServerLauncher.java:45`），同一份 `Logic` 无需任何改动。

### 10.2 UI 与输入（与网络的连接点）

输入层（`InputHandler` 及其子类 `DesktopInput`/`MobileInput`）在本地维护 `player.selectedBlock`、旋转、建造计划队列，并在每 66ms 的 `NetClient.sync()` 里把这些字段打包进 `Call.clientSnapshot(...)`（`NetClient.java:760-790` 的 `sync()` 调用）。也就是说**客户端没有独立的“输入消息”协议，玩家输入与本地单位状态合并为一个快照包上报**（`NetClient.java:761-781`）；服务端 `clientSnapshot`（`NetServer.java:755-768`）逐字段接收：`snapshotID, unitID, dead, x,y, pointerX,pointerY, rotation, baseRotation, xVelocity,yVelocity, mining, boosting,shooting,chatting,building, selectedBlock, selectedRotation, plans, viewX/Y/W/H`。服务端处理（`770-902`）：

1. `snapshotID < con.lastReceivedClientSnapshot` 直接丢弃（UDP 乱序保护，`770`）。
2. 对 NaN/Inf 坐标归零（`773-780`）；写回 `player.mouseX/Y/typing/shooting/boosting/selectedBlock/selectedRotation`（`800-806`）；记录视野矩形 `viewX/Y/Width/Height`（`786-789`），供迷雾裁剪（`isSyncHidden`）。
3. 若玩家是建造者：把 `plans` 逐条校验（地块合法、未完成、未被拒、`admins.allowAction` 规则/白名单校验），通过则 `player.unit().plans().addLast(req)`，不通过则 `Call.removeQueueBlock(player.con, x, y, breaking)` 通知客户端移除并记入 `con.rejectedRequests`（`810-841`）。
4. 位置校验：`elapsed = min(Time.timeSinceMillis(con.lastReceivedClientTime), 1500)`；`maxMove = elapsed/1000f * 60f * maxSpeed * 1.1f`；对非严格模式（`verifyPosition = admins.isStrict() && headless`）直接把客户端坐标写进 `unit.move/trns` 再回退到 `prevx/prevy`（即不做速度限制），严格模式则移动 `vector.limit(maxMove)` 的位移，若结果与客户端声称坐标相距超过 `correctDist = tilesize * 14f` 就 `Call.setPosition(player.con, newx, newy)` 传回纠正（`848-880`，常量见 `NetServer.java:52-53`）。
5. 把 `rotation`（机甲多一个 `baseRotation`）与最终 `x,y` 写入复用的 `FloatBuffer fbuffer`（容量 20），再让服务端侧单位 `unit.readSyncManual(fbuffer)` 做插值状态更新（`882-895`）。
6. 更新 `lastReceivedClientSnapshot = snapshotID` 与 `lastReceivedClientTime`（`901-902`）。

`NetConnection` 还保存 `rejectedRequests`（每快照清空）、`chatRate/packetRate` 两个 `Ratekeeper` 限流器、`lastReceivedClientSnapshot/Time`（`core/src/mindustry/net/NetConnection.java:22-33`）。客户端 `NetClient` 用 `removed`（`IntSet`）记录“刚被删除的实体 ID”，读快照遇到同 ID 不会复活旧实体（`NetClient.java:64-66, 527-556`）。

### 10.3 连接、世界流与资产下发（完整握手）

从 `NetClient` 与 `NetServer` 的处理器可以还原完整流程：

1. 客户端连上后发 `ConnectPacket`：`name, locale, mods(Seq<String>), mobile, versionType, color, usid, uuid`（`NetClient.java:105-122`）。
2. 服务端在 `ConnectPacket` 处理器里依次校验：IP/子网封禁 → UUID 变动次数（`admins.checkUuidChanges`）→ 重复连接/ID 占用 → 名称/ID 封禁 → 近期被踢 → 人数上限 → **Mod 兼容性（`mods.getIncompatibility(extraMods)`，多/缺 Mod 都踢）** → 白名单 → 客户端版本/类型一致 → 重名/重复 UUID（严格模式）→ 名字清洗（`fixName` 去掉换行/下划线颜色等，`NetServer.fixName`）→ `Player.create()` 并写初始 Player 数据、分配队伍（`assignTeam`：PvP 选人数最少的队，否则 `defaultTeam`，`NetServer.java:57-75, 138-328`）。
3. `sendWorldAndAssets(player)`：若 `state.data.hasExternalAssets()`（地图/Mod 数据补丁引用了外部二进制资产，如自定义图片/音频/内容 JSON），先设 `determiningAssets=true` 发 `AssetRequirementStream`（`NetworkIO.writeRequiredAssets` 写每个资产的 32 字节 SHA-256，`NetworkIO.java:120-133`）；否则直接 `sendWorldData`（`NetServer.java:330-339, 538-555`）。
4. 客户端 `AssetRequirementStream` 处理器对比本地 `assetCache.has(hash)`，把缺失下标用 `Call.requestAssets(short[])` 发回（`NetClient.java:156-166`）。服务端 `requestAssets` 校验状态机标志后，在 `mainExecutor` 上把请求资产打包成 `AssetStream`（`incremental() == true`，`Packets.java:82-86`）分块流式发送（`NetServer.java:962-996`）。客户端收到 `StreamBegin` 后在独立守护线程加载并缓存，完成后 `Core.app.post(Call::requestWorld)`（`NetClient.java:187-214`）。
5. 服务端 `requestWorld` 校验状态后 `writeWorld(player, FastDeflaterOutputStream)`：先写 `dataPatches`（规则可能依赖被补丁内容，所以补丁必须最先），再写 `rules JSON`、`mapLocales JSON`、地图 tags、`wave/wavetime/tick`、`GlobalVars.rand.seed0/seed1`、玩家 ID 与 Player 数据、内容头、地图瓦片、实体映射、各队计划、世界实体（开启迷雾时按 `u -> !u.inFogTo(player.team())` 过滤，**每人一份裁剪后的世界流**）、标记、自定义块（`NetworkIO.java:30-75`）。全文件经 `WorldStream` 分块（`Streamable`，`NetConnection.sendStream` 每块 ≤ `maxTcpSize = 1100` 字节 + `StreamBegin(total,type)`，`NetConnection.java:108-129`，`Vars.java:171`）。
6. 客户端 `WorldStream` 处理器 `NetworkIO.loadWorld(new InflaterInputStream(...))`，恢复规则/地图/实体后 `finishConnecting()`：`state.set(State.playing); net.setClientLoaded(true); Call.connectConfirm()`（`NetClient.java:149-154, 700-708`）。服务端收到 `connectConfirm` 才把 `con.hasConnected = true`、`player.add()`、发 MOTD、触发 `PlayerJoin` 并让玩家立刻重生（`NetServer.java:998-1028`）。
7. 断线与重连：没有增量重连协议；客户端断线回到菜单，重连即完整的“资产→世界”重传。服务器换图时用 `WorldReloader.begin()/end()` 保存所有远端 Player 对象，广播 `Call.worldDataBegin()` 清空客户端 `Groups`、`logic.reset()`，换图后再对每个玩家 `sendWorldAndAssets(p)`（`core/src/mindustry/net/WorldReloader.java:13-60`）。

### 10.4 帧同步：服务端权威快照 + 客户端插值 + 种子同步

**服务端广播（`NetServer.sync()`，`NetServer.java:1310-1423`）**：

- 每 `snapshotInterval`（可配置，`Config.snapshotInterval`）执行一次：
  - `writeStateSnapshot()`：写 `tps = min(fps,255)`、活跃队伍数、每队**第一个核心的物品模块**（`data.cores.first().items.write(dataWrites)`），再 `Call.stateSnapshot(wavetime, wave, enemies, paused, gameOver, universe.seconds(), tps, rand.seed0, rand.seed1, coreData)`（`1130-1150`）。
  - 实体：`writeEntitySnapshotsAll()` 遍历 `Groups.sync`（`Syncc` 组件实体，即所有带网络同步的实体），每个实体写 `id (int) + (classId&0xFF) (byte) + beforeWrite() + writeSync(dataStreamWrites)`（`1254-1259`），每累到 `syncStream.size() > maxSnapshotSize (800)` 就切一个 `Call.entitySnapshot(sent, bytes)` 不可靠 UDP 包（`1153-1176`）；写出的 `id` 是全局实体 ID（4 字节）+ classId 1 字节，包内用 LZ4（>36 字节时）压缩。
  - 迷雾开启时改为按队 `writeEntitySnapshotsTeam(team, players)`：对每个 `Syncc` 若 `entity.isSyncHidden(team)` 就不写并记入 `hiddenIds`，最后发一个 `HiddenSnapshotCallPacket`（`1179-1219`）；同队多人共享一份字节流。
  - 玩家专属实体（如只有自己看的世界标签）通过 `con.localEntities` → `writeCustomEntitySnapshot(player, ...)` 单发（`1228-1252`）。
- 每 `blockSyncTime`（6 秒）`writeBlockSnapshots()`：遍历 `indexer.getFlagged(team.team, BlockFlag.synced)` 的“需要同步状态的方块”，写 `pos(int) + block.id(short) + build.writeSync(...)`，同样按 800 字节切包（`1103-1128`）。方块是靠 `BlockFlag.synced` 自己声明参与周期同步，属于**粗粒度“定期全量对齐”而非每帧增量**。
- 每 0.5 秒 `buildHealthUpdate` 批量发送被 `healthChanged()` 标记过的建筑血量：`healthSeq.add(pos, floatToRawIntBits(health))`，超过 800 字节即 `Call.buildHealthUpdate(healthSeq)`（`NetServer.java:1351-1377`；标记来源见 `BuildingComp.java:2090-2097`）。
- 每 0.5 秒发送每个玩家当前建造预览计划给同队其他玩家（按 `900/12 = 75` 条一批切分，`NetServer.java:1379-1433`）。

**客户端接收与表现**：

- `stateSnapshot`：更新 `wave/wavetime/enemies/gameOver/暂停态/`，记录 `serverTps`，**直接改写本地 `GlobalVars.rand.seed0/seed1`**（`NetClient.java:614-635`），并读回每队核心物品模块。源码注释坦承“tiny changes in delta and ping can throw everything off again … syncing will only make much of a difference when rand() is called infrequently”（`630-633`）——说明本作**不是严格确定性锁步**，而是“服务端模拟 + 快照同步 + 偶尔对齐随机种子”。
- `entitySnapshot`：对每条 `readSyncEntity`：用 `Groups.sync.getByID(id)` 查实体；没有就 `EntityMapping.map(typeID).get()` 新建、`id(id)`、`readSync(read)`、首次 `snapSync()` 直接贴到目标值、`add()` 并把 id 记入 `removed`（防止别处误加）；已存在则只 `readSync`（`NetClient.java:523-557`）。`Snapshot` 读错误只记录日志不断线（`570-573`）。
- `blockSnapshot`：按 `pos` 找 `tile.build`，校验 `block.id` 一致后 `tile.build.readSync(reads, tile.build.version())`（`588-611`）。
- 插值：`EntityIO.writeSync(false, ...)` 把网络值写到 `_TARGET_` 字段并记 `_LAST_` 与时间戳；`SyncComp.update()` 对“客户端上的非本地实体”或“服务端上的远端玩家”调用 `interpolate()`（`core/src/mindustry/entities/comp/SyncComp.java:34-41`）；生成的 `interpolate()` 计算 `timeSinceUpdate = Time.timeSinceMillis(lastUpdated); alpha = min(timeSinceUpdate/updateSpacing, 2f)`，然后 `field = lerp(last, target, alpha)`（或 `slerp`，`clamped=true` 时再 `Mathf.clamp`）（`EntityIO.java:207-231`）。`@SyncField(true)` 的 `PosComp.x/y`（`PosComp.java:16`）因此平滑；`@SyncLocal` 字段（如 `UnitComp.elevation`，`UnitComp.java:72`）只在非本地视角接收服务器值，本地玩家自己做权威。注意 `alpha` 上限 2 意味着丢包时允许短暂“外推/追赶”。
- 控制器的同步：`TypeIO.writeController/readController`（`core/src/mindustry/io/TypeIO.java:776-937`）只写控制器**类型与输入态**：玩家（类型 0 + player id）、逻辑控制（类型 3 + logic block pos）、`CommandAI`（类型 9：攻击目标（建筑 pos 或单位 id）、目标点、命令 ID、命令队列、姿态位集），其他 AI 只写类型 2，客户端沿用旧控制器或 `GroundAI`（`929-936`，源码注释“TODO I hate this”，且类型 4/6/7/8/9 的历史兼容分支保留在读取端 `862-925`）。单位 `readSync` 时若控制器不对会用 `prev` 复用对象以减少 GC（`838-937`）。
- 超时：`entitySnapshotTimeout = 20 秒`内未收到任何 UDP 快照则提示 `disconnect.snapshottimeout` 并断开（`NetClient.java:40, 665-672`）；连接阶段数据 30 分钟超时（`43, 677-685`）；服务端在 `sync()` 开头检查 `!player.con.isConnected()` 的连接并 `onDisconnect`（`NetServer.java:1313-1317`）。
## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：下表用 Must / Should / Nice 分级；每条给“机制 — 为什么 — 落地要点 — 来源锚点 — 适配代价”。“适配代价”以 Java 参考实现为基准评估（若自研用 C#/Rust/TS，需评估对应语言是否有编译期宏/代码生成等价物）。

### Must（直接决定可维护性与上限）

| # | 机制 | 为什么 | 落地要点（数据结构/伪代码） | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| M1 | 编译期组件拼装实体 + 生成 IO/同步/池化 | 实体种类（单位、建筑、子弹、特效、标记）多且组合爆炸；手写序列化/版本/插值代码必然漂移 | 声明 `Component` 抽象类（字段+方法体，`self()` 指宿主）→ 定义 `EntityDef(组件列表, pooled, serialize)` → 处理器合并字段/方法、为每个实体生成 `write/read/writeSync/readSync/interpolate`、维护 `revisions/<Entity>/<n>.json` 与 `classIds` | `annotations/.../entity/EntityProcess.java:60-430, 663-826`；`EntityIO.java:37-124, 131-231`；`GroupDefs.java:7-16` | 中高：C# 可用 Source Generator，Rust 用 proc-macro/宏，TS 用装饰器+元数据或代码生成脚本；是项目最值钱的投资 |
| M2 | 网格世界 + `TilePreChange/TileChange` 双事件驱动所有派生索引 | 渲染缓存、寻路位图、AI 方块索引、贴靠关系都依赖“哪格变了”；每处各自比较旧新值会漏更新 | `Tile.setBlock/setFloor/setOverlay` 固定顺序：`preChanged()`（发 Pre 事件、旧实体标记 dead）→ 改字段 → `changeBuild()` → `changed()`（重算贴靠、发 Change 事件、标脏） | `Tile.java:240-299, 609-705`；`BlockIndexer.java:56-80`；`Pathfinder.java:150-185`；`ControlPathfinder.java:236-...`；`BlockRenderer.java:106-131` | 低中：只要有统一 `setTile` 入口即可 |
| M3 | 后台线程“预算制”寻路 + 主线程只读完成副本 | 大地图上流场/A* 不能每帧同步算，也不能阻塞主线程；直接共享 `weights` 会读到半成品 | 线程循环：`if(!playing) continue; queue.run(); foreach field: if(dirty && frontier.empty){updateTargets(); dirty=false;} updateFrontier(field, maxUpdateNs); sleep(33ms);`；完成时 `completeWeights = weights.clone()`，主线程仅读 `completeWeights` | `Pathfinder.java:284-355, 382-437, 498-...`；`ControlPathfinder.java:82-85, 1558-1627` | 中：需要明确“谁写谁读”的双缓冲契约与脏标记 |
| M4 | 有序内容类型 + 名字映射 + 可重映射存档头 | 内容会被增删（Mod/更新），纯数字 ID 存档/联机必炸；需要“名字为锚、ID 为快”的混合方案 | 注册表 `contentMap[type][id]` + `nameMap[type][name]`；存档写 `content header`（每个类型的名字列表），读时 `temporaryMapper[oldId] = getByName(name) ?? fallback`；查找默认走 `temporaryMapper` | `Content.java:14-23`；`ContentLoader.java:175-259, 228-259`；`SaveVersion.java:627-676`；`ContentType.java:10-25` | 低 |
| M5 | 分区块 + 长度校验 + 备份回退的存档容器 | 存档要有前向/后向兼容、能定位损坏区段、能容忍写到一半崩溃；单个大流无法部分升级 | `MSAV` 头 + `int version` + 7 个 `[len][bytes]` 区段（meta/patches/content/map/entities/markers/custom）；读时 `CounterInputStream` 校验长度；`save()` 先备份旧档、读失败回退备份；读新版本未知则报错 | `SaveIO.java:21-33, 39-52, 126-185`；`SaveVersion.java:64-88`；`SaveFileReader.java:83-99` | 低中 |
| M6 | 双层“瓦片游程压缩 + 只写多方块中心实体” | 世界存档体积与建造频率是主要 IO；每格写完整对象不可接受 | floors: `short floorId, short overlayId, byte run≤255`；blocks: `short blockId, byte flags, (run)`；建筑只在 `tile.isCenter()` 写 `build.version() + writeAll(out)`；其余格仅写代理 ID | `SaveVersion.java:213-290`；`Tile.java:220-230` | 低 |
| M7 | 服务端权威快照 + 输入快照合并 + `_TARGET_/_LAST_` 插值 | 协作/对抗多人需要防作弊与平滑表现；独立输入包/状态包会放大包数 | 客户端 15Hz 发一个 `clientSnapshot`（单位 ID、位置、速度、指针、选中方块、建造计划、视野）；服务端校验速度 `maxMove = elapsed/1000*60*maxSpeed*1.1` 并只广播 `Groups.sync` 的实体（≤800 字节/包，UDP），每实体 `id+classId+writeSync`；客户端 `lerp(last,target,min(dt/spacing,2))` | `NetServer.java:754-903, 1103-1259, 1310-1423`；`NetClient.java:523-655, 760-790`；`EntityIO.java:131-231`；`SyncComp.java:34-41` | 中高：但这是“非确定性游戏同步”的成熟折中 |
| M8 | 规则数据化（`Rules` 作为整局可变参数包） | 战役、沙盒、PvP、编辑器共用一套模拟，差异全部体现在规则字段与倍率上，而不是写多个 `GameMode` 分支 | `Rules` 是纯数据对象（`waves/waveSpacing/winWave/pvp/fog/buildAi/unitCap/倍率/逻辑权限...`），随存档 JSON 存、随世界流下发；模拟各处在读规则处做判断 | `Rules.java:25-165`；`SaveVersion.java:114-152`；`Logic.java:104-121, 329-373` | 低 |
| M9 | 生产/消耗统一 `Consume` 接口（效率取最小值）+ 物品/液体模块按 ID 索引数组 | 工厂类游戏有几十种“投入→产出”；把检查库存散落各类方块会失控；`HashMap<Item,Integer>` 在每帧每格调用下太慢 | `Consume[] nonOptionalConsumers/optionalConsumers/updateConsumers`；每帧 `efficiency = min(cons.efficiency(self()))`，仅 `efficiency>0` 时 `cons.update(self())` 扣料；模块 `int[] items = new int[itemCount]`、`float[] liquids` | `BuildingComp.java:1918-2011`；`Consume.java:8-62`；`ItemModule.java:26-28`；`LiquidModule.java:26` | 低中 |

### Should（显著提升工程质量与性能）

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| S1 | 生产、库存、液体与逻辑的统一“进度 = edelta / craftTime”时间缩放 | 需要可暂停、单建筑加速、按效率变速 | `delta() = Time.delta * timeScale`；`edelta() = efficiency * delta()`；`getProgressIncrease(t) = edelta()/t`；`timeScaleDuration` 自动回落 | `BuildingComp.java:1924-1935, 2270-2282` | 低 |
| S2 | 建筑休眠（1 秒空闲移出更新组）+ 池化延迟释放 | 大工厂中绝大多数方块空转；直接 `remove` 会破坏迭代 | `sleep(): sleepTime += delta; if(sleepTime>=60){remove(); sleeping=true;}` `noSleep()` 反向；实体 `remove()` 仅 `Groups.queueFree(this)`，下帧开头 `Pools.free` | `BuildingComp.java:628-672`；`Conveyor.java:258-263, 297`；`EntityProcess.java:606-608, 697-718` | 低 |
| S3 | 30×30 分块渲染缓存（地块 ChunkMesh + 静态建筑 SpriteCache）+ 层序常量 | 每帧重画全图瓦片/建筑会爆 draw call；用 CPU 网格/SpriteCache 把同材质同层合批 | 地块：`ChunkMesh[chunks][30][30][layer]`，脏块重建顶点数组；建筑：每块每层 `SpriteCache(16382 - 16382%5400)`；`Tile` 改动只标脏所在块；`Layer` 定义 z 常量 | `FloorRenderer.java:35-58, 264-330`；`BlockRenderer.java:30, 152-232, 611-706`；`Layer.java` | 中：平台相关（OpenGL 网格/SpriteCache） |
| S4 | 实体空间索引用四叉树 + 交叠查询 + 视口裁剪 | 单位/子弹/建筑数量大，O(N²) 碰撞与 O(N) 索敌不可行；`EntityGroup` 内置 `QuadTree`/`IntMap` | `spatial=true` 组带 `QuadTree`；`intersect(x,y,w,h)` 复用 `intersectArray`；绘制时 `viewport.overlaps(x-clip/2,...,clip)` | `EntityGroup.java:46-62, 168-178, 202-236`；`GroupDefs.java:10-11`；`PhysicsProcess.java:168-251` | 低中 |
| S5 | 后台物理：按碰撞层分世界 + 后台算副本 + 主线程回写位移 | 防作弊/防穿越需要单位互不重叠；主线程做 N² 碰撞会卡 | `layers=4`；后台 `PhysicsWorld.update()`：`tree.fill` → 相交对按质量比推开 `/1.25`；`begin()` 先 `future.get()` 再用 `body.x - startX` 调 `entity.move`，重置 `start=entity` 后再提交 | `PhysicsProcess.java:19-31, 52-120, 164-251`；`AsyncCore.java:40-91` | 中 |
| S6 | 宏观“回合结算”与微观实时模拟分层（星球战役） | 世界模拟类游戏需要“离线/宏观推进”；它用固定 `turnDuration` 回合统一结算扇区产出、出口、入侵概率，再让玩家进入某个扇区实时游玩 | `Universe.update()` 每 2 分钟 `runTurn()`：`newSeconds = turnDuration/60`；每扇区 `items += production.mean * newSeconds`（受容量截断）；`chance(baseInvasionChance*(0.8+(nearEnemyBases-1)*0.3))` 触发入侵并写 `winWave`；每扇区状态单独 JSON 存 | `Universe.java:63-97, 151-267`；`Sector.java:101-121, 188-236`；`Vars.java:127-131` | 低中：对 WorldBox-like 的国家/经济/文明演化极适配 |
| S7 | 标志位索引（BlockFlag）替代全图扫描 | 单位/AI 的“找最近的 X”极高频；全图遍历不可接受 | 方块声明 `flags = EnumSet.of(BlockFlag.core, ...)`；`flagMap[team][flag]` 在 `TileChangeEvent` 增删；查询 `Geometry.findClosest(x,y,getFlagged(team,flag))`；矿石再按 20×20 象限表索引 | `BlockIndexer.java:29-50, 56-80, 314-321`；`Block.java:254`；`AIController.java` 中 `targetFlag` | 低 |
| S8 | 编译期生成 RPC 与包类（`@Remote`） | 网络协议方法一多，手写发送/接收/注册/序列化极易漏改 | 注解参数 `targets/called/variants/forward/unreliable/priority`；处理器为每个方法生成 `Call.xxx` 本地执行/发送分支与 `XxxCallPacket implements Packet`，静态注册到 `Net.registerPacket`；`ValidateException` 统一捕获 | `Annotations.java:184-253`；`RemoteProcess.java:24-73`；`CallGenerator.java:92-93, 224-390`；`Net.java:46-57, 340-368` | 中高：可用代码生成脚本替代 |
| S9 | 数据补丁/内容资产按哈希随存档-网络下发 | 地图或存档依赖“被改过的内容”时，不补丁就加载失败或语义漂移；Mod 下载大资产不适合整体塞进地图 | 存档/世界流最先写 `patches` 区段（内嵌资产或 SHA-256 引用）；联机时先发 `AssetRequirementStream`（32 字节哈希表）→客户端回报缺失下标 → `AssetStream` 增量流 → 再发世界 | `SaveVersion.java:604-625`；`NetworkIO.java:30-75, 120-176`；`NetServer.java:538-555, 962-996`；`NetClient.java:156-214` | 中 |
| S10 | 存档用“版本号 + 历史 revision JSON”驱动代码生成 | 实体字段变更频繁，手写迁移分支会漏；把“历史字段表”变成构建产物 | 处理器在每实体 revision 目录读所有 `N.json`（按 version 排序），字段集变化时自动写新 revision；生成 `read` 的 `switch(REV)` 分支 | `EntityIO.java:37-124, 327-351`；`annotations/src/main/resources/revisions/`（205 文件） | 低（若用 M1 则几乎免费） |
| S11 | 游戏内可编程逻辑块（受限 VM + 单步执行 + 指令注解生成文本 IO） | 让玩家自动化，是“模拟世界可被玩家编程”的低成本扩展；必须限制算力防单方块拖垮全局 | 每方块 `accumulator += edelta()*ipt`，上限 `maxInstructionScale*ipt`，`while(acc>=1){runOnce(); acc--;}`；指令基类 `LInstruction`，`@RegisterStatement("name")` 由处理器生成 `LogicIO.write/read` 文本互转 | `LogicBlock.java:45-48, 556-571`；`LExecutor.java:40, 110-121`；`LogicStatementProcessor.java:13-60` | 中 |

### Nice（锦上添花 / 思路可借鉴）

| # | 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| N1 | 热路径集合用原始类型容器（`IntMap/LongMap/IntSeq/Bits/Seq`）与复用缓冲 | 避免装箱与 GC 抖动；每帧数十万次操作下明显 | 同 6.1 表；例如生成代码的 `Groups` 数组、`IntSet removed`、复用 `FloatBuffer fbuffer(20)` | `NetServer.java:46-50`；`EntityGroup.java:51-59`；`NetClient.java:64-69` | 低 |
| N2 | 内置分段性能计数器 `PerfCounter` | 性能回归可观测；玩家/开发都能看哪段卡 | `PerfCounter.xxx.begin()/end()` 包住 `updateEntities` 各阶段，`ClientLauncher` 每帧把未归类时间扣到 `other` 并 `checkUpdate()` | `Logic.java:464-500`；`ClientLauncher.java:272-282` | 低 |
| N3 | 光照 1/4 分辨率渲染 + Blending 技巧 | 全屏光照逐像素成本高；低分辨率 + 双线性放大观感足够 | `scaling=4`；`Gl.blendEquationSeparate(Gl.funcAdd, Gl.max)` 累加灯光，再用 `Shaders.light` blit | `LightRenderer.java:17, 190-226` | 低中 |
| N4 | 编队在后台用“压缩 + 伪物理推挤”求位置 | 圆形单位在目标点容易重叠；直接随机偏移不自然 | 计算质心→相对坐标；后台循环：整体向质心 `lerp 0.3` 压缩直到面积占比 >0.7 或 20 轮，再 `IntQuadTree` 两两推开，上限 `40` 总迭代与 `min(1+pow(n,0.65)/10,6)` 物理迭代 | `UnitGroup.java:22-100` | 低 |
| N5 | 蓝图 Base64 与“蓝图即 BaseGenerator 部件” | 玩家建造的 base 可复用来生成敌方基地，极大丰富程序化内容 | `Schematic(Seq<Stile>, tags, w, h)`；`writeBase64/readBase64`；`BaseGenerator` 按 `difficulty` 从 `bases.parts/cores` 抽样并 `Schematics.place` | `Schematic.java:120-140`；`Schematics.java:454-458, 553-555`；`BaseGenerator.java:47-100` | 低 |

## 12. 避坑、失败教训与未竟之处

> 全仓 `core/src` 下 `TODO|FIXME|HACK|XXX` 共 372 处命中（`rg -c` 求和），以下只列有工程含义、能反推出教训的真实证据。

| 坑 / 警示 | 证据锚点 | 触发条件 / 说明 | 给自研项目的教训 |
|---|---|---|---|
| 跨线程共享 `LongMap fields` 无锁访问 | `ControlPathfinder.java:126-130`（注释“very dangerous usage … accessed from the main thread … written to on the pathfinding thread”）；`1205-1210`（`catch(Exception ignored)` 注释“rare crash due to remove() elsewhere”） | 玩家高频下达移动命令、后台线程同时 `remove` 失效 `FieldCache` | 不要照抄“主线程读、工作线程写同一 Map”；改为快照式发布（主线程 `ConcurrentHashMap`/原子替换引用或双缓冲列表） |
| 非确定性随机种子同步只是权宜 | `NetClient.java:630-633`（注释“far from a guarantee … tiny changes in delta and ping can throw everything off again”）；`Team.java:49-59`（为抵消新增队伍导致的随机序列偏移而 `setSeed(8)` 后手动 `Mathf.random()` 3 次） | 任何依赖全局 `Mathf.rand` 的模拟在客户端/服务端或不同帧率下分叉 | 不要把“同步种子”当确定性同步；要么服务端权威（本项目做法），要么固定步长 + 无浮点/顺序无关的确定性 Rand 且所有系统同序消费 |
| 主循环变步长，`fixedUpdate` 基础设施闲置 | `EntityGroup.java:101-145` 定义了固定步长更新但全仓无调用（`rg` 验证）；`Time.delta` 被夹在 `[0.0001, 4]`（`ClientLauncher.java:84-87`） | 低帧率/后台限帧时模拟变慢且结果依赖帧时间 | 物理/经济等敏感系统应固定步长 + 插值渲染；本项目证明“有接口但不用”会留下持续的帧率耦合隐患 |
| 计划预览整批重发，作者自认浪费带宽 | `NetServer.java:1379`（“big bandwidth waster, it would be nicer to have a diff system instead”）；`1379-1419` | 多人建造、计划多时每 0.5 秒全量重发 | 做差量/增量编码（per-group 已发集合）或只发 hash + 变更 |
| 方块 IO 为历史包袱式版本判断 | `BuildingComp.java:186`（“legacy mess; in future versions, it should be replaced with a different system that has a 1-integer module bitmask + byte version”）；`writeBase/readBase` `185-272` | 新增模块时需改 `moduleBitmask` 并兼容 `version <= 2/3/4` 旧档 | 从一开始就为“可选模块”“版本字节”“字段存在位”设计通用帧（TLV 或位图+长度前缀），别用 `if(version<=2)` 递增补丁 |
| 单位控制器网络同步靠“类型号 + 历史分支堆叠” | `TypeIO.java:831, 862-936`（注释“hate”“TODO I hate this”，type 4/6/7/8/9 并存，未知分支按 `prev` 妥协） | 控制器种类增加/字段变化时，双端必须同时兼容旧包型 | 给“控制器状态”定义独立可版本化的结构体/组件，别把类型码写成隐式协议版本 |
| 数据补丁系统仅原型质量 | `DataPatcher.java:31`（“The current implementation is awful. Consider it a proof of concept.”）；`688` 有 `//HACK: listen for creation of objects once` | 复杂补丁/Mod 覆盖内置内容时行为难预测 | 若做“运行时改内容”的 Mod 系统，用声明式 schema + 显式生命周期，不要反射乱改 |
| 世界新事件全量重算流场 | `Pathfinder.java:201`（“TODO: this is super slow and forces a refresh for every tile changed!”） | 玩家大规模连续建造/拆除 | 做按区域失效与局部重算（`ControlPathfinder` 的簇机制是更正确的方向）；或把 tile 变更合批到每 100ms 一次（已有 `refreshIntervalMs`） |
| `visibleFlags` 只有 64 位、服务器不可用 | `BuildingComp.java:73-74`（“TODO Each bit corresponds to a team ID. Only 64 are supported. Does not work on servers.”） | 队伍 ID > 63 或服务端逻辑读它 | 设计“可见性/发现度”时用按队伍分块的位集或独立可见性图，别把队伍数写死在 `long` 里 |
| 256 队伍硬编码 | `Team.java:29`（`Team.all = new Team[256]`）；`Pathfinder.java:98`（`Flowfield[256][][]`）；`ControlPathfinder.java:113`（`Cluster[256][][]`） | 想扩展更多势力/文明 | 用可增长的 `Seq`/稀疏 Map 或明确把上限写进设计契约 |
| 文本/资源假设静态数组长度（Mod 晚加载） | `ItemModule.java:49-50`（`if(items.length != len) items = Arrays.copyOf(...)`）；`ItemModule` 构造时 `new int[content.items().size]`（`26-28`） | 读档/中途加载 Mod 使 `content.items().size` 变化 | 物品槽数组要么在最终内容加载后统一构建，要么用按需稀疏表 |
| 休眠/唤醒与 `timeScale` 的协作易漏 | `Conveyor.java:258-263` 只有 `len == 0 && Mathf.equal(timeScale,1f)` 才 `sleep()`；`BuildingComp.java:2273-2275` `timeScaleDuration` 到期时并未自动 `noSleep()` | 传送带被减速/加速时可能提前休眠或醒不来 `[推断]` | 把“是否有工作”抽成统一的 `isIdle()` 谓词并由系统帧统一 sleep/noSleep，而非散落各 `updateTile` |
| 全局静态状态 + `import static Vars.*` 导致测试/多实例困难 | `Vars.java:266-303`、`Logic.java:27`、`ClientLauncher.java:177-182`；测试只能走 `HeadlessSetup` 无头启动（`tests/src/test/java/...`） | 想在单进程跑多个世界/回放/单元测试 | 至少把 `World/Loader` 做成可注入对象；或学习其“无头模式跑集成测试”的折中 |
| 渲染 GL 版本与硬件兼容坑 | `ClientLauncher.java:56-75`（Intel GPU 强制 GL 2.x 防内存损坏；纹理 <4096 警告严重性能问题）；`ShaderLayer` 依赖多张 framebuffer | 移动端/老旧显卡 | 渲染缓存设计要有多档降级路径（图集大小、GL 版本、是否开光照/效果缓冲） |
| `@SyncField` 仅支持 float | `EntityProcess.java:386-389`（非 float 直接报错）；`EntityIO.java:207-231` | 想同步布尔/枚举/对象时需手动 `@NoSync` 用其他字段 | 同步字段类型先做小集合（float/int/bool 位），其余走事件/命令 |
| 存档中“所有实体世界写一遍”的规模上限 | `SaveVersion.java:423-447`（`Groups.all + Groups.unit` 全量写）；`NetServer` 世界流同样全量 | 单位/特效极多时存档与加入世界的时间线性增长 | 对海量单位做分区持久化或增量存档（WorldBox-like 尤其要注意，因为“小人/动物”数量会远大于本作的单位数） |

**“不要照抄”清单**：
1. 不要照抄 `ControlPathfinder.fields` 的跨线程无锁访问与 `catch(Exception ignored)`；
2. 不要照抄 `BuildingComp.writeBase/readBase` 的“版本号递增 if”模式，改用通用 TLV/位图表；
3. 不要照抄 `TypeIO.writeController` 的类型码堆叠（type 4/6/7/8/9）；
4. 不要照抄“全局静态 Vars + 静态随机数 `Mathf.rand` 贯穿一切”的确定性假设；
5. 不要照抄 `ItemModule` 构造时按当前内容数量定长数组的隐式假设；
6. 不要把“同步随机种子”当成确定性帧同步方案（它自己注释已否定）。

## 13. 关键源码导读路径

1. `core/src/mindustry/core/Logic.java:502-621` — 主循环 `Logic.update()`：帧内阶段顺序、服务端/客户端/暂停分支、`updateEntities()` 的顺序表（`464-500`）。
2. `core/src/mindustry/ClientLauncher.java:84-87, 167-182, 257-261` — 客户端 delta 换算、模块注册顺序、`asyncCore.begin/end` 包裹 `super.update()`。
3. `server/src/mindustry/server/ServerLauncher.java:40-84` — 无头服务端 `init()`：同一套内容加载 + `headless=true` + 监听器链。
4. `core/src/mindustry/core/GameState.java:16-50, 114-121` — 全局状态字段（`tick/updateId/rules/teams/data`）与 `State{paused,playing,menu}`。
5. `annotations/src/main/java/mindustry/annotations/Annotations.java:18-114, 184-253` — `@SyncField/@SyncLocal/@NoSync/@Component/@EntityDef/@GroupDef/@Remote` 全部元语义。
6. `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60-148, 231-430, 590-826` — 三轮注解处理：组件接口→实体类/字段合并/池化/分组→`Groups` 与 `EntityMapping` 生成。
7. `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:37-124, 131-231, 233-301` — revision JSON 自动维护、`write/read/writeSync/readSync/interpolate` 生成规则（含 `_TARGET_/_LAST_` 插值公式）。
8. `core/src/mindustry/entities/EntityGroup.java:46-145, 168-178, 258-327` — `Seq+QuadTree+IntMap`、`fixedUpdate`、视口裁剪、swap-remove 与索引修复。
9. `core/src/mindustry/entities/GroupDefs.java:7-16` — 10 个全局实体组定义（spatial/mapping/collide/update 标志）。
10. `core/src/mindustry/entities/comp/BuildingComp.java:185-282, 628-672, 1950-2011, 2261-2282` — 方块 IO/位掩码版本、休眠、`Consume` 效率计算、`update()`。
11. `core/src/mindustry/world/Tile.java:236-334, 609-705` — `setBlock/setFloor` 与 `preChanged/changed` 双事件，多方块中心/代理机制。
12. `core/src/mindustry/world/Build.java:24-160, 183-273` — `@Remote beginBreak/beginPlace` 与 `validPlaceIgnoreUnits` 完整校验规则。
13. `core/src/mindustry/world/blocks/power/PowerGraph.java:216-330` — 电网每帧结算（缺电用电池/充电/`coverage` 分配）与 `reflow/add/remove` 图重建。
14. `core/src/mindustry/world/blocks/distribution/Conveyor.java:254-306` — 归一化槽位传送带更新与物品交接协议。
15. `core/src/mindustry/ai/Pathfinder.java:95-111, 221-278, 284-355, 382-437` — 流场寻路：打包瓦片位图、后台线程预算、完成副本与避让叠加。
16. `core/src/mindustry/ai/ControlPathfinder.java:26-150, 1134-1212, 1558-1627` — HPA* 控制寻路：代价常数、12×12 簇、请求缓存、失效与平滑替换。
17. `core/src/mindustry/ai/BlockIndexer.java:29-80, 314-321` — `BlockFlag` 索引与 20×20 矿石象限表。
18. `core/src/mindustry/ai/WaveSpawner.java:62-155, 170-226` — 波次生成、地面/空中出生点、核心附近生成与出生效果。
19. `core/src/mindustry/core/NetServer.java:754-903, 1103-1259, 1310-1423` — `clientSnapshot` 校验、状态/实体/方块/血量快照与周期同步。
20. `core/src/mindustry/core/NetClient.java:523-655, 700-790` — 实体/方块/状态快照读取、插值入口、超时与 `sync()` 上报。
21. `core/src/mindustry/net/NetworkIO.java:30-118` — `writeWorld/loadWorld` 世界流格式与迷雾裁剪。
22. `core/src/mindustry/net/ArcNetProvider.java:479-592` — `PacketSerializer`：包 ID、长度、LZ4 压缩阈值 36 字节、ThreadLocal 缓冲。
23. `core/src/mindustry/io/SaveVersion.java:64-88, 213-290, 398-553, 627-676` — 存档 7 区段、游程压缩、实体映射/读取、内容名映射。
24. `core/src/mindustry/game/Universe.java:63-97, 151-267` — 宏观回合 `runTurn()`：产出/进出口/入侵概率/自动保存。
25. `core/src/mindustry/graphics/FloorRenderer.java:20-58, 264-330` 与 `BlockRenderer.java:152-232, 611-706` — 分块网格与 `SpriteCache` 缓存管线。
26. `core/src/mindustry/async/PhysicsProcess.java:19-31, 52-120, 164-251` 与 `AsyncCore.java:40-91` — 四层后台物理与 begin/end 同步协议。
27. `core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48, 556-571` 与 `LExecutor.java:110-121` — 逻辑块算力上限与单步 VM。

## 14. 局限与未验证项

1. **未读完整的大文件**：`input/InputHandler.java`(2561)、`ui/**`、`logic/LStatements.java`(2598)、`world/blocks/**` 的大量具体方块（炮塔、工厂、单位工厂、payload 等）只按需检索/读了代表性类，未逐行通读；对炮塔 AI、单位工厂生产流程、payload 搬运等仅基于公共基类与 `BuildingComp/Consume/UnitComp` 推断，报告未展开处避免写死细节。
2. **平台层**：`desktop/`、`android/`、`ios/` 只读了 `DesktopLauncher`、`ServerLauncher`、`ServerControl` 关键段，未验证各平台后端差异；`arc.*`（Arc 引擎框架，非本仓库）的内部实现（如 `Seq/IntMap/QuadTree/Events/Time/Net`）只能从调用点推断其语义，未核对源码。
3. **未运行与未实测**：所有性能数字（如 800 字节快照、12ms 寻路预算、30×30 分块）来自源码常量，**未实测**在典型地图/单位规模下的帧率、带宽、存档体积。
4. **确定性结论的边界**：本项目并非严格锁步确定性同步（`NetClient.java:630-633` 注释已说明种子同步不保证一致），所以报告将其归为“服务端权威 + 快照同步”；客户端本地单位预测的具体规则（`PhysicsProcess` 中 `body.local` 与非本地单位的差异、`readSyncManual` 的插值追赶）只读到主路径，未推导出完整的误差收敛结论。
5. **Mod 与数据补丁细节**：`ContentParser`(1496 行)、`DataPatcher`(920 行) 只精读了入口与加载顺序，未逐一阅读各种 `ContentType` 的解析器实现；对“JSON 里哪些字段可写/如何解析引用”的判断以 `ContentParser.parse` 与类型定义为据，属于 `[归纳]`。
6. **测试覆盖**：仅列出 `tests/` 文件清单，未阅读断言内容，因此不评价其测试质量。
7. **版本/行号漂移**：本地为浅克隆单提交（`19a0f40d`），部分源码注释提到 issue 编号与历史版本（如 `TypeIO` 的 type 4/6/7/8）；引用行号以该提交为准。
## 15. 架构自测：十个必须能回答的问题

> 每问给出带真实锚点的逐点回答；“完整调用链”以“玩家放置一个方块”为主线。

### (1) 入口到第一帧模拟的完整调用链？

- **桌面客户端**：`DesktopLauncher.main()`（`desktop/src/mindustry/desktop/DesktopLauncher.java:45-...`）→ `new SdlApplication(new DesktopLauncher(arg), cfg)`（同文件 `49` 附近）→ 框架回调 `ClientLauncher.init()` → `setup()`（`core/src/mindustry/ClientLauncher.java:48-...`）：`Time.setDeltaProvider(...)`（`84-87`）→ `assets.load(new Vars())` 触发 `Vars.loadAsync()` → `Vars.init()`（`core/src/mindustry/Vars.java:311-394`，`Groups.init()`、`new ContentLoader()`、`new World()`、`new Universe()`、`new AsyncCore()`、`new Pathfinder()`、`new ControlPathfinder()` 等）→ `content.createBaseContent()`（`ClientLauncher.java:167`）→ `add(logic = new Logic()); add(control); add(renderer); add(ui); add(netServer); add(netClient);`（`177-182`）→ `content.init()` 与 `content.load()`（`186-189`）→ `assets` 加载完成回调触发 `ClientLoadEvent`、`clientLoaded = true`（`236-255`）。
- **每一帧**：`ClientLauncher.update()`：`asyncCore.begin()`（`257`）→ `super.update()`（`259`，Arc 的 `ApplicationCore` 依次调用监听器 `logic.update()`、`control.update()`、`renderer.update()/draw()`、`ui`、`netServer.update()`、`netClient.update()`）→ `asyncCore.end()`（`261`）。`Logic.update()`（`core/src/mindustry/core/Logic.java:502-621`）在 `state` 仍为 `menu` 时只触发 `Trigger.update` 与 `universe.updateGlobal()`；玩家点击开始后 `Logic.play()` 把 `state.set(State.playing)`、设 `wavetime`、`new GameStats()`、发 `PlayEvent` 并发放核心初始物品（`Logic.java:269-297`）。从下一帧起 `state.isGame()` 且 `!state.isPaused()` 才执行 `state.tick += delta*60`、`Time.update()`、`updateEntities()` 等模拟段（`519-611`）。
- **服务端**：`server/src/mindustry/server/ServerLauncher.java` 的 `main` → 无头应用回调 `init()`（`40-84`）：`Core.settings.setDataDirectory(...)`、`headless = true`、`Vars.init()`、`content.createBaseContent()`、`mods.loadScripts()`、`content.createModContent()`、`content.init()`、`mods.loadModPatches()`，然后 `addListener(asyncCore.begin → logic → netServer → ServerControl → asyncCore.end)`（`75-79`）。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

1. `Logic.update()` 开头：`Events.fire(Trigger.update)` → `universe.updateGlobal()`（行星位置）→ 设置脏时保存（`Logic.java:509-515`）；
2. 进入 playing：`state.enemies` 重算（服务端）→ `state.tick += delta*60; state.updateId++`（`527-529`）→ `state.teams.updateTeamStats()`（每队核心/单位/玩家缓存、敌对表，`core/src/mindustry/game/Teams.java:181-266`）→ 迷雾 `fogControl.update()` → 战役 `sector.info.update(); universe.update()`（可能触发 `runTurn()`）→ `Time.update()`（推进时间与延迟任务）→ `logicVars.update()`；
3. 服务端专属：`updateWeather()`、各队 `fillItems`、`BaseBuilderAI/RtsAI`、`prebuildAi` 刷核心单位（`Logic.java:549-587`）；
4. `objectives.update()` → 波次倒计时（`wavetime -= Time.delta`）→ 到点 `runWave()`（`spawner.spawnEnemies(); state.wave++; ...; Events.fire(WaveEvent)`，`315-325, 593-601`）→ `envAttrs` 合并规则与天气属性（`603-606`）；
5. `updateEntities()`（`464-500`）：**池回收 → 子弹/单位物理 → 玩家 → 特效 → `all` 组 → 单位（`type.update` + `controller.updateUnit`）→ 电网 → 建筑（`updateConsumption`→`updateTile`）→ 子弹移动 → 子弹碰撞**；
6. `Events.fire(Trigger.afterGameUpdate)` → `checkGameState()`（胜负判定，`327-374`）；客户端则由 `Renderer.draw()` 按 `Layer` 读状态渲染、`NetClient.update()` 读快照插值；服务端 `NetServer.update()` → `sync()` 广播快照。
- **依赖关系**：物理在单位 AI 之前（先解碰撞再决策）；电网在建筑之前（建筑消费读取 `power.status`，`PowerGraph.update()` 计算 `efficiency` 所需的电力覆盖率并写回每个消费者的 `power.status`，`PowerGraph.java:216-257`）；建筑在子弹碰撞前（炮塔等先更新状态，子弹后做命中检测）`[归纳]`。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **新物品**：在 `core/src/mindustry/content/Items.java` 声明 `public static Item xxx = new Item("name", Color){{ ... }}`；`ContentLoader.createBaseContent()` 里 `Items.load()` 执行（`core/src/mindustry/core/ContentLoader.java:58-74`）；构造 `Content()` 自动 `id = content.getBy(type).size` 并自注册（`core/src/mindustry/ctype/Content.java:20-23`）。本地化键 `item.name.name` 写入 `core/assets/bundles/bundle.properties`。注意 `ItemModule.items` 长度取加载时 `content.items().size`（`ItemModule.java:26-28`）。
- **新方块**：① 在 `core/src/mindustry/world/blocks/<category>/` 写 `class Xxx extends Block` 及内部 `class XxxBuild extends Building`，构造器设 `update/rotate/hasItems/consumesPower/requirements/consumers/group/flags` 等；② 在 `core/src/mindustry/content/Blocks.java` 声明 `public static Block xxx = new Xxx("xxx"){{ ... }}`（匿名子类做参数覆盖，惯例写法）；③ 贴图按名字约定，通过 `@Load("@-...")` 由 `LoadRegionProcessor` 在编译期生成 `Core.atlas.find` 代码（`Annotations.java:124-141`、`annotations/src/main/java/mindustry/annotations/misc/LoadRegionProcessor.java`）；④ 需要 AI 查找则加 `flags = EnumSet.of(BlockFlag.xxx)` 并在 `BlockIndexer` 自动建索引；⑤ 需要科技解锁则在 `content/TechTree.java`（`SerpuloTechTree/ErekirTechTree`，`ContentLoader.java:72-73`）挂节点。
- **新单位/实体类型**：① 在 `core/src/mindustry/entities/comp/` 写新 `@Component`（或复用现有）；② 在 `content/UnitTypes.java` 用 `@EntityDef({Unitc.class, Xxxc.class}) UnitType foo = new UnitType("foo"){{...}};`（`UnitTypes.java:34-93`）；③ 可选 `type.aiController = GroundAI::new`、`weapons`、`abilities`；④ 构建时 `EntityProcess` 生成实体类、分配新 `classIds`、写 revision JSON。武器/子弹为 `Weapon`/`BulletType` 数据对象（`core/src/mindustry/type/Weapon.java`、`entities/bullet/*`）。
- **新事件**：在 `core/src/mindustry/game/EventType.java` 加 `public static class XxxEvent{ ... }`，在触发点 `Events.fire(new XxxEvent(...))`，订阅方 `Events.on(XxxEvent.class, e -> ...)`（示例：`Logic.java:41-51`）。
- **新逻辑指令**：在 `core/src/mindustry/logic/LStatements.java` 写 `@RegisterStatement("myop") class MyOpI extends LStatement`，处理器生成 `LogicIO` 的读写分支（`LogicStatementProcessor.java:13-60`）。
- **Mod 内容**：无需改 Java，在 Mod zip 的 `content/<type.folderName>/*.json|hjson` 放同名文件即可被 `Mods.loadContent()` 发现（`Mods.java:870-930`）；或 `contentOrder` 指定顺序；补丁放 `patches/*.json|hjson`（`940-956`）。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

- **单位 AI**：`UnitComp.update()` 每帧 `type.update(self())`（子类型钩子）→ 环境/边界/坠落检查 → `if(!net.client() && !dead && shouldUpdateController()) controller.updateUnit();`（`UnitComp.java:858-861`）→ `AIController.updateUnit()`（`core/src/mindustry/entities/units/AIController.java` 的 `updateUnit`）：`fallback` 切换 → `updateVisuals()` → `updateTargeting()` → `updateWeapons()`（`retarget()` 按 `Interval(4)` 节拍每 40/90 tick 重索敌；`findMainTarget(x,y,range,targetAir,targetGround)` → `Units.closestTarget(...)`（遍历 `Groups.unit` 四叉树/距离）；`Predict.intercept(unit, mount.target, weapon.bullet)` 计算提前量；设置 `mount.shoot/mount.rotate`）→ `updateMovement()`（子类实现）。
  - **实例 — 玩家下达移动命令**：`CommandAI` 的 `targetPos` 被设为目标（来自 RTS 指令或服务端同步）→ `CommandAI.updateUnit()` 取 `pathfinder` 得下一格（`AIController.pathfind`：`pathfinder.getField(unit.team, costType, pathTarget).getNextTile(tile, avoidance ? unit.id : 0)` → `unit.movePref(vec)`）→ 有 `UnitGroup` 则用 `offsetedDestination = target + formation offset`（`CommandAI.java` 中 `currentDestination` 相关段）；`GroundAI` 不作 `movePref` 而是 `ControlPathfinder.getPathPosition(unit, destination, mainDestination)` 取局部流场指向的下一步（`ControlPathfinder.java:1130-1212`）→ `UnitComp.movePref` → `moveAt(vector, acceleration)`（`UnitComp.java:101-105`，`vel += (target - vel).limit(accel*len*delta)`）→ 主线程 `PhysicsProcess.begin()` 用后台 `PhysicsWorld` 解重叠并 `entity.move(dx,dy)`。
- **建造任务**：`BuilderComp.update()`（`BuilderComp.java:45-108`）每帧 `buildCounter += edelta()`；从 `plans` 队列挑最近的合法计划 → `Call.beginPlace(self(), block, team, x, y, rotation, instantBuild ? config : null)`（`173`）→ 服务端 `Build.beginPlace` → `tile.setBlock(sub, team, rotation)` 放 `ConstructBlock` → 之后 `ConstructBuild` 在 `updateTile` 里按 `progress += edelta()/buildTime` 推进，完成后 `ConstructBlock.constructFinish(tile, result, ...)`（`core/src/mindustry/world/blocks/ConstructBlock.java:72-...`，`Call.constructFinish` 同步客户端）→ `Tile.setBlock(result)` → 触发 `TileChangeEvent`、`BlockBuildEndEvent`，`Logic` 订阅者统计/重建计划（`Logic.java:53-61, 187-200`）。
- **敌方波次**：`Logic.runWave()` → `WaveSpawner.spawnEnemies()`（`WaveSpawner.java:62-109`）遍历 `state.rules.spawns`，按 `group.getSpawned(wave-1)`、战役难度乘 `campaignRules.difficulty.enemySpawnMultiplier`，经 `eachGroundSpawn/eachFlyerSpawn` 选出生点 → `spawnUnit` → `group.createUnit(team, x, y, angle, wave-1, this::spawnEffect)`（`111-115`）→ `spawnEffect` 施加 `unmoving 30f/invincible 60f` 并 `Events.fire(UnitSpawnEvent)`（`222-231`）。

### (5) 实体如何存储、索引、查找、销毁？

- **存储**：每个 `@GroupDef` 一个 `EntityGroup<T>`（`Groups` 静态字段，生成于 `EntityProcess.java:663-746`），底层 `Seq<T>` 引用数组；`spatial` 组额外有 `QuadTree`、`mapping` 组额外有 `IntMap<T>`（`EntityGroup.java:46-62`）。
- **索引**：① 主索引 = 数组位置，每个实体有各组的 `index__<group>` 字段，由 `EntityGroup` 的 indexer 回调在 `removeIndex` 交换时维护（`EntityProcess.java:652-658, 674-676`；`EntityGroup.java:308-315`）；② ID 索引 = `IntMap<T> map`（`entity.id()` 为键，`add/remove` 维护，`EntityGroup.java:258-295`）；③ 空间索引 = `QuadTree`（`intersect(...)`，`202-220`）；④ 业务索引 = `TeamData.cores/units/unitsByType`（每帧 `updateTeamStats` 重建，`Teams.java:181-233`）、`BlockIndexer.flagMap[team][BlockFlag]`（`BlockIndexer.java:44-47`）、`ores[itemId][qx][qy]` 象限矿石表、`damagedTiles[team]`。
- **查找**：按 ID → `Groups.xxx.getByID(id)`；按空间矩形 → `Groups.xxx.intersect(x,y,w,h,cons)`；按队伍/类型 → `team.data().unitsByType(type)`；按功能 → `indexer.getFlagged(team, flag)` / `getEnemy(team, flag)`；最近目标 → `Geometry.findClosest(x,y,seq)`。
- **销毁**：单位 `kill()` → 服务端 `Call.unitDestroy(id)`（`UnitComp.java:828, 995`）→ `destroy()` 计算爆炸（物品可燃/爆炸/电量驱动 `Damage.dynamicExplosion`，`UnitComp.java:884-895`）→ `remove()`：`Groups.unit.removeIndex(this, index__unit)`（生成代码）→ 若 `pooled` 再 `Groups.queueFree(this)`（`EntityProcess.java:606-608`）→ 下一帧 `Groups.updatePooling()` → `Pools.free`。客户端 `SyncComp.remove()` 调用 `netClient.addRemovedEntity(id())`（`SyncComp.java:44-49`），保证快照不会让已删实体复活。建筑拆除：`Tile.setBlock(Blocks.air)` → `preChanged()`（`build.onRemoved(); removeFromProximity()`）→ `changeBuild()` 里旧建筑 `remove()` 并让四周邻居 `updateProximity()`（`Tile.java:612-669`）。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

- **AI 流场寻路（`Pathfinder`）**：缓存 `Flowfield[256][maxCosts][maxFields]`（团队×代价类型×目标类型，`Pathfinder.java:98, 217`），典型目标 `fieldCore=0`（敌方核心），`EnemyCoreField.getPositions` 收集敌方核心位置（`Pathfinder.java:550-...`）。每个场在后台线程用类似 Dijkstra 的前沿扩展：`updateFrontier(path, nsToRun)` 从 `path.frontier` 取最小代价格，用 `int cost = path.weights[tile]` + 邻居代价更新 `weights[newPos]` 与搜索代 `searches[newPos]`（`498-548`），主线程 `getNextTile` 在最多 8 个邻居里选 `weights + avoidance` 最小且 passable 的格（`382-437`）。场完成时把 `weights` 拷到 `completeWeights`；每帧每场最多消耗 `maxUpdate = 12ms`（`Pathfinder.java:82`）；`tile` 变更使 `needsRefresh = true`，主线程每 100ms 才标记 `dirty`（`111, 187-213`）；敌人场在 `WorldLoadEvent` 时预计算（`132-143`）。主线程查询是 O(8) 邻居比较，几乎零成本 `[归纳]`。
- **控制寻路（`ControlPathfinder`，HPA*）**：簇 `12×12` 格（`clusterSize = 12`，`88`）；后台线程以 30FPS 循环：先 `updateClustersComplete(cluster)` 全量重算簇内边/簇间连接，`updateClustersInner` 只重算内部，1 秒一次的失效检查（`1558-1627`）。单位请求先做 `raycast` 直线可达性（O(直线格数)，结果按 `lastRaycastTile/world.tileChanges` 缓存，`1170-1192`）；否则用 `FieldIndex.get(destPos, costId, team)` 为键在 `LongMap<FieldCache>` 查/建该目标的局部流场（`1196-1212`），局部流场由 `addFlowCluster` 逐簇展开（`976-1027`）。`PathfindQueue` 是 `int[] queue + float[] weights` 的二叉最小堆（`PathfindQueue.java:14-25`）。
- **空间查询**：`EntityGroup.intersect` 走 `QuadTree`（`EntityGroup.java:202-220`）；`PhysicsWorld` 每轮重建四叉树 `tree.fill(bodies)`（`PhysicsProcess.java:195`）；`BlockRenderer` 用 4 棵专用四叉树（`blockTree/blockCachedTree/blockLightTree/overlayTree/floorTree`，`BlockRenderer.java:55-59`）；`Geometry.findClosest` 对 `flagMap` 列表线性扫描（单队伍某类建筑通常几十到几百个，可接受）。

### (7) 世界如何生成、随机性/种子如何管理？

- **星球扇区**：`Planet` 在 `init()` 中 `grid = PlanetGrid.create(sectorSize)` 并按 `grid.tiles` 建立 `sectors`（`core/src/mindustry/type/Planet.java:228-235`）；扇区大小由生成器 `getSectorSize(sector)` 根据球面半径算（`PlanetGenerator.java:177-180`，`sizeScl=3200`）。
- **扇区生成入口**：`PlanetGenerator.generate(Tiles tiles, Sector sec, WorldParams params)`（`PlanetGenerator.java:182-203`）：`seed = params.seedOffset + baseSeed`；`rand.setSeed(sec.id + params.seedOffset + baseSeed)`；对每个瓦片 `sector.rect.project(x/w, y/h)` 投到球面 3D 坐标 `Vec3 position`，调 `genTile(position, gen)` 由子类根据 `position` 的 3D 噪声决定 floor/overlay/block（`genTile` 在 `SerpuloPlanetGenerator`/`ErekirPlanetGenerator` 实现，Erekir 的噪声阈值见 `ErekirPlanetGenerator.java:131-276`）；随后 2D `generate(tiles, params)` 做细节（洞穴/路径/矿/敌基地）。`baseSeed` 常量：Serpulo 默认 0，Erekir `baseSeed = 2`（`ErekirPlanetGenerator.java:32`）。
- **随机性**：地形噪声全部是 `seed` 决定性的 `Simplex.noise3d/noise2d/Ridged.noise3d`（`core/src/mindustry/maps/planet/SerpuloPlanetGenerator.java:68, 168-205, 434-435`），生成器自己的 `Rand rand` 用 `sec.id + seedOffset + baseSeed` 复位（`PlanetGenerator.java:188`）；波次表 `Waves.generate(difficulty, new Rand(sector.id), ...)` 按扇区 ID 确定性生成（`SerpuloPlanetGenerator.java:741, 751`，`waves/game/Waves.java`）。运行时全局随机是 `GlobalVars.rand`（`Mathf.rand` 背后），服务端每次 `stateSnapshot` 把 `seed0/seed1` 发给客户端（`NetServer.java:1148-1149`，`NetClient.java:632-633`），但注释承认不保证一致。编辑器 `SectorGenerateDialog` 可通过 `params.seedOffset = seed` 指定额外种子（`core/src/mindustry/editor/SectorGenerateDialog.java:99`）。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **覆盖状态**：① 全局 `Rules`（JSON）+ 地图元数据/标签 + 波次/`wavetime`/`tick`（`SaveVersion.writeMeta`，`114-152`；`NetworkIO.writeWorld` 另写 `wave/wavetime/tick/rand seed`，`NetworkIO.java:54-58`）；② 数据补丁与资产（patches 区段）；③ 内容名映射；④ 地图网格（floor/overlay 游程、block+flags、`Tile.data/floorData/overlayData/extraData`、中心格建筑 `build.version()+writeAll`）；⑤ 实体（`EntityMapping` 自定义 ID 映射、`TeamData.plans`、`Groups.all` 中 `serialize()` 为真的实体、全部 `Groups.unit`）；⑥ `MapMarkers`；⑦ Mod 自定义块；⑧ 战役层不在 `.msav` 内：每扇区 `SectorInfo` JSON 存 `Core.settings`（`Sector.java:101-103`）、Universe 的 `seconds/turn` 与 `lastloadout/launch-resources-seq` 等存设置（`Universe.java:108-126`）。
- **一致性手段**：① 区域长度 + `CounterInputStream` 校验（`SaveFileReader.java:83-99`）；② 旧档备份/回退（`SaveIO.java:43-51, 147-160`）；③ 旧版本 `Save1..13` 分派读取（`SaveIO.java:23, 96-102, 168-172`）；④ 内容按名字重映射（`SaveVersion.java:627-644` + `ContentLoader.temporaryMapper`）；⑤ 实体按 revision 读，字段缺失自动跳过、未知 revision 报错（`EntityIO.java:98-123`）；⑥ 读档 `Groups.clear()` 后按 `classId+id` 重建，重复 ID 重分配，`EntityGroup.checkNextId` 防冲突（`SaveVersion.java:495-531`）；⑦ 读档完成触发 `afterReadAll`、`SaveLoadEvent`（`Logic.java:70-88` 中处理战役同步）；⑧ 网络世界流复用同一套 `SaveVersion` 写入/读取代码（`NetworkIO.java:45, 66-71, 80, 105-109`），只是省略 markers 以外的部分定制（迷雾过滤单位）。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

| 瓶颈来源 | 证据化的手段 |
|---|---|
| 工厂方块数量（万级 `Building`） | 空闲 1 秒自动 `sleep()` 移出更新组（`BuildingComp.java:655-672`；`Conveyor.java:258-263`）；`Consume` 两级效率只在需要时扣料（`1950-2011`）；每块 30×30 `SpriteCache` 静态建筑批绘制（`BlockRenderer.java:30, 171-232, 667-706`）；建筑血量改动按位置入队每 0.5s 批量发送（`NetServer.java:1351-1377`） |
| 地块层重绘与液体着色器 | 30×30 `ChunkMesh` 分块缓存，只重缓存脏块（`FloorRenderer.java:35-58, 106-155, 264-330`）；液体/太空层用 `ShaderLayer` 离屏缓冲（`CacheLayer.java:70-112`）；光照 1/4 分辨率 + `Gl.max`（`LightRenderer.java:17, 190-226`） |
| 单位/子弹数量与碰撞 | `EntityGroup` 连续数组 + swap-remove + 延迟池回收（`EntityGroup.java:297-327`；`EntityProcess.java:606-608, 715-718`）；`QuadTree` 空间查询；四层后台物理 + 主线程搬运（`PhysicsProcess.java:19-31, 52-120`）；避让场双缓冲后台计算（`AvoidanceProcess.java:12-36`） |
| 寻路 | 后台线程 + 每场 12ms 预算（`Pathfinder.java:82, 324-355`）；100ms 刷新节流（`111, 187-195`）；HPA* 簇 12×12（`ControlPathfinder.java:88`）；直线 raycast 快速路径（`1174-1192`）；请求结果/局部场缓存（`1196-1212`） |
| 联机带宽 | 快照 ≤800 字节切包（`NetServer.java:40, 1163-1168`）；方块状态 6 秒一次（`41-44, 1347-1349`）；血量 0.5 秒（`1351-1377`）；计划预览 0.5 秒（`1379-1419`）；客户端上报 66ms 一次（`NetClient.java:42`）；LZ4 仅压 ≥36 字节（`ArcNetProvider.java:570-580`）；上传计划数/长度上限（`TypeIO.java:69, 588-611`） |
| 存档/读档 | 游程压缩（`SaveVersion.java:219-237, 272-288`）；只写多方块中心（`261-271`）；实体 revision 直读（`EntityIO.java:83-124`）；`Groups.all` 排除 Unit/Bullet 等（`GroupDefs.java:7`），单位单独写 |
| 已知未解决瓶颈（作者自述） | 计划预览整批重发（`NetServer.java:1379`）；tile 变更触发全流场刷新（`Pathfinder.java:201`）；`ControlPathfinder.fields` 跨线程竞争（`ControlPathfinder.java:126-130, 1205-1210`） |

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

1. **零侵入（Mod 层）**：用 `patches/*.json|hjson` 改现有方块/规则参数（`Mods.loadModPatches`，`Mods.java:940-956`），`content/` 里加 JSON 定义的新方块（必填 `type` 等字段由 `ContentParser` 解析，`ContentParser.java:1023-1051`）；用 `Scripts`（Rhino JS）注册自定义指令/事件监听；用 `SaveVersion.addCustomChunk` 加持久化字段（`SaveVersion.java:41-48`）；用 `NetServer.addPacketHandler/addBinaryPacketHandler` 加自定义消息（`NetServer.java:589-607`）。
2. **核心内最小新增（推荐给“上帝权力”）**：新建一个类（如 `GodPowers`）写**静态 `@Remote(called = Loc.server)` 方法**，例如 `@Remote(called = Loc.server) public static void smite(Team team, float x, float y, float radius, float damage){ Damage.damage(team, x, y, radius, damage, true); Call.effect(Fx.explosion, x, y, 0, Color.white); }`——`@Remote` 自动生成 `Call.smite(...)`、包与两端执行（`Annotations.java:229-253`、`RemoteProcess.java`）；`Damage.damage(team, x,y,radius,damage,complete)` 的现成签名见 `WaveSpawner.doShockwave`（`WaveSpawner.java:117-120`）、`Call.effect` 见 `NetClient.java:288-299`。服务端权威、客户端仅播特效，天然兼容多人。
3. **规则开关与新玩法模式**：在 `Rules` 加布尔/浮点字段并像现有字段一样随存档/世界流 JSON 下发（`Rules.java:25-165`、`SaveVersion.java:114-152`）；在 `Logic.checkGameState/update` 的对应 `state.rules.xxx` 处条件分支，或订阅 `Events.on(Trigger.afterGameUpdate)` 做独立系统，无需改主循环（`Logic.java:610`）。
4. **事件与 UI 钩子**：`EventType` 加新事件 + `Events.fire`；客户端用 `ui.hudfrag`/`ui` 对话框调用 `Call.xxx` 触发服务端逻辑；若需要对某类实体做周期性规则，可复用“一个带 `@SyncField` 的 `@Component` + 在 `GroupDefs` 新组或在现有 `updateTile/updateUnit` 钩子”的模式（`GroupDefs.java:7-16`、`BuildingComp.update()` 的虚调用点 `2270-2282`）。
5. **把“上帝权力”做成方块或逻辑块**：若希望它可被地图作者放置、逻辑控制或被 AI 使用，做成 `Block`（如 `CoreBlock`/`PowerGenerator` 的写法）并暴露 `sense/control`（`BuildingComp.java:2099-2171`），立刻获得存档、网络同步、逻辑块互联、蓝图携带等全部能力；进阶用法可用 `LogicBlock` + 自定义 `LStatement` 让玩家用代码编排神力。
