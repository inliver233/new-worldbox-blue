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
2. **世界切换用 epoch（1–255）标识代际，Follower 只有加载完带 epoch 的快照后才接受该代际消息**（`MirrorManager.cs:163-174,930-937`；`Enums.cs:271-278`）。
3. **被动模拟与“权威侧变更入口拦截”配套**：Follower 仍跑水/火动画层、掉落物物理、弹道飞行、云/特效与时代视觉效果，但自主 `terraform`/`addFire`/`Drop.land` 爆炸/建筑建造全部被 Prefix 切断（`GameHooks.cs:618-668,844-857,897-909`）。
