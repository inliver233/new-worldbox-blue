# 27-neighborly 代码审查级深潜（DEEP_DIVE_code_review）

> 目的：把阅读中发现的可疑点集中成“证据 → 触发条件 → 影响 → 修复建议 → 复现用例”的清单，供自研迁移时逐条规避。**所有条目均为静态代码阅读结论，未运行仓库代码验证**；路径相对 `repos/27-neighborly/`。

## 1. 高优先级（会静默改变玩法语义）

### 1.1 `DefaultJobRoleDef` 丢弃岗位要求（技能门槛失效）

- **证据**：`src/neighborly/defs/defaults.py:740-766` 中 `JobRole(requirements=[])` 硬编码空列表，`DefaultJobRoleDef` 定义了 `requirements: list[dict]`（`defs/base_types.py:530-531`）与字段文档“Precondition query statements for this role”，但实例化时既未 `PreconditionLibrary.create_from_obj`，也未读取 `self.requirements`；`JobRole.check_requirements` 使用 `all([req(gameobject) for req in self.requirements])`（`components/business.py:308-310`），空列表恒为真。
- **触发条件**：任何在 JSON/YAML 中为职业写 `requirements` 的内容，如 `tests/data/job_roles.json` 的 `blacksmith`（`{"type":"SkillRequirement","skill":"blacksmithing","level":50}`）。
- **影响**：岗位要求/晋升门槛（`JobPromotion.instantiate` 的 `role.check_requirements(subject)`，`plugins/default_events.py:1773-1777`）与业主认领（`StartBusiness.instantiate`，`:307-311`）全部放松为“任何角色都能做”；`tests/` 中也没有断言岗位要求的用例，掩盖了问题。
- **修复建议**：在 `DefaultJobRoleDef.instantiate` 中读取 `PreconditionLibrary`，`[plib.create_from_obj(world, entry) for entry in self.requirements]`；同时处理 `periodic_stat_boosts/periodic_skill_boosts`（或在模型上标 deprecated 并在加载时警告）。
- **复现用例**：加载 `tests/data/job_roles.json` 后 `get_role("blacksmith").get_component(JobRole).requirements` 应为长度 1、`check_requirements(无技能角色)` 应为 False；当前实现预期会失败。

### 1.2 移除社会规则时误调 `add_rule`（规则残留、新关系再次套用）

- **证据**：`helpers/relationship.py:196-221` 的 `remove_social_rule(gameobject, rule)` 第 1 行是 `gameobject.get_component(SocialRules).add_rule(rule)`（`:206`），末尾又 `remove_rule(rule)`（`:221`）；对照 `add_social_rule` 的 `:180` 也是 `add_rule(rule)`，可见是复制粘贴错误。调用链：`Traits.remove_trait → Trait.remove → Effect.remove → AddSocialRule.remove → remove_all_social_rules_from_source → remove_social_rule`（`components/traits.py:198`、`effects/effects.py:224-225`、`helpers/relationship.py:224-239`）。
- **触发条件**：任何带 `AddSocialRule` 效果的特质被移除（如 `gullible`、`flirtatious`、`attracted_to_men`、`loyal`、`traitorous` 等，`plugins/data/traits.json`）。
- **影响**：既有关系上的效果确实被撤销（所以 `tests/test_relationship.py:93-115` 通过），但 `_rules` 中仍保留该规则（先加后删各一次，净数量不变）；之后 `add_relationship` 会遍历 `owner_social_rules` 并再次 `rule.apply(relationship)`（`helpers/relationship.py:57-71`），导致“已移除的特质”继续影响新认识的人。
- **修复建议**：`remove_social_rule` 第一行改为 `gameobject.get_component(SocialRules).remove_rule(rule)`（或删掉该行，仅保留循环与末尾 remove）；并处理 `remove_all_social_rules_from_source` 迭代 `list(rules)` 时的重复规则。
- **复现用例**：`tests/test_relationship.py` 末尾追加：`remove_trait(farmer, "gullible")` 之后再 `add_relationship(farmer, stranger)`，断言 `reputation == 0`；当前很可能为 5。

