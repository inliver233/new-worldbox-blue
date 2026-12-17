# Agent Note: 用协作式核心锁（CoreSuspender）在每帧固定让出点串行化外部访问

Status: implemented

## Problem

DF 是“模拟线程 + 渲染/主线程”的双线程程序。DFHack 的控制台线程、RPC 服务线程与插件自建线程需要在任意时刻读写 `df::global::world` 等大量可变对象并共享同一个核心 `lua_State`；如果模拟线程在读写中途继续推进，向量重分配会导致悬垂指针，Lua 栈也会被并发破坏。另一方面，渲染线程必须持续响应 SDL 事件与显示最新帧，不能被外部工具阻塞。

## Decision

模拟线程在 `Core::InitSimulationThread` 中通过线程局部对象 `MainThread::suspend()` 长期持有 `Core::CoreSuspendMutex`（`std::recursive_timed_mutex`，`library/include/Core.h:361-366`、`library/Core.cpp:1276`）。`Core::Update` 每帧在 `doUpdate` 之后、返回之前执行 `CoreWakeup.wait(MainThread::suspend(), [this]{ return toolCount.load() == 0; })`（`library/Core.cpp:1662-1664`），这是模拟线程唯一主动释放锁的位置。

外部线程使用 RAII 的 `CoreSuspender`：构造时先 `toolCount.fetch_add(1)` 再 `lock()`；锁内通过 `ownerThread` 记录当前持有者，嵌套构造因递归锁而合法；析构时若为最外层则调用 `Lua::Core::Reset` 清空共享 Lua 栈、恢复 `ownerThread`、解锁并 `toolCount.fetch_add(-1)`，计数归零时 `CoreWakeup.notify_one()`（`library/include/Core.h:385-520`）。先递增 `toolCount` 再阻塞的设计保证模拟线程不会在“有工具正在赶来”时观察到计数为 0。`Core::getLuaState()` 断言调用者 `isSuspended()`（`Core.h:242-245`）；插件命令默认在 `CoreSuspender` 内调用，除非声明 `unlocked`（`library/PluginManager.cpp:557-573`）；RPC 函数默认加锁，除非声明 `SF_DONT_SUSPEND`（`library/include/RemoteServer.h:44-52`）。

渲染线程被显式禁止取锁：`CoreSuspenderBase` 构造断言当前线程不是 `df_render_thread`（`Core.h:392-400`）。`ConditionalCoreSuspender` 以 `try_lock_for(100ms)` 尝试获取（`Core.h:493-505`）。完整的线程模型与锁顺序（core → plugin manager → plugin access）记录在 `docs/dev/CoreSuspender.rst:15-40`、`204-230`、`313-355`。

## Alternatives considered

- **用操作系统挂起线程（历史方案）** — 最强论据是挂起即冻结，外部线程无需协作；但无法只停模拟线程而让渲染线程继续，且被挂起的线程可能持有其他锁导致死锁。`docs/dev/CoreSuspender.rst:26-30` 明确记录 DFHack 已不再用 OS 设施挂起线程，改为模拟线程每帧协作让出。
- **无锁快照复制** — 外部工具读取世界对象的深拷贝副本，不阻塞模拟；但 DF 对象图巨大、指针密集且每帧变化，复制成本与一致性维护均不可接受，写操作也无从落回。
- **只允许在模拟线程执行的命令队列** — 概念最简单且无锁；但控制台交互、长耗时工具与 RPC 客户端会被延迟到后续帧或被迫拆成协程；DFHack 仍需要“停在帧边界、工具独占执行”的语义，因此选择协作锁加协程让出（`Lua::RunCoreQueryLoop`，`library/LuaTools.cpp:1241-1310`）的组合。

## Consequences

- **收益**：任意外部线程只需构造 `CoreSuspender` 即可获得一致的世界视图与独占 Lua 状态；无工具等待时每帧代价仅一次原子读；嵌套加锁与多工具排队由递归锁与 `toolCount` 统一处理。
- **代价与已知上限**：模拟线程每帧只有一个让出点，获取锁最多等待一整帧；持锁跨 I/O、等待输入或 join 线程会冻结模拟甚至死锁；渲染线程持有锁之外仍读取被外部修改的对象（`gps`/`enabler` 等），故“冻结”不覆盖渲染侧竞争；最外层释放会清空共享 Lua 栈，调用者不能把 Lua 栈内容带出临界区；关闭阶段锁不再同步。重访信号：若自研引擎改为单线程模拟或命令队列模型，应重新评估是否需要该锁。
