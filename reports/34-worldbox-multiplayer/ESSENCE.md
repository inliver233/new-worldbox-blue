# 34-worldbox-multiplayer 精华提炼卡（ESSENCE）

> 每条固定五段：**机制（锚点）｜设计洞察｜可迁移模式（伪代码/接口）｜适用边界与代价｜对自研 WorldBox-like 的落点**。所有路径相对 `repos/34-worldbox-multiplayer/`。

### 精华 1：单权威主机 + 哑中继（King-Authoritative Relay）

- **机制**：房间只有一个 Owner/King 客户端运行真实 WorldBox 模拟；服务端 `OnMirror` 不解析世界状态，只按 `room.KingId4 == s.Id4` 判断：King 的 `MirrorMessage` 广播给其余成员，非 King 的消息只转发给 King（`src/Server/Net/GameServer.cs:327-349`；`docs/ARCHITECTURE.md:23-32`）。Follower 的所有世界修改入口（AI、伤害、死亡、地形、火、建造、状态、统计）被 Prefix 切断（`src/Client/Mirror/GameHooks.cs:618-702,897-909`）。
- **设计洞察**：闭源游戏不可能把模拟搬进服务端；而“单写者”天然消灭并发冲突与确定性要求——只要所有可见变化都来自同一个模拟实例，事件顺序就是世界真相，不需要解决浮点/RNG 跨端一致。代价是权威在玩家机器上：延迟等于完整往返、无服务端防作弊、主机离开需要交接。
- **可迁移模式**：
  ```
  on_recv(peer, msg):
    if peer == room.king: room.broadcast_except(peer, msg)   // authoritative event
    else:                 room.king.send(msg)                // player intent
  ```
  房间状态 `role ∈ {King, Admin, Player}`；权威判定统一封装为 `IsAuthority = !inRoom || role == King`（`src/Client/Api/WbmpApi.cs:28-37`）。
- **适用边界与代价**：适合回合/慢节奏/中低人数（服务端默认每房 16 人，`appsettings.json:24-30`）的模拟游戏；不适合竞技对抗、强反作弊或“主机离线仍在线”的公共房间。本项目无服务端世界存档，房间空即删（`src/Server/Rooms/RoomManager.cs:159-167`）。
- **对自研落点**：MVP 先做 Host-Authoritative + 中继；协议层把“意图/事件”分离并保留 `authorityId` 字段，后续可把权威从玩家 Host 平滑迁到专用服务器（同样协议，只换执行者）。

### 精华 2：通用 `MirrorMessage` 信封 + 追加式 `MirrorKind`

- **机制**：所有世界同步共用 `MirrorMessage{Kind:byte, SenderId4:string, Epoch:byte, Payload:byte[]}`（`src/Shared/Protocol/Packets.cs:267-279`）；载荷结构按 `MirrorKind` 由共享 `MirrorCodec` 编解码（`src/Shared/Protocol/MirrorCodec.cs:102-499`）；`MirrorKind` 从 0 持续追加到 37，注释逐条写语义与替代关系（`src/Shared/Protocol/Enums.cs:31-183`）。服务端不必认识大多数 Kind，新增同步点只改客户端与共享库，不改中继路由；破坏性变更靠 `NetProtocol.ConnectKey`（`WBMP/4`）握手拒绝（`src/Shared/Protocol/NetProtocol.cs:15-20`；`GameServer.cs:94-104`）。
- **设计洞察**：把“包类型爆炸”压成“一个信封 + 可扩展枚举”，是多人 Mod 这种频繁迭代场景的低摩擦协议设计；`SenderId4` 由服务端统一盖章、`Epoch` 由发送端填，兼顾身份与代际。
- **可迁移模式**：
  ```text
  wire = [kind:u8][senderId:str][epoch:u32][len:u32][payload...]
  # 新同步项：追加 kind，不改旧编号；payload 自带版本或靠握手版本拒绝旧端
  ```
