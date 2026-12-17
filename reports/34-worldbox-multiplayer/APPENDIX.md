# 34-worldbox-multiplayer 详实附录（APPENDIX）

> 本附录是 `REPORT.md` 的事实底稿：A 字段表、B 常量表、C 伪代码、D 端到端调用链、E 证据锚点索引、F 术语/枚举速查、G 未核验清单。路径相对 `repos/34-worldbox-multiplayer/`。

## A. 核心数据结构字段表

### A.1 `MirrorMessage`（`src/Shared/Protocol/Packets.cs:267-279`）

| 字段 | 类型 | 语义 | 内存/线上布局 | 备注 |
|---|---|---|---|---|
| `Kind` | `byte` | `MirrorKind` 0–37 | 线上第 1 字节 | 只追加不重编号 |
| `SenderId4` | `string` | 发送者外部 id（Guid v4） | LiteNetLib 长度前缀字符串 | C2S 被服务端覆写为 `s.Id4`（`GameServer.cs:331`）；S2C 用于识别来源/Follower 磁铁会话 |
| `Epoch` | `byte` | 世界代际；0=无世界 | 1 字节 | 1–255 循环；Follower 接收时严格相等比较（`MirrorManager.cs:933`） |
| `Payload` | `byte[]` | 按 Kind 的编解码载荷 | `PutBytesWithLength`（长度前缀 + 字节） | LiteNetLib 复用同一 DTO 实例，缓存前必须复制（`MirrorManager.cs:915-920`） |

### A.2 `SnapshotChunk`（`Packets.cs:336-355`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `TargetId4` | `string` | 目标外部 id；空 = 全员广播 | 服务端空串走 `BroadcastExcept`，非空单播给 `room.Get(TargetId4)`（`GameServer.cs:441-455`） |
| `TransferId` | `int` | 传输序号 | 发送端 `_nextTransferId++`；接收端 `_rxTransferId` 变化即开新缓冲 |
| `Epoch` | `byte` | 快照所属代际 | 加载完成后赋给 `_appliedEpoch`（`MirrorManager.cs:870-874`） |
| `Index` | `int` | 块下标（0 起） | 偏移 = `Index * SnapshotChunkSize` |
| `Count` | `int` | 总块数 | 接收端计满 `Count` 触发加载 |
| `TotalBytes` | `int` | 原始快照字节数 | 接收端 `new byte[TotalBytes]`；无服务端上限校验 |
| `Data` | `byte[]` | 分块数据（≤48KB） | 最后一块可小于 48KB |

### A.3 载荷结构（`src/Shared/Protocol/MirrorCodec.cs`）

| 结构 | 字段 | 用途/说明 | 锚点 |
|---|---|---|---|
| `GodPowerMsg` | `PowerId:string, X:int, Y:int` | 上帝能力 id + tile 坐标；也用于 `MagnetDrag` 拖拽位置 | `MirrorCodec.cs:9` |
| `TerrainMsg` | `X:int, Y:int, TileId:string, TopId:string` | 主地形 + 表层（可为空） | `:10` |
| `SpawnMsg` | `SubId:long, SubspeciesJson:string, ActorJson:string, SubSapient:bool` | 新单位完整记录；`SubspeciesJson` 可为空（已存在时） | `:15-23` |
| `EntityPos` | `KingId:long, X/Y/H:float` | 旧位置批（已由 Move 取代） | `:24` |
| `SimControlMsg` | `Paused:bool, SpeedId:string` | 显式暂停（`Config.paused`）与速度资产 id | `:25` |
| `WorldAgeMsg` | `AgeId:string, SlotIndex:int, Progress/Duration/SpeedMult:float, Paused:bool, Slots:string[]` | 世界时代状态；`Slots.Length` 用 `Put(int)` 写 | `:26` |
| `DeathMsg` / `TraitMsg` / `MoveMsg` / `RenameMsg` / `HealthMsg` / `EquipMsg` | `KingId/Id/ActorId:long`，`TraitId/Name/ItemJson:string`，`Add:bool`，`X/Y/Health:int` | 单位离散事件 | `:27-30,54-57` |
| `ScalarMsg` | `Id:long, V:int` | 通用标量对，用于 `PollKind` | `:31` |
| `ActorStateMsg` / `ActorStateMode` | `Id:long, Mode:byte, Json:string, StatsJson:string`；`Full=0, Patch=1` | 每 actor 完整/补丁记录 + King 计算 stats | `:32-36` |
| `StatusMsg` | `Id:long, StatusId:string, Timer:float, Add:bool` | 状态添加/移除 | `:56` |
| `ObjectMsg` / `ObjectRemoveMsg` | `Kind:byte, Json:string` / `Kind:byte, Id:long` | 结构对象创建/更新/删除；`Kind=10` 为 ActorRemove | `:58-59` |
| `MemberMsg` | `ActorId:long, Kind:byte, TargetId:long` | 成员关系（`MemberKind` 1–8） | `:60` |
| `CaptureMsg` | `CityId:long, KingdomId:long, Captured:bool, Rebellion:bool` | 城市易主/叛乱 | `:61` |
| `KingdomPropMsg` | `KingdomId:long, Prop:byte, Value:long` | 国王/首都/颜色 | `:62` |
| `WarEndMsg` | `WarId:long, Winner:byte` | 战争结束及胜方枚举 | `:63` |
| `DisasterMsg` | `X:int, Y:int, DropId:string` | 掉落物/灾害生成 | `:64` |
| `AnimMsg` | `Id:long, AnimId:string, TaskId:string, Jump:float` | 100ms 差分：任务/强制动画/跳跃上升沿 | `:67` |
| `SlashMsg` | `Id:long, TX/TY:float, SlashType:string, DistMod/TargetZ/StartZ:float, HasAngle:bool, Angle:float` | 近战/交互弧线，每帧批 | `:70-75` |
| `PluginMsg` | `Channel:string, Data:byte[]` | 第三方命名通道；主程序不解析 Data | `:78` |
| `WeatherMsg` | `CloudId:string, X:float, Y:float` | `fx_cloud` 生成位置 | `:80` |
| `AnnounceMsg` | `AssetId:string, Timestamp:int, S1-3:string, C1-3:string, UnitId/KingdomId:long, HasPos:bool, X/Y:int` | 世界日志逐字段 DTO | `:83-90` |
| `ProjectileMsg` | `InitiatorId/TargetId:long, AssetId:string, LX/LY/TX/TY/TargetZ/StartZ:float` | 弹道发射参数 | `:93-99` |
| `WorldLawMsg` | `Id:string, Value:bool` | 世界法律开关 | `:52` |
| `TimeMsg` | `WorldTime:double` | 世界时间校正 | `:53` |

### A.4 `ObjReg` 反射注册表（`src/Client/Mirror/MirrorManager.cs:127-133,578-632`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `Kind` | `byte` | 结构对象类型编号（1–9、20–22；10 为 ActorRemove 保留） |
| `ObjType` / `DataType` | `Type` | 对象类型与可序列化 `*Data` 类型 |
| `Mgr` | `Func<object>` | 返回游戏 Manager（如 `() => World.world.kingdoms`） |
| `DataField` | `FieldInfo` | 对象上的 `data` 字段（`getData` 不可用时的回退） |
| `PrepareForSave` / `GetData` / `Save` | `MethodInfo` | 序列化前填充存档派生字段；City/Kingdom 靠 `save()` 灌 zones |
| `ReloadInstance` | `MethodInfo` | 已存在对象时的原地更新：Kingdom `setData`，City `loadCity`；其他为 null |
| `LoadData` | `MethodInfo` | `MetaObject.loadData(data)` 原地更新（文化/宗教/语言/氏族/家庭/军队/战争/同盟/阴谋） |
| `IdGetter` | `MethodInfo` | `DataType.id` 属性读取器（用于去重判存在） |

