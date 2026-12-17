# 13-widelands 详实附录（APPENDIX）

> 配套主报告 `reports/13-widelands/REPORT.md`。所有路径相对 `repos/13-widelands/`；行号以 commit `c8a9ea134ba99eda297cc38be7ef50e5a807e761`（2026-12-17）为准。本附录 A–G 按要求组织，另加 H 全模块覆盖表与数据普查、I 源码原文摘录。

## A. 核心数据结构字段表

### A-1 `Field`（`src/logic/field.h:55-303`，`#pragma pack(push,1)`，每节点约 40 B[推断]）

| 字段 | 类型 | 语义 | 布局/容器与设计理由 |
|---|---|---|---|
| `bobs` | `Bob*` | 节点上 Bob 单链表头 | 链表节点即 `Bob` 自身（`linknext_/linkpprev_`，`bob.h:364-365`），移动对象 O(1) 摘挂 |
| `immovable` | `BaseImmovable*` | 节点上唯一不可动物 | 每节点至多 1 个；旗与建筑/岩石共用 |
| `caps` / `max_caps` | `uint8_t` × 2 | 当前/理论 `NodeCaps` | 位图（见 `nodecaps.h:24-60`），两遍重算（`map.cc:1486-1725`） |
| `road_east` / `road_southeast` / `road_southwest` | `RoadSegment` × 3 | 三条正向边的道路渲染类型 | 反向边由邻居表示，省一半存储 |
| `height` | `uint8_t`（`Height`） | 0..60（`MAX_FIELD_HEIGHT=60`，`field.h:33`） | `set_height` 夹取 |
| `brightness` | `std::atomic<int8_t>` | 光照明暗（6 邻域高差） | 渲染线程读取，故 atomic |
| `owner_info_and_selections` | `std::atomic<PlayerNumber>`（u32） | owner(低 23 位)+border+2 选择位 | `is_interior` 单次掩码比较（`field.h:183-194`） |
| `resources` | `DescriptionIndex` | 资源类型（`INVALID_INDEX` 无） | |
| `initial_res_amount` / `res_amount` | `ResourceAmount` × 2（u8） | 初始/当前储量 | |
| `terrains` | `Terrains{DescriptionIndex d, r}` | 下/右三角形地形 | `sizeof==8` 静态断言 |

静态断言尺寸（`field.h:300-303`）：`sizeof(void*)*2 + sizeof(RoadSegment)*3 + sizeof(DescriptionIndex)*3 + sizeof(uint8_t)*7`。全图存于 `Map::fields_`（连续 `Field[]`；`Map::set_size` 在 `map.cc:840`）。已知坏味道：`TODO(unknown): This is all one evil hack :(`（`field.h:58`）、手工 `operator=`、友元 `Map/Bob/BaseImmovable`。

### A-2 `Economy`（`src/economy/economy.h:89-311`）

| 字段 | 类型 | 语义 | 容器/布局理由 |
|---|---|---|---|
| `serial_` | `const Serial` | 全局经济号 | 由 `Game::generate_economy_serial()` 分配（`game.cc:1754`）；通知/命令/存档用 |
| `owner_` | `Player&` | 所属玩家 | |
| `type_` | `WareWorker` | `wwWARE`/`wwWORKER` | 每个有经济归属的对象各挂两经济（`economy.h:84-87`） |
| `flags_` | `std::vector<Flag*>` | 经济内旗集合 | 末尾交换删除；`do_remove_flag` |
| `wares_or_workers_` | `WareList` | 经济内虚拟总库存 | 按 `DescriptionIndex` 定长数组 |
| `warehouses_` | `std::vector<Warehouse*>` | 仓库列表 | 区数=仓库数，线性扫描 |
| `nr_districts_` | `uint32_t` | 区数 | `recalc_districts` 维护 |
| `requests_` | `std::vector<Request*>` | 需求表 | 快删 |
| `supplies_` | `SupplyList`（`vector<Supply*>`） | 供给表 | 头文件 TODO：可换 map/set，但“迭代顺序需平台无关”（`supply_list.h:51-52`） |
| `possible_imports_`, `possible_supplies_`, `possible_flags_`, `seen_flags_` | `vector<Supply*>` ×2、`vector<RoutingNode*>`、`set<Flag*>` | `find_best_supply` 复用缓冲 | 避免每轮分配（`economy.h:280-285`） |
| `target_quantities_` | `TargetQuantity*`（new[]） | 每物资 `{permanent, last_modified}` | O(1) 下标 |
| `router_` | `std::unique_ptr<Router>` | 旗图寻路器 | 每经济独立 `mpf_cycle` |
| `split_checks_` | `std::vector<std::pair<OPtr<Flag>, OPtr<Flag>>>` | 待检查分裂的旗对 | 延迟分裂（`economy.h:73-82`） |
| `request_timerid_` | `uint32_t` | 定时器代号 | `balance(timerid)` 去掉过期定时 |
| `options_window_` | `void*` | 经济设置窗口 | 避免 economy 层依赖 UI |
| `soldier_prototype_` | `static std::unique_ptr<Worker>` | 假士兵，用于等级需求检查 | 防止“要英雄却造新兵” |

### A-3 `Flag`（`src/economy/flag.h:67-242`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `position_` | `Coords` | 节点坐标 |
| `district_center_[2]` | `Warehouse*` | 按 wwWARE/wwWORKER 的区中心仓库 |
| `building_` | `Building*` | 附属建筑（取代 NW 方向道路槽） |
| `roads_[WalkingDir::LAST_DIRECTION]` | `RoadBase*` | 6 方向的路/水路 |
| `ware_capacity_` / `ware_filled_` | `int32_t` | 容量（默认 8）/ 当前货数；`get_waitcost()` 返回 `ware_filled_` |
| `wares_` | `PendingWare*`（`new PendingWare[8]`） | `{WareInstance* ware; bool pending; int32_t priority; OPtr<PlayerImmovable> nextstep;}` |
| `always_call_for_flag_` | `Flag*` | 临时：`update_wares` 时对指定目标旗强制叫搬运工 |
| `capacity_wait_` | `std::deque<OPtr<Worker>>` | 等空位的工人队列 |
| `flag_jobs_` | `std::list<FlagJob>` | 旗任务（`kScout` 等） |
| `act_pending_` | `bool` | `CmdAct` 已排标记 |
| 基类 | `PlayerImmovable`, `RoutingNode` | 经济归属 + 寻路状态字段 |

### A-4 `Request` 与 `Transfer`（`src/economy/request.h:54-164`、`transfer.h:43-95`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `type_` / `index_` / `count_` | `WareWorker` / `DescriptionIndex` / `Quantity` | 需求类型/物资/总数 |
| `exact_match_` | `bool` | 工人是否必须精确匹配（否则可 `can_act_as`） |
| `target_` | `PlayerImmovable&` | 需求方 |
| `target_building_` / `target_productionsite_` / `target_warehouse_` / `target_constructionsite_` | 指针缓存 | 避免热路径 `dynamic_cast`，不匹配为 null（`request.h:139-146`） |
| `economy_` | `Economy*` | 当前经济 |
| `required_time_` / `required_interval_` / `last_request_time_` | `Time` / `Duration` / `Time` | 时间约束 |
| `transfers_` | `std::vector<Transfer*>` | 在途传输，≤ `count_` |
| `callbackfn_` | 函数指针 | 完成后回调 |
| `requirements_` | `Requirements` | 士兵等级等 |
| `Transfer`: `game_`, `request_`, `destination_(OPtr)`, `ware_`/`worker_`, `route_` | | 二选一（ware 或 worker），`route_` 给出下一跳；`get_steps_left()` 用于 `check_imports` |

### A-5 `Bob::Task` / `Bob::State` / `Worker` 任务（`src/logic/map_objects/bob.h:155-211, 359-393`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `Task::name` | `char const*` | 存档按名字反查（`get_task(name)`） |
| `Task::update` / `signal_immediate` / `pop` | 成员函数指针 | update 必须重新调度；signal_immediate 只簿记；pop 清理 |
| `Task::unique` | `bool` | 同任务栈中最多一个 |
| `State::task` | `const Task*` | 当前栈帧对应任务 |
| `State::ivar1..3`, `objvar1`, `svar1`, `coords`, `diranims`, `path*`, `route*`, `program*` | — | 每层独立；`Worker::Action` 另含 `iparam1..7, sparam1/2, sparamv`（`worker.h:50-68`） |
| `Bob::stack_` | `std::vector<State>` | 每次 action 前 `reserve(cap+1)` 保引用 |
| `Bob::actid_` | `uint32_t` | `CmdAct` data；过期 act 被丢弃（`bob.cc:153-160`） |
| `Bob::actscheduled_` / `in_act_` | `bool` | 调度/重入完整性断言 |
| `Bob::signal_` | `std::string` | 最新异步信号 |
| `Bob::linknext_` / `linkpprev_` | `Bob*` / `Bob**` | 节点 Bob 链表 |
| `Bob::walking_`, `walkstart_`, `walkend_`, `anim_`, `animstart_` | — | 行走插值/动画时间 |

`Worker` 字段（`worker.h:75-225`）：`location_(OPtr<PlayerImmovable>)`、`carried_ware_(OPtr<WareInstance>)`、`ware_economy_/worker_economy_`、`transfer_`、`current_exp_`、`ship_serial_`、`planned_incorporation_` 等；静态任务 `taskTransfer`…`taskCarryTradeItem`（`worker.h:211-225`）。

### A-6 命令/同步/AI 结构

