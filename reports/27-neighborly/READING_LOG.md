# 27-neighborly 逐文件精读台账（READING_LOG）

> 说明：行数为 `wc -l` 实测；“阅读方式”区分 `全文(Read)`（用 Read 工具整文件或分段覆盖全文）、`全文(Bash)`（用 cat/sed 读取全文）、`检索`（rg 定位后按需读片段）。本项目 2.5.0 共约 13,990 行 `src/` 源码，tier-1 要求 ≥20 个核心文件读全文；本台账登记 **84 条**数据行：核心源文件 50 条、文档与配置 17 条、测试与示例 17 条；其中以 `全文(Read)`/`分段(Read 覆盖全文)`/`全文(Bash)` 通读的核心源文件 32+ 个（含 `components/` 10 个、`defs/` 3 个、`effects/` 2 个、`preconditions/` 2 个、`helpers/` 9 个及 13 个核心模块），另有 `events/defaults.py` 与 `plugins/default_events.py` 分段覆盖全文。

## 一、核心源文件（src/neighborly/）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `ecs.py` | 1,540 | 全文(Read) | ECS 内核（实体/组件/系统/资源/事件/销毁） | ①GameObject 包装 esper 实体，带父子层级与 `__slots__`；②SystemGroup 按 priority 降序、四段生命周期钩子；③同步事件总线 + 延迟销毁 + `delete_entity` 条件存疑 | `GameObject:210`、`SystemGroup:814`、`on_update:875-887`、`EventManager:1102`、`clear_dead_gameobjects:1323-1335` |
| `simulation.py` | 546 | 全文(Read) | 装配门面、默认系统顺序、导出 | ①`_init_resources` 注册 14 类资源；②`_init_systems` 决定 5 个顶层组与 13 个更新系统的执行顺序；③`step()` 先世界后日期 +1 月，`to_json` 四段导出 | `_init_resources:122-146`、`_init_systems:148-225`、`step:511-514`、`to_json:516-546` |
| `systems.py` | 906 | 全文(Read) | 全部内置系统 | ①`LifeEventSystem` 每角色每月一次概率抽签（阈值 0.5）；②老化/健康/死亡/出生/相遇/被动漂移/职业月效果；③生成表用 Polars 过滤 + 加权抽样 | `LifeEventSystem:782-835`、`AgingSystem:572-602`、`ChildBirthSystem:684-779`、`MeetNewPeopleSystem:838-889` |
| `life_event.py` | 473 | 全文(Read) | 人生事件内核、考虑项、历史 | ①`LifeEventMeta` 自动收集继承链上的 `@event_consideration`；②概率=带否决算术平均（0 否决、负分忽略）；③`dispatch` 顺序：监听器→记录（个人+全局）→execute | `LifeEvent:223`、`get_probability:288-318`、`dispatch:320-331`、`GlobalEventHistory:444` |
| `datetime.py` | 125 | 全文(Read) | 模拟时间 | ①12 月历，`total_months` 为唯一绝对时间；②`increment(months=9)` 用于孕期；③比较运算符与可复制性 | `SimDate:16`、`increment_month:68-75`、`increment:77-82` |
| `config.py` | 41 | 全文(Read) | 启动配置 | ①`SimulationConfig(seed, logging, settlement)`；②种子默认 `random.randint(0, 9999999)`；③LoggingConfig 复用 | `SimulationConfig:30-41`、`LoggingConfig:13-27` |
| `libraries.py` | 302 | 全文(Read) | 内容库/类型注册 | ①定义库 + 类型名→类映射，按 `definition_type` 反射构造；②技能/特质/职业有“实例库”；③Effect/Precondition/LifeEventLibrary 注册扩展类型 | `ContentDefinitionLibrary:40-118`、`PreconditionLibrary:176-204`、`EffectLibrary:207-235`、`LifeEventLibrary:286-302` |
| `loaders.py` | 233 | 全文(Read) | 内容加载 | ①8 个 `load_*` 统一 `yaml.safe_load` + 顶层字典 + `add_definition_from_obj`；②`register_life_event_type`；③`load_tracery` 文档与实现格式不一致 | `load_characters:144-165`、`load_tracery:190-204`、`register_life_event_type:229-233` |
| `tracery.py` | 65 | 全文(Read) | 文本生成 | ①封装 tracery.Grammar；②独立 `rng.seed`；③`push_rules`/`flatten` | `Tracery:16-65` |
| `data_collection.py` | 135 | 全文(Read) | 模拟内数据表 | ①`DataTables` 列→list 收集后转 Polars；②`DataCollectionSystems` 预留组 | `DataTables:49-127`、`DataCollectionSystems:130-135` |
| `data_analysis.py` | 634 | 全文(Read) | 批跑/指标/SQL 导出 | ①`BatchRunner` 顺序跑 N 实例 × `12*years` 步；②组件→表 + 事件→`events/event_roles`；③`pl.SQLContext` 事后查询 | `Metric:33-66`、`BatchRunner:69-125`、`_tabulate_event_data:128-170`、`create_sql_db:558-634` |
| `inspection.py` | 857 | 全文(Read) | 终端检查器 | ①18 个可插拔段落（标题/聚落/地区/企业/住宅/角色/属性/特质/技能/常去/关系/个人史）；②`add_inspector_section_fn` 扩展；③`list_*` 总览 | `_obj_inspector_sections:579-599`、`add_inspector_section_fn:602-626`、`inspect:646-675`、`_get_personal_history_table:432-451` |
| `__init__.py` | 15 | 全文(Bash) | 包入口 | 定位说明：受 roguelike（Caves of Qud、DF）启发的角色驱动社会模拟 | `__init__.py:1-8` |
| `__version__.py` | 8 | 全文(Bash) | 版本 | `2.5.0` | `VERSION:7` |
| `components/character.py` | 193 | 全文(Read) | 角色/物种/怀孕 | ①5 级 `LifeStage`；②物种年龄参数；③`Pregnant(partner, due_date)` | `LifeStage:15-22`、`Species:33-63`、`Character:66-165`、`Pregnant:167-193` |
| `components/relationship.py` | 328 | 全文(Read) | 有向关系图/社会规则 | ①关系是独立 GameObject；②`Relationships` 双索引字典；③`SocialRule(preconditions,effects,is_outgoing,source)` | `Relationship:20-62`、`Relationships:65-251`、`SocialRule:254-291`、`SocialRules:294-328` |
| `components/stats.py` | 346 | 全文(Read) | 属性与修正器 | ①FLAT→PERCENT_ADD（成组）→PERCENT_MULTIPLY 公式；②脏标记懒重算；③有界/离散/归一化 | `Stat:24-219`、`recalculate_value:169-201`、`StatModifier:235-266`、`Stats:269-346` |
| `components/business.py` | 318 | 全文(Read) | 企业/职业/就业 | ①`Occupation` 单职业；②`Business` 员工名额字典与 owner；③`JobRole` 要求/效果/月效果（requirements 被默认工厂写空） | `Occupation:18-81`、`Business:83-221`、`JobRole:261-318` |
| `components/settlement.py` | 271 | 全文(Read) | 聚落/地区 | ①District 人口与剩余槽位；②Settlement.population 求和；③增删建筑自动改槽位 | `District:14-191`、`Settlement:194-271` |
| `components/residence.py` | 201 | 全文(Read) | 住宅与住户 | ①建筑含多个 `ResidentialUnit`；②owners/residents 有序集合；③`Resident` 反向引用 + `Vacant` 标签 | `ResidentialUnit:14-129`、`ResidentialBuilding:132-170`、`Resident:172-198` |
| `components/location.py` | 229 | 全文(Read) | 常去地点/地点偏好 | ①`FrequentedLocations/FrequentedBy` 双向集合；②`score_location` 带否决均值（基础 0.5）；③规则 `preconditions+probability` | `FrequentedBy:19-75`、`FrequentedLocations:78-135`、`LocationPreferenceRule:137-166`、`score_location:193-226` |
| `components/skills.py` | 135 | 全文(Read) | 技能 | ①Skill 是 GameObject；②角色 `Skills` 为 dict[skill→Stat]（bounds 0..255） | `Skill:13-63`、`Skills:66-135` |
| `components/traits.py` | 235 | 全文(Read) | 特质 | ①Trait 是可逆效果束；②`Traits` 冲突检查与重算；③添加即 apply、移除即 remove | `Trait:17-121`、`Traits:124-235` |
| `components/spawn_table.py` | 228 | 全文(Read) | 生成表 | ①三类生成表用 Polars DataFrame；②instances 增减用 `with_columns`；③字段与门槛 | `CharacterSpawnTable:26-60`、`BusinessSpawnTable:77-143`、`ResidenceSpawnTable:162-228` |
| `defs/base_types.py` | 629 | 全文(Read) | 内容定义模型 | ①所有定义含 `definition_id/extends/variants/is_template/tags`；②Pydantic 校验器强制 id 或 tags；③TraitDef 含未接线的遗传/修饰字段 | `ContentDefinition:35-47`、`DistrictDef:122-182`、`TraitDef:229-276`、`CharacterDef:467-516`、`BusinessDef:576-629` |
| `defs/defaults.py` | 826 | 全文(Read) | 默认抽象工厂 | ①角色生成挂 9 个组件、随机属性 0..255、health=1000/decay=1000/lifespan；②企业/住宅/地区/聚落/职业/特质/物种实例化；③发现 `requirements=[]`、名称空串、重复 `Traits()` 等缺陷 | `DefaultTraitDef:85-108`、`DefaultSpeciesDef:111-141`、`DefaultCharacterDef:455-734`、`DefaultJobRoleDef:737-766` |
| `defs/definition_compiler.py` | 118 | 全文(Read) | 定义编译器 | ①递归合并父定义 `model_dump(exclude_unset=True)`；②变体生成 `父ID.变体名`；③标签并集 | `compile_definitions:26-51`、`_process_definition:54-118` |
| `effects/base_types.py` | 39 | 全文(Read) | 效果抽象 | `Effect`：description/apply/remove/instantiate | `Effect:13-39` |
| `effects/effects.py` | 249 | 全文(Read) | 内置效果 | ①StatBuff/IncreaseSkill/AddLocationPreference/AddSocialRule；②按 `"type"` 反射构造；③source 撤销 | `StatBuff:27-76`、`IncreaseSkill:79-115`、`AddLocationPreference:118-177`、`AddSocialRule:180-249` |
| `preconditions/base_types.py` | 53 | 全文(Read) | 前置条件抽象 | `Precondition.__call__` + `instantiate` | `Precondition:13-53` |
| `preconditions/defaults.py` | 177 | 全文(Read) | 内置前置条件 | 六种：HasTrait、TargetHasTrait、SkillRequirement、AtLeastLifeStage、TargetIsSex、TargetLifeStageLT | `HasTrait:15-37`、`SkillRequirement:65-96`、`TargetIsSex:128-151` |
| `events/defaults.py` | 676 | 分段(Read 覆盖全文) | 结构性事件 | ①Death 级联（住宅清空/配偶 widow/离职）；②ChangeResidenceEvent 维护人口与 live_together；③LeaveJob/DepartSettlement/BusinessClosedEvent/LaidOffFromJob | `Death:37-104`、`ChangeResidenceEvent:225-318`、`LeaveJob:381-471`、`DepartSettlement:474-536`、`BusinessClosedEvent:609-676` |
| `helpers/relationship.py` | 251 | 全文(Read) | 关系辅助 | ①建关系时套用出/入向社会规则；②`get_relationships_with_traits`；③`remove_social_rule:206` 误调 add_rule | `add_relationship:18-71`、`get_relationships_with_traits:144-167`、`remove_social_rule:196-221` |
| `helpers/traits.py` | 86 | 全文(Read) | 特质辅助 | add/remove/has_trait 通过 TraitLibrary 与 Traits 组件 | `add_trait:13-33`、`remove_trait:36-53` |
| `helpers/content_selection.py` | 57 | 全文(Read) | 标签选择 | 必需标签全满足 + `~` 可选标签命中最多者优先 | `get_with_tags:10-57` |
| `helpers/character.py` | 55 | 全文(Bash) | 角色辅助 | create_character 走 CharacterLibrary 抽象工厂；注册函数重复 add_definition | `create_character:13-43`、`register_character_def:54-55` |
| `helpers/business.py` | 73 | 全文(Bash) | 企业辅助 | create_business 走 BusinessLibrary；register 重复 add | `create_business:13-45` |
| `helpers/settlement.py` | 111 | 全文(Bash) | 聚落辅助 | create_settlement / create_district；register 重复 add | `create_settlement:16-43`、`create_district:46-77` |
| `helpers/residence.py` | 43 | 全文(Bash) | 住宅辅助 | create_residence；register 重复 add | `create_residence:13-34` |
| `helpers/location.py` | 64 | 全文(Bash) | 常去地点辅助 | 成对增删 FrequentedLocations/FrequentedBy | `add_frequented_location:10-22`、`remove_all_frequenting_characters:50-64` |
| `helpers/skills.py` | 65 | 全文(Bash) | 技能辅助 | 通过 SkillLibrary 取实例后读写 Skills | `add_skill:10-22`、`get_skill:48-65` |
| `helpers/stats.py` | 87 | 全文(Bash) | 属性辅助 | add/get/has/remove_stat 薄封装 | `get_stat:55-72` |
| `plugins/default_events.py` | 1,919 | 分段(Read 覆盖全文) | 17 个可触发人生事件 | ①求职/开业/约会/结婚/离婚/分手/怀孕/退休/失业离场/友谊/敌对/暗恋/搬家/继任/晋升/解雇；②考虑项公式与 execute 级联；③`load_plugin` 注册清单 | `StartANewJob:43-209`、`GetMarried:465-605`、`Retire:829-931`、`JobPromotion:1685-1804`、`load_plugin:1900-1919` |
| `plugins/default_traits.py` | 16 | 全文(Bash) | 默认特质插件 | `load_plugin` 加载 `data/traits.json` | `load_plugin:12-16` |
| `plugins/data/traits.json` | 1,008 | 全文(Bash) | 默认特质/物种/社会规则数据 | ~30 条特质、关系状态、`human` 物种；社会规则/地点偏好/遗传字段样例 | `gullible`、`attracted_to_men`、`human`（`definition_type: DefaultSpeciesDef`） |
| `plugins/default_character_names.py` | 16 | 全文(Bash) | 名字插件 | 加载 `character_names.tracery.json` | `load_plugin:12-16` |
| `plugins/default_settlement_names.py` | 16 | 全文(Bash) | 地名插件 | 加载 `settlement_names.tracery.json` | `load_plugin:12-16` |
| `plugins/data/character_names.tracery.json` | 16,368 | 检索（抽查头部） | 姓名语法 | 大量男女名列表；`#first_name::feminine#` 等规则 | 文件头部 `first_name::feminine` |
| `plugins/data/settlement_names.tracery.json` | 507 | 检索（抽查头部） | 地名语法 | 大量地名词表 | `settlement_name` |
| `plugins/__init__.py`、`components/__init__.py`、`defs/__init__.py`、`effects/__init__.py`、`preconditions/__init__.py`、`events/__init__.py`、`helpers/__init__.py` | 0 | 全文(ls/wc) | 包初始化 | 均为空文件，无隐式导入副作用 | — |

