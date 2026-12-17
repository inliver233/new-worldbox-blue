# 27-neighborly 精炼摘要

- 项目：Neighborly | 来源：https://github.com/ShiJbey/neighborly | commit：`1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3`（2026-04-07 归档提交） | 许可证：MIT
- 技术栈：Python ≥3.8、自研 ECS（基于 `esper`）、`pydantic` 内容定义、`polars` 生成表与 SQL 分析、`tracery3` 文本生成、`PyYAML`、`attrs`、`tabulate`、`tqdm` | 规模：125 个文件（68 个 `.py`），`src/` 13,990 行、`tests/` 1,020 行、`docs` rst 2,171 行；14 个 JSON 约 362 KB（姓名表占大头）
- 架构范式：混合——Python 自研 ECS（GameObject/Component/SystemGroup/Resource/同步事件总线）+ 数据驱动 Pydantic 定义与抽象工厂 + 可逆效果/前置条件积木 + 同步事件派发 + Python 插件（`load_plugin(sim)`）
- 一句话定位：单聚落、月度步进、低拟真（无坐标、无日程）的智能体社会模拟框架，用“概率考虑式人生事件”生成数代人的结构化事件史，供涌现叙事研究与数据/游戏内容生产（`README.md:23-25`、`src/neighborly/__init__.py:1-8`）
- 成熟度：**归档/半成品**。README 顶部声明 2026-04-07 起不再维护（`README.md:11-12`）；CHANGELOG 停在 2.5.0（2024-03-24）；2.0 曾推倒重写并移除 Goal system、网格地图、服务器、Routine/OperatingHours；多处定义字段/文档与实现脱节、多个潜在缺陷无回归测试（详见 REPORT 12 章与 `DEEP_DIVE_code_review.md`）

## 五大精华

1. **事件即行为（概率考虑式人生事件）**：`LifeEvent` 子类实现 `instantiate(subject)`（硬资格+角色绑定）、`@event_consideration`（倾向分）、`execute()`（改世界）与 `__str__()`；唯一系统 `LifeEventSystem` 每月对每个活跃角色枚举已注册事件类型，用 `get_probability()` 的“带否决算术平均”（`>0` 累加、`0` 否决、`<0` 忽略，基率计一项）打分，≥`0.5` 阈值后加权抽 1 个派发（`src/neighborly/systems.py:782-835`、`src/neighborly/life_event.py:223-348`）。第三方可用 `EventConsiderations` 追加考虑项而不改事件源码（`life_event.py:389-441`）。
2. **有向关系图 + 可逆特质效果束 + 数据化社会规则**：每条人际关系是独立 GameObject（`Relationship(owner,target)` + 5 个属性 + 关系特质 + 社会规则），角色用 `outgoing/incoming` 字典索引（`components/relationship.py:20-328`、`helpers/relationship.py:18-71`）；特质是可逆效果束（`StatBuff/IncreaseSkill/AddLocationPreference/AddSocialRule`），`Traits.add/remove` 保证 apply/remove 可逆（`components/traits.py:87-107, 148-202`、`effects/effects.py:27-249`）；`traits.json` 用 `AddSocialRule`+`Precondition` 表达了 gullible、性取向吸引、亲属禁忌等社会规范。
3. **历史优先的“事件流”**：`LifeEvent.dispatch()` 固定“监听器 → 写 `PersonalEventHistory`（角色/企业）+ `GlobalEventHistory` + 日志 → `execute()`”（`life_event.py:320-331, 351-473`）；事件带递增 `event_id`、`timestamp`、`roles[{name, entity}]` 与单句 `__str__`。`to_json()` 导出全量游戏对象/事件/数据表，`create_sql_db()` 把组件与事件展成 `events/event_roles` 表供 Polars SQL 查询（`simulation.py:516-546`、`data_analysis.py:128-170, 558-634`）。**没有 Story Sifting 模块**（无模式/过滤器/重要性排序）。
4. **低保真高速：月步进 + 无坐标空间 + 生成表容量**：`SimDate` 仅月/年/累计月（`datetime.py:16-125`）；不建模精确位置，改用 `FrequentedLocations/FrequentedBy` 常去地点集合 + `LocationPreferences` 评分（基础 0.5、阈值 0.4、上限 4），文档明确记录“日程移动拖慢运行故被移除”（`docs/source/location-preferences.rst:49-52`、`systems.py:483-569`、`components/location.py:19-229`）；聚落由 地区槽位 × 住宅单元 × 三张生成表按人口门槛逐步长出（`defs/defaults.py:151-318`、`systems.py:123-353`）。
5. **数据驱动内容管线**：`ContentDefinition{definition_id, extends, variants, is_template, tags}` Pydantic 模型 + 定义编译器（继承合并/变体展开 `父ID.变体名`/标签并集，`defs/definition_compiler.py:26-118`）+ 标签选择（必需/`~`可选，`helpers/content_selection.py:10-57`）+ 抽象工厂 `Default*Def` + `*Library` 定义/实例双层库；插件为 `load_plugin(sim)` 模块（`docs/source/plugins.rst:6-25`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **概率考虑式事件内核**：三件套 + 带否决算术平均 + 阈值/加权抽签 + 外部考虑项注册；必须补冷却/互斥、事件索引与 `data` 序列化（`src/neighborly/life_event.py:288-318`、`src/neighborly/systems.py:782-835`）。
- [Must] **有向关系实体 + 关系属性/特质/社会规则**：不对称情感、关系状态、规则可数据化、创建关系时自动套用并支持按来源撤销（`components/relationship.py:20-328`、`helpers/relationship.py:18-71, 170-194`）。
- [Must] **可逆特质效果束与前置条件积木**：四 Effect/六 Precondition，JSON `"type"` 反射构造；对自研“种族/文化/装备/状态/偏见”统一实现最省事（`components/traits.py:148-226`、`effects/effects.py`、`preconditions/defaults.py`）。
- [Must] **历史优先导出**：全局+个人事件史、ID/时间/角色绑定/单句文本，JSON + Polars SQL 双出口，附可扩展检查器 `add_inspector_section_fn`（`life_event.py:320-473`、`data_analysis.py:558-634`、`inspection.py:579-626`）。
- [Should] **定义编译器 + 标签选择 + 生成表/槽位/人口门槛**：内容复用与聚落增长骨架；建议用稳定类型别名、`content_version`、未知字段报错补齐（`defs/definition_compiler.py`、`helpers/content_selection.py`、`defs/defaults.py:151-318`）。

