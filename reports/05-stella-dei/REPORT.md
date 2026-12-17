# 05-stella-dei 深度调研报告：Stella Dei

## 0. 元信息与仓库速览

| 项 | 值 |
|---|---|
| 项目 / 仓库 | Stella Dei（GitHub `zenith391/Stella-Dei`，本地 remote 亦为此地址；README 的 clone 示例仍写 `PixelGuys/Stella-Dei`，`build.zig.zon` 包名 `stella-dei` 版本 `0.2.0`） |
| 本地路径 | `repos/05-stella-dei` |
| commit | `006940ad6bf31d7d7dac9188d3bd8f26521268c2`，2024-11-08T21:16:38+01:00，提交信息 `update zalgebra` |
| 许可证 | GPL-3.0（`LICENSE` 35KB；`zigmod.yml:3` 写 `GPL-3.0-or-later`；GitHub API 识别为 GPL-3.0） |
| 规模 | 527 个文件（不含 `.git`），磁盘约 160MB（含 `.git`）；`src/` 下 Zig 共 6033 行（含 `src/vendor/tracy.zig` 529 行），GLSL 12 个文件 589 行；大量 C/C++ 文件在 `deps/`（OpenGL 手写绑定 `gl3v3.zig` 5053 行、nanovg Zig 移植 2290+942+839 行、Tracy 0.8.2、miniaudio、OpenCL 头） |
| 语言占比 | 核心逻辑 100% Zig（要求 Zig `2024.5.0-mach` / `0.13.0-dev.351+64ef45eb0`，见 README），渲染 OpenGL + GLSL 330 |
| 维护状态 | GitHub 创建于 2021-10-26，`pushed_at` 2024-11-09，48 star / 1 fork / 7 open issues，未归档；本地历史被压成单个提交（无法回溯迭代）。itch.io 页面自述 "**highly experimental prototype**"，提供 Windows/Linux 可下载 demo（2026-12-17 抓取） |

一句话定位：受 SimEarth 启发的 3D 行星沙盒原型——在二十面体细分球面上做温度传导、水/水汽/降水/风、植被与兔子的连续物理模拟，并用 7 个"神迹工具"改动地形与水体；**尚无文明、国家、宗教、经济等 SimEarth 宏观玩法**，与 README 营销语中的 "civilizations" 差距很大。

## 1. 项目定位与架构总览

**设计目标**（综合 README、itch 描述与源码）：从一颗由 Perlin 噪声生成的球状行星出发，玩家用工具抬高/降低地形、放水/排水、种植物、放兔子，观察温度—蒸发—降雨—植被—草食动物的反馈；核心卖点是一个"物理合理但粗略"的行星气候模型，而非格子 WorldBox 式文明推演。

**目录职责**（均位于 `src/`）：

| 路径 | 职责 |
|---|---|
| `main.zig` | 入口、GLFW 窗口/上下文创建、`Game` 状态机、事件回调分发、渲染主循环、`updateLoop` 更新线程 |
| `loop.zig` | 自研无工作窃取的任务队列 `EventLoop` 与泛型 `Job(ResultType)` |
| `simulation/planet.zig` | 全部行星数据与物理：网格、邻居、温度、水、水汽、风、降水、植被、气体、并行调度、上传 GPU |
| `simulation/life.zig` | `Lifeform`（当前只有兔子）及其有限状态机 AI |
| `simulation/simulation.cl` | 温度模拟的 OpenCL 内核（`USE_OPENCL = false`，实际未启用） |
| `states/play.zig` | 主玩法状态：相机、工具、模拟调用、场景渲染、NanoVG UI、存档 |
| `states/main_menu.zig` / `game_intro.zig` / `splash_screen.zig` | 主菜单（实时旋转地球贴图）、开场字幕、资助/Logo 启动画面 |
| `renderer.zig` | 着色器程序、纹理/缓存、Framebuffer、NanoVG 生命周期 |
| `ui.zig` | 基于 NanoVG 的即时模式控件（按钮/工具按钮/窗口/文字） |
| `utils.zig` | 二十面体球网格生成 `IcosphereMesh`、立方体/四边形网格、波长→RGB |
| `perlin.zig` | 经典 Improved Perlin 噪声移植 + fbm + 3 层域扭曲 `noise()` |
| `ObjLoader.zig` / `audio.zig` | 简易 OBJ 加载（兔子模型）/ miniaudio 音乐管理 |
| `shaders/` | 6 组 GLSL（terrain/entity/skybox/sun/clouds/postprocess） |

**顶层依赖方向**：`main` → `states/*` → `simulation/planet` → `perlin`/`utils`/`loop`；`states/*` → `renderer` → `ui`(nanovg)。但边界并不干净：`planet.zig` 直接 `@import("gl")` 做 VAO/VBO 上传，`simulation` 依赖渲染层；`PlayState` 直接持有并操纵 `Planet` 的所有数组（做工具、保存、UI 读数）。

**一次典型运行的流程**：`main.main_wrap` 初始化 GLFW 与 OpenGL 4.0（失败回退 3.3，`main.zig:310-332`）→ `Renderer.init` 编译内嵌着色器 → `EventLoop.start` 启动 `floorPowerOfTwo(cpuCount)` 个工作线程（`loop.zig:153`）→ 把 `updateLoop` 作为 `Job` 丢到线程池（`main.zig:368-376`）→ 主线程进入渲染循环：`pollEvents` → `state.render` → `startUI/renderUI/endUI` → `swapBuffers`（`main.zig:381-393`）。`updateLoop` 以约 30Hz 调用 `state.update`（`main.zig:219-239`），`PlayState.update` 调用 `planet.simulate`，后者再向同一个线程池派发分块任务并等待。

## 2. 核心模拟循环与时间调度

### 2.1 双循环结构

- **更新循环**：`main.zig:219-239` 的 `updateLoop` 本身是线程池上的一个长期任务。它用 `std.time.Timer` 计时，在每次迭代末尾 `std.time.sleep((16666666 * 2) -| elapsed)`（即 33.33ms 的预算，约 30 次/秒）。`dt = dt * 0.9 + fullLoopTime * 0.1`（`main.zig:230`）做指数平滑；注意 `fullLoopTime` 取的是 `timer.read()` 在 sleep **之后**的读数（`main.zig:238`），所以它是包含睡眠的整轮耗时（≈33ms），而不是纯计算耗时。
- **渲染循环**：主线程 `glfw.swapInterval(1)` 垂直同步，每帧 `render(window)`，并从帧时间计算 `game.fps`（`main.zig:389-391`），供 UI 用。
- 模拟与渲染并发访问同一批 `Planet` 数组，没有统一锁；作者在 `planet.zig:468-470` 明说法线计算与上传之间的数据竞争"只有局部法线分量错乱，几乎看不出"。`PlayState.renderGameTime` 用于在模拟跟不上时平滑太阳角度（`play.zig:140-142, 430-432`）。

### 2.2 一帧内的模拟阶段顺序（`Planet.simulate`，`planet.zig:1454-1629`）

