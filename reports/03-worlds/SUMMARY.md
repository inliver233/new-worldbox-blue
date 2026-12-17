# 03-worlds 精炼摘要

- 项目：Worlds / World History Simulator | 来源：https://github.com/Zematus/Worlds | commit：`ef2bba6880ba6319d38755150062fbfc2589ffa4`（2025-10-13） | 许可证：MIT
- 技术栈：C# + Unity 6000.2.7f2（UGUI、无第三方库；XML 存档 + JsonUtility 读 Mod）| 规模：文件 1326（.cs 448）、C# 71,461 行、约 32MB；核心在 `Assets/Scripts/WorldEngine/`
- 架构范式：事件驱动离散时间 + 格级聚合代理（OOP） + 数据驱动 Mod（JSON + 自研表达式 DSL）；非 ECS、模拟单线程
- 一句话定位：在 400×200 球面经纬网格上程序化生成类地行星，再以“每格人口群”为最小文明代理，用事件排程模拟人口繁衍/迁徙、文化融合、部落与氏族分合、程序化语言命名与按格影响力推导领土的世界史模拟器。
- 成熟度：活跃但半成品 alpha（`changelog.md` 到 0.3.4 alpha 2，`readme.md` 仍写 0.3.2.2；仓库残留 `mono_crash*.json`、`Logs/`、备份 JSON、`Mods/Base_033` 旧栈）

## 五大精华
1. **事件驱动离散时间 + 无事件跳日期 + 局部确定性 RNG**：`World` 只存 `CurrentDate`，所有未来工作项是 `WorldEvent` 排入 `BinaryTree<long, WorldEvent>`（`World.cs:290`、`:1347-1496`、`:1498-1694`）；`GuiManagerScript.Update` 以 `MaxDeltaTimeIterations=0.02f` 每帧预算推进（`GuiManagerScript.cs:24`、`:685-747`），速度档位换算为 `SetMaxTimeToSkip`（`:2426-2432`）。随机性为 `hash(Seed, 格坐标, 日期, RngOffsets)` 的纯函数（`TerrainCell.cs:960-991`、`RngOffsets.cs:1-48`），与遍历顺序、存读档无关。
2. **`PolityProminence` 向量统一人口份额/政体影响/领土/语言**：每格每政体一个 `Value∈[0,1]`，Σ≤1，余量为未组织人群（`PolityProminence.cs:12-31`、`CellGroup.cs:2835-2838`）；delta 累加后统一归一化（`CellGroup.cs:2856-2901`、`:3052-3124`）；领土由最高 prominence 的派系派生（`Territory.cs:166-268`、`World.cs:1235-1259`），语言随最高政体 prominence 整格替换（`CellCulture.cs:493-509`）。0.3.4 起扩张改为“核心区域 + 迁徙”（`changelog.md:14-18`、`TerrainCell.cs:638-682`）。
3. **格级聚合人口 + 解析增长 + 自适应更新周期**：`CellGroup.ExactPopulation(float)` 以 `EstimatePopulationCapacity(Culture)` 为最优值做闭式几何增长/指数衰减（`TerrainCell.cs:390-451`、`CellGroup.cs:2393-2476`）；`CalculateNextUpdateDate` 依迁徙压力、技能/知识适应度、人口偏差、prominence 把更新跨度在 5 年～~16 万年间自适应（`CellGroup.cs:2265-2391`、`:13-18`）。
4. **文化四层聚合 + 双缓冲 + 发现/知识/技能/活动科技链**：`CellCulture → FactionCulture → PolityCulture`（+迁移 `BufferCulture`）按核心格 Lerp/影响力加权聚合（`CellCulture.cs:273-404`、`FactionCulture.cs:250-268`、`PolityCulture.cs:127-205`）；每类属性 `_newValue→Value` 双缓冲、时间效应 `dt/(dt+C)`（`CellCulturalPreference.cs:78-130`、`CellCulturalKnowledge.cs:139-200`）；发现由 Mod 事件解锁并改知识上限/活动/属性（`Mods/Base/Events/discoveryEvents.json`、`Mods/Base/Discoveries/discoveries.json`、`KnowledgeLimit.cs`）。
5. **JSON + 表达式 DSL 的 AI/玩家共用决策引擎**：`Mods/Base/Decisions/*.json` 的 `properties/conditions/weight/effects/allowedGuide` 由 `DecisionLoader` 编译成表达式树（`DecisionLoader.cs:64-219`）；AI 在 `ModDecision.AutoEvaluate()` 加权随机选项并按效果执行（`ModDecision.cs:191-294`），玩家走 `ModDecisionDialogPanelScript` 暂停选选项（`GuiManagerScript.cs:2654-2714`）；事件用 `assignOn` 13 类钩子注册，到点二次校验后触发（`EventGenerator.cs:136-419`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 事件驱动离散时间 + 日期跳跃 + 每帧 0.02s 实时预算：把时间跨度与 CPU 成本解耦，支撑 1000 年/秒（`World.cs:1347-1694`、`GuiManagerScript.cs:24/685-747`）
- [Must] 局部确定性 RNG（位置+日期+功能偏移哈希）：顺序无关、可增量重算、可存读档复现（`TerrainCell.cs:960-991`、`RngOffsets.cs:1-48`）
- [Must] `PolityProminence` 归一化向量 + 双缓冲提交：统一多政体并存、边疆、迁徙份额、文化与语言传播（`CellGroup.cs:2856-3124`、`Polity.cs:1347-1396`）
- [Must] JSON + 表达式决策/事件引擎：AI 与玩家共用内容，历史规则全脚本化（`ModDecision.cs:191-294`、`EventGenerator.cs:136-419`、`Mods/Base/Decisions/clan_split.json`）
- [Should] 增量脏格渲染 + 可观察更新类型过滤（`Manager.cs:1139-1191`、`:2624-2751`）；以及 `Synchronize/FinalizeLoad` + 瞬态事件重建的存档契约（`World.cs:618-723`、`:2350-2514`、`CellGroup.cs:3665-3696`）

