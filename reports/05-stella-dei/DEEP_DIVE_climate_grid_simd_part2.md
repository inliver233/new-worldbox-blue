# Stella Dei 专项深挖（二）：SoA/SIMD/Arena 数据层与 Job 线程池并发

> 接 `DEEP_DIVE_climate_grid_simd.md`（§1 网格、§2 气候链）。本文为 §3 与 §4；生态、渲染、迁移清单见 `DEEP_DIVE_climate_grid_simd_part3.md`。

---

## 3. SoA + alignedAlloc + @Vector SIMD + Arena + 双缓冲

### 3.1 编译器向量宽度与对齐常量

`src/simulation/planet.zig:25-31` 是整套 SIMD 写法的根：

```zig
const VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4; // 目标 CPU 的 f32 lane 数
const VECTOR_ALIGN = @alignOf(SimdVector);
const SimdVector = @Vector(VECTOR_SIZE, f32);
const SimdVector64 = @Vector(VECTOR_SIZE, f64);
const IndexVector = @Vector(VECTOR_SIZE, usize);
const VECTOR_ZERO: SimdVector = @splat(0.0);
const VECTOR_ONE: SimdVector = @splat(1.0);
```

- `suggestVectorLength(f32)` 由 Zig 按编译目标 CPU 特性推导：基线 x86-64（SSE2）为 4，AVX2 为 8，AVX-512 为 16；README 推荐 `-Dcpu=x86_64_v2`（`README.md:34`）⇒ 常见发布构建是 **4 lane / 16 字节对齐**。启动日志会打印 `SIMD Vectors: {N} x f32`（`planet.zig:402`）。
- `VECTOR_ALIGN` 是 `@alignOf(@Vector(N, f32))` = 4N 字节（N=4 → 16，N=8 → 32）。它只用于下述 8 个数组的 `alignedAlloc`；指针重解释读写靠 `@alignCast` 在 Debug/ReleaseSafe 下做运行时断言（`planet.zig:943-949`）：

```zig
inline fn loadSimdVector(slice: []const f32, i: usize) *const SimdVector {
    return @as(*const SimdVector, @ptrCast(@alignCast(&slice[i])));
}
inline fn saveSimdVector(slice: []f32, i: usize, vector: SimdVector) void {
    @as(*SimdVector, @ptrCast(@alignCast(&slice[i]))).* = vector;
}
```

- **对齐陷阱（代码级）**：`&slice[i]` 的对齐要求是 `i × 4` 能被 `4N` 整除 ⇔ `i % N == 0`。液态水 SIMD 循环的起点 `i = start`，而 `start = pointCount / parallelness * chunkIdx`（`planet.zig:1477-1478, 1508-1509`）。`parallelness` 取 `floorPowerOfTwo(cpuCount)`（`loop.zig:153`）。n=7 时 `pointCount = 163842 = 2 × 3 × 27307`：parallelness=4 时块宽 40960（可被 8 整除），8→20480、16→10240、32→5120 均可被 8 整除，表面上没问题；但 **parallelness=2（2~3 核机器）时块宽 81921，是奇数**，第二个分块 `start = 81921`，`81921×4 B mod 32 = 4 B`、`mod 16 = 4 B`——无论 N=4 还是 8 都不满足 `@alignCast`，ReleaseSafe/Debug 下直接 panic；n=6（40962/2=20481）与 n=8（655362/2=327681）同理 [推断：按 Zig `@alignCast` 语义]。正确做法是让 `start` 向上取整到 `VECTOR_SIZE` 的倍数（或按 `VECTOR_SIZE` 对齐分块）。另外 8 个 `alignedAlloc` 数组只保证**首地址**对齐，`rainfall`/`heatCapacityCache`/`airVelocity`/`airPositionError` 用普通 `alloc`，将来若要向量化它们必须先改分配方式。

### 3.2 分配清单：Arena 里都有什么，哪些对齐、哪些没对齐

`Planet.generate`（`planet.zig:252-276`）用 `std.heap.ArenaAllocator.init(allocator)` 创建 `simulationArena`，所有行星数据一次性从 `simAlloc` 切出，对应结构体字段 `simulationArena: std.heap.ArenaAllocator`（`planet.zig:105`）：

