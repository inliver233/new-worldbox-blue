# Agent Note: 房间主离开时只改角色并让新主以本地镜像世界接管

Status: rejected — 该路线忽略了代际 Epoch 的继承，原主换过世界后晋升的新主广播会被其它 Follower 全部丢弃

## Problem

权威主机（Owner/King）由玩家机器承担，但玩家随时可能退出、掉线或被踢。房间不能因此解散，必须把“权威”交给仍在房间里的成员，让世界继续运行。需要决定的是：**交接时新主如何获得权威身份与世界状态，以及如何让所有 Follower 认可新主发出的后续消息**。

## Proposal

曾拟议（且当前 `RoomManager` 已按此实现到角色层）：`LeaveRoom` 发现离开者是 King 时，选一个现有 `Admin`，否则选最早加入的成员，把其 `Role` 设为 `King`、`room.KingId4 = heir.Id4`，写一条房间日志并 `PushRoster`；不向新主发送任何快照请求，也不向其它成员广播“权威变更”专用协议消息。新主直接以自己本地已有的镜像世界继续运行；客户端侧的 `MirrorManager.CheckLeftFollower()` 负责执行 id 计数器校正与脏状态清理后切回完整模拟（`src/Server/Rooms/RoomManager.cs:147-181`；`src/Client/Mirror/MirrorManager.cs:1994-2017,2121-2154`；提交 `547be84133d7c5d1329a7b421eb1c0688b260817` 标题 “make a promoted follower's world run cleanly”）。

## Alternatives considered

- **交接前由服务端向新主请求一份新快照/由旧主推送最后一份快照** — 最强论据是：新主的世界与旧主完全对齐，其它 Follower 加载后零漂移，不依赖镜像残余状态。被否/未实现的原因：服务端不存世界，旧主离开时可能已断线，无法保证能提供快照；且快照是整世界重载，交接时对所有人重载代价高。因此选择了“本地镜像接管 + 清理自愈 + 30 秒对账”的低成本方案。
- **服务端保存世界权威或持久化世界，由服务器生成新权威状态** — 最强论据是：彻底消除主机迁移问题与作弊面，权威不随玩家掉线而丢失。被否原因与架构主决定一致：闭源 WorldBox 模拟无法在服务端运行，服务端只存账号数据（`src/Server/Data/IPlayerStore.cs:12-59`；`docs/ARCHITECTURE.md:23-32`）。
- **交接时新主重发一次全量快照并提升 Epoch** — 最强论据是：让所有 Follower 进入同一新代际，天然覆盖旧状态，也能顺带解决 epoch 不一致问题。未在代码中实现：`LeaveRoom` 仅 `PushRoster`，没有通知新主“你已成为 King，请 bump epoch 并 ForceSnapshotToAll”的专用消息；新主的 `CheckLeftFollower` 也不知道其它 Follower 当前处于哪个 epoch。

## Risks

- **代际不一致（核心否决理由）**：Follower 的 `CurrentEpoch` 取 `_appliedEpoch`（快照加载时设置），King 的 `CurrentEpoch` 取 `_epoch`（仅 `PumpWorldChange` 中 `_epoch++` 递增；`Reset()` 不写回）。（`src/Client/Mirror/MirrorManager.cs:163-174,272-289,2806-2827`）。[推断] 如果原 King 在 epoch ≥ 2 时离开（例如换过世界、加载过不同存档），新 King 接管后 `_epoch` 仍是 1，而其它 Follower 仍持有 epoch ≥ 2，`OnMirror` 的 `if (msg.Epoch != CurrentEpoch) return;` 会丢弃新 King 的全部广播；房间表现为“只有新主自己能玩，其他人看不到任何变化”。即便原 King 从未换世界（epoch=1），也没有代码保证其它 Follower 的 `_appliedEpoch` 一定是 1（例如某 Follower 尚在首次快照加载中）。
- **交接窗口内的消息丢失/乱序**：旧 King 离开后，服务端没有“权威切换”广播；交接瞬间 Follower 发出的意向可能被转发给已离线的旧 King 或无人处理；`RoomManager.LeaveRoom` 里 `heir` 的 `Role` 变为 King 后客户端要等下一次 `RoomRoster` 到达才更新 `MyRole`，期间存在状态窗口。
- **镜像残余差异依赖慢速自愈**：新主接管依赖 `CheckLeftFollower` 的 id/zone/AI/队列/弹道/链接清理，以及 30 秒对账与滚动全量慢慢消除与其它 Follower 的差异；若某个 `ApplyX` 此前失败、某 Follower 上残留了多余对象，接管后的新主与 Follower 可能长期不一致，直到某个全量对账覆盖。
- **重提条件**：若要继续保留“玩家主机”模型，至少需要：晋升时把 `_epoch` 设为当前已应用代际（或改用 `int/ulong` 并持久化在房间状态），由服务端/新主广播权威变更与代际；新主晋升后主动 `ForceSnapshotToAll()` 做一次基线对齐；在 `RoomRoster` 变更时客户端检测“我从 Follower 变成了 King”并触发上述动作；并补一条双开自动化测试（原 King 先换一次世界再离开）。
