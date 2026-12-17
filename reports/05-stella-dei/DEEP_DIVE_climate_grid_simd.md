# Stella Dei 专项深挖（一）：测地网格、气候链公式、SIMD 与并行、生态与渲染

> 配套文档：`REPORT.md`（主报告）、`APPENDIX.md`（附录）、`DEEP_DIVE_climate_grid_simd_part2.md`（§3–§4：SoA/SIMD 与线程池）、`DEEP_DIVE_climate_grid_simd_part3.md`（§5–§8：生态、渲染、迁移与表格）、`DEEP_DIVE_climate_grid_simd_SUMMARY.md`（摘要）。
> 基线：commit `006940ad`，核心文件 `repos/05-stella-dei/src/simulation/planet.zig`（1654 行）、`src/simulation/life.zig`（232 行）、`src/loop.zig`（204 行）、`src/utils.zig`（306 行）、`src/states/play.zig`（1144 行）、`src/shaders/terrain.fs`（158 行）等均已按 `Read` 全文精读。
> 约定：文中凡带 **[推导]** 的数值均由源码常量代入计算（默认 n=7：163,842 点、半径 5000 km、平均点面积 1.917×10⁹ m²、点距 43.8 km、默认 `timeScale=21600`、约 30 Hz 更新 ⇒ 每个 tick 的模拟时间 dt≈712.8 s）；未运行游戏，故数值只作量级判断。所有推断标 **[推断]**。

---

## 1. 测地 icosphere 网格

### 1.1 初始二十面体与细分算法

`src/utils.zig:7-24` 定义正二十面体：`icoX = 0.525731112119133606`、`icoZ = 0.850650808352039932`，12 个顶点（`icoVertices`，单位球上），60 个索引（`icoIndices`，20 个三角形）。细分函数 `IcosphereMesh.subdivide`（`src/utils.zig:66-103`）对每个三角形拆成 4 个：

- 每条边取中点：`mid[edge] = vertexForEdge(&lookup, &verticesList, indices[i+edge], indices[i+(edge+1)%3])`（`src/utils.zig:78`）；
- 输出 4 个三角形：`(i0, mid0, mid2)`、`(i1, mid1, mid0)`、`(i2, mid2, mid1)`、`(mid0, mid1, mid2)`（`src/utils.zig:82-96`）；
- 顶点去重靠 `LookupMap = std.AutoHashMap(IndexPair, gl.GLuint)`，边键先按大小排序保证无向（`src/utils.zig:37-42`）；首次见到该边时**把两端的和归一化投影回单位球**：`point = edge0.add(edge1).norm()`（`src/utils.zig:55`），新顶点 id 取 `vertices.items.len / 3`（`src/utils.zig:44`）。

`generate(allocator, numSubdivisions, octants)`（`src/utils.zig:105-195`）循环 `numSubdivisions` 次；`i > 0` 时释放上一次的 `vertices`/`indices`（`src/utils.zig:129-132`），避免把静态的 `icoVertices`/`icoIndices` 释放掉（`src/utils.zig:120` 首次以静态切片起步）。顶点数、面数满足闭式：**V = 10·4ⁿ + 2，F = 20·4ⁿ，E = 30·4ⁿ**。源码未直接写公式，用 `num_points = subdivided.vertices.len / 3`（`src/utils.zig:190`）读出。各细分级别实测/推导规模：

| n | 顶点数 V | 面数 F | 索引数 3F | 平均点面积 (km²) | 平均点距 (km) | 使用位置 |
|---|---|---|---|---|---|---|
| 6 | 40,962 | 81,920 | 245,760 | 7,669.5 | 87.6 | `PlayState` Debug 模式（`play.zig:208`） |
| 7 | 163,842 | 327,680 | 983,040 | 1,917.5 | 43.8 | `PlayState` Release 模式（`play.zig:208`） |
| 8 | 655,362 | 1,310,720 | 3,932,160 | 479.4 | 21.9 | 主菜单 Release 模式（`main_menu.zig:50`） |

（面积为 `4πr²/V`，r=5000 km；与 `getMeanPointArea` 的口径一致，见 `planet.zig:489-495`。）

### 1.2 八分域裁剪（octants）与顶点缓冲布局

`generate` 的第三个参数 `octants` 决定是否把索引按 8 个卦限拆成 8 个 EBO（`src/utils.zig:110-114, 137-179`）：对每个三角形计算重心 `G = (A+B+C)/3`（`src/utils.zig:165`），若重心的三个分量符号与某个卦限的符号向量 `octantsSign[i]`（`src/utils.zig:137-146`）逐分量一致，就把该三角形索引抄入该卦限的 EBO：

```zig
if (@reduce(.And, (G.data >= Vec3.zero().data) == (octant.data >= Vec3.zero().data))) {
    try indicesList.append(subdivided.indices[triangleIdx]);
    // ... 另两个索引
}
```
（`src/utils.zig:167-171`）注意源码 `TODO: add triangles not indices!!!`（`src/utils.zig:157`）：每个卦限 EBO 里存的仍是**全局顶点索引**，VBO 里放的是全部顶点（1 份），所以 8 次 `drawElements` 能正确取到各自顶点，代价是每个卦限的三角形数不均匀、且不能触发顶点缓存局部性。`numElements: [8]c_int`（`src/utils.zig:32, 176`）记录各卦限的索引数；`octants=false` 时（水面网格 `atmosphereMesh`，`planet.zig:242`）只生成 1 个 VAO/EBO，`numElements` 保持 `undefined`，调用方 `renderWater` 改用 `atmosphereMesh.indices.len`（`planet.zig:619`），未触发未定义读。

**GPU 顶点属性布局（地形，`planet.zig:381-395`）**：`VAO` attribute 0＝位置 vec3、1＝法线 vec3（stride 6×f32 交错），2＝`temperature`（显示用 float）、3＝`waterMass`、4＝`vegetation`，三者**不是交错**，而是按"整块切片"顺序放在同一个 VBO 的偏移 `6·N·4B`、`7·N·4B`、`8·N·4B` 处（`planet.zig:387-389`），stride=1 f32。CPU 侧 `bufData` 因此按 `vertices.len * 9 + 1` 个 f32 分配（`planet.zig:274`），前 6N 个放位置+法线，后 3N 个放三路显示标量——上传时整段 `bufferSubData` 即可分别替换属性 2/3/4（`planet.zig:554-577`）。`atmosphereMesh`（水面）用独立的 4-float 布局：位置 vec3 + 属性 1（命名 `temperature`，实为 `waterElevation`，`planet.zig:243-248`、`clouds.vs:2-3`）。

### 1.3 邻接表 `[][6]u32` 与 6 方向枚举

`Planet.verticesNeighbours: [][6]u32`（`planet.zig:177`）是纯 CPU 拓扑表，**不上 GPU**，由 `computeNeighbours`（`planet.zig:204-232`）从三角形索引生成：先全部填成自指 `vertNeighbours[i][j] = i`（`planet.zig:211-217`），再对每个三角形 `(a,b,c)` 做 6 次有向加边 `appendNeighbor(a,b)`、`(a,c)`、`(b,a)`、`(b,c)`、`(c,a)`、`(c,b)`（`planet.zig:225-230`）。`appendNeighbor`（`planet.zig:190-202`）的语义值得逐字读：

- 在槽位里找到第一个 `== idx`（空槽哨兵）的位置，写入 `neighbor`；
- 如果途中发现已有 `== neighbor`，直接返回（去重）；
- 6 槽都找不到空位则 `unreachable`。

也就是说，源码注释与实现是两套约定：注释写 "0xFFFFFFFF in the first entry considered null"（`planet.zig:173`），实际哨兵是 `i` 自身；`calculateNeighbours` 注释写"顶点有 6 个邻居排成六边形"（`planet.zig:174`），但正二十面体的 12 个原始顶点**只有 5 个邻居**，它们的第 6 槽永远是自指 `i`。因此"每点 6 邻居"的循环里，度为 5 的点会**把自己当作邻居处理一次**：

- 温度传导：`dT = T_i − T_i = 0` → 不触发（`planet.zig:776-777`）；
- `sendWater`：`target == origin` → `totalHeight > targetTotalHeight` 为假，且自通道掩码又置 0（`planet.zig:1364-1368`）；
- 植被扩散：`vegetation[i] < newVegetation` 为假（`planet.zig:1433`）；
- 兔子找邻居/风找最右邻居：可能选到自己（`life.zig:113, 168`；`planet.zig:1154`），但在语义上无害。

