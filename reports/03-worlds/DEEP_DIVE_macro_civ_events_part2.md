# Worlds 子系统二次深挖（下篇）：数据驱动决策/事件 DSL、世界生成 9 步管线与脏格渲染、字段表、迁移蓝图与避坑清单

- 承接 `DEEP_DIVE_macro_civ_events.md`（§0–§3）。本文覆盖专项主题 4、5、6。
- 路径与标注约定同前：锚点相对 `repos/03-worlds/`；未以 `Assets/` 开头的 `Events/...`、`Decisions/...`、`Modding/...`、`Cultures/...`、`Territories` 类路径均相对 `Assets/Scripts/WorldEngine/`；`文件名:行号` 简写同前，可在仓库中按唯一文件名定位，`[推断]` 为静态推导未运行验证，`[归纳]` 为跨代码归纳。
- 证据口径：只读源码与 `Mods/Base` 数据文件，未启动 Unity。

---

## 4. 数据驱动决策/事件 DSL：AI 与玩家共用的一套表达层

### 4.1 加载管线：目录 → JSON → 强类型表达式对象

Mod 加载入口在 `Manager.LoadMods`（`Assets/Scripts/WorldEngine/Manager.cs:5169-5226`）：重置各静态注册表后遍历 `Mods/Base` 与 `ActiveModPaths`；先读 `version.json` 的 `loader_version`（Base 为 `"0.3.4"`），据此走 `LoadMod034` 或 `LoadMod033`。`LoadMod034`（`Manager.cs:5274-5294`）把总进度按 11 段均分，依次加载以下目录：

```
Layers / Biomes / Adjectives / RegionAttributes / Elements /
Preferences / Discoveries / Events / Actions/Categories / Actions / Decisions
```

`TryLoadModFiles`（`Manager.cs:5230-5254`）枚举 `*.json` 并逐个调用对应 Loader；`LoadEventFile`/`LoadDecisionFile` 采用“同 id 覆盖、否则新增”的字典合并语义（`Events/Event Generation/EventGenerator.cs:94-104`、`Decisions/Decision Generation/ModDecision.cs:75-87`）。所有 JSON 用 Unity `JsonUtility.FromJson<T>` 读入与 C# 字段同构的中间类（`EventLoader.cs:45-71`、`DecisionLoader.cs:64-90`、`ActionLoader.cs:50-72`），再用 Builder 把字符串表达式编译成强类型对象。

**没有 `JsonUtility` 以外的模式校验**：字段缺失 = 默认值（`null`/`false`/`0`），必填项在 `Create*` 中手工检查并抛 `ArgumentException`（`EventLoader.cs:78-112`、`DecisionLoader.cs:328-405`、`ActionLoader.cs:95-120`）。错误信息包装成“Failure loading decision #i in file: ...”并在 Loader 层加索引上下文（`DecisionLoader.cs:64-88`）。

### 4.2 三种定义文件的结构

**事件（`EventLoader.LoadedEvent`，`EventLoader.cs:24-35`）**，继承 `Context.LoadedContext`（`Modding/Contexts/Context.cs:49-63`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `id` / `name` | string | 唯一 ID（注册表键）；UI 名称 |
| `target` | string | `"group"` 或 `"faction"`（`EventGenerator.cs:29-30`）；决定生成器子类 |
| `assignOn` | string[] | 13 类钩子声明，可带参数（见 §4.4） |
| `assignmentConditions` | string[] | 挂载时条件（`bool` 表达式） |
| `triggerConditions` | string[] | 到期触发前二次条件（`bool` 表达式） |
| `timeToTrigger` | string | 延迟（`float` 表达式，单位天） |
| `effects` | string[] | 效果表达式（须为 `IEffectExpression`） |
| `repeatable` | bool | 触发后是否重置并重新挂载 |
| `properties`（继承） | `{id,value}[]` | 上下文内命名的只读属性实体（惰性求值） |
| `enableDebugLog`（继承） | bool | 调试输出开关 |

**决策（`DecisionLoader.LoadedDecision`，`DecisionLoader.cs:24-60`）**：`id`、`name`、`target`（当前只接受 `"faction"`，`ModDecision.cs:37-44`）；`parameters[]`（`{id,type,defaultValue}`）；`description[]`（`{id,text,conditions}`，可选段）；`options[]`（`{id,text,conditions?,weight?,effects[],allowedGuide?}`）；`debugPlayerGuidance`；继承 `properties`/`enableDebugLog`。Option 内 `effects[]` 为 `{id,text,result,conditions?,properties?}`，其中 `result` 是效果表达式（可空）。

**动作（`ActionLoader.LoadedAction`，`ActionLoader.cs:19-37`）**：`id`、`name`、`target`、`category`（必须在已加载的 `ActionCategories` 中）、`accessConditions[]`、`executeConditions[]`（`{condition,info}`，`info` 是 ModText 说明）、`effects[]`。动作是“玩家/外部触发的一次性操作”，与决策共享 `ModAction`/效果表达式层。

**参数与类型**：`CreateParameterEntity`（`DecisionLoader.cs:233-326`）支持 `group`、`group_collection`、`faction`、`polity`、`cell`、`agent`、`region`、`string`/`text`、`number`、`boolean` 等；标量参数可用 `defaultValue` 字符串，实体参数无默认值且必须由调用方传入。`ModDecision.InitEvaluation`（`ModDecision.cs:127-186`）每次评估先 `Reset()`（清空属性懒求值缓存、重置选项/描述段），设置 `Trigger` 与 `SourceContext`，并把参数值表达式按位置 `Set` 到参数实体；若调用方少传且参数无默认值则抛异常（`:158-163`）。

### 4.3 表达式系统：正则递归下降、强类型与求值语义

`ExpressionBuilder.BuildExpression`（`Modding/Expressions/ExpressionBuilder.cs:8-85`）按下面的顺序尝试匹配（正则集中定义在 `Modding/ModParseUtility.cs:12-339`）：

1. **二元运算**（`:25`，`BuildBinaryOpExpression`，`:356-413`）；
2. **一元运算**（`:36`，`BuildUnaryOpExpression`，`:337-354`，仅 `-`、`!`）；
3. **访问器 / 参数化属性 `[paramIds](args)`**（`:49`，`BuildAccessorOpExpression`，`:87-145`）；
4. **括号内部表达式**（`:61`，递归 `BuildExpression`）；
5. **基础字面量/标识符/文本**（`:68`，`BuildBaseExpression`，`:415-449`）。

二元运算在语法上**右结合且没有优先级**：`Modding Guide/Guides/expression_operators_guide.md:12-13` 明确写着“运算符右侧的表达式被视为单个子表达式，按从右到左求值”，所以 `5 * 1 + 1` 会被解析为 `5 * (1 + 1)`。这不是 bug 而是文档化设计，却极易让 Mod 作者与自研实现踩坑；若要迁移，建议标准优先级 + 左结合，并提供一个显示括号的解析器。

