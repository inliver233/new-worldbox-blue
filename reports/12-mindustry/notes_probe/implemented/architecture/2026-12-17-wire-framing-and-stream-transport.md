# Agent Note: 线协议帧格式、优先级队列与流式世界传输

Status: implemented

## Problem

多人 RTS/沙盒需要在同一套 TCP+UDP 通道上同时承载：

1. 高频、可丢的小包（实体快照、输入上报、血量/计划预览）；
2. 低频但必须达成的可靠消息（建造、命令、聊天、配置）；
3. 握手阶段超大载荷（世界数据、按需资产、贴图）的流式传输与进度反馈；
4. 端点方向过滤（客户端不能伪造只能由服务端下发的包）、连接未就绪时的包处理次序、以及对恶意/故障包的限速与容错。

若每个包手写序列化、可靠性与流控，协议代码会指数膨胀且易漏校验。

## Decision

项目把“帧编解码、优先级、流聚合”收进 `Net` + `ArcNetProvider.PacketSerializer` + `Streamable` 三层，业务只通过生成的 `Call.*`/`*CallPacket` 声明：

- **帧格式**：`[byte id(-2=framework)][short length][byte compression][payload]`；未压缩时直拷，压缩时 `length` 仍为原文长度、压缩后实际字节数由帧余量决定。载荷 `< 36` 字节或为 `StreamChunk` 不压缩，其余用 LZ4 `fastCompressor`（读端 `LZ4SafeDecompressor`）。所有回调 `Core.app.post` 回主线程（`ArcNetProvider.java:479-636, 99-107`）。
- **包表**：`Net` 静态块固定注册 7 个内建包（`StreamBegin, StreamChunk, WorldStream, ConnectPacket, AssetRequirementStream, AssetStream, TextureStream`），再调生成的 `Call.registerPackets()`；id 以 byte 传输、按 `id & 0xff` 查表（`Net.java:46-81`）。
- **优先级**：`Packet` 定义 low/normal/high = 0/1/2。客户端未 `clientLoaded` 时：high 立即处理，normal 入 `packetQueue`（`setClientLoaded(true)` 回放），low 丢弃；服务端 `!hasConnected` 时非 high 直接忽略（`Net.java:284-335, 340-368`；`Packet.java:15-20`）。
- **方向过滤**：`Packet.allow(server)` 默认 true；生成包按 `@Remote.targets` 覆写（`targets=client` → `return server`；`targets=server` → `return !server`）。反序列化后与两个 handle 入口各检查一次（`ArcNetProvider.java:513`；`Net.java:285, 341`；`CallGenerator.java:59-65`）。
- **延迟反序列化**：生成的 `CallPacket.read(Reads, length)` 只 `DATA = READ.b(LENGTH)`；`handled()` 用静态 `BAIS/READ` 再读（`CallGenerator.java:163-183`），使客户端加载期可整包入队。
- **流式**：`StreamBegin{id,total,type}` + 多个 `StreamChunk{id,short len,data}` 经**可靠 TCP** 发送，块大小 `maxTcpSize = 1100`；客户端按 `id` 聚合为 `StreamBuilder`，`isDone()` 后非增量流回调 `handleClientReceived(build())`，增量流（`AssetStream.incremental()==true`）用 `LinkedBlockingQueue` 的 `IncrementalStream` 交给后台线程边收边消费（`Streamable.java:27-158`；`NetConnection.java:108-129`；`Net.java:291-321`）。世界/资产流在流层再经 `FastDeflaterOutputStream`/`InflaterInputStream` 压缩，与包层 LZ4 叠加。
- **校验异常**：服务端包分发捕获 `ValidateException`（或其被 `RuntimeException` 包裹）只记 debug（`Net.java:344-367`）；生成 `handleServer` 先执行目标方法再 `__forward`，使 `ValidateException` 自动阻断转发（`CallGenerator.java:382-390`）。
- **限速与容错**：每连接 3s/`packetSpamLimit`（默认 300）超限断+黑名单；服务端单连接 2s 内两次处理异常才断开；客户端对 UDP 反序列化错误容忍 5 次/5s（`ArcNetProvider.java:44, 68-75, 165-188`；`Administration.java:549`）。

## Alternatives considered

- **全部可靠 TCP，去掉 UDP 通道**：实现最简单且无乱序，但 RTS 高频快照会被队头阻塞拖垮；源码把快照/输入/预览都标 `unreliable=true, priority=low`，而世界/资产/命令走 TCP，说明作者明确拒绝了纯 TCP。
- **每包显式类型/长度自描述（如 protobuf/MessagePack 运行时反射）**：跨语言、扩展性好；代价是运行期反射/分配与体积膨胀。项目选择“编译期生成静态 `write/read` + 手工压缩阈值”换取零反射热路径，并把版本一致性前移到“mod 列表完全相等”握手。
- **连接未就绪时服务端也排队而不是丢弃**：与客户端对称，但会为半开连接保留无界队列，易被握手 DoS 利用；项目选择仅 high 优先级（`ConnectPacket`、`requestAssets`、`requestWorld`、`connectConfirm`）在未连接时处理，其余忽略。
- **把业务校验失败显式回包给客户端**：更利于调试；项目选择 `ValidateException` 静默 + 由客户端自身状态/`removeQueueBlock` 纠偏，避免为每种失败定义错误枚举。

## Consequences

- **收益**：小包 LZ4 省带宽、UDP 高频低延迟、TCP 流可靠且带 `total` 进度；`@Remote` 生成把方向过滤/优先级/不可靠性/转发做成声明式；`ValidateException` 让“业务方法即校验”且天然阻断 `forward`。
- **代价/风险**：① byte 包 id 与依赖源码排序的注册顺序（全仓 166 处 `@Remote` → 约 173 包，逼近 255 上限），Mod 再注册包可能溢出或改变分配（`RemoteProcess.java:36-68`）；② 静态 `Packet.BAIS/READ` 与 `ThreadLocal` 32768 缓冲暗示单线程处理假设，改成网络线程直读会竞争（`Packet.java:8-11`）；③ `ValidateException` 只记 debug 使得拒绝无审计计数；④ 流为每次全量重传，无增量/断点续传（`/sync` 靠 5s 冷却节流，`NetServer.java:510-524`）；⑤ `StreamChunk` 免 LZ4 依赖流层 zlib，若新增不压缩流会失去压缩。另发现 `ConnectPacket.write` 写 8 字节 CRC32 而 `read` 未消费（`Packets.java:160-164` vs `:175-190`），属协议对称性缺陷，已列入待核验项。
