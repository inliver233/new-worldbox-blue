# 27-neighborly 迁移施工手册（DEEP_DIVE_transfer_playbook）

> 面向自研 WorldBox-like 的宏观社会/家族/聚落史子系统。把 Neighborly 2.5.0 中验证过的最小内核拆成可实施的阶段、接口契约、数据 Schema 与测试计划；所有“抄”的依据见锚点（相对 `repos/27-neighborly/`）。本手册不引入仓库外事实。

## 1. 目标边界：抄什么、不抄什么、补什么

- **抄（核心资产）**：①`LifeEvent` 三件套 + 带否决算术平均 + 阈值/加权抽签 + 外部考虑项（`src/neighborly/life_event.py:223-348, 389-441`、`systems.py:782-835`）；②有向关系实体 + 关系属性/特质/社会规则（`components/relationship.py:20-328`、`helpers/relationship.py`）；③可逆特质效果束 + 四种 Effect/六种 Precondition（`components/traits.py`、`effects/effects.py`、`preconditions/defaults.py`）；④Pydantic 内容定义 + 编译器 + 标签选择 + 抽象工厂（`defs/base_types.py`、`defs/definition_compiler.py`、`helpers/content_selection.py`）；⑤生成表+槽位+人口门槛的聚落装配（`defs/defaults.py:151-318`、`systems.py:123-353`）；⑥事件历史（`GlobalEventHistory`/`PersonalEventHistory`）+ 导出/分析（`data_analysis.py`、`inspection.py`）；⑦月度低保真时间与常去地点抽象（`datetime.py`、`components/location.py`、`docs/source/location-preferences.rst:49-52`）。
- **不抄（已知缺口/缺陷）**：无冷却互斥的事件公式、全量 `instantiate` 枚举、业主死亡不关店、社会规则移除误加、岗位要求被写空、`_data` 不导出、离场不清理导致内存增长、无读档、`delete_entity` 条件错误、文档与代码脱节的字段（详见 `DEEP_DIVE_code_review.md`）。
- **补（Neighborly 没有而 WorldBox-like 必需）**：①宏观国家/文明/文化/宗教/经济/战争/疾病层；②网格/位置与移动、军政单位寻路（与常去地点抽象并存，LOD 分工）；③故事筛选（sifting：事件模式匹配、时间窗、角色约束、重要性评分、模板/LM 叙事）；④存档读档与版本迁移；⑤需求/目标/任务层（若玩法需要）；⑥并行批跑与增量模拟；⑦特质遗传/财产继承/头衔继承的完整实现。

## 2. 分阶段施工计划（建议 6 个阶段）

### 阶段 0：数据契约与内核最小连通（1 周）

1. 定义 `SimDate{year, month, total_months}` 与 `step()` 语义：**先跑系统，再 `increment_month()`**；事件时间戳取“月初副本”（`datetime.py:16-125`、`simulation.py:511-514`、`life_event.py:247`）。若要“月末”语义，把日期递增移到系统之前并统一所有日期比较。
2. 定义 ECS 基座：实体 ID（可复用回收池）、组件表、`World.get_components((...))`、`World.get_component`、资源表、同步事件总线、系统组（初始化/更新前/数据采集/更新/收尾）；保留 `SystemGroup` 优先级降序与四段生命周期（`ecs.py:814-887`）。
3. 实现 `LifeEvent` 基类：`EventRole(name, entity, log_event)`、`EventRoleList`、`timestamp`、`data`、`base_probability`、`@event_consideration` 收集（运行时反射或显式注册表均可，建议显式注册避免元类魔法在热重载下的问题）、`get_probability()`、`dispatch()`；`dispatch` 顺序建议改为 `execute → record → notify_post`（修复 Neighborly 的“记录早于执行/监听早于状态”问题，`life_event.py:320-331`）。
4. 实现 `EventManager`：按事件类型与全局两类监听器；增加 `EventConsiderations` 等价的外部修正注册表（`life_event.py:389-441`）。
5. 产出：一个可 `step()` 的最小模拟 + 单元测试覆盖公式、否决、负分忽略与事件历史顺序。

### 阶段 1：内容管线（1–2 周）

