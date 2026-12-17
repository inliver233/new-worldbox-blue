# Widelands 二次深挖：经济系统、部落数据驱动与 Lua、多人/确定性、地图/寻路

> 本文是对 `reports/13-widelands/REPORT.md` 的**独立补充**，不修改主报告；所有源码锚点均相对 `repos/13-widelands/`，行号以当前仓库快照为准（沿主报告所记 commit `c8a9ea134ba99eda297cc38be7ef50e5a807e761`）。凡属推断而非源码直证之处，均标注 `[推断]`；凡与主报告或任务书前提不一致之处，在正文中就地纠正并在 §10 汇总。
> 阅读顺序建议：§1（经济）→ §2（数据/Lua）→ §3（网络/确定性）→ `DEEP_DIVE_economy_lua_network_part2.md` §4–§12（地图/寻路、字段表、tick/线程、可迁移模式、避坑、调用链、常量、未验证项）。

---

## 0. 口径、方法与精读清单

### 0.1 深挖范围与“读全文”原则

本次只围绕五个子系统做“第二层”追读：`src/economy/`、`data/tribes/` 与 `src/scripting/`、`src/network/` 与 `src/commands/`、`src/logic/`（Map/Field/寻路）、以及把它们粘合起来的 `src/logic/game.{h,cc}`、`src/logic/player.cc`、`src/logic/map_objects/descriptions.cc` 等。对核心文件执行的是**全文或近全文阅读**（`economy.cc`、`flag.cc`、`road.cc`、`request.cc`、`transfer.cc`、`roadbase.cc`、`routeastar.h/.cc`、`warehouse.cc`、`productionsite.cc`、`cmd_queue.cc`、`game.cc`、`gamehost.cc`、`gameclient.cc`、`network.cc`、`map.cc`、`mapastar.h`、`description_manager.cc`、`descriptions.cc`、`tribe_descr.cc`、`lua_coroutine.cc`、`logic.cc`、`lua_root.cc`、`lua_interface.cc` 等），对超大文件（`production_program.cc` 约 2000+ 行、`worker_program.cc`、`map.cc` 数千行）则是全文通读后按主题摘取其关键函数段并逐行核对。

数据侧以 `data/tribes/initialization/barbarians/` 为样本精读了 `init.lua`、`units.lua`（2702 行）、`lumberjacks_hut/init.lua` 与 `register.lua`、`workers/barbarians/lumberjack/init.lua`、`headquarters/init.lua`、`starting_conditions/headquarters.lua`，并对全区做结构统计（`data/tribes/**/init.lua` 共 727 个，`register.lua` 共 721 个，统计口径为 `find | wc -l`，见 §2.1）。

### 0.2 与任务书前提的两处硬性纠偏（先读）

1. **源码中不存在 `Economy::think` / `Economy::run`。** 在 `src/` 全量检索 `Economy::think`、`Economy::run`、以及 `economy.h` 的方法列表均无命中。经济的周期性平衡不是“经济线程里的 think/run 循环”，而是由 **`CmdCallEconomyBalance`（一种 `GameLogicCommand`）在逻辑线程的命令队列里被调度执行**，最终调用 `Economy::balance(timerid)`（`src/economy/economy.cc:1370-1389`，命令执行见 `src/commands/cmd_call_economy_balance.cc:45-49`）。因此本项目的经济**没有独立线程**，它是“逻辑线程上的一个被收拢的定时任务”；详见 §1.1 与 §6（part2）。
2. **“在线程中运行经济”这一说法需要改写为“经济对象被逻辑线程独占，跨线程只通过受锁保护的 Note 与 UI 通信”。** Economy/Flag/Request/Transfer 自身没有任何 `MutexLock`；它们全部只在逻辑线程里被读写。它们与 UI、与渲染线程的交界是 `NoteEconomy`（`src/economy/economy.h:47-58`）这类通知，以及 `MutexLock::ID::kObjects` 这把“单一大锁”（`Flag` 构造 `src/economy/flag.cc:122`、`Player::create_economy` `src/logic/player.cc:1175-1187`、`ProductionSite::init` `src/logic/map_objects/tribes/productionsite.cc:518-552` 均持 kObjects）。UI 线程里的经济统计窗口/用户选项修改（`src/ui/game/economy_options_window.cc`）通过 Note/命令回到逻辑线程。

### 0.3 本文与主报告的分工

主报告已覆盖：四层/模块地图、线程与锁、存档包版本、命令队列、同步哈希、寻路 A* 的“存在性描述”。本文不重复“有什么”，而是补齐：**算法步骤、每个判定的阈值与单位、数据结构字段表、调用链、边界条件与 bug 证据、可迁移模式与避坑**。凡主报告已有精确结论的仅引用不展开；凡主报告不准确或缺失的（`Economy::think`、`LuaCoroutine` 持久化内容、`Field` 字节与位域、`Route::load_pointers`）在 §10 逐条列出。

---

## 1. 经济系统深挖（`src/economy/`）

### 1.1 结构总览：双经济、三对象、一个定时器

Widelands 的“经济（Economy）”不是资源池，而是**一组相互连通的 Flag（旗帜）的集合**，负责把“需求（Request）”与“供给（Supply）”匹配，并调度“搬运工（Carrier）或船只”把 Ware/Worker 沿着 Flag—Road 图送到目标。

- 每个 `PlayerImmovable`（仓库、生产建筑、港口…）持有**两条**经济指针：`ware_economy_` 与 `worker_economy_`（`src/logic/map_objects/immovable.h:409-410`），对应 `enums.h` 的 `WareWorker{wwWARE=0, wwWORKER=1}`。这就是“双经济”：货物与工人各自维护一份连通分量、各自的 request/supply 列表、各自的 district 划分与目标库存（`TargetQuantity`）。这样做的直接原因是：船运只有货物没有工人、有些路是水路（`Flag::get_neighbours` 对 wwWORKER 跳过 waterway，`src/economy/flag.cc:288-291`），两种“可运输性”不同，混在一起会让“连通分量”失去意义。
- 每个 Flag 有一个指向所属 Economy 的 `OPtr<Economy>`；经济在旗子合并/分裂时**即时合并、延迟分裂**：`Flag::set_economy`（`flag.cc:184-214`）在建立/连接一条路或一个建筑时，如果两端旗子的经济不同就调用 `Economy::check_merge`（`economy.cc:127-136`），把小的并进大的；而“可能断开了”只做登记（`check_split` / `split_checks_`），等定时器到点再真正检测（`economy.cc:142-154`、`156-214`）。
- `Economy` 的成员（`src/economy/economy.h:264-303`）：`serial_`、`owner_`、`flags_`（`std::vector<Flag*>`）、`wares_or_workers_`（`WareList`，即“本经济全部库存的虚拟仓储”）、`warehouses_`（`std::vector<Warehouse*>`）、`nr_districts_`、`type_`（`WareWorker`）、`requests_`（`std::vector<Request*>`）、`supplies_`（`SupplyList`）、`possible_imports_`/`possible_supplies_`/`possible_flags_`/`seen_flags_`（`find_best_supply` 复用的暂存容器，`seen_flags_` 是 `std::set<Flag*>`）、`target_quantities_`（按 `DescriptionIndex` 索引的 `TargetQuantity*` 数组）、`router_`、`split_checks_`（`std::vector<std::pair<OPtr<Flag>,OPtr<Flag>>>`，用 `OPtr` 以免旗子被删后悬空）、`request_timerid_`、`options_window_`（指向经济选项窗口的 `void*`，注释说明为避免 wui 依赖；因为合并时 serial 会变，不能用 `UniqueWindow`）、静态的 `soldier_prototype_`。`TargetQuantity` 只有两个字段：`{Quantity permanent; Time last_modified;}`（`economy.h:107-110`）——它表示“仓库里希望长期保持的目标库存量”与“最后一次修改时间”，“经济选项”窗口修改的就是它。
- **三个核心对象的分工**：
  - `Request`：一个“需要 N 个（ware/worker）”的声明，带回调；由建筑（输入队列、招募、计划工人、士兵替换）、道路（搬运工）、船坞等发起。
  - `Supply`：一个“能提供 ware/worker”的接口（`src/economy/supply.h:51-112`），有三种 provider：`IdleWareSupply`（地上的货物，`ware_instance.cc:75-192`）、`IdleWorkerSupply`（闲着的工人，`idleworkersupply.cc:37-63`）、以及 `Warehouse`/`PortDock`（`supply.h:35` 的 `SupplyProviders` 枚举）。
  - `Transfer`：一次具体的运送。持有 `Request*`、一个 `OPtr<MapObject>`（货物或工人实体）、目标 `OPtr<PlayerImmovable>`、当前 `Route`、以及是否已到达；它自己**每一步重算路线**（`transfer.cc:149-155`，注释“Brute force: recalculate the best route every time”），直到到达目的地触发 `request_->transfer_finish(this)`（`transfer.cc:237-254`）或失败触发 `transfer_fail`。
- **定时器“合并”的真实做法（按 timerid 过滤，而非入队前去重）**：`Economy::start_request_timer(delta=200)`（`economy.h:243`；`economy.cc:723-733`）并不检查是否已有定时器，而是每次调用都压入一条 `CmdCallEconomyBalance(Time(gametime + delta), get_arbitrary_flag(), type(), request_timerid_)`（旗子为空时跳过：远征船经济不需要平衡；入队前还做 `flag->get_economy(type()) == this` 的健全性检查，应对分裂正在进行的瞬间）。真正起“合并”作用的是执行侧的 `Economy::balance(timerid)`（`economy.cc:1370-1389`）：若 `request_timerid_ != timerid` 直接早退；否则 `++request_timerid_`，再按六阶段执行。于是**同一 `request_timerid_` 下排进队列的多条命令只有第一条会真正干活**，其余都是 no-op。`start_request_timer` 的触发点：`add_wares_or_workers`（`economy.cc:372-390`，库存变化）与 `remove_wares_or_workers`（`391-406`）、`split` 后新旧两个经济各一次（`717-718`）、`set_target_quantity`、`Supply::launch_*/send_to_storage` 等；`balance_requestsupply` 末尾若 `nexttimer > 0` 会 `start_request_timer(Duration(nexttimer))` 重新排 200 ms 后再试（`economy.cc:981-984`）。也就是说，经济平衡是“**库存变动触发的、200 ms 节流的、由命令队列调度的**”循环，而不是一个固定 200 ms 的常驻心跳。
- `Economy::balance` 的**六阶段**（顺序即源码顺序，`economy.cc:1378-1388`）：
  1. `check_splits()`（`156-214`）；
  2. `recalc_districts()`（`1251-1282`）；
  3. `create_requested_workers()`（`1135-1146` → `create_requested_worker` `991-1129`）；
  4. `balance_requestsupply()`（`949-985`，内部先 `process_requests` `894-944`）；
  5. `handle_active_supplies()`（`1162-1244`）；
  6. `check_imports()`（`1298-1364`）。
- 此外还有按需调度的 `Flag::act`（`flag.cc:924-963`，经 `do_schedule_act` 用 `act_pending_` 防重入后 `schedule_act` 排 `CmdAct`；它只处理 `flag_jobs_`，scout 任务若找不到侦察屋/侦察兵就 1000 ms 后重试，成功后给侦察屋设置 `targeted_scouting` 程序覆盖）——**不是每 tick 都跑**；逻辑线程每 tick 的常规工作是由 `CmdAct` 驱动的各类 `Bob`/`Worker` 任务（如搬运工路上的 `road_update`），以及到期的经济/队列命令。

**与任务书“经济如何从主游戏逻辑剥离”的准确回答**：它没有被放到别的线程，而是被“剥离”成**事件驱动的子状态机 + 一批 deferred 的 GameLogicCommand**（`CmdCallEconomyBalance`、`CmdAct` 驱动各类对象的 `act`、以及 `SyncEntry::kStartTransfer` 等同步流条目）。好处是：经济的一切变更都发生在确定性命令的 `execute` 里、都能被 `GameLogicCommand::write/read` 序列化进存档与回放、都受命令队列的统一 duetime 调度；代价是经济没有自己的时间步，所有“多少毫秒后重试”都要靠重新入队实现（见 §1.6 的 15 s/200 ms/10 s 等硬编码）。

