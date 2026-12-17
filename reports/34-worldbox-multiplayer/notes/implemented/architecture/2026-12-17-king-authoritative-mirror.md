# Agent Note: 闭源上帝模拟采用单权威主机镜像而非确定性帧同步

Status: implemented

## Problem

WorldBox 是闭源单机游戏，世界中每个生物、建筑、王国、战争、天气都由本地单机模拟推进；没有服务器权威状态，也没有可供跨端复现的确定性随机数/浮点保证。要让多名玩家在同一个实时演化的世界里联机，必须回答一个根本问题：**谁来算世界，结果怎么让其他人看到**。若每个客户端各算一份，任何 AI 决策、随机事件或迭代顺序差异都会让世界分叉；若把模拟搬到服务端，闭源游戏逻辑根本不在仓库里，无法脱离客户端运行。

## Decision

项目采用“**单权威主机（Owner/King）+ 哑中继服务器 + 追随者镜像（Follower）**”的架构，而不是确定性帧同步或服务端重模拟。

- **服务端只做身份、房间、权限与消息路由**：`GameServer.OnMirror` 给消息盖上发送者 `SenderId4`，若发送者是 `King` 则广播给其余成员，否则只转发给 King；服务端不解析 `Payload`、不持有世界状态（`src/Server/Net/GameServer.cs:327-349`；`docs/ARCHITECTURE.md:23-32`）。
- **King 客户端运行唯一真实模拟**：房间内 `Room.KingId4` 指向的成员是权威；King 离开时按 Admin 优先、否则最早成员继承（`src/Server/Rooms/RoomManager.cs:147-181`）。
- **Follower 不拥有世界写权限**：本地 AI、伤害、死亡、地形、火、建筑建造、属性重算、状态添加都被 Harmony Prefix 拦截，只从 King 的事件流应用状态（`src/Client/Mirror/GameHooks.cs:618-702,768-774,897-909`）。
- **身份统一**：Follower 使用 King 的 actor id 重建对象（`World.world.units.loadObject(actorData)` 保留 id），没有另一套重映射表；晋级为权威时用 `RaiseIdCounters()` 校正本地 id 分配器（`src/Client/Mirror/MirrorManager.cs:1087-1116,2121-2154`）。
- **第三方 Mod 遵循同一模型**：`WbmpApi.IsAuthority` 在单机与 King 上为真，Follower 为假；插件通道只把 King 的消息广播给 Follower，把 Follower 的消息只给 King（`src/Client/Api/WbmpApi.cs:28-37`；`PLUGINS.md:23-36,76-84`）。

## 角色路由与不变量

- **路由不变量**：任意 `MirrorMessage` 只有两个方向——King 发出的“权威事件”扇出到所有 Follower，非 King 发出的“意向”仅到 King。服务端不需要知道消息语义，不需要锁，也不需要世界副本。
- **写入口不变量**：Follower 的任何本地模拟路径都不能改变权威状态；需要放行回放时通过 `ApplyingRemote` 标志临时放行（`GameHooks.cs:456-468,621-625,698-702`）。
- **世界代际不变量**：消息带 `Epoch`，Follower 只应用与当前已加载世界代际相同的消息，未收到第一份快照前 `_appliedEpoch=0`，丢弃全部镜像（`src/Shared/Protocol/Packets.cs:267-279`；`src/Client/Mirror/MirrorManager.cs:163-174,930-937`）。

## Alternatives considered

- **服务端权威模拟（把 WorldBox 模拟搬到服务器）** — 最强论据是：服务端权威是防作弊、持久化在线世界、支持主机离线继续运行的标准答案，也消除主机机器性能差异。未采用的原因是：WorldBox 是闭源 Unity 客户端程序，模拟代码依赖 UnityEngine 与数百个游戏资产/内部单例，无法在 .NET 服务端重放；项目明确把服务器定位为“不模拟的权威路由 + 账号/房间权威”（`docs/ARCHITECTURE.md:22-32`）。
- **确定性帧同步 / 锁定步（所有客户端跑同一模拟，只同步输入）** — 最强论据是：带宽最小、天然支持回放与观战，且不依赖主机持续在线，是所有 RTS 的经典方案。未采用的原因是：闭源游戏内部 AI、随机事件、浮点、容器遍历顺序、物理/动画计时均不可控，无法保证跨机逐帧一致；而且失败表现为“静默漂移”，难以定位。项目选择“单权威 + 结果镜像”，让每个 Follower 只接收已发生的状态（`docs/ARCHITECTURE.md:150-155`）。
- **P2P 直连（客户端之间直接建连接）** — 最强论据是：省服务器带宽与运维成本，延迟路径更短。未采用的原因是：需要 NAT 穿透/中继、难以集中管理账号/房间/权限/封禁，也缺少统一的房间列表与共享码入口；项目让所有客户端只连服务器，由服务器扇出（`docs/ARCHITECTURE.md:34-39`）。

## Consequences

- **收益**：彻底回避闭源游戏的确定性难题；世界状态只有一个来源，事件顺序天然全序；服务端实现小（约 2 千行），无房间锁；Mod/第三方插件只需判断 `IsAuthority` 就能避免各端独立改世界；Follower 复用游戏原对象/渲染/存档管线，能同步的范围远超自研协议重写。
- **代价与已知上限**：
  - 所有世界状态依赖 King 机器，King 退出/掉线后世界只能靠新 King 的本地镜像接管；服务端不持久化世界，房间清空即删除（`RoomManager.cs:159-167`；`IPlayerStore.cs:12-59`）。
  - 权威在客户端意味着无服务端反作弊/合法性校验；`OnMirror` 只查房间与角色，不校验 `Payload`（`GameServer.cs:327-349`）。
  - 操作体感延迟是完整往返（Follower→服务器→King→服务器→Follower），没有客户端预测/回滚。
  - 依赖 Harmony/反射绑死游戏版本；游戏更新导致方法签名/字段变化时同步层可能失效（`MirrorManager.cs:96-125`；`GameHooks.cs:386-390`）。
  - 主机迁移不是“改个 Owner 字段”那么简单：id 计数器、AI 状态、脏引用、epoch 都需要自愈（见同目录的三层同步与晋升自愈笔记）。
  - **重访信号**：若要做 24×7 公共房间、强反作弊或主机离线仍在线，应把协议升级为“可迁移权威/服务端权威”，同时保留 `Intent/Event` 分离与快照切换机制。

## Verification

当前代码中可验证该决定仍成立：`GameServer` 没有任何世界状态字段，只有 `_sessions/_rooms`（`src/Server/Net/GameServer.cs:24-38`）；`OnMirror` 的路由分支（`GameServer.cs:327-349`）；Follower 写入口 Prefix 与被动模拟（`src/Client/Mirror/GameHooks.cs:618-702,786-861`）；`WbmpApi.IsAuthority` 定义（`src/Client/Api/WbmpApi.cs:28-37`）。若未来引入服务端模拟，这篇笔记的 Decision 需要由新笔记取代并在新笔记中链接本主题。
