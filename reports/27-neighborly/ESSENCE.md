# 27-neighborly 精华提炼卡（ESSENCE）

> 使用说明：本卡从 Neighborly 2.5.0 源码中提炼“真正值得抄或值得警惕”的机制。每条包含：机制（含锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。所有锚点均为仓库内 `路径:行号`，详见 `REPORT.md` 与 `APPENDIX.md`。

### 精华 1：事件即行为——`LifeEvent` 的“实例化/考虑/执行”三件套

- **机制**：角色行为不是由独立 System 或 GOAP 规划器驱动，而是注册在 `LifeEventLibrary` 中的 `LifeEvent` 子类；`LifeEventSystem.on_update` 每月对每个 `Active+Character` 遍历全部事件类型，调用 `event_type.instantiate(character)` 做硬资格与角色绑定，命中则 `get_probability()`，≥0.5 的事件进入候选池，按概率加权 `rng.choices` 抽 1 个并 `dispatch()`（`src/neighborly/systems.py:782-835`、`src/neighborly/life_event.py:223-348`）。每个事件实现 `__init__`（绑定 `EventRole`）、`execute()`（改世界）、`instantiate(subject)`（找对象）、考虑函数、`__str__()`（单句文本）。示例见 `src/neighborly/plugins/default_events.py:43-209`（求职）。
- **设计洞察**：把“可行性判断 + 对象选择 + 倾向权重 + 状态变更 + 文本输出”收拢在同一事件类里，新增行为只需新增一个类并注册，系统数量恒定；同时把“谁/对谁/何时”的结构化角色绑定与叙事文本绑定在同一对象上，天然服务事件史与故事生成。
- **可迁移模式**：`LifeEventLibrary: OrderedSet[Type[LifeEvent]]`；`instantiate → Optional[LifeEvent]`；`get_probability() → float`；`dispatch() → 通知监听器 → 记录历史 → execute → 可级联派发`。适合任何“角色每月/每回合做一件事”的模拟。
- **适用边界与代价**：没有目标记忆、计划、需求与意图栈；每角色每步最多 1 个事件，无法表达“同时进行多项活动”；每步全量枚举事件类型并可能全表扫描世界（求职事件每次查询全部可营业企业），事件/角色规模上去后是首要热点；缺少冷却、互斥与优先级。阈值 0.5 会把低基率事件直接屏蔽（见第 4.2 节退休概率推算）。
- **对自研 WorldBox-like 的落点**：作为宏观/微观角色“日常行为”的默认范式；补三件事即可上生产——事件索引（按需要组件/标签预筛候选）、冷却/互斥标签、分频/LOD。叙事生成再在事件流之上做 sifting。

### 精华 2：带否决的算术平均概率公式（考虑项语义）

- **机制**：`LifeEvent.get_probability()`：`cumulative = base_probability`，`count = 1`；对每个考虑项（类上 `@event_consideration` 收集的 + 外部 `EventConsiderations` 注册的）求分：`>0` 累加并 `count += 1`；`==0` 直接 `cumulative=0; break`（否决）；`<0` 忽略（不适用）。最后返回 `cumulative / count`（`src/neighborly/life_event.py:288-318`）。地点偏好 `LocationPreferences.score_location` 使用同构公式，基础分 0.5（`src/neighborly/components/location.py:193-226`）。
- **设计洞察**：一个公式同时表达四种语义：基率、加分、否决（0）与不适用（-1 负分）。它比“连乘概率”更易调试：每个考虑项对最终分数的影响可单独计算与解释；比“加权求和”更难被某一项极端值主导。`count` 以 1 起算把基率也当作一项参与平均，使“只有一个考虑项”时不会因分母为 0 或跳过基率而失真。
- **可迁移模式**：`score = (base + Σ positive_i) / (1 + #positive)`，遇 0 归零；考虑项函数签名 `(event) -> float`，约定 `-1` 表示不适用、`0` 表示硬否决。可加 `weight` 扩展（如 `base` 权重可配）。
- **适用边界与代价**：算术平均意味着“多加一个弱考虑项会稀释已有强项”（考虑项数量本身影响权重）；没有归一化裁剪（>1 的分也会拉高）；返回值不显式限制在 [0,1]（代码依赖各考虑项自行返回合理范围）；缺少“必须/优先”权重。
- **对自研工作流**：直接作为事件/决策/候选地点/候选对象的统一打分协议，禁止在业务代码里写 `if` 拼概率；在编辑器中展示每个考虑项的分值与否决原因，便于调试“为什么这个事件不发生”。

### 精华 3：有向关系图——把每条关系做成独立实体

