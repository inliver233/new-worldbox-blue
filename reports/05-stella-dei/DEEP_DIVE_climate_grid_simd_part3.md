# Stella Dei 专项深挖（三）：兔子 FSM 与生态闭环、渲染管线与 OpenCL 死代码、迁移设计

> 接 `DEEP_DIVE_climate_grid_simd.md`（§1 网格、§2 气候链）与 `DEEP_DIVE_climate_grid_simd_part2.md`（§3 数据层、§4 并发）。本文为 §5–§8。

---

## 5. 兔子 FSM、植被与 CO2/O2 闭环

### 5.1 `Lifeform` 字段表（`src/simulation/life.zig:16-50`）

| 字段 | 类型 / 默认值 | 语义与单位 | 备注 |
|---|---|---|---|
| `position` | `Vec3` | 世界坐标（`transformedPoints` 尺度，km 级、高程夸张 10 倍） | 初始化自 `transformedPoints[idx]` 或 `pointPos`（`play.zig:673, 767`） |
| `velocity` | `Vec3 = 0` | km/游戏秒？`go_to_point` 时设 `direction.norm().scale(0.02)`，位置更新 `position += velocity·dt`（`life.zig:182, 217`） | 速度 0.02×712.8≈14 km/tick；注释写"3km/frame"已过时 |
| `kind` | `Kind = enum { Rabbit }` | 唯一物种 | 为新物种扩展留的枚举 |
| `state` | `State = .wander` | `union(enum){ wander, go_to_point: Vec3, gestation: {since: f64} }`（`life.zig:37-49`） | 三态 FSM |
| `timeBorn` | `f64` | 出生时 `options.gameTime` | 年龄 = `options.gameTime - timeBorn` |
| `prng` | `std.rand.DefaultPrng` | 个体随机源 | **用 `std.time.milliTimestamp()` 作种**（`life.zig:59`）：同一毫秒出生的多只兔子 PRNG 序列完全相同 [推断] |
| `sexualCriteria` | `f32 = 0.1` | 求偶门槛；被拒绝 +0.05（`life.zig:153`），生育后置 25（`197`），>0.3 时每 tick `-= 1e-6·timeScale`（`91`） | 用 `timeScale` 而非 `dt`：与帧率/时间倍率耦合 |
| `reproductionCooldown` | `f32 = 0` | 交配冷却（游戏秒），每 tick `-= dt`（`77`），成功后设 3600（`156`） | 0.001 的 1/100 概率交配 |
| `genome` | `Genome{gender: Gender}` | 未使用 | 无遗传/性别逻辑 |
| `satiety` | `f32 = 100` | 饱食度，每 tick `-= dt·0.001`（`78`），<10 饿死 | 默认 dt=712.8 → 0.713/tick，约 126 tick 从 100 到 10 |

常量：`GESTATION_DURATION = 86400` 游戏秒（1 天）、`SEXUAL_MATURITY_AGE = 43200` 游戏秒（12 小时）（`life.zig:69-70`）。

### 5.2 `aiStep` 决策链（`life.zig:72-231`）

每 tick 顺序：

1. **定位**：`pointIdx = planet.getNearestPointTo(self.position)`（`73`）——O(N) 全表扫描；`point = transformedPoints[pointIdx]`（`74`）。
2. **时间与衰减**：`dt = options.dt·options.timeScale`（`76`）；冷却 `-= dt`（`77`）；饱食 `= max(0, satiety - dt·0.001)`（`78`）；`pointTemperature = temperature[pointIdx]`（`80`）。
3. **死亡判定**（`82-87`）：`isInDeepWater = waterMass[pointIdx] > 1 && T > 273.15`；`isFrying = T > 273.15 + 60`（>60°C）；`isStarving = satiety < 10`；`isTooOld = age > 10×86400`（10 游戏日）；任一为真标 `shouldDie`。**单位注意**：`waterMass > 1` 在水体单位下 = 1×`kmPerWaterMass` = **0.52 mm 水深**（n=7）[推导]——实际上任何有可见积水的格都算"深水"，兔子不能涉水。
4. **求偶门槛自然回落**（`89-93`）：`if (sexualCriteria > 0.3) { -= 1e-6·timeScale; max(0.3, …) }`。
5. **状态机 `switch (state)`**：
   - `.wander`（`96-179`）：
     1. 饿（satiety<80）：若 `vegetation[pointIdx] > 0.2` → 计算 `neededToEat = (100-satiety)/100`，`eaten = min(vegetation, needed)`，`vegetation -= eaten`，`satiety += eaten×100`（`100-104`）；否则打日志 `"OH NO! THERE'S NO FOOD"`（`107`）——**每兔每 tick 一条 info 日志**，饥饿兔子多时会刷屏。
     2. 太热（T > 303.15 K）：在 6 邻居里找"温度 + 0.0..1 随机扰动 < 当前"且非水的格子，选最冷者设 `go_to_point`（`109-120`）。
     3. 太冷（T < 278.15 K）：对称找最热非水邻居（`121-132`）。
     4. 否则搜索配偶（`134-163`）：**遍历全部 `planet.lifeforms.items`（O(L)）**：`other != self`、`reproductionCooldown == 0`、距离 < 100 且 `age ≥ 43200`：`attractivity = 0.4 + rand×0.1`；若 `≥ other.sexualCriteria` 抽 1/100 概率使 `other` 进入 `gestation(since=gameTime)`（若它尚未怀孕），否则 `other.sexualCriteria += 0.05`（"被搭讪会烦"）；`self.reproductionCooldown = 3600`；若距离 100~400 且 `other.sexualCriteria < 0.45` 则 `state = go_to_point(other.position)`。
     5. 没找到配偶：随机选一个非水邻居（最多试 6 次）作 `go_to_point`（`165-177`）。
   - `.go_to_point`（`180-187`）：`direction = target - point`；`velocity = direction.norm·0.02`；当 `direction·direction < 1000`（约 31.6 km）时回 `.wander`。
   - `.gestation`（`188-206`）：`gameTime > since + 86400` 时：1/6 概率母体死亡（`192-195`）；`state = .wander`；`sexualCriteria = 25`（`197`）；`Lifeform.init(point, kind, gameTime)` 生一只幼崽并 `planet.addLifeform(lifeform)`（`199-202`，**此处与 §4.4 的持锁重入死锁相连**）；随后 `return`（`203-205`）以防 `self` 因 ArrayList 扩容失效。