| 行 | 变量 → 字段 | 调用 | 类型 | 对齐 | 备注 |
|---|---|---|---|---|---|
| 258 | `vertices` | `alloc` | `[]Vec3` | 普通 | 单位球方向（生成时归一化） |
| 259 | `vertNeighbours` | `alloc` | `[][6]u32` | 普通 | 拓扑，24 B/点 |
| 260 | `elevation` | `alignedAlloc` | `[]f32` | `VECTOR_ALIGN` | km |
| 261 | `waterElev` → `waterMass` | `alignedAlloc` | `[]f32` | `VECTOR_ALIGN` | 10⁹ kg |
| 262-263 | `airVelocity`, `airPositionError` | `alloc` | `[]Vec2` | 普通 | 风场，未向量化 |
| 264 | `waterVaporMass` | `alignedAlloc` | `[]f32` | `VECTOR_ALIGN` | 10⁹ kg |
| 265 | `rainfall` | `alloc` | `[]f32` | 普通 | 未向量化 |
| 266-267 | `temperature`, `vegetation` | `alignedAlloc` | `[]f32` | `VECTOR_ALIGN` | K、[0,1] |
| 268-270 | `newTemp`, `newWaterElev`→`newWaterMass`, `newVaporMass`→`newWaterVaporMass` | `alignedAlloc` | `[]f32` | `VECTOR_ALIGN` | 双缓冲写侧 |
| 271 | `heatCapacCache` | `alloc` | `[]f32` | 普通 | J/K |
| 273 | `lifeforms` | `ArrayListUnmanaged.initCapacity(simAlloc, 0)` | — | — | 用 arena 做底层分配器 |
| 274-276 | `bufData`（`9N+1` f32）、`normals`、`transformedPoints` | `alloc` | `[]f32`/`[]Vec3` | 普通 | 渲染上传用 |

**对齐/未对齐的判据**：只有会被 `loadSimdVector/saveSimdVector/getNeighbourSimd` 以向量方式访问的 8 个 `f32` 数组（`elevation`、`waterMass`、`waterVaporMass`、`temperature`、`vegetation` 及三个 `new*`）做了对齐分配。`airVelocity`（Vec2，8 B 步长）与 `airPositionError` 名义上可做 `@Vector(VECTOR_SIZE, f32)` 的 stride-2 访问，但作者没有写，风循环全部标量。

**Arena 的生命周期与代价**：

- 一次性释放：`Planet.deinit`（`planet.zig:1638-1653`）先自旋等后台法线任务、再 `self.simulationArena.deinit()` 整块归还——没有逐数组 free，也没有泄露风险；
- **无法局部释放**：`simulateArena` 内的 `ArrayListUnmanaged(Lifeform)` 追加时若扩容，旧 buffer 留在 arena 里（`addLifeform`，`planet.zig:1631-1636`）；`orderedRemove` 死亡兔子只把 `len` 减一，**峰值兔子数决定 arena 水位**，长时间游玩且兔子数量波动大时内存只增不减 [推断]；
- **与线程的关系**：Arena 主线程/更新线程单点分配（Java 式"纯块分配器"不是线程安全的）——游戏内唯一运行期分配是 `addLifeform` 的扩容与 `Job.create` 用的 `loop.allocator`（GPA，非 arena），所以并行阶段不会撞 arena；但 `Job(ResultType).create` 每 tick 对每个分块做两次堆分配（`Job` 结构 + `call` 里的 `WrapperArgsType`，`loop.zig:25-29, 64-65`），作者自己在 `planet.zig:1471` 留了 `TODO: allocate jobs using FixedBufferAllocator for performance`。
- **`Planet` 结构体按值传递**：`Planet.generate` 返回 `Planet`（含 arena 值本身，`planet.zig:278-306`），`PlayState` 初始化后再移到状态里；arena 内部状态（`child_allocator`、`state.buffer_list` 链表头、`end_index`）按值随结构体搬走，只要搬家后旧的 `Planet` 副本不再被 `deinit` 就不会双释放；`saveGame` 里 `const planet = self.planet;`（`play.zig:1106`）只读切片，安全，但这是一种容易出事的模式：**任何返回 `Planet` 副本并调用 `deinit` 的路径都会重复释放**。

### 3.3 `@Vector` 的实际使用面：只有"液态水一步"是真 SIMD

逐处核对 `planet.zig` 的向量代码：

1. **`simulateWater` 液态水循环**（`planet.zig:970-1020`）——唯一真正的数据并行 SIMD 热循环：
   - 步进：`const counting_vector = std.simd.iota(usize, VECTOR_SIZE);`，`while (i < end - VECTOR_SIZE + 1) : (i += VECTOR_SIZE)`，`indices = @splat(i) + counting_vector`（`970-975`）；
   - 载入：`temp`、`elevation`、`mass`（来自 `newWaterMass`）、`vaporMass`（来自 `newWaterVaporMass`）四路 `loadSimdVector`（`976-979`）；
   - 沸腾：`@splat(373.15)` 比较成 `@Vector(N, bool)` 掩码 + `@select(f32, doBoiling, boilingDiff, VECTOR_ZERO)`（`983-987`）；
   - 蒸发：两次 `@select(bool, …)` 组合掩码（RH<1 且 T>273.15）（`992-996`）；
   - 径流：6 次 `self.sendWater(self.getNeighbourSimd(indices, .X), …)`，每次内部做逐 lane 标量 gather（`getNeighbourSimd` 是 `comptime var + inline while` 逐 lane 取索引，`planet.zig:643-654`，注释 `XXX: do something more parallel?`；`sendWater` 的 `elevation[target[i]]`/`waterMass[target[i]]` 也是 `inline while` 逐 lane gather，`1338-1353`），比较/选择/夹取用向量算术（`1356-1360`），同向量掩码用 `@reduce(.Or, origin == @splat(target_elem))`（`1364-1368`），最后逐 lane 散射 `newWaterMass[target[i]] += transmitted[i]`（`1370-1375`）；
   - 收尾：`std.debug.assert(@reduce(.And, (mass - massToRemove) >= VECTOR_ZERO))`（`1018`，仅 Debug/ReleaseSafe 存在）。
