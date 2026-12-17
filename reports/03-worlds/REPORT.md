# 03-worlds 深度调研报告：Worlds / World History Simulator

> 说明：本文所有源码锚点均相对于源码根目录 `repos/03-worlds/`（例如 `Assets/Scripts/WorldEngine/World.cs:1498`）。凡属推断的结论标注 `[推断]`，由多处源码归纳的结论标注 `[归纳]`，来自项目自述文档的标注 `[自述]`。未标注的均为源码直接可见事实。

## 0. 元信息与仓库速览

- **项目 / 仓库 URL / 本地路径**：Worlds / World History Simulator，来源 https://github.com/Zematus/Worlds ，本地 `repos/03-worlds/`。
- **commit**：`ef2bba6880ba6319d38755150062fbfc2589ffa4`，提交时间 `2025-10-13T16:02:49-07:00`，提交说明 `Stop tracking Builds folder and ignore it`（`git log -1` 实测）。
- **规模**：非 `.git` 文件 1326 个，其中 `.cs` 448 个、`.meta` 632 个、`.json` 54 个、`.prefab` 34 个；C# 代码合计 71,461 行（`find . -name '*.cs' -exec cat {} + | wc -l`）；仓库体积约 32MB。按目录看，核心模拟逻辑全部集中在 `Assets/Scripts/WorldEngine/`（约 180 个 `.cs`），UI 在 `Assets/Scripts/2D/`（29 个文件）与 `Assets/Scripts/3D/`（3 个文件），数据驱动内容在 `Mods/Base/`（JSON），文档在 `Modding Guide/`（26 个 md）。
- **引擎与依赖**：Unity `6000.2.7f2`（`ProjectSettings/ProjectVersion.txt:1`）；`Packages/manifest.json` 仅声明 Unity 官方模块与 `com.unity.ugui: 2.0.0`、`com.unity.test-framework: 1.6.0`、`com.unity.2d.sprite` 等，无第三方 ORM/DI/ECS/JSON 库——序列化用 `System.Xml.Serialization.XmlSerializer`，Mod 解析用 `UnityEngine.JsonUtility`。
- **许可证**：MIT（`LICENSE:1-3`，Copyright (c) 2018 Juan B. Tamez Pena）。
- **维护状态与版本**：`readme.md:1` 自述 “Worlds 0.3.2.2 - by Juan Bernardo Tamez Pena (DrTardigrade)”，但 `changelog.md` 已写到 `Version 0.3.4 alpha 2`（`changelog.md:5`），`Mods/Base/version.json` 也写 `"loader_version": "0.3.4"`。说明 README 的版本号落后于代码；项目处于 0.3.4 alpha 2 阶段、有 2025-10 的提交，属于“活跃/半完成 alpha”，同时仓库里残留 `mono_crash.115869eaf6.0.json`、`Logs/`、`random worlds notes`、`Mods/backup_events.json` 等开发杂物。
- **一句话定位**：一个用 Unity + C# 写的“地球生成 + 人类史前/部落史模拟器”：先在 400×200 的球面经纬网格上生成海拔/温度/降雨/流域/生物群系，再以“单元格人口群（CellGroup）”为最小文明代理，用事件驱动调度模拟人类群体的繁衍、迁徙、文化（偏好/活动/技能/知识/发现）融合与演化、部落（Polity）与氏族（Faction）的分裂合并、程序化语言命名与按格影响力（prominence）推导的领土；0.3.4 起几乎全部“决策/事件”内容都改写成 JSON + 表达式 Mod 脚本。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

从代码可反推的设计目标有三条，均有实现证据：

1. **“世界史”粒度的大时间尺度模拟**。时间轴直接以“天”为单位、以 `long` 存日期，`World.YearLength = 365`（`Assets/Scripts/WorldEngine/World.cs:29`），支持日期上限 `MaxSupportedDate = long.MaxValue`（`World.cs:27`），事件按“世界日期”排程而非帧排程。玩家可把速度切到 1000 年/秒乃至 Unlimited（`Assets/Scripts/2D/Speed.cs:58-70`）。这决定了模拟必须是“事件驱动 + 可跳跃的离散时间”而不是逐帧 agent 更新。
2. **可配置的类地星球生成**。`World.cs:33-70` 用一组大地测量常量定义世界：周长 40075km（地球周长量级）、大陆数 15、海拔范围 −15000～+15000m、降雨与温度范围等；`readme.md:5-17` 说明也支持从高度图图片导入。
3. **内容与引擎分离的可 Mod 历史**。`changelog.md:11` 明言 “Completely converted all hard coded decisions into mod scripts”；`Mods/Base/Decisions/*.json`、`Mods/Base/Events/*.json` 承载了氏族分裂、迁徙、扩张、通婚、关系改善等全部历史决策，引擎侧只留下通用事件/决策/表达式执行器（`ModDecision.cs`、`EventGenerator.cs`、`Context.cs`）。

### 1.2 顶层模块图与目录职责

```
repos/03-worlds/
├─ Assets/Scripts/
│  ├─ 2D/                    表现与交互：GuiManagerScript(主帧循环/决策对话框)、MapScript(平面贴图)、InfoPanelScript(逐格检查器)、
│  │  ├─ MapEditor/          地图编辑器画笔/海平面/温度/雨量工具与撤销重做
│  │  ├─ ModalPanels/        存读档/设置/进度/Mod 决策对话框
│  │  └─ ActionToolbar/      玩家行动工具栏
│  ├─ 3D/                    PlanetScript(球体投影相机)、OctahedronSphereCreator(八面体球网格)
│  ├─ WorldEngine/           ★ 全部分模拟逻辑（不继承 MonoBehaviour）
│  │  ├─ World.cs / Manager.cs    世界状态容器、生成管线、事件循环、全局静态门面
│  │  ├─ Groups/             CellGroup(格级人口群)、Migrating*(迁徙流量)、BufferCulture 的宿主对象
│  │  ├─ Cultures/           Culture 基类、CellCulture / PolityCulture / FactionCulture、偏好/活动/技能/知识/发现
│  │  ├─ Polities/           Polity(抽象) / Tribe、PolityProminence(格-政体影响力)、PolityProminenceCluster
│  │  ├─ Factions/           Faction(抽象) / Clan、FactionRelationship、FactionInfo
│  │  ├─ Regions/            Region / CellRegion / SuperRegion、RegionInfo、BiomeCellRegionBuilder、RegionConstraint
│  │  ├─ Terrain/            TerrainCell、Layer、Biome、Border、CellSet、CellArea、LayerSettings
│  │  ├─ Events/             WorldEvent / CellGroupEvent / FactionEvent / 具体事件(更新、迁徙、部落形成)
│  │  │  └─ Event Generation/ EventGenerator + CellGroupEventGenerator + FactionEventGenerator
│  │  ├─ Decisions/          ModDecision、DecisionLoader、DecisionOption、ModDecisionData
│  │  ├─ Modding/            Context/Entity 体系、表达式树(ExpressionBuilder)、Requests、Text(ModText)
│  │  ├─ Modding033/         0.3.3 旧版条件/效果/因子体系(兼容遗留 Mod)
│  │  ├─ Languages/          Language(程序化音系/语法/翻译)、Morpheme、SyllableSet、Adjective
│  │  ├─ Actions/            玩家/模拟可执行 Action(ModAction/加载器)
│  │  ├─ Messages/           WorldEventMessage 子类(形成国家/部落分裂/发现/…)用于 UI 提示
│  │  ├─ Elements/           地名命名用的“要素”定义(stone/tree/wood…)
│  │  └─ Agent.cs / Name.cs / Route.cs / Territory.cs / RngOffsets.cs / Identifier.cs…
│  ├─ Tools/Scripts/         PerlinNoise、OpenSimplexNoise(未启用)、BinaryTree、BinaryHeap、MathUtility、XmlSerializable* 集合
│  ├─ Tests/                 SaveLoadTest(确定性回归)、LanguageGenerationTest
│  └─ Editor/                ModTest033 / ModTest
├─ Mods/Base/                ★ 0.3.4 官方数据 Mod：Decisions、Events、Discoveries、Actions、Biomes、Elements、Preferences、RegionAttributes、Localization
├─ Mods/Base_033/            0.3.3 旧 Mod 与 txt 版 Mod 指南
├─ Modding Guide/            md 版 Mod/表达式/实体/区域约束文档
└─ ProjectSettings / Packages
```

### 1.3 入口、分层边界与依赖方向

- **唯一真正的每帧入口在表现层**：`GuiManagerScript.Update()`（`Assets/Scripts/2D/GuiManagerScript.cs:555`）。它读取键盘、推动 `Manager.ExecuteTasks(100)`（`:610`）、处理玩家决策/行动队列，然后在 `simulationRunning` 分支里循环调用 `world.EvaluateEventsToHappen()` 与 `world.Update()`（`:717-744`）。
- **`Manager` 是静态门面 + 单例容器**：`Manager` 不继承 `MonoBehaviour`，用 `private static Manager _manager = new Manager();`（`Assets/Scripts/WorldEngine/Manager.cs:312`）持有 `_currentWorld`、贴图、任务队列等；对上暴露 `public static` 方法（生成/存读档/贴图/选择/画笔/速度限制等），`World`/`CellGroup` 等通过 `Manager.AddUpdatedCell`、`Manager.EnqueueTask`、`Manager.CurrentWorld` 反向访问它。
- **模拟层与渲染层的边界是“像素/单元脏集合”**：WorldEngine 不直接画图，只调用 `Manager.AddUpdatedCell(cell, updateType, updateSubType)`（`Manager.cs:1175`）把变化的格记入 `UpdatedCells`/`TerrainUpdatedCells`；`GuiManagerScript` 再按需调用 `Manager.GenerateTextures` 或 `Manager.UpdateTextures`（`Manager.cs:2624`）刷新 `Texture2D` 颜色数组，最后由 `MapScript.RefreshTexture()` 绑定到 UGUI `RawImage`（`Assets/Scripts/2D/MapScript.cs:107-112`）。
- **反向依赖（模拟层对 Unity 的依赖）**：WorldEngine 仍然 `using UnityEngine` 并用 `Mathf`、`Random`、`Color`、`Texture2D`、`Profiler`（鼎鼎），所以它不是纯 .NET 可移植层；但除 `Manager` 中需要主线程的 `Texture2D`/`Random` 操作外，绝大多数类不依赖场景对象。这也解释了其线程模型：模拟全部在 Unity 主线程执行，仅生成/存读档/导出用 `ThreadPool` 并在需要 Unity 对象时通过 `ManagerTask` 回主线程（见第 8 章）。

### 1.4 一次典型运行的数据/控制流（概览）

```
[启动] GuiManagerScript.Start → Manager.GenerateNewWorldAsync(seed)
   → ThreadPool 线程: Manager.GenerateNewWorld (Manager.cs:1366)
       → new World(400,200,seed); world.StartInitialization; world.Generate(heightmap); world.FinishInitialization
           → World.GenerateTerrain 9 步管线 (World.cs:2551)
       → 回主线程: WorldIsReady = true
[开始模拟] 玩家 AddPopulation → World.GenerateRandomHumanGroups (World.cs:2673) → new CellGroup → AddGroup
[每帧] GuiManagerScript.Update
   → Manager.ExecuteTasks(100)                       // 执行线程回投任务
   → while (世界日期 < 本帧配额)                        // 受 0.02s 实时预算约束
       → world.EvaluateEventsToHappen()              // 取出到期事件 BinaryTree 左端 → CanTrigger → Trigger
       → TryResolvePendingDecisions()                // 玩家决策对话框 / AI AutoEvaluate
       → world.Update()                              // 更新 CellGroup/迁徙/Polity/Faction → 推进 CurrentDate
   → Manager.UpdateTextures() → MapScript.RefreshTexture / PlanetScript.RefreshTexture
[存档] World.Synchronize() (World.cs:618) → XmlSerializer.Save → .xml
```

### 1.5 全模块覆盖表（每个顶层/主要模块一行）

| 模块/目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `Assets/Scripts/WorldEngine/World.cs` | 世界状态容器 + 地形生成管线 + 事件主循环 | `World.cs`(5002 行) | 是（分段读约 80%，方法表全量） | `GenerateTerrain` 9 步、`EvaluateEventsToHappen`+`Update` 阶段管线、`Synchronize` | 事件驱动的日期跳跃、9 步生成管线、XML 同步策略 |
| `Assets/Scripts/WorldEngine/Manager.cs` | 静态门面：世界生命周期、贴图、任务队列、编辑器栈、保存 | `Manager.cs`(5317 行) | 是（分段+检索，约 50%） | `ThreadPool` 异步生成/存读档、`ManagerTask` 回主线程、`AddUpdatedCell` 脏集合、`UpdateTextures` 增量像素 | 主线程任务桥、脏格过滤的增量渲染、异步 IO |
| WorldEngine 顶层杂项 | `Agent`、`Name`、`Identifier/Identifiable`、`RngOffsets`、`DatedValue`、`Route`、`Territory`、`AppSettings`、`Association` | 约 15 个文件 | 是（Agent/Identifier/DatedValue/RngOffsets 全文；Route/Territory 关键段） | ID=日期:后缀；`Agent` 领袖；`Route` 沿海路径；`Territory` 增删边界 | 可重放 ID、日期懒计算 `DatedValue`、路线规划 |
| `WorldEngine/Groups/` | 格级人口代理、迁徙流量、快照 | `CellGroup.cs`(3701 行)、`MigratingPopulation*.cs`、`CellGroupSnapshot.cs` | 是（CellGroup 分段约 75%+迁移类全文） | 最优人口解析增长、prominence 状态机、迁移拆分/合并、文化 Merge/Unmerge | 聚合代理、分阶段更新、迁移携带文化 |
| `WorldEngine/Cultures/` | 四层文化 + 偏好/活动/技能/知识/发现 | `Culture.cs`、`CellCulture.cs`(918 行)、`PolityCulture.cs`、`FactionCulture.cs`、`BufferCulture.cs`、`Preferences/`、`Activities/`、`Skills/`、`Knowledges/`、`Discoveries/` | 是（Polity/Faction/Buffer/CellCulture 全文；其余关键类全文） | 双缓冲 `_newValue→Value`、时间效应 `t/(t+C)`、政体影响 Lerp、知识整数上限 | 文化双缓冲提交、时间常数分级、知识=整数进度/上限 |
| `WorldEngine/Polities/` | 部落、影响力簇、普查 | `Polity.cs`(1779 行)、`Tribe.cs`、`PolityProminence.cs`、`PolityProminenceCluster.cs`、`PolityContact.cs`、`PolityInfo.cs` | 是（Tribe 全文；Polity 关键段；Prominence/Cluster 前 200 行） | `CoreRegions`、`Groups`、`RunCensus`、`GroupUpdateEffects`、`Split`、`TransferGroups` | 政体=影响力簇聚合、普查懒重算、核心区约束 |
| `WorldEngine/Factions/` | 氏族、关系、领袖、行政负载 | `Faction.cs`(1176 行)、`Clan.cs`、`FactionRelationship.cs`、`FactionInfo.cs` | 是（Faction 关键段约 50%；Clan 前 200 行） | `Influence` 归一化、`Split`、`RequestCurrentLeader`（`DatedValue`）、关系图 | 影响力软分割、领袖个体只存少量属性 |
| `WorldEngine/Regions/` | 区域生成、区域属性/命名、超区域 | `BiomeCellRegionBuilder.cs`、`CellRegion.cs`、`SuperRegion.cs`、`RegionConstraint.cs`、`RegionAttribute.cs`、`RegionInfo.cs` | 是（Builder 全文；其余关键段） | biome 连通 BFS + Border 封闭区 + SuperRegion；约束匹配属性/要素 | 从地形自动切区域并命名，供外交/扩张/名字使用 |
| `WorldEngine/Terrain/` | 格、图层、生物群系、边界、集合 | `TerrainCell.cs`(1381 行)、`Layer.cs`、`Biome.cs`、`Border.cs`、`CellSet.cs`、`LayerSettings.cs` | 是（TerrainCell 约 70%；Layer/Biome/LayerSettings 全文） | 多重 biome 占比、图层的三角峰因子、`FeedingCells` 河网、邻居缓存 | 软 biome 混合、图层可 Mod 化、双份海拔/温度 |
| `WorldEngine/Events/` | 事件基类与具体事件 + 事件生成器 | `WorldEvent.cs`、`CellGroupEvent.cs`、`UpdateCellGroupEvent.cs`、`MigratePopulationEvent.cs`、`TribeFormationEvent.cs`、`Event Generation/*` | 是（基类与具体事件全文；Generator 全文/关键段） | 排程/触发/清理；`assignOn` 钩子+条件+延迟+效果 | 事件即“未来工作项”，天然支持读档/回放/回溯排程 |
| `WorldEngine/Decisions/` | Mod 决策加载、求值、加权选择 | `ModDecision.cs`、`DecisionLoader.cs`、`DecisionOption*.cs`、`ModDecisionData` | 是（ModDecision 全文；Loader 前 260 行） | `AutoEvaluate` 加权随机；玩家引导走对话框；效果表达式 | JSON 决策与 AI/玩家共用一套数据 |
| `WorldEngine/Modding/` & `Modding033/` | 表达式/实体/上下文/请求/文本 | `Context.cs`、`ExpressionBuilder.cs`、`Entities/*`、`Expressions/*`、`Requests/*`、`ModParseUtility.cs` | 关键段+目录枚举 | 递归下降/正则解析表达式→表达式树→求值；实体属性映射到 C# 对象 | 一套 DSL 覆盖条件/权重/效果/选目标/文本插值 |
| `WorldEngine/Languages/` | 程序化语言、词素、翻译、地名/人名 | `Language.cs`(2914 行)、`Morpheme.cs`、`SyllableSet.cs`、`Adjective.cs` | 关键段+方法表 | 音系音节集+概率附加；语法属性位标志；`TranslatePhrase` 解析标记短语 | 程序化语言让名字/历史文本有“异域感”，零资源成本 |
| `WorldEngine/Messages/` | 历史提示消息 | `WorldEventMessage.cs` 及 6 个子类 | 是（全文） | `GenerateMessage()` 按 World 查名称 | 可扩展为持久编年史 |
| `WorldEngine/Elements/`、`Actions/` | 地名要素、玩家行动 | `Element.cs`、`ModAction.cs`、`ActionLoader.cs` | 关键段+JSON 实例 | Element 约束+短语关联；Action 表达式 | 行动与事件同构 |
| `Assets/Scripts/2D/` | UGUI 主界面、地图、检查器、编辑器、对话框 | `GuiManagerScript.cs`(4210 行)、`MapScript.cs`、`InfoPanelScript.cs`(1422 行)、`MapEditor/*`、`ModalPanels/*`、`ActionToolbar/*` | 是（GuiManager 关键段约 35%；MapScript/事件面板全文） | 每帧模拟预算、贴图刷新、决策/效果输入请求、撤销重做、速度面板 | 表现层只读 `Manager` 接口；UI 与模拟解耦 |
| `Assets/Scripts/3D/` | 球体投影与相机 | `PlanetScript.cs`、`OctahedronSphereCreator.cs` | 检索（未通读） | 八面体细分球 + 纹理映射 + 相机跟随 | 平面/球面双视图 |
| `Assets/Tools/Scripts/` | 基础容器/噪声/数学/序列化 | `BinaryTree.cs`、`BinaryHeap.cs`、`PerlinNoise.cs`、`OpenSimplexNoise.cs`、`MathUtility.cs`、`XmlSerializable*.cs` | 部分（BinaryTree 前 160 行；其余检索） | 二叉树事件队列、二叉堆、Perlin 排列表 RNG | 轻量自研容器 |
| `Assets/Scripts/Tests/`、`Editor/` | 自动化回归与 Mod 测试 | `SaveLoadTest.cs`、`LanguageGenerationTest.cs`、`Editor/ModTest*.cs` | 关键段 | 生成→模拟→存→读→继续模拟，比较截断点后结果一致 | 确定性回归测试范式 |
| `Mods/Base/`、`Mods/Base_033/`、`Modding Guide/` | 数据驱动内容与文档 | JSON（decisions/events/discoveries/actions/biomes/elements/preferences/regionattributes）与 26 篇 md | 是（主要 JSON 与三篇指南） | 决策/事件/发现/行动全部脚本化；0.3.3 旧格式兼容 | 内容与引擎分离；版本化 Mod |
| `ProjectSettings/`、`Packages/`、`readme.md`、`changelog.md`、`LICENSE` | 工程配置、说明、变更日志、许可证 | 文本 | 是 | Unity 6000.2.7f2；MIT；changelog 0.3.4 alpha 2 | 版本与状态判断依据 |

## 2. 核心模拟循环与时间调度

### 2.1 没有固定 tick，核心是“事件驱动离散时间推进”

- `World.Iterate()` 只有两步：`EvaluateEventsToHappen(); return Update();`（`Assets/Scripts/WorldEngine/World.cs:1271-1276`）。但表现层实际逐段调用二者（`GuiManagerScript.cs:719-730`），以便在事件触发与决策之间插入玩家输入。
- 世界状态只存一个 `CurrentDate`（天数，`World.cs:93`）；真正排程的是“未来事件”的有序集合 `BinaryTree<long, WorldEvent> _eventsToHappen`（`World.cs:290`），键为 `TriggerDate`。自定义 `BinaryTree<TKey,TValue>` 维护 `_leftmostItem/_rightmostItem` 并支持带过滤器的 `FindLeftmost/RemoveLeftmost`（`Assets/Tools/Scripts/BinaryTree.cs:46-165`、`:228-261`）。
- `EvaluateEventsToHappen()`（`World.cs:1347-1496`）：
  1. 若 `CellGroupCount <= 0` 直接返回（`:1349-1350`）——没有人口就没有历史。
  2. 计算 `_dateToSkipTo = CurrentDate + (SimulationPerformingStep ? 1 : MaxTimeToSkip)`（`:1356`）。
  3. `_eventsToHappen.FindLeftmost(ValidateEventsToHappenNode, InvalidEventsToHappenNodeEffect)`（`:1363`）清理失效事件：节点无效、`IsStillValid()` 为假或 `Key != TriggerDate` 就被标 `MarkedForRemoval` 并减计数（`World.cs:915-966`、`:968-987`）。
  4. 若最早事件日期 > 当前日期，则把 `_dateToSkipTo` 收缩到 `min(TriggerDate, CurrentDate + MaxTimeToSkip)` 然后返回（`:1391-1436`）——即“无事可做就直接跳日期”。
  5. 否则 `RemoveLeftmost()`、`CanTrigger()`、`Trigger()`、`Destroy()`（`:1440-1493`），并统计 `EventsEvaluated/EventsTriggered`。

### 2.2 `World.Update()` 的阶段顺序与“为什么是这个顺序”

`World.Update()`（`World.cs:1498-1694`）先做“同日期还有未处理事件就返回 0”的保护（`:1510-1516`），随后固定顺序执行：

| 序 | 调用 | 作用 | 源码锚点 |
|---|---|---|---|
| 1 | `UpdateGroups()` | 对所有排入 `_groupsToUpdate` 的 CellGroup 调 `group.Update()` | `World.cs:989-999` |
| 2 | `MigratePopulations()` | 本轮所有迁徙流先 `SplitFromSourceGroup()` 再 `MoveToCell()` | `World.cs:1059-1072` |
| 3 | `PostUpdateGroups_BeforePolityUpdates()` | 所有组的 Step1 先做完，再做 Step2（避免先更新的组影响后更新的组的 Step2） | `World.cs:1074-1089` |
| 4 | `ExecuteDeferredEffectsOnGroups()` | 执行 Finder 阶段挂起的延迟效果 | `World.cs:1091-1097` |
| 5 | `RemoveGroups()` | 销毁人口<2 的组 | `World.cs:1099-1107` |
| 6 | `UpdateTerritories()` | 领土先 remove 再 add 再调整 | `World.cs:1235-1259` |
| 7 | `SetNextGroupUpdates()` | 计算 OptimalPopulation、考虑迁徙、算下一次更新日期并插 `UpdateCellGroupEvent` | `World.cs:1109-1117` |
| 8 | `RemoveFactions()` / `UpdateFactions()` / `UpdatePolities()` / `RemovePolities()` | 派系与政体更新，影响力归一化、文化聚合、普查 | `World.cs:1213-1233` |
| 9 | `PostUpdateGroups_AfterPolityUpdates()` | 受政体更新影响的组再回算 prominence 与文化 | `World.cs:1119-1141` |
| 10 | `UpdateTerritories()`（再次） | 政体更新可能再次改变领土 | `World.cs:1594` |
| 11 | `CalculateProminenceDistancesToCores()` | 用 BFS 队列把“到核心距离”增量重算传播给相邻 prominence | `World.cs:1001-1054` |
| 12 | `AfterUpdateGroupCleanup()` / `ApplyFactionStatusChanges()` / `TryAssignGroupEvents()` / `TryAssignFactionEvents()` | 清理、状态生效、尝试给组/派系挂新事件 | `World.cs:1606-1624` |
| 13 | 日期跳跃 | 取下一个最早事件的 `TriggerDate` 与 `_dateToSkipTo` 的较小者，记 `dateSpan`，`CurrentDate = _dateToSkipTo`，`return dateSpan` | `World.cs:1639-1693` |