- **机制**：`Relationship(owner, target)` 挂在独立 GameObject 上，并带 `Stats`（`reputation`、`romance`、`compatibility`、`romantic_compatibility`、`interaction_score`）、`Traits`（`dating/spouse/friend/enemy/boss/coworker/...`）与 `SocialRules`（`src/neighborly/helpers/relationship.py:18-71`、`src/neighborly/components/relationship.py:20-62`）。角色侧 `Relationships` 组件以 `outgoing/incoming: dict[GameObject, GameObject]` 做邻接索引（`relationship.py:65-251`）；`get_relationships_with_traits(obj, *traits)` 做 O(度数) 过滤（`helpers/relationship.py:144-167`）。
- **设计洞察**：A 对 B 与 B 对 A 是两条独立边，可分别持有数值与状态；关系本身可挂特质、可被事件引用为角色、可被序列化与检查；`reputation/romance` 的有界性与 `compatibility/romantic_compatibility` 的“漂移速度”语义把“当前情感”与“长期趋势”分离（`docs/source/relationships.rst`）。
- **可迁移模式**：`Character.relationships: {outgoing: Map<id, relId>, incoming: Map<id, relId>}`；`Relationship{owner, target, stats, traits, rules}`；关系状态一律用标签/特质而非枚举字段，便于数据扩展。
- **适用边界与代价**：每个熟人关系 ×2 个实体对象；长跑不销毁、不剪枝导致 O(E) 对象与关系图膨胀；无权重/强度分级来丢弃弱关系；字符串特质 id 使查询依赖约定。
- **对自研 WorldBox-like 的落点**：用于家族史、婚姻、友谊、职场、派系偏见；但把边存为紧凑记录（或列式表）并限制“认识”人数（如仅同聚落/同职业/家族），再按 LOD 懒建详细关系对象。

### 精华 4：可逆特质效果束（Trait = Effects + 冲突 + 继承自父类）

- **机制**：`TraitLibrary` 中的特质 GameObject 带 `effects: list[Effect]` 与 `conflicting_traits`；`Traits.add_trait(trait)` 先查重与双向冲突检查，加入集合后更新冲突集合并调用 `Trait.apply(target)`；`remove_trait` 重新计算冲突集合并 `Trait.remove(target)`（`src/neighborly/components/traits.py:87-107, 148-226`）。`Effect` 子类四种：`StatBuff`（给 Stat 加带 `source` 的 `StatModifier`）、`IncreaseSkill`（永久加技能，remove 为空操作）、`AddLocationPreference`（加规则）、`AddSocialRule`（加规则），JSON 中 `"type"` 按类名反射构造（`src/neighborly/effects/effects.py:27-249`、`src/neighborly/libraries.py:207-235`）。
- **设计洞察**：把“性格/出身/状态/关系标签”的数值与行为影响全部数据化、可叠加、可撤销；`source` 指针让撤销不必遍历枚举，只需 `remove_modifiers_from_source`。单元测试验证 `gullible` 加/移除后 sociability 与关系 reputation 回滚（`tests/test_traits.py:80-105`、`tests/test_relationship.py:93-115`）。
- **可迁移模式**：`Effect{description, apply(target), remove(target), instantiate(world, params)}`；`Trait.effects` 在 `Traits.add/remove` 中 apply/remove；`Stat` 的修正器按 `source` 撤销。
- **适用边界与代价**：`AddSocialRule.remove → remove_social_rule` 在 `helpers/relationship.py:206` 误调 `add_rule`，导致角色残留规则、后续新关系会再次套用（代码阅读发现，未运行验证）；`IncreaseSkill` 被设计为不可撤销（apply 永久改 base_value），若语义要求可回滚需另设“临时技能加成”；`TraitDef` 中 `stat_modifiers/skill_modifiers/inheritance_chance_*` 等字段未在 `DefaultTraitDef` 接线。
- **对自研 WorldBox-like 的落点**：这是“特性/血统/族群/装备/状态/文化”统一实现的最省事方式：一个 `TraitDef` + 若干 `StatBuff/AddSocialRule` 即可造出新物种或宗教偏见；务必修正撤销 bug 并为 `remove_trait → 新建关系` 写回归测试。

### 精华 5：社会规则数据化（`AddSocialRule` + `Precondition` 积木）

