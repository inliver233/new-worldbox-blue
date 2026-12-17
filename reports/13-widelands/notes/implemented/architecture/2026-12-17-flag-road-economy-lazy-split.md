# Agent Note: 旗-路-搬运工经济的双经济与延迟分裂

Status: implemented

## Problem

Settlers II 式经济由“旗（节点）+ 路（边）+ 搬运工（边上的运输者）+ 仓库（区域中心）”构成。要让数百到上千个旗、上千栋建筑与工人在大图上持续运转，并让玩家拆路/建路/战争摧毁随时发生，必须回答四个问题：

1. **连通区域（经济）如何维护**：建路合并、拆路分裂，若每次拆路都立即 BFS 重算经济，战争期一次性摧毁大量旗与路会触发级联重算，导致单帧长时间卡顿。
2. **“货”和“工人”是否共享同一路网**：水路上的渡船可以运货但不能运工人，若为二者分别维护完全不同的网络结构，代码重复度高。源码注释原文解释该设计追求 “the least amount of code duplication”（`repos/13-widelands/src/economy/economy.h:70-87`）。
3. **库存目标如何分布**：每个仓库希望保有某些物资，但同一经济内可能有多个仓库与多个供给点，需要把目标量分摊到区（district），否则会出现“所有仓库都要求同一份库存”的重复计账。
4. **供需如何匹配与调度**：建筑与工地不断发出 `Request`，仓库/旗/船提供 `Supply`，需要按优先级、距离与等待时间匹配，并让搬运工/工人实际执行逐跳搬运。

这些问题同时牵涉存档、回放、多人同步（经济平衡过程中的每一次匹配都要写入同步流，否则各端结果分叉）。

## Decision

经济被拆成“两个平行经济 + 一套请求/供给/在途对象 + 一个由命令队列驱动的五阶段平衡例程”，**没有独立经济线程**。

- **双经济**：每个可持有经济的对象（旗、建筑、路）挂两个 `Economy`：`wwWARE` 与 `wwWORKER`（`src/economy/economy.h:57-88`；`WareWorker` 定义见 `src/logic/map_objects/tribes/wareworker.h:29`）。`Waterway` 只合并 ware 经济，因此一条靠渡船连通的网络对货物是一个经济、对工人仍是两个经济，直接由数据结构表达，不需要特判。
- **合并即时、分裂延迟**：建路时两端旗的 `attach_road` 触发 `Economy::check_merge(f1, f2, wwWARE/wwWORKER)`，若属于不同经济则合并（较小并入较大，更新目标库存、移旗、发 `NoteEconomy`）（`src/economy/economy.cc:127-154`）。拆路时只把端点对推入 `split_checks_`（`OPtr<Flag>` 对），由后续平衡中的 `check_splits()` 统一判定：用零启发式 `RouteAStar<AStarZeroEstimator>` 或 Dijkstra 判断两端是否仍连通，不连通则按可达集合拆分；任一端点已销毁时比较可达集合大小是否等于全部旗数（`economy.cc:156-220`）。这直接来自头文件注释对“级联分裂可能耗掉大量处理时间”的说明（`economy.h:70-82`）。
- **平衡五阶段**：`Economy::balance(timerid)` 顺序执行 `check_splits` → `recalc_districts`（多源 Dijkstra 按距离把旗分配给最近仓库，`economy.cc:1252-1283`）→ `create_requested_workers`（`economy.cc:991-1133`）→ `balance_requestsupply`（`economy.cc:894-989`）→ `handle_active_supplies`（`economy.cc:1162-1244`）→ `check_imports`（`economy.cc:1289-1367`）；整个例程由 `Economy::start_request_timer()` 排入的 `CmdCallEconomyBalance` 在 200 ms 后由逻辑线程调用（`economy.cc:723-736,1370-1390`）。
- **Request / Supply / Transfer**：`Request` 记录 `type_/index_/count_/target_/requirements_/transfers_/callbackfn_`，并缓存目标具体类型的指针（生产建筑/仓库/工地，省掉热路径 `dynamic_cast`，`src/economy/request.h:54-164`）；`Supply` 提供者只有 `kWarehouse/kFlagOrRoad/kShip` 三类（`src/economy/supply.h:35-115`）；每次匹配调用 `Request::start_transfer` 创建 `Transfer`（`src/economy/request.cc:412-450`），搬运工或工人按 `Transfer::get_next_step()` 逐跳执行（`src/logic/map_objects/tribes/worker_tasks/transfer.cc:32-231`）。
- **匹配算法**：`find_best_supply` 先分“同区 / 跨区（import）”两段筛选，用 `Router::find_nearest` 对多个候选旗做一次多源 A*，得到最近的供给与路线（`economy.cc:739-890`）；`balance_requestsupply` 用最大堆按 `priority = weighting(priority) × max(1, now - req_time) × max(1, 30000 - cost)` 配对（`request.cc:282-350`），`process_requests` 写同步流 `kProcessRequests`，`start_transfer` 写 `kStartTransfer`（`economy.cc:894-989`）。
- **旗与搬运**：旗容量 8（`src/economy/flag.h:67-242`），`Flag::add_ware` 依 `剩余步数 < 3 → +2; == 3 → +1` 与请求归一化优先级决定 `PendingWare.priority`（`flag.cc:443-479`）；`Flag::call_carrier` 找到对应方向的路并通知搬运工（`flag.cc:711-801`）；搬运工 `taskRoad`/`start_task_transport` 由 `src/logic/map_objects/tribes/worker_tasks/carrier_road.cc:30-121` 驱动；到站后 `Road::pay_for_road` 与 `charge_wallet` 维护道路钱包，超过 900（1.5×600）且不忙时请第二个搬运工，上限 1500（`road.cc:457-524`，常量见 `road.h:43-44`）。
- **可序列化**：`Economy` 的成员、`TargetQuantity`、`supply_list_`、`split_checks_` 与 `request/supply` 对象由 `GamePlayerEconomiesPacket` 等 packet 保存；加载时恢复后重建缓存（`src/economy/supply_list.h:40-58` 特别要求迭代顺序平台无关，避免存档/同步漂移）。

