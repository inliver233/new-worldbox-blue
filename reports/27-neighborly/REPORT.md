# 27-neighborly 深度调研报告：Neighborly

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Neighborly（`https://github.com/ShiJbey/neighborly`） / `repos/27-neighborly`
- commit：`1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3`，提交时间 `2026-04-07T17:21:49-04:00`（`git log` 仅 1 条记录，浅克隆；提交说明为 “Merge pull request #46 from ShiJbey/archival”，即归档提交）
- 版本与许可证：`src/neighborly/__version__.py:7` 定义 `VERSION = "2.5.0"`；`LICENSE` 为 MIT；`pyproject.toml:5-54` 声明 `requires-python >=3.8`，核心依赖 `esper==2.*`、`ordered-set==4.*`、`tracery3==1.*`、`polars==0.19.*`、`tabulate==0.9.*`、`PyYAML==6.0.*`、`tqdm==4.*`、`pydantic==2.*`
- 维护状态：README 顶部直接标注 “This project is no longer maintained or supported. It serves as an archive of my PhD research. (April 7, 2026)”（`README.md:11-12`）；`CHANGELOG.md` 最后一条版本为 `[2.5.0] - 2024-03-24`。因此属于**作者主动归档的学术原型**，而非持续维护的框架。README 同时警告“当前结构与论文描述版本差异很大”（`README.md:29-30`），`CHANGELOG.md` 的 1.0→2.0 记录也印证了多次推倒重写。
- 规模：仓库共 125 个非 `.git` 文件；其中 `.py` 68 个、`.rst` 23 个、`.json` 14 个、`.md` 5 个、`.ipynb` 2 个。`src/` 下 Python 源码 13,990 行，`tests/` 1,020 行，`docs/source` 的 rst 2,171 行；14 个 JSON 文件合计约 362 KB（其中大头是 `plugins/data/character_names.tracery.json` 等姓名表，非逻辑代码）。`src/neighborly` 下约 10 个子目录：`components/`、`defs/`、`effects/`、`events/`、`helpers/`、`plugins/`、`preconditions/`。
- 一句话定位：一个用 Python 写的、基于 ECS 的**单聚落、低拟真（low-fidelity）、月度步进的智能体社会模拟框架**，面向“涌现叙事（emergent narrative）”研究：它模拟定居点居民的特征、属性、关系、职业与“人生事件”，把数代人的事件历史导出为 JSON / Polars 数据表，供外部做分析或内容生产（`README.md:23-25`、`src/neighborly/__init__.py:1-8`、`docs/source/index.rst:9-12`）。

> 说明：本报告中“README 自述”均标 `[自述]`，代码阅读得出的推断标 `[归纳]` 或 `[推断]`；本次调研为纯静态阅读，未运行仓库代码、未安装依赖、未实测性能。

## 1. 项目定位与架构总览

### 1.1 设计目标与明确取舍

Neighborly 的自我定位是“研究型社会模拟工具”，而不是游戏引擎：README 与文档反复强调其灵感来自 *Talk of the Town* 以及《Caves of Qud》《Dwarf Fortress》《Crusader Kings》《RimWorld》《WorldBox》等商业世界模拟游戏（`README.md:23-25`、`docs/source/index.rst:12`），设计目标集中在三件事：

1. **可定制的内容编写（data-driven authoring）**：聚落、地区、职业、简历、角色、特质、技能、住宅、人生事件都可以用 JSON/YAML 定义并通过插件模块加载（`README.md:32-45`、`docs/source/plugins.rst`、`src/neighborly/loaders.py:31-233`）。
2. **低拟真、快速跑数百年**：以“月”为最小时间步，不建网格地图、不建模精确位置、不做逐小时作息表；README 自述可在数分钟内模拟数百年历史（`README.md:35`，`[自述]`，未见基准数据）；`docs/source/location-preferences.rst:49-52` 直接记录了“角色按日程在离散地点间移动会拖慢运行速度，因此出于性能原因从模拟中砍掉”。
3. **历史优先（history-first）**：人生事件既写入全局事件史 `GlobalEventHistory`，也写入涉及角色/企业的个人事件史 `PersonalEventHistory`，并提供导出、检查器与 Polars SQL 分析（`src/neighborly/life_event.py:1-8, 320-339, 444-473`、`src/neighborly/data_analysis.py:558-634`）。

明确声明的系统边界（`README.md:47-51`）：只模拟单个聚落；角色同时只能有一份职业；不建模实体的精确位置。此外 `CHANGELOG.md` 2.0.0 条目说明作者删除了 1.x 的“目标系统（Goal system）”“网格世界地图”“服务器支持”“命令行界面”“实体 prefab”“YAML 编写（后于 2.4 又恢复）”，改以“内容编写接口优先”重写。

### 1.2 顶层模块图

```
                        ┌────────────────────────────┐
     用户脚本/Notebook ─▶│ simulation.Simulation       │  config.SimulationConfig / LoggingConfig
                        │  _init_resources            │
                        │  _init_systems/_init_effects│
                        │  _init_preconditions/traits │
                        │  initialize() / step()      │
                        │  to_json()                  │
                        └──────────────┬─────────────┘
                                       │ 持有 1 个
                 ┌─────────────────────▼──────────────────────┐
                 │ ecs.World                                   │
                 │  GameObjectManager(esper.World + 父子层级)  │
                 │  SystemManager(SystemGroup 树, 优先级排序)  │
                 │  ResourceManager(类型→共享资源)             │
                 │  EventManager(类型→监听器, 同步派发)        │
                 └───┬───────────┬────────────┬───────────────┘
                     │           │            │ Resources
        ┌────────────▼─┐  ┌──────▼──────┐  ┌──▼────────────────────────────┐
        │ systems.py   │  │ life_event  │  │ libraries.py                  │
        │ 13 个内置系统│  │ LifeEvent / │  │  Skill/Trait/JobRole/Business │
        │ + 4 个阶段组 │  │ Personal/   │  │  /Character/Settlement/...    │
        └──────┬───────┘  │ Global 历史 │  │  EffectLibrary/Precondition   │
               │          │ EventConsid.│  │  LifeEventLibrary / DataTables│
               │          └──────┬──────┘  │  SimDate / Random / Tracery   │
               ▼                 ▼         └──┬────────────────────────────┘
        ┌─────────────────────────────────┐   │
        │ components/*  (纯数据组件)      │   │ defs/*  (Pydantic 内容定义+编译器)
        │ helpers/*     (读写辅助函数)    │◀──┘ effects/* preconditions/* (规则积木)
        │ plugins/*     (默认内容与事件)  │
        └─────────────────────────────────┘
        data_collection.py / data_analysis.py / inspection.py (导出、批跑、SQL、终端检查)
```

### 1.3 目录职责表

| 目录 / 文件 | 职责 | 关键符号 |
|---|---|---|
| `src/neighborly/ecs.py`（1,540 行） | 自研 ECS：World、GameObject、Component、System/SystemGroup/SystemManager、ResourceManager、EventManager、GameObjectManager | `World:1348`、`GameObject:210`、`SystemGroup:814`、`GameObjectManager:1183` |
| `src/neighborly/simulation.py` | 组装资源与系统、初始化默认特质、`step()`、`to_json()` | `Simulation:90`、`_init_resources:122`、`_init_systems:148`、`step:511`、`to_json:516` |
| `src/neighborly/systems.py` | 全部内置系统（生成、年龄、健康、出生、社交、人生事件、死亡、被动数值变化） | `LifeEventSystem:782`、`AgingSystem:572`、`ChildBirthSystem:684`、`DeathSystem:675` |
| `src/neighborly/life_event.py` | 人生事件基类、角色绑定、考虑因素、个人/全局事件史 | `LifeEvent:223`、`EventRole:38`、`get_probability:288`、`GlobalEventHistory:444` |
| `src/neighborly/components/` | 10 个组件模块（角色、关系、职业/企业、地区/聚落、住宅、位置偏好、技能、属性、特质、生成表） | `Character:66`、`Relationship:20`、`Business:83`、`Stat:24` |
| `src/neighborly/defs/` | Pydantic 内容定义抽象基类、默认实现（抽象工厂）、定义编译器（继承/变体/标签） | `ContentDefinition:35`、`DefaultCharacterDef:455`、`compile_definitions:26` |
| `src/neighborly/libraries.py` | 定义库与实例库（按类型 ID 查找）、效果/前置条件/事件类型注册 | `ContentDefinitionLibrary:40`、`LifeEventLibrary:286` |
| `src/neighborly/loaders.py` | 从 JSON/YAML 导入各类定义、Tracery 语法，注册 LifeEvent 类型 | `load_traits:168`、`load_characters:144`、`register_life_event_type:229` |
| `src/neighborly/effects/`、`preconditions/` | 数据可配置的“效果”与“前置条件”积木 | `StatBuff:27`、`AddSocialRule:180`、`HasTrait:15`、`SkillRequirement:65` |
| `src/neighborly/helpers/` | 对组件的读写封装（建角色/企业/住宅/聚落、关系、特质、位置、技能、属性、标签选择） | `create_character:13`、`add_relationship:18`、`get_with_tags:10` |
| `src/neighborly/plugins/` | 内置默认内容：默认事件（1,919 行）、默认特质（JSON）、默认姓名 Tracery 语法 | `default_events.py:43-1918`、`data/traits.json` |
| `src/neighborly/events/defaults.py` | 内建“结构性”事件（死亡、搬迁、出生、入职/离职、离开聚落、企业关闭、年龄阶段） | `Death:37`、`ChangeResidenceEvent:225`、`BusinessClosedEvent:609` |
| `src/neighborly/datetime.py` | 12 月历、单月递增、算术/比较 | `SimDate:16`、`increment_month:68`、`increment:77` |
| `src/neighborly/data_collection.py`、`data_analysis.py` | 模拟内数据表；批跑器、跨运行指标、导出为 Polars SQL 上下文 | `DataTables:49`、`BatchRunner:69`、`create_sql_db:558` |
| `src/neighborly/inspection.py` | 终端表格检查器：角色/关系/属性/技能/个人事件史；可扩展段落 | `inspect:646`、`_get_personal_history_table:432`、`add_inspector_section_fn:602` |
| `src/neighborly/tracery.py` | 封装 Tracery 语法生成名字/描述 | `Tracery:16` |
| `docs/`、`tests/`、`notebooks/`、`samples/` | 设计说明（部分已与代码脱节）、测试示例（README 自称“最佳示例在 tests”）与 Jupyter 演示 | `docs/source/location-preferences.rst:49-52`、`notebooks/basic_simulation.ipynb` |

### 1.4 依赖方向与分层边界

依赖是单向的：`simulation` → `systems`/`life_event` → `helpers`/`components`/`libraries`/`defs` → `ecs`。`components` 只依赖 `ecs`（以及为 `SocialRule`/`LocationPreferenceRule` 引入了 `effects.base_types.Effect` 与 `preconditions.base_types.Precondition` 的抽象接口），`effects`/`preconditions` 的具体实现反依赖于 `libraries` 做反序列化（`effects/effects.py:162-177, 227-249`）。`plugins` 位于最外层，仅通过 `loaders`/`helpers`/`defs` 的公开函数向 `Simulation` 注入内容，不修改核心代码；`events/defaults.py` 被 `systems.py` 与 `plugins/default_events.py` 引用，属于内建事件层。

边界并非完全干净：`components/relationship.py`、`components/location.py` 为了让“数据规则可配置”，直接持有 `Precondition`/`Effect` 抽象类型列表（`relationship.py:254-266`、`location.py:137-166`）；`data_analysis.py` 直接穿透到 `GameObject` 的 `to_dict()` 与各组件字段做表结构映射。这种“核心数据 + 数据驱动规则对象”的混合，是 Neighborly 的主要辨识度，也带来第二章所述的“规则依赖运行时库”的耦合。

### 1.5 一次典型运行的控制流

以 `samples/sample.py:56-111` 为例：

1. `Simulation(SimulationConfig(seed=..., settlement="basic_settlement"))`：构造 `World`，写入共享资源（`SimulationConfig`、`random.Random(seed)`、`SimDate`、`DataTables`、各 `*Library`、`Tracery`、`GlobalEventHistory`、`EventConsiderations`），注册 13 个内置更新系统与 9 个初始化系统，注册 4 个 Effect、6 个 Precondition 和一批内建关系/状态特质（`simulation.py:100-463`）。
2. 调用 `load_*` 系列把 `tests/data/*.json` 中的定义塞进各 `ContentDefinitionLibrary`（尚未编译、尚未实例化）。
3. 调用各 `plugin.load_plugin(sim)`：`default_events` 注册 17 个 LifeEvent 子类；`default_traits` 加载 `plugins/data/traits.json`（含 `human` 物种定义）；`default_character_names` / `default_settlement_names` 加载 Tracery 语法。
4. 调用 `sim.initialize()` 或直接进入 `for _ in range(years*12): sim.step()`：首个 `step` 会先跑 `InitializationSystems`——编译各定义（继承/变体），实例化特质/技能/职业为 `GameObject` 放入对应 Library，生成聚落→地区→生成表；随后 `UpdateSystems` 逐月推进；每次 `step` 结束 `SimDate` 月份 +1（`simulation.py:511-514`）。
5. 结束时 `sim.to_json()` 导出种子、所有 GameObject 及其组件字典、全局事件史、`DataTables`；或 `data_analysis.create_sql_db(sim)` 建 Polars SQL 上下文做后处理查询；或 `inspection.inspect(sim, uid)` 在终端查看个体档案（`notebooks/basic_simulation.ipynb` 第 27-28 格、`inspection.py:646-675`）。

