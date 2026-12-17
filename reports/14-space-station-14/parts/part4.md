## 11. 可直接迁移到自研 WorldBox-like 的设计清单

WorldBox-like 的核心风险不是“单点算法不会写”，而是“元素、物种、建筑、灾害、生态、外交、战争叠到几十上百种后，规则互相调用导致改一处崩十处”。下面按 Must/Should/Nice 给出可迁移清单；每条给出机制、原因、落地要点、来源锚点与适配代价。

### Must（强烈建议抄）

**M1. 定向事件分发表（原型缓存 + 按引用结构体事件）**
- 机制：订阅按“组件类型 × 事件类型”注册；首次在某组件组合（原型的位掩码）上触发事件时，把该组合下订阅的处理器按顺序固化成数组缓存；触发时只遍历该数组并逐个取组件（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；原型 `Archetype` 见 `Archetype.cs:9`）。
- 为什么有效：把“谁能处理这个事件”的判定从运行时查表变成一次缓存命中后的线性遍历；处理器可以安全增删组件；事件按 `ref` 传递零分配。
- 落地要点（WorldBox 自研 ECS）：组件类型 ID 用静态泛型计数器（`CompIdx.cs:57`）；实体→组件用 `ComponentId -> 容器`；为每个“组件组合（archetype）”缓存在此组合上的已排好序处理器数组；事件结构体标 `[ByRefEvent]`；增加 `broadcast` 合并遍历（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:583`）。
- 适配代价：需要从零实现或使用现成 ECS（如 Arch/DefaultEcs）；`[Access]` 访问控制与源码生成需额外投入，但核心分发约 200–400 行即可做出最小可用版。

**M2. 组件/实体生命周期 + 单一 `MapInit` 初始化点**
- 机制：组件 `LifeStage` 五步推进（Add→Init→Startup→Shutdown→Remove），实体在地图加载完毕统一点抛 `MapInitEvent`（`EntityManager.LifeCycle.cs:16` 到 `:87`；`EntityManager.cs:1084`）。
- 为什么有效：跨组件/跨系统的初始依赖只需等 `MapInitEvent`，避免“构造顺序依赖”；资源在 `ComponentInit` 申请、`ComponentShutdown` 释放，防止泄漏。
- 落地要点：组件生命周期枚举；生成时 `AllocEntity → LoadComponents → Initialize → Start → MapInit`；`MapInitEvent` 只抛一次并可在重载时重抛；`[UnsavedComponent]` 区分不存盘组件。
- 来源锚点：`EntityPrototype.cs:264`、`:320`；`Content.Server/Power/EntitySystems/PowerNetSystem.cs:46` 到 `:66`。
- 适配代价：中；需要保证“删除延迟到 tick 末”。（`EntityManager.cs:313` 的 `ProcessQueueudDeletions`）

**M3. 组件脏标记 + 增量状态同步/存档**
- 机制：`Dirty(uid, comp)` 更新 `LastModifiedTick` 并触发 `EntityDirtied`；服务端只发送脏实体/组件，客户端 `ResetPredictedEntities` 按 tick 比较回滚（`EntityManager.cs:441`；`ClientGameStateManager.cs:704`）。
- 为什么有效：对“每 tick 只有少量实体变化”的模拟（WorldBox 的绝大多数时刻）能把网络/序列化成本压到与变化量成正比；也是回放、存档增量与 PVS 的数据基础。
- 落地要点：`LastModifiedTick` + 每 tick 环形脏集合；组件 `GetState/HandleState` 幂等；把状态定义成可序列化的 `State` 对象，生成器可选自动生成。
- 适配代价：单机游戏可简化掉网络层，但建议保留“脏标记 + 可序列化快照”用于存档、回放、LOD 更新与 Undo。

**M4. 领域级时间片预算状态机（用于瓦片/大气/生态模拟）**
- 机制：`AtmosTime = 1/15s` 的慢频更新 + `atmos.max_process_time=3ms` 的时间预算 + 每个网格的 `AtmosphereProcessingState` 跨帧状态机 + `Stopwatch` 每 30 步检查一次并在超时处保存进度（`AtmosphereSystem.Processing.cs:620`、`:682`、`:700` 到 `:812`；`Content.Shared/CCVar/CCVars.Atmos.cs:123`、`:129`）。
- 为什么有效：把“全地图每个 tick 都要算”改写成“每帧只花固定毫秒，跨帧续跑”，避免大地图后期掉帧；同时保证同一个网格的阶段顺序不被打乱。
- 落地要点（WorldBox 版）：把温度/湿度/风/水流/植被扩散做成“活跃格集合 + 每帧预算 + 阶段状态机（先收集变化源，再传播，再结算伤害/生长，再渲染脏标记）”；每个阶段用 `Stopwatch`/固定处理数检查预算；超时即 `Paused=true` 保存游标。
- 适配代价：低到中；注意状态机的状态必须可序列化进存档，否则读档会重算或卡顿。

**M5. 数据驱动 + 原型继承 + 生成计划缓存**
- 机制：YAML 原型带 `parent`/`abstract` 继承与组件字段覆写（`EntityPrototype.cs:145`、`:157`；`crowbars.yml`）；`EntitySpawnPlan` 预编译生成路径，`EntitySerializer.PrototypeCache` 只存与原型不同的字段（`EntityPrototype.cs:255`、`:320`；`EntitySerializer.cs:102`）。
- 为什么有效：新物种/建筑/元素绝大多数是数据条目；原型成为“唯一事实来源”；修改数值不需要重编译。
- 落地要点：定义 `EntityPrototype { id, parent, abstract, components[] }`、原型合并规则（字典深合并/字段覆盖）；在加载时预计算 spawn plan；为每个原型种类建立继承图并校验必填字段。
- 适配代价：中；需要配套 YAML Linter（见 M6）与字段类型校验，否则数据错误在运行期才暴露。

**M6. 编译期/CI 门禁：分析器 + 源码生成 + YAML 校验 + 集成测试**
- 机制：`Robust.Analyzers`（ByRef、MustCallBase、Access、EntitySystemName 等）与三个生成器；`Content.YAMLLinter` 起真实 server/client 实例执行 `ValidateDirectory`/`ValidateStaticFields`（`Content.YAMLLinter/Program.cs:81` 到 `:104`）；CI 在 PR 上运行 YAML Linter 与 `Content.Tests`/`Content.IntegrationTests`（`.github/workflows/yaml-linter.yml:48`、`.github/workflows/build-test-debug.yml:53` 到 `:61`）。
- 为什么有效：几千个系统/组件与上万原型时，口头约定必然腐化；机器检查把提交门槛前置。
- 落地要点（最小集）：① 原型验证器（字段名/类型/引用 ID/静态常量引用）；② 事件“按引用订阅/抛出”检查；③ 属性访问限制（若语言支持）；④ 可复现的集成测试池（起真实模拟 N tick 后断言）。
- 适配代价：中；YAML Linter 的“起游戏实例”做法较重，可先用静态 schema 校验代替，再逐步加“冒烟模拟”。

### Should（值得抄，按需裁剪）

**S1. 声明式系统顺序 + 事件顺序拓扑排序。** `UpdatesAfter/UpdatesBefore` 与 `orderType + before/after` 均由拓扑排序解析，冲突启动期抛错（`EntitySystemManager.cs:244`；`EntityEventBus.Ordering.cs:14` 到 `:60`）。代价是要做“商类型冲突校验”。

**S2. 活跃集合标记组件 + 暂停体系。** `ActiveNPCComponent`/`ActiveDoAfterComponent` 只用来让 `Update` 枚举“醒着”的实体（`Content.Server/NPC/Systems/NPCSystem.cs:100` 到 `:130`）；地图/实体暂停与 `[AutoGenerateComponentPause]` 自动平移计时器（`SharedMapSystem.Pause.cs:36` 到 `:52`；`ComponentPauseGeneratorAttributes.cs:20` 到 `:38`）。WorldBox 的动物/文明/军队很适合用“活跃集合”，远优于全量查询。

**S3. 世代索引句柄（Generational Handle）。** `NodeId(Index, Generation)` + `GenIdStorage<T>` 用数组+世代实现 O(1) 查找并防悬空（`Content.Server/Power/Pow3r/PowerState.cs:26`、`:84` 到 `:130`）。适合做“文明/村民/建筑 ID 池”，尤其在被销毁/重建频繁的模拟里。

**S4. 数据驱动的“效果 + 条件”组合（EntityEffects/EntityConditions）。** 试剂/魔法/事件不必每种写一个类，而是 YAML 组合效果组件与条件组件，并带预测随机（`SharedEntityEffectsSystem.cs:80`、`:113`）。WorldBox 的“神迹/诅咒/祝福/疾病”可完全照搬这种“效果条目 + 条件条目 + 概率 + 缩放”的 DSL。

**S5. 化学/反应图按反应物索引 + 修改即重算。** 溶液修改 → `UpdateChemicals` → `FullyReactSolution`；反应用 `FrozenDictionary<reactant, List<Reaction>>` 索引（`ChemicalReactionSystem.cs:38` 到 `:43`、`:273`；`SharedSolutionContainerSystem.cs:403`）。WorldBox 若要做“元素反应/生态演替规则”，这套“按反应物索引 + 反应原型 + 条件/产物”很直接。

**S6. HTN + 可中断 JobQueue（仅当需要复杂个体 AI 时）。** `HTNPlanJob` 显式栈 + 分支回溯 + 黑板副作用回滚 + 时间片挂起（`HTNPlanJob.cs:39` 到 `:205`；`Content.Server/NPC/HTN/HTNSystem.cs:26`、`:478`）。WorldBox 的“村民/士兵”若数量上千，不应每个都做完整 HTN 规划，建议只给英雄/队长用，普通单位用轻量状态机或效用评分。

**S7. 分层并行求解（仅限互不依赖的层）。** 电网按高度分层并行（`BatteryRampPegSolver.cs:37` 到 `:70`）；大气压力伤害按批并行 + SIMD（`AtmosphereSystem.DeltaPressure.cs:46` 起）。WorldBox 的“各区域独立气候/生态/人口统计”可按区域并行，但凡是共享全局状态（外交、全局事件）不要并行。

**S8. 向后兼容的“原型 ID 迁移表”。** `Resources/migration.yml` 把旧实体 ID 映射到新 ID/删除，使旧地图/旧存档继续可读。WorldBox 做长期内容更新时，元素/物种 ID 的改名迁移表是低成本高回报。

### Nice（锦上添花）

- **N1. 基准测试进仓库**：`Content.Benchmarks` 以真实地图实测 PVS、查询、大气反应（`Content.Benchmarks/PvsBenchmark.cs` 等），把性能回归变成可重复实验。WorldBox 可用它测“10 万人口 tick 耗时”“全图生态传播耗时”。
- **N2. 回放录制**：`IReplayRecordingManager.RecordServerMessage`（`IReplayRecordingManager.cs:29`）记录网络消息流 + 初始状态供回放调试；单机可记录“随机种子 + 输入事件流”做确定性回放。
- **N3. 热重载原型**：`PrototypesReloadedEventArgs` 驱动缓存刷新（`PrototypeManager.cs:341`；`DamageableSystem.Events.cs:138`）。适合改数值即见效的内容迭代。
- **N4. 调试可视化与管理员权限门控**：HTN 计划文本、NodeVis 电网图、GasTileOverlay 等只在 `AdminFlags.Debug` 下开放（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:79`；`Content.Server/NPC/HTN/HTNSystem.cs:47`）。WorldBox 应预留“上帝调试面板”展示事件流、系统耗时、AI 规划。
- **N5. 地图离线渲染**：`Content.MapRenderer` 不启动游戏即可出图，适合内容审阅与文档。