1. 把 `temperature` 拷入 `newTemperature`（取 `max(0, …)` 防负开尔文，`planet.zig:1461-1463`）。
2. **温度**：OpenCL 路径（`USE_OPENCL and clContext != null`，恒假）或 CPU 分块并行；完成后 `std.mem.swap` 交换 `temperature/newTemperature`（`planet.zig:1490-1491`）。
3. **水**：仅当 `dt < 15000`（秒）时执行；先 `@memcpy` 当前水/水汽到 `new*` 双缓冲，再分块并行跑 `simulateWater`（内部含液态水流动、水汽蒸发/凝结、风）；随后交换 `waterMass/newWaterMass`、`waterVaporMass/newWaterVaporMass`（`planet.zig:1493-1528`）。`numIterations` 固定为 1。
4. **地质**：空壳 `if (dt > 365 * std.time.ns_per_day) {}`（`planet.zig:1531`，且把秒与纳秒单位混比，恒不成立），无板块构造。
5. **陨石**：整段被 `and false` 禁用（`planet.zig:1533`）。
6. **生命**：`options.timeScale < 100000` 时持 `lifeformsLock` 顺序遍历调用 `lifeform.aiStep`；否则 TODO 全局化模拟（`planet.zig:1566-1582`）。
7. **植被**：始终执行（条件写作 `timeScale < 100000 or true`，`planet.zig:1584`），分块并行。

各阶段之间用 `jobs[i].wait()` 同步屏障；每个分块 = `Job(void).create(loop)` + `job.call(fn, .{self, options, start, end})`。

### 2.3 时间尺度

- `SimulationOptions`（`planet.zig:681-690`，`extern struct`）含 `dt`（真实帧时长）、`solarConstant`、`planetRotationTime`、`gameTime`、`timeScale`（默认 1，注释"大于 40000 可能出很多 bug"）、`solarVector`。所有阶段用 `dt = options.dt * options.timeScale` 作为"本步经过的游戏秒数"。
- `PlayState` 默认 `timeScale = 6 * s_per_hour = 21600`（游戏内 6 小时/现实秒，`play.zig:149`），`planetRotationTime = 86400`（一天），`solarConstant = 1361 W/m²`，`axialTilt = 0`（注释要修，`play.zig:131-135`）。UI 加速/减速每次 ±3 小时（`play.zig:1061-1068`），上限 2 亿；空格暂停（`play.zig:748-750`）。
- `gameTime` 的推进不是 `+= dt`，而是 `+= 实测本轮 simulate 耗时(秒) * timeScale`（`play.zig:693-696`），即模拟变慢时游戏时间也自动变慢；作者留 TODO 改用准确计时器。
- 分档近似：`dt < planetRotationTime/4` 走精确温度路径，否则走"平均太阳系数 `1-|z|`"的粗路径并额外把热容除以 1.75（`planet.zig:752, 828-879`）；`dt < 86400/4` 才做液态水流动（`planet.zig:972`）；`dt ≥ 15000` 完全跳过水体；`timeScale ≥ 100000` 跳过个体生命。设计意图是时间尺度跨地质/生物/文明三个量级，但目前只有前两档的半成品实现。

### 2.4 任务系统实现（`loop.zig`）

`EventLoop.workerLoop`（`loop.zig:163-181`）循环从 `std.DoublyLinkedList(Task)` 头取任务执行；无任务时按 8ms→50ms 自适应退避睡眠，取到任务则减半。`Job(ResultType)` 用闭包包装器把任意函数与参数装成 C 风格 `fn(?*anyopaque) void`，完成时写结果并置原子 `completed`（`loop.zig:37-78, 117-124`）；`get()` 轮询 `sleep(1000)`（1µs，`loop.zig:81-87`）；`then()` 支持单个后续通知。注意 `Job` 每次 `create` 都堆分配、参数 wrapper 也堆分配（`loop.zig:64-65`），`planet.zig:1471` 的 TODO 已承认应改用 `FixedBufferAllocator`。

**并发隐患（推断）**：`updateLoop` 占用 1 个工作线程；`simulate` 又提交 `parallelness = min(threads.len, 32)` 个分块任务并阻塞等待。由于 wait 线程本身是 worker，最后一个任务仍会被执行，不会死锁，但最坏情况近似串行一半、调度不均衡；且分块间对 `newTemperature[neighbour]`、`newWaterMass[target]`、`vegetation[neighbour]` 的读-改-写没有同步，存在写-写竞争，结果不可复现（详见第 8、12 章）。

## 3. 世界生成与环境模拟

### 3.1 网格与邻居

- 基础是 12 顶点 20 面的正二十面体（`utils.zig:7-24`），`IcosphereMesh.subdivide` 每细分一次把每条边中点归一化到球面，用 `AutoHashMap(IndexPair, GLuint)` 去重（`utils.zig:37-103`）。细分 `n` 次于 `n+1` 次 → 顶点数 `10·4^n+2`、三角面 `20·4^n`。`PlayState` 半径 5000km，Debug 6 级（40,962 点 / 81,920 面），Release 7 级（163,842 点 / 327,680 面，`play.zig:206-210`）；主菜单甚至 Debug 7 / Release 8（655,362 点，`main_menu.zig:50`）。半径 5000km ≈ 地球 6371km 的 78%，表面积约为地球 62%，7 级时每点均摊约 1917 km²（约 44km 间距）[推导，基于 `planet.zig:399-401` 的公式]。
- 渲染用网格按 8 个卦限拆成 8 个独立 EBO（按三角形重心符号归类，`utils.zig:137-179`），每个卦限一套 VAO。但 `renderNoUpload` 每帧 8 个 VAO 全画，**没有实际做视锥剔除**（`planet.zig:609-614`）。
- 水/大气层另生成一份不拆卦限的同级网格 `atmosphereMesh`（`planet.zig:242`），实际承担"水面/云层网格"。
- 邻居表 `verticesNeighbours: [][6]u32`（`planet.zig:177, 204-232`）：遍历三角形索引收集每个顶点的相邻顶点；数组初始化为 `i` 作为空哨兵（`planet.zig:211-217`），重复邻居去重。12 个原始二十面体顶点只有 5 个邻居，空槽保持自指。方向枚举 `Direction{ForwardLeft, BackwardLeft, Left, ForwardRight, BackwardRight, Right}`（`planet.zig:622-629`）对应这 6 个槽位——即"近似六边形网格 + 5/6 度顶点"的测地布局。

### 3.2 地形生成

