# Agent Note: 用数据化 ThinkTree 解释器 + WorkGiver 契约 + 声明式预留来调度 Pawn 行为

Status: implemented

## Problem

多种族、多职业的殖民者在同一套规则下要完成“吃饭、睡觉、娱乐、躲避危险温度、按工作优先级找活、被玩家命令打断、多人不抢同一目标/站位”等行为。若把这些行为写成硬编码的状态机（if 饥饿 then 吃饭 else if 疲劳 then 睡觉 …），规则会随种族/职业/建筑组合爆炸，且无法对应 RimWorld 的 ThinkTreeDef/WorkGiverDef 数据；多人协作还需要在无中央调度队列的前提下解决目标冲突。参考实现把“决策树结构、条件、工作类型与顺序”都放在 Def 数据里，本项目需要让 Rust 实现按同样的数据执行，并能在未实现节点上安全降级。

## Decision

- **树的数据与求值分离**：`crates/rimworld_defs/src/think.rs:15-134` 把 `ThinkTreeDef` 解析为通用 `ThinkNodeSpec { class, sub_nodes, params: XmlNode, save_key }`，不预先枚举节点；`crates/rimworld_sim/src/think.rs:222-575` 的 `think()`/`eval_inner()` 按 `class` 字符串求值：`ThinkNode_Priority`（顺序取首个非空）、`Tagger`、`Subtree`、`SubtreesByTag`（按 `insertTag` 收集并按 `insertPriority` 降序，`327-340`）、`ThinkNode_Conditional*`（`condition()` 返回 `Option<bool>`，`invert` 取反，`667-701`）、`ThinkNode_PrioritySorter`（随机插入打乱后按 `priority()` 权重循环尝试，`288-314`、`645-662`）、`ThinkNode_ChancePerHour_Constant`（2500 tick 冷却、独立种子流、`mtb_event_occurs`，`358-392`）与 `JobGiver_*` 叶子（`393-569`）。未知节点/未实现类走 `_ => { ctx.unsupported.insert(class); None }`（`570-573`），等价于“该 giver 没找到工作”，求值自然落到后续兄弟；每次求值保留 `trail` 供调试（`222-266`）。
- **时间表→权重，工作类型→有序 giver 列表**：`WorkSettings { priorities: Vec<i32> }`（`crates/rimworld_sim/src/work.rs:40-115`），`initialize_with_skills` 默认启用按相关技能均值排序的前 6 个非 always-active 类型和全部 always-active 类型（`57-87`）；非手动模式下 humanlike 启用类型按 3 处理（`96-103`）。`giver_lists`（`129-173`）用 `score = naturalPriority + (4 - priority) × 100_000` 稳定降序展开 giver，并按“最紧急的非紧急类型优先级”阈值把 `emergency` giver 分流到紧急列表；`work_priority` 把日程映射为权重（Work 9.0 / Anything 5.5 / Sleep 3.0 / Joy 2.0，`177-187`）。
- **扫描器契约**：`WorkGiver` trait（`work.rs:257-342`）提供 `should_skip / non_scan_job / potential_things / thing_request / region_request / prioritized / allow_unreachable / has_job_on_thing / job_on_thing / thing_priority / potential_cells / has_job_on_cell / job_on_cell / cell_priority / job_on_target` 等；`try_issue_job`（`534-656`）按列表依次调用 `pawn_can_use`（`352-364`）、非扫描任务、物品/格子扫描，并用 `closest_thing_global`/`closest_thing_reachable`（`383-526`）在距离、优先级、可达性与 region BFS 之间选择目标；第一个产出 `Job` 的 giver 获胜，未实现的 giver 以 `NoWork` 占位（`345-349`、`549`）。`work_giver_for`（`think.rs:832-1014`）按 Def 的 `giver_class` 字符串把约 20 个 `WorkGiver` 实现绑定到数据。
- **任务执行与互斥**：`Job { def, kind: JobKind, forced, urgency, start_tick }`（`job.rs:57-282`），`JobKind` 携带目标与阶段枚举（`284-470`）；`start_job`（`sim.rs:1576-1780`）先 `cleanup_job` 释放旧预留，再按 `JobKind` 向 `ReservationManager`/`DestinationManager`（`reservation.rs:84-320`）预约目标/位置，失败则放弃本次任务；`tick_job`（`sim.rs:3860-4123`）按 `JobKind` 分派到各 `sim/*.rs` 驱动并返回 `JobEvent`（`sim.rs:3743-3801`），`tick()` 统一分发副作用（`sim.rs:787-841`）。`Destination` 在 job 结束后仍占位直到被新目标替换，避免站位抖动（`reservation.rs:251-320`）。玩家强制命令通过 `Command::MoveTo`（`sim.rs:115-118`、`654-682`）创建 `forced` 任务，并在思考查询时克隆预留表移除他人占用（`sim.rs:3476-3483`）。

