# 15-ss14-docs 精华提炼卡（ESSENCE）

> 说明：从 Space Station 14 / Robust Toolbox 官方文档中提炼的 12 条真正独特、值得抄或值得警惕的机制。每条：机制（带锚点）→ 洞察 → 可迁移模式 → 边界与代价 → 对自研 WorldBox-like 的落点。路径相对 `repos/15-ss14-docs/`。

### 精华 1：组件纯数据 + 系统纯逻辑 + `[Access]` 软封装
- **机制**：组件只是数据容器/标记，全部行为在 `EntitySystem`；系统通过 `SubscribeLocalEvent` 订阅事件、`[Dependency]` 取其他系统，公开方法成为 API；组件字段全 public 但用 `[Access(typeof(SomeSystem))]`/`[Friend(...)]` 限制只有配套系统可改，setter 禁止逻辑，修改后由系统 `Dirty`（`src/en/robust-toolbox/ecs.md:119-142,134-142,153-225`；`src/en/general-development/codebase-info/conventions.md:362-383,407-440`）。
- **洞察**：把“谁会改这个字段、改完要做什么副作用（dirty/外观/事件）”集中到系统，避免 `StackComponent.amount` 这类字段被随意改而漏掉网络同步与事件（`ecs.md:120-122` 的 `StackSystem.Use/Split` 论证）。
- **可迁移模式**：
  ```text
  class Comp { [DataField] public int Value; }   // 无逻辑
  class System { [Dependency] OtherSys _other;
      void SetValue(Entity<Comp?> e, int v){ if(!Resolve(e, ref e.Comp)) return;
          if(e.Comp.Value==v) return; e.Comp.Value=v; Dirty(e); RaiseLocalEvent(e, new ValueChanged(v)); } }
  ```
- **边界与代价**：C# 属性封装被放弃，靠 `[Access]`/评审/文档兜底；每个字段变更需手写系统方法，样板多；旧代码存在共享抽象组件等违例（`prediction-guide.md:670`）。
- **对自研 WorldBox-like 落点**：把“实体=ID、组件=数据、系统=逻辑”写进架构红线；所有模拟状态修改走系统 setter 并统一置脏/发事件，为一键暂停/回滚/联机留口。

### 精华 2：定向事件优先 + ByRef struct 事件 + 尝试/单处理者/Ensure 模式
- **机制**：定向事件（对实体 raise，匹配该实体组件订阅者）比广播更高效，优先使用；事件用 struct + `[ByRefEvent]` 按 `ref` 抛出；可取消事件继承 `CancellableEntityEventArgs`（尝试动作）、单处理者继承 `HandledEntityEventArgs`、Ensuring 模式靠“定向先于广播”补组件并执行；Method Event 默认禁用，只允许在系统方法内部包装使用（`ecs.md:313-409`；`conventions.md:461-511`）。
- **洞察**：事件不是“回调函数”，而是可扩展的合约：内容/mod 通过拦截尝试事件或处理广播事件来增加行为，系统间零直接依赖。
- **可迁移模式**：
  ```csharp
  [ByRefEvent] public record struct AnchorAttemptEvent(EntityUid User) { public bool Cancelled; }
  var ev = new AnchorAttemptEvent(user); RaiseLocalEvent(uid, ref ev);
  if (ev.Cancelled) return;
  ```
- **边界与代价**：排序事件走慢路径（`ecs.md:326-331`）；广播在实体多时可能广播风暴；缺“谁该处理”的约定会退化为隐式耦合。
- **对自研 WorldBox-like 落点**：用“动作尝试事件（可取消）+ 完成事件（通知）+ 数值变更事件”三层，让灾变、科技、mod 能拦截而不改核心循环。

