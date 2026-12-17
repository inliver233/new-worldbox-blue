# 05-stella-dei 附录：结构化速查、公式与证据索引

本附录是 `reports/05-stella-dei/REPORT.md` 的配套材料，所有路径相对 `repos/05-stella-dei/`。标注约定：`[推断]` 为未运行验证的代码级推断，`[推导]` 为由源码常量/公式计算出的数值，`[归纳]` 为跨多处代码的总结。行号基于 commit `006940ad6bf31d7d7dac9188d3bd8f26521268c2`。

## A. 数据结构字段表

### A.1 测地网格（`IcosphereMesh`，`src/utils.zig:28-35`）

| 字段 | 类型 | 内存布局 | 语义 |
|---|---|---|---|
| `vao` | `[8]gl.GLuint` | 8×4B | 8 个卦限各一套 VAO（`octants=true` 时）；`octants=false` 仅用 `vao[0]` |
| `vbo` | `gl.GLuint` | 4B | 顶点缓冲：在 `Planet` 中经 `bufData` 重排为 `pos+normal+temp+water+veg` |
| `num_points` | `usize` | 8B | `vertices.len / 3`；n 级细分 = `10·4^n+2`（n=7 → 163,842） |
| `num_elements` | `[8]c_int` | 32B | 各卦限索引数量；`octants=false` 时未初始化 |
| `vertices` | `[]const f32` | 切片头 16B + 3×4B/点 | 单位球 xyz 交错；CPU 侧保留，`Planet.vertices` 另复制为 `[]Vec3` |
| `indices` | `[]const gl.GLuint` | 切片头 + 3×4B/三角形 | 三角形索引；同时是 `computeNeighbours` 的输入 |

生成参数：基础正二十面体 12 顶点 20 面（`src/utils.zig:7-24`），每次细分对每条边取中点并归一化（`src/utils.zig:37-62`），用 `std.AutoHashMap(IndexPair, GLuint)` 做边→新顶点去重（`src/utils.zig:36, 41-42`）；`octants=true` 时按三角形重心符号把索引分到 8 个 EBO（`src/utils.zig:137-179`）。

### A.2 SoA 气候数组（`Planet`，`src/simulation/planet.zig:96-180`）

| 数组 | 元素类型 / 单位 | 对齐 | 每点字节 | 写入阶段 |
|---|---|---|---|---|
| `vertices` | `Vec3`（单位方向） | 普通 | 12 | 生成后只读 |
| `transformedPoints` | `Vec3`（带高程×10 的世界坐标） | 普通 | 12 | 每帧 `upload`（`planet.zig:538-552`） |
| `normals` | `Vec3` | 普通 | 12 | 每 10 次上传后台算（`planet.zig:523-527, 463-474`） |
| `verticesNeighbours` | `[6]u32` | 普通 | 24 | `generate` 时一次（`planet.zig:204-232`） |
| `elevation` | `f32` km | `VECTOR_ALIGN` | 4 | 生成 / 工具 / 地球贴图 |
| `waterMass`、`newWaterMass` | `f32` 10⁹kg | 对齐 | 4+4 | `simulateWater` + swap |
| `waterVaporMass`、`newWaterVaporMass` | `f32` 10⁹kg | 对齐 | 4+4 | 同上 |
| `temperature`、`newTemperature` | `f32` K | 对齐 | 4+4 | `simulateTemperature` + swap |
| `heatCapacityCache` | `f32` J/K | 普通 | 4 | 温度阶段开头重算（`planet.zig:742-748`） |
| `airVelocity` | `Vec2` km/s | 普通 | 8 | 风阶段（`planet.zig:1095-1182`） |
| `airPositionError` | `Vec2` km | 普通 | 8 | 风平流（`planet.zig:1171-1178`） |
| `rainfall` | `f32` 任意 | 普通 | 4 | 水汽阶段（`planet.zig:1041, 1080`） |
| `vegetation` | `f32` [0,1] | 对齐 | 4 | `simulateVegetation` / 工具 |
| `bufData` | `f32` 9N+1 | 普通 | 36 | 每帧 `upload` 重填（`planet.zig:537-577`） |
| `lifeforms` | `ArrayListUnmanaged(Lifeform)` | arena | 变长 | 生命/`addLifeform` |

总计约 152B/点（n=7 约 24.9MB），另有 mesh CPU 副本约 4MB [推导]。双缓冲（`newTemperature`、`newWaterMass`、`newWaterVaporMass`）使读旧写新可在单线程内成立，但跨分块写-写仍未隔离（`planet.zig:791, 1373, 1434`；见第 D 节）。

### A.3 实体（`Lifeform`，`src/simulation/life.zig:16-50`）

| 字段 | 类型 / 初值 | 说明 |
|---|---|---|
| `position` | `Vec3` | 欧氏世界坐标，受向心重力拉回球面（`life.zig:209-217`） |
| `velocity` | `Vec3 = 0` | 同上 |
| `kind` | `enum { Rabbit }` | 唯一物种 |
| `state` | `union(enum) {wander, go_to_point: Vec3, gestation: {since: f64}}` | FSM；`gestation.since` 为游戏秒 |
| `timeBorn` | `f64` | 出生 `gameTime` |
| `prng` | `DefaultPrng` | 按毫秒时间戳播种（同毫秒同 seed） |
| `sexualCriteria` | `f32 = 0.1` | 求偶门槛；自然下限 0.3、产后 25 |
| `reproductionCooldown` | `f32 = 0` | 产后 3600s |
| `genome` | `Genome{gender}` | 占位，未被读取 |
| `satiety` | `f32 = 100` | 每秒 −0.001；<10 死 |

### A.4 时间与选项（`SimulationOptions`，`src/simulation/planet.zig:681-690`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `dt` | `f32` | 真实帧间隔（秒） |
| `solarConstant` | `f32` | W/m²，默认 1361 |
| `planetRotationTime` | `f32` | 默认 86400 秒 |
| `gameTime` | `f64` | 累计游戏秒 |
| `timeScale` | `f32 = 1` | 游戏秒/现实秒，默认 21600；>40000 注释称有 bug |
| `solarVector` | `Vec3` | 太阳方向（赤道面内由 `sunPhi` 旋转） |