6. **重力与积分**（`209-217`）：若 `position.length() < point.length()` → 贴回半径、`velocity = 0`；否则 `velocity += -normalize(position)·0.015`（**未乘 dt** 的"每 tick 重力"）；`position += velocity·dt`。
7. **死亡移除**（`219-230`）：按指针相等扫描 `lifeforms.items` 找到索引，`orderedRemove(index)`（注释"we're iterating so avoid a swapRemove"）。

**兔子层的问题清单**：`getNearestPointTo` 每兔每 tick O(N)（`life.zig:73`）+ 配偶扫描 O(L²)（`135-163`）；`std.log.info` 在热路径（`104, 107, 144, 148, 190`）；PRNG 种子用毫秒时间戳导致同批出生兔子行为同步 [推断]；`Genome/Gender` 是空壳；`distance < 100` 用的是夸张后世界坐标（横向约 100 km，相当于 2~3 个格距，n=7 时点距 43.8 km）；`orderedRemove` 在遍历中跳过后继元素；`addLifeform` 的重入死锁；`position` 与 `waterMass` 都在更新线程里读写，但 `mousePressed` 可跨线程 `addLifeform`。

### 5.3 生态耦合总表：什么连上了、什么没连上

| 从 → 到 | 机制 | 强度/量级 | 结论 |
|---|---|---|---|
| 温度 → 植被 | `tooHot`：T>353.15 K 每 tick `-1e-5·dt`（`planet.zig:1446-1447`） | 默认 0.0071/tick | 有效 |
| 水 → 植被 | `waterMass ≥ 1e6`（约 521 m 水深）每 tick `-1e-4·dt`（`1430`） | 0.071/tick | 只为深海，浅水无影响；"植被需水"只在注释掉的旧代码里（`1613-1615`） |
| 光照 → 植被 | `enoughCO2 = 有CO₂ ? solarCoeff : 0`；缺光项 `-(1-enoughCO2)·dt·1e-5`（`1441, 1444`） | 见 §2.12：日/夜平均净衰减约 0.5%/tick，**难以自持** [推导] | 半成品 |
| 植被 → 兔子 | `wander` 中 `vegetation > 0.2` 时进食，`satiety += eaten×100`（`life.zig:97-104`） | 吃饱一顿最多 +80 | 有效（单向） |
| 兔子 → 植被 | 直接 `vegetation[pointIdx] -= eaten`（`102`） | 一只兔子一顿最多吃 1.0（整格） | 有效，但与植被并行阶段/渲染有竞争 |
| 植被 ↔ CO₂/O₂ | `gasMass = veg·dt·0.1/area`（`1440`）：从全局 `averageCO2Mass` 扣、给 `averageOxygenMass` 加；CO₂ 不足才衰减 | 全星球满植被每 tick 只消耗 0.006 单位（CO₂ 总库 3.09×10⁷），耗尽 ~2×10¹⁰ tick ≈ 21 年真实时间（30 Hz）[推导] | **名义闭环，实际不可观测** |
| CO₂ → 温度 | 温室项 `co2 = averageCO2Mass/area`（`818, 821`） | 见 §2.5：单位缺 10⁹，约 1.5 W/m²（0.4%） | 实际失效 |
| 兔子 → 气体 | 无呼吸/排 CO₂ 逻辑 | — | **缺环**（O₂ 只增不减，无消耗方） |
| 兔子 ↔ 温度 | 读 `temperature[pointIdx]` 做冷热迁移/热死；不改温度 | 单向 | 有效 |
| 水 → 兔子 | `waterMass > 1`（≈0.52 mm）即 `isInDeepWater` 死亡；迁移时避开 `waterMass ≥ 0.1`（`life.zig:83, 114, 126, 171`） | 阈值过小，等价于"沾水即死" [推导] | 量纲/阈值需重定 |
| 玩家工具 → 各场 | 7 个工具直接改 `waterMass/elevation/vegetation` 与 `addLifeform`（`play.zig:616-653, 760-771`） | — | 与渲染 `upload` 并发读写（`update` 在更新线程、渲染在主线程） |
| 植被 → 渲染 | 植被权重决定地表色（`terrain.fs:87`），`plantColorWavelength` 由太阳常数推得（`planet.zig:1412-1418`） | — | 视觉闭环，最直观 |

**小结**：源码里能称为"闭环"的只有"植被光合作用吃 CO₂ 吐 O₂"这一条，但：① 数量级小到几乎为零；② O₂ 没有任何消耗途径（没有呼吸、燃烧、氧化）；③ 兔子吃植被不呼吸；④ CO₂ 对温度的影响被单位 bug 抹平。**所谓 CO₂/O₂ 闭环是名义上的，迁移时应重做而不是照搬**。

---

## 6. 渲染：三平面、视差、Bloom、大气散射、5 种数据视图与 OpenCL 死代码

### 6.1 帧管线总览（`play.zig:242-433, 457-603`）

1. **相机**：`viewTarget` 按距离混合球心方向与前进方向（`435-455`）；拖拽/滚轮/自由飞（`247-311`）。
2. **场景 pass 渲染到 `framebuffer`（双色附件的 RGB16F FBO + 深度纹理，`renderer.zig:434-483`）**，子顺序：
   - 天空盒：CubeMesh，去掉视图矩阵平移，`depthMask(false)`（`play.zig:470-495`；`skybox.fs`）；
   - 太阳：`SunMesh`＝3 级细分 icosphere（642 点，`play.zig:61-77`），置于 `solarVector×300000`、缩放 8000，`sun.fs` 固定输出 HDR `(10,9,8)` 触发 Bloom（`497-510`）；
   - 行星地形：`terrainProgram`，`frontFace(CW)+CULL_FACE`（`512-554`），`planet.render()` → `upload()` 全量重传 VBO + 8 个卦限 `drawElements`（`planet.zig:604-614`）；
   - 水面壳：`atmosphereMesh`（与地形同细分，含每点 `waterElevation` 属性）用 `cloudsProgram` 以 SRC_ALPHA/ONE_MINUS_SRC_ALPHA 混合绘制，**仅 Normal 模式**（`play.zig:556-585`；`planet.zig:617-620`）；
   - 实体：每只兔子一个 OBJ mesh，逐只设置 `modelMatrix/lightColor/lightDir` 三次 uniform（`play.zig:587-602`；`entity.*`）。
