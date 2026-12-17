## 6. 关键数据模型与数据结构

以下字段表均直接对照本仓库源码（类型、语义、布局、容器选型及原因一并给出）。内存大小为推导值（按 LP64、`DescriptionIndex`/`Serial` 为 uint32 计）[推断]；源码自带 `static_assert(sizeof(...))` 的地方以源码为准。

### 表 6-1 `Field`（`src/logic/field.h:55-303`，`#pragma pack(push, 1)`，每节点约 40 字节[推断]）

| 字段 | 类型（源码） | 语义 | 布局/备注 |
|---|---|---|---|
| `bobs` | `Bob*` | 该节点 Bob 单链表头 | `Bob::linknext_` 链接；`get_first_bob()` |
| `immovable` | `BaseImmovable*` | 节点上唯一 immovable（旗/路/建筑/岩石/树等） | 与 Bob 链分开 |
| `caps` / `max_caps` | `uint8_t` | 当前/理论 `NodeCaps` 位图 | 见 `nodecaps.h`，由两遍算法维护 |
| `road_east`, `road_southeast`, `road_southwest` | `RoadSegment`（枚举底层字节） | 三条正向边的道路渲染类型 | 仅存 E/SE/SW 三向；反向由邻节点给出 |
| `height` | `uint8_t`（`Height`） | 0–60 | `set_height` 夹取 |
| `brightness` | `std::atomic<int8_t>` | 6 邻域高差算出的明暗 | 渲染着色用；`atomic` 供渲染线程读 |
| `owner_info_and_selections` | `std::atomic<PlayerNumber>`（uint32） | 低 23 位归属玩家、bit23 border、高 2 位两个选择态 | `set_owned_by/get_owned_by/is_border/is_interior`；`static_assert(kMaxPlayers <= 23 位)` |
| `resources` | `DescriptionIndex` | 资源类型（`INVALID_INDEX` 表示无） | |
| `initial_res_amount` | `ResourceAmount`（uint8） | 初始储量 | |
| `res_amount` | `ResourceAmount`（uint8） | 当前储量 | 采矿/采集递减 |
| `terrains` | `Terrains{DescriptionIndex d, r}` | 下、右两个三角形的地形索引 | `sizeof == 8` |

容器/布局理由：全图是 `std::unique_ptr<Field[]>` 连续数组（`Map::fields_`，`src/logic/map.h`；`Map::set_size` 在 `map.cc:840` 起分配），按 `MapIndex = y*width + x` 直接下标访问；`Field` 注释明确“Field is used so often, make sure it is as small as possible”，末尾有 `static_assert(sizeof(Field) == sizeof(void*)*2 + sizeof(RoadSegment)*3 + sizeof(DescriptionIndex)*3 + sizeof(uint8_t)*7)` 防膨胀。代价：手工 `operator=`（原子成员不能默认拷贝）、`#pragma pack(1)` 非对齐访问、友元 `Map/Bob/BaseImmovable` 破坏封装、`TODO(unknown): This is all one evil hack :(`（`field.h:58`）。

### 表 6-2 `Economy`（`src/economy/economy.h:89-311`）