## 避坑与不要照抄 Top 3
- `PolityProminenceCluster.RunCensus` 行政成本写成赋值而非累加（`PolityProminenceCluster.cs:78-88`），影响 `administrative_load` 阈值；prominence 统一偏移法被作者注释自认“not a proper solution”（`CellGroup.cs:2936-2956`）。
- 文化 `Merge/Unmerge` 直接改 `_newValue` 不守恒（多文件 TODO：`CellCulturalPreference.cs:50-52`、`CellCulturalActivity.cs:58-60`、`CellCulturalSkill.cs:67-69`），知识与发现不随迁出撤销（`CellCulture.cs:314-315`）；`ExactPopulation` 是 `float`（`CellGroup.cs:52`）。
- **没有真正的语言演化与历史记录**：语言只在 `PolityCulture.GenerateNewLanguage` 生成一次并整格传播，无分裂/音变；事件消息 10 秒淡出且不入档（`EventMessagePanelScript.cs:15-47`、`World.cs:2272-2285`）。此外发现/知识/活动/技能部分硬编码（`CellCulturalKnowledge.cs:83-110`）、局部流域重算未接线（`World.cs:2992-2995`、`Manager.cs:2422`）、0.3.3/0.3.4 双栈 Mod 并存。

## 独特亮点（其他项目没有的）
- 程序化语言（音系音节集 + 语法位标志 + 词素/翻译，`Language.cs:265-340`、`:2197-2470`）与“区域约束→要素/区域属性→短语模板→语言翻译”的全自动地名/人名系统（`BiomeCellRegionBuilder.cs`、`RegionInfo.cs`、`Mods/Base/Elements/elements.json`）。
- 以“事件排程 + 自适应更新跨度 + 0.02s 每帧预算”实现 1000 年/秒级世界史，同时保留 `SaveLoadTest` 确定性回归。
- 9 步类地行星生成管线（15 大陆椭圆场 + 9 层 Perlin 山脉带 + 正弦纬度温度 + 上风高度差雨影 + 堆排水/填洼/侵蚀 + biome 软混合 + 可耕性，`World.cs:2551-2646`）。
- 全部历史决策（氏族分裂/迁徙/部落形成/扩张/外交/发现）由 JSON + 表达式 Mod 驱动，AI 与玩家共用。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 用“事件驱动/解析层 + 可选固定步长微观层”双轨时间模型，别用逐帧遍历 8 万格。
- 第一天就用局部确定性 RNG（位置+日期+purpose 哈希）与守恒的成对 delta 记账，配 SaveLoad 同 seed 回归。
- 用归一化影响力向量表达多政体并存/边疆/文化语言传播；把“宣称（核心区）”与“实际迁徙定居”拆两步。
- 科技树做成“发现（事件解锁）→ 知识（整数 0..上限）→ 活动/技能 → 承载量”的数据表，不要硬编码 switch。
- 历史事实（编年史、人物、重大事件）必须持久化；本项目只有瞬态 toast，自研需自建 Chronicle。
- 渲染用脏格增量更新 + 叠加层可观察位过滤，避免整图重绘。