### 1.6 全模块覆盖表

下表覆盖项目每一个顶层目录/模块（源码、文档、测试、示例），给出职责、关键文件、是否精读、核心机制与可借鉴点，作为“没有遗漏大型模块”的清单。

| 模块 / 路径 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `ecs.py` | 自研 ECS 内核 | `ecs.py`（1,540 行） | 全文 Read | esper 实体 + GameObject 门面 + 父子层级 + SystemGroup 优先级 + 资源表 + 同步事件总线 + 延迟销毁 | 小组件化与“系统分组 + 生命周期钩子”的轻量实现 |
| `simulation.py` | 装配与门面 | `simulation.py`（546 行） | 全文 Read | 资源/系统/效果/前置条件/特质注册，`step()`、`to_json()` | “一个 Simulation 类组装全部默认内容”的启动范式 |
| `systems.py` | 内置模拟系统 | `systems.py`（906 行） | 全文 Read | 生成、常去地点、老化、健康衰减、出生、相遇、人生事件、被动漂移、职业月效果、死亡 | 低拟真系统的固定最小集合；概率+日期差分频 |
| `life_event.py` | 人生事件内核与历史 | `life_event.py`（473 行） | 全文 Read | `EventRole`、`LifeEventMeta`、考虑项均值/否决、个人与全局事件史、外部考虑项注册 | “事件即行为 + 历史即原料”的核心抽象 |
| `datetime.py` | 模拟时间 | `datetime.py`（125 行） | 全文 Read | 12 月历、`total_months`、比较与复制 | 极简整数月历，天然可序列化/可比较 |
| `config.py` | 配置 | `config.py`（43 行） | 全文 Read | `SimulationConfig(seed, logging, settlement)`、`LoggingConfig` | 声明式启动配置 + attrs 默认工厂 |
| `libraries.py` | 内容库与类型注册 | `libraries.py`（302 行） | 全文 Read | `ContentDefinitionLibrary`、技能/特质/职业实例库、Effect/Precondition/LifeEvent 类型表 | 数据定义与运行时实例分库管理、按 ID O(1) 查找 |
| `loaders.py` | 外部内容导入 | `loaders.py`（233 行） | 全文 Read | `load_*` 从 JSON/YAML 读顶层字典→Pydantic→库；`register_life_event_type` | 插件友好的薄加载 API；错误包装策略 |
| `tracery.py` | 文本生成 | `tracery.py`（65 行） | 全文 Read | 封装 Tracery Grammar，独立 seed，规则注入与 `flatten` | 名字/描述数据化生成，零字符美术成本 |
| `data_collection.py` | 模拟内数据表 | `data_collection.py`（135 行） | 全文 Read | `DataTables` 列式表（列→list）+ `DataCollectionSystems` 组 | 每 tick 采样指标、可导出为 Polars DataFrame |
| `data_analysis.py` | 批跑与导出分析 | `data_analysis.py`（634 行） | 全文 Read | `Metric`/`BatchRunner`、组件→表、事件→`events/event_roles`、`pl.SQLContext` | 把模拟结果当数据库查询的实验工作流 |
| `inspection.py` | 终端检查器 | `inspection.py`（857 行） | 全文 Read | 18 个可插拔段落 + tabulate 表 + 各类 `list_*` 总览 | 可扩展调试面板；个人事件史/关系一览 |
| `components/` | 纯数据组件（10 个模块） | `character/relationship/stats/business/settlement/residence/location/skills/traits/spawn_table.py` | 10 个文件全部全文 Read | 角色、关系图、属性修正器、职业/企业、地区/聚落、住宅单元、常去地点/偏好、技能、特质、三类 Polars 生成表 | 模块化组件字段设计；`Stat` 修正器公式；有向关系图 |
| `defs/` | 内容定义与编译 | `base_types.py`（629 行）、`defaults.py`（826 行）、`definition_compiler.py`（118 行） | 3 个文件全文 Read | Pydantic 定义（extends/variants/tags）+ 抽象工厂默认实现（角色/地区/企业/住宅/职业/特质/物种） | 内容作者接口与工厂实现分离；模板继承/变体展开 |
| `effects/` | 效果积木 | `base_types.py`、`effects.py`（249 行） | 全文 Read | `Effect` 抽象 + `StatBuff/IncreaseSkill/AddLocationPreference/AddSocialRule` | 可逆效果 + `source` 指针撤销；数据驱动 `"type"` 反射 |
| `preconditions/` | 前置条件积木 | `base_types.py`、`defaults.py`（177 行） | 全文 Read | `HasTrait/TargetHasTrait/SkillRequirement/AtLeastLifeStage/TargetIsSex/TargetLifeStageLT` | 可组合谓词，供效果、社会规则、地点偏好复用 |
| `events/` | 内建结构性事件 | `defaults.py`（676 行） | 全文分段 Read（1-80、40-100、80-679 覆盖全文） | 死亡、迁居、出生、年龄阶段、入职/离职、离开聚落、裁員、企业关闭 | 级联事件与生命周期清理逻辑的完整样例 |
| `helpers/` | 组件读写辅助（9 个模块） | `character/relationship/location/residence/settlement/business/skills/stats/traits/content_selection.py` | 全部全文 Read | 创建角色/企业/住宅/聚落，关系增删、社会规则挂接、常去地点成对维护、标签选择 | 用 helper 收口不变量（双向索引、人口计数、税收等惯用做法） |
| `plugins/` | 默认内容与插件约定 | `default_events.py`（1,919 行）、`default_traits.py`、`default_character_names.py`、`default_settlement_names.py`、`data/*.json` | `default_events.py` 全文分段 Read；其余与 `data/traits.json` 全文 Read；两个 tracery 大名单抽查 | 17 个可触发人生事件；~30 条默认特质/关系/社会规则与 `human` 物种；Tracery 姓名/地名；`load_plugin(sim)` 约定 | “插件即模块 + load_plugin”最少约定；内容与引擎分层 |
| `docs/source/` | 设计文档（部分滞后） | `index.rst`、`characters.rst`、`businesses.rst`、`residences.rst`、`relationships.rst`、`traits.rst`、`skills.rst`、`effects-and-preconditions.rst`、`life_events.rst`、`location-preferences.rst`、`plugins.rst`、`ecs.rst`、`design-tips.rst`、`settlements.rst` | 全部 14 个主题 rst 全文 Read（`api/*.rst`、`conf.py` 未读） | 记录作者设计意图、字段说明与“为何砍掉日程”等性能取舍，但多处与 2.5.0 代码不一致 | 设计意图与取舍的第一手材料；也提醒文档必须与测试同步 |
| `tests/` | 单元/集成测试（12 个模块） | `test_simulation/test_relationship/test_location_preferences/test_traits/test_stats/test_datetime/test_settlement/test_residence/test_business/test_character/test_loaders/test_tag_selection.py` | 全部 12 个测试文件全文 Read | 以 pytest 验证月步进、关系/社会规则可逆、地点偏好评分、特质冲突、标签选择、JSON 加载与导出 | README 自称“最佳示例在 tests”；可当作 API 用法手册 |
| `notebooks/` | 交互式演示 | `basic_simulation.ipynb`（29 格）、`batch_runner_example.ipynb`、`sample_plugin.py` | 两个 notebook 逐格源码 Read；`sample_plugin.py` 全文 Read | 从零定义内容、100 年运行、人口/年龄/关系直方图、个人史、事件统计、Polars SQL 查询与批跑示例 | 端到端可运行教学与数据可视化范式 |
| `samples/` | 脚本样例 | `sample.py`（117 行） | 全文 Read | CLI 加载 `tests/data` 内容 + 4 个默认插件，按 `years*12` 步跑并导出 JSON | 最小可复制启动脚本 |

**精读统计**：整文件/逐段通读的核心源文件 32 个（`ecs.py`、`simulation.py`、`systems.py`、`life_event.py`、`datetime.py`、`config.py`、`libraries.py`、`loaders.py`、`tracery.py`、`data_collection.py`、`data_analysis.py`、`inspection.py`、`components/` 10 个、`defs/` 3 个、`effects/` 2 个、`preconditions/` 2 个、`plugins/default_events.py`、`plugins/default_traits.py`、`plugins/data/traits.json`；其中 30 个经 `Read` 工具全文读取，`default_traits.py` 与 `data/traits.json` 经 Bash 全文读取），另有 `events/defaults.py` 分段覆盖全文、`helpers/` 其余 7 个文件经 Bash `cat` 全文阅读、`docs` 14 个主题页与 `tests` 12 个模块全文阅读、`notebooks` 2 个逐格阅读；逐文件台账见同目录 `READING_LOG.md`。

## 2. 核心模拟循环与时间调度

### 2.1 时间模型：月是唯一时间粒度

`SimDate` 只维护 `_month`、`_year`、`_total_months` 三个整数（`datetime.py:16-82`），提供 `increment_month()` 与 `increment(months=..., years=...)`，并实现 `<= < >= > ==` 比较与 `to_iso_str()`（`YYYY-MM`）。常量 `MONTHS_PER_YEAR = 12`（`datetime.py:12`）。**没有日、小时、回合内调度，也没有事件队列时钟**：所有周期性逻辑都以“每月一次”的系统 tick 表达，或直接用 `SimDate` 差值表达。

`Simulation.step()` 的顺序值得注意：

```python
# src/neighborly/simulation.py:511-514
def step(self) -> None:
    """Advance the simulation one time step (month)."""
    self._world.step()
    self.date.increment_month()
```

而 `World.step()` 为：

```python
# src/neighborly/ecs.py:1537-1540
def step(self) -> None:
    """Advance the simulation as single tick and call all the systems."""
    self._gameobject_manager.clear_dead_gameobjects()
    self._system_manager.update_systems()
```

因此每个 tick 的真实顺序是：**先清理上一步标记销毁的 GameObject → 运行全部系统 → 再把模拟日期推进一个月**。系统执行时看到的 `SimDate` 是“本月月初”；`LifeEvent.__init__` 会对 `SimDate` 做 `copy()` 作为事件时间戳（`life_event.py:240-249`），所以事件时间戳记录的是事件发生所在月份的起始日期。这一点在复刻时容易踩坑：若你希望事件时间戳代表“月末”或“刚过去的那个月”，需要自行调整。

另外 `clear_dead_gameobjects()` 只处理在**上一步**被 `destroy()` 的实体（`ecs.py:1323-1335`），也就是说销毁是延迟到下一步开头生效的；而“离开/死亡”流程全部用 `deactivate()`（移除 `Active` 标签）而不是 `destroy()`（见 `events/defaults.py:486-492`、`events/defaults.py:47-50`），所以**离场角色与企业对象会永久留在世界与导出数据中，只靠 `Active` 组件区分**。这有利于遗产/谱系回溯，但多世代长跑会线性积累内存与导出体积（`[推断]`，见第 8 章）。

### 2.2 系统树、分组与顺序

`SystemManager` 继承 `SystemGroup`，子节点是 `(priority, system)` 二元组，`add_child` 每次按 `priority` **降序**排序（`ecs.py:844-855`）；`SystemGroup.on_update` 对每个子节点依次调用 `on_start_running → should_run_system → on_update → on_stop_running`（`ecs.py:875-887`）。每个系统有 `on_add`/`on_start_running`/`on_destroy`/`on_stop_running`/`should_run_system` 生命周期，`System` 基类默认 `should_run_system` 返回 `_active`（`ecs.py:747-811`）。

`Simulation._init_systems()` 先添加 5 个顶层组，再按组把系统挂进去（`simulation.py:148-225`），默认执行顺序为：

