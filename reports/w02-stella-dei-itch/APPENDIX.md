# w02-stella-dei-itch 附录（APPENDIX）

> 本附录汇总可机械检索的速查表、公式、常数与证据锚点。所有路径相对工作根目录 `E:\新worldbox项目调查\参考项目`；`web_refs/w02-stella-dei-itch/page-src-*` 对应仓库 `zenith391/Stella-Dei` 的 `master@006940ad6bf31d7d7dac9188d3bd8f26521268c2` 只读快照（源码行号与工作区内文件一致）。

## A. 状态/枚举/常量速查表

| 名称 | 定义/取值 | 位置 | 说明 |
|---|---|---|---|
| `GameState` | `SplashScreen | MainMenu | GameIntro | Playing` | `page-src-src_main.zig:22-27` | 编译期 union 分发 |
| `GameTool` | `None, EmitWater, DrainWater, PlaceVegetation, PlaceLife, RaiseTerrain, LowerTerrain` | `page-src-src_states_play.zig:87-99` | 注释与后两项错位 |
| `Planet.DisplayMode` | `Normal=0, Temperature=1, WaterVapor=2, WindMagnitude=3, Rainfall=4` | `page-src-src_simulation_planet.zig:182-188` | F5 循环 |
| `Lifeform.Kind` | `enum { Rabbit }` | `page-src-src_simulation_life.zig:35` | 仅一种生命 |
| `Lifeform.State` | `wander | go_to_point(Vec3) | gestation{since}` | `page-src-src_simulation_life.zig:37-50` | — |
| `Direction` | `ForwardLeft, BackwardLeft, Left, ForwardRight, BackwardRight, Right` | `page-src-src_simulation_planet.zig:622-629` | 对应 6 邻居槽位 |
| `SimulationOptions` | `dt, solarConstant, planetRotationTime, gameTime, timeScale=1, solarVector` | `page-src-src_simulation_planet.zig:681-690` | `extern struct` |
| `USE_OPENCL` | `false` | `page-src-src_simulation_planet.zig:12` | 内核不生效 |
| `HEIGHT_EXAGGERATION_FACTOR` | `10` | `page-src-src_simulation_planet.zig:438` | 仅影响渲染点 |
| `VECTOR_SIZE` | `std.simd.suggestVectorLength(f32) orelse 4` | `page-src-src_simulation_planet.zig:25` | SIMD 宽度 |
| `planetRadius` | `5000` km（主菜单与 Play 均同） | `page-src-src_states_play.zig:206`，`page-src-src_states_main_menu.zig:50` | 地球约 6371 km |
| `subdivisions` | Play：Debug 6、Release 7；菜单：Debug 7、Release 8 | `page-src-src_states_play.zig:208`，`page-src-src_states_main_menu.zig:50` | 标准 icosphere 点数 `10·4ⁿ+2` |
| `solarConstant` | `1361` W/m²，UI 范围 0–5000，步进 ±100 | `page-src-src_states_play.zig:133`、`892-897` | 地球太阳常数 |
| `planetRotationTime` | `86400` s | `page-src-src_states_play.zig:135` | 1 游戏日=1 自转 |
| `timeScale` | 默认 `6*3600=21600` 游戏秒/真实秒；范围 1..200,000,000；按钮步进 ±10800 | `page-src-src_states_play.zig:149`、`1057-1070` | — |
| `axialTilt` | `0`（注释 `//23.4`） | `page-src-src_states_play.zig:130-131` | 保存但未启用 |
| `ATMOSPHERE_MASS` | `5.15×10^18 kg`（`5.15 * 10^(18-9)`，单位 10⁹ kg） | `page-src-src_simulation_planet.zig:332` | 均分到各点 |
| 大气组成 | N2 `78.084%`、O2 `20.946%`、CO2 `0.6%`（前生物估计） | `page-src-src_simulation_planet.zig:329-331` | CO2 非现代值 |
| 初始温度 | `273.15+22.0=295.15 K`，Play 再统一 `@memset(...,293.15)` | `page-src-src_simulation_planet.zig:327`，`page-src-src_states_play.zig:221` | 规避初始温差 bug |
| `groundCp / waterCp` | `700`；(>273.15 K) `4184`，否则 `2093` J/K/kg | `page-src-src_simulation_planet.zig:704-706` | — |
| 点质量估算 | `area * 0.1 m * 5513 kg/m³` | `page-src-src_simulation_planet.zig:711` | 注释自称“0.72m thick??” |
| `thermalConductivityMultiplier` | `10.0`（ground 1×10、water 0.6089×10） | `page-src-src_simulation_planet.zig:754-757` | 游戏化放大 |
| 发射率 `emissivity` | `0.93` | `page-src-src_simulation_planet.zig:815` | 水 0.96/石灰岩 0.92 的折中 |
| Stefan-Boltzmann 常数 | `5.670374×10^-8` | `page-src-src_simulation_planet.zig:812` | W·m⁻²·K⁻⁴ |
| 温室项 | `min(radiant*0.9, (h2o*4 + co2*40) * ln(radiant) * 64000)` | `page-src-src_simulation_planet.zig:821` | 经验拟合 |
| 精确/近似阈值 | `simulatePrecisely = dt < planetRotationTime/4`（默认 21600 s） | `page-src-src_simulation_planet.zig:752` | 近似分支热损失 `/1.75` |
| `shareFactor` | `min(0.00002*dt/(6*numIterations), 1/7)` | `page-src-src_simulation_planet.zig:963` | 每次分水比例 |
| 液态水流阈值 | `dt < 86400/4 = 21600` 且 temp>273.15 K | `page-src-src_simulation_planet.zig:972`、`995` | — |
| 沸腾阈值/速率 | temp>373.15 K；`evaporationAmt = 0.1 * meanPointArea * dt` | `page-src-src_simulation_planet.zig:967`、`983-988` | — |
| 降雨条件 | `RH>0.95` 且 `T<373.15` 且 云下高度<15 km | `page-src-src_simulation_planet.zig:1072-1075` | 雨量 `min(mass, 0.5*dt*mass/100000)` |
| 降雨衰减 | `rainfall *= (1 - dt/86400)` | `page-src-src_simulation_planet.zig:1041` | 日衰减 |
| 大气体积 | 对流层高 `12,000 m` | `page-src-src_simulation_planet.zig:1327` | 用于 `substanceDivider` |
| 水的摩尔质量 | `18.015 g/mol`；NA=`6.02214076×10²³`；k=`1.380649×10⁻²³` | `page-src-src_simulation_planet.zig:1329-1332`、`1191` | — |
| Tetens 公式 | `0.61078 * exp(17.27*(T-273.15)/(T-237.3... )) *1000`（源码原文 `(temperature + 237.3 - 273.15)`） | `page-src-src_simulation_planet.zig:1243-1245` | 预计算 0–1000 K 表，1 K 步长 + lerp |
| 风速公式 | Coriolis `spinRate*2*sin(lat)*dt`，`spinRate = 2π*radius/(rotationTime*500000)`；阻力 `dragCoeff=1.55` | `page-src-src_simulation_planet.zig:1094`、`1108`、`1114-1119` | 气压梯度风分支 `if(false)` |
| 风的粘度 | `2.791e-7 * (273.15+20)^0.7355` Pa·s | `page-src-src_simulation_planet.zig:1092` | `airSpeedMult=1-airViscosity` |
| 植被衰减 | 水≥1e6 时 `-0.0001*dt`；太热>353.15 K `-0.00001*dt`；无 CO2 时 `-(1-enoughCO2)*dt*0.00001` | `page-src-src_simulation_planet.zig:1430`、`1444`、`1446-1447` | — |
| 植被扩散 | 邻居植被更低时 `+0.000001*dt*newVegetation` | `page-src-src_simulation_planet.zig:1432-1436` | — |
| CO2→O2 | `gasMass = newVegetation*dt*0.1/meanPointArea` | `page-src-src_simulation_planet.zig:1440-1443` | 全局平均量直接增减 |
| 兔子妊娠/成熟 | `GESTATION_DURATION=86400`；`SEXUAL_MATURITY_AGE=43200`；寿命 `10*86400` | `page-src-src_simulation_life.zig:69-70`、`86` | 游戏秒 |
| 兔子饱食 | 初始 100，`-= dt*0.001`；<10 饿死；<80 进食；吃 `min(veg, (100-satiety)/100)` | `page-src-src_simulation_life.zig:33`、`78`、`85`、`97-103` | — |
| 兔子温度阈值 | >30°C 找更冷邻居；<5°C 找更热邻居；>60°C 死亡 | `page-src-src_simulation_life.zig:84`、`109`、`121` | 摄氏度偏移 273.15 |
| 求偶参数 | 距离<100；吸引度 `0.4+rand*0.1`；成功 1/100；失败对方 `+0.05`；冷却 3600；阈值自然衰减 `-0.000001*timeScale` 下限 0.3；产仔后设 25；1/6 母体死亡 | `page-src-src_simulation_life.zig:89-93`、`134-163`、`192-197` | — |
| 工具效果 | EmitWater `+0.00005*timeScale/kmPerWaterMass`（上限 25 km 等效）；DrainWater 清零+6 邻居；Raise/Lower ±0.4 km（邻居 ±0.2），限制 `radius±20`；PlaceVegetation=1；PlaceLife 生成 1 只 | `page-src-src_states_play.zig:616-653`、`763-771` | — |
| 更新频率 | `16666666*2 ns ≈ 33.3 ms`（约 30 Hz） | `page-src-src_main.zig:237` | 渲染独立 vsync |
| 存档 schema | `saves/abc/metadata.json` + `saves/abc/planet.dat`；`format_version=0` | `page-src-src_states_play.zig:1076-1099` | 无读档 |

