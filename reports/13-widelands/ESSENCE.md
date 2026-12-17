# 13-widelands 精华卡（ESSENCE）

> 配套主报告 `reports/13-widelands/REPORT.md` 与 `APPENDIX.md`。每条按“机制 → 锚点 → 设计洞察 → 可迁移模式/伪代码 → 适用边界与代价 → 对自研 WorldBox-like 的落点”组织。路径相对 `repos/13-widelands/`，行号以 commit `c8a9ea134ba99eda297cc38be7ef50e5a807e761` 为准。

## Essence 01｜单一逻辑时间轮：所有模拟推进都走 `CmdQueue`

- **机制**：逻辑线程每帧把“当前时间推进窗口”交给 `CmdQueue::run_queue`，队列按 `(duetime, category, serial)` 排序；桶数为 65536 的时间轮 O(1) 定位到期命令；逐毫秒步进，每执行一条命令前向同步流写 `kRunQueue(duetime, cmd.id())`。实体行动（`CmdAct`）、经济平衡（`CmdCallEconomyBalance`）、网络同步检查（`CmdNetCheckSync`）、回放同步（`CmdReplaySyncRead/Write`）全部是命令。见 `src/commands/cmd_queue.h:28-46,51-96`、`src/commands/cmd_queue.cc:73-129`。
- **设计洞察**：把“时间”做成唯一的一等公民，而不是散落各处的计时器/协程 `sleep`。这样存档只需遍历非空桶，回放只需记录命令流，多人同步只需补命令流；延迟工作 natively 可序列化。注释直言旧方案全局 `priority_queue` 在大型对局中成为瓶颈，改用定长哈希桶后 `push/pop` 近 O(1)，代价是保存时需遍历“直到找不到新命令”。
- **可迁移模式**：
  ```
  enqueue(cmd):  bucket = cmd.duetime % BUCKETS
                 heap[bucket].push(cmd, key=(duetime, category, serial))
  run_queue(delta):
      for t in current_time .. current_time+delta step 1ms:
          older = [c.due <= t]  // 不可能出现，断言即可
          while (c = heap[t % BUCKETS].top()) and c.due == t:
              heap.pop(); log_sync(c); c.execute(world)
  ```
- **适用边界与代价**：桶数必须远大于 `帧时长/1ms`（否则回绕覆盖尚未执行的命令）；需要一条硬约束——同一毫秒内命令的 `serial` 在各端一致（`PlayerCommand::cmdserial` 由主机分配并广播）。`delta` 过大时逐毫秒循环成本线性增长，所以 Widelands 给单机帧时长封顶 `1000 ms`（`single_player_game_controller.cc:57-59`）。另外 `run_queue` 写法是重入安全的（先按时间取、再重算桶后继续），但“命令执行期间新入队且 due 已过”的情况要明确拒绝或延后。
- **对自研 WorldBox-like 的落点**：哪怕单机原型，也建议第一天就引入时间轮作为唯一延迟调度器（行为、AI 决策、经济结算、自动存档、事件触发），实体行动只写“我现在要做什么、何时被唤醒”；避免后期为确定性回放和联网回补改造。

## Essence 02｜双层线程 + 粗粒度帧锁 + 锁借用（而非全 CAS 或 actor）

- **机制**：仅有 UI/逻辑/Asio 三个线程模型；逻辑线程由 `GameLogicThread` 启动（`src/wlapplication.cc:239-256,946`），以 `kGameLogicDelay=50 ms` 轮询（`src/ui/basic/panel.cc:200-240`）；UI 线程 `Panel::do_run` 30 FPS（`panel.cc:363-490`）。两者用一组 `Mutex`（`kObjects`、`kCommands`、`kMessages`、`kLua`、`kPathfinding`、`kPathfield` 等）与自研 `MutexLock` 互斥，重试间隔分四档 2/30/400/100 ms（`src/base/multithreading.cc:204-207`），支持“当前线程借另一线程身份持锁”（`acting_as_another_thread`）与死锁检测、超过 1000 ms 告警。
- **设计洞察**：不追求细粒度无锁，而是在“必须一致的粗粒度边界”上加锁，把逻辑帧与 UI 重绘都做成可被打断的短临界区；锁借用让逻辑线程在等待期间“装作 UI 线程”运行 UI 查询代码，避免“锁归属=线程身份”导致的死锁。代价是锁很宽：`do_redraw_now` 直接持 `kObjects`，源码 TODO 承认过宽（`panel.cc:427-432`），并提醒 Lua 入口必须“先 kObjects 再 kLua”。
- **可迁移模式**：
  ```
  MutexLock(lock, priority):
      loop:
          if try_lock(): return
          if current_thread_is_lenting_identity and lock.owner == other: return  // 借用
          sleep(priority_interval[priority]); check_deadlock_cycle()
  UI frame:  lock(kObjects); redraw snapshot; unlock
  Logic frame: lock(kObjects); logical_think(); unlock      // 同一边界，极短
  ```
- **适用边界与代价**：宽锁会把“渲染读取”与“逻辑写入”互斥，导致逻辑帧抖动；Widelands 接受它是因为 30 FPS 渲染不是瓶颈（CPU 场景下）。若自研项目渲染需要 GPU/多线程，或规模超过“几千实体”，应改为双缓冲快照或 ECS 分块锁；但“四档重试+锁借用+死锁检测”可作为过渡期治理工具。
- **对自研 WorldBox-like 的落点**：单机不必上双线程；一旦 UI（Godot 主线程）与模拟线程分离，借鉴“逻辑帧推进前只拿一把世界锁、每帧批量应用输入命令、UI 只读快照”的最小模型，比复刻 Widelands 的 20 把锁简单得多。

## Essence 03｜三层命令契约：`Command` / `GameLogicCommand` / `PlayerCommand`

