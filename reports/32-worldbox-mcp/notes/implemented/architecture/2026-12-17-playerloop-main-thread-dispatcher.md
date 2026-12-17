# Agent Note: 用 PlayerLoop 注入的主线程调度器驱动 Unity 游戏状态

Status: implemented

## Problem

WorldBoxBridge 是一个注入 Unity 2022.3.60f1（Mono）游戏的 BepInEx 5 插件，所有 HTTP 请求最终都要读写 `Assembly-CSharp` 中的游戏对象。Unity 要求游戏状态只能在主线程访问；但在 WorldBox 0.51.2 上，BepInEx 插件 `Awake` 期间创建的 `MonoBehaviour`（即使放在 `DontDestroyOnLoad` 对象上）会在不久后被静默销毁，`Update()` 直接停摆且不抛异常。如果把请求处理或帧驱动挂在 `MonoBehaviour.Update` 上，桥会在启动后悄悄失效；如果让 HTTP 线程直接调游戏 API，则会无报错地破坏游戏状态。需要一个不依赖 GameObject 生命周期、可从任意线程投递工作、且不会因请求风暴把主线程拖垮的调度机制。

## Decision

插件在 `Plugin.Awake` 中调用 `MainThreadDispatcher.Bootstrap`，取 `PlayerLoop.GetCurrentPlayerLoop()`，递归查找 `Update` 阶段，把自定义子系统 `WorldBoxBridgeTick`（`updateDelegate = Tick`）追加为该阶段的最后一个子节点，再 `PlayerLoop.SetPlayerLoop(loop)`（`mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:94-116`、`357-394`）。调度器提供两种投递原语：

- `RunOnMainThreadAsync(Func<T> work, TimeSpan? timeout, CancellationToken)`：把一次性 `Action` 放入 `ConcurrentQueue<PendingAction>`，返回 `TaskCompletionSource<T>` 的任务；默认排队超时 `DefaultTimeout = 30s`（`MainThreadDispatcher.cs:59`、`119-165`）。
- `RunPerFrameOnMainThreadAsync<T>(Func<bool> step, Func<T> onCompleted, ...)`：注册每帧执行一次的 `PerFrameJob`，`step` 返回 false 即完成；注册前必须先通过 `ConcurrencyGate JobSlots`（容量 `MaxActiveJobs = 32`），满则立即以 `DispatcherSaturatedException` 拒绝而不是排队（`MainThreadDispatcher.cs:69-84`、`192-252`）。

每帧 `Tick` 的执行顺序固定：先自增 `UpdateCount`、采样 `LastTick = Time.frameCount` 与 `UnityVersion`；把 `IncomingJobs` 全部转入仅主线程访问的 `List<PerFrameJob> ActiveJobs`（在排空动作队列之前，保证动作里注册的 job 至少下一帧才 step）；逆序对每个 `ActiveJob` 调 `RunStep()`，结束或异常都移除并归还 `JobSlots` 槽；最后从动作队列最多出队 `maxPerFrame = 32` 个 `PendingAction`，每个先查 `IsAlreadyDone`、再查 `DateTime.UtcNow > Deadline`（超时才 `OnTimeout()`），然后 `try { pending.Run() }`（`MainThreadDispatcher.cs:280-351`）。

关键语义边界：30s 是**排队 deadline** 而不是看门狗，检查发生在动作开始运行之前；动作一旦开始就在帧内同步跑完，主线程没有任何机制能中断它（`MainThreadDispatcher.cs:30-35`、`337-341`；`docs/game-api-notes.md:338-347`）。因此任何可能阻塞的 I/O（读存档、开文件、锁）都不得入队；`load_world` 因此声明 `RequiresMainThread => false`，在线程池解析路径并读文件，只把 `SaveManager.loadMapFromBytes` 编组到主线程（`mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-56`、`196-211`）。HTTP 层在 `ExecuteCommandAsync` 中按 `RequiresMainThread` 分流：true 走调度器，false 走 `Task.Run`，并统一套 60s `CommandBackstop`（`mod/src/WorldBoxBridge/Http/HttpBridge.cs:584-645`）。

插件 `OnDestroy` 故意不释放桥，因为该回调在 `Awake` 后很快触发；桥依靠 `HttpBridge._alive` 静态引用与非后台 accept 线程保活，仅在 `OnApplicationQuit` 释放（`mod/src/WorldBoxBridge/Plugin.cs:108-133`；`HttpBridge.cs:38-43`、`146-162`）。

## Alternatives considered

- **BepInEx 插件 `MonoBehaviour` + `Update()` 协程** — 最直接、Unity 惯用法。但在 WorldBox 0.51.2 上该 GameObject 在 `Awake` 后不久被销毁，`Update` 无声停止，故障最隐蔽；PlayerLoop 表项不属于托管组件，不受该生命周期影响（`MainThreadDispatcher.cs:18-28`；`docs/game-api-notes.md:286-289`）。
- **让 HTTP 处理线程直接调用游戏 API，或用锁保护** — 省掉一帧延迟，但 Unity API 与游戏全局可变状态都不能在非主线程访问，后果是状态损坏且无异常；项目把“所有 Unity API 调用都在主线程”列为不可违背不变量（`docs/architecture.md:123-128`）。
- **在调度器里对动作执行加超时取消/看门狗** — 听起来能防止卡死，但 net462 上线程无法被安全中止，强行超时只会让动作半途而废或继续在后台改状态；项目选择承认无法中断，转而要求阻塞操作不进入主线程（`docs/game-api-notes.md:338-347`）。
- **只用一个无界队列、不设每帧预算** — 实现更简单，但请求突发会让单帧处理任意多动作导致卡顿，且 `pulses` 这类 25s 长任务会无限堆积；项目用 `maxPerFrame = 32` 与 `MaxActiveJobs = 32` 双上限，满时返回 `503 BUSY` 让调用方重试（`MainThreadDispatcher.cs:37-40`、`69`；`docs/architecture.md:144`）。

## Consequences

- **收益**：主线程调度独立于 Unity 组件生命周期；在任何帧率与请求并发下，桥对单帧最多消耗 32 个排队动作与 32 个跨帧 job 的时间，过载表现为可重试的 `503 BUSY` 而不是游戏卡死；同一套原语同时服务一次性命令与 `invoke_power(pulses)` 这种每帧重复动作。
- **代价与已知上限**：主线程命令至少有一帧延迟；排队超时是 30s，但 handler 兜底 60s，实际长任务（pulses 预算 25s）必须自行限时；已开始的动作不可中断，所以调用方仍须保证不在主线程做阻塞调用；若其他插件重置 PlayerLoop 丢掉本子系统，调度器停止 tick，已占用的 32 个 job 槽不会归还，后续 per-frame 请求会持续 `BUSY`（`MainThreadDispatcher.cs:76-83`）。
- **必须重访的信号**：若未来把命令改成 `RequiresMainThread=true` 且方法内使用 `await`，续体会经 Unity 同步上下文回到主线程但绕开调度器的排队 deadline 与 `maxPerFrame` 上限（`mod/src/WorldBoxBridge/Commands/ICommand.cs:32-54`）。