## B. 公式与单位换算速查

1. 每点面积：`meanPointArea = 4πr²/N`（`getMeanPointArea` 用 f64 并把 r 从 km 换成 m，`page-src-src_simulation_planet.zig:488-495`）。
2. 点间平均距离：`meanDistance = sqrt(meanPointArea)`（m），`meanDistanceKm = meanDistance/1000`（`:736`、`:959-960`）。
3. 水质量→等效水高：`kmPerWaterMass = (1/1000) / meanPointArea / 1000 * 1_000_000_000`（km per 10⁹ kg），即 `=10⁶ / (1000 × 1000 × meanPointArea_m2)`（`:476-486`）。
4. 传热：`q = -k * ΔT / Δx`（W/m²）；`heatTransfer = q * meanPointAreaTime`（`meanPointAreaTime = meanPointArea * dt`）；`ΔT_receiver = heatTransfer / C_neighbor`；发送者 `totalTemperatureGain -= ΔT_receiver`（`:773-794`）。
5. 太阳辐照：`solarCoeff = max(0, normal·solarVector)`；`ΔT = solarConstant * solarCoeff * meanPointAreaTime / heatCapacity`（`:796-808`）。近似模式 `solarCoeff = 1 - |z|`（`:847`）。
6. 热辐射：`radiant = σ T⁴ ε`；`ΔT_loss = (radiant - greenhouse) * meanPointAreaTime / heatCapacity`（精确）或 `/ (heatCapacity/1.75)`（近似）（`:810-825`、`:862-875`）。
7. 分压：`P = m k T / substanceDivider`；`substanceDivider = (meanPointArea*12000) * 18.015 / 10^12 / NA`（`:1190-1194`、`:1324-1334`）。
8. 相对湿度：`RH = P_partial / P_eq(T)`；饱和含湿量 `m_eq = P_eq(T) * divider / (T k)`（`:1273-1308`、`:1294-1304`）。
9. 气压显示：`getAirPressure = P(vaporMass + avgN2 + avgO2 + avgCO2 + 1)`，调试面板除以 100,000 显示 bar（`:1231-1233`，`page-src-src_states_play.zig:1038`）。
10. 水汽柱 cm 换算：`waterVaporMass[point] * 1e9 / meanPointArea * kmPerWaterMass * 100000`（`page-src-src_states_play.zig:1020`）。
11. 高度夸张：`exaggeratedElev = (totalElevation - radius) * 10 + radius`（`page-src-src_simulation_planet.zig:542`）。
12. 太阳方向：`sunPhi = gameTime / planetRotationTime * 2π (mod 2π)`；`solarVector = (cos φ, sin φ, 0)`（`page-src-src_states_play.zig:612-614`、`461-463`）。
13. 植被色：`solarIrrCoeff = solarConstant * meanPointArea * N`；`T_sun = (solarIrrCoeff/σ)^(1/8) * 4`；`λ_max = 0.002897729 / T_sun`（nm 乘 1e9）（`page-src-src_simulation_planet.zig:1412-1418`）。
14. 大气散射：`density = exp(-heightScaled*4.0) * (1-heightScaled)`；`scatteringCoeff = (400/wavelengths)^4`，波长 `(700,530,440)`（`page-src-src_shaders_postprocess.fs:52-59`、`84-87`）。