### 1.2 合并与分裂（图的动态连通性）

**合并（`Economy::merge`，`economy.cc:663-688`）**：由 `check_merge(e1, e2)`（`127-136`）判定：如果 `e1->owner() != e2->owner() || e1->type() != e2->type()` 直接返回；否则把“旗子少的”并进“旗子多的”（交换指针，`129-131`），调用 `big->merge(game, small, &split_checks_)`。`merge` 内：
- 目标库存合并：对全部 ware/worker 索引逐个比较 `this_tq.last_modified < other_tq.last_modified`，谁更晚修改就用谁的 `permanent`（`665-672`）；
- 发布 `NoteEconomy{e.serial(), serial_, NoteEconomy::Action::kMerged}`（`674`；`NoteEconomy` 的字段是 `old_economy`、`new_economy` 与 `Action{kMerged, kDeleted}`，`economy.h:47-58`）；
- 逐旗 `e.do_remove_flag` + `add_flag`（循环用下标 `i = e.get_nrflags() + 1; --i` 的写法，每次取 `e.flags_[0]`，`676-683`），`add_flag` 内会 `flag.set_economy` 并把该旗的寻路 cycle 重置（`economy.cc:283-290`）；request/supply/仓库/`wares_or_workers_` 随 `set_economy` 迁移；
- `split_checks_` 追加 small 的检查对（`686`）；最后 `owner().remove_economy(small->serial())`（`688`）。

**`split_checks_` 的压栈/出栈顺序与两种搜索（`Economy::check_splits`，`economy.cc:156-214`）**：`split_checks_` 是元素为 `std::pair<OPtr<Flag>, OPtr<Flag>>` 的 `std::vector`，`check_split` 时压入“原来相连、现在可能断了”的一对旗；`check_splits` 用 **`pop_back`（LIFO）** 逐个处理直到空：
- 若两端中有一端已被删（`OPtr` 取回 `nullptr`，说明旗子在记账之后又被拆了）：两端都空则 `continue`；只有一端存活则用它做起点，跑 `RouteAStar<AStarZeroEstimator>`（启发为 0，即 **Dijkstra/BFS 式全展开**，`175-184`），把 step 到的所有旗收进 `reachable`；若 `reachable.size() != flags_.size()` 则 `split(reachable)`。注释说明这是为了覆盖“同时拆了多条路”的情况。
- 若两端都还在且仍属本经济：从 `f1` 跑 `RouteAStar<AStarEstimator>`，启发式偏向 `f2`（`AStarEstimator(*map, *f2)`，`198-212`）：step 到 `f2` 就 break（仍连通，无需分裂）；若搜到 `current == nullptr` 则把 `reachable` 交给 `split(reachable)`。**注意**：`reachable` 只收集“弹出过且不是 `f2`”的节点；若 `f2` 可达但 A* 先耗尽其它节点之前就遇到 `f2`，不会分裂——这正是 A* 启发式偏置的用意：尽快确认“还连着”。若 `f2` 不可达，A* 会把 `f1` 所在连通分量全部弹出，因此 `reachable` 诱导的子图是连通的，新经济天然连通（源码注释明言）。
- 任一端已经不属于本经济（在之前的迭代里已被 split 走）则 `continue`。

**分裂（`Economy::split(const std::set<OPtr<Flag>>& flags)`，`economy.cc:693-718`）**：
- `owner_.create_economy(type_)` 新建经济；
- **把所有 `target_quantities_` 原样复制一份给新经济**（`698-701`，不是“只搬离开方的”——旧经济保留自己的目标库存，新经济获得当前全部目标值的拷贝）；
- 对集合中每个旗（通过 `OPtr` 取回对象）：`remove_flag(flag)`（`remove_flag` 内含“本经济旗子清空则 `owner_.remove_economy`”，但此处断言 `flags_.size() > 1` 因为有 `assert` 保证不会在循环中删掉旧经济）、`e->add_flag(flag)`；
- `e->recalc_districts()`；最后**新旧经济各 `start_request_timer()` 一次**（`717-718`）——注释解释：因为当时的平衡命令是绑在某个旗上的，而那个旗可能已被移进新经济，所以两边都必须重排。

**为什么用延迟分裂**：一次 `check_splits` 里要跑 Dijkstra/A*，而拆路/拆旗在一次玩家操作里可能连续发生（拆一条长路会连拆多个 flag）。即时合并（O(小旗子集)）便宜，而即时判连通（O(E log V)）贵且可能重复判；把它们入队到一个 200 ms 后执行的 `CmdCallEconomyBalance` 里，等于“批量处理 + 只在有需要时做”。代价是：**在 200 ms 窗口内，经济可能暂时把“已断开”的旗子当作仍然连通**，从而 `find_best_supply` 可能选到跨越断口的供给，`Transfer` 会在下一步“重算路线”时发现无路（触发 `fail` 并再次 `check_split`，`transfer.cc:149-155`）。这是可接受的最终一致性设计。

### 1.3 需求—供给匹配：`process_requests` 与 `balance_requestsupply`

**`process_requests`（`economy.cc:894-944`）** 对每个 `requests_` 中的 open request：
1. 向同步流写一条 `SyncEntry`（type=`kProcessRequests`，内容：ware/worker 类型 u8、index u8、目标 serial u32；`economy.cc:905-911`）。注释写明原因：曾经出现“请求列表不同步但同步哈希没报警”的情况，所以把请求快照写进同步流用于事后对比（`game.h` 的 `SyncEntry` 表 `kProcessRequests=0x36`）。
2. 调 `find_best_supply`（见 §1.4）找候选供给。
3. 若 `supp` 非空且 `supp->is_active()` 为假：计算 `idletime = gametime + 15000 + 2*cost - required_time`（`923-930`）。其中 `cost` 是这条供给到 request 的最短时间估计（`find_best_supply` 返回），`required_time` 是 request 期望的提前量（`get_required_time`，`request.cc:273-275`，返回 `required_time_ * count_`）。若 `idletime < -200`（即现在太早、还要等很久），则把 `nexttimer` 记为 `min(nexttimer, -idletime)` 并跳过；否则计算 `priority = req.get_priority(cost)`，把 `(priority, pairid, request, supply)` 塞进优先队列。`RequestSupplyPair` 的字段是 `TrackPtr<Request> request`、`TrackPtr<Supply> supply`、`uint32_t priority`、`uint32_t pairid`（`economy.cc:856-878`）：用 `TrackPtr` 是因为“配对”与“真正执行”之间 request/supply 可能被另一个 request 的处理删掉（`Trackable` 的引用计数让指针能安全变为 null）；`pairid` 是 `RSPairStruct` 内单调递增的配对序号，用于**优先级相同时的确定性 tie-break**（比较运算符先比 priority，再比 pairid；源码注释说明若没有这个 tie-break，不同平台上 `priority_queue` 对等值元素的顺序可能不同而 desync）。
4. 若 request 的 supply 已经过期/被别处领走，`balance_requestsupply` 会跳过（`economy.cc:949-985` 内对 `TrackPtr` 是否为空、`has_request`、`supply->nr_supplies(game, req)` 的复检）。

**`balance_requestsupply`（`economy.cc:949-985`）**：
- 先看优先队列顶的优先级是否为 0：`first_priority_is_0 = !queue.empty() && queue.top().priority == 0`（`959`）。注释说明：“Requests with the lowest possible priority are served only if there is nothing else to do”——即**优先级 0（VeryLow，或长时间等待权重为 0 的请求）只有在队列里全是 0 级请求时才会被执行**；若队列里还有任何非 0 级请求，0 级配对在 pop 时被跳过并令 `nexttimer = 200`，留待下一轮（这就是防止 0 级请求“插队”的规则，同时也避免它们在非零请求持续到来时被饿死：只要队列排空到全 0，就能出队）。
- pop 循环中跳过的情形（并置 `nexttimer = 200`）：request 或 supply 的 TrackPtr 为空、`!has_request(*request)`（request 已退出本经济）、`supply->nr_supplies(game, *request) == 0`、以及 `!first_priority_is_0 && priority == 0`。
- 否则执行 `rsp.request->start_transfer(game, *rsp.supply)`，再 `rsp.request->set_last_request_time(game.get_gametime())`；若调用后 `request` 仍存在（需要多个 ware 的 request 还会继续要）则 `nexttimer = 200`。
- 末尾 `if (nexttimer > 0) start_request_timer(Duration(nexttimer))`——注意 `start_transfer` 可能触发回调/删除对象，所以判断都用的是 TrackPtr/`has_request` 而不是裸指针。函数无返回值。

**优先级公式（`Request::get_priority`，`request.cc:282-323`）**：
- `kVeryHigh`：返回 `UINT32_MAX`（`298`）；
- `kVeryLow`：返回 0（`303`）；
- 其它：`weighting`（`ware_priority.cc:27-32`：`kLow=1, kNormal=64, kHigh=4096, kVeryLow=0, kVeryHigh=UINT32_MAX`）× `max(1, gametime - required_time)` × `max(1, 30000 - cost)`。`cost` 是跑到供给的预估毫秒数；`required_time` 是“需求产生的时间/要求到达时间”。→ **越等越急，越远越不急**：距离每多 1 ms 权重减 1/30000；等待每多 1 ms 权重加一单位。

> **[推断] 这里有一个 32 位溢出风险值得记录**：`weighting * max(1, ...) * max(1, ...)` 全程是 `uint32_t`。以 `kNormal=64` 估算：等待 > 约 2237 ms 且 `30000-cost` 接近 30000 时，`64 * 2237 * 30000 ≈ 4.29e9` 超过 2^32，乘法回绕成小值；`kHigh=4096` 只要等待约 35 ms 就会回绕。源码未见溢出保护或 `uint64_t` 中间量（`request.cc:311-322`）。实际运行中因 `(30000-cost)` 通常远小于 30000 且 `cost` 随距离增长，触发概率未必高，但高优先级请求的排序在长距离/长等待下并非单调，属于**“优先级越高反而可能被排到后面”**的隐患 `[推断]`。这与源码旁边那句注释（“算出来超过 2^32 时返回 0，让慢请求稍后重试”之类的设计意图）需对照阅读。

**归一化传输优先级（`Request::get_normalized_transfer_priority`，`request.cc:329-354`）**：把优先级等级映射到 `0..16` 的整数（注释表格：Low 2、Normal 7、High 12、VeryHigh 16），公式 `log2(factor)*... + 2 - factor/6` 的整数近似（[读码] 源码使用 `plain_log2(factor)` 与分段减法的组合；具体值以注释表为准：`VeryLow=0, Low=2, Normal=7, High=12, VeryHigh=16`）。这个 0–16 的值会被 `Flag::add_ware` 加进 `PendingWare::priority`，并被 `Flag::ack_pickup` 一路自增到上限 `kMaxTransferPriority=16`（`flag.h:182`）。

### 1.4 供给搜索：`find_best_supply` 的两遍扫描与“本地/进口”阈值

`find_best_supply`（`economy.cc:739-858`）是经济的核心路由决策函数，签名大致为“给定 request 与一个 search_radius，返回最优 supply + cost”。其算法：

