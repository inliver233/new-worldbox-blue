
---

## 4. 定义/数据驱动：JSON/YAML → Pydantic v2 编译、校验与导出

### 4.1 没有 TOML：数据格式与 `ContentDefinition` 基类

仓库中唯一的 `.toml` 是构建配置 `pyproject.toml`；**所有内容定义都是 JSON（或 YAML）**——`loaders.py` 全部用 `yaml.safe_load`（`loaders.py:17-210`；JSON 是 YAML 子集，所以同一 loader 能读 JSON 与 YAML）。入口函数：`load_districts` / `load_residences` / `load_settlements` / `load_businesses` / `load_job_roles` / `load_characters` / `load_traits` / `load_skills` / `load_tracery`，每个把文件读成 `dict` 后逐 key 调 `library.add_definition_from_obj({"definition_id": key, **params})`（`loaders.py:38-42` 等）。

`ContentDefinition`（`src/neighborly/defs/base_types.py:35-47`）是 Pydantic v2 基类：

| 字段 | 类型 | 默认 | 语义 / 问题 |
|---|---|---|---|
| `definition_id` | str | 必填 | 全局 id（也是 library 的 dict key、district entry 的 `with_id` 引用名） |
| `variants` | `list[dict]` | `Field(default_factory=dict)`（**bug**：返回 `{}` 而非 `[]`，`base_types.py:40`） | 编译期展开的变体列表（§4.2）；省略时得到 dict，后续 `for variant in ...` 会遍历空 dict（无害）但类型不符 |
| `extends` | `list[str]` | `[]` | 父定义 id 列表，编译期合并 |
| `is_template` | bool | `False` | 仅作标记，**任何代码都不读它**（不阻止实例化、不参与选择） |
| `tags` | `set[str]` | `set()` | `get_with_tags` 选择的依据；编译期与父/变体并集 |

各子类补充字段（`base_types.py`）：

| 定义类 | 追加字段（锚点） |
|---|---|
| `CharacterDef`（455-516） | `first_name_factory="default"`, `last_name_factory="default"`, `sex=""`（**代码不读取，见 §4.4**）, `species=""`, `traits: list[CharacterDefTraitEntry]`, `skills: list[CharacterDefSkillEntry]`, `stats: list[CharacterDefStatEntry]`；重声明 `variants/extends/is_template/tags`（481-488）延续 `default_factory=dict` bug |
| `CharacterDefTraitEntry`（397-421） | `with_id: str=""`, `with_tags: list[str]=[]`；`model_validator(mode="after")` 要求二选一，否则 `ValueError("Must specify 'with_tags' or 'with_id'")` |
| `CharacterDefSkillEntry`（424-452） | `with_id`/`with_tags` + `value: Optional[int]` / `value_range: str`（同款 validator；`value_range` 被 `initialize_character_skills` 以 `"min-max"` 解析[推断：由 defaults.py:706-735 实现，本文未逐行核对 range 解析]） |
| `CharacterDefStatEntry`（424-437? 实际 424-437 为 skill entry；stat entry 在 424 前，见 407-421） | `stat`, `max_value=255`, `min_value=0`, `is_discrete=True`, `value`, `value_range` |
| `CharacterGenOptions`（472-485） | `first_name=""`, `last_name=""`, `age: int=-1`（**从未被读取**）, `life_stage: str=""`, `traits: list[str]=[]` |
| `JobRoleDef`（519-566） | `display_name`, `description`, `job_level`, `requirements`（legacy?）, `effects`（legacy）, `monthly_effects`, `stat_modifiers`, `periodic_stat_boosts`, `periodic_skill_boosts`（`DefaultJobRoleDef.instantiate` 只消费 `job_level`/`monthly_effects`，其余见 §4.4） |
| `BusinessDef`（569-629） | `name`, `name_factory="default"`, `owner_role`, `employee_roles: dict[str,int]`, `traits`, `open_to_public=True`, `spawn_frequency`, `min_population`, `max_instances` |
| `DistrictDef`（115-182） | `name`, `name_factory`, `description`, `business_types: list[DistrictDefBusinessEntry]`, `residence_types`, `character_types`, `business_slots`, `residential_slots`；三个 entry 类都只有 `with_id`/`with_tags/with_tags` + 可选覆盖项（`spawn_frequency`/`max_instances`/`min_population`/`required_population`），validator 要求二选一（`base_types.py:50-112`） |
| `SettlementDef`（279-339） | `display_name`, `name_factory`, `districts: list[DistrictDefDistrictEntry]`（with_id/with_tags） |
| `ResidenceDef`（342-394） | `display_name`, `spawn_frequency`, `residential_units`, `required_population`, `max_instances`, `property is_multifamily`（`residential_units > 1`，370-373） |
| `TraitDef`（229-277） | `display_name`, `description`, `effects`（`Field(default_factory=dict)` **bug**，238 行）, `stat_modifiers`, `skill_modifiers`, `conflicts_with`, `spawn_frequency`, `inheritance_chance_single`, `inheritance_chance_both`（后两个**无消费者**） |
| `SkillDef`（185-218） | `display_name`, `description`, `effects`（与 TraitDef 同构；`DefaultSkillDef` 69-82 简单包装） |

