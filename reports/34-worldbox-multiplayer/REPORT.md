# 34-worldbox-multiplayer 深度调研报告：WorldBox True Multiplayer

> 阅读约定：本报告所有 `路径:行号` 均相对仓库根目录 `repos/34-worldbox-multiplayer/`；带 `[推断]`/`[归纳]`/`[自述]` 的结论分别表示基于代码的推断、跨证据归纳、文档或注释自述。本仓库不包含 WorldBox 游戏本体的 `Assembly-CSharp.dll` 源码，凡是涉及游戏内部但仓库中不可见的内容，本文只写“仓库可验证的钩子与接口”，不把反编译文档的自述当作已独立复验的事实。

## 0. 元信息与仓库速览

- **项目**：WorldBox True Multiplayer（对外名 WorldBox Multiplayer / WBMP）；来源 `https://github.com/AlizerUncaged/worldbox-true-multiplayer`；本地 `repos/34-worldbox-multiplayer`。
- **Commit**：`547be84133d7c5d1329a7b421eb1c0688b260817`，提交时间 `2026-11-11T17:53:52+08:00`，标题 `Fix status sync and make a promoted follower's world run cleanly`；仓库为单提交快照（`git rev-list --count HEAD` = 1），看不出更早的演进历史。
- **许可证 / 状态**：MIT（`LICENSE:1-...`）；README 徽章标注 `status-beta`、`mod loader-NeoModLoader`、`Server: .NET 10`、`Protocol WBMP/4`（`README.md:16-21`）。维护活跃度只能从提交时间与代码完成度判断，单快照无法看发布节奏。
- **规模**：202 个文件（不含 `.git`），合计 5,308,827 字节（约 5.06 MB），35 个目录。89 个 `.cs` 文件；自有 C# 代码（排除 `src/Client/ThirdParty`）约 12,588 行，第三方 GLTFUtility 约 3,368 行；37 个 `.meta`（Unity 资源元数据）、20 个 png、18 个 md、4 个 csproj。核心目录：`src/Shared`（4 文件、约 1,100 行协议）、`src/Server`（约 2,000 行）、`src/Client`（其中 `MirrorManager.cs` 单文件 2,847 行、`GameHooks.cs` 978 行）、`admin-ui`、`installer`、`deploy`、`docs`。
- **语言 / 技术栈**：客户端是面向 .NET Framework 4.8 的 NeoModLoader 编译型 Mod（`src/Client/WorldboxMP.Client.csproj:4`、`mod.json` 的 `COMPILED_NEOMOD`），依赖 LiteNetLib 1.3.1（`WorldboxMP.Client.csproj:100`）、HarmonyLib、Newtonsoft.Json、Unity uGUI 与 NML API；服务端是 .NET 10 控制台程序（`src/Server/WorldboxMP.Server.csproj:5`），依赖 LiteNetLib 1.3.1、MongoDB.Driver 3.13.0、Microsoft.Data.Sqlite 10.0.14、Kestrel（同 csproj `20-31`）；管理面板前端为 Tailwind v4 + 原生 JS（`admin-ui/package.json`），构建后嵌入服务端 DLL（`WorldboxMP.Server.csproj:39`）。
- **一句话定位**：为闭源、单机运行的上帝模拟游戏 WorldBox 提供“一个共享世界、多名玩家实时共同扮演上帝”的联机层——不重写游戏，而是用 Harmony 钩子把权威主机（Owner/King）的模拟结果以事件流镜像给追随者（Follower），由无状态中继服务器负责账号、房间、权限与消息扇出（`docs/ARCHITECTURE.md:23-32`、`README.md:28-47`）。

### 0.1 仓库材料性质说明

这不是“服务端权威模拟器”仓库，而是“**闭源游戏外挂式联机 Mod + 轻中继服务端**”。仓库内可读材料分成四类：(1) 协议与中继/账号/房间服务端（完整源码）；(2) 客户端 Mod 的联网、房间 UI、同步层与调试桥（完整源码）；(3) 针对 WorldBox 的反射/Harmony 接入代码（完整源码，但被钩住的游戏方法体不在仓库）；(4) 安装器、管理后台、部署脚本、文档与图片。第三方 GLTFUtility 只服务于一个彩蛋 3D 模型展示（`src/Client/UI/Model3D.cs:12-14`、`Assets3D/shrek.glb`），不是同步主链路，本文只做目录级说明、不逐行精读。

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标

WorldBox 本体只有单机世界，既没有权威服务器也没有可插拔的确定性模拟。项目目标是在**完全不改游戏源码**的前提下，让房间里所有人看到同一个实时演化的世界：生物出生/死亡/移动/战斗、地形、建筑、城市、王国、文化、宗教、家族、军队、战争、法律、天气、时代、弹道、特效与日志都要在客机出现（`README.md:30-47`、`PLUGINS.md:8-11`）。约束决定了设计：游戏逻辑在客户端闭源程序集里，服务端无法重跑模拟（`docs/ARCHITECTURE.md:26-32`），所以采用“**单权威主机 + 中继服务器 + 追随者镜像**”。

### 1.2 顶层模块图

```
                         ┌──────────────────────────────────────────────┐
                         │ WorldboxMP.Server (.NET 10, 单进程)           │
                         │  UDP:40441 LiteNetLib  ←→ UDP 房间/镜像中继   │
                         │  TCP:40441 Kestrel     ←→ /api/v1/version     │
                         │  Auth worker 线程 + IPlayerStore(SQLite/Mongo)│
                         │  AdminHost :40480 (Kestrel, 可选)             │
                         │  RoomManager: 永久大厅 + 玩家房（内存态）      │
                         └───────▲────────────────────────▲─────────────┘
           ReliableOrdered/Sequenced │                        │ ReliableOrdered
                     MirrorMessage   │                        │ SnapshotChunk(ch1)
        ┌────────────────────────────┴─────┐      ┌───────────┴───────────────────┐
        │  King/Owner 客户端（权威）         │      │ Follower 客户端（纯镜像）      │
        │  Unity + WorldBox 真实模拟         │      │  被动模拟子集 + 渲染           │
        │  GameHooks → MirrorManager.OnKing │      │  MirrorManager.OnMirror→Apply │
        │  WorldSync.Save (zlib JSON 快照)   │      │  WorldSync.Load (整世界重载)   │
        └──────────────────────────────────┘      └───────────────────────────────┘
```

### 1.3 全模块覆盖表