- **机制**：`SocialRule(preconditions, effects, is_outgoing, source)` 在 `add_relationship` 时按“拥有者出向规则/目标入向规则”自动套用，`add_social_rule` 可回溯应用于既有关系，`remove_all_social_rules_from_source` 按来源撤销（`src/neighborly/helpers/relationship.py:57-71, 170-239`、`src/neighborly/components/relationship.py:254-328`）。示例：`traits.json` 中 `gullible` 对全部关系加 `reputation+5`；`attracted_to_men` 以 `TargetIsSex: MALE` 为条件给 `romance+15/romantic_compatibility+5`；`family/parent/child/sibling/...` 用 `romance` 负值阻止亲属婚恋（`src/neighborly/plugins/data/traits.json`、`src/neighborly/preconditions/defaults.py:128-151`）。
- **设计洞察**：将“社会规范/偏见/性取向/亲缘禁忌”写成规则而非硬编码分支，使新文化/新种族只需组合已有前置条件与效果；规则按关系目标特质判断，可表达“对某类人的普遍态度”。
- **可迁移模式**：`SocialRule{preconditions: list[Precondition], effects: list[Effect], is_outgoing: bool, source}`；关系创建时套用双方规则；规则修改时重算既有关系；`Precondition` 是 `(GameObject) -> bool`、`Effect` 是 `apply/remove(GameObject)`。
- **适用边界与代价**：规则只在关系创建/新增/移除时应用，不会因“关系目标后来获得了某特质”自动重评（例：某人变成吸血鬼后，旧关系不会自动触发 `TargetHasTrait: vampire` 规则，除非通过 `add_social_rule` 重新应用）——这是数据驱动规则的隐性限制（`[归纳]`，见 `helpers/relationship.py:57-71` 只在新关系时检查）；`betraying` 的前置条件 `HasTrait: friendly` 检查对象是关系实体而非角色，实际很难命中（见 REPORT 12 章）；误调 `add_rule` 的撤销 bug。
- **对自研 WorldBox-like 的落点**：可用于宗教/文化/种族偏见、阶级歧视、亲缘禁忌、职业尊重；但需要增加“目标状态变化时重评相关关系”的机制（脏标记或事件触发），不要只在新关系时计算。

### 精华 6：无坐标空间——常去地点集合 + 地点偏好评分

- **机制**：不建模实体精确位置；角色有 `FrequentedLocations`，地点有 `FrequentedBy`；`UpdateFrequentedLocationSystem` 每月对 `life_stage >= YOUNG_ADULT` 且常去地点 <4 的角色，评分所有 `Business+OpenToPublic+Active`（基础 0.5、规则带否决均值、阈值 0.4），加权抽签补齐（`src/neighborly/systems.py:483-569`、`src/neighborly/components/location.py:19-229`）。`MeetNewPeopleSystem` 按共享常去地点数加权让角色相识（`systems.py:838-889`）。文档直接写明：按日程在离散地点间移动会拖慢运行，故被移除（`docs/source/location-preferences.rst:49-52`）。
- **设计洞察**：日常社交只需要“可能遇见谁”的概率分布，而非精确坐标；常去地点集合 + 权重评分以 O(规则数×地点数) 的月成本换掉了寻路、时间表与场景图，是数百年推演的关键减法。
- **可迁移模式**：`Character.frequented: OrderedSet[LocationId]`、`Location.frequented_by: OrderedSet[CharacterId]`；`LocationPreferenceRule{preconditions, probability}`；每月补足、上限 4、阈值 0.4；共享地点数作为相遇权重与 `interaction_score` 增量。
- **适用边界与代价**：不能回答“此刻谁和谁在同一地点”；没有营业时间/季节；新企业出现后只有当旧地点低于上限且重新评分时才会进入常去列表（常去集合不会自动替换已满的 4 个，除非业务关闭清空）；文档写 5 个而代码是 4 个。
- **对自研 WorldBox-like 的落点**：宏观历史层直接采用；可视/玩家近场层可选叠加真实网格与日程（LOD 双层），并让常去地点作为“NPC 计划去往的语义地点”，与网格位置互不冲突。

### 精华 7：生成表 + 容量槽位 + 人口门槛——聚落程序化装配

- **机制**：`DefaultSettlementDef.instantiate` 按地区条目创建 `District`，`DefaultDistrictDef` 为地区生成三张 Polars 表（business/residence/character spawn table），条目支持 `with_id`/`with_tags`（后者从库中随机选一个定义）；住宅建筑由 `residential_units` 个 `ResidentialUnit` 子实体构成；每月系统按 `spawn_frequency` 加权、受 `max_instances`、`required_population/min_population` 与地区剩余槽位约束来建房/建企业/入住（`src/neighborly/defs/defaults.py:151-318, 380-409`、`systems.py:123-353`）。
- **设计洞察**：把“世界容量”做成可配置数据：槽位×住宅单元决定人口上限；人口阈值解锁更高级建筑；距离-数量上限控制同类建筑密度。生成过程是“每月增量长出来”，天然形成城镇扩张史而非一次性随机撒点。
- **可迁移模式**：`SpawnTable` 行 `{name, spawn_frequency, max_instances, min_population|required_population, instances}`；选择器 `filter(条件) → rng.choices(weights=spawn_frequency)`；`District.{population, residential_slots, business_slots}` 计数维护。
- **适用边界与代价**：生成表用 Polars 存几行小表属过度设计；入住先于建房导致新住宅有 1 个月空置；`CharacterSpawnTable` 只按性别/物种随机，不生成整户家庭（文档明示为简化）；`DefaultCharacterDef` 忽略 `sex` 与 `options.age`；生成过程依赖顶层系统顺序（隐式）。
- **对自研 WorldBox-like 的落点**：可作为聚落/王国内城镇扩张、建筑解锁、人口承载的骨架；建议用普通数组+权重累积替代小 DataFrame，并把“生成/解锁条件”抽成可数据化的需求函数（人口、粮食、资源、时代）。

