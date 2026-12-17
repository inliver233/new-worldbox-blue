# 27-neighborly 详实附录（APPENDIX）

> 本附录与 `REPORT.md` 配套，面向施工查阅：A 数据结构字段表；B 关键常量参数表；C 核心算法伪代码/公式；D 端到端调用链；E 证据锚点索引（≥30 条）；F 术语/枚举速查；G 未验证项与待核验清单。所有路径相对 `repos/27-neighborly/`；行号基于 commit `1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3`（v2.5.0）。

## A. 核心数据结构字段表（字段 / 类型 / 语义 / 布局 / 容器）

### A.1 `Character`（`src/neighborly/components/character.py:66-165`）

| 字段 | 类型 | 语义 | 布局 | 容器选型与原因 |
|---|---|---|---|---|
| `_first_name` / `_last_name` | `str` | 名 / 姓；setter 同步 `gameobject.name = full_name` | `__slots__` 实例属性 | 单值，无需容器 |
| `_age` | `float` | 当前年龄（年）；每月 +`1/12` | 实例属性 | 浮点便于月步进累计；导出时取 `int(age)`（`:152`） |
| `_sex` | `Sex(IntEnum)` | `MALE=1/FEMALE=2/NOT_SPECIFIED=3` | 实例属性 | 枚举用于生育/吸引的前置条件（`Sex[params["sex"]]`） |
| `_life_stage` | `LifeStage(IntEnum)` | `CHILD=0/ADOLESCENT=1/YOUNG_ADULT=2/ADULT=3/SENIOR=4` | 实例属性 | 单调序数，可直接 `<`/`>=` 比较做门槛 |
| `species` | `GameObject` | 指向 `TraitLibrary` 中带 `Species` 的物种实例 | 引用（实体 ID + 门面） | 物种参数集中一处，角色只持引用；可复用特质导出的机制 |

### A.2 `Species`（`components/character.py:33-63`）与 `Pregnant`（`:167-193`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `adolescent_age` / `young_adult_age` / `adult_age` / `senior_age` | `int` | 四个生命阶段阈值（岁） | `__slots__` | 默认 `human`：13/20/30/65（`plugins/data/traits.json`） |
| `lifespan` | `int` | 寿命（年），用于 `health_decay = 1000/lifespan`（`defs/defaults.py:635-642`） | `__slots__` | 也用于 `initialize_character_age` 的老年抽样上界（`:567-570`） |
| `can_physically_age` | `bool` | 是否走 `AgingSystem` 的阶段转换（`systems.py:581-602`） | `__slots__` | 若为假，年龄仍增长但阶段不自动转变 |
| `Pregnant.partner` | `GameObject` | 使该角色怀孕的另一方 | `__slots__` | 出生时建立父母/子女关系（`systems.py:696-721`） |
| `Pregnant.due_date` | `SimDate` | 预产期（当前月 + 9 个月） | 值对象副本 | `ChildBirthSystem` 每月比较是否到期（`systems.py:687-694`） |

### A.3 `Stat` / `Stats` / `StatModifier`（`src/neighborly/components/stats.py:24-346`）

| 字段 | 类型 | 语义 | 布局 | 容器选型与原因 |
|---|---|---|---|---|
| `Stat._base_value` | `float` | 无修正器时的基础值；可由系统/事件永久修改（如健康衰减、技能成长） | `__slots__` | 与可撤销修正分离 |
| `Stat._value` | `float` | 缓存后的最终值；读取时若脏则重算 | 实例属性 | 以 `_is_dirty` 懒计算替代每次读都遍历修正器 |
| `Stat._modifiers` | `list[StatModifier]` | 活跃修正器，按 `order` 升序 | 列表 | 保插入顺序并按 `order` 分组；`remove_modifiers_from_source` 线性过滤撤销 |
| `Stat._min_value`/`_max_value`/`_is_bounded`/`_is_discrete` | `float,float,bool,bool` | 边界与离散控制 | 实例属性 | `bounds=None` 时无界（`sys.float_info.min/max` 仅占位，`_is_bounded=False`） |
| `Stat._is_dirty` | `bool` | 是否需要重算 | 实例属性 | `base_value` setter 与 `add/remove_modifier` 置真（`:86-90, 114-162`） |
| `Stats._stats` | `dict[str, Stat]` | 属性名→Stat（如 `"health"`, `"boldness"`, `"reputation"`） | Python dict | 字符串键灵活、便于数据驱动与随机定义（`CharacterDefStatEntry.stat`） |
| `StatModifier.value` | `float` | 修正量 | `attrs.define(slots=True)` | 轻量不可变风格值对象 |
| `StatModifier.modifier_type` | `StatModifierType(IntEnum)` | `FLAT=100`, `PERCENT_ADD=200`, `PERCENT_MULTIPLY=300` | 枚举 | `order` 缺省取 `int(modifier_type)`（`:255-257`） |
| `StatModifier.order` | `int` | 应用优先级（越小越先） | attrs 字段 | 自定义顺序用于分组百分比叠加 |
| `StatModifier.source` | `Optional[object]` | 来源（通常为 Effect 对象），用于撤销与调试 | 引用 | `remove_modifiers_from_source(source)` 定位 |

### A.4 `Traits` / `Trait`（`src/neighborly/components/traits.py:17-235`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `Trait._definition_id` | `str` | 特质定义 ID（如 `"gullible"`、`"spouse"`） | `__slots__` | 逻辑查询键 |
| `Trait._description` / `_display_name` | `str` | 描述 / 显示名（可含 Tracery 语法，实例化时展开，`defs/defaults.py:98-106`） | `__slots__` | 文本生成 |
| `Trait._effects` | `list[Effect]` | 添加时 apply、移除时 remove 的效果列表 | 列表 | 可逆性由 Effect 自身契约保证 |
| `Trait._conflicting_traits` | `OrderedSet[str]` | 与本特质冲突的其他特质 ID | 有序集合 | 去重 + 稳定遍历 |
| `Traits._traits` | `OrderedSet[GameObject]` | 已挂载的特质实例 | 有序集合 | 需要去重与稳定遍历（检查器/导出顺序） |
| `Traits._conflicting_traits` | `set[str]` | 当前所有已挂特质的冲突 ID 并集 | 集合 | 添加/移除时重算（`:170-172, 191-196`） |

### A.5 `Relationship` / `Relationships` / `SocialRule` / `SocialRules`（`src/neighborly/components/relationship.py:20-328`）

| 字段 | 类型 | 语义 | 布局 | 容器选型与原因 |
|---|---|---|---|---|
| `Relationship._owner` / `_target` | `GameObject` | 有向边拥有者与目标 | `__slots__` | 关系是独立实体，可被序列化/引用 |
| `Relationships._outgoing` | `dict[GameObject, GameObject]` | 目标→关系实体 | 哈希表（键 `uid`） | O(1) 查询“我→某人”、O(度数) 遍历全部外向关系 |
| `Relationships._incoming` | `dict[GameObject, GameObject]` | 拥有者→关系实体 | 哈希表 | 反向索引，便于“谁对我”查询与 `deactivate_relationships` |
| 关系上的 `Stats` | `dict[str, Stat]` | `reputation`[-100,100]、`romance`[-100,100]、`compatibility`(无界)、`romantic_compatibility`(无界)、`interaction_score`[0,10] | dict | `add_relationship` 时统一挂载（`helpers/relationship.py:46-50`） |
| `SocialRule.preconditions` | `list[Precondition]` | 需全部满足的谓词（`all(p(rel) for p in ...)`，`:267-269`） | 列表 | 数据驱动，可复用六种内置前置条件 |
| `SocialRule.effects` | `list[Effect]` | 满足时施加到关系上的效果 | 列表 | 典型为 `StatBuff`（`reputation/romance/compatibility`） |
| `SocialRule.is_outgoing` | `bool` | True=拥有者出向规则，False=目标入向规则 | 实例属性 | 在 `add_relationship` 中分别套用（`helpers/relationship.py:57-69`） |
| `SocialRule.source` | `Optional[object]` | 来源（Effect），用于按来源撤销 | 引用 | `remove_all_social_rules_from_source` 匹配 |
| `SocialRules._rules` | `list[SocialRule]` | 该实体遵守的规则 | 列表 | 允许重复检查与移除；`to_dict()` 返回 `{}`（`:327-328`） |

