# 12-mindustry 深挖专项：网络同步、编译期实体元数据、实体组/索引与渲染缓存

> 角色：二次深挖探针（只读）。基线：`reports/12-mindustry/REPORT.md`、`APPENDIX.md`、`ESSENCE.md`、`SUMMARY.md` 与 `notes/`（均只读，未改动）。
> 仓库快照：`repos/12-mindustry`，commit `19a0f40d44514f4802a8b79770456e7e32e34da0`（2026-11-18，单 squash 提交）。
> 路径约定：本文所有 `core/...`、`server/...`、`annotations/...`、`gradle.properties` 等路径均相对 `repos/12-mindustry/`；`文件:行号` 均为该文件 1-based 行号。
> 方法：逐文件 Read / 精确 grep；**未编译、未运行、未联网**。凡源码不能直接证明的推论标 `[推断]`，无法证实的读法标“待核验”。
> 与主报告分工：主报告 §2.3/§4/§10.3/§10.4 已述“服务端权威快照 + 字段插值 + 种子同步不可靠”的高层流程；本文补**字节级协议布局、状态机与字段表、确定性的逐点证据、编译期元数据生成的完整规则、以及新发现的差异/风险点**。主报告已列出的 `EntityGroup.fixedUpdate` 未调用、`Team.setSeed(8)`、`ControlPathfinder` 跨线程、`BuildingComp.writeBase` legacy 等在此只做补充锚点与影响分析，不重复展开。

---

## 0. 范围、精读清单与术语更正

### 0.1 本专项实际精读的源码（按子系统）

| 子系统 | 主要文件（行数为文件总行数） | 说明 |
|---|---|---|
| 网络传输 | `core/src/mindustry/net/Net.java`(484)、`Packets.java`(197)、`Streamable.java`(159)、`NetworkIO.java`(254)、`ArcNetProvider.java`(638)、`NetConnection.java`(138)、`Packet.java`(41)、`WorldReloader.java`(61)、`Host.java`、`ServerGroup.java`、`ValidateException.java` | 线协议、包注册、流式传输、握手与世界流 |
| 网络逻辑 | `core/src/mindustry/core/NetServer.java`(1490)、`NetClient.java`(837)、`Logic.java`(627)、`GameState.java`(122)、`World.java`(696)、`PerfCounter.java`(116)、`ClientLauncher.java`(364)、`Renderer.java`(652) | 快照、输入校验、服务端命令、时间/性能 |
| 服务端 | `server/src/mindustry/server/ServerControl.java`(1473)、`ServerLauncher.java`(85)、`core/src/mindustry/net/Administration.java`(772)、`ui/dialogs/JoinDialog.java`（片段） | 控制台命令、配置、反垃圾、自动存档、重连 |
| 注解处理器 | `annotations/src/main/java/mindustry/annotations/` 共 18 文件 3721 行：`Annotations.java`(260)、`BaseProcessor.java`(238)、`entity/EntityProcess.java`(1070)、`entity/EntityIO.java`(363)、`remote/RemoteProcess.java`(74)、`remote/CallGenerator.java`(395)、`remote/MethodEntry.java`、`remote/SerializerResolver.java`、`util/TypeIOResolver.java`、`util/Selement.java`、`impl/StructProcess.java`(207)、`misc/LoadRegionProcessor.java`(119)、`misc/LogicStatementProcessor.java`(106)、`impl/AssetsProcess.java` | `mindustry.gen.*` 与 `LogicIO`/`ContentRegions` 等生成器 |
| 元数据 | `annotations/src/main/resources/classids.properties`（50 条）、`annotations/src/main/resources/revisions/`（43 个目录 205 个 JSON） | classId 映射与实体 revision 历史 |
| 实体/组 | `core/src/mindustry/entities/EntityGroup.java`(360)、`EntityIndexer.java`、`GroupDefs.java`、`EntityCollisions.java`(249)、`Units.java`、`entities/comp/` 49 个文件（48 个 `@Component` 类 + 工具） | 分组、ID、组件、生命周期、碰撞/物理 |
| 世界/索引 | `core/src/mindustry/world/Tile.java`、`Tiles.java`(150)、`Block.java`、`world/meta/BlockFlag.java`、`ai/BlockIndexer.java`、`game/Teams.java`、`game/FogControl.java`、`game/Team.java` | 瓦片模型、区块索引、雾 |
| 逻辑 VM | `core/src/mindustry/logic/LExecutor.java`、`LAssembler.java`、`LParser.java`、`LStatements.java`、`LUnitControl.java`、`GlobalVars.java`、`world/blocks/logic/LogicBlock.java`、`ai/types/LogicAI.java` | 游戏内脚本、每块预算 |
| 渲染/缓存 | `core/src/mindustry/graphics/FloorRenderer.java`(541)、`BlockRenderer.java`(973)、`CacheLayer.java`、`BuildingCacheLayer.java`、`Layer.java`、`LightRenderer.java`、`MinimapRenderer.java`、`Lod.java`、`ParticleRenderer.java`、`core/Renderer.java` | 分块烘焙、Layer 表、掉帧与性能计数 |
| 存档/IO 相关 | `core/src/mindustry/io/SaveIO.java`、`SaveVersion.java`、`SaveFileReader.java`、`TypeIO.java` | 与网络共用 IO 生成器 |

### 0.2 术语/文件存在性更正（重要）

任务书提到的若干名字在本仓库快照中**没有源文件**，它们是 `EntityProcess` 的生成物（构建期写入 `$buildDir/generated/sources/annotationProcessor/java/main/mindustry/gen/`，不在仓库内；`core/build.gradle:1` 把该目录加进 `sourceSets.main.java.srcDirs`）：

- `Entities`、`AddRemovable`：全仓无 `Entities.java`、无 `AddRemovable` 注解或接口。实体集合的职责由生成类 `mindustry.gen.Groups`（10 个 `EntityGroup` 字段）与 `EntityComp.add()/remove()` 注入的 `addIndex/removeIndex` 承担（`EntityProcess.java:500-512, 662-746`）。
- `Entityc`、`Syncc`、`Playerc`、`Unitc`、`Buildingc`、`Blockc` 等 `*c` 接口：由 `@Component` 抽象类经 `interfaceName()` 生成（`EntityComp`→`Entityc`、`SyncComp`→`Syncc`，规则见 `EntityProcess.java:915-921`）；`core/src/mindustry/entities/comp/SyncComp.java:12` 写 `abstract class SyncComp implements Entityc` 而仓库里搜不到 `Entityc` 源文件即为例证。
- `Groups`、`EntityMapping`、`Call`、`LogicIO`、`ContentRegions`、`Sounds`/`Musics`/`Tex`/`Icon`/`Iconc`：全部是生成类（`EntityProcess.java:663-826`、`CallGenerator.java:20-120`、`LogicStatementProcessor.java:36-95`、`LoadRegionProcessor.java:20-100`、`AssetsProcess.java:21-60`）。
- `mindustry.gen.Player`/`Unit` 等实体实现类同样是生成物；源码只有 `entities/comp/*Comp.java` 与 `@EntityDef` 声明（如 `core/src/mindustry/content/UnitTypes.java:34`：`@EntityDef({Unitc.class, Mechc.class}) UnitType mace, dagger, ...`）。

因此本专项对“实体/组/索引”的写法是：以 `EntityGroup`、`EntityComp`/`SyncComp`/`UnitComp`/`BuildingComp` 等手写组件源码 + `EntityProcess` 的生成规则还原 `mindustry.gen.*` 的语义，不虚构生成后代码的具体行号。

---

## 1. 网络子系统总览与线协议

### 1.1 分层与调用链

```
应用层        @Remote 方法（Call.xxx 静态方法，生成）
              ↓ 生成                     ↑ 生成
             XxxCallPacket (extends Packet)        （write/read/handled/handleClient/handleServer）
包与传输       Net（包注册表 id↔Class、streams、clientListeners/serverListeners、handleClientReceived/handleServerReceived）
              ArcNetProvider（ArcNet TCP+UDP 双通道，PacketSerializer 帧编解码，Ratekeeper 限速）
字节流        Arc 的 Client/Server（三线程/事件线程）→ 回调里 Core.app.post 回主线程
```

- `Net` 持有 `provider`、`packetProvs`/`packetClasses`/`packetToId`、`clientListeners`/`serverListeners`、`streams`、`currentStream`、`packetQueue`（`core/src/mindustry/net/Net.java:27-37` 附近字段；`packetQueue` 见 `Net.java:36`）。
- `ArcNetProvider` 实际是 Arc 库 `arc.net.Client/Server` 的适配层；所有网络回调都 `Core.app.post(...)` 回到主线程（`ArcNetProvider.java:84-107, 160-174`）。
- 生成类 `Call` 提供静态方法 `Call.clientSnapshot(...)` 等；每个方法构造对应 `XxxCallPacket` 并调 `net.send/sendExcept/playerConnection.send`（`CallGenerator.java:290-341`）。

### 1.2 包注册表与字节 id

`Net` 的静态块按固定顺序注册 7 个内建包，然后调用生成的 `Call.registerPackets()`（`Net.java:46-57`）：

| 顺序(id) | 包 | 父类/说明 | 优先级 | allow(server) |
|---|---|---|---|---|
| 0 | `StreamBegin` | `Packet`；流开始（id, total, type） | normal | `!server`（`Packets.java:91-119`） |
| 1 | `StreamChunk` | `Packet`；流分片（id, short len, bytes） | normal | `!server`（`Packets.java:121-142`） |
| 2 | `WorldStream` | `Streamable`；世界数据 | high（`Streamable.java:13-15`） | `!server`（`Streamable.java:18-20`） |
| 3 | `ConnectPacket` | 握手 | **high**（`Packets.java:192-194`） | 默认 true |
| 4 | `AssetRequirementStream` | `Streamable`；清单 | high | `!server` |
| 5 | `AssetStream` | `Streamable`，`incremental()=true`（`Packets.java:79-86`） | high | `!server` |
| 6 | `TextureStream` | `Streamable` | high | `!server` |

- `registerPacket(Prov<T>)` 依次 `packetProvs.add`、`packetClasses.add`、`packetToId.put(class, id)` 并返回顺序号（`Net.java:60-67`）。id 以 **byte** 传：`getPacketId()` 返回 `(byte)`、`newPacket(id)` 用 `id & 0xff` 索引（`Net.java:69-81`）。生成 C 类 `Call.registerPackets()` 也逐个 `Net.registerPacket(XxxCallPacket::new)`（`CallGenerator.java:67-68`）。
- 全仓 `@Remote` 共 166 处：163 处带参数 `@Remote(...)` + 3 处裸 `@Remote`（grep 计数；均位于 `core/src/mindustry`）。`RemoteProcess` 会为每个 `@Remote` 方法生成一个 `*CallPacket`，同名冲突时追加数字后缀（`RemoteProcess.java:53-68`），因此**包类总数约 166 + 7 ≈ 173**，离 byte id 上限 255 还有余量但已过半；`[推断]` 若考虑 Mod 或插件再注册包，需注意此硬上限与 `(byte)` 截断。
- 同名 `@Remote` 方法按 `element.toString()` 排序后生成（`RemoteProcess.java:36-37`），因此生成文件与包 id 分配由源码排序决定，但**依赖源码集合变化**，不同分支/Mod 之间不存在稳定的“协议号”概念——握手时靠 `mods` 字符串集合做“完全一致 mod 列表”校验（`NetServer.java:216-233`），而不是协议版本号。

### 1.3 PacketSerializer 帧格式（逐字节）

`ArcNetProvider.PacketSerializer.read/write`（`ArcNetProvider.java:479-626`）：

```
[ byte id ]                  // -2 表示 framework 消息，不进入包表
[ short length ]             // 未压缩载荷长度（unsigned: getShort() & 0xffff）
[ byte compression ]         // 0=不压缩；1=LZ4
[ payload: length 字节（压缩时为 LZ4 块，压缩后实际长度 = 帧剩余字节） ]
```