## 二、文档与配置

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点 | 关键锚点 |
|---|---:|---|---|---|---|
| `README.md` | 167 | 全文(Read) | 项目总览 | ①2026-04-07 归档声明；②特性声明与 3 条系统边界；③插件约定与“测试是最佳示例” | `README.md:11-12, 23-25, 32-51, 114-122, 144` |
| `CHANGELOG.md` | 381 | 分段(Read) | 版本演进 | ①2.0 推倒重写、移除 Goal system/网格地图/服务器/CLI/Routine/OperatingHours；②1.0 曾年步进；③2.3-2.5 增加友谊/敌对/出轨/继承与 Pydantic 管线 | `CHANGELOG.md:11, 110, 128-140, 192, 205-214` |
| `pyproject.toml` | 119 | 全文(Read) | 构建/依赖 | Python ≥3.8；esper/ordered-set/tracery3/polars 0.19/tabulate/PyYAML/tqdm/pydantic 2 | `pyproject.toml:5-54` |
| `docs/source/index.rst` | 74 | 全文(Bash) | 文档总览 | ①内容类型清单；②API 易变警告 | `index.rst:9-12, 34, 44-61` |
| `docs/source/life_events.rst` | 158 | 全文(Bash) | 人生事件教程 | 三考虑函数示例、角色绑定、dispatch 语义、不可触发事件用 instantiate 返回 None | `life_events.rst:6-8, 19-31` |
| `docs/source/location-preferences.rst` | 52 | 全文(Bash) | 地点偏好 | ①不建模位置；②最多 5 个（实际 4 个）；③为何砍掉日程（性能） | `location-preferences.rst:6, 42, 49-52` |
| `docs/source/ecs.rst` | 54 | 全文(Bash) | ECS 说明 | 自认 Python ECS 无缓存收益；系统组默认顺序 | `ecs.rst:12, 44-52` |
| `docs/source/design-tips.rst` | 58 | 全文(Bash) | 设计建议 | Component vs Trait 判据；何时新建 System | `design-tips.rst:5-58` |
| `docs/source/characters.rst` | 132 | 全文(Bash) | 角色文档 | 生命阶段/物种/默认属性/默认生成单身成人；含已过期字段（max_traits/n_traits/attributes mix） | `characters.rst:8, 12-24, 37, 45, 80-124, 132` |
| `docs/source/relationships.rst` | 100 | 全文(Bash) | 关系文档 | 有向关系、5 个关系属性、社会规则示例 | `relationships.rst:6-62` |
| `docs/source/traits.rst` | 141 | 全文(Bash) | 特质文档 | 特质可逆效果、冲突、遗传字段说明（未实现） | `traits.rst:6-21, 50-51` |
| `docs/source/effects-and-preconditions.rst` | 259 | 全文(Bash) | 效果/前置条件 | JSON/YAML/Python 三种写法；内置效果/前置条件列表与扩展 | `effects-and-preconditions.rst:9-43` |
| `docs/source/businesses.rst` | 223 | 全文(Bash) | 企业文档 | 企业字段、生成系统、岗位配比 | `businesses.rst:13-49` |
| `docs/source/skills.rst` | 232 | 全文(Bash) | 技能文档 | 技能 0–255，用作职业门槛/事件考虑 | `skills.rst:6-8` |
| `docs/source/settlements.rst` | 101 | 全文(Bash) | 聚落/地区文档 | 生成起点；地区字段（旧格式 `display_name`） | `settlements.rst:6-40` |
| `docs/source/residences.rst` | 65 | 全文(Bash) | 住宅文档 | 住宅单元决定人口上限 | `residences.rst:5-16` |
| `docs/source/plugins.rst` | 61 | 全文(Bash) | 插件文档 | `load_plugin(sim)` 约定与分享建议 | `plugins.rst:6-51` |

