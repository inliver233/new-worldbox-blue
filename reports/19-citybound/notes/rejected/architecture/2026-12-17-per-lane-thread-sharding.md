# Agent Note: 把 Citybound 的每车道 Actor 单线程运行时直接扩展为按车道多线程分片

Status: rejected — Citybound 快照本身是单线程事件循环、存在非线程安全全局缓存且每条车道/每次出行各占一个 Actor，证据不足以支撑把这套粒度直接用于百万个体并行模拟

## Problem

自研 WorldBox-like 需要承载百万级个体的高频世界模拟，同时希望复用 Citybound 已验证的"车道聚合跟驰 + 规划差分"思路。一个看似省事的方向是把 Citybound 的 kay ActorSystem 与 `Lane`/`Trip` Actor 直接搬过来，再按车道或空间分片把 Actor 分配到多线程上并行推进。

## Proposal

（冻结保留）以 `cb_simulation` 的 `Lane`、`SwitchLane`、`Trip` Actor 与 `cb_time::actors::Time` 的 tick 广播为基础：
- 保留 `Microtraffic.cars: CVec<LaneCar>` 与 IDM 模型（`cb_simulation/src/transport/microtraffic/mod.rs:19-27, 79-86`；`cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:5-35`）。
- 按 `LaneID.instance_id % N_THREADS` 或空间区块把车道 Actor 分给 N 个线程各自运行 `Time::progress` 的 tick 循环。
- 跨分片交互（`Interaction::{Previous, Next, Conflicting, Switch}` 与 `add_obstacles`，`cb_simulation/src/transport/lane/connectivity.rs:29-54`、`cb_simulation/src/transport/microtraffic/mod.rs:445-464`）通过每 tick 末尾交换消息/障碍物快照实现。

## Alternatives considered

- **保留单线程 Actor 运行时，仅做逻辑分片与节流** — 这是 Citybound 现行做法：`cb_server/main.rs:36-108` 的全部模拟在单个回调内执行，靠 `(ticks % N) == (instance_id % N)` 分频（`cb_simulation/src/transport/microtraffic/mod.rs:254-255`、`cb_simulation/src/economy/households/mod.rs:745-752`）。最强理由是无需处理锁、跨线程消息队列与确定性回放；被否的原因是单核成为上限，不适合百万个体。
- **ECS/数据导向内核 + 按空间区块并行** — 最强理由是组件 SoA 便于 SIMD/cache 与 rayon 分块，且 Citybound 自身也把车辆聚合为 `CVec<LaneCar>`（`cb_simulation/src/transport/microtraffic/mod.rs:19-27`）而非每车一 Actor；被否的原因是若目标包含跨进程协作编辑或服务端/WASM 双端同步，消息边界仍有价值，可后续按"区块内核 + 消息化系统边界"混合实现。
- **保持 Actor 粒度但在多节点间分布（kay 网络）** — Citybound 已有 `Networking`、`global_first`/`global_broadcast` 与 node 0/1 结构（`cb_server/main.rs:51-61`、`cb_browser_ui/src/lib.rs:66-72`）。最强理由是复用现有路由；被否的原因是网络回合式同步（`networking_finish_turn`/`skip_turns`，`cb_server/main.rs:94-104`）面向低频 UI 同步而非高频物理步进，且仓内无并行分片运行的证据。

## Risks

重提该方案前必须满足以下条件，否则会直接踩到本仓库已有的事实：

1. **运行时是单线程且无并行分片入口**：`cb_server/main.rs:32-34` 只额外起 HTTP 线程，`init.rs:126-131` 的线程只用于 Windows 栈大小；仓内无 rayon/工作池/分片调度（见 `cb_server/main.rs:36-108`）。
2. **存在明确的非线程安全全局状态**：`static mut MEMOIZED_BANDS_OUTLINES` 注释 "not thread safe for now"（`cb_simulation/src/transport/construction/mod.rs:131-132`），`static mut OCC_VEG_CELLS`（`cb_simulation/src/environment/vegetation/mod.rs:103, 170-197`），浏览器侧 `static mut SYSTEM`（`cb_browser_ui/src/lib.rs:37-38`）。
3. **Actor 数量随几何细分膨胀**：一次规划会为每段车道、每条变道带、每条交叉口连接车道、每个路口原型分别生成 `Lane`/`SwitchLane` Actor（`cb_simulation/src/transport/transport_planning/mod.rs:351-451, 489-567`；`cb_simulation/src/transport/construction/mod.rs:25-75`），再叠加每张家庭、每次 `Trip` 一个 Actor；百万个体按此粒度会放大消息与调度成本。
4. **错峰语义与跨分片时序耦合**：`Lane` 的加速计算、障碍物推送分别依赖 `ticks % 10`、`(ticks + 1) % 10` 与 `instance_id % 10` 的配对（`cb_simulation/src/transport/microtraffic/mod.rs:254-255, 448-451`），且代码假设每条 Lane/Lane 对只有一个 interaction（`microtraffic/mod.rs:444`）；多线程下若各分片 tick 不同步，这些假设需要重写。
5. **确定性与 RNG 已混入线程随机**：`TripCreator::wake` 用 `thread_rng().shuffle`（`cb_simulation/src/transport/pathfinding/trip/mod.rs:222`），`uuid()` 用 `thread_rng`（`cb_util/src/random.rs:42-44`）；并行化时若不先收口随机源，回放与 diff 稳定性会更差。

若未来确需并行，先完成：移除 `static mut`、把 `(ticks % N) == (instance_id % N)` 节流改为显式分片调度、把车辆/家庭从 Actor 降级为分块数组、统一 RNG 为确定性种子，再评估分片框架；在此之前该路线不予重提。