### 精华 3：所有时间型循环都写成“绝对时间戳 + 累加间隔”，并带暂停平移与存档偏移
- **机制**：组件存 `TimeSpan NextUpdate`，`[AutoGenerateComponentPause]` 生成暂停处理、字段标 `[AutoPausedField]`；系统 `Update` 只取一次 `CurTime`，到点执行后 `NextUpdate += Interval`（不是 `= CurTime + Interval`），并 `Dirty`；绝对时间字段用 `TimeOffsetSerializer` 序列化（`prediction-guide.md:433-507`；`conventions.md:632-684`）。
- **洞察**：累加 `frameTime` 会导致每帧改字段（预测网络爆炸）与精度误差；暂停后若不平移，解除暂停会瞬间触发全部计时器；不相对序列化则“何时读档”会改变结果。
- **可迁移模式**：
  ```text
  if (comp.NextUpdate > now) continue;
  comp.NextUpdate += comp.Interval;   // 不吃余量
  DoTick(ent); Dirty(ent);
  ```
- **边界与代价**：字段永远可预测地网络化（若客户端需要）；间隔必须用 `TimeSpan`；暂停/读档/预测三者都要求“字段被 Dirty 后回卷可重置”。
- **对自研 WorldBox-like 落点**：这是 WorldBox 式“世界时间/文明事件/作物生长/疾病传播”统一计时器的现成范式；可直接保证倍速、暂停、存档与（未来）联机一致。

### 精华 4：数据驱动原型 + 多父继承 + 部分原型覆盖（下游 fork 不冲突）
- **机制**：YAML 原型 `type/id/parent/abstract/components`；多父时字段取“第一个在 YAML 中设置了该字段的父”，列表整体替换（`AlwaysPushInheritance` 可合并但不可删）；不能删除继承组件，用另建抽象父规避；下游通过 `partialPrototypes.yml` 目录顺序 + `!Remove/!Clear/!Index/!PartialOnly/!Partial:` 在单独文件改上游（`yaml-inheritance-guide.md:116-293`；`partial-prototypes.md:13-316`）。
- **洞察**：内容演化与兼容不是靠“所有人在同一文件改”，而是把“继承/覆盖/删除/插入”做成可组合的 YAML 合并语义，从而让上游更新与下游定制共存。
- **可迁移模式**：
  ```yaml
  # 下游 partial：只删组件、改字段、清空列表后重写
  - type: entity
    id: MyEntity
    components:
    - !Remove type: MyOldComp
    - type: MyComp
      list: !Clear [ a, b ]
  ```
- **边界与代价**：继承规则反直觉（列表覆盖、不可删组件、首父优先）；partial 不能删原型、依赖索引会因上游重排而坏、`!Clear` 会屏蔽上游新增；需配合 YAML Linter/`partialNoOriginalError` 检查。
- **对自研 WorldBox-like 落点**：如果计划长期更新内置内容并允许 mod，应从一开始就设计“可继承原型 + 覆写/删除/合并运算符 + 原型校验器”；否则后期只能复制整份文件。

### 精华 5：自动组件状态 + 字段增量 + 预测回卷重放
- **机制**：共享组件标 `[NetworkedComponent, AutoGenerateComponentState]`，需要同步的字段标 `[AutoNetworkedField]`；`Dirty(ent)` 后下 tick 生成组件状态；大组件或变化率不同用 `fieldDeltas: true` + `DirtyField`（可省 80–90% 流量）；预测客户端收到服务端状态时回卷到对应旧 tick、应用状态并重放本地输入；预测相关 API 必须用 `PlayPredicted/PopupPredicted/PredictedSpawn*/PredictedDelete*`；随机用 `PredictedRandom(timing, netEntity)`（`basic-networking-and-you.md:9-148`；`prediction-guide.md:15-50,292-387,542-570,587-660`；`conventions.md:587-630`）。
- **洞察**：客户端不是被动显示服务器状态，而是“临时扮演服务器”重放本地输入；所有会破坏重放一致性的东西（dirty 频率、随机、Audio/UI 副作用、引用拷贝）都必须被制度性约束。
- **可迁移模式**：
  ```text
  1. input -> shared system mutates comp -> DirtyField(comp, field)
  2. server tick -> ComponentState (delta) -> PVS clients
  3. client: rollback state to server tick, apply state, replay inputs, resimulate
  4. visualizer/UI subscribe AfterAutoHandleStateEvent instead of duplicating state
  ```