## 12. 避坑、失败教训与未竟之处

以下全部来自源码中的 TODO/FIXME、`[Obsolete]`、作者注释与显式限制；每条给出触发条件与应对建议。

### 12.1 真实踩坑与限制

1. **大气归档每瓦片分配是 LINDA 的已知最大热点。** `AtmosphereSystem.LINDA.cs:121` 的 `TODO ATMOS` 明说 `Archive` 的 `new GasMixture(tile.Air)` 占 LINDA 约 1/5 时间，建议把 `GasMixture` 改成 struct 或 InlineArray 的 FauxGasMixture。触发条件：活跃瓦片多（开火、破口、大房间换气）。迁移建议：WorldBox 的“瓦片环境”数据用值类型/池化数组，不要每周期 new 对象。
2. **组件状态生成器不是增量生成器。** `ComponentNetworkGenerator.cs:12` 自述“不是增量生成器，以后修”，`ComponentFactory.RegisterNetworkedFields` 还限制单组件最多 32 个网络字段（超过抛 `NotSupportedException`，`ComponentFactory.cs:201` 到 `:207`）。触发条件：组件/字段规模膨胀后编译变慢；字段超 32 需拆分组件。迁移建议：把状态生成限制在必要组件，优先手写/简单生成。
3. **查询仍基于组件字典，而非按原型过滤。** `Archetype.cs:11` 注释“将来会用 Arch”；`EntityQueryEnumerator`（`EntityManager.Components.cs:2698` 起）对第一组件枚举字典再逐个校验后续组件与暂停。触发条件：极多实体、宽泛查询、实体缺少第二组件的比例高时浪费迭代。迁移建议：WorldBox 人群模拟一定要做真正的按原型查询或 SoA 列存，不要原样照搬字典枚举。
4. **物理碰撞的预测误判不可避免。** `SharedPhysicsSystem.cs:277` 到 `:296` 的长注释解释：物理步进导致的位置变化与输入导致的位置变化，客户端无法判断碰撞是否已包含在服务器状态中，因此总会存在 mispredict。触发条件：预测玩家推入接触、多人碰撞。迁移建议：单机可忽略；若做多人，接受“碰撞事件只由服务器权威触发、表现层平滑”而不是强行预测。
5. **电力系统每 tick 全量查询组件。** `Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` 附近 TODO：应改为在求解器步骤中收集变化实体，而不是 `EntityQueryEnumerator` 全扫所有 `ApcPowerReceiverComponent` 再 `CloseToPercent` 比较。触发条件：大量用电设备（数千 APC/机器）。迁移建议：WorldBox 的“建筑/单位状态变化派发”应使用脏列表/变更队列。
6. **爆炸生成不可被时间预算中断，且全局暂停标志不是引用计数。** `ExplosionSystem.Processing.cs:92` 的 TODO：“允许爆炸生成被时间限制中断，目前只保证生成新爆炸前至少剩 1ms”；`NodeGroupSystem.PauseUpdating` 是单个公共 `bool`（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56`），爆炸开始时置真、结束时置假；`Catastrophic` 并发场景（多个大爆炸交叠）可能提前恢复更新 [推断]。迁移建议：用引用计数/作用域令牌管理“临时暂停派生系统”，并在生成阶段也做预算切分。
7. **PVS 脏缓冲长度硬编码、不随 tickrate 调整。** `PvsSystem.cs:45` 到 `:47` 的 TODO 与注释：`DirtyBufferSize = 20` 且没做成 cvar；注释指出高延迟客户端（ping > Buffer/TickRate ≈ 0.67s）会退化为“每个实体都是首次进入”，而 PVS 预算很容易被压垮。触发条件：跨洲联机/高丢包。迁移建议：预算与缓冲随玩家延迟自适应，或用可靠增量基线。
8. **客户端“新进入实体预算”之所以只有 50，是因为实体生成/反序列化是卡顿热点。** `CVars.cs:312` 到 `:315` 注释原话：“If ever entity spawning isn't hot garbage, this can be increased.” 这提醒：**批量生成实体的成本（反序列化 + 组件 Init/Startup + 网络消息）是引擎级瓶颈**，WorldBox 的“一次生成上千村民/建筑/粒子”必须走池化/延迟批量，而不是逐个完整 Spawn。
9. **YAML Linter 对继承自抽象父原型的错误会报错文件名。** `Content.YAMLLinter/Program.cs:41` 到 `:42` 的 TODO 说明行/列正确但文件名可能指向子原型文件。触发条件：抽象父原型字段写错。迁移建议：校验输出同时给“定义所在原型 ID + 最终来源文件”。
10. **测试环境与真实网络路径不一致催生了 `#if !DEBUG` 补丁。** `DoAfterComponent.cs:35` 到 `:50` 的注释：集成测试不真正序列化网络消息而按引用拷贝对象，导致客户端缓存状态被服务器直接改写；Debug 下被迫拷贝整个 `DoAfters` 字典才能测取消动作。迁移建议：测试尽量走真实序列化往返，或明确区分“逻辑状态/网络状态”不可变对象。
11. **`EntitySystem.Get<T>()` 静态服务定位器已废弃。** `EntitySystem.cs:293` 起 `[Obsolete("Either use a dependency, resolve and cache IEntityManager manually, or use EntityManager.System<T>()")]`。迁移建议：系统依赖一律构造注入，避免热路径里 `IoCManager.Resolve`。
12. **直接组件事件 `RaiseComponentEvent` 被警告不得在内容中使用。** `EntityEventBus.Directed.cs:72` 注释：仅因组件网络源码生成器需要才非 internal，随时可能收回。迁移建议：WorldBox 不要把“直接唤醒某组件”当通用机制。
13. **当年把寻路队列改多线程失败了。** `JobQueue.cs:49` 到 `:51` 注释：“要么很慢，要么我当时用信号量用错了”。这说明并发收益依赖负载形态；先测量再并行。
14. **Monstermos 撕地板与超导默认关闭。** `CCVars.Atmos.cs:55` 附近 警告 `monstermos_rip_tiles` 会造成严重视觉对比问题并降低视障玩家可玩性；`:94` 直言超导默认关闭是因为“superconduction is awful”。迁移建议：物理真实感与可读性/性能冲突时默认选后者，并把真实感做成 cvar。
15. **HTN 计划的运行时状态不存档。** `Content.Server/NPC/HTN/HTNComponent.cs:24` 的 `// TODO FULL GAME SAVE serialize this?`；读档后 NPC 需重新规划。迁移建议：WorldBox 的 AI 状态尽量“可由黑板/世界状态重建”，不要存大块短期计划。
16. **伤害事件的 by-ref 迁移与过时事件并存。** `DamageableSystem.cs:83` 到 `:84` 与 `Content.Shared/Damage/Systems/DamageableSystem.API.cs:143` 到 `:145` 都留有 `// TODO DAMAGE: byref struct event`；`DamageChangedEvent` 已标 `[Obsolete]`（`Content.Shared/Damage/Systems/DamageableSystem.Events.cs:307`），但 `MobThresholdSystem` 等仍订阅它。迁移建议：新项目一开始就用稳定的事件契约和版本化字段。
17. **预测随机仍是占位。** `SharedEntityEffectsSystem.cs:118` 附近注释“TODO: Replace with proper random prediction when it exists”，当前用 `PredictedProb(tick, netEntity, user)` 派生伪随机，可能与服务器序列不一致。迁移建议：WorldBox 若需要可回放/联机，统一随机源（seeded PRNG per tick+entity 或 hash），不要混用系统 Random。
18. **爆炸/事件等巨型 YAML 的“slop”被作者自嘲。** `EventManagerSystem.cs` 在 `RunRandomEvent` 注释里说用实体表选事件会引入“massive amount of YAML slop”，但权衡后仍复用 `EntityTable`。迁移建议：数据驱动不等于所有逻辑都塞 YAML，复杂选择逻辑仍应留在代码。

