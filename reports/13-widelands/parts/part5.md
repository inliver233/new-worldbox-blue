## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 分组：Must（决定“像不像 Settlers 式/世界模拟的经济与调度”）、Should（显著提升工程性）、Nice（按需）。每条：机制 — 为什么 — 落地要点（数据结构/伪代码）— 来源锚点 — 适配代价。若自研目标是 WorldBox 式“上帝视角世界模拟”而非 RTS，请优先读每条的“可裁剪部分”。

### Must

1. **统一延迟任务时间轮 + 命令模式（`CmdQueue` + `Command` 层次）**
   - 为什么：把生产步骤、搬运、AI、经济平衡、Lua 脚本定时全部收敛到一个按 gametime 排序的可存档队列，天然得到“确定性顺序 + 可回放 + 可暂停/变速 + 无每帧全量遍历”。
   - 落地要点：`vector<priority_queue<Item>> buckets(65536)`，`idx = due % 65536`；`Item{due, category, serial, cmd*}` 全序；`run_queue(interval, gametime)` 逐毫秒弹出到期项；`Command`/`GameLogicCommand`（可存档/进同步流）/`PlayerCommand`（可网络/回放，带 `sender, cmdserial`）三层；实体用 `schedule_act(tdelta)` 入队。
   - 来源：`src/commands/cmd_queue.h:28-96`、`cmd_queue.cc:73-129`、`command.h:43-122`、`src/logic/map_objects/map_object.cc:540-551`。
   - 适配代价：低（~300 行 C++/C#/Rust/Go 即可）；注意：时间轮槽数须 ≥ 最大延迟或做二级轮；1 ms 步进在超长延迟下也可改为按“下一到期事件”跳步（WorldBox 式慢节奏可改为 100 ms 粒度）。

2. **需求/供给/传输三段式物流（`Economy`/`Request`/`Supply`/`Transfer`）**
   - 为什么：把“谁缺什么、谁有、怎么送”从个体行为中剥离，个体只执行一条 `Transfer` 路线；新建筑只需声明 `Request` 或 `Supply` 即可接入全图物流，经济算法可独立优化/测试。
   - 落地要点：`Request{target, type, index, count, priority, transfers[]}`；`Supply` 接口 `get_position/is_active/has_storage/nr_supplies/launch_*`；每 200 ms 定时命令：`process_requests`（对每个 open request 找最佳 supply，算 priority 入堆）→ 弹出 `start_transfer` → `handle_active_supplies`（散货归仓）→ `check_imports`（本地替代）。`Transfer{request, destination, ware|worker, Route}` 随携带者推进 `get_next_step()`。
   - 来源：`src/economy/economy.cc:739-989,1162-1367`、`request.h:54-164`、`supply.h:35-112`、`transfer.h:36-120`。
   - 适配代价：中（主要工作是设计“节点图”和“运输者执行 Transfer”）。

3. **旗-路图路由 + 节点内嵌寻路状态（`RoutingNode`/`Router`/`RouteAStar`）**
   - 为什么：物流寻路只发生在稀疏的旗/港口图上，节点数远小于地图格；状态内嵌节点 + `cycle` 时间戳 + `CookiePriorityQueue` decrease-key 几乎零分配，适合每 200 ms 一次的大批量匹配。
   - 落地要点：`RoutingNode{cycle[2], cookie[2], realcost[2], backlink[2], estimate[2]}`；`Router{cycle, reset}`；`RouteAStar<Estimator>` 模板（`AStarEstimator` 用直线距离×单位代价，`AStarZeroEstimator` 为 Dijkstra）；`Flag::get_neighbours` 边权 = 道路时间 × (1 + 两端旗拥堵/2)；港口通过 `PortDock::add_neighbours` 接入。
   - 来源：`src/economy/routing_node.h:58-106`、`routeastar.h:102-197`、`router.cc:31-137`、`flag.cc:282-320`。
   - 适配代价：低-中；注意“一个经济同时只能跑一个 RouteAStar”（状态内嵌），多线程需拷贝状态或改为外部表。

4. **数据驱动的实体/建筑/程序 DSL + 懒加载注册表**
   - 为什么：内容增长不拖垮引擎；Widelands 用 5 个部落、数百建筑/工人/货物全靠 Lua 表+动作字符串，C++ 只认“动作类型”集合；懒加载让菜单/编辑器秒开。
   - 落地要点：`register.lua` 返回 `{name -> attributes}`；`DescriptionManager` 只登记 `(name, init.lua 路径, attributes, caller)`；首次用到才执行 `init.lua`（检测循环依赖、防重复）；`new_*_type` 统一入口；生产/工人 `programs` 解析成动作对象并进行静态校验（产出必须在 outputs 中）；Mod 用 `preload.lua/postload.lua` + `__replace_if_exists`。
   - 来源：`src/logic/map_objects/description_manager.h:37-141`、`description_manager.cc:74-200`、`src/scripting/lua_root.cc:820-940`、`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua`、`production_program.cc:447-450,746-800,1231-1410`。
   - 适配代价：中-高（需同时做校验器、热重载/存档兼容策略）；WorldBox-like 可先用 JSON + 数据校验脚本实现 80%。

5. **目标库存 + 仓储策略 + 经济区（districts）驱动的宏观决策**
   - 为什么：玩家/上帝只需设置少量旋钮（目标库存、优先/不存/清空、区划），复杂生产链自动按库存缺口与距离调整；同一 `needs_ware_or_worker` 同时服务生产程序与 AI。
   - 落地要点：每经济每物资 `TargetQuantity{permanent, last_modified}`；每仓库每物资 `StockPolicy`；多源 Dijkstra 把每个节点归到最近仓库区；`needs_ware_or_worker(id, flag)` 按 `target_district = ceil(target_global / nr_districts)` 同时看本区与全局库存；跨区 import 门限 `kTryImportThreshold=8`；已有跨区 transfer 仅节省 ≥10800 且 ≥旧成本 1/4 才替换。
   - 来源：`src/economy/economy.cc:513-591,1252-1367`、`economy.h:96-110`、`warehouse.h:100-128`。
   - 适配代价：中。

6. **确定性基础设施：逻辑 RNG + SyncEntry 同步流 + 命令日志回放 + 周期 MD5**
   - 为什么：回放、多人、回归测试三用一体；不需要预测/回滚，只要所有状态变化可重放且有一致性校验。Widelands 把“非命令路径的状态变化”（如 `process_requests` 批量匹配）也写入同步流，这对排查 desync 极有价值。
   - 落地要点：`logic_rand()` 唯一随机入口并写 `kRandom + 值`；种子写 `kRandomSeed`；为每类批量/非队列副作用定义一个 `SyncEntry`（类型+参数）；同步流滚动 32 段摘要；每 200 ms/按需记 MD5；回放文件 = 初始快照 + RNG 状态 + 命令日志（含 duetime/cmdserial）+ 周期 MD5。
   - 来源：`src/logic/game.h:67-107,477-509`、`game.cc:147-203,976-1032`、`replay.cc:53-268`。
   - 适配代价：中（需要长期纪律与 code review 清单）。