邻接表的槽序**没有几何含义**：它是三角形遍历顺序下的先来先得，`Direction` 枚举只是给这 6 个槽起了名字：

```zig
pub const Direction = enum { ForwardLeft, BackwardLeft, Left, ForwardRight, BackwardRight, Right };
```
（`planet.zig:622-629`）`getNeighbour(idx, dir)` 就是 `verticesNeighbours[idx][@intFromEnum(dir)]`（`planet.zig:638-641`），`getNeighbours(idx)` 按枚举顺序返回 `[6]usize`（`planet.zig:656-665`）。唯一依赖"槽序=方向"的代码是 `simulateWater` 里的 `tangentVectors[6]`（`planet.zig:1026-1033, 1054`），而它位于 `if (false)` 关闭的气压梯度块内（`planet.zig:1043-1065`）——实际启用的风场用几何搜索找"东侧邻居"（见 §2.11），并不用槽序。综上：**`Direction` 名字是误导性的，6 个槽序无对齐保证**；若要按方向做风场/平流，需要自行按顶点位置生成方向排序或改用切平面投影检索。

12 个 5 度顶点会导致"规则 6 邻居"假设在别处失效：平均邻居数 = 2E/V = 6 − 12/V ≈ 5.9999；把 5 度点当 6 度用不会出错（自邻居被上述规则过滤），但任何依赖"槽位 i 对应第 i 个半球方向"的算法都不能直接用。

### 1.4 球面插值、采样与最近点

- **球面插值**：模拟层**没有任何球面插值**（无 slerp/双线性）；所有场量都是逐顶点标量/向量，跨三角形显示由 GPU 在 `terrain.vs:28-30` 做线性插值（`interpData = extraData`、`vegetation = aVegetation`、`waterElevation = aWaterMass * kmPerWaterMass`）后在 `terrain.fs` 用，属于 Gouraud 式折线插值；三角形是弦平面，不贴球面。这也意味着等值线呈三角面片状，但数据视图里被颜色渐变掩盖。
- **网格几何到世界坐标**：原始 `mesh.vertices` 是单位球；`planet.vertices` 是生成时再归一化的一份拷贝（`planet.zig:353, 358`）；`upload()` 每帧把 `elevation` 做 10 倍夸张：`exaggeratedElev = (elevation - radius) * HEIGHT_EXAGGERATION_FACTOR + radius`（`planet.zig:438, 542-544`），再乘以 `point` 得到 `transformedPoints`（`planet.zig:544-546`）。**注意计算顺序**：`project = point.scale(exaggeratedElev)` 之后才乘绕 X 轴的自转矩阵 `axialTilt`（`planet.zig:530, 544`），所以 `transformedPoints` 是"已夸张高程 + 已旋转"的显示坐标系点，而模拟里的 `elevation`/`radius` 仍是未夸张的公里值（水体判定、云高 15 km 等用的是 `elevation - radius` 或 `elevation + water`，注意 §2.7 降水里 `self.elevation[i] - self.radius < 15` 对照的是未夸张高程，但 `transformedPoints` 已被夸张 10 倍——两套坐标系并存，UI 面板 `Altitude = elevation - radius`（`play.zig:920, 1006`）也是未夸张值）。
- **最近点**：`getNearestPointTo(position)`（`planet.zig:667-679`）对 `transformedPoints` 做 O(N) 线性扫描、逐点 `Vec3.distance`（带 sqrt），取最小。`TODO: add a BSP for much better performance?`（`planet.zig:668`）。调用方：每只兔子每 tick（`life.zig:73`）、自由相机与目标相机每帧各一次（`play.zig:268, 291`）；鼠标拾取在 `mouseMoved` 里又手写了一遍同样的 O(N) 扫描（`play.zig:826-835`，把光标方向反投影成球面目标点 `cameraPos + worldSpaceCursor * (…).norm().scale(radius+20)` 后找最近顶点）。n=7 时 163,842 次带 sqrt 的距离计算 × 每帧若干次 + 每兔每 tick，是（除 GPU 上传外的）首要单线程热点。
- **图像采样 `loadFromImage`**（`planet.zig:407-436`）：把每个单位球顶点转成 `longitude = atan2(y, x)`、`latitude = acos(z) * 2`（`planet.zig:426-427`），后者即"余纬 ∈[0,π] ×2 → 行号映射"，与 `imageY = height/(2π) * latitude` 联立等价于"余纬线性映射到 0..height"，即北极在图像顶行、南极在底行（主报告曾对 `*2` 存疑，这里可确认是等价写成 2π 分母，并非错误）。高度：`radius + R*0.1 - 14.5`（R∈[0,255] → −14.5…+11 km），水面以下按 `max(0, radius - elevation)/kmPerWaterMass` 灌水，海拔低于 5 km 且无水处植被置 1（`planet.zig:432-434`）。`main_menu.zig:45-54` 用它加载 `assets/big-earth.png` 当主菜单地球；`play.zig:212-217` 里同样代码被 `if (false)` 关闭。`standardParallel` 变量算出后除 `cos(0)=1` 外未再使用（`planet.zig:422, 428`）。
- **无 `getNearestPoint` 的空间加速**：没有 BVH/哈希/网格桶；6 邻居表只能做"多步局部爬坡"的近似最近点（可从最近一次已知点出发做 6 邻域下降），源码未这样做。

### 1.5 网格规模、内存与性能

**生成成本**：每级细分的每条旧边都要做一次 `AutoHashMap` 查找；从 20 面到 n=7 累计约 `3×(20+80+…+327680) ≈ 1.31×10⁶` 次哈希查表，n=8 约 `5.2×10⁶` 次；并且 `PlayState.init` 同时生成**两套** n=7 网格（地形 + 水面，`planet.zig:242, 250`），主菜单又生成一套 n=8（`main_menu.zig:50`）。多次进入主玩法会重复生成，启动/切场景开销为数百毫秒量级 [推断]。此外 `generate` 内部直接调用 `gl.genVertexArrays`/`gl.bufferData`（`utils.zig:110-114, 154-185`），**网格拓扑与 GL 强耦合**，无法无头生成或做单元测试。

**内存口径（[推导]，按切片大小逐项相加）**：

| 类别 | 字段 | 每点字节 |
|---|---|---|
| 模拟 SoA | `elevation`,`waterMass`,`waterVaporMass`,`rainfall`,`temperature`,`newTemperature`,`vegetation`,`newWaterMass`,`newWaterVaporMass`,`heatCapacityCache` 共 10 个 f32 | 40 |
| 模拟 SoA | `airVelocity: Vec2`、`airPositionError: Vec2` | 16 |
| 网格副本 | `vertices: Vec3`、`transformedPoints: Vec3`、`normals: Vec3` | 36 |
| 拓扑 | `verticesNeighbours: [6]u32` | 24 |
| GPU 上传缓冲 | `bufData` 9 f32/点 +1 | 36 |
| 网格 EBO/索引 | `mesh.indices` 约 6N 个 u32 + `atmosphereMesh` 同样一份 | 48 |
| 网格顶点副本 | `mesh.vertices`（单位球 f32×3）+ `atmosphereMesh.vertices` | 24 |
| 合计 | | **≈ 224 B/点** |

按此口径 n=7 约 **36.7 MB**、n=8 约 **146.8 MB**（n=6 约 9.2 MB），其中 `bufData`（36 B/点）占总四分之一，纯粹为了上传 GPU；水面网格的 `vertices/indices` 与地形网格完全重复（同细分级别），本可共享拓扑。每帧上传量（n=7）：地形 `6N×4B = 3.93 MB` + 三路标量 `3N×4B = 1.97 MB` + 水面 `4N×4B = 2.62 MB` ≈ **8.5 MB/帧**（`planet.zig:555-600`），60 fps 下 512 MB/s 的总线带宽，且 8 个卦限 `drawElements` 无视锥剔除（`planet.zig:609-614`）。

---

## 2. 气候链公式逐个拆解

### 2.1 时间模型：`dt`、`gameTime` 与太阳向量

`PlayState.update(game, dt)`（`play.zig:607-720`）每帧由更新线程调用；`dt` 来自 `updateLoop` 的平滑循环周期：

```zig
dt = dt * 0.9 + fullLoopTime * 0.1;      // main.zig:230
@field(game.state, field.name).update(&game, dt);
const elapsed = timer.read();
std.time.sleep((16666666 * 2) -| elapsed); // 目标 33.3 ms ≈ 30 Hz，main.zig:237
fullLoopTime = @as(f32, @floatFromInt(timer.read())) / std.time.ns_per_s; // 注意：在 sleep 之后读表，含睡眠！main.zig:238
```