3. **Bloom**：亮部提取到 `color[1]`（阈值：Rec.709 亮度 > 1.0，`postprocess.fs:112-120`）→ 4 次乒乓模糊（横/竖交替，9-tap 高斯权重 `[0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216]`、`sampleDistance=1.5`，`postprocess.fs:122-162`；乒乓见 `play.zig:359-392`）→ 结果留在 `framebuffer.colorTextures[1]`。
4. **合成 pass**（全屏四边形到默认帧缓冲）：`screenTexture=color[0]`、`bloomTexture=color[1]`、`screenDepth=depthTexture`；在 `postprocess.fs:164-242` 里做大气散射 + `result += bloom` + 曝光色调映射 `pow(1-exp(-result*exposure), 1/gamma)`，`gamma=1.0`（2.2 被注释）、`exposure=1.0`；`if (false)` 的 ghost 块（`219-236`）是死代码。

**杂项**：`Framebuffer.create` 初始 800×600，窗口尺寸变化时重建两个 FBO（`play.zig:313-322`）；`sphere` 的 `plane` 等；`ShaderProgram.setUniform*` 每次调用都 `gl.getUniformLocation` 字符串查找（`renderer.zig:391-418`），兔子循环每只 3 次，是实体多时的 CPU 开销；`Framebuffer`/`Texture.deinit` 分别是 TODO（`renderer.zig:243-246`）。

### 6.2 地形：三平面映射（triplanar）+ 视差（parallax）

顶点着色器 `terrain.vs`：输入位置、法线、`extraData`（当前显示数据）、`aWaterMass`、`aVegetation`；输出 `worldPosition`、`worldNormal`、`interpData`、`waterElevation = aWaterMass * kmPerWaterMass`、`vegetation`；并构造：

```glsl
vec3 T = vec3(0.0, 0.0, 1.0);
vec3 B = vec3(1.0, 0.0, 0.0);
vec3 N = normalize(worldNormal);
mat3 TBN = transpose(mat3(T, B, N));
tangentViewPos = TBN * -lightDir;        // 注意：用的是 -lightDir，不是相机位置！
tangentFragPos = TBN * worldPosition;
```
（`terrain.vs:32-40`）这是把固定 T/B 与顶点法线拼成的"伪切空间"；片元里 `nViewDir = normalize(tangentViewPos - tangentFragPos)`（`terrain.fs:79`）按公式展开是 `TBN·(−lightDir − worldPosition)`——既不是"相机位置 − 世界位置"（真正的视线 `viewDir = normalize(viewPos - worldPosition)` 在 `terrain.fs:119` 才算，且只用于高光），也不是纯光照方向；`viewPos` uniform 在片元着色器里有声明（`terrain.fs:6`）却没参与视差计算。因此视差偏移与相机位置脱钩，属简化/实现瑕疵 [推断]。

片元 `getNormal()`（`terrain.fs:43-66`）：

- 三平面 UV：`uvX = worldPosition.zy * 0.003`、`uvY = .xz`、`uvZ = .xy`（每 333 个世界单位重复一次；世界单位按半径 5000 计，约每 333 km 平铺）；
- **单步视差** `parallaxMapping`（`36-41`）：`height = 1 - texture(terrainNormalMap, uv).x`（把法线贴图的 R 通道当高度）；`p = viewDir.xy / viewDir.z * (height * heightScale)`，`heightScale = 100.0`；返回 `uv - p`。没有迭代/自遮挡，viewDir.z 接近 0 时会爆 UV 偏移；
- 水面法线混合：`waterBlend = 1 - exp(-waterElevation * 1.0)`（`45`），把 `terrainNormalMap` 与 `waterNormalMap` 按深度混合；
- **白化混合（whiteout blend）**：`normalX = vec3(normalX.xy + worldNormal.zy, abs(normalX.z) * worldNormal.x)`，Y/Z 平面同理（`57-59`）；`blend = normalize(abs(worldNormal))`（`61`）；`mix(worldNormal, normalize(nX.zyx*blend.x + nY.xzy*blend.y + nZ.xyz*blend.z), 0.8)`（`63-65`）。作者引用了 bgolus 的 triplanar whiteout 文章（`43`），但把 `worldNormal` 直接当白化基准，属常见简化。

**Normal 视图着色**（`terrain.fs:76-130`）：

- `noiseValue() = texture(noiseCubemap, worldPosition / planetRadius).x`（`28-30`）：一个 512×512×6 的**白噪声立方体贴图**（固定种子 1234，只填 R 通道，`play.zig:176-197`），作"高频抖动"用：`objectColor = terrainColor * (noiseValue()/20 + 1)`（`88`），以及水面阈值的 ±2.5% 抖动（`90, 92`）——不是连续噪声，只是白噪声，用来打散硬边界；
- 光照（`77-86, 119-124`）：`lightIntensity = solarConstant/1500`（`play.zig:524`）；`ambient = (0.05 + lightIntensity/10)`；`diffuse = max(dot(nNormal, lightDir)*lightIntensity, 0)`；Blinn 风格 `specular = specularStrength * pow(max(dot(viewDir, reflect(-lightDir, nNormal)), 0), specularPower)`，陆地 `0.1/64`，水面 `0.5` 且 `specularPower = mix(16, 256, min(partialWaterElevation·(1-iceLevel), 1))`；
- 水/冰（`90-117`）：`waterTreshold = 0.1 + (noise·2−1)·0.025`；若 `interpData < 280.15`（温度 <7°C）改 `0.0002 ± 0.0001`。`partialWaterElevation = waterElevation * 10`（与高程夸张 10 倍对齐，`97`）；若 ≥ 阈值：`opticalDepth = 1−exp(−p·0.2)`（算完未用）、`alpha = 1−exp(−p·1.0)`、`iceLevel = min(1, exp((−interpData + 272.15)/5))`（0°C 时 0.82，约 5 K 内从 1 衰减到 0.37）；`objectColor = mix(objectColor, white, iceLevel * min(1, alpha*10))`；液态水才切高光（`110-116`）。水面颜色本身交给下面独立的"水壳"网格；
- 选中高亮（`125-129`）：`selected = 1 − length(worldPosition − selectedVertexPos)/100`，100 世界单位内蓝色渐混，`selectedVertexPos` 是 `transformedPoints[selectedPoint]`（`play.zig:528`）。

