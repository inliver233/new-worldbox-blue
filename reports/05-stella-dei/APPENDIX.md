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