### A.6 `LocationPreferences` / `FrequentedLocations` / `FrequentedBy`（`src/neighborly/components/location.py:19-229`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `FrequentedBy._characters` | `OrderedSet[GameObject]` | 常来该地点的角色 | 有序集合 | 相遇系统遍历候选；需去重 |
| `FrequentedLocations._locations` | `OrderedSet[GameObject]` | 角色常去地点（默认上限 4） | 有序集合 | 每月补足；`len`/`in`/迭代 |
| `LocationPreferenceRule.preconditions` | `list[Precondition]` | 地点需满足的条件（如 `HasTrait: serves_alcohol`） | 列表 | 前置条件接收地点 GameObject |
| `LocationPreferenceRule.probability` | `float` | 条件通过时返回的分数 | 实例属性 | 0 可用来避免去某地（否决） |
| `LocationPreferenceRule.source` | `object` | 来源（Effect） | 引用 | `remove_rules_from_source` 撤销（`:189-191`） |
| `LocationPreferences._rules` | `list[LocationPreferenceRule]` | 角色地点偏好规则表 | 列表 | 每次评分遍历；无缓存 |

### A.7 `Occupation` / `Business` / `JobRole`（`src/neighborly/components/business.py:18-318`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `Occupation._job_role` | `JobRole` | 当前职业角色组件实例 | `__slots__` | 角色最多一个 `Occupation` 组件（`README.md:50`） |
| `Occupation._business` | `GameObject` | 所属企业 | 实例属性 | 可追溯 |
| `Occupation._start_date` | `SimDate` | 入职日期 | 值对象 | 导出为字符串 `YYYY-MM` |
| `Business._owner_role` | `JobRole` | 业主职业角色 | `__slots__` | 企业定义 `owner_role` 实例化得到 |
| `Business._employee_roles` | `dict[JobRole, int]` | 员工岗位→**剩余名额**（添加员工时 `-=1`，移除时 `+=1`） | 字典 | `get_open_positions` 过滤 `count > 0`（`:209-213`） |
| `Business._owner` | `Optional[GameObject]` | 当前业主 | 引用 | 业主死亡后可能为 `None` 而仍营业（见 REPORT 12 章） |
| `Business._employees` | `dict[GameObject, JobRole]` | 员工→岗位 | 字典 | O(1) 判断是否雇员/取岗位 |
| `Business._district` | `GameObject` | 所属地区 | 引用 | 关店时回写生成表计数与地区列表 |
| `JobRole.display_name/description/job_level` | `str,str,int` | 名称/描述/威望等级 | `__slots__` | 晋升按 `job_level > current` 找更高空岗（`plugins/default_events.py:1773-1777`） |
| `JobRole.requirements` | `list[Precondition]` | 岗位要求 | 列表 | **默认工厂硬编码为空**（`defs/defaults.py:760`）；`check_requirements` 用 `all([...])`（`business.py:308-310`） |
| `JobRole.effects` / `monthly_effects` | `list[Effect]` | 入职效果 / 每月效果（如 `IncreaseSkill`） | 列表 | 月效果由 `JobRoleMonthlyEffectsSystem` 应用（`systems.py:892-906`） |
| `JobRole.definition_id` | `str` | 定义 ID | 实例属性 | 序列化与 Inspection 显示 |

### A.8 `District` / `Settlement` / 住宅组件（`components/settlement.py:14-271`、`components/residence.py:14-198`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `District._name` / `_description` | `str` | 名称/描述 | `__slots__` | 名称可由 Tracery 生成 |
| `District._settlement` | `GameObject` | 所属聚落 | 引用 | `settlement.population` 求和来源 |
| `District._population` | `int` | 当前人口 | 实例属性 | 入住/搬出/出生/离场增量维护（`events/defaults.py:268, 298`） |
| `District._residential_slots` / `_business_slots` | `int` | 剩余住宅/企业槽位 | 实例属性 | 增删建筑自动增减（`:119-181`） |
| `District._businesses` / `_residences` | `list[GameObject]` | 地区内企业/住宅 | 列表 | 检查器与生成统计使用 |
| `Settlement._name` / `_districts` | `str, list[GameObject]` | 聚落名 / 下属地区 | `__slots__` + 列表 | `population` 为各 `district.population` 之和（`:221-229`） |
| `ResidentialUnit._owners` / `_residents` | `OrderedSet[GameObject]` | 业主 / 全部住户 | 有序集合 | 业主死亡无业主时住户被遣散（`events/defaults.py:56-61`）；顺序用于一致性输出 |
| `ResidentialUnit._building` / `_district` | `GameObject` | 所属建筑 / 地区 | 引用 | 便于从单元回溯 |
| `ResidentialBuilding._residential_units` | `list[GameObject]` | 子住宅单元列表 | 列表 | 也同时是 GameObject 父子关系（`defs/defaults.py:398-406`） |
| `Resident.residence` | `GameObject` | 角色当前住宅单元 | 组件字段 | `ChangeResidenceEvent` 维护 |
| `Vacant` | `TagComponent` | 空置标记 | 空组件 | 生成系统的查询条件之一 |

### A.9 生成表（`components/spawn_table.py:26-228`）

| 类 / 字段 | 类型 | 语义 | 容器 | 说明 |
|---|---|---|---|---|
| `CharacterSpawnTable._table` | `polars.DataFrame` | 列：`name(str)`, `spawn_frequency(int)` | DataFrame | 每个地区一份（`defs/defaults.py:270`） |
| `BusinessSpawnTable._table` | `pl.DataFrame` | 列：`name, spawn_frequency, max_instances, min_population, instances` | DataFrame | `increment_count/decrement_count` 以 `with_columns(pl.when...)` 重写表（`:110-136`） |
| `ResidenceSpawnTable._table` | `pl.DataFrame` | 列：`name, spawn_frequency, required_population, is_multifamily, instances, max_instances` | DataFrame | 建房时 `increment_count`（`systems.py:237`） |
| `to_dict()` | — | 三者均返回 `{}` | — | 导出 JSON 时生成表不落盘（`spawn_table.py:58-59, 138-139, 227-228`） |

### A.10 人生事件与历史（`src/neighborly/life_event.py`）

| 字段 | 类型 | 语义 | 布局 | 说明 |
|---|---|---|---|---|
| `EventRole.name` | `str` | 角色名（如 `subject`、`partner`、`business`） | `attrs.define`（slots） | 同一事件可有多名同名角色（`GetMarried` 两名 `subject`，`plugins/default_events.py:471-474`） |
| `EventRole.gameobject` | `GameObject` | 绑定的实体 | 引用 | 事件执行与记录的对象 |
| `EventRole.log_event` | `bool` | 是否写入该对象个人事件史 | 默认 False | 仅角色/企业（有 `PersonalEventHistory` 组件）可设 True |
| `LifeEvent._timestamp` | `SimDate` | 事件发生时的模拟日期（`copy()`） | 值对象 | `SimDate` 共享资源可变，故必须复制（`life_event.py:247`） |
| `LifeEvent._roles` | `EventRoleList` | 角色列表 + 按名索引 | 列表 + `dict[str, list[EventRole]]` | `get_all/get_first/get_first_or_none/__getitem__` |
| `LifeEvent._data` | `dict[str, Any]` | 额外 kwargs（如 `reason`、`is_owner`） | 字典 | **未进入 `to_dict()`**（`:333-339`） |
| `LifeEvent.base_probability` | `ClassVar[float]` | 基础概率（默认 0.5） | 类属性 | 参与概率均值第一项 |
| `LifeEvent._considerations` | `tuple[Callable[[LifeEvent], float], ...]` | 元类收集的考虑函数 | 元组 | 支持继承叠加（`LifeEventMeta`，`:178-220`） |
| `Event.event_id` | `int` | 全局递增事件 ID（构造时分配） | 实例属性 | `EventManager.get_next_event_id`（`ecs.py:1176-1180`） |
| `PersonalEventHistory._history` | `list[LifeEvent]` | 按发生顺序的事件引用 | 列表 | 挂在角色与企业；`to_dict()` 只输出 id 列表（`:378-379`） |
| `GlobalEventHistory._history` | `dict[int, LifeEvent]` | 全部记录事件（保插入顺序） | 字典 | 事件 ID→事件；`to_dict()` 为 `{str(id): event.to_dict()}`（`:465-467`） |
| `EventConsiderations._considerations_by_type` | `dict[Type[LifeEvent], OrderedSet[Callable]]` | 第三方追加的考虑函数 | 字典 + 有序集合 | 运行时扩展点（`:389-441`） |

### A.11 内容定义（`src/neighborly/defs/base_types.py`）