1. **`InitializationSystems`**（`systems.py:80-90`）：重写了 `on_update`，跑完所有子节点后调用 `set_active(False)` 自我关闭。子节点依次为：`InstantiateTraitsSystem`、`InstantiateJobRolesSystem`、`InstantiateSkillsSystem`、`CompileDistrictDefsSystem`、`CompileSettlementDefsSystem`、`CompileResidenceDefsSystem`、`CompileCharacterDefsSystem`、`CompileBusinessDefsSystem`、`InitializeSettlementSystem`。顺序原因是：特质（含物种）要先实例化，角色定义引用物种；职业角色要先实例化，企业定义实例化时通过 `JobRoleLibrary.get_role()` 取职业 GameObject（`defs/defaults.py:781-795`）；所有定义编译完才能生成聚落。
2. **`DataCollectionSystems`**：框架预留组，默认无子节点；用户可挂入如 `TrackPopulationSystem`（`notebooks/basic_simulation.ipynb` 第 14 格、`data_collection.py:130-135`）。
3. **`EarlyUpdateSystems`**：默认空组（`systems.py:93-94`）。
4. **`UpdateSystems`**（`simulation.py:186-225`，按注册顺序）：`SpawnNewResidentSystem` → `SpawnResidentialBuildingsSystem` → `SpawnNewBusinessesSystem` → `UpdateFrequentedLocationSystem` → `AgingSystem` → `HealthDecaySystem` → `ChildBirthSystem` → `MeetNewPeopleSystem` → `LifeEventSystem` → `PassiveReputationChange` → `PassiveRomanceChange` → `JobRoleMonthlyEffectsSystem` → `DeathSystem`。
5. **`LateUpdateSystems`**：默认空组（`systems.py:101-102`）。

`SystemManager.add_system(system, priority=0, system_group=...)` 忽略传入的 priority 去挂进组（`ecs.py:902-938` 调用 `current_sys.add_child(system)` 未传 priority，而组内 `add_child` 默认 `priority=0`），所以组内顺序实际等于“注册顺序的稳定排序”。这解释了 `UpdateSystems` 的执行次序完全由 `_init_systems` 中的书写顺序决定。

顺序背后的意图（`[归纳]`）：`UpdateSystems` 中实际先注册 `SpawnNewResidentSystem`（`simulation.py:187-189`，只找已有 `Vacant` 单元让新居民入住），再注册 `SpawnResidentialBuildingsSystem`（`:190-192`，当月补建住宅）——因此新落成的住宅通常要到下个月才有人入住，形成 1 tick 延迟；随后 `SpawnNewBusinessesSystem` 建出带 `PendingOpening` 的企业，再由 `StartBusiness`/`StartANewJob` 完成业主认领与招聘；年龄与健康衰减在事件之前发生，最后的 `DeathSystem` 统一把健康 ≤ 0 的角色送去 `Death` 事件（`systems.py:675-681`），避免月中途出现“半死不活”的工作事件；`LifeEventSystem` 之后再做被动关系漂移与职业月效果，让事件结果能在同月被后续系统计入。

### 2.3 “分频更新”如何实现

ECS 层**没有**“每 N tick 运行一次”的调度器（`System` 只有 active 开关与 `should_run_system` 钩子）。Neighborly 用三种方式代替分频：

- **概率门控**：`PassiveReputationChange.CHANCE_OF_CHANGE = 0.05`、`PassiveRomanceChange.CHANCE_OF_CHANGE = 0.05`（`systems.py:624, 651`），即每月对每条关系以约 5%×(1+互动加成) 的概率漂移一次；`SpawnNewResidentSystem.CHANCE_NEW_RESIDENT = 0.5`（`systems.py:243`）每月对每个空置住房尝试生成；`MeetNewPeopleSystem` 用角色 `sociability` 的归一化值作为每月结识新人的概率（`systems.py:854-858`）。
- **日期差值**：怀孕用 `due_date = now.copy(); due_date.increment(months=9)`，`ChildBirthSystem` 每月检查 `pregnancy.due_date > current_date` 是否到期（`plugins/default_events.py:813-820`、`systems.py:687-694`）；失业时长用 `current_date.total_months - unemployed.timestamp.total_months`（`plugins/default_events.py:86-97, 998-1007`），并把 `min(1.0, 月数/6.0)` 作为事件考虑分。
- **显式阈值**：`AgingSystem` 每月给所有 `Character` 加 `1/12` 岁，并对照物种的 `adolescent_age / young_adult_age / adult_age / senior_age` 发阶段事件（`systems.py:572-602`）；`HealthDecaySystem` 每月扣 `health_decay * (1/12)`（`systems.py:605-618`）。

没有暂停/加速/倍速概念（框架不含主循环线程，调用者自行循环 `step()`）。`BatchRunner` 以 `num_time_steps = 12 * years` 循环 `sim.step()`（`data_analysis.py:108-120`）；`samples/sample.py` 默认 50 年 = 600 步；notebook 演示 100 年 = 1,200 步。

### 2.4 事件派发、同步级联与“无队列”设计

`EventManager` 只有两张监听器表：按事件类型 `_event_listeners_by_type` 与全局 `_general_event_listeners`，派发是**同步立即调用**，没有延迟队列、优先级队列或事件缓冲区（`ecs.py:1102-1180`）。`LifeEvent.dispatch()` 的顺序非常关键：

```python
# src/neighborly/life_event.py:320-331（节选）
def dispatch(self, log_event: bool = True) -> None:
    super().dispatch()                      # 1) 先通知 EventManager 上的监听器
    if log_event:                           # 2) 再写个人事件史 + 全局事件史 + 日志
        for role in self._roles:
            if role.log_event:
                role.gameobject.get_component(PersonalEventHistory).append(self)
        self.world.resource_manager.get_resource(GlobalEventHistory).append(self)
        _logger.info("[%s] %s", str(self.timestamp), str(self))
    self.execute()                          # 3) 最后执行状态变更（期间可能再派发子事件）
```

也就是说：**监听器看到的事件发生在状态变更之前**；事件的 `__str__` 人类可读描述是在 `execute()` 之前就被写入日志与历史的（多数事件的 `__str__` 只依赖角色绑定，不依赖执行后状态，因此没问题）；`execute()` 内部可以递归派发新事件（如 `Retire` 派发 `LeaveJob` 再派发 `PromotedToBusinessOwner` 或 `BusinessClosedEvent`，后者又逐个派发 `LaidOffFromJob`，见 `plugins/default_events.py:881-931`、`events/defaults.py:636-671`）。由于“父事件先入史、子事件后入史”，全局历史的 `event_id` 顺序天然满足“父事件在其引发的子事件之前”。代价是：没有事件取消、没有事务回滚、没有去重/冷却，且深链条（如企业关闭引发多人失业）完全同步递归；`DepartSettlement` 还会递归让同住配偶与子女一起离开（`events/defaults.py:518-532`）。

### 2.5 年龄、生命周期与“遗产”的时间线

- 生命阶段枚举：`CHILD=0, ADOLESCENT=1, YOUNG_ADULT=2, ADULT=3, SENIOR=4`（`components/character.py:15-22`），单调递增，事件与招聘用 `<`、`>=` 做门槛。
- 物种作为“特质子类”携带年龄参数（`components/character.py:33-60`、`defs/defaults.py:111-141`）：默认人类 `adolescent_age=13, young_adult_age=20, adult_age=30, senior_age=65, lifespan=80, can_physically_age=true`（`plugins/data/traits.json` 中 `human` 定义）。
- 初始属性：`health` 基数 1000、`health_decay = 1000 / lifespan`，出生时健康先按年龄扣减 `age * health_decay`（`defs/defaults.py:635-642, 691-692`）。因此自然死亡年龄近似等于 `lifespan`（`[归纳]`：健康每月按 `health_decay/12` 递减，且 `DeathSystem` 在健康 ≤0 时触发 `Death`）。
- 生育：`fertility` 初始为 0/1 随机，再按性别与生命阶段打折（男性 ADULT×0.8、SENIOR×0.5；女性 ADULT×0.4、SENIOR→0；`defs/defaults.py:643-647, 694-704`）；`GetPregnant` 只对“有配偶且配偶为男性”的女性主体实例化，到期由 `ChildBirthSystem` 创建婴儿：继承 `character.last_name`、`age=0`、`CHILD` 阶段（`systems.py:684-779`，`CharacterGenOptions(last_name=...)`）。
- 退休：`Retire` 对任何有 `Occupation` 的角色可实例化，考虑因素 `life_stage < SENIOR` 给 0.01、`SENIOR` 给 0.8，基础概率 0.4（`plugins/default_events.py:840-867`）。按第 4.3 节的均值公式，非老年角色概率约 `(0.4+0.01)/2 = 0.205 < 0.5` 阈值，**永远不会被选中**；老年角色约 `(0.4+0.8)/2 = 0.6`，才会退休（`[归纳]`）。
- 遗产：没有财产/遗嘱/金钱继承。唯一的“代际传递”是：子女随父姓（生育事件硬编码用分娩者姓氏）、企业主退休时可由员工/关系人经 `PromotedToBusinessOwner` 继承企业所有权（`plugins/default_events.py:888-918`）、关系特质与 `family/parent/child/sibling/step_*` 谱系标签随出生建立（`systems.py:712-770`）、`TraitDef` 虽声明了 `inheritance_chance_single/both` 字段但**没有任何代码读取它**（全仓检索仅 `defs/base_types.py:248-251` 出现），即“特质遗传”是未接线字段。

## 3. 世界生成与环境模拟

### 3.1 不生成“世界”，只生成“聚落骨架”

Neighborly 没有任何地形、噪声、板块、侵蚀、水文、气候、生物群系、资源分布或元胞自动机代码；全仓不存在 `Position/world_size/tile/map` 之类组件或系统（`CHANGELOG.md` 2.0.0 明确列出“Grid-style world map”被移除；`README.md:51` 声明不建模实体精确位置）。它的“世界生成”实质上是**聚落社会结构的程序化装配**，而且高度依赖数据驱动生成表：

1. **聚落**：`DefaultSettlementDef.instantiate` 生成聚落 GameObject，挂 `Settlement` 组件，再按 `districts` 条目逐个 `create_district`（`defs/defaults.py:335-377`）。选择方式支持 `with_id` 精确指定或 `with_tags` 标签筛选后随机抽取；名称来自 `display_name` 或 `name_factory`（默认用 Tracery 语法 `#settlement_name#` 生成，`defs/defaults.py:321-325`）。
2. **地区（District）**：`DefaultDistrictDef.instantiate` 创建 `District` 组件（含 `residential_slots`、`business_slots` 两个容量上限），并立刻为该地区构造三张生成表：`initialize_business_spawn_table`、`initialize_character_spawn_table`、`initialize_residence_spawn_table`（`defs/defaults.py:151-318`）。每条目支持 `with_id` 或 `with_tags`，后者调用 `get_definition_with_tags` 从库中选一个定义（带 `spawn_frequency` 权重，见 6.4）。
3. **住宅生成**：`SpawnResidentialBuildingsSystem` 每月对每个 `Active+District+ResidenceSpawnTable` 的地区：若 `residential_slots > 0`，**先尝试多户住宅**（`is_multifamily == True`），没有再尝试单户住宅；候选筛选条件为 `instances < max_instances` 且 `required_population <= district.population`；用 Polars 过滤后按 `spawn_frequency` 加权随机；建房后 `district.add_residence()` 减一槽位、`spawn_table.increment_count()`（`systems.py:123-237`）。`DefaultResidenceDef.instantiate` 生成一个住宅建筑 GameObject，并在其下挂 `residential_units` 个 `ResidentialUnit` 子 GameObject，每个单元初始带 `Vacant` 标签（`defs/defaults.py:380-409`）。
4. **居民生成**：`SpawnNewResidentSystem` 每月扫描 `Active+ResidentialUnit+Vacant`，每个空置单元以 0.5 概率生成一名新居民：从所在地区的 `CharacterSpawnTable` 按 `spawn_frequency` 抽角色定义，再以权重 `(YOUNG_ADULT=5, ADULT=2, SENIOR=1)` 抽生命阶段；随后派发 `JoinSettlementEvent` 与 `ChangeResidenceEvent(is_owner=True)`（`systems.py:240-291`）。文档说明默认总是生成单身成年个体而非整户家庭，以简化“看起来可信的家庭”生成（`docs/source/characters.rst:8`）。
5. **企业生成**：`SpawnNewBusinessesSystem` 每月对每个地区：若 `business_slots > 0`，从 `BusinessSpawnTable` 中过滤 `instances < max_instances` 且 `min_population <= district.population`，加权抽取后创建企业、占槽、`PendingOpening` 标签（`systems.py:294-353`）。企业只是“等待业主认领的空壳”，直到某个角色执行 `StartBusiness`。

因此“世界规模”完全由数据决定：地区槽位数 × 住宅单元数决定人口上限；`required_population / min_population` 控制聚落发展到多少人口后才解锁公寓/铁匠铺；`max_instances` 控制同类建筑数量上限。这是典型的**容量槽位 + 加权生成表 + 人口门槛**的“低保真聚落生成器”。

### 3.2 位置与“环境交互”的抽象：常去地点集合

既然没有坐标，角色与空间的交互被抽象成“常去地点”：