→ `fullLoopTime` 是"含睡眠的循环周期"，`dt` 稳态 ≈ 0.0333 s（若单帧计算超过 33 ms 则等于计算耗时）。`planet.simulate` 收到 `SimulationOptions{ dt, solarConstant=1361, planetRotationTime=86400, gameTime, timeScale=21600, solarVector }`（`play.zig:685-692`，字段定义 `planet.zig:681-690`）。各子系统各自算 `dt_game = options.dt * options.timeScale`（`planet.zig:730, 956, 1406`）：默认 `0.0333 × 21600 ≈ 712.8 s/tick`。`solarVector` 由 `gameTime` 算（`play.zig:612-614`）：`sunPhi = mod(gameTime/planetRotationTime·2π, 2π)`，`sunTheta = π/2` ⇒ `solarVector = (cos φ, sin φ, 0)`——**太阳永远在赤道平面（z=0）扫过**，`axialTilt` 不参与模拟（默认 0，注释也承认 `TODO: fix axial tilt with wind and solar vector`，`play.zig:131`）。

**两套时钟漂移**：`play.zig:684-699` 在 simulate 前后用 `Timer` 测**计算耗时** `updateTime`，然后 `gameTime += updateTime * timeScale`（第 696 行），并 `renderGameTime = gameTime` 回同步（第 699 行）；而物理积分用的是**循环周期** `dt`（含 33 ms 睡眠）。二者只有在"simulate 恰好占满每个周期"时才一致：若 simulate 计算只要 5 ms，太阳相位/兔子年龄（用 `gameTime`）会比温度/水的物理时间慢约 6 倍 [推断，取决于机器]。这是模拟层最隐蔽的一处时间不一致。

太阳向量在**一个 tick 内是常量**：默认 `dt_game=712.8 s` 对应太阳转 2.97°，尚可；而 UI 允许把 `timeScale` 加到 2×10⁸（`play.zig:1067`），此时 `dt_game` 上万秒、太阳整个 tick 不动，且下文多处分支退化（§2.6、§2.14）。

### 2.2 阶段 0：温度双缓冲初始化

`Planet.simulate` 开头（`planet.zig:1458-1463`）单线程做：

```zig
for (self.vertices, 0..) |_, i| newTemp[i] = @max(0, self.temperature[i]);
```

即 `newTemperature` 先拷旧温度并截断非负，后续各点只会**在旧值上叠加增量**（`newTemp[i] += totalTemperatureGain`，`planet.zig:826`）——包括别的点通过热传导写进 `newTemp[neighbourIndex]` 的增量（`planet.zig:791`）。这句 `@max(0, …)` 是作者注释里"避免负温度"的保护（`planet.zig:1460`），但注意：若某 tick 的增量把 `newTemp` 算成负数（大幅时间倍率下可能，见 §2.14），**负值只在下一个 tick 开头被截到 0**，而 0 K 会触发温室项 `@log(0)` 的数值事故。

### 2.3 热容与热传导

**热容缓存**（`computeHeatCapacity`，`planet.zig:701-714`），每个 tick 在每个分块的温度主循环之前预计算（`planet.zig:742-748`）：

```zig
const groundCp: f32 = 700;                                       // 岩石 700 J/(kg·K)
const waterCp: f32 = if (self.temperature[pointIndex] > 273.15) 4184 else 2093;
const waterLevel = self.waterMass[pointIndex];
const specificHeatCapacity = exp(-waterLevel / 2_000_000) * (groundCp - waterCp) + waterCp;
const pointMass = pointArea * 0.1 * 5513;                        // kg：面积 × 0.1 m 厚 × 5513 kg/m³
const heatCapacity = specificHeatCapacity * pointMass;           // J/K
```

- 这里的 `exp` 已在文件顶部被别名成 `approxExp(x) = 1/(-x+1)`（`planet.zig:692-699`，断言 `x ≤ 0`）——所以真正的混合权重是 **`1 / (1 + waterLevel/2_000_000)`**，不是指数；`waterLevel` 的单位是 10⁹ kg/点，n=7 时 `2×10⁶` 对应约 **1043 m 水深** [推导：1 m 水深 = 0.001·area·1000/10⁹ = 1917.5 单位]，即千米级水深才把热容从岩石 700 过渡到水 4184。数字上还算合理，但和下面热导率用的是两把尺（见下）。
- `pointMass = 1.917×10⁹ m² × 0.1 m × 5513 kg/m³ = 1.057×10¹² kg` → 陆地热容 7.40×10¹⁴ J/K、水 4.42×10¹⁵ J/K [推导]。注释里作者自嘲 "assume each point is 0.72m thick??"（`planet.zig:710`）。
- 预计算循环按 `[start,end)` 分块（`planet.zig:743-747`），而热传导要读**邻居的** `heatCapacityCache[neighbourIndex]`（`planet.zig:787`）：跨块邻居的缓存可能还是上一 tick 的值，首 tick 甚至是 arena 里未初始化的垃圾 [推断]——与下文 §4 的写竞争同源的读竞争。

**热导率混合**（`planet.zig:754-757, 767-768`）：

```zig
const thermalConductivityMultiplier = 10.0; // real world thermal conductivity is too low for a game
const groundThermalConductivity: f32 = 1 * thermalConductivityMultiplier;    // 10 W/(m·K)
const waterThermalConductivity: f32 = 0.6089 * thermalConductivityMultiplier; // 6.089
const thermalConductivity = exp(-waterLevel / 2) * (ground - water) + water;
```

同样走 `approxExp` ⇒ 权重 `1/(1 + waterLevel/2)`；`waterLevel` 是 10⁹ kg 单位，**`waterLevel=2` 就只剩一半**，而 2 个单位 ≈ 1 mm 水深 [推导]——也就是说**只要有点水（毫米级）热导率就立即塌到水/冰的值**，与热容用 `/2_000_000` 的尺度差了 10⁶。这是"单位不统一"最典型的例子：热容按 10⁹ kg 量纲混，热导率按"深度米"直觉混。

**传导循环**（`planet.zig:771-794`，精简）：

```zig
for (self.getNeighbours(i)) |neighbourIndex| {
    const dT = self.temperature[neighbourIndex] - temp;
    if (dT < 0) {                                     // 邻居更冷：自己向邻居传热
        const qx = -thermalConductivity * dT / meanDistance;      // W/m²（dT<0 ⇒ qx>0）
        const heatTransfer = qx * meanPointAreaTime;              // J
        const neighbourHeatCapacity = heatCapacityCache[neighbourIndex];
        const temperatureGain = heatTransfer / neighbourHeatCapacity; // K（邻居的温升）
        newTemp[neighbourIndex] += temperatureGain;               // 跨块散射写！
        totalTemperatureGain -= temperatureGain;                  // 自己的温降（但用邻居的热容算出的 K）
    }
}
```

设计要点与问题：

1. **单向处理**：只在 `dT < 0`（邻居更冷）时传热，热→冷、冷端不重复算，这点是对的（每条边恰好由热端算一次）。
2. **能量不守恒**：自己减去的 `temperatureGain` 用的是**邻居的热容**（注释"it is assumed neighbours are made of the exact same materials"），而自己的真实热容是 `heatCapacityCache[i]`；水陆交界处同一份热量在两格换算出的温差不同 ⇒ 跨材料边界不守恒 [推断]。物理正确的写法是 `ΔE = k·A·(T_j − T_i)/d·dt`，`ΔT_i = −ΔE/C_i`、`ΔT_j = +ΔE/C_j`（各除自己的 C）。
3. **用统一平均距离**：`meanDistance = sqrt(meanPointArea)`（`planet.zig:736`）≈ 43.8 km，而实际相邻顶点弦长约 43.8 km 上下浮动，量级一致（作者注释也提到"a little lower"，`planet.zig:734-735`）。
4. **量级判断（[推导]）**：单邻居单 tick 传热引起的温差比例 `k·A·dt/(d·C) = 10×1.917×10⁹×712.8/(4.379×10⁴×7.40×10¹⁴) ≈ 4.2×10⁻⁷`；6 邻居合计弛豫时间约 3.9×10⁵ tick（约 3.6 小时真实时间、~90 个游戏日）。物理扩散系数 `α = k/(ρc) = 10/(5513×700) = 2.6×10⁻⁶ m²/s`，扩散过 44 km 网格要 ~10¹⁴ s 量级——**作者乘了 10 倍热导率仍然完全不足以让陆地热传导在游戏时长内可见**；实际温度分布几乎全靠太阳辐射/辐射冷却，传导只起微弱抹平作用 [推导]。若想让它"可玩"，要么用更粗网格、要么把 multiplier 提到 10³~10⁴ 量级、要么改用显式"目标温度松弛"。