| 定义类 | 关键字段（类型） | 说明 |
|---|---|---|
| `ContentDefinition` | `definition_id: str`、`variants: list[dict]`、`extends: list[str]`、`is_template: bool`、`tags: set[str]` | 所有定义的公共基类（`:35-47`） |
| `DistrictDef` | `name, name_factory, description(Deprecated), business_types, residence_types, character_types, business_slots, residential_slots` | `*Entry` 含 `with_id/with_tags`，business/residence 另有 `max_instances/min_population`，character 有 `spawn_frequency`（`:50-148`） |
| `SettlementDef` | `display_name, name_factory, districts: list[SettlementDefDistrictEntry]` |  districts 条目 `with_id` 或 `with_tags`（`:279-339`） |
| `ResidenceDef` | `display_name, spawn_frequency, residential_units, required_population, max_instances`；`is_multifamily` 属性 | `is_multifamily = residential_units > 1`（`:346-394`） |
| `CharacterDef` | `first_name_factory, last_name_factory, sex, species, traits, skills, stats` | 生成项条目类型见 `:397-449`；`CharacterGenOptions` 含 `first_name,last_name,age,life_stage,traits`（`:452-464`） |
| `JobRoleDef` | `display_name, description, job_level, requirements, effects(弃), monthly_effects(弃注释), stat_modifiers, periodic_stat_boosts, periodic_skill_boosts` | 多个新字段未被默认工厂消费（`:519-566`） |
| `BusinessDef` | `name, name_factory, owner_role, employee_roles: dict[str,int], traits, open_to_public, spawn_frequency, min_population, max_instances` | `owner_role` 为职业角色 ID（`:576-629`） |
| `TraitDef` | `display_name, description, effects, stat_modifiers, skill_modifiers, conflicts_with, spawn_frequency, inheritance_chance_single, inheritance_chance_both` | 后五项中多项未接线（`:229-276`）；`DefaultSpeciesDef` 在其上追加年龄/寿命/可衰老字段（`defs/defaults.py:111-141`） |
| `SkillDef` | `display_name, description` | 技能定义最简（`:185-218`） |

## B. 关键常量与参数表（阈值 / 周期 / 上限 / 迭代次数）

| 类别 | 常量/参数 | 值 | 位置 | 语义 / 触发条件 |
|---|---|---|---|---|
| 时间 | `MONTHS_PER_YEAR` | `12` | `src/neighborly/datetime.py:12` | 每年 12 tick |
| 时间 | `SimDate` 初始 | year=1, month=1, total_months=0 | `datetime.py:30-51` | 模拟起点 |
| 时间 | 怀孕时长 | `9` 个月 | `plugins/default_events.py:817-820` | `due_date.increment(months=9)` |
| 时间 | 失业计分饱和月数 | `6` | `plugins/default_events.py:95, 263, 1006` | `min(1.0, months/6.0)` |
| 时间 | 示例默认年数 | `50`（sample）/ `100`（notebook） | `samples/sample.py:55-56`、`notebooks/basic_simulation.ipynb` 第 16 格 | `years*12` 步 |
| 时间 | 批跑每实例步数 | `12 * years` | `data_analysis.py:114` | `BatchRunner.run` |
| 事件 | `LifeEvent.base_probability` | `0.5` | `life_event.py:226` | 未覆写事件的基础概率 |
| 事件 | `LifeEventSystem.EVENT_PROBABILITY_THRESHOLD` | `0.5` | `systems.py:795` | 概率 ≥0.5 才入选候选池 |
| 事件 | 考虑项约定 | `>0` 累加；`0` 否决；`<0` 忽略 | `life_event.py:302-316` | `get_probability` |
| 事件 | 每角色每月事件上限 | `1` | `systems.py:829-835` | 抽 1 个派发 |
| 事件 | 各事件 `base_probability` 覆盖 | StartANewJob 0.7；StartBusiness 0.0（未设）；StartDating 0.5；GetMarried 0.5（未设）；GetDivorced 0.5（未设）；BreakUp 0.5（未设）；GetPregnant 0.5；Retire 0.4；DepartDueToUnemployment 0.3；BecomeFriends 0.0；DissolveFriendship 0.0；BecomeEnemies 0.5；DissolveEnmity 0.2；FormCrush 0.2；TryFindOwnPlace 0.4；PromotedToBusinessOwner 0.4；JobPromotion 0.4；FiredFromJob 0.1 | `plugins/default_events.py:46, 341, 749, 840, 947, 1040, 1164, 1251, 1349, 1434, 1526, 1589, 1688, 1809` | 未显式为默认 0.5 |
| 事件 | 暗恋加成 | `0.7` / 无暗恋 `0.2` | `plugins/default_events.py:366-381` | `StartDating` 的 crush 考虑项 |
| 事件 | 已有伴侣惩罚 | `0.05` | `plugins/default_events.py:408-417` | `StartDating.partner_already_dating`（支持出轨） |
| 事件 | 婚姻年龄抑制 | 低于 YOUNG_ADULT → 0.0（否决）；SENIOR → 0.05 | `plugins/default_events.py:477-498` | `GetMarried.life_stage_consideration` |
| 事件 | 朋友软上限 | `8` | `plugins/default_events.py:1056-1075` | `1 - min(朋友数/8,1)` 再平方 |
| 事件 | 退休继承门槛 | `0.6` | `plugins/default_events.py:901` | `PromotedToBusinessOwner.get_probability() >= 0.6` |
| 事件 | 离婚/分手基础扣减 | `-25` / `-15`（romance） | `plugins/default_events.py:662, 737` | `GetDivorced.execute` / `BreakUp.execute`（仅对方） |
| 事件 | 解雇关系惩罚 | reputation `-20`/`-10`，romance `-30` | `plugins/default_events.py:1868-1870` | `FiredFromJob.execute` |
| 系统 | 空置住宅入住概率 `CHANCE_NEW_RESIDENT` | `0.5` | `systems.py:243` | 每空置单元每月 |
| 系统 | 新居民阶段权重 | `YOUNG_ADULT=5, ADULT=2, SENIOR=1` | `systems.py:269-273` | 抽中角色定义后二次抽样 |
| 系统 | 常去地点上限 `ideal_location_count` | `4` | `systems.py:500` | 文档写 5（见 REPORT 12.1） |
| 系统 | 地点分数阈值 `location_score_threshold` | `0.4` | `systems.py:500` | 低于则不考虑 |
| 系统 | 地点基础分 | `0.5`（计数从 1 起） | `components/location.py:207-208` | `score_location` |
| 系统 | 被动漂移概率 `CHANCE_OF_CHANGE` | `0.05` | `systems.py:624, 651` | `0.05*(1+max(1,interaction_score/10))` |
| 系统 | 健康初值 / 衰减 | `1000`；`1000 / lifespan` | `defs/defaults.py:635-642` | 每月扣 `decay/12`；≤0 触发 `Death` |
| 系统 | 基础属性随机范围 | `0..255`（离散） | `defs/defaults.py:648-689` | boldness/stewardship/sociability/attractiveness/intelligence/reliability |
| 系统 | fertility 初始 | `0/1` 随机，再按性别/阶段乘系数（男 ADULT 0.8、SENIOR 0.5；女 ADULT 0.4、SENIOR 0） | `defs/defaults.py:643-647, 694-704` | `round(rng.uniform(0,1))`，bounds (0,1) |
| 系统 | 技能上限 | `(0, 255)` | `components/skills.py:101` | 技能 Stat 固定 bounds |
| 关系 | `reputation` / `romance` 边界 | `[-100, 100]` | `helpers/relationship.py:46-47` | 有界，可 `normalized` |
| 关系 | `interaction_score` 边界 | `[0, 10]` | `helpers/relationship.py:50` | 有界；但 `MeetNewPeopleSystem` 直接改 `base_value` 可越过上限（`systems.py:881-889`） |
| 关系 | `compatibility` / `romantic_compatibility` | 无界 | `helpers/relationship.py:48-49` | 只用 `.value`，不能 `normalized` |
| 物种 | 人类阶段年龄 | `13 / 20 / 30 / 65`；`lifespan=80` | `plugins/data/traits.json`（`human`） | 由 `Species` 组件读取 |
| RNG | 默认种子范围 | `random.randint(0, 9999999)` | `config.py:34` | 未提供 seed 时 |
| 生成表 | 默认 `spawn_frequency` | `1` | `defs/base_types.py:57, 76, 99, 353, 593` | 各类条目默认 |
| 生成表 | 默认 `max_instances` | `999`（district entries）/ `9999`（ResidenceDef/BusinessDef） | `defs/base_types.py:78, 101, 359, 597` | 上限默认 |
| 定义 | `default_definition_type` | 各库不同（如 CharacterLibrary 默认 `DefaultCharacterDef`） | `simulation.py:128-143` | `definition_type` 缺省时使用 |
| 日志 | `LoggingConfig` 默认 | enabled=True, level=`INFO`, file=`./neighborly.log`, to_terminal=True | `config.py:13-27` | `_init_logging` |
| 检查器 | 段落数 | 18 个内置段（可扩展） | `inspection.py:579-598` | `add_inspector_section_fn` 追加/插入 |
| 统计 | 默认更新系统数 | 13 | `simulation.py:186-225` | UpdateSystems 注册数 |
| 统计 | 初始化系统数 | 9 | `simulation.py:157-184` | InitializationSystems 子节点 |
| 统计 | 可触发默认事件数 | 17 | `plugins/default_events.py:1900-1919` | default_events.load_plugin |
| 统计 | 内置 Effect/Precondition 数 | 4 / 6 | `simulation.py:227-261` | 注册清单 |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 人生事件概率：带否决的算术平均（`src/neighborly/life_event.py:288-318`）

