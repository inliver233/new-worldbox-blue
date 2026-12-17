# 05-stella-dei 精华提炼卡（ESSENCE）

> 来源：`repos/05-stella-dei`（commit `006940ad`），配套 `REPORT.md` / `APPENDIX.md` / `notes/`。标注：`[推断]`/`[推导]` 含义同报告。每条结构：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。

### 精华 1：测地 icosphere + 定长 6 邻居表

- **机制**：12 顶点 20 面正二十面体反复细分，每条边取中点归一化到球面并用 `AutoHashMap(IndexPair, GLuint)` 去重（`src/utils.zig:7-24, 37-103`），得 `10·4^n+2` 顶点；遍历三角形索引构建 `verticesNeighbours: [][6]u32`，空槽以自索引 `i` 作哨兵（`src/simulation/planet.zig:177, 204-232`），6 个固定方向枚举 `Direction` 映射槽位（`src/simulation/planet.zig:622-664`）。主玩法 n=7（163,842 点 / 327,680 面），半径 5000km（`src/states/play.zig:206-210`）。
- **设计洞察**：球面模拟的第一性问题是“邻接规则化”。icosphere 让每个顶点恒为 5 或 6 个邻居，所有扩散/流动/传导都能写成定长循环，无需经纬网格的极点特判与变长邻接表；代价是没有“面格”中心，每点面积需按 `4πr²/N` 近似（`src/simulation/planet.zig:399-401, 489-495`）。
- **可迁移模式**：

```text
struct GeodesicGrid { n, V=10*4^n+2, F=20*4^n,
    dir: []Vec3  # 单位球方向
    nb:  [][6]u32 # 自索引哨兵
    elems: [8][]u32  # 按重心符号分 8 卦限（可选） }
foreach nb in grid.nb[i]: if nb == i: continue
```

- **边界与代价**：n=7 时每点约 1917 km²、点距约 44 km [推导]，想表达城市/建筑需叠加层或更小半径；主菜单 n=8 达 65.5 万点（`src/states/main_menu.zig:50`）。Stella Dei 把地形/水/植被都放顶点，若自研要“六边形格 + 面中心数据”，需改为对偶六边形或增加面中点层。
- **自研落点**：作为世界底层网格直接采用；先实现 n=6（4 万点）做玩法验证，再切 n=7；邻居遍历统一走 `skip self` 封装。详见 [测地行星核心笔记](notes/implemented/architecture/2026-12-17-geodesic-icosphere-planet-core.md)。

### 精华 2：SoA + 对齐分配 + Arena + 双缓冲交换

- **机制**：`Planet` 用独立切片存 `elevation/waterMass/waterVaporMass/temperature/vegetation/rainfall/airVelocity/airPositionError/new*`（`src/simulation/planet.zig:96-180`）；参与 SIMD 的数组 `alignedAlloc(f32, @alignOf(SimdVector), N)`（`src/simulation/planet.zig:258-276, 25-31`）；全部来自一个 `ArenaAllocator`（`src/simulation/planet.zig:104-106, 253-254`）；温度/水/水汽用 `new*` 缓冲每步先拷贝、再交换指针（`src/simulation/planet.zig:1458-1463, 1490-1522`）。每点约 152B、n=7 约 24.9MB [推导]。
- **设计洞察**：连续切片让 SIMD 加载与 `@memcpy` 成为可能；arena 让“开新星球/重开”不产生碎片；交换切片头（16B）而不是搬 16 万 float，几乎零成本完成时间步推进。双缓冲解决“读写分离”，但**不解决跨块写-写**——这是最值得记住的边界。
- **可迁移模式**：

```text
grid = Arena.alloc(FieldSet)    # 每字段 []f32，热字段对齐
per tick: copy(current -> next); run_passes(next); swap(current, next)
# 并行时：每块私有 delta[chunk][6]，屏障后归约，绝不跨块 +=
```

- **边界与代价**：字段增多时每帧全量 `bufferSubData`（约 5.9MB 地形 + 2.6MB 水面，[推导]）成为瓶颈（`src/simulation/planet.zig:537-601`）；`airVelocity` 未对齐，风循环未向量化（`src/simulation/planet.zig:262-263, 1086-1183`）。
- **自研落点**：作为所有环境场的标准存储；把“双缓冲 + 并行写归约规则”写进代码规范；上传层改为脏块。

