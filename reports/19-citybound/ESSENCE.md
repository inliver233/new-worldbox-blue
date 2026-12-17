# 19-citybound 精华提炼卡（ESSENCE）

> 每条 = 机制（带锚点）+ 为什么有效/设计洞察 + 可迁移模式（数据结构/接口/伪代码）+ 适用边界与代价 + 对自研 WorldBox-like 的落点。所有锚点相对 `repos/19-citybound/`，均已核对行号。

### 精华 1：声明式规划历史 → 纯函数推导 → 差分动作 → 分阶段施工
- **机制**：玩家编辑写入 `Gesture<GI>`/`Plan`/`PlanHistory`（`cb_planning/src/lib.rs:27-81`），`Project` 持 undoable/ongoing/redoable 三段（`cb_planning/src/lib.rs:230-276`）；`PlanningLogic::calculate_result(&PlanHistory)` 依次跑 `planning_step_functions()`（`cb_planning/src/lib.rs:753-777`），城市实现是道路→分区→植被三步（`cb_simulation/src/planning/mod.rs:19-25`）；`PlanResult::actions_to` 输出 `[Destruct, Morph, Construct]` 三组 `ActionGroups`（`cb_planning/src/lib.rs:489-568`）；`Construction::tick` 仅当 `pending_constructables` 为空才领下一组（`cb_planning/src/construction/mod.rs:136-160`）。
- **设计洞察**：预览、撤销/重做、跨端同步、世界中真实变更共享同一份"推导结果 + 差异"，无需为每种用途另写状态机。推导是纯函数，非法输入在 `AreaError` 层就被拒绝。
- **可迁移模式**：
  ```
  PlanHistory{gestures: Map<GestureID,(Gesture,StepID)>, steps: Vec<StepID>}
  update_for(known) -> {steps_to_drop, steps_to_add, gestures_to_add}   // 首个分歧步骤之后
  calculate_result(history) -> PlanResult{prototypes, grid}
  actions_to(old,new) -> ActionGroups[[Destruct...],[Morph...],[Construct...]]
  ```
- **边界与代价**：每次手势变化全量重算并丢弃预览缓存（TODO：`cb_planning/src/plan_manager/interaction/mod.rs:200-201`）；`morphable_from` 判定粗糙（`cb_simulation/src/transport/transport_planning/mod.rs:144-147`、`cb_simulation/src/land_use/construction/mod.rs:28-33`）。
- **WorldBox-like 落点**：把"玩家/神谕/剧本对世界的命令"统一成可 diff 的 `WorldEdit`，移动端/多端只同步增量与 KnownState；高频演化（人口、天气）仍用常规 ECS 系统，不经过此管线。

### 精华 2：内容哈希 PrototypeID：让"推导结果"可比较、可同步、可复现
- **机制**：`PrototypeID(u64)` 由 `seed(influences).next_u64()` / `seed((self.0, influences)).next_u64()` 派生（`cb_planning/src/lib.rs:632-643`）；道路车道以 `(gesture_id, step_id, offset_i)` 为 influences（`cb_simulation/src/transport/transport_planning/mod.rs:339`）、路口把相交原型 ID 列表与坐标位纳入（`mod.rs:289-298`）、变道带纳入左右车道 ID 与首点坐标（`mod.rs:510-518`）、空置地块纳入 zone 标签与边界点坐标（`cb_simulation/src/land_use/zone_planning/mod.rs:394-414`）；`lot.original_lot_id = seed(influenced_id).next_u32()` 再派生外观随机（`zone_planning/mod.rs:443`；`cb_simulation/src/land_use/buildings/architecture/mod.rs:88, 107`）。
- **设计洞察**：ID 不是"创建顺序"而是"内容身份"，于是差分退化为集合差 `PrototypesSpatialGrid::difference`（100m 单元内容哈希 + 成员有序归并，`cb_planning/src/lib.rs:362-472`），两端重算天然对齐。
- **可迁移模式**：`id = FNV_chain(typed_influences)`；任何影响结果的输入（含上游原型 ID、坐标量化、规则版本）都必须进入 influences；随机用 `seed((entity_id, "var_name"))`。
- **边界与代价**：`uuid()` 用 `thread_rng` 生成 `GestureID`/`StepID`（`cb_util/src/random.rs:42-44`），会话间原型 ID 不稳定；浮点 bit 入哈希对坐标微调敏感；FNV 非加密哈希存在碰撞可能（`[推断]` 概率低）。
- **WorldBox-like 落点**：地图/势力/文明/事件模板用内容哈希做 ID，可直接支撑存档 diff、回放校验、多人同步、Mod 内容寻址；`GestureID` 等编辑标识改为确定性来源（会话+计数器/哈希链）。