- **适用边界与代价**：单层字节枚举缺少字段级版本协商；旧客户端收到未知 Kind 会静默跳过（`OnMirror` switch 无 default，`MirrorManager.cs:939-1052`）；Payload 不透明导致服务端无法做合法性/反作弊校验，也无法按 Kind 做服务端限流（除日志与快照块外的转发是一视同仁）。
- **对自研落点**：可采用“通用事件信封 + 枚举 + 每类 codec”，但自研有源码优势：给每个 Kind 加最小/最大支持版本、字段可选位与长度上限，服务端至少校验 kind 白名单/频率/目标实体合法性。

### 精华 3：快照切换标记 + 实时变更缓冲重放（Snapshot Cut-over）

- **机制**：King `StartSnapshotTransfer` 先 `ClearDanglingLinks`、`WorldSync.Save()` 生成 zip、`ResetChangeBaselines()`，然后在可靠镜像流上发 `MirrorKind.SnapshotMark`（载荷 `TransferId + TargetId4`），紧接着 `SendLiveStatuses()`，再把快照分块放 channel 1（`src/Client/Mirror/MirrorManager.cs:2668-2693`）。Follower `OnSnapshotMark` 记录 `_awaitTransferId` 并清空缓冲；`OnMirror` 在 `_awaitTransferId>=0 || _snapshotLoading` 且非重放时把后续实时消息**拷贝**存入 `_postSnapshotBuffer`（上限 50,000，复用包必须拷贝，`MirrorManager.cs:914-928,878-893`）；快照加载完成（`_appliedEpoch = _loadingEpoch`）后 `ReplayPostSnapshot` 逐条重放缓冲并置 `_replaying`（`MirrorManager.cs:846-910`）。超时 120 秒或缓冲满则 `RequestResync()`。
- **设计洞察**：快照不是“某一瞬间的静态替换”，因为序列化/传输/加载需要数秒到数十秒，期间世界仍在变化。正确性依赖“切点标记 + 事后消息暂存 + 加载完成重放”三件套；没有它，加载后的事件会被旧快照覆盖（丢更新）或早到事件作用在旧世界（错乱）。同时，快照加载用游戏平滑加载器分多帧完成，期间旧世界尚未被替换，必须等 `LocalWorldReady`（`Config.game_loaded && WorldBuiltOnce && !SmoothLoader.isLoading()`，`MirrorManager.cs:832-844`）。
- **可迁移模式**：
  ```text
  snapshot_begin(tid, target):
      epoch = current_epoch
      mark = (tid, target)             # 先于 chunks，在同一可靠有序流
      send_mark(mark)
      chunks = chunk(save_world(), 48KB, channel=1)
  on_mark(m): await_tid = m.tid; buffer.clear()
  on_live_msg(m): if await_tid>=0 or loading: buffer.append(copy(m)) else apply(m)
  on_loaded(tid, epoch): applied_epoch=epoch; for m in buffer: apply(m); await_tid=-1
  ```
- **适用边界与代价**：依赖同一可靠有序流保证 Mark 与后续实时消息的相对顺序；缓冲上限与超时是硬阈值；如果快照加载失败/很慢，Follower 会暂停应用所有镜像，体验为“卡在加载”；周期性快照因此被禁用（`MirrorManager.cs:155-159`）。`newer transferId` 取代旧传输，但旧缓冲被直接清空（`MirrorManager.cs:887-889`）。
- **对自研落点**：任何“晚加入/重连/回滚/世界切换”都该用 cut-over 协议；建议把缓冲按实体/房间分区并持久化游标；快照加载改为可并行的分片或服务端异步构建，避免阻塞实时流。

### 精华 4：分块快照独立通道 + 每帧限额

