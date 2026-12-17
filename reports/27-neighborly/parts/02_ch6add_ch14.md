### 6.7 核心数据结构字段表（类型 / 内存布局 / 容器选型）

下面两张表把最核心的运行时对象按“字段—类型—容器/布局—选型原因”列出，便于迁移时直接对照实现（字段均来自对应类的 `__slots__` 与构造函数）。

**表 A：`Character`（`components/character.py:66-165`）与 `Relationship`（`components/relationship.py:20-62`）**

| 对象.字段 | 类型 | 容器 / 内存布局 | 语义与选型说明 |
|---|---|---|---|
| `Character._first_name` / `_last_name` | `str` | `__slots__` 实例属性 | 姓名；setter 同步写 `gameobject.name = full_name`（`:100-115`） |
| `Character._age` | `float` | 实例属性 | 以“年”为单位的浮点年龄，每月 +1/12（`systems.py:577-580`） |
| `Character._sex` | `Sex(IntEnum)` | 实例属性 | `MALE/FEMALE/NOT_SPECIFIED`，用于生育与吸引规则 |
| `Character._life_stage` | `LifeStage(IntEnum)` | 实例属性 | 0..4 单调阶段，系统与事件做 `<`/`>=` 比较 |
| `Character.species` | `GameObject` | 引用（句柄） | 指向 TraitLibrary 中带 `Species` 组件的 GameObject；物种参数集中在一处，角色只持引用 |
| `Relationships._outgoing` | `dict[GameObject, GameObject]` | 哈希表，键为“目标角色”，值为关系 GameObject | 以角色句柄为键，O(1) 取“我→某人”的关系；`GameObject.__hash__` 即 `uid`（`ecs.py:595-596`） |
| `Relationships._incoming` | `dict[GameObject, GameObject]` | 哈希表 | 反向索引“谁→我”，便于遍历所有指向自己的关系 |
| `Relationship._owner` / `_target` | `GameObject` | 实例属性（两个引用） | 有向边；关系对象本身是独立实体，可挂 Stats/Traits/SocialRules 组件 |
| 关系上的 `Stats` | `dict[str, Stat]` | Python dict，键为 `reputation/romance/compatibility/romantic_compatibility/interaction_score` | 字符串键灵活、便于数据驱动；牺牲了属性名的编译期检查 |
| 关系上的 `Traits` | `OrderedSet[GameObject]` | 有序集合（`ordered-set` 库） | 同时需要“去重 + 稳定遍历顺序”（`spouse/dating/friend/enemy/...` 都是特质） |

**表 B：`Stat`（`components/stats.py:24-219`）与 `District`（`components/settlement.py:14-191`）**

| 对象.字段 | 类型 | 容器 / 内存布局 | 语义与选型说明 |
|---|---|---|---|
| `Stat._base_value` | `float` | 实例属性 | 基础值；setter 置脏 |
| `Stat._value` | `float` | 实例属性（缓存） | 懒重算结果；读取时若 `_is_dirty` 先 `recalculate_value()` |
| `Stat._modifiers` | `list[StatModifier]` | 列表，按 `order` 升序排序 | 修正器按类型优先级（FLAT 100 → PERCENT_ADD 200 → PERCENT_MULTIPLY 300）应用；`remove_modifiers_from_source(source)` 让特质/规则可整体撤销 |
| `Stat._is_dirty` | `bool` | 实例属性 | 脏标记，避免每次读都重算 |
| `Stat._min_value/_max_value/_is_bounded/_is_discrete` | `float/float/bool/bool` | 实例属性 | 边界与离散化控制；无界时 `normalized` 抛异常（`:203-209`） |
| `District._population` | `int` | 实例属性 | 由入住/搬出/出生/离场增量维护（`events/defaults.py:268, 298`），用于生成表的 `min_population/required_population` 过滤 |
| `District._residential_slots/_business_slots` | `int` | 实例属性 | 剩余槽位；`add/remove_residence/business` 自动增减（`:119-181`） |
| `District._businesses/_residences` | `list[GameObject]` | 列表 | 子对象引用集合；不强依赖父子层级但生成时同时 `add_child`（`systems.py:218, 350`） |
| `District._settlement` | `GameObject` | 引用 | 指向所属聚落，便于从地区回溯聚落名/人口 |

选型总评：全仓采用 Python 对象 + `__slots__` 的 AoS 风格（每个 GameObject 是对象，组件挂在 esper 的实体→类型字典上），没有 SoA、没有句柄代际/回收池、没有脏区批量查询；同步执行模型下不需要并发容器或锁。对自研项目而言，这套布局在“几千实体 × 数百年月步”的规模下足够简单，但若要做 WorldBox 级的数万人口 + 实时经济，需要换成更紧凑的 SoA 或列式存储（`[推断]`）。

### 6.8 关键常量与参数速查表

| 常量 / 参数 | 值 | 位置 | 作用与触发条件 |
|---|---|---|---|
| `MONTHS_PER_YEAR` | `12` | `datetime.py:12` | 唯一时间历：每月一 tick，一年 12 tick |
| `InitializationSystems` 自关闭 | 运行一次后 `set_active(False)` | `systems.py:87-90` | 首次 `step()`/`initialize()` 后不再运行 |
| 系统组执行顺序 | Init → DataCollection → Early → Update → Late | `simulation.py:151-155` | 顶层组依赖 `SystemGroup` 树顺序 |
| `SpawnNewResidentSystem.CHANCE_NEW_RESIDENT` | `0.5` | `systems.py:243` | 每个空置住宅单元每月 0.5 概率入住一名新居民 |
| 新居民生命阶段权重 | `(YOUNG_ADULT=5, ADULT=2, SENIOR=1)` | `systems.py:269-273` | 从生成表抽中角色定义后再次抽阶段 |
| `UpdateFrequentedLocationSystem.ideal_location_count` | `4` | `systems.py:500` | 角色常去地点上限（文档写 5，见第 12 章） |
| `UpdateFrequentedLocationSystem.location_score_threshold` | `0.4` | `systems.py:500` | 候选地点最低分，低于则不考虑 |
| 地点基础分 | `0.5`（计数从 1 起） | `components/location.py:207-208` | `score_location` 的算术平均起点 |
| `LifeEvent.base_probability` | `0.5` | `life_event.py:226` | 未覆写事件的基础概率，计入平均分母 |
| `LifeEventSystem.EVENT_PROBABILITY_THRESHOLD` | `0.5` | `systems.py:795` | 事件入选的最低概率；低于则本角色本月不可选该事件 |
| `PassiveReputationChange.CHANCE_OF_CHANGE` / `PassiveRomanceChange.CHANCE_OF_CHANGE` | `0.05` | `systems.py:624, 651` | 每月每条关系漂移概率基数；最终 `0.05*(1+max(1,interaction_score/10))` |
| 健康初始/衰减 | `health=1000`；`health_decay=1000/lifespan` | `defs/defaults.py:635-642` | 每月扣 `health_decay/12`，≤0 时 `DeathSystem` 触发死亡 |
| 怀孕时长 | `9` 个月 | `plugins/default_events.py:817-820` | `due_date.increment(months=9)`，到期由 `ChildBirthSystem` 生成婴儿 |
| 失业时长考虑 | `min(1.0, months_unemployed/6.0)` | `plugins/default_events.py:95, 263, 1006` | 失业满 6 个月达到 1.0 满分 |
| 退休后继者门槛 | `succession_score >= 0.6` | `plugins/default_events.py:901` | 业主退休时挑选 `PromotedToBusinessOwner` 候选 |
| 失业离场否决 | 配偶有工作 → 0；有工作 → 0 | `plugins/default_events.py:982-1024` | `DepartDueToUnemployment` 的两个否决项 |
| 朋友数量软上限 | `…/8.0` | `plugins/default_events.py:1056-1075` | 朋友越多，再交朋友考虑分越低 |
| 技能上限 | `(0, 255)` | `components/skills.py:101` | 技能 Stat 固定 bounds |
| 人类物种年龄 | 13 / 20 / 30 / 65 / 80 | `plugins/data/traits.json`（`human` 条目） | 各生命阶段阈值与寿命 |
| `Random` 种子 | `SimulationConfig.seed` | `config.py:34`、`simulation.py:113,125`、`tracery.py:24-29` | 全局 `random.seed` + 资源 `random.Random(seed)` + Tracery 独立 seed |
| 默认模拟时长 | `50` 年 = 600 tick | `samples/sample.py:55-56` | 示例 CLI 默认；`BatchRunner` 为 `12*years` 步 |

## 7. 架构范式与解耦机制

### 7.1 范式配比：ECS 骨架 + OOP 组件 + 数据驱动内容 + 插件 + 事件总线