### 精华 3：车道 Actor 聚合 `CVec<LaneCar>`：海量个体不逐 Actor 化
- **机制**：车不是 Actor，是 `Lane.microtraffic.cars: CVec<LaneCar>` 的值（`cb_simulation/src/transport/microtraffic/mod.rs:19-27, 79-86`），唯一身份是 `TripID`；`Trip` 只做出行生命周期的 Actor（`cb_simulation/src/transport/pathfinding/trip/mod.rs:16-23, 108-174`）；每 tick 用 IDM 对有序数组做一次线性扫描（`microtraffic/mod.rs:305-357`；`intelligent_acceleration.rs:5-35`），跨车道边界才消息交接（`microtraffic/mod.rs:394-442`）。
- **设计洞察**：把"数量大、交互局部、生命周期短"的个体压成容器内的值，把"交互边界/服务"留作 Actor，兼得数据局部性与解耦。
- **可迁移模式**：
  ```
  ContainerActor { items: CVec<Item{id, pos:f32, vel, max_vel, acc, dest, next_hop:Option<u8>}> }
  tick: if (ticks % N) == (container.instance_id % N) { for i in 0..items.len() { acc[i]=min(IDM(item[i],item[i+1]), IDM(item[i], obstacle)) } }
        integrate all; clamp ordering; handoff if pos > length -> next.add_car(item.offset_by(-start))
  ```
- **边界与代价**：`MICROTRAFFIC_UNREALISTIC_SLOWDOWN=6.0`（`microtraffic/mod.rs:42-44`）说明是观感优先的非真实尺度；`add_car` 线性插入、`SwitchLane` 每车 `find` 为 O(n)/O(n²)（`mod.rs:202-212, 554-557`）；错峰导致邻居状态陈旧 1–10 tick。
- **WorldBox-like 落点**：人口/生物/粒子按"区块/聚落/军队"容器存 SoA 数组，ID 仅保留为全局句柄；百万个体可行性取决于容器内批量系统而非 Actor。

### 精华 4：按实例取模错峰（staggered throttling）+ 排序定时器表
- **机制**：`if (ticks % N) == (instance_id % N)` 做重计算（`microtraffic/mod.rs:254-255, 286-288`；`economy/households/mod.rs:745-752`；`microtraffic/mod.rs:448-451`）；定时任务不轮询：`Time.sleepers: CVec<(Instant, SleeperID)>` 以 `-(t.iticks())` 二分插入、从尾部 pop 到期（`cb_time/src/actors/mod.rs:58-67, 42-53`）；`TaskEndScheduler.task_ends` 同构（`economy/households/tasks/mod.rs:51-89`）。
- **设计洞察**：没有集中调度器也能把工作摊平到多 tick 且相位稳定；定时器表把"每 tick 扫全部实体"变为 O(log n) 插入 + O(到期数) 弹出。
- **可迁移模式**：`phase = hash(instance_id) % N` 而非 `% N == 0` 的全局同步；一次性延时用最小堆/降序数组；严禁在 tick 里遍历所有实体只为了看"谁都到点了"。
- **边界与代价**：行为不是 tick 粒度一致的（玩家可见轻微相位差）；错峰数与 `instance_id` 布局耦合，重构 ID 分配会改变行为；`ticks + 1` 配对假设易碎（`[推断]`）。
- **WorldBox-like 落点**：人口 AI、建筑产出、植被生长、外交思考都可用相位错峰；用最小堆统一管理定时事件。