关键设计点：**Step1/Step2 分两遍**（`CellGroup.cs:1030-1073`）。`PostUpdate_BeforePolityUpdates_Step1` 对每个已更新组执行：人口<2 标记移除、`UpdateTerrainAttributes`、`UpdateTerrainFarmlandPercentage`、`Culture.PostUpdate`、`UpdateProperties`、`SetFactionUpdates`、`SetPolityUpdates`、`PostUpdatePolityProminences`、`PostUpdateProminenceCulturalProperties`；Step2 只做 `PostUpdateProminences`（把 `_newValue` 落为 `Value`，即“双缓冲提交”）。注释表明两遍是为了让所有组先完成 Step1 的“读”，再做 Step2 的“写”，避免遍历顺序造成结果差异，也利于确定性。`PostUpdate_AfterPolityUpdates` 再做一次 prominence 与文化传播（`:1075-1085`），因为政体更新可能把改动带回到组上。

### 2.3 倍速实现：`Speed.Levels` + 每帧实时预算 + 日期上限

- 速度档位是“每天数/每秒”：`Speed.One = 1`（1 天/秒）、`Speed.Two = 7`、`Speed.Three = 30`、`Speed.Four = 365`（1 年/秒）、`Speed.Five = 3650`、`Speed.Six = 36500`、`Speed.Seven = 365000`（1000 年/秒）、`Speed.Max = World.MaxPossibleTimeToSkip`（Unlimited）（`Assets/Scripts/2D/Speed.cs:58-70`）。
- 每帧迭代（`GuiManagerScript.cs:685-747`）：
  - `_accDeltaTime += Time.deltaTime`；`_maxAccTime = 1.0f` 是模拟周期长度（`:313`）；`_accDeltaTime` 超过 1 秒就把 `_simulationDateSpan` 清零（`:695-701`）——避免卡顿后补偿出巨额日期。
  - 本帧目标日期跨度 `maxSimulationDateSpan = ceil(selectedSpeed * _accDeltaTime)`（`:703`）；单次 update 步长上限 `maxDateSpanBetweenUpdates = ceil(selectedSpeed * MaxDeltaTimeIterations)`，其中 `MaxDeltaTimeIterations = 0.02f` 明确注释为“性能上最要紧的值”（`:24`、`:709`）。
  - `while ((lastUpdateDate + maxDateSpanBetweenUpdates) > world.CurrentDate)` 循环推进；每轮后若本帧已耗 `Time.realtimeSinceStartup - startTimeIterations > MaxDeltaTimeIterations` 就 `break`（`:739-743`），把剩余模拟推迟到后续帧。
  - 速度换算到 `World.MaxTimeToSkip`：`SetMaxSpeedToSelected()` 里 `maxSpeed = ceil(selectedSpeed * MaxDeltaTimeIterations)` 后调 `CurrentWorld.SetMaxTimeToSkip(maxSpeed)`（`GuiManagerScript.cs:2426-2432`、`World.cs:894-913`）。`World.Update` 末尾把 `_dateToSkipTo` 夹在 `TriggerDate` 与 `CurrentDate + MaxTimeToSkip` 之间，所以“无事件时按速度上限跳日期”。
- 暂停/单步：`Manager.SimulationRunning` 与 `_simulationStep` 分离；`PlayerPauseSimulation`、`SimulationPerformingStep` 用于单步调试（`Manager.cs:405`、`GuiManagerScript.cs:3126`）。当 `SimulationPerformingStep` 为真时，`EvaluateEventsToHappen` 把最大跨度改为 1 天并清标记（`World.cs:1412-1417`）。

### 2.4 自适应更新周期：事件比“每帧 tick”更省

每个 `CellGroup` 不是每 tick 更新，而是给自己排一个 `UpdateCellGroupEvent`，下一次更新日期由 `CellGroup.CalculateNextUpdateDate()`（`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2391`）计算：

```csharp
float randomFactor = Cell.GetNextLocalRandomFloat(RngOffsets.CELL_GROUP_CALCULATE_NEXT_UPDATE);
randomFactor = 1f - Mathf.Pow(randomFactor, 4);                 // 偏向 1
float migrationFactor = Mathf.Pow(1 - CalculateOverallMigrationPressure(), 4f);
float circumstancesFactor = Mathf.Min(migrationFactor, Culture.MinimumSkillAdaptationLevel(), Culture.MinimumKnowledgeProgressLevel());
float populationFactor = OptimalPopulation / (0.0001f + Mathf.Abs(OptimalPopulation - Population));
populationFactor = Mathf.Min(populationFactor, MaxUpdateSpanFactor);
// prominenceFactor = min(1-TotalPolityProminenceValue(若有未组织人群), 各 prominence.Value 的最小值)，下限 1e-5
float SlownessConstant = 100 * GenerationSpan;
float mixFactor = SlownessConstant * randomFactor * circumstancesFactor * populationFactor * prominenceFactor;
long updateSpan = QuarterGenSpan + (long)Mathf.Ceil(mixFactor);
updateSpan = Clamp(updateSpan, QuarterGenSpan, MaxUpdateSpan);
```

其中 `QuarterGenSpan = 5 * 365 = 1825` 天、`GenerationSpan = 7300` 天（20 年）、`MaxUpdateSpan = GenerationSpan * 8000 ≈ 58.4M 天`（`CellGroup.cs:13-18`）。解读：人口接近承载量、迁徙压力小、技能/知识适应良好、prominence 低（边缘格）时，更新跨度呈 4 次方放大到数千年；反之（人口剧变/压力大/适应差/是核心格）则以 5 年为下限高频更新。这使模拟可以在“每格每 5 年～每格每 16 万年”之间自适应，配合 0.02s/帧预算支撑 1000 年/秒的倍速 `[归纳]`。

### 2.5 决策/效果队列与玩家交互的暂停

World 维护两条决策队列：`_highPrioDecisionsToResolve` 与 `_lowPrioDecisionsToResolve`（`World.cs:338-342`），另有 `_effectsToResolve` 队列（`:346-347`）与 `_actionToExecute`（`:344`）。`ModDecision.Set()` 会把 `ModDecisionData` 推入 `World.AddDecisionToResolve(initializer, triggerPrio)`（`ModDecision.cs:98-110`、`World.cs:2208`）。每帧在推进 `world.Update()` 前，`GuiManagerScript.TryResolvePendingDecisions()`（`GuiManagerScript.cs:2654-2688`）循环弹出决策：若目标 faction 由玩家引导（`IsUnderPlayerGuidance`）则 `RequestModDecisionResolution` 弹对话框并 `EventStopSimulation`（暂停模拟），返回 false 中断本帧模拟；否则调用 `decisionToResolve.AutoEvaluate()` 由加权随机选选项并应用效果（`ModDecision.cs:191-294`）。

### 2.6 终端事件销毁与延迟效果

- 每个事件触发后无论成败都会被 `eventToHappen.Destroy()`，随后 `Cleanup()` 清状态（`World.cs:1489-1495`、`WorldEvent.cs:176-195`）。`FailedToTrigger` 标志保留供调试。
- 一些效果为了避免“边遍历边改集合”，通过 `CellGroup.AddDeferredEffect(Effect)` 挂起，在 `World.ExecuteDeferredEffectsOnGroups()` 阶段统一执行（`CellGroup.cs:666-669`、`:1001-1009`、`World.cs:1091-1097`）。

## 3. 世界生成与环境模拟

### 3.1 网格表示：球面经纬度 400×200，每格面积随纬度收缩

- 网格尺寸是编译期常量：`Manager.WorldWidth = 400`、`Manager.WorldHeight = 200`（`Manager.cs:160-161`），二维数组 `TerrainCell[][] TerrainCells`（`World.cs:238`）。
- 单元格几何按球面处理：`_cellMaxSideLength = Circumference / Width = 40075/400 ≈ 100.19 km`（`World.cs:494`）；经度方向宽度 `cellWidth = Sin(alpha) * _cellMaxSideLength`，纬度角 `alpha = (j / Height) * π`（`World.cs:507-511`）。`TerrainCell` 构造时记 `Alpha = latitude/Height*π`、`Beta = longitude/Width*2π`（`TerrainCell.cs:252-253`），噪声采样用 `MathUtility.GetCartesianCoordinates(alpha, beta, radius)` 映射到球面（`World.cs:3438-3443`）。
- 邻接 8 方向（`Direction` 枚举 `TerrainCell.cs:6-17`），`Neighbors` 用 `Dictionary<Direction, TerrainCell>`，`NeighborList`/`DirectionList` 用于遍历（`TerrainCell.cs:224-228`）；`GetCellWithSphericalWrap` 在超出南北极时翻转纬度并平移半个周长，保证球面连续（`World.cs:876-892`）。
- ID 定位：`TerrainCell.GenerateInitId(idOffset)` 把格线性编号映射到 `long`：`(((Longitude * WorldHeight) + Latitude) * Manager.PosIdOffset) + (idOffset % PosIdOffset)`（`TerrainCell.cs:785-792`），其中 `PosIdOffset = long.MaxValue / (400*200)`（`Manager.cs:162`）。这样事件/group/region 的 ID 从格子位置派生，几乎不冲突。

### 3.2 生成管线总览：9 步（`TerrainGenerationSteps = 9`）

`World.GenerateTerrain(type, heightmap)`（`World.cs:2551-2646`）是总入口，`GenerationType` 是位标志枚举（`World.cs:11-21`），可只重算温度/雨量/图层等。顺序为：

1. `GenerateRandomNoiseAltitudeOffsetsAndContinents()` → 15 块大陆中心/尺寸/海拔偏移 + 9 个三维噪声偏移（`World.cs:2817-2831`、`GenerateContinents 2723-2766`）。
2. 海拔：`GenerateTerrainAltitude()`（噪声）或 `GenerateTerrainAltitudeFromHeightmap(heightmap)`（`World.cs:2889-2945`）；重算则 `RegenerateTerrainAltitude()`；否则复位。
3. 温度：`GenerateTerrainTemperature()`（`:4412-4436`）。
4. 降雨：`ResetRainfallDependencies()` + `GenerateTerrainRainfall()`（`:3727-3745`）。
5. 流域：`SetCellsToEvalForDrainange()` + `GenerateDrainageBasins()`（`:4130-4241`）。
6. 起伏度：`CalculateTerrainHilliness()`（`:4394-4410`）。
7. 图层：`GenerateTerrainLayers()`（`:4577-4606`）。
8. 生物群系：`GenerateTerrainBiomes()`（`:4608-4624`）。
9. 可耕性：`CalculateTerrainArability()`（`:4473-4491`）。

之后 `FinishInitialization()` 对所有格调用 `InitializeMiscellaneous()`（`World.cs:567-578`）初始化 misc 派生量（如 `IsPartOfCoastline`、群落摘要等）。进度通过 `ProgressCastDelegate` 回调到 UI 进度条，每列循环上报（如 `World.cs:3346`）。

### 3.3 大陆、海拔与山脉的噪声合成

- **大陆**：`NumContinents = 15`（`World.cs:36`），`GenerateContinents()` 沿经度按 `Width/longitudeFactor..Width*2/longitudeFactor`（`longitudeFactor=15`）随机推进，每 3 块走更远（`4/15..5/15`），纬度限制在 `Height/6 .. Height*5/6`（`World.cs:2723-2766`）。宽度系数 `ContinentBaseWidthFactor = 1.1`、最小/最大 5.7×/8.7×（`World.cs:38-40`）。`GetContinentDistance()` 计算球面经向距离并乘 `betaFactor = sin(π*y/Height)` 修正，再用 `MathUtility.GetMagnitude(distX*width, distY*height)` 得椭圆距离（`World.cs:2797-2815`）；`GetContinentModifier()` 在 15 块之间做取最大 + Lerp 平滑混合（`:2768-2795`）。
- **海拔**：`GenerateTerrainAltitude()`（`World.cs:3243-3350`）对每格采样 9 层 `PerlinNoise` 3D 噪声（半径 0.75, 8, 4, 8, 16, 64, 128, 1.5, 0.5；`:3248-3256`），核心混合：

```csharp
value8 = value8 * 1.5f + 0.25f;                              // 大陆度调制因子
float valueA = GetContinentModifier(i, j);
valueA = Lerp(valueA, value3, 0.22f * value8); valueA = Lerp(valueA, value4, 0.15f * value8);
float valueAa = Lerp(valueA, value5, 0.1f * value8);        // 大陆+中尺度
valueAa = Lerp(valueAa, value6, 0.03f * value8); valueAa = Lerp(valueAa, value7, 0.005f * value8);
float valueC = Lerp(Lerp(Lerp(value1, value9, 0.5f*value8), value2, 0.04f*value8), value3, 0.02f*value8);
float valueCa = GetMountainRangeFromRandomNoise(valueC, valueAa, 40, 40, lengthFactor: 0.8f);
...  // 另外两组（4,40）与（40,40,±15,lengthFactor 0.2）混合成三条山系带，取 Max
float valueB = Lerp(valueAa, valueC, 0.35f * value8);
float valueBe = ErodeNoise(valueB, 25, 10); valueBe = Lerp(valueBe, 0.5f, 0.5f);
float valueD = Lerp(valueC, valueBe, 0.68f);
valueD = Lerp(valueD, value5, 0.1f*valueC); valueD = Lerp(valueD, value6, 0.03f*valueC); valueD = Lerp(valueD, value7, 0.005f*valueC);
CalculateAndSetAltitude(cell, valueD);
```

- `GetMountainRangeFromRandomNoise(noise, filter, widthFactor, widthDivisor, baseOffset, lengthFactor)`（`World.cs:3481-3513`）在 [0,1] 噪声上叠加 5 条高斯“山脊带”：`value += exp(-(scaledNoise*widthFactor + si)^2) * fi`，`si = (i - sideOffset)*2*widthFactor/widthDivisor + 40*baseOffset/widthDivisor`，返回 [0,1]。`ErodeNoise` 是 logistic：`1/(1+exp(-(noise*25+10)))`（`World.cs:3472-3479`），把噪声软压到 0.5 附近模拟侵蚀平坦化。
- `CalculateAltitude(baseValue)`：`altitude = ((baseValue * 30000) + (-15000)) * AltitudeScale - SeaLevelOffset`，再夹到偏移后的范围（`World.cs:3515-3526`）。`DefaultAltitudeScale = 0.75`（`World.cs:42`），所以默认取值范围约 ±11250m；玩家可在编辑器调 `AltitudeScale`/`SeaLevelOffset`（`AppSettings.cs:34-36`、`Manager.cs:224-228`）。
- **高度图导入**：`GenerateTerrainAltitudeFromHeightmap()` 按格中心对应的像素块平均灰度（`Color.grayscale`）作为 baseValue（`World.cs:2889-2945`）；`readme.md:5-17` 说明源图会被缩放到 400×200 并线性映射到 −15000～+15000m（灰度 0.5 → 0m）。已手动 `Modified` 的格在 `_justLoaded` 重生成时被 `SkipIfLoaded` 跳过（`World.cs:3528-3539`），用于读档后重算地形但保留玩家编辑。

### 3.4 温度与降雨

- **温度**（`World.cs:4347-4392`）：采样两层噪声（半径 2、16）扰动纬度 `latitudeModifier = alpha*0.9 + (v1+v2)*0.05π`；`altitudeFactor1 = (absAltitude / 30000) * 0.7`；`altitudeFactor2 = clamp01(Altitude / 15000) * 1.3`；`altitudeFactor3 = -0.18`；最终

```csharp
CalculateAndSetTemperature(cell, Mathf.Sin(latitudeModifier) - altitudeFactor1 - altitudeFactor2 - altitudeFactor3);
```

再由 `CalculateTemperature(value)` 线性映射到 `[MinPossibleTemperature, MaxPossibleTemperature]`（`World.cs:4990+`，实参 `AvgPossibleTemperature = 13.7`，`World.cs:44`、`53-54`）。即“正弦纬度带 − 高海拔降温 − 二次海拔项 + 0.18 偏置”。

- **降雨**（`World.cs:3642-3725`）：先采 3 层噪声（半径 2、1、16），扰动纬度带得到 `latitudeModifier2/3`；然后沿经度偏移取 5 个“上游”格（`offCellX..offCellX5`，偏移量 ∝ `latitudeModifier2 * Width / {40,30,20,10,5}`）和 1 个同经度南北偏移格（`offCellY`），记录到 `RainfallDependentCells` 以便编辑器改海拔时连带重算（`:3684-3692`）。核心公式：

```csharp
float altitudeModifier = (altitudeValue
    - offAltitude*0.7f - offAltitude2*0.6f - offAltitude3*0.5f - offAltitude4*0.4f - offAltitude5*0.3f - offAltitude6*0.2f
    + MaxPossibleAltitude*0.17f*value2 - altitudeValue*0.25f) / MaxPossibleAltitude;
float temperatureFactor = Clamp01((cell.Temperature + 15f) / (MinPossibleTemperature + 15f));
float rainfallValue = Lerp(Mathf.Abs(latitudeModifier2), altitudeModifier, 0.95f);
rainfallValue = Mathf.Max(rainfallValue, temperatureFactor * 0.1f);
CalculateAndSetRainfall(cell, rainfallValue);   // 线性映射到降雨范围
```

即“迎风坡/背风坡雨影（用上游高差近似）+ 赤道多雨纬度带 + 温度下限”。这是一套非常便宜的“伪气候”模型，没有水汽平流循环。

### 3.5 流域、河流与侵蚀（最复杂的地形步骤）

- `GenerateDrainageBasins(doTerrainModification = true)`（`World.cs:4130-4241`）：先把所有待评估格 `ResetDrainage()`；每格 `UpdateDrainage()` 把自身降雨量加进 `WaterAccumulation`（定义见 `TerrainCell.cs:127-144`，setter 上限 `Biome.MaxBiomeFlowingWater`）；`RiverId = Latitude*Width + Longitude` 作为河网根 ID（`:4152`）；低于海平面或水量 ≤0 的跳过；只把“比所有带水邻居都不低”的格放进最大堆 `BinaryHeap<TerrainCell>(TerrainCell.CompareOriginalAltitude, 500000)`（`:4142-4183`）。
- 主循环按 `OriginalAltitude` 从高到低 `Extract()`，`UpdateDrainage()` 后调 `DrainToNeighbors`（`World.cs:4194-4224`）。`DrainToNeighbors`（`:3927-4082`）：
  - 水位 `< MinRiverFlow = 1000/50 = 20` 直接终止（`World.cs:61`、`:3937`）。
  - 对 8 邻居算 `diff = max(0, cellAlt - nAlt)`、`diff = diff^2.5`（`diffPow = 2.5`，`:3929`、`:3959-3960`）；若全为 0（洼地），用 `GetChannelledAltitude(nCell, cell, 5)` 在目标邻格周围深 5 内用二叉堆做受限 Dijkstra 找“更低出口”，按 `Lerp(min(srcAlt,tgtAlt), lowestAlt, 1/depth)` 抹平（`:3846-3923`、`:3966-4004`）。
  - 按 `percent = diff / totalAltDifference` 分配 `rainfallTransfer = WaterAccumulation * percent`，扣 `CalculateWaterLoss()`：海平面以下 `max(transfer*0.25, 50)`，陆地 `protected = min(1500*RiverStrength, transfer)`，`preserved = protected + max(0, transfer-protected)*RiverStrength`，损失 `transfer - preserved`（`:4243-4262`）；对角方向乘 `1.41` 距离因子（`:3808-3823`）。
  - 把分配写入邻格 `FeedingCells[cell] = {DrainageTransfer, TemperatureTransfer, DirectionFactor}`（`:4073-4078`）并压低邻格海拔、重新入堆（`:4080`）。
- 侵蚀：`DrainModifyCell`（`World.cs:4264-4277`）对水量>0 的格 `Altitude -= 600 * (WaterAccumulation/(WaterAccumulation + 0.2*13000)) * (0.2 + 13000/(Rainfall^2 + 13000))`，其中 `WaterErosionFactor = 600`（`World.cs:58`）。`DefaultRiverStrength = 0.5`（`World.cs:45`）。
- 复杂度：堆操作为 O(N log N) 级，但每格可能因上游重算多次入堆（`queuedDrainCells` 去重，只有“未排队”才重新入堆，`:4212-4223`）。这是生成阶段最重的一步，单独占 9 步之一。

### 3.6 起伏度、图层、生物群系、可耕性与初始人群

- **起伏度** `Hilliness`：邻居平均高差平方 / `cell.Area`，再乘 `HillinessSlopeFactor = 0.01` 并 clamp01（`World.cs:4330-4345`、`TerrainCell.cs:76`）。由于赤道附近格面积大、高纬小，同样高差在高纬更“陡”。
- **图层（Layer）**：Layer 是 Mod 定义的可叠加“资源/生态场”（如 `Mods/LayersTestMod/Layers/weirdLayers.json` 的 `mycosystem`）。`Layer.Layers` 静态字典（`Layer.cs:23`）；每个 layer 有 `NoiseScale/Frequency/SecondaryNoiseInfluence`、海拔/雨量/流水/温度四组区间 `Min/Max` 与饱和斜率（`Layer.cs:33-56`）。`CalculateLayerValue`（`World.cs:4752-4779`）= `AltitudeFactor * WaterFactor * TemperatureFactor * NoiseFactor`，各因子为“三角峰”：`diff/span` 超过 0.5 后折返，乘斜率后 `×2`，区间外返回 −1（`World.cs:4675-4750`）；噪声因子 `(value - (1-Frequency)) / Frequency` 并可由第二层噪声削弱（`:4643-4673`）。基础 Mod `Mods/Base` 中没有 Layers 目录，所以默认世界没有 layer，需 Mod 启用 `[归纳]`。
- **生物群系**：`Biome` 由 `Mods/Base/Biomes/biomes.json` 定义（`ice_shelf/ice_sheet/sea/river/grassland/forest/taiga/...`），字段含 `min/maxAltitude`、`min/maxRainfall`、`min/maxFlowingWater`、`min/maxTemperature`、各 `SaturationSlope`、`traits`（如 `wood`、`sea`）、`type`（land/water/ice）、`survivability/foragingCapacity/accessibility/arability`。`CalculateBiomePresence`（`World.cs:4950-4975`）对海拔、水/降雨、温度、layer 约束做乘法因子；`GenerateTerrainBiomes`（`:4529-4575`）把所有 presence>0 的 biome 归一化成相对占比（`relPresence = abs / total`），写入 `PresentBiomeIds/BiomePresences` 并行列表，并加权汇总 `Survivability`、`ForagingCapacity`、`BaseAccessibility`；再乘 `(1 - Hilliness)` 到 `Accessibility`，乘 `(1 - clamp01(Altitude/MaxPossibleAltitude))` 到 `Survivability`（`:4569-4574`）。所以一个格不是单一 biome，而是多种 biome 的混合分布——这是后续文化技能（biome survival skill）与人口承载量的基础。
- **可耕性** `Arability`：`hillinessFactor * Σ(biome.Arability * presence)` 再乘噪声 `_arabilityNoiseOffset`（`World.cs:4438-4471`）。
- **初始人群生成**：`GenerateRandomHumanGroups(maxGroups, initialPopulation)`（`World.cs:2673-2721`）扫描全图把 `Survivability >= MinSurvivabilityForRandomGroupPlacement = 0.15`（`World.cs:68`）的格放进候选列表，随机挑 `maxGroups` 个建 `CellGroup`；初始人口范围 `MinStartingPopulation=100`、`MaxStartingPopulation=100000`（`World.cs:65-66`），`StartPopulationDensity=0.5`（`:63`）。第一个组会被 `MigrationTagGroup` 标记用于 UI 跟踪（`:2714-2719`）。

## 4. 实体、AI 与任务系统

### 4.1 实体层级：格 → 人口群 → 政体 → 派系 → 领袖

