# Widelands 二次深挖（第二部分）：地图/寻路、字段表、tick/线程模型、可迁移模式、避坑清单

> 接 `DEEP_DIVE_economy_lua_network.md`。锚点仍相对 `repos/13-widelands/`，`[推断]` 表示推断而非源码直证；`[计算]` 表示由源码公式手算的数值。

---

## 4. 地图与寻路（`src/logic/`）

### 4.1 `Field` 与 `Map` 的内存布局

- **`Map` 尺寸约束**：边长 64 到 512、步长 16（`src/logic/map.h:57-59` 的 `kMapDimensions`）。`width_`/`height_` 用 `int16_t` 存（`map.h:694-695`），`fields_` 是一个 `std::unique_ptr<Field[]>`（`map.h:710`），索引 `MapIndex = y * width + x`（`map.h:744-784` 的 `get_index`/`normalize_coords`）；坐标环绕由 `normalize_coords` 负责，因此寻路与邻接不用处理边界分支。地图是**扁平数组**，没有分块（chunk）/四叉树/空间哈希。
- **`Field`（`src/logic/field.h`）**：整结构 `#pragma pack(1)`，末尾有 `static_assert` 把大小固定为 `sizeof(void*)*2 + sizeof(RoadSegment)*3 + sizeof(DescriptionIndex)*3 + sizeof(uint8_t)*7`（`field.h:301-303`）。字段（`field.h:277-299`）：
  - `Bob* bobs`（该格上的单位**单向链表**头）、`BaseImmovable* immovable`（每个格最多一个不可移动物，如树/建筑/旗）；
  - `uint8_t caps`（当前建造能力）、`uint8_t max_caps`（按地形计算的原始建造能力）；
  - 三个 `RoadSegment`：`road_east`、`road_southeast`、`road_southwest`——六边形格子的三个“东侧方向”路（其余三个方向由邻居格的对应字段表示）；
  - `Height height`（`MAX_FIELD_HEIGHT=60`，`field.h:33`）、`std::atomic<int8_t> brightness`；
  - `std::atomic<OwnerInfoAndSelectionsType> owner_info_and_selections`，其中 `OwnerInfoAndSelectionsType = PlayerNumber`（本快照是 `uint8_t`）；`Border_Bit = digits - 1 = 7`、`Border_Bitmask = 1 << 7 = 128`、`Player_Number_Bitmask = 127`（`field.h:262-273`）；
  - `DescriptionIndex resources`（该格资源类型）、`ResourceAmount initial_res_amount`、`res_amount`；
  - `Terrains terrains`（一个格子的两个三角形地形，各一个 `DescriptionIndex`）。
  - **大小计算 [计算/推断]**：`RoadSegment` 是 `src/graphic/road_segments.h:24-31` 的无固定底层类型 `enum`（常见 ABI 下是 4 B `int`）。LP64 下：2 个指针 16 B + 3×`RoadSegment` 12 B + 3×`DescriptionIndex`（`uint16_t`）6 B + 7×`uint8_t` 7 B = **41 字节**；`#pragma pack(1)` 使编译器不插入填充，与 `static_assert` 的表达式一致。若编译器启用 `-fshort-enums` 则 `RoadSegment` 为 1 B，合计 32 B；32 位指针目标机上是 33 B。主报告表 6-1 把 `owner_info_and_selections` 写成 `std::atomic<PlayerNumber>（uint32）`、低 23 位玩家、bit23 border、高 2 位选择态，但本快照 `PlayerNumber` 是 `uint8_t`（`src/logic/widelands.h:36`），于是 `Border_Bit = digits - 1 = 7`、玩家掩码 127；**注释（`field.h:259-268`）确实仍说最高 2 位是 selection A/B，但实现只定义了 border 位（bit 7）与低 7 位玩家号，没有任何 selection 位的成员/方法**——注释与实现脱节（见 §10）。
- **地形/高度**：`kDefaultMaxFieldHeightDiff = 5`（`field.h:37`）是寻路默认允许的最大单步高差。

### 4.2 坐标、六方向与距离

- 六边形格子（尖顶/平顶的 Widelands 版式），六个方向 `WalkingDir`（`NORTH/EAST/SOUTHEAST/SOUTHWEST/WEST/NORTHWEST` 之类，见 `bob.h`/`walking_dir`），邻接通过 `Map::get_neighbour(fcoords, dir, &neighbour)` 与 `Map::get_fcoords(coords)`（含环绕）。
- **`Map::calc_distance(a, b)`**（`map.cc:1967-2025`）是带环绕的六边形距离（x 方向与 y 方向各自取 ± 环回的较小值后按六边形度量相加），用于：
  - 视线/半径检查（`find_reachable` 的 `radius`）；
  - 启发式 `calc_cost_estimate = calc_distance * 1800`；
  - 下界 `calc_cost_lowerbound = calc_distance * calc_cost(-8)`。
- 所有逻辑坐标都 `normalize_coords` 后再参与运算；`Coords` 的 `x`/`y` 是窗口内的整数，越界由环绕吸收，所以“对边”是连通的——这直接决定了寻路不能假设“地图边界是墙”。

### 4.3 移动代价：纯整数公式

源码注释（`map.cc:2037-2065`）明说“把公式整体乘以 `2*SLOPE_COST_DIVISOR` 以避免在游戏逻辑里用浮点”，这是跨平台确定性的关键约定。常量：
- `BASE_COST_PER_FIELD = 1800`（毫秒每格，平地）；
- `SLOPE_COST_DIVISOR = 50`；
- `SLOPE_COST_STEPS = 8`（坡度下限 -8）。
定义 `d(slope) = (slope + 8) * (slope + 7)`（`CALC_COST_D`，斜率小于 -8 时钳到 -8），则

`calc_cost(slope) = 1800 * (2*50 + d(slope) - d(0)) / (100)`，其中 `d(0) = 8*7 = 56`。

手算示例 `[计算]`：
| 坡度 Δheight | d(slope) | 100 + d(slope) - 56 | calc_cost（ms） |
|---|---|---|---|
| -8（下落 8） | 0 | 44 | 792 |
| -4 | (4)(3)=12 | 56 | 1008 |
| 0 | 56 | 100 | 1800 |
| +1 | (9)(8)=72 | 116 | 2088 |
| +5 | (13)(12)=156 | 200 | 3600 |
| +10 | (18)(17)=306 | 350 | 6300 |
- `calc_cost(coords, dir)`（`map.cc:2087-2100`）：取当前格与邻格高度差代入上式；
- `calc_bidi_cost(coords, dir)`（`2107-2120`）：`(calc_cost(Δ) + calc_cost(-Δ)) / 2`——用于“上下坡往返平均”的搜索（`Map::findpath` 的 `fpBidiCost` 标志，`map.h:222-226`；UI 画路线经常用它，避免路线偏好下坡）；
- `calc_cost(path, &fwd, &bwd)`（`2129-2151`）：一条路径的正向总和与反向总和，用于道路成本（`RoadBase` 的 `cost_[0]/cost_[1]`）与 Transfer 估算。
- 估值函数：`calc_cost_estimate(a,b) = calc_distance * 1800`（`map.cc:2037-2039`）假设全程平地；`calc_cost_lowerbound = calc_distance * 792`（`2044-2046`）是严格下界（最速下坡）。两个启发式都是 admissible 的；下界更紧但“离目标越近也只在落坡时才降”，`AStarEstimator` 用的是哪一个由具体搜索决定（`routeastar.h:175-187` 的 `AStarEstimator` 调 `map.calc_cost_estimate`；`Map` 的 A* 用 `calc_cost_lowerbound`，`map.cc:2361-2373`）。

### 4.4 `Map::findpath` 的完整步骤

签名（`map.h:492-498`）：`findpath(start, end, const CheckStep&, cost, path, flags = 0, persist = 0)`；`path` 是输出参数（`std::vector<Coords>` 或 `Path` 兼容类型），`flags` 低位 `fpBidiCost`；`persist` 是“允许探索的代价上限因子”（0 表示不设上限）。

算法（`map.cc:2254-2394`）：
1. **取 Pathfield 缓冲**：`pathfieldmgr_->allocate()`（`2295`），得到一整张与地图等大的 `Pathfield` 数组（内存池复用，见 §4.5）。
2. **初始化**：把起点 `Pathfield` 的 `cycle` 设为当前 cycle 值、`real_cost=0`、`estim_cost=calc_cost_lowerbound(start,end)`；`persist != 0` 时算出 `upper_cost_limit = persist * calc_cost_estimate(start,end)`（`2286-2291`）作为剪枝上限——超过就停（`persist` 是“别搜太远的”保护）。
3. **加锁**：进入循环前持 `MutexLock(MutexLock::ID::kPathfinding)`（`2294`）。这把锁保护的是 `pathfieldmgr_` 池与 `fields_` 上 `Pathfield` 的 `cycle/cookie` 字段；因为 `Pathfield` 状态是**嵌在共享数组里**的，同一张 Pathfields 不能同时被两个线程使用；锁会把整个地图的寻路串行化。
4. **open 队列**：`Pathfield::Queue open(wwWARE)`（`CookiePriorityQueue`；`ww` 参数对 `Pathfield` 其实不区分，`cost(ww)` 忽略 `ww`）；`push` 起点时把 `heap_cookie` 记为在队（`cookie.is_active()`）。队列是**二叉堆 + Cookie（位置索引）+ decrease_key**（`cookie_priority_queue.h:38-90`），`push` 与 `decrease_key` 都是 O(log n)。
5. **主循环**：`pop` 队首 `curpf`；若 `curpf->real_cost > upper_cost_limit` 或已到终点则 break；否则对六个方向依次展开：
   - **方向顺序去偏**：按 `(x + y) & 1` 在 `order1 = {NORTH, NORTHEAST, SOUTHEAST, SOUTH, SOUTHWEST, NORTHWEST}` 与 `order2`（`order1` 的反转或轮转，`2323-2325`）之间交替，避免“总是先走后一个方向”导致同一代价下出现系统性的方向偏好（对确定性本身不必要，但对对称地图上的观感/可复现路线有意义）。
   - **邻居合法性与 CheckStep**：取邻格（环绕）；若该邻格已在本轮“closed”（`cycle` 等于当前 cycle 且 cookie 不在队，`2336`——`Pathfield` 用 `cycle` 而不是 bool 标记“本轮访问过”，避免每轮清空整张表，见 §4.5）；调用 `checkstep.allowed(map, cur, neighb, dir, CheckStep::stepNormal)`（`2341-2346`），不允许就跳过；终点格允许 `stepLast` 之类由 CheckStep 内部处理。
   - **代价**：`new_cost = curpf->real_cost + (flags & fpBidiCost ? calc_bidi_cost : calc_cost)(coords, dir)`；若 `caps_sensitivity` 非零（某些调用把建造能力作为额外代价，`2349-2359` 附近），再加上按目标格 `caps` 算出的附加代价（建造能力越低越贵，用来让 AI 尽量避开难走的地形）。
   - **入队/松弛**：`ncycle = curpf->cycle`；若邻居的 `cycle != ncycle`（新格）则 `cycle = ncycle, backlink = reverse_dir(dir), real_cost = new_cost, estim_cost = calc_cost_lowerbound(neighbor, end)`，`open.push`；否则（本轮已发现过）若 `new_cost < neighbor.real_cost` 则更新 `real_cost`、`backlink`、`estim_cost` 并对已在队者 `decrease_key`（`2361-2373`）。