### 1.3 业主死亡后企业无主但仍在营业（僵尸企业）

- **证据**：`Death.execute`（`events/defaults.py:89-96`）对死者的 `Occupation` 仅派发 `LeaveJob(reason="died")`；`LeaveJob.execute` 的业主分支（`:422-435`）只 `set_owner(None)`、清 boss/employee 关系、加 `Unemployed`、移除 `Occupation`，**不派发 `BusinessClosedEvent`**。对比 `DepartSettlement.execute`（`:496-500`）在业主离开时派发 `BusinessClosedEvent`，而 `BusinessClosedEvent` 负责解雇员工、递减生成表计数、移除地区企业、清常去者、`deactivate` 企业（`:636-671`）。
- **触发条件**：企业主角色健康 ≤ 0 被 `DeathSystem` 触发死亡。
- **影响**：企业仍带 `OpenForBusiness`，`StartANewJob` 仍可给其招员工（`business.get_open_positions()` 可能空或仍有余岗），但 `owner == None`；新角色无法通过 `StartBusiness` 接手（只找 `PendingOpening` 的企业，`plugins/default_events.py:296-323`）；`JobPromotion` 的 `relationship_with_owner` 返回 -1 忽略；企业永久无主直到某个员工退休再触发 `BusinessClosedEvent`（条件极苛刻）。
- **修复建议**：在 `LeaveJob.execute` 业主分支或 `Death.execute` 中，当 `business.owner == subject` 且无继任者时派发 `BusinessClosedEvent`；或让 `StartBusiness` 也考虑“无主的 `OpenForBusiness` 企业”作为可接手候选。
- **复现用例**：创建企业→设业主→设健康为 0→`step()` 触发死亡→断言企业应为 `ClosedForBusiness` 或 `owner is None and 无 OpenForBusiness`；当前预期仍 `OpenForBusiness`。

### 1.4 企业名称在默认路径被写成空串

- **证据**：`defs/defaults.py:814-826`：
  - `if options.name: business.get_component(Business).name = options.name`
  - `elif self.name: business.get_component(Business).name = options.name`（应为 `self.name`）
  - `elif self.name_factory: name = self.name_factories[self.name_factory](...)`，而 `name_factories: ClassVar[...] = {}`（`:772`），默认 `name_factory="default"`（`base_types.py:583`）会 `KeyError`。
- **触发条件**：从 JSON 加载带 `"name"` 的企业定义（`tests/data/businesses.json` 全部条目带 name），调用 `create_business`/`SpawnNewBusinessesSystem`。
- **影响**：企业 `Business.name` 变为 `""`，`GameObject.name` setter 写为 `"(uid)"`；检查器、搬家/离职事件文本、文本描述中的企业名缺失。
- **修复建议**：`elif self.name:` 改为 `self.name`；`name_factories` 至少注册一个默认工厂（可复用 Tracery/`display_name`），并在加载期校验 `name_factory` 存在。
- **复现用例**：加载 `tests/data/businesses.json` 并创建 `cafe`，断言 `Business.name == "Cafe"`；当前预期为空串。

## 2. 中优先级（数据序列化、生命周期与隐蔽 bug）

### 2.1 `LifeEvent.to_dict()` 丢弃 `_data`

- **证据**：`life_event.py:333-339` 仅输出 `event_id, event_type, timestamp, roles`；构造时传入的 kwargs 存在 `_data`（`:249`），例如 `LeaveJob(reason=...)`、`ChangeResidenceEvent(is_owner=...)`、`DepartSettlement(reason=...)`、`BusinessClosedEvent(reason=...)`。
- **影响**：JSON 导出与分析表中无法知道离职原因（退休/被解雇/死亡/企业关闭/离开聚落）、搬迁是否成为业主；仅靠事件类型与角色无法完整还原语义。
- **修复建议**：`to_dict()` 增加 `"data": self._data`（必要时做可序列化转换）；`data_analysis._tabulate_event_data` 增加 `data_json` 列。
- **复现用例**：派发 `LeaveJob(reason="fired")` 后 `sim.to_json()` 的事件条目应含 reason；当前不含。

