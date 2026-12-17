# 08-dwarfcorp 专题深挖：3D 体素地形、规划服务与个体 AI

> 二次深挖探针独立专项文档（2026-12-17）。范围：`repos/08-dwarfcorp/DwarfCorp/`（C# / XNA-FNA / Newtonsoft.Json / LibNoise）。本文不修改主报告，只做子系统级补充与纠偏；所有 `路径:行号` 均为仓库内真实锚点，推断处标注 `[推断]` 或 `[归纳]`。

> 路径约定：正文锚点为节省篇幅常写 `文件名:行号`（如 `ChunkManager.cs:178`），完整相对路径见 §9 末尾的「锚点文件路径对照表」；已带目录的锚点均相对仓库根 `repos/08-dwarfcorp/DwarfCorp/`。

## 0. 题面勘误：这些名字在仓库里并不存在

任务书里出现的若干符号并非 DwarfCorp 的真实类型。为避免下游误用，先列映射关系（已用全局搜索核实）：

| 题面名称 | 仓库实际情况 | 最接近的真实符号与锚点 |
|---|---|---|
| `VoxelChunk` | 存在 | `World/Voxels/VoxelChunk.cs:11`（partial 类，另有 `VoxelChunk-Motes.cs`） |
| `VoxelHandle` | 存在，是 `struct` 值类型 | `World/Voxels/VoxelHandle.cs:11` |
| `Voxel` | 没有独立 `Voxel` 类；"一个体素"由 `VoxelHandle` 表达，类型定义在 `VoxelType` | `World/Voxels/VoxelType.cs:15-78` |
| `VoxelIcon` | 不存在 | 图标生成是 `Library` 的静态纹理生成器 `RenderVoxelIcons`，标注 `[TextureGenerator("Voxels")]`：`Library/VoxelLibrary.cs:156-225` |
| `VoxelChunkManager` | 类名是 `ChunkManager` | `World/Voxels/ChunkManager.cs:11-289`、`ChunkManager-Data.cs:11-97` |
| `VoxelPlan` | 不存在。体素侧的"计划标记"是 `DesignationSet`，寻路计划是 `PlanService`/`PlanAct` | `World/Designations/DesignationSet.cs:12-241`；`Tools/Planning/PlanService.cs:73-109` |
| `Plan` / `PlanAct` | `Plan` 无；`PlanAct` 是叶子行为 | `TaskManagement/LeafActs/PlanAct.cs:43-426` |
| `Act` / `Task` / `TaskManager` | 存在 | `TaskManagement/Act.cs:17-78`、`TaskManagement/Task.cs:9-57`、`TaskManagement/TaskManager.cs:13-136` |
| `Pathfinder` / `AStar` | 无 `Pathfinder` 类；核心是 `AStarPlanner` + `CreatureMovement` 邻域能力表 | `Tools/Planning/AStarPlanner.cs:135-729`、`World/CreatureMovement.cs:42-58, 343-345, 797-880` |
| `Liquid` 系统 | 无 `Liquid` 类；液体在 `WaterManager` + `LiquidType` + `LiquidPrimitive` | `World/Water/WaterManager.cs:18-270`、`World/Water/LiquidType.cs:42-48` |

一个必须提前指出的总体判断：DwarfCorp 的"体素 + 规划 + 个体 AI"是一条分期演进、互相妥协的链路——它同时保留了**旧渲染路径**（`VoxelListPrimitive`，单文件 900+ 行）与**新几何生成器**（`GeometryBuilder`，默认关闭，`Debugger.Switches.UseNewVoxelGeoGen = false`，`Debugger.cs:37`），也保留了**未接线的匈牙利算法任务分配**与**基本失效的重试/逆向寻路**。理解哪些是"活的"、哪些是"死代码"比照抄架构更重要。

---

## 1. 3D 体素地形子系统

### 1.1 存储布局：16³ 分块 + 5 条 SoA 字节数组 + 逐层计数

仓库采用固定 16×16×16 的 chunk（`VoxelConstants.cs:10-17`：`ChunkSizeX/Y/Z = 16`，`ChunkVoxelCount = 4096`，除/模用移位与掩码 `XDivShift = 4`、`XModMask = 0x0F`）。线性索引是强调 Y-major 的 `Y*256 + Z*16 + X`：

```csharp
// World/Voxels/VoxelConstants.cs:23-26
public static Int32 DataIndexOf(LocalVoxelCoordinate C)
{
    return (C.Y * ChunkSizeX * ChunkSizeZ) + (C.Z * ChunkSizeX) + C.X;
}
```

`VoxelData`（`World/Voxels/VoxelData.cs:12-41`）明确注释为 SoA（Structure of Arrays），每个 chunk 不是对象数组，而是 5 条 `byte[4096]` 加上逐层（slice，按 Y 分层）的计数与缓存：

| 字段 | 类型 | 语义 / 位布局 | 说明 |
|---|---|---|---|
| `Types` | `byte[4096]` | 体素类型 ID（0=空，1=designation，实体类型从 2 起，`Library/VoxelLibrary.cs:71-153`） | 上限 256（`MaximumVoxelTypes`，`VoxelConstants.cs:28`） |
| `Grass` | `byte[4096]` | 高 4 位草地类型（上限 16）、低 4 位草地衰减计数（`GrassTypeShift=4`, `GrassTypeMask=0xF0`, `GrassDecayMask=0x0F`，`VoxelConstants.cs:33-37`） | 两个字段挤一个字节 |
| `Decal` | `byte[4096]` | 低 5 位贴花类型（上限 32），高 3 位保留（`VoxelConstants.cs:40-46`） | |
| `Liquid` | `byte[4096]` | 高 2 位液体类型（4 种），低 6 位液面等级（0–8 实际使用）（`VoxelConstants.cs:62-65`） | 液位上限 63，但水管理器只用 0–8 |
| `RampsSunlightExploredPlayerBuilt` | `byte[4096]` | 低 5 位斜坡类型（0–31，1/2/4/8 四角掩码），bit5 阳光、bit6 已探索、bit7 玩家建造（`VoxelConstants.cs:49-60`） | 四个标志复用一字节 |
| `LiquidPresent` | `int[16]` | 每 Y 层非空液体体素数/液位计数 | 供水算法跳过整层 |
| `VoxelsPresentInSlice` | `int[16]` | 每 Y 层非空体素计数 | 空层可直接跳过网格生成 |
| `SliceCache` | `RawPrimitive[16]` | 每 Y 层缓存好的网格原语 | 脏标记下沉到"层"粒度 |

内存账（`[归纳]`）：每 chunk 数据 = 5×4096 字节 = 20 KB，加 16×4×2 + 16 个引用，约 20.3 KB；计数与缓存使"改一个体素"只需重建同一 Y 层及相邻层的切片，而不必重建整块。

另有 `VoxelConstants.cs:69-75` 的 `SelectionID` 位打包（`SelectionIDBit=0x80000000`、Y 占 7 位、X/Z 各 12 位），用于选择框渲染，属于与地形数据正交的辅助编码。

`VoxelChunk` 自身字段（`World/Voxels/VoxelChunk.cs:11-28`）：

| 字段 | 类型 | 作用 |
|---|---|---|
| `Data` | `VoxelData` | 上述 SoA 数据 |
| `Primitive` | `VoxelListPrimitive`（或新几何路径下的原语） | 渲染网格 |
| `PrimitiveMutex` | `object` | 主线程与重建线程互斥 |
| `MoteRecords` | `MoteRecord[16]` | 每层草叶粒子实例记录（`VoxelChunk-Motes.cs`） |
| `Liquids` | 字典 | 液体相关缓存（`RebuildLiquids`，`VoxelChunk.cs:94-103`） |
| `DynamicLights` | 集合 | 体素动态光源 |
| `Components` | `HashSet<GameComponent>` | 挂在 chunk 上的组件（门、家具等） |
| `RootEntities` | 集合 | 该 chunk 内实体 |
| `Visible` | bool | 相机可见性，被重建线程用作"可见块不驱逐"判断（且见 §1.4 的缺陷） |

### 1.2 `VoxelHandle`：持缓存的轻量值类型

`VoxelHandle` 是 `struct`（`VoxelHandle.cs:11`），核心是把"全局坐标 → chunk + 局部索引"的除法结果缓存在值里，字段见 `VoxelHandle.cs:17-24`（`_cache_Chunk`、`_cache_Index`、`_cache_Local_Y`、坐标等）。每次构造/改变坐标通过 `UpdateCache`（`VoxelHandle.cs:26-72`）计算：

- 负数坐标用 `(Coordinate.X & 0x80000000) >> 31` 取符号位，再取 `sX`；
- chunkX = `(X >> 4) - sX`；localX = `(sX << 4) + (X & 0xF) - sX`。
- `[推断]` 这段"`(sX<<4)+…-sX`"对负坐标等价于把负余数再平移，读代码其本意是算术右移补正，但 `(X & 0xF)` 对负数得到的是补码低 4 位；当 `sX=1` 时局部坐标会变成 `15 + (X&0xF)` 的变体，是否与 chunk 坐标一致取决与 C# 对负数的 `&` 语义，存在 off-by-one 风险——这是"手写负坐标取模"的经典坑，自研实现应直接用 `Math.DivRem`/`FloorDiv` 并写单测覆盖 `-1, -16, -17`。

反序列化用 `[OnDeserialized]` 重建缓存（`VoxelHandle.cs:114-118`，RTS 式 `StreamingContext`），避免把 `_cache_Chunk` 写进存档。实现 `Equals`/`GetHashCode`（`VoxelHandle.cs:134-158`）以便放进字典；`QuickCompare` 用 `ulong` 把 chunk x/z（各 16 位）与局部 index（16 位）打包（`World/Voxels/VoxelHelpers/GetVoxelQuickCompare.cs:16-27`），用于哈希去重。

通过 `Handle` 读写的关键属性：

- `TypeID`/`Type`（`VoxelHandle.cs:187-213`）：读写 `Data.Types`；写入走 `RawSetType`（`355-375`）并触发 `OnTypeSet`。
- `IsVisible`（`216-219`）、`Sunlight`（`222-230`）、`IsExplored`（`233-251`，setter 调 `InvalidateVoxel` 并触发事件）、`IsPlayerBuilt`（`254-262`）。
- `GrassType`（`265-273`）：setter 调 `InvalidateVoxel`（第 271 行）；`GrassDecay`（`276-280`）：**不**调用失效——见 §1.7 的草地衰减视觉不刷新问题。
- `DecalType`（`283-291`）、`LiquidType`（`294-308`）：维护所在层的 `LiquidPresent` ±1（第 300-303 行）。
- `LiquidLevel`（`311-318`）、`QuickSetLiquid`（`325-334`）。
- `RawSetIsExplored`（`345-348`）、`RawSetGrass`（`382-385`）：绕过事件/失效的特快路径。

`OnTypeSet`（`VoxelHandle.cs:387-456`）是体素变更的总枢纽，按顺序做：

1. 清草与贴花（`Grass`/`Decal` 归零）；
2. 维护 `VoxelsPresentInSlice` 计数（±1）；
3. 标记本层与上一层的切片失效（第 415-418 行），触发原因：本层几何变化、上层需重新做"面向下方是否被挡"剔除；
4. 向下传播阳光：从该格向下循环，把被遮挡的 `Sunlight` 位清掉（第 420-434 行）；
5. 若 `VoxelType` 标记为 `blockDestroyed`（如树木/支撑物），调用 `RadiusReveal(..., 10)` 揭图并清 `IsPlayerBuilt`（第 436-443 行）；
6. `NotifyChangedVoxel(VoxelTypeChanged)`（第 446-452 行），通知 `ChunkManager` 的 `ChangedVoxels` 队列。

调用 `voxel.Invalidate()`（`VoxelHandle.cs:463-492`）则直接做几何失效：置空本 Y 层 `SliceCache`，并在 X/Z 到达 chunk 边缘时连带通知相邻 chunk 的对应层（含对角方向，共 8 邻）；`InvalidateNeighborSlice`（`494-507`）是底层实现。`InvalidateSlice`（`VoxelChunk.cs:31-40`）在锁住 `Data.SliceCache` 后置空切片并让 `Manager.InvalidateChunk` 入队。

### 1.3 材质 / 草地 / 贴花 / 斜坡与图标

- `VoxelType`（`World/Voxels/VoxelType.cs:15-78`）承载：可见性、是否实心/可站立、`CanDig`、`blockDestroyed`、`ReleasesResource` 与掉落概率、`Liquid` 相关、`Template`（对应 `TemplateSolidShapes`：SoftCube/HardCube/LowerSlab）、以及纹理/材质字段。类型实例由 `VoxelLibrary` 从 `DwarfCorpContent/World/Voxels/*.json` 加载（如 Dirt.json），静态 ID 从 2 开始（0=empty、1=designation 占位，`Library/VoxelLibrary.cs:71-153`）。
- 草地：`GrassType`（`World/Voxels/GrassType.cs:10-45`）与 `GrassLibrary`（ID 从 1 起，`Library/GrassLibrary.cs:50-86`）；贴花 `DecalType`/`DecalLibrary`（`Library/DecalLibrary.cs:23-50`）。草地用一个 byte 同时存"草种 4 位 + 衰减 4 位"，衰减到 0 再退化/扩散（§1.7）。
- 斜坡：`RampsSunlightExploredPlayerBuilt` 低 5 位的 `RampType` 是 4 角 bitmask（`World/Voxels/Enums.cs:50-113`），渲染时决定哪四个角抬升成坡；只用 16 种组合中的小部分。
- 图标：`Library.RenderVoxelIcons`（`Library/VoxelLibrary.cs:156-225`）带 `[TextureGenerator("Voxels")]`，在启动时把各体素类型的小立方体渲染到纹理图集（由 `SpriteAtlas.cs:144-151` 的生成器扫描调用）。它只在初始化跑一次，不是运行时子系统。
- 数据驱动：JSON 字段映射、`VoxelLibrary` 建立 ID 表；`Library` 为静态单例集合（`VoxelLibrary`、`GrassLibrary`、`DecalLibrary`、`DesignationLibrary`、`ClassLibrary`、`ZoneLibrary` 等）。

### 1.4 脏传播与网格重建管线

调用顺序（挖掘/建造触发）：

```
VoxelHandle.Type = newType
  → RawSetType → OnTypeSet
      → InvalidateVoxel（本层 + 邻 chunk 边界层置空 SliceCache）
      → NotifyChangedVoxel → ChunkManager.ChangedVoxels.Enqueue
  → ChunkManager.Update（主线程，WorldManager.cs:321 每帧）
      → 排空 ChangedVoxels：IVoxelListener.OnVoxelChanged + TaskManager.OnVoxelChanged(voxel)
  → ChunkManager.InvalidateChunk（入 RebuildQueue）
      → RebuildVoxelsThread（后台线程）
          → chunk.Rebuild(graphicsDevice) → GeometryBuilder / VoxelListPrimitive 重建 Primitive
```

`ChunkManager`（`World/Voxels/ChunkManager.cs`）：

- 队列：`RebuildQueue`、`InvalidColumn` 等（25-31 行）；`InvalidateChunk`（33-42 行）在 `lock` 下用 `RebuildQueue.Contains` 去重——**线性扫描**，大批量挖掘时是 O(n²) 热点；`InvalidColumn` 用于"整列（垂直一列 chunk）失效"，按列去重入队（54-71 行）。
- `ChangedVoxels` 是 `ConcurrentQueue<VoxelChangeEvent>`（73-81 行），主线程在 `Update`（248-271 行）排空后逐条回调 `IVoxelListener.OnVoxelChanged`（组件监听，如门、植物）并调用 `World.TaskManager.OnVoxelChanged(voxel)`（`TaskManager.cs:101-107`，遍历全部任务做可行性失效检查——任务多时也是 O(任务数)/体素）。
- 后台线程：`StartThreads`（140-145 行）拉起 `RebuildVoxelsThread`（147-211 行）和 `UpdateChunks`（232-246 行）。`RebuildVoxelsThread` 循环取队列：跳过 `!chunk.Visible` 的块（第 177 行），调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（第 178 行）；在 `lock` 中做 LRU 驱逐：对 `liveChunks` 按最后使用时间排序，块数 > `MaxLiveChunks`（默认 10，`GameSettings.cs:216`）时 `DiscardPrimitive` 释放显卡资源，但 `if (liveChunks[0].Visible) break;`（182-192 行）保证"当前可见块不驱逐"。
- `UpdateChunks`（232-246 行）每 100ms 醒来，若 `DwarfTime.LastTime.IsPaused` 则跳过，否则 `ChunkUpdate.UpdateNextChunk` 做逐块慢更新（§1.7）。
- `ChunkUpdateTimer = 0.1s`（Game 模式，第 98 行）。
- `ChunkManager-Data.cs`：`ChunkMap` 为扁平数组（21-31 行），坐标包围盒检查 `CheckBounds/ConfineToBounds`（33-53 行），`LoadChunks`（75-97 行）按范围加载。
- `ChunkManager.Destroy`（279-289 行）停线程并清理。