| 层级 | 类型 | 角色 | 生命周期/关键字段 | 锚点 |
|---|---|---|---|---|
| 格 | `TerrainCell` | 地理单元，带 8 邻接、biome 混合、海拔/温/雨、prominence 列表、所属 group/region/territory | `TerrainCells[400][]` 每列 `TerrainCell[200]` | `TerrainCell.cs:51-238`、`World.cs:499-518` |
| 人口群 | `CellGroup` | **最小文明代理**：一格的全体人口，带聚合人口 `ExactPopulation`、文化 `Culture`、多个 `PolityProminence`、`OptimalPopulation` | 由 `Cell.GenerateInitId()` 派生 ID；`StillPresent` | `CellGroup.cs:317-384` |
| 政体 | `Polity`(抽象)/`Tribe` | 部落：`CoreGroup`、`CoreRegions` 集合、`Groups` 字典、`FactionIds`、`Culture(PolityCulture)`、`Territory`、`DominantFaction` | 形成于部落形成事件或分家事件 | `Polity.cs:13-140`、`Tribe.cs:35-60` |
| 派系 | `Faction`(抽象)/`Clan` | 氏族：一个核心格、`Influence`、`Culture(FactionCulture)`、`CurrentLeader`、关系列表 | 由 `Faction.Split` 新建 | `Faction.cs:16-180`、`Clan.cs:14-35` |
| 领袖 | `Agent` | 唯一“个体”实体：姓名、性别、Charisma/Wisdom、出生日期/寿命 | 长期存于 `Faction.LastLeader`，同时进 `World._memorableAgents` | `Agent.cs:12-140`、`Faction.cs:415-444` |
| 区域 | `Region`/`CellRegion`/`SuperRegion` | Biome 连通的格子区域，用于命名、扩张目标与政体核心 | 按需由 `BiomeCellRegionBuilder` 生成 | `Region.cs:7-110`、`Region.cs:170-180` |
| 领土 | `Territory` | 政体宣称的格集合，由 prominence/closest faction 推导，带外边界/内边界/封闭区 | 增量维护 `_cellsToAdd/_cellsToRemove` | `Territory.cs:9-56`、`:166-268` |

**没有“个体人口”模拟**：人口是 `CellGroup.ExactPopulation` 的 `float` 连续量（`CellGroup.cs:51-52`，自带 `// TODO: Get rid of 'float' population values`），个体仅用于 memorable 领袖与名字/语言生成。这使 400×200 规模世界可跑到“1000 年/秒”。

### 4.2 人口增长模型

`CellGroup.UpdatePopulation(timeSpan)`（`CellGroup.cs:1887-1890`）把所有人口变化委托给 `PopulationAfterTime(time)`（`:2393-2476`），基于“最优人口 `OptimalPopulation`”的解析解而非逐步迭代：

```csharp
float timeFactor = NaturalGrowthRate * time / (float)GenerationSpan;   // NaturalGrowthRate = 0.105 - 0.03 = 0.075
if (ExactPopulation < OptimalPopulation) {
    float geometricTimeFactor = Mathf.Pow(2, timeFactor);
    float populationFactor = 1 - ExactPopulation / (float)OptimalPopulation;
    population = OptimalPopulation * RoundToSixDecimals(1 - Mathf.Pow(populationFactor, geometricTimeFactor));
}
if (ExactPopulation > OptimalPopulation) {
    float decayFactor = -5 * timeFactor;
    population = OptimalPopulation + (ExactPopulation - OptimalPopulation) * RoundToSixDecimals(Mathf.Exp(decayFactor));
}
```

常量 `NaturalBirthRate = 0.105`、`NaturalDeathRate = 0.03`（注释：约 33 岁旧石器寿命下的半衰期，`CellGroup.cs:20-24`）。增长是“向最优值收敛的几何曲线”，超载是指数衰减到最优值。`OptimalPopulation = Cell.EstimateOptimalPopulation(Culture)` 在 `SetupForNextUpdate()` 中重算（`:1121`），而 `EstimateOptimalPopulation` 返回 `(int)EstimatePopulationCapacity(culture)`（`TerrainCell.cs:449-451`），其公式见第 6 章。

### 4.3 迁徙：不仅搬人，还搬 prominence 与文化

- 迁徙机会在 `SetupForNextUpdate()` 中评估：`ConsiderLandMigration()`（`CellGroup.cs:1345-1437`）先 `GetRandomPopPolityToMigrate()`（按 prominence 随机选“哪一群人”迁——可能是某个政体的人口，也可能是未组织人群，`:438-469`），再按 8 方向随机挑一格，算 `CalculateMigrationChance`：

```csharp
targetValue = cell.CalculateRelativeMigrationValue(this, migratingPolity);
float unbiasedChance = Mathf.Clamp01(targetValue - 0.1f * (1 - MigrationPressure));
```

（`:1329-1340`），以 `GetNextLocalRandomFloat(CELL_GROUP_CONSIDER_LAND_MIGRATION_CHANCE)` 掷骰决定是否发起（`:1379-1383`）。成功后计算旅行时间：

```csharp
targetCell.CalculateAdaptation(Culture, out _, out float cellSurvivability);
float cellAltitudeDeltaFactor = targetCell.CalculateMigrationAltitudeDeltaFactor(Cell);
float travelFactor = Clamp(cellAltitudeDeltaFactor^2 * cellSurvivability^2 * targetCell.Accessibility, 0.0001f, 1);
float travelTime = Ceil(0.01f * World.YearLength * Cell.Width / (TravelWidthFactor * travelFactor)); // TravelWidthFactor = _cellMaxSideLength
long arrivalDate = World.CurrentDate + (long)travelTime;
```

并调用 `SetPopulationMigrationEvent(...)` 生成 `MigratePopulationEvent`（`:1430-1436`、`:1575-1618`）。
- **海上迁徙**：`ConsiderSeaMigration()`（`:1442-1534`）要求 `SeaTravelFactor > 0`（由 `UpdateSeaTravelFactor()` 根据航海技能与知识更新，见 `CellGroup.cs:2158-2173`）；海路 `SeaMigrationRoute` 由 `Route` 类逐格加权选择（`Route.cs:319-455`），沿海偏好 `CoastPreferenceIncrement = 400`、每次前进 `_currentEndRoutePreference += 0.1f`，到达对岸后 `Consolidate()` 固化为一次性路线；概率 `migrationChance = cellChance * SeaTravelFactor / (SeaTravelFactor + (routeLength/1000)^2 * routeLength)`（`CellGroup.cs:1492-1495`），旅行时间 `Ceil(World.YearLength * routeLength / SeaTravelFactor)`（`:1502`）。
- **迁出多少**：`CalculateProminencePercentToMigrate()`（`:1543-1565`）以 `promPop = ExactPopulation * prominenceValue` 为基数，若 `< MinProminencePopulation = 2` 不迁；`prominenceValToMove = minVal + (prominenceValue - minVal) * (cellValue/(cellValue+1)) * random`。即目标越有吸引力，迁移的 prominence 比例越大。
- **目标评估** `TerrainCell.CalculateRelativeMigrationValue`（`TerrainCell.cs:632-698`）：

```csharp
targetOccupancy = EstimateEffectiveOccupancy(sourceCulture, isPolity);
sourceOccupancy = sourceCell.EstimateEffectiveOccupancy(sourceCulture, isPolity, isSource: true);
float targetModOccRatio = (targetOccupancy + 1000) / (targetOptimalPop + 1000);
float sourceModOccRatio = (sourceOccupancy + 1000) / (sourceOptimalPop + 1000);
float occRatioFactor = sourceModOccRatio - targetModOccRatio;
// coreRegionFactor: 源非核心区 ×10，目标非核心区 ×1/1000
// optimalityFactor = 2*(targetOptimalPop+1) / ((targetOptimalPop+1)+(sourceOptimalPop+1))
// altitudeFactor = CalculateMigrationAltitudeDeltaFactor(sourceCell)  // 下坡偏好
float cellValue = occRatioFactor * coreRegionFactor * optimalityFactor * altitudeFactor;
```

`EstimateEffectiveOccupancy`（`TerrainCell.cs:515-623`）对每格把政体人口按 `Group.Population * p.Value * aggressionFactor * innerMigFactor` 加权，并用 `Culture.CalculateAggressionDiff`（`Culture.cs:501`）判定目标文化是否“有攻击性/更愿抗拒”。未组织人群按 `Group.Culture` 算且其 aggression 阈值更低。因此迁徙既有“推力（人口过载）”也有“拉力（目标承载量、非核心区、下坡、文化攻击性）”。

### 4.4 迁徙的落地：分段 → 分裂源组 → 合并目标组

`MigratePopulationEvent.CanTrigger()`（`Assets/Scripts/WorldEngine/Events/MigratePopulationEvent.cs:95-148`）在触发时再验证来源 prominence 仍存在，计算 `_population = (int)((promPop - MinProminencePopulation) * ProminencePercent + MinProminencePopulation)`，并把实际比例回写。`Trigger()` 调 `Group.SetMigratingPopulation(...)`（`CellGroup.cs:507-542`）创建 `MigratingPolityPopulation` 或 `MigratingUnorganizedBands` 并 `World.AddMigratingPopulation`（`World.cs:1729-1753`，同时把源/目标组加入下一轮更新）。真正执行在下一轮 `World.Update()` 的 `MigratePopulations()`（`World.cs:1059-1072`）：先全部 `SplitFromSourceGroup()`，再全部 `MoveToCell()`。

- `SplitFromSourceGroup()`（`MigratingPopulation.cs:142-156`）：`Culture = CreateMigratingCulture()`；`ApplyProminenceChanges()`；`SourceGroup.ChangePopulation(-Population)`。
- `MigratingPolityPopulation.CreateMigratingCulture()`（`MigratingPolityPopulation.cs:95-108`）：以源组文化建 `BufferCulture`，再按政体文化的隔离偏好 `MergeCulture(Polity.Culture, isolationPreference)`——孤立的政体文化更同质。`ApplyProminenceChanges()`（`:86-93`）先 `SourceGroup.Culture.UnmergeCulture(Culture, ProminencePercent)`，再 `SourceGroup.AddPolityProminenceValueDelta(Polity, -_prominenceValueDelta)`。
- `MoveToCell()`（`MigratingPopulation.cs:171-202`）：目标格已有 `CellGroup` 则 `MergeIntoGroup(targetGroup)`，否则 `CreateGroupOnTarget()` 新建组并 `World.AddGroup`。`MergeIntoGroup`（`MigratingPolityPopulation.cs:110-139`）以 `percentageOfPopulation = Population/(target.Population+Population)` 把迁入文化 `MergeCulture` 到目标文化，调用 `ChangePopulation`、`AddPolityProminenceValueDelta(Polity, percentageOfPopulation, true)`；海上迁徙只在目标格已有该政体 prominence 时才加 prominence（`:121-127`）。未组织人群对应 `MigratingUnorganizedBands.cs:88-121`，按 `prominenceDelta = Population/target.Population` 加未组织 prominence。
- 文化合并在 `CellCulture.MergeCulture(sourceCulture, percentage)`（`CellCulture.cs:318-381`）：对每个偏好/活动/技能 `GetAcquiredPreferenceOrToAcquire` 若不存在则以“降权后的源值”新加入待获得集合；存在则 `Merge`（`_newValue = Lerp(_newValue, source.Value, percentage)`，见 `CellCulturalPreference.cs:67-70`）；知识调用 `AddKnowledgeToLearn` 后 `knowledge.Merge(k.Value, percentage)`；发现直接 `AddDiscoveryToFind`。`UnmergeCulture`（`CellCulture.cs:273-316`）只对偏好/活动/技能做 `MathUtility.UnLerp`，注释明确说知识与发现无法“反合并”（`:314-315`）。

### 4.5 决策/事件 AI：表达式驱动的加权选择

- 非玩家派系的“思考”不是行为树，而是 **Mod 决策的加权随机选择**：`ModDecision.AutoEvaluate()`（`Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-294`）遍历 `Options`，对 `AllowedGuide != Player` 且 `CanShow()` 的选项求 `Weight.Value`（缺省 1；负数抛异常），累加后 `randValue = GetNextRandomFloat(_randomOffset) * totalWeight`，线性扫描选中选项，再依次 `effect.Result.Apply()`（`:260-291`）。`GetNextRandomFloat` 委托到 `Target.Faction.GetNextLocalRandomFloat`（`:90-96`），仍是格子确定 RNG。
- 选项权重、条件、效果全部是 JSON 表达式。例 `Mods/Base/Decisions/clan_split.json`：属性 `low_administrative_load = target.administrative_load <= (0.6 + (target.leader.wisdom * 0.3))`；选项权重 `"1 * target.preferences.authority * target.leader.wisdom"` 与 `"2 * target.preferences.cohesion * target.leader.charisma"`；效果 `"target.split(new_core_group, random(min_inf_percent_to_transfer, max_inf_percent_to_transfer), random(min_new_clan_relationship, max_new_clan_relationship))"`。
- **事件不是每 tick 轮询条件**：`EventGenerator`（`Assets/Scripts/WorldEngine/Events/Event Generation/EventGenerator.cs:13-129`）用 `assignOn` 声明挂钩点（`spawn`、`polity_count_change`、`core_count_change`、`status_change`、`contact_change`、`core_highest_prominence_change`、`region_accessibility_update`、`guide_switch`、`core_group_prominence_value_falls_below:N`、`knowledge_level_falls_below:k,v`、`knowledge_level_raises_above:k,v`、`gained_discovery:id`）。`Initialize()`（`:136-219`）把这些挂钩注册到 `CellGroup` / `Faction` / `Polity` 的静态事件生成器列表（如 `CellGroup.OnSpawnEventGenerators`，`CellGroup.cs:35-43`）。当对应状态变化时，实体把生成器加入 `_generatorsToTestAssignmentFor`，在 `TryAssignEvents()`（`CellGroup.cs:671-679`）统一 `TryGenerateEventAndAssign`（`EventGenerator.cs:386-419`）：先 `CanAssignEventToTarget()` 求 `AssignmentConditions`（`:239-266`），再 `CalculateEventTriggerDate()`（`:320-356`，`TimeToTrigger.Value` 以天计），然后生成/复用 `WorldEvent` 并 `InsertEventToHappen`。事件到期时 `CanTriggerEvent()`（`:268-318`）重新校验 assignment 条件 + `TriggerConditions`，通过才执行 `Effects`（`:361-380`）。因此一次“氏族分裂”的完整 AI 路径是：状态变化挂钩 → 条件满足 → 排程（带随机延迟）→ 到期二次校验 → 效果表达式调用 `Faction.Split`。
- **玩家行动**是同一套引擎的另一入口：`Mods/Base/Actions/actions.json` 定义 `expand_toward_region`、`perform_influence_demand`、`form_new_tribe` 等；玩家在 guided faction 上执行 Action，Action 通过 `effects` 触发与 AI 相同的 `ModDecision`，参数表达式中的 `request_selection(...)` 会生成 `InputRequest` 让 UI 选目标（`GuiManagerScript.cs:2808-2834` `TryResolvePendingEffects` / `HandleInputRequest`）。

### 4.6 领袖与派系

- `Faction.RequestCurrentLeader(leadershipSpan, minStartAge, maxStartAge, offset)`（`Faction.cs:415-431`）用 `CoreGroup.GeneratePastSpawnDate(...)` 生成“上任日期”，若 `LastLeader` 仍在任（`spawnDate < LeaderStartDate`）就复用；否则 `new Agent(CoreGroup, spawnDate - startAge, GetHashCode())`。`Clan.LeadershipAvgSpan = 20 * 365`、领袖起始年龄 16～50 岁（`Clan.cs:20-22`）。`Agent.GenerateBio` 用局部随机得到性别与 `BaseCharisma/BaseWisdom`（`MinAttributeValue=3`、`AttributeGenMax=18`，`Agent.cs:15-35`、`:148-157`）；`Wisdom = BaseWisdom + Age/(5*365) - 7`（`Agent.cs:95-104`）。`Agent.MaxLifespan = 40151` 天（约 110 岁，取素数避免生日周期伪影，`Agent.cs:30`）。
- `Agent` 的姓名由出生格的 `RegionInfo.Elements`（如 stone/tree/wood）与 `RegionAttribute`（如 grassland/forest/sea）中按概率选一个“关联短语”再经语言翻译生成（`Agent.cs:208-290`、`Name.cs`），因此人名会随区域与语言变化 `[归纳]`。

## 5. 宏观系统

### 5.1 文化：四类属性 + 双缓冲的连续演化

`Culture` 抽象基类（`Assets/Scripts/WorldEngine/Cultures/Culture.cs:10-80`）持有 5 组属性：
- `Preferences`（偏好，Mod 定义：`authority/cohesion/isolation/aggression`，`Mods/Base/Preferences/preferences.json`）——其中 `aggression` 与 `isolation` 被缓存为硬引用以提速（`Culture.cs:39-42`、`AddPreference 91-117`）。
- `Activities`（活动：`foraging/farming/fishing`，硬编码在 `CellCulturalActivity.cs:39-54`）——决定人口承载量的三个来源。
- `Skills`（技能：各 biome 的 `BiomeSurvivalSkill`、`SeafaringSkill`，`CellCulturalSkill.cs:35-66`）。
- `Knowledges`（知识：`shipbuilding/agriculture/social_organization`，`CellCulturalKnowledge.cs:83-110`）。
- `Discoveries`（发现：`Mods/Base/Discoveries/discoveries.json` 的 `boat_making`、`rudders`、`sailing`、`keels`、`plant_cultivation`、`terraced_irrigation`、`slash_and_burn`、`tribalism`）——发现本身不自动演化，而是由 0.3.4 事件 Mod 触发：`gain_boat_making_discovery` 等在 `assignOn: spawn` 时挂起，`timeToTrigger` 由水域/木材占比决定，效果 `target.discoveries.add(boat_making)`；发现 `gainEffects` 又会 `target.knowledges.add(shipbuilding, 1)`、`target.skills.add(seafaring)`（`Mods/Base/Events/discoveryEvents.json`、`Mods/Base/Discoveries/discoveries.json`）。

四类属性的演化使用同构的“向随机目标值收敛 + 政体影响”公式（以 `CellCulturalPreference.Update` 为例，`CellCulturalPreference.cs:78-102`）：

```csharp
float randomModifier = groupCell.GetNextLocalRandomFloat(RngOffsets.PREFERENCE_UPDATE + RngOffset);
randomModifier = 1f - (randomModifier * 2f);                 // [-1,1]
float randomFactor = MaxChangeDelta * randomModifier;        // MaxChangeDelta = 0.2
float targetValue = randomFactor > 0 ? Value + (1 - Value)*randomFactor : Value - (0 - Value)*randomFactor;
float timeEffect = timeSpan / (timeSpan + TimeEffectConstant); // TimeEffectConstant = GenerationSpan*500 = 3.65M 天 ≈ 10000 年
_newValue = Value*(1 - timeEffect) + targetValue*timeEffect;
```

`AddPolityProminenceEffect`（`:104-125`）则做 `change = (polityPref.Value - _newValue) * prominence.Value * timeEffect * randomEffect; _newValue += change;`。偏好/活动的 `TimeEffectConstant = GenerationSpan*500`（=10,000 年），农业知识 `GenerationSpan*2000`（=40,000 年，`AgricultureKnowledge.cs:16-19`），社会/造船知识 `GenerationSpan*500`，生物群系生存技能 `GenerationSpan*1500`（`BiomeSurvivalSkill.cs:9`）。**时间常数极大，意味着在 1 年/秒下文化几乎不变，只有在千年尺度才有可观测漂移——这是为“世界史”倍速专门调的**。`Mark` 中 step 结束由 `CellCulture.PostUpdate()`（`CellCulture.cs:714-721`）依次执行 `PostUpdateAddAttributes` → `PostUpdateAttributeValues` → `PostUpdateRemoveAttributes`，实现“先加新属性→算新值→删旧属性”的双缓冲提交，并保证发现先于其他属性（注释 `:513`）。

知识与技能的特殊性：
- `CellCulturalKnowledge.UpdateValueInternal`（`CellCulturalKnowledge.cs:149-200`）用 `randomFactor = specificModifier - randomModifier^2`（`randomModifier` 平方使大多数为负/小），`timeEffect = timeSpan/(timeSpan + timeEffectFactor)`，并对整数 `Value` 做 `(int)((maxTarget-Value)*randomFactor)` 取整——所以知识值是整数 0..Limit。
- `KnowledgeLimit` 由发现效果增长：`target.knowledges.shipbuilding.limit += 10`（`Mods/Base/Discoveries/discoveries.json:7-8`），范围 `MinLimitValue=1..MaxLimitValue=10000`（`KnowledgeLimit.cs:3-4`）。
- `AgricultureKnowledge` 的 `specificModifier = TerrainFactor * 1.5`，`TerrainFactor = clamp01(Arability * Accessibility * (Accessibility-0.2)/0.8)`（`AgricultureKnowledge.cs:46-65`）；`SocialOrganizationKnowledge` 用人口密度因子 `p/(p + 100000*cell.MaxAreaPercent)` 再 `0.1 + 0.9*`，并叠加 `prominenceFactor`（`SocialOrganizationKnowledge.cs:37-60`）；`ShipbuildingKnowledge` 用邻域水域占比 × 1.5（`ShipbuildingKnowledge.cs:58-81`）。
- 技能适应度：`RecalculateAdaptation(targetValue) = clamp01((Value + 0.001)/(targetValue + 0.001))`（`CellCulturalSkill.cs:232-...`，实测方法在 ~230 行），`BiomeSurvivalSkill` 的 target 是邻域该 biome 加权占比，`SeafaringSkill` 是邻域海水占比（`BiomeSurvivalSkill.cs:102-131`、`SeafaringSkill.cs:66-97`）。`CellCulture.MinimumSkillAdaptationLevel()` 与 `MinimumKnowledgeProgressLevel()` 会取所有技能/知识的最小值，作为 `CalculateNextUpdateDate` 的 `circumstancesFactor`（`CellCulture.cs:768-835`）——文化适应越差，更新越频繁，因为越可能发生事件 `[归纳]`。

### 5.2 三级文化聚合：CellCulture → FactionCulture → PolityCulture

- **`FactionCulture`**（氏族文化，`FactionCulture.cs:30-65`）从核心格的 `CellCulture` 复制而来，`Update()`（`:250-268`）用 `timeFactor = dateSpan/(dateSpan + OptimalTimeSpan)`（`OptimalTimeSpan = GenerationSpan*500`）把偏好/活动/技能/知识逐步 “Lerp 到核心格文化” 并删除核心不再有的属性；发现直接同步核心格（`:229-245`）。
- **`PolityCulture`**（政体文化，`PolityCulture.cs:18-35`）是各 `Faction` 文化按 `Influence` 加权求和：`AddFactionCulture()`（`:127-205`）对偏好 `preference.Value += p.Value * influence`，知识用 `PolityCulturalKnowledge.AccValue += k.Value * influence` 然后在 `FinalizeUpdateFromFactions` 结算并删除 ≤0 的知识（`:93-115`）。每次 `Polity.Update()` 都 `Culture.Update()` 重算（`Polity.cs:910`、`PolityCulture.cs:86-91`）。 
- **语言绑定在 PolityCulture**：`PolityCulture(Polity)` 先取 `coreCulture.Language`，为空才 `GenerateNewLanguage()`（`PolityCulture.cs:29-35`、`:42-84`）——后者调用 `Language` 的 ~15 个 `Generate*` 方法构建音系、冠词、名词/动词示性、形容词/adposition 音节集等，然后 `World.AddLanguage(Language)`。
- **语言传播而非语言分裂**：`CellCulture.PostUpdateProminenceCulturalProperties(polityProminence)`（`CellCulture.cs:493-509`）在 `(Language == null || promin.Value >= HighestPolityProminence.Value) && Language != polityCulture.Language` 时把格的 `Language` 直接替换为政体语言并刷新相邻格贴图；`Agent` 的名字语言在出生时取自 `birthGroup.Culture.Language`（`Agent.cs:131`）。全代码中没有任何把语言拆成“方言/子语言”的算法 `[归纳]`——`World.Languages` 的新增只发生在 `PolityCulture.GenerateNewLanguage`，而它只在核心格文化尚无语言（通常是第一个部落形成）时触发。故 **语言演化 = 每个新政体（核心文化无语言时）生成一次程序化语言 + 随后随领土扩张被动传播；没有历史音变、借词、语言裂变** `[归纳]`。对 WorldBox-like 来说这是最大的“名不副实”处，迁移时应补齐或明确弱化。

### 5.3 政体（Tribe）、派系（Clan）与 prominence：领土的量化核心