### 12.2 “不要照抄”清单

- **不要把系统—系统依赖当成解耦。** 内容层 2,233 个 `[Dependency] ...System` 字段说明它并没有做到“系统之间零引用”。WorldBox 应把关系限制在少量门面系统（世界、指令、事件），让绝大多数系统只依赖组件存储与事件总线。
- **不要照抄“字典枚举式查询”**（见 12.1 第 3 条）；大地图大量单位必须上列式/原型迭代。
- **不要照抄 `PauseUpdating` 这种全局 bool 暂停**；用作用域引用计数。
- **不要照抄“每 tick 全量遍历组件再比较”**（PowerNetSystem TODO 的写法）；用脏列表。
- **不要照抄由代码生成的 `ComponentState` 的 DEBUG 特判**；保持状态对象不可变/深拷贝语义。
- **不要在没有度量前并行化**（JobQueue 寻路的失败尝试）；先做预算与单线程优化，再按独立层并行。
- **不要把“每 tick 每瓦片 new 对象”带进生产**（LINDA Archive 1/5 耗时的教训）。
- **不要过早引入 HTN 给所有单位**：SS14 的 HTN 配了 128/ tick 的轮转上限与 4ms 队列预算，说明其单 NPC 规划成本不低。

## 13. 关键源码导读路径