`Planet.generate`（`planet.zig:238-405`）：由 64 位 seed 初始化 PRNG，`perlin.setSeed(random.int(u64))` 重排置换表（`perlin.zig:84-92`）；海平面 `radius + (rand-0.5)*10`，在 ±5km 内随机（`planet.zig:344`）。每个顶点归一化为单位球向量，取 `value = radius + perlin.noise(x*3+5, y*3+5, z*3+5) * min(radius/2, 15)`（`planet.zig:352-356`）——`perlin.noise` 是 3 层域扭曲 fbm（各 4 个八度、增益 0.5，`perlin.zig:45-67`），整体抬高幅度最多 ±15km，对比半径 5000km 非常平缓。初始温度 `(1-|z|)*55 + 273.15 - 25`（纬度余弦型，`planet.zig:362`），但 `PlayState.init` 随后把整颗行星温度强制写成 293.15K（`play.zig:219-221`，注释说初始温差会破坏开局）。
- 另有 `loadFromImage`（`planet.zig:407-436`）：把顶点经纬度做等距圆柱投影查 `assets/big-earth.png` 的 R 通道当高度（`elevation = radius + R*0.1 - 14.5`），用于主菜单的"类地球"展示；`PlayState` 中调用被 `if (false)` 关闭（`play.212-217`）。主菜单每帧还旋转网格（绕 Z 轴按毫秒时间，`main_menu.zig:122-123`）。

### 3.3 温度模型（`simulateTemperature`，`planet.zig:716-880`）

全部基于每点单值（无垂直大气分层，水汽只算总量），单位：温度 K、高程 km、质量 10⁹kg、面积 m²。逐步：

1. **热容**（`computeHeatCapacity`，`planet.zig:702-714`）：按水量指数混合地表/水比热 `cp = exp(-waterLevel/2e6)*(700-4184)+4184`，且水温 >273.15K 时水比热 4184、否则冰 2093；`pointMass = pointArea * 0.1m * 5513 kg/m³`；`heatCapacity = cp * pointMass`。`exp` 用 `approxExp(x)=1/(1-x)`（`x≤0`）近似省开销（`planet.zig:694-699`）。
2. **邻居热传导**（`planet.zig:773-794`）：仅当 `dT = T_neighbour - T < 0`（热量只从热流向冷）时，`q = -k*dT/meanDistance`（`meanDistance = sqrt(meanPointArea)`），`heatTransfer = q * meanPointArea * dt`，`temperatureGain = heatTransfer / heatCapacity[neighbor]`，加到 `newTemp[neighbor]` 并从本点总增量扣除。`k` 按水量在 0.6089 和 1 之间指数混合再乘 10 倍（作者注明现实导热太低，为游戏放大，`planet.zig:754-757, 768`）。注意这里用**邻居**热容折算（代码注释承认假设邻居材质相同，实际并非如此）。
3. **太阳辐射**（`planet.zig:797-808`）：`solarCoeff = max(0, dot(normVert, solarVector)/|normVert|)`；`heatTransfer = solarConstant * solarCoeff * pointArea * dt`，`ΔT = heatTransfer / heatCapacity`。`solarVector` 由 `gameTime/planetRotationTime` 算出的 `sunPhi` 在 XY 平面旋转，`sunTheta = π/2`（太阳在赤道面，`play.zig:612-614`）。
4. **长波辐射 + 温室**（`planet.zig:811-825`）：`E = σT⁴·0.93`（σ=5.670374e-8，发射率取水 0.96 与石灰岩 0.92 中间）；水汽/CO2 面密度 `h2o = waterVaporMass/pointArea`（kg/m² 量纲混乱，直接代入），`greenhouse = min(0.9E, (h2o*4 + co2*40) * ln(E) * 64000)`（作者自评 "very crude approximation"）；`ΔT_loss = (E - greenhouse)*pointArea*dt/heatCapacity`。
5. 快速路径（`dt ≥ 86400/4`）改用 `solarCoeff = 1-|z|` 并 `heatCapacity/1.75` 的经验修正（`planet.zig:828-879`）。

参数上这是"玩具物理"：传导 7 次邻居、显式欧拉、无潜热、无大气环流垂直结构、无反照率（TODO 在 `805`）。潜在不稳定：显式传热在 `dt` 大或热容小时可能震荡，作者用 double buffer 与 `max(0,·)` 兜底（`planet.zig:1462`）。

### 3.4 水循环与风（`simulateWater`，`planet.zig:951-1184`）

单位换算：`kmPerWaterMass = 1/(ρ·meanPointArea)/1000 * 1e9`（`planet.zig:476-486`），即每点 10⁹kg 水对应的水深 km；默认半径下约 0.01km/10⁹kg [推导]。水体模拟只在 `dt < 21600s` 时运行，内部按 `VECTOR_SIZE` 向量块处理（见第 8 章）：

- **沸腾**：`T>373.15K` 时把 `min(mass, 0.1*area*dt)` 转为水汽（`planet.zig:983-988`）。
- **蒸发**：用相对湿度 `RH = partialPressure/equilibriumVaporPressure`，`RH<1` 且 `T>273.15` 时蒸发至饱和：`diff = min(max(equilibriumMass - vaporMass, 0), mass)`（`planet.zig:992-1005`）。
- **液态水流动**（`planet.zig:1007-1019, 1337-1377`）：每个向量块取 `shared = mass * shareFactor`，`shareFactor = min(0.00002*dt/(6*numIterations), 1/7)`（显式稳定性限制，`planet.zig:963`）；向 6 个邻居各尝试 `transmitted = min(shared, shared*(totalHeight - targetTotalHeight)/kmPerWaterMass/2)`，仅当目标总水面更低；同一向量块内互为邻居的传输置零防止水凭空消失（`planet.zig:1362-1368`）；`totalHeight = elevation + mass*kmPerWaterMass`。这是"按水位差分配的显式径流"简化版，没有动量。
- **相对湿度与降水**（`planet.zig:1037-1083`）：水汽按理想气体定律 `P = m·k·T / substanceDivider` 折算（`getPartialPressure`，`1190-1194`，f64 防溢出），`substanceDivider = meanAtmVolume*18.015/1e12/NA`（`1324-1335`）；饱和蒸气压用 Tetens 公式 `0.61078*exp(17.27*T'/(T'+237.3))*1000`，**comptime 预计算**成 0–1000K 每 1K 一张 1000 项查找表再线性插值（`planet.zig:1249-1282`）——想让编译期算 exp 而手写的优化。降水条件：`RH>0.95`、`T<373.15`、水面/地面高度 <15km，凝结量 `diff = min(vaporMass, 0.5*dt*mass/100000)`，入 `newWaterMass` 并累计 `rainfall += diff/dt*86400`（按天归一），`rainfall` 每步按 `1 - dt/86400` 衰减（`planet.zig:1041, 1072-1082`）。
- **风**（`planet.zig:1086-1183`）：每点 `airVelocity` 为球面切平面上的二维速度（km/s），`airPositionError` 记录半拉格朗日平流的误差。气压梯度力代码存在但被 `if (false)` 关闭（`planet.zig:1043-1065`）；实际只有：科里奥利项 `+= spinRate*2*sin(lat)*dt`（`spinRate = 2π/planetRotationTime * radius/500000`，`planet.zig:1092, 1101-1109`）；空气阻力 `F_drag = ½·ρv²·Cd·A/area`（Cd=1.55，面积随高程增大，`planet.zig:1113-1120`）；把水汽按速度方向平流——取"最接近切平面右方向的邻居"作为平流目标，平分 1/4 水汽并更新 `airPositionError`（`planet.zig:1149-1177`）；每步 `velocity *= 1 - viscosity`（20°C 空气黏度，`planet.zig:1092-1093`）。
- 另有一个未使用的 `sendWaterVapor`（`planet.zig:1391-1400`）。