| 结构 | 字段 | 说明 |
|---|---|---|
| `Command` | `duetime_(Time)` | 非游戏逻辑命令不存档、不要求各端一致（`command.h:37-46`） |
| `GameLogicCommand` | 继承 | 存档、需并行一致（`command.h:66-80`） |
| `PlayerCommand` | `sender_`, `cmdserial_` | 网络/回放序列化；`cmdserial` 每 duetime 唯一且各端一致（`command.h:82-122`） |
| `CmdQueue` | `game_`, `nextserial_`, `ncmds_`, `cmds_` | `vector<priority_queue<CmdItem>>` 大小 `65536`（`cmd_queue.h:28,90-96`） |
| `CmdItem` | `Command* cmd; int32_t category; uint32_t serial` | category: nongamelogic=0, gamelogic=1, playercommand=2（`cmd_queue.h:51-73`） |
| `SyncWrapper` | `game_`, `target_`, `counter_`, `next_diskspacecheck_`, `dump_`, `dumpfname_`, `syncstreamsave_`, `current_excerpt_id_`, `excerpts_buffer_[32]` | 同步流 + MD5 + `.wss` + 32 段环形摘要（`game.h:477-509`） |
| `AiPersistentState` | `magic_numbers[200]`, `neuron_weights[80]`, `neuron_functs[80]`, `f_neurons[60]`, expedition 常量 | `player.h:170-205` |
| `TargetQuantity` | `permanent`, `last_modified` | `economy.h:107-110` |
| `WarePriority` | `uint32_t value_` | 常量见 §B |

### A-7 寻路结构

| 结构 | 字段 | 说明 |
|---|---|---|
| `Pathfield` | `Queue::Cookie heap_cookie; int32_t real_cost; int32_t estim_cost; uint16_t cycle; uint8_t backlink;` | `pathfield.h:38-59`，16 字节对齐 |
| `Pathfields` | `unique_ptr<Pathfield[]> fields; uint16_t cycle` | `pathfield.h:61-66` |
| `PathfieldManager` | `nrfields_`, `list_(vector<shared_ptr<Pathfields>>)` | `allocate()/clear()` 池化（`pathfield.h:74-87`） |
| `RoutingNode` | ware 与 worker 各一套：`mpf_cycle_*`(u32), `mpf_cookie_*`, `mpf_realcost_*`(i32), `mpf_backlink_*`(ptr), `mpf_estimate_*`(i32) | `routing_node.h:58-105` |
| `RoutingNodeNeighbour` | `nb_(RoutingNode*)`, `cost_(int32_t)` | 边代价（`routing_node.h:35-49`） |
| `Router` | `reset_(std::function<void()>)`, `mpf_cycle{0}` | `router.h:36-57` |
| `RouteAStar<Est_>` | 继承 `BaseRouteAStar{open_, type_, neighbours_, mpf_cycle}` + `Estimator` | `routeastar.h:30-85`；`AStarEstimator`/`AStarZeroEstimator`(175-197) |

### A-8 其他关键结构

- `MessageQueue`（`message_queue.h:32-182`）：`MessageMap = std::map<MessageId, std::unique_ptr<Message>>`；`current_message_id_`；`counts_[3]`；每方法 `MutexLock(kMessages)`；`assert_counts()` 仅调试。
- `Vision`（`vision.h:51-174`）：`uint16_t value_ : 14; uint16_t override_ : 2;`（`kNoOverride=0,kHidden=1,kRevealed=2`）；`seers() = value_>2 ? value_-2 : 0`。
- `BuildingSettings` 族（`building_settings.h:42-131`）：`ProductionsiteSettings{ware_queues/worker_queues: map<DescriptionIndex, InputQueueSetting{max_fill, desired_fill, priority}>, stopped}`；`MilitarysiteSettings{max_capacity, desired_capacity, soldier_preference}`；`TrainingsiteSettings : ProductionsiteSettings`；`WarehouseSettings{ware_preferences, worker_preferences, launch_expedition_allowed, launch_expedition, desired_capacity, max_garrison, soldier_preference}`；`MarketSettings`。
- `TradeInstance`（`trade_agreement.h:40-64`）：`state, sending_player, receiving_player, initiator(OPtr<Market>), receiver, items_to_send, items_to_receive, num_batches`；枚举 `TradeAction{kCancel=0..kExtend=7}`、`NoteTradeChanged::Action`。
- `Bob::Loader::LoadState{objvar1, route}`（`bob.h:410-415`）；`MapObjectSaver::MapObjectRec{fileserial, registered, saved}`（`map_object_saver.h:75-86`）。
- `DescriptionManager::RegisteredObject{script_path, attributes, caller}`（`description_manager.h:106-115`）；`registered_descriptions_/registered_scenario_descriptions_/registered_attributes_/descriptions_being_loaded_/loaded_descriptions_/load_order_`。
- `Path`（`src/logic/path.h`）：`StepVector`（WalkingDir 序列）、`start_`、`end_`；`Route`（`src/economy/route.h`，继承 `IRoute`）保存 `vector<Serial>` 旗序列和 `totalcost_`；`Transfer` 持 `Route`。
- `InputQueue` 族（`src/economy/input_queue.h:40-284`、`wares_queue.h`、`workers_queue.h`）：`index_, max_size_, max_fill_, type_, request_(备用), consume_interval_, callbackfn_`；`WaresQueue` 存 `std::vector<WareInstance*>` 或计数、`WorkersQueue` 存 `std::vector<Worker*>`。

## B. 关键常量与参数表

