# 19-citybound 二次深挖：交通微观模拟 · 声明式规划 · kay Actor 运行时

> 专项文档（不改动主报告）。仓库：`repos/19-citybound/`，commit `817de551d2bc96c90d0b7c74af4872454f42b44c`（2020-11-20，单快照）。本文面向「交通微模拟 / 声明式规划 / kay Actor 运行时 / landmark 路由与 Trip / 客户端程序化建筑与 KnownState / mmap 持久化与热重载」七个专题，全部结论来自对源码的逐行精读；外部 crate（`kay 0.5.1`、`compact 0.2.16`、`descartes 0.1.20`、`michelangelo 0.2.5`、`kay_codegen 0.3.10`）源码不在仓库内，凡涉及其内部语义处均标 `[推断]`，可直接从调用侧与 `kay_auto.rs` 生成代码证实的标 `[归纳]`。主报告 `REPORT.md` 已覆盖全局概览；本文只做加深、补证与纠错，并显式标出「对主报告的校正」。

本专项精读的核心源文件（全文逐行，不靠片段检索）：
`cb_simulation/src/transport/microtraffic/mod.rs`（802 行）、`microtraffic/intelligent_acceleration.rs`、`transport/lane/mod.rs` 与 `lane/connectivity.rs`、`transport/construction/mod.rs`（690 行）、`transport/pathfinding/mod.rs`（432 行）、`pathfinding/trip/mod.rs`（320 行）、`pathfinding/road_pathfinding/mod.rs`、`transport/transport_planning/mod.rs`（568 行）、`transport_planning/intersection_connections.rs`（372 行）、`transport_planning/smooth_path.rs`（前 180 行 + 尾部）、`transport/ui/mod.rs`、`cb_planning/src/lib.rs`（777 行）、`cb_planning/src/construction/mod.rs`、`cb_planning/src/plan_manager/{mod.rs,interaction/mod.rs,ui/mod.rs}`、`cb_time/src/actors/mod.rs` 与 `units.rs`、`cb_server/{main.rs,init.rs,browser_ui_server.rs}`、`cb_util/src/{config_manager/mod.rs,log/mod.rs,async_counter.rs,random.rs}`、`cb_simulation/src/planning/mod.rs`、`land_use/zone_planning/mod.rs`（462 行）、`land_use/vacant_lots/mod.rs`（363 行）、`land_use/buildings/{mod.rs,architecture/mod.rs,architecture/language.rs}`、`land_use/construction/mod.rs`、`environment/vegetation/mod.rs`、`economy/{market/mod.rs,immigration_and_development/mod.rs,households/mod.rs,tasks/mod.rs,offers/mod.rs}`、`cb_browser_ui/src/{lib.rs,planning_browser/mod.rs,transport_browser/mod.rs,land_use_browser/mod.rs,vegetation_browser/mod.rs,time_browser/mod.rs,households_browser/mod.rs,debug/mod.rs,browser_utils/mod.rs}`、`cb_browser_ui/src/{citybound.tsx,planning_browser/*.tsx,*/Transport.js,*/LandUse.js}`、`modding/architecture_rules.yaml`，以及全部 44 个 `kay_auto.rs`（6,378 行）的抽样与统计。

---

## 1. 交通微观模拟（Microtraffic）

### 1.1 数据布局：车道是 Actor，车是车道内的值数组

Citybound 的「车不是 Actor」不是一句口号，而是一整套围绕 `CVec<LaneCar>` 设计的数据布局。「车」的唯一身份是 `TripID`，只随消息在车道之间搬运值结构体，从不单独分配 actor。

核心字段（`cb_simulation/src/transport/microtraffic/mod.rs:19-27, 46-58, 79-118`）：

| 结构 | 字段 | 类型 | 语义 | 布局/容器 |
|---|---|---|---|---|
| `Microtraffic` | `obstacles` | `CVec<(Obstacle, LaneLikeID)>` | 来自相邻车道/ partnering 的「虚拟障碍物」，附带来源 `LaneLikeID` 用于整批替换 | `compact::CVec`，紧凑堆数组；每项 28 字节左右（`OrderedFloat<f32>` + 2×f32 + RawID） |
| | `cars` | `CVec<LaneCar>` | 本车道上的车辆，按 `position` 升序维护（插入/交换保证） | 值数组，非 Actor |
| | `timings` | `CVec<bool>` | 信号配时位串：非路口车道为空（常绿）；路口连接车道由 `intersection_connections` 生成 | 一位一槽，每槽 30 tick（=10 模拟秒，见 §1.4） |
| | `green` / `yellow_to_green` / `yellow_to_red` | `bool` | 当前灯色与「前瞻 100 tick」灯色；**后两者只写不读**（全仓 grep 证实） | — |
| `Obstacle` | `position` | `OrderedFloat<f32>` | 沿车道弧长坐标（m），必须全序以支持 `sort_by_key` | `Copy` |
| | `velocity` / `max_velocity` | `f32` | 障碍物速度与限速（虚拟停车障碍用 0） | |
| `LaneCar` | `trip` | `TripID` | 唯一身份；到达/失败时回调 `trip.finish(TripResult)` | `Copy`，通过 `Deref<Target=Obstacle>` 复用可见字段 |
| | `as_obstacle` | `Obstacle` | 位置/速度/限速 | |
| | `acceleration` | `f32` | 上一次 `do_traffic` 相位算出的加速度（10 tick 内复用） | |
| | `destination` | `PreciseLocation` | 精确目的地 `(Location{landmark, link}, offset)` | 每次到站判断与下一跳路由 |
| | `next_hop_interaction` | `Option<u8>` | 指向 `Lane.connectivity.interactions` 的下标（Next 或 Switch） | `u8` 上限 255 个交互 |
| `TransferringLaneCar` | `as_lane_car` + `switch_position/velocity/acceleration` + `cancelling` | 值结构 | 在 `SwitchLane` 上做横向变道积分的车 | `Deref` 到 `LaneCar` |
| `SwitchLane` | `microtraffic: TransferringMicrotraffic` | `left_obstacles` / `right_obstacles: CVec<Obstacle>`、`cars: CVec<TransferringLaneCar>` | 独立 Actor，连接左右两条普通车道 | `cb_simulation/src/transport/lane/mod.rs:42-48` |

`Lane` Actor 本身的字段只有五个（`lane/mod.rs:11-18`）：`id`、`construction: ConstructionInfo`、`connectivity: ConnectivityInfo`、`microtraffic: Microtraffic`、`pathfinding: PathfindingCore`。它同时实现 `Actor`、`LaneLike`、`Temporal`、`Link`、`RoughLocation`、`Constructable` 六个角色——这是 kay 用「一个结构体 + 多个 trait 实现」替代 ECS 组件拼装的典型做法。`ConstructionInfo` 里保留了 `progress: f32` 字段，但 `Lane::tick` 中推进施工进度的代码已被注释（`microtraffic/mod.rs:252` 的 `// self.construction.progress += dt * 400.0;`），说明「施工可视化/在途施工」曾设计过但未启用。

为什么用「按位置排序的 `CVec`」而不是空间索引？因为一条车道是一维的：车与车的前后关系、障碍物与车的相对位置、到达目的地的偏移判断都只需要一维弧长坐标 `position`。代价是：插入一辆车要线性扫描找位置（`microtraffic/mod.rs:202-212`，`// TODO: optimize using BinaryHeap?`），`SwitchLane` 每辆车找「下一辆」又是一次 O(n) 扫描（`microtraffic/mod.rs:552-557`），但对每车道几十辆量级足够。

### 1.2 IDM（Intelligent Driver Model）：公式、参数与工程化取舍

`cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:3-35` 实现了教科书 IDM 的简化版：

```
常量：car_length = 4.0 m；a_max = 0.4 m/s²；b = COMFORTABLE_BREAKING_DECELERATION = 0.4 m/s²
      δ（acceleration_exponent）= 4.0；s0（minimum_spacing）= 4.0 m；a_min = -5.0 m/s²
输入：car（速度 v、期望速度 v0 = car.max_velocity）、obstacle、安全时距 T
净距：s = obstacle.position - car.position - car_length
速差：Δv = car.velocity - obstacle.velocity
期望间距：s* = s0 + max(0, v·T + v·Δv / (2·sqrt(a_max·b)))
加速度：a = max(-5.0, 0.4 · (1 - (v/v0)^4 - (s*/s)^2))
```

几个容易抄错的细节：

1. **`s*` 里的舒适减速度是 0.4**，与 `a_max = 0.4` 相同，`sqrt(a·b)=0.4`，所以分母是 0.8；它没有像原论文那样取 b≈2~3 m/s²。整条公式的「刹车」很软，只靠 `-5.0` 的钳制兜底。
2. **`desired_velocity` 取的是 `car.max_velocity`**，而由 `Trip::location_resolved` 生成的车 `max_velocity` 恒为 8.0 m/s（`pathfinding/trip/mod.rs:139-150`）；障碍物自己的 `max_velocity` 在 IDM 里不参与（只有红绿灯停车障碍物构造时 `velocity=max_velocity=0`）。
3. **安全时距 T 有四个档位**：跟车 `2.0`（`microtraffic/mod.rs:312`）、跨车道障碍物 `3.0`（`:325`）、红灯停车线 `2.0`（`:337-345`）、变道带内 `1.0`（`:590`）。
4. **`far_ahead()` 用 INFINITY 作哨兵**（`microtraffic/mod.rs:60-67`）：`position=velocity=max_velocity=INFINITY`，于是 `net_distance=∞`、`Δv=-∞`、`s*/s=0`，IDM 退化为自由流项 `a_max·(1-(v/v0)^4)`。注意这里若 `car.max_velocity` 为 0 会除零，但生产路径不会出现。
5. **所有车同 tick 的限速都是 8.0 m/s**，没有按道路等级或车道分速度；`velocity` 下限钳到 0（不允许倒车），上限 `min(max_velocity)`。

### 1.3 `Lane::tick` 的完整执行顺序与「10 tick 相位错峰」

`impl Temporal for Lane`（`microtraffic/mod.rs:248-466`）每个 tick（每 1/3 模拟秒）都被 `Time::progress` 的全局广播唤醒一次，但真正昂贵的跟驰计算被 `do_traffic` 门控：

1. `dt = dt / MICROTRAFFIC_UNREALISTIC_SLOWDOWN`，`MICROTRAFFIC_UNREALISTIC_SLOWDOWN = 6.0`（`:42-44, 250`）。所以微交通里的有效步长是 `(1/3)/6 = 1/18 ≈ 0.0556` 模拟秒——注释写明「让时间走慢点，好继续用现实单位值（8 m/s、4 m 车长）但视觉上看得清」。
2. `do_traffic = ticks % 10 == instance_id % 10`（`:254-255`）；`pathfinding_tick` 同理用 `PATHFINDING_THROTTLING = 10`（`:151-152, 286-288`）。**两条错峰相位互相独立**，同一条车道可能在某 tick 做跟驰、下一批 tick 做寻路。
3. 红绿灯：由 `timings` 与 `(ticks/30) % timings.len()` 得到 `green`，并顺手算 `(ticks+100)/30` 的 `yellow_to_green` / `yellow_to_red`（`:257-275`）。`timings` 为空则恒绿。
4. 灯色广播：若 `old_green != green || do_traffic`，遍历 `Interaction::Previous { previous, .. }`，向上一车道发 `previous.on_signal_changed(self.id, green)`（`:277-284`）；对端把 `Interaction::Next { next == from, green }` 的 `green` 覆写（`:235-245`）。即**灯色状态保存在上游车道的 Next 交互里**，这样上游车在靠近车尾做加减速时可以直接读到信号（`:332-348`）。
5. `do_traffic` 时：先 `obstacles.sort_by_key(position)`（O(k log k)）；然后线性扫 `cars`（已按位置升序）：
   - `next_obstacle` 取 `cars[c+1]` 或 `far_ahead()`，算 `next_car_acceleration = IDM(car, next_car, 2.0)`；
   - 另一路用单调前进的障碍物迭代器跳过 `position < car.position + 0.1` 的障碍物，取第一个前方障碍物算 `IDM(car, obstacle, 3.0)`；没有则 `INFINITY`；
   - `car.acceleration = min(车→车, 车→障碍物)`；若 `car.next_hop_interaction` 指向 `Interaction::Next { green: false }`，再取 `min` 于一个构造在 `length + 2.0`、`velocity=0`、`max_velocity=0` 的「红灯停车线障碍物」，时距 2.0（`:332-348`）；
   - 注意「车→车」用 `cars[c+1]`（位置更高的一辆）而不是空间查询，前提是 `cars` 始终保持位置有序。
6. **位置与速度积分在门控之外、每 tick 都做**（`:352-361`）：`position += dt·velocity; velocity = clamp(velocity + dt·acceleration, 0, max_velocity)`。也就是说加速度每 10 tick 刷新一次，期间用旧值线性积分（0.556 模拟秒的「控制周期」）。
7. **防穿透的硬约束**（`:363-370`）：积分后从后往前做 `cars[i].position = min(cars[i].position, cars[i+1].position)`，保证后车不会越过前车（哪怕 IDM 因 dt 偏大而算出穿透）。这是数值保护，不是物理碰撞。
8. **到达处理**（`:374-392`）：`retain` 掉 `destination.location == self.pathfinding.location && position >= destination.offset` 的车，调用 `car.trip.finish(TripResult{ location_now: None, fate: Success(current_instant) })`——`finish` 会通知 `TripListener` 并让 Trip actor `Fate::Die`。
9. **跨车道交接**（`:394-442`）：循环从队尾向前找第一辆 `next_hop_interaction` 满足条件的车：`Interaction::Switch { start, end, via, .. }` 且 `position > start && position > end - 300.0`（`300.0` 这个魔数疑似想表达「临近变道区」却写成减法，见 §7 避坑），或 `Interaction::Next { next, .. }` 且 `position > construction.length`；然后 `cars.remove(idx)` 并 `next_lane.add_car(car.offset_by(-start), Some(self.id_as()), current_instant, world)`。注意 `offset_by` 让车辆在新车道的 `position` 为「越界量」（≥0），所以车在交接瞬间位置连续。
10. **障碍物推送的相位对齐**（`:444-464`）：对每个交互，若 `(ticks + 1) % 10 == partner.instance_id % 10`，就调用 `obstacles_for_interaction(interaction, cars, obstacles)`，把结果整批发给 `interaction.direct_partner().add_obstacles(obstacles, self.id_as(), world)`。对端 `add_obstacles` 先 `retain(|received_from != from)` 再 `extend`（`:224-231`）——**同一来源的障碍物是整批替换而非增量合并**，因此不会累积重复。

`obstacles_for_interaction`（`:743-799`）按交互类型生成三个来源的虚拟障碍：
- `Conflicting { start, conflicting_start, end, can_weave, .. }`：若 `can_weave`（两车道方向在入口或出口 `rough_eq_by(..., 0.1)`，`transport/construction/mod.rs:297-302`），把 `[start, end)` 区间内（带 2 秒速度前瞻：`pos + 2·vel >= start`）的车平移 `-start + conflicting_start` 后作为障碍物透传；否则只要有一辆车满足 `pos + 2·vel > start && pos - 2 < end`，就只回一个位于 `conflicting_start`、速度 0 的**单个静止占位障碍物**（相当于整段冲突区被「锁住」），否则空数组。
- `Switch { start, end, .. }`：透传 `[start, end)` 内的车（同样 2 秒前瞻）。
- `Previous { previous_length }`：取本车道 `position >= -2.0` 的第一辆车（或首个障碍物），`offset_by(previous_length)` 后发给上一车道——也就是「上一车道在它的末端看见我的队首在哪里」。
- 其它（`Next` 等）返回 `None`。

这套「推送式障碍物」意味着：**车道不主动拉取邻居状态，而是由上游/冲突方按相位推送快照**；`(ticks+1) % 10 == partner` 让推送恰好发生在对端下一次 `do_traffic` 的前一个 tick。`[推断]`：由于 kay 消息在批处理中按队列顺序投递，这一相位差保证对端在真正计算 IDM 时手中是「刚更新过的」障碍物；但对端自己当 tick 的车辆积分仍使用上一份障碍物，属于可接受的一 tick 延迟。

### 1.4 信号灯：相位由几何贪心生成，配时单位是「连接车道数 × 10 模拟秒」

信号灯的推导在 `cb_simulation/src/transport/transport_planning/intersection_connections.rs:230-371`，运行时在 `microtraffic/mod.rs:257-284`。

**静态推导（规划期）**：
1. 对每个路口 `IntersectionPrototype`，先把每个 incoming/outgoing 组的连接器按「到基准点方向右正交投影」升序排成由内到外（`intersection_connections.rs:10-26`）。
2. `role_between_groups`（`:30-79`）依据入口方向与「入口→出口位移」夹角判定 `straight`（< `FRAC_PI_6` 即 30°）、`outer_turn`（右转）、`u_turn`（两端位置在 `LANE_DISTANCE×4.0` 内且方向相反、`rough_eq_by(-dir, 0.1)`）或 `inner_turn`。
3. 每条进口/出口车道组用 7 分支表分配转弯角色（`:98-107`）：例如 `(has_inner, has_straight, has_outer)` 为 `(true, true, true)` 时内/外各 `n_lanes/4`（至少 1）；`(false, true, true)` 时外转 `n_lanes/3`；`(true, false, false)` 全为内转；再按车道序号把 `l==0 && has_inner_turn` 标 `u_turn`、`l<n_inner` 标 `inner_turn`、`n_lanes<3 || 中间段` 标 `straight`、`l >= n_lanes - n_outer` 标 `outer_turn`（`:109-122, 151-164`）。
4. 对每一对（进入组，驶出组）用 `ArcLinePath::biarc(start.position, start.direction, end.position, end.direction)` 生成连接车道曲线（角容差 0.6 弧度），车道数 `max(相关入口数, 相关出口数)`，缺的一侧用最后一个连接器截断（`:167-228`）——这就是路口内那批 `on_intersection=true` 的 `Lane`。
5. 相位贪心（`:231-355`）：`compatible(a, b)` 要求两批车道的任意两两组合**要么同起点（同进口）**，要么「终点不同且不相交」（`:242-250`）；主循环交替进入「直行优先（straight→outer→inner/u）」与「内转优先（inner/u→outer→straight）」两套角色顺序，每轮先从 `unused_connecting_bundles` 里 `retain` 出兼容的 bundle，再用 `connecting_lane_bundles` 全表做一次「reuse 兼容补全」（`:314-350`）——这一步允许已分配过的 bundle 被再次写进当前相位，从而得到「直行在两个相位都亮」的常见相位设计。每轮相位 `duration = current_lanes.len()`（**该相位内连接车道原型的总数**，`:352`）。
6. 最终 `timings`（`:357-370`）：对每个 `(incoming, outgoing)` bundle，按相位顺序把 `in_phase` 这个 bool 重复 `duration` 次拼成 `CVec<bool>`，挂到该 bundle 的每个 `LanePrototype.1` 上。
7. `LanePrototype(path, timings)` 比较相等（`morphable_from`，`transport_planning/mod.rs:68-77`）要求路径 `rough_eq_by(0.05)` 且 timings 完全相同；普通路段 `LanePrototype` 的 timings 为空 `CVec::new()`（`transport_planning/mod.rs:546-549`）。

**运行时（`microtraffic/mod.rs:257-284`）**：
- `green = timings[(ticks / 30) % timings.len()]`，一个 bool 槽持续 30 tick = 10 模拟秒。结合上面的 `duration = 相位内连接车道数`，得到 **一个相位的绿灯时长 = 该相位连接车道原型数 × 10 模拟秒**。这是「按车道数配时」的占位权重，不是真实配时器；`yellow_to_green/yellow_to_red` 用 `(ticks+100)/30` 前瞻约 33 模拟秒，但全仓没有任何地方读取这两个字段（grep 证实只出现在定义与赋值处），属于**死代码/半成品**。
- `on_signal_changed(from, new_green)`（`:235-245`）只改匹配 `next == from` 的 `Interaction::Next.green`。新接入的车道靠 `if old_green != green || do_traffic` 周期性重发灯色（注释自称 hacky，`:277-278`）。
- 车辆红灯判断只看**自己 `next_hop_interaction` 是否为 `Interaction::Next` 且 `green == false`**：若是，则把车道末端 `length + 2.0` 当成静止障碍物做 IDM 制动（`:332-348`）。也就是说：**灯色只约束进入下一节点（路口连接车道本身）的入口，不对已在路口内的车生效**；路口内部冲突由 `Conflicting` 交互的障碍物处理。

### 1.5 换道：`SwitchLane` 的横向二次动力学与「危险取消」

换道不是「瞬间改 `next_hop_interaction`」，而是规划期把两条相邻同向、重叠长度 > `MIN_SWITCHING_LANE_LENGTH (6.0)` 的车道中间生成一条 `SwitchLane` 车道（`transport_planning/mod.rs:454-522`：两条带 `±(0.5·LANE_DISTANCE + 0.5·SWITCHING_LANE_OVERLAP_TOLERANCE)` 偏移的 Band 做 `AreaEmbedding(30.0)`，取同时含 Left 与 Right 标签的唯一片段）。`SwitchLane` 构造后：

