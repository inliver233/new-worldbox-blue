# 03-worlds 精华提炼卡（ESSENCE）

> 每条：`机制（源码锚点）` → `为什么有效/设计洞察` → `可迁移模式（数据结构/接口/伪代码）` → `适用边界与代价` → `对自研 WorldBox-like 的落点`。全部锚点相对 `repos/03-worlds/`。

---

### 精华 1：事件驱动离散时间 + “无事件就跳日期”（★本项目最值得抄的架构决策）

- **机制**：世界状态只有 `CurrentDate`（天，`long`）；所有未来发生的事是 `WorldEvent`（`TriggerDate/SpawnDate/CanTrigger/Trigger/Cleanup`，`WorldEvent.cs:10-211`）并排在 `BinaryTree<long, WorldEvent>`（`World.cs:290`）。主循环 `EvaluateEventsToHappen()` 每次只取最早事件；若 `TriggerDate > CurrentDate` 就把 `_dateToSkipTo` 夹到 `min(TriggerDate, CurrentDate+MaxTimeToSkip)` 并返回（`World.cs:1347-1496`）；`Update()` 末把 `CurrentDate = _dateToSkipTo` 并返回 `dateSpan`（`:1498-1694`）。无事件时 `Update` 的第一步 `FindLeftmost` 后直接跳满 `MaxTimeToSkip`（由速度档位决定，`GuiManagerScript.cs:2426-2432`、`Speed.cs:58-70`）。
- **设计洞察**：模拟成本 ∝ 事件数而不是 格子数×帧数；时间跨度与 CPU 时间解耦。它把“持续过程”改写为“解析解 + 下一次状态改变事件”（如人口 `PopulationAfterTime` 闭式增长、文化属性只在 `UpdateCellGroupEvent` 到点时按 `timeSpan` 采样一次），因此 1000 年/秒不是“更快地逐帧算”，而是“每帧算同样多的样本、跨更大日期”。
- **可迁移模式**：
  ```
  Event = { long triggerDate; long spawnDate; bool CanTrigger(); void Trigger(); void Cleanup(); bool transient; }
  World.events: MinHeap<(triggerDate, Event)>
  World.step(targetDate):
      while (events.peekDate <= targetDate):
          e = events.pop(); if e.CanTrigger(): e.Trigger(); e.Cleanup()
      now = min(targetDate, events.peekDate or now + maxSpan)
  ```
  以及“持续量 = 解析函数(now - lastUpdateDate)”：人口 `P(t)=Popt·(1-(1-P0/Popt)^{2^{r·t/G}})`, 文化 `v ← v + (target-v)·dt/(dt+C)`。
- **适用边界与代价**：要求每个系统都能给出“解析/半解析的闭式或定时采样”；对需要逐 tick 反馈的系统（碰撞、战斗、流体）不适用，需要另设固定步长子系统。事件必须有严格的 `CanTrigger` 二次校验与清理，否则事件泄漏或状态过期；日期上界与溢出要显式保护（本项目 `World.cs:1376-1389`、`:1676-1685` 用大量异常兜底）。
- **对自研 WorldBox-like 的落点**：把“世界模拟”拆成两层：Layer A（事件驱动/解析，负责人口、文化、国家、历史事件）；Layer B（可选固定 tick，负责战斗/移动/火等微观）。`World.step` 与 `Clock` 接口按上面伪代码先落地，再加内容。

---

### 精华 2：局部确定性 RNG——位置+日期+功能偏移哈希

- **机制**：`TerrainCell.GetLocalRandomInt(date, queryOffset, maxValue)` 用 `PerlinNoise.GetPermutationValue(seed+lon+off, seed+lat+off, seed+(date%256+date%7843)+off) % maxValue`（`TerrainCell.cs:960-977`），`GetLocalRandomFloat = int/16777216f`（`TerrainCell.cs:979-991`、`PerlinNoise.cs:6`）。`RngOffsets` 给每类调用分配互不重叠的 offset（`RngOffsets.cs:1-55`，如 `PREFERENCE_UPDATE=10000`、`SKILL_UPDATE=30000`、`AGENT_GENERATE_NAME=91000`），调用时再加实体自己的 `RngOffset`/`GetHashCode()`（`CellCulturalPreference.cs:80`、`Faction.cs:786-799`）。
- **设计洞察**：随机性 = 纯函数(seed, position, date, callSite)。结果与遍历顺序无关、与存档/读档无关、可增量重算、可并行；代价是需要维护 offset 常量表并防止调用点变更改变历史。`SaveLoadTest` 正是用来锁住这一点（`Tests/SaveLoadTest.cs:15-80`）。
- **可迁移模式**：
  ```
  uint HashRand(seed, x, y, date, offset): return (mix(seed^x, seed^y, seed^(date%256+date%7843), offset) % 2^24)
  const int OFF_LAND_MIGRATION = 1; const int OFF_NEXT_UPDATE = 3; ...
  ```
- **适用边界与代价**：只适合“离散、按实体、按事件”的抽取；不适合需要流式连续随机（噪声纹理）或跨实体相关的随机；offset 表/枚举要版本化，重排调用点等于重写历史（需要 golden 回归测试）。哈希质量取决于底层 `GetPermutationValue`；本项目把 `date%7843` 与 `date%256` 相加来打散日期，是经验修补。
- **对自研 WorldBox-like 的落点**：引擎第一天就把 `IRng.Range(cell, date, purpose)` 定成唯一模拟随机入口，禁止全局 `Random` 进模拟层；把 `RngOffsets` 常量表做成代码生成/枚举，CI 跑确定性回归。

---

### 精华 3：每格人口“聚合代理” + 每格解析承载量

- **机制**：最小文明实体是 `CellGroup`（每格最多一个），人口为 `ExactPopulation(float)`（`CellGroup.cs:51-52`）；`OptimalPopulation = Cell.EstimateOptimalPopulation(Culture)`（`:1121`、`TerrainCell.cs:449-451`）。`EstimatePopulationCapacity`（`TerrainCell.cs:390-447`）：

  ```
  survivabilityFactor = clamp01((survivability - 0.25) / (1 - 0.25))
  foraging = foragingContribution * 10 * Area * foragingCapacity
  farming  = farmingContribution * 5 * Area * (FarmlandPct * AgricultureKnowledgeValue)
  fishing  = fishingContribution * 1 * Area * ((0.5*Shipbuilding + 0.5) * NeighborhoodWaterBiomePresence)
  capacity = (foraging + farming + fishing) * survivabilityFactor * (0.25 + 0.75 * Accessibility)
  ```
  （常量 `PopulationForagingConstant=10`、`PopulationFarmingConstant=5`、`PopulationFishingConstant=1`，`TerrainCell.cs:70-72`；活动贡献 = 该活动 Value/ΣValue，`CellCulture.cs:625-648`。）人口随时间 `PopulationAfterTime(timeSpan)` 向 `OptimalPopulation` 几何收敛/指数衰减（`CellGroup.cs:2393-2476`）。
