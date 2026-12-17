# Agent Note: 月度低保真循环与历史优先导出

Status: implemented

## Problem

涌现叙事研究需要“数百年、数代人的世界历史”作为分析素材，但逐小时/逐日推进、为每个角色维护日程与精确位置、为每次状态变化维护快照，都会让长时间推演代价高到无法批量实验。Neighborly 需要把时间、空间与状态更新的保真度压到最低，同时保证历史可被审查、可被查询、可被外部当作游戏内容使用。

## Decision

Neighborly 采用“月为最小时间步 + 抽象空间 + 事件史优先”的整套取舍：

- **时间模型**：`SimDate` 只维护月/年/累计月数，`MONTHS_PER_YEAR = 12`，`increment_month()` 与 `increment(months, years)` 提供唯一时间操作（`src/neighborly/datetime.py:12-125`）；`Simulation.step()` 先执行 `World.step()`（清理延迟销毁实体 → 更新全部系统），再 `date.increment_month()`（`src/neighborly/simulation.py:511-514`、`src/neighborly/ecs.py:1537-1540`），因此系统看到的是“本月月初”，事件时间戳由 `LifeEvent.__init__` 对 `SimDate.copy()` 得到（`src/neighborly/life_event.py:240-249`）。
- **无日程、无坐标**：不建模实体精确位置（`README.md:51`）；空间交互退化为 `FrequentedLocations`/`FrequentedBy` 有序集合与 `LocationPreferences.score_location()` 评分（基础分 0.5、正分累加、0 否决、负分忽略的算术平均，`src/neighborly/components/location.py:137-229`）；`UpdateFrequentedLocationSystem` 每月把常去地点补到 `ideal_location_count = 4`、阈值 `0.4`（`src/neighborly/systems.py:483-569`）。文档明确记录：按日程在离散地点间移动会拖慢运行，已出于性能原因从模拟中移除（`docs/source/location-preferences.rst:49-52`、`CHANGELOG.md:210-211`）。
- **分频用概率与日期差实现**：每月被动关系漂移概率 0.05（`src/neighborly/systems.py:624, 651`）、空置住宅每月 0.5 概率入住新人（`:243`）、怀孕用 9 个月后的 `due_date` 由 `ChildBirthSystem` 检查（`src/neighborly/plugins/default_events.py:813-820`、`src/neighborly/systems.py:684-779`）、失业时长按 `total_months` 差计（`src/neighborly/plugins/default_events.py:86-97`）；ECS 层没有“每 N tick”的调度器。
- **事件史优先**：每个 `LifeEvent` 在 `dispatch()` 时把自身追加到 `GlobalEventHistory`（按事件 ID 的 dict）与带 `log_event=True` 的角色/企业的 `PersonalEventHistory`，并输出 `[YYYY-MM] 事件单句` 日志（`src/neighborly/life_event.py:320-386, 444-473`）；离场/死亡只 `deactivate()` 不销毁，保留对象与关系供历史回溯（`src/neighborly/events/defaults.py:47-50, 486-492`）。
- **导出与分析**：`Simulation.to_json()` 导出 `seed`、全部 GameObject（含组件 `to_dict`、`active`、父子关系）、`GlobalEventHistory`、`DataTables`（`src/neighborly/simulation.py:516-546`、`src/neighborly/ecs.py:566-585`）；`data_analysis.create_sql_db()` 把组件展平为表并把事件展开为 `events(event_id,event_type,timestamp)` 与 `event_roles(event_id,role,gameobject)` 供 Polars SQL 查询（`src/neighborly/data_analysis.py:128-170, 558-634`）；`BatchRunner` 以 `12 * years` 步顺序批量运行多个实例（`src/neighborly/data_analysis.py:69-125`）。

## Alternatives considered

- **基于 Routine/OperatingHours 的日程模拟**：能产生“白天上班、晚上去酒吧”的更具生活感的叙事；作者实测每角色都要查日程会拖慢运行，1.x 的 `Routine` 与 `OperatingHours` 组件被移除（`CHANGELOG.md:210-211`、`docs/source/location-preferences.rst:49-52`），说明已被否掉。
- **年步进（1.0 曾改为一年一 tick）**：能进一步提速，但会丢失生育到期、失业月数、分阶段恋爱等事件时序；`CHANGELOG.md:192` 表明 1.0 曾“Time moves at single year time steps”，2.x 回到月步，是对“叙事时间分辨率 vs 性能”的再平衡。
- **完整存档/读档与版本迁移**：能停止并恢复模拟；但 Neighborly 的定位是研究/导出工具，没有系统状态（监听器、事件类型、随机状态）可序列化的公开契约，因此只实现单向 `to_json()`（`src/neighborly/simulation.py:516-546`），没有读档入口，也没有存档版本字段。

## Consequences

- **收益**：每模拟年只需 12 tick，单角色每月至多 1 个行为事件；无网格、无寻路、无日程查询；历史天然是结构化事件流，既可用于 SQL 分析也可作为外部游戏的文本素材；测试 `tests/test_simulation.py:24-63` 验证月步进、聚落初始化与导出 JSON。
- **代价与已知上限**：无法模拟时刻级行为（营业时间、夜班、季节）；离场不销毁使多世代长跑的内存与关系实体线性增长；`clear_dead_gameobjects` 中 `delete_entity` 分支条件 `len(gameobject.get_components()) > 0`（`src/neighborly/ecs.py:1326-1327`）在组件已被移除后恒假，esper 内部空实体不会被回收；导出遗漏 `LifeEvent._data`（`src/neighborly/life_event.py:333-339`），`Species/LocationPreferences/SocialRules/SpawnTable` 等组件的 `to_dict()` 返回空或部分字段；`Seed` 能固定 Python `random.Random` 与 Tracery，但未验证跨版本确定性（`src/neighborly/simulation.py:113, 125, 144`）。README 的“数百年分钟级”是作者自述（`README.md:35`），仓库无基准测试。
- **对自研项目的迁移要点**：宏观推演层可复制“月/年 tick + 抽象空间 + 事件流 + 批量实验”的组合；但必须补存档读档（含随机数与系统状态）、事件 `data` 全量序列化、离场实体的冷归档/压缩，并让 `Step` 的“系统先于日期递增”语义显式化。事件规则本身见 [概率考虑式人生事件](2026-12-17-event-driven-life-event-core.md)。