- **机制**：`NetProtocol` 常量：`ChannelCount=2`、`SnapshotChannel=1`、`SnapshotChunkSize=48*1024`（`src/Shared/Protocol/NetProtocol.cs:25-35`）；`SnapshotChunk` 每块带 `TargetId4/TransferId/Epoch/Index/Count/TotalBytes/Data`（`Packets.cs:336-355`）。服务端 `OnSnapshotChunk` 校验发送者必须是 King，广播或按 `TargetId4` 单播，并走 `SnapshotChannel`（`GameServer.cs:435-456`）。King 每帧 `PumpSnapshotTransfers` 最多提交 2 块（`MirrorManager.cs:2725-2751`）；Follower 按 `TransferId` 开新缓冲、校验 `off+len<=TotalBytes`、累计块数到达 `Count` 才触发加载（`MirrorManager.cs:2762-2801`）。只有 `Count > 6`（约 288KB）才显示进度条（`MirrorManager.cs:195-197,2780-2788`）。
- **设计洞察**：大消息若和实时包混在同一条可靠有序队列里，会让所有玩家移动/战斗延迟；独立通道在 LiteNetLib 中即独立序号/重传队列，能从传输层隔离队头阻塞。每帧限块数则把带宽让给实时流，同时用 `TotalBytes` 预分配避免重分配。
- **可迁移模式**：
  ```text
  chunk_size = 48 KiB; max_chunks_per_tick = 2; channel = "snapshot"
  only king may send chunks; server relays on snapshot lane
  receiver: transfer_id switch => allocate(total_bytes); validate range; count chunks; load when complete
  ```
- **适用边界与代价**：可靠有序 + 计数重组要求“块到达顺序严格递增”；若未来改为不可靠通道（QUIC datagram/WebRTC），需 bitmap/ACK 与重传。`TotalBytes` 由发送端填写，没有上限校验，恶意 King 可让 Follower 分配过大内存 [推断]（`MirrorManager.cs:2768-2770`）；快照压缩在主线程同步完成仍是峰值卡顿来源（`MirrorManager.cs:2668-2673`）。
- **对自研落点**：自研协议应为快照单独设 lane/优先级与配额，声明最大快照大小与块级校验（哈希/CRC）；可在服务端或独立线程压缩/切片，不要占用模拟主线程。

### 精华 5：三层同步节奏——离散事件 + 分档差分 + 30 秒对账

- **机制**：项目把同步分为明确三层（`docs/wiki/Extending-the-Mod.md:34-60`，与代码一致）：(1) **事件**——Harmony 后置钩子捕获 spawn/death/move/terrain/fire/trait/law/time/rename/结构对象/成员/捕获等离散变化；(2) **变化检测**——`100ms SendAnimPoll`（任务/强制动画/跳跃差分）、`500ms SendLongPoll`（`age_overgrowth` 标量、2s 城市/王国扫描、5s 其余元对象扫描、`WorldAge` 哈希）、`1s SendVitals + SendActorResync`（五项体征与 actor 记录补丁/全量轮转）；(3) **周期对齐**——`30s TickFullRefresh` 清结构/体征/年龄基线并发 `ActorRoster`（存活 id 名单），Follower 删除多余、`ActorRequest` 请求缺失（`MirrorManager.cs:2240-2245,2453-2528`）。
- **设计洞察**：这是对“事件不可靠 + 轮询太贵”的工程折中：离散变化追求低延迟；原地变化用时间分档摊平带宽；存在性/总量用低频全量对账兜底。关键原则是“**不发未变化数据**”（`Extending-the-Mod.md:87-89`）。它把“一致性”从一次性保证变成可收敛的系统。
- **可迁移模式**：
  ```text
  on_discrete_change(e): send_event(e)             # low latency
  every 100ms: diff_send(actor_visuals)
  every 500ms: diff_send(scalars); every 2s/5s: diff_send(meta objects)
  every 1s:  diff_send(vitals); rotate_send(actor_records, max=60)
  every 30s: reset_baselines(); send_roster(living_ids) -> peer reconciles
  ```
- **适用边界与代价**：轮询扫描是 O(实体数) 的固定开销；事件漏发导致的漂移可能在 30 秒窗口内被玩家看到；各档数值是经验值，非自适应带宽控制；每 500ms 结构 sweep 还会先 JSON 序列化再哈希（`MirrorManager.cs:710-718,2640-2653`）。`ActorRoster` 只对账“存在性”，不校验完整内容。
- **对自研落点**：非常适合自研上帝模拟：离散事件（出生/死亡/建筑完成/外交事件）+ 连续标量差分（人口/资源/幸福/年龄）+ 低频全量清单（实体 id、领土块哈希）。自研应在协议层做真正的自适应带宽控制（根据 RTT/积压降档），并给名单对账加内容哈希校验。

### 精华 6：有预算的 Actor 记录差分轮转（Patch + Rolling Full）