6. **结束**：若 `cur == end`，沿 `backlink` 从终点回溯到起点并反转得到路径（`Path`/vector），返回值 ≥0（或 `real_cost`）；否则返回 -1，但**即使失败也会把从 `cur`（最后弹出/最接近终点的节点）回溯出的部分路径写进 `path`**（`2377-2391`）——调用方（如 `Bob::start_task_movepath`）检查返回值 <0 再丢弃/重试，UI 的“走到某点”则会利用部分路径做“走到能走的最远处”。这一点常被忽略：**`path` 输出参数在失败时也可能非空**。

复杂度：最坏 O(V log V)（V=width*height 至多 262144 格，每格 6 边），启发式下界 792/persist 估值 1800 比约 0.44，A* 扩展量通常远小于全图；但全图上限 512×512 时一次远距离寻路仍可能弹出数万节点，`findpath` 在逻辑线程里是**同步阻塞**的——长距离寻路/大量单位同时移动的卡顿源（`Bob::start_task_movepath` 每次移动任务最多重试 3 次，`bob.cc:517-575`）。

### 4.5 `PathfieldManager`、`MapAStar` 与其它搜索

- **`Pathfield` 结构**（`pathfield.h:38-59`）：`Queue::Cookie heap_cookie`；`int32_t real_cost`；`int32_t estim_cost`；`uint16_t cycle`；`uint8_t backlink`。注释写“成员大小选得使结构为 16 字节且对齐”；但 `Cookie` 里只有一个 `CookieSizeType pos`（`std::vector<...>::size_type`，LP64 下 8 B），于是 8+4+4+2+1=19 B，按 8 字节对齐后 **24 B [计算/推断]**；“16 字节”只在 32 位 `size_t`（4 B）下成立（4+4+4+2+1=15 → 16）。即注释在 64 位构建上是过时的。
- **`Pathfields`**：`std::unique_ptr<Pathfield[]> fields`（与地图等大，按 `nrfields` 分配）；**`PathfieldManager`**（`pathfield.h:74-88`，实现 `pathfield.cc:38-64`）：
  - `allocate()`：在 `list_` 中找一个 `use_count() == 1`（没有调用方持有）的 `Pathfields`；找到则把它的 `cycle` 自增（`uint16` 回绕到 0 时调用 `clear()` 把整张表的 `cycle` 清零并把 `cycle` 置 1），返回一个新的 `shared_ptr<Pathfields>`；找不到则若 `list_.size() < 8` 新建一张，否则**抛异常 `"unbounded nesting?"`**（`pathfield.cc:38-57`）。因此最多同时存在 8 张 Pathfields = 同时 8 个嵌套/并发的寻路持有者；超过说明代码有递归寻路（在 `checkstep.allowed` 或在 `Functor` 回调里再次启 A*），会炸异常。
  - `clear()`（`59-64`）：把 `fields[i].cycle = 0`。
  - `cycle` 的语义：每轮搜索不动整张表，只靠一个 `uint16` 代数判断“本轮访问过没”；这样 O(1) 复用整张表，代价是恰好 65536 轮后必须全表清零一次（rare，`Economy::reset_all_pathfinding_cycles` 处理旗图那边同样的回绕）。
- **`MapAStarBase`/`StepEvalAStar`/`MapAStar`（`mapastar.h`）**：和 `Map::findpath` 同一套思路的模板——
  - `MapAStarBase`（`30-51`）持有 `Map&`、`Pathfields`、`Queue`、起终点与步进方向；
  - `StepEvalAStar`（`53-81`）是“步进估价器”：`conservative_` 默认 true（保守启发→用 `calc_cost_lowerbound`）、`estimator_bias_`（可加大/减小启发）、`swim_`（水上寻路开关）；
  - `MapAStar<T>`（`113-200`）：`push()` 初始化起点（`130-143`），`step()` 每调一次弹出一个节点并展开它的邻居（与 `findpath` 相同的 cycle/cookie 机制，`151-200`）。因为 `step()` 是**可逐步调用**的，它用于需要“分帧/可中断”的搜索场景（如 `RouteAStar` 的旗图搜索在 `check_splits` 里循环 step）。
  - **与 `findpath` 的区别**：`MapAStar` 是显式对象（可持有多轮状态、可逐步推进），`findpath` 是一次性跑完。二者共用 `PathfieldManager`，因此嵌套时仍受 8 张上限约束。
- **`Map::find_reachable`（`map.cc:1101-1138`）**：栈式 DFS（`std::vector<Coords>`）配一张 Pathfields、`checkstep` 和半径限制（`calc_distance(area, neighb) <= area.radius`），对每个可达格调用 `Functor`；持 `kPathfinding` 锁。用于 `buildcaps` 的可建判断、冲击波/范围效果等。
- **`Map::find_bobs`（`1197-1206`）/`find_immovables`（`1297+`）/`reachable_bobs`（`1220+`）**：都是在一个 `MapRegion` 的矩形/半径内逐格遍历 `field->bobs` 链表或 `field->immovable`，再回调与过滤（`FindBob` 等谓词，`map.h:89-140`）。**复杂度与格子数成正比**，没有空间索引加速。
- **`Map::calc_cost` 之外的“建造能力”**：`caps`/`max_caps` 在 `Field` 上（见 §4.1），地形变化/建筑落成时通过 `Map::recalc_for_field_area` 等（[读码] 未逐行核对其行号，见 §12 未验证项）重算；`Player::get_buildcaps`（`player.cc:558-582`）结合领土（border 位）、地形、建筑与资源返回可建类型位图。

### 4.6 `CheckStep` 族（可插拔的通行判定）

`src/logic/map_objects/checkstep.h:34-97`：基类 `CheckStep` 用 `std::shared_ptr<Capsule>` 保存不同子类的配置（避免虚表/多份类层次？实际是 `Capsule` + 回调/枚举切换的轻量封装）；子类（`h:99-210`）：
- `AlwaysTrue`（`99`）——不做限制；
- `And`（`116`）——组合两个 CheckStep；
- `Default`（`137`，`cc:82-100`）——最常用：按 `swim`（是否允许水）、`max_with_slope`/`max_field_height_diff`（默认 `kDefaultMaxFieldHeightDiff=5`）、`buildcaps` 需求（`CheckStep::stepFirst` 时检查目标格能否容纳）、`movecaps`（单位的移动能力，树木/建筑阻挡）等组合判定；
- `Ferry`（`154`）——船/渡船专用；
- `WalkOn`（`171`，`cc:191-218`）——按地形类别（是否在可走地形上）判定；
- `Road`（`192`，`cc:227-253`）——修路时用：只允许已经满足修路要求的方向/地面（会查 `road_east/southeast/southwest` 记录与地形）；
- `Limited`（`210`）——限制到某块区域（`hide`/`unhide` 集合）。
`checkstep.cc` 中有一条很重要的注释（`CheckStep::Limited` 一带）：并行模拟（parallel simulation）下 `allowed` 的调用顺序无关是必须的——说明这些判定不允许有副作用/依赖调用次序的缓存。`CheckStep` 的回调（`enum Callback`：`stepFirst`/`stepNormal`/`stepLast`）驱动 `Default` 在不同阶段做不同检查（首步/中间/末步）。

### 4.7 `Bob` 移动的失败重试

`Bob::start_task_movepath`（`bob.cc:517-575`）调 `map.findpath` 最多 3 次：`550` 正常参数 → `556` 带“忽略阻塞”的重试（`BlockedTracker`，避免围着同一个堵塞物转）→ `562` 带“禁用”标志的最终重试；每次失败把堵路的对象计入 tracker，第三次还不行就放弃（返回 false 让 worker 的 task 失败/重试）。`Bob::State` 保存 `path`/`route`（`bob.h:203-209`，`395-420` 的 Loader/LoadState）：**单位的移动路径会随存档保存**（`bob.cc:1126-1127` 读 route、`1154-1155` 读 `load_pointers`、`1246-1248` 写），与 `Transfer` 路线“不存、每步重算”相反（§1.7）。这一差异很重要：单位行走路径是状态的一部分（读档靠它继续走），所以 `Bob` 的路径每段都有明确的步数/文件字段；而经济 Transfer 的路线是纯派生数据。

### 4.8 旗图 A*：`RouteAStar` / `Router` / `RoutingNode`