**稳定性**：显式欧拉 + 上述系数，稳定条件是 `6k·dt/(d·C/A) < 1`，即 `dt < 1/(6×5.9×10⁻¹⁰) ≈ 2.8×10⁸ s`——默认永远稳定；真正限制步长的是辐射项（§2.5、§2.14）。

**粗路径（低精度分支）**：当 `dt ≥ planetRotationTime/4`（21600 s，即 `timeScale ≳ 6.5×10⁵`）时走 `planet.zig:828-879`：**不做传导**、日照系数换成 `solarCoeff = 1 − |normVert.z()|`（用纬度近似全天平均，`planet.zig:849`，注释承认"除以 2 了吧事"）、辐射损失减去量除以 `heatCapacity / 1.75`（`planet.zig:874`）作为经验补偿。这条分支是给超大时间倍率"至少别崩"的权宜路径。

### 2.4 日照项

精确分支（`planet.zig:796-808`）：

```zig
const solarCoeff = @max(0, normVert.dot(solarVector) / normVert.length()); // = max(0, cosθ)
const heatTransfer = options.solarConstant * solarCoeff * meanPointAreaTime; // J
const temperatureGain = heatTransfer / heatCapacity;                         // K
totalTemperatureGain += temperatureGain;
```

- `normVert = self.transformedPoints[i].norm()`（`planet.zig:763`）只是方向，用了被海拔夸张 10 倍的显示点，方向不变，OK。
- 没有反照率（`TODO: albedo`，`planet.zig:805`）、没有大气路径衰减、没有昼夜累积——`solarCoeff` 用每 tick 固定太阳向量瞬时计算。默认 tick 内太阳走 2.97°，30 tick/游戏日 [推导：86400/712.8≈121 tick/日]，积分精度尚可。
- 赤道正午最大：`ΔT = 1361×1×1.917×10⁹×712.8/7.40×10¹⁴ = 2.51 K/tick`（陆地）/ `0.42 K/tick`（水）[推导]。全球、全天平均的入射为 `S/4 = 340.25 W/m²`。

### 2.5 Stefan-Boltzmann 辐射 + 温室项

精确分支（`planet.zig:810-825`）：

```zig
const stefanBoltzmannConstant = 0.00000005670374; // σ = 5.670374e-8 W/(m²·K⁴)
const emissivity = 0.93;                          // 水 0.96、石灰岩 0.92 之间
const radiantEmittance = σ * temp⁴ * emissivity;  // W/m²
const h2o = self.waterVaporMass[i] / meanPointArea;               // 设计意图 kg/m²
const co2 = self.averageCarbonDioxideMass / meanPointArea;        // 同上（全局均值）
const greenhouseEffect = @min(radiantEmittance * 0.9,
    (h2o * 4 + co2 * 40) * @log(radiantEmittance) * 64000);
const heatTransfer = (radiantEmittance - greenhouseEffect) * meanPointAreaTime;
totalTemperatureGain -= heatTransfer / heatCapacity;
```

- 物理主干正确：σ 取值精确（5.670374×10⁻⁸），四次方按 `temp*temp*temp*temp` 手写，发射率取 0.93；朝上辐射损失换温降。
- **温室项量纲错**：`waterVaporMass` 单位是 10⁹ kg，除以 `meanPointArea`(m²) 得到的是 **10⁹ kg/m²**，不是 kg/m²（差 10⁹ 倍）；`averageCarbonDioxideMass` 同。代入默认值 [推导]：T=293.15 K 时 `E = 389.5 W/m²`、`ln E = 5.965`、`co2` 面密度（代码单位）= 0.006×5.15×10⁹/163842/1.917×10⁹ = 9.8×10⁻⁸；温室 = `9.8×10⁻⁸×40×5.965×64000 ≈ 1.5 W/m²`；即使水汽饱和（293 K 时 `getEquilibriumVaporMasses` 约 398 单位 [推导]，面密度 2.07×10⁻⁷）也只贡献 `2.07×10⁻⁷×4×5.965×64000 ≈ 0.32 W/m²`。合计约 **2 W/m²（< 0.5% E）**——**按现有代码，温室效应几乎为零**。
- 反证：若把 10⁹ 因子补上，`(h2o*4 + co2*40)*…` 在饱和水汽下会飙到 ~10⁹ W/m²，被 `@min(0.9E, …)` 截到 0.9E，只剩 0.1E 辐射 ⇒ 平衡温度 `T = (S/4/(0.1σε))^{1/4} ≈ 504 K` [推导]——又变成失控热室。也就是说作者公式的"意图尺度"与"实际数值"差了 9 个数量级，现状之所以没炸是因为温室≈0。
- **平衡态**：无温室时全球平均 `T_eq = (S/(4σε))^{1/4} = (340.25/(5.670374×10⁻⁸×0.93))^{1/4} ≈ 283.4 K`（10.3°C）[推导]。`PlayState.init` 把初始温度硬设为 293.15 K（`play.zig:219-221`，注释"Temperature difference breaks the start of the game for some reason / TODO: fix the bug"），在 293 K 时净辐射亏损约 `(389.5−340.25)=49 W/m²`；对陆地 `ΔT ≈ −0.09 K/tick` ⇒ 约 110 tick（~3.7 s 真实时间、约 1 游戏日）从 293 K 漂到 283 K 附近 [推导]。这也解释了为什么作者生成时另写的初始温度公式 `(1-|z|)*55+273.15-25`（`planet.zig:362`，赤道 303 K、两极 248 K）反而导致"开局就崩"，只好在 `PlayState.init` 里统一抹平到 293.15 K（`play.zig:221`）。
- 性能细节：`@log(radiantEmittance)` 每点每 tick 一次，标量、未向量化；`temp⁴` 用乘法而非 `std.math.pow`，正确省事。

### 2.6 温度模拟的调度与交换

`simulateTemperature(self, loop, options, start, end)`（`planet.zig:716-880`）是分块并行函数，每个分块里第 742-748 行预计算 `heatCapacityCache[start..end]`，然后按 `simulatePrecisely = dt < options.planetRotationTime / 4`（`planet.zig:752`，注意用的不是 `dt_game`？——这里 `dt` 已经是 `options.dt * options.timeScale` 的局部变量，第 730 行）走精确或平均分支。阶段结束后主线程 `std.mem.swap([]f32, &self.temperature, &self.newTemperature)`（`planet.zig:1491`），O(1) 互换切片头。对比 OpenCL 路径要求首尾连续区间（`planet.zig:884-887` 直接 `std.debug.panic("TODO")`），CPU 路径支持任意 `[start,end)`。

**温度分块调度**（`planet.zig:1471-1488`）：

```zig
var jobs: [32]*Job(void) = undefined;
const parallelness = @min(loop.getParallelCount(), jobs.len);
// 每个 i：start = pointCount / parallelness * i；最后一包收尾到 pointCount
const job = Job(void).create(loop) catch unreachable;
job.call(simulateTemperature, .{ self, loop, options, start, end }) catch unreachable;
jobs[i] = job;
// 逐个 jobs[i].wait()
```

因为温度主循环会 `newTemp[neighbourIndex] +=`（散射写），分块边界两侧的邻居会**同时被两个工作线程读改写**（见 §4.3 竞争清单）。这也是下文"如何改成 owner-computes"的动因。

### 2.7 沸腾与蒸发（SIMD 液态块）

`simulateWater`（`planet.zig:951-1184`）分三段：① 液态水 SIMD 循环（`dt < 21600` 时，`planet.zig:972-1021`）；② 水汽标量循环（`1036-1084`，含降水）；③ 风标量循环（`1088-1183`）。前置常量（`planet.zig:956-967`）：

```zig
const dt = options.dt * options.timeScale;                              // 712.8 s
const meanPointArea = self.getMeanPointArea();                           // 1.917e9 m²
const meanDistance = std.math.sqrt(meanPointArea);                       // 43.8 km
const meanDistanceKm = meanDistance / 1000;
const kmPerWaterMass = self.getKmPerWaterMass();                         // 5.215e-7 km / 10⁹kg
const shareFactor = @min(0.00002 * dt / (6 * numIterations), 1.0 / 7.0); // 默认 0.002376
const substanceDivider = self.getSubstanceDivider();                     // ≈6.88e-22
const meanAtmVolume = self.getMeanPointArea() * 12_000;                  // 对流层 12 km 体积
const evaporationAmt = 0.1 * meanPointArea * dt;                         // ≈1.37e11（代码质量单位）
```

