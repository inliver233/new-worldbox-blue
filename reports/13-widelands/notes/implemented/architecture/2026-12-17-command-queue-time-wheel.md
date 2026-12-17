# Agent Note: 最值得抄的架构决策——以定长桶时间轮命令队列作为唯一模拟推进器

Status: implemented

## Problem

Widelands 是确定性锁步 RTS：同一局游戏的 UI 线程、逻辑线程、网络客户端/主机与回放器要看到完全一致的模拟结果。旧实现把全部待执行命令放进一个按 `(execution_time, serial, type)` 排序的全局 `priority_queue`，在大对局中该结构成为性能瓶颈（`repos/13-widelands/src/commands/cmd_queue.h:30-38` 的注释原文记录了这段历史）。此外，实体行动（`CmdAct`）、经济平衡（`CmdCallEconomyBalance`）、网络同步检查（`CmdNetCheckSync`）、回放同步写入（`CmdReplaySyncWrite`）与回放同步读取（`CmdReplaySyncRead`）都依赖“未来某一毫秒被唤醒”，需要一个统一、可序列化、可回放、可跨端一致的延迟调度机制。若每个子系统自建计时器，存档要分别遍历、回放要重放多条时间线、网络也要为每种计时器设计同步方式，复杂度会爆炸。

## Decision

`CmdQueue` 是唯一的模拟时间推进器，所有会改变世界或依赖世界时间的延迟工作都是一个 `Command`。

- **数据结构**：`std::vector<std::priority_queue<CmdItem, ..., CmdItemCompare>> cmds_`，大小 `kCommandQueueBucketSize = 65536`（`src/commands/cmd_queue.h:28,90-96`）；`enqueue()` 把命令放入 `duetime % kCommandQueueBucketSize` 桶（`src/commands/cmd_queue.cc:73-95`）。
- **三层命令契约**：`Command` 只要求 `duetime_`；`GameLogicCommand` 必须可存档并与所有端一致；`PlayerCommand` 再带 `sender_` 与 `cmdserial_`，用于网络与回放序列化（`src/commands/command.h:37-122`）。桶内比较键把 `category`（nongamelogic=0 / gamelogic=1 / playercommand=2）与 `serial` 作为次要排序，保证同一毫秒内执行顺序确定（`src/commands/cmd_queue.h:51-73`）。
- **推进方式**：`run_queue(delta, gametime)` 以 1 ms 为步长推进（`src/commands/cmd_queue.cc:97-129`）：每执行一条命令前向同步流写入 `SyncEntry::kRunQueue + duetime + cmd.id()`（`cmd_queue.cc:114-119`），随后调用 `c.execute(game_)`。`Game::think()` 每帧调用 `cmdqueue().run_queue(Duration(ctrl_->get_frametime()), get_gametime_pointer())`（`src/logic/game.cc:882-883`）。
- **延迟工作的注册方式**：`MapObject::schedule_act()` 把 `CmdAct` 入队并记录 `actid_`（`src/logic/map_objects/map_object.cc:540-551`）；经济通过 `Economy::start_request_timer()` 排入 `CmdCallEconomyBalance`（`src/economy/economy.cc:723-736`），并在 `balance(timerid)` 中丢弃过期定时；回放写入器靠 `CmdReplaySyncWrite` 执行后再排下一条 200 ms 后的自己（`src/commands/cmd_replay_sync_write.cc:27-32`）。
- **跨线程入队**：UI 线程调用 `Game::send_player_command` 时因不是逻辑线程，命令进入 `pending_player_commands_`（`kCommands` 锁），逻辑线程在 `Game::think()` 开头排空；过期 `duetime` 被顺延（`src/logic/game.cc:850-868,1039-1064`），随后经控制器分配 `cmdserial` 并先写回放入队（`game.cc:1056-1064`）。
- **存档**：`GameCmdQueuePacket` 遍历非空桶保存未执行命令；读档后同一条时间线继续。对不在桶内当前时间窗口的命令无需扫描。

## Alternatives considered