## B. 关键常量参数表

| 分类 | 常量 | 数值 | 锚点 |
|---|---|---|---|
| 网格 | 半径 / 细分（Play Release） | 5000 km / n=7（163,842 点） | `src/states/play.zig:206-208` |
| 网格 | 主菜单细分（Release） | n=8（655,362 点） | `src/states/main_menu.zig:50` |
| 网格 | 高程夸张 | ×10 | `src/simulation/planet.zig:438, 542` |
| 生成 | 地形噪声幅度 | `min(radius/2, 15)` km；海平面 ±5km | `src/simulation/planet.zig:344, 354` |
| 生成 | 大气组成/总质量 | N₂ 78.084%、O₂ 20.946%、CO₂ 0.6%；5.15×10¹⁸ kg | `src/simulation/planet.zig:329-335` |
| 生成 | 初始温度 | 生成后 `PlayState.init` 重置 293.15 K | `src/states/play.zig:219-221` |
| 热学 | 比热 | 地面 700、水 4184、冰 2093 J·kg⁻¹·K⁻¹ | `src/simulation/planet.zig:704-706` |
| 热学 | 每点质量 | `area×0.1 m×5513 kg/m³` | `src/simulation/planet.zig:710-712` |
| 热学 | 导热放大 | ×10；地面 1.0、水 0.6089 W·m⁻¹·K⁻¹ | `src/simulation/planet.zig:755-757` |
| 热学 | σ / 发射率 | 5.670374×10⁻⁸ / 0.93 | `src/simulation/planet.zig:812-815` |
| 热学 | 太阳常数 | 1361 W/m²（UI 200–5000 可调） | `src/states/play.zig:133, 892-897` |
| 水 | 水密度 | 1000 kg/m³ | `src/simulation/planet.zig:477` |
| 水 | 径流份额 | `min(0.00002*dt/(6·iter), 1/7)` | `src/simulation/planet.zig:963` |
| 水 | 降水阈值 | RH>0.95、T<373.15K、总高<15km | `src/simulation/planet.zig:1072-1075` |
| 水 | 降水速率 | `min(mass, 0.5*dt*mass/100000)` | `src/simulation/planet.zig:1076` |
| 水 | 降水衰减 | `rainfall *= 1 - dt/86400` | `src/simulation/planet.zig:1041` |
| 水 | Tetens LUT | 0–1000 K、步长 1 K、1000 项 | `src/simulation/planet.zig:1249-1266` |
| 风 | 科氏尺度 | `2π/T · radius/500000` | `src/simulation/planet.zig:1094` |
| 风 | 阻力系数 / 黏度 | Cd=1.55；20°C 空气黏度公式 | `src/simulation/planet.zig:1092, 1109-1119` |
| 风 | 单步平流上限 | `meanDistanceKm` | `src/simulation/planet.zig:1123-1125` |
| 植被 | 深水阈值 | `waterMass ≥ 1_000_000`（≈520 m 水深 [推导]） | `src/simulation/planet.zig:1430` |
| 植被 | 扩散/衰减 | +1e-6·dt·veg；枯 −1e-4·dt；过热 −1e-5·dt | `src/simulation/planet.zig:1430-1447` |
| 植被 | CO₂→O₂ | `gasMass = veg·dt·0.1/area` | `src/simulation/planet.zig:1440-1444` |
| 生命 | 妊娠 / 性成熟 / 寿命 | 86400 / 43200 / 10×86400 游戏秒 | `src/simulation/life.zig:69-70, 86` |
| 生命 | 吃饱/饥饿阈值 | 吃：satiety<80；饿死：<10 | `src/simulation/life.zig:97, 85` |
| 生命 | 温度死线 / 趋避 | 死 >333.15K；避热 >303.15K；避冷 <278.15K | `src/simulation/life.zig:84, 109, 121` |
| 生命 | 深水死线 | `waterMass > 1` 且 T>273.15K（≈0.5mm 水深 [推导]） | `src/simulation/life.zig:83` |
| 生命 | 求偶距离 / 概率 | <100 直接；<400 接近；1/100 受孕；拒绝 +0.05 | `src/simulation/life.zig:139-157` |
| 存档 | 元数据格式 | `format_version = 0`、JSON 缩进制表符 | `src/states/play.zig:1078-1099` |
| 渲染 | 高度夸张 / z 偏移 | ×10；0.1 km（TODO 按距离缩放） | `src/simulation/planet.zig:438, 586` |
| 渲染 | 后处理目标 | 2×RGB16F + DEPTH_COMPONENT FLOAT | `src/renderer.zig:451, 462` |
| 渲染 | 大气散射步数 | 光学深度 10 点、入射散射 10 点 | `src/shaders/postprocess.fs:64, 77` |

## C. 核心公式与伪代码

### C.1 温度阶段（`simulateTemperature`，`src/simulation/planet.zig:716-880`）

**公式**：

- 热容：`cp = approxExp(-waterMass/2e6) · (700 − cp_water) + cp_water`，其中 `cp_water = 4184`（T>273.15K）或 `2093`；`C = cp · (area · 0.1 · 5513)`。
- 邻居传导（仅 `dT = T_nb − T_i < 0`）：`q = −k · dT / sqrt(area)`；`Q = q · area · dt_eff`；`ΔT_nb = Q / C_nb`；`ΔT_i −= ΔT_nb`。`k = approxExp(-waterMass/2) · (10 − 6.089) + 6.089`（因为 0.6089×10=6.089）。
- 太阳：`s = max(0, dot(n̂, solarVec))`；`ΔT_i += solarConstant · s · area · dt_eff / C_i`。
- 辐射：`E = σ T_i⁴ · 0.93`；`GH = min(0.9E, (h2o·4 + co2·40) · ln(E) · 64000)`，`h2o = waterVaporMass_i / area`、`co2 = averageCO2Mass / area`；`ΔT_i −= (E − GH) · area · dt_eff / C_i`。
- 其中 `dt_eff = dt · timeScale`，且同一 `C_i` 用于第 i 点自身能量收支，邻居升温用 `C_nb`（注释假设材质相同）。