**一个实际缺陷**：`ChunkRenderer.Update`（`World/Voxels/ChunkRenderer.cs:107-132`）先把当前视野内所有 chunk 的 `RenderCycleWhenLastVisible = RenderCycle`，随后**对同一个刚赋值的 `RenderList`（等于 `visibleSet.ToList()`）**再检查 `if (chunk.RenderCycleWhenLastVisible != RenderCycle) chunk.Visible = false;`——条件永远为假，`Visible` 永不会变 false `[归纳/代码分析]`。后果：`RebuildVoxelsThread` 里 `if (liveChunks[0].Visible) break;` 使 LRU 驱逐几乎永不触发，`MaxLiveChunks` 形同虚设，长时游戏显存/内存随访问过的 chunk 单调增长（除非 `DiscardPrimitive` 被别处调用）。修复应为"对比上一帧的 RenderList 或每 chunk 保存上次可见帧号，把不等于当前帧的置 false"。

### 1.5 网格生成：SliceCache、新旧两条路径与光照

**切片缓存**：`SliceCache`（`World/Voxels/ChunkBuilder/SliceCache.cs:13-56`）把"一个 Y 层（16×16 顶面 + 侧面）"作为可缓存的 `RawPrimitive` 单元。`GeometryBuilder.CreateFromChunk`（`World/Voxels/ChunkBuilder/GeometryBuilder.cs:19-75`）只重新生成"失效层以及邻层"（`maxViewingLevel` 截断，第 30 行），每层在 `lock (Data.SliceCache)`（35-52 行）中检查缓存并在需要时生成；随后 `Concat` 合并各层顶点/索引（66 行），索引强制转 `ushort`（71 行）——意味着单 chunk 索引数必须 ≤ 65535，实现上以每层独立顶点缓冲规避 `[归纳]`。退化层（`VoxelsPresentInSlice[y]==0`）直接跳过。

**两套生成路径**（由 `Debugger.Switches.UseNewVoxelGeoGen` 切换，默认 false，`Debugger.cs:37`）：

1. 旧路径 `VoxelListPrimitive`（`World/Voxels/VoxelListPrimitive.cs`，近 920 行）：`InitializeFromChunk`（183-242 行）遍历体素，`BuildVoxelGeometry`（289-316 行）、`BuildDesignationGeometry`（332-379 行，把设计标记画成高亮框）、`BuildVoxelFaceGeometry`（388-460 行）、`TopFace`（462-599 行）逐面发射顶点；`flippedQuad`（449-459 行）控制绕序。体素光照由 `VoxelListPrimitive-CalculateVertexLight.cs` 计算（环境光、太阳光、动态光叠加）。草叶边缘（fringe）在 660 行之后。
2. 新路径 `GeometryBuilder`（`ChunkBuilder/GeometryBuilder.cs:19-298`）：`CreateFromChunk` → `GenerateVoxelGeometry`（90-104 行）→ `FaceGeometry`（106-143 行）→ `PrepVerticies`（235-288 行）/`AddQuad`（290 行），剔除走 `GeometryBuilder-Culling.cs` 的 `IsFaceVisible`（17-80 行），探索遮罩在 `GeometryBuilder-Exploration.cs`，草缘在 `GeometryBuilder-Fringe.cs`。几何模板集中在 `TemplateSolidLibrary.cs:19-31`（`SoftCube` 可斜坡、`HardCube`、`LowerSlab`），定义在 `Geo/TemplateSolid.cs:31, 93` 与 `Geo/TemplateFace.cs:12`（`FaceCullType`：Cull / CannotCull 等）。

**顶点光照**（`ChunkBuilder/VertexLighting.cs:15-93`）：环境光按当前格"周围被遮挡体素比例"`(1 - hitProportion) * 255` 计算；太阳光为邻居 `Sunlight` 位求和后按面朝向加 boost（顶面 0.25、右下侧面 0.15，27-42、72-75 行）。这意味着**一个体素被挖掉会改变周围 26 邻格的光照顶点色**，所以 `OnTypeSet` 必须连带失效上层；如果自研采用顶点色光照，脏区域半径至少为"邻居一格"。

**液体网格** `LiquidPrimitive : VoxelListPrimitive`（`Graphics/Primitives/LiquidPrimitive.cs`）：`InitializePrimativesFromChunk`（167 行起）只处理 `LiquidPresent>0` 的层（189 行），`AddCaches`（120-160 行）按液体类型缓存；在 `VertexLock` 下把 `VertexBuffer` 置空（332-363 行）；表面平滑算法（468-537 行）对每格液高采样邻域 `LiquidLevel/8` 求平均、钳制 0.25–1 并混入"泡沫度"，用 `flippedQuad`（542 行）保证液面朝上。草叶粒子则用实例化 `MoteRecord`（`VoxelChunk-Motes.cs`），`MoteRecords[16]` 每层一条记录，避免逐叶发射 draw call。

性能注意：`ChunkManager.RebuildVoxelsThread` 里 `chunk.Rebuild(GameState.Game.GraphicsDevice)`（178 行）运行在后台线程，却在**后台线程触碰 XNA `GraphicsDevice` 创建/更新缓冲区**——XNA/FNA 的 `GraphicsDevice` 线程模型要求在主线程（或特定 DX 上下文）操作，实机容易触发设备争用或异常 `[推断]`；同时 `chunk.Visible` 与 `Primitive` 在主线程读取、后台线程改写，缺少按 `PrimitiveMutex` 的完整栅栏 `[推断]`。

### 1.6 液体 CA：网格元胞自动机

`WaterManager`（`World/Water/WaterManager.cs`）实现"离散液位 0–8"的 CA，关键常量（18-24 行）与结构：

| 常量/字段 | 值 | 语义 |
|---|---|---|
| `maxWaterLevel` | 8 | 单格最大液位 |
| `inWaterThreshold` | 5 | 液位 ≥5 视为"在水中"（呼吸/游泳判定，见 `VoxelHelpers/VoxelIsCompletelySurrounded.cs` 用 `LiquidLevel<4`） |
| `EvaporationLevel` | 1 | 液位 ≤1 时参与蒸发 |
| 蒸发概率 | 1% | 每 tick 每格 |
| `NeighborPermutations` | 6×4 | 6 个面方向 × 4 种遍历顺序，避免方向偏置（27-35 行） |
| `RollArray` | 预生成随机表（39-46 行） | 减少每步 RNG 调用 |
| `SplashQueue` | 并发队列（48-59 行） | 跨线程液体变动汇总后由主线程 `Splasher` 消费 |

`UpdateWater`（142-152 行）每轮遍历所有 chunk，对每个 chunk 先 `RebuildLiquids` 再 `DiscreteUpdate`（154-270 行）：

1. 若某层 `LiquidPresent[y]==0` 跳过（159 行）；按 `layerOrder`（161 行）决定从下到上/上到下处理顺序；
2. **蒸发**（176-184 行）：液位 ≤ `EvaporationLevel` 且命中 1% 则减 1；
3. **下落**（186-200 行）：下方可容纳液体时向下转移（水受重力，优先填底）；
4. **填平**（204-224 行）：`spaceLeft` 计算后从上方补入；
5. **熔岩烧草**（226-229 行）：熔岩液位改变时把接触的草地清掉；
6. **横向扩散**（231-267 行）：按 `GetSpreadRate(level)` 计算可移动量 `amountToMove = (int)(level * rate)`（247 行），rate 水 ≈0.5、熔岩 ≈0.1–0.2（`GetSpreadRate`，129-140 行）；只在目标格液位低于源格时流动；大于 2 的扩散生成飞溅（`CreateSplash`，89-127 行，25% 概率跳过以省性能）；达到稳定即 `break`（263 行）。
7. **水+熔岩**：`HandleLiquidInteraction`（78-87 行）当水与熔岩相邻/相遇时把该格变成 `Stone` 并触发冒烟。

调度：`AutoScaleThread`（`World/AutoScaleThread.cs:14-19, 48-113`）以自适应节拍运行 CA——`TimeBudget=0.05s`、`Frequency=0.2s`，频率范围 min 0.1 / max 2.0、步进 0.3；实际是"在 0.05s 内尽量处理，超时则降频、有余量则升频"的软实时方案。飞溅/音效在主线程由 `Splasher`（`Splasher.cs:50-79`）消费，`WorldManager.Update` 第 319 行更新；`WorldManager` 每帧后调用 `ChunkManager.Update`（321）。`LiquidType`（`LiquidType.cs:42-48`）只描述"水/熔岩"的属性（颜色、扩散率等）。

**并发风险**：CA 线程直接读写 `VoxelHandle`/`VoxelChunk.Data`，而主线程同一时间可能因挖掘、建造调用 `RawSetType` 并调整 `VoxelsPresentInSlice`/`LiquidPresent`；没有每 chunk 的快照或锁，数据竞争与闪烁可用于解释实机偶尔的"液体残留/丢失" `[推断]`。自研时应采用"逻辑世界（固定 tick、单线程或分块锁）→ 渲染快照"的分离，而不是让渲染/CA 线程共享可变体素数组。

### 1.7 `ChunkUpdate`：草地衰减与扩散的慢更新

`World/Voxels/ChunkUpdate.cs:14-110` 每次只处理一块，由 `UpdateChunks` 线程按 100ms 节拍驱动：

- 跳过空层（35 行）；
- **衰减**（43-61 行）：对带草格把 `GrassDecay` 减 1（第 60 行），到 0 时清草；注意直接改字节，**不调用 `InvalidateVoxel`**，且 `GrassDecay` setter 本身也不失效（`VoxelHandle.cs:276-280`），因此草地上色可能不随衰减刷新 `[推断]`；
- **扩散**（64-97 行）：若上方为空、同生物群系、无实体占位，以 `RandEvent(0.1f)`（94 行）概率向邻格蔓延草种；
- 改动"延迟应用"（102-109 行）以减少锁持有。

这个模块说明了一个取舍：草地这类"纯视觉、可渐变"的状态用低频后台线程处理是合适的，但必须显式通知渲染层脏标记；DwarfCorp 在此处漏了。

### 1.8 世界生成与存档衔接

- 生成：`World/ChunkGeneration/Generate.cs:19-64`、`GenerateChunk.cs:18-84`、`CastSunlight.cs`（逐列向下打光并置 `Sunlight` 位）、`GenerateWater.cs`（海平面/湖泊液位填充）、`GenerateOres.cs:45`（`new Random(voxelType.ID)`，即矿脉噪声种子取矿物类型 ID，导致同类型矿在同种子下形态可复现但与 chunk 坐标相关，`[推断]` 跨世界同构）。
- 存档：`AssetManagement/GameSave/ChunkFile.cs:17-135` 把 `VoxelData` 序列化为可压缩流；其中 `ToChunk` 重建 `LiquidPresent` 时用**液位求和**（109-112 行），而运行时 `VoxelHandle.LiquidType` setter 维护的 `LiquidPresent` 是**计数增减**（`VoxelHandle.cs:300-303`）——两者语义不一致；只因消费方（`WaterManager.DiscreteUpdate` 159 行、`LiquidPrimitive` 189 行）都只判断 `==0`，才未爆雷 `[归纳]`。这是"缓存派生字段在序列化时重算口径不一致"的典型坑。
- 世界尺寸：`WorldManager-Loading.cs:117` 的 `WorldSizeInChunks`；`PlayData.cs`、`SaveGame.cs` 组织存档；`WorldManager-Saving.cs` 负责存读。

### 1.9 地形部分对自研 WorldBox-like 的迁移要点

**该抄的**：

1. 16³ chunk + SoA 字节数组 + 位域打包（草/贴花/斜坡/标志/液体），单位体素 5 字节，对 3D 体素沙盒非常划算；再配逐层计数实现 O(层) 跳过。
2. "失效到 Y 层、缓存 `RawPrimitive`"的切片级脏粒度：改动半径小（爆炸/挖掘）时只重建 1–2 层而非整块。
3. `VoxelHandle` 值类型 + 缓存 chunk/索引，避免每格访问的除法；但负坐标必须用 `FloorDiv` 并写边界测试（不要照抄它的移位技巧）。
4. 液体用 0–8 离散液位 + `(int)(level*rate)` 的每 tick 有限流量 + 自适应时间预算线程（`AutoScaleThread` 思路）；水+熔岩→石材的简单交互规则。
5. `TemplateSolid`（SoftCube/HardCube/LowerSlab）模板化面生成 + 顶点光照的"邻居传播"预期。

**不该照抄的**：

1. 后台线程直接调用 `GraphicsDevice` 重建 GPU 资源 + 与主线程无完整同步——应改成后台只算顶点/索引 CPU 缓冲，主线程上传；或采用"分块任务 + 双缓冲"。
2. `Visible` 帧记录的同帧比较 bug 与失效的 LRU——自研应明确"离屏 N 帧即不可见 → 可释放 GPU 资源，但保留 CPU 数据"。
3. 整数除法的负坐标取模；`Queue.Contains` 去重；`ChunkRenderer` 每帧分配 `HashSet`/`ToList`（107-132 行）——可用代数环形缓冲或 dirty 位图。
4. 让 CA 线程直接改共享 `VoxelData`；应把"逻辑体素"与"渲染网格"分离，CA 在逻辑层单线程或分块锁下跑。
5. 存档重算派生字段时口径要与运行时一致（或干脆不存派生字段，读档后重建）。

---
## 2. 任务系统、协程行为树与规划服务

### 2.1 四层结构总览

DwarfCorp 的"计划与执行"分为四层，互相不通过统一的黑板通信，而是靠对象引用（体素/实体/任务）与全局单例耦合：

| 层 | 代表类型 | 职责 | 线程 |
|---|---|---|---|
| 体素计划层 | `DesignationSet`（`World/Designations/DesignationSet.cs:12-241`）、`DesignationType`（`DesignationType.cs:3-18`：Dig=1、…、PlaceObject=128） | 玩家在体素上打的"要做的事"标记，是挖掘/建造任务的来源 | 主线程 |
| 任务层 | `Task`/`TaskManager`（`TaskManagement/Task.cs:9-57`、`TaskManager.cs:13-136`）、`TaskCategory`/`TaskPriority`（`Enums.cs:8-46`） | 全局可领取工作项池：添加、取消、按优先级/类别/可行性挑选、分配给矮人 | 主线程（`WorldManager.Update` 195 行调用） |
| 行为层 | `Act` 及其组合子（`TaskManagement/Act.cs:17-78`、`ControlFlow/*`）、`Blackboard`（`Blackboard.cs:9-53`） | 用 C# 迭代器（`IEnumerator<Status>`）编写的协程行为树；每帧推进一次 `Tick()` | 主线程（个体 `Update` 中） |
| 规划服务层 | `PlanService`（`Tools/Planning/PlanService.cs:73-109`）、`Service<TReq,TRes>`（`Tools/ServiceArchitecture/Service.cs:19-153`）、`AStarPlanner`（`Tools/Planning/AStarPlanner.cs`） | 跨线程异步 A* 请求/响应，供 `PlanAct` 与 `FollowPathAct` 使用 | 后台线程池 |

不存在统一的 "Planner" 组件：**任务选择由 `TaskManager.GetBestTask` + `CreatureAI/DwarfAI` 完成；路径选择由 `PlanAct` 调用 `PlanService` 完成；动作执行由 `Act` 树完成**。

### 2.2 Task 与 TaskManager

`Task`（`TaskManagement/Task.cs:9-57`）是抽象基类，关键约定是**用 `Name` 字符串作为身份**：重写 `Equals`/`GetHashCode` 按 `Name` 比较（去重靠它），子类在构造时设置 `Name`、`Priority`、`Category`、`TaskCategory` 位掩码、`Feasibility` 等。`TaskPriority` 取值 -1..4（`Enums.cs:8-46`），数字越大越优先；`TaskCategory` 是位掩码，由职业 `CreatureClass.AllowedTasks`（`CreatureClass.cs:11-47`）与 `CreatureStats.AllowedTasks`（`CreatureStats.cs:97, 105-108`）过滤"该生物会不会干"。

