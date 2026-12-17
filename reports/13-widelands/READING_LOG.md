# 13-widelands 源码阅读台账（READING_LOG）

> 项目：Widelands（`repos/13-widelands`，commit `c8a9ea134ba99eda297cc38be7ef50e5a807e761`，2026-12-17）
> 台账口径：共登记 66 行（其中“全文 Read”45 个文件、“分段/检索 Read”21 组），覆盖 `src/commands`、`src/logic`、`src/economy`、`src/ai`、`src/scripting`、`src/game_io`、`src/map_io`、`src/network`、`src/graphic`、`src/ui`、`src/base`、`src/editor`、`data/`、`test/` 与构建/CI。所有行号为该快照实测（`wc -l`）。

## 一、全文精读文件（Read 工具逐行读完，共 45 个）

| # | 文件（相对 `repos/13-widelands/`） | 行数 | 阅读方式 | 覆盖子系统 | 精华要点 | 锚点 |
|---|---|---|---|---|---|---|
| 1 | `src/commands/cmd_queue.h` | 99 | Read 全文 | 命令/时间轮 | 65536 桶时间轮 + 桶内 priority_queue；三类命令与 serial；记录旧全局 priority_queue 性能退化史 | `src/commands/cmd_queue.h:28-46,51-96` |
| 2 | `src/commands/cmd_queue.cc` | 173 | Read 全文 | 命令/时间轮 | `enqueue` 按 `duetime % 65536` 落桶；`run_queue` 1 ms 步进、写 `SyncEntry::kRunQueue` 后执行；`CmdAct` 驱动全部实体 | `src/commands/cmd_queue.cc:73-129` |
| 3 | `src/commands/command.h` | 175 | Read 全文 | 命令契约 | `Command`（不必存档）/`GameLogicCommand`（存档+确定性）/`PlayerCommand`（网络+回放 serial）三层划分 | `src/commands/command.h:37-122` |
| 4 | `src/logic/game_controller.h` | 110 | Read 全文 | 控制器 | 单机/主机/客户端/回放共享 `think`/`send_player_command`/`get_frametime` 接口 | `src/logic/game_controller.h:41-108` |
| 5 | `src/logic/single_player_game_controller.cc` | 125 | Read 全文 | 单机控制器 | 帧时长上限 1000 ms 防模拟雪崩；先 `game->think()` 再 `cmdqueue.run_queue` | `src/logic/single_player_game_controller.cc:37-79` |
| 6 | `src/logic/replay_game_controller.cc` | 108 | Read 全文 | 回放控制器 | 按 gametime 从 `.wry` 命令日志读 PlayerCommand 入队；MD5 校验 | `src/logic/replay_game_controller.cc:40-108` |
| 7 | `src/logic/replay.h` | 98 | Read 全文 | 回放格式 | `ReplayReader/Writer` 声明；`kReplayMagic` | `src/logic/replay.h:35-98` |
| 8 | `src/logic/replay.cc` | 306 | Read 全文 | 回放格式 | 头：magic/version + 内嵌 `.wgf` 字节 + RNG 状态 + 200 ms MD5 同步记录 | `src/logic/replay.cc:53-268` |
| 9 | `src/economy/economy.h` | 314 | Read 全文 | 经济 | 双经济（ware/worker）；延迟分裂 `split_checks_` 注释解释；七类字段与五阶段 `balance` 声明 | `src/economy/economy.h:57-110,261-305` |
| 10 | `src/economy/flag.h` | 247 | Read 全文 | 旗 | 8 格货、`PendingWare` 八槽、6 向路/水路、建筑占 NW 槽、旗任务与优先级上限 16 | `src/economy/flag.h:67-242` |
| 11 | `src/economy/request.h` | 167 | Read 全文 | 需求 | Request 字段；目标建筑类型指针缓存（省 dynamic_cast）；`Requirements`；transfer 列表 | `src/economy/request.h:54-164` |
| 12 | `src/economy/supply.h` | 115 | Read 全文 | 供给 | `SupplyProviders`（kWarehouse/kFlagOrRoad/kShip）；active/non-active 与 idletime 语义 | `src/economy/supply.h:35-115` |
| 13 | `src/economy/routeastar.h` | 201 | Read 全文 | 路由 | `RouteAStar` 用 `RoutingNode` 内嵌寻路状态 + cycle/cookie；`push/step` 逻辑；`AStarEstimator`/零启发式 | `src/economy/routeastar.h:30-197` |
| 14 | `src/economy/router.cc` | 139 | Read 全文 | 路由 | `find_route`/`find_nearest`/`assign_cycle`；Router 复用 `mpf_cycle` | `src/economy/router.cc:34-137` |
| 15 | `src/economy/router.h` | 59 | Read 全文 | 路由 | Router 接口与测试用 `reset_` 回调 | `src/economy/router.h:36-57` |
| 16 | `src/economy/routing_node.h` | 109 | Read 全文 | 路由 | 每旗存两套寻路状态（ware/worker），`RoutingNodeNeighbour` 带边代价 | `src/economy/routing_node.h:35-105` |
| 17 | `src/economy/ware_priority.h` | 75 | Read 全文 | 优先级 | 五档优先级枚举 | `src/economy/ware_priority.h:30-75` |
| 18 | `src/economy/ware_priority.cc` | 41 | Read 全文 | 优先级 | 权重 0/1/64/4096/`UINT32_MAX` | `src/economy/ware_priority.cc:27-32` |
| 19 | `src/economy/supply_list.h` | 58 | Read 全文 | 供给容器 | 迭代顺序要求平台无关的 TODO（换 map/set 受阻） | `src/economy/supply_list.h:40-58` |
| 20 | `src/logic/field.h` | 306 | Read 全文 | 地图节点 | packed Field 布局；owner 位掩码；原子 brightness；static_assert；TODO “evil hack” | `src/logic/field.h:55-303` |
| 21 | `src/logic/nodecaps.h` | 63 | Read 全文 | 地形能力 | `NodeCaps` 位：建/走/游/旗/矿/港 | `src/logic/nodecaps.h:24-60` |
| 22 | `src/logic/pathfield.h` | 90 | Read 全文 | 寻路缓冲 | `Pathfield` 三整数+cycle+backlink；`Pathfields` 池化复用 | `src/logic/pathfield.h:38-88` |
| 23 | `src/logic/vision.h` | 178 | Read 全文 | 视野 | `Vision` 14 位计数+2 位 override；seers 公式 | `src/logic/vision.h:28-51,169-174` |
| 24 | `src/logic/filesystem_constants.h` | 108 | Read 全文 | 文件系统 | 扩展名（.wgf/.wmf/.wry/.wss/.wse/.wad/.wai/.wcd）；自动存档 15 min；最小磁盘 256 MB；留存期 | `src/logic/filesystem_constants.h:25-98` |
| 25 | `src/logic/message_queue.h` | 184 | Read 全文 | 消息 | `MessageMap` + `counts_[3]`；每方法 `MutexLock(kMessages)`；`assert_counts` | `src/logic/message_queue.h:32-182` |
| 26 | `src/logic/trade_agreement.h` | 112 | Read 全文 | 贸易 | `TradeInstance`；`TradeAction` 0..7；批次上限 100 | `src/logic/trade_agreement.h:35-108` |
| 27 | `src/logic/map_objects/bob.h` | 428 | Read 全文 | Bob 任务栈 | `Task{update,signal_immediate,pop,unique}` 契约；`State` 字段；`Loader::LoadState`；链表链接字段 | `src/logic/map_objects/bob.h:77-211,359-415` |
| 28 | `src/logic/map_objects/description_manager.h` | 145 | Read 全文 | 描述注册表 | `RegisteredObject{script_path,attributes,caller}`；注册/加载状态容器 | `src/logic/map_objects/description_manager.h:50-145` |
| 29 | `src/logic/map_objects/tribes/building_settings.h` | 135 | Read 全文 | 建筑设置 | 生产/军事/训练/仓库/市场设置结构：`InputQueueSetting{max_fill,desired_fill,priority}` | `src/logic/map_objects/tribes/building_settings.h:42-131` |
| 30 | `src/logic/map_objects/tribes/constructionsite.h` | 167 | Read 全文 | 工地 | `kConstructionsiteStepTime=30000`；`PartiallyFinishedBuilding`；设置与步骤结构 | `src/logic/map_objects/tribes/constructionsite.h:54-164` |
| 31 | `src/logic/map_objects/tribes/worker_tasks/dropoff.cc` | 109 | Read 全文 | 工人任务 | 卸货到建筑：走到目标 → `dropoff_update` 把 carried ware 交给仓库/队列/旗 | `src/logic/map_objects/tribes/worker_tasks/dropoff.cc:25-107` |
| 32 | `src/logic/map_objects/tribes/worker_tasks/carrier_road.cc` | 123 | Read 全文 | 搬运工 | `taskRoad`：空闲等待 / 发现待运货 / 启动 transport；信号将搬运工挂起 | `src/logic/map_objects/tribes/worker_tasks/carrier_road.cc:30-121` |
| 33 | `src/logic/map_objects/tribes/worker_tasks/transfer.cc` | 241 | Read 全文 | 工人任务 | `taskTransfer` 逐跳按 `Transfer::get_next_step()` 走旗/路/建筑，完成回调 Request | `src/logic/map_objects/tribes/worker_tasks/transfer.cc:32-231` |
| 34 | `src/base/multithreading.h` | 103 | Read 全文 | 并发 | Multithreading 接口、`MutexLock` 借用语义 | `src/base/multithreading.h:30-103` |
| 35 | `src/base/multithreading.cc` | 478 | Read 全文 | 并发 | 四档重试间隔（2/30/400/100 ms）；锁借用 `acting_as_another_thread`；死锁检测；>1000 ms 告警 | `src/base/multithreading.cc:107-162,204-207,266-478` |
| 36 | `src/base/mutex.h` | 74 | Read 全文 | 并发 | “MutexLocks 要少用”的注释；`MutexLock` 断言上下文 | `src/base/mutex.h:34-72` |
| 37 | `src/graphic/render_queue.h` | 199 | Read 全文 | 渲染 | 延迟队列按 program/z/opaque 排序批处理；放弃并行重叠矩形的实验注释；`pingpong` toggle | `src/graphic/render_queue.h:40-197` |
| 38 | `src/ai/ai_hints.h` | 121 | Read 全文 | AI 提示 | `BuildingHints` 字段；`AiType` | `src/ai/ai_hints.h:30-104` |
| 39 | `src/ai/computer_player.h` | 106 | Read 全文 | AI 接口 | ComputerPlayer 接口与 AI 配置 | `src/ai/computer_player.h:30-106` |
| 40 | `data/scripting/coroutine.lua` | 77 | Read 全文 | Lua 协程 | 脚本侧 `run/sleep/wake_me` 协程调度封装 | `data/scripting/coroutine.lua:36-77` |
| 41 | `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua` | 69 | Read 全文 | 数据驱动 | 生产建筑 Lua DSL 样例：`programs`、`output`、`inputs` | `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua:5-67` |
| 42 | `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua` | 3 | Read 全文 | 数据驱动 | 3 行注册：仅类型/目录/名称 → 懒加载 | `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua:1-3` |
| 43 | `data/tribes/initialization/barbarians/init.lua` | 29 | Read 全文 | 部落数据 | 部落初始化包含项与 `add_custom_units` | `data/tribes/initialization/barbarians/init.lua:1-29` |
| 44 | `data/world/terrains/desert/beach/init.lua` | 192 | Read 全文 | 地形数据 | 地形定义含 `is` 位、`valid_resources` 限制（Issue #2038）与废弃字段说明 | `data/world/terrains/desert/beach/init.lua:46-190` |
| 45 | `test/scripting/stable_save.lua` | 51 | Read 全文 | 回归测试 | 场景脚本通用“稳定存档”辅助：`game:save` + `wake_me` 等保存完成；`check_reload_version` 比对 build id 后打印 `All Tests passed` 并关闭窗口 | `test/scripting/stable_save.lua:5-51` |