## 避坑与不要照抄 Top 3

- **声明了字段但不接线、文档与实现脱节**：`DefaultJobRoleDef` 把 `requirements=[]` 硬编码，技能门槛/晋升要求全部失效（`defs/defaults.py:760`、`components/business.py:308-310`）；`TraitDef.inheritance_chance_*`、`stat_modifiers`、`CharacterGenOptions.age/sex`、文档 `max_traits/n_traits` 均未实现；常去地点文档 5 个而代码 4 个（`docs/source/location-preferences.rst:42` vs `systems.py:500`）；物种 `definition_type` 文档写 `species` 实际需 `DefaultSpeciesDef`（`docs/source/characters.rst:37`）。
- **可逆规则与生命周期的一致性漏洞**：`remove_social_rule` 误调 `add_rule`，移除特质后角色仍残留社会规则、之后新建关系会再次套用（`helpers/relationship.py:206`）；业主死亡走 `LeaveJob` 不触发 `BusinessClosedEvent`，形成无主仍在营业的企业（`events/defaults.py:422-435` vs `:496-500`）；`DefaultBusinessDef.initialize_name` 把企业名写成空串（`defs/defaults.py:821-822`）；`clear_dead_gameobjects` 的 `delete_entity` 条件几乎恒假（`ecs.py:1326-1327`）；`LifeEvent.to_dict()` 丢弃 `_data`（`life_event.py:333-339`）。
- **纯概率阈值缺少冷却与互斥**：`GetDivorced`/`BreakUp` 的 `(0.5 + (1 - romance_norm))/2` 恒 ≥0.5，只要有婚姻/恋爱就每月进入候选池；`StartDating` 对已有伴侣仅降至 0.05 权重（出轨），导致高频离婚/分手/多角关系（`plugins/default_events.py:408-417, 619-629, 696-706`、`CHANGELOG.md:110` 也承认曾修 “over reproduction and unwanted polyamory”）。另外离场/死亡只 `deactivate` 不销毁，长跑内存与关系图线性增长。

## 独特亮点（其他项目没有的）