- **写**（`ArcNetProvider.java:548-586`）：包先 `pack.write(writes.get())` 写进 ThreadLocal 的 `decompressBuffer`（`ByteBuffer.allocate(32768)`，`ArcNetProvider.java:483-485`），取 `temp.position()` 作 `length`；`if(length < 36 || pack instanceof StreamChunk)` 写 `0` + 原文，否则写 `1` + `LZ4Factory.fastestInstance().fastCompressor().compress(...)`。
- **读**（`ArcNetProvider.java:492-546`）：`id = byteBuffer.get()`；`id == -2` 走 `readFramework`；否则 `Net.newPacket(id)` → `packet.allow(net.server())` 不通过就 `throw new RuntimeException("Invalid packet type for endpoint: ...")`（`ArcNetProvider.java:513`）；`length = getShort() & 0xffff`；`compression = get()`；0 则拷贝 `length` 字节到 `decompressBuffer` 后 `packet.read(reads.get(), length)`，并把外层 `byteBuffer.position` 前进 `buffer.position()`；1 则 `LZ4SafeDecompressor.decompress(byteBuffer, position, compressedLength, buffer, 0, length)`，再 `packet.read(reads.get(), length)`，外层前进 `compressedLength`。
- **`Packet.read(Reads, int length)` 默认实现只是 `read(read)`**（`Packet.java:29-31`）。生成 `*CallPacket` 把两者的分工倒过来：`read(Reads, int LENGTH)` 只做 `DATA = READ.b(LENGTH)` 截取整段字节（`CallGenerator.java:163`），真正反序列化延迟到 `handled()` 里用静态 `BAIS/READ` 再读一遍（`CallGenerator.java:167-183`；`Packet.java:8-11`）。
  - 这意味着**每收到一个 `CallPacket` 都会做一次 `byte[]` 拷贝**（`DATA = READ.b(LENGTH)`），但读取（字段反序列化）推迟到真正处理时，便于客户端加载期把未处理包整体塞进 `packetQueue`（见 1.4）。
  - `read(Reads, int length)` 里 `Reads.b(int)` 的分配上限、以及 `ByteArrayInputStream` 的静态复用，是线程不安全的（网络线程读 → 主线程 `handled()`）；源码中读包只在主线程回调中执行（`ArcNetProvider` 用 `Core.app.post`），所以共享静态 `BAIS/READ` 才安全（`[推断]`：若未来改为网络线程直接处理会立刻数据竞争，见 `CallGenerator.java:172` 静态字段 + `Packet.java:10-11`）。
- **framework 消息**（`ArcNetProvider.java:588-633`）：`id=-2` 后跟 1 字节子类型：0=`Ping`（int id + 1 字节 isReply）、1=`DiscoverHost`、2=`KeepAlive`、3=`RegisterUDP`（int connectionID）、4=`RegisterTCP`（int connectionID）。这些由 ArcNet 内部处理（`Ping`/`KeepAlive` 维护连接与延迟，`RegisterUDP/TCP` 建立 TCP→UDP 关联）。
- **缓冲与限速**：客户端 `new Client(16384, clientReadBufferSize=25_000, serializer)`（`ArcNetProvider.java:30, 64`）；服务端 `new Server(clientReadBufferSize + 16_000 = 41_000, 16384, serializer)`（`ArcNetProvider.java:112-113`，注释称多给写入缓冲留 16KB 余量）。`server` 收到连接时若 `server.getConnections().length > playerLimitCache` 或 IP 在 DoS 黑名单则直接 `close`（`ArcNetProvider.java:128-136`）。每个连接 `packetRate.allow(3000, packetSpamLimit)`（默认 300 包/3s）超限 → `connection.close` + `k.blacklist()`（`ArcNetProvider.java:165-170`；`Administration.java:549`）。UDP 反序列化错误由客户端 `clientUdpErrorRate.allow(5000, 5)` 容忍 5 次/5s（`ArcNetProvider.java:44, 68-75`）。服务端处理某连接的单包异常：2 秒内第二次则 `connection.close(DcReason.error)`，否则仅记录（`ArcNetProvider.java:176-188`）。
- `core/src/mindustry/net/ArcNetProvider.java:39-40` 的两个 LZ4 实例是静态单例：`fastCompressor` / `safeDecompressor`。压缩阈值 36 字节的经验值；`StreamChunk` 明确不压缩（因为流数据自身在流层已 zlib 压缩，见 1.6）。

### 1.4 包优先级、客户端加载期队列与端点过滤

`Packet` 的三个优先级常量（`Packet.java:15-20`，与 `Annotations.PacketPriority` 的 `low/normal/high` 对应，`Annotations.java:189-196`）：

| 常量 | 值 | 语义（客户端） | 语义（服务端 `handleServerReceived`） |
|---|---|---|---|
| `priorityLow` | 0 | 客户端未 `clientLoaded` 时**直接丢弃**（不入队） | 连接 `!hasConnected` 时**直接丢弃** |
| `priorityNormal` | 1 | 未加载时入 `packetQueue`，`setClientLoaded(true)` 时回放 | 未连接时丢弃 |
| `priorityHigh` | 2 | 永远立即处理（即使加载中） | 未连接也处理（握手/资产协商所需） |

- 客户端逻辑（`Net.java:284-335`）：`StreamBegin`/`StreamChunk` 走流分支；其它包 `int p = object.getPriority(); if(clientLoaded || p == priorityHigh) { 监听器或 object.handleClient() } else if(p != priorityLow) packetQueue.add(object);`
- `setClientLoaded(true)` 回放 `packetQueue` 并 `clear()`（`Net.java:148-159`）。`NetClient.worldDataBegin` 在加载世界前先 `setClientLoaded(false)`（`NetClient.java:481-497`），`finishConnecting()` 再打开（`NetClient.java:702-711`）。因此世界/资产流期间到达的普通包会被缓存到加载结束；`streamBegin` 在加载期仍立即处理（由 `handleClientReceived` 的独立分支先行，不经优先级判断）。
- 服务端逻辑（`Net.java:340-368`）：`if(!object.allow(true)) return;` → `if(connection.hasConnected || priority == priorityHigh) object.handled(); 监听器或 object.handleServer(connection)`。注意：**连接建立前到达的 Normal/Low 包不会被排队**，而是直接忽略（这与客户端不同，且没有日志）。
- 端点方向过滤：`Packet.allow(boolean server)` 默认 `true`（`Packet.java:25-27`）；`packet.allow(net.server())` 在反序列化后立刻检查（`ArcNetProvider.java:513`），`handleClientReceived`/`handleServerReceived` 入口又各检查一次（`Net.java:285, 341`）。生成包的 `allow` 规则见 4.7 与 part2 §6.5：`targets=client`（默认，由服务端发往客户端）→ `allow(server)` 返回 `server`；`targets=server`（由客户端发起）→ `!server`；`targets=both` 不生成覆盖（两边都允许）。
- 生成的 `handleServer` 固定以 `con.player` 作为第一个参数，并在开头 `if(con.player == null || con.kicked) return;`（`CallGenerator.java:371-380`），客户端无法伪造发送者身份；`handleClient` 没有该前缀。

### 1.5 异常策略：ValidateException 静默

- `Net.handleServerReceived` 整个包分发包在 `try/catch` 中：捕获 `ValidateException` 只 `debug("Validation failed for '@': @", e.player, e.getMessage())` 并忽略；捕获 `RuntimeException` 时若 `e.getCause() instanceof ValidateException` 同样忽略，否则重新抛出（`Net.java:344-367`）。
- 业务约定：服务端校验失败时应 `throw new ValidateException(player, "...")`。这样“业务方法即校验”，失败自动中止本次处理且不返回给客户端。`CallGenerator` 生成的服务端处理器特意在 `__forward` 之前调用目标方法，使 `ValidateException` 传播到这里从而**阻止转发**（`CallGenerator.java:382-390` 注释：“execute the relevant method before the forward / if it throws a ValidateException, the method won't be forwarded”）。
- 其它未捕获异常：`handleServerReceived` 直接抛出 → 由 `ArcNetProvider` 回调的 `catch(Throwable)` 处理（`ArcNetProvider.java:176-188`，两次/2s 断开）；客户端 `handleClientReceived` 由 `ArcNetProvider` 回调 `catch(Throwable) → net.handleException(e)`（`ArcNetProvider.java:99-106`，`Net.java:87-96` → `showError`）。
- 值得注意的设计后果：`ValidateException` 分支在 `object.handled()` **之后**才捕获，此时 `DATA` 已被读出，连接状态保持正常，只是该次调用被丢弃；这相当于“无声的拒绝服务面”——恶意客户端重复发被拒包只会计数 packetRate，不会在业务层留痕（`[推断]`）。

### 1.6 流式传输：StreamBegin / StreamChunk / IncrementalStream

`Streamable`（`Streamable.java:9-159`）：

- 字段只有 `transient ByteArrayInputStream stream`（`Streamable.java:10`）。
- `getPriority() = priorityHigh`、`allow(server) = !server`、`incremental()` 默认 false（`Streamable.java:12-25`）；子类 `AssetStream` 覆盖为 true（`Packets.java:79-86`）。
- `StreamBuilder`（`Streamable.java:27-83`）：`id/type/total`、`ByteArrayOutputStream stream`、`incremental`、`IncrementalStream incrementalStream`、`received`；`add(bytes)` 累加 `received` 并写入 `stream` 或 `incrementalStream`；`isDone() => received >= total`；`progress() = (float)received / total`；`build()` 用 `Net.newPacket(type)` 创建目标 `Streamable` 并包上 `ByteArrayInputStream`。
- `IncrementalStream`（`Streamable.java:86-158`）：`LinkedBlockingQueue<byte[]>` + `volatile isClosed/isFinished` + 静态哨兵 `closedSignal = new byte[0]`。
  - `add(bytes)`：若已关闭/已完成或空数组则忽略。
  - `read(b, off, len)`：`queue.take()` 阻塞取块；遇到 `closedSignal` 时把哨兵放回队列；`isFinished` 则返回 `-1`（EOF），否则 `throw ClosedChannelException`（立即关闭语义）。
  - `finish()`：`isFinished=true; queue.add(closedSignal)`，允许读完余量再 EOF；`close()`：`isClosed=true; queue.clear(); queue.add(closedSignal)`，后续读即抛异常。
  - 这是一个“生产者=主线程 `handleClientReceived` 的 `builder.add`，消费者=独立 daemon 线程”的单生产者单消费者管道；`NetClient` 在 `StreamBegin` 监听器里对 `AssetStream` 专门起 `Threads.daemon` 线程调用 `NetworkIO.loadAssets(data.incrementalStream)`，完成后 `Core.app.post(Call::requestWorld)`（`NetClient.java:187-214`）。
- 发送端 `NetConnection.sendStream(Streamable)`（`NetConnection.java:108-129`）：`begin.total = stream.stream.available(); begin.type = Net.getPacketId(stream); send(begin, true);` 然后按 `maxTcpSize = 1100`（`core/src/mindustry/Vars.java:171`）切块，每块包成 `StreamChunk{ id=begin.id, data=bytes }` 经**可靠 TCP** 发送。`sendStreamAsync(stream, data)` 默认实现直接同步调用 `sendStream`（`NetConnection.java:98-106`）。
- `StreamBegin` 有 `private static int lastid` 生成自增 id（`Packets.java:92-99`），因此在同一进程内 `id` 唯一；服务端发送时 `sendStream` 用的是新建 `StreamBegin` 实例的默认 id，再把它作为 `StreamChunk.id`（客户端 `streams` map 以 id 为键，`Net.java:291-321`）。
- 客户端聚合逻辑：`StreamBegin` 时 `streams.put(b.id, currentStream = new StreamBuilder(b, ((Streamable)Net.newPacket(b.type)).incremental()))`；`StreamChunk` 时若找不到 builder 抛异常（`"Received stream chunk without a StreamBegin beforehand!"`），`builder.add(c.data)`，`ui.loadfrag` 更新进度，`netClient.resetTimeout()`；`isDone()` 时移除并：非增量流 → 递归 `handleClientReceived(builder.build())`（触发 `WorldStream` 监听器），增量流 → `incrementalStream.finish()`（`Net.java:291-321`）。
- 压缩是“双层”的：世界流/资产流在流层用 `FastDeflaterOutputStream` 压缩（`NetServer.java:547-550` 的 `sendWorldData`、`sendAssetRequirements`、`requestAssets`），客户端用 `InflaterInputStream` 解压（`NetClient.java:149-156`）；`StreamChunk` 又在 `PacketSerializer` 里豁免 LZ4（`ArcNetProvider.java:570`）。普通 `CallPacket` 则只做 LZ4（载荷 ≥36B）。`TextureStream` 走 `NetworkIO.packTexture`（`writeUTF(name)+int length+png`，`NetworkIO.java:178-185`），客户端 `TextureStream` 监听器直接读 `data.stream`（`NetClient.java:168-185`）。

---

## 2. 连接生命周期与握手

### 2.1 NetConnection 状态与字段表

`NetConnection`（`core/src/mindustry/net/NetConnection.java:13-138`）是所有连接（服务端视角的连接与客户端单连接代理）的基类；`ArcNetProvider.ArcConnection` 继承它并持有 Arc 的 `Connection`（`ArcNetProvider.java:401-470`）。

