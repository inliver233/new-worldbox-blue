# Agent Note: 数据组件化家具（BuildableComponent + 参数条件表 + 字符串事件表）

Status: implemented

## Problem

太空基地需要几十种机器（产氧机、核裂变堆、制水机、熔炉、加热器、RTG、蓄电池、采矿机…），它们的差异集中在“需要什么资源、产出什么、吃什么配方、什么条件下运行、怎么动”。若按每种机器继承 `Furniture` 写子类并硬编码更新逻辑，新增一台机器就要改 C# 并重新编译；若用数据表描述一切却不提供条件与脚本挂钩，Table 会膨胀成不可读的开关字段。项目还要求 Lua Mod 能读取/改写建筑参数并追加行为。

## Decision

家具不靠子类区分行为，而是“原型（JSON）+ 组件组合 + 全字符串参数树 + 事件名→脚本函数名表”。

- **组件协议**：`BuildableComponent`（`Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:21-206`）是有 `[Serializable]` 的普通类，子类用 `[BuildableComponentName("PowerConnection")]` 等特性标注，由 `FindComponentsInAssembly()` 扫描非动态程序集建立名字→类型表（`:306-327`）。`FromJson(JToken)` 把 JSON 中的组件对象直接 `ToObject(t)` 反序列化并设 `Type`（`:128-151`）。组件实现 `InitializePrototype(furniture)`、`Initialize()`（`Initialize(Furniture)` 中绑定 `ParentFurniture` 并置 `initialized`）、`CanFunction()`、`FixedFrequencyUpdate(dt)`、`EveryFrameUpdate(dt)`、`GetContextMenu()`、`GetDescription()`、`Clone()`、`IsValid()`；通过 `RequiresSlowUpdate/RequiresFastUpdate` 声明更新频率，通过 `Needs`（`[Flags] Requirements { None, Power, Production, Gas, Fluid }`）声明所需资源（`:42-50`）。
- **组件不持有运行时字段，而是代理 `Furniture.Parameters`**：如 `PowerConnection` 的 `IsRunning/IsConnected/Efficiency/StoredAmount/OutputIsNeeded` 全部读写 `ParameterDefinitions` 中的参数名（`Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:44-140, 389-423`），默认参数名常量如 `pow_accumulator_charge`、`pow_efficiency`；`Workshop` 用 `cur_processing_time`、`max_processing_time`、`cur_processed_inv`、`workshop_is_running`、`cur_production_chain`（`Workshop.cs:590-626`）。
- **条件表**：`ConditionsJsonConvertor` 把 JSON `{"pow_out_needed":"IsTrue"}` 读为 `List<ParameterCondition{ParameterName, Condition}>`（`BuildableComponent.cs:393-437`），`AreParameterConditionsFulfilled` 支持 `IsGreaterThanZero/IsLessThanOne/IsZero/IsTrue/IsFalse`（`:225-258`）；`RunConditions` 门控组件运行（`PowerConnection.cs:220-233, 271-291`；`Workshop.cs:220-224`），`Visuals.UseAnimation` 的 `RunConditions` 自动切换/按值选择动画帧（`Visuals.cs:62-87`）。
- **数据来源三选一**：`SourceDataInfo{Value, FromParameter, FromFunction}`（`BuildableComponent.cs:369-378`），`RetrieveFloatFor/RetrieveStringFor` 依次从常量、Lua 函数、参数取值（`:260-304`）。如 `oxygen_generator` 的 `GasConnection.Efficiency = {FromParameter: "pow_efficiency"}`（`Assets/StreamingAssets/Data/Prototypes/Furniture.json:310-326`）、`solar_panel` 由 Lua `SolarPanel_OnUpdate` 改 `OutputRate`（`Assets/StreamingAssets/LUA/Furniture.lua:481-486`）。
- **事件表与脚本域**：`Furniture.EventActions` 是 `EventActions{actionsList: Dictionary<string, List<string>>}`（`Assets/Scripts/Models/Events/EventAction.cs:19-129`），JSON `EventActions: {"OnUpdate": ["Stockpile_UpdateAction"]}` 只写函数名；`Trigger(name, params)` 通过 `FunctionsManager.Get(parameters[0].GetType().Name)` 路由到 13 个脚本域之一，再经 `Functions.Call`（`Assets/Scripts/Models/Functions/Functions.cs:63-208`）在 MoonSharp Lua 或 `CSharpFunctions`（Mono.CSharp 运行时编译）中按名查找调用。
- **聚合更新**：`Furniture.FixedFrequencyUpdate`（`Assets/Scripts/Models/Buildable/Furniture.cs:508-563`）遍历组件调 `CanFunction()` 与运算得 `canFunction` 并合并 `Needs` 到 `Requirements`（变化时触发 `IsOperatingChanged` 供图标刷新）；不能运行时若上次能运行则触发 `OnPowerOff` Lua 并 `Jobs.PauseAll()`；能运行时 `Jobs.ResumeAll()` → `OnUpdate` Lua → 组件 `FixedFrequencyUpdate` → 动画推进。`Furniture(Clone)` 深拷贝组件集合（`:114-118`），新实例在 `PlaceInstance` 中逐组件 `Initialize(furnObj)` 挂钩子（`:449-452`），并触发 `OnInstall` Lua。
- **组件组合示例**：`oxygen_generator`（`Furniture.json:267-363`）= `Visuals`(idle/running 动画按 `pow_is_running`) + `PowerConnection`(需 1.0，可变效率) + `FluidConnection`(需水 1.0) + `GasConnection`(产 O2 0.032 Max 0.2 / N2 0.128 Max 0.8)。`fission_reactor`（`:426-526`）= `Visuals` + `Workshop`(60 s 消耗 1 power_cell，Haul/RunConditions 看 `pow_out_needed`) + `PowerConnection`(供 5.0 可变，RunConditions 看 `workshop_is_running`)。