（`getKmPerWaterMass` 推导见 `planet.zig:476-486`：`1/ρ / meanPointArea / 1000 × 10⁹`，即每点 10⁹ kg 水对应的水深 km；n=7 时 1 m 水深 = 1917.5 个质量单位 [推导]，UI 的 `Water Mass {:.1} kg` 把它乘 10⁹ 显示（`play.zig:1015`）。）

**沸腾**（`planet.zig:982-988`）：

```zig
const doBoiling = temp > @splat(373.15);
const boilingDiff = @min(mass, @splat(evaporationAmt));
const diff = @select(f32, doBoiling, boilingDiff, VECTOR_ZERO);
mass -= diff; vaporMassDiff += diff;
```

设计意图是"沸点以上以 0.1 kg/(m²·s) 的沸腾通量蒸发"，但 `0.1 × area × dt = 1.37×10¹¹` 是直接拿 kg 数去和 `mass`（10⁹ kg 单位）比：1 m 水深才 1917 单位，于是 **`@min(mass, …)` 永远取 `mass`，任何一格温度超过 100°C 就在一个 tick 内整列汽化** [推导]。这是"忘记除 10⁹"的单位事故，比蒸发公式更隐蔽（因为它只影响极端温度格）。

**蒸发到饱和**（`planet.zig:990-1005`）：

```zig
const RH = Planet.getRelativeHumidities(substanceDivider, temp, vaporMass); // 数组向量化
const hasSuitableHumidity = RH < 1.0;
const isLiquid = temp > 273.15;
const doEvaporation = @select(bool, hasSuitableHumidity, isLiquid, false);
const equilibriumMass = Planet.getEquilibriumVaporMasses(substanceDivider, temp);
const maxDiff = @max(equilibriumMass - vaporMass, VECTOR_ZERO);
const computedDiff = @min(maxDiff, mass);
const diff = @select(f32, doEvaporation, computedDiff, VECTOR_ZERO);
mass -= diff; vaporMassDiff += diff;
saveSimdVector(self.newWaterVaporMass, i, vaporMass + vaporMassDiff);
```

- 没有任何速率系数：**只要 RH<1、T>0°C 且格内有液态水，就一步补到饱和**（`maxDiff = eqMass − vaporMass` 全量拿走）。n=7、293 K 时饱和需 398 单位水汽；一格 1 m 深的水有 1917 单位 ⇒ 一个 tick 蒸发掉约 20.7% 的水柱，两个 tick 见底 [推导]。作者留了 `TODO: maxDiff = max until it reaches 100% humidity`（`planet.zig:997`）。
- 语义顺序：先沸腾后蒸发，沸腾量也记在 `vaporMassDiff`；**两条路都只写 `newWaterVaporMass`，而 `mass` 的减少留到最后 `saveSimdVector(self.newWaterMass, i, mass - massToRemove)`（`1019`）**。

### 2.8 液态水流动 `sendWater`（SIMD）

**调用侧**（`planet.zig:1007-1019`）：

```zig
const totalHeight = elevation + mass * @splat(kmPerWaterMass); // 水面上限高度 km
const shared = mass * @splat(shareFactor);                     // 每个邻居最多给出的份额
var massToRemove = @splat(0.0);
massToRemove += self.sendWater(self.getNeighbourSimd(indices, .ForwardLeft), indices, shared, totalHeight, kmPerWaterMass);
// ……其余 5 个方向同样累加
std.debug.assert(@reduce(.And, (mass - massToRemove) >= VECTOR_ZERO));
saveSimdVector(self.newWaterMass, i, mass - massToRemove);
```

**被调侧**（`sendWater`，`planet.zig:1337-1377`）：

```zig
// 逐 lane 收集目标的旧高程与旧水量（标量 gather，未向量化）
const targetTotalHeight = elevation + waterMass * @splat(kmPerWaterMass);
const doTransmit = totalHeight > targetTotalHeight;
const originalTransmitted = @min(shared, shared * (totalHeight - targetTotalHeight)
                                  / @splat(kmPerWaterMass) / @splat(2.0));
var transmitted = @select(f32, doTransmit, originalTransmitted, zero);
// 同一条 SIMD 向量里互为邻居的传输置 0，防止水凭空消失
for (@as([VECTOR_SIZE]usize, target), 0..) |target_elem, idx| {
    if (@reduce(.Or, origin == @splat(target_elem))) transmitted[idx] = 0;
}
// 散射写回共享 newWaterMass
inline while (i < VECTOR_SIZE) : (i += 1) self.newWaterMass[target[i]] += transmitted[i];
return transmitted;
```

物理含义：按水面高度差 `Δh` 把 `shared` 中的一个比例 `Δh/(kmPerWaterMass·2)` 传给更低的邻居，上限为 `shared`。稳定性：`massToRemove ≤ 6·shareFactor·mass`，`shareFactor` 被夹到 `≤1/7`（`planet.zig:963`）⇒ 最多流出 6/7，`assert` 保证非负。量级：默认 `shareFactor=0.002376`，每 tick 每方向最多流出当前质量的 0.24%，水要从 1 m 流到邻格需要几十个 tick [推导]——渲染上的"水位慢慢摊平"。

**三个结构性问题**（也是 §4 改写方案的核心）：

1. **读旧写新混用**：`sendWater` 读目标的 `self.waterMass`（旧缓冲，`1350`），却读本格的 `totalHeight` 来自 `elevation + mass`，其中 `mass` 是 boiling/evap 之后的**新**质量；目标高度却没用新值 ⇒ 同一 tick 的蒸发与流动用同一 tick 的水量不一致（轻微）。同时本格 `saveSimdVector(newWaterMass, i, mass - massToRemove)` 会把"此前已被其他格 `+=` 到 `newWaterMass[i]` 的水"覆盖——它之所以没丢，是因为 `mass` 是在本格循环开始时才从 `newWaterMass` 载入、且单线程按升序 i 推进：编号更小的格子先处理、写进来之前本格已载入，编号更大的格子后处理、写进来在覆盖之后，所以**单线程下顺序决定结果但水不丢；跨线程分块后就会丢**（另一个块可能在本块载入 mass 之后才 `+=` 进来，被 `saveSimdVector` 覆盖）。
2. **同向量掩码**：`origin == target_elem` 的判断把所有"向量块内互为邻居"的传输清零（`1362-1368`）。原因正是因为本块 `mass` 是批量载入的，块内互传会既减又加但 `newWaterMass` 只写一次会丢失入水。这个补丁只在"向量块内的邻接是少数"时损失小；n=7 时 6 邻居里大约有 1~2 个落在同一 8 元素向量块内，被清零后那部分水**本 tick 不流**，下一 tick 再看（非物理但稳定）[推导]。
3. **散射写竞争**：`self.newWaterMass[target[i]] += transmitted[i]`（`1373`）跨分块、跨线程无锁读改写——与温度同病。另外 SIMD 主循环的 `while (i < end - VECTOR_SIZE + 1)` 会漏掉每个分块末尾的 `(end-start) mod VECTOR_SIZE` 个点（n=7 最后 2 个点 163840/163841 永不参与液态流动与蒸发，`planet.zig:973`）[推导]。

### 2.9 相对湿度、Tetens comptime LUT 与理想气体

**理想气体部分压**（`getPartialPressure`，`planet.zig:1186-1194`；向量版 `1196-1223`）：

```zig
const k = 1.380649e-23;                                    // 玻尔兹曼常数
const waterPartialPressure = (mass * k * temperature) / substanceDivider; // Pa
```

`substanceDivider`（`planet.zig:1324-1335`）= `meanAtmVolume × 18.015 / 10¹² / NA`，其中 `meanAtmVolume = meanPointArea × 12_000`（m³）。它把"质量（10⁹ kg=10¹² g）→ 摩尔数（÷18.015）→ 分子数（÷NA）→ 再除以方程里的 N"全部折叠成一个系数，因此 `P = N·k·T/V` 的量纲自洽、结果就是帕斯卡。以 293 K 饱和水汽（398 单位）检验：`P = 398×1.380649×10⁻²³×293.15/6.88×10⁻²² ≈ 2343 Pa`，与 Tetens 公式算出的 2338 Pa 吻合（差 <1%，来自饱和质量公式的四舍五入）[推导]。这部分是源码里物理量纲最干净的一段。注意向量版因 Zig 当时不支持向量 `@floatCast`，作者手写 `inline while` 逐 lane 转 f64 再算（`planet.zig:1203-1219`，留了两个 TODO 质疑是否值得）。