**伪代码**：

```text
for each chunk [start, end):
    for i in chunk: heatCapacity[i] = heatCapacity(i, area)
    for i in chunk:
        gain = 0
        for nb in neighbours(i):                 # 6 个槽位
            dT = T[nb] - T[i]
            if dT < 0:
                Q = (-k(i) * dT / meanDist) * area * dt_eff
                g = Q / heatCapacity[nb]
                newT[nb] += g; gain -= g         # 跨块写竞争
        gain += solarConstant * max(0, dot(norm(i), solarVec)) * area * dt_eff / C[i]
        E = sigma * T[i]^4 * 0.93
        gh = min(0.9*E, (h2o*4 + co2*40) * ln(E) * 64000)
        gain -= (E - gh) * area * dt_eff / C[i]
        newT[i] += gain
swap(temperature, newTemperature)
```

### C.2 水/水汽/风阶段（`simulateWater`，`src/simulation/planet.zig:951-1184`）

**公式**：

- 理想气体：`P_v = m · k_B · T / D`，`D = (area·12000) · 18.015 / 1e12 / N_A`（`getSubstanceDivider`，`planet.zig:1324-1335`）；`RH = P_v / P_sat(T)`。
- 饱和蒸气压（Tetens）：`P_sat(T) = 0.61078 · exp(17.27·(T−273.15)/(T−34.85)) · 1000`（`planet.zig:1244`）。
- 径流：`shared_j = w_j · share`；`T_j = elevation_j + w_j · kmPerWaterMass`；若 `T_i > T_j`，`transmit = min(shared, shared · (T_i − T_j)/kmPerWaterMass / 2)`；`w_j += transmit`，`w_i −= Σ transmit`。
- 降水：若 `RH > 0.95`、`T < 373.15`、`elevation_i + w_i·kmPerWaterMass − radius < 15`：`diff = min(m_v, 0.5·dt·m_v/1e5)`；`w_i += diff`、`m_v −= diff`、`rainfall_i += diff/dt·86400`。
- 风：`v_i += (spinRate · 2 sin(lat) · dt, 0)`（卡氏项）；`F_drag = ½·(v·10)²·1.55·A/area`；`v_i −= v̂_i · clamp(F_drag · dt, 0, v·10/20)`；`v_i *= (1 − μ)`，`μ ≈ 1.81e-5`。

**伪代码**：

```text
dt_eff = dt * timeScale
share = min(0.00002 * dt_eff / 6, 1/7)
for i in SIMD blocks:                       # 仅当 dt_eff < 21600
    if T > 373.15: mass -= min(mass, 0.1*area*dt_eff); vapor += ...
    RH = partialPressure(T, vapor) / Psat(T)
    if RH < 1 and T > 273.15: vapor += min(max(eqMass(T) - vapor, 0), mass)
    shared = mass * share
    for 6 directions: massToRemove += sendWater(nb, shared, totalHeight)
    newWaterMass[i] = mass - massToRemove
for i in points:
    if RH > 0.95 and T < 373.15 and surfaceHeight < 15:
        cond = min(vapor, 0.5*dt_eff*vapor/100000)
        newWaterMass[i] += cond; newWaterVaporMass[i] -= cond; rainfall[i] += cond/dt_eff*86400
    compute wind: coriolis + drag + viscosity; advect vapor 1/4 to rightmost neighbour
swap(waterMass, newWaterMass); swap(waterVaporMass, newWaterVaporMass)
```

### C.3 植被与气体（`simulateVegetation`，`src/simulation/planet.zig:1402-1452`）

**公式**：

- 恒星色温：`solarIrrCoeff = solarConstant · area · N`；`T_star = (solarIrrCoeff/σ)^(1/8) · 4`；`λ_max = 0.002897729 / T_star`；`plantColorWavelength = λ_max · 1e9` nm（`planet.zig:1412-1418`）。
- 每点：`veg_i −= (waterMass_i ≥ 1e6) · 1e-4 · dt_eff`；对每个邻居 `if veg_nb < veg_i: veg_nb += 1e-6 · dt_eff · veg_i`。
- 光合：`gas = veg_i · dt_eff · 0.1 / area`；`enough = (averageCO2Mass > gas)`；`averageCO2Mass −= gas·enough·solarCoeff`；`averageO2Mass += gas·enough·solarCoeff`；`veg_i −= (1 − enough·solarCoeff)·dt_eff·1e-5`。
- 过热：`T_i > 353.15K` 时 `veg_i −= dt_eff·1e-5`；最终 `clamp(veg, 0, 1)`。

**伪代码**：

```text
for i in chunk:
    v = vegetation[i]
    if waterMass[i] >= 1_000_000: v -= 0.0001 * dt_eff
    for nb in neighbours(i):
        if vegetation[nb] < v: vegetation[nb] += 0.000001 * dt_eff * v   # 跨块写
    gas = v * dt_eff * 0.1 / meanPointArea
    co2ok = averageCO2Mass > gas
    if co2ok:
        averageCO2Mass -= gas * solarCoeff; averageO2Mass += gas * solarCoeff
    v -= (1 - solarCoeff*co2ok) * dt_eff * 1e-5
    if temperature[i] > 353.15: v -= dt_eff * 1e-5
    vegetation[i] = clamp(v, 0, 1)
```

> 注：`averageCO2Mass/averageO2Mass` 为全行星共享标量，分块并行时每块都会累加/扣减，存在数据竞争（`planet.zig:1440-1444`）。

## D. 端到端调用链（精简版）

### D.1 主循环与模拟、渲染并发