- **机制**：`Command`（基类）可带 `duetime`，不要求存档与确定性；`GameLogicCommand` 必须可存档且并行一致；`PlayerCommand` 再带 `sender_` 与 `cmdserial_` 用于网络/回放。玩家操作从 UI 线程进 `pending_player_commands_`，逻辑线程取出时校验 duetime 并顺延过期命令（`src/logic/game.cc:850-868,1039-1064`），入队前先写回放（`replay.cc:247-258`）。见 `src/commands/command.h:37-122`。
- **设计洞察**：区分“玩家意图”和“系统内部副作用”：前者必须广播、可回放、有序列号；后者可以本地生成（只要确定）。确定性边界被显式编码到类型系统里（继承层次 + 三类桶），而不是靠约定。`cmdserial` 的约定是“同一 duetime 内唯一且各端一致”，这是同步哈希不漂移的关键。
- **可迁移模式**：
  ```
  class Command: due_time; virtual execute(world)
  class GameLogicCommand(Command): serialize(); deterministic_only = True
  class PlayerCommand(GameLogicCommand): sender; cmdserial; 由主机分配
  UI input -> pending_player_commands (mutex kCommands)
  logic frame: drain pending; if due < now: due = now + tick; enqueue(replay.write(); queue.push())
  ```
- **适用边界与代价**：要求所有跨端影响的副作用都收敛进 `PlayerCommand`；如果某个系统偷偷用本地时钟（如“现在几点”）、本地随机数或非确定性容器迭代顺序，就会 desync。Widelands 为此专门有 `logic_rand()` 写同步流、`supply_list.h:51-52` 要求迭代顺序平台无关。类型约束只能靠 code review 与 desync 检测兜底，不能编译期证明。
- **对自研 WorldBox-like 的落点**：世界模拟命令（改变地形、生成生物、触发灾难）与玩家输入命令都走同一条“带序列号的命令流”；即使暂时不做多人，也能白拿回放与 bug 重现能力。

## Essence 04｜延迟分裂的旗图经济：合并立即、分裂懒评估

- **机制**：每个经济对象有 `ware`/`worker` 两个 `Economy`（`economy.h:70-87`）。修路/拆路时相邻旗经济 `check_merge` 立即合并（小并大，更新目标库存、`NoteEconomy`）；拆路只登记 `split_checks_`，等到 200 ms 后的 `Economy::balance` 才 `check_splits`：用零启发式 Dijkstra/A* 从一端可达旗集合，若未覆盖全部旗则真正 `split`（`economy.cc:127-220`）。五阶段 `balance`（`check_splits→recalc_districts→create_requested_workers→balance_requestsupply→handle_active_supplies→check_imports`）由 `CmdCallEconomyBalance` 驱动，**没有独立经济线程**（`economy.cc:723-736,1370-1390`）。
- **设计洞察**：战争期一次大规模拆旗可能触发级联分裂，源码注释明确说“同步立即分裂在关闭或大型网络被摧毁时会耗掉大量处理时间”（`economy.h:70-82`）。“合并即时、分裂延迟”把最坏情况摊到平衡周期；再配合 `timerid` 守卫避免重复排定时器。双经济则用“一条路网两份图”最小化特殊代码：渡船只连通 ware 经济，worker 经济保持分离，恰好对应“货可船运、工人不行”。
- **可迁移模式**：
  ```
  on_edge_added(a,b): merge(a.eco, b.eco) if differ; start_balance(200ms)
  on_edge_removed(a,b): split_checks.push((a,b)); start_balance(200ms)
  check_splits():
      for (a,b) in split_checks:
          if a alive and b alive and a.eco == b.eco == self and not reachable(a,b):
              split(reachable_set_from(a))
          if one endpoint dead: compare reachable(survivor) with flags.size()
  ```
- **适用边界与代价**：延迟意味着短窗口内（≤200 ms）库存目标/区中心是旧的，可能短暂“错误调度”；Widelands 接受这个近似。`split_checks_` 的端点用 `OPtr<Flag>`（弱指针）防止悬垂。Dijkstra 每次拆路都可能遍历半张图，高频拆路（如炮火）会放大成本；不过 `RouteAStar` 在找到另一端时立即停止。
- **对自研 WorldBox-like 的落点**：任何“连通区域/势力范围”系统（运输网、电网、哨塔链、领地）都可套用“合并即时+分裂延迟+定时结算”，避免玩家大规模拆除时卡顿；每个区域维护目标量而非每帧逐个体决策。

## Essence 05｜旗图寻路：节点内嵌状态 + cycle/cookie，路由结果可直接复用

- **机制**：`RoutingNode`（旗）内嵌两套（ware/worker）`mpf_cycle_`、`mpf_cookie`、`mpf_realcost_`、`mpf_backlink`、`mpf_estimate`（`src/economy/routing_node.h:58-105`）。`Router::find_route/find_nearest` 用 `RouteAStar<AStarEstimator>`，用 `cycle` 判“本轮是否访问过”，`cookie` 表示是否在堆中；`find_nearest` 支持多源（多个候选供给旗）一次求出最近路线（`routeastar.h:102-169`、`router.cc:34-137`）。边权来自道路路径成本，并对货物加拥堵惩罚 `c += c*(fillA+fillB)/2`（`flag.cc:282-320`）。
- **设计洞察**：图节点就是游戏对象本身，不额外分配 `Node` 包装；下次寻路靠 `cycle++` O(1) 清状态，完全避免 memset/重置；多源 A* 让“从 10 个仓库里找最近的那个来供货”变成一次搜索而非 10 次。代价是节点与寻路耦合（路由状态随存档序列化时需要清理），且两个经济维度要双份状态。
- **可迁移模式**：
  ```
  route(multi_sources, target, type):
      mpf_cycle[type] += 1; gen = mpf_cycle[type]
      heap = min-heap; for s in sources: touch(s, gen, cost=0, est=heuristic(s,target)); heap.push(s)
      while heap:
          n = heap.pop(); if n == target: break
          for (nb, w) in neighbours(n, type):
              if visited(nb, gen) and nb.closed: continue
              r = n.real + w + congestion(n, nb)
              if not visited(nb, gen): touch/reset; heap.push
              elif r < nb.real: nb.real = r; nb.backlink = n; heap.decrease_key
      return reconstruct(target) if reached
  ```