`TaskManager`（`TaskManagement/TaskManager.cs`）：

| 成员 | 锚点 | 行为与问题 |
|---|---|---|
| `AddTask` | 28-39 | 按 `Name` 去重（TODO 注释在第 34 行附近），并用 `Overworld` 默认优先级**覆盖**传入的 Priority；大量任务同 `Name` 时（如"挖这个体素"若名字不含坐标）会被误合并——各任务靠把坐标写进 `Name` 规避 |
| `CancelTask` | 49-61 | 从池中移除并通知当前执行者；不回收已分配的 `Act` 状态（由 `Cleanup` 负责） |
| `GetBestTask` | 63-99 | 遍历全部任务，按 `TaskCategory` 匹配 + `Feasibility` + `Priority` + 距离/代价打分选最优；线性扫描 O(任务数) |
| `OnVoxelChanged` | 101-107 | 任何体素变动都遍历**全部**任务调用其失效/重评钩子；大工地是明显热点，且对不可行任务返回失败由 `CreatureAI.UpdateFailedTasks` 处理 |
| `Update` | 109-136 | 主线程每帧调用；把任务集合切成 `workGroupSize=2048` 的滑动窗口分批评估（避免一帧全量）；参数 `creatures` 未被使用（死参数） |
| `AssignTasksGreedy` | 186-313 | 贪心分配：任务按优先级降序，为每个任务挑最便宜的空闲生物（代价 = 距离 + 技能/状态）；实际被 AI 直接调用或由 `Update` 触发 |
| `AssignTasks` / `CalculateOptimalAssignment` | 320-357 / 359-430 | 基于 `Tools/Math/HungarianAlgorithm.cs:55-130` 的匈牙利算法求全局最优匹配；**未找到外部调用者，属于死代码** `[归纳]` |
| 失败记录 | `FailureRecord.cs:8-29` | 任务失败次数/时间，供放弃判定 |

任务集合变体（`TaskManagement/`）：

- `SequentialTask`（11-101 行）：包装一串子任务，按序执行；`Name` 用 `Guid.NewGuid()`（第 20 行，旁有 `// OMG` 注释）——意味着每次构造都是新身份、无法去重，也不可存档重连 `[归纳]`。
- `CompoundTask`（11-96 行）：多个候选子任务，子任务各自可被选择；`ActWrapperTask`（8-54 行）把 `Act` 树包成 `Task`。
- 任务 ↔ 行为的桥：任务持有/生成 `Act`，`CreatureAI.AssignTask`（653-663 行）把任务的 `Act` 设为当前行为，`ChangeTask`（673-693 行）负责切换并调用旧行为的清理。

### 2.3 Act 协程行为树

`Act`（`TaskManagement/Act.cs:17-78`）是整棵行为树的节点：核心是 `IEnumerator<Status> Tick(DwarfGame, Creature)`——每次 `Tick` 调 `MoveNext()`，返回 `Status`（`Success`/`Fail`/`Running`/`Invalid` 等，`Enums.cs` 内），并把当前值暴露为 `Current`。优势是"写起来像同步代码的协程"：

```csharp
// 概念伪码（对应 TaskManagement/LeafActs/GoToVoxelAct.cs:46-94 的构造）
return new Repeat(
  new Sequence(
    new StopAct(),
    new PlanAct(...)        // 规划到目标体素
    new FollowPathAct(...)  // 沿路径移动
  ), 10, true);
```

组合子位于 `TaskManagement/ControlFlow/`：

| 组合子 | 锚点 | 语义 / 注意点 |
|---|---|---|
| `Select` | `Select.cs:41-61` | 依次尝试子行为，第一个 `Success` 即返回；全部失败则 Fail。用于"尝试 A，不行换 B" |
| `Sequence` | `Sequence.cs:54-88` | 依次执行，任一 Fail 即 Fail；成功继续 |
| `Parallel` | `Parallel.cs:73-115` | 同帧推进全部子行为；策略参数决定全成功/任一成功；子行为各自维护枚举器 |
| `Repeat` | `Repeat.cs:71-114` | 重复 N 次（`GoToVoxelAct` 外层 `Repeat(..., 10, true)`，用 10 次重试掩盖规划/移动失败） |
| `WhileLoop` | `WhileLoop.cs:74-116` | 按谓词循环 |
| `Condition` / `Domain` | `Condition.cs:12-107` | `Condition` 检查布尔谓词；`Domain` 检查"任务是否仍有效/归属自己"，若无效返回 Fail——**else 分支中 yield Fail 后没有 `break`**（第 103 行附近），可能继续落到下一行导致多帧空转 `[推断]`（需结合枚举器状态理解） |
| `Wrap` | `Wrap.cs:46-94` | 执行主体并在结束/失败时调用清理回调（如 `Wrap(Cleanup)` 见 `KillVoxelAct.cs:42-53`） |
| `Wait` | `Wait.cs:44-78` | 等待若干时间（Game/Real） |
| `Not` | `Not.cs` | 取反 |

`Blackboard`（`Blackboard.cs:9-53`）是字符串键 → `IActData`（`ActData<T>` 包装值）的字典，位置 `ActData.cs`。AI 行为之间共享中间值（目标实体、工具、路径）靠它，注意键无类型约束、拼写错误运行时才暴露。`CreatureAI.ActOnIdle`（460-469 行）与 `DwarfAI.ActOnIdle`（586-596 行）在无任务时挑空闲行为。

### 2.4 规划服务：Service / Subscriber / PlanService / AStarPlanner

**Service 架构**（`Tools/ServiceArchitecture/Service.cs:19-153`）：

- `Requests`：`ConcurrentQueue<TReq>`；`Subscribers`：订阅者列表；`NeedsServiceEvent`：`AutoResetEvent`；
- `ServiceThread`（99-116 行）：循环 `WaitOne` → 从 `Requests` 取请求 → 逐个 `Subscribers[i].ReceiveResponse(Response)`/`BroadcastResponse`（123-132 行）；
- `Update`（134-146 行）：主线程阶段**排队内全部请求**（`while (Requests.Count > 0)`）并 `Set()` 事件；**没有每帧请求数上限**，一次塞入大量寻路请求会阻塞主线程做入队/构造；
- `Restart`（61-82 行）/`Die`（84-91 行）：重建/停止线程；`AddRequest`（93-97 行）入队并置事件。

`Subscriber`（`Tools/ServiceArchitecture/Subscriber.cs:42-98`）：持有 `CurrentRequestID` 与响应 `ConcurrentQueue`；`SendRequest`（77-87 行）把请求交服务并记录 ID；`WaitFor`（`Tools/Datastructures/Datastructures.cs:127-147`）主线程上自旋/等待 **500ms 超时**，`iHandle==0` 等异常情况返回 `null`；**析构函数 `~Subscriber`（69-75 行）会从服务的 `Subscribers` 列表移除自己**——在 GC 终结线程上触碰共享列表，存在竞态 `[推断]`。`PlanSubscriber`（`Tools/Planning/PlanSubscriber.cs:45-57`）特化用于路径规划。

`PlanService`（`Tools/Planning/PlanService.cs`）：

| 成员 | 锚点 | 说明 |
|---|---|---|
| `AstarPlanRequest` | 42-57 | 字段：起点/终点 `VoxelHandle`、`VehicleType`、`Creature`、`MaxExpansions`、`Weights`、`Cancel`（`Func<bool>`）、目标区域等 |
| `AStarPlanResponse` | 62-68 | `Path`、`Result`（`PlanResultCode`：`Tools/Planning/AStarPlanner.cs:135-142`）、耗时等 |
| `PlanService` 构造/线程 | 73-109 | 线程数来自 `GameSettings.NumPathingThreads`（默认 2，`GameSettings.cs:262`）；继承 `Service<AstarPlanRequest, AStarPlanResponse>` |
| 请求处理 | 83-92 | 检查订阅者是否仍等待（`CurrentRequestID` 匹配）——过期请求直接丢弃，避免"已经不用了还在算" |
| 调用寻路 | 95-96 | `new AStarPlanner(...).FindPath(request, cancel: () => ...)`；cancel lambda 每 10 次扩展检查一次（`AStarPlanner.cs:255-261`），在请求过期/任务被取消时提前终止 |

`AStarPlanner`（`Tools/Planning/AStarPlanner.cs`，全文 729 行）核心：

- `MoveState`（体素、载具类型、轨道、前一轨道、标签……见 `MoveState` 定义）、`MoveAction` 结构体（目标体素/动作类型/代价）；
- `Path`（168-367 行）：每个请求都先构建一个 `OctTreeNode`（179-184 行，查询玩家对象），但本方法**根本没使用它**（无用分配）；`IsSessile`（194 行）、`IsPossible`（207 行）；开表/闭表/`cameFrom`/`gScore`/`fScore`（219-238 行）；主循环 252 行起；每 10 次扩展调 cancel（255-261 行）；目标测试（280-289 行）；`GetMoveActions`（296 行）取邻居动作；**相邻目标快捷路径**（299-315 行）：目标就在一步以内直接返回，绕开完整 A*；新 g 计算（328 行）与入队（343 行）；`f = g' + w * (h + (VehicleType==None ? 100 : 0))` 的加权 A*（启发式乘随机权重 `Weights` ∈ [1,3)）；超出 `MaxExpansions` 返回 `MaxExpansionsReached`（347-355 行）。
- 优先队列：`PriorityQueue` 无 decrease-key，允许重复入队，弹出时才检查是否已关闭（`closedSet`）——属"懒惰删除"；优先级 = f 值。
- `GetDistance`（713-720 行）：`|a-b|²·actionCost + actionCost`，即**平方距离**（非欧氏，且少一次开方），导致权重/启发式不可采纳（但代价是快）`[归纳]`。
- `InversePath`（371-566 行）与 `OpennessHeuristic`（568-652 行）为"从目标反向搜索/开阔度启发式"，`FindPath`（670-702 行）里 `use_inverse = false` 写死（675 行），逆向回退分支（693-701 行）基本死代码；`GetInverseMoveActions` 注释为非常慢。
- 另外 A* 线程读取 `ChunkManager`/实体/`CreatureMovement` 的数据，没有世界快照——与主线程修改并发。

`GoalRegion` 体系（`Tools/Planning/GoalRegion.cs:50-80` 等）：统一接口"给定体素是否满足目标 / 启发式距离"。子类：`VoxelGoalRegion`、`AdjacentVoxelGoalRegion2D`（`AdjacentVoxelGoalRegion2D.cs:50-90`，二维邻接即不要求精确站在体素内）、`SphereGoalRegion`（`SphereGoalRegion.cs:50-111`）、`EdgeGoalRegion`。`GoToEntityAct`（`GoToEntityAct.cs:46-252`）用 `SphereGoalRegion` 跟随移动目标。

### 2.5 PlanAct：规划行为的重试与回退

`PlanAct`（`TaskManagement/LeafActs/PlanAct.cs:43-315`）是"让子体素跑到目标体素"的叶子兼容器：内部构造 `PlanSubscriber`（携带目标 `GoalRegion`、起点、载具类型、`Weights`、`Cancel` 条件），调用 `PlanService`，等待响应；成功后把路径写入黑板（`FollowPathAct` 读）。

值得注意的细节与缺陷：

- `PlannerTimer = new Timer(9999.0f, false)`（第 48 行）——**9999 秒真实时间**超时，等于永不超时；
- `MaxExpansions = 10000`（49 行）；`MaxTimeouts = 4`（53 行）；
- `Weights` 只有一个元素（57 行），含义是"路径加权随机"本意每超时一次换一个权重，但数组长度 1；
- 超时/无路径处理（185 行、225 行、265-298 行）：`Weights[Timeouts]` 会随 `Timeouts` 增长而越界（除非 `MaxTimeouts` 被设为 1）；`Timeouts++` 在 298 行；所有实际调用点（如 `GoToVoxelAct.cs:46-94`、`GoToEntityAct`）都把 `MaxTimeouts` 设为 1，因而重试逻辑从未走到 `Weights[1]` `[归纳]`。默认值 4 与单元素 `Weights` 是矛盾配置，是**潜伏的 IndexOutOfRange**。
- 旧路径复核（265-287 行）：如果这次规划返回的路径中途某格已不可走，会触发失败；对"沿旧路径走"的尝试也写在此处。
- `ComputeGreedyFallback`（106-167 行）：当 A* 超出扩展上限/无解时的贪心直走回退：朝目标逐格下降距离；**第 153 行 `action.DestinationVoxel = currentVoxel`** 看起来把下一步目标覆写为当前格，疑似复制/修改遗留 bug `[推断]`；
- `PlanWithGreedyFallbackAct`（318-426 行）：包装 `PlanAct`，在规划失败时执行贪心回退；`GoToEntityAct` 在跟踪移动目标时用 `PlanWithGreedyFallbackAct`（MaxTimeouts=1），`GoToVoxelAct` 则把 `PlanWithGreedyFallbackAct` 注释掉、改用 `Repeat(...,10,true)` 重试（第 86 行附近）。

`FollowPathAct`（`TaskManagement/LeafActs/FollowPathAct.cs:10-606`）是执行路径的大块头：

- 读取黑板中的路径（`MoveAction` 列表）；
- 每步按 `CreatureMovement.MovementAdjustment` 与生物属性算速度：`CreatureMovementAdjust(0.75) * Dexterity * Movement.Speed(type) * SpeedAdjust`（公式见文件内 `CreatureMovementAdjust` 使用处 `[归纳]`），用 `Translate` 插值位移、`Jump` 处理跳跃；
- 处理电梯排队、矿车（minecart）、传送（消耗 `MagicalObject.CurrentCharges`）等特殊动作；
- 若路径被挡（门被锁/敌人/地形改动）则返回 Fail，由上层 `Repeat` 或 AI 重新规划。

### 2.6 三条端到端调用链

#### 链 A：玩家挖掘一个体素（Dig）

1. 玩家拖选 → `DigTool`（`Player/Tools/DigTool.cs:38-97`）：`OnVoxelsSelected` 遍历选中体素，上限 `MaxVoxelDesignations = 1024`（`GameSettings.cs:261`），调用 `DesignationSet.Add(voxel, DesignationType.Dig)`（`DesignationSet.cs` 中 `Add` 会 `Voxel.Invalidate()` 让高亮框重绘；`RemoveVoxelDesignation` 用 `TypeSet(d.Type, Type)` 位掩码判断而 `Add` 用 `d.Type == Type` 精确比较，语义不对称，`DesignationSet.cs` 相应方法内）。
2. 工具同时为每个被标记体素创建任务：`KillVoxelTask`（`TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs:10-117`）——`Name` 编码目标坐标，`Priority` 由 Overworld 默认、`Category`/`TaskCategory` 含挖掘类；通过 `CompoundTask`/`SequentialTask`（`BuildWallTool.cs:50-95` 对非空体素用 `SequentialTask` 的写法可参）送 `TaskManager.AddTask`（`TaskManager.cs:28-39`）。
3. `TaskManager.Update`（每帧，`WorldManager.cs:195`）与 `CreatureAI.Update`/`DwarfAI.Update` 驱动：矮人的 `DwarfAI.Update`（`DwarfAI.cs:335-549`）→ `PreEmptTasks`（361 行，4 秒定时器 `CreatureAI.cs:27` 内触发）→ 若空闲，`GetBestTask` 选任务（`CreatureAI.cs:227` 附近）→ `AssignTask`/`ChangeTask`（`CreatureAI.cs:653-663, 673-693`；`DwarfAI.cs:512-525` 也直接挑任务）→ 执行任务的 `Act`。
4. `KillVoxelTask` 的 `Act` 树（`KillVoxelAct.cs:42-53`）：

```
Select(
  Domain(CheckIsDigDesignation,
    Sequence(
      Condition(EquipCheck(Pick, AllowDefault)),   // 确保手里有镐或允许徒手
      GoToVoxelAct(Radius=2),                      // 走到目标旁边
      DigAct                                       // 开挖
    )),
  Wrap(Cleanup))
```