- 角色有 `FrequentedLocations`（有序集合），企业等公共场所有 `FrequentedBy`（有序集合），二者由 `helpers/location.py:10-63` 成对维护。
- `UpdateFrequentedLocationSystem` 每月对 `YOUNG_ADULT` 及以上角色：若常去地点数少于 `ideal_location_count=4`，对世界内所有 `Business+OpenToPublic+Active` 地点逐个调用 `LocationPreferences.score_location`，过滤掉分数低于 `location_score_threshold=0.4` 的，再以分数为权重一次 `rng.choices` 抽取若干个加入常去集合（`systems.py:483-569`，参数见 `499-504`）。
- `LocationPreferences.score_location` 的算法与事件概率同构：基础分常量 `0.5`、考虑计数 1；每条 `LocationPreferenceRule` 若前置条件全过返回 `probability`，否则返回 `-1.0`；正分累加并计数，`0.0` 作为否决直接把总分置 0，负分忽略；最后取算术平均（`components/location.py:193-226`）。单元测试 `tests/test_location_preferences.py:47-62` 验证了“无规则 0.5 → 加 `drinks_too_much` 特质后对酒吧约 0.65、对咖啡馆仍 0.5 → 移除后回 0.5”。
- 地点用于社交：`MeetNewPeopleSystem` 每月按 `sociability.normalized` 概率让角色尝试认识新人；候选人是“与其共享常去地点的其他角色”中尚未建立关系者，权重为“共享常去地点的个数”；成功后双向建立 `Relationship` 并把共享地点计数加到双方的 `interaction_score`（`systems.py:838-889`）。工作地点也会在入职/开业时被加入常去地点（`plugins/default_events.py:157, 278`）。

这套“常去地点”是对“有时间表 + 空间移动”系统的**低保真替身**：文档明确说日程移动因性能被砍（`docs/source/location-preferences.rst:49-52`）。另注意文档写“最多 5 个常去地点”（`location-preferences.rst:42`），代码默认值是 4（`systems.py:500`），属于文档滞后。

### 3.3 名字与文本生成

`Tracery` 封装 `tracery.Grammar`（`tracery.py:16-65`），由 `Simulation` 以同一 `seed` 初始化（`simulation.py:144`），通过 `load_tracery` 读取规则字典（`loaders.py:190-204`，注意实现用 `yaml.safe_load`，JSON 作为 YAML 子集可读）。默认角色名用 `#first_name::masculine#` / `#first_name::feminine#` / `#last_name#`（`defs/defaults.py:412-452`）；姓名数据是 `plugins/data/character_names.tracery.json` 与 `settlement_names.tracery.json`（各含大量姓名列表）。Tracery 也用于特质、技能、企业名的 `display_name/description` 生成（`defs/defaults.py:73-81, 98-106`）。

## 4. 实体、AI 与任务系统

### 4.1 实体与组件表示

- `World` 是唯一入口，内部持有四个管理器（`ecs.py:1348-1371`）。实体 ID 直接取自 `esper.World.create_entity()` 返回的递增整数（`ecs.py:1224-1260`）。
- `GameObject` 是包在整数 ID 外的一层“句柄/门面”，额外带 `name`、`parent/children` 层级、`_metadata` 字典、`_component_types` 列表（按添加顺序）、对共享 `esper.World` 的引用（`ecs.py:210-260`）。它提供 `get/add/remove/has/try_component`、`get_component_in_child(ren)`（深度优先遍历子层级）、`activate/deactivate`（增删 `Active` 标签并递归子节点）、`destroy`（委托管理器延迟销毁，`ecs.py:562-564, 1295-1335`）。
- `Component` 是所有数据组件的基类，带 `gameobject` 反向引用（只允许赋值一次）、`on_add/on_remove` 生命周期钩子与抽象 `to_dict()`（`ecs.py:605-652`）。`TagComponent` 为无数据标记（如 `OpenToPublic`、`PendingOpening`、`Vacant`、`Active`）。
- 实体层级被拿来表示所有权/包含关系：聚落 → 子节点地区 → 子节点住宅建筑/企业 → 住宅建筑 → 子节点住宅单元（`defs/defaults.py:364, 402, systems.py:218, 236, 350`）。但**关系对象不是角色的子节点**，而是独立 GameObject，由双方 `Relationships` 组件的 `incoming/outgoing` 字典索引（`helpers/relationship.py:37-55`）。这意味着没有坐标、没有空间索引；线性扫描全部实体靠 `world.get_components((T1, T2, ...))` 完成（转发到 esper，`ecs.py:1393-1535`）。
- 内存布局是 Python 对象 + 字典，不是 SoA/连续数组；`docs/source/ecs.rst:12` 自己承认“得不到 C++/C# ECS 的缓存性能收益，但得到数据驱动编写与系统分层迭代的好处”。

`GameObject.to_dict()` 的序列化形态为 `{id,name,active,parent,children,components:{类名:组件to_dict()}}`（`ecs.py:566-585`）。

### 4.2 “AI”在哪里：概率考虑式人生事件系统（而非 GOAP/效用/行为树）

Neighborly 2.x **没有** GOAP、没有行为树、没有效用 AI 评分表、没有需求/情绪系统、没有任务分配队列、没有寻路与群体/小队行为；`CHANGELOG.md` 2.0.0 明确将 “Goal system” 列在 Removed 中，1.0.0 条目也说明已放弃“角色作息/营业时间/地点容量/旅行资格”。角色行为几乎全部由 `LifeEventSystem`（`systems.py:782-835`）驱动，其本质是“**每角色每月一次的概率性事件抽签**”：

```python
# src/neighborly/systems.py:795-835（转述+节选）
EVENT_PROBABILITY_THRESHOLD: ClassVar[float] = 0.5
def on_update(self, world: World) -> None:
    life_event_library = world.resource_manager.get_resource(LifeEventLibrary)
    rng = world.resource_manager.get_resource(random.Random)
    for _, (character, _) in world.get_components((Character, Active)):
        choices, weights = [], []
        for event_type in life_event_library:
            event_instance = event_type.instantiate(character.gameobject)   # 绑定角色/寻找对象
            if event_instance is not None:
                p = event_instance.get_probability()                         # 基率+考虑项
                if p >= self.EVENT_PROBABILITY_THRESHOLD:
                    choices.append(event_instance); weights.append(p)
        if choices:
            chosen = rng.choices(population=choices, weights=weights, k=1)[0]
            chosen.dispatch()
```

关键机制拆解：

1. **事件类型注册表**：`LifeEventLibrary` 是一个有序集合（`OrderedSet[Type[LifeEvent]]`），保证遍历顺序稳定（`libraries.py:286-302`）。`default_events.load_plugin` 一次性注册 17 种可触发事件：`StartANewJob、StartBusiness、StartDating、GetMarried、GetDivorced、BreakUp、GetPregnant、Retire、DepartDueToUnemployment、BecomeFriends、DissolveFriendship、BecomeEnemies、DissolveEnmity、FormCrush、TryFindOwnPlace、FiredFromJob、JobPromotion`（`plugins/default_events.py:1900-1919`）。而“结构性事件”（`Death、ChangeResidenceEvent、LeaveJob、DepartSettlement、LaidOffFromJob、BusinessClosedEvent、BirthEvent、HaveChildEvent`、年龄阶段事件、`JoinSettlementEvent`）的 `instantiate` 一律返回 `None`，只由系统或其他事件直接构造派发（`events/defaults.py:98-100, 119-121, 300-302, 337-339, 482-484, 588-590, 624-634`）。
2. **角色绑定（role binding）**：每个事件构造时传入若干 `EventRole(name, gameobject, log_event)`（`life_event.py:37-53`），存入 `EventRoleList`（按名字索引，支持同名多个角色，如 `GetMarried` 把双方都叫 `subject` 并用 `get_all("subject")` 取两人，`plugins/default_events.py:468-475, 545`）。`log_event=True` 决定事件是否进入该对象的 `PersonalEventHistory`。
3. **实例化即“找对象”**：`instantiate(subject)` 是每个事件子类的类方法，负责判断主体是否满足“硬资格”（如年龄阶段、是否已婚、是否有工作），并在世界中搜索其他角色/企业/住房填满角色槽；找不到就返回 `None`，该事件本回合对主体不可选。这是 Neighborly 的“计划/意图”替身——**没有显式目标状态，而是每个事件各自声明自己的可行性条件**。例子：
   - `StartANewJob.instantiate`：主体无 `Occupation` 时，取所有 `Business+OpenForBusiness+Active`，打乱后找有 `get_open_positions()` 且通过 `job_role.check_requirements(subject)` 的岗位，返回事件（`plugins/default_events.py:174-198`）。
   - `StartDating.instantiate`：主体需大于 `ADOLESCENT`、当前无 `dating` 关系、无配偶；在“外向关系”中筛出活跃且年龄达标的角色，按 `romance.normalized` 为权重抽一个（`plugins/default_events.py:419-457`）。
   - `GetMarried.instantiate`：主体 ≥ `YOUNG_ADULT` 且无配偶，在 `dating` 关系中找活跃且达年龄的对方（`plugins/default_events.py:516-542`）。
   - `BecomeFriends/DissolveFriendship/BecomeEnemies/DissolveEnmity/FormCrush`：均从 `Relationships.outgoing` 里按 `reputation/romance` 归一化值加权选对象（`plugins/default_events.py:1111-1147, 1201-1234, 1296-1332, 1384-1417, 1471-1505`）。
4. **概率 = 基率 + 考虑项的“带否决算术平均”**：`LifeEvent.get_probability()` 是核心公式（`life_event.py:288-318`）：

```python
cumulative_score = base_probability; consideration_count = 1
for consideration in [*type(self)._considerations, *external_considerations]:
    s = consideration(self)
    if s > 0:    cumulative_score += s; consideration_count += 1
    elif s == 0: cumulative_score = 0.0; break          # 0 是否决
    # s < 0 直接忽略（表示“本项不适用”）
final_score = cumulative_score / consideration_count
```

   注意 `consideration_count` 从 1 开始，即把 `base_probability` 也当作一项参与平均；返回 0 直接归零（否决权），返回负数被跳过。`@event_consideration` 装饰器（`life_event.py:172-175`）配合元类 `LifeEventMeta`（`life_event.py:178-220`）自动收集类及其父类上的静态考虑函数，存到类属性 `_considerations`，**允许子类继承并叠加考虑项**。第三方还可在运行时通过资源 `EventConsiderations.add_consideration(event_type, fn)` 给既有事件追加考虑函数而不改其源码（`life_event.py:389-441`，`simulation.py:146`）。
5. **阈值 + 加权抽签**：只有 `get_probability() >= 0.5` 的事件才进入候选池，再以概率值为权重抽 1 个派发（`systems.py:795, 816, 830-835`）。注释保留了一段已禁用的二次掷骰 `# if rng.random() < chosen_event.get_probability():`（`systems.py:834`），说明作者曾在“阈值过滤+加权抽样”和“再掷骰”之间调整过。`base_probability == 0.0` 的事件不会被跳过（`systems.py:807-811` 的 `continue` 被注释掉），因此像 `BecomeFriends`（基率 0.0）也能凭考虑项均值 ≥0.5 触发。

用具体数字感受该公式的“语义”（`[归纳]`，均按代码常量推算）：

- `StartDating`：基率 0.5，考虑项 5 个——双方是否有 `crush`（有给 0.7，否则 0.2）、双向 `romance.normalized²`、对方是否已在恋爱/已婚（是给 0.05，否则 -1 忽略）。单身双方互有好感（crush）时需 `(0.5+0.7+0.7+r₁²+r₂²)/5 ≥ 0.5` ⇒ `r₁²+r₂² ≥ 0.6`；无 crush 时需 `r₁²+r₂² ≥ 1.6`（几乎要求双方浪漫值都接近满值）。有伴侣者因 0.05 低分被强烈抑制但并非不可能——这正是 CHANGELOG 2.3.0 所说的 “romantic infidelity（出轨）” 的实现方式。
- `GetMarried`：基率 0.5；`life_stage_consideration` 在双方均 ≥YOUNG_ADULT 且 ≤ADULT 时返回 -1（忽略），任一方低于则 0.0（否决），任一方为 SENIOR 给 0.05；再加双向 `romance.normalized`。适婚成年人需 `(0.5 + r₀ + r₁)/3 ≥ 0.5` ⇒ 双方浪漫值平均 ≥0.5。
- `GetPregnant`：基率 0.5；已怀孕给 0.0 否决；性别不对给 0.0 否决；再叠加双方 `fertility.value` ⇒ `(0.5 + f₁ + f₂)/3 ≥ 0.5` ⇒ `f₁+f₂ ≥ 1.0`，且因实例化只对“配偶为男性”的女性主体执行，天然排除非婚生育与同性组合（`plugins/default_events.py:761-811`）。
- `GetDivorced` / `BreakUp`：无基率覆盖（默认 0.5），考虑项是 `1 - romance.normalized`（爱意越低越可能分），结果 `(0.5 + (1-r))/2 ≥ 0.5` 恒成立 ⇒ **只要有配偶/恋人关系，每月都会被抽中**（`plugins/default_events.py:607-650, 684-725`）。分居离婚后 `GetDivorced` 还会把对方 `romance` 基础值 -25（`plugins/default_events.py:662`），`BreakUp` 给被甩方 -15（`:737`）。

