# Agent Note: 为 Neighborly 事件史接入 Story Sifting 的挂点选择

Status: proposed

## Problem

Neighborly 2.5.0 把 `LifeEvent` 作为角色行为的唯一原语，每月由 `LifeEventSystem` 对所有活跃角色做「阈值 0.5 门控 + 按概率加权抽签」并执行一个事件（`src/neighborly/systems.py:782-835`），事件经 `LifeEvent.dispatch` 记入 `PersonalEventHistory` 与 `GlobalEventHistory`（`src/neighborly/life_event.py:320-331, 351-386, 444-473`）。但项目只做到「事件史 + `str(event)` 单句模板」：没有 Story Sifting、没有查询 DSL、没有重要度打分、没有因果链接；`LifeEvent.to_dict` 与 `_tabulate_event_data` 丢弃 `_data` 与文本（`src/neighborly/life_event.py:333-339`、`src/neighborly/data_analysis.py:128-178`）；`EventRole.log_event` 默认 False 使 `ChangeResidenceEvent`、`DepartSettlement`、`DepartDueToUnemployment`、`GetPregnant.partner`、`FormCrush.other` 不进入相关角色的个人史（`src/neighborly/events/defaults.py:236-241, 479`、`src/neighborly/plugins/default_events.py:758, 951, 1440-1441`）；`event_id` 在构造候选时分配，稀疏且不等于执行顺序（`src/neighborly/ecs.py:170-172`）。

同时项目预留了三处零调用的扩展点：`EventManager.on_event` / `on_any_event`（`src/neighborly/ecs.py:1127-1174`，同步、按 `type(event)` 精确匹配）、`EventConsiderations`（`src/neighborly/life_event.py:389-441`）、以及默认为空的 `DataCollectionSystems` 与 `LateUpdateSystems` 系统组（`src/neighborly/simulation.py:151-155`）。问题是：若要为这个项目补上 Story Sifting，应挂在哪里、改哪些数据结构，才能在不破坏现有模拟行为的前提下拿到「可筛选的事实层」。

## Proposal

采用「结构化账本（ledger）→ 故事规则筛选（sift）」两层，最小改动核心、把 sifting 做成可替换模块：

1. **结构化事件账本**：新增只追加的 `EventRecord(seq, event_id, event_type, timestamp, parent_seq, roles, data, text, location_uid)`。在 `LifeEvent.dispatch` 中维护 dispatch 栈以写入 `parent_seq`（当前 `super().dispatch()` 在入史与 `execute()` 之前触发，`src/neighborly/life_event.py:320-331`），`seq` 按真实执行顺序单调递增，修正 `event_id` 稀疏的问题。
2. **采集挂点**：在自定义 `Simulation` 初始化时为 `EventManager.on_any_event` 注册采集器（`src/neighborly/ecs.py:1149-1174`），把活对象的 `roles`/`_data`/`str(event)` 落到 `EventRecord`；或等价地在 `GlobalEventHistory.append` 外包一层记录器（`src/neighborly/life_event.py:444-473`）。因监听器在 `execute()` 之前被调，采集器只做只读拷贝，不改世界状态。
3. **在线 sifting 挂点**：实现 `StorySiftingSystem`，注册进 `LateUpdateSystems`（`src/neighborly/simulation.py:151-155, 186-225`）。该组在 `UpdateSystems`（含 `LifeEventSystem` 与 `DeathSystem`）之后、`date.increment_month()` 之前执行，每月用 `cursor_seq` 扫描新增 `EventRecord`，跑规则并把 `(thread_id, rule_name, salience, event_seq)` 写入 `DataTables`（`src/neighborly/data_collection.py:49-136`），从而自动并入 `create_sql_db`（`src/neighborly/data_analysis.py:558-634`）。
4. **导出补齐**：`LifeEvent.to_dict`（`src/neighborly/life_event.py:333-339`）与 `_tabulate_event_data`（`src/neighborly/data_analysis.py:128-178`）追加 `data`、`text`、`parent_event_id`、`seq` 列；给应被角色记住的结构事件补 `log_event=True`。
5. **规则与 salience 留在库外**：sifting 规则为「带变量绑定的时序模式 + 时间窗 + 谓词」，salience 用事件类型权重 + 跨度/稀有度/关系类型数合成；两者均以数据配置，不写进 `LifeEventSystem`。