**函数表**（`ExpressionBuilder.cs:304-326`）：`lerp`、`percent`、`saturation`、`normalize`、`random`、`max`、`min`、`clamp`、`get_probability_adjective`、`number`。`number(...)` 把数字转成数字字符串/格式化；`random()` 见下。未识别的带括号标识符抛 `Unrecognized function identifier`；不带括号的标识符降级为固定字符串字面量（`:328-331`）。

**类型检查在编译期**：`BuildValueExpression<T>` 把 `IExpression` 校验为 `IValueExpression<T>`（`ValueExpressionBuilder.cs:10-46`），类型不匹配在加载时抛异常；条件表达式统一编译为 `IValueExpression<bool>`，效果编译为 `IEffectExpression`（`ExpressionBuilder.cs:451-481` 仅接受 `IEffectExpression`，否则抛异常）。这套“加载期类型校验 + 运行期无反射求值”的路线性能好、错误早暴露，值得照抄。

**ModText**：字符串中 `''...''` 是字面短语，`<<表达式>>` 内嵌求值并格式化（`ModParseUtility.cs:64-89`，`Modding Guide/Guides/expressions_guide.md:18,64`）。描述段 `Description.Text` 就是 `ModText`（`Modding/Descriptions/Description.cs`），因此“给玩家看的句子”也走同一表达式引擎，实现同一决策在 AI 与玩家 UI 下文本一致。

**属性实体与惰性求值**：`Context.Initialize` 把 `LoadedContext.properties` 逐个 `PropertyEntityBuilder.BuildPropertyEntity` 注册为实体（`Context.cs:79-111`）；`PropertyEntity<T>.Value` 首次读取才计算表达式并缓存（`Modding/Entities/Property Entities/PropertyEntity.cs:4-48`，`_evaluated` 标志），`Context.Reset()` 对每个 `IResettableEntity` 调 `Reset()` 清缓存（`Context.cs:113-118`）。所以决策 JSON 里一长串 `properties`（见 `clans_split.json` 的 `enough_authority` 等 9 项）只在真正被条件/文本/权重引用时才求值，且一次评估内只求一次。

**随机函数与“迭代偏移”**：`RandomFunctionExpression`（`Modding/Expressions/NumericExpressions/RandomFunctionExpression.cs:10-64`）在**构造时**调用 `_iterOffset = c.GetNextIterOffset()`；`GetNextIterOffset` 沿父上下文链一直上溯到根并 `_currentIterOffset++`（`Context.cs:126-134`）。`Value` 求值时调用 `_context.GetNextRandomFloat(_iterOffset + _context.GetBaseOffset())`；对 `ModDecision`，`GetNextRandomFloat` 直接委托给目标派系（`ModDecision.cs:90-96`），`GetBaseOffset = Target.Faction.GetHashCode()`（`:96`）。后果：

- 同一决策、同一天、同一目标，**多次求值同一 `random()` 表达式得到相同值**（因为域随机只取决于 日期+格+偏移，不消耗序列）；同一评估内两次出现 `random(a,b)` 因为是两个不同表达式节点、各有不同 `_iterOffset`，所以值不同。
- `_iterOffset` 取决于 JSON 中 `random()` 表达式的**解析顺序**（含条件、权重、描述、效果中所有嵌套表达式）；在某个条件里加/删一个 `random()` 会改变后续所有 `random()` 的偏移，从而改变同一天的所有随机结果。跨版本改 Mod 会改变随机序列，但不改 Mod 时是可重放的。`[推断]`

### 4.4 钩子（`assignOn`）与事件生命周期：订阅而非轮询

`EventGenerator` 把 13 类钩子声明为字符串常量（`Events/Event Generation/EventGenerator.cs:15-27`）：`spawn`、`event`、`status_change`、`contact_change`、`core_highest_prominence_change`、`region_accessibility_update`、`guide_switch`、`polity_count_change`、`core_count_change`、`core_group_prominence_value_falls_below`、`knowledge_level_falls_below`、`knowledge_level_raises_above`、`gained_discovery`。`Initialize()`（`:136-219`）解析 `assignOn` 字符串（`ModParseUtility.AssignOnRegex`，`ModParseUtility.cs:295-298`），按 `identifier[:value1,value2]` 分派到对应子类的 `SetToAssignOn*` 注册到静态回调列表；不支持的钩子组合（如 CellGroup 目标不支持 `status_change`）在子类实现里抛异常。这就是“事件驱动”在 Mod 层的落地：**没有全局扫描所有事件的循环**，是领域对象在状态变化时主动调用已注册生成器列表。

**挂载与触发**：

- `TryGenerateEventAndAssign`（`EventGenerator.cs:386-419`）：先查 `EventSetFlag = Id + "_set"`（`:137`），已挂则跳过；再按 `CanAssignEventToTarget`（检查 `AssignmentConditions`，`:239-266`）与 `TryGenerateEventAndAssign` 流程创建具体 `CellGroupModEvent`/`FactionModEvent`/`PolityModEvent`，用 `CalculateEventTriggerDate`（`:320-356`）算 `targetDate = CurrentDate + (long)timeToTrigger + 1`（`timeToTrigger <= 0` 或超 `MaxSupportedDate` 返回 `long.MinValue`），并立刻设置 `EventSetFlag` 防止同一目标重复挂载；重复挂载的清除在 `ModEvent.DestroyInternal`/`Cleanup` 中完成，`repeatable` 时则 `Reset` 后重新挂载（`CellGroupModEvent.cs`/`FactionModEvent.cs` 的 `TryReasignEvent`）。
- 到期时 `World.EvaluateEventsToHappen` 调 `CanTrigger()`：`CellGroupModEvent` 等转发到 `generator.CanTriggerEvent`（`EventGenerator.cs:268-318`），重新检查目标合法性、`AssignmentConditions` 与 `TriggerConditions`；随后 `TriggerEvent`（`:361-380`）给每个 `IEffectExpression` 设 `Trigger`（来源事件）并 `Apply()`；之后事件销毁（或 repeatable 重挂）。
- 阈值型钩子是**边沿触发 + 记忆集合**：例如知识阈值钩子，只有在“先前值 >= 阈值（加入 watch 集合），现在跌破阈值（移出并返回 true）”这一跃迁时刻才产出生成器事件，而不是每个更新日都重新评估；这避免了每个 tick 扫描所有阈值事件。具体集合与判断在 `CellGroupEventGenerator.cs:134-179`、`FactionEventGenerator.cs` 的同名方法。

### 4.5 决策：AI 加权随机与玩家对话框共用同一份定义

`ModDecision.AutoEvaluate`（`Decisions/Decision Generation/ModDecision.cs:191-294`）的 AI 路径：