| 字段 | 类型 | 语义 | 容器/布局理由 |
|---|---|---|---|
| `serial_` | `const Serial` | 全局经济 ID（`Game::generate_economy_serial()` 递增，`game.cc:1754`） | 存档/通知/`CmdCallEconomyBalance` 用 |
| `owner_` | `Player&` | 所属玩家 | |
| `type_` | `WareWorker` | `wwWARE`/`wwWORKER` | 一对象两经济（§5.1） |
| `flags_` | `std::vector<Flag*>` | 经济内所有旗 | 末尾交换删除（`do_remove_flag`），O(1) 删、无序遍历 |
| `wares_or_workers_` | `WareList` | 经济内虚拟总库存（按 `DescriptionIndex` 计数） | `set_nrwares` 定长数组（`warelist.h`） |
| `warehouses_` | `std::vector<Warehouse*>` | 区内仓库 | 小规模线性扫描（区=仓库数） |
| `nr_districts_` | `uint32_t` | 区数（=仓库数） | 由 `recalc_districts()` 维护 |
| `requests_` | `std::vector<Request*>` | 需求表 | `add_request/remove_request` 末尾交换删 |
| `supplies_` | `SupplyList`（内部 `std::vector<Supply*>`） | 供给表 | 头文件 TODO：考虑用 map/set，但“迭代顺序必须平台无关” |
| `possible_imports_`, `possible_supplies_`, `possible_flags_`, `seen_flags_` | `vector<Supply*>`, `vector<Supply*>`, `vector<RoutingNode*>`, `set<Flag*>` | `find_best_supply` 的复用缓冲 | 注释：仅为避免每次分配；每轮先 `clear()` |
| `target_quantities_` | `TargetQuantity*`（`new[]`） | 每 ware/worker 的 `{permanent, last_modified}` | 按 `DescriptionIndex` 下标，O(1) |
| `router_` | `std::unique_ptr<Router>` | 旗图 A* 与 `mpf_cycle` | 每经济独立 cycle，合并后旧 router 销毁 |
| `split_checks_` | `std::vector<std::pair<OPtr<Flag>, OPtr<Flag>>>` | 延迟分裂候选对 | 栈式弹出 |
| `request_timerid_` | `uint32_t` | 定时器代号（防重复定时） | `balance(timerid)` 校验 |
| `soldier_prototype_` | `static std::unique_ptr<Worker>` | 复用“假士兵”用于检查招募需求 | 避免每次 new `Soldier` |
| `options_window_` | `void*` | UI 经济设置窗口指针（避免 economy 依赖 wui） | 合并时 serial 变化，窗口自行跟踪 |
| 禁用拷贝 | `DISALLOW_COPY_AND_ASSIGN(Economy)` | 仅堆上 `unique_ptr` 管理 | `Player::economies_` 为 `std::map<Serial, unique_ptr<Economy>>`（`player.h:698`） |

### 表 6-3 `Flag`（`src/economy/flag.h:67-242`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `position_` | `Coords` | 节点坐标 | |
| `district_center_[2]` | `Warehouse*` | 按 `wwWARE/wwWORKER` 的区中心 | `static_assert((wwWARE|wwWORKER)==1)` 保证可作数组下标 |
| `building_` | `Building*` | 附属建筑（取代 NW 方向道路槽） | 一个旗至多一栋建筑 |
| `roads_[WalkingDir::LAST_DIRECTION]` | `RoadBase*` | 6 方向道路/水路 | 生成邻接表（`get_neighbours`） |
| `ware_capacity_` / `ware_filled_` | `int32_t` | 容量默认 8、已存货数 | `get_waitcost()` 返回 `ware_filled_`（拥堵权重） |
| `wares_` | `PendingWare*`（`new PendingWare[8]`） | 每件货 `{WareInstance* ware; bool pending; int32_t priority; OPtr<PlayerImmovable> nextstep;}` | 固定小数组，priority 上限 16（`kMaxTransferPriority`） |
| `always_call_for_flag_` | `Flag*` | 临时优化：`update_wares` 期间对某目标旗强制叫搬运工 | `Flag::update_wares` 设置/清除 |
| `capacity_wait_` | `std::deque<OPtr<Worker>>` | 等旗空位的工人 | FIFO |
| `flag_jobs_` | `std::list<FlagJob>` | 旗任务（如 `kScout`） | `Flag::act` 周期处理，失败 1000 ms 重试 |
| `act_pending_` | `bool` | 是否已排 `CmdAct` | `do_schedule_act` 防重复 |
| 继承 | `PlayerImmovable` + `RoutingNode` | 前者给经济/所有权，后者给寻路状态字段 | 多重继承直接当路由节点 |