### 精华 8：定义编译器——`extends` / `variants` / `tags` 与标签查询

- **机制**：所有内容定义继承 Pydantic `ContentDefinition{definition_id, variants, extends, is_template, tags}`（`src/neighborly/defs/base_types.py:35-47`）。初始化时 `compile_definitions` 递归合并父定义（`parent.model_dump(exclude_unset=True)`）与父标签，再展开每个 `variant` 为 `父ID.变体名` 的新定义并清空 `extends/variants`（`src/neighborly/defs/definition_compiler.py:26-118`）。`get_with_tags(options, tags)`：无 `~` 前缀的为必需标签，`~` 前缀为可选标签；先筛必需全满足，再取命中可选标签最多的一组（`src/neighborly/helpers/content_selection.py:10-57`）。
- **设计洞察**：以少量“模板定义 + 变体 + 标签”支撑大量内容；标签既可用于“随机选定义”（如地区 `with_tags: ["urban","suburban"]`，`tests/data/settlements.json`），也可作为内容分类与效果前置条件（`HasTrait` 查的是特质 ID 而非 tags，但标签可驱动选择）。Pydantic 提供加载期字段校验，错误信息附带原始 JSON（`libraries.py:95-117`）。
- **可迁移模式**：`ContentDef{id, extends:[], variants:[{name, tags, ...overrides}], tags:set}`；递归 `Compile(def)` → `merged = parent ∪ self`；变体 ID 用 `parent.variant`；标签匹配返回最高分并列集合。
- **适用边界与代价**：`is_template` 只是标记，无“跳过实例化模板”的逻辑；变体不支持删除父字段（只能覆盖）；无跨定义引用校验（父定义不存在会 `KeyError`）；`definition_type` 以类名 `DefaultSpeciesDef` 而非稳定别名注册，文档写 `species` 会失败；无 schema 版本号/迁移。
- **对自研 WorldBox-like 的落点**：适合做“种族模板→亚种变体”“文化模板→地区变体”“建筑模板→等级变体”；建议补 `content_version`、稳定类型别名（`species`/`trait`）、引用完整性检查与报错聚合。

### 精华 9：抽象工厂 + Library + 类型注册的“内容/实例”双层模型

- **机制**：`defs/base_types.py` 定义抽象 `*Def`（带抽象 `instantiate`），`defs/defaults.py` 提供默认具体实现；`libraries.py` 的 `ContentDefinitionLibrary` 存 `definitions: dict[id, Def]` 与 `definition_types: dict[name, Type]`，`add_definition_from_obj` 用 `definition_type` 字段（缺省 default）反射校验；技能/特质/职业另有 `instances: dict[id, GameObject]`，在初始化时由 `instantiate(world)` 创建并注册（`simulation.py:356-411`、`libraries.py:40-118, 120-173, 254-279`）。
- **设计洞察**：把“作者写的数据定义”与“运行时不可变/可被组件引用的实例（如特质 GameObject、技能 GameObject、职业 GameObject）”分开：定义可变/可编译，实例可被组件（如 `Skills`、`Traits`）引用为实体 ID，进而参与关系、查询、导出；`Character.species` 直接引用 TraitLibrary 中的物种实例。
- **可迁移模式**：`Def`（数据/校验/工厂）+ `Library.definitions`（按 id）+ `Library.instances`（按 id 存运行时只读实例）；`EffectLibrary/PreconditionLibrary` 只存类型表（无实例），按需 `create_from_obj` 构造参数化对象。
- **适用边界与代价**：类型名与类名强绑定，重命名类即破坏存档内容；无热重载（加载/编译在初始化阶段发生，`Instantiate*System` 跑完后库内容固定）；`SkillLibrary`/`TraitLibrary`/`JobRoleLibrary` 的 `definitions.clear()` 后被编译结果覆盖，若初始化时定义有引用缺失会抛 `KeyError`（`compile_definitions:71-78`）。
- **对自研 WorldBox-like 的落点**：适合内容量大的 Mod 平台；但建议用稳定字符串类型名 + 版本化 schema，并把编译/实例化分为可重入的加载阶段，避免“启动后不能热加内容”。

### 精华 10：低频 ECS 的调度层——System 分组、生命周期钩子与注册顺序