## C. 文件/符号 → 职责对照表

| 文件 | 关键符号 | 职责 |
|---|---|---|
| `src/main.zig` | `Game`, `GameState`, `updateLoop`, `render`, `main` | 入口、窗口、状态回调分发、30 Hz 更新线程、渲染主循环 |
| `src/loop.zig` | `Job(T)`, `EventLoop` | 全局任务队列、工作线程、fork/join 原语 |
| `src/simulation/planet.zig` | `Planet`, `generate`, `simulate`, `simulateTemperature`, `simulateWater`, `simulateVegetation`, `upload`, `render`, `loadFromImage`, `computeNeighbours`, `getNearestPointTo`, `getEquilibriumVaporPressure`, `getRelativeHumidity`, `getPartialPressure`, `getSubstanceDivider`, `computeHeatCapacity`, `sendWater`, `computeHeatCapacity` | 行星模拟全部 + 渲染上传 |
| `src/simulation/life.zig` | `Lifeform`, `Lifeform.aiStep`, `Lifeform.State`, `Lifeform.initMeshes` | 兔子 AI 与繁殖 |
| `src/simulation/simulation.cl` | `simulateTemperature` 内核 | OpenCL 温度（禁用） |
| `src/states/play.zig` | `PlayState`, `PlayState.update`, `PlayState.renderScene`, `PlayState.renderUI`, `PlayState.saveGame`, `GameTool`, `QuadMesh`, `SunMesh` | 主玩法状态、工具、HUD、存档 |
| `src/states/main_menu.zig` | `MainMenuState` | 主菜单展示行星、New/Load/Settings/Exit |
| `src/states/game_intro.zig` | `GameIntroState` | 开场文字 → PlayState |
| `src/states/splash_screen.zig` | （未读） | 启动画面 |
| `src/renderer.zig` | `Renderer`, `Texture`, `TextureCache`, `Shader`, `ShaderProgram`, `Framebuffer` | GL 资源封装、shader 加载/重载 |
| `src/ui.zig` | `UiComponentState`, `button`, `toolButton`, `label`, `coloredLabel`, `window` | NanoVG 立即模式控件与状态缓存 |
| `src/utils.zig` | `IcosphereMesh`, `CubeMesh`, `getWavelengthColor` | 网格生成、波长→RGB |
| `src/perlin.zig` | `p3d`, `fbm`, `noise`, `setSeed` | 3D 噪声 |
| `src/audio.zig` | `AudioSubsystem`, `SoundTrack` | miniaudio 音乐播放 |
| `src/ObjLoader.zig` | `readObjFromFile`, `Mesh` | OBJ 加载 |
| `src/shaders/terrain.*` | — | 地表/水/雪/选中高亮/5 种显示模式 |
| `src/shaders/postprocess.*` | `raySphere`, `densityAtPoint`, `opticalDepth`, `calculateLight`, `linearizeDepth` | 大气散射 + bloom 合成 + 色调映射 |
| `src/shaders/clouds.*` | — | 海/云壳 |
| `src/shaders/skybox.*`, `sun.*`, `entity.*` | — | 星空、太阳、生命体模型（未读） |