- **机制**：`SendActorResync` 每 1 秒从 `World.world.units.getSimpleList()` 环形游标取最多 `ResyncBatchSize=60` 个存活单位（`MirrorManager.cs:2359,2429-2448`）。每个单位：`prepareForSave()` → 序列化 `ActorData` → 剔除易变字段 `x,y,health,nutrition,happiness,stamina,mana` → 与 `_sentActorJson[id]` 逐属性 `JObject.DeepEquals` 生成 `patch`；若字段被删除/重置默认、无基线或超过 `_actorFullPeriod = max(30s, units/10)` 则发 `Full`；`statsJson` 单独用哈希判断是否需要重发（`MirrorManager.cs:2310-2407`）。新 spawn 的 actor 会在下一帧 `FlushFreshActors` 补发一次 settled 记录（`MirrorManager.cs:2409-2427`）。
- **设计洞察**：全量状态同步的带宽与实体数成正比，差分补丁把稳态带宽降为“变化字段量”；轮转把最坏瞬时突发变成常数上限（60 个/秒）；滚动全量又提供“每单位至少每 30 秒~units/10 秒被完整纠正”的单调收敛保证。三者组合才同时满足“峰值可控、稳态低、长期收敛”。
- **可迁移模式**：
  ```text
  cursor = (cursor + batch) % units.size
  for a in next batch(units, cursor, 60):
      record = serialize_stable(a)          # exclude position/vitals (own streams)
      if no baseline or field_removed(a): send Full(record)
      else if diff = changed(record, baseline): send Patch(diff)
      if stats_changed(a): attach stats
      baseline[a] = record
  ```
- **适用边界与代价**：JSON 字段补丁本身没有版本/基准序号，依赖可靠有序通道不丢不重；若一条 Patch 丢失，后续 Patch 仍相对“发送端上次基线”而非“接收端实际状态”，会持续偏差直至 30 秒滚动 Full（`_lastFullAt`，`MirrorManager.cs:2381-2402`）。全量 JSON 序列化与 `DeepEquals` 对每个单位每秒仍做一次（只对 60 个单位做），大世界 O(N) 扫描无法避免 [推断]。接收端 `PatchSettings` 必须用 `Replace + Include`（`MirrorManager.cs:1871-1893`）。
- **对自研落点**：自研不要用 JSON Patch 文本，而应用紧凑字段 id + 定长/varint 编码；协议带 `baseVersion` 让接收端检测缺口并请求全量；对连续量（生命/年龄/情绪）单独走 delta，不要把结构字段混在一起。

### 精华 7：Follower 被动模拟子集 + 写入口 Prefix

- **机制**：Follower 在 `MapBox.updateSimulation` Prefix 返回 false，按游戏原顺序只调用视觉/移动子集（`src/Client/Mirror/GameHooks.cs:786-861`），且所有会改世界的入口都用 Prefix 拦截：`Terraform_Prefix`/`Fire_Prefix`/`SuppressFollowerDie_Prefix`/`SuppressFollowerGetHit_Prefix`/`SuppressFollowerBuild_Prefix`/`SuppressUpdateStats_Prefix`/`SuppressAi_Prefix`/`AddStatus_Prefix`/`DropLand_Prefix`；仅 `ApplyingRemote` 回放神力时放行冲击反馈（`GameHooks.cs:456-463,618-702,897-909`）。同时保留 `units.update` 做移动插值、`drop_manager.update`/`projectiles.update` 做视觉飞行、`stack_effects.update` 做云/爆炸特效、`era_manager.updateEffects` 做时代暗化、`City.updateCityStatus` 做人口显示（`GameHooks.cs:802-857`）。
- **设计洞察**：在闭源游戏里，“完全不跑模拟”会让移动/动画/掉落/弹道全部冻结且灵动性差；“全跑模拟”又必然分叉。被动模拟把游戏拆成“表现子集”与“权威子集”：Follower 保留前者、切断后者，既得到流畅视觉又保证世界状态只来自 King。代价是必须枚举所有写入口并逐一验证，游戏更新会带来遗漏风险。
- **可迁移模式**：
  ```
  update_world(dt):
    if is_follower:
      update_visual_only(dt)     # interp, animation, particles, drops, projectiles (no hits)
      return SKIP_FULL_SIM
    return FULL_SIM(dt)
  ```
  并在每个修改权威状态的系统入口加 `if (!IsAuthority) return;`（自研不必用 Prefix，直接系统分组/权限位即可）。