| 常量/参数 | 值 | 位置 | 作用/触发 |
|---|---|---|---|
| `kGameLogicDelay` | 50 ms | `src/ui/basic/panel.cc:200` | 逻辑线程轮询间隔（≈20 次/秒尝试） |
| `kMaxFPS` / `kDrawDelay` | 30 / `1000/30` ms | `panel.cc:374-375` | UI 绘制帧率 |
| 单机帧时长上限 | 1000 ms | `single_player_game_controller.cc:57-59` | 防卡顿后模拟雪崩 |
| `speed_of_new_game` 默认 | 1000（毫秒/秒） | `single_player_game_controller.cc:37` | 1 倍速 |
| AI `next_ai_think_` 间隔 | 500 ms | `defaultai.cc:245` | AI 思考节流 |
| `kMaxJobs` | 4 | `defaultai.h:158` | 每次 AI 思考最多执行到期任务数 |
| AI 追赶公式 | `sqrt(delay_time / 400)` | `defaultai.cc:310-313` | `delay_time > 2000` 时 |
| `kFieldInfoExpiration` / `kMineFieldInfoExpiration` | 14 s / 20 s | `defaultai.h:163-164` | 可建地/矿地缓存过期 |
| `kNewMineConstInterval` / `kBuildingMinInterval` | 19 s / 25 s | `defaultai.h:165-166` | 同类建筑建造最小间隔 |
| `kMinBFCheckInterval` / `kMinMFCheckInterval` | 5 s / 19 s | `defaultai.h:167-168` | 可建地/矿地重算周期 |
| `kRemainingBasicBuildingsResetTime` | 60 s | `defaultai.h:169` | 基础建筑清单重置 |
| `kBusyMineUpdateInterval` / `kManagementUpdateInterval` | 2 s / 10 min | `defaultai.h:171,173` | 矿更新 / 训练评估 |
| `kStatUpdateInterval` / `kFlagWarehouseUpdInterval` | 15 s / 15 s | `defaultai.h:174-175` | 玩家统计 / 旗到仓库距离 |
| `kDiplomacyInterval` / `kTradingInterval` | 90 s(+0–30 s 随机) | `defaultai.h:176-177` | 外交/贸易评估 |
| `kShipCheckInterval` / `kMarineDecisionInterval` | 5 s / 20 s | `defaultai.h:184-185` | 航海 |
| `kCampaignDuration` / `kTrainingSitesCheckInterval` | 15 min / 15 s | `defaultai.h:191-192` | 军事战役/训练场检查 |
| `kPortsPerTradeShip` / `kWarshipsPerPort` / `kPortDefaultGarrison` | 3 / 2 / 5 | `defaultai.h:188-190` | 航海默认值 |
| `kCommandQueueBucketSize` | 65536 | `src/commands/cmd_queue.h:28` | 时间轮桶数（2 的幂便于取模） |
| `kReplayMagic` / `kCurrentPacketVersion` | `0x2E21A102` / 4 | `src/logic/replay.cc:53-54` | `.wry` 头 |
| `kReplaySyncInterval` | 200 ms | `src/commands/cmd_replay_sync_write.h:26` | 回放写 MD5 周期 |
| `SyncWrapper::kExcerptSize` | 32 | `src/logic/game.h:504` | desync 摘要环形缓冲段数 |
| `SyncEntry` 编码 | 类型高 4 位 / 字节数低 4 位 | `src/logic/game.h:67-107` | 同步流事件类型 |
| `Terrains` 尺寸断言 | `sizeof(DescriptionIndex)*2` | `src/logic/field.h:81-82` | Field 紧凑 |
| `MAX_FIELD_HEIGHT` | 60 | `field.h:33` | 高度上限 |
| `kDefaultMaxFieldHeightDiff` | 5 | `field.h:37` | 地形高差默认上限 |
| `BASE_COST_PER_FIELD` | 1800 ms | `src/logic/map.cc:2027` | 平地一步行走时间 |
| `SLOPE_COST_DIVISOR` / `SLOPE_COST_STEPS` | 50 / 8 | `map.cc:2028-2029` | 坡度代价公式参数 |
| 建筑能力坡度阈值 | ≥4 禁建，≥3 限 SMALL；br 高差 ≥2 禁建；二环 ≥3 限 SMALL；矿需 `br.h - f.h >= 4` | `map.cc:1690-1720` | `calc_nodecaps_pass2` |
| `kConstructionsiteStepTime` | 30000 ms | `constructionsite.h:139` | 工地每步建造时间 |
| 生产失败退避 | 10 s | `productionsite.cc:1126-1132` | `failed_skipped_programs_` |
| `ProductionSite::program_start` 初始延迟 | 10 ms | `productionsite.cc:1119-1120` | |
| `Economy` 定时器默认 | 200 ms | `economy.h:243`、`economy.cc:949-989` | 经济平衡频率 |
| `kTryImportThreshold` | 8（直线节点距离） | `economy.cc:42` | 才允许跨区 import |
| `idletime` 判定 | `now + 15000 + 2*cost - required_time < -200` 暂缓 | `economy.cc:918-930` | 非 active 供给的等待 |
| `kTryOtherSupplyThreshold` | 12（步） | `economy.cc:1289` | 超过才考虑替换远距 transfer |
| `kSupplyReplacementMinSaving` | `12*1800/2 = 10800` | `economy.cc:1293` | 替换最小绝对节省 |
| `kSupplyReplacementRatio` | 4（旧成本 1/4） | `economy.cc:1295` | 替换最小相对节省 |
| `kRoadAnimalPrice` / `kRoadMaxWallet` | 600 / `2.5*600 = 1500` | `road.h:43-44` | 道路升级价/钱包上限 |
| 道路升级阈值 | `wallet_ > 1.5*600 = 900` 且非 busy | `road.cc:509-523` | 请第二个搬运工 |
| 旗容量 | 默认 8 | `flag.h:227` | `ware_capacity_` |
| `Flag::kMaxTransferPriority` | 16 | `flag.h:182` | 归一化优先级上限（之后 FIFO） |
| 旗优先级加成 | 剩余步数<3 → +2；==3 → +1；加 `req.get_normalized_transfer_priority()` | `flag.cc:452-464` | 搬运顺序 |
| `Request` 被逐出黑名单 | `kBlacklistDurationAfterEvict = 18000 ms` | `request.cc:277,291-296` | 被逐工人 18 s 内优先级 0 |
| `Request::get_priority` 封顶 | `max(1, 30000 - cost)` | `request.cc:323-325` | 代价影响上限 30 s |
| `WarePriority` | VeryLow 0 / Low 1 / Normal 64 / High 4096 / VeryHigh `UINT32_MAX` | `ware_priority.cc:27-32` | 请求/搬运权重 |
| 归一化优先级公式 | `factor = log2(weight); return factor + 2 - factor/6;` | `request.cc:347-349` | 输出 0..16 |
| 随机地图 `kAverageElevation` / `kMaxElevation` | `0x80000000` / `0xffffffff` | `map_generator.cc:35-36` | 噪声归一化 |
| `kIslandBorder` / `kMaxElevationHalf` | 10 / `0x80000000` | `map_generator.cc:38-39` | 海岛边缘压平/造物密度阈值 |
| 噪声初值网格/衰减 | 16×16 网格；`ele_fac=0.15`，每轮 `*0.9`，`step/=2` 下限 2 | `map_generator.cc:285-350` | 中点位移 |
| 起点搜索 | 半径 20 内 `FindNodeSize::sizeBig` | `map_generator.cc:814-825` | 玩家起点 |
| 自动保存间隔 | 15 分钟（`kDefaultAutosaveInterval`） | `filesystem_constants.h:76` | `SaveHandler` |
| 最小磁盘空间 | 256 MB | `filesystem_constants.h:25` | 同步流/截图停写 |
| 文件保留 | 临时 7 天/备份 24 h/崩溃 8 周/AI 1 周 | `filesystem_constants.h:31,54,59,98` | 启动清理 |
| `kMaxPlayers` | 见 `widelands.h`（`PlayerNumber`；`Owner_Info_Bitmask` 23 位`static_assert`） | `field.h:270-273` | 地图/命令玩家数上限 |
| 奴隶/工人经验升级 | `needed_experience`（数据定义） | `worker.h`/`worker.cc` | `gain_experience` |
| `kMaxBatches` / `kMaxWaresPerBatch` / `kInfiniteTrade` | 100 / 100 / −1 | `trade_agreement.h:35-38` | 贸易上限 |
| `kShipFleet` 更新间隔 `kFleetInterval` | 4000 ms | `ship_fleet.h:73` | 舰队调度 |
| `kDefaultWinConditionDuration` | 4×60（分钟） | `src/logic/widelands.h:32` | 默认限时胜利 |
| 调试/日志 | `kMutexPriorityLockInterval=2`, `kMutexNormalLockInterval=30`, `kMutexLogicFrameLockInterval=400`, `kStayResponsiveInterval=100` (ms) | `src/base/multithreading.cc:204-207` | 自定义锁重试与 UI 响应 |
| 等锁告警 | >1000 ms 记 WARNING | `multithreading.cc:350-360` | |
| `kMaxZoom` | 4.0f | `src/ui/wui/mapview.cc:31` | 地图缩放上限 |
| `kNumKeyFrames` / 动画时长 | 102 / 500 ms & 1500 ms | `mapview.cc:29-44` | 平滑滚动 |
| `kMinDiskSpace` 等 | 同上 | | |
| 测试超时/并行 | 默认 `-t 10` 分钟；`-j 0` 自动 | `regression_test.py:488,508-513` | 回归框架 |
| `LSAN_ERROR` | 58 | `regression_test.py:117` | LeakSanitizer 退出码 |

## C. 核心算法伪代码/公式（≥3 段）

### C-1 地形行走代价与启发式（`src/logic/map.cc:2027-2046, 2066-2079`）

```
S = 8        # SLOPE_COST_STEPS
D = 50       # SLOPE_COST_DIVISOR
BASE = 1800  # BASE_COST_PER_FIELD, ms

d(slope) = clamp(slope, -S, +∞)
           (slope+S)*(slope+S-1) / (2D)

cost(slope) = BASE * (2D + d_raw(slope) - d_raw(0)) / (2D)
   其中 d_raw(s) = (s+S)*(s+S-1)，源码整数化：calc_cost_d(slope) 先把 slope 夹到 >= -S

step_cost(coords, dir):
    h0 = map[coords].height; h1 = map[neighbour(coords,dir)].height
    return cost(h1 - h0)

estimate(a,b)   = hex_distance(a,b) * BASE
lowerbound(a,b) = hex_distance(a,b) * cost(-S)
path_cost(path) = Σ step_cost(coords_i, path[i])
```

例：平地上坡 slope=0 时 `d_raw(0)-d_raw(0)=0`，cost=1800 ms；下坡 slope<0 时 `d_raw` 小于 `d_raw(0)`，代价下降但最低不为 0（slope=-8 时 `d_raw(-8)=0`，cost=1800*(100-56)/100=792 ms[按公式推得]）。

### C-2 逐单位 A*（`Map::findpath`，`src/logic/map.cc:2254-2410`）

```
findpath(start, end, persist, checkstep, flags, caps_sensitivity, type):
    if start == end: return 0
    if not checkstep.reachable_dest(end): return -1
    limit = persist * estimate(start,end) if persist != 0 else ∞
    lock(kPathfinding); pf = pathfieldmgr.allocate(); pf.cycle += 1
    start_pf = pf[start]; start_pf.real=0; start_pf.estim=lowerbound(start,end)
    start_pf.backlink=IDLE; open.push(start_pf)
    while open not empty:
        cur = open.top(); open.pop()
        if cur.real > limit: break
        if cur == end: break
        dirs = (cur.x+cur.y) odd ? [NW,NE,E,SE,SW,W] : [NW,W,SW,SE,E,NE]
        for d in dirs:
            nb = neighbour(cur, d)
            if not checkstep.allowed(cur, nb, d): continue
            nbpf = pf[nb]
            if nbpf.cycle == pf.cycle and not nbpf.cookie.is_active(): continue  # closed
            c = cur.real + (bidi ? calc_bidi_cost : calc_cost)(cur, d)
            if caps_sensitivity > 0: c += buildcaps_score(nb) * caps_sensitivity
            if nbpf.cycle != pf.cycle:
                nbpf.cycle = pf.cycle; nbpf.real=c; nbpf.estim=lowerbound(nb,end)
                nbpf.backlink=d; open.push(nbpf)
            elif nbpf.real + nbpf.estim > c + nbpf.estim:  # 更优
                nbpf.real=c; nbpf.backlink=d; open.decrease_key(nbpf)
    return cur == end ? cur.real : -1
```

### C-3 经济：`find_best_supply` + 配对（`economy.cc:739-989`）

```
find_best_supply(game, req, &cost, search_radius=∞):
    target = req.target_flag(); second_pass = search_radius < ∞; dist_min = search_radius
    clear possible_*; seen_flags.clear()
    for supp in economy.supplies:
        if supp.nr_supplies(req)==0 or supp.provider_type()==kShip: continue
        f = supp.get_position().base_flag()
        if not seen_flags.insert(f): continue
        if second_pass or not same_district(target, f):
            possible_imports.push(supp); continue
        dist_min = min(dist_min, hex_distance(target.pos, f.pos))
        possible_supplies.push(supp); possible_flags.push(f)
    if not second_pass and possible_imports nonempty and dist_min >= 8:
        for supp in possible_imports:
            d = hex_distance(target.pos, supp.flag.pos)
            if d/2 < dist_min: possible_supplies.push(supp); possible_flags.push(supp.flag); dist_min=min(dist_min,d)
    if possible_flags empty: return null
    if len==1: ok = router.find_route(flags[0], target, &route, type)
    else:      ok = router.find_nearest(flags, target, &route, type)
    best = supply matched to route.get_flag_raw(0); cost = route.get_totalcost(); return best

balance_requestsupply():
    process_requests: 对每个 open request:
        写 sync(kProcessRequests, type, index, target.serial)
        supp = find_best_supply(req, cost)
        if supp == null: continue
        if not supp.is_active():
            idletime = now + 15000 + 2*cost - req.required_time
            if idletime < -200: nexttimer = min(...); continue
        priority = req.get_priority(cost)
        heap.push({req, supp, priority, pairid=++id})
    first0 = heap.top().priority == 0
    while heap not empty:
        pair = heap.pop()
        if invalid or (!first0 and pair.priority==0): nexttimer=200; continue
        pair.req.start_transfer(game, *pair.supp); pair.req.set_last_request_time(now)
        if req still open: nexttimer = 200
    if nexttimer > 0: start_request_timer(nexttimer)
```