- `connect_switch_to_normal`（`transport/construction/mod.rs:526-616`）把 `SwitchLane` 起点/终点投到普通车道路径上（容差 `MAX_SWITCHING_LANE_DISTANCE = 0.6·LANE_DISTANCE`；起点贴近、终点在 3m 内），记录 `connectivity.left/right = Option<(LaneID, start_on_other, end_on_other)>` 及分段距离映射 `left_distance_map/right_distance_map: CVec<(N, N)>`。随后给左右两条目标车道各加一个 `Interaction::Switch { via, to, is_left, start, end }`：左车道得到 `to = right, is_left = false`，右车道得到 `to = left, is_left = true`（`:587-613`）。路由代价里 `LANE_CHANGE_COST_LEFT = 5.0`、`LANE_CHANGE_COST_RIGHT = 3.0`（`road_pathfinding/mod.rs:136-137`），左变道更贵。
- `LANE_CHANGE_COST` 的 `successors()` 方向是「从左车道经 Switch 到右车道」记 `is_left=false` 的代价（右变道 3.0），`predecessors()` 反向（`road_pathfinding/mod.rs:48-90`）。
- 源头车道把车交给 `SwitchLane` 的条件（`microtraffic/mod.rs:406-415`）：`position > start && position > end - 300.0`。`add_car` 时用 `interaction_to_self_offset(car.position, from_left)` 在分段线性映射表上把「源车道弧长」换算到「SwitchLane 弧长」，并把横向状态初始化为 `switch_position = ±1.0`（`from_left` 时为 -1）、`switch_velocity = 0`、`switch_acceleration = 0.3·(∓1)`（`microtraffic/mod.rs:468-498`；`lane/mod.rs:75-123`）。
- 每 tick 的横向积分（`microtraffic/mod.rs:610-625`）：`switch_position += dt·switch_velocity; switch_velocity += dt·switch_acceleration`，并把横向速度钳到 `|switch_velocity| ≤ velocity / 12`（约 4.8° 的等效侧偏角）。
- 危险取消（`:549-613`）：在 `do_traffic` 里对本开关车道内的车依次检查：下一辆车（O(n) `find`）、左/右车道障碍物（若 `switch_position < 0.3 || switch_acceleration < 0.0` 才看左；右反之），任一障碍物位置 `< car.position + 0.1` 即标 `dangerous=true` 并忽略之（`filter_map` 返回 `None`），否则用 `IDM(T=1.0)` 取 min；另外加一条「终点前收敛」约束 `switch_before_end_velocity = (length + 1.0 - position) / 1.5`，`switch_before_end_acceleration = 该速度 - car.velocity`，与 IDM 结果取 min。若 `dangerous && !cancelling`，把 `switch_acceleration` 取反并置 `cancelling = true`，即**放弃变道、退回原车道**。
- 完成/退回（`:645-735`）：`switch_position > 1.0` 或（越过终点且纵向加速度 > 0）→ 交给右车道；`< -1.0` 或（越过终点且加速度 ≤ 0）→ 交给左车道；交接时用 `right_start + self_to_interaction_offset(position, false)` 把 SwitchLane 弧长换回目标车道弧长。目标车道以 `add_obstacles` 方式收到 SwitchLane 里「偏向我方」的车（`:694-734`，同样 `(ticks+1) % 10 == 目标车道 instance_id % 10` 相位对齐）。
- 渲染上的横向位移：`position2d + 2.5 · direction.orthogonal_right() · switch_position`，方向向量叠加 `0.3 · switch_velocity`（`transport/ui/mod.rs:120-144`）。

`SwitchLane` 在数据模型上是一个独立的 Actor（`SwitchLaneID: Into<LaneLikeID>` 通过 `from_raw` 强转），`cb_simulation/src/transport/microtraffic/kay_auto.rs:99-129` 显示 `LaneID` 与 `SwitchLaneID` 都转成同一个 `LaneLikeID`、`TemporalID`，所以普通车道和变道带可以共用 `add_car`/`add_obstacles` 接口（`LaneLike` trait）。

### 1.6 路口连接与冲突交互

路口里的物理连接由三类 `Interaction` 组成（`cb_simulation/src/transport/lane/connectivity.rs:28-53`）：

- `Previous { previous, previous_length }` / `Next { next, green }`：由 `Lane::connect` 按端点 `rough_eq_by(..., LANE_CONNECTION_TOLERANCE=0.1)` 自动配对（`transport/construction/mod.rs:164-232`）。`spawn_and_connect` 用 `LaneID::global_broadcast(world).connect(...)` 把新车道端点发给**所有车道**，命中者再回 `other.connect(..., reply_needed=false, ...)`——这是 O(车道数) 的几何匹配，每次建路都要广播一跳。
- `Conflicting { conflicting, start, conflicting_start, end, conflicting_end, can_weave }`：路口内连接车道在 `start_connecting_overlaps` 后互相调用 `connect_overlaps`（`:158-162, 234-322`），对每条路径取 `Band::new(path, 4.5)` 求轮廓相交，交点数 ≥2 时用 `minmax_by_key` 取进入/退出交点并换算成弧长；`can_weave` 由两侧路径在进入或退出交点的方向 `rough_eq_by(0.1)` 决定（同向汇入可穿插）。相交的处理在 `obstacles_for_interaction` 里变成「有人进重叠区就整区放一个静止占位障碍」（§1.3）。
- `Switch { via, to, is_left, start, end }`：见 §1.5。

`Lane::connect` 里还有一个值得注意的时序：每连上一条边就调用 `Link::on_connect(self)`，把 `pathfinding.routing_timeout` 重置为 `ROUTING_TIMEOUT_AFTER_CHANGE = 15`（`pathfinding/mod.rs:27-29`），即拓扑变化后 15 个 `pathfinding_tick`（每个 10 tick 一次）才开始重算路由——由 §4 详述。

**全局广播建路的复杂度**：`spawn_and_connect` 对每条新车道做一次 `LaneID::global_broadcast(world).connect(...)`，每条已有车道都要比较两个端点；建 n 条车道总计 O(n²) 条消息。`debug::plan_grid` 默认 10×10 网格、2+2 车道（`cb_browser_ui/src/planning_browser/mod.rs:74-92`，`cb_browser_ui/src/debug/mod.rs:13-60`）在开发机可承受，但这是规模上限的直接证据。

### 1.7 实例错峰（staggering）与规模数字

Citybound 没有并行线程，所有「吞吐」来自三件事：**按实例 ID 取模错峰**、**按相位对齐的批量消息**、**按需增量**。可验证的数字如下：

| 项 | 值 | 锚点 | 说明 |
|---|---|---|---|
| 模拟 tick 率 | 3 tick / 模拟秒 | `cb_time/src/units.rs:1-2` | `TICKS_PER_SIM_SECOND = 3`；1 tick 的 `dt = 1/3 s` |
| 微交通时间缩放 | ÷6.0 | `microtraffic/mod.rs:44` | 有效步长 1/18 s；车辆表观速度约为现实 1/6 |
| 跟驰相位 | 10 tick | `microtraffic/mod.rs:151, 254-255` | `ticks % 10 == instance_id % 10`，每车道每 3.33 模拟秒算一次 IDM |
| 寻路相位 | 10 tick | `microtraffic/mod.rs:152, 286-288` | 同车道与跟驰独立 |
| 障碍物推送相位 | 提前 1 tick | `microtraffic/mod.rs:448-450, 694-716` | `(ticks+1) % 10 == partner.instance_id % 10` |
| 家庭衰减相位 | 12 tick | `households/mod.rs:745-752` | `(ticks + instance_id) % (4×3) == 0` |
| 信号槽时长 | 30 tick = 10 模拟秒 | `microtraffic/mod.rs:262, 268, 274` | `(ticks/30) % len`；槽数 = 各相位连接车道数之和 |
| 到达/碰撞保护 | 每 tick | `microtraffic/mod.rs:352-370` | 积分与 `min` 钳制在 `do_traffic` 之外 |
| 车容量预分配 | 600,000 instances | `cb_browser_ui/src/transport_browser/mod.rs:64` | `Vec::with_capacity(600_000)` 是作者对规模的心理上限线索 |
| 植被原型预分配 | 100,000 | `cb_simulation/src/environment/vegetation/mod.rs:110` | `Vec::with_capacity(100_000)`；自然生长网格 100×100 格（-50..50） |
| 网格批大小 | 2000 | `cb_browser_ui/src/planning_browser/mod.rs:228-240`；`transport_browser/mod.rs:51-53` | `MeshGrouper::new(2000)` |
| 网络批量 | 500,000 字节；ok-turn-dist 2/10/30；skip-ratio 5 | `cb_server/init.rs:82-105` | local 默认 2、lan 10、internet 30；`skip_turns.min(100)`（`main.rs:102`） |
| 服务器帧上限 | 120 FPS | `cb_server/init.rs:221-227`；`main.rs:106` | `sleep_if_faster_than(120)` |
| 速度档位 | 0（暂停）~32× | `cb_browser_ui/src/time_browser/Time.js:18-28` | `newSpeed = 2^(slider-1)`，滑条 max=6 |

**没有 repo 内 benchmark 数字**。真正的吞吐约束是：`Time::progress` 每帧循环 `speed` 次，每次 `TemporalID::global_broadcast(world).tick(dt, instant, world)` 向所有 `Temporal` 实现者（每条 `Lane`、每条 `SwitchLane`、`Construction`、`TaskEndScheduler`、8 种 household、`ConfigFileWatcher`）各发一条消息；每 tick 每条车道至少收 1 条 tick 消息，`speed=32` 时一帧就是 32 轮全局广播消息，且 `Lane::tick` 之外还有 `obstacles` 推送与 `SwitchLane` 双向推送。这是单线程下车辆规模的真正天花板：**吞吐 ≈ 每 tick 可处理的车道消息数 × 每条车道可承载车辆数 / 10（跟驰相位）**，与车辆总数无关（除非车多到单车道 `cars` 的排序/插入变慢）。

---

## 2. 声明式规划（Declarative Planning）

### 2.1 数据模型与内容哈希原型 ID

`cb_planning/src/lib.rs` 定义了一套与具体领域无关的「声明式规划内核」，`cb_simulation/src/planning/mod.rs` 负责把它实例化为 `CBPlanningLogic`（`cb_simulation/src/planning/mod.rs:12-25`）。

**核心类型链**（`cb_planning/src/lib.rs:27-48, 50-81, 230-235`）：

- `Gesture<GI: GestureIntent> { intent: GI }`，身份 `GestureID(pub Uuid)`；`StepID(pub Uuid)`；`Plan { step_id, gestures: CHashMap<GestureID, Gesture<GI>> }`；`VersionedGesture(Gesture<GI>, StepID)`。
- `PlanHistory { gestures: CHashMap<GestureID, VersionedGesture<GI>>, steps: CVec<StepID> }`：`steps` 是提交步骤的时间线，`gestures` 是「当前最新版本」映射。
- `Project { undoable_history: CVec<Plan>, ongoing: Plan, redoable_history: CVec<Plan> }`：用户侧编辑模型；`start_new_step()` 把 `ongoing` 推入 `undoable_history` 并清空 `ongoing`（`:254-257`）；`set_ongoing_step(current_change)` 覆盖 `ongoing` 并清空 redo 栈（`:259-262`）；`undo()` / `redo()` 在两条栈间搬运整步（`:264-276`）。
- `PrototypeID(u64)`（`:632-643`）：`from_influences<H: Hash>(influences) = PrototypeID(seed(influences).next_u64())`，`add_influences(self, influences) = PrototypeID(seed((self.0, influences)).next_u64())`。`seed()` 是 `FnvHasher`（`cb_util/src/random.rs:8-40`），`FnvRng::next_u64()` 第一次返回的就是种子本身，所以 **`PrototypeID` 等价于「对 influences 做 FNV-1a 哈希」的 64 位值**；`add_influences` 是把旧哈希与新影响一起再哈希（链式内容寻址）。
- `Prototype<PK> { id: PrototypeID, kind: PK, representative_position: P2 }`（`:611-630`）。
- `PlanResult<PK> { prototypes: CHashMap<PrototypeID, Prototype<PK>>, grid: PrototypesSpatialGrid<PK> }`（`:475-479`）。
- 领域实例：`CBGestureIntent::{Road(RoadIntent), Zone(ZoneIntent), Building(BuildingIntent), Plant(PlantIntent)}`；`CBPrototypeKind::{Road(RoadPrototype), Lot(LotPrototype), Plant(PlantPrototype)}`（`cb_simulation/src/planning/mod.rs:33-48`）。

**内容哈希的真正来源**（以道路为例，`cb_simulation/src/transport/transport_planning/mod.rs:284-310, 313-345, 444-449, 510-525`）：
- 路口 `PrototypeID::from_influences(该区域 pieces 的 own_right_label 列表)` 再 `add_influences([起点 x.to_bits(), y.to_bits()])`；label 本身是 `(GestureID, StepID, RoadPart)`，所以**同时含手势 UUID、步骤 UUID 与几何 bits**。
- 路段：`PrototypeID::from_influences((gesture_id, step_id, offset_i))`（`offset_i = ±(lane_i+1)`），被路口切割后再 `add_influences((exit_influence, entry_influence))`（两个相邻路口/路段的 id）。
- 变道带：`own_id` + 左右标签列表 + 起点 x/y bits（`:510-519`）。
- 地块（`zone_planning/mod.rs:197-219, 394-414, 443`）：`gesture_id` + `step_id` + 面片首点 bits + 被压占的 Paved 原型 id；vacant lot 再加边界全部点 bits；`Lot.original_lot_id = seed(influenced_id).next_u32()`。
- 植被自然生长：`(gesture_id, x_cell, y_cell)`；田野植株：`(id, i)`（`environment/vegetation/mod.rs:142-149, 209-216`）。

**这意味着**：原型 ID 对「几何 + 手势版本」敏感；只要用户拖动一下手势，`step_id` 变了，所有下游原型的 ID 都变（旧 ID 变 Destruct、新 ID 变 Construct），morph 只能救回那些几何近似相等或「旧面积包含新中心」的少数原型。这是设计上的有意取舍（换来无需维护稳定持久 ID 的 diff），代价是任何编辑都会造成整片原型的 ID churn（见 §7）。

**空间差分网格 `PrototypesSpatialGrid`**（`:356-473`）：
- 网格单元边长 `PROTO_SPATIAL_GRID_CELL_SIZE = 100.0` m，键 `(i32, i32)` 由 `representative_position` 除以 100 取整得到。
- 每格 `PrototypesSpatialCell { content_hash: PrototypeID, members: CVec<PrototypeID> }`，`members` 用 `binary_search` 维持有序（`:385-387, 415-420`）；每次插入/删除都重算 `content_hash = PrototypeID::from_influences(&members)`（注意新建格子时用的是 `from_influences(proto.id)` 而不是 `from_influences(&members)`，`:398` vs `:389, 421`——单成员格子的哈希在「新建」与「后续更新」两条路径上不一致，会让差分走成员归并的慢路径，见 §7）。
- `difference(&self, other)`（`:424-472`）：遍历 self 的格子；同坐标先比 `content_hash`，相同直接跳过；不同则对两个有序 `members` 做归并式 diff，分别收集 `only_in_self` / `only_in_other`；self 有而 other 没有的格子成员全部进入 `only_in_self`；最后把 other 独有的格子全部进入 `only_in_other`。

**动作生成 `PlanResult::actions_to(&self, other)`**（`:489-568`）：
1. `unmatched_existing_ids, unmatched_new_ids = self.grid.difference(&other.grid)`（self 是旧结果，other 是新结果）。
2. 对每个旧未匹配 id，在**新未匹配列表**里线性 `position` 找第一个满足 `other.prototype(new).morphable_from(self.prototype(old))` 的 new（O(n·m)）；命中则生成 `Action::Morph(old, new)`、把 new 原型克隆进 `new_prototypes`，并从 `unmatched_new_ids` 移除。
3. 剩余 new → `Action::Construct(id)` 并入 `new_prototypes`；剩余 old → `Action::Destruct(id)`。
4. 返回 `(ActionGroups(CVec<IndependentActions>), CVec<Prototype>)`，其中动作组固定顺序 `[Destruct 组, Morph 组, Construct 组]`（`:557-567`）——**先拆、再改、最后建**。
5. `morphable_from` 的领域判定：`LanePrototype` 路径 `rough_eq_by(0.05)` 且 `timings` 逐位相等；`SwitchLanePrototype` 路径 `rough_eq_by(0.05)`；`IntersectionPrototype` 只比 `area.rough_eq_by(0.1)`（带 `// TODO: make this better!!`，`:144-148`）；`LotPrototype`（`land_use/construction/mod.rs:28-33`）要求新旧都非 Vacant 且 `other.lot.area.contains(self.lot.center_point())`；`PlantPrototype` 要求位置 `rough_eq_by(0.5)` 且类型相同（`environment/vegetation/mod.rs:54-57`）。

### 2.2 从手势到原型：线性推导管线，而非 YAML 规则树

先澄清一个容易混淆的点：**本仓库里「规划推导」本身不是 YAML 规则树**。YAML 规则树（`modding/architecture_rules.yaml`）只用于**程序化建筑几何**（§5.3）；规划层的「规则」是硬编码在 Rust 里的三个纯函数步骤，通过 `PlanningLogic` trait 串成管线（`cb_planning/src/lib.rs:746-777`）：

```rust
pub type PlanningStepFn<PL> = fn(&PlanHistory<PL::GestureIntent>, &PlanResult<PL::PrototypeKind>)
    -> Result<Vec<Prototype<PL::PrototypeKind>>, AreaError>;

fn calculate_result(history) -> Result<PlanResult, AreaError> {
    let mut result = PlanResult::new();
    for f in Self::planning_step_functions() {
        let new_prototypes = f(history, &result)?;     // 传入前序阶段的累计结果
        for prototype in new_prototypes { result.grid.add_protoype(&prototype); result.prototypes.insert(...); }
    }
    Ok(result)
}
```

`CBPlanningLogic::planning_step_functions()` 固定为三步（`cb_simulation/src/planning/mod.rs:19-25`）：
1. `transport::transport_planning::calculate_prototypes`：由所有 `Road` 手势生成 `PavedArea`、`Intersection`（含连接车道与 timings）、`Lane`、`SwitchLane` 原型。
2. `land_use::zone_planning::calculate_prototypes`：读取第 1 步结果里的 `PavedArea` 与 `Lane`，把已有 `Building` 手势按铺装裁剩余面；由 `Zone` 手势生成 `Vacant` 地块；对起点距原点 >300m 的每条 `Lane` 按 8 个八分圆各取最远者生成 `NeighboringTownConnection` 地块（`zone_planning/mod.rs:244-348`）。
3. `environment::vegetation::calculate_prototypes`：读取前两步结果里的 `PavedArea`、占用地块的 `footprint_area(lot, style, 5.0)`，用绕数（winding number）排除已建区域后生成 `Plant` 原型；对 `Field` 地块沿边界按 `seed(lot.original_lot_id)` 随机间隔 5–60m 撒树（`vegetation/mod.rs:105-247`）。

**全量重算**：`calculate_result` 每次从 `PlanResult::new()` 开始，不做增量；所谓「增量」只存在于 ① `PrototypesSpatialGrid::difference` 的产物 `ActionGroups` ② `PlanResult::update_for` 发往客户端的 `PlanResultUpdate` ③ `PrototypesSpatialGrid` 按 100m 格子内容哈希的剪枝。「推导本身 O(全部手势)」是拖动时卡顿的根源之一（另一根源是 `set_intent` 每次都 `invalidate` 预览缓存，`plan_manager/interaction/mod.rs:200-202` 的 TODO 也承认这点）。

**源文件里的注释印证作者意图**：`cb_planning/src/lib.rs:23-25` 写着 “idea for improvement: everything (Gestures, Prototypes) immutable (helps caching); everything separated by staggered grid (to save work)”——即作者明确知道当前推导没有做「按网格分批增量推导」。

### 2.3 规划管理器与「人工项目」注入

`PlanManager<Logic>`（`cb_planning/src/plan_manager/mod.rs:25-32`）持有 `master_plan`、`master_result`、`projects: CHashMap<ProjectID, Project>`、`implemented_projects`、`ui_state: PlanManagerUIState<Logic>`（预览缓存）。

- `start_new_project(project_id)`：插入空 `Project`（`:72-74`）。
- `implement(project_id)`（`:76-107`）：**先从 `projects` 里 `remove` 取出项目**，然后 `master_plan = project.apply_to(&self.master_plan)`（即 `and_then(&undoable_history)`，不含 `ongoing`）；`Logic::calculate_result(&master_plan)`；成功则 `master_result.actions_to(&result)` → `ConstructionID::<PK>::global_first(world).implement(actions, new_prototypes, world)`，把项目记入 `implemented_projects`，更新 `master_result = result`，`ui_state.invalidate_all()`。**失败分支（`Err(err)`）只写一条错误日志，没有把 `project` 放回 `projects`**（`:97-106`）——一旦几何推导失败（如 `AreaError`），用户未提交的项目会静默丢失，这是明确的健壮性缺陷。
- `implement_artificial_project(project, based_on: &CVec<PrototypeID>)`（`:109-130`）：校验 `based_on` 中所有原型仍存在于 `master_result.prototypes`（乐观并发/失效保护），否则打印 “Tried to implement artificial project based on outdated prototypes”；通过则 `ProjectID::new()` 插入并调用 `implement`。**这是系统自动增长的入口**：`DevelopmentManager::on_suggested_lot` 用当前空地原型作为 `based_on`，构造一个只含 `CBGestureIntent::Building(building_intent)` 的 `Plan`，走同一条推导/差分/施工管线（`economy/immigration_and_development/mod.rs:263-290`）；植被初始 spawn 也用 `implement_artificial_project` 注入一个 `NaturalGrowth` 手势（`environment/vegetation/mod.rs:255-265`）。
- `get_current_version_of(gesture_id, project_id)`（`:48-70`）：先逆序扫 `project.current_history()`（`undoable_history`），再回退到 `master_plan.gestures` 取最新版本——供 `set_intent` 按 id 取当前意图。

**手势编辑与预览**（`plan_manager/interaction/mod.rs:156-207`）：
- `start_new_gesture`：`set_ongoing_step(Plan::from_gestures(gesture))` 紧接着 `start_new_step()`——新手势立刻成为 undoable 历史的一步，`ongoing` 清空；随后每次 `set_intent(..., is_move_finished=false)`（拖动中）只替换 `ongoing` 并清空 redo 栈；`is_move_finished=true`（松手/提交）时 `start_new_step()` 把这次修改固化进 `undoable_history`。
- `undo/redo`：对 `Project` 操作，并 `invalidate(project_id)` 预览缓存。
- `get_all_plans(ui, known_master, known_projects)`（`:40-77`）：对 `master_plan` 用 `known_master` 做前缀 diff；对 `projects` 逐个调 `project.update_for(known_state)`（缺已知态就发 `ChangedCompletely`）；把客户端知道但服务端已没有的 `ProjectID` 合成 `ProjectUpdate::Removed`；一次调用 `ui.on_plans_update(...)`。
- `get_project_preview_update(ui, project_id, known_result)`（`:79-98`）：`try_ensure_preview`（`:100-154`）——没有缓存时用 `project.apply_to_with_ongoing(&master_plan)` 得 `preview_history`，`Logic::calculate_result(&preview_history)` 得 `preview_result`，`master_result.actions_to(preview_result).0` 得 `actions`，存进 `ui_state.previews[project_id]`；然后 `ui.on_project_preview_update(project_id, plan_history.clone(), result.update_for(known_result), new_actions.clone(), world)`。注意：**`effective_history` 与 `new_actions` 是全量发送**，只有 `result_update` 是差分（见 §5.4）。