- **`PolityProminence`**（`PolityProminence.cs:12-31`）是“某政体在某格的人口群中的占比/影响力”，`Value ∈ [0,1]`；一个 `CellGroup` 的所有 prominence 之和 `TotalPolityProminenceValue ≤ 1`，剩余 `1 - Total` 属于“未组织人群（unorganized bands, UB）”。另有 `FactionCoreDistance`、`PolityCoreDistance`、`ClosestFactionId`。`PolityProminenceCluster` 把同一 `Region` 内的 prominence 成簇（`MaxSize = 50`、`MinSplitSize = 25`，`PolityProminenceCluster.cs:11-12`），用于 `RunCensus` 汇总政体总人口/行政成本/面积（`Polity.cs:921-969`）及 `GetRandomWeightedGroup` 抽样。
- **prominence 的写入用“delta 累加 + 全局偏移归一化”**：`AddPolityProminenceValueDelta`（`CellGroup.cs:2856-2901`）把变化累加进 `_polityPromDeltas`；`CalculateNewPolityProminenceValues`（`:3094-3124`）在 Step1 末尾被 `PostUpdatePolityProminences` 调用：`AddProminenceValuesToDeltas()` → `CalculateProminenceDeltaOffset()`（取所有 delta 与 UB delta 的最小负值作为统一偏移，保证无人变负）→ `UpdateProminenceValuesWithDeltas` → `NormalizeProminenceValues(totalValue)`（每个值除以总和并 `RoundToSixDecimals`，`:3052-3086`）→ 移除被标记的 prominence。源码注释自己承认这种统一偏移法 “is not a proper solution… better one would require… transaction”（`:2936-2956`）。
- **prominence 如何随时间变化**：`Polity.GroupUpdateEffects(group, prominenceValue, totalProminenceValue, timeSpan)`（`Polity.cs:1347-1396`）对每个含该政体的组：

```csharp
float coreFactionDistance = group.GetFactionCoreDistance(this);
float distanceFactor = CoreDistanceEffectConstant / (coreFactionDistance + CoreDistanceEffectConstant);  // 10000 / (d+10000)
float minTargetValue = 0.8f * totalPolityProminenceValue;
float targetValue = ((1f - minTargetValue) * (random * distanceFactor)) + minTargetValue;
float value = (targetValue - totalPolityProminenceValue) * prominenceValue / totalPolityProminenceValue;
targetValue = prominenceValue + value;
float timeFactor = timeSpan / (timeSpan + TimeEffectConstant);   // TimeEffectConstant = GenerationSpan*2500 ≈ 50,000 年
float delta = (-prominenceValue * timeFactor) + (targetValue * timeFactor);
group.AddPolityProminenceValueDelta(this, delta);
```

即离核心越近越趋于“吃掉该格全部重要性”（target 趋向 1），越远越低频；核心区之外还有 `CoreRegions` 限制（`changelog.md:15-16`：0.3.4 alpha 2 起政体只通过迁徙增长、人口只能在核心区域内迁移）。不含 `CanFormPolity` 属性的组会被直接标记移除 prominstate（`Polity.cs:1359-1364`）。
- **文化单向影响**：`CellGroup.EvaluateAcculturation`（`CellGroup.cs:1919-2006`）与 `CellGroup.UpdateProminenceCulturalProperties`→`CellCulture.UpdateProminenceCulturalProperties`（`CellCulture.cs:411-509`）把政体文化的偏好/活动/技能/知识按 `prominence.Value` 拉向政体值，同时 `EvaluateAcculturation` 让政体自身 prominence 在多个上位文化间相互“蚕食”。另外 `CellGroup.SetPolityUpdate`（`CellGroup.cs:1789-1885`）对非核心格以 `1/groupCount` 概率把政体排入本轮的 `_politiesToUpdate`，避免每轮全量更新所有政体——又一个聚合降频技巧。
- **部落形成**：`TribeFormationEvent`（`TribeFormationEvent.cs:26-133`）由 `CellGroup.PolityUpdateEffects`（`CellGroup.cs:2043-2067`）在组满足 `TribeFormationEvent.CanSpawnIn` 时排程：`Population >= 500`（`Tribe.MinPopulationForTribeCore`，`Tribe.cs:10`）、组含 `can_form_tribe` 属性、`social_organization >= MinSocialOrganizationValue = 6`（`Clan.cs:24`）。触发日期 `dateSpan = (1 - random^2) * GenerationSpan*100 / socialOrgFactor^2`，`socialOrgFactor = ((socialOrg - 2)/98)^2`（`TribeFormationEvent.cs:26-60`）。`Trigger()` 里 `new Tribe(Group)`（`:105-133`），`Tribe(coreGroup)` 从 UB 中取 `BaseCoreProminence=0.5..1` 给核心格（`Tribe.cs:35-60`），新建 `Clan` 并 `SetDominantFaction`。
- **氏族分裂与新部落**：由 Mod 事件 `clan_decide_split`（`Mods/Base/Events/decisionEvents.json`）在 `present_tribes.count > 0 && closest_factions_with_cores.count == 0` 时给组挂接，触发条件含 `selected_faction.type == clan`、`faction_core_distance > 1000`、`selected_faction.administrative_load > 500`、`cohesion < 0.65`、`most_prominent_polity == selected_tribe`、`prominence_value > 0.6`、`social_organization >= 6`，延迟 `73000 + random(29200000 * core_distance_factor)` 天。到点后调用决策 `clan_decide_split`，其选项执行 `target.split(new_core_group, ...)` → `Faction.Split`（`Faction.cs:487-573`）：扣减源派系 `Influence`、创建新 `Clan`、设关系、`newPolity.AddFaction`、`SetToBecomeFactionCore`，并记录 `FactionSplitEventMessage`。而 `clan_decide_form_new_tribe` 事件触发 `Polity.Split("tribe", splittingFaction)`（`Polity.cs:437-464`）→ `new Tribe(triggerClan)`（`Tribe.cs:63-75`）：用 BFS（`FindGroupsToTransfer`，`Tribe.cs:83-140`）把“核心格连通且最近派系为触发 Clan”的组 prominence 转移给新部落。
- **政体更新** `Polity.Update()`（`Polity.cs:870-917`）：`NormalizeAndUpdateDominantFaction()`（影响力归一化并选主导派系，`:810-868`）→ `Culture.Update()`（重算 PolityCulture）→ `UpdateInternal()`（`Tribe` 当前为空实现，`Tribe.cs:128-130`，即部落行为几乎全靠事件脚本）→ `Manager.AddUpdatedCells(Territory,...)`。若 `Groups.Count <= 0` 则 `PrepareToRemoveFromWorld()`。
- **人口普查`RunCensus()`**（`Polity.cs:921-969`）：对需要重算的 cluster 调 `cluster.RunCensus()`，汇总 `TotalAdministrativeCost/TotalPopulation/ProminenceArea/CoreRegionSaturation`，并置 `NeedsNewCensus=false`；`TotalAdministrativeCost` getter 在 `NeedsNewCensus` 时按需调用 `RunCensus()`（`:136-148`）。注意 `PolityProminenceCluster.RunCensus` 里行政成本写法为 `TotalAdministrativeCost = Mathf.Min(prominence.AdministrativeCost + prominence.AdministrativeCost, MaxAdminCost)`（`PolityProminenceCluster.cs:80-81`）——**是覆盖而不是累加**，只保留最后一个 prominence 的两倍成本，这与 `Polity.RunCensus` 对 cluster 成本求和的设计意图不一致，`[推断]` 为一个遗留 bug，会低估行政成本/改变分裂与事件阈值。

### 5.4 区域、领地与路线

- **区域生成**：`BiomeCellRegionBuilder.TryGenerateRegion(startCell, language)`（`BiomeCellRegionBuilder.cs:199`）只从非全水且未归属的格开始；`CanAddCellToRegion` 要求同 biome（`GetLocalAndNeighborhoodMostPresentBiome(true)` 忽略水体）、非海、未归属（`:27-33`）；`AddCellsWithinBiome`（`:86-172`）做非对角 4 邻域 BFS，边界用 `Border` 类做“外边界/内封闭区”识别，封闭面积 `<= MinAreaSize=8` 合并、更大则递归生成 enclave 的 `SuperRegion`（`:174-190`、`:338-352`）。`MinAreaSize`、`MaxClosedness=0.5`、`MaxEnclosedRectArea=125` 等是硬编码（`:5-13`）。`CellRegion.EvaluateAttributes`（`CellRegion.cs:83` 起）统计区域平均海拔/雨/温/可耕性、海岸比例、邻接区域。`RegionInfo` 按 `RegionConstraint`（`coast_percentage_above`、`altitude_above`、`biome_presence_above`、`main_biome` 等，见 `Modding Guide/Guides/region_constraints_guide.md`）为区域赋予 `RegionAttribute`（如 desert/forest/delta）并选择 `Element`（如 stone/tree），再用 `RegionInfo.Name` 懒生成该区域在当前语言下的专名（`RegionInfo.cs:46-60`、`Region.cs:170-180`）。
- **领地（Territory）**：政体领土不是手动维护的，而是 `CellGroup.AddPolityProminence` / `RemovePolityProminence` 时按“该格最高 prominence 的 close faction 是否属于本政体”调用 `Territory.SetCellToAdd/SetCellToRemove` 增量维护（`Territory.cs:166-268`）；`World.UpdateTerritories()` 分三遍：所有 `RemoveCells()` → 所有 `AddCells()` → 所有 `Update()`（`World.cs:1235-1259`），注释解释“先删后加避免冲突”。`Territory` 用 `_cells`/`_innerBorderCells`/`_enclosedAreas`/`_outerBorderCellsToValidate` 维护边界与被完全包围的无人区（changelog 提到“被领土完全包围的空地自动算入领土”）。`RegionAccess` 按区域累计访问格数，`GetAccessibleRegions` 用于扩张事件。
- **路线（Route）**：`Route` 是海上迁徙的“路径规划器”，`BuildInternal`（`Route.cs:103-309`）从起点沿海岸逐格加权随机前进（`ChooseNextCoastalCell`，`:319-455`），带 `CoastPreferenceIncrement=400`、`_currentEndRoutePreference += 0.1f`（越走越想结束），用 `FirstCell.GetLocalRandomFloat(CreationDate, RngOffsets.ROUTE_CHOOSE_NEXT_COASTAL_CELL + rngOffset)` 保证可重放；`Consolidate/Synchronize` 只把 Consolidated 的路线存盘（`CellGroup.Synchronize`，`:3533-3543`），并在读档时用 `BuildInternal()` 重建（`Route.FinalizeLoad`，`:467-482`）。

### 5.5 历史记录：只有“瞬时通知”，没有持久编年史

- 历史信息载体为 `WorldEventMessage` 子类：`TribeSplitEventMessage`、`PolityFormationEventMessage`、`FactionSplitEventMessage`、`DiscoveryEventMessage`、`FactionEventMessage`、`CellEventMessage`（`Assets/Scripts/WorldEngine/Messages/`）。`GenerateMessage()` 用 `World` 查名称生成一句话，例如 `"The first polity, " + polityInfo.Name.BoldText + ", formed at " + Position`（`PolityFormationEventMessage.cs:34-48`）。
- 触发时 `World.AddEventMessage` 入队 `_eventMessagesToShow` 并把 `Id` 加入 `_eventMessageIds` 去重（`World.cs:2272-2285`）；`GuiManagerScript.Update` 在模拟后 `while (world.EventMessagesLeftToShow() > 0) ShowEventMessage(GetNextMessageToShow())`（`GuiManagerScript.cs:749-752`）；`ShowEventMessage`（`:1416-1454`）把它交给 `EventPanelScript.AddEventMessage`（`Assets/Scripts/2D/EventPanelScript.cs:11-25`）生成 UGUI 面板，面板 10 秒后按 `_fadespeed = 0.25f` 淡出并自毁（`EventMessagePanelScript.cs:15-47`）。`_eventMessageIds` 只保存 `long Id` 集合（`World.cs:334`、`:173`），读档时重新载入（`World.cs:2364-2367`），**不保存消息正文/日期/对象引用**。
- 结论：**该项目的“历史”是事件驱动模拟产生的未来排程 + 仅当下可见的 toast 通知；没有类似 WorldBox 或 Rim 式可回溯年表/编年史/回放** `[归纳]`。若自研项目要做“历史书”功能，需要在消息队列入口旁加持久 `ChronicleEntry{Date, Type, ActorIds, Location, TextKey, Params}` 列表，并在 `Synchronize()` 中序列化；这是很低的改造成本但本项目未做。可参考的现成钩子正是 `World.AddEventMessage` 与 `WorldEventMessage.GenerateMessage()`。

## 6. 关键数据模型与数据结构

### 6.1 `TerrainCell`（每格，400×200 = 80,000 实例，AoS 对象 + 多个引用集合）