- **适用边界与代价**：单次搜索 O(E log V)，旗图在 10 万格地图上可能有数千节点；经济每 200 ms 会对所有请求重算最近供给，需要 `possible_flags_` 等复用缓冲与控制阈值（`kTryOtherSupplyThreshold=12`、`kSupplyReplacementMinSaving=10800` 等）防止抖动。`mpf_cookie` 用指针或索引，需防止 swap-remove 迭代时的浅层失效。
- **对自研 WorldBox-like 的落点**：若做多层运输/补给线，直接采用“节点自带版本号+堆内标记+多源 A*”即可；无需引入第三方图库，且天然支持存档（保存 cycle 时归零）。

## Essence 06｜Request/Supply/Transfer 三件套：把“供需”变成可排序可追溯的对象

- **机制**：需求方（建筑/工地/道路）创建 `Request{ware/worker, index, count, target, requirements}`；供给方（仓库/旗/船）实现 `Supply` 接口；匹配后 `Request::start_transfer` 生成 `Transfer` 并写同步流 `kStartTransfer`。优先级是“类型权重 × 等待时长 × 紧迫度（cost）”，归一到 0..16；被逐出的工人记 18 s 黑名单（`request.cc:277-350`）。`balance_requestsupply` 用最大堆配对，最多先跳过非零优先级的第二轮（`economy.cc:894-989`）。
- **设计洞察**：把经济行为拆成“需求声明、供给能力、在途传输”三种可序列化对象，让经济可以在任意时刻保存/恢复，也可在 UI 里观测与干预。供给 non-active 时用 `idletime = now + 15000 + 2*cost - required_time < -200` 判断“等一等再发”，把“马上需要”与“以后需要”区分开，减少无效运输。优先级不仅看需求类型，还看“已经等了多久”和“距离有多远”，自然形成公平性。
- **可迁移模式**：
  ```
  priority = weighting(type) * max(1, now - last_request_time) * max(1, 30000 - cost)
  normalized = clamp(16 if veryhigh else 0 if verylow else log2(weighting)+2-log2(weighting)/6)
  loop: pair by max-heap(priority); skip non-zero after first round
        if supply not active and too early: defer
        req.start_transfer(): create Transfer; write kStartTransfer; send supply's item
  ```
- **适用边界与代价**：每 200 ms 对全部需求重检索是 O(requests × possible_supplies)；需求/供给对象生命周期靠 `OPtr` 与显式删除的连接表维护，容易出悬垂（这是 Widelands 历史上很多 bug 来源[推断]）。`weighting` 的 log2 公式来自作者调参，并非理论最优。
- **对自研 WorldBox-like 的落点**：即便不做“旗与搬运工”，城市/资源/任务调度也可直接借用“需求-供给-在途”三层模型与优先级公式；实现时给每个对象显式 `alive` 标志与序列号，存档更省心。

## Essence 07｜Lua 生产程序 DSL + Bob 任务栈：数据驱动的“行为脚本”

- **机制**：建筑 `init.lua` 里写 `programs = { program("...", { "consume=...", "callworker=...", "produce=...", "return=..." }) }`，由 `ProductionProgram` 解析为 `Action` 向量（`production_program.cc:447-450,746-800,1231-1410`）；工人也有 `WorkerProgram`。真正执行靠 `ProductionSite::act`→`program_act()`→`action.execute`，每一步可返回 “失败/跳过/等待”；主工人由 `get_building_work` 调度，借助 `Bob::Task` 栈与 `send_signal` 在“等原料/等工人/等待建造”之间切换（`bob.h:77-211`、`bob.cc:153-360`）。工地每 30 s 一步（`constructionsite.h:139`）。
- **设计洞察**：把“生产配方”从 C++ 代码变成数据，5 个部落与外挂 add-on 只需写 Lua；执行引擎只有几十个 Action 类型，语义统一。Bob 的任务栈把“脚本化行为”与“异步事件（货物到了、信号来了）”结合：任务只负责状态，等待通过信号暂停/恢复，避免给每个实体开协程线程。`State` 里每个栈帧独享 `ivar/objvar/path/route/program`，因此嵌套（搬运工同时走 transfer 和 road 子任务）不会串状态。
- **可迁移模式**：
  ```
  parse("consume=log 2" / "produce=planks:2" / "callworker=carrier" / "return=skipped" / "sleep=3000")
  run(stack_top, ip):
      a = program[ip]; r = a.execute(site)
      if r == Completed: ip += 1
      if r == Failed:    program_end(Failed); schedule_retry(10s)  // 源码为 10s 退避
      if r == Skipped:   program_end(Skipped); schedule_retry(...)
  Bob::Task: update() 必须重新 schedule_act(); signal() 只设信号; pop() 清理并 pop_task
  ```
- **适用边界与代价**：Lua 只用于“定义”，运行期没有 Lua 虚拟机参与热点（解析后是 C++ 结构），因此性能可预期；但 DSL 能力有限（复杂条件要靠 `EconomyNeedsWare` 等少数谓词），新增动作需改 C++ 枚举与解析器。任务栈中持有裸指针/`OPtr`，存档需把 `name` 与 `State` 序列化，`Task` 名称不能随意改（否则旧档读不出任务）。
- **对自研 WorldBox-like 的落点**：用“字符串指令 → 解析成强类型 Action 向量”的方式定义建筑/单位行为，比直接写脚本或硬编码都更利于热重载与 Mod；实体行为用任务栈+信号，比状态机枚举更易读且可嵌套。

## Essence 08｜六边形地图的紧凑布局与两遍 NodeCaps