```
function get_probability(event):
    score = event.base_probability        # 默认 0.5，类属性可覆写
    count = 1                              # 基率视为第一项
    considerations = event.class._considerations   # 元类收集（含父类）
                     ∪ EventConsiderations.get(type(event))  # 运行时外部注册
    for fn in considerations:
        s = fn(event)
        if s > 0:
            score += s; count += 1
        elif s == 0:
            return 0.0                     # 否决：直接归零
        # s < 0: 忽略（表示该项不适用）
    return score / count
```

**示例推导（`[归纳]`，按默认常量）**：`GetPregnant` = `(0.5 + fertility_subject + fertility_partner) / 3`（`check_if_pregnant=0` 否决已孕，`proper_sex=0` 否决性别不符），需双方 fertility 之和 ≥ 1.0 才 ≥ 阈值 0.5。`Retire` = `(0.4 + life_stage_score) / 2`：非 SENIOR 为 0.205（永远被 0.5 阈值滤掉），SENIOR 为 0.6。`GetDivorced` = `(0.5 + (1 - romance_norm)) / 2 ≥ 0.5` 恒成立。

### C.2 `Stat.recalculate_value`：FLAT → 百分比加 → 百分比乘（`src/neighborly/components/stats.py:169-201`）

```
function recalc(stat):
    final = stat._base_value
    sum_percent_add = 0.0
    for i, m in enumerate(stat._modifiers):        # 已按 order 升序（FLAT=100 < ADD=200 < MUL=300）
        if m.type == FLAT:
            final += m.value
        elif m.type == PERCENT_ADD:
            sum_percent_add += m.value
            if i+1 == len(modifiers) or modifiers[i+1].type != PERCENT_ADD:
                final *= (1 + sum_percent_add)      # 连续 ADD 合并后一次性乘
                sum_percent_add = 0.0
        elif m.type == PERCENT_MULTIPLY:
            final *= (1 + m.value)                  # 逐个累乘
    if stat.is_bounded:
        final = clamp(final, stat.min, stat.max)
    if stat.is_discrete:
        final = float(trunc(final))
    stat._value = final
    stat._is_dirty = False
```

`normalized = (value - min) / (max - min)` 仅 `is_bounded` 可用（`:203-209`）。

### C.3 地点偏好评分（`src/neighborly/components/location.py:193-226`）

```
function score_location(prefs, location):
    score = 0.5; count = 1
    for rule in prefs._rules:
        p = rule.probability if all(pre(location) for pre in rule.preconditions) else -1.0
        if p > 0: score += p; count += 1
        elif p == 0.0: return 0.0
    return score / count

# UpdateFrequentedLocationSystem.on_update（systems.py:538-569）
for char with (FrequentedLocations, LocationPreferences, Character, Active):
    if char.life_stage < YOUNG_ADULT: continue
    if len(frequented) < 4:
        scores, locs = score each (Business, OpenToPublic, Active) where score >= 0.4
        chosen = rng.choices(locs, weights=scores, k = 4 - len(frequented))
        for loc in chosen: if loc not in frequented: frequented.add(loc)
```

### C.4 `LifeEventSystem` 主循环（`src/neighborly/systems.py:798-835`）

```
function on_update(world):
    rng = world.resources[Random]
    lib = world.resources[LifeEventLibrary]
    threshold = 0.5
    for (uid, (character, _)) in world.get_components((Character, Active)):
        choices = []; weights = []
        for event_type in lib:                     # OrderedSet，顺序稳定
            ev = event_type.instantiate(character.gameobject)   # 绑定角色/找对象，失败→None
            if ev is not None:
                p = ev.get_probability()
                if p >= threshold:
                    choices.append(ev); weights.append(p)
        if choices:
            chosen = rng.choices(choices, weights=weights, k=1)[0]
            chosen.dispatch()                       # listeners → record → execute（可级联）
```

### C.5 新居民 / 企业 / 住宅的加权生成（`systems.py:123-353`、`components/spawn_table.py`）

```
# 住宅：每月每地区，剩余槽位>0 时先多户（is_multifamily==True）再多户失败后单户
eligible = spawn_table.table.filter(
    (instances < max_instances) & (required_population <= district.population) &
    (is_multifamily == want_multifamily))
if eligible: chosen = rng.choices(eligible["name"], weights=eligible["spawn_frequency"], k=1)[0]
# 企业：同型，条件为 (instances < max_instances) & (min_population <= district.population)
# 居民：对每个 (Active, ResidentialUnit, Vacant) 单元，rng.random() <= 0.5 才继续；
#       先按地区 CharacterSpawnTable 的 spawn_frequency 抽角色定义，
#       再 rng.choices([YOUNG_ADULT, ADULT, SENIOR], weights=[5,2,1]) 抽生命阶段；
#       create_character → JoinSettlementEvent.dispatch() → ChangeResidenceEvent(is_owner=True).dispatch()
```

### C.6 被动关系漂移与共享地点相识（`systems.py:621-672, 838-889`）

```
# 每月每条 (Relationship, Active)
boost = max(1.0, interaction_score.value / 10.0)
if rng.random() < 0.05 * (1.0 + boost):
    reputation.base += compatibility.value           # 或 romance.base += romantic_compatibility.value

# MeetNewPeopleSystem：每月每个 (Character, Active, FrequentedLocations)
if rng.random() < sociability.normalized:
    cand = defaultdict(int)
    for loc in frequented_locations:
        for other in loc.FrequentedBy:
            if other != self and not has_relationship(self, other):
                cand[other] += 1
    if cand:
        a = rng.choices(list(cand), weights=list(cand.values()), k=1)[0]
        add_relationship(self, a); add_relationship(a, self)
        get_stat(rel_self_a, "interaction_score").base_value += cand[a]
        get_stat(rel_a_self, "interaction_score").base_value += cand[a]
```

### C.7 死亡 / 退休两类级联（`events/defaults.py:37-105, 412-454, 486-532, 609-676`；`plugins/default_events.py:829-931`）

```
Death.execute(subject):
    remove_all_frequented_locations; deactivate (去 Active); add_trait "deceased"
    deactivate_relationships
    ChangeResidenceEvent(subject, None)  # 住宅移除、district.population -= 1、可能加回 Vacant
    if 住宅无业主: for resident in residents: DepartSettlement(resident, "death in family")
    for dating rel: → ex_partner；for spouse rel: → ex_spouse + add_trait(rel, "widow")
    if Occupation: LeaveJob(subject, ..., reason="died")   # 注意：不派发 BusinessClosedEvent

Retire.execute(subject):
    add_trait(subject, "retired")
    if subject == business.owner:
        candidates = [PromotedToBusinessOwner(emp, business, subject) for emp in employees]
        scored = [c for c in candidates if c.get_probability() >= 0.6]
        if scored: LeaveJob(subject,...).dispatch(); rng.choices(scored, weights).dispatch(); return
        LeaveJob(subject,...).dispatch(); BusinessClosedEvent(subject, business, "owner retired").dispatch()
    else: LeaveJob(subject,...).dispatch()

BusinessClosedEvent.execute:
    remove OpenForBusiness; add ClosedForBusiness
    for (employee, role) in employees: LaidOffFromJob(employee, business, role).dispatch()
    if owner: LeaveJob(owner, ..., reason="business closed").dispatch()
    spawn_table.decrement_count(def_id); district.remove_business(business);
    remove_all_frequenting_characters(business); business.deactivate()
```

### C.8 定义编译（`src/neighborly/defs/definition_compiler.py:26-118`）

```
compile(def):
    data = {}; tags = set()
    for parent_id in def.extends | reversed order:
        parent = compile(parent_id) if not processed else processed[parent_id]
        data.update(parent.model_dump(exclude_unset=True))
        tags |= parent.tags
    data.update(def.model_dump(exclude_unset=True))
    data.tags = tags | def.tags
    final = type(def).model_validate(data); processed[def.id] = final
    for variant in final.variants:
        require variant["name"]
        vdata = final.model_dump(exclude_unset=True) | variant
        vdata.definition_id = f"{final.id}.{variant['name']}"
        vdata.tags = final.tags | set(variant.get("tags", []))
        processed[vdata.definition_id] = type(def).model_validate(vdata)
    return final
```

## D. 端到端调用链（≥1 条，带锚点）

### 链 1：JSON 内容 → 初始化 → 新居民 → 恋爱/结婚 → JSON/SQL 导出