### C-4 延迟分裂（`economy.cc:156-220`）

```
check_splits():
    while split_checks not empty:
        (f1,f2) = pop_back()
        if both null: continue
        if one null:   # 端点已毁
            f = surviving; if f.economy != this: continue
            reachable = Dijkstra_Zero(f)   # 收集所有可达旗
            if reachable.size() != flags.size(): split(reachable)
            continue
        if f1.economy != this or f2.economy != this: continue
        astar = RouteAStar<AStarEstimator>(router, type, heuristic=calc_cost_estimate(.pos, f2.pos))
        astar.push(f1); reachable = {}
        loop:
            cur = astar.step()
            if cur == null: split(reachable); break
            if cur == f2: break            # 仍连通，无需处理
            reachable.insert(cur.base_flag())
```

### C-5 生产程序一轮（`productionsite.cc` + `production_program.cc`）

```
ProductionSite::act():
    if program_timer and now >= program_time:
        program_timer = false
        if not can_start_working(): play unoccupied; while stack: program_end(Failed)
        elif stack empty: main_worker.update_task_buildingwork()
        elif top.ip >= top.program.size: program_end(Completed)
        else: program_act()   # execute (*program)[ip]

program_act():
    if is_stopped and ip == 0 and not ignore_stopped:
        program_end(Failed); schedule retry 20 s
    else: action = (*program)[ip]; action.execute(game, this)

ActConsume::execute(): 对输入队列逐类扣减 consumed 组；若有组未满足 -> production_result=缺少说明; program_end(Failed)
                       否则扣库存、记 ware_consumed、program_step()
ActProduce::execute(): produced_wares_ = 清单; 唤醒主工人; 不立即产生对象
get_building_work(): 优先 dropoff/fetchfromflag/produced_wares_/recruited_workers_/超量丢弃，
                     否则缺工人 -> idle 3s，否则栈空 -> 启动 main，转交给当前动作 get_building_work
```

### C-6 战斗一回合（`battle.cc:295-320`）

```
calculate_round():
    attacker = first_strikes ? first : second;  defender = other;  first_strikes ^= 1
    hit = logic_rand() % 100
    if hit >= defender.evade:
        last_attack_hits = true
        attack = attacker.min_attack + logic_rand() % (1 + attacker.max_attack - attacker.min_attack)
        damage = attack - (attack * defender.defense) / 100
    else:
        last_attack_hits = false; damage = 0
```

### C-7 旗图边权与请求优先级（`flag.cc:282-310`、`request.cc:282-350`）

```
edge_cost(flagA, flagB, type):
    c = road.get_cost(direction from A to B)          # 由 calc_cost(Path) 得出，方向敏感
    if type == wwWARE:
        c += c * (A.ware_filled + B.ware_filled) / 2   # 拥堵惩罚
    return c

Request.priority(cost):
    if priority >= VeryHigh: return UINT32_MAX
    if priority <= VeryLow:  return 0
    if target is worker & evicted within 18 s: return 0
    req_time = (target is ConstructionSite) ? required_time : last_request_time
    return weighting(priority) * max(1, now - req_time) * max(1, 30000 - cost)

normalized_transfer_priority():
    VeryHigh -> 16; VeryLow -> 0; else f = log2(weighting); return f + 2 - f/6
```

### C-8 道路钱包（`road.cc:457-524`）

```
charge_wallet():
    wallet -= ((now - last_wallet_charge) / 1000) * carriers_count   # 每秒每搬运工 1
    last_wallet_charge = now
    if wallet < 0:
        wallet = 0
        if busy: 撤销第二搬运工（向 taskRoad 发 "cancel"）；成功后 busy=false; mark_map()

pay_for_road(queue_length):
    wallet += 2 * (carriers_count + 1) * (4*queue_length + path.nsteps)
    charge_wallet()
    if not busy and wallet > 900:   # 1.5 * 600
        wallet -= 600; busy = true; 通知两端旗 mark_map; 为第二槽 request_carrier()
    wallet = min(wallet, 1500)      # 2.5 * 600
```

### C-9 随机地图噪声（`map_generator.cc:255-425`）

```
generate_random_value_map(w,h,rng):
    values[all] = kAverageElevation (0x80000000)
    for x in 0,16,32...: for y in 0,16,32...:
        values[x,y] = rng.rand(); 若 x%32!=0 或 y%32!=0: values[x,y] = (values + avg)/2
    step_x=step_y=min(16, w/h); ele_fac=0.15
    loop until (step_x==2 and step_y==2 evaluated):
        for (x,y) grid step:
            (x0y0, x1y0, x0y1, x1y1) = values at (x,y),(x+step_x,y),(x,y+step_y),(x+step_x,y+step_y) (wrap)
            x_new  = x0y0/2 + x1y0/2 + (ele_fac*rng.rand() - ele_fac*avg)
            y_new  = x0y0/2 + x0y1/2 + (ele_fac*rng.rand() - ele_fac*avg)
            xy_new = (x0y0+x1y0+x0y1+x1y1)/4 + (ele_fac*rng.rand() - ele_fac*avg)
            write midpoints; update min/max
        step_x/=2; step_y/=2 (floor 2); ele_fac *= 0.9
    # 归一化 + 直方图均衡
    for each value: v = (v - min)/(max - min) * kMaxElevation; histo[v >> 22]++
    cum[0]=0; cum[i+1]=cum[i]+histo[i]/numFields
    for each value: value = cum[value >> 22] * kMaxElevation
```

## D. 端到端调用链（带锚点）

### D-1 玩家修路 → 经济 → 搬运（输入/事件 → 状态变更 → 同步/渲染/存档）

1. **输入**：玩家在道路建造模式下左键点击终点，`MapView::handle_mousepress` → `InteractiveBase::road_building_*` 更新 `road_building_mode_->path`（`src/ui/wui/interactive_base.cc:1295-1450` 附近）；确认后 `InteractiveBase::finish_build_road()`（`interactive_base.cc:1376` 起）检查长度/水路长度，调用 `g->send_player_build_road(road_building_mode_->player, *new Widelands::Path(road_building_mode_->path))`（`interactive_base.cc:1411`）；`Ctrl+点击` 还会逐点 `g->send_player_build_flag(...)`（`interactive_base.cc:1435`）。
2. **命令入待发队列**：`Game::send_player_build_road(pid, path)` → `send_player_command(new CmdBuildRoad(get_gametime(), pid, path))`（`src/logic/game.cc:1086-1088`）；`send_player_command` 加 `kCommands` 锁，因当前是 UI 线程（非 `is_logic_thread()`）而推入 `pending_player_commands_`（`game.cc:1039-1048`）。
3. **逻辑线程取走并写入回放**：下一逻辑帧 `InteractiveBase::game_logic_think()`（`interactive_base.cc:902`）→ `Game::think()`（`game.cc:871`）开头排空 `pending_player_commands_`，`do_send_player_command()` 确认 duetime 未过期后调 `ctrl_->send_player_command(pc)`（`game.cc:850-868`；`single_player_game_controller.cc:81-84`）；单机控制器设置 `cmdserial = ++player_cmdserial_` 并 `game_.enqueue_command(pc)`（`game.cc:1056-1064`）：先 `replaywriter_->send_player_command(plcmd)` 写 `.wry`（`replay.cc:247-258`），再 `CmdQueue::enqueue()` 以 `category=cat_playercommand, serial=cmdserial` 放入按 `duetime % 65536` 的桶（`cmd_queue.cc:73-95`）。
4. **执行命令**：同帧 `ctrl_->think()` 后，`Game::think()` 调 `cmdqueue().run_queue(Duration(ctrl_->get_frametime()), get_gametime_pointer())`（`game.cc:882-883`）；当 `game_time_var` 走到 `duetime`，`run_queue` 先写同步流 `SyncEntry::kRunQueue + duetime + cmd.id()`（`cmd_queue.cc:114-119`），再 `c.execute(game_)`：`CmdBuildRoad::execute()` 在需要时从 start+nsteps 重建 `Path`，调 `game.get_player(sender())->build_road(*path)`（`src/commands/cmd_build_road.cc:55-66`）。
5. **状态变更（道路/旗/经济）**：`Player::build_road(path)` 校验后 `Road::create(egbase, start_flag, end_flag, path)`（`src/economy/road.cc:78-94`：新建 `Road`、`set_path` 算双向代价、`init` 链接两旗并 `mark_map` 标记三条边渲染位）。两端旗在 `attach_road` 时发现经济变化，调用 `Economy::check_merge(f1, f2, wwWARE/wwWORKER)`（`economy.cc:127-139`）：若不同经济则合并（较小并入较大，更新目标库存/移旗/`NoteEconomy`），然后 `start_request_timer()` 为合并后的经济排 200 ms 后的 `CmdCallEconomyBalance`（`economy.cc:723-736`）。若新路是水路则 `Waterway` 不合并 worker 经济（仅 ware 经济）。
6. **经济平衡**：200 ms 后 `CmdCallEconomyBalance::execute()` 调 `flag->get_economy(type)->balance(timerid)`（`cmd_call_economy_balance.cc:48-52`）→ `check_splits`（若此前拆过路）→ `recalc_districts`（多源 Dijkstra 重算区中心）→ `create_requested_workers` → `balance_requestsupply`（`process_requests` 写 `kProcessRequests`，`find_best_supply` 用 `Router` A+ 在旗图上算路；`Request::start_transfer` 写 `kStartTransfer` 并创建 `Transfer`/从仓库 `launch_ware` 或旗上启动 `launch_worker`）→ `handle_active_supplies`（写 `kHandleActiveSupplies` + 每个 `(supply, warehouse)` 对，`Supply::send_to_storage`）→ `check_imports`。此时道路两端旗上可能产生搬运请求。
7. **搬运工执行**：新路的第一名搬运工可能是建路时通过 `Road::request_carrier(slot)` 发起的 `Request`（`road.cc:155-190`），由经济匹配从仓库派来；到达后 `request_carrier_callback` 把其放进 `carrier_slots_` 并 `carrier.start_task_road(game)`（`carrier_road.cc:37-43`）。此后每当旗上有货 `Flag::add_ware`（`flag.cc:443-479`）→ `ware.update(game)` → `Flag::call_carrier`（`flag.cc:711-801`）找到对应方向的路并 `road->notify_ware(game, flagid)`（`road.cc:373-387`）→ 遍历 slot 的 `Carrier::notify_ware`（`carrier.cc`）使搬运工在 `taskRoad` 中 `find_pending_ware`（`carrier.cc:260`）或直接信号唤醒 → `start_task_transport` 走 `road.get_path()`；到另一端 `drop_ware` → `flag.add_ware` + `Road::pay_for_road(game, queue_length)` 更新 `wallet_`（`road.cc:505-524`，可能触发升级）。若为工人/工人搬运，则 `Worker::taskTransfer`（`transfer.cc:39-231`）按 `Transfer::get_next_step()` 逐跳走旗/路/建筑。
8. **渲染与存档**：主线程在下一帧 `do_redraw_now()`（`kObjects` 锁内）通过 `MapView::do_draw` → `game_renderer.cc:53` 读取 `Field::road_*` 标记、旗/建筑/搬运工位置与动画；`Road::mark_map` 已写入的 `RoadSegment` 让道路出现。任意时刻保存：`GameSaver::save()`（`game_saver.cc:44-108`）→ `MapSaver::save()`（`map_saver.cc:74-300`：`MapFlagPacket`、`MapRoadPacket`、`MapRoaddataPacket` 保存路/搬运工/钱包/旗库存）→ `GamePlayerEconomiesPacket` 保存 `Economy` 成员与目标库存 → `GameCmdQueuePacket` 保存尚未执行的 `CmdCallEconomyBalance/CmdAct` → `MapScriptingPacket` 保存 Lua 全局环境；整个操作在 `GenericSaveHandler::save()` 的 `kObjects+kLua` 锁内进行（`generic_save_handler.cc:117-120`）。