（说明：上表共 45 个文件，全部用 Read 工具读完全文；`wc -l` 为行数。）

## 二、分段/检索精读的核心文件（22 组）

| # | 文件 | 行数 | 阅读方式 | 覆盖子系统 | 精华要点 | 锚点 |
|---|---|---|---|---|---|---|
| 46 | `src/logic/game.h` + `game.cc` | 588 + 2030 | 分段 Read + Grep | 游戏主循环/同步 | `Game::think`；`SyncWrapper`；`SyncEntry`；`logic_rand` 写同步流；`report_desync`；(len 5) | `src/logic/game.cc:614-889,976-1064`；`game.h:67-107,477-509` |
| 47 | `src/logic/map.cc` + `map.h` | 2783 + 1414 | 分段 Read | 地图/寻路/能力 | NodeCaps 两遍；`calc_cost` 公式；`findpath` A*；高度上限 | `src/logic/map.cc:840,1486-1725,2027-2079,2254-2410` |
| 48 | `src/economy/economy.cc` | 1390 | 分段 Read | 经济平衡 | `check_merge/split/splits`；`find_best_supply`；`process_requests`；`handle_active_supplies`；`check_imports` | `src/economy/economy.cc:127-220,513-591,723-1390` |
| 49 | `src/economy/flag.cc` | 1049 | 分段 Read | 旗/叫搬运工 | `get_neighbours` 拥堵权重；`add_ware` 优先级；`call_carrier` | `src/economy/flag.cc:282-320,443-479,711-801` |
| 50 | `src/economy/road.(h/cc)` + `roadbase.(h/cc)` | 125+538+118+249 | 分段 Read | 道路 | `Road::create/notify_ware/pay_for_road/charge_wallet`；水路（Waterway）差异 | `src/economy/road.cc:78-94,373-387,457-524` |
| 51 | `src/economy/request.cc` | 520 | 分段 Read | 需求 | `start_transfer`；`get_priority`；`get_normalized_transfer_priority`；黑名单 18 s | `src/economy/request.cc:282-350,412-450` |
| 52 | `src/economy/ship_fleet.h` + `shipping_schedule.h` | 240 + 143 | 头文件分段 | 航运 | 舰队 4000 ms 周期；船期调度结构 | `src/economy/ship_fleet.h:35-120`；`shipping_schedule.h:35-100` |
| 53 | `src/logic/map_objects/bob.cc` + `map_object.cc` | 1256 + 683 | 分段 Read | Bob/对象 | `Bob::act`/`schedule_act`/`push_task`/`pop_task`/`send_signal`；`CmdAct` 入队 | `src/logic/map_objects/bob.cc:153-360`；`map_object.cc:540-551` |
| 54 | `src/logic/map_objects/tribes/productionsite.(h/cc)` | 613 + 1381 | 分段 Read | 生产 | `act`/`program_act`/`get_building_work`/`program_start/end`；失败退避 10 s | `productionsite.cc:851-923,989-1185` |
| 55 | `src/logic/map_objects/tribes/production_program.(h/cc)` | 620 + 2276 | 分段 Read | 生产 DSL | `ActConsume/ActProduce/ActReturn/get_building_work`；`EconomyNeedsWare` | `production_program.cc:447-450,746-800,1231-1410` |
| 56 | `src/logic/map_objects/tribes/warehouse.(h/cc)` | 372 + 1771 | 分段 Read | 仓库 | `can_create_worker/create_worker`；`StockPolicy`；`WarehouseSupply`/`IdleWorkerSupply` | `warehouse.cc:1338-1408` |
| 57 | `src/logic/map_objects/tribes/constructionsite.cc` + `soldier.(h/cc)` + `battle.(h/cc)` | 765 + 444 + 1086 + 130 + 408 | 分段 Read | 建造/军事 | `ConstructionSite::get_building_work`；`Battle::calculate_round` 伤害公式 | `constructionsite.cc:602-700`；`battle.cc:295-320` |
| 58 | `src/logic/map_objects/tribes/worker.(h/cc)` + `worker_program.h` + `soldiercontrol.h` + `carrier.cc` | 342 + 680 + 137 + 119 + 433 | 分段 Read | 工人/搬运工 | `Worker` 字段与任务声明（211–225 行）；`Carrier::pickup_from_flag/drop_ware` | `worker.h:75-225`；`carrier.cc:83-160` |
| 59 | `src/ai/defaultai.(h/cc)` + `defaultai_warfare.cc` + `ai_help_structs.(h/cc)` + `ai_dna_handler.cc` | 501 + 8408 + 1551 + 1057 + 1700 + 127 | 分段 Read + Grep | AI | 500 ms 节流；`kMaxJobs`；任务池；`BuildingObserver`；`ManagementData`；.wai 基因组 | `defaultai.cc:232-580`；`defaultai.h:158-196`；`ai_help_structs.cc:540-600` |
| 60 | `src/editor/map_generator.(h/cc)` | 113 + 1161 | 分段 Read | 随机地图 | 中点位移+直方图均衡+地形分类+起点分配 | `src/editor/map_generator.cc:255-425,591-845` |
| 61 | `src/logic/map_objects/description_manager.cc` + `descriptions.(h/cc)` | 346 + 251 + 733 | 分段 Read | 数据驱动 | `register_directory/register_description`；`ensure_tribes_are_registered`；preload/postload | `description_manager.cc:74-210`；`descriptions.cc:81-95,551-572` |
| 62 | `src/scripting/lua_root.cc` + `lua_coroutine.cc` + `persistence.(h/cc)` + `lua_interface.h` | 2255 + 184 + 303 + 117 | 分段 Read | Lua 绑定 | `new_*_type`；`modify_unit`；协程锁序；persist 白名单 | `lua_root.cc:831-960`；`lua_coroutine.cc:70-90`；`persistence.cc:151-300` |
| 63 | `src/game_io/game_saver.cc` + `game_loader.cc` + `game_data_packet.h` + `game_player_ai_persistent_packet.cc` | 117 + 198 + 48 + 190 | 分段 Read | 存档 | 存档六步；读档 packet 顺序；AI 持久化 packet | `game_saver.cc:44-108`；`game_loader.cc:64-180` |
| 64 | `src/map_io/map_saver.cc` + `widelands_map_loader.cc` + `map_scripting_packet.cc` + `map_object_saver.h` | 329 + 469 + 147 + 109 | 分段 Read | 地图存档 | 20+ packet 顺序；旧格式兼容；Lua 全局 dump/undump；序号重映射 | `map_saver.cc:74-300`；`map_scripting_packet.cc:90-147`；`map_object_saver.h:30-90` |
| 65 | `src/network/gamehost.cc` + `gameclient.cc` + `network.h` + `network_protocol.h` | 2750 + 1416 + 209 + 501 | 分段 Read | 网络同步 | 主机权威广播；`NetworkTime` 弹性时间；`request_sync_reports`/`check_sync_reports`；desync 处置 | `gamehost.cc:2105-2180`；`gameclient.cc:1123-1228`；`network.h:85-113` |
| 66 | `src/ui/basic/panel.cc` + `interactive_base.cc` + `mapview.(h/cc)` + `wlapplication.cc` + `src/graphic/game_renderer.cc` + `minimap_renderer.h` + `generic_save_handler.cc` + `addons.(h/cc)` + `message.h` + `regression_test.py` + `CMakeLists.txt` | 1916+1992+250+848+2282+106+116+279+218+546+173+647+637 | 分段 Read + Grep | UI/渲染/工具链 | 双线程与 30 FPS；`kObjects` 过宽锁 TODO；`GameLogicThread`；`RenderQueue` 入队；`GenericSaveHandler` 锁与备份；回归脚本；CMake C++17 | `panel.cc:200-490`；`interactive_base.cc:902,1295-1450`；`wlapplication.cc:239-256,946`；`generic_save_handler.cc:117-205`；`regression_test.py:120-575`；`CMakeLists.txt:389` |