### 精华 5：分布式 landmark 路由表：世界内局部收敛的寻路
- **机制**：`trait Link` 在每条车道 Actor 内实现 `pathfinding_tick`：三类节点兜底——非路口 lane 可自任 landmark（需 `predecessors().len() >= 3`），其余从后继 `join_landmark` 学位置，仅保留 `hops_from_landmark < IDEAL_LANDMARK_RADIUS(3)` 的路由（`cb_simulation/src/transport/pathfinding/mod.rs:37-65, 135-142, 190-241, 350`）；`on_routes` 只接受更短距离（`99-171`）；`query_routes` 向上游倒推，`forget_routes` 只删 `learned_from == from` 的条目并继续向上游传播（`173-188`）；`routing_timeout = 15` tick 合并拓扑抖动（`25-35, 67-97`）；`StoredRoutingEntry.outgoing_idx` 直接索引 `connectivity.interactions` 做 O(1) 下一跳（`337-342`；`microtraffic/mod.rs:178-194`）。
- **设计洞察**：每条边只存"到有限 landmark 集的最短出口"，把全局最短路变成沿边局部消息传播，天然适配 Actor/分片与动态拓扑。
- **可迁移模式**：`routes: Map<Location, {outgoing_idx:u8, distance:f32, hops:u8, learned_from:LinkID}>`；`Location{landmark, link}`；拓扑变更走"超时合并 + 上游 ask + forget 反向传播"。
- **边界与代价**：路由表规模 × 消息大小取决于 landmark 数量（`query_routes` 把整表发请求者，`pathfinding/mod.rs:99-118`）；没有全局最短路保证（landmark 半径截断）；`has_landmark() = !on_intersection` 让路口不可作目的地 landmark（`road_pathfinding/mod.rs:18-36`）；`TripCreator` 用 `thread_rng().shuffle` 与 `ASSUMED_AVG_SPEED=10.0` 只是近似。
- **WorldBox-like 落点**：若做多聚落/贸易/军队行军网，可借鉴 landmark 分层路由；若世界小而静态，直接缓存全对最短路/分层网格 A* 更划算。

### 精华 6：`Trip` 作为"请求-寻路-执行-回调"的独立 Actor，状态机与业务解耦
- **机制**：`Trip` 仅存 `rough_source/rough_destination/source/destination/listener`（`pathfinding/trip/mod.rs:16-23`），创建时并行 `resolve_as_location`（`46-68, 108-174`），两端就绪后在起点 lane `add_car(... max_velocity=8.0)` 并把自身 ID 与 `listener: TripListenerID` 交给车道；车道到达/失败/被拆/路由失效分别回调 `Trip::finish(TripResult{fate: TripFate})`，`finish` 转发给 `listener.trip_result` 后返回 `Fate::Die`（`70-105`；`microtraffic/mod.rs:166-175, 374-392`；`transport/construction/mod.rs:344-365`；`road_pathfinding/mod.rs:92-115`）。
- **设计洞察**：把"一次会失败的异步任务"建模为一次性 Actor，失败类型显式枚举（7 种 `TripFate`），业务方只需实现 `TripListener`；拆除道路时能主动 `finish(HopDisconnected/LaneUnbuilt/RouteForgotten)` 清理所有在途请求。
- **可迁移模式**：`spawn_task(req) -> TaskID`，完成回调 `listener.on_result(task_id, fate)`，任务自毁；所有失败分支集中枚举。
- **边界与代价**：每个在途 Trip 一个 Actor；`TripCreator` 仅在 `lanes.len()>1` 后 `wake_up_in(Ticks(50))` 生成（`trip/mod.rs:209-238`），没有需求模型，只是演示级随机配对；`TripListener` 的实现者要按 `TripID` 反查 `member_tasks`（`households/mod.rs:595-616`）。
- **WorldBox-like 落点**：商队、移民、部队、使者移动均可"一任务一 Actor/一实体"，失败枚举保证世界不会卡在中间态。

