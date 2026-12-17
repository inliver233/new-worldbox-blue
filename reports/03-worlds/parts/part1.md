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