- **机制**：`Field` 用 `#pragma pack(1)` 压到约 40 B，含 `bobs` 单链表头（链接字段内嵌在 `Bob` 里）、`immovable`、两个 `NodeCaps` 字节、3 个 `RoadSegment`、height/brightness/resources/terrains、原子 owner 位掩码（`field.h:55-303`）。无存储边属性，方向由 `(x+y)` 奇偶决定 6 邻索引。`Map::calc_nodecaps_pass1` 只算可走/可游/可放旗；`recalc_nodecaps_pass2` 再按周围高度差、坡度、二环、矿脉计算可建大小与港口（`map.cc:1486-1725`）。
- **设计洞察**：内存布局决定可寻路规模：40 B/节点 → 512×512 图约 10 MB，可整图常驻、A* 缓存友好。原子 owner 位域让渲染线程无需加锁读“谁的地”；`Photo` 以外的视觉状态不存进 Field。`brightness` 用 `atomic<int8_t>` 也是为渲染线程读。两遍计算把“局部可通行”与“需要邻居信息的可建造性”解耦，任何地形修改只需重算受影响区域（改路/建楼时增量处理）。
- **可迁移模式**：
  ```
  struct Field { Bob* bobs; Immovable* imm; caps: u8x2; RoadSegment[3]; height:u8; atomic brightness:i8;
                 atomic owner:u32/*低23位 player, 高9位 边框/选中*/; resources:idx; init/res:u8; terrains:d,r }
  pass1: for each node: walk?/swimmable?/flag?
  pass2: for each node: size = big if no slope & border ok & ...; mine if resource & br.h-f.h>=4; port if water...
  ```
- **适用边界与代价**：手工 `operator=`、友元与“evil hack”注释说明维护成本高；`Terrains` 固定两个三角形限制更复杂地形（需拆成多个地形层）。`owner_info_and_selections` 没有 C++ 类型安全，位域一改全图读者要同步。`NodeCaps` 二遍在初始建图要 O(节点×6)；后续增量更新需自己保证不漏节点（源码中有 `recalc_nodecaps` 局部调用）。
- **对自研 WorldBox-like 的落点**：若地图也是规则网格（即便方形），采用“结构体数组 + 位域 owner + 单链表内嵌多态对象”的 SoA/AoS 混合，可极大减少 GC/指针跟踪；可建造性用“局部通行+邻域启发”两遍算，并暴露只读快照给渲染。

## Essence 09｜地形寻路的代价公式与“每单位 A* + Pathfield 池”

- **机制**：`Map::findpath` 的代价是方向敏感的坡度函数：`BASE=1800 ms`，`cost(slope)=BASE*(2D + d_raw(s)-d_raw(0))/(2D)`，`slope` 夹到 `[-8,+∞)`，`D=50`（`map.cc:2027-2079`）；启发式是六边形距离×BASE（可采纳）；`checkstep` 接口负责“能否进入节点/方向”；`caps_sensitivity` 可把 `NodeCaps` 转成附加代价（绕开陡坡）。每次搜索从 `PathfieldManager` 取一块 `Pathfields`（`vector<Pathfield>`），用 `cycle` 复用（`pathfield.h:38-88`、`map.cc:2254-2410`）。整个 `findpath` 持 `kPathfinding` 锁（`map.cc:2294`），说明寻路不会被多线程并行。
- **设计洞察**：代价公式不是欧氏距离而是“单位毫秒”，与游戏时间统一，可直接用于 ETA、经济优先级（`cost` 作为 request 的紧迫度因子）；A* 返回的 `real_cost` 即工人走路毫秒数。`Pathfield` 只存“上一个方向”，重建路径 O(长度)；`cycle` 代替逐次清零，避免大图清表。`checkstep` 把“地形可走、建筑占位、敌我、船/步行、是否可停靠船舶”等规则外置成策略对象，使同一寻路器服务陆地/水路/舰队。
- **可迁移模式**：
  ```
  BASE=1800; S=8; D=50
  step_cost(slope) = BASE*(2*D + d(slope) - d(0))/(2*D), d(s)=(clamp(s,-S)+S)*(clamp(s,-S)+S-1)
  h(a,b) = hexdist(a,b)*BASE
  checkstep.allowed(from,to,dir) && checkstep.reachable_dest(end)
  ```
- **适用边界与代价**：锁 `kPathfinding` 是全局的，多单位同时求路会串行化（I/O bound 是 CPU 场景的隐患）；`persist` 上界限制搜索范围但可能返回 -1。方向敏感代价导致 `Path` 反向重算成本（`calc_cost` 需对反向路径再算一遍，`road.cc` 里双向存）。`checkstep` 虚函数在热点里调用频繁[推断]。
- **对自研 WorldBox-like 的落点**：寻路器返回“毫秒成本”而非“步数”，可直接驱动动画速度与 AI 选择；把可走性/可停靠规则做成策略对象，未来加飞行/传送/传送门不改 A* 核心。

## Essence 10｜Lua 数据驱动：register.lua 两阶段懒加载 + Add-on 钩子

- **机制**：`data/tribes/buildings/.../register.lua` 只有 3 行，仅登记“类型/目录/名字/属性”；真正的 `init.lua` 在需要时才由 `DescriptionManager::register_description` 首次加载（`description_manager.h:50-145`、`description_manager.cc:74-210`）。`Descriptions::ensure_tribes_are_registered` 先注册 5 个部落（`descriptions.cc:551-572`）；Add-on 通过 `preload.lua`、`postload.lua` 与 `modify_unit` 修改描述（`lua_root.cc:943-960`），并用 `__skip_if_exists`/`__replace_if_exists` 控制覆盖策略（`description_manager.cc:132-180`）。地形、建筑、工人等类型经 `LuaDescriptions::new_*_type` 从 Lua 构造 C++ 描述对象（`lua_root.cc:831-935`）。
- **设计洞察**：把“启动时成本”从 O(所有数据) 降为 O(用到的数据)，同时保留全局可枚举的名字注册表供 UI/AI/存档使用（索引先分配，描述后填充）；Add-on 不需改 C++ 即可在加载管线固定位置插入：preload（在所有注册前）改环境/常量，postload（在全部描述加载后）改单元属性。`sync_safe` 等属性决定多人游戏是否接受此 Add-on（[推断] 见 `addons.h/cc`）。数据与逻辑分家使 5 个部落 + Mod 能共享同一引擎。
- **可迁移模式**：
  ```
  register(type, name, script_path, attributes)
      index = allocate_index(type, name)      // 仅名字进全局表，不执行脚本
  load(index): if loaded: return
      run(script_path) -> new_type_xxx(table) -> fill description
  addon loader: for a in addons: if a.enabled: preload(a);       // 修改常量/钩子
                load core + tribes;          for a: postload(a)   // modify_unit
  ```