### Should

7. **双线程（UI/渲染 vs 逻辑）+ 粗粒度帧锁 + 可重入锁借用 + 死锁自检**
   - 为什么：逻辑长帧不冻结 UI，UI 重绘/输入不阻塞模拟；`MutexLock` 的 `try_lock` 轮询 + `stay_responsive` 回调 + 借用表 + 双线程死锁检测，是 C++ 手写并发里少见的“可运维”设计。
   - 落地要点：命名锁枚举；每锁 `recursive_mutex` + owner/waiters 元数据；初始化线程等锁时执行 `stay_responsive_`（重绘“请稍候”）；`NoteThreadSafeFunction(fn, wait)` 跨线程调用并登记 `{inner, outer}` 借用；固定加锁顺序（如 `kObjects → kLua`）写入文档与 debug 断言；逻辑线程每帧 `kLogicFrame`。
   - 来源：`src/base/mutex.h:34-72`、`multithreading.h:40-101`、`multithreading.cc:107-162,220-478`、`src/ui/basic/panel.cc:200-240,363-490`。
   - 适配代价：高（不建议小团队在首个原型阶段照搬；可先单线程 + 帧预算，等确有卡顿再上）。

8. **Bob 任务栈 + 异步信号状态机（可存档的实体行为）**
   - 为什么：比行为树更贴合“可被抢占的物理动作”，而且每层 `State` 可序列化、每步由 `CmdAct` 驱动（无需每帧 update）；信号“立即簿记 + 异步顶层处理”让“路被拆/建筑被毁/位置改变”等外部事件安全打断任务。
   - 落地要点：`Task{update, signal_immediate, pop, unique}`；`stack_` 为 `vector<State>` 并预留；`update` 必须重新调度/弹栈/发信号；`send_signal` 两段式；`actid_` 过滤过期 `CmdAct`；`schedule_act` 用 10/50 ms 等短延迟控制响应速度。
   - 来源：`src/logic/map_objects/bob.h:77-211`、`bob.cc:153-360`、`worker_tasks/dropoff.cc`、`worker_tasks/carrier_road.cc`。
   - 适配代价：中；WorldBox-like 的生物/工人可只保留“idle/move/gather/build/flee”几个任务，子任务用 push/pop 组合。

9. **两遍派生地形能力缓存 + 局部重算（`NodeCaps`/`Field.caps`）**
   - 为什么：把“可走/可建/可挖/港口/是否阻塞连通”的昂贵判定预计算成每节点 1–2 字节，仅地形/高度/建筑变化时重算两跳范围；适合 WorldBox 式高频放置/破坏。
   - 落地要点：`Field.caps/max_caps`；Pass 1 看 6 个三角形与节点上的 immovable；Pass 2 看右下邻居可建旗、`calc_buildsize`、BIG 邻接检查、`is_cycle_connected`、坡度/高差阈值、矿/港规则；`recalc_for_field_area(radius 2)`。
   - 来源：`src/logic/map.cc:178-201,1438-1725`、`nodecaps.h:24-60`。
   - 适配代价：低（规则可换成自己的世界规则）。

10. **AI 固定任务池 + 分片抽查 + 数据化提示 + 离线参数**
    - 为什么：避免每帧全图思考；用 `aihints` 把“这栋楼需要水/是扩张型/是船厂/基础数量”写成数据，AI 规则不硬编码建筑名；最近 20 年积累的调参使用独立参数文件（.wai）与适应度评估，可离线进化。
    - 落地要点：`SchedulerTask{id, due_time, priority, call_count, total_exec_time_ms, max_exec_time_ms}`；`taskPool` 按到期排序；每帧最多 `kMaxJobs=4`；延迟大时 `sqrt(delay/400)` 补跑；每任务只抽查 N 个实体；`BuildingHints` 字段（`basic_amount, prohibited_till, forced_after, needs_water, is_space_consumer, is_expansion_type, is_fighting_type, is_mountain_conqueror, requires_supporters, is_shipyard, supports_seafaring, ai_limit[3]`）；`AiPersistentState` 存 `magic_numbers[]` 等，`ManagementData::review()` 产出标量 score。
    - 来源：`src/ai/defaultai.cc:232-580`、`defaultai.h:158-190`、`ai_hints.h:30-104`、`ai_help_structs.cc:540-600`、`ai_dna_handler.cc`。
    - 适配代价：低-中；离线遗传调参只建议作为“参数搜索框架”，不要依赖其旧神经实现。

11. **zip 归档 + 分 packet 版本化存档 + 对象序号重映射**
    - 为什么：每子系统独立读写/升级，问题可定位到具体 packet；对象引用用“文件序号”而非地址/全局 serial，读档时两阶段（建空对象 → `load_pointers`）恢复引用。
    - 落地要点：每个 packet 写 `u16 version`；加载器按固定顺序读并校验版本；`MapObjectSaver` 的 `map<MapObject*, {fileserial, registered, saved}>`；读侧 `MapObjectLoader` 提供 `mol.get<T>(serial)`；保存前写备份，失败恢复。
    - 来源：`src/game_io/game_saver.cc:44-108`、`game_loader.cc:64-180`、`map_io/map_saver.cc:74-300`、`map_object_saver.h:30-90`、`generic_save_handler.cc:28-205`。
    - 适配代价：低-中。

12. **渲染侧延迟队列（`RenderQueue`）+ 分层小地图**
    - 为什么：大规模精灵/地形场景下，把绘制按 `program/z/不透明` 排序批处理能极大减少 draw call 与状态切换；逻辑与渲染完全解耦（只传位置/动画时间/可见区域）。
    - 落地要点：`Item{program_id, z, key, blend, args}`；`opaque_items_`/`blended_items_` 两个向量；`enqueue` 递增 z；`draw()` 排序后按程序合并；地形按三角形（d/r）与 64px 贴图；小地图用位掩码图层 + 增量行绘制。
    - 来源：`src/graphic/render_queue.h:40-197`、`game_renderer.cc:53-105`、`minimap_renderer.h:30-100`。
    - 适配代价：中（GPU 2D 批处理可用引擎现成 renderer 替代，保留“排序+批处理”思想即可）。

### Nice