- **适用边界与代价**：大量 Harmony patch 绑定具体方法签名，任意游戏版本变动都会断开；漏拦一个入口就会产生“Follower 本地杀死 King 仍存活单位/本地建造幽灵建筑/本地爆炸改变地形”等分叉（注释记录过人口 7 vs 2、建筑 NRE 风暴、弹道伤害双算等，`GameHooks.cs:76-95,278-292`；`MirrorManager.cs:1171-1175,1629-1633`）。被动模拟也消耗 Follower CPU（移动、掉落物、弹道、特效仍在跑）。
- **对自研落点**：自研应从一开始就划清“模拟组件（Sim）”与“表现组件（View）”，Follower 仅实例化 View；不要让 Follower 拥有任何能写权威状态的系统句柄。网络只喂“表现状态”（位置路径、动画 id、血量、弹道参数）。

### 精华 8：权威计算 stats + 补丁合并设置陷阱

- **机制**：Follower 的 subspecies 基因组不完整（`sub.save()` 同步 `saved_chromosome_data` 曾导致快照重载 duplicate key、世界被清空，已回退并留 TODO，`MirrorManager.cs:413-418`），所以 Follower 不自行 `updateStats`（`GameHooks.cs:278-283,768-774`）；King 读取每个 actor 的 `BaseStats._stats_dict`（`ReadStats`）并序列化进 `StatsJson`，Follower 直接写入 `stats[key]=value`（`ApplyStats`，`MirrorManager.cs:64-95`）。`ApplyActorResync` 对 Patch 使用自定义 `PatchSettings`：`ObjectCreationHandling.Replace`、`DefaultValueHandling.Include`（继承 `JsonHelper.read_settings` 的 Null/Missing/ContractResolver/Converters），避免 `IgnoreAndPopulate` 把未出现字段重置默认、列表追加导致 traits 翻倍（`MirrorManager.cs:1871-1893,1895-1974`）。此外 `ApplyActorResync` 还显式 `TraitTools.loadTraits`、`setProfession`（仅变更时）、`joinCity` 以恢复 setData 未同步的 live 引用/城市成员列表（`MirrorManager.cs:1928-1970`）。
- **设计洞察**：派生属性（maxHealth、速度、攻击）可以由 King 权威直接下发，避免 Follower 因隐藏状态缺失而算出错误值；但“数据字段正确”≠“运行时 live 引用正确”，还要补齐 profession、City.units 等缓存。JSON 补丁的语义必须显式定义，不能直接复用为“完整存档”设计的序列化设置。
- **可迁移模式**：
  ```text
  # 权威端
  state.stats = compute_stats(entity)
  delta = {fields changed vs baseline} + {stats if stats hash changed}
  # 接收端
  apply_fields_only(delta, replace_lists=False, include_defaults=True)
  if traits_changed: reload_traits()
  if live_refs_stale: relink_from_ids()
  ```
- **适用边界与代价**：`StatsJson` 是字符串化的 JSON 字典，冗余较大；[推断] 每 1 秒 60 个 actor 全量/补丁都会携带 stats 变化时的整张字典；权威计算让 Follower 行为显示准确，但任何影响 stats 的隐藏因子（genes/age/traits 组合）只能靠 King 推送，增加了带宽。且 `_is_sapient` 是强制置位，`genome-sync` 仍未解决（`MirrorManager.cs:413-418,1099-1107`）。
- **对自研落点**：自研可让所有端用同一份确定性公式，或直接由权威端发“最终属性”（推荐后者以简化客户端）。补丁合并不要用 JSON object merge；设计显式的 `SET/REMOVE/REPLACE_LIST` 操作码，并让客户端检测补丁版本缺口。

### 精华 9：通用结构对象注册表 `ObjReg`