```
for i in Options:
    weight = 0
    if option.AllowedGuide != GuideType.Player && option.CanShow():
        weight = option.Weight?.Value ?? 1
        if weight < 0: throw
    cumulative[i] = cumulative[i-1] + weight
if total <= 0: throw
randValue = GetNextRandomFloat(_randomOffset) * total     // _randomOffset = IdHash = id.GetHashCode()
while cumulative[chosen] < randValue: chosen++
foreach effect in chosen.Effects:
    effect.Result.Trigger = Trigger; effect.Result.Apply()
```

要点：

- **玩家与 AI 同源**：`Option.CanShow()` 只检查条件表达式（`OptionalDescription.cs:25-49`），`AllowedGuide` 过滤只在 AI 路径排除 `Player` 专用选项；玩家路径则是对话框把 `AllowedGuide == Simulation` 的选项过滤掉（`2D/ModalPanels/ModDecisionDialogPanelScript.cs:28-59`）。同一 `weight` 表达式在 AI 路径参与加权，在玩家路径只用于显示/记录，不限制玩家选择。
- **玩家路径暂停**：`GuiManagerScript.TryResolvePendingDecisions`（`2D/GuiManagerScript.cs:2654-2688`）里，目标派系处于玩家引导（`targetFaction.IsUnderPlayerGuidance`）时调用 `RequestModDecisionResolution`（`:2690-2714`），弹出对话框并 `EventStopSimulation()`（内部走 `PlayerPauseSimulation`/`InterruptSimulation` 那套暂停链），返回 `false` 让 `World` 的模拟循环 `break`。玩家点击选项后把 effect 入队 `world.AddEffectToResolve`，恢复速度并 `TryResolvePendingEffects`（`:2808-2834`）。若 effect 需要玩家选择（`InputRequest`，如 `request_selection`），`HandleInputRequest`（`:2836-2875`）再挂起一次，等选区完成。`DelayedSetEntity<T>`（`Modding/Entities/Utility Entities/DelayedSetEntity.cs`）是“等输入再赋值”的承载：`Set(T)` 保存；`Reset` 使 `_needsToSatisfyRequest` 为真；请求结果通过 `SetRequestResult` 回填并满足；`_tryRequestGenMethod` 在求值时产生 `InputRequest`。
- **决策优先级队列**：`World.AddDecisionToResolve`（`World.cs:2208-2224`）把 `DecisionTriggerPriority.Decision`（`"decision_prio"`）入高优先级队列，`Action`/`Event` 入低优先级队列；`PullModDecisionToResolve` 先高后低。但 `TriggerDecisionAttribute.Apply`（`Modding/Entities/Attributes/Faction Entity Attributes/TriggerDecisionAttribute.cs:59`）把 `triggerPrio` 硬编码为 `DecisionTriggerPriority.Decision`，另外两个常量（`Action`、`Event`）只在枚举/校验中出现，没有任何生产路径使用——优先级分层目前是“预留但不生效”的。`[归纳]`
- **触发方式**：Mod 效果/事件通过 `target.trigger_decision("decision_id", args...)` 属性；`TriggerDecisionAttribute` 校验决策存在并调用 `ModDecision.Set` → `targetFaction.World.AddDecisionToResolve(initializer, "decision_prio")`。

**示例解读**（`Mods/Base/Decisions/clan_split.json`，决定性片段）：

```json
{ "id": "enough_authority",
  "value": "target.preferences.authority >= (-target.leader.charisma * 0.4)" },
{ "id": "option_allow_split", "conditions": ["can_prevent_split"],
  "weight": "1 * target.preferences.authority * target.leader.wisdom",
  "effects": [{ "result": "target.split(new_core_group, random(min_inf_percent_to_transfer, max_inf_percent_to_transfer), random(min_new_clan_relationship, max_new_clan_relationship))" }] }
```

其中 `random(a,b)` 的两个 `random` 节点各自持有构造期分配的 `_iterOffset`（顺序按解析出现的先后），每次评估在派系局部 RNG 上取两个不同偏移的值；`target.split(...)` 是 `FactionEntity` 上的效果属性。`tribe_region_expand.json` 则演示参数默认值（`chance_of_making_attempt` 默认 `"1"`）与“效果可空的反向选项”（`option_prevent_expansion` 只有 `weight`、没有 `effects`）。

### 4.6 DSL 层的坑与设计取舍

- **字符串哈希进入持久化 RNG 偏移**：`EventGenerator.IdHash = id.GetHashCode()`（`EventLoader.cs:138`）、`ModDecision.IdHash = id.GetHashCode()`（`ModDecision.cs:45-47`）、`ModAction` 同类逻辑。见 §1.5 的跨运行时风险。
- **`allowInputRequesters` 在数组构建重载里丢失**：`ValueExpressionBuilder.BuildValueExpressions<T>` 的签名接收 `allowInputRequesters`，但内部调用 `BuildValueExpression<T>(context, expStr)` 未透传（`ValueExpressionBuilder.cs:67-80`）。目前事件/决策的条件数组都不需要 input requester，而单条 `result` 路径使用了三参重载（`DecisionLoader.cs:150-154`），所以现有功能未受影响，但这是一个隐蔽的不一致；条件里若写 `request_selection` 类属性会走默认拒绝行为。`[推断]`
- **决策 target 只支持 faction**：`ModDecision` 构造时硬校验 `targetStr != "faction"` 抛异常（`ModDecision.cs:37-44`）；Mod 作者无法直接对 group/polity 发起“带对话框的决策”，只能通过 faction 代理或事件+效果。这是能力边界而非 bug。
- **随机可重放但“局部”**：表达式随机完全由（目标派系哈希 + 表达式构造序偏移 + 日期 + 格坐标）决定；好处是读档一致、AI 决定可回放，坏处是 `random()` 在条件/权重/描述中解析顺序变化会整体漂移（见 §4.3）。迁移建议：把每个随机表达式的偏移在加载时按“稳定路径”（决策 ID + 选项 ID + 效果 ID + 第 n 个 random）分配，或在评估时维护显式计数器。

---

## 5. 世界生成 9 步管线、地图分层与增量脏格渲染

### 5.1 9 步管线：精确的阶段与进度

常量 `TerrainGenerationSteps = 9`（`World.cs:70`），`StartInitialization` 中 `_progressIncrement = (max - _accumulatedProgress) / TerrainGenerationSteps`（`World.cs:543-565`）。`GenerateTerrain(GenerationType, Texture2D)`（`World.cs:2551-2646`）根据 `GenerationType` 位标志选择“全新生成/高度图导入/再生”分支，实际阶段如下：