| 字段 | 类型 | 初值/语义 | 锚点 |
|---|---|---|---|
| `address` | `final String` | 远端 IP | `NetConnection.java:14` |
| `uuid` / `usid` | `String` | 默认 `"AAAAAAAA"`；握手填真实值 | `:15` |
| `mobile`, `modclient` | boolean | 移动端标记 / 版本=-1 的 mod 客户端 | `:16` |
| `player` | `@Nullable Player` | `ConnectPacket` 校验通过后创建并赋值，`connectConfirm` 时 `add()` | `:17`，`NetServer.java:293-312, 992-1028` |
| `kicked` | boolean | `kick(...)` 置位并 `kickDisconnect()` | `:18, 69-88` |
| `connectTime` | long | 连接建立时刻（`ConnectPacket` 时刷新） | `:21`，`NetServer.java:170` |
| `lastReceivedClientSnapshot` | int | 最近处理的 input 快照 id，初值 -1 | `:23` |
| `lastReceivedClientTime` | long | 上次快照时刻 | `:25` |
| `rejectedRequests` | `Seq<BuildPlan>` | 本批被拒建造请求去重（每快照清空） | `:27`，`NetServer.java:841` |
| `chatRate`, `packetRate` | `Ratekeeper` | 聊天 2s/`chatSpamLimit`；包 3s/`packetSpamLimit` | `:29-31` |
| `localEntities` | `Seq<Syncc>` | 只发给该玩家的实体（标签等） | `:33` |
| `hasConnected`, `hasBegunConnecting`, `determiningAssets`, `receivingAssets`, `hasDisconnected` | boolean | 握手状态位（源码自注 `//TODO: refactor to state enum`） | `:35-36` |
| `viewX/viewY/viewWidth/viewHeight` | float | 客户端最近上报的视口 | `:37` |

状态位含义（从 `NetServer` 的 `ConnectPacket`/`requestAssets`/`requestWorld`/`connectConfirm` 使用点归纳）：

```
新连接:  全部 false
ConnectPacket 通过校验: hasBegunConnecting = true
  ├─ state.data.hasExternalAssets(): determiningAssets = true, receivingAssets = false, hasConnected = false → 发 AssetRequirementStream
  │     requestAssets(ids):        determiningAssets = false, receivingAssets = true
  │     requestWorld():            receivingAssets = false → sendWorldData → sendStream(WorldStream)
  └─ 否则:                         直接 sendWorldData
客户端收到 WorldStream 并 loadWorld 后: post Call.connectConfirm
服务端 connectConfirm:  player.add(); hasConnected = true; ...（MOTD、PlayerJoin、立即重生）
```

服务端每个 `@Remote` 包在 `hasConnected` 为 true 前都会被 `handleServerReceived` 忽略（除 high 优先级外，见 1.4）。`ConnectPacket` 与 `requestWorld`/`requestAssets`/`connectConfirm` 都是服务器监听/高优先级（`Packets.java:192-194`；`NetServer.java:953, 963, 992`）。

### 2.2 服务端握手校验链（`NetServer.java:140-328`）

按源码顺序（每个失败分支都有 `con.kick(...)` + `return`）：

1. `Connect` 监听（`NetServer.java:140-150`）：IP 黑名单/子网黑名单/Steam 封禁 → `kick(KickReason.banned)` 或 Steam 自定义文本。
2. `ArcNetProvider` 的 `connected` 回调（`ArcNetProvider.java:128-143`）：连接数超 `playerLimitCache` 或 IP 在 DoS 黑名单 → 直接关闭。
3. `ConnectPacket` 监听（`NetServer.java:158-328`）：
   - `if(con.kicked) return;`；若 `con.address` 以 `"steam:"` 开头，用地址后半段覆盖 `packet.uuid`（`NetServer.java:159, 161-163`）；`Events.fire(new ConnectPacketEvent(con, packet))` 给插件改包机会（`:165`）；`con.connectTime = Time.millis()`（`:167`）。
   - IP/子网封禁、`con.kicked`、`!con.isConnected()` → return（`:171`）。
   - `admins.checkUuidChanges(con.address, packet.uuid)` → 3 小时内 UUID 变更超 10 次（默认，`Administration.java:550-551`）→ 记日志 + `kick(banned)`（`NetServer.java:173-176`）。
   - `con.hasBegunConnecting` 已为 true → `kick(idInUse)`（防重复握手，`:179-181`）；`PlayerInfo info = admins.getInfo(uuid)`（`:184`）；`con.hasBegunConnecting = true; con.mobile = packet.mobile;`（`:186-187`）。
   - `packet.uuid == null || packet.usid == null` → `kick(idInUse)`（`:189-191`）。
   - UUID 被 ban 或名字被 ban（`isIDBanned`/`isNameBanned`）→ `kick(banned)`（`:195-197`）。
   - `Time.millis() < admins.getKickTime(uuid, address)` → `kick(recentKick)`（`:200-202`）。
   - `playerLimit > 0 && Groups.player.size() >= playerLimit && !isAdmin` → `kick(playerLimit)`（`:205-207`）。
   - mod 兼容：`extraMods = packet.mods.copy(); missingMods = mods.getIncompatibility(extraMods)`（`:210-211`）；任一非空 → 拼接 Missing/Unnecessary 文本 `kick(text, 0)`（`:213-225`）。
   - 白名单（`admins.isWhitelisted(uuid, usid)`，`:228`）：不通过则写 `info.adminUsid = usid; info.lastName = name; info.id = uuid; admins.save();`（`:229-232`），`Call.infoMessage(con, "You are not whitelisted here.")` + 控制台提示 + `kick(whitelist)`（`:233-236`）。
   - 版本类型/自定义客户端：`versionType == null || ((version == -1 || !versionType.equals(Version.type)) && Version.build != -1 && !admins.allowsCustomClients())` → `kick(typeMismatch / customClient)`（`:239-241`）。
   - `preventDuplicates = headless && admins.isStrict()`（`:244`）：在线同名（去颜色、trim、忽略大小写）→ `kick(nameInUse)`（`:247-249`）；在线已有同 uuid 或同 usid 的玩家 → `con.uuid = packet.uuid; con.kick(idInUse)`（`:252-255`）；遍历 `net.getConnections()` 里其它同 uuid 的 `otherCon` → 同样踢（`:257-262`）。
   - `packet.name = fixName(packet.name)`（`:267`）：去首尾空白、去 `\n`/`\t`、处理颜色标签（`[` 开头且下一字符非 `[` 的片段交给 `checkColor` 剥离非法/透明色）、按 UTF-8 字节数截断到 `maxNameLength = 40`（`NetServer.java:1261-1283`；`Vars.java:113`）；空名 → `kick(nameEmpty)`（`:269-271`）。
   - `locale == null` → 默认 `"en"`（`:274-277`）。
   - `admins.updatePlayerJoined(uuid, ip, name)`（`:280`）。
   - 版本比较：`packet.version != Version.build && Version.build != -1 && packet.version != -1` → 比较大小 `kick(serverOutdated / clientOutdated)`（`:282-284`）；`packet.version == -1` → `con.modclient = true`（`:287-289`）。
   - `Player player = Player.create()`（`:291`），填 `admin`（UUID/USID or Steam 管理员）、`con/usid/uuid/mobile/name/locale/color`（`:292-300`）；给非管理员但 `info.admin` 为 false 的写 `info.adminUsid`（`:302-304`）；试写 `player.write(outputBuffer)` 失败 → `kick(nameEmpty)`（`:307-312`）；`con.player = player`（`:315`）；`player.team(assignTeam(player))`（`:318`）；`sendWorldAndAssets(player)`（`:320`）；`platform.updateRPC()`（`:322`）；`Events.fire(new PlayerConnect(player))`（`:324`）。

这段校验链覆盖：封禁/IP/子网/UUID 变更/重复连接/版本/Mod/白名单/管理员/严格模式重名查重/名称清洗。值得注意的是 **mod 兼容采用“完全相等集合”**：额外 mod 与缺失 mod 都拒绝（`NetServer.java:210-225`），且比较发生在白名单/版本检查之前。

### 2.3 ConnectPacket 字段与 CRC 读写不对称（快照差异点）

`Packets.ConnectPacket` 字段：`version:int`, `versionType:String`, `mods:Seq<String>`, `name/locale/uuid/usid:String`, `mobile:boolean`, `color:int`（`Packets.java:144-152`）。字符串用 `TypeIO.writeString`（1 字节存在标志 + `str`，`TypeIO.java:1241-1257`）。

- **write**（`Packets.java:154-172`）顺序：
  1. `buffer.i(version)`；`writeString(versionType)`；`writeString(name)`；`writeString(locale)`；`writeString(usid)`；
  2. `byte[] b = Base64Coder.decode(uuid); buffer.b(b);`（16 字节 raw）
  3. `CRC32 crc = new CRC32(); crc.update(Base64Coder.decode(uuid), 0, b.length); buffer.l(crc.getValue());` —— **写入 8 字节 CRC32**（`Packets.java:160-164`）
  4. `buffer.b(mobile ? 1 : 0)`；`buffer.i(color)`；`buffer.b((byte)mods.size)`；逐项 `writeString(mod)`。
- **read**（`Packets.java:175-190`）顺序：
  1. 5 个 `i`/`readString`；
  2. `byte[] idbytes = buffer.b(16); uuid = Base64Coder.encode(idbytes);`
  3. **直接 `mobile = buffer.b() == 1;`**，没有 `buffer.l()` 跳过 CRC（`Packets.java:183-189`）；随后 `color = buffer.i(); int totalMods = buffer.b();` 再读 mods。
- 全仓 grep `crc`/`CRC32` 仅在 `Packets.java:160, 162, 163`（write 内）出现，没有任何 read 端对应调用。

**影响分析（`[推断]`，需运行/上游对照核验）**：按 Java 大端写入，`crc.getValue()` 作为 8 字节 long 高 4 字节为 0。若 read 端不消费这 8 字节，则 `mobile` 读到第 1 个 0 字节（false），`color` 读到 CRC 高 4 字节（0 或低 32 位的高位），`totalMods` 读到 CRC 中某字节（可能很大）→ 随后 `readString` 循环很可能越过缓冲末尾并抛异常或把后续字节错位解析。若真如此，标准客户端无法完成连接；因此存在两种可能：(a) 本快照中的 `ConnectPacket.read` 相对 `write` 缺失了 `buffer.l()` 是快照自身的缺陷/被删改；(b) 某处（如 Arc 的 `Reads.b(int)` 或框架预处理）做了补偿（未在源码中找到）。**本文只陈述“本快照源码读写不对称”这一可验证事实**；任何依赖该包的联机行为都应以实际构建产物核验（见 §12 待核验清单）。同类检查还发现 `BuildingComp.writeBase/readBase`、`TypeIO` 等均有版本兼容的对称读写，唯独此处不对称。

### 2.4 资产协商（按需、哈希寻址、增量流）

若 `state.data.hasExternalAssets()` 为 true（地图/Mod 带外部资产）：

1. 服务端 `sendAssetRequirements(player)`（`NetServer.java:538-544`）：`mainExecutor.submit` 后台把 `state.data.getAllExternalAssets()` 写成 `FastDeflaterOutputStream` 流向 `AssetRequirementStream`；格式为 `int count` + 每项 **32 字节** `asset.byteHash`（`NetworkIO.java:120-131`，缺 hash 直接 `RuntimeException("Invalid asset (missing hash)")`）。服务端 `sendStreamAsync`（默认同步实现，`NetConnection.java:98-106`）。
2. 客户端 `AssetRequirementStream` 监听器（`NetClient.java:156-166`）：`readRequiredAssets`（`NetworkIO.java:135-148`）用 `DataAssetCache.encodeHash(bytes)` 编码为字符串，逐项查 `assetCache.has(...)`，收集缺失下标 `ShortSeq missing`，`Call.requestAssets(missing.toArray())`（`[推断]`：若没有缺失资产也会发送空数组，因为这里未做 `missing.isEmpty()` 分支；服务端 `requestAssets` 对 `ids.length == 0` 直接 `sendWorldData`，`NetServer.java:970-974`，语义等价，只是多一次往返）。
3. 服务端 `requestAssets(Player, short[] ids)`（`NetServer.java:961-990`）：检查状态位（必须 `hasBegunConnecting && determiningAssets && !receivingAssets && !hasConnected`）→ `determiningAssets = false; receivingAssets = true;` → 空 ids 直接 `receivingAssets=false; sendWorldData`；否则校验 `id ∈ [0, allAssets.size)` 并用 `Bits` 去重，后台线程 `NetworkIO.writeAssets`（`int count` + 每项 `int len` + `bytes`，`NetworkIO.java:150-162`）写入 `AssetStream`（增量流）。
4. 客户端收到 `StreamBegin` 类型为 AssetStream：显示进度条 + 起 daemon 线程 `NetworkIO.loadAssets(data.incrementalStream)`（`int count` + 逐项 `int len`+bytes → `assetCache.add(bytes)`，`NetworkIO.java:164-176`；`ClosedChannelException` 被吞掉），完成后 `Core.app.post(Call::requestWorld)`（`NetClient.java:187-214`）。
5. 服务端 `requestWorld(Player)`（`NetServer.java:955-960`）：状态位检查（`hasBegunConnecting && !determiningAssets && receivingAssets && !hasConnected`）→ `receivingAssets=false; sendWorldData(player)`。
6. 还有一条“运行期贴图”通道：`NetServer.sendTexture/removeTexture`（`NetServer.java:558-589`）打包成 `TextureStream`（`writeUTF(name)+int len+png`，空数据表示删除；`NetworkIO.java:178-185`）发送给单人或所有客户端；客户端 `TextureStream` 监听器读入后 `state.data.addTexture/removeTexture`（`NetClient.java:168-185`）。