- **边界与代价**：预测要求依赖链整体共享化；文档自述大量旧代码未预测且 `IsFirstTimePredicted` 被滥用；`WeakEntityReference` 缺失、预测生成不和解、预测随机可被卡时机作弊；`SessionSpecific` 有性能开销。
- **对自研 WorldBox-like 落点**：若只做单机可先不实现预测，但应先采用“共享系统 + 脏标记 + 只同步差值 + 确定性随机”的结构，否则未来加联机/回放将重写；视觉/UI 一律订阅状态变化而非另外同步一份。

### 精华 6：Appearance + Visualizer：表现永远从少量状态重建
- **机制**：服务端只改 `AppearanceComponent` 的 enum/string→值字典（`SetData`），客户端 `VisualizerSystem<T>.OnAppearanceChange`（或 YAML `GenericVisualizer`）读键值后设置 `SpriteComponent` 层状态/可见/颜色；`SpriteComponent` 用多 layer + `map: enum.X` 绑定枚举（`making-a-sprite-dynamic.md:5-146`；`porting-appearance-visualizers.md:38-230`）。
- **洞察**：视觉是可丢弃的派生数据，不应进存档/网络主状态；只同步“语义枚举”可同时降低带宽、解耦逻辑并让回放可重建画面。
- **可迁移模式**：
  ```yaml
  - type: Appearance
  - type: GenericVisualizer
    visuals:
      enum.CompVisuals.State:
        enum.CompVisualLayers.Main:
          True: { state: on }
          False: { state: off }
  ```
- **边界与代价**：简单映射用 GenericVisualizer，复杂逻辑需自写 visualizer；多一层间接，调试需同时看 Appearance 与 Sprite；YAML 值匹配用 `ToString()` 结果（如 "True"/"Off"）。
- **对自研 WorldBox-like 落点**：生物/建筑/地形的视觉全部由少量状态（健康、朝向、温度、阵营色）派生；存档只存状态不存贴图信息，渲染层可自由重做。

### 精华 7：HTN + 黑板 + 时间切片 + Context Steering
- **机制**：NPC 用 HTN（复合任务→分支→原始任务+operator）；`NPCBlackboard` 是 `Dictionary<string, object>`，规划期临时修改可回滚；分支遍历序列 `List<int>` 字典序越小越优；规划跨 tick；原始任务单例无状态可跨 NPC 复用；局部移动用 12 方向 Interest−Danger 的 Context Steering；寻路请求异步、A*+BFS（`src/en/space-station-14/core-tech/npcs.md:3-147`）。
- **洞察**：行为与“任务定义”分离，任务可组合复用且失败时只回溯分支而非重写状态机；局部避障与全局寻路解耦，适合大量单位。
- **可迁移模式**：
  ```text
  Plan(compound, world):
    for branch in compound.branches:        # 按声明顺序=优先级
      if !preconditions(branch): continue
      plan = []; ok = true
      for task in branch.tasks:
        if task is primitive: if !task.Plan(): ok=false; break; plan.add(task)
        else: sub = Plan(task, world); if sub==null: ok=false; break; plan.add(sub)
      if ok: return plan
    return null
  ```
- **边界与代价**：当前规划非多线程、跨 tick 有延迟；网格图更新昂贵（0.45s 节流、仅网格）；任务单例无状态意味着临时数据必须放黑板；Context Steering 需调参。
- **对自研 WorldBox-like 落点**：WorldBox 式“王国/村庄大量小人”可先用 HTN 定义“采集→运回→建造→战斗/逃跑”复合任务，任务库复用；局部避障用 Context Steering 的 Interest/Danger 数组即可低成本上线。