## Alternatives considered

- **为每个种族/职业硬编码状态机（if/else 或 enum 状态）** — 最强论据：实现直接、性能可控、易于类型检查与调试，不需要解析 XML 节点类名。否掉的原因：本项目的行为规格就是 RimWorld 的 ThinkTreeDef/WorkGiverDef（`docs/architecture.md:42-46` 的关键决策“Data drives behaviour”），硬编码无法跟随数据变化，也无法处理“未知节点安全降级”与 Mod 插入树；逐条复刻时硬编码条件/参数的对应关系会散落各处。
- **引入通用行为树库（如 BehaviorTree 库）+ 黑板，而不是自写解释器** — 最强论据：成熟的节点组合（Sequence/Selector/Decorator/Blackboard）、可视化调试与并行节点，不必手写 `eval`。否掉的原因：RimWorld 的节点语义有特定要求（`PrioritySorter` 的随机插入打乱 + 权重循环、`SubtreesByTag` 的 `insertTag/insertPriority` 注入、`ChancePerHour` 的每节点 2500 tick 冷却与独立种子流、条件 `invert` 与三态未知），把通用库改造成这些语义的成本高于一个约 300 行的解释器；而解释器还能直接产出 `trail` 与 `unsupported` 诊断。
- **中央工作队列/派工器（空闲 pawn 入队，调度器按优先级统一分配）** — 最强论据：便于全局公平与“最多 N 个搬运工”等上限，冲突可在派工时一次解决。否掉的原因：原游戏是每个 pawn 在自己的 interval tick 独立按 `WorkSettings` 与 `ThinkTree` 找工作（`sim.rs:1415-1417`、`think.rs:550-557`），再通过 `ReservationManager` 互斥（`reservation.rs`）；中央队列会改变“谁先选、谁被预留挡住、抽签次数”的时序，破坏逐 tick 对齐。反面讨论见 [被否的 ECS/中央队列路线](../../rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md)。

## Consequences

- **收益**：新增行为优先改 Def 数据（思考树、工作类型/giver/优先级、条件参数）或加一个 `WorkGiver` 实现并注册到 `work_giver_for`；未实现内容不会崩溃；预留机制让每个 pawn 独立思考也不会抢同一目标；`trail`/`unsupported`/`JobEvent` 让“为什么它没干活”可定位；核心实现可脱离引擎单测（如 `work_tests.rs` 用合成 provider 重放外部报告的运行时用例）。
- **代价与已知上限**：解释器与 `work_giver_for` 是手写 `match`，节点/giver 类名来自数据、拼写错误只会静默降级（`think.rs:570-573`）；`PrioritySorter` 的权重仅覆盖 GetRest/Work/GetFood/GetJoy 四类（`think.rs:643-644` 的 `COMPATIBILITY TODO`）；`try_issue_job` 在 `potential_things` 缺省时每次重建物品列表（`work.rs:562-569`），且 `can_reach` 对每个候选跑 A*（`work.rs:211-233`、`403-405`），大规模实体下是性能热点；预留/目标表为线性 `Vec`（`reservation.rs:63`、`265`）且未建模层级预留、敌对抢占与物理交互占用（`reservation.rs:11-15`）。重访信号：需要支持 Mod 自定义节点/职业且不重编译时，把 `match` 改为注册表；当实体数上千时，为工作候选与预留建立索引并把 `can_reach` 换成缓存的连通分量/流场。

## Verification

`work_tests.rs` 与 `sim.rs` 内置测试覆盖工作选择契约与优先级；`think.rs` 含 `PrioritySorter`/`Conditional`/`SubtreesByTag` 合成树测试（`think.rs:1200-1532` 区域）；`--play` 脚本与 `tests/playable_loop.rs`/`colony_loop.rs` 通过真实 UI/模拟入口验证“发现工作→移动→完成”的闭环（本环境未运行，仅静态核对）。