- **ECS**：`ecs.py` 提供 `World/GameObject/Component/System`，`systems.py` 的 13 个系统通过 `world.get_components((A, B, Active))` 查询并修改组件（`systems.py:197-199, 249-253, 548-552, 802`）。这是真正的 ECS 内核，但用 Python 实现，性能上并未追求数据局部性（`docs/source/ecs.rst:12` 自述）。
- **OOP 组件**：组件类各自封装私有字段与属性、`to_dict()`、生命周期 `on_add/on_remove`（`ecs.py:605-652`）；业务操作被抽到 `helpers/*`（如 `add_trait/remove_trait/get_relationship/create_character`），文档明确要求用户通过 helpers 而非直接操作组件（`docs/source/traits.rst` 尾部、`docs/source/location-preferences.rst` 末段）。
- **数据驱动**：Pydantic 定义（`defs/base_types.py`）+ 定义编译器（`defs/definition_compiler.py`）+ 默认抽象工厂实现（`defs/defaults.py`）+ 加载器（`loaders.py`）+ 规则积木（`effects/`、`preconditions/`）。所有内容在 JSON/YAML 中用“顶层字典 `ID → 参数`”声明，并在初始化阶段被编译与实例化。
- **插件**：`plugins/*` 是普通 Python 模块，约定导出 `load_plugin(sim: Simulation)`（`docs/source/plugins.rst:6-25`、`README.md:114-116`）。它们通过 `load_traits` 等 loaders 或 `register_life_event_type` 注册内容，不改核心代码。
- **事件总线**：`EventManager`（`ecs.py:1102-1180`）只做“发布—订阅”；`LifeEvent` 是 `Event` 的业务子类，额外带时间戳、角色绑定、考虑函数与历史记录（`life_event.py:223-348`）。事件既承担“行为执行”也承担“叙事记录”。

没有依赖注入容器、没有反射式 Entity 模板/ prefab 系统（2.0 已移除 prefab）、没有脚本 VM（Lua/JS 等）；“数据驱动”的上限是 JSON 中的声明式字段 + `"type"` 字段映射到 Python 类。

### 7.2 如何避免“系统爆炸”

Neighborly 用四层机制把新玩法挡在“新增系统”之外：

1. **固定 13 个更新系统**，只覆盖“生成资源—老化健康—生育—社交—事件—被动数值—职业月效果—死亡”这些不可用数据表达的过程；新增人生行为几乎都写成 `LifeEvent` 子类，而不是新 System。文档 `docs/source/design-tips.rst` 也明确建议“只有需要每 tick 发生/检查的机制才新系统（例：健康衰减、怀孕用 component+system 实现）”。
2. **特质 = 可组合、可撤销的效果束**：数据作者在 `traits.json` 中写 `StatBuff/AddSocialRule/AddLocationPreference/IncreaseSkill` 即可改变角色属性、关系倾向、常去偏好与技能成长；`Trait.apply/remove` 保证可逆（`components/traits.py:87-107`）。文档 `design-tips.rst` 给出“需要状态用自定义 Component，并在其 `on_add` 里挂 Trait；需要灵活效果用 Trait”的判据。
3. **社会规则与地点偏好规则**把“对关系/地点的判断”从系统代码移到数据：`SocialRule.check_preconditions/apply/remove`（`relationship.py:267-291`）与 `LocationPreferenceRule.__call__`（`location.py:148-166`）；`AddSocialRule.apply` 会立刻对既有关系回溯应用，`remove` 时按 `source` 撤销（`effects/effects.py:216-225`）。
4. **扩展点**：`EffectLibrary.add_effect_type` / `PreconditionLibrary.add_precondition_type`（`libraries.py:191-193, 222-224`）、`EventConsiderations.add_consideration`（`life_event.py:400-419`）、`add_inspector_section_fn`（`inspection.py:602-626`）、`SystemManager.add_system(system, system_group=...)`（`ecs.py:902-938`）、`DataTables.create_table/add_data_row`（`data_collection.py:74-105`）、`register_life_event_type`（`loaders.py:229-233`）。

### 7.3 解耦的代价与坏味道（架构层）

- **字符串约定代替类型系统**：stat id（`"reputation"`、`"health"`…）、trait id、event/effect/precondition 的 `"type"` 类名全部是字符串；拼写错误往往在运行时才报错（`libraries.py:107-117` 会把 pydantic 错误包成 `RuntimeError`，而 `EffectLibrary.create_from_obj` 的 `KeyError` 则不包装，`libraries.py:226-235`）。
- **类型分发靠类名**：`add_definition_type` 默认以 `definition_type.__name__` 为键（`libraries.py:81-93`），`traits.json` 里 `"definition_type": "DefaultSpeciesDef"` 暴露了这种耦合；文档写的 `"species"` 别名实际未使用（见第 12 章）。
- **组件互相耦合抽象层**：`components/relationship.py` 直接 `import` `effects.base_types.Effect` 与 `preconditions.base_types.Precondition`（`relationship.py:13-14`）；虽然只是抽象接口，但让 `components` 不再是纯数据层。
- **系统顺序的隐式依赖**：没有声明式依赖图，顺序全靠 `simulation.py:148-225` 的注册次序与 `SystemGroup` 的稳定排序（`ecs.py:854-855`）；插件/用户新增系统挂到 `UpdateSystems` 时只能拿到 `priority=0`（`ecs.py:930` 未传 priority），无法插到组内指定位置，只能整体挂到其他阶段组或用空组做标记。
- **`SystemManager.add_system` 返回值/错误**：找不到目标组时抛 `SystemNotFoundError`（`ecs.py:938`）；`get_system` 用 DFS（`:940-967`）。

### 7.4 一项被低估的解耦：文本与数据分离

`LifeEvent.__str__`、`Trait/JobRole/Skill` 的 `display_name/description` 可以包含 Tracery 语法（`defs/defaults.py:73-81, 98-106`），`inspection` 用 `tabulate` 生成人物档案（`inspection.py:432-451`）；模拟逻辑不产生自然语言段落，只保存结构化事件 + 可读单句。这使得“叙事生成”可以完全外置：同一份事件史可供给不同模板/LLM 改写，符合涌现叙事研究把“故事筛选与呈现”与“模拟内核”分离的通常做法（`[归纳]`）。

## 8. 性能优化、并发与 GPU

### 8.1 并发与硬件利用：明确的单线程同步设计

- `ecs.py:6-7` 文件头直接声明：“This ECS implementation is not thread-safe. It assumes that everything happens sequentially on the same thread.” 全仓无 `threading`/`multiprocessing`/`asyncio`/`concurrent.futures` 的使用（以 `rg` 全仓检索 `src/` 未见）；`BatchRunner` 也是顺序 `for _ in range(n_instances)`（`data_analysis.py:111-120`）。
- 无 SIMD、无 GPU、无 C 扩展；唯一的外部加速是 Polars（Rust 实现）用于生成表过滤与导出后的分析查询（`systems.py:144-159, 315-329`；`data_analysis.py:558-634`）。
- 无空间索引/网格分区（因为没有位置）；无实体 LOD 或宏观聚合层；所谓“聚合”只是 `District.population` 这类计数器与导出时生成的表。

### 8.2 “低保真高速”的具体取舍清单（源码证据）

| 取舍 | 源码证据 | 性能收益 | 带来的叙事/模拟损失 |
|---|---|---|---|
| 月度步进而非小时/日/回合 | `SimDate` 只有月/年（`datetime.py:16-82`）；`simulation.py:511-514` | 每模拟年只需 12 tick；所有系统至多每月跑一次 | 没有一天内的作息、营业时段、偶遇时间 |
| 不建模精确位置，改用常去地点集合 | `README.md:51`、`docs/source/location-preferences.rst:6`、`components/location.py:1-7` | 省去寻路、碰撞、移动、场景图；社交只需集合交集/权重计数 | “谁此刻和谁在一起”被近似为概率；`MeetNewPeopleSystem` 只看共享地点 |
| 砍掉角色日程与地点营业时间 | `docs/source/location-preferences.rst:49-52`；`CHANGELOG.md:210-211`（Routine/OperatingHours 移除） | 作者实测“每角色都要查日程”拖慢运行，故删除 | 无法模拟夜班、周末、季节节律 |
| 每角色每月最多触发 1 个 LifeEvent | `systems.py:802-835`（对每个角色只抽一次） | 行为量 O(角色数) 而非 O(可做行为集合)，天然限流 | 想同时“搬家+换工作”只能靠事件级联；生活节奏慢（一年最多 12 个事件） |
| 事件概率“考虑项平均”而非效用规划 | `life_event.py:288-318` | 每个事件实例只需若干 O(1) 属性/关系查询，无搜索/规划 | 角色没有目标一致性，不能为长期目标攒资源 |
| 新居民只生成单身成年人 | `docs/source/characters.rst:8`；`systems.py:269-281` | 不需要生成整户家庭与初始关系图 | 家庭只能通过恋爱/生育逐步产生；开局聚落像“陌生人宿舍” |
| 被动关系变化用每月小概率抽样 | `systems.py:621-672` | 无需每 tick 对每条关系重算连续微分 | 关系演化依赖抽样，短时间尺度噪声大 |
| 离场不销毁，只去 `Active` | `events/defaults.py:47-50, 486-492` | 保留谱系/历史可回溯，查询可统一过滤 `Active` | 内存、关系对象、导出体积随时间线性增长（`[推断]`） |
| 用 Polars DataFrame 存生成表与导出分析 | `components/spawn_table.py:26-228`、`data_analysis.py:558-634` | 分析/查询快，导出即 SQL 表 | 模拟内修改是小开销的大炮打蚊子；单表几行也为 DataFrame |
| 状态懒重算（Stat dirty flag） | `components/stats.py:92-97, 169-201` | 避免 buff 叠加时反复重算 | 修正器排序在每次 `add_modifier` 时进行 |