### 6.3 水面壳（`clouds.fs`）

`planet.zig:580-601` 把每点水面高度写成 `totalElevation`：先 `waterElevation = waterMass·kmPerWaterMass`；`totalElevation = (elevation + waterElevation − 0.1 − radius)·min(waterElevation,1)`，若 `elevation < radius`（海底）则 `= elevation + waterElevation − 0.1 − radius`；顶点半径 `radius + totalElevation·10`（0.1 是 z-fighting 偏移，`586`，TODO 按相机距离缩放）。`clouds.fs:16-38`：`alpha = clamp(1−exp(−waterElevation·4),0,1)`；颜色 `mix(shallow(0.5,0.5,0.9), deep(0.1,0.1,0.6), alpha)`；法线由 `waterNormalMap` 以 `(worldPosition.x/100 + gameTime/100000, worldPosition.y/100 − gameTime/100000)` 滚动采样扰动（`22-24`）。**它不是云**，是"海面/水面覆盖层"：陆地区域 `waterElevation=0` → alpha=0 不可见；只在地形着色器做了冰盖混色，真正的水体是这层半透明壳。渲染顺序在天空、太阳、地形之后，实体内之前；只有 Normal 模式才画（`play.zig:583-584`）。

### 6.4 大气散射（`postprocess.fs`）

仅在 `enableAtmosphere = (displayMode == .Normal)` 时启用（`play.zig:415`）。`atmosphereRadius = radius + 50×10 = 5500`（`play.zig:413`，注释 `* HEIGHT_ELEVATION`）。步骤：

1. **重建视线**（`174-189`）：`fragNear = inv(proj·view)·((uv−0.5)·2, 0, 1)`，`fragFar = fragNear + inv(proj·view)[2]`，`rayDir = normalize(fragFar − fragNear)`；`raySphere(atmosphereRadius, viewPos, rayDir)`（`32-50`，把 `viewPos` 当作相对球心的偏移、`a=1` 解二次方程，返回 `(dstNear, dstFar−dstNear)`）。
2. **距离近似**（`189-198`）：`dstToSurface = dstToAtmosphere + 500`（硬编码 500，作者把 `linearizeDepth` 留成未用函数并注释 `TODO: make it work`，`107-110, 192`）；`depth == 1`（天空盒）时同样取 500；`dstThrough = min(hitInfo.y, dstToSurface − dstToAtmosphere)`。也就是假设"每个像素的视线在进入大气后固定穿过 500 个世界单位"。
3. **密度模型**（`52-59`）：`radius = planetRadius − 100`、`height = |p| − radius`、`heightScaled = height/(atmoR − radius)`、`densityFalloff = 4.0`（TODO 按成分可变）、`localDensity = exp(−hs·4)·(1 − hs)`。
4. **光学深度**（`62-74`）：沿射线 10 点积分 `Σ density·step`。
5. **单次散射积分**（`76-105`）：`wavelengths = (700,530,440) nm`，`scatteringCoefficients = pow(400/λ, 4)`（Rayleigh λ⁻⁴，相对强度），`scatteringStrength=1`；对 10 个采样点：`sunRayLength = raySphere(atmoR, p, dirToSun).y`；`sunOD = opticalDepth(p, dirToSun, len)`；`viewOD = opticalDepth(p, −rayDir, stepSize·i)`；`transmittance = exp(−(sunOD + viewOD)·coeff)`；`inScattered += density·transmittance·coeff·stepSize`；倒数第二行 `originalColorTransmittance = 1.0` **硬编码为 1**（注释里原本应 `exp(−viewRayOpticalDepth)`，`102-103`）→ 地表颜色不被大气衰减，只叠亮光。
6. 合成：`result = color + inScattered·lightIntensity`，`+bloom`，色调映射（`239-241`）。
- **性能与边界**：每像素最多 `10×(10+10) = 200` 次 `exp` 评估（`opticalDepth` 内循环 10 次 × 两次调用 × 10 个散射点），1280×720 约 1.8×10⁸ 次/帧，作者自己也留了 `TODO: optimise by storing in a LUT`（`61`）。`densityAtPoint` 的归一化分母是 `atmosphereRadius − radius = 5500 − 4900 = 600`（`52-58`，`radius = planetRadius − 100`）：地表 `|p| = 5000` 处 `hs = 100/600 ≈ 0.167`，大气顶 `|p| = 5500` 处 `hs = 1`，正好在边界上 `(1 − hs)` 归零；再往外（`|p| > 5500`）会变负，不过视线截断在 `raySphere` 命中大气球之内，正常不会取到 [推断]。

### 6.5 五种数据视图（`Planet.DisplayMode`，`planet.zig:182-188`；`terrain.fs:131-156`）

F5 循环切换（`play.zig:734-737`，用 `@mod(@intFromEnum+1, @typeInfo enum len)`）。上传时 `upload()` 把对应数组塞进属性 2/3（`planet.zig:558-577`），着色器按 `displayMode` 分支：