| # | 阶段 | 函数（锚点） | 关键内容 |
|---|---|---|---|
| 0 | 噪声偏移与大陆 | `GenerateRandomNoiseAltitudeOffsetsAndContinents`（`World.cs:2817-2831`）+ 温度/降雨偏移 | 为各层 Perlin 噪声抽取偏移与 `NumContinents=15` 的大陆中心/宽度；**此步不递增进度** |
| 1 | 海拔 | `GenerateTerrainAltitude`（`World.cs:3243-3350`）/ `GenerateTerrainAltitudeFromHeightmap` / `RegenerateTerrainAltitude` | 大陆位势 + 噪声 + 山脉碰撞（`GetMountainRangeFromContinentCollision`，`:3352-3417`）→ 归一化到 `[MinPossibleAltitude=-15000, MaxPossibleAltitude=15000]` |
| 2 | 温度 | `GenerateTerrainTemperature`（`World.cs:4347-4392`） | 纬度正弦 + 海拔递减 + 噪声起伏，平均 13.7℃ |
| 3 | 降雨 | `GenerateTerrainRainfall`（`World.cs:3727-3745` + 单格 `:3642-3725`） | 海陆距离/海拔/风带 + 噪声；`ResetRainfallDependencies` 清依赖 |
| 4 | 流域排水 | `SetCellsToEvalForDrainange`（`:4100-4112`）→ `GenerateDrainageBasins`（`:4130-4241`） | 见 §5.2 |
| 5 | 起伏度 | `CalculateTerrainHilliness`（`World.cs:4330-4345`） | 邻域海拔差斜率；`HillinessSlopeFactor=0.01`（`TerrainCell.cs:67-78`） |
| 6 | 图层 | `GenerateTerrainLayers`（`World.cs:4521-4527`；逐格 `:4626-4779`） | 数据驱动 `Layer` 软隶属度 |
| 7 | 生物群系 | `GenerateTerrainBiomes`（`World.cs:4529-4575`；单格 `:4529-4575` 重载） | 软隶属度归一化，写 survivability/foraging/accessibility |
| 8 | 可耕性 | `CalculateTerrainArability`（`World.cs:4438-4471`） | biome 可耕性 × 起伏度 |
| 9 | 初始人类分布 | `GenerateRandomHumanGroups`（`World.cs:2673-2721`） | 在 `FinishInitialization` 之后由 `Manager` 调用；**这里补上第 9 次进度**（`World.cs:2696`） |

**增量发现 2（8+1 进度）**：`GenerateTerrain` 内部通过各子函数累加 8 次 `_accumulatedProgress += _progressIncrement`（海拔/温度/降雨/流域/起伏度/图层/生物群系/可耕性），第 1 步（大陆/噪声偏移）不累加；`TerrainGenerationSteps=9` 的第 9 格由新世界流程中的 `GenerateRandomHumanGroups` 的 `_accumulatedProgress += _progressIncrement` 补齐（`World.cs:2696`）。因此“9 步”在实现上不是 9 个函数并列，而是“8 个地形阶段 + 1 个初始人口阶段”。`[归纳]`

进入/退出流程：`StartInitialization` 初始化 400×200 个 `TerrainCell`、`Random.InitState(Seed)` 经主线程任务队列调用（`World.cs:543-565`，`Random.InitState(Seed)` 在 `:560-564`，`Manager.EnqueueTask` 见 `Manager.cs:889-960`），`FinishInitialization` 收尾（`World.cs:567-578`）。生成可指定高度图（`readme.md` 有高度图说明），也可调用 `Regenerate` 仅重算温度/降雨/流域等（`World.cs:2648-2660`）。

### 5.2 关键公式与数据驱动分层

- **流域（最重的一步）**：`GenerateDrainageBasins`（`World.cs:4130-4241`）用 `BinaryHeap`（`Assets/Tools/Scripts/BinaryHeap.cs:6-198`，分块数组 + 懒重排 `_balanced`、`InsertFromTop`）按 `OriginalAltitude` 做优先队列，逐格把水汇到最低邻格；边上用 `Mathf.Pow(diff, 2.5f)` 重排/累积流量；`GetChannelledAltitude`（`World.cs:3846-3923`）带“填洼”逻辑（最大深度 5）避免局部盆地死循环；`CalculateWaterLoss`（`World.cs:4243-4262`）按流量衰减；`DrainModifyCell`（`World.cs:4264-4277`）按流量侵蚀/沉积改写地形；`DrainToNeighbors`（`:3927-4082`）是单格排水核心。一次全图排水是 O(N log N) 级（80,000 格），是生成阶段的性能主项。
- **图层**（`CalculateLayerValue`，`World.cs:4752-4779`）：`value = altFactor * waterFactor * tempFactor * noiseFactor`，任一因子 ≤0 即短路返回；最后 `Clamp01(value) + offset`。`Layer` 定义（JSON `Mods/Base/Layers`）给出 `MinAltitude/MaxAltitude`、`MinFlowingWater/MaxFlowingWater`、`MinRainfall/MaxRainfall`、`MinTemperature/MaxTemperature`、`NoiseScale`，以及饱和斜率（`AltSaturationSlope` 等）。各因子共同形状是“在范围内先线性升到 0.5 再对称下降，乘斜率后 ×2 并截断”。注意两处实现不对称：`CalculateLayerAltitudeFactor` 与 `CalculateLayerTemperatureFactor` 末尾是 `Mathf.Min(1, factor*2)`，而 `CalculateLayerWaterFactor` 是 `Mathf.Max(1, waterFactor*2)`（`World.cs:4675-4749` 区间），即水因子的下限被钉在 1 而不是 0——这意味着只要格子在湿度区间内，水因子不会把该层压到 1 以下，而越界的格子返回 -1 短路。`[归纳]`（是否故意未知）
- **生物群系软混合**（`GenerateTerrainBiomes`，`World.cs:4529-4575`）：对每个 `Biome` 调 `CalculateBiomePresence`（`World.cs:4950-4975`），它连乘 `AltitudeFactor *（非 sea 的）WaterFactor * TemperatureFactor * LayerFactor`，任一 ≤0 即返回；把所有正 presence 求和后归一化为相对存在度 `relPresence`，写入 `BiomeAbsPresences`/`BiomePresences` 并加权：
  - `Survivability = Σ relPresence * biome.Survivability`，再乘 `(1 - clamp01(Altitude / MaxPossibleAltitude))`；
  - `ForagingCapacity = Σ relPresence * biome.ForagingCapacity`；
  - `BaseAccessibility = Σ relPresence * biome.Accessibility`，再乘 `(1 - Hilliness)` 并赋给 `Accessibility`。
  这就是 §3.3 承载量公式中 `GetBiomePresence`、`ForagingCapacity`、`Accessibility` 的来源：**一个格子不是单一生群系，而是多个群系的凸组合权重**；`GetBiomePresence(biomeId)` 取的是归一化后的相对存在度。`sea` trait 的群系跳过水因子（`World.cs:4959-4961`）。`Biome` 数据来自 `Mods/Base/Biomes/biomes.json`（字段包含海拔/温度/降雨/层约束、`ForagingCapacity`、`Survivability`、`Arability`、`SkillId`、`Traits` 等），因此生态完全数据驱动，地图图层与群系都可 Mod 化。
  - `CalculateTerrainArability`（`World.cs:4438-4471`）：`Arability = (1 - Hilliness) * Σ relPresence * biome.Arability`（`CalculateCellBaseArability`，`:4626-4645` 附近）。`UpdateTerrainAttributes` 里的 `ArabilityModifier`/`AccessibilityModifier` 可在后续被效果抬高（`CellGroup.cs:2070-2101`：`base + (1-base)*modifier`）。