### 8.3 事件系统的真实计算复杂度与热点

`LifeEventSystem.on_update` 每月对每个 `Active+Character` 做：遍历 `LifeEventLibrary` 中全部事件类型（默认 17 种），每个类型调用 `instantiate(subject)`（**即使主体显然不满足条件**，也只有类内部早退），对成功构造的实例计算 `get_probability()`（遍历全部考虑函数）。因此单月成本约为 `Σ_{c∈角色} Σ_{e∈事件类型} (cost(instantiate_e(c)) + cost(prob_e))`。其中 `instantiate` 的开销差异很大：

- `StartANewJob.instantiate`：`world.get_components((Business, OpenForBusiness, Active))` 全量查询 + `rng.shuffle` + 嵌套遍历每家企业的空岗（`plugins/default_events.py:179-198`）；
- `StartBusiness.instantiate`：全量查询 `PendingOpening` 企业（`:296-314`）；
- 关系类事件（`StartDating/GetMarried/BecomeFriends/...`）：遍历主体 `Relationships.outgoing`（`:427-443` 等），是 O(度数)；
- `GetMarried/GetPregnant/Retire/...`：对关系的 `get_relationships_with_traits` 是 O(度数) 过滤（`helpers/relationship.py:144-167`）；
- `TryFindOwnPlace`：`get_relationships_with_traits(subject, "parent", "live_together")`（`:1566-1568`）。

因此总复杂度大致为 `O(角色数 × 事件类型数 × (平均关系度数 + 活跃企业数))`（`[归纳]`）。缓存方面：`world.get_components(...)` 每次都构造返回列表（`ecs.py:1468-1535` 直接转发 esper，esper 按组件类型维护实体集合）；`get_relationship`/`get_stat` 走字典 O(1)；关系建立时新建一个 GameObject 并挂 4 个组件 + 5 个 Stat（`helpers/relationship.py:37-55`），长跑下关系图是增长最快的对象池。

### 8.4 内存增长与长跑风险

- 角色死亡/离场只是 `deactivate()`（`events/defaults.py:48-50, 490-491`），游戏对象、组件、关系对象、`PersonalEventHistory` 都保留。以每月一名新居民、每代 80 年（约 960 月）计算，若一生平均建立 10–20 条关系，单个聚落跑数百年即可产生数万至数十万个关系 GameObject（`[推断]`，无仓库基准）。README 宣称“数百年分钟级”也暗示规模有限（`[自述]`）。
- `GameObjectManager.destroy_gameobject` 后 `clear_dead_gameobjects` 的 `delete_entity` 分支条件为 `len(gameobject.get_components()) > 0`（`ecs.py:1326-1327`），而 `destroy_gameobject` 此前已移除全部组件（`:1320-1321`），所以该分支在正常销毁流程下不会执行，esper 内部实体条目不会被显式删除（`[归纳]`，未运行验证）。当前核心流程几乎不调用 `destroy()`（只有 `destroy_relationship` 在 helpers 中提供但未见调用），影响有限。
- `DefaultCharacterDef.initialize_traits` 在 `instantiate` 已添加 `Traits()` 后又 `add_component(Traits())` 一次（`defs/defaults.py:492, 576`），导致 `GameObject._component_types` 出现重复类型（`ecs.py:354-357`），且 `remove_component` 只会移除一次；属于低危坏味道。

### 8.5 可验证的数字与不可验证的数字

- 仓库内可验证的规模参数：源码 13,990 行；默认 17 个可触发事件；13 个更新系统；12 月历；示例 50 年 / notebook 100 年（`samples/sample.py:55-56`、`notebooks/basic_simulation.ipynb` 第 16 格）；`BatchRunner` 以 12*years 步跑 N 个实例（`data_analysis.py:108-120`）。
- 不可验证的宣传：`README.md:35` “minutes 内模拟数百年”没有基准脚本或 profiling 结果；仓库无 `benchmarks/`、无性能测试（`tests/` 共 12 个测试文件，均为功能测试）。因此本报告不将其当作性能结论，只记为 `[自述]`。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档：只有导出，没有读档与版本迁移

- `Simulation.to_json(indent=None)` 生成四段结构（`simulation.py:516-546`）：`seed`、`gameobjects`（`{str(uid): gameobject.to_dict()}`）、`events`（`GlobalEventHistory.to_dict()`）、`data_tables`（`DataTables.to_dict()`）。`GameObject.to_dict()` 输出 `id,name,active,parent,children,components`（`ecs.py:566-585`）。它**不是可完整复原的存档**：`Relationships` 组件虽序列化了 `outgoing/incoming` 映射（`components/relationship.py:238-242`），但组件不保存“创建它的定义/类型注册表/系统当前状态/随机数状态/事件监听器/模拟日期”，也没有任何 `load_json`/`from_dict` 反向入口。仓库中检索不到反序列化恢复游戏的代码（`[归纳]`，全仓仅 `to_dict/to_json` 导出方向）。
- 导出会遗漏部分状态：`LifeEvent.to_dict()` 不含 `_data`（`life_event.py:333-339`），因此 `LeaveJob.reason`、`ChangeResidenceEvent.is_owner`、`Death` 外的 `DepartSettlement.reason` 等都不在 JSON 中；`PersonalEventHistory.to_dict()` 只输出事件 ID 列表（`life_event.py:378-379`）；`Species`、`LocationPreferences`、`SocialRules`、`SpawnTable` 等组件的 `to_dict()` 返回 `{}` 或仅部分字段（如 `character.py:62-63`、`location.py:228-229`、`relationship.py:327-328`、`spawn_table.py:58-59`）。
- `DataTables` 是模拟期收集的时序表（`data_collection.py:49-127`），`to_dict()` 直接输出列→列表字典；可用于回放分析，但同样不可还原模拟。
- 确定性：`Simulation.__init__` 同一种子会 `random.seed(seed)`、创建 `random.Random(seed)` 资源、以 seed 构造 `Tracery`（`simulation.py:113, 125, 144`），所有模拟随机都从该资源取（`rg` 确认 `src/` 中除 `config.py:34` 默认种子外没有直接用全局 `random.*`）；但迭代顺序依赖 `dict` 插入序、`OrderedSet`、esper 实体遍历顺序，跨 Python 版本/pydantic/Polars 版本能否逐事件复现未做验证（`[推断]`）。

### 9.2 数据驱动格式：JSON/YAML → Pydantic → 编译 → 实例化

- 文件格式：`loaders.py` 中每个 `load_*` 都 `yaml.safe_load(open(file_path))`（如 `loaders.py:43-44, 89-90, 157-158, 202-203`），所以 JSON 与 YAML 都能读（JSON 是 YAML 1.2 子集）；`CHANGELOG.md:11, 46, 132` 记录了 YAML 在 2.0 被移除、2.4 又恢复的历史。
- 顶层结构统一是 `{id: {params...}}`，`add_definition_from_obj({"definition_id": id, **params})` 注入 ID（`loaders.py:48-51` 等）。`definition_type` 字段可覆盖默认定义类：`obj.get("definition_type", self.default_definition_type)`（`libraries.py:98-101`）——`traits.json` 的 `human` 用 `"definition_type": "DefaultSpeciesDef"` 让 `TraitLibrary` 按物种定义解析并额外挂 `Species` 组件（`defs/defaults.py:111-141`）。
- 校验与错误处理：`ContentDefinitionLibrary.add_definition_from_obj` 用 `definition_type.model_validate(obj)`，捕获 `pydantic.ValidationError` 与 `TypeError` 后抛 `RuntimeError` 并附带完整 JSON（`libraries.py:95-117`）；可读性好但会把错误推迟到加载时。
- 编译：`InstantiateTraitsSystem/InstantiateSkillsSystem/InstantiateJobRolesSystem` 以及 5 个 `Compile*DefsSystem` 在初始化阶段调用 `compile_definitions`（`systems.py:356-481`），展开 `extends/variants/tags`，然后清空旧定义、写回编译结果（如 `systems.py:363-372`）。`DefaultTraitDef.instantiate` 把 `effects` 数组通过 `EffectLibrary.create_from_obj` 转为对象列表，并创建 Trait GameObject 放入 `TraitLibrary.instances`（`defs/defaults.py:88-108`）。`DefaultJobRoleDef` 同理（`:740-766`）。
- 数据驱动可达到的粒度：JSON 能定义聚落→地区→生成表、角色出生属性/技能/特质、企业岗位配比、职业月效果、特质效果与社会规则、地点偏好规则、Tracery 名字语法；**不能**定义新的事件类型、新的数值公式或新的系统——`LifeEvent` 必须是 Python 类，考虑函数必须是可调用对象，这是“数据驱动”的边界。