- **适用边界与代价**：注册顺序影响 `load_order_`，Init 依赖与覆盖规则需严谨；Lua 描述对象的字段校验集中在 `LuaDescriptions` 绑定里，少写一个字段可能在运行期才崩。`modify_unit` 修改后不会重算依赖（如 AI 提示、生产链缓存）除非显式 `refresh`[推断]；Add-on 之间无冲突解决，`__replace_if_exists` 是最后加载者胜。
- **对自研 WorldBox-like 的落点**：从第一天起把“定义（数据）”与“注册索引”分开；做 Mod 支持时把钩子点定在“注册前/全部加载后/创建实体时”，并给每个字段验证；这比在运行期脚本里 `require` 更可控。

## Essence 11｜存档/读档的“包序列 + 锁边界 + 序号重映射”

- **机制**：`GameSaver::save` 六步（`game_saver.cc:44-108`），`MapSaver::save` 20+ packet（`map_saver.cc:74-300`），`GameLoader::load_game` 按 `GameDataPacket::Ids` 枚举顺序读（`game_loader.cc:64-180`）；对象引用用“文件序号”（`MapObjectSaver::MapObjectRec{fileserial, registered, saved}`，`map_object_saver.h:75-86`）映射，加载时两阶段先建壳后填引用；Lua 全局变量由 `MapScriptingPacket` 用 Eris `globals.dump/undump` 保存（`map_scripting_packet.cc:90-147`）；实际写盘在 `GenericSaveHandler::save` 的 `kObjects+kLua` 锁内并先写临时文件（`generic_save_handler.cc:117-205`）；读旧档有兼容分支（`widelands_map_loader.cc:266-273`）。
- **设计洞察**：存档格式 = “C++ 对象图 + Lua 全局环境”双份，这样模组/场景脚本的状态（`game` 表、全局变量）也能原样恢复；所有 packet 显式版本号，加载时逐 packet 分发，便于增量升级；先写临时文件再 rename 保证崩溃安全。同步流/回放摘要与存档不同：它们记录的是“事件与哈希”而非状态，因此 `.wss` 小、可对比。代价是 packet 顺序隐含依赖（钱包/旗/经济包先后），加字段要处理默认值。
- **可迁移模式**：
  ```
  save(): lock(kObjects, kLua); write temp file:
      header, map_packets[20+], field_data, player_packets, economy_packets, cmd_queue_packets,
      lua_globals(Eris dump), ai_persistent_packets, addons_list; flush; rename; unlock
  load(): verify header; for each packet id in enum order: reader->read(); postload(); refresh_caches()
  object ref: save fileserial in MapObjectRec; resolve via get_object_file_index on load; two-phase add/references
  ```
- **适用边界与代价**：锁住整个存档过程会阻塞渲染/逻辑（长暂停）；`save` 时逻辑线程在下一个安全点等待，保证图一致。Lua 全量 dump 与 `modify_unit` 修改后的描述表需要重建（读档后重新加载描述）；序号映射依赖“已注册对象”的稳定迭代。兼容分支逐年累积，是 `MapLoader` 变复杂的主因。
- **对自研 WorldBox-like 的落点**：存档不要只存 JSON 快照，至少拆成“确定性模拟状态（结构化二进制）+ 脚本/事件状态”；对象引用用整数 ID 映射而非指针地址；先写临时文件再替换，并保留版本号以支持迁移。

## Essence 12｜确定性工程：同步流、`logic_rand` 与周期性 MD5 校验

- **机制**：所有影响逻辑的随机数都来自 `Game::logic_rand()` 且写入同步流 `kRandom`（`game.cc:1027-1032`）；`SyncWrapper` 以 `kExcerptSize=32` 环形保存最近同步事件，`data()` 求出 MD5；同步事件覆盖 `kRunQueue`、`kProcessRequests`、`kStartTransfer`、`kHandleActiveSupplies`、`kRandom`、`kCmdAct`、`kBattle` 等（`game.h:67-107,477-509`）；主机每 `SYNCREPORT_INTERVAL` 发 `NETCMD_SYNCREQUEST`，各端排 `CmdNetCheckSync`，到时上报 `NETCMD_SYNCREPORT`；主机 `check_sync_reports` 不一致即写 `.wse`、广播 `INFO_DESYNC`、暂停模拟（`gamehost.cc:2105-2180`、`gameclient.cc:1138-1147`）。回放器每 200 ms 写一次 MD5（`cmd_replay_sync_write.cc:27-32`）。
- **设计洞察**：不依赖“锁步全部命令”式同步，而是让各端运行同一命令流+同一种子，再用事件流哈希周期性验证；一旦分叉，`.wse` 摘要精确到“第一次不同的事件类型与 id”，极大降低复现成本。把“非确定性来源”限制为少数：时钟（命令 duetime）、随机（`logic_rand`）、容器顺序（同步流只记录稳定事件）与指针地址（序列化用序号）。代价是每步写哈希有开销，且任何漏掉的同步点都会让检测失效；哈希只证明“分叉发生了”，定位仍需回放。
- **可迁移模式**：
  ```
  sync_write(type, args...): excerpt_buffer[head++%32] = pack(type, args...); md5_update(bytes)
  logic_rand(): r = base_rng.next(); sync_write(kRandom, r); return r
  period: host broadcasts sync_request; peers at due time compute md5(sync_wrapper.data())
          host compares; mismatch -> save_syncstream(true); broadcast desync; speed=0
  ```