### 精华 8：可嵌套、可种子化的 EntityTable 选择器
- **机制**：实体表由递归选择器构成：`AllSelector`（全选）、`GroupSelector`（按 weight 选一个，可嵌套、配合 `rolls` 抽多次）、`EntSelector{id, amount}`、`NestedSelector{tableId}`、`NoneSelector`（配合 group 调概率）；公共字段 `prob/weight/rolls`；数量用 `ConstantNumberSelector`/`RangeNumberSelector`；`GetSpawns(selector, Random?)` 支持确定性（`src/en/space-station-14/core-tech/entity-tables.md:8-146`）。
- **洞察**：把“概率/数量/组合/引用复用”统一成树形数据，不写随机代码即可配出掉落、容器填充、宝箱、事件奖励，并可用固定种子复现。
- **可迁移模式**：
  ```yaml
  table: !type:AllSelector
    children:
    - id: Mask
    - !type:GroupSelector
      children: [ {id: TankA, weight: 1}, {id: TankB, weight: 2} ]
    - id: Tool
      prob: 0.5
      amount: !type:RangeNumberSelector { range: 2, 6 }
  ```
- **边界与代价**：自定义选择器不能依赖注入（只能经 `IEntityManager` 取系统）；YAML 需 `!type:`（仅 `EntSelector` 可省略）；过深嵌套可读性差。
- **对自研 WorldBox-like 落点**：文明开局资源、遗迹战利品、事件奖励、建筑内部填充全部用同一套可种子化选择器；存档存种子而非具体结果即可复现。

### 精华 9：网格 chunk 化 + fixture 合并 + 节点式分裂检测
- **机制**：瓦片按 chunk 存于以左下角为键的 HashMap；每 chunk 生成碰撞 fixture 并尽量合并成大块（16×16 全满=1 fixture，不跨 chunk）；网格被切分时把 chunk 内连通块当节点，只在相邻 chunk 查邻接，对脏节点泛洪分组后生成新网格并迁移实体（`src/en/robust-toolbox/transform/grids.md:3-29`；`physics.md:44-118`）。
- **洞察**：所有“二维世界”性能都取决于局部性：数据局部（chunk）、碰撞局部（per-chunk fixture）、拓扑更新局部（仅脏节点）三层同一原则。
- **可迁移模式**：
  ```text
  onTileChange(chunk): rebuildFixtures(chunk); nodes = floodfillChunk(chunk);
    edges = neighborChunkNodes(chunk); dirty += nodes+neighbors;
    groups = floodfill(dirty); if groups>1: splitGrid(groups)
  ```
- **边界与代价**：分裂需要图算法与实体重挂；fixture 不能跨 chunk 合并导致缝隙处数量上升；文档未给性能数字。
- **对自研 WorldBox-like 落点**：若做可破坏/可移动地块（如 WorldBox 岛屿编辑、海平面变化），用 chunk+节点分裂比全局重算便宜得多；物理碰撞可按 chunk 合并静态体。

### 精华 10：电力“电池爬坡”求解与负载行为表
- **机制**：`BatteryRampPegSolver` 把电池输出爬坡的地板设为其输入（使功率可穿堂），并把电池加载侧需求设为上游未满足需求以隐式向上传播；整体 O(n)。欠压时：模拟设备减速、数字设备断电约 5 秒重试、白炽灯线性变暗、荧光灯按缺口频率闪烁、加速器按曲线降射速；APC 旧规则按电池百分比切通道（30% 设备/15% 照明）（`src/en/space-station-14/departments/engineering/pow3r.md:5-85`）。
- **洞察**：与其求精确电路方程（复杂矩阵、不可预测），不如选一个 O(n)、局部可解释、允许“抖但自调节”的启发式，并用表格定义每类负载的降级表现，让玩家可观察、可博弈。
- **可迁移模式**：
  ```text
  network = groupConnected(devices); 需求=Σloads; 供给=Σsuppliers
  for battery: out = clamp(out + ramp_up/down, floor=in, cap=capacity)
  satisfaction = min(1, (supply_non_battery + Σbattery.out)/demand)
  each load: applyDegradeTable(type, satisfaction)
  ```