### 精华 7：`Household` trait 默认方法实现"需求→市场→评分→成交→出行→任务"通用代理
- **机制**：`trait Household: Actor + EvaluationRequester + Sleeper + Temporal + TripListener + RoughLocation`（`economy/households/mod.rs:50-52`）；`graveness = -amount * importance(resource, TimeOfDay)`（`60-62`）；`top_problems` 取 5 项（`244-263`）；`deal_usefulness = Σ(delta_r * graveness_r) / deal.duration.as_seconds()`（`427-456`）；`AsyncCounter` 汇聚多个报价（`347-425`；`cb_util/src/async_counter.rs`）；`choose_deal` 锁名额、瞬时转账、`TripID::spawn`；`on_trip_result` 成功则 `TaskEndScheduler.schedule(start + duration)`、失败则反向撤销交易（`587-743`）。
- **设计洞察**：把通用决策写成 trait 默认方法，kind 只需给"需求权重表 + 配方/报价 + 共享策略"；`is_shared`/`supplier_shared` 两个 trait 静态函数即可区分家庭/企业资源归属。
- **可迁移模式**：`need_vector = -inventory * importance[time][r]`；`score(deal) = (deal.delta · need_vector) / cost_seconds`；`AsyncCounter` 做扇出汇聚；任务状态机 `IdleAt → GettingReadyAt → InTrip → StartedAt → IdleAt`。
- **边界与代价**：`AsyncCounter` 无超时；5 个生产型 kind 的 `EvaluationRequester` 仍为空实现、`Bakery::decay` 原料 `+=`（`bakery/mod.rs:101-116, 152-155`）；固定价格、无供需；无 `Entertainment/Services` 等（`resources.rs:4-19`）；家庭搜索会把请求发给市场里**所有**该资源 offer（`market/mod.rs:55-76`），规模大时扇出爆炸 `[推断]`。
- **WorldBox-like 落点**：需求/效用/任务状态机三件套可复用到市民、士兵、商人；市场需加空间索引与超时，kind 用数据表驱动而非复制样板。

### 精华 8：`Offer`/`Deal`/`Market`：极简一元市场与"行程时间并入交易时长"
- **机制**：`Deal{duration, delta: Inventory}`，`main_given()` 取第一个正量资源（`economy/market/mod.rs:10-34`）；`Offer{offering_member, opening_hours, deal, max_users, is_internal, users, active_users, being_withdrawn}`（`households/offers/mod.rs:15-25`）；`Market{offers_by_resource: CDict<Resource, CVec<OfferID>>}`（`market/mod.rs:41-88`）；`TripCostEstimator` 以 `ASSUMED_AVG_SPEED=10.0` 把距离换成时长，`new_deal.deal.duration += estimated_travel_time` 且 `opening_hours.earlier_by(estimated_travel_time)`（`market/mod.rs:193-213`）。
- **设计洞察**：一笔交易是多资源同时转移的原子操作；把旅行成本折进 `duration` 后，效用评分自动偏好"近的/快的/收益高的"，无需单独的路径成本项。
- **可迁移模式**：`Deal = {delta: Map<Resource, f32>, duration: seconds}`；`evaluate(offer, from, at) -> {deal, opening_hours} with travel_time folded`。
- **边界与代价**：价格硬编码在 Offer；无货币约束；超卖靠 `started_using` 中 "super hacky" 回滚（`households/mod.rs:837-872`）；`withdrawal_confirmed` 有竞态 TODO（`944-950`）；`opening_hours.end_after_on_same_day` 判断可用性。
- **WorldBox-like 落点**：资源-需求-报价市场适合承载文明贸易/食物链；需要补价格发现、库存约束、空间索引（否则 O(offer数) 扇出）。