- **机制**：`BuildObjectRegistry` 把 12 类宏观对象（Kind 1–9 王国/城市/战争/同盟/阴谋/宗教/文化/语言/建筑，20–22 氏族/家庭/军队）注册成 `ObjReg{Kind, ObjType, DataType, Mgr, DataField, PrepareForSave, GetData, Save, ReloadInstance, LoadData, IdGetter}`（`src/Client/Mirror/MirrorManager.cs:127-133,578-632`）。King 的 `OnKingObject` 依次 `prepareForSave?.Invoke`、`save?.Invoke`、`getData?.Invoke`/回退 `DataField`，`JsonConvert.SerializeObject(data, JsonHelper.read_settings)`，按 `(Kind,Id)` 的哈希跳过未变，发 `ObjectMsg{Kind,Json}`（`MirrorManager.cs:695-743`）。Follower `ApplyObject` 反序列化为 `r.DataType`，若 `mgr.get(id)` 已存在则用 `ReloadInstance`（Kingdom `setData`、City `loadCity`）或 `LoadData` 原地更新并 `LinkObjectRefs`；不存在则反射 `mgr.loadObject(data)` 创建（`MirrorManager.cs:1275-1330`）。注意建筑 Kind=9 重发时跳过，因为从不重发（`1301-1303`）。
- **设计洞察**：封闭游戏的元系统结构相似（都有 `*Data`、`save/getData/loadObject`、Manager 字典），反射注册表把“每种对象一套同步代码”压成数据驱动表；`Kind` 显式与 `ActorRemoveKind=10` 共用命名空间并禁止碰撞（`MirrorManager.cs:621-623`），是协议命名空间治理的细节。
- **可迁移模式**：
  ```
  registry[kind] = { type, data_type, manager, prepare_for_save, get_data, save,
                     reload: setData/loadCity, load_data, id_getter }
  send(obj): registry.find(obj.type) -> prepare/save -> data -> json -> if hash changed send(kind,json)
  apply(kind,json): data = decode; if manager.get(id): reload(existing,data) else loadObject(data); relink()
  ```
- **适用边界与代价**：反射方法名/字段名（`data`、`prepareForSave`、`loadObject`、`load2`、`leaderID` 属性等）与游戏版本强耦合；`OnKingObject` 对每个 sweep 对象都序列化 JSON 再比哈希；`ApplyObject` 用 `AccessTools.Method(mgr.GetType(),"get",[long])`、`loadObject` 等动态查找，失败只记前 20 条日志（`MirrorManager.cs:1318-1327`）。
- **对自研落点**：自研可在编译期用接口实现同样模式（`ISyncObject { Data ToData(); void ApplyData(Data); }` + 类型注册表 + 版本号），避免反射；Kind 编号预留区间（实体/元系统/插件）并做注册期冲突检查。

### 精华 10：晋升自愈——`RaiseIdCounters` 与脏状态清理

- **机制**：Follower 创建镜像对象时沿用 King 的 id，本地 `MapStats.id_*` 从未推进；晋升为 Owner（或离开房间）后若不校正，新对象会复撞已有 id。`CheckLeftFollower()` 在每帧检测到“上一帧是 Follower、现在不是”时执行：`RaiseIdCounters()`（遍历 `MapBox` 的所有 `BaseSystemManager` 字段，按其 `type_id` 找到 `MapStats.id_<type>` 并推进到 `dict` 最大 id+1；`statuses`→`id_status`，`MirrorManager.cs:2121-2154`）、`PurgeStaleZoneBuildings()`（清掉 zone 中已不在 buildings dict 的引用）、`ResetActorAi()`（对每个存活单位 `cancelAllBeh()`，清除 Follower 残留的坏 action 状态）、`PurgeDestroyQueue(buildings/units)`、`PurgeStaleSet(buildings,"occupied_buildings")`、`ClearVisualProjectiles()`（移除无 kingdom 的视觉弹道，否则全模拟首个命中检查 NRE）、`ClearDanglingLinks()`（`MirrorManager.cs:2004-2017,2022-2154`）。触发时机由 `Pump` 每帧开头与 `PassiveSim_Prefix` 中 King/idle 分支调用（`MirrorManager.cs:2158`；`GameHooks.cs:796`）。
- **设计洞察**：镜像对象是“借来的权威状态”，一旦本地要接管模拟，所有在 Follower 模式下被冻结/绕过的本地不变量（id 计数器、AI 状态机、zone/destroy 队列、弹道所有权、引用链接）都处于不一致状态。把这些差异收集成一份显式“接管清理清单”，是主机迁移正确性的关键，也是本项目提交标题 `make a promoted follower's world run cleanly` 的核心（commit `547be84`）。
- **可迁移模式**：
  ```
  on_role_change(follower -> authority):
      fix_id_allocators()        # max(id in live objects)+1 for every manager
      purge_stale_references()   # zones, destroy queues, occupied sets, links
      reset_ai_state()           # cancel mirrored actions/tasks
      drop_view_only_entities()  # visual projectiles etc.
  ```
