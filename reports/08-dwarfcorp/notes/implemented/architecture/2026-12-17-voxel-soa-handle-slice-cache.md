# Agent Note: 体素 SoA、缓存句柄与切片级网格失效

Status: implemented

## Problem

3D 体素世界要求"每帧读写大量格子"与"玩家改一格就重画地形"同时可行。若每个体素是一个对象（引用类型），4096 个格子就有 4096 次堆分配与指针跳转；若每次改动都重建整块 16×16×16 的网格，连续挖掘几十个格子就会产生平方级的重建成本。还需要让"改一格"的副作用（草、贴花、阳光、探索、事件、液体计数）保持一致而不错乱。DwarfCorp 用 SoA 位打包 + 值类型缓存句柄 + 按 y 切片缓存三层来解决。

## Decision

- **存储**：`VoxelData` 用 5 个 `byte[4096]` 平行数组加每层统计（`LiquidPresent[16]`、`VoxelsPresentInSlice[16]`）与网格缓存 `SliceCache[16]`（`DwarfCorp/World/Voxels/VoxelData.cs:12-41`）。每个字节内含多位字段：`Grass` 高 4 位草型/低 4 位衰减，`Decal` 低 5 位贴花，`Liquid` 高 2 位类型/低 6 位液面（0–8），`RampsSunlightExploredPlayerBuilt` 低 5 位坡道加三个标志位（`DwarfCorp/World/Voxels/VoxelConstants.cs:30-67`）。区块尺寸固定 16³（`:10-21`）。
- **句柄**：`VoxelHandle` 是 `struct`，序列化字段只有 `GlobalVoxelCoordinate Coordinate`，另带 `[JsonIgnore]` 的 `_cache_Chunk`、`_cache_Index`、`_cache_Local_Y`；构造时内联移位/掩码算出区块坐标与体素下标，无效时 `_cache_Chunk=null`（`DwarfCorp/World/Voxels/VoxelHandle.cs:11-131`）。所有属性读写（`TypeID`/`RampType`/`Sunlight`/`IsExplored`/`GrassType`/`DecalType`/`LiquidType`/`LiquidLevel`/`QuickSetLiquid`）直接按下标操作字节，写液体类型时维护 `LiquidPresent`（`:163-334`）。反序列化经 `[OnDeserialized]` 用 `StreamingContext` 中的 `WorldManager` 重建缓存（`:114-118`）。
- **写入副作用**：`OnTypeSet` 更新 `Types`、清草与贴花、维护 `VoxelsPresentInSlice`、失效上方与自身切片、沿 y 向下传播 `Sunlight` 直到不透明方块、若由实变空则 `RadiusReveal(10)` 并清 `IsPlayerBuilt`，最后 `NotifyChangedVoxel(new VoxelChangeEvent{…})` 入队（`VoxelHandle.cs:387-456`）。生成期使用绕过簿记的 `RawSetType/RawSetGrass/RawSetIsExplored`，注释明确警告只在 ChunkGenerator 中使用（`:340-385`）。
- **失效范围**：`InvalidateVoxel` 只失效本区块的该 y 切片；若体素位于区块 X/Z 边界（含四角），还失效相邻区块同一 y 切片（`VoxelHandle.cs:463-507`）。`VoxelChunk.InvalidateSlice(y)` 清 `Data.SliceCache[y]` 并经 `ChunkManager.InvalidateChunk` 入重建队列（`DwarfCorp/World/Voxels/VoxelChunk.cs:31-40`；`DwarfCorp/World/Voxels/ChunkManager.cs:33-42`）。
- **重建**：`ChunkRenderer.Update` 每帧用视锥维护可见区块列表，新可见区块入队，不可见区块标 `Visible=false` 并记录最近可见周期（`DwarfCorp/World/Voxels/ChunkRenderer.cs:87-132`）；`RebuildVoxelsThread` 跳过不可见区块，重建时命中 `SliceCache[y]` 的层直接复用，未命中的层重算后 `RawPrimitive.Concat` 合并（`ChunkManager.cs:177-197`；`DwarfCorp/World/Voxels/VoxelListPrimitive.cs:183-242`），常驻 GPU 网格数超过 `MaxLiveChunks=10` 时按最久未可见淘汰（`ChunkManager.cs:182-192`；`DwarfCorp/GameSettings.cs:216`）。

## Alternatives considered

- **托管对象体素（每个体素一个 class 或 struct 对象数组）** — 最强论据是字段访问直观、类型安全、无位运算错误；但 4096 个对象/区块的堆开销与 GC 压力、字段分散导致的缓存不命中，与扫描整层建网格的访问模式冲突。位打包则在 20KB/区块内放下全部状态，被采纳。
- **把设计标记/建筑信息也塞进体素位域或并行数组** — 最强论据是网格构建时无需查外部字典（当前每体素查 `DesignationSet` 正是热点，代码留有 `Todo: Store designations per chunk.`，`VoxelListPrimitive.cs:334-335`）；但标记是低频、可变长、带 Tag 与 Task 引用的对象，塞进定长位域难以表达多条标记。保持外置字典、按需缓存为区块级索引是更现实的折中（尚未实现）。
- **每次改动重建整块而不是按 y 层切片** — 最强论据是逻辑简单（无需处理跨层依赖）；但 3D 挖掘绝大多数只影响一层（上方一格的逐层剔除由 `InvalidateVoxel(above)` 单独处理），切片粒度把典型重建成本降低约 16 倍，因此保留切片缓存。

## Consequences

- **收益**：体素读写与网格扫描都落在连续字节数组上；改一格只重建一层（及贴边邻块的一层）；"非空层计数"让草更新与水更新可直接跳过空层（`DwarfCorp/World/Voxels/ChunkUpdate.cs:32-35`；`DwarfCorp/World/Water/WaterManager.cs:159`）；`VoxelHandle` 以 `Coordinate` 判等，可安全用作字典键。
- **成本与已知上限**：句柄持有裸区块引用，跨帧长期保存（如 Zone 的 `List<VoxelHandle>`、Designation）依赖反序列化重建与区块不移动这两条约定；类型写触发的 `Sunlight` 向下循环最坏是整列高度，批量放置方块时成本叠加；`VoxelType` 的数字 ID 由加载顺序重编（`DwarfCorp/Library/VoxelLibrary.cs:79-108`），存档只能靠 `ChunkFile` 的名字表兜底（`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:54-71`）；后台线程直接创建与销毁 GPU primitive（`ChunkManager.cs:178`；`VoxelChunk.cs:105-127`）在现代图形 API 下有风险。
- **重访信号**：出现后台线程渲染崩溃/闪烁时应把顶点数组生成与 GPU 上传拆分；若单位/区域长期持有大量句柄，应改用坐标+世代或区块 ID；若存档在内容更新后出现"方块变种"，应改为纯名字标识而非数字 ID。

## Verification

- 存储与位域：`DwarfCorp/World/Voxels/VoxelData.cs:12-41`；`DwarfCorp/World/Voxels/VoxelConstants.cs:8-78`。
- 句柄缓存与写路径：`DwarfCorp/World/Voxels/VoxelHandle.cs:26-131, 163-334, 387-507`。
- 切片失效与重建：`DwarfCorp/World/Voxels/VoxelChunk.cs:31-40, 105-127`；`DwarfCorp/World/Voxels/ChunkManager.cs:33-42, 147-211`；`DwarfCorp/World/Voxels/VoxelListPrimitive.cs:183-242`。
- 可见性与淘汰：`DwarfCorp/World/Voxels/ChunkRenderer.cs:87-132`；`DwarfCorp/GameSettings.cs:216`。