### 精华 9：生产型 kind 的"固定配方 + 外部水龙头"是半成品示范，不是经济学
- **机制**：`GroceryShop` 每天固定 +500 Groceries 并线性消耗 Meat/Dairy/Produce/Grain/Flour/BakedGoods（`grocery_shop/mod.rs:102-137`）；`Mill` Flour+800/Grain−800（`mill/mod.rs:95-110`）；`CowFarm`/`GrainFarm`/`VegetableFarm` 类似；`NeighboringTownTrade` 以固定价格向系统出售全部商品并支付 Money（`neighboring_town_trade/mod.rs:29-183`）。
- **设计洞察**：为了先跑通"家庭—商店—农场—邻镇"的闭环，作者用线性公式和外部市场替代生产函数与价格机制；这是原型阶段的常见取舍，但几个断点（空 `EvaluationRequester`、Bakery 原料反增）表明工作已停在半途。
- **可迁移模式（反面）**：避免把"配方"写成 `decay(dt)` 里的 `+= / -=`，应显式 `Recipe{inputs, outputs, throughput, requires}` 且输入不足时降速/停产。
- **边界与代价**：没有库存上限、没有价格、没有工资/租金/税收；5 个 kind 的决策链断开。
- **WorldBox-like 落点**：如需经济系统，从"配方 + 库存 + 价格 + 需求"四件套设计，而不是固定增减。

### 精华 10：数据驱动建筑规则语言（Variable/Choice + 规则引用树 + 热重载）
- **机制**：`ArchitectureRule` 11 变体（Building/Corpus/Lot/Fundament/Floor/Facade/FacadeDecoration/Roof/Paving/LotBoundary/LotGround，`language.rs:63-76`）；`BuildingRule{corpi, lot}`→`CorpusRule{fundament, n_floors: Variable<u8>, floor_rules: CVec<Choice<RuleRef<FloorRule>>>, roof}`，逐层 `extrude` 并在每层四立面调 `FacadeRule`（`language.rs:247-327, 543-604`）；`FacadeRule::{Face(material, decorations), Subdivision(WeightedRule)}`（`606-668`）；`Variable<T>::Random(min,max,ident)` 由 `seed((lot.original_lot_id, ident))` 求值（`13-36`）；`Name = ArrayString<[u8; 16]>`；`ConfigManager`+`ConfigFileWatcher`（notify 1s）热重载并对所有 `ConfigUser` 广播（`cb_util/src/config_manager/mod.rs:102-164`）；浏览器收到变更后对全部建筑重发 `get_render_info`（`cb_browser_ui/src/land_use_browser/mod.rs:47-63`）。
- **设计洞察**：随机不是"全局 RNG 序列"而是"按地块+变量名寻址的纯函数"，同一条规则对同一地块每次生成相同外观；规则可引用命名子规则，形成可复用的语法树。
- **可迁移模式**：`eval(var, lot) = rng(hash(lot.seed, var.ident)).range(min,max)`；规则树自上而下产生几何骨架（`SkeletonSpine` 挤出/屋顶/立面分割）；热重载整文件替换 + 广播。
- **边界与代价**：YAML 只能声明规则引用与数值，不能写条件逻辑；`major_axis_angle_rel_to_road` 解析但未实现（`language.rs:489-492`）；`CorpusRule` 的中间层索引 `ratio = n_floors / f` 疑似笔误（`language.rs:308`）；规则名/变量名 ≤16 字节；`build_building` 中仅 FamilyHouse 走规则树，其他风格仍硬编码（`architecture/mod.rs:114-359`）；`Compact` 嵌套容器序列化 bug 迫使浏览器写 workaround（`households_browser/mod.rs:48-60`）。
- **WorldBox-like 落点**：建筑/文明/怪物外观可借用"命名规则树 + (seed, var) 随机 + 配置热重载"；用 JSON/YAML 规则 + 条件谓词扩展可覆盖更多风格。