## D. 页面/日志/Issue 事实 → 代码对应表

| 页面/日志/issue 陈述 | 出处 | 源码对应/差异 |
|---|---|---|
| “SimEarth-inspired / successor to SimEarth” | `page-1.txt:14`、`page-3.txt:14`、`page-8.md:9` | 无代码对应（设计定位） |
| “open-source and free / GPL-3.0” | `page-1.txt:16`、`:44` | `page-9.json` license gpl-3.0；仓库根 `LICENSE` 35,149 B |
| 每局荒芜、不稳定、无生命的行星 | `page-1.txt:20-21` | `generate` 中 `vegetation=0`、`waterMass=max(0, seaLevel-value)/...`，生命列表空 |
| “send a meteor to beta-test life” | `page-1.txt:25-26` | 源码流星分支 `and false` 永不执行；issue #6 仍 open（`page-src-src_simulation_planet.zig:1533`） |
| “CO2、2°C 升温” 实验 | `page-1.txt:30` | 太阳常数可调；CO2 只有初始常量，没有玩家调 CO2 的 UI（`page-src-src_states_play.zig:882-909`） |
| “unlockable divine abilities / civilizations” | `page-8.md:5` | 无实现；`GameTool` 全部可用无解锁（`page-3.txt` 无对应） |
| Pt.1：ico-sphere 选型、六邻域、sendWater、假水 | `page-3.txt:18-46` | 与 `utils.zig`、`planet.zig` 相符 |
| Pt.2：Fourier `q=-kΔT/Δx`、Stefan-Boltzmann、km 单位、半径 5000 km | `page-4.txt:14-54` | `simulateTemperature` 与之对应；温室项为 0.2.0 后新增（`page-12-commits.json` 2023-03-20） |
| Pt.2：7 steps = 41,000 点、9 steps 幻灯片 | `page-4.txt:54`、`:60` | 标准 icosphere 7 次细分 163,842 点（`10·4⁷+2`）；Play Release 用 7（`page-src-src_states_play.zig:208`）[推断：口径不同] |
| Pt.2：Navier-Stokes 被推迟 | `page-4.txt:58` | commit 2022-05-29 开始、2022-06-04 回退（`page-17-commits2.json`） |
| 0.1.1：水汽、风、植被需雨、海平面 ±5 km | `page-5.txt:15-20` | 水汽/风/海平面相符；植被当前不读 rainfall；海平面在 `generate` 里 `(random-0.5)*10` 即 ±5 km（`page-src-src_simulation_planet.zig:344`） |
| 0.2.0：fBm 地形、大气/HDR/bloom/F11、O2/CO2/N2、NanoVG、去 1000 km 水塔、修自转 | `page-6.txt:14-36` | fBm 在 `perlin.zig:45-59`；大气/HDR/bloom 在 `play.zig:335-428` 与 `postprocess.fs`；F11 在 `main.zig:165-173`；NanoVG 在 `renderer.zig`/`ui.zig`；水塔修复不可直接验证，但见 issue #7/水循环改写对照 commit |
| 0.2.0：植被随日照变色、为植物进化做准备 | `page-6.txt:32` | `simulateVegetation` 推 `plantColorWavelength`（`planet.zig:1411-1418`）；无植物进化代码 |
| issue #1 生命：原核/真核、营养物、蓝藻 | `page-15-issues.json` #1 | 未实现；仅有 Rabbit |
| issue #2 大气：分层气体、气压可视化、Clouds? | `page-15-issues.json` #2 | 部分：O2/CO2/水汽已加，但为全局平均标量；可视化用 F5 单点值；无云模拟（只有壳渲染） |
| issue #3 物理统一 | `page-15-issues.json` #3 | 大多勾选；水物理未勾；`axial tilt` 被移除后又加回常量 0 |
| issue #5 `Planet.upload` 瓶颈 → geometry shader | `page-15-issues.json` #5 | `upload` 仍 CPU 逐点写 VBO（`planet.zig:507-602`），未迁移 |
| issue #7 每 6 tile 共享空气数据 | `page-15-issues.json` #7 | 未实现；当前每点独立 `airVelocity`/`waterVaporMass` |
| README：Zig `2024.5.0-mach`、`zig build` | `page-8.md:17-35` | `build.zig.zon` version 0.2.0，依赖 zalgebra/zigimg/mach_glfw；`build.zig` 无硬编码 Zig 版本 |

