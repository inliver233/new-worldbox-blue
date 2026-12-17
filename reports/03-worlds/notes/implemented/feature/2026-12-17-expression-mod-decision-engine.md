# Agent Note: JSON + 表达式 DSL 的决策/事件引擎（AI 与玩家共用同一份内容）

Status: implemented

## Problem

0.3.3 及以前，几乎所有历史决策（氏族分裂、迁徙、扩张、改善关系、部落邀请氏族加入…）都硬编码在 C# 中。每改一个阈值/权重/条件都要重编译；玩家与 AI 走两套逻辑；Mod 作者无法添加历史规则。`changelog.md:11` 记录 0.3.4 把 “all hard coded decisions into mod scripts”。需要一种既能让 AI 自动求值、又能让玩家在对话框选择、还能由事件在未来某天触发的统一规则格式，且规则必须能读写游戏实体、带随机与权重、生成历史描述文本。

## Decision

- **内容格式**：0.3.4 Mod 把 `Decisions/`、`Events/`、`Actions/`、`Discoveries/` 等 JSON 放在 `Mods/<mod>/` 下，由 `Manager.LoadMod034()` 按固定 11 类目录加载（`Assets/Scripts/WorldEngine/Manager.cs:5274-5294`）；`version.json` 的 `loader_version` 决定走 0.3.4 还是 0.3.3 加载器（`Manager.cs:5256-5272`）。
- **决策（`ModDecision`）**：`target` 目前只接受 `faction`（`ModDecision.cs:37-54`）；JSON 字段映射为 `LoadedDecision{id,name,target,parameters,description[],options[],debugPlayerGuidance}`（`Assets/Scripts/WorldEngine/Decisions/Decision Generation/DecisionLoader.cs:10-60`），`options` 含 `conditions[]`、`weight`、`effects[{properties[], result, text}]`、`allowedGuide`（`:41-52`）。加载期把字符串编译成表达式树：`ValueExpressionBuilder.BuildValueExpressions<bool>` 编译条件（`:120`）、`BuildValueExpression<float>` 编译权重（`:171`）、`ExpressionBuilder.BuildEffectExpression` 编译 `result` 效果（`:150`）；解析用 `JsonUtility.FromJson<DecisionLoader>`（`:69`），加载失败抛带文件名与条目序号的异常（`:78-89`、`:199-211`）。
- **AI 求值**：`ModDecision.AutoEvaluate()` 过滤 `AllowedGuide != GuideType.Player && option.CanShow()` 的选项，取 `Weight.Value`（空则 1，负数抛异常），累计 `totalWeight` 后 `rand = GetNextRandomFloat(_randomOffset) * totalWeight` 线性扫描选中选项并依次 `effect.Result.Apply()`（`ModDecision.cs:191-294`）。随机委托到 `Target.Faction.GetNextLocalRandomFloat`（`:90-96`），因此仍是格子局部确定性 RNG。
- **玩家求值**：`GuiManagerScript.TryResolvePendingDecisions()` 从 `World` 的决策队列弹出 `ModDecisionData`，`decisionToResolve.InitEvaluation(initializer)` 设置目标与参数；若 `targetFaction.IsUnderPlayerGuidance` 则 `RequestModDecisionResolution` 弹 `ModDecisionDialogPanelScript` 并 `EventStopSimulation()`，否则 `AutoEvaluate()`（`GuiManagerScript.cs:2654-2714`）；玩家选完后 `FinishResolvingDecision()` 恢复速度（`:2910-2927`）。参数里可用 `request_selection(...)` 产生 `InputRequest` 让玩家在 Map 上选目标（`GuiManagerScript.cs:2808-2834`）。
- **事件驱动挂接（`EventGenerator`）**：事件 JSON 定义 `target`（`group`/`faction`）、`assignOn`（13 类触发钩子：`spawn`、`polity_count_change`、`core_count_change`、`status_change`、`contact_change`、`core_highest_prominence_change`、`region_accessibility_update`、`guide_switch`、`core_group_prominence_value_falls_below:N`、`knowledge_level_falls_below:k,v`、`knowledge_level_raises_above:k,v`、`gained_discovery:id`，`EventGenerator.cs:15-27`）、`properties`、`assignmentConditions`、`triggerConditions`、`timeToTrigger`、`effects`、`repeatable`。`EventGenerator.Initialize()` 按 `assignOn` 把自身注册进 `CellGroup`/`Faction`/`Polity` 的静态钩子列表（`EventGenerator.cs:136-219`、`CellGroup.cs:35-43`、`Faction.cs:22-29`、`Polity.cs:22-23`）；状态变化时把生成器加入 `_generatorsToTestAssignmentFor`，由 `TryAssignEvents()` 评估 `AssignmentConditions` 后计算 `TriggerDate = CurrentDate + TimeToTrigger + 1` 并 `InsertEventToHappen`（`EventGenerator.cs:239-266`、`:320-356`、`:386-419`）；到期时 `CanTriggerEvent()` 二次校验，通过则依次 `Effects[i].Apply()`（`:268-318`、`:361-380`）。
- **表达式上下文（`Context`）**：每个决策/事件/发现/动作都是 `Context`，持 `_entities: Dictionary<string, Entity>` 与父上下文链，`TryGetEntity` 逐级查找（`Context.cs:69-150`）；`GuideType {Player, Simulation, All}` 决定选项归属（`Context.cs:7-12`）；文本用 `''...''` 与 `<<expr>>` 插值（`ModParseUtility.cs:30-75`）。
- **内容实例**：`Mods/Base/Events/decisionEvents.json`（8 个事件规则）调用 `Mods/Base/Decisions/clan_split.json`/`clan_migration.json`/…（7 个决策）；`Mods/Base/Actions/actions.json` 定义玩家行动（`expand_toward_region`、`perform_influence_demand`、`form_new_tribe` 等），效果同样以 `target.trigger_decision(...)` 进入决策引擎。

