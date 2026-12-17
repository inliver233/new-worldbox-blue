# Agent Note: 被否路线——把模拟核心搬进 Bevy ECS，并用中央工作队列统一派工

Status: rejected — 会破坏与原游戏逐 tick 对齐所需的固定顺序/抽签语义，并使无引擎差分回放与测试变难。

## Problem

若希望模拟更“现代”、更能利用多核并方便扩展，最直觉的方案是把 `Pawn`/`Map` 拆成 Bevy 组件，让模拟逻辑写成 Bevy `System` 由 `Schedule`/`SystemSet` 调度，并引入一个中央工作队列：空闲 Pawn 入队，调度器按全局优先级派工、统一处理抢占与并发冲突。诱惑在于：Bevy 已在前端使用（`crates/rimworld_app/Cargo.toml:9-14`），ECS 天然支持并行与组件插入；中央队列能全局控制“最多 N 个搬运工/建造工”，也避免每个 Pawn 重复扫描。

## Proposal

曾拟议的路线（冻结保留）：①将 `rimworld_sim` 改为依赖 Bevy，`Pawn` 拆分为 `Position`、`Needs`、`Job`、`Health`、`WorkSettings` 等组件，`Map` 拆为资源；②主循环由 Bevy `FixedUpdate` 的 `SystemSet` 管线驱动，各子系统用查询（Query）遍历实体，顺序由 `.chain()`/`.before()` 固定；③空闲实体进入中央 `WorkQueue`，调度器每 tick（或每 N tick）按 `WorkSettings` 优先级、日程与距离从全局候选里分配工作，统一写 `Reservation` 做互斥与抢占；④每帧/每步对每个 Pawn 直接广播/拉取工作，而不是让 Pawn 在自己 interval tick 上独立思考。

## Alternatives considered

- **现行方案：无引擎依赖的 `Sim` + 每个 Pawn 在 `interval_part` 上按 ThinkTree/WorkSettings 独立思考 + 声明式 `Reservation`/`Destination` 互斥** — 为何当时考虑/为何最终选它：它直接对应参考实现的执行语义——`Sim::tick` 以固定顺序先逐 Pawn（`crates/rimworld_sim/src/sim.rs:729-882`），`interval_part` 用相机分频与 hash 偏移决定谁在哪个 tick 思考（`sim.rs:1356-1467`），`find_and_start_job`→`think_for`→`think()` 产出 job（`sim.rs:1516-1546`、`3475-3723`、`think.rs:222`），`try_issue_job` 按 `WorkSettings` 有序 giver 列表扫描（`work.rs:534-656`），`start_job` 用 `ReservationManager`/`DestinationManager` 预约互斥（`reservation.rs:84-320`）。这使抽签次数、实体遍历顺序、堆弹出顺序、平局排序都可以逐 tick 对照录制 trace（`crates/rimworld_sim/tests/differential.rs:1-60`），且模拟 crate 不依赖 Bevy（`crates/rimworld_sim/Cargo.toml:9-14`），可无头运行与单测。详细决定见 [引擎无关的确定性模拟核心](../../implemented/architecture/2026-12-17-engine-free-deterministic-sim-core.md)。
- **ECS 混合方案：模拟状态仍为 `Sim`，仅把渲染/UI 用 ECS，模拟 p 在 `Update` 用 Bevy 资源包装** — 为何当时考虑/为何最终选它：这正是本项目实际采用的前端/模拟边界（`crates/rimworld_app/src/main.rs:106-153` 中 `SimState(boot.sim)` 作为 Resource；`FixedUpdate` 的 `tick_sim` 仅循环调用 `Sim::tick`，`main.rs:235-241`），它保留了 ECS 在渲染/输入/UI 上的便利，同时不把模拟语义交给 ECS 调度器。该方案不是被否项，而是现行方案的一部分。

## Risks

该提案被否的核心原因与重提条件：
1. **顺序与抽签不可控**：ECS 查询迭代顺序、并行调度与系统排序需要大量额外约束才能与参考实现的 `Pawn.Tick`/`MapUpdate` 顺序一致；而随机数抽签次数与顺序是行为对齐的一部分（`rand.rs:11-186`、`sim/combat.rs:177-180` 甚至保留了无直接作用但用于对齐抽签的调用）。若并行执行多个 Pawn 的思考/模拟，主流 `Rand` 的计数器序列会被打乱。
2. **中央队列语义不同**：参考实现是“每个 Pawn 按自身优先级独立扫描 + 预留表互斥”，不是中央派工；集中派工会改变“谁先看到目标、谁被预留挡住、何时重新思考”的时序，使 `work_tests.rs` 重放的外部报告 A–N 用例与差分测试难以成立。
3. **测试与回放成本**：模拟若依赖 Bevy，`--check`、无窗口合成 Defs 测试、差分回放都需要启动引擎运行时/插件集合；现行 `tests/` 可在纯 Rust 中构造 `Sim` 与 `GameDefs`。
若未来重提，必须同时满足：不再要求与原游戏逐 tick 对齐（或以显式排序/固定实体遍历/分片随机流重建确定性）；提供独立于引擎的测试层；并证明中央队列的抢占/公平语义不会破坏既有 `WorkGiver`/预留契约。否则维持现行架构。