### 2.4 分阶段施工（Construction）与提交屏障

`cb_planning/src/construction/mod.rs:47-160` 的 `Construction<PK>` 是真正的「施工队」：

| 字段 | 类型 | 语义 |
|---|---|---|
| `constructed` | `CHashMap<PrototypeID, CVec<ConstructableID<PK>>>` | 已建成的原型 → 其派生的可施工 Actor 集合（Morph/Destruct 用） |
| `pending_constructables` | `CVec<ConstructableID<PK>>` | 正在施工、尚未 `action_done` 的 Actor（完成屏障） |
| `queued_action_groups` | `ActionGroups` | 排队中的动作组（`Vec<IndependentActions>`） |
| `new_prototypes` | `CHashMap<PrototypeID, Prototype<PK>>` | 本轮要施工/变形的原型数据 |

执行流程：
- `implement(actions, new_prototypes)`：把 `actions.0` 的组追加进 `queued_action_groups.0`；把 `new_prototypes` 逐个插入 `new_prototypes` 表（`:120-133`）。
- `Temporal::tick`（`:136-160`）：**只有 `pending_constructables.is_empty()` 时才从队首 `remove(0)` 取一组动作执行**；否则每 tick 打一条 debug 日志 “Construction pending: N - queued groups: M”。`remove(0)` 是 O(n) 移位，组数很少可忽略。
- `start_action`（`:75-118`）：
  - `Construct(id)`：`new_prototypes.remove(id)` → `prototype.construct(self.id, world)`（`PrototypeKind::construct` 返回 `CVec<ConstructableID<PK>>`，`cb_simulation/src/planning/mod.rs:50-66`）→ 记入 `constructed[id] = ids` → 全部追加到 `pending_constructables`。
  - `Morph(old, new)`：取 `constructed.remove(old)` 的 ids → 取 `new_prototypes.remove(new)` → 对每个 id 调 `id.morph(new_prototype.clone(), self.id, world)` → 把同一批 ids 重新记到 `constructed[new]`。
  - `Destruct(id)`：取 `constructed.remove(id)` → 对每个 id 调 `id.destruct(self.id, world)`。
- `action_done(id)`（`:70-73`）：从 `pending_constructables` 中 `retain` 掉该 id。**每个可施工 Actor 必须自己回报 `action_done`**——`Lane::spawn_and_connect` 在生成后立即 `report_to.action_done(id.into(), world)`（`transport/construction/mod.rs:154`），`LotPrototype::construct` 在 spawn 后立即回报（`land_use/construction/mod.rs:24`），`PlantPrototype::construct` 同（`environment/vegetation/mod.rs:50`），`Building::finally_destroy` 在真正销毁时回报（`land_use/buildings/mod.rs:159-168`）。
- 领域实现里的「延迟完成」：
  - `Lane::destruct` → `unbuild`：遍历所有 `direct_lane_partner` 唯一 id 与 `direct_switch_partner` 唯一 id，逐个 `disconnect(self.id)` 并累计 `disconnects_remaining: u8`；若无邻居则立即 `finalize`（`report_to.action_done`、结束车上 Trip 为 `LaneUnbuilt`、通知 `on_unbuild` 让挂接建筑失效），否则设 `unbuilding_for = Some(report_to)` 并返回 `Fate::Live`（`transport/construction/mod.rs:87-90, 390-464`）。对端 `disconnect` 返回前会再 `other_id.on_confirm_disconnect(world)`（`:344-365, 432-445`）；每收到一个确认 `disconnects_remaining -= 1`，归零时 `finalize` 并返回 `Fate::Die`。**注意：`Lane::destruct` 丢弃了 `unbuild` 返回的 `Fate::Die`**（`:88-89` 写死 `Fate::Live`），所以「没有任何邻居、`disconnects_remaining == 0`」那条路径上车道 Actor 不会被销毁（`kay` 只在 handler 返回 `Fate::Die` 时回收），会在后台继续收 tick——静态代码可见的泄漏点（`[推断]`：需 kay 运行时确认 `Fate` 语义）。
  - `Building::destruct`（`land_use/buildings/mod.rs:192-204`）：置 `being_destroyed_for`；若当前无住户则 `finally_destroy`（渲染删除、从车道 `remove_attachee`、`action_done`、返回 `Fate::Die`）；否则对每个住户调 `household.destroy(world)` 并返回 `Fate::Live`；之后任一住户 `remove_household` 时若 `being_destroyed_for.is_some() && all_households().is_empty()` 则触发 `finally_destroy`（`:135-150`）。这样「拆楼」要等所有家庭迁出/销毁完成才向施工队确认，保证住户状态清理干净——但**没有超时**：任意住户卡死就会让整个 `Construction` 停在当前组。
  - `Building::morph`（`:175-190`）：只接受 `Lot` 原型，更新 `lot` 后 `rendering::on_destroy` + `on_add` 并回报 `action_done`。
  - `Lane::morph` / `SwitchLane::morph`（`transport/construction/mod.rs:79-86, 93-101`）：**空操作**，只 `action_done`（几何/配时变化通过「ID 改变 → Destruct+Construct」处理，几乎不走 Morph）。
  - `VacantLot::morph`（`land_use/vacant_lots/mod.rs:342-349`）：`unreachable!()`——因为 `LotPrototype::morphable_from` 要求两边都非 Vacant，所以不会触发；一旦有人改条件会直接 panic。

**morph 判定与预览的一个不一致**：`ActionGroups::corresponding_action(prototype_id)`（`cb_planning/src/lib.rs:710-743`）对 `Morph(_, new_id)` 用 **new_id** 匹配。但客户端预览里，`prototypes_to_drop` 携带的是**旧原型 id**（被替换掉的），对旧 id 查不到 `Morph` 动作（只查到 `Destruct`）；而新原型的 `corresponding_action(new_id)` 会命中 `Morph` 动作但 `action.is_construct()` 为 false。结果：**客户端预览对 Morph 原型既不删旧网格也不建新网格**（`cb_browser_ui/src/planning_browser/mod.rs:391-439, 441-511`）。

**施工完成屏障的副作用**：`Construction` 每 tick 都会向 `Logger` actor 发 debug 消息「Construction pending: …」，若某个建筑拆到一半（等住户）会持续刷日志；日志 actor 是持久化的且无界增长（见 §7）。

### 2.5 增量重建：只在「推导结果 vs 客户端已知」与「动作生成」两层

把「增量重建」拆开看：
- **推导层**：无增量，永远全量 `calculate_result(history)`（§2.2）。
- **结果差分层**：`PrototypesSpatialGrid::difference`（100m 格子 + 内容哈希剪枝）→ 管理员得到 `only_in_self/only_in_other`；`actions_to` 进一步做 O(n·m) 的 morph 匹配。
- **客户端同步层**：`PlanResult::as_known_state()` = `KnownPlanResultState { known_prototype_ids: self.grid.clone() }`（`cb_planning/src/lib.rs:570-574`）——**注意是整张网格 clone 后每帧上传**；服务端 `update_for(&known_state)` 用 `self.grid.difference(&known_state.known_prototype_ids)` 算出 `prototypes_to_drop`（only_in_other）与 `new_prototypes`（only_in_self，从 `self.prototypes` 取 clone）（`:576-608`）。`apply_update` 则逐条移除/加入网格与映射（`:594-608`）。
- **计划历史层**：`KnownHistoryState { known_steps: CVec<StepID> }`，`PlanHistory::update_for` 用 `zip(...).take_while(|(a,b)| a==b).count()` 求公共前缀长度 `first_different_index`，`steps_to_drop = known_steps[first..]`，`steps_to_add = self.steps[first..]`，`gestures_to_add = 版本步落在 self.steps[first..] 的所有手势`（`:146-181`）。`apply_update` 反着做（`:183-207`）。前缀模型使 undo/redo 天然可 diff，但也要求 `steps` 是稳定有序列表——而 `and_then` 的实现把 `history.steps.push(plan.step_id)` 放在内层手势循环里（`:94-101`），一个 `Plan` 含 N 个手势就会把同一个 `step_id` 推 N 次；`Plan::new()` 的空计划则不推。当前 UI 每个手势一个 Plan 所以 1:1，但语义上是 bug（`[推断]`：多手势 Plan 时 `steps` 出现重复项，前缀比较仍能工作，只是 `steps` 膨胀）。
- **Project 更新**：`Project::update_for`（`:298-317`）返回 `ProjectUpdate::{None, ChangedOngoing(Plan), ChangedCompletely(Project)}`。首分支判断 `known_first_redoable.is_none() && known_ongoing.is_none() && known_first_redoable.is_none()`——**重复检查了 `known_first_redoable`，漏掉 `known_last_undoable`**（copy-paste bug）；由于 `as_known_state()` 总把 `known_ongoing` 置为 `COption(Some(...))`，首分支实际只对 `KnownProjectState::default()` 生效，而那种情况在 `get_all_plans` 里早已走 `unwrap_or_else(ChangedCompletely)`，所以是死分支。实际生效的是「undoable 栈顶与 redoable 栈底一致 → 只比 ongoing，决定 `None` 或 `ChangedOngoing`；否则 `ChangedCompletely`」。

---

## 3. kay Actor 运行时：代码生成、消息循环与时间系统

外部 `kay 0.5.1` 本体不在仓库，但每个 crate 的 `build.rs` 在编译前调用 `kay_codegen::scan_and_generate("src")`（`cb_simulation/build.rs:1-5` 等 5 个 crate），把协议胶水写进各模块的 `kay_auto.rs`（全仓 44 个、6,378 行，占 `kay_auto` 之外的 Rust 手写 15,626 行的 29%）。**知道生成代码长什么样，就能反推几乎所有运行时语义**。以下全部基于生成代码 + 调用侧事实。

### 3.1 一个 Actor/一个 Trait 被展开成什么

以 `cb_time/src/actors/kay_auto.rs`（236 行，完整读完）为例，文件按「每个 Trait 一段、每个 Actor 一段」排列：

- **TypedID 包装**：`#[derive(Serialize, Deserialize)] #[serde(transparent)] pub struct TimeID { _raw_id: RawID }`（`:152-155`），实现 `Copy/Clone/Debug/Hash/PartialEq/Eq/TypedID`（`:157-186`）。`RawID` 的字符串形态在 `cb_browser_ui/src/Utils.ts` 的 `fmtId` 里可读：`type_instance.version@machine`——即一个 ID 由「类型号（u16）+ 实例序号 + 版本 + 机器号」构成，**版本位用于在跨节点/重用时区分同一槽位的新旧实例**（`[推断]`：`worker` 侧根据版本判断消息是否已过期；仓库内无 kay 源码可证）。
- **Trait 注册（静态多态路由）**：`TemporalID` 的 `register_trait` 调 `system.register_trait::<TemporalRepresentative>()` 与 `system.register_trait_message::<MSG_Temporal_tick>()`（`:57-60`）；`register_implementor::<Act: Actor + Temporal>` 调 `system.register_implementor::<Act, TemporalRepresentative>()` 并 `system.add_handler::<Act, _, _>(|&MSG_Temporal_tick(dt, current_instant), instance, world| { instance.tick(dt, current_instant, world); Fate::Live }, false)`（`:62-69`）。**handler 的返回类型就是 `Fate`**：返回 `Fate::Die` 时 kay 回收该实例槽位（`cb_planning/src/construction/kay_auto.rs:75-79` 的 `constructable_destruct` 原样把 `instance.destruct(report_to, world)` 的 `Fate` 透传给 kay；`Time::progress` 闭包则写死 `Fate::Live`，`:225-229`）。最后一个 bool 参数语义未在仓库内说明，`[推断]`为「是否允许在持久化/重放调度中丢弃」或「是否 low-priority」，全仓生成代码里均为 `false`。
- **Trait 消息**：`MSG_Temporal_tick(pub f32, pub Instant)` 派生 `Compact, Clone`（`:72-73`）——**消息体必须实现 `compact::Compact`**，才能被放进 kay 的紧凑消息队列/持久化存储。这也解释了为什么 `Instant`、`Ticks`、`OrderedFloat`、`P2`、`Area` 等基础类型都实现了 `Compact`。
- **Actor 声明**：`impl Actor for Time` 只要求 `fn id(&self) -> Self::ID` 与 `unsafe fn set_id(&mut self, id: RawID)`（`:141-150`）。`Actor` trait 在 `kay` 里另有默认方法（`id_as`、`as_raw` 等），仓库里手写代码常用 `self.id_as()` / `id.into()` 转成其他 TypedID。
- **发送方法**：`TimeID::progress(self, world)` 是 `world.send(self.as_raw(), MSG_Time_progress())`（`:196-198`）；`TimeID::spawn(world)` 是 `let id = TimeID::from_raw(world.allocate_instance_id::<Time>()); let swarm = world.local_broadcast::<Time>(); world.send(swarm, MSG_Time_spawn(id,)); id`（`:189-194`）——**spawn 也是一条普通消息**：先分配 ID，再向本节点的同类型实例广播 `spawn`，由已注册 spawner 的 swarmer 创建实例。注意它用的是 `local_broadcast::<Time>()`（本节点所有机器上的 Time 实例）而不是 `local_first`。
- **`auto_setup`**：每个模块一个 `pub fn auto_setup(system)`，把 trait 与 spawner/handler 全部注册（`:213-236`）；模块自己的 `setup(system)` 再调 `auto_setup`（`cb_time/src/actors/mod.rs:70-74`）。**`Time` 没有任何 `Temporal` 实现**；`Temporal` 的注册只在各模块 `setup` 时进行。
- **泛型 Trait**：`ConstructableID<PK>` 带 `PhantomData<Box<(PK)>>`（`cb_planning/src/construction/kay_auto.rs:8-11`），消息 `MSG_Constructable_morph<PK>(pub Prototype<PK>, pub ConstructionID<PK>)`（`:83-86`）——kay_codegen 支持泛型 trait，但要求类型参数可序列化/Compact，且消息类型名带 `::<PK>` 后缀。

**四类发送原语**（手写代码里的实际使用次数，已用 `grep --exclude=kay_auto.rs` 复核）：`global_broadcast(` 29 次、`global_first(` 18 次、`local_first(` 18 次、`local_broadcast(` 1 次（`cb_browser_ui/src/lib.rs:124` 的 `FrameListenerID::local_broadcast(world).on_frame(world)`）。生成代码内部另用 `world.local_broadcast::<T>()` 做 `spawn`。四者含义：
- `global_broadcast::<T>()`：向**所有节点**上所有类型 `T` 的实例发；典型是 `TemporalID::global_broadcast(world).tick(...)`（`cb_time/src/actors/mod.rs:37-41`）、`LaneID::global_broadcast(world).connect(...)`（`cb_simulation/src/transport/construction/mod.rs:153`）。
- `global_first::<T>()`：向所有节点上类型 `T` 的**第一个**实例发（单例模式）；`ConstructionID::<PK>::global_first(world).implement(...)`（`cb_planning/src/plan_manager/mod.rs:91`）、`TimeID::global_first(world)`（`cb_server/main.rs:70`）。
- `local_first::<T>()`：本节点第一个实例；`TripCreatorID::local_first(world).add_lane_for_trip(...)`（`cb_simulation/src/transport/pathfinding/trip/mod.rs:246`）、`TimeID::local_first(world).wake_up_in(...)`（`cb_simulation/src/land_use/buildings/mod.rs:225`）。
- `local_broadcast::<T>()`：本节点所有实例；用于 `FrameListener` 每帧通知（`cb_browser_ui/src/lib.rs:124`）。

`[推断]`：`first` 类目标之所以能唯一定位，是因为单例通过 `spawn` 一次性出现且 ID 可推断（`worker` 用「类型 + instance 0」查表）；仓库内没有任何代码用「查找并保存单例 ID」的方式管理单例，全部靠 `global_first/local_first` 直接寻址，这是 kay 的原生约定。

### 3.2 节点拓扑与主循环

**服务端（节点 0）**：`cb_server/main.rs:51-61` 构造 `ActorSystem::new_mmap_persisted(Networking::new(0, vec![network_config.bind_sim, "ws-client"], batch_msg_bytes, ok_turn_dist, skip_ratio), &city_folder, Tuning::default())`。其中 `vec![bind_sim, "ws-client"]` 是「本地 worker 监听地址 + 远程客户端角色名」；`setup_common(&mut system)` 注册所有模拟模块（`cb_simulation/src/lib.rs` 里的各 `setup`），`system.networking_connect()` 启动网络，然后：

```
if savegame_exists { TimeID::global_first(world) } else { spawn_for_server(world) }
loop {
    frame_counter.start_frame();
    system.process_all_messages();                  // ① 处理上一轮遗留消息
    if skip_turns == 0 {
        time.progress(world);                       // ② 推进 speed 个模拟 tick
        system.process_all_messages();              // ③ 消化模拟 tick 产生的全部消息
    }
    system.networking_send_and_receive();           // ④ 收发网络消息（含把本地消息发给 worker/客户端）
    system.process_all_messages();                  // ⑤ 执行网络消息的 handler
    if skip_turns > 0 { skip_turns -= 1 } else {
        if let Some(should_skip) = system.networking_finish_turn() {
            skip_turns = should_skip.min(100);      // ⑥ 客户端落后太多 → 跳过后续若干模拟步
        }
    }
    frame_counter.sleep_if_faster_than(120);        // ⑦ 服务器 120fps 上限
}
```
（`cb_server/main.rs:79-107`）

这是一个**锁步回合（lockstep turn）**模型：服务器每帧是一个「网络回合」，模拟步 `time.progress` 只在 `skip_turns == 0` 时执行；`networking_finish_turn()` 返回「应跳过的回合数」（`skip_turns.min(100)` 限幅，`main.rs:100-103`）。`ok_turn_dist` 与 `skip_ratio`（local 2/10/30、skip 5，`cb_server/init.rs:89-105`）是服务器向客户端让步的阈值：当客户端落后超过 `ok_turn_dist` 时跳过 `skip_ratio` 个回合（即少发几步模拟广播，客户端随后补追）。`[推断]`：具体算法在 kay 内，仓库只可见这些参数与返回值的用法。

**客户端（节点 1，WASM）**：`cb_browser_ui/src/lib.rs:66-72` 用 `Networking::new(1, vec![format!("{}:{}", server_host, 9999), "ws-client"], 同三个参数, Tuning::default())`，参数通过 `window.cbNetworkSettings` 从 `index.html` 注入的 `CB_BATCH_MESSAGE_BYTES / CB_ACCEPTABLE_TURN_DISTANCE / CB_SKIP_TURNS_PER_TURN_AHEAD` 模板变量读取（`cb_server/browser_ui_server.rs:19-32`；`cb_browser_ui/index.html:53-60`）。之后依次 `setup_common` + `debug/planning_browser/transport_browser/time_browser/land_use_browser/households_browser/vegetation_browser` 的 `setup` 与 `spawn`，把 `system.get_actor_type_id_to_name_mapping()` 写进 `window.cbTypeIdMapping` 供开发者工具解码 ID（`cb_browser_ui/src/lib.rs:84-86`）。

**浏览器帧循环**（`lib.rs:114-159`）：`request_animation_frame` 驱动 `MainLoop::frame`：
1. `system.networking_send_and_receive()`（不先 `process_all_messages`，把上帧剩余消息与网络收包合并）
2. 若 `skip_turns == 0`：`process_all_messages()` → `FrameListenerID::local_broadcast(world).on_frame(world)`（所有 UI Actor 的每帧回调）→ `process_all_messages()` → 再收一次网络 → `process_all_messages()`。
3. `js!` 调用 `window.cbReactApp.boundSetState(...)` 把 `networkingTurns / queueLengths / messageStats` 注入 React 状态，再 `window.cbReactApp.onFrame()`。
4. `skip_turns == 0` 时 `reset_message_statistics()`。
5. `networking_finish_turn()` 计算下一帧是否跳步，`request_animation_frame` 递归。

**节点 1 上跑的其实是完整模拟逻辑**：`setup_common(&mut system)` 在浏览器里也注册了 `Lane`、`Construction`、`PlanManager` 等全部 Actor 的 handler，但客户端只 spawn 了 UI 侧 Actor（`planning_browser`、`transport_browser` 等）。所有模拟 Actor 的构造与状态都在服务端；客户端通过消息**镜像**它们（例如 `TransportBrowser` 通过 `set_lane`/`on_lane_spawned` 在本地建一个用于渲染的 `Lane` 实例，`cb_browser_ui/src/transport_browser/mod.rs:101-238`）。`[推断]`：kay 的「global_broadcast」按节点路由，服务端 `TemporalID::global_broadcast` 只命中服务端所有 `Temporal`（客户端没 spawn 车道/家庭），而 `ConstructionID::global_first` 也只命中服务端的那个 `Construction`。

### 3.3 时间系统：`Time::progress`、休眠调度与 `Ticks` 语义

`cb_time/src/actors/mod.rs:9-68` 是全部时间相关运行时，短到可以逐行讲清：

```rust
pub trait Temporal { fn tick(&mut self, dt: f32, current_instant: Instant, world: &mut World); }
pub trait Sleeper  { fn wake(&mut self, current_instant: Instant, world: &mut World); }
pub struct Time { id: TimeID, current_instant: Instant, sleepers: CVec<(Instant, SleeperID)>, speed: u16 }

pub fn progress(&mut self, world: &mut World) {
    for _ in 0..self.speed {
        TemporalID::global_broadcast(world).tick(1.0 / (TICKS_PER_SIM_SECOND as f32), self.current_instant, world);
        while self.sleepers.last().map(|&(end, _)| end < self.current_instant).unwrap_or(false) {
            let (_, sleeper) = self.sleepers.pop().unwrap();
            sleeper.wake(self.current_instant, world);
        }
        self.current_instant += Ticks(1);
    }
}

pub fn wake_up_in(&mut self, remaining_ticks: Ticks, sleeper_id: SleeperID, _: &mut World) {
    let wake_up_at = self.current_instant + remaining_ticks;
    let insert_idx = match self.sleepers.binary_search_by_key(&wake_up_at.iticks(), |&(t, _)| -(t.iticks())) {
        Ok(idx) | Err(idx) => idx,
    };
    self.sleepers.insert(insert_idx, (wake_up_at, sleeper_id));
}
```