以下 20 条按“从引擎心脏到内容机制”的顺序排列，路径相对仓库根：

1. `RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140` — 主循环：固定 tick 累加器、`MaxQueuedTicks=5`、`Tick/Update/Render` 三段、软锁检测。
2. `RobustToolbox/Robust.Server/BaseServer.cs:726` — 服务器一 tick 的完整编排（PreEngine → 计时器 → `EntityManager.TickUpdate` → `PostEngine` → `SendGameStateUpdate`）。
3. `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272` — tick 四阶段（系统更新 → 事件队列 → 删除队列 → 组件回收）与 `Dirty`（`:441`）。
4. `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:140` — 系统反射发现、`AutoSubscriptions`、拓扑排序执行顺序（`:244` 到 `:290`）与逐系统计时（`:326`）。
5. `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:25` — 系统基类：`UpdatesAfter/Before`、`Update/FrameUpdate`、事件 Proxy、`RaiseNetworkEvent`。
6. `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:430` — 定向订阅注册、重复检查与 `LockSubscriptions`（`:395`）；`BuildArchetypeEntries`（`:533`）与 `EntDispatch`（`:562`）。
7. `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` — 事件处理器序号的拓扑排序与同系统约束一致性校验（`:33` 到 `:50`）。
8. `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9` — 原型位掩码与增删边缓存（引擎事件分发的关键数据结构）。
9. `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16` — 组件五个生命周期阶段与 `ComponentAdd/Init/Startup/Shutdown/Remove` 事件。
10. `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:255` — 实体原型继承、组件注册表、`GetLoadPlan`/`LoadEntityFromPlan`（`:320`）与 `ComponentRegistry`（`:484`）。
11. `RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.cs:256` — 子步进 `SimulateWorld`（`:150` 的 `UpdateSubsteps`、`:275` `FindNewContacts`、`:307` `Step`）。
12. `RobustToolbox/Robust.Shared/GameObjects/Systems/SharedMapSystem.Grid.cs:868` — 瓦片写入与 `TileChangedEvent` 批量抛出（`:948`）；配合 `MapChunk.cs:18` 与 `MapGridComponent.cs:34`。
13. `RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202` — `SendGameStates` 全流程；`PvsSystem.Dirty.cs:50` 环形脏缓冲；`PvsSystem.Chunks.cs:44` 区块重建。
14. `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` — `PredictTicks` 输入重放；`ResetPredictedEntities`（`:704`）逐组件回滚；`ApplyGameState`（`:435`）。
15. `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` — 大气跨帧状态机与预算；`ProcessAtmosphere`（`:682`）；`AtmosphereSystem.LINDA.cs:11` 单格扩散与归档热点的 TODO（`:121`）。
16. `Content.Shared/Atmos/GasMixture.cs:18` — 气体模型与理想气体压强（`:50`）；`Content.Shared/Atmos/TileAtmosphere.cs:13` 瓦片大气字段；`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Monstermos.cs:29` 区域均衡。
17. `Content.Server/Power/EntitySystems/PowerNetSystem.cs:276` — 电网每 tick 求解编排；`Content.Server/Power/Pow3r/BatteryRampPegSolver.cs:37` 分层并行；`PowerState.cs:84` 世代索引存储。
18. `Content.Shared/Damage/Systems/DamageableSystem.API.cs:120` — `ChangeDamage` 事件管线的起点；`DamageableSystem.Events.cs:219` 伤害落账与 `:189`/`:198` 状态同步；`MobThresholdSystem.cs:410` 阈值联动。
19. `Content.Server/NPC/HTN/HTNSystem.cs:342` — 计划执行与重规划；`HTNPlanJob.cs:39` 规划器回溯；`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:100` 寻路批处理与并行。
20. `Content.YAMLLinter/Program.cs:81` — 用真实服务端/客户端校验全部原型；配套 `RobustToolbox/Robust.Analyzers/EntitySystemNameAnalyzer.cs:23`、`ByRefEventAnalyzer.cs:17` 与 `Content.IntegrationTests/PoolManager.cs:75`。

