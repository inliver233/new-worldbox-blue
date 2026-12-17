# Agent Note: 共享逻辑 + 客户端预测/回滚 + PVS 状态裁剪

Status: implemented

## Problem

多人环境下，玩家操作必须在网络往返期间立即有反馈，同时服务器保持唯一权威；空间站里实体与组件数量大，若把整个世界同步给每个客户端，带宽与客户端反序列化/生成都会崩溃。需要一套能同时满足“低延迟手感、权威一致、带宽可控”的同步模型，并且不要求每种玩法单独编写预测代码。

## Decision

采用“**一套 Shared 逻辑两端运行 + 输入重放预测 + 按脏组件回滚 + PVS 裁剪游戏状态**”的方案：

- **共享逻辑**：玩法规则优先写在 `Content.Shared` 的 `Shared*System` 中（如 `Content.Shared/DoAfter/SharedDoAfterSystem.cs:19`、`Content.Shared/Damage/Systems/DamageableSystem.cs:14`），Server/Client 程序集只做权威差异或表现，命名由分析器强制（`RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:15` 到 `:23`）；不能预测的系统可声明 `UpdatesOutsidePrediction`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:83`），预测关闭时 `EntitySystemManager.TickUpdate` 会跳过它们（`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326`）。
- **输入重放**：客户端 `ClientGameStateManager` 把输入存入 `_pendingInputs`（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:41`、`:307`），每帧按 `predictionTarget = LastProcessedTick + TargetBufferSize + ceil(TickRate*ping/TimeScale) + PredictTickBias`（`:612` 到 `:615`）重放未确认输入并运行 `TickUpdate(noPredictions:false)`（`PredictTicks`，`:637` 起）。`ClientGameTiming.InPrediction => !ApplyingState && CurTick > LastRealTick`（`RobustToolbox/Robust.Client/Timing/ClientGameTiming.cs:13`）用于区分预测未来与回填过去。
- **脏组件回滚**：服务器每 tick 末 `BaseServer.Update` 调 `SendGameStateUpdate`（`RobustToolbox/Robust.Server/BaseServer.cs:764`；`RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs:65`）；客户端在 `ApplyGameState`（`ClientGameStateManager.cs:435`）前调用 `ResetPredictedEntities`（`:704`）：复位 Transform、删除 `PredictedSpawnComponent` 预测实体、对 `LastModifiedTick > LastRealTick` 的组件用服务器最后状态触发 `ComponentHandleState` 回填、移除预测新增组件、补回预测删除组件；处于 PVS 外被弄脏的组件记录在 `_detachedDirtyComponents` 待重新进入视野时再同步（`:797` 到 `:804`）。组件修改通过 `Dirty(uid, comp)` 标记（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`），组件状态由 `ComponentGetState/ComponentHandleState`（或 `[AutoGenerateComponentState]` 生成）提供，例如伤害的差值回填（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:189`、`:198`）。
- **PVS 裁剪**：`net.pvs_range=25`、`net.pvs_priority_range=32.5`（`RobustToolbox/Robust.Shared/CVars.cs:288`、`:301`）定义方形视野；按 16 瓦片区块维护实体列表（`RobustToolbox/Robust.Server/GameStates/PvsSystem.Chunks.cs:22`；`RobustToolbox/Robust.Shared/GameStates/ChunkEntitySystem.cs:29`）；脏实体进入长度 20 tick 的环形缓冲（`RobustToolbox/Robust.Server/GameStates/PvsSystem.Dirty.cs:21` 到 `:31`）；每状态限制新进入 50、重入 200、未确认重入 250 个实体（`CVars.cs:316`、`:324`、`:336`），ZSTD 3 级压缩（`:348`）；`PvsSystem.SendGameStates`（`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）按会话组织并发送，`PvsSystem.Update` 仅处理删除队列（`:194`）。
- **命中关键交互**：输入走 `SharedInteractionSystem`（`Content.Shared/Interaction/SharedInteractionSystem.cs:326`、`:1040`）与可预测的 `DoAfter`（`Content.Shared/DoAfter/SharedDoAfterSystem.cs:248`），因此移动、拾取、交互、引导动作都在客户端即时反馈。

## Alternatives considered

- **服务器权威 + 客户端输入无预测（纯延迟补偿）**：最强论据是实现简单、绝无回滚错误与“预测谜团”。但 SS14 是实时动作与交互密集的游戏，一个网络往返的延迟会让移动、开关门、拾取明显迟滞；因此只把不可预测部分（如物理碰撞事件、部分随机效果）留给服务器。
- **全部游戏逻辑只写 Server，客户端仅做表现**：最强论据是代码只一份权威实现，无需同步语义。但大量交互需要客户端即时反馈与 UI 状态一致，且 `Shared` 让同一规则两端复用；SS14 选择以 Shared 为主，Server/Client 仅做差异。
- **确定性 lockstep（所有客户端按相同输入重算）**：最强论据是带宽最低、天然回放。但 SS14 依赖非确定性物理与大量浮点模拟、内容频繁热改，且服务器需要随时加入/离开的会话；repo 采用“状态同步 + 预测回滚”而非 lockstep，回放记录的是网络消息流（`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`）。

## Consequences

- **收益**：玩家输入零等待反馈；带宽随视野与脏实体量增长；同一套 Shared 规则两端一致；回滚按“脏组件”而非全量快照，内存与计算与变化量成正比；新增可预测组件只需实现状态读写或使用生成器。
- **代价与已知上限**：所有可预测状态必须可序列化且 `HandleState` 幂等，否则回填后客户端会与服务器漂移；物理碰撞的预测误判无法避免（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:277` 到 `:296` 注释）；`DirtyBufferSize=20` 硬编码，高延迟客户端（ping > 约 0.67s）会退化为全量重入并冲击预算（`PvsSystem.cs:45` 到 `:51` 的注释与 TODO）；实体生成本身仍是客户端卡顿热点，促使每状态新实体预算被压到 50（`CVars.cs:312` 到 `:315` 的“hot garbage”注释）。若未来加入高延迟跨洲联机或上万同屏实体，应重访缓冲与预算参数。

## Verification

- 预测循环与回滚代码：`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:435`、`:612` 到 `:710`、`:704` 到 `:830`。
- 服务端状态出口与 PVS：`RobustToolbox/Robust.Server/BaseServer.cs:764`、`RobustToolbox/Robust.Server/GameStates/ServerGameStateManager.cs:65`、`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`。