```text
main_wrap (main.zig:294)
├─ GPA + glfw.init + Window.create(GL 4.0→3.3 回退)           main.zig:295-332
├─ gl.load(getProcAddress)                                    main.zig:342
├─ Renderer.init (编译 6 组 @embedFile 着色器 + nanovg)       renderer.zig:32-78
├─ EventLoop.start → floorPowerOfTwo(cpuCount) 个 worker      loop.zig:152-161
├─ game.setState(MainMenuState | SplashScreenState)           main.zig:358-364
├─ updateLoopJob.call(updateLoop)                             main.zig:368-376
│    └─ updateLoop: 每 ~33.3ms 调 state.update(dt)            main.zig:219-239
│         └─ PlayState.update → planet.simulate               play.zig:607-700
│              ├─ Job 分块: simulateTemperature (+swap)       planet.zig:1466-1491
│              ├─ Job 分块: simulateWater (+swap)             planet.zig:1493-1528
│              ├─ lifeformsLock: Lifeform.aiStep ×N           planet.zig:1566-1582
│              └─ Job 分块: simulateVegetation                planet.zig:1584-1603
└─ 主线程渲染循环: render → pollEvents → swapBuffers          main.zig:381-393
     ├─ gl.clear + renderer.framebufferSize                  main.zig:188-195
     ├─ state.render → PlayState.render → renderScene        play.zig:242-603
     │    └─ planet.upload + renderNoUpload                  planet.zig:508-614
     └─ renderer.startUI → state.renderUI → renderer.endUI   main.zig:206-216
```

### D.2 输入 → 工具 → 模拟 → 渲染 → 存档

```text
GLFW 鼠标/键盘事件 (main.zig:110-186, 250-254)
  → PlayState.mousePressed / mouseMoved / keyCallback        play.zig:722-836
       mouseMoved: 反投影射线 + O(N) 最近点 → selectedPoint   play.zig:795-836
       keyCallback: Esc/F3/F5/F6/Space/kp± 切换状态            play.zig:722-758
  → renderUI: ui.toolButton 命中 → selectedTool = .RaiseTerrain  play.zig:975-977
  → 下一 tick PlayState.update: elevation[selectedPoint] += 0.4  play.zig:633-642
  → planet.simulate(...)                                      play.zig:684-692
  → 渲染线程 planet.upload 重算 transformedPoints + bufferSubData  planet.zig:538-577
  → renderNoUpload 绘制 8 卦限 VAO                             planet.zig:609-614
  → Esc → UI Save 按钮 → defer_saveGame = true                play.zig:941-943
  → 下一 tick update 末尾 saveGame() 写 saves/abc/*            play.zig:713-719, 1073-1137
```

### D.3 实体生育链（含风险点）

```text
Planet.simulate (planet.zig:1570)  lock(lifeformsLock)
  → Lifeform.aiStep (life.zig:72)
      gestation 到期 (life.zig:188-206)
        → planet.addLifeform (life.zig:200) → lock(lifeformsLock) 再次加锁 [planet.zig:1632]  # 非递归锁 → 死锁 [推断]
        → ArrayList.append (arena) 可能扩容 → return 防 self 失效 (life.zig:203-205)
      shouldDie → orderedRemove (life.zig:219-230)  # 遍历索引错位由 planet.zig:1573-1577 break 掩盖
  → 渲染线程 play.zig:593-602 遍历 lifeforms 逐只 drawArrays（与 aiStep 无锁共享）
```

## E. 证据锚点索引（逐条核对存在）