**Tetens 公式与编译期查找表**（`planet.zig:1240-1282`）：

```zig
fn getEquilibriumVaporPressure_Unoptimized(temperature: f32) f32 {
    return 0.61078 * @exp(17.27 * (temperature - 273.15) / (temperature + 237.3 - 273.15)) * 1000;
}
const equilibriumVaporPressures = blk: {            // comptime 块
    const from = 0.0; const to = 1000.0; const step = 1.0;
    const arrayLength = @as(usize, @intFromFloat((to - from) / step)); // 1000 项
    var values: [arrayLength]f32 = undefined;
    @setEvalBranchQuota(arrayLength * 10);
    var x: f32 = from;
    while (x < to) : (x += step) {
        const idx = @as(usize, @intFromFloat(x / step));
        values[idx] = getEquilibriumVaporPressure_Unoptimized(x);
        if (std.math.isInf(values[idx])) { values[idx] = 0; }   // 精度错误兜底
    }
    break :blk values;
};
pub inline fn getEquilibriumVaporPressure(temperature: f32) f32 {
    if (temperature >= 999 or temperature <= 0 or std.math.isNan(temperature))
        return getEquilibriumVaporPressure_Unoptimized(temperature);
    const idx = @as(u32, @intFromFloat(temperature));
    return lerp(equilibriumVaporPressures[idx], equilibriumVaporPressures[idx + 1], @rem(temperature, 1));
}
```

- Tetens 原式：`e_s(kPa) = 0.61078·exp(17.27·T'/(T'+237.3))`，T' 为摄氏温度；代码乘 1000 转 Pa，正确。
- 表 0–1000 K、步长 1 K、整数索引线性插值；越界（≤0、≥999、NaN）回退到未优化的 `exp` 版本。`isInf` 兜底处理的是 T 很小（0–~40 K 区间）时 `exp` 溢出成 inf 的项（置 0）——但那也会把该区间插值成"0 到 0"，好在正常游戏温度（200–500 K）不会碰到 [推导：T=0 K 时指数 ≈ +131.6 溢出；T=36 K 时指数 4145 溢出；T≈50 K 时指数 17.27×50/13.85≈62 仍未溢出]。
- **SIMD 上的妥协**：`getEquilibriumVaporPressures(temperature: SimdVector)`（`planet.zig:1285-1292`）注释写 "implemented quite naively as indexing isn't easily parallelizable"，只能逐 lane 调标量查表再拼成 f64 向量；随后 `getRelativeHumidities`（`1310-1321`）把 f64 结果逐 lane 转回 f32。**所谓"SIMD 水循环"里最贵的一步（每点一次 LUT 插值 + 二分条件）其实是标量展开的**，只有理想气体乘法那一步是向量化。若要真向量化，可用 `@gather`/显式 LUT gather 指令，或改为多项式近似。
- `getEquilibriumVaporMasses`（`1294-1304`）：把 `e_s` 反解成质量 `m = e_s·substanceDivider/(T·k)`，与 `getPartialPressure` 互为逆运算。

### 2.10 降水、rainfall 与相对湿度

`simulateWater` 第二段标量循环（`planet.zig:1036-1084`）：

```zig
i = start;
while (i < end) : (i += 1) {
    const mass = self.newWaterVaporMass[i];
    const T = self.temperature[i];                                // TODO: separate air temperature?
    self.rainfall[i] = @max(0, self.rainfall[i] * (1.0 - dt / 86400.0));   // 每天衰减 e⁻¹ 量级？其实是 1−dt/86400
    // (被 if(false) 关闭的气压梯度力，见 §2.11)
    std.debug.assert(self.newWaterVaporMass[i] >= 0);
    // Rainfall
    const RH = Planet.getRelativeHumidity(substanceDivider, T, mass);
    if (RH > 0.95 and T < 373.15) {
        if (self.newWaterMass[i] * kmPerWaterMass + self.elevation[i] - self.radius < 15) { // 云不超过 15km
            const diff = @min(mass, 0.5 * dt * mass / 100000.0);
            self.newWaterMass[i] += diff;
            self.newWaterVaporMass[i] -= diff;
            self.rainfall[i] += diff / dt * 86400;
        }
    }
}
```

- **降水速率**：每秒回收 `0.5/100000 = 5×10⁻⁶` 比例，tick 比例 `0.5×712.8/100000 = 0.00356`（约 0.36%/tick）[推导]；`rainfall` 每次加 `diff/dt×86400`（折算成"每天的质量"），每 tick 乘 `(1 − dt/86400)` 衰减——时间常数 `1/(dt/86400)=121 tick ≈ 1 游戏日`。
- `rainfall` 的单位是"该点每天降下的 10⁹kg 数"；叠加 `kmPerWaterMass` 后就是 km/日（`terrain.fs:153` 注释 `waterKm`）。饱和水汽 398 单位、每 tick 降水 `1.42` 单位 → 稳态 `rainfall ≈ 1.42×121.25/0.00825 ≈ 20,900`（单位·tick 记账）→ 折合 `0.0109 km/日` ≈ 10.9 m/日——比地球极端暴雨（~1.8 m/日）高一个量级 [推导]；而行星尺度上这是"饱和空气就地倾盆"的效果。视图 `clamp(waterKm / 0.03)` 把满色定在 30 m/日（`terrain.fs:154`），故典型降雨最多显示到约 0.36 亮度。
- **云高限制**用 `elevation - radius`（未夸张的真实海拔）+ 液态水深，阈值 15 km；`T < 373.15` 排除沸腾区。
- 与蒸发的关系：蒸发在 SIMD 循环里把 `newWaterVaporMass` 一步推到饱和（RH=1），紧接着这一段的 `RH` 读的正是**更新后的** `newWaterVaporMass`，于是只要 `RH` 原本被推到 >0.95（注意蒸发精确推到 1.0，而非 0.95）——条件 `RH > 0.95` 几乎总成立！这意味着 **蒸发→饱和→立即降水** 会在同一 tick 内发生：tick 内先补到 100% 再回收 0.36% 作为雨落回地面，水汽稳定在略低于饱和的位置，同时 `rainfall` 被不断喂到高值 [推导]。这解释了很多格会出现"刚蒸发就下雨"的平衡态。
- 另外 `self.newWaterMass[i] += diff`（第 1078 行）在并行分块下只写自己 `i`，无跨块竞争，但它是在液态 SIMD 循环对 `newWaterMass` 做散射写之后发生的——跨线程时与别的块写入本格叠加，顺序不定（竞争仍存在，只是同为 `+=` 而非覆盖，丢更新概率较低）。

### 2.11 风：科里奥利、阻力与水汽平流

风的标量循环（`planet.zig:1086-1183`）里，**气压梯度力整段被 `if (false)` 关掉**（`planet.zig:1043-1065`，连带 `tangentVectors` 数组 `1026-1033` 成为死代码），实际生效的只有三件事：