- **设计洞察**：人口承载量由“地形（biome 混合、可耕性、可达性）× 文化（活动占比、知识）”共同决定，于是技术进步会自动反映在产能上；人口增长用闭式解，配合事件驱动的任意 `timeSpan` 一次到位，没有累积误差。
- **可迁移模式**：
  ```
  capacity(cell, culture) = (forage + farm + fish) * survFactor * accessFactor
  popStep(P, Popt, dt): if P < Popt: Popt*(1-(1-P/Popt)^(2^(r*dt/G)))
                         else: Popt + (P-Popt)*exp(-5*r*dt/G);  r=0.075, G=7300 天
  ```
- **适用边界与代价**：承载量公式里“活动/知识”是文化层的事，若自研没有文化/科技层，可只保留 biome×地形；但若未来要加“饥荒/瘟疫/战争”，需要额外乘子与事件；闭式增长不能表现年龄结构/性别比，但世界史尺度够用。
- **对自研 WorldBox-like 的落点**：以“每格/每村一条人口曲线 + 承载量函数”为第一版人口系统；把资源、技术、冲突作为承载量/死亡率乘子；个体只在“英雄/领袖/英雄单位”层出现。

---

### 精华 4：以 `PolityProminence` 统一“人口份额、政体影响、文化归属、领土”

- **机制**：`PolityProminence{ Value∈[0,1], FactionCoreDistance, PolityCoreDistance, ClosestFactionId }`（`PolityProminence.cs:12-31`）；一个 `CellGroup` 的 `_polityProminences` 总和 `TotalPolityProminenceValue ≤ 1`，差值即未组织人群（`CellGroup.cs:2835-2838`）。所有变化走 `AddPolityProminenceValueDelta`（`:2856-2901`，累加到 `_polityPromDeltas`），Step1 末尾 `CalculateNewPolityProminenceValues`（`:3094-3124`）做“加当前值→统一负偏移→归一化到总和 1（六位小数）→删除被标记项”；`NormalizeProminenceValues` 在 `:3052-3086`。`Polity.GroupUpdateEffects`（`Polity.cs:1347-1396`）用 `distanceFactor = 10000/(coreDist+10000)` 与 `minTarget = 0.8*Σprom` 算目标并产生 delta；`CellGroup.EvaluateAcculturation`（`:1919-2006`）让政体间相互蚕食；迁移时 `SplitFromSourceGroup` 迁移相应份额（`MigratingPopulation.cs:142-156`、`MigratingPolityPopulation.cs:86-93`）；`CellGroup` 再按 prominence 切换语言（`CellCulture.cs:493-509`）与触发病政体更新。
- **设计洞察**：把“归属”从硬标签变成归一化向量，天然支持多层统治、边疆、飞地、同化、迁徙异质人口；领土、语言图、文化图、外交接触全是它的投影；规则从“if 格属于国 A”变成“prominence 向量如何随时间演化”。
- **可迁移模式**：
  ```
  // 每格：prom[polityId] ∈ [0,1], Σ polities ≤ 1, 1-Σ = 未组织/无主
  // 写入只加 delta；每步统一结算：
  for each delta: newVal = old + Δ - min(0, min(all Δs & UB Δ))
  normalize: val_i /= Σ val_j ; round6
  // 驱动：target_i = 0.8*Σ + (1-0.8*Σ)*rand*distFactor(coreDist)
  // 派生：territory = argmax_{closestFaction} ; language = argmax prominence ; culture 混合 = Σ prom_i * culture_i
  ```
- **适用边界与代价**：需要成对/守恒的 delta 记账（作者用统一偏移法并在 `CellGroup.cs:2938-2943` 自认“not a proper solution”，会平移误差）；归一化与舍入会带来漂移；prominence 维度高时每格更新成本上升；`PolityProminenceCluster` 用 50 上限成簇做普查（`PolityProminenceCluster.cs:11-12`、`:72-91`），其行政成本覆盖 bug（`:80-81`）说明这套系统复杂度不低。
- **对自研 WorldBox-like 的落点**：WorldBox 只有“国→格”硬归属，若要“被征服地仍有旧国忠臣/文化/语言”这种深度，prominence 向量是最佳范式；建议先把“单格多国份额”与“成对 transaction delta（移民/征服/同化）”写对，再叠文化/语言。

---

### 精华 5：文化四层聚合与双缓冲连续演化

- **机制**：`Culture` 抽象（`Culture.cs:10-80`）→ `CellCulture`（格）、`FactionCulture`（氏族）、`PolityCulture`（政体）、`BufferCulture`（迁徙临时）。属性分 `Preference/Activity/Skill/Knowledge/Discovery`；每类属性有 `Value` 与 `_newValue`，`Update(timeSpan)` 写 `_newValue`（随机游走 + 政体影响），`PostUpdate()` 把 `_newValue` clamp 后写入 `Value`（`CellCulturalPreference.cs:78-130`、`CellCulturalActivity.cs:86-135`、`CellCulturalSkill.cs:119-245`、`CellCulturalKnowledge.cs:139-200`）。所有效应随跨度缩放：`timeEffect = dt/(dt+C)`，不同属性 C 不同（偏好/活动/社会知识/造船/航海 = G*500 ≈ 10,000 年；生物群系生存 = G*1500；农业知识 = G*2000 ≈ 40,000 年；`CellCulturalPreference.cs:9`、`BiomeSurvivalSkill.cs:9`、`AgricultureKnowledge.cs:18`、`SocialOrganizationKnowledge.cs:20`、`ShipbuildingKnowledge.cs:17`、`SeafaringSkill.cs:10`）。聚合：`FactionCulture.Update` 向核心格文化 Lerp（`FactionCulture.cs:250-268`，`OptimalTimeSpan=G*500`）；`PolityCulture` 按 `Influence` 加权合并派系文化（`PolityCulture.cs:127-205`）。
- **设计洞察**：① 双缓冲消除“遍历顺序影响结果”；② `dt/(dt+C)` 让“每 5 年更新一次”和“每 1 万年更新一次”得到一致的长期轨迹（半群性质），是事件驱动大跨度能自洽的关键；③ 文化向下（政体→格）通过 prominence 影响，向上（格→氏族→政体）通过核心格 Lerp/加权聚合，形成双向耦合。
- **可迁移模式**：
  ```
  trait.Update(dt):
    target = Value ± (1-Value or Value)*0.2*rand[-1,1]
    _new = lerp(Value, target, dt/(dt+C_self))
    _new += (polityValue - _new) * prominence.Value * dt/(dt+C_self) * rand
  commit(): Value = clamp01(_new)
  merge(src, p): _new = lerp(_new, src.Value, p);  // 或 delta 记账
  ```