| Mode | 枚举 | 属性 2（`interpData`） | 属性 3（`aWaterMass`） | 着色映射（`terrain.fs`） | 备注/问题 |
|---|---|---|---|---|---|
| 0 | `Normal` | `temperature`（K） | `waterMass` | 见 §6.2、§6.3 | 属性 2 被昵称为 `extraData`，同时承担冰/水阈值判断 |
| 1 | `Temperature` | `temperature`（K） | `waterMass` | HSV 234°(蓝)→0°(红)，`t = clamp((T−273.15+50)/100,0,1)`，S=1、V 0.5→0.33（`131-136`） | 范围 −50…+50°C |
| 2 | `WaterVapor` | `waterVaporMass`（10⁹kg） | `waterMass` | `waterKm = interpData·kmPerWaterMass`（km），`mix(黑, 黄, waterKm/0.001)`（`137-142`） | 满色阈值 0.001 km = 1 m 水柱；293 K 饱和时水汽柱 0.207 m 水当量 → 只到 20% 亮度 [推导] |
| 3 | `WindMagnitude` | `airVelocity.x` | `airVelocity.y`（覆盖了 `waterMass`！） | `right = interpData·3600/200`；`up = waterElevation·3600/200`；`result = vec3(right/2, sqrt(right²+up²), up/2)`（`143-148`） | **双重缩放 bug** [推断]：VS 里 `waterElevation = aWaterMass·kmPerWaterMass`（`terrain.vs:30`），所以 `up = vy·kmPerWaterMass·18 ≈ vy·9.4×10⁻⁶`，y 分量实际恒为 0，视图只显示 x 方向风速；另外风速是 km/s，×3600 即 km/h，满色 200 km/h，而默认风速约 49 km/h → 亮度 ~0.25 |
| 4 | `Rainfall` | `rainfall`（10⁹kg/日） | `waterMass` | `waterKm = interpData·kmPerWaterMass`，HSV 25°→234°，`clamp(waterKm/0.03,0,1)`（`149-155`） | 满色阈值 0.03 km/日 = 30 m/日，远大于实际（饱和约 0.011 km/日 → ~0.36 亮度）[推导] |

切换非 Normal 模式时 `upload()` 仍上传 `waterMass` 到属性 3 并禁用大气与水面壳（`play.zig:415, 583-584`）；Normal 下温度属性同时当"额外数据"用于冰/水视觉判定——**"数据视图"与"视觉参数共用同一属性通道"**是这个原型很省事但耦合的设计。`displayMode == .WindMagnitude` 时 `upload()` 先把 `airVelocity.x` 拷进 `bufData[0..N]` 上传到偏移 `6·N`，再拷 `y` 上传到 `7·N`（`planet.zig:558-566`），所以**属性 3 在新模式里已不是水量，而 `waterElevation` 的换算仍在顶点着色器里发生**——这就是 §6.5 表里 Wind 行 bug 的成因。

### 6.6 OpenCL 死代码审计（`planet.zig:12, 33-94, 882-941`；`simulation.cl`）

- **开关**：`USE_OPENCL = false`（`planet.zig:12`）；`CLContext` 是 comptime 条件类型（关闭时为空 `struct {}`，`33`）；OS 为 Windows 时不初始化（`310-317`）；`simulateTemperature_OpenCL` 首行 `@compileError("Not using OpenCL")`（`883`），调用点 `if (USE_OPENCL and self.clContext != null)` 被 comptime 折叠，因此该函数体永不参与语义分析——**仍可编译，但 100% 死代码**。顶层 `@cImport("CL/cl.h")`（`7-10`）在编译期仍会被解析（构建依赖 `deps/CL/` 头文件）。
- **与 CPU 版本已失配**：
  1. `simulation.cl:35`：`const int temp = temperature[idx];`——把 `__global float*` 读出来的浮点温度**截断成 int**（应为 float）；
  2. `simulation.cl:38`：`const float waterLevel = 0;`——水陆热导率混合被写死成陆地（CPU 版 `planet.zig:767-768` 用 `waterMass` 混合）；
  3. `simulation.cl:75-84`：辐射段只有裸 `radiantEmittance`，**没有温室项**（CPU 版 `817-822`），也没有热水/冰相变比热；
  4. **`SimulationOptions` 布局不一致**：CL 侧 `{solarConstant, conductivity, gameTime_bits, timeScale, solarVector}`（`simulation.cl:7-15`），宿主侧 `extern struct { dt, solarConstant, planetRotationTime, gameTime: f64, timeScale, solarVector }`（`planet.zig:681-690`）；字段数、顺序、类型全不同，即便开起来也是读垃圾；
  5. `simulation.cl:51-52` 的 `qx = -k·dT/meanDistance * (1.0f - signbit(dT))`：`signbit(dT)=1` 时乘 0，即当 `dT<0`（邻居更冷、应传热）时反而归零，与 CPU 的 `if (dT < 0)` 相反——逻辑也有 bug；
  6. 宿主按 `(end-start+511)/512` 算 `global_work_size` 给 `clEnqueueNDRangeKernel`（`planet.zig:934-935`），而 kernel 每个 work-item 固定处理 512 点（`simulation.cl:32-33`），没有越界判断——`global_work_size = ceil(N/512)` 实际上是把"组数"当成"工作项数"传给 OpenCL [推断：对 n=7 N=163842，(164353)/512 整除得 321 工作项 ×512 = 164352 > N，最后一项越界 510 点]；
  7. 只支持整区间：`if (start != 0 or end != self.temperature.len) std.debug.panic("TODO")`（`planet.zig:884-887`）；
  8. 双缓冲交换靠 `temperaturePtrOrg` 判断指针方向来交换 kernel 参数 0/1（`915-921`），且 `CL_MEM_USE_HOST_PTR` 绑定的是最初两块宿主内存——一旦任何代码重新分配或改变 `temperature` 指针即失效。
- **教训**：这是"两条后端并行演化、没有共享测试"的典型腐烂样本——CPU 侧改了 6 处（温室、水热导、冰比热、dt、相变、双缓冲），GPU 侧全没跟上。自研若要保留加速后端，**应让 CPU/GPU 共用同一份参数结构体定义（或代码生成），并对两后端做逐点一致性测试**。

---

## 7. 关键数据结构字段表与迁移设计

### 7.1 `Planet` 核心字段速查（`planet.zig:96-180`）

