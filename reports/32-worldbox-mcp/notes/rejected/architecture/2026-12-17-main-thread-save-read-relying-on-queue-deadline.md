# Agent Note: 把存档读取/路径解析放进主线程调度器等待 30s 截止

Status: rejected — 调度器的 deadline 只在排队阶段生效，无法中断已开始的主线程文件 I/O，会把整局游戏冻住

## Problem

`load_world` 按契约接受任意 `path`（可以是存档文件、存档目录名或绝对路径）。最初实现把它声明为 `RequiresMainThread => true`，在执行体内解析路径并 `File.ReadAllBytes` 读整个存档，再调用 `SaveManager.loadMapFromBytes(byte[])`。当 `path` 指向一个没有写入者的 FIFO、字符设备（如 `/dev/zero`）或极大文件时，打开/读取会永久阻塞；由于整个调用发生在 `MainThreadDispatcher` 的帧内动作里，主线程被卡死，游戏直到进程被杀都无法继续，`LogOutput.log` 也没有任何报错。当时的想法是：调度器有 30 秒排队超时，能否靠它兜住这种慢读？

## Proposal

保留“路径解析 + 文件读取 + 游戏调用”全部在 `RequiresMainThread => true` 的主线程命令内完成，依赖 `MainThreadDispatcher` 的截止时间与 HTTP 层 60 秒兜底来限制单次请求的耗时，从而避免把文件 I/O 与游戏调用拆到不同线程。若超时，向客户端返回 `MAIN_THREAD_TIMEOUT`，由调用方重试。

## Alternatives considered

- **把读取放到 HTTP 线程，仅把 `loadMapFromBytes` 编组到主线程**（最终采用）— 需要在启动时采样 `Application.persistentDataPath`（该 Unity API 仅主线程可用），并新增有界读取与路径包含性校验；换来的是主线程帧内不再有任何阻塞系统调用，且 60 秒 handler 兜底能覆盖线程池分支，单个卡死读最多损失一个线程池线程与一个连接，而不会冻结游戏（`mod/src/WorldBoxBridge/Commands/Control/LoadWorldCommand.cs:40-56`、`196-211`；`mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:22-41`；`mod/src/WorldBoxBridge/Commands/Control/GameSavePaths.cs:6-17`）。
- **只把 `File.ReadAllBytes` 换成异步 `FileStream.ReadAsync` 并仍在主线程 await** — 续体会经 Unity 同步上下文回到主线程，但它绕开了 `MainThreadDispatcher` 的排队截止时间与每帧预算（`mod/src/WorldBoxBridge/Commands/ICommand.cs:32-54`）；而且 net462 的 `File.Open` 对 FIFO 仍可能在打开阶段阻塞，无法在打开前用 `stat` 拒绝零字节特殊文件（`SaveFileReader.cs:22-37`）。

## Acceptance criteria

- `load_world` 对非普通文件（FIFO、字符设备、`/proc` 项）与超过 256 MiB 的文件在打开前拒绝，返回 `BAD_ARGS`，不分配对应内存、不阻塞帧（`SaveFileReader.cs:45-89`）。
- 正常路径下 `SaveManager.loadMapFromBytes` 仍在 Unity 主线程调用，加载过程异步跨帧，响应报告 `scheduled/source/path/bytes`（`LoadWorldCommand.cs:196-220`）。
- 并发写入导致的截断读返回可重试的 `GAME_REJECTED` 而不是 `GAME_CRASH`（`LoadWorldCommand.cs:154-160`；`SaveFileReader.cs:92-102`）。
- 真实游戏上 `path: "save1"` 与 `bytes_b64` 各完成一次载入（`TODOS.md:141-152`，目前仍列为待真机验证）。

## Risks

- 把读取移出帧后，读文件可能与游戏主线程自身的保存并发交错，出现“读到一半”的撕裂读，需要长度变化检测与重试语义（`SaveFileReader.cs:38-41`、`92-102`）。
- `Application.persistentDataPath` 的采样必须发生在 `Plugin.Awake` 且早于监听线程启动，否则 HTTP 线程解析存档名会触发 Unity 主线程断言（`Plugin.cs:42-46`；`GameSavePaths.cs:8-16`）。
- 仍无法给阻塞中的普通文件读设截止时间（net462 无线程中止），死网络挂载上的文件会永久占用一个线程池线程与连接；`TODOS.md:153-163` 已记录该残留风险，后续需在读取层加截止时间或可取消 I/O。
