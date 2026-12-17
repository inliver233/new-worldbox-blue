# Agent Note: XML 原型 + 可组合家具组件 + Lua 事件钩子——本项目最值得抄的架构决策

Status: implemented

## Problem

太空基地模拟会持续新增建筑与设备（墙、门、气闸、发电机、工坊、加热器、通风口……）。若每种设备写一个 C# 子类、把“耗电/产气/产液/生产配方/动画/右键菜单”硬编码进类，类数量会随“设备种类 × 行为组合”爆炸，社区 Mod 作者也无法在不重新编译 Unity 工程的情况下添加新设备。本项目原始形态是 quill18 面向社区协作的教程骨架，要求“加一种家具只改数据文件”也能跑起来。

## Decision

Project Porcupine 采用“**原型克隆 + 字符串参数树 + 可组合组件 + 脚本事件钩子**”四件套，家具（`Furniture`）本身不派生子类，所有差异由数据与组件组合表达：

- **原型克隆**：`PrototypeManager.Furniture` 是 `PrototypeMap<Furniture>`（`Assets/Scripts/Models/Prototypes/PrototypeManager.cs:25`）；XML 里每个 `<Furniture type="...">` 由 `Furniture.ReadXmlPrototype` 读成原型实例（`Assets/Scripts/Models/Buildable/Furniture.cs:676-805`），运行时 `Furniture.PlaceInstance` 调 `proto.Clone()`（`Assets/Scripts/Models/Buildable/Furniture.cs:436`）得到实例，原型与实例隔离。
- **参数树**：`Furniture.Parameters` 是统一 `Parameter`（字符串值 + 子字典树，`Assets/Scripts/Models/Functions/Parameter.cs:16-54`），Lua 与 C# 都用 `Parameters["openness"].ToFloat()` / `SetValue(...)` / `ChangeFloatValue(...)` 读写（`Parameter.cs:160-211`）；XML 的 `<Params><Param name="..." value="..."/></Params>` 由 `Parameter.ReadXml` 递归解析（`Parameter.cs:97-143`）。
- **可组合组件**：`BuildableComponent` 的子类用 `[BuildableComponentName("PowerConnection")]` 等特性标注（`Assets/Scripts/Models/Buildable/Components/PowerConnection.cs:20-25`），首次反序列化时反射扫描程序集建立名称表（`Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:304-325`），XML `<Component type="...">` 用 `XmlSerializer` 反序列化（`BuildableComponent.cs:108-131`）。组件集合 `HashSet<BuildableComponent> components` 按 `CanFunction / FixedFrequencyUpdate / EveryFrameUpdate / GetDescription / GetContextMenu` 统一驱动（`BuildableComponent.cs:176-197`、`Furniture.cs:509-564`）。现有组件为 `Visuals`、`PowerConnection`、`FluidConnection`、`GasConnection`、`Workshop`。`PowerConnection` 的“产/耗/储”语义由 `Provides/Requires/RunConditions` 的 XML 配置决定（`PowerConnection.cs:161-228`、`Assets/StreamingAssets/Data/Furniture.xml:320-402`）。
- **订单动作**：`[OrderActionName("Build"/"Deconstruct"/"Uninstall"/"Mine")]` 同样反射注册（`Assets/Scripts/Models/OrderActions/OrderAction.cs:37-60`、`88-109`）；家具用 `orderActions` 字典持有这些策略（`Furniture.cs:789-796`、`1198-1209`），`BuildModeController.DoBuild` 取 `GetOrderAction<Build>()` 生成 Job（`Assets/Scripts/Controllers/InputOutput/BuildModeController.cs:155-180`）。
- **脚本事件钩子**：`EventActions` 保存“事件名 → Lua/C# 函数名列表”（`Assets/Scripts/Models/Events/EventAction.cs:19-24`），`Trigger` 时按目标对象运行时类型名路由（`FunctionsManager.Get(target.GetType().Name)`，`EventAction.cs:102-111`）；XML `<Action event="OnUpdate" functionName="..."/>` 注册（`Furniture.cs:740-744`）。常见事件：`OnInstall`、`OnUninstall`、`OnUpdate`（慢更）、`OnFastUpdate`（每帧）、`OnPowerOff`、`OnChange`（`Furniture.xml` 中 `rg -o 'event="[^"]+"'` 可核）。Lua 通过 MoonSharp `[MoonSharpUserData]` 直接访问 C# 对象，`LuaFunctions` 构造函数 `UserData.RegisterAssembly()` 并注册 `World/WorldController/Job/Inventory` 等全局类型（`Assets/Scripts/Models/Functions/LuaFunctions.cs:19-47`）。
- **组合实例**：`oxygen_generator` = `Visuals` + `PowerConnection(Requires rate=1, 可变速效率)` + `FluidConnection` + `GasConnection(O2 0.032/s、N2 0.128/s，效率取自 pow_efficiency)`（`Assets/StreamingAssets/Data/Furniture.xml:199-276`）；`fission_reactor` = `Visuals` + `Workshop(ProductionChain: power_cell×1 → 5 电力/s, time=60)` + `PowerConnection(Provides rate=5, 条件 pow_out_needed)`（`Furniture.xml:320-402`）。这两种设备没有一行专属 C# 类，只有 XML 与 `Furniture.lua` 中的回调。

## 共享契约：为什么这几层能各自演化

- C# 只负责“协议”：原型注册、组件调度、订单作业、事件派发、存档；所有具体数值与文案在 XML，所有“叙事性/一次性逻辑”在 Lua。
- 横切能力（电、液、气、生产、表现）必须是组件且可被多个原型复用；新增此类能力改 C# 组件，新增“设备”只改 XML + Lua。
- 脚本函数名是弱契约：加载期不校验函数是否存在，调用缺失时 `Functions.Call` 打日志并返回 `null`（`Functions.cs:123-141`）；Lua 侧的 `ret.Number` 若不判空会抛异常（如 `Furniture.IsEnterable` 直接 `(Enterability)ret.Number`，`Furniture.cs:619-628`）。

## Alternatives considered

- **每种家具一个 C# 子类（`OxygenGenerator : Furniture`、`Heater : Furniture`…）** — 最强论据：编译期类型安全、IDE 跳转与重构友好、行为清晰。为何没选：24 个原型已是“组件组合”的规模，按子类写会产生大量重复代码；更关键的是 Mod 作者无法新增子类，只能重新编译工程，违背“社区共同开发 + 可定制家具”的目标。
- **全部行为放进 Lua，C# 只留数据容器** — 最强论据：最灵活、改脚本即改玩法、Mod 门槛最低。为何没选：电网/液网/工坊需要跨家具共享的全局 tick、容量与效率计算和确定性状态；这些做进 C# 组件（`Grid.Tick`，`Assets/Scripts/UtilityNetwork/Grid.cs:162-264`）才能被单元测试覆盖（`Assets/Editor/UnitTests/Models/Power/PowerGridTest.cs`），Lua 只保留设备个性逻辑。
- **使用 ScriptableObject 做原型** — 最强论据：Unity 原生资产管线、Inspector 可视化编辑。为何没选：ScriptableObject 资产难做文本 diff/PR 评审，也不利于玩家直接改 XML 做 Mod；作者在 `CONTRIBUTING.md` 里明确希望尽量少改 Unity 场景/资产，数据放 StreamingAssets 文本。
- **ECS 化（原型即实体模板，组件即 ECS Component）** — 最强论据：性能上限最高且组件模型彻底。为何没选：项目目标是教学（清晰 > 性能），Unity 5.4 下 ECS 尚未成为主流，作者用 OOP + `HashSet<BuildableComponent>` 已满足 24 种家具与 100×100×5 世界。

## Consequences

- **收益**：新增一种设备通常只需在 `Furniture.xml` 加 `<Furniture>` 并在 `Furniture.lua` 加回调；电源、流体、气体、工坊四类能力各自只实现一次（`Components/`）；同一套 XML 在 Lua 与 C# 热脚本间共享参数；编辑器单元测试可直接覆盖组件的 XML/JSON 往返（`Assets/Editor/UnitTests/Models/BuildableComponentTest.cs:21-45`）。
- **代价与已知上限**：字符串契约无加载期校验，拼错 `functionName` 只在运行时暴露；`Parameter` 全字符串存储带来隐式建键（`Parameter.cs:78-95`）与序列化缺陷（`Parameter.ToJson` 只输出首键，`Parameter.cs:242-255`）；`Furniture` 复制构造直接共享 `health` 引用（`Furniture.cs:109`）；`HasComponents` 写成 `components != null || components.Count != 0` 恒真（`Furniture.cs:386-392`）；组件能力受限于作者实现（气源无数值上限 TODO，`GasConnection.cs:98-99`）。
- **重访信号**：原型类型超过百级、需要加载期 schema/类型校验、或 Lua 回调成为每帧热点时，应把“字符串事件 + 参数树”升级为强类型定义并保留 XML/JSON 作为导入格式。