### 3.5 植被与气体（`simulateVegetation`，`planet.zig:1402-1452`）

- 先用斯特藩—玻尔兹曼 + 维恩位移反推"恒星温度"与植物最适吸收波长 `plantColorWavelength`（默认 530nm，`planet.zig:1411-1418`），写入 shader 的 `vegetationColor`（`play.zig:530`），实现"不同恒星光谱 → 不同植被颜色"的科幻细节。
- 每点：水太深（`waterMass ≥ 1e6`，即 ≥1km 水深量级）时衰减 0.0001·dt；若邻居植被比自己低则`+= 0.000001*dt*newVegetation`缓慢扩散（`planet.zig:1432-1436`）；光合作用按 `gasMass = newVegetation*dt*0.1/pointArea` 从全局 `averageCarbonDioxideMass` 扣 CO2 加等量 O2（仅在 CO2 足够且有阳光时）；过热（>353.15K）或光不足时衰减；最终 clamp 到 [0,1]。没有物种、降水/湿度对植被的影响、也没有新植被从 0 自发萌发（除工具/地球贴图直接置 1）。`vegetation` 同时是渲染的绿色混合因子（`terrain.fs:97-98`）。

### 3.6 大气成分

初始大气按地球质量 `5.15e18 kg` 乘体积分数 78.084% N2、20.946% O2、0.6% CO2 平摊到每点 `average*Mass`（`planet.zig:329-335`），之后**只有 CO2/O2 作为全局标量**随植被变化，N2 恒定；各点仅额外存水汽质量。总气压由理想气体定律合成（`getAirPressure`，`planet.zig:1231-1233`）。

## 4. 实体、AI 与任务系统

- **表示**：`Lifeform` 是 AoS 结构体存在 `std.ArrayListUnmanaged(Lifeform)` 中，分配自 `Planet.simulationArena`（`planet.zig:168-170, 1631-1636`）。字段：`position/velocity: Vec3`、`kind: enum{Rabbit}`、`state: union(enum){wander, go_to_point:Vec3, gestation:{since:f64}}`、`timeBorn`、**每个个体自带一个 `DefaultPrng`**、`sexualCriteria: f32`、`reproductionCooldown`、`genome: {gender}`（占位）、`satiety: f32 = 100`（`life.zig:10-50`）。没有 ID 池、句柄、组件或空间索引；唯一物种 Rabbit，网格为 `assets/rabbit/rabbit.obj`（`life.zig:52-66`）。
- **AI**（`Lifeform.aiStep`，`life.zig:72-231`）：纯有限状态机 + 硬阈值：
  - 每步先 `getNearestPointTo(position)`（**O(N) 线性扫全网格**，`planet.zig:667-679`，注释 TODO "add a BSP"）；`satiety -= dt*0.001`、`reproductionCooldown -= dt`。
  - 死亡条件（`life.zig:83-87`）：处于深水且温度>273.15（`waterMass>1` 即约 1km 深？阈值写死 1 但单位是 10⁹kg，疑似阈值偏松）、`T>333.15K`、饥饿 `satiety<10`、年龄 >10 游戏日。
  - `wander`：饿（<80）时若所在点 `vegetation>0.2` 就吃，`eaten=min(veg,(100-satiety)/100)`，`vegetation-=eaten`、`satiety+=eaten*100`；否则仅打日志（TODO 找食物）。太热（>303.15K）去邻居中最冷且非水点，太冷（<278.15K）去最热非水点，带 `random*1` 抖动。适中时遍历整张 `lifeforms` 找 100 单位内的成熟异性，按`吸引力(0.4~0.5) ≥ 对方sexualCriteria`后 1/100 概率怀孕（`other.state=.gestation`），失败则对方 `sexualCriteria += 0.05`（"被搭讪多了更挑剔"），自身冷却 3600s；否则在 400 内寻找低标准对象走近；都没找到就在 6 个邻居里随机挑非水点走。
  - `go_to_point`：以 0.02 系数朝目标方向给速度（注释 "3km/frame"），距离平方 <1000 切回 wander（`life.zig:180-187`）。
  - `gestation`：满 1 游戏日（86400s）生产 1 只幼体，1/6 概率母体死亡；`addLifeform` 后**立即 return**，因为 ArrayList 扩容会让 `self` 指针失效（`life.zig:188-206`）——这是原始内存管理下的真实陷阱。
  - 运动积分：把位置拉回球面（`|pos| < |point|` 时归位并清速度），否则施加重力 `-pos.norm()*0.015`，`position += velocity*dt`（`life.zig:209-217`）。
  - 死亡：线性查找自身索引后 `orderedRemove`（O(L) 移动，且注释解释为避免遍历中 swapRemove，`life.zig:219-230`）。
- **锁隐患（推断）**：`Planet.simulate` 在 `lifeformsLock` 内遍历 `aiStep`（`planet.zig:1570-1579`），而 `aiStep` 生产时调用 `addLifeform` 再次 `lock()` 同一非递归 `std.Thread.Mutex`（`planet.zig:1632`）→ 一旦兔子生育即自锁死。Beta 原型未暴露或未触发。
- **无**：需求系统、行为树/GOAP、任务分配、寻路（仅邻居一步游走）、群体行为、LOD 生命模拟（TODO 在 `planet.zig:1581`）。任务系统指的是 `loop.zig` 的 CPU 任务池，与实体任务无关。

## 5. 宏观系统

- 现有"宏观"只有**全局大气标量**（N2/O2/CO2 每点均值，`average*Mass`）与由太阳常数推导的**行星尺度植被颜色**；CO2/O2 与植被的光合耦合是最小的宏观-微观闭环（`planet.zig:1440-1444`）。
- **完全没有**：国家、文明、文化、宗教、经济、贸易、人口、政治、战斗、科技、情绪、健康系统；没有"可解锁神迹能力"的实现（仅有 7 个编辑器式工具与太阳能常数滑条）。HUD 只显示平均温度、UPS、`Year = gameTime/86400/365`（`play.zig:858-880`）。
- 现有"神迹工具"（`GameTool`，`play.zig:87-99, 616-653`）：`EmitWater`（左键按住向选中点加水，上限 25km/水深）、`DrainWater`（选中点及 6 邻居清零）、`PlaceVegetation`（置 1）、`PlaceLife`（放兔子，仅在 `mousePressed` 处理）、`RaiseTerrain`/`LowerTerrain`（选中点 ±0.4km、邻居 ±0.2km，限 ±20km）；另有调试按钮 Clear water / Deluge（`play.zig:655-677, 899-904`）与调试键 F3（信息面板/重载着色器）、F5（切换显示模式）、F6（自由相机）。
- 渲染层提供了 5 种数据视图（`Planet.DisplayMode`，`planet.zig:182-188`；`terrain.fs:118-153`）：Normal、Temperature（蓝→红 HSV 映射）、WaterVapor、WindMagnitude（速度双分量编码进 RG）、Rainfall——这是把"宏观环境模拟"可视化的最直接手段，可作为自研项目"数据地图模式"参考。