要点与容易误读之处：

1. **`speed` 是「每帧跑几个 tick」，不是倍率**（`:36`）。`Time.spawn` 默认 `speed: 1`（`:31`）。速度滑块在 `cb_browser_ui/src/time_browser/Time.js:18-28`：`newSpeed = 2^(slider-1)`，slider 0 时暂停（0），1→1、2→2、3→4、4→8、5→16、6→32。`Time` 的 `speed` 是 `u16`，上限 32 不溢出。速度与真实时间**无任何绑定**（不是「1 模拟秒 = 1 现实秒」），帧率决定模拟相对真实时间的快慢。
2. **`sleepers` 的排序是「按 `-t` 升序」**，也就是 `t` 从大到小；`pop()`（取 `.last()`）取出的是 `t` 最小者。`binary_search_by_key(&wake_up_at.iticks(), |&(t, _)| -(t.iticks()))` 在 `-t` 升序数组中查找 `-wake_up_at` 的插入点，正确。`[推断]`：排序方向反写只是为了复用 `Vec` 的末尾 `pop`（避免 `remove(0)`）。
3. **严格的 `<` 与「多醒一个 tick」**（`:45`）：`end < current_instant` 才唤醒，且每轮循环先广播 tick、再检查 sleepers、最后 `current_instant += 1`。设注册时 `current_instant = t0`，`wake_up_at = t0 + k`：k=0 时本轮检查 `t0 < t0` 为假，`cur` 变 `t0+1`，下一轮检查 `t0 < t0+1` 为真，于 `current_instant = t0+1` 时 `wake`；k=1 时第一轮 `t0+1 < t0` 假、第二轮 `t0+1 < t0+1` 假（`cur` 变 `t0+2`）、第三轮 `t0+1 < t0+2` 真，于 `t0+2` 时 `wake`。因此 **`wake_up_in(Ticks(k))` 精确地在 k+1 个 tick 之后、`current_instant = t0+k+1` 时唤醒**；`Ticks(0)` 表示「下一个 tick 醒来」而非「本 tick 醒来」。全仓共有 9 处 `wake_up_in(Ticks(0), ...)`：8 种 household 的 `spawn` 各一处（如 `household_kinds/family/mod.rs:34`，用于把「出生即开始决策」推迟一个 tick，让构造消息先处理完）以及 `economy/households/mod.rs:741`（`on_tick` 内满足周期相位时自我重排）。
4. **唤醒消息在同一次 `progress()` 内投递**，而 `process_all_messages()` 在 `progress` 之后才执行（`cb_server/main.rs:90-91`），所以本 tick 唤醒的 sleeper 的 `wake` handler 以及它产生的后续消息都在 `process_all_messages` 中按队列顺序处理；`speed > 1` 时，多个 tick 的唤醒事件被**按 tick 顺序**塞进同一批消息，但它们的 handler 要到循环结束后才跑——也就是说 tick 的「时间顺序」只体现在事件生成次序上，状态更新滞后于 tick 广播。这是理解 `wake_up_in` 调度的关键（`[归纳]` 自 `main.rs:89-92` 与 `Time::progress` 的调用结构）。
5. **`TaskEndScheduler`**（`cb_simulation/src/economy/households/tasks/mod.rs:37-89`）不是用 `Time.wake_up_in`，而是自建一个 `task_ends: CVec<(Instant, HouseholdID, MemberIdx)>` + `impl Temporal`（`:74-89`）：`schedule` 以 `-(end.iticks())` 为键 `binary_search_by_key` + `insert` 维持「结束时间降序（末尾最早）」（`:51-65`）；`tick` 循环 `while task_ends.last().map(|&(end,..)| end < current_instant)` 弹出并调用 `household.task_succeeded(member, world)`（`:75-88`）；`deschedule` 用 `retain` 按 `(household, member)` 线性删除（`:67-71`）。`Household` 在 `economy/households/mod.rs:689` 的 `TaskEndSchedulerID::local_first(world).schedule(...)` 登记、`:120` 的 `deschedule(...)` 取消。`[推断]`：它之所以不用 `Time.sleepers`，是因为需要按 `(household, member)` 反查与取消，而 `Sleeper` 无取消接口、`Time.sleepers` 里已取消的 sleeper 不会移除（全仓没有 `Time::cancel`）。注意 `TaskEndScheduler::tick` 的 `while` 同样受 `end < current_instant` 严格小于约束，且它先于/晚于 `Time::progress` 的广播由消息队列顺序决定，`task_succeeded` 的实际执行时间与 `Time.sleepers` 的 `wake` 一样被推迟到 `process_all_messages`。
6. **`Instant` 与 `Duration` 的单位**：`units.rs:1-2`：`TICKS_PER_SIM_SECOND = 3`，`TICKS_PER_SIM_MINUTE = 180`；`Duration(pub u32)` 以**模拟秒**为单位（`Duration::from_minutes(10).0 = 600`），`Into<Ticks>` 时乘 3（`:7-11`）；`Instant(u32)` 以 **tick** 为单位（`:60-75`）。`Building::Attachee` 在车道断开后调用 `wake_up_in(Ticks::from(Duration::from_minutes(10)), ...)`（`land_use/buildings/mod.rs:225-229`）即 1800 tick 后重试连接。
7. **`Time` 是唯一「驱动源」**：`TemporalID::global_broadcast(world).tick(dt, current_instant, world)` 的接收者（`impl Temporal for` 全仓 grep 结果）共 13 类：每一条 `Lane`（`microtraffic/mod.rs:248`）、每一条 `SwitchLane`（`microtraffic/mod.rs:531`）、`Construction<CBPrototypeKind>`（`cb_planning/src/construction/mod.rs:136`）、`TaskEndScheduler`（`tasks/mod.rs:74`）、8 种 household（`Bakery/CowFarm/Family/GrainFarm/GroceryShop/Mill/NeighboringTownTrade/VegetableFarm`，见各 `household_kinds/*/mod.rs` 的 `impl Temporal for` 行）以及 `ConfigFileWatcher<CD>`（`cb_util/src/config_manager/mod.rs:116`，仅 `server` feature 编译时注册）。每个实现者在 handler 返回 `Fate::Live` 前完成本 tick 更新。**整个模拟没有异步任务、没有计时器线程、没有 `async/await`**——所有周期行为只由「`Temporal` 广播」与「`Sleeper` 唤醒」两种机制表达；另有 12 个 `Sleeper` 实现者（8 种 household、`ImmigrationManager`、`DevelopmentManager`、`Building`、`TripCreator`）。

`cb_simulation/src/lib.rs:33-58` 的装配顺序决定了 handler 注册与 spawn 次序（`setup_common` 按数组顺序执行 `cb_time::actors::setup` → `cb_util::log::setup` → `cb_planning::plan_manager::setup::<CBPlanningLogic>` → `cb_planning::construction::setup::<CBPrototypeKind>` → `transport::setup` → `economy::setup` → `land_use::setup` → `environment::setup`；**注意 `cb_util::config_manager::setup` 不在此列**，它由 `land_use::buildings::architecture::setup` 单独注册与 spawn（`cb_simulation/src/land_use/buildings/architecture/mod.rs:536-550`，`ConfigManager<ArchitectureRule>` 与 `ConfigFileWatcher<ArchitectureRule>`）；`async_counter` 只是 `Household` 内部用的计数小工具，不注册 actor（`cb_util/src/lib.rs:19` 仅导出模块）。`spawn_for_server(world)`（`:48-58`）依次：`cb_util::log::spawn` → `cb_time::actors::spawn`（返回 `TimeID`）→ `plan_manager::spawn` → `construction::spawn` → `land_use::spawn` → `transport::spawn(world, time)` → `economy::spawn(world, time, plan_manager)` → `environment::vegetation::spawn(world, plan_manager)`，最后把 `time` 返回给 `main` 用于 `time.progress`。客户端不调用 `spawn_for_server`，只 spawn UI Actor（`cb_browser_ui/src/lib.rs:90-96`）。

### 3.4 单线程约束与 `static mut`

- **整个 `ActorSystem` 跑在哪条线程**：`cb_server/init.rs:121-135` 的 `ensure_crossplatform_proper_thread` 在 Windows 上专门起一个 `stack_size(32 * 1024 * 1024)` 的线程跑 `main` 闭包（32MB 栈，注释解释是 Windows 默认 1MB 栈不够深——大量泛型/递归消息处理与 `descartes` 的栈上几何计算）；Linux/macOS 直接在 main 线程跑。浏览器主线程没有 `std::thread` 可用（WASM 单线程），一切靠 `request_animation_frame` 驱动。
- **`cb_browser_ui/src/lib.rs:37-38`** 的 `static mut SYSTEM: *mut ActorSystem = 0 as *mut ActorSystem;`：因为 `MainLoop::frame` 被 `request_animation_frame` 的 `'static` 闭包递归调用，需要一个全局可变指针；`start()` 里 `unsafe { SYSTEM = Box::into_raw(Box::new(system)) }`（`:104`），`frame` 里 `unsafe { &mut *SYSTEM }`（`:116`）。注释 `// TODO: not thread safe for now`。**没有锁、没有生命周期保证**——一旦 `frame` 可重入（JS 异常重入、stdweb 回调中再触发）就是 UB。
- **其他 `static mut`**：`cb_simulation/src/environment/vegetation/mod.rs:103` 的 `static mut OCC_VEG_CELLS`（全局植被占用格位图，只算一次，见 §7）；`cb_simulation/src/transport/construction/mod.rs:131-132, 416-420` 的 `MEMOIZED_BANDS_OUTLINES`（填充代码被注释掉，但 `unbuild` 里的 `unsafe` 访问仍在——见 §7）。
- **单线程的含义不是「没有并发」，而是「协作式单线程队列」**：`world.send(...)` 不直接调用目标 handler，而是把 `(target_raw_id, compact 编码后的消息)` 推入当前节点的消息队列；`system.process_all_messages()` 排空队列、分派到 `add_handler` 注册的闭包。因此一条广播要等当前 handler 返回后才会被处理；`[推断]`：同一帧内网络消息（来自客户端）与模拟消息的相对顺序由 `networking_send_and_receive` 与 `process_all_messages` 的调用位置决定（服务端 `main.rs:87-95` 的三次 `process_all_messages` 把「网络收包 → 模拟 tick → 结果同步」分成了三个批）。
- **持久化与线程安全无关**：`new_mmap_persisted` 把状态放在 mmap 文件里，UI 线程（浏览器）通过 WebSocket 连到服务端，不存在共享内存并发。

### 3.5 网络/回合参数与「调试用」开关