### A.5 服务端会话/房间/存储结构

| 结构 | 关键字段 | 语义/容器 | 锚点 |
|---|---|---|---|
| `Session` | `Peer:NetPeer`、`Id4`、`Username`、`AuthPending:bool`、`CurrentRoom:Room`、`LastResyncRequestUtc:DateTime`、`Ip`、`ConnectedAtUtc` | `GameServer._sessions` 为 `Dictionary<NetPeer,Session>`；单 poll 线程独占 | `Session.cs:7-36`；`GameServer.cs:30` |
| `Room` | `ShareableId/Name/Visibility/PasswordHash/KingId4/IsPermanent/MaxPlayers`；`_members:Dictionary<string,Member>`；`_log:LinkedList<LogEntry>`（上限 300） | 成员按外部 id4 索引；房间不持久化 | `Room.cs:28-74` |
| `Member` | `Session Session`、`RoomRole Role`；`Id4/Username` 代理 | 角色枚举 Player=0/Admin=1/King=2 | `Room.cs:12-21` |
| `RoomSettings` | `Lobbies:List<string>`、`MaxPlayersPerRoom:int=16`、`MaxRooms:int=200` | 配置段 `Rooms` | `RoomManager.cs:10-22` |
| `PlayerRecord` | `Id:ObjectId`（内部）、`Id4:string`（Guid v4 外部）、`Username/UsernameLower`、`PasswordHash/PasswordSalt`、`CreatedAt/LastLogin` | SQLite 无 ObjectId 列；对外只用 `id4` | `PlayerRecord.cs:15-43`；`SqlitePlayerStore.cs:35-44` |
| `BanRecord` | `Id/Kind("ip"/"account")/Value/Label/Reason/CreatedAt/ExpiresAt?` | `IsActive = !ExpiresAt.HasValue || ExpiresAt > UtcNow` | `PlayerRecord.cs:82-107` |
| `IPlayerStore` | 账号/会话/管理员/封禁方法共 18 个 | 双实现 SQLite（默认）/MongoDB | `IPlayerStore.cs:12-59`；`Program.cs:47-52` |

## B. 关键常量与参数表

| 参数/常量 | 值 | 位置 | 语义/用途 |
|---|---|---|---|
| `NetProtocol.ConnectKey` | `"WBMP/4"` | `NetProtocol.cs:20` | 握手协议版本；不匹配拒绝连接 |
| `NetProtocol.DefaultPort` | `40441` | `NetProtocol.cs:23`；`appsettings.json:12` | UDP 游戏 + TCP REST 共用数字端口 |
| `ChannelCount` | `2` | `NetProtocol.cs:28` | LiteNetLib 通道数 |
| `SnapshotChannel` | `1` | `NetProtocol.cs:31` | 快照块专用通道（0 为实时镜像） |
| `SnapshotChunkSize` | `48 * 1024`（49,152 B） | `NetProtocol.cs:35` | 每块负载上限 |
| `Room0Id` | `"0000"` | `NetProtocol.cs:39`；`RoomManager.cs:47` | 第一个永久大厅；后续大厅 `0001`… |
| `MaxPasswordLength` | `16` | `NetProtocol.cs:47`；`RoomManager.cs:83-87` | 房间密码上限 |
| `ShareableIdLength` / 字母表 | `4` / `A-Z0-9`（36^4=1,679,616） | `NetProtocol.cs:50`；`ShareableId.cs:14` | 房间共享码长度；全数字保留给大厅 |
| 房间日志上限 | `300` 条 | `Room.cs:53` | `LinkedList` 头删 |
| 每房人数上限 / 玩家房上限 | `16` / `200`（0=无限） | `RoomManager.cs:18-21`；`appsettings.json:28-29` | 配置可改；大厅最多 100 个（`RoomManager.cs:45`） |
| 服务端轮询间隔 | `Thread.Sleep(15)` ms；`UpdateTime=15` | `Program.cs:118`；`GameServer.cs:50` | 约 60Hz；LiteNetLib 逻辑更新间隔 |
| `ResyncCooldownSeconds` | `8` s | `GameServer.cs:460` | 每会话 `ResyncRequest` 冷却 |
| 客户端重连间隔 | `ReconnectInterval = 5f` s | `NetPump.cs:15,33-40` | 断开后自动 `Connect()` |
| 光标发送间隔 | `0.05` s（20Hz）；服务端 `Sequenced` | `PlayerCursors.cs:35`；`GameServer.cs:314` | 高频可丢 |
| 远程磁铁上报节流 | `0.05` s（20Hz） | `MirrorManager.cs:358-365` | `MagnetDrag` |
| `RemoteMagnet` 参数 | 静默 `0.45s` 放下；`PickupRadius=3`；`MaxUnitsPerSession=80`；旋转角速度 `1.5 rad/s`；环半径 `0.5 + 0.06*n` | `RemoteMagnet.cs:25-27,115-127` | 远端拖拽会话 |
| 轮询分频 | 100 ms 动画；500 ms 长轮询；1000 ms 体征+actor 补丁；4 s 时间校正；30 s 全量刷新 | `MirrorManager.cs:2240-2245,2226-2231,2463-2469` | 见 §2.3 |
| 结构扫描分频 | 城市/王国每 4 次 long_poll（2 s）；其余元对象 `tick % 10 == 5`（5 s） | `MirrorManager.cs:2564-2581` | `_metaPollTick` |
| Actor 轮转批 | `ResyncBatchSize=60` / 秒；`_actorFullPeriod = max(30, units/10)` 秒 | `MirrorManager.cs:2359,2436` | 滚动全量周期 |
| 快照每帧提交块数 | `2` | `MirrorManager.cs:2732` | `PumpSnapshotTransfers` 内层循环 |
| 大传输进度条阈值 | `ProgressBarMinChunks = 6`（约 288KB） | `MirrorManager.cs:195-197` | 小块 resync 不显示 UI |
| 快照加载超时 | `SnapshotLoadTimeout = 120f` s | `MirrorManager.cs:830` | 超时请求新快照 |
| 无世界重试请求 | `15f` s | `MirrorManager.cs:2165-2170` | 入房后未收到世界时 `RequestResync` |
| 换世界稳定窗口 | `1.0f` s | `MirrorManager.cs:2820-2822` | 等待 SmoothLoader 空闲后累计 |
| 快照后缓冲上限 | `50000` 条 `MirrorMessage` | `MirrorManager.cs:818,919-927` | 满则 RequestResync |
| `AnswerActorRequest` 上限 | `2000` 个 id/请求 | `MirrorManager.cs:2522` | 防单次无界补发 |
| 待定状态/成员超时 | `5s` / `30s` | `MirrorManager.cs:1246,1562` | PendingStatuses / PendingMembers |
| 全量刷新周期 | `FullRefreshSeconds = 30f` | `MirrorManager.cs:2455` | 清基线 + Roster |
| 结构对象哈希键 | `(long)Kind << 56 ^ Id` | `MirrorManager.cs:671` | `_sentObjHash` |
| PBKDF2 参数 | 100,000 次、SHA-256、16B 盐、32B key | `AuthService.cs:34-36,135-140` | 口令哈希 |
| 会话令牌 | 32 字节随机（Base64url），仅存 SHA-256，30 天滑动 | `AuthService.cs:38,124-133` | remember-me |
| 用户名/口令规则 | 用户名 3–24（ASCII 字母数字 `_ - .` 与词间单空格）；口令 4–64 | `AuthService.cs:49-61` | 注册校验 |
| 管理员会话/密码 | 12 小时 Cookie；初始/改密至少 8 字符 | `AdminHost.cs:38,48,159` | `wbmp_admin` Cookie |
| 管理面板请求体上限 | `64 * 1024` 字节 | `AdminHost.cs:76` | Kestrel `MaxRequestBodySize` |
| 管理面板默认 | 关；`127.0.0.1:40480`；user=`admin` | `appsettings.json:32-44` | 需手设密码才启用 |
| 房间名/公告/原因长度 | 房间名 40；公告 200；封禁 label 64、reason 200 | `RoomManager.cs:99`；`GameServer.Admin.cs:155,174-175` | `SafeText.Clean` 截断 |
| 客户端 UI 热键 | F9 联机窗口；F3 网络 HUD；F10 Debug 相机诊断 | `NetPump.cs:50-52`；`PingHud.cs:154`；`NetPump.cs:60` | 交互 |
| 构建默认服务器 | `http://65.75.203.165:50001`（csproj 默认）；Debug `127.0.0.1:40441` | `WorldboxMP.Client.csproj:152`；`ServerConfig.cs:14-18` | 可在构建时 `-p:MainServerSource=` 覆盖 |
| 安装器下载限制 | HttpClient 超时 5 分钟；缓冲区 81,920 B；User-Agent 固定产品名 | `ModInstaller.cs:36-38,145` | NML/Mod 安装 |
| 版本检查超时 | 8 秒；TLS1.2 | `UpdateChecker.cs:27,37-38` | `/api/v1/version` |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 King 每帧 `Pump(dt)` 调度顺序（`MirrorManager.cs:2156-2246`）