2. **RL（相对湿度）计算链**（`1196-1223, 1285-1321`）：`getPartialPressures` 把 f32 向量逐 lane `@floatCast` 成 `SimdVector64`（f64 向量），乘加除以 `substanceDivider` 是向量运算；`getEquilibriumVaporPressures` 因 LUT 需要标量下标，**逐 lane 展开调标量查表**再塞回 f64 向量；`getRelativeHumidities` 再把 f64 逐 lane 转回 f32 并做向量除法。注释写了两条 TODO（"send issue to ziglang/zig"、"benchmark whether manually @floatCast'ing makes it slower than a naive non-SIMD approach"，`1200-1202`）——说明作者也不确定这段有没有赚到。
3. **其余全部标量**：`simulateTemperature`（716-880）、水汽/降水循环（1036-1084）、风循环（1088-1183）、`simulateVegetation`（1402-1452）、`computeAllNormals`（463-474）、`upload` 的三段循环（538-601）、`simulate` 开头的拷贝循环（1461-1463）都没有用 `@Vector`；SIMD 常量 `VECTOR_ONE` 定义后全文件未使用（grep `VECTOR_ONE` 仅定义处）。

**为什么只有水循环向量化**：温度阶段要写 `newTemp[neighbour]`（散射）和查 `heatCapacityCache[neighbour]`，作者用 `getNeighbours` 标量循环；水循环的沸腾/蒸发读写的都是本 lane（连续内存）才够"干净"，但即便如此还是被 6 次邻居 gather/scatter 拖回了标量——**真正向量化的只有 boiling/evaporation 的掩码选择，邻居部分全是标量展开** [推断]。这也解释了 `simulateWater` 另一个隐含限制：`getNeighbourSimd` 依赖 `IndexVector`，而 `verticesNeighbours` 是 `[6]u32`，lane 读取是 `usize` 哨兵表，无越界风险。

**尾数遗漏**：`while (i < end - VECTOR_SIZE + 1)` 在 `end - start` 不是 `VECTOR_SIZE` 整数倍时留下尾部标量段，代码**没有任何标量收尾循环**；n=7 时最后 2 个点（索引 163840、163841）每 tick 都跳过液态流与蒸发（`planet.zig:973`）[推导]。若非最后一块宽度 40960 正好整除则每块尾部都被跳过——n=7、parallelness=4 时各块宽 40960 可整除 8，仅最后一块 40962 余 2；n=6（40962）与 n=8（655362）同理余 2 [推导]。

**其他 Zig 性能手法**：

- `@setFloatMode(.optimized)`（允许重排/融合浮点运算，近似 fast-math）标在 `computeNormal`（441）、`mulByVec3`（498）、`upload`（509）、`simulateTemperature`（717）、`lerp`（1269）、`getEquilibriumVaporPressure`（1274）；`@setRuntimeSafety(false)` 标在 `mulByVec3`、`upload`、`simulateTemperature`（499, 510, 718）——注意 `simulateWater` 反而没有关安全（因为有 `std.debug.assert` 与 `@alignCast`）。
- `approxExp`（`planet.zig:692-699`）替代 `exp`：`1/(1−x)`，仅对 `x ≤ 0`，注释 "It deviates a lot when x > 25"。水汽蒸发/热导混合都用了它。
- comptime LUT：`equilibriumVaporPressures`（`1249-1266`）用 `@setEvalBranchQuota(arrayLength * 10)` 在编译期跑 1000 次 `@exp` 生成表，运行时只需整数索引 + 线性插值——冷路径（越界）回落到 `@exp`。
- 指针重解释读写（`loadSimdVector/saveSimdVector`）要求对齐，见 §3.1 的对齐陷阱。

### 3.4 双缓冲：换了什么、没换什么

**被双缓冲的数组（每 tick `std.mem.swap` 交换切片头，O(1)，只交换 `[]f32` 的 ptr+len）**：

| 组 | 读侧（本 tick 只读） | 写侧（本 tick 只写） | 交换点 | 写侧初值 |
|---|---|---|---|---|
| 温度 | `temperature` | `newTemperature` | `planet.zig:1491` | 主线程逐点 `@max(0, temperature[i])`（`1461-1463`） |
| 液态水 | `waterMass`（`sendWater` 读目标旧水量） | `newWaterMass` | `1521` | 主线程 `@memcpy`（`1499`） |
| 水汽 | `waterVaporMass`（风场平流读旧汽量） | `newWaterVaporMass` | `1522` | 主线程 `@memcpy`（`1500`） |