### D-2 网络同步请求（输入/事件 → 状态 → 网络）

主机 `request_sync_reports()`（`gamehost.cc:2105-2134`）→ 广播 `NETCMD_SYNCREQUEST` + 本地排 `CmdNetCheckSync`；客户端 `handle_syncrequest()`（`gameclient.cc:1138-1147`）→ 同样排 `CmdNetCheckSync`；到 `syncreport_time` 时 `CmdNetCheckSync::execute`（`cmd_net_check_sync.cc:27-29`）调回调 → 两端 `get_sync_hash()`（`game.cc:1020-1024`，MD5 来自 `SyncWrapper::data()` 累积，`game.cc:147-182`）→ 客户端 `NETCMD_SYNCREPORT` → 主机 `check_sync_reports()`（`gamehost.cc:2136-2180`）比较，不一致则 `save_syncstream(true)` + `report_desync(i)`（写 `.wse`，`game.cc:976-1015`）+ `NETCMD_INFO_DESYNC` + 断开并暂停（`networkspeed=0`）。

### D-3 读档/回放恢复（存档 → 状态）

`ReplayReader::ReplayReader`（`replay.cc:61-108`）：读 magic/version → 读 u32 长度 + 内嵌 `.wgf` 字节写 temp → `GameLoader::preload_game/load_game`（`game_loader.cc:64-180`，按 packet 顺序加载地图/玩家/经济/AI/命令队列/Lua）→ `postload_addons` → 删除临时存档 → `game.rng().read_state(*cmdlog_)` → `ReplayGameController::think()` 按 gametime 从日志读 `PlayerCommand`/`CmdReplaySyncRead`（`replay.cc:124-175`）入队 → 与实机相同的 `CmdQueue::run_queue` 执行，`CmdReplaySyncRead` 比对 MD5（`cmd_replay_sync_read.cc:33-57`）。

## E. 证据锚点索引（符号 + `路径:行号`，≥30 条，逐条真实）