```text
Pump(dt):
  CheckLeftFollower()
  if Active and IsFollower:
      if appliedEpoch == 0 and not snapshotLoading and rxSnapshot == null:
          noWorldTimer += dt
          if noWorldTimer >= 15s: noWorldTimer = 0; RequestResync()
      PumpSnapshotLoad()                  # 等待 SmoothLoader 空闲后 WorldSync.Load
      if snapshotLoading: return
      RetryPendingStatuses()
      RelinkActorsFromData(dt)            # 1s: 重试成员 + 清悬空链接 + 按 data 重链
      return
  if not (Active and IsKing): return
  PumpWorldChange(dt)                     # clearWorld 后等稳定 1s -> epoch++ -> Reset -> 发全量快照
  PumpSnapshotTransfers()                 # 每帧最多 2 块
  RemoteMagnet.Update()
  if Config.paused != lastPaused or speedId != lastSpeedId:
      send SimControl(paused, speedId)
  FlushPendingSpawns()                    # 上一帧 spawn 的 settle 后发 SpawnUnit
  FlushFreshActors()                      # 新 actor 的 ActorResync（full/patch）
  FlushDirtyObjects()                     # 本帧标记变化的结构对象
  TickFullRefresh(dt)                     # 30s: 基线清零 + SendActorRoster
  if pendingMoves: send Move(batch); clear
  if pendingSlashes: send Slash(batch); clear
  timeTimer += dt; if timeTimer >= 4s: send Time(world_time)
  if periodicSnapshotSeconds > 0: snapshotTimer ... ForceSnapshotToAll()
  shortPollTimer += dt; if >= 0.1s: SendAnimPoll()
  longPollTimer += dt;  if >= 0.5s: SendLongPoll()
  extraLongTimer += dt; if >= 1.0s: SendVitals(); SendActorResync()
```

### C.2 快照切换与加载重放（`MirrorManager.cs:846-910,2668-2693,2762-2801`）

```text
# King
start_snapshot_transfer(target):
    ClearDanglingLinks()                  # 否则 save 可能抛异常
    data = WorldSync.Save()               # SaveManager.currentWorldToSavedMap().toZip()
    if data empty: abort
    data = data.replace; reset_change_baselines()
    count = ceil(len(data) / 48KB); tid = next_transfer_id++
    send_reliable(MirrorKind.SnapshotMark, encode(tid, target))
    send_live_statuses()                  # 补发每个单位当前 status + 剩余时间
    outgoing.add({target, tid, epoch, data, next=0, count})

# King pump: 每帧最多 2 块
for tr in outgoing:
    repeat 2 while tr.next < tr.count:
        send_snapshot_chunk(target, tid, epoch, index=tr.next, count, total_bytes, slice(48KB))
        tr.next++
    if tr.next == tr.count: outgoing.remove(tr)

# Follower receive
on_snapshot_mark(m):
    if is_king: return
    (tid, target) = decode; if target != "" and target != my_id: return
    await_tid = tid; post_buffer.clear()

on_mirror(m):
    if kind == SnapshotMark: on_snapshot_mark(m); return
    if (await_tid >= 0 or snapshot_loading) and not replaying and not is_king:
        if post_buffer.size < 50000: post_buffer.append(copy(m))
        else: await_tid = -1; post_buffer.clear(); RequestResync()
        return
    if m.epoch != current_epoch: drop(m); return
    apply(m)

on_snapshot_chunk(c):
    if c.TransferId != rx_tid:
        rx_tid = c.TransferId; rx_buf = new byte[c.TotalBytes]; got = 0; rx_count = c.Count; rx_epoch = c.Epoch
    off = c.Index * 48KB
    if off + len(c.Data) > len(rx_buf): drop chunk; return
    copy(c.Data -> rx_buf, off); got++
    if got == rx_count:
        snapshot_loading = true; loading_epoch = rx_epoch; loading_tid = rx_tid
        deferred_snapshot = rx_buf; load_started_at = now
        PumpSnapshotLoad()

PumpSnapshotLoad():
    if now - load_started_at > 120s: reset loading; RequestResync(); return
    if deferred_snapshot != null:
        if not LocalWorldReady: return
        data = deferred_snapshot; deferred_snapshot = null; WorldSync.Load(data); return
    if SmoothLoader.isLoading(): return
    snapshot_loading = false; applied_epoch = loading_epoch; king_to_local.clear()
    ReplayPostSnapshot(loading_tid)       # 逐条 OnMirror；_replaying=true 绕过缓冲
```

### C.3 Actor 记录 Full/Patch 生成（`MirrorManager.cs:2363-2407`）