## 6. 关键数据模型与数据结构

### 6.1 `Planet`（`planet.zig:96-180`）——SoA + Arena + 双缓冲

| 字段 | 类型 / 单位 | 语义 |
|---|---|---|
| `mesh`, `atmosphereMesh` | `IcosphereMesh` | 地形网格（8 卦限 VAO）与水面/云网格；`mesh.vertices/indices` 保留 CPU 侧副本 |
| `vertices` | `[]Vec3` | 单位球面顶点方向（不随地形变形） |
| `transformedPoints` | `[]Vec3` | 按高程/10 倍夸张旋转后的世界坐标，供拾取、邻居/渲染定位 |
| `normals` | `[]Vec3` | 每 10 次上传后台重算的法线 |
| `verticesNeighbours` | `[][6]u32` | 测地邻接表，空槽自指 |
| `elevation` | `[]f32` km | 基准地形高程（不含水） |
| `waterMass` / `newWaterMass` | `[]f32` 10⁹kg | 液态水质量 / 双缓冲 |
| `waterVaporMass` / `newWaterVaporMass` | `[]f32` 10⁹kg | 对流层水汽 |
| `temperature` / `newTemperature` | `[]f32` K | 地表温度 / 双缓冲 |
| `heatCapacityCache` | `[]f32` J/K | 每步预计算热容 |
| `airVelocity` | `[]Vec2` km/s | 球面切向二维风 |
| `airPositionError` | `[]Vec2` km | 风平流半拉格朗日位置误差补偿 |
| `rainfall` | `[]f32` 任意 | 近期降水强度（可衰减显示量） |
| `vegetation` | `[]f32` [0,1] | 植被覆盖度，同时驱动渲染 |
| `averageNitrogenMass` 等 | `f64` 10⁹kg/点 | 全局大气成分均值 |
| `lifeforms` + `lifeformsLock` | `ArrayListUnmanaged(Lifeform)` | 实体列表 |
| `simulationArena` | `ArenaAllocator` | 承载上述全部模拟切片与实体，一次性释放 |
| `bufData` | `[]f32` 9×顶点数 | GPU 暂存：pos3+normal3+temp+water+veg |
| `clContext` | `?CLContext` | OpenCL 设备/缓冲（`USE_OPENCL=false`，实际总为 null） |
| `uploadNo`, `normalComputeJob`, `plantColorWavelength`, `nextMeteorite`, `seed`, `radius`, `numSubdivisions` | — | 运行状态 |

分配细节（`planet.zig:258-276`）：温度、水、水汽、新水/新汽、植被、高程用 `alignedAlloc(f32, VECTOR_ALIGN, numPoints)`（`VECTOR_ALIGN = @alignOf(SimdVector)`），其余普通 `alloc`——为 `@Vector` 对齐读写做准备。

### 6.2 其他关键结构

- `SimulationOptions` 为 `extern struct`（`planet.zig:681`），字段顺序刻意与 `simulation.cl:7-15` 的 C 结构体一致，供 OpenCL 直接按值传参；但后者注释写 `solarConstant, conductivity, ...`，与 Zig 侧字段并不完全一致，内核为过期实现。
- `IcosphereMesh`（`utils.zig:28-35`）：`vao:[8]`、`vbo`、`num_points`、`num_elements:[8]`、CPU 侧 `vertices:[]const f32`（xyz 交错）与 `indices:[]const GLuint`。
- `GameState` 为 tagged union（`main.zig:22-27`），`Game` 持有窗口、渲染器、事件循环、音频、`imgui_state: StringHashMap(UiComponentState)` 与 FPS。
- `UiComponentState` union（`ui.zig:10-30`）：按**名称字符串**为每个按钮/工具按钮/标签/窗口保存动画状态（颜色插值、按下、窗口拖动位置），是实现即时光标反馈的轻量"伪 ImGui"。

**内存估算**（n=7，163,842 点，[推导]）：每点约 14 个 f32（模拟量）+ 3×Vec3 + 6×u32 + 9 个 f32 上传缓冲 ≈ 152B，合计约 25MB，全部来自 arena，无碎片、无逐帧分配。

## 7. 架构范式与解耦机制

- **范式**：极简 OOP/过程式混合 + 编译期反射调度，**不是 ECS/Actor**。`Planet` 是巨型 struct，`PlayState` 也是；状态切换靠 `Game.setState(comptime NewState)` 用 `inline for (std.meta.fields(GameState))` 在编译期按类型匹配 union 字段（`main.zig:64-80`）。事件回调（鼠标/键盘/滚动）同样用 `inline for` + `@hasDecl` 做鸭子类型的编译期分发（`main.zig:110-186`），每个状态只要声明同名方法即可接收事件，省掉虚表/接口样板。
- **状态切换安全**：`deinitJob` 字段注释解释了 `setState → deinit → 栈失效` 的自噬问题（`main.zig:40-48, 98-101`）。
- **数据驱动/配置**：几乎为零。所有物理常数（σ、发射率、热容、蒸发系数、兔子寿命等）硬编码在 Zig 中；没有 JSON 规则表、脚本、Mod 加载或插件钩子。`assets/` 仅图片/音频/OBJ/字体；唯一"数据文件"是 `assets/big-earth.png`。
- **解耦程度**：模拟与状态层耦合（`PlayState` 直接改 `planet.elevation[i]` 等）；模拟与渲染层耦合（`Planet` 拥有 GL 资源与 `upload()`，`generate()` 内含 `gl.vertexAttribPointer`）；UI 用即时模式 + 外部状态表弱解耦。若移植到自己的引擎，需要把"网格/物理切片"与"GPU 缓冲/绘制"拆开。
- **平台/编译期配置**：`build.zig` 可选 Tracy（Debug 默认开，`build.zig:41-45`）、`builtin.mode == .Debug` 控制细分级别/跳过开场/主菜单地球贴图；`USE_OPENCL` 编译期开关。`@embedFile` 内嵌所有着色器（`renderer.zig:343-349`），同时 F3 支持热重载磁盘着色器（`renderer.zig:80-96`）。

## 8. 性能优化、并发与 GPU

**Zig 高性能手法（真实且值得学）**

