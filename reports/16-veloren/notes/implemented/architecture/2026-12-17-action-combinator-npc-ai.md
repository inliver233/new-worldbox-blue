# Agent Note: NPC 行为用 Rust 组合子（Action）拼装，而不是手写行为树

Status: implemented

## Problem

rtsim 里有大量共享行为片段的 NPC：村民（`villager`）、普通人类（`humanoid`）、商人、守卫、冒险者、海盗、飞艇船长等（`rtsim/src/rule/npc_ai/mod.rs:746,1500`）。它们的日常都由相似片段组成：回家、社交、对话、躲避敌人、跟随雇主、受击反应、处理收件箱消息。若每个职业手写一棵行为树或状态机，共享片段会重复，优先级抢占（紧急事件打断闲逛）要自己实现，且离屏每 tick 都要跑一部分 NPC，性能与可读性都受影响。另外对话是跨 tick 的异步流程，需要防软锁的超时兜底。

## Decision

rtsim 用 `Action` trait 加组合子把行为写成可嵌套的 Rust 表达式，`Brain` 持有根动作并每轮 tick 一次。

- **核心抽象**：`Action<S, R>` trait（`rtsim/src/ai/mod.rs:150`），提供 `then/and_then/repeat/stop_if/interrupt_with/with_state/with_priority` 等方法（`rtsim/src/ai/mod.rs:177,201,222,238,271,344,408`）以及自由函数 `now/until/just/choose/seq`（`rtsim/src/ai/mod.rs:514,570,608,764,1051`）。`choose` 按优先级在候选树中选一个执行（`rtsim/src/ai/mod.rs:661,764`），优先级常量为 `PRIORITY_URGENT=100 / IMPORTANT=50 / CASUAL=0`（`rtsim/src/ai/mod.rs:656-658`）。
- **根动作**：`Npc::brain` 是 `Option<Brain>`（`rtsim/src/data/actor.rs:273-275,296`），首次 `think()` 惰性构造 `brain.action.repeat().with_state(DefaultState)`（`rtsim/src/rule/npc_ai/mod.rs:1766` 起）；`humanoid()` 用 `interrupt_with(react_to_events)` 把事件响应插到日常行为之前（`rtsim/src/rule/npc_ai/mod.rs:1568`），事件响应里调用 `check_inbox`（`rtsim/src/rule/npc_ai/mod.rs:1247`）与 `check_for_enemies`（`rtsim/src/rule/npc_ai/mod.rs:1479`，在 24 方块内找敌人 `rtsim/src/rule/npc_ai/mod.rs:1488`）。
- **共享片段**：`villager(visiting_site)` 组合了回家、广场社交、工作等（`rtsim/src/rule/npc_ai/mod.rs:746`）；`talk_to` 处理与玩家对话（`rtsim/src/rule/npc_ai/mod.rs:219`）；`follow_actor` 处理被雇佣跟随（`rtsim/src/rule/npc_ai/movement.rs:208`）。
- **异步对话的兜底**：`do_dialogue` 用 `stop_if(timeout(600.0))`（`rtsim/src/rule/npc_ai/util.rs:49`）、`ask_question` 60 秒（`rtsim/src/rule/npc_ai/util.rs:121`）、陈述 ACK 先等 1.5 秒再 30 秒超时（`rtsim/src/rule/npc_ai/util.rs:152,177`），并在取消时清理对话会话（`rtsim/src/rule/npc_ai/util.rs:56`）。
- **调度配合**：`NpcAi` 每 tick 只对 `Loaded` 与 `(seed+tick)%10==0` 的离屏 NPC 执行 `brain.action.tick(...)`（`rtsim/src/rule/npc_ai/mod.rs:97,129,155-190`），详见 [错峰调度笔记](../architecture/2026-12-17-staggered-tick-scheduling.md)。

## Alternatives considered

- **每个职业手写状态机/行为树** — 最强的理由是显式、易调试、每个状态一眼可见。被否的原因是共享片段（回家、社交、对话、跟随、受击）在每个职业里重复，优先级抢占与中断语义要重复实现；组合子让 `humanoid()` 用 `interrupt_with` 一行接入事件响应。
- **数据驱动行为脚本（RON/DSL 解释器）** — 最强的理由是策划可热改、无需重编译。被否的原因是运行时解释成本高、类型安全弱、调试困难；Rust 泛型组合子编译期检查状态类型，离屏执行没有解释器开销。
- **完整 GOAP/Utility AI** — 最强的理由是通用、能涌现复杂行为。被否的原因是对于"回家—社交—工作—对话"这类固定套路属于过度设计，且每 tick 评估所有动作对离屏 NPC 太贵；Veloren 选择固定优先级 + 组合子，保留扩展点。

## Consequences

- **收益**：行为可读、可复用、类型安全（状态类型 `S` 由编译器检查）；优先级抢占通过 `with_priority`/`choose` 统一实现；对话等跨 tick 流程用 `timeout` 防止软锁；`Brain` 是 `#[serde(skip)]`（`rtsim/src/data/actor.rs:277-297`），读档后重新惰性构造，避免序列化闭包。
- **代价与已知上限**：组合子嵌套深时调用栈与调试成本上升；行为是代码而非配置，策划不能热改；每个 NPC 的 `Brain` 常驻内存；离屏行为依赖每 10 tick 一次的 `simulated_dt`，反应有延迟。当行为规模或配置化需求超过阈值时，可考虑把部分片段数据化，但根仍保留组合子。

## Verification

- 组合子与优先级：`rtsim/src/ai/mod.rs:89-96,150,177-408,514-608,656-661,764,1051`。
- 行为拼装：`rtsim/src/rule/npc_ai/mod.rs:219,746,1247,1479,1500,1568,1766`；`rtsim/src/rule/npc_ai/movement.rs:208`；`rtsim/src/rule/npc_ai/util.rs:25-56,121,152,177`。
- 调度与持久化边界：`rtsim/src/rule/npc_ai/mod.rs:97,129,155-190`；`rtsim/src/data/actor.rs:273-275,296`。