## 三、未读文件与原因

1. **`src/ai/defaultai.cc` 第 580 行之后约 7800 行**：AI 各任务（`construct_building`、`update_buildable_field`、生产/军事/航海评估）评分公式冗长且强依赖游戏数值平衡，本次只按符号与入口级抽取结构；结论中凡涉及 AI 策略均已标 [推断] 或以 `defaultai.h:61-70` 的 TODO 为证。
2. **`src/ai/defaultai_seafaring.cc`、`defaultai_*.cc` 其余分文件**：与上同因，只读了 `defaultai.h` 全文与 `defaultai_warfare.cc` 关键段。
3. **`src/economy/ship_fleet.cc`、`shipping_schedule.cc`、`portdock.cc`、`ferry.cc`、`waterway.cc`**：只读了头文件结构；航运/渡船调度机制在报告中按结构级描述，未声称实测。
4. **`src/logic/map_objects/tribes/production_program.cc` 未逐行段**：`ActConstruct`/`ActTrain`/`ActFind*` 及作用域/PC 解析器；`worker_program.cc` 别名解析未读。
5. **`src/logic/map_objects/tribes/warehouse.cc` 大段存储/请求逻辑**（`Warehouse::act`、`enable_spawn`、`SoldierRequest`）：只读了关键函数。
6. **`src/scripting/lua_game.cc`、`lua_map.cc`、`lua_ui.cc`、`lua_editor.cc` 等绑定文件**：未枚举 API 全表，只确认 `lua_root.cc` 的注册与 `modify_unit`。
7. **`src/graphic/gl/*` 着色器、`src/audio`、`src/notifications`、`src/website`、`src/chat`**：非核心机制，仅按目录统计。
8. **其他部落（amazons/atlanteans/empire/frisians）的 `data/tribes` Lua**：只抽读 barbarians 的 `lumberjacks_hut/init.lua` 与 `brewery/init.lua` 及 `desert/beach/init.lua`，未逐个对比 5 部落差异。
9. **`regression_test.py` 的 `discover_*` 依赖的具体 `test/maps` 场景脚本**：只读了框架与 `stable_save.lua`，未逐一读 11 个 `.wmf` 内的 Lua。
10. **`doc/sphinx` 其余 rst、`.github/workflows/*.yaml` 的其余细节、`utils/` 脚本、`.clang-tidy`**：只抽样或按文件名核对；`implementation.rst` 与 `geometry.rst` 已读并记录了与代码的不一致处。
11. **`src/logic/map_io/*` 的逐字段格式**：`EconomyDataPacket`/`GameCmdQueuePacket` 等 packet 按文件名与调用点确认存在，未逐字段比对字节布局。
12. **未编译、未运行、未做性能实测**：所有性能/瓶颈判断均为源码结构或注释推断，报告中已加 [推断] 标注。

## 四、精读统计

- 全文 Read 精读：**45 个文件**（其中 C++ 头/源 39 个、Lua/测试 6 个；另用 Read 通读 `workspace/templates/` 3 个模板、Skill 文档与 `README.md` 等辅助文件，不计入上表）。
- 分段/检索精读：**21 组、约 60 个文件**，含 `src/` 核心子系统全部入口。
- 总涉及核心文件约 105 个，源码读取量级约 6.9 万行（对所列文件 `wc -l` 汇总，含重复计列）。
- 证据锚点：`APPENDIX.md` §E 登记 115 条；`REPORT.md` 全篇引用 126 个不同文件路径，均经脚本核验存在且行号未越界。
- 核验命令：`AGENT_NOTE_ROOT=reports/13-widelands/notes npx tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（输出 `ok`，见 `SUMMARY.md` 与最终回执）。