- **适用边界与代价**：MD5 只作变更检测不作安全；每 100–200 ms 校验对带宽/CPU 是额外开销但可接受；`SyncEntry` 的 `(type<<4)|byte_count` 编码把单条事件压在 1+15 字节（[推断]，见 `game.h:67-107` 枚举与打包函数）；错误标记不自动修复，只留给开发者分析。要求代码审查极严：多线程访问、未排序 map/set、时间相关的 AI 都会破坏确定性。
- **对自研 WorldBox-like 的落点**：即便只做单机存档/回放，也可用“事件日志 + 周期哈希”提前捕获不确定性；所有随机数走统一 RNG 并在事件日志中记结果，比事后调试便宜得多。

## Essence 13｜AI：500 ms 节流 + 任务池 + 观察者缓存 + 可进化基因组

- **机制**：`DefaultAI::think` 每 500 ms 触发一次（`defaultai.cc:232-580`），维护 `taskPool` 优先级队列（`SchedulerTask{due_time, priority, call_count, ...}`，`ai_help_structs.h:90,812`），每次最多执行 `kMaxJobs=4` 个到期任务；延迟过大（>2000 ms）时用 `sqrt(delay/400)` 追赶；大量缓存时间常量（`kFieldInfoExpiration=14 s`、`kNewMineConstInterval=19 s` 等，`defaultai.h:158-196`）；等信息由 `BuildingObserver`/`ProductionSiteObserver`/`MilitarySiteObserver` 在 15 s 周期更新（`ai_help_structs.h:471,559,569`）；基因参数存在玩家对象 `AiPersistentState{magic_numbers[200], neuron_weights[80], neuron_functs[80], f_neurons[60]}`（`player.h:170-205`），可 `.wai` 导入导出（`ai_dna_handler.cc:25-127`），`ManagementData::review` 打分适应度（`ai_help_structs.cc:540-600`）。
- **设计洞察**：把 AI 设计成“低频、可中断、任务化的实时调度器”，而不是每帧全量扫描；所有世界信息通过增量更新的事件钩子（建楼/拆楼/观察者）进入本地数据库，AI 思考时只读缓存。任务池 + `call_count` + 优先级允许“不重要的任务永远让位”，`sqrt` 追赶避免一帧补课卡死游戏。基因组机制把可调参数外置为固定长度数组，便于离线进化/社区分享。AI 代码也直接依赖 `BuildingHints`（`ai_hints.h:30-104`）——建筑数据里写“AI 该怎么用我”，让 AI 与数据驱动部落解耦。
- **可迁移模式**：
  ```
  think():
     if now < next_ai_think: return
     delay = now - next_ai_think; next_ai_think = now + 500
     if delay > 2000: next_ai_think += delay - 500*sqrt(delay/400)
     update_observers_if_due() (stats 15s, field 14s, management 10min ...)
     jobs = 0
     while jobs < 4 and taskPool.top().due_time <= now: run_task(); jobs++
     enqueue_periodic_tasks()
  ```
- **适用边界与代价**：低频决策使 AI 对突发战争反应有 0.5–19 s 的滞后；观察者缓存失效策略需要大量手工常量；基因组参数是“魔法数”，编码在存档/玩家对象里导致版本兼容负担（`AiDnaHandler` 有版本迁移）。AI 仍是 CPU 热点，源码 TODO 提到建造后重算整个可建区域（`defaultai.h:61-70`）。
- **对自研 WorldBox-like 的落点**：AI 系统从“任务池+优先级+节流”起步，不要每帧扫描世界；给 AI 的“知识”做观察者缓存与过期时间；可调参数集中到数据文件/基因组结构，方便平衡与 A/B。

## Essence 14｜数据驱动的 AI 提示（BuildingHints）与“建筑自述”

- **机制**：每类建筑在 Lua 里写 `aihints = { mines, needs_water, is_basic, ... }`，加载进 `BuildingHints` 结构（`ai_hints.h:30-104`）；AI 通过建筑描述的 `hints()` 读取，不需要在 C++ 里为每个部落硬编码“这是什么建筑”。`AiType`（`kVeryWeak/kWeak/kNormal`）决定 AI 强度档。
- **设计洞察**：把“玩法语义标签”交给内容作者，而不是让 AI 用名字字符串匹配；新增部落/Mod 只要填 `aihints`，AI 就能正确使用。这是数据驱动设计的延伸：不止外观与数值，连 AI 的意图也由数据声明。代价是 AI 逻辑对 hints 的完整性有要求，漏写会被当成非基础建筑；提示字段是枚举/布尔，新增字段需同步 C++ 与 Lua。
- **可迁移模式**：`hints = {category="mine", needs_water=true, basic=true, preferred_road_distance=...}`；AI 查询 `desc.hints().is_basic` 而不是 `desc.name() == "lumberjack"`。
- **适用边界与代价**：hints 是静态事实，不能表达动态状态；AI 仍需观察者统计实时数据。若 Mod 乱填 hints，会得到奇怪但可容忍的行为。
- **对自研 WorldBox-like 的落点**：单位/建筑/科技配置里加 `ai` 标签块，AI 只读标签不读类型名；这能让 AI 与内容扩展解耦。

## Essence 15｜随机地图生成：中点位移 + 直方图均衡 + 分类后处理

- **机制**：`MapGenerator::generate_random_value_map` 用 16×16 初始网格 + 中点位移（`ele_fac=0.15` 每轮 ×0.9，`step/=2` 下限 2）生成高度噪声，再按 `min/max` 归一化到 `0..kMaxElevation` 并用 64 桶直方图均衡，使高度分布均匀（`map_generator.cc:255-425`）；`figure_out_terrain` 依据高度/湿度/资源类型分配地形（`map_generator.cc:430-590`）；`create_random_map` 执行“海平面/岛屿边缘压平→地形→资源→造物→找玩家起点（半径 20 内大块可建地）”（`map_generator.cc:591-845`）。起点分配注释自嘲是“dump algorithm”，靠随机数加一找到合适位置（`map_generator.cc:733-736`）。
- **设计洞察**：程序化地图关键不是噪声多花哨，而是“均衡后的高度分布 + 可玩性后处理”。直方图均衡让海/陆/山比例受控；`kIslandBorder` 压平边缘保证海岛图不贴边；起点搜索用 `FindNodeSize::sizeBig` 保证开局可建。代价是生成结果非严格可控（不能指定精确地貌），且起点算法在稠密障碍图上可能很慢或失败。
- **可迁移模式**：
  ```
  noise(midpoint displacement, 2D grid) -> normalize min/max -> hist equalize -> height map
  terrain = classify(height, humidity, resources) -> add resources -> scatter immovables
  for each player: find_start_pos(radius=20, need=sizeBig) else fail/retry
  ```