| # | 符号/发现 | 路径:行号 |
|---|---|---|
| 1 | `kCommandQueueBucketSize = 65536` 与性能史注释 | `src/commands/cmd_queue.h:28-46` |
| 2 | `CmdQueue::enqueue` 三类命令与 serial | `src/commands/cmd_queue.cc:73-95` |
| 3 | `CmdQueue::run_queue` 逐毫秒 + `kRunQueue` | `src/commands/cmd_queue.cc:97-129` |
| 4 | `Command`/`GameLogicCommand`/`PlayerCommand` 契约 | `src/commands/command.h:47-122` |
| 5 | `kGameLogicDelay = 50` | `src/ui/basic/panel.cc:200` |
| 6 | `Panel::logic_thread`（CAS 状态机） | `src/ui/basic/panel.cc:203-240` |
| 7 | `Panel::do_run`（30 FPS + kObjects + 退出等待） | `src/ui/basic/panel.cc:363-490` |
| 8 | `kObjects` 过宽锁 TODO | `src/ui/basic/panel.cc:427-432` |
| 9 | `GameLogicThread` 启动逻辑线程 | `src/wlapplication.cc:239-256, 946` |
| 10 | `Game::run` 启动流程与关闭回放 | `src/logic/game.cc:614-800` |
| 11 | `Game::think` | `src/logic/game.cc:871-889` |
| 12 | `do_send_player_command` 过期 duetime 顺延 | `src/logic/game.cc:850-868` |
| 13 | `send_player_command`（跨线程入队） | `src/logic/game.cc:1039-1048` |
| 14 | `enqueue_command`（写回放 + 入队） | `src/logic/game.cc:1056-1064` |
| 15 | `Game::logic_rand` 写 `kRandom` | `src/logic/game.cc:1027-1032` |
| 16 | `Game::report_desync` 写 `.wse` | `src/logic/game.cc:976-1015` |
| 17 | `SyncEntry` 枚举 | `src/logic/game.h:67-107` |
| 18 | `SyncWrapper` 与 `kExcerptSize=32` | `src/logic/game.h:477-509` |
| 19 | `SinglePlayerGameController::think`（AI/帧时长） | `src/logic/single_player_game_controller.cc:49-79` |
| 20 | `Economy::check_merge`/`check_split` | `src/economy/economy.cc:127-154` |
| 21 | `Economy::check_splits`（延迟分裂 A*） | `src/economy/economy.cc:156-220` |
| 22 | `Economy::needs_ware_or_worker` | `src/economy/economy.cc:513-591` |
| 23 | `Economy::start_request_timer` → `CmdCallEconomyBalance` | `src/economy/economy.cc:723-736` |
| 24 | `Economy::find_best_supply`（两段筛选） | `src/economy/economy.cc:739-890` |
| 25 | `Economy::process_requests` / `balance_requestsupply` | `src/economy/economy.cc:894-989` |
| 26 | `Economy::create_requested_worker` | `src/economy/economy.cc:991-1133` |
| 27 | `Economy::handle_active_supplies` | `src/economy/economy.cc:1162-1244` |
| 28 | `Economy::recalc_districts` | `src/economy/economy.cc:1252-1283` |
| 29 | `kTryOtherSupplyThreshold=12` 与 `check_imports` | `src/economy/economy.cc:1289-1367` |
| 30 | `Economy::balance` 五阶段与 timerid 守卫 | `src/economy/economy.cc:1370-1390` |
| 31 | `kTryImportThreshold = 8` | `src/economy/economy.cc:42` |
| 32 | `Economy` 字段与延迟分裂设计注释 | `src/economy/economy.h:57-110, 261-305` |
| 33 | `Flag::get_neighbours`（拥堵权重） | `src/economy/flag.cc:282-320` |
| 34 | `Flag::add_ware`（优先级计算） | `src/economy/flag.cc:443-479` |
| 35 | `Flag::call_carrier` | `src/economy/flag.cc:711-801` |
| 36 | `Road::request_carrier` / `request_carrier_callback` | `src/economy/road.cc:155-190` |
| 37 | `Road::charge_wallet` / `pay_for_road` | `src/economy/road.cc:457-524` |
| 38 | `kRoadAnimalPrice=600` / `kRoadMaxWallet` | `src/economy/road.h:43-44` |
| 39 | `Request::get_priority` | `src/economy/request.cc:282-326` |
| 40 | `Request::get_normalized_transfer_priority` | `src/economy/request.cc:329-350` |
| 41 | `Request::start_transfer` | `src/economy/request.cc:412-450` |
| 42 | `WarePriority` 等常量值 | `src/economy/ware_priority.cc:27-32` |
| 43 | `RouteAStar::push/step` | `src/economy/routeastar.h:102-169` |
| 44 | `Router::find_route/find_nearest/assign_cycle` | `src/economy/router.cc:34-137` |
| 45 | `RoutingNode` 字段 | `src/economy/routing_node.h:58-105` |
| 46 | `Field` 布局与 `static_assert` | `src/logic/field.h:55-303` |
| 47 | `NodeCaps` 位定义 | `src/logic/nodecaps.h:24-60` |
| 48 | `Pathfield` / `Pathfields` | `src/logic/pathfield.h:38-88` |
| 49 | `Map::calc_nodecaps_pass1`（可走/可游/旗） | `src/logic/map.cc:1486-1632` |
| 50 | `Map::recalc_nodecaps_pass2`（尺寸/坡度/矿/港） | `src/logic/map.cc:1635-1725` |
| 51 | 寻路代价常量与公式 | `src/logic/map.cc:2027-2079` |
| 52 | `Map::findpath`（A* 主循环） | `src/logic/map.cc:2254-2410` |
| 53 | `kPathfinding` 锁在 `findpath` 内 | `src/logic/map.cc:2294` |
| 54 | 随机地图噪声/直方图均衡 | `src/editor/map_generator.cc:255-425` |
| 55 | 地形分类 `figure_out_terrain` | `src/editor/map_generator.cc:430-590` |
| 56 | `create_random_map` 总流程 | `src/editor/map_generator.cc:591-845` |
| 57 | `Bob::Task`/`State` 说明 | `src/logic/map_objects/bob.h:77-211` |
| 58 | `Bob::act`（actid 过滤）/`schedule_act`/`push_task`/`pop_task`/`send_signal` | `src/logic/map_objects/bob.cc:153-360` |
| 59 | `MapObject::schedule_act` → `CmdAct` | `src/logic/map_objects/map_object.cc:540-551` |
| 60 | `CmdAct::execute`（写 `kCmdAct`） | `src/commands/cmd_act.cc:37-50` |
| 61 | `Worker::taskDropoff`/`dropoff_update` | `src/logic/map_objects/tribes/worker_tasks/dropoff.cc:25-107` |
| 62 | `Worker::taskTransfer`/`transfer_update` | `src/logic/map_objects/tribes/worker_tasks/transfer.cc:32-231` |
| 63 | `Carrier::taskRoad`/`road_update` | `src/logic/map_objects/tribes/worker_tasks/carrier_road.cc:30-121` |
| 64 | `Carrier::pickup_from_flag`/`drop_ware` | `src/logic/map_objects/tribes/carrier.cc:83-160` |
| 65 | `ProductionSite::act`/`program_act` | `src/logic/map_objects/tribes/productionsite.cc:851-923` |
| 66 | `ProductionSite::get_building_work` | `src/logic/map_objects/tribes/productionsite.cc:989-1092` |
| 67 | `ProductionSite::program_start/program_end` | `src/logic/map_objects/tribes/productionsite.cc:1106-1185` |
| 68 | `ActReturn::execute` / `EconomyNeedsWare::evaluate` | `src/logic/map_objects/tribes/production_program.cc:447-450, 746-800` |
| 69 | `ActConsume::execute` | `src/logic/map_objects/tribes/production_program.cc:1231-1370` |
| 70 | `ActProduce::execute`（登记清单） | `src/logic/map_objects/tribes/production_program.cc:1389-1410` |
| 71 | `ConstructionSite::get_building_work` | `src/logic/map_objects/tribes/constructionsite.cc:602-700` |
| 72 | `kConstructionsiteStepTime=30000` | `src/logic/map_objects/tribes/constructionsite.h:139` |
| 73 | `Warehouse::can_create_worker/create_worker` | `src/logic/map_objects/tribes/warehouse.cc:1338-1408` |
| 74 | `Battle::calculate_round` 公式 | `src/logic/map_objects/tribes/battle.cc:295-320` |
| 75 | `CmdAttack` 序列化/执行 | `src/commands/cmd_attack.cc:32-123` |
| 76 | `DefaultAI::think`（节流/任务池） | `src/ai/defaultai.cc:232-580` |
| 77 | `kMaxJobs=4` 与 AI 周期常量 | `src/ai/defaultai.h:158-196` |
| 78 | `BuildingHints` 字段 | `src/ai/ai_hints.h:30-104` |
| 79 | `AiPersistentState` 基因组 | `src/logic/player.h:170-205` |
| 80 | `ManagementData::review` 适应度 | `src/ai/ai_help_structs.cc:540-600` |
| 81 | `AiDnaHandler::fetch_dna/dump_output` | `src/logic/ai_dna_handler.cc:25-127` |
| 82 | `Player::Field`（军事影响/视野） | `src/logic/player.h:210-360` |
| 83 | `Vision` 编码与位域 | `src/logic/vision.h:30-51, 169-174` |
| 84 | `MessageQueue`（kMessages 锁） | `src/logic/message_queue.h:32-182` |
| 85 | `TradeInstance`/`TradeAction` | `src/logic/trade_agreement.h:35-108` |
| 86 | `BuildingSettings` 族 | `src/logic/map_objects/tribes/building_settings.h:42-131` |
| 87 | `DescriptionManager::register_directory/register_description` | `src/logic/map_objects/description_manager.cc:74-210` |
| 88 | `Descriptions::ensure_tribes_are_registered/load_tribe` | `src/logic/map_objects/descriptions.cc:551-572` |
| 89 | `LuaDescriptions::new_productionsite_type/new_tribe` | `src/scripting/lua_root.cc:831-935` |
| 90 | `LuaDescriptions::modify_unit` 文档 | `src/scripting/lua_root.cc:943-960` |
| 91 | `LuaCoroutine::resume` 锁序 | `src/scripting/lua_coroutine.cc:70-90` |
| 92 | `persist_object/unpersist_object` 与白名单 | `src/scripting/persistence.cc:151-300` |
| 93 | `MapScriptingPacket::read/write` | `src/map_io/map_scripting_packet.cc:90-147` |
| 94 | `ReplayReader/Writer` 格式 | `src/logic/replay.cc:53-268` |
| 95 | `CmdReplaySyncWrite` 自续约 | `src/commands/cmd_replay_sync_write.cc:27-32` |
| 96 | `GameSaver::save` 六步 | `src/game_io/game_saver.cc:44-108` |
| 97 | `GameLoader::load_game` | `src/game_io/game_loader.cc:64-180` |
| 98 | `MapSaver::save` packet 顺序 | `src/map_io/map_saver.cc:74-300` |
| 99 | `WidelandsMapLoader` 旧 `binary/bob` 兼容 | `src/map_io/widelands_map_loader.cc:266-273` |
| 100 | `MapObjectSaver` 序号映射 | `src/map_io/map_object_saver.h:30-90` |
| 101 | `GenericSaveHandler::save` 锁与备份 | `src/logic/generic_save_handler.cc:117-205` |
| 102 | `NetworkTime` 弹性时间 | `src/network/network.h:85-113` |
| 103 | `GameHost::request_sync_reports/check_sync_reports` | `src/network/gamehost.cc:2105-2180` |
| 104 | `GameClient::handle_playercommand/handle_syncrequest/handle_desync` | `src/network/gameclient.cc:1123-1228` |
| 105 | 同步协议注释 | `src/network/network_protocol.h:255-360` |
| 106 | `RenderQueue` 延迟渲染与放弃实验注释 | `src/graphic/render_queue.h:40-197` |
| 107 | `draw_terrain` 入队 | `src/graphic/game_renderer.cc:53-105` |
| 108 | `MiniMapLayer` 与增量小地图 | `src/graphic/minimap_renderer.h:30-100` |
| 109 | `MutexLock`/`Multithreading` 借用/死锁 | `src/base/mutex.h:34-72`；`src/base/multithreading.cc:107-162, 266-478` |
| 110 | `regression_test.py` 无头测试框架 | `regression_test.py:120-375, 516-575` |
| 111 | `stable_save.lua` | `test/scripting/stable_save.lua:1-51` |
| 112 | 数据驱动样例（建筑/氏族的 init.lua） | `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua:5-67`；`data/tribes/initialization/barbarians/init.lua:1-29` |
| 113 | 地形定义样例（含废弃字段注释） | `data/world/terrains/desert/beach/init.lua:46-50, 75-80, 177-190` |
| 114 | Lua 协程 `run/sleep/wake_me` | `data/scripting/coroutine.lua:36-77` |
| 115 | `CMakeLists.txt` C++17 | `CMakeLists.txt:389` |

## F. 项目专有术语 / 枚举速查

