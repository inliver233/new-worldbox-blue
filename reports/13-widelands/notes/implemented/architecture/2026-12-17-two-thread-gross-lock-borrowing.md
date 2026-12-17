# Agent Note: 逻辑线程与 UI 线程用粗粒度帧锁与锁借用协作

Status: implemented

## Problem

Widelands 的界面（SDL/OpenGL 绘制、鼠标键盘事件）与游戏逻辑必须并行：一方面要在逻辑帧卡顿或长时间运行时保持窗口可响应（重绘、平移地图、菜单输入），另一方面逻辑必须按固定节奏推进且与渲染读取的世界状态一致。游戏历史上曾出现多个线程（含已废弃的独立经济线程、寻路线程等），但确定性锁步要求世界状态的修改顺序唯一，多线程写世界会引入不可复现的竞态。仓库中还有大量 Lua UI 插件、场景脚本与 GTK 之外的 UI 代码直接遍历世界对象；若把它们全部改为“向逻辑线程投递消息”，改造成本与延迟都很高。

因此需要一个折中方案：只有两条执行线程（UI 主线程与逻辑线程，外加 Asio 网络线程），世界对象由一组显式命名的互斥锁保护，且允许逻辑线程在“需要查询 UI/脚本状态”时临时借用 UI 线程的锁身份，避免交叉锁序造成的死锁；同时用死锁检测与超时告警把问题暴露出来。

## Decision

- **线程构成**：`wlapplication.cc:239-256` 的 `GameLogicThread` 在进入游戏时创建并启动逻辑线程（`wlapplication.cc:946` 处触发）；逻辑线程循环调用 `UI::Panel::logic_thread()`（`src/ui/basic/panel.cc:204-240`），每 `kGameLogicDelay = 50 ms`（`panel.cc:200`）醒来一次，通过 `logic_thread_locked_` 的原子 CAS 状态机（`kFree → kLocked → kFree`，退出时 `kEndingRequested → kEndingConfirmed`）保证同一时刻只有一个逻辑帧在跑，并持有 `MutexLock::ID::kLogicFrame`（`panel.cc:216`）后调用 `m->game_logic_think()`（`panel.cc:219`；`InteractiveBase::game_logic_think` 在 `src/ui/wui/interactive_base.cc:902`）。UI 主线程在 `Panel::do_run()` 中按 30 FPS 循环（`kMaxFPS = 30`、`kDrawDelay = 1000/kMaxFPS`，`panel.cc:374-375`）：在 `kObjects` 锁内调用 `do_think()` 再释放，非初始化器时再调 `do_redraw_now()`，然后 `SDL_Delay(delay)` 到下一帧（`panel.cc:363-490`）。
- **帧锁边界**：`do_run()` 在每帧 `kObjects` 锁内调用 `do_think()`（遍历 Panel 树的 `think()`，含动画/UI 逻辑），锁的范围与 `do_redraw_now()` 分开（`panel.cc:427-442`）；`panel.cc:427-432` 的注释承认“This is overbroad locking. Should be refined, but that needs a lot of hunting down problems.”。逻辑帧推进（`game_logic_think` → `Game::think` → `cmdqueue().run_queue`）持 `kLogicFrame`，访问世界对象时再拿 `kObjects`。其余互斥 ID 见 `src/base/mutex.h:42-56`：`kObjects`（地图对象修改）、`kCommands`（待发玩家命令队列，`src/logic/game.cc:1039-1048`）、`kMessages`（消息队列，`src/logic/message_queue.h:32-182`）、`kPathfinding`（`src/logic/map.cc:2294`）、`kI18N`、`kLua`（Lua 脚本）、`kIBaseVisualizations`（叠加层）等。
- **自研 `MutexLock`**：`src/base/mutex.h:34-72` 的 `MutexLock` 构造时按优先级反复尝试 `try_lock`，失败后 `sleep` 对应间隔再试；`src/base/multithreading.cc:204-207` 定义四档间隔：`kMutexPriorityLockInterval = 2 ms`、`kMutexNormalLockInterval = 30 ms`、`kMutexLogicFrameLockInterval = 400 ms`、`kStayResponsiveInterval = 100 ms`。超过 1000 ms 仍拿不到锁记 WARNING（`multithreading.cc:350-360`）。
- **锁借用（acting as another thread）**：逻辑线程在持锁期间若需要调用“本应由 UI 线程调用”的代码（典型如 Lua 脚本里访问 `wl.ui`/世界），可声明“acting as UI thread”，使 `Mutex` 把当前持锁线程识别为 UI 线程，避免同一线程二次加锁或交叉锁序死锁（`src/base/multithreading.cc:107-162,266-478` 的 `Mutex` 归属与借用逻辑；`src/base/multithreading.h:30-103`）。
- **锁序约束**：源码注释给出明确规则：自 Lua 插件定时器在 UI 线程运行后，所有 Lua 入口必须先拿 `kObjects`、再拿 `kLua`，否则 Lua 回调中访问需要 `kObjects` 的函数会触发死锁（`panel.cc:427-432`）。此外 `LuaCoroutine::resume` 也在持 `kLua` 与 `kObjects` 的顺序下工作（`src/scripting/lua_coroutine.cc:70-90`）。
- **单机逻辑帧推进**：`SinglePlayerGameController::think` 先 `game->think()`，再将当前帧时长交给 `cmdqueue().run_queue(...)`（`src/logic/single_player_game_controller.cc:49-79`）；UI 线程在 `do_run` 的锁内调用逻辑线程函数时也走同一时间线，因此“搭便车”不会造成双倍推进（由 CAS 状态机保证）。