| # | 锚点 | 证据内容 |
|---|---|---|
| 1 | `src/main.zig:22-27` | `GameState` 四态 tagged union |
| 2 | `src/main.zig:64-80` | `setState` 编译期反射切换；先 init 后 deinit |
| 3 | `src/main.zig:219-239` | `updateLoop` 30Hz 预算与 `dt` 平滑 |
| 4 | `src/main.zig:237` | `sleep((16666666 * 2) -| elapsed)` |
| 5 | `src/main.zig:358-364` | Debug 跳过 Splash 开场 |
| 6 | `src/main.zig:398-404` | 唯一且参数不匹配的测试 |
| 7 | `src/loop.zig:37-78` | `Job.call` 闭包包装与任务入队 |
| 8 | `src/loop.zig:81-87` | `Job.get` 1µs 轮询等待 |
| 9 | `src/loop.zig:153` | `floorPowerOfTwo(getCpuCount())` 线程数 |
| 10 | `src/loop.zig:163-181` | `workerLoop` 退避睡眠 8→50ms |
| 11 | `src/utils.zig:37-62` | `vertexForEdge` 边中点去重归一化 |
| 12 | `src/utils.zig:149-179` | 8 卦限 EBO 拆分 |
| 13 | `src/simulation/planet.zig:12` | `USE_OPENCL = false` |
| 14 | `src/simulation/planet.zig:25-31` | `VECTOR_SIZE` 与 SIMD 向量定义 |
| 15 | `src/simulation/planet.zig:177` | `verticesNeighbours: [][6]u32` |
| 16 | `src/simulation/planet.zig:204-232` | `computeNeighbours`/`appendNeighbor` 哨兵自指 |
| 17 | `src/simulation/planet.zig:258-276` | arena 分配与 `alignedAlloc` |
| 18 | `src/simulation/planet.zig:329-335` | 大气总量与 N₂/O₂/CO₂ 体积分数 |
| 19 | `src/simulation/planet.zig:344-366` | 海平面 ±5km、Perlin 地形与初始温度 |
| 20 | `src/simulation/planet.zig:384-395` | 顶点属性位置 0–4 与 VBO 布局 |
| 21 | `src/simulation/planet.zig:438` | `HEIGHT_EXAGGERATION_FACTOR = 10` |
| 22 | `src/simulation/planet.zig:468-470` | 承认上传/法线竞争"几乎看不出" |
| 23 | `src/simulation/planet.zig:523-527` | 法线每 10 次上传后台重算 |
| 24 | `src/simulation/planet.zig:555-577` | 每帧 `bufferSubData` 全量上传 5 组数据 |
| 25 | `src/simulation/planet.zig:586` | `zFightingOffset = 0.1`（TODO 按距离缩放） |
| 26 | `src/simulation/planet.zig:609-614` | 8 卦限全画、无剔除 |
| 27 | `src/simulation/planet.zig:667-679` | `getNearestPointTo` O(N) 暴力最近点 |
| 28 | `src/simulation/planet.zig:687` | timeScale >40000 可能出 bug 注释 |
| 29 | `src/simulation/planet.zig:694-699` | `approxExp = 1/(1-x)` |
| 30 | `src/simulation/planet.zig:702-714` | `computeHeatCapacity` 与 0.1m×5513 假设 |
| 31 | `src/simulation/planet.zig:752` | 精确温度路径阈值 `rotationTime/4` |
| 32 | `src/simulation/planet.zig:755-757` | 导热系数放大 10 倍 |
| 33 | `src/simulation/planet.zig:791` | `newTemp[neighbourIndex] +=` 跨块写 |
| 34 | `src/simulation/planet.zig:812-825` | σ、发射率、温室公式 |
| 35 | `src/simulation/planet.zig:963` | `shareFactor` 稳定性限幅 |
| 36 | `src/simulation/planet.zig:972` | 液态水流动阈值 `dt < 86400/4` |
| 37 | `src/simulation/planet.zig:983-1005` | 沸腾与 RH 蒸发 SIMD 逻辑 |
| 38 | `src/simulation/planet.zig:1043-1065` | `if (false)` 关闭的气压梯度风 |
| 39 | `src/simulation/planet.zig:1072-1082` | 降水条件与速率、delta 累计 |
| 40 | `src/simulation/planet.zig:1092-1094` | 空气黏度、`spinRate` |
| 41 | `src/simulation/planet.zig:1149-1177` | 水汽平流到最右邻居 + 位置误差 |
| 42 | `src/simulation/planet.zig:1249-1266` | comptime Tetens 1000 项查找表 |
| 43 | `src/simulation/planet.zig:1337-1377` | `sendWater` 水位差径流与跨块写 |
| 44 | `src/simulation/planet.zig:1411-1418` | 维恩位移→植物色波长 |
| 45 | `src/simulation/planet.zig:1430-1448` | 植被深水/扩散/CO₂-O₂/过热 |
| 46 | `src/simulation/planet.zig:1461-1491` | 温度双缓冲拷贝、并行与 swap |
| 47 | `src/simulation/planet.zig:1495-1528` | `dt < 15000` 水体开关与 swap |
| 48 | `src/simulation/planet.zig:1531-1533` | 地质空壳与 `and false` 陨石 |
| 49 | `src/simulation/planet.zig:1566-1582` | 生命锁内遍历与 `timeScale<100000` |
| 50 | `src/simulation/planet.zig:1631-1636` | `addLifeform` 再次加锁 |
| 51 | `src/simulation/life.zig:16-50` | `Lifeform` 字段与 FSM union |
| 52 | `src/simulation/life.zig:72-93` | `aiStep` 入口：最近点、衰减、死亡条件 |
| 53 | `src/simulation/life.zig:97-132` | 进食与趋温 |
| 54 | `src/simulation/life.zig:134-177` | 求偶/交配/游走 |
| 55 | `src/simulation/life.zig:180-206` | `go_to_point` 与妊娠生产 |
| 56 | `src/simulation/life.zig:209-230` | 重力/积分/`orderedRemove` |
| 57 | `src/states/play.zig:131-149` | axialTilt/solarConstant/rotationTime/timeScale |
| 58 | `src/states/play.zig:206-210` | 半径 5000、Debug 6 / Release 7 细分 |
| 59 | `src/states/play.zig:219-221` | 开局重置温度 293.15K |
| 60 | `src/states/play.zig:316-322` | 窗口变化重建 framebuffer/blur |
| 61 | `src/states/play.zig:336-392` | 高光提取与 4 次乒乓 Bloom |
| 62 | `src/states/play.zig:430-432` | `renderGameTime += timeScale/fps` |
| 63 | `src/states/play.zig:552` | `planet.render(loop, displayMode, axialTilt)` |
| 64 | `src/states/play.zig:593-602` | 逐兔 `drawArrays` |
| 65 | `src/states/play.zig:616-653` | 7 种工具的效果与限幅 |
| 66 | `src/states/play.zig:684-700` | 调用 simulate 与按实测耗时推进 gameTime |
| 67 | `src/states/play.zig:713-719` | `defer_saveGame` 执行 |
| 68 | `src/states/play.zig:722-758` | 快捷键分发 |
| 69 | `src/states/play.zig:795-836` | 鼠标反投影拾取 O(N) |
| 70 | `src/states/play.zig:963-983` | 工具栏按钮与 PlaceLife 复用键 |
| 71 | `src/states/play.zig:1073-1137` | `saveGame` 文件与数组顺序 |
| 72 | `src/states/play.zig:1139-1143` | `deinit` 未释放 blurFramebuffer 等 |
| 73 | `src/states/main_menu.zig:50` | 主菜单 n=7/8 与地球贴图回退 |
| 74 | `src/states/main_menu.zig:189-193` | Load Planet 空回调 |
| 75 | `src/shaders/terrain.fs:125-129` | 选中点蓝色高亮 |
| 76 | `src/shaders/terrain.fs:131-153` | 温度/水汽/风/降水 4 种数据视图 |
| 77 | `src/shaders/postprocess.fs:64-77` | 10 点 opticalDepth 与 inScattering |
| 78 | `src/shaders/postprocess.fs:239-241` | 曝光与色调映射 |
| 79 | `src/renderer.zig:343-349` | `@embedFile` 内嵌着色器 |
| 80 | `src/ui.zig:40-44` | 名称键控状态查表与回写 |

## F. 术语速查

| 术语 | 本项目含义 | 备注 |
|---|---|---|
| icosphere / 测地网格 | 从正二十面体细分并归一化到球面的三角网格 | 6 邻居表（12 个 5 度顶点），非六边形精确对偶 |
| 点 / point | 网格顶点，也是所有模拟量的最小单元 | 与"单元格"同义，但没有面中心数据 |
| `waterMass` 单位 | 10⁹ kg 每点 | 1 单位在 n=7 ≈ 0.52 mm 水深 [推导] |
| `kmPerWaterMass` | 1 单位水质量对应的水深 km | `planet.zig:476-486` |
| RH | 相对湿度 = 水汽分压 / 饱和蒸气压 | Tetens + LUT |
| shareFactor | 每步分给 6 个邻居的水比例上限 | `min(0.00002·dt/6, 1/7)` |
| 双缓冲 | `newTemperature/newWaterMass/newWaterVaporMass` | 先 memcpy，再写 new，末尾 swap |
| `Job(ResultType)` | 线程池任务句柄 | `loop.zig:12-130` |
| `displayMode` | Normal/Temperature/WaterVapor/WindMagnitude/Rainfall | F5 切换 |
| GameTool | 7 个玩家工具（含 None） | `play.zig:87-99` |
| `gameTime` | 游戏累计秒；用实测 simulate 耗时 × `timeScale` 推进 | 不是累加 dt |
| `renderGameTime` | 渲染用平滑时间；每帧 +`timeScale/fps`，update 后对齐 | `play.zig:430-432, 699` |
| 卦限（octant） | 按三角形重心 XYZ 符号划分的 8 个索引组 | 仅用于拆 EBO，未做剔除 |