**Pydantic 校验的宽严**：全仓 `src/neighborly/` **没有** `model_config` / `extra=` 设置（grep 验证）→ 默认 `extra="ignore"`：**JSON 里拼错/多余的字段被静默丢弃**（例如把 `spawn_frequency` 写成 `spawn_freqency` 不会报错，只是用默认值）；`definition_type` 缺省用 library 的 `default_definition_type`。`TraitLibrary` 的默认 type 是 `DefaultSpeciesDef`？实际上 `simulation.py:137-139` 把 `DefaultSpeciesDef` 以 alias 注册进 TraitLibrary，而物种 JSON（traits.json 的 `human`）显式写 `"definition_type": "DefaultSpeciesDef"`；官方文档 `docs/source/characters.rst:37` 写 `"definition_type": "species"` → **文档漂移**。

### 4.2 编译流程：`extends` / `variants` / `tags`

`src/neighborly/defs/definition_compiler.py:26-118`：

`compile_definitions(definitions, base_types)`（26-51）把定义列表按 `definition_id` 建成 `unprocessed_defs` dict，对每个定义调 `_process_definition(def, unprocessed_defs, result)`，最后返回 `result` 列表。`_process_definition`（54-118）步骤（按代码结构转述）：

1. **父合并**：对 `def.extends` 中每个 `parent_id`：取 `parent = unprocessed_defs[parent_id]`，递归 `_process_definition(parent, ...)` 先确保父定义已处理；`final_definition_data.update(parent_def.model_dump(exclude_unset=True))`（子字段在下一步再覆盖）；`final_tags |= parent.tags`。**注意**：`update` 是浅合并——父的 `traits` 列表会被子的 `traits` 整个替换而不是拼接；`extends` 无环检测（环 → `RecursionError`），缺父 → `KeyError`。
2. **自身合并**：`final_definition_data.update(def.model_dump(exclude_unset=True))`；`final_tags |= def.tags`。
3. **校验**：用 `def` 的具体 Pydantic 类 `model_validate(final_definition_data)` 得到 `final_definition`；存入结果（按 `definition_id`）。
4. **变体展开**：`for variant_def in final_definition.variants:`（每个是 dict）：必须含 `"name"`，否则 `raise ValueError`；`variant_id = f"{def.definition_id}.{variant_name}"`；`variant_data = final_definition.model_dump(exclude_unset=True)` 再 `update(variant_def)`；tags 取并集；用同一 Pydantic 类 `model_validate`；以 `variant_id` 存入结果。
5. **收尾**：把已处理定义（父结果）的 `extends` / `variants` 清空（避免结果里残留待展开项）。

**实际使用情况**：`tests/data/*.json` 与 `src/neighborly/plugins/data/*.json` 中**没有任何定义使用 `extends` 或 `variants`**（grep 零命中）→ 这段编译器是"有实现、无用例、无测试"的。`is_template` 在编译器中只是被合并/传递，没有"模板不实例化"的分支。`tags` 是实际在用的（district 的 `business_types`/`character_types` 可用 `with_tags`，见 §4.3）。

### 4.3 `get_with_tags` 与生成表（Spawn Table）

`helpers/content_selection.py:10-57` 的 `get_with_tags(options, tags)`：`options` 是 `(definition, tags)` 列表；规则：**不带 `~` 前缀的 tag 是必需 tag（必须全部命中）**；带 `~` 前缀的是可选加分项；返回"可选命中数最大"的全部定义。`ContentDefinitionLibrary.get_definition_with_tags(tags)`（`libraries.py:72-77`）把 library 里的所有定义喂给它。