## 14. 局限与未验证项

- **客户端表现层未深读。** `Content.Client` 的 1,563 个 C# 文件与 402 个 XAML 中，本轮只读了入口、预测相关与少量 UI 关键点；Sprite/Overlay/UI 控件/音频系统的实现细节、渲染批处理与客户端帧率优化未系统核验。
- **若干内容子系统只做了索引级扫描**：门与门禁（`Content.Server/Doors`）、机械（`Content.Server/Machines/EntitySystems`）、制造与研究（`Research`、`Lathe`）、物流（`Cargo`、`Delivery`）、航天飞机（`Shuttles`）、辐射（`Radiation`）、液体泼溅（`Fluids`）、Xenoarch、Rogue AI 等未逐文件精读，报告中的描述只在这些机制作为例子被其他已读源码引用时出现。
- **RobustToolbox 的渲染、音频、网络传输底层（Lidgren/NetSerializer）、XAML 编译器与 LoaderApi** 未深入；关于回放仅核对了 `IReplayRecordingManager` 与 `Content.Replay` 的存在，未验证回放文件的完整格式与确定性边界。
- **Mod 加载的真实行为**仅从 `ModLoader` 存在与 `BaseServer` 的 `ModUpdateLevel` 调用推断；未验证第三方 mod 如何声明、是否支持热加载、是否存在版本兼容检查。
- **服务器数据库与账号系统**（EF Core 模型、迁移）未深读；`Content.Server.Database` 的 `Migrations/` 存在但未核对版本迁移策略。
- **性能数字**：本报告只引用源码中的常量与作者注释（如 LINDA Archive 占 1/5 时间、Bayers 分层网络数量），没有运行基准测试，因此没有实测吞吐/FPS；`Content.Benchmarks` 的代码是“如何测”的证据，而非结果数据。
- **`[推断]` 标记项**：`PauseUpdating` 在并发大爆炸情形下的竞态风险（`Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56` 与 `ExplosionSystem.Processing.cs` 的 `SleepNodeSys` 交互）为推断，未构造场景验证；地图格式与原型迁移机制的独立性亦为归纳。
- **锚点时效**：行号基于 commit `e283f8c306a0e4a610d14007e46834db434040ff`，后续主干提交可能使行号漂移；本报告同时给出符号名以便复核。