1. **加载**：`load_characters(sim, path)` → `yaml.safe_load` → 逐 id 调 `CharacterLibrary.add_definition_from_obj({"definition_id": id, **params})` → `type.model_validate(obj)` 构造 `DefaultCharacterDef`（或 `definition_type` 指定类），`pydantic.ValidationError/TypeError` 包装为 `RuntimeError`（`src/neighborly/loaders.py:144-165`、`src/neighborly/libraries.py:95-117`）。
2. **首步初始化**：`Simulation.step()` → `World.step()`（`src/neighborly/simulation.py:511-514`、`src/neighborly/ecs.py:1537-1540`）→ `SystemManager.update_systems()` → `InitializationSystems.on_update()`（`src/neighborly/systems.py:87-90`）→ `InstantiateTraitsSystem`（编译特质定义 → 生成 Trait/Species GameObject → `TraitLibrary.add_trait`，`systems.py:356-372`）→ `InstantiateJobRolesSystem` / `InstantiateSkillsSystem` → `Compile*DefsSystem` → `InitializeSettlementSystem` → `create_settlement` → `DefaultSettlementDef.instantiate` 创建聚落与地区，`DefaultDistrictDef.instantiate` 构建三张生成表（`src/neighborly/systems.py:105-120`、`src/neighborly/defs/defaults.py:151-377`）。
3. **生成居民**：`UpdateSystems` 中 `SpawnNewResidentSystem.on_update`（`systems.py:245-291`）查询 `(Active, ResidentialUnit, Vacant)` → 0.5 概率 → 按 `CharacterSpawnTable` 加权抽定义、按 `(5,2,1)` 抽阶段 → `create_character` → `DefaultCharacterDef.instantiate` 挂 9 个组件并初始化姓名/年龄/属性/技能/特质（`defs/defaults.py:470-507`）→ `JoinSettlementEvent.dispatch()`（`events/defaults.py:107-130`）→ `ChangeResidenceEvent(subject, residence, is_owner=True).dispatch()`（`events/defaults.py:225-318`：设置 `Resident`、`ResidentialUnit.residents/owners`、清 `Vacant`、与同住者互加 `live_together`、`District.population += 1`）。同一 tick 稍后 `SpawnResidentialBuildingsSystem` 补建住宅（`systems.py:196-237`）。
4. **关系催化**：`UpdateFrequentedLocationSystem` 按 `LocationPreferences.score_location` 补足常去地点（`systems.py:538-569`）；`MeetNewPeopleSystem` 让共享地点者互建关系并加 `interaction_score`（`systems.py:848-889`）；`PassiveRomanceChange` 每月按 5%×(1+boost) 概率把 `romantic_compatibility` 加到 `romance`（`systems.py:653-672`）。
5. **事件抽签**：`LifeEventSystem.on_update`（`systems.py:798-835`）构造 `FormCrush`/`StartDating`/`GetMarried` 实例；`get_probability()` 均值公式（`life_event.py:288-318`）；`StartDating` 达标后 `dispatch()`：通知监听器 → 写入双方 `PersonalEventHistory` 与 `GlobalEventHistory` 并 `_logger.info("[YYYY-MM] …")` → `execute()` 给双向关系加 `dating` 特质（触发 `dating` 特质的 StatBuff：romance+10、reputation+15 等，`plugins/default_events.py:352-357`、`plugins/data/traits.json`）。随后 `GetMarried.execute` 移除 `dating`、加 `spouse`、调用 `ChangeResidenceEvent` 让配偶搬入同一住宅并建立 `step_sibling/step_child`（`plugins/default_events.py:544-599`）。
6. **导出**：`Simulation.to_json()` 组装 `{seed, gameobjects(str(uid)→GameObject.to_dict()), events: GlobalEventHistory.to_dict(), data_tables: DataTables.to_dict()}`（`simulation.py:516-546`、`ecs.py:566-585`、`life_event.py:465-467`）；或 `data_analysis.create_sql_db(sim)` 生成各组件表与 `events/event_roles` 后执行 `SELECT * FROM events WHERE event_type='StartDating'`（`data_analysis.py:128-170, 558-634`；`notebooks/basic_simulation.ipynb` 第 27-28 格）。

### 链 2：健康衰减 → 死亡 → 住宅清空/失业/家庭离场

1. `HealthDecaySystem.on_update` 每月对 `(Active, Character)`：`health.base_value -= health_decay.value * (1/12)`（`systems.py:608-618`）。
2. 同 tick 末尾 `DeathSystem.on_update` 发现 `health.value <= 0` → `Death(character).dispatch()`（`systems.py:675-681`）。
3. `Death.execute`（`events/defaults.py:47-96`）：清常去地点 → `character.deactivate()`（移除 `Active`，`ecs.py:309-315`）→ 加 `deceased` → `deactivate_relationships` → `ChangeResidenceEvent(new_residence=None)`（移出住宅、`District.population -= 1`、空单元加回 `Vacant`，`events/defaults.py:247-271`）→ 住宅无业主则全部住户 `DepartSettlement(..., "death in family")`（`:56-61`，后者又递归带走同住配偶/子女，`:518-532`）→ `dating→ex_partner`、`spouse→ex_spouse` + 给死者出向关系加 `widow`（`:70-87`）→ 有职业则 `LeaveJob(reason="died")`（`:90-96`）。
4. `LeaveJob.execute`（`events/defaults.py:412-454`）：业主分支 `set_owner(None)`、清 boss/employee 关系、`add_component(Unemployed(timestamp=now))`、`remove_component(Occupation)`（注意：此分支**不**派发 `BusinessClosedEvent`，企业仍为 `OpenForBusiness`，见 REPORT 12.2-3）；员工分支 `remove_employee` + 清理 boss/coworker 关系。
5. 对照 `DepartSettlement`（`events/defaults.py:486-532`）：业主离开会派发 `BusinessClosedEvent`（`:496-500`）→ 解雇所有员工（`LaidOffFromJob`）+ 移除业主 + 生成表递减 + 地区槽位回收 + 清常去者 + `business.deactivate()`（`:636-671`）。
6. 历史与导出：所有 `EventRole(..., True)` 的事件进入 `PersonalEventHistory`/`GlobalEventHistory`；`inspection._get_personal_history_table` 可打印 `(timestamp, str(event))` 表（`inspection.py:432-451`）；`to_json()` 中死者仍在 `gameobjects` 且 `active=false`。

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

> 以下锚点均经脚本核对文件存在且行号在文件范围内，并对应源码中的符号/语句。