### 9.3 标签选择与模板/变体的实际用法

- 标签查询 `get_with_tags`：必需标签全部满足才入选；可选标签（`~foo`）命中越多排序越高，取最高分组全部返回（`helpers/content_selection.py:28-57`）。在地区生成表构造中，`with_tags` 命中多个定义时只 `rng.choice(potential_defs)` 选一个加入生成表（`defs/defaults.py:209-227, 253-268, 296-316`），即标签是“二段随机：先选定义，再按 `spawn_frequency` 选实例”。
- 模板/变体：`ContentDefinition` 的 `is_template` 仅作为标记字段（编译器里只是确保其被 `model_dump` 设置，`definition_compiler.py:61-64`），并未提供“排除模板不实例化”的逻辑；`variants` 则生成 `父ID.变体名` 的新定义（`:94-118`）。[归纳] 目前更像“定义继承 + 变体展开 + 标签查询”的内容复用工具，而非完整的模板 DSL。

### 9.4 Mod / 插件机制与稳定性

- 插件 = 可导入 Python 模块/包，约定 `load_plugin(sim)`（`docs/source/plugins.rst:6-25`、`README.md:114-122`）；仓库自带的 4 个“插件”就是内置内容的组织方式（`plugins/default_events.py`、`default_traits.py`、`default_character_names.py`、`default_settlement_names.py`），`notebooks/sample_plugin.py` 是示例。
- 插件能做的事：调用 loaders 注入定义、`register_life_event_type` 注册事件类、`sim.world.resource_manager.get_resource(...).add_effect_type(...)` 注册新 Effect/Precondition、`EventConsiderations.add_consideration` 追加考虑项、`sim.world.system_manager.add_system(...)` 挂新系统。这相当于“代码级 mod”，没有沙箱、没有权限模型、没有插件版本/兼容性校验；README 提醒“下载第三方插件自行谨慎”（`README.md:118-120`）。
- API 稳定性：`docs/source/index.rst:34` 与 `README.md:29-30` 明确说不同次版本可能有破坏性改动、文档常滞后于代码；`CHANGELOG.md` 显示 1.0→2.0→2.5 多次破坏性重写。仓库已归档，不提供迁移工具（如定义 JSON 的旧字段自动升级）。

### 9.5 导出分析路径（事实上的“存档消费端”）

`data_analysis.create_sql_db(sim)` 是导出能力的延伸（`data_analysis.py:558-634`）：遍历所有 GameObject，按组件类型分别建表（`gameobjects` + `Character/Skills/Stats/Relationships/Traits/Occupation/Business/JobRole/Pregnant/Resident/District/Settlement/FrequentedLocations` 专用 builder，`component_table_fns` 见 `:586-601`）；把 `GlobalEventHistory` 展平为 `events(event_id,event_type,timestamp)` 与 `event_roles(event_id,role,gameobject)` 两张表（`:128-170`）；跳过 `CharacterSpawnTable/BusinessSpawnTable/ResidenceSpawnTable/Active/Relationships`（`:603-612`）；把 `DataTables` 的表并入；最后 `pl.SQLContext(all_tables)`。notebook 演示了 `SELECT * FROM Character LEFT JOIN gameobjects ... WHERE active=true ORDER BY age` 与 `SELECT * FROM events WHERE event_type='StartDating'`（`notebooks/basic_simulation.ipynb` 第 27-28 格）。这是 Neighborly 最接近“故事筛选/查询”的现成能力，但它是**事后 SQL 查询**，不含模式语言、相关性/重要性评分或叙事模板（详见第 11、14 章）。

## 10. 表现层与交互/网络

### 10.1 无渲染、无 UI、无网络

Neighborly 是纯库：`pyproject.toml:5-54` 没有渲染/网络依赖；`src/` 中无 OpenGL/SDL/pygame/tkinter/HTTP/socket 代码；`CHANGELOG.md:133-137` 记录 2.0.0 移除了 Grid 世界地图、服务器支持、CLI 与 prefab，`CHANGELOG.md:214` 也提到移除大部分 CLI 参数。因此“表现层”只有三种：日志、终端检查器、Notebook/DataFrame 可视化。没有多人同步、预测回滚、确定性网络协议。

### 10.2 日志与终端检查器

- 日志：`Simulation._init_logging` 根据 `SimulationConfig.logging`（`LoggingConfig(logging_enabled=True, log_level="INFO", log_file_path="./neighborly.log", log_to_terminal=True)`，`config.py:13-27`）配置 `logging.basicConfig(format="%(message)s", force=True)`；每条 LifeEvent 在 `dispatch` 时输出 `[YYYY-MM] 事件__str__()`（`life_event.py:329`、`simulation.py:465-484`）。因此一份模拟日志本身就是一部按时间排序的“聚落编年史”（`[归纳]`）。
- 检查器：`inspection.py` 维护 `_obj_inspector_sections` 有序列表（标题、聚落、地区、技能、特质、关系、住宅建筑、住宅单元、企业、职业、角色、属性表、特质表、技能表、常去者、常去地点、关系表、个人事件史，`inspection.py:579-599`），`inspect(sim, uid_or_obj)` 依次调用各段函数输出 `tabulate` 表格（`:646-675`）；`print_sim_status` 、`list_settlements/districts/businesses/characters/residences/job_roles/traits/skills` 提供总览（`:629-857`）；`add_inspector_section_fn(name, fn, after)` 允许插件在指定段后插入自定义区块（`:602-626`）。示例：个人事件史表把每个事件的 `(timestamp, str(event))` 打印出来（`:432-451`）；关系表列出每个出向关系的 `reputation/romance/compatibility/romantic_compatibility/interaction_score` 与特质（`:453-503`）。这是作者调试模拟与阅读“人物小传”的主要界面。

### 10.3 数据收集系统与批跑

- `DataTables` 资源提供 `create_table(name, columns)` / `add_data_row(name, dict)` / `get_data_frame(name)`（`data_collection.py:49-127`）；`DataCollectionSystems` 是专门给“每 tick 采样”系统留的顶层组（`:130-135`）。notebook 的 `TrackPopulationSystem` 在 `on_add` 里建 `population(guid, month, year, population)` 表，在 `on_update` 里每月写入聚落人口（`notebooks/basic_simulation.ipynb` 第 14 格，原文见仓库）。
- `BatchRunner(factory, n_instances, years)` 重复创建模拟、跑 `12*years` 步、对每个注册的 `Metric` 调用 `extract_data(sim)` 并 `add_table`，最后 `get_aggregate_data()`（`data_analysis.py:33-125`）。它是实验/参数扫描的入口，无并行、无进度持久化（除 `tqdm`）。

### 10.4 端到端调用链（输入/事件 → 状态变更 → 导出）

**链 A：从 JSON 内容到“恋爱—结婚”事件史并导出 JSON**