1. 内容定义（JSON Schema/Pydantic 均可）：`ContentDefinition{definition_id, extends, variants, is_template, tags}`；定义类型：`SettlementDef / DistrictDef / ResidenceDef / BusinessDef / JobRoleDef / CharacterDef / TraitDef / SkillDef`（字段对齐 `defs/base_types.py`，删除未实现字段或标 deprecated）。
2. 编译器：递归合并父定义（`model_dump(exclude_unset=True)` 等价语义）、变体 ID `parent.variant`、标签并集（`defs/definition_compiler.py:26-118`）；**新增**：稳定类型别名（`species`、`trait`、`job_role`）、`content_version`、引用完整性检查、未知字段报错。
3. 标签选择：必需标签 + `~` 可选标签，返回最高命中集合（`helpers/content_selection.py:10-57`）。
4. 注册表：`Library<TDef>`（`definitions` + `definition_types`）+ 实例库（`TraitLibrary/SkillLibrary/JobRoleLibrary` 的 `instances`，`libraries.py:40-173`）；Effect/Precondition 类型表 → `create_from_obj`（统一错误包装，`libraries.py:176-235`）。
5. 加载器：JSON/YAML 顶层 `{id: params}` → `add_definition_from_obj({"definition_id": id, **params})`；支持插件目录/包扫描（比 Neighborly 的 `import` + `load_plugin(sim)` 更可控；若要兼容保留 `load_plugin(sim)` 约定，`docs/source/plugins.rst:6-25`）。
6. 产出：测试数据加载→编译→实例化→错误信息完整链路；黄金用例覆盖 `extends/variants/tags`。

### 阶段 2：角色/关系/规则积木（2 周）

1. 组件：`Character{first,last,sex,age,life_stage,species}`、`Species`、`Stats/Stat/StatModifier`（FLAT→PERCENT_ADD 分组→PERCENT_MULTIPLY、脏标记、bounds、discrete、normalized 仅 bounded）、`Skills`、`Traits/Trait`、`Relationships/Relationship`（outgoing/incoming 索引）、`SocialRules/SocialRule`、`LocationPreferences/FrequentedLocations/FrequentedBy`（`components/*.py`）。
2. 关系：`add_relationship(owner,target)` 创建关系实体（2 个属性 `reputation/romance` 有界 ±100、`interaction_score` 0..10，两个兼容性无界），套用 owner 出向 / target 入向 `SocialRule`（`helpers/relationship.py:18-71`）；`remove_social_rule` 用 `remove_rule`（修正 Neighborly `:206` 缺陷）。
3. 规则积木：`StatBuff`、`IncreaseSkill`、`AddLocationPreference`、`AddSocialRule`；`HasTrait/TargetHasTrait/SkillRequirement/AtLeastLifeStage/TargetIsSex/TargetLifeStageLT`（`effects/effects.py:27-249`、`preconditions/defaults.py:15-177`）；**新增**：`TargetHasAnyTrait`、`HasStatAtLeast`、`Chance`、`AND/OR/NOT` 组合器，便于更复杂的社会规则。
4. 内容示例：`traits.json` 风格数据（`plugins/data/traits.json`）——可参考其关系状态特质（spouse/child/parent/...）与社会规则（gullible/attracted_to_men/family 等）作为回归基线。
5. 关键测试：加→移除特质后既有关系与**新建关系**均恢复基线；冲突特质拒绝；地点偏好基础分 0.5 与否决（`tests/test_relationship.py:93-115`、`tests/test_location_preferences.py:29-66`、`tests/test_traits.py:80-133`）。

### 阶段 3：系统与人生事件库（2–3 周）