- **适用边界与代价**：`Merge/Unmerge` 改 `_newValue` 而非 delta、不守恒（作者 TODO，`CellCulturalPreference.cs:50-52`），且知识/发现不随迁出撤销（`CellCulture.cs:314-315`）；属性数量×层次×格数决定存储（本项目每格约 4 预好+3 活动+若干技能+3 知识+若干发现）。C 值极大意味着玩家短期看不到变化，需要 UI 提示或可调倍率。
- **对自研 WorldBox-like 的落点**：若做“文化/宗教/语言地图”，直接采用“cell 文化 trait 向量 + 双缓冲 + 时间效应”；聚合层可简化为“村→国”两级；把 Merge 改为带人口权重的加权平均防止漂移。

---

### 精华 6：发现（布尔）→知识（整数 0..上限）→活动/技能→人口承载量的科技链

- **机制**：5 组文化内容：`Preference`（authority/cohesion/isolation/aggression，`Mods/Base/Preferences/preferences.json`）、`Activity`（foraging/farming/fishing，硬编码，`CellCulturalActivity.cs:39-54`）、`Skill`（`BiomeSurvivalSkill`/`SeafaringSkill`，按 biome/海域自适应）、`Knowledge`（`shipbuilding/agriculture/social_organization`，整数 0..limit，`CellCulturalKnowledge.cs:139-200`）、`Discovery`（`boat_making/rudders/sailing/keels/plant_cultivation/terraced_irrigation/slash_and_burn/tribalism`，`Mods/Base/Discoveries/discoveries.json`）。发现由 Mod 事件触发：`gain_boat_making_discovery` 等在 `assignOn: ["spawn"]` 挂接，`timeToTrigger` 由水域/木材占比随机化（`Mods/Base/Events/discoveryEvents.json`），效果 `target.discoveries.add(boat_making)`；发现 `gainEffects` 修改知识上限/初始值/活动/技能（`target.knowledges.add(shipbuilding, 1)`、`target.knowledges.shipbuilding.limit += 10`、`target.skills.add(seafaring)`、`target.activities.add(farming)`、`target.properties.add(can_form_tribe)`，`discoveries.json`）。知识本身演化由地形因子驱动：农业 `TerrainFactor=clamp01(Arability*Accessibility*(Accessibility-0.2)/0.8)` ×1.5（`AgricultureKnowledge.cs:46-65`）；社会组织 = 人口密度因子 `p/(p+100000*MaxAreaPercent)` 再 `0.1+0.9*` 并与 prominence 混合（`SocialOrganizationKnowledge.cs:37-60`）；造船 = 邻域海水占比×1.5（`ShipbuildingKnowledge.cs:58-81`）。技能适应度 `clamp01((Value+0.001)/(target+0.001))`（`CellCulturalSkill.cs:232`）。
- **设计洞察**：以“布尔发现（触发事件+解锁）+ 整数知识（可上限的累积进度）+ 活动/技能（地形适应）”表达技术树，既有“灵感/发现”的偶发性，又有“地理决定论”的长期约束；发现本身不是无条件解锁，而是“先满足地理/知识门槛 + 随机延迟后才获得”，因此世界会自然产生“沿海先航海、平原先农业”。
- **可迁移模式**：
  ```
  Discovery { id; gainEffects[]; lossEffects[]; }   // 由事件 discover.add(id) 解锁
  Knowledge { int value; int limit; }               // limit 由发现效果 += N
  Knowledge.Update(dt): target = Value ± (limit-Value)*clamp(specificModifier - rand^2,-1,1); Value=round(lerp(...))
  Activity contribution = Value / Σ Value
  ```
- **适用边界与代价**：知识/活动/技能仍硬编码 id（`Knowledge.cs:8` TODO），加新科技需改 C#；发现事件的条件/延迟用自然语言式的数值魔数（`9125 + random(456250000 * ...)` 天，`discoveryEvents.json`），调参靠手；没有“科技扩散”的显式机制，扩散靠政体文化传播（`CellCulture.UpdateProminenceCulturalProperties`）与迁徙 `MergeCulture`。
- **对自研 WorldBox-like 的落点**：先做“数据表定义 Knowledge/Discovery/Activity/Skill + JSON 事件解锁”的通用框架，不要像本项目留 3 个 switch；用地理因子驱动知识进度，能自动长出“沿海/内陆/山地”文明差异。

---

### 精华 7：Mod 决策 = AI 与玩家共用的“加权随机选项 + 条件/效果表达式”