1. **显式分配器分层**：主程序 `GeneralPurposeAllocator`（`main.zig:295-302`），行星全部模拟数据用 `ArenaAllocator` 一次性分配/释放；加载器/临时解析各自用 arena 或短命 list。另提供 `TracyAllocator` 包装（`tracy_allocator.zig`，main 中默认注释掉）。
2. **SoA + 对齐切片 + `@Vector`**：`VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4`（`planet.zig:25-31`），对齐分配，水模拟主循环以 `VECTOR_SIZE` 步进，用 `@splat`、`@select`、`@reduce`、`std.simd.iota` 写无分支向量代码（`planet.zig:970-1020`），并用 `loadSimdVector/saveSimdVector` 做指针重解释读写（`planet.zig:943-949`）。`getNeighbourSimd` 用 `comptime var` + `inline while` 展开标量收集邻居索引（`planet.zig:643-654`）。
3. **comptime 计算**：Tetens 蒸气压查找表在编译期用 `blk` 生成 1000 项数组（`planet.zig:1249-1266`，`@setEvalBranchQuota`）；`@embedFile` 着色器；`comptime name` 拼着色器路径；`inline for` 做类型分发。
4. **快速数学**：`@setFloatMode(.optimized)` 与 `@setRuntimeSafety(false)` 标注热循环（`planet.zig:441, 498-499, 509-510, 717-718`）；`approxExp` 替代 `exp`；线性插值查表替代 `exp`。
5. **双缓冲 + 指针交换**：`temperature/newTemperature`、`waterMass/newWaterMass` 每步 `std.mem.swap`（O(1)），避免整数组拷贝（虽然水汽/水仍先 memcpy 一次，`planet.zig:1499-1500`）。
6. **自研线程池 + 分块并行**：`simulateTemperature/Water/Vegetation` 按点数均分最多 32 块提交任务（`planet.zig:1472-1487, 1503-1518, 1587-1602`）；线程数取 `floorPowerOfTwo(cpuCount)`（`loop.zig:153`）；空闲退避睡眠 8→50ms（`loop.zig:165-178`）。
7. **增量/降频**：法线只在每 10 次 `upload` 且上一任务完成时后台重算（`planet.zig:523-527`）；CPU 侧 transformedPoints 每帧全量重算（TODO 只更新脏块，`planet.zig:534-536`）；每帧整块 VBO `bufferSubData` 重传（约 163k×6 f32 ≈ 3.9MB/帧[推导]），作者自注缓存局部性差。
8. **手写 OpenGL 绑定与 Tracy 帧/区域标注**：`deps/gl3v3.zig` 不依赖外部加载库；`tracy.ZoneN` 遍布生成/模拟/上传/渲染阶段（Tracy 实现 `src/vendor/tracy.zig`），可做真实瓶颈定位。

**渲染侧 GPU**：OpenGL 4.0 core（回退 3.3），全部在顶点/片元着色器。地形 shader 用噪声立方体贴图 + 抛物线视差 + 三平面（triplanar）法线混合（`terrain.fs:23-62`）弥补无高分辨率纹理；水面另用独立 icosphere 网格按水深位移并走 `cloudsProgram`（半透明 + 法线滚动，`clouds.fs:1-39, planet.zig:580-601`）；后处理 2 个 RGB16F 目标做高光提取 + 4 次乒乓高斯模糊 Bloom（`play.zig:336-392`, `renderer.zig:434-483`）；再叠加顶点/片元内的大气散射（10 点光线步进 opticalDepth/inscattering，Rayleigh 近似，`postprocess.fs:32-104`），并做曝光色调映射；太阳用远处 icosphere 网格（`play.zig:497-510`）；天空盒为立方体贴图。
**OpenCL 路线**：`simulateTemperature_OpenCL` + `simulation.cl` 已写好但 `USE_OPENCL = false`（`planet.zig:12`），且 Windows 上显式跳过（`planet.zig:308-317`），内核代码已过时（`const int temp = temperature[idx]` 把浮点数赋给 int，`simulation.cl:35`）。

**并发正确性短板（推断，详见第 12 章）**：双缓冲只解耦"读旧写新"，未避免多个分块写同一个 `newTemperature[neighbour]` / `newWaterMass[target]` / `newWaterVaporMass[rightmostNeighbour]` / `vegetation[neighbour]` 的写-写竞争；温度传导读 `temperature` 写 `newTemperature[邻居]`，跨块邻居会相互覆盖。因为没有任何原子或分区着色，结果会随线程调度波动，且与 `README` 的"确定性沙盒"期望相悖（虽然目前没有回放/多人需求）。此外 `EventLoop.events` 是非原子 `usize`（`loop.zig:139`），`Job.get` 以 1µs 自旋轮询。

## 9. 存档、序列化、数据驱动与 Mod

- **保存**（`play.zig:1073-1137`）：路径写死 `saves/abc/`；`metadata.json`（`format_version: u32 = 0`、`game_time`、`axial_tilt`、`solar_constant`、`planet_rotation_time`、`time_scale`、`radius`、`subdivisions`、`seed`）用 `std.json.stringify`（带缩进）；`planet.dat` 依次小端写 `elevation`、`temperature`、`vegetation`、`waterMass`、`waterVaporMass`、`airVelocity`(xy) 的 f32 位模式；注释说明顶点/索引可由 icosphere+seed 重建，**生命体未保存**（TODO `1134`），`rainfall`、`airPositionError`、`new*` 也未保存。保存由 Esc 菜单按钮置 `defer_saveGame` 后在 `update` 末尾执行。
- **读取**：无 `loadGame`，主菜单 "Load Planet" 是空回调（`main_menu.zig:189-193`），"Settings" 也是装饰（`195-199`）。
- **版本迁移/确定性/回放**：均无；`format_version` 预留但无分支。但"seed + 网格参数可重建静态几何，只存动态数组"的思路值得借鉴。
- **Mod/数据驱动**：无。物理参数、UI 文案、工具清单、资源路径全部硬编码；仅纹理/模型/音乐/字体可替换文件。

## 10. 表现层与交互/网络

- **窗口与输入**：GLFW 1280×720，`F11` 全屏切换（`main.zig:164-173`）；鼠标拖动右键绕球旋转相机（`play.zig:274-288`），滚轮缩放（`784-793`）；左键点选通过把鼠标 NDC 反投影成世界射线，再取射线在球面上一点与所有 `transformedPoints` 的最近点（O(N)，`play.zig:795-836`）；选中点高亮在 `terrain.fs:104-108` 按世界距离做蓝色混合。自由相机 F6 固定鼠标。
- **相机**：始终看向球心，相机位用"方向×距离"表示；目标点做 0.9/0.1 线性插值平滑（`play.zig:298-310`），距离限制 [radius+zNear, radius×5]；`getViewTarget` 依据距地高度把视线向行星切线偏移（`play.zig:435-455`）。
- **UI**：NanoVG 矢量渲染（Zig 移植，`deps/nanovg`），`ui.button` 以"悬停 + 抬起沿"判定点击（`ui.zig:32-71`），`ui.window` 可拖动标题栏，`ui.coloredLabel` 做文字悬停高亮；顶部工具栏 6 个图标按钮 + 1 个复用 `place-vegetation` 贴图/名称的"PlaceLife"（`play.zig:963-983`，重复的组件状态键是 bug 隐患）；底部状态栏显示平均温度（每帧随机采样 1000 点）、UPS、年份、时间、速度、暂停；F3 调试面板显示单点 17 项物理量（湿度、水汽 cm、气压 bar、CO2/O2 kg/m² 等，`play.zig:986-1046`）；Esc 暂停菜单有 Save/Exit。
- **音频**：miniaudio C 单文件（`deps/miniaudio.c`），`MusicManager` 随机选曲、播完 15–30s 静音后再播、暂停时压低音量（`audio.zig:86-169`, `play.zig:702-711`）。
- **网络/多人**：无任何网络代码；确定性也未实现。存档的固定 `saves/abc` 与无版本迁移暗示这是单人原型。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