- **适用边界与代价**：清理清单是逆向枚举游戏内部字段得来的，新增系统（如某 Manager 新字段）需同步补清；[推断] 遍历 `typeof(MapBox).GetFields()` 的反射在启动/晋升时一次性执行可接受，但若字段/`dict` 结构变化会静默跳过。`ResetActorAi` 会让晋升瞬间所有单位重新决策，[推断] 可能造成短暂行为抖动。另一个未解决风险是晋升后 `_epoch` 未对齐（见精华 3/§12.2 与笔记）。
- **对自研落点**：自研设计“权威接管”接口时，把 id 分配器、脏集合、缓存、AI 状态、渲染专用对象都做成可枚举、可重建的模块；接管时走显式 `OnBecomeAuthority()` 钩子并写自动化测试（Follower→Owner 后立即生成/删除/战斗）。

### 精华 11：自愈四件套——挂起重试、引用重链、干名单对账、全量滚动

- **机制**：消息可能早于目标到达或漏发，项目用四层机制收敛：(a) **待定重试**：`_pendingStatuses`（5 秒）、`_pendingMembers`（30 秒），每次新对象落地或每秒 `RetryPendingMembers()` 重试（`MirrorManager.cs:1223-1239,1405-1420,1566-1588`）；(b) **每秒重链**：`RelinkActorsFromData` 遍历存活单位，把 8 个 live 链接（family/clan/army/culture/religion/language/city/kingdom）对齐 `ActorData` 里的 id 并 `ClearDanglingLinks()`（`MirrorManager.cs:1422-1505`）；结构对象创建/更新后 `LinkObjectRefs` 补 `Kingdom.load2()`/`City.loadLeader()`/`LinkMeta`（`MirrorManager.cs:1333-1403`）；(c) **30 秒干名单对账**：King `SendActorRoster` 发全部存活 id；Follower `ApplyActorRoster` 删除本地不在名单中的 actor（`ApplyObjectRemove`），把缺失 id 通过 `ActorRequest` 发回；King `AnswerActorRequest` 对每个请求 `BroadcastSpawn`（每个请求最多 2000 个）（`MirrorManager.cs:2453-2528`）；(d) **滚动全量**：每个 actor 的完整记录最多每 `max(30s, units/10)` 重发一次，`TickFullRefresh` 清结构/体征/年龄基线（`MirrorManager.cs:2381-2402,2461-2469`）。
- **设计洞察**：在“事件流 + 快照”系统里，最终一致不是靠传输层可靠就能保证的——应用层失败、乱序依赖、Follower 本地 bug 都会造成漂移。自愈机制把“正确性”降级为“可收敛性”，用低频对账让系统在长期运行中自我修复。这是本项目最值得复用的工程思想之一。
- **可迁移模式**：
  ```text
  pending(msg, timeout): retry when target appears or every tick until deadline
  every 1s: relink_live_refs_from_authoritative_data(); drop_dangling_refs()
  every 30s: send_alive_id_set(); receiver: remove_strays(); request_missing_ids()
  rolling: send full record every max(30s, N/10)
  ```
- **适用边界与代价**：对账只保证“actor 存在性”，不保证每个字段内容一致（内容靠滚动全量与事件）；30 秒窗口内的漂移可见；`ApplyActorRoster` 遍历所有单位用 `ToArray()` 拷贝（`MirrorManager.cs:2496`），大世界有 GC 压力 [推断]；`AnswerActorRequest` 无速率限制，恶意 Follower 可反复请求大量 spawn（受请求上限 2000/次约束，[推断] 易被滥用）（`MirrorManager.cs:2519-2528`）。
- **对自研落点**：仓库层/服务器层做“实体存在性对账（id 集）+ 内容哈希清单（分区）+ 缺失实体补发”；给补发请求加服务端/主机端配额；对关键状态（资源、领土、人口）定期做小体积 checksum 对比，而非仅依赖事件。