### 表 6-4 `Request` / `Transfer`（`src/economy/request.h:54-164`；`transfer.h:36-120`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `type_` / `index_` / `count_` | `WareWorker` / `DescriptionIndex` / `Quantity` | 需求类型、货物/工人索引、总需求数 |
| `exact_match_` | `bool` | 工人请求是否要求精确匹配（否则可比 `can_act_as()`） |
| `target_` | `PlayerImmovable&` | 需求方（建筑/工地/路） |
| `target_building_`, `target_productionsite_`, `target_warehouse_`, `target_constructionsite_` | 指针缓存 | “避免运行期昂贵 dynamic_cast”，不匹配类型为 null |
| `economy_` | `Economy*` | 当前所属经济 |
| `required_time_`, `required_interval_`, `last_request_time_` | `Time`, `Duration`, `Time` | 首件/间隔/最近一次请求时间 |
| `transfers_` | `TransferList`（`std::vector<Transfer*>`） | 已发起传输，最多 `count_` 个 |
| `callbackfn_` | `void(*)(Game&, Request&, DescriptionIndex, Worker*, PlayerImmovable&)` | 成功后回调（如道路收搬运工、工地唤醒 builder） |
| `requirements_` | `Requirements` | 士兵等级要求等 |
| `Transfer::request_`, `destination_`(OPtr), `ware_`/`worker_`(二选一非空), `route_` | 指针/`Route` | 一次具体运输；`get_next_step()` 推进，`has_finished()/has_failed()` 结束；`get_steps_left()/get_cost_left()` 查剩余 |

### 表 6-5 命令、同步与 AI 持久状态

| 结构 | 关键字段 | 说明/布局 |
|---|---|---|
| `Command`（`command.h:47-64`） | `duetime_`(Time) | 抽象命令；`execute(Game&)`、`id()` |
| `GameLogicCommand` | 继承 `Command` | 可存档；`write/read` 带 `unsigned_16` 版本（`cmd_queue.cc:131-172`） |
| `PlayerCommand` | `sender_`(PlayerNumber), `cmdserial_`(uint32) | 可过网；`serialize/deserialize`；`cmdserial` 需“每 duetime 内唯一且各端一致”（`command.h:86-89`） |
| `CmdItem`（`cmd_queue.h:53-73`） | `Command* cmd; int32_t category; uint32_t serial` | 按 `(duetime, category, serial)` 排序 |
| `SyncWrapper`（`game.h:477-509`） | `game_`, `target_`(MD5), `counter_`, `dump_`, `dumpfname_`, `syncstreamsave_`, `current_excerpt_id_`, `excerpts_buffer_[32]` | 同步流写入时同时喂 MD5 与 `.wss`；环形 32 段缓存供 desync 报告 `.wse` |
| `AiPersistentState`（`player.h:170-205`） | `magic_numbers[200]`(int16), `neuron_weights[80]`(int8), `neuron_functs[80]`(int8), `f_neurons[60]`(uint32), 远征常量 | AI 的“基因组”，随存档保存（`GamePlayerAiPersistentPacket`） |
| `Economy::TargetQuantity` | `permanent`(Quantity), `last_modified`(Time) | 合并经济时取更新者 |
| `WarePriority`（`ware_priority.h:30-71`, `.cc:27-32`） | `uint32_t value_` | `kVeryLow=0,kLow=1,kNormal=64,kHigh=4096,kVeryHigh=UINT32_MAX` |

### 表 6-6 寻路结构

| 结构 | 字段 | 说明 |
|---|---|---|
| `Pathfield`（`pathfield.h:38-59`） | `Queue::Cookie heap_cookie`; `int32_t real_cost; int32_t estim_cost; uint16_t cycle; uint8_t backlink;` | 注释“成员大小选得正好 16 字节对齐”；`Queue = CookiePriorityQueue<Pathfield, LessCost>` |
| `Pathfields` / `PathfieldManager` | `unique_ptr<Pathfield[]> fields; uint16_t cycle`；`nrfields_`, `list_`(vector<shared_ptr<Pathfields>>) | 池化复用与可重入（`allocate()`） |
| `RoutingNode`（`routing_node.h:58-105`） | 每组 `WareWorker` 一个：`mpf_cycle_*`(uint32), `mpf_cookie_*`(Queue::Cookie), `mpf_realcost_*`, `mpf_backlink_*`, `mpf_estimate_*` | 寻路状态内嵌节点；`Queue = CookiePriorityQueue<RoutingNode, LessCost>`；`cost(type)=realcost+estimate` |
| `RouteAStar<Estimator>`（`routeastar.h:75-197`） | `estimator_`, 继承 `BaseRouteAStar{Queue open_; WareWorker type_; RoutingNodeNeighbours neighbours_; uint32_t mpf_cycle;}` | 模板 estimator：`AStarEstimator` 或 `AStarZeroEstimator` |