## E. 证据锚点索引（≥15 条）

1. `web_refs/w02-stella-dei-itch/page-1.txt:12` — “highly experimental prototype”“far from done” 的原话。
2. `web_refs/w02-stella-dei-itch/page-1.txt:14-31` — “control your own planet / Create / Make life / Destroy” 玩法描述。
3. `web_refs/w02-stella-dei-itch/page-1.txt:38-48` — 状态 In development、平台、GPL、标签、语言、输入、链接。
4. `web_refs/w02-stella-dei-itch/page-1.txt:53-59` — 0.2.0 包体积 65 MB/67 MB，devlog 列表。
5. `web_refs/w02-stella-dei-itch/page-3.txt:14` — 想做 SimEarth 续作的设计动机。
6. `web_refs/w02-stella-dei-itch/page-3.txt:18-29` — UV 球/斐波那契/ico-sphere 选型与六邻域扩散。
7. `web_refs/w02-stella-dei-itch/page-3.txt:38-46` — 假水 → `sendWater` → 无 Navier-Stokes。
8. `web_refs/w02-stella-dei-itch/page-4.txt:29-46` — Fourier 1D 公式与量纲推导链。
9. `web_refs/w02-stella-dei-itch/page-4.txt:50-54` — 热导率滑块/轴倾角被移除、3D Perlin、高度 ×10、7 steps 41,000 点。
10. `web_refs/w02-stella-dei-itch/page-4.txt:58-60` — Navier-Stokes 推迟、9 steps 幻灯片、优化吐槽。
11. `web_refs/w02-stella-dei-itch/page-5.txt:14-21` — 0.1.1 变更清单与湿度图说明。
12. `web_refs/w02-stella-dei-itch/page-6.txt:14-36` — 0.2.0 变更清单（NanoVG、大气/HDR/bloom、气体、植被色、fBm、水塔、自转）。
13. `web_refs/w02-stella-dei-itch/page-6.txt:22` — “start working on actual gameplay instead of *gasp*-phics”。
14. `web_refs/w02-stella-dei-itch/page-8.md:5-9` — README 定位（文明/可解锁神力/“playing god”）。
15. `web_refs/w02-stella-dei-itch/page-8.md:17-35` — Zig 版本与编译命令（含 PixelGuys 错链）。
16. `web_refs/w02-stella-dei-itch/page-9.json` — 仓库元信息（Zig、GPL-3.0、2021-10-26 创建、2024-11-09 push、48 star、7 issues）。
17. `web_refs/w02-stella-dei-itch/page-11-tree.json` — 619 项 tree、src 文件与体积。
18. `web_refs/w02-stella-dei-itch/page-12-commits.json` — 最近 30 次提交（含 2023-03 温室/近似温度、2024 Zig 升级）。
19. `web_refs/w02-stella-dei-itch/page-13-releases.json` — 仅 0.2.0 release。
20. `web_refs/w02-stella-dei-itch/page-14-branches.json` — master 与 rewrite 同 commit。
21. `web_refs/w02-stella-dei-itch/page-15-issues.json` — 7 条 open issue 的正文（生命、大气、物理、历史按钮、upload 瓶颈、陨石、空气共享）。
22. `web_refs/w02-stella-dei-itch/page-17-commits2.json` — 2022 年提交（Navier-Stokes 试验与回退、OpenCL、aiStep 前身）。
23. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:12` — `USE_OPENCL=false`。
24. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:96-180` — `Planet` 字段与单位注释。
25. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:238-405` — `generate` 地形/海平面/大气/网格初始化。
26. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:701-714` — 热容计算。
27. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:750-880` — 温度两档模拟。
28. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:951-1084` — 水/蒸发/降雨。
29. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:1086-1184` — 风（含 `if(false)` 梯度风）。
30. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:1402-1452` — 植被模拟。
31. `web_refs/w02-stella-dei-itch/page-src-src_simulation_planet.zig:1454-1629` — `simulate` 调度与空的地质/流星分支。
32. `web_refs/w02-stella-dei-itch/page-src-src_simulation_life.zig:72-231` — 兔子完整 `aiStep`。
33. `web_refs/w02-stella-dei-itch/page-src-src_states_play.zig:87-99` — `GameTool` 枚举与错位注释。
34. `web_refs/w02-stella-dei-itch/page-src-src_states_play.zig:607-720` — 工具效果与时间推进。
35. `web_refs/w02-stella-dei-itch/page-src-src_states_play.zig:1073-1137` — `saveGame` 格式。
36. `web_refs/w02-stella-dei-itch/page-src-src_loop.zig:132-204` — `EventLoop`。
37. `web_refs/w02-stella-dei-itch/page-src-src_main.zig:219-240` — `updateLoop`。
38. `web_refs/w02-stella-dei-itch/page-src-src_utils.zig:37-103` — icosphere 细分去重。
39. `web_refs/w02-stella-dei-itch/page-src-src_shaders_postprocess.fs:52-105` — 大气散射。
40. `web_refs/w02-stella-dei-itch/page-src-src_shaders_terrain.fs:131-156` — 5 种显示模式着色。

## F. 未验证项清单（需后续核实）

| 编号 | 未验证事项 | 原因 | 建议核实方式 |
|---|---|---|---|
| U1 | 任何运行时性能数据（UPS/FPS/内存） | 未编译运行 | 在 Linux/Windows 以 Debug/ReleaseSafe 跑 `zig build run`，记录 `averageUpdateTime` 与 FPS |
| U2 | 0.2.0 itch 可执行包是否与 `master@006940ad` 一致 | 未下载执行包 | 下载 65 MB zip，或对照 0.2.0 tag/日期的提交 |
| U3 | 7 steps 点数（devlog 41,000 vs 标准 163,842） | 仅按公式推断 | 运行一次看日志 `There are {d} points in the ico-sphere.`（`page-src-src_simulation_planet.zig:400`） |
| U4 | `addLifeform` 在 `aiStep` 妊娠路径中是否死锁 | 未运行；仅读锁语义推断 | 放置多只兔子并加速至生产，观察是否卡死；或写单测触发 |
| U5 | `zig build test` 是否编译/通过 | 未执行；测试签名看起来过时 | 用 Zig `2024.5.0-mach` 运行 |
| U6 | 植被是否在任何版本中依赖 rainfall | 未见对应代码；日志与 master 不一致 | 对比 0.1.1 对应日期提交 |
| U7 | 0.2.0 之后的温室/近似温度分支是否稳定 | 无运行数据；`/1.75` 为手调 | 运行观察温度极值与漂移 |
| U8 | Homepage/Wiki/Reddit 是否曾有额外设计文档 | 404/空/403；Discord 未进 | 若获得 Discord 入口或 Wayback 快照可补 |
| U9 | `assets/big-earth.png` 高度图加载路径效果 | 代码 `if (false)` 关闭 | 改开关运行验证 `loadFromImage` |
| U10 | OpenCL 内核若开启能否编译并与 CPU 一致 | 未启用、未测试；源码明显失同步 | 需修 `int temp`/`waterLevel`/温室项后对比 |
| U11 | 音频、OBJ 加载、splash 状态、entity/skybox/sun shader 细节 | 与核心模拟无关，未精读 | 如需渲染复刻再读 |
| U12 | `deps.zig` 旧 zigmod 是否仍被任何构建路径引用 | 仅确认 `build.zig` 未使用 | `rg deps.zig` 全仓（未做） |

## G. 失败抓取与替代来源记录

- Homepage `https://bwsecondary.ddns.net/stella-dei` → HTTP 404、0 字节（`page-10.html`）。
- GitHub Wiki → `/wiki` 重定向到仓库页（`page-16-wiki.html`），`git ls-remote https://github.com/zenith391/Stella-Dei.wiki.git` 无 ref；`has_wiki=true` 但无页面。
- Reddit `r/alt_gamedev/comments/17omiln`（搜索摘要标题 “Stella Dei is a sandbox game about creating planet and...”）→ 新 Reddit 403 Blocked（`page-19-reddit.json`），old.reddit 返回欢迎/登录页（`page-21-reddit-old.json`），未采信其内容。
- Discord `https://discord.gg/Cq3Fr2FTWs` → 需登录的动态页面，未抓取。
- 替代来源：itch 主页/devlog 4 篇、GitHub README/API/commits/issues、GitHub raw 源码快照，足以还原设计与机制。

## H. 机制详解补注（中文散文版）

### H.1 为什么“每点一柱”模型能在 5000 km 行星上跑起来

Stella Dei 的每个球面点并不代表一个真实体素，而是代表一块“从地表到 12 km 对流层顶的竖直气柱”加上其下方的固体地壳。`waterMass` 只记液态水，`waterVaporMass` 记气柱里的水汽，`averageNitrogenMass`、`averageOxygenMass`、`averageCarbonDioxideMass` 是全行星共享的三个标量再按点数均分。这样做的结果是：所有热力学与气象公式都退化成“单点标量运算 + 六邻居循环”，不需要三维网格、不需要流体求解器，也不需要在 GPU 上做粒子。代价是风只能按切平面二维速度近似，云只存在于着色器的壳上，温室效应只能靠一个拟合公式。对于以“让玩家看到自己改动太阳常数和海平面后世界的反应”为目标的原型，这种取舍是合理的；如果自研项目追求的是区域气候差异、山脉雨影或季风，就必须升级到多层或分块大气模型。