## G. 未验证项与风险清单

1. 未编译、未运行：所有并发写-写竞争、非递归锁死锁、`Game.state` 切换竞争、测试无法编译、`IcosphereMesh.deinit` 不删 GL 对象等均为代码级 [推断]，未用 ThreadSanitizer/实际运行复现。
2. 物理参数（导热×10、温室系数 64000、0.1m 地壳厚度、热容除以 1.75 的粗路径）均为作者经验值，未做能量守恒或数值稳定性验证；`[推导]` 数字按 n=7、半径 5000km 计算，其他细分/半径会变。
3. `simulation.cl` 与 CPU 实现字段/逻辑不一致（`planet.zig:681-690` vs `simulation.cl:7-15, 35-38, 75-84`），若启用 OpenCL 需重写。
4. 未通读 `deps/` 内嵌库与 `skybox/sun/entity` 的部分着色器；GitHub 7 个 open issues、itch demo 二进制未核对；本地 git 为单 squash 提交，无法追溯历史设计变更。
5. README 宣称的 civilizations / 可解锁神迹能力在源码中不存在，本附录不作功能假设。

## H. 深读札记：逐模块关键机制解读

以下札记是对核心源文件全文精读后的补充说明，回答“它怎么做的、为什么这么做、代价是什么”，与 `READING_LOG.md` 逐行对应。

### H.1 入口与状态机（`src/main.zig`）

入口把“窗口事件 + 渲染”放在主线程，把“模拟更新”放进线程池：`main_wrap` 先调用 `EventLoop.start` 起工作线程并 `beginEvent()` 占住循环不退出，再把 `updateLoop` 作为 `Job` 提交。所有状态相关回调（鼠标、滚轮、键盘、渲染、UI）都以 `inline for` 遍历 `GameState` 的字段并用 `@hasDecl` 判断当前状态是否定义了对应方法，未定义就静默跳过。因为 Zig 的 `union(enum)` 只能有一个活动字段，`setState` 用 `@unionInit` 按编译期匹配的类型名构造新值；`deinitState` 同样按活动 tag 找到旧状态调用其 `deinit`。这里有两个容易被忽略的事实：第一，`NewState.init(self)` 在 `deinitState()` 之前执行，因此切换主菜单（Release 下 n=8 的 65 万点行星）到游戏（n=7）时，新旧两份行星会短暂并存，显存与内存峰值约为稳态的两倍 [归纳]；第二，`updateLoop` 在后台读取 `game.state` 的 tag，而主线程可能正在 `setState` 改写 union，两者之间没有同步，属于理论上的数据竞争窗口 [推断]。作者用 `deinitJob` 字段记录“不能在旧状态自己的调用栈里销毁自己”的问题，这反映了单栈语言里“状态内切状态”的经典自噬。

### H.2 任务池（`src/loop.zig`）

`EventLoop` 的结构极简：一个双链表任务栈、一个互斥量、一个 `events: usize` 计数、一个 `threads: []Thread`。`start` 按 `floorPowerOfTwo(cpuCount)` 创建线程（注意不是精确 CPU 数，而是向下取 2 的幂），并让每个线程跑 `workerLoop`。取任务时加锁 `popFirst()`，取到后立刻解锁再执行任务体，避免长时间持锁；队列空则按 8ms 起步、每次空转加 0.1ms、上限 50ms 的退避睡眠，取到任务则把睡眠折半，从而在低负载时省 CPU、突发时快速响应。`Job(ResultType)` 是泛型结构体，`call` 时生成一个匿名 `wrapper` 函数，把用户函数与参数打包进 `WrapperArgsType` 堆对象，再把 `fnPtr/userdata` 节点入队；执行完毕调用 `notify` 写结果、`store(true, .release)` 置完成位，并沿 `toNotify` 向下游传递。`get()` 用 `sleep(1000)` 纳秒轮询、`peek()` 非阻塞、`wait()` 自动销毁。已知问题包括：每个任务两次堆分配；等待方占用一个 worker，导致“提交 N 个任务 + 自己等待”时实际可用并行度小于 N；`events` 不是原子变量；没有任务取消、优先级或窃取机制。即便如此，这套设施对中小规模游戏仍是一个可参考的“零外部依赖”写法。

### H.3 行星数据与并行模拟（`src/simulation/planet.zig`）

`Planet` 是整个项目最重的结构。`generate` 先构造两份 icosphere（地形一份按 8 卦限拆分，水面一份不拆），在 arena 中一次性分配全部数组，对需要 SIMD 的 f32 数组使用 `VECTOR_ALIGN` 对齐；然后把地球大气总量按体积分数摊到每点作为全局均值，设置海平面、用 Perlin 噪声生成高程、按海平面以下填充水、用 `(1-|z|)*55+273.15-25` 给纬向初始温度。之后设置每个 VAO 的 5 个顶点属性并上传初始 VBO。`simulate` 每步先把温度拷贝到 `newTemperature`（取 max(0)），再分块并行温度、按条件分块并行水、顺序生命、分块并行植被；每个阶段都是 `Job.call` 后立刻 `wait`，因此阶段之间是全屏障。温度传导只从热到冷，邻居升温用邻居自己的热容；日照用顶点法线与太阳向量点积；辐射用 Stefan-Boltzmann 乘以 0.93 发射率，再减去一个包含水汽、CO2 与 `ln(E)` 的经验温室项。水阶段在 SIMD 块内完成沸腾、RH 蒸发、6 方向径流，再逐点完成凝结降雨与风（科氏、阻力、黏度、水汽按“最右邻居”平流）。植被阶段先用太阳常数反推植物颜色波长，再逐点做深水衰减、邻居扩散、CO2→O2 光合和过热衰减。最容易误判的是“双缓冲让并行安全”：它只保证读的是旧数组，块边界上的邻居写入仍落在别人负责的索引上，因此同一步的结果依赖线程调度 [推断]。此外，`upload` 每帧遍历全部顶点重算 `transformedPoints`（把高程差乘 10 再加回半径）并整块 `bufferSubData`，法线每 10 次上传才在后台重算一次，水面则用同一份 `bufData` 重新按 `STRIDE=4` 生成位置与水位，再整块 `bufferData` 到水面网格。