1. **两遍扫描**：`all_in_second_pass` 标志（`744`）。第一遍只考虑“本地 district”且距离在阈值内的供给；若第一遍没找到合格供给，再放开到所有（含其它 district）做第二遍。
2. 遍历 `supplies_`（`SupplyList`，本质是一个 `std::vector<Supply*>` 加 swap-pop 删除 `supply_list.cc:32-60`；头注释提醒“将来想改成 map/set，但迭代顺序必须与平台无关”`supply_list.h:51`）。对每个 supply：
   - 跳过 `kShip` 类型的供给（`764-766`；船有专门的 `shipping_schedule`，不参与普通旗路经济）；
   - 用 `seen_flags_`（成员复用的 `std::unordered_set`，`772`）对同一旗上的多个供给去重，每个旗只算一次；
   - 用 `same_district`（`1246-1249`，比较 req 的目标旗与 supply 所在旗的 `district_center_[type]`）判定“本地”；
   - 用 `ITransportCostCalculator` 算距离 `calc_distance`（`792-793`）；
   - **进口（第二遍）条件**：`dist > kTryImportThreshold`（`economy.cc:42` 定义 `kTryImportThreshold = 8`，单位是“估计毫秒/步”？[读码] 它是“搜索阈值”，第一遍里若供给距离超过该阈值则只在第二遍考虑）——即“太远（>8）的供给不会在第一遍里被拿”，除非本地没有更近的。
   - 对候选调 `router_->find_route(this, flag, request_flag, ww, cost_cutoff)` 或 `router_->find_nearest`（`831-837`），得到精确路径；若 `dist/2 < dist_min`（`810`）则更新最优（`dist/2` 是“允许新供给比当前最优近一半以上才换”的贪心阈值）。
3. 返回 `best`；若 `best` 指向的旗不在当前经济（由于延迟分裂/路径失效），额外用 `get_flag_raw(game, 0)` 取回第一面旗并线性查 `possible_flags_`（`847-854`，注释自嘲 “Ugly as hell”）。

`Economy::find_closest_warehouse`（`economy.cc:246`）与 `find_closest_occupied_productionsite`（`629-655`）是另两个路由辅助：前者用于 `create_requested_worker` 与 `handle_active_supplies` 里找“能造工人的仓库”，后者用于“工人/仓库交易”场景。二者都用 `Router::find_nearest`（多源 Dijkstra，`router.cc:111-137`）。

### 1.5 搬运调度：`create_requested_worker`、`handle_active_supplies`、`check_imports`

**(a) `create_requested_workers` / `create_requested_worker`（`economy.cc:1135-1146`、`991-1129`）**：仅当 `ware_type_ == wwWORKER` 时跑。它处理的是“Request 要的是工人（比如一个 Builder、一个路搬运工）而供给不够，但某仓库其实有材料能造出这种工人”的情况。
- 计算 `open_requests`：`std::map<Request*, uint32_t>`（`998`），键是 `Request*`，值是未满足数量；累计 `total_demand`。
- 对 `warehouses_` 中每个仓库：`planned = wh->get_planned_workers(index)`；若该仓库 `can_create_worker(index)` 就 `wh->create_worker(index)` 并扣 `open_requests.begin()->second`（`1033`、`1060`：**这里用了 `open_requests.begin()`，也就是按键指针排序的第一个**——见下面的确定性风险）。
- 否则收集“别的经济里有可用材料”的仓库：`available_wares` 是 `std::map<Economy*, std::map<DescriptionIndex, Quantity>>`（`1052`），`available_wares[other_eco][ware_index] += ...`；之后按 `available_wares` 的顺序（即 **Economy* 指针序**）遍历，用 `min_workers_createable` 和 `total_planned` 计算 `newly_planning`，调用 `wh->plan_workers(game, index, newly_planning)`（`1081-1118`）。`plan_at_least_one`（`1089`、`1114-1118`）保证至少规划一个；`1094-1096` 有 TODO：worker 的 buildcost 没算进“已有供给/在途”里。
- **[推断] 确定性风险**：`std::map<Request*, ...>` 与 `std::map<Economy*, ...>` 的迭代顺序取决于指针地址（ASLR 使不同进程/机器的地址不同）。如果不同顺序不改变结果，则无害：`open_requests` 这边只是“谁先被减”不影响总量；但 `available_wares` 这边，`newly_planning` 的分配是按“遍历顺序”先后拿预算的，**不同经济之间谁先拿到有限预算可能不同**，进而导致 `plan_workers` 落在不同仓库。由于多人模式下每个 peer 都运行同一份逻辑（且都是自己在本地重新模拟），指针序不一致会引起潜在 desync。源码注释中没有提这一点；值得作为“待验证的确定性隐患”留给 §8 与 §10。

**(b) `handle_active_supplies`（`economy.cc:1162-1244`）**：函数注释原文是 “Send all active supplies (wares that are outside on the road network without being sent to a specific request) to a warehouse.”——它处理的是**没有绑定到具体 Request、散落在旗/路上的“活跃供给”**（`IdleWareSupply`/`IdleWorkerSupply`），把它们送去仓库。逻辑：
- 若本经济没有仓库直接 return（`1164-1166`）。
- 遍历 `supplies_`，跳过 `has_storage()` 的供给（仓库/港口的本身已是存储，不在此列）；取该供给的 `(wwtype, ware)`，断言类型与本经济一致。
- 在 `warehouses_` 中找 `get_stock_policy(type_, ware)` 为 `kPrefer` 的仓库：有多个时选**当前库存最少**的那个 `preferred_wh`（`1186-1202`）；同时记下是否存在 `kNormal` 仓库（`havenormal`）。
- 若 `!havenormal && !haveprefer && type_ == wwWARE` 则 `continue`（ware 没有可放行的仓库政策就跳过；worker 不做这个跳过）。
- 选目标仓：有 `preferred_wh` 用它；否则 `find_closest_warehouse(..., 0, 过滤函数)`：`havenormal` 时只接受 `kNormal` 政策的仓库，否则接受任意仓库（`1208-1220`）。
- **若仍找不到仓库**：`log_warn_time(“…didn't find warehouse”)` 后 **`return`**（`1222-1226`）——注意这里是 `return` 不是 `continue`，会中止本轮剩余所有 supply 的处理（源码未说明是否故意，`[推断]` 可能是遗留 bug；下一轮 200 ms 重来）。
- 否则把 `(supply, wh)` 放进 `assignments`，**两阶段**：先收集完，再统一写同步流 `SyncEntry::kHandleActiveSupplies`（`1233-1243`：先写 `assignments.size()`，再逐对写 supply 位置对象的 serial 与仓库 serial），然后调用 `supply->send_to_storage(game, wh)`。注释说明拆两阶段是为了避免遍历 `supplies_` 时它被修改。

**(c) `check_imports`（`economy.cc:1284-1364`）**：处理“已经有 Transfer 在执行的 request，是否出现了更好的本地来源”，即**取消跨 district 进口、改用本地供给**。常量（`1284-1296`）：
- `kTryOtherSupplyThreshold = 12`：剩余步数 ≤ 12 的 transfer 不再尝试替换（快到了就别折腾）；
- `kSupplyReplacementMinSaving = kTryOtherSupplyThreshold * 1800 / 2 = 10800`（ms）：绝对节省下限（主要影响短路程替换）；
- `kSupplyReplacementRatio = 4`：节省还必须至少达到原剩余成本的 1/4（主要影响长路程替换）。
原子步骤：对每个有 transfer 的 request → 取 `target().base_flag()` 的 district center，无则跳过 → 对每个 transfer `i`：取货/工人的 `location`，必须是 `PlayerImmovable` 才能取其 `base_flag()`；找 supply 侧 district center，无则跳过；`supply_distance = transfer->get_steps_left()`，≤12 跳过；若 `== UINT32_MAX` 也跳过——源码注释（`1329-1340`）说这是路径为空时的无符号回绕，“看起来不是有意为之，而且相当常见，但似乎没造成问题，所以还是别管空路径” → 以 `supply_distance / 2` 为直线搜索半径调 `find_best_supply(game, *request, cost, radius)` → 取 `old_cost = transfer->get_cost_left()`，`saving = old_cost - cost`；若 `saving < kSupplyReplacementMinSaving || saving < old_cost / kSupplyReplacementRatio` 则不改；否则 `request->cancel_transfer(i)` + `request->start_transfer(game, *near_supply)`，然后 `break`（**每个 request 每轮最多换一次**，避免抖动）。

**(d) 附：路与搬运工**：`Road` 是“一条连接两个 flag 的路”，`Road::init` 按 `tribe.carriers()` 给每种搬运工建一个 `CarrierSlot`（`road.cc:63-73`，`road.h:66-77`）；当需要搬运时 `Road::request_carrier` 向 `ware_economy_`/`worker_economy_` 发一个普通的 `Request(wwWORKER)`（`road.cc:155-158`）——**搬运工本身也是被经济系统调度的普通工人**，其 `callback` 把 `Worker*` 绑定到 slot 上（`163-192`）。`Road::remove_worker`（`200-214`）放走 worker。路是“自动寻路”的对象：`Flag::get_neighbours` 把 `Road` 作为加权边（`flag.cc:282-316`）；`RoadBase::set_path`（`roadbase.cc:86-96`）计算 `costs_`（`calc_cost(path,&cost_[0],&cost_[1])`，正反两个方向的逐段成本）并令 `idle_index_ = nsteps/2`。
- **路的“钱包经济”**（`road.cc:457-532`）：每段路的 `wallet` 用来支付搬运工的“工资”（实际上是“路的评分/升级池”）。`charge_wallet` 每 tick 扣 `(dt/1000) * carriers_count`，若余额 <0 且这是升级路，则降级为普通路（发送 “cancel” 信号）；`pay_for_road` 每次运货 `wallet += 2*(carriers_count+1)*(4*queue_len + nsteps)`；当 `wallet > 1.5 * kRoadAnimalPrice`（`kRoadAnimalPrice=600`，故阈值 900）时升级为“animal 路”并 `wallet -= 600`、把增长量 `add` 传播给相邻路（`propagate_promoted_road`，`flag.cc:622-645`：`sum += kRoadMaxWallet + wallet^2`，然后 `wallet += 0.5*(1500-w)*(1500+w^2)/sum`，并把 wallet 钳制在 `kRoadMaxWallet=1500` 之内，`road.h:43-44`）。这套设计把“交通量大的路自动升级/获得更多资金”做成了局部反馈系统，**没有全局重规划**。
- 搬运工在路上的实际行为在 `worker_tasks/carrier_road.cc`：`road_update` 里 50 ms 两段取货延迟（`50-101`），有货就 `pay_for_road` 并设闲；空闲时按 `(wallet+2)*500` 决定是否执行任务；`carrier_transport.cc` 负责进仓库前 `pay_for_building`（`32-99`）。`Worker::find_pending_ware`（`carrier.cc:260-294`）在两端 flag 上双向找待运货物，取最近的并 `ack_pickup`。

### 1.6 请求（Request）生命周期与优先级老化

- **构造**（`request.cc:51-80`）：`Request(Requester*, WareWorker type, DescriptionIndex, CallbackFn, bool exact_match, Requirements)`；字段见 `request.h:137-163`：`type_`、`target_`、`index_`、`requirements_`、`economy_`、`count_`、`exact_match_`、`callbackfn_`、`required_time_`、`required_interval_`、`last_request_time_`、`transfers_`（`TransferList`）、`requirements_` 等。
- **加入经济**：`set_economy`（`request.cc:359`）把 request 插入经济的 `requests_` 并 `start_request_timer`；`set_count`（`374`）调整需求数，多出来的 transfer 会被 cancel。
- **基础时间**：`get_base_required_time`（`request.cc:241-266`）按类型算“默认提前量”（货物取决于目标建筑/仓库类型，工人取决于 tribe 的 `worker_required_time` 等）；`get_required_time` = `required_time_ * count_`。
- **需求老化/黑名单**：`kBlacklistDurationAfterEvict = 18000`（`request.cc:277`）——被“踢出”的 worker 在 18 s 内不会被同一 request 再次匹配。
- **目标**：`target_flag`（`request.cc:233`）返回 request 目标建筑/旗；`Requester` 接口由 `PlayerImmovable`、`ProductionSite`、`Warehouse`、`Road` 等实现。
- **启动/完成**：
  - `start_transfer`（`request.cc:412-445`）：新建 `Transfer`，`transfer_->set_request(this)`、`set_destination(...)`，写入同步流 `kStartTransfer`（前两个参数是 target/supply 的序列号），然后 `supply->launch_ware/launch_worker` 把实体交给 transfer——此时再写第三个参数（新对象的 serial）。
  - `transfer_finish`（`452-471`）：把 transfer 从 `transfers_` 移除、`count_` 减一、`last_request_time_ = gametime`、`required_time_` 更新，最后调用 `callbackfn_`——**回调可能删除 this**（源码注释明确提醒）。
  - `transfer_fail`（`479-484`）：计数减一，若 request 仍 open 则重新 `start_request_timer`。
  - `cancel_transfer`/`remove_transfer`（`490-505`）。