6. **执行（execute）即世界状态变更 + 级联**：以 `StartBusiness` 为例：给角色加 `Occupation`、把企业加入常去地点、设为企业 `owner`、移除 `PendingOpening`、加 `OpenForBusiness/OpenToPublic`、清除 `Unemployed`（`plugins/default_events.py:267-288`）。以 `DepartSettlement` 为例：清空常去地点、加 `departed` 特质、`deactivate()`、停用所有关系、让角色离开工作（业主则触发 `BusinessClosedEvent`）、离开住宅并递归带走同住配偶/子女（`events/defaults.py:486-532`）。事件之间无事务，失败即半应用。
7. **可读文本**：每个事件覆写 `__str__` 输出一句自然语言（如 “X and Y got married.”），既用于日志 `_logger.info("[%s] %s", timestamp, event)`，也用于 `inspection._get_personal_history_table` 的“事件历史”表（`life_event.py:329`、`inspection.py:432-451`）。这是“叙事文本”的最底层原料，但 Neighborly 没有把这些句子拼成故事模板的模块（见第 14 章）。

### 4.3 由特质/效果驱动的“行为修正”而非硬编码分支

角色差异主要通过数据驱动的**可逆效果束**注入：

- 特质 = 若干 `Effect` + 冲突特质集合（`components/traits.py:17-121`）。添加特质时依次 `effect.apply(target)`，移除时 `effect.remove(target)`，从而保证可逆（`tests/test_traits.py`、`tests/test_relationship.py:93-115`）。
- 四种内置 Effect：`StatBuff`（给属性加 `StatModifier`，支持 FLAT / PERCENT_ADD / PERCENT_MULTIPLY）、`IncreaseSkill`（永久提高技能基值，不可撤销）、`AddLocationPreference`（加一条带前置条件的地点偏好规则）、`AddSocialRule`（加一条社会规则）（`effects/effects.py:27-249`）。`EffectLibrary` 按类名从 JSON 的 `"type"` 字段反射构造（`libraries.py:207-235`）。
- 六种内置 Precondition：`HasTrait`、`TargetHasTrait`（关系目标是否有某特质）、`SkillRequirement`、`AtLeastLifeStage`、`TargetIsSex`、`TargetLifeStageLT`（`preconditions/defaults.py:15-177`），同样按 `"type"` 反射（`libraries.py:176-204`）。
- 数据示例（`plugins/data/traits.json`）：`gullible` 同时给 `sociability+3` 和一条对所有关系的 `AddSocialRule`（`reputation+5, compatibility+3`）；`skeptical` 减 3 社交且与 `gullible` 冲突；`attracted_to_men` 用 `AddSocialRule` + `TargetIsSex: MALE` 给所有对男性的关系 `romance+15, romantic_compatibility+5`；`immortal` 用 `StatBuff` 把 `health_decay` 减 100；`family/parent/child/sibling/spouse/dating/ex_spouse/ex_partner` 用负 `romance` 或正 `reputation` 区分亲属与恋人；`boss/employee/coworker` 加 `interaction_score` 提高互动频率；`betraying`/`traitorous` 给对 `friendly`/所有对象的关系扣 `reputation`。
- 职业月效果：`JobRoleMonthlyEffectsSystem` 每月对有 `Occupation` 的角色执行 `occupation.job_role.monthly_effects`（`systems.py:892-906`）；默认示例 `blacksmith_apprentice` 每月 `IncreaseSkill(blacksmithing, 3)`、`blacksmith` 每月 +0.2（`tests/data/job_roles.json`）。
- 结构约束：`Traits.add_trait` 检查冲突特质（双向检查），并在添加/移除时重算“当前冲突集合”（`components/traits.py:148-226`）；`SocialRules` 在角色上存规则列表，并在 `add_relationship` 时对新关系应用出向/入向规则，还可在 `add_social_rule` 时回溯应用到既有关系（`helpers/relationship.py:57-71, 170-194`）。

### 4.4 个体层面的“行动选择”总结

把上述合起来，Neighborly 中一个角色的“AI”=(a) 硬资格与对象选择写在 `LifeEvent.instantiate`；(b) 倾向权重由 `base_probability` + 特质/关系/属性/时间的考虑分决定；(c) 每月一次在全部可用事件里加权抽签，最多发生一件事；(d) 事件执行直接改组件并可能连锁触发别的事件；(e) 没有目标记忆、意图栈、任务队列、优先级抢占、群体协同或移动。因此它更接近“**社会状态机 + 随机事件图**”，而非传统游戏 AI。这一取舍与“低拟真高速跑数百年”的目标自洽：单角色每月 O(事件类型数 × 每事件的对象搜索代价) 的工作量极低且无长期规划状态需要维护。

## 5. 宏观系统

Neighborly 的“宏观”不是国家/经济/文化层，而是**聚落层面的容量、人口、劳动力市场与关系网络**。它们全部是组件数据 + 每月系统的聚合结果，没有单独的宏观抽象层或聚合模型。

### 5.1 人口与住房

- `District` 维护 `population`、`residential_slots`、`business_slots`、`businesses`、`residences`（`components/settlement.py:14-191`）；`Settlement.population` 是对所有 `district.population` 的求和（`settlement.py:221-229`）。
- 人口增长的唯一入口是空置住房单元的随机入住（0.5/月/单元）；新居民会加入聚落并入住，作为业主；出生通过 `ChildBirthSystem` 把婴儿加入父母住宅（`is_owner=False`）；`ChangeResidenceEvent` 在搬出/搬入时维护 `district.population ± 1` 与住宅的 `Vacant` 标签（`events/defaults.py:265-271, 295-298`）。
- 人口减少：`Death`、`DepartSettlement`（含被企业关闭/家庭变故连带离开）、`GetDivorced`/`TryFindOwnPlace`/`DepartDueToUnemployment` 在没有空房时直接离场。注意 `Death` 后若该住宅再无业主，会把所有同住居民以 `"death in family"` 原因送去 `DepartSettlement`（`events/defaults.py:56-61`）——没有继承住房的规则，家庭会整体离场（`[归纳]`）。
- 住房与企业的解锁都读取 `district.population`（`systems.py:146, 181, 317`），形成“人口↑ → 解锁更大住宅/更多企业 → 吸纳更多人口”的正反馈；`ResidenceSpawnTable`/`BusinessSpawnTable` 的 `instances` 计数由建/关时增减（`systems.py:219, 237, 351`、`events/defaults.py:662-664`）。

### 5.2 劳动力市场与职业循环

- 角色至多一个 `Occupation`（`README.md:50`）；`Occupation` 记 `job_role`、`business`、`start_date`（`components/business.py:18-68`）。`Business` 存 `owner_role`、`owner`、`employees: dict[角色→JobRole]`、`employee_roles: dict[JobRole→剩余名额]`，提供 `add_employee/remove_employee/get_open_positions/set_owner`（`business.py:83-221`）。
- 生命周期：企业被生成时带 `PendingOpening` 且没有 `OpenForBusiness` → 只有 `StartBusiness` 能开业（角色必须是 `ADOLESCENT` 以上且通过 `owner_role` 要求）→ 开业后 `StartANewJob` 才能招聘 → `JobPromotion` 在同一企业内找 `job_level` 更高且满足要求的空岗，先离旧职再入新职（`plugins/default_events.py:1734-1792`）→ `FiredFromJob`（基率 0.1，考虑 `1-stewardship.normalized` 与 `1-reliability.normalized²`；需在职且不是业主）→ `LeaveJob` 记录原因（`events/defaults.py:381-471`）→ `Unemployed(timestamp)` 记录失业起点 → 失业者可能走 `StartANewJob` 再就业，或按 `DepartDueToUnemployment` 离场（若配偶有工作则被该考虑项否决；`plugins/default_events.py:1010-1024`）。
- 继承与退出：业主退休时，对每个员工构造 `PromotedToBusinessOwner` 候选并按其自身 `get_probability()`（≥0.6）加权选接班；无人接班则 `LeaveJob(reason="retired")` + `BusinessClosedEvent` → 逐一 `LaidOffFromJob` → 减生成表计数 → 从地区移除 → 清空常去者 → `deactivate()` 企业（`plugins/default_events.py:829-931`、`events/defaults.py:609-676`）。`PromotedToBusinessOwner.instantiate` 恒返回 `None`，它只被 `Retire` 内部构造（`plugins/default_events.py:1636-1638`）。
- 结构性缺口（`[归纳]`）：`DefaultJobRoleDef.instantiate` 把 `JobRole.requirements` 硬编码为 `[]`（`defs/defaults.py:760`），没有把定义里的 `requirements`（如 `tests/data/job_roles.json` 中 `blacksmith` 的 `SkillRequirement: blacksmithing ≥ 50`）编译进去。因此 `JobRole.check_requirements()`（`components/business.py:308-310`）恒为真，**职业的技能门槛在默认实现中实际不生效**；`periodic_stat_boosts/periodic_skill_boosts` 字段同样未被读取。`DefaultCharacterDef` 也未使用 `CharacterDef.sex`，而是随机选性别（`defs/defaults.py:488`）。

### 5.3 关系网络：友谊、恋爱、婚姻、家庭、冲突

- 关系是**有向图**：每对“拥有者 → 目标”是一条独立的关系 GameObject，带 `Relationship(owner,target)`、`Stats`、`Traits`、`SocialRules`（`components/relationship.py:20-62`、`helpers/relationship.py:18-71`）。角色上的 `Relationships` 组件维护 `outgoing`/`incoming` 两个 `dict[GameObject, GameObject]` 作为邻接索引（`relationship.py:65-251`）。文档说明关系属性：`romance`、`reputation` 范围 [-100,100]；`compatibility`、`romantic_compatibility` 范围未限；`interaction_score` [0,10]（`docs/source/relationships.rst`、`helpers/relationship.py:46-50`）。因此 A 对 B 可高好感而 B 对 A 无感。
- 关系的创建与相遇：`MeetNewPeopleSystem`（见 3.2）只创建“认识”关系；之后 `PassiveReputationChange`/`PassiveRomanceChange` 每月以 `0.05 × (1 + max(1, interaction_score/10))` 的概率让 `reputation` 增加 `compatibility`、`romance` 增加 `romantic_compatibility`（`systems.py:621-672`）。工作、亲属特质会通过 `interaction_score`、`compatibility` 等修正持续影响漂移速度。
- 友谊：`BecomeFriends`（基率 0）要求双方 reputation>0，用 `(1 - min(朋友数/8,1))²` 与 `reputation.normalized²` 做考虑；`DissolveFriendship` 用 `1 - reputation.normalized²`；`BecomeEnemies`（基率 0.5）要求 reputation<0 且不是朋友；`DissolveEnmity`（基率 0.2）用 reputation 平方（`plugins/default_events.py:1037-1428`）。
- 恋爱/婚姻/生育：`FormCrush`（基率 0.2，按 romance 加权选对象，替换旧暗恋）→ `StartDating` → `GetMarried`（新人搬进同一住宅，建立 `spouse` 特质，给双方子女互加 `step_sibling/sibling`，给继子女加 `step_parent/step_child/parent/child`）→ `GetPregnant` → `ChildBirthSystem` 建婴儿并建立 `parent/child/biological_parent/sibling`（包括配偶的其他子女）→ `Death` 把配偶改为 `ex_spouse` 并给死者出向关系加 `widow`（`plugins/default_events.py:1431-1520, 338-605, 746-827`；`systems.py:684-779`；`events/defaults.py:70-87`）。`GetDivorced`/`BreakUp` 解除关系、把特质换成 `ex_spouse/ex_partner`、压低 romance，并让主动方搬去第一套空房，否则直接离场（`plugins/default_events.py:607-743`）。
- 背叛/冲突的现状：仓库里没有专门的“背叛”事件类；与背叛相关的是数据层的 `traitorous` 与 `betraying` 特质（对关系扣 reputation/compatibility，且 `betraying` 以 `HasTrait: friendly` 为前置……注意它施加在“角色”的 `AddSocialRule` 上，前置条件 `HasTrait` 检查的是关系对象本身是否拥有 `friendly`，而关系对象通常不带 `friendly`，因此这条规则大概率永不触发，`[归纳]`），以及 `BecomeEnemies`/`DissolveEnmity`、`GetDivorced`/`BreakUp`、出轨概率项。属于“冲突可通过负面 reputation 走通并转化为敌对/分手”，但“背叛”本身没有被建模为带动机与后果的行为事件（`[归纳]`）。

### 5.4 缺失的宏观系统

没有：货币/经济/价格/贸易/税收；国家、政府、法律、宗教、文化、派系、战争、外交；科技；农业产出/食物；健康疾病（除线性衰减）；幸福/需求/情绪；物种演化或非人类社会的特殊行为（“变成恶魔”只出现在文档宣传语中，代码无对应实现）。这些缺口决定了 Neighborly 适合作为“聚落社会与家庭史模拟器”，而不是完整世界模拟器；但它的“组件 + 特质 + 数据驱动事件”框架在结构上为这些扩展预留了位置。