```text
TryBuildActorState(a, out msg):
    prepareForSave(a)                                  # 填充 asset_id/坐标/装备等存档派生字段
    data = ActorData of a
    json = JSON.serialize(data, game read_settings)
    statsJson = JSON.serialize(ReadStats(a))           # 读 BaseStats._stats_dict 中每个 BaseStatsContainer.value
    statsHash = statsJson.GetHashCode()
    statsChanged = (no previous hash) or prevHash != statsHash
    cur = JObject.parse(json)
    for f in ["x","y","health","nutrition","happiness","stamina","mana"]: cur.remove(f)
    mode = Full; payload = json
    refreshDue = (no lastFullAt) or (now - lastFullAt >= max(30s, units/10))
    if not refreshDue and prev = sentActorJson[id]:
        patch = { p : cur[p] for p where not DeepEquals(cur[p], prev[p]) }
        removed = any prev property absent in cur
        if not removed:
            if patch.empty and not statsChanged: return false          # 什么都不发
            mode = Patch; payload = patch.empty ? "" : patch.toString()
    sentActorJson[id] = cur; sentStatsHash[id] = statsHash
    if mode == Full: lastFullAt[id] = now
    msg = { Id, Mode, Json=payload, StatsJson = (Full or statsChanged) ? statsJson : "" }
    return true
```

### C.4 服务端权威路由与重同步限流（`GameServer.cs:327-349,458-474`）

```text
OnMirror(peer, msg):
    s = session_of(peer); if s == null or s.current_room == null: return
    msg.SenderId4 = s.Id4                         # 服务端强制盖章
    LogMirror(s, msg)                             # 只读若干 Kind 作可读日志；Health/Status/EntityState 不记
    method = (msg.Kind == EntityState) ? Sequenced : ReliableOrdered
    if room.KingId4 == s.Id4: room.broadcast_except(s.Id4, msg, method)
    else:                     king = room.GetKing(); king?.peer.send(msg, method)

OnResyncRequest(peer):
    s = session_of(peer); room = s.current_room
    if room.KingId4 == s.Id4: return
    if (UtcNow - s.LastResyncRequestUtc) < 8s: return
    s.LastResyncRequestUtc = UtcNow
    king?.peer.send(SnapshotRequest{ForId4 = s.Id4})
```

### C.5 Follower 被动模拟调用顺序（`GameHooks.cs:792-861`）

```text
PassiveSim_Prefix(mapBox, elapsed):
    if not follower: CheckLeftFollower(); return true      # King 运行完整 updateSimulation

    dt = Time.fixedDeltaTime
    EnemiesFinder.clear()
    AnimationHelper.updateTime(elapsed, dt)
    mapBox.updateMapLayers(elapsed)                        # 水/岩浆/动画层
    units.checkContainer()
    units.prepareForMetaChecks()
    units.calculateVisibleActors()
    units.update(elapsed)                                  # 移动插值 + 渲染 + 动画
    units.checkObjectsToDestroy()                          # 尸体延迟清理
    RefreshList(statuses); statuses.checkDead()            # 移除 King 标记结束的 status
    buildings.update(elapsed)                              # 触发 updateVisibility 作业，高清渲染可见
    BuildingZonesSystem.update()                           # 重建 zone.buildings_render_list
    for m in [cities, kingdoms, cultures, languages, religions, clans, families, plots, alliances, wars]:
        RefreshList(m)                                     # checkLists + beginChecksUnits
    for c in cities: c.updateCityStatus()                  # 人口/家庭/住房统计
    drop_manager.update(elapsed)                           # 掉落物下落/动画（不爆炸）
    projectiles.update(elapsed)                            # 弹道视觉飞行（不结算命中）
    stack_effects.update(elapsed)                          # 云/爆炸/爱心特效
    era_manager.updateEffects(elapsed)                     # 时代暗化叠加（不推进进度）
    return false                                           # 跳过完整自治模拟
```

### C.6 晋升自愈清理清单（`MirrorManager.cs:2004-2017,2026-2154`）

```text
CheckLeftFollower():
    follower = Active and IsFollower
    if wasFollower and not follower:
        RaiseIdCounters()
            for each BaseSystemManager field of MapBox:
                type = field.type_id                             # Manager 上字符串
                counter = MapStats["id_" + (type=="statuses" ? "status" : type)]
                maxId = max(keys of manager.dict)
                if counter <= maxId: counter = maxId + 1
        PurgeStaleZoneBuildings()                                # zone.buildings_all 去掉不在 dict 的
        ResetActorAi()                                           # 每个存活单位 cancelAllBeh()
        PurgeDestroyQueue(buildings); PurgeDestroyQueue(units)   # 去掉已不在 dict 的 _to_destroy_objects
        PurgeStaleSet(buildings, "occupied_buildings")
        ClearVisualProjectiles()                                 # 移除无主视觉弹道
        ClearDanglingLinks()                                     # 清 actor 对已删除元数据对象的 8 类链接
    wasFollower = follower
```

### C.7 远端磁铁静默超时与会话更新（`RemoteMagnet.cs:47-158`）

```text
OnDrag(senderId4, {PowerId="magnet", X, Y}):
    s = sessions.get_or_create(senderId4)
    s.Target = tile(X,Y).center; s.LastMsgTime = Time.unscaledTime
    Pickup(s, tile(X,Y))   # 圆半径 3 内所有 tile.doUnits；最多 80；跳过不可移动/在容器中/已见
                          # 取消行为；is_in_magnet = true；加入 s.Units

Update():                 # 每帧由 MirrorManager.Pump（King）调用
    for each session:
        if now - LastMsgTime > 0.45s: Drop(session); remove session
        else: Carry(session):
            Angle += 1.5 * Time.deltaTime
            ring = 0.5 + 0.06 * n
            for i, a in Units:
                a.current_position = Target + (cos(Angle+i), sin(Angle+i)) * (ring * i / n) - (0, position_height)
                a.callbacks_magnet_update()
Drop(s):
    for a in Units:
        a.current_position.y -= position_height
        is_in_magnet=false; dirty_current_tile=true; findCurrentTile(true)
        spawnOn(current_tile, default_height); makeStunned(1f)
        addStatusEffect("magnetized", 0f, true); addForce(0,0,0.1,...); addActionWaitAfterLand(0.5f)
```

## D. 端到端调用链（≥2 条，带锚点）

### D.1 Follower 使用上帝能力（GodPower）→ King 回放 → 全员生效