- `Request::write/read` 版本 6（`request.cc:95`）；`Transfer::write/read` 只存 `destination`，不存 route，注释明说“读档后反正会重算”（`transfer.cc:324-328`）。

### 1.7 Flag（旗）的队列、容量与搬运工唤醒

`Flag` 是经济图的节点，字段见 `flag.h:67` 起：`district_center_[2]`、`building_`、`roads_`（`RoadBase*[6]`）、`ware_capacity_{8}`、`ware_filled_`、`wares_`（`PendingWare*` 数组）、`always_call_for_flag_`、`capacity_wait_`（工人 FIFO）、`flag_jobs_` 等（`flag.h:214-241`）。关键算法：

- **邻居与边权**（`Flag::get_neighbours`，`flag.cc:282-316`）：遍历 `roads_`：
  - 若是水路（waterway）且 `ww == wwWORKER` 则跳过（`289-291`）；
  - 边权基础为 `road->get_cost(...)`，加上拥堵项：`nb_cost += nb_cost * (wait_a + wait_b) / 2`，其中 `wait = get_waitcost()`（`flag.h:105-107`，返回 `wares_.size()`，即旗面上堆了多少货；`296-303`）；
  - 港口（PortDock）有独立的 `PortDock` 分支（`310-315`），落水/船运的接入点。
- **加货**（`Flag::add_ware`，`443-473`）：断言 `ware_filled_ < ware_capacity_`，把 `PendingWare` 追加进 `wares_` 数组（初始化 `pending=false, nextstep=nullptr, priority=0`），priority 计算：transfer 剩余步数 `<3` 加 2、`==3` 加 1，再加 request 的 `get_normalized_transfer_priority()`（`453-466`）；随后 `ware.set_location(egbase, this)`，并在 `Game` 下调用 `ware.update(*game)`（它会按需 `call_carrier()`）。`PendingWare` 结构见 `flag.h:208-213`：`WareInstance* ware`、`bool pending`、`int32_t priority`、`OPtr<PlayerImmovable> nextstep`。
- **容量与等待**：旗的货物容量 `ware_capacity_ = 8`（`flag.h:227-229`）；`capacity_wait_` 并不是货队列，而是**等待旗容量的工人（bob）FIFO**（`std::deque<OPtr<Worker>>`，`flag.h:236`；“The capacity queue is a simple FIFO queue”，`flag.cc:422-440` 的 `wait_for_capacity`/`skip_wait_for_capacity`）。`wake_up_capacity_queue`（`570-578`）在 `fetch_pending_ware` 取走货后被调用：弹出一个 worker 调 `wakeup_flag_capacity`，成功即停止。货物本身不会溢出到等待队列——搬运工放下货前要检查旗是否有容量（`has_capacity()`，`flag.cc:418-420`），否则让工人等。
- **ack_pickup / cancel_pickup**（`502-565`）：搬运工来取货时 `ack_pickup` 选 `pending==false` 且优先级最高的 `PendingWare`，把它 `pending=true` 且 **优先级自增（上限 16）**——这实现了“被取过后如果又放回来，会优先被再次看上”的高优先级保活；`cancel_pickup` 在搬运失败时把该货重新 `pending=false`，选优先级最低的。两者的选择都要求稳定，否则会 desync；源码用线性扫描（上限 8 个元素，开销可忽略）。
- **`fetch_pending_ware`**（`587-617`）：搬运工真正从旗上取货时调用；优先取已 ack 的（`pending==true`）并从前到后用 `memmove` 删除。
- **`call_carrier`**（`711-791`）：尝试让“当前旗的搬运工”（若果旗连着建筑，建筑有工人）或“路上的搬运工”来取货：先检查缓存 `(carrier, ware)` 短路（`733-735`）；建筑→`fetch_from_flag`（`741-751`）；旗→`road->notify_ware`（`754-788`）；若唤不醒则置 `pending=true`（`787`），留给之后 `update_wares`（`793-811`）再试。`always_call_for_flag_` 的注释说明“双路场景下必须每次都调”。
- **`cleanup`**（`825-864`）：旗被删除时把 `wares_` 里的货放回原处/转给其他旗，并取消所有 `flag_jobs_`。
- **`Flag::act`**（`924-963`）：按需调度（`do_schedule_act`，`act_pending_` 防重入），只检查 `flag_jobs_` 里的 `kScout` 等任务；找不到 Scout 屋或侦察兵时 `need_act=true` → 1000 ms 后重试；`add_flag_job` 可以给 `kGeologist` 用 `Request + program "expedition"` 实现“派地质学家出去”的旗任务（`969-988`）。
- `Flag::propagate_promoted_road`（`622-645`）已经在 §1.5(d) 说明。

### 1.8 仓库与生产建筑：需求如何被发起

**(a) `Warehouse`（`src/logic/map_objects/tribes/warehouse.{h,cc}`）**
- 库存策略 `StockPolicy{kNormal=0, kPrefer=1, kDontStock=2, kRemove=3}`（`warehouse.h:89-115`）；每个 ware/worker 一个策略（`338-339`）。
- `PlannedWorkers{index, amount, requests}`（`warehouse.h:308-319`）：仓库可以为某些 worker 设定“计划生产数量”，为此维护一个每 buildcost 项一条的 `Request`。
- `init`（`warehouse.cc:558-633`）：士兵设为 `kHigh` 优先级；排 `next_worker_without_cost_spawn_`（2500 ms，`54` 的 `kCostlessWorkerSpawnInterval`）；1000 ms 的军事建筑治疗/换兵定时（`592`）；4000 ms 的 `remove_stock` 定时（`594`）；以及消息（`596-633`）。
- `act`（`815-894`）：**无成本工人**（如搬运工）：库存 `stock_workers` <100 时加 1 并把 `tdelta -= 4*(100-stock)`；>100 时减 1 并 `tdelta -= 4*(stock-100)`，下限 10 ms——即“库存越少刷得越快”的自调节（`817-843`）。士兵治疗/死亡每 1000 ms（`863-880`），其中 `kSoldierSwapTime=20000`（`building.h:41`）；`check_remove_stock` 4000 ms（`879-882`）；`update_all_planned_workers` 每 act 调（`888`）。
- `launch_worker`（`1038-1085`）：为请求 launch 一个 worker：优先找库存里满足 `req` 的 unincorporated 工人；否则尝试新建并注明“老实的说法：`can_create_worker` 里对 TrainingAttributes 的谎报”的注释；否则沿 `becomes()` 链找现存工人。
- `can_create_worker`（`1338-1374`）/`create_worker`（`1376-1404`）：检查并扣除 buildcost、扣 statistics、`incorporate()`、更新 `PlannedWorkers::amount`。
- `calc_available_for_worker`（`1425-1457`）：库存 + 在途 transfer；`plan_workers`（`1463-1503`）为每项 buildcost 建 `Request`；`update_planned_workers`（`1509-1545`）：能造就造，否则把 `Request::set_count` 设为 `amount*cost - supply`；`update_all_planned_workers` 遍历（`1553-1565`）。
- `set_policy`（`1580-1608`）触发 `supply_->rebalance_supply()`。
- `check_remove_stock`（`1614-1655`）：先处理“远征补给队列超出 max_fill”的情况——把多出的货从队列拿掉并**直接 `supply_->add_wares` 进仓库**，源码 TODO 承认这与正常流程不一致（issues #1444/#3880/#4311，`1618-1622`）；然后对 `kRemove` 策略的 ware，仅当旗上现存货物 `< 总容量/2` 时 `launch_ware` 发走 1 个（每 4 s 最多一个，`1627-1637`）；对 `kRemove` 的 worker 同理 `launch_worker` + `start_task_leavebuilding`，士兵类型要在库存 > `get_desired_soldier_count()` 时才发（`1639-1652`）。
- `SoldierRequestManager`（`economy/soldier_request.cc`）：每 20000 ms（`building.h:41` 的 `kSoldierSwapTime`，以及 `soldier_request.cc`）检查 soldier 编制与 `desired_soldier_count_` 的差异：多于则丢到 `kDontStock`；少于则建一个“任意（Any）”需求的 Request；相等时按 `kHeroes`/`kRookies` 计算属性上下限 `RequireAttribute(kTotal, rmin, rmax)` 一次只换 1 个（`44-125`）。这是“用 Request 机制表达‘用更好的士兵替换差的士兵’”的经典用法。

**(b) `ProductionSite`（`productionsite.{h,cc}` 与 `production_program.cc`）**
- 初始化（`productionsite.cc:518-552`）：为设置中的每个输入建 `WaresQueue`（容量/初始填充/consume_interval），为每个 working position 建 `WorkersQueue`；为缺的工人向经济发 `request_worker`；然后 `try_start_working`。
- 队列与需求的胶水层是 `InputQueue`（`economy/input_queue.{h,cc}`）：`update`（`input_queue.cc:46-63`）在 `filled < max_fill` 时建/更新一个 `Request`：`count = max_fill - filled`、`required_interval = consume_interval`；否则 reset。`WaresQueue::set_filled`（`wares_queue.cc:94-112`）在填充变化时调用 `economy->add_wares_or_workers/remove_...`（经济库存记账）。`WorkersQueue::set_filled`（`workers_queue.cc:117-158`）负责创建/销毁真实 `Worker` 并把闲置工人指向经济（`entered` 里 idle 索引 -1，`66-94`）。
- `request_worker_callback`（`productionsite.cc:766-830`）：优先精确匹配 `worker_request_->index()`；如果 worker 能被 `becomes()` 升级，则看 `descr->becomes()` 是否可接受；把工人加入 `working_positions_` 队列或放入 `workers_.push_back`。
- 程序执行：`act`（`851-882`）、`program_act`（`906-920`：停工时 `ip==0` 视为失败并 20000 ms 后重试）、`get_building_work`（`989-1090`，默认动作优先级：当前携带的货 → `fetchfromflag` → `produced_wares_` → `recruited_workers_` → 多余输入丢回旗 → 工人不齐 idle 3000 → 启动/执行 action 的 `get_building_work`）、`program_step`（`1095-1101`）、`program_start`（`1106-1137`：10 ms 后执行动作；失败时冷却 +10000 ms）、`program_end`（`1145-1185`：`kFailed`/`kSkipped` 记入 `failed_skipped_programs_`；`kCompleted` 训练工人；`post_timer_=50 ms` 后再调一次）。
- **状态机**：`ProductionSite::State{program, ip（指令指针）, phase, flags, objvar, coord}` 栈（`productionsite.h:463-481`）、`WorkingPosition`（`362-368`，含 `worker` OPtr、`experience`、`training_level`、`bool which`? 以源码为准）；`ProgramResult{kNone=0, kFailed=1, kCompleted=2, kSkipped=3}`（`program_result.h:26`）。
- **程序动作**（`production_program.cc`）：`ActReturn`（`746+`，含 `EconomyNeedsWare/Worker` 在 `449`/`470` 调 `economy->needs_ware_or_worker`）、`ActCallWorker`（`1079-1098`）、`ActSleep`（`1139+`）、`ActConsume`（`1231-1346`，按 group 匹配；缺料时写日志 “Did not start … because … is missing”）、`ActProduce`（`1389-1429`）、`ActRecruit`（`1472-1515`）、`ActMine`（`1596`）、`ActConstruct`（`1998-2060`，`2027` 用 `logic_rand() % immovables.size()` 选要建的对象）、`ActRunScript`（`1908`，脚本扩展点）。`WorkerProgram::parsemap_` 有 19 个动作（`worker_program.cc:79-99`），如 `findobject`（支持 `attrib:tree radius:10`，见 §2 的 Lua/属性链）。
- 统计：`kStatisticsEntireDuration=5min`、`kStatsDurationCap=180s`（`1366-1380`），`update_actual_statistics` 用滑动公式。游戏级的 `CmdCalculateStatistics` 自续约 `kStatisticsSampleTime`（`game.h:43` 的 30 s，`cmd_calculate_statistics.cc:28-31`）。