- 把“人生事件”同时做成**行为执行单元 + 角色绑定事件记录 + 人类可读单句**，`GlobalEventHistory`/`PersonalEventHistory` 与 `inspection` 个人史表、Polars SQL 分析天然对齐；`EventConsiderations` 允许外部给既有事件追加概率项（`life_event.py:389-441`）。
- 用**社会规则 + 前置条件 + 可逆 StatModifier** 让“社会规范”（如性取向吸引、亲属禁恋、轻信/多疑）完全数据化，且能按 `source` 精确撤销（`effects/effects.py:180-249`、`plugins/data/traits.json`）。
- **抽象工厂 + 定义编译器**同时支持 `extends/variants/tags` 和 Pydantic 校验，加载错误附带原始 JSON（`libraries.py:107-117`、`defs/definition_compiler.py`）。
- 在低保真约束下做出完整的**劳动力/继承/企业生命周期闭环**（开业→招聘→晋升→解雇→退休继任→关店裁员→失业→离乡，`plugins/default_events.py:829-931`、`events/defaults.py:609-676`），以及**家庭/婚姻/继亲/寡妇/离场连带**关系网维护（`systems.py:684-779`、`events/defaults.py:37-105`）。
- 作者在文档中显式记录了**被砍掉的路线及性能理由**（日程/网格/Goal system，`docs/source/location-preferences.rst:49-52`、`CHANGELOG.md:133-138, 210-211`），对后来者是难得的负面证据。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 用“**事件即行为**”作为宏观/角色层默认范式，但迁移时必补：事件冷却/互斥、按组件/标签的候选索引、每角色每月至多一事的可配节流、`data`/因果链（`parent_event_id`）序列化。
- 用“**有向关系实体 + 可逆效果束 + 数据化社会规则**”统一家族、婚姻、友谊、职场与族群偏见；同时加“目标状态变化时重评关系规则”的脏标记与关系剪枝/上限，避免 O(E) 膨胀。
- 做**双层 LOD**：离屏/历史层照搬月步进 + 常去地点 + 生成表容量 + 事件流；可视/玩家近场层再展开网格位置、日程、高保真互动与寻路，避免全量人口承担高保真成本。
- 把**存档读档、版本迁移、不变量巡检**列为一等公民：Neighborly 只导出不读档，且事件记录早于执行、多个 `to_dict` 为空；自研应在每步/导出前校验人口、住房、岗位名额、生成表计数与关系双向索引的一致性。
- 在事件流之上自建 **Story Sifting**：事件模式 DSL（角色约束/时间窗/事件序列/因果链）+ 重要性评分（稀有度、中心度、后果、波及数）+ 模板化/LLM 叙事（保留事件 id 引用），并补足 Neighborly 完全缺失的国家/经济/文化/战争/疾病宏观层。

## 局限与未验证项

- 全程静态阅读（约 32 个核心源文件全文/分段 + 12 个测试 + 14 个文档主题页 + 2 个 notebook），**未运行代码、未跑测试、未做性能测量**；所有性能与缺陷判断为 `[归纳]`/`[推断]`。
- 仓库浅克隆仅 1 个归档提交；论文（2022 IEEE CoG）与当前 2.5.0 结构差异大且未联网核对；README 的“数百年分钟级”为 `[自述]`，无基准脚本。
- 无 Story Sifting 实现；文档多处滞后（详见 REPORT 12.1）；未读完 `character_names.tracery.json` 大词表与 `docs/source/api/*.rst`。
- 关键缺陷（`remove_social_rule` 残留、僵尸企业、岗位要求失效、企业名空串、`delete_entity` 条件等）均未运行复现，迁移前建议按 `DEEP_DIVE_code_review.md` 的用例逐条验证。

## 关键源码路径

- `src/neighborly/simulation.py:148-225` — 5 个系统组与 13 个更新系统的注册顺序；`simulation.py:511-546` `step()`/`to_json()`
- `src/neighborly/systems.py:782-835` — `LifeEventSystem` 决策主循环；`systems.py:483-569` 常去地点；`systems.py:684-779` 出生与家庭关系
- `src/neighborly/life_event.py:223-348, 389-441` — `LifeEvent`、概率公式、`EventConsiderations`；`:351-473` 个人/全局事件史
- `src/neighborly/plugins/default_events.py:43-209`（求职）、`:465-605`（结婚）、`:829-931`（退休/继承/关店）、`:1685-1897`（晋升/解雇）
- `src/neighborly/events/defaults.py:37-105`（死亡级联）、`:225-318`（搬迁）、`:381-536`（离职/离场）、`:609-676`（企业关闭）
- `src/neighborly/components/relationship.py:20-328` 与 `helpers/relationship.py:18-71, 144-239` — 有向关系图与社会规则
- `src/neighborly/components/stats.py:24-219` — Stat 修正器公式；`components/traits.py:87-235` — 特质可逆效果
- `src/neighborly/defs/base_types.py:35-629`、`defs/defaults.py:455-826`、`defs/definition_compiler.py:26-118` — 定义/工厂/编译
- `src/neighborly/data_analysis.py:128-170, 558-634` — 事件表与 Polars SQL 导出；`inspection.py:432-451, 579-675` — 检查器与个人事件史
- `src/neighborly/plugins/data/traits.json` — 默认特质/社会规则/物种数据样例

## 置信度与推荐精读指数

- 置信度：高（核心文件全文精读、锚点经脚本核对 1,007 处均真实存在；但未运行验证，缺陷类结论待复现） | 精读指数：★★★★☆（5 星中的 4 星：机制清晰、代码量小、适合作为社会模拟/涌现叙事的架构范例；但已归档、半成品与文档漂移较多，不宜直接作为生产依赖） | 原文报告：`reports/27-neighborly/REPORT.md`（约 21,700 中文字）；另见 `ESSENCE.md`（18 条精华）、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_code_review.md`、`DEEP_DIVE_transfer_playbook.md`、`notes/`（5 篇 Agent Notes）