- **机制**：`SystemManager` 是 `SystemGroup` 树根；`SystemGroup.add_child(system, priority)` 按优先级降序排序，`on_update` 对每个子节点执行 `on_start_running → should_run_system → on_update → on_stop_running`（`src/neighborly/ecs.py:814-887`）。`Simulation` 注册 5 个顶层组（`InitializationSystems/DataCollectionSystems/EarlyUpdateSystems/UpdateSystems/LateUpdateSystems`），`InitializationSystems` 重写 `on_update` 在子节点跑完后 `set_active(False)` 自关闭（`simulation.py:148-225`、`systems.py:80-90`）。空组 `Early/DataCollection/Late` 是给插件/采样系统预留的扩展槽。
- **设计洞察**：在“每月一 tick、系统数量固定”的低频模拟里，ECS 的价值不在性能（作者自认不如 C++/C#，`docs/source/ecs.rst:12`），而在“数据组件 + 可插拔系统”的组合与调试友好；“初始化组自关闭”“空阶段组”让启动逻辑与周期逻辑分离且模组有稳定挂钩。
- **可迁移模式**：阶段组 + 系统 active 标志 + `on_add/on_start_running/should_run/on_update/on_stop_running`；启动系统一次性运行后禁用；DataCollection 阶段单独成组，便于“模拟与数据采样”解耦。
- **适用边界与代价**：`SystemManager.add_system(system, system_group=...)` 未把 priority 传给 `add_child`（`ecs.py:930`），组内插入点不可控；没有依赖声明/拓扑排序；`SystemGroup.set_active` 递归设置子节点（`:829-832`），恢复时可能意外启用已单独停用的系统；`InitializationSystems` 被 `set_active(False)` 后若想重跑需手动 `on_update`。
- **对自研 WorldBox-like 的落点**：保留“阶段组 + 空扩展槽 + 一次性初始化组”的简洁结构；若系统数量增至几十个，建议加入显式 `after/before` 依赖解析与组内 priority 传递。

### 精华 11：`Stat` 修正器计算与脏标记

- **机制**：`Stat(base_value, bounds, is_discrete)` 持 `_modifiers: list[StatModifier]`（按 `order` 排序，默认 `order = int(modifier_type)`：FLAT=100、PERCENT_ADD=200、PERCENT_MULTIPLY=300）；`recalculate_value()` 先加 FLAT，再把连续 PERCENT_ADD 合并求和后 `final *= 1 + sum`，PERCENT_MULTIPLY 逐个 `final *= 1 + m`，最后 clamp 到 bounds、离散则 `math.trunc`（`src/neighborly/components/stats.py:24-219, 222-266`）。`base_value` setter 与修正器增删置 `_is_dirty=True`，读取 `.value` 时懒重算（`:92-97, 169-201`）。
- **设计洞察**：区分“永久基值（如技能成长、健康衰减直接改 base_value）”与“可撤销修正（特质/社会规则/职业加成）”；语义类似 ARPG 的 flat/inc/more 体系，确定性、可解释、便于测试（`tests/test_stats.py`、`tests/test_relationship.py:93-115`）。
- **可迁移模式**：`Stat{base, modifiers[], bounds, discrete, dirty}`；`add_modifier/remove_modifier/remove_modifiers_from_source(source)`；`normalized` 仅对 bounded 有效（否则抛错）。
- **适用边界与代价**：`remove_modifiers_from_source` 线性扫描列表；`add_modifier` 每次排序；无界属性（关系上的 `compatibility/romantic_compatibility`）无法 `normalized`（若业务误用会抛 `ValueError`）；修正器 `order` 允许自定义但无冲突处理。
- **对自研 WorldBox-like 的落点**：作为角色/聚落/关系/建筑统一属性层；对高频更新的属性可缓存 `value` 或批处理脏重算；给 `normalized` 增加显式 `clamp01` 或给出默认 bounds，避免调用方踩无界异常。

### 精华 12：历史优先——全局/个人事件史与 `dispatch` 顺序

- **机制**：`LifeEvent.dispatch()` 顺序：`super().dispatch()`（通知 `EventManager` 监听器）→ 若 `log_event`：对 `roles` 中 `log_event=True` 的 GameObject 追加到其 `PersonalEventHistory`（角色与企业都有该组件，`defs/defaults.py:499, 799`），并把事件加入资源 `GlobalEventHistory`（`dict[event_id, LifeEvent]`），同时 `_logger.info("[date] event.__str__()")` → 最后 `execute()`（`src/neighborly/life_event.py:320-331`、`:351-386, 444-473`）。`EventRole(name, gameobject, log_event)` 决定事件被记到谁的个人史（`life_event.py:37-53`）。
- **设计洞察**：一条事件在“全局史”里是时间线节点，在“个人史”里是角色传记条目；`event_id` 全局递增保序，`roles` 是可查询的实体绑定；可读 `__str__` 与结构化数据同源；离场/死亡只 `deactivate` 保留历史。这为后续故事筛选/谱系/统计提供统一原料。
- **可迁移模式**：`Event{event_id, timestamp, roles:[{name, entityId}], data:{}, __str__()}`；`GlobalEventHistory.events[]` + `PersonalEventHistory`（按角色/家族/城市索引）；`dispatch` 顺序固定为 `listeners → record → execute`。
- **适用边界与代价**：`LifeEvent.to_dict()` 未输出 `_data`（`life_event.py:333-339`），`reason/is_owner` 等丢失；`PersonalEventHistory.to_dict()` 只输出事件 id 列表（`:378-379`），导出需 join；监听器在 `execute` 之前触发，读到的是变更前状态；事件在 `execute` 抛异常时已入史；没有事件因果链字段（父子事件只能靠相邻 event_id 与文本推断）；`_logger` 每秒输出所有事件，大规模模拟需调日志级别。
- **对自研 WorldBox-like 的落点**：直接照搬这条记录管线；额外把 `data` 序列化、加 `caused_by_event_id`/`parent_event_id` 以形成因果树，供故事筛选（模式匹配“A 因 B 而 C”）使用；将 `PersonalEventHistory` 按需索引（角色/家族/城市）以支撑史书查询。

