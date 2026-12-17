# Agent Note: SS14 网络契约——组件状态复制、PVS 与客户端预测

Status: implemented

## Problem

SS14 是强服务端权威的多人游戏，客户端要做本地预测（prediction）就必须同时满足：组件可被网络序列化、客户端与服务端用同一份 Shared 代码重放、同步数据不能泄露给不该看到的玩家、并且不能在预测回滚时重复触发音频/弹窗/生成。在线文档把这些规则分散在 Net Entities、Basic Networking and You、Guide to Prediction、Conventions、User Interface 等页面；如果只按「会 dirty 就能联网」理解，会在预测开关、字段增量、PVS 范围、随机数一致性上反复踩坑。本笔记把在线版文档（2026-12-17 快照）表达的规则固化为契约。

## Decision

采用以下网络模型约定，作为评估自研引擎或阅读 SS14 源码时的检查表：

1. **两种实体 ID 分离**：`EntityUid` 是本地 ID（客户端会自生成特效实体，客户端/服务端实体集合不同）；跨网络传输用 `NetEntity`。服务端 `GetNetEntity()`，客户端 `TryGetEntity()` / `EnsureEntity<T>()`；`NetEntity` 不应长期存于组件、不序列化到 YAML（`page-04.txt:6-44`）。
2. **复制单位是组件状态（ComponentState）**：组件默认不发送；修改字段后调用 `Dirty(uid, comp)`，下一 tick 服务器触发 `ComponentGetState` 生成状态、客户端触发 `ComponentHandleState` 应用（`page-43.txt:19-36, 91-147`）。
3. **优先源生成自动联网**：Shared 组件标 `[RegisterComponent, NetworkedComponent, AutoGenerateComponentState]`，需联网字段标 `[AutoNetworkedField]`；需要状态应用后的回调用 `[AutoGenerateComponentState(true)]` 并订阅 `AfterAutoHandleStateEvent`；引用类型字段（如字典）需 `[AutoNetworkedField(true)]` 做克隆（`page-43.txt:38-73`、`page-49.txt:736-749`）。
4. **字段增量（field deltas）**：`[AutoGenerateComponentState(fieldDeltas: true)]` 后用 `DirtyField(uid, comp, nameof(X))` 只发单个字段；经验法则是「3 个以上字段、各自独立变化」才值得（文档称可省 80–90% 流量）（`page-71.txt:653-695`）。
5. **预测要求 Shared 化**：组件与系统从 Content.Server 移到 Content.Shared；Shared 系统要么是具体非抽象类，要么 Shared 抽象 + Server/Client 各一个子类（哪怕客户端子类为空）——否则客户端不会实例化系统，预测不运行（`page-49.txt:23-38, 751-787`）。
6. **预测安全 API**：音频用 `PlayPredicted`、弹窗用 `PopupPredicted` / `PopupClient`、生成用 `PredictedSpawnAtPosition / PredictedSpawnAttachedTo`、删除用 `PredictedDeleteEntity / PredictedQueueDeleteEntity`；`Spawn/DeleteEntity` 在 Shared 预测路径会重复实体或报错（`page-49.txt:284-352`）。
7. **时间与暂停**：Update 循环用「下一次触发时间戳 + `_timing.CurTime` 比较」而非累加 frameTime；`TimeSpan` 字段用 `[AutoGenerateComponentPause]` + `[AutoPausedField]`；存盘绝对时间用 `TimeOffsetSerializer`；`NextUpdate += Interval` 不丢余量（`page-49.txt:434-552`、`page-71.txt:697-763`）。
8. **预测阴阳守卫**：`IsFirstTimePredicted` 只该用于音视频/UI 去处重，不是修 mispredict 的万能药；`ApplyingState` 用于容器等「随状态重放被反复 raise」的事件（`EntInsertedIntoContainerMessage` 等），防止在应用服务器状态时重复逻辑（`page-49.txt:353-432, 699-734`）。
9. **PVS 与按会话过滤**：服务器只同步客户端周围默认 25×25 范围内的实体（离 PVS 范围后客户端实体暂停并移入 nullspace），范围外无法预测；需要范围外可见时用 `AddSessionOverride` / `AddGlobalOverride` / `AddViewSubscriber`，少用；隐藏信息用组件 `SendOnlyToOwner` 或 `SessionSpecific`（触发 `ComponentGetStateAttemptEvent`）（`page-49.txt:555-588`）。
10. **共享随机**：Shared 里用 `IRobustRandom` 会导致服务端/客户端结果不同且每次预测 tick 都不同；用 `SharedRandomExtensions.PredictedProb / PredictedRandom(timing, GetNetEntity(uid))` 按净实体+tick 布种；高价值随机（掉落、折扣、目标选择）应保持不预测（`page-49.txt:590-624`）。
11. **nullspace 与信息安全**：不带生成位置的实体会落入 nullspace 默认地图（目标、Mind 等抽象数据），默认不同步给其他玩家；玩家只对自己的 mind 有 PVS override（`page-49.txt:560-562`）。
12. **BUI 预测化**：优先把 BUI 状态改成组件状态 + `AfterAutoHandleStateEvent` 更新 UI，客户端用 `SendPredictedMessage` 发按钮消息，并在 Shared 放空的虚方法 `UpdateUi` 由客户端重写（`page-50.txt:417-506`、`page-49.txt:668-697`）。