**没被双缓冲的数组（原地读写，既是阶段内竞争源也是渲染竞争源）**：`vegetation`（植被扩散直接 `+=` 邻居的 `vegetation`，`1434`；本点最后覆盖 `1450`）、`rainfall`（`1041, 1080`）、`airVelocity`/`airPositionError`（`1062, 1176-1181`）、`heatCapacityCache`（`746`）、`averageCO2Mass/averageOxygenMass`（`1442-1443`）、`transformedPoints`/`normals`（`upload`，`546, 472`）。

**双缓冲解决的问题**：主线程渲染（`upload` 读 `temperature`/`waterMass`/`waterVaporMass` 上 GPU）+ 更新线程下一 tick 读旧值的同时，工作线程正在写"新"数组——读侧永远看到的是**上一 tick 完整快照**，不会读到半更新状态；交换本身只是三次指针交换，没有数组拷贝（但水/汽两组仍在 tick 开始 `@memcpy` 整数组一次，`1499-1500`，省不掉，因为 `sendWater` 是散射累加式）。

**双缓冲没解决的问题**（也是本项目最大的并发缺陷来源）：

1. **写-写竞争仍在同一张新数组内**：多个分块各自对 `newTemperature[邻居]`（`791`）、`newWaterMass[target]`（`1373`）、`newWaterVaporMass[rightmostNeighbour]`（`1165`，以及 `1079` 本格的 `-=`）做跨块读改写。双缓冲只隔离"新旧两代"，不隔离"同代内不同线程"。
2. **读-写竞争在同一 tick 内**：温度阶段工作线程 A 读邻居 `heatCapacityCache[j]`（`787`），线程 B 正在重算 `heatCapacityCache[j]`（`746`）；首 tick 时 arena 内存未清零，读到的是垃圾值 [推断：`ArenaAllocator` 不保证清零]。
3. **读-读没问题**：`sendWater` 读 `self.waterMass[target]` 是交换前的稳定旧数组，所以安全。

**向"owner-computes 双缓冲"改造的最小方案（[归纳]）**：把上一节 §2 的三处散射改写成"本格只写自己的新槽"：

- 温度：`newTemp[i] = max(0, T_i) + Σ_j k_ij·A·dt/d·(T_j − T_i)/C_i + 太阳项 − 辐射项`——每格只读 6 个邻居旧 `T`，只写自己；能量守恒（因为 j 侧同样用自己的 C_j 计算反向项 `(T_i − T_j)`）。
- 水：`newWaterMass[i] = mass_i − Σ_j outflow(i→j) + Σ_j inflow(j→i)`，流出流入都由 i 从旧的 `waterMass`/`elevation` 计算（流入判据 `H_j > H_i`），无需任何跨块写；`sendWater` 变成返回标量或直接内联。
- 水汽平流：同理改通量形式（或干脆做保守的扩散项），不写 `newWaterVaporMass[neighbour]`。
- 植被：扩散同理（`ΔV_i = κ Σ_j (V_j − V_i)`，用旧值，写新数组 `newVegetation`）；CO₂/O₂ 每块私有累加（`@reduce(.Add, …)` 的标量版）后主线程串行合并且在这步同步更新 `averageCO2Mass` 需留到 barrier 之后。

---

## 4. 线程池 / Job 系统：分块并行、写-写竞争、锁与死锁

### 4.1 `EventLoop` 与 `Job(ResultType)` 结构

`src/loop.zig` 是 204 行无依赖的"全局任务队列 + 固定线程池"：

- **任务**：`const Task = struct { fnPtr: *const fn (?*anyopaque) void, userdata: ?*anyopaque };`（`loop.zig:7-10`），放在 `std.DoublyLinkedList(Task)`（`loop.zig:2`）里，`TaskStack.Node` 是侵入式节点。
- **`Job(ResultType)`**（`loop.zig:12-130`）：字段 `loop`、`result`、`completed: std.atomic.Value(bool)`、`toNotify: ?*Self`、`node: TaskStack.Node`、`has_node: bool`。API：
  - `create(loop)`：`loop.allocator.create(Self)`，初始化 `completed=false`（`25-29`）；
  - `call(func, args)`：把 `func` 包进一个 comptime 生成的 `wrapper` 函数；wrapper 参数 `WrapperArgsType{ job, funcArgs, allocator }` 单独 `create`（`64-65`），node 的 `fnPtr = wrapper`、`userdata = args_ptr`；然后 `taskStackMutex.lock()` → `taskStack.append(&self.node)`（`72-74`）。**`call` 只能调用一次**（`38-40` panic），且函数返回类型必须等于 `ResultType`（`75-77` 编译期报错）；
  - `get()`：`while (completed.load(.acquire) == false) std.time.sleep(1000);`（`81-87`，1 µs 轮询）；`peek()` 不等待（`89-95`）；`isCompleted()` 一次 acquire load（`97-99`）；
  - `wait()` = `get()` + `deinit()`（销毁 Job 结构本身，`110-115`）；**销毁由等待者做**（`loop.allocator.destroy(self)`），wrapper 只销毁 `WrapperArgsType`（`58`）；
  - `notify(value)`：写 `result`、`completed.store(true, .release)`，若 `toNotify` 存在递归通知（`117-124`）；`then(next)` 设置 `toNotify`（`101-107`，重复设置 panic，TODO 支持多个）。**全仓库没有任何地方使用 `then`/`completed()`**（grep 证实），属于未启用的链式任务设施。