1. 固定最小系统集（每月）：`SpawnNewResidentSystem` → `SpawnResidentialBuildingsSystem` → `SpawnNewBusinessesSystem` → `UpdateFrequentedLocationSystem` → `AgingSystem` → `HealthDecaySystem` → `ChildBirthSystem` → `MeetNewPeopleSystem` → `LifeEventSystem` → `PassiveReputationChange` → `PassiveRomanceChange` → `JobRoleMonthlyEffectsSystem` → `DeathSystem`（`simulation.py:186-225`；注意实际顺序是居民先于建房，若要减少空置延迟可调整，但需同步文档）。
2. 重写关键事件（建议按 `plugins/default_events.py` 与 `events/defaults.py` 的语义，但修补缺陷）：`StartBusiness`、`StartANewJob`（岗位要求真实生效）、`JobPromotion`、`FiredFromJob`、`Retire`（继任门槛 + 无继任者关店）、`GetPregnant`、`StartDating`、`GetMarried`、`GetDivorced`、`BreakUp`、`FormCrush`、`BecomeFriends/DissolveFriendship`、`BecomeEnemies/DissolveEnmity`、`TryFindOwnPlace`、`DepartDueToUnemployment`；结构事件：`Death`、`ChangeResidenceEvent`、`LeaveJob`、`DepartSettlement`、`LaidOffFromJob`、`BusinessClosedEvent`、`BirthEvent`、`HaveChildEvent`、年龄阶段事件。
3. **必须新增的机制**（Neighborly 缺失）：
   - 事件冷却/互斥/最少持续期（例：`GetDivorced` 增加婚龄、子女数、冷却 12 个月；`StartDating` 对已有伴侣改为硬否决或高风险独立事件）。
   - 事件索引：按主体所需组件/标签/阶段预筛事件类型；`instantiate` 中的世界扫描改为每月缓存的索引（活跃企业/空岗/可婚配池/住房空单元）。
   - 因果链：事件 `parent_event_id`、`caused_by`；用于故事筛选与调试。
   - 需求/欲望（可选层）：若玩法需要，增加 `Needs` 组件与事件考虑项接入（如 `hunger/social/ambition`），而非复制 1.x 的 Goal system。
   - 继承：实现 `inheritance_chance_single/both` 特质遗传、姓氏/住宅/企业/头衔继承（Neighborly 只做了姓氏与企业接班，`systems.py:698-704`、`plugins/default_events.py:888-918`）。
4. 产出：50 年小样本（约 600 tick）稳定运行，事件类型分布合理（无每月必中的离婚/分手），人口曲线与事件统计可导出。

### 阶段 4：空间/网格与 LOD 双层（2 周，WorldBox-like 必需）

1. 宏观层保留常去地点 + 关系图 + 事件流；网格层管理地图、位置、建筑占地、移动单位、可视交互。
2. 接口约定：常去地点 `LocationId` 同时映射到网格实体；`MeetNewPeopleSystem` 在“同地点同时刻”改为由网格位置触发（或保留概率模型做离屏层）；`ChangeResidenceEvent` 在网格层更新住所坐标。
3. LOD：远离视图/低价值角色只跑月度事件与统计（Neighborly 方案）；视野内/玩家选中角色展开日程与高保真交互；人口超过阈值自动降级（`[推断]`，Neighborly 无现成实现）。
4. 修正 Neighborly 的 `UpdateFrequentedLocationSystem` 只补不换的问题：常去地点可按“新开企业/偏好变化”定期重评替换（带上限与冷却）。

### 阶段 5：存档、读档、版本迁移与批跑（1–2 周）

1. 存档需要覆盖 Neighborly 导出之外的：版本号、当前 `SimDate`、RNG 状态（`random.Random.getstate()` / Tracery rng）、系统列表与 active 状态、事件监听器（不建议序列化闭包，改用声明式插件列表重建）、内容库版本/已加载包清单、`EventConsiderations` 注册项标识。
2. 版本迁移：`save_version` + 迁移函数链（v1→v2→…）；加载时对内容定义使用带版本的 schema；不兼容时给出可读报告。
3. 一致性：事件写入与状态变更同事务或先 execute 后记录（避免 `execute` 异常留下半状态，`life_event.py:320-331`）；每步结束跑不变量巡检（人口=住户之和、员工名额和、生成表 instances 与实际建筑数、关系双向索引）。
4. 批跑：`BatchRunner` 等价物支持多进程/种子网格/Parquet 增量落盘；`Metric` 等价物输出聚合表（`data_analysis.py:33-125`）。
5. 导出：事件表含 `event_id, type, timestamp, roles[{role,entity}], data_json, parent_event_id, location_id, importance`；组件表按类型展平（参考 `data_analysis.py:558-634`）；个人史/家族史索引。