- **笔刷编辑的增量重算**：`ModifyCellAltitude`（`World.cs:2947-2990`）更新 `_cellsToRegen`/`_cellsToInit`、把受影响格加入 `RainfallDependentCells` 与邻居；`FinishTerrainGenerationForModifiedCells`（`World.cs:3120-3154`）负责收尾。**已知未接线**：`PerformTerrainAlterationDrainageRegen` 被标注 TODO unused（`World.cs:2992-3029` 的 `:2994`），且 `FinishTerrainGenerationForModifiedCells` 里调用 `AddToDrainageRegen` 的那行被注释（`World.cs:3134`）。因此编辑器抬高/降低地形后不会增量重算流域（`AddToDrainageRegen` 本体仍在 `World.cs:3072-3118`），是功能缺口而非优化。

### 5.3 脏格标记与纹理更新：CPU 增量、GPU 全量

**脏格标记**由 `CellUpdateType` / `CellUpdateSubType` 位标志表达（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:19-49`）：`Cell`/`Group`/`Territory`/`Region`/`Route`/`CellEdge` 等类型，配 `Terrain`/`Culture`/`PopulationAndCulture`/`MembershipAndCore`/`Region`/`Access` 等子类型。`CellGroup` 与 `World` 侧在改状态时 `|=` 对应标志，然后 `Manager.AddUpdatedCell(Cell, type, subtype)`。

**过滤**：`Manager.ValidUpdateTypeAndSubtype`（`Manager.cs:1139-1167`）先看 `_displayRoutes` 与 `Route`，再要求 `(_observableUpdateTypes & type) != None` 且 `(_observableUpdateSubTypes & subtype) != None`；当 `_planetOverlay == PlanetOverlay.General` 时只放行 `Territory + MembershipAndCore` 与 `Group + Culture` 两类组合。观察者切换覆盖层时通过 `SetObservableUpdateTypes` / `SetObservableUpdateSubtypes`（`Manager.cs:1741-1850`）批量设置掩码；这套掩码让“只关心政体归属的视图”不重算无关格。

**入集合**：`AddUpdatedCell`（`Manager.cs:1175-1191`）把格加入 `UpdatedCells`（`HashSet<TerrainCell>`）；若 `subtype` 含 `Terrain` 同时加入 `TerrainUpdatedCells`；若 `CellShouldBeHighlighted(cell)` 加入 `HighlightedCells`。`AddUpdatedCells(Polity, ...)` 会把领土/区域级别的脏格批量展开（`Manager.cs:1198-1236`）。

**纹理更新**：`UpdateTextures`（`Manager.cs:2624-2661`）在每次调用时依次：

1. `UpdateMapTextureColors`（`:2676-2684`）：只遍历 `TerrainUpdatedCells`，对每格 `UpdateMapTextureColorsFromCell`（`:2919-2947`）把该格 `PixelToCellRatio=4` 的 4×4 像素写进 CPU 颜色数组 `_currentMapTextureColors`（`PixelToCellRatio` 常量在 `Manager.cs:160-231` 的常量区，`PoseIdOffset` 等亦在此）。
2. `UpdateMapOverlayTextureColors`（`:2686-2702`）：先遍历 `_lastUpdatedCells` 中不在 `UpdatedCells` 的格，把它们恢复为“无覆盖层”颜色（清除上一帧的高亮/归属描边），再遍历 `UpdatedCells` 写新覆盖层。
3. `UpdateMapActivityTextureColors`（`:2704-2739`）：依赖 `_displayGroupActivity`/`_displayRoutes` 与 `HighlightedCells`，同样处理“旧集合清除→新集合重绘”；`_displayGroupActivityWasEnabled` 记录上一帧开关以触发全清。
4. 若启用动画着色器且当前覆盖层为流域，再更新第四张 `OverlayShaderInfo` 纹理。
5. **真正的上传是全量的**：`_currentMapTexture.SetPixels32(_currentMapTextureColors); ...Apply();` 对三张纹理（必要时第四张）都调用 `SetPixels32` + `Apply()`（`:2642-2661`），`SetPixels32` 复制整个 1600×800 数组，`Apply()` 整张上传 GPU。也就是说“增量”只发生在 CPU 侧的颜色重算与 4×4 像素写入；GPU 上传并未做矩形局部更新。`[推断]` 在每帧都调 `UpdateTextures` 的实现里，这会成为带宽主项（1600×800×4 字节 ≈ 5.12 MB/纹理）。
6. `ResetUpdatedAndHighlightedCells()`（`Manager.cs:2235-2243`）：把 `UpdatedCells` 内容登记为 `_lastUpdatedCells`（供下一帧擦除旧覆盖层），清空 `UpdatedCells`/`TerrainUpdatedCells`/`HighlightedCells`；记录 `LastTextureUpdateDate = CurrentWorld.CurrentDate`。

**这张图与存档/初始化**：`GenerateMapTextureFromWorld` 等（`Manager.cs:3081-3153`）按 `GenerateTextureColorsFromWorld` 一次性生成四张全图颜色数组与 `Texture2D`，尺寸 `WorldWidth*PixelToCellRatio = 1600` × `WorldHeight*4 = 800`，每格写 4×4 像素。存档只保存被修改的格：`World.Synchronize()` 遍历全图但只有 `cell.Modified` 才写 `TerrainCellAlteration`（`World.cs:690-704` 及 `GetTerrainCellAlteration`），`TerrainCell.GetAlteration/SetAlteration`（`TerrainCell.cs:856-897`）记录海拔、降雨、温度、农田、可耕性等被改字段；读档时 `TerrainCellAlteration` 列表回放。

**线程与异步**：`Manager.GenerateNewWorldAsync`/`LoadWorldAsync`（`Manager.cs:1405-1441` 附近）用 `ThreadPool` 在后台复制/生成数据，完成后回到主线程；但 `World.GenerateTerrain` 内部的 `Random.InitState(Seed)` 必须由主线程执行——`World.StartInitialization` 通过 `Manager.EnqueueTask` 排队（`World.cs:560-564`）。`Manager.EnqueueTask`（`Manager.cs:889-960`）在已是主线程时直接执行，否则入队由 `GuiManagerScript.Update` 每帧 `ExecuteTasks(100)` 消费。`ManagerTask<T>`（`ManagerTask.cs`）用于跨线程结果回传，`_layerNoiseOffsets` 的噪声结果以 `ManagerTask<Vector3>` 形式读取（`World.cs:4651-4652`）。

---

## 6. 关键字段表、可迁移设计与避坑清单

### 6.1 核心数据结构字段表

**World（`Assets/Scripts/WorldEngine/World.cs`）**

| 字段 | 类型 | 作用 |
|---|---|---|
| `Seed` | int | 全局局部 RNG 种子（§1.5） |
| `CurrentDate` | long | 当前天数（从 0 起） |
| `_dateToSkipTo` | long | 本次推进目标日期（§1.2） |
| `MaxTimeToSkip` | long | 单次 Evaluate 允许的最大跨度（由速度档映射） |
| `_eventsToHappen` | `BinaryTree<long, WorldEvent>` | 事件队列：键=TriggerDate |
| `EventsToHappen` / `EventsToHappenCount` | `List<WorldEvent>` / int | 存档快照 / 队列计数（注意 §1.3 的 Count 漂移） |
| `_eventsToHappenNow` | 字段 | **未使用**（遗留） |
| `_cellGroups` / `Groups` | `Dictionary<Identifier, CellGroup>` | 全部人口组 |
| `_groupsToUpdate` / `_updatedGroups` | `List<CellGroup>` / `HashSet` | 本日待更新/已更新组 |
| `_groupsToRemove` / `_groupsToPostUpdate_afterPolityUpdates` | 集合 | 更新管线各阶段集合 |
| `_polities` / `_factions` / `_territoriesToUpdate` | 字典/集合 | 政体、派系、待更新领土 |
| `_promsWithCoreDistToCalculate` / `_promsWithCoreDistToDefault` | 集合 | 核心距离 BFS 队列 |
| `_migratingPopulations` | `List<MigratingPopulation>` | 本日已落地迁徙体 |
| `_effectsToResolve` / `_highPrioDecisionsToResolve` / `_lowPrioDecisionsToResolve` | 队列 | 效果与决策队列 |
| `TerrainCells` | `TerrainCell[Width][]` | 400×200 格点 |
| `TerrainCellAlterationList` | 列表 | 存档脏格快照 |
| `Width` / `Height` | const 400/200（Manager） | 网格尺寸 |
| `GenerationType` 相关 | 位标志 | 生成/再生模式 |

**CellGroup（`Assets/Scripts/WorldEngine/Groups/CellGroup.cs`，重点字段）**

| 字段 | 类型 | 作用 |
|---|---|---|
| `ExactPopulation` / `PreviousExactPopulation` | float | 连续人口（§3.1） |
| `Population` | int（属性） | 取整人口 |
| `OptimalPopulation` | int | 承载量（§3.3） |
| `LastUpdateDate` / `NextUpdateDate` | long | 上次/下次更新日期 |
| `UpdateEvent` / `PopulationMigrationEvent` / `TribeFormationEvent` | 事件引用 | 复用的计划事件 |
| `HasMigrationEvent` / `HasTribeFormationEvent` | bool | 事件在位标志 |
| `Culture` | `CellCulture` | 格级文化（偏好/活动/知识/技能/语言） |
| `_polityProminences` / `PolityProminences` | 字典/列表 | 政体影响向量（§2） |
| `_polityPromDeltas` / `_unorgBandsPromDelta` | 字典/float | 待归一化增量 |
| `_polityProminencesToRemove` | 集合 | 待移除 prominence |
| `TotalPolityProminenceValue` | float 属性 | Σ 政体份额（≤1） |
| `HighestPolityProminence` | 引用 | 当前最高（决定领土归属） |
| `MigrationPressure` / `Migration` 相关 | float/标志 | 迁徙压力与事件参数镜像 |
| `Cell` / `FactionCores` / `Polities` | 引用/字典 | 所在格与归属关系 |
| `_cellUpdateType` / `_cellUpdateSubtype` | 位标志 | 下次纹理更新声明的脏类型 |

**TerrainCell（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs`，重点字段）**