1. **加载输入**：`load_characters(sim, "characters.json")` → `yaml.safe_load` → `CharacterLibrary.add_definition_from_obj({"definition_id": "person", "species": "human", "sex": "Male"})` → pydantic 校验构造 `DefaultCharacterDef` 存入 `definitions`（`loaders.py:144-165`、`libraries.py:95-117`）。同理加载 districts/settlements/businesses/residences/job_roles/skills/traits（`samples/sample.py:69-85`）。
2. **初始化编译**：首个 `sim.step()` → `World.step` → `SystemManager.update_systems` → `InitializationSystems`（`ecs.py:1537-1540`、`simulation.py:151-155`）→ `InstantiateTraitsSystem` 编译特质定义并实例化 Trait/Species GameObject（`systems.py:356-372`）→ ... → `InitializeSettlementSystem` 调 `create_settlement` → `DefaultSettlementDef.instantiate` 生成聚落与地区（`systems.py:105-120`、`defs/defaults.py:335-377`）→ 地区的 `initialize_*_spawn_table` 把生成表写入组件（`defs/defaults.py:189-318`）。
3. **生成居民**：`SpawnNewResidentSystem`（`systems.py:245-291`，先于住宅建造系统注册）发现已有 `Vacant` 单元 → `create_character` → `DefaultCharacterDef.instantiate` 给新角色挂 `Character/Traits/Skills/Stats/FrequentedLocations/Relationships/LocationPreferences/SocialRules/PersonalEventHistory`（`defs/defaults.py:470-507`）→ `JoinSettlementEvent.dispatch()` → `ChangeResidenceEvent(...).dispatch()`（`events/defaults.py:225-318`：写入住宅 `owners/residents`、加 `Resident` 组件、移除 `Vacant`、给同住者加 `live_together`、`district.population += 1`）；同一月稍后 `SpawnResidentialBuildingsSystem`（`systems.py:196-237`）再按槽位与人口补建住宅，新住宅通常下个月才可能迎来居民。
4. **催化关系**：若干月后，`UpdateFrequentedLocationSystem` 按 `LocationPreferences` 补足常去地点（`systems.py:538-569`）；`MeetNewPeopleSystem` 让共享地点的两人建立双向 `Relationship`（`:848-889`）；`PassiveRomanceChange` 以 5%×(1+boost) 概率按 `romantic_compatibility` 抬升 `romance`（`:648-672`）。
5. **事件抽签与状态变更**：`LifeEventSystem.on_update`（`:798-835`）对角色构造 `FormCrush/StartDating/GetMarried` 实例；`get_probability()` 计算均值（`life_event.py:288-318`）；达到 0.5 阈值后加权抽中 `StartDating` → `dispatch()`（`life_event.py:320-331`）→ 先通知监听器 → 把事件写入双方 `PersonalEventHistory` 与 `GlobalEventHistory` 并打印日志 → `execute()` 给双向关系加 `dating` 特质（`plugins/default_events.py:352-357`，触发 `dating` 自带的 StatBuff：romance+10、reputation+15 等）；之后 `GetMarried.execute()` 移除 `dating`、加 `spouse`、调 `ChangeResidenceEvent` 让配偶搬入同一住宅并建立 `step_sibling/step_child` 关系（`:544-599`）。
6. **导出**：`sim.to_json()` → `World.gameobject_manager.gameobjects` 逐个 `to_dict()`（`ecs.py:566-585`）、`GlobalEventHistory.to_dict()`、`DataTables.to_dict()` → `json.dumps`（`simulation.py:516-546`）；或 `create_sql_db(sim)` 后执行 `SELECT * FROM events WHERE event_type='StartDating'`（`data_analysis.py:558-634`）。

**链 B：角色死亡 → 住宅清空 / 离场 / 失业（级联状态变更）**

1. `HealthDecaySystem.on_update` 每月对 `Active+Character` 扣 `health -= health_decay/12`（`systems.py:608-618`）。
2. 月末 `DeathSystem` 发现 `health <= 0` → `Death(character.gameobject).dispatch()`（`systems.py:678-681`；`events/defaults.py:37-105`）。
3. `Death.execute` 依次：清空常去地点 → `character.deactivate()`（移除 `Active`，`ecs.py:309-315`）→ 加 `deceased` 特质 → `deactivate_relationships`（所有出入关系失活）→ `ChangeResidenceEvent(new_residence=None)`（从住宅移除、`district.population -= 1`、若住宅无居民则加回 `Vacant`，`events/defaults.py:247-271`）→ 若该住宅再无业主，所有住户 `DepartSettlement(reason="death in family")`（`:56-61`）→ 把 `dating` 改为 `ex_partner`、`spouse` 改为 `ex_spouse` 并加 `widow`（`:70-87`）→ 若有 `Occupation`，派发 `LeaveJob(reason="died")`（`:90-96`）。
4. `LeaveJob.execute`：移除常去地点；若死者是业主，则 `set_owner(None)`、移除与员工的 boss/employee 关系、加 `Unemployed(timestamp=now)`、移除 `Occupation`；否则 `remove_employee` 并移除 boss/coworker 关系（`events/defaults.py:412-454`）。注意：**这条路径不会触发 `BusinessClosedEvent`**，业主死亡后企业仍保持 `OpenForBusiness` 且无主（`[归纳]`，与 `DepartSettlement` 中业主离开会关闭企业的逻辑 `:496-500` 不一致）。
5. 对照链 B'：业主退休且无合格接班人时，`Retire.execute` 派发 `LeaveJob` + `BusinessClosedEvent(subject, business, "owner retired")`（`plugins/default_events.py:921-927`）→ `BusinessClosedEvent.execute` 移除 `OpenForBusiness`、加 `ClosedForBusiness`、循环 `LaidOffFromJob` 每个员工、移除业主、`BusinessSpawnTable.decrement_count`、`District.remove_business`、`remove_all_frequenting_characters`、`business.deactivate()`（`events/defaults.py:636-671`）；每个 `LaidOffFromJob` 又移除员工、清理 boss/coworker 关系、加 `Unemployed`、移除 `Occupation`（`:559-586`）。
6. 导出：这些事件全部写入 `GlobalEventHistory` 与相关角色的 `PersonalEventHistory`（`EventRole(..., True)` 的那些）；死亡/离职/迁居文本可被 `inspection._get_personal_history_table` 还原为个人生平表（`inspection.py:432-451`）；`to_json()` 里死者对象仍在 `gameobjects` 中但 `active=false`（`ecs.py:566-583`）。

这两条链展示了 Neighborly 的全部“引擎回路”：**内容定义 → 初始化实例化 → 每月系统查询 → 事件规则抽签 → 组件状态变更与级联 → 事件史记录 → JSON/SQL/终端表格表现**；没有任何渲染/网络环节。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### 11.1 Must（强烈建议直接借鉴）

1. **“事件即行为”的概率考虑模型（带否决的算术平均）**
   - 为什么：用极少的代码同时得到“可行性过滤 + 倾向权重 + 可扩展内容”，天然支持数百个事件类而不需要为每个行为写系统；否决值让“绝不发生”与“不适用”可区分。
   - 落地要点：`Event{roles, timestamp, data}`；`instantiate(subject)` 负责找对象并返回候选实例或 None；`get_probability() = avg(base, {c | c>0}, 0 否决, <0 忽略)`；阈值过滤后按概率加权抽 1 个；`considerations` 由元类/装饰器自动收集并允许外部注册表追加。伪代码见 `life_event.py:288-318`、`systems.py:798-835`。
   - 来源：`life_event.py:172-220, 288-318, 320-331`、`systems.py:782-835`、`plugins/default_events.py:43-1918`。
   - 适配代价：低；注意把“每角色每月 1 事件”的节流改成可配置（按 LOD/人口密度分频）；给事件加冷却与互斥标签，避免离婚/恋爱类事件每月必中（见第 12 章）。
2. **有向关系图 + 关系上的属性/特质/规则**
   - 为什么：把“A 对 B 的看法”做成独立对象，使不对称关系、关系状态（dating/spouse/friend/enemy/boss/coworker）、关系修正（兼容性、互动分）天然可组合；也是家庭/恋爱/冲突/职场网络的统一底座。
   - 落地要点：`Relationship(owner,target)` 实体；角色组件持 `outgoing/incoming` 哈希索引；关系属性用 `base + modifiers` 的通用 Stat；关系状态用特质；用 `get_relationships_with_traits(subject, *traits)` 做 O(度数) 查询；关系建立时自动套用角色的出向/入向社会规则（`helpers/relationship.py:18-71, 144-167`）。
   - 来源：`components/relationship.py:20-328`、`helpers/relationship.py`、`docs/source/relationships.rst`。
   - 适配代价：中；WorldBox 级别的人口需要控制关系总量（只对已认识者建边、定期剪枝、用 ID 对而非对象引用）。
3. **特质 = 可逆效果束 + 数据驱动社会规则/地点偏好规则**
   - 为什么：把“性格/出身/状态/关系标签”的数值影响与行为倾向从硬编码里抽出，作者只写 JSON；`apply/remove` 可逆保证状态一致（测试可见 `tests/test_relationship.py:93-115`）。
   - 落地要点：`Effect` 四件套（StatBuff/IncreaseSkill/AddSocialRule/AddLocationPreference）与 `Precondition` 六件套；效果以 `source` 记录来源以支持撤销；特质冲突表；规则列表挂在角色/关系上并带否决语义。
   - 来源：`effects/effects.py:27-249`、`preconditions/defaults.py:15-177`、`components/traits.py:17-235`、`plugins/data/traits.json`。
   - 适配代价：低—中；需补齐“注册-校验-热重载”。