## 局限与未验证项
- 未运行 Unity 工程；`SaveLoadTest` 是否通过、1000 年/秒实际帧率/内存、`MaxSupportedDate=long.MaxValue` 可跑多远均未实测。
- `Manager.cs` 约 50%、`GuiManagerScript.cs` 约 35%、`World.cs` 约 80%、`CellGroup.cs` 约 75% 已读；`Language.cs` 只读前 330 行+方法表；`Modding/Entities|Expressions` 百余小类未逐类核对；`Modding033` 旧栈、3D、编辑器面板未通读（详见 `READING_LOG.md` 与 `APPENDIX.md` §G）。
- 部分 bug 影响量级（行政成本覆盖、prominence 漂移、文化不守恒、`PolityProminence` 并列决断受字典顺序影响）为静态推断，未运行验证。

## 关键源码路径
- `Assets/Scripts/WorldEngine/World.cs:2551` — `GenerateTerrain` 9 步生成管线总表；`:1271/1347/1498` — 事件循环
- `Assets/Scripts/WorldEngine/Groups/CellGroup.cs:1112/1345/1706/2265/2393/3094` — 更新周期、迁徙、人口、prominence 结算
- `Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390/632/960` — 承载量、迁徙目标价值、局部 RNG
- `Assets/Scripts/WorldEngine/Polities/Polity.cs:921/1347`、`Polities/Tribe.cs:35/83`、`Factions/Faction.cs:415/487` — 政体/氏族机制
- `Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:318/411/493`、`Cultures/PolityCulture.cs:42`、`Cultures/Knowledges/CellCulturalKnowledge.cs:149` — 文化与语言
- `Assets/Scripts/WorldEngine/Events/Event Generation/EventGenerator.cs:136/268/386`、`Decisions/Decision Generation/ModDecision.cs:191`、`DecisionLoader.cs:64` — 数据驱动决策/事件
- `Assets/Scripts/2D/GuiManagerScript.cs:555/685/2654`、`Assets/Scripts/WorldEngine/Manager.cs:2624/5169` — 主循环、预算、渲染、Mod 加载
- `Mods/Base/Decisions/clan_split.json`、`Mods/Base/Events/decisionEvents.json`、`Mods/Base/Events/discoveryEvents.json` — 内容实例

## 置信度与推荐精读指数
- 置信度：高（核心循环、生成管线、文化/政体/迁徙/Mod 决策/存读档均有分段精读与 70+ 条锚点交叉验证；高性能/线程与部分 UI 子系统为关键段阅读，见 READING_LOG） | 精读指数：★★★★★ | 原文报告：`reports/03-worlds/REPORT.md`（约 18,300 中文字）；配套 `ESSENCE.md`（18 条精华）、`APPENDIX.md`（A–H）、`READING_LOG.md`（73 行台账）、`notes/`（7 篇 Agent Note，verify=ok）