| 字段 | 作用 |
|---|---|
| `Position` / `Longitude` / `Latitude` | 坐标（局部 RNG 的 x/y 输入） |
| `Height` / `Width` / `Area` / `MaxAreaPercent` | 几何：赤道 ~10,037 km²，`Area=Height*Width` |
| `Altitude` / `Rainfall` / `Temperature` / `FlowingWater` / `DrainageBasin` | 地形水文 |
| `Hilliness` / `Accessibility` / `BaseAccessibility` / `Arability` / `BaseArability` / `FarmlandPercentage` | 地表属性 |
| `Survivability` / `ForagingCapacity` | 由群系软混合派生 |
| `PresentBiomeIds` / `BiomePresences` / `BiomeAbsPresences` | 群系软隶属度 |
| `LayerPresences` | 图层软隶属度 |
| `Region`（按语言懒取） | 区域归属与可达性 |
| `Group` | 反向引用到人口组 |
| `Neighbors` / `NeighborList` / `NeighborDistances` / `DirectionList` | 邻接与 3D 距离 |
| `Modified` | 是否写入存档 `TerrainCellAlteration` |
| `LocalRandom` 方法族 | 无状态局部 RNG（§1.5） |

**Manager 渲染/更新相关（`Assets/Scripts/WorldEngine/Manager.cs`）**

| 字段/方法 | 作用 |
|---|---|
| `WorldWidth=400`、`WorldHeight=200`、`PixelToCellRatio=4` | 地图与纹理尺寸（1600×800） |
| `_observableUpdateTypes` / `_observableUpdateSubTypes` | 当前视图关心的位掩码（`SetObservableUpdateTypes/Subtypes`） |
| `UpdatedCells` / `TerrainUpdatedCells` / `HighlightedCells` / `_lastUpdatedCells` | 脏格集合与上一帧集合 |
| `_currentMapTexture(Colors)` / `_currentMapOverlayTexture(Colors)` / `_currentMapActivityTexture(Colors)` / `OverlayShaderInfo` | CPU 颜色数组与 GPU 纹理 |
| `UpdateTextures()` | 重算脏格颜色 → 全量 `SetPixels32` + `Apply` |
| `AddUpdatedCell(...)` / `ValidUpdateTypeAndSubtype(...)` | 脏格入口/过滤 |
| `EnqueueTask` / `ManagerTask<T>` | 主线程任务队列 |

### 6.2 可迁移到自研 WorldBox-like 的宏观文明/事件驱动设计

建议按“时间引擎 → 影响向量 → 解析人口 → 数据层 → 渲染增量”分层移植，**取其骨架、换其数据结构**：