- **机制**：`Mods/Base/Decisions/*.json` 定义决策：`target: "faction"`、`parameters`、`properties`（派生表达式）、`description`（带条件的多段文本）、`options[{ conditions, weight, effects[{ properties, result }], allowedGuide }]`。`DecisionLoader` 把 JSON 反序列化为嵌套 `[Serializable]` 类（`DecisionLoader.cs:10-60`）再把字符串编译成表达式树（`:120`、`:150`、`:171`）；`ModDecision.AutoEvaluate()` 对 `AllowedGuide != Player && CanShow()` 的选项求 `Weight.Value`（缺省 1、负值抛异常），`rand = GetNextRandomFloat(offset)*totalWeight` 线性扫描选一个，依次 `Result.Apply()`（`ModDecision.cs:191-294`）；若 `target.IsUnderPlayerGuidance`，`GuiManagerScript.TryResolvePendingDecisions` 弹 `ModDecisionDialogPanelScript` 并暂停模拟（`GuiManagerScript.cs:2654-2714`）。AI 的触发由 `Mods/Base/Events/decisionEvents.json` 的 `EventGenerator` 驱动（`assignOn`→条件→延迟→效果 `target.trigger_decision(...)`）。
- **设计洞察**：条件（是否可）与权重（多想要）分离，玩家与 AI 共用同一内容；决策还负责生成“历史描述文本”（`description` + `<<expr>>` 插值，`ModParseUtility.cs:30-75`），天然成为历史叙事的来源；`allowedGuide` 让同一个决策可以“AI 走 A 选项，玩家走 B 选项”。
- **可迁移模式**：
  ```
  Decision { targetType; params[]; props{id→expr}; options[] {
      conditions: expr<bool>[]; weight: expr<float>; effects: {result: expr<effect>}[]; allowedGuide } }
  AutoEvaluate(): total=Σ weight(valid options); pick by rand*total; apply effects
  Player: dialog(description segments satisfying conditions, options) → apply chosen
  ```
- **适用边界与代价**：需要自研表达式解析器/求值器（本项目 `ExpressionBuilder` 482 行 + 一百多个 Entity 属性类）；表达式无静态类型检查，错误发生在加载/求值时；`AutoEvaluate` 在总权重≤0 时抛异常（`ModDecision.cs:250-258`）说明容错要小心；只支持 `faction` 目标，扩展“国家/格/神”要做泛化。
- **对自研 WorldBox-like 的落点**：先把“决策/事件/效果”做成 JSON + 最小表达式（数字、bool、字符串、实体属性、`random/lerp/clamp`、比较/四则/逻辑），AI 用权重采样；这会让后续所有玩法（战争、外交、继承、科技）都变成内容而不是代码。

---

### 精华 8：事件生成器的“触发钩子（assignOn）”而非每 tick 轮询

- **机制**：`assignOn` 支持 13 类钩子：`spawn`、`event`、`status_change`、`contact_change`、`core_highest_prominence_change`、`region_accessibility_update`、`guide_switch`、`polity_count_change`、`core_count_change`、`core_group_prominence_value_falls_below:N`、`knowledge_level_falls_below:k,v`、`knowledge_level_raises_above:k,v`、`gained_discovery:id`（`EventGenerator.cs:15-27`）。`EventGenerator.Initialize` 按 `assignOn` 调用 `SetToAssignOn*` 把自身注册到 `CellGroup/Faction/Polity` 的静态列表（`:136-219`、`CellGroup.cs:35-43`、`Faction.cs:22-29`、`Polity.cs:22-23`）；状态变化时实体把生成器加入 `_generatorsToTestAssignmentFor`，在 `TryAssignEvents` 统一评估 `AssignmentConditions`（`EventGenerator.cs:239-266`）并计算 `TriggerDate = CurrentDate + TimeToTrigger + 1`（`:320-356`）插入事件树。阈值钩子（如 knowledge 上下穿越）用 `_groupsToTest` 集合做边沿检测（`CellGroupEventGenerator.cs:17-54`）。
- **设计洞察**：把“规则匹配”的成本摊到事件发生点；对“穿越阈值”类条件，通过“低于阈值时把实体记入候选集合，高于阈值时从集合取出触发”实现 O(1) 边沿触发，避免每次更新扫描所有实体。
- **可迁移模式**：
  ```
  onEvent(kind, entityKind):
      for g in staticRegistry[entityKind, kind]: g.TryAssign(entity)
  TryAssign(e): if Assignment(e) && !flagSet: schedule(Event{triggerDate=e.now+TimeToTrigger(e)}, expiry=…)
  onThresholdBelow(k, v): if v<v0: candidates.add(e) else if candidates.remove(e): fire(e)
  ```
- **适用边界与代价**：静态注册表 + 初始化顺序要求严格（`Manager.LoadMods` 必须先 Reset 再 Load 再 Initialize，`Manager.cs:5174-5225`）；阈值候选集合存的是实体引用，实体销毁要显式 `RemoveReferences`（`CellGroupEventGenerator.cs:56-67`）；调试时看不见“为什么没触发”需要 `enableDebugLog`。
- **对自研 WorldBox-like 的落点**：做“事件总线 + 阈值监视器”即可复用此设计；比“每 tick 遍历所有规则”在 Mod 多了之后优势明显。

---

### 精华 9：Migration 作为“人口+prominence+文化”的三合一分流与合流

- **机制**：`ConsiderLandMigration` 随机选 8 方向之一，算 `cellValue = CalculateRelativeMigrationValue`（`TerrainCell.cs:632-698`：占用率差 × 核心区修正(源非核心×10、目标非核心×1/1000) × 最优人口比 × 下坡因子），`chance = clamp01(cellValue - 0.1*(1-MigrationPressure))`（`CellGroup.cs:1329-1340`）；选中则按 `CalculateProminencePercentToMigrate`（`:1543-1565`）决定该政体 prominence 迁出比例，以 `travelTime = Ceil(0.01*365*Cell.Width/(TravelWidthFactor*travelFactor))` 计算到达日（`:1390-1405`），排 `MigratePopulationEvent`。触发时 `SplitFromSourceGroup()` 先 `CreateMigratingCulture()`（政体人口：源文化按 `isolationPreference` 向政体文化 Lerp，`MigratingPolityPopulation.cs:95-108`）→ `ApplyProminenceChanges`（源格文化 `UnmergeCulture` + 扣 prominence）→ `SourceGroup.ChangePopulation(-N)`；`MoveToCell` 合并到目标格：`percentage = Population/(target.Population+Population)`，`MergeCulture` + `ChangePopulation` + 加 prominence（`:110-139`）。海上迁徙用 `Route` 沿海路径（`Route.cs:319-455`），`SeaTravelFactor` 由航海技能/知识决定（`CellGroup.cs:2158-2173`）。
- **设计洞察**：迁徙不只是搬数字，而是“拆分一个人的文化切片 + 份额 + 群体占比”整体迁移；目标价值 = 推力/拉力/核心区/下坡/文化的综合；海上迁徙用一次性缓存路线把长距离移动变成一次事件。
- **可迁移模式**：
  ```
  targetValue = (srcOccRatio - tgtOccRatio) * coreFactor * optimalityFactor * altFactor
  pMigrate = f(targetValue); arrival = now + travelTime(target, culture)
  // on arrival:
  split: bufferCulture = merge(sourceCulture, polityCulture, isolation); source.culture.unmerge(buffer, p); source.prom -= p; src.pop -= N
  merge: tgt.culture.merge(buffer, N/(tgt.pop+N)); tgt.pop += N; tgt.prom += p
  ```