## 契约与边界

- `ModDecisionData{Decision, Context SourceContext, IEffectTrigger Trigger, Faction TargetFaction, IBaseValueExpression[] ParameterValues}`（`Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecisionInitData.cs:4-26`）是决策队列元素；`World.AddDecisionToResolve(initializer, triggerPrio)` 按优先级进高/低队列（`World.cs:338-347`、`:2208`）。
- 决策总权重 ≤ 0 时 `AutoEvaluate` 抛异常（`ModDecision.cs:250-258`）——每个决策必须至少有一个 AI 可用选项。
- `ModDecision` 目前只支持 `faction` 目标（`ModDecision.cs:41-43`），想对 polity/group/格 发起决策需要扩展目标实体与 `InitEvaluation` 参数注入。
- 活动/技能/知识的部分 id 仍硬编码（`CellCulturalActivity.cs:39-54`、`CellCulturalKnowledge.cs:83-110`），纯 JSON 无法新增知识类型；发现、AI 偏好、图层、区域属性、要素、biome 则已完全数据驱动。

## Alternatives considered

- **继续硬编码 C# 决策**：类型安全、调试直接、性能最好；但每次平衡调整都要重新编译与发版，玩家/AI 两套逻辑，Mod 作者被挡在门外。被否（`changelog.md:11` 记录了这次“全部转为 mod 脚本”的迁移）。
- **YAML/纯数据表 + 固定字段（不做表达式）**：加载简单、无解析器；但条件/权重/效果千差万别，只能为每种规则写专门 C# 类，重新落回硬编码。被否。
- **内嵌通用脚本语言（Lua/C# Roslyn 脚本）**：表达力最强；但引入运行库/沙箱/性能/热重载与构建复杂度，且 Unity 跨平台（IL2CPP）对动态代码支持有限。被否，改为自研受限表达式 DSL。
- **在 C# 中做“决策模板基类 + 子类”**：与方案一类似但更面向对象；同样无法让 Mod 在无编译环境下扩展。被否。

## Consequences

- **收益**：所有历史规则（分裂/迁徙/扩张/外交/发现/关系）变成内容，平衡调整无需改引擎；AI 与玩家共享选项、条件与效果，差异只在 `allowedGuide` 与选择方式；规则自带描述文本（`description` + `<<expr>>`），历史事件可以叙述化；加载期编译表达式把大量错误前移到启动。
- **代价与已知上限**：① 表达式无静态类型检查，错误在加载或运行期暴露，需要 `enableDebugLog` 与大量调试输出（`Context.cs:24-34`、`:156-170`）；② 自研解析器/求值器 + 百余个 Entity 属性类是长期维护成本；③ 无法在表达式里写复杂循环/状态机，复杂行为要拆成多个事件+决策；④ `WorldEvent` 只有 6 种可序列化类型（`World.cs:143-148`），新事件类型需改引擎；⑤ 纯内容侧的性能取决于 `assignOn` 钩子与静态注册表（见 [事件驱动惰性调度](../architecture/2026-12-17-event-driven-lazy-scheduling.md)），规则爆炸时仍需 LOD。
- **重访信号**：当 Mod 数量/规则数量超过“启动期全量编译”可承受范围时，需要增量加载/热重载与表达式缓存；当需要非 faction 目标（如上帝权力、国家决策、格事件）时，需先泛化 `ModDecision.Target` 类型与 `DecisionLoader.CreateParameterEntity`。