### 精华 3：可玩的“最小气候公式链”（温度→水→植被）

- **机制**：固定 Pass 顺序 温度→水（`dt<15000`）→生命（`timeScale<100000`）→植被（`src/simulation/planet.zig:1454-1629`）。温度：热容按水量混合 700/4184/2093（`src/simulation/planet.zig:702-714`）、6 邻居显式传导（仅热→冷，导热 ×10，`src/simulation/planet.zig:754-794`）、日照 `max(0,dot(n,sun))`（`797-808`）、`σT⁴·0.93` 减粗糙温室 `min(0.9E,(h2o·4+co2·40)·ln(E)·64000)`（`811-825`）。水：RH 蒸发、按水位差径流、RH>0.95 降雨（`src/simulation/planet.zig:951-1184`）。
- **设计洞察**：它没有追求真实，而是把每个环节都做成“一个可在 30 行内读完的经验式”，让 8 个参数耦合出玩家可感知的“靠海多雨、高原寒冷、深水无植被”。作者在注释里诚实标注 `approxExp`、`very crude approximation`、导热放大 10 倍（`src/simulation/planet.zig:692-699, 755, 820`）——这些诚实注释本身就是可迁移资产。
- **可迁移模式**：

```text
dt = frame_dt * timeScale
T_next[i] = T[i] + solar(T, sun) - radiation(T, vapor, co2) + Σ_k conduction(T[i], T[nb])
w_next = w + Σ shareWater(w[i], nb) - evaporate(w, T, RH) + rain(vapor, RH, T)
v_next = clamp(v - drown + spread(nb) + photosynth(v, co2) - heat, 0, 1)
```

- **边界与代价**：显式欧拉 + 经验放大，无能量守恒、无潜热/反照率/垂直分层；高 `timeScale` 静默关闭子系统；温室项量纲不齐（`src/simulation/planet.zig:821`）；`averageCO2/O2` 为全局标量（`src/simulation/planet.zig:1440-1444`）。
- **自研落点**：作为首版环境层底座，但所有常数外置为可调参数、统一单位（水深用 mm/km 而非质量）、并行写按块归约。详见 [气候生态闭环笔记](notes/implemented/feature/2026-12-17-planet-climate-ecology-loop.md)。

### 精华 4：comptime 生成 Tetens 饱和蒸气压查找表

- **机制**：`equilibriumVaporPressures` 在编译期用 `blk` 循环生成 0–1000K、步长 1K 的 1000 项 `f32` 表（`src/simulation/planet.zig:1249-1266`，`@setEvalBranchQuota(arrayLength * 10)`）；运行时 `getEquilibriumVaporPressure(T)` 取整索引 + 线性插值，越界/NaN 回退原公式（`src/simulation/planet.zig:1273-1282`）；`getRelativeHumidities` 把 SIMD 温度逐 lane 调用该表（`src/simulation/planet.zig:1310-1321`）。
- **设计洞察**：把“每格每 tick 都要算的 exp”前移到编译期，运行时只剩一次查表 + 一次 lerp；配合 `@setFloatMode(.optimized)` 显著减少热循环里的超越函数调用。这是 Zig 在沙盒模拟里最实用的一招。
- **可迁移模式**：

```zig
const lut: [N]f32 = blk: { var a: [N]f32 = undefined; var x: f32 = 0;
    @setEvalBranchQuota(N * 10);
    while (x < 1000) : (x += 1) a[@intFromFloat(x)] = raw(x);
    break :blk a; };
inline fn eval(t: f32) f32 { const i = @intFromFloat(t); return lerp(lut[i], lut[i+1], @rem(t,1)); }
```

- **边界与代价**：表域限定 0–1000K，超界需回退（`src/simulation/planet.zig:1275-1277`）；SIMD 路径逐 lane 查表无法向量化（`src/simulation/planet.zig:1284-1292` 注释承认 "implemented quite naively"）；编译期展开受配额限制。
- **自研落点**：任何纯函数（蒸气压、密度、平衡曲线、经验曲线）都用此模式；但若可能，改为精确多项式/SIMD 近似以获得真正向量化。

### 精华 5：`@Vector` SIMD 水体与蒸发（无分支 `@select`）

- **机制**：`VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4`（`src/simulation/planet.zig:25-31`）；`simulateWater` 以 `VECTOR_SIZE` 步进，用 `std.simd.iota` 构造索引向量，`@splat`、`@select(bool, cond, a, b)`、`@reduce(.And/.Or, …)` 写沸腾/蒸发/径流（`src/simulation/planet.zig:970-1020`）；`loadSimdVector/saveSimdVector` 以指针重解释读写对齐切片（`src/simulation/planet.zig:943-949`）；`sendWater` 计算目标水位、传输量与同块互传置零（`src/simulation/planet.zig:1337-1377`）。
- **设计洞察**：把“每格 if/阈值”改写成向量掩码，让一个循环处理 4/8/16 个格子；把“不能同一向量块内互传”这种正确性条件显式编码进向量逻辑（`src/simulation/planet.zig:1362-1368`），是 SIMD 元胞物理中少见的细节。
- **可迁移模式**：

```zig
const doEvap = @select(bool, RH < 1.0, T > 273.15, @as(@Vector(V, bool), @splat(false)));
const diff   = @select(f32, doEvap, @min(maxDiff, mass), ZERO);
mass -= diff; vapor += diff;
```

- **边界与代价**：邻居索引聚集需 `inline while` 标量收集，无法直接向量 gather（`src/simulation/planet.zig:643-654, 1338-1353`）；SIMD 块只按连续索引切，块边界邻居仍会跨块写入共享数组 → 写竞争（`src/simulation/planet.zig:1373`）；风/植被未用 SIMD。
- **自研落点**：优先向量化“无邻居依赖或只读邻居”的 Pass（蒸发、辐射、光合）；有邻居写回的（传导、径流）先改为私有 delta 再向量化。

### 精华 6：水汽的“最右邻居平流”与误差补偿（半拉格朗日雏形）

- **机制**：每点 `airVelocity: Vec2`（切平面 km/s）+ `airPositionError: Vec2`（`src/simulation/planet.zig:141-147`）。风循环计算科里奥利项、阻力、黏度衰减（`src/simulation/planet.zig:1095-1120, 1179`）；用切平面右/上基向量构造目标点，遍历 6 邻居找最接近右方向的邻居，把 1/4 水汽移过去，并用 `coeff=0.5` 指数平滑更新位置误差（`src/simulation/planet.zig:1122-1178`）。
- **设计洞察**：在只有 6 邻居的测地网格上，用“右方向最近邻居”代替任意方向的插值，以极低成本得到“风把水汽吹走”的定性行为；`airPositionError` 显式记录离散化误差，避免水汽永远偏向邻居方向。
- **可迁移模式**：

```text
v += coriolis(lat, dt); v *= drag; v *= (1-viscosity)
target = pos + right*v.x*dt + up*v.y*dt
nb = argmin_{6 neighbours} dist(dir(nb) - error, right)
vapor[nb] += vapor[i]/4; vapor[i] -= vapor[i]/4
error[nb] = lerp(error[nb], (distErr*right·nb, distErr*up·nb), 0.5)
```

- **边界与代价**：只是“单方向平流”，非守恒、无气压梯度力（代码在 `if (false)` 中，`src/simulation/planet.zig:1043-1065`），风速上限被硬限为 `meanDistanceKm/步`（`src/simulation/planet.zig:1123-1125`）；跨块写 `newWaterVaporMass[nb]` 同样存在竞争。
- **自研落点**：首版可保留“水汽随风走”的简化版；若需要真实风带，改在立方体球/污染方程上做通量形式。

### 精华 7：植被↔全球 CO₂/O₂ 闭环 + 维恩位移植被色

- **机制**：`simulateVegetation` 先用太阳常数反推恒星温度与维恩峰值波长，写入 `plantColorWavelength`（默认 530nm，`src/simulation/planet.zig:1411-1418`），shader 用 `getWavelengthColor` 生成 `vegetationColor`（`src/utils.zig:271-306`；`src/states/play.zig:530`）；每格植被扩散、深水死亡，并以 `gasMass = veg·dt·0.1/area` 消耗全局 `averageCarbonDioxideMass`、生成 `averageOxygenMass`（`src/simulation/planet.zig:1430-1448`）。
- **设计洞察**：仅用两个全局标量 + 一个每格 0–1 标量，就形成“植物改变大气、大气改变颜色/温度”的宏观-微观闭环——非常适合作为沙盒的“星球级因果感”来源；植被色随恒星变化无需额外生态资源，纯数学驱动。
- **可迁移模式**：

```text
λ_max = wien / ((solarConst*area*N/σ)^(1/8)*4); vegColor = wavelengthToRGB(λ_max)
co2 -= veg*dt*0.1/area * solar * (co2 > gas ? 1 : 0); o2 += 同量
```

- **边界与代价**：全局标量在分块并行中被多块同时扣减/累加（竞争，`src/simulation/planet.zig:1440-1444`）；无物种差异、无土壤/降水依赖、无自发萌发；`wavelengthToRGB` 只覆盖 380–780nm 的简化曲线（`src/utils.zig:279-303`）。
- **自研落点**：作为“宏观历史”最小原型：先用 2–3 个全局气体/气候标量 + 每格生物量，再扩到物种与文明；全局量更新必须放在并行阶段之后或加原子/归约。

### 精华 8：自研 `Job(ResultType)` + `EventLoop` 线程池与自适应退避

- **机制**：`EventLoop` 持有 `DoublyLinkedList(Task)` + 互斥量 + `floorPowerOfTwo(CPU)` 个工作线程（`src/loop.zig:133-161`）；`Job(ResultType).call` 把任意函数+参数包装成 `fn(?*anyopaque) void` 入队（`src/loop.zig:37-78`），完成写结果并置原子 `completed`（`src/loop.zig:117-124`）；`get()` 1µs 轮询、`wait()` = get+deinit（`src/loop.zig:81-115`）；空闲睡眠 8ms 起、每空转 +0.1ms、上限 50ms，取到任务减半（`src/loop.zig:165-178`）。
- **设计洞察**：不引入任何外部线程库，用 Zig 标准库 ~130 行就得到“提交-等待-通知链”的并行设施；`updateLoop` 与模拟分块共用同一池（`src/main.zig:368-376`；`src/simulation/planet.zig:1472-1487`），所以渲染与模拟天然分线程。自适应退避避免了空转 100% CPU，也不像固定休眠那样延迟高。
- **可迁移模式**：

```text
pool.spawn(fn(args) -> R):
  job = alloc; node.fnPtr = wrapper(job, fn, args); queue.push(node); return job
worker: loop { if pop(node) run(node); else sleep(backoff); backoff=min(50ms, backoff+0.1ms) }
wait(job): while !atomicLoad(job.done): pause/sleep(1us); return job.result
```

- **边界与代价**：无 work-stealing、无优先级、无取消；`events` 非原子（`src/loop.zig:139`）；每任务两次堆分配（`src/loop.zig:25-29, 64-65`，作者 TODO 换 FixedBufferAllocator，`src/simulation/planet.zig:1471`）；wait 线程本身占用 worker，最坏使并行度下降。
- **自研落点**：可作零依赖原型；正式版建议任务对象池 + 主线程不参与 wait 任务 + 明确“谁可以等”。

### 精华 9：编译期反射状态机与鸭子类型事件分发

- **机制**：`GameState = union(enum){ SplashScreen, MainMenu, GameIntro, Playing }`（`src/main.zig:22-27`）；`Game.setState(comptime NewState)` 用 `inline for (std.meta.fields(GameState))` 比对类型并 `@unionInit`（`src/main.zig:64-80`）；鼠标/键盘/滚动/渲染/UI 回调对每个状态用 `inline for` + `@hasDecl` 检查是否实现该方法再调用（`src/main.zig:110-186, 200-216`）。`deinitJob` 处理“状态内部切换导致自身栈失效”的自噬问题（`src/main.zig:40-48, 98-105`）。
- **设计洞察**：Zig 没有虚函数表/接口，这套“union + comptime 反射”把分发成本压到编译期，同时状态只需实现关心的方法（`@hasDecl`），无需空实现样板。适合状态数少、方法签名统一的游戏。
- **可迁移模式**：

```zig
pub fn dispatch(comptime method: []const u8, args: anytype) void {
  inline for (std.meta.fields(GameState)) |f|
    if (std.meta.activeTag(game.state) == @field(std.meta.Tag(GameState), f.name))
      if (@hasDecl(f.type, method)) @field(game.state, f.name).@method(args);
}
```

- **边界与代价**：`setState` 先 `NewState.init(self)` 再 `deinitState()`（`src/main.zig:68-69`），切换瞬间新旧两份行星资源共存（主菜单 n=8 → 游戏 n=7，峰值内存翻倍 [归纳]）；所有状态类型都在同一编译单元，状态/方法增多会拖慢编译；后台 `updateLoop` 读取 `game.state` 与主线程切换存在窗口竞争 [推断]。
- **自研落点**：中小项目照用；但把“输入/渲染/模拟”三线程对状态的访问改为消息或原子状态指针；切换时先释放旧资源（或放入延迟销毁队列）。

### 精华 10：即时模式 UI + 名称键控状态表（无 ImGui 的轻量方案）

- **机制**：`ui.zig` 用 NanoVG 直接画圆角矩形/文字/图片（`src/ui.zig:32-208`）；每个控件的动画状态按**名称字符串**存入 `Game.imgui_state: StringHashMap(UiComponentState)`，union 四态 `Button/ToolButton/Label/Window` 保存颜色、按下、下划线宽、窗口拖动位置（`src/ui.zig:10-30`；`src/main.zig:38, 60`）；`button` 以“悬停且按下→抬起”判点击（`src/ui.zig:32-71`），`window` 支持拖标题栏（`src/ui.zig:140-178`），`coloredLabel` 用 `textBounds` 做文字悬停（`src/ui.zig:185-208`）。
- **设计洞察**：不引入 Dear ImGui 也能获得平滑悬停渐变、按钮按下反馈、可拖拽窗口；状态集中在一个 map 里，状态切换 `clearRetainingCapacity()` 即可复位（`src/main.zig:70`）。这套模式很适合工具型/原型 UI。
- **可迁移模式**：

```text
fn button(name, rect, label) -> bool:
  st = map.getOrPut(name, default_color)
  hovered = pointInRect(cursor, rect)
  st.color = lerp(st.color, hovered ? hi : lo, 0.2)
  draw(rect, gradient(st.color)); drawCenteredText(label)
  if hovered: clicked = st.pressed and !mouseDown; st.pressed = mouseDown; return clicked
```

- **边界与代价**：每控件每帧 2 次字符串哈希查找/回写；无输入消费与层级——点面板仍会触发世界工具（`src/states/play.zig:616-653`）；`textBounds` 每次重新排版文字；窗口不裁剪内容；名称冲突（PlaceLife 复用 `place-vegetation` 键，`src/states/play.zig:981-983`）。自研正式版建议换 Dear ImGui 或自带 ID + 布局系统。
- **自研落点**：若必须自绘，保留“按 ID 键控状态”思想，但改用整数/枚举 ID，并加“指针是否在 UI 上”的全局标志拦截世界输入。

### 精华 11：低成本高观感的球面渲染管线（三平面/视差 + 独立水面 + Bloom + 大气散射 + 数据视图）

- **机制**：地形用 512² 白噪声立方体贴图 + 视差映射 + 三平面法线混合（`src/shaders/terrain.fs:28-62`）；水面是独立 icosphere，顶点按水位位移、`cloudsProgram` 画半透明波浪（`src/simulation/planet.zig:580-601`；`src/shaders/clouds.vs:1-18`）；后处理 2×RGB16F FBO + 4 次乒乓高斯模糊 Bloom（`src/states/play.zig:336-392`；`src/renderer.zig:434-483`）+ 10 点步进 Rayleigh 式大气散射 + 曝光映射（`src/shaders/postprocess.fs:32-104, 239-241`）；顶点属性 location 2/3/4 复用为 `temperature/water/vegetation`，`displayMode` 分支输出 5 种数据视图（`src/shaders/terrain.fs:76-153`）。
- **设计洞察**：不依赖高清贴图，用程序噪声 + 三平面让任意球面都有细节；把“调试可视化”直接做进顶点布局与 shader 模式，使模拟数据上传与视觉渲染共用同一根管道，几乎零额外架构成本。
- **可迁移模式**：

```text
VBO layout: [pos3|normal3] (static) | extra[N] | water[N] | veg[N]   # 额外通道按 displayMode 复用
draw scene → FBO(2×RGB16F + float depth)
bright = luminance > 1; blur 4 passes ping-pong; composite + atmosphere + tonemap → screen
```

- **边界与代价**：每帧全量上传（约 8.5MB，[推导]）、8 卦限全画不剔除（`src/simulation/planet.zig:609-614`）、水面与地形分别上传；大气散射阴影/深度未正确结合（`src/shaders/postprocess.fs:193-198` 有 TODO）；移动端需降步数/半分辨率。
- **自研落点**：数据视图优先抄；Bloom/大气按平台预算取舍；脏块上传与视锥剔除应在自研第一版就加入。

### 精华 12：“seed + 网格参数重建几何、只存动态数组”的紧凑存档

- **机制**：`metadata.json` 保存 `format_version`、`game_time`、`solar_constant`、`planet_rotation_time`、`time_scale`、`radius`、`subdivisions`、`seed` 等（`src/states/play.zig:1078-1099`）；`planet.dat` 只按顺序写 `elevation/temperature/vegetation/waterMass/waterVaporMass/airVelocity` 的小端 f32 位模式（`src/states/play.zig:1101-1136`，n=7 约 4.59MB [推导]）；注释说明顶点/索引可由 icosphere+seed 重建（`src/states/play.zig:1107`）。
- **设计洞察**：静态几何可由算法重建，存档只需动态场 + 少量生成参数，文件体积小且天然与网格细分解耦；再配合 `format_version` 字段，为版本迁移留了位置。
- **可迁移模式**：

```text
save: metadata.json{version, seed, radius, subdivisions, time_scale, game_time}
      + arrays.bin  # 每个场一段 contiguous little-endian f32
load: grid = rebuild(seed, radius, subdivisions); memcpy arrays; rebuild derived
```

- **边界与代价**：Stella Dei 没有写读档与迁移分支（`format_version = 0` 无消费者）、路径写死 `saves/abc`、未存实体/`rainfall`/`airPositionError`（TODO `src/states/play.zig:1134`）；写盘发生在更新线程且无原子快照，与渲染读竞争 [推断]；RNG 混入毫秒时间戳使同 seed 也不可复现（`src/simulation/life.zig:59`；`src/states/play.zig:182, 667`）。
- **自研落点**：采用此结构但补齐：版本迁移表、所有实体/派生场、写前短暂停顿或双写临时文件、种子与所有随机源可复现。详见 [缺陷审查清单](notes/implemented/testing/2026-12-17-stella-dei-defect-audit-checklist.md) 第 9 项。

### 精华 13：极简个体行为记忆——“被搭讪后更挑剔”

- **机制**：每只兔子有 `sexualCriteria`（初值 0.1），同格尝试交配时 `sexualAttractivity = 0.4 + rand*0.1`；若达到对方门槛则 1/100 受孕，否则对方 `sexualCriteria += 0.05`；`sexualCriteria` 随时间以 `1e-6*timeScale` 衰减、下限 0.3，生育后置 25（`src/simulation/life.zig:28, 89-93, 141-156, 197`）。
- **设计洞察**：不用记忆数组、不用关系图，仅一个浮点数就产生了“频繁被搭讪 → 更挑剔 → 需要更优质配偶”的涌现行为，同时控制了种群爆炸（每只成熟个体有 3600s 冷却，`src/simulation/life.zig:156`）。
- **可迁移模式**：