## 6. 关键数据模型与数据结构

### 6.1 核心组件一览

| 组件（文件:行） | 关键字段 / 语义 |
|---|---|
| `Character`（`components/character.py:66-165`） | `first_name, last_name, sex(Sex), age(float 岁), life_stage(LifeStage), species(GameObject)`；`name` 同步为 `full_name` |
| `Species`（`character.py:33-63`） | `adolescent_age/young_adult_age/adult_age/senior_age/lifespan/can_physically_age`，挂在物种 Trait GameObject 上 |
| `Pregnant`（`character.py:167-193`） | `partner(GameObject), due_date(SimDate)` |
| `Stats` / `Stat`（`components/stats.py:24-219, 269-346`） | `dict[stat_id, Stat]`；`Stat` 有 `base_value`、`_modifiers`、`_value`、`_is_dirty`、bounds、离散标记 |
| `Skills` / `Skill`（`components/skills.py:13-135`） | `Skill` 是带 `definition_id/display_name/description` 的 GameObject 组件；`Skills` 是 `dict[skill GameObject, Stat]`，技能 Stat 固定 bounds (0,255) |
| `Traits` / `Trait`（`components/traits.py:17-235`） | `Traits` 持 `OrderedSet[特质 GameObject]` 与当前冲突 ID 集；`Trait` 持 `definition_id/display/description/effects/conflicting_traits` 并负责 apply/remove |
| `Relationships` / `Relationship`（`components/relationship.py:20-251`） | 关系 GameObject 带 `owner/target`；角色 `Relationships` 是 `incoming/outgoing` 映射 |
| `SocialRules` / `SocialRule`（`relationship.py:254-328`） | 规则含 `preconditions: list[Precondition]`、`effects: list[Effect]`、`is_outgoing`、`source`（用于撤销） |
| `FrequentedLocations` / `FrequentedBy`（`components/location.py:19-135`） | 双向有序集合，维护“谁常去哪”与“谁常来我这” |
| `LocationPreferences`（`location.py:169-229`） | 规则列表，`score_location()` 带否决的算术平均 |
| `Occupation`（`components/business.py:18-81`） | `job_role(JobRole), business(GameObject), start_date(SimDate)` |
| `Business`（`business.py:83-221`） | `name, owner_role, employee_roles(JobRole→剩余名额), district, owner, employees`；标签组件 `OpenToPublic/PendingOpening/ClosedForBusiness/OpenForBusiness`；`Unemployed(timestamp)` |
| `JobRole`（`business.py:261-318`） | `display_name, description, job_level, requirements(前置条件), effects, monthly_effects, definition_id` |
| `District`（`components/settlement.py:14-191`） | `name, description, settlement, population, residential_slots, business_slots, businesses, residences` |
| `Settlement`（`settlement.py:194-271`） | `name, districts`；`population` 为各区分总和 |
| `ResidentialUnit`（`components/residence.py:14-129`） | `building, district, owners(OrderedSet), residents(OrderedSet)` |
| `ResidentialBuilding`（`residence.py:132-170`） | `district, residential_units` |
| `Resident`（`residence.py:172-198`） | 角色组件，持 `residence(GameObject)` |
| `Vacant`（`residence.py:200`） | 空置单元标签 |
| `CharacterSpawnTable/BusinessSpawnTable/ResidenceSpawnTable`（`components/spawn_table.py:26-228`） | 内部是 `polars.DataFrame`；字段见 6.4 |
| `PersonalEventHistory`（`life_event.py:351-386`） | `list[LifeEvent]` 按发生顺序；`to_dict()` 只序列化 `event_id` 列表 |

### 6.2 Stat 与修正器算法

`Stat` 借鉴了常见 RPG 属性教程（`stats.py:1-10` 注释），实现“基础值 + 有序修正器 + 脏标记懒重算”：

```python
# src/neighborly/components/stats.py:169-201（节选）
def recalculate_value(self) -> None:
    final_value = self._base_value
    sum_percent_add = 0.0
    for i, modifier in enumerate(self._modifiers):
        if modifier.modifier_type == StatModifierType.FLAT:
            final_value += modifier.value
        elif modifier.modifier_type == StatModifierType.PERCENT_ADD:
            sum_percent_add += modifier.value
            if i + 1 >= len(self._modifiers) or self._modifiers[i + 1].modifier_type != StatModifierType.PERCENT_ADD:
                final_value *= 1 + sum_percent_add
                sum_percent_add = 0
        elif modifier.modifier_type == StatModifierType.PERCENT_MULTIPLY:
            final_value *= 1 + modifier.value
    self._value = final_value
    if self._is_bounded:
        self._value = max(self._min_value, min(self._max_value, self._value))
    if self._is_discrete:
        self._value = float(math.trunc(self._value))
    self._is_dirty = False
```

修正器按 `order` 升序排序；默认 `order = int(modifier_type)`，即 FLAT=100 → PERCENT_ADD=200 → PERCENT_MULTIPLY=300（`stats.py:222-257`）。`base_value` 的 setter 与 `add_modifier/remove_modifier` 会把 `_is_dirty` 置真，`value` 读取时重算。`normalized` 仅对有界属性可用 `(value-min)/(max-min)`，无界属性会抛 `ValueError`（`stats.py:203-209`）——关系上的 `compatibility/romantic_compatibility` 就是无界属性（`helpers/relationship.py:48-49`），因此它们只用 `.value`，从不需要归一化。属性表是角色通用的 `boldness/stewardship/sociability/attractiveness/intelligence/reliability/fertility/health/health_decay`，其中前六项初始随机 0..255 离散（`defs/defaults.py:648-689`）。

### 6.3 内容定义模型（Pydantic）与定义编译器

所有可编写内容继承 `ContentDefinition(pydantic.BaseModel)`，共有字段：`definition_id: str`、`variants: list[dict]`、`extends: list[str]`、`is_template: bool`、`tags: set[str]`（`defs/base_types.py:35-47`）。各具体定义补充自己的字段与抽象 `instantiate(...)` 方法，构成“抽象工厂”：

- `DistrictDef`（`base_types.py:122-182`）：`name, name_factory, description(Deprecated), business_types, residence_types, character_types, business_slots, residential_slots`；条目类 `DistrictDefBusinessEntry/ResidenceEntry/CharacterEntry` 均含 `with_id/with_tags/spawn_frequency`，后两者另有 `max_instances/min_population`，并用 `@pydantic.model_validator` 强制“id 与 tags 至少给一个”（`base_types.py:50-112`）。
- `SettlementDef`（`:303-339`）：`display_name, name_factory, districts: list[SettlementDefDistrictEntry]`。
- `ResidenceDef`（`:346-394`）：`display_name, spawn_frequency, residential_units, required_population, max_instances`，属性 `is_multifamily = residential_units > 1`。
- `CharacterDef`（`:467-516`）：`first_name_factory, last_name_factory, sex, species, traits, skills, stats`；其中 `CharacterDefTraitEntry`、`CharacterDefSkillEntry`（`with_id/with_tags/value/value_range`）、`CharacterDefStatEntry`（`stat/min/max/is_discrete/value/value_range`）。
- `JobRoleDef`（`:519-566`）：`display_name, description, job_level, requirements, effects(Deprecated), monthly_effects(Deprecated 注释但仍在用), stat_modifiers, periodic_stat_boosts, periodic_skill_boosts`。
- `BusinessDef`（`:576-629`）：`name, name_factory, owner_role, employee_roles: dict[str,int], traits, open_to_public, spawn_frequency, min_population, max_instances`。
- `TraitDef`（`:229-276`）：`display_name, description, effects, stat_modifiers, skill_modifiers, conflicts_with, spawn_frequency, inheritance_chance_single, inheritance_chance_both`。`DefaultSpeciesDef` 继承 `DefaultTraitDef` 并追加年龄与寿命字段（`defs/defaults.py:111-141`），所以物种可以复用特质的全部 effect 机制。
- `SkillDef`（`:185-218`）：仅 `display_name, description`。

**生成选项**（`*GenOptions` Pydantic 模型）用于实例化时覆盖：`CharacterGenOptions(first_name,last_name,age,life_stage,traits)`、`DistrictGenOptions(name)`、`SettlementGenOptions(name)`、`BusinessGenOptions(name)`、`ResidenceGenOptions`（`base_types.py:115-119, 296-300, 342-343, 452-464, 569-573`）。其中 `CharacterGenOptions.age` 目前未被 `DefaultCharacterDef` 读取（只读 `life_stage`，`defs/defaults.py:533-570`），属于“声明了但未接线”的字段。

**定义编译器** `compile_definitions`（`defs/definition_compiler.py:26-118`）在初始化时做三件事（对应文件头注释）：

1. **继承 `extends`**：递归编译父定义，把父定义的 `model_dump(exclude_unset=True)` 合并进当前定义，父标签并入标签集合（`:70-88`）。
2. **变体 `variants`**：每个变体必须带 `name`，以 `父ID.变体名` 生成新定义 ID，变体字段覆盖基础字段并合并标签（`:94-118`）。
3. **标签叠加**：子定义标签 = 父标签 ∪ 自身标签 ∪ 变体标签。编译后清空 `extends/variants`。

配合 `tags` 的是 `helpers/content_selection.py:10-57` 的 `get_with_tags(options, tags)`：以 `~` 前缀表示可选标签，其余为必需标签；先筛出满足所有必需标签的条目，再优先取命中可选标签最多者（同分全部返回）。测试见 `tests/test_tag_selection.py` 与 `tests/test_settlement.py:40-140`。这使地区/聚落可以用“标签查询”代替硬编码 ID 来组织内容，例如 `tests/data/settlements.json` 中第一个地区写 `with_tags: ["urban","suburban"]`。

### 6.4 生成表（Polars DataFrame 组件）

三类生成表都在 `components/spawn_table.py` 中：

- `CharacterSpawnTable`：列 `name(str), spawn_frequency(int)`；
- `BusinessSpawnTable`：列 `name, spawn_frequency, max_instances, min_population, instances`，提供 `increment_count/decrement_count`（用 `DataFrame.with_columns(pl.when(...).then(...))` 返回新表，`spawn_table.py:110-136`）；
- `ResidenceSpawnTable`：列 `name, spawn_frequency, required_population, is_multifamily, instances, max_instances`。

选择算法统一为：`spawn_table.table.filter(条件).then rng.choices(population=names, weights=spawn_frequency, k=1)`（`systems.py:144-159, 179-194, 315-329`）。用 Polars 存这样的小表（通常几行到几十行）在性能上没有明显必要性，更像是“统一数据面”与作者偏好；这是可替换的实现细节（`[归纳]`）。

### 6.5 事件与历史的数据模型

- `EventRole`（`attrs.define`，`life_event.py:37-53`）：`name, gameobject, log_event=False`；`to_dict()` 只输出角色名与 `gameobject.uid`。
- `EventRoleList`（`life_event.py:56-156`）：保序列表 + 按名索引的 `_sorted_roles`，支持 `get_all/get_first/get_first_or_none/__getitem__`。
- `LifeEvent`（`life_event.py:223-348`）：继承 `Event`（`ecs.py:160-207`，有全递增 `event_id` 与比较运算）；字段 `_timestamp: SimDate`、`_roles: EventRoleList`、`_data: dict`（构造时的额外 kwargs，如 `reason="died"`、`is_owner=True`）。子类需实现 `execute()`、`instantiate(subject, **kwargs)`、`__str__()`，可选覆写 `base_probability`（默认 0.5）与添加 `@event_consideration` 方法。`to_dict()` 输出 `event_id, event_type, timestamp, roles` —— **不含 `_data`**，因此 `reason`、`is_owner` 等附加数据在 JSON 导出中丢失（`life_event.py:333-339`）。
- `PersonalEventHistory`（`life_event.py:351-386`）：挂在角色与企业上（`defs/defaults.py:499, 799`），存 `LifeEvent` 对象引用列表；`to_dict()` 只输出 `{"events": [event_id,...]}`，需要与全局历史按 ID 关联。
- `GlobalEventHistory`（`life_event.py:444-473`）：资源，`dict[event_id, LifeEvent]`，保插入顺序；`to_dict()` 逐事件 `to_dict()`。
- `EventConsiderations`（`life_event.py:389-441`）：资源，`dict[事件类型, OrderedSet[函数]]`，供第三方追加考虑项。
- `Event` 监听器（`ecs.py:1102-1180`）：按类型与全局两张 `OrderedSet`，同步回调；`EventManager.get_next_event_id()` 为构造出的每个事件（包括未派发的）分配 ID。

### 6.6 容器与 ID 选型小结