### 2.5 WorldStream 的字段布局（`NetworkIO.writeWorld/loadWorld`）

`NetServer.sendWorldData(player)`（`NetServer.java:547-553`）在**主线程**序列化（注释/调试输出打包字节数），写成 `FastDeflaterOutputStream` 后 `sendStream(new WorldStream(), stream)`。`NetworkIO.writeWorld(Player player, OutputStream os)`（`NetworkIO.java:30-75`）按顺序写：

| 序 | 内容 | 写 | 读（`loadWorld`，`NetworkIO.java:77-116`） |
|---|---|---|---|
| 1 | 数据补丁 | `writer.writeDataPatches(stream, false)`（`NetworkIO.java:48`） | `writer.readDataPatches(...)` + `content.setTemporaryMapper(null)`（`:82, 115`） |
| 2 | 规则 | `stream.writeUTF(JsonIO.write(state.rules))`（`:51`） | `state.rules = JsonIO.read(Rules.class, stream.readUTF())`（`:84`） |
| 3 | 本地化 | `stream.writeUTF(JsonIO.write(state.mapLocales))`（`:52`） | `state.mapLocales = ...`（`:85`） |
| 4 | 地图 tags | `writer.writeStringMap(stream, state.map.tags)`（`:53`） | `state.map = new Map(writer.readStringMap(stream))`（`:86`） |
| 5 | 波次 | `writeInt(state.wave)`（`:55`） | `state.wave = readInt()`（`:88`） |
| 6 | 波次计时 | `writeFloat(state.wavetime)`（`:55`） | `state.wavetime = readFloat()`（`:89`） |
| 7 | **逻辑 tick** | `writeDouble(state.tick)`（`:56`） | `state.tick = readDouble()`（`:90`） |
| 8 | **随机种子** | `writeLong(rand.seed0)`、`writeLong(rand.seed1)`（`:57-58`） | 读回 `GlobalVars.rand.seed0/seed1`（`:91-92`） |
| 9 | 玩家 id | `writeInt(player.id)`（`:60`） | `Groups.clear(); int id = readInt(); player.reset(); player.read(read); player.id = id; player.add();`（`:96-101`） |
| 10 | 内容头 + 地图 | `writer.writeContentHeader(stream)`、`writer.writeMap(stream)`（`:63-64`） | `readContentHeader`、`readMap`（`:105-106`） |
| 11 | 实体映射 | `writer.writeEntityMapping(stream)`（`:66`） | 由 `readEntities` 内部读（`SaveVersion.java:449-458, 533-550`） |
| 12 | 队伍方块 | `writer.writeTeamBlocks(stream)`（`:67`） | 同上 |
| 13 | 世界实体 | `writer.writeWorldEntities(stream, state.rules.fog ? u -> !u.inFogTo(player.team()) : null)`（`:68`） | 同上 |
| 14 | 标记 | `writer.writeMarkers(stream)`（`:70`） | `readMarkers`（`:108`） |
| 15 | 自定义块 | `writer.writeCustomChunks(stream, true)`（`:71`） | `readCustomChunks`（`:109`） |

- `writeWorld` 开头在战役模式还会把当前已解锁且 `techNode != null` 的 `UnlockableContent` 写入 `state.rules.researched`（`NetworkIO.java:33-44`）。
- 读完后：`Groups.all.each(e -> netClient.addRemovedEntity(e.id())); Groups.unit.each(e -> netClient.addRemovedEntity(e.id()));`（`NetworkIO.java:111-112`，详见 §3.5 墓碑集合语义）。
- 世界流是**每个玩家独立序列化**的（`writeWorld(player, ...)`），FoW 下实体过滤按玩家队伍调用 `u.inFogTo(player.team())`；也就是说“进服”和“/sync”都会向该玩家重发一份完整世界（没有增量），这也是 `/sync` 需要 5 秒冷却的原因之一（`NetServer.java:510-524`）。

### 2.6 客户端加载与 `finishConnecting`

- 客户端 `worldDataBegin`（`@Remote(variants = Variant.both)`，`NetClient.java:481-497`）：`Groups.clear(); netClient.removed.clear(); logic.reset(); connecting=true; net.setClientLoaded(false); ui.loadfrag.show("@connecting.establish");` 并提供取消按钮 `ui.join.hide()`+`disconnectQuietly()`。
- 客户端 `WorldStream` 监听器（`NetClient.java:149-154`）：`Log.info("Received world data: @", ...)` → `NetworkIO.loadWorld(new InflaterInputStream(data.stream))` → `finishConnecting()`。
- `finishConnecting()`（`NetClient.java:702-711`）：`state.set(State.playing); connecting=false; ui.join.hide(); net.setClientLoaded(true); Core.app.post(Call::connectConfirm); Time.runTask(40f, platform::updateRPC); Core.app.post(ui.loadfrag::hide); lastSnapshotTimestamp = Time.millis();`
  - `setClientLoaded(true)` 在此打开普通包队列（§1.4）。
  - `lastSnapshotTimestamp` 从此刻起算 20 秒的“未收到 UDP 快照就断线”超时（`NetClient.java:40, 666-674`）。
- 服务端 `connectConfirm`（`NetServer.java:998-1029`）：
  1. `if(player.con.kicked) return;`（`:1000`）
  2. `player.add();`（`:1002`；`add` 由生成代码注入幂等守卫 `if(added == true) return;`，`EntityProcess.java:501-503`）
  3. `Events.fire(new PlayerConnectionConfirmed(player));`（`:1004`）
  4. `if(player.con == null || player.con.hasConnected) return;`（`:1006`）
  5. `player.con.hasConnected = true;`（`:1008`）→ 连接消息（`Config.showConnectMessages`，`:1010-1017`）→ MOTD（`Config.motd != "off"`，`:1019-1021`）→ `Events.fire(new PlayerJoin(player))`（`:1023`）
  6. 若 PlayerJoin 没把玩家踢掉：`player.deathTimer = Player.deathDelay; player.update();` 立即重生（`:1026-1030`）。

**时序注意**：服务端在 `ConnectPacket` 处理函数里 `player.team(assignTeam(player))` 后 `sendWorldAndAssets`，而 `player.add()` 延迟到 `connectConfirm`；这意味着世界流在线发送期间该玩家不在 `Groups.player` 中，不会被计入快照/玩家列表（`[推断]`：因此 `Groups.player` 遍历类检查不会遇到“半连接玩家”，但反过来 `sendWorldData` 期间若世界变化不影响已经序列化到字节流的这份快照）。

### 2.7 断线、超时、重连与换图

- **服务端断开**：Arc 的 `disconnected` 回调 → `Disconnect` 监听 → `onDisconnect(con.player, packet.reason)`（`NetServer.java:152-156`）——`PlayerLeave` 事件、`Call.playerDisconnect`、若单位 `spawnedByCore` 则 `unitDespawn`、`player.remove()` 等（`NetServer.java:609-630` 附近）。
- **`kick(...)`**：`NetConnection.kick(reason, kickDuration)` 先按 `kickDuration > 0` 记录 `admins.handleKicked(uuid, address, duration)`，再 `Call.kick(this, ...)` 通知客户端，随后 `kickDisconnect()` + `admins.save()` + `kicked=true`（`NetConnection.java:69-88`）。默认 kick 时长：`kick/banned/vote` 为 30s，其余 0（`NetConnection.java:49-51`）。各 KickReason 的文本见 `Packets.java:17-42`。
- **客户端 `kick` 处理**（`NetClient.java:420-450`）：`netClient.disconnectQuietly(); logic.reset();`；若 `reason == KickReason.serverRestarting` 则 `ui.join.reconnect()` 后返回；否则按 `reason.quiet` 决定是否弹文本/加载条。`reconnect()` 在 `JoinDialog.java:654-673`：显示 `@reconnecting`，用 `Timer.schedule(..., 1, 1)` 每秒 `net.pingHost(lastIp, lastPort, ...)`，找到可 ping 通的 host 后取消定时器并 `connect(lastIp, lastPort)`；提供取消按钮；`lastIp/lastPort` 由上次 connect 记录。
- **客户端超时**（`NetClient.update()`，`NetClient.java:655-689`）：`!connecting && state.isGame()` 时先 `sync()`；若 `lastSnapshotTimestamp > 0 && Time.timeSinceMillis(lastSnapshotTimestamp) > entitySnapshotTimeout (20s)` → 报错 `@disconnect.snapshottimeout`、`net.disconnect()`、清 0。注意 **`lastSnapshotTimestamp` 只在 `entitySnapshot` 包到达时刷新**（`NetClient.java:561-563`），而不是任何包；`stateSnapshot` 不刷新它。`connecting` 期间则累加 `timeoutTime += Time.delta`，超过 `dataTimeout = 60*30`（30 分钟）→ 报 `@disconnect.data`（`NetClient.java:41, 676-686`）。`resetTimeout()` 会在每次 `StreamChunk` 到达时被调用（`Net.java:309`），因此大世界下载期间不会触发 30 分钟超时。
- **世界加载中途取消**：`worldDataBegin` 的 `ui.loadfrag.setButton` → `disconnectQuietly()`（`NetClient.java:488-496`）；`Net.disconnect()` 会关闭所有 `streams` 里的 `IncrementalStream`（`Net.java:211-227`）。
- **换图（`WorldReloader`，`WorldReloader.java:10-61`）**：`begin()` 若本机是服务端：收集非本地玩家 `players`（`p.clearUnit()`）→ `logic.reset()` → `Call.worldDataBegin()`（广播给所有客户端，variants=both，`NetClient.java:481`）→ 记 `wasServer`；若本机是客户端：`net.reset(); logic.reset()`。`end()` 若 `wasServer`：逐个 `p.reset(); 保留 admin 标志; pvp 时重新分配队伍; netServer.sendWorldAndAssets(p)`。整个“换图”走的是“重置客户端到菜单态 + 重发 worldDataBegin + 重发整份 WorldStream”，并非增量同步。
- **`/sync` 客户端命令**（`NetServer.java:510-524`）：非本地玩家、`Time.timeSinceMillis(player.getInfo().lastSyncTime) >= 5000` 时记录 `lastSyncTime`、`Call.worldDataBegin(player.con)`（仅该连接，`variants=one`? `worldDataBegin` 的注解是 `@Remote(variants = Variant.both)` → 生成“发给所有”与“发给某连接”两个重载；`Call.worldDataBegin(player.con)` 传 `NetConnection` 的是 one 版本，`CallGenerator.java:83-90`）+ `netServer.sendWorldData(player)`。
- **服务端关闭**：`Net.closeServer()` 对每个连接 `Call.kick(con, KickReason.serverClose)` 后关闭 provider（`Net.java:201-209`）。

---

## 3. 快照同步、输入上报、插值与重连语义

### 3.1 两类“快照”与时间预算