| # | 符号 / 内容 | 锚点（相对 `repos/27-neighborly/`） |
|---:|---|---|
| 1 | `Simulation` | `src/neighborly/simulation.py:90` |
| 2 | `Simulation._init_resources` | `src/neighborly/simulation.py:122-146` |
| 3 | `Simulation._init_systems` | `src/neighborly/simulation.py:148-225` |
| 4 | `Simulation.step` | `src/neighborly/simulation.py:511-514` |
| 5 | `Simulation.to_json` | `src/neighborly/simulation.py:516-546` |
| 6 | `World.step` | `src/neighborly/ecs.py:1537-1540` |
| 7 | `GameObject` | `src/neighborly/ecs.py:210-260` |
| 8 | `GameObject.to_dict` | `src/neighborly/ecs.py:566-585` |
| 9 | `GameObjectManager` | `src/neighborly/ecs.py:1183-1206` |
| 10 | `GameObjectManager.destroy_gameobject` | `src/neighborly/ecs.py:1295-1321` |
| 11 | `GameObjectManager.clear_dead_gameobjects` | `src/neighborly/ecs.py:1323-1335` |
| 12 | `SystemGroup.add_child`（优先级降序） | `src/neighborly/ecs.py:844-855` |
| 13 | `SystemGroup.on_update`（生命周期顺序） | `src/neighborly/ecs.py:875-887` |
| 14 | `SystemManager.add_system` | `src/neighborly/ecs.py:902-938` |
| 15 | `EventManager.dispatch_event` | `src/neighborly/ecs.py:1159-1174` |
| 16 | `World.get_components` | `src/neighborly/ecs.py:1468-1535` |
| 17 | `LifeEventSystem.on_update` | `src/neighborly/systems.py:798-835` |
| 18 | `LifeEventSystem.EVENT_PROBABILITY_THRESHOLD` | `src/neighborly/systems.py:795` |
| 19 | `AgingSystem.on_update` | `src/neighborly/systems.py:575-602` |
| 20 | `HealthDecaySystem.on_update` | `src/neighborly/systems.py:608-618` |
| 21 | `PassiveReputationChange.on_update` | `src/neighborly/systems.py:626-645` |
| 22 | `PassiveRomanceChange.on_update` | `src/neighborly/systems.py:653-672` |
| 23 | `DeathSystem.on_update` | `src/neighborly/systems.py:678-681` |
| 24 | `ChildBirthSystem.on_update` | `src/neighborly/systems.py:687-779` |
| 25 | `MeetNewPeopleSystem.on_update` | `src/neighborly/systems.py:848-889` |
| 26 | `SpawnNewResidentSystem.CHANCE_NEW_RESIDENT` | `src/neighborly/systems.py:243` |
| 27 | `SpawnResidentialBuildingsSystem.get_random_single_family_building` | `src/neighborly/systems.py:127-159` |
| 28 | `UpdateFrequentedLocationSystem.on_update` | `src/neighborly/systems.py:538-569` |
| 29 | `InitializationSystems.on_update`（自关闭） | `src/neighborly/systems.py:87-90` |
| 30 | `LifeEvent` | `src/neighborly/life_event.py:223-348` |
| 31 | `LifeEvent.get_probability` | `src/neighborly/life_event.py:288-318` |
| 32 | `LifeEvent.dispatch`（顺序） | `src/neighborly/life_event.py:320-331` |
| 33 | `LifeEventMeta`（收集考虑项） | `src/neighborly/life_event.py:178-220` |
| 34 | `EventRole` | `src/neighborly/life_event.py:38-53` |
| 35 | `PersonalEventHistory` | `src/neighborly/life_event.py:351-386` |
| 36 | `EventConsiderations` | `src/neighborly/life_event.py:389-441` |
| 37 | `GlobalEventHistory` | `src/neighborly/life_event.py:444-473` |
| 38 | `SimDate.increment_month` | `src/neighborly/datetime.py:68-75` |
| 39 | `SimDate.increment` | `src/neighborly/datetime.py:77-82` |
| 40 | `SimulationConfig` / 默认 seed | `src/neighborly/config.py:30-41` |
| 41 | `ContentDefinitionLibrary.add_definition_from_obj` | `src/neighborly/libraries.py:95-117` |
| 42 | `LifeEventLibrary.add_event_type` | `src/neighborly/libraries.py:297-299` |
| 43 | `load_traits` | `src/neighborly/loaders.py:168-187` |
| 44 | `register_life_event_type` | `src/neighborly/loaders.py:229-233` |
| 45 | `Tracery.__init__`（seed） | `src/neighborly/tracery.py:24-29` |
| 46 | `DataTables.add_data_row` | `src/neighborly/data_collection.py:87-105` |
| 47 | `BatchRunner.run` | `src/neighborly/data_analysis.py:108-120` |
| 48 | `_tabulate_event_data` | `src/neighborly/data_analysis.py:128-170` |
| 49 | `create_sql_db` | `src/neighborly/data_analysis.py:558-634` |
| 50 | `inspect` | `src/neighborly/inspection.py:646-675` |
| 51 | `_get_personal_history_table` | `src/neighborly/inspection.py:432-451` |
| 52 | `Character` / `LifeStage` | `src/neighborly/components/character.py:15-22, 66-165` |
| 53 | `Species` | `src/neighborly/components/character.py:33-63` |
| 54 | `Stat.recalculate_value` | `src/neighborly/components/stats.py:169-201` |
| 55 | `Stat.normalized` | `src/neighborly/components/stats.py:203-209` |
| 56 | `StatModifierType` | `src/neighborly/components/stats.py:222-232` |
| 57 | `StatModifier` | `src/neighborly/components/stats.py:235-266` |
| 58 | `Stats` | `src/neighborly/components/stats.py:269-346` |
| 59 | `Traits.add_trait` / `remove_trait` | `src/neighborly/components/traits.py:148-202` |
| 60 | `Trait.apply` / `remove` | `src/neighborly/components/traits.py:87-107` |
| 61 | `Relationship` / `Relationships` | `src/neighborly/components/relationship.py:20-62, 65-251` |
| 62 | `SocialRule` / `SocialRules` | `src/neighborly/components/relationship.py:254-328` |
| 63 | `FrequentedLocations` / `FrequentedBy` | `src/neighborly/components/location.py:19-135` |
| 64 | `LocationPreferences.score_location` | `src/neighborly/components/location.py:193-226` |
| 65 | `Occupation` / `Business` / `JobRole` | `src/neighborly/components/business.py:18-81, 83-221, 261-318` |
| 66 | `District` / `Settlement` | `src/neighborly/components/settlement.py:14-191, 194-271` |
| 67 | `ResidentialUnit` / `ResidentialBuilding` / `Resident` | `src/neighborly/components/residence.py:14-198` |
| 68 | `Skills`（bounds 0..255） | `src/neighborly/components/skills.py:98-103` |
| 69 | `BusinessSpawnTable.increment_count` | `src/neighborly/components/spawn_table.py:110-122` |
| 70 | `ContentDefinition` | `src/neighborly/defs/base_types.py:35-47` |
| 71 | `TraitDef.inheritance_chance_single/_both`（未接线） | `src/neighborly/defs/base_types.py:248-251` |
| 72 | `DefaultCharacterDef.instantiate` | `src/neighborly/defs/defaults.py:470-507` |
| 73 | `DefaultCharacterDef.initialize_character_stats` | `src/neighborly/defs/defaults.py:611-704` |
| 74 | `DefaultJobRoleDef.instantiate`（`requirements=[]`） | `src/neighborly/defs/defaults.py:740-766`（`requirements=[]` 在 760 行） |
| 75 | `DefaultBusinessDef.initialize_name` | `src/neighborly/defs/defaults.py:814-826` |
| 76 | `compile_definitions` | `src/neighborly/defs/definition_compiler.py:26-51` |
| 77 | `_process_definition` | `src/neighborly/defs/definition_compiler.py:54-118` |
| 78 | `StatBuff` / `AddSocialRule` | `src/neighborly/effects/effects.py:27-76, 180-249` |
| 79 | `HasTrait` / `SkillRequirement` / `TargetIsSex` | `src/neighborly/preconditions/defaults.py:15-37, 65-96, 128-151` |
| 80 | `get_with_tags` | `src/neighborly/helpers/content_selection.py:10-57` |
| 81 | `add_relationship` | `src/neighborly/helpers/relationship.py:18-71` |
| 82 | `get_relationships_with_traits` | `src/neighborly/helpers/relationship.py:144-167` |
| 83 | `remove_social_rule`（误调 add_rule） | `src/neighborly/helpers/relationship.py:196-221`（206 行） |
| 84 | `Death.execute` | `src/neighborly/events/defaults.py:47-96` |
| 85 | `ChangeResidenceEvent.execute` | `src/neighborly/events/defaults.py:243-298` |
| 86 | `LeaveJob.execute` | `src/neighborly/events/defaults.py:412-454` |
| 87 | `DepartSettlement.execute` | `src/neighborly/events/defaults.py:486-532` |
| 88 | `BusinessClosedEvent.execute` | `src/neighborly/events/defaults.py:636-671` |
| 89 | `StartANewJob` / `StartBusiness` | `src/neighborly/plugins/default_events.py:43-209, 211-335` |
| 90 | `StartDating` / `GetMarried` | `src/neighborly/plugins/default_events.py:338-462, 465-605` |
| 91 | `GetDivorced` / `BreakUp` | `src/neighborly/plugins/default_events.py:607-681, 684-743` |
| 92 | `GetPregnant` | `src/neighborly/plugins/default_events.py:746-827` |
| 93 | `Retire` | `src/neighborly/plugins/default_events.py:829-931` |
| 94 | `BecomeFriends` / `BecomeEnemies` | `src/neighborly/plugins/default_events.py:1037-1158, 1248-1343` |
| 95 | `PromotedToBusinessOwner` | `src/neighborly/plugins/default_events.py:1586-1682` |
| 96 | `JobPromotion` / `FiredFromJob` | `src/neighborly/plugins/default_events.py:1685-1803, 1806-1897` |
| 97 | `load_plugin`（default_events） | `src/neighborly/plugins/default_events.py:1900-1919` |
| 98 | `human` 物种定义 | `src/neighborly/plugins/data/traits.json`（`"definition_type": "DefaultSpeciesDef"`） |
| 99 | 文档：不建模位置/砍掉日程 | `docs/source/location-preferences.rst:6, 49-52` |
| 100 | 文档：事件概率平均/否决语义 | `docs/source/life_events.rst:19` |
| 101 | 变更日志：2.0 移除网格/Goal/Routine | `CHANGELOG.md:133-138, 210-211` |
| 102 | README：归档声明 / 系统边界 / 自述性能 | `README.md:11-12, 47-51, 35` |

## F. 术语 / 枚举速查