### 2.2 `clear_dead_gameobjects` 的 `delete_entity` 条件几乎恒假

- **证据**：`ecs.py:1295-1321` 的 `destroy_gameobject` 先逆序移除所有组件（`:1320-1321`）；`ecs.py:1323-1335` 的 `clear_dead_gameobjects` 对每个已死 id 判断 `if len(self._gameobjects[gameobject_id].get_components()) > 0: self._component_manager.delete_entity(gameobject_id, True)`（`:1326-1327`）。因为组件已清空，`get_components()` 返回 `()` → `len==0` → 不调用 `delete_entity`。
- **影响**：`_gameobjects` 字典会删除该对象，但 esper 内部实体仍存在（无组件）；ID 不复用（esper 计数器递增），影响主要是资源泄漏与潜在查询/迭代不一致（`component_manager.entities` 仍含空实体）。
- **修复建议**：`clear_dead_gameobjects` 应无条件 `delete_entity(gameobject_id, True)`（或判断实体是否存在而非组件数）；或改为在 `destroy_gameobject` 中直接删除并移除队列。
- **复现用例**：创建并 `destroy()` 一个 GameObject，`step()` 后断言其 uid 不在 `component_manager.entities` 中；当前预期仍在。

### 2.3 `GameObject.get_component_in_child(ren)` 的 `list(*self.children)` 写法

- **证据**：`ecs.py:506` 与 `:543`：`stack: list[GameObject] = list(*self.children)`。`list()` 只接受 0 或 1 个可迭代参数：子节点为 1 时尝试把 GameObject 当可迭代对象（`TypeError`），多于 1 个时 `list()` 参数过多（`TypeError`），0 个子节点时返回 `[]`。
- **触发条件**：调用 `get_component_in_child` 或 `get_component_in_children` 且该节点有 ≥1 个子节点。当前 `src/` 中无调用点（`rg` 仅命中定义）。
- **修复建议**：改为 `stack: list[GameObject] = list(self.children)`。
- **复现用例**：给任意有子节点的 GameObject 调用 `get_component_in_children(Traits)`，当前预期 `TypeError`。

### 2.4 `DefaultCharacterDef` 的小问题集合

- **证据与影响**：
  1. `initialize_character_age` 使用 `if options.life_stage is not "":`（`defs/defaults.py:542`）做身份比较而非值比较；虽然 CPython 的空串驻留通常使其成立，但属于实现依赖。且 `CharacterGenOptions.age`（`base_types.py:459`）完全未被读取，传 `age=` 无效果。
  2. `instantiate` 已 `character.add_component(Traits())`（`:492`），`initialize_traits` 又 `character.add_component(Traits())`（`:576`），导致 `_component_types` 重复追加类型（`ecs.py:354-357`），`remove_component` 只移除一次。
  3. `CharacterDef.sex`（`base_types.py:476`）未被使用，性别随机 `rng.choice((Sex.MALE, Sex.FEMALE))`（`:488`），与文档的性别配置不符。
  4. 文档所述 `max_traits/default_traits/default_skills/n_traits`（`docs/source/characters.rst:80-124`）在 `CharacterDef`/`create_character` 中均不存在；角色不会随机获得 `spawn_frequency>0` 的特质（除非定义里显式 `traits` 列表）。
- **修复建议**：用 `!= ""`；删除重复 `add_component(Traits())`；按定义/选项读取 sex 与 age；实现或删除模板特质随机逻辑并同步文档。

### 2.5 `helpers/*` 的重复 `add_definition`