4. **内容定义编译器（extends/variants/tags）+ 标签选择**
   - 为什么：让内容作者复用基础模板、衍生变体、用标签做随机匹配（例如地区从 `urban/suburban` 标签里挑一个）；Pydantic 在加载期做结构校验并给出可读错误。
   - 落地要点：`ContentDefinition{definition_id, extends, variants, is_template, tags}`；递归合并父字段（`model_dump(exclude_unset=True)`）；变体生成 `父ID.变体名`；`get_with_tags` 支持必需标签与 `~可选` 标签。
   - 来源：`defs/base_types.py:35-47`、`defs/definition_compiler.py:26-118`、`helpers/content_selection.py:10-57`。
   - 适配代价：低。
5. **历史优先：全局事件史 + 个人事件史 + 结构化导出**
   - 为什么：涌现叙事的原料是“谁在何时对谁做了什么”；事件既记全局（供 sifting/分析）也记到事件角色身上（供角色小传/谱系），并与日志/检查器/JSON/SQL 一致消费。
   - 落地要点：事件有稳定递增 `event_id`、时间戳、`roles: [{name, entity}]`、可选 `data`；角色/企业挂 `PersonalEventHistory`；日志打印 `[date] __str__()`；导出时保留 `active` 标志而非删除对象，便于历史回放。
   - 来源：`life_event.py:37-156, 320-348, 351-473`、`data_analysis.py:128-170`。
   - 适配代价：低；务必把 `data` 也序列化（Neighborly 当前漏掉，见第 12 章）。
6. **“低保真社会模拟”的规模控制三件套：月/年 step、常去地点集合、生成表 + 槽位**
   - 为什么：这是“几分钟跑数百年”的核心；WorldBox 的宏观层（王国/家族史/人口曲线）可以复用同一思路做离屏推演，微观层再切高保真。
   - 落地要点：`SimDate` 用 `total_months` 做唯一时间序；把“位置”降级为“常去地点集合 + 权重规则”；聚落容量 = 地区槽位 × 住宅单元；生成表按人口阈值/实例上限过滤后加权抽样。
   - 来源：`datetime.py:16-82`、`components/location.py:19-229`、`systems.py:123-291, 483-569`、`components/spawn_table.py`。
   - 适配代价：中；自研若需要网格坐标，应把两者并存（网格管可视化/军队移动，抽象图管日常社交与历史推演）。

### 11.2 Should（建议借鉴，按需裁剪）

1. **系统分组 + 生命周期钩子**：`InitializationSystems/Early/DataCollection/Update/Late` 五阶段 + `on_add/on_start_running/should_run_system/on_update/on_stop_running`（`ecs.py:672-811`）。自研可简化为有序阶段 + 系统开关，但要显式声明组内依赖（Neighborly 靠注册顺序，脆弱）。
2. **外部考虑项注册表 `EventConsiderations`**：允许 DLC/模组给既有事件追加概率项而不改源码（`life_event.py:389-441`）；自研可扩展为“修正器插件”。
3. **继承与职场宏观循环**：业主退休→员工接班评分→无接班人则关店→裁员→失业→离场；企业/职位/人口/生成表之间的闭环（`plugins/default_events.py:829-931`、`events/defaults.py:609-676`）。自研可用于城镇/家族经济。
4. **关系漂移与相遇系统**：`PassiveReputationChange/PassiveRomanceChange` 的小概率增量 + `MeetNewPeopleSystem` 共享地点加权；便宜又能产生大量社会连接（`systems.py:621-672, 838-889`）。
5. **数据收集表 + 批跑器**：`DataTables` 的时序采样与 `BatchRunner/Metric` 的参数扫描，非常适合自研做平衡性实验与统计验证（`data_collection.py:49-135`、`data_analysis.py:33-125`）。
6. **可扩展检查器**：`add_inspector_section_fn` 让模组/调试插件注册表格段落（`inspection.py:579-626`）；对“世界历史可视化/编辑器”有直接参考价值。
7. **Polars/DataFrame 导出 + SQLContext**：把模拟结果当分析数据库（`data_analysis.py:558-634`）；自研可在导出层用 DuckDB/Polars，而不必在模拟内使用 DataFrame。

### 11.3 Nice（有余力再做）

- Tracery 名字/描述语法与 `name_factory` 推迟到实例化时求值（`tracery.py`、`defs/defaults.py:412-452`）。
- 插件以模块 + `load_plugin(sim)` 为约定（简单、语言原生、但无沙箱）。
- 事件 `__str__` 单句与 `inspection` 个人史表（最轻量的“可读传记”）。
- `Stat` 修正器排序与脏标记（通用且易测试）。

### 11.4 自研“社会模拟 + 涌现叙事”可复刻架构（综合）

按 Neighborly 的经验，一个可落地的分层是：

1. **内核层**：实体/组件/系统 + 资源 + 事件总线；固定少量系统（时间/生成/老化/健康/生育/社交/关系漂移/事件抽签/死亡）。时间用整数 `total_months` 的 `SimDate`。
2. **内容层**：Pydantic（或 JSON Schema）定义 + 编译器（extends/variants/tags）+ 抽象工厂实例化；JSON 只描述数据，Python 类描述行为规则；标签用于随机匹配与内容过滤。
3. **规则层**：特质（可逆效果束）+ 前置条件/效果小积木 + 社会规则 + 地点偏好规则；所有“数值倾向”集中到数据，避免系统膨胀。
4. **行为层**：`LifeEvent` 子类三件套 `instantiate/considerations/execute`；考虑函数返回正分/0 否决/负分忽略；概率=带否决均值；阈值 + 加权抽样 + 每角色每月至多 1 事件；外部注册表追加考虑项。
5. **历史层**：事件有 id/时间/角色绑定/数据；全局事件史 + 个人事件史；事件 `__str__`；导出 JSON + DataFrame/SQL。
6. **呈现层**：终端/面板检查器与日志（可替换为图形 UI）；Tracery 文本；所有叙事生成在模拟之外完成。
7. **研究工具层**：数据表采样系统 + 批跑器 + 指标聚合。

Neighborly 没有做的、而自研 WorldBox-like 必须补的：**故事筛选（Story Sifting）**（模式匹配/查询语言、时间窗口、角色关系约束、重要性/显著性排序、故事模板/语法、防重复与反事实）、**国有/文明/文化/宗教/经济等宏观系统**、**网格/空间与军团移动**、**存档读档与版本迁移**、**并行批跑与增量模拟**、**特质遗传与遗产系统**（Neighborly 只声明了字段/姓名继承，见第 12 章）。

## 12. 避坑、失败教训与未竟之处

### 12.1 文档与实现不一致（真实证据 + 触发条件）

| 问题 | 证据 | 触发条件 / 后果 |
|---|---|---|
| 文档说常去地点最多 **5** 个，代码默认 **4** | `docs/source/location-preferences.rst:42` vs `systems.py:500` | 按文档调参/写测试会错；实际每角色只保留 4 个常去地点 |
| 文档要求物种写 `"definition_type": "species"`，实际要写 `"DefaultSpeciesDef"` | `docs/source/characters.rst:37, 45` vs `defs/defaults.py:111`、`plugins/data/traits.json`、`simulation.py:137-139` | 照文档写 `species` 会 `KeyError`（`libraries.py:101` 在 `definition_types` 中查不到） |
| 文档描述角色字段 `max_traits/default_traits/default_skills/n_traits`，代码不存在；`create_character` 也没有 `n_traits` 参数 | `docs/source/characters.rst:80-124` vs `helpers/character.py:13-43`、`defs/base_types.py:467-516` | 按文档调用 `create_character(..., n_traits=8)` 会 `TypeError`；角色随机特质数量机制实际未实现（`initialize_traits` 只处理定义中的 `traits` 条目和 `options.traits`，`defs/defaults.py:572-609`） |
| 文档说生育婴儿“attributes are a mix of the parents” | `docs/source/characters.rst:132` vs `systems.py:698-704` | 当前只继承 `last_name`；特质遗传字段 `inheritance_chance_single/both` 虽在 `TraitDef` 声明（`defs/base_types.py:248-251`）并在 `traits.json` 配置，但全仓无读取代码，**特质遗传不生效** |
| 文档列出的 `CharacterDef` 字段（`default_traits` 等）与 Pydantic 模型不符 | 同上 vs `defs/base_types.py:467-493` | Pydantic 默认忽略多余字段或报错行为取决于配置（默认 `extra='ignore'`），旧 JSON 的字段会被静默丢弃 |

### 12.2 代码层面的未完成/潜在缺陷（阅读所得，未运行验证）