## 15. 架构自测：十个必须能回答的问题

**（1）入口到第一帧模拟的完整调用链？**
服务端入口 `Content.Server/Entry/EntryPoint.cs:81` 的 `PreInit` 注册 IoC，`Init`（`:94`）调用 `Dependencies.BuildGraph()`、`_factory.DoAutoRegistrations()`（`:105`，反射扫描 `[RegisterComponent]`）、`GenerateNetIds()`（`:108`）。引擎侧 `BaseServer` 在启动时把 `GameLoop.Tick` 绑定到 `Update`（`RobustToolbox/Robust.Server/BaseServer.cs:555`）。主循环 `GameLoop.Run()`（`RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140`）按累加器进入 `while (accumulator >= tickPeriod)`（`:213`）并触发 `Tick`（`:243`/`:248`）→ `BaseServer.Update`（`BaseServer.cs:726`）；`Update` 先做 mod/计时器/异步任务，再调用 `_entityManager.TickUpdate`（`:755`）→ `EntitySystemManager.TickUpdate`（`EntitySystemManager.cs:326`）按拓扑序调用每个系统的 `Update(frameTime)`。第一帧模拟即在这一刻发生。

**（2）一次 tick/step 的状态变化顺序与系统依赖？**
`EntityManager.TickUpdate`（`EntityManager.cs:272`）固定四阶段：系统更新（`_entitySystemManager.TickUpdate`，`:279`）→ 排队事件 `ProcessEventQueue`（`:285`，`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Broadcast.cs:134`）→ 延迟删除 `ProcessQueueudDeletions`（`:291`、`:313`）→ 组件回收 `CullRemovedComponents`（`:297`）。系统之间先后由 `UpdatesAfter/UpdatesBefore` 拓扑排序决定（`EntitySystemManager.cs:244`、`:283`）；同一事件的多个处理器由 `orderType`+`before/after` 拓扑排序并缓存 `Order`（`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` 到 `:60`）；组件生命周期事件由 `LifeCycle.cs` 固定顺序推进；服务器在 `TickUpdate` 后调用 `SendGameStateUpdate`（`BaseServer.cs:764`）。物理子步、大气状态机、HTN 队列等则在各自系统的 `Update` 内按预算推进。

**（3）新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新组件：在 `Content.Shared`（双端需要）或 `Content.Server`/`Client` 写 `sealed partial class XxxComponent : Component`，标 `[RegisterComponent]`、`[NetworkedComponent]`；字段 `[DataField]`，公开给网络的字段用 `[AutoNetworkedField]` 并让类标 `[AutoGenerateComponentState]`（见 `Content.Shared/Power/Components/BatteryComponent.cs:23`）；字段敏感性用 `[Access(typeof(XxxSystem))]`（`AccessAttribute.cs:53`）。无需手工注册，`DoAutoRegistrations` 会扫到（`Content.Server/Entry/EntryPoint.cs:105`、`ComponentFactory.cs:465`）。
- 新行为：写 `XxxSystem : EntitySystem`，在 `Initialize` 中用 `SubscribeLocalEvent<...>`（或方法级 `[SubscribeLocalEvent]`，`MetabolizerSystem.cs:39`）；逻辑尽量放 `Content.Shared` 的 `SharedXxxSystem`，端侧差异按命名规则写 `ServerXxxSystem`/`ClientXxxSystem`（`EntitySystemNameAnalyzer.cs:15` 到 `:20`）。
- 新物品/建筑/物种数据：在 `Resources/Prototypes/Entities/...` 写 `- type: entity` 原型，用 `parent` 继承基础原型（`crowbars.yml:1` 到 `:45`）；名称与描述键放 `Resources/Locale/...ftl`（Fluent 由 `LocalizationManager.GetString` 解析，`LocalizationManager.cs:64`）。新试剂写 `Resources/Prototypes/Reagents/*.yml` 的 `metabolisms.effects`（`Resources/Prototypes/Reagents/medicine.yml:1`）；新化学反应写 `Resources/Prototypes/Recipes/Reactions/*.yml`（`Resources/Prototypes/Recipes/Reactions/cleaning.yml:1`）；新建筑写建造图原型（`ConstructionGraphPrototype.cs:8`）；新 NPC 行为写 `Resources/Prototypes/NPCs/*.yml` 的 `htnCompound`（`root.yml:1`）；新随机事件写事件规则实体 + `StationEventComponent` 权重（`EventManagerSystem.cs:113` 起）并挂到实体表。之后跑 `Content.YAMLLinter` 校验字段与引用（`Content.YAMLLinter/Program.cs:90`）。