- **图在哪**：旗图的边与代价不显式存边表，而是每个 `Flag` 通过 `get_neighbours()`（`flag.cc:282-316`）即时枚举：`roads_`（六方向各一条 `RoadBase*`）、`building_`（建筑内建“路”）、PortDock 的水路。`RoutingNode`（`routing_node.h:58-106`）是**嵌在每个 Flag/建筑成员里**的寻路状态：`mpf_cycle_ware_`/`mpf_cycle_worker_`（区分双经济的两套 cycle）、`mpf_cookie_ware/worker_`（堆内位置）、`realcost`、`backlink`、`estimate` 等（`routing_node.h:66-76`）；`Neighbour`（`35-49`）是“邻居 + 代价 + 方向”。
- **`Router`**（`economy/router.h/.cc`）：每个 `Economy` 一个 `Router`。`assign_cycle()`（`router.cc:34-42`）自增 cycle 并在回绕时调 `Economy::reset_all_pathfinding_cycles`（清零所有旗的对应 cycle）；`find_route(start, start_node, end, ww, cost_cutoff)`（`65-91`）是带 `cost_cutoff` 的 A*（给了上限就剪枝）；`find_nearest(...)`（`111-137`）是**多源 Dijkstra**（从一组起点找最近目标，用在 `find_closest_warehouse` 等）。
- **`RouteAStar`**（`routeastar.h:30-197`、`routeastar.cc:29-68`）与 `MapAStar` 结构相似但操作对象是 `RoutingNode`：`push()`（`102-134`）压起点；`step()`（`136-169`）弹出并沿 `get_neighbours()` 展开，用 `mpf_cookie_*` 做堆内位置、`mpf_cycle_*` 做“本轮访问过”；`AStarEstimator`（`175-187`）的启发式是 `map.calc_cost_estimate(flag.coords, target.coords)`；`AStarZeroEstimator`（`193-197`）恒 0（退化成 Dijkstra，用于 `check_splits` 有多端断开与 `find_nearest`）。`RouteAStar::routeto`（`routeastar.cc:38-49`）在到达后沿 `backlink` 倒序 `insert_as_first` 组装 `Route`。
- **并发约束**：`routeastar.h:66-67` 的注释明确“impossible to have two RouteAStar instances running concurrently”（因为状态写在 `RoutingNode` 里，互不共享游标）；`Router::find_route`/`find_nearest` 通过每次 `assign_cycle()` 解决跨调用污染。单个搜索对象非线程安全，但经济全在逻辑线程，故无问题。
- **`Route`**（`economy/route.h/.cc`）：`std::vector<OPtr<Flag>> route_` + `cost_`；`init`、`get_flag(i)`、`trim_start`/`truncate`（Transfer 在路过某旗时裁掉已走部分）、`insert_as_first`；存档 `save/load` 用 `Route::save/LoadData`（`route.cc:113-121` 等）。**`Route::load_pointers` 的疑似 bug**（`route.cc:99-108`）：
  ```cpp
  for (uint32_t i = 0; i < data.flags.size(); ++i) {
      uint32_t const flag_serial = data.flags.size();   // 应为 data.flags[i]
      ...
  }
  ```
  若 `data.flags` 非空，所有元素都会被解析成**同一个 serial（即 flags.size() 这个数）**，通常 `mol.get<Flag>` 会抛异常；若为空循环不执行。这段代码在 `Bob::route` 的存档读取路径上（`bob.cc:1154-1155` 的 `load_pointers`），即**带路径的 Bob 读档**会走到它。是否真被触发取决于 `Route::load_pointers` 的调用频率与 `Route::save` 的格式（`route.cc` 113-121）——至少这是一处明确与“按索引取 serial”意图不符的代码，值得当作 bug 记录（§8、§10 提及）。

### 4.9 关于“分区”的负面结论：Widelands 没有空间分区

任务书问“寻路实现与分区”。通读 `map.h/.cc`、`pathfield.h/.cc`、`routeastar.*` 后可以给出**否定回答**：
1. 地图只是 `Field[]` 平铺数组（`map.h:710`），坐标直接算下标；没有 chunk/quadtree/grid-bucket。
2. 实体查询（`find_bobs`/`find_immovables`）逐个格遍历 `MapRegion` 内所有格的 bobs 链表/immovable 字段（`map.cc:1197-1206, 1297+`），O(区域格数 × 局部对象数)；全局按 serial 找对象用 `ObjectManager` 的 `unordered_map<Serial, MapObject*>`（`map_object.h:396-429`；`OPtr`/`ObjectPointer` 只是存 serial 再查表，`map_object.h:435-515`）。
3. 唯一的“分区”是**经济 district**：`Economy::recalc_districts`（`economy.cc:1251-1282`）做一次多源 Dijkstra——所有仓库作为源，按 `Router::find_nearest` 依据旗图代价划分 Voronoi 区，每个 `Flag` 的 `district_center_[2]`（`flag.h:219-222`）记录该旗所属区（按 ware/worker 各一个）的仓库；`nr_districts_ = warehouses_.size()`。它服务于库存政策与 `same_district` 判断（`economy.cc:1246-1249`），**不用于寻路加速**。`recalc_districts` 在每次 `balance` 里重算（`economy.cc:1382`），仓库增删/路网改变后自动更新。
4. 旗图寻路在最坏情况下也是对整张旗图跑 A*（`Router::find_route`），没有任何层级（如“大区 → 细节”）；这也是为什么 `find_best_supply` 有 `possible_flags_` 暂存、两遍扫描与 `dist/2` 阈值等工程化折衷（§1.4）。

### 4.10 两种 A* 的对比

| 维度 | `Map::findpath` / `MapAStar`（格图） | `RouteAStar` / `Router`（旗图） |
|---|---|---|
| 顶点 | `Field`（宽度×高度） | `Flag`（外加建筑/港口节点） |
| 状态存哪 | 共享 `Pathfield[]`（PathfieldManager 池，最多 8 张） | 嵌在 `Flag` 的 `RoutingNode` 成员里 |
| 边生成 | `Map::get_neighbour` + `CheckStep::allowed` | `Flag::get_neighbours`（路/建筑/港口；含拥堵项） |
| 边代价 | `calc_cost`/`calc_bidi_cost` + caps 敏感项 | 路/建筑成本 + 拥堵；ware 与 worker 可不同（水路仅货物） |
| 启发式 | `calc_cost_lowerbound`（下界）或 `calc_cost_estimate` | `AStarEstimator`（`calc_cost_estimate`）或 0 |
| cycle | `Pathfield.cycle`（uint16，65536 回绕清表） | `RoutingNode.mpf_cycle_ware/worker`（回绕时 `reset_all_pathfinding_cycles`） |
| 锁 | `MutexLock::kPathfinding` | 无单独锁（经济在逻辑线程） |
| 可中断 | `MapAStar::step()` 可逐步 | `RouteAStar::step()` 可逐步 |
| 失败输出 | 返回 -1，但输出部分路径 | 返回则路由树/`Route` 不完整或为空，由调用方判断 |
| 额外 | `persist` 上界剪枝、方向交替去偏、`fpBidiCost` | `cost_cutoff` 剪枝、多源 `find_nearest`、econ 双 cycle |

---

## 5. 关键数据结构字段表

> 只列源码直证的字段；括号内为定义锚点。类型以本快照为准，不逐字复制注释。

### 5.1 经济域

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `Economy` | `serial`, `owner`, `flags_`(vector<Flag*>), `wares_or_workers_`(WareList), `warehouses_`, `nr_districts_`, `type_`(WareWorker), `requests_`(vector<Request*>), `supplies_`(SupplyList), `possible_imports_`, `possible_supplies_`, `possible_flags_`, `seen_flags_`(set<Flag*>), `target_quantities_`, `router_`, `split_checks_`(vector<pair<OPtr<Flag>,OPtr<Flag>>>), `request_timerid_`, `options_window_`, `soldier_prototype_`(static) | `economy.h:264-303` |
| `TargetQuantity` | `Quantity permanent; Time last_modified` | `economy.h:107-110` |
| `NoteEconomy` | `Serial old_economy; Serial new_economy; enum class Action { kMerged, kDeleted }; Action action` | `economy.h:47-58` |
| `PendingWare` | `WareInstance* ware; bool pending; int32_t priority; OPtr<PlayerImmovable> nextstep` | `flag.h:208-213` |
| `Flag` | `district_center_[2]`, `building_`(Building*), `roads_[WalkingDir::LAST_DIRECTION]`(RoadBase*), `ware_capacity_{8}`, `ware_filled_{0}`, `wares_`(PendingWare*), `always_call_for_flag_`, `capacity_wait_`(deque<OPtr<Worker>>), `flag_jobs_`(list<FlagJob>), `act_pending_`, `kMaxTransferPriority=16` | `flag.h:182, 216-240` |
| `Request` | `type_`, `target_`(PlayerImmovable&), 4 个类型化 target 指针（building/productionsite/warehouse/constructionsite）, `economy_`, `index_`, `count_`, `exact_match_`, `callbackfn_`, `required_time_`, `required_interval_`, `last_request_time_`, `transfers_`(TransferList), `requirements_`(Requirements) | `request.h:137-163` |
| `Supply`（接口） | `get_position`, `is_active`, `provider_type`, `has_storage`, `get_ware_type`, `send_to_storage`, `nr_supplies`, `launch_ware`, `launch_worker` | `supply.h:51-112` |
| `InputQueue` | `owner_`, `index_`, `max_size_`, `max_fill_`, `type_`, `consume_interval_`, `request_`, `callback_fn_`, `callback_data_` | `input_queue.h:260-284` |
| `SupplyList` | 容量/数组（swap-pop 删除；注释警告迭代顺序须平台无关） | `supply_list.h:51`；`supply_list.cc:32-60` |
| `Route` | `route_`(vector<OPtr<Flag>>), `cost_` | `route.h:39-73` |
| `RoutingNode` | `mpf_cycle_ware/worker`, cookie, `realcost`, `backlink`, `estimate`（每旗内嵌） | `routing_node.h:58-106` |

### 5.2 生产与仓库域

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `Warehouse` | `desired_soldier_count_`, `attack_target_`, `soldier_control_`, `soldier_request_manager_`, `next_swap_soldiers_time_`, `supply_`(WarehouseSupply*), `ware_policy_`/`worker_policy_`(vector<StockPolicy>), `warehouse_name_`, `incorporated_workers_`(map<DescriptionIndex, vector<OPtr<Worker>>>), `next_worker_without_cost_spawn_`, `next_stock_remove_act_` 等 | `warehouse.h:300-360` |
| `StockPolicy` | `kNormal=0, kPrefer=1, kDontStock=2, kRemove=3` | `warehouse.h:89-115` |
| `PlannedWorkers` | `DescriptionIndex index; Quantity amount; std::vector<Request*> requests` | `warehouse.h:308-319` |
| `ProductionSite::State` | `const ProductionProgram* program; size_t ip; ProgramResult phase; uint32_t flags`（`kStateFlagIgnoreStopped=1`, `kStateFlagHasExtraData=2`）；`ObjectPointer objvar; Coords coord` | `productionsite.h:463-481` |
| `ProductionSite::WorkingPosition` | `worker`(OPtr<Worker>)、经验/训练等级等（见源码） | `productionsite.h:362-368` |
| `ProgramResult` | `kNone=0, kFailed=1, kCompleted=2, kSkipped=3` | `program_result.h:26` |
| `Industry`/统计 | `kStatisticsEntireDuration=5min`、`kStatsDurationCap=180s`、滑动统计 | `productionsite.cc:1366-1380` |
| 队列 | `WaresQueue`（填充、consume_interval，`set_filled` 记账经济）；`WorkersQueue`（填充、max_fill、extract_worker） | `wares_queue.cc:94-112`；`workers_queue.cc:117-180` |