### 1.9 `needs_ware_or_worker`：建筑提问“我还需要更多吗？”

`Economy::needs_ware_or_worker(ware_or_worker, index, target, missing, target_flag)`（`economy.cc:513-594`）是 production program 的 `return` 条件与 `EconomyNeedsWare/Worker` 的公共判定，语义分三层：
1. `target_global > 0` 且经济里有仓库：`target_district = (target_global + nr_districts_ - 1) / nr_districts_`（向上取整，`522-525`；`nr_districts_` 是 `recalc_districts` 里设的 `warehouses_.size()`，`1282`）。遍历仓库统计全局库存与“本 district 的库存”；士兵要减去 `desired_soldier_count_`（`536-542`）；按 `StockPolicy`（`546-578`）判断该旗所在 district 是“正常/偏好/不存/移除”；汇总后：
   - 全局已达标且本 district 未达标 → 需要（本地补货）；
   - 本 district 是 `kPrefer` 或没有别的 district 偏好 → 可能返回 false/true；
   - 若全局达到且别处有 `kPrefer` 而本处没有 → false。
2. `target_global == 0`：当且仅当存在一个同类型/同 index 的 open request（士兵还要过 `requirements` 对 `soldier_prototype_` 的校验）时返回 true（`585-593`）——即“没人要就不需要”。
3. 其他情况 false。

这就是经济层的“库存目标（TargetQuantity）+ 需求（Request）+ 政策（StockPolicy）”三者的汇合点；`Economy::set_target_quantity`（`economy.cc:342`）由玩家在“经济选项”窗口修改，修改后 `notify_economy` 并 `start_request_timer`。

### 1.10 瓶颈、饿死与死锁避免（源码证据汇总）

Widelands 经济**没有全局锁/条件变量等待**，所以不存在传统意义“线程死锁”；它的“死锁”风险是**物流层的循环等待与活锁**，以及**逻辑层的析构重入**。源码可见的机制：

| 风险 | 机制 | 证据 |
|---|---|---|
| 所有权悬空（Transfer/Request 删除时） | `TrackPtr`/`Trackable` 引用计数，`RequestSupplyPair` 用 TrackPtr 持有 supply | `trackptr.h:41-196` |
| 回调里删除 `this` | `Request::transfer_finish` 的注释：回调可能删 this，调用方需自保 | `request.cc:452-471` |
| 供给列表迭代中被改 | `handle_active_supplies` 两阶段（先 gather `assignments` 再执行），`SupplyList::remove_supply` swap-pop | `economy.cc:1167`；`supply_list.cc:39` |
| 经济图瞬断/重连竞态 | 合并即时、分裂延迟 + 转移路径每一步重算，失败触发 `check_split` | `economy.cc:127-154`、`156-214`；`transfer.cc:149-155` |
| 请求饿死 | `balance_requestsupply` 允许优先级 0 的队头出队；`ack_pickup` 把已确认货优先级一路加到 16；`check_imports` 每轮每 request 至多换一次（防抖动） | `economy.cc:959`、`1361`；`flag.cc:515-522` |
| 长路径步数回绕 | `check_imports` 显式跳过 `steps_left > 阈值` 与 `UINT32_MAX` 回绕 | `economy.cc:1329-1340` |
| flag 溢出 | `ware_capacity_=8` 且 `add_ware` 有断言；搬运工放货前检查 `has_capacity()`，满时工人进 `capacity_wait_` FIFO 等待，取货后 `wake_up_capacity_queue` 叫醒；`fetch_pending_ware` 优先已 ack | `flag.h:227-236`；`flag.cc:418-441,570-617` |
| 并发建经济 | `Player::create_economy` 与 `Flag` 构造都在 kObjects 锁内；`Economy` 自身不提供锁，靠调用者持有逻辑线程 | `player.cc:1175-1187`；`flag.cc:122` |
| 无路可走 | 真实 `Transfer` 失败 → `transfer_fail` 重新安排 request；日志 `log_warn` | `request.cc:479-484` |
| 见到的真实缺陷 | `handle_active_supplies` 找不到仓库时 `return`（应为 `continue`？） | `economy.cc:1222-1226` |
| 见到的真实缺陷 | `Request::get_priority` 的 `uint32_t` 乘法可能回绕 `[推断]` | `request.cc:311-322` |
| 确定性隐患 | `create_requested_worker` 用 `std::map<Request*>`/`std::map<Economy*>` 按指针排序 `[推断]` | `economy.cc:998,1052,1081` |
| 遗留/死代码 | `Economy::UniqueDistance` 在库中无引用 `[推断，grep 未见调用]` | `economy.h:222-231` |
| 明确的待办 | `economy.cc:1285-1295` TODO：阈值硬编码、`add_wares_or_workers` 的全局库存 TODO（`382`）、`create_requested_worker` 的 buildcost TODO（`1094-1096`） | 同左 |

### 1.11 经济统计与“玩家可见的优先级”如何暴露

- 玩家侧的“经济选项”窗口读取 `TargetQuantity`（通过 `NoteEconomy`/`NoteEconomyProfile` 通知更新，`src/ui/game/economy_options_window.cc:63,149-150,534`），并下拉选择 `data/tribes/economy_profiles/<tribe>` 里的 profile 文本（INI 风格：`[Default]` 的 `Efficiency`/`Stockpile`、`[undeletable]`、`[0]`/`[1]` 各货物目标值——注意这些是**纯文本数据文件**，不是 Lua，本仓库里 `barbarians` 就是一个文件而不是目录）。
- 游戏级统计在 `Player::sample_statistics`（`player.cc:1722-1769`）与 `Game::sample_statistics`（`game.cc:1770`）每 30 s 采样（`kStatisticsSampleTime=30*1000`，`game.h:43`），包括 ware 产量（`Player::ware_produced` `1774-1778`）；Lua 可以通过 `custom_statistic` hook 接管（`game.cc:1901-1910`：`get_hook("custom_statistic")` → `get_coroutine("calculator")` → `push_arg(plr)` → `resume()` → `pop_uint32()`）。这给“经济图表”提供了扩展点，也是 Lua 参与主循环周期性工作的唯一“tick 式”通道（每 30 s 一次、在逻辑线程同步执行）。

---

## 2. 部落数据驱动：`data/tribes/`、`DescriptionManager` 与 Lua 绑定

### 2.1 目录结构与规模

`data/tribes/` 下有两类东西：每个部落的**初始化脚本包** `data/tribes/initialization/<tribe>/`（`init.lua` + `units.lua` + `starting_conditions/*.lua`）以及按“对象各一个目录”的**描述注册** `data/tribes/buildings|wares|workers/.../<tribe>/<object>/init.lua` + 同级 `register.lua`。统计：`data/tribes/**/init.lua` 727 个、`register.lua` 721 个（`find` 计数；[读码] 差异来自少数 init 无 register 或目录层级不同）。一个典型的 `register.lua` 只有一行：

```lua
-- data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua
return { barbarians_lumberjacks_hut = {} }
```

它把“同目录下的 `init.lua` + 该文件里的属性表”交给 `DescriptionManager::register_directory` 去登记。`register.lua` 的键是**全局对象名**（跨部落唯一，带部落前缀）；值是该对象的属性集合（用于按属性按需加载，例如 `{"tree"}`）。

`data/tribes/initialization/barbarians/init.lua`（29 行）只做三件事：`script = "units.lua"` 指定主描述脚本、`starting_conditions` 列出 8 个起始条件文件名、以及 `description`/`name` 等元数据。`units.lua`（2702 行）按顺序定义：`wares_order`（第 88 行起，决定经济选项/库存默认顺序）、`workers_order`（539 行起）、`buildings`（1078 行起，含每个建筑 `name`/`descname`/`enhancement`/`dismantle`/`buildcost`/`inputs`/`outputs`/`programs`/`working_positions` 等）、`warehouse_names`（1913 行起）、`carriers`（2653 行起）、`fastplace`（2661 行起）。这些表通过 `wl.Descriptions():new_tribe{...}` 提交给 `TribeDescr`。

每个对象 `init.lua` 是“完整定义”：例 `lumberjacks_hut/init.lua`（69 行）以 `wl.Descriptions():new_productionsite_type{...}` 定义建筑，含 `working_positions`、`programs = { main = { actions = { "consume", "callworker", ... } } }`、`buildcost` 等；工人 `workers/barbarians/lumberjack/init.lua`（71 行）以 `new_worker_type` 定义，`buildcost = { barbarians_carrier = 1, felling_ax = 1 }`，`programs = { harvest = { actions = { {"findobject", "attrib:tree", "radius:10"}, ..., {"createware", "log"} } } }`。`headquarters/init.lua`（34 行）体现“仓库即军事建筑”的参数：`heal_per_second=220`、`conquers=9`、`max_garrison=20`。`starting_conditions/headquarters.lua` 的 `func` 调 `prefilled_buildings`（`data/scripting/infrastructure.lua:121`）；`trading_outpost.lua:115` 里甚至直接 `sleep(300000)`。

### 2.2 注册与懒加载：`Descriptions` 与 `DescriptionManager`

- **`Descriptions` 构造（`src/logic/map_objects/descriptions.cc:56-127`）** 的顺序是理解“加载顺序”的关键：
  1. `addons` 的 preload（`80-90`）——先 load 每个 addon 的 `preload.lua`；
  2. addon 的 `register_directory`（`92-104`）；
  3. 注册所有内置（非 addon）部落的名字：`register_tribe`，只把 `<tribe>` 脚本指向 `initialization/<tribe>/units.lua` 并登记其 `starting_conditions`（`106-118`，**不立即 run**）；
  4. 注册 `world` 目录（`121-124`）；
  5. 注释明说“tribes are now registered on demand”（`126`）。
- **`TribeDescr` 的 6 步构造（`tribe_descr.cc:138-297`）**：`load_ships` → `load_immovables` → `load_wares`（`wares_order`，`418-463`）→ `load_workers`（`workers_order`；处理 `becomes`→`set_promoted_from`、`worker_types_without_cost`、`carriers`/`builder`/`geologist`/`soldier`/`ferry`、`498-584`）→ `load_buildings`（`buildings`；`enhancement`→`set_enhanced_from`、`trainingsites`、`construction_materials`、`port`/`scouts_house`，`586-635`）→ `load_frontiers_flags_roads`（`299`）与 `finalize_loading`（`888-919`）。每一步的 `load_ware/worker/building` 都走 `Descriptions::load_ware/worker/building`，后者发布 `NoteMapObjectDescription(..., kObject)` 并触发**按需加载该对象的 `init.lua`**（`descriptions.cc:623-643` 附近）。`finalize_loading` 校验 9 个特殊单位/建筑（builder、carriers≥2、geologist、soldier、ferry、port、scouts_house、ship），然后 `process_productionsites`（`976-1032`）建立**反向索引**：每个建筑的输入 ware → `ware_descr.add_consumer(building_index)`；输出 → `add_producer`；`working_positions` → `worker_descr.add_employer(index)`；并校验 `workarea` 尺寸 ≤3、累计 `used_resources_`。
- **`DescriptionManager`（`description_manager.{h,cc}`）**：
  - `RegisteredObject` 记录 `type`、`script`（init.lua 路径）、`attributes`、`loaded`、`descname` 等（`description_manager.h:106-130`）；
  - `register_directory`（`description_manager.cc:74-130`）：递归找 `register.lua`，`run_script` 得到表，每个键作为 `name`，`script = 同目录/init.lua`，属性为该键的 value 表；同一 register 文件里多于一个对象会 `log_warn`；
  - `register_description`（`132-215`）：处理重名冲突：只有 addon 能设 `__skip_if_exists` / `__replace_if_exists`；冲突时若调用者是 default（内置）或 scenario 会抛错；addon 未设策略时默认为 replace（源码此处逻辑与注释描述相反，`169-181` 有注释提醒）；同名不同 `type` 也报错；
  - `load_description`（`246-283`）：已加载则短路；检测**循环依赖**（`descriptions_being_loaded_` 记录 name 与 script 路径，`253-257`、`274-279`）；scenario 注册的同名对象优先（`263-264`）；`run_script`；发布 `NoteMapObjectDescriptionTypeCheck`；
  - **属性按需加载**：`registered_attributes_`（`334-344`）把“属性名→对象名集合”存起来；当 `NoteMapObjectDescription(name, kAttribute)` 被发布（例如 `MapObjectDescr::get_attribute_id` 在 `map_object.cc:376-378`、或 worker program 解析 `attrib:tree` 时在 `worker_program.cc:351-355`），`DescriptionManager` 的订阅回调（`description_manager.cc:43-63`）会加载所有带该属性的对象然后 `erase` 该属性条目——这样“程序里引用 `attrib:tree`”就能把“所有部落所有树”懒加载出来，无需在启动时全量加载。