1. **科里奥利项**（`planet.zig:1100-1109`）：`spinRate = (1/planetRotationTime)·2π·radius/500000`（默认 `7.272×10⁻⁷`，`1094`），`latitude = acos(vert.z())`，若 >π/2 取负（`1103-1106`），然后 `velocity.x += spinRate·2·sin(latitude)·dt`（`1108`）。注意：这里 `latitude` 实际是余纬转成的"绝对纬度"（北半球 acos(z)∈[0,π/2] 本身就是纬度；南半球 acos(z)>π/2 取负得到负纬度），`sin` 的符号在北半球正、南半球负，方向物理上大致正确（北半球向东偏）；但它的实现是**恒定给 x 分量加固定的东向加速度**，而不是 `−2Ω×v`（真科里奥利依赖速度方向），所以无论风朝哪吹都朝 +x 推。默认单 tick 增量 `7.272×10⁻⁷×2×712.8 = 1.037×10⁻³ km/s`。
2. **阻力 + 速度衰减**（`planet.zig:1111-1120, 1179`）：
   ```zig
   const velocityN = velocity.length() * 10;          // 把 km/s 换成 m/s 的数量级
   const dragCoeff = 1.55;
   const area = meanPointArea / 1000 * @max(0.1, (self.elevation[i] - self.radius) / 10);
   const dragForce = 0.5 * velocityN * velocityN * dragCoeff * area / meanPointArea;
   velocity = velocity.sub(velocity.norm().scale(clamp(dragForce * dt, 0, velocityN / 20)));
   ...
   velocity = velocity.scale(airSpeedMult);           // airSpeedMult = 1 − airViscosity (≈0.999982)
   ```
   - `airViscosity = 2.791×10⁻⁷ × (293.15)^{0.7355}`（`1092`，空气黏度公式，单位 Pa·s ≈ 1.8×10⁻⁵）被直接当无量纲"每 tick 衰减比例"用：`1 − 1.8×10⁻⁵` 每 tick，物理上不是空气阻力而是数值阻尼，但量级小，影响可忽略 [推断]。
   - 阻力项形如 `½·v²·Cd·(A/A_点)`，其中 `area/meanPointArea = 10⁻⁴·max(0.1, h/10)`（海平面 10⁻⁵、海拔 20 km 处 2×10⁻⁴）。令科里奥利增量 = 阻力减量求平衡（赤道、海平面）：`0.5×vN²×1.55×10⁻⁴×dt = 1.037×10⁻³` ⇒ `vN ≈ 0.137 m/s` ⇒ `v ≈ 0.0137 km/s ≈ 49 km/h`（约 13.7 m/s）[推导]。**玩家看到的风速永远收敛到约 49 km/h 东向**（高海拔因面积项增大更小，约 11 km/h [推导]），风速视图里有效值约 0.25（见 §6.6）。
3. **水汽平流**（`planet.zig:1122-1177`）：
   - 先算切平面基：`right = normalize(transformedPoint × back) * 0.1`、`up = normalize(transformedPoint × right) * 0.1`（`1128-1131`，`back = Vec3.back()`），`appliedVelocity = (vx·dt, vy·dt, 0)`，超过 `meanDistanceKm` 就截断长度（`1122-1125`）；算出的 `targetPos` 被 `_ = targetPos` 丢弃（`1132-1133`），原先基于 `targetPos` 的按距离分摊的注释代码留在 `1135-1146`。
   - **"最右邻居"选择**（`1149-1162`）：对 6 个邻居做 `neighbourPos = self.vertices[neighbourIdx].sub(positionError)`，`dist = neighbourPos.distance(right)`，取最小者。这里 `right` 是模长约 0.1 的切向量，而邻居 `vertices` 是单位球点：`|v − r|² = 1 + 0.01 − 2 v·r`，最小等价于 `v·right` 最大，即**选取单位球上位置最对齐该切向的邻居**，近似"东侧邻居" [推导]。`positionError = right·err.x + up·err.y`（`1153`）用来把邻居位置偏移一点，补偿上一步的误差。
   - **水汽转移**：`share = self.waterVaporMass[i] / 4`（读**旧**水汽，`1164`），`newWaterVaporMass[rightmostNeighbour] += share; newWaterVaporMass[i] -= share`（`1165-1166`）——不管风速大小、方向，每 tick 固定把 25% 水汽推给"最右邻居"！`velocity` 只通过 `airPositionError`（`1170-1177`，`coeff=0.5` 指数平滑）间接影响下一 tick 的邻居选择。`airPositionError` 以 `targetError = (distanceError·right·neighbourPos, distanceError·up·neighbourPos)` 更新（`1172-1175`），单位混着"距离(km) × 点积(无量纲)"，而 `positionError` 又把它乘回 `right`(0.1 无量纲) 去偏移单位球点——量纲同样不对，但作为误差反馈能自洽 [推断]。
   - 效果：水汽平流退化为"固定向东、每 tick 1/4 指数扩散"的强混合，传播一个点约 4 个 tick；如果 `rightmostNeighbour` 恰是自己（某些点可能对齐方向相反），`-= share` 与 `+= share` 同址相互抵消（净零）[推断]。`airVelocity.y` 分量被科里奥利只加在 x 上、阻力只减不增，几乎永远是 0。

### 2.12 植被与 CO2/O2（`simulateVegetation`）

`planet.zig:1402-1452`，每 tick 以分块并行调用（`1584-1603`，条件写成 `timeScale < 100000 or true`，恒真）。**每个分块开头**重复做一次恒星光谱推导（`1409-1418`）：

```zig
const solarIrrCoeff = options.solarConstant * meanPointArea * @as(f32, @floatFromInt(self.vegetation.len)); // 总功率 W
const solarTemperature = std.math.pow(f32, solarIrrCoeff / σ, 1.0 / 8.0) * 4;
const maxWavelength = wienConstant / solarTemperature;     // 维恩常数 0.002897729 K·m
self.plantColorWavelength = maxWavelength * m_to_nm;       // m_to_nm = pow(10, 9) → 实际得 nm？见下
```

- 数值：`P = 1361×1.917×10⁹×163842 = 4.276×10¹⁷ W`；`(P/σ)^{1/8}×4 = 5149 K`；`λ = 2.897729×10⁻³/5149 = 562.8 nm` [推导]，写进 `plantColorWavelength`（类型 f32，默认 530，`planet.zig:163`），渲染端 `getWavelengthColor`（`utils.zig:271-306`）把它转成植被色（562.8 nm → 约 (0.74,1,0)·^0.8 的黄绿色）[推导]。`m_to_nm = pow(10, 9)` 起名/指数都有点歪（m 到 nm 是 10⁹ 没错），但 `maxWavelength` 单位是 m，乘 10⁹ 得 nm，结果正确。公式指数 `1/8 × 4 = ^0.5` 而非黑体总功率的 `1/4`，是作者拼凑的近似，巧合地落在太阳温度附近。
- **逐点更新**（`1422-1451`）：

```zig
const solarCoeff = @max(0, normVert.dot(solarVector) / normVert.length());
var newVegetation = self.vegetation[i];
newVegetation -= 0.0001 * dt * @as(f32, if (self.waterMass[i] >= 1_000_000) 1.0 else 0.0);  // 深水淹死（≈521 m 水深）
for (self.getNeighbours(i)) |neighbourIndex| {
    if (self.vegetation[neighbourIndex] < newVegetation)
        self.vegetation[neighbourIndex] += 0.000001 * dt * newVegetation;   // 向邻居扩散（写共享数组！）
}
newVegetation = clamp(newVegetation, 0, 1);
const gasMass = newVegetation * dt * 0.1 / meanPointArea;
const enoughCO2 = @floatFromInt(@intFromBool(self.averageCarbonDioxideMass > gasMass)) * solarCoeff;
self.averageCarbonDioxideMass -= gasMass * enoughCO2;
self.averageOxygenMass += gasMass * enoughCO2;
newVegetation -= (1 - enoughCO2) * dt * 0.00001;           // 缺光/缺 CO₂ 衰减
const tooHot = @floatFromInt(@intFromBool(self.temperature[i] > 273.15 + 80.0));
newVegetation -= tooHot * dt * 0.00001;
newVegetation = clamp(newVegetation, 0, 1);
self.vegetation[i] = newVegetation;
```

- **扩散**：`1e-6·dt = 7.13×10⁻⁴` 每 tick 每邻居（约 0.27%/日 量级？实际是每 tick 0.0007×邻居值）；只往比自己低的邻居写，**直接写共享 `vegetation`** 而不是双缓冲——与并行分块、渲染上传、兔子进食都存在数据竞争（§4.3）。
- **光合**：`gasMass = veg·dt·0.1/area` 默认 `= 3.75×10⁻⁸`（代码质量单位 10⁹ kg/点/tick）[推导]；`enoughCO2` 名字叫"够不够"，实为"CO₂ 够则等于 `solarCoeff`（连续 0..1），不够为 0"；全局 CO₂ 总库 `averageCO2Mass = 0.006×5.15×10⁹ = 3.09×10⁷` 单位，163,842 点全植被全日照每 tick 合计消耗 `0.006` 单位，耗尽需 `5×10⁹` tick ≈ 21 年真实时间 [推导]；O₂ 同步增加同量（`averageOxygenMass` 初值 1.08×10⁹ 单位，相对变化 10⁻⁸）。**CO₂/O₂ 与温室项（§2.5）几乎不联动、数量级上不可观测**，名义闭环而已（详见 §5.4）。
- **衰减/自持性**（[推导]）：在没有邻居"馈赠"的全覆盖草原上，每 tick 衰减 `(1−solarCoeff)×1e-5·dt = (1−solarCoeff)×0.00713`；一个游戏日 121 tick 中，白昼段（太阳照射半球的局部）`solarCoeff` 平均约 0.64，黑夜为 0 ⇒ 日均衰减 ≈ 0.5×(0.36×0.00713)+0.5×(0.00713) ≈ 0.0049/tick；邻居能给的最大补充是 6×1e-6·dt·1 = 0.00428/tick（且需 6 个邻居全为 1 且自己更低）。结论：**均匀植被（≤1）在现有参数下无法自持，会以约 0.5%/tick 速度衰减到 0**，除非玩家用工具手动播种（`play.zig:622-624` 把 `vegetation[selectedPoint] = 1`）；兔子啃食（`life.zig:102`）还会进一步消耗。这解释了为什么实际试玩中"种了才长、过一会没了"。
- `tooHot`：>353.15 K（80°C）再减 `1e-5·dt`。
- 植被同时是渲染的绿色权重（`terrain.fs:87` 的 `mix(土色, vegetationColor, vegetation)`）。