### H.4 实体 AI（`src/simulation/life.zig`）

`Lifeform` 只有一个物种实现，所有行为写在 `aiStep` 的 `switch (self.state)` 里。入口先通过全网格扫描得到最近点，然后读取该点温度、水深、植被与自身饱食度、年龄、冷却，先处理死亡标志，再更新求偶阈值，随后进入状态机。`wander` 分支的判定优先级是：饿→吃；太热/太冷→去邻居中最温和的非水点；否则找配偶（100 内直接尝试，400 内靠近）；都没有→随机挑一个非水邻居走。交配不是“双方同意”而是“吸引力大于对方门槛后掷 1/100”，失败会让对方门槛上升 0.05，成功后给自己 3600 秒冷却；女方怀孕后进入 `.gestation`，满 86400 游戏秒生产并 1/6 概率死亡。运动部分没有碰撞检测也没有路径，只有朝目标的直线速度、向心“重力”和球面夹取。整个函数里有两处与内存安全相关的细节：出生后立刻 `return` 防止 `self` 因 ArrayList 扩容失效；死亡用 `orderedRemove` 并线性找自身索引，以防 `swapRemove` 破坏外层 `for` 的遍历顺序，但这仍会让被删元素之后的个体跳过一 tick。最危险的是生育时 `addLifeform` 在已持锁的情况下再次加锁，若锁不可重入就会挂死。

### H.5 主玩法状态与渲染（`src/states/play.zig`）

`PlayState` 同时是游戏逻辑与画面调度的中心。初始化时生成 512² 的白噪声立方体贴图作为地表细节噪声、加载星空立方体贴图、生成 n=6/7 的行星、把温度统一重置为 293.15K、加载兔子网格、创建两个 800×600 浮点帧缓冲。每帧 `render` 先处理相机（右键拖动改变目标方向，滚轮改变目标距离，然后以 0.9/0.1 的系数平滑逼近），再检查窗口尺寸变化重建帧缓冲，然后依次执行：场景渲染到 HDR 帧缓冲（天空盒、太阳、地形、云/水面、逐兔实体）；高光提取写入第二颜色附件；四次乒乓模糊生成 Bloom；清屏并用后处理着色器把颜色、Bloom、深度合成到默认帧缓冲（含大气散射与色调映射）；最后 NanoVG 开始帧、绘制 UI、结束帧。`update` 在后台线程运行：先按当前工具修改数组（注意工具读取的是鼠标左键的实时状态而不是 UI 是否命中），再在未暂停时调用 `planet.simulate`，用计时器测出本次模拟耗时并据此推高 `gameTime`（而不是累加 `dt`），最后处理 `defer_saveGame`。UI 部分包括底部状态条、平均温度采样、年份/时间、速度调节、暂停按钮、Esc 菜单、F3 调试信息、点详情面板以及顶部工具条；`Save` 只写不读。`mouseMoved` 的拾取是反投影射线后在球面取一点再与所有 `transformedPoints` 做最近邻比较，复杂度为点数线性。

### H.6 渲染基础设施（`src/renderer.zig`、`src/utils.zig`、`src/ui.zig`、着色器）

`Renderer` 初始化时编译六组着色器：顶点与片元源码通过 `@embedFile` 打进可执行文件，因此发布版不依赖 `src/shaders` 目录是否存在；调试键 F3 可走 `loadFromPath` 从磁盘重新读取，方便改 shader 免重编译。`TextureCache` 以名称为键缓存 PNG 纹理（只支持 PNG，使用 `zigimg.png` 解析），不存在时打日志后 panic。`Framebuffer` 创建两张 `RGB16F` 颜色纹理和一张 `DEPTH_COMPONENT`/`FLOAT` 深度纹理，并在 `checkFramebufferStatus` 失败时返回错误。`IcosphereMesh` 的细分使用哈希表对每条边的无序顶点对去重，保证相邻三角形共享新顶点，随后按三角形重心三轴符号把索引分到 8 个 EBO。`ui.zig` 的四个控件都基于 NanoVG，状态通过名称字符串保存在 `Game.imgui_state`，按钮的点击判定要求“鼠标在控件上且左键从按下变为抬起”；这也意味着如果按下时不在控件上、拖到控件上再抬起，不会触发。着色器方面，`terrain.vs` 把位置、法线以及温度/水/植被三个附加通道传给片元，`terrain.fs` 用噪声立方体贴图做细节扰动、用视差与三平面法线混合计算光照，并根据 `displayMode` 输出五种画面；`clouds.vs/fs` 只吃位置与水位，用滚动的水面法线制造波浪并让透明度随水深变化；`postprocess.fs` 承担高光提取、五次抽头高斯模糊、大气散射（10 点光学深度 + 10 点入射散射）、Bloom 叠加与曝光色调映射，其中深度判断被注释说明为 TODO（用固定的 500 偏移模拟地表距离 [推断]）。

### H.7 资产、音频与构建（`src/audio.zig`、`src/ObjLoader.zig`、`src/states/main_menu.zig`、`src/states/game_intro.zig`、`src/states/splash_screen.zig`、`build.zig`）

