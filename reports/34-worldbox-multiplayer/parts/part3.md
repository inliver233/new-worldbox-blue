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
| **世界代际 Epoch 门控** | 防止旧世界/旧传输的延迟消息污染新世界 | 每个同步包带 epoch（建议 int/ulong 而非 byte）；客户端仅接受当前 epoch；换世界即递增并清基线；权威继承时保持 epoch 单调（见避坑） | `Enums.cs:271-278`；`MirrorManager.cs:163-174,930-937,2806-2827` | 低：协议预留字段即可 |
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