### 5.3 数据驱动与 Lua 域

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `DescriptionManager::RegisteredObject` | 对象类型、`script`（init.lua 路径）、属性、`loaded` 标记等 | `description_manager.h:106-130` |
| `NoteMapObjectDescription` | `name`, `LoadType{kObject, kAttribute}`, `allow_failure` | `map_object_type.h:91` |
| `LuaCoroutine` | `lua_State* state_`(thread), `idx_`(luaL_ref 索引), `nargs_`(遗留/未初始化), `ninput_args_`, `nreturn_values_`, `status_`(DONE=0 / YIELDED=LUA_YIELD), textdomain 栈；`kReferenceTableName="__coroutine_registry"` | `lua_coroutine.h:36-77`；`lua_coroutine.cc:34` |
| `LuaTable` | 读 Lua 表的封装；`get_coroutine` 自动把 function 包装成 thread | `lua_table.h:210-230` |
| `LuaGame`（`wl.Game()`） | `launch_coroutine`, 速度/暂停相关方法、`time` 等属性 | `lua_root.cc:89-115, 445-462` |
| 全局持久化 | `kPersistentGlobals`；`persist_object`/`unpersist_object`；`write_global_env/read_global_env` | `persistence.cc:156,216,260`；`logic.cc:183-257` |

### 5.4 网络与确定性域

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `NetworkTime` | `time_`(本地游戏时间), `networktime_`(对端时间), `latency_`(平滑延迟) | `network.h:96-116` |
| `CmdQueue` | 65536 桶的 `cmds_`、`ncmds_`、`nextserial_`；`CmdItem` 比较 `(duetime, category, serial)`；桶内优先队列 | `cmd_queue.h:28, 51-73, 94-95` |
| `CmdItem` 类别 | 三类（逻辑命令/玩家命令/其他，`cmd_queue.h:51` 的枚举） | `cmd_queue.h:51` |
| `GameHostImpl` | `clients`, `pseudo_networktime_`, `committed_networktime_`, `waiting`, `networkspeed`, `time`(NetworkTime), `syncreport_pending`, `syncreport_time`, `syncreport_arrived` 等 | `gamehost.cc:274-330` |
| `GameHost::Client` | 玩家号、网络连接、`desired_speed`、`time`、`syncreport` 等 | `gamehost.cc:252-271` |
| `GameClientImpl` | 本地玩家号、连接、`time`(NetworkTime)、`server_is_waiting`、`lasttimestamp`、`realspeed` 等 | `gameclient.cc:64-120` |
| `SyncWrapper` | 当前 MD5（`md5_`）、日志 `.wss`、32 字节 excerpt（`kExcerptSize=32`）、`counter_`、磁盘余量检查（`kMinimumDiskSpace=256MB`、16 MB 刷写阈值） | `game.h:475-508`；`game.cc:140-182` |
| `SyncEntry` 种类 | `kDesync=0x14, kDestroyObject=0x24, kProcessRequests=0x36, kHandleActiveSupplies=0x44, kStartTransfer=0x58, kRunQueue=0x68, kRandomSeed=0x74, kRandom=0x84, kCmdAct=0x95, kBattle=0xA8, kBobSetPosition=0xB8` | `game.h:70-114` |
| `RNG` | `state0`, `state1`（64 位）、`rng_sbox[256]`；`kRngSaveMagic=0xf0057763` | `random.h:31-54`；`random.cc:27-104` |
| 回放 | `kReplayMagic=0x2E21A102`, version 4, `pkt_end=2, pkt_playercommand=3, pkt_syncreport=4`; `kReplaySyncInterval=200ms` | `replay.cc:53-56`；`cmd_replay_sync_write.h:26` |
| 协议 | `NETWORK_PROTOCOL_VERSION=33`; `SYNCREPORT_INTERVAL=1000`, `CLIENT_TIMESTAMP_INTERVAL=500`, `SERVER_TIMESTAMP_INTERVAL=100`; `NETCMD_*`（见 §3.3） | `network_protocol.h:30-487` |

### 5.5 地图与寻路域

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `Field` | `bobs`, `immovable`, `caps`, `max_caps`, `road_east/road_southeast/road_southwest`, `height`, `brightness`, `owner_info_and_selections`, `resources`, `initial_res_amount`, `res_amount`, `terrains` | `field.h:277-299` |
| `Field` 位定义 | `Border_Bit = 7`, `Border_Bitmask = 128`, `Player_Number_Bitmask = 127` | `field.h:262-273` |
| `Pathfield` | `HeapCookie`(size_t pos), `real_cost`, `estim_cost`, `cycle`(uint16), `backlink`(uint8) | `pathfield.h:38-59` |
| `PathfieldManager` | `list_`(最多 8 张 `shared_ptr<Pathfields>`), `allocate()`, `clear()`；回绕时 `cycle` 归零 | `pathfield.h:74-88`；`pathfield.cc:38-64` |
| `Map` 字段 | `width_`, `height_`(int16), `fields_`(Field[]), `pathfieldmgr_`, 其它 | `map.h:690-734` |
| `CheckStep` 族 | `AlwaysTrue`, `And`, `Default`, `Ferry`, `WalkOn`, `Road`, `Limited`（`Capsule` 存参） | `checkstep.h:34-210` |
| `Bob::State` | `path`/`route` 等移动状态；行走路径随存档保存 | `bob.h:203-209, 395-420` |
| 对象查找 | `ObjectManager`(unordered_map<Serial, MapObject*>), `ObjectPointer`, `OPtr` | `map_object.h:396-515` |

---

## 6. Tick 顺序与线程模型

### 6.1 线程清单

| 线程 | 来源 | 职责 | 证据 |
|---|---|---|---|
| initializer/UI 线程（主线程） | `WLApplication` 事件循环；`Panel::do_think/do_run` | SDL 事件、渲染（`do_redraw_now`，30 FPS 上限 `kMaxFPS=30`）、UI 逻辑 `do_think()`（持 `kObjects`）、接收/执行 `NoteThreadSafeFunction` | `panel.cc:374-375, 420-445` |
| logic 线程 | `Panel::logic_thread()` | 循环：若当前 modal 面板带 `pf_logic_think` 且自旋锁空闲，拿 `kLogicFrame` 锁调 `m->game_logic_think()`（UI::InteractiveBase 里最终 `egbase().think()`）；异常经 `NoteThreadSafeFunction` 转交主线程；每轮 `SDL_Delay(kGameLogicDelay=50 ms)` | `panel.cc:200-241`；`interactive_base.cc:902-946` |
| asio 网络线程 | `BufferedConnection` 的 `asio_thread_` | 收发 socket 数据、派发到队列；`GameHost/GameClient` 的 `handle_network` 又通过 `NoteThreadSafeFunction::instantiate` 在**主线程**同步执行（logic 线程等待） | `bufferedconnection.h:330`；`gamehost.cc:663` |
| 音频等 | 未深挖 | — | — |

要点：**“逻辑线程”与“UI 线程”是两套循环，通过一把大锁 `kObjects` 与 Note 系统协作**。UI 主循环每帧 `do_think()` 拿 `kObjects` 持有一段（`panel.cc:427-434`，源码自己写 TODO 说“overbroad locking…should be refined”，并指出由于 Lua plugin timers 在 UI 线程执行动作，所有 Lua 入口都必须先 kObjects 再 kLua，否则不同锁序会死锁）；logic 线程每 50 ms 醒来跑 `game_logic_think()`（`egbase().think()` → `Game::think()`）。**不是固定 50 ms 步长**：`Game::think` 用 `ctrl_->get_frametime()`（控制器按真实时间算出的毫秒差）驱动 `cmdqueue().run_queue(Duration(frametime), ...)`——所以逻辑推进量取决于上一帧到现在实际过了多少真实时间，又被 `real_speed` 缩放与 `frametime ≤ 1000` 钳制。

### 6.2 一次逻辑帧里发生什么

`Game::think()`（`game.cc:871-892`）：
1. 排空 `pending_player_commands_`：每条在 `kCommands` 锁下 `do_send_player_command`（若 duetime ≤ 当前时间就 +1；随后 `ctrl_->send_player_command`，即单机直接入队、主机广播+入队、客户端发主机）。注意 `do_send_player_command` 的注释说明“此刻命令尚未分发，所以若多线程导致 duetime 落在过去，可以安全地顺延”。
2. `ctrl_->think()`（各控制器不同，见 6.3）。
3. 若 `state_ == gs_running`：
   - `cmdqueue().run_queue(Duration(ctrl_->get_frametime()), get_gametime_pointer())`——从当前 gametime 起逐毫秒推进，执行所有到期命令；
   - `savehandler_.think(*this)`（自动保存）。
   - 源码在 `cmdqueue().run_queue` 上方留了 TODO：**“何时保存取决于电脑速度与 fps，这对场景和回归测试非常糟糕”**（`game.cc:878-884`）——这是官方承认的确定性问题（自动保存的时机不受模拟时间约束）。
4. `Game::run`（`game.cc:614-829`）本身不做 tick 循环：它初始化世界（生成地图/读取存档、init_newgame、`create_default_infrastructure`、`postload_addons`、`sync_reset`），`state_ = gs_running`（`778`），先 `think()` 一次（加载界面消失前），然后**把控制权交给 UI 的模态循环** `get_ibase()->run<UI::Panel::Returncodes>()`（`789`）；模态循环里由 UI 线程的 `game_logic_think`（logic 线程触发）反复调 `Game::think`。

### 6.3 四种控制器对比（`GameController`）

