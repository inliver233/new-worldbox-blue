# Agent Note: 车道 Actor 聚合车辆值数组并按实例错峰推进微观交通

Status: implemented

## Problem

微观跟驰需要对每辆车每 tick 计算加速度并积分位置，但若每辆车都是独立 Actor，仅车辆状态更新就会产生海量消息派发；若每条车道每 tick 全量计算，车流密集时单帧开销随车道数线性上升；若让邻车道直接互相读取车辆数组，则会破坏 Actor 的状态所有权，拆路/重建连接时也容易留下悬挂引用。

## Decision

Citybound 把"车"作为车道 Actor 内部的值数组，只把"车道"和"出行"做成 Actor，并用三层机制控制开销：

- **值的批量表示**：`Lane` 持有 `microtraffic: Microtraffic`，其中 `cars: CVec<LaneCar>`、`obstacles: CVec<(Obstacle, LaneLikeID)>`（`cb_simulation/src/transport/microtraffic/mod.rs:19-27`）。`LaneCar` 只含 `trip: TripID`、`as_obstacle: Obstacle{position: OrderedFloat<f32>, velocity, max_velocity}`、`acceleration`、`destination: PreciseLocation`、`next_hop_interaction: Option<u8>`（`cb_simulation/src/transport/microtraffic/mod.rs:79-86`），其唯一身份是 `TripID`；真正的出行 Actor `Trip` 只保存起终点与监听者，在两端 `RoughLocation` 解析完成后向起点车道 `add_car` 一条 `LaneCar` 并以 `max_velocity = 8.0` 行驶（`cb_simulation/src/transport/pathfinding/trip/mod.rs:16-23, 108-174`）。到达终点时车道回调 `trip.finish(...)`，`Trip::finish` 返回 `Fate::Die` 自我销毁（`cb_simulation/src/transport/pathfinding/trip/mod.rs:70-105, 374-392`）。
- **数组不变量与跟驰模型**：`cars` 保持位置单调不减，每 tick 积分后从尾部向前取 `min` 防超车（`cb_simulation/src/transport/microtraffic/mod.rs:363-370`）；加速度取"前车"与"障碍物"两个 IDM 结果的最小值，无前车/无障碍物时为 `INFINITY`（`cb_simulation/src/transport/microtraffic/mod.rs:305-330`）；IDM 参数为 `car_length=4.0, acceleration=0.4, max_deceleration=5.0, desired_velocity=max_velocity, acceleration_exponent=4.0, minimum_spacing=4.0`，`s* = s0 + max(0, v*T + v*Δv/(2*sqrt(a*b)))`（`cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:5-35`）。
- **按实例错峰**：`Lane::tick` 先 `dt /= MICROTRAFFIC_UNREALISTIC_SLOWDOWN(6.0)`（`cb_simulation/src/transport/microtraffic/mod.rs:42-44, 250`），只有 `ticks % TRAFFIC_LOGIC_THROTTLING == instance_id % TRAFFIC_LOGIC_THROTTLING`（均为 10）才做加速度计算，寻路同理按 `PATHFINDING_THROTTLING = 10` 节流；位置积分仍每 tick 执行（`cb_simulation/src/transport/microtraffic/mod.rs:151-152, 254-255, 286-288, 352-357`）。
- **跨车道只推障碍物**：车道不直接读邻车道的车，而是由 `obstacles_for_interaction` 计算对 `Interaction::Previous/Conflicting/Switch` 的 partner 可见的障碍物列表（`cb_simulation/src/transport/microtraffic/mod.rs:743-799`），并按 `(ticks + 1) % 10 == partner.instance_id % 10` 错峰推给 `direct_partner`（`cb_simulation/src/transport/microtraffic/mod.rs:444-464`）；接收方 `add_obstacles` 先 `retain` 掉来自同一来源的旧集合再追加（`cb_simulation/src/transport/microtraffic/mod.rs:224-231`）。代码注释明确前提 "ASSUMPTION: only one interaction per Lane/Lane pair"（`cb_simulation/src/transport/microtraffic/mod.rs:444`）。
- **交互类型统一交通语义**：`Interaction::{Previous, Next, Conflicting, Switch}` 同时承载图边与让行关系（`cb_simulation/src/transport/lane/connectivity.rs:29-54`）；信号灯由 `timings: CVec<bool>` 按 `(ticks / 30) % len` 取相位（30 tick = 10 模拟秒），交叉口连接车道在规划期即按车道角色算出相位布尔序列（`cb_simulation/src/transport/microtraffic/mod.rs:258-275`；`cb_simulation/src/transport/transport_planning/intersection_connections.rs:230-372`）。