- **适用边界与代价**：Merge/Unmerge 不守恒（见 §12-3 的 TODO）；目标选择只走一步邻格（陆地），没有多步寻路，跨山/绕行只能靠连续事件的随机游走；`CalculateRelativeMigrationValue` 的 `EstimateEffectiveOccupancy` 对每格遍历 `PolityProminences` 且被高频调用（源码注释强调用 for 循环，`TerrainCell.cs:563-566`）。
- **对自研 WorldBox-like 的落点**：直接借鉴“迁徙 = 人口 + 文化 + 影响份额”三合一；把陆地迁移扩展为多步成本路径（A* 或预计算通行图）；文化合并改为带权守恒记账。

---

### 精华 10：自适应更新周期（事件驱动的“频率 LOD”）

- **机制**：`CalculateNextUpdateDate()`（`CellGroup.cs:2265-2391`）：
  `span = clamp(QuarterGenSpan + ceil(SlownessConstant * randomFactor * circumstancesFactor * populationFactor * prominenceFactor), QuarterGenSpan, MaxUpdateSpan)`，其中 `randomFactor = 1 - rand^4`；`circumstancesFactor = min(migrationFactor, minSkillAdaptation, minKnowledgeProgress)`；`populationFactor = OptimalPopulation/(0.0001+|OptimalPopulation-Population|)`（上限 `MaxUpdateSpanFactor`）；`prominenceFactor = min(1-Σprom, 各 prom 最小值)`；`SlownessConstant = 100*GenerationSpan`；`QuarterGenSpan=1825`、`MaxUpdateSpan=GenerationSpan*8000≈58.4M` 天（`CellGroup.cs:13-18`）。
- **设计洞察**：把“是否值得关注”量化为四个乘子：迁徙压力、技能/知识适应度、人口偏离承载量、prominence；任一维度动荡就缩短周期，稳定则拉长。这比统一 tick 或固定时间片更省，也比“永远 5 年一次”更能抓住变化时刻。
- **可迁移模式**：同公式直接可移植；注意 `random^4` 使大多数值接近 1（拉长），只有小概率缩短，保证平均频率低；`prominence` 低/无主格几乎不更新（`minPromFactor=1e-5` 下限）。
- **适用边界与代价**：`span` 直接决定事件密度与“历史平滑度”，调参困难；`MinimumSkillAdaptationLevel/KnowledgeProgressLevel` 取的是所有技能/知识的最小值，任何一个低就频繁更新（保守）；`MaxUpdateSpan` 极大时可能出现“事件在玩家可见时间内不发生”的观感问题；对需要在固定节拍更新的事件（如年度税收）应另设固定周期事件而不是靠 group 更新。
- **对自研 WorldBox-like 的落点**：作为“每村/每格 AI 调度频率”的 LOD；实现时把四个乘子暴露为可调参数与调试可视化（本项目有 `PlanetOverlay.UpdateSpan` 叠加层，`Manager.cs:73`，可直接显示跨度）。

---

### 精华 11：Biome 软混合 + “乘积-三角峰”因子模型的地形属性计算

- **机制**：`Biome` JSON 指定海拔/雨量/流水/温度四组 `[min,max]` 与饱和斜率（`Mods/Base/Biomes/biomes.json`）；`CalculateBiomeAltitudeFactor` 等把值映射为 `diff/span`，>0.5 后折返 `1-f`，乘 slope 再 `×2`，区间外返回 -1（`World.cs:4781-4896`）；`CalculateBiomePresence = AltFactor * WaterFactor(非 sea) * TempFactor * LayerFactor`（`:4950-4975`）；`GenerateTerrainBiomes` 对全 biome 归一化 `relPresence = abs/Σabs`，写并行列表并加权汇总 `Survivability/ForagingCapacity/BaseAccessibility`，再乘 `(1-Hilliness)` 与海拔衰减（`:4529-4575`）。图层用同样因子模型（`:4643-4779`）。可耕性 `Arability = hillinessFactor(1-Hilliness) * Σ(biome.Arability*presence) * noise`（`:4438-4471`）。
- **设计洞察**：① 完全没有“硬边界 if-else”，全部软概率，Mod 加新 biome 只改 JSON；② “三角峰因子”保证同一 biome 不会在区间两极同时为 0 导致分配失败（代码里对 0 特判 0.005 防止整除问题，`:4805-4808`、`:4890-4893`）；③ 承载量/技能/颜色全部由 presence 向量导出，改一个 biome 表就能全局生效。
- **可迁移模式**：
  ```
  factor(x, min, max, slope) = { if x<min || x>max: return -1; f=(x-min)/(max-min); if f>0.5 f=1-f; return max(0, min(1,f*slope*2)) }
  presence(b, cell) = factorAlt * factorWater * factorTemp * Π factorLayer
  rel = presence / Σ presences; cell.survivability = Σ rel_b * b.survivability; … * (1 - clamp01(alt/maxAlt))
  ```
- **适用边界与代价**：软混合使每格有多个 biome 的 List 与字典，内存/遍历成本高（§12-12）；每个 biome 的 `min/max/slope` 需要调参否则出现“全图某 biome 占满/没有”；`MaxBiomeFlowingWater` 等常量由 World 范围×3 派生（`Biome.cs:22-31`）。
- **对自研 WorldBox-like 的落点**：如果要做“世界生成 + 群系图”，这是比 Perlin 单层映射更可控的“规则化群系分布”；先用硬 max 简化版，后续再升级为 soft presence（保留同一 JSON schema）。

---

### 精华 12：类地行星的 9 步程序化生成管线（可裁剪复用）

