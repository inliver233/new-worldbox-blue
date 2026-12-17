# Agent Note: 数值修正唯一出口：ModifierPipeline 的写时复制聚合快照与通道常量表

Status: implemented

## Problem

逐鹿把三十余个系统的数值效果（国策、官制、稳定度、腐败、天命、战争、科举……）叠加到宿主原版的数值上：税收、忠诚、兵员上限、人口上限、建筑耐久、攻/防/速/血、稳定度、厌战、腐败、朝贡、外交好感。旧做法是各系统直接改宿主字段或在各自补丁里乘一个系数，结果：

1. **叠加关系不可解释**：玩家看到税收 −15% 时无法回答是哪几条政策/状态各贡献了多少；两处重复乘算也无法察觉。
2. **求值太慢**：每次 `Actor.updateStats` 后置要算 4 个通道（攻/血/速/防），`RefreshKingdom` 又全量重算全军；按注释估算「3000 单位 × 500 计划 × 4 通道 ≈ 600 万次字符串比较」（`Scripts/Gameplay/ModifierPipeline.cs:39-41`）。
3. **线程安全**：`Kingdom.getTaxRateLocal` 会被非主线程调用，两个线程同时看到脏标记、同时重建同一个 Dictionary，抛 `A concurrent update was performed on this collection`（`ModifierPipeline.cs:43-45` 记录的实机回归）。
4. **通道名手写**：历史上有兵部 Buff 因 channel 字符串对不上而整场失效（`Scripts/Gameplay/ModifierChannels.cs:5-7`）。

## Decision

所有数值修正以 `ModifierPlan` 表示，经 `ModifierPipeline` 注册与求值，原生消费点只读管道结果、不各自乘算。求值语义固定为 `result = (base + ΣAdditive) × ΠMultiplicative`（`ModifierPipeline.cs:19-23`）。

### 1. ModifierPlan 与去重注册（`Scripts/Gameplay/ModifierPipeline.cs:7-17, 104-118`）

`ModifierPlan{SourceId, TargetKingdomId, Channel, Additive, Multiplicative, Priority=100, IsReversible=true, Reason}`。`RegisterPlan` 在 `_aggGate` 锁内按 `SourceId + TargetKingdomId` 先删后加（幂等），置脏；`TargetKingdomId` 为空 = 全局计划，非空 = 分国计划。`RemovePlan(sourceId, kingdomId?)` 移除并置脏；`PruneDeadPlans(year)` 每年最多跑一次，删掉目标王国已灭亡的非全局计划，防计划按世纪累积拖慢求值（`ModifierPipeline.cs:122-161`）。

### 2. 写时复制聚合快照（`ModifierPipeline.cs:38-102, 163-197`）

- 写路径全部在 `lock(_aggGate)` 内完成并 `_aggDirty = true`；`_aggDirty` 是 `volatile bool`，`_aggSnapshot` 是 `AggSnapshot{Global, Kingdom}` 引用，赋值原子，读者无锁。
- `EvaluateChannelMultiplier(channel, kingdomId, baseValue)`：若 `_aggDirty` 则 `RebuildAgg()`（锁内双检，只有第一个构建），然后读 `_aggSnapshot` 引用：`snap.Global[channel]` 与 `snap.Kingdom[channel + "|" + kingdomId]` 的 Add 相加、Mult 相乘，返回 `(base + add) * mult`。
- `RebuildAgg` 在锁内把 `_activePlans` 拷贝成数组，按 `channel`（全局）或 `channel|kingdomId`（分国）聚合到私有字典，然后整体发布新快照。**陷阱**：`default(Agg).Mult == 0`，首次插入必须初始化为 `Mult = 1`（`ModifierPipeline.cs:82-84` 注释）；`Multiplicative <= 0` 当 1 处理。
- 回滚开关 `ModifierCacheEnabled=false` 时逐字退回修复前的线性路径（锁内拷贝数组后遍历），供随时对照与排查（`ModifierPipeline.cs:163-181`）。
- 软回滚：`ClearAll()` 清空计划并置 `Suspended = true`，挂起期间 `RegisterPlan` 直接返回、求值恒返回基准值；主循环检测到新世界（年份回退）后 `Resume()` 并 `RehydratePipelineAll()`（`ModifierPipeline.cs:199-217`；`Scripts/Main.cs:143-166`）。

### 3. 通道常量表（`Scripts/Gameplay/ModifierChannels.cs:8-52`）

15 个通道常量集中定义，每条注明语义、单位（加算/乘算）、原生消费方：`city_loyalty_bonus`、`gold_income_multiplier`、`military_readiness`、`diplomatic_opinion_bonus`、`building_health_multiplier`、`civil_exam_efficiency`、`population_growth_speed`、`attack_power`、`defense_power`、`army_speed`、`unit_health`、`stability_bonus`、`war_exhaustion_rate`、`corruption_rate`、`tribute_income`。乘算通道另列 `MultiplierChannels` 集合（税收/军备/建筑/人口/科举 5 个）；加算类通道（忠诚/外交/稳定/防御减伤）写 `Additive`，乘算类写 `Multiplicative`。注释记着 2026-08-17 删掉 7 个零引用规划通道的教训：「死声明留在 MultiplierChannels 集合里会误导后来者以为通道已接线」。