1. Follower 本地点击地图触发 `PlayerControl.clickedFinal(pos, power, pTrack)`；Harmony Prefix `ClickedFinal_Prefix` 置 `MirrorManager.InGodPower = true`，非 `ApplyingRemote` 时调 `OnLocalGodPower(pos, power)`（`src/Client/Mirror/GameHooks.cs:28-31,456-463`）。
2. `OnLocalGodPower` 判定若非联机/无能力返回 true；识别 inspection 工具（`city_select`/`inspect` 或满足 `PowerSpecial + unselect_when_window` 且非 spawn/terraform/drop/tile）与 `magnet` 不镜像；其余 `Send(MirrorKind.GodPower, MirrorCodec.Write(GodPowerMsg{PowerId,X,Y}))` 并以 `return IsKing` 决定是否跳过本地原执行（Follower 得到 false → 原 `clickedFinal` 不执行）（`src/Client/Mirror/MirrorManager.cs:313-353`；`src/Client/Net/NetClient.cs:244-247`）。
3. 包经 `NetClient.Send → _server.Send(_proc, packet)` 到服务端；`GameServer.OnMirror` 设置 `SenderId4=s.Id4`，因发送者非 King 走 `king?.Session.Peer.Send(_proc, msg, method)`（`src/Server/Net/GameServer.cs:327-349`）。
4. King 的 `NetClient` 收包触发 `OnMirror`；`OnMirror` 通过 epoch 门控后 `case MirrorKind.GodPower: ApplyGodPower(...)`，再 `if (IsKing) Send(MirrorKind.GodPower, msg.Payload)`（`MirrorManager.cs:951-954`）。
5. `ApplyGodPower` 从 `AssetManager.powers.get(PowerId)` 找能力，若 follower 且 `actor_asset_id` 非空则直接返回（单位生成走 `SpawnUnit`）；否则置 `ApplyingRemote=true`，反射调用 `_clickedFinal.Invoke(World.world.player_control, [pos, power, false])` 在 King 本地真实执行（`MirrorManager.cs:1054-1071`；`GameHooks.cs:28-31`）。
6. King 执行过程中产生的地形/火/掉落物等结果由各自钩子处理：`ApplyingRemote=true` 时 `ClickedFinal_Prefix` 放行原方法，`OnKingTerraform/OnKingDisaster/OnKingFire/...` 在 `ApplyingRemote` 为真时会被相应守卫跳过（由各客户端回放 GodPower 自行产生同类表现）；`OnKingDeath`/`OnKingHealth` 等仍由 King 权威事件流发出（`GameHooks.cs:50-54,97-100,118-125,621-629`；`MirrorManager.cs:440-459,634-658`）。
7. 服务端将 King 发出的 `GodPower` 广播给除 King 外所有成员（`GameServer.cs:340-343`）；每个 Follower（包括最初点击者）收到后再次 `ApplyGodPower`，此时 Follower 以 `clickedFinal(..., pTrack:false)` 回放，`Terraform_Prefix/Fire_Prefix` 因 `ApplyingRemote=true` 放行，`SuppressFollowerGetHit_Prefix` 也因 `ApplyingRemote=true` 放行冲击反馈（`MirrorManager.cs:1054-1071`；`GameHooks.cs:621-625,664-668,698-702`）。
8. 若能力带随机额外效果或第三方状态，插件通过 `WbmpApi.Send(channel, payload)` 在 King 侧广播结果，Follower 的 `OnMirror:1045-1047` 调 `DispatchInternal(pm, senderIsKing=true)` 交给插件（`WbmpApi.cs:89-101,114-122`）。

### D.2 新玩家入房 → 快照传输 → 加载切换 → 实时重放

1. 客户端 `MultiplayerWindow.DoJoin()` 调 `Net.JoinRoom(code, pass)` → 发送 `JoinRoomRequest`（`src/Client/UI/MultiplayerWindow.cs:435-442`；`NetClient.cs:220-225`）。
2. 服务端 `OnJoinRoom` 调 `RoomManager.JoinRoom` 校验密码/容量/是否已有 King，入房成功发 `RoomJoined` 再 `PushRoster`；若房内有 King 且不是自己，向 King 发 `SnapshotRequest{ForId4=s.Id4}`（`src/Server/Net/GameServer.cs:275-288`）。
3. King 的 `NetClient` 触发 `OnSnapshotRequested` → `MirrorManager.OnSnapshotRequested(req)`（仅 `IsKing`）→ `StartSnapshotTransfer(req.ForId4)`：清悬空链接、`WorldSync.Save()`、`ResetChangeBaselines()`、发 `SnapshotMark(transferId,target)`、发所有运行中 status、把分块任务加入 `_outgoingSnapshots`（`MirrorManager.cs:2659-2693,2753-2760`）。
4. King 每帧 `Pump → PumpSnapshotTransfers` 每帧最多提交 2 个 `SnapshotChunk` 到 `NetClient.SendSnapshotChunk`（channel 1，ReliableOrdered）（`MirrorManager.cs:2725-2751`；`NetClient.cs:338-340`）。
5. 服务端 `OnSnapshotChunk` 校验发送者是 King；按 `TargetId4` 把块单播给新玩家（或空目标时广播），走 `SnapshotChannel`（`GameServer.cs:435-456`）。
6. 新玩家 `NetClient.OnSnapshotChunk` → `MirrorManager.OnSnapshotChunk`：首次见 `TransferId` 分配 `byte[TotalBytes]`，按偏移拷贝，计数到 `Count` 进入 `_snapshotLoading`、记录 `_loadingEpoch`、`_deferredSnapshot=data`，调用 `PumpSnapshotLoad()`（`MirrorManager.cs:2762-2801`）。
7. `PumpSnapshotLoad` 等 `LocalWorldReady`（`Config.game_loaded && GameHooks.WorldBuiltOnce && !SmoothLoader.isLoading()`）后 `WorldSync.Load(data)` → `SaveManager.loadMapFromBytes(data)` 整世界重载；加载多帧完成后 `_appliedEpoch=_loadingEpoch`、清 `_kingToLocal`、`ReplayPostSnapshot`（`MirrorManager.cs:832-876`；`WorldSync.cs:28-40`）。
8. 快照传输/加载期间，King 继续发的实时 `MirrorMessage` 在新玩家 `OnMirror` 入口因 `_awaitTransferId>=0` 被拷贝进 `_postSnapshotBuffer`；加载完成后按序重放（`MirrorManager.cs:895-928`）。
9. 重放结束后新玩家进入正常 Follower 模式：被动模拟子集运行、每帧处理后续镜像、每秒 `RelinkActorsFromData`、30 秒参与 Roster 对账（`MirrorManager.cs:2159-2177`；`GameHooks.cs:786-861`）。

## E. 证据锚点索引（符号 + 路径:行号，≥30 条）