- **机制**：`GenerateTerrain`（`World.cs:2551-2646`）顺序：大陆中心/噪声偏移（`GenerateContinents 2723-2766`、9 层 Perlin 偏移 `:2817-2831`）→ 海拔（噪声合成 `:3243-3350`，含 3 组山系带 `GetMountainRangeFromRandomNoise 3481-3513` 与 logistic 侵蚀 `ErodeNoise 3472-3479`，映射 `(base*30000-15000)*AltitudeScale-SeaLevelOffset` `:3515-3526`）→ 温度（纬度正弦 − 海拔两项 + 0.18，`:4362-4368`）→ 降雨（上风 5 格高度差雨影 + 纬度带 + 温度下限，`:3642-3725`）→ 流域/河流/侵蚀（最大堆排水 `DrainToNeighbors :3927-4082`、填洼 `GetChannelledAltitude :3846-3923`、`diff^2.5` 分配、`RiverStrength` 保水、`DrainModifyCell :4264-4277`）→ 起伏度 `:4330-4345` → 图层 → biome → 可耕性。生成后可导入高度图（`:2889-2945`，`readme.md:5-17`）并支持编辑器局部重算（`:2947-2990`、`:3120-3154`）。
- **设计洞察**：用“球面笛卡尔噪声（radius 控制频率）+ 大陆椭圆场”获得地球感；降雨不是解流体方程，而是“上游高度差”近似；河流是一个“按原海拔出堆、按高差幂次分配水量、对邻格二次堆积”的 O(N log N) 迭代。整套是本项目最完整、最容易独立复用的子系统。
- **可迁移模式**：按需裁剪：最小版 `大陆场+多层噪声→altitude` → `纬度+海拔→温度` → `纬度带+上风高差→雨量` → `堆排水→waterAccumulation/river` → `biome presence→survivability/arability`；每个步骤写入 `TerrainCell` 的 `Base*` 原值以支持重算与编辑器。
- **适用边界与代价**：没有板块构造/大陆漂移/洋流；雨影是启发式；`World.GenerateDrainageBasins` 用 500,000 初始容量的堆（`World.cs:4143`）内存较大；局部流域重算未接线（§12-11）；`GenerateTerrainAltitude` 的参数（0.22/0.15/0.1/0.03/0.005、三条山系带等）是作者手调魔数，换尺度（非 400×200）需重调。
- **对自研 WorldBox-like 的落点**：自研若从零写地图，采用其步骤与公式作为起点（尤其 `ErodeNoise`、山系带、雨影、`diff^2.5` 排水），能低成本得到山脉—雨影—河流—肥力分布；但要把局部重算做完整（从 editor 写入到全图一致）。

---

### 精华 13：从地形自动长出区域、要素与名字（无手工素材的“命名生态”）

- **机制**：`BiomeCellRegionBuilder.TryGenerateRegion`（`BiomeCellRegionBuilder.cs:199-358`）从非水未归属格起 4 邻 BFS，要求“局部邻域最主导 biome”一致（`CanAddCellToRegion :27-33`）；`AddCellsWithinBiome`（`:86-172`）识别边界（`TryExploreBorder`）与封闭区（`Border.TryGetEnclosedCellSet`），面积 ≤ `MinAreaSize=8` 合并、更大则递归生成 enclave 并包成 `SuperRegion`；`CellRegion.EvaluateAttributes`（`CellRegion.cs:83` 起）算平均地形/海岸比例/邻接区；`RegionInfo` 用 `RegionConstraint`（如 `biome_presence_above:forest,0.5`、`coast_percentage_above:0.30`、`main_biome:…`、`altitude_above:0`，`Modding Guide/Guides/region_constraints_guide.md`）挑 `RegionAttribute` 与 `Element`，再按 `language` 与 `variants/phraseAssociations` 生成专名（`RegionInfo.cs:46-60`、`Mods/Base/RegionAttributes/region_attributes.json`、`Mods/Base/Elements/elements.json`）。
- **设计洞察**：名字不是随机字符串，而是“地形属性 → 要素/区域属性 → 短语关联 → 语法标记 → 语言翻译”的长链，因此不同地点/文化的名字会自然地带上“森林/石头/河/草原”等语义，且随语言而变化；这几乎不需要美术/文本素材。
- **可迁移模式**：
  ```
  region = BFS(cell, predicate: same dominant biome && !water && no region)
  borders = exploreBorder(neighbors outside region); enclosed = border.TryGetEnclosedCellSet
  attributes = [a for a in RegionAttributes if all(Constraints(a).eval(region))]
  elements   = [e for e in Elements if all(Constraints(e).eval(region))]
  name = language.Translate(phraseTemplate(pickedAttribute/element + relation))
  ```
- **适用边界与代价**：`BiomeCellRegionBuilder` 用静态字段（`_borders/_exploredBorderCells/_largestBorder`，`:17-20`），非线程安全且不可重入；区域只按 biome 切，水系/山脉不参与；`Border` 类未深读；`RegionConstraint` 用字符串 `type:args` 解析，新增约束需改 C# `RegionConstraint`。
- **对自研 WorldBox-like 的落点**：做“自动地名/区域”时直接借用“约束→属性/要素→模板→语言翻译”的四段式；可先用静态模板（无语言模块）落地。

---

### 精华 14：程序化语言（音系 + 语法位标志）作为命名生成器

- **机制**：`Language` 由 `PolityCulture.GenerateNewLanguage()` 生成（`PolityCulture.cs:42-84`）：先生成冠词、名词示性、动词示性的“属性位标志”（`GenerateArticleProperties` 等），再生成音节集 `SyllableSet`（`GenerateArticleSyllables/GenerateNounSyllables/...`），再 `GenerateAllArticles/AllNounIndicatives/AllVerbIndicatives` 生成 `Morpheme` 表；`GenerateMorpheme(startSyllables, nextSyllables, addSyllableChanceDecay, rng)` 以 `while rng < addSyllableChance` 逐音节拼词（`Language.cs:265-299`）；`GenerateDerivatedWord` 以 `noChangeChance/replaceChance` 概率派生词（`:301-340`）；翻译时 `ParsePhrase` 用 7 个正则把标记短语拆成属性节点，`TranslatePhrase/TranslateNoun` 选冠词/示性/词形（`:2197-2470`）。名字入口：`Name(untranslatedName, language, world)`（`Name.cs:142-143`）。
- **设计洞察**：语言是“可枚举规则的随机文法”，因此每个政体一套音系/语法，地名/人名自动带上该语言风味（如冠词、格尾、复数）；同一个未翻译短语在不同语言里得到不同词形。**但语言本身不演化**（无方言分裂、无音变规则、无借词；只随政体 prominence 整格替换，`CellCulture.cs:493-509`）。
- **可迁移模式**：
  ```
  language = { syllableSets[类别], properties: bitflags, morphemes: {meaning→word}, affix rules }
  word(category, meaning) = if exists return; else generate syllables until rand<chance; store
  name = translate(template) by parsing [attr] markup and inflecting morphemes
  ```