音频用 miniaudio 的 `ma_engine`，`MusicManager` 维护当前曲目指针和下次播放时间：当前曲目播完后随机等 15–30 秒再播下一首，播放顺序按 SoundTrack 的 `position` 递增循环；切换曲目时先设 5 秒淡出并计划停止。OBJ 加载器只接受三角形面，逐行解析 `v/vt/vn/f`，把每个面的顶点展开为 8 个 float（位置、法线、UV）后直接建 VAO/VBO，不支持四边形与负索引的完整语义。主菜单在没有 `assets/big-earth.png` 时用随机种子生成 n=7（Debug）或 n=8（Release）的行星并旋转展示，相机随鼠标移动产生视差；开场状态用 `Game.getTime()` 与毫秒时间戳做 3 秒淡入、点击后 2 秒淡出再切到 `PlayState`；启动画面 14 秒淡入淡出 Logo 并播放 `intro.mp3`。构建脚本把 GL 绑定、NanoVG、zalgebra、zigimg、mach-glfw 作为 Zig 模块挂载，miniaudio 作为 C 源文件编译，Tracy 在 Debug 默认启用、Release 默认不启用且 `build_options.tracy_enabled` 会驱动 `src/vendor/tracy.zig` 选择 full 或空桩；`build.zig.zon` 固定了三个依赖 tarball 的 URL 与哈希，而 `deps.zig`、`zigmod.yml`、`zigmod.lock` 属于旧 zigmod 流程的残留，未被当前 `build.zig` 引用 [归纳]。

## I. 调参与数值稳定性建议（基于源码的移植提醒）

1. **先统一单位再抄参数**：源码混合使用 K、km、m²、10⁹kg、J/K，且部分阈值以质量单位表达（`life.zig:83` 的 `waterMass > 1`）而另一些以“明显更大”的质量单位表达（`planet.zig:1430` 的 `1_000_000`）。移植时建议内部统一为 SI（m、kg、K、s），显示层做换算；把 `waterDepthKm(i) = waterMass[i] * kmPerWaterMass` 封装为函数，避免再出现 0.52mm 与 520m 的混淆。
2. **显式时间步稳定性**：温度传导与径流都是显式欧拉。传导项的热流系数与 `dt` 成正比，径流份额 `shareFactor` 被限制在 `1/7` 以内（`planet.zig:963`），说明作者意识到稳定性上限；建议移植时按每格热容与邻居数计算局部 CFL 上限并动态夹取 `dt_eff`，而不是只依赖全局常数。
3. **高时间倍率的退化策略**：源码在 `dt ≥ planetRotationTime/4`、`dt ≥ 86400/4`、`dt ≥ 15000`、`timeScale ≥ 100000` 分别切换到粗路径、跳过液态水流动、跳过整个水体、跳过个体生命（`planet.zig:752, 972, 1495, 1566`）。这种“静默降级”容易让玩家困惑（例如加速后海洋不再流动、兔子不动）；自研应在 UI 上显示当前档位启用了哪些系统，或改用子步进（把大 dt 拆成多个小步）以保持精度。
4. **能量守恒校验**：温度阶段没有检查总能量变化，温室项与太阳项的系数都是经验值；移植后应加一个仅调试期启用的能量审计（每步统计总热量与辐射输入输出），以便发现符号错误或越界值。
5. **随机数集中管理**：源码的实体与调试随机分别用毫秒时间戳播种（`life.zig:59`、`play.zig:667`、`planet.zig:1534`），导致存档与回放无法复现。自研应维护一个世界级 PRNG 并为每个子系统派生独立流（例如 splitmix/PCG），所有随机事件都从流中取数，存档只保存流状态。
6. **并行安全基线**：任何写回都必须只写本块负责的索引，或把邻居贡献写入私有缓冲后归约；在回归测试中固定线程数、固定 seed，跑两遍逐元素比较。Stella Dei 的 `Job` 池可作为临时设施，但正式版建议用成熟任务库或至少给 `Job` 加对象池与完成队列。

## J. 精读中的疑点与核对记录

- **`lat` 计算**：`loadFromImage` 与风科氏项都用 `latitude = acos(vert.z())*2` 或 `acos(vert.z())`，二者相差 2 倍；结合上下文，前者是用于贴图映射的公式（`planet.zig:427`），后者才是科氏项的纬度（`planet.zig:1103-1106`）。前者是否本来想写 `acos(z)` 无注释说明，仅作疑点保留。
- **`applyVelocity` 与位置误差**：风阶段构造了 `right` 与 `up` 基底并计算 `targetPos`，但 `targetPos` 被 `_ = targetPos` 丢弃，实际平流用的是“右方向最近邻居”（`planet.zig:1128-1162`）；`airPositionError` 虽被保存并在下一轮参与距离计算，但其更新方向注释写着“right now it's always coming from left”，说明该机制尚未完成验证。
- **`waterMass > 1`**：`life.zig:83` 的“深水”判断与 `life.zig:114/171` 的 0.1 阈值相比，貌似作者把“质量单位”当成了某种“水深等级”，但因 `kmPerWaterMass` 的换算（1 单位≈0.52mm，[推导]）可直接算出实际水深，故以推导结果为准并在报告中标注为风险。
- **`satiety` 衰减速率**：`satiety -= dt * 0.001`，在默认 `timeScale=21600` 下每秒现实时间减少 21.6 点，约 4.6 秒从 100 掉到 0（若未进食）；这与“游戏内 1 天≈4 秒现实时间”的尺度一致，但意味着兔子需要高频进食，实际能否存活取决于开局植被密度。
- **`Game.init` 测试**：测试代码调用 `Game.init()` 无参，而定义在 `main.zig:52` 需要 `allocator/window/renderer/loop` 四个参数，且 `Game.init` 内部还会访问 `game.audio` 等；因此该测试块在当前源码中大概率无法通过 `zig build test` 编译 [推断]。
- **无 `deinit` 的资源**：`PlayState.deinit` 只释放 `SunMesh`、`planet`、`framebuffer`（`play.zig:1139-1143`），`blurFramebuffer`、`noiseCubemap`、`skyboxCubemap` 未释放；`renderer.Renderer.deinit` 只释放 `textureCache` 与 NanoVG（`renderer.zig:112-115`），着色器程序与纹理 GPU 句柄未删除；`Texture.deinit` 为空 TODO（`renderer.zig:243-246`）。