**（4）典型智能体从感知到行动/完成任务的完整决策链？**
以敌对 NPC 为例：`MapInitEvent`/`MobStateChangedEvent` 触发 `NPCSystem.WakeNPC` 添加 `ActiveNPCComponent`（`Content.Server/NPC/Systems/NPCSystem.cs:100` 到 `:130`）→ 每 tick `NPCSystem.Update` 调 `HTNSystem.UpdateNPC`（`Content.Server/NPC/Systems/NPCSystem.cs:154`），轮转最多 128 个（`CCVars.NPC.cs:8`），先 `_planQueue.Process()`（`Content.Server/NPC/HTN/HTNSystem.cs:180`）→ 冷却到期后 `RequestPlan` 入队 `HTNPlanJob`（`:478`、`:493`）→ 规划器在 `HTNPlanJob.Process`（`HTNPlanJob.cs:39`）中深度优先分解 `root.yml` 的 `HTNCompoundPrototype` 分支：复合任务用 `TryFindSatisfiedMethod` 检查分支前置条件；原始任务经 `Preconditions.IsMet` 与 `Operator.Plan(blackboard, Cancellation)`（可能触发效用查询 `UtilityOperator` → `NPCUtilitySystem` 选目标，或 `MoveToOperator` 预先寻路）得到 `effects` 写黑板；失败则 `RestoreTolastDecomposedTask` 回溯下一条分支（`:111` 到 `:119`、`:199` 到 `:225`）。计划完成后 `HTNSystem.Update`（`:342`）按 `Plan.Index` 依次 `StartupTask`/`Operator.Update`/`ShutdownTask`，`MoveToOperator` 调用 `PathfindingSystem` 请求路径（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:379`、`:444`），`NPCSteeringSystem`（`UpdatesBefore(SharedPhysicsSystem)`，`Content.Server/NPC/Systems/NPCSteeringSystem.cs:108`）把移动意图写入物理/移动系统，动作完成抛出 `Finished` 推进下一个原始任务，全部完成则 `ShutdownPlan` 等待下次重规划（`HTNComponent.PlanCooldown=0.45s`）。

**（5）实体如何存储、索引、查找、销毁？**
存储：实体只有 `EntityUid`（`EntityUid.cs:36` 的 `Id`）；组件存在 `EntityManager._entTraitArray[CompIdx]` 的 `Dictionary<EntityUid, IComponent>`，`[DenseComponent]` 组件（MetaData、Transform）另存 `SparseJaggedArray<IComponent>` 按 `uid.Id` 直接寻址（`EntityManager.Components.cs:46`、`:125`）。索引：每个实体有原型索引 `_entArchetypes[uid.Id]`（`EntityManager.Archetypes.cs:20`），原型缓存 `Mask/Components/AddEdges/RemoveEdges`（`Archetype.cs:16` 到 `:26`）；组件查找走 `TryComp/Comp<T>`，业务迭代走 `EntityQueryEnumerator<...>`（`EntityManager.Components.cs:2698`）；空间查找走 `EntityLookupSystem` 的 `DynamicTree`（`EntityLookupSystem.cs:237`）。销毁：`QueueDel` 把实体放入 `QueuedDeletions` 队列与去重集合，在 tick 末 `ProcessQueueudDeletions`（`EntityManager.cs:313`）真正删除，删除过程中依次抛 `EntityTerminatingEvent`、组件 `ComponentShutdown/ComponentRemove` 并按原型清理索引，`MetaData.EntityLifeStage` 推进到 `Terminating`，网络侧 `PvsSystem` 在 `ProcessDeletions` 中把删除下发给客户端（`PvsSystem.cs:194`）。

**（6）寻路/空间查询怎么做、复杂度与缓存？**
寻路：`PathfindingSystem`（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:34`）为每张网格建基于 16 瓦片区块的 `GridPathfindingComponent`（可达多边形/邻居/传送门）；瓦片或门状态变化只标脏区块，查询时重建；每 tick 最多处理 256 个请求（`:78`）、3ms 预算（`:71`），用 `Parallel.For`（`:118`）并行跑 A* 或 BFS，结果经 `TaskCompletionSource` 异步返回（`PathRequest.cs`）。空间查询：`EntityLookupSystem` 复用物理宽相位的静态/动态 `DynamicTree` 做 AABB 查询（`EntityLookupSystem.cs:23` 的 `LookupFlags`、`:237` 的树创建），`InRangeUnobstructed` 用 `GetEntitiesInRange` + 射线判定遮挡（`SharedInteractionSystem.cs:888`）。缓存：原型分发表、查询句柄 `EntityQuery<T>`、物理/寻路区块图均缓存。

**（7）世界如何生成、随机性/种子如何管理？**
世界主要是玩家/贡献者制作并保存为 YAML 的地图（`Resources/Maps`，序列化格式 `EntitySerializer.MapFormatVersion=7`，`EntitySerializer.cs:43`；加载在 `MapLoaderSystem.LoadMap`）。程序化生成只用于 Salvage/遗迹：`Content.Shared/Procedural/Dungeon.cs` 定义分层生成管线（`IDunGenLayer`：噪声、预制件、房间包、瓦片替换、矿脉、生物生成、自动布线、生态标记），`DungeonSystem` 用 `DungeonJob` 把每层拆成可时间片挂起的作业（`Content.Server/Procedural/DungeonJob/`）。随机性：引擎提供 `IRobustRandom`（`Robust.Shared/Random/RobustRandom.cs`，基准测试里用 `SetSeed(42)` 复现，`Content.Benchmarks/PvsBenchmark.cs` 的 `Setup`）；预测相关随机用 `SharedRandomExtensions.PredictedProb(_timing, prob, netEntity, user)`（`SharedEntityEffectsSystem.cs:118` 附近），但它是占位实现。整体不是 lockstep 确定性模拟，没有全局种子驱动的重算。