### 精华 12：第三方 Mod 的“权威 SDK + 命名通道”

- **机制**：`WbmpApi` 暴露 `InRoom/IsAuthority/IsKing/IsFollower/ApplyingRemote`、`Username/RoomId/Players`、生命周期事件、`RegisterChannel(channelId, handler)`/`Send(channelId, payload)`（`src/Client/Api/WbmpApi.cs:23-101`）。通道消息编码为 `MirrorKind.Plugin` 的 `PluginMsg{Channel, Data}`；服务端只按 King 路由；`MirrorManager.OnMirror` 收到 `Plugin` 调 `WbmpApi.DispatchInternal(pm, !IsKing)`，不自动中继（`MirrorManager.cs:1039-1047`）。`PLUGINS.md` 规定：King 发送→所有 Follower `senderIsKing=true`；Follower 发送→只有 King `senderIsKing=false`，由插件在 King 校验后广播权威结果（`PLUGINS.md:76-84`）。
- **设计洞察**：主程序不理解第三方 payload，却通过“路由语义”把 King 权威模型免费借给所有插件，避免各 Mod 自造同步通道破坏一致性。`IsAuthority` 在单机也为 true，使插件只用写一个判断就兼容单机/多人，极大降低适配成本。
- **可迁移模式**：
  ```
  if (!WbmpApi.IsAuthority) return;          // 单机 or King 才改世界
  WbmpApi.Send("mymod.event", payload)       // King -> all followers
  // follower -> king: 作为 intent，king 校验后 Send 权威结果
  on_channel(payload, senderIsKing): if senderIsKing: apply(); else if IsKing: handle_request()
  ```
- **适用边界与代价**：payload 不透明、无 schema/版本/大小上限校验；通道名无命名空间隔离，仅靠约定 `<modid>.<what>`；handler 异常被捕获但错误不反馈给发送方（`WbmpApi.cs:114-122`）；Follower 发来的请求没有服务端权限/频率控制，[推断] 恶意 Mod 可向 King 发送任意大小 payload（受 UDP 分片/MTU 限制）。另外本项目 `ApplyingRemote` 只覆盖主同步层的回放标志，插件自己的回放需要自行置标志 [推断]。
- **对自研落点**：自研 Mod API 可以沿用同样的 `IsAuthority` 语义与通道路由，但应加通道作用域权限（哪些客户端可发/可收）、大小与速率限制、schema 版本、错误回执；把插件同步日志纳入可观测性。

### 附：其他值得记的工程亮点（简要点）

- **服务端单线程所有权 + 工作队列**：`GameServer` 注释与结构清楚划分 poll 线程/auth 线程/管理 Kestrel（`GameServer.cs:16-38,74-82`；`GameServer.Admin.cs:58-71`），对小型中继非常实用。
- **安全细节**：`SafeText.Clean` 防 Unity 富文本注入（`SafeText.cs:5-24`）；令牌只存 SHA-256（`AuthService.cs:124-133`）；管理面 `X-Wbmp:1` CSRF 头 + CSP（`AdminHost.cs:79-90,129-139`）。
- **可观测性**：`TxBytesByKind/TxCountByKind`（`MirrorManager.cs:2837-2845`）、`ObjSentByKind/ObjAppliedByKind/ObjFailedByKind`（`MirrorManager.cs:130-132`）、Debug 桥 `/traffic`、`/actors?deep=1`、`/meta` 让“同步是否真的跨线”可量化验证（`docs/wiki/Extending-the-Mod.md:102-116`）。
- **版本与构建**：`ConnectKey` 握手拒绝旧协议并告知对方版本（`GameServer.cs:96-104`）；`MainServerSource` 构建期注入默认服务器地址（`WorldboxMP.Client.csproj:146-166`）；Release 混淆（`193-225`）。这些对自研发布流程有借鉴意义。