### 2.13 每步更新顺序与依赖图

`Planet.simulate`（`planet.zig:1454-1629`）固定顺序，**阶段间由主线程的 `wait()` 形成 barrier，各阶段内并行**：

| 序 | 条件 | 阶段 | 读 | 写 | 关键锚点 |
|---|---|---|---|---|---|
| 0 | 恒 | 拷贝并截 0 `newTemp` | `temperature` | `newTemperature` | `1461-1463` |
| 1 | 恒 | 温度（传导/日照/辐射+温室）→ `swap` | `temperature`, `transformedPoints`, `waterMass`, `waterVaporMass`, `averageCO2Mass` | `newTemperature`, `heatCapacityCache` | `1466-1491`；`716-880` |
| 2a | `dt < 15000` | `memcpy` 水/汽新缓冲 | `waterMass`, `waterVaporMass` | `newWaterMass`, `newWaterVaporMass` | `1499-1500` |
| 2b | `dt < 15000` | 液态水 SIMD（沸腾/蒸发/流向邻居） | `temperature`, `elevation`, `new*`（含邻居旧 `waterMass`） | `newWaterMass`, `newWaterVaporMass` | `1503-1518`；`951-1021` |
| 2c | 同上 | 水汽/降水/风（标量） | `temperature`, `newWaterVaporMass`, `waterVaporMass`, `vertices`, `transformedPoints` | `newWaterVaporMass`, `newWaterMass`, `rainfall`, `airVelocity`, `airPositionError` | `1036-1183` |
| 2d | 同上 | `swap` 水与汽 | — | — | `1521-1522` |
| 3 | `dt > 365×ns_per_day` | 地质（空块） | — | — | `1531` |
| 4 | `… and false` | 陨石（禁用） | — | — | `1533-1564` |
| 5 | `timeScale < 100000` | 持锁逐只 `lifeform.aiStep` | `temperature`, `waterMass`, `vegetation`, `transformedPoints`, `lifeforms` | `position/velocity/state/satiety`, `vegetation`（进食），`lifeforms`（增删） | `1566-1582`；`life.zig:72-231` |
| 6 | 恒（`or true`） | 植被 + CO₂/O₂ 交换 | `waterMass`, `temperature`, `vegetation`, `transformedPoints`, 全局 CO₂/O₂ | `vegetation`, `averageCO2Mass`, `averageOxygenMass`, `plantColorWavelength` | `1584-1603`；`1402-1452` |

依赖方向：温度 → 水/汽/风 → 生命 → 植被；植被和气体结果供下一 tick 的生命与渲染使用；天气不影响兔子（兔子只读温度、水、植被）。渲染线程（主线程）在任意时刻读 `temperature`（交换后的稳定切片）、`waterMass`、`waterVaporMass`、`rainfall`、`airVelocity`、`vegetation`、`transformedPoints`、`normals`——其中只有温度/水/汽享受双缓冲的"读稳定旧数组"，其余全部是原地写（§4.3）。

### 2.14 数值稳定性与量纲问题清单

| # | 位置 | 问题 | 后果 / 触发条件 |
|---|---|---|---|
| 1 | `planet.zig:768` | 热导率混合用 `approxExp(-waterLevel/2)`，与热容 `-waterLevel/2_000_000` 尺度差 10⁶ | 毫米级水即把热导率当水处理 [推导] |
| 2 | `planet.zig:787-792` | 传导扣自己热量时用邻居热容 | 水陆边界能量不守恒 [推断] |
| 3 | `planet.zig:817-821` | 温室项 `h2o/co2` 面密度少乘 10⁹ | 温室≈0.5%→退化为裸黑体，平衡 283 K；若"修正"则被 0.9E 截断→约 504 K 失控 [推导] |
| 4 | `planet.zig:967, 984` | 沸腾通量 0.1 kg/(m²·s) 未换算成 10⁹ kg 单位 | 任何格 T>373.15 一 tick 全部汽化 [推导] |
| 5 | `planet.zig:996-1004` | 蒸发无速率限制，一步补到饱和 | 1 m 水一格 20.7%/tick 蒸发 [推导] |
| 6 | `planet.zig:1072` + `996` | 蒸发推到 RH=1，降水阈值 RH>0.95 | 同 tick "蒸发→降水"自锁，降雨常年偏高 [推导] |
| 7 | `planet.zig:1092-1093` | 动力黏度 Pa·s 当无量纲衰减因子 | 量纲错但数值小，可忽略 [推断] |
| 8 | `planet.zig:1108` | 科里奥利只给 x 加恒加速度 | 风永远东向、与速度无关 [推导] |
| 9 | `planet.zig:1164-1166` | 水汽按 `旧质量/4` 推给"最右邻居"，与风速无关 | 1/4 指数混合、几乎与风脱钩 |
| 10 | `planet.zig:1149-1162` | 用单位球点 `vertices` 去比模长 0.1 的切向量 `right` | 实为"最对齐切向的邻居"，非距离最近；`positionError` 量纲混乱 [推断] |
| 11 | `planet.zig:1170-1177` | 误差反馈 `distanceError(km)×点积` 再乘 0.1 切基 | 数值在量级上勉强自洽，语义含混 [推断] |
| 12 | `planet.zig:1432-1436` | 植被扩散写共享数组（非双缓冲） | 并行写竞争、与渲染竞争 |
| 13 | `planet.zig:1440-1444` | 并行分块各自读改写全局 `f64` `averageCO2Mass/OxygenMass` | 丢更新 + 数据竞争；数值变化本身不可观测 |
| 14 | `planet.zig:873-874` | 粗路径辐射损失 `/ (heatCapacity/1.75)` 补偿 | 仅经验调参，无物理依据 |
| 15 | 辐射 Euler 稳定性（[推导]） | `T⁴` 显式积分：单 tick 温降 `= E(T)·A·dt/C`。默认 dt=712.8 s 时 0.72 K/tick 安全；当 `timeScale` 提到 ~10⁶ 以上，dt 线性放大，293 K 时 `ΔT ≈ 0.72·(dt/712.8)` K、673 K 时（E≈11 kW/m²）单 tick 可掉上千 K ⇒ `newTemp` 变负 → 下一 tick 头被截成 0 K → `radiantEmittance=0` → `@log(0) = −inf` → `greenhouseEffect = min(0, −inf) = −inf` → `heatTransfer = (0 − (−inf))·… = +inf` → `newTemp = +inf` → 下 tick `T=inf` → `inf * h2o` 若 h2o=0 得 `NaN`，全局污染 | 与 `planet.zig:687` 作者注释 "time scale greater than 40000 may result in lots of bugs" 及 `play.zig:1065-1067` 允许加到 2×10⁸ 呼应。触发条件：玩家把速度调过 ~10⁶× 且存在 >600 K 的格（例如刚用工具抬升/陨石遗留热区）[推断] |
| 16 | `planet.zig:695` | `approxExp` 断言 `x ≤ 0`；`x` 越负偏差越大（x=−25 时误差 10⁹ 倍） | 传热/热容都只传负值，正常；若 `waterLevel` 为负（异常）会触发断言 [推断] |
| 17 | `planet.zig:973` | SIMD 循环漏掉分块尾部余数 | n=7 最后 2 点（163842 mod 8 = 2）永不参与液态流/蒸发 [推导] |
| 18 | `planet.zig:1249-1266` | comptime LUT 对 T<~50 K 的指数溢出项置 0 | 仅极低温；若星球被冻结到 0–50 K 区间，e_s 表在 0–50 全 0，蒸发/降水得 0 而不是极小值，行为可接受 [推导] |

---