1. **时间引擎（必须学）**：
   - 单一“天”为单位的 `long date` + 最小堆事件队列（键 `triggerDate`，值 = 可复用事件对象）；每帧循环 `Advance()`：`while (date < targetDate) { date = min(nextEventDate, date + maxStep); if (event.triggerDate == date) drainSameDayEvents(); UpdateWorld(); }`。把“同日事件先全部处理、再更新”显式写成两阶段。
   - 事件对象接口：`Validate()/CanTrigger()/Trigger()/OnLoad()/Reset(date)`；瞬态周期事件不序列化，由宿主对象按 `nextUpdateDate` 重建（学 `UpdateCellGroupEvent`）；持久事件按 ID 序列化。
   - 暂停/速度：`speedDaysPerSecond` 数组 + `maxStep = ceil(speed*0.02)` 的“单次步长上限”与“每帧真实耗时预算 20ms”的双重夹逼（学 `GuiManagerScript` 的 `_simulationDateSpan` 思路）；输入对话框触发 `InterruptSimulation` 时暂停并保存当前速度档。
   - 切忌照搬：非平衡 BST、`RemoveNode` 不降计数、每次只处理一个事件的“暴击式”树操作。

2. **影响向量（建议学，但要修补守恒性）**：
   - 每格存 `prominence[polity] ∈ [0,1]` + `UB = 1 - Σ`，用“增量 → 归一化”解耦多来源写入；保留 `minPopulation` 阈值（防止微量残留）与“最高者决定归属、语言整格替换”的简单规则。
   - 修补 `offset` 平移：把每个来源写成**带来源/目标的转移记录**（A→B 数量），依次扣减且余额不足时按比例重分配，再做归一化；或者干脆用 logit/softmax 比例的“未归一化权重”存储，只在读取时归一化（`Value = w_i / Σw`），从而天然避免负值（所有权重 ≥0），且每步乘性增减（exp）更接近“文化/政体扩散”的物理直觉。`[推断]` 这是对原设计最值得改的一点。
   - 核心距离用多源 BFS/优先队列在地图图上传播，不要每格重算全图 Dijkstra；行政成本 = `人口 × 份额 × (1 + 距离/常数)` 的乘积形式适合驱动“大帝国边缘成本高 → 分裂”。

3. **解析人口（必须学）**：
   - 用闭式公式 `P(t)` 一步跨任意 `timeSpan`（增长/超载两种分支），配合**自适应下次更新日期**：`span = base + C·random(0..1)·circumstance·populationFactor·prominenceFactor`，设硬下界（如 5 年）与硬上界（如 10 万年）。把“人口 = 连续量、显示 = 取整”与“知识/技能等属性用 `Lerp(cur, target, t/(t+τ))` 的时间因子”统一为可任意跨度求解的形式。
   - 迁徙不要每 tick 做路径搜索：只在组更新时采样邻格/预设海路，生成延迟到达事件；旅行时间由地形/技能/距离的闭式公式算出；到达事件触发时再按当前人口重算份额。
   - 移植时把 `ExactPopulation` 改成 `long`/`double`（避免 1600 万后整数不精确）；把“天数参数注释成 years”这类命名错误在接口层修正。

4. **数据层 DSL（学骨架，改随机与语法）**：
   - JSON 定义 + 加载期编译为强类型表达式树 + `properties` 惰性求值 + 条件/权重/效果/描述共享同一表达式语言 + `GuideType`（Player/Simulation/All）让同一决策同时服务 AI 与玩家对话框，是这套项目最值得复用的模式。
   - 改进点：给随机表达式分配**稳定 ID 偏移**（`decisionId/optionId/effectId/index`）而不是构造序；字符串哈希改为稳定 FNV/SHA 前缀；运算符加标准优先级与左结合（或至少解析时提示括号）；决策 target 泛化到 group/polity（用泛型 `Decision<TTarget>` 或统一 `Entity` 目标）；把 `allowInputRequesters` 参数贯穿所有 Build 重载。
   - 表达式的效果是“对实体属性赋值/调用属性方法”的 imperative 树（如 `target.preferences.authority = random(...)`、`target.split(...)`），在自研实现里应确保每次 `Apply` 前 `Reset` 属性缓存（原实现靠 `InitEvaluation` 的 `Reset`，事件则由新建/重置保证）。

5. **世界生成与渲染（学流程，换数据规模）**：
   - 分阶段生成 + 进度增量（8 地形阶段 + 1 初始人口），每阶段可独立重跑（`GenerationType` 位标志）与高度图导入；群系/图层用 JSON 定义并按“软隶属度”混合，而非硬阈值。
   - 脏格用位标志类型 + 观察者掩码过滤，CPU 侧只重算脏格；GPU 侧强烈建议改为 `Texture2D.SetPixels32` 局部区域/`SetPixelData` 或把整图放在一张渲染纹理上用脏格 quad 更新，避免每帧全量 5 MB 上传（原实现每调用 `UpdateTextures` 都全量 `SetPixels32+Apply`，见 §5.3）。
   - 地形交互编辑后务必把“流域/降雨依赖重算”接上（原代码 TODO unused / 注释掉的 `AddToDrainageRegen` 是明确反例）。

**取舍对照 1：事件队列与时间推进**

| 该做 | 不该照抄 |
|---|---|
| 最小堆/分层时间轮 + 显式“同日批次阶段”，删除/失效用惰性标记 + 定期重建 | 手写非平衡 `BinaryTree`；相等键入左子树造成 LIFO 与读档顺序反转；`RemoveNode` 不维护 `Count`（§1.3） |
| `Evaluate → Trigger all due today → UpdateWorld → jump to next date` 清晰分层，并在 `Update` 开头防重入 | 让 `Update` 依赖外部是否先调过 `EvaluateEventsToHappen` 的隐式契约，以及 `CellGroupCount<=0` 时静默冻结时间（§1.1） |
| 随机用稳定 hash(seed, cellX, cellY, date, domain, stableEntityId)（如 splitmix64） | 24 位置换表取低 8 位 + 字符串 `GetHashCode()` 做持久化偏移（§1.5） |

**取舍对照 2：影响向量与边界**

| 该做 | 不该照抄 |
|---|---|
| 存非负权重/转移记录，读取时归一化；并列最高用稳定排序（如按 polity id）裁决 | `CalculateProminenceDeltaOffset` 全局平移（§2.2）、字典迭代顺序决定最高政体（§2.4/2.5） |
| 边界 = 归属集合的拓扑推导（内/外边界缓存 + 封闭区 BFS），更新时“先 Remove 全部再 Add 全部再 Update” | `RunCensus` 成本赋值覆盖（§2.5）；BFS 核心距离依赖无序 `HashSet` 邻接 |
| 自适应 tick：下界保底、上界封顶、人口/压力/份额共同决定频率 | 把所有“时间跨度”写死成固定 tick 或按帧推进 |

**取舍对照 3：DSL 与文档**