- **适用边界与代价**：纯统计均衡不保证连通性/趣味性，需要种子校验；地形分类包含“可航行/可建造”限制（`valid_resources` 与 `is` 存在相互依赖，Issue #2038）。生成器在主线程/编辑器里同步运行，大地图可能卡顿[推断]。
- **对自研 WorldBox-like 的落点**：世界生成同样可用“噪声+直方图均衡+后处理约束校验”；把可玩性约束（出生点、资源、连通性）放在生成最后一步并支持重试。

## Essence 16｜回归测试与可复现性工程：脚本场景 + 无头 + 随机目录 + 同步流

- **机制**：`regression_test.py` 发现 `test/maps/*` 中带 `scripting/test*.lua` 的 `.wmf`（以及 `test/templates/*.wgt` 模板夹具、`test/save` 存档夹具），为每个用例创建随机临时 homedir，调用 `widelands --verbose --datadir=… --nosound --fail-on-lua-error --fail-on-errors --language=en`（默认超时 10 分钟，`-j` 并行），判定返回码 0、stdout 含 `All Tests passed` 且无 `lua_errors.cc`，并扫描 LeakSanitizer 退出码 58 与 ASan 日志（`regression_test.py:117-575`）；`test/scripting/stable_save.lua` 提供 `game:save`+`wake_me` 的稳定存档辅助；`lua_testsuite` 地图内嵌 Lua 单元测试；C++ 单测在 `src/*/test/`。另有 13 个 CI workflow 覆盖构建/代码检查/翻译/AppImage 等（`.github/workflows/*.yaml`）。
- **设计洞察**：游戏测试被做成“在真实引擎里跑 Lua 场景”的端到端测试，而不是只测纯函数；随机隔离目录避免测试互相污染；`--fail-on-errors` 把引擎内部断言失败升级为进程失败；同步流（`.wss`）与 `stable_save` 把确定性当作可测属性。代价是无头测试依赖完整数据与地图资产、单个用例耗时长，且需要 X 显示（Xvfb/虚拟显示）；场景脚本维护成本高。
- **可迁移模式**：
  ```
  discover: find test/maps/*.wmf where scripting/test*.lua exists
  for each: tmpdir = mkdtemp(); cmd = [wl, --verbose, --datadir=..., --homedir=tmpdir, --nosound,
            --fail-on-lua-error, --fail-on-errors, --language=en, --scenario=<map.dir>, --script=<test.lua>]
            timeout=600s; check returncode in {0,58}; scan stderr/stdout for ERROR/WARNING patterns
  CI: build (Linux/macOS/Windows/MSVC/ARM) × asan/tsan × codecheck/clang-tidy × i18n × appimage
  ```
- **适用边界与代价**：需要完整构建与资产，不能在不装 SDL/OpenGL 的极简 CI 上跑；测试粒度偏粗（一个场景覆盖多机制），失败定位靠日志。`stable_save` 依赖多版本旧存档，存档格式改动必须维护兼容。
- **对自研 WorldBox-like 的落点**：从原型期就准备“无头模式 + 脚本场景 + 随机隔离存档目录 + 错误关键字扫描 + 确定性哈希”；这是后期重构游戏规则时唯一能安心的大网。

## Essence 17｜回放系统：初始存档 + 命令日志 + 周期 MD5

- **机制**：`ReplayWriter` 在开局记录 `kReplayMagic=0x2E21A102`、版本、一个完整内嵌 `.wgf` 初始存档、RNG 状态，之后每个 `PlayerCommand` 记录 `(duetime, cmdserial, type, payload)`，并每 200 ms 用 `CmdReplaySyncWrite` 写入当前 MD5 与 gametime（`replay.cc:53-268`、`cmd_replay_sync_write.cc:27-32`）；`ReplayReader` 先载入内嵌存档，读 RNG，再由 `ReplayGameController` 按游戏时间把日志命令喂给 `CmdQueue`；`CmdReplaySyncRead` 到点比对 MD5，不一致即报错（`replay_game_controller.cc:40-108`、`replay.cc:124-175`）。
- **设计洞察**：回放不重放渲染，只重放输入与 seed；“内嵌初始存档”避免依赖外部地图/版本状态；周期性哈希让“回放分叉”能在第一次偏差附近被发现。与网络同步共用同一套“命令+哈希”基础，降低两套系统的复杂度。代价是回放文件包含完整初始存档（体积大），且强依赖确定性；任何不确定改动会让旧回放失效（有版本号可拒绝读取）。
- **可迁移模式**：
  ```
  writer: write header; write len+savebytes; write rng_state
          on_player_command(pc): write(pc.duetime, pc.cmdserial, type, fields)
          every 200ms: write_sync(hash, gametime)
  reader: read header; load_embedded_save(); rng.read_state(log); loop: dispatch due entries by gametime
  ```
- **适用边界与代价**：`PlayerCommand` 的序列化必须向后兼容，且不能记录界面/音频等非逻辑信息；回放速度受逻辑线程节拍与哈希频率影响；保存转发的命令与本地生成命令要一致（主机权威）。日志不是“操作录像”，崩溃与 bug 报告需要附 `.wss` 才能定位。
- **对自研 WorldBox-like 的落点**：如果采用“命令流+种子”架构，回放几乎是免费的；把周期哈希放在同一日志里，未来调查玩家报的 bug 只需拿回放跑一次。

## Essence 18｜网络模型：主机权威 + 弹性时间 + 强制暂停等同步

