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