- **全局 `priority_queue` 按时间排序（旧方案）**：最直观，任意插入 O(log n)，取最小 O(1)。但每次推进都要比较全局堆顶，大对局中命令数量可达数十万，堆比较与缓存不友好使其成为瓶颈；源码注释明确说“This proved to be a performance bottleneck on big games”（`src/commands/cmd_queue.h:30-38`）。
- **`unordered_map<gametime, priority_queue>` 稀疏时间桶**：同样能按时间定位，但桶数随游戏时长增长，且每次保存必须完整遍历整张 map 并按时间排序，哈希开销与内存膨胀换来的只是省掉 65536 个空 vector 的固定开销；现有注释说明作者最终选择“constant size hash_map of priority_queues”，以固定 65536 桶取模实现 O(1) 访问，代价是保存时需要“traverse till we no longer find any new command”（`cmd_queue.h:36-46`）。
- **每个子系统独立计时器/线程**：例如经济独立线程、AI 独立线程、动画计时器各自为政。这会立即破坏确定性与存档一致性，且需要锁协调世界，Widelands 正值去线程化时期，明确不开新线程（见 [粗粒度锁与双线程架构](../../implemented/architecture/2026-12-17-two-thread-gross-lock-borrowing.md)）。
- **协程/调度器库（如 Boost.Asio 定时器、fiber）**：跨平台且功能强，但无法把“待执行状态”按固定字节格式写入存档，也无法保证跨客户端一致的排序与毫秒级重放；且与已有的 `CmdQueue` 同步流校验无法对齐。
- **事件驱动 sleep 到下一到期时间（不逐毫秒步进）**：可省 CPU，但命令执行期间可能产生 `duetime` 已过或同一毫秒的新命令，跨端一致性与同步流中的 `kRunQueue` 记录都会变得难以定义；源码的逐毫秒结构让“同毫秒排序键”足够简单。

## Consequences

**收益**：

- 存档、回放、网络同步共用一条命令时间线：回放只需记录 `PlayerCommand` 与 `CmdReplaySync*`，同步校验只需在命令流上打哈希；`Game::logic_rand()` 同样写入同步流（`src/logic/game.cc:1027-1032`）。
- 桶访问 `duetime % 65536` 与桶内堆操作在大对局里明显优于全局堆（源码作者实测结论），且定长内存可预测。
- 延迟逻辑“可序列化”是自动的：任何新系统只要以 `GameLogicCommand` 形式排期，就立刻获得存档/回放/网络能力；`CmdAct` 通用调度全部实体，避免每类实体写计时器代码。
- `serial` 与 `category` 的次排序键让“同一毫秒内谁先谁后”与玩家命令顺序在各端一致，`PlayerCommand::cmdserial` 由主机分配，是跨端一致性的基石。

**代价与边界**：

- 1 ms 步进的循环成本随每帧 `delta` 线性增长；单机控制器把帧时长封顶 1000 ms 防卡顿后补课雪崩（`src/logic/single_player_game_controller.cc:57-59`）。
- 65536 桶固定占用 `vector` 开销；若未来帧时长可能超过 65536 ms，需要扩容或改用环形时间轮，而当前实现并未防御。
- 保存必须遍历全部 65536 个桶，且“直到找不到新命令”的语义要求桶内有序，复杂度取决于游戏后期未执行命令（如长周期 `CmdCallEconomyBalance`）的数量；新增长周期命令会让存档遍历变慢。
- 命令只记录 `duetime`，因此依赖“逻辑线程把新命令的 duetime 设为绝对游戏时间”；任何绕过 `CmdQueue` 的本地计时器都会破坏确定性，需要代码审查兜底。
- 同步流写入与哈希是额外开销，且只证明“分叉已发生”，定位仍需 `.wss` 摘要。

**与替代路线的关系**：本决定否决了旧全局堆方案与稀疏哈希桶；该历史记录见 [被否：全局 priority_queue 命令调度](../../rejected/architecture/2026-12-17-global-priority-queue-command-scheduler.md)。对自研 WorldBox-like 项目，这是首选借鉴项：即使单机原型，也值得从第一天把“行为唤醒、经济结算、AI 决策、自动存档、事件触发”全部接到一个定长时间轮上，后续的回放、调试与联网能力几乎免费获得。