```text
if attractivity(self) >= threshold(other): if rand(100) == 0: other.pregnant = true
else: other.threshold = min(1, other.threshold + 0.05)
threshold = max(0.3, threshold - 1e-6 * dt_game)；birth 后 threshold = 25
```

- **边界与代价**：阈值与衰减率硬编码、无基因差异（`Genome` 仅占位 `src/simulation/life.zig:12-14`）、`@intRangeLessThanBiased` 是近似均匀；出生坐标取母体所在点、不考虑幼体存活条件（`src/simulation/life.zig:199-202`）。
- **自研落点**：可推广为实体通用“需求/阈值记忆”用于文明个体：如“被拒订单后提高最低价”，只需每实体 1–2 个浮点，适合大规模 Agent 的轻量性格化。

### 精华 14（反面）：分块并行直写共享双缓冲的教训

- **机制**：`simulate` 每阶段把点集分成 `min(threads,32)` 块并行，但各块直接 `newTemperature[nb] += g`（`src/simulation/planet.zig:791`）、`newWaterMass[target] += t`（`1373`）、`newWaterVaporMass[rightmost] += share`（`1165`）、`vegetation[nb] += …`（`1434`），无原子/分区；同时 `upload` 与模拟并发读写被注释为“几乎看不出”（`src/simulation/planet.zig:468-470`）。
- **设计洞察**：双缓冲只让“读旧写新”成立，写-写仍共享；在 30Hz、多核下，每次 tick 的结果取决于线程交错——对回放、确定性与多人都是硬伤，而且这类 bug 在视觉上“几乎不可见”，极难通过试玩发现。
- **可迁移模式（正确替代）**：

```text
# owner-computes：每块只写自己的 new[i]
for i in chunk: new[i] = f(old[i], old[nb...]) + Σ_{j: nb(j)==i} delta(j)
# 或每块私有 delta[chunk][6]，屏障后按索引归约
```

- **边界与代价**：替代方案需额外归并或把“向邻居推”改写成“从邻居拉”，会改公式形态并增加一次 O(6N) 扫描；但换来与线程数无关的确定性结果。详见 [被否方案笔记](notes/rejected/architecture/2026-12-17-chunk-parallel-shared-buffer.md)。
- **自研落点**：把“任何并行写只写本块索引”列为代码评审红线；无头测试需固定 seed 跑两遍逐元素比对。

### 精华 15（反面）：双后端（CPU/OpenCL）不同源必然腐化 + 零开销 Tracy 桩的正面对照

- **机制**：`simulateTemperature_OpenCL` 与 `simulation.cl` 已存在但 `USE_OPENCL = false`（`src/simulation/planet.zig:12, 882-941`），Windows 上直接跳过（`308-317`）；内核里 `const int temp = temperature[idx]`、`waterLevel = 0`、无温室项（`src/simulation/simulation.cl:35-38, 75-84`），`SimulationOptions` 字段也与 Zig 侧不同（`simulation.cl:7-15` vs `planet.zig:681-690`）。对照正例：`src/vendor/tracy.zig:5-33` 用编译期 `tracy_enabled` 在 full 与空桩间切换，`usingnamespace if (enabled) … else …`，全代码的 `tracy.ZoneN` 在 Release 无 Tracy 时变空操作。
- **设计洞察**：同一算法的两份手写实现若没有共享公式/共享测试，会在数月内无声分叉；而编译期特性开关 + 单一空桩是“零运行时成本且不会腐化”的稳妥做法。
- **可迁移模式**：

```text
pub usingnamespace if (enabled) full_impl else stub_impl;   # 调用点无需 #if
# 多后端：单一公式表/生成器或共享 golden test；不要两份手写
```

- **边界与代价**：Tracy 桩对 `@src()` 等参数仍需接收但可空操作（`src/vendor/tracy.zig:33-40`）；OpenCL 路线若重启用必须重写内核并建差分测试。Stella Dei 因关闭 OpenCL 而省了维护成本，但死代码留在仓库中误导读者（本报告第 12 章已列为坑）。
- **自研落点**：剖析/遥测/调试开关统一用编译期桩；GPU 计算后端若要上，必须与 CPU 后端共用公式常量表 + 同 seed 差分测试，否则不要合入。
