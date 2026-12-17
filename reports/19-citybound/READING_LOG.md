# 19-citybound 逐文件精读台账（READING_LOG）

> 记录方式说明：`全文` = 通过 Read 或 `sed -n` 覆盖文件全部行；`分段` = 覆盖主要段落但未逐行读完全文（已注明覆盖区间）；`检索` = 仅用 `rg` 定位关键行。行数为 `wc -l` 统计。精读核心文件数（全文）统计见文末。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `cb_server/main.rs` | 109 | 全文 | 进程入口/主循环 | ① `ActorSystem::new_mmap_persisted` 创建持久化世界；② 每帧 `process_all_messages → time.progress → networking_send_and_receive → networking_finish_turn`；③ `skip_turns=min(x,100)` 与 120FPS 限帧 | `main.rs:51-61, 84-107` |
| `cb_server/init.rs` | 234 | 全文 | CLI/网络参数/帧计时/panic hook | ① `batch_msg_bytes=500000`、`ok_turn_dist` 2/10/30、`skip_ratio=5`；② Windows 32MB 栈线程；③ panic hook 写 `cb_last_error.txt` 并提示存档可能损坏 | `init.rs:38-119, 121-135, 142-193, 221-227` |
| `cb_server/browser_ui_server.rs` | 48 | 全文 | HTTP 静态服务 | ① rouille 服务 `cb_browser_ui/dist` 资源；② 将网络参数替换进 `index.html` 的 `CB_*` 占位符 | `browser_ui_server.rs:8-47` |
| `cb_time/src/actors/mod.rs` | 81 | 全文 | 时间 Actor | ① `Time{current_instant, sleepers, speed}`；② `progress` 按 `speed` 次循环广播 `TemporalID::tick` 后弹出到期 sleeper；③ `wake_up_in` 负键二分插入 | `actors/mod.rs:17-23, 35-67` |
| `cb_time/src/units.rs` | 245 | 全文 | 时间单位 | ① `TICKS_PER_SIM_SECOND=3`；② `Duration(u32)` 以秒计与 `as_hours/as_days`；③ `BEGINNING_TIME_OF_DAY=7` 与跨午夜 `TimeOfDayRange` | `units.rs:1-2, 105-165, 201-245` |
| `cb_time/src/actors/ui/mod.rs` | 19 | 全文 | Time UI trait | `get_info`/`set_speed` 下行/上行接口 | `actors/ui/mod.rs:8-15` |
| `cb_time/src/actors/kay_auto.rs` | 235 | 全文 | 代码生成范本 | ① `Temporal/Sleeper` trait 的 ID 与 `register_trait/register_implementor`；② 消息 struct 派生 `Compact, Clone`；③ `spawn` 通过 `allocate_instance_id` + `local_broadcast` 完成 | `actors/kay_auto.rs:52-70, 141-235` |
| `cb_planning/src/lib.rs` | 777 | 全文 | 规划核心框架 | ① `PlanHistory::update_for` 首个分歧步骤索引求增量；② `PrototypesSpatialGrid` 100m 单元内容哈希差量 + 有序归并；③ `actions_to` 三段动作组；④ `PrototypeID::from_influences` FNV 哈希；⑤ `PlanningLogic::calculate_result` 组合 step fn | `lib.rs:146-228, 356-608, 632-643, 746-777` |
| `cb_planning/src/construction/mod.rs` | 172 | 全文 | 施工协调 Actor | ① 仅 pending 为空时领一组 `IndependentActions`；② `start_action` 分派 Construct/Morph/Destruct；③ 子对象 `action_done` 从 pending 移除 | `construction/mod.rs:49-160` |
| `cb_planning/src/plan_manager/mod.rs` | 145 | 全文 | 规划管理器 | ① `get_current_version_of` 从项目历史逆序回退到 master_plan；② `implement` 合并→重算→差分→交 Construction；③ `implement_artificial_project` 校验 based_on 后走正规流程 | `plan_manager/mod.rs:48-130` |
| `cb_planning/src/plan_manager/interaction/mod.rs` | 221 | 全文 | 手势编辑/预览/undo | ① `get_all_plans` 按已知状态生成增量；② `try_ensure_preview` 缓存预览与动作；③ `set_intent` 清 redo 栈并 invalidate；④ 拖动局部更新 TODO | `interaction/mod.rs:40-154, 156-218` |
| `cb_planning/src/plan_manager/ui/mod.rs` | 26 | 全文 | PlanningUI trait | `on_plans_update`、`on_project_preview_update` 两个下行方法 | `plan_manager/ui/mod.rs:7-23` |
| `cb_planning/src/plan_manager/kay_auto.rs` | 115 | 分段（1-120） | 生成代码 | `PlanManagerID` 消息发送与 handler 注册，`implement_artificial_project` 的 wire 形式 | `plan_manager/kay_auto.rs:71-115` |
| `cb_planning/src/construction/kay_auto.rs` | 186 | 分段（1-130） | 生成代码 | `ConstructableID` trait 消息与 `ConstructionID` 生成 | `construction/kay_auto.rs:1-130` |
| `cb_planning/src/plan_manager/compact_workaround.rs` | 20 | 全文 | 遗留 workaround | 为泛型 `PlanManager` 手写 `Compact`（`ptr::copy`），`mod` 已注释 | `compact_workaround.rs:1-20` |
| `cb_planning/src/construction/compact_workaround.rs` | 20 | 全文 | 遗留 workaround | 为泛型 `Construction` 手写 `Compact`，`mod` 已注释 | `compact_workaround.rs:1-20` |
| `cb_simulation/src/lib.rs` | 58 | 全文 | 模块装配 | ① `setup_common` 的 8 个 setup 顺序；② `spawn_for_server` 根 Actor 生成顺序 | `lib.rs:33-58` |
| `cb_simulation/src/planning/mod.rs` | 82 | 全文 | 具体规划装配 | `CBPlanningLogic` 组合道路/分区/植被三步；`CBGestureIntent` 4 变体、`CBPrototypeKind` 3 变体 | `planning/mod.rs:12-82` |
| `cb_simulation/src/dimensions.rs` | 17 | 全文 | 几何常量 | 车道宽 3.9、间距 3.12、中央 3.432、连接容差 0.1、变道距离 1.872、最短变道 6.0、重叠容差 0.3 | `dimensions.rs:3-17` |
| `cb_simulation/src/transport/mod.rs` | 22 | 全文 | 交通模块装配 | `setup` 注册 lane/construction/microtraffic/pathfinding/ui；`spawn` 仅生成 pathfinding | `transport/mod.rs:12-22` |
| `cb_simulation/src/transport/transport_planning/mod.rs` | 568 | 全文 | 道路几何推导 | ① `gesture_intent_smooth_paths` 以 0.12 rad 离散；② `AreaEmbedding(15.0)`+端帽 15m 求路口；③ 车道偏移与交叉口裁剪、变道带生成；④ 原型 ID 混合手势/步骤/交点 ID/坐标位 | `mod.rs:164-186, 189-568` |
| `cb_simulation/src/transport/transport_planning/intersection_connections.rs` | 372 | 全文 | 路口连接与相位 | ① 入/出连接器按右正交投影排序；② 角色判定（30° 直行、右转/掉头/内转）；③ 按 7 种组合分车道角色；④ biarc 连接车道；⑤ 偶/奇相位贪心配时并展开为 `CVec<bool>` | `intersection_connections.rs:10-79, 82-229, 232-268, 283-371` |
| `cb_simulation/src/transport/transport_planning/smooth_path.rs` | 465 | 分段（1-60） | 路径平滑 | 常量 `MAX_DISTANCE_TO_LINE=3.0`、`MAX_DISTANCE_TO_CURVE=6.0`；线段/曲线（biarc/arc）分段拟合 | `smooth_path.rs:4-5, 15-50` |
| `cb_simulation/src/transport/construction/mod.rs` | 690 | 全文 | 道路落地/连接/拆除 | ① `RoadPrototype::construct` 按变体 spawn Lane/SwitchLane/连接车道；② `connect` 首尾近似建 Next/Previous；③ `connect_overlaps` 4.5m Band 求交得 Conflicting/can_weave；④ `unbuild` 断开计数后 `Fate::Die`；⑤ `try_reconnect_building` 半径 3×LANE_DISTANCE | `construction/mod.rs:25-75, 135-232, 234-322, 390-445, 470-507` |
| `cb_simulation/src/transport/lane/mod.rs` | 133 | 全文 | 车道 Actor | `Lane{id, construction, connectivity, microtraffic, pathfinding}`；`SwitchLane` 与距离映射插值函数 | `lane/mod.rs:11-18, 43-48, 74-123` |
| `cb_simulation/src/transport/lane/connectivity.rs` | 90 | 全文 | 交互类型 | `Interaction::{Previous, Next, Conflicting, Switch}` 及 partner 访问器 | `connectivity.rs:29-54` |
| `cb_simulation/src/transport/microtraffic/mod.rs` | 802 | 全文 | 微观交通 | ① 车=值数组 `CVec<LaneCar>`；② 10-tick 错峰（交通/寻路/障碍物推送）；③ 信号灯 `timings[(ticks/30)%len]`；④ 障碍物按交互对象导出；⑤ 变道带横向动力学与交接；⑥ `MICROTRAFFIC_UNREALISTIC_SLOWDOWN=6.0` | `microtraffic/mod.rs:19-105, 151-152, 248-465, 532-736, 743-799` |
| `cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs` | 35 | 全文 | IDM 公式 | `a = max(-5, 0.4·[1-(v/v0)^4-(s*/s)^2])`，`s*=4+max(0, vT+vΔv/(2√(0.4·0.4)))` | `intelligent_acceleration.rs:3-35` |
| `cb_simulation/src/transport/pathfinding/mod.rs` | 432 | 全文 | 分布式寻路 | ① `Link` trait 默认实现；② landmark 自荐与前驱阈值 3；③ 3 跳半径传播、15 tick 超时合并；④ `forget_routes` 反向传播；⑤ `PathfindingCore` 与 `Location` 结构 | `pathfinding/mod.rs:13-265, 273-325, 350-352` |
| `cb_simulation/src/transport/pathfinding/road_pathfinding/mod.rs` | 140 | 全文 | Lane 的 Link 实现 | 路口车道不当 landmark/不自报路由；left/right 变道代价 5.0/3.0；`after_route_forgotten` 终止受影响 Trip | `road_pathfinding/mod.rs:9-137` |
| `cb_simulation/src/transport/pathfinding/trip/mod.rs` | 320 | 全文 | 出行 Actor | ① `Trip` 并行解析两端后向起点 lane 加车（限速 8.0）；② `TripFate` 7 种结果；③ `TripCreator` 用 `thread_rng().shuffle` 两两配对生成 Trip；④ `manually_spawn_car_add_lane` 调试入口 | `trip/mod.rs:16-105, 108-174, 193-249` |
| `cb_simulation/src/transport/ui/mod.rs` | 189 | 全文 | 交通下行 UI | `TransportUI` trait；`car_info()` 按路径段投影生成 `CarRenderInfo`；`on_build/on_unbuild` 广播 | `transport/ui/mod.rs:20-64, 151-182` |
| `cb_simulation/src/transport/ui/kay_auto.rs` | 164 | 分段（1-170） | 生成代码 | `TransportUIID::on_lane_constructed/on_car_info` 消息与 handler；`LaneID::get_car_info/get_render_info` | `transport/ui/kay_auto.rs:52-135` |
| `cb_simulation/src/land_use/zone_planning/mod.rs` | 462 | 全文 | 分区/地块推导 | ① 6 种 `LandUse`；② 建筑地块扣铺装；③ 邻镇 300m 外八分圆取最远 lane 生成箭头地块；④ 按 land use 求空置地块并记 `road_boundaries`、`original_lot_id` | `zone_planning/mod.rs:18-133, 135-462` |
| `cb_simulation/src/land_use/vacant_lots/mod.rs` | 363 | 全文 | 空置地块切分 | ① 临路边宽/深投影；② 接受窗口 0.5–2.0 与紧凑度；③ 宽比 >2 左右切分并递归（宽度上限 ×0.66）；④ `suggest_lot` 回调开发经理 | `vacant_lots/mod.rs:28-288, 290-339` |
| `cb_simulation/src/land_use/construction/mod.rs` | 34 | 全文 | 地块原型落地 | `LotPrototype::construct` 二选一生成 `VacantLot`/`Building`；`morphable_from` TODO | `land_use/construction/mod.rs:11-33` |
| `cb_simulation/src/land_use/buildings/mod.rs` | 332 | 全文 | 建筑 Actor | ① `BuildingStyle` 6 种与 `can_appear_in`；② `units_for_style`；③ `try_offer_unit`/`add_household`/`remove_household`；④ `Attachee` 位置变更与 10 分钟重连；⑤ `destruct`→家庭 destroy→`finally_destroy` | `buildings/mod.rs:24-72, 99-168, 175-262, 293-313` |
| `cb_simulation/src/land_use/buildings/rendering/mod.rs` | 39 | 全文 | 建筑渲染事件 | `on_add`/`on_destroy` 广播 `LandUseUIID` 事件，不发几何 | `buildings/rendering/mod.rs:6-36` |
| `cb_simulation/src/land_use/buildings/architecture/mod.rs` | 550 | 全文 | 程序化建筑 | ① `ideal_lot_shape`/`footprint_dimensions`；② `build_building` 按风格生成 mesh 与道具实例；③ `generate_house_footprint` 0.7–1.3 扰动；④ `Footprint` 挤出/山墙/沿墙分布；⑤ ConfigManager+FileWatcher 监视 YAML | `architecture/mod.rs:20-36, 83-360, 488-550` |
| `cb_simulation/src/land_use/buildings/architecture/language.rs` | 733 | 全文 | 建筑规则语言 | ① `Variable/Choice` 用 `seed((lot.original_lot_id, ident))` 求值；② 11 种 `ArchitectureRule` 变体；③ Corpus→Fundament→逐层 Floor（首/中/尾不同规则）→Roof；④ Facade `Face`/`Subdivision(WeightedRule)`；⑤ 装饰按间距布实例 | `language.rs:13-78, 247-327, 476-733` |
| `cb_simulation/src/land_use/buildings/architecture/materials_and_props.rs` | 55 | 全文 | 材质与道具枚举 | 10 种 `BuildingMaterial`、5 种 `BuildingProp` | `materials_and_props.rs:1-55` |
| `cb_simulation/src/land_use/ui/mod.rs` | 29 | 全文 | 土地 UI trait | `on_building_constructed/destructed/ui_info` | `land_use/ui/mod.rs:7-26` |
| `cb_simulation/src/land_use/mod.rs` | 17 | 全文 | 土地模块装配 | `setup` 注册 buildings/vacant_lots/ui；`spawn` 仅 buildings | `land_use/mod.rs:9-17` |
| `cb_simulation/src/environment/vegetation/mod.rs` | 268 | 全文 | 植被生成 | ① 5 种 `VegetationType`；② `NaturalGrowth`：9 octaves、persistence 0.98、阈值 0.12、100×100×10m；③ 环绕数批量剔除已建区域；④ `static mut OCC_VEG_CELLS` | `vegetation/mod.rs:18-34, 103-247, 255-265` |
| `cb_simulation/src/economy/mod.rs` | 21 | 全文 | 经济模块装配 | `setup` 注册 market/households/immigration；`spawn` 三件套 | `economy/mod.rs:11-21` |
| `cb_simulation/src/economy/resources.rs` | 194 | 全文 | 资源与库存 | 11 种 `Resource`；`ResourceMap=CVec<Entry>` 二分；`Inventory` 共享/私有转移 | `resources.rs:1-20, 58-128, 150-194` |
| `cb_simulation/src/economy/market/mod.rs` | 246 | 全文 | 市场与行程估价 | ① `Deal{delta, duration}`；② `Market` 按资源存 Offer 列表；③ search 扇出 evaluate 并告知期望数；④ `TripCostEstimator` 10 m/s 估算、并入 duration、前移营业时间 | `market/mod.rs:10-88, 106-233` |
| `cb_simulation/src/economy/households/mod.rs` | 1072 | 全文 | 家庭决策核心 | ① `Household` trait 默认实现全套决策链；② `top_problems` 取负 graveness 前 5；③ `deal_usefulness=Σ(delta·graveness)/duration`；④ `choose_deal`/`start_task`/`stop_task`；⑤ 超卖回滚 hack 与竞态 TODO；⑥ `HouseholdCore` 字段 | `households/mod.rs:39-64, 219-575, 676-752, 837-950, 1008-1051` |
| `cb_simulation/src/economy/households/tasks/mod.rs` | 101 | 全文 | 任务状态与调度 | `TaskState` 4 态；`Task{goal, duration, state}`；`TaskEndScheduler` 有序表 + `Temporal::tick` pop 到期 | `tasks/mod.rs:12-89` |
| `cb_simulation/src/economy/households/offers/mod.rs` | 58 | 全文 | 报价结构 | `Offer{offering_member, opening_hours, deal, max_users, is_internal, users, active_users, being_withdrawn}` | `offers/mod.rs:15-25` |
| `cb_simulation/src/economy/households/household_kinds/family/mod.rs` | 242 | 全文 | 家庭 kind | 3 人搬入 + 内部 Wakefulness 报价；两小时 importance 查表；个性系数 0.8–1.2 的 decay；`RoughLocation::SameAs(home)` | `family/mod.rs:27-60, 140-207, 230-234` |
| `cb_simulation/src/economy/households/household_kinds/grocery_shop/mod.rs` | 227 | 全文 | 杂货店 kind | 2 个 Offer（Groceries 16 人、Money 5 人）；decay 每天固定 +500 Groceries 与各商品消耗；`EvaluationRequester` 正确转发 | `grocery_shop/mod.rs:25-56, 102-137, 154-166` |
| `cb_simulation/src/economy/households/household_kinds/cow_farm/mod.rs` | 200 | 分段 | 奶牛场 kind | Offer 3 个；decay Meat+20、Dairy+40、Grain−8/天；`EvaluationRequester` 为空实现 | `cow_farm/mod.rs:25-62, 113-124, 162-165` |
| `cb_simulation/src/economy/households/household_kinds/grain_farm/mod.rs` | 168 | 分段 | 谷物农场 kind | Grain 200 报价；decay Grain+800/天；`EvaluationRequester` 空实现 | `grain_farm/mod.rs:36-58, 91-92, 130-133` |
| `cb_simulation/src/economy/households/household_kinds/vegetable_farm/mod.rs` | 168 | 分段 | 蔬菜农场 kind | Produce 20 报价；decay Produce+80/天；`EvaluationRequester` 空实现 | `vegetable_farm/mod.rs:36-58, 91-92, 130-133` |
| `cb_simulation/src/economy/households/household_kinds/mill/mod.rs` | 177 | 全文 | 磨坊 kind | Flour 200/Money −60；decay Flour+800、Grain−800；`EvaluationRequester` 空实现 | `mill/mod.rs:22-49, 95-110, 139-142` |
| `cb_simulation/src/economy/households/household_kinds/bakery/mod.rs` | 190 | 分段 | 面包房 kind | BakedGoods 100/Money −250（max 30）；decay 三者为正（含 Flour+30、Dairy+15，疑似占位）；`EvaluationRequester` 空实现 | `bakery/mod.rs:25-60, 101-116, 152-155` |
| `cb_simulation/src/economy/households/household_kinds/neighboring_town_trade/mod.rs` | 313 | 全文 | 邻镇贸易 kind | 10 个成员、7 类商品固定汇率报价 + Money 50/5h（max 300）；decay 为空；是系统对外的资源水龙头 | `neighboring_town_trade/mod.rs:29-189, 232` |
| `cb_simulation/src/economy/households/ui/mod.rs` | 9 | 全文 | 家庭 UI trait | `HouseholdUI::on_household_ui_info` | `households/ui/mod.rs:4-6` |
| `cb_simulation/src/economy/immigration_and_development/mod.rs` | 311 | 全文 | 移民与发展 | ① 7 类权重抽样（Family 1.0 等）；② `BuildingID::global_broadcast.try_offer_unit`；③ 找不到→`try_develop`→`VacantLot::global_broadcast.suggest_lot`；④ `implement_artificial_project` 提交建筑手势；⑤ 首个回调采纳 | `immigration_and_development/mod.rs:25-64, 98-222, 248-297` |
| `cb_util/src/random.rs` | 44 | 全文 | 随机 | `FnvRng` 链式 FNV 哈希；`seed(Hash)`；`uuid()` 用 `thread_rng` | `random.rs:8-44` |
| `cb_util/src/async_counter.rs` | 33 | 全文 | 异步计数 | `AsyncCounter{count, target}`，`is_done = target==Some(count)` | `async_counter.rs:1-33` |
| `cb_util/src/log/mod.rs` | 156 | 全文 | 日志 Actor | `Entry{from, topic_start, message_start, message_len, level}` 偏移量指向共享 `CString`；`get_after(last_known, max_diff)` 增量 | `log/mod.rs:12-26, 48-89, 92-150` |
| `cb_util/src/config_manager/mod.rs` | 167 | 全文 | 配置热重载 | `ConfigManager` 广播 `on_config_change`；`ConfigFileWatcher` 用 notify(1s) 监视 YAML 并 `update_all_entries`；`ConfigUser` 本地缓存 | `config_manager/mod.rs:10-58, 102-164` |
| `cb_util/src/lib.rs` | 22 | 全文 | util crate 入口 | `server` feature 门控 `notify`/`serde_yaml` | `cb_util/src/lib.rs:14-20` |
| `cb_browser_ui/src/lib.rs` | 191 | 全文 | WASM 节点入口 | ① `static mut SYSTEM`；② 读取 `window.cbNetworkSettings` 建 `Networking(1, [host:9999,"ws-client"])`；③ `setup_common` + UI setups；④ `FrameListenerID::local_broadcast(on_frame)` + `request_animation_frame`；⑤ 导出 `point_in_area`/`point_close_to_path` | `lib.rs:37-46, 50-107, 109-160, 164-191` |
| `cb_browser_ui/src/browser_utils/mod.rs` | 45 | 全文 | JS 桥接 | `FrameListener` trait；`to_js_mesh`/`updated_groups_to_js`；`unsafe slice::from_raw_parts` 展平顶点(3 f32)/实例(8 f32) | `browser_utils/mod.rs:3-42` |
| `cb_browser_ui/src/planning_browser/mod.rs` | 654 | 全文 | 浏览器规划 UI | ① JS 导出 `start_new_gesture/set_intent/undo/redo/implement_project/...`；② `BrowserPlanningUI` 持 `External<NonPersistedState>` 与 9 个 `MeshGrouper(2000)`；③ `on_frame` 拉增量 + `awaiting_preview_update` 串行化；④ `on_project_preview_update` 只对 Construct 动作生成预览 mesh | `planning_browser/mod.rs:21-135, 137-172, 245-360, 351-560` |
| `cb_browser_ui/src/transport_browser/mod.rs` | 251 | 全文 | 浏览器交通 UI | ① `spawn` 时广播 `get_render_info`；② `on_frame` 每帧全量拉 `get_car_info`、`Vec::with_capacity(600_000)`、展平写 React；③ 车道 mesh 经 `MeshGrouper` 增量增删；④ 车色按 `trip.instance_id % colors.len()` | `transport_browser/mod.rs:39-97, 101-225, 227-238` |
| `cb_browser_ui/src/land_use_browser/mod.rs` | 195 | 全文 | 浏览器建筑 UI | ① `spawn` 拉全量建筑 render info + `get_initial_config`；② `ConfigUser` 收到 YAML 变更后全量重取；③ `on_building_constructed` 调 `build_building` 生成材质网格/道具实例；④ 销毁写 `$unset` | `land_use_browser/mod.rs:17-63, 67-163, 165-181` |
| `cb_browser_ui/src/vegetation_browser/mod.rs` | 336 | 全文 | 浏览器植被 UI | ① 启动时程序化挤出树干/三种树冠基准 mesh 并写 React；② 维护 `tree_protos: HashMap<RawID, PlantPrototype>`；③ 仅当新增/删除或颜色变化时重建实例；④ 实例方向用 `instance_id % 10` 伪随机 | `vegetation_browser/mod.rs:38-143, 145-311, 313-327` |
| `cb_browser_ui/src/households_browser/mod.rs` | 94 | 全文 | 浏览器家庭信息 | `get_household_info` 导出；`DecisionState::Choosing` 的 `CDict` 序列化 workaround（清空 entries） | `households_browser/mod.rs:7-81` |
| `cb_browser_ui/src/time_browser/mod.rs` | 62 | 全文 | 浏览器时间 UI | `set_sim_speed` 导出；`FrameListener` 每帧 `get_info` 写 React `time.{ticks,time,speed}` | `time_browser/mod.rs:12-49` |
| `cb_browser_ui/src/debug/mod.rs` | 155 | 全文 | 调试工具 | ① `plan_grid` 一次生成 N×N 网格道路手势；② `spawn_cars` 批量 `manually_spawn_car_add_lane`；③ `LogUI` 增量追加/替换日志；④ `get_newest_log_messages` 读取 JS 侧 `logLastEntry` 后 `get_after(…, 500, …)` | `debug/mod.rs:13-69, 71-155` |
| `cb_browser_ui/src/citybound.tsx` | 233 | 全文 | React 根组件 | ① 动态 `import()` WASM 后 `window.cbRustBrowser = mod.default`；② `CityboundReactApp.state` 分片 `planning/transport/landUse/households/vegetation/debug/system/rendering/time/camera/settings`；③ `boundSetState = this.setState.bind(this)`；④ `onFrame` 调 `Camera.onFrame` 与 `renderer.renderFrame()`；⑤ `ReactDOM.render` 后 `cbRustBrowser.start()` | `citybound.tsx:57-80, 122-175, 233` |
| `cb_browser_ui/index.html` | 63 | 全文 | 页面模板 | `window.cbNetworkSettings` 三参数占位符；`#errors` 提示 UI 崩溃时模拟仍在运行；加载 `citybound.tsx` | `index.html:51-62` |
| `cb_browser_ui/package.json` | 36 | 全文 | 前端构建 | `cargo-web build --release && node copyWasm.js`；`parcel build index.html`；依赖 react 16/antd/gl-matrix/immutability-helper/msgpack-lite | `package.json:3-36` |
| `modding/architecture_rules.yaml` | 148 | 全文 | 建筑规则数据 | `FamilyHouse`→`FamilyHouseCorp`（1–2 层随机）→`FamilyHouseFund/Floor/Roof` 与 `FamilyHouseLot`（围栏缺口的 offset/width 随机、铺装）；`Random:[min,max,ident]` | `architecture_rules.yaml:1-148` |
| `repo_scripts/tooling.js` | 121 | 分段（1-50） | 工具链脚本 | 固定 `nightly-2020-03-10` 与 `cargo-web 0.6.24`；不匹配时 `rustup override set` | `tooling.js:4-6, 25-50` |
| `Cargo.toml` | 40 | 全文 | 工作区 | workspace 4 成员；排除 `cb_browser_ui`；bin 指向 `cb_server/main.rs`；`embed_assets` feature | `Cargo.toml:1-40` |
| `README.md` / `CONTRIBUTING.md` | 9 / 66 | 全文 | 文档 | 定位与构建说明；"trunk-based development / master 可能坏"；两个 bug 报告路径（UI 红条 / `cb_last_error.txt`） | `README.md:1-9`、`CONTRIBUTING.md:1-66` |
| `.travis.yml` / `.github/workflows/build.yml` | 56 / 23 | 全文 | CI | 先 `build-browser` 再 `build-server-bundle`，三平台打包 | `.github/workflows/build.yml` |