- **适用边界与代价**：`Language.cs` 约 2900 行、逻辑复杂（冠词/示性/所有格/词序/黏着），完整移植成本高；`Regex` 解析慢且难调试（`StartsWithVowelRegex` 等，`Language.cs:135-145`）；原文只生成英语式标记语法，翻译失败/不自然的风险存在；且语言不随时间变化，长历史中缺乏“语言演化感”。
- **对自研 WorldBox-like 的落点**：若只要“名字风味”，做“音系+词表+模板”三件套的轻量版即可（复用 `GenerateMorpheme` 的 while 概率思路）；若要做“语言演化”，需自研“语言树 + 音变规则 + 借词”，本项目没有可抄的演化算法。

---

### 精华 15：存档的 Synchronize/FinalizeLoad 契约与瞬态事件重建

- **机制**：`World.Synchronize`（`World.cs:618-723`）在序列化前把运行时字典/集合折叠为可序列化 List（`EventsToHappen` 经过滤；`CellGroups`、`MemorableAgents`、`*Infos`、`Languages`；`TerrainCellAlterationList` 仅 `Marked` 格；`EventMessageIds`），并把有序数据 `Clear+Load` 以固定顺序；`Manager.SaveWorld` 用 `XmlSerializer(typeof(World), AttributeOverrides)`（`Manager.cs:1537-1547`、`:5101-5106`）。`Manager.LoadWorld`（`:1599-1668`）反序列化→`StartInitialization(justLoaded)`→`GenerateTerrain` 重算（`SkipIfLoaded` 保留 `Modified` 格）→`FinishInitialization`→`FinalizeLoad`（`World.cs:2350-2514`，8 段固定顺序）。`CellGroup.FinalizeLoad` 重建 `UpdateEvent`、`MigratePopulationEvent`、`TribeFormationEvent`（`CellGroup.cs:3665-3696`）；`DoNotSerialize=true` 的瞬态事件靠 `CellGroup` 上的持久字段（`HasMigrationEvent/MigrationEventDate/...`、`HasTribeFormationEvent/TribeFormationEventDate`、`NextUpdateDate/UpdateEventSpawnDate`）恢复。
- **设计洞察**：显式“同步→序列化→分段重建”让存档格式只包含“事实”，不包含“缓存/索引/瞬态事件”，从而避免循环引用与顺序漂移；读档时重算地形再叠加 diff（`TerrainCellAlterationList`）既省体积又保证地形生成逻辑升级后仍兼容（旧存档只需 diff 就能在“新地形”上叠加）。
- **可迁移模式**：
  ```
  Save(): world.Synchronize(); serializer.Serialize(world)
  Load(): world = Deserialize(); world.BindMods(modPaths); world.InitTerrain(justLoaded:true); world.RegenTerrain()
          world.FinalizeLoad() in order: Languages → Regions → Polities → Factions → Groups → Events
  transient events: reconstruct from persistent fields in owner.FinalizeLoad()
  ```
- **适用边界与代价**：没有显式存档版本号/迁移器（`[推断]` 靠 Mod 版本与重算兜底）；XML 体积大、浮点序列化“隐藏位”问题需 `RoundToSixDecimals`（`CellGroup.cs:3077-3078`）；`AttributeOverrides` 预留未用；`FinalizeLoad` 中大量 `throw` 对损坏存档只给崩溃不给恢复路径。
- **对自研 WorldBox-like 的落点**：采用同一契约但换 JSON/二进制+压缩；加 `saveVersion` 与迁移器；瞬态事件/派生缓存不进存档，但所有“历史事实”要持久化（别学本项目把事件消息丢掉）。

---

### 精华 16：用“核心区域 + 迁徙”而非“影响力扩张”驱动政体增长（0.3.4 的路线选择）

- **机制**：`changelog.md:14-18` 自述：0.3.4 alpha 2 “Removed polity expansion through influence, now polities grow exclusively through migration”、“Polity populations are now limited to migrate only within a polity's core regions, with each polity starting with a single core region”、“Rewrite of the entire population migration system to separate migrating groups by polity membership”。代码对应：`Polity.CoreRegions`（`Polity.cs:108` `HashSet<Region> CoreRegions`）、`TerrainCell.CalculateRelativeMigrationValue` 里 `sourceIsPartOfCoreRegion` 否 ×10、`targetIsPartOfCoreRegion` 否 ×1/1000（`TerrainCell.cs:638-682`）；`AddCoreRegion`/`RemoveCoreRegion`（`Polity.cs:201-238`）与 `Manager.AddedCoreRegion/RemovedCoreRegion`（`Manager.cs:1919-1938`）；玩家 Action `expand_toward_region` 与 AI 事件 `tribe_decide_expand_toward_region`（`Mods/Base/Actions/actions.json`、`decisionEvents.json` 的 `expand_toward_region`）通过决策给政体加核心区域；事件条件含 `target.polity.core_region_saturation`（同文件）。
- **设计洞察**：① 把扩张从“影响力数值自然溢出”改成“玩家/AI 决策把相邻区域加入核心区，再由人口迁徙实际占领”，扩张变成可解释、可叙事、可控的决策；② 核心区限制防止人口瞬间跑遍全球，让“扩张”有节奏；③ 核心区可多选（不是单一首都）以表达“部落联盟/多中心政体”。
- **可迁移模式**：
  ```
  Polity { CoreRegions: Set<Region>; CoreGroup: CellGroup }
  expand: choose neighbor region → addCoreRegion(r) → (migration pressure increases inside core) → settle
  coreSaturation = Σ area(prominences in core clusters) / Σ area(CoreRegions)
  migration target weighting: coreFactor = (src in core?1:10) * (tgt in core?1:1/1000)
  ```
- **适用边界与代价**：核心区之外的人口几乎不迁徙（被惩罚到 1/1000），可能造成“边疆永远无人”；玩家/AI 扩张依赖 Mod 事件与 UI 选区域（`request_selection`），缺省 AI 选随机邻居（`valid_groups`/`neighbor_regions.select_random()`）；`CoreRegions` 的增删、`RegionAccess`、`RegionAccessibilityUpdate` 与 `Polity.Contacts` 的联动较绕（`Polity.cs:1670-1688`、`Manager.cs:1919-1938`）。
- **对自研 WorldBox-like 的落点**：如果做“国家扩张”，强烈建议把“宣示核心区/宣称”与“实际移民/驻军”拆成两步，并用核心区限制迁移；这比“人口一多就自动染图”更像历史，也更容易做外交/战争借口（宣称）。

