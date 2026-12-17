# 08-dwarfcorp 专题深挖：3D 体素地形、规划服务与个体 AI

> 二次深挖探针独立专项文档（2026-12-17）。范围：`repos/08-dwarfcorp/DwarfCorp/`（C# / XNA-FNA / Newtonsoft.Json / LibNoise）。本文不修改主报告，只做子系统级补充与纠偏；所有 `路径:行号` 均为仓库内真实锚点，推断处标注 `[推断]` 或 `[归纳]`。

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