### 精华 11：服务端权威 + 同构 WASM UI Actor + KnownState 增量同步 + 客户端程序化几何
- **机制**：服务端节点 0 建 `ActorSystem::new_mmap_persisted` 并 `spawn_for_server`（`cb_server/main.rs:51-73`）；浏览器节点 1 以 `kay::ActorSystem::new(kay::Networking::new(1, [host:9999, "ws-client"], batch, ok_turn_dist, skip_ratio))` 注册同一套 `setup_common`，只 spawn `Browser*UI`（`cb_browser_ui/src/lib.rs:66-96`）；模拟侧 `XxxUIID::global_broadcast(world)` 广播 trait 事件（`transport/ui/mod.rs:151-182`）；浏览器 `FrameListener` 每帧拉增量（`planning_browser/mod.rs:245-274`）；`on_*_update` 只发语义/diff，mesh 由浏览器 `build_building`/`lane_mesh` 本地生成（`land_use_browser/mod.rs:68-136`、`transport_browser/mod.rs:101-166`）；`js!` 写 `window.cbReactApp.boundSetState`（`planning_browser/mod.rs:540-560`）。
- **设计洞察**：不把"视图数据"与"模拟状态"混在一起，UI 只是"另一个节点上的 Actor 订阅者"；服务端能独立运行与持久化；客户端可以按本地规则缓存重生成几何，带宽只传语义。
- **可迁移模式**：`Trait XxxUI { on_event(...) }`；`KnownState` 请求参数 + 服务端 `update_for` diff；`MeshGrouper` 增量更新；`External<T>` 标记不持久化 UI 状态。
- **边界与代价**：车辆渲染每帧全量拉取（`transport_browser/mod.rs:59-97`）；网络无预测/回滚/插值（`skip_turns` 只跳回合，`cb_server/main.rs:97-104`）；跨节点依赖类型 ID 映射（`cb_browser_ui/src/lib.rs:84-86`）；`static mut SYSTEM` 线程不安全；浏览器错误时模拟仍在跑（`index.html` 文案）。
- **WorldBox-like 落点**：WorldBox-like 若要做 Mod/多人/远程服务器，可借用该分层；单机可退化为模块边界但仍建议保留"语义下行、客户端渲染"。

### 精华 12：推演式空置地块切分（几何递归）
- **机制**：`Lot::width_depth_per_road_connection` 对每条临路连接点求中点投影的最小/最大宽度与深度（`vacant_lots/mod.rs:29-66`）；`split_for(building_style, allow_left, allow_right, max_width_after_splitting, recursion_depth, ...)` 从 `ideal_lot_shape` 取 `(needed_width, needed_depth, needed_compactness)`（`architecture/mod.rs:20-29`），宽深比在 (0.5,2.0) 且紧凑度达标→接受；宽比 >2.0 且深比 >0.5→构造与路边平行、从路边向前延伸的切割多边形，经 `AreaEmbedding` 求右/左子块递归，`max_width_after_splitting` 每层乘 0.66（`vacant_lots/mod.rs:69-257`）。
- **设计洞察**：让玩家只画"分区多边形"，系统自动切出能放下目标建筑的最小临路地块；先用理想形状和紧凑度快速拒绝，再用几何布尔切分避免复杂优化。
- **可迁移模式**：`if ratio in (0.5,2.0) && compactness>=need -> accept; else if width_ratio>2 -> split along depth line and recurse with limit*0.66`。
- **边界与代价**：递归无显式深度上限（靠 `width*0.66` 与几何可行性收敛）；每次 `suggest_lot` 对**所有**空置地块广播，首个回调者胜且其余结果被丢弃（`vacant_lots/mod.rs:304-338`、`immigration_and_development/mod.rs:263-290`）；依赖 `descartes` 的 `AreaEmbedding`/`Area`，迁移到网格世界需重写。
- **WorldBox-like 落点**：适合 2D 地块/建筑摆放系统；网格化后可用整数切分近似（按临路格与建筑占格模板）。

