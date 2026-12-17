# Agent Note: 双开实例诊断桥作为联机同步的测试基建

Status: implemented

## Problem

联机同步问题（世界漂移、事件漏发、Follower 落后、晋升后卡死）很难靠单人手工点 UI 复现，更难在两次运行之间做稳定对比：需要同时启动两个 WorldBox 实例、登录不同账号、进入同一房间、用相同输入驱动双方/权威端，并在某个确定时刻读取双方的实体、元对象、网络流量与状态。项目没有独立的 xUnit/NUnit 测试工程（仓库也无 test 目录），而已有游戏闭源、Unity 主线程约束强，若没有可编程控制面，“修复后是否真的同步”只能靠肉眼。

## Decision

项目把测试/排障基建内建到 **DEBUG-only 的客户端控制桥**与**双开约定**中，作为联机同步验证的事实标准：

1. **每个 Debug 实例暴露一个本地 HTTP 控制桥**：`DevRestServer`（`#if DEBUG` 编译）在主线程之外用 `HttpListener` 线程监听 `http://localhost:8750/`，端口被占则顺序尝试到 8770；HTTP 线程只把请求封装成 `Job` 入队，由 `NetPump.Update` 末尾的 `DevRestServer.Drain()` 在 Unity 主线程取出最多 16 条执行，再用 `ManualResetEventSlim` 阻塞 HTTP 线程等待结果（`src/Client/Dev/DevRestServer.cs:1,20-58,61-96`；`src/Client/NetPump.cs:64-65`）。这样任何 Unity/游戏对象访问都满足主线程约束，且请求超时 8 秒。
2. **可读状态与可驱动动作通过同一桥暴露**：`/state` 返回角色/房间/epoch/actor 数/传输状态/城市；`/actors?deep=1` 返回每个 actor 的生命、年龄、链接与 traits；`/meta` 返回城市/王国及其 culture/language/religion 链接、全部元对象与按 Kind 的发送/应用/失败计数；`/traffic` 返回按 `MirrorKind` 的字节与消息计数；动作端点覆盖 `/connect`、`/login`、`/createroom`、`/joinroom`、`/leave`、`/logout`、`/spawn`、`/speed`、`/pause`、`/power`、`/resync`、`/plugin` 等（`DevRestServer.cs:98-105,155,271,298-300,347-363,552-574`；`docs/wiki/Extending-the-Mod.md:100-116`）。
3. **双开身份自动隔离**：在游戏根放一个空 `.dev` 文件后，Debug 客户端启动时自动登录 `testp1`、`testp2`…（按本机运行中的 WorldBox 进程序号命名；若账号不存在则注册一次）。由于两个实例共享 PlayerPrefs，自动登录路径会 `DisableTokenLogin = true`，避免共用 “remember me” 令牌互相顶号（`src/Client/Dev/DevAutoLogin.cs:14-60`；`src/Client/Net/NetClient.cs:61-62,168-177`）。
4. **文件驱动备用通道**：`TestBridge` 让两个实例轮询同一命令文件 `wbmp-test-cmd.txt`，按 `<id>|role|cmd|args` 执行并把状态写入按角色区分的状态文件，便于外部脚本在无法访问 HTTP 时做对比（`src/Client/Dev/TestBridge.cs:13-32`）。
5. **控制面指标就在生产代码里**：`MirrorManager` 暴露 `TxBytesByKind/TxCountByKind`、`ObjSentByKind/ObjAppliedByKind/ObjFailedByKind` 等计数器，Debug 除外的 Release 构建也可用于诊断（`src/Client/Mirror/MirrorManager.cs:130-132,2837-2845`）；HUD 与 `/state` 读取 `PingHud.TransferStatus` 等静态状态（`src/Client/UI/PingHud.cs:128-147`）。

测试流程（文档约定）：启动本地服务器与两个 Debug 实例 → 都加入同一大厅/房间 → 用 `/spawn`、`/speed`、`/power` 驱动 → 由 Owner 暂停（`/speed?n=0`）→ 对比两实例 `/actors?deep=1` 与 `/meta`，应一致（`docs/wiki/Extending-the-Mod.md:94-116`；`CONTRIBUTING.md:32-42`）。所有真实网络逻辑仍在同一套 `GameHooks/MirrorManager` 中，无测试专用模拟分支。