- **`LifeStage`**（`components/character.py:15-22`）：`CHILD=0`、`ADOLESCENT=1`、`YOUNG_ADULT=2`、`ADULT=3`、`SENIOR=4`（IntEnum，可比较）。
- **`Sex`**（`character.py:25-30`）：`MALE`、`FEMALE`、`NOT_SPECIFIED`（`enum.auto()`）。
- **`StatModifierType`**（`components/stats.py:222-232`）：`FLAT=100`、`PERCENT_ADD=200`、`PERCENT_MULTIPLY=300`。
- **角色属性 id**（`defs/defaults.py:635-689`）：`health`、`health_decay`、`fertility`、`boldness`、`stewardship`、`sociability`、`attractiveness`、`intelligence`、`reliability`。
- **关系属性 id**（`helpers/relationship.py:46-50`）：`reputation`、`romance`、`compatibility`、`romantic_compatibility`、`interaction_score`。
- **关系/状态特质 id**（`simulation.py:263-463` + `plugins/data/traits.json`）：`employee`、`coworker`、`departed`、`deceased`、`retired`、`family`、`parent`、`child`、`sibling`、`spouse`、`dating`、`crush`、`live_together`、`friend`、`enemy`、`widow`、`step_parent`、`step_child`、`step_sibling`、`biological_parent`、`boss`、`ex_spouse`、`ex_partner`；数据特质：`drinks_too_much`、`skeptical`、`gullible`、`flirtatious`、`loyal`、`traitorous`、`introverted`、`extroverted`、`compassionate`、`callous`、`adventurous`、`cautious`、`charismatic`、`awkward`、`ambitious`、`lazy`、`hot-headed`、`calm`、`intelligent`、`simpleminded`、`charitable`、`selfish`、`optimistic`、`pessimistic`、`energetic`、`lethargic`、`confident`、`insecure`、`betraying`、`genius`、`friendly`、`lustful`、`immortal`、`attracted_to_men`、`attracted_to_women`、`serves_alcohol`；物种：`human`。
- **默认可触发事件（17）**（`plugins/default_events.py:1900-1919`）：`StartANewJob`、`StartBusiness`、`StartDating`、`GetMarried`、`GetDivorced`、`BreakUp`、`GetPregnant`、`Retire`、`DepartDueToUnemployment`、`BecomeFriends`、`DissolveFriendship`、`BecomeEnemies`、`DissolveEnmity`、`FormCrush`、`TryFindOwnPlace`、`FiredFromJob`、`JobPromotion`。
- **结构性事件**（`events/defaults.py`）：`Death`、`JoinSettlementEvent`、`BecomeAdolescentEvent`、`BecomeYoungAdultEvent`、`BecomeAdultEvent`、`BecomeSeniorEvent`、`ChangeResidenceEvent`、`BirthEvent`、`HaveChildEvent`、`LeaveJob`、`DepartSettlement`、`LaidOffFromJob`、`BusinessClosedEvent`。
- **内置 Effect（4）**：`StatBuff`、`IncreaseSkill`、`AddLocationPreference`、`AddSocialRule`。
- **内置 Precondition（6）**：`HasTrait`、`TargetHasTrait`、`SkillRequirement`、`AtLeastLifeStage`、`TargetIsSex`、`TargetLifeStageLT`。
- **核心组件**：`Character`、`Species`、`Pregnant`、`Stats`、`Skills`、`Traits`、`Relationships`、`Relationship`、`SocialRules`、`FrequentedLocations`、`FrequentedBy`、`LocationPreferences`、`Occupation`、`Business`、`JobRole`、`Unemployed`、`District`、`Settlement`、`ResidentialUnit`、`ResidentialBuilding`、`Resident`、`Vacant`、`Active`、`OpenToPublic`、`PendingOpening`、`OpenForBusiness`、`ClosedForBusiness`、`PersonalEventHistory`、三类 `*SpawnTable`。
- **Ecs 概念**：GameObject=实体门面；Component=数据；Resource=共享单例（`SimDate/Random/各 Library/DataTables/Tracery/GlobalEventHistory/EventConsiderations/SimulationConfig`）；System/SystemGroup=周期逻辑；Event=同步通知。
- **术语**：`low-fidelity social simulation`=低保真社会模拟（月步进、无位置、无日程）；`emergent narrative`=涌现叙事；`story sifting`=故事筛选（本仓库未实现）；`content definition`=Pydantic 内容定义；`spawn table`=生成表；`life event`=人生事件；`consideration`=考虑项；`role binding`=事件角色绑定。

## G. 未验证项与待核验清单

1. **运行验证**：本次全程静态阅读，未安装依赖、未执行 `pytest`、未运行 `samples/sample.py` 或任何 notebook；所有性能、概率行为与缺陷判断均来自源码阅读与公式推导（`[归纳]`/`[推断]`）。建议后续用仓库内测试与一个 50 年小样本运行（`samples/sample.py --years 50 -o out.json`）复现。
2. **已发现但待运行复现的缺陷**：
   - `helpers/relationship.py:206` `remove_social_rule` 误调 `add_rule`：需用例“移除带 `AddSocialRule` 的特质后，新建关系是否仍获得旧规则加成”。
   - `defs/defaults.py:760` `DefaultJobRoleDef` 丢弃 `requirements`：需用例加载 `tests/data/job_roles.json` 后断言 `JobRole.requirements` 非空（预期失败）。
   - `events/defaults.py:422-435` 业主死亡不触发 `BusinessClosedEvent`：需用例构造业主死亡后检查企业 `OpenForBusiness` 与 `owner is None`。
   - `defs/defaults.py:821-822` 企业名称被写为空串：需用例加载带 `name` 的企业定义后断言 `Business.name`。
   - `ecs.py:1326-1327` `clear_dead_gameobjects` 的 `delete_entity` 条件：需用例 destroy 一个 GameObject 后检查 esper 实体表/ID 行为。
   - `helpers/character.py:54-55` 等 `register_*` 重复 `add_definition`：需确认是否只是覆盖（预期无害但应清理）。
   - `defs/defaults.py:542` `options.life_stage is not ""` 的身份比较：在不同 Python 实现/非驻留字符串下行为待核验。
   - `ecs.py:506, 543` `get_component_in_child(ren)` 的 `list(*self.children)`：需在 1 个/多个子节点下调用验证 `TypeError`。
3. **未核验的确定性**：同一种子跨 Python 版本/依赖版本（Polars 0.19、esper 2.x、tracery3 1.x、pydantic 2.x）的事件序列一致性；`EventManager` 监听器集合顺序、`dict` 遍历顺序、esper 实体查询顺序对结果的影响；`Tracery` 的 `rng` 与 `random.Random` 共享种子是否互相影响。
4. **未核验的文档/论文一致性**：`README.md:27-30` 提到的论文（2022 IEEE CoG）版本与当前 2.5.0 结构差异很大；本次未联网下载论文或查外部资料，无法对照论文中 story sifting 的具体设计。
5. **未读完的文件**：`plugins/data/character_names.tracery.json`（16,368 行，仅抽查头部与规则名）、`docs/source/api/*.rst`（Sphinx 自动生成）、`docs/source/conf.py`、若干工程元数据文件（`CONTRIBUTING.md`、`CITATION.bib`、`CODE_OF_CONDUCT.md`、`.readthedocs.yaml`、`MANIFEST.in` 等）未作证据读取。
6. **性能数字**：`README.md:35` 的“hundreds of years … within minutes”为作者自述，仓库无基准脚本/性能测试；本报告未做实测，不将其作为可复现指标。真实热点需在 1,000–50,000 角色规模下用 cProfile 测量 `LifeEventSystem`、`world.get_components` 与 `get_relationships_with_traits`。
7. **存档/读档**：未实现反序列化，无法验证导出 JSON 能否还原；`DataTables`、`PersonalEventHistory`、`LifeEvent._data` 的缺失字段是否影响下游分析需按消费端验证。
8. **故事筛选（Story Sifting）**：全仓检索确认无 sifting 模块；若论文或衍生项目有独立实现，需另行查证（本次未联网）。

## H. 取舍对照表：该做什么 / 不该照抄什么（含代价分析）

### H.1 对照一：角色行为层——“概率事件抽签” vs “GOAP/行为树 + 专用系统”

| 维度 | 该做什么：Neighborly 的事件三件套（`systems.py:782-835`、`life_event.py:223-348`） | 不该照抄什么：直接照搬“纯概率抽签”的所有缺口 |
|---|---|---|
| 扩展成本 | 新增行为 = 新增 `LifeEvent` 子类 + 注册，系统数恒定 | 若没有事件索引/冷却/互斥，事件多了以后每角色每月全量枚举，且关系类事件可能每月必中（如 `GetDivorced`/`BreakUp`，`plugins/default_events.py:619-629, 696-706`） |
| 表达力 | 适合“单步行为 + 级联”（结婚搬迁、退休接班、关店裁员），与低保真社会史高度匹配 | 不能表达长期目标、多步计划、同时多任务、需求/情绪驱动的行为选择；需要这些时应另建 Goal/需求层（可参考 1.x 被删的 Goal/Routine 思路，但不要重复其性能教训） |
| 性能 | 每角色每月最多 1 事件，天然限流；阈值 0.5 预筛无效事件 | `instantiate` 中对世界的全表扫描（求职每次查全部可营业企业，`plugins/default_events.py:179-198`）与 O(角色×事件) 枚举在人口增长后是热点；须加索引/缓存/分频 |
| 叙事产出 | 每个事件带 `roles/timestamp/event_id/__str__`，天然结构化与可读 | 只有事件流没有筛选/评分/因果链（`_data` 不导出、无父事件 ID），故事生成还得自建 sifting；冷却缺失会让“离婚/分手/再婚”高频刷屏，破坏故事可信度 |
| 结论 | **抄内核**：三件套 + 带否决均值 + 角色绑定 + 历史 | **不要原样抄**：无冷却互斥的阈值模型、全量 `instantiate` 枚举、缺失的 `data` 序列化；补齐后再用 |