字段表（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:51-238`）：

| 字段 | 类型 | 语义/布局要点 |
|---|---|---|
| `Longitude`,`Latitude` | `int` | 网格坐标；`Position` 为 `WorldPosition` 值类型 |
| `Alpha`,`Beta` | `float` | 纬度角 `lat/Height*π`、经度角 `lon/Width*2π`，供球面噪声 |
| `Area`,`Width`,`Height`,`MaxAreaPercent` | `float` | `area = height*width`；`MaxAreaPercent = Area/MaxArea`（赤道=1） |
| `BaseAltitudeValue`,`BaseRainfallValue`,`BaseTemperatureValue` | `float` | 生成时的 [0,1] 原始值，用于重算与读档重建 |
| `BaseRainfallOffset`,`BaseTemperatureOffset` | `float` | 画笔/编辑器偏移累积 |
| `OriginalAltitude`,`Altitude`,`Rainfall`,`Temperature`,`OriginalTemperature` | `float` | 当前值与“未被流域/侵蚀修改前”的原值双份保存 |
| `_waterAccumulation`（`WaterAccumulation` 属性） | `float` | 累计水量，setter 夹到 `Biome.MaxBiomeFlowingWater`；`FlowingWater = WaterAccumulation - Rainfall`（`TerrainCell.cs:119-144`） |
| `FeedingCells` | `Dictionary<TerrainCell, RiverBuffers>` | 上游格→本格的水/温输送，`RiverBuffers{DrainageTransfer, TemperatureTransfer, DirectionFactor}` |
| `RiverId`,`RiverLength`,`DrainageDone` | `int/float/bool` | 河网归属与流域 BFS 状态 |
| `Survivability`,`ForagingCapacity`,`BaseAccessibility`,`BaseArability`,`Hilliness`,`Arability`,`Accessibility`,`FarmlandPercentage` | `float` | 由 biome 汇总与模拟（农耕）派生 |
| `PresentBiomeIds` | `List<string>` | 与 `BiomePresences`/`BiomeAbsPresences` 并列的下标对齐列表（并行数组风格） |
| `PresentLayerIds`,`LayerData` | `List<string>/List<CellLayerData>` | 图层值 + 偏移 |
| `Group` | `CellGroup` | 该格人口组（0/1 个） |
| `Region`,`EncompassingTerritory`,`TerritoryToAddTo` | `Region/Territory` | 所属区域/领土 |
| `PolityProminences` | `List<PolityProminence>` | 用于占用估计的缓存列表，可 `TryResetGroupPolityProminenceList` 同步 |
| `Neighbors`/`NonDiagonalNeighbors`/`NeighborList`/`DirectionList`/`NeighborDistances` | `Dictionary<Direction,TerrainCell>`, `List<...>` | 8 邻接 + 4 邻接，重复存储以提速 |
| `RainfallDependentCells` | `List<TerrainCell>` | 依赖本格海拔的“下风”格集合，编辑时反算 |
| `CrossingRoutes` | `List<Route>` | 路径显示 |

容器选型观察：热路径（邻接遍历、biome 遍历）用 `List`/并行 `List` 而非 `Dictionary` 以省哈希；冷路径（按 biomeId 查 presence）用私有 `_biomePresences` 字典（`TerrainCell.cs:236-237`、`GetBiomePresence`）。`NeighborhoodWaterBiomePresence` 用可空缓存 `_neighborhoodWaterBiomePresence` 懒算并缓存（`:180-197`）。

### 6.2 `CellGroup`（文明代理，约 80,000 个潜在，实际有人的格数）

| 字段 | 类型 | 说明 | 锚点 |
|---|---|---|---|
| `Id` | `Identifier`（来自 `Identifiable`） | 字符串 `InitDate:D19`，由 `Cell.GenerateInitId()` 派生 | `CellGroup.cs:317-338`、`Identifiable.cs:68-71` |
| `ExactPopulation` / `PreviousExactPopulation` | `float` | 连续人口；`Population` 为 `(int)` 截断并检测负数 | `CellGroup.cs:48-52`、`:254-277` |
| `OptimalPopulation` | `int` | 上次 `SetupForNextUpdate` 算出的承载量 | `:65`、`:1121` |
| `LastUpdateDate`,`NextUpdateDate`,`UpdateEventSpawnDate` | `long` | 事件调度元数据 | `:57-62` |
| `Longitude`,`Latitude` | `int` | 位置（XML 属性） | `:67-70` |
| `Cell` | `TerrainCell` | 所在格（`[XmlIgnore]`，读档重建） | `:166-167` |
| `Culture` | `CellCulture` | 本格文化 | `:122` |
| `_polityProminences` | `Dictionary<Identifier, PolityProminence>` | 各政体在本格的占比；序列化时转 `PolityProminences` 列表并重排以保证顺序 | `:227-228`、`:3520-3546` |
| `TotalPolityProminenceValueFloat` | `float` | 所有政体占比之和（≤1）；UB 占比 = `1 - 该值` | `:75-76`、`:152`、`:2835-2838` |
| `HighestPolityProminence` | `PolityProminence` | 最强影响政体（语言切换、UI 用） | `:218` |
| `FactionCores` / `FactionCoreIds` | `Dictionary<Identifier,Faction>` / `List<Identifier>` | 以本格为核心格的派系（可多个） | `:126`、`:155`、`:154-171` |
| `Neighbors` | `Dictionary<Direction, CellGroup>` | 相邻有人格组（仅当邻格有 Group） | `:191`、`:386-430` |
| `MigrationTagged`,`HasMigrationEvent`,`MigrationTarget*`,`MigrationProminencePercent` | 标量 | 迁徙状态持久化 | `:45-93` |
| `SeaTravelFactor`,`SeaMigrationRoute` | `float`,`Route` | 海运能力与航线 | `:73`、`:118`、`:1242-1318` |
| `LastPopulationMigration` | `MigratingPopulationSnapshot` | 最近一次迁入快照（UI） | `:130` |
| `_flags`,`_properties`,`_propertiesToAquire/_propertiesToLose` | `HashSet<string>` | Mod 标记（如 `can_form_tribe`）与属性（双缓冲增删） | `:243-247`、`:1011-1025` |
| `_deferredEffects` | `List<Effect>` | 延迟效果 | `:241` |
| `_polityPromDeltas`,`_unorgBandsPromDelta` | `Dictionary<Polity,float>`,`float` | 本轮 prominence delta 累加器 | `:250-252`、`:2844-2901` |

每帧的 `SetupForNextUpdate()`（`:1112-1171`）把 group 的 `UpdateEvent` 重置/新建为 `UpdateCellGroupEvent(this, NextUpdateDate)` 并插回事件树，同时 `Manager.AddUpdatedCell(Cell, CellUpdateType.Group, CellUpdateSubType.PopulationAndCulture)` 标记 UI 脏格。

### 6.3 `Polity` / `Tribe` / `Faction` / `PolityProminence`

- `Polity`（`Polity.cs:13-175`）核心：`Info`（`PolityInfo`：`Id/Name/TypeStr/FormationDate`）、`CoreGroup/CoreGroupId`、`CoreRegions`（`HashSet<Region>`）、`Groups`（`Dictionary<Identifier,CellGroup>`）、`ProminenceClusters`（`List<PolityProminenceCluster>`）、`FactionIds`（存盘）/`_factions`（`Dictionary<Identifier,Faction>`）、`Culture`(`PolityCulture`)、`Territory`、`DominantFaction`、`_contacts`（`Dictionary<Identifier,PolityContact>`）。`TotalAdministrativeCost_Internal`、`TotalPopulation_Internal`、`ProminenceArea_Internal`、`CoreRegionSaturation_Internal` 是普查缓存，带 `[XmlAttribute]` 短名。
- `Faction`（`Faction.cs:16-180`）：`Info`、`Polity`、`CoreGroup`、`InfluenceInternal`（`Influence` setter 会 `World.AddPolityToUpdate(Polity)`，`:48-67`）、`Relationships`（`List<FactionRelationship>` 存盘；运行时 `_relationships` 字典）、`EventDataList`（存盘）/`_events`（`Dictionary<long,FactionEvent>` 按 TypeId 索引）、`NeighborFactions/NeighborPolities`（由 prominence 邻接动态维护，`:1072-1140`）、`_currentLeader`（`DatedValue<Agent>`，按世界日期懒更新，`DatedValue.cs:10-40`）、`_administrativeLoad`（`DatedValue<float>`）。
- `PolityProminence`：`Value`、`FactionCoreDistance`、`PolityCoreDistance`、`ClosestFactionId`、`PolityId`、`Group`；`AdministrativeCost` 属性带 `_adminCostUpdateNeeded` 懒重算（`PolityProminence.cs:71-82`）；`NeighborProminences` 为 `HashSet<PolityProminence>`。XML 属性全为短名（`V/FCT/PD/P/CFId/PId`），是为了压缩存档体积 `[推断]`。

### 6.4 `Culture` 家族与发现/知识/技能

- `Culture`：`Preferences/Activities/Skills/Knowledges` 四个 `List<>` 为序列化视图，`_preferences/_activities/_skills/_knowledges` 四个 `Dictionary<string, T>` 为运行时索引（`Culture.cs:21-38`）；`DiscoveryIds` + `[XmlIgnore] Discoveries` 字典。`CellCulture` 额外有 `_preferencesToAcquire/_activitiesToPerform/_skillsToLearn/_knowledgesToLearn/_discoveriesToFind/_knowledgeLimits` 等待提交字典（`CellCulture.cs:14-27`）。
- 每个属性都有 `Value`/`_newValue` 双字段：`Update()` 算 `_newValue`，`PostUpdate()` 把 `_newValue` clamp 后写回 `Value`（`CellCulturalPreference.cs:22-24`、`:127-130`；`CellCulturalSkill.cs:220-...`；`CellCulturalKnowledge.cs`）。这保证同一轮内所有读取看到一致旧值，Step2 统一提交——与 prominence delta 机制同理，是确定性与可比较的基石。
- `Knowledge` 静态类（`Knowledge.cs`）是“知识类型元数据”的新占位（`TODO: This class should replace CellCulturalKnowledge when knowledge modding is in`，`Knowledge.cs:8`），当前 `CellCulturalKnowledge.CreateCellInstance` 只硬编码三种知识并 `throw` 未知 id（`CellCulturalKnowledge.cs:83-110`）。

### 6.5 ID 体系与确定性 RNG（可重放的关键）

- `Identifiable`：`InitDate`(long) + `_idSuffix`(long)，`ToString() = InitDate:D1 + ":" + _idSuffix:D19`（`Identifiable.cs:68-71`）；`Identifier` 值对象带 `Equals/CompareTo/GetHashCode` 与到 `string` 的隐式转换（`Identifier.cs:1-80`）。ID 由 `InitDate`（创建的世界日期）+ 位置派生后缀组成，所以同一天同一格上创建的实体天然几乎不碰撞。
- **不使用全局 `UnityEngine.Random` 做模拟**（除生成阶段的 `GenerateContinents`/`GenerateRandomOffsetVector` 通过 `Manager.EnqueueTask` 在主线程跑 `Random` 并按 `Seed` 初始化，`World.cs:473-477`、`:560-564`），而使用“格子局部哈希 RNG”：`TerrainCell.GetLocalRandomInt(date, queryOffset, maxValue)`（`TerrainCell.cs:960-977`）：

```csharp
int dateFactor = unchecked((int)((date % 256) + (date % 7843)));
int x = ProtectedAbs(World.Seed + Longitude + queryOffset);
int y = ProtectedAbs(World.Seed + Latitude + queryOffset);
int z = ProtectedAbs(World.Seed + dateFactor + queryOffset);
int value = PerlinNoise.GetPermutationValue(x, y, z) % maxValue;   // MaxPermutationValue 上界
```

- `RngOffsets`（`RngOffsets.cs:1-55`）给每类随机调用分配互不重叠的 offset 常量（`CELL_GROUP_CONSIDER_LAND_MIGRATION_CHANCE=1` … `TRIBE_FORMATION_EVENT_CALCULATE_TRIGGER_DATE=900003`、`PREFERENCE_UPDATE=10000`、`KNOWLEDGE_UPDATE_VALUE_INTERNAL=20200`、`AGENT_GENERATE_NAME=91000` 等），各实体会再加 `GetHashCode()`/`RngOffset`（如 `CellCulturalPreference` 加 `RngOffsets.PREFERENCE_UPDATE + RngOffset`，`CellCulturalPreference.cs:80`；`Clan` 用 `RngOffsets.CLAN_LEADER_GEN_OFFSET`，`Clan.cs:186`）。由此 **同一格、同一日期、同一调用点得到同一随机数，与遍历顺序无关**，这是 SaveLoad 确定性测试的基础（`Assets/Scripts/Tests/SaveLoadTest.cs`）。代价是任何改变调用点/offset/迭代顺序的重构都会改变历史，需要配回归测试。
- `PerlinNoise.GetPermutationValue` 的哈希是 Perlin 排列表查表（`Assets/Tools/Scripts/PerlinNoise.cs`）；`MaxPermutationValue` 是 `GetLocalRandomFloat` 的分母（`TerrainCell.cs:981-990`）。

### 6.6 内存/容器汇总

- 全仓库没有 ECS、SoA 或非托管数组；`TerrainCell` 是约 80,000 个引用对象，每个含十几个 `List`/`Dictionary` 字段（空列表也会分配），内存开销偏大但 32MB 仓库与桌面端可承受 `[推断]`。
- 事件队列用自写 `BinaryTree<long, WorldEvent>`（非 `SortedDictionary`），因为需要 `FindLeftmost/RemoveLeftmost` 带校验副作用的惰性清理与 `GetValues(filter, effect, removeMarked)` 的序列化过滤（`BinaryTree.cs:161-365`、`World.cs:613-621`）。
- 流域用 `BinaryHeap<TerrainCell>(TerrainCell.CompareOriginalAltitude, 500000)`（`World.cs:4142-4143`），`GetChannelledAltitude` 用 `BinaryHeap<CellDepth>`（`:3867-3868`）。
- 脏集合：`Manager.UpdatedCells/TerrainUpdatedCells/HighlightedCells` 为 `HashSet<TerrainCell>`（`Manager.cs:201-203`），`World._groupsToUpdate` 等为 `HashSet`（`World.cs:302-329`），`Queue` 用于消息与待决策（`World.cs:335-347`）。
## 7. 架构范式与解耦机制

### 7.1 范式画像：OOP 继承树 + 事件驱动 + 数据驱动 Mod + 自研表达式 DSL

本项目**不是** ECS、不是 Actor 框架、也没有使用任何 DI 容器；它的主体是经典 OOP 继承（`Culture`/`Polity`/`Faction`/`WorldEvent`/`Entity`/`Region`/`MigratingPopulation` 六个抽象基类，见 `Culture.cs:10`、`Polity.cs:14`、`Faction.cs:12`、`WorldEvent.cs:10`、`Region.cs:7`、`MigratingPopulation.cs:6`），配合三样“解耦装置”：

1. **事件驱动调度**（见第 2 章）：所有随时间发生的事都表示成 `WorldEvent` 子类并排入 `BinaryTree<long, WorldEvent>`（`World.cs:290`、`:1701-1718`）。多态序列化通过 `[XmlArrayItem(Type = typeof(UpdateCellGroupEvent)), ...]` 显式列出 6 种可存盘事件类型（`World.cs:143-148`）。
2. **数据驱动内容**：0.3.4 决策、事件、发现、行动、生物群系、要素、区域属性、偏好全在 `Mods/Base/*.json` 中，C# 只负责加载与执行。`Manager.LoadMod034()`（`Manager.cs:5274-5294`）按 11 个固定子目录顺序调用各类 Loader；`LoadMod033()`（`:5296-5311`）为 0.3.3 旧 Mod 保留 6 个目录。
3. **表达式 DSL**：`Context` 持有“可被表达式引用的实体字典” `_entities`（`Context.cs:69`），`Entity` 子类（`FactionEntity`、`GroupEntity`、`FactionEntity` 的属性实体如 `Attribute Entities`、`Utility Entities`）把游戏对象属性映射为 `IValueExpression`/`IEffectExpression`；`ExpressionBuilder`（`ExpressionBuilder.cs:6-8`）解析字符串并构建表达式树；规则正则集中在 `ModParseUtility`（`ModParseUtility.cs:1-120`），例如布尔/数值 token 正则 `OperatorRegexPart = @"\|\||&&|([\!\+\-\*\/\<\>\=]=?)"`（`ModParseUtility.cs:14`），`''...''` 多词文本与 `<<expr>>` 插值（`:30-75`）。

**范式占比估算** `[归纳]`：OOP 状态容器 ~55%，事件/消息/钩子 ~20%，数据驱动 Mod 加载 ~15%，表达式 DSL ~10%。没有多线程并行模拟，因此不需要锁与任务图。

### 7.2 事件生成器的“静态注册表 + 按需挂接”避免每帧全量轮询

`CellGroup`、`Faction`、`Polity` 各自持有一组静态事件钩子列表：

```csharp
// CellGroup.cs:35-43
public static List<IWorldEventGenerator> OnSpawnEventGenerators;
public static List<IWorldEventGenerator> OnCoreHighestProminenceChangeEventGenerators;
public static List<IWorldEventGenerator> OnPolityCountChangeEventGenerators;
public static List<IWorldEventGenerator> OnCoreCountChangeEventGenerators;
public static Dictionary<string, List<IWorldEventGenerator>> OnKnowledgeLevelFallsBelowEventGenerators;
public static Dictionary<string, List<IWorldEventGenerator>> OnKnowledgeLevelRaisesAboveEventGenerators;
public static Dictionary<string, List<IWorldEventGenerator>> OnGainedDiscoveryEventGenerators;
public static HashSet<CellGroupEventGenerator> EventGeneratorsThatNeedCleanup;
```

`Faction`（`Faction.cs:22-29`）、`Polity`（`Polity.cs:22-23`）同构。`EventGenerator.Initialize()`（`EventGenerator.cs:136-219`）根据 JSON 的 `assignOn` 把生成器自己塞进对应静态列表；`Manager.LoadMods()` 开头会统一 `Reset`（`Manager.cs:5174-5205`）。运行期状态变化时（如 `CellGroup.AddFactionCore` → `World.AddGroupWithCoreCountChange` → `PostUpdateGroups_AfterPolityUpdates` 里调 `group.OnCoreCountChange()`，`World.cs:1135-1140`、`CellGroup.cs:3230`），钩子把生成器加入该实体的 `_generatorsToTestAssignmentFor`，由 `TryAssignEvents()` 一次性测试（`CellGroup.cs:671-685`、`World.cs:1178-1186`、`:1618-1625`）。这样 **每个事件只在“相关状态变化”时才被测试一次**，而不是每次世界更新遍历全部 Mod 规则——这是内容可无限膨胀而不拖慢模拟的关键 `[归纳]`。

### 7.3 数据驱动如何“反编译”历史决策

`Mods/Base/Events/decisionEvents.json` 中的每个事件等价于一段历史规则：`assignOn`（何时评估）→ `assignmentConditions`（是否可挂到目标上）→ `properties`（派生量，等价于局部变量）→ `triggerConditions`（到期时再校验）→ `timeToTrigger`（延迟天数表达式，常带 `random(...)`）→ `effects`（触发一个 `ModDecision`）。例如 `clan_decide_performing_influence_demand`：

```json
"properties": [
  { "id": "chance_of_making_demand", "value": "normalize(target.administrative_load, min_admin_load, max_admin_load)" }
],
"timeToTrigger": "36500 + random(2920000 * (1 - saturation(target.administrative_load, 80000)) * target_authority)",
"effects": [ "target.trigger_decision(clan_decide_performing_influence_demand, dominant_faction, chance_of_making_demand)" ]
```

（`Mods/Base/Events/decisionEvents.json`，`clan_decide_performing_influence_demand` 条目）。而 `Mods/Base/Decisions/clan_migration.json` 演示了“同一决策给玩家和 AI 不同选项”的写法：选项 `randomly_move_core` 标 `"allowedGuide": "simulation"`，`select_new_core` 标 `"allowedGuide": "player"` 并含 `valid_groups.request_selection(gs_description)`（玩家在 UI 选目标），`persist` 两边都可选。加载器 `DecisionLoader` 把 `allowedGuide` 映射到 `GuideType.{Player,Simulation,All}`（`DecisionLoader.cs:174-191`），`ModDecision.AutoEvaluate` 只对 `AllowedGuide != GuideType.Player` 的选项算权重（`ModDecision.cs:210`），玩家对话框则由 `ModDecisionDialogPanelScript` 展示 `RequestModDecisionResolution` 的决策（`GuiManagerScript.cs:2690-2714`）。**AI 与玩家的“智能”因此共享同一份内容定义，只是选项过滤与选择方式不同**——这是非常值得抄的设计。

### 7.4 多版本 Mod 兼容的“双栈”策略及其债务

项目用“并存两套加载/执行体系”处理 0.3.3 → 0.3.4 的格式变更：

- `Mods/Base_033/` 保留大量旧版 JSON 和 12 个 txt 版 Mod 指南（`Biome_modding_guide.txt`、`conditions_guide.txt`、`effects_guide.txt`、`factors_guide.txt`、`language_structures_modding_guide.txt` 等），而 `Mods/Base/` 是新格式。
- 代码里 `WorldEngine/Modding033/`（19 个 Condition、13 个 Effect、14 个 Factor 类）与 `WorldEngine/Modding/` 并存；`Discovery033` 与 `Discovery` 并存（`Discovery.cs:23-31` 在 0.3.4 发现加载时若发现同名 id 已由 0.3.3 定义会打警告并让旧版“在游戏中被忽略”；`Discovery033.cs:107-125` 相反方向也打警告）。
- `Manager.LoadMod` 通过 `ModVersionReader.GetLoaderVersion(path)` 检查 `version.json` 的 `loader_version` 是否以 `0.3.3`/`0.3.4` 开头，否则抛 `Unsupported mod version`（`Manager.cs:5256-5272`）；无 `version.json` 时按 0.3.3 处理（`Modding Guide/modding_guide.md` 顶部说明）。`Mods/Base/version.json` 内容为 `{"version":"0.1","loader_version":"0.3.4"}`。
- 代价：同一概念双份实现（两个 Discovery、两套表达式/条件/效果），`World.GetDiscovery` 需先查新后查旧（`World.cs:2516-2529`）；这是升级期临时兼容层，若长期保留会成为维护负担 `[推断]`。

### 7.5 避免“系统爆炸”的具体手段

- **用“钩子 + 事件 + 决策”替代硬编码流程**：`Tribe.UpdateInternal()` 是空实现（`Tribe.cs:128-130`），部落的形成/分裂/迁徙/扩张全部由 `Mods/Base` 的 8 个决策 JSON 和 8 个事件 JSON 驱动：`clan_split` / `clan_migration` / `clan_collapse` / `clan_tribe_joining` / `split_tribe` / `tribe_region_expand` / `influence_demand` / `neighbor_clan_relationship_fostering`（`Mods/Base/Decisions/` 目录）。
- **双缓冲提交**：文化属性 `_newValue → Value`（`CellCulturalPreference.cs:78-102`、`:127-130`）、prominence `_polityPromDeltas → NormalizeProminenceValues`（`CellGroup.cs:3094-3124`）、属性增删 `_propertiesToAquire/_propertiesToLose`（`CellGroup.cs:1011-1025`）、文化待提交字典 `_preferencesToAcquire` 等（`CellCulture.cs:714-730`）。统一模式是“本轮只写草稿，Step2 统一提交”，消除顺序依赖。
- **延迟效果**：`CellGroup.AddDeferredEffect`（`CellGroup.cs:666-669`），在 `World.Update` 的固定阶段统一 `Apply(this)`（`CellGroup.cs:1001-1009`）。`Discovery033.OnGain` 中 `effect.IsDeferred()` 会走 `effect.Defer(group)`（`Discovery033.cs:252-284`）。
- **用 `DatedValue<T>` 做按日期懒计算**：`Faction._currentLeader`、`_administrativeLoad` 用 `DatedValue<T>`，只有世界日期前进后首次访问才重算（`DatedValue.cs:10-40`、`Faction.cs:145-152`）。这是“读时计算”替代“事件驱动刷新”的轻量缓存。
- **静态门面隔离表现层**：2D/3D 脚本只调用 `Manager.*` 与只读 `World` 公开查询/状态标志，不直接改模拟内部集合 `[归纳]`；模拟层不引用任何 UI 脚本类型（`WorldEngine` 中无 `using` 到 `2D` 命名空间，命名空间为全局 `[归纳]`）。

## 8. 性能优化、并发与 GPU

### 8.1 模拟是单线程的，并行只用于 IO/生成

- 模拟循环在 Unity 主线程执行（`GuiManagerScript.cs:685-760` 位于 `Update()`）。`Manager.UpdateMainThreadReference()` 在启动时记录 `MainThread`（`Manager.cs:407-410`）。
- `ThreadPool.QueueUserWorkItem` 只出现在五个异步入口：`ExportMapTextureToFileAsync`（`Manager.cs:1087`）、`GenerateNewWorldAsync`（`:1424`）、`RegenerateWorldAsync`（`:1487`）、`SaveWorldAsync`（`:1563`）、`LoadWorldAsync`（`:1692`）。每个入口都 `SimulationRunning = false; PerformingAsyncTask = true;`，在后台线程执行重活，异常通过 `EnqueueTaskAndWait(() => { throw ...; })` 抛回主线程（如 `:1430-1436`、`:1568-1575`），结束后 `PerformingAsyncTask = false; SimulationRunning = true;`。
- **线程桥 `ManagerTask`**（`ManagerTask.cs`）：`EnqueueTask<T>` 在构造时就 `IsRunning = true`；若当前就是 `MainThread` 则立即 `task.Execute()`，否则入 `_taskQueue`（`Manager.cs:914-931`）；后台线程需要 Unity API（`Random`、`Texture2D`、`EncodeToPNG`、`LoadImage`…）时 `EnqueueTaskAndWait` 让主线程执行并自旋等待 `Result`（`ManagerTask.cs:42-58`，`Thread.Sleep(100)`）。主线程每帧 `Manager.ExecuteTasks(100)`（`GuiManagerScript.cs:610`、`Manager.cs:889-912`）消费队列，最多 100 个任务。例如 `World.StartInitialization` 在后台线程里用 `EnqueueTaskAndWait(() => { Random.InitState(Seed); return true; })` 把 `UnityEngine.Random` 的初始化放回主线程（`World.cs:560-564`）。`LoadTexture`/`CreateSprite` 也有同样的主线程分派（`Manager.cs:5108-5118`、`:5136-5147`）。
- **后果**：没有数据竞争，不需要锁模拟状态；代价是模拟本身无法多核扩展 `[归纳]`。对于 80k 格、事件稀疏的世界史模拟，单线程+事件稀疏已经够用，但对 WorldBox-like 的“每格实体+每帧渲染”场景需要另加并行（可借鉴其“随机性局部化→天然可并行”的思路）。

### 8.2 稀疏更新：自适应 update span + 事件队列 + 抽样

- 每个 CellGroup 的更新跨度由 `CalculateNextUpdateDate` 在 5 年～~16 万年（`MaxUpdateSpan = GenerationSpan*8000`）之间自适应（见 §2.4）。事件队列是 `BinaryTree`，`EvaluateEventsToHappen` 每次只处理“当前日期的最早事件”或直接跳到下一个事件日期，空闲时 `Update` 返回的 `dateSpan` 很大、`while` 循环次数很少。这是与“每帧遍历 80,000 格”完全不同的成本模型。
- 政体更新也做概率抽样：非核心组调用 `SetPolityUpdate(pi, forceUpdate=false)` 时，`chanceFactor = 1/groupCount`，用 `Cell.GetNextLocalRandomFloat(CELL_GROUP_SET_POLITY_UPDATE + polity.GetHashCode())` 决定是否把政体加入本轮 `_politiesToUpdate`（`CellGroup.cs:1843-1884`）；核心组保证更新（`:1837-1841`）。`Polity.GetRandomGroup` 在 `ProminenceClusters` 里先选 cluster 再选 prominence（`Polity.cs:1398-1445`），把 O(N) 随机选 group 变成 O(clusters) 的近似，但引入权重偏差 `[推断]`。
- 注释自白：`GetRandomWeightedGroup` 开头写 “Instead of this cumbersome sampling mechanism, create a sample list for each polity that adds/removes groups that update or have been selected by this method”（`Polity.cs:1449-1450`），作者知道抽样麻烦但未重构。

### 8.3 增量渲染：脏格集合 + 可观察类型过滤 + 逐像素写入

- 模拟侧只登记“变化的格”与“变化类型/子类型”：`Manager.AddUpdatedCell(cell, CellUpdateType, CellUpdateSubType)`（`Manager.cs:1175-1191`）。`ValidUpdateTypeAndSubtype` 先比较当前叠加层要求的 `_observableUpdateTypes/_observableUpdateSubTypes`（由 `SetPlanetOverlay` 时设置，`Manager.cs:1741-1860`），不关心的更新直接丢弃；`CellUpdateType` 有 `Cell|Group|Region|Territory|Route|Cluster|Language`、`CellUpdateSubType` 有 `Culture|Population|Terrain|Relationship|Membership|Core|CoreDistance`（`TerrainCell.cs:19-49`）。
- 渲染侧 `Manager.UpdateTextures()`（`Manager.cs:2624-2661`）只遍历 `TerrainUpdatedCells`、`UpdatedCells`、`_lastUpdatedCells`、`HighlightedCells` 更新 `Color32[]` 缓冲（`UpdateMapTextureColors`、`UpdateMapOverlayTextureColors`、`UpdateMapActivityTextureColors`，`:2676-2739`），再一次性 `SetPixels32` + `Apply` 四张纹理（`:2640-2656`）。贴图分辨率是格的 4 倍：`PixelToCellRatio = 4`（`Manager.cs:221`），`new Texture2D(sizeX * r, sizeY * r, TextureFormat.ARGB32, false)`（`:3048`、`:3114`）→ 1600×800 = 128 万像素，每格对应 4×4 像素块。
- 全量生成在 `GenerateMapTextureFromWorld`（`:3121`）/`GenerateTextureColorsFromWorld`（`:3081-3120`）里逐格调委托 `GenerateColorFromTerrainCellDelegate` 填色；叠加层切换/载入/编辑时才全量重算。`ResetUpdatedAndHighlightedCells()` 在 `UpdateTextures` 末尾清空脏集合（`:2658`）。
- 双缓冲的高亮/指针叠加纹理（`PointerOverlayTexture`）单独维护，`UpdatePointerOverlayTextures()`（`:2245`）在编辑器模式下每帧跑（`GuiManagerScript.cs:773-777`）。

### 8.4 生成管线与编辑器的局部重算

- 地形生成按列循环并每列汇报进度（`ProgressCastMethod`），既支持异步进度条也让 UI 不冻结（后台线程跑）。
- 编辑器改一格不会全图重算：`ModifyCellAltitude` 把格加入 `_cellsToRegen`/`_cellsToInit`，同时把 `RainfallDependentCells` 与邻居加入重算集合（`World.cs:2947-2990`）；`FinishTerrainGenerationForModifiedCells()` 只对这些格重算温度/降雨/起伏/图层/biome/可耕性并重置流域（`World.cs:3120-3154`）；`SetTerrainCellAlterationAndFinishRegenCell` 做单格重算 + 邻格脏标记（`:746-765`）。`AddToDrainageRegen` + `_drainageEvalHeap` 支持局部流域重算（`:3072-3118`、`:2996-3056`），但 `PerformTerrainAlterationDrainageRegen` 注释标着 “TODO: unused function. Make it work or remove”（`:2992-2995`）；`Manager.cs:2422` 也有 “TODO: Figure out how to make drainage regen work”——**局部流域重算尚未真正接线**，这是性能与正确性上的已知半成品。
- 哈希密集的邻域查询有缓存：`TerrainCell.NeighborhoodWaterBiomePresence` 懒缓存（`TerrainCell.cs:180-197`），`Region` 的 `_biomePresences` 缓存（`Region.cs:92`），`World._cellsToRegen` 等静态 `HashSet` 复用（`World.cs:393-405`）。

### 8.5 GPU 与着色器

- 仓库 `Assets/Shaders/` 共 8 个 `.shader` 与 1 个 `NewComputeShader.compute`；着色器主要是 `Alpha-Diffuse`、`Normal-Diffuse[-Greyscale]`、`Alpha-Drainage`/`Sprites-Drainage`（用于流域叠加层的流动动画）与 `Sprites-Greyscale[-Test|-Animated]`。`MapScript.RefreshTexture()` 在 `PlanetOverlay.DrainageBasins` 且 `Manager.AnimationShadersEnabled` 时把 `DrainageMaterial` 和 `CurrentMapOverlayShaderInfoTexture`（河道长度信息纹理）赋给叠加层（`MapScript.cs:120-130`、`Manager.cs:1130-1133`）。没有 GPU 计算模拟；`NewComputeShader.compute` 未被 C# 引用（`grep` 未发现加载，`[推断]` 为实验残留）。
- 3D 球体视图由 `PlanetScript` 与 `OctahedronSphereCreator` 实现（八面体细分生成球面 UV 网格），`Manager.SetPlanetView`/`SetPlanetOverlay` 切换平面/球面与叠加层（`Manager.cs:1986-1990`、`:1939-1970`）。

### 8.6 性能相关的可观测手段

- `Profiler.BeginSample/EndSample` 标注关键段：`Evaluate Events`、`Find Leftmost`、`Event CanTrigger`、`Event Trigger`、`World Update`、`Perform Simulation`、`Generate Textures` 等（`World.cs:1358-1495`、`GuiManagerScript.cs:687-754`、`:781-818`）。
- DevMode（`DevMode.None/Basic/Advanced`，`Manager.cs:99-104`）下每秒统计 `EventsTriggered/EventsEvaluated` 与按事件类型细分的 `EventEvalStatsPerType`（`World.cs:1282-1342`、`GuiManagerScript.cs:567-607`）、`LastMapUpdateCount/LastPixelUpdateCount/LastDevModeDateSpan`（`GuiManagerScript.cs:587-601`）。这些统计在 `InfoPanelScript` 显示。
- 自动化性能护栏：`SaveLoadTest` 用 `MaxIterationsPerUpdate = 500`、`MaxTimePerUpdate = 0.1f` 控制测试步进（`Tests/SaveLoadTest.cs:31-34`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式：整棵对象图 → XML（`XmlSerializer`），属性名压缩

- 保存：`Manager.SaveWorld(path)` 先调 `_currentWorld.Synchronize()`，再用 `new XmlSerializer(typeof(World), _manager.AttributeOverrides).Serialize(stream, world)`（`Manager.cs:1537-1547`）。`AttributeOverrides` 由 `GenerateAttributeOverrides()` 生成，当前实现是空的 `new XmlAttributeOverrides()`（`Manager.cs:5101-5106`）——预留但未配置任何覆盖。
- `Synchronize()`（`World.cs:618-723`）做“运行时容器 → 可序列化字段”的折叠：
  1. `_eventsToHappen.GetValues(FilterEventsToHappenNodeForSerialization, FilterEventsToHappenNodeEffect, true)` 取出未失效且 `!DoNotSerialize` 的事件到 `EventsToHappen` 列表，并记录 `SerializedEventCount`（`:620-621`、`:958-966`）；`DoNotSerialize` 的事件（如 `UpdateCellGroupEvent`、`MigratePopulationEvent`、`TribeFormationEvent` 的构造器都设 `DoNotSerialize = true`，见 `UpdateCellGroupEvent.cs:16`、`MigratePopulationEvent.cs:92`、`TribeFormationEvent.cs:13`）**不直接存盘**，而是由 `CellGroup` 的持久字段在 `CellGroup.FinalizeLoad()` 中重新构造（`CellGroup.cs:3665-3696`）。
  2. `CellGroups = new List<CellGroup>(_cellGroups.Values)` 并逐个 `Synchronize()`（`:656-661`）；`MemorableAgents`、FactionInfo、PolityInfo、RegionInfo、Language 同理（`:663-688`）。
  3. 地形改动快照：`TerrainCellAlterationList.Clear()` 后遍历全图，`GetTerrainCellAlteration(cell)` 只收集 `cell.GetAlteration()` 非空的格（即被高度图/编辑器/模拟改过的格，`TerrainCell.Modified` 标志，`TerrainCell.cs:80`、`World.cs:690-701`、`:725-735`）。读档时 `StartInitialization` 先重算全图地形，再对 `TerrainCellAlterationList` 逐条 `SetTerrainCellAlteration` 覆盖（`:554-558`）。
  4. 语言/政体/派系/区域 Info 先转 `List` 再清空字典并 `Load*()` 重新装载，注释明言是为了“确保顺序与存档文件一致”（`World.cs:707-722`）。
- 读取：`Manager.LoadWorld(path)`（`Manager.cs:1599-1668`）：反序列化 `World` → 设置进度回调 → `SetActiveModPaths(world.ModPaths)`、`SetLayerSettings`、`TryLoadActiveMods()` → 恢复 `AltitudeScale/SeaLevelOffset/RiverStrength/RainfallOffset/TemperatureOffset` → `world.StartInitialization(..., justLoaded:true)` → `world.GenerateTerrain(GenerationType.TerrainNormal, null)`（用 `SkipIfLoaded` 保留 `Modified` 格）→ `world.FinishInitialization()` → `world.FinalizeLoad(start, end, cast)`。
- `FinalizeLoad` 分 8 段顺序（`World.cs:2350-2514`）：加载 Language → RegionInfo → PolityInfo → FactionInfo → 绑定 Info/World 引用 → 重建 `_cellGroups` → `Language.FinalizeLoad` → `RegionInfo.FinalizeLoad` → `PolityInfo.FinalizeLoad` → `FactionInfo.FinalizeLoad` → `CellGroup.FinalizeLoad` → 事件逐个 `FinalizeLoad` 并 `InsertEventToHappen` → 文化属性 Info 与发现。`CellGroup.FinalizeLoad`（`CellGroup.cs:3588-3700`）重建 `Cell`/`FactionCores`/`Neighbors`/`Culture`/`SeaMigrationRoute`/`HighestPolityProminence`，并重新生成 `UpdateEvent`、`PopulationMigrationEvent`、`TribeFormationEvent` 三类事件插回事件树（`:3665-3696`）。`LoadWorld` 末尾 `ForceWorldCleanup()` 做 `GC.Collect()+WaitForPendingFinalizers()`（`Manager.cs:1582-1588`）。
- **版本迁移**：`World` 里没有显式 `SaveVersion` 字段（`World.cs:26-175` 的属性清单中无），`ModPaths` 与 `LayerSettings` 随存档保存（`:137-139`）。兼容性依赖于“0.3.3/0.3.4 双栈 Mod 加载 + 读档重算地形 + 旧字段缺省” `[推断]`，没有逐版本迁移器。

### 9.2 确定性：局部 RNG + 显式排序 + SaveLoadTest

- 全部模拟随机性来自 `TerrainCell.GetLocalRandomInt`（`TerrainCell.cs:960-977`）的“种子+坐标+日期+offset”哈希（见 §6.5），且 `RngOffsets` 为每类调用分配独立 offset 区间（`RngOffsets.cs:1-55`）。`PerlinNoise.MaxPermutationValue = 16777216`（`Assets/Tools/Scripts/PerlinNoise.cs:6`），`GetNextLocalRandomFloat = GetNextLocalRandomInt(...) / 16777216f`（`TerrainCell.cs:979-984`）。
- 序列化顺序敏感处刻意固定：`CellGroup.NeighborGroups` 按 `Direction.North→Northwest` 固定顺序 yield（`CellGroup.cs:406-430`）；`CellGroup.Synchronize()` 把 `_polityProminences` 转 List 后清空再按 List 重载以保顺序（`:3520-3546`）；`World.Synchronize` 同样处理 `_languages/_regionInfos/_polityInfos/_factionInfos`（`World.cs:705-722`）。注释在 `CellGroup.cs:188-189` 写 “Not necessarily ordered, do not use during serialization or algorithms that have a dependency on consistent order”。
- `SaveLoadTest`（`Assets/Scripts/Tests/SaveLoadTest.cs:15-80`）是端到端确定性回归：Stage 枚举包含 `Generation → GenerationIterations → SavePrecheck → Save → SaveIterations → LoadPrecheck → Load → LoadIterations`（`:17-28`），并用 `WorldEventSnapshot`（`GetSnapshot`，`WorldEvent.cs:142-145`、`CellGroupEvent.cs:36-39`）比较存/读/继续模拟前后的事件列表与调试消息；统计 `AddMigratingPopulation/AddGroupToUpdate/GroupUpdate/GetNextLocalRandom` 调用次数做对照（`:71-80`）。这套测试针对的正是“重构不能改变历史走向”的约束。
- 调试辅助：`Manager.TracingData`（`GroupId/PolityId/FactionId/ClusterId/RegionId/Longitude/Latitude/Priority/LastSaveDate`，`Manager.cs:135-148`）配合 `RegisterDebugEvent`/`SaveLoadTest.DebugMessage` 大量散落在各 Update 中（如 `World.cs:1394-1408`、`CellGroup.cs:1796-1828`），均为 `#if DEBUG`。

### 9.3 Mod 数据格式与加载顺序

- `Mods/Base/` 目录即一个 0.3.4 Mod：`Biomes/biomes.json`、`Elements/elements.json`、`RegionAttributes/region_attributes.json`、`Discoveries/discoveries.json`、`Preferences/preferences.json`、`Decisions/*.json`（7 个文件）、`Events/decisionEvents.json` + `discoveryEvents.json`、`Actions/actions.json` + `Actions/Categories`、`Localization/en`、`version.json`。
- 加载顺序：`Manager.LoadMods(paths)`（`Manager.cs:5169-5226`）先 `Reset` 所有静态字典/列表 → 初始化内建活动/技能/知识（`CulturalActivity.InitializeActivities`、`CulturalSkill.InitializeBaseSkills`、`Knowledge.InitializeKnowledges`）→ 按排序后的 `ActiveModPaths` 逐个 `LoadMod`（`0.3.4` 走 `LoadMod034`：Layers → Biomes → Adjectives → RegionAttributes → Elements → Preferences → Discoveries → Events → ActionCategories → Actions → Decisions，11 类）→ `PreferenceGenerator.InitializePreferenceGenerators`、`Discovery033.InitializeDiscoveries`、`EventGenerator.InitializeGenerators`。
- 之后 `ActiveModPaths` 排序为 `Ordinal` 字母序（`Manager.cs:1361`），Mod 依赖靠目录名排序约定（`Modding Guide/modding_guide.md` 也说明按字母序加载）。
- JSON 解析用 `UnityEngine.JsonUtility.FromJson<T>`（如 `DecisionLoader.cs:69`），因此要求 Mod JSON 的字段名与 C# 加载器字段名严格一致（`DecisionLoader.cs:10-60` 的 `[Serializable]` 嵌套类）；表达式字符串在加载期被 `ExpressionBuilder` 编译成表达式树（`DecisionLoader.cs:120`、`:150`、`:171`），错误会在加载期抛出带“哪个文件第几个条目”的异常（`:78-89`、`:199-211`）。
- 内置动作/知识/技能/发现仍硬编码：活动为 `farming/foraging/fishing`（`CellCulturalActivity.cs:39-54`），知识为 `shipbuilding/agriculture/social_organization`（`CellCulturalKnowledge.cs:83-110`，未知 id 直接抛异常），技能基类在 `CulturalSkill.InitializeBaseSkills` 中注册（`Manager.cs:5203`）。代码 TODO 承认知识 Mod 化尚未完成（`Knowledge.cs:8`、`CellCulturalKnowledge.cs:25`）。这是 0.3.4 “完全数据驱动”口号的真实边界。

## 10. 表现层与交互/网络

### 10.1 渲染：平面 RawImage 贴图 + 3D 球体双视图

- 2D 地图是 4 个叠层 `RawImage`（`MapScript.cs:9-12`：`MapImage`、`MapOverlayImage`、`MapActivityImage`、`PointerOverlayImage`），纹理由 `Manager` 生成：`CurrentMapTexture`（地形/生物群系基图，4×4 像素/格）、`CurrentMapOverlayTexture`（叠加层如人口、政体、文化、流域等）、`CurrentMapActivityTexture`（路线/群体活动高亮）、`CurrentMapOverlayShaderInfoTexture`（流域动画用河长信息）。`MapScript.RefreshTexture()` 绑定纹理并按叠加层状态切换材质（`:107-132`）；缩放范围 `_minZoomFactor=0.1.._maxZoomFactor=1`，每次滚轮 `0.05`（`:26-28`）。
- 视图模式 `PlanetView { Elevation, Biomes, Coastlines }`（`Manager.cs:27-32`），叠加层 `PlanetOverlay` 有 40+ 枚举值（`:34-77`：Population、FarmlandDistribution、PopCulturalPreference/Activity/Skill/Knowledge/Discovery、PolityTerritory、FactionCoreDistance、PolityProminence、PolityContacts、PolityCoreRegions、PolityCultural*、PolityAdminCost、Temperature、Rainfall、DrainageBasins、Arability、Accessibility、Hilliness、BiomeTrait、Layer、Region、Language、PopChange、MigrationPressure、PolityMigrationPressure、UpdateSpan、Migration、PolityCluster、ClusterAdminCost…）。每个叠加层的着色在 `Manager.UpdateMapOverlayTextureColorsFromCell`/`CellShouldBeHighlighted` 等大 switch 中实现。
- 3D 球体：`PlanetScript`（相机跟随、球面显示）、`OctahedronSphereCreator`（程序化球面网格）；快捷键 `Shift-G` 在球体/平面投影间切换（`readme.md:31-42`）。README 还列出 `L` 切换光照、`R` 切换地球自转跟随、`V` 切换地图视图、`M/N` 切换叠加层等。
- 贴图生成细节：`GenerateTextureColorsFromWorld`（`Manager.cs:3081-3120`）按 `PixelToCellRatio` 为每格生成 `r×r` 像素块；`UpdateMapTextureColorsFromCell` 等只重写受影响格对应的 16 个像素（`:2857` 起 `int r = PixelToCellRatio`）。`_currentCellSlants`（`float?[,]`）缓存每格的地形着色“光照斜率”（`Manager.cs:371`），地形改动后 `ResetSlantsAround` 重算邻域（`:2367-2381`）。

### 10.2 交互与 UI 架构

- **`GuiManagerScript`**（4210 行，MonoBehaviour）是 UI 总线：持有所有面板引用（`ModDecisionDialogPanelScript`、`InfoPanelScript`、`EventPanelScript`、`MapEditorToolbarScript`、`ActionToolbarScript`、进度对话框等，`:104-140`），负责键盘快捷键（`ReadKeyboardInput`，与 `readme.md` 的键位表对应）、速度档位（`SetMaxSpeedLevel`/`SetMaxSpeedSelected`，`:2426-2482`）、自动存档（`MustSave` 检查 `AutoSaveMode` 下真实时间 600s 或游戏时间 `365,000,000` 天 ≈ 100 万年之一，`Manager.cs:180-182`、`GuiManagerScript.cs:26-91`）、事件消息、决策/效果/行动三套请求的解析循环（`TryResolvePendingDecisions` `:2654`、`TryResolvePendingEffects` `:2808`、`TryResolvePendingAction` `:2756`）、进度对话框（`ProgressUpdate` `:1457-1466`）。
- **信息面板** `InfoPanelScript`（1422 行）：按当前叠加层把“鼠标悬停/选中格”的全部状态格式化到 `Text`（`UpdateInfoPanel` `:20`，分派到 `AddCellDataToInfoPanel_Terrain/_Region/_FarmlandDistribution/_PopDensity/_Language/_UpdateSpan/_PolityProminence/_PolityContacts/_General/_PolityTerritory/_FactionSelection/_PolityClusters/_PolityCultural*/_PopCultural*/…`，`:121-1277`），是调试与“读世界”的主要窗口。
- **事件消息**：`EventPanelScript.AddEventMessage` 实例化 `EventMessagePanelPrefab` 到面板（`EventPanelScript.cs:11-25`）；`EventMessagePanelScript` 10 秒后以 `0.25` 速率淡出并销毁（`EventMessagePanelScript.cs:15-47`）；带有 `GotoButton` 可跳转到事件对应的政体核心格/格位置并切换叠加层（`GuiManagerScript.ShowEventMessage`，`:1394-1454`）。
- **Mod 决策对话框** `ModDecisionDialogPanelScript`：显示 `DescriptionSegments`（按条件显示不同描述文本）与 `Options`，玩家选择后执行 `DecisionOptionEffect.Result.Apply()`；`RequestModDecisionResolution` 记录当前速度档位、暂停模拟、等对话框关闭后恢复（`FinishResolvingDecision`，`GuiManagerScript.cs:2910-2927`）。
- **行动工具栏** `ActionToolbarScript`/`ActionPanelScript`/`ActionButtonScript`：把 `Mods/Base/Actions/actions.json` 的 `ModAction` 按 `category`（territory/diplomacy/…）列表化，玩家对 guided faction 执行；`ModAction.CanExecute()`（`ModAction.cs:145`）检查 `accessConditions`/`executeConditions`，`SetEffectsToResolve()` 把效果压入 `World._effectsToResolve`（`:205`），再走 `TryResolvePendingEffects` 的 `InputRequest` 机制（参数表达式里的 `request_selection(...)` 会产生 UI 选目标请求，`GuiManagerScript.cs:2823-2834`、`HandleInputRequest`）。
- **地图编辑器**：`MapEditorToolbarScript`、`BrushControlPanelScript`、`SeaLevelControlPanelScript`、`TempLevelControlPanelScript`、`RainLevelControlPanelScript`、`RiverLevelControlPanelScript`、`LayerLevelControlPanelScript`、`RegenControlPanelScript` 等（`Assets/Scripts/2D/MapEditor/`）。`Manager.ApplyEditorBrush()`（`Manager.cs:2262-2344`）按 `EditorBrushType { Altitude, Temperature, Rainfall, Layer, None }`（`Manager.cs:10-17`）分派到 `ApplyEditorBrush_Altitude/Temperature/Rainfall/Layer`，半径 1～25（`:176-177`）、强度系数 `BrushStrengthFactor_=0.04/0.5/0.25/0.25/0.25`（`:164-168`）、噪声半径 `BrushNoiseRadiusFactor=200`（`:170`）、支持 Flatten 模式（`ApplyEditorBrushFlatten*`）。编辑动作是 `EditorAction` 子类（`AlterationBrushAction`、`LayerBrushAction`、`RegenerateWorldAction`、`LayerRegenerateWorldAction`，`Assets/Scripts/2D/MapEditor/Actions/`），压在 `Manager._undoableEditorActions/_redoableEditorActions` 两个 `Stack`（`Manager.cs:343-344`），`UndoEditorAction()/RedoEditorAction()`（`:588-617`）弹出并重放，且支持 `BlockUndoAndRedo`（`:563-566`）避免生成过程中误触。`EditorAction` 用 `AddCellBeforeModification/AddCellAfterModification` 记录格状态前后差（`World.cs:2959`、`:3149-3150`）。
- **自动存档** `AutoSaveMenu` / `AutoSaveMode { Deactivate, OnRealWorldTime, OnGameTime, OnRealWorldOrGameTime, OnRealWorldAndGameTime }`（`Manager.cs:117-124`），默认关闭（`AutoSaveMode = AutoSaveMode.Deactivate`，`:180`）。
- **3D 球体相机**：`PlanetScript`（`Assets/Scripts/3D/PlanetScript.cs:72` 的 `Update` 处理相机与光照）。
- **网络/多人**：全仓库无网络同步/联网代码；`readme.md` 与代码均只体现单机离线。`com.unity.multiplayer.center` 仅是 Unity 默认包装清单（`Packages/manifest.json`），C# 未引用 `[归纳]`。确定性 RNG 理论上支持回放/录像，但项目只把它用于 SaveLoad 测试。

### 10.3 调试工具与测试

- `Manager.CurrentDevMode`（`DevMode.None/Basic/Advanced`，`Manager.cs:99-104`、`:245`）开启事件/像素统计；`GuiManagerScript` 每秒采样一次（`:567-607`）。
- `InfoPanelScript` 还可显示各叠加层数值；`EventPanelScript` 的调试输出在 `EventGenerator.OpenDebugOutput`/`Context.DebugLogEnabled`（`Context.cs:24-34`、`:156-170`），可在 Mod JSON 中给单个决策/事件加 `"enableDebugLog": true`（`Context.LoadedContext`，`Context.cs:44-51`）。
- 编辑器测试：`Assets/Editor/ModTest.cs`（1009 行）、`ModTest033.cs`、`Assets/Tools/Scripts/AutomatedTest.cs`、`Assets/Scripts/2D/TestRunnerScript.cs`、`Assets/Scripts/Tests/LanguageGenerationTest.cs`。`LanguageGenerationTest` 每个语言调用 `GenerateArticleProperties…` 全套生成并翻译 7 个例句，输出可读的语言报告（`LanguageGenerationTest.cs:11-120`），用于验证程序化语言学管线。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 适配代价用 ★（1 最低，5 最高）表示改动成本；每条给出机制、理由、落地要点、锚点。

### Must（强烈建议直接借鉴）

1. **事件驱动离散时间 + 日期跳跃（DES）**
   - 为什么：世界史模拟的时间尺度是“年～万年”，逐帧 tick 会把 99% 的算力浪费在无变化的格上；事件排程让模拟速度无需提高每帧工作量就能线性放大到 1000 年/秒。
   - 落地要点：`PriorityQueue<long, Event>`（C# 用自写 `BinaryTree` 或 .NET `PriorityQueue<long, WorldEvent>`）；事件必须带 `TriggerDate`、`SpawnDate`、`CanTrigger()`、`Trigger()`、`Cleanup()`；主循环 `while (nextEventDate <= targetDate)` 处理，空闲时 `now = min(nextEventDate, now + maxStep)`。
   - 锚点：`World.cs:290`、`:1271-1276`、`:1347-1496`、`:1498-1694`、`:1701-1718`；`WorldEvent.cs:10-211`。
   - 适配代价：★★★（需要把“持续过程”也离散化为事件或解析式，如人口用解析解）。
2. **每格人口聚合代理 `CellGroup` + 解析人口增长**
   - 为什么：不需要几十万个体也能表现迁徙/文化/政体；人口用 `OptimalPopulation` 的闭式增长/衰减，几乎零成本。
   - 落地要点：每格保存 `ExactPopulation(float)`、`OptimalPopulation(int)`、`Culture`、`Prominence[]`；`PopulationAfterTime(dt)` 用几何/指数闭式（`CellGroup.cs:2393-2476`）；`OptimalPopulation` 由 `EstimatePopulationCapacity(Culture)` 依据生物群系、可耕性、可达性、文化知识算出（`TerrainCell.cs:390-447`）。
   - 锚点：`CellGroup.cs:48-65`、`:1887-1890`、`:1121`；`TerrainCell.cs:390-451`。
   - 适配代价：★★（若要与个体层结合，可把 CellGroup 作为“统计层”，个体仅用于英雄/领袖，正如 `Agent` 的做法）。
3. **用“per-cell 影响力向量（prominence）”统一人口、政体、文化、领土**
   - 为什么：一格可能同时受多个政体影响，纯“格→国家”硬归属无法表达边疆、飞地、同化、迁徙异质人口；用 `PolityProminence{Value∈[0,1]}`，总和归一，未组织人群 = `1 - Σ`，领土 = `argmax closest faction` 的派生；语言/文化按 prominence 加权传播。这是本项目最核心、也最适合 WorldBox-like“国家疆域/文化图/语言图”的抽象。
   - 落地要点：`CellGroup._polityProminences: Dictionary<PolityId, Prominence>`；所有修改走 `AddPolityProminenceValueDelta`，Step2 统一 `NormalizeProminenceValues(total)`（六位小数舍入）；`Polity.GroupUpdateEffects` 按到核心距离驱动 target；`CellGroup.EvaluateAcculturation` 处理族群间“蚕食”；迁移时 `SplitFromSourceGroup` 同时迁移人口与 prominence 份额（`MigratingPopulation.cs:142-156`、`MigratingPolityPopulation.cs:86-139`）。
   - 锚点：`PolityProminence.cs:12-31`、`CellGroup.cs:2856-2901`、`:3052-3124`、`:3094-3124`、`Polity.cs:1347-1396`、`CellGroup.cs:1919-2006`、`MigratingPolityPopulation.cs:86-139`。
   - 适配代价：★★★★（需要重做领土/外交/文化系统的数据模型，但收益是额度统一）。
4. **局部确定性 RNG（位置+日期+功能偏移 hash）**
   - 为什么：全局 RNG 让结果依赖遍历顺序、无法增量重算、无法存档后复现、无法并行；把随机性绑定到（种子, 格, 日期, RngOffset）后，每个实体可独立重算、顺序无关、可确定性回归。
   - 落地要点：`hash(seed, lon, lat, date%256+date%7843, offset) % max`；用 `RngOffsets` 常量表禁止 offset 冲突；`RngOffsets.cs:1-55` 是现成模板；浮点 `value = int/MaxPermutationValue`。
   - 锚点：`TerrainCell.cs:960-991`、`RngOffsets.cs:1-55`、`PerlinNoise.cs:6`。
   - 适配代价：★（但要求重构所有 `Random.Range` 调用）。
5. **自适应更新周期（per-entity update span）**
   - 为什么：并非所有格/组都需要相同频率；人口稳定、压力小、边缘化的格可 1 万年更新一次，核心/动荡格 5 年一次。`CalculateNextUpdateDate` 给出可复用的公式与常量。
   - 落地要点：`span = clamp(base + ceil(Slowness * random^4 * min(migration, skillAdapt, knowledgeProgress) * populationFactor * prominenceFactor), minSpan, maxSpan)`；见 §2.4 与 `CellGroup.cs:2265-2391`。
   - 适配代价：★★★（需要对“时间跨度正确性”有测试心态，公式对模拟观感影响很大）。
6. **数据驱动决策/事件 + 表达式 DSL（内容与引擎分离）**
   - 为什么：历史事件的“条件/权重/效果/延迟/文本”全部是内容；写进 C# 会让每次改平衡都要重编译，且无法做 Mod；本项目用 JSON + 表达式把 `clan_split`、`clan_migration`、`expand_toward_region` 等全脚本化。
   - 落地要点：先做最小表达式求值器（数字/布尔/字符串/实体/点号属性/函数/四则与比较/`&& || !`/`random(a,b)`/`lerp/normalize/clamp`），再做 `Context` 实体表与 `IEffect` 应用；`AssignOn` 钩子列表 + 静态注册表；AI `AutoEvaluate` 加权随机，玩家对话框共用选项；`allowedGuide` 区分。
   - 锚点：`Context.cs:10-150`、`ExpressionBuilder.cs:6-8`、`ModDecision.cs:191-294`、`DecisionLoader.cs:64-260`、`EventGenerator.cs:136-419`、`Mods/Base/Events/decisionEvents.json`、`Mods/Base/Decisions/clan_split.json`。
   - 适配代价：★★★★★（工程量最大，但一次投入后所有玩法/事件/Mod 都吃红利；可从只支持“条件+权重+简单赋值效果”起步）。
7. **文化双缓冲 + 时间效应 + 权重合并**
   - 为什么：文化需要平滑演化、可被征服/迁徙“混合”，且不能因为更新顺序在格间产生偏差；`_newValue` 草稿 + `PostUpdate()` 提交；`timeEffect = dt/(dt+C)` 让效果随跨度自动缩放（配合事件驱动大跨度 dt）。
   - 落地要点：文化属性统一 `{Value, _newValue}`；`Update(dt)` 随机游走 + 向政体值 Lerp；合并按人口比例 `MergeCulture(source, p)`，迁移前 `UnmergeCulture`；对不守恒的 Merge/Unmerge 可改为 delta（作者 TODO 也指向这点，`CellCulturalPreference.cs:50-52`）。
   - 锚点：`CellCulture.cs:273-404`、`:411-509`、`CellCulturalPreference.cs:78-130`、`CellCulturalActivity.cs:86-135`、`CellCulturalKnowledge.cs:139-200`。
   - 适配代价：★★★。
8. **发现/知识/技能/活动四元组 + 发现作为事件触发器**
   - 为什么：把“技术进步”拆成 知识（可量化、有上限的整数进度）+ 发现（布尔解锁，改变知识上限/添加活动/属性）+ 技能（与地形适应度相关）+ 活动（产能权重），能很好表达“先发现种田→知识上升→解锁梯田/刀耕火种→承载量上升→人口上升→社会复杂度上升→部落形成”。发现本身的获取用 Mod 事件（条件+随机延迟）而不是硬编码。
   - 落地要点：`Discovery{gainEffects, lossEffects}` 由事件 `discoveries.add(id)` 触发；`KnowledgeLimit` 存 `{Id, Value}` 且 `limit += N` 由发现效果修改；知识值 `int 0..limit`。
   - 锚点：`CellCulturalKnowledge.cs:139-200`、`KnowledgeLimit.cs:1-80`、`Discovery.cs:1-100`、`Discovery033.cs:135-318`、`Mods/Base/Discoveries/discoveries.json`、`Mods/Base/Events/discoveryEvents.json`、`AgricultureKnowledge.cs:46-80`、`SocialOrganizationKnowledge.cs:37-78`。
   - 适配代价：★★★（知识类型 Mod 化是作者未完成的 TODO，迁移时直接做成数据驱动）。
9. **增量脏格渲染 + 叠加层可观察过滤**
   - 为什么：世界模拟真正烧 GPU/CPU 的常是重绘整张地图与每帧刷新 UI；只登记变化格并按当前叠加层过滤，可把每帧像素更新压到极小。
   - 落地要点：`AddUpdatedCell(cell, type, subtype)` 先 `ValidUpdateTypeAndSubtype` 过滤；`HashSet<TerrainCell>` 脏集合；渲染时只遍历脏集合写 `Color32[]`；贴图分辨率用 `PixelToCellRatio=4` 并整图 `SetPixels32+Apply`。
   - 锚点：`Manager.cs:1139-1191`、`:2624-2751`、`:3048`、`:3114`。
   - 适配代价：★★。
10. **存档前 `Synchronize()` + 加载分段 `FinalizeLoad` + 重建瞬态事件**
    - 为什么：对象图里有大量运行时缓存/字典（XmlIgnore），直接把内存斜序列化成 JSON/XML 会产生循环引用/顺序不稳定；把“运行时容器 → 纯列表”的同步做成显式步骤，并在读档后按固定依赖顺序重建，可得到可读、可校验、可回归的存档。
    - 落地要点：`World.Synchronize()` → 序列化；`World.FinalizeLoad()` 按 Language→Region→Polity→Faction→Group→Event 顺序绑定引用；`CellGroup.FinalizeLoad` 重建 `UpdateEvent/MigratePopulationEvent/TribeFormationEvent`；`TerrainCellAlterationList` 只存被改动格。
    - 锚点：`World.cs:618-723`、`:2350-2514`、`CellGroup.cs:3665-3696`、`Manager.cs:1537-1668`。
    - 适配代价：★★★（本项目用 XML，自研建议 JSON/MessagePack + 压缩；逻辑照搬）。

### Should（视规模与团队采纳）

11. **Biome 软混合（presence 权重）而非单一群系**：`World.cs:4529-4575`；让承载量/技能/颜色可平滑过渡，也方便 Mod 加 biome 不破坏旧图；代价是每格 `PresentBiomeIds/BiomePresences` 列表与归一化计算。适合作为“世界生成”的可选升级。
12. **流域/河流用“最大堆排水 + 上风偏移雨影”**：`World.cs:3642-3725`、`:3927-4082`、`:4130-4241`。若自研只要“有河的山地”，可先做 `DrainToNeighbors` 的 diff^2.5 分配与 `GetChannelledAltitude` 填洼；先用简单的纬度雨量带做降雨，不必上伪水汽平流。
13. **区域自动划分 + 命名（Biome 连通 + Border 封闭区 + RegionAttribute/Element 约束 + 语言翻译）**：`BiomeCellRegionBuilder.cs:86-358`、`RegionInfo.cs:67-110`、`Mods/Base/RegionAttributes/region_attributes.json`、`Mods/Base/Elements/elements.json`。这整套“从地形长出地名/人名/部族名”的做法能极大提升代入感，且全靠数据表+程序化语言，无手工素材。
14. **Faction/Polity 双层政治结构**：`Faction`（Clan，有领袖/影响力/关系/行政负载，核心格唯一）隶属 `Polity`（Tribe，可有多个核心区域），政体文化 = 派系文化按影响力加权（`PolityCulture.cs:127-205`），派系可带部分核心组脱离另立新部落（`Tribe.cs:63-140`）；这是“部落→酋邦→国家”的雏形，也适配 WorldBox 的“村庄→国家”。
15. **领袖作为唯一有名有姓的个体（`Agent` + `DatedValue` 懒生）**：`Agent.cs:12-326`、`Faction.cs:415-444`、`DatedValue.cs`。用极低成本获得“历史人物感”，且人物属性（Charisma/Wisdom）直接进决策权重与事件描述文本（`Mods/Base/Decisions/clan_split.json` 的 `target.leader.charisma`），实现“英雄影响历史”。
16. **程序化语言（音系 + 语法位标志 + Morpheme 翻译）**：`Language.cs:265-340`、`:2197-2470`、`Land`/`Name.cs`。若时间紧只做“音节表 + 词素表 + 简单组合”也能得到大量不重名地名；完整版语法合流（`Strip...`）复杂，且本项目语言不演化（见 §5.2）。
17. **发现/知识/文化的完整数据表**：`Mods/Base/Biomes/biomes.json`、`Elements/elements.json`、`RegionAttributes/region_attributes.json`、`Preferences/preferences.json`、`Discoveries/discoveries.json` 可直接当“新石器/古典时代科技树与地形表”的蓝本改写。
18. **玩家引导派系（guided faction）+ Action + Decision 弹窗**：`ModAction`、`ModDecisionDialogPanelScript`、`allowedGuide`。让玩家“扮演一个派系”而不是当上帝时可直接复用；若要做上帝权力，只需新增一个 `GodAction` 效果类型在 `World._actionToExecute` 旁加入统一入口（见 §15 第 10 题）。
19. **确定性回归测试（Save/Load 后继续模拟结果一致）**：`Tests/SaveLoadTest.cs` 的 Stage 与 `WorldEventSnapshot` 比较是防止“改代码改变历史”的护栏，值得自研一开始就加。
20. **地图编辑器 + 撤销重做 + 局部重算**：`Manager.cs:2262-2600`、`MapEditor/*`、`EditorAction`。适合作为自研的“开局地图定制/Mod 制作”工具。

### Nice（锦上添花/有边界）

21. 球面经纬网格与 3D 球体投视图（`World.cs:494-518`、`Assets/Scripts/3D/*`、`OctahedronSphereCreator`）：技术亮点但 UI/相机/纹理工程量大，可后置。
22. 河流动画 Shader（`Assets/Shaders/Alpha-Drainage.shader`、`MapScript.cs:120-130`）。
23. 高度图导入（`World.cs:2889-2945`、`readme.md:5-17`）：方便玩家自制地图。
24. 程序化“地区/人名/氏族名”短语系统（`Element`/`RegionAttribute` 的 `phraseAssociations`、`Name.cs`）：高度依赖 `Language` 的语法标记，难独立移植，建议先做静态词库。
25. 0.3.3 Mod 兼容双栈（`Modding033/`）：仅当有历史内容遗产时才需要。
26. AutoSave 与异步导出 PNG（`Manager.cs:1072-1106`、`GuiManagerScript.cs:26-91`）。

## 12. 避坑、失败教训与未竟之处

> 以下每条均带源码/文档证据与触发条件；“不要照抄”是结论。

1. **`PolityProminenceCluster.RunCensus` 行政成本被覆盖而不是累加（疑似 bug）**
   - 证据：`PolityProminenceCluster.cs:78-88`：`foreach (prominence) { TotalAdministrativeCost = Mathf.Min(prominence.AdministrativeCost + prominence.AdministrativeCost, MaxAdminCost); TotalPopulation += ...; }`——`Population/Area` 都是 `+=`，唯独 `TotalAdministrativeCost` 是 `=`，只保留最后一个 prominence 的两倍成本。
   - 触发条件：任意含 ≥2 个 prominence 的 cluster（区域）被普查；影响 `Polity.TotalAdministrativeCost`、决策条件（如 `clan_decide_split` 的 `administrative_load > 500`、`clan_decide_performing_influence_demand` 的 `dominant_faction.administrative_load > 100000`）与事件触发时机。
   - 教训：聚合循环里“求和字段”与“覆盖字段”要统一写法/加单测；[推断] 若作者修复，行政负载会显著上升，需要重调 Mod 阈值。
   - 不要照抄：没有需求的“Cluster 行政成本”不要先抄一个半成品；若要抄，改为 `TotalAdministrativeCost = Mathf.Min(TotalAdministrativeCost + prominence.AdministrativeCost, MaxAdminCost)`。
2. **prominence delta 的统一偏移法自认“非正解”**
   - 证据：`CellGroup.cs:2936-2956` 注释 “NOTE: This is not a proper solution. A better one would require for every prominence value transfer between polities to be recorded as a transaction, and balancing out those transactions that push a prominence value below zero independently from all others”。
   - 触发条件：多个 prominence 同时有正负 delta 且某个会被压到负数；统一 `offset` 会把这部分差值转嫁给所有其他 prominence 与未组织人群，导致“不该涨的也涨、不该跌的多跌” `[推断]`，并影响归一化后的比例。
   - 教训：影响力守恒应从“向源/目标成对记录 delta”开始设计（transaction log），而不是事后整体平移；迁移 `SplitFromSourceGroup`/`MergeIntoGroup`、`EvaluateAcculturation` 都是成对变化的，完全可显式记账。
3. **文化 Merge/Unmerge 直接改 `_newValue` 而非 delta，不满足守恒/可逆**
   - 证据：`CellCulturalPreference.cs:50-52`、`:62-64`；`CellCulturalActivity.cs:58-60`、`:70-72`；`CellCulturalSkill.cs:67-69`、`:79-81`，均带 `TODO: Instead of modifying the previous 'new' value, this should use deltas like prominences do`；`Unmerge` 用 `MathUtility.UnLerp(_newValue, source, percentage)`，`Merge` 用 `Mathf.Lerp`；若两次 merge 与一次 unmerge 的 `percentage` 不同（不同人口比例）则不可逆；`CellCulture.UnmergeCulture` 明确不对知识与发现做 unmerge（`CellCulture.cs:314-315`）。
   - 触发条件：迁徙迁出、迁入、俘虏/文化混合多轮后，文化值出现漂移与残留；发现被所有迁出者“带走”后仍留在源文化（因为不 Unmerge），导致文化“记忆”无限保留 `[推断]`。
   - 不要照抄：自研里把 Merge/Unmerge 改成“加权平均 + 权重记录（人口数）”，或 delta 记账；至少区分“知识/发现不随人口迁出而消失”的规则并写进文档。
4. **人口用 `float` 且 `Population` 截断**
   - 证据：`CellGroup.cs:51-52` `public float ExactPopulation; // TODO: Get rid of 'float' population values`；`Population` getter 返回 `(int)ExactPopulation` 并在负数时抛异常（`:263-277`）；`ChangePopulation` 里 `ExactPopulation = Mathf.Max(0, ExactPopulation)`（`:985-999`）。
   - 触发条件：人口运算是连续的指数/几何式，频繁的 `int` 截断用于 UI 与事件阈值会导致 0/1 差分；`CheckPopulation` 与 `population < 2` 移除组（`PostUpdate_BeforePolityUpdates_Step1` `:1034-1040`）会造成“小人口定格/消失”。
   - 教训：自研用 `double` 或定点数，显示层再取整；删除阈值要写清楚。
5. **“语言演化”名不副实：没有语言分裂/方言/音变**
   - 证据：`PolityCulture.cs:29-35`、`:42-84`（仅当核心文化 `Language == null` 时生成新语言）；`CellCulture.cs:493-509`（语言只会被政体语言替换）；全代码无语言分裂事件或算法（`grep` 无 Language split）。
   - 触发条件：玩家期待“罗马帝国分裂→罗曼语族”；当前实现里新部落沿用原语言，只有政权传播。若自研要“语言演化”，需新增：一方言/文化隔离度触发语言分化、音变规则（按词素重写/规则集）、同源词与借词表、语言树与命名沿用；本项目的 `Language` 音系/语法位标志与 `Morpheme` 可作为“生成器”组件复用，但需补“子语言由父语言按概率/规则变异”的层。
6. **历史只有 10 秒淡出的 toast，无持久编年史/回放**
   - 证据：`EventMessagePanelScript.cs:15-47`（`_fadeStart = 10f`、`_fadespeed = 0.25f`、淡出后 `Remove()`）；`World.cs:2272-2285` 只把消息入队 `_eventMessagesToShow` 并把 `Id` 加进 `_eventMessageIds`；`World.Synchronize` 只保存 `EventMessageIds`（`:703`）；`WorldEventMessage` 子类仅 `Id/Date/GenerateMessage()`（`WorldEventMessage.cs:7-35`）。没有 `History`/`Chronicle` 类（`grep -i "chronicle|timeline|history"` 仅命中 `Debug.Log("Game entered history simulator mode.")`，`GuiManagerScript.cs:868`）。
   - 教训：若要做 WorldBox 式“历史书/年表/人物传记”，必须在事件触发处同步落 `Chronicle` 结构并纳入存档与 UI 分页；本项目只提供“消息入口”，等于零基础，抄的时候别以为有现成历史系统。
7. **“全部决策数据驱动”但知识/活动/技能仍硬编码**
   - 证据：`changelog.md:11` 自述“Completely converted all hard coded decisions into mod scripts”；但 `CellCulturalActivity.CreateActivity` 只接受 `Farming/Foraging/Fishing`（`CellCulturalActivity.cs:39-54`），`CellCulturalKnowledge.CreateCellInstance` 只接受 `shipbuilding/agriculture/social_organization`，其它抛异常（`CellCulturalKnowledge.cs:83-110`）；`Knowledge.cs:8` TODO。
   - 触发条件：Mod 作者若想加“冶金/马匹”知识，必须改 C# 并重编译；0.3.4 的 Modding 指南也只支持在既有知识上通过 `limit`/`effects` 做文章。
   - 教训：自研做数据驱动要先把“知识/活动/技能/发现”都 Schema 化，再写规则；不要在一个项目里复制这种“半数据驱动”。
8. **双栈 Mod（0.3.3/0.3.4）带来的类重复与不一致风险**
   - 证据：`Modding033/` 存在 `Condition/Effect/Factor` 旧体系（19/13/14 个文件）；`Discovery033.cs` 与 `Discovery.cs` 并存且互相警告同名覆盖（`Discovery.cs:23-31`、`Discovery033.cs:107-125`）；`World.GetDiscovery` 两处查询（`World.cs:2516-2529`）；`Manager.LoadMod` 按版本分派（`Manager.cs:5256-5311`）。
   - 触发条件：同一 Mod 同时放 0.3.3 与 0.3.4 两个目录的同名发现；或开发者只改一套栈的加载逻辑。
   - 不要照抄：升级期用“适配器/迁移脚本”统一成一套，而不是双引擎并存。
9. **大量调试代码、注释掉的旧逻辑与 `#if DEBUG` 造成阅读噪声**
   - 证据：`grep` 统计 `TODO|FIXME|HACK|XXX|workaround` 共 23 处（Agent.cs 4、CellGroup 3、Manager 2、CellCulturalSkill/Preference/Knowledge/Activity 各 2、World/Faction/Clan/Discovery033/MapScript 各 1）；大量整段注释掉的 `SaveLoadTest.DebugMessage` 块（如 `World.cs:917-935`、`CellGroup.cs:1796-1828`、`Faction.cs:547-554`）；`Manager.cs` 的 `#if DEBUG` `TracingData`；`World.cs:407-379` 有 9 个 `_altitudeNoiseOffset` 字段与注释掉的第 10 个。`Assets/Scripts/2D/TestRunnerScript.cs`、`Assets/Tools/Scripts/Extra/ScriptTesterScript.cs` 等测试残留也在主工程。
   - 教训：`#if DEBUG` 日志块本身就带成本；用 `[Conditional("DEBUG")]` 或编译期剔除/日志分级可避免；注释代码应删不应留（git 可回溯）。
10. **`GetRandomWeightedGroup` 自认抽样机制“cumbersome”**
    - 证据：`Polity.cs:1447-1460` 注释 “Instead of this cumbersome sampling mechanism, create a sample list for each polity that adds/removes groups that update or have been selected by this method”；实现用 `maxSampleSize = 20`、`sampleGroupLength = 1 + Groups.Count/20` 的分层抽样。
    - 触发条件：大政体（Groups 多）被随机抽样时分布不再是严格均匀（固定步长抽样在排列有序时可能偏）；且每次调用仍要遍历 `sampleSize` 个组算权重。
    - 教训：直接维护“活跃组列表”或使用 Fenwick/前缀和权重表 O(logN) 抽样，别用采样近似。
11. **局部流域重算未接线（半成品）**
    - 证据：`World.PerformTerrainAlterationDrainageRegen` 注释 `TODO: unused function. Make it work or remove`（`World.cs:2992-2995`）；`Manager.cs:2422` 注释 `TODO: Figure out how to make drainage regen work`；`FinishTerrainGenerationForModifiedCells` 中编辑器改动后调用的是 `ResetDrainage(cell, false)` 并把 `AddToDrainageRegen(cell, callByBrush: true)` 注释掉（`World.cs:3136-3140`、`:3177-3181`、`:3208-3212`）。
    - 触发条件：地图编辑器用画笔抬高地形后，只重置了被改格的叠加高度而非全图流域重算 → 河流/`FlowingWater`/`Biome` 可能出现“河悬空”或与地形不一致 `[推断]`；需手动触发重生成（`RegenerateWorld`）。
    - 教训：编辑器的局部重算与全量重算必须是同一套代码路径；半接线会造成静默不一致。
12. **性能/内存结构隐患：80,000 个 TerrainCell 各自带多个空集合**
    - 证据：`TerrainCell.cs:164-238` 字段清单：`PresentBiomeIds/BiomePresences/BiomeAbsPresences/PresentLayerIds/LayerData/RainfallDependentCells/CrossingRoutes/PolityProminences`（List）+ `Neighbors/NonDiagonalNeighbors/NeighborDistances`（Dictionary）+ `_biomePresences/_layerData`（Dictionary）+ `FeedingCells`（Dictionary）；构造函数只初始化部分（`:244-260` 只计 Area/Alpha/Beta），大多数在字段初始化器里 new。80k 格 × 约 15 个集合 ≈ 120 万个堆对象 `[推断]`（未实测内存）。
    - 教训：自研可把空集合改为按需 lazy（null 表示空）或 SoA/固定数组；`PolityProminences` 只在有组时才需要。
13. **`PolityProminenceCluster` 用 `HashSet<PolityProminence>` 的 `NeighborProminences` 依赖引用相等且遍历无序**
    - 证据：`PolityProminence.cs:84`（`readonly HashSet<PolityProminence> NeighborProminences`）、`:98-105`（注释 “Not necessarily ordered, do not use during serialization or algorithms that have a dependency on consistent order”）。`World.CalculateProminenceDistancesToCores` 的 BFS（`World.cs:1001-1054`）遍历 `NeighborProminencesInPolity`（来自 `Group.Neighbors` 字典）——字典遍历顺序依赖运行时，`[推断]` 可能影响 `ClosestFaction` 的并列决断与 `PolityCoreDistance` 的微小差异；虽每次 BFS 后都归一化与舍入，长程仍可能岔开。SaveLoadTest 正是为抓这类问题。
    - 教训：核心循环里所有“并列时决断”的遍历顺序要么固定（如 `CellGroup.NeighborGroups` 的固定 Direction 顺序，`CellGroup.cs:406-430`），要么按确定性键排序；字典遍历不要直接进排序/并列逻辑。
14. **版本说明污染 & 仓库杂物**
    - 证据：`readme.md:1` 仍写 `0.3.2.2`；`changelog.md:5` 为 0.3.4 alpha 2；仓库根残留 `mono_crash.115869eaf6.0.json`、`Logs/`、`random worlds notes`、`Mods/backup_events.json`、`Mods/biomes - backup.json`、`Mods/WeirdBiomesModTest` 等；`World.cs:383` 注释掉的 `_altitudeNoiseOffset10`；`README` 中有 `Heigthmap` 拼写错误（`readme.md:5`）。
    - 教训：自研对外文档的版本号应从单一版本源生成；仓库清理纳入发布清单。
15. **`MigratePopulationEvent` 反序列化构造函数直接抛异常**
    - 证据：`MigratePopulationEvent.cs:63-66` `public MigratePopulationEvent() { throw new System.InvalidOperationException("This type is not serializable"); }`，但同文件又有 `Synchronize()`/`FinalizeLoad()`（`:174-190`），且构造器设 `DoNotSerialize = true`（`:92`）；实际持久化依赖 `CellGroup` 的 `HasMigrationEvent/Migration*` 字段并在 `CellGroup.FinalizeLoad` 重建（`CellGroup.cs:3670-3687`）。
    - 触发条件：任何试图通过 XML 直接序列化该事件或把它列入 `World.EventsToHappen` 的改动都会在反序列化时炸；调试者也容易误以为它是可存盘事件。
    - 教训：瞬态事件/派生事件与持久化事件的边界要用类型/命名/注释明确（例如 `[XmlIgnore]` 或 `ITransientEvent`），不要既写 `Synchronize` 又让反序列化抛异常。
16. **`World.SupportedDate` 虽为 `long.MaxValue`，但多处溢出/边界保护靠散落 throw**
    - 证据：`World.cs:27`、`:900-910`（`maxDate >= MaxSupportedDate` 警告、`< 0` 抛异常）、`:1376-1389`（事件日期小于当前/大于上限抛异常）、`:1663-1685`（`TriggerDate <= 0`、`CurrentDate <= 0`、`> MaxSupportedDate` 抛异常）。`World.Update` 末尾异常信息写 “You have reached and unnoficial end of the game...”`（`:1681-1685`）。
    - 触发条件：极端倍速（Unlimited）+ 事件时间跨度叠加到接近 `long.MaxValue`；或修改日期跳跃逻辑。
    - 教训：时间用 `double` 秒或 `int64` 并显式算好上界；不要依赖“永远不会发生”的异常路径。
17. **`World.GenerateRandomHumanGroups` 的候选格包含海格？**
    - 证据：`World.cs:2682-2694` 只按 `cell.Survivability < MinSurvivabilityForRandomGroupPlacement(0.15)` 过滤，不显式检查 `IsAllWater`；但 `GenerateTerrainBiomes` 里 sea/river 的 `survivability=0.0`（`Mods/Base/Biomes/biomes.json` 中 sea/river 条目）且 `Survivability *= altitudeSurvivabilityFactor`（`World.cs:4572-4574`），所以通常海格被排除；但若 Mod 给水 biome 设为正 survivability，则可能把初始人群放进海里 `[推断]`。
    - 教训：候选条件显式写“非水/非冰”，不要把规则隐式寄托在数值表上。
18. **`WorldEventMessage` 的 `World` 引用在 `Synchronize` 后是否保留？**
    - 证据：`World.Synchronize` 没有把 `_eventMessagesToShow` 入列表；`WorldEventMessage.World` 是 `[XmlIgnore]`（`WorldEventMessage.cs:17-18`）；`World.AddEventMessage` 只设 `_eventMessagesToShow` 队列（`World.cs:2272-2277`）；读档后 `WorldEventMessage` 不反序列化（没有对应集合）。即**待显示但尚未被 UI 消费的消息在存读档后会丢失**，只保留 `_eventMessageIds` 去重集合。触发条件：在事件消息排队但 `GuiManagerScript.Update` 未展示前存档/读档。
    - 教训：短命 UI 状态可不存，但需要明确哪些“历史信息”应持久化；自研可把消息正文直接存进 Chronicle。

## 13. 关键源码导读路径

> 按“先骨架后血肉”顺序；行号基于本仓库 commit，版本略变时以符号名 search。

1. `Assets/Scripts/2D/GuiManagerScript.cs:555` `Update()` — 每帧总入口；`610` `ExecuteTasks(100)`；`685-760` 模拟预算循环；`2426-2432` 速度→`SetMaxTimeToSkip`。
2. `Assets/Scripts/WorldEngine/World.cs:26-70` — 世界常量表（YearLength、NumContinents、海拔/雨/温范围、TerrainGenerationSteps=9 等）。
3. `Assets/Scripts/WorldEngine/World.cs:1271-1276` `Iterate()`；`1347-1496` `EvaluateEventsToHappen()`；`1498-1694` `Update()` — 事件驱动核心。
4. `Assets/Scripts/WorldEngine/World.cs:2551-2646` `GenerateTerrain()` — 9 步生成管线总表；`3243-3350` `GenerateTerrainAltitude()` 噪声合成。
5. `Assets/Scripts/WorldEngine/World.cs:3927-4082` `DrainToNeighbors()` / `4130-4241` `GenerateDrainageBasins()` — 河流与侵蚀。
6. `Assets/Scripts/WorldEngine/World.cs:4529-4575` `GenerateTerrainBiomes()` — 多 biome 软混合与承载量汇总。
7. `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-30` — 人口/世代常量；`317-384` 构造与文化初始化；`1030-1073` Step1/Step2；`1112-1171` `SetupForNextUpdate()`。
8. `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265-2391` `CalculateNextUpdateDate()` / `2393-2476` `PopulationAfterTime()` — 自适应周期与解析人口。
9. `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1345-1618` 陆地/海上迁徙与事件设定；`1919-2006` 同化/文化蚕食；`2675-2712`、`2856-3124` prominence 提交与归一化。
10. `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451` `EstimatePopulationCapacity/OptimalPopulation`；`632-698` 迁徙目标价值；`960-991` 局部确定性 RNG。
11. `Assets/Scripts/WorldEngine/Polities/Polity.cs:870-969` `Update/RunCensus`；`1347-1396` `GroupUpdateEffects`；`Polities/Tribe.cs:35-140` 部落形成与分裂转移；`Polities/PolityProminence.cs:12-31` 影响力模型。
12. `Assets/Scripts/WorldEngine/Factions/Faction.cs:415-444` 领袖生成、`487-573` `Split()`；`Factions/Clan.cs:14-35` 氏族常量与行政负载钩子。
13. `Assets/Scripts/WorldEngine/Events/Event Generation/EventGenerator.cs:136-219` 钩子注册、`268-318` `CanTriggerEvent`、`320-356` 触发日期、`361-380` `TriggerEvent`。
14. `Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:127-294` `InitEvaluation/AutoEvaluate`；`DecisionLoader.cs:64-260` JSON→表达式树；`Mods/Base/Decisions/clan_split.json`、`Mods/Base/Events/decisionEvents.json` 对照阅读。
15. `Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:273-404` Merge/Unmerge/Update；`411-509` 政体影响与语言切换；`Cultures/PolityCulture.cs:18-205` 政体文化聚合与语言生成。
16. `Assets/Scripts/WorldEngine/Cultures/Knowledges/CellCulturalKnowledge.cs:139-200` 知识演化；`Skills/BiomeSurvivalSkill.cs`、`Knowledges/AgricultureKnowledge.cs`、`Knowledges/SocialOrganizationKnowledge.cs`；`Discoveries/Discovery033.cs:135-318` 发现事件。
17. `Assets/Scripts/WorldEngine/Groups/MigratingPolityPopulation.cs:86-139`、`MigratingUnorganizedBands.cs:88-121`、`MigratingPopulation.cs:142-202` — 迁徙落地与合并公式。
18. `Assets/Scripts/WorldEngine/Regions/BiomeCellRegionBuilder.cs:27-358` — 区域 BFS/Border/封闭区/SuperRegion；`Regions/RegionInfo.cs:72-110` 命名与要素。
19. `Assets/Scripts/WorldEngine/Languages/Language.cs:265-340` 词素生成、`:2197-2470` 短语翻译；`Name.cs`、`Agent.cs:121-290` 人名生成。
20. `Assets/Scripts/WorldEngine/Manager.cs:5169-5311` Mod 加载与版本分派；`1537-1668` 存读档；`1139-1191` 脏格登记；`2624-2751` 增量纹理。
21. `Assets/Scripts/WorldEngine/World.cs:618-723` `Synchronize()`；`:2350-2514` `FinalizeLoad()`；`Assets/Scripts/Tests/SaveLoadTest.cs:15-80` 确定性回归。
22. `Assets/Scripts/WorldEngine/RngOffsets.cs:1-55` 随机偏移表；`Assets/Tools/Scripts/BinaryTree.cs:46-165` 事件队列；`Assets/Tools/Scripts/PerlinNoise.cs:6` `MaxPermutationValue`。

## 14. 局限与未验证项

- **未通读的大文件**：`Assets/Scripts/2D/GuiManagerScript.cs`（4210 行）只精读约 35%（入口段、模拟预算、事件消息、决策/效果解析、速度）；`Assets/Scripts/2D/InfoPanelScript.cs`（1422 行）只读方法与分派结构；`Assets/Scripts/WorldEngine/Manager.cs`（5317 行）约 50%（生成/存读档/任务/纹理/Mod 加载/编辑器画笔）；`World.cs` 约 80%（跳过 4990-5002 尾部与 1700-2350 之间的部分查询/缓存方法）；`CellGroup.cs` 约 75%（跳过 800-985、1620-1697 的杂项）；`Territory.cs`（901 行）只读前 270 行与结构；`Route.cs` 约 40%；`Faction.cs` 约 50%；`Polity.cs` 约 45%；`Language.cs`（2914 行）只读前 330 行与方法表（词素/语法生成与翻译实现细节未逐行读）。
- **未读子系统**：`Modding/Entities/*` 与 `Expressions/*` 的 100+ 小类只看了目录与 `Context.cs`/`ExpressionBuilder.cs` 入口，表达式求值的具体类（如 `FactionEntity` 各属性 getter）未逐文件核实；`Modding033/*` 旧条件/效果/因子体系未读；`Assets/Scripts/3D/PlanetScript.cs`、`OctahedronSphereCreator.cs` 未读；`Assets/Scripts/2D/MapEditor/*` 与 `ModalPanels/*` 仅列目录与少量入口；`Assets/Tools/Scripts` 除 `BinaryTree.cs` 外未全文读；`Assets/Editor/ModTest.cs`、`Tests/SaveLoadTest.cs` 其余 1200 行未读；`Mods/Base/Localization`、`Mods/WeirdBiomesMod` 等示例未读。
- **推断项**：§5.2 “语言无分裂”为全代码 grep 归纳；§12 中若干 bug 影响评估（如行政成本覆盖、prominence 偏移失真、领地河流不一致）为静态阅读推断，未运行游戏验证；`PolityProminence` 的 `NearestFaction` 并列决断受字典顺序影响也属推断；`TerrainCell` 空集合内存占用未实测。
- **文档与代码不一致**：`readme.md:1` 版本 0.3.2.2 vs `changelog.md:5` 0.3.4 alpha 2；`changelog.md:11` “Completely converted all hard coded decisions into mod scripts” vs 知识/活动/技能仍硬编码；`Mods/Base/version.json` `version` 为 0.1（应为 Mod 自身版本）而 `loader_version` 为 0.3.4；`random worlds notes` 中的河流/主权演化想法未实现或仅部分实现（`GetChannelledAltitude` 用 depth 5 的探索，疑似对应“when expanding flow, explore two cells ahead”想法，但无法确认 `[推断]`）。
- **无法验证**：实际运行帧率与倍速表现（未运行 Unity 工程）；`World.MaxSupportedDate = long.MaxValue` 在 Unlimited 速度下真实可跑多远；`SaveLoadTest` 当前是否通过（仓库只有源码与测试框架依赖，未运行）。`Assets/Shaders/NewComputeShader.compute` 未被 C# 引用（grep 无加载），用途未验证。
- **工具限制**：本次仅做只读源码分析，未查看 Unity 场景/预制体视觉表现与 `Assets/Sprites` 资源；`Modding Guide` 只读概览、表达式、区域约束三篇指南，其余 20+ 篇仅列名。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`GuiManagerScript.Start`（`GuiManagerScript.cs:520-547` 处调用 `InitFromStartView`/`GenerateWorld`）→ 选世界后 `Manager.GenerateNewWorldAsync(seed)`（`Manager.cs:1405`）→ `ThreadPool.QueueUserWorkItem` 中 `Manager.GenerateNewWorld`（`:1366-1403`）→ `new World(400,200,seed)` → `world.StartInitialization(0,1)` → `world.Generate(heightmap)` → `World.GenerateTerrain(TerrainNormal, heightmap)`（`World.cs:2551`）→ `world.FinishInitialization()`（`:567`）→ 回主线程 `WorldIsReady=true`。**第一帧模拟**：`GuiManagerScript.Update()`（`GuiManagerScript.cs:555`）→ `Manager.ExecuteTasks(100)`（`:610`）→ `PlayerPauseSimulation(false)`/速度档位设置 `Manager.CurrentWorld.SetMaxTimeToSkip(maxSpeed)` → `simulationRunning` 分支（`:681-760`）→ `world.EvaluateEventsToHappen()`（`World.cs:1347`）→ `TryResolvePendingDecisions()`（`:2654`）→ `world.Update()`（`World.cs:1498`）→ `UpdateGroups()`/`MigratePopulations()`/… → `CurrentDate` 前进。玩家还需先通过 `AddPopulation`（`GuiManagerScript.cs:2316` 附近）生成初始 `CellGroup` 才有历史。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
答案即 `World.Update()` 的 13 个阶段（§2.2 表）：Group 更新（人口/文化/同化）→ 迁徙落地（迁移人口+prominence+文化）→ 组 Step1（提交文化/prominence 归一/属性/标记政体更新）→ 延迟效果 → 销毁空组 → 领土增删 → 排下一轮更新事件 → 派系/政体更新（文化聚合、主导派系、内部逻辑）→ 受影响组再回算 → 领土二次更新 → 核心距离 BFS → 清理/状态/事件挂接 → 跳到下一事件日期。依赖关系：`MigratePopulations` 必须在 `UpdateGroups` 后（迁移目的组需先更新）；`PostUpdateGroups_BeforePolityUpdates` 必须在 `UpdatePolities` 前（政体文化聚合依赖组 Step1 结果）；`UpdateTerritories` 在政体更新前后各一次；`SetNextGroupUpdates` 必须在所有修改之后才能算出正确的 `OptimalPopulation/NextUpdateDate`。源码锚点：`World.cs:1498-1694`、`CellGroup.cs:1030-1073`、`Polity.cs:870-917`。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新事件/决策（纯内容）**：只需在 `Mods/Base/Events/*.json` 或 `Decisions/*.json` 增加条目，`EventLoader`/`DecisionLoader` 加载时用 `JsonUtility` 反序列化为 `LoadedEvent/LoadedDecision`（`DecisionLoader.cs:64-90`），`ExpressionBuilder.BuildEffectExpression` 编译表达式（`DecisionLoader.cs:150`），`EventGenerator.Initialize` 注册 `assignOn` 钩子（`EventGenerator.cs:136-219`）。不需要改 C#。
- **新发现**：`Mods/Base/Discoveries/discoveries.json` 加 `id/gainEffects/lossEffects`，并在 `Events/*.json` 写对应 `gain_*`/`lose_*` 事件（参见 `discoveryEvents.json` 的 `boat_making` 模板）；`Discovery.Discoveries` 在 `LoadMods` 重置后由 `Discovery.LoadDiscoveriesFile` 填充（`Manager.cs:5188`、`5289`）。若还要“新知识”则需改 C#：`CellCulturalKnowledge.CreateCellInstance` 的 switch（`CellCulturalKnowledge.cs:83-110`）、`Knowledge.InitializeKnowledges`（`Manager.cs:5204`）。
- **新生物群系/图层/要素/区域属性**：放 JSON 到 `Biomes/`、`Layers/`、`Elements/`、`RegionAttributes/`，`Biome.Biomes`、`Layer.Layers`、`Element`、`RegionAttribute` 静态字典在 `LoadMods` 重置后加载（`Manager.cs:5180-5185`、`5283-5287`），枚举不硬编码 id，直接按 JSON 驱动。新增 biome 需保证其 `skillId` 有对应 `BiomeSurvivalSkill`（自动按 biome id 生成 `_survival`，`BiomeSurvivalSkill.cs:11`）。**物种/建筑/物品**当前项目没有对应系统（只有 `Element` 地名要素、`Activity` 生产活动、`Layer` 资源场）。
- **新玩法动作**：`Mods/Base/Actions/actions.json` 加 Action + `Actions/Categories` 分类；`ModAction.LoadActionFile` 加载（`Manager.cs:5292`），效果表达式调用已有 `Effect` 或新增 C# `Effect` 类并注册到 `EffectEntity`/`ExpressionBuilder`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以“氏族决定分裂 → 新部落形成”为例（端到端链，另见 APPENDIX D）：状态变化挂钩（`CellGroup` 的 `OnSpawn/OnPolityCountChange/OnCoreCountChange/...`，`CellGroup.cs:35-43`）→ `TryAssignEvents`（`CellGroup.cs:671-679`）→ `EventGenerator.TryGenerateEventAndAssign`（`EventGenerator.cs:386-419`）评估 `AssignmentConditions`（`:239-266`）→ 计算延迟 `CalculateEventTriggerDate`（`:320-356`）→ `WorldEvent` 入 `BinaryTree`（`World.cs:1701-1718`）→ 世界日期到达时 `EvaluateEventsToHappen` 弹出、`CanTriggerEvent` 二次校验（`EventGenerator.cs:268-318`）、`TriggerEvent` 执行效果（`:361-380`）→ 效果表达式 `target.trigger_decision(...)` 入 `World` 决策队列（`ModDecision.cs:98-110`、`World.cs:2208`）→ `GuiManagerScript.TryResolvePendingDecisions`（`:2654-2688`）→ 玩家引导走 `ModDecisionDialogPanelScript`，否则 `ModDecision.AutoEvaluate` 按权重随机选选项（`ModDecision.cs:191-294`）→ 选项效果 `Faction.Split`（`Faction.cs:487-573`）或 `Polity.Split`→`new Tribe`（`Polity.cs:437-464`、`Tribe.cs:63-75`）；若玩家在某步需要输入（如选新核心格），效果里的 `request_selection(...)` 返回 `InputRequest`，`TryResolvePendingEffects` 暂停并等 UI（`GuiManagerScript.cs:2808-2834`）→ 新实体的 `SetToUpdate` 把其格加入下一轮 `CellGroup` 更新。迁徙链同理：`ConsiderLandMigration`/`ConsiderSeaMigration` → `MigratePopulationEvent` → `SetMigratingPopulation` → `MigratePopulations`（`World.cs:1059-1072`）。锚点：`CellGroup.cs:1112-1171`、`:1345-1618`、`EventGenerator.cs:136-419`、`ModDecision.cs:191-294`、`Faction.cs:487-573`、`Tribe.cs:63-140`。

**(5) 实体如何存储、索引、查找、销毁？**
- 存储：`World` 持有 `TerrainCells[Width][]`（`World.cs:238`、`:499-518`）；`_cellGroups: Dictionary<Identifier, CellGroup>`（`:299-300`）；`_factionInfos/_polityInfos/_regionInfos` 三字典（`:283-288`）；`_memorableAgents: Dictionary<Identifier, Agent>`（`:317-318`）；`_languages: Dictionary<Identifier, Language>`（`:331-332`）；`Dictionary<string, IDiscovery> ExistingDiscoveries`（`:281`）。每个 `TerrainCell` 反向持有 `Group/Region/EncompassingTerritory/PolityProminences`（`TerrainCell.cs:203-231`）；`CellGroup` 持有 `FactionCores`、`_polityProminences`、`Neighbors`（`CellGroup.cs:155-228`）。
- 索引/查找：ID 由 `InitDate:D19` 构成（`Identifiable.cs:68-71`），`World.GetGroup/GetPolity/GetFaction/GetLanguage/GetRegionInfo` 直接字典 O(1)（`World.cs:1778-1783`、`:1912-1933`、`:1970-1985`、`:2124-2142`）；空间查找靠 `TerrainCell.Longitude/Latitude` 直接下标 + `World.GetCell(WorldPosition)`（`:860-892`）；`Neighborhood` 用预建 `Neighbors` 字典/列表。没有四叉树/空间哈希，因网格即索引。
- 销毁：`CellGroup.Destroy()`（`CellGroup.cs:1620` 附近）→ `World.RemoveGroup`（`World.cs:1764-1771`）与 `_groupsToRemove` 集合；`Polity.Destroy()`（`Polity.cs:393-424`）把组 prominence 标为待移除并 `AddGroupToPostUpdate_AfterPolityUpdate`；`Faction.Destroy(bool)`（`Faction.cs:279-316`）；`WorldEvent.Destroy()`→`Cleanup()`（`WorldEvent.cs:176-195`）；语言 `World.RemoveLanguage`（`World.cs:1905-1910`）、Agent `Destroy()` 设 `StillPresent=false`（`Agent.cs:142-145`）。**均为惰性/注册到待删除集合后由 `World.Update` 统一处理**，避免遍历中修改。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
- 没有通用 A*/JPS。格子邻接是 8 方向固定数组/字典（`TerrainCell.cs:224-228`），空间查询是矩形遍历 `World.GetCellsInRectangle`（`World.cs:4084-4095`）和邻域 `NeighborList`；距离/移动成本由地形派生（`CalculateMigrationAltitudeDeltaFactor`，`TerrainCell.cs:459-474`）。
- 迁徙路径：陆地迁徙只走一步相邻格（`Cell.NeighborList[random]`，`CellGroup.cs:1352-1358`），没有多步寻路——因为每 5 年以上才更新一次且一步一个事件；海上迁徙用 `Route.BuildInternal`（`Route.cs:103-309`）沿海加权随机游走，填 `Cells` 列表、`Consolidate` 后缓存于 `CellGroup.SeaMigrationRoute`（`CellGroup.cs:1242-1318`），读档重建；路线权重含海岸偏好与结束偏好（`CoastPreferenceIncrement=400`、`_currentEndRoutePreference += 0.1f`）。
- 流域的“寻路”是带堆的排水：`GenerateDrainageBasins` 用 `BinaryHeap<TerrainCell>` O(N log N)；`GetChannelledAltitude`（`World.cs:3846-3923`）在目标邻格周围深度 5 内用 `BinaryHeap<CellDepth>` 做受限最佳优先搜索，棋盘规模 `(maxDepth*2+1)^2 = 121`，是局部修复洼地，不是全图最短路。
- 缓存：`TerrainCell.NeighborhoodWaterBiomePresence` 懒缓存（`TerrainCell.cs:180-197`）；`Region._biomePresences`、`RegionInfo.Name` 懒生成（`RegionInfo.cs:46-60`）；`Faction._currentLeader/_administrativeLoad` 用 `DatedValue`（`Faction.cs:145-152`、`DatedValue.cs:10-40`）；`Polity.ProminenceClusters` 缓存每格 prominence 的分组，`RunCensus` 增量（`Polity.cs:921-969`）。复杂度上，BFS 邻接传播（`CalculateProminenceDistancesToCores`，`World.cs:1001-1054`）只在核心距离变化格上扩散，平均 O(受影响格数)。