| # | 符号/机制 | 路径:行号 | 一句话验证点 |
|---|---|---|---|
| 1 | `NetProtocol.ConnectKey` | `src/Shared/Protocol/NetProtocol.cs:20` | 协议版本 `"WBMP/4"` |
| 2 | `DefaultPort` / `Room0Id` | `NetProtocol.cs:23,39` | 端口 40441；大厅 `0000` |
| 3 | `SnapshotChannel` / `SnapshotChunkSize` | `NetProtocol.cs:31-35` | channel 1；48KB |
| 4 | `MirrorKind` | `src/Shared/Protocol/Enums.cs:31-183` | 0–37 全枚举与注释 |
| 5 | `MirrorMessage` | `src/Shared/Protocol/Packets.cs:267-279` | 通用信封四字段 |
| 6 | `SnapshotChunk` | `Packets.cs:336-355` | 分块字段与编解码 |
| 7 | `SpawnMsg` / `ActorStateMsg` | `src/Shared/Protocol/MirrorCodec.cs:15-36` | 生成与补丁记录结构 |
| 8 | `Program.Run` 轮询 | `src/Server/Program.cs:114-119` | `PollEvents + Sleep(15)` |
| 9 | `GameServer._authJobs/_mainQueue` | `src/Server/Net/GameServer.cs:36-38` | 鉴权线程与主线程回投队列 |
| 10 | `GameServer.OnMirror` | `GameServer.cs:327-349` | King→全员 / 非 King→仅 King |
| 11 | `GameServer.OnSnapshotChunk` | `GameServer.cs:435-456` | 仅 King 可发；按目标单播/广播 |
| 12 | `ResyncCooldownSeconds` / `OnResyncRequest` | `GameServer.cs:460-474` | 8 秒冷却并转 `SnapshotRequest` |
| 13 | `DropOldSessions` | `GameServer.cs:157-171` | 同账号旧会话被踢 |
| 14 | `OnMain/OnDb` | `src/Server/Net/GameServer.Admin.cs:58-71` | 管理面跨线程排队 |
| 15 | `Room.BroadcastExcept` | `src/Server/Rooms/Room.cs:131-140` | 只序列化一次后逐 peer 发送 |
| 16 | `RoomManager.GenerateUniqueId` | `src/Server/Rooms/RoomManager.cs:69-77` | 4 位非全数字随机码 |
| 17 | `RoomManager.LeaveRoom` | `RoomManager.cs:147-181` | 房主继承（Admin→最早成员） |
| 18 | `RoomManager.Moderate` | `RoomManager.cs:184-229` | 角色权限与 kick/promote/demote |
| 19 | `AuthService.TokenLogin` | `src/Server/Auth/AuthService.cs:104-116` | 令牌查哈希 + 滑动过期 |
| 20 | `SqlitePlayerStore.Init` | `src/Server/Data/SqlitePlayerStore.cs:29-68` | 4 表 schema 与过期 session 清理 |
| 21 | `AdminHost` 安全头/CSRF | `src/Server/Admin/AdminHost.cs:79-90,129-139` | CSP 与 `X-Wbmp:1` |
| 22 | `NetClient` 令牌键 | `src/Client/Net/NetClient.cs:155-177` | 按 `host:port` 存令牌并自动登录 |
| 23 | `NetClient` 断线/重入房 | `NetClient.cs:274-287,359-377` | 记录房号并在鉴权成功后 `JoinRoom` |
| 24 | `NetPump.Update` | `src/Client/NetPump.cs:24-52` | `Poll → Pump → 重连 → UI Tick` |
| 25 | `ModMain.OnModLoad` | `src/Client/ModMain.cs:17-26` | 先装 LibResolver 再进 `Load()` |
| 26 | `WorldSync.Save/Load` | `src/Client/Mirror/WorldSync.cs:13-40` | 存档 `toZip`/读档 `loadMapFromBytes` |
| 27 | `ClickedFinal_Prefix` | `src/Client/Mirror/GameHooks.cs:456-463` | 神力捕获入口与 `InGodPower` |
| 28 | `SuppressAi_Prefix` | `GameHooks.cs:680-685` | Follower 关闭 AI 决策 |
| 29 | `SuppressFollowerDie_Prefix` | `GameHooks.cs:690-694` | Follower 关闭本地 `die()` |
| 30 | `Terraform_Prefix` | `GameHooks.cs:621-625` | Follower 自主地形被拦，仅放行 `ApplyingRemote` |
| 31 | `Fire_Prefix` / `DropLand_Prefix` | `GameHooks.cs:646-658,664-668` | 火与掉落物爆炸权威化 |
| 32 | `PassiveSim_Prefix` | `GameHooks.cs:786-861` | 被动模拟子集调用顺序 |
| 33 | `MirrorManager.Reset` | `src/Client/Mirror/MirrorManager.cs:272-289` | 入房清空映射/缓冲/基线 |
| 34 | `OnLocalGodPower` | `MirrorManager.cs:313-353` | inspection/magnet 特判与发 GodPower |
| 35 | `OnKingSpawned/FlushPendingSpawns` | `MirrorManager.cs:367-387` | spawn 延迟一帧 |
| 36 | `BroadcastSpawn` | `MirrorManager.cs:390-431` | `prepareForSave` + ActorData/SubspeciesData JSON |
| 37 | `BuildObjectRegistry` | `MirrorManager.cs:578-632` | 12 类结构对象 + Kind 冲突检查 |
| 38 | `OnKingObject` | `MirrorManager.cs:695-743` | `prepareForSave/save/getData` + 哈希变更跳过 |
| 39 | `OnSnapshotMark` / `ReplayPostSnapshot` | `MirrorManager.cs:878-910` | 切换标记与缓冲重放 |
| 40 | `OnMirror` | `MirrorManager.cs:912-1052` | 缓冲/epoch 门控/全部 Kind 分派 |
| 41 | `ApplySpawn` | `MirrorManager.cs:1087-1129` | subspecies→`loadObject` 同 id 重建 |
| 42 | `ApplyMoveBatch` | `MirrorManager.cs:1131-1165` | 追加 `current_path` 连续移动 |
| 43 | `ApplyObject` | `MirrorManager.cs:1275-1330` | 存在则 `loadCity/setData/loadData`，否则 `loadObject` |
| 44 | `ClearDanglingLinks` | `MirrorManager.cs:1443-1469` | 清 actor 对已删除元对象链接 |
| 45 | `PatchSettings` | `MirrorManager.cs:1875-1893` | `Replace + Include` 防重置/列表追加 |
| 46 | `ApplyActorResync` | `MirrorManager.cs:1895-1974` | Patch/Full、traits、profession、joinCity、stats |
| 47 | `CheckLeftFollower` | `MirrorManager.cs:2004-2017` | 离开 Follower 角色时的自愈清单 |
| 48 | `RaiseIdCounters` | `MirrorManager.cs:2121-2154` | 按各 Manager 最大 id 推进 `MapStats.id_*` |
| 49 | `Pump` | `MirrorManager.cs:2156-2246` | 全部分频与 flush 的调度顺序 |
| 50 | `SendAnimPoll` | `MirrorManager.cs:2261-2308` | 100ms 动画/任务/跳跃差分发批 |
| 51 | `SendVitals` | `MirrorManager.cs:2335-2358` | 五项体征变化标量流 |
| 52 | `TryBuildActorState` | `MirrorManager.cs:2363-2407` | Actor 字段级 Patch/Full 生成 |
| 53 | `SendActorResync` | `MirrorManager.cs:2429-2448` | 每秒 60 actor 轮转预算 |
| 54 | `SendActorRoster` / `ApplyActorRoster` | `MirrorManager.cs:2474-2517` | 30s 存活名单对账 + 缺失请求 |
| 55 | `SendLongPoll` / `RefreshStructural` | `MirrorManager.cs:2540-2585,2640-2655` | 结构扫描分频与 `onlyIfChanged` |
| 56 | `SendWorldAge` / `ApplyWorldAge` | `MirrorManager.cs:2590-2633` | 时代哈希差分与 `loadAge` |
| 57 | `StartSnapshotTransfer` | `MirrorManager.cs:2668-2693` | 快照序列化、Mark、LiveStatuses、分块入队 |
| 58 | `PumpSnapshotTransfers` | `MirrorManager.cs:2727-2751` | 每帧最多 2 块 |
| 59 | `OnSnapshotChunk` | `MirrorManager.cs:2762-2801` | 分块重组与触发加载 |
| 60 | `PumpWorldChange` | `MirrorManager.cs:2806-2827` | 换世界 1 秒稳定后 epoch++ 并发快照 |
| 61 | `RemoteMagnet` 常量/Update | `src/Client/Mirror/RemoteMagnet.cs:25-27,92-107` | 0.45s/3 格/80 单位 |
| 62 | `WbmpApi.IsAuthority/RegisterChannel` | `src/Client/Api/WbmpApi.cs:28-37,82-101` | 单机/King 权威与命名通道 |
| 63 | `PingHud.Update` RTT | `src/Client/UI/PingHud.cs:184-191` | 直接用 `TransportRttMs` 着色 |
| 64 | `PlayerCursors.Update` | `src/Client/UI/PlayerCursors.cs:122-128` | 20Hz 发送世界坐标 |
| 65 | `MultiplayerWindow` Resync 按钮 | `src/Client/UI/MultiplayerWindow.cs:468-480` | King→ForceSnapshot；Follower→RequestResync |
| 66 | `MainServerSource` 默认 | `src/Client/WorldboxMP.Client.csproj:152` | 官方默认地址（需重新构建覆盖） |
| 67 | Server TFM/依赖 | `src/Server/WorldboxMP.Server.csproj:3-31` | net10.0、LiteNetLib、SQLite/Mongo、Kestrel |
| 68 | `ModInstaller.InstallMod` | `installer/ModInstaller.cs:97-118` | 替换 Mod 目录并校验路径穿越 |
| 69 | 架构文档“Server 不模拟” | `docs/ARCHITECTURE.md:23-32` | 权威主机决定的自述 |
| 70 | 三层同步/新增配方 | `docs/wiki/Extending-the-Mod.md:34-116` | 事件/差分/30s；5 步新增同步；调试端点 |

