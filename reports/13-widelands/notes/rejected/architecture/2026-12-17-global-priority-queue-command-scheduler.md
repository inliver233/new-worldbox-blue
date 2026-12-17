# Agent Note: 全局 priority_queue 作为唯一命令调度器（被否）

Status: rejected — 大对局中全局堆比较成为性能瓶颈，已由定长桶时间轮替代

## Problem

Widelands 的命令需要按 `duetime` 顺序执行，并保证同一毫秒内的顺序在各端一致，以便回放与多人同步。最直接的实现是维护一个按 `(execution_time, serial, type)` 排序的全局优先队列：`enqueue` 时 push，每帧 `run_queue` 时循环取 `top()` 直到 `top().duetime > now`。问题是：命令量随游戏时长与版图规模增长，一个中后期对局里同时挂起的命令（经济定时器、`CmdAct`、AI、网络检查、回放同步）可达数万到数十万条；该方案在性能测试中成为瓶颈（源码注释原文：`This proved to be a performance bottleneck on big games`，`repos/13-widelands/src/commands/cmd_queue.h:30-32`）。同时，存档必须保存所有未执行命令并按时间顺序恢复，全局堆的序列化需要完整遍历且恢复时重建堆（O(n)）。

## Proposal

（以下是源码注释记录的被否方案，作为历史提案留档，不再是当前实现。）

- 数据结构：`std::priority_queue<CmdItem>`（或可遍历堆），排序键 `(duetime, category, serial)`，`CmdItem{Command* cmd; int32_t category; uint32_t serial}`。
- 入队：`cmds_.push(item)`，O(log n)。
- 推进：`while (!cmds_.empty() && cmds_.top().duetime <= t) { pop; sync_write(kRunQueue, ...); execute; }`。
- 存档：遍历堆复制未执行项，按 `duetime` 排序后写入 `GameCmdQueuePacket`；读档时逐项 push 重建堆。
- 版本标记：`CmdQueue::nextserial_` 统一分配 serial；同一毫秒的顺序由 `(category, serial)` 打破，以保持跨端一致。

## Alternatives considered

- **定长哈希桶时间轮（最终采用）**：`std::vector<std::priority_queue<CmdItem>>` 大小 65536，按 `duetime % 65536` 定位；桶内堆只比较同桶命令，O(1) 找到当前毫秒的桶，推进与入队都避免全局堆的 O(log n) 比较；内存固定、缓存友好；代价是保存需要遍历全部 65536 个桶直到找不到新命令（`cmd_queue.h:34-46`）。该方案直接回应了全局堆的性能痛点，因此本提案被否。
- **稀疏 `unordered_map<gametime, priority_queue>` 时间桶**：同样 O(1) 定位，但桶随游戏时长膨胀、哈希开销大、保存要全表排序；源码注释记载作者也考虑/使用过 hash_map 思路，最终选择定长 65536 取模以把内存与遍历行为固定下来（`cmd_queue.h:34-40`）。
- **分片堆（按时间区间分桶，每桶一个堆）**：介于两者之间，但需要处理桶边界与跨桶顺序，复杂度未换来明显收益。
- **改用分层时间轮（hierarchical timing wheel）**：更通用、支持任意长延时，但对“必须可序列化、同毫秒顺序确定、逐毫秒同步流记录”的游戏语义并无额外好处，且实现与验证成本更高。

## Risks

- **性能风险（当时被否定的直接原因）**：全局堆的每次比较都可能触及多个命令的 `duetime/category/serial`，随机访问且缓存不友好；在命令数达到数万至数十万的大对局中，`run_queue` 的探顶/弹出与 `enqueue` 的 push 都成为逻辑帧热点。源码注释直接记载该方案“proved to be a performance bottleneck on big games”，并由定长桶时间轮取代（`repos/13-widelands/src/commands/cmd_queue.h:30-46`）。
- **存档风险**：恢复时逐项 push 重建堆的复杂度 O(n log n)；写入时需排序复制整个堆，命令多时会拉长存档停顿（存档持有 `kObjects+kLua` 锁）。
- **重提条件**：只有当命令量稳定在很小规模、或改用线性时间堆/分桶结构并自带基准测试证明没有回归时，才可能重新考虑“全局有序结构”；源码注释的存在本身就是为了让后来者知道这条路已经被实测走过。

## Consequences（若按本提案实现）

- **收益**：实现简单、逻辑直观；任意两点插入 O(log n)；不依赖最大时间跨度。
- **代价**：大对局中堆顶比较（尤其比较同 duetime 的 serial/category）与随机内存访问成为热点；`run_queue` 每帧都要对全局堆做探顶；保存要复制整个堆并排序，内存峰值与停顿时间增加；无法利用“同一毫秒的命令都聚集”这一局部性。
- **结论**：该提案在真实游戏规模下被实测否定，当前代码使用时间轮版本；如未来命令数量仍增长，应在桶内/分桶层面优化而不是退回全局堆。这份被否记录用于防止后续维护者“简化”回全局 priority_queue——源码注释 `cmd_queue.h:30-46` 是该结论的一手证据。