**(7) 世界如何生成、随机性/种子如何管理？**
生成管线见 §3.2；随机性分三层：(a) 生成阶段用 `UnityEngine.Random` 并以 `Seed` 初始化（`World.StartInitialization` 中 `EnqueueTaskAndWait(() => { Random.InitState(Seed); ... })`，`World.cs:560-564`；`GenerateContinents`、`GenerateRandomOffsetVector` 通过 `Manager.EnqueueTask` 在主线程跑 `World.cs:2731-2765`、`:3429-3435`）；(b) 模拟阶段一律用局部哈希 `TerrainCell.GetLocalRandomInt(date, queryOffset, max)`（`TerrainCell.cs:960-977`），由 `World.Seed + Longitude/Latitude + dateFactor + queryOffset` 决定，`RngOffsets` 分配 offset（`RngOffsets.cs:1-55`）；(c) 初始噪声偏移向量 `GenerateRandomOffsetVectorTask` 用 `Random.insideUnitSphere*1000` 生成后存入 `ManagerTask<Vector3>` 字段（`World.cs:2817-2831`、`:3424-3435`），供后续单格重算复用（保证编辑器局部重算与整图一致）。种子存于 `World.Seed`（`World.cs:89-90`）并随存档保存。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：`World` 标量（`Width/Height/Seed/CurrentDate/MaxTimeToSkip/各类计数/AltitudeScale/SeaLevelOffset/RiverStrength/RainfallOffset/TemperatureOffset`，`World.cs:84-135`）、`ModPaths`、`LayerSettings`、事件列表（`EventsToHappen`，过滤后）、`TerrainCellAlterationList`（仅 Modified 格，`TerrainCellAlteration` 含经纬度/Base值/Offset/Modified）、文化 Info 列表、`ExistingDiscoveryIds`、`CellGroups`（含 culture/ prominences/ flags/ properties/ faction cores/ migration 参数）、`MemorableAgents`、`FactionInfos`、`PolityInfos`、`RegionInfos`、`Languages`、`EventMessageIds`。**不覆盖**：UI 选择/悬停/叠加层、`_eventMessagesToShow` 队列、局部 RNG 时间偏移（无需，纯函数）、地图纹理（读档后重算）、非 `Consolidated` 的海上路线（`CellGroup.Synchronize` 置 null，`CellGroup.cs:3533-3543`）。一致性机制：`Synchronize()` 折叠/排序 + `FinalizeLoad` 固定顺序（`World.cs:2350-2514`）+ 重建瞬态事件（`CellGroup.cs:3665-3696`）+ `StartInitialization` 重算地形再叠加 `TerrainCellAlterationList`（`World.cs:543-565`）+ `SkipIfLoaded` 保留 Modified 格（`:3528-3539`）+ 加载期 `ForceWorldCleanup` GC（`Manager.cs:1582-1588`）。版本迁移：无显式 SaveVersion/迁移器，靠 Mod 版本分派与字段缺省 `[推断]`；`World.ModPaths` 保存使读档自动加载同一组 Mod（`Manager.cs:1634-1637`）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- **瓶颈候选**：地形生成的流域循环（`GenerateDrainageBasins`，80k 格 + 堆 + 可能重复入堆，`World.cs:4130-4241`）；每格 `TerrainCell` 大量集合的内存/缓存（§12-12）；大政体 `Polity.Update`/`RunCensus`（`Polity.cs:921-969`、`GetRandomWeightedGroup` 抽样循环 `Polity.cs:1447-1520`）；主线程每帧像素更新（4×4 像素/格，`Manager.UpdateTextures` 只处理脏格，`Manager.cs:2624-2751`）；`World.EvaluateEventsToHappen`/`Update` 的每次调用都有 `FindLeftmost` 与 `Profiler` 开销（`World.cs:1358-1370`、`:1503-1508`）。
- **作者手段**：(1) 事件驱动日期跳跃（`World.cs:1356`、`:1410-1432`、`:1639-1694`）；(2) 每格/每实体自适应 update span（`CellGroup.cs:2265-2391`，`MaxUpdateSpan=GenerationSpan*8000`）；(3) 每帧实时预算 `MaxDeltaTimeIterations=0.02f` 与 `_maxAccTime=1.0f`（`GuiManagerScript.cs:24`、`:313`、`:695-747`）；(4) 非核心格政体更新概率抽样（`CellGroup.cs:1843-1884`）；(5) 增量脏格渲染与叠加层可观察过滤（`Manager.cs:1139-1191`、`:2624-2751`）；(6) 生成/存读档/导出放 `ThreadPool` 并 `ManagerTask` 回主线程（`Manager.cs:1072-1106`、`:1405-1441`、`:1549-1580`、`:1673-1711`）；(7) 局部重算地形（`World.cs:2947-2990`、`:3120-3154`）与 `_cellsToRegen` 集合；(8) 各种缓存（`DatedValue`、`NeighborhoodWaterBiomePresence`、`_biomePresences`、`PolityProminence._adminCost`）；(9) 每 1 秒汇总调试统计而非每帧（`GuiManagerScript.cs:567-607`）；(10) `Profiler.BeginSample/EndSample` 标热点（`World.cs:1358-1495`、`GuiManagerScript.cs:687-754`）。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **纯内容层**：加 `Mods/Base/Decisions|Events|Actions` JSON（零 C# 改动）即可新增 AI/玩家决策、条件、效果；加 `Discoveries/Biomes/Layers/Elements/RegionAttributes/Preferences` JSON 即可扩展世界内容（见 §15-(3)）。`Action` 目前只作用于 `Faction`（`ModDecision` 也只接受 `target: faction`，`ModDecision.cs:37-44`；`DecisionLoader.CreateParameterEntity` 支持 `group/group_collection/faction/polity/...` 参数），所以“玩家对一个派系下指令”无需改框架。
- **加一个“上帝权力”**（如“降下天灾/创建人口/直接改地形/赐福”）：
  - 数据：在 `Mods/Base/Actions/actions.json` 加 Action（`"category": "divine"` 或新分类），或在 C# 新增 `GodAction` 类（复制 `ModAction` 的模式：继承 `Context`，`CanExecute`/`SetEffectsToResolve`，`Manager.cs:2762` 处打开/暂停）；最小侵入点是在 `GuiManagerScript.TryResolvePendingAction()`（`:2756-2801`）旁增加一条 `World._actionToExecute` 之外的新队列，或在 `World.SetActionToExecute`（`World.cs:2231-2235`）加参数区分“guided faction action”和“god power”。
  - 效果：已有 `TerrainCell` 修改入口（`World.ModifyCellAltitude/Temperature/Rainfall`，`World.cs:2947`、`:3156`、`:3187`）可直接复用；`World.GenerateHumanGroup(longitude, latitude, initialPopulation)`（`World.cs:2662-2671`）已经是现成的“凭空造人”入口，且 `Manager.GenerateHumanGroup` 暴露给 UI（`Manager.cs:1334-1348`）；“直接造国家”可调用 `new Tribe(group)`（`Tribe.cs:35`）或 `World.AddPolityInfo/AddPolityToUpdate`（`World.cs:2105-2117`、`:2144`）。
  - 事件/UI：要显示在历史条上的新事件，继承 `WorldEventMessage` 写 `GenerateMessage()` 并 `World.AddEventMessage(...)`（`World.cs:2272`、`Messages/*`）；要持久年表则需在 `World.AddEventMessage` 旁增加 `Chronicle` 列表并纳入 `Synchronize()`/`FinalizeLoad()`（见 §5.5、§12-6）。
  - 注意：直接改 `TerrainCell` 字段后必须 `cell.Modified = true` 并 `Manager.AddUpdatedCell(cell, CellUpdateType.Cell, CellUpdateSubType.Terrain)`（`World.cs:755-764`、`Manager.cs:1175`）；改地形后若想刷新河流需调用 `World.GenerateDrainageBasins()` 或 `Regenerate`（`World.cs:4130`、`:2655`），因为局部流域重算未接线（§12-11）。
- 结论：**最小侵入点是“JSON 内容 + 复用 `ModAction`/`ModDecision`/`WorldEventMessage`/`World.GenerateHumanGroup`/`World.ModifyCell*`”**；若要做真正上帝视角 UI，需要新增一层 `GodAction` 调度与一个非派系目标的决策/效果实体（当前 `ModDecision` 头 `Target = new FactionEntity(...)`，`ModDecision.cs:50`，且构造器强制 `targetStr == "faction"`，`:41-43`，这是最大的类型约束）。