### 精华 13：低保真社交动态——被动漂移 + 共享地点相遇

- **机制**：`PassiveReputationChange`/`PassiveRomanceChange` 每月对每条 `Active` 关系：`chance = 0.05 × (1 + max(1, interaction_score/10))`；命中则 `reputation.base += compatibility`、`romance.base += romantic_compatibility`（`src/neighborly/systems.py:621-672`）。`MeetNewPeopleSystem` 每月按角色 `sociability.normalized` 概率触发，遍历其 `FrequentedLocations` 中的 `FrequentedBy`，统计候选中“尚无关系”者被共享地点命中的次数作为权重，抽 1 人建立双向关系并把计数加到双方 `interaction_score`（`systems.py:838-889`）。`interaction_score` 由 `boss/employee/coworker/parent/live_together` 等特质经 `StatBuff` 提高，从而放大被动漂移（`plugins/data/traits.json`、`simulation.py:263-463`）。
- **设计洞察**：不建模“一次对话”，而是用“互动频率→漂移概率→兼容性决定漂移方向与幅度”的三段式，低成本产生长期关系演化；共享地点数作为弱连接权重，自然形成小世界/朋友圈。
- **可迁移模式**：关系每周/月：`p = base_p × (1 + interaction_boost)`，命中则按兼容性增量更新好感/浪漫；走向：`sociability` 概率 × 共享场景数权重 → 新建弱关系。
- **适用边界与代价**：只有“增加”没有“衰减到 0”的均值回归（除事件扣分外，好感会单调积累）；`interaction_score` 超出 10 不封顶（虽有 bounds=(0,10)，`StatBuff` 添加的修正器会被 clamp，但 `MeetNewPeopleSystem` 直接改 `base_value` 不受 clamp 约束，见 `systems.py:881-889`，`[归纳]`）；无关系遗忘/剪枝，长跑关系数增长；相遇概率依赖随机抽样。
- **对自研 WorldBox-like 的落点**：适合做“聚落史中的友谊/婚姻/世仇自然生长”；建议加“减量机制”（长期不见面、事件负面影响、关系衰减）与关系上限/剪枝，并让互动分值真正封顶。

### 精华 14：职场与继承闭环——职位/企业/人口/生成表耦合

- **机制**：企业先以 `PendingOpening` 占位（`SpawnNewBusinessesSystem`）→ `StartBusiness`（角色无 `Occupation`、满足业主角色要求）把 `owner` 设为角色并加 `OpenForBusiness/OpenToPublic` → `StartANewJob` 从 `get_open_positions()` 补员工 → `JobPromotion` 在同一企业找更高 `job_level` 的空岗 → `FiredFromJob`（基率 0.1，考虑 `1-stewardship` 与 `1-reliability²`）→ `LeaveJob` → `Unemployed(timestamp)`；业主退休 `Retire`：对每个员工构造 `PromotedToBusinessOwner` 候选，`get_probability() >= 0.6` 者加权抽 1 继任，否则 `BusinessClosedEvent` 引发全员 `LaidOffFromJob`、生成表 `decrement_count`、地区 `remove_business`、清空常去者、`deactivate`（`src/neighborly/plugins/default_events.py:211-335, 829-931, 1586-1804, 1806-1887`、`src/neighborly/events/defaults.py:381-471, 609-676`）。
- **设计洞察**：用少量事件就能形成劳动力市场循环：空岗→就业→晋升→解雇/退休→接班或倒闭→失业→再就业或离乡；升职/继承门槛用概率评分而非硬条件，使“能力+关系+随机”共同决定结果；倒闭时同步更新生成表与地区槽位，保持宏观容量一致。
- **可迁移模式**：`Business{owner, owner_role, employees→role, employee_roles→remaining}`；`Occupation{job_role, business, start_date}`；`Unemployed{since}`；`Retire` 内部构造 `PromotedToBusinessOwner` 候选并设阈值 0.6；企业关闭做“员工解雇 + 槽位/计数回收 + 常去者清理 + 失活”四步。
- **适用边界与代价**：`DefaultJobRoleDef` 把 `requirements=[]` 硬编码，导致技能门槛与晋升要求不生效（`defs/defaults.py:760`）；业主死亡走 `LeaveJob` 不触发 `BusinessClosedEvent`，留下无主仍在营业的企业（`events/defaults.py:422-435` 对比 `:496-500`）；`promoted_to_business_owner.instantiate` 恒返回 None（只能被 `Retire` 内部构造）；企业名默认被写成空串（`defs/defaults.py:821-822`）；`StartANewJob` 每次都全量扫描企业。
- **对自研 WorldBox-like 的落点**：可作为“城镇经济/家族企业/职业流动”的轻量骨架；迁移时把岗位要求真正接入任务/技能系统，给企业加“无主倒闭超时”，并把名称/生成表计数等一致性放进同一事务或校验器。