## Alternatives considered

- **引入独立 xUnit/NUnit 测试工程，对协议/纯逻辑做单元测试** — 最强论据是：可进 CI、可回归、无需启动 Unity；协议层（`WorldboxMP.Shared` 的 codec/packet）本身确实适合单测。未采用/当前仓库未包含：本项目的绝大多数风险在 Harmony 钩子与游戏内部运行态、Unity 主线程与 `SmoothLoader` 多帧加载，脱离游戏实例的单元测试覆盖不到这些核心失败模式；作者选择了更贴近真实故障面的双实机/双进程联调，但代价是协议与核心状态机缺少自动化回归。
- **在游戏内做专用测试窗口/按钮点击脚本** — 最强论据是：不引入额外 HTTP 端口与线程，复用 UI 交互，最接近玩家真实操作。未采用：UI 点击慢、脆弱且难做批量状态对比；HTTP 桥可以直接执行 `Spawn/Speed/Power/JoinRoom` 并返回 JSON 状态，适合外部脚本/开发循环（`DevRestServer.cs:20-29`）。
- **只在 Dev 构建中保留诊断日志，不做控制桥** — 最强论据是：零额外攻击面（虽然只在 DEBUG 编译），实现成本最低。未采用：日志无法在确定时刻冻结世界并做结构化对比（`/actors?deep=1` + `/meta`）；同步问题需要“驱动到同一状态后精确比对两边字段”，日志噪音远大于收益。

## Consequences

- **收益**：把“联机同步是否正确”变成可重复、可脚本化的双开对比流程；可通过 `/actors?deep=1`、`/meta`、`/traffic` 直接定位漏同步的 Kind、失败计数与漂移实体；协议与同步层有精确的状态锚点；Debug 专用桥在 Release 构建被 `#if DEBUG` 完全编译掉，不增加发布包攻击面（`DevRestServer.cs:1`；`DevAutoLogin.cs:1`；`TestBridge.cs:1`）。
- **代价与已知上限**：
  - 仓库没有可进 CI 的自动化测试工程，回归依赖人工/外置脚本启动双实例；`CONTRIBUTING.md` 也只描述人工流程。
  - `DevRestServer` 仅绑定 `localhost`，且只在 DEBUG 构建可用；Release 用户复现问题时不能直接抓 `/actors`/`/meta`（除非另行构建 Debug 或依赖 `/traffic` 计数器日志）。
  - 控制桥与 `NetPump.Update` 同主线程，主线程卡顿时请求会超时（`DevRestServer.cs:72` 的 8s 超时返回 `"timeout (main thread busy?)"`）；[推断] 大量请求 or 高频轮询会影响被测帧率。
  - 自动登录靠“运行中的 WorldBox 进程序号”决定 `testpN`，同时启动多实例的顺序竞争可能产生不稳定账号映射 [推断]；`TestBridge` 文件轮询也需清理残留命令/状态文件。
  - `/plugin` 等端点仅覆盖内置的 `wbmp.devtest` 回环，不覆盖第三方插件真实逻辑（`DevRestServer.cs:202-211`；`Extending-the-Mod.md:112`）。
  - **重访信号**：当同步层继续扩大到更多 Kind、或要进 CI 时，应为 `WorldboxMP.Shared` 与 `MirrorManager` 的纯状态机补自动化测试，并保留双开桥作为端到端冒烟。

## Verification

- 控制桥入口/线程模型：`src/Client/Dev/DevRestServer.cs:20-58,83-96`；主线程 `Drain` 调用：`src/Client/NetPump.cs:64-65`。
- 端点集：`DevRestServer.cs:103-574`（`case "state"`、`"actors"`、`"meta"`、`"traffic"`、`"spawn"`、`"speed"`、`"power"`、`"resync"`、`"plugin"` 等）。
- 自动登录与令牌隔离：`src/Client/Dev/DevAutoLogin.cs:14-60`；`src/Client/Net/NetClient.cs:61-62,168-177`。
- 双开对比流程文档：`docs/wiki/Extending-the-Mod.md:94-116`；`CONTRIBUTING.md:32-42`。