### H.2 对照二：空间与时间——“无坐标月度步进” vs “网格/日程/实时位置”

| 维度 | 该做什么：Neighborly 的低保真抽象（`datetime.py:16-82`、`components/location.py:19-229`、`systems.py:483-569`） | 不该照抄什么：把“低保真”当作唯一保真度 |
|---|---|---|
| 成本 | 无网格、无寻路、无日程查询；社交以常去地点集合 + 加权相遇近似；月步进使数百年推演可行（`docs/source/location-preferences.rst:49-52`） | 玩家需要看到“此刻谁在哪”、军队/商队移动、昼夜节律、季节产出时，这套抽象无法直接支撑；也没有延迟任务队列（只能组件存日期 + 月扫描） |
| 叙事 | 足够支撑“谁和谁因为常去同一地点而认识、相恋、结婚、生子、继承/离场”的长时段事件史 | 缺少同日/同场景的多角色互动细节（同地点同时刻的多方事件、纠纷、仪式）；`UpdateFrequentedLocationSystem` 只在常去地点不足 4 个时补，不替换旧地点（`systems.py:554-569`），新建筑可能长期无人光顾 |
| 性能 | 每月 `O(角色 × 公开企业 × 规则)` + `O(角色)` 事件枚举；关系图 O(E) 增长（离场不销毁，`events/defaults.py:486-492`） | 若把此结构直接扩展到数万人口，关系对象与失活对象的内存会线性膨胀；`MeetNewPeopleSystem` 直接改 `interaction_score.base_value` 可越过 bounds=10（`systems.py:881-889`） |
| 结论 | **抄结构**：月/年 `total_months` + 常去地点 + 生成表容量 + 事件流；历史层用低保真 | **不要只做低保真**：自研应做“双层 LOD”——历史/离屏层用本方案；玩家可观察区域/高价值角色按需展开网格位置、日程与高保真交互，避免全量人口承担高保真成本 |

### H.3 对照三：数据驱动——“JSON/Pydantic 定义 + Python 行为” vs “纯数据 DSL / 全部硬编码”

| 维度 | 该做什么：Neighborly 的分层（`loaders.py:31-233`、`defs/base_types.py:35-629`、`life_event.py:223-348`） | 不该照抄什么：半成品管线 |
|---|---|---|
| 可扩展性 | 数据作者用 JSON/YAML 定义内容与规则积木（特质/效果/社会规则/地点偏好/职业月效果/生成表），程序员只扩展行为类与新积木类型；插件用 `load_plugin(sim)` 注入 | 字段声明与工厂实现脱节：`DefaultJobRoleDef` 丢弃 `requirements`（`defs/defaults.py:760`）、`DefaultTraitDef` 不消费 `stat_modifiers/skill_modifiers/inheritance_chance_*`、`CharacterGenOptions.age` 未用、文档中的 `max_traits/n_traits` 不存在、`definition_type: species` 与代码不符 |
| 稳定性 | Pydantic 校验 + 编译期报错（附原始 JSON，`libraries.py:107-117`）；标签选择支持必需/`~`可选 | 无 schema 版本、无迁移、无引用完整性预检（父定义缺失时会 `KeyError`）；类型名用类名（`DefaultSpeciesDef`）而非稳定别名；Pydantic 默认忽略未声明字段，旧 JSON 字段会被静默丢弃 |
| 一致性 | `Traits.add/remove` 可逆契约 + 单测覆盖（`tests/test_traits.py:80-105`） | `remove_social_rule` 误调 `add_rule`（`helpers/relationship.py:206`）造成规则残留；`clear_dead_gameobjects` 的 `delete_entity` 条件恒假；`DefaultBusinessDef.initialize_name` 把企业名写空（`defs/defaults.py:821-822`）；`helpers/*` 重复注册 |
| 结论 | **抄分层与工具**：定义/编译/标签/注册/插件约定 | **不要抄“声明了但不接线”的行业惯例**：为每个定义字段写消费测试与弃用标记；加载时对未知字段报错；加 `content_version` 与迁移/校验报告 |

## I. 依赖与外部组件使用方式（基于仓库证据）

- **`esper==2.*`**：提供底层实体 ID 与按组件的实体索引；`GameObjectManager` 持有一个 `esper.World`，`spawn_gameobject` 调用 `create_entity()`，`World.get_component(s)` 直接转发 `component_manager.get_component(s)`（`src/neighborly/ecs.py:1202-1212, 1243, 1393-1535`）。Neighborly 自研的 `GameObject` 层叠加了父子层级、名字、元数据、组件类型列表与生命周期钩子，属于“esper + Unity GameObject 风格”的混合 ECS。
- **`ordered-set==4.*`**：用于需要“去重 + 稳定顺序”的集合——特质列表、常去地点/常客、关系规则、事件类型库、事件监听器、死亡队列（`components/traits.py:129`、`components/location.py:24, 83`、`libraries.py:291`、`ecs.py:1116, 1199`）。选它而不是普通 `set` 是因为导出、检查器与抽样顺序需要确定性。
- **`pydantic==2.*`**：所有 `ContentDefinition` 及其子类为 `BaseModel`，用 `model_validate` 解析 JSON/YAML 字典、`model_dump(exclude_unset=True)` 做定义继承合并（`defs/base_types.py:35`、`defs/definition_compiler.py:83-88`、`libraries.py:104`）。
- **`polars==0.19.*`**：三类生成表（`pl.from_dicts` + `DataFrame.filter/with_columns`，`components/spawn_table.py`、`systems.py:144-159`）以及 `create_sql_db` 的 `pl.SQLContext` 事后查询（`data_analysis.py:558-634`）。版本较旧，迁移时需注意 API 变化。
- **`tracery3==1.*`**：名字与描述语法展开；`Tracery` 封装 `Grammar`、`push_rules`、`flatten` 并单独 `rng.seed`（`tracery.py:16-65`）。
- **`PyYAML==6.0.*`**：所有 loaders 以 `yaml.safe_load` 读取（JSON 作为 YAML 子集被一起接受；`loaders.py:43-44` 等）。
- **`tabulate==0.9.*`**：检查器 `inspection.py` 输出纯文本表格（`inspection.py:9, 58-68` 等）。
- **`tqdm==4.*`**：`BatchRunner.run` 的进度条（`data_analysis.py:12, 116`）。
- **`attrs`**：虽不在 `pyproject.toml` 的 dependencies 显式列出（由 pydantic/其他间接带入），但代码直接 `import attrs` 用于 `SimulationConfig/LoggingConfig`、`StatModifier`、`EventRole`、`SocialRule`、`LocationPreferenceRule`（`config.py:10`、`stats.py:19`、`life_event.py:28`、`components/relationship.py:11`、`components/location.py:11`）；打包时存在隐式依赖风险（`[归纳]`）。
- **`ordered_set`、`tracery3`、`polars`、`PyYAML`、`pydantic`、`tqdm`、`tabulate`** 均在 `pyproject.toml:45-54` 固定主版本；项目已归档、无升级维护。

## J. 章节与文件自查摘要（供主进程核对）

- `REPORT.md` 章节齐全：0–14 章 + 第 15 章“架构自测：十个必须能回答的问题”；第 1 章含 1.6 全模块覆盖表；第 2 章含系统顺序与时间语义；第 4 章含事件公式与示例推导；第 6 章含 6.7 字段表与 6.8 常量表；第 8/9 章含性能、存档与数据驱动分析；第 10.4 节含 2 条端到端调用链；第 11 章含 Must/Should/Nice 迁移清单与自研架构综合；第 12 章含 17 条带锚点的缺陷/未竟项；第 13 章 16 条源码导读路径；第 14 章局限与未验证。
- 独立文档：`READING_LOG.md`（逐文件精读台账，≥50 条文件记录）、`ESSENCE.md`（18 条精华卡，每条含机制/洞察/可迁移模式/边界代价/落点）、`APPENDIX.md`（本文件，A–J 节）、`notes/` 下 Agent Notes（4 篇 implemented + 1 篇 rejected，均通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`）、`DEEP_DIVE_code_review.md`（缺陷代码审查与修复建议）、`EXTRA_INDEX.md`（额外文档登记）。