| 名称 | 方向 | 频率 | 可靠性 | 内容 | 锚点 |
|---|---|---|---|---|---|
| `clientSnapshot`（输入/状态上报） | 客户端→服务端 | `playerSyncTime.poll()` 每 **66ms**（15Hz；`Timekeeper.ofMillis(66)`） | **不可靠 UDP**，`priorityHigh` | 19 个参数：snapshotID、unitID、dead、x/y、pointerX/Y、rotation、baseRotation、xVelocity/yVelocity、mining Tile、boosting/shooting/chatting/building、selectedBlock/Rotation、plans（`Queue<BuildPlan>`）、viewX/Y/W/H | `NetClient.java:42-45, 761-790`；`NetServer.java:753-766` |
| `entitySnapshot`（实体状态广播） | 服务端→客户端 | `Config.snapshotInterval` 默认 **200ms**（5Hz） | 不可靠 UDP，`low` | ≤800 字节切片；每片若干实体：`int id + byte classId + beforeWrite()+writeSync` | `Administration.java:563`；`NetServer.java:40, 1153-1176, 1284-1290` |
| `stateSnapshot` | 服务端→客户端 | 同 200ms 周期 | 不可靠 UDP，`low` | wavetime、wave、enemies、paused、gameOver、universe.seconds()、tps、rand.seed0、rand.seed1、每队首核心 items 的字节块 | `NetServer.java:1130-1151`；`NetClient.java:614-655` |
| `blockSnapshot` | 服务端→客户端 | `blockSyncTime` 每 **6s** | 不可靠 UDP，`low`（`NetClient.java:587-588` 注解） | 仅 `BlockFlag.synced` 方块（11 个 `sync = true` 的方块类） | `NetServer.java:42, 1103-1126`；`NetClient.java:587-611` |
| `buildHealthUpdate` | 服务端→客户端 | `healthSyncTime` 每 **0.5s**（仅当有变化） | 不可靠 | `IntSeq`（位置 + `floatToRawIntBits(health)` 成对），每 800/4 条切片 | `NetServer.java:43, 1351-1378`；`Tile.java:925-937` |
| `clientPlanSnapshot` / `Received`（建造预览） | C→S 每 0.5s；S→同队其他玩家每 0.5s | `planSyncTime` / `planPreviewSyncTime` = 0.5s | 不可靠 UDP，`low` | 计划数组，按 `chunkSize = 900/12 = 75` 切包；上限 `maxPlayerPreviewPlans = 1000` | `NetClient.java:44, 793-836`；`NetServer.java:1379-1430`；`Vars.java:107` |

- 服务端 `sync()` 在 `NetServer.update()` 中每帧调用（`NetServer.java:1072, 1310-1430`）。首先清理 `player.con == null || !isConnected()` 的玩家（`onDisconnect(player, "disappeared")`）——这是服务端感知断线的兜底路径。
- `snapshotSyncTime` 首次为 0，所以第一次 `sync()` 会立刻发送一次 state + entity 快照（`Time.timeSinceMillis(0) >= interval`）。
- 若 `state.rules.fog` 为 true，按队伍序列化 `writeEntitySnapshotsTeam(team, players)`：同一队共享一份流（`playersToSend`），每队只发一次；否则 `writeEntitySnapshotsAll()`（`NetServer.java:1322-1338`）。
- `Groups.player` 中 `p.isLocal()`（本机/host）不参与网络发送（`sync()` 中 `playersToSend.selectFrom(..., p -> !p.isLocal() && p.con.hasConnected)`）。
- `writeCustomEntitySnapshot(player, player.con.localEntities)` 为每个玩家额外发“仅自己可见”的实体（通常是标签）。

### 3.2 实体快照的序列化格式与读取路径

- 写端 `writeEntity(Syncc entity, DataOutputStream)`（`NetServer.java:1284-1290`）：`dataStream.writeInt(entity.id()); dataStream.writeByte(entity.classId() & 0xFF); entity.beforeWrite(); entity.writeSync(dataStreamWrites);`。`dataStreamWrites` 是包着 `syncStream` 的 `Writes`（`NetServer.java:124-127`）。
- 读端 `NetClient.readSyncEntity(input, read)`（`NetClient.java:523-556`）：
  1. `int id = input.readInt(); byte typeID = input.readByte();`
  2. `Syncc entity = Groups.sync.getByID(id);`
  3. 若 `entity == null && id == player.id()` → `entity = player; add = true;`（玩家实体不在 `Groups.sync` 里，单独处理）
  4. 若仍为 null：`entity = (Syncc)EntityMapping.map(typeID & 0xFF).get(); entity.id(id);` 若 `!netClient.isEntityUsed(id)` 则 `add = true;` 并 `created = true;`
  5. `entity.readSync(read);` 若 `created` → `entity.snapSync();`
  6. `if(add){ entity.add(); netClient.addRemovedEntity(entity.id()); }`
- 由此可知：
  - **快照以 id 为准**（先按 id 查表），类型 id 只在首次创建时用；`EntityMapping.map(typeID).get()` 调用生成的 `Prov`，即 `new Xxx()` 或 `Pools.obtain`（`EntityProcess.java:647-649`）。
  - **重复/乱序 UDP 快照的幂等性**来自 `Groups.sync.getByID(id)`：实体已存在时直接 `readSync` 覆盖目标值，不会重建；`readSync` 生成的 `updateSpacing = timeSinceMillis(lastUpdated)` 保证插值速率合理（part2 §6.4）。
  - `snapSync()` 生成代码把 `updateSpacing = 16; lastUpdated = Time.millis();` 并把每个 `@SyncField` 的当前值/上次值/目标值都设为目标，用于首次收到时避免从 (0,0) 插值飞过来（`EntityProcess.java:552-561`）。
  - `hiddenSnapshot(IntSeq ids)`（`NetClient.java:575-586`）：对每个 id 查 `Groups.sync.getByID`，存在则 `entity.handleSyncHidden()`。`UnitComp.handleSyncHidden()` 覆盖为 `remove(); netClient.clearRemovedEntity(id);`（`UnitComp.java:224-228`）——先移除（`SyncComp.remove()` 把 id 加入墓碑），再立刻 `clearRemovedEntity` 让后续快照可以重新创建它（用于 FoW 下“进入视野重新出现”）。
- `blockSnapshot` 读端（`NetClient.java:588-611`）：每条 `int pos; short block;` 然后 `tile.build.readSync(reads, tile.build.version())`；若 `tile`/`build` 为 null 或 `tile.build.block.id != block` 则 `Log.warn(...)` + `break`（**只处理到断点前的部分**，后续本片数据丢弃，下一周期重发）。
- `buildHealthUpdate` 读端（`Tile.java:925-937`）：逐对 `pos` 与 `Float.intBitsToFloat(bits)`；`build != null && build.health != health` 时更新 `build.health` 并 `indexer.notifyHealthChanged(build)`。

### 3.3 服务端对 `clientSnapshot` 的输入校验（17 个步骤的精确值）

`NetServer.clientSnapshot(Player player, ...)`（`NetServer.java:753-903`）：

1. `if(con == null || snapshotID < con.lastReceivedClientSnapshot) return;` —— 丢弃乱序旧快照；**等于或大于都接受**（`NetServer.java:770`）。
2. NaN/Inf 洗白：对 x, y, xVelocity, yVelocity, pointerX, pointerY, rotation, baseRotation 逐个 `if(invalid(v)) v = 0f;`（`invalid` 定义于 `Mathf`/`Float.isNaN||isInfinite`，见方法内 `:772-779`）。
3. `boolean verifyPosition = netServer.admins.isStrict() && headless;`（`:782`）——单机/图形主机（非 headless）不校验坐标，直接信任客户端上报。
4. `con.viewX = viewX; ... viewHeight = viewHeight;`（`:786-789`）。
5. 更新玩家输入/选择状态（`:799-804`）：`mouseX/Y`（`pointerX/Y`）、`typing`、`shooting`、`boosting`、`selectedBlock`、`selectedRotation`。
6. `@Nullable var unit = player.unit();`（`:806`）。若 `player.isBuilder()`（`:808`）：
   - `unit.clearBuilding(); unit.updateBuilding(building);`
   - 遍历 `plans`（`:812-836`）：`req == null` 跳过；`tile == null || (!req.breaking && req.block == null)` 跳过；`req.breaking && tile.block() == Blocks.air` 跳过；`!req.breaking && tile.block() == req.block && tile.team() != Team.derelict && (!req.block.rotate || (tile.build != null && tile.build.rotation == req.rotation))` 跳过（已完成）；若 `con.rejectedRequests` 已有同 `(breaking,x,y)` 的请求则跳过（去重）；否则 `netServer.admins.allowAction(player, breaking ? breakBlock : placeBlock, tile, action -> { action.block=req.block; action.rotation=req.rotation; action.config=req.config; })` 不通过 → `Call.removeQueueBlock(player.con, req.x, req.y, req.breaking)` 通知客户端删掉该计划 + `con.rejectedRequests.add(req)`；通过则 `player.unit().plans().addLast(req)`。
   - **`con.rejectedRequests.clear();`** 位于 `if(player.isBuilder())` 块之后、方法中部（`:841`），且**之后没有任何 `con.rejectedRequests` 读取**——`NetConnection.java:26` 的注释说“recently rejected … cleared every snapshot”，所以它的设计目的就是“单次快照内的重复请求去重”；这意味着客户端每 66ms 重发同一被拒计划时，服务端每帧都会重复 `allowAction` + 回发 `removeQueueBlock`（`[推断]`：跨快照去重未生效，带宽上有放大，但客户端侧 `Control` 收到 `removeQueueBlock` 会删除计划，故不会无限重发——见 `Control` 的 `removeQueueBlock` 处理）。
7. `if(!player.dead())`（`:843`）：
   - `unit.controlWeapons(shooting, shooting)`（注：第一参数是 `shoot`，第二是 `shoot`，见源码）；`unit.aim(pointerX, pointerY, true); unit.mineTile = mining;`（`:844-846`）。
   - `long elapsed = Math.min(Time.timeSinceMillis(con.lastReceivedClientTime), 1500);`（`:848`）——首发时若 `lastReceivedClientTime == 0` 会提前设为 `Time.millis() - 16`（`:784`）。
   - `float maxSpeed = unit.speed(); float maxMove = elapsed / 1000f * 60f * maxSpeed * 1.1f;`（`:849-851`）——注意 `elapsed` 单位 ms，`/1000 * 60` 换为 tick 数（60 tick/秒），再乘速度(单位/秒? 实际按 `unit.speed()` 每 tick 位移)并给 10% 余量。
   - `boolean ignorePosition = dead || unit.id != unitID;`（`:854`）——客户端说已死亡或当前控制单位不是上报的 unitID 时不处理位置。
   - 若 `!ignorePosition`：`unit.vel.set(xVelocity, yVelocity).limit(maxSpeed);`；`vector.set(x, y).sub(unit); vector.limit(maxMove);`；`prevx/prevy = unit.x/unit.y`；`!unit.isFlying() ? unit.move(vector.x, vector.y) : unit.trns(vector.x, vector.y)`（`:858-869`）；`newx/newy = unit.x/unit.y`。
     - `if(!verifyPosition){ unit.set(prevx, prevy); newx = x; newy = y; }` —— 非严格模式：把刚移动的单位**还原**到原位置，然后把上报坐标当作权威值（`:872-875`）。
     - `else if(!Mathf.within(x, y, newx, newy, correctDist))`（`correctDist = tilesize * 14f = 112` 世界单位，`NetServer.java:53`）→ `Call.setPosition(player.con, newx, newy)` 把服务器计算出的位置打回客户端（`:877-879`）。
   - 手工 FloatBuffer 同步（`:882-895`）：`fbuffer` 为 `FloatBuffer.allocate(20)` 静态复用（`:46`）；`fbuffer.limit(20); position(0)`；`if(unit instanceof Mechc) fbuffer.put(baseRotation);`（可选）、`fbuffer.put(rotation); fbuffer.put(newx); fbuffer.put(newy); flip();` 然后 `unit.readSyncManual(fbuffer);`（注释 `//TODO this is terrible`）。这要求生成的 `readSyncManual` 的 `@SyncField` 顺序是 `[baseRotation?, rotation, x, y]`——该顺序来自 `EntityProcess` 遍历 `components`（`ObjectSet.toSeq()`，`EntityProcess.java:331-346, 955-963`）的哈希序，而非声明序，是一个**脆弱的隐含契约**（`[推断]`，见 §12）。
   - 否则（死亡/unitID 不匹配）：`player.x = x; player.y = y;`（`:897-900`）。
8. `con.lastReceivedClientSnapshot = snapshotID; con.lastReceivedClientTime = Time.millis();`（`:901-902`）。

**要点**：
- `maxMove` 钳制 + 1.1 余量 + `unit.move`（含碰撞/地形修正）构成防瞬移的核心；`verifyPosition` 只在 `strict && headless` 生效，因此普通图形客户端开服（`headless=false`）时客户端上报的 x/y 直接被服务端采信（`unit.set(prevx, prevy)` 后 `newx=x; newy=y`）。这是有意的折中（本地玩家零延迟）还是安全缺口取决于部署模式：`[推断]` 在公开服务器必须使用 headless dedicated + `strict` 默认 true（`Administration.java:542`）。
- 服务端用 `readSyncManual` 把远端玩家位置写入其单位的 `@SyncField` 插值状态，使服务端视角里远端玩家也按插值平滑移动（与客户端视角的 `interpolate()` 对称）。
- 输入上报的频率 66ms 与实体广播 200ms 不同步：服务端以 200ms 广播，客户端本地玩家直接用自己输入预测（不会等服务器），其它实体在 5Hz 下行率上做插值。

### 3.4 快照生成端细节（切片、上限、隐藏、自定义）