13. **旗拥堵权重 + 道路钱包升降级**：用很小状态模拟“运输投资与维护”——`wallet += 2*(carriers+1)*(4*queue+steps)`，超 900 升级（扣 600）、每秒扣 `carriers`、负值降级（`flag.cc:282-320`；`road.cc:457-524`）。
14. **经济区 + 军事影响场**：`district_center_` 与 `Player::Field::military_influence` 提供“局部经济/边界推进”的低成本抽象（`economy.cc:1252-1283`；`player.h:222-233`）。
15. **建筑设置对象（`BuildingSettings` 子类）**：`ProductionsiteSettings/MilitarysiteSettings/TrainingsiteSettings/WarehouseSettings/MarketSettings` 统一承载输入上限、优先级、停开、驻军、库存策略，并可 `save/read`（`building_settings.h:42-131`）；UI/存档/AI 共用。
16. **Lua 协程定时脚本（`run/sleep/wake_me`）**：脚本能像同步顺序代码一样写“等 3 秒再检查”，由 `CmdLuaCoroutine` 进入命令队列并随存档保存（`data/scripting/coroutine.lua`；`lua_coroutine.cc`）；适合战役、任务、随机事件导演。
17. **离线 AI 参数进化框架（`AiDnaHandler` + `ManagementData::review`）**：只把“阈值参数外置 + 批量自对弈 + 适应度分数”思想拿去用，不要照搬其旧神经/曲线（`ai_help_structs.cc:540-800`；`ai_dna_handler.cc`）。
18. **Add-on 覆盖策略（`__skip_if_exists/__replace_if_exists` + `modify_unit`）**：允许 Mod 只改一个属性而不复制整个文件；代价是加载时需做依赖与冲突检测（`description_manager.cc:132-210`；`lua_root.cc:942+`）。

## 12. 避坑、失败教训与未竟之处

> 以下每条均来自源码中的真实注释/TODO/半成品或可直接验证的设计事实，给出锚点与触发条件。