| 控制器 | `think()` | `send_player_command` | 备注 |
|---|---|---|---|
| `SinglePlayerGameController` | frametime 钳 0..1000 ms，乘 `real_speed()/1000`；AI 只在 `is_loaded()` 时 think | `pc->set_cmdserial(++player_cmdserial_)` 后直接 `enqueue_command` | `single_player_game_controller.cc:49-112` |
| `GameHost`（多人主机） | 先 `handle_network`（经 `NoteThreadSafeFunction` 在主线程同步执行）→ 排空本地 pending → 推进 `pseudo_networktime`（按 `networkspeed`）→ `time.think(real_speed())` → 把 committed 钳到 pseudo → 心跳（100 ms 广播 TIME + `committed_network_time` + `check_hung_clients`）→ AI think | 入 `pending_player_commands_`；`do_send_player_command` 时 duetime = committed+1、广播、本地入队、committed+1 | `gamehost.cc:662-721` |
| `GameClient`（多人客户端） | `handle_network` → 排空本地 pending（`do_send_player_command` 只发主机不本地入队）→ 若 `realspeed==0` 或 `server_is_waiting` 则 `time.fastforward()` 否则 `time.think(realspeed)` → 按 500 ms 间隔或“等待中追平”发 TIME | 检查 `sender == 本地玩家号` 后发 `NETCMD_PLAYERCOMMAND`，`delete pc`；等待主机回显入队 | `gameclient.cc:399-454` |
| `ReplayGameController` | 读真实时间差（钳 0..1000）× speed；`time_ = gametime + frametime`；从 `ReplayReader::get_next_command(time_)` 取出到期的命令入队；回放结束时入 `CmdReplayEnd` | 抛异常（回放中不允许玩家命令） | `replay_game_controller.cc:33-70` |

### 6.4 锁、Note 与跨线程边界

- 锁 ID 全集（`src/base/mutex.h:36-57`）：`kLogicFrame`, `kObjects`, `kCommands`, `kMessages`, `kPathfinding`, `kIBaseVisualizations`, `kI18N`, `kLua`, `kLog`。
- 锁序约定（源自 `panel.cc:427-434` 的 TODO 注释）：`kObjects` 在 `kLua` 之前；`LuaCoroutine::resume` 与 `LuaInterface::interpret/run_script` 都照此拿（`lua_coroutine.cc:80-84`、`lua_interface.cc:93-106`）。`MapObjectProgram::do_run_script` 只拿 `kLua`（`map_object_program.cc:501-523`）——如果它在没有先持 `kObjects` 的上下文被调（例如逻辑线程调用生产程序 `script` 动作时通常逻辑线程可能已持 kObjects？不一定），就与上述锁序冲突，属于 [推断] 隐患（§8）。
- **`NoteThreadSafeFunction::instantiate(fn, wait, …)`**（`multithreading.h:107-162`）：把 `fn` 放到主线程的 Note 队列里执行；`wait=true` 时调用线程阻塞等待（`SDL_Delay(2)` 轮询，`multithreading.cc:107-162`），且等待期间**借用/释放调用者已持有的锁**（源码的“锁借用”机制，`129-146`），避免主线程执行 `fn` 时因需要 `kObjects` 而死锁。所有跨线程“请主线程做点事”的路径（网络收发、错误弹窗、UI 更新）都走这里。
- Note 系统（`Notifications::publish`）：`NoteEconomy`/`NoteMapObjectDescription`/`NoteThreadSafeFunction` 等；`Panel::handle_notes`（`panel.cc:243-257`）在主线程消费。跨线程的 UI 更新（如经济窗口刷新）依靠“通知→主线程”的方式，而不是直接调用 UI 对象。

### 6.5 确定性时间线（从启动到第一帧）

1. 主机 `run_callback` 生成 `rng_seed = RNG::static_rand()`，广播 `NETCMD_LAUNCH(seed, addons, naming lists)`，调用 `game_->logic_rand_seed(rng_seed)`（`gamehost.cc:506,564`）；客户端在 `do_run` 读同一 seed 并 `logic_rand_seed`（`gameclient.cc:315`）。
2. `init_newgame`（或 `init_savegame`）：载入地图/初始存档；`init_newgame` 执行 `win_condition` 脚本：`init` 协程立即 resume、`func` 协程入队 `gametime+100`（`game.cc:428-436`）。
3. `Player::create_default_infrastructure`：执行 `initialization.script`，`func` 协程入队 `gametime`（`player.cc:240-244`）。
4. `Game::run`：`CmdCalculateStatistics` 等 `GameLogicCommand` 排入（`game.cc:702-718`），`sync_reset()`，`state_=gs_running`，`think()` 一次，释放模态循环。
5. 主机/客户端各自 `time` 初始化：`pseudo = committed = gametime`（`gamehost.cc:617-627`）。
6. 之后每个逻辑帧：`Game::think` → `ctrl_->think` → `run_queue(frametime)`。主机每 100 ms 广播 `NETCMD_TIME`；每秒（`committed - syncreport_time >= 1000`）发起一次同步报告；客户端每 500 ms 回时间戳。
7. 命令被执行时的随机数全部来自 `game.logic_rand()`（Lua `math.random` 亦已重定向，§2.3）；`Game::logic_rand` 每次消耗在同步流写 `kRandom`（`game.h:114` 的 `0x84`）。
8. 同步：`request_sync_reports` → 所有 peer 在 `syncreport_time` 执行 `CmdNetCheckSync`，回调里取 `get_sync_hash()`；主机比对 MD5（`gamehost.cc:2105-2180`）。

---

## 7. 可迁移到自研 WorldBox-like 的模式

> 场景设定：WorldBox-like = 自上而下的单机（可含多人/分享）世界模拟，大量 agent/物件、神祇级操作、实时运行、需要可复现/可回放/可模组。Widelands 的很多做法是“为 1999 年的 RTS 时代设计”，下文区分 **Must（强烈建议）**、**Should**、**Nice**，以及 **不要照抄**。

### 7.1 Must

1. **单线程确定性模拟 + 命令队列（输入 → 命令 → 定序执行）**。把玩家操作（生成生物、放火、地形笔刷）封装成可序列化命令，统一在模拟线程按 tick/时间执行；UI 只投递命令、读快照。Widelands 的 `CmdQueue`/`send_player_command` 是完整范本（§3.1–3.2）：网络层决定 duetime（主机权威），本地只负责排队执行。
2. **逻辑随机数单例且可记录**。一个 `logic_rand()` 供所有模拟逻辑（包括脚本层）使用，`static_rand()` 只用于种子；每次消耗可写入同步流/回放日志。Widelands 把 Lua 的 `math.random` 重定向到 `logic_rand`（`logic.cc:139-150`）这一点尤其值得学：**模组脚本不能绕开确定性 RNG**。
3. **数据驱动内容 + 按需加载**。对象定义拆成“注册表（register）+ 定义（init）”，以名字/属性索引懒加载（`DescriptionManager`，§2.2）。WorldBox-like 的“物种/建筑/科技/法术”配置可借鉴：启动时只登记名字与标签，首次引用才解析；属性索引让“引用一棵树”自动加载所有树。先不做加载顺序的复杂性——至少要保证**注册顺序确定**（否则注册表迭代序会污染模拟）。
4. **把“生产/行为”写成 DSL 而不是硬编码 if-else**。Widelands `ProductionProgram` 的动作列表 + `State{program, ip, phase}` 栈 + 失败冷却（§1.8）可以直接映射成 WorldBox-like 的“建筑配方/生物 AI 行为表”：`consume → callworker(sleep 20s) → produce`，`return` 条件查询库存，`script` 留给模组。失败/跳过的 program 记入 `failed_skipped_programs_`，避免每帧重试——简单有效。
5. **时间化脚本用协程 + “绝对唤醒时间”**。而不是每 tick 轮询 `if now > t`。Widelands 的 `sleep(t)` yield 出 `game.time + t`，由 `CmdLuaCoroutine` 在目标时刻重排（§2.4）。在自研引擎里这等价于“脚本调度器 + 最小堆定时器”；关键设计是**时间用游戏逻辑毫秒、不用真实时间**（避开 `ticks()` 那种坑）。
6. **寻路代价用整数、统一函数、可缓存**。`calc_cost(slope)` 的纯整数公式（§4.3）消除了浮点跨平台差异；把代价函数集中在一个可配置表里，以后改地形/AI 都只改一处。

### 7.2 Should

7. **需求-供给-任务三段式（简化版经济）**。如果 WorldBox-like 需要“资源建筑/搬运”而非纯生成，不必照搬旗-路图（太重）。可迁移的是：`Request(count, priority, required_time)`、`Supply(provider)`、`Transfer` 三段分离 + **200 ms 节流的批处理决策**（`balance` 六阶段）+ **优先级老化与确定 tie-break（pairid）** + **幂等的每步重算路线**（`Transfer::get_next_step` 重新寻路；失败自动触发连通分量重检）。如果地图不是旗/路而是网格，可以用“最近仓库 + 流场/缓存路网”替代 `find_best_supply` 的两遍扫描与 Dijkstra。
8. **双经济（按运输通道分图）**。若存在“只有货物能走水路/传送带、生物不能”的情况，把图拆成两套连通分量（`ware_economy`/`worker_economy`）比给每条边加条件判断清晰得多；Widelands 的 `get_neighbours` 对 worker 跳过 waterway（`flag.cc:289-291`）就是最小实现。
9. **延迟分裂 + 即时合并**。动态图连通性维护：合并便宜（小并大），分裂昂贵（要搜索）→ 把“可能的断开”排队、延后校验。WorldBox-like 若允许玩家随意拆墙/断路，直接套用；若地图静态，则不需要。
10. **同步哈希 + 周期比对 + 现场保存**。`SyncWrapper` 的 `.wss`（全量同步流）+ `.wse`（分歧摘录）+ 每秒一次 MD5 比对 + 不匹配立即断连并留证（§3.5）是“多人模拟游戏找 desync”的成熟做法；单机回放也受益（回放里 200 ms 同步一次，`CmdReplaySyncWrite`）。自研项目即便不开多人，也应保留**确定性校验哈希**（回归测试/回放校验）。
11. **输入延迟与速度协商（主机权威 + 弹性追赶）**。`NetworkTime::think` 的 `speedup = latency/3 or delta/8`（§3.4）不是 lockstep，允许客户端轻微超前后平滑追赶；卡死时“暂停所有人等落后者 fastforward”，而不是要求 lockstep 同步确认。对“多人协作沙盒”比“多人 RTS”更适合。注意其中的两级追赶（`latency > 10*delta` 用 1/3，`latency > delta` 用 1/8）可以简化成“落后越多追得越快、且不超过对端时间”。
12. **A* 的实现细节**：方向顺序按奇偶交替去偏（`order1/order2`）、可插拔 `CheckStep`、`persist` 上界剪枝、`CookiePriorityQueue` 的 decrease_key、`cycle` 代数避免清表、失败仍返回部分路径。若格子规模很大（WorldBox-like 常见 512×512 以上），应在此之上加**分层寻路/流场/路径缓存**（Widelands 的 Transfer 每步重算路线在 512² 地图上代价不小，见 §8）。