- **`EventLoop`**（`loop.zig:133-204`）：`allocator`、`taskStack`、`taskStackMutex: std.Thread.Mutex`、`events: usize`、`threads: []Thread`。
  - `start(allocator)`：`cpuCount = std.math.floorPowerOfTwo(usize, try Thread.getCpuCount())`（`153`），√ 取 2 的幂后 `alloc` 线程数组、`Thread.spawn(.{}, workerLoop, .{self, threadId})`（`158-160`）——**主线程不参与执行任务**；
  - `workerLoop`：`while (self.events > 0)`（`167`，非原子读）→ 加锁 `popFirst`（FIFO）→ 解锁 → 调 `node.data.fnPtr(node.data.userdata)`；成功后 `sleepTime /= 2`；队列空则 `sleep(sleepTime)` 并把 `sleepTime += 100 µs` 夹在 `[0, 50 ms]`，初值 `8 ms`（`165, 172-178`）。这是"劫盗式退避"：空闲越久睡越久，唤醒延迟最高 **50 ms**；
  - `beginEvent()`/`endEvent()`：主线程记账 `events±1`；`endEvent` 减到 0 时 `join` 所有线程、`free(self.threads)`、`self.* = undefined`（`183-198`）；
  - `getParallelCount()` 返回 `threads.len`（`201-203`）。

`main.zig` 里：`loop.beginEvent()`（351）→ `loop.start(allocator)`（353）→ 把整段 `updateLoop` 当作一个 `Job(void)` 投递（`368-376`）到线程池——也就是说**主线程跑渲染循环，更新循环和模拟分块共用同一个工作线程池**。`Planet.upload` 还会投递 `normalComputeJob`（后台法线重算），`Planet.deinit` 等它完成（`1638-1645`）。

### 4.2 分块并行模式（三处调度逐一对照）

三处调度代码**复制粘贴了同一段模板**（`planet.zig:1471-1488` 温度、`1502-1519` 水、`1586-1603` 植被）：

```zig
var jobs: [32]*Job(void) = undefined;
const parallelness = @min(loop.getParallelCount(), jobs.len);   // 上限 32 块
const pointCount = self.vertices.len;
var i: usize = 0;
while (i < parallelness) : (i += 1) {
    const start = pointCount / parallelness * i;
    const end = if (i == parallelness - 1) pointCount else pointCount / parallelness * (i + 1);
    const job = Job(void).create(loop) catch unreachable;
    job.call(simulateTemperature, .{ self, loop, options, start, end }) catch unreachable;
    jobs[i] = job;
}
i = 0;
while (i < parallelness) : (i += 1) jobs[i].wait();   // 自旋等待
```

要点：

- **静态均分、无动态负载均衡**：每块大小相同（最后一包多出余数），所有块同时入队后主更新线程 `wait()` 第一块——但 `wait()` 逐个等待 `jobs[0..parallelness]`，由于 FIFO 队列 + 各块等大，顺序问题不大；没有"等待全部完成"的 API，只有逐个 `wait()`；`wait()` 会 `deinit`（销毁 `Job`），若中途 panic 退出则泄漏。
- **每 tick 的堆分配**：每个分块 2 次 GPA 分配（`Job` + `WrapperArgsType`），三个阶段 × `parallelness`（典型 8 核 → 8 块）= **48 次分配/释放每 tick** [推导]，注释已承认（`planet.zig:1471`）。
- **温度/水/植被三阶段之间只有"逐块 wait"充当 barrier**，没有额外的内存屏障（acquire/release 只保护 `completed` 标志本身；worker 的写在 `notify` 的 release store 之前、更新线程的 `get` 是 acquire load ⇒ 对同一 Job 的写对等待者可见，这部分同步是正确的）。
- **分块任务读写的非局部性**：温度 `simulateTemperature` 中 `newTemp[neighbourIndex] +=`（`791`）、`heatCapacityCache[neighbourIndex]`（`787`）；水 `sendWater` 写 `newWaterMass[target[i]]`（`1373`）、水汽风循环写 `newWaterVaporMass[rightmostNeighbour]`（`1165`）与 `airVelocity[i]`（`1181`，只写自己）；植被写 `vegetation[neighbourIndex]`（`1434`）与全局 `averageCarbonDioxideMass/averageOxygenMass`（`1442-1443`）。**只有 airVelocity/rainfall/本格写入是 owner-computes**，其余全是跨块散射。