| 字段 | 类型 | 单位 | 对齐/缓冲 | 写者 | 说明 |
|---|---|---|---|---|---|
| `mesh` / `atmosphereMesh` | `IcosphereMesh` | — | — | 生成期 | 地表（8 卦限）与水面（单 VAO）两套网格 |
| `numSubdivisions` / `radius` / `seed` | `usize`/`f32`/`u64` | —/km/— | — | 生成期 | 存档元数据用；`seed` 只写未用于读档 |
| `vertices` | `[]Vec3` | 单位方向 | 普通 | 生成期 | 单位球方向（非显示坐标） |
| `transformedPoints` | `[]Vec3` | km×夸张 | 普通 | 渲染线程 `upload` | 夸张×10 + 旋转后的世界点；**被模拟线程读取（日照/风/植被）**，跨线程读写竞争 |
| `normals` | `[]Vec3` | — | 普通 | 后台 Job | 每 10 次上传重算，与 `upload` 竞争 |
| `bufData` | `[]f32`（9N+1） | — | 普通 | 渲染线程 | 上传中继（地形 6+3，水面复用前 4N） |
| `verticesNeighbours` | `[][6]u32` | 索引 | 普通 | 生成期 | 6 槽、自指哨兵、12 个 5 度点 |
| `elevation` | `[]f32` | km | 对齐 | 工具/生成 | 未夸张；海平面基准 `radius` |
| `waterMass` | `[]f32` | 10⁹kg/点 | 对齐，双缓冲 | 水/工具 | 与 `newWaterMass` 每 tick 交换 |
| `waterVaporMass` | `[]f32` | 10⁹kg/点 | 对齐，双缓冲 | 水/风 | 同上 |
| `temperature` | `[]f32` | K | 对齐，双缓冲 | 温度 | 同上 |
| `vegetation` | `[]f32` [0,1] | 覆盖度 | 对齐，**单缓冲** | 生命/植被 | 原地读写、并行扩散 |
| `rainfall` | `[]f32` | 10⁹kg/日 | 普通，单缓冲 | 水汽 | 指数衰减的累计量 |
| `airVelocity` / `airPositionError` | `[]Vec2` | km/s / 混合 | 普通，单缓冲 | 风 | 未向量化，仅 x 有效 |
| `heatCapacityCache` | `[]f32` | J/K | 普通 | 温度预计算 | 并行读旧值风险 |
| `averageNitrogenMass`/`Oxygen`/`CarbonDioxideMass` | `f64` | 10⁹kg/点 | 标量 | 生成/植被 | 全局均值，CO₂/O₂ 并行读改写竞争 |
| `plantColorWavelength` | `f32` | nm | 标量 | 植被 | 默认 530，每 tick 被重算 |
| `lifeforms` / `lifeformsLock` | `ArrayListUnmanaged(Lifeform)` / `Mutex` | — | arena | 生命/UI | 重入死锁点 |
| `simulationArena` | `ArenaAllocator` | — | — | 生成/append | 全量释放，不回收 |
| `normalComputeJob` / `uploadNo` | `?*Job(void)` / `u32` | — | — | 渲染线程 | 每 10 帧后台算一次法线 |

### 7.2 可迁移到自研 WorldBox-like 的球面 / 气候 / SIMD 设计

**A. 球面网格层（可直接复用思路，重写实现）**

1. **测地 icosphere + `[6]u32` 邻接**：避开经纬格极点畸变；顶点数 `10·4ⁿ+2`、面数 `20·4ⁿ`；用边哈希去重取中点并归一化投影；**邻接表不要用自指当哨兵**，显式存 `neighborCount: u8` 或 `u32 max`，并对 12 个 5 度顶点单独处理；**不要假设槽序=方向**，需要方向时按切平面投影动态排序。
2. **网格分级**：n=6（4 万点）适合玩法层，n=7（16 万点）适合全局气候；主菜单与玩法别各建一份；地形与水面共享一份拓扑；把"细分/邻接/球面坐标"做成不依赖 GL 的纯函数，方便无头测试。
3. **采样与最近点**：为 `gather`/`scatter` 提供显式索引数组；`getNearestPointTo` 至少改成"立方体面 + 面内 2D 桶"或"上一位置局部 6 邻域下降 + 兜底全扫"；兔子的移动可先按面桶更新，避免每 tick 每实体 O(N)。
4. **属性布局**：既然按顶点属性上传，保持"位置+法线交错、数据字段各自成块"的 SoA-in-VBO 布局（本项目 `bufData` 的做法）便于 `bufferSubData` 局部更新；进阶做**分块/chunk 脏标记 + 只传变化块**（本项目每帧全量 8.5 MB，是最大带宽浪费）。

**B. 气候层（公式保留骨架，重写量纲与稳定性）**

1. **先定"每格一柱"模型与单位表**：`mass` 统一 SI（kg），或统一"10⁹ kg/格"并在每个公式入口做一次显式换算函数（如 `massToDepthKm`、`massToKgPerM2`）；所有混合比例用**同一无量纲量**（如 `depthKm`）而不是原始 `waterMass`。
2. **温度方程**：`dT/dt = (S·max(0,cosθ)·(1−albedo) + k_eff·(T_nbr−T) · A/L + 温室项 − εσT⁴) / C`；**用通量形式做守恒**（两边各除以自己的热容，或直接积分能量 `E = C·T`）；传导用真实/等效邻居距离；显式欧拉到 T⁴ 的稳定性：按 `dt ≤ 0.05·C/(4εσT³A)` 限步长或改用半隐式/线性化辐射；`T` 每步下限 clamp 到 `> 1 K` 并避免 `log(0)`。
3. **温室**：不要用"裸 E 乘经验因子"的写法；可参数化为 `E_out = ε_eff(gasColumns)·σT⁴`，其中 `ε_eff = clamp(ε0 + f(CO₂_eq, H₂O_eq), 0, 1)`，入参用**正确的 kg/m² 柱量**（水汽饱和柱 ≈ `e_s/(g)` 量级），并给 `CO₂` 做 ppm→柱量换算；用少量参数拟合地球/金星/火星温度（如 `ε_eff = 1 − exp(−k·col)`），比"64000·ln(E)"可靠得多。
4. **水循环**：饱和蒸气压用 Tetens/Buck 公式（保留 comptime LUT 思路，但改为 `~0.1 K` 步长或多项式，并允许向量化）；**蒸发必须有速率** `E = k_e·(RH_sat − RH)·max(0, depth)` 并带潜热冷却项 `−L·E/C`；降水阈值与速率分离（如 `RH>RH_c` 时 `P = k_p·(RH−RH_c)·col`）；`rainfall` 用"mm/日"单位；沸腾只在极端温度触发且要限流（`min(mass, flux·area·dt/1e9)`）。
5. **径流**：显式 `shareFactor` 限幅 + 同向量掩码的工程做法值得借鉴（防止负质量），但要把散射改成本格汇总（见下）；保留 `kmPerWaterMass` 这类"质量↔深度"换算函数并让 UI 统一显示深度 mm/m。
6. **风与平流**：风力应由气压梯度力（`−∇P/ρ`，即 `P` 由 `P=ρRT` 与温度场/水汽场算）+ 科里奥利（`−2Ω×v`，按真实纬度）+ 阻力 + 水汽平流（半拉格朗日或迎风通量）组成；切勿照抄本项目"只加 x 向科里奥利 + 固定 1/4 水汽推给东邻居"的实现。
7. **植被与气体**：光合作用按太阳辐射与实际覆盖率算 CO₂ 固定通量，量级要 vs 大气 CO₂ 总库校核（本项目差 9 个数量级）；给动物加呼吸项（O₂→CO₂）形成真闭环；CO₂ 浓度→温室项→温度→植被形成可行反馈回路。
8. **数据视图**：5 种模式（Normal/Temperature/WaterVapor/Wind/Rainfall）加单点调试面板（`play.zig:986-1046`）是原型必备，照搬交互设计即可；着色器里把"属性 3"当 `waterMass` 又当 `airVelocity.y` 的多路复用要拆成独立 uniform/纹理，否则出 §6.5 那种双重缩放 bug。