- `maxSnapshotSize = 800`（`NetServer.java:40`），以 `syncStream.size() > 800` 作为切片条件（超限才切，单片可能略超 800）。`entitySnapshot` 的 `amount` 是 short（条数）。
- `writeStateSnapshot`（`NetServer.java:1130-1151`）：`byte tps = (byte)Math.min(Core.graphics.getFramesPerSecond(), 255);`；`activeTeams = count(t -> t.cores.size > 0)`；`dataStream.writeByte(activeTeams)`；对每个 `state.teams.present` 中 `cores.size > 0` 的队伍写 `team.id` 字节 + `cores.first().items.write(dataWrites)`；最后 `Call.stateSnapshot(state.wavetime, state.wave, state.enemies, state.isPaused(), state.gameOver, universe.seconds(), tps, rand.seed0, rand.seed1, syncStream.toByteArray())`。
  - **`state.tick` 不在 stateSnapshot 中**；`state.showMenu`? 不；只有上述 10 个参数（其中 `coreData` 是字节块）。客户端 `stateSnapshot` 因此不会同步 `state.tick`，客户端 `state.tick` 完全由本地在 `Logic.update()` 中按 `Core.graphics.getDeltaTime() * 60` 累加（`Logic.java:527-528`）。
  - `stateSnapshot` 接收端（`NetClient.java:614-655`）还更新 `state.serverTps`、`universe.updateNetSeconds(timeData)`、`GlobalVars.rand.seed0/seed1`，再解析 `coreData` 给每队首核心 `items.read`。
  - 源码注释坦承种子同步不可靠：“note that this is far from a guarantee that random state is synced - tiny changes in delta and ping can throw everything off again. syncing will only make much of a difference when rand() is called infrequently”（`NetClient.java:630-633`）。
- `writeEntitySnapshotsTeam` 伪文档注释 `"Checks isSyncHidden for only one player per team"` 实际是对一队的所有 `players` 共享序列化；对每个 `Syncc entity`：`isSyncHidden(team)` 为 true → `hiddenIds.add(entity.id())` 跳过；否则写入流；超 800 字节即发 `sendEntitySnapshots(tempConnections, sent, bytes)`（`net.send(packet, connections, false)` 即 UDP 不可靠单播给该队连接集合，`NetServer.java:1169-1215`）。最后若有隐藏 id，则手工构造 `HiddenSnapshotCallPacket`（生成包）`packet.ids = hiddenIds; net.send(packet, tempConnections, false)`（`:1226-1230`）。
- `isSyncHidden(Team)` 默认 false（`SyncComp.java:32-34`）；`UnitComp` 覆盖为 `!isShooting() && inFogTo(team)`（`UnitComp.java:216-221`）：开火中的单位即使处于雾中也暴露位置。`BuildingComp` 也有 `handleSyncHidden`/`inFogTo` 的覆盖（见 part2 §8.4）。
- `buildHealthChanged` 是 `IntSet`，由 `NetServer.buildHealthUpdate(Building)` 添加（`NetServer.java:1082-1085`）；`writeHealthSnapshot` 不单独存在，逻辑内联在 `sync()`（`:1351-1378`）。
- 建筑计划预览：
  - 客户端每 0.5s（`planSyncTime`）把 `control.input.getSyncedPlans(plansOut)` 的结果截断到 `maxPlayerPreviewPlans = 1000`，用 `Call.clientPlanSnapshot(id, plans)` 发往服务端（`NetClient.java:793-821`）；`ClientBuildPlans` 的序列化在 `TypeIO.writeClientPlans`，**`plan.breaking` 为 true 会抛 `RuntimeException("Breaking plans should not be sent.")`**（`TypeIO.java:716-734`）；配置只允许 `Number/Boolean/Content/null`（`validClientPlanConfig`，`TypeIO.java:770-773`）；`readClientPlans` 上限 1000（`TypeIO.java:735-757`），配置类型受 switch 白名单约束（`:759-768`）。
  - 服务端 `clientPlanSnapshot(Player, int groupId, ClientBuildPlans plans)`（`NetServer.java:742-746`）→ `player.handlePreviewPlans(groupId, plans)`。`PlayerComp.handlePreviewPlans`（`PlayerComp.java:87-106`）：`groupId > lastPreviewPlanGroup` 开新组（清 `previewPlansAssembling`、置 `receivingNewPlanGroup=true`、记 `lastPreviewPlanTimestamp`）；`groupId < lastPreviewPlanGroup` 丢弃乱序；相等且 `!receivingNewPlanGroup` 丢弃；否则累加到 `previewPlansAssembling`（不超过 `maxPlayerPreviewPlans=1000`）。`getPreviewPlans()`（`PlayerComp.java:75-85`）在距首包 ≥100ms 且 `receivingNewPlanGroup` 时“提交”为 `previewPlansCurrent` 并清空 assembling——**双缓冲 + 100ms 提交窗口**使分片的多个包（75 个/包）拼成一组后一次性生效，避免同组分片分批显示造成的闪烁。
  - 服务端每 0.5s（`planPreviewSyncTime.poll()`，`NetServer.java:1380-1415`）：先若是本机 host，刷新 `player.previewPlansCurrent`（取 `control.input.getSyncedPlans`，截断 1000——注意这里 `player` 是 `Vars.player` 本地玩家）；然后对每个玩家 `id = ++player.lastPreviewPlanGroupServer`，取 `player.getPreviewPlans()`：空 → `clientPlanSnapshotSend(player, id, null)`（发送 null 给队友以清空它们的显示；`writeClientPlans` 对 null 写 `short 0`）；否则按 `chunkSize = 900/12 = 75` 切片发送（注释“max snapshot size = 800; max reasonable plan size = 12; divide the two to get the size of plan batches”）。`clientPlanSnapshotSend` 只发给 `player.team().data().players` 中非自己、非本地且已连接的玩家（`:1420-1430`）。源码自注：`//TODO this system is a big bandwidth waster, it would be nicer to have a diff system instead`（`:1379`）。

### 3.5 `removed` 墓碑集合与实体生命周期对齐

`NetClient.removed` 是 `IntSet`，字段注释写 “List of entities that were removed, and need not be added while syncing.”（`NetClient.java:64-65`），但实际语义是**“曾出现/已删除、快照不得再自动创建的 id 墓碑集”**：

| 动作 | 调用 | 锚点 |
|---|---|---|
| 快照首次创建实体成功后 | `netClient.addRemovedEntity(entity.id())` | `NetClient.java:552-555` |
| 客户端本地 `SyncComp.remove()`（实体被移除） | `Vars.netClient.addRemovedEntity(id())` | `SyncComp.java:44-50` |
| 玩家断开 | `netClient.addRemovedEntity(playerid)` 后 `Groups.player.removeByID(playerid)` | `NetClient.java:516-521` |
| 单位死亡/销毁通知（`unitDeath`/`unitDestroy`） | `netClient.addRemovedEntity(uid)`（即使本地没找到该 unit 也加，防“幽灵”） | `Units.java:65-94` |
| `NetworkIO.loadWorld` 读完世界后 | 把 `Groups.all` 与 `Groups.unit` 的全部 id 加入 | `NetworkIO.java:111-112` |
| 类型化单位容器读入（`TypeIO.readUnitContainer`） | 同 `readSyncEntity` 的 `isEntityUsed` 检查与 add 后 `addRemovedEntity` | `TypeIO.java:467-497` |
| 解除墓碑（允许重新创建） | `UnitComp.handleSyncHidden()`（`remove()` 后再 `clearRemovedEntity(id)`）、`PayloadComp` 装载/卸载时（`PayloadComp.java:105, 138`）、`InputHandler.java:674` 等 | `UnitComp.java:224-228` |
| 清空 | `worldDataBegin` 与 `NetClient.reset()` | `NetClient.java:485-486, 714-715` |

- 结论：**“removed” 是一个防幽灵/防重复的墓碑集合，而不是“删除待办列表”**；`readSyncEntity` 只对“新建实体”且“id 不在墓碑集”的情况执行 `add()`。`EntityComp.add()/remove()` 被 `EntityProcess` 注入 `added` 布尔守卫（`if(added == true) return` / `if(added == false) return`，`EntityProcess.java:501-503`），所以设计上 `add`/`remove` 幂等。
- 此外 `EntityGroup.nextId()` 单调递增（到 `Integer.MAX_VALUE - 2` 回绕 0，`EntityGroup.java:38-41`），正常游戏内 id 不复用，墓碑集只需防“乱序/重放的 UDP 快照把已删除实体复活”。

### 3.6 插值状态机（`@SyncField` 生成代码的精确行为，来自 `EntityIO`）

`SyncComp` 声明了 `transient long lastUpdated, updateSpacing;`（`SyncComp.java:14`），并声明 `snapSync/snapInterpolation/readSync/writeSync/readSyncManual/writeSyncManual/afterSync/interpolate` 为空方法（`SyncComp.java:16-25`），全部由 `EntityProcess` → `EntityIO.writeSync` 等生成覆盖（`EntityIO.java:131-231`；`EntityProcess.java:519-578`）：

1. `readSync(read)`（服务端→客户端）生成：
   - `if(lastUpdated != 0) updateSpacing = Time.timeSinceMillis(lastUpdated); lastUpdated = Time.millis(); boolean islocal = isLocal();`
   - 对每个非 `@NoSync` 字段：
     - `@SyncLocal` 字段：`if(!islocal){ 读写; } else { 仅读取/消费; 若 @SyncField 则 last=current; target=current; }`——本地玩家不采纳服务器下发的这些字段（本地预测权威），但**仍要消费字节**以保持流对齐；对应的 `x_LAST = this.x` 在读新值前保存。
     - `@SyncField`（必须 float，`EntityProcess.java:386-388`）字段：先 `field_LAST = this.field`，再把读到的值写入 `field_TARGET`；`field` 本身是客户端当前渲染值。
   - 末尾 `afterSync();`。
2. `interpolate()`（`EntityIO.writeInterpolate`，`EntityIO.java:215-248`）：
   - `if(lastUpdated != 0 && updateSpacing != 0)`：`float timeSinceUpdate = Time.timeSinceMillis(lastUpdated); float alpha = Math.min(timeSinceUpdate / updateSpacing, 2f);` 然后每个字段 `field = [clamp](Mathf.lerp/slerp(field_LAST, field_TARGET, alpha))`——`@SyncField.value()` 为 true 用 `lerp`，false 用 `slerp`（角度最短弧）；`clamped=true` 时再 `Mathf.clamp` 到 0..1。
   - `else if(lastUpdated != 0)`：直接 `field = field_TARGET`（尚无有效 spacing）。
   - `alpha` 上限 2 表示：新快照迟到超过一个间隔时外推至最多 2 倍，不会无限外推。
   - 调用点：`SyncComp.update()` 只在 `(Vars.net.client() && !isLocal()) || isRemote()` 时调用 `interpolate()`（`SyncComp.java:33-41`）——客户端对非本地玩家/所有远端实体插值；服务端对“远程玩家控制中的单位”（`isRemote() = instanceof Unitc && u.isPlayer() && !isLocal()`，`EntityComp.java:34-36`）插值。
3. `snapInterpolation()` 与 `snapSync()`：`updateSpacing = 16; lastUpdated = Time.millis();`；`snapSync` 把 last/current 都设成 target，`snapInterpolation` 把 last/target 都设成 current（`EntityProcess.java:552-575`）。`snapInterpolation` 全仓 grep 无调用者（`[推断]` 为备用 API 或供 Mod 使用）。
4. `readSyncManual(FloatBuffer)`（服务端接收客户端快照时）：`if(lastUpdated != 0) updateSpacing = timeSince(lastUpdated); lastUpdated = millis();` 对每个 `@SyncField`：`field_LAST = field; field_TARGET = buffer.get();`（`EntityIO.java:202-213`）。`writeSyncManual(FloatBuffer)` 写当前 `field` 值。
5. `writeSync`（服务端写）：直接写最新 revision 的字段、跳过 `@NoSync`，**不带 revision 前缀**（`EntityIO.java:131-165`）——即网络同步永远是当前版本格式，不可跨版本兼容（游戏版本不同直接拒连，握手已保证）。

### 3.7 确定性/帧同步辨析与本仓库证据清单

任务书主题之一是“确定性/帧同步网络”。源码证据表明 **本项目不是锁步/帧同步，也不以确定性作为同步前提**；它是“服务端权威模拟 + 客户端输入上报 + 状态快照 + 插值 + 局部 RNG 种子同步（尽力而为）”。证据：