### 精华 15：低保真时间模型——月步进 + 日期差分频 + 无调度器

- **机制**：`SimDate` 只有月/年/累计月；所有周期逻辑通过三种方式表达：①每月 tick 的系统（老化 +1/12 岁、健康 −decay/12、被动漂移 0.05、入住 0.5）；②日期比较（`Pregnant.due_date` 9 个月、`Unemployed.timestamp.total_months` 差值、`Retire` 阶段、年龄阈值事件）；③显式概率/权重。ECS 层无“每 N tick”调度器；时间推进在系统全部执行之后（`src/neighborly/datetime.py:16-125`、`src/neighborly/simulation.py:511-514`、`systems.py:572-672`、`plugins/default_events.py:86-97, 813-820`、`systems.py:684-694`）。
- **设计洞察**：把“时间分辨率”降到与叙事目标匹配的最低档（月），换来“数百年”可跑；用日期差分而非计时器/协程降低状态复杂度；所有系统顺序固定，便于推理与复现。
- **可迁移模式**：`SimDate{total_months}` 单一绝对时间戳；事件/组件引用日期而非倒计时；概率漂移替代每 tick 精确变化；`Simulation.step()` 的“系统→日期+1”顺序要文档化。
- **适用边界与代价**：无法表达日/时级事件、营业时间、季节与短时任务；同月内多个系统共享同一日期，事件时间戳只精确到月；没有协程/延迟任务队列，若需要“30 天后触发”只能靠组件存日期 + 某系统扫描；`SimDate` 作为共享资源可变（`Simulation.date` 直接返回资源对象，外部误改会影响全局）。
- **对自研 WorldBox-like 的落点**：宏观层沿用月/年 tick；给延迟任务加最小堆事件队列（按 `total_months` 到期轮询），并把“日/时”留给局部高保真 LOD；`SimDate` 改为不可变值对象或提供受控推进接口。

### 精华 16：导出—分析工作流（to_json / Polars SQL / BatchRunner / 可扩展检查器）

- **机制**：`Simulation.to_json()` 导出 `seed + gameobjects(含组件 dict) + events + data_tables`（`simulation.py:516-546`）；`create_sql_db(sim)` 遍历 GameObject 按组件建表（Character/Skills/Stats/Relationships/Traits/Occupation/Business/JobRole/Pregnant/Resident/District/Settlement/FrequentedLocations 专用 builder），把事件展开为 `events(event_id,event_type,timestamp)` 与 `event_roles(event_id,role,gameobject)`，并入 `DataTables`，返回 `pl.SQLContext`（`data_analysis.py:128-170, 558-634`）；`BatchRunner + Metric` 顺序跑多实例并聚合（`:33-125`）；`inspection.py` 提供 18 段可扩展终端表格（`inspection.py:579-675`）；`DataTables.create_table/add_data_row/get_data_frame` 做模拟内时序采样（`data_collection.py:49-127`）。
- **设计洞察**：把“模拟结果”直接做成关系表 + 事件角色表，研究者可用 SQL 做任意切片（如 `SELECT * FROM events WHERE event_type='StartDating'`，见 notebook 第 28 格）；数据收集系统独立成组，方便插件在不改核心的情况下采样；检查器可扩展段落，支持模组自定义面板。
- **可迁移模式**：导出时把每个组件展成“表 + 外键 id”，事件展成“事件表 + 角色绑定表”；分析层用 Polars/DuckDB；批跑器 `factory × n_instances × years` + `Metric.extract_data` / `get_aggregate_data`；采样系统挂 `DataCollectionSystems`。
- **适用边界与代价**：导出不完整（`LifeEvent._data` 丢失、多个组件 `to_dict` 为空、`PersonalEventHistory` 只存 id、无当前日期/RNG/系统状态）；无读档；`BatchRunner` 串行无缓存/断点；Polars 0.19 API 在更新版本可能变动；事件角色表只给 `role name + gameobject uid`，不含事件级 `data`，复杂故事筛选需自建宽表。
- **对自研 WorldBox-like 的落点**：把“分析/导出”视为一等公民：事件表包含 `data_json`、`parent_event_id`、`location_id`、`importance`；提供 Parquet/Arrow 增量落盘；批跑支持多进程与种子网格；检查器段落作为“世界历史浏览器”的雏形。

### 精华 17：数据驱动的边界与插件契约（JSON 描述数据、Python 描述行为）