### 4.3 写-写竞争与数据竞争的代码级证据表

| # | 位置 | 竞争类型 | 共享对象与双方 | 触发条件 | 后果 |
|---|---|---|---|---|---|
| C1 | `planet.zig:791` vs 同文件 `826` | 写-写（RMW） | 分块 A 在格 i 计算 `newTemp[neighbourIndex] += gain`（邻居在分块 B）；分块 B 同时计算 `newTemp[i_B] += totalTemperatureGain` | 任何跨块相邻的顶点对（分块边界每块约 6 条边 ⇒ 每 tick 数十处） | 丢失更新；结果随线程调度变化、不可复现 [推断] |
| C2 | `planet.zig:787` vs `746` | 读-写 | 分块 A 读 `heatCapacityCache[邻居]`；分块 B 正重算 `heatCapacityCache[i_B]` | 同上；首 tick 读到未初始化 arena 内存 | 用旧/垃圾热容；首 tick 温差不可预测 [推断] |
| C3 | `planet.zig:1373` vs `1019` | 写-写 + 覆盖 | 分块 A `sendWater` 写 `newWaterMass[target] += t`；分块 B 在 `saveSimdVector(newWaterMass, i, mass - massToRemove)` 整向量覆盖（`1019`） | 分块 B 的 SIMD 向量块包含了被 A 写入的格，且 B 载入 `mass`（`978`）发生在 A 写之后 | A 注入的水被 B 的覆盖吞掉 → **水凭空减少**；"同向量掩码"（`1364-1368`）只防住了块内，防不住跨块 |
| C4 | `planet.zig:1165-1166` vs 同格 SIMD `1004` | 写-写（RMW） | 风循环分块 A `newWaterVaporMass[rightmostNeighbour] += share`、`-= share`；分块 B 的 SIMD 段 `saveSimdVector(newWaterVaporMass, i, vaporMass + vaporMassDiff)`（`1004`） | 水汽风循环在 SIMD 段之后（跨阶段 barrier 已隔开），但同一阶段内跨块 `+=`/`-=` 同格 | 丢更新；极端情况 `newWaterVaporMass[i]` 变负 → `1066` 的 `std.debug.assert` 在 Debug/ReleaseSafe 下崩溃 |
| C5 | `planet.zig:1434` vs 同格 `1450` | 写-写 + 覆盖 | 分块 A 向邻居写 `vegetation[邻居] += …`（读的是 `self.vegetation` 旧值）；分块 B 收尾 `self.vegetation[i] = newVegetation`（`1450`）覆盖 | 任何跨块邻居 | 扩散量丢失；植被数组还与渲染线程 `upload`（`577`）并发读写 |
| C6 | `planet.zig:1442-1443` | 写-写（非原子 f64） | 所有分块的 `self.averageCarbonDioxideMass -= gasMass*enoughCO2` / `averageOxygenMass += …` | 每 tick 全部块同时 | 丢更新 + 数据竞争（Zig/LLVM 可视为 UB）；数值上无足轻重但属于确定性缺陷 |
| C7 | `planet.zig:1418` | 写-写 | 每个分块都写 `self.plantColorWavelength` | 每 tick | 同值写入，良性；但仍是 data race |
| C8 | `planet.zig:546, 472` vs `upload` 内 `bufData` | 读-写跨线程 | `computeAllNormals` 后台 Job 写 `self.normals[i]`（`472`）；渲染线程 `upload` 读 `self.normals[i]`（`545`） | 每 10 次 upload 触发一次 | 作者注释承认："there could potentially be a data race … barely noticeable"（`468-470`）；Vec3 撕裂可产生瞬时法线跳变 |
| C9 | `planet.zig:472, 546` vs `simulate` | 读-写跨线程 | `computeAllNormals` 读 `self.transformedPoints`（`448, 450`）与 `verticesNeighbours`；渲染线程 `upload` 写 `self.transformedPoints[i]`（`546`）**同一线程**，但后台 job 在工作线程读 | 同上 | `transformedPoints` 在 `upload` 每帧全量重算，后台任务拿到的是混合版本 [推断] |
| C10 | 渲染线程 `play.zig:593` `for (planet.lifeforms.items)` | 读-写 | 主线程读 `lifeforms.items` 切片；更新线程持锁执行 `aiStep`（可能 `orderedRemove`/`addLifeform` 扩容） | 有兔子的任何时候 | 若 `addLifeform` 触发 ArrayList 扩容，主线程遍历的旧切片悬空 → use-after-free；主线程未加 `lifeformsLock`（`play.zig:593`），`mousePressed` 里加锁代码被注释（`play.zig:768-769`） |
| C11 | 渲染线程 `play.zig:268, 291` | 读-写 | 主线程 `getNearestPointTo(cameraPos)` 读 `transformedPoints`；同线程 `upload` 写 `transformedPoints` | 同线程顺序执行，安全 | 无（列此作对照） |
| C12 | 主线程 `play.zig:616-653` 工具直接改 `planet.waterMass/elevation/vegetation` | 读-写 | 工具在 `update()`（更新线程）里执行；但 `mousePressed`（主线程回调，`play.zig:760-771`）在 `PlaceLife` 时调用 `planet.addLifeform` 抢 `lifeformsLock` | 主线程回调与更新线程 `simulate` 重叠 | 主线程最多阻塞在锁上；若更新线程已死锁则渲染线程永久阻塞 |
| C13 | `loop.zig:139` `events: usize` 非原子 | 读-写（竞态） | 主线程 `endEvent` 写；工作线程 `workerLoop` 读 `self.events > 0` | 退出时 | 无同步的 UB 形式上；实践依赖 join 前的可见性 [推断] |
| C14 | `loop.zig:167-171` 与 `taskStack` | 竞态窗口（已加锁，实际安全） | `popFirst` 在锁内，`append` 在锁内 | — | 无；唯一问题是锁粒度全局单把 |