`cb_server/init.rs:28-36` 的 `NetworkConfig` 有 6 个字段（mode、serve_host_port、bind_sim、batch_msg_bytes、ok_turn_dist、skip_ratio）；CLI 解析在 `:38-119`。几个对移植有参考价值的细节：
- `batch-msg-bytes` 默认 500,000（`:82-87`）：kay 在发送前把队列里的消息按字节批量打包（`[推断]`：超过阈值就 flush）。
- `ok-turn-dist` 按模式给 2/10/30（`:89-98`）；`skip-ratio` 默认 5（`:100-105`）。
- 服务器 `framecounter.sleep_if_faster_than(120)`（`:221-227`）把模拟帧率封顶 120fps；`FrameCounter.elapsed_ms_collected`（`:195-219`）每次 `start_frame` 压入耗时、超过 10 条就 `remove(0)`——**但全仓没有任何代码读取它**（只有 push 与 truncate），是未完成的帧耗时统计。
- `set_error_hook`（`:142-193`）：panic 时把 message/location/backtrace 写入 `%TEMP%/cb_last_error.txt` 并打印「THIS CRASH PROBABLY CORRUPTED YOUR SAVEGAME :(」；与此同时 `main.rs:74-77` 打印「You can stop this process at any point and the savegame should be fine」——两处文案对 mmap 持久化的崩溃安全性给出相反承诺，实际取决于 mmap 是否 `MS_ASYNC`/原子写（`[推断]`：无 fsync/事务日志，崩溃时文件可能处于半更新状态，应以 panic 提示为准）。
- `browser_ui_server.rs:4-6` 用 `RustEmbed` 把 `cb_browser_ui/dist/` 打包进服务端二进制；`/` 返回注入 3 个网络参数与 `CB_VERSION` 的 `index.html`，其它路径按扩展名返回静态资源，`.wasm` 固定 `application/wasm`。

---

## 4. landmark 分布式路由与 Trip 生命周期 Actor

### 4.1 设计：用「地标 + 跳数」代替全局最短路径表

`cb_simulation/src/transport/pathfinding/mod.rs` 是一套**基于地标的距离向量路由**（类似 OSPF 的分级/landmark routing），目标是用每条车道一个很小的 `routes` 表，换取路网拓扑变化时的局部收敛：

- 每条 `Lane`（实现 `Link`）有 `PathfindingCore { location: Option<Location>, hops_from_landmark: u8, learned_landmark_from: Option<LinkID>, routes: CHashMap<Location, StoredRoutingEntry>, routes_changed: bool, tell_to_forget_next_tick: CVec<Location>, query_routes_next_tick: bool, routing_timeout: u16, attachees: CVec<AttacheeID> }`（`:273-284`）。
- `Location { landmark: LinkID, link: LinkID }`（`:286-290`）；`is_landmark()` 即 `landmark == link`（`:319-321`）。**目的地的最小单位是「车道」**，地标本身也是车道。
- `StoredRoutingEntry { outgoing_idx: u8, distance: f32, distance_hops: u8, learned_from: LinkID }`（`:336-342`）——每条路由只存「下一跳在本车道 `connectivity.interactions` 里的下标、累计距离、跳数、从哪来」。
- 常量（`:350-352`）：`IDEAL_LANDMARK_RADIUS = 3`、`MIN_LANDMARK_INCOMING = 3`、`ROUTING_TIMEOUT_AFTER_CHANGE = 15`。车道变更代价 `LANE_CHANGE_COST_LEFT = 5.0`、`LANE_CHANGE_COST_RIGHT = 3.0`（`road_pathfinding/mod.rs:136-137`）。

**车道自身的图边**（`road_pathfinding/mod.rs:48-90`）：
- `successors()`：`Interaction::Switch { to, is_left }` → `connection_cost = if is_left { 5.0 } else { 3.0 }`；`Interaction::Next { next }` → `connection_cost = self.construction.length`（整条车道的长度）。注意 `self_as_route()` 给自身距离也是 `self.construction.length`（`:18-32`）。
- `predecessors()`：`Switch` 反向代价（`is_left` 时 3.0，否则 5.0）；`Previous { previous }` → `connection_cost = self.construction.length`。
- `can_be_landmark()`：`!on_intersection`（`:34-36`）——路口内的连接车道不能当地标。
- `self_as_route()`：路口内车道返回 `None`（`:18-21`）；普通车道返回「自己的 Location → `{distance: length, distance_hops: 0}`」（`:22-30`）。**这使地标也是可达目的地**（`Location::landmark(id)`）。

**地标选举与加入**（`pathfinding/mod.rs:37-65, 190-241`）：
- 在 `pathfinding_tick` 中，若本车道已有 `location = Some(location)`，就把「`Location { landmark: location.landmark, link: successor }`」以 `hops_from_landmark + 1` 推给每个后继 `successor.join_landmark(self.id_as(), ...)`（`:37-52`）。
- 若本车道**尚无 location** 且 `can_be_landmark()` 且 `predecessors().len() >= MIN_LANDMARK_INCOMING(3)`：把自己设为地标（`location = Some(Location::landmark(self))`, `hops_from_landmark = 0`, `learned_landmark_from = Some(self)`），并设 `routing_timeout = 15`（`:53-65`）。
- `join_landmark`（`:190-241`）：决定是否接受新地标归属：
  - 自己还不是任何地标成员（`location` 为 None）→ 接受（`:215`）。
  - 自己已是**地标**：只有当 `hops_from_landmark < 3` 且「`join_as.landmark.instance_id < self.id.instance_id`」时才切换（`:202-205`）——即**同级地标冲突时保留 instance_id 较小者**，且地标只被 3 跳内的其它地标吸收（防止地标链无限套娃）。
  - 自己已是**普通成员**：当 `hops_from_landmark < self.hops_from_landmark` 或「`learned_landmark_from == Some(from)`」（同一上游传来更新后的地标信息）时接受（`:206-213`）。
  - 接受时：先通知所有 `attachees`（挂在车道上的 `Building`）`location_changed(old_location, Some(join_as))`；再清空 `routes`、置 `routes_changed = true`、`query_routes_next_tick = true`、`routing_timeout = 15`，并把「旧 routes 的 key + 旧 location」收集为 `tell_to_forget_next_tick` 让后继撤销（`:216-239`）。
- `on_connect()`（`Link` 默认方法，`:27-29`）：`routing_timeout = 15`，即新建/新接到邻居后延迟 15 个 `pathfinding_tick` 才重新参与路由传播。`on_disconnect()`（`:31-35`）：清空 `routes`、`routes_changed = true`、`query_routes_next_tick = true`。`ROUTING_TIMEOUT_AFTER_CHANGE` 的作用是**把一次施工产生的一批连接变化合并，等 15 个寻路相位（每相位 10 tick，即 150 tick = 50 模拟秒）后再统一重算**，避免拓扑抖动期间的路由震荡；代价是新建道路后最长 50 模拟秒才开始学路由（[推断]：15 个 `pathfinding_tick` × 10 tick/相位 = 150 tick；实际到下一个 `ticks % 10 == instance_id % 10` 才减 1，所以是 150~160 tick）。

**路由消息传播**（`:67-188`）：
- 在 `pathfinding_tick` 里：`routing_timeout` 先自减；归零后：
  - 若 `query_routes_next_tick`：对每个 successor 调 `successor.link.query_routes(self.id_as(), successor.connection_cost, world)`，并清标志（`:70-77`）。
  - 若 `tell_to_forget_next_tick` 非空：对每个 predecessor 调 `predecessor.link.forget_routes(list.clone(), self.id_as(), world)`，并清空（`:79-88`）。
  - 若 `routes_changed`：对每个 predecessor 调 `self.query_routes(predecessor.link, predecessor.connection_cost, world)` 并清标志（`:90-95`）。——即「**谁变了，谁向所有前驱推送**」。
- `query_routes(requester, connection_cost)`（`:99-118`）：把 `self.routes` 的每一项加上 `connection_cost` 与 1 跳，再链上 `self.self_as_route()`，合成 `CDict<Location, CommunicatedRoutingEntry>`，调 `requester.on_routes(...)`。
- `on_routes(new_routes, from)`（`:120-171`）：先 `map_connected_link_to_idx(from)`（在 `interactions` 里找 `indirect_lane_partner() == from`，`road_pathfinding/mod.rs:38-46`）得到 `from_connection_idx`；若找不到打 debug 日志（并发消息乱序时可能出现「还没连上就收到路由」）。对每条路由只接受满足以下条件之一的目的地：
  1. `destination.is_landmark()`（地标本身）；或
  2. `new_distance_hops <= IDEAL_LANDMARK_RADIUS (3)`（3 跳内）；或
  3. 自己已有 location 且与目的地**同一地标**（`self.location.landmark == destination.landmark`）。
  满足且「新距离 < 已有距离」或「尚无」时插入 `StoredRoutingEntry { distance, distance_hops, outgoing_idx: from_connection_idx as u8, learned_from: from }` 并置 `routes_changed = true`。**`outgoing_idx` 是 `u8`**，即一条车道的 `interactions` 上限 255（实际远小于此）。
- `forget_routes(forget, from)`（`:173-188`）：只删除 `routing_info.learned_from == from` 的条目，并对每个删除项调用 `self.after_route_forgotten(destination, world)`；把实际删掉的集合记为 `tell_to_forget_next_tick` 继续向上游传。**这是带毒性/来源检查的撤销**：只有「从这条边学来的」才撤，避免把别的路径学到的同目的路由误删。
- `get_distance_to(destination, requester)`（`:243-256`）：先查 `routes.get(destination)`，查不到再查 `routes.get(destination.landmark_destination())`（即地标本身），把 `Option<f32>` 回给 `DistanceRequester::on_distance`。

**`after_route_forgotten` 在 Lane 上的副作用**（`road_pathfinding/mod.rs:92-115`）：遍历本车道上的车，凡目的地与该被遗忘路由匹配（地标匹配 `car.destination.landmark == forgotten_route.landmark`，非地标精确匹配）就把它 `trip.finish(TripResult { location_now: Some(self), fate: RouteForgotten })` 并从 `cars` 移除。**这解释了「拆路或拓扑变化时路上的车会怎样」**：目的地变成不可达 → 路由撤销传播到车道 → 正开往它的车被就地判失败；在出发前就查不到路由的车则根本不会 spawn（见 §4.2）。

**这套 landmark 路由的工程评价**：
- 优点：每条车道的 `routes` 只保留「地标 + 3 跳内的局部地点 + 本地标范围」，消息大小与路网规模弱相关；拓扑变化按 `on_connect` 的 15 相位防抖 + `learned_from` 来源撤销，局部收敛。
- 局限（读代码可见）：①**没有「最短路径保证」**：`on_routes` 对所有来源只按「更短」更新，但传播是逐跳异步的，且 3 跳外只保留地标路由——从一条车道到另一地标范围内的具体车道，路由是先到自己的 landmark、再跳到目标 landmark 附近，靠 landmark 自身作为中转。实际行进时车如何选下一跳没有在本文件里，而在 `Lane::pathfinding_tick` 的 `navigate_along_route`（`microtraffic/mod.rs:286-290` 调用；`[归纳]`：按 `next_hop_interaction` 当前的 `outgoing_idx` 与目的地查 `routes` 决定）。②**路由失效依赖车前检查**：`RouteForgotten` 只清掉「当前车道上」的车，若车已在别处而它前方的路由尚未撤完，会出现短暂绕路或到下一跳后才发现无路（`[推断]`：`NoRoute`/`HopDisconnected` 的 TripFate 即为此而设，见 `trip/mod.rs:33-41`）。③**`distance_hops: u8`** 在长链路上最多 255 跳，超出即饱和/回绕（`[推断]`：无检查，长高速路可能溢出；但 `on_routes` 只看 `<= 3`，影响限于「是否接受」，溢出回绕会误判为 3 跳内）。④ `Building` 作为 `Attachee` 的 `location_changed`（`land_use/buildings/mod.rs:211-232`）：车道卸载时 `None` → 建筑 `location = None` 并 `wake_up_in(10 minutes)` 重试 `LaneID::global_broadcast(world).try_reconnect_building(...)`；重连成功由 `reconnect` 设置 `location` 并 `add_attachee`（`:264-282`）。

### 4.2 Trip 生命周期：从 `RoughLocation` 解析到 `Fate::Die`

`cb_simulation/src/transport/pathfinding/trip/mod.rs` 的 `Trip` 是一个**短命 Actor**：创建时解析起点/终点、成功后把车塞进起点车道，然后等车到达/失败时由 `TripID` 调 `finish` 并 `Fate::Die`。

- **字段**（`:15-23`）：`id: TripID`、`rough_source: RoughLocationID`、`rough_destination: RoughLocationID`、`source: Option<PreciseLocation>`、`destination: Option<PreciseLocation>`、`listener: Option<TripListenerID>`。`TripResult { location_now: Option<RoughLocationID>, fate: TripFate }`（`:25-30`）；`TripFate` 7 个变体：`Success(Instant)`、`SourceOrDestinationNotResolvable`、`NoRoute`、`RouteForgotten`、`HopDisconnected`、`LaneUnbuilt`、`ForceStopped`（`:32-41`）。
- **`Trip::spawn`**（`:46-68`）：先 `rough_source.resolve_as_location(id.into(), rough_source, instant, world)`（**异步链式解析**：`RoughLocation::resolve_as_location` 在 `pathfinding/mod.rs:362-377`，若 `resolve()` 返回 `SameAs(other)` 就继续委托给 `other`，形成 Family → Building（`Done(self.location, center)`）→ 其车道 `location` 的解析链，见 `cb_simulation/src/economy/households/household_kinds/family/mod.rs:230-233`、`land_use/buildings/mod.rs:287-291`、`road_pathfinding/mod.rs:124-134`）；若有 `listener` 立刻回调 `listener.trip_created(id, world)`。此时 `source/destination` 均 None。
- **`LocationRequester::location_resolved`**（`:108-175`）：
  - 若收到 `Some(precise)` 且 `rough_location == rough_source`：存 `source`；若源==目的（`rough_source == rough_destination`）则同时存 `destination`，否则发起 `rough_destination.resolve_as_location(self.id_as(), ...)`。
  - 若收到 `Some(precise)` 且是目的地：存 `destination`。
  - 若两个都齐了（`:136-155`）：`let source_as_lane: LaneLikeID = LaneLikeID::from_raw(source.link.as_raw());`（`// TODO: ugly: untyped RawID shenanigans`——用裸 ID 强转，因为 `LaneID` 与 `SwitchLaneID` 都 `into()` 到 `LaneLikeID`），然后 `source_as_lane.add_car(LaneCar { trip: self.id, as_obstacle: Obstacle { position: OrderedFloat(source.offset), velocity: 0.0, max_velocity: 8.0 }, acceleration: 0.0, destination, next_hop_interaction: None }, None, instant, world)`。**车的初始位置就是源 `offset`，初速度 0，限速 8.0 m/s 在此写死**。`Lane::add_car`（`microtraffic/mod.rs:154-222`）随后做四件事：①若目的地就是本车道且已在 `offset` 之后，立即 `finish(Success)` 不生成车（`:162-176`）；②从本车道 `pathfinding.routes` 查目的地的 `outgoing_idx`（先查精确 `Location`，再查 `landmark_destination()`），查不到则为 `None`（`:178-194`）；③有下一跳或目的就是本车道时，把 `next_hop_interaction` 设为 `outgoing_idx as u8` 并**按 `position` 线性扫描找到第一个位置更大的车，插在它前面**（`:196-212`，注释 `// TODO: optimize using BinaryHeap?`）；④**查不到路由则立刻 `finish(TripFate::NoRoute)`**（`:213-221`）——这意味着车道必须已经学完路由（§4.1 的 15 相位防抖结束）才能接住 Trip，否则车在起点就被判失败。
  - 若收到 `None`（`:156-173`）：打 debug 日志并 `self.id.finish(TripResult { location_now: Some(self.rough_source), fate: SourceOrDestinationNotResolvable }, world)`。
- **`Trip::finish`**（`:70-105`）：非 `Success | ForceStopped` 的 fate 会 `warn` 日志（`"Trip {:?} failed!"`）；若 `DEBUG_FAILED_TRIPS_VISUALLY`（恒 `false`，`:43`）则 spawn `FailedTripDebugger`（`:254-306`，`PositionRequester`，解析源/目的坐标，仓库里已无渲染逻辑——`:302` 的 TODO「render this again」）；有 `listener` 则回调 `listener.trip_result(id, result, rough_source, rough_destination, world)`；**返回 `Fate::Die`**。注意 `finish` 的返回类型是 `Fate`，但生成代码里 `TripID::finish(...)` 是发消息，handler 闭包把 `instance.finish(...)` 的 `Fate` 透传给 kay（`trip/kay_auto.rs` 中 `MSG_Trip_finish` handler）——所以「车到达」→ 车道 `trip.finish(...)` → 消息 → Trip handler 返回 `Fate::Die` → kay 回收 Trip。**没有任何超时机制**：车若在车道上永远不动（如被 `Conflicting` 占位障碍永久挡住、`Construction` 卡住），Trip 与车都会一直存在。
- **谁调用 `finish`（已逐处 grep 核对全部 `TripFate::` 构造点）**：
  1. `Success(instant)`：`Lane::add_car` 的「起点即终点」捷径（`microtraffic/mod.rs:162-176`）与 `Lane::tick` 的到达 `retain`（`microtraffic/mod.rs:374-392`，`location_now: None`）。
  2. `SourceOrDestinationNotResolvable`：`Trip::location_resolved` 收到 `None`（`trip/mod.rs:156-173`）。
  3. `NoRoute`：`Lane::add_car` 查不到目的地的路由（`microtraffic/mod.rs:213-221`，`location_now: Some(self)`）。
  4. `HopDisconnected`：`Lane::disconnect`（`transport/construction/mod.rs:344-365`）与 `Lane::disconnect_switch`（`:367-388`）——**拆任何一条相邻车道都会让该车道 `obstacles.drain()` + `cars.drain()`，把当时在它上面的所有车全部以 `HopDisconnected` 结束**，而不只是拆掉的那条车道上的车；`SwitchLane` 侧有对称逻辑（`SwitchLane::unbuild`/`finalize`，见 `:617-683`）。
  5. `LaneUnbuilt`：`Lane::finalize`（`transport/construction/mod.rs:449-463`）遍历本车道残留的车（拆路时已先 `disconnect` 掉邻居，所以这里通常为空，仅无邻居被拆时仍有车）发 `LaneUnbuilt`；`SwitchLane::finalize`（`:669-683`）同样发 `LaneUnbuilt`。
  6. `RouteForgotten`：`Link::forget_routes` 经 `after_route_forgotten` 在车道上清车（`road_pathfinding/mod.rs:92-115`）。
  7. `ForceStopped`：`HouseholdCore::stop_task`（`economy/households/mod.rs:703-718`）在成员处于 `TaskState::InTrip(trip)` 时调用 `trip.finish(TripResult { location_now: None, fate: ForceStopped })`，注释写明「reuse normal trip failed behaviour」（复用正常失败回调让 `trip_result` 把成员状态归位）。
  除 `Success/ForceStopped` 外都会打 `warn` 级日志并（若 listener 在）回调 `listener.trip_result`，最后 `finish` 返回 `Fate::Die` 让 kay 回收 Trip。
- **`TripCreator`（随机交通生成器）**（`:193-238`）：字段 `time: TimeID`、`lanes: CVec<LaneID>`。`add_lane_for_trip(lane)` 压入车道；**长度 >1 时** `self.time.wake_up_in(Ticks(50), self.id_as(), world)`（`:209-215`，每多来一条车道就重设一次 50 tick 的唤醒）。`impl Sleeper::wake`（`:220-238`）：`rand::thread_rng().shuffle(&mut self.lanes)`（**非确定性、不可复现**，因为用线程局部 RNG 而非模拟内种子 RNG——与全仓其他地方的 `seed()` 确定性随机形成对比）；然后 `lanes.iter().chunks(2)` 两两配对，`TripID::spawn((*source).into(), (*dest).into(), None, current_instant, world)`（`listener: None`——随机交通不关心结果），最后清空 `lanes`。**这意味着随机车是「攒够两条以上车道后统一洗牌两两配对」，且只走 `add_lane_for_trip` 收到的那些车道**。
- **手动生成车**（`:240-249`）：`pub const DEBUG_MANUALLY_SPAWN_CARS: bool = false;`；`Lane::manually_spawn_car_add_lane` 只对非路口车道生效（`// TODO: ugly/wrong`），通过 `TripCreatorID::local_first(world)` 把该车道 ID 加入待配对列表。**`add_lane_for_trip` 的调用点**在 `cb_browser_ui` 的调试接口（`planning_browser/mod.rs` 的 `spawn_cars` / `debug::spawn_cars`）——客户端 UI 线程调用 `LaneID::global_broadcast(world).manually_spawn_car_add_lane` 或类似，`[推断]`：`DEBUG_MANUALLY_SPAWN_CARS` 是开关；实际入口为 `cb_browser_ui/src/debug/mod.rs` 中 `spawn_cars` 广播 `manually_spawn_car_add_lane`。
- **经济系统的 Trip 估算不 spawn 真车**：`economy/market/mod.rs:106-233` 的 `TripCostEstimator` 是一个 `LocationRequester + DistanceRequester` 的短命 Actor：解析源/目的 Location → 调 `source.link.get_distance_to(destination.location, ...)` → `on_distance` 用 `ASSUMED_AVG_SPEED = 10.0 m/s`（`:195`）算 `estimated_travel_time = Duration((distance / 10.0) as u32)`，加到每个 `Deal.duration` 并把 `opening_hours.earlier_by(...)` 提前；`/// TODO: adjust resources to incorporate travel costs`（`:209`）。**没有任何地方启动真实车辆去「验证」交易能按时完成**——经济层的可达性判断完全依赖 landmark 路由表里的 `distance`（`get_distance_to`），与实际 `max_velocity=8.0` 及 `MICROTRAFFIC_UNREALISTIC_SLOWDOWN=6.0` 导致的真实行驶时间不一致：若按 8 m/s 自由流算，真实时间是 `distance/8`，估算 `distance/10` 偏乐观 25%；计入 6× 慢放后，模拟世界里车实际花的时间是 `6·distance/8 = 0.75·distance` 模拟秒（若不停车），而交易假设 `0.1·distance` 秒，偏差约 7.5 倍；即便不计慢放，红灯/拥堵/IDM 起步也会进一步拉大（`[推断]`）。这是「经济时钟与交通时钟脱耦」的直接证据，也是移植时最该修的点之一。

### 4.3 把路由、Trip、微交通串起来的一天

```
Family::plan (市场搜寻)
  └─ Market::search → 每个 Offer.household.evaluate → TripCostEstimatorID::spawn(...)
        └─ RoughLocation::resolve_as_location (Family→Building→Lane)  ──消息──▶ TripCostEstimator::location_resolved
              └─ Lane::get_distance_to(destination) ──▶ on_distance → Deal.duration += distance/10 → 选择最佳 Deal
  └─ 接受 Offer → 创建 TripID::spawn(source, destination, listener=Some(Family), instant)
        ├─ rough_source.resolve_as_location ──▶ Trip::location_resolved(Some(source))
        ├─ rough_destination.resolve_as_location ──▶ Trip::location_resolved(Some(destination))
        │      └─ 两者齐备：LaneLikeID::from_raw(source.link).add_car(LaneCar{..., max_velocity: 8.0})
        └─ 车在 Lane::tick 中每 10 tick 跑一次 IDM；到路口按 next_hop_interaction 进入 Next/Conflicting/Switch
              ├─ 到达 destination.location 且 position ≥ offset → trip.finish(Success)
              ├─ 换道/下一跳连接断开 → finish(HopDisconnected)
              ├─ 路由被撤销 → finish(RouteForgotten)
              ├─ 车道被拆 → finish(LaneUnbuilt)
              └─ finish → listener.trip_result → listener 更新家庭任务状态
```

**注意 `RoughLocation` 解析是「消息驱动」而非同步调用**：Family 的 `site()` 返回 `self.home.into()`（`family/mod.rs:120-122`），Building 的 `resolve` 返回 `Done(self.location, lot.center_point())`（`buildings/mod.rs:287-291`），车道 `resolve` 返回 `location` 与其 `length/2` 处的坐标（`road_pathfinding/mod.rs:124-134`）。`resolve_as_location` 若遇到 `SameAs` 会把 `requester` 原样转发（`pathfinding/mod.rs:373-375`），所以 `Trip` 收到回调时 `rough_location` 参数始终是**最初请求的那个 `RoughLocationID`**（`Trip::location_resolved` 用它判断是源还是目的）。这一「链式转发 + 原 ID 回传」是全家桶粗位置解析的基本机制。

---

## 5. 客户端程序化建筑、KnownState 增量同步与 WASM 同构 UI Actor

### 5.1 同构架构：Rust/WASM 导出表与 JS 调用面的「漂移」

浏览器端不是「一个 JS 前端」，而是**节点 1 的 ActorSystem 编译成 WASM 运行在主线程**，React 只负责把状态画出来。Rust 侧通过 `stdweb` 的 `#[js_export]`（`#[cfg_attr(all(target_arch = "wasm32", target_os = "unknown"), js_export)]`）导出普通函数，函数内部一律 `let system = unsafe { &mut *SYSTEM };` 取全局单例，再 `world.send` 给 Actor（`cb_browser_ui/src/lib.rs:37-38, 40-41`）。完整的导出清单（`grep js_export` 核对）：

| 模块 | 导出函数（`:行号`） | 作用 |
|---|---|---|
| `lib.rs` | `start`（`:41`） | 启动整个 WASM 系统；建节点 1、`setup_common`、spawn 各 UI Actor、`request_animation_frame` 循环 |
| | `point_in_area`（`:165`） | JS 命中测试：点是否在多边形 `Area` 内 |
| | `point_close_to_path`（`:171`） | JS 命中测试：点是否在路径左右距离带内 |
| `planning_browser` | `start_new_gesture`（`:22`）、`with_control_point_added`（`:40`）、`set_intent`（`:63`）、`undo`（`:81`）、`redo`（`:88`）、`implement_project`（`:95`）、`start_new_project`（`:102`）、`new_road_intent`（`:111`）、`new_zone_intent`（`:122`） | 手势/项目/撤销/意图工厂 |
| `debug` | `plan_grid`（`:14`）、`spawn_cars`（`:63`）、`get_newest_log_messages`（`:124`） | 调试压测与日志拉取 |
| `land_use_browser` | `get_building_info`（`:18`） | 点选建筑时向该建筑发 `get_ui_info` |
| `households_browser` | `get_household_info`（`:8`） | 向家庭发 `get_ui_info`（其 `on_household_ui_info` 的 `js!` 块整体被注释，见 `households_browser/mod.rs:29-36`，当前无可见效果） |
| `time_browser` | `set_sim_speed`（`:13`） | `TimeID::global_first(world).set_speed(new_speed, world)` |

JS 侧的调用约定在 `cb_browser_ui/src/citybound.tsx`：`declare module '../target/wasm32-unknown-unknown/release/cb_browser_ui'`（`:57-74`）声明 `CBRustAPI`，`import('../target/wasm32-unknown-unknown/release/cb_browser_ui').then(mod => mod.default)` 动态加载（`:122`）赋给 `window.cbRustBrowser`（`:123`），渲染 React 根组件后调用 `cbRustBrowser.start()`（`:233`）。注意 `:122` 用的是**相对 `src/` 的 `../target/...`**，而 `build-rust` 脚本（`package.json:6`）是 `cargo-web build --release && node copyWasm.js`，`copyWasm.js:1-3` 把 `target/wasm32-unknown-unknown/release/cb_browser_ui.wasm` 拷到 `dist/cb_browser_ui.wasm`；`Web.toml:1` 指定 `default-target = "wasm32-unknown-unknown"`。打包产物 `cb_browser_ui/dist/` 由 `cb_server/browser_ui_server.rs:4-6` 的 `RustEmbed` 嵌进服务端二进制。

**双向通信**：JS→Rust 只能调上面的导出函数；Rust→JS 不走返回值，而是直接在 Actor handler 里 `js! { window.cbReactApp.boundSetState(oldState => update(oldState, {...})) }`，用 `immutability-helper` 的 `update`（`window.update` 在 `citybound.tsx:120` 暴露）把局部补丁合进 React state。每帧结束时 `MainLoop::frame` 另把 `networkingTurns / queueLengths / messageStats` 注入 `state.system` 并调 `window.cbReactApp.onFrame()`（`lib.rs:131-141`；`citybound.tsx:170-175` 里 `onFrame` 只做相机更新与渲染）。`cb_browser_ui/index.html:53-60` 定义 `window.cbNetworkSettings = { batchMessageBytes, acceptableTurnDistance, skipTurnsPerTurnAhead }`，来自 `browser_ui_server.rs:19-32` 对 `CB_VERSION / CB_BATCH_MESSAGE_BYTES / CB_ACCEPTABLE_TURN_DISTANCE / CB_SKIP_TURNS_PER_TURN_AHEAD` 的模板替换；`window.cbversion` 同处注入（`:41` 的 `<div id="version">CB_VERSION</div>`）。前端依赖极简（`package.json:9-20`：React 16、antd 3、gl-matrix、monet 渲染器、msgpack-lite、mousetrap、stacktrace-js），构建用 parcel（`build-js`，`:3-4`）。

**前端与 Rust 导出已经「漂移」**（这是本深挖新确认的完整性问题，主报告未提）：
1. `citybound.tsx:67,70,71,72` 的 `CBRustAPI` 接口声明了 `move_gesture_point`、`insert_control_point`、`split_gesture`、`set_n_lanes`，调用方分别在 `planning_browser/ControlPoints.tsx:12`、`transport_planning/InsertControlPointInteractable.tsx:11`、`transport_planning/SplitControlPointInteractable.tsx:10`、`transport_planning/ChangeNLanesInteractable.tsx:11`。但 `cb_browser_ui/src/planning_browser/mod.rs` 的 9 个 `js_export` 中**没有这四个函数**（上表已核）。一旦用户触发「拖动控制点 / 插入控制点 / 拆分手势 / 改车道数」中的任何交互，JS 会调用 `undefined(...)` 抛 `TypeError`；而 TypeScript 因接口声明齐全而编译通过。说明这四个 Rust 侧实现被删除或从未合入，而 TSX 仍引用。
2. `planning_browser/PlanningMenu.tsx:30-47` 的 `undo` 回调里直接引用 `oldState.planning...` 与 `update(oldState, …)`，两者都不是该模块作用域内的变量（`update` 仅在 `citybound.tsx:120` 挂到 `window`，未 import）。该分支在 `currentProject` 非空时必然抛 `ReferenceError`；而且它包在 `useCallback` 里，这个异常只在按下撤销快捷键时爆出。同一文件在 `:10`、`Planning.tsx:6`、`ControlPoints.tsx:6` 从 `'../wasm32-unknown-unknown/release/cb_browser_ui'`（相对 `src/planning_browser/` 即 `src/wasm32-unknown-unknown/...`）导入类型，与 `citybound.tsx:57` 声明的 `../target/...` 模块名不一致；这些是纯类型导入，parcel 大概率会擦除故运行时不受影响（`[推断]`）。
3. `debug/Debug.js:19` 初始 `logText: []`（数组），而 Rust `LogUI` 收到的 `text` 是 `CString`（字符串）并做 `t + text` 拼接（`debug/mod.rs:104`）：首次拼接时 `[] + "..."` 被 JS 强转为字符串，恰好没炸，但初始态类型不一致；加上下面 §7 的 `Log::get_after` 下溢，日志面板在日志不足 500 条时实际收不到任何内容（release WASM 下）。

### 5.2 程序化建筑：规则引擎与「为何在客户端生成」

**分工**：建筑几何是「地块 + 风格 + 规则 + `original_lot_id`」的纯函数，因此**服务端只算 footprint 面积用于排除植被**，真正的网格在客户端 `BrowserLandUseUI` 里生成。服务端 `footprint_area(lot, style, extra_padding)`（`cb_simulation/src/land_use/buildings/architecture/mod.rs:83-97`）对 `Field` 返回整个地块，其余用 `seed(lot.original_lot_id)` 驱动的 `generate_house_footprint`（`footprint_dimensions`：`FamilyHouse` 12×8m，其他 15×10m，`:31-36`；`ideal_lot_shape`：`FamilyHouse` 20×30/0.5、`GroceryShop` 15×20、`Field` 50×100/0.1 等，`:20-29`）。它在 `environment/vegetation/mod.rs` 的 `calculate_prototypes` 里被调用，用来从植被候选位置里扣掉建筑占地。

**客户端触发链**：
```
Construction 组内 Construct(LotPrototype)
  └─ LotPrototype::construct (land_use/construction/mod.rs:12-25)
        ├─ occupancy==Vacant → VacantLotID::spawn
        └─ occupancy==Occupied(style) → BuildingID::spawn(style, lot)
              └─ Building::spawn (buildings/mod.rs:80-101)
                    └─ rendering::on_add(id, lot, vec![], style, world)          // :87
                          └─ LandUseUIID::global_broadcast(world).on_building_constructed(...)  // rendering/mod.rs:20-33
                                └─ [节点1] BrowserLandUseUI::on_building_constructed (land_use_browser/mod.rs:68-137)
                                      └─ build_building(lot, style, &self.architecture_rules, households, world)
                                            → BuildingGeometry { meshes: HashMap<BuildingMaterial, Mesh>, props: HashMap<BuildingProp, Vec<Instance>> }
                                      └─ js! boundSetState: landUse.rendering.buildingMeshes[mat][id] = $set(to_js_mesh(&mesh))
                                                           landUse.rendering.buildingProps[propType][id] = $set(flatten_instances(&instances))
                                                           households.buildingPositions/Shapes[id] = $set(...)
```
（`land_use_browser/mod.rs:76-136`；`LandUseUI` trait 定义见 `cb_simulation/src/land_use/ui/mod.rs:8`。）`Building::spawn` 还先 `debug("Spawned building")` 并 `wake_up_in(10 minutes)` 尝试连接最近道路（`buildings/mod.rs:82-90`）。`add_household`/`remove_household` 会 `rendering::on_destroy` + `on_add` 重新广播一次（`:122-135`），也就是**每次住户入/出楼都会让客户端整栋楼重新生成几何**（`build_building` 是确定性纯函数，结果相同，但调用成本照付）。拆楼走 `rendering::on_destroy` → `on_building_destructed`（`land_use_browser/mod.rs:139-163`）对 `ALL_MATERIALS` 与 `ALL_PROP_TYPES` 的每个键 `$unset` 该建筑 id（并在 `households` 里 `$unset` 位置）。`architecture::spawn` 注册 `ConfigManager<ArchitectureRule>` 与监听 `"modding/architecture_rules.yaml"` 的 `ConfigFileWatcher`（`architecture/mod.rs:536-550`）。

**规则语言（DSL）**（`cb_simulation/src/land_use/buildings/architecture/language.rs`，733 行）：
- 顶层 `ArchitectureRule` 枚举 11 变体：`Building / Corpus / Lot / Fundament / Floor / Facade / FacadeDecoration / Roof / Paving / LotBoundary / LotGround`（`:63-76`，`impl Config for ArchitectureRule {}` 在 `:78`）。
- 规则之间以**名字引用**：`RuleRef<V> { rule: Name }` + `resolve(all_rules) -> Result<&V, String>`（`:87-245` 各 impl），名字是 `ArrayString<[u8;16]>`（`config_manager/mod.rs:6` 的 `Name`）。YAML 顶层键就是名字，例如 `FamilyHouse: Building: { corpi: [ {rule: FamilyHouseCorp} ], lot: {rule: FamilyHouseLot} }`（`modding/architecture_rules.yaml:143-148`）。
- 两个随机原语：`Variable<T> = Random(min, max, ident) | Constant(T)` 与 `Choice<T> = Random(CVec<T>, ident) | Specific(T)`（`language.rs:13-61`）。二者都用 `seed((lot.original_lot_id, ident))`（`cb_util::random::seed` = FNV 哈希）取随机数/选项——**同一地块、同一 ident 永远得到同一结果**，所以建筑在重建、读档、换客户端后外观不变。ident 是 16 字节内的短名（`windowSpacing`、`fundWidth`、`floorHeight`、`roofHeight`、`gableDepth`、`nFloors`、`fenceHeight`、`fenceGapPoint`、`pavementWidth` 等，见 YAML）。
- **ident 复用是有意的联动**：YAML 中 `gableDepth` 同时用于 `gable_depth_front` 与 `gable_depth_back`（`architecture_rules.yaml:67-76`），因为 `seed(lot, "gableDepth")` 相同，前后山墙深度必然相等；`fenceGapPoint` 同时用于 `LotBoundary.fence_gap_offset_ratio`（`:106-110`）与 `Paving.start_point_offset_ratio`（`:118-122`），保证栅栏缺口与入户铺装起点对齐。移植时若改成「每个字段独立随机流」，会破坏这类隐藏约定。
- **YAML 反序列化格式**：`Random(T, T, ident)` 写成 `Random: [min, max, ident]`（如 `width: Random: [5.0, 12.0, fundWidth]`，`:27-31`）；`Choice::Random` 写成选项数组；`Specific(T)` 写成 `Specific: WhiteWall`（`:17`、`:78`）；`RuleRef` 写成 `rule: FamilyHouseFund`（`:84-85`）；`~` 表示 `COption::None`（`:139` 的 `ground_rule: ~`）。
- **几何生成**：`BuildingRule::collect_geometry`（`language.rs:253-273`）对每个 `CorpusRule` 得出一条 `michelangelo::SkeletonSpine` 骨架（`CorpusRule::collect_geometry`，`:291-327`：先 `FundamentRule::evaluate(lot)?` 得基础骨架，再按 `n_floors` 循环 `FloorRule::collect_geometry(current_spine, collector, ...)`，最后 `RoofRule::collect_geometry`），再交给 `LotRule::collect_geometry`（`:336` 起）生成铺装/围栏/地面。所有表面收集进 `BuildingGeometryCollector::sculptures: HashMap<BuildingMaterial, Sculpture>`，最后 `into_geometry` 调 `Sculpture::to_mesh()`（`architecture/mod.rs:44-81`）。`props`（窗、门、招牌等 `Instance`）由各规则的 `distribute_along_walls` 等生成。

**只有 `FamilyHouse` 走 YAML**：`build_building`（`architecture/mod.rs:99-360`）里 `match building_style`：`FamilyHouse` 解析 `RuleRef::<BuildingRule>::of("FamilyHouse")` 并 `collect_geometry`（`:115-121`）；`GroceryShop`、`Bakery`、`Mill`、`Field`、`NeighboringTownConnection` 是硬编码几何（`GroceryShop` 见 `:122-349`，`NeighboringTownConnection` 只是 `Mesh::from_area(&lot.original_area)` 的白色占位，`:350-358`）。因此「YAML 规则树驱动全部建筑」不成立；它当前只服务一个风格，且 `architecture_rules.yaml` 里的 `FamilyHouse` 规则链共 8 个顶层条目。

**规则引擎里的缺陷**（新确认，`language.rs:299-313`）：
- `n_floors` 在 YAML 里是 `Random: [1, 2, nFloors]`（`architecture_rules.yaml:86-90`）。`Variable::evaluate` 调 `gen_range(min, max)`；`rand 0.6` 的 `gen_range(low, high)` 上界**排他**，所以 `n_floors` 恒为 1（`[推断]`，依赖 rand 0.6 语义）。这意味着 `CorpusRule` 的多层分支（`f > 0`）在实践中从未被走到，下面两个 bug 被「藏」住了。
- 楼层规则选择（`language.rs:302-313`）：`if f == 0 { floor_rules[0] } else if f == self.floor_rules.len() - 1 { last } else { let ratio = f32::from(n_floors) / f as f32; let n_middle_floor_rules = self.floor_rules.len() - 2; ... }`。三个问题：①`f == floor_rules.len()-1` 把**楼层序号**与**规则表末下标**比较，应比较 `f == n_floors-1`；②`ratio = n_floors / f` 分子分母颠倒（随楼层升高反而变小），合理的渐变应是 `f / n_floors`；③`floor_rules.len() == 1` 且 `n_floors >= 2` 时 `len() - 2` 发生 `usize` 下溢（debug 构建 panic；release 回绕后经 `min(len-1)` 仍落到 0 号规则 `[推断]`）。
- `FundamentRule::major_axis_angle_rel_to_road`（`language.rs:478, 487-490`）只有字段和 `// TODO: rotate according to major_axis_angle_rel_to_road`，未实现旋转；YAML 里恒 `Constant: 0.0`（`architecture_rules.yaml:23-24`）。
- `ZoneConfig` 的 `max_height` / `set_back` 字段在客户端 `new_zone_intent` 中恒为 `None`（`planning_browser/mod.rs:129-133`），在 `zone_planning` 的推导里没有任何读取点（`[归纳]`），属于占位字段。
- 上界为 `Random(min,max)` 且 `T` 需 `SampleUniform + PartialOrd`，`u8` 也满足；`ArrayString` 长度上限 16 字节，超长 ident 会在 `new_random` 的 `.expect("Random ident too long")` 直接 panic（`:24, :48`）——热重载时若 YAML 里 ident 写超 16 字符，`load` 倒不会走到 `new_random`（YAML 直接反序列化 `ArrayString`），但会反序列化失败，后果见 §6.2。

### 5.3 KnownState 增量同步协议（规划链）

`cb_planning/src/lib.rs` 为三种数据各定义了一对 `Known*State` 与 `Update`：

| 数据类型 | 客户端持有的 `Known*State` | 服务端 `update_for` | 更新体 | 应用 `apply_update` |
|---|---|---|---|---|
| `PlanHistory` | `KnownHistoryState { known_steps: CVec<StepID> }`（`:146-150`，整条 step 列表 clone） | 公共前缀长度 `first_different_index`，`steps_to_drop = known[first..]`、`steps_to_add = self[first..]`、`gestures_to_add =` 版本步落在新增段的全部手势（`:152-181`） | `PlanHistoryUpdate<GI>` | 删去版本步在 `steps_to_drop` 的手势，按顺序插入新步与手势（`:183-207`） |
| `Project` | `KnownProjectState`（`undoable_history` 顶/底若干 + `redoable_history` + `ongoing`） | 见 §2.5：`None / ChangedOngoing(Plan) / ChangedCompletely(Project)` | `ProjectUpdate<GI>` | 三种分支（`:319-354`） |
| `PlanResult` | `KnownPlanResultState { known_prototype_ids: self.grid.clone() }`（`:570-574`，**整张空间网格 clone 后发给服务端**） | `self.grid.difference(&known.grid)` → `prototypes_to_drop`（only_in_other）与 `new_prototypes`（only_in_self 从 `prototypes` 取） | `PlanResultUpdate<PK>` | 网格移除/加入 + 原型表移除/加入（`:594-608`） |

**每帧协议**（`BrowserPlanningUI` 实现 `FrameListener`，`planning_browser/mod.rs:245-276`）：
1. 每帧 `CBPlanManagerID::global_first(world).get_all_plans(self.id, master_plan.as_known_state(), projects.map(|p| (id, p.as_known_state())), world)`——把客户端所知的 **master 的完整 `steps` clone + 每个 project 的 `KnownProjectState`** 发到服务端（`as_known_state` 在 `cb_planning/src/lib.rs:290-296` 等）。
2. 若 `window.cbReactApp.state.uiMode == "planning"` 且 `planning.currentProject` 存在，并且 `!self.awaiting_preview_update`：发 `get_project_preview_update(self.id, current_project_id, self.result_preview.as_known_state(), world)` 并置 `awaiting_preview_update = true`。这是**单飞（single-flight）背压**：收到 `on_project_preview_update` 才会在末尾置回 `false`（`planning_browser/mod.rs:640`），加载慢时不会堆积预览请求。
3. 服务端 `PlanManager::interaction::get_all_plans`（`cb_planning/src/plan_manager/interaction/mod.rs:40-77`）逐个计算 diff 后调 `ui.on_plans_update(&master_update, &project_updates_map, world)`；`get_project_preview_update`（`:79-98`）用 `try_ensure_preview`（`:100-154`）算/取缓存的 `(effective_history, preview_result, actions)`，回 `ui.on_project_preview_update(project_id, effective_history.clone(), result.update_for(known_result), actions.clone(), world)`。
4. 客户端 `on_plans_update`（`planning_browser/mod.rs:278-345`）：`!master_update.is_empty()` 时 `self.master_plan.apply_update(master_update)` 并把整个 `self.master_plan` 以 `Serde` 写进 React `planning.master`（`:290`）；project 更新按 `None / ChangedOngoing / ChangedCompletely / Removed` 分别 `$set`/`$unset` JS 状态并同步本地 `projects`；每个分支都带 `console.log`（调试残留）。`on_project_preview_update`（`:347-641`）根据 `result_update.prototypes_to_drop` 与 `result_update.new_prototypes` 重建预览网格（`MeshGrouper` 增量 `update(rem, add)`；grouper 定义在 `BrowserPlanningUINonPersistedState` 的 `planning_browser/mod.rs:166-171`）。

**增量的真实成本与不一致**：
- `update_for` 的输入是客户端每帧上传的整份 `KnownPlanResultState`（含全量 `grid: CHashMap<(i32,i32), PrototypesSpatialCell>` 与每格 `members`）以及 `KnownHistoryState` 的全量 `steps`；`as_known_state` 只是 clone。这解释了 `planning_browser/mod.rs:158` 的注释 `// TODO: replace these with only known states and store them in JS only`——作者知道「KnownState 应是轻量游标，却存了整份数据」。
- `result_update` 是新旧结果的差分，但同一次回调里的 `effective_history` 与 `new_actions` 是**全量**发送（`plan_manager/interaction/mod.rs:79-98` 中 `plan_history.clone()`、`new_actions.clone()`），只有 `PlanResultUpdate` 做了差分。所以「KnownState 增量同步」只在 **PlanHistory 的前缀 diff 与 PlanResult 的网格 diff** 两层成立。
- 客户端预览对 `Morph` 动作**不显示**：`prototypes_to_drop` 循环里用旧原型 id 查 `actions_preview.corresponding_action(old_id)`（`:398`），遇到 `Morph(old,new)` 时因为 `corresponding_action` 只按 `new_id` 匹配（`lib.rs:725-731`），旧 id 查不到 Morph（若 Destruct 也不含它则返回 `None`），于是 `Some(action) if action.is_construct()` 不成立，不移除旧网格；`new_prototypes` 循环用 `new_id` 能查到 `Morph`，但 `is_construct()` 只对 `Construct` 返回 true（`lib.rs:664-670`），于是也不添加新网格。**净效果：地块 morph（旧地块被新地块包含时）在拖拽预览里不更新，施工完成后才以建筑重建的方式出现**（`[归纳]` 自 `planning_browser/mod.rs:391-511`）。

### 5.4 其它 UI Actor 的数据通道

**交通（`BrowserTransportUI`，`cb_browser_ui/src/transport_browser/mod.rs`）**：
- 结构 `BrowserTransportUI { id, state: External<BrowserTransportUINonPersistedState> }`（`:8-12`），非持久状态包括 `car_instance_buffers: HashMap<RawID, Vec<Instance>>`、`car_colors: Vec<[f32;3]>`、三个 `MeshGrouper<RawID>`（`asphalt/lane_marker/lane_marker_gaps`，各 `new(2000)`；`:28-36, 51-53`）。
- `spawn` 向全部 `Lane` 与 `SwitchLane` 广播 `get_render_info`（`:39-44`）→ 服务端 `transport/ui/mod.rs:96-118` 回 `on_lane_constructed(path, is_switch, on_intersection)`；客户端把曲线做成 `lane_mesh`/`marker_mesh`/`switch_marker_gap_mesh` 并通过 grouper 增量 `$add` 到 React（`transport_browser/mod.rs:102-166`）。
- 每帧 `on_frame`（`:59-96`）：① 向所有 `LaneID` 与 `SwitchLaneID` 广播 `get_car_info(self.id_as())`；② `let mut car_instances = Vec::with_capacity(600_000);`（`:64`）把所有 lane 的 buffer 拼起来；③ `flatten_instances` 成 `TypedArray<f32>` 后 `$set` 到 `transport.rendering.carInstances`；④ 用 `js! { return require("../../../src/colors").default.carColors; }`（`:83-85`）**每帧**重新 require 模块并解析颜色数组。
- 服务端 `Lane::car_info`（`cb_simulation/src/transport/ui/mod.rs:40-63`）沿 `path.segments_with_distances()` 顺序取车（依赖 `cars` 位置有序 + `itertools::take_while_ref`），转成 `CarRenderInfo { position, direction, trip }`；`SwitchLane::car_info`（`:121-148`）额外把位置横移 `2.5 * orthogonal_right * switch_position`、方向加 `0.3 * switch_velocity` 的右向分量再归一化——这就是 §1.5 横向动力学的可视化。`on_car_info`（`transport_browser/mod.rs:227-238`）按 `Info.trip.as_raw().instance_id % car_colors.len()` 选颜色，写入 `car_instance_buffers[from_lane]`。
- **已知瑕疵**：`on_lane_destructed`（`:168-225`）只更新三种 grouper，**不清理 `car_instance_buffers` 中对应 lane 的条目**；被拆车道不会再发 `get_car_info`，其最后一次的车辆实例便永远留在每帧拼接结果里（幽灵车，`[推断]`）。另外每帧 `Vec::with_capacity(600_000)` + `flatten_instances` 会在 WASM 线性内存里分配/拷贝大数组（600k × 每实例 8 f32 ≈ 19MB 每次），是前端性能上限的主要来源（`[推断]`）。

**植被（`BrowserVegetationUI`，`cb_browser_ui/src/vegetation_browser/mod.rs`）**：与交通同构——`External` 保存非持久状态（`:13`），`spawn` 时 `PlantID::global_broadcast(world).get_render_info(id.into())`（`:137`），`FrameListener::on_frame`（`:153`）负责把累积的植物实例推到 React，`on_plant_spawned`/`on_plant_destroyed`（`:315-324`）增量增删。服务端 `environment/vegetation/mod.rs` 按 100×100 格的自然生长位图 + 地块边界撒树（`calculate_prototypes`，`Vec::with_capacity(100_000)` 在 `:110`）。

**时间（`BrowserTimeUI`，`cb_browser_ui/src/time_browser/mod.rs`）**：`FrameListener::on_frame` 每帧 `TimeID::global_first(world).get_info(self.id_as())`（`:36-38`）；`TimeUI::on_time_info(current_instant, speed)` 把时间与速度 `$set` 到 React；`Time.js:18-28` 的 antd `Slider`（`min=0 max=6`，刻度 `||, 1x, 4x, 32x`）`onChange` 计算 `newSpeed = newSpeedLog == 0 ? 0 : 2^(newSpeedLog-1)` 并调 `cbRustBrowser.set_sim_speed(newSpeed)`——**每拖动一格就发一次 `TimeID::set_speed` 消息**，`speed` 直接变成 `Time.progress` 的循环次数（§3.3）。

**家庭（`BrowserHouseholdUI`，`cb_browser_ui/src/households_browser/mod.rs`）**：只有 `get_household_info` 导出，`on_household_ui_info` 的 `js!` 体被注释掉（`:36` 起），目前点选家庭不会更新 UI；`Households.js:88-91` 仍在调用 `get_building_info`/`get_household_info`。

---

## 6. mmap 持久化与热重载

### 6.1 `new_mmap_persisted`：以「Actor 状态即文件」为持久化模型

服务端入口（`cb_server/main.rs:36-61`）：

```rust
let version_file_path = PathBuf::from(&city_folder).join("__cb_version.txt");
let savegame_exists = if let Ok(version) = fs::read_to_string(&version_file_path) {
    if version != VERSION { println!("POTENTIALLY INCOMPATIBLE SAVEGAME!") }
    true
} else {
    fs::create_dir_all(&city_folder)...;
    fs::write(version_file_path, VERSION)...; false
};
let mut system = Box::new(ActorSystem::new_mmap_persisted(
    Networking::new(0, vec![bind_sim, "ws-client"], batch_msg_bytes, ok_turn_dist, skip_ratio),
    &city_folder, Tuning::default()));
```

可确认的事实与设计含义：
1. **持久化单位 = Actor 实例**。所有 Actor 结构体派生 `#[derive(Compact, Clone)]`（如 `Time` `cb_time/src/actors/mod.rs:17-23`、`Log` `cb_util/src/log/mod.rs:21-26`、`PlanManager`、`Construction`、`Lane`、`Building`、`Trip`、各 household），字段只允许 `Compact` 类型与 `compact` 提供的相对寻址容器：`CVec`、`CHashMap`、`CDict`、`COption`、`CString`、`ArrayString`、`OrderedFloat`、原始数值/枚举；`serde` 的 `Serialize/Deserialize` 则用于网络消息与 JS 互传。`kay_auto.rs` 里每条消息 `MSG_*` 也派生 `Compact`（如 `cb_time/src/actors/kay_auto.rs:72-73`），因为消息队列同样要能在 mmap 区域里表示。`compact` crate 不在仓库内，其「相对偏移指针 + 动态段」的内部实现只能 `[推断]`：`new_mmap_persisted` 把整个 Actor 堆用 mmap 映射到 `city_folder` 下的文件（大概是若干分块文件），重启时重新 mmap 同一批文件即可恢复全部状态，无需反序列化。
2. **读档路径**：`savegame_exists` 为真时**不调用 `spawn_for_server`**，而是 `let time = TimeID::global_first(world);`（`main.rs:69-73`）——说明 mmap 里连 Actor 的 ID/实例槽位一起恢复，`global_first` 能直接命中上次持久化的 `Time`。**版本检查只是打印警告**（`:40-42`），不阻止加载、不做数据迁移；`__cb_version.txt` 只在首次创建时写。
3. **`External<T>`：不持久化的运行时状态**。`kay::External<T>` 在 `Compact` 结构里保存一个「不进入 mmap 动态段」的 Rust 堆值，通过 `Deref` 访问。仓库里 4 处使用：三个浏览器 UI 的 `NonPersistedState`（`planning_browser/mod.rs:140`、`transport_browser/mod.rs:11`、`vegetation_browser/mod.rs:13`）和 `ConfigFileWatcher` 的 `state: kay::External<Option<ConfigFileWatcherState>>`（`config_manager/mod.rs:82-83`，仅 `server` feature）。因为客户端 UI 的状态（`HashMap`、`MeshGrouper`、`stdweb` 句柄）本就无法/无需 `Compact`，用 `External` 隔离。`ConfigFileWatcher` 的 watcher/receiver 显然不能持久化，所以每次启动在第一次 `tick` 时新建（`:121-136`）。
4. **手写 `Compact` 的遗留**：`cb_planning/src/construction/mod.rs:57` 有 `//mod compact_workaround;`，而 `cb_planning/src/construction/compact_workaround.rs:4-20` 是给 `Construction<PK>` 手写 `impl Compact`（`is_still_compact=true, dynamic_size_bytes=0, ptr::copy/ptr::read`，即把整个结构当 POD 拷贝）。该模块被注释掉、当前结构靠 `#[derive(Compact)]`（`:47`）生成；若有人打开注释会与 derive 冲突（重复 impl）。它反映了作者在 `compact` 推导对含泛型的 `Construction<PK>` / `CHashMap<PrototypeID, CVec<...>>` 处理困难时的绕路意图（`[推断]`）。
5. **持久化与一致性的代价**：① 崩溃或 panic 时 mmap 文件可能处于半更新状态——`init::set_error_hook`（`cb_server/init.rs:142-193`）明确警告 `"THIS CRASH PROBABLY CORRUPTED YOUR SAVEGAME :("`，而 `main.rs:74-77` 的启动提示却说 `"You can stop this process at any point and the savegame should be fine"`，两处对「随时 Ctrl-C 是否安全」的说法相反；仓库内看不到 fsync/事务/双重缓冲，Ctrl-C 只是把 `running` 置 false 后**在帧边界退出循环**（`main.rs:25-29, 84-107`），正常退出能保证消息队列排空后再离开，但进程被强杀/panic 无法保证（`[推断]`）。② `Log` 的 `entries: CVec<Entry>` 与 `text: CString` 随 `debug/info/warn` 调用**无界增长**（`cb_util/src/log/mod.rs:21-26, 48-67`），而大量高频路径都在 `debug`（如 `Lane` 的 tick、`Construction pending`、每条路由调试），长期运行会持续膨胀 mmap 存档。③ 所有单例与集合都在同一份 mmap 中，`ConfigManager` 的 entries 也被持久化（含上次载入的 YAML 内容——因为 `ConfigManager::update_all_entries` 会把 YAML 解析结果克隆进 `entries`，`config_manager/mod.rs:47-57`）——如果 YAML 文件后来丢失，已持久化的旧条目仍会生效（`[推断]`，因为 `request_current` 直接回放 `entries`）。
6. `kay::Tuning::default()` 把调参交给 kay 默认值（网络/批处理/GC 相关，不在仓库内）；`ActorSystem` 被 `Box::new` 放在堆上，`System` 没有可丢的显式 close/shutdown 调用——退出靠 drop `Box<ActorSystem>` 或进程结束（`main.rs:108` 闭包返回）。

### 6.2 `ConfigManager` 与 `ConfigFileWatcher`：热重载

`cb_util/src/config_manager/mod.rs`（167 行）是仓库里唯一的「运行时配置热重载」实现，限定 `ConfigFileWatcher` 的 `tick` 仅在 `#[cfg(feature = "server")]` 下生效（`:68-69, 103, 118`）：

- `ConfigManager<C: Config>`（`:9-58`）：`entries: CHashMap<Name, C>`。
  - `spawn(initial_entries, ...)` 把传入表克隆进 `entries`（`architecture::spawn` 传空表，`architecture/mod.rs:543-544`）。
  - `request_current(requester)` 逐条 `requester.on_config_change(name, Some(value))`（`:27-31`）。
  - `update_entry(name, maybe_value)` 向**所有节点**的 `ConfigUserID::<C>::global_broadcast(world)` 依次发 `on_config_change(name, Some(value)/None)` 并更新/删除本表（`:33-45`）。
  - `update_all_entries(entries)`（`:47-57`）：整表替换 `self.entries = entries.clone()`，然后只对**新表中存在的每个条目**广播 `on_config_change(name, Some)`；注释 `// TODO: handle disappearing entries?` 说明**被删掉的条目不会广播 `None`**——`ConfigUser::local_cache` 中残留旧条目，客户端仍按旧规则渲染；下一次 `request_current` 时因 `ConfigManager.entries` 已替换为新表，新加入的客户端不会拿到旧条目——不同客户端看到不一致的规则集（`[推断]`）。
- `ConfigFileWatcher<CD>`（`:78-147`）：`target: ConfigManagerID<CD>`、`file: CString`、`state: External<Option<ConfigFileWatcherState>>`。`impl Temporal::tick`：
  1. 首次 tick：`state.is_none()` → `self.reload(world)`；随后 `get_or_insert_with` 建 `notify::watcher(tx, Duration::from_secs(1))`（1 秒 debounce）并 `watch(file_path, RecursiveMode::Recursive)`，打印 `Started watching config file`（`:121-136`）。
  2. 每个数据 tick（3 tick = 1 模拟秒，而 `speed` 可到 32，一帧最多 32 次 tick）：`state.receiver.try_recv()` 非阻塞轮询；`Ok(event)` 就再次 `reload(world)`；`Err(_)` 空转（`:138-144`）。
  3. `reload`（`:102-113`）：`File::open(...).expect("Couldn't find config file")` → `serde_yaml::from_reader(reader).expect("parsing failed")` → `target.update_all_entries(new_entries.into_iter().collect(), world)`。**YAML 语法/字段错误会直接 panic 在模拟线程的 handler 里**（`Temporal` handler 仍返回 `Fate::Live`？不会——panic 先展开；`set_error_hook` 打印 backtrace 并写 `cb_last_error.txt`，主循环因线程 panic 而退出）。同样，YAML 中 `Random: [min, max, ident]` 若 ident 超过 16 字节，`ArrayString` 反序列化失败同样走到 `expect("parsing failed")`。
  4. 没有防抖合并/错误恢复/旧文件回滚；文件被删除期间监听仍在（`notify` 可能发 `Remove` 事件）→ `reload` 的 `File::open` 直接 panic。`ConfigFileWatcher<T>` 的 `state` 里持有 `notify::FsEventWatcher`（后台线程），只有当 Actor 被 drop 才会释放，而 `ConfigFileWatcher` 是常驻单例。
- `ConfigUser<C>` trait（`:149-164`）：`local_cache(&mut self) -> &mut CHashMap<Name, C>`；`apply_config_change` 默认实现（Some → insert，None → remove）；`on_config_change` 默认只调 `apply_config_change`；`get_initial_config(&self, world)` 调 `ConfigManagerID::<C>::global_first(world).request_current(self.id_as())`——注意它接 `&self` 却发消息（靠 `Actor::id_as`）。子类可覆盖 `on_config_change` 追加副作用。
- 当前唯一的 `ConfigUser` 是 `BrowserLandUseUI`（`land_use_browser/mod.rs:47-63`）：
  - `local_cache` 返回 `self.architecture_rules: CHashMap<Name, ArchitectureRule>`（结构体字段 `:29`）。
  - `spawn` 时调 `ui.get_initial_config(world)`（`:42`），服务端 `ConfigManager::request_current` 逐条广播，客户端把全部 ArchitectureRule 收进缓存。
  - `on_config_change` 覆盖：**每条变更都先 `BuildingID::global_broadcast(world).get_render_info(self.id.into(), world)`**（`:59`），即让**所有建筑**重新向客户端发一次 `on_building_constructed`，触发全部建筑 `build_building` 重算与整套网格 `$set`；注释 `// TODO: make this more specific`。随后才 `apply_config_change`（顺序上先用旧缓存重渲染、再用新缓存？——不：`get_render_info` 是**异步消息**，会排到当前 handler 之后处理，那时 `apply_config_change` 已执行完，所以新几何用的是新规则（`[推断]` 基于消息队列 FIFO 语义；若 `global_broadcast` 在本地同步派发则相反））。
  - 每次 YAML 保存会触发 `notify` 1s debounce 后的 `reload` → `update_all_entries` 对所有条目各广播一次 `on_config_change` → 若 YAML 有 8 个顶层条目，就是 **8 次「全城建筑重算」**（`[归纳]`：`update_all_entries` 的循环 + 每次 `on_config_change` 都 broadcast `get_render_info`）。这是热重载最明显的性能隐患。

**热重载的覆盖范围**：只有 `ArchitectureRule` 这一份 YAML（路径硬编码 `"modding/architecture_rules.yaml"`，`architecture/mod.rs:547`，相对于服务进程工作目录）。所有其它调参（`ASSUMED_AVG_SPEED`、`MICROTRAFFIC_UNREALISTIC_SLOWDOWN`、`PATHFINDING_THROTTLING`、`TICKS_PER_SIM_SECOND`、`ROUTE_TIMEOUT` 等）都是 `const` 编译期常量，不能热改。`cb_time/units.rs` 的 `TICKS_PER_SIM_SECOND` 参与 `Instant`/`Duration` 换算，改它需要重新编译 + 存档大概率不兼容。

---

## 7. 数据结构字段表、迁移设计与避坑清单

### 7.1 关键数据结构总表（跨模块）

| 结构（定义位置） | 关键字段：类型 | 说明 |
|---|---|---|
| `Lane`（`cb_simulation/src/transport/lane/mod.rs:11-18`） | `id: LaneID`；`construction: ConstructionInfo`；`connectivity: ConnectivityInfo`；`microtraffic: Microtraffic`；`pathfinding: PathfindingCore` | 一个 Actor 承载 6 个角色（`Actor`/`LaneLike`/`Temporal`/`Link`/`RoughLocation`/`Constructable`） |
| `ConstructionInfo`（`transport/construction/mod.rs:109-115`） | `length: f32`；`path: LinePath`；`progress: f32`（tick 中推进代码被注释，未使用）；`unbuilding_for: Option<CBConstructionID>`；`disconnects_remaining: u8` | `length` 是车道弧长，也是寻路 `Next` 边代价；后两字段用于异步拆除确认 |
| `ConnectivityInfo`（`lane/connectivity.rs:5-9`） | `interactions: CVec<Interaction>`；`on_intersection: bool` | `Interaction` 4 变体见 `:28-53` |
| `Microtraffic`（`microtraffic/mod.rs:19-27`） | `obstacles: CVec<(Obstacle, LaneLikeID)>`；`cars: CVec<LaneCar>`；`timings: CVec<bool>`；`green/yellow_to_green/yellow_to_red: bool` | 最后两个 yellow 字段只写不读 |
| `LaneCar`（`:79-109`） | `trip: TripID`；`as_obstacle: Obstacle{position: OrderedFloat<f32>, velocity: f32, max_velocity: f32}`；`acceleration: f32`；`destination: PreciseLocation`；`next_hop_interaction: Option<u8>` | `Copy`，`Deref` 到 `Obstacle` |
| `TransferringLaneCar`（`:111-118`） | `as_lane_car: LaneCar`；`switch_position/switch_velocity/switch_acceleration: f32`；`cancelling: bool` | `SwitchLane` 上的车；`switch_position ∈ [-1,1]` 横向归一化位移 |
| `TransferringMicrotraffic`（`:46-58`） | `left_obstacles/right_obstacles: CVec<Obstacle>`；`cars: CVec<TransferringLaneCar>` | |
| `Trip`（`pathfinding/trip/mod.rs:15-23`） | `id`；`rough_source/rough_destination: RoughLocationID`；`source/destination: Option<PreciseLocation>`；`listener: Option<TripListenerID>` | 短命 Actor，`finish` 返回 `Fate::Die` |
| `PathfindingCore`（`pathfinding/mod.rs:273-284`） | `location: Option<Location>`；`hops_from_landmark: u8`；`learned_landmark_from: Option<LinkID>`；`routes: CHashMap<Location, StoredRoutingEntry>`；`routes_changed: bool`；`tell_to_forget_next_tick: CVec<Location>`；`query_routes_next_tick: bool`；`routing_timeout: u16`；`attachees: CVec<AttacheeID>` | 每条车道一份 |
| `StoredRoutingEntry`（`:336-342`） | `outgoing_idx: u8`；`distance: f32`；`distance_hops: u8`；`learned_from: LinkID` | 路由表项 |
| `Location` / `PreciseLocation`（`:286-296`） | `Location{landmark: LinkID, link: LinkID}` / `{location: Location, offset: f32}` | 目的地最小粒度是车道 |
| `PlanHistory`（`cb_planning/src/lib.rs:76-80`） | `gestures: CHashMap<GestureID, VersionedGesture<GI>>`；`steps: CVec<StepID>` | 已提交世界的手势时间线 |
| `Project`（`:231-236`） | `undoable_history: CVec<Plan>`；`ongoing: Plan`；`redoable_history: CVec<Plan>` | 每个编辑项目一套撤销栈 |
| `PlanResult`（`:474-478`） | `prototypes: CHashMap<PrototypeID, Prototype<PK>>`；`grid: PrototypesSpatialGrid<PK>` | 推导结果 + 100m 空间索引 |
| `PrototypesSpatialCell`（`:356-360`） | `content_hash: PrototypeID`；`members: CVec<PrototypeID>`（有序） | 差分剪枝单元 |
| `ActionGroups`（`:702-703`） | `CVec<IndependentActions>`（`CVec<Action>`） | 固定顺序 `[Destruct, Morph, Construct]` |
| `Construction<PK>`（`cb_planning/src/construction/mod.rs:47-58`） | `id`；`constructed: CHashMap<PrototypeID, CVec<ConstructableID<PK>>>`；`pending_constructables: CVec<ConstructableID<PK>>`；`queued_action_groups: ActionGroups`；`new_prototypes: CHashMap<PrototypeID, Prototype<PK>>` | 单例施工调度器 |
| `Time`（`cb_time/src/actors/mod.rs:17-23`） | `id: TimeID`；`current_instant: Instant`；`sleepers: CVec<(Instant, SleeperID)>`（`-t` 升序）；`speed: u16` | 唯一时钟 |
| `Log`（`cb_util/src/log/mod.rs:21-26`） | `id`；`entries: CVec<Entry{topic_start, message_start, message_len, level, from}>`；`text: CString` | 无界持久化 |
| `Building`（`land_use/buildings/mod.rs:63-72`） | `id`；`units: CVec<Unit(Option<HouseholdID>, UnitType)>`；`lot: Lot`；`location: Option<PreciseLocation>`；`style: BuildingStyle`；`being_destroyed_for: COption<CBConstructionID>`；`started_reconnect: bool` | 入住/拆除状态机 |
| `BuildingGeometry`（`architecture/mod.rs:38-42`） | `meshes: HashMap<BuildingMaterial, Mesh>`；`props: HashMap<BuildingProp, Vec<Instance>>` | 客户端生成物 |
| `ConfigFileWatcher<CD>`（`cb_util/src/config_manager/mod.rs:77-84`） | `id`；`target: ConfigManagerID<CD>`；`file: CString`；`state: External<Option<ConfigFileWatcherState>>`（server） | 热重载 |

### 7.2 常量与规模数字总表

| 常量 / 数字 | 值 | 位置 |
|---|---|---|
| `TICKS_PER_SIM_SECOND` / `TICKS_PER_SIM_MINUTE` | 3 / 180 | `cb_time/src/units.rs:1-2` |
| `MICROTRAFFIC_UNREALISTIC_SLOWDOWN` | 6.0（有效 dt = 1/18 s） | `microtraffic/mod.rs:44` |
| `TRAFFIC_LOGIC_THROTTLING` / `PATHFINDING_THROTTLING` | 10 / 10 tick | `microtraffic/mod.rs:151-152` |
| 红绿灯槽长 | 30 tick = 10 模拟秒 | `microtraffic/mod.rs:262, 268, 274` |
| IDM 参数 | `s0=4.0`，`car_length=4.0`，`a=0.4`，`b=0.4`，`delta=4.0`，`max_decel=-5.0`，`v0=8.0`（Trip 写死） | `intelligent_acceleration.rs:3-35`；`trip/mod.rs:145` |
| IDM 安全时距 T | 跟车 2.0；障碍 3.0；红灯 2.0；SwitchLane 1.0 | `microtraffic/mod.rs:312, 325, 337-345, 590` |
| 红灯停车线 | `length + 2.0` | `microtraffic/mod.rs:340` 附近 |
| `MIN_SWITCHING_LANE_LENGTH` | 6.0 m | `transport_planning/mod.rs:509`（使用处；常量定义在 `dimensions.rs`） |
| 变道横向速度上限 | `velocity / 12` | `microtraffic/mod.rs:610-625` |
| `LANE_CHANGE_COST_LEFT / RIGHT` | 5.0 / 3.0 | `road_pathfinding/mod.rs:136-137` |
| `IDEAL_LANDMARK_RADIUS` / `MIN_LANDMARK_INCOMING` / `ROUTING_TIMEOUT_AFTER_CHANGE` | 3 / 3 / 15 | `pathfinding/mod.rs:350-352` |
| 地标选举门槛 | 前驱数 ≥ 3 且非路口车道 | `pathfinding/mod.rs:53`；`road_pathfinding/mod.rs:34-36` |
| `ASSUMED_AVG_SPEED`（经济估算） | 10.0 m/s | `economy/market/mod.rs:195` |
| `PROTO_SPATIAL_GRID_CELL_SIZE` | 100.0 m | `cb_planning/src/lib.rs:362` |
| `DECISION_PAUSE` / `N_TOP_PROBLEMS` / `UPDATE_EVERY_N_SECS` | 200 tick / 5 / 4 s | `economy/households/mod.rs:39-41` |
| `LANE_CONNECTION_TOLERANCE` | 0.1 | `transport/construction/mod.rs:179`（使用处；定义在 `dimensions.rs`） |
| 建筑连接重试 | 10 模拟分钟 | `land_use/buildings/mod.rs:82-86, 225-229, 254-258` |
| 客户端帧率上限 / 服务端 | rAF / 120 FPS | `cb_server/main.rs:106`；`cb_server/init.rs:221-227` |
| 速度档位 | 0，1，2，4，8，16，32 | `cb_browser_ui/src/time_browser/Time.js:18-28` |
| 预分配规模提示 | 车 600,000；植被 100,000；网格组 2000 | `transport_browser/mod.rs:64`；`vegetation/mod.rs:110`；`transport_browser/mod.rs:51-53` |
| 网络参数 | batch 500,000 B；ok-turn-dist 2/10/30；skip-ratio 5；skip 上限 100 | `cb_server/init.rs:82-105`；`cb_server/main.rs:102` |
| WASM 栈（Win 服务端） | 32 MB | `cb_server/init.rs:121-135` |
| 工具链 | Rust nightly-2020-03-10，cargo-web 0.6.24 | `repo_scripts/tooling.js:4-6` |

### 7.3 迁移到自研 WorldBox-like 的设计建议

WorldBox 类游戏（大量无个体差异的移动体、格子化世界、可随时暂停/倍速、需存档、桌上量级实体）与 Citybound 的差异在于：不需要「每辆车真实路径博弈」，但「大量值实体 + 单线程确定性 + 存档」的骨架可复用。按优先级给出：

**Must（直接决定能否支撑规模与正确性）**
1. **车=值，路/格=宿主**。把移动体放进「段」的连续数组里（`CVec<LaneCar>` 式），只让「段」成为被调度的对象；移动体之间用排序后的一维相对位置（前车/障碍）而非全局空间查询。WorldBox 可把「段」换成「格子边/城际路」，车仍是 `(entity_id, pos, vel, dest, next_hop_idx)` 纯值。
2. **相位错峰**。`ticks % N == instance_id % N` 做重计算门控，轻量积分每 tick 做、重决策每 N tick 做；邻接数据推送提前 1 tick 对齐对端相位。这是单线程下把成本摊平的最便宜手段。
3. **分阶段施工 + 完成屏障**。把「拆除 → 变形 → 新建」写成有序动作组，每次只启动一组并等所有被创建者回报 `action_done` 才进入下一组（`cb_planning/src/construction/mod.rs:136-160`）。**但必须加超时/重试**（见避坑 #10），否则一个卡住的实体冻结整个计划链。
4. **内容寻址的原型 ID + 空间格差分**。移动/领地修改产生新原型 ID（哈希含「手势 UUID + 步骤 ID + 几何 bits」），再按固定格（100m）对有序成员列表做归并 diff（`cb_planning/src/lib.rs:424-472`），把「重算全量」与「只同步/施工变化」分离。WorldBox 可把格缩到 8~16 tile。
5. **客户端只收增量 / 上传 KnownState 游标**。把「客户端已知内容」编码成可比较的小结构（前缀哈希或版本号，而非 Citybound 那样每帧 clone 整张网格），服务端回 `drop/add` 差量；每帧全量上传/全量下发是 Citybound 的空间与带宽痛点。
6. **确定性随机只吃 `(实体/地块 ID, 字段名 ident)`**。外观、植被、行为多样性全部 `seed((entity_id, ident))`，保证读档/客户端重建一致；同时允许多字段共享 ident 形成有意联动（Citybound 的 `fenceGapPoint` 技巧）。
7. **统一的模拟时钟与「事件唤醒」**。所有周期行为走 `Temporal::tick` 广播 + `Sleeper::wake_up_in(Ticks)` 延迟队列；不要用真实墙钟或每实体一个 timer。实现时把 `wake_up_in` 语义定义为「N tick 后」并写单测锁死（Citybound 的严格 `<` 导致 k+1 才醒）。
8. **所有经济/任务时长与交通时长同源**。Citybound 的 `ASSUMED_AVG_SPEED=10` 与车辆 8 m/s + 6× 慢放脱节（约 7.5× 偏差）是「两个时钟」的典型反例；WorldBox-like 若做商队/军队，应直接用「移动速度 × 距离」并考虑拥堵系数，把总时长写进一笔账。

**Should（决定可维护性与手感）**
9. **landmark 式分层路由**适合「稀疏节点 + 大量局部边」的图（城际道/航线）；WorldBox 的陆地格子路可退化为「区域出口表 + 局部贪心」，不要一开始就上每实体 Dijkstra；但必须加跳数上限与路由撤销的「来源检查」（`learned_from`）以及「道路变化后统一延迟重算」（`ROUTING_TIMEOUT_AFTER_CHANGE` 思路）。
10. **数据驱动的程序化外观 DSL**：`Variable{min,max,ident}` / `Choice(…, ident)` / 名字引用 `RuleRef` 足够表达 Citybound 的房屋；把「同 ident 同值」写进规范。修正 Citybound 的楼层规则的三个 bug，且把 `Random` 上界语义在文档中写死（避免 `Random(1,2)` 恒取 1 的坑）。
11. **客户端生成纯函数外观**（几何 = `f(实体, 规则)`），服务端只存最小空间占用（footprint 面积）用于碰撞/植被排除；规则热重载时按「受影响实体」局部重建，而非像 Citybound 一样每条变更广播全城重建。
12. **存档：周期快照 + 原子替换**。Citybound 的「Actor 堆直接 mmap」很酷，但要求所有类型 POD/相对指针，且崩溃半写会坏档、版本号只警告不迁移；WorldBox-like 建议每 N 秒/重大操作后写临时文件再 rename，头部带 schema 版本号并做向前迁移，而不是 mmap 直写。若确实要用 mmap，至少加双缓冲/superblock 校验。
13. **前端 WASM 与 JS 的接口自动生成/校验**。Citybound 的 `#[js_export]` 手写 + TS 手写 `CBRustAPI` 导致四个导出漂移、调用即崩；用 wasm-bindgen 或从 Rust 导出的类型定义生成 TS 即可根除。
14. **配置热重载必须容错**：解析失败保留旧配置并上报，不 panic；删除条目要广播 `None`；`notify` 事件合并后再一次性替换；每次变更只重算依赖它的实体。

**Nice（有余力再做）**
15. **WASM 同构 UI Actor**：客户端跑同一套消息/状态机、从服务端镜像少量 Actor（Citybound 的 `BrowserTransportUI` 本地缓车道与车）。WorldBox-like 的实体量小，直接「服务端权威 + 增量推送」更简单。
16. **多端同步 lockstep**：`ok_turn_dist/skip_ratio` 的自适应跳步（服务端 `main.rs:97-104` 的 `skip_turns = should_skip.min(100)`）适用于弱网多人；单机可不做。
17. **调试工具**：网格化 `plan_grid`、随机刷车 `spawn_cars`、日志拉取 `get_newest_log_messages` 的「一键压测」接口值得保留，但应做成脚本化 benchmark 而非藏在 `debug` 里。

### 7.4 证据化避坑清单（按严重度）

**P0：会直接丢数据、卡死或崩溃**

| # | 问题 | 证据 |
|---|---|---|
| 1 | `Log::get_after` 的 `self.entries.len() - max_diff as usize` 在条目数 < 500 时 usize 下溢：debug 构建 panic；release 回绕成巨大值，`effective_last >= len`，**一条日志都不发**；客户端每 300ms 用 `max_diff=500` 拉日志，WASM release 下日志面板空到 500 条为止 | `cb_util/src/log/mod.rs:69-89`（`:76`）；`cb_browser_ui/src/debug/mod.rs:124-142`（`:137-142`）；`debug/Debug.js:33` |
| 2 | `Log` 的 `entries`/`text` 无上限持久化增长；高频 `debug` 路径（`Construction pending`、路由失败 `warn`、`Lane::tick` 等）持续写入，存档随运行时间线性膨胀 | `cb_util/src/log/mod.rs:21-26, 48-67`；`cb_planning/src/construction/mod.rs:136-160` 每 tick 的 `debug` |
| 3 | `PlanManager::implement` 先从 `projects` `remove` 项目，再算 `calculate_result`；`Err` 分支只写 `error` 日志、**不把项目放回** → 一次几何失败的提交会让用户项目凭空消失 | `cb_planning/src/plan_manager/mod.rs:76-107` |
| 4 | 前端 4 个被 TSX 调用的 WASM 导出在 Rust 侧不存在：`move_gesture_point`、`insert_control_point`、`split_gesture`、`set_n_lanes`；`citybound.tsx` 的接口声明把它们「藏」到运行时 | `citybound.tsx:62-73`；`ControlPoints.tsx:12`；`InsertControlPointInteractable.tsx:11`；`SplitControlPointInteractable.tsx:10`；`ChangeNLanesInteractable.tsx:11`；`planning_browser/mod.rs:21-135`（仅 9 个 `js_export`） |
| 5 | `PlanningMenu.tsx` 的 `undo` 回调引用未定义的 `oldState` 与 `update` → 在项目打开时按撤销键抛 `ReferenceError` | `planning_browser/PlanningMenu.tsx:30-47` |
| 6 | `ConfigFileWatcher::reload` 对文件缺失/ YAML 解析错误 `expect` → 模拟线程 panic；配置文件被编辑器保存为半写状态时可能命中；`notify` 监听的是整个文件 | `cb_util/src/config_manager/mod.rs:102-113`（`:109`）、`:121-136` |
| 7 | `ConfigManager::update_all_entries` 不广播被删除的条目（源码 `TODO: handle disappearing entries?`）→ `ConfigUser.local_cache` 残留旧规则；新客户端却拿不到 | `cb_util/src/config_manager/mod.rs:47-57` |
| 8 | 建筑规则 YAML 若把 `n_floors` 调成 `Random` 允许 ≥2 且 `floor_rules.len()==1`，`CorpusRule` 的 `len() - 2` usize 下溢（debug panic）；当前因 `Random(1,2)` 上界排他而未触发 | `architecture/language.rs:299-313`；`modding/architecture_rules.yaml:82-95`；`language.rs:31` |
| 9 | `VacantLot::morph` 是 `unreachable!()`，只靠 `LotPrototype::morphable_from`「两边都非 Vacant」的约定护栏；改动约定即 panic | `land_use/vacant_lots/mod.rs:342-349`；`land_use/construction/mod.rs:28-33` |
| 10 | `Construction` 无超时：`pending_constructables` 永不空则整个队列卡死；`Building::destruct` 要等所有住户移除才 `action_done`，任一住户卡住/不销毁则全城施工队列停摆；拆楼请求后该建筑仍可接新住户？——`try_offer_unit` 检查了 `being_destroyed_for.is_none()`（`buildings/mod.rs:103-131`），所以不会；但住户「来不及迁出」无兜底 | `cb_planning/src/construction/mod.rs:136-160`；`land_use/buildings/mod.rs:192-204, 135-150` |

**P1：逻辑错误、泄漏与明显错位**

| # | 问题 | 证据 |
|---|---|---|
| 11 | `Lane::destruct` 调 `self.unbuild(report_to, world);` 后**丢弃返回值**并固定返回 `Fate::Live`；`unbuild` 在无邻居时已 `finalize` 并返回 `Fate::Die` → 该车道 Actor 不被 kay 回收，继续每 tick 收广播（泄漏）`[推断]`。`SwitchLane::destruct` 同样 | `transport/construction/mod.rs:87-90`（Lane）、紧邻的 SwitchLane `destruct`；`:422-429`（unbuild 的返回） |
| 12 | 拆一条车道会对其每个邻居调用 `neighbor.disconnect(self.id)`，而 `disconnect` 里 `cars.drain()` 把**邻居车道上的所有车**以 `HopDisconnected` 判死——不是只影响被拆车道上的车；`disconnect_switch` 同理。一次编辑可能清空一整片道路上的交通 | `transport/construction/mod.rs:343-365, 367-388`；`unbuild` 调用处 `:390-413` |
| 13 | `PlanHistory::and_then` 在内层手势循环里 `history.steps.push(plan.step_id)`：N 个手势的 Plan 会把同一 `step_id` 推 N 次；`new()` 的空计划推 0 次。当前每手势一步掩盖了它，`steps` 长度/前缀 diff 语义已脆弱 | `cb_planning/src/lib.rs:91-104`（`:99`） |
| 14 | `Project::update_for` 首分支把 `known_first_redoable.is_none()` 写了两次，漏判 `known_last_undoable`；因 `known_ongoing` 恒为 Some 进入死分支，暂未发作 | `cb_planning/src/lib.rs:298-303` |
| 15 | `PrototypesSpatialGrid::add_protoype` 新建格子的 `content_hash = from_influences(proto.id)`，而更新/删除用 `from_influences(&members)`：单成员格子在「新建」与「后续」两路径哈希不同 → 差分总走慢路径（结果正确、性能受损）`[推断]`；函数名亦拼写为 `add_protoype` | `cb_planning/src/lib.rs:385-421`（`:389/:398/:421`） |
| 16 | 客户端预览对 `Morph` 不显示：drop 侧按旧 id 查、`corresponding_action` 的 Morph 却按 new id 匹配；add 侧能命中 Morph 但 `is_construct()` 为 false | `cb_planning/src/lib.rs:664-670, 710-743`；`cb_browser_ui/src/planning_browser/mod.rs:391-511` |
| 17 | `Lane::morph` / `SwitchLane::morph` 是空操作（只 `action_done`），几何变化实际从不走 Morph | `transport/construction/mod.rs:79-86, 93-99` |
| 18 | `HouseholdCore::on_tick` 周期是 `UPDATE_EVERY_N_SECS * 3 = 12` tick（= 4 模拟秒），却传 `Duration(12)`（12 模拟秒），而各 household 的 `decay(dt)` 用 `dt.as_days()` 缩放 → 衰减/增长速率偏快 3 倍 `[推断]` | `economy/households/mod.rs:41, 745-752`；如 `household_kinds/bakery/mod.rs:101-116` |
| 19 | `Bakery::decay` 对 `BakedGoods/Flour/DairyGoods` 全部用 `+=`（连原料都增加），疑似把「产量」当「衰减」写反了符号 `[推断]` | `economy/households/household_kinds/bakery/mod.rs:101-116` |
| 20 | `Household::top_problems`：`graveness = -amount * importance`，过滤 `graveness > 0.1` 只留下「库存为负（赤字）且权重 > 0.1」的资源；随后按 graveness **升序** `sort_by_key(OrderedFloat(i))` 再 `truncate(5)` → 保留的是 5 个**最不紧急**的赤字，疑似排序方向反了 `[推断]`（主报告对符号的理解也需要校正，见 §7.5） | `economy/households/mod.rs:60-62, 244-263` |
| 21 | 换道触发条件 `car.position > start && car.position > end - 300.0` 的 `300.0` 魔数：对短于 300m 的变道带等价于「只要进入 start 就进 SwitchLane」，对长变道带则要求接近末端才换道；且 `end - 300.0` 语义上不是「进入变道区」 | `transport/microtraffic/mod.rs:404-416` |
| 22 | `Lane::finalize` 以 `&self` 只做 `action_done` + 结束车上 Trip + 通知 attach 建筑；`unbuild` 的 `switch_lane.disconnect(self.id)` 与 `lane.disconnect(self.id)` 调用的是**对端**的 `disconnect`（对端会 drain 自己全部车，见 #12），而被拆者自己的车要等 `finalize` 才以 `LaneUnbuilt` 结束 | `transport/construction/mod.rs:390-464` |
| 23 | 经济行程估算 `ASSUMED_AVG_SPEED=10.0` 对真实车 `max_velocity=8.0` 且微交通 dt 再 ÷6：自由流下真实模拟耗时 `6·d/8 = 0.75d` 模拟秒，而估算 `d/10 = 0.1d` 模拟秒，**偏乐观约 7.5 倍** `[推断]`；另有 `// TODO: adjust resources to incorporate travel costs` 未做 | `economy/market/mod.rs:194-214`（`:195`, `:204`）；`trip/mod.rs:145`；`microtraffic/mod.rs:44, 250` |
| 24 | 信号灯 `yellow_to_green` / `yellow_to_red` 两个字段全仓只写不读，绿灯无黄灯过渡；新接入车道靠每 tick 重发补齐（作者自注 hacky） | `microtraffic/mod.rs:21-25, 257-284`；`lane/connectivity.rs:39-42` |
| 25 | `Time::wake_up_in` 严格 `<` 使 `Ticks(k)` 实际在 k+1 tick 后唤醒；`Time.sleepers` 无取消接口，重复 `wake_up_in` 会插入重复条目（如 `TripCreator::add_lane_for_trip` 每新增一条车道就插一个 sleeper） | `cb_time/src/actors/mod.rs:42-54, 58-67`；`trip/mod.rs:209-215` |
| 26 | `TripCreator::wake` 用 `rand::thread_rng().shuffle` 而非确定性种子 RNG，随机车流不可复现；`DEBUG_MANUALLY_SPAWN_CARS=false`，`manually_spawn_car_add_lane` 经 `cb_browser_ui/src/debug/mod.rs:63-68` 的 `spawn_cars(tries)` 每 lane 广播调用，`Lane` 侧只接受非路口车道 | `trip/mod.rs:218-238, 240-249`；`debug/mod.rs:63-68` |
| 27 | 路由 `distance_hops: u8`、`outgoing_idx: u8`：跳数超过 255 回绕可被误判为「≤3 跳」而接受；每条车道交互数上限 255（实际不会触达）`[推断]` | `pathfinding/mod.rs:120-171, 336-342`；`lane/connectivity.rs:5-9` |
| 28 | `OCC_VEG_CELLS` 是 `static mut`：自然生长噪声只在第一次调用时用当时 gesture 的 `gesture_id` 与种子生成一张 100×100 格位图并缓存到进程全局，之后所有 gesture/新地图都复用同一张，且从不释放；忽略后续 `Random` 种子与每个 gesture 的意图 | `environment/vegetation/mod.rs:103, 168-197` |
| 29 | `MEMOIZED_BANDS_OUTLINES`：填充 `get_or_insert_with` 的代码被注释（`:256, :267`），但 `unbuild` 仍 `unsafe` 取 `&self` 的该表并 `remove`（`:416-420`）；表恒为空，删除无副作用，但留下未使用的 `static mut` 与 unsafe 块 | `transport/construction/mod.rs:132, 256, 267, 416-420` |
| 30 | `BrowserTransportUI::on_lane_destructed` 不清理 `car_instance_buffers`，被拆车道最后的车辆实例永远残留在每帧拼接里（幽灵车）`[推断]`；每帧 `require("../../../src/colors")` 重新取色、`Vec::with_capacity(600_000)` 重新分配 | `cb_browser_ui/src/transport_browser/mod.rs:59-97, 168-225, 227-238` |
| 31 | `BrowserLandUseUI::on_config_change` 每次配置变更先广播全量 `get_render_info`，而 `update_all_entries` 每条目广播一次 → 保存一次 YAML 触发「条目数 × 全城建筑重建」；有 `TODO: make this more specific` | `cb_browser_ui/src/land_use_browser/mod.rs:47-63`；`cb_util/src/config_manager/mod.rs:47-57` |
| 32 | 拆楼/拆路期间 `Construction` 每 tick 打 `debug("Construction pending")`，结合日志无界（#2）会刷爆日志 | `cb_planning/src/construction/mod.rs:146-155` |
| 33 | `HouseholdCore::stop_task` 在 `InTrip(trip)` 时 `trip.finish(ForceStopped)` 并「复用失败回调」，但 `Trip::finish` 对 `ForceStopped` 不打 warn 且 `TripFate` 只有 `location_now: None`；若此时车仍在车道上，车的副本（`LaneCar`）靠 `trip_result` 回调里的 `Household` 状态迁移管理，若该回调因 Trip 已提前 `Die` 未触发，状态机可能悬空 `[推断]`（未验证 listener 与车清理的先后） | `economy/households/mod.rs:703-718`；`trip/mod.rs:70-105` |
| 34 | 服务端 `main.rs:74-77` 称「随时可停，存档安全」而 panic hook `init.rs:177` 称「崩溃很可能已损坏存档」，两者矛盾；仓库内无 fsync/事务代码 | `cb_server/main.rs:74-77`；`cb_server/init.rs:176-179` |

**P2：性能与代码卫生（不影响正确性但决定天花板）**

- 建路 `Lane::spawn_and_connect` 对每条新车道`LaneID::global_broadcast(world).connect(...)`，每条已有车道比较两端点 → 建 n 条道路 O(n²) 消息（`transport/construction/mod.rs:144-156`；所有手写 `global_broadcast(` 29 处、`global_first(` 18 处、`local_first(` 18 处、`local_broadcast(` 1 处）。
- `add_car` 线性找插入点（`microtraffic/mod.rs:202-212`）、`SwitchLane` 每车 O(n) 找后车（`:552-557`）、`overlap` 检查两两车道（`transport/construction/mod.rs:234-322`）都是 O(n) 起步。
- `Time::progress` 每帧 `speed` 次全局广播；`speed=32` 时每帧 32 轮 `TemporalID::global_broadcast(world).tick`，每条车道每 tick 至少一条消息。
- `as_known_state` 每帧 clone 整张原型网格 + 整条 `steps`（§5.3）；`FrameCounter.elapsed_ms_collected` 收集后从未消费（`cb_server/init.rs:195-219`）。
- 路由消息：每次路由变化独立向每个前驱发一条 `on_routes` 消息（带整表 `routes` 的 clone），无合并（`pathfinding/mod.rs:90-95`）；`routing_timeout` 15 相位虽有防抖但每相位只减 1。
- `ConfigFileWatcher` 每 tick `try_recv`，但 `speed` 高时一帧 32 次空转轮询；无 `Tuning` 线程调参入口。
- 仓库无任何 `#[test]`/benchmark/CI 测试步骤（`CONTRIBUTING.md` 提到手工测试流程），所有行为只能靠读码；`repo_scripts/tooling.js:4-6` 锁定 nightly-2020-03-10 与 cargo-web 0.6.24，导致现代工具链必须重写构建。

### 7.5 对主报告的校正与补充

1. **「YAML 规划规则树」只用于建筑外观，不参与规划推导**。规划推导（`PlanningLogic::planning_step_functions` → `calculate_result`）是 3 个 Rust 纯函数硬编码的线性管线（`cb_simulation/src/planning/mod.rs:19-25`；`cb_planning/src/lib.rs:753-777`）；YAML（`modding/architecture_rules.yaml`）只服务 `BuildingStyle::FamilyHouse` 的程序化几何，其余 5 种风格硬编码在 `architecture/mod.rs:99-360`。所谓「规则树的推导（deduction）/增量」在规划层并不存在；规划层的「增量」只有 `PrototypesSpatialGrid::difference` + `actions_to` + `KnownState` 差分。
2. **信号灯的相位时长不是固定值**，而是「该相位所含连接车道原型数 × 10 模拟秒」（`intersection_connections.rs:352` 的 `phases[iteration].1 = current_lanes.len()` + `microtraffic/mod.rs:262` 的 `(ticks/30) % len`）；`yellow_to_green/yellow_to_red` 为死字段，没有黄灯过渡（§1.4）。
3. **`Household::top_problems` 的极性**：主报告称「graveness 越负越靠前」有误。`graveness = -amount * importance`（`households/mod.rs:60-62`），过滤 `> 0.1` 后只剩正值（即 `amount < 0` 的赤字）；`sort_by_key(OrderedFloat(i))` 升序 + `truncate(5)` 取到的是最小正值（最不紧急），排序方向疑似写反（`[推断]`，`households/mod.rs:244-263`）。
4. **「规模数字 600,000 / 100,000」不是运行上限**，只是 `Vec::with_capacity` 的预分配提示：`600_000` 在 `BrowserTransportUI::on_frame` 每帧新建的临时 `car_instances`（`transport_browser/mod.rs:64`），`100_000` 在植被原型计算（`environment/vegetation/mod.rs:110`）。仓库内没有基准测试可给出实际吞吐。
5. **经济行程估算的偏差量级**：`ASSUMED_AVG_SPEED=10.0` 对车 `8.0 m/s` 且微交通 `dt/6` 慢放，自由流下约 **7.5 倍偏乐观**（`distance/10` vs `0.75·distance` 模拟秒；`economy/market/mod.rs:195, 204`；`trip/mod.rs:145`；`microtraffic/mod.rs:44`）。
6. **WASM 导出缺口**：`planning_browser` 只有 9 个 `js_export`，TSX 调用的 `move_gesture_point`/`insert_control_point`/`split_gesture`/`set_n_lanes` 均不存在；另有 `PlanningMenu.tsx:30-47` 的未定义变量与 TSX 错误导入路径（§5.1）。
7. **`Log::get_after` 下溢**：日志不足 500 条时 release 不返回任何日志，debug 直接 panic（`cb_util/src/log/mod.rs:76`；`cb_browser_ui/src/debug/mod.rs:137-142`），主报告若只把它当普通日志 actor 会漏掉这一必现缺陷。
8. **`Lane::destruct` 丢弃 `unbuild` 的 `Fate::Die`**（`transport/construction/mod.rs:87-90`）、**`PlanManager::implement` 失败丢项目**（`plan_manager/mod.rs:76-107`）、**`PlanHistory::and_then` 重复推 `step_id`**（`cb_planning/src/lib.rs:91-104`）等均为主报告未列的缺陷（§7.4 P0/P1）。
9. **信号/障碍物错峰的精确相位**：除 `ticks % 10 == instance_id % 10` 外，跨车道障碍物推送用的是 `(ticks + 1) % 10 == partner.instance_id % 10`（`microtraffic/mod.rs:448-450, 694-716`），即「提前一 tick 推给对端」，不是同一相位。
10. **时间语义**：滑块 0 暂停 / `2^(x-1)` 最大 32×（`cb_browser_ui/src/time_browser/Time.js:18-28`），`Time::progress` 每帧循环 `speed` 次 tick（`cb_time/src/actors/mod.rs:35-56`）；模拟不与真实时间对齐。
11. **`PlanResult::as_known_state` 是整张网格 clone**（`cb_planning/src/lib.rs:570-574`），每帧上传/比对，并非「轻量指纹」——这是与「增量同步」字面印象最大的出入。
12. **`PrototypesSpatialGrid` 新建格子哈希不一致**（`:398` vs `:389, :421`）与拼写 `add_protoype`（`:385` 定义、`:770` 调用）为事实。

### 7.6 未验证项与边界

- **kay 内部语义**：`Fate::Live/Die` 的回收时机、`add_handler` 最后一个 `bool` 参数含义、消息队列是否分本地/网络两队列、`Tuning` 字段、`World::send` 是否同步、`Networking` 的 `ok_turn_dist/skip_ratio` 算法、`world.local_broadcast::<T>()` 的 swarm 行为、`RawID` 的 `version/machine` 位的过期判断——`kay 0.5.1` 源码不在仓库，相关结论均标 `[推断]`。
- **`compact` / mmap 文件布局**：是否每 Actor 一文件、是否 fsync、`new_mmap_persisted` 的分块策略、崩溃半写行为——不在仓库。
- **`rand 0.6` 的 `gen_range` 上界排他**、`SeedableRng` 对 `seed()` 的细节——依据 rand 0.6 公共 API 语义，标 `[推断]`。
- **`HouseholdCore::stop_task` 与 Trip 清理的竞态**（P1 #33）未通过运行验证。
- **`SwitchLane::unbuild` 的精确行号与分支** 只核到 `transport/construction/mod.rs:617-683`；其 `disconnect` 对端确认路径未逐行展开。
- **`Debug.js` 的 React 渲染**与 `Stage.js`/`monet` 渲染管线只读到调用点，未追图形正确性。
- 仓库不存在测试/基准，所有「吞吐/规模」结论来自常量、预分配与调用结构，不是实测。

---

*全文完。所有 `路径:行号` 锚点均以仓库 `repos/19-citybound/` 为根、相对路径书写；`kay_auto.rs` 行号以本快照生成文件为准（重新生成可能变化）。*