5. `GoToVoxelAct`（46-94 行）：`Repeat(Sequence(StopAct, PlanAct(…), FollowPathAct(…)), 10, true)`；`PlanAct` 经 `PlanSubscriber.SendRequest` → `PlanService` 的 2 条后台线程 → `AStarPlanner.FindPath`（加权 A*，每 10 次扩展检查 cancel）→ `AStarPlanResponse` 写回黑板 → `FollowPathAct` 逐格移动。
6. 到位后 `DigAct`（`TaskManagement/LeafActs/DigAct.cs:12-157`）：`PerformOnVoxel` 等 `TriggerFrame`（48-53 行）→ 每击 `VoxelHealth -= tool.Tool_AttackDamage + bonus`（55 行，bonus 取 `BaseDigSpeed`，`DigAct.cs:110` 附近）→ 健康 ≤0 时 `KillVoxel(voxel)`（132 行）→ 加经验 `max(health/4, 1)`（128 行）、`Wear_Dig` 磨损工具（130 行）、掉落物聚集（136 行）。
7. `KillVoxel`（`World/Voxels/VoxelHelpers/KillVoxel.cs:19-52`）：先 `OnVoxelDestroyed` 通知世界（`WorldManager.cs:366-387`：尸体/掉落/任务通知），按 `ReleasesResource`/概率生成 `ResourceEntity` 掉落物，最后 `Type = Empty`。
8. 体素变更 → §1.4 的 `OnTypeSet` → `InvalidateVoxel`/`InvalidateSlice` → `ChunkManager.InvalidateChunk`/`RebuildQueue` → 后台线程 `VoxelChunk.Rebuild` → 渲染更新；同时 `ChunkManager.Update` 排空 `ChangedVoxels` 调 `TaskManager.OnVoxelChanged`，使其他引用该体素的任务（如"旁边要修墙"）重新评估。

#### 链 B：采集掉落物并入库（GatherItem → Stash）

1. 掉落：`KillVoxel` 生成 `ResourceEntity`（`World/Economy/Resources/ResourceEntity.cs:11-72`，自带物理与 `LifeTimer = 3600` 秒过期）。
2. `GatherItemTask`（`TaskManagement/Tasks/GatherItemTask.cs:12-83`）由世界/AI 生成（`DwarfAI` 的 IdleTasks 含"拾取"类权重；`CreatureAI`/世界每帧通过 `GatherTool` 或 `WorldManager` 布置）；`GatherItemAct`（`TaskManagement/LeafActs/GatherItemAct.cs:60-97`）→ `GoToEntityAct` 跟踪移动目标（用 `PlanWithGreedyFallbackAct`）。
3. 拾取调用 `Inventory.Pickup`（`World/Economy/Resources/Inventory.cs:102-130`）：创建 `InventoryItem{Resource, MarkedForRestock=false, MarkedForUse=false}`（15-20 行）放入背包；同时将物品标记 `MarkedForRestock`（`RestockType`，22-27 行）——意思是"这是可被自动入库的"。
4. 入库是**另一个任务**：`DwarfAI.IdleTasks` 中的 "Restock" 空闲行为（权重来自 `GameSettings.cs:255` 附近）或 `CreatureExtensions.AssignRestockAllTasks`（`CreatureExtensions.cs:74-93`）为全部 `MarkedForRestock` 物品创建 `StockResourceTask`（`TaskManagement/Tasks/StockResourceTask.cs:11-61`）。
5. `StockResourceAct`（34-51 行）→ `SearchFreeStockpileAct`（`SearchFreeStockpileAct.cs:45-76`）找有空位的 `Stockpile`（领地/区域类型为 `ZoneType` 的 Stockpile）→ `GoToEntityAct`/`GoToVoxelAct` 走过去 → `PutResourceInZone`（`PutResourceInZoneAct.cs:26-78`）把物品塞进库存区；`StashAct`（`StashAct.cs:41-80`）/`StashResourcesAct`（31-98 行）封装批量入库。
6. `Stockpile.AddResource`（`World/Zones/Stockpile.cs:250-262`）更新库存并调用 `RecomputeCachedResourceState`（`WorldManager-Resources.cs:259-278`），重新汇总全世界的资源标签计数与"能否建造某体素"缓存（`CachedResourceTagCounts`/`CachedCanBuildVoxel`）。

#### 链 C：放置物体/建造区域（PlaceObject / BuildZone）

1. 玩家选物品：`PlaceObjectTool`（`Player/Crafting/Objects/PlaceObjectTool.cs:51-97`）在目标体素放一个 `PlacementDesignation`（`PlacementDesignation.cs:5-17`，记录"要放的物品类型"）并创建 `PlaceObjectTask`（`Player/Crafting/Objects/PlaceObjectTask.cs:10-110`）。
2. `PlaceObjectAct`（`PlaceObjectAct.cs:21-213`）：找可放置体素 → `GoToVoxelAct` → 检查资源（从库存取对应 `Resource`，`Inventory.RemoveAndCreate`，`Inventory.cs:149-157`）→ 在 `TriggerFrame` 放置实体 → 从库存扣除/清掉 `PlacementDesignation`。
3. 建造房间/区域：`BuildZoneTool`/`BuildZoneOrder`（`World/Zones/BuildZoneOrder.cs:11-170`）先检查 `MeetsBuildRequirements`（55-84 行，涉及 `ZoneType.CanBuildHere`、`ZoneType` JSON 需求 `ZoneType.cs:8-123`），生成 `BuildZoneTask`/`BuildZoneAct`；`CreateRoomAct`（`TaskManagement/LeafActs/PlaceRoomResourcesAct.cs`）把房间需要的家具/资源逐件交给 `PlaceObjectAct`/`StockResourceAct`；区域成立后 `Zone` 的 `OnCreated` 触发。
4. 挖/建体素型建筑：`BuildVoxelOrder`（`Player/Crafting/BuildVoxelOrder.cs`）逐格检查 `WorldManager.CanBuildVoxel`（`WorldManager-Resources.cs:276+`，读 `CachedCanBuildVoxel`）→ 生成 `BuildVoxelTask`（`TwigTask` 等变体）→ `BuildVoxelAct`（= `PlaceVoxelAct`，34-132 行）→ 消耗背包中的方块资源 → `VoxelHandle.Type = 目标类型`、`IsPlayerBuilt = true` → `OnTypeSet` 触发重建。

### 2.7 规划服务的并发与性能取舍

- 请求/响应与订阅者模型简单，但 `WaitFor` 是**主线程 500ms 超时等待**（`Datastructures.cs:127-147`）——如果被调用在 `Act.Tick()` 里，规划未在下一帧前回来就会卡住主线程这一帧；实际 `PlanAct` 用非阻塞轮询状态机（`PlanAct.cs:185-298` 的 `Status.Running` 分支）`[归纳]`。
- A* 的启发式是**平方距离 × 动作代价**，且乘 [1,3) 随机权重；不可采纳、路径不一定最短，但每次请求权重不同可让不同个体走出不同路线（唯一定位差异化的"拟真"来源）`[归纳]`。
- `MaxExpansions=10000` 上限与 2 条线程决定了大地图/多个体并发寻路时的吞吐：请求排队是 FIFO 并发队列，没有优先级；距离越远的活跃请求会占满线程。
- 所有路径规划器都读实时世界（门、水、岩浆、载具），无快照；A* 线程在检查"该格现在可走吗"时可能看到主线程改了一半的数据。自研建议：**寻路请求入队时带世界版本号/快照或至少对 chunk 加读锁，并在响应里做一次主线程校验**。

---
## 3. 个体 AI：组件、需求/情绪、职业与战斗状态机

### 3.1 生物 = 组件树上的根实体

矮人/怪物不是"一个 AI 类"，而是附着在 `Creature` 根实体（`World/Entities/Creatures/Creature.cs`）上的一组 `GameComponent`：`Physics`（`Components/Body.cs`）、`Health`、`CreatureStats`、`Inventory`、`Equipment`、`DwarfThoughts`、`AI`（`CreatureAI` 或 `DwarfAI`）、`Faction`（阵营）、`SelectionCircle` 等。组件更新由 `ComponentManager`（`Components/Systems/ComponentManager.cs:247-308`）与 `Body.cs:128-143` 的递归 `Update` 驱动；查询靠 `GetRoot().GetComponent<T>()` 或 `Entity.GetComponent<T>()`（C# 侧无 ECS 缓存，遍历子组件 `[归纳]`）。

`Dwarf`（`Entities/Dwarves/Dwarf.cs:17-63`）在构造时装配组件，设置 `Size=5`（40 行）、移动能力覆写（42-58 行）、随机金钱 0–150（60 行）并挂 `DwarfThoughts`（62 行）；`DwarfFactory`（`DwarfFactory.cs:48-62`）创建时加一条 +20 心情的想法 "I just arrived"。`Creature-Death.cs:12-43` 处理死亡：掉尸体、清任务、发通知。

### 3.2 DwarfAI 与 CreatureAI：两个 Update 的微妙分叉

- `CreatureAI.Update`（`Components/AI/CreatureAI.cs:312-447`）：非矮人每帧把 `Stats.Energy.CurrentValue = 100.0f`（322 行，非矮人永不疲劳）；`BehaviorTimer`（26 行，`Rand()*5+3` 秒的 Game 定时，由 `TimerMode.Game` 驱动——暂停时冻结）到点做种族转化（`BecomeWhenEvil/NotEvil`，0.01 概率）、`HandleReproduction`（269-289 行，0.0002 事件）等；空闲时 `GetBestTask`/`AssignTask`（371-373 行）；推进 `CurrentAct`（388-415 行）；溺水 `RandEvent(0.01f)`（432-440 行）。
- `DwarfAI.Update`（`Components/AI/DwarfAI.cs:335-549`）：**第 337 行 `//base.Update(...)` 被注释掉**——矮人因此不走 `CreatureAI.Update` 的种族转化/繁殖/BehaviorTimer，也**不会**被强制 100 能量。这是两个 AI 行为分叉的根因，读代码时必须先注意这一点。`DwarfAI` 自己重写了任务选择、情绪、罢工、经验等。
- 其它 AI：`PacingCreatureAI`（来回踱步）、`FairyAI`（仙人掌/仙女 NPC，自己还有一套重复的 Update）；`EnemySensor` 与 `CreatureAI` 的 `Sensor_OnEnemySensed`（`CreatureAI.cs` 内）处理敌意。

`CreatureAI` 关键机制：

| 方法 | 锚点 | 语义 |
|---|---|---|
| `GetEasiestTask` | 160-182 | 从自己待办 `Tasks` 中按难度/经验选最容易的 |
| `PreEmptTasks` | 185-236 | 定时（`_preEmptTimer = new Timer(4.0f, false)`，27 行，Game 模式）或事件触发，把低优先级/失效任务换掉，给饥饿/睡眠等紧急行为让路 |
| `UpdateFailedTasks` | 134-137 | `FailureRecord` 以 **`.Minutes` 分量**比较（`>= 1`）而非 `TotalMinutes`，分钟数归零时永远不触发 `[推断]` |
| `DeleteBadTasks` | 239-249 | 清理连续失败/不再可行的任务 |
| `ChangeAct` / `ChangeTask` / `AssignTask` / `RemoveTask` / `ReassignCurrentTask` | 291-297, 653-702 | 切换行为树并 `Cleanup` 旧行为 |
| `FightOrFlight` | 615-651 | 附近有敌人时：逃跑或攻击（依据血量、职业、勇气） |
| `OrderEnemyAttack` | 503-517 | 把杀敌任务下发给附近友军 |
| `CountFeasibleTasks` | 704-707 | 统计可行任务数做决策 |
| `Cleanup` | 715-726 | 清理黑板、释放占用 |
| `Chat` | 735-813 | 对话台词选择；**第 787 行三元表达式疑写反**（`$employee_task` 在"有任务/无任务"两分支互换），属文本 bug |

### 3.3 需求、情绪与想法（needs / mood）

**状态值** `Status`（`Components/AI/Status.cs:6-40`）：每个需求/情绪是 `Status{ CurrentValue, MaxValue, ... }`，判定方法：`IsDissatisfied()`（低于下阈值）、`IsSatisfied()`（高于上阈值或反之，具体取决于方向）。`CreatureStats-Status.cs:12-65` 把阈值定义为：

| 状态 | 满意阈值（上） | 不满阈值（下） | 说明 |
|---|---|---|---|
| Hunger（饥饿） | 95 | 15 | 数值越大越"饱"? 注意阈值：达到 95 触发"吃饱"、低于 15 触发"饿坏"`[归纳]`；`DwarfAI.cs:379-384` 在饿时强制 `MustPay=true` 之类逻辑 |
| Energy（精力） | 99 | 15 | 到 99 精神饱满，低于 15 需要睡 |
| Happiness（幸福） | 49 | 20 | 影响罢工/离职 |
| Health（健康） | 0.8 | 0.15 | 相对值 0–1 |
| Boredom（无聊） | 20 | 15 | 最大值 35（`Status` 阈值表） |

**心情来源** `DwarfThoughts`（`Components/AI/DwarfThoughts.cs:12-80`）：`Happiness = 50 + Σ(所有 thoughts 的 HappinessModifier)`，想法按 `Description` 去重（同描述只保留一个），`Thought`（`Thought.cs`）含描述、修正值、过期时间。`ThoughtBuff` 是临时想法（buff）。负面想法示例：同事死亡 -25（`WorldManager.cs:237-245` 的"mourn"事件）。

**每帧更新**（`DwarfAI.cs:395-404`）：

```csharp
Stats.Boredom.CurrentValue -= (float)(currentTask.BoredomIncrease * dt);
Stats.Energy.CurrentValue  += (float)(currentTask.EnergyDecrease * dt);
```

命名与符号约定**反直觉**：`BoredomIncrease` 为负表示"做该任务会让无聊下降"；`EnergyDecrease` 为负表示"耗能"（加到 Energy 上就是扣）。`GameSettings` 里的默认值：`Boredom_NormalTask`、`Boredom_Sleep`、`Boredom_ExcitingTask`、`EnergyDecrease_*`（`GameSettings.cs:228-259`），而在 `GameSettings.Load` 的 `AutoReset` 块（334-358 行）会把带 `AutoResetFloat` 特性的字段重置为特性给定值——实测特性值与字段初值不一致，例如 `Boredom_NormalTask` 字段 -0.1 而特性 0.1（229 行）、`Boredom_Sleep` 字段 0.1 而特性 -0.1（230 行）、`Boredom_ExcitingTask` 字段 -0.5 而特性 -0.1（231 行）、`IdleBehavior_Gamble` 字段 0.4 而特性 0.8（249 行）。**读档/重载设置后行为与首次运行不同**，是隐蔽的可复现性 bug `[归纳]`。

**罢工与离职**（`DwarfAI.cs:456-529`）：

```csharp
// DwarfAI.cs:466-467
UnhappinessTime += gameTime.ElapsedGameTime.TotalMinutes;
if (UnhappinessTime > GameSettings.Current.HoursUnhappyBeforeQuitting) // 4.0
```

`HoursUnhappyBeforeQuitting = 4.0f`（`GameSettings.cs:210`），但累加的是**分钟**（`TotalMinutes`），实际等于 **4 个游戏分钟**就离职；这是单位错配 bug（应累加 `TotalHours` 或阈值乘 60）。另外不满且未罢工时，每帧 15% 概率进入罢工（501-508 行注释直说 "dorfs go on strike almost immediately every time"）；一旦幸福恢复（`IsSatisfied`）就自动结束罢工且计时清零（458-462 行）。

**Boredom 排队**（`DwarfAI.cs:396-397`）：无聊时若当前没有"降低无聊的任务"（`BoredomIncrease < 0`），从 `IdleTasks` 里 `ChooseIdleTask(true)` 生成一个空闲任务，`IdleTasks`（44-301 行）是带权重的列表（闲逛、赌博、社交等，权重来自 `GameSettings.IdleBehavior_*`）。

**吃喝睡与工资**：`DwarfAI.Update` 368-393 行——受伤时 `GetHealed`、困了睡、饿时找食物（`SatisfyHungerTask`）/睡觉（`SatisfyTirednessTask`，注意 `SatisfyTirednessTask.cs:35` 代价函数里检查的是 Hunger 而非 Energy，属复制粘贴 bug `[归纳]`）、未付工资时 `GetMoneyAct`（`TaskManagement/CompoundActs/GetMoneyAct.cs`，去财务/公司取钱或抗议）。

### 3.4 属性、技能、职业与升级