## F. 项目专有术语/枚举速查

| 术语/枚举 | 含义 | 出处 |
|---|---|---|
| King / Owner / God King | 房间内持有世界、运行真实模拟的权威玩家；API 中叫 King，UI/文档多称 Owner | `Enums.cs:12-13`；`WbmpApi.cs:28-34` |
| Follower | 非 King 的房间成员，抑制本地 AI，只镜像世界与被动模拟表现 | `docs/ARCHITECTURE.md:25-28`；`MirrorManager.cs:267-270` |
| Intent（意向） | Follower 发往 King 的请求型镜像消息（如 GodPower、Plugin 通道）；服务端只转发给 King | `GameServer.cs:335-348` |
| `RoomRole` | `Player=0`、`Admin=1`、`King=2` | `Enums.cs:4-14` |
| `RoomVisibility` | `Public=0`（列表可见）、`Unlisted=1`（仅码可进） | `Enums.cs:17-24` |
| `MirrorKind` | 世界同步消息类别枚举 0–37（GodPower/SpawnUnit/Terrain/SimControl/…/ActorRequest） | `Enums.cs:31-183` |
| `Epoch` | 世界代际编号（byte，1–255，0=无世界），用于丢弃旧世界消息 | `Packets.cs:271-276`；`MirrorManager.cs:163-174` |
| `SnapshotMark` | King 在可靠镜像流上发的快照切换标记，负载 `TransferId + TargetId4`；其后实时消息需缓存至快照加载完 | `Enums.cs:167-173` |
| `ActorRoster` / `ActorRequest` | 30 秒存活 actor id 名单 / Follower 请求缺失 actor 重发 | `Enums.cs:175-182`；`MirrorManager.cs:2474-2528` |
| `ApplyingRemote` | 正在应用远端回放动作的标志，供钩子与第三方 Mod 区分回放与本地操作 | `MirrorManager.cs:33`；`WbmpApi.cs:39-41` |
| `InGodPower` | 神力执行期间置位，防止神力自身产生的掉落物/弹道被二次广播 | `MirrorManager.cs:35`；`GameHooks.cs:456-468` |
| `_applyingX` 标志族 | `ApplyingSpawn/_applyingMove/_applyingSlash/_applyingStatus/_applyingEquip/_applyingObject/_applyingMember/_applyingCapture/_applyingKProp/_applyingWeather/_applyingProjectile/_applyingDisaster/_applyingAnnounce/_applyingLaw/_applyingRename` 防回环 | `MirrorManager.cs:134-135,147-151,571,804` |
| `PollKind` | 标量批类别：Age=0/Health=1/Nutrition=2/Happiness=3/Stamina=4/Mana=5/Overgrowth=6 | `MirrorCodec.cs:40-51` |
| `ActorStateMode` | `Full=0` 完整 ActorData / `Patch=1` 仅变化字段 | `MirrorCodec.cs:36` |
| `MemberKind` | Kingdom=1/Religion=2/Culture=3/Language=4/City=5/Clan=6/Family=7/Army=8 | `Enums.cs:188-199` |
| `KingdomPropKind` | King=1（actor id）/Capital=2（city id）/Color=3（color id） | `Enums.cs:201-207` |
| `ObjReg` | 反射结构对象注册项（类型/Data/Manager/方法缓存） | `MirrorManager.cs:127-133` |
| `ActorRemoveKind` | 固定为 `10`；`ObjectRemove` 中表示 Actor 销毁，与结构对象 Kind 共用命名空间且禁止冲突 | `MirrorManager.cs:447-448,621-623` |
| `WBMP/4` | 当前协议连接键（ConnectKey），v2 epoch/分块；v3 多大厅/令牌；v4 事件同步/快照切换/Roster/氏族家庭军队 | `NetProtocol.cs:15-20` |
| `Lobby`（永久大厅） | 服务端配置的永远存在房间，固定 id `0000, 0001, …`；第一个进入的空大厅玩家成为 King | `RoomManager.cs:43-51,131-134` |
| 被动模拟（Passive Sim） | Follower 上替换完整 `MapBox.updateSimulation` 的视觉/移动子集 | `GameHooks.cs:786-861` |
| 自愈/对账 | `PendingStatuses/PendingMembers`、每秒 `RelinkActorsFromData`、30s `ActorRoster` 等收敛机制 | `MirrorManager.cs:1223-1505,2453-2517` |
| 晋升自愈 | Follower 成为 Owner 时 `CheckLeftFollower` 执行的 id 计数器/zone/AI/队列/弹道/链接清理 | `MirrorManager.cs:1994-2017,2121-2154` |
| `TransportRttMs` | LiteNetLib 传输层往返时延，HUD 直接显示 | `NetClient.cs:101-104`；`PingHud.cs:184-191` |
| `MainServerSource` | 构建期注入的官方服务器 origin（`BuildConfig.g.cs`） | `WorldboxMP.Client.csproj:146-166` |
| `DevRestServer` | DEBUG-only 的本地 HTTP 控制桥（8750+），主线程排空执行 | `src/Client/Dev/DevRestServer.cs:20-58` |

## G. 未验证项与待核验清单（详细版）