### 7.3 Nice

13. **`DescriptionManager` 的属性按需加载**（`attrib:tree` 触发加载所有树）——对“模组内容量巨大、启动要快”的场景有用，但首版可以省略。
14. **生产程序里的 `script=` 与 `call`**：给模组留同步 Lua 钩子（注意锁序与耗时——Widelands 这里自己也埋了隐患）。
15. **回放文件 = 初始存档 + RNG 状态 + 命令流**（§3.7）。比“事件日志重放”更稳健，因为初始状态是精确快照；但要求存档是确定性的。Widelands 还用“把刚存的档重新载入”来保证回放起点与原始状态逐字节一致（`replay.cc:220-226`），值得学。
16. **统计/成就的 hook 机制**：`custom_statistic` 通过脚本接管每 30 s 的采样（`game.cc:1901-1910`），模组可扩展统计而不改 C++。

### 7.4 不要照抄（Widelands 自身暴露的问题）

- **不要用 `uint32_t` 直接连乘算优先级**（§1.6 的溢出 [推断]）——用 `uint64_t` 或先比较权重再比较等待时间。
- **不要用指针作为 `std::map` 的键来做需要确定顺序的遍历**（`create_requested_worker` 的 `std::map<Request*>`/`std::map<Economy*>`，§1.5(a)）——多进程/多机地址不同会破坏确定性；用稳定的 ID/序号做键。
- **不要用一个巨大的 `kObjects` 互斥锁包住整个 UI 帧和所有脚本入口**（`panel.cc:427-434` 的 TODO 自承“overbroad locking”）——你们可以直接把模拟与 UI 分成“单线程模拟 + 快照/事件流”，从根上避免这套锁。
- **不要用 65536 桶的“毫秒时间轮”+“按毫秒扫描写存档”**（§3.7）——如果游戏在 60 Hz tick 上跑，用 tick 号与 `unordered_map<tick, commands>` / 堆即可；远未来定时器（如 Lua `sleep(300000)`）会放大逐毫秒扫描的保存成本。
- **不要照抄“每步重算整条路线”的 `Transfer`**（大图上 CPU 会痛）——Widelands 的旗图很小（几十~几百旗）所以可行；你们若有数千 agent，需要路径缓存/流场。
- **不要暴露 `SDL_GetTicks` 之类的真实时间给逻辑脚本**（`lua_globals.cc:474-479` 的 `ticks()`）；表现层随机不要消耗逻辑 RNG（`soldier.cc:188-230` 的动画随机耦合）。
- **不要让自动保存时机依赖帧率**（`game.cc:878-884` 的官方 TODO）——在 tick 或游戏时间上触发保存。
- **注意 `Route::load_pointers` 这类“读档后指针指针化”路径的单元测试**（§4.8 的 bug）：所有“序列号→指针”的回填都要有读档测试。

---

## 8. 避坑清单（证据化）

| # | 坑 | 证据 | 建议 |
|---|---|---|---|
| 1 | `Request::get_priority` 权重×等待×（30000-cost）是 `uint32_t` 乘法，可能回绕 [推断] | `request.cc:311-322`；权重 `ware_priority.cc:27-32` | 用 64 位或分段比较；写排序不变量测试 |
| 2 | `create_requested_worker` 用 `std::map<Request*>` / `std::map<Economy*>`，遍历序依赖指针地址 [推断] 跨机确定性隐患 | `economy.cc:998, 1052, 1081` | 用稳定序号做键 |
| 3 | `handle_active_supplies` 找不到仓库时 `return`（中止本轮后续 supply），看起来应为 `continue` [推断] | `economy.cc:1222-1226` | 改为 `continue` 并加日志限频 |
| 4 | `Route::load_pointers` 把每个 flag 都指向 `data.flags.size()` 这个 serial | `route.cc:99-108`（`flag_serial = data.flags.size()`） | 改为 `data.flags[i]`；补读档往返测试 |
| 5 | `MapObjectProgram::do_run_script` 只持 `kLua`，没有先持 `kObjects`；与 `Panel::do_run` 注释的锁序要求不一致 [推断] 可能死锁 | `map_object_program.cc:501-523` 对比 `panel.cc:427-434`、`lua_coroutine.cc:80-84` | 统一锁序或在逻辑线程无锁化 Lua |
| 6 | `LuaCoroutine::nargs_` 在 `push_arg` 中自增但无初始化、`read` 也不恢复；`resume` 用 `ninput_args_` | `lua_coroutine.h:36-77`；`lua_coroutine.cc:96-120` | 若保留该字段就初始化为 0；否则删 |
| 7 | `Field` 注释说“最高 2 位 selection + 次高位 border”，实现只有 bit7 border，低 7 位玩家号 | `field.h:259-273` | 改注释；不要依赖不存在的 selection 位 |
| 8 | `Pathfield` 注释称 16 字节，LP64 下实际约 24 字节 [计算] | `pathfield.h:35-59`；`cookie_priority_queue.h:38-53` | 用 `static_assert` 锁定；或把 Cookie 的 pos 改为 `uint32_t` |
| 9 | Lua 暴露 `ticks()` = `SDL_GetTicks()` 真实时间；逻辑脚本误用会破坏确定性 | `lua_globals.cc:474-479` | 逻辑沙箱屏蔽真实时间，只留 `wl.Game().time` |
| 10 | `read_global_env` 只在“反序列化值 == 当前全局值”时写回，合并语义可疑 [推断] | `logic.cc:199-216` | 明确策略并写测试；考虑 key 覆盖式恢复 |
| 11 | 命令存档逐毫秒扫描桶直到 `nhandled==ncmds_`；远未来命令（Lua `sleep(300000)`）放大扫描 [推断] | `game_cmd_queue_packet.cc:78-135`；`trading_outpost.lua:115` | 按 tick 号索引或记录活跃 tick 集合 |
| 12 | 自动保存时机取决于帧率/机器速度（官方 TODO） | `game.cc:878-884` | 用游戏时间/tick 驱动保存 |
| 13 | `Transfer::get_next_step` 每步重算路线并可能触发 `Economy::check_split` | `transfer.cc:149-155` | 缓存或限频；至少把调用次数纳入性能测试 |
| 14 | `check_imports` 依赖 `get_steps_left()` 的空路径 `UINT32_MAX` 回绕行为，注释承认“经常发生” | `economy.cc:1329-1340` | 修根因（返回 0 而非回绕），别依赖“似乎没问题” |
| 15 | 旗拥堵成本只作用于 ware（`get_neighbours` 的 `ww` 判断），worker 不受拥堵影响 | `flag.cc:296-303` | 这是有意的设计差异（工人不排队），移植时确认 |
| 16 | `handle_active_supplies` 对 ware 跳过“无 Normal/Prefer 仓库”的供给，对 worker 不跳过（政策不对称） | `economy.cc:1202-1206` | 想清楚是否要对称 |
| 17 | `Economy::split` 把全部 `target_quantities_` 复制给新经济，旧经济保留 | `economy.cc:698-701` | 若目标值意在“整体”则分裂后重复生效；需要显式规格 |
| 18 | 表现层动画随机消耗逻辑 RNG（`get_rand_anim`） | `soldier.cc:188-230` | 表现用独立 RNG |
| 19 | 生产程序失败的冷却 10 s（`+10000`）、停工 20 s 重试、旗容量 8、`Warehouse` 4 s/1 s/2.5 s 等硬编码阈值遍布 | `productionsite.cc:906-920, 1106-1137`；`flag.h:227`；`warehouse.cc:54, 592-594` | 参数化到配置/数据驱动表 |
| 20 | `handle_active_supplies` 的 syncstream 记录只在第二阶段写一次 `assignments.size()` + 每对 serial；**若同一 supply 的 `get_position` 在阶段间改变**会有风险（语义依赖“阶段一不变”）——源码注释说阶段二就是为避免 `supplies_` 改变 | `economy.cc:1234-1243` | 保持两阶段；不要合并 |
| 21 | `LuaGlobals::include` 能在逻辑/UI 任意执行脚本（同步），无协程调度；与 `launch_coroutine` 混用易造成长耗时 | `lua_globals.cc:449-472` | 限制 include 的时机/深度 |
| 22 | 经济对象不持锁，全靠“只在逻辑线程调用”；`CmdCallEconomyBalance` 执行时 `flag->get_economy(type_)->balance(timerid_)`（旗可能已被 split 到别的经济，此时 timerid 不匹配直接早退）——这是有意的兜底 | `cmd_call_economy_balance.cc:45-49`；`economy.cc:1371-1373` | 移植时保留“timerid/版本号”兜底 |

---

## 9. 端到端调用链（四条）

### 9.1 玩家修一条路（UI → 命令 → 经济 → 搬运）

1. UI 进入修路模式，批准后生成 `CmdBuildRoad`（`cmd_build_road.cc:32-43`，序列化 start 坐标 + nsteps + steps；`execute` 调玩家侧的修路实现）；单机入队，多人则由主机定序广播。
2. 修路执行（`Player::build_road`，`player.cc:632-664`）：逐段建 `Road`（`Road::create`→`init`：按 `tribe.carriers()` 建 `CarrierSlot`，`road.cc:63-94`），并把 flag 建出来（`PlanBuildFlag` 或已有旗）、`RoadBase::set_path`/`link_into_flags`。
3. `link_into_flags`（`road.cc:113-129`）把路挂到两端旗（`flag->` 的 `roads_`/`building_`），并对 `ware_economy`/`worker_economy` 各调一次 `check_merge`（`115-116`），必要时合并经济（§1.2）；随后 `request_carrier` 给路各 slot 发 `Request(wwWORKER)`（`123-126`）。
4. 经济侧的 Request 进入 `balance`（`CmdCallEconomyBalance`，计时器 200 ms 节流）：若有旗货/工人供给，`process_requests` 找到 supply → `balance_requestsupply` 选它 → `Request::start_transfer` → `Supply::launch_worker` 把工人/货交给 `Transfer`。
5. `Transfer::get_next_step`（`transfer.cc:120-230`）用 `Router::find_route` 在旗图上算到目的地的最短旗路，从当前旗沿 `Road` 逐段走；到达旗时 `Flag::add_ware`（末了调 `ware.update()` → `call_carrier()` 唤搬运工）/`receive_worker`；唤不醒的货留在旗上等后续再被 `call_carrier`。
6. 搬运工任务（`carrier_road.cc:47-101`）：`road_update` 在两端旗上找待运货（`Worker::find_pending_ware` → `Flag::ack_pickup`），50 ms 起两段延迟移动，运到对端 `fetch_pending_ware`/放下，`pay_for_road` 积累路钱包（§1.5(d)），到阈值升级为 animal 路并传播给邻路。
7. 到达 request 的目标建筑时 `Transfer::get_next_step` 走“进入建筑/仓库”分支，触发 `Request::transfer_finish` → 回调（如 `Warehouse::request_cb`、`ProductionSite::request_worker_callback`）完成交付；写 `kStartTransfer` 等同步流条目。