- 实体 ID：`esper` 生成的递增 int；无回收池（destroy 后 ID 不复用，`ecs.py:1323-1335` 直接 `delete_entity` 并从字典删除）。
- 组件数据：Python `dict`（属性、技能按字符串/对象键）、`OrderedSet`（特质、常去地点、住民、监听器；依赖 `ordered-set` 库以同时保序与 O(1) 去重）、`list`（角色子节点、关系规则、个人事件史）、`pl.DataFrame`（生成表与导出分析）。
- 内容库：`dict[str, 定义]` + `dict[str, 类型]`（同名类型反射，`libraries.py:40-118`）。
- 关系索引：两端各一个 `dict[GameObject, GameObject]`，`GameObject.__hash__` 为 `uid`（`ecs.py:595-596`），因此字典查找即按 ID。规模上是 O(E) 的稠密关系图（每个已认识的角色对都有两条关系对象），没有剪枝/稀疏化机制；长跑后关系对象数量可能显著增长（`[推断]`）。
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
## 15. 架构自测：十个必须能回答的问题

本节用问答形式压缩前文结论并补齐“迁移时最常被问到”的工程问题；每题均给出源码锚点，答题依据来自第 1–14 章的精读。

### Q1. 从入口到“第一帧模拟”的完整调用链是什么？

以 `samples/sample.py:58-111` 为例：(1) `main()` 构造 `Simulation(SimulationConfig(seed=..., settlement="basic_settlement", logging=...))`；(2) `Simulation.__init__` 设置配置、创建 `World()`、调用 `random.seed(seed)`，然后依次执行 `_init_resources()`（注册 `SimulationConfig/random.Random/SimDate/DataTables/各 Library/EffectLibrary/SkillLibrary/PreconditionLibrary/LifeEventLibrary/Tracery/GlobalEventHistory/EventConsiderations`，`simulation.py:122-146`）、`_init_systems()`（先添加 `InitializationSystems/DataCollectionSystems/EarlyUpdateSystems/UpdateSystems/LateUpdateSystems` 五个顶层组，再把 9 个初始化系统与 13 个更新系统分别挂组，`simulation.py:148-225`）、`_init_effects()`（4 种 Effect）、`_init_preconditions()`（6 种 Precondition）、`_init_traits()`（20 余条状态/关系特质，`simulation.py:227-463`）、`_init_logging()`；(3) 脚本调用 7 个 `load_*` 把 `tests/data/*.json` 填入各库，再调用 `default_events/default_traits/default_character_names/default_settlement_names` 的 `load_plugin(sim)`；(4) 进入 `for _ in range(years*12): sim.step()`，第一个 `step()` 调用 `World.step()`（`ecs.py:1537-1540`）→ `GameObjectManager.clear_dead_gameobjects()` → `SystemManager.update_systems()`（`ecs.py:1003-1005`）→ `SystemGroup.on_update` 遍历五个顶层组（`ecs.py:875-887`）；其中 `InitializationSystems.on_update` 先跑完子节点再 `set_active(False)`（`systems.py:87-90`），依次编译/实例化特质、职业、技能与五类定义，最后 `InitializeSettlementSystem.on_update` 用配置中的聚落定义调用 `create_settlement` 生成聚落与地区（`systems.py:105-120`、`defs/defaults.py:335-377`）；随后同一 tick 的 `UpdateSystems` 跑生成、老化、事件等系统；`World.step()` 返回后 `Simulation.step()` 调 `self.date.increment_month()`（`simulation.py:511-514`）。若显式调用 `sim.initialize()`，则只执行 `InitializationSystems.on_update(world)` 并停用该组，不推进日期（`simulation.py:501-509`）。

### Q2. 一次 tick/step 的状态变化顺序与系统依赖是什么？

顺序：**清理上一步标记销毁的实体 → 系统树自顶向下执行 → 系统全部结束后日期 +1 月**。`World.step` 第一行 `clear_dead_gameobjects()`（`ecs.py:1539`）只处理 `_dead_gameobjects` 队列（`ecs.py:1323-1335`）；顶层组顺序为 `InitializationSystems → DataCollectionSystems → EarlyUpdateSystems → UpdateSystems → LateUpdateSystems`（`simulation.py:151-155`）。`UpdateSystems` 内按注册顺序执行（`simulation.py:186-225`）：`SpawnNewResidentSystem`（先尝试让新居民入住已有 `Vacant` 单元）→ `SpawnResidentialBuildingsSystem`（再按槽位/人口门槛补建住宅，因此新住宅通常要到下个月才可能有人入住）→ `SpawnNewBusinessesSystem`（建带 `PendingOpening` 的企业）→ `UpdateFrequentedLocationSystem`（补常去地点）→ `AgingSystem`（年龄 +1/12、生命阶段事件）→ `HealthDecaySystem`（健康 −`health_decay/12`）→ `ChildBirthSystem`（处理到期妊娠）→ `MeetNewPeopleSystem`（共享地点相识）→ `LifeEventSystem`（每人至多一个事件）→ `PassiveReputationChange` → `PassiveRomanceChange` → `JobRoleMonthlyEffectsSystem` → `DeathSystem`（健康 ≤0 触发 `Death`）。依赖关系均为隐式：例如 `StartANewJob` 只扫描 `Business+OpenForBusiness+Active`，必须等到 `StartBusiness` 为某企业加上 `OpenForBusiness`；`DeathSystem` 放在最后是为了让同月的老化/疾病/事件结果在同一步统一结算死亡；`LifeEventSystem` 放在 `ChildBirthSystem` 与 `MeetNewPeopleSystem` 之后，使新出生与新人脉在当月即可参与事件。`SystemGroup.add_child` 按 `priority` 降序排序（`ecs.py:844-855`），但 `SystemManager.add_system` 挂入组时未传 priority（`ecs.py:930`），故“注册顺序=执行顺序”。没有显式声明式依赖图或每 N tick 调度器。

### Q3. 新增元素/物种/建筑/物品/事件分别要改哪些文件、走什么注册或数据流程？

- **角色/地区/聚落/住宅/企业/职业/技能/特质/物种**：写成 JSON（或 YAML）顶层字典 `{id: params}`，用对应 `load_characters/load_districts/load_settlements/load_residences/load_businesses/load_job_roles/load_skills/load_traits` 加载（`loaders.py:31-227`）；物种写在 traits 文件中并设 `"definition_type": "DefaultSpeciesDef"`（`plugins/data/traits.json`、`defs/defaults.py:111-141`）；加载后由 `InitializationSystems` 的 `Compile*DefsSystem` 与 `Instantiate*System` 编译/实例化（`systems.py:356-481`）。若要自定义字段或默认组件，需派生 `*Def`（`defs/base_types.py`）并注册定义类型 `library.add_definition_type(...)`（`libraries.py:81-93`）。
- **新特质效果/前置条件类型**：写 `Effect`/`Precondition` 子类并实现 `instantiate(world, params)`，然后 `EffectLibrary.add_effect_type(cls)` / `PreconditionLibrary.add_precondition_type(cls)`（`effects/base_types.py:13-39`、`preconditions/base_types.py:13-53`、`simulation.py:227-261`）；之后即可在 JSON 的 `effects`/`preconditions` 中以 `"type": 类名` 引用。
- **新人生事件**：必须写 Python `LifeEvent` 子类（实现 `__init__` 绑定 `EventRole`、`execute()`、`instantiate(subject)`、考虑函数、`__str__()`），再调用 `register_life_event_type(sim, Cls)` 加入 `LifeEventLibrary`（`life_event.py:223-348`、`loaders.py:229-233`、`plugins/default_events.py:1900-1919`；文档 `docs/source/life_events.rst` 给出完整模板）。
- **新系统**：写 `System` 子类并 `sim.world.system_manager.add_system(system, system_group=UpdateSystems/EarlyUpdateSystems/LateUpdateSystems/DataCollectionSystems)`（`ecs.py:902-938`、`simulation.py:151-155`）；阶段组是固定的，不能在 `UpdateSystems` 内指定插入点（除非改 `add_system` 传 priority）。
- **物品/库存**：2.5.0 **没有**物品、库存、装备、制作或资源产出系统（`src/` 中无 `Inventory/Item` 组件或系统；`CHANGELOG.md:192` 前后显示 2.0 大幅精简，实验性 Inventory 不在当前版本）。新增需：定义 `ItemDef` + `Inventory` 组件 + 获取/消耗事件 + 可能的月度系统，并复用 `EffectLibrary/PreconditionLibrary` 扩展物品效果。

### Q4. 典型智能体从“感知”到“行动/完成”的完整决策链是什么？

Neighborly 没有独立的感知/规划/执行模块；“感知”发生在每个事件的 `instantiate(subject)` 内的世界查询，“行动选择”发生在 `LifeEventSystem`，“完成”由 `execute()` 与后续月份系统/事件完成。以“失业→找到工作”为例：(1) **感知**：`LifeEventSystem.on_update` 对每个 `Active+Character` 遍历 `LifeEventLibrary` 全部事件类型并调用 `event_type.instantiate(character.gameobject)`（`systems.py:802-818`）；在 `StartANewJob.instantiate` 中，若主体无 `Occupation`，就查询 `world.get_components((Business, OpenForBusiness, Active))`，`rng.shuffle` 后逐企业取 `business.get_open_positions()`，并对每个岗位执行 `job_role.check_requirements(subject)`（`plugins/default_events.py:174-198`）；找到第一个合格岗位就构造事件实例并绑定 `subject/business/job_role` 三个角色（`:48-58`）。(2) **评估**：`get_probability()` 收集类上 `@event_consideration` 方法（`number_children_consideration`、`boldness_consideration`、`reliability_consideration`、`time_unemployed_consideration`、`relationship_with_owner`、`life_stage_consideration`、`retired_consideration`）及外部 `EventConsiderations`，按“基率 + 正分，0 否决，负分忽略，除以项数”求均值（`plugins/default_events.py:60-139`、`life_event.py:288-318`）。(3) **选择**：若概率 ≥ `EVENT_PROBABILITY_THRESHOLD=0.5`，加入候选池，最后 `rng.choices(population=choices, weights=probabilities, k=1)` 抽一个（`systems.py:816-835`）。(4) **执行**：`chosen_event.dispatch()` 先通知事件监听器，再把事件追加到角色与企业的 `PersonalEventHistory`、写入 `GlobalEventHistory`、打印日志，最后 `execute()`：加 `Occupation(business, job_role, start_date)`、把企业加入常去地点、移除 `Unemployed`、若企业有业主则建立 boss/employee 关系特质、与现有员工建立 coworker 特质、`business_comp.add_employee(character, job_role)`（`plugins/default_events.py:141-172`、`life_event.py:320-331`）。(5) **后续**：此后每月 `JobRoleMonthlyEffectsSystem` 执行该职业的 `monthly_effects`（如 `IncreaseSkill`，`systems.py:892-906`）；`JobPromotion/FiredFromJob/Retire` 等事件会在之后的月份重新走同一决策链。全程没有“意图记忆”或“任务列表”；如果当月未抽中任何事件，角色本月无行为。

### Q5. 实体如何存储、索引、查找、销毁？

- **存储**：`GameObjectManager` 持有 `esper.World` 与 `dict[int, GameObject] _gameobjects`（`ecs.py:1183-1206`）；每个实体 ID 由 `esper.World.create_entity()` 生成（`:1243`），`GameObject` 只是带 ID、名字、父子关系与组件类型列表的 Python 门面对象（`:210-260`）；组件实例存放在 esper 内部按实体的映射中（`add_component` 调 `_component_manager.add_component(uid, component)`，`ecs.py:354-355`）。
- **索引**：组件类型→实体集合由 esper 维护，查询走 `World.get_component(type)` / `World.get_components((T1, ..., T8))`（`ecs.py:1393-1535`，最多 8 个组件类型的类型重载）；此外关系图在角色 `Relationships.outgoing/incoming` 字典中索引（`components/relationship.py:65-251`），常去关系在 `FrequentedLocations/FrequentedBy` 有序集合中双向索引（`components/location.py:19-135`），父子层级用 `children: list[GameObject]` 与 `parent` 引用（`ecs.py:236-239, 463-486`）。没有空间/网格索引，没有组件变更通知或查询缓存（每次 `get_components` 返回新列表）。
- **查找**：`GameObjectManager.get_gameobject(id)` 直接查字典（`ecs.py:1262-1278`）；`get_component/get_components` 由 esper 按实体与类型查；业务代码常用 `get_relationships_with_traits(obj, *traits)`（遍历外向关系字典 + 特质集合判断，`helpers/relationship.py:144-167`）与 `world.get_components((...Active))` 过滤活跃实体（几乎每个系统都带 `Active`，如 `systems.py:197-199, 249-253, 548-552, 802`）。
- **销毁**：两段式——`GameObject.destroy()` → `GameObjectManager.destroy_gameobject()`：记入 `_dead_gameobjects` 队列、`deactivate()`（递归去掉 `Active`）、递归销毁子节点、逆序移除全部组件（`ecs.py:562-564, 1295-1321`）；真正清理发生在**下一步** `World.step()` 开头的 `clear_dead_gameobjects()`：从 `_gameobjects` 删除、解除父子关系、若仍有组件则 `delete_entity`（`:1323-1335`）。由于 `destroy_gameobject` 已移除全部组件，`len(get_components()) > 0` 条件通常为假，esper 实体的显式删除分支基本不执行（`[归纳]`，见第 12 章）。实际业务中死亡/离场走 `deactivate()` 而非 `destroy()`（`events/defaults.py:49, 491`），因此实体与历史永久留存；只有 `destroy_relationship` 辅助函数会销毁关系对象（`helpers/relationship.py:119-141`，核心流程未调用）。