连接时序（`page-05.txt`）作为网络层的阶段参照：Lidgren 连接 → `MsgLoginStart`/认证 → `MsgLoginSuccess` → NetChannel → 字符串表握手与 serializer 握手 → 非握手消息放行 → 会话建立、同步时间基准/ConVar、上传资源与原型 → `Connected` → 开始发送游戏状态。

## 备选与代价（与 Alternatives 互补的工程取舍）

- 预测代码在客户端会因回滚重放执行 10+ 次，文档明确说这是正常的；处理方式不是加锁而是用 `IsFirstTimePredicted`/`ApplyingState`/预测版 API 三件套（`page-49.txt:52-53`）。
- 文档也承认当前预测 API 需显式传 `user`、无法在 Update 循环与容器事件里预测音频/弹窗，`WeakEntityReference` 尚未落地导致 WizDen 每天 2 万余条序列化错误——这些都是在线版文档承认的未竟之处（`page-49.txt:306-311, 626-658`）。
- 给纯服务端组件误标 `[NetworkedComponent]` 不会报错而是静默破坏其他组件联网（`page-49.txt:812-821`）。

## Alternatives considered

### 为什么不用「全量广播客户端状态」/不区分 NetEntity？
文档直接否定了每 tick 广播所有数据的做法（带宽与作弊面都不可接受），并解释了 EntityUid 与 NetEntity 分离的原因是客户端会自生成实体且 EntityUid 不再是 `NetSerializable`（`page-04.txt:25-44`、`page-43.txt:23-25`）。

### 为什么不用「所有逻辑放服务端、客户端只做表现」的纯服务器权威模型？
文档把预测设为硬性要求（除 atmos/power 等不可预测系统外，新代码必须可预测），因为纯服务器权威在延迟下会产生明显输入延迟与 UI 迟滞（`page-49.txt:8-21`）。不预测的旧代码属于持续清理的债务。

### 为什么不用单一大组件状态 + 每 tick 整包发送？
字段增量、状态变化才 dirty 的规则就是为替代此方案；文档给出的性能建议是「不要每 tick dirty 整个组件」「电池/饥饿之类只发速率与时间戳，让客户端自行推算」（`page-49.txt:699-728`、`page-71.txt:653-695`）。

## Consequences

- 收益：带宽可控（PVS + 脏标记 + 字段增量）；客户端高响应但服务端保真；信息隔离（nullspace、SendOnlyToOwner、SessionSpecific）降低了作弊与信息泄漏面；Shared 代码复用带来可预测性。
- 代价：预测化是跨系统依赖工程——「所有依赖都必须先预测化」（`page-49.txt:264-282`）；需要大量守卫与约定（`ApplyingState`、`IRobustCloneable`、客户端空系统），漏一处即 mispredict；文档自己也承认 `IsFirstTimePredicted` 在代码库中被滥用（`page-49.txt:353-366`）。
- 适用性提示：对 WorldBox 式单机/弱联机模拟游戏，完整预测体系过重；可迁移的是「数据在服务端权威、客户端只收增量、表现与模拟解耦」的更弱形态（对应其 Appearance/Visualizer 与组件状态思想，`page-47.txt:16-54`）。