**消费点**（`defs/defaults.py`）：
- `DefaultCharacterDef.initialize_traits`（583-609）：`with_tags` 分支取候选后过滤 `spawn_frequency >= 1`，`rng.choices(weights=spawn_frequency, k=1)` 选一个；若候选为空直接 `continue`。
- `DefaultCharacterDef.initialize_character_skills`（706-735）：同款，`with_id` 直接加、`with_tags` 加权抽。
- `DefaultDistrictDef` 三张生成表（`initialize_business_spawn_table` 189-229、`initialize_character_spawn_table` 231-270、`initialize_residence_spawn_table` 272-318）：把 district 的 entry 解析成 **Polars DataFrame**，并封装为组件挂在 district 上：`BusinessSpawnTable`（列：`name, spawn_frequency, max_instances, min_population, instances`）、`CharacterSpawnTable`（`name, spawn_frequency`）、`ResidenceSpawnTable`（`name, spawn_frequency, required_population, is_multifamily, instances, max_instances`）（`components/spawn_table.py:1-228`）；`increment_count` / `decrement_count` 通过 `df.with_columns(pl.when(col == name).then(col +/- 1).otherwise(col))` 实现；三个组件的 `to_dict()` 都返回 `{}` → **实例计数不进入任何导出/SQL**（只活在内存）。

**生成表的两个 bug（新发现）**：
1. `initialize_character_spawn_table`（231-270）中 241 行 `if entry.with_id:` 正常处理了 id 路径，但 252 行第二个分支写成 `elif entry.with_id:`（**与 241 行重复**）而不是 `elif entry.with_tags:` → **`character_types` 里用 `with_tags` 的条目被静默跳过**（这些角色定义永远不会被生成为居民）。对比：business 表在 198/202 行、residence 表在 282 行都有正确的 `with_tags` 分支。
2. business / residence 的 `with_id` 分支把 `spawn_frequency`/`max_instances`/`min_population` 直接取**定义本身**的值（如 199-210 行用 `business_def.spawn_frequency`），**忽略 entry 上的覆盖字段**；而 `with_tags` 分支用的是 entry 字段。`tests/data/districts.json` 的 `farming_district.business_types` 里 `{"with_id": "farm", "max_instances": 2, "spawn_frequency": 2}` 正是覆盖用例 → 覆盖被丢弃（farm 按定义值 spawn_frequency=1、max_instances=默认 1 参与生成）。`residence` 的 `with_id` 路径同样忽略 entry 的 `required_population`/overrides。

### 4.4 `defaults/` 与 `plugins/` 内容清单

- `plugins/data/traits.json`：50 traits + `human` species，详见 §2.2（51 条、33 条可抽、16 条 `AddSocialRule`、1 条 `AddLocationPreference`）。
- 名称库：`plugins/data/character_names.tracery.json`：规则 `first_name`（2 条）、`first_name::feminine`（1000 条）、`first_name::masculine`（1000 条）、`last_name`（14356 条）；`plugins/data/settlement_names.tracery.json`：`settlement_name`（503 条）。`tracery.py:1-65` 包装 `tracery3`，`Tracery(seed)` 用同一 seed 初始化；`generate_any_first_name` 从 pattern 中 `rng.choice`；`DefaultCharacterDef.first_name_factories` 有三种工厂（`default`/`masculine`/`feminine`，`defaults.py:457-463`），`last_name_factories` 只有 `default`（464）。`initialize_name`（509-531）当 `options.first_name` 为空时按 `self.first_name_factory` 取名。
- 失败/被忽略的定义字段（`DefaultCharacterDef`）：
  - `CharacterDef.sex`：**不读取**；`instantiate` 用 `rng.choice((Sex.MALE, Sex.FEMALE))`（`defaults.py:488`）→ `tests/data/characters.json` 全都写 `"sex": "Male"` 但生成的男女约各半；
  - `CharacterGenOptions.age`：**不读取**；`initialize_character_age`（533-570）只在 `options.life_stage` 非空时按 species 年龄段 `rng.randint` 取岁数；且判断写成 `if options.life_stage is not "":`（542 行，**用 `is not` 做字符串身份比较**——CPython 下空字符串字面量通常被 intern 所以默认值能走"跳过"分支，但若调用方传一个非 intern 的空串会进入分支并把 `""` 当 `LifeStage[""]` 查 → `KeyError`）；默认 `life_stage=""` 时 `life_stage` 保持 `Character` 组件默认值（CHILD）、age 保持 0[推断]。
  - `CharacterDef.stats`：`CharacterGenOptions` 不读；`CharacterDef.stats` 的条目是否被 `initialize_character_stats` 读取？`initialize_character_stats`（611-704）只按硬编码的 9 个 stat 初始化，**不遍历 `self.stats`**（代码里没有 `for entry in self.stats`——**新发现**：`CharacterDef.stats`/`CharacterDefStatEntry` 是死字段）。
  - `initialize_traits` 在 576 行再 `character.add_component(Traits())` 一次（`instantiate` 已在 492 行加过）→ `GameObject.add_component` 会替换实例并再 append 类型到 `_component_types`（主报告已列的 add_component 问题），使该角色的组件类型表出现重复项。