### 精华 13：几何求交直接产出道路拓扑、路口车道与信号配时
- **机制**：`transport_planning::calculate_prototypes`：手势路径经 `to_line_path_with_max_angle(0.12)` 平滑（`transport_planning/mod.rs:164-186`），道路带 `Band::new_asymmetric` 与起终点 15m 端帽一起投入 `AreaEmbedding::new(15.0)`，取 ≥2 个标签的区域为路口（`195-310`）；车道按 `CENTER_LANE_DISTANCE/2 + i*LANE_DISTANCE` 正交偏移（`312-347`），被路口区域裁剪成子段（`349-453`）；相邻车道带重叠（tol 0.3，最短 6m）生成 `SwitchLane`（`455-527`）；`intersection_connections` 依据入/出连接器方向判角色、按 7 种组合分配车道角色、biarc 生成连接车道、偶/奇相位贪心分组生成 `timings`（`intersection_connections.rs:10-371`）。
- **设计洞察**：把"路网拓扑、车道级图、转向合法性、信号配时"从几何意图一次推导成静态原型，运行时无需在线计算；原型 ID 包含交点原型 ID 与坐标位，保证增删道路时只有受影响的部分换 ID。
- **可迁移模式**：`AreaEmbedding` 空间叠加 → 标签组合筛选 → 子段裁剪 → 产物原型；配时布尔序列 `timings[(ticks/30)%len]`。
- **边界与代价**：强依赖 `descartes` 的布尔几何与 biarc；相位贪心是启发式；`connect_overlaps` 现算 4.5m Band 并遗留 `static mut` 缓存（`transport/construction/mod.rs:131-132`）；车道/连接细分使 Actor 数随路网细分膨胀。
- **WorldBox-like 落点**：若做村庄道路/城墙/河流连通，可借"几何/网格拓扑推导 + 内容 ID"；但建议用网格/图数据结构而非连续几何布尔库。

### 精华 14：可变世界的持久化与"非持久化 External"边界
- **机制**：`ActorSystem::new_mmap_persisted(..., &city_folder, Tuning::default())`（`cb_server/main.rs:51-61`）；状态容器为 `compact` 的 `CVec/CHashMap/CDict/COption/CString` + `#[derive(Compact)]`；运行时不可持久化状态放 `kay::External<T>`（`config_manager/mod.rs:83`；`planning_browser/mod.rs:140`）；版本仅存 `__cb_version.txt` 并打印不兼容警告（`main.rs:37-49`）；panic hook 写 `cb_last_error.txt` 并提示存档可能损坏（`init.rs:142-193`）。
- **设计洞察**：用"可搬移的紧凑内存布局 + mmap"避免逐对象序列化，把持久化交给内存映射；把 UI/文件监视器等非世界状态隔离在 `External`。
- **可迁移模式**：实体/消息数据全部使用可重定位容器；`External<T>` 标注不落盘；版本仅告警不做迁移（cities 原型期的取舍）。
- **边界与代价**：`Compact` 嵌套泛型（`CDict<_, COption<_>>`）有序列化缺陷，浏览器被迫清空 `DecisionState::Choosing` 的 entries 才能显示（`households_browser/mod.rs:48-60`）；两个 `compact_workaround.rs` 手写 `ptr::copy` 已被注释但文件残留（`cb_planning/src/plan_manager/mod.rs:34`、`construction/mod.rs:57`）；无迁移/校验工具。
- **WorldBox-like 落点**：大规模世界可参考"SoA/可重定位 + mmap 快照"，但必须加版本迁移与完整性校验（checksum/双缓冲写入），不能只打印警告。