### 4. 消费端（`Scripts/Adapters/NativeModifierPatches.cs:37-249`；`CombatChannelPatches.cs:26-52`）

原生方法 Postfix 读取管道：`LoyaltyModifierPatch`（`LoyaltyCalculator.calculate` 加算 `city_loyalty_bonus`）、`TaxModifierPatch`（`Kingdom.getTaxRateLocal` 乘算 `gold_income_multiplier`）、`MaxWarriorsModifierPatch`、`PopulationCapModifierPatch`、`BuildingHealthModifierPatch`、`OpinionModifierPatch`、`MandateCityCapPatch`（`Kingdom.getMaxCities`）、`CombatChannelPatches.ActorUpdateStatsPatch`（`Actor.updateStats` 的 damage/health/speed/armor 四通道，改 `BaseStats`）。`CombatChannelPatches.RefreshKingdom` 在国策颁布后反射重算全军 stats。

### 5. 可解释性

每条计划带 `Reason`（如「稳定度 65 (税收 +6%)」），`StabilityManager` 每次年度结算注册 `stability_{kId}` 与 `stability_loyalty_{kId}` 两个计划（`Scripts/Domain/StabilityManager.cs:167-195`）；`KingdomStateVm` 的详细公式卡片读取计划来源。`ModifierPipeline` 的 `Priority`、`IsReversible` 字段目前未见消费点 [归纳]。

## Alternatives considered

- **各系统直接改宿主字段 / 在各自 Postfix 里乘系数（不设统一管道）** — 最强论据：零间接层，改动最少，不需要维护通道常量表与管道生命周期。被否：叠加关系不可解释（玩家无法知道哪几条来源贡献了多少）；兵部 Buff 因通道名手写对不上而整场失效；无法做「清空并挂起」的软回滚；原生消费点分散在多个补丁里各乘各的，容易漏。
- **保留线性扫描，不做聚合缓存（只在锁内拷贝数组后遍历）** — 最强论据：没有失效点漏挂的风险（缓存类优化最大的风险是某条写路径忘了置脏，读到旧值且极难复现），代码更短。被否：`Actor.updateStats` 每次调用 4 通道 × 全军重算，注释估算约 600 万次字符串比较；且缓存等价性有测试守护（见 Verification）。保留线性路径作为 `modifier_cache_enabled=false` 的回滚开关。
- **按通道注册独立的事件/委托回调（每系统订阅）** — 最强论据：无中心表，扩展靠订阅。被否：仍然无法做求和/求积聚合与可解释的 Reason；且生命周期（清空/挂起/重水化）会散落到每个订阅者。

## Consequences

- **收益**：所有数值修正是「谁注册了什么常数」的声明式列表，`Reason` 直接可解释；并发读无锁；`RegisterPlan` 幂等；`PruneDeadPlans` 防长局计划泄漏；回滚开关逐字保留旧路径，等价性与并发测试可证。
- **代价与已知上限**：聚合语义只支持「同类求和/求积」，表达不了「取最大值」「覆盖」「条件求值」；失效必须覆盖全部写入口（`RegisterPlan`/`RemovePlan`/`PruneDeadPlans`/`ClearAll`），漏一处就静默读到旧值——`Tests/ModifierPipelineEquivalenceTests.cs` 用随机计划双路径比对与「注册→求值→移除→再求值」失效链覆盖；全量重建是 O(计划数)，计划数很大时需增量；`Priority`、`IsReversible` 是未消费字段；`stability_bonus` 通道的注册方在静态检索中未找到（只有消费端 `StabilityChannelPatch` 与常量定义），且该补丁的 `typeof(StabilityManager)` 是否绑定到原版同名类存疑（见 `APPENDIX.md` §G-6），需实机核验。`MultiplierChannels` 只列了 5 个乘算通道，战斗四通道与 `war_exhaustion_rate`/`corruption_rate`/`tribute_income` 未入集合，靠调用方自觉写 `Multiplicative`。
- **何时重访**：需要「取最大/覆盖」语义时扩展聚合运算；计划数增长到重建明显卡顿时改为按通道增量；`MultiplierChannels` 应补全全部乘算通道或改成「默认乘算、显式加算」。

## Verification

- `Tests/ModifierPipelineEquivalenceTests.cs:33-96, 99-196`（套件「F6 数值管道缓存等价性」「F6 数值管道并发安全」，`Tests/TestRunner.cs:72-73`）：同一批随机计划分别走缓存与线性两条路径逐点比对；覆盖全局 + 分国计划、4 通道 × 3 国 × 3 基准值、注册→求值→移除→再求值失效链、并发调用。
- `Scripts/Gameplay/ModifierPipeline.cs:65-102`：`RebuildAgg` 双检与整体发布；`163-197`：求值与线性回退路径。
- `Scripts/Gameplay/ModifierChannels.cs:8-52`：15 个通道常量与 `MultiplierChannels`。
- `Scripts/Core/ZhuluConfig.cs:47, 128`：`ModifierCacheEnabled` 默认 true，`modifier_cache_enabled` 可在 `FeatureFlags.json` 关闭。