| 术语 | 含义 | 锚点 |
|---|---|---|
| Bob | 可移动/可行动的 MapObject（工人、士兵、搬运工、动物、船等），继承 `MapObject` | `src/logic/map_objects/bob.h:78-80` |
| Immovable / BaseImmovable | 固定在节点上的对象（旗、路、建筑、树、岩石…），每节点至多一个 | `field.h:278`；`map_object.h` |
| Flag | 节点上的旗：最多 8 格货、6 方向道路/水路（NW 方向可为建筑）、有向图 RoutingNode | `flag.h:51-88` |
| RoadBase / Road / Waterway | 连接两旗的路径；`Road` 可升级为双搬运工（wallet/busy）、`Waterway` 仅货物可用（渡船/船） | `roadbase.h`；`road.h:46-120` |
| Economy | 同一路网连通的旗/建筑集合（每个对象有 ware/worker 两个经济） | `economy.h:57-88` |
| District（经济区） | 每个旗归属最近仓库；库存目标按区均分；`recalc_districts` 多源 Dijkstra | `economy.cc:1252-1283` |
| Supply / Request / Transfer | 供给（仓库/旗/船）/ 需求（建筑/路）/ 一次在途运输 | `supply.h:35-51`；`request.h:43-60`；`transfer.h:36-56` |
| Carrier | 道路上的搬运工（`Road::carrier_slots_`，每路 1–2 名），`taskRoad`/`start_task_transport` | `road.h:63-78`；`carrier_road.cc:30-106` |
| `WarePriority` | 请求优先级五档（VeryLow/Low/Normal/High/VeryHigh），权重 0/1/64/4096/UINT32_MAX | `ware_priority.cc:27-32` |
| `StockPolicy` | 仓库对某物资策略：Normal/Prefer/DontStock/Remove | `warehouse.h:100-128` |
| `TargetQuantity` | 经济对某物资的目标库存 `{permanent, last_modified}` | `economy.h:107-110` |
| `SupplyProviders` | 供给提供者：kWarehouse/kFlagOrRoad/kShip | `supply.h:35` |
| `WareWorker` | `wwWARE=0`/`wwWORKER=1`（位或=1 可作数组下标） | `src/logic/map_objects/tribes/wareworker.h:29`；`src/economy/flag.h:222` |
| `NodeCaps` | 节点能力位：BUILDCAPS_SMALL/MEDIUM/BIG/FLAG/MINE/PORT + MOVECAPS_WALK/SWIM | `nodecaps.h:24-60` |
| `TerrainDescription::Is` | 地形属性位：kArable=0,kWalkable=1,kWater=2,kUnreachable=4,kMineable=8,kUnwalkable=16 | `terrain_description.h:41-48` |
| `VisibleState` / `Vision` | 未探索=0/曾见=1/可见=2；`Vision` 值 `2+n` 表观察者数，`override_` 可 kHidden/kRevealed | `vision.h:28-51,169-174` |
| `SyncEntry` | 同步流事件枚举（高 4 位类型+低 4 位字节数）：kDesync/kDestroyObject/kProcessRequests/kHandleActiveSupplies/kStartTransfer/kRunQueue/kRandomSeed/kRandom/kCmdAct/kBattle/kBobSetPosition | `game.h:67-107` |
| `Command` / `GameLogicCommand` / `PlayerCommand` | 命令三层：任意 / 存档+确定性 / 玩家可网络 | `command.h:37-122` |
| `GameController` | 单机/主机/客户端/回放策略接口（`think`, `send_player_command`, `get_frametime`, `real_speed`, ...） | `game_controller.h:41-108` |
| `BuildingSettings` | 建筑可配置设置（生产输入上限/优先级/停开、驻军容量/偏好、仓库策略等） | `building_settings.h:42-131` |
| `ConstructionSite` / `DismantleSite` | 工地/拆除地（`PartiallyFinishedBuilding` 子类，步骤 30 s） | `constructionsite.h:54-164` |
| `ProductionProgram` / `WorkerProgram` | 生产建筑/工人的动作程序（Lua 字符串解析为 `Action` 对象） | `production_program.h:40-100`；`worker_program.h:31-135` |
| `BuildingObserver` / `ProductionSiteObserver` / `MilitarySiteObserver` | AI 对各类建筑的统计观察者 | `ai_help_structs.h:471,559,569` |
| `SchedulerTaskId` / `SchedulerTask` | AI 任务枚举（90 行起）与任务结构（`due_time`, `priority`, `call_count`, 计时） | `ai_help_structs.h:90,812` |
| `ManagementData` | AI 管理评分/魔法数容器（`review`, `get_military_number_at`） | `ai_help_structs.h:744` |
| `AiType` | `kVeryWeak/kWeak/kNormal` | `ai_hints.h:30` |
| `AiPersistentState` | 玩家对象上的 AI 持久数据（基因组/远征常量） | `player.h:170-205` |
| `register.lua` / `init.lua` | 描述注册表（仅名字/属性）与真正的描述定义脚本 | `description_manager.cc:74-130` |
| `preload.lua` / `postload.lua` | Add-on 钩子：注册前/全部加载后执行 | `descriptions.cc:81-95`；`editor_game_base.cc:300-328` |
| `modify_unit` | Add-on postload 中修改已加载描述的 Lua API | `lua_root.cc:943-960` |
| `__skip_if_exists` / `__replace_if_exists` | Add-on 覆盖策略属性 | `description_manager.cc:132-180` |
| `WidelandsTestCase` | 回归测试用例（随机 homedir、`--fail-on-errors`、超时、LSAN） | `regression_test.py:120-230` |
| 文件扩展名 | `.wgf` 存档、`.wmf` 地图、`.wry` 回放、`.wss/.wse` 同步流/摘要、`.wad` Add-on、`.wai` AI DNA、`.wcd` 战役数据 | `filesystem_constants.h:61-90` |
| `Economy::balance` 五阶段 | check_splits → recalc_districts → create_requested_workers → balance_requestsupply → handle_active_supplies → check_imports | `economy.cc:1370-1390` |

## G. 未验证项与待核验清单

1. **未编译/未运行**：本报告完全基于静态源码阅读与仓库文件统计，未执行 CMake 构建、`regression_test.py`、单元测试或任何基准测试；所有“性能”结论来自源码注释或设计结构。
2. **未追到定义的值/细节**：
   - `SYNCREPORT_INTERVAL`（在 `gamehost.cc:1914-1925` 引用）具体数值未定位；
   - `kMaxPlayers` 定义位置（`src/logic/widelands.h`）与 `Player_Number_Bitmask` 23 位推算的实际最大玩家数未核对；
   - `MapObjectSaver::get_object_file_index` 的具体序号分配算法与 `MapObjectLoader` 的两阶段恢复细节未逐行核对；
   - `RNG`（`src/base/random.h`）算法（Mersenne Twister/自实现）与 `RNG::write_state` 的字节格式未读；
   - `InputQueue::update`（自动创建/取消 `Request` 的具体逻辑）与 `WaresQueue` 落货/发货路径未逐行读；
   - `ProductionProgram` 的 `ActConstruct`/`ActTrain`/`ActFind*` 完整实现与 `WorkerProgram` 各 `parse_*` 函数未逐行读；
   - `Carrier::notify_ware`/`start_task_transport`/`Carrier::find_pending_ware` 内部细节只读函数签名与注释级；
   - `Warehouse::act` 的生成无成本工人（`enable_spawn`）与驻军请求（`SoldierRequest`）细节未逐行；
   - `MilitarySite::act`/`send_attacker`、`TrainingSite` 训练逻辑、`defaultai_warfare.cc`/`defaultai_seafaring.cc` 完整决策规则未逐行读；
   - `Ship`/`ShipFleet`/`ShippingSchedule`/`PortDock`/`FerryFleet` 调度算法未读完整（只读头与结构）；
   - `Economy` 的 `has_building`/`find_closest_occupied_productionsite`/`WarehouseSupply::nr_supplies/launch_*`/`IdleWorkerSupply`/`SoldierRequest` 内部未完整核对；
   - `EconomyDataPacket`/`GameCmdQueuePacket`/`MapBuildingdataPacket` 的逐字段格式未逐个打开核对（只确认文件路径与 packet 名）；
   - `Lua` 绑定文件中 `lua_game.cc`/`lua_map.cc`/`lua_ui.cc` 的 API 清单未完整枚举；
   - `src/ui` 各窗口/编辑器工具、`src/graphic/gl/*` 着色器、`src/audio`、`src/chat`、`src/notifications` 实现、`src/website` 未读；
   - `defaultai` 的 `update_buildable_field`/`construct_building`/`check_productionsites` 内部上千行评分公式只做了结构和入口级阅读；
   - 其他 4 个部落（amazons/atlanteans/empire/frisians）的 Lua 数据未抽样对比；
   - `doc/sphinx` 其他 rst（`lua_index`、`add-ons.rst`、`tutorial.rst` 等）未读；
   - `utils/` 脚本（除 `syncstream` 文件名外）与 `.github/workflows/*.yaml` 未细读；
   - `.clang-tidy`/`.clang-format`/代码检查规则的细节未读。
3. **推断/归纳标注**：报告中“[推断]/[归纳]”标记的句子均为阅读后推论，例如：
   - “AI 是大地图 CPU 主热点”（基于 `defaultai.h:61-70` 的 TODO 与 `update_buildable_field` 的 O(区域) 迭代）；
   - “§11 适配代价评级”与“迁移清单”为经验判断；
   - `Field` 约 40 字节、`Pathfield` 16 字节对齐是依据源码 `static_assert`/注释的推算；
   - `training_wheels` 被屏蔽的原因是功能未完成/待重做（注释只说 `Re-add after v1.0`）；
   - “`data/world/init.lua` 为编辑器专用入口”由该文件头注释直接支持，非推断。
4. **文档与代码不一致处**（已在 §14 列出）：`implementation.rst` 旧类名/文件名；`geometry.rst` 说边无属性；README 的 Python 版本；以及 `data/tribes/initialization/barbarians/units.lua` 中个别 `pgettext` 文案不影响机制。
5. **版本差异**：仅针对本快照；1.4 之后的改动可能改变行号/常量/行为。
6. **测试覆盖**：未核对 `test/` 下各 `.lua` 是否覆盖本报告所述全部机制；`regression_test.py` 的 `discover_*` 依赖 `test/maps/*` 内 `scripting/test*.lua`，各测试内容未逐一阅读。

## H. 全模块覆盖表与仓库普查

（全模块覆盖表见 `REPORT.md` §1 末表，逐目录列出职责、关键文件、是否精读、核心机制与可借鉴点；此处补充分类普查数据。）