- **边界与代价**：会产生尖峰/双稳态（作者称 emergent、可接受）；APC 行为讨论中的“平均分配”可能振荡；无过压机制。
- **对自研 WorldBox-like 落点**：用于村庄/王国资源网（粮/木/电/魔力）的“供需+传输瓶颈+降级行为表”，比精确经济模型更可读、更适合大世界每 N tick 粗粒度更新。

### 精华 11：施工图（Construction Graph）与阈值可破坏
- **机制**：建造/合成统一为状态图：节点=实体状态（可切换原型并转移容器；到达动作 `IGraphAction`），边=`steps`（material/tool/component/prototype/tag/allTags/anyTags，可带 `doAfter`、容器存储、完成动作）+ `conditions`（`IEdgeCondition`）；`construction` 配方原型指定 `graph/startNode/targetNode/objectType/placementMode/conditions`。可破坏=`Damageable` + `Destructible.thresholds[{trigger: DamageTrigger{damage}, behaviors: [SpawnEntitiesBehavior{spawn:{Id:{min,max}}}, DoActsBehavior{acts}]}]`（`src/en/space-station-14/core-tech/construction.md:23-180,329-413`；`destructible.md:3-76`）。
- **洞察**：把“多步交互/升级/维修”建模为图，使菜单/ghost/教程/路径搜索共享同一数据；节点切换原型 + 容器转移让“半成品”可携带已投入材料。
- **可迁移模式**：
  ```yaml
  - type: constructionGraph
    id: WallGraph
    start: start
    graph:
    - node: start
      edges:
      - to: wall
        steps: [ { material: Steel, amount: 4, doAfter: 2 }, { tool: Hammering, doAfter: 1 } ]
        completed: [ { !type: SnapToGrid } ]
    - node: wall
      entity: WallSolid
  ```
- **边界与代价**：初始建造不支持 tool 步骤且不检查边条件（`construction.md:387-391`）；文档图动作/条件列表不全（TODO）；节点可触发生成/删除实体，需注意引用失效。
- **对自研 WorldBox-like 落点**：建筑升级链、工具改良、文明“科技树/奇观建造”、遗迹修复都能用同一 ConstructionGraph 解释执行；物品血量→阈值掉落/转变可用 Destructible 表配置。

### 精华 12：文档/决策工程：可发现性、状态标签、CI 校验与 Agent Notes
- **机制**：`docs-are-for-discoverability.md:5-33` 明确文档只讲“系统怎么配合、有哪些工具”，API 细节交给 IDE/源码；`templates/outdated.md/wip.md/proposal.md` + admonish 在页面内显式标注过时/草稿/占位（如 `design-principles.md:1-3`、`round-flow.md:1-5`、`construction.md:327`）；CI 跑 `mdbook build` 并上传 artifact，同时用 `test_summary.py` 检查所有文档被 SUMMARY 链接、`test_image_links.py` 禁止外链图片（`tests/test_summary.py:17-82`、`tests/test_image_links.py:19-61`）；本报告同时按 `write-notes-like-deepseek` 写 Agent Notes（Problem/Decision/Alternatives/Consequences）。
- **洞察**：大型项目的文档失效是常态，与其追求“文档正确”，不如让“过时”可见、可机器检查、可追溯（重定向表、目录覆盖检查、状态模板、会议纪要与提案分离）。
- **可迁移模式**：
  ```text
  docs/{guide,reference,adr} + in-page status banner
  CI: build docs -> check every page reachable from SUMMARY -> forbid external images/links -> publish preview artifact
  decisions: notes/{proposed,implemented,rejected}/{architecture,feature,process,testing}/yyyy-mm-dd-topic.md
  ```
- **边界与代价**：大量 Outdated/Placeholder 仍存在；文档与源码可能漂移（本次调研多处只能到文档意图层，无法验证实现）；维护者需持续审阅。
- **对自研 WorldBox-like 落点**：从第一天就把“设计文档模板（Desired/Undesired Gameplay）+ 决策记录 + 过时标记 + CI 检查”跑起来，避免知识只存在于作者脑中或过时 Wiki。
