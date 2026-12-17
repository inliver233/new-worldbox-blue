# Agent Note: ECS 数据组件与事件总线优先

Status: implemented

## Problem

Space Station 14 中，对象既可能是可被玩家控制的生物，也可能是耗电的机器、可破坏的家具或二者混合体。如果按传统继承树建模，`Borg`（机械生物）既需要 `BaseMob` 又需要“像机器一样从电网取电”，`Horse` 与椅子、Borg 共享“可被骑乘”却无法让所有 `BaseMob` 都继承 `BaseBuckleable`，最终只能复制代码或给不需要的对象塞能力（`src/en/robust-toolbox/ecs.md:18-59`）。同时，如果逻辑写在组件里（E/C 风格），对 `StackComponent.amount` 的任何修改都可能漏掉 dirty、外观更新与事件通知，组件之间也会形成难维护的相互依赖（`ecs.md:120-142`）。

## Decision

Space Station 14 / RobustToolbox 只采用“组件只存数据 + EntitySystem 承载全部行为 + 事件总线解耦”的 ECS 架构（`ecs.md:119-142`）。

- 组件继承 `Component`，标 `[RegisterComponent]`、`sealed partial`，字段用 `[DataField]` 暴露给 YAML；YAML 中组件名是类名去掉 `Component` 后缀（`src/en/ss14-by-example/adding-a-simple-bikehorn.md:155-174`）。组件可视为“带数据的 tag”，理想上实体只是 ID、组件按类型分数组存储（`ecs.md:422-431`）。
- 逻辑全部放在 `EntitySystem` 中：系统是自动创建的单例，`Initialize()` 里用 `SubscribeLocalEvent<...>` 订阅事件，用 `[Dependency]` 注入其他系统或 IoC 管理器（`ecs.md:153-174,258-308`）。系统公开方法构成 API，按约定实体参数在前、`Resolve` 在首行（`src/en/general-development/codebase-info/conventions.md:407-440`）。
- 事件分定向（对实体 raise，匹配该实体上的组件订阅者，更高效、支持生命周期事件）与广播两类；订阅可声明排序（慢路径，仅必要时用）（`ecs.md:313-331`）。事件模式包括不可变生命周期/信息事件，以及可取消（`CancellableEntityEventArgs`）、单处理者（`HandledEntityEventArgs`）、Ensuring（利用定向先于广播补组件）与 Method Event；Method Event 默认禁用，只允许在系统方法内部包装使用（`ecs.md:333-403`；`conventions.md:461-480`）。
- 组件字段公开，但用 `[Access(typeof(SomeSystem))]` / `[Friend(...)]` 约束只有配套系统可改；属性 setter 禁止逻辑，修改后由系统统一 `Dirty`、更新外观、抛事件（`conventions.md:362-379`；`ecs.md:120-122`）。
- 事件一律用 struct + `[ByRefEvent]` 按 `ref` 抛出，命名以 `Event` 结尾、处理器 `OnXxxEvent`；模拟内不用 C# event，DoAfter 等用事件而非 async（`conventions.md:485-512`）。

## Alternatives considered

- **传统 OOP 继承树（O/E 风格）** — 最强理由：类型层级直观、对象自带方法、封装私有字段最符合常见语言习惯，小项目开发最快。被否原因：成熟游戏对象会同时具备多个正交维度能力（生物/机器/可破坏/可骑乘/可储液），继承树导致能力错配、代码复制和“所有 mob 都继承不该有的能力”（`ecs.md:18-59`）；逻辑随组件扩散后难以保证同步与事件副作用（`ecs.md:120-142`）。
- **E/C（组件内带逻辑的 Unity 风格）** — 最强理由：组件自包含数据与方法，调用直观，不需要为每个操作写系统 API。被否原因：组件间会形成紧耦合，且无法系统化处理 dirty、appearance、事件等横切关注点；项目明确宣称“E/C 架构不会被接受，今后只使用 ECS”（`ecs.md:120-122,411-413`）。
- **用组件接口表达行为（旧做法）** — 最强理由：多态调用自然，类型系统能检查能力。被否原因：接口带来较差性能，且意味着组件必须持有逻辑，违背数据组件原则；改为系统 + 事件后“显著更快、更灵活、更可维护”（`ecs.md:419-420`）。

## Consequences

- **收益**：能力组合自由（Borg=Damageable+PlayerControllable+Buckle+PowerReceiver，咖啡机=Damageable+PowerReceiver+SolutionContainer+SolutionProducer，`ecs.md:61-111`）；所有状态变更集中到系统，网络 dirty、外观、事件通知不易遗漏；事件让内容与 mod 可在不改核心代码的情况下拦截或扩展行为。
- **代价与已知上限**：失去组件内封装，只能靠 `[Access]`/评审/文档约束；每个字段变更需要系统 setter，样板代码增加；旧代码仍存在共享抽象组件等违例（`src/en/ss14-by-example/prediction-guide.md:670`）；Method Event 历史上被滥用，需要规范与评审持续清理（`ecs.md:386-389`）。当系统数量增长时，若事件设计缺乏约定会退化为隐式耦合；文档建议两组件协作优先避免关系，其次设 `ABSystem`（`ecs.md:433-436`）。
- **重访信号**：出现大量跨系统隐式事件链难以追踪、组件字段被非配套系统直接修改、或需要把事件/组件迁移到非 C# 平台时。

## Verification

- 规范：`conventions.md:362-383`（组件访问控制、逻辑只在系统）、`conventions.md:461-511`（事件规则）。
- 示例代码：`ecs.md:144-256`（`FooSystem`/`FooComponent`/`FooInteractCounterChangedEvent` 完整示例）、`adding-a-simple-bikehorn.md:155-307`。
- 已知例外与债务：`prediction-guide.md:670`（共享抽象组件为旧代码）、`ecs.md:386-389`（Method Event 清理历史）。