### 9.2 Lua 协程接管开局（起始条件、胜利条件）

1. `Game::init_newgame`（`game.cc:400-436`）：`run_script(win_condition)`；取 `init` 协程立刻 `resume()`；取 `func` 协程 `CmdLuaCoroutine(gametime + 100)` 入队。
2. `Player::create_default_infrastructure`（`player.cc:228-267`）：`run_script(initialization.script)`（`units.lua`）；`get_coroutine("func")`；`push_arg(this)`；`CmdLuaCoroutine(gametime)` 入队。
3. 命令执行到点（`cmd_luacoroutine.cc:37-70`）：`cr_->resume()`（逻辑线程，持 kObjects→kLua）进入 Lua 函数；脚本调用 `sleep(300000)` → `coroutine.yield(wl.Game().time + 300000)`；`resume` 返回 `LUA_YIELD`；`pop_uint32()` 取到绝对时间戳；构造新 `CmdLuaCoroutine(Time(sleeptime), cr)` 入队 → 300 s 后再次执行。
4. `resume` 结束时返回 DONE → `reset()`（`unreference`），线程对象从 registry 表释放；LuaError → 记录 + 全员消息 + `set_desired_speed(0)`（暂停游戏）。
5. 读档：`MapScriptingPacket`（v5）保存全局表与 `__coroutine_registry`；`CmdLuaCoroutine::read` 读出 `ninput_args_/nreturn_values_/idx_/textdomain`，从 registry 表 `rawgeti(idx_)` 取回 thread（`lua_coroutine.cc:166-184`）。

### 9.3 一条玩家命令的多人旅程

1. 客户端 UI 生成 `PlayerCommand` → `Game::send_player_command`（非逻辑线程则入 `pending_player_commands_`）→ 逻辑线程 `Game::think` 排空 → `GameClient::do_send_player_command`：校验 sender==本机玩家号 → `serialize` 成 `NETCMD_PLAYERCOMMAND` 发主机 → `delete pc`。
2. 主机网络线程收到包（`BufferedConnection`/asio）→ 封送到 `NoteThreadSafeFunction` → 主线程 `handle_network` → `handle_playercommand`（`gamehost.cc:2386-2399`）：校验 sender 属于该连接对应玩家 → `do_send_player_command`：`duetime = committed_networktime + 1`；`NETCMD_PLAYERCOMMAND(duetime, serialize)` 广播给所有客户端；本地 `game->enqueue_command(pc)`；`committed_networktime += 1`。
3. 主机后续每 100 ms 广播 `NETCMD_TIME(committed)`；每秒 `committed - syncreport_time >= 1000` 时 `request_sync_reports` → 广播 `NETCMD_SYNCREQUEST(syncreport_time)`、本地入 `CmdNetCheckSync`。
4. 客户端 `handle_playercommand`（`gameclient.cc:1123-1136`）：读 duetime、`deserialize`、`set_duetime(time)`、`enqueue_command`、`time.receive(time)`；本地 `run_queue` 在到达 duetime 时执行同一命令。
5. 客户端 `handle_syncrequest`（`1138-1147`）：`time.receive(time)`，入 `CmdNetCheckSync(time, sync_report_callback)`，并 `report_sync_request()`；到点时所有 peer 计算同一 `get_sync_hash()` 并回 `NETCMD_SYNCREPORT`。
6. 主机 `check_sync_reports`（`gamehost.cc:2136-2180`）：比对 MD5；不一致 → 保存 `.wss`/`.wse`、广播 `INFO_DESYNC`、断连、`networkspeed=0`。

### 9.4 一个生产建筑的“一条龙”

1. 建筑落成 → `ProductionSite::init`（`productionsite.cc:518-552`）建输入 `WaresQueue`/工人 `WorkersQueue`，向经济 `request_worker`，尝试开工。
2. 每 tick `ProductionSite::act`（`851-882`）→ `get_building_work`（`989-1090`）：先处理产出队列（`produced_wares_`）→ 把输出送到 flag（`fetch_from_flag` 的反向：建筑→旗）→ 工人不齐则 idle 3000 ms → 否则 `program_act` / `program_start`（10 ms 延迟）→ 用 `State{program, ip, phase}` 执行动作：
   - `ActConsume`：从 `WaresQueue` 扣材料（缺料写日志 “Did not start … because … is missing” 并返回失败）；
   - `ActCallWorker`：给工作位置上的工人设置 `WorkerProgram`（如 `harvest`）；工人执行 `findobject attrib:tree radius:10` → `createware log` 等；
   - `ActSleep`：在 program 内 `sleep`（非 Lua 协程，而是 program 的定时）；
   - `ActProduce`：产出进 `produced_wares_` 或直接入队；
   - `ActReturn` 条件（`EconomyNeedsWare/Worker` 调 `needs_ware_or_worker`）决定程序是否继续/失败/完成。
3. `program_end`（`1145-1185`）：`kCompleted` 训练工人；`kFailed`/`kSkipped` 记录并冷却（`program_start` 失败后 +10000 ms，`program_act` 停工 20000 ms 重试），`post_timer_ = 50 ms` 后再进一次。
4. 产出的货通过 `WaresQueue::set_filled` 记账 `economy->add_wares_or_workers`（`wares_queue.cc:94-112`）→ `start_request_timer` → 200 ms 后 `balance` 处理新的供给。
5. 统计：`CmdCalculateStatistics` 每 30 s 采样（`game.h:43`；`cmd_calculate_statistics.cc:28-31`），`ProductionSite::update_actual_statistics` 维护 5 分钟窗口/180 s 上限的滑动值（`productionsite.cc:1366-1380`）。

---

## 10. 与主报告 / 任务书的差异与勘误

| 项 | 常见/既有表述 | 本快照源码事实 |
|---|---|---|
| `Economy::think` / `Economy::run` | 任务书假设“经济在线程中运行 `Economy::think`/`run`” | **源码中不存在**（全库 grep 无命中）。经济由 `CmdCallEconomyBalance`（`GameLogicCommand`）在逻辑线程的 `CmdQueue` 里调度 `Economy::balance(timerid)`；无独立经济线程。`economy.cc:1370-1389`；`cmd_call_economy_balance.cc:45-49` |
| 经济定时器“合并重复定时器” | 任务书/二手描述称“`start_request_timer` 合并重复定时器” | `start_request_timer` 每次调用都会入队一条命令；合并发生在执行侧：`balance` 用 `request_timerid_ != timerid` 早退（`economy.cc:723-733, 1370-1374`） |
| 经济成员集合 | 可能被描述为 `std::set` 容器/含 `idle_index_` 等 | 实际是 `std::vector`（`flags_`, `warehouses_`, `requests_`）+ `WareList wares_or_workers_` + 暂存向量 `possible_*` + `seen_flags_`（`std::set`）；`TargetQuantity` 是 `{permanent, last_modified}`（`economy.h:264-303, 107-110`） |
| `Economy::split` 目标库存归属 | 可能称“只搬离开方的目标库存” | `split` 把**全部** `target_quantities_` 复制给新经济，旧经济保留（`economy.cc:698-701`） |
| `LuaCoroutine::write` 的内容 | 主报告 §9.3（第 508 行）称其“保存输入/返回个数、线程状态与持久化对象引用（`persist_object`）” | 本快照 v5 只写 `ninput_args_`、`nreturn_values_`、`idx_`、textdomain 栈，没有在 `write` 内再调 `persist_object`；协程的 Lua 线程状态随**全局表** `__coroutine_registry` 由 Eris 全局持久化一起保存，`read` 用 `lua_rawgeti` 从该表取回 thread（`lua_coroutine.cc:34-62, 155-184`） |
| `Field` 大小与位域 | 主报告表 6-1：`std::atomic<PlayerNumber>（uint32）`，低 23 位玩家、bit23 border、高 2 位选择态；大小“约 40 字节” | 本快照 `PlayerNumber = uint8_t`（`src/logic/widelands.h:36`），于是 `Border_Bit=7`、`Player_Number_Bitmask=127`；实现**无 selection 位**（注释 `field.h:259-268` 仍提 selection，与实现不一致）。`#pragma pack(1)` + `static_assert`；常见 ABI 下 LP64 [计算] 41 B（`RoadSegment` 为 4 B）、32 位 33 B、`-fshort-enums` 时 LP64 32 B |
| `Pathfield` 大小 | 注释称 16 字节 | `Cookie` 持 `size_t pos`，LP64 下 24 B [计算]；16 B 仅 32 位成立（`pathfield.h:35-59`、`cookie_priority_queue.h:38-53`） |
| 寻路“分区” | 任务书问“寻路实现与分区” | **不存在空间分区**：扁平 `Field[]`、每格 bobs 链表、`ObjectManager` 哈希；唯一“分区”是经济 district（多源 Dijkstra，`economy.cc:1251-1282`）；PathfieldManager 是 8 张表的复用池，不是分区 |
| `Route::load_pointers` | 未提及 | 疑似 bug：`flag_serial = data.flags.size()`（`route.cc:101`）应为 `data.flags[i]` |
| `capacity_wait_` | 可能被理解成“货等容量” | 实际是**工人等旗容量**的 FIFO（`deque<OPtr<Worker>>`，`flag.h:236`；`flag.cc:422-441, 564-578`）；货容量 8 由搬运工在放货前检查（`has_capacity()`） |
| `check_remove_stock` 的 `supply_->add_wares` | 容易被当作 `kRemove` 的实现 | 它只出现在“远征补给队列超 `max_fill` 时直接回仓”的分支（TODO issues #1444/#3880/#4311）；`kRemove` 的 ware 走 `launch_ware`（`warehouse.cc:1614-1652`） |