- **证据**：`helpers/character.py:54-55`、`helpers/business.py:72-73`、`helpers/residence.py:42-43`、`helpers/settlement.py:110-111` 连续两次 `add_definition(definition)`；`helpers/business.py:59, 72`、`helpers/settlement.py:97, 110` 正常单次。
- **影响**：同一 `definition_id` 第二次覆盖第一次，功能上无大碍，但暴露复制粘贴与缺少 lint/覆盖率；若 `add_definition` 未来带副作用会出错。
- **修复建议**：删除重复行并补单元测试断言注册后库中条目数。

### 2.6 `TraitLibrary`/`SkillLibrary` 等库的细节

- **证据**：`libraries.py:43-47` 拼写 `_slots__ = (...)`（应为 `__slots__`），使 `ContentDefinitionLibrary` 未启用 slots；`add_definition_from_obj` 捕获 `ValidationError` 与 `TypeError` 转 `RuntimeError`（`:103-117`），但 `EffectLibrary.create_from_obj`/`PreconditionLibrary.create_from_obj` 对未知 `"type"` 抛原始 `KeyError`（`:187-204, 218-235`），错误信息不含定义上下文。
- **修复建议**：修正 `__slots__`；统一未知类型错误包装并附定义 id/JSON。

### 2.7 事件监听器触发早于状态变更与记录

- **证据**：`life_event.py:320-331`：`super().dispatch()`（通知监听器）在记录历史与 `self.execute()` 之前。
- **影响**：任何依赖“事件后状态”的监听器会读到旧状态；若 `execute` 抛异常，事件已写入全局/个人史与日志而世界未变，导致历史与状态不一致（无事务/回滚）。
- **修复建议**：若需要“事件后钩子”，拆成 `pre_dispatch`/`post_execute` 两套；或将 `execute` 放在记录之前并对失败做补偿；至少在文档中明确监听器语义。

### 2.8 高频事件与缺失冷却

- **证据**：`GetDivorced`/`BreakUp` 的概率项 `1 - romance.normalized` 与基率 0.5 平均后恒 ≥0.5（`plugins/default_events.py:619-629, 696-706`）；`StartDating.partner_already_dating` 对有伴侣者给 0.05 而非 0（`:408-417`）。`CHANGELOG.md:110` 记录曾修 “over reproduction and unwanted polyamory”，但公式层面仍缺冷却。
- **影响**：只要有婚姻/恋爱关系就每月进入候选池，离婚/分手/出轨高频；单角色每年最多 12 事件，几年内可反复结婚离婚，破坏叙事可信度。
- **修复建议**：给事件加 `cooldown_months`、`once_per_relationship`、`min_duration`（婚龄/恋爱月数）、子女/财产因素与“先分居后离婚”阶段；把“有伴侣”从惩罚改成硬否决（若要支持出轨，另设独立事件并给低概率与发现机制）。

### 2.9 关系 `interaction_score` 可越过 bounds

- **证据**：`helpers/relationship.py:50` 将 `interaction_score` Stat 的 bounds 设为 `(0,10)`，但 `MeetNewPeopleSystem` 直接 `get_stat(rel, "interaction_score").base_value += candidate_scores[acquaintance]`（`systems.py:881-889`）；`Stat` 只在 `recalculate_value` 中对最终值 clamp（`components/stats.py:195-196`），而 `base_value` 不受 clamp。`StatBuff` 通过修正器加值则会被 clamp 到 10。
- **影响**：多次共享地点相识后 `interaction_score` 可超过 10（而 `normalized` 计算假设范围 [0,10]，会出现 >1 的值），进而放大被动漂移概率。
- **修复建议**：通过辅助函数设置并 clamp base_value，或在 `base_value` setter 中按 bounds clamp（注意与“无界属性”兼容）。

### 2.10 文档与实现的其它不一致（速查）

