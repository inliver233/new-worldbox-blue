# Agent Note: 本项目最值得抄的架构决策——事件即行为内核、可逆规则积木与历史优先

Status: implemented

## Problem

如果一个社会模拟项目把“角色做什么”写成几十个专用系统、把“性格/关系/文化”写成硬编码分支、把“历史”当成日志打印，那么新增一个行为要改多个文件、新增一条社会规范要改角色类、新增一个种族要复制事件逻辑，数百年推演之后也没有可供筛选的结构化叙事原料。Neighborly 在 2.0 重写（`CHANGELOG.md:128-140`）时需要一套单一内核，同时解决三个问题：行为可扩展、规则可数据化、历史可作为一等产物输出。

## Decision

Neighborly 把三条设计合成一个内聚的最小内核，这是本项目最值得整体照抄的架构决策：

1. **行为 = 人生事件三件套**：所有角色行为都写成 `LifeEvent` 子类，实现 `instantiate(subject)`（可行性 + 角色绑定）、`execute()`（状态变更）、`@event_consideration`（倾向分）与 `__str__()`；唯一系统 `LifeEventSystem` 每月对每个活跃角色枚举事件类型、用“带否决的算术平均”算概率（`<0` 忽略、`0` 否决、正分累加后除以项数）、以 `EVENT_PROBABILITY_THRESHOLD = 0.5` 过滤后加权抽 1 个并 `dispatch()`（`src/neighborly/systems.py:782-835`、`src/neighborly/life_event.py:178-220, 288-318`）。事件类型经 `LifeEventLibrary` 注册，第三方还能用共享资源 `EventConsiderations` 追加考虑项（`src/neighborly/life_event.py:389-441`、`src/neighborly/loaders.py:229-233`）。
2. **规则 = 可逆效果束 + 数据前置条件**：特质是 `effects: list[Effect]` 与冲突集；`Effect` 是 `StatBuff / IncreaseSkill / AddLocationPreference / AddSocialRule`，通过 `"type"` 从 JSON 反射构造；`Traits.add_trait/remove_trait` 负责 apply/remove 以保持可逆（`src/neighborly/components/traits.py:87-107, 148-226`、`src/neighborly/effects/effects.py:27-249`、`src/neighborly/preconditions/defaults.py:15-177`）。人际情感则用有向关系实体 + 关系上的属性/特质/社会规则承载（`src/neighborly/helpers/relationship.py:18-71, 170-194`）。
3. **历史 = 事件流**：`LifeEvent.dispatch()` 固定顺序为“通知监听器 → 把事件追加到相关角色/企业的 `PersonalEventHistory` 与全局 `GlobalEventHistory` 并输出 `[日期] 单句` 日志 → `execute()`”（`src/neighborly/life_event.py:320-331, 351-473`）；所有事件有递增 `event_id`、`timestamp: SimDate`、`roles[{name, entity}]`。在此基础上，`Simulation.to_json()` 与 `data_analysis.create_sql_db()` 把组件与事件导出为可查询数据（`src/neighborly/simulation.py:516-546`、`src/neighborly/data_analysis.py:128-170, 558-634`），`inspection._get_personal_history_table` 直接把个人事件史还原为人物生平表（`src/neighborly/inspection.py:432-451`）。

这三者缺一不可：没有事件三件套，规则积木无处触发；没有可逆效果束，事件执行会退化成散落的硬编码修改；没有事件流，行为再丰富也不能支撑涌现叙事与数据研究。

## Alternatives considered

- **GOAP / 行为树 / 效用 AI + 专用 System**：这是商业模拟游戏（RimWorld、模拟人生式）的成熟路线，能给角色长期目标、多步计划与任务队列；但每个角色要维护世界状态快照与规划搜索，状态空间随动作数增长，而在 Neighborly 这种“无坐标、无物品、月步进”的低保真设定里多数计划步骤没有可执行的底层动作，最终仍退化为“挑一个动作”；作者把 1.x 的 Goal system 与 Routine/OperatingHours 都列入了 2.0 的 Removed（`CHANGELOG.md:133, 138, 210-211`）。因此不选。
- **纯数据驱动（JSON 定义行为逻辑）**：可以让模组零 Python 扩展内容，作者只需写 JSON；但行为需要任意组件修改与级联派发，Pydantic 定义只能描述数据、不能描述执行逻辑，因此 Neighborly 把数据边界定在“定义 + 规则积木”，行为仍由 Python 子类承载。同样不选。
- **把历史只当日志/调试输出**：实现最省事，日志也能人读；但无法按角色/时间/事件类型做统计与故事查询，也无法驱动“个人传记”与外部游戏内容生产，与“涌现叙事研究工具”的定位冲突。因此不选。

## Consequences

- **收益**：新增行为不改核心系统；新增特质/社会规范/地点偏好/职业月效果可只写 JSON；事件流同时服务日志、终端检查器、JSON 导出与 SQL 分析；研究者的查询（例如 `SELECT * FROM events WHERE event_type='StartDating'`，`notebooks/basic_simulation.ipynb` 第 28 格）无需额外埋点。单测可分别验证公式、可逆性与历史记录（`tests/test_relationship.py:93-115`、`tests/test_traits.py:80-105`、`tests/test_simulation.py:24-91`）。
- **代价与已知上限**：该内核**没有**目标/需求/计划/日程/任务队列，每角色每月至多一个事件，无法表达“同时做多件事”或长期目标；公式缺少冷却/互斥，`GetDivorced`/`BreakUp` 在存在关系时概率恒 ≥ 阈值；事件枚举是每角色 × 每事件全量，且每个 `instantiate` 可能全表扫描世界（`src/neighborly/plugins/default_events.py:174-198`），规模上去后是首要瓶颈；历史导出遗漏 `LifeEvent._data`、多个组件 `to_dict` 为空、无读档与版本迁移（`src/neighborly/life_event.py:333-339`）；`remove_social_rule` 误调 `add_rule`（`src/neighborly/helpers/relationship.py:206`）等一致性缺陷说明“可逆规则”需要强回归测试。当事件/角色规模大到枚举成为热点、或需要长期动机与多步目标时，必须在该内核上增补索引、冷却、任务/需求层，而不是直接外推。
- **对自研 WorldBox-like 的迁移结论**：把“事件即行为 + 可逆规则积木 + 历史优先”作为宏观/角色层的基础内核直接复刻；保留数据与实践的边界（JSON 管数据与规则、代码管行为、插件用 `load_plugin`）；在复刻时优先补上冷却互斥、事件索引、`_data`/因果链序列化、存档与故事筛选（sifting）。详细机制分别见 [概率考虑式人生事件](2026-12-17-event-driven-life-event-core.md)、[有向关系图与社会规则](../feature/2026-12-17-directed-relationship-and-social-rules.md)、[月度低保真循环与历史导出](2026-12-17-monthly-low-fidelity-loop-and-history-export.md)，被否路线见 [Routine 与位置驱动模拟](../../rejected/architecture/2026-12-17-routine-and-position-based-simulation.md)。
