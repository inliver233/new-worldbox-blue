# 34-worldbox-multiplayer 逐文件精读台账（READING_LOG）

> 台账规则：`全文` 表示从首行读到末行（或 `Read` 全量覆盖）；`分段` 表示只读关键区段；`检索` 表示用 `grep/rg` 核对符号与行号。行数为 `wc -l` 结果。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `README.md` | 174 | 全文 | 项目总览 | 定位为一世界多上帝；端口 UDP/TCP 40441；SDK 一行 `IsAuthority`；构建/服务器/Mod 分层 | `README.md:30-47,86-93,108-147` |
| `PLUGINS.md` | 102 | 全文 | 第三方 Mod SDK | 一条规则“只有权威改世界”；命名通道 King→Followers / Follower→King；`ApplyingRemote` 防回环 | `PLUGINS.md:23-36,51-97` |
| `CONTRIBUTING.md` | 62 | 全文 | 开发流程 | 双开实例 + `.dev` 文件 + dev bridge 对比 `/actors?deep=1` 与 `/meta` | `CONTRIBUTING.md:15-45` |
| `docs/ARCHITECTURE.md` | 162 | 全文 | 架构设计自述 | 权威主机不服务端模拟；WBMP/4 包表；WorldBox 反射接口清单；镜像 5 步；单线程线程模型 | `docs/ARCHITECTURE.md:23-32,62-84,133-162` |
| `docs/EVENTS.md` | 89 | 全文 | 游戏钩子目录 | 分类列出可用 Harmony 事件，但状态 `[planned]` 大量已过时；后续代码覆盖更全 | `docs/EVENTS.md:28-89` |
| `docs/wiki/Extending-the-Mod.md` | 126 | 全文 | 扩展指南 | 三层同步总结；快照切换/延迟一帧/补丁 JSON 陷阱；新增同步 5 步配方；调试端点表 | `docs/wiki/Extending-the-Mod.md:34-116` |
| `docs/wiki/Hosting-a-Server.md` | 93 | 全文 | 服务端部署 | 配置优先级；SQLite 默认；无登录限流设计；systemd；`MainServerSource` 构建 | `docs/wiki/Hosting-a-Server.md:25-62,83-93` |
| `docs/wiki/Troubleshooting.md` | 31 | 全文 | 故障排查 | 版本不匹配；双协议端口；同账号顶号；Resync 与 30 秒自检；DLL 必须放 `lib/` | `docs/wiki/Troubleshooting.md:8-31` |
| `src/Shared/Protocol/NetProtocol.cs` | 70 | 全文 | 共享协议常量 | `ConnectKey="WBMP/4"`；端口 40441；2 通道；快照 48KB 块；4 位房码；`SignedInElsewhere` 文案 | `NetProtocol.cs:15-50` |
| `src/Shared/Protocol/Enums.cs` | 208 | 全文 | 协议枚举 | `RoomRole`；`MirrorKind` 0–37 全部语义；`MemberKind` 1–8；`KingdomPropKind` 1–3 | `Enums.cs:4-207` |
| `src/Shared/Protocol/Packets.cs` | 356 | 全文 | 包 DTO | `MirrorMessage`（Kind/SenderId4/Epoch/Payload）；`SnapshotChunk`；`SnapshotRequest/ResyncRequest`；`PingProbe/PongReply`；认证/房间/管理员包 | `Packets.cs:267-355` |
| `src/Shared/Protocol/MirrorCodec.cs` | 499 | 全文 | 载荷编解码 | 30+ 载荷结构；`SpawnMsg` 带 ActorJson/SubspeciesJson/SubSapient；`ActorStateMsg` Full/Patch；`PollKind`；批量编解码 | `MirrorCodec.cs:9-99,157-210` |
| `src/Server/Program.cs` | 133 | 全文 | 服务端启动 | 配置加载→DB 选择/Init→AdminHost.Seed→GameServer.Start→AdminHost/ApiHost→15ms 轮询循环 | `Program.cs:36-123` |
| `src/Server/Net/GameServer.cs` | 501 | 全文 | 游戏服务器核心 | 单线程 + auth 队列；握手拒绝版本不符；`DropOldSessions`；`OnMirror` King 路由；快照块中继；Resync 8 秒冷却；日志不记录地址 | `GameServer.cs:16-23,94-108,157-171,327-349,435-474` |
| `src/Server/Net/GameServer.Admin.cs` | 248 | 全文 | 管理面桥接 | `OnMain/OnDb` 跨线程排队；封禁 IP/账号；关闭房间/踢人/公告/强退；管理读写全经主线程/DB 线程 | `GameServer.Admin.cs:58-71,74-228` |
| `src/Server/Rooms/Room.cs` | 161 | 全文 | 房间模型 | 成员字典 + 300 条日志链表；SHA-256 房密；广播只序列化一次；永久大厅标志 | `Room.cs:28-74,121-159` |
| `src/Server/Rooms/RoomManager.cs` | 258 | 全文 | 房间管理 | `RoomSettings`（16 人/200 房）；大厅 `0000` 起；4 位非全数字码；入房/离开继承 Admin 优先；审核规则；列表排序 | `RoomManager.cs:10-52,69-77,116-229,240-250` |
| `src/Server/Rooms/ShareableId.cs` | 26 | 全文 | 房间码 | 36^4 随机码，`RandomNumberGenerator`，碰撞重试 | `ShareableId.cs:14-24` |
| `src/Server/Rooms/SafeText.cs` | 25 | 全文 | 文本清洗 | 去控制字符与 `<`/`>`，长度截断，防 Unity 富文本注入 | `SafeText.cs:5-24` |
| `src/Server/Net/Session.cs` | 37 | 全文 | 会话 | 连接级状态；`LastResyncRequestUtc` 限流；IP 仅运维可见 | `Session.cs:7-36` |
| `src/Server/Net/ApiHost.cs` | 60 | 全文 | REST API | 与游戏同端口 TCP；`/api/v1/version`、`/health`；可选 HTTPS PFX；客户端启动查更新 | `ApiHost.cs:24-57` |
| `src/Server/ServerSettings.cs` | 83 | 全文 | 服务器配置 | 4 层配置源叠加；端口范围校验；DB/Admin/HTTPS 子配置 | `ServerSettings.cs:10-71` |
| `src/Server/appsettings.json` | 51 | 全文 | 默认配置 | 逐键注释：40441、sqlite、3 个大厅、16 人/200 房、管理面板默认关、HTTPS | `appsettings.json:10-51` |
| `src/Server/Auth/AuthService.cs` | 152 | 全文 | 账号安全 | 用户名/口令规则；PBKDF2-SHA256 100k、16B 盐、32B key；令牌 32B 随机且仅存 SHA-256；30 天滑动；固定时间比较 | `AuthService.cs:34-61,104-150` |
| `src/Server/Data/IPlayerStore.cs` | 60 | 全文 | 存储契约 | 账号/会话/管理员/封禁最小接口；`TryInsert` 靠唯一约束保竞态安全 | `IPlayerStore.cs:12-59` |
| `src/Server/Data/PlayerRecord.cs` | 108 | 全文 | 数据记录 | 外部 `Id4` Guid v4 与内部 Mongo `_id` 隔离；`SessionRecord/AdminRecord/BanRecord` | `PlayerRecord.cs:15-108` |
| `src/Server/Data/SqlitePlayerStore.cs` | 258 | 258 行全文 | SQLite 实现 | 4 表 schema + 自动清过期 session；参数化 SQL；`SearchPlayers` 转义 LIKE；单连接因 auth 单线程 | `SqlitePlayerStore.cs:29-68,88-104,145-156` |
| `src/Server/Admin/AdminHost.cs` | 248 | 全文 | 管理后台 | Kestrel 独立端口；安全响应头/CSP；Cookie 会话 12h；写请求 `X-Wbmp:1`；嵌入静态资源；API 与 `OnMain/OnDb` | `AdminHost.cs:29-176,188-196` |
| `src/Server/WorldboxMP.Server.csproj` | 60 | 全文 | 服务端构建 | `net10.0`；LiteNetLib/Mongo/Sqlite/Pastel；Kestrel FrameworkReference；嵌入 admin wwwroot | `WorldboxMP.Server.csproj:3-45` |
| `src/Client/WorldboxMP.Client.csproj` | 227 | 全文 | 客户端构建 | `net48`；引用 NML/Harmony/Publicized Assembly/Unity；LiteNetLib 1.3.1；Debug 自动部署；Release Obfuscar 混淆；`MainServerSource` 注入 | `WorldboxMP.Client.csproj:3-27,98-102,139-225` |
| `src/Client/ModMain.cs` | 72 | 全文 | Mod 入口 | `LibResolver.Install` 先于依赖 JIT；分步 try/catch 隔离初始化；连接服务器与版本检查 | `ModMain.cs:17-70` |
| `src/Client/NetPump.cs` | 71 | 全文 | 客户端主循环 | `Update` 顺序：`Poll → Pump → 5s 重连 → 页签/窗口/F9`；Debug 诊断与 DevRest `Drain` | `NetPump.cs:24-69` |
| `src/Client/Net/NetClient.cs` | 442 | 全文 | 客户端网络 | 主线程包处理；TransportRtt；按键存令牌；断线记录房号密码并自动 rejoin；被顶号抑制自动登录；Roster 提前到达缓冲 | `NetClient.cs:88-130,155-177,274-287,318-433` |
| `src/Client/Net/EndpointConfig.cs` | 45 | 全文 | 端点解析 | 从构建注入 `MainServerSource` 拆 host/port/ApiBase；http→80、https→443；解析失败回退 localhost | `EndpointConfig.cs:24-43` |
| `src/Client/Net/ServerConfig.cs` | 47 | 全文 | 客户端服务器设置 | PlayerPrefs 覆盖构建默认；Debug 本地 40441；Release 用 EndpointConfig | `ServerConfig.cs:14-45` |
| `src/Client/Net/UpdateChecker.cs` | 67 | 全文 | 版本更新提示 | 后台线程查 `/api/v1/version`；`yyyy.MM.dd.HHmm` 字符串序比较；失败静默 | `UpdateChecker.cs:24-65` |
| `src/Client/Mirror/WorldSync.cs` | 42 | 全文 | 世界快照桥 | `currentWorldToSavedMap().toZip()` 存档；`loadMapFromBytes` 读档；异常捕获 | `WorldSync.cs:13-40` |
| `src/Client/Mirror/RemoteMagnet.cs` | 167 | 全文 | 远端磁铁 | 0.45s 静默自动放下；3 格半径/80 单位上限；旋转环携带；反射设内部字段；下落时加 magnetized 状态 | `RemoteMagnet.cs:25-27,47-63,92-158` |
| `src/Client/Mirror/GameHooks.cs` | 978 | 全文 | Harmony 钩子与被动模拟 | 94 处 patch 调用；写入口 Prefix（terraform/fire/die/getHit/updateStats/build/status）；被动模拟精确子集；状态与建筑移除；同步转发 | `GameHooks.cs:24-391,456-977` |
| `src/Client/Mirror/MirrorManager.cs` | 2847 | 全文 | 同步核心 | 通用注册表 12 类；事件采集/应用；差分轮询；Actor 轮转 Patch；快照 Mark/分块/加载缓冲重放；晋升自愈；epoch；插件通道 | `MirrorManager.cs:127-133,578-632,878-1052,2156-2847` |
| `src/Client/Api/WbmpApi.cs` | 129 | 全文 | 第三方 SDK | `IsAuthority`（单机也为真）；`ApplyingRemote`；命名通道与 King 路由；异常隔离 | `WbmpApi.cs:23-127` |
| `src/Client/UI/MultiplayerTab.cs` | 158 | 全文 | 工具栏页签 | 第 7 个页签；登录/玩家/服务器设置三按钮；状态门控与禁用提示；图标嵌入/运行时生成 | `MultiplayerTab.cs:12-115` |
| `src/Client/UI/PingHud.cs` | 194 | 全文 | 网络 HUD/传输进度 | 传输 RTT 颜色阈值；D/U 字节；暂停横幅；大快照进度条；F3 开关 | `PingHud.cs:9-12,86-126,154-191` |
| `src/Client/UI/MultiplayerWindow.cs` | 737 | 分段（1-130、430-609 及关键 grep） | 联机主窗口 | 6 个面板一次构建、Refresh 切换；Resync 按角色调用 ForceSnapshot/RequestResync；服务器设置保存并重连 | `MultiplayerWindow.cs:11-19,466-480,521-609` |
| `src/Client/UI/PlayerCursors.cs` | 240 | 分段（1-140 + 结构检索） | 上帝之手光标 | 20Hz 发送；overlay Canvas sortingOrder 31000；指数平滑；离屏钉边；打开窗口时隐藏 | `PlayerCursors.cs:10-17,35,69-135` |
| `src/Client/Dev/DevRestServer.cs` | 845 | 检索 + 分段（1-105、端点 grep） | Debug 控制桥 | 8750–8770 自动选口；后台 HttpListener 线程排队，主线程 `Drain`；端点覆盖状态/动作/对比 | `DevRestServer.cs:20-105,103-574` |
| `src/Client/Dev/DevAutoLogin.cs` | 113 | 分段（1-60） | Debug 自动登录 | `.dev` 文件触发；按运行实例序号登录 `testpN`；禁用共享 PlayerPrefs 令牌 | `DevAutoLogin.cs:14-60` |
| `src/Client/UI/Model3D.cs` | 362 | 检索 | UI 彩蛋 | 独立 overlay 相机、layer 31；“its all ogre now” 召唤 `shrek.glb` | `Model3D.cs:12-21,98,137` |
| `src/Client/mod.json` | 12 | 全文 | NML Mod 声明 | `COMPILED_NEOMOD`、版本占位、作者 ALIZER、依赖为空 | `mod.json:1-12` |
| `src/Server/Admin/wwwroot/app.js`（同 `admin-ui/src/app.js`） | 412 | 分段（1-100）+ 尺寸核对 | 管理面板前端 | 原生 JS `api()` 带 `X-Wbmp:1`；`esc()` 防 XSS；主题/弹窗/表单 | `admin-ui/src/app.js:1-100` |
| `installer/ModInstaller.cs` | 181 | 全文 | 安装器 | 拉 GitHub 最新 NML 与 Mod；旧 NCMS 改名禁用；zip 解压做路径穿越校验；替换整个 Mod 目录 | `ModInstaller.cs:31-133` |
| `deploy/worldbox-multiplayer.service` | 31 | 全文 | 部署 | 专用用户；`ProtectSystem=strict`；`WBMP_SETTINGS` 外置配置；StateDirectory 数据目录 | `deploy/worldbox-multiplayer.service:1-31` |