| 该做 | 不该照抄 |
|---|---|
| JSON + 加载期类型校验 + `properties` 懒求值 + 玩家/AI 同源选项与 `AllowedGuide` 过滤 | 右结合无优先级表达式（文档已写明）、构造序分配随机偏移（§4.3/4.5）、`allowInputRequesters` 参数在重载里丢失（§4.6） |
| ModText `<<expr>>` 与效果/条件同引擎，便于本地化与调试 | 把所有随机函数塞进条件/权重/描述共享的隐式构造序；决策只支持 faction 目标（§4.6） |

### 6.3 避坑清单（证据化）

| # | 坑 | 证据锚点 | 影响 / 应对 |
|---|---|---|---|
| 1 | 通用 `RemoveNode` 不递减 `Count`，而 `Synchronize` 以 `removeNodesMarkedForRemoval:true` 调 `GetValues` | `BinaryTree.cs:296-363`；`World.cs:620`；`BinaryTree.cs:415-421` | 存档清理中部失效事件后计数虚高；若续玩到队列耗尽，`Leftmost == null` 而 `Count>0` → 空引用 `[推断]`。修复：`RemoveNode` 补 `Count--` 并更新端点 |
| 2 | 同日事件 LIFO 且读档后顺序可能反转 | `BinaryTree.cs:89-159`（等键入左）；`BinaryTree.cs:365-469`（中序）；`World.cs:2464-2473`（按列表重插） | 同日多事件的触发语义不确定；需稳定 tie-breaker（如加自增序号作第二键） |
| 3 | `EvaluateEventsToHappen` 一次只处理一个事件；`Update` 见当天尚有事件即 `return 0` | `World.cs:1440-1493`；`World.cs:1503-1516` | 设计如此；外层必须循环调用直到无当天事件；自研时注意不要让“处理一半事件”的中间态被外部观察 |
| 4 | `CellGroupCount<=0` 时时间冻结（评估不设 `_dateToSkipTo`，Update 返回 0） | `World.cs:1349-1350`；`World.cs:1500-1501` | 全灭后未来事件永不触发 `[推断]`；自研时用“无组也可推进到下一事件” |
| 5 | `CellGroupEvent` ID = `triggerDate*1e9 + lon*1e6 + lat*1e3 + type`，`triggerDate > 9.22e9` 天溢出 | `CellGroupEvent.cs:45-56`；`World.cs:27`、`:70` | 极长模拟/Mod 下 ID 冲突 `[推断]`；用独立单调 UID 或复合键 |
| 6 | 局部 RNG 仅取坐标低 8 位；offset 相差 256 或经度相差 256 可碰撞 | `TerrainCell.cs:960-977`；`PerlinNoise.cs:67-88`；`Manager.cs:160`（宽 400） | 相关格共享随机流 `[推断]`；自研用 64 位混合哈希并把域/实体/日期充分混入 |
| 7 | `string.GetHashCode()` 进入事件/决策 RNG 偏移 | `EventLoader.cs:138`；`ModDecision.cs:45-47` | 运行时/平台若随机化字符串哈希，跨进程不一致 `[推断]`；用稳定哈希替换 |
| 8 | `calculate_next_update_date`、`prominence`、`Share` 等公式里的 `float` 人口 | `CellGroup.cs:52`（TODO） | >16.7M 后整数不精 `[推断]`；人口改 double/long |
| 9 | `PopulationAfterTime` 注释写 `// in years` 但内部按天 | `CellGroup.cs:2393-2400` | 调用方传参易错；统一单位并写接口注释 |
| 10 | `EvaluateAcculturation` 在核心距离 >√3·1000 时符号翻转（UB 反向吸纳） | `CellGroup.cs:1954-1966` | 远距离格政体份额被 UB 侵蚀，可能非直觉 `[推断]`；当作特性需写进设计文档，或钳制 |
| 11 | `CalculateProminenceDeltaOffset` 自认“not a proper solution” | `CellGroup.cs:2936-2956` | 归一化非守恒，份额分配随最小值漂移（数值反例见 §2.2） |
| 12 | `PolityProminenceCluster.RunCensus` 成本赋值覆盖并自加 | `PolityProminenceCluster.cs:80-81` | 行政负荷随迭代顺序波动、被低估/高估 `[推断]`；改 `+=` |
| 13 | 并列最高份额/并列最近核依赖字典/集合顺序 | `CellGroup.cs:3391-3412`；`PolityProminence.cs:97-109`（注释自认无序） | 领土归属/核心距离可能不确定 `[推断]`；加确定性 tie-break |
| 14 | `TriggerDecisionAttribute` 优先级硬编码 `Decision`，Action/Event 常量未用 | `TriggerDecisionAttribute.cs:6-13, 59`；`World.cs:2208-2224` | 低优先级队列永远为空（除直接调用）`[归纳]`；若需要分层请从效果入口传入优先级 |
| 15 | `ValueExpressionBuilder.BuildValueExpressions<T>` 丢弃 `allowInputRequesters` | `ValueExpressionBuilder.cs:67-80` | 条件数组内无法使用需要输入请求的属性；修复为透传 |
| 16 | `ExpressionBuilder` 右结合、无优先级 | `expression_operators_guide.md:12-13`；`ExpressionBuilder.cs:8-85` | `a * b + c` ≠ 数学直觉；迁移时改标准优先级或强制括号 |
| 17 | 编辑器改地形后不重算流域 | `World.cs:2992-3029`（TODO unused）；`World.cs:3134`（注释掉 `AddToDrainageRegen`） | 地形改变后水系/降雨失真；自研必须接通增量水文重算 |
| 18 | `UpdateTextures` 对三/四张纹理全量 `SetPixels32+Apply` | `Manager.cs:2624-2661` | CPU 增量、GPU 全量；每调用 ≈15 MB 上传 `[推断]`；改局部上传 |
| 19 | `World._eventsToHappenNow`、`CellGroup.MinChangeRate` 等遗留物 | `World.cs:292`；`CellGroup.cs:13-28` | 误导读者；清理或标注 |
| 20 | 迁移事件 `CanTrigger` 里构造了异常但未 `throw` | `Assets/Scripts/WorldEngine/Events/MigratePopulationEvent.cs:139` | 死代码，掩盖“迁移 0 人”错误路径；补日志/返回 false |

### 6.4 一句话总结

Worlds 的宏观文明模拟由三根支柱构成：**事件日历（日期跳跃 + 局部确定性 RNG）** 决定“何时算”；**归一化 prominence 向量（最高者领土 + 时间因子漂移 + 同化/迁徙转移）** 决定“谁的”；**解析人口 + 自适应更新日期**决定“多快算、算多细”。它的数据层（JSON 决策/事件 + 强类型表达式 + 玩家/AI 同源 + 属性懒求值）与“同屏幕脏格用位标志过滤”的渲染分层同样值得迁移；但事件队列的平衡性/计数、随机偏移的哈希与低 8 位、归一化 offset 的非守恒、若干未接线/硬编码分支（行政簇 census、流域增量重算、决策优先级、`allowInputRequesters`）是必须在自研版本中修复或重设的部分。`[归纳]`