- `src/` 子目录行数（`.cc+.h` 合计 302,434 行）：ui 83,170；logic 65,889；scripting 33,217；graphic 20,009；economy 15,881；ai 15,145；network 12,726；third_party 10,221；map_io 9,328；commands 8,449；base 5,885；io 5,169；editor 5,108；game_io 2,366；website 1,698；sound 1,681；notifications 498；chat 126。考虑 `third_party` 与 `website` 后，可维护游戏代码约 29 万行；其中 UI 占 28%，logic+economy+ai+commands 合计约 38%，是工程重心。
- 文件扩展名（仓库级，含 `.git` 外）：`.png` 17,593、`.lua` 2,314、`.po` 1,664、`.ogg` 148，另有 `.wmf` 地图目录、`.wgt` 模板、`.wad` Add-on、`.json` 54 等。
- `data/` 结构：`tribes/{buildings/{productionsites,militarysites,trainingsites,warehouses,markets,partially_finished},economy_profiles,immovables,initialization/{amazons,atlanteans,barbarians,empire,frisians},scripting/{help},ships,wares,workers}`；`world/{critters,immovables,init.lua,map_generation.lua,pics,resources,terrains}`；`scripting/{coroutine.lua,editor,field_animations.lua,help.lua,infrastructure.lua,messages.lua,objective_utils.lua,richtext.lua,set.lua,starting_conditions.lua,table.lua,training_wheels,ui.lua,win_conditions}`；`templates/{campaigns.lua,default,new_game_template}`；`txts/{ABOUT.lua,AUTHORS.lua,LICENSE.lua,README.lua,TRANSLATORS.lua,help,tips}`；`campaigns/`、`maps/`、`i18n/`、`images/`、`music/`、`sound/`、`shaders/`、`ai/`。
- 测试：`test/maps` 11 个 `.wmf`（`all_tribes, Aquila, expedition, lua_persistence, lua_testsuite, market_trading, place_buildings, plain, port_space, ship_transportation, two_ponds`）；`test/scripting` 5 个公共脚本（`check_game_end.lua, load_and_quit.lua, lunit.lua, stable_save.lua, wait_save_and_quit.lua`）；`test/templates` 9 个 `.wgt`+`.lua` 夹具（`test_alldefaults`、`test_discovery-territorial_lord`、`test_fortified_village-artifacts`、`test_headquarters-defeat_all`、`test_new_world-territorial_time`、`test_poor_hamlet-endless_game`、`test_struggling_outpost-wood_gnome`、`test_trading_outpost-collectors`、`test_village-hq_hunter`）；C++ 单元测试位于 `src/{ai,base,economy,graphic/text,io/filesystem,notifications,scripting,third_party/tinygettext}/test/`（`src/economy/test/test_road.cc`、`test_routing.cc`；`src/ai/test/test_ai.cc`、`test_ga.cc` 等）。
- CI：`.github/workflows/` 13 个 yaml（`build.yaml`、`build_codecheck.yaml`、`build_clang_tidy.yaml`、`build_testsuite.yaml`、`build_macos.yaml`、`build_windows.yaml`、`build_windows_msvc.yaml`、`build_windows_arm.yaml`、`build_appimage.yaml`、`i18n.yaml`、`pre-build_checks.yaml`、`clean_prerelease.yaml`、`check_vcpkg.yaml`），`build.yaml` 用 `dorny/paths-filter` 按变更路径触发不同 job（`CMakeLists.txt` 选项 `OPTION_BUILD_TESTS/OPTION_BUILD_CODECHECK/OPTION_ASAN/OPTION_TSAN`）。

## I. 源码原文摘录（关键短片段）

### I-1 `Economy` 头注释对延迟分裂与双经济的说明（`src/economy/economy.h:70-87`）

> Splitting and merging economies are relatively expensive operations, and in particular during game shutdown or when a large network is destroyed in a military operation, cascading economy splits could take a lot of processing time. For this reason, economies do not split immediately when a road is destroyed, but instead keep track of where a potential split occurred and evaluate the split lazily. ... Everything that has economies now has one economy that handles only wares and one that handles only workers. The reason for this design is that two road networks connected only by ferries are the same economy from the ware point of view, but separate economies from a worker's point of view. This fix involves the least amount of code duplication.

### I-2 `CmdQueue` 性能史注释（`src/commands/cmd_queue.h:30-46`）

> It used to be implemented as a priority_queue sorted by execution_time, serial and type of commands. This proved to be a performance bottleneck on big games. I then changed this to use a constant size hash_map[gametime] of priority_queues. This allows for ~O(1) access by time ... The price we pay is that when saving, we also have to traverse till we no longer find any new command to write. This could theoretically take forever but in my tests it was not noticeable.

### I-3 `Bob` 任务栈语义（`src/logic/map_objects/bob.h:104-128`）

> A Task is ended by pop_task(). Note, however, that pop_task() can only be called from a Task's update() function. If you want to interrupt the current Task for some reason, you should call send_signal(). ... One of the following things must happen during update(): Call schedule_act() to schedule the next call to update(); Call skip_act() if you really don't want to act until a signal occurs; Call pop_task() to end the current task; Send a new signal via send_signal().

### I-4 `MutexLock` 设计警告（`src/base/mutex.h:36-37`）

> Use MutexLocks sparingly. They are there to safeguard bottlenecks in the code where concurrency must not be allowed, at the cost of performance.

### I-5 `Panel::do_run` 锁序 TODO（`src/ui/basic/panel.cc:427-432`）

> TODO(tothxa): This is overbroad locking. Should be refined, but that needs a lot of hunting down problems. Since the addition of Lua plugin timers, which run their actions in the UI thread, this requires that all Lua entry points are guarded first by the kObjects, then by the kLua locks, otherwise deadlocks may occur when Lua code calls functions that need kObjects, due to the different locking order.

### I-6 `Game::think` 保存时机 TODO（`src/logic/game.cc:878-881`）

> TODO(sirver): This is not good. Here, it depends on the speed of the computer and the fps if and when the game is saved - this is very bad for scenarios and even worse for the regression suite (which relies on the timings of savings).

### I-7 `RenderQueue` 放弃的并行实验（`src/graphic/render_queue.h:63-66`）

> Non overlapping rectangles can be drawn in parallel, ignoring z-order. I experimented with a linear algorithm to find all overlapping rectangle pairs (see bzr history), but it did not buy the performance I was hoping it would. So I abandoned this idea again.

### I-8 地形定义中的废弃字段与限制（`data/world/terrains/desert/beach/init.lua:46-50, 70-80`）

> **editor_category** *Deprecated*. ... **tooltips** *Deprecated*. ... *Note: There is currently some interdependency between `is` and `valid_resources`, so not all combinations are possible. See Issue #2038 for more information.*

### I-9 随机地图起点分配的自嘲（`src/editor/map_generator.cc:733-736`）

> // This is a kinda dump algorithm -> we generate a random number and increase it until it fits. However it's working and simple ;) - if you've got a better idea, feel free to fix it.

### I-10 AI 改进 TODO 列表（`src/ai/defaultai.h:61-70`）

> // - Improve update code - currently the whole buildable area owned by defaultAI is rechecked after construction of a building or a road. Instead it would be better to write down the changed coordinates and only check those and surrounding ones. ... // - handling of trainingsites (if supply line is broken - send some soldiers out, to have some more forces...)


## J. 复现与核验指南（如何自查本报告的关键结论）

本附录的每条结论都可以在不编译、不运行游戏的前提下，用只读命令复核。建议按以下顺序抽查：

1. **确认版本与统计口径**：在 `repos/13-widelands` 执行 `git log -1 --format=%H` 应得到 `c8a9ea134ba99eda297cc38be7ef50e5a807e761`；统计源码行数用 `find src -name '*.cc' -o -name '*.h' | xargs cat | wc -l`（注意不要用 `xargs wc -l | tail -1`，它只显示最后一批文件的小计）；检查 TODO/FIXME 数量用 `Grep` 搜索 `TODO|FIXME`（仓库无 FIXME，约 531 处 TODO）。
2. **检查单一时间轮与三类命令**：打开 `src/commands/cmd_queue.h` 第 28 行确认桶数为 65536；打开 `cmd_queue.cc` 第 73–129 行确认 `enqueue` 按 `duetime % kCommandQueueBucketSize` 落桶、`run_queue` 逐毫秒推进并在每个命令前写 `SyncEntry::kRunQueue`；打开 `command.h` 第 47–122 行确认三层命令的存档/网络契约。
3. **检查线程模型**：在 `src/ui/basic/panel.cc` 查 `kGameLogicDelay`(200 行)、`logic_thread`(203–240 行)、`do_run`(363–490 行)；在 `src/base/multithreading.cc` 查 204–207 行的四个重试间隔常量；在 `src/wlapplication.cc` 查 239–256 行与 946 行 `GameLogicThread` 的启动点。
4. **检查经济无独立线程**：搜索 `CmdCallEconomyBalance`（`src/commands/cmd_call_economy_balance.cc`）以及 `Economy::start_request_timer`（`src/economy/economy.cc:723-736`），可确认所有经济平衡都由逻辑线程的命令队列驱动，而不是独立线程；`Economy::balance` 五阶段在 `economy.cc:1370-1390`。
5. **检查 CLI 开关**：在 `src/wlapplication.cc:1786-1856,1891,1912-1913` 查 `--nosound`、`--fail-on-lua-error`、`--fail-on-errors`、`--verbose`、游戏类型选项表（`editor`/`replay`/`new_game_from_template`/`loadgame`/`scenario`，`wlapplication.cc:1844-1858`）、`--script` 与 `--write_syncstreams`；回归脚本在 `regression_test.py:169-183` 拼装这些参数，可验证无头回归测试的启动方式（仓库中不存在 `--nosplash` 开关）。
6. **检查数据驱动注册顺序**：从 `data/tribes/` 的 `register.lua` 与 `init.lua` 出发，对照 `src/logic/map_objects/description_manager.cc:74-210` 的 `register_directory` / `register_description`，可验证“先登记名字、后懒加载定义”的两阶段流程；`Descriptions::ensure_tribes_are_registered` 在 `descriptions.cc:551-572`。
7. **检查存档包顺序**：读 `src/map_io/map_saver.cc` 第 74–300 行的 `MapSaver::save` 与 `src/game_io/game_saver.cc` 第 44–108 行，可逐一核对本报告第 9 章列出的 packet 种类与先后关系。
8. **检查 Lua 脚本钩子与 Mod 覆盖**：读 `data/tribes/initialization/barbarians/init.lua`、`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua` 与 `data/scripting/coroutine.lua`，对照 `src/scripting/lua_root.cc` 的 `new_productionsite_type` / `modify_unit` 即可验证数据与 C++ 的接口边界。

需要注意的核验陷阱：仓库中的行号是快照行号，任何上游提交都会使其偏移；`data/` 与 `src/` 的统计口径不同（前者按文件数，后者按行数）；部分结论属于 [推断]（如 AI 是大地图 CPU 主热点、迁移清单的代价评级），无法仅靠静态阅读给出实测证明，需运行 `regression_test.py` 或性能剖析后才能定论。若在别的版本上复核，请先重新搜索符号名而不是直接使用行号。