## 未读文件与原因

- **外部 crate 源码（不在仓库内）**：`kay 0.5.1`、`compact 0.2.16`、`descartes 0.1.20`、`michelangelo 0.2.5`、`noise 0.5.1`、`stdweb 0.4.20`、`rouille 2.2.0`、`ordered-float`、`itertools`、`fnv`、`roaring`、`arrayvec` 等只读了使用侧与 Cargo.lock 版本；`kay` 的内部调度/网络协议/持久化格式无法在本仓验证。
- **`kay_auto.rs` 生成文件（44 个，6,378 行）**：只精读了 6 个范本（`cb_time/src/actors/kay_auto.rs`、`cb_planning/src/construction/kay_auto.rs`、`cb_planning/src/plan_manager/kay_auto.rs`、`cb_simulation/src/transport/ui/kay_auto.rs`、`cb_simulation/src/economy/households/kay_auto.rs` 大部分、`cb_simulation/src/economy/households/household_kinds/family/kay_auto.rs` 前 50 行），其余按生成规律推断，未逐行读。
- **前端 TSX/JS 2,958 行**：精读 `citybound.tsx` 全文与 `planning_browser`/`debug` 相关行；`Planning.tsx`、`ControlPoints.tsx`、`GestureCanvas.tsx`、`RoadPlanningLayers.tsx`、`ZonePlanningLayers.tsx`、`Stage.js`、`Camera.js`、`colors.js`、`settings.js`、`uiModes.tsx`、`toolbar.js`、`menu.tsx`、`households_browser/Households.js`、`land_use_browser/LandUse.js`、`land_use_browser/propMeshes.js`、`transport_browser/Transport.js`、`transport_browser/carMesh.js`、`vegetation_browser/Vegetation.js` 仅按 `rg` 检索或抽查，未逐行读。
- **`cb_simulation/src/transport/transport_planning/smooth_path.rs` 465 行**：仅读前 60 行（biarc/arc/line 拟合与常量），未读中后段的分段合并逻辑。
- **`cb_simulation/src/economy/households/household_kinds/{cow_farm,grain_farm,vegetable_farm,bakery}/mod.rs`**：读了 `move_into` 的 Offer、`decay` 与 `EvaluationRequester`，未逐行读其余样板（`member_name`、`Temporal` 等与已读文件同构）。
- **`cb_browser_ui/src/planning_browser/mod.rs` 之外的 `*_browser/kay_auto.rs`、`cb_util/src/log/kay_auto.rs`、`cb_planning/src/plan_manager/interaction/kay_auto.rs` 全文**：仅 `rg` 定位关键行（如 `set_intent` 的发送与 handler）。
- **仓库历史**：`.git` 仅有 1 个快照提交（`817de551d2bc96c90d0b7c74af4872454f42b44c`，2020-11-20），无法阅读演进历史、旧版设计或被删目录。
- **未运行任何构建/测试/脚本**（遵守只读源码纪律），因此所有运行时行为结论来自静态阅读。

## 精读统计

- 表中登记的**完整读过全文**行共 **73 行**（含少数合并登记行，如 `README.md`/`CONTRIBUTING.md`、`Cargo.toml` 与 CI 配置；其中手写 Rust 核心文件占绝大多数，另有 TSX/YAML/Cargo/CI/文档若干）；**分段读** 9 行；**检索读** 数十个。表格合计 82 行。
- 全文精读覆盖：主循环与进程（`cb_server/*`）、时间与调度（`cb_time/*`）、规划-建造框架（`cb_planning/*` 除生成代码全文）、交通全子系统（规划/施工/车道/微观交通/寻路/Trip/UI）、土地全子系统（分区/空置地块/建筑/程序化建筑/渲染）、环境植被、经济全子系统（资源/市场/家庭核心/调度/报价/8 种 kind/移民开发/UI）、工具库（随机/计数/日志/配置）、浏览器 WASM 节点全部模块、关键前端入口与数据文件。
