# Agent Note: 用概率考虑式人生事件替代目标规划与行为系统

Status: implemented

## Problem

在“只模拟单个聚落、追求数百年历史可在分钟级跑完”的低拟真社会模拟里，如果为每种角色行为写一个专属 System 或实现 GOAP/效用 AI，行为数量一多就会造成系统爆炸：每个系统都要自己决定谁在何时能做什么、如何选对象、如何打分；角色还要维护目标栈、计划状态与抢占逻辑。Neighborly 需要一种让内容作者只写“一个行为类 + 几个倾向函数”就能接入模拟、同时角色每月行为量可控且时间成本与事件类型数线性相关的机制。

## Decision

Neighborly 把“角色行为”统一建模为 `LifeEvent` 子类，由单一系统 `LifeEventSystem` 每月对每个活跃角色执行“可行性实例化 → 概率评估 → 阈值过滤 → 加权抽签 → 派发执行”（`src/neighborly/systems.py:782-835`）：

- 每个事件子类实现三件套：`instantiate(subject)` 负责硬资格判断与角色绑定（找不到对象返回 `None`），`@event_consideration` 静态方法返回倾向分，`execute()` 执行组件变更；`__str__()` 产出单句叙事文本（`src/neighborly/life_event.py:223-348`，示例 `src/neighborly/plugins/default_events.py:43-209`）。
- 概率公式是“带否决的算术平均”：以 `base_probability`（默认 0.5）为第一项，正分累加并计数，返回 `0.0` 直接否决整项，返回负数忽略（视为不适用），最后除以项数（`src/neighborly/life_event.py:288-318`）。
- `EVENT_PROBABILITY_THRESHOLD = 0.5`，低于阈值的事件本月不可选；候选事件再以概率值为权重用 `rng.choices` 抽 1 个派发（`src/neighborly/systems.py:795, 816, 830-835`）。因此每角色每月至多发生一件事，行为可级联（如 `Retire` 派发 `LeaveJob` 与后继事件，`src/neighborly/plugins/default_events.py:881-931`）。
- 考虑函数由元类 `LifeEventMeta` 在类创建时自动收集到 `_considerations` 并支持继承叠加（`src/neighborly/life_event.py:178-220`）；第三方可在运行时通过共享资源 `EventConsiderations.add_consideration(event_type, fn)` 追加考虑项而不改事件源码（`src/neighborly/life_event.py:389-441`、`src/neighborly/simulation.py:146`）。
- 事件派发顺序固定为“通知监听器 → 写入角色个人事件史与全局事件史并记日志 → 执行状态变更”（`src/neighborly/life_event.py:320-331`）。

## Alternatives considered

- **GOAP / 效用 AI / 行为树**：能为角色提供长期目标与多步计划，是《模拟人生》《RimWorld》等作品的成熟路线；但每个角色需要维护世界状态快照、目标栈与规划搜索，状态空间随可行动作增长，且在“无位置、无物品库存、月度步进”的 Neighborly 里绝大多数计划步骤没有可执行的底层动作，最终只退化为“挑一个动作”。作者在 2.0 重写中把 1.x 的 Goal system 列入 Removed（`CHANGELOG.md:138`），说明这条路线被实际放弃。
- **每个行为一个专用 System**：实现直观、便于调试；但会造成系统数量与行为数量同步膨胀、系统执行顺序强耦合，而且每个系统都要重写“筛选主体、找对象、掷骰”的样板逻辑，与数据驱动作者工作流相悖。
- **纯数据驱动事件（JSON 定义行为）**：能让模组完全不写 Python；但事件需要执行任意组件变更与级联派发，Neighborly 的 Pydantic 定义只能描述数据，不能描述行为，因此保留 `LifeEvent` 必须以 Python 子类编写，JSON 只负责特质、职业、角色等数据。

## Consequences

- **收益**：行为以“事件类”为单位扩展，新增事件不需要改任何 System 或注册顺序；考虑项的平均公式、否决值语义与阈值给作者一个统一的心智模型（如 `GetMarried` 需要双方 `romance` 均值达标，`Retire` 实际上只在 `SENIOR` 阶段达到阈值）；每角色每月处理量与事件类型数呈线性，且天然有“每角色每月最多一件事”的节流。
- **代价与已知上限**：角色没有目标一致性、没有需求/情绪、不能为长期目标积累资源；阈值 0.5 会把低基率事件直接挡在候选池外（如非老年角色退休概率约 `(0.4+0.01)/2 = 0.205`，永远不触发）；公式缺少冷却与互斥，`GetDivorced`/`BreakUp` 的 `(0.5 + (1 - romance_norm))/2` 恒大于等于 0.5，导致只要有婚姻/恋爱关系就每月进入候选池；每事件对每个角色都要执行 `instantiate` 并可能全量扫描世界（`StartANewJob` 每次查询全部可营业企业，`src/neighborly/plugins/default_events.py:174-198`）。当新增事件类型带来明显性能热点、或需要“分阶段行为/长期目标”时，必须重访该决定（例如加事件索引、冷却标签、按 LOD 分频）。
- **对自研项目的迁移要点**：可原样复刻 `instantiate/considerations/execute` 三件套与带否决均值公式，但至少要补三项：事件冷却/互斥、外部配置可调的阈值与分频、以及把 `data`（如 `reason`）写入历史导出（当前 `LifeEvent.to_dict` 未包含 `_data`，`src/neighborly/life_event.py:333-339`）。相关的关系建模见 [有向关系图与社会规则](../feature/2026-12-17-directed-relationship-and-social-rules.md)，时间与导出见 [月度低保真循环与历史导出](../architecture/2026-12-17-monthly-low-fidelity-loop-and-history-export.md)。
