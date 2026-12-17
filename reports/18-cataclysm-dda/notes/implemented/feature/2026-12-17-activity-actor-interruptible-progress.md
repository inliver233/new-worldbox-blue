# Agent Note: 可中断长动作：activity_actor 多态条目 + TIME/SPEED 双计费 + 序列化注册表

Status: implemented

## Problem

大量玩家/NPC 行为天然跨多个回合且可被打断：制作、拆解、装车、阅读、医疗、区域砍伐、驾驶等。早期实现把动作类型与所需数据塞进 `player_activity` 的固定字段（`index/position/name/targets/values/str_values/coords/coord_set/monsters/placement`），导致新增一种动作就要扩全局结构、存档字段与处理分支，`src/player_activity.h:54-73` 已把这些字段标为 deprecated 并在 `:88` 留下“迁移完成后删除旧构造函数”的 TODO。核心难题是：动作需要跨回合保留进度与上下文、支持存档中断后继续、能被打断/恢复、也要能被 NPC 驱动，同时不能被旧类型绑死。

## Decision

- **动作逻辑对象化**：`activity_actor`（`src/activity_actor.h:18-162`）抽象出 `start/do_turn/finish/canceled/clone/serialize/deserialize`、`can_resume_with`、`exertion_level`、`do_drop_invalid_inventory` 等接口。`player_activity`（`src/player_activity.h:33-198`）只保留通用状态：`type`、`clone_ptr<activity_actor> actor`、`moves_total/moves_left`、`flags`、`targets` 等；具体数据放进各自 actor 子类（`src/activity_actor_definitions.h` 中约 124 个 actor 类，统一定义在 `activity_actor_definitions.h`，如 `multi_zone_activity_actor` 在 `:174`、`craft_activity_actor` 在 `:2199`、`vehicle_activity_actor` 在 `:3087`）。
- **JSON 定义动作元数据**：`activity_type`（`src/activity_type.h`）由 JSON 定义 `verb`、`interruptable`、`based_on`（TIME/SPEED/NEITHER）、`can_resume`、`multi_activity`、`exertion`、EOC 等，使同一个 actor 可被不同元数据包装；`player_activity::do_turn`（`src/player_activity.cpp:206` 起）先做公共事务（自动消耗、移动力核算、越界检查、EOC），再调用 `actor->do_turn`；`Character::process_activity` 在移动力尚有剩余时循环推进（`src/character.cpp:5435-5438`）。
- **双计费模式**：`based_on=TIME` 的动作按 `moves_left` 随时间扣减；`based_on=SPEED` 的动作在每回合由动作自身消耗移动点并换算进度。制作是混合型：`craft_activity_actor::do_turn`（`src/activity_actor.cpp:7043`）缓存总移动力与 `cached_cost_ctx`，用 `item_counter`（1e7 比例）表示进度，按步骤切换并核验工具、在打断时回退当前回合（`rewind_turn`）。
- **制作步骤与批量公式**：`recipe_step` 保存每步 `time/exertion/proficiencies/batch_info/requirements/attention/...`（`src/recipe.h:141-146`）；`batch_savings::apply`（`src/recipe.cpp:166-190`）支持线性折扣 `reps*offset + batch*(time-offset)` 与 logistic 折扣（缩放 `rsize/6`）；`recipe::batch_time`（`src/recipe.cpp:190-255`）叠加技能/熟练度、工具速度、助手系数与批量折扣，最终以 moves 表示。
- **存档恢复**：每个 actor 通过 `serialize` 写类型名与字段；`activity_actor.cpp:15905` 的 `deserialize_functions` 表与 `:16061` 的按类型名查找把读档恢复到具体子类。旧式 `activity_handlers` 路径与 `type->call_do_turn` 仍保留用于未迁移动作，但新动作都走 actor。
- **装车流程示例**：`vehicle_activity_actor::complete_vehicle`（`src/activity_actor.cpp:12270` 起）在动作结束时校验并消耗安装需求、抽取 `base_item`、调用 `veh.install_part`、刷新缓存与变体，把“耗时过程”与“原子结算”分开。

## Alternatives considered

1. **单一 `player_activity` 结构 + `switch(type)`**：实现直观、序列化字段集中，早期也确实这样做了；但每个新动作都要改公共结构、存档与巨大 switch，类型间字段复用造成语义混淆（`targets` 既抓物品又抓坐标又抓 NPC），`player_activity.h:54-73` 的 deprecated 注释正是历史债。项目选择按动作拆子类，故否定继续扩展大结构。
2. **协程/脚本（Lua/EOC）实现长动作**：编写简单、可热更新，适合表现层脚本；但高频逐回合推进需要确定性、可序列化的暂停点，脚本状态持久化复杂，核心动作还要访问 C++ 内部容器。项目仅用 JSON/EOC 做触发式事件，而长动作仍由 C++ actor 承担，故否定把核心动作放进脚本。
3. **每回合重新计算全部进度、不存 `item_counter`**：可减少字段，但制作上下文包含工具速度、熟练度与助手效率，重算昂贵且打断恢复时容易漂移；项目在 actor 内缓存并持久化进度，故否定。

## Consequences

收益：新增动作主要改一个类 + JSON 元数据 + 反序列化注册表条目；存档能在任意回合保存并恢复；制作/区域活动的公共逻辑集中；NPC 可复用同一 actor 驱动。代价：每个 actor 必须正确实现 `serialize/deserialize` 且记住注册，否则旧档失效；`player_activity` 仍背着大量兼容字段与旧处理器，是明确的技术债；`craft_activity_actor` 的缓存上下文与 `item_counter` 精度处理使代码较难读。[推断] 这种“通用进度壳 + 多态逻辑 + 类型注册表”的模式适合任何需要跨 tick 的行动系统；但需在早期就禁止往公共壳里塞字段，否则很快重蹈 deprecated 字段覆辙。

重访信号：当完全移除旧构造与 `activity_handlers` 后，可简化 `player_activity` 序列化；若 actor 数量继续增长，可按领域拆分 `activity_actor_definitions.h` 并考虑版本化 schema。