- **机制**：JSON/YAML 仅能声明定义（聚落/地区/住宅/企业/职业/技能/特质/物种/角色）与规则（`effects`/`preconditions` 由 `"type"` 类名反射）；行为（`LifeEvent` 子类、`Effect`/`Precondition` 子类、系统）必须写 Python 并注册（`loaders.py:31-233`、`libraries.py:176-235, 286-302`、`plugins/default_events.py:1900-1919`）。插件 = 可导入模块/包，导出 `load_plugin(sim)`（`docs/source/plugins.rst:6-25`、`README.md:114-122`）。
- **设计洞察**：在“可读/可分享内容”与“必须写代码的新规则”之间画出清晰界线：数据管数值、规则积木与内容装配，代码管行为逻辑与注册；插件只用公开 loaders/helpers，不改核心源码，作者称“安全的第三方插件”虽无沙箱但接口简单。
- **可迁移模式**：`Plugin = Python module with load_plugin(sim)`；`Loader` 负责解析→Pydantic→Library；`TypeRegistry`（Effect/Precondition/LifeEvent）负责 `"type"`→类；数据文件顶层字典按 id 命名。
- **适用边界与代价**：插件是任意 Python 代码，无沙箱/版本声明/权限模型；`EffectLibrary/PreconditionLibrary` 用 `type` 反射且无 schema 校验（`KeyError` 直接冒出）；定义字段存在“声明未接线”（遗传、`stat_modifiers`、`periodic_*`）与“文档过期”；包已归档，无后续兼容承诺（`docs/source/index.rst:34`）。
- **对自研 WorldBox-like 的落点**：保留“数据内容 + 代码规则 + 模块插件”的三层边界；若面向创作者生态，增加 JSON Schema 导出、类型别名稳定契约、插件清单（名称/版本/依赖/能力声明）与错误聚合报告；用沙箱/热重载时，将插件编译为受限脚本或进程外服务（`[推断]`）。

### 精华 18：反例精华——“半成品管线”与隐性一致性债务（务必警惕）

- **机制/证据**：①`DefaultJobRoleDef.instantiate` 硬编码 `requirements=[]`（`defs/defaults.py:760`），JSON 中技能要求被丢弃、`JobRole.check_requirements` 恒真（`components/business.py:308-310`）；②`remove_social_rule` 误调 `add_rule`（`helpers/relationship.py:206`），特质移除后社会规则仍残留在角色规则列表，新关系会重新套用；③业主死亡只 `LeaveJob` 不关店（`events/defaults.py:422-435` vs `:496-500`），产生无主僵尸企业；④`DefaultBusinessDef.initialize_name` 把企业名写成空串（`defs/defaults.py:821-822`）；⑤`LifeEvent.to_dict` 丢弃 `_data`（`life_event.py:333-339`）；⑥`DefaultCharacterDef` 重复添加 `Traits()`（`defs/defaults.py:492, 576`）且用 `is not ""`（`:542`）；⑦`helpers` 多个 `register_*` 重复 `add_definition`（`helpers/character.py:54-55` 等）；⑧`clear_dead_gameobjects` 的 `delete_entity` 条件几乎恒假（`ecs.py:1326-1327`）；⑨ `DefaultCharacterDef.initialize_traits` 未实现随机特质上限，`n_traits` 文档参数不存在（`docs/source/characters.rst:120-124`）。
- **设计洞察**：这些不是孤立的笔误，而是“重写过程中旧字段/旧文档/新 Pydantic 管线并存 + 缺少端到端回归测试”的系统性债务：单测覆盖的是手动构造的局部对象（如 `test_relationship` 只验既有关系），没有覆盖“默认工厂把定义字段全部接线”与“移除特质后新建关系”这类跨流程不变量。
- **可迁移模式**：定义字段与工厂实现之间加“字段消费检查”（例如遍历 `TraitDef` 字段确认被 `DefaultTraitDef` 使用或标记 deprecated）；为每个事件/效果写“默认 JSON→实例化→行为”的黄金路径测试；对跨实体计数（企业 owner、员工、名额、人口、槽位、生成表 instances）写不变量断言（如 `sum(instances)==active businesses`、`∑employee_roles 剩余名额 == 岗位缺口`）。
- **适用边界与代价**：本报告未运行代码验证上述缺陷；其中 `remove_social_rule`、僵尸企业等需以实际用例复现后才能定级，但代码路径清晰。
- **对自研 WorldBox-like 的落点**：把“数据定义字段必须被工厂/系统消费”和“移除/撤销后新对象不受旧规则影响”列为 CI 不变量测试；在内容加载器启动时做引用完整性与未知字段报错（不要静默忽略）；为“店无主/无住房/无岗位”等状态加一致性巡检系统（每月或导出前跑一遍）。

---

**精华速用索引（按自研优先级）**：①事件三件套（1、2）→ ②关系图与可逆特质/社会规则（3、4、5）→ ③生成表/编译/标签（7、8）→ ④历史与导出（12、16）→ ⑤低保真空间/时间/职场闭环（6、13、14、15）→ ⑥工程防线（17、18）。