### 表 6-7 Bob / Worker 任务栈（`src/logic/map_objects/bob.h:159-211, 359-393`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `Task{name, update, signal_immediate, pop, unique}` | 字符串 + 3 个成员函数指针 + bool | “函数”；`unique` 限制同任务唯一 |
| `State{task*, ivar1..3, objvar1, svar1, coords, diranims, path*, route*, program*}` | 栈帧 | `stack_` 为 `std::vector<State>`；`Worker::Action` 另有 `iparam1..7, sparam1/2, sparamv` |
| `Bob::stack_` | `std::vector<State>` | 每次 action 前 `reserve(cap+1)` 保持引用有效 |
| `actid_` | `uint32_t` | 已排 `CmdAct` 的 data；旧 id 的 act 被丢弃 |
| `actscheduled_` | `bool` | 本次 update 是否已调度（防挂起） |
| `in_act_` | `bool` | 是否正在 `do_act()`（`pop_task()` 断言） |
| `signal_` | `std::string` | 最新待处理信号 |
| `linknext_`, `linkpprev_` | `Bob*`, `Bob**` | 节点 Bob 链表 |
| `walking_`, `walkstart_`, `walkend_`, `anim_`, `animstart_` | 状态与时间 | 行走插值 + 动画 |

### 表 6-8 存档 packet 与文件常量（`src/logic/filesystem_constants.h:22-106`）

| 名称 | 值 | 语义 |
|---|---|---|
| `kSavegameExtension` | `.wgf` | 存档（zip/目录） |
| `kWidelandsMapExtension` | `.wmf` | Widelands 地图（zip/目录） |
| `kS2MapExtension1/2` | `.swd` / `.wld` | Settlers II 地图导入 |
| `kReplayExtension` | `.wry` | 回放 |
| `kSyncstreamExtension` / `kSyncstreamExcerptExtension` | `.wss` / `.wse` | 同步流文件 / desync 摘要 |
| `kAddOnExtension` | `.wad` | Add-on 包 |
| `kAiExtension` | `.wai` | AI DNA 参数 |
| `kTempFileDir` / `kTempFileExtension` / `kTempBackupExtension` | `temp` / `.tmp` / `.tmp` | 临时/备份；保存备份保留 24 h、临时文件保留 7 天、崩溃报告保留 8 周、AI 文件保留 1 周 |
| `kMinimumDiskSpace` | `256 * 1024 * 1024` | 剩余空间低于 256 MB 停止写截图/同步流 |
| `kDefaultAutosaveInterval` | `15` 分钟 | 自动保存间隔（`kAutosavePrefix = "wl_autosave"`） |
| `kEconomyProfilesDir` | `tribes/economy_profiles` | 经济目标预设目录 |

**容器选型总结（对照表）**：(1) 全图与每玩家视角用连续数组（`Field[]`、`Player::Field[]`），访问最热、缓存友好；(2) 经济内部用 `std::vector` 快删、`std::priority_queue` 堆、`std::set` 去重、`std::map<Serial, unique_ptr<Economy>>` 按序列号索引；(3) 命令队列用定长桶数组 + 桶内小顶堆，避开全局堆的 O(log n) 与 `unordered_map` 膨胀（§12）；(4) 任务栈用 `std::vector<State>` 预留容量以保持引用在 `update()` 内有效；(5) 寻路状态内嵌节点对象（`Pathfield` 数组池 + `RoutingNode` 字段），用 `cycle` 时间戳模拟 closed/visited，避免哈希表分配；(6) 多处 `std::map`/`std::set` 按键/序列号排序以保跨平台确定性（`SupplyList` 的 TODO 明确“迭代顺序需平台无关”）。

### 示例代码片段（≤30 行）

`src/logic/map_objects/bob.cc:184-217`（任务 check，说明“必须重新调度”这一不变量）：
```cpp
void Bob::do_act(Game& game) {
    if (cap == stack_.size()) {
        stack_.reserve(cap + 1); // 保持 State/task 引用在 update 内有效
    }
    in_act_ = true;
    const Task& task = *top_state().task;
    (this->*task.update)(game, top_state());
    if (!actscheduled_) {
        throw wexception("MO(%u): update[%s] failed to act", serial(), task.name);
    }
    in_act_ = false;
}
```
`src/economy/economy.cc:1370-1390`（经济定时器的“单次生效”守卫 + 五阶段）：
```cpp
void Economy::balance(uint32_t const timerid) {
    if (request_timerid_ != timerid) { return; }  // 旧定时器作废
    ++request_timerid_;
    Game& game = dynamic_cast<Game&>(owner_.egbase());
    check_splits();               // 延迟分裂
    recalc_districts();           // 多源 Dijkstra 重算经济区
    create_requested_workers(game);
    balance_requestsupply(game);  // 分配 request->supply + start_transfer
    handle_active_supplies(game); // 散货归仓
    check_imports(game);          // 本地替代远距跨区调货
}
```

