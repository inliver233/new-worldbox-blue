# Agent Note: 名称主键的 JSON 内容层叠与按名重映射的区块存档

Status: implemented

## Problem

殖民地/模拟游戏的内容（方块、群系、职业、事件、房间等）会被不断增删与改平衡；玩家又有长期存档，还希望用 mod 覆盖或扩展内容。若内容的数字 ID 直接写进存档，任何一次内容重排都会让旧档的方块变成别的东西；若所有内容写死在代码里，mod 必须改源码。需要一种同时满足"内容易改、mod 可覆盖、旧档尽量可读"的数据流。

## Decision

- **内容即 JSON 目录**：规则对象位于 `DwarfCorpContent/World/**/*.json`（Voxels、Biomes、Classes、Races、Species、ResourceItems、Rooms、Designations、Events、Difficulties、Diseases、GrassTypes、DecalTypes 等，共 424 个 JSON）。每个 `Library` 静态分部类在首次访问时用 `FileUtils.LoadJsonListFromDirectory<T>(dir, null, x => x.Name)` 把目录内文件装入 `Dictionary<string,T>`（示例：`DwarfCorp/Library/VoxelLibrary.cs:68-120`；`DwarfCorp/Library/ResourceLibrary.cs:15-32`；`DwarfCorp/AssetManagement/FileUtils-LoadJson.cs:62-84`）。体素加载时按目录枚举顺序重编 `VoxelType.ID`：`_empty=0`、`_designation=1`、其余从 2 递增，并校验不超过 256（`VoxelLibrary.cs:73-110`）。
- **覆盖顺序**：`AssetManager.Initialize` 构造 `DirectorySearchList`：已启用 mod 在前、`BaseContent` 最后（`DwarfCorp/AssetManagement/AssetManager.cs:47-62`）；`EnumerateAllFiles` 按该顺序枚举文件（`:207-218`），`LoadJsonListFromDirectory` 对重名采用先到先得（`FileUtils-LoadJson.cs:62-84`），`LoadJsonListFromMultipleSources` 的注释明确说明 mod 覆盖基础内容（`:44-60`）；纹理/模型解析同样按层级 `ResolveContentPath`（`AssetManager.cs:160-179`）。
- **存档按名重映射**：`ChunkFile` 保存 5 个 `byte[]` 体素数组和 `VoxelTypeMap/GrassTypeMap/DecalTypeMap: Dictionary<int,string>`（`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-52`）；读档 `ToChunk` 时 `Remap` 用"旧 ID→名字→当前库新 ID"建立替换表并线性重写数组，草与贴花按位移取出/写回（`:54-97`）。
- **对象图存档**：`SaveGame.WriteFile` 写每区块 `Chunks/X_Y_Z.chunk`、`Metadata.json`、`World.json`（`DwarfCorp/AssetManagement/GameSave/SaveGame.cs:24-34`）；序列化器设为 `TypeNameHandling.Auto`、`PreserveReferencesHandling.Objects`、`ReferenceLoopHandling.Serialize`、`AllowNonPublicDefaultConstructor`，并带 10 个自定义转换器（`DwarfCorp/AssetManagement/FileUtils-SaveJson.cs:13-69`）；`TypeNameSerializationBinder` 用 `AssetManager.GetSourceModOfType(type).IdentifierString` 绑定程序集，加载时 `GetTypeFromMod` 在对应 mod 程序集解析（`:25-45`；`AssetManager.cs:106-121`）。版本只在元数据层以 `Program.Version` 与 `Program.CompatibleVersions` 白名单校验（`DwarfCorp/World/WorldManager-Loading.cs:106-107`）。
- **代码 mod 钩子**：启用 mod 目录顶层 `.cs` 由 `ModCompiler.CompileCode` 用 `CodeDomProvider` 内存编译（`DwarfCorp/AssetManagement/ModCompiler.cs:11-60`；`AssetManager.cs:71-82`）；扩展点通过 `EnumerateModHooks` 反射特性收集（`AssetManager.cs:136-151`），用于 `[EntityFactory]`（`DwarfCorp/Entities/EntityFactory.cs:35-46`）、`[UpdateSystemFactory]`（`WorldManager-Loading.cs:163-164`）、`[ContextCommand]`（`DwarfCorp/GameStates/Play/PlayState.cs:87-88`）。

## Alternatives considered

- **数字 ID 作为稳定标识（内容表固定序号，绝不重排）** — 最强论据是存档体积小、加载无需重映射、跨版本稳定；但新增类型只能追加、删除后留下空洞，mod 无法插入中间 ID，且合并分支/多人 mod 时编号冲突难解。以名字为主键、数字 ID 仅作运行时索引更符合 DwarfCorp 的 mod 与频繁调内容的需求，故采纳现方案。
- **使用显式的 schema 版本与迁移脚本** — 最强论据是可控、可测试、能处理语义变化；但内容与对象图（组件树、任务、行为）种类太多，为每个版本写迁移成本高。DwarfCorp 选择"新增字段默认值 + 未知字段忽略 + 区块按名重映射 + 版本白名单"的低成本策略，代价是缺少精细迁移（字段删除或改义时只能靠 `CompatibleVersions` 拒绝或容忍）。
- **把内容编译进程序集（资源嵌入/代码生成）** — 最强论据是类型安全、启动快、无运行时解析失败；但改一个数值就要重编译且 mod 必须发程序集，不利于社区。保持目录 JSON + `Library` 静态缓存，代价是运行期加载与字段拼写错误只能在日志中发现（`LoadJsonListFromDirectory` 捕获异常并只记 Sentry/控制台，`FileUtils-LoadJson.cs:73-81`）。

## Consequences

- **收益**：新增方块/物品/职业/事件通常只改 JSON；mod 不重编译游戏即可覆盖或新增内容；区块存档在内容库 ID 变化后仍按名字映射，旧档存活率提高；mod 自定义类型可随 `$type` 与 Binder 往返存档。
- **成本与已知上限**：`Library` 全为静态字典与静态 `Initialized` 标志，无法同时加载两套内容或做无头单测；`VoxelType.ID` 依赖目录枚举顺序，跨文件系统不保证一致（[推断]），`GetVoxelType(short id)` 无越界检查（`VoxelLibrary.cs:116-120`）；`Remap` 对当前库已不存在的名字保留旧数字 ID（`ChunkFile.cs:54-71`），可能映射到错误类型；`TypeNameHandling.Auto` 允许 `$type` 决定实例化类型，存在重命名破坏与不可信存档风险；mod 代码以完整进程权限运行，无沙箱。
- **重访信号**：若出现旧档方块错位，应改为名字优先存档并记录缺失类型回退；若需要多世界/自动化测试，应把 `Library` 实例化并注入；若引入联机或共享存档，必须移除 `TypeNameHandling.Auto` 并改为显式类型白名单。

## Verification

- 内容加载与 ID 重编：`DwarfCorp/Library/VoxelLibrary.cs:68-120`；`DwarfCorp/AssetManagement/FileUtils-LoadJson.cs:44-84`。
- 覆盖顺序：`DwarfCorp/AssetManagement/AssetManager.cs:47-62, 160-218`。
- 区块重映射与对象图序列化：`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`DwarfCorp/AssetManagement/FileUtils-SaveJson.cs:13-69`；`DwarfCorp/AssetManagement/GameSave/SaveGame.cs:24-34`。
- mod 编译与钩子：`DwarfCorp/AssetManagement/ModCompiler.cs:11-60`；`DwarfCorp/AssetManagement/AssetManager.cs:71-82, 136-151`。