1. **晋升后 epoch 一致性（高优先）**：`MirrorManager.CurrentEpoch` 在 Follower 时返回 `_appliedEpoch`、成为 King 后返回 `_epoch`（`MirrorManager.cs:169-171`）；`_epoch` 仅由 `_epoch++`（King 换世界）变化，`Reset()` 也不重置 `_epoch` 或写回 `_appliedEpoch`（`272-289,2823`）。[推断] 若原 King 在 epoch≥2 时离开、Admin/最早成员晋升，新 King 以 epoch=1 广播，其他 Follower 持有 epoch≥2 会全部丢弃；需要实际双开验证并修复为“晋升时继承已应用/房间当前 epoch”。
2. **晋升瞬间是否需要重新快照**：`RoomManager.LeaveRoom` 仅改 `Role/KingId4` 并 `PushRoster`（`RoomManager.cs:170-181`）；服务端不向新 King 发 `SnapshotRequest`，新 King 直接以本地镜像世界接管。按提交 `547be84` 与 `CheckLeftFollower` 设计这是有意的，但新 King 与其它 Follower 之间可能有未收敛差异（靠 30s 对账与滚动全量慢慢修复）；未实测接管后立即操作（生成/建造/神力）是否 100% 正常。
3. **`MirrorKind.EntityState=3` 的弃用残留**：`Enums.cs:42-43` 注释说被 Move 取代；服务端仍对 Kind=3 用 `Sequenced`（`GameServer.cs:338-339`），但客户端 `OnMirror` 无 case；是否有外部工具/旧端发送未知；`GoTo=22` 注释为 reserved/unused。未验证是否有兼容包袱。
4. **`PollKind.Age=0` 分支**：`ApplyPoll` 仍处理 Age（`MirrorManager.cs:1843-1850`），但 King `SendLongPoll` 只发 `Overgrowth`（`2553-2558`）；[推断] 旧协议兼容残留。
5. **游戏内部契约不可复验**：`docs/ARCHITECTURE.md:86-123` 与 `docs/EVENTS.md` 对 `Assembly-CSharp.dll` 的声明（方法可见性、`GodPower.click_*_action`、`Actor.b6_updateAI/u10_checkSmoothMovement`、`SaveManager.currentWorldToSavedMap/toZip/loadMapFromBytes`、`Config.paused/setWorldSpeed/time_scale_asset` 等）没有随仓库提供程序集/反编译源；本文按“代码实际调用的符号”记录为[自述]，真实运行前需在目标游戏版本上验证。
6. **游戏版本适配范围**：文档称验证于 build 0.51.2（`docs/EVENTS.md:3`）；`WorldboxMP.Client.csproj` 引用 `Assembly-CSharp-Publicized.dll`；不同版本是否仍可用、哪些 hook 会 MISS 未验证（`GameHooks.cs:403,424` 等有警告分支，但没有版本矩阵）。
7. **性能与容量**：未实测每房 16 人、数百/上千单位、弱网丢包重传、快照数 MB 时的主线程卡顿时延与带宽；§8 的数字来自注释自述。`Tcp` REST 与管理面板未压测。
8. **安全性**：未做登录暴力破解、房间码枚举、管理面板 CSRF/CSP 绕过、恶意镜像包（超大 `TotalBytes`、`ActorRequest` 洪泛、畸形 JSON）测试；服务端明确不做载荷校验（`GameServer.cs:327-349`），`WbmpApi` 通道负载无限制（`WbmpApi.cs:95-101`）。
9. **Mongo 存储与官方部署**：`MongoPlayerStore.cs`（128 行）未全文精读；`deploy/deploy.sh`、`tools/make-release.sh`、`admin-ui/build.sh` 未全文精读；`admin-ui/src/wwwroot` 与 `src/Server/Admin/wwwroot` 的构建同步链路未验证。
10. **安装器与发布包**：`ModInstaller.cs` 依赖 GitHub Releases 资产名规则（NML `NeoModLoader.dll`；Mod `WorldBoxMultiplayer-*.zip` 且名字不含 `server`）（`ModInstaller.cs:51,88-91`）；未联网核实当前 Release 资产是否满足。
11. **世界存档兼容**：`WorldSync` 直接调游戏存档/读档；不同存档版本/Mod 额外数据在 Follower 端加载成功率未验证；Follower 的 `SubspeciesData` 基因组不完整（`MirrorManager.cs:413-418` TODO），仅强制 `SubSapient` 与同步 `BaseStats` 的结果是否覆盖全部游戏逻辑（如进化/突变/基因显示）未验证。
12. **客户端跨平台/运行时**：仅 Windows + Steam WorldBox + NeoModLoader 的安装说明；Mono `net48` 下 `HttpWebRequest`/TLS 细节见 `UpdateChecker.cs:26-27`；未验证其他发行渠道（如 itch/其他系统）可用性。
13. **默认官方服务器地址**：`WorldboxMP.Client.csproj:152` 的 `http://65.75.203.165:50001` 是否当前有效、是否就是 README 所述 40441 的统一入口未知；README 与 csproj 默认端口不一致，自建者应以自己的配置为准。
14. **文档漂移清单**：`docs/ARCHITECTURE.md` 仍写 net8/Mongo（实际 net10/SQLite）；`docs/EVENTS.md` 大量 `[planned]` 已在 `GameHooks.cs` 实现；`README.md` 端口 40441 与 csproj 默认 50001 不一致；`docs/ARCHITECTURE.md:68-80` 的包表未列 `PingProbe/PongReply/SnapshotChunk/ResyncRequest` 等后续包。

## H. 补充速记：同步一致性不变量与边界

为避免只记“代码怎么写”而漏掉“系统为什么还能收敛”，下面把散落在各文件中的一致性前提整理成可检查的清单：

1. **单写者不变量**：任何时刻一个房间最多有一个 `KingId4`；只有 King 客户端的真实模拟产生新的世界状态，非 King 发出的 `MirrorMessage` 只被服务端转发给 King（`GameServer.cs:340-348`）。只要这条不变量成立，服务端就不需要为世界状态加锁，也不需要合并并发写。
2. **代际不变量**：同一时刻房间里所有 Follower 的有效 `_appliedEpoch` 应等于 King 的 `_epoch`；但这条在“主机离开并提升新 King”的瞬间**没有被代码显式维护**（见 G1）。这是本附录认为最值得在自研系统里用自动化测试锁死的点。
3. **切换有序不变量**：`SnapshotMark` 与它之后的实时 `MirrorMessage` 必须走同一条可靠有序镜像流；快照块可以乱序到达（实际上仍走可靠有序），但重放时缓冲必须保持接收顺序，因为 `Move`、`Death`、`ObjectRemove` 等事件依赖先后（`MirrorManager.cs:895-910,2681-2686`）。实现上 `OnMirror` 对每条消息都新拷贝对象，避免 LiteNetLib 复用实例导致缓冲里全是最后一条包（`915-920`）。
4. **基线不变量**：King 侧的“上次发送基线”必须与某一次已发送状态对应；`ResetChangeBaselines()` 在快照开始时清空，之后的下一次扫描就会把全部对象重发一遍（`2678-2680,2530-2538`）。如果基线没被清空而接收端加载了快照，旧基线会让后续差分漏发。
5. **回环不变量**：Follower 应用远端状态时必须把对应 `_applyingX` / `ApplyingRemote` 置真，否则游戏方法内的后置钩子会把这次回放当成本地变化再次发回 King，形成回环或重复广播；代码用 flag 族 + `finally` 复位维护（`MirrorManager.cs:134-135,1508-1556`，`GameHooks.cs:456-468`）。
6. **归属不变量**：Follower 上的 Actor 使用 King 的 id，因此本地 `MapStats.id_*` 计数器不会前进；只要本地某刻要开始“产生新对象”（晋升为 King 或离开房间后单机继续玩），必须先执行 `RaiseIdCounters()` 及配套清理，否则新 id 会与既有对象冲突（`MirrorManager.cs:1994-2017,2121-2154`）。
7. **可失败边界**：所有 `ApplyX` 都对单条消息做异常保护并把失败限制在该对象上；结构对象 apply 失败计数 `ObjFailedByKind` 和日志截断（`MirrorManager.cs:130-132,1318-1327`）。这意味着“某条同步消息应用失败”不会中断整个连接，但也意味着失败只能靠 30 秒滚动全量/结构哈希基线清空来修复；在自研系统中应把失败计数与最终收敛时间做成可观测指标，而不是只写日志。
8. **消息大小边界**：`MirrorMessage.Payload` 无协议级上限，`SnapshotChunk.TotalBytes`、`PluginMsg.Data`、`SpawnMsg.ActorJson` 都由发送端决定大小；UDP 可靠分片和 LiteNetLib 的 MTU 分片会放大延迟与内存（[推断]，仓库未见显式大小限制或校验）。自研若用 UDP，建议为每个 Kind 设最大载荷与分片阈值（超过改走快照/流式通道）。