**C. SIMD / 内存 / 并行层**

- **SoA + align(32)+`@Vector`**：完全值得学；但必须满足：① 每块起始索引对齐向量宽度（本项目在 2 核机器上会踩 `@alignCast`）；② 每块尾部有标量收尾循环（本项目漏了最后 2 个点）；③ gather/scatter（邻居索引、LUT 查表）是瓶颈，性能验收要区分"算术向量化"和"数据搬运"；④ f64 只用于需要精度的气态方程（部分压/饱和质量），或全用 f64 向量。
- **双缓冲 + 交换**：所有格量（含 vegetation/rainfall）都配 `new*`；**每格只写自己**（owner-computes 通量形式），这样既无竞争又确定；固定分块数与每块私有缓冲，barrier 后归约。
- **Arena**：模拟启动时一次性 arena 分配很好；实体容器改用可回收的固定容量/分代池，别把会扩容的 `ArrayList` 放 arena；把每 tick 的 `Job` 分配改成静态任务槽数组（作者也留了 TODO）。
- **线程池**：别把长驻循环（`updateLoop`）投入线程池；提供 `waitAll`、work-stealing 或让等待者 help；用条件变量/事件而非 1 µs 自旋 + 最长 50 ms 睡眠；锁只保护容器，不包住回调（避免本项目 `lifeformsLock` 重入死锁）。实体阶段可单线程做（有实体数上限时），或用稳定 ID + 命令缓冲在 tick 末统一增删。
- **渲染线程隔离**：模拟线程写、渲染线程读同一个 `Planet` 是竞争大本营；至少把所有字段双缓冲并把"发布"做成原子指针/版本号（单生产者），或把渲染需要的量（temperature/waterMass/vapor/rainfall/airVelocity/vegetation）打包成只读快照，在 `simulate` 结束后一次性发布。

### 7.3 避坑清单（针对本项目证据的编号条目）