## 7. 架构范式与解耦机制

- **范式配比**：[归纳] OOP 继承实体（`MapObject`/`BaseImmovable`/`Bob` 树）+ 命令模式（`Command`/`CmdQueue`）+ 显式状态机（`Bob::Task/State` 栈 + 信号）+ 数据驱动 DSL（Lua `Descriptions` 与 `programs`）+ 发布/订阅通知（`Notifications::publish` + `CAN_BE_SENT_AS_NOTE`；`NoteEdge` 如 `NoteEconomy/NoteBuilding/NoteTradeChanged/NoteThreadSafeFunction`）+ 渲染侧准数据导向（`RenderQueue::Item` 以 `program_id/key` 排序而非 OOP 虚调用）。没有 ECS、没有脚本虚拟机之外的通用插件 ABI、没有实体组件数据库。
- **解耦点 1：UI → 模拟只走 PlayerCommand。** UI 层从不直接改模拟对象：`InteractiveBase::finish_build_road()` 等只调用 `Game::send_player_*()` 构造 `PlayerCommand`（如 `send_player_build_road`，`game.cc:1086-1088`）→ `Game::send_player_command(PlayerCommand*)`：加 `kCommands` 锁，若 `is_logic_thread()` 直接 `do_send_player_command`，否则推入 `pending_player_commands_`（`game.cc:1039-1048`）；逻辑线程在 `Game::think()` 开头排空（`game.cc:873-879`）。`do_send_player_command` 若 duetime 因跨线程延迟已过期，则顺延到 `gametime+1`（`game.cc:850-868`），再 `ctrl_->send_player_command(pc)`。`SinglePlayerGameController::send_player_command` 赋 `cmdserial = ++player_cmdserial_` 后 `game_.enqueue_command(pc)`（`single_player_game_controller.cc:81-84`）；`Game::enqueue_command` 在 `writereplay_ && replaywriter_` 时先 `replaywriter_->send_player_command(plcmd)` 再 `cmdqueue().enqueue(cmd)`（`game.cc:1056-1064`）——回放日志与命令队列同步写入。网络客户端则把 `PlayerCommand` 序列化发给主机（由主机确定 duetime/cmdserial 后广播），回放控制器直接抛异常禁止玩家命令。
- **解耦点 2：`GameController` 策略接口。** `GameController`（`game_controller.h:41-108`）抽象 `think()`、`send_player_command()`、`get_frametime()`、`get_game_type()`、`real_speed/desired_speed/set_desired_speed`、`is_paused/set_paused`、`set_write_replay`、`report_result`。实现四类：`SinglePlayerGameController`、`ReplayGameController`、网络 `NetHost`/`NetClient` 侧控制器（`network/` 下）与 undefined。`Game` 不判断自己是否联机，只持有 `std::shared_ptr<GameController> ctrl_` 并调用接口；`GameController::think()` 在单机实现中同时负责推进时间与调度 AI。
- **解耦点 3：`DescriptionManager` 的懒加载注册表。** `register_directory(dirname, filesystem, caller)`（`description_manager.cc:74-130`）递归遍历目录，只执行名为 `register.lua` 的文件（不是 `init.lua`）；`register.lua` 返回 `{ object_name = {attribute,...}, ... }`（如 `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua` 仅 `return { barbarians_lumberjacks_hut = {} }`），据此把 `name → {script_path=同目录 init.lua, attributes, caller}` 记入 `registered_descriptions_` 并把 attributes 反向索引到 `registered_attributes_`。`load_description(name)` 才 `lua_->run_script(init.lua)`，用 `descriptions_being_loaded_` 检测循环依赖，`loaded_descriptions_` 防重复；(2) `register_description` 处理 add-on 覆盖语义：`__skip_if_exists` / `__replace_if_exists` 属性；`kDefault/kScenario` 调用者不许用这两个属性；`kTribeAddon/kWorldAddon` 若两个属性都没设则默认 replace 并打 warning；同名重复时按“现有注册项属性反转”判 skip/replace（`description_manager.cc:132-210`）。`Descriptions` 构造时只注册 world 与启用的 world/tribes add-on；tribes 目录延迟到 `ensure_tribes_are_registered()` 才扫描（第一次 `load_tribe` 时，`descriptions.cc:551-560`）；`load_tribe(name)` 走 `DescriptionManager::load_description` 而 `load_building/load_ware/load_worker/load_terrain/...` 按名加载对应描述（`descriptions.cc:562-650`）。这让“主菜单/编辑器只需读地图 header 与部落基本信息”时不用解析几百个 init.lua，也支撑场景内嵌 tribes（`register_scenario_tribes` 从地图 `scripting/tribes` 读取）与 add-on 的 preload/postload 钩子。
- **解耦点 4：Lua 绑定与持久化。** `LuaInterface` 封装 `lua_State*`（`scripting/lua_interface.h:42-60`）；`LunaClass`/`MethodType`/`PropertyType` 表 + `LUNA_CLASS_HEAD` 宏（`scripting/luna.h`、`luna_impl.h`；说明见 `doc/sphinx/source/implementation.rst` 的 “Lua Classes”）；`LuaDescriptions::new_*_type` 把 Lua 表交给 `Descriptions::add_object_description(table, type)`（`lua_root.cc:820-935`）。Lua 全局环境与协程状态随存档：`persist_object()/unpersist_object()`（`scripting/persistence.cc:212-300`）用 Eris `eris_dump/eris_undump`，序列化前把 `pairs/ipairs`、`wl`、C 函数白名单 `kPersistentGlobals`（`persistence.cc:151-210`）登记为“不可持久化对象”；Luna 类通过 `__persist/__unpersist` 与 `PERS_*/UNPERS_*` 宏自描述（`persistence.cc` 内有 `luna_unpersisting_closure`）。Lua 协程用 `CmdLuaCoroutine` 进入命令队列，`LuaCoroutine::resume()` 在 `kObjects`+`kLua` 锁内恢复（`scripting/lua_coroutine.cc:70-90`），`yield` 返回绝对 gametime 作为下次唤醒时间（`data/scripting/coroutine.lua`）。
- **解耦点 5：数据驱动的“程序 DSL”。** 生产建筑 `programs` 的每个动作串由 `ProductionProgram` 解析为 `Action` 子类（`ProductionProgram::Action` 有 `execute/get_building_work/building_work_failed` 虚函数，`production_program.h:48-100`），支持 `callworker=`, `sleep=duration:`, `animate=`, `consume=`, `produce=`, `return=...`, `construct=`, `train=`, `set_description=`, `playsound=` 等；工人程序由 `WorkerProgram::ParseMap parsemap_[]` 分派到 `parse_mine/breed/createware/findobject/findspace/walk/animate/return/callobject/plant/createbob/removeobject/repeatsearch/findresources/scout/playsound/construct/terraform/script` 等（`worker_program.h:105-140`）。解析器在加载时静态校验：如 `ProductionProgram::parse_bill_of_materials` 检查产出是否在 `outputs` 声明中（`production_program.h:110-125` 注释），`WorkerProgram` 收集一个程序需要的属性/资源/造物集合（`needed_attributes/collected_resources/created_bobs` 等，`worker_program.h:46-99`）供 AI/百科使用。新增一个建筑/工人/货物通常只需新增数据目录（`init.lua` + `register.lua` + 图片）并在 `units.lua` 的 `wares_order`/列表里登记，C++ 只在需要新动作/新对象类型时才改——`Descriptions` 加载流程与 `LuaDescriptions` 的 `new_*_type` 系列（`lua_root.cc:825-935`）列出全部扩展点。
- **防“系统爆炸”的手段**：没有每帧遍历所有实体的 `System`；所有定时行为用 `CmdAct`/`Cmd*` 进队列，未到期对象 CPU 零成本；派生状态（caps、brightness、district、经济成员集合、AI BuildableField）用“事件点调 `recalc_*`/`start_request_timer()` + 固定周期命令”维护。代价是隐式不变量散落：例如 `Flag::set_economy`、`Economy::add_flag/remove_flag` 注释“Only call from Flag init and split/merger code!”（`economy.cc:279-293`）；`recalc_districts()` 注释“Do not call when pending splits/merges may exist”；`Economy::balance` 必须在 `check_splits()` 后 `recalc_districts()`。新维护者若绕过这些入口（如直接改 `flags_`/`economies_`）会破坏一致性。

