# Agent Note: 共享预测模拟与时间戳组件字段

Status: implemented

## Problem

SS14 是多人游戏，客户端输入若都等服务器回包再显示，会因延迟明显迟钝；但服务器必须保持权威。为隐藏延迟，需要在客户端按本地输入立即模拟，并在收到服务器状态时纠正分歧（`src/en/ss14-by-example/prediction-guide.md:15-25`）。这带来三组约束：① 组件状态需要以低带宽方式同步；② 定时逻辑不能每帧改字段导致重复同步，且暂停/读档后时间要一致；③ 音效、弹窗、UI、随机与实体生成等副作用必须与预测重放兼容（`prediction-guide.md:27-50,292-387,433-507,542-570`）。

## Decision

系统以“Shared 代码预测 + 服务器权威 + 组件状态增量同步 + 绝对时间戳字段”为统一做法。

- **共享预测**：新代码只要可能就必须可预测；把相关组件与系统放在 `Content.Shared`，共享系统要么是单个非抽象 `EntitySystem`，要么是共享抽象系统 + Server/Client 各有非抽象子类；**客户端子类即使为空也必须存在**，否则不预测（`prediction-guide.md:11,28-38,637-670`）。
- **状态同步**：共享组件标 `[NetworkedComponent, AutoGenerateComponentState]`，需同步的字段标 `[AutoNetworkedField]`，修改后 `Dirty(ent)` 触发下 tick 生成并发送组件状态；组件多字段且变化率不同时开启 `fieldDeltas: true` 并用 `DirtyField(uid, comp, nameof(...))` 做字段增量（文档经验：可省 80–90% 流量）（`src/en/ss14-by-example/basic-networking-and-you.md:17-44`；`src/en/general-development/codebase-info/conventions.md:587-630`）。
- **定时循环**：组件保存 `TimeSpan NextUpdate`，配 `[AutoGenerateComponentPause]`/`[AutoPausedField]` 与 `TimeOffsetSerializer`；`Update` 中只取一次 `CurTime`，到点后 `NextUpdate += UpdateInterval`（禁止 `= curTime + interval`，会吃掉余量）并 `Dirty`；更新循环比较 `CurTime` 而非累积 `frameTime`（`prediction-guide.md:433-507`；`conventions.md:632-684`）。
- **副作用 API**：预测代码必须用 `PlayPredicted`、`PopupPredicted`/`PopupClient`、`PredictedSpawnAtPosition/AttachedTo`、`PredictedDeleteEntity/Queue`，并传入触发预测的 `user`；不能预测 Audio/弹窗于 `Update` 循环或容器事件；BUI 优先把状态迁到组件状态、在 `AfterAutoHandleStateEvent` 更新 UI，按钮用 `SendPredictedMessage`（`prediction-guide.md:292-321,592-599`）。
- **守卫**：`IGameTiming.IsFirstTimePredicted` 只用于视听防重复，不得作为修 mispredict 的万能药（文档称其被全库滥用）；`ApplyingState` 用于在客户端应用服务端状态阶段跳过会被同状态重复触发的逻辑（容器/装备/伤害/溶液事件）；引用类型网络字段需 `IRobustCloneable` 深拷贝（`prediction-guide.md:323-387,633-636`）。
- **预测随机**：使用 `SharedRandomExtensions.PredictedProb/PredictedRandom(_timing, GetNetEntity(uid))`（实体 NetEntity id + 当前 tick 播种），而非 `RobustRandom`；高价值随机（物品生成、折扣、反派选择）保持不预测以防卡时机作弊（`prediction-guide.md:542-570`）。
- **PVS 与裁剪**：默认按 25×25 方格同步，离开范围实体在客户端暂停并移入 nullspace；敏感信息用 `SendOnlyToOwner` 或 `SessionSpecific`（`prediction-guide.md:511-540`）。

## Alternatives considered

- **服务器全权威、客户端不预测** — 最强理由：实现简单、绝无 mispredict、无需共享代码拆分与预测 API。被否原因：输入与 UI/音频都有明显延迟，文档称与有预测的版本对比“差异非常明显”，上游要求新代码只要可能就必须可预测（`prediction-guide.md:9-11,17`）。
- **用 `Accumulator += frameTime` 做定时循环** — 最强理由：写法直白、无需考虑时间戳与暂停平移，是“大量旧代码”的做法（`prediction-guide.md:388-433`）。被否原因：每帧修改字段会导致预测下组件状态反复网络化，且预测回卷时累加值不稳定；改为时间戳字段后只需在到点时 `Dirty`（`prediction-guide.md:433-507`）。
- **在客户端用 `IsFirstTimePredicted` 包裹所有逻辑来去重** — 最强理由：能立刻止住弹窗/音效重复，改动量小。被否原因：它只是视听去重工具，不能修正真正的状态分歧；文档明确说代码库中广泛滥用它来掩盖 mispredict，“不要信任现有代码”（`prediction-guide.md:328`）。

## Consequences

- **收益**：本地输入即时响应；状态只在变化且被标脏时同步；字段增量显著降低带宽；定时器/暂停/读档保持一致性；UI 与视觉从同一组件状态派生，减少重复同步。
- **代价与已知上限**：预测依赖链庞大——要预测一个系统需先把它的所有依赖预测化（`prediction-guide.md:272-276`）；某些系统（大气、电力）因依赖 PVS 外信息不可预测；预测生成 v1 不与服务端状态和解（动画重置、临时实体不可交互）；`WeakEntityReference` 缺失导致已删实体引用每天产生 >20000 条报错；`IsFirstTimePredicted` 滥用、共享抽象组件等历史债务；`SessionSpecific` 每玩家抛事件有性能开销；预测随机在知道 NetEntity 的作弊者面前仍可被卡时机。
- **重访信号**：引擎计划中的 RandomPredicted、Entity spawn prediction v2、`WeakEntityReference`/关系系统落地后，应删除对应 workaround 与手动样板；若某系统始终不可预测，应明示例外并在 UI 层提供补偿。

## Verification

- 改造清单与示例：`prediction-guide.md:27-50,168-267`。
- 规则与特性：`conventions.md:587-684`（字段增量、暂停、时间偏移）、`basic-networking-and-you.md:9-148`（组件状态）、`prediction-guide.md:511-570,587-697`（PVS、裁剪、随机、陷阱）。
- 已知缺陷/工作区：`prediction-guide.md:572-585,672-691`、`src/en/robust-toolbox/netcode/net-entities.md:11-42`。