- **机制**：`GameHost` 为客户端广播 `NETCMD_PLAYERCOMMAND` 并维护 `NetworkTime` 让各端速度/延迟平滑（`network.h:85-113`）；同步检查见 Essence 12；出现 desync 时主机进入“等待玩家回应”状态并广播 `NETCMD_INFO_DESYNC`，客户端 `handle_desync` 暂停并同样保存 `.wse`（`gamehost.cc:2136-2180`、`gameclient.cc:1123-1228`）；协议细节在 `network_protocol.h:255-360` 有较长注释。主机还负责保存与首发同步流。
- **设计洞察**：RTS 首选锁定步（lockstep）而非状态复制，带宽低且适配大量单位；Widelands 用“主机分配 cmdserial + 广播命令 + 延迟哈希”实现，主机不模拟“权威状态”，只当命令转播器。弹性时间确保慢机器/网络抖动不会让快端无限超前（`NetworkTime` 在落后时加速、超前时等待）。desync 不是立刻断开，而是先收集证据、暂停一秒、让所有人回传同步流——把事故现场保存下来。
- **可迁移模式**：
  ```
  host: client_cmd -> assign cmdserial -> broadcast to all (incl. self) -> enqueue
  NetworkTime: if local_gametime < peer_time - lead: speed up; if > peer + lag: wait
  periodic: sync_request -> peers compute md5 -> sync_report -> host compares -> on mismatch: save .wse, pause, INFO_DESYNC
  ```
- **适用边界与代价**：命令延迟与网络抖动直接影响操作手感；不支持中途加入（必须有初始存档/状态传输）；desync 修复成本高，要求整个模拟确定。主机迁移/掉线处理复杂度高（`gamehost.cc` 2750 行为全项目最大文件之一）。
- **对自研 WorldBox-like 的落点**：不必一步到多人；但只要保持“所有跨端影响走命令流 + 确定性随机 + 状态哈希”，未来加联机不需要重写模拟层。

## Essence 19｜渲染侧：延迟渲染队列 + 小地图增量更新

- **机制**：`RenderQueue` 把 `draw_terrain/draw_objects/draw_bobs` 的绘制请求先入队（按 program/z/opaque 排序），再在帧末批量提交，以减少 GL 状态切换与纹理切换（`render_queue.h:40-197`）；`MapView::do_draw` 在 `kObjects` 锁内填充队列（`panel.cc:427-432` 的宽锁即在 `do_redraw_now` 中），`game_renderer.cc:53-105` 调 `draw_terrain`；小地图由 `MiniMapLayer` 维护脏区/增量绘制（`minimap_renderer.h:35-100`）。注释明确说曾实验“非重叠矩形并行绘制”，因未达预期性能而放弃（`render_queue.h:63-66`）。
- **设计洞察**：在“逻辑线程会锁世界”的架构下，渲染侧的价值是**最小化持锁工作量**与 GL 提交次数：先快照式入队，排序后统一画；放弃并行实验说明并发渲染不是 Widelands 的瓶颈，同步/逻辑才是。小地图增量避免每帧重画整张缩略图。代价是队列本身有内存/排序开销；渲染命令只依赖已渲染状态，若对象在入队后被逻辑线程销毁需要 `OPtr` 或延迟销毁保护[推断]。
- **可迁移模式**：
  ```
  frame: lock(kObjects); draw_world_into_queue(); unlock
         queue.sort(by program, z, opaque); flush(); clear()
  minimap: on terrain/object change -> mark dirty cells; redraw only dirty rect
  ```
- **适用边界与代价**：延迟队列增加一帧延迟（对 RTS 可接受）；排序在实体多时是 O(n log n)；若做 GPU instancing/多线程渲染，需要不同架构（Widelands 未采用）。宽锁使 UI 与逻辑互相拖累。
- **对自研 WorldBox-like 的落点**：若是 2D 瓦片/精灵，直接用引擎的批处理或简单“按层排序后一次画”；重点是“锁内只拷贝/记录，锁外绘制”，避免逻辑帧被 GPU 等待。

## Essence 20｜建筑设置与输入队列：让玩家意图可序列化地影响生产

- **机制**：`ProductionsiteSettings` 含 `ware_queues/worker_queues: map<DescriptionIndex, InputQueueSetting{max_fill, desired_fill, priority}>` 与 `stopped`；`WarehouseSettings` 含 `ware_preferences: map<DescriptionIndex, StockPolicy>`、`worker_preferences`、`launch_expedition_allowed/launch_expedition`、`desired_capacity/max_garrison/soldier_preference`（`building_settings.h:42-131`）；`InputQueue`（`ware/worker` 队列）按 `max_size/max_fill/consume_interval/callbackfn` 自动创建 `Request`（`input_queue.h:40-284`）。设置经 `CmdChangeBuildingSettings`（PlayerCommand）下发，UI 与网络不直接改建筑。
- **设计洞察**：玩家“调优先级/设定库存目标”这类操作本质上是玩家命令，必须可同步可回放，所以建筑的可变设置被抽成对象（不是 UI 直接改字段），并支持“本地预览/恢复”。`InputQueue` 把“缺料自动请求”封装成队列行为，生产程序只问“队列有没有料”。代价是设置模型较厚（每类建筑一份 settings 结构），新增设置的序列化与 UI 同步繁琐。
- **可迁移模式**：
  ```
  BuildingSettings { input queues per ware/worker; stopped; military/warehouse extras }
  UI edit -> PlayerCommand(CmdChangeBuildingSettings) -> apply locally; broadcast if host
  InputQueue: max_size (buffer cap), max_fill (request threshold), request on consume: need = max_fill - current
  ```
- **适用边界与代价**：`map<DescriptionIndex>` 的迭代顺序在同步中必须稳定（存档重建时也一致）；`desired_fill` 等字段语义要靠文档；过度可配会让 AI 与平衡更难。
- **对自研 WorldBox-like 的落点**：任何“玩家可调的经营参数”都走命令对象而非直接改状态；输入缓冲用“阈值触发请求”而不是每帧轮询。

（共 20 条；每条均可回溯到 `APPENDIX.md` §E 的锚点与 `REPORT.md` 对应章节。）