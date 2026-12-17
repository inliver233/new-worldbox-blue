# Agent Note: 显式 IArchivable 存档 + 对象级版本升级 + 实体引用重映射

Status: implemented

## Problem

Thrive 的存档要长期跨版本兼容，且同时保存三层数据：领域对象图（`GameWorld`、`Species`、`Patch`、`Miche`、各阶段/编辑器状态）、ECS 世界（实体与组件，含实体之间互相引用，如 `MicrobeAI.FocusedPrey`、`MicrobeAI.RespondingToMateCallFrom`、群落成员、消化目标）以及运行时/视觉对象。难点：

1. **不能靠“反射遍历所有字段”**：组件里有大量不能或不应保存的引用（Godot 节点、`Membrane`、`Dictionary` 缓存、指向已删除实体的句柄）；反射方案会把瞬时状态一并序列化，且版本/迁移无法精确控制。
2. **对象图有环、有共享引用**：`Miche.Parent`/`Children`、`SpeciesResult` 引用 `Species`、多个对象引用同一个 `Species`/`Patch`；序列化必须保留身份而非复制。
3. **实体句柄在读取后全部失效**：Arch 的 `Entity` 是带版本的三元组 `(Id, WorldId, Version)`，读档时新建实体会分配不同 Id，所有实体间引用需要重映射。
4. **数据结构会变**：例如内嵌组件从 v1 到 v2 增加 `SpecializationFactor`，v3 给旧多细胞细胞补尺寸惩罚；补丁从旧版本迁移出新的起始光照/温度字段。旧档必须能读、新档必须清晰。

## Decision

### 1) 显式序列化 + 每类独立版本号

- 每个可序列化类实现 `IArchivable`（或 `IArchiveUpdatable`），显式写 `WriteToArchive`/`ReadFromArchive`，并声明自己的 `SERIALIZATION_VERSION`；读取时先校验版本：`if (version is > SERIALIZATION_VERSION or <= 0) throw new InvalidArchiveVersionException(...)`，再按 `if (version > 1) ...` 读取后续版本新增的字段（`doc/saving_system.md:16-160`；`src/auto-evo/selection_pressure/CompoundCloudPressure.cs:64-93`；`src/auto-evo/Miche.cs:72-87`）。
- 需要被多处引用的对象声明 `CanBeReferencedInArchive => true`，读取方在字段填充前先 `reader.ReportObjectConstructorDone(instance, referenceId)`，从而支持环引用（`doc/saving_system.md:70-95`；`src/auto-evo/Miche.cs:72-87`）。
- 类型由 `ThriveArchiveManager` 集中注册（第三方、引擎类型、枚举、基础对象、注册表类型、组件、世界效果、Auto-Evo、编辑器、化石等），组件另有 `RegisterComponentParts`（`src/saving/serializers/ThriveArchiveManager.cs:20-40`、`83-99`）。未注册类型在被引用时报 `unknown type`。

### 2) ECS 世界按 archetype/chunk 写出，读取时重映射实体引用

- `EntityWorldSerializers.WriteEntityWorldToArchive` 写 `world.Id`、`world.Size`，再遍历 `world → archetype → chunk → entity`，跳过 `SkipSavingEntity`（死亡队列与 `UnsavedEntities`）的实体，逐个写组件类型与数据（`src/saving/serializers/EntityWorldSerializers.cs:86-120`）。
- 实体引用按 `(Id, WorldId, Version)` 三元组写出；读取时先用 `Entity.MakeHackedEntity(id, worldId, version)` 造旧引用，再通过 `OldToNewEntityMapping` 映射到新世界新建的实体（`EntityWorldSerializers.cs:27-84`）。读上下文由 `WorldSimulation.ActivateWorldOnReadContext`/`DeactivateWorldOnReadContext` 挂到 `ISaveContext.ProcessedEntityWorld`（`src/general/base_stage/WorldSimulation.cs:601-622`）。
- 世界的非实体基础属性（不保存实体、最小逻辑步长、`RunAI`、玩家位置、`WorldTimeScale`）由 `WriteBasePropertiesToArchive`/`ReadBasePropertiesFromArchive` 记录（`WorldSimulation.cs:640-666`）。

### 3) 瞬态字段不保存，读取后由系统重建

- 约定“任何 Godot 对象、视觉节点、物理体、仅运行时缓存”都不进入 `WriteToArchive`，读取后由对应系统重建（`doc/architecture.md:146-160`）。例子：`CompoundBag.usefulCompounds` 每次由 `ProcessSystem` 重新标记（`src/microbe_stage/CompoundBag.cs:15-16`）；`CellProperties.CreatedMembrane/ShapeCreated/HeatInitialized` 不入存档（`src/microbe_stage/components/CellProperties.cs:84-93`）；`OrganelleContainer` 的组件缓存列表加载后由器官重新添加（`src/microbe_stage/components/OrganelleContainer.cs:19-58`）。
- 读取时 `WorldSimulation` 走与新建相同的组件注册与“重建物理体/视觉”路径，避免两套初始化代码。

### 4) 两层升级：全局 `SaveUpgrader` + 对象内版本分支

- 全局 `SaveUpgrader` + `ISaveUpgradeStep` 在读取前按存档版本顺序执行；对象自身再按 `version < N` 兼容旧字段。实例：`MicrobeWorldSimulation.ReadFromArchive` 对 `version < 2` 给所有 `CellProperties` 实体补 `SpecializationFactor{TotalSpecializationBonus=1}`，对 `version < 3` 通过 `ApplySizePenaltyToOldMulticellularCells` 给旧多细胞细胞补尺寸惩罚并重算容量/过程速度（`src/microbe_stage/MicrobeWorldSimulation.cs:135-185`、`333-364`）；`Patch.ReadFromArchive` 为旧版补 `StartingSunlightValue/StartingTemperatureValue`（`src/microbe_stage/Patch.cs:196-250`）；`MulticellularSpecies.ReadFromArchive` 做繁殖类型迁移（`src/multicellular_stage/MulticellularSpecies.cs`）。
- 存档容器固定为 `.tar.gz` 三件套：`save_info`（JSON 元数据）、二进制 archive、`screenshot.png`；`Save.SAVE_SCREENSHOT = "screenshot.png"`，写读由 `TarHelper` 用 `System.Formats.Tar.PaxTarEntry` 处理（`src/saving/Save.cs:24`、`254-292`；`src/saving/TarHelper.cs:9-27`；`doc/saving_system.md:202-209`）。元数据与截图独立于主归档，读档菜单无需反序列化整个游戏（`Save.cs:149-212`）。
- 存档状态枚举 `MainGameState` 只允许在末尾追加（`src/saving/MainGameState.cs:10-51`）。

## Alternatives considered

- **反射 + 字段级 `[Save]` 标注自动序列化** — 最强理由是省去手写 `Write/Read`、新增字段不易遗漏；但无法自然表达版本迁移（字段何时新增、旧值怎么补）、环/共享引用与实体的版本化重映射，而且容易误存 Godot 对象/缓存，调试困难，因此 Thrive 选择显式读写（`doc/saving_system.md:16-160` 记录了“为什么显式而不是自动”的理由）。
- **用 JSON 序列化整个对象图（含 ECS 世界）** — 可读、易调试；但实体/组件数量大时体积与速度不可接受，且 Arch 的 `Entity` 句柄与组件结构不是为 JSON 设计，因此 ECS 世界用二进制归档，仅 `save_info` 用 JSON。
- **读档时用“版本化重建函数”替代对象内版本分支** — 概念更干净；但升级逻辑分散在对象内部更贴近字段实际布局，且对象自己知道 `SERIALIZATION_VERSION`；全局 `SaveUpgrader` 只负责无法在对象内处理的整体迁移，两种并存。
- **存档不保存瞬态，改为在加载后惰性计算** — 与最终做法一致（不存 + 重建），但“何时重建”由专门系统/加载流程触发，而非每个 getter 惰性计算，以避免加载期间出现半初始化状态。

## Consequences

- **收益**：存档对字段与版本有完全控制，旧档可经过明确分支升级；实体引用在读取后一致重映射；瞬态（节点/形状/物理体/缓存）不进入文件，减小体积并避免悬挂引用；三件套容器让菜单读档廉价。
- **代价与已知上限**：
  - 每加一个持久字段都要同时改 `WriteToArchive`/`ReadFromArchive` 并想清楚旧版本默认值，漏改不会编译报错，只会在运行期/读旧档时出错。
  - 瞬态重建清单散落各系统，“漏了一个重建系统 → 读档后无形状/无速度/无光照”的故障模式真实存在。
  - 类型注册表手工维护，漏注册会在读取时报 `unknown type`。
  - 实体重映射依赖 `OldToNewEntityMapping`，任何在读取时绕过它的实体引用（例如直接写死 `Entity` 值）都会指向无效实体。
  - 何时重访：若引入多人/回放或需要跨平台数据交换，需重新评估二进制归档的可移植性；若组件种类继续暴涨，应加自动化的“字段覆盖检查”或生成式读写。
- **验证**：
  - 文档：`doc/saving_system.md:16-160`、`160`（瞬态约定）、`202-209`（容器格式）。
  - 显式读写与版本：`src/auto-evo/selection_pressure/CompoundCloudPressure.cs:64-93`；`src/auto-evo/Miche.cs:72-87`；`src/microbe_stage/MicrobeWorldSimulation.cs:135-185`、`333-364`；`src/microbe_stage/Patch.cs:196-250`。
  - ECS 序列化与重映射：`src/saving/serializers/EntityWorldSerializers.cs:27-120`；`src/general/base_stage/WorldSimulation.cs:601-666`。
  - 容器与类型注册：`src/saving/Save.cs:24`、`254-292`；`src/saving/TarHelper.cs:9-27`；`src/saving/serializers/ThriveArchiveManager.cs:20-40`、`83-99`。
  - 测试目录：`test/code_tests/Saving.Tests/`。