- `docs/source/location-preferences.rst:42` 写最多 5 个常去地点，代码 `systems.py:500` 默认 4。
- `docs/source/characters.rst:37, 45` 写 `"definition_type": "species"`，实际需 `"DefaultSpeciesDef"`（`simulation.py:137-139`、`plugins/data/traits.json`）。
- `docs/source/characters.rst:132` 写婴儿属性是父母混合，实际只继承姓氏（`systems.py:698-704`）；`TraitDef.inheritance_chance_single/both`（`defs/base_types.py:248-251`）无读取代码。
- `docs/source/traits.rst:20-21` 的遗传字段与 `defs/base_types.py:240-243` 的 `stat_modifiers/skill_modifiers` 未被 `DefaultTraitDef` 消费。
- `docs/source/traits.rst` 的旧写法 `amount` 用于 `AddLocationPreference`，代码实际读取 `probability`（`effects/effects.py:164-165`），照旧文档写会 `KeyError`。
- `docs/source/businesses.rst:13-49` 字段名与现 Pydantic 模型（`owner_role`/`employee_roles` 为字符串键）基本一致，但 `display_name` 已改为 `name`（`base_types.py:581`）。
- `docs/source/index.rst:34` 自认接口跨版本可能破坏；仓库已归档（`README.md:11-12`）。

## 3. 低优先级 / 可维护性

- `libraries.py:43` `_slots__` 拼写；`docstring` 多处把 `TraitLibrary` 复制到 `JobRoleLibrary`（如 `systems.py:395` “Instantiate all the job role definitions within the TraitLibrary”）。
- `plugins/default_events.py` 多处考虑函数类型标注错误（`:116, 132, 702, 1536` 等），虽不影响运行但会误导 IDE/静态检查。
- `DefaultCharacterDef` 初始属性时 `health_decay` 用 `1000.0 / species.lifespan`（`defs/defaults.py:638-642`）；若 `lifespan <= 0` 会除零（内容校验未覆盖）。
- `SimDate.__eq__` 对非 SimDate 抛 `TypeError` 而非返回 `NotImplemented`（`datetime.py:122-125`），会破坏与其它类型比较的常规协议。
- `helpers/relationship.py:180` `add_social_rule` 假定目标有 `SocialRules` 组件（关系有，但角色也必须有；`create_character` 已挂，业务对象若缺组件会抛 `ComponentNotFoundError`）。
- `Config.seed: Union[str,int]`，但 `random.seed`/`random.Random` 与 Tracery 对字符串 seed 的处理可能不同（Tracery 用字符串 seed；`random.Random(str)` 在 Python 3 中基于哈希且受 `PYTHONHASHSEED` 影响，跨进程可能不确定，`[推断]`，需运行验证）。

## 4. 建议的回归测试补齐清单（迁移时照做）

1. 定义→默认工厂“字段消费”测试：`JobRole.requirements`、`TraitDef.stat_modifiers/skill_modifiers/effects`、`CharacterGenOptions.age/sex`、`BusinessDef.name`、`CharacterDef.spawn_frequency` 等。
2. 可逆性测试：任意带 `AddSocialRule`/`AddLocationPreference`/`StatBuff` 的特质在“加→移除→新建关系/新建地点”后效果为零。
3. 一致性不变量测试：每步结束断言 `Σ District.population == 活跃 Character 中属于该聚落者`；`Business.employees` 与 `employee_roles` 剩余名额和等于初始名额；`SpawnTable.instances == 活跃企业/住宅按定义计数`；`ResidentialUnit.residents` 与角色 `Resident` 双向一致。
4. 事件历史测试：每个 `LifeEvent` 至少一条“构造→dispatch→GlobalEventHistory 含该事件且 `to_dict()` 可 JSON 序列化”的测试；含 `_data` 字段验证。
5. 生命周期测试：`destroy()` 后实体从 esper 清除；`Death` 业主后企业状态确定；`DepartSettlement` 递归不重复处理同一角色（防止配偶/子女环路导致重复离场事件）。