## 端到端链路

1. 家庭决策生成 `TripID::spawn(source, destination, Some(self.id_as()), instant, world)`（`cb_simulation/src/economy/households/mod.rs:557-574`）。
2. `Trip` 向起终点 `RoughLocation` 请求解析；两端成功后在 `location_resolved` 中把 `LaneCar` 发到 `LaneLikeID::from_raw(source.link.as_raw())`（`cb_simulation/src/transport/pathfinding/trip/mod.rs:108-155`）。
3. 起点 `Lane::add_car` 查 `self.pathfinding.routes` 得到下一跳 `outgoing_idx`，按位置插入 `cars`（`cb_simulation/src/transport/microtraffic/mod.rs:154-222`）。
4. 每 tick `Lane::tick` 在命中错峰相位时用 IDM 更新 `acceleration`，随后积分位置与速度；到达终点时 `retain` 中回调 `car.trip.finish(Success)` 并移除；到达交互末端时 `remove` 出车并 `next_lane.add_car(car.offset_by(-start))` 交接给下一条 `Lane` 或 `SwitchLane`（`cb_simulation/src/transport/microtraffic/mod.rs:248-465`）。
5. 浏览器端 `BrowserTransportUI::on_frame` 每帧向所有车道拉 `get_car_info`，收到 `CarRenderInfo` 后按 `from_lane` 缓存并在帧末展平成实例数组写入 React state（`cb_browser_ui/src/transport_browser/mod.rs:59-97, 227-238`）。

相关笔记：[声明式规划差分管线](./2026-12-17-declarative-plan-diff-pipeline.md)、[服务端权威与 WASM UI 同步](./2026-12-17-server-authoritative-wasm-ui-sync.md)。

## Alternatives considered

- **每辆车一个 Actor** — 最强理由是所有权最清晰、可对单车做独立调度与跨节点路由。但每 tick 每车至少一次消息派发与一次调度，且跟驰需要频繁读取前车状态；当前实现用 `CVec<LaneCar>` 线性扫描即可，故未采用。
- **全局中心化调度器按固定分频统一更新全部交通** — 最强理由是行为一致、容易推理。但所有车道会在同 tick 集中计算造成峰值，且需要中心表登记每类系统；当前实现用 `(ticks % N) == (instance_id % N)` 把计算摊到各 tick，无需中心调度器（`cb_simulation/src/transport/microtraffic/mod.rs:254-255`），故未采用。
- **邻车道直接共享引用或读取对方数组** — 最强理由是无需障碍物导出与合并逻辑、行为最精确。但会破坏 Actor 的状态所有权，并在拆路时引入悬挂；当前实现用 `add_obstacles` 的按来源替换与 `direct_partner` 推送保持每条车道只读自己的数据（`cb_simulation/src/transport/microtraffic/mod.rs:224-231, 444-464`），故未采用。

## Consequences

- **收益**：车辆数量不增加 Actor 数；单帧每条车道只在 1/10 的 tick 做 IDM 计算；跨车道通信量按交互边界与错峰相位发放；到达/切换/失败通过 `TripFate` 统一回报（`cb_simulation/src/transport/pathfinding/trip/mod.rs:32-41`）。
- **代价与已知上限**：IDM 计算与位置积分不在同一 tick 执行，且上游障碍物推送延迟 1–10 tick，属于有计划的近似；`add_car` 用线性 `position` 查找插入点、`SwitchLane::tick` 对每辆车 `iter().find` 下一辆，均为 O(n) 到 O(n²)（`cb_simulation/src/transport/microtraffic/mod.rs:202-212, 494-497, 549-557`，多处 TODO "optimize using BinaryHeap?"）；`MICROTRAFFIC_UNREALISTIC_SLOWDOWN = 6.0` 表明车流速度并非真实物理值；`static mut MEMOIZED_BANDS_OUTLINES` 注释 "not thread safe for now"（`cb_simulation/src/transport/construction/mod.rs:131-132`）。
- **重访信号**：当单条车道车辆数增长到线性扫描超过节流预算，或需要把交通并行到多线程时，应改为堆/有序树索引并消除 `static mut` 与 `instance_id` 取模假设。

## Verification

- 结构与字段：`cb_simulation/src/transport/microtraffic/mod.rs:19-105`；`cb_simulation/src/transport/lane/mod.rs:11-18`。
- 公式与参数：`cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:3-35`。
- 节流与交接：`cb_simulation/src/transport/microtraffic/mod.rs:248-465`、`743-799`。
- 路口相位计算：`cb_simulation/src/transport/transport_planning/intersection_connections.rs:230-372`。