### Q6. 寻路/空间查询怎么做、复杂度与缓存如何？

**没有寻路与空间查询**：Neighborly 明确不建模实体位置（`README.md:51`、`docs/source/location-preferences.rst:6`），1.x 的网格地图、日程与 `OperatingHours` 在 2.0 被移除（`CHANGELOG.md:133, 210-211`）。空间被抽象为“角色常去地点集合”和“地点被谁常去”的双向有序集合（`components/location.py:19-135`），由 `helpers/location.py` 成对维护；唯一“空间性”的计算是：

- `UpdateFrequentedLocationSystem.on_update`（`systems.py:538-569`）：每月对每个 `Active+FrequentedLocations+LocationPreferences+Character` 且 `life_stage >= YOUNG_ADULT` 的角色，若 `len(frequented_locations) < ideal_location_count(4)`，调用 `score_locations(character)`——遍历全世界的 `Business+OpenToPublic+Active`，逐个 `score_location`（遍历该角色全部 `LocationPreferenceRule`，每条规则检查前置条件，按“基础 0.5、正分累加、0 否决、负分忽略、算术平均”返回分数，`components/location.py:193-226`），丢弃 `< 0.4` 的地点，然后 `rng.choices(population=locations, weights=scores, k=places_to_find)` 补齐并去重加入（`systems.py:554-569`）。复杂度约为 `O(角色数 × 公开企业数 × 规则数)`/月，无缓存，角色每月都会重算直到凑满 4 个地点。
- `MeetNewPeopleSystem.on_update`（`systems.py:848-889`）：每月对每个角色以 `sociability.normalized` 概率触发，遍历其常去地点，再遍历每个地点的 `FrequentedBy` 集合，统计“尚未建立关系”的候选人->共享地点计数，最后以该计数为权重抽 1 人建立双向关系并把计数加到双方 `interaction_score`。复杂度 `O(常去地点数 × 地点常客数)`/角色/月。

没有四叉树/网格哈希/邻域查询/距离计算/寻路算法，也没有可调 LOD 或缓存策略。

### Q7. 世界如何生成、随机性/种子如何管理？

- **生成**：不是地形/生态生成，而是“聚落社会装配”：`DefaultSettlementDef.instantiate` 按 `districts` 条目（`with_id` 或 `with_tags` 标签筛选）创建地区，`DefaultDistrictDef.instantiate` 创建地区并为它构造三张生成表（`business_types/residence_types/character_types`，`with_tags` 时 `rng.choice` 选一个定义，`defs/defaults.py:189-318`）；`DefaultResidenceDef.instantiate` 在住宅建筑下挂 `residential_units` 个带 `Vacant` 的 `ResidentialUnit` 子对象（`:380-409`）；此后每个月的系统逐步生成住宅、居民（空置单元 0.5/月权重生命阶段 `(5,2,1)`）、企业（`PendingOpening`），人口上限由地区槽位与住宅单元决定；角色姓名/描述由 Tracery 从种子化语法生成（`tracery.py:24-65`、`defs/defaults.py:412-452`）。
- **随机性**：`SimulationConfig.seed: Union[str,int]` 默认 `random.randint(0, 9999999)`（`config.py:34`）；构造 `Simulation` 时 `random.seed(seed)` 供第三方库使用，并创建独立资源 `random.Random(seed)`；`Tracery(self._config.seed)` 给 Grammar 单独 `seed`（`simulation.py:113, 125, 144`，`tracery.py:24-29`）。所有系统/事件都从 `world.resource_manager.get_resource(random.Random)` 取 `rng` 再做 `random/choices/choice/shuffle/randint/uniform`（如 `systems.py:113, 246, 541, 627, 849`、`defs/defaults.py:479, 537, 613`、`plugins/default_events.py:303, 446`）。`rg` 检查 `src/` 中除 `config.py:34` 默认种子与 `simulation.py:113` 播种外无直接全局 `random.*` 调用。`BatchRunner` 每次 `factory()` 新建 `Simulation`，种子由用户工厂决定。
- **确定性边界**：单进程顺序执行 + 固定种子可复现同一事件序列（前提是内容库迭代顺序、Python dict/OrderedSet 顺序、esper 实体查询顺序稳定、依赖版本固定）；跨 Python/库版本未保证（`[推断]`）。

### Q8. 存档/读档/版本迁移覆盖哪些状态、如何保证一致？

- **仅导出，无读档**：`Simulation.to_json(indent)` 输出 `{seed, gameobjects:{uid: GameObject.to_dict()}, events: GlobalEventHistory.to_dict(), data_tables: DataTables.to_dict()}`（`simulation.py:516-546`）；`GameObject.to_dict()` 为 `{id,name,active,parent,children,components:{类名:组件to_dict()}}`（`ecs.py:566-585`）。没有 `from_json/load_game` 或定义/库的反序列化，也没有快照回放 API。
- **覆盖范围**：种子、全部当前与失活实体及其组件可导出的字段、全局事件史（事件 `event_id/event_type/timestamp/roles{name,gameobject}`）、遍历采样表 `DataTables`。**未覆盖**：`LifeEvent._data`（`reason/is_owner` 等，`life_event.py:333-339`）、`Species/LocationPreferences/SocialRules/SpawnTable` 等的空 `to_dict()`（`character.py:62-63`、`location.py:228-229`、`relationship.py:327-328`、`spawn_table.py:58-59`）、`PersonalEventHistory` 仅存事件 ID 列表（`life_event.py:378-379`）、`SimDate` 当前日期、RNG 内部状态、系统/监听器/`EventConsiderations`、内容定义库与已加载插件清单（因此无法凭空还原模拟状态）。
- **版本迁移**：无 `schema_version` 或迁移脚本；`CHANGELOG.md` 记录 2.0/2.5 多次破坏性格式变更且项目已归档（`README.md:29-30`、`CHANGELOG.md:11, 128-140`）。导出的一致性主要靠“导出时遍历同一 `World`、事件入史在 `dispatch` 中同步完成”来保证，但若在 `execute()` 抛异常会留下“事件已入史、状态未改”的半状态（`life_event.py:320-331`）。

### Q9. 最大性能瓶颈在哪、作者用什么手段缓解（证据）？

- **第一瓶颈**：`LifeEventSystem` 的“每角色 × 每事件类型 `instantiate`”全量扫描（`systems.py:806-818`）。17 个事件类型中，`StartANewJob` 每次查询全世界的 `Business+OpenForBusiness+Active` 并打乱/遍历空岗（`plugins/default_events.py:179-198`），`StartBusiness` 每次查询所有 `PendingOpening` 企业（`:296-314`），关系类事件遍历主体的 `outgoing`（`:427-443` 等），`GetMarried` 还会把 `dating` 关系 `shuffle`（`:528-540`）；加上长跑后失活实体、关系对象与关系图的 O(E) 增长（死亡/离场不销毁，`events/defaults.py:47-50, 486-492`），角色数越多成本近似超线性。
- **第二瓶颈**：每月每个活跃系统都执行 `world.get_components((...))`（无缓存、返回新列表，`ecs.py:1529-1535`），例如 `UpdateFrequentedLocationSystem` 对每个角色循环全世界 `OpenToPublic` 企业（`systems.py:528-536`）；`HealthDecaySystem/PassiveReputationChange/PassiveRomanceChange` 每月遍历全部角色/关系（`systems.py:612-618, 626-672`）。`GameObject.get_component` 走 esper 字典查询（`ecs.py:402-407`），频繁 `get_stat/get_relationship` 有常数开销；`get_relationships_with_traits` 线性扫描度数（`helpers/relationship.py:161-167`）。
- **作者的缓解手段（有据可查）**：① 月步进替代日/时步进（`datetime.py`、`simulation.py:511-514`）；② 砍掉位置/网格/日程/营业时间，改用常去地点（`README.md:51`、`docs/source/location-preferences.rst:49-52`、`CHANGELOG.md:133, 210-211`）；③ 每角色每月至多 1 个事件 + 0.5 阈值预筛（`systems.py:795, 816-835`）；④ 用 `random.Random` 资源统一随机、少建实体；⑤ 关键数值走 `Stat` 懒重算（`components/stats.py:92-97, 169-201`）；⑥ 用 Polars 做生成表过滤与导出分析（`systems.py:144-159`、`data_analysis.py:558-634`）；⑦ 用 `__slots__` 减少 Python 对象字典开销（`ecs.py:217-226`、`config.py:13` 等）。**仓库没有基准测试或 profiling 代码**；README 的“hundreds of years … within minutes”（`README.md:35`）只是 `[自述]`，未在仓库内提供可复现数据。
- **自研可加的改进（`[推断]`）**：按事件所需组件的索引/条件表预筛候选事件；对 `instantiate` 中的世界扫描做每月缓存（活跃企业列表、空岗索引）；事件冷却与按人口 LOD 分频；关系图剪枝与失活实体归档；对“无变化”的角色使用事件调度轮盘而非全量枚举。

### Q10. 若要在该项目上加“上帝权力/新玩法”，最小侵入扩展点在哪？

Neighborly 没有“玩家输入/命令”层，但组件 + 事件 + 资源模型让“上帝权力”可等价为“外部脚本构造组件/事件并派发”。按侵入度从低到高：

1. **只改数据（零代码）**：在 JSON/YAML 增加特质（`effects` 里组合 `StatBuff/AddSocialRule/AddLocationPreference/IncreaseSkill`）、职业月效果、地区生成表、角色定义、Tracery 名字；用 `load_*` 加载即可（`loaders.py:31-227`、`effects/effects.py`）。例：给某地区加“魔法学院”企业 + 新职业 + 每级需要的技能（注意技能门槛缺陷第 12 章）。
2. **追加考虑项（不改事件源码）**：插件中写 `EventConsiderations.add_consideration(SomeEvent, fn)` 给既有事件加概率项或否决（`life_event.py:389-441`）；这是调整既有行为最轻的钩子。
3. **新增 Effect/Precondition 类型**：写子类 + `EffectLibrary.add_effect_type / PreconditionLibrary.add_precondition_type`（`libraries.py:191-193, 222-224`），即可在 JSON 中使用新规则积木。
4. **新增人生事件**：写 `LifeEvent` 子类（`__init__` 绑 `EventRole`，`execute` 改世界，`instantiate` 找对象，考虑函数与 `__str__`）并 `register_life_event_type(sim, Cls)`（`loaders.py:229-233`、`plugins/default_events.py:1900-1919`）。事件也可以绕过 `instantiate` 由外部直接构造并 `dispatch()`（文档 `docs/source/life_events.rst` 明确说明“若不想被系统直接触发就令 instantiate 返回 None”，`events/defaults.py` 中的结构性事件即如此），这正是“上帝事件/剧情脚本”的最小入口。
5. **新增系统**：写 `System` 子类挂到空组 `EarlyUpdateSystems`（在生命周期/事件之前）或 `LateUpdateSystems`（在一切之后、日期递增前）或 `DataCollectionSystems`（采样）；也可通过 `get_system(DeathSystem).set_active(False)` 等停用默认系统（`ecs.py:759-767, 902-938`、`simulation.py:151-155`）。注意 `add_system` 挂入组时不能指定组内位置。
6. **直接改组件/调用 helper**：如创建/移除角色（`create_character`）、加/删特质（`add_trait/remove_trait`）、迁移（`ChangeResidenceEvent`）、驱逐（`DepartSettlement`）、赐予企业（`create_business` + `StartBusiness`）、修改属性（`get_stat(...).base_value`）——这些是最接近“上帝手指/神迹”的操作，通过事件派发能自动进入历史与日志（`helpers/character.py:13-43`、`events/defaults.py:225-318, 474-537`）。
7. **扩展表现/调试**：`add_inspector_section_fn(name, fn, after)` 向检查器插入自定义表格段落（`inspection.py:602-626`）。

**最小侵入结论**：把“新玩法”写成 `LifeEvent` 子类 + 若干 JSON 内容 + 可选的外部考虑项，通常无需改动 `ecs.py/systems.py/simulation.py`；只有需要“每 tick 持续发生的规则”（如资源产出、王国政治、天气）时才新增 `System`。真正的“玩家命令/输入层、任务队列、UI/渲染、网络同步、存档读档”在当前仓库中均不存在，需要自研补齐（见第 11.4 节与第 14 章）。