1. **单位不统一的混合权重**：`planet.zig:709` 用 `waterLevel/2_000_000` 混热容，`planet.zig:768` 用 `waterLevel/2` 混热导率——同一变量两种标度，差 10⁶；迁移时统一成 `depth_km` 或 `mass_kg/m²` 再混合。
2. **温室项缺 10⁹ 换算**：`planet.zig:817-821` 导致温室实际 ~2 W/m²、几乎为 0；修正必须同时重做截断上限（否则 0.9E 截断 → 504 K）。
3. **沸腾/蒸发无速率限制**：`planet.zig:967, 984, 996-1004`——沸腾量单位错了会瞬间清空整格水；蒸发一步到饱和导致"蒸完就下、同 tick 循环"（§2.10）。
4. **热传导能量不守恒 + 传热系数过小**：`planet.zig:785-792` 用邻居热容扣自己的温降；乘 10 后单 tick 温度变化比例仍只有 4×10⁻⁷ [推导]——若想看得见热扩散要把系数提高 10³~10⁴ 或改成松弛型。
5. **`approxExp` 仅对 x≤0 且误差大**：`planet.zig:692-699`；用它做"指数衰减"时要清楚实际是 `1/(1−x)`。
6. **并行散射写与单缓冲数组**：`planet.zig:791, 1373, 1434, 1442-1443, 1165`（§4.3 表 C1–C7）——双缓冲只解决一半问题，照抄会得到不可复现且不守恒的水量。
7. **`lifeformsLock` 重入自死锁**：`planet.zig:1570 → life.zig:200 → planet.zig:1632`；一只兔子妊娠到期即可能冻结更新线程；迁移时锁不进回调。
8. **遍历中删/增实体**：`life.zig:220-229 orderedRemove` 跳过后继；`addLifeform` 扩容让外层切片悬空（§4.4）；渲染线程无锁遍历 `lifeforms.items`（`play.zig:593`）；改用稳定 ID + 延迟增删 + 固定容量。
9. **单核线程池死锁 + 2 核 `@alignCast` 崩**：`main.zig:368-376` 把 `updateLoop` 当 Job 占住 worker；`loop.zig:153` `floorPowerOfTwo` 在 2~3 核给 `parallelness=2`，`planet.zig:1477/1508` 的 `start=81921` 不满足 16/32 字节对齐；线程安排与分块对齐都要显式处理。
10. **最近点 O(N) 暴力**：`planet.zig:667-679`，每兔每 tick + 相机每帧 + 鼠标每次移动（`play.zig:829-834` 还重复算了两次 `distance`）；16 万点下是首要 CPU 热点，且 `life.zig` 的配偶扫描是 O(L²)。
11. **热路径里的日志**：`life.zig:104,107,144,148,190` 每条 `std.log.info`；兔子一多会淹没控制台并拖慢帧。
12. **SIMD 遗漏尾部与对齐**：`planet.zig:973` 只处理 `VECTOR_SIZE` 整倍；2 核 `start` 不对齐（§3.1）；另外 SIMD 向量块内互邻传输被清零（`1362-1368`），是一种"精度换正确"的妥协。
13. **随机种子不可复现**：兔子 PRNG 用 `milliTimestamp`（`life.zig:59`），同毫秒出生者同流；`std.rand.DefaultPrng` 也不保证跨版本序列稳定——要可复现模拟需世界种子 + 实体 id 派生。
14. **`dt` 与 `gameTime` 两套时钟**：`main.zig:230,237-238`（`dt` 含睡眠周期）vs `play.zig:693-696`（`gameTime` 用 simulate 计算耗时）；太阳相位/年龄与物理积分可能不同步。
15. **高速时间倍率下的数值事故**：`play.zig:1065-1067` 允许 `timeScale` 到 2×10⁸，而温度/水/生命各有 `dt < 21600`、`dt < 15000`、`timeScale < 100000` 不同阈值（`planet.zig:752, 1495, 1566`）；辐射显式积分在超大 dt 下会过零 → 截 0 K → `@log(0)` 出 −inf/NaN（§2.14 行 15）[推断]。
16. **水分阈值按质量而非深度写死**：`life.zig:83` 的 `waterMass > 1` 实为 0.52 mm 水深（n=7）[推导]；`life.zig:171` 的 `>= 0.1` 是 0.05 mm；`planet.zig:1430` 的 `1e6` 是 521 m；不同模块用同一质量数组的不同"直觉单位"，迁移时全部换成 `depth_mm()`。
17. **风场与水汽脱钩、方向视图 bug**：`planet.zig:1108`（科里奥利只加 x）、`1164`（水汽固定 1/4 给最右邻居）；`terrain.fs:146` 与 `terrain.vs:30` 叠加使 wind 视图 y 分量被乘两次 `kmPerWaterMass` [推断]。
18. **睡眠与锁的 UI 侧陷阱**：`play.zig:608` 开 Escape 菜单时 `update()` 直接 return → `defer_saveGame` 在菜单开着的整个期间都不会被执行（保存按钮点了没反应，要关菜单才保存）[推导：`play.zig:713-718` 位于 `if (self.showEscapeMenu) return;` 之后]。
19. **UI 键冲突/溢出**：工具栏 7 个按钮 x 到 430 而面板宽 400（`play.zig:952-983`，第 7 个按钮在面板外）；`"place-vegetation"` 同时用作 `PlaceVegetation` 与 `PlaceLife` 的 key（`972, 981`），两者共享按压态；`GameTool` 枚举注释与工具语义错位（`play.zig:89-95`：`DrainWater` 注释写成"set vegetation level to 1"等）。
20. **存档只写不读、路径写死、缺字段**：`play.zig:1073-1137` 写 `saves/abc/metadata.json` + `planet.dat`（elevation/temperature/vegetation/waterMass/waterVaporMass/airVelocity 的 u32 位模式小端裸流），**未存** `rainfall/airPositionError/average gases/timeBorn/lifeforms`（`1134 TODO: save lifeforms`），没有读档函数（主菜单 Load 为空壳 `main_menu.zig:189-193`）；格式无魔数/无版本校验，`format_version=0`。迁移时应有版本头、字段表、校验和与完整实体序列化。
21. **OpenCL 双后端腐烂**（§6.6）：`simulation.cl` 与 CPU 已 6 处不一致；要么删除，要么共享参数结构与单测。
22. **渲染侧**：每帧全量上传 8.5 MB、8 卦限无剔除（`planet.zig:534-536, 609-614` 作者自己写了 `really bad cache locality` / `TODO: only update for parts that changed`）；视差方向误用 `lightDir`（`terrain.vs:39`）；大气散射每像素 ~200 次 `exp`（`postprocess.fs:64-100`）；`originalColorTransmittance` 硬编码 1（`103`）；表面距离硬编码 500（`193`）；`ShaderProgram` uniform 位置每次查找（`renderer.zig:391-418`）；`Texture.deinit`/FBO 清理不完整。
23. **`loadFromImage` 等死路径**：`play.zig:212-217` `if (false)` 加载地球贴图；`sendWaterVapor`（`planet.zig:1391-1400`）、`getAirMass`（`1226`）、`tangentVectors`（`1026-1033`）、`getWavelengthColor` 的注释分支都是死代码；`simulation.cl`/`tracy_allocator`（`main.zig:298-301` 被注释）也是备用但未接入——仓库里"写了但没接上"的代码比例不低，读源码时要以实际调用链为准。

### 7.4 最小落地路线（若要在自研 WorldBox-like 中复刻这套球面气候）

1. **第 1 步（1 周级）**：纯数据核：`Icosphere`（n=6，4 万点）+ `[6]u32` 邻接 + 每点字段（elevation/water/vapor/temperature/vegetation）+ 单线程、owner-computes 的温度（太阳+辐射+导热）+ 水（蒸发/降水/径流）+ 植被（扩散+CO₂ 交换）；单元测试断言质量/能量守恒与单位换算（`depth = mass/area/ρ`）。
2. **第 2 步**：GPU 可视化：地形（triplanar+视差）+ 数据视图（温度/水汽/风/雨）+ 单点调试面板 + 工具（抬升/降水/种树/放兔）；所有视图用**独立 uniform** 传数据，避免属性复用缩放 bug。
3. **第 3 步**：并行化：固定分块 + 静态任务槽 + 双缓冲 owner-computes；线程池用条件变量与 work-stealing；只把"渲染快照"发布给渲染线程。
4. **第 4 步**：在单位、守恒、确定性、可存读档都过关之后，再考虑 OpenCL/GPU compute（CPU/GPU 共享参数结构体 + 双后端一致性测试），并补上实体层（稳定 ID、空间哈希、延迟增删、生态闭环的呼吸项）。

---

*本文档所有行号以 commit `006940ad` 为准；带 [推导] 的数字为常量代入估算、带 [推断] 的结论为静态代码推理，均未运行验证。*