- `defaults.py` 中其余：`DefaultSkillDef`（69-82）、`DefaultTraitDef`（85-108）、`DefaultSpeciesDef`（111-141）、`DefaultDistrictDef`（151-318，含 instantiate 158-187）、`DefaultSettlementDef`（328-377）、`DefaultResidenceDef`（380-409）、`DefaultCharacterDef`（455-735）、`DefaultJobRoleDef`（737-766）、`DefaultBusinessDef`（769-826）。
- `simulation.py:227-261`：`_init_effects` 注册 4 个 Effect（StatBuff, IncreaseSkill, AddLocationPreference, AddSocialRule）；`_init_preconditions` 注册 6 个 Precondition（HasTrait, TargetHasTrait, SkillRequirement, AtLeastLifeStage, TargetIsSex, TargetLifeStageLT）。`EffectLibrary`/`PreconditionLibrary` 的 `create_from_obj` 按 `{"type": "..."}` 查名实例化（`effects/base_types.py:1-39`、`libraries.py:176-235`）。

### 4.5 加载 → 校验 → 实例化全链（错误处理）

1. `load_*(sim, path)`：`open` → `yaml.safe_load` → 逐 key 构造 `{"definition_id": key, **params}` → `library.add_definition_from_obj(obj)`（`loaders.py:38-42` 等）。
2. `ContentDefinitionLibrary.add_definition_from_obj`（`libraries.py:94-118`）：读 `definition_type`（缺省 `default_definition_type`）→ 从 `self.definition_types[name]` 取类（**不存在的 type 名 → `KeyError`，未被 catch**）→ `definition_type.model_validate(obj)` → `add_definition` 覆盖同名 id。捕获 `pydantic.ValidationError` 与 `TypeError` 并 `raise RuntimeError(f"Error while parsing definition: {err!r}.\n{json.dumps(obj, indent=2)}")`（把原始 JSON 带进错误信息——便于定位）。
3. 语义校验缺失：Pydantic 只校验类型/validator；**引用完整性不校验**——`species` 指向不存在的 trait id、`with_id` 指向不存在的 trait/skill、`districts[].with_id` 指向不存在的 district、`business.owner_role`/`employee_roles` 指向不存在的 job_role、`extends` 指向不存在的父 id：都要等到 `instantiate`/`get_definition` 时才 `KeyError`。`SkillRequirement` 等 precondition 的 `"type"` 名字错误也是运行时 `KeyError`。
4. 实例化期：`DefaultCharacterDef.instantiate` 等直接 `library.get_trait(self.species)`、`trait_library.get_definition(id)`；`DefaultJobRoleDef.instantiate` 把 `requirements` 写死为 `[]`（760）、`effects` 来自 `effect_instances`（761，从定义里的 legacy effects 实例化但**无消费者**）、`monthly_effects`（762）；`DefaultBusinessDef.instantiate`（783-802）建 Business 组件、给 `employee_roles` 建空位（`dict[JobRole, int]`）、加 traits（`AddSocialRule` 之外的 `serves_alcohol` 等直接 `add_trait`）、按 `open_to_public` 加 `OpenToPublic`（806-807）。
5. 测试覆盖：`tests/test_loaders.py` 存在；没有针对 `definition_compiler`（extends/variants）与 ValidationError 报错的测试；`tests/data/` 共 9 个 JSON 文件（businesses 7、characters 4、districts 4、job_roles 12、residences 5、settlements 1、skills 2、traits 1、sample.tracery 1）。

### 4.6 输出/导出：JSON、Polars/SQL、时间线、story

**(a) 整库 JSON**：`Simulation.to_json(indent=None)`（`simulation.py:516-546`）→ `{"seed": ..., "gameobjects": {str(uid): g.to_dict()}, "events": GlobalEventHistory.to_dict(), "data_tables": DataTables.to_dict()}`。`GameObject.to_dict`（`ecs.py:566-585`）输出 `id/name/active/parent/children/components`（每个组件 `to_dict()`）。`LifeEvent.to_dict` 只给 `event_id/event_type/timestamp/roles[{name, gameobject uid}]`——**无 `_data`、无 `str(event)`、无 `log_event`、无父事件**。没有反序列化/读档函数（`to_json` 是单向导出）。