**Must（核心收益高、落地不难）**

1. **测地二十面体网格 + 6 邻居表**——绕开球面经纬格子的极点畸变，天然等面积近似、邻接规则；落地：`IcosphereMesh` 细分 + `[6]u32` 自哨兵邻居表，方向枚举固定 6 槽（5 度顶点留自指）。来源 `utils.zig:66-103`、`planet.zig:204-232, 622-664`。代价：需处理 5 邻居顶点（遍历时跳自指）、球面视觉坐标换算（经纬度用于显示/贴图）。
2. **SoA + 对齐 + 双缓冲的元胞物理层**——一套数据布局同时承载热、水、植被、气体；落地：按点索引的 `f32[]` 切片、温度/水用 `new*` 缓冲并 O(1) 交换、热容等派生量每步缓存。来源 `planet.zig:258-276, 1454-1528`。代价：每步须防读写竞争（见避坑）。
3. **"最小可玩气候"公式包**——热容混合、邻居传导、太阳入射、Stefan-Boltzmann+粗糙温室、RH 蒸发、Tetens LUT、按高度差径流、简化风与降水，代码量约 600 行即可让玩家感到行星"活"；参数可按游戏可玩性缩放（传导×10）。来源 `planet.zig:702-1184`。代价：物理量纲混乱、需调参与稳定性限制（`shareFactor`、速度上限）。
4. **宏观—微观最小耦合**：每点植被与全局 CO2/O2 互换（`planet.zig:1440-1444`）+ 全局"恒星颜色"驱动植被色（`1411-1418`）——用极低成本制造"你影响整个星球"的反馈。
5. **自研线程池 + 按点分块任务**（`loop.zig`）用于把 O(N) 物理更新并行化；落地：泛型 `Job`、`EventLoop` 工作线程、自适应退避；注意任务提交不能依赖"等待线程不算占用"的假设。来源 `loop.zig:12-204`、`planet.zig:1472-1487`。代价：若改用 Rayon/线程池则须重写任务边界。
6. **数据视图模式**（Normal/Temperature/Vapor/Wind/Rainfall）——体验自查与玩家理解模拟的利器；落地：顶点属性附加通道 + shader 按 `displayMode` 分支换色。来源 `planet.zig:182-188`、`play.zig:527`、`terrain.fs:118-153`。
7. **"seed+网格参数重建几何，只存动态数组"的存档思路**（`play.zig:1073-1137`）——体积小、重建快；落地：JSON 元数据 + 小端 float 数组 + `format_version`。代价：需补全实体序列化与版本迁移，且改动生成算法会破坏旧档。

**Should（值得移植但需改造）**

8. **n=7 级别 16 万点 + 8 卦限 EBO 拆分**：为后续视锥剔除/LOD/分块更新留接口（当前未做剔除，`planet.zig:609-614`）。
9. **顶点属性布局复用**：pos+normal 静态、`extraData/water/veg` 动态分块 `bufferSubData`（`play.zig:383-395`），并预留"只更新脏块"（TODO `planet.zig:536`）。
10. **编译期反射状态机与事件分发**（`main.zig:64-186`）——替代接口样板，适合中小型游戏减少样板代码。代价：所有状态类型编译期可见，状态膨胀会拖慢编译。
11. **即时模式 UI + 名称键控状态表**（`ui.zig:10-208`）——NanoVG/类似库的轻量方案；正式项目建议换 Dear ImGui 以获得输入捕获、滚动、文本编辑（现版本按钮不拦截点击穿透）。
12. **法线/低优先级任务降频后台计算**（每 10 帧、非阻塞 completion 检查，`planet.zig:517-527`）——模式可迁移到任何"视觉效果不敏感"的数据。
13. **Tracy 区域剖析 + 自研 `TracyAllocator`**：在 Zig 项目里可直接复用 `src/vendor/tracy.zig` 与构建片段。

**Nice（概念有趣、按需）**

14. **视差+三平面+噪声立方体贴图**的低成本地表细节（`terrain.fs:29-62`）；**后处理大气散射**（`postprocess.fs:32-104`）；Bloom 两目标乒乓模糊（`play.zig:336-392`）。
15. **Tetens 表 comptime 生成**（`planet.zig:1249-1266`）：任何"纯函数查表"都可如此零运行时成本。
16. **维恩位移→植被色**（`planet.zig:1411-1418`）：营造不同恒星下生态差异的叙事性细节。
17. **"被搭讪后标准提高"的繁殖机制**（`life.zig:143-156`）：极简的个体行为记忆，可用于更一般的交配/交易谈判。

## 12. 避坑、失败教训与未竟之处

源码含 107 处 `TODO/FIXME/XXX` 类标记（`planet.zig` 39、`play.zig` 11、`life.zig` 5、`renderer.zig` 5 等），高频主题与可迁移教训：