- **`NoteMapObjectDescription`** 定义在 `src/logic/map_objects/map_object_type.h:91`；其余发布点：`game_class_packet.cc:70`（读档找 class）、`immovable_program.cc:251,326,473`、`worker_program.cc:229,277`、`productionsite.cc:67`、`descriptions.cc:626,633,644,651`（带 `allow_failure` 变体）。

### 2.3 Lua 环境：Luna + Eris + 受控标准库

- **`LuaInterface` 构造（`src/scripting/lua_interface.cc:54-87`）** 打开 `base, table, string, math, debug, coroutine` 这几个标准库，**不打开 `io`/`os`/`package`**——即脚本是被沙箱化的（没有文件系统与进程 API）。在 registry 里建 `lua_interface`、`wl`、`hooks` 等表。
- **绑定技术**：Luna（`src/scripting/luna.h:40-66, 90-95`）用 `PROP_RO / PROP_RW / METHOD` 宏声明 C++ 类到 Lua 的属性与方法；`LunaClass` 提供 `__persist`/`__unpersist`（`PERS_*`/`UNPERS_*`）以和 Eris 序列化器协作。`LuaCoroutine` 的持久化走 Eris 的 `persist_object`/`unpersist_object`（`src/scripting/persistence.cc:216,260`），全局表 `kPersistentGlobals` 列出的全局变量会随存档保存（`persistence.cc:156`，`map_scripting_packet.cc:37` 版本 5、`101` 接受 5..5）。
- **桥到游戏**：`LuaGameInterface`（`src/scripting/logic.cc:139-163`）在构造时 `setup_for_editor_and_game`（`43-54`）打开 `wlbases/wlmap/wlui`，注册 registry 里的 `egbase`，把 `math.random` 覆写为 `L_math_random`（`104-137`）——**`math.random` 被重定向到 `game.logic_rand()`**（`146-150`），因此 Lua 里的随机数与逻辑同步 RNG 同源、可复现、能跨机一致；同时 `luaopen_wlroot(false)`、`luaopen_wlgame`，并把 `game`/`factory` 放进 registry。`LuaGameInterface` 还提供 `read_coroutine/read_global_env/write_global_env/get_hook`（`165-280`）。
- **根对象**：`LuaRoot`（`lua_root.cc`）注册 `LuaGame`（Methods `89-95`、Properties `96-115`）：玩家可用的关键方法有 `launch_coroutine`（`445-462`：`luaL_checkthread` 取线程，运行时刻缺省为 `now`，第三参可指定 `Time`，最终把 `CmdLuaCoroutine` 入队）、`real_speed`/`desired_speed`/`set_desired_speed` 等；`LuaDescriptions`（Methods `634-665`）通过 `new_*_type`（`808-820` 的 `new_map_object_description` → `mutable_descriptions()->add_object_description(table, type)`；`868/880/897/903/915/921/927` 分别对应船、不可移动物、货、工、建筑、部落、修正等）和 `new_tribe`（`927-939`）让 Lua 定义全部游戏内容；`modify_unit`（`942+`）仅允许 addon 的 `postload.lua` 使用（RST 有说明）。`lua_map.cc:1557+` 的 `luaopen_wlmap` 注册地图对象与请求类；`lua_game.cc:92-146` 注册 `LuaPlayer`。`lua_root_notifications.cc:166-171,281-302` 把 `NoteEconomy`/`NoteEconomyProfile` 暴露给 Lua 订阅者——Lua 可以在经济事件发生时被调用（如 UI 脚本）。
- **脚本执行入口**：`run_script.cc:46-87` 的 `run_string_as_script`：设置/恢复 `__file__`，`luaL_loadbuffer` + `lua_pcall`，**脚本必须返回一个 table**（否则 `LuaError`）；`run_script`（`103-109`）按文件名执行。`LuaInterface::interpret`（`lua_interface.cc:93-106`）在 `kObjects → kLua` 锁序下运行。
- **`LuaTable`**（`src/scripting/lua_table.h`）是 C++ 侧读 Lua 表的统一封装；`get_coroutine`（`210-230`）如果值是函数，就 `lua_newthread` + `lua_xmove` 自动包装成协程；`lua_table.h:240-242` 有 TODO 关于锁的使用。

### 2.4 LuaCoroutine 的生命周期、调度与持久化

- **两种协程来源**：`luaL_newthread` 由脚本/C++ 显式创建（`LuaTable::get_coroutine`、`launch_coroutine`），或 `LuaGameInterface::read_coroutine`（`logic.cc:165`）从存档/命令里反序列化出 `LuaCoroutine`。
- **保活**：`LuaCoroutine` 构造（`lua_coroutine.cc:66-70`）把 thread 引用存进**全局表 `__coroutine_registry`**（`kReferenceTableName`，`lua_coroutine.cc:34`），用 `luaL_ref` 拿到索引 `idx_`（`reference/unreference` `40-62`）。因为这个表是全局表，Eris 的全局持久化会把它一起存进存档——所以协程的 Lua 栈与 C++ 闭包能跨存档存活。`LuaCoroutine::write`（`155-164`，版本 5）只写：`ninput_args_`、`nreturn_values_`、`idx_`、以及 textdomain 栈（`std::vector<std::string>` 逐项）；`read`（`166-184`）读回这些并 `lua_rawgeti` 从 registry 表取线程（**不是**把整个线程状态序列化进这个对象，线程状态靠全局表+Eris）。这正是 §10 要纠正的点：有人可能以为 `LuaCoroutine::write` 会写函数、参数与局部变量，实际不是。
- **成员**：`lua_coroutine.h:36-77` 有 `state_`（lua_State* thread）、`idx_`、`nargs_`（**未初始化且基本不用的遗留字段**，`push_arg` 里 `nargs_++`）、`ninput_args_`、`nreturn_values_`、`status_`、`textdomain_stack_`。`DONE=0`、`YIELDED=LUA_YIELD`。
- **恢复（`resume`，`lua_coroutine.cc:80-94`）**：先 `MutexLock` 拿 `kObjects` 再拿 `kLua`（与 UI 同一锁序），`lua_resume(state_, nullptr, ninput_args_)`；`nreturn_values_ = lua_gettop`；非 `LUA_OK`/`LUA_YIELD` 抛 `LuaError`（`lua_coroutine.cc:90`）。
- **调度（`CmdLuaCoroutine`，`src/commands/cmd_luacoroutine.cc:37-103`）**：这是一个 `GameLogicCommand`（会被写进存档与回放）。`execute` 的流程：
  1. `cr_->resume()`；
  2. 从 Lua 栈上 `pop_uint32()` 取“下次唤醒的绝对时间”（`coroutine.lua` 里 `sleep` 产生的是 `wl.Game().time + time`，是绝对游戏毫秒时间）；
  3. 若 `status == YIELDED`：把一个新的 `CmdLuaCoroutine(Time(sleeptime), cr_)` 重新入队——即在指定 game time 才会再次被调度；`ninput_args_` 重新置 0；
  4. 若 `DONE`：`reset()` 释放（并 `unreference`）；
  5. `LuaError`：记录日志、向所有玩家发消息、`game_controller()->set_desired_speed(0)`（**把游戏暂停**，防止脚本错误导致继续跑），如果全局 `g_fail_on_lua_error` 则直接 `std::abort()`（`37-70`）。
  `write/read` 版本 3（`72-103`），写 `GameLogicCommand` 基类信息 + `LuaGameInterface::write_coroutine/read_coroutine`。
- **Lua 侧协程库** `data/scripting/coroutine.lua`：`run(func, ...)`（`36-46`）把函数包成原协程并 resume 一次，若未结束则读取 yield 出的时间并调用 `wl.Game():launch_coroutine(co, sleep_time)`；`sleep(time)`（`58-60`）`coroutine.yield(wl.Game().time + time)`；`wake_me(at)`（`74-77`）把时间 clamp 到“当前不早于”并 yield。
- **游戏逻辑调用 Lua 协程的三个正式入口**：
  1. **新游戏初始化**：`Game::init_newgame`（`game.cc:400-436`）跑 `win_condition` 脚本：`init` 协程在初始化阶段直接 `resume()` 一次（`431-434`）；`func` 协程入队 `CmdLuaCoroutine(gametime + 100)`（`435-436`）。
  2. **部落默认基础设施**：`Player::create_default_infrastructure`（`player.cc:228-267`）`run_script(initialization.script)`，取 `get_coroutine("func")`，`push_arg(this)`，入队 `CmdLuaCoroutine(gametime)`（`240-244`）；起始条件（如 `headquarters.lua`）的 `func` 就是在这里被调度、并调用 `prefilled_buildings`（`data/scripting/infrastructure.lua:121`）来放初始建筑/道路。
  3. **周期性统计**：`Game::sample_statistics` 的 `custom_statistic` hook（`game.cc:1901-1910`）。
- **同步调用（不走协程）的 Lua 执行点**：
  - `CmdLuaScript`（`cmd_luascript.cc:30-42`）：编辑器的脚本命令 / 场景脚本；
  - `MapObjectProgram::do_run_script`（`src/logic/map_objects/map_object_program.cc:501-523`）：生产程序的 `script = "..."` 与工人程序的 `call` 脚本动作，直接 `lua_getglobal(function)`+`lua_pcall`（**仅持 kLua 锁，没有先持 kObjects**——与 `Panel::do_run` 注释要求的锁序 `kObjects → kLua` 不一致，[推断] 是潜在锁序/死锁隐患）；
  - 读取存档时的 addon `postload.lua`：`EditorGameBase::postload_addons`（`editor_game_base.cc:300-330`）。
- **Lua 的“真实时间”陷阱**：`LuaGlobals` 暴露 `include`（`lua_globals.cc:449-472`，调 `lua->run_script`）与 `ticks`（`474-479`，返回 `SDL_GetTicks()` 真实毫秒）——如果逻辑脚本把 `ticks()` 用于任何影响模拟状态的分支，就会引入跨机不确定性（`ticks` 不是游戏逻辑时间）。源码注释也提醒这一点（[读码] 注释说“这个函数用起来要小心，因为它会破坏同步”）。`wl.Game().time` 才是逻辑时间。
- **全局变量回填**：`LuaGameInterface::write_global_env/read_global_env`（`logic.cc:183-257`）用 Eris 的 `persist_object/unpersist_object` 与 `kPersistentGlobals` 表保存/恢复被标记的全局变量；`read_global_env` 的循环（`199-216`）逐键比较“反序列化值”与“当前全局值”，只写回相等的键——这段合并策略值得复核（[推断] 目的可能是“只恢复没有被脚本重新定义过的全局”，但判断方向与常见直觉相反）。

### 2.5 加载顺序全景（可迁移的“数据驱动启动序”）

把上面的零散事实排成时序（新游戏，无存档）：

1. `Descriptions` 构造：addon preload → addon register_directory（只登记，不执行 `init.lua`）→ 注册内置部落名（只登记 `units.lua` 路径与起始条件）→ 注册 `world` 目录 → 结束（此时真正 `run_script` 的只有 addon preload；内置对象一个都没加载）。
2. `EditorGameBase` 初始化地图/部落：部落按需 `ensure_tribes_are_registered` → `load_tribe`（`descriptions.cc:551-573`）→ `TribeDescr` 6 步 → 每个被引用的对象触发 `load_description` 执行其 `init.lua`（`new_*_type` 调 `add_object_description`，登记为“已加载”）。
3. `Player::create_default_infrastructure`：`run_script(initialization.script)`（`units.lua`）在此时执行 —— 等等，顺序上 `units.lua` 先于各建筑 `init.lua` 被执行，它通过 `new_building_type` 传的表里**并不含完整定义**，而是“引用名”与顺序表（`wares_order`/`buildings` 等）；真正的建筑/工人属性来自各自的 `init.lua`，由 `TribeDescr::load_*` 触发按需加载。`units.lua` 的 `new_building_type{name=...}` 决定“这个部落有哪些建筑”，而 `init.lua` 决定“它长什么样”。
4. `finalize_loading`：校验 9 个特殊对象 + `process_productionsites` 建反向索引；`postload_addons` 跑 addon 的 `postload.lua`（可 `modify_unit`）。
5. `Game::init_newgame`：跑 `win_condition` 脚本；`init` 协程同步 resume，`func` 协程排 +100 ms。
6. `Player::create_default_infrastructure` 排起始条件 `func` 协程于 `gametime`；随后 `Game::run` 主循环开始，协程由 `CmdLuaCoroutine` 在逻辑线程中逐段恢复。
7. 生产/工作中：`findobject attrib:tree` 等触发 `NoteMapObjectDescription(kObject/kAttribute)` 的按需加载。

---

## 3. 多人、确定性与命令队列

### 3.1 命令队列的结构与排序

- **时间轮**：`CmdQueue` 用 `kCommandQueueBucketSize = 65536`（2^16）个桶（`cmd_queue.h:28`），桶下标为 `duetime % 65536`；每个桶是一个按“时间、类别、序号”排序的优先队列（`CmdItem`，`cmd_queue.h:53-73`）：先比 `duetime`（小者先），再比 `category`（`0`=游戏逻辑 `GameLogicCommand`、`1`=玩家命令 `PlayerCommand`、`2`=其它/网络？以 `cmd_queue.h:51` 的枚举为准），最后比 `serial`。
- **入队规则**（`cmd_queue.cc:73-95`）：`PlayerCommand` 用其 `cmdserial` 作为 `serial`；`GameLogicCommand` 用队列自增的 `nextserial_++`；其它命令 `serial=0`；断言 `duetime >= gametime`。`GameLogicCommand` 还有一个 `duetime < gametime` 在 `read` 时抛错的校验（`cmd_queue.cc:131-172`，版本 1）——防止读档后读到“过期命令”。
- **执行（`run_queue`，`cmd_queue.cc:97-129`）**：每次从 `gametime` 开始，逐毫秒推进（`time.increment()`），从桶里弹出 `duetime <= time` 的所有命令，按序 `execute` 然后 `delete`；执行时写 `SyncEntry::kRunQueue`（`114-119`）。`kCommandQueueBucketSize` 2^16 意味着时间轮回绕周期是 65.536 秒，而桶内排序按完整 `duetime` 比较，所以只要“入队时间距今 < 65536 ms”就不会混淆；更远的命令会落进“当前读时间之后但下轮才被注意到”的桶——[读码] 因为 `ncmds_`/`cmds_` 是集合、每次运行会对全部 `gametime` 推进扫描，回绕项仍在正确时刻被弹出（队列的 `run_queue` 每次只推进到目标 `time`，并在每个毫秒桶上处理该桶中 `duetime <= time` 的项）。
- **命令数量与“现在时间”**：`Game::enqueue_command`（`game.cc:1056-1063`）只允许在逻辑线程调用；`Game::send_player_command`（`1039-1046`）则在非逻辑线程时先放入 `pending_player_commands_`（`game.h:532`），逻辑线程 `think` 时排空（`game.cc:871-878`）。`Game::do_send_player_command`（`850-863`）在 duetime <= now 时把 duetime 顺延为 `now+1` 再交给 controller。
- **命令类型表**：`queue_cmd_ids.h:39-124` 的 `QueueCommandTypes` 是“存档/网络命令的稳定枚举”：`kNone=0, kBuildBuilding=1, …, kLuaScript=102, kLuaCoroutine=103, …, kCallEconomyBalance=200, …, kNetCheckSync=250, kReplaySyncWrite=251, kReplaySyncEnd=253`，文件顶部有 “DO NOT change the order” 之类的警告（[读码] 有 `// DO NOT CHANGE THE ORDER`）。新增命令必须追加在末尾并保持旧值语义，否则旧存档/回放失效。
- **单玩家控制器**（`src/logic/single_player_game_controller.cc:49-112`）：`think` 里把 `frametime` 钳到 1000 ms、乘以 `real_speed()/1000`；AI 只在 `is_loaded()` 时 think（`49-79`）；`send_player_command` 设 `cmdserial = ++player_cmdserial_` 再 enqueue（`81-84`）。

### 3.2 `Game::send_player_command` 与主机权威模型（Host-authoritative）

多人模式下命令的流向（源码级）：

1. 客户端本地执行玩家操作 → `Game::send_player_command(pc)`（`game.cc:1039-1046`）→ 若不在逻辑线程，进 `pending_player_commands_`；逻辑线程 `think` 排空（`871-878`）→ `controller_->send_player_command(pc)`。
2. **主机端** `GameHost::send_player_command`（`gamehost.cc:706-708`）把命令放进 `pending_player_commands_`（网络线程/主线程的投递队列）；`GameHost::think`（`662-704`）先 `handle_network`（通过 `NoteThreadSafeFunction::instantiate` 在**initializer 线程**同步执行并等待，`663`），然后排空本地 pending。网络线程收到客户端的 `NETCMD_PLAYERCOMMAND`（`handle_playercommand`，`2386-2399`）时检查 `sender != client.playernum + 1` 则回 `PLAYERCMD_FOR_OTHER` 错误（防止冒用），否则 `do_send_player_command`。
3. **主机广播与定序**（`GameHost::do_send_player_command`，`gamehost.cc:710-721`）：取 `duetime = committed_networktime + 1`（**严格递增、与网络时间解耦的定序时钟**），广播 `NETCMD_PLAYERCOMMAND(duetime, pc->serialize())` 给所有客户端，**同时**把命令以同一 `duetime` 入本地 `game->enqueue_command(pc)`，然后 `committed_networktime(committed + 1)`。
4. **主机推进**（`GameHost::think`，`662-704`）：若不在等待状态，`pseudo_networktime += delta * networkspeed / 1000`；再 `d->time.think(real_speed())`（弹性时间，见 3.4）；当 `pseudo_networktime > committed_networktime` 时把 `committed` 钳到 `pseudo`；每 `SERVER_TIMESTAMP_INTERVAL(100 ms)` 广播一次 `NETCMD_TIME(committed)` 并调用 `committed_network_time` + `check_hung_clients`。
5. **客户端** `GameClient::handle_playercommand`（`gameclient.cc:1123-1136`）：读 time → `deserialize` 命令 → `set_duetime(time)` → `enqueue_command` → `time.receive(time)`（把网络时间同步到主机宣称的 duetime）。客户端**不自行决定 duetime**，只执行主机广播的序列。
6. **客户端发送**（`GameClient::send_player_command/do_send_player_command`，`gameclient.cc:433-454`）：只允许 `sender == 本机玩家号`（不是则记日志丢弃），打包为 `NETCMD_PLAYERCOMMAND` 发给主机，然后 `delete pc`（**不在本地入队**——等主机回显）。`client.time` 每 500 ms（`CLIENT_TIMESTAMP_INTERVAL`）发 `NETCMD_TIME(gametime)` 给主机（`send_time` `756-768`，由 `think` 中“距上次发送 ≥500 ms 且 gametime 变化”触发）。
7. **启动握手**（`GameHost::run_callback` `490-660`）：`rng_seed = RNG::static_rand()`（`506`），构造 `NETCMD_LAUNCH(seed, addons, custom naming lists)`（`508-562`）并广播；随后 `game_->logic_rand_seed(rng_seed)`（`564`）；`init_newgame`/`init_savegame`（`606-608`）；时间初始化 `pseudo = committed = gametime`（`617-627`）；`game.run`。客户端 `do_run`（`gameclient.cc:309-397`）读 `LAUNCH`，`game.logic_rand_seed(packet.unsigned_32())`（`315`），校验 addons，初始化并 `run_game`。**RNG 种子由服务器在启动包中下发**，这是确定性的第一块基石。

### 3.3 协议（`src/network/network_protocol.h`）

- `NETWORK_PROTOCOL_VERSION = 33`（`network_protocol.h:30`），握手时比较，不一致直接拒连。
- 常量：`SYNCREPORT_INTERVAL = 1000`（`38`）、`CLIENT_TIMESTAMP_INTERVAL = 500`（`48`）、`SERVER_TIMESTAMP_INTERVAL = 100`（`55`）、`NETFILEPARTSIZE = 511`、`kNetworkBufferSize = 512`（`network.h:33`）、`NetPriority{kPing=10, kNormal=50, kFiletransfer=100}`（`network.h:207`）；`bufferedconnection.h:195-198` 注释提醒“同一个包必须一次 send 完，否则会被高优先级包插队”（因为发送缓冲是按优先级分桶的 `buffers_to_send_[priority]`，`bufferedconnection.h:213-227, 313`）。
- `NETCMD` 表（`network_protocol.h:70-487` 的消息类）：`HELLO=1, TIME=2, PLAYERCOMMAND=3, DISCONNECT=4, SETTING_*=5-10, PING=11, LAUNCH=12, SETSPEED=13, WAIT=14, SYNCREQUEST=15, PONG=16, SETTING_CHANGE*=17-19, SYNCREPORT=20, CHAT=21, INFO_DESYNC=22, NEW_FILE_AVAILABLE=23, FILE_PART=24, WIN_CONDITION=25, …, SYSTEM_MESSAGE_CODE=32, GAMEFLAGS=33, …, CHANGECOLOR=35, WIN_CONDITION_DURATION=36, CUSTOM_NAMING_LISTS=37, METASERVER_PING=64`（[读码] 以文件枚举为准，此处列出关键项与确切编号）。
- 传输缓冲：`BufferedConnection` 用 `asio` 线程收发（`bufferedconnection.h:327-330`），每个连接有 `buffers_to_send_` map<priority, buffer>；发送缓冲大小上限与 `kNetworkBufferSize` 相关（`bufferedconnection.cc:325-326` 可见 `send_buffer_size = 20 * 512` 这样的量级）。`NetworkTime`（`network.h:96-116`）的三个字段：`time_`（本地游戏时间）、`networktime_`（对端宣称的时间）、`latency_`（估计延迟）。

### 3.4 `NetworkTime`：弹性追赶，不是锁步

`NetworkTime::think(delta)`（`network.cc:99-137`）：`delta` 先钳到不超过 1000 ms；再按 `speed/1000` 缩放；`behind = networktime_ - time_`（本地落后对端多少）；计算 `speedup`：
- `latency > 10 * delta` → `latency / 3`；
- 否则 `latency > delta` → `delta / 8`；
- 且 `delta + speedup` 不能超过 `behind`（不能超前）；
- 然后 `delta += speedup`，`latency -= speedup`，把 `delta` 再钳到 `behind`，`time_ += delta`。
`NetworkTime::receive(ntime)`（`network.cc:147-164`）：若 `ntime < networktime_` 则抛 `wexception("NetworkTime: Time appears to be running backwards.")`；`behind = networktime_ - time_`；`latency_ = min(behind, (7*latency + behind)/8)`（**一阶低通平滑**，且不超过当前落后量）；`networktime_ = ntime`。

结论：Widelands 的网络模型是 **“主机确定网络时间、客户端本地推进并小步加速追赶”**，而非 lockstep request-response。落后超过阈值（`check_hung_clients`）时用“暂停所有人（广播 speed 0 + `NETCMD_WAIT`）→ 等待落后者 `fastforward` 追平”的方式处理，而不是让它无限落后。`GameClient::think`（`gameclient.cc:399-426`）：若 `realspeed == 0`（暂停）或 `server_is_waiting`，则 `client.time.fastforward()`（**不限速追赶**）；否则 `time.think(realspeed)`；若 `server_is_waiting && gametime == networktime` 立即 `send_time()` 并清 `server_is_waiting`。

**掉线/卡顿检测**（`GameHost::check_hung_clients`，`gamehost.cc:1952-2015`）：对每个 client，`delta = committed - client.time`；若 `delta > 5 * CLIENT_TIMESTAMP_INTERVAL * networkspeed / 1000`（`1971`；`networkspeed` 为百分比 1000 基准）判定为 hung；若有 hung 且当前不在 waiting：`waiting=true`、广播 `real_speed(0)` 和 `NETCMD_WAIT`；若 waiting 且所有 client 都追平（`nrdelayed==0`）：`waiting=false`、广播 `real_speed(networkspeed)`，且若 `!syncreport_pending` 则请求同步。卡住 60 s 后每 30 s 发一条系统消息（`1975-2010` 附近）。`GameHost::receive_client_time`（`1925-1950`）：时间倒退 → `BACKWARDS_RUNNING_TIME` 异常；超过已提交时间 → `SIMULATING_BEYOND_TIME`；若正在等同步报告且超时 → `CLIENT_SYNC_REP_TIMEOUT`；这些都会抛 `DisconnectException` 处理。
`GameHost::update_network_speed`（`2055-2100`）把各客户端请求的速度取中位数（双人时取两中位均值），对双人局限制双方速度差不超过 1000，钳到 `uint16` 上限，变化且不 waiting 时广播 `NETCMD_SETSPEED`——防止某客户端用极低速度拖死全场。

### 3.5 同步报告与 desync（`SyncWrapper`、`CmdNetCheckSync`）

- **同步流（syncstream）**：`Game` 的 `SyncWrapper`（`game.h:475-508`，`kExcerptSize=32`）把同步字节一路转发给哈希目标（`synchash_`）。`data(const void*, size_t)`（`game.cc:147-182`）：若已通过 `start_dump` 打开 `.wss` 文件，则每累计 16 MiB（`counter_ - next_diskspacecheck_ >= 0`）检查一次磁盘剩余空间，低于 `kMinimumDiskSpace=256MB` 就 `dump_.reset()` 停止写盘并 `log_warn`；写盘成功后把本次字节追加进 `excerpts_buffer_[current_excerpt_id_]`（32 个槽的环形/轮转缓冲，用于生成 desync 摘录）；最后转发给 `target_` 并 `counter_ += size`。`.wse`（desync excerpt）不是在这里写，而是由 `report_desync`/`save_syncstream(true)` 在检测到分歧时落盘（`game.cc:976-1007`）。写同步流的点（`SyncEntry` 的 kind 值见 `game.h:70-114`）：`kDesync=0x14`、`kDestroyObject=0x24`、`kProcessRequests=0x36`、`kHandleActiveSupplies=0x44`、`kStartTransfer=0x58`、`kRunQueue=0x68`、`kRandomSeed=0x74`、`kRandom=0x84`、`kCmdAct=0x95`、`kBattle=0xA8`、`kBobSetPosition=0xB8`——注释要求与 `utils/syncstream/syncexcerpt-to-text.py` 的解析保持同步（该脚本 136 行，正是把这些 kind 还原成可读文本的工具）。`sync_reset()`（`game.cc:198-203`）在游戏开始时清空。
- **同步点**：`Game::report_sync_request()`（`game.cc:965-969`）让本地 `CmdNetCheckSync` 走一遍；`GameHost::request_sync_reports`（`gamehost.cc:2105-2131`）：`syncreport_pending=true`、`syncreport_time=committed+1`、调用 `game->report_sync_request()`、广播 `NETCMD_SYNCREQUEST(time)`、并向本地命令队列压入 `CmdNetCheckSync(time, callback)`、`committed_network_time(time)`。`CmdNetCheckSync` 继承 `Command` 而**不是** `GameLogicCommand`（`cmd_net_check_sync.h`），所以它不入同步流、不参与命令序列化——它只是一个“到点回调”的容器。到达时 `get_sync_hash()`（`game.cc:1016-1019`）返回当前 MD5，`check_sync_reports`（`gamehost.cc:2136-2180`）比较本地与所有客户端的哈希：
  - 不一致：`log_err`、`save_syncstream(true)`（把完整 `.wss` 落盘）、`report_desync(i)`（写 `.wse`，`game.cc:976-1007`）、向全体广播 `NETCMD_INFO_DESYNC`、`disconnect_client(i, "CLIENT_DESYNCED")`、`networkspeed = 0`、广播 `real_speed(0)`；
  - 客户端收到 `NETCMD_INFO_DESYNC` 时（`gameclient.cc:1218-1228`）：`save_syncstream(true)` + `report_desync(-1)`，但**不主动断开**（由主机断）。
  - 主机自身在 `sync_report_callback`（`gamehost.cc:2182-2189`）断言 `gametime == syncreport_time` 后记录本地哈希并检查。
- **周期性**：由 `committed_network_time()`（`gamehost.cc:1913-1923`）驱动：当 `!syncreport_pending && committed - syncreport_time >= SYNCREPORT_INTERVAL(1000)` 时发起 `request_sync_reports`——即**大约每秒一次全量同步哈希比对**，任何偏差立即断连/结束多人局。
- **Cheat/确定性保护**：`Game::run` 在 `623-643` 检查非 `sync_safe` 的 addon 禁止回放，`659` 场景地图禁止回放；`report_sync_request` 等只在非 replay 模式下生效（[读码] 见 `game.cc:614-761` 的上下文）。

### 3.6 随机数：`RNG`（状态 128 位 + S-box）

`src/base/random.h/.cc`：`RNG` 两个 64 位状态 `state0`, `state1`（`random.h:31-54`），`seed(s)`（`random.cc:27-31`）是 `state0 ^= state1; state1 = SIMPLE_RAND(state1) + s` 的简单混合；`rand()` 用 `rng_sbox`（256 项固定表，`random.cc:43+`）做非线性替换 + 状态混合。用途三分：
- `game.logic_rand()`（`game.h:258-262` 的 `logic_rand_seed`、`game.cc:1027-1032` 的 `logic_rand`）：读/写 `rng_` 并每消耗一次写一条 `SyncEntry::kRandom`（`0x84`）到同步流——**每次逻辑随机调用都进同步流**，用于事后定位首个随机分歧点；
- `RNG::static_rand()`（`random.cc:102-104`）：非确定的随机种子（例如 `GameHost::run_callback` 里生成 `rng_seed`，`gamehost.cc:506`）；
- 跨平台浮点确定性的注意事项：`terrain_affinity.cc:29-41` 的注释专门提到“不同平台的浮点行为可能不同”，`calculate_probability_to_grow`（`50-66`）用的是够稳健的算术。另：`soldier.cc:188-230` 的 `get_rand_anim` 用 `game.logic_rand() % nr_animations` 选动画——**表现层的随机也消耗逻辑 RNG**，虽然确定但让随机流与表现耦合（改一个动画数量就会改变后续逻辑随机序列，[推断] 对 mod/扩展不友好）。
- 存档写入：`kRngSaveMagic = 0xf0057763`，`write_state/read_state` 保存 `state0/state1`（`random.cc` 1xx 行附近）；回放文件也保存 `rng().write_state`（`replay.cc:231`）。`generate_random_uuid`（`random.h:58-62`）有“不要用于逻辑”的警告。

### 3.7 回放（`.wry`）与存档

- **回放文件格式**（`src/logic/replay.{h,cc}`）：`kReplayMagic = 0x2E21A102`、版本 4（`replay.cc:53-56`）；包类型 `pkt_end=2, pkt_playercommand=3, pkt_syncreport=4`；文件头后紧跟一个**完整的初始存档**，然后是初始 RNG 状态与命令流。`ReplayWriter` 构造（`replay.cc:191-232`）：先把当前游戏 `save_game()` 到临时文件（`201`），写魔数/版本（`207-208`），把存档长度+内容嵌入（`210-218`），`cleanup_for_load` + `GameLoader::load_game` 重新载入（**让回放起点与原始状态逐字节一致**，`220-226`），压入 `CmdReplaySyncWrite(gametime + 200 ms)`（`229`；`cmd_replay_sync_write.h:26` 的 `kReplaySyncInterval = 200`），最后 `rng().write_state`（`231`）。
- **回放读取**：`ReplayReader::get_next_command`（`replay.cc:124`）逐包读，回放控制器把初始存档载入后按包重放 `PlayerCommand`/同步报告；`kReplaySyncWrite` 让回放期间每 200 ms 写一次同步哈希以校验回放一致性。
- **存档与命令**：`GameCmdQueuePacket`（`game_cmd_queue_packet.cc:32-135`，版本 2）：读时读 `nextserial_` 与每条命令的 `duetime`、`serial`、`cmdserial`、`sender`、命令 id、序列化体；**写时**（`78-135`）持有 `kCommands` 锁，从当前 `gametime` 起逐毫秒扫描桶，把 `duetime <= time` 的命令写出，直到 `nhandled == ncmds_` 或遇到空桶；文件中的 `29-46` 注释警告：如果保存期间有玩家命令进来，可能永远写不完——实际实现用 `ncmds_` 快照计数与 `kCommands` 锁止损。注意：扫描是**逐毫秒推进**的，因此一个 #1 里排到很久以后的命令（例如 Lua 的 `sleep(300000)`，见 `data/tribes/initialization/barbarians/starting_conditions/trading_outpost.lua:115`）会使保存时扫 30 万个空毫秒桶——每个桶的检查是常数时间但整体仍有真实开销 [推断；源码注释 `cmd_queue.h:30-46` 承认“理论上可能很久但在我的测试里没感觉到”]。
- **经济存档**：`GamePlayerEconomiesPacket`（版本 7，`game_player_economies_packet.cc:63-150`）按玩家写每类经济：类型字节 + 一个**代表对象**（旗帜或远征船）的序列号 + `EconomyDataPacket`；读时用序列号找回该对象再取 `get_economy(type)`。`EconomyDataPacket`（版本 5，`economy_data_packet.cc:29-162`）含：经济 `serial`、以 `(last_modified > 0)` 为条件的 `TargetQuantity` 列表（按对象名，0 终止）、`request_timerid_`。读方校验 serial 与对象序列一致。
- **仓库存档**：`MapBuildingdataPacket` 的 `kCurrentPacketVersion = 10`（`map_buildingdata_packet.cc:64`），仓库部分（`read_warehouse` `393` 起、`write_warehouse` `1387-1495`）：库存与 StockPolicy、士兵列表、各 `next_*` 时间戳、`planned_workers`（`516`）、`next_stock_remove_act_`、PortDock、`next_swap_soldiers_time_`、`soldier_request_manager` 与 `desired_soldier_count_`（`596-597`）；兼容旧版（≥8）的分支（`[读码]` `read_warehouse` 中对旧版本的兼容处理）。
- **脚本存档**：`MapScriptingPacket`（版本 5，`map_scripting_packet.cc:37`，只接受 5）：保存/恢复全局环境（`write_global_env/read_global_env`）与 `__coroutine_registry`（通过 `kPersistentGlobals`）。
- **玩家经济摘要**（`Player::sample_statistics`）等派生态不存，读档后由周期命令 `CmdCalculateStatistics` 重新采样（自续约 30 s，`cmd_calculate_statistics.cc:28-31`）。

（下转 `DEEP_DIVE_economy_lua_network_part2.md`：§4 地图/寻路、§5 字段表、§6 tick/线程模型、§7 可迁移模式、§8 避坑清单、§9 端到端调用链、§10 差异/勘误、§11 常量总表、§12 未验证项。）