## Alternatives considered

- **全消息传递/actor 模型（逻辑线程独占世界，UI 只发消息）**：理论上最干净、无锁；但现有 UI 与 Lua API 的语义是“直接读写世界对象”（数百处），改为消息传递需要重写绝大部分 UI 与脚本绑定，并给每个查询引入异步延迟；同时场景脚本/战役脚本是同步式 Lua 调用，难以 async 化。作者保留“粗锁 + 少量借用”而非大重构。
- **细粒度锁（每地图块/每对象一把锁）**：可提高并发度，但逻辑帧的很多操作跨对象（经济平衡、AI 评估、寻路）需要多锁，锁序与死锁处理成本高；且渲染/逻辑是“生产者-消费者”关系而非真正并发写，细粒度收益有限[推断]。
- **完全单线程（逻辑与 UI 同线程）**：最简单且天然一致，但长时间逻辑计算（AI、寻路、经济）会冻结界面，与“保持响应”（`kStayResponsiveInterval`）目标冲突；Widelands 的异步重绘与逻辑线程正是为大地图体验而存在。
- **对世界做双缓冲/快照（logic 写快照、UI 读快照）**：一致性最好，但整个世界快照拷贝成本高（几十万对象）、Lua 与 UI 直接引用对象指针的代码需要改为索引访问，Widelands 未走此路。
- **沿用独立经济线程 / 寻路线程**：历史上存在过（源码注释与遗留锁名可证），但为了确定性同步全部并回逻辑线程；本决定巩固“只有两线程 + 锁”的模型。

## Consequences

**收益**：

- 修改面极小：既有 UI/Lua 代码继续直接访问世界，只需按约定在入口加 `MutexLock`；逻辑帧与 UI 帧通过一把 `kObjects` 就能互斥，推理简单。
- 卡顿规避：逻辑线程执行重活时 UI 线程在锁上重试并可配置 `kStayResponsiveInterval`，窗口不冻结；30 FPS 渲染节奏独立于逻辑速度。
- `MutexLock` 自带的死锁检测、超时告警与“借用身份”在调试期暴露问题，而不是让游戏静默卡死。
- 确定性：世界修改只发生在逻辑线程（或 UI 线程在借锁/单机搭便车时按同一时间线），同步流顺序唯一；`pending_player_commands_` 是 UI 线程与逻辑线程之间唯一的命令入口。

**代价与边界**：

- `kObjects` 过宽是已知问题（`panel.cc:427-432` 的 TODO）：逻辑帧持锁期间 UI 无法重绘，反之亦然；大地图/大帝国时会出现可见的掉帧与输入延迟。
- 锁序规则不强制：`kObjects → kLua → kMessages` 的约定依赖开发者记忆与注释，违规就会死锁；`MutexLock` 的死锁检测只能兜底部分场景。
- 逻辑线程 50 ms 轮询带来最高 50 ms 的输入与定时延迟；`kMaxFPS=30` 也让画面更新粒度较粗。
- 跨线程的 `OPtr`、原子字段（`Field::brightness`、`Field::owner_info_and_selections`）必须小心设计，任何未加锁的读写都是数据竞争；把对象生命周期交给 `OPtr` 的弱引用机制减轻了悬垂。
- 未来若引入多线程寻路、GPU 并行模拟或 ECS 分块并行，本架构需要推翻重来；对自研项目的建议是“只学其边界”：锁只包住快照/入队，重活放到锁外或用双缓冲。

**关联决定**：本架构与 [命令队列时间轮](../../implemented/architecture/2026-12-17-command-queue-time-wheel.md) 相互支撑——命令队列保证逻辑时间的唯一性，帧锁保证世界状态读写互斥。对自研 WorldBox-like 项目，单机阶段不应照搬“20 把锁 + 借用”；但若采用 Godot/Unity 主线程渲染 + 后台模拟线程，可保留“逻辑一帧只拿一次世界锁、UI 只读快照、命令经队列跨线程投递”的最小版本。