1. **变步长时间**：`Time.setDeltaProvider` 在客户端返回 `clamp(Core.graphics.getDeltaTime()*60, 0.0001, maxDeltaClient=4)` 且 NaN/Inf→1（`ClientLauncher.java:84-87`）；服务端返回 `Math.min(Core.graphics.getDeltaTime()*60, maxDeltaServer=4)`（**无 NaN/Inf 保护、无下限**，`ServerControl.java:197`）；`Vars.java:181` 两个上限都是 4f（=1/15 秒）。帧率不同 → `Time.delta` 不同 → 模拟步长不同。
2. **`state.tick` 不通过网络对齐**：`Logic.update()` 用 `float delta = Core.graphics.getDeltaTime(); state.tick += (NaN||Inf ? 0 : delta*60f); state.updateId++`（`Logic.java:527-529`），其中 `Core.graphics.getDeltaTime()` 是**未钳制**的真实帧时；服务端把 `state.tick` 只在 `WorldStream` 中写一次（`NetworkIO.java:56`），`stateSnapshot` 不包含它（§3.4）。握手后两端 `state.tick` 各自按本机帧时间累加，必然漂移；`state.tick` 用于动画/纹理/loot 动画等纯表现（`[推断]`，如 `BuildingComp` 中 `state.tick/30f` 显示状态），不参与权威判定。
3. **随机数**：
   - 全局 `GlobalVars.rand`（Arc `Rand`，两个 long 状态 `seed0/seed1`）在 `WorldStream` 中随世界下发（`NetworkIO.java:57-58`），在 `stateSnapshot` 每次广播（`NetServer.java:1148`）并被客户端覆盖（`NetClient.java:630-633`，源码注释明言不可靠）。
   - `Team.all` 初始化时 `Mathf.rand.setSeed(8); 三次 Mathf.random(); Mathf.rand.setSeed(new Rand().nextLong());`（`Team.java:43-56`，主报告已述；此处补充：这意味着 `Mathf.rand` 的全局序列在启动阶段就被固定为“随机种子”，团队颜色分配依赖前 3 次调用次序——任何在 Team 初始化之前调用 `Mathf.random` 的代码都会改变所有队伍颜色，属于脆弱的全局 RNG 契约）。
   - 局部随机：`Pathfinder.java:557`、`FlyingAI.java:51`、大量 `Fx` 以 `rand.setSeed(e.id)`、`ParticleEffect.java:102/112`、`SuppressionFieldAbility.java:75` 等用局部/自设种子把表现随机性与实体 id 绑定（表现层确定性，非模拟逻辑）。
   - 模拟热路径仍调用全局 `Mathf.random/range`：`Logic.java:95`（`Mathf.random()` 初始种子？）、`Logic.java:385-386`、`FireComp` 字段初始化、`CrawlComp.java:26`、`LegsComp.java:109`、`PuddleComp.java:42`、`UnitComp.java:66`（`private transient float resupplyTime = Mathf.random(10f);`——字段初始化在每单位 `new`/`pool reset` 时消耗全局 RNG）、`AIController.java:40-41`（`timer.reset(timerTarget, Mathf.random(40f))`）、`WaveSpawner` 的 `Mathf.range` 等。服务端与客户端都执行部分相同模拟代码（见 §3.8），这些全局调用顺序在两端不同 → 随机流必然分叉。
4. **`EntityGroup.fixedUpdate` 存在但全仓未调用**（`EntityGroup.java:101-145`；grep 仅注释与定义）：源码注释写明 “since some logic (incorrectly!) relies on Time.time”，它会在循环里临时替换 `Time.delta/time/runs` 后 `Time.update()` 多次。这是一个曾经想过的“固定步长子步进”钩子，但在当前快照中没有任何系统使用。`Groups.update()`（`EntityGroup.java:88-93` 的 group 级 update）也全仓无调用（仅在生成类 `Groups` 的 `update()` 里被引用，而生成的 `Groups.update()` 没有调用者；`Logic.updateEntities` 是逐个组显式调用，见主报告 §2.2 或 grep `Groups.unit.update`）。
5. **客户端也跑模拟**：`Logic.update()` 不区分 client/server 地推进 `Groups.unit`/`Groups.build` 等（`Logic.java:544` 之后 `Groups.unit.update()` 等），客户端本地模拟+服务端快照覆盖（远端实体通过 `readSync` 目标值+插值回拉，本地玩家由本地模拟驱动）。部分修改世界的逻辑指令显式 `if(net.client()) return;`（`LExecutor.java:1586, 1633, 1767, 2024, 2174`），`@server/@client` 全局变量（`GlobalVars.java:81-82, 210-211`）。`LogicBlock` 客户端也执行（`Groups.build.update` 无 `net.client()` 守卫），但 `LogicBlock` 未设 `sync = true`（见 §3.4 的 11 个 `sync=true` 方块清单里无 `LogicBlock`）——`[推断]` 所以逻辑块的执行结果（物品转移等）通过普通方块/核心 items 的 `stateSnapshot` 或 `buildHealthUpdate` 间接体现，或逻辑块本身的大部分世界改动只发生在服务端而客户端逻辑块以减少视觉/逻辑变量同步为主。
6. **`Amazon`/`FogControl` 异步线程**：`FogControl` 的静态/动态雾线程（`FogControl.java:23, 34-35, 189-240`）是后台线程，进一步说明系统不追求端到端单线程确定性（纯服务端权威，无回滚）。
7. **输入是“状态上报”不是“指令序列”**：`clientSnapshot` 上报的是位置/速度/指针/旋转/计划队列（§3.3），服务端用 `maxMove` 做可达性约束而不是重放输入；没有 input delay、没有 rollback、没有 tick 对齐。`PacketPriority.high` + `unreliable` 对位置上报的取舍是“丢失就丢最新帧”，下一帧覆盖。

### 3.8 关于“重连”的边界

- 没有状态重同步/断线续传：`ServerControl` 的 `players`/`kick` 等不存在“保存连接状态重连”的路径；客户端重连（`JoinDialog.reconnect`）就是重新走完整 `ConnectPacket` 流程。`KickReason.serverRestarting` 是唯一的自动重连触发（`NetClient.java:425-429`）；触发源在 `ServerControl` 的 `stop`/`exit`/`host` 路径（`net.closeServer` 发 `serverClose`；`serverRestarting` 由服务端重启逻辑发送，搜索 `serverRestarting` 可见其生成处）。
- `NetClient.disconnectQuietly()` 置 `quiet=true; connecting=false; net.disconnect()`，忽略后续断开弹窗（`NetClient.java:732-737`）；`disconnectNoReset()` 额外置 `quietReset=true`（`NetClient.java:739-742`），用于 `Net.reset()`（`Net.java:211-214`，先 `closeServer()` 再 `disconnectNoReset()`）在本地开服/切换时不弹错误。
- `worldDataBegin` 的 `@Remote(variants = Variant.both)` 有两个生成重载：`Call.worldDataBegin()`（发给所有客户端）与 `Call.worldDataBegin(NetConnection)`（发给单个客户端，用于 `/sync`）（`CallGenerator.java:83-90`）。

---

## 4. 服务端控制面：ServerControl、Administration、PlayerAction、聊天与命令

### 4.1 启动顺序与 `ServerLauncher`

- `ServerLauncher.main` → `new HeadlessApplication(new ServerLauncher())`（`server/.../ServerLauncher.java`）。`init()` 设 `headless = true; loadLocales = false`，settings 目录 `config`，加载内容/脚本/补丁，`bases.load()`；监听器顺序：`asyncCore.begin` → `logic` → `netServer` → `new ServerControl(args)` → `asyncCore.end`（`ServerLauncher.java:41-80` 附近）；`Events.fire(new ServerLoadEvent())`。
- `ServerControl.setup()`（`ServerControl.java:186-400` 附近）关键行：
  - `Time.setDeltaProvider(() -> Math.min(Core.graphics.getDeltaTime() * 60f, maxDeltaServer));`（`:197`）。
  - `Core.app.post(...)`：若 `Config.autoUpdate.bool()` 且存在 `autosavebe.<ext>` 则 `SaveIO.load(fi)`（`:201-216`）；执行命令行参数/`Config.startCommands`（逗号分隔）的命令（`:216-240` 附近）。
  - `rulesFile = dataDirectory.child("rules.hjson")`（`:244`）；`loadDataAssets()`（`:268`，`:403-460` 扫 `dataDirectory/assets/{patches, content/...}`，前缀 `server-assets/`，>Short.MAX_VALUE 警告）。
  - `Events.on(PlayEvent...)` 读 rules 文件（`:346-354`）；`Timer.schedule(forceSave, 60, 60)`（`:356` 附近，60 秒后开始每 60 秒 `admins.forceSave()`）。
  - `Events.on(ServerLoadEvent, e -> ...)` 起 stdin 读取线程（`:376-400`），逐行 `Core.app.post(() -> handleCommandString(line))`。
  - 自动存档（`:284-320`）：`WorldLoadEvent` 重置 `autosaveCount(0, autosaveSpacing*60)`；`Trigger.update` 中 `state.isPlaying() && Config.autosave.bool()` 时 `autosaveCount.get(autosaveSpacing * 60)` 触发：`max = autosaveAmount`；文件名 `auto_<mapName>_<yyyy-MM-dd_HH-mm-ss>.<ext>`；先 `saveDirectory.findAll(name startsWith "auto_").sort(f -> -f.lastModified())`（新→旧），`if(size >= max) for(i = max - 1; i < size; i++) delete()`（保留最新 max-1 个，再写新档 → 总数不超过 max，**此处逻辑自洽**）；再 `SaveIO.save(file)`。
  - 自动暂停（`:322-335`）：`Config.autoPause.bool()` 时若无玩家 → `state.set(State.paused)` 并记 `autoPaused=true`；配置关闭且 `autoPaused` 时恢复（pvp 还有 `NetServer.update()` 中的 `pvpAutoPause` 逻辑，`NetServer.java:1057-1071`）。
  - `toggleSocket(Config.socketInput.bool())`（`:338-339, 374, 1430-1460`）：本地 TCP 控制台，绑定 `socketInputAddress=localhost`、`socketInputPort=6859`（`Administration.java:553-555`）；收到的行 `Core.app.post(() -> handleCommandString(result))`。
- 日志：`logToFile` 按 `Config.maxLogLength`（默认 5MB，`Administration.java:566`）轮转 `log-N.txt`（`:1416-1428`）。

### 4.2 控制台命令与自动补全

- `ServerControl` 内 `handler.register(...)` 共 **43** 条（`grep -c` 统计），涵盖：`help`(477)、`version`(494)、`exit`(499)、`stop`(505)、`host`(512)、`maps`(567)、`reloadassets`(597)、`reloadmaps`(604)、`status`(616)、`mods`(641)、`mod`(653)、`js`(667)、`say`(671)、`pause`(682)、`rules`(693)、`dumpsettings`(744)、`fillitems`(772)、`playerlimit`(797)、`config`(817)、`subnet-ban`(857)、`name-ban`(888)、`whitelist`(932)、`shuffle`(966)、`nextmap`(981)、`kick`(991)、`ban`(1008)、`bans`(1035)、`unban`(1064)、`pardon`(1072)、`admin`(1084)、`admins`(1119)、`players`(1132)、`runwave`(1143)、`loadautosave`(1152)、`load`(1183)、`save`(1209)、`saves`(1225)、`gameover`(1234)、`info`(1245)、`search`(1265)、`gc`(1280)、`yes`(1287)、`dos-ban`(1295)。
- 错误建议：`handleCommandString`（`ServerControl.java:1327-1360`）对 `ResponseType.unknownCommand` 计算 `Strings.levenshtein(command.text, response.runCommand)`，距离 `< 3` 取最小者提示 `Did you mean "..."?` 并保存 `suggested = line.replace(response.runCommand, closest.text)`（排除 `yes` 自身，避免 `yes` 递归）；`yes` 命令执行 `suggested`（`:1287-1293`）。
- **疑似缺陷（待核验）**：`loadautosave` 命令（`ServerControl.java:1152-1180`）：
  ```java
  Fi newestSave = saveDirectory.findAll(f -> f.name().startsWith("auto_")).min(Fi::lastModified);
  ```
  变量名 `newestSave`、命令描述 “Loads the last auto-save.”，但用的是 **`.min(Fi::lastModified)`**——取到的是**最旧**的自动存档（`autosave` 的清理逻辑也按 `lastModified` 排序，见 4.1）。若设计意图是“最近的自动存档”，应为 `.max(...)`。标记为 `[推断]` 级别的缺陷/命名误导，未运行验证。