## 8. 性能优化、并发与 GPU

**线程模型。** 实际线程只有：主/初始化线程（输入 + UI + OpenGL 绘制）、逻辑线程（`GameLogicThread` → `UI::Panel::logic_thread`，`wlapplication.cc:239-256, 946`）、网络 Asio 线程（`NetHost::asio_thread_` 在 `network/nethost.cc:199`；`BufferedConnection::asio_thread_` 在 `network/bufferedconnection.cc:353, 379`）。没有线程池、没有并行寻路、没有 GPU 计算；AI、经济、寻路、Lua、存档同步逻辑都在逻辑线程串行跑。这种“单模拟线程”是确定性与“锁需求最小化”的基础。

**自定义 `MutexLock`：可诊断的粗粒度帧锁。** 类定义见 `src/base/mutex.h:39-72`，实现在 `src/base/multithreading.cc:220-478`。`ID` 枚举共 10 个命名锁：`kMutexInternal, kLogicFrame, kObjects, kCommands, kMessages, kPathfinding, kIBaseVisualizations, kI18N, kLua, kLog`（+ `create_custom_mutex()` 动态追加）。核心实现要点（精读 `multithreading.cc`）：
1. 每锁是 `std::recursive_mutex` + `MutexRecord{waiting_threads:set<thread::id>, current_owner, ownership_count}`，全局表 `g_all_mutex_records` 由 `s_mutex_` 保护。
2. `try_lock` 轮询 + `SDL_Delay` 而非阻塞 `lock()`：因为初始化线程在等锁时必须能执行 `stay_responsive_` 回调重绘 UI（`combat` 主线程卡死）。睡眠间隔 `kMutexPriorityLockInterval = 2` ms（有优先权：等待队列空或调用者是初始化线程）、`kMutexNormalLockInterval = 30` ms、`kMutexLogicFrameLockInterval = 400` ms（逻辑帧锁持有久，降低重试频率）（`multithreading.cc:204-207, 329-334`）。
3. “锁借用”（lock borrowing）：`NoteThreadSafeFunction::instantiate(fn, wait=true)` 从逻辑线程发布 note 让初始化线程执行 `fn`，执行期间在 `acting_as_another_thread` 里登记 `{inner=初始化线程, outer=逻辑线程}`（`multithreading.cc:129-146`）；若 `fn` 内要锁的 mutex 已被 `outer` 持有，`MutexLock` 构造时检测到 `pair.first==self && pair.second==record.current_owner` 就直接把 `id_=kNone` 返回，不重复锁也不死锁（`multithreading.cc:286-303`）。注释：“for the duration of the note handling, all resources (especially mutexes) owned by Y are also owned by X”。借用时若 verbose 由 `MutexBorrowLogger` 每秒最多打一条 debug 日志（236-264）。
4. 死锁检测：拿不到锁时每 `sleeptime` 检查一次，扫描 `g_all_mutex_records`：若“自己持有的某锁的等待队列里有当前锁的 owner”，判定两线程死锁，拼出双方持有的锁列表并 `throw wexception("Deadlock! ...")`（`multithreading.cc:381-424`；注释承认“不处理超过两个线程的情况”）。
5. 1 秒仍未拿到锁打 `WARNING: ... already waiting for %u ms`（350-360）；`kObjects`/`kLua` 等持有时间可通过 `MUTEX_LOCK_DEBUG` 宏打开计数日志（273-280, 444-452）。
代价与问题：锁粒度极大（`kObjects` 覆盖整个 `do_think()` 与 `do_draw()`，`kLogicFrame` 覆盖整帧模拟，`kLua` 覆盖脚本调用），且必须遵守固定加锁顺序（`kObjects` → `kLua`；`Panel::do_run` 的 TODO 明说“overbroad locking. Should be refined”，并指出 Lua 插件定时器在 UI 线程运行后，所有 Lua 入口必须先是 kObjects 再是 kLua，否则死锁，`src/ui/basic/panel.cc:425-435`；`lua_coroutine.cc:70-74` 与 `generic_save_handler.cc:117-120` 同样按此顺序）。轮询 + `SDL_Delay` 也引入毫秒级延迟；`kPathfinding`、`kMessages` 是少数为跨线程并发查询设计的细锁（`map.cc:2294`, `message_queue.h` 每个方法都加锁）。