1. **职业要求被硬编码清空**：`DefaultJobRoleDef.instantiate` 中 `requirements=[]`（`defs/defaults.py:760`），不读取 `self.requirements`。触发条件：任何在 JSON 中写 `requirements`（如 `tests/data/job_roles.json` 的 `blacksmith` 需要 `blacksmithing ≥ 50`）的职业。后果：`JobRole.check_requirements` 恒真（`components/business.py:308-310`），技能门槛/晋升门槛不生效；同时 `periodic_stat_boosts/periodic_skill_boosts`（`defs/base_types.py:538-541`）也未被 `DefaultJobRoleDef` 读取。
2. **移除社会规则时误加规则**：`remove_social_rule()` 第一行调用的是 `SocialRules.add_rule(rule)` 而非 `remove_rule(rule)`（`helpers/relationship.py:206`，对照 `add_social_rule` 的 `:180`）。触发条件：通过 `remove_trait` 移除带有 `AddSocialRule` 效果的特质（如 `gullible`）时，`AddSocialRule.remove → remove_all_social_rules_from_source → remove_social_rule`（`effects/effects.py:224-225`、`helpers/relationship.py:224-239`）。后果：既有关系上的效果被撤销（所以 `tests/test_relationship.py:93-115` 能通过），但角色的 `SocialRules._rules` 仍残留一条规则，**之后新建的关系会再次套用该规则**（`helpers/relationship.py:57-69` 在 `add_relationship` 时遍历 `owner_social_rules`）。这是较隐蔽的逻辑漏洞。
3. **业主死亡后企业无主但继续营业**：`Death.execute` 对死者职业调用 `LeaveJob`（`events/defaults.py:90-96`），而 `LeaveJob.execute` 在业主分支只 `set_owner(None)` 并清关系/加 `Unemployed`，不派发 `BusinessClosedEvent`（`events/defaults.py:422-435`）；对照 `DepartSettlement` 会关闭企业（`:496-500`）。后果：企业仍带 `OpenForBusiness`、空出业主岗位但无人能通过 `StartBusiness` 接手（因为 `StartBusiness` 只找 `PendingOpening` 的企业），只能靠其他事件链（如退休/离开）间接关闭，形成“僵尸企业”。
4. **企业名称在默认路径被写成空串**：`DefaultBusinessDef.initialize_name` 在 `elif self.name:` 分支把 `options.name` 赋给企业名（`defs/defaults.py:821-822`），而不是 `self.name`；且 `name_factories` 为空字典（`:772`），若定义既无 `options.name` 也无 `self.name`，会走到 `self.name_factory`（默认 `"default"`）并 `KeyError`。触发条件：从 JSON 加载带 `"name"` 的企业定义（如 `tests/data/businesses.json`）时，名称被置空。
5. **`GameObject.get_component_in_child(ren)` 写法可疑**：`stack: list[GameObject] = list(*self.children)`（`ecs.py:506, 543`）。当子节点为 1 个时相当于 `list(child)`（GameObject 不可迭代 → `TypeError`），多于 1 个时 `list()` 只接受 1 个参数（`TypeError`），仅 0 个子节点时安全返回 `[]`。当前 `src/` 中无调用点（`rg` 只命中定义），属潜伏缺陷。
6. **`DefaultCharacterDef.initialize_traits` 重复添加 `Traits()` 组件**（`defs/defaults.py:492, 576`）：重置组件且让 `_component_types` 出现重复项；目前因为紧接着才填充特质所以无明显副作用，但 `destroy_gameobject` 反向移除组件时会重复尝试移除（`ecs.py:1320-1321`，第二次因 `has_component` 为假而返回 False，无害）。
7. **`options.life_stage is not ""` 用身份比较**（`defs/defaults.py:542`）：依赖 CPython 对空字符串的驻留行为；换实现/动态字符串可能误判。且 `CharacterGenOptions.age` 字段未被读取（`:533-570` 只读 `life_stage`），传入 `age=` 会被忽略。
8. **`clear_dead_gameobjects` 的 `delete_entity` 条件几乎恒假**：`destroy_gameobject` 已移除所有组件（`ecs.py:1319-1321`），随后 `clear_dead_gameobjects` 以 `len(gameobject.get_components()) > 0` 决定是否 `delete_entity`（`:1326-1327`），逻辑上应为“实体仍存在则删除”；后果是 esper 内部实体表残留空实体（ID 不复用，影响有限）。
9. **事件 `data` 未序列化**：`LifeEvent.to_dict()` 未包含 `_data`（`life_event.py:333-339`），导出 JSON 丢失 `reason`、`is_owner` 等；`inspection`/SQL 分析中只能看到事件类型与角色，看不到“因何退休/被裁/是否业主”。
10. **`LifeEvent.dispatch` 先通知监听器再执行与记录**（`life_event.py:320-331`）：监听器在 `execute()` 改变状态前触发，若监听器读取“事件造成后的状态”会读到旧值；同时事件日志在 `execute()` 前写入，若 `execute()` 抛异常，事件已入史但状态未变（无事务）。
11. **缺少冷却/互斥导致高频事件**：`GetDivorced` 与 `BreakUp` 的考虑项 `1 - romance.normalized` 与基率 0.5 平均后恒 ≥ 0.5（见 4.2），只要存在婚姻/恋爱关系就每月进入候选池，形成极高离婚/分手频率；`StartDating` 对“对方已有伴侣”只降到 0.05 权重但仍可被抽中（出轨）。`CHANGELOG.md:110` 也提到曾修复 “event considerations that cause over reproduction and unwanted polyamory”。
12. **Libraries 拼写/重复问题**：`ContentDefinitionLibrary.__init__` 里写的是 `_slots__ = (...)`（少一个下划线，`libraries.py:43-47`），导致该类没有 `__slots__`；`helpers` 中多个 `register_*_def` 连续调用两次 `add_definition(definition)`（`helpers/character.py:54-55`、`helpers/business.py:72-73`、`helpers/residence.py:42-43`、`helpers/settlement.py:110-111`），属于复制粘贴残留（同 id 第二次只是覆盖）。
13. **`load_tracery` 文档说是 JSON、实现用 `yaml.safe_load`**（`loaders.py:190-204`）：JSON 恰好是 YAML 子集所以可用，但若换成严格 JSON 或含 YAML 特性会混淆语义；同理所有 loaders 都接受 YAML。
14. **`LifeEventSystem` 遍历全部事件类型逐个 `instantiate`**（`systems.py:806-818`）：没有按主体标签/条件索引事件，也没有跳过 `base_probability == 0`（`:807-811` 的跳过逻辑被注释）。对新增事件类型零门槛，但事件类型一多就成为 O(角色×事件) 热点；且 `StartDating.instantiate` 对关系目标直接 `target.get_component(Character)`（`plugins/default_events.py:433`），若未来允许角色与企业/物品建立关系会抛 `ComponentNotFoundError`。
15. **多个考虑函数类型标注复制粘贴错误**（如 `StartANewJob.life_stage_consideration(event: GetMarried)`、`TryFindOwnPlace.boldness_consideration(event: StartANewJob)`，`plugins/default_events.py:116, 132, 702, 1536`）：不影响运行但是维护噪声，也说明该仓未做严格静态检查（`pyproject.toml` 仅配置 black/isort/pytest/pyright 的少量选项）。
16. **`StartANewJob` 的 retired 考虑项未生效的语义**：`retired_consideration` 返回 0.2（有 `retired` 特质）或 -1（无），这是合理设计；但 `life_stage_consideration` 对青年/成年给 0.9、老年 0.1、未成年 0.0。由于 `retired` 特质从未被移除，“退休后仍可再就业”，与 “retired” 语义冲突（`plugins/default_events.py:132-139`，`Retire.execute` `:886` 只加不移除）。
17. **文档陈旧**：`docs/source/index.rst:34`、`README.md:144` 自己承认文档滞后、测试是更可靠的示例；第 12.1 节列出多处实例。

### 12.3 “不要照抄”清单

- 不要照抄“每月必然触发”的离婚/分手公式（缺少冷却/门槛）；自研应给关系类事件加冷却、年龄/婚龄/子女数等抑制项与“先分居再离婚”的多阶段流程。
- 不要照抄“离场只 `deactivate` 不清理/不压缩”的做法做数万人口长跑；应为历史做冷存储或归档表，而非保留全部关系对象。
- 不要照抄“把 `requirements` 在默认工厂里写死为空”的半成品（迁移时务必确保门槛真正生效并加测试）。
- 不要照抄“字符串 type 类名反射 + 无 schema 版本”的内容管线；应加 `content_version` 与迁移/校验报告。
- 不要照抄 `SocialRules` 用 `source` 指针 + 手动回溯的撤销方式而不写回归测试；至少为 `remove_trait` 后“新建关系不再套用旧规则”补一条测试。
- 不要把“角色无目标/无需求”当作设计目标原样搬到 WorldBox-like：Neighborly 的叙事目标只需要事件流；游戏需要角色动机、资源与玩家交互，需另加需求/目标层（或采用 2.0 之前被删的 Goal system 思路重建）。
- 不要依赖 `yaml.safe_load` 同时吃 JSON/YAML 而不固定格式；也注意 YAML 1.1 的布尔/日期歧义。