- `CreatureStats`（`Components/AI/CreatureStats.cs:17-165`）：`Stats` 是一个 `StatAdjustment` 列表（17-59 行），属性值 = 基础 + 所有修正（装备、buff、职业），最终值由派生公式（62-73 行）得出；`AllowedTasks`（97 行）决定能领哪些任务类别，`IsTaskAllowed`（105-108 行）。
- `StatAdjustment`（`StatAdjustment.cs:10-104`）：含 Strength/Dexterity/Charisma/Constitution/Size/Intelligence 等；`operator +`（60 行）与 `operator -`（76 行）在逐项相加时把 `Charisma` 写进了 `Constitution` 的结果里（复制粘贴 bug），当前未见调用，但一旦启用即污染属性 `[归纳]`。
- 经验与等级：`DwarfAI.AddXP`（`DwarfAI.cs:551-573`）累计经验，达到职业等级阈值触发升级与加薪；`CreatureStats.LevelUp`（148-165 行）提高属性但**漏了 `Size`**（只加其它五维）`[归纳]`。
- 职业完全数据驱动：`DwarfCorpContent/World/Classes/Miner.json` 等，字段包括：`Actions`（逗号分隔的可执行任务字符串标记）、`Levels`（每级 `Pay` 10/15/20/30、`XP` 0/1000/10000/50000）、`BaseStats`、`ExtraWeapons`、`HealingPower`；`CreatureClass.cs:11-47` 读入；`Library/ClassLibrary` 静态加载。
- 雇佣/解雇与工资：`WorldManager-Employees.cs:23-123`：`Hire`/`HireImmediately`；`PayEmployees`（97-123 行）在 `Time.NewDay` 事件触发（`WorldManager-Loading.cs:222, 369`）从 `Company.Funds` 扣工资，钱不够则触发 `OnNotPaid`（`DwarfAI.cs:609-617` 记负面想法/可能离职）；`FireEmployee`（80-85 行）支付 `Pay × 4` 遣散费；87-95 行是超过管理上限后的监管/惩罚逻辑。`GetMoneyAct` 让没领到钱的矮人去拿钱，`OnPaid`（619-622 行）恢复。

### 3.5 装备与战斗状态机

- `Equipment`（`Components/AI/Equipment.cs:12-101`）：槽位（手/头/身等），`Equip`/`Unequip` 修改 `CreatureStats` 的 `StatAdjustment`；`Weapon`（`World/Combat/Weapon.cs:14-54`）含 `AttackMode`、`Tool_AttackDamage`、`Tool_Wear`、`Range` 等；工具本身是 `ResourceType` 派生（`Tool_*` 字段，`ResourceType.cs:48-133`）。
- 攻击：`World/Combat/Attack.cs`——`Perform`（161-224 行）在 `TriggerFrame` 结算；`DoDamage`（70-159 行）按 `DamageType`（11 种）分发，扣 `Health`、出血/护甲/闪避等；攻击模式 `Melee / Ranged / Area / Dogfight`（由 `Weapon.AttackMode` 决定）；`AttackAct` 是行为树叶子（靠近 → 等冷却 → `Perform`）。
- 敌人感知：`EnemySensor`（`Components/AI/Sensors/EnemySensor.cs:17-141`）：`SenseTime = 5s`（Game 时间）扫描一次；以 `Politics.Relationship` 判定敌意（< -0.5 为 Hateful）；视线射线检测（LOS）；`CombatModifier == 0` 的生物跳过；感知到后回调 `CreatureAI.Sensor_OnEnemySensed`，进而 `FightOrFlight` 或 `OrderEnemyAttack`。
- 战斗决策：`FightOrFlight`（`CreatureAI.cs:615-651`）根据健康、士气、装备选"打"或"逃"；打 → `KillEntityTask`/`KillEntityAct`（`TaskManagement/Tasks/KillEntityTask.cs`、`Act` 实现里追目标、`AttackAct` 连击）；逃 → `FleeEntityTask`/`FleeEntityAct`（`TaskManagement/Tasks/FleeEntityTask.cs`，**构造时 `Name = "Kill Entity: ..."`** 练习复制粘贴错误，会与真正杀敌任务撞名而相互覆盖/被 `TaskManager` 按名去重合并 `[归纳]`）。
- 健康与死亡：`Health`（`Components/AI/Health.cs:10-102`）：`HitPoints`，低于 0 死亡（D&D 式负数判定）；`DamageType` 与抗性/护甲修正；`IsDead`。
- 状态效果：`StatusEffects/StatBuff.cs`、`ThoughtBuff.cs`、`Disease.cs`（治疗方式 `HealType`：Time/Food/Sleep）、`CreatureStats-Buffs.cs:14-47`、`CreatureStats-Disease.cs`、`StatusEffect.cs`；疾病/增益通过周期事件修改 `Stats` 并在过期时移除。

### 3.6 个体 AI 对自研的迁移要点

**该抄的**：

1. **需求驱动的任务抢占**：`PreEmptTasks`（4 秒定时）把"生存/情绪"行为插到常规工作之前，是人类殖民地模拟（RimWorld/Dwarf Fortress 系）的核心节拍器；WorldBox-like 可简化为"每秒检查一次 urgent needs 排序"。
2. **想法列表式心情系统**：`Happiness = 50 + Σ Thought.HappinessModifier`，按描述去重、带过期；实现简单、可扩展、易调试（比连续情绪曲线更可解释）。
3. **数据驱动职业**：JSON 配 `Actions` 标志 + 等级表（Pay/XP）；新职业不改代码。
4. **能力表驱动寻路**：`CreatureMovement.Actions` 的 `MoveType → ActionStats(Cost, Speed, Allowed)` 是"同一套 A* 适配步行/游泳/飞行/攀爬/破坏门"的干净抽象。
5. **组件化生物**：Health/Equipment/Thoughts/AI 可独立替换。

**不该照抄的**：

1. 别让 `DwarfAI.Update` 与 `CreatureAI.Update` 互相复制而分叉（注释掉 `base.Update` 是最坏示范）；用组合的"需求模块 + 工作模块 + 战斗模块"并明确调用顺序。
2. 单位和符号约定要统一：`HoursUnhappyBeforeQuitting` 对比 `TotalMinutes`、`BoredomIncrease` 为负、`EnergyDecrease` 为负，这些是文档/命名层面的坑；新系统里时间统一用 tick/秒，差值字段统一"越大越多"。
3. 别用 `Name` 字符串做任务身份与去重（`Task` 的 `Equals`/`GetHashCode`、`GUID` 名字、`"Kill Entity"` 撞名）；任务身份应该用稳定的 `(类型, 目标实体/体素)` 结构化键。
4. 配置默认值与特性/重置值必须单一来源（`GameSettings` 的 `AutoResetFloat` 不一致）；别让"读档后行为变了"。
5. `CreatureStats` 的 `operator +` 这类手写逐字段运算极易错位——属性表用数组/字典，避免逐字段复制粘贴。

---

## 4. 寻路子系统：A*、能力表与线程预算

### 4.1 `CreatureMovement`：以动作表驱动的 3×3×3 邻域

`CreatureMovement`（`World/CreatureMovement.cs`）为每种移动类型维护 `Dictionary<MoveType, ActionStats> Actions`，默认表：

| MoveType | Cost | Speed | 默认允许 | 备注 |
|---|---|---|---|---|
| Teleport | 1 | 1 | 关 | 传送门/法术，`FollowPathAct` 中消耗 `MagicalObject.CurrentCharges` |
| EnterVehicle / ExitVehicle | — | — | 关 | 载具上下 |
| RideElevator | 0.1 | 1 | 关 | 电梯 |
| RideVehicle | 0.1 | 10 | 关 | 矿车等 |
| Climb | 1 | 0.5 | 开 | 攀爬 |
| Dig | 50000 | 1 | 关 | **挖掘可通行在 `GetNeighborhood` 中被注释掉**（`CreatureMovement.cs:797-880`），仅保留动作定义 |
| Walk | 1 | 1 | 开 | |
| Swim | 2 | 0.5 | 开 | 液位 ≥ `inWaterThreshold` 时 |
| Jump / HighJump | 1 | 1 | 开 | 一格/两格跳跃 |
| Fly | 1 | 1 | 关 | 飞行生物默认不开 |
| Fall | 30 | 1 | 开 | 下落，代价高以回避坠落 |
| DestroyObject | 90 | 1 | 开 | 打碎障碍物 |
| ClimbWalls | 30 | 0.5 | 关 | 爬墙 |

`Dwarf` 覆写（`Dwarf.cs:42-58`）关闭/开启若干项（矮人可爬梯、不可飞等）。`GetNeighborhood`（343-345 行附近，另见 `HasNeighbors`）枚举 3×3×3 邻域并检查目标格：空气/液体/固体、液体是否是熔岩、门是否 `Hateful`（敌对则允许破坏进入）、是否有家具阻挡等；`AStarPlanner.GetMoveActions`（296 行）把每个可行邻居包装成 `MoveAction{ DestinationVoxel, MoveType, Cost }`，代价 = `ActionStats.Cost`（步速用于 `FollowPathAct` 移动速度）。

`FollowPathAct` 的移动速度公式（`FollowPathAct.cs` 中）：

```
speed = CreatureMovementAdjust(0.75) * Stats.Dexterity * Movement.Speed(MoveType) * SpeedAdjust
```

再按 `DwarfTime.DeltaTime` 做 `Translate`/`Jump` 的线性插值；路径终点偏差时用体素中心做最后吸附 `[归纳]`。

### 4.2 A* 的复杂度与参数

- 搜索空间：3D 体素世界，每个节点最多 26 邻（3×3×3）+ 特殊动作；`AStarPlanner` 以 `MoveState` 为键，使用哈希集合做 open/closed（`cameFrom`/`gScore`/`fScore` 字典，219-238 行）。
- `GetDistance`（713-720 行）= `|dx|,|dy|,|dz|` 的平方和 × actionCost + actionCost；**非欧氏**，无 `sqrt`，是牺牲最优性的激进写法；再乘 `Weights` ∈ [1, 3) 的随机加权。
- `MaxExpansions = 10000`（`PlanAct` 默认；`AStarPlanner` 参数传入），cancel 回调每 10 次扩展检查一次（255-261 行）；超限返回 `MaxExpansionsReached`。
- 相邻目标快捷返回（299-315 行）：目标在一步以内时直接构造单步路径，跳过主循环，是高频场景（采集相邻格）的重要优化。
- 优先队列为标准二叉堆（`Tools/Datastructures/` 中 `PriorityQueue`），懒删除且不做 decrease-key：性能可接受、常数小，但同一节点可能多次入堆。
- `PlanService` 线程数 = `NumPathingThreads = 2`（`GameSettings.cs:262`），不那么"吃 CPU"，但意味着并发个体 > 2 时路径请求会排队；`Service.Update` 无每帧入队上限。

### 4.3 寻路与移动中的已知陷阱

1. **无世界快照/版本**：A* 后台线程直接读 `ChunkManager`、实体、门、液体；主线程可在搜索期间挖掉体素、关门、改动载具。结果可能包含已失效格（`FollowPathAct` 需重新校验）或读到半更新数据。
2. **`OctTreeNode` 无用构建**：每个请求都构建一次玩家对象八叉树（`AStarPlanner.cs:179-184`），随后 `IsSessile` 等逻辑似乎不依赖它（`[推断]` 是早期"玩家建筑不可破坏"逻辑的残留）；大世界请求多时是纯浪费。
3. **反搜与认知启发式是死代码**：`use_inverse = false`（675 行）写死，`InversePath`/`OpennessHeuristic` 永不执行，但代码仍在编译产物里，维护者容易误以为有该能力。
4. **`PlanAct` 重试机制名存实亡**：单元素 `Weights` + `MaxTimeouts` 全调用点设 1 + `PlannerTimer 9999s`（48、53、57 行），同时默认值 4 会索引越界——自研不要照抄这个"半成品".
5. **同步等待风险**：`Subscriber.WaitFor` 有 500ms 阻塞超时（`Datastructures.cs:127-147`）；`PlanAct` 放在 `Act.Tick` 中若改为阻塞调用就会卡帧。
6. **移动速度与寻路代价脱节**：A* 代价表（Walk=1, Swim=2…）与实际 `FollowPathAct` 的速度公式（Dexterity × Speed）使用同一 `ActionStats` 的两个维度，但寻路不感知个体 Dexterity/装备/地形速度修正，导致"代价近似的路"对不同个体实际耗时不同 `[归纳]`。

### 4.4 自研方案建议（WorldBox-like 规模）

- 2.5D（WorldBox 式分层方格）根本不需要 3D A*：用"地表高度图 + 2D 网格"即可，A* 状态是 `(x, y)` 列，移动代价按"高差、液体、道路、门"加权；只有矿洞/建筑内部才用 3D 子图。DwarfCorp 的 `CreatureMovement.Actions` 表仍可直接移植为 2D 版的 `TerrainCost` 函数。
- 线程模型：主线程每帧从**请求队列**取至多 K 个（如 4 个）寻路请求，用"时间片 A*"（每帧对每个活跃搜索推进 N 次扩展，参考 DwarfCorp 的 `MaxExpansions` 与 cancel 检查，但加每帧预算），这样避免"请求洪峰卡住后台线程"和"响应延迟不可控"。或者用 Job System 并行化多个独立搜索。
- 必做：请求携带 `worldVersion`（每次体素/门/液体变动递增的全局或分块版本号），响应在主线程校验版本，过期则丢弃或局部重算；对路径做直线平滑（string-pulling）以减少格子数。
- 建议保留的 DwarfCorp 思路：一步以内快捷返回、懒删除二叉堆、随机权重打破路径单一化、每 10 次扩展的 cancel 检查、`GoalRegion` 抽象（用"到达区域"而非"精确格"）。

---
## 5. 液体、温度、房间与经济：被"省略"的模拟层

### 5.1 液体系统（补充 §1.6 未覆盖的部件）

- 数据：液体类型 2 位 + 等级 6 位存于 `VoxelData.Liquid`（`VoxelConstants.cs:62-65`）；`LiquidType`（`LiquidType.cs:42-48`）定义水/熔岩；`WaterManager` 的 6×4 邻域遍历顺序与 `RollArray` 随机表保证对称性。
- 渲染：`LiquidPrimitive` 只对 `LiquidPresent>0` 的层建几何，表面按邻域平均液位平滑并叠"泡沫"，低于 `LiquidLevel/8` 的顶点钳制到 0.25–1（`Graphics/Primitives/LiquidPrimitive.cs:468-537`）。
- 事件：液体流动导致液位改变时，通过 `Splasher`（`World/Water/Splasher.cs:50-79`）在主线程产生飞溅粒子与音效（`WorldManager.Update` 第 319 行）；大规模流动时 `CreateSplash` 25% 跳过（`WaterManager.cs:89-127`）。
- **与其它子系统的交互**：水+熔岩→`Stone`（`WaterManager.cs:78-87`）；熔岩烧草（226-229 行）；`Flammable` 遇水降温；`Swim` 能力由液位判定；`inWaterThreshold=5` 用于溺水/呼吸（`CreatureAI.cs:432-440`、`DwarfAI.cs:532-542` 的溺水 `RandEvent(0.01f)`）。
- 缺陷回顾：`WaterManager.UpdateWater` 每轮对**所有 chunk** `RebuildLiquids`（142-152 行）并按需重建液体网格，`AutoScaleThread` 节拍 0.1–2.0 秒——大规模水体（海洋）下每次更新都要扫全图；没有"活跃液体区域集合"的优化。
- 存档：读档时 `ChunkFile.ToChunk` 把 `LiquidPresent` 重新按液位求和（见 §1.8），与运行时定义不一致，只靠"都只判断 >0"侥幸。

### 5.2 温度与火灾：没有逐体素温度场

明确结论：**DwarfCorp 没有逐体素温度模拟**。温度只存在于两个尺度：

1. **宏观气候**：`OverworldField.Temperature`（`World/Overworld/...`，按生物群系生成的 byte 归一化值）+ `Weather`（`World/Weather/Weather.cs:82-90`）：温度阈值决定降雪还是降雨；`Cloud.cs:220-244` 下雨时给地表加 `rainFallAmount = 1` 的水、下雪时把草地变雪；`World/Weather/Weather.cs` 的天气由 `WorldManager.Update`（323 行）驱动；默认 `GameSettings.DisableWeather = true`（`GameSettings.cs:220`）。
2. **局部燃烧值**：`Components/Physics/Flammable.cs` 给单个组件维护 `Heat` 与 `Flashpoint`（默认 100，39-45 行）：每帧 `Heat *= 0.999` 衰减（`Update` 163-192 行）；靠近熔岩加 `Heat += 100`（`CheckLavaTimer`/`CheckSurroundings` 67-132 行）；遇水 `Heat /= 4`；`Heat` 超过 `Flashpoint` 时有 10% 概率把该格变成 `Fire` 实体并 `KillVoxel`（`CheckSurroundings` 内的燃烧逻辑），并给附近易燃物加 `+100` 热以传播火势。

