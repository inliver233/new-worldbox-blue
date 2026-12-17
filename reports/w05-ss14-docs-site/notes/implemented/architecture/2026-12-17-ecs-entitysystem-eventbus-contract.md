# Agent Note: SS14/RobustToolbox 的 ECS 契约——组件纯数据、System 持逻辑、事件总线通信

Status: implemented

## Problem

调研 Space Station 14 官方文档站（docs.spacestation14.com）时，需要把「ECS 到底怎么分工」固化成可离线引用、可迁移到自研引擎的规则。在线文档中 ECS、组件、EntitySystem、事件、Serialization、Conventions 等页面分散在多个章节，且文档明确写着「不要再写带逻辑的组件」「Method Event 被禁止」「事件应当是 by-ref struct」等强约束；如果不把这些约束合成为一份契约，下游很容易只记住『ECS=组件+系统』的口号而漏掉真正决定可维护性的边界（谁是唯一能改组件的地方、事件如何定向/广播、Dirty 与网络同步如何挂钩）。

## Decision

我们把官方文档表达的 ECS 契约归纳为以下 8 条，并以此作为阅读源码与评估自研引擎的检查表（依据见 `web_refs/w05-ss14-docs-site/page-01.txt`、`page-71.txt`、`page-42.txt`、`page-43.txt`）：

1. **组件只存数据或当标记**：组件类标注 `[RegisterComponent]`，`sealed partial`，继承 `Component`，字段用 `[DataField]` 暴露给 YAML；不允许在组件里写行为逻辑（`page-01.txt:105-113`、`page-42.txt:253-330`）。
2. **逻辑全部在 `EntitySystem`**：系统是单例，按类自动注册；通过 `[Dependency]` 注入其他系统或 IoC 管理器；系统内所有对组件的修改都封装为公开 API 方法，方法签名约定为 `Entity<T?>` 在前、其余参数在后，方法体第一步 `Resolve`（`page-01.txt:240-290`、`page-71.txt:424-474`）。
3. **通信走事件总线而非直接互相引用**：定向事件 `RaiseLocalEvent(uid, ev)` 优先（更高效、可配合组件生命周期），广播事件用于无实体绑定的通知；`RaiseLocalEvent` 默认不广播，需要 `broadcast: true` 或重载（`page-01.txt:293-309, 429-435`）。
4. **事件模式清单**：不可变事件（lifestage：`ComponentAdd/Init/Startup/Shutdown/Remove`；informative）；可变事件（cancellable/Attempt 继承 `CancellableEntityEventArgs`；handled 继承 `HandledEntityEventArgs`；ensuring 组合 directed+broadcast；method event 被文档标为「除非清楚在做什么否则别用」）（`page-01.txt:311-385`）。
5. **事件写法规范**：类名以 `Event` 结尾；广播且涉及实体的事件要携带实体属性；输入参数只放在构造函数；优先 struct by-ref 事件并标 `[ByRefEvent]`，`RaiseLocalEvent(ref ev)`；处理器命名 `OnXEvent`；EventBus 优先于 C# event（`page-71.txt:527-565`）。
6. **Method Event 禁令与例外**：禁止直接 Raise 方法型事件去执行动作，必须先有 `EntitySystem` 公开方法，再由系统内部 Raise 事件（`page-71.txt:499-519`）。
7. **生命周期差异**：服务端系统寿命≈进程；客户端系统随连接建立/断开创毁，客户端清理逻辑必须谨慎（`page-01.txt:246-251`）。
8. **与网络同步的接口**：组件字段变化后必须 `Dirty(uid, comp)` 才会在下一 tick 生成组件状态发给客户端；自动联网用 `[NetworkedComponent]` + `[AutoGenerateComponentState]` + `[AutoNetworkedField]`（`page-43.txt:23-57`、`page-49.txt:30-38`）。

典型最小系统骨架（`page-01.txt:140-207`）：

```csharp
public sealed class FooSystem : EntitySystem
{
    [Dependency] protected readonly SharedAppearanceSystem _appearanceSystem = default!;

    public override void Initialize()
    {
        SubscribeLocalEvent<FooComponent, ComponentInit>(OnFooInit);
        SubscribeLocalEvent<FooComponent, InteractUsingEvent>(Handle);
        SubscribeLocalEvent<MoveEvent>(OnEntityMove);
    }

    public void SetInteractCounter(Entity<FooComponent?> ent, int count)
    {
        if (!Resolve(ent, ref ent.Comp)) return;
        ent.Comp.InteractCounter = count;
        RaiseLocalEvent(ent, new FooInteractCounterChangedEvent(old, count)); // directed
    }
}
```

## 可迁移的边界划分（对象模型速查）

| 概念 | 载体 | 职责 | 禁忌 |
|---|---|---|---|
| 实体标识 | `EntityUid`（包装 `Entity<T>` 带 Comp/Owner） | 仅身份；组件另存 | 不要把它当对象引用长期缓存于跨网络数据 |
| 组件 | `Component` 子类 / 未来可 struct | 数据字段、YAML `[DataField]` | 任何逻辑、私有封装（文档 FAQ 明确反对） |
| 行为 | `EntitySystem` 单例 | 事件订阅、公开 API、修改组件后 Dirty | 在组件里写方法；系统之间靠静态/直接抓取耦合 |
| 事件 | `EntityEventArgs` / `[ByRefEvent]` struct | 定向或广播通知、Attempt/Handled 协作 | 在事件处理器里做重逻辑却不 Dirty；C# event 用于模拟层 |

## Alternatives considered

### 为什么不用 Unity 式 E/C（组件里带方法与消息）？
这是 SS14 文档明确回顾的历史路线（`page-01.txt:393-407`）：组件内方法让组件互相耦合、难以并行；接口方案性能差且同样迫使组件持逻辑。文档的结论是 E/C（组件消息）不适用于本项目，只保留纯数据组件 + System + EventBus。

### 为什么不用「直接调用其他 System 方法」替代事件？
系统之间确实允许 `[Dependency]` 并直接调用公开方法，但文档把事件作为解耦扩展点：订阅者可以拦截/响应而无需改原系统（`page-01.txt:361-371`）。实际约定是「跨系统动作 = 被 System 方法包装的事件」，而非完全禁止事件。我们保留这一混合方式，因为纯方法调用会让功能扩展必须修改既有代码。

### 为什么不用 C# 原生 event 做模拟层通知？
文档指出 C# event 易泄漏，尤其组件频繁增删时；C# event 只推荐用于 UI 等 out-of-simulation 场景且必须退订（`page-71.txt:555-560`）。因此不采用。

## Consequences

- 收益：组件可被序列化/复制/校验统一处理（`page-03.txt` 的 DataDefinition 体系）；事件总线带来可插拔拦截点（Attempt/Handled）与可预测的扩展方式；客户端/服务端可共享同一套 Shared 逻辑，为 prediction 打基础（`page-43.txt`、`page-49.txt`）。
- 代价：模板代码多（每个行为都要 Component+System+Event 三类）；所有修改必须显式 Dirty，否则网络不同步；文档明确承认客户端系统生命周期与会话绑定，清理责任落在内容开发者身上（`page-01.txt:246-251`）。
- 调试成本：事件是隐式分发，文档推荐依赖 `explain`/VV/集成测试来验证（`page-12.txt`、`page-74.txt`、`page-54.txt`）。