## 13. 关键源码导读路径

1. `src/neighborly/ecs.py:1348-1540` — `World` 四个管理器、`step()` 的两步顺序（清理死亡实体 → 更新系统）；配合 `ecs.py:1102-1180`（同步事件总线）、`ecs.py:1323-1335`（延迟销毁）。
2. `src/neighborly/simulation.py:100-225` — 资源与系统注册全貌：默认库、事件类型、效果/前置条件、13 个更新系统的顺序；`simulation.py:511-546` 的 `step()`/`to_json()`。
3. `src/neighborly/systems.py:782-835` — `LifeEventSystem`：Neighborly 的“AI 主循环”，阈值 0.5 + 加权抽签；对照 `systems.py:572-681`（老化/健康/死亡）与 `systems.py:684-779`（出生与家庭关系生成）。
4. `src/neighborly/life_event.py:223-348` — `LifeEvent` 三件套 + `get_probability()` 否决/忽略/均值公式；`life_event.py:37-156` 的角色绑定；`life_event.py:351-473` 的个人/全局历史。
5. `src/neighborly/plugins/default_events.py:43-200`（求职）、`:211-335`（开业）、`:338-605`（约会/结婚）、`:607-743`（离婚/分手）、`:746-827`（怀孕）、`:829-931`（退休与继承/关店）、`:1037-1428`（友谊/敌对）、`:1586-1919`（继任、晋升、解雇与插件入口）。
6. `src/neighborly/events/defaults.py:37-105`（死亡级联）、`:225-318`（搬迁与 `live_together`/人口计数）、`:381-537`（离职与离开聚落）、`:609-676`（企业关闭与裁员）。
7. `src/neighborly/components/stats.py:24-219` — `Stat` 修正器公式与脏标记；`components/relationship.py:20-328`（有向关系图 + 社会规则）；`components/location.py:137-229`（地点偏好与带否决评分）。
8. `src/neighborly/defs/base_types.py:35-629` — 所有内容定义字段与校验（重点 `:229-276` 特质、`:467-516` 角色、`:519-566` 职业）；`defs/defaults.py:455-734` 角色生成、属性/技能随机与年龄；`:737-826` 职业/企业工厂。
9. `src/neighborly/defs/definition_compiler.py:26-118` — `extends/variants/tags` 编译；`helpers/content_selection.py:10-57` 的必需/可选标签选择。
10. `src/neighborly/plugins/data/traits.json` — 数据驱动社会规则与关系的完整样例（`gullible` 的 `AddSocialRule`、`attracted_to_men` 的 `TargetIsSex`、`family/child/spouse` 的数值、`human` 物种）。
11. `src/neighborly/helpers/relationship.py:18-71` — 关系创建时套用双方社会规则；`:144-167` 按特质查关系；`:170-239` 规则增删（含 `:206` 的缺陷）。
12. `src/neighborly/datetime.py:16-125` — 月历与比较；`components/character.py:15-193` 生命阶段/物种/怀孕。
13. `src/neighborly/data_analysis.py:128-170`（事件→表）、`:558-634`（`create_sql_db` 全流程）；`data_collection.py:49-135`。
14. `src/neighborly/inspection.py:432-503`（个人事件史与关系表）、`:579-675`（可扩展检查器）；`samples/sample.py:52-111` 端到端脚本；`notebooks/basic_simulation.ipynb` 的 100 年运行、事件统计与 SQL 查询示例。
15. `src/neighborly/loaders.py:31-233`、`libraries.py:40-118, 176-235, 286-302` — 数据加载、校验错误包装与库/类型注册。
16. `docs/source/location-preferences.rst:42-52`、`docs/source/ecs.rst:12`、`CHANGELOG.md:126-138, 205-214` — 作者对“为何砍掉日程/网格/目标系统”的自述，是评估取舍的第一手材料。

## 14. 局限与未验证项

- **“故事筛选缺失”的源码证据**：`GlobalEventHistory` 仅提供 `append/to_dict/__iter__/__getitem__`（`src/neighborly/life_event.py:444-473`），`PersonalEventHistory` 仅保序列表与 id 导出（`life_event.py:351-386`）；全仓检索 `sift/story/importance/query/filter` 未命中任何筛选/评分/模式模块；最接近查询能力的是 `data_analysis.py:128-170`（把事件展平为 `events/event_roles` 两表）与 `inspection.py:432-451`（打印个人事件表），notebook 也仅示范 SQL `SELECT * FROM events WHERE event_type='StartDating'`（`notebooks/basic_simulation.ipynb` 第 28 格）。
- **传播与性能自述的证据边界**：README 的“hundreds of years … within minutes”（`README.md:35`）没有对应基准脚本；仓库内可核对的只有 `samples/sample.py:55-56` 默认 50 年与 `data_analysis.py:114` 的 `12*years` 步循环。
- **文档漂移的证据**：`docs/source/index.rst:34` 与 `README.md:144` 自认接口易变、文档常滞后；具体不一致见 12.1 节（如 `docs/source/location-preferences.rst:42` vs `systems.py:500`）。
- **研究方法**：全程静态阅读（约 32 个核心源文件全文/分段，其余模块按需检索），未安装依赖、未运行任何测试或模拟、未做性能测量；因此所有性能与数值结论除原代码常量外均为 `[推断]`/`[归纳]`。仓库为浅克隆（仅 1 个归档提交），无法查看历史提交与论文版本实现对照。
- **故事筛选（Story Sifting）能力**：按本次研究重点检索 `sift/story/narrative/importance/query/filter`，Neighborly 2.5.0 **没有实现 Story Sifting 模块**：没有故事查询语言、模式/过滤器 DSL、时间窗口、实体关系约束求解、重要性/显著性评分或故事语法模板。它只提供“原料 + 朴素查询”：`GlobalEventHistory`/`PersonalEventHistory` 保存带 `event_id/timestamp/roles` 的结构化事件；`inspection._get_personal_history_table` 输出个人事件表；`data_analysis.create_sql_db` 把事件展开成 `events/event_roles` 两张表供 Polars SQL 查询（例如按 `event_type`、按角色 UID、按时间过滤）。README 提到受 *Talk of the Town*（其核心是 story sifting）启发，但本仓库未包含该层；若自研需要，应在第 11 节的历史层之上自建“事件模式匹配 + 角色绑定一致性 + 时间距离/因果链 + 显著性评分 + 模板化/LLM 化叙事”模块。
- **文档与代码不一致处**已列入第 12.1 节；此外 `docs/source/characters.rst`、`businesses.rst`、`skills.rst` 中仍有大量 v1/早期 v2 字段名（如 `spawn_frequency` 文档描述为角色字段、`definition_id` 条目写法等），阅读时以 `defs/base_types.py` 与 `tests/data/*.json` 为准。
- **未覆盖/未深入的文件**：`src/neighborly/plugins/data/*.tracery.json`（大名单，未逐条检查内容）、`docs/source/api/*.rst`（Sphinx 自动 API 页）、`notebooks/batch_runner_example.ipynb` 后半（已确认其为 `BatchRunner/Metric` 用法示例）、`tests/test_*` 除关键用例外未逐行审计、`src/neighborly/inspection.py:1-430` 的表格格式函数仅按需阅读。
- **无法验证的说法**：README 的“数百年分钟级”性能、`CHANGELOG.md` 中各版本“已修复”的真实效果、缺陷条目（如 `remove_social_rule` 残留规则、业主死亡后企业无主、企业名称为空、`delete_entity` 条件）均为源码推理，尚未通过运行用例确认。
- **依赖版本风险**：`polars==0.19.*`、`esper==2.*`、`pydantic==2.*`、`tracery3==1.*` 均为较旧/特定版本锁定；`DataFrame.filter(pl.col(...))`、`SQLContext` 等 API 在新版本可能变化；`GameObject._component_types` 的顺序/重复假设依赖 esper 2.x 行为（`ecs.py:317-339`）。
- **总体评价**：Neighborly 是一个“内容驱动 + 事件概率 + 关系图”的低保真社会模拟示范，非常适合作为自研 WorldBox-like 宏观社会层（家族、职业、关系、聚落史、事件日志）的设计与代码参照；但其“目标/需求/日程/空间/经济/国家/故事筛选/存档恢复”均缺失或未接线，且处于归档无人维护状态，迁移时应视为**架构范例与半成品素材库**，而非可直接依赖的运行时组件。