### 阶段 6：故事筛选（Story Sifting）与叙事呈现（1–2 周，Neighborly 未实现）

1. 事件模式 DSL（建议 JSON/YAML 声明）：
   - 角色约束：`subject/target/...` 的年龄阶段、性别、特质、职业、关系统计（如 `spouse` 存在、`reputation > 60`）；
   - 事件序列：`within_months`、顺序、同一角色同一事件、`count >= n`、因果链 `caused_by`、排除/否定；
   - 聚合：`sum(romance_change)`、`distinct_partners`、`generation_depth`。
2. 重要性/显著性评分：事件稀有度（事件类型频率的逆）、角色中心度（度/页面排名）、后果（涉及离场/死亡/企业关闭/婚育）、跨角色波及数、时间跨度；输出 Top-K 故事候选。
3. 叙事模板：将事件 `__str__` 升级为带角色代词/关系称谓的可配置模板；接入 LLM 改写时保留结构化事实与事件 id 引用，防幻觉。
4. 呈现：`inspection` 风格的“人物传记/家族史/城镇编年史”视图；数据源即事件流 + 组件快照。
5. 评估：人工抽检 + 事件覆盖率 + 重复故事率；对照 Neighborly 的“无 sifting 仅 SQL 查询”（`notebooks/basic_simulation.ipynb` 第 28 格）作为起点。

## 3. 关键接口契约（建议直接落成代码签名）

```text
# 事件内核
LifeEvent:
  base_probability: float = 0.5
  considerations: list[(LifeEvent) -> float]   # 注册/收集；>0 加分，0 否决，<0 忽略
  instantiate(subject: Entity) -> LifeEvent | None
  get_probability() -> float = (base + Σpos) / (1 + #pos)  # 0 否决短路
  execute() -> void
  dispatch(log_event=True): listeners_pre? → execute → record(Personal/Global) + log → listeners_post

LifeEventSystem.on_update:
  for character in active_characters:
     candidates = [(ev, ev.get_probability()) for type in indexed_event_types(character)
                   if (ev := type.instantiate(character)) is not None
                   and ev.get_probability() >= threshold and ev.on_cooldown() is False]
     if candidates: rng.choices(events, weights=probs, k=1)[0].dispatch()

# 关系与规则
add_relationship(owner, target):
  rel = spawn(Relationship(owner,target), Stats, Traits, SocialRules)
  init stats: reputation[-100,100]=0, romance[-100,100]=0,
              compatibility=0, romantic_compatibility=0, interaction_score[0,10]=0
  apply owner.outgoing SocialRules & target.incoming SocialRules if preconditions(rel)
remove_social_rule(obj, rule):
  remove rule from obj.SocialRules; for rel in affected: rule.remove(rel); rel.SocialRules.remove_rule(rule)

# 时间
SimDate: total_months 为唯一时间；step(): update_systems() → date.increment_month()
```

## 4. 迁移验收清单（Definition of Done）

- [ ] 50 年小样本（~600 tick）中：离婚/分手不再“有伴侣即每月候选”；退休仅老年发生；岗位技能门槛生效；业主死亡后企业进入明确状态（关闭或可被接手）。
- [ ] `Event` 导出包含 `data`；从 JSON 可还原“离职原因/搬迁业主/企业关闭原因”；可选完整存档读档并通过“存→读→再跑 N 步与连续跑 N 步事件序列一致”（固定种子）。
- [ ] 关系/特质不变量测试通过：加→移除→新建关系无残留；冲突特质拒绝；属性修正器与 bounds/normalized 行为符合公式。
- [ ] 性能基线：记录 1k/5k/20k 角色规模的每 tick 耗时、事件类型分布、内存/关系对象数；`LifeEventSystem` 不再做全表扫描（或缓存后在阈值内）。
- [ ] 内容作者工作流：新增一个种族/建筑/职业/事件只需 JSON（规则）+ 一个事件类（行为）+ 注册，无需改核心系统；加载错误带定义 id 与字段路径。
- [ ] 故事筛选 MVP：至少 5 个模式（求爱-结婚-生育、学徒-晋升-接班、冲突-敌对-离场、失业-离场、破产-裁员）能在事件流上查询并给出重要性排序与事件 id 引用。