- `stop` 与 `host` 的路径（`:505-566`）：`stop` 停服（`net.closeServer()`、`state.set(State.menu)` 等）；`host` 用 `play(false, () -> { ...; SaveIO.load / world.loadMap ... })`（`play` 见下）。
- `play(boolean wait, Runnable run)`（`ServerControl.java:1378-1411`）：`inGameOverWait = true; cancelPlayTask();`；`reload = () -> { WorldReloader reloader = new WorldReloader(); reloader.begin(); run.run(); state.rules = state.map.applyRules(lastMode); Events.fire(RulesLoadEvent); logic.play(); reloader.end(); inGameOverWait = false; }`；`wait ? lastTask = Timer.schedule(reload, Config.roundExtraTime.num()) : reload.run()`。`roundExtraTime` 默认 12 秒（`Administration.java:565`）。
- `gameOverListener`（`ServerControl.java:106-140` 附近）：`GameOverEvent` 时（`!inGameOverWait`）选下一张地图（`nextmap` 指定或 map 轮换），`Call.infoMessage(...)` 与 `Call.updateGameOver(...)`，然后 `play(true, ...)` 在 `roundExtraTime` 秒后加载；若没有可用地图 → `kickAll(KickReason.gameover)` + `closeServer()`（`Text` 拼接见 `:106-130`）。
- `runwave`：`logic.runWave()`（`:1143-1150`）；`status` 输出 tps/players/单位数等（`:616-640`）。
- `rules` 命令（`:693-743`）与 `rulesFile`（`rules.hjson`）：把全局规则持久化到 JSON，启动时合并（含从旧 `globalrules` 迁移的痕迹）。

### 4.3 客户端聊天/命令通道（`NetClient.sendChatMessage`）

`@Remote(called = Loc.server, targets = Loc.client)`（`NetClient.java:332-390`）——由客户端发起、服务端执行：

1. `if(net.server() && player != null && player.con != null && (Time.timeSinceMillis(player.con.connectTime) < 500 || !player.con.hasConnected || !player.isAdded())) return;`（`:336`）——连接 500ms 内/未完成握手/未加入的玩家不能聊天（防握手期刷包）。
2. 聊天频率：`!player.con.chatRate.allow(2000, Config.chatSpamLimit.num())`（默认 20 条/2s，`Administration.java:552`）→ `player.con.kick(KickReason.kick); player.con.blacklist(); return;`（`:339-343`）。
3. `message == null` return；`message.length() > maxTextLength (150)`（`Vars.java:109`）→ `throw new ValidateException(player, "Player has sent a message above the text limit.")`（`:348-351`；被 `Net.handleServerReceived` 静默吞掉）。
4. 去 `\n`（`:353`）；`Events.fire(new PlayerChatEvent(player, message))`（`:355`）；若以命令前缀（`"/"`，`NetServer.clientCommands = new CommandHandler("/")`，`NetServer.java:55`）开头且 `Config.logCommands` 默认 true（`:573`）→ 日志 `<name: message>`（`:358-362`）。
5. `CommandResponse response = netServer.clientCommands.handleMessage(message, player);`——客户端命令登记处见 `NetServer.registerCommands()`（约 `NetServer.java:380-525`）：`help`、`vote`（踢人投票，含 cooldown `Timekeeper`、`VoteSession`）、`sync`（5s 冷却重发世界）、`team`/`t`?（具体列表略，以源码为准）。命令响应 `valid` 不发聊天；`noCommand` 走聊天广播：
   - `message = netServer.admins.filterMessage(player, message)`；为 null（被过滤）→ return（`:371-375`）。
   - 图形主机（`!headless`）特殊处理：`sendMessage(netServer.chatFormatter.format(player, message), message, player)` 让 host 本机玩家看到自己的聊天（`:378-381`）。
   - 控制台日志 `Log.info("&fi@: @", ...)`（`:384`）。
   - `Call.sendMessage(netServer.chatFormatter.format(player, message), message, player)`（`:387`）——广播给所有已连接玩家（含发送者，保证名字一致）。
   - 若命令响应为 `fewArguments/manyArguments/unknownCommand`：`netServer.invalidHandler.handle(player, response)` 文本非 null 则 `player.sendMessage(text)`（`:389-395`）。`invalidHandler` 默认实现（`NetServer.java:80-103`）对 unknown 同样做 Levenshtein 建议（阈值 `< 3`，`Did you mean "/xxx"?`）。

### 4.4 `Administration`：配置表、过滤器、玩家信息、投票

- **构造时注册的默认过滤器**（`Administration.java:41-101`）：
  - 聊天过滤器 `ChatFilter`：`Config.antiSpam && !player.isLocal() && !player.admin` 时：`messageRateLimit`（默认 0=关闭；毫秒）内再次发言 → 提示 + `messageInfractions++`；达到 `messageSpamKick`（默认 3）且非 0 → `kick("...", 2 分钟)`；否则重置 `messageInfractions`；10 秒内重复上一条消息 → 提示并返回 null（丢弃）；通过则记 `lastSentMessage/lastMessageTime`。
  - 动作过滤器 `ActionFilter`：对 `type != breakBlock/placeBlock/commandUnits && antiSpam && !isLocal()` 的动作，用 `player.getInfo().rate.allow(interactRateWindow*1000, interactRateLimit)`（默认 6s/25 次）限速；超限且 `rate.occurences > interactRateKick`（默认 60）→ `kick("interacting too many blocks", 30s)`；否则每 2 分钟提示一次。
- `allowAction(Player, ActionType, Tile, Cons<PlayerAction> setter)`（`:168-197`）：`Pools.obtain(PlayerAction.class, PlayerAction::new)` 池化对象 → `set` → 遍历 `actionFilters` 任一 false 则拒绝 → `Pools.free(action)`。`isStrict()`（`:199-202`）返回 `Config.strict`；`allowsCustomClients()` 返回 `Config.allowCustomClients`。
- **持久化**（`save/forceSave/load`，`:486-527`）：`save()` 只置 `modified = true`（`:489-491`）；`forceSave()` 在 `modified && loaded` 时 `Core.settings.putJson` 写 `player-data`（`PlayerInfo` map）、`ip-kicks`、`ip-bans`、`whitelist-ids`、`banned-subnets`、`banned-names`（正则 pattern 字符串）（`:493-503`）；`ServerControl` 以 `Timer.schedule(forceSave, 60, 60)` 周期落地（`ServerControl.java:356` 附近）。`PlayerInfo`（`:638-665`）字段：`id, lastName, lastIP, ips, names, adminUsid, timesKicked, timesJoined, banned, admin, lastKicked`（持久化）；`transient lastMessageTime, lastSyncTime, lastSentMessage, messageInfractions, rate(Ratekeeper), messageTimer(Interval)`（会话态）。`load()`（`:506-527`）用 `Core.settings.getJson("player-data", ObjectMap.class, ObjectMap::new)` 反序列化；`[推断]` transient 的 `rate/messageTimer` 依赖 Arc `Json` 先调无参构造器（`PlayerInfo()` 在 `:659-660` 存在，字段初始化器 `new Ratekeeper()/new Interval()` 随构造器执行）再填字段——若换用跳过构造器的序列化器，过滤器里的 `getInfo().rate` 会 NPE，需以 Arc 实际实现核验。
- `Config.all` 静态自注册（`Config` 构造器 `all.add(this)`，`:588-604`），默认值表（节选，完整 41 项见源码 `:534-576`）：

| 名称 | 默认值 | 含义 | 锚点 |
|---|---|---|---|
| `port` | `Vars.port`（6567） | 主机端口 | `:536` |
| `strict` | `true` | 严格模式：校正位置、禁止重复 UUID | `:542` |
| `antiSpam` | `headless` | 反垃圾开关（dedicated 默认开，本地 host 默认关） | `:543` |
| `interactRateWindow` / `interactRateLimit` / `interactRateKick` | 6s / 25 / 60 | 方块交互限速 | `:544-546` |
| `messageRateLimit` / `messageSpamKick` | 0 / 3 | 聊天间隔(0 关) / 连犯踢出次数 | `:547-548` |
| `packetSpamLimit` | 300 | 3 秒包数上限 → 黑名单+断 | `:549` |
| `uuidChangeLimit` / `uuidChangeTimePeriod` | 10 / 3h | 同 IP 的 UUID 变化配额 | `:550-551` |
| `chatSpamLimit` | 20 | 2 秒聊天包数上限 | `:552` |
| `socketInput` / `socketInputPort` / `socketInputAddress` | false / 6859 / `"localhost"` | 本地 TCP 控制台 | `:553-555` |
| `allowCustomClients` | `!headless` | 允许自定义客户端/Mod 版本 | `:556` |
| `whitelist` | false | 白名单开关 | `:557` |
| `motd` | `"off"` | 进服消息 | `:558` |
| `autosave` / `autosaveAmount` / `autosaveSpacing` | false / 10 / 300s | 自动存档 | `:559-561` |
| `snapshotInterval` | 200ms | 实体快照周期 | `:563` |
| `autoPause` | false | 无人时暂停 | `:564` |
| `roundExtraTime` | 12s | gameover→下张图等待 | `:565` |
| `maxLogLength` | 5MB | 日志轮转字节数 | `:566` |
| `logCommands` | true | 记录 `/` 命令 | `:573` |

- `PlayerAction`（`Administration.java:700-760`）字段：`player, type(ActionType), tile, block, rotation, config, item, itemAmount, unit, payload, plans(int[]), unitIDs(int[]), unitCommand, buildingPositions(int[]), pingText, pingX, pingY`；`@Poolable`，`reset()`（`:747-760`）只清 `item, itemAmount, config, player, type, tile, block, unit, plans`——**未清 `rotation, payload, unitIDs, unitCommand, buildingPositions, pingText, pingX, pingY`**。因为池化复用且注释明确“do not cache them”，若某过滤器/插件在 `allowAction` 之外缓存或读取未重设字段，会读到上一次动作的残留（`[推断]` 实际风险，尤其 `rotation` 在 `placeBlock` 未显式设置时可能带旧值；`NetServer.clientSnapshot` 的 `allowAction` 设置了 `block/rotation/config`，但其它调用点如 `Build.beginPlace` 是否总是设置需逐一核验）。
- `ActionType` 16 个枚举值（`:764-766`）：`breakBlock, placeBlock, rotate, configure, withdrawItem, depositItem, control, buildSelect, command, removePlanned, commandUnits, commandBuilding, respawn, pickupBlock, dropPayload, pingLocation`。
- 投票踢人 `VoteSession`（`NetServer.java:1435-1480` 附近）：
  - 常量：`kickDuration = 3600s`、`voteDuration = 30s`、`voteCooldown = 300s`（`NetServer.java:112-116`）；`votesRequired() = 2 + (Groups.player.size() > 4 ? 1 : 0)`（`:526-528`）。
  - `vote(Player, int sign)`：`int lastVote = voted.get(player.uuid(), 0) | voted.get(admins.getInfo(player.uuid()).lastIP, 0); votes -= lastVote; votes += sign; voted.put(uuid, sign); voted.put(lastIP, sign);`（`:1453-1458`）——**同一玩家 UUID 与 lastIP 双键**同写，防止换 UUID 或换 IP 重复投票（逻辑：以 `|` 合并两个键，把上次的票先从总票数扣掉）；`votes >= votesRequired()` → 广播 + 踢目标（`kick(KickReason.vote, kickDuration * 1000)`）。
  - `/votekick` 的发起限制（`:398-460`）：至少 3 名玩家、非本地玩家、无进行中投票、不能踢自己/管理员/本地玩家/不同队、`cooldowns` 里每 UUID `Timekeeper.ofSeconds(voteCooldown)` 冷却。
- `assigner`（PvP 分边）：`assignTeam`（`NetServer.java:530-536`）调用 `assigner.assign(current, players)`，默认实现取人数少的队，平局用 `Mathf.random(-0.1, 0.1)` 打破（`NetServer.java:57-77`）。

### 4.5 `ServerControl` 的其他状态与边界

- `ServerControl` 字段：`autoPaused, inGameOverWait, lastTask, logFileThread?/socketThread, currentLogFile, logFolder, lastMode, rulesFile, saveDirectory, dataDirectory` 等（见 `:60-180` 字段区）。`handleCommandString` 供 stdin 线程、socket 线程调用，但 `Core.app.post` 到主线程执行（`ServerControl.java:88, 95, 1446`）。
- `save` 命令（`:1209-1224`）：`SaveIO.save(saveDirectory.child(slot + "." + saveExtension))`，可选 embedAssets。
- `map` 轮换与 `nextmap`：见 `gameOverListener` 与 `shuffle` 命令（`:966-990`）。
- 权限：控制台命令无玩家身份（只有 `js` 任意脚本，注释提醒“Run arbitrary Javascript.”）——本地控制台/socket 绑定 localhost 默认关闭；远程管理不应暴露该端口。

---

（下接 `DEEP_DIVE_netcode_entityc_part2.md`：§5 Entityc 注解处理器与生成物、§6 实体/组/索引/调度/Logic VM、§7 渲染/图块/缓存、§8 数据表汇总、§9 迁移到 WorldBox-like 的模式与避坑清单、§10 未验证项。）