1. **全局单一优先队列做命令调度——已被证明是瓶颈并被替换。** 源码注释：旧实现 `priority_queue` 按 execution_time/serial/type 排序“proved to be a performance bottleneck on big games”，改 65536 桶后“removed the bottleneck”；先试 `unordered_map` 却“grew beyond all limits when accessed with gametime”，退回 vector；代价是存档需遍历直到找不到新命令（`src/commands/cmd_queue.h:30-46`）。触发条件：命令数 O(万)/分钟的大地图或高频定时事件。迁移建议：一开始就用分桶/分层时间轮；不要用 `unordered_map<gametime, ...>`。
2. **粗粒度 `kObjects` 锁与固定锁序是死锁雷区。** `Panel::do_run` TODO：“overbroad locking. Should be refined, but that needs a lot of hunting down problems”，并说明 Lua 插件定时器在 UI 线程运行后，所有 Lua 入口必须先 `kObjects` 后 `kLua`，否则死锁（`src/ui/basic/panel.cc:427-432`）；`LuaCoroutine::resume()` 与 `GenericSaveHandler::save()` 都靠这条隐式顺序（`lua_coroutine.cc:71-73`；`generic_save_handler.cc:117-120`）。触发条件：任何逻辑线程持有 `kLua` 时回调 UI、保存与 Lua 计时并发、新增锁不登记到顺序表。迁移建议：文档化锁层级 + debug 断言；或改为单线程 + 消息泵。
3. **经济分裂是延迟的“最终一致”。** `Economy` 注释：拆路后两旗“always in same economy but not always connected”，因此“most code operates on the assumption that they are, with fallbacks for when they aren't”（`src/economy/economy.h:73-82`）；真正检查在 `balance()` 的 `check_splits()`（`economy.cc:156-220,1370-1380`）。触发条件：大规模拆路/建筑被毁后、下一轮 balance timer 之前调用 `find_route`/`recalc_districts` 之外的连通性假设；`recalc_districts()` 注释明确“Do not call when pending splits/merges may exist”（`economy.cc:1251`）。迁移时要么同步维护连通分量，要么所有查询返回“可能不连通”的 fallback。
4. **魔法阈值硬编码且随玩法漂移。** `kTryImportThreshold=8`、`kTryOtherSupplyThreshold=12`、`kSupplyReplacementMinSaving=12*1800/2=10800`、`kSupplyReplacementRatio=4`、`kRoadAnimalPrice=600`、`kRoadMaxWallet=1500`、`kBlacklistDurationAfterEvict=18000`、`kMaxTransferPriority=16` 等散落各处；TODO：“Should be dynamic and use cost instead. We should store the route cost for each flag in recalc_districts()…”（`economy.cc:1285-1295`）。触发条件：不同移动速度/地图尺度/Mod 单位。迁移建议：集中成可配置表并按地图尺度/速度缩放，最好用真实路线代价而非直线距离。
5. **AI 每次建设/修路后重算整片可建区域。** `defaultai.h:61-70` 的 TODO 列表直言：“currently the whole buildable area owned by defaultAI is rechecked after construction of a building or a road. Instead it would be better to write down the changed coordinates and only check those and surrounding ones”；同段还指出军事建筑检查“checks the whole visible area for enemy area, but it would already be enough, if it checks the outer circle ring”。触发条件：AI 领地大、频繁建设（也是 AI 拖慢逻辑帧的主因[推断]）。迁移建议：脏区块/增量更新 + 抽样。
6. **AI“训练/基因组”是遗留实验，不要当现代 AI 架构。** `MagicNumbersSize=200, kNeuronPoolSize=80, kFNeuronPoolSize=60`（`player.h:170-174`）与 `neuron_curves`、crossover/mutate（`ai_help_structs.cc:428-800`）是早期遗传调参；`kManagementUpdate` 注释“used for training the AI, so it should be usually disabled”（`defaultai.cc:518-538`）；`AiDnaHandler` 的输出注释指向已过时的 wiki 页面（`ai_dna_handler.cc:120`）。触发条件：想复刻“神经网络 AI”时。迁移建议：只借用“参数外置 + 离线评估+选择”的框架，不照搬其网络/曲线实现。
7. **`training_wheels`（新手引导目标）自 v1.0 起被 `#if 0` 整体屏蔽。** `game.cc` 有至少 10 处 `#if 0  // TODO(Nordfriese): Re-add training wheels code after v1.0`（`game.cc:110,274,461,510,548,652,660,727,786` 等），`src/logic/training_wheels.cc:19` 同样 `#if 0`。触发条件：把 `TrainingWheels` 当作现有特性或复用其代码。迁移建议：不要把它当可用子系统；引导/任务系统直接设计成 Lua 协程（Widelands 的 `data/scripting/objective_utils.lua` 与 win_conditions 才是活的路径）。
8. **存档/自动保存时机依赖帧率与机器速度。** `Game::think()` 的 TODO：“it depends on the speed of the computer and the fps if and when the game is saved - this is very bad for scenarios and even worse for the regression suite (which relies on the timings of savings.)”（`src/logic/game.cc:878-881`）。回归测试因此不得不用 `stable_save()` 轮询 `last_save_gametime`（`test/scripting/stable_save.lua:6-38`）。触发条件：回放/测试中触发自动保存；迁移建议：把保存/自动保存做成固定 gametime 的 `GameLogicCommand` 或明确在帧边界检查。
9. **场景不可回放、非 `sync_safe` 的 add-on 禁用回放。** `Game::run()` 对 `StartGameType::kSinglePlayerScenario/kMultiPlayerScenario` 等直接 `set_write_replay(false)`（`game.cc:647-649`），并遍历所有启用 add-on，发现 `!sync_safe` 即关闭回放（`game.cc:620-640`）。触发条件：带场景脚本或 Mod 的对局无法用回放/同步哈希排错。迁移建议：Mod API 应显式要求“确定性边界”（禁止 UI/时间/随机副作用）并提供沙箱校验，而不是一刀切禁回放。
10. **整包 ERIS 持久化 Lua 状态很脆弱。** `MapScriptingPacket::read` 只接受 `packet_version >= 5 && <= kCurrentPacketVersion`，为损坏存档还要临时把 `SIGABRT` 转成异常（`map_scripting_packet.cc:78-110`）；`persistence.cc` 靠手写白名单 `kPersistentGlobals` 剔除 C 函数与 `wl` 模块（151-250）；`ReplayReader` 不接受旧版本（`replay.cc:76-79`）。触发条件：升级 Lua 侧 API/内建、改白名单、读旧档。迁移建议：限制可持久化脚本状态为“数据表 + 显式 `__persist` 白名单”，不要让脚本持有引擎对象引用；或把剧情状态全部放在命令/组件里。
11. **`RenderQueue` 的并行重叠矩形实验被放弃。** 注释：“I experimented with a linear algorithm to find all overlapping rectangle pairs (see bzr history), but it did not buy the performance I was hoping it would. So I abandoned this idea again.”（`render_queue.h:63-66`）；TODO 指出 UI/建筑/旗未按统一 z 层导致批处理机会流失与 z 层问题（72-77）。触发条件：想当然地在 CPU 端做复杂排序/并行批处理。迁移建议：先把资源打包进 atlas 并按 program/z 粗分，再测量。
12. **随机地图生成器的“均匀化”与简化算法。** 直方图均衡强制高度均匀分布（`map_generator.cc:385-423`）会让地图缺少自然的大尺度海拔趋势；“TODO(unknown): Check how the editor handles this…”（`map_generator.cc:118`）；玩家起点分配注释“This is a kinda dump algorithm … if you've got a better idea, feel free to fix it”（733-735）；“The heights can not be lower than water-Shallow — there will never be an ocean yet”（537）。触发条件：直接照搬制作多样地形。迁移建议：保留确定性种子与噪声组合框架，但改用 fBm/域扭曲/生态分区并保留海洋深度。
13. **`Field` 的“手工打包 + 友元大杂烩”与热路径耦合。** 注释：“TODO(unknown): This is all one evil hack :(”（`field.h:58`）、“view Field more as a plain old structure rather than a class”；`Button/Friend Map/Bob/BaseImmovable`、原子成员手动拷贝。触发条件：想加字段或做并发热更新；迁移建议：小地图用 SoA/SIMD 友好的独立数组，或至少把逻辑/渲染字段拆开。
14. **“经济定时器”不是线程——别被“多线程/剥离”误导。** 实测检索 `src/economy`、`src/logic` 内没有 `std::thread`（全库 `std::thread` 仅 `wlapplication.cc` 的逻辑线程与 `network` 的 Asio 线程）；经济、AI、寻路都在逻辑线程经 `CmdCallEconomyBalance`/`CmdAct` 串行执行（`economy.cc:723-736`；`game.cc:871-889`）。为什么会误以为“经济是独立线程”？因为 `Economy` 与 `Flag/Road` 是独立子系统且有定时平衡；但“剥离”是模块边界（economy 目录、`CmdCallEconomyBalance`）而非 OS 线程。迁移时若真要多线程经济，需要先解决“状态共享 + 确定性顺序 + 同步流”的冲突。
15. **`RoutingNode` 共用状态导致同时只能一个 `RouteAStar`。** 注释 `@warning It is currently impossible to have two RouteAStar instances running concurrently.`（`routeastar.h:66-67`）；`Router::mpf_cycle` 每经济一个。触发条件：想并行寻路/在 UI 线程同时调用经济寻路。迁移建议：把寻路状态放外部 map 或加锁/拷贝。
16. **`MapObject::schedule_act` 的断言与“旧 act 丢弃”依赖 `duetime >= gametime`。** `cmd_queue.cc:92` `assert(cmd->duetime() >= game_.get_gametime());`；`Game::do_send_player_command` 专门处理跨线程造成的过期 duetime（`game.cc:850-868`），但其他 `enqueue` 路径没有兜底。触发条件：异步线程直接构造命令入队。迁移建议：所有入队经统一入口检查/顺延。
17. **`TODO/FIXME` 统计：** `src` 非 third_party 的 `.cc/.h` 中 `TODO|FIXME|HACK|XXX` 计约 531 处（无 FIXME，基本为 TODO；最多：`src/ai/defaultai.cc` 25、`src/logic/game.cc` 17、`src/map_io/map_buildingdata_packet.cc` 16、`network/gamehost.cc` 13、`gameclient.cc` 13、`scripting/logic.cc` 12、`wlapplication.cc` 11、`editor/map_generator.cc` 10、`ui/game/buildingwindow.cc` 8）。这说明大中型历史代码中“已知未竟”大量存在，应把它们当作阅读线索而非可依赖特性。

**“不要照抄”清单（取舍对照）：**
- 要抄“命令队列 + 经济定时器”的**确定性串行模型**，不要抄“把经济放到独立线程”的幻想（后者要重做确定性/同步流）。
- 要抄“分桶时间轮”，不要抄“全局优先队列/`unordered_map` 按时间键”。
- 要抄“`register.lua` 懒加载 + 程序 DSL”，不要抄“整包 ERIS 持久化任意 Lua 堆”（版本兼容与安全成本高）。
- 要抄“AI 分片任务池 + aihints 数据化”，不要抄“每次建设全图重算”和“旧神经基因组”。
- 要抄“存档 packet 版本化 + 对象序号重映射 + 保存备份”，不要抄“把保存塞进 `think()` 末尾靠帧率触发”。
- 要抄“`RenderQueue` 按 program/不透明性排序批处理”，不要抄“CPU 端重叠矩形并行算法”。

## 13. 关键源码导读路径

> 每条 `path:line` 给出符号/看点；建议按顺序读；标记【全】表示本报告已用 Read 全文精读。

1. 【全】`src/commands/cmd_queue.h:28-96` 与 `cmd_queue.cc:73-129` — `kCommandQueueBucketSize=65536`、`CmdItem` 全序、`enqueue` 三类 serial、`run_queue` 逐毫秒推进与 `kRunQueue` 同步写入；文件头性能史注释。
2. 【全】`src/commands/command.h:43-122` — `Command`/`GameLogicCommand`/`PlayerCommand` 三层契约与 `cmdserial` 唯一性要求。
3. 【全】`src/economy/economy.h:57-110,261-305` — `Economy` 设计注释（延迟分裂、ware/worker 双经济）、`TargetQuantity`、字段表。
4. `src/economy/economy.cc:513-591,739-989,1162-1390` — `needs_ware_or_worker`、`find_best_supply`、`process_requests/balance_requestsupply`、`handle_active_supplies`、`recalc_districts`、`check_imports`、`balance`。
5. 【全】`src/economy/flag.h:67-242` + `flag.cc:282-320,443-479,711-801` — 旗字段/容量/边权/`add_ware`/`call_carrier`。
6. `src/economy/road.cc:155-245,457-524` + `src/economy/road.h:43-44` — `request_carrier`、`charge_wallet/pay_for_road` 钱包升降级。
7. 【全】`src/economy/request.h:54-164` + `request.cc:282-350,412-450` — `Request` 字段、`get_priority`、`get_normalized_transfer_priority`、`start_transfer`。
8. 【全】`src/economy/routing_node.h:58-106`、`routeastar.h:102-197`、`router.cc:31-137` — 节点内嵌寻路状态、`RouteAStar::push/step`、`AStarEstimator`。
9. 【全】`src/logic/field.h:55-303`、`nodecaps.h:24-60`、`pathfield.h:38-88` — `Field` 布局与 `static_assert`、`NodeCaps` 位、`Pathfield` 16 字节。
10. `src/logic/map.cc:178-201,1438-1725,2027-2148,2254-2410` — 能力两遍重算、`calc_cost` 公式、`findpath`。
11. `src/editor/map_generator.cc:201-425,430-590,591-845` — 噪声/直方图均衡、地形分类、资源/造物、起点。
12. 【全】`src/logic/map_objects/bob.h:77-211` + `bob.cc:153-360` — 任务栈/信号/调度不变量。
13. 【全】`src/logic/map_objects/tribes/worker_tasks/dropoff.cc:25-107`、`transfer.cc:32-231`、`carrier_road.cc:30-121` — 工人/搬运工任务实现。
14. `src/logic/map_objects/tribes/productionsite.cc:851-923,989-1185` + `production_program.cc:447-450,746-800,1231-1410,1998-2100` — 生产程序解释器、`consume/produce/return/construct`。
15. 【全】`src/logic/map_objects/tribes/constructionsite.h:54-164` + `constructionsite.cc:602-717` — 工地与建造步骤。
16. `src/logic/map_objects/tribes/warehouse.cc:1338-1408,1463-1510` — `can_create_worker/create_worker/plan_workers`。
17. `src/logic/map_objects/tribes/battle.cc:45-65,295-320` — 战斗随机公式与 `kBattle` 同步。
18. `src/ai/defaultai.cc:232-580` + `defaultai.h:155-190` + `ai_hints.h:30-104` — AI 节流、任务池、周期常量、`BuildingHints`。
19. 【全】`src/logic/replay.cc:53-268` + `src/logic/game.h:67-107,477-509` + `game.cc:147-203,976-1032` — 回放格式、同步流、MD5、`logic_rand`。
20. `src/network/gamehost.cc:2105-2188` + `gameclient.cc:1123-1228` + `network.h:85-113` — 同步报告、desync、`NetworkTime`。
21. `src/game_io/game_saver.cc:44-108` + `game_loader.cc:64-180` + `map_io/map_saver.cc:74-300` + `map_io/map_scripting_packet.cc:90-147` — 存档 packet 顺序与 Lua 持久化。
22. 【全】`src/logic/map_objects/description_manager.h:37-141` + `description_manager.cc:74-200` + `src/scripting/lua_root.cc:820-940` — 懒加载注册表与 Lua 描述 API。
23. 【全】`src/graphic/render_queue.h:40-197` + `game_renderer.cc:53-105` — 延迟渲染队列。
24. 【全】`src/base/mutex.h:34-72`、`multithreading.h:40-101`、`multithreading.cc:107-162,220-478`、`src/ui/basic/panel.cc:200-240,363-490` — 自定义锁/借用/死锁检测与双线程循环。
25. 【全】`data/scripting/coroutine.lua`、`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua`、`register.lua`、`data/tribes/initialization/barbarians/init.lua`、`data/world/terrains/desert/beach/init.lua`、`test/scripting/stable_save.lua` — 数据驱动样例与测试夹具。
26. `regression_test.py:120-375,516-575` + `test/maps/lua_testsuite.wmf/scripting/*.lua` + `src/economy/test/test_routing.cc`、`test_road.cc`、`src/ai/test/test_ai.cc`、`test_ga.cc` — 测试与回归。

## 14. 局限与未验证项

- **未逐行精读的子系统**：`src/ui` 的大部分窗口/编辑器工具（83k 行中精读 `panel.cc`、`mapview.cc/h`、`interactive_base.cc` 片段与若干窗口局部）；`src/graphic` 的 OpenGL shader/字体/纹理图集实现（仅读 `render_queue.h`、`game_renderer.cc` 局部、`minimap_renderer.h`）；`src/network` 的完整协议状态机、NAT/代理与 `internet_gaming.cc`；`defaultai_warfare.cc` 与 `defaultai_seafaring.cc` 只读了开头与函数清单；`src/scripting` 多数 `lua_*.cc` 绑定（只精读 `lua_root.cc` 描述 API、`lua_coroutine.cc`、`persistence.cc` 片段）与 `lua_ui.cc`；`src/editor` 除 `map_generator.cc` 外未读；`src/sound`、`src/chat`、`src/notifications` 内部实现未读；`data/tribes` 只精读 barbarians 的初始化与样例建筑/地形，其他 4 个部落仅统计规模；`data/world/init.lua` 未全文读；`doc/sphinx` 只读 `geometry.rst`、`implementation.rst`；`utils/` 脚本未逐行读。相关结论基于结构抽样，需在原文件二次核对。
- **推断项**：§8“AI 是大地图 CPU 主热点”由 TODO 与架构推得，未做实际 profiling；§11 迁移代价评级、§5 领土影响场“离散势能场”类比、§6 内存大小推算、§12“training wheels 放弃原因”等为 [推断]/[归纳]；未构建、未运行、未做基准测试，所有性能数字来自源码注释或常量而非实测。
- **文档与代码不一致**：`doc/sphinx/source/implementation.rst` 仍写 `scripting/scripting.h`、`Cmd_LuaScript/Cmd_LuaCoroutine`（旧名），代码实际为 `src/scripting/lua.h`、`CmdLuaScript/CmdLuaCoroutine`；几何文档称“边目前没有属性”，但 `Field` 已有 `road_east/southeast/southwest` 渲染槽；README 写 “Python >= 1.5.2” 明显是笔误（实为 2.x/3.x 之误[推断]）。`map_generation.lua` 头部注释称“not sourced by world/init.lua, only loaded when random map generator is initialized in the Editor”，但 `src/editor/map_generator.cc:45` 是 `egbase.lua().run_script("world/map_generation.lua")` 确认一致。
- **规模口径**：代码行 302,434 为 `src` 下 `*.cc/*.h` 拼接统计（含注释/空行、含 test 与 third_party）；文件数 725 `.h`、695 `.cc` 含 test/third_party；Lua 2,314 文件 113,493 行为 `data/` 下全部 `.lua`（含 campaigns 27,241、tribes 各子目录、maps 3,570、templates 1,141）；`test/` 473 个文件多为 `.wmf` 地图内部文件。`TODO/FIXME` 计数 531 为 `rg -o "TODO|FIXME|HACK|XXX"` 在 `src` 非 third_party 的 `.cc/.h` 的匹配数。
- **版本细节**：快照日期 2026-12-17，`NEXT_STABLE_VERSION=1.4`，Release_Notes 的 1.4 条目链接尚空；1.3/1.4 新功能（economy districts、market trading、naval warfare preview、garrisons、diplomacy）只在源码/数据/注释层面确认存在，未做玩法级验证。`SYNCREPORT_INTERVAL` 的具体常量值未追到定义行；`MapObjectSaver` 序号分配细节、`utils/` 脚本行为、ERIS 版本号语义、`AI` 全部权重公式未逐条核对。
- **未验证的“可运行性”**：未编译、未运行测试、未验证 CI 通过状态；仓库为只读快照。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`main()`（`src/main.cc`）→ `set_initializer_thread()`（`src/wlapplication.cc:388` 调用，定义在 `src/base/multithreading.cc:59-67`）→ `WLApplication::run()`（`wlapplication.cc:945`）→ 栈上构造 `GameLogicThread` 启动 `std::thread(&UI::Panel::logic_thread)`（`wlapplication.cc:239-249, 946`）→ 逻辑线程 `set_logic_thread()` 后等待 `logic_thread_locked_ == kFree`（`panel.cc:203-214`）→ 主线程进入具体界面：菜单→新建游戏后 `Game::run()`（`game.cc:614`）：`postload()`（加载地图/描述/注册世界与部落）→ `create_default_infrastructure()` 等 → `ReplayWriter`（若 `writereplay_`）→ `sync_reset()` → `state_ = gs_running` → 立即 `think()` 一次（注释“Immediately progress the game by 1 tick before removing the loader UI”，`game.cc:779-785` 附近）→ `get_ibase()->run<Returncodes>()` 进入 `Panel::do_run()`。`do_run()` 把 `logic_thread_locked_` 置 `kFree` 后，逻辑线程下一次 50 ms 轮询发现 `modal_` 有 `pf_logic_think`（由 `InteractiveBase` 构造时设置）即执行 `game_logic_think()` → `egbase().think()` → `Game::think()` → `ctrl_->think()` → `run_queue(...)`，第一帧模拟由此发生。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
一逻辑帧由 `Game::think()` 驱动（`game.cc:871-889`）：① 排空 `pending_player_commands_`：每条 `do_send_player_command()`→ `ctrl_->send_player_command()`（单机赋 `cmdserial`、写回放日志、`cmdqueue.enqueue`；网络发送/主机广播；回放抛异常）；② `ctrl_->think()`：单机更新 `time_`（`get_frametime`）并驱动 AI `DefaultAI::think()`（内部 500 ms 节流、任务池）；③ `cmdqueue.run_queue(Duration(frametime), gametime)`：gametime 逐 1 ms 增加，每毫秒按 `(duetime, category, serial)` 执行到期 `Command`：`GameLogicCommand` 先写同步流 `kRunQueue+duetime+id`；命令内部（如 `CmdAct`→`Bob::act`→`task.update`→`schedule_act` 再入队；`CmdBuildRoad`→`Player::build_road`→建路/旗→`Economy::check_merge`/`start_request_timer`；`CmdCallEconomyBalance`→`Economy::balance`）；④ `savehandler_.think(*this)` 检查自动保存/保存请求。系统间依赖：玩家命令在 AI 之前入队（但 AI 本帧通常看不到它们的执行结果，因为 `run_queue` 在其后）；经济平衡、AI 计划、生产、搬运都通过命令队列“下一帧/下一毫秒”互相看到结果；UI 线程的输入在 `do_think()`/事件回调里只 `send_player_*` 入待发队列，不直接改状态；`kObjects` 大锁确保渲染不会看到半帧。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新地形/资源/生物/不可动物**：在 `data/world/{terrains,resources,critters,immovables}/<name>/` 放 `init.lua`（调 `wl.Descriptions():new_terrain_type/new_resource_type/new_critter_type/new_immovable_type`）与 `register.lua`（`return { name = {} }`）及图片；无需改 C++（除非新机制/动画类型），由 `Descriptions` 扫描 `world` 目录按需加载（`description_manager.cc:74-130`；`lua_root.cc:823-860`）。
- **新建筑**：`data/tribes/buildings/<kind>/<tribe>/<building>/init.lua` 调对应的 `new_productionsite_type/new_militarysite_type/new_trainingsite_type/new_warehouse_type/new_market_type`（`lua_root.cc:848-890`），`register.lua` 登记；在 `units.lua` 的 `wares_order`/建筑列表声明（若是新货物/工人）；生产动作若需要新原语，在 `ProductionProgram`/`WorkerProgram` 添加解析与 `Action` 子类（`production_program.h:48-100`；`worker_program.h:105-140`）。
- **新货物/工人**：`data/tribes/wares/<name>/init.lua`（`new_ware_type`）或 `data/tribes/workers/<tribe>/<name>/init.lua`（`new_worker_type/new_carrier_type/new_ferry_type/new_soldier_type`），并在部落 `units.lua` 的 `wares_order`/worker 列表登记 `default_target_quantity/preciousness`（`data/tribes/initialization/barbarians/units.lua`）；`TribeDescr` 加载后自动进经济索引。
- **新脚本事件/新玩法**：优先用 Lua：场景 `scripting/init.lua`、协程 `run/sleep/wake_me`（`data/scripting/coroutine.lua`）、`wl.Game()` API（`src/scripting/lua_game.cc` 等）；新胜利条件放 `data/scripting/win_conditions/` 并注册到 `init.lua`（`game_settings.h:128`）；Mod 用 `addons/<name>/{addon,preload.lua,postload.lua,init.lua}` + `modify_unit`（`lua_root.cc:942+`）。
- **新命令/新 Player 操作**：在 `src/commands/` 增加 `cmd_xxx.{h,cc}`，继承 `PlayerCommand`（实现 `execute/serialize/read/write/id`），在 `queue_cmd_ids.h` 与 `PlayerCommand::deserialize` 注册；`Game::send_player_xxx` 构造并入队；UI 调 `send_player_xxx`；若影响状态且不在命令队列里则还需在 `SyncEntry` 加条目并写同步流。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以“工人从仓库被派去建楼/搬运”为例：经济侧 `Economy::balance()` 发现工地 `ConstructionSite` 的 `inputqueue` 有 open `Request`（对 `log` 等货物）→ `find_best_supply` 找到仓库/旗上的 `Supply` → `start_transfer` 调 `Supply::launch_ware`（从仓库取货创建/取出 `WareInstance`）或 `launch_worker`（取/造工人）并创建 `Transfer`，记录同步流 `kStartTransfer`；目标/中途旗上的货物由 `Flag::add_ware/call_carrier` → `Road::notify_ware` → `Carrier::notify_ware`（`taskRoad` 内 `find_pending_ware` 找到并 `start_task_transport`）搬运；另一条路线：工地对 `builder` 的 `Request` 由 `request_worker_callback` 在 `ConstructionSite::request_worker_callback`（`productionsite.cc:766` 附近的同类实现）把工人放入 `builder_`，工人被送到工地所在旗，调用 `worker.start_task_buildingwork` → 建筑 `get_building_work` 按程序安排 `start_task_fetchfromflag`（感知：旗上有无所需物资）→ `dropoff`/`consume` → 30 s `idle("work")` → 完成一步；若缺货，`ActConsume`/`get_building_work` 让工人 `idle(3000)` 循环等待。感知全部来自对建筑/旗/路状态的直接查询与信号（`"ware"`, `"road"`, `"fail"`），不是独立感知系统；决策是程序（建筑 `programs` / 工人 `programs`）驱动 + 经济匹配，而非每工人自主规划。AI（`DefaultAI`）在另一层：周期任务扫描地图缓存 `BuildableField`、经济观察者、军队观察者 → 规则评分决定建/拆/开停建筑、修路/拆路、攻击/外交/贸易，并通过 `game.send_player_*` 或直接调用 player 命令接口把意图变成 `PlayerCommand`（AI 命令同样进 `CmdQueue`、写同步流）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：所有 `MapObject` 由 `MapObjectManager`（`EditorGameBase::objects()`）按 `Serial` 数组/表持有，创建时分配递增 serial；地图节点 `Field` 保存 `immovable`（每节点一个）与 `bobs`（单链表头，`Bob::linknext_/linkpprev_` 双向链表）；`Map` 的 `fields_` 连续数组按 `MapIndex = y*width + x` 索引。索引/查找：坐标→`Field` 是 O(1) 下标；范围查询 `Map::find_fields/find_immovables/find_reachable_*` 用 `MapRegion/MapFringeRegion/MapHollowRegion` 迭代器按 `Area<FCoords>{center, radius}` 遍历节点或三角形，无空间哈希/四叉树；按类型查找 immovable 通过 functor 过滤（`FindImmovableType`、`FindImmovableAttackTarget` 等，`map.cc` 中 `find_immovables` 实现）；跨对象引用用 `OPtr<T>`（持 serial，解引用查 `objects().get_object`），裸指针仅用于有生命周期保证处。玩家侧另有 `Player::fields_` 视角数组（视野/所有权/军事影响缓存）与 `Player::building_statistics`（按建筑类型索引的 `BuildingStatsVector`，`player.h:531,647`）供 AI/UI 快速遍历。销毁：`MapObject::schedule_destroy()` → 入队 `CmdDestroyMapObject` → 执行时从所有者/节点链表摘除、`cleanup()`、在管理器中释放 serial 映射、触发 `removed` 信号；`Flag/Road/Building` 的 `cleanup` 还会同步经济成员、路线与消息关联。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
两层：(a) 地形格寻路 `Map::findpath`：A*，状态数组 `Pathfield[nr_fields]`（从 `PathfieldManager` 池分配，16 字节/项），`estim = calc_cost_lowerbound`，open 为 `CookiePriorityQueue`（decrease-key）；每节点 6 邻居，检查 `CheckStep::allowed`；最坏 O(F log F)（F=地图节点数），实际受 `persist` 上界剪枝，`persist=0` 才可能跑满全图；缓存：`Pathfield` 复用时 `cycle` 时间戳免清零，`Pathfields` 池化；`Map::findpath` 入口加 `MutexLock(kPathfinding)`，不是并行搜索。(b) 经济旗图寻路 `Router`：A* on `RoutingNode`（即 Flag，外加港口通过 `get_neighbours` 接入），节点数 = 旗数（远小于 F）；状态内嵌节点 `mpf_*` 字段，`mpf_cycle` 时间戳 + cookie 免分配/免清零；`find_route` O(log V + E 展开)，`find_nearest` 多源；没有显式缓存“两旗间路线”，每次重新算（只有 `Transfer` 持有已算好的 `Route` 直到完成/被 `check_imports` 替换）。(c) 空间查询：`find_immovables/find_fields/find_reachable_fields/find_immovables_nearby`、AI 的 `update_buildable_field` 以半径迭代 `Area<FCoords>`，复杂度 O(πr²) 节点数；缓存：AI 把每个可建地结果存 `BuildableField` 缓存 5 s/事件驱动重算；渲染用视口 `FieldsToDraw` 只收集可见节点。没有 R-tree/空间哈希；范围小（工作区半径多为 2–20）所以线性扫描可接受。

**(7) 世界如何生成、随机性/种子如何管理？**
随机地图（编辑器 `MapGenerator`）：`UniqueRandomMapInfo`（含 `mapNumber` 等）→ `RNG rng; rng.seed(map_number)` 独立于游戏 RNG → `generate_random_value_map` 中点位移 + 直方图均衡生成 elevation 与多张随机场（land/wasteland/资源/造物权重）→ `make_node_elevation` 映射到世界主题高度阈值 → 逐三角形 `figure_out_terrain` + `generate_resources` + `generate_bobs` → `recalc_whole_map` → 玩家起点选择（`src/editor/map_generator.cc:591-845`）。游戏内随机性只有 `Game::rng_`：`logic_rand()`/`logic_rand_seed()` 全部写同步流（`game.cc:1027-1032`；`game.h:258-262`）；种子由 `game.logic_rand_seed(random_seed)` 在创建游戏时设（`wlapplication.cc` 的 `run_direct` 等），存档/回放通过 `RNG::write_state/read_state` 保存内部状态（`replay.cc:103,231`）而不只是种子；`RNG::static_rand` 仅用于与模拟结果无关的抖动/AI 间隔（`defaultai.cc:552`）与随机地图生成之外的 UI 随机（如随机命名）。场景/地图脚本自己的随机需走 `wl.Game():random`（实现应写同步流）。测试/回归依赖固定 seed 与 `--nonrandom` 目录；回放以初始存档+RNG 状态+命令日志重放。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：地图几何（`binary/heights, ter, resource, port_spaces`、`elemental`、`player_position`）、所有权/视野（`node_ownership`、`view`）、地图对象（`flag, road, waterway, building, mapobjects` 及各自 `*data`：旗货物/请求/经济归属、道路搬运工/钱包、建筑输入队列/设置/进度/工人/生产栈、Bob 任务栈与路线、Battle、ShipFleet 等，由各对象 `save/load` 或 `Map*dataPacket` 负责）、玩家（`player_info`：部落/颜色/队伍/外交/允许建筑与工人/目标库存/统计/消息）、经济（`player_economies`：`Economy` 序列号、目标库存、区中心、成员关系；`EconomyDataPacket` 重编号）、贸易（`player_trades`）、AI 持久状态（`player_ai`：`AiPersistentState` 基因组、剩余基础建筑、计划等）、命令队列（`cmd_queue`：所有 pending `Command` 的 duetime + 序列化）、Lua（`scripting/globals.dump` + 场景脚本 + 协程 `CmdLuaCoroutine` 包）、交互状态（`interactive_player`：选中/窗口/建造模式等）。一致性机制：保存时 `kObjects+kLua` 锁阻止逻辑线程修改；对象引用从指针重映射为存档内文件序号；读档两阶段（先空对象/指针占位再 `load_pointers`）；`MapSaver`/`GameSaver` 的固定 packet 顺序；读档后 `map_packet.read_complete()`、重建消息/对象信号、`postload`；版本迁移靠每 packet 的 `u16 version` 分支或兼容读/`UnhandledVersionError`；没有集中式存档迁移脚本。已知问题：读档时 Lua `globals.dump` 版本不兼容直接报错，损坏存档可能触发 SIGABRT（临时捕获转异常）；存档内 `enabled_addons` 记录名+版本，版本不符只警告。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
作者注释与代码显示的主要瓶颈/对策：
- 命令调度：旧全局 `priority_queue` 是大游戏瓶颈 → 改 65536 桶时间轮；`unordered_map` 膨胀 → 固定 vector（`cmd_queue.h:30-46`）。
- 经济平衡/寻路频繁：`find_best_supply` 两段筛选 + 只用直线距离预筛 + 单/多源 A* + 复用缓冲与旗去重；`RouteAStar` 内嵌状态 + cycle + cookie 免分配；`PathfieldManager` 池化 + `cycle`；`Economy` 200 ms 定时器合并重复请求（`request_timerid_`）；`check_imports` 限制替换频率（每 request 每轮最多一次，阈值 12 步/10800 代价）；经济分裂延迟到 balance 时批量做（`economy.h:73-82`）。
- AI：500 ms 节流 + `kMaxJobs=4` + 每轮只抽查 5 个建筑/矿、1/30 条路 + `sqrt(delay/400)` 追赶 + `auto_speed` 自动降速；但 `update_buildable_field` 全量重算仍是已知待改热点（`defaultai.h:61-70`）。
- 渲染：`RenderQueue` 按 program/不透明/z 排序批处理 + atlas（注释称可减少一个数量级 GL 调用，`render_queue.h:46-61`）；小地图增量行绘制；`kMaxZoom=4` 限制范围。
- 并发：粗粒度帧锁把跨线程同步点降到每帧一次；UI 等锁时执行 `stay_responsive` 保持响应（`panel.cc:342-350`、`multithreading.cc:365-379`）。
- 日志/保存：1 s 等锁 WARNING；存档失败回滚备份；同步流 32 段环形缓冲避免无限写盘。
**证据限制**：以上来自注释与结构，没有实测 profile；`TODO` 显示的真实未解热点包括 AI 全区域重算、`kObjects` 过宽锁、`RenderQueue` z 层未统一等。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **纯脚本层（最小侵入）**：地图/场景 `scripting/init.lua` 中用 `wl.Game()` 的 Lua API（`src/scripting/lua_game.cc`、`lua_map.cc`）定时/事件驱动地改地形、放置/销毁对象、生成单位、改玩家资源/目标库存、发消息、控胜利条件；协程 `run/sleep/wake_me` 提供延时剧本（`data/scripting/coroutine.lua`）；可作为 Mod 的 `kScript` add-on（`game.cc:707-716` 自动执行 `addons/<name>/init.lua`）或 `kUI`/`kUIPlugin` 面板。
- **数据层**：新增建筑/工人/货物/地形/资源/生物/不可动物只需 `data/` 下 `init.lua`+`register.lua`（§15(3)），用 `aihints` 让 AI 认识它；Mod 可用 `preload.lua/postload.lua` + `modify_unit()` 改动现有描述而不复制文件（`lua_root.cc:942+`）。
- **C++ 逻辑层**：新天气/灾害/神迹若涉及模拟状态，最小路径是新增 `PlayerCommand`（玩家/上帝操作）与/或 `GameLogicCommand`（定时/周期），在 `CmdQueue` 上执行以保证确定性与存档/回放/网络兼容；新系统状态挂在 `Game`/`Player`/`Map` 上并加入对应 `Game*Packet`/`Map*Packet` 的 `write/read`；若需定时循环，仿照 `CmdCallEconomyBalance` 自续约（`economy.cc:723-736`；`cmd_call_economy_balance.cc`）；若产生跨端可能不一致的批量修改，记得在 `SyncEntry` 增加条目并写同步流（`game.h:70-107`）。
- **AI 感知/响应新玩法**：在 `BuildingHints`/`ware` 定义里添加提示字段（`ai_hints.h:35-104`），在 `DefaultAI` 的 `taskPool` 增加任务或在现有 `update_buildable_field/check_production` 中读新状态；保持“周期+抽查”以不破坏性能。
- **UI 层**：新增 `Panel` 窗口/工具，通过 `X` 与 `InteractiveBase` 的 `field_clicked`/`track_selection` 信号取输入，用 `send_player_*` 或 Lua 驱动模拟；渲染需增加 overlay 时在 `MapView`/`InfoToDraw`/`game_renderer` 加一个绘制层。
- **不推荐的侵入点**：直接在线程外修改 `Map`/`Player`/`Flags`/经济成员、绕过 `CmdQueue` 的定时器、绕过 `PlayerCommand` 的网络同步、在 Lua 中持有/改 C++ 对象引用后持久化；这些都会破坏确定性、存档一致性与 `kObjects` 锁假设（§12）。