所以"温度"在 DwarfCorp 中是**规则化的点火/融化**，而不是扩散场；自研若需要温度（WorldBox 有熔岩/冰/温度带），应把温度做成稀疏的"热点列表"或分块低频更新，而非每格一个 float 每帧扩散。

### 5.3 区域/房间分类：Zone 与 ZoneType

`Zone`（`World/Zones/Zone.cs:12-264`）是玩家划定的体素集合（`List<VoxelHandle>` 或边界框），维护名称、类别、库存、归属、`IsValid` 等；`ZoneType`（`World/Zones/ZoneType.cs:8-123`）是 JSON 定义的类型（Stockpile、Graveyard、AnimalPen、BalloonPort 等），包含：

- `Name`、`Description`、`AllowedResources`/`Stockpile` 标志、`Levels`（房间等级/需求）、`VoxelCounts` 或体积要求、`CanBuildHere` 判定（是否允许建在某处，如不能压在矿脉/水面上）、`IsBuildZoneOrder` 对应的建造订单表示。

`Zone` 的主要方法的调用路径：玩家用 `BuildZoneTool` 划区 → `BuildZoneOrder`（`World/Zones/BuildZoneOrder.cs:11-170`）：`MeetsBuildRequirements`（55-84 行）检查地面材质/空间/资源；`Build`（循环 `CreateRoomAct` / 放资源 / 建方块）→ 完成后 `Zone` 加入 `World.Zones`，期间显示为"工地"。`BuildZoneAct`（`Player/Crafting/BuildZoneAct.cs`）是其在 Act 层对应；`BuildZoneTask` 是任务层对应。

`Stockpile`（`World/Zones/Stockpile.cs:18-337`）是经济核心：

| 成员 | 锚点 | 行为 |
|---|---|---|
| `IsAllowed(Resource)` | 63-80 | 白名单/黑名单过滤；**第 75 行存在逻辑顺序问题**：黑名单非空时白名单会被绕过（应同时满足白名单），导致被禁止的资源仍可入库 `[归纳]` |
| `HandleBoxes` | 108-147 | 更新物品堆叠的放置/缓存 |
| `SpiralVoxels` | 191-248 | 从库存中心螺旋枚举可放置体素，给物品找空位 |
| `AddResource` | 250-262 | 添加资源后调用 `RecomputeCachedResourceState`（全世界缓存重算，每个库存点每加一个物品都触发，O(库存 × 体素数) 级别 `[归纳]`） |
| 容量 | 28, 292 | `ResourcesPerVoxel = 32`（28 行）；`RecalculateMaxResources` 用 `Voxels.Count * ResourcesPerVoxel` 算总容量（292 行） |
| `Update` | 315-336 | 周期性整理/补充 |

其它 Zone 子类：`Graveyard`（埋尸）、`AnimalPen`（关动物）、`BalloonPort`（飞艇站），它们继承 `Zone` 并覆写类别行为；`WorldManager-Zones.cs` 提供 `EnumerateZones`、`HasFreeStockpile`（217-225 行）、`IsActiveBuildZoneOrder`（227 行）。

### 5.4 库存、资源与公司财务

**个体库存** `Inventory`（`World/Economy/Resources/Inventory.cs:13-300`）：

| 成员/类型 | 锚点 | 语义 |
|---|---|---|
| `InventoryItem` | 15-20 | `{ Resource, MarkedForRestock, MarkedForUse }`；`Resource` 是堆叠（`ResourceSet`） |
| `RestockType` | 22-27 | 自动入库策略标记 |
| `Pickup` | 102-130 | 把世界中的 `ResourceEntity`/金钱拾入背包；标记 `MarkedForRestock` |
| `RemoveAndCreate` | 149-157 | 取出部分资源并在原地生成 `ResourceEntity`（放置/投掷用） |
| `DropAll` | 182-202 | 死亡/逃跑时掉落全部 |
| `HasResource` / `EnumerateResources` / `AddResource` | 290-298 等 | 查询与添加；`AddResource` 合并同类堆叠 |

**资源模型**：

- `ResourceType`（`World/Economy/Resources/ResourceType.cs:48-133`）：JSON 定义（`DwarfCorpContent/World/Resources/*.json`），字段含 `Name`、`Tags`（可被 `CachedResourceTagCounts` 统计标签计数，用于建造判定）、`FoodContent`、`MoneyValue`、`Tool_AttackDamage/Tool_Wear/Tool_*`、`Equipment_*`（护甲/槽位/属性修正）、`Placement_*`（放置体素/实体类型）、`Craft_*`（配方：输入/输出/时间/工位）、`IsTransition` 等。
- `Resource`（`Resource.cs:12-119`）：运行时堆叠实体 `{ _TypeName, Count, ReservedFor, MetaData }`；`MetaData` 是 `Blackboard`，允许覆盖类型默认值（通过反射/字典），例如工具已磨损程度、食物新鲜度；`ReservedFor` 表示已被某矮人/某任务预占（防抢）。
- `ResourceSet`（`ResourceSet.cs:13-134`）：`ResourceType → count` 的多重集合，用于配方需求与库存统计。
- 世界物件：`ResourceEntity`（`ResourceEntity.cs:11-72`）——带物理（掉落）、模型、`LifeTimer = 3600` 秒过期销毁（避免掉落物无限堆积）；`CoinPile`（金币堆，可被拾取为 `DwarfBux`）。
- 金钱：`Money.cs:8-15` 的 `DwarfBux` 是 `decimal` 包装（避免浮点误差）；`Company.Funds`（`Company.cs:3-21`）；`Faction`（`Faction.cs:13-27, 104-120`）持有阵营经济/关系；`FactionSet`（`FactionSet.cs:34-50`）管理所有阵营；`Politics.Relationship`（`Politics.cs:36-46`）给出 -1..1 的关系值，敌对阈值 < -0.5、冷淡 < 0.5、其余友好。
- 工资周期：`Time.NewDay` 事件 → `PayEmployees`（`WorldManager-Loading.cs:222, 369` 订阅、`WorldManager-Employees.cs:97-123` 实现）；`Applicant` 是劳工市场（`World/Economy/Applicant.cs`）；`CollectMoney`（`World/Economy/Payroll/CollectMoney.cs`）配合 `GetMoneyAct` 处理现金提取。
- 缓存重算（`WorldManager-Resources.cs`）：`RecomputeCachedVoxelstate`（236-243 行）、`HasResourcesCached`（245-257 行）、`RecomputeCachedResourceState`（259-278 行）遍历所有库存/资源生成 `PersistentWorldData`（9-13 行）里的 `CachedResourceTagCounts` 与 `CachedCanBuildVoxel`；任意入库都触发全量重算，是建造成立的性能瓶颈——自研应做"增量维护 + 脏标记"。

### 5.5 对自研 WorldBox-like 的迁移建议（经济与区域）

- WorldBox 本身几乎没有"库存"，但若要加"王国经济"层：建议用**聚合资源账本**（王国级 `Dictionary<Tag, int>` 而非逐物品实体），配合"关键地点（仓库/矿点）"的容量上限；避免 DwarfCorp 的"每加一个资源全量重算缓存"。
- 区域分类用"数据定义 + 空间查询"：`ZoneType` 的 JSON（需求、允许资源、等级）可直接借鉴；检查房间成立用**体素采样 + 边界框**，不要每格做对象。
- 温度若要做：用稀疏"热源列表 + 分块温度（低频、只更新有热源的块）"；火作为实体+燃料+点燃概率的简单规则（DwarfCorp 的 `Flammable` 思路）对 WorldBox 尺度更合适。

---

## 6. 关键数据结构与常数速查表

### 6.1 结构字段总表

| 类型 | 字段（类型） | 文件:行 | 语义/布局 |
|---|---|---|---|
| `VoxelData` | `Types/Grass/Decal/Liquid/RampsSunlightExploredPlayerBuilt`：`byte[4096]`；`LiquidPresent/VoxelsPresentInSlice`：`int[16]`；`SliceCache`：`RawPrimitive[16]` | `World/Voxels/VoxelData.cs:12-41` | 每 chunk 约 20.3KB；Y 层为切片粒度 |
| `VoxelHandle` | `Coordinate`(点), `_cache_Chunk`(VoxelChunk), `_cache_Index`(int), `_cache_Local_Y`(int) | `World/Voxels/VoxelHandle.cs:11-24` | 值类型；`OnDeserialized` 重建缓存（114-118） |
| `VoxelChunk` | `Data`, `Primitive`, `PrimitiveMutex`, `MoteRecords[16]`, `Liquids`, `DynamicLights`, `Components`, `RootEntities`, `Visible` | `World/Voxels/VoxelChunk.cs:11-28` | 每 chunk 的渲染+组件容器 |
| `VoxelType` | 可见性/实心/可挖/`ReleasesResource`/`Template`/纹理等 | `World/Voxels/VoxelType.cs:15-78` | JSON 加载 |
| `Task` | `Name`(身份), `Priority`, `Category`/`TaskCategory`(位掩码), `Feasibility`, `BoredomIncrease`, `EnergyDecrease` | `TaskManagement/Task.cs:9-57` | 用 Name 做 Equals/GetHashCode |
| `TaskManager` | `Tasks`, `RebuildQueue`-like 结构, `workGroupSize=2048` | `TaskManagement/TaskManager.cs:13-136` | 全局单例，主线程 Update |
| `MoveState` | `Voxel`(VoxelHandle), `VehicleType`, `Rail`, `PrevRail`, `Tag` | `Tools/Planning/AStarPlanner.cs`（`MoveState` 定义） | A* 节点键 |
| `MoveAction` | `DestinationVoxel`, `MoveType`, `Cost` 等 | `Tools/Planning/AStarPlanner.cs` | 路径步 |
| `AstarPlanRequest` | 起点/终点、`VehicleType`、`MaxExpansions`、`Weights`、`Cancel`、`GoalRegion` | `Tools/Planning/PlanService.cs:42-57` | 跨线程请求 |
| `AStarPlanResponse` | `Path`, `Result`, 统计 | `Tools/Planning/PlanService.cs:62-68` | 跨线程响应 |
| `CreatureStats` | `StatAdjustments`(列表), `Level/XP`, `AllowedTasks`, `Class`, 派生的 Strength/Dexterity/... | `Components/AI/CreatureStats.cs:17-165` | 属性栈 |
| `Status` | `CurrentValue`, `MaxValue`, 阈值 | `Components/AI/Status.cs:6-40` | 需求/情绪 |
| `Inventory` | `InventoryItem` 列表（`Resource`(堆叠), `MarkedForRestock`, `MarkedForUse`） | `World/Economy/Resources/Inventory.cs:13-130` | 物品与预占标记 |
| `Resource` | `_TypeName`, `Count`, `ReservedFor`, `MetaData`(Blackboard) | `World/Economy/Resources/Resource.cs:12-119` | 运行时堆叠 |
| `ResourceType` | `Name`, `Tags`, `FoodContent`, `MoneyValue`, `Tool_*`, `Equipment_*`, `Placement_*`, `Craft_*` | `World/Economy/Resources/ResourceType.cs:48-133` | JSON 定义 |
| `Zone` / `ZoneType` | `Voxels`集合/名称/类别/库存；`Name`, `Levels`, `CanBuildHere`, 允许资源 | `World/Zones/Zone.cs:12-264`、`ZoneType.cs:8-123` | 玩家区域 |
| `Stockpile` | 允许列表、容量（32/体素）、`SpiralVoxels`、`AddResource` | `World/Zones/Stockpile.cs:18-337` | 仓库 |

### 6.2 关键常数与参数表

| 常数 / 参数 | 值 | 位置 | 用途 |
|---|---|---|---|
| `ChunkSizeX/Y/Z` | 16 | `VoxelConstants.cs:10-17` | 体素分块 |
| `MaximumVoxelTypes` | 256 | `VoxelConstants.cs:28` | 类型 ID 宽度 |
| `maxWaterLevel` / `inWaterThreshold` / `EvaporationLevel` | 8 / 5 / 1 | `WaterManager.cs:18-24` | 液位模型 |
| `TimeBudget` / `Frequency` | 0.05s / 0.2s（min 0.1、max 2.0、步进 0.3） | `AutoScaleThread.cs:14-19` | 水/草线程自适应节拍 |
| `MaxLiveChunks` | 10 | `GameSettings.cs:216` | GPU 资源 LRU 上限（实际因 `Visible` bug 失效） |
| `NumPathingThreads` | 2 | `GameSettings.cs:262` | `PlanService` 线程数 |
| `MaxVoxelDesignations` | 1024 | `GameSettings.cs:261` | 一次选择最多标记体素数 |
| `MaxExpansions` / `MaxTimeouts` / `PlannerTimer` | 10000 / 4（调用点均 1）/ 9999s Real | `PlanAct.cs:48-57` | A* 上限与重试（重试基本死） |
| `workGroupSize` | 2048 | `TaskManager.cs:109-136` | 任务评估滑窗 |
| `HoursUnhappyBeforeQuitting` | 4.0 | `GameSettings.cs:210` | 离职阈值（与 `TotalMinutes` 错配，见 §3.3） |
| `BehaviorTimer` / `_preEmptTimer` | 3–8s 随机 / 4.0s，Game 模式 | `CreatureAI.cs:26-27` | 行为重评估周期 |
| `SenseTime` | 5s Game | `EnemySensor.cs` | 敌人感知周期 |
| `LifeTimer` | 3600s | `ResourceEntity.cs:20` 附近 | 掉落物过期 |
| `CapacityPerVoxel` | 32 | `Stockpile.cs:292` | 仓库容量 |
| `Flashpoint` 默认 / `Heat` 衰减 | 100 / ×0.999 每帧 | `Flammable.cs:39-45, 163-192` | 燃烧 |
| 状态阈值 | Hunger 95/15、Energy 99/15、Happiness 49/20、Health 0.8/0.15、Boredom 20/15(35) | `CreatureStats-Status.cs:12-65` | 需求判定 |
| `EvaporationLevel` 蒸发率 | 1%（每 tick） | `WaterManager.cs:176-184` | 液体蒸发 |
| 水/熔岩横向扩散率 | 0.5 / 0.1–0.2 | `WaterManager.cs:129-140` | `amountToMove=(int)(level*rate)` |
| 敌人敌对关系阈值 | < -0.5 敌对；< 0.5 冷淡；否则友好 | `Politics.cs:36-46` | 外交 |

---
## 7. 迁移蓝图：自研 WorldBox-like 的"3D 体素 + 规划 AI"分层设计

目标读者是自研团队。下面按"能直接施工"的粒度给出分层、接口与伪代码，全部从 DwarfCorp 的真实实现中抽取，同时显式避开其坑。

### 7.1 分层职责与线程归属

```
┌─────────────────────────────────────────────────────────────┐
│ 逻辑世界 World（主线程 / 固定 10–20 Hz tick）                 │
│  ├ ChunkStore：16³ chunk，SoA byte[]，版本号                  │
│  ├ LiquidSystem：离散液位 CA，每 tick 预算 N 个活跃块           │
│  ├ TaskBoard：任务池 + 优先级/类别/可行性                       │
│  ├ JobScheduler：生物→任务分配（贪心，预留升级到匹配算法）        │
│  └ SimEvents：体素变更事件、实体事件                           │
├─────────────────────────────────────────────────────────────┤
│ 寻路服务 PathService（后台 1–4 线程，可选）                    │
│  ├ 请求队列（带上限、priority、worldVersion、cancel）           │
│  ├ A*（时间片/扩展数上限，读快照或加读锁）                       │
│  └ 响应队列（主线程每帧消费 ≤ K 条，校验版本）                   │
├─────────────────────────────────────────────────────────────┤
│ 渲染 / 表现层（主线程，只读"渲染可见性快照"）                    │
│  ├ 网格重建队列：后台生成 CPU 顶点/索引，主线程上传 GPU           │
│  ├ Slice 缓存：按 (chunk, y) 缓存，失效位图                     │
│  └ 液体/粒子/顶点光照（仅对脏区域重算）                          │
└─────────────────────────────────────────────────────────────┘
```