## Alternatives considered

- **每类家具一个 C# 子类（`class OxygenGenerator : Furniture`）并重写 `FixedFrequencyUpdate`** — 最强论据是类型安全、可调试、逻辑直观、编译期检查完整；但 24 种家具（`Furniture.json` 键清单）中多数只差参数与资源率，子类化意味着新增/调参都要改代码并重编译，社区 Mod 无法参与，且 Lua 侧也无法动态组合行为。故弃用。
- **完全用 Lua 编写每类家具的 `OnUpdate`（不用 C# 组件）** — 最强论据是最大灵活性且与 Mod 同构；但电/水/气的网络归属、效率、储能与组件状态需要被 C# 网格系统与 UI 直接读取（`IPluggable`、`GetDescription`、`Requirements` 图标），纯 Lua 会迫使 Lua 反向实现整套网络并反复跨边界调用；实际项目里旧式 Lua 加工逻辑（`MetalSmelter_UpdateAction`，`Furniture.lua:308-378`）与 `Workshop` 组件并存正是这一路线的遗留。故采用“C# 组件承担资源/网络/条件，Lua 承担特效与一次性动作”的分工。
- **把组件状态作为 JSON 可序列化字段放在组件对象上，而不是读写 `Furniture.Parameters`** — 最强论据是类型安全、省去字符串字典；但项目让 Lua 能直接读写 `furniture.Parameters["..."]`、让 `Workshop/Visuals` 的参数条件表统一按参数名求值、并让存档只序列化一份 `Parameters`；若状态放在组件字段就需为每个组件写序列化与 Lua 暴露。此取舍带来后面 note 讨论的参数树问题，但当时统一走参数名降低了接入成本。

## Consequences

- **收益**：新增机器通常只需在 `Assets/StreamingAssets/Data/Prototypes/Furniture.json` 增加一个键并组合现成组件（必要时加 Lua 函数），零 C# 改动；组件 `Needs` 位标志直接驱动 `FurnitureSpriteController` 的四角状态图标（`Assets/Scripts/Controllers/Sprites/FurnitureSpriteController.cs:22-34`）；`SourceDataInfo` 让“静态值/参数/Lua 函数”可在不改变 JSON 结构的前提下切换；`EventActions` 的字符串表允许 Mod 用同名 Lua 函数覆盖内置行为。
- **代价与已知上限**：参数全字符串弱类型（`Parameter.ToFloat()` 每次 `TryParse`，`Parameter.cs:112-117`），且 `Parameter.ToJson` 在 `foreach (key in contents.Keys) { ...; return contentsJson; }` 处提前返回，**多键参数树只写出第一个子键**（`Parameter.cs:195-208`），导致所有带多参数的家具存档往返丢失组件状态；`Parameter.this[key]` 读不存在的键会插入空参数（`:77-95`）；组件之间靠参数名约定隐式耦合，改名即静默失效；Lua 侧与 C# 侧属性已有漂移（`Furniture.lua:599-603` 访问 `PowerConnection.CurrentThreshold`，C# 侧只有 `CurrentAccumulatorCharge/CurrentAccumulatorChargeIndex`）；`Workshop.CanFunction` 在 `HaulConditions` 分支误用 `RunConditions.ParamConditions`（`Workshop.cs:185-189`）会在 `RunConditions==null` 时空引用；`GasConnection.FixedFrequencyUpdate` 读取 `Efficiency` 的代码被注释掉（`GasConnection.cs:87-92`），使得“电力效率→产气速率”的链路并未闭环。
- **重访信号**：若新增组件的状态需要强类型校验、或需要读档 100% 往返、或要给 Mod 提供稳定 API，应把参数树替换为强类型参数容器（带类型标签与 schema 校验），并用代码生成/反射生成 Lua 绑定与参数访问器。