**对"双缓冲如何解决"的准确回答**：双缓冲解决的是 **C 类中"读旧写新"的跨阶段隔离**（渲染线程读的 `temperature`/`waterMass`/`waterVaporMass` 永远是完整快照，见 §3.4），它**不解决** C1–C7 的同代跨块散射、C8–C10 的线程间对非双缓冲数组（`normals`、`transformedPoints`、`vegetation`、`lifeforms`）的并发访问。作者在 `planet.zig:468-470` 的注释就是这种态度的自白；但 C3 的"水被覆盖吞掉"使水循环在并行下不守恒，C4 的负值还可能触发 Debug 断言，是实际会影响正确性的。

### 4.4 锁与死锁：代码级证据

**唯一一把互斥锁 `lifeformsLock: std.Thread.Mutex`**（`planet.zig:170`，Zig 标准库互斥量，不可重入）：

- `simulate` 在生命阶段加锁并 `defer unlock`（`planet.zig:1570-1571`），随后在持锁状态下循环调用 `lifeform.aiStep(self, options)`（`1572-1578`）。
- `Lifeform.aiStep` 的 `.gestation` 分支在妊娠到期时调用 `planet.addLifeform(lifeform)`（`life.zig:199-202`）；而 `addLifeform`（`planet.zig:1631-1636`）一进门就 `self.lifeformsLock.lock()`。
- ⇒ **同一线程在已持有 `lifeformsLock` 的情况下再次 `lock()` 同一把不可重入互斥锁**：标准库的实现（Windows SRWLock/CriticalSection 或 futex）会永久阻塞，更新线程卡死在 `lock()`；由于 `defer unlock` 永远执行不到，渲染线程若再调用 `addLifeform`（点 `PlaceLife` 工具，`play.zig:770`）也会阻塞在 `lock()`，整个程序冻结。触发路径完全可达：放两只兔子 → 距离 <100 且冷却为 0 且 1/100 概率怀孕（`life.zig:139-156`）→ 妊娠 `GESTATION_DURATION = 86400` 游戏秒（`life.zig:69, 189`）→ 到期进入 `.gestation` 分支 → 死锁。**结论：这是代码级可证明的自身死锁（self-deadlock）** [推断：基于 Zig 0.13 `std.Thread.Mutex` 非递归语义；本仓库未运行复现，但调用链无歧义]。
- 即便没有死锁（假设有人把 `addLifeform` 的锁去掉），还有 **迭代中扩容指针失效**：`simulate` 里的 `for (self.lifeforms.items, 0..) |*lifeform, i|` 在循环开始捕获了 `items` 切片；`aiStep` 里 `planet.addLifeform` 若触发 `ArrayList.append` 重分配，旧切片指针悬空、`lifeform` 指针失效 → use-after-free。作者在 `life.zig:203-205` 的注释（"Must return as the array list may have expanded, in which case the 'self' pointer is now invalid!"）说明他知道 `self` 会失效并通过 `return` 规避，但**没有规避外层 `simulate` 捕获的旧切片**——外层下次迭代读 `self.lifeforms.items`（重新读取字段，新指针）而 `lifeform` 指针来自旧切片？Zig 的 `for (slice) |*x|` 在每次迭代重新对同一 slice 取址；slice 本身是旧缓冲的 ptr+len（已释放）。所以 `i` 迭代到新长度内就会读已释放内存。在死锁存在的前提下这个 bug 被"遮住"了，但两个都得修。
- **另一处 ArrayList 迭代缺陷（单线程也触发）**：`aiStep` 死亡时 `planet.lifeforms.orderedRemove(index)`（`life.zig:220-229`），随后外层 `simulate` 的 `for` 自增 `i`——被删元素之后的那个兔子顶到了位置 `i`，但循环下一步是 `i+1` ⇒ **紧跟在死亡兔子后面的那只兔子本 tick 被跳过**（少执行一次 AI）[代码级推导]。`simulate` 里 `if (i >= self.lifeforms.items.len) break;`（`1573-1577`）只防越界，不修正跳跃。
- **`counter` 竞争/低核死锁**：参见 §4.2 与下文：
  - **1 核死锁**：`floorPowerOfTwo(1) = 1` 个工作线程（`loop.zig:153`）。`main.zig:368-376` 把 `updateLoop` 整个 `while (!window.shouldClose())` 循环作为 Job 投给线程池——占用唯一的 worker。更新循环在 `Planet.simulate` 里再投递分块 Job 并 `jobs[i].wait()` 自旋（`planet.zig:1486`、`loop.zig:81-87`）；此时没有任何空闲 worker ⇒ 分块永远不执行 ⇒ **首次 simulate 即永久卡死**（渲染线程仍能画但画面冻结在模拟前状态；退出时 `Planet.deinit` 还会自旋等 `normalComputeJob`，`1638-1645`）。多于 1 核时，若某次 `normalComputeJob` 与 updateLoop 各占一个 worker 也把并行度压到 1，但仍能跑。
  - 根因是**把长驻循环当作 Job 塞进线程池**，线程池没有"保留线程"或让调用线程参与执行（work-stealing/helping）的机制。正确做法：`updateLoop` 用独立 `Thread.spawn` 或主循环直接调用；worker 池只接收叶任务。
