# Agent Note: 行为树骨架 + 谓词/评分 Oracle 表的混合 AI（怪物只有 3 个目标也可扩展）

Status: implemented

## Problem

NPC 与怪物需要不同类型的决策：NPC 有需求（饥饿、口渴、睡眠、危险、跟随、营地等）并需要在多个优先级间做效用权衡；怪物大多只有少数固定目标（分裂、吸收物品、吃作物），更多是选目标、追踪气味、寻路与攻击。若把所有决策写成各自动作函数里的 if/else，新增目标就要改硬编码；若引入完整通用行为树/GOAP，又可能为只有 3 个目标的怪物付出过高设计成本。项目需要共享一套可数据定义、可扩展谓词与评分、并能被 JSON 描述的目标选择框架。

## Decision

- **行为树核心**：`behavior::node_t`（`src/behavior.h:24-98`）保存子节点、策略、条件、可选评分函数与目标标记 `_goal`；状态为 `running/success/failure`。每 tick 深度优先寻找最高优先级的运行中目标。`src/behavior_strategy.cpp:26-85` 实现四种组合策略：顺序（sequential）、回退（fallback）、顺序至完成（sequential_until_done）、效用（utility：给所有子节点评分，选最佳运行）。
- **条件与评分 Oracle 表**：`behavior_oracle.cpp:40-89` 注册谓词表（NPC 侧包括需求/食物/水/睡眠/危险/跟随/营地/等；怪物侧仅有 5 个：`monster_not_hallucination`、`monster_items_available`、`monster_split_possible`、`monster_adjacent_plants`、`monster_special_available`）与评分表（NPC 紧急度）。`monster_oracle.cpp` 实现怪物谓词：检查当前 tile 物品与 material 白/黑名单、分裂血量条件、相邻作物、特殊技能冷却。
- **JSON 定义目标树**：`data/json/monsters/monster_goals.json` 仅声明 `SPLIT`、`ABSORB_ITEMS`、`EAT_CROP` 三个目标，`mtype::set_strategy` 将其策略设为 `sequential_until_done`（`src/mtype.cpp:559-566`）。`data/json/npcs/npc_behavior.json` 定义 `npc_decision` 为 `npc_combat`、`npc_investigate`、`npc_priorities` 的回退，`npc_priorities` 用效用策略在 needs/duty/follow/orders/camp/free time 间选最高分。
- **目标选择与移动的执行分工**：怪物回合由 `monmove.cpp` 驱动；`monster::plan` 选目标（通过 `sees`、威胁评分、愤怒/恐惧/士气、可达性 `creature_tracker::for_each_reachable` 与时间节流：`max_turns_for_rate_limiting=1800`、`max_turns_to_skip=600`），`monster::move()`（`src/monmove.cpp:976-1260`）先执行行为树动作/特殊攻击，再做移动效果、骑乘、气味/游荡兜底；有目标时优先 `here.route` 寻路（失败则 `straight_route`），否则 `scent_move()`（`src/monmove.cpp:1658-1750`）比较 3×3 邻域气味值（阈值 200，敏锐嗅觉 400），并加入随机性避免拥堵。
- **调度节流**：`do_turn.cpp` 中怪物循环（`src/do_turn.cpp:332-428`）对每个怪物：`critter.process_turn()` → 每日繁殖/产奶 → 在 `moves>0` 且回合数<10 时循环 `plan(); move(); process_triggers()`；NPC 调度 `process_npc_turn`（`src/do_turn.cpp:278-328`）同样以 `moves>0` 循环，并有“9 回合无移动 / 10 回合直接 reboot/昏迷”的死循环保护。

## Alternatives considered

1. **为每个怪物/NPC 手写状态机与 if/else**：最直接、调试直观，适合少量行为；但 NPC 需求与职责很快组合爆炸，且数据化 Mod 无法新增行为目标。项目以通用节点树 + oracle 注册把“行为配置”交给 JSON，故否定硬编码。
2. **完整 GOAP/HTN 规划器**：表达力强，可自动规划多步行动；但需要完整动作前后置条件、世界状态快照与计划器，单回合成本高，且 CDDA 怪物行为目标极少（只有 3 个），收益不抵成本。项目选择行为树 + 效用评分 + 手写目标执行，故否定 GOAP。
3. **把所有怪物也纳入 NPC 效用表**：统一架构看似优雅；但怪物目标固定、评分简单，强行套用需求模型会引入大量无意义评分项。项目在 `behavior_oracle` 中分设 NPC 与 monster 两套名空间，保留最小怪物谓词集，故否定完全统一。

## Consequences

收益：NPC 的优先级/效用评分只需改 JSON 与 oracle 表；怪物只需 3 个目标即可工作；行为树执行与移动/寻路解耦；调度循环有明确防死循环保护；怪物寻路有节流与速率限制，避免所有怪物每回合全图搜索。

代价：怪物侧 oracle 只有 5 个谓词、目标只有 3 个，扩展新怪物行为必须改 C++（`monster_oracle` 与枚举/JSON 节点），并非完全数据驱动；行为树与 `monster::plan/move` 的职责边界不十分清晰，部分目标选择逻辑仍在 `plan` 与 `move` 中；NPC 效用评分依赖大量硬编码紧急度；`max_turns_for_rate_limiting` 等常量是经验值。`[推断]` 对自研游戏，若智能体目标数量少，应直接模仿“节点树骨架 + 少量 oracle 谓词 + 执行器分离”，不要一开始上 GOAP。

重访信号：当单类智能体目标超过十几种或 Mod 需要新增行为谓词时，考虑把 oracle 谓词做成通用组件查询（如数据驱动的条件 DSL），否则 C++ 注册表会变成新瓶颈。
