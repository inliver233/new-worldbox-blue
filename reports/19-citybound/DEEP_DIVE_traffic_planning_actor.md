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

换道不是「瞬间改 `next_hop_interaction`」，而是规划期把两条相邻同向、重叠长度 > `MIN_SWITCHING_LANE_LENGTH (6.0)` 的车道中间生成一条 `SwitchLane` 车道（`transport_planning/mod.rs:455-527`：两条带 `±(0.5·LANE_DISTANCE + 0.5·SWITCHING_LANE_OVERLAP_TOLERANCE)` 偏移的 Band 做 `AreaEmbedding(30.0)`，取同时含 Left 与 Right 标签的唯一片段）。`SwitchLane` 构造后：

- `connect_switch_to_normal`（`transport/construction/mod.rs:526-616`）把 `SwitchLane` 起点/终点投到普通车道路径上（容差 `MAX_SWITCHING_LANE_DISTANCE = 0.6·LANE_DISTANCE`；起点贴近、终点在 3m 内），记录 `connectivity.left/right = Option<(LaneID, start_on_other, end_on_other)>` 及分段距离映射 `left_distance_map/right_distance_map: CVec<(N, N)>`。随后给左右两条目标车道各加一个 `Interaction::Switch { via, to, is_left, start, end }`：左车道得到 `to = right, is_left = false`，右车道得到 `to = left, is_left = true`（`:587-613`）。路由代价里 `LANE_CHANGE_COST_LEFT = 5.0`、`LANE_CHANGE_COST_RIGHT = 3.0`（`road_pathfinding/mod.rs:136-137`），左变道更贵。
- `LANE_CHANGE_COST` 的 `successors()` 方向是「从左车道经 Switch 到右车道」记 `is_left=false` 的代价（右变道 3.0），`predecessors()` 反向（`road_pathfinding/mod.rs:48-90`）。
- 源头车道把车交给 `SwitchLane` 的条件（`microtraffic/mod.rs:406-415`）：`position > start && position > end - 300.0`。`add_car` 时用 `interaction_to_self_offset(car.position, from_left)` 在分段线性映射表上把「源车道弧长」换算到「SwitchLane 弧长」，并把横向状态初始化为 `switch_position = ±1.0`（`from_left` 时为 -1）、`switch_velocity = 0`、`switch_acceleration = 0.3·(∓1)`（`microtraffic/mod.rs:468-498`；`lane/mod.rs:75-123`）。
- 每 tick 的横向积分（`microtraffic/mod.rs:616-626`）：`switch_position += dt·switch_velocity; switch_velocity += dt·switch_acceleration`，并把横向速度钳到 `|switch_velocity| ≤ velocity / 12`（约 4.8° 的等效侧偏角）。
- 危险取消（`:549-613`）：在 `do_traffic` 里对本开关车道内的车依次检查：下一辆车（O(n) `find`）、左/右车道障碍物（若 `switch_position < 0.3 || switch_acceleration < 0.0` 才看左；右反之），任一障碍物位置 `< car.position + 0.1` 即标 `dangerous=true` 并忽略之（`filter_map` 返回 `None`），否则用 `IDM(T=1.0)` 取 min；另外加一条「终点前收敛」约束 `switch_before_end_velocity = (length + 1.0 - position) / 1.5`，`switch_before_end_acceleration = 该速度 - car.velocity`，与 IDM 结果取 min。若 `dangerous && !cancelling`，把 `switch_acceleration` 取反并置 `cancelling = true`，即**放弃变道、退回原车道**。
- 完成/退回（`:645-735`）：`switch_position > 1.0` 或（越过终点且纵向加速度 > 0）→ 交给右车道；`< -1.0` 或（越过终点且加速度 ≤ 0）→ 交给左车道；交接时用 `right_start + self_to_interaction_offset(position, false)` 把 SwitchLane 弧长换回目标车道弧长。目标车道以 `add_obstacles` 方式收到 SwitchLane 里「偏向我方」的车（`:694-734`，同样 `(ticks+1) % 10 == 目标车道 instance_id % 10` 相位对齐）。
- 渲染上的横向位移：`position2d + 2.5 · direction.orthogonal_right() · switch_position`，方向向量叠加 `0.3 · switch_velocity`（`transport/ui/mod.rs:120-144`）。

`SwitchLane` 在数据模型上是一个独立的 Actor（`SwitchLaneID: Into<LaneLikeID>` 通过 `from_raw` 强转），`kay_auto.rs:105-128` 显示 `LaneID` 与 `SwitchLaneID` 都转成同一个 `LaneLikeID`、`TemporalID`，所以普通车道和变道带可以共用 `add_car`/`add_obstacles` 接口（`LaneLike` trait）。

### 1.6 路口连接与冲突交互

路口里的物理连接由三类 `Interaction` 组成（`cb_simulation/src/transport/lane/connectivity.rs:30-54`）：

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
