# Agent Note: 预测回滚以“脏组件 + 最后确认状态快照 + 输入重放”闭环，而不是保存整帧历史

Status: implemented

## Problem

多人游戏里客户端要在本地立即执行输入以获得零延迟手感，但服务器才是权威；网络延迟和丢包会让客户端预测偏离服务器。若为了回滚而保存整帧全部实体/组件历史，内存与复制成本都不可接受；若不回滚，预测错误会永久残留（幽灵实体、错误状态）。需要一种只记录“预测期间真正改过的东西”、在服务器状态到达后精确回滚并重放的机制。

## Decision

RobustToolbox 采用“脏组件 + 最后确认状态快照 + 未确认输入重放”的闭环：

- 所有状态修改都经过 `EntityManager.Dirty(uid, comp)`：记录组件 `LastModifiedTick = CurTick` 并更新实体 `EntityLastModifiedTick`（`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-475`）。组件是否同步由 `[NetworkedComponent]` 标记、字段级同步由 `[AutoGenerateComponentState]`/`[AutoNetworkedField]` 源生成器生成 `OnGetState`/`OnHandleState`/`DirtyField`（`RobustToolbox/Robust.Shared.CompNetworkGenerator/ComponentNetworkGenerator.cs:18-22,742,963-1010`；`RobustToolbox/Robust.Shared/Analyzers/ComponentNetworkGeneratorAuxiliary.cs:42-75`）。
- 客户端输入带单调序号与 `(Tick, SubTick)`（`RobustToolbox/Robust.Shared/Input/InputCmdMessage.cs:13-46`），进入 `_pendingInputs` 队列并立即本地 `PredictInputCommand` 执行（`RobustToolbox/Robust.Client/GameObjects/EntitySystems/InputSystem.cs:134-147`；`ClientGameStateManager.cs:298-312`）；默认开启冗余发送，未确认输入每 tick 重发（`RobustToolbox/Robust.Shared/CVars.cs:360-361`）。
- 收到服务器状态并应用前，客户端调用 `ResetPredictedEntities()`：删除带 `PredictedSpawnComponent` 的预测实体；对 `ClientDirtySystem.DirtyEntities` 中的每个实体，把预测期间（`LastModifiedTick > LastRealTick`）改过的组件用服务器最后确认状态 `ComponentHandleState(lastServerState)` 回滚，移除预测期间新增的组件，补回预测期间删除的组件（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704-862`；`ClientDirtySystem.cs:13-22`）。
- 回滚后 `PredictTicks(predictionTarget)` 按 `(TargetBufferSize + lagTicks)` 把剩余未确认输入与预测事件从 `LastProcessedTick` 重放到目标 tick，期间重复调用 `EntitySystemManager.TickUpdate`（`ClientGameStateManager.cs:614-702`；`RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326-358`）。
- 服务端通过 `PvsSystem` 的区块视野与预算裁剪实体流，按 `fromTick` 只发变更组件，必要时退化为全量（`RobustToolbox/Robust.Server/GameStates/PvsSystem.GetStates.cs:24-83`；`PvsSystem.Chunks.cs:22-165`）。

## Alternatives considered

- **保存每 tick 全量世界快照并回滚到服务器 tick** — 最强论据是语义最简单、回滚绝对精确、还能顺带做时间倒流与录像。但每 tick 复制所有组件状态的内存与 CPU 成本随实体数线性增长，且大多数组件根本没变，在数百玩家/上万物体的服务器上不可行，因此被否。
- **不做客户端预测，所有输入等服务器确认后再执行** — 最强论据是彻底消除回滚逻辑与预测不一致问题、实现量最小。但输入到生效至少延迟一个 RTT，移动/交互手感极差，因此被否。
- **只回滚“被修改的实体”但不重放输入** — 最强论据是实现更短，只需处理状态差异。但回滚后本地状态停在服务器确认 tick，未确认输入丢失，玩家会感到输入被吞、角色“回弹”，因此必须连同未确认输入一起重放。

## Consequences

- **收益**：内存只与“预测期间脏的组件”成正比；客户端零延迟响应；服务端权威；同一套脏标记同时支撑字段级增量同步与回滚。
- **代价与已知上限**：正确性依赖“所有状态修改都显式 `Dirty`”，漏标即产生不同步（`Dirty` 对 `NetSyncEnabled=false` 或 `Removing` 组件静默忽略，`EntityManager.cs:446-449`）；每次应用状态后重放成本与延迟 tick 数线性相关；`PvsSystem` 对高延迟客户端的 `PreviouslySent` 20 tick 缓冲会溢出退化为单槽（`PvsSystem.cs:361-379`），状态滑动窗口在“实体创建后立即离开 PVS”场景存在 metadata 缺失风险（`ClientGameStateManager.cs:466-477`）。若未来出现“全量状态体积”或“预测重放 CPU”成为瓶颈，或要做单机时间倒流/录像回放，应重访本决定（考虑周期性关键帧快照 + 增量日志）。
