# Agent Note: 最值得抄的架构决策——定向事件总线 + 原型分发表

Status: implemented

## Problem

空间站模拟需要在同一世界里同时运行数百种规则：大气、电力、伤害、器官、化学、建造、门禁、AI……若每个新机制都直接调用其他系统的方法，任何一次修改都会扩散成“改一处崩十处”；若每个系统每 tick 全量扫描实体，实体数一多就出现 O(系统数 × 实体数) 的热循环。需要一种同时解决“解耦”和“查询成本”的通信原语：谁订阅、顺序如何、以及在处理器中途增删组件时如何保持安全。

## Decision

内容层与引擎采用“**定向事件总线（Directed Events）+ 按原型（Archetype）缓存的处理器分发表**”作为系统间的主要通信方式。

- **订阅**：系统在 `Initialize` 中用 `SubscribeLocalEvent<TComp, TEvent>(handler)` 声明“当实体拥有 `TComp` 时处理 `TEvent`”，或使用生成器支持的 `[SubscribeLocalEvent]` 方法特性（`Content.Shared/Metabolism/MetabolizerSystem.cs:39`）。处理器按 `(CompIdx, EventIdx)` 存入二级数组 `_compEventHandlersById`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:109`）；重复订阅在 `EntAddSubscription` 中直接抛 `InvalidOperationException`（`EntityEventBus.Directed.cs:430`）。
- **分发表缓存**：第一次在某原型（`Archetype`，由 `ulong[] Mask` 与 `CompIdx[] Components` 表示，`RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9`、`:16`、`:21`）的实体上抛某事件时，`BuildArchetypeEntries`（`EntityEventBus.Directed.cs:533`）遍历该原型的组件，收集订阅该事件的处理器并按 `Order` 稳定排序，写入 `EventData.Archetypes[dispatchIndex]`；之后每次触发只是一次数组索引加线性遍历。
- **安全迭代**：`EntDispatch`（`EntityEventBus.Directed.cs:562`）遍历的是共享且不可变的表；每个条目通过 `TryGetComponentForEvent` 现取组件并跳过已删除者，因此处理器在回调中增删组件不会破坏迭代，新加的组件也不会在本轮被误调用。广播与定向同时触发时由 `EntDispatchMerged`（`:583`）按同一 `Order` 归并。
- **顺序与冻结**：带顺序的订阅以 `orderType` 分组，由 `UpdateOrderSeq`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14`）做 `TopologicalSort.FromBeforeAfter`（`:52`）并校验“同一系统对同一事件的约束必须一致”；启动完成后 `LockSubscriptions`（`EntityEventBus.Directed.cs:395`）把字典冻结为 `FrozenDictionary`。
- **按引用结构体事件**：热事件一律 `[ByRefEvent] readonly record struct`（如 `BeforeDamageChangedEvent`、`DamageDealtEvent`，`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:252`、`:294`），由分析器强制 `ref` 用法（`RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17`），核心分发用 `ref Unit` 传参避免逐事件 JIT 特化。
- **延迟派发**：需要“本 tick 内暂不触发”的事件用 `QueueLocalEvent`（`RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156`），在 tick 末由 `ProcessEventQueue`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`）统一处理，切断重入链。

## Alternatives considered

- **直接在系统之间调用方法（服务定位/系统依赖注入）**：最强论据是最直观、IDE 可跳转、调试断点线性。但 SS14 内容层仍有 2,233 个 `[Dependency] ...System` 字段，若把它作为主要通信方式，新增规则必须修改调用方代码，数百个子系统会编织成网，且无法让“物品/器官/效果”在 YAML 中以组件组合参与；最终只在少数编排型系统（如 `AtmosphereSystem`、`RespiratorSystem`）保留系统级依赖，业务通信仍走事件。
- **每 tick 全量扫描组件并判断**：最强论据是实现最简单、无需维护订阅表与原型表。但代价是 O(系统数 × 持有组件实体数)，大型空间站后期不可接受；实际代码只在 `Update` 中对少量带节流/活跃标记的组件使用查询，离散变化点一律用事件。
- **反射/鸭子类型消息总线（按事件类型遍历所有实体）**：最强论据是灵活、无需组件索引。但它无法利用“实体是否拥有对应组件”这一先验，且会破坏按原型缓存分发；SS14 选择把事件绑定到组件类型，把接收者裁切前移到原型层。

## Consequences

- **收益**：新增规则（订阅者）不改动既有系统；分发热路径近似 O(该原型下订阅者数)；事件零分配；处理器顺序冲突与重复订阅在启动期暴露；配合方法级特性，约 1,464 处订阅由生成器统一完成，显著降低样板。
- **代价与已知上限**：事件链是隐式的，排错依赖日志、指标（`EntitySystemManager` 的 `robust_entity_systems_update_usage`）与调试覆盖层；订阅表在 `LockSubscriptions` 后不可变更，热重载/动态系统需要另行重建；每个新组件组合都会生成新的原型与分发表项，组合爆炸时内存增长（`Archetype.cs:11` 注明将来迁移到 Arch 查询）。若出现“为了传一个值而抛一串事件”的链式调用，应重访并改为显式编排。

## Verification

- `EntityEventBus.Directed.cs:430`、`:533`、`:562` 与 `EntityEventBus.Ordering.cs:14` 在当前主干保持上述结构；全仓库 `SubscribeLocalEvent<` 调用约 4,179 处、`[SubscribeLocalEvent]` 特性约 1,464 处，说明事件总线仍是主要通信机制。
- `RobustToolbox/Robust.Analyzers/ByRefEventAnalyzer.cs:17` 与 `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:72`（`RaiseComponentEvent` 的使用警告）表明边界约束仍是现行约定。