### H.2 双缓冲与阶段顺序为什么重要

温度模拟里，`newTemperature` 先被拷成当前温度，然后每个点把传给邻居的热量加进邻居的 `newTemperature`，同时从自己的累计增益里扣除；全部点处理完才交换新旧数组。水、水汽、植被同理。这样做避免了“边读边写”的因果混乱：一个 tick 内所有点的更新都基于同一份旧状态，结果与线程划分顺序无关，因此多线程分块不会改变结果。代价是要维护成对的数组（温度、水、水汽三组），内存约翻倍，而且每个阶段都要先把新数组初始化为旧值。自研引擎若采用同类结构，应把“只读旧状态、只写新状态”写成硬约束，并在调试构建里断言没有读 `new*` 字段。

### H.3 时间倍率与物理时间步的坑

`PlayState.timeScale` 的单位是“每个真实秒对应的游戏秒”，默认 21600，也就是让玩家在几十秒内看到一天的昼夜与天气变化。但源码在推进 `gameTime` 时用的是 `updateTime * timeScale`，其中 `updateTime` 是本次模拟实际消耗的墙钟秒数；而 `Planet.simulate` 收到的 `dt` 是主循环平滑后的帧间隔，物理积分用的是 `dt * timeScale`。两者在机器流畅时接近，在卡顿时会分叉：模拟一步积分的游戏时长可能远大于日历前进的时长。更严重的是，当 `dt * timeScale` 超过 21600 秒（默认自转周期的四分之一）时，温度会切到平均化近似分支；当超过 15000 秒时水模拟被整体跳过；当 `timeScale ≥ 100000` 时生命模拟被跳过。也就是说，玩家加速到很高的倍率时，看到的并不是“更快的同一套物理”，而是逐级降级的另一套近似。自研项目要么明确向玩家展示这些降级档位，要么把“游戏时间步”与“真实经过时间”统一成同一个计数器并用子步累加，避免日历与物理各走各的。

### H.4 生命系统的可迁移与不可迁移之处

可迁移的是“环境阈值 + 小状态机 + 资源反馈”的结构：一只兔子只需要知道自己所在点的温度、水量、植被和年龄，就能在觅食、避热、避冷、求偶、妊娠之间切换；繁殖成功率随失败次数下降（`sexualCriteria` 每次 +0.05），能自然形成“难配对—最终配对”的节奏。不可迁移的是它的实现细节：最近点查询是 O(点数) 的暴力扫描，伙伴搜索是 O(兔子数) 的遍历，每只兔子各自持有用毫秒时间戳播种的 PRNG，既不可复现，也无法在读档后恢复。自研项目若要做大量生物，需要把“所在格索引”缓存到实体上，把随机数改成世界级可存档的种子流，并用空间哈希或网格分桶替代全局扫描。

### H.5 与 WorldBox-like 的对应关系

WorldBox 式游戏以方形瓦片网格和“文明/国家/生物/灾害”宏观系统见长，而 Stella Dei 的强项恰好是“行星尺度的环境场模拟”。两者互补：Stella Dei 提供了把地形、温度、水、风、植被、气体耦合在一张六邻域球面网格上的完整公式与常数（见 B 节），但没有文明、国家、战争、宗教、经济、科技、灾害循环。自研项目如果只想要“环境沙盒”层，可以直接参考其气候/水循环管线；如果想要“上帝沙盒 + 文明演化”，则应把它的场层作为“世界底层状态”，在其上另建宏观聚合。需要警惕的是，Stella Dei 的每个点有上百万级的水量数值与数万平方公里的单点面积，宏观聚合时不能直接按“1 点 = 1 人”，而应在文化/人口层使用独立的抽象网格与比例尺。