| 顶层目录/模块 | 职责 | 关键文件（行数） | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/Shared/Protocol` | 客户端/服务端共享的包定义、枚举、二进制编解码 | `NetProtocol.cs`(70)、`Enums.cs`(208)、`Packets.cs`(356)、`MirrorCodec.cs`(499) | 全文精读 | `INetSerializable` + `NetPacketProcessor`；通用 `MirrorMessage` 信封；`MirrorKind` 0–37；分块快照结构 | 协议按“信封+Kind+Payload”扩展而非每实体一种包；快照独立错误模型 |
| `src/Server/Net` | LiteNetLib 游戏服务端、鉴权、路由、管理桥 | `GameServer.cs`(501)、`GameServer.Admin.cs`(248)、`ApiHost.cs`(60)、`Session.cs`(37) | 全文精读 | 单线程 `PollEvents`；账号工作线程；镜像路由“King→全员 / 非 King→仅 King”；快照分块与重同步限流 | 无锁单线程房间状态；鉴权卸载到独立线程；管理面通过队列回到主线程 |
| `src/Server/Rooms` | 房间、成员层级、房主继承、审核、共享码 | `Room.cs`(161)、`RoomManager.cs`(258)、`ShareableId.cs`(26)、`SafeText.cs`(25) | 全文精读 | 4 位字母数字码；永久大厅 `0000`…；King/Admin/Player；离开时 Admin 优先继承；SHA-256 房密 | 权限检查集中服务端；公开/不公开房；文本清洗防 Unity 富文本注入 |
| `src/Server/Auth` + `Data` | 账号、PBKDF2 口令、remember-me 会话、封禁、SQLite/Mongo 存储 | `AuthService.cs`(152)、`IPlayerStore.cs`(60)、`PlayerRecord.cs`(108)、`SqlitePlayerStore.cs`(258)、`MongoPlayerStore.cs`(128) | 前四全文精读，Mongo 仅接口契约 | PBKDF2-SHA256 100k；256-bit 会话令牌仅存 SHA-256；外部 id 为 Guid v4；SQLite 自建表 | 小持久面接口双实现；零依赖自托管；令牌只存哈希 |
| `src/Server/Admin` | 可嵌 Kestrel 管理面板与 JSON API | `AdminHost.cs`(248)、`wwwroot/*` | 全文精读 | Cookie 会话、`X-Wbmp: 1` CSRF 头、CSP/安全头、数据操作经 `OnDb` 序列化 | 游戏服与管理面隔离端口；管理调用统一排队避免竞态 |
| `src/Client/Mirror` | 客户端同步核心：钩子、事件采集、应用、快照、自愈、磁铁回放 | `MirrorManager.cs`(2847)、`GameHooks.cs`(978)、`RemoteMagnet.cs`(167)、`WorldSync.cs`(42) | 全文精读 | 三层同步（事件/差分轮询/30s 兜底）；快照切换标记；被动模拟；晋升自愈 | 最值得抄的整套“权威主机结果镜像”工程化细节 |
| `src/Client/Net` | LiteNetLib 客户端、端点配置、重连/令牌恢复、版本检查 | `NetClient.cs`(442)、`NetPump.cs`(71)、`EndpointConfig.cs`(45)、`ServerConfig.cs`(47)、`UpdateChecker.cs`(67) | 全文精读 | Unity 主线程 `Poll()`；5s 自动重连；按服务器端点存令牌；断线自动重进房 | 主线程轮询保证包处理器可碰 Unity 对象；重连后自动 rejoin |
| `src/Client/UI` | 联机窗口、工具栏页签、上帝之手光标、Ping/流量 HUD、传输进度 | `MultiplayerWindow.cs`(737)、`MultiplayerTab.cs`(158)、`PlayerCursors.cs`(240)、`PingHud.cs`(194)、`UiKit.cs`(457)、`Model3D.cs`(362) | 窗口/页签/光标/HUD 精读，其余按需 | NML 原生窗口；20Hz 世界坐标光标；TransportRtt；分块进度条；彩蛋 3D 模型 | UI 完全挂在 NML 生命周期外；光标用屏幕叠加层避免世界重载丢失 |
| `src/Client/Api` | 给第三方 Mod 的稳定联机 SDK | `WbmpApi.cs`(129) | 全文精读 | `IsAuthority`/`ApplyingRemote`；命名通道；King/Follower 路由语义 | 一行 `if (!IsAuthority) return` 约束第三方世界修改 |
| `src/Client/Dev` | 仅 DEBUG 的自动登录、HTTP 控制桥、文件命令桥、诊断 | `DevRestServer.cs`(57KB)、`TestBridge.cs`、`DevAutoLogin.cs` 等 | 入口与职责精读，未逐函数 | 每实例绑定 8750+；HTTP 线程排入主线程 `Drain()`；读写 `/state /actors /meta /traffic` | 双开实例自动化对比的测试基建 |
| `src/Client/ThirdParty/GLTFUtility` | 第三方 glTF 导入 | 约 3.4 千行 + `.meta` | 未精读（与联机无关） | 仅加载彩蛋模型 | 不迁移 |
| `src/Client/Assets3D`、`Resources` | 彩蛋模型与内嵌图标 | `shrek.glb`、`*.png` | 仅清单 | 嵌入 DLL | 不迁移 |
| `installer` | Windows WPF 一键安装 NeoModLoader 与 Mod | `ModInstaller.cs`(181)、`GameLocator.cs`、`MainWindow.xaml.cs` | `ModInstaller.cs` 全文 | GitHub Release 下载；zip 解压做路径穿越校验；禁用旧 NCMS | 安装器防 Zip Slip 的做法可复用 |
| `admin-ui` | Tailwind 管理面板源码，构建产物复制到服务端 `wwwroot` | `src/app.js`、`index.html`、`input.css`、`build.sh` | 入口与结构精读 | 原生 JS `fetch(/api...)` + `esc()` 防 XSS | 与 `wwwroot/app.js` 同尺寸（24,751B） |
| `deploy` | Linux systemd 单元、配置模板、部署脚本 | `worldbox-multiplayer.service`、`appsettings.server.json`、`deploy.sh` | service 全文，其余清单 | 专用用户、只读根文件系统、配置放在 `/etc`、数据在 `/var/lib` | 服务硬化与配置外置 |
| `docs`、`tools`、`.github` | 架构与钩子目录、wiki 源、发布脚本、Issue 模板 | `docs/ARCHITECTURE.md`(162)、`docs/EVENTS.md`(89)、`docs/wiki/*`、`tools/make-release.sh` | 关键文档全文 | 描述设计意图与游戏内部接口（部分已过时） | 钩子清单可当接入地图，但需对照代码校准 |

### 1.4 模块依赖方向与入口

- **依赖方向**：`src/Shared` 被 Client 与 Server 共同引用（`WorldboxMP.Client.csproj:101`、`WorldboxMP.Server.csproj:34`）；Server 不引用任何客户端或游戏程序集；Client 额外引用 NML、0Harmony、`Assembly-CSharp-Publicized.dll`、Newtonsoft.Json 与 UnityEngine（`WorldboxMP.Client.csproj:40-96`）。协议类型放在共享程序集是 `NetPacketProcessor` 能按“类型全名哈希”自动匹配两端的基础（`docs/ARCHITECTURE.md:64-66`）。
- **服务端入口**：`Program.Main → Run`（`src/Server/Program.cs:13-123`）：加载配置 → 选 `IPlayerStore` 并 `Init()` → 可选初始化管理员 → `new GameServer(db, port, settings.Rooms).Start()` → `AdminHost.Start` → `ApiHost.Start` → `while (!stop.IsSet) { server.PollEvents(); Thread.Sleep(15); }`（`Program.cs:115-119`）。
- **客户端入口**：NeoModLoader 调用 `ModMain.OnModLoad` → 安装 `LibResolver` → `Load()`（`src/Client/ModMain.cs:17-26`）：建 `NetClient`、UI 组件、`MirrorManager.Init(harmony)`、连接服务器、启动版本检查；`NetPump.Update` 每帧驱动 `net.Poll()` 与 `MirrorManager.Instance.Pump(dt)`（`src/Client/NetPump.cs:24-52`）。
- **典型控制流**：本地玩家操作先被 Harmony 钩子截获；非 King 的操作被转换为发往服务端的意向（GodPower 等）；服务端把非 King 的 `MirrorMessage` 只转发给 King（`src/Server/Net/GameServer.cs:335-349`）；King 在真实游戏里执行并产生权威事件，服务端把 King 的 `MirrorMessage` 分发给其余成员；Follower 的 `OnMirror` 按 epoch/快照切换门控后调用对应 `ApplyX`（`src/Client/Mirror/MirrorManager.cs:912-1052`）。

### 1.5 本章关键发现（锚点）

1. **“服务器是路由与账号权威、世界权威在 King 客户端”是顶层硬决定**：`docs/ARCHITECTURE.md:23-32` 明确写入“Server … does not simulate WorldBox”，`GameServer.cs` 内没有任何游戏状态容器或世界模拟逻辑，只有 `_sessions`、`_rooms` 与转发（`src/Server/Net/GameServer.cs:24-56,327-349`）。
2. **一个端口承载两层传输**：LiteNetLib 占 UDP 端口，Kestrel REST 占同一数字的 TCP 端口（`src/Server/Net/ApiHost.cs:11-15,31-56`；默认 40441，`src/Server/appsettings.json:11-13`）。
3. **目录职责与文档基本一致，但文档存在版本漂移**：`docs/ARCHITECTURE.md:10-13` 仍写“net8 / MongoDB”，实际服务端 `TargetFramework` 为 `net10.0` 且默认 `sqlite`（`WorldboxMP.Server.csproj:5`、`appsettings.json:18-22`），说明文档不是最新事实源。

## 2. 核心模拟循环与时间调度

### 2.1 服务端循环：单线程 60Hz 轮询 + 独立鉴权线程

服务端没有 tick 概念，网络事件由主线程循环驱动，每轮 `PollEvents()` 后 `Thread.Sleep(15)`（约 60Hz，`src/Server/Program.cs:114-119`）。`GameServer.PollEvents()` 先 `_net.PollEvents()` 派发包处理器，再把鉴权线程回投到 `_mainQueue` 的完成回调逐个执行（`src/Server/Net/GameServer.cs:74-82`）。账号操作会做 PBKDF2 与数据库 I/O，因此走专用 `_authJobs`（单消费线程 `wbmp-auth`，`GameServer.cs:36-38,62-70`），结果通过 `_mainQueue` 回到轮询线程（`GameServer.cs:222-260`）；管理面板的 Kestrel 线程则通过 `OnMain` / `OnDb` 分别排到轮询线程与鉴权线程（`src/Server/Net/GameServer.Admin.cs:58-71`）。这解释了 `Room`/`RoomManager` 注释“全部在单网络轮询线程访问，所以不需锁”（`src/Server/Rooms/Room.cs:23-27`、`RoomManager.cs:24-29`）。

### 2.2 客户端主循环：Unity `Update` → NetPump → MirrorManager.Pump

`NetPump` 是 `DontDestroyOnLoad` 的 MonoBehaviour，`Update()` 顺序为（`src/Client/NetPump.cs:24-52`）：

1. `net.Poll()`（所有网络包处理器在 Unity 主线程执行，可安全操作游戏与 UI 对象，`src/Client/Net/NetClient.cs:11-19`）；
2. `MirrorManager.Instance?.Pump(Time.unscaledDeltaTime)`；
3. 若断开，累计 `Time.unscaledDeltaTime`，每 5 秒 `net.Connect()` 重试（`NetPump.cs:32-42`）；
4. 懒创建工具栏页签、F9 切换联机窗口、`MultiplayerWindow.Tick()`；
5. Debug 下驱动诊断与 `DevRestServer.Drain()`（把 HTTP 线程排队的任务在主线程执行，`src/Client/Dev/DevRestServer.cs:23-25,83-96`）。

### 2.3 权威端的“时间源”：事件驱动 + 三档轮询

King 的 `Pump(dt)` 不直接推进游戏模拟——游戏自身由 Unity 固定帧循环在 `MapBox.updateSimulation` 中推进（不在本仓库）；`Pump` 只负责把“已经发生的状态变化”打包发出，并维护同步时钟（`src/Client/Mirror/MirrorManager.cs:2156-2246`）。它按以下频率分频：

| 周期 | 触发位置 | 内容 | 锚点 |
|---|---|---|---|
| 每帧（`Pump` 内） | 事件队列 flush | 待发 spawn（晚一帧）、fresh actors、dirty 结构对象、本帧 `Move` 批、本帧 `Slash` 批、暂停/速度变化 | `MirrorManager.cs:2184-2222` |
| 4 s | `_timeTimer >= 4f` | 世界时间标量 `TimeMsg`（用于校正年/季/日） | `MirrorManager.cs:2226-2231` |
| 100 ms | `_shortPollTimer >= 0.1f` | `SendAnimPoll()`：AI task / forced animation / jump 上升沿差分 | `MirrorManager.cs:2240-2241,2261-2308` |
| 500 ms | `_longPollTimer >= 0.5f` | `SendLongPoll()`：`age_overgrowth` 差分、城市/王国 2 s 结构扫描、其余元对象 5 s 扫描、世界时代哈希差分 | `MirrorManager.cs:2242-2243,2540-2585` |
| 1 s | `_extraLongPollTimer >= 1.0f` | `SendVitals()`（五项生命体征变化）+ `SendActorResync()`（轮转 60 个 actor 的记录补丁） | `MirrorManager.cs:2244-2245,2335-2358,2429-2448` |
| 30 s | `TickFullRefresh(dt)` | 清空结构/体征/年龄基线并广播存活 actor 名单 `ActorRoster` | `MirrorManager.cs:2453-2469` |
| 按需 | 入房 / 手动 Resync / King 换世界 | 全量世界快照（无周期定时） | `MirrorManager.cs:155-159,2659-2693` |

**暂停与速度的语义**是一个细点：只同步 `Config.paused`（显式暂停按钮），而游戏“有效暂停”是 `Config.paused || isWindowActive || ads`；因为不含 `isWindowActive`，King 打开菜单/对话框时 Follower 不会被连带暂停（`MirrorManager.cs:2188-2202`）。速度用 `Config.time_scale_asset.id` 表示，变化时立即发 `SimControl`，Follower `ApplySimControl` 设置 `Config.paused` 并 `Config.setWorldSpeed`（`MirrorManager.cs:1976-1985`）。`KingPaused` 仅用于 Follower 界面显示“The Owner has paused the game”（`src/Client/UI/PingHud.cs:156-157`）。

### 2.4 Follower 的被动模拟与“时序覆盖”

Follower 在 `MapBox.updateSimulation` 上打 Prefix：如果是 Follower，则**返回 false 跳过完整模拟**，只按游戏原本顺序调用一个视觉/移动子集（`src/Client/Mirror/GameHooks.cs:786-861`）：清敌人缓存、更新动画时钟、更新地图层（水/岩浆/动画）、`units.checkContainer → prepareForMetaChecks → calculateVisibleActors → update(pElapsed) → checkObjectsToDestroy`、`StatusManager.checkDead`、`BuildingManager.update`、`BuildingZonesSystem.update`、刷新 10 个元管理器的 `list` 缓存与 `beginChecksUnits`、逐个城市 `updateCityStatus`、`drop_manager.update`、`projectiles.update`、`stack_effects.update`、`era_manager.updateEffects`。每个子调用都包在 `Safe()` 中，单点异常只记日志不打断本帧（`GameHooks.cs:864-869`）。Follower 的 `Pump` 分支只做快照加载、待处理状态重试、每秒重链 `RelinkActorsFromData`，不发送世界数据（`MirrorManager.cs:2159-2177`）。

### 2.5 本章关键发现（锚点）

1. **服务端不设模拟 tick，只以约 60Hz 轮询网络与主线程队列**（`Program.cs:114-119`、`GameServer.cs:74-82`），所有房间状态无锁访问。
2. **同步由“游戏帧事件 + 0.1/0.5/1.0/4/30 秒多层定时器”共同驱动**，不是固定网络 tick 的帧同步（`MirrorManager.cs:2240-2245`）。
3. **Follower 并非完全不跑模拟**：它以被动模拟子集维持移动插值、动画、掉落物/弹道/特效/云漂移与城市人口统计，只是所有权威状态变更入口被 Prefix 拦截（`GameHooks.cs:786-861,680-702`）。

## 3. 世界生成与环境模拟

### 3.1 世界生成不在本仓库

WorldBox 的地形/生态/文明生成算法属于闭源游戏本体，本仓库不包含噪声、板块、侵蚀、水文、生物群系或资源分布实现，也没有任何同步“世界种子”的字段或代码——协议中的 `MirrorKind` 0–37 没有任何 `Seed`/`WorldGen` 类型（`src/Shared/Protocol/Enums.cs:31-183`）。[归纳] 项目完全放弃“多端用同一种子各自生成”的确定性路线，改用“King 生成后把整个世界存档传给 Follower”。

### 3.2 世界快照：直接复用游戏存档管线

- King 侧 `WorldSync.Save()` 调 `SaveManager.currentWorldToSavedMap()` 再 `SavedMap.toZip()`，得到 zlib 压缩的 JSON 字节数组（`src/Client/Mirror/WorldSync.cs:13-25`；`docs/ARCHITECTURE.md:115-117` 称其为“游戏上传云存档同款数据”）。
- Follower 侧 `WorldSync.Load(byte[])` 调 `SaveManager.loadMapFromBytes(data)`（`WorldSync.cs:28-40`），文档说明这是由 SmoothLoader 分多帧执行的重量级整世界重载（`docs/ARCHITECTURE.md:117`）。
- King 切换/生成新世界通过 `MapBox.clearWorld` 的 postfix 捕获（`OnWorldCleared`，`GameHooks.cs:41-42,470-473`），`PumpWorldChange` 等 `SmoothLoader` 空闲并稳定 1 秒后把 `_epoch` 自增（1–255 循环，0 保留为“无世界”）、`Reset()` 清空旧 id 映射、`ForceSnapshotToAll()`（`MirrorManager.cs:2806-2827`）。
- 快照前调用 `ClearDanglingLinks()`：清掉 actor 对已删除元对象的悬空引用，否则游戏存档序列化 `getID()` 会抛异常，导致晋升后的 Follower 无法产快照（`MirrorManager.cs:1426-1469,2670-2673`）。

### 3.3 地形、火、水/岩浆、灾害、天气与时代的同步方式

- **地形**：`MapAction.terraformTile` 的 postfix 在 King 上广播 `TerrainMsg{X,Y,TileId,TopId}`（`GameHooks.cs:72-74,627-630`；`MirrorManager.cs:433-438`）；Follower 的 `Terraform_Prefix` 在非 `ApplyingRemote` 时拦截本地自主地形变化（如炸弹弹坑），只放行 King 同步来的 `ApplyTerrain`（`GameHooks.cs:618-625`，`MirrorManager.cs:1073-1085`）。
- **火**：`WorldBehaviourActionFire.addFire/removeFire` 后置广播；Follower 拦截自主 `addFire`，在 `ApplyFire` 中用 `tile.setFireData(m.On)`（注释说明只有它同时写 `tile_manager.fires[]` 与渲染集合，直接 `addFire` 曾导致火不可见）（`GameHooks.cs:97-100,661-678`；`MirrorManager.cs:1198-1213`）。
- **水/岩浆**：`docs/EVENTS.md:66-67` 列了 `MapAction.addLava/removeLava/removeLiquid` 为 `[planned]`；当前 `MirrorKind` 没有独立的 Lava/Liquid 类型（`Enums.cs:31-183`），[推断] 它们只能通过地形同步或快照间接一致，代码里没有专门镜像。
- **灾害/掉落物**：`DropManager.spawn` 广播 `DisasterMsg{X,Y,DropId}`，但用 `InGodPower` 屏蔽上帝能力自身的掉落避免与 `GodPower` 回放重复（`GameHooks.cs:50-54`，`MirrorManager.cs:493-497`）；Follower 用 `_applyingDisaster` 防止回环并调用 `drop_manager.spawn(tile, DropId)`（`MirrorManager.cs:1619-1627`）。掉落物在下落物理上由被动模拟 `drop_manager.update` 驱动，落地时 `DropLand_Prefix` 跳过爆炸逻辑但调用 `landDrop()` 移除掉落物，爆炸的地形/火/伤害由 King 的事件流另行到达（`GameHooks.cs:86-95,643-658`）。
- **天气**：只镜像 `EffectsLibrary.spawn` 中 `pID == "fx_cloud"` 的云生成（位置取生成后的 transform，而非随机化前的参数，`GameHooks.cs:715-723`）；Follower 重建同一 `fx_cloud`，其漂移/降雨由被动模拟的 `stack_effects.update` 推进（`MirrorManager.cs:474-485`）。
- **世界时代**：Follower 不推进 `era_manager`；King 在 `long_poll` 中按哈希（含 age id、slot、暂停、量化到 1/50 的进度、倍速、时长）变化时发 `WorldAgeMsg`（`MirrorManager.cs:2589-2610`）；Follower `ApplyWorldAge` 写 `MapStats` 字段并反射调用 `WorldAgeManager.loadAge()`，而视觉暗化由被动模拟单独调用 `era_manager.updateEffects`（`MirrorManager.cs:2613-2633`；`GameHooks.cs:255-261,855-857`）。
- **时间**：新游戏年由 `MapBox.updateObjectAge` 后置触发 `OnKingYear` 发 `TimeMsg`，另每 4 秒发一次标量校正（`GameHooks.cs:109-111,515-518`；`MirrorManager.cs:797-802,2226-2231`）；Follower 写 `MapStats.world_time` 后调 `MapStats.load()` 刷新年月缓存（`MirrorManager.cs:1786-1796`）。

### 3.4 本章关键发现（锚点）

1. **没有种子同步、没有各端独立世界生成**：世界以 `SavedMap.toZip()` 的二进制快照整体迁移（`src/Client/Mirror/WorldSync.cs:13-40`）。
2. **世界切换用 epoch（1–255）标识代际，Follower 只有加载完带 epoch 的快照后才接受该代际消息**（`MirrorManager.cs:163-174,930-937`；`Packets.cs:267-279`）。
3. **被动模拟与“权威侧变更入口拦截”配套**：Follower 仍跑水/火动画层、掉落物物理、弹道飞行、云/特效与时代视觉效果，但自主 `terraform`/`addFire`/`Drop.land` 爆炸/建筑建造全部被 Prefix 切断（`GameHooks.cs:618-668,844-857,897-909`）。
## 4. 实体、AI 与任务系统

### 4.1 实体标识：King 的 id 就是全局 id

WorldBox 的 `Actor` 有 `long id`（`BaseSystemData.id`），文档明确说游戏本地 `MapStats.getNextId` 分配 id、跨机必然冲突，因此“服务端/King 必须拥有 id 分配，客户端重映射”（`docs/ARCHITECTURE.md:104-107`）。代码的实际做法不是“重映射成新 id”，而是**让 Follower 用 King 的 id 创建对象**：

- King 广播 `SpawnMsg{SubId, SubspeciesJson, ActorJson, SubSapient}`，其中 `ActorJson` 是 `ActorData` 的 JSON，`loadObject(actorData)` 保留原 id（`src/Client/Mirror/MirrorManager.cs:390-431,1087-1129`）。
- Follower 维护 `Dictionary<long, Actor> _kingToLocal`，`Resolve(kingId)` 先查映射，再回退 `World.world.units.get(kingId)`（`MirrorManager.cs:38,1987-1991`）。因为 `loadObject` 用相同 id，映射只是加速表；快照加载后清空该表，后续 spawn 重新填充（`MirrorManager.cs:872`）。
- 晋级为 King（或离开房间）后，Follower 本地 `map_stats.id_*` 计数器从未推进，首个新对象会复用已有 id，导致 `addBuilding` 半失败、城市每 tick 抛异常世界冻结（`MirrorManager.cs:1994-2000` 注释）。修复在 `CheckLeftFollower → RaiseIdCounters()`：遍历 `MapBox` 上所有 `BaseSystemManager` 字段，按其 `type_id` 找 `MapStats.id_<type>`（`statuses` 特判为 `id_status`），把计数器推到该管理器 `dict` 最大 id + 1（`MirrorManager.cs:2004-2017,2121-2154`）。

### 4.2 生成、击杀、销毁的“最小状态转移”

- **生成**：两个钩子覆盖不同来源——`ActorManager.createNewUnit`（玩家/神迹生成）与 `ActorManager.createBabyActorFromData`（村庄生育，注释指出不钩它会导致 Follower 城市人口为 0）（`src/Client/Mirror/GameHooks.cs:56-65,490-503`）。King 的 spawn 被刻意**延迟一帧**：创建钩子触发时游戏尚未完成 subspecies/city/traits 赋值，立即发送的 `ActorData` 在 Follower 加载会 `sub=-1` 或缺 asset（`MirrorManager.cs:367-387`）。发送前调用 `actor.prepareForSave()` 填充只有存档时才填的 `asset_id/coordinates/equipment/profession/home` 等字段（`MirrorManager.cs:392-401`）；若同时携带子系统 `SubspeciesData` 就先 `subspecies.loadObject` 再 load Actor（`MirrorManager.cs:1093-1116`）。
- **死亡**：King 的 `Actor.die` postfix 只发 `DeathMsg{KingId}`（`GameHooks.cs:83-84,632-635`）。Follower **不调用完整 `die()`**，只调 `setAlive(false)` 并补 `BattleKeeperManager.addUnitKilled(a)`（为击杀图标/计数器）；原因是完整 `die()` 的退建筑、掉装备、王国/城市变更等副作用会在镜像状态上抛异常，造成“走动的尸体/blob”（`MirrorManager.cs:1167-1195`）。Follower 本地 `die()` 与 `getHit()` 都被 Prefix 拦截，除非处于 `ApplyingRemote` 回放神力的瞬间（`GameHooks.cs:76-84,687-702`）。
- **销毁**：King 的 `ActorManager.destroyObject`（尸体腐烂/清理）发 `ObjectRemove{ActorRemoveKind=10, id}`；Follower 走游戏自己的延迟销毁契约 `scheduleDestroyOnPlay` → `_to_destroy_objects`，由被动模拟的 `units.checkObjectsToDestroy` 执行完整清理（带 trait on-remove 与城市清理），而不是直接 `destroyObject`（`GameHooks.cs:121-126,638-641`；`MirrorManager.cs:1508-1529`）。

### 4.3 AI 抑制与表现驱动

- **AI 决策抑制**：`Actor.b6_updateAI` Prefix 在 Follower 上返回 false（`GameHooks.cs:226-227,680-685`）；`Actor.updateStats` 在 Follower 上也被抑制，因为 Follower 的 subspecies 基因组不完整，自行计算会得到 `stats["health"]≈0 → maxHealth=1`，把同步来的血量钳到 1（`GameHooks.cs:278-283,768-774`）。
- **移动**：King 钩 `Actor.moveTo(WorldTile)` 的 postfix，把每 tile 步进收集进 `_pendingMoves`，`Pump` 每帧编成一批 `MoveMsg{KingId,X,Y}` 发送（`GameHooks.cs:102-104,505-508`；`MirrorManager.cs:145-148,291-297,2210-2215`）。Follower `ApplyMoveBatch` **不是**调 `moveTo`，而是把目标 tile 追加进 actor 的 `current_path`，必要时 `updatePathMovement()` 起步，使游戏 `updatePathMovement` 连续走节点；注释记录了早期 `moveTo` 逐 tile 回放导致“冲到一格就停、等下一包、看起来极慢”的失败（`MirrorManager.cs:1131-1165`）。
- **战斗表现**：`Actor.getHit` 在 King 上发 `HealthMsg{Id,Health}`，Follower 只写 `ActorData.health`（`GameHooks.cs:118-119,526-529`；`MirrorManager.cs:1215-1221`）。`Actor.spawnSlash` 在 King 上按帧批处理发 `SlashMsg`，Follower 调 `a.spawnSlash(...)` 并反射 `punchTargetAnimation` 做朝向后仰/翻转（`GameHooks.cs:270-276,725-731`；`MirrorManager.cs:300-309,1751-1774`）。
- **动画与任务**：Follower AI 被抑制后 `ai.task`/`ai.action`/`timer_jump_animation` 不会自然变化，因此 King 每 100ms 扫描所有存活单位，只对 `anim/task/jumping` 变化者发 `AnimMsg`（跳跃只发上升沿）；Follower 把共享的 `AssetManager.tasks_actor` 资产塞回 `ai.task`（驱动镐/斧/锤等手工具叠层），把缓存的合成 `BehaviourActionActor`（`force_animation=true; force_animation_id=...`）塞到 `ai.action`，并仅在 actor 的 `animation_container.sprites` 真含该动画时才设置，避免 `calculateMainSprite` 的 `KeyNotFound` 渲染风暴（`MirrorManager.cs:2248-2308,1678-1747`）。
- **弹道**：King 钩 `ProjectileManager.spawn` 广播 `ProjectileMsg`（若处于 `InGodPower` 则跳过，因神力回放会自行生成）（`GameHooks.cs:229-243,733-741`；`MirrorManager.cs:547-563`）。Follower `ApplyProjectile` 重新 `projectiles.spawn`，并保证有非空 `kingdom`（`updateProjectiles` 用 kingdom 作字典键，`checkCollision` 解引用 `kingdom.asset`，空会异常风暴），找不到就用 `AnyKingdom()` 兜底（`MirrorManager.cs:1629-1667`）。Follower 的 `Projectile.checkHitOnNearbyUnits` 被替换为纯高度判定（空中 `Continue`，落地 `Miss`），不产生本地伤害/格挡（`GameHooks.cs:743-753`）。
- **状态效果/装备/改名/特质**：`addStatusEffect` 与 `StatusManager.removeObject` 双钩（注释说明只在 `finishStatusEffect` 钩会漏掉自然到期，导致怀孕等状态卡在 Follower 上、晋升后一次性分娩数百婴儿）；`ActorEquipment.setItem` 发 `ItemJson`；`NanoObject.setName` 发 `RenameMsg`；`addTrait/removeTrait` 发 `TraitMsg`（`GameHooks.cs:67-70,128-142,520-524,544-553,608-616`；`MirrorManager.cs:1241-1258,1260-1273,1798-1806,1820-1826`）。不存在的 actor 的状态消息进 `_pendingStatuses` 最多等 5 秒重试，因为 King 的 spawn 晚一帧而出生状态立即发出（`MirrorManager.cs:1223-1239`）。
- **磁铁拖拽**：`Magnet.magnetAction` 读本地鼠标，无法用 `clickedFinal` 回放；Follower 本地继续跑磁铁做即时反馈，同时每 50ms 节流上报 `MagnetDrag`，King 的 `RemoteMagnet` 按发送者维护会话：3 格半径拾取（最多 80 单位）、每帧绕目标旋转收拢、0.45 秒无消息自动放下并施加 `magnetized` 状态（`GameHooks.cs:44-48,475-482`；`RemoteMagnet.cs:25-27,47-63,92-158`）。

### 4.4 寻路与空间查询

寻路/空间索引本体在 WorldBox 程序集内，本仓库不含其算法。可验证的只是同步侧接口：King 以 `moveTo` 的逐格提交作为移动事件源（`GameHooks.cs:102-104`），Follower 复用游戏的 `current_path` + `updatePathMovement`（`MirrorManager.cs:1144-1159`）；磁铁拾取用圆形半径扫描 `World.world.GetTile(x,y)` 再 `tile.doUnits`（`RemoteMagnet.cs:66-89`）。[推断] 完整路径规划与 actor 可见性批处理仍由游戏原代码在 King 上执行，Follower 的 `calculateVisibleActors` 只是渲染所需；同步层不缓存也不干预寻路结果。

### 4.5 本章关键发现（锚点）

1. **实体身份由权威主机的 id 唯一决定**，Follower 用 `loadObject` 以原 id 重建，并在晋级时用 `RaiseIdCounters()` 校正本地 id 计数器（`MirrorManager.cs:1087-1116,1994-2017,2121-2154`）。
2. **King 的 AI 与随机决策只跑一份**，Follower 通过 `b6_updateAI`/`updateStats`/`die`/`getHit` Prefix 切断所有会分叉的本地决策与伤害入口（`GameHooks.cs:680-702,768-774`）。
3. **移动与战斗是事件驱动的“每帧批量”**，而非每 tick 位置轮询；早期逐 tile `moveTo` 回放导致卡顿的失败已写进代码注释并改为喂 `current_path`（`MirrorManager.cs:1131-1165`；`Enums.cs:57-62`）。

## 5. 宏观系统

### 5.1 通用结构对象注册表（12 种结构对象 + ActorRemove 子类）

WorldBox 的王国/城市/战争/同盟/阴谋/宗教/文化/语言/建筑/氏族/家庭/军队等系统对象都带一个可序列化的 `*Data`，并在各自 Manager 里由 `loadObject(data)` 创建。同步层构建了 `ObjReg` 注册表（`MirrorManager.cs:127-133,578-632`）：

| Kind | 对象 / Data | Manager 来源 | 首次创建钩子 | 原地更新方式（已存在时） |
|---|---|---|---|---|
| 1 | `Kingdom` / `KingdomData` | `World.world.kingdoms` | `KingdomManager.makeNewCivKingdom` | `Kingdom.setData(data)`（避免 `load2` 用旧 kingID 重链） |
| 2 | `City` / `CityData` | `World.world.cities` | `CityManager.newCity` | `City.loadCity(data)`（重放领地 zones/名/统计） |
| 3 | `War` / `WarData` | `World.world.wars` | `WarManager.newWar` | `MetaObject.loadData(data)` |
| 4 | `Alliance` / `AllianceData` | `World.world.alliances` | `AllianceManager.newAlliance` | `loadData` |
| 5 | `Plot` / `PlotData` | `World.world.plots` | `PlotManager.newPlot` | `loadData` |
| 6 | `Religion` / `ReligionData` | `World.world.religions` | `ReligionManager.newReligion` | `loadData` |
| 7 | `Culture` / `CultureData` | `World.world.cultures` | `CultureManager.newCulture` | `loadData` |
| 8 | `Language` / `LanguageData` | `World.world.languages` | `LanguageManager.newLanguage` | `loadData` |
| 9 | `Building` / `BuildingData` | `World.world.buildings` | `BuildingManager.addBuilding(BuildingAsset,…)` 重载 | 跳过（从不重发） |
| 20 | `Clan` / `ClanData` | `World.world.clans` | `ClanManager.newClan` | `loadData` |
| 21 | `Family` / `FamilyData` | `World.world.families` | `FamilyManager.newFamily` | `loadData` |
| 22 | `Army` / `ArmyData` | `World.world.armies` | `ArmyManager.newArmy` | `loadData` |
| 10 | 特殊 `ActorRemoveKind`（仅用于 `ObjectRemove`） | — | — | 与结构 Kind 共用编号空间，`Reg` 禁止冲突 |

> 说明：代码实际注册 12 类结构对象（Kind 1–9 与 20–22，`MirrorManager.cs:602-631`），`MemberKind` 1–8（`Enums.cs:188-199`）与 `KingdomPropKind` 1–3（`Enums.cs:201-207`）是另一层子类型，不占结构 Kind。

创建统一走 `PatchCreate`：在 Manager 中找方法名且返回类型为对应对象的重载打 postfix，再调 `OnKingObject(obj)`（`GameHooks.cs:145-167,395-406,559-563`）。删除统一走 `PatchRemove(manager.removeObject(type))`；建筑另有 `Building.startDestroyBuilding` 钩子覆盖炸弹/灾害/火烧毁路径，因为那条路径不走 `removeObject`（`GameHooks.cs:169-187,565-575`）。

序列化前必须调用对象的 `prepareForSave()`、`getData()` 或 `save()`：注册表注释指出城市/王国没有 `prepareForSave/getData`，领地和人口在 `save()` 里才写入 `CityData`，不调 `save()` 时 Follower 的城市 `zones` 为空、无领土/旗帜（`MirrorManager.cs:586-600,710-717`）。

### 5.2 成员关系、城市易主、王国属性与战争

- **成员关系**：`Actor.joinKingdom/setReligion/setCulture/joinLanguage/joinCity/setClan/setFamily/setArmy` 后置发 `MemberMsg{ActorId,Kind,TargetId}`（`GameHooks.cs:189-208`, `PatchMember` 431-439；`MirrorManager.cs:756-769,1559-1588`）。Follower 找不到 actor 或目标对象时把消息存入 `_pendingMembers` 最多 30 秒，待新对象落地时 `RetryPendingMembers()` 重试（`MirrorManager.cs:1405-1420,1559-1563`）。
- **城市易主**：`City.joinAnotherKingdom(Kingdom,bool,bool)` postfix 发 `CaptureMsg{CityId,KingdomId,Captured,Rebellion}`；Follower 调同一方法（`GameHooks.cs:210-212,582-586`；`MirrorManager.cs:1590-1599`）。
- **王国属性**：`setKing`/`setCapital`/`setColorID` 发 `KingdomPropMsg`（King→actor id；Capital→city id；Color→color id）；Follower 对 King/Capital 调 `setKing(a,false)`/`setCapital(c)`，颜色只能靠 `KingdomData` 重发（代码注释：颜色不是 granular setter）（`GameHooks.cs:214-220,588-601`；`MirrorManager.cs:778-788,1601-1617`）。
- **战争结束**：`WarManager.endWar` postfix 发 `WarEndMsg{WarId,Winner}`；Follower 调 `wars.endWar(war, (WarWinner)winner)`（`GameHooks.cs:222-224,603-606`；`MirrorManager.cs:790-795,1776-1784`）。
- **原地变更的 MarkDirty**：`City.addZone/removeZone/setCulture/setLanguage/setReligion`、`Kingdom.setCulture/setLanguage/setReligion` 以及非 Actor 的 `NanoObject.setName` 调 `MarkDirty`，当帧 flush 一次、序列化相同则跳过（`GameHooks.cs:196-208,418-429,520-524`；`MirrorManager.cs:668-691,695-743`）。
- **变更检测扫描**：没有方法可钩的原地字段（城市人口/统计等）由 `SendLongPoll` 调 `RefreshStructural`：每 2 秒扫城市/王国，每 5 秒扫文化/宗教/语言/氏族/家庭/军队/同盟/战争/阴谋；通过 `OnKingObject(o, onlyIfChanged: true)` 对序列化 JSON 的 `GetHashCode()` 与上次发送指纹对比；每 30 秒清指纹确保漏发可自愈（`MirrorManager.cs:2540-2585,2635-2655,668-671,731-737`）。注意 `RefreshStructural` 枚举的是 Manager 本身（`CoreSystemManager.GetEnumerator` 走 `_hashset`），不是其 `list` 字段（该字段由游戏 `checkLists()` 重建，Follower 上可能陈旧）（`MirrorManager.cs:2635-2653`）。
- **Follower 链接自愈**：`ApplyObject`/`LinkObjectRefs` 在重建或原地更新后补跑 `Kingdom.load2()`（链接首都/国王并设 King 职业）或 `City.loadLeader()`，并 `LinkMeta` 把 culture/language/religion 的 live 引用指向 `*Data` 中的 id；只在 live 引用确实陈旧时执行，因为 `load2/setLeader` 会 `setProfession → clearGraphicsFully`，每 500ms 执行会抖动渲染（`MirrorManager.cs:1333-1403`）。此外每秒 `RelinkActorsFromData` 遍历存活单位，按 ActorData 的 id 重新对齐 `culture/religion/language/clan/family/army/kingdom` 8 类链接并 `ClearDanglingLinks`（`MirrorManager.cs:1422-1505`）。

### 5.3 世界规则与时代宏观状态

- **世界法律**：`WorldLaws.setAgeEnabled` postfix 发 `WorldLawMsg{Id,Value}`；Follower 反射取 `MapBox.world_laws` 并调 `setAgeEnabled`（`GameHooks.cs:106-107,510-513`；`MirrorManager.cs:571-576,1808-1818`）。
- **时代**：见 §3.3；King 推 `WorldAgeMsg`（`MapStats` 的 age_id/slot/progress/duration/speed/paused/slots），Follower 写回并 `loadAge()`（`MirrorManager.cs:2587-2633`）。
- **世界日志**：`WorldLogMessageExtensions.add` postfix 发 `AnnounceMsg`（13 个字段逐字段传，因为 `WorldLogMessage` 的 `Vector2` 属性 `.normalized` 会自引用而不能 JSON）；Follower `new WorldLogMessage{...}.add()` 重建（`MirrorManager.cs:503-545`；`MirrorCodec.cs:81-90`）。

### 5.4 本章关键发现（锚点）

1. **宏观结构对象走“通用注册表 + Data JSON + 游戏自身 loadObject/setData/loadCity”**，新增一种元系统只需注册 `ObjReg` 并补创建/删除/成员钩子，而不是新增协议分支（`MirrorManager.cs:578-632`；`docs/wiki/Extending-the-Mod.md:82-85`）。
2. **原地可变字段靠哈希差分的定期结构扫描兜底**（2 s/5 s/30 s 重置基线），事件钩子只负责即时性（`MirrorManager.cs:2540-2585,2461-2469`）。
3. **Follower 的引用完整性是显式自愈系统**：PendingMembers、每秒重链、`LinkObjectRefs`、`ClearDanglingLinks` 四处共同保证“对象/成员/引用”最终一致（`MirrorManager.cs:1333-1505,1559-1588`）。

## 6. 关键数据模型与数据结构

### 6.1 协议层核心结构

**`MirrorMessage`（所有世界同步的通用信封）**（`src/Shared/Protocol/Packets.cs:267-279`）：

| 字段 | 类型 | 语义 | 布局/注意点 |
|---|---|---|---|
| `Kind` | `byte` | `MirrorKind` 0–37 | 追加新值不得重编号；旧客户端会误读未知 Kind |
| `SenderId4` | `string` | 发送者外部 Guid；C2S 被服务端覆写为 `s.Id4` | 服务端在 `OnMirror` 内 `msg.SenderId4 = s.Id4`（`GameServer.cs:331`） |
| `Epoch` | `byte` | 世界代际；0 = 尚未同步世界 | 1–255 循环，King 换世界时自增；Follower 丢弃不匹配消息（`MirrorManager.cs:930-937`） |
| `Payload` | `byte[]` | 按 Kind 由 `MirrorCodec` 编解码的不透明载荷 | `PutBytesWithLength` 前缀长度；NetPacketProcessor 单实例复用，缓存必须拷贝（`MirrorManager.cs:915-920`） |

**`MirrorKind` 分组**（`src/Shared/Protocol/Enums.cs:31-183`）：

- 操作/基础：`GodPower=0`、`SpawnUnit=1`、`Terrain=2`、`SimControl=4`、`Death=5`、`Fire=6`、`Trait=7`、`Move=8`、`WorldLaw=9`、`Time=10`、`Rename=11`、`Health=12`、`Status=13`、`Equip=14`。
- 宏观/结构：`Object=15`、`ObjectRemove=16`、`Member=17`、`Capture=18`、`KingdomProp=19`、`WarEnd=20`、`Disaster=21`。
- 轮询/纠偏：`ShortPoll=23`、`LongPoll=24`、`ExtraLongPoll=25`、`ActorResync=26`、`WorldAge=27`、`Anim=28`。
- 表现/附属：`Projectile=29`、`Slash=30`、`Plugin=31`、`Announce=32`、`Weather=33`、`MagnetDrag=34`。
- 快照/收敛：`SnapshotMark=35`、`ActorRoster=36`、`ActorRequest=37`。
- 保留：`GoTo=22`（注释 `(reserved / unused)`）、`EntityState=3`（注释说被 `Move` 取代，但服务端路由仍对 `EntityState` 用 `Sequenced`，`GameServer.cs:338-339`；`OnMirror` 没有 `EntityState` 分支，[推断] 为弃用残留）。

**`SnapshotChunk`（分块世界快照）**（`Packets.cs:336-355`）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `TargetId4` | `string` | 目标外部 id；空串 = 广播 resync（所有 Follower） |
| `TransferId` | `int` | 传输序号；新传输覆盖同受众未完成旧传输 |
| `Epoch` | `byte` | 快照代表的世界代际 |
| `Index` / `Count` | `int` | 当前块下标与总块数 |
| `TotalBytes` | `int` | 重组缓冲大小与进度显示 |
| `Data` | `byte[]` | 每块最大 `SnapshotChunkSize = 48 * 1024` 字节（`NetProtocol.cs:31-35`） |

**`SpawnMsg` / `ActorStateMsg` / `ActorStateMode` / `PollKind`**（`src/Shared/Protocol/MirrorCodec.cs:15-51`）：

- `SpawnMsg{SubId:long, SubspeciesJson:string, ActorJson:string, SubSapient:bool}`：一次创建携带完整 `ActorData` 与可选 `SubspeciesData`；`SubSapient` 是 King 对 `isSapient()` 的强制覆盖，因为基因组不同步（`MirrorManager.cs:20-22,1099-1107`）。
- `ActorStateMsg{Id:long, Mode:byte, Json:string, StatsJson:string}`：`Mode=Full(0)` 携带整份 `ActorData`，`Patch(1)` 仅携带与上次发送相比变化的字段；`StatsJson` 为 King 算好的 `Dictionary<string,float>`（`MirrorCodec.cs:31-36`）。
- `PollKind`：`Age=0(已改用 Overgrowth)`、`Health=1`、`Nutrition=2`、`Happiness=3`、`Stamina=4`、`Mana=5`、`Overgrowth=6`；注释说明 raw `age_overgrowth` 优先于派生 Age，因为发送派生年龄在跨年边界会有 1 年漂移（`MirrorCodec.cs:38-51`）。

### 6.2 客户端/服务端运行时结构

| 结构 | 字段/类型 | 语义与容器选择 | 锚点 |
|---|---|---|---|
| `Session` | `NetPeer Peer`、`string Id4`、`string Username`、`bool AuthPending`、`Room CurrentRoom`、`DateTime LastResyncRequestUtc`、`string Ip`、`DateTime ConnectedAtUtc` | 每连接状态；`GameServer._sessions` 用 `Dictionary<NetPeer, Session>`，单线程访问 | `src/Server/Net/Session.cs:7-36`；`GameServer.cs:30` |
| `Room` | `ShareableId/Name/Visibility/PasswordHash/KingId4/IsPermanent/MaxPlayers`；`Dictionary<string,Member> _members`；`LinkedList<LogEntry> _log`（`MaxLog=300`） | 成员按 id4 字典 O(1) 查；日志用链表头删保持固定 300 条；全部无锁单线程 | `src/Server/Rooms/Room.cs:30-74` |
| `Member` | `Session Session`、`RoomRole Role`；只读代理 `Id4/Username` | 房间成员与角色；角色 `Player=0/Admin=1/King=2` | `Room.cs:12-21`；`Enums.cs:4-14` |
| `RoomManager` | `Dictionary<string,Room> _rooms`（`OrdinalIgnoreCase`）、`_proc`、`_log`、`RoomSettings` | 4 位共享码；永久大厅 `0000` 起；`MaxRooms=200`、`MaxPlayersPerRoom=16` 默认 | `src/Server/Rooms/RoomManager.cs:10-52`；`appsettings.json:24-30` |
| `NetClient` | `_server:NetPeer`、`State/LoggedIn/Id4/Username/RoomId/RoomName/MyRole/Roster/RoomList/Logs`、`_rejoinRoomId/_rejoinPassword`、`_suppressAutoLogin` | 客户端会话单一实例；UI 通过事件订阅（`OnStateChanged/OnAuth/OnRoomJoined/OnRosterChanged/OnMirror/...`） | `src/Client/Net/NetClient.cs:20-87` |
| `PingHud` 静态传输状态 | `_transferPct`、`_transferLabel`、`TransferStatus` | 跨 MonoBehaviour 的静态进度条状态，供 UI 与 Dev REST 读取 | `src/Client/UI/PingHud.cs:27-28,130-147` |
| `MirrorManager` 映射/基线 | `_kingToLocal:Dictionary<long,Actor>`、`_sentObjHash:Dictionary<long,int>`、`_sentActorJson:Dictionary<long,JObject>`、`_sentStatsHash`、`_sentVitals:Dictionary<long,int[]>`、`_sentOvergrowth`、`_lastAnim`、`_pendingMoves/_pendingSlashes`、`_postSnapshotBuffer:List<MirrorMessage>` | 全部在主线程访问；`HashSet<object> _dirtyObjects` 按对象引用去重；缓冲上限 50,000 | `MirrorManager.cs:38-40,147-203,668-676,816-819,2256-2260,2320-2334` |

### 6.3 精炼代码片段：服务端 King 权威路由

```csharp
// src/Server/Net/GameServer.cs:327-349
private void OnMirror(MirrorMessage msg, NetPeer peer)
{
    var s = SessionOf(peer); if (s == null || s.CurrentRoom == null) return;
    var room = s.CurrentRoom;
    msg.SenderId4 = s.Id4;
    LogMirror(s, msg);
    var method = (MirrorKind)msg.Kind == MirrorKind.EntityState
        ? DeliveryMethod.Sequenced : DeliveryMethod.ReliableOrdered;
    if (room.KingId4 == s.Id4)
        room.BroadcastExcept(_proc, s.Id4, msg, method);   // 权威事件 → 其余所有人
    else
    {
        var king = room.GetKing();
        king?.Session.Peer.Send(_proc, msg, method);       // 玩家意图 → 仅 King
    }
}
```

**为什么这么做**：路由只需比较 `room.KingId4 == s.Id4`，服务端不理解载荷，因此新增同步类型无需改服务端；单条广播复用同一 `NetDataWriter` 写出（`Room.BroadcastExcept`，`Room.cs:131-140`），避免每成员重复序列化。

### 6.4 本章关键发现（锚点）

1. **协议信封是 `byte Kind + SenderId4 + byte Epoch + byte[] Payload`**，载荷由共享的 `MirrorCodec` 编解码，服务端对绝大多数 Kind 只转发不理解（`Packets.cs:267-279`；`MirrorCodec.cs:102-499`）。
2. **快照分块结构携带 `TransferId/Epoch/Index/Count/TotalBytes`**，可靠有序传输即可靠计数重组（`Packets.cs:336-355`；`MirrorManager.cs:199-203,2762-2801`）。
3. **所有“上次发送基线”都在 King 内存的字典里**（对象哈希、actor JSON、stats 哈希、五项体征、overgrowth、动画状态），用于差分；这些字典在快照与 30 秒重置（`MirrorManager.cs:2530-2538,2400-2405`）。

## 7. 架构范式与解耦机制

### 7.1 范式组合

这不是 ECS 项目，而是四层混合：

1. **闭源 OOP 游戏主体**（WorldBox 的 Actor/Kingdom/Manager 层次，本仓库只通过 Harmony 切面接触）；
2. **AOP 式事件采集（Harmony Prefix/Postfix/Finalizer）**：`GameHooks.Apply` 一次性 patch 数十个方法（文件内 patch 调用点 94 处，含 `PatchCreate/PatchRemove/PatchDirty/PatchMember` 辅助调用；运行日志会输出实际 `patched` 计数，`GameHooks.cs:386-388`），每个钩子只做转发，逻辑集中到 `MirrorManager.OnKing...`/`MarkDirty`；
3. **中心协调器（Facade）**：`MirrorManager` 2,847 行，同时承担采集入口、发送调度、接收分发、`ApplyX`、快照传输、自愈与错误隔离；
4. **中继服务器 + 无状态信封协议**：服务端只维护账号/房间/权限，镜像消息按角色路由。

### 7.2 解耦机制与不变量

- **“是否权威”统一由 `WbmpApi.IsAuthority` / `MirrorManager.IsKing` 判断**：`IsAuthority` 在单机为 true，联机仅 Owner 为 true；第三方 Mod 只写一个 `if (!WbmpApi.IsAuthority) return;` 即可避免各端各自改世界（`src/Client/Api/WbmpApi.cs:28-37`；`PLUGINS.md:23-36`）。
- **应用回环标志**：`ApplyingRemote`、`ApplyingSpawn`、`_applyingMove/_applyingSlash/_applyingStatus/_applyingEquip/_applyingObject/_applyingMember/_applyingCapture/_applyingKProp/_applyingLaw/_applyingRename/_applyingWeather/_applyingProjectile/_applyingDisaster/_applyingAnnounce`，以及 `InGodPower`。它们让同一个钩子在“本地真实变化”与“远端回放”两种语境下行为不同（`MirrorManager.cs:32-36,134-135,147-151,571,804`；`GameHooks.cs:456-468`）。
- **世界代际门控（Epoch）**：每个 `MirrorMessage` 带 epoch，`OnMirror` 在入口丢弃不匹配消息；新 Follower 的 `_appliedEpoch=0`，在首个快照前什么都不应用，避免污染菜单态世界（`MirrorManager.cs:163-174,930-937`）。
- **快照切换协议（SnapshotMark + 缓冲重放）**：King 序列化快照后立刻在可靠镜像流上发 `SnapshotMark{transferId,target}`，再在 channel 1 发块；Follower 收到 Mark 后把后续实时消息暂存（拷贝），快照加载完成后按序重放，期间 `_replaying=true` 绕过缓冲判断（`MirrorManager.cs:812-830,878-910,2681-2686`）。
- **插件扩展面**：`WbmpApi.RegisterChannel(channelId, handler)` / `Send(channelId, payload)` 把第三方状态包进 `MirrorKind.Plugin`；服务端仍按角色路由（King→Followers，Follower→King），`OnMirror` 里 `DispatchInternal(pm, !IsKing)`——注释强调“No automatic relay: that used to re-broadcast raw follower requests to everyone flagged as if the owner had sent them”（`WbmpApi.cs:69-122`；`MirrorManager.cs:1039-1047`）。这是一条真实被修掉的踩坑记录。
- **服务端并发模型**：主轮询线程独占房间/会话状态；数据库与 PBKDF2 在 `wbmp-auth` 单线程；管理 HTTP 线程通过 `OnMain/OnDb` 回投；没有 `lock`（`GameServer.cs:16-23,36-38`；`GameServer.Admin.cs:12-16,58-71`）。单独线程的代价是必须拷贝请求字段，因为 `NetPacketProcessor` 复用了请求实例（`GameServer.cs:188-209` 的 `string user = req.Username` 注释）。

### 7.3 新增同步项的扩展配方（代码自述）

`docs/wiki/Extending-the-Mod.md:72-92` 给出并可从代码验证的流程：

- 离散事件：追加 `MirrorKind`（只追加不重编号）→ 在 `MirrorCodec` 加载荷结构 + 编解码 → 在 `GameHooks` 加 postfix 调 `OnKingX` → `OnKingX` 只在 `Active && IsKing && !_applyingX` 时发 → `OnMirror` 加 case 与 `ApplyX`（进入时置 `_applyingX`，`finally` 复位）→ 若不兼容旧客户端则升级 `NetProtocol.ConnectKey`。
- 元系统：在 `BuildObjectRegistry` 调 `Reg(...)`（避开已占用的 1–9、10、20–22）→ `GameHooks.Apply` 里加 `PatchCreate/PatchRemove/PatchMember` → Follower 侧自动走 `ApplyObject/LinkObjectRefs/ApplyObjectRemove`。
- 无钩子的连续值：在 King 侧做“上次发送值”差分（参考 `SendVitals`、`TryBuildActorState`、`RefreshStructural`），不要周期发送未变化数据（`Extending-the-Mod.md:87-89`）。

### 7.4 本章关键发现（锚点）

1. **可扩展性的核心是“一个 Kind 一个 Codec + 一个 OnKing/Apply 对称对 + 回环标志”**，协议与服务端不需要随实体种类扩张（`Enums.cs:31-183`；`MirrorManager.cs:912-1052`；`Extending-the-Mod.md:72-80`）。
2. **结构对象进一步用反射注册表消掉重复代码**：`ObjReg` 缓存 Data 字段/方法/Manager 工厂，统一 `OnKingObject` 与 `ApplyObject`（`MirrorManager.cs:127-133,578-632,695-743,1275-1330`）。
3. **服务端通过“角色路由”天然把冲突收束到单写者**：Follower 发来的任何 `MirrorMessage` 只到 King，King 回放后的结果再广播；服务端不做载荷校验也不模拟（`GameServer.cs:327-349`）。
## 8. 性能优化、并发与 GPU

### 8.1 服务端：无锁单线程 + 两个受控工作线程

- 网络/房间主循环单线程（`Program.cs:114-119`），`GameServer` 注释明确“所有 handler 在 PollEvents 循环跑，无需锁”（`GameServer.cs:16-23`）。
- 账号/数据库操作在单独 `wbmp-auth` 线程串行执行，完成后通过 `ConcurrentQueue<Action> _mainQueue` 投回轮询线程（`GameServer.cs:36-38,62-82,222-232`）；这样一批 PBKDF2 登录不会阻塞实时游戏消息。
- 管理面板 Kestrel 线程通过 `TaskCompletionSource` + 队列调用回主线程或数据库线程，保证游戏状态不被跨线程读写（`GameServer.Admin.cs:58-71`）。
- 镜像消息按房间广播时只序列化一次 `NetDataWriter`，再循环 `peer.Send`（`Room.cs:121-151`），这是服务端主要的带宽热路径优化。

### 8.2 客户端：分层批处理与差分预算

| 手段 | 机制 | 证据频谱/参数 | 锚点 |
|---|---|---|---|
| 每帧批处理 | `Move` 与 `Slash` 先入 `List`，`Pump` 一帧发一个 `ushort` 计数 + 定长记录的批包 | `Move` 3 个 long/int 字段/项；`Slash` 9 字段/项 | `MirrorManager.cs:147-150,2210-2222`；`MirrorCodec.cs:157-172,239-263` |
| 稀疏事件队列 | spawn 延迟一帧合并；结构对象 dirty 集合去重后每帧 flush 一次；仅变化才发 | `_pendingSpawns`、`_dirtyObjects`、`_sentObjHash` | `MirrorManager.cs:367-387,668-691` |
| 三档轮询 | 100ms 动画差分；500ms 年龄/结构/时代；1s 体征+actor 记录 | 见 §2.3 表 | `MirrorManager.cs:2240-2245` |
| Actor 记录差分 | 每次序列化 `ActorData`，去掉位置/体征后与上次 `JObject` 逐字段 `DeepEquals`；有变化发 `Patch`，字段被重置默认/无基线/30 秒滚动刷新才发 `Full`；`StatsJson` 单独哈希 | `ResyncBatchSize = 60`；`_actorFullPeriod = max(30s, units/10)` | `MirrorManager.cs:2310-2320,2359-2407,2414-2416` |
| 轮转批量化 | `SendActorResync` 每 1 秒取 `units` 中游标后至多 60 个，`_resyncCursor` 环形推进，避免“每秒序列化全部 actor 把通道打满” | 注释记录旧实现让几百单位世界每秒数 MB、Follower 落后数分钟 | `MirrorManager.cs:2314-2319,2429-2448` |
| 体征标量流 | 只对变化的 health/nutrition/happiness/stamina/mana 发 `LongPoll` 标量批，替代“营养少 1 就发 1KB ActorData” | `_sentVitals` 初始 `int.MinValue` | `MirrorManager.cs:2330-2358` |
| 结构对象哈希节流 | 全量 sweep 后逐对象 `json.GetHashCode()` 对比，每 30 秒清基线防漏 | 城市/王国 2s；其余 5s | `MirrorManager.cs:664-671,731-737,2560-2581` |
| 动画差分 | 遍历所有存活单位读 `ai.action.force_animation(_id)`、`ai.task.id`、`timer_jump_animation`；仅变化者入批；`_lastAnim` 超 `_animSeen` 时清理死 id 防字典增长 | 100ms 周期 | `MirrorManager.cs:2256-2308` |
| 快照分块与通道隔离 | 48KB/块，`PumpSnapshotTransfers` 每帧最多提交 2 块；走独立 LiteNetLib channel 1，避免巨量块阻塞 channel 0 实时镜像 | `SnapshotChannel=1`、`ChannelCount=2` | `NetProtocol.cs:25-35`；`MirrorManager.cs:2725-2751`；`GameServer.cs:435-456` |
| 反射缓存 | 启动时一次性 `AccessTools.Method/Field/PropertyGetter` 缓存；构造 `BehaviourActionActor` 与 task 资产也按 id 缓存（含 null 缓存） | `_animActionCache`、`_taskCache`、`_checkListsCache`、`_beginChecksUnitsCache`、`_objDataField` 等 | `MirrorManager.cs:42-134,1669-1670,1733-1747`；`GameHooks.cs:871-895` |
| 异常隔离 | `Pump` 每个子系统独立 `try/catch`；被动模拟每个子调用 `Safe()`；Follower 渲染 NRE 由 Finalizer 吞掉 | 注释记录一次 `Pump` 重复抛出导致 Dev REST drain 被饿死、“king wedged” | `MirrorManager.cs:2181-2186`；`GameHooks.cs:786-869,946-976` |

### 8.3 并发与线程模型小结

- **服务端**：网络轮询线程 + 鉴权工作线程 + Kestrel（AdminHost 与 ApiHost 各自线程池）；共享状态通过明确“谁拥有”划分（`_sessions/_rooms` 只在轮询线程；DB 只在 auth 线程）。
- **客户端**：所有 Unity/游戏状态只在主线程；网络 `Poll` 在 `NetPump.Update`；唯一后台线程是版本检查（`UpdateChecker`，`new Thread(Check)`，`src/Client/Net/UpdateChecker.cs:24-29`）；Debug 的 `DevRestServer` 用后台 `HttpListener` 线程 + 主线程 `Drain()` 队列（`DevRestServer.cs:40-58,83-96`）。
- **GPU**：无 GPU 计算或批量渲染；`Model3D` 彩蛋用独立 overlay 相机在未使用 layer 31 上渲染 glTF 模型（`src/Client/UI/Model3D.cs:13-21`）。渲染与同步解耦方式是 Follower 复用游戏原渲染管线，只提供真实 actor 状态/动画数据。

### 8.4 已知性能瓶颈与作者对策

1. **Follower 落后数分钟（已修）**：旧版每秒全量 Actor JSON 撑爆通道 → 改为每 actor 30 秒滚动 + 每秒最多 60 个轮转 + 字段 Patch（`MirrorManager.cs:2314-2319,2359-2360`）。
2. **整世界快照重载破坏体验**：所以把周期快照默认关闭（`PeriodicSnapshotSeconds = 0f`，`MirrorManager.cs:155-159`），只在入房/手动/换世界时发。
3. **大世界快照序列化在主线程**：`StartSnapshotTransfer` 同步调 `WorldSync.Save()` 并在内存中做 zip；`ClearDanglingLinks` 会遍历所有单位；这是不可回避的卡顿点，[推断] 地图越大单次停帧越长；分块只在发送阶段平滑（`MirrorManager.cs:2668-2693,2727-2751`）。
4. **每 500ms 结构 sweep 仍会 `prepareForSave()+save()+JsonConvert.SerializeObject` 全部文化/宗教/语言/氏族/家庭/军队/同盟/战争/阴谋**：即使内容没变也要先序列化再比哈希（`MirrorManager.cs:2640-2653,710-718`），对象多时是明显 CPU 开销，[推断] 作者用哈希跳过网络但未跳过序列化成本。
5. **高可靠有序通道上的高频包**：`Move`、`Slash`、`Health`、`Status` 等全走 `ReliableOrdered`（`Send` 默认，`MirrorManager.cs:2840-2845`），慢链路可能队头阻塞；服务端只把 `EntityState` 与 `CursorUpdate` 设为 `Sequenced`（`GameServer.cs:313-314,338-339`），而 `EntityState` 已基本弃用。

### 8.5 本章关键发现（锚点）

1. **最重要的性能修复是“Actor 记录从每秒全量改为 60 个/秒轮转 + JSON 字段补丁 + 30 秒滚动全量”**，直接把带宽上限与世界规模解耦（`MirrorManager.cs:2310-2320,2359-2407,2429-2448`）。
2. **快照走独立通道、每帧限 2 块、48KB 分块**，设计目标是让“大世界传输不阻塞实时镜像流”（`NetProtocol.cs:25-35`；`MirrorManager.cs:2725-2751`）。
3. **单线程所有权模型避免锁，但要求跨线程调用都排队回投**（服务端 `OnMain/OnDb`、客户端 `DevRestServer.Drain`），代价是每轮 Poll 额外处理队列与潜在延迟（`GameServer.Admin.cs:58-71`；`DevRestServer.cs:83-96`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 世界存档/快照格式

- 世界快照完全复用 WorldBox 自带存档：`SaveManager.currentWorldToSavedMap()` 返回 `SavedMap`，`toZip()` 产出 zlib 压缩 JSON；加载用 `SaveManager.loadMapFromBytes(byte[])`（`src/Client/Mirror/WorldSync.cs:13-40`；`docs/ARCHITECTURE.md:115-118`）。
- 本仓库**不负责存档版本迁移**：格式版本由游戏本体管理；协议兼容性靠 `NetProtocol.ConnectKey = "WBMP/4"`，连接握手时不匹配直接拒绝并告知对方版本（`NetProtocol.cs:15-20`；`GameServer.cs:94-104`）。注释列出各版本语义：v2 引入 epoch/分块快照/重同步请求；v3 多大厅/房间上限/会话令牌/RoomLeft；v4 事件同步/快照切换标记/actor roster/氏族家庭军队（`NetProtocol.cs:15-19`）。
- **序列化细节**：`JsonConvert.SerializeObject(data, JsonHelper.read_settings)` 复用游戏 JSON 设置；发送前 `prepareForSave`/`save`/`getData` 填充存档派生字段（`MirrorManager.cs:586-600,710-718,392-401`）。`WorldLogMessage` 因 Unity `Vector2` 自引用不可 JSON，改为逐字段 DTO（`MirrorCodec.cs:81-90`；`MirrorManager.cs:503-506`）。
- **Patch 合并陷阱**：游戏 `JsonHelper.read_settings` 使用 `DefaultValueHandling.IgnoreAndPopulate`，直接 `PopulateObject` 会把补丁中缺失字段重置为默认值（health=100、city=-1 等），且 Json.NET 默认合并会向列表追加（Trait 翻倍）。因此 `PatchSettings` 覆盖为 `ObjectCreationHandling.Replace` + `DefaultValueHandling.Include`，并保留 Null/缺失成员/ContractResolver/Converters（`MirrorManager.cs:1871-1893`）。
- **状态消息不进存档**：发送前快照后立刻 `SendLiveStatuses()` 把每个单位当前未结束状态（剩余时间）逐条以 `Status` 消息补发，因为游戏存档不包含运行中的 status（`MirrorManager.cs:2695-2723`）。

### 9.2 服务端持久化与数据驱动

- **账号持久面极小**：`IPlayerStore` 只含账号/会话/管理员/封禁（`src/Server/Data/IPlayerStore.cs:12-59`），房间与世界全部内存态不持久化（`Room.cs:23-27`；`docs/ARCHITECTURE.md:51`）。SQLite schema 在首次启动 `CREATE TABLE IF NOT EXISTS` 自动建表，并顺手删过期 session（`SqlitePlayerStore.cs:29-68`）。Mongo 实现同接口，注释称用于官方实例（`IPlayerStore.cs:7-10`；`MongoPlayerStore.cs`）。
- **安全存储**：口令 PBKDF2-SHA256、100,000 次迭代、16 字节盐、32 字节 key（`AuthService.cs:34-36,135-150`）；"remember me" 令牌 32 字节随机数，仅存 SHA-256 哈希，30 天有效且 TokenLogin 时滑动过期（`AuthService.cs:38,104-133`）；密码比较用 `CryptographicOperations.FixedTimeEquals`（`AuthService.cs:149`）。
- **配置数据驱动**：`ServerSettings.Load` 按 `appsettings.json → appsettings.Local.json（exe 目录/工作目录）→ WBMP_SETTINGS 指向文件 → WBMP_ 前缀环境变量` 叠加，后来源覆盖前者（`src/Server/ServerSettings.cs:10-21,52-71`；`appsettings.json` 每键带注释）。房间大厅名单、每房人数上限、玩家房上限、端口、数据库提供方、管理面板、HTTPS 证书全部可配（`appsettings.json:11-50`）。
- **管理面板静态资源**：构建产物 `Admin/wwwroot/*.*` 作为嵌入资源打进 DLL（`WorldboxMP.Server.csproj:37-40`），`AdminHost` 从 `ManifestResourceStream("admin/"+name)` 读取并响应（`AdminHost.cs:92-97,189-196`），部署无需携带静态目录。

### 9.3 Mod 与第三方 SDK

- **官方插件接口 `WbmpApi`**：角色查询（`InRoom/IsAuthority/IsKing/IsFollower/ApplyingRemote`）、会话（`Username/RoomId/Players`）、生命周期事件（`RoomJoined/RoomLeft/RosterChanged`）、命名通道 `RegisterChannel/Send`（`WbmpApi.cs:23-101`）。通道负载不透明，路由遵循 King 权威：King 发 → 所有 Follower 收到 `senderIsKing=true`；Follower 发 → 只有 King 收到 `senderIsKing=false`，由插件自行校验后再广播权威结果（`PLUGINS.md:76-84`；`MirrorManager.cs:1039-1047`）。
- **`IsAuthority` 单机也为 true**：让同一套 `if (!IsAuthority) return` 在单人和多人下都成立，联机逻辑不侵入单机路径（`WbmpApi.cs:28-31`；`PLUGINS.md:35-36`）。
- **Mod 装载与依赖布局**：NML 只把顶层 DLL 当 Mod，`LiteNetLib.dll` 与 `WorldboxMP.Shared.dll` 放 `lib/`，由 `LibResolver.Install(folder)` 在 `Load()` JIT 前注册解析（`ModMain.cs:17-26`；`WorldboxMP.Client.csproj:168-191`；`Troubleshooting.md:25-27`）。
- **发布链**：版本号每次构建按 `yyyy.MM.dd.HHmm` 生成并写入部署的 `mod.json`（`WorldboxMP.Client.csproj:139-144,189`）；Release 用 Obfuscar 混淆客户端 DLL（保护基于名字的运行时查找）并组装 `bin/Publish/<channel>-<version>`（`WorldboxMP.Client.csproj:193-225`）；服务端地址 `MainServerSource` 在构建期写入 `BuildConfig.MainServerSource`（`WorldboxMP.Client.csproj:146-166`）。
- **无正式 Mod 规则 JSON/Script 加载层**：客户端没有数据驱动配置/脚本热载；`mod.json` 仅 NML 声明（`src/Client/mod.json`），同步载荷由游戏自身资产 id 与 `*Data` JSON 构成。

### 9.4 本章关键发现（锚点）

1. **世界快照 = 游戏原生 zlib JSON 存档**，Mod 不自建世界序列化与版本迁移；代价是强依赖游戏存档格式与 `SaveManager` API（`WorldSync.cs:13-40`）。
2. **对游戏 JSON 设置的补丁合并必须重写为 `Replace + Include`**，否则缺失字段被重置、列表被追加，是极易踩坑的序列化细节（`MirrorManager.cs:1871-1893`）。
3. **持久化只有账号/会话/封禁，世界不落服务端**；服务器重启或房间清空不保留世界（`IPlayerStore.cs:12-59`；`RoomManager.cs:159-167`）。

## 10. 表现层与交互/网络

### 10.1 客户端 UI 与反馈

- **入口与窗口**：联机窗口继承 NML `SingleAutoLayoutWindow`，复用游戏原生窗口框架与滚动布局；每个面板（登录/大厅/创建/加入/房间/设置）构建一次，`Refresh()` 只切活跃面板和文本，所有按钮按连接状态与请求在途状态门控（`src/Client/UI/MultiplayerWindow.cs:11-18,574-609`）。F9 全局开关（`NetPump.cs:50-52`）；工具栏第 7 个页签由 `MultiplayerTab.TryCreate` 懒创建，按钮根据登录/入房状态置灰并给提示（`MultiplayerTab.cs:12-16,31-81,93-115`）。
- **重同步按钮**：King 点“Resend world”调 `ForceSnapshotToAll()`；Follower 点“Resync”发 `ResyncRequest`，服务端限流 8 秒一次后向 King 发 `SnapshotRequest{ForId4}`（`MultiplayerWindow.cs:466-480`；`GameServer.cs:458-474`）。入房时服务端 `OnJoinRoom` 若房内有其他 King，会自动发 `SnapshotRequest` 给 King（`GameServer.cs:284-287`）。
- **远程上帝之手光标**：`PlayerCursors` 在主线程每 50ms（20Hz）把本地鼠标换算为世界坐标发 `CursorUpdate`（`Sequenced` 不可靠有序，`GameServer.cs:309-315`）；远端用屏幕空间 overlay Canvas（`sortingOrder=31000`）叠在游戏上，世界坐标指数平滑 `1-exp(-dt*14)` 到屏幕点，离屏时钉在屏幕边缘并降透明度，打开游戏窗口时隐藏（`PlayerCursors.cs:10-17,35,86-128`）。服务端 `OnCursor` 用会话 `Id4` 覆写发送者再广播给除自己外全员（`GameServer.cs:309-315`）。
- **HUD**：`PingHud` 顶部右侧显示版本、收发字节、ping；ping 直接取 LiteNetLib 的 `TransportRttMs`（库自身逻辑线程测量，不受 Unity 主线程卡顿影响），颜色阈值 `<80ms` 绿、`<160ms` 黄、否则红；F3 开关（`PingHud.cs:9-12,154,174-191`）。大快照（>6 块，约 288KB）显示进度条与 MB 数（`MirrorManager.cs:195-197,2778-2788`；`PingHud.cs:86-126`）。另有 “The Owner has paused the game” 横幅（`PingHud.cs:66-84,156-157`）。
- **调试与彩蛋**：输入 `its all ogre now` 会召唤 3D `shrek.glb` 屏幕弹球彩蛋（`Model3D.cs:12-14,98,137`）；Debug 构建有独立控制台、自动登录与 8750+ HTTP 控制桥（`DevAutoLogin.cs`、`DevRestServer.cs`、`TestBridge.cs`）。

### 10.2 网络传输与发现/大厅

- **传输层**：LiteNetLib 1.3.1 over UDP；`ConnectKey = "WBMP/4"` 握手；`ChannelsCount=2`；默认 `ReliableOrdered`，光标与旧 `EntityState` 用 `Sequenced`；`AutoRecycle=true`、`UpdateTime=15`（`NetProtocol.cs:15-35,53-68`；`GameServer.cs:47-52`；`NetClient.cs:91-96`）。未启用 `UnconnectedMessagesEnabled`，无广播发现/局域网扫描，**发现方式是“已知服务器地址 + 房间列表 + 4 位分享码”**（`NetClient.cs:91-96`；`NetProtocol.cs:37-50`；`RoomManager.cs:69-77`）。
- **寻址与配置**：客户端默认服务器地址在构建期由 `MainServerSource` 烘进程序集（当前仓库默认 `http://65.75.203.165:50001`，`WorldboxMP.Client.csproj:152`），`EndpointConfig` 解析 scheme/host/port 得到 UDP 游戏端口与 REST origin（`EndpointConfig.cs:24-43`）；玩家在设置面板手填 host/port 存 `PlayerPrefs` 覆盖默认值（`ServerConfig.cs:26-36`；`MultiplayerWindow.cs:486-518`）。Debug 构建默认 `127.0.0.1:40441`（`ServerConfig.cs:14-18`）。
- **大厅与房间**：服务端按配置创建永久大厅 `0000, 0001, ...`（`RoomManager.cs:43-51`，默认 `Lobby/Sandbox/Chaos`，`appsettings.json:24-30`）；玩家房共享码随机 4 位 `A-Z0-9` 且不允许全数字（数字保留给大厅）（`ShareableId.cs:14-24`；`RoomManager.cs:69-77`）。房间内角色 `King/Admin/Player`；King 离开时 Admin 优先、否则最早成员继承，空玩家房删除（`RoomManager.cs:147-181`）；第一个进入空永久大厅的玩家成为 King（`RoomManager.cs:131-134`）。
- **重连与自动恢复**：`NetClient` 在连接成功时若本地有令牌自动 `TokenLogin`；被动断线时记录所在房号与密码，重新鉴权成功后自动 `JoinRoom` 回原房；若被“同一账号在别处登录”踢下线，则设置 `_suppressAutoLogin` 不自动重登，避免两个客户端互相挤掉（`NetClient.cs:155-177,274-287,359-377`；`NetProtocol.cs:41-44`）。
- **房间/账号安全**：房密最多 16 字符，内存存 SHA-256；用户名 3–24、允许字母数字 `_ - .` 及单词间单空格；房间名/公告/原因经 `SafeText.Clean` 去控制字符与 `<`/`>`，防 Unity 富文本注入（`Room.cs:30-36,75-84`；`AuthService.cs:44-61`；`SafeText.cs:6-24`）。同一账号重登会踢掉旧会话（`GameServer.cs:157-171`）；封禁按 IP 或 account id4，支持到期时间与管理员在线踢出（`GameServer.Admin.cs:23-56,164-189`）。
- **REST 与控制面**：公共 API 仅 `GET /api/v1/version` 与 `/api/v1/health`（`ApiHost.cs:42-53`）；管理面板独立端口（默认 `127.0.0.1:40480`，默认关闭），含 Cookie 会话 12 小时、安全头（CSP/X-Frame-Options 等）、写请求需 `X-Wbmp: 1` 头（`AdminHost.cs:29-39,79-90,128-139`）。文档明确“故意没有登录限流/锁定，靠封禁治理”（`Hosting-a-Server.md:59-62`；`AdminHost.cs:33`）。

### 10.3 延迟、冲突与同步公平性

- **没有客户端预测/回滚**：Follower 的本地操作（GodPower/Magnet）被抑制或仅做即时视觉反馈；真正状态由 King 回放后广播，[归纳] 体感是“操作延迟 = 本地→服务器→King→服务器→本地”的完整往返，适合慢节奏上帝模拟而不适合毫秒级竞技。
- **冲突处理 = 单写者排序**：所有世界修改只由 King 执行；不同 Follower 的意向按服务端 `ReliableOrdered` 顺序到 King；`GodPower` 在 King 的 `OnMirror` 中先 `ApplyGodPower` 再 `if (IsKing) Send(...)` 广播（`MirrorManager.cs:951-954`），Follower 收到后回放，形成全序。
- **自我回显**：Follower 发 GodPower 后不会本地执行（`ClickedFinal_Prefix` 返回 `IsKing=false`，`MirrorManager.cs:313-353`；`GameHooks.cs:456-463`），等服务端把 King 广播的同一 GodPower 发回来再 `ApplyGodPower`；King 自己发起的操作在本地 `clickedFinal` 真实执行，不经过 `OnMirror` 的 `ApplyGodPower`（因为 King 发的包不会被服务端回送给自己，`GameHooks.cs:456-463` 的 `OnLocalGodPower` 在 King 上发完仍 `return IsKing=true` 让本地继续执行）。
- **Ping 探针**：代码保留了 `PingProbe`/`PongReply` 经服务器到 King 再回显的往返测量（`NetClient.cs:318-336`；`GameServer.cs:417-433`），但 HUD 注释说明现在改用 LiteNetLib 传输 RTT，不再发应用层探针（`NetPump.cs:44-45`；`PingHud.cs:9-12`）。

### 10.4 本章关键发现（锚点）

1. **传输层只有“已知地址 UDP + TCP REST”，无局域网发现、无 NAT 打洞、无 P2P**；房间靠服务端列表与 4 位码发现（`NetClient.cs:91-96`；`NetProtocol.cs:37-50`）。
2. **快照/重同步在服务端有 8 秒冷却，客户端断线 5 秒重连并带令牌自动重进房**（`GameServer.cs:458-474`；`NetPump.cs:32-42`；`NetClient.cs:359-377`）。
3. **冲突完全靠“Follower 不得直接改世界 + King 单写者执行并广播”消解**，没有预测回滚或并发合并逻辑（`docs/ARCHITECTURE.md:135-155`；`GameServer.cs:335-349`；`WbmpApi.cs:28-37`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 前提：自研项目拥有自己的模拟源码，不必像本项目那样依赖 Harmony 反射；下列模式按“抄思想、改接口”给出落地要点。

### Must

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **单写者权威主机（Owner/King）+ 无状态中继** | 避免闭源/复杂模拟的确定性难题；所有实体 id 与事件顺序有唯一来源 | 房间有唯一 `authorityId`；服务端只维护房间/账号/权限并按角色转发；Follower 的写操作转成 intent；席位继承要明确“新权威如何接管世界与时钟” | `docs/ARCHITECTURE.md:23-32,133-157`；`GameServer.cs:327-349`；`RoomManager.cs:147-181` | 自研可把权威放在 Host 或专用服务器；需设计世界持久化与接管握手（本项目缺） |
| **命令/意向 vs 权威事件分离** | 防止多个客户端各自修改世界导致分叉；冲突由单写者全序化 | 输入只发 Command/Intent；权威执行后发 Event（带实体 id、tick/序号、epoch）；播放端只应用 Event | `MirrorManager.cs:313-353,951-954`；`WbmpApi.cs:28-37` | 低：自研输入层本来就可统一走命令总线 |
| **三层同步：离散事件 + 周期差分 + 周期性对账** | 仅事件会漏掉原地修改的值；仅全量太贵 | 离散变化走事件；无钩子的连续值用 100ms/500ms/1s 分档差分；30s 清基线 + roster 对账/补发 | `MirrorManager.cs:2240-2245,2453-2469,2540-2585,2335-2450` | 中：需要统一快照/差异读写与版本字段 |
| **实体 id 权威分配 + 位置/速度状态变更走 owner 补丁** | 避免本地 id 冲突与跨端引用失效 | 权威分配全局 id；客户端只读；升权威时校正本地 id 分配器；引用只存 id 不存跨端指针 | `MirrorManager.cs:1994-2017,2121-2154`；`docs/ARCHITECTURE.md:104-107` | 低：自研从一开始用全局 id/句柄即可 |
| **快照切换标记 + 快照期间实时消息缓冲重放** | 入房/重同步/换世界时，快照加载期间的实时事件不能丢也不能被旧状态覆盖 | 权威端序列化后先在可靠流发 `SnapshotMark{transferId,epoch}`；客户端缓存其后事件；加载完按序重放；新 transferId 覆盖旧传输；超时重试 | `MirrorManager.cs:812-830,878-910,2668-2693,2762-2801` | 中：需要两套传输通道或分块流控与异步加载状态机 |
| **世界代际 Epoch 门控** | 防止旧世界/旧传输的延迟消息污染新世界 | 每个同步包带 epoch（建议 int/ulong 而非 byte）；客户端仅接受当前 epoch；换世界即递增并清基线；权威继承时保持 epoch 单调（见避坑） | `Packets.cs:267-279`；`MirrorManager.cs:163-174,930-937,2806-2827` | 低：协议预留字段即可 |
| **分块快照走独立通道/独立流控** | 大世界快照不能阻塞实时同步 | 48KB 块、进度/总大小、每帧限块数、`TotalBytes <= chunkCount` 校验、避免单包过大 | `NetProtocol.cs:25-35`；`Packets.cs:336-355`；`MirrorManager.cs:2725-2751` | 低：若自研用 TCP/WebRTC DataChannel，仍应快照与实时分优先级/分流 |

### Should

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **客户端被动表现层：抑制权威逻辑，保留插值渲染** | 让观感流畅且省 CPU；只同步可见表现状态 | 明确“模拟层/表现层”分界；关闭本地 AI 决策、伤害、建造、随机生成；本地只跑移动插值/动画/粒子 | `GameHooks.cs:680-702,768-774,786-861` | 自研若有清晰 ECS 系统分组，成本低；需保证表现层不反向改状态 |
| **按变化检测分档 + 字段级 Patch** | 每秒全量 actor JSON 会打满带宽并让客户端落后 | 每字段/分组记录上次发送值；仅发送变更字段；缺省字段合并时用 Replace 语义；定期滚动全量防漂移 | `MirrorManager.cs:2310-2407`；§9.1 Patch 陷阱 | 中：需设计显式 delta 编码而非直接 JSON 合并（更建议字段 id + 值） |
| **自愈：挂起重试 + 定期重链 + 30s 名单对账** | 消息可能先于目标到达；漏发/失败会累积漂移 | 待目标消息短时重试（5–30s）；每秒按权威数据重链引用；30s 发存活 id 名单，客户端删除多余、请求缺失 | `MirrorManager.cs:1223-1239,1405-1505,2453-2517` | 低到中：自研对象创建可保证同 tick 拓扑顺序，减少此类需求 |
| **服务端单线程状态 + 重活后台队列** | 房间状态无需锁；PBKDF2/DB 等阻塞操作不拖慢实时消息 | 网络 poll 单线程独占房间状态；鉴权/IO 单 worker；结果经 concurrent queue 回主线程；管理面调用也回投 | `GameServer.cs:16-23,36-38,74-82,222-232`；`GameServer.Admin.cs:58-71` | 低：适用于小型中继；房间多时需分片/actor 模型 |
| **令牌与重连恢复** | 移动/掉线场景需要自动回房；同账号重复登录要避免互踢死循环 | 每端点保存随机令牌，服务端只存哈希；重连成功自动 token 登录并 rejoin；被顶号时抑制自动登录 | `NetClient.cs:155-177,274-287,359-377`；`AuthService.cs:124-133` | 低 |
| **权限分层 + 服务端集中校验** | 防越权踢人/改房；减少客户端信任面 | 角色 King>Admin>Player；服务端检查“Admin 不能动 Admin/King，只有 King 能 promote/demote/kick Admin”；拒绝时给可显示错误 | `RoomManager.cs:184-229` | 低 |
| **插件/模组通道：命名空间 + 角色路由** | 支持第三方玩法状态同步而不让主程序理解载荷 | 提供 `RegisterChannel/Send`；Follower 发只到权威，权威发到全员；提供 `IsAuthority`/`ApplyingRemote`；对 handler 异常隔离 | `WbmpApi.cs:69-122`；`MirrorManager.cs:1039-1047` | 低：自研 Mod API 可定义更强 schema/权限 |

### Nice

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **共享码 + 公共/不公开房 + 永久大厅** | 低摩擦组队；4 位码对朋友足够，房间列表负责发现 | 4 位非全数字码避开大厅编号；SHA-256 房密；列表按大厅优先/人数排序 | `RoomManager.cs:43-51,69-77,240-250`；`ShareableId.cs` | 低；公网需加码碰撞/暴力尝试限流 |
| **专用“重同步请求”限流** | 快照昂贵，避免 Follower 刷请求拖垮 King | 每会话冷却（本项目 8s）；服务端把请求转成给 King 的 `SnapshotRequest` | `GameServer.cs:458-474` | 低 |
| **每端点持久化令牌与可切换服务器地址** | 自托管/私服友好 | 令牌键含 host:port；地址存本地配置；构建期默认地址注入 | `NetClient.cs:155-165`；`ServerConfig.cs:26-36`；`EndpointConfig.cs` | 低 |
| **双开调试桥与指标端点** | 联机同步问题难靠肉眼复现；需要可编程驱动与对比 | Debug-only HTTP 控制桥（主线程队列）+ `/actors /meta /traffic` 对比；启动自动分配端口 | `DevRestServer.cs:20-29,40-58`；`DevAutoLogin.cs:14-22`；`Extending-the-Mod.md:94-116` | 中：需在自研客户端/模拟器预留调试 RPC |
| **按 Kind 统计带宽/消息数** | 定位同步热点 | `TxBytesByKind/TxCountByKind` 数组；`/traffic` 暴露 | `MirrorManager.cs:2837-2845` | 低 |

### 不建议直接照抄

- 重 HashCode 指纹：`string.GetHashCode()` 可能碰撞且进程/运行时不保证稳定；自研应使用长度有限、稳定的 FNV/xxHash 或直接比较序列化字节。
- 用 `byte` 做 epoch：本项目 1–255 循环且继承时未迁移（见 §12），自研至少 `int` 并持久化。
- 把 `PrepareForSave()+JSON` 放在每 500ms 的主线程 sweep：对象多时会浪费 CPU；自研应有脏字段版本号/脏标记。
- 服务端不做世界存档：房间清空即丢档，不适合自研正式产品；可作为“主机持有世界”的 v0 原型。

### 本章关键发现（锚点）

1. **必须迁移的是“单写者权威 + 意向/事件分离 + 快照切换标记 + epoch 门控 + 分块独立通道”这组骨架**，它直接决定联机是否可维护（`docs/ARCHITECTURE.md:133-157`；`MirrorManager.cs:812-830,2668-2693`）。
2. **应该迁移的是“变更检测分档 + 字段差分 + 自愈对账”**，它们把“最终一致”变成可度量的工程（`MirrorManager.cs:2240-2245,2310-2407,2453-2517`）。
3. **注意最高代价点**：权威主机离线/离开时缺少服务端世界接管与持久化，且按需快照是全量世界重载，[归纳] 不适合 24×7 公共房间；自研应把“世界状态”放在可持久化的权威端（服务器或可迁移主机存档）。
## 12. 避坑、失败教训与未竟之处

### 12.1 代码里明确记录的失败与修复（证据化）

1. **周期性全量快照被禁用**：注释直言“Periodic full resync is DISABLED (0): each snapshot is a full world reload, which is far too disruptive to run on a timer”，因此 `PeriodicSnapshotSeconds = 0f`，世界只在入房/手动 Resync/换世界时发送（`src/Client/Mirror/MirrorManager.cs:155-159`）。教训：快照不是“更保险的高频同步”，而是破坏性的整世界重载。
2. **每秒全量 Actor JSON 造成带宽饱和与永久掉队**：注释记录数百单位世界每秒数 MB，Follower 落后数分钟；修复为每 1 秒最多 `ResyncBatchSize=60` 个 actor 轮转、字段级 Patch、每 actor 全量刷新周期 `max(30s, units/10)`（`MirrorManager.cs:2310-2320,2359-2407,2429-2448`）。
3. **Json.NET 合并补丁会重置缺失字段/追加列表**：游戏 `JsonHelper.read_settings` 的 `DefaultValueHandling.IgnoreAndPopulate` 与默认 `ObjectCreationHandling` 导致 health 被重置 100、saved_traits 翻倍；`PatchSettings` 改为 `Replace + Include`（`MirrorManager.cs:1871-1893`）。
4. **LiteNetLib 包处理器复用同一请求实例**：服务端在开线程处理登录前必须先拷贝 `req.Username/Password`（`GameServer.cs:188-209`）；客户端缓存 `MirrorMessage` 必须新对象复制（`MirrorManager.cs:915-920`）。不拷贝会取到“最后一条包”的数据。
5. **同步 3D 基因导致世界被清空**：注释记录调用 `sub.save()` 填充 `saved_chromosome_data` 会“destabilized the follower (snapshot reload + duplicate key → world wiped)”，已回退；`sapient` 计数一致性仍标记 TODO，只能强制 `SubSapient` 标志（`MirrorManager.cs:413-418,1099-1107`）。
6. **Follower 晋升后 id 计数器未推进导致世界冻结**：Follower 创建对象用 King 的 id，本地 `map_stats.id_*` 不增长；晋升为 Owner 后首个新建筑/单位 id 撞车，`addBuilding` 半途失败留下无 asset 建筑，城市每 tick 抛异常冻结。修复为 `CheckLeftFollower` 里 `RaiseIdCounters/PurgeStaleZoneBuildings/ResetActorAi/PurgeDestroyQueue/PurgeStaleSet/ClearVisualProjectiles/ClearDanglingLinks` 一整套自愈（`MirrorManager.cs:1994-2017,2022-2154`）。
7. **Follower 本地 AI/伤害/地形/火/掉落物爆炸会分叉**：`b6_updateAI`、`die`、`getHit`、`terraformTile`、`addFire`、`Drop.land`、`addBuilding`、`updateStats` 全部被 Prefix 切断；注释举出 Follower 被动模拟仍会溺水/饿死本地单位，导致“King 的 Roin 7 人 vs Follower 2 人”（`GameHooks.cs:76-95,618-625,687-702,897-909`；`MirrorManager.cs:1171-1175`）。教训：只要 Follower 还跑任何模拟子集，就必须逐入口切断“写世界”的路径，而不是只关 AI。
8. **逐 tile `moveTo` 回放让单位走一步停一步**：改为把目标 tile 追加到 `current_path` 并 `updatePathMovement()`，使 `isUsingPath()` 持续为真（`MirrorManager.cs:1144-1159`）。
9. **建筑删除只调 removeObject 会留下 zone/tile 引用**：Follower 上残留建筑让晋升后城市每 tick 抛异常；修复为 `DetachBuilding`（`clearTiles` + `zone.removeBuildingMain`）+ `BuildingManager.destroyObject`，并用 `PurgeStaleZoneBuildings` 清理历史脏数据（`MirrorManager.cs:1541-1549,2022-2061`）。
10. **状态到期未镜像会在晋升时一次性爆发**：只在 `finishStatusEffect` 钩不住自然到期，Follower 上怀孕状态卡住，晋升后数百婴儿同时出生；改为在 `StatusManager.removeObject` 镜像移除（`GameHooks.cs:131-138`；`MirrorManager.cs:2695-2723`）。
11. **插件消息自动中继的权限语义 bug**：早期把 Follower 的原始请求自动转发给所有人并标记成像是 Owner 发出的；现在 `MirrorKind.Plugin` 不自动中继，只交给插件处理器，由插件在 King 侧校验后 `Send` 权威结果（`MirrorManager.cs:1039-1047`；`WbmpApi.cs:89-101`）。
12. **玩家文本可注入 Unity 富文本**：`SafeText.Clean` 去掉 `<`、`>` 与控制字符并截断，避免 500px/隐形文本进他人房间列表（`SafeText.cs:5-24`）。

### 12.2 设计层面的未竟之处与风险

| 风险/未竟项 | 证据 | 影响与触发条件 | 自研建议 |
|---|---|---|---|
| **权威房间主切换后 epoch 可能不一致** `[推断]` | Follower 的 `_appliedEpoch` 来自快照 epoch；`CurrentEpoch` 在非 King 时返回 `_appliedEpoch`，成为 King 后切换为 `_epoch`，而 `_epoch` 只在 `PumpWorldChange` 中自增过（`MirrorManager.cs:169-171,2806-2827`）。晋升时未把 `_epoch` 设为 `_appliedEpoch` | 若原 King 曾换过世界（epoch≥2），新 King 晋升后仍从 1 发消息，其它 Follower 仍停在高 epoch，会全部被 epoch 门控丢弃；[推断] 只有首次世界（epoch=1）时正常 | 新权威接管时从快照/房间元数据继承 epoch，或改用单调 int/ulong；晋升广播前先做一次全量快照对齐 |
| **世界不持久化，房间为空即删** | `RoomManager.LeaveRoom` 对非永久空房 `_rooms.Remove`；服务器只持久账号/会话/封禁（`RoomManager.cs:159-167`；`IPlayerStore.cs`） | King 掉线/退出后新 King 只有其本地镜像世界；最后一人离开世界丢失；服务器崩溃全丢 | 若做正式服务，权威端需定期存档/世界状态落盘或托管世界实例 |
| **无服务端反作弊/合法性校验** | 服务端 `OnMirror` 不解析 Payload，只查是否在房间与是否 King；任何客户端都可发任意 `MirrorMessage`（`GameServer.cs:327-349`） | 恶意 King 可发任意状态；恶意 Follower 可向 King 发畸形 GodPower/Plugin；[推断] King 端 `ApplyX` 仅做 null/空值保护但无权限/频率校验 | 自研服务器至少校验命令权限、频率、实体存在与数值范围 |
| **全量快照的卡顿与内存峰值** | King 侧 `WorldSync.Save()` 在主线程同步 zip；Follower `_rxSnapshot = new byte[TotalBytes]` 一次性分配并 `WorldSync.Load` 整世界重载（`MirrorManager.cs:2668-2693,2762-2800`；`WorldSync.cs:13-40`） | 大世界入房/换世界/手动 Resync 时双方卡顿；`TotalBytes` 过大可能内存峰值；120 秒加载超时（`MirrorManager.cs:830,849-856`） | 增量快照/分片加载/压缩与传输后台化；快照期间保留可操作 UI |
| **42 处的 `MirrorKind` 与未知版本** | `ConnectKey` 仅字符串握手，不协商字段版本；追加 Kind 可兼容旧端（服务端不懂转发），但旧客户端收到新 Kind 在 `switch` 无 case 静默忽略；新增字段/改语义需全量升级（`NetProtocol.cs:15-20`；`MirrorManager.cs:939-1052`） | 新旧混跑时可能静默漏同步而非报错 | 协议加 `Version`/能力位，或服务端拒绝旧版本（`ConnectKey` 已能做粗粒度拒绝） |
| **文档与代码漂移** | `docs/ARCHITECTURE.md:10-13` 写 net8/Mongo；`docs/EVENTS.md:29-85` 大量 `[planned]` 的 die/fire/building/plots 等实际已在 `GameHooks.cs` 实现；README 默认端口 40441 与 csproj 默认官方地址 `:50001` 不同（`README.md:86-87`；`WorldboxMP.Client.csproj:152`） | 新读者会低估完成度或接错默认端口 | 以代码与 `ConnectKey` 为准；文档只作接入线索 |
| **登录无限流/无锁定** | 文档自述“deliberately no login lockouts or rate limits; moderate with bans”（`Hosting-a-Server.md:59-62`；`AdminHost.cs:33`） | 公网暴露时易被口令爆破；管理面板同样无限流 | 公网自研至少加 IP/账号速率限制与失败退避 |
| **客户端 Windows/.NET Framework + NML + 游戏版本耦合** | 客户端 `net48`、引用 `Assembly-CSharp-Publicized.dll` 与 NML，全部依赖游戏内部方法名/字段名（`WorldboxMP.Client.csproj:4,40-49`；`MirrorManager.cs:96-125`） | 游戏更新重命名/改签名就会导致 hook MISS/反射 null；[推断] 需逐版本适配 | 自研自有引擎/模拟层，无此问题；若做 Mod 则把反射访问集中封装并有启动自检（本项目 `hook MISS` 日志即自检） |
| **无自动化测试工程** | 仓库无 test 项目/测试框架；验证靠 Debug 双开 + `/actors` 对比（`Extending-the-Mod.md:94-116`；`CONTRIBUTING.md:32-42`） | 回归靠人工/脚本外置，容易出现漏测新同步项 | 自研建立确定性回放/双端状态快照断言测试 |

### 12.3 “不要照抄”清单

- **不要把周期性全量快照当兜底**：重载破坏性大且昂贵（`MirrorManager.cs:155-159`）。
- **不要在 Follower 上“只关 AI、不关写入口”**：本项目用十几个 Prefix 才止住分叉（`GameHooks.cs:618-702,897-909`）。
- **不要用 JSON 序列化+`JObject.DeepEquals` 做每 actor 每 30 秒全量基线**：数据量大时 CPU 与 GC 双高；自研应用紧凑 delta 编码 + 版本号。
- **不要把房间/世界状态放服务端内存却不持久化**（除非明确是临时房且接受丢档）。
- **不要用 `string.GetHashCode()` 做跨端稳定哈希**：.NET 字符串哈希不保证跨运行时/进程稳定，只适合本进程“上次发送指纹”。
- **不要让插件通道自动转发原始 Follower 消息**（见 §12.1 第 11 条）。
- **不要依赖“游戏内坐标/名字随意显示”**：必须做文本清洗（`SafeText.cs:5-24`）。

### 12.4 本章关键发现（锚点）

1. **所有大坑都来自“Follower 仍运行部分游戏模拟”与“快照是重载而非增量”**，代码通过 Prefix 拦截、被动模拟子集、按需快照与分档差分逐项止损（`GameHooks.cs:786-861`；`MirrorManager.cs:155-159,2310-2320`）。
2. **晋升自愈是第二高发坑群**：id 计数器、AI 状态、建筑 zone 残留、销毁队列、弹道、悬空链接都要清（`MirrorManager.cs:1994-2017`；提交标题也点明“make a promoted follower's world run cleanly”，`547be84`）。
3. **协议/服务端简单带来信任代价**：无载荷校验、无版本细粒度协商、无世界持久化、无限流（`GameServer.cs:327-349`；`Hosting-a-Server.md:59-62`）。

## 13. 关键源码导读路径

> 20 条：`path:line — 看点（符号）`，行号对应本次快照。

1. `docs/ARCHITECTURE.md:23-32` — 顶层拓扑与“Server 不模拟、King 模拟、Follower 显示”的权威主机决定。
2. `src/Shared/Protocol/NetProtocol.cs:15-35` — `ConnectKey="WBMP/4"`、端口、双通道与 48KB 快照块常量。
3. `src/Shared/Protocol/Enums.cs:31-183` — `MirrorKind` 0–37 的完整同步域与每条语义注释。
4. `src/Shared/Protocol/Packets.cs:267-279` — `MirrorMessage` 通用信封（Kind/Sender/Epoch/Payload）。
5. `src/Shared/Protocol/MirrorCodec.cs:15-51` — `SpawnMsg`、`ActorStateMsg`、`PollKind` 等载荷结构。
6. `src/Server/Program.cs:36-123` — 服务器启动、存储选择、游戏/REST/管理员三者启动与 15ms 轮询循环。
7. `src/Server/Net/GameServer.cs:74-82` — `PollEvents` 把鉴权完成回调排回主线程。
8. `src/Server/Net/GameServer.cs:327-349` — `OnMirror` King 路由（King→全员，Follower→仅 King）。
9. `src/Server/Net/GameServer.cs:435-474` — `OnSnapshotChunk` 中继与 `OnResyncRequest` 8 秒限流。
10. `src/Server/Rooms/RoomManager.cs:147-181` — `LeaveRoom` 房主继承（Admin 优先→最早成员）与空房销毁。
11. `src/Client/NetPump.cs:24-52` — 客户端每帧网络 Poll、`MirrorManager.Pump`、5 秒自动重连。
12. `src/Client/Net/NetClient.cs:170-177,274-287,359-377` — 令牌恢复、断线记录原房与自动 rejoin、被顶号抑制。
13. `src/Client/Mirror/GameHooks.cs:609-702` — Follower 写入口 Prefix：`Terraform/Fire/SuppressAi/Die/GetHit`。
14. `src/Client/Mirror/GameHooks.cs:786-861` — `PassiveSim_Prefix` 被动模拟子集的精确调用顺序。
15. `src/Client/Mirror/MirrorManager.cs:578-632` — `BuildObjectRegistry` 12 类结构对象与 `prepareForSave/save/loadObject/loadCity` 映射。
16. `src/Client/Mirror/MirrorManager.cs:878-910` — 快照 Mark 缓冲与 `ReplayPostSnapshot`。
17. `src/Client/Mirror/MirrorManager.cs:1131-1165` — `ApplyMoveBatch` 喂 `current_path` 的连续移动方案。
18. `src/Client/Mirror/MirrorManager.cs:1871-1974` — `PatchSettings` 陷阱与 `ApplyActorResync` 全量/补丁恢复。
19. `src/Client/Mirror/MirrorManager.cs:1994-2017,2121-2154` — 离开 Follower 角色的自愈与 `RaiseIdCounters`。
20. `src/Client/Mirror/MirrorManager.cs:2657-2801` — 分块快照发送/接收、Mark、`SnapshotLoadTimeout`、重组校验。
21. `src/Client/Mirror/MirrorManager.cs:2248-2585` — 100ms/500ms/1s 轮询与 `SendVitals/TryBuildActorState/SendActorResync/SendLongPoll`。
22. `src/Client/Mirror/RemoteMagnet.cs:92-158` — King 侧远端磁铁会话的拾取/收拢/静默放下。
23. `src/Client/Api/WbmpApi.cs:23-122` — 第三方 Mod 的权威/通道 SDK。
24. `src/Server/Auth/AuthService.cs:104-150` — 会话令牌、PBKDF2 与固定时间比较。
25. `docs/wiki/Extending-the-Mod.md:72-116` — 新增同步项配方、三层同步概览与双开调试端点。

## 14. 局限与未验证项

### 14.1 材料与验证边界

- **没有 WorldBox 游戏本体程序集/源码**：`docs/ARCHITECTURE.md` 与 `docs/EVENTS.md` 声称“通过反编译真实 `Assembly-CSharp.dll` 验证”，但本仓库只有客户端 mod 源码与引用路径（`WorldboxMP.Client.csproj:47-49`），所有“游戏内部方法存在/签名/行为”无法独立复验，只能当作[自述]。
- **没有构建/运行环境**：本次严格遵守只读，不运行 dotnet build/server/client，不联网下载；因此性能数字、实际协议互操作性、真实网络延迟表现、Unity 版本兼容性均未实证。代码注释提到的历史故障（MB/s、落后数分钟、世界清空等）是作者自述，不是本次测量。
- **单提交快照**：无法从 git 历史核验文档所述演变（WBMP/2→4、旧 `EntityState`、旧全量 JSON 等）；只能从当前代码注释与协议残余字段（`MirrorKind.GoTo=22`、`EntityState=3`）旁证。
- **官方默认服务器地址**来自 csproj 默认属性 `http://65.75.203.165:50001`（`WorldboxMP.Client.csproj:152`）；未验证该地址当前可达或归属，README 另称 40441（`README.md:86-87`）。
- **Mongo 存储实现**只按接口/类名确认存在（`MongoPlayerStore.cs` 128 行），本次未逐行精读；行为以 `IPlayerStore` 契约为准。
- **Dev 工具链**：`DevRestServer.cs`（约 57KB）、`TestBridge.cs`、`UiKit.cs`、`IconFactory.cs`、`Model3D.cs`、`MongoPlayerStore.cs`、第三方 GLTFUtility、`admin-ui` 全量 JS/CSS 未逐行精读；只核对了入口、职责与关键端点。`admin-ui` 与 `src/Server/Admin/wwwroot` 为构建复制关系（文件大小一致：`app.js` 24,751B、`index.html` 5,904B），未在仓库脚本中完整追踪复制命令（`admin-ui/build.sh` 仅 568B，未精读）。
- **安装器**：`GameLocator.cs`、WPF 窗口代码未精读；`ModInstaller.cs` 全文已读，但未验证 GitHub Release 资产命名在当前发布中是否匹配。

### 14.2 未验证项/待核验清单

1. **房主继承后的 epoch 行为**：§12.2 已标[推断]；需实际双开验证“原 King 换世界后离开→晋升 Follower 广播是否被其它 Follower 全部丢弃”。相关代码：`MirrorManager.cs:169-171,2806-2827`、`RoomManager.cs:170-178`。
2. **Follower 晋升后的状态同步完整性**：提交信息与 `CheckLeftFollower` 表明已专门修复，但晋升瞬间的 epoch/基线/快照是否需要额外对齐，代码未显式处理（`MirrorManager.cs:2156-2159,2004-2017`）。
3. **`EntityState` 残留**：服务端仍对 `Kind=3` 用 `Sequenced`，但客户端 `OnMirror` 无 case；是否有外部旧客户端仍发送它无法确认（`GameServer.cs:338-339`；`MirrorManager.cs:939-1052`）。
4. **`WorldAge`/`ApplyPoll` 的 age 同步**：`PollKind.Age` 分支仍保留但 `SendLongPoll` 只发 `Overgrowth`；[推断] 为历史兼容分支（`MirrorManager.cs:1843-1854,2553-2558`）。
5. **水生/岩浆的独立同步**：`docs/EVENTS.md:66-67` 的 `MapAction.addLava/removeLava` 在当前 `MirrorKind` 无独立类型；是否仅靠地形/快照间接一致未验证。
6. **Windows 客户端之外的运行条件**：README/CONTRIBUTING 只描述 Windows + Steam WorldBox；服务器可 Linux systemd（`deploy/worldbox-multiplayer.service`），客户端无跨平台说明。
7. **真实带宽/规模上限**：`SnapshotChunkSize=48KB`、`ResyncBatchSize=60`、30s 刷新等是作者经验值；未测 1000+ 单位、多个 Follower、弱网丢包重传下的表现。
8. **安全面**：服务端不校验镜像载荷（`GameServer.cs:327-349`），房间码/登录无限流（`Hosting-a-Server.md:59-62`）；是否可被恶意客户端利用未做渗透验证。

### 14.3 本章关键发现（锚点）

1. **最大不确定性在“闭源游戏内部契约”**：所有反射方法/字段名与存档 API 依赖游戏版本，仓库只提供钩子表与断言日志（`GameHooks.cs:386-388`；`docs/ARCHITECTURE.md:86-123`）。
2. **文档与代码漂移已在多处确认**，阅读时必须优先信代码：net8/Mongo→net10/SQLite，`EVENTS.md` 的 `[planned]` 大量已实现，默认端口与官方地址不一致（§12.2）。
3. **真正未被代码覆盖的工程边界**：世界持久化、权威迁移协议、反作弊、登录限流、自动化测试（§12.2 表）。

## 15. 架构自测：十个必须能回答的问题

### (1) 入口到第一帧模拟的完整调用链？

服务端：`Program.Main → Run`（`Program.cs:13-36`）加载 `ServerSettings`、初始化数据库、`new GameServer(db, port, rooms).Start()` 绑定 UDP 并启动 `wbmp-auth` 线程、`AdminHost/ApiHost` 启动、进入 `while { server.PollEvents(); Thread.Sleep(15); }`（`Program.cs:94-119`）。
客户端：NML 调 `ModMain.OnModLoad → LibResolver.Install → Load()`（`ModMain.cs:17-63`）→ `new NetClient()`（连 `OnMirror` 等事件）→ `MirrorManager.Init(harmony)` 缓存反射并 `GameHooks.Apply(harmony)` → `net.Connect(ServerConfig.Host, Port)`（`ModMain.cs:46-57`；`MirrorManager.cs:209-265`）。每帧：`NetPump.Update → net.Poll() → MirrorManager.Pump(unscaledDeltaTime)`（`NetPump.cs:24-31`）。真正的第一帧游戏模拟由 WorldBox 自身的 `MapBox.updateSimulation` 驱动；King 上该函数原样执行，Follower 上被 `PassiveSim_Prefix` 替换为被动子集（`GameHooks.cs:786-861`）。同步层不在“第一帧模拟”内部，而是在模拟前后通过 Harmony 钩子观察与回放。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

WorldBox 游戏内 tick 顺序不在仓库中；同步层可验证的顺序是：

- **King 一帧**：游戏模拟内发生状态变更 → Harmony 后置钩子即时入队（`OnKingObject/MarkDirty/OnKingMove/OnKingSpawned` 等，`GameHooks.cs:490-616`）→ `NetPump.Update` 中 `Poll()` 收远端意向（Follower 的 `GodPower/Plugin/MagnetDrag` 等）→ `MirrorManager.Pump(dt)`：
  1. `CheckLeftFollower`（晋升自愈）；
  2. `PumpWorldChange`（换世界 settle）→ `PumpSnapshotTransfers`（提交 2 块）→ `RemoteMagnet.Update`；
  3. 暂停/速度变化检测发 `SimControl`；
  4. `FlushPendingSpawns`（上一帧创建者，先 `prepareForSave` 再发全量 Spawn）→ `FlushFreshActors`（刚 spawn 的补丁记录）→ `FlushDirtyObjects`（结构对象）→ `TickFullRefresh`（30s）；
  5. 发本帧 `Move` 批、`Slash` 批；
  6. 4s 时间、可选快照定时；
  7. 100ms `SendAnimPoll` / 500ms `SendLongPoll`（含 2s/5s 结构扫描、WorldAge）/ 1s `SendVitals + SendActorResync`（`MirrorManager.cs:2156-2246`）。
- **Follower 一帧**：`Poll()` 收 King 广播 → `OnMirror` 先做 `SnapshotMark` 处理、缓冲判断、epoch 门控 → 分派 `ApplyX`（`MirrorManager.cs:912-1052`）；若 `_snapshotLoading` 则 `Pump` 只跑 `PumpSnapshotLoad/RetryPendingStatuses/RelinkActorsFromData` 并提前 return（`MirrorManager.cs:2159-2177`）；被动模拟在游戏 `MapBox.updateSimulation` 时运行视觉/移动子集（`GameHooks.cs:786-861`）。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **世界数据/资产**（元素、物种、建筑、物品的静态定义）：本项目不定义任何游戏资产表，全部由 WorldBox 自身资产库（`AssetManager`）持有；同步只传资产 id（`TileId/TopId/ActorJson.asset_id/…`，`MirrorCodec.cs:9-23,91-99`）。[归纳] 自研若新增数据驱动内容，应仿照“内容 id + 权威端序列化 Data”而不是传对象。
- **新增同步事件**：改 `src/Shared/Protocol/Enums.cs` 追加 `MirrorKind`（不重编号）→ `MirrorCodec.cs` 加结构体与 `Write/Read` → `src/Client/Mirror/GameHooks.cs` 加 Harmony 钩子转发 → `MirrorManager.cs` 加 `OnKingX` 与 `OnMirror` case + `ApplyX`（用 `_applyingX` 防回环）→ 不兼容时升级 `NetProtocol.ConnectKey`（`Extending-the-Mod.md:72-80`）。
- **新增宏观系统对象**：在 `MirrorManager.BuildObjectRegistry()` 调 `Reg(kind, ObjType, DataType, managerFactory)`，避开已占用 Kind（1–9、10、20–22）；在 `GameHooks.Apply` 加 `PatchCreate/PatchRemove/PatchMember`；Follower 自动走 `ApplyObject/ApplyObjectRemove/ApplyMember`（`MirrorManager.cs:578-632`；`GameHooks.cs:144-208`）。
- **新增游戏内资产本身**：不属于本仓库范围，只能在 WorldBox 侧加；同步层通过发送 `ActorData/SubspeciesData/BuildingData/ItemData` 的 JSON 自动带过去（`MirrorManager.cs:390-431,647-658,695-743`）。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

WorldBox 的 AI/任务系统（`Actor.ai`: `AiSystemActor`、`BehaviourActionActor`、`BehaviourTaskActor`）在本仓库只被同步层读写，不实现决策算法。可验证链路：

- **King 侧**：游戏 AI 原样运行；`Actor.moveTo(tile)` 被 hook → `OnKingMove` 收集 `MoveMsg`（`GameHooks.cs:102-104,505-508`）；任务切换由 `SendAnimPoll` 每 100ms 读 `ai.task.id` 与 `force_animation(_id)` 差分发 `AnimMsg`（`MirrorManager.cs:2261-2308`）；`Actor.spawnSlash` 发攻击/交互摆臂；`Actor.getHit`/`die` 发血量与死亡；`BabyMaker` 生育经 `createBabyActorFromData` 钩子发 Spawn（`GameHooks.cs:63-65`）。
- **Follower 侧**：`b6_updateAI` 被 Prefix 返回 false，无本地感知/决策；移动靠 `ApplyMoveBatch` 把 King 的逐格路径喂进 `current_path` 由游戏 `updatePathMovement` 完成（`MirrorManager.cs:1131-1165`）；手工具/动画由 `ApplyAnimBatch` 写入 `ai.task` 与合成 `BehaviourActionActor`，跳跃只设 `timer_jump_animation`（`MirrorManager.cs:1678-1747`）；攻击弧由 `ApplySlashBatch` 重放（`MirrorManager.cs:1751-1774`）；弹道由 `ApplyProjectile` 重生成视觉飞行（`MirrorManager.cs:1634-1656`）。
- **完成判定**：由 King 的模拟决定死亡/销毁/结构删除，分别经 `DeathMsg`、`ObjectRemove(ActorRemoveKind)`、结构 `ObjectRemove` 同步（`MirrorManager.cs:440-459,1508-1557`）。

### (5) 实体如何存储、索引、查找、销毁？

- 实体实际存储在 WorldBox 的 `ActorManager` 字典（`World.world.units.get(long)`）等 Manager 中，本仓库不另建实体存储；同步层只有 `_kingToLocal: Dictionary<long, Actor>` 作为 King id → 本地 Actor 的快速映射（`MirrorManager.cs:38,1987-1991`）。
- `ActorData` 是实体存档级数据 DTO（含 id、asset、坐标、subspecies、traits、equipment、cityID 等），King 通过 `prepareForSave()` 填充后 JSON 序列化；Follower `JsonConvert.DeserializeObject<ActorData>` 后 `World.world.units.loadObject(actorData)` 创建同 id Actor（`MirrorManager.cs:392-431,1087-1129`）。
- 查找：`Resolve(kingId)` → `_kingToLocal` 命中或 `units.get(id)`；结构对象通过 `Manager.get(id)`（`MirrorManager.cs:1291-1296,1987-1991`）。
- 销毁：King 侧实际 `ActorManager.destroyObject` 被 hook 发 `ObjectRemove(Kind=10)`；Follower 侧调 `scheduleDestroyOnPlay` 入延迟销毁队列，由被动模拟 `checkObjectsToDestroy` 清理，并从 `_kingToLocal` 移除（`MirrorManager.cs:1508-1529`；`GameHooks.cs:121-126,638-641`）。结构对象通过各 Manager `removeObject` 或 `BuildingManager.destroyObject`（`MirrorManager.cs:1531-1555`）。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

寻路与空间索引的实现不在仓库中（属于闭源游戏）。本仓库可验证部分：

- King 不计算也不下发完整路径，只下发 `moveTo` 提交的逐格目标（每帧批 `MoveMsg`），Follower 把目标追加进 actor 的 `current_path`，由游戏 `updatePathMovement` 沿路径连续走；路径已消耗完时清空/裁剪（`MirrorManager.cs:1144-1159`）。
- 磁铁远端会话用固定半径扫描：`PickupRadius=3` 格，圆形内 `World.world.GetTile(x,y)` 再 `tile.doUnits`；每会话最多 80 单位，`Seen` 集合去重（`RemoteMagnet.cs:25-27,66-89`）。
- 本仓库没有自己的空间哈希/四叉树/寻路缓存；`_kingToLocal`、反射方法缓存、`_animActionCache/_taskCache`、`_checkListsCache` 是仅有的缓存结构（§8.2）。

### (7) 世界如何生成、随机性/种子如何管理？

- 世界生成完全由 King 的 WorldBox 客户端完成（仓库不含生成算法）；生成/读取完成后 King 通过快照把世界导出（`WorldSync.Save`，`WorldSync.cs:13-25`）。
- 没有任何种子字段/种子同步实现；Follower 不生成世界，只加载快照（`MirrorManager.cs:846-876,2762-2801`）。[推断] 因此随机数一致性不是设计目标——所有随机决策只在 King 执行，Follower 只接收结果。
- King 检测换世界：`MapBox.clearWorld` postfix 置 `_worldChangePending`，`PumpWorldChange` 等 `SmoothLoader` 不加载并累计 1 秒稳定后 `_epoch++`、`Reset()`、`ForceSnapshotToAll()`（`MirrorManager.cs:2806-2827`）。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **世界**：快照 = `SaveManager.currentWorldToSavedMap().toZip()` 全量存档（zlib JSON），加载 = `SaveManager.loadMapFromBytes(data)`（`WorldSync.cs:13-40`）。覆盖状态由游戏存档决定；从同步层代码看，存档不包含运行中的状态效果，所以快照后额外 `SendLiveStatuses()` 补发 status（`MirrorManager.cs:2695-2723`）；悬空链接在保存前清理（`ClearDanglingLinks`，`1426-1469`）。
- **一致性**：Follower 收到 `SnapshotChunk` 重组完整字节后进入 `_snapshotLoading`，等 `LocalWorldReady`（`Config.game_loaded && WorldBuiltOnce && !SmoothLoader.isLoading()`）才加载；加载完成把 `_appliedEpoch` 设为快照 epoch，清 `_kingToLocal`，重放缓冲的实时消息（`MirrorManager.cs:832-876,2789-2801,895-910`）。快照期间 King 已 `ResetChangeBaselines()` 让后续 sweep 重发全量状态（`MirrorManager.cs:2678-2680,2530-2538`）。120 秒未加载完成则请求新快照（`MirrorManager.cs:830,849-856`）。
- **版本迁移**：世界存档格式版本迁移由 WorldBox 本体负责，本 Mod 不处理；协议版本靠 `ConnectKey`（WBMP/4）拒绝不匹配客户端（`NetProtocol.cs:15-20`；`GameServer.cs:94-104`）。服务端账号表用 `CREATE TABLE IF NOT EXISTS` 建表，无迁移脚本（`SqlitePlayerStore.cs:29-68`）。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **最大瓶颈候选 1：每 actor 全量 JSON 同步**。作者注释明确记录“serializing EVERY actor to JSON every second saturated the channel on army-heavy worlds (hundreds of units -> megabytes/sec), followers fell minutes behind”（`MirrorManager.cs:2314-2319`）。对策：每 1s 轮转最多 60 个 actor、字段级 JSON Patch（排除 x/y/vitals）、stats 单独哈希、每 actor 全量周期 `max(30s, units/10)`（`MirrorManager.cs:2359-2407,2429-2448`）。
- **瓶颈候选 2：快照整世界重载**。对策：周期快照置 0；仅入房/手动/换世界；分块 48KB + 独立 channel 1 + 每帧 2 块；快照期间缓冲实时消息而非丢弃（`MirrorManager.cs:155-159,2725-2751,878-910`）。
- **其他手段**：signals 体征变更才发、动画差异只发变化者并清理死 id；结构对象哈希跳过未变；异常隔离保证一个子系统抛错不拖垮整帧；服务端无锁单线程 + 鉴权 worker；`TxBytesByKind/TxCountByKind` 与 Dev REST `/traffic` 用于观测（`MirrorManager.cs:2837-2845`；`DevRestServer.cs:257`）。
- **仍存在的瓶颈**：每 500ms 结构 sweep 先 `save()+JSON` 再比哈希（`MirrorManager.cs:710-718,2640-2653`）；快照在主线程同步 zip（`2668-2693`）；Move/Slash/Health 走可靠有序通道（`2840-2845`）。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

- **新上帝权力（走 vanilla `clickedFinal` 路径）**：游戏内定义 `GodPower` 资产后，同步层已自动覆盖——King 的 `OnLocalGodPower` 识别非 inspection/magnet 的权力并发 `GodPowerMsg`，Follower `ApplyGodPower` 调 `clickedFinal(..., pTrack:false)` 回放，且 `actor_asset_id` 生成物跳过回放（改走 SpawnUnit）（`MirrorManager.cs:313-353,1054-1071`；`PLUGINS.md:91-93`）。若权力有随机额外副作用，插件用 `if (!WbmpApi.IsAuthority) return` 并在 King 上 `Send(channel, ...)` 同步结果（`PLUGINS.md:88-97`）。
- **新玩法状态（第三方 Mod 自定义）**：最小侵入是 `WbmpApi.RegisterChannel("<mod>.<what>", handler)` + `Send`；Follower 的调用只到 King，King 校验后广播权威结果；`ApplyingRemote` 用于自家 Harmony 钩子区分回放与本地（`WbmpApi.cs:69-122`；`PLUGINS.md:51-97`）。
- **新同步事件（改本体 Mod）**：按 §15(3) 五步扩展 `MirrorKind/MirrorCodec/GameHooks/OnKingX/ApplyX`；新宏观对象注册 `ObjReg`；不改服务端（`Extending-the-Mod.md:72-92`；`GameServer.cs:327-349`）。
- **不改代码的运营扩展**：房间/大厅/人数/端口/数据库/管理员通过 `ServerSettings` 配置（`ServerSettings.cs:23-50`；`appsettings.json`）；第三方不能绕过服务端 `OnMirror` 路由，因此插件通道天然受 King 权威模型约束。
- **注意风险**：`WbmpApi` 只暴露通道，不校验载荷；若新玩法需要“每个玩家都能操作共享实体”，必须自行把 Follower 请求转成发给 King 的权威申请并处理冲突，不能直接让各端改（`PLUGINS.md:23-36,76-84`）。

### 15.1 自测复盘

- 十个问题中，**(3)(4)(6)(7)** 涉及闭源游戏内部（资产/生成/AI/寻路）无法从本仓库验证的部分已在答案中明确标注边界；其余 **(1)(2)(5)(8)(9)(10)** 均有完整源码锚点支撑。
- 本轮精读覆盖协议、服务端、客户端同步核心、被动模拟钩子、快照、房间/账号、UI 关键入口、安装器与管理面，未精读部分见 `READING_LOG.md` 末尾与 §14。