## 三、测试与示例（README 称“最佳示例在 tests”）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点 | 关键锚点 |
|---|---:|---|---|---|---|
| `tests/test_simulation.py` | 91 | 全文(Read) | 步进/初始化/导出 | 月步进断言；`sim.initialize()` 生成聚落；导出 JSON | `test_simulation_step:24-43`、`test_simulation_initialization:46-64` |
| `tests/test_relationship.py` | 115 | 全文(Read) | 关系/社会规则 | 关系创建幂等、有向；加/移除 `gullible` 后 reputation 变化 | `test_trait_with_social_rules:93-115` |
| `tests/test_location_preferences.py` | 66 | 全文(Read) | 地点偏好 | 基础分 0.5；`drinks_too_much` 对 bar 约 0.65 | `test_trait_with_location_preferences:29-66` |
| `tests/test_traits.py` | 133 | 全文(Read) | 特质 | 初始化/增删/可逆效果/冲突拒绝 | `test_add_remove_trait_effects:80-105`、`test_try_add_conflicting_trait:108-133` |
| `tests/test_stats.py` | 100 | 全文(Read) | 属性 | has/get/add/remove；health 默认存在 | `test_get_stat:37-58` |
| `tests/test_datetime.py` | 118 | 全文(Read) | 时间 | 复制、比较、`increment_month`、ISO 兼容 strptime | `test_increment_month:66-85`、`test_datetime_strptime_compat:112-118` |
| `tests/test_settlement.py` | 140 | 全文(Read) | 聚落/标签 | 4 地区生成；必需/可选标签过滤（注释承认只查数量） | `test_required_tags:40-87`、`test_optional_tags:91-140` |
| `tests/test_residence.py` | 39 | 全文(Read) | 住宅 | house=1 单元、large_apartment=10 单元 | `test_create_residence:19-38` |
| `tests/test_business.py` | 38 | 全文(Read) | 企业 | 创建企业含 owner_role 与 district | `test_create_business:19-37` |
| `tests/test_character.py` | 26 | 全文(Read) | 角色 | 停用 InitializeSettlementSystem 后创建角色 | `test_create_character:12-26` |
| `tests/test_loaders.py` | 125 | 全文(Read) | 加载器 | 各类 JSON 加载断言、Tracery 生成 | `test_load_names:104-114` |
| `tests/test_tag_selection.py` | 29 | 全文(Read) | 标签选择 | 必需标签与 `~animal` 可选标签 | `test_get_with_optional_tags:20-29` |
| `tests/data/*.json`（9 个） | 325 合计 | 全文(Bash) | 示例内容 | businesses 63、characters 18、districts 109、job_roles 61、residences 29、settlements 21、skills 10、traits 5、sample.tracery 9 | `districts.json`（urban/suburban 标签）、`job_roles.json`（SkillRequirement） |
| `samples/sample.py` | 117 | 全文(Read) | 端到端脚本 | CLI seed/years/output；加载 7 类 JSON + 4 个插件；按 `years*12` 步跑 | `samples/sample.py:52-111` |
| `notebooks/basic_simulation.ipynb` | 29 格 | 逐格(Read via python -I) | 教学演示 | 从零定义内容、100 年模拟、人口/年龄/关系可视化、个人史打印、事件统计、Polars SQL | 第 14/16/22/27-28 格 |
| `notebooks/batch_runner_example.ipynb` | 1 格（长脚本） | 逐格(Read via python -I) | 批跑示例 | `EventCountsMetric` + `BatchRunner` + `sample_plugin` | 第 0 格 |
| `notebooks/sample_plugin.py` | 30 | 全文(Read) | 插件示例 | `load_plugin(sim)` 加载 `tests/data` 全部定义 | `load_plugin:21-30` |

## 四、未读文件与原因

- `src/neighborly/plugins/data/character_names.tracery.json`（16,368 行）：纯姓名词表，只抽查头部规则名与数据形态，未逐行阅读；不影响机制结论。
- `docs/source/api/*.rst`（11 个自动生成 API 页）与 `docs/source/conf.py`：Sphinx 自动文档/配置模板，无独立设计信息，未逐行阅读。
- `docs/source/_static/*`（logo 图片）、`CITATION.bib`、`CODE_OF_CONDUCT.md`、`CONTRIBUTING.md`、`MANIFEST.in`、`.editorconfig`、`.gitignore`、`.readthedocs.yaml`、`docs/Makefile`、`docs/README.md`：工程元数据/图片，与模拟机制无关，未作为证据来源。
- `notebooks/batch_runner_example.ipynb` 后半：与 `data_analysis.py` 的 `BatchRunner/Metric` 定义重复，已读至核心用法。
- `tests/test_settlement.py` 等测试中的注释掉的调试代码：仅按上下文记录，不作为行为证据。
- `git` 历史：仓库为浅克隆，仅 1 条归档提交，无法读取历史提交或论文对应版本源码；论文仅通过 `README.md:27-30` 与 `CITATION.bib` 得知存在，未联网核对。