**（8）存档/读档/版本迁移覆盖哪些状态、如何一致？**
地图/网格/实体由 `EntitySerializer` 存为 YAML（`EntitySerializer.cs:38`），按原型分组并用 `PrototypeCache` 省略与原型相同的字段（`:102`、`:686`），`MapLoaderSystem.SerializeEntitiesRecursive` 前后抛 `Before/AfterSerializationEvent`（`MapLoaderSystem.Save.cs:27`）；`UnsavedComponentAttribute` 组件不落盘（`ComponentRegistration.cs:24` 的 `Unsaved`）。一致性依赖：反序列化后 `ComponentInit/Startup/MapInit` 重建缓存（如 `DamageableInit` 见 `DamageableSystem.Events.cs:161`），部分系统缓存必须从组件重建；`Resources/migration.yml` 负责旧实体原型 ID 到新 ID 的映射；`MapFormatVersion=7` 表示瓦片/元数据的格式迁移（`EntitySerializer.cs:43` 的注释记录 v3–v7 变更）。不覆盖：系统内部状态、HTN `Plan`（TODO 未序列化，`Content.Server/NPC/HTN/HTNComponent.cs:24`）、`DoAfter.AwaitedDoAfters`、玩家/封禁等业务数据（在 `Content.Server.Database` 的 SQLite/Postgres 中）。

**（9）最大性能瓶颈在哪、作者用什么手段解决（证据）？**
① 大气模拟：LINDA `ProcessCell` + `Archive` 的每瓦片 `new GasMixture` 已知占约 1/5 时间（`AtmosphereSystem.LINDA.cs:121`）；解决手段是 ExcitedGroups 聚合、15 TPS 慢频、3ms 预算跨帧暂停、Monstermos 固定上限 BFS、DeltaPressure 并行 + SIMD + ArrayPool。② 物理与实体规模：按 `MetaData/Transform` 密集存储、物理子步、岛屿池 `MaxIslands=256`；查询仍是字典枚举是已知上限（`Archetype.cs:11`）。③ 网络带宽：PVS（区块 + 视野 + 优先级 + 每 tick 实体预算）、脏缓冲、ZSTD 压缩、状态合并门限（`PvsSystem.cs:47`、`CVars.cs:288` 到 `:348`、`ClientGameStateManager.cs:452`）。④ 客户端卡顿：实体生成预算 50（`CVars.cs:315` 的“hot garbage”注释）；预测回滚每个脏组件都要 `ComponentHandleState`（`ClientGameStateManager.cs:704` 起）。⑤ CPU 规划峰值：HTN 的 4ms 队列 + 20ms 可挂起作业 + 128/ tick NPC 上限（`Content.Server/NPC/HTN/HTNSystem.cs:26`、`HTNPlanJob.cs:31`、`CCVars.NPC.cs:8`）。⑥ 可观测：Prometheus 直方图覆盖系统/物理/主循环/PVS（`EntitySystemManager.cs:52`、`SharedPhysicsSystem.cs:25`、`BaseServer.cs:69` 附近）。

**（10）若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **数据层**：新增 `ReagentPrototype`（带 `metabolisms` 与 `effects`）、`EntityCondition`/`EntityEffect` 组合（`SharedEntityEffectsSystem.cs:80`、`:113`）、`GasReactionPrototype`（`reactions.yml`）、建造图（`ConstructionGraphPrototype.cs:8`）、事件规则实体（`StationEvents/Events/*Rule`）。无需改引擎。
- **事件层**：在自己系统的 `Initialize` 中 `SubscribeLocalEvent<TComp, TEvent>` 监听现成事件（如 `DamageDealtEvent`、`PowerChangedEvent`、`TileChangedEvent`、`MobStateChangedEvent`、`EntityTerminatedEvent`），或定义新的 `[ByRefEvent]` 结构体并在需要处 `RaiseLocalEvent(uid, ref ev)`。
- **入口/权限层**：管理员命令通过 `Content.Server/Administration` 的 console command 注册（参考 `Content.Server/Atmos/Commands`、`Power/Commands`）；需要绕过距离/权限时可参考 `SharedInteractionSystem` 的 `BypassInteractionRangeChecks` 标签逻辑（`SharedInteractionSystem.cs:97` 附近）与 `GodmodeSystem`（`Content.Shared/Damage/Systems/SharedGodmodeSystem.cs:21` 订阅 `BeforeDamageChangedEvent`）。
- **生成/控制层**：用 `Spawn(protoId, coords)` 生成实体（`EntityManager.Spawn`，`EntityManager.Spawn.cs`）；用 `EntityTableSystem`/`EntityTableSelector` 做加权随机生成；用 `ExplosionSystem` 的队列模式做延迟/预算化的大范围效果；用 `SharedDoAfterSystem.TryStartDoAfter` 做带取消条件的引导动作。
- **最小侵入原则**：不改其他系统代码，只新增组件 + 系统 + YAML 原型，通过事件与 `Dirty` 接入现有同步/表现；若需新网络同步，按 `[NetworkedComponent, AutoGenerateComponentState]` 写；若需新存档字段，用 `[DataField]`。真正需要碰引擎的只有“新事件分发原语/新网络消息/新渲染层”，这也是 SS14 自身把新内容都放在 `Content.*` 的原因。