1. **`TODO` 当设计提交**：温度、水汽、降水、地质、生命全局化、气象、产业结构大量核心逻辑未实现；`simulate` 中的空壳与 `if (false)`（`planet.zig:1043, 1531, 1533`）说明功能开关用死代码保留，易被误读。**不要照抄**：先设计好特性开关/数据驱动再上。
2. **并行写冲突**：`newTemp[neighbour] +=`、`newWaterMass[target] +=`、`newWaterVaporMass[rightmostNeighbour] +=`、`vegetation[neighbour] +=` 在分块任务间无同步（`planet.zig:791, 1373, 1165, 1434`），且 `Planet.upload` 与模拟并发读写同一数组被注释合理化为"几乎看不出"（`planet.zig:468-470`）。自研时应采用 **分区（owner-computes）+ 边界 halo 缓冲** 或**双缓冲只写自己索引**（把邻居增量写进各块私有累加器后归约），否则不具确定性。
3. **O(N) 最近点**：`getNearestPointTo` 线性扫描（`planet.zig:667-679`）被每只兔子每 tick 调用（`life.zig:73`）、相机每帧调用、鼠标移动每次调用；16 万点时 L 只兔子即 L×16 万。应建球面网格哈希/四叉树（球面 cube-face 索引）或从网格索引反查。
4. **持锁重入死锁（推断）**：`simulate` 持有 `lifeformsLock` 调 `aiStep`，`aiStep` 生育时调 `addLifeform` 再次 `lock()`（`planet.zig:1570-1578, 1632`、`life.zig:200`）。若使用 `std.Thread.Mutex`（非递归）即死锁。应让 `aiStep` 返回"待生成列表"由外层统一加入，或用队列延迟加入。
5. **遍历中修改容器 + 指针失效**：`life.zig:199-205` 因 `ArrayList` 扩容会让 `self` 悬挂而提前 return；`planet.zig:1572-1577` 用 `if (i >= len) break` 掩盖 `orderedRemove` 造成的索引错位（实际被删元素之后的所有个体都会跳过一 tick，且若删除的是已遍历者会重复）。应使用稳定 ID + 槽位/swapRemove + 延迟删除列表。
6. **任务池自等待与竞争**：`updateLoop` 本身占用 worker 又派发 N 个分块任务再忙等（`main.zig:368-376`、`loop.zig:81-87`）；`events` 非原子；每帧为每个分块堆分配 `Job` 与 wrapper（TODO 改 FixedBufferAllocator，`planet.zig:1471`）。
7. **无头不可模拟**：`Planet.generate` 内直接调用 OpenGL（`planet.zig:243-248, 381-397`），模拟层无法在服务器/测试/离线演化中复用——自研应彻底拆分"纯数据模拟核"与"GPU 适配器"。
8. **工具枚举与 UI 注释错位**：`GameTool` 的注释与枚举名错位（`play.zig:88-96`），且 UI 中 "PlaceLife" 按钮复用了 `place-vegetation` 的名称键与贴图（`play.zig:981`）——文档/命名漂移的典型；UI 无输入拦截，点击面板可能同时触发工具。
9. **存档玩具化**：硬编码 `saves/abc`、无读档、无实体/风场/降水保存、`format_version` 无迁移（`play.zig:1073-1137`）；主菜单 Load/Settings 是空壳。
10. **尺度与数值隐患**：`dt * timeScale` 在 6 小时/秒默认下约 350–720s/步，温度显式传热和 `shareFactor` 稳定性靠经验值；`timeScale > 40000` 作者自认有大量 bug（`planet.zig:687`）；把秒与 `ns_per_day` 比较的地质分支恒假（`planet.zig:1531`）；`waterMass > 1`（`life.zig:83`）与 `>= 1_000_000`（`planet.zig:1430`）阈值差 6 个数量级，单位直觉不可靠。
11. **OpenCL 内核过期**：`simulation.cl` 与 CPU 实现已分叉（`const int temp = temperature[idx]`、`waterLevel = 0`、无温室项，`simulation.cl:35-38, 75-84`），且 `SimulationOptions` 两处字段不同——双后端要同源生成或共用测试，否则必然腐化。
12. **旧构建系统残留**：`deps.zig`/`zigmod.yml`/`zigmod.lock` 与 `build.zig.zon` 并存（`build.zig` 只用后者），对后来者是噪声。
13. **README 与现实的落差**：README 宣传 "civilizations"、可解锁神迹能力，实际仅有兔子+6 工具+一个太阳能滑条；引用 README 时须以源码为准。
14. **不要照抄的物理细节**：温室项 `(h2o*4 + co2*40)*ln(E)*64000`（单位不齐、`@log` 对 E 量纲）、传导用邻居热容、`approxExp` 在 `x>25` 偏差大等（`planet.zig:692-699, 787-791, 817-822`）——可作原型起点，不可当作可信气候模型。

## 13. 关键源码导读路径

1. `src/main.zig:274-394` — `main_wrap`：GLFW/GL 4.0→3.3 回退、EventLoop 启动、`updateLoop` 作业、渲染循环与 FPS。
2. `src/main.zig:22-106` — `GameState` tagged union、`Game.setState` 编译期反射切换、`deinitJob` 自噬问题注释。
3. `src/main.zig:219-239` — `updateLoop`：30Hz 预算与 `dt` 平滑（`fullLoopTime` 含 sleep）。
4. `src/loop.zig:12-131, 152-204` — `Job(ResultType)` 闭包包装/轮询等待 + `EventLoop` 工作线程、退避睡眠、`getParallelCount`。
5. `src/utils.zig:66-195` — `IcosphereMesh.subdivide/generate`：二十面体细分、边中点去重、8 卦限 EBO 拆分。
6. `src/simulation/planet.zig:96-188` — `Planet` 字段总览（SoA、单位、双缓冲、`DisplayMode`）。
7. `src/simulation/planet.zig:238-405` — `generate`：arena 分配、大气总量、Perlin 生成地形/海水/初始温度、VBO 属性布局。
8. `src/simulation/planet.zig:682-880` — `SimulationOptions`、`approxExp`、`computeHeatCapacity`、`simulateTemperature`（传导/太阳/辐射/温室/粗路径）。
9. `src/simulation/planet.zig:943-1184` — `@Vector` 水模拟：沸腾、RH 蒸发、`sendWater` 径流、降水、科里奥利/阻力/水汽平流。
10. `src/simulation/planet.zig:1186-1377` — 理想气体/RH/Tetens comptime LUT、`getSubstanceDivider`、`sendWater` 细节。
11. `src/simulation/planet.zig:1402-1629` — 植被/CO2-O2、`simulate` 阶段顺序、任务分块、交换双缓冲、死代码（地质/陨石）。
12. `src/simulation/life.zig:72-231` — 兔子 FSM AI：饥饿/温度趋避/求偶/妊娠/运动/死亡与 `addLifeform` 隐患。
13. `src/states/play.zig:101-240` — `PlayState` 默认参数（半径、太阳常数、timeScale）与初始化、`init` 重设温度。
14. `src/states/play.zig:242-603` — 相机、HDR 帧缓冲、Bloom、大气后处理、天空盒/太阳/地形/云/实体渲染。
15. `src/states/play.zig:607-720` — `update`：工具修改、调试开关、调用 `simulate`、按实测耗时推进 `gameTime`。
16. `src/states/play.zig:795-836, 838-1071` — 鼠标拾取（O(N)）、NanoVG UI 工具栏/面板/调试信息/速度控制。
17. `src/states/play.zig:1073-1137` — `saveGame` 存档格式（JSON+原始 f32 数组）与 TODO。
18. `src/shaders/terrain.fs:1-158` — 地形渲染：视差/三平面法线、水/冰着色、选中高亮、5 种数据视图。
19. `src/shaders/postprocess.fs:32-104, 164-243` — 大气散射光线步进、Bloom 合成、色调映射。
20. `src/ui.zig:32-105, 140-208` — 即时光标 UI 控件与名称键控状态表。

## 14. 局限与未验证项

- 未通读：`deps/` 下第三方/内嵌库（`gl3v3.zig`、nanovg、Tracy、miniaudio）、`skybox/sun/entity` 的 vs/fs 全部、`build.zig` 依赖包源码；结论仅针对 `src/` 自研代码与 `deps` 使用方式。
- 未运行、未编译仓库（按纪律禁运行），因此"死锁""写-写竞争""`fullLoopTime` 含睡眠"等并发/时序结论属于基于代码的 [推断]，未做复现；`simulation.cl` 过期、内存估算（约 25MB）与 1917 km²/点均为 [推导]。
- 本地 git 只有 1 个 squash 提交，无法验证历史演进、旧版本是否曾实现文明/更多物种；GitHub 上 7 个 open issues 未逐个查看（仅取 API 元数据）；`pushed_at=2024-11-09`，itch demo 可能由同一源码构建，但未下载比对。
- `README` 所述 "unlockable divine abilities / civilizations" 与源码状态不符，报告以源码为准；itch 页面抓取到的 "Create / Make life / Destroy" 仅为宣传文案，未作为功能结论。
- 量纲与物理保真度问题（如 `waterMass > 1` 阈值、温室项量纲）指出的是代码事实与 [推断] 的可用性风险，未做数值仿真验证其是否影响实际可玩性。