与 DwarfCorp 的关键差异：(1) 逻辑与渲染完全分离、后台不碰 `GraphicsDevice`；(2) 所有跨线程请求/响应带世界版本号；(3) 不做"每帧阻塞等待"的 `WaitFor`。

### 7.2 数据层伪代码

```csharp
// 16^3 chunk, 5 字节/体素 + 逐层计数
public sealed class Chunk {
    public const int S = 16, N = S*S*S;
    public byte[] Types = new byte[N];          // 0 empty, 1..254 材质
    public byte[] Grass = new byte[N];          // hi4: type, lo4: decay
    public byte[] Decal  = new byte[N];         // lo5: type
    public byte[] Liquid = new byte[N];         // hi2: type, lo6: level 0..8
    public byte[] Flags  = new byte[N];         // lo5: ramp, b5 sun, b6 explored, b7 playerBuilt
    public int[] LiquidCount = new int[S];      // per-Y 层非空液体格数
    public int[] NonEmptyCount = new int[S];
    public uint Version;                        // 每次变更 ++（供寻路校验/事件合并）
    public MeshBuffer[] SliceCache = new MeshBuffer[S]; // CPU 侧顶点/索引
    public bool[] SliceDirty = new bool[S];
}

// 坐标换算（务必用 FloorDiv，不要手写移位）
static int FloorDiv(int a, int b) => (a >= 0) ? a / b : ((a - b + 1) / b);
static (int chunk, int local) Split(int v) { var c = FloorDiv(v, 16); return (c, v - c*16); }
```

### 7.3 体素变更与脏传播（单入口）

```csharp
void SetVoxel(VoxelPos p, VoxelEdit edit) {
    var (ch, ly, lz, lx) = Split(p);
    var c = chunks.GetOrLoad(ch);
    // 1. 应用变更（标志位/材质/液体）
    // 2. 维护 NonEmptyCount[slice] / LiquidCount[slice]
    // 3. 标脏：本层 slice 及上邻层（消隐/光照）；液体再加邻列
    c.Version++;
    MarkDirty(ch, ly); MarkDirty(ch, ly + 1);
    // 4. 逻辑事件（主线程决定是否“延迟到帧末合并”）
    events.Enqueue(new VoxelChanged(p, edit));
    // 5. 不直接重建网格：由 render 队列统一做
}
```

要点：**一个变更入口**、**版本号**、**合并同一帧内同一 chunk 的脏**（避免一次爆炸挖除产生 1024 次重复重建）、**上层联动**（消隐+顶点光照）。

### 7.4 寻路接口与时间片 A*

```csharp
public interface IPathService {
    int Request(PathRequest req);   // req: start, goal, moverId, worldVersion, maxExpansions, cancelFlag
    bool TryConsume(int handle, out PathResult res); // 主线程非阻塞轮询
}
public sealed class PathRequest {
    public VoxelPos Start; public GoalRegion Goal;   // 目标是区域而非精确格
    public int MoverId; public uint WorldVersion;    // 快照校验
    public int MaxExpansions = 4000; public float TimeBudgetMs = 2;
    public CancellationToken Cancel;
}
// 后台工作线程：每个请求推进到 MaxExpansions 或 TimeBudgetMs 用尽；
// 每 64 次扩展检查 Cancel/WorldVersion；
// 结果若 WorldVersion != 当前版本：返回 Stale，主线程决定从当前位置重新请求。
```

与 DwarfCorp 的 `PlanAct`/`PlanService`/`AStarPlanner` 对照：我们保留"区域目标、一步快捷返回、可取消、扩展上限"；**去掉**单元素 `Weights` 重试（改为明确的 `retries` + 重新采样启发式权重）、**去掉**死掉的逆向搜索与无用的 `OctTreeNode` 构造；`WaitFor` 阻塞改为非阻塞 `Running` 状态机（DwarfCorp 的 `PlanAct` 本身就是状态机，值得保留）。

### 7.5 任务与行为层接口

```csharp
public abstract class Task {
    public TaskKey Key;            // 结构化键：(type, targetEntityId | voxelPos) —— 不用字符串
    public int Priority;           // 0..4
    public TaskCategory Category;  // 位掩码
    public Func<World, bool> Feasible;
    public abstract IActNode CreateBehavior(World w, Actor a);
}
public interface IActNode { Status Tick(World w, Actor a, Blackboard bb); void Cleanup(World w, Actor a); }
```

- 任务身份用结构化键而不是 `Name` 字符串，天然解决 DwarfCorp 的去重误合并与 `"Kill Entity"` 撞名。
- `TaskManager.Update` 用"滑窗分批"（借鉴 `workGroupSize=2048`）避免峰值；体素变更事件只通知"订阅了该 chunk 或该体素"的任务，而不是遍历全任务表（DwarfCorp 的 `OnVoxelChanged` 是 O(全部任务)）。
- 行为树建议保留 `Select/Sequence/Parallel/Repeat/Condition/Domain/Wrap` 的语义，但修复 DwarfCorp 的 `Domain` else 分支缺 break 问题，并为每个节点加超时（DwarfCorp 的 `PlannerTimer 9999s` 等于没有超时）。

### 7.6 个体 AI 层接口

```csharp
public sealed class ActorBrain {
    NeedSet Needs;            // hunger/energy/happiness/health/boredom，阈值统一
    List<Thought> Thoughts;   // Happiness = base + Σ
    WorkRole Role;            // data-driven: actions mask + level table
    Equipment Equip;          // 属性栈
    TaskBoard PersonalTasks;
    void Tick(World w, double dt) {
        if (TryUrgent(w, dt)) return;      // 饥饿/睡眠/溺水/战斗抢占
        if (HasNoTask() || TaskInvalid()) AssignBestTask(w);
        if (CurrentAct()) Advance();
    }
}
```

明确约定：**时间统一为秒/毫秒且单位写进字段名**（`unhappySeconds` vs `hoursUnhappyBeforeQuitting` 会编译期报警）；差值字段统一"正值=增加"；`Energy`/`Boredom` 的方向在文档与测试里固定。

### 7.7 存档要点

- 只存**权威状态**：体素 5 条字节数组、chunk 存在性、实体/任务/区域/库存；不存 `SliceCache`、`_cache_*`、`LiquidPresent` 等派生值（读档后由 `RebuildDerived()` 统一重建），避免 DwarfCorp 那种"运行时计数 vs 存档重算求和"的口径分叉。
- 版本号字段（`SaveVersion`）与迁移函数；任务用结构化键可稳定重连行为（或选择"读档时取消所有任务，由 AI 重新规划"，简单且鲁棒 `[归纳]`）。
- 实体引用用稳定 `EntityId`，不要用对象引用/RuntimeHelpers hash。

### 7.8 取舍对照：DwarfCorp 做法 vs 推荐做法

| 主题 | DwarfCorp 做法（锚点） | 代价 / 问题 | 推荐替代 |
|---|---|---|---|
| 网格重建线程 | 后台线程调用 `chunk.Rebuild(GraphicsDevice)`（`ChunkManager.cs:178`） | 与 XNA 主线程渲染争用 `GraphicsDevice`；线程安全靠 `PrimitiveMutex` 局部保护 | 后台算 CPU 顶点/索引，主线程上传；双缓冲 |
| 液体 CA 线程 | `AutoScaleThread` 直接改体素（`WaterManager.cs:142-152`） | 与主线程挖/建并发写共享 `VoxelData`；每轮全 chunk 扫描 | 逻辑 tick 内分块处理，维护"活跃液体块集合"；或者单线程主逻辑 + 预算 |
| 寻路线程 | `PlanService` 2 线程，读实时世界无快照（`PlanService.cs:95-96`） | 结果可能基于过期世界 | 版本号快照 + 主线程校验 + 过期重试 |
| 任务身份 | `Name` 字符串（`Task.cs`、`SequentialTask.cs:20`、`FleeEntityTask.cs:24`） | 去重误合并、撞名、不可存档 | 结构化 `(type, targetId)` 键 |
| 任务分配 | 贪心 + 未接线的匈牙利（`TaskManager.cs:186-430`） | 贪心局部最优；死代码带来维护负担 | 简单贪心 + 优先级队列；需要全局最优时再引入最小费用流（有真实瓶颈证据再做） |
| 配置 | `GameSettings` 字段 + 特性自动重置（`GameSettings.cs:228-259, 334-358`） | 字段/特性值不一致，读档行为漂移 | 单一来源（JSON schema），读档后不变 |
| 存档派生字段 | `ChunkFile.cs:109-112` 重算 `LiquidPresent` | 与运行时口径不一致 | 不存派生值，读档统一重建 |

---

## 8. 避坑清单（全部带证据锚点）

下表按"严重度 × 触发条件"排列；`[推断]` 表示基于代码静态分析、未实际运行验证。

| # | 问题 | 锚点 | 触发条件与后果 | 修复/规避 |
|---|---|---|---|---|
| P1 | `ChunkRenderer.Update` 用同一帧集合比较 `RenderCycleWhenLastVisible`，`Visible` 永不置 false | `World/Voxels/ChunkRenderer.cs:107-132` | 任何游玩：LRU 驱逐分支 `if (liveChunks[0].Visible) break;`（`ChunkManager.cs:182-192`）永不触发，GPU 资源单调增长 `[归纳]` | 对比上一帧可见集，或每 chunk 记 `lastVisibleFrame` 并用 `frame - last > N` 判定 |
| P2 | 后台线程在重建时调用 `chunk.Rebuild(GameState.Game.GraphicsDevice)` | `World/Voxels/ChunkManager.cs:178` | 主线程渲染同时后台创建 GPU 缓冲；与 `PrimitiveMutex` 保护范围不一致时可能竞态/崩溃 `[推断]` | CPU 生成与 GPU 上传分离，上传回主线程 |
| P3 | `WaterManager`、`AutoScaleThread` 与主线程并发改体素数据，无锁/快照 | `World/Water/WaterManager.cs:142-152`；`World/AutoScaleThread.cs:48-113`；`VoxelHandle.cs:355-375` | 游玩中挖开水坝/放熔岩时偶发液体丢失、残留、计数错 `[推断]` | 逻辑 tick 单线程/分块锁；渲染用快照 |
| P4 | `DwarfAI.Update` 注释掉 `base.Update` | `Components/AI/DwarfAI.cs:337` | 矮人不走 `CreatureAI` 的种族转化/繁殖/BehaviorTimer；非矮人被强制 100 能量（`CreatureAI.cs:322`） | 组合模块化，别复制 Update |
| P5 | 离职计时用 `TotalMinutes` 对比 `HoursUnhappyBeforeQuitting=4.0` | `Components/AI/DwarfAI.cs:466-467`（`GameSettings.cs:210`） | 满足"持续不满"条件后约 4 游戏分钟即离职（设计意图 4 小时） | 统一单位；写测试 |
| P6 | `GameSettings` 的 `AutoResetFloat` 特性值与字段初值不一致 | `GameSettings.cs:229-231, 249, 334-358` | 读档/重载设置后 Boredom/Idle 权重与首次运行不同，行为不可复现 | 单一配置来源 |
| P7 | `BoredomIncrease`/`EnergyDecrease` 命名与符号相反 | `Components/AI/DwarfAI.cs:403-404`；`GameSettings.cs:228-259` | 新增任务填错符号即反向行为；难以发现 | 重命名（`BoredomRate` 正=增加）并加断言 |
| P8 | `TaskManager.AddTask` 按 `Name` 去重并覆盖优先级；`SequentialTask` 名用 GUID；`FleeEntityTask` 名叫 "Kill Entity" | `TaskManagement/TaskManager.cs:28-39`；`TaskManagement/SequentialTask.cs:20`；`TaskManagement/Tasks/FleeEntityTask.cs:24` | 同类任务被合并/互相覆盖/无法追踪 | 结构化键 |
| P9 | `TaskManager.OnVoxelChanged` 遍历全部任务 | `TaskManagement/TaskManager.cs:101-107` | 挖掘密集/大量任务时 O(体素×任务) | 按 chunk/体素建索引，事件只唤醒相关任务 |
| P10 | `PlanAct` 默认 `MaxTimeouts=4`，但 `Weights` 仅 1 个元素、`Weights[Timeouts]` 越界；`PlannerTimer 9999s` 实际无超时 | `TaskManagement/LeafActs/PlanAct.cs:48-57, 225, 298` | 若调用方不把 `MaxTimeouts` 置 1 且发生超时 → 越界异常；否则重试逻辑死 | 明确重试次数与权重表；加超时 |
| P11 | `PlanAct.ComputeGreedyFallback` 把下一步目标覆盖为当前格 | `TaskManagement/LeafActs/PlanAct.cs:153` | 规划失败回退时可能原地踏步/卡住 `[推断]` | 单测覆盖无解/超限场景 |
| P12 | A* 每个请求构建未使用的 `OctTreeNode`；`use_inverse=false` 写死 | `Tools/Planning/AStarPlanner.cs:179-184, 675` | 高频寻路时的纯浪费；死代码误导维护 | 删除或加条件编译 |
| P13 | 寻路线程读实时世界无快照/版本 | `Tools/Planning/PlanService.cs:95-96`；`World/CreatureMovement.cs:343-345` | 搜索期间地形改动 → 路径穿过新墙/虚空 | 版本号 + 校验 |
| P14 | `ChunkFile.ToChunk` 用液位求和重建 `LiquidPresent`，运行时是计数 | `AssetManagement/GameSave/ChunkFile.cs:109-112` vs `VoxelHandle.cs:300-303` | 目前只判断 `==0` 侥幸不炸；任何"液位存水量"的新逻辑会错 `[归纳]` | 派生值读档统一重建 |
| P15 | `ChunkUpdate` 草地衰减与 `GrassDecay` setter 不标脏 | `World/Voxels/ChunkUpdate.cs:59-60`；`VoxelHandle.cs:276-280` | 草地视觉不随衰减刷新/延迟到别的失效 | 统一走 `SetVoxel` 入口 |
| P16 | `VoxelHandle.UpdateCache` 负坐标的自写位移/掩码取模 | `World/Voxels/VoxelHandle.cs:26-72` | 负坐标 chunk 边界（如主基地在图中心偏负）可能错格 `[推断]` | 用 FloorDiv 并加 -1/-16/-17 单测 |
| P17 | `Stockpile.IsAllowed` 黑名单存在时绕过白名单；`AddResource` 触发全量缓存重算 | `World/Zones/Stockpile.cs:63-80, 250-262`；`WorldManager-Resources.cs:259-278` | 资源分类错误；入库/建造判定性能随库存×资源类型线性膨胀 | 修逻辑顺序；增量维护缓存 |
| P18 | `DwarfAI` 罢工概率 15%/帧，注释自认"几乎立刻罢工" | `Components/AI/DwarfAI.cs:501-508` | 不满的矮人瞬间罢工 | 按 tick/小时而非帧掷骰 |
| P19 | `CreatureStats.LevelUp` 漏加 `Size`；`StatAdjustment` 的 `+`/`-` 运算符把 Charisma 写进 Constitution | `Components/AI/CreatureStats.cs:148-165`；`Components/AI/StatAdjustment.cs:60, 76` | 升级少一项属性；一旦启用运算符则属性串位 | 属性用数组循环 |
| P20 | `SatisfyTirednessTask` 的代价检查 Hunger 而非 Energy；`CreatureAI.Chat` 三元写反；`FailureRecord` 用 `.Minutes` 分量 | `TaskManagement/Tasks/SatisfyTirednessTask.cs:35`；`Components/AI/CreatureAI.cs:787, 136` | 行为决策偏差；失败任务永远不会被清理 `[推断]` | 评审 + 测试 |
| P21 | `Service.Update` 每帧排空全部待处理请求；`Subscriber` 析构函数跨线程改服务列表；`WaitFor` 主线程阻塞 500ms | `Tools/ServiceArchitecture/Service.cs:134-146`；`Tools/ServiceArchitecture/Subscriber.cs:69-75`；`Tools/Datastructures/Datastructures.cs:127-147` | 请求洪峰卡主线程；GC 终结竞态 | 有界队列 + 每帧入队上限；IDisposable 显式注销 |
| P22 | `CreatureMovement` 的"挖掘可通行"邻域逻辑被注释（Dig 动作保留但永不生成） | `World/CreatureMovement.cs:797-880`（Dig=50000 在表内） | 生物不会自动挖隧道（依赖 `DigAct` 任务而非寻路） | 明确"寻路是否允许破坏"的独立能力位 |
| P23 | `WorldTime` 用 `ElapsedGameTime.Milliseconds` 分量 | `World/WorldTime.cs:71` | 时间换算/时钟出现 0–999ms 跳变 `[归纳]` | 用 `TotalMilliseconds`；测试 |
| P24 | `WorldManager.Update` 的系统异常被 `try/catch` 吞掉 | `World/WorldManager.cs:225-232` | 子系统异常静默，问题难定位 | 至少记录错误/计数 |