**逻辑帧内的性能手段（有注释/代码证据）。**
- 命令队列分桶时间轮：将旧全局 `priority_queue` 的 O(log N) 插入/弹出换成 O(1) 桶访问 + 桶内小堆（`cmd_queue.h:30-46` 明确说“移除了大游戏的瓶颈”）；1 ms 步进只在有命令到期时才做实际工作。
- 整数化寻路代价：`calc_cost` 用 `BASE*(2D + d(slope)-d(0))/(2D)` 避免浮点（`map.cc:2049-2079`）。
- 寻路内存复用：`PathfieldManager::allocate()` 返回 `shared_ptr<Pathfields>` 池；`cycle` 时间戳代替 memset；`CookiePriorityQueue` 以 cookie 实现 decrease-key；`RouteAStar` 的 `neighbours_` 成员跨 `step()` 复用（`routeastar.h:141-145` 注释“keep the neighbours vector around to avoid excessive allocations”）；`Economy` 复用 `possible_*` 缓冲与 `seen_flags_` 去重（`economy.h:280-285`、`economy.cc:758-771`）。
- 经济匹配两段筛选：先本地后跨区（`kTryImportThreshold=8`），每旗只留一个 supply（`seen_flags_`），单候选直接 `find_route`、多候选 `find_nearest` 一次多源 A*（`economy.cc:739-890`）。
- AI 时间分片与抽查：每 500 ms 才 `think()`；每任务 `kMaxJobs=4` 上限；生产建筑/矿/路每轮只查 5/5/1/30；落后时 `sqrt(delay/400)` 补跑（`defaultai.cc:232-580`）。但 `update_buildable_field` 仍会在每次建设/修路后重扫整片可建区域（TODO 见 `defaultai.h:61-70`），大地图上是主要 AI 热点[推断]。
- 渲染：`RenderQueue` 延迟提交，`Item{program_id, z_value, key, blend_mode, blit/terrain/rect/line args}` 按 `key` 排序后先不透明项按程序批处理（注释称资产打包进 texture atlas 时“可把每帧 OpenGL 调用减少一个数量级”，`render_queue.h:40-66`），再透明项严格 z 序；小地图增量按行绘制（`minimap_renderer.h:85-100`）；地图视图最大缩放 `kMaxZoom=4.f`（`src/ui/wui/mapview.cc:27-43`）。没有 GPU 计算，OpenGL 只做绘制（地形/道路/网格/线/文本/精灵）。
- 日志/国际化：`kLog`/`kI18N` 独立锁，且 `MutexLock` 在等 `kLog/kI18N` 时不运行 stay_responsive 以避免递归（`multithreading.cc:339-346`）。

**已废弃/未竟的性能尝试（真实证据）。** `RenderQueue` 注释：“Non overlapping rectangles can be drawn in parallel, ignoring z-order. I experimented with a linear algorithm to find all overlapping rectangle pairs (see bzr history), but it did not buy the performance I was hoping it would. So I abandoned this idea again.”（`render_queue.h:63-66`）；TODO 指出若 UI/建筑/旗等按统一 z-layer 绘制可进一步批处理并解决 z-layer 问题（72-77）。`CmdQueue` 注释记录了从全局堆 → `unordered_map`（膨胀）→ 定长 vector 的三步迭代（`cmd_queue.h:33-46`）。`SupplyList` 的 TODO：“try to use a Map or Set (-> keep in mind that the iteration order needs to be platform-independent though)”（`supply_list.h:51-52`）。`MutexLock` 注释：“Use MutexLocks sparingly. They are there to safeguard bottlenecks in the code where concurrency must not be allowed, at the cost of performance.”（`mutex.h:36-37`）。`Game::think()` 的保存时机 TODO（§2/§12）。