## Alternatives considered

- **立即分裂（拆路即 BFS 重算）**：语义最直观，玩家拆路后下一帧所有库存/请求即正确。但源码注释明确记下反对理由：战争或拆大网络时会级联触发大量分裂计算，“could take a lot of processing time”（`economy.h:70-82`）；且拆路发生在 `CmdDestroyFlag` 执行路径内，会拉长单条命令执行时间、影响逻辑线程响应性。
- **独立经济线程**：初看符合“把经济从游戏逻辑剥离出来”的呼声，但经济读写与建筑/旗/工人状态强耦合，需要与逻辑线程频繁加锁或做消息传递；更致命的是它会打乱确定性同步流顺序。本仓库的实际选择是把经济做成 `GameLogicCommand`（`CmdCallEconomyBalance`，`src/commands/cmd_call_economy_balance.cc:48-52`）在逻辑线程内定时平衡，并写同步流以保证多人一致。
- **单一经济把货与工人混在一起**：代码量少，但渡船场景下必须为“工人不可船运”加大量特判（路类型检查、水陆切换等）；双经济用“两份图”换“零特判”，并且 `RoutingNode` 内本来就为两种经济各存一套寻路状态，边际结构成本有限。
- **全局市场式匹配（每次请求遍历所有供给）**：实现简单但 O(requests × supplies) 且跨区请求会绕远；Widelands 用“经济内候选 + 同区优先 + 仅当直线距离 ≥ 8（`kTryImportThreshold`，`economy.cc:42`）才允许跨区 import”的启发式，把成本限制在局部。
- **把库存目标设为全局常量（每建筑/每经济各自计）**：无法表达“一个区的总需求由多个仓库均摊”；`TargetQuantity` 加 `recalc_districts` 的多源 Dijkstra 是对“仓库作为区中心”的自然结果，用户无需手工配置。

## Consequences

**收益**：

- 拆路的计算被推迟并合并到 200 ms 一次的平衡周期，最坏情况（大批旗被毁）只触发一次 `check_splits` 批量处理；`OPtr` 端点保证被毁旗的悬垂安全。
- 双经济让水路/港口逻辑不需要在货物与工人路径上分叉；`economy.h:84-87` 的注释直接说明该方案“minimizes code duplication”。
- 所有匹配结果（`kProcessRequests`、`kStartTransfer`、`kHandleActiveSupplies`）进入同步流，成为多人一致性哈希的一部分；经济状态可完整存档与回放。
- 优先级公式同时考虑请求类型、等待时间与距离，天然避免“远距离低优先级请求饿死近处请求”与“新请求永远插队”两个极端；`Request` 被逐出的工人有 18 s 黑名单（`request.cc:277-296`），防止来回搬运抖动。
- 供给 non-active 时用 `idletime = now + 15000 + 2*cost - required_time` 判断暂缓（`economy.cc:918-930`），把“现在就需要”和“以后才用”区分开，减少无效在途运输。

**代价与边界**：

- 延迟分裂意味着最多约 200 ms 内区中心与目标库存是旧的，可能出现短暂不合理调度；源码接受这一近似。
- `balance()` 在逻辑线程中可能一次处理大量请求，大帝国后期经济轮询是 CPU 热点之一[推断]；`possible_imports_/possible_supplies_/possible_flags_/seen_flags_` 复用缓冲与 `nexttimer` 节流（`economy.h:280-285`、`economy.cc:1370-1390`）都是为此。
- `Supply`/`Request` 生命周期靠手工连接/断开与 `OPtr` 维护，是历史上很多崩溃与悬垂 bug 的温床[推断]；`supply_list.h:51-52` 的 TODO 说明容器替换还受“迭代顺序需平台无关”的约束。
- 同一套经济系统不支持并行处理：所有平衡在逻辑线程串行执行，受 `kObjects` 等全局粗锁约束；若未来要大帝国性能，可能需要把“无状态匹配”抽成可并行阶段，但必须先解决同步流顺序问题。
- 新系统若绕过 `Economy` 直接移动货物/工人，会破坏库存、同步与存档一致性；必须通过 `Request`/`Transfer` 或 `create_requested_worker` 等既有入口。

**与其他决定的关系**：经济平衡作为 `GameLogicCommand` 依赖 [命令队列时间轮](../../implemented/architecture/2026-12-17-command-queue-time-wheel.md)；经济内的可见性由 `Player::Field` 与视野规则驱动（见 `src/logic/player.h:210-360`）。对自研 WorldBox-like 的落点是：任何“连通区域/运输网络/势力范围”都应采用“合并即时 + 分裂延迟 + 周期结算”，并坚持把平衡结果写入同步/事件日志。