---

## 11. 常量与参数总表

### 11.1 经济
| 常量/参数 | 值 | 锚点 |
|---|---|---|
| `kTryImportThreshold` | 8 | `economy.cc:42` |
| 默认平衡延迟 | 200 ms | `economy.h:243`；`balance_requestsupply` `nexttimer=200` |
| `process_requests` idletime 公式 | `now + 15000 + 2*cost - required_time`，阈值 `< -200` 才延后 | `economy.cc:923-930` |
| 替换阈值 | `kTryOtherSupplyThreshold=12`（步）；`kSupplyReplacementMinSaving=10800` ms；`kSupplyReplacementRatio=4`；搜索半径 `supply_distance/2` | `economy.cc:1284-1296, 1346-1355` |
| `Request` 优先级 | `kVeryLow=0, kLow=1, kNormal=64, kHigh=4096, kVeryHigh=UINT32_MAX`；公式 `weight*max(1,now-req)*max(1,30000-cost)` | `ware_priority.cc:27-32`；`request.cc:282-323` |
| 归一化传输优先级 | VeryLow 0 / Low 2 / Normal 7 / High 12 / VeryHigh 16（0..16） | `request.cc:329-354` |
| 工人驱逐黑名单 | 18000 ms | `request.cc:277` |
| `Flag` | `ware_capacity_=8`；`kMaxTransferPriority=16`；`steps<3` +2、`==3` +1 | `flag.h:182, 227`；`flag.cc:453-466` |
| `Road` | `kRoadAnimalPrice=600`；`kRoadMaxWallet=1500`；升级阈值 `1.5*600=900`；`pay_for_road` = `2*(carriers+1)*(4*queue_len+nsteps)`；`charge_wallet` 每秒每搬运工扣 1 | `road.h:43-44`；`road.cc:457-532` |
| Request/Transfer/InputQueue 存档版本 | Request v6、Transfer v1、InputQueue v3、EconomyData v5、GamePlayerEconomies v7、Warehouses v10 | `request.cc:95`；`transfer.cc:303`；`input_queue.cc:132`；`economy_data_packet.cc:29`；`game_player_economies_packet.cc:63`；`map_buildingdata_packet.cc:64` |
| 经济窗口/统计 | `kStatisticsSampleTime=30 s` | `game.h:43` |

### 11.2 生产/仓库
| 常量/参数 | 值 | 锚点 |
|---|---|---|
| 无成本工人刷出间隔 | `kCostlessWorkerSpawnInterval=2500 ms`；目标库存 100；`tdelta -= 4*(100-stock)`；下限 10 ms | `warehouse.cc:54, 817-843` |
| 士兵/军事 | `kSoldierSwapTime=20000 ms`；军事治疗/检查 1000 ms；`check_remove_stock` 4000 ms | `building.h:41`；`warehouse.cc:592-594, 863-888` |
| 生产程序 | `program_start` 延迟 10 ms；失败冷却 +10000 ms；停工 `program_act` 失败 20000 ms 重试；`post_timer_=50 ms`；idle 工人 3000 ms | `productionsite.cc:906-920, 1106-1137, 1145-1185`；`get_building_work` |
| 生产统计窗口 | 5 min；`kStatsDurationCap=180 s` | `productionsite.cc:1366-1380` |
| `StockPolicy` | `kNormal=0, kPrefer=1, kDontStock=2, kRemove=3` | `warehouse.h:89-115` |

### 11.3 数据/Lua
| 常量/参数 | 值 | 锚点 |
|---|---|---|
| 数据规模 | `data/tribes/**/init.lua` 727 个、`register.lua` 721 个（`find` 计数） | — |
| Lua 标准库 | base, table, string, math, debug, coroutine（无 io/os/package） | `lua_interface.cc:54-87` |
| 协程 registry 表 | `__coroutine_registry` | `lua_coroutine.cc:34` |
| `LuaCoroutine::write` 版本 | 5（`CmdLuaCoroutine` 版本 3） | `lua_coroutine.cc:155`；`cmd_luacoroutine.cc:72` |
| 脚本存档包 | `MapScriptingPacket` 版本 5 | `map_scripting_packet.cc:37` |
| 逻辑循环间隔 | `kGameLogicDelay=50 ms`（sleep） | `panel.cc:200` |
| UI 帧率上限 | `kMaxFPS=30` | `panel.cc:374-375` |

### 11.4 网络/确定性
| 常量/参数 | 值 | 锚点 |
|---|---|---|
| 协议版本 | 33 | `network_protocol.h:30` |
| 同步/时间戳间隔 | `SYNCREPORT_INTERVAL=1000`、`CLIENT_TIMESTAMP_INTERVAL=500`、`SERVER_TIMESTAMP_INTERVAL=100`（ms） | `network_protocol.h:38,48,55` |
| 缓冲 | `kNetworkBufferSize=512`；`NetPriority{kPing=10,kNormal=50,kFiletransfer=100}` | `network.h:33,207` |
| 卡死判定 | `delta > 5*CLIENT_TIMESTAMP_INTERVAL*networkspeed/1000`；提示消息 60 s 后每 30 s | `gamehost.cc:1971 及附近` |
| 网络速度 | 中位数；双人差 ≤1000；uint16 上限 | `gamehost.cc:2055-2100` |
| 同步流 | excerpt 32 字节；每 16 MB 检查磁盘；最小剩余 256 MB | `game.h:475-508`；`game.cc:140-182` |
| 回放 | magic `0x2E21A102`、版本 4、同步间隔 200 ms | `replay.cc:53-56`；`cmd_replay_sync_write.h:26` |
| 命令队列 | 65536 桶；`GameCmdQueuePacket` v2 | `cmd_queue.h:28`；`game_cmd_queue_packet.cc:32` |
| RNG | 存档 magic `0xf0057763` | `random.cc`（`kRngSaveMagic`） |

### 11.5 地图/寻路
| 常量/参数 | 值 | 锚点 |
|---|---|---|
| 地图边长 | 64..512，步长 16 | `map.h:57-59` |
| 高度 | `MAX_FIELD_HEIGHT=60`；默认可跨高差 5 | `field.h:33,37` |
| 步代价 | `BASE_COST_PER_FIELD=1800`、`SLOPE_COST_DIVISOR=50`、`SLOPE_COST_STEPS=8`；`d(s)=(s+8)(s+7)`；`cost=1800*(100+d(s)-56)/100`；下界 792/格 | `map.cc:1967-2151` |
| Pathfield 池 | 最多 8 张；cycle `uint16`；≥8 抛异常 | `pathfield.cc:38-57` |
| 寻路锁 | `MutexLock::ID::kPathfinding` | `map.cc:2294`；`map.cc:1105`（`find_reachable`） |
| Bob 重试 | 最多 3 次（正常 / unblock / disabled） | `bob.cc:517-575` |

---

## 12. 未验证项与后续

以下内容在本次深挖中**只做了结构确认，没有逐行核对或未在源码中找到直接调用证据**，列为后续验证清单：

1. `Field` 的 41 字节大小与 LP64/32 位差异为按 `static_assert` 表达式的 `[计算/推断]`，未在编译产物上实测（仓库内未见编译产物）。
2. `Request::get_priority` 溢出、`create_requested_worker` 指针键序的“是否真的导致 desync”未做运行验证；属 `[推断]` 的代码审查发现，建议以多人对局或多进程同种子回归测试确认。
3. `Route::load_pointers` 的调用路径（`Route::save/LoadData` 与 `Bob::route` 读档的衔接、是否在实际存档中走到）未跑通读档验证；代码行本身是直读证据，但影响面待测。
4. `MapObjectProgram::do_run_script` 的锁序死锁是 `[推断]`（基于 `panel.cc` 的注释约定）；生产程序执行时逻辑线程是否已持 `kObjects`、以及 `lua_pcall` 中调用 `wl.*` 触发 `kObjects` 复入的情况未逐路径追完。
5. `LuaGameInterface::read_global_env` 的等于比较合并逻辑的意图（是否为“只在已加载脚本未改动该全局时才恢复”）未在 git 历史/注释中确认；仅按代码描述。
6. `Economy::find_best_supply` 的 `possible_flags_` 回查（“Ugly as hell”）与 `dist/2 < dist_min` 的精确变量名/条件，本次只核到所在区间（`economy.cc:739-858`），未逐行抄录；`dist/2` 的比较方向与 `dist_min` 初值以源码为准。
7. `ProductionSite::WorkingPosition` 的完整字段、`WorkerProgram` 19 个动作的逐项语义、`ProductionProgram` 各 `Act*` 的细节分支（如 `ActConsume` 的 group 匹配算法）只读了标题/关键行，未逐动作展开——如需要可再单开专题。
8. `BuildingSettings`/`PortDock`/`ExpeditionBootstrap`/`ShippingSchedule` 的“多船黄金规则”只读了注释与签名（`shipping_schedule.cc:692-720`、`ferry_fleet.h:75-91`、`portdock.cc:327-330` 的线性搜索 TODO、`expedition_bootstrap.cc:89` 的 TODO），算法本体未验证。
9. `GameHost`/`GameClient` 的 `handle_network` 在 `NoteThreadSafeFunction` 下与逻辑线程的精确互斥边界、`check_hung_clients` 的 60 s/30 s 系统消息细节，仅按 `gamehost.cc:1952-2015` 的阅读摘要转述，未逐行复核每一条 log/消息文本。
10. 主报告已有的存档包兼容性矩阵、UI 细节、地图编辑器流程本次未重复核对；如与本文冲突，以源码为准并请主智能体在总报告中统一。
11. `data/tribes/economy_profiles/*` 的完整语法（是否所有部落共用相同键、`[undeletable]` 的语义）只看了 barbarians 文件；`economy_options_window.cc` 的解析代码未逐行读。
12. 关于“寻路**分区**”的负面结论基于对 `map.h/.cc`、`pathfield.*`、`economy/router.*`、`routeastar.*`、`routing_node.h` 的通读；未排除 UI/编辑器层另有空间索引工具（如小地图缓存、渲染裁剪），但那不属于逻辑寻路。

---

*（第二部分完。第一部分见 `DEEP_DIVE_economy_lua_network.md`；摘要见 `DEEP_DIVE_economy_lua_network_SUMMARY.md`。）*