- **唤醒延迟**：空闲退避上界 50 ms（`loop.zig:178`）⇒ 每 tick 的三个阶段首个分块可能等待最多 50 ms 才开始，30 Hz 目标下会显著抖动 [推断]；作者没用条件变量。
- **`Job.wait()` 自旋**：`get()` 以 1 µs `sleep` 轮询（`loop.zig:84`）。模拟同步时更新线程在等分块时不会把 CPU 让给池（它不在池里）；但若池满（1 核场景）就是死锁。
- **状态切换竞争**：`Game.state` 是 `union(enum)`；`updateLoop`（工作线程）每帧用 `inline for (std.meta.fields(GameState))` 读 `game.state` 的 tag 与载荷（`main.zig:227-235`），主线程在渲染循环里收到鼠标事件调用 `game.setState(MainMenuState)`（`play.zig:945` 等）会 `NewState.init` 后覆盖 `self.state` 并 `deinitState()`（`main.zig:64-80`）——两者之间无锁无原子，`setState` 的 `deinit` 与 updateLoop 正在执行的 `PlayState.update` 可能重叠 ⇒ 悬垂 `self` 与数据竞争 [推断]。`Game.deinitJob` 字段的注释（`main.zig:40-48`）显示作者曾试图用 Job 延迟 deinit 规避"setState → deinit 踩自己栈"的问题，但 `deinitJob` 从未被赋值（grep 仅有声明和 `deinit` 里的读取），说明修复没落地。

### 4.5 并发设计的改法（面向自研的对照表）

| 问题 | Stella Dei 现状 | 自研建议 |
|---|---|---|
| 散射写 | 邻接无分区，多线程写邻居槽 | owner-computes：每格只写自己，读 6 邻居旧缓冲（热传导/水流/扩散都可写成守恒通量形式） |
| 双缓冲粒度 | 仅 temperature/water/vapor | 所有格量（含 vegetation、rainfall）都配 `new*`；不变量"旧缓冲只读、新缓冲只写"由类型系统（`const` 视图）保证 |
| 全局量归约 | 并行块内直接 `-=` 全局 f64 | 每块私有累加→主线程 barrier 后合并 |
| 任务分配 | 每 tick 堆分配 Job/闭包，静态均分 | 预分配固定池（FixedBufferAllocator/槽位数组），按块索引无捕获任务，避免每帧 malloc |
| 线程池形态 | `updateLoop` 占用 worker；无 helping；50 ms 睡眠 | 主循环独立线程；worker 用条件变量/futex 唤醒；等待者帮助执行队列任务 |
| 实体容器 | 锁内遍历 + `orderedRemove` + 迭代中扩容 | 稳定 ID + 延迟增删（swap-remove 到空闲表，tick 末统一处理）+ 帧开头快照长度 |
| 跨线程数据所有权 | 渲染线程裸读所有数组、后台法线 Job 直接读写 | 清晰的所有权：模拟线程产出"渲染快照"（或双缓冲+原子交换版本号），渲染线程只读快照 |
| 死锁防护 | 可重入锁缺失；调用链重入 | 锁只保护容器、不包住回调；或单线程实体阶段 + 事件队列 |

---