---

## 9. 阅读范围、覆盖与未验证项

**逐文件精读（Read 全文或大段）清单**（部分重点）：

- 体素：`VoxelConstants.cs`、`VoxelData.cs`、`VoxelHandle.cs`、`VoxelChunk.cs`、`ChunkManager.cs`、`ChunkManager-Data.cs`、`ChunkUpdate.cs`、`ChunkRenderer.cs`、`VoxelType.cs`、`GrassType.cs`、`Library/VoxelLibrary.cs`、`ChunkBuilder/GeometryBuilder.cs`（及 Culling/Exploration/Fringe 分段）、`SliceCache.cs`、`VertexLighting.cs`、`TemplateSolidLibrary.cs`、`TemplateTypes.cs`、`VoxelListPrimitive.cs`（1-700 及 fringe 段）、`LiquidPrimitive.cs`、`Enums.cs`、`VoxelHelpers/*`（`KillVoxel`、`Reveal`、`QuickCompare`、`IsCompletelySurrounded`、`FindFirstVisibleVoxelOnRay`、`Neighbors`、`BreadthFirstSearch`）。
- 液体/天气：`WaterManager.cs`、`Splasher.cs`、`LiquidType.cs`、`AutoScaleThread.cs`、`Weather.cs`、`Cloud.cs`、`Flammable.cs`。
- 设计标记/工具：`DesignationSet.cs`、`DesignationType.cs`、`DesignationLibrary.cs`、`DigTool.cs`、`GatherTool.cs`、`ChopTool.cs`、`PlayerTool.cs`、`BuildWallTool.cs`、`BuildZoneTool.cs`、`BuildVoxelOrder.cs`、`BuildZoneOrder.cs`。
- 任务/行为：`Task.cs`、`TaskManager.cs`、`SequentialTask.cs`、`CompoundTask.cs`、`ActWrapperTask.cs`、`Enums.cs`、`FailureRecord.cs`、`Act.cs`、`Blackboard.cs`、`ActData.cs`、`ControlFlow/*`（Select、Sequence、Parallel、Repeat、WhileLoop、Condition(+Domain)、Wrap、Wait、Not）、`PlanAct.cs`、`PlanWithGreedyFallbackAct`（同文件）、`FollowPathAct.cs`、`GoToVoxelAct.cs`、`GoToEntityAct.cs`、`GoToNamedVoxelAct.cs`、`StopAct.cs`、`KillVoxelTask.cs`、`KillVoxelAct.cs`、`DigAct.cs`、`GatherItemTask.cs`、`GatherItemAct.cs`、`StashAct.cs`、`StockResourceTask.cs`、`StockResourceAct.cs`、`SearchFreeStockpileAct.cs`、`PutResourceInZone.cs`、`StashResourcesAct.cs`、`PlaceObjectTask.cs`、`PlaceObjectAct.cs`、`PlacementDesignation.cs`、`BuildVoxelTask.cs`、`BuildZoneAct.cs`、`GetMoneyAct.cs`、`PlaceRoomResourcesAct.cs`。
- 规划/服务：`PlanService.cs`、`PlanSubscriber.cs`、`Service.cs`、`Subscriber.cs`、`Datastructures.cs`、`Timer.cs`、`AStarPlanner.cs`（全文）、`GoalRegion.cs` 及子类、`HungarianAlgorithm.cs`。
- AI/生物：`CreatureAI.cs`（全文）、`DwarfAI.cs`（全文）、`Creature.cs`、`Creature-Death.cs`、`CreatureStats.cs`、`CreatureStats-Status.cs`、`CreatureStats-Buffs.cs`、`CreatureStats-Disease.cs`、`Status.cs`、`DwarfThoughts.cs`、`Thought.cs`、`Health.cs`、`Equipment.cs`、`StatAdjustment.cs`、`EnemySensor.cs`、`Attack.cs`、`Weapon.cs`、`PacingCreatureAI.cs`、`FairyAI.cs`、`Dwarf.cs`、`DwarfFactory.cs`、`CreatureMovement.cs`（含 3×3×3 邻域与注释段）。
- 经济/区域/世界：`Inventory.cs`、`Resource.cs`、`ResourceType.cs`、`ResourceSet.cs`、`ResourceEntity.cs`、`CoinPile.cs`、`Money.cs`、`Company.cs`、`Faction.cs`、`FactionSet.cs`、`Politics.cs`、`Applicant.cs`、`CollectMoney.cs`、`Zone.cs`、`ZoneType.cs`、`Stockpile.cs`、`Graveyard.cs`、`AnimalPen.cs`、`WorldManager.cs`、`WorldManager-OctTree.cs`、`WorldManager-Loading.cs`、`WorldManager-Resources.cs`、`WorldManager-Employees.cs`、`WorldManager-Zones.cs`、`WorldManager-Saving.cs`、`WorldManager-NewGameSetup.cs`、`ChunkFile.cs`、`PlayData.cs`、`SaveGame.cs`、`WorldTime.cs`、`GameSettings.cs`、`Generate.cs`、`GenerateChunk.cs`、`CastSunlight.cs`、`GenerateWater.cs`、`GenerateOres.cs`、`Library/VoxelLibrary.cs`、`DwarfCorpContent/World/Classes/Miner.json` 等。

**未验证 / 局限**：

- 本仓库为源码快照，未编译/未运行；所有 `[推断]` 结论（如 `Visible` 恒 true、负坐标移位、`PlanAct` 越界、线程竞态）基于静态阅读，建议实机/单测复核。
- 任务/行为组合子只读关键分支，未逐一读部分叶子 Act（如特定工程任务）；一些 JSON 内容仅抽查（`Miner.json`、`Dirt.json`、区域/物种 JSON）。
- 液体 CA 的 `DiscreteUpdate` 部分分支（层序遍历顺序、熔岩与草交互细节）按阅读转述，未逐步仿真数值。
- 未覆盖 UI、渲染着色器、音频、世界生成噪声细节（与题面 6 个专题弱相关）。
- 与主报告/既有文档的分工：本文只写"体素数据结构与重建、任务/行为/规划服务、个体 AI、寻路、液体/温度/区域/经济实现与避坑"；宏观历史、势力外交、存档格式全貌、性能基准等见主报告。

---


### 锚点文件路径对照表（`文件名:行号` → 相对仓库根路径）

| 文件名 | 相对路径（`repos/08-dwarfcorp/DwarfCorp/` 下） |
|---|---|
| AStarPlanner.cs | Tools/Planning/AStarPlanner.cs |
| Act.cs | TaskManagement/Act.cs |
| AdjacentVoxelGoalRegion2D.cs | Tools/Planning/AdjacentVoxelGoalRegion2D.cs |
| AutoScaleThread.cs | World/AutoScaleThread.cs |
| Blackboard.cs | TaskManagement/Blackboard.cs |
| Body.cs | Components/Body.cs |
| BuildWallTool.cs | Player/Crafting/BuildWallTool.cs |
| BuildZoneOrder.cs | World/Zones/BuildZoneOrder.cs |
| ChunkFile.cs | AssetManagement/GameSave/ChunkFile.cs |
| ChunkManager-Data.cs | World/Voxels/ChunkManager-Data.cs |
| ChunkManager.cs | World/Voxels/ChunkManager.cs |
| ChunkRenderer.cs | World/Voxels/ChunkRenderer.cs |
| ChunkUpdate.cs | World/Voxels/ChunkUpdate.cs |
| Cloud.cs | World/Weather/Cloud.cs |
| Company.cs | World/Economy/Company.cs |
| ComponentManager.cs | Components/Systems/ComponentManager.cs |
| Condition.cs | TaskManagement/ControlFlow/Condition.cs |
| Creature-Death.cs | Components/AI/Creature-Death.cs |
| CreatureAI.cs | Components/AI/CreatureAI.cs |
| CreatureClass.cs | Components/AI/CreatureClass.cs |
| CreatureExtensions.cs | TaskManagement/LeafActs/CreatureExtensions.cs |
| CreatureMovement.cs | Components/AI/CreatureMovement.cs |
| CreatureStats-Buffs.cs | Components/AI/CreatureStats-Buffs.cs |
| CreatureStats-Status.cs | Components/AI/CreatureStats-Status.cs |
| CreatureStats.cs | Components/AI/CreatureStats.cs |
| Datastructures.cs | Tools/Datastructures/Datastructures.cs |
| Debugger.cs | Debugger.cs |
| DecalLibrary.cs | World/Voxels/DecalLibrary.cs |
| DesignationSet.cs | World/Designations/DesignationSet.cs |
| DesignationType.cs | World/Designations/DesignationType.cs |
| DigAct.cs | TaskManagement/LeafActs/DigAct.cs |
| DigTool.cs | Player/Tools/DigTool.cs |
| Dwarf.cs | Entities/Dwarves/Dwarf.cs |
| DwarfAI.cs | Components/AI/DwarfAI.cs |
| DwarfFactory.cs | Entities/Dwarves/DwarfFactory.cs |
| DwarfThoughts.cs | Components/AI/DwarfThoughts.cs |
| EnemySensor.cs | Components/AI/Sensors/EnemySensor.cs |
| Enums.cs | TaskManagement/Enums.cs；World/Voxels/Enums.cs |
| Equipment.cs | Components/AI/Equipment.cs |
| Faction.cs | World/Economy/Factions/Faction.cs |
| FactionSet.cs | World/Economy/Factions/FactionSet.cs |
| FailureRecord.cs | TaskManagement/FailureRecord.cs |
| Flammable.cs | Components/Physics/Flammable.cs |
| FleeEntityTask.cs | TaskManagement/Tasks/FleeEntityTask.cs |
| FollowPathAct.cs | TaskManagement/LeafActs/FollowPathAct.cs |
| GameSettings.cs | GameSettings.cs |
| GatherItemAct.cs | TaskManagement/CompoundActs/GatherItemAct.cs |
| GatherItemTask.cs | TaskManagement/Tasks/GatherItemTask.cs |
| Generate.cs | World/ChunkGeneration/Generate.cs |
| GenerateChunk.cs | World/ChunkGeneration/GenerateChunk.cs |
| GenerateOres.cs | World/ChunkGeneration/GenerateOres.cs |
| GeometryBuilder.cs | World/Voxels/ChunkBuilder/GeometryBuilder.cs |
| GetVoxelQuickCompare.cs | World/Voxels/VoxelHelpers/GetVoxelQuickCompare.cs |
| GoToEntityAct.cs | TaskManagement/CompoundActs/GoToEntityAct.cs |
| GoToVoxelAct.cs | TaskManagement/CompoundActs/GoToVoxelAct.cs |
| GoalRegion.cs | Tools/Planning/GoalRegion.cs |
| GrassLibrary.cs | World/Voxels/GrassLibrary.cs |
| GrassType.cs | World/Voxels/GrassType.cs |
| Health.cs | Components/AI/Health.cs |
| HungarianAlgorithm.cs | Tools/Math/HungarianAlgorithm.cs |
| Inventory.cs | World/Economy/Resources/Inventory.cs |
| KillVoxel.cs | World/Voxels/VoxelHelpers/KillVoxel.cs |
| KillVoxelAct.cs | TaskManagement/Tasks/KillVoxel/KillVoxelAct.cs |
| KillVoxelTask.cs | TaskManagement/Tasks/KillVoxel/KillVoxelTask.cs |
| LiquidPrimitive.cs | Graphics/Primitives/LiquidPrimitive.cs |
| LiquidType.cs | World/Water/LiquidType.cs |
| Money.cs | World/Economy/Money.cs |
| Parallel.cs | TaskManagement/ControlFlow/Parallel.cs |
| PlaceObjectAct.cs | Player/Crafting/Objects/PlaceObjectAct.cs |
| PlaceObjectTask.cs | Player/Crafting/Objects/PlaceObjectTask.cs |
| PlaceObjectTool.cs | Player/Crafting/Objects/PlaceObjectTool.cs |
| PlacementDesignation.cs | Player/Crafting/Objects/PlacementDesignation.cs |
| PlanAct.cs | TaskManagement/LeafActs/PlanAct.cs |
| PlanService.cs | Tools/Planning/PlanService.cs |
| PlanSubscriber.cs | Tools/Planning/PlanSubscriber.cs |
| Politics.cs | World/Economy/Factions/Politics.cs |
| PutResourceInZoneAct.cs | TaskManagement/LeafActs/PutResourceInZoneAct.cs |
| Repeat.cs | TaskManagement/ControlFlow/Repeat.cs |
| Resource.cs | World/Economy/Resources/Resource.cs |
| ResourceEntity.cs | World/Economy/Resources/ResourceEntity.cs |
| ResourceSet.cs | World/Economy/Resources/ResourceSet.cs |
| ResourceType.cs | World/Economy/Resources/ResourceType.cs |
| SatisfyTirednessTask.cs | TaskManagement/Tasks/SatisfyTirednessTask.cs |
| SearchFreeStockpileAct.cs | TaskManagement/LeafActs/SearchFreeStockpileAct.cs |
| Select.cs | TaskManagement/ControlFlow/Select.cs |
| Sequence.cs | TaskManagement/ControlFlow/Sequence.cs |
| SequentialTask.cs | TaskManagement/SequentialTask.cs |
| Service.cs | Tools/ServiceArchitecture/Service.cs |
| SliceCache.cs | World/Voxels/ChunkBuilder/SliceCache.cs |
| SphereGoalRegion.cs | Tools/Planning/SphereGoalRegion.cs |
| Splasher.cs | World/Water/Splasher.cs |
| SpriteAtlas.cs | Gui/SpriteAtlas.cs |
| StashAct.cs | TaskManagement/LeafActs/StashAct.cs |
| StatAdjustment.cs | Components/AI/StatAdjustment.cs |
| Status.cs | Components/AI/Status.cs |
| StockResourceTask.cs | TaskManagement/Tasks/StockResourceTask.cs |
| Stockpile.cs | World/Zones/Stockpile.cs |
| Subscriber.cs | Tools/ServiceArchitecture/Subscriber.cs |
| Task.cs | TaskManagement/Task.cs |
| TaskManager.cs | TaskManagement/TaskManager.cs |
| TemplateFace.cs | World/Voxels/ChunkBuilder/Geo/TemplateFace.cs |
| TemplateSolid.cs | World/Voxels/ChunkBuilder/Geo/TemplateSolid.cs |
| TemplateSolidLibrary.cs | World/Voxels/ChunkBuilder/TemplateSolidLibrary.cs |
| VertexLighting.cs | World/Voxels/ChunkBuilder/VertexLighting.cs |
| VoxelChunk.cs | World/Voxels/VoxelChunk.cs |
| VoxelConstants.cs | World/Voxels/VoxelConstants.cs |
| VoxelData.cs | World/Voxels/VoxelData.cs |
| VoxelHandle.cs | World/Voxels/VoxelHandle.cs |
| VoxelLibrary.cs | Library/VoxelLibrary.cs |
| VoxelType.cs | World/Voxels/VoxelType.cs |
| Wait.cs | TaskManagement/ControlFlow/Wait.cs |
| WaterManager.cs | World/Water/WaterManager.cs |
| Weapon.cs | World/Combat/Weapon.cs |
| Weather.cs | World/Weather/Weather.cs |
| WhileLoop.cs | TaskManagement/ControlFlow/WhileLoop.cs |
| WorldManager-Employees.cs | World/WorldManager-Employees.cs |
| WorldManager-Loading.cs | World/WorldManager-Loading.cs |
| WorldManager-Resources.cs | World/WorldManager-Resources.cs |
| WorldManager.cs | World/WorldManager.cs |
| WorldTime.cs | World/WorldTime.cs |
| Wrap.cs | TaskManagement/ControlFlow/Wrap.cs |
| Zone.cs | World/Zones/Zone.cs |
| ZoneType.cs | World/Zones/ZoneType.cs |

*文档结束。本文所有文件路径相对于 `repos/08-dwarfcorp/DwarfCorp/`。*