离线路线等价可用 `create_sql_db` 的 `events`/`event_roles` 两表加 `seq`/`parent_seq` 后做 Polars/SQL 窗口匹配；在线与离线共用同一 `EventRecord` 结构。

## Alternatives considered

- **直接改 `LifeEventSystem` 内置 sifting**：最强论据是「事件与 sifting 同处一地、无需新数据结构、延迟最低」。但会把叙事规则与模拟核心耦合，任何规则异常都会中断当月系统更新（`src/neighborly/systems.py:806-818` 对 consideration 无 try/except），且每次调规则都要改核心；否决。
- **只用事后 SQL/Polars（不改核心）**：最强论据是零风险、可反复迭代规则、不拖慢模拟。但现有 `events`/`event_roles` 没有 payload、文本、父事件、地点与月内顺序（`event_id` 稀疏），`data` 如 `LeaveJob.reason`（`src/neighborly/events/defaults.py:456-471` 的 `self.data["reason"]`）不可见，sifting 会被迫从 `str(event)` 反解析，脆弱；保留为离线补充而非主方案。
- **用 `EventConsiderations` 或 `EventManager.on_event` 做 sifting**：最强论据是复用既有扩展点。但 `EventConsiderations` 只在 `get_probability` 期间被调用且只能返回浮点（`src/neighborly/life_event.py:288-318`），不是事件发生后的通知；`on_event` 按精确 `type(event)` 注册、无法覆盖全部子类，且监听器异常会冒泡中断 dispatch；二者都不适合作为规则引擎，只适合采集。
- **替换 `GlobalEventHistory` 为持久化账本**：最强论据是单一事实源。但现有 `inspect`/`data_analysis`/notebook 都直接迭代 `GlobalEventHistory` 的事件对象（`str(entry)`），替换会破坏这些用法；保留原类并在旁路追加 `EventRecord` 更稳妥。

## Acceptance criteria

- 一次 20 年模拟后，`create_sql_db` 的 `events` 表出现 `seq`、`data`、`text`、`parent_event_id` 列，且 `seq` 严格递增、与 `GlobalEventHistory` 迭代顺序一致。
- 任意结构事件（如 `GetDivorced` 触发的 `ChangeResidenceEvent`）的 `parent_event_id` 指向其派发者；`Death` 中 `DepartSettlement` 修复 `.dispatch()` 后能在账本出现（`src/neighborly/events/defaults.py:66-67`）。
- `StorySiftingSystem` 每月新增记录恰好被处理一次（`cursor_seq` 不回退不漏行），`DataTables` 出现 `story_threads` 表且不影响原系统顺序与既有测试。
- 至少实现两条可复现规则：`rise_from_nothing`（`StartANewJob` → `JobPromotion` → `PromotedToBusinessOwner` 的时序）与 `marriage_collapse`（`GetMarried` → `GetDivorced`/`BreakUp` 在 60 个月内的时序），在固定 seed 上输出确定的 thread 集合。

## Risks

- `on_any_event` 监听器在 `execute()` 之前运行（`src/neighborly/life_event.py:321-331`），采集器若读取世界状态会拿到副作用前快照；只能拷贝事件字段，不能依赖「事件已生效」。
- 派发栈需处理重入：`execute()` 内派发子事件（如 `Retire` → `LeaveJob` → `BusinessClosedEvent`）时栈必须 `try/finally` 弹出，否则异常后 `parent_seq` 错乱。
- 补 `log_event=True` 会增大 `PersonalEventHistory` 体积与序列化大小；需评估 20 年以上模拟的内存。
- `DataTables` 每月追加 sifting 行会放大 `to_json` 的 `data_tables` 体积，并影响 `BatchRunner` 的批量内存。
- `event_id` 仍会在候选构造时分配；不要在 sifting 规则里假设 `event_id` 连续或等于顺序。