**(b) SQL/Polars 分析库**：`data_analysis.create_sql_db(sim)`（`data_analysis.py:558-634`）返回 `pl.SQLContext`：
- 表 1：`gameobjects`（`_build_component_table` 每组件一张表：`{**c.to_dict(), "uid": c.gameobject.uid}`）——覆盖组件 `FrequentedLocations, Skills, Stats, Relationships(Relationship), Traits, Character, District, Settlement, Occupation, Business, JobRole, Pregnant, Resident, ...`，跳过 `CharacterSpawnTable/BusinessSpawnTable/ResidenceSpawnTable/Active/Relationships` 等；`Stats.to_dict` 只给 `value`（不给 base/modifiers）；`Traits.to_dict` 给 trait uid 列表；`SocialRules.to_dict` 为 `{}`（关系规则不可见）；`CharacterSpawnTable` 等为 `{}`。
- 表 2：`events(event_type: str, event_id: int, timestamp: str)` + `event_roles(event_id: int, role: str, gameobject: int)`（`_tabulate_event_data`，`data_analysis.py:128-178`）——**没有 `data` 列、没有文本、没有父事件、没有地点**。`events` 的行序 = `GlobalEventHistory` 的迭代序（dict 插入序 = 执行序）。
- 表 3：合并 `DataTables` resource 里的自定义表（`for name, df in sim.world.resource_manager.get_resource(DataTables)`，627-630 行附近）。
- 典型查询（`notebooks/basic_simulation.ipynb`）：`SELECT * FROM events WHERE event_type='StartDating'`；`SELECT ... FROM event_roles JOIN ...`。
- 自定义表：`DataTables.add_data_row(table_name, row_data)`（`data_collection.py:87-...`）与 `DataCollectionSystems` 系统组（默认空）。示例 notebook 的 `TrackPopulationSystem` 每月向 `"population"` 表写一行；`DataTables.to_dict`（125-…）把 dict[str, dict[str, list]] 转列式。
- 批量实验：`BatchRunner(factory, n_instances, years)` + `Metric` ABC（`data_analysis.py`）；`batch_runner_example.ipynb` 的 `EventCountsMetric` 统计事件类型计数。没有事件监听器/事件导出增强。

**(c) 时间线 / 人物故事**：
- 时间线只有"按 timestamp（YYYY-MM 字符串）排序的事件表"；`GlobalEventHistory` 内的事件**没有按 timestamp 显式排序**（迭代序 = 执行序；因为 `date.increment_month()` 在系统之后，同一月的事件 timestamp 相同；跨月执行序单调）。
- `inspection.inspect(sim, uid)`（`inspection.py:646-...`）打印对象检查器各 section；`_get_personal_history_table(obj)`（432-450）把 `PersonalEventHistory` 做成 `(timestamp, str(event))` 的表格——这是**唯一把 `str(event)` 文本带出来的官方途径**。内置 section 列表 `_obj_inspector_sections`（579-598），可用 `add_inspector_section_fn(name, fn, after=...)` 插入自定义（617-626）。
- notebook 的"个人故事"单元：`personal_story = "\n".join(str(entry) for entry in personal_histories[6])`——直接对 `GlobalEventHistory`（或该角色的 `PersonalEventHistory`）里的对象调 `str()`，得到像 `"John Smith(42) started a new job as a Farmer at Farm(17)."` 的英文句串。**没有段落/章节/标题/因果连接/命名实体替换**，也**没有"story 文件导出"**；`__str__` 模板合计约 30 句（17 随机 + 13 结构事件 + 阶段/出生/死亡/搬离）。
- **缺口清单**（对故事/分析落地至关重要）：`event_roles` 无 `log_event` 标记；`data` payload 丢失；`str(event)` 只在 Python 侧可得；`GameObject.name` 含 `(uid)`；关系类型（spouse/friend/…）在 `events` 表里要靠 `Traits` 表 + `Relationships` 表自 join（且 `Relationships` 被跳过 → 好在 `Relationship` 组件表保留 owner/target，可自 join）；'`events`' 中无法区分"随机抽签事件"与"结构事件"（只能按 `event_type` 列表枚举，17 个名称硬编码）；没有 `location`/`district` 列（要自己从 role 名称与 `Business`/`District` 表推）。