---

### 精华 17：双缓冲 + 延迟效果 + 分阶段提交的统一“事务”范式

- **机制**：全项目反复出现同一范式，只是字段名不同：
  - 文化属性：`_newValue` → `PostUpdate()` 提交到 `Value`（`CellCulturalPreference.cs:78-130`、`CellCulturalActivity.cs:86-135`、`CellCulturalSkill.cs:119-245`）。
  - prominence：`_polityPromDeltas` → `NormalizeProminenceValues(total)`（`CellGroup.cs:2856-2901`、`:3052-3124`）。
  - 属性/标记：`_propertiesToAquire/_propertiesToLose` → `UpdateProperties()`（`CellGroup.cs:1011-1025`）。
  - 文化增删：`_preferencesToAcquire/_activitiesToPerform/_skillsToLearn/_knowledgesToLearn/_discoveriesToFind` → `PostUpdateAddAttributes/PostUpdateRemoveAttributes`，且 `PostUpdateRemoveAttributes` 先处理发现再处理偏好/活动/技能/知识，最后对 `Discovery033.RetryAssignAfterLoss`（`CellCulture.cs:511-616`）。
  - 延迟效果：`_deferredEffects` → `ExecuteDeferredEffects()`（`CellGroup.cs:1001-1009`、`World.cs:1091-1097`）。
  - 世界阶段：`PostUpdate_BeforePolityUpdates_Step1`（读/起草）→ `Step2`（提交）→ `UpdatePolities` → `PostUpdate_AfterPolityUpdates`（回算）（`CellGroup.cs:1030-1085`、`World.cs:1074-1089`、`:1119-1141`）。
- **设计洞察**：在“事件驱动 + 任意更新顺序”的模拟里，**绝不边遍历边改共享状态**。每轮所有修改先写草稿，按固定阶段提交；这既消除了遍历顺序依赖（确定性），也让“事件里改的东西”对同一轮其他系统不可见（因果清晰）。删除先于新增（发现先处理）是为了让“删除触发的条件/回退”不发散。
- **可迁移模式**：
  ```
  BeginStep(): all entities collect intents/deltas
  CommitPhase1(): apply deltas/normalize; recompute derived
  CommitPhase2(): add/remove sets (remove discoveries first); fire lifecycle hooks
  DeferredEffects(): apply effects queued during read phase
  ```
- **适用边界与代价**：内存/代码量翻倍（每属性多 `_newValue`）；漏提交会静默丢改动；在某些需要“立即生效”的链式反应（如发现被删除导致知识知识被移除）里需要显式 `RetryAssignAfterLoss` 补丁（`CellCulture.cs:540-547`）。这也是本项目最容易被误改坏的地方——`SaveLoadTest` 是对它的护栏。
- **对自研 WorldBox-like 的落点**：在 ECS/OOP 混合架构里保留“两遍提交”思想：系统读上一帧快照、写下一帧缓冲；确定性/多线程都更友好。

---

### 精华 18：值得警惕的“半成品与不守恒”——不要照抄清单

- **机制/证据**：
  - `PolityProminenceCluster.RunCensus` 行政成本覆盖而非累加（`PolityProminenceCluster.cs:78-88`）。
  - 统一偏移 prominence 自认 “not a proper solution”（`CellGroup.cs:2936-2956`）。
  - 文化 Merge/Unmerge 用 `_newValue` Lerp/UnLerp，多处 TODO（`CellCulturalPreference.cs:50-52`、`CellCulturalActivity.cs:58-60`、`CellCulturalSkill.cs:67-69`），且知识与发现不撤销（`CellCulture.cs:314-315`）。
  - `ExactPopulation` 为 `float`（`CellGroup.cs:52`）。
  - 语言无分裂/音变（仅 `PolityCulture.GenerateNewLanguage` 一次生成 + `CellCulture` 整格替换，`PolityCulture.cs:29-84`、`CellCulture.cs:493-509`）。
  - 历史消息 10 秒淡出且不入档（`EventMessagePanelScript.cs:15-47`、`World.cs:2272-2285`）。
  - 知识与活动/技能硬编码（`CellCulturalKnowledge.cs:83-110`、`CellCulturalActivity.cs:39-54`、`Knowledge.cs:8`）。
  - 局部流域重算未接线（`World.cs:2992-2995`、`Manager.cs:2422`、`World.cs:3136-3140`）。
  - `GetRandomWeightedGroup` 自认抽样繁琐（`Polity.cs:1447-1450`）。
  - 双栈 Mod 双实现（`Modding033/`、`Discovery.cs:23-31`、`Discovery033.cs:107-125`）。
- **设计洞察**：这些不是“某项目特有”，而是“事件驱动+聚合代理”路线下容易走到的坑：守恒、可逆、持久化、数据化都要在第一天当硬约束，不能留给 TODO。
- **可迁移模式**：自研第一天就定三条不变量并用测试锁住：① 人口/影响力/文化权重守恒（成对事务 delta）；② 存档必须包含所有历史事实（含编年史）；③ 内容 id 一律 Schema 化（无 switch 硬编码）。
- **适用边界与代价**：强守恒/事务日志会增加内存与代码复杂度（每格一个 delta 字典）；与“快速迭代”的 Mod 文化有张力——折中方案是只在“结算点”做守恒断言 + 回归测试，运行时不做昂贵校验。
- **对自研 WorldBox-like 的落点**：把这一条当作“避坑清单”评审每个新子系统：人口、粮食、文化、外交、战争、语言、历史记录。

---

（附：精华 19–22 为可选补充，若篇幅允许可扩充：① 发现事件用“地形因子决定随机延迟”的写法 [见 discoveryEvents.json]；② 地图编辑器撤销重做栈与 `EditorAction` 规格 [Manager.cs:343-344、588-684]；③ 3D 球面八面体网格与双视图 [PlanetScript/OctahedronSphereCreator]；④ 自动化测试 `SaveLoadTest` 在“事件快照 + 调用计数”上的比较维度 [Tests/SaveLoadTest.cs:15-80]。）