### 精华 15：模块装配与扩展点：`setup_common` + `global_broadcast` + `implement_artificial_project`
- **机制**：`setup_common(system)` 固定注册 8 个 `setup` 函数（`cb_simulation/src/lib.rs:33-46`）；`spawn_for_server` 生成根 Actor 顺序（`48-58`）；所有实体可被 `XxxID::global_broadcast(world).method(..., world)` 广播，单例用 `global_first`；外部系统（植被、开发经理）通过 `PlanManager::implement_artificial_project(project, based_on, world)` 把程序生成的项目并入正规规划管线（`cb_planning/src/plan_manager/mod.rs:109-130`；`vegetation/mod.rs:255-265`；`immigration_and_development/mod.rs:263-290`）；调试导出函数直接调 `global_first`/`global_broadcast`（`cb_browser_ui/src/debug/mod.rs:13-69`）。
- **设计洞察**：几乎无需改既有系统即可新增"另类行动者"——只要构造 `Project` 或发消息；这是最小侵入扩展的核心。
- **可迁移模式**：`implement_artificial_project(plan, based_on)` 幂等校验 + 正规 diff/施工；注册表集中 setup；`impl` 加 `pub fn` 即生成消息（kay_codegen）。
- **边界与代价**：`based_on` 只校验 `master_result.prototypes.contains_key`（`plan_manager/mod.rs:115-118`）；`global_broadcast` 对 N 个同类型 Actor 逐个发消息，缺少空间过滤（`[推断]` 规模化瓶颈）；生成代码使 IDE 定位变差；`kay_codegen` 不会推导 ID 转换（`households/mod.rs:43-48`）。
- **WorldBox-like 落点**：保留"声明式项目"作为外部干预/剧本/上帝权力入口；但广播必须加空间分片过滤或事件总线分区，避免 N 实体广播。

### 精华 16：输入/网络/时间参数可调的"演示台"配置
- **机制**：`init::match_cmd_line_args` 暴露 `city_folder`、`mode`（local/lan/internet 决定默认 bind/ok_turn_dist）、`bind`、`bind_sim`、`batch_msg_bytes`（默认 500000）、`ok_turn_dist`（2/10/30）、`skip_ratio`（5）（`cb_server/init.rs:38-119`）；`browser_ui_server.rs` 把这些值注入 `index.html` 的 `window.cbNetworkSettings`（`browser_ui_server.rs:19-32`、`cb_browser_ui/index.html:51-57`）；浏览器 `FrameListener` + `debug` 面板把 `networkingTurns/queueLengths/messageStats` 写回 React（`cb_browser_ui/src/lib.rs:131-141`）；`Time::set_speed(speed: u16)` 设倍速（`cb_time/src/actors/ui/mod.rs:13-15`、`cb_browser_ui/src/time_browser/mod.rs:12-17`）；`debug::plan_grid`/`spawn_cars` 一键压测（`cb_browser_ui/src/debug/mod.rs:13-69`）。
- **设计洞察**：把网络/性能实验参数化并在 UI 暴露观测值，方便在无 profiler 时调试分布式模拟。
- **可迁移模式**：CLI 选项 → 模板注入 → 前端配置对象；每帧收集队列长度/消息统计；调试导出函数作为端到端压测入口。
- **边界与代价**：`speed` 倍率在主循环里线性放大单帧工作量，无时间预算/上限（`cb_time/src/actors/mod.rs:36`）；`get_car_info` 每帧全量；调试函数直接依赖 `static mut SYSTEM`。
- **WorldBox-like 落点**：保留参数化与帧统计；为 `speed` 加帧时间预算（catch-up 上限）与暂停字段；调试面板做成统一 `DebugOverlay`。

## 对自研 WorldBox-like 的总体迁移判断

1. **最值得抄**：精华 1/2（声明式规划 + 内容哈希 diff）、精华 3/4（容器聚合 + 错峰节流）、精华 11（语义下行 + 客户端程序化几何）、精华 14 的 `External` 边界。
2. **谨慎借用**：精华 5（landmark 路由，若做多聚落贸易网）、精华 10（规则树 DSL）、精华 12/13（几何切地与路口推导，依赖重几何库）。
3. **不要照抄**：精华 9 的固定配方、精华 7 中空实现的 `EvaluationRequester`、每 lane Actor 粒度的并行化幻想、单线程 + `static mut` + 无超时 `AsyncCounter` 的组合、静态 `speed` 倍速。