**精读统计**：全文精读 **44** 个文件（其中核心源码 30+ 个：协议 4、服务端 14+、客户端同步 6、客户端网络/入口/SDK 7、安装/构建 3），分段/检索 10 余个辅助文件；总计登记 52 行。

## 未读文件与原因

- `src/Client/Dev/DevRestServer.cs`（全量 1,500+ 行中的其余诊断端点逻辑）、`CameraDiag.cs`、`CityDiag.cs`、`MoveDiag.cs`、`DevConsole.cs`、`DevRecorder.cs`、`TestBridge.cs` 正文：仅 Debug 构建诊断/夹具，不参与联机主链路，只核对入口与职责。
- `src/Client/UI/UiKit.cs`、`IconFactory.cs`、`MultiplayerWindow.cs` 其余面板构建代码、`PlayerCursors.cs` 后半、`MultiplayerTab.cs` 之外其余 UI 工具：视觉样式与布局细节，和同步协议无关。
- `src/Client/ThirdParty/GLTFUtility/**`（42 个 `.cs` + `.meta`，约 3,368 行）：第三方模型导入库，仅用于彩蛋 `shrek.glb`，不参与联机。
- `src/Server/Data/MongoPlayerStore.cs`（128 行）：只按 `IPlayerStore` 契约确认其存在；服务端默认为 SQLite，Mongo 仅官方实例可选实现，未逐行精读。
- `installer/App.xaml.cs`、`GameLocator.cs`、`MainWindow.xaml(.cs)`：WPF 安装界面与 Steam 路径定位，非工程核心。
- `admin-ui/src/index.html`、`input.css`、`src/Server/Admin/wwwroot/app.css`、`build.sh` 以及 `tools/clean.py`、`make-release.sh`、`deploy/deploy.sh`、`.github/**`：构建/发布/前端样式，按清单与尺寸核对，未逐行精读。
- `docs/wiki/Admin-Panel.md`、`SDK-Overview.md`、`SDK-API-Reference.md`、`SDK-Examples.md`、`Installation.md`、`Playing-Together.md`：与根 `PLUGINS.md`/README 重叠的用户向文档，未逐篇全文阅读。
- 二进制资源（`docs/images/**`、`src/Client/Resources/*.png`、`icon.ico`、`shrek.glb`、`font.woff2`、`logo.png`）：不可读文本，未纳入精读。
