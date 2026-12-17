# 05-stella-dei 深度调研报告：Stella Dei

## 0. 元信息与仓库速览

| 项 | 值 |
|---|---|
| 项目 / 仓库 | Stella Dei（GitHub `zenith391/Stella-Dei`，本地 remote 亦为此地址；README 的 clone 示例仍写 `PixelGuys/Stella-Dei`；`build.zig.zon` 包名 `stella-dei` 版本 `0.2.0`） |
| 本地路径 | `repos/05-stella-dei` |
| commit | `006940ad6bf31d7d7dac9188d3bd8f26521268c2`，2024-11-08T21:16:38+01:00，提交信息 `update zalgebra` |
| 许可证 | GPL-3.0（`LICENSE` 35KB；`zigmod.yml:3` 写 `GPL-3.0-or-later`；GitHub API 识别为 GPL-3.0） |
| 规模 | 527 个文件（不含 `.git`），磁盘约 160MB（含 `.git`）；`src/` 下 Zig 共 6033 行（含 `src/vendor/tracy.zig` 529 行），GLSL 12 个文件 589 行；大量 C/C++ 文件在 `deps/`（OpenGL 手写绑定 `gl3v3.zig` 5053 行、nanovg Zig 移植 2290+942+839 行、Tracy 0.8.2、miniaudio、OpenCL 头） |
| 语言占比 | 核心逻辑 100% Zig（要求 Zig `2024.5.0-mach` / `0.13.0-dev.351+64ef45eb0`，见 README），渲染 OpenGL + GLSL 330 |
| 维护状态 | GitHub 创建于 2021-10-26，`pushed_at` 2024-11-09，48 star / 1 fork / 7 open issues，未归档；本地历史被压成单个提交（无法回溯迭代）。itch.io 页面自述 "**highly experimental prototype**"，提供 Windows/Linux 可下载 demo（2026-12-17 抓取） |
| 测试 | 全仓库仅 1 个 `test` 块（`src/main.zig:398-404`），且调用 `Game.init()` 未传参、与 `main.zig:52` 的 4 参签名不符，`zig build test` 预计无法编译 [推断]；无任何模拟/物理单元测试 |

**扩展名分布（不含 `.git`，实测 `find | sed | uniq -c`）**：`.h` 93、`.hpp` 88、`.cpp` 77、`.c` 40、`.zig` 33、`.png` 25、`.mk` 22、`.svg` 14、`.jpg` 13；`.h/.hpp/.cpp` 绝大多数来自 `deps/tracy-0.8.2`、`deps/nanovg` 等内嵌库，自研代码只有 `src/` 下的 16 个 Zig 文件（6033 行）。

一句话定位：受 SimEarth 启发的 3D 行星沙盒原型——在二十面体细分球面上做温度传导、水/水汽/降水/风、植被与兔子的连续物理模拟，并用 7 个"神迹工具"改动地形与水体；**尚无文明、国家、宗教、经济等 SimEarth 宏观玩法**，与 README 营销语中的 "civilizations" 差距很大。

## 1. 项目定位与架构总览

**设计目标**（综合 README、itch 描述与源码）：从一颗由 Perlin 噪声生成的球状行星出发，玩家用工具抬高/降低地形、放水/排水、种植物、放兔子，观察温度—蒸发—降雨—植被—草食动物的反馈；核心卖点是一个"物理合理但粗略"的行星气候模型，而非格子 WorldBox 式文明推演。

**目录职责**（均位于 `src/`）：

| 路径 | 职责 |
|---|---|
| `main.zig`（404 行） | 入口、GLFW 窗口/上下文创建、`Game` 状态机、事件回调分发、渲染主循环、`updateLoop` 更新线程 |
| `loop.zig`（204 行） | 自研无工作窃取的任务队列 `EventLoop` 与泛型 `Job(ResultType)` |
| `simulation/planet.zig`（1654 行） | 全部行星数据与物理：网格、邻居、温度、水、水汽、风、降水、植被、气体、并行调度、上传 GPU |
| `simulation/life.zig`（232 行） | `Lifeform`（当前只有兔子）及其有限状态机 AI |
| `simulation/simulation.cl`（87 行） | 温度模拟的 OpenCL 内核（`USE_OPENCL = false`，实际未启用） |
| `states/play.zig`（1144 行） | 主玩法状态：相机、工具、模拟调用、场景渲染、NanoVG UI、存档 |
| `states/main_menu.zig`（227 行） | 主菜单：实时旋转地球贴图/随机行星 + 3 个菜单项 |
| `states/game_intro.zig`（91 行） | 开场字幕（3 秒淡入，点击淡出后进入 `PlayState`） |
| `states/splash_screen.zig`（63 行） | 14 秒启动 Logo 画面（Debug 模式跳过，`main.zig:358-364`） |
| `renderer.zig`（498 行） | 着色器程序、纹理/缓存、Framebuffer、NanoVG 生命周期 |
| `ui.zig`（208 行） | 基于 NanoVG 的即时模式控件（按钮/工具按钮/窗口/文字） |
| `utils.zig`（306 行） | 二十面体球网格生成 `IcosphereMesh`、立方体/四边形网格、波长→RGB |
| `perlin.zig`（92 行） | 经典 Improved Perlin 噪声移植 + fbm + 3 层域扭曲 `noise()` |
| `ObjLoader.zig`（161 行） / `audio.zig`（170 行） | 简易 OBJ 加载（兔子模型）/ miniaudio 音乐管理 |
| `shaders/`（12 文件 589 行） | 6 组 GLSL（terrain/entity/skybox/sun/clouds/postprocess） |
| `deps/` | `gl3v3.zig`（由 zig-opengl 生成器对 `gl.xml` 生成，`deps/gl3v3.zig:15-22`）、nanovg、tracy、miniaudio、OpenCL 头 |

**顶层依赖方向**：`main` → `states/*` → `simulation/planet` → `perlin`/`utils`/`loop`；`states/*` → `renderer` → `ui`(nanovg)。但边界并不干净：`planet.zig` 直接 `@import("gl")` 做 VAO/VBO 上传，`simulation` 依赖渲染层；`PlayState` 直接持有并操纵 `Planet` 的所有数组（做工具、保存、UI 读数）；`main.zig:13` 还有全局可变 `renderer`。

**全模块覆盖表（顶层目录/模块逐行登记，是否精读以 `READING_LOG.md` 为准）**

| 模块 / 目录 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/` 入口 | 窗口、状态机、双循环 | `main.zig` | 是（全文 404 行） | tagged union 编译期分发；渲染线程 + `updateLoop` worker | 零样板状态机；状态切换先 init 后 deinit 的内存峰值教训 |
| `src/loop.zig` | 任务池 | `loop.zig` | 是（全文 204 行） | `Job(R)` 闭包、`EventLoop` 自适应退避 | 130 行无依赖并行设施；注意自等待与分配 |
| `src/simulation/` | 行星数据与物理、实体、OpenCL | `planet.zig`、`life.zig`、`simulation.cl` | 是（全文/分段全文） | 测地网格、SoA 双缓冲、温度/水/风/植被、兔子 FSM | 全部核心模式来源；并行写竞争与单位事故的反面教材 |
| `src/states/` | 四个游戏状态 | `play.zig`、`main_menu.zig`、`game_intro.zig`、`splash_screen.zig` | 是（全部全文） | 工具/相机/渲染管线/UI/存档/演出 | 数据视图、NanoVG 轻 UI、HDR+Bloom+大气管线 |
| `src/renderer.zig` | GL 程序/纹理/FBO/UI 生命周期 | `renderer.zig` | 是（全文 498 行） | `@embedFile` 着色器 + 热重载；RGB16F 双目标 | 资源缓存与 `TextureCache`；deinit 缺口需补 |
| `src/ui.zig` | 即时 UI 控件 | `ui.zig` | 是（全文 208 行） | 名称键控状态表；悬停/按压动画 | 无 ImGui 的轻量交互；需补输入拦截与唯一 ID |
| `src/utils.zig`、`src/perlin.zig`、`src/ObjLoader.zig` | 网格/噪声/资产 | `utils.zig`、`perlin.zig`、`ObjLoader.zig` | 是（全部全文） | icosphere、域扭曲 Perlin、手动 OBJ | 网格与噪声可直接移植；OBJ 仅三角形 |
| `src/audio.zig`、`src/tracy_allocator.zig` | 音频与剖析适配 | `audio.zig`、`tracy_allocator.zig`、`vendor/tracy.zig` | 是（前两者全文；`tracy.zig` 头部检索） | miniaudio 播放列表；编译期 Tracy 桩 | 零开销剖面开关、分配器包装 |
| `src/shaders/` | 6 组 GLSL | `terrain.fs/.vs`、`postprocess.fs`、`clouds.*`、`entity.fs`、`sun.fs`、`skybox.fs` | 是（主要文件全文；`postprocess.vs` 未读） | 视差/三平面、水面/云、Bloom、大气散射、5 数据视图 | 程序化地表与调试视图；`terrain.fs:131-153` |
| `deps/` | 内嵌第三方与生成绑定 | `gl3v3.zig`、`nanovg/`、`tracy-0.8.2/`、`miniaudio.c/h`、`CL/` | 否（仅入口/生成头检索） | 手写 GL 3.3 core 绑定、NanoVG、Tracy、miniaudio | `gl3v3.zig` 可作 Zig OpenGL 绑定参考；其余按标准库对待 |
| 根目录构建 | 构建与依赖 | `build.zig`、`build.zig.zon`、`zigmod.yml`、`deps.zig`、`README.md` | 是（README/zon/yml 全文；deps.zig 头部） | `b.createModule` 挂载 gl/nanovg/zalgebra/zigimg/mach_glfw；Tracy 选项 | 依赖固定 commit 的可复现构建；旧 zigmod 残留可忽略 |
| `assets/`、`assets-src/` | 贴图/音频/字体/兔子 OBJ/UI 图标 | `big-earth.png`、`rabbit/rabbit.obj`、`ui/*.png` 等 | 否（二进制/素材，仅清单与少数加载路径核对） | 运行时按相对路径读取；`big-earth.png` 做高度图 | UI 图标与美术风格参考；非代码 |

**一次典型运行的启动流程**：`main.main_wrap` 初始化 `GeneralPurposeAllocator`（`main.zig:295-302`）→ GLFW 窗口与 OpenGL 4.0（失败回退 3.3，`main.zig:310-332`）→ `gl.load({}, getProcAddress)` 加载 GL 函数指针（`main.zig:342, 245-248`）→ `Renderer.init` 编译内嵌着色器（`renderer.zig:32-78`）→ `EventLoop.start` 启动 `floorPowerOfTwo(cpuCount)` 个工作线程（`loop.zig:153`）→ `Game.init` → `setState(MainMenuState)`（Debug 跳过 Splash，`main.zig:358-364`）→ 把 `updateLoop` 作为 `Job` 丢到线程池（`main.zig:368-376`）→ 主线程进入渲染循环：`render` → `pollEvents` → `swapBuffers`（`main.zig:381-393`）。

### 1.4 三条端到端调用链

**链 A：点击"抬高地形"工具 → 网格隆起 → 下一帧可见**

1. 主线程渲染循环每帧 `glfw.pollEvents()`（`main.zig:386`）触发 GLFW 回调 `mouseButtonCallback`（`main.zig:250-254`）→ `mousePressed` 用 `inline for` 匹配当前状态并调用 `PlayState.mousePressed`（`main.zig:110-123`；`play.zig:760-782`，只负责 `PlaceLife`、`GameTool.None` 下的选点详情与右键拖拽起点）。
2. 同帧 `render` 末尾 `renderer.startUI()` → `PlayState.renderUI` → `ui.toolButton(vg, game, "raise-terrain", 280, 10, 50, 50, …)`（`main.zig:206-216`；`play.zig:975-977`）在"鼠标悬停且左键刚释放"时返回 true → `self.selectedTool = .RaiseTerrain`（`ui.zig:73-105` 的按下状态机）。
3. 后台更新线程 `updateLoop`（`main.zig:219-239`，睡眠预算 33.3ms）调用 `PlayState.update`（`play.zig:607`）：`selectedTool == .RaiseTerrain` 且 `window.getMouseButton(.left) == .press` → `elevation[selectedPoint] += 0.4`、6 个邻居 `+= 0.2`，上限 `radius + 20`（`play.zig:633-642`）。
4. 同一 `update` 调 `planet.simulate(game.loop, …)`（`play.zig:684-692`），温度/水/植被按新地形重算；`gameTime += 实测 simulate 耗时 × timeScale`（`play.zig:693-696`）。
5. 主线程 `render` → `PlayState.render` → `renderScene`：调用 `planet.render(loop, displayMode, axialTilt)`（`play.zig:552`）→ `Planet.upload` 遍历全部顶点按新 `elevation`（×10 夸张）重算 `transformedPoints` 并 `gl.bufferSubData`（`planet.zig:538-577`，`555`）→ `renderNoUpload` 对 8 个卦限 VAO 逐个 `gl.drawElements`（`planet.zig:609-614`）；`selectedVertexPos` uniform 让选中点泛蓝（`play.zig:528`；`terrain.fs:125-129`）。
6. 数值节奏：30Hz 下按住左键约 12km/s 抬升，约 50 个 tick（≈1.7 秒）即触到 +20km 上限 [推导]。

**链 B：Esc → Save → 落盘**

1. `keyCallback`（`main.zig:164-186` → `play.zig:722-758`）：`escape` 切换 `showEscapeMenu`；`keyCallback` 在 `showEscapeMenu` 为真时提前 return（`play.zig:730`）。
2. 下一帧 `renderUI` 绘制遮罩与面板（`play.zig:925-947`），点击 "Save" 按钮（`ui.button` 在悬停且左键抬起时返回 true，`ui.zig:32-71`）即设 `self.defer_saveGame = true`（`play.zig:941-943`）。
3. 下一轮更新线程的 `update` 末尾检查 `defer_saveGame` 并调用 `saveGame`（`play.zig:713-719`）→ 创建 `saves/abc/metadata.json`（`std.json.stringify`）与 `saves/abc/planet.dat`（6 组 f32 数组小端写入，`play.zig:1073-1137`）。
4. 写盘发生在更新线程，而主线程渲染循环可能同时在 `upload` 读同一批数组；无快照锁 [推断竞争]。仓库内没有任何读档函数，主菜单 "Load Planet" 仅改 alpha（`main_menu.zig:189-193`），存档实际上无法在游戏内恢复。

**链 C：兔子进入妊娠 → 生产 / 死亡 → 渲染同步**

1. `Planet.simulate` 末尾在 `lifeformsLock` 内遍历 `lifeforms.items` 调 `lifeform.aiStep(self, options)`（`planet.zig:1566-1582`；`life.zig:72`）。
2. `aiStep` 的 `.gestation` 分支到期（`options.gameTime > since + 86400`）后 1/6 概率 `shouldDie = true`，并 `Lifeform.init(...)` 后调用 `planet.addLifeform(lifeform)`（`life.zig:188-206`）；`addLifeform` 再次 `self.lifeformsLock.lock()`（`planet.zig:1631-1636`）——若 `std.Thread.Mutex` 非递归则当场自锁 [推断]。
3. 若未死，`aiStep` 末尾 `orderedRemove` 删除自身（`life.zig:219-230`）；下一轮渲染线程 `renderScene` 的 `for (planet.lifeforms.items) |lifeform|`（`play.zig:593-602`）读取该列表并逐只 `drawArrays`——迭代中修改/扩容与渲染读取之间无锁，可能越界或读到半初始化元素 [推断]。

## 2. 核心模拟循环与时间调度

### 2.1 双循环结构

- **更新循环**：`main.zig:219-239` 的 `updateLoop` 本身是线程池上的一个长期任务。它用 `std.time.Timer` 计时，在每次迭代末尾 `std.time.sleep((16666666 * 2) -| elapsed)`（即 33.33ms 的预算，约 30 次/秒）。`dt = dt * 0.9 + fullLoopTime * 0.1`（`main.zig:230`）做指数平滑；注意 `fullLoopTime` 取的是 `timer.read()` 在 sleep **之后**的读数（`main.zig:238`），所以它是包含睡眠的整轮耗时（≈33ms），而不是纯计算耗时。循环体先启动计时器再调 `update`，因此 `elapsed` 是纯计算时间，`sleep` 补齐到 33ms。
- **渲染循环**：主线程 `glfw.swapInterval(1)` 垂直同步，每帧 `render(window)`，并从帧时间计算 `game.fps`（`main.zig:389-391`），供 UI 与 `renderGameTime` 使用。
- 模拟与渲染并发访问同一批 `Planet` 数组，没有统一锁；作者在 `planet.zig:468-470` 明说法线计算与上传之间的数据竞争"即使局部法线分量错乱也几乎看不出"。`PlayState.renderGameTime` 用于在模拟跟不上时平滑太阳角度：每帧 `renderGameTime += timeScale / game.fps`（`play.zig:430-432`），每次 `update` 结束再 `renderGameTime = gameTime` 重新对齐（`play.zig:699`）。

### 2.2 一帧内的模拟阶段顺序（`Planet.simulate`，`planet.zig:1454-1629`）

1. 把 `temperature` 拷入 `newTemperature`（取 `max(0, …)` 防负开尔文，`planet.zig:1461-1463`）。
2. **温度**：OpenCL 路径（`USE_OPENCL and clContext != null`，恒假）或 CPU 分块并行；完成后 `std.mem.swap` 交换 `temperature/newTemperature`（`planet.zig:1466-1491`）。
3. **水**：仅当 `dt < 15000`（秒）时执行；先 `@memcpy` 当前水/水汽到 `new*` 双缓冲，再分块并行跑 `simulateWater`（内部含液态水流动、水汽蒸发/凝结、风）；随后交换 `waterMass/newWaterMass`、`waterVaporMass/newWaterVaporMass`（`planet.zig:1493-1528`）。`numIterations` 固定为 1（`planet.zig:1497`）。
4. **地质**：空壳 `if (dt > 365 * std.time.ns_per_day) {}`（`planet.zig:1531`，且把秒与纳秒单位混比，恒不成立），无板块构造。
5. **陨石**：整段被 `and false` 禁用（`planet.zig:1533`）。
6. **生命**：`options.timeScale < 100000` 时持 `lifeformsLock` 顺序遍历调用 `lifeform.aiStep`；否则 TODO 全局化模拟（`planet.zig:1566-1582`）。
7. **植被**：始终执行（条件写作 `timeScale < 100000 or true`，`planet.zig:1584`），分块并行。

各阶段之间用 `jobs[i].wait()` 同步屏障；每个分块 = `Job(void).create(loop)` + `job.call(fn, .{self, options, start, end})` + 末尾 `jobs[i].wait()`（`planet.zig:1472-1487, 1503-1518, 1587-1602`）。

### 2.3 时间尺度

- `SimulationOptions`（`planet.zig:681-690`，`extern struct`）含 `dt`（真实帧时长）、`solarConstant`、`planetRotationTime`、`gameTime`、`timeScale`（默认 1，注释"大于 40000 可能出很多 bug"）、`solarVector`。所有阶段用 `dt = options.dt * options.timeScale` 作为"本步经过的游戏秒数"。
- `PlayState` 默认 `timeScale = 6 * s_per_hour = 21600`（游戏内 6 小时/现实秒，`play.zig:149`），`planetRotationTime = 86400`（一天），`solarConstant = 1361 W/m²`，`axialTilt = 0`（注释要修，`play.zig:131-135`）。UI 加减速每次 ±3 小时（±10800，`play.zig:1061-1068`；小键盘 +/- 每次 ±10，`play.zig:752-756`），上限 2 亿；空格暂停（`play.zig:748-750`）；暂停时 `update` 跳过 `simulate` 但工具/调试仍生效（`play.zig:679-700`）。
- `gameTime` 的推进不是 `+= dt`，而是 `+= 实测本轮 simulate 耗时(秒) * timeScale`（`play.zig:693-696`），即模拟变慢时游戏时间也自动变慢；作者留 TODO 改用准确计时器。
- 分档近似：`dt < planetRotationTime/4`（=21600 游戏秒）走精确温度路径，否则走"平均太阳系数 `1-|z|`"的粗路径并额外把热容除以 1.75（`planet.zig:752, 828-879`）；`dt < 86400/4`（21600）才做液态水流动（`planet.zig:972`）；`dt ≥ 15000` 完全跳过水体；`timeScale ≥ 100000` 跳过个体生命。设计意图是时间尺度跨地质/生物/文明三个量级，但目前只有前两档的半成品实现。

**调度常量与阈值表**

| 常量 / 规则 | 值 | 位置 |
|---|---|---|
| 更新周期睡眠预算 | `16,666,666 ns × 2` ≈ 33.3ms（约 30 Hz） | `main.zig:237` |
| `dt` 平滑 | `dt*0.9 + fullLoopTime*0.1` | `main.zig:230` |
| 初始 `dt` | 0.016 | `main.zig:222` |
| 工作线程数 | `floorPowerOfTwo(getCpuCount())` | `loop.zig:153` |
| 工作线程空闲睡眠 | 8ms 起，每次空转 +0.1ms，上限 50ms；取到任务减半 | `loop.zig:165-178` |
| `Job.get` 轮询间隔 | 1000 ns | `loop.zig:81-87` |
| 每次 simulate 最大并行分块 | `min(threads.len, 32)`，按点数均分 | `planet.zig:1472-1478` |
| 默认 `timeScale` | 21600 游戏秒/现实秒（6 小时） | `play.zig:149` |
| `timeScale` 上下限 | UI 最小 1、最大 200,000,000 | `play.zig:1062-1067` |
| 行星自转周期 | 86400 s | `play.zig:135` |
| 精确温度路径阈值 | `dt < planetRotationTime/4` | `planet.zig:752` |
| 液态水流动阈值 | `dt < 86400/4` | `planet.zig:972` |
| 水体模拟总开关 | `dt < 15000` | `planet.zig:1495` |
| 个体生命模拟开关 | `timeScale < 100000` | `planet.zig:1566` |
| 法线后台重算频率 | 每 10 次 `upload` 且无在途任务 | `planet.zig:523-527` |
| 应用级目标帧率 | GLFW `swapInterval(1)`（垂直同步） | `main.zig:340` |

### 2.4 任务系统实现（`loop.zig`）

`EventLoop.workerLoop`（`loop.zig:163-181`）循环从 `std.DoublyLinkedList(Task)` 头取任务执行；无任务时按 8ms→50ms 自适应退避睡眠，取到任务则减半。`Job(ResultType)` 用闭包包装器把任意函数与参数装成 C 风格 `fn(?*anyopaque) void`，完成时写结果并置原子 `completed`（`loop.zig:37-78, 117-124`）；`then()` 只支持一个后续通知（重复设置会 `@panic`，`loop.zig:101-107`）；`get()` 轮询 `sleep(1000)`（1µs）；`wait()` = `get()` + `deinit`（`loop.zig:110-115`）。每次 `Job.create` 都堆分配 `Job`，`call()` 再堆分配参数 `WrapperArgsType`（`loop.zig:64-65`），`planet.zig:1471` 的 TODO 已承认应改用 `FixedBufferAllocator`。

**队列与生命周期**：`EventLoop.events` 是普通 `usize`（`loop.zig:139`）——worker 线程循环条件 `while (self.events > 0)` 无原子/锁；`beginEvent/endEvent` 仅在 `main.zig:351-352` 使用，结束时 join 全部线程并 `self.* = undefined` 释放（`loop.zig:183-198`）。任务队列由 `taskStackMutex` 保护，但等待结果与提交之间无优先级/取消/窃取。

**并发隐患（推断）**：`updateLoop` 占用 1 个工作线程；`simulate` 又提交 `parallelness = min(threads.len, 32)` 个分块任务并阻塞等待。由于等待线程本身是 worker，最后一个任务仍会被执行，不会死锁，但最坏情况近似串行一半、调度不均衡；且分块间对 `newTemperature[neighbour]`、`newWaterMass[target]`、`vegetation[neighbour]` 的读-改-写没有同步，存在写-写竞争，结果不可复现（详见第 8、12 章）。

## 3. 世界生成与环境模拟

### 3.1 网格与邻居

- 基础是 12 顶点 20 面的正二十面体（`utils.zig:7-24`），`IcosphereMesh.subdivide` 每细分一次把每条边中点归一化到球面，用 `AutoHashMap(IndexPair, GLuint)` 去重（`utils.zig:37-103`）。细分 `n` 次于 `n+1` 次 → 顶点数 `10·4^n+2`、三角面 `20·4^n`。`PlayState` 半径 5000km，Debug 6 级（40,962 点 / 81,920 面），Release 7 级（163,842 点 / 327,680 面，`play.zig:206-210`）；主菜单甚至 Debug 7 / Release 8（655,362 点，`main_menu.zig:50`）。半径 5000km ≈ 地球 6371km 的 78%，表面积约为地球 62%，7 级时每点均摊约 1917 km²（约 44km 间距）[推导，基于 `planet.zig:399-401` 的 `meanPointArea` 公式]。
- 渲染用网格按 8 个卦限拆成 8 个独立 EBO（按三角形重心符号归类，`utils.zig:137-179`），每个卦限一套 VAO。但 `renderNoUpload` 每帧 8 个 VAO 全画，**没有实际做视锥剔除**（`planet.zig:609-614`）。
- 水/大气层另生成一份不拆卦限的同级网格 `atmosphereMesh`（`planet.zig:242`），实际承担"水面/云层网格"（`clouds.vs` 只读 `aPos` 与 `aWaterElevation`）。
- 邻居表 `verticesNeighbours: [][6]u32`（`planet.zig:177, 204-232`）：遍历三角形索引收集每个顶点的相邻顶点；数组初始化为 `i` 作为空哨兵（`planet.zig:211-217`），重复邻居去重（`appendNeighbor`，`190-202`，满槽 `unreachable`）。12 个原始二十面体顶点只有 5 个邻居，空槽保持自指。方向枚举 `Direction{ForwardLeft, BackwardLeft, Left, ForwardRight, BackwardRight, Right}`（`planet.zig:622-629`）对应这 6 个槽位——即"近似六边形网格 + 5/6 度顶点"的测地布局；`getNeighbours` 返回 `[6]usize`（`planet.zig:656-665`），不跳过自指，依赖调用方用有效数值阈值兜底。

### 3.2 地形生成

`Planet.generate`（`planet.zig:238-405`）：由 64 位 seed 初始化 PRNG（`std.rand.DefaultPrng`），`perlin.setSeed(random.int(u64))` 重排 512 项置换表（`perlin.zig:84-92`）；海平面 `radius + (rand-0.5)*10`，在 ±5km 内随机（`planet.zig:344`）。每个顶点归一化为单位球向量，取 `value = radius + perlin.noise(x*3+5, y*3+5, z*3+5) * min(radius/2, 15)`（`planet.zig:352-356`）——`perlin.noise` 是 3 层域扭曲 fbm（各 4 个八度、增益 0.5，`perlin.zig:45-67`），整体抬高幅度最多 ±15km，对比半径 5000km 非常平缓。初始温度 `(1-|z|)*55 + 273.15 - 25`（纬向余弦型，`planet.zig:362`），但 `PlayState.init` 随后把整颗行星温度强制写成 293.15K（`play.zig:219-221`，注释说初始温差会破坏开局）。水体初始 `waterMass = max(0, seaLevel - value)/kmPerWaterMass`（`planet.zig:357`），即海平面以下全部灌满。
- 另有 `loadFromImage`（`planet.zig:407-436`）：把顶点经纬度做等距圆柱投影查 `assets/big-earth.png` 的 R 通道当高度（`elevation = radius + R*0.1 - 14.5`，`R∈[0,255]` → ±14.5km；`latitude = acos(z)*2` 存疑但用于查表），并按海平面以下填充水、5km 以下陆地置植被 1，用于主菜单的"类地球"展示；`PlayState` 中调用被 `if (false)` 关闭（`play.zig:212-217`）。主菜单每帧旋转网格（绕 Z 轴按毫秒时间，`main_menu.zig:122-123`），并按鼠标位置产生相机视差（`main_menu.zig:79-83, 211-220`）。
- 顶点 GPU 属性布局（`planet.zig:384-395`，全部在 `generate` 里设置）：位置 0 为 `position(3f)+normal(3f)` 交错、步长 `6*sizeof(f32)`；位置 2/3/4 分别是 `temperature`、`waterMass`、`vegetation` 三块连续 `f32` 数组，分别位于 `buf` 偏移 `6N、7N、8N` 个 float——因此上传时可以整块 `bufferSubData`。位置 1 的法线由 CPU 侧 `computeAllNormals` 维护（`planet.zig:463-474`）。

### 3.3 温度模型（`simulateTemperature`，`planet.zig:716-880`）

全部基于每点单值（无垂直大气分层，水汽只算总量），单位：温度 K、高程 km、质量 10⁹kg、面积 m²。逐步：

1. **热容**（`computeHeatCapacity`，`planet.zig:702-714`）：按水量指数混合地表/水比热 `cp = exp(-waterLevel/2e6)*(700-4184)+4184`，且水温 >273.15K 时水比热 4184、否则冰 2093；`pointMass = pointArea * 0.1m * 5513 kg/m³`；`heatCapacity = cp * pointMass`。`exp` 用 `approxExp(x)=1/(1-x)`（`x≤0`）近似省开销（`planet.zig:694-699`）。
2. **邻居热传导**（`planet.zig:773-794`）：仅当 `dT = T_neighbour - T < 0`（热量只从热流向冷）时，`q = -k*dT/meanDistance`（`meanDistance = sqrt(meanPointArea)`），`heatTransfer = q * meanPointArea * dt`，`temperatureGain = heatTransfer / heatCapacity[neighbor]`，加到 `newTemp[neighbor]` 并从本点总增量扣除。`k` 按水量在 0.6089 和 1 之间指数混合再乘 10 倍（作者注明现实导热太低，为游戏放大，`planet.zig:754-757, 768`）。注意这里用**邻居**热容折算（代码注释承认假设邻居材质相同，实际并非如此）。
3. **太阳辐射**（`planet.zig:797-808`）：`solarCoeff = max(0, dot(normVert, solarVector)/|normVert|)`；`heatTransfer = solarConstant * solarCoeff * pointArea * dt`，`ΔT = heatTransfer / heatCapacity`。`solarVector` 由 `gameTime/planetRotationTime` 算出的 `sunPhi` 在 XY 平面旋转，`sunTheta = π/2`（太阳在赤道面，`play.zig:612-614`）。
4. **长波辐射 + 温室**（`planet.zig:811-825`）：`E = σT⁴·0.93`（σ=5.670374e-8，发射率取水 0.96 与石灰岩 0.92 中间）；水汽/CO2 面密度 `h2o = waterVaporMass/pointArea`（kg/m² 量纲混乱，直接代入），`greenhouse = min(0.9E, (h2o*4 + co2*40) * ln(E) * 64000)`（作者自评 "very crude approximation"）；`ΔT_loss = (E - greenhouse)*pointArea*dt/heatCapacity`。
5. 快速路径（`dt ≥ 86400/4`）改用 `solarCoeff = 1-|z|` 并 `heatCapacity/1.75` 的经验修正（`planet.zig:828-879`）。

参数上这是"玩具物理"：传导只取 6 邻居、显式欧拉、无潜热、无大气环流垂直结构、无反照率（TODO 在 `805`）。潜在不稳定：显式传热在 `dt` 大或热容小时可能震荡，作者用 double buffer 与 `max(0,·)` 兜底（`planet.zig:1462`）。

### 3.4 水循环与风（`simulateWater`，`planet.zig:951-1184`）

单位换算：`kmPerWaterMass = 1/(ρ·meanPointArea)/1000 * 1e9`（`planet.zig:476-486`），即每点 10⁹kg 水对应的水深 km；默认半径与 n=7 时 1 个质量单位 ≈ 0.52mm 水深、`meanPointArea` ≈ 1.92×10⁹ m² [推导]。水体模拟只在 `dt < 21600s` 时运行，内部按 `VECTOR_SIZE` 向量块处理（见第 8 章）：

- **沸腾**：`T>373.15K` 时把 `min(mass, 0.1*area*dt)` 转为水汽（`planet.zig:983-988`）。
- **蒸发**：用相对湿度 `RH = partialPressure/equilibriumVaporPressure`，`RH<1` 且 `T>273.15` 时蒸发至饱和：`diff = min(max(equilibriumMass - vaporMass, 0), mass)`（`planet.zig:992-1005`）。
- **液态水流动**（`planet.zig:1007-1019, 1337-1377`）：每个向量块取 `shared = mass * shareFactor`，`shareFactor = min(0.00002*dt/(6*numIterations), 1/7)`（显式稳定性限制，`planet.zig:963`）；向 6 个邻居各尝试 `transmitted = min(shared, shared*(totalHeight - targetTotalHeight)/kmPerWaterMass/2)`，仅当目标总水面更低；同一向量块内互为邻居的传输置零防止水凭空消失（`planet.zig:1362-1368`）；`totalHeight = elevation + mass*kmPerWaterMass`。这是"按水位差分配的显式径流"简化版，没有动量。
- **相对湿度与降水**（`planet.zig:1037-1083`）：水汽按理想气体定律 `P = m·k·T / substanceDivider` 折算（`getPartialPressure`，`1190-1194`，f64 防溢出），`substanceDivider = meanAtmVolume*18.015/1e12/NA`（`1324-1335`）；饱和蒸气压用 Tetens 公式 `0.61078*exp(17.27*T'/(T'+237.3))*1000`，**comptime 预计算**成 0–1000K 每 1K 一张 1000 项查找表再线性插值（`planet.zig:1249-1282`）——想让编译期算 exp 而手写的优化。降水条件：`RH>0.95`、`T<373.15`、水面/地面高度 <15km，凝结量 `diff = min(vaporMass, 0.5*dt*mass/100000)`，入 `newWaterMass` 并累计 `rainfall += diff/dt*86400`（按天归一），`rainfall` 每步按 `1 - dt/86400` 衰减（`planet.zig:1041, 1072-1082`）。
- **风**（`planet.zig:1086-1183`）：每点 `airVelocity` 为球面切平面上的二维速度（km/s），`airPositionError` 记录半拉格朗日平流的误差。气压梯度力代码存在但被 `if (false)` 关闭（`planet.zig:1043-1065`）；实际只有：科里奥利项 `+= spinRate*2*sin(lat)*dt`（`spinRate = 2π/planetRotationTime * radius/500000`，`planet.zig:1092, 1101-1109`）；空气阻力 `F_drag = ½·ρv²·Cd·A/area`（Cd=1.55，面积随高程增大，`planet.zig:1113-1120`）；把水汽按速度方向平流——取"最接近切平面右方向的邻居"作为平流目标，平分 1/4 水汽并更新 `airPositionError`（`planet.zig:1149-1177`）；每步 `velocity *= 1 - viscosity`（20°C 空气黏度，`planet.zig:1092-1093`）。
- 另有一个未使用的 `sendWaterVapor`（`planet.zig:1391-1400`）。

**核心代码摘录（`sendWater`，`planet.zig:1354-1376`，缩略）**：

```zig
const targetTotalHeight = elevation + waterMass * @as(SimdVector, @splat(kmPerWaterMass));
const doTransmit = totalHeight > targetTotalHeight;
const originalTransmitted = @min(shared, shared * (totalHeight - targetTotalHeight)
    / @as(SimdVector, @splat(kmPerWaterMass)) / @as(SimdVector, @splat(@as(f32, 2.0))));
var transmitted = @select(f32, doTransmit, originalTransmitted, zero);
// 同一向量块内互为邻居时不传输，防止水消失
for (@as([VECTOR_SIZE]usize, target), 0..) |target_elem, idx| {
    if (@reduce(.Or, origin == @as(IndexVector, @splat(target_elem)))) transmitted[idx] = 0;
}
// 写回共享的 newWaterMass（跨线程无同步）
inline while (i < VECTOR_SIZE) : (i += 1) self.newWaterMass[target[i]] += transmitted[i];
return transmitted;
```

### 3.5 植被与气体（`simulateVegetation`，`planet.zig:1402-1452`）

- 先用斯特藩—玻尔兹曼 + 维恩位移反推"恒星温度"与植物最适吸收波长 `plantColorWavelength`（默认 530nm，`planet.zig:1411-1418`：`solarTemperature = (solarIrrCoeff/σ)^(1/8)*4`，`maxWavelength = wienConstant/solarTemperature`），写入 shader 的 `vegetationColor`（`play.zig:530`），实现"不同恒星光谱 → 不同植被颜色"的科幻细节。
- 每点：水太深（`waterMass ≥ 1e6`，按 n=7 约 520m 水深 [推导]）时衰减 `0.0001·dt`；若邻居植被比自己低则 `+= 0.000001*dt*newVegetation` 缓慢扩散（`planet.zig:1432-1436`）；光合作用按 `gasMass = newVegetation*dt*0.1/pointArea` 从全局 `averageCarbonDioxideMass` 扣 CO2 加等量 O2（仅在 CO2 足够且有阳光时），`newVegetation -= (1 - enoughCO2)*dt*0.00001`；过热（>353.15K）再衰减 `0.00001*dt`；最终 clamp 到 [0,1]（`planet.zig:1440-1450`）。没有物种、降水/湿度对植被的影响、也没有新植被从 0 自发萌发（除工具/地球贴图直接置 1）。`vegetation` 同时是渲染的绿色混合因子（`terrain.fs:88-98`）。

### 3.6 大气成分

初始大气按地球质量 `5.15e18 kg`（代码中 `ATMOSPHERE_MASS = 5.15 * 10^(18-9)`，即 5.15e9 个 10⁹kg 单位，`planet.zig:332`）乘体积分数 78.084% N2、20.946% O2、0.6% CO2 平摊到每点 `average*Mass`（`planet.zig:329-335`），之后**只有 CO2/O2 作为全局标量**随植被变化，N2 恒定；各点仅额外存水汽质量。总气压由理想气体定律合成（`getAirPressure`，`planet.zig:1231-1233`；`getAirMass` 加 1 避免除零，`planet.zig:1226-1229`）。n=7 时每点 N2 约 12.8 t/m² 量级，与地球大气柱 10.3 t/m² 同量级 [推导]。

### 3.7 关键环境常量参数表

| 参数 | 值 | 语义 / 锚点 |
|---|---|---|
| 行星半径 | 5000 km | `play.zig:206`；主菜单 5000，`main_menu.zig:50` |
| 高程夸张 | ×10 | `HEIGHT_EXAGGERATION_FACTOR`，`planet.zig:438, 542` |
| 地形噪声幅度 | `radius + noise(3p+5)*min(radius/2, 15)` km；海平面 ±5km | `planet.zig:344, 354` |
| 大气总质量 | 5.15×10¹⁸ kg（N₂ 78.084%、O₂ 20.946%、CO₂ 0.6%） | `planet.zig:329-335` |
| 水的密度 | 1000 kg/m³ | `planet.zig:477` |
| 地壳比热 / 水 / 冰 | 700 / 4184 / 2093 J·kg⁻¹·K⁻¹ | `planet.zig:704-706` |
| 每点质量 | `area × 0.1 m × 5513 kg/m³` | `planet.zig:710-712` |
| 导热系数（×10 放大） | 地面 1.0、水 0.6089 W·m⁻¹·K⁻¹ → ×10 | `planet.zig:755-757` |
| 太阳常数 | 1361 W/m²（UI 可 ±100，上限 5000） | `play.zig:133, 892-897` |
| 发射率 / σ | 0.93 / 5.670374×10⁻⁸ | `planet.zig:812-815` |
| 温室经验式 | `min(0.9E, (h2o*4 + co2*40)*ln(E)*64000)` | `planet.zig:821` |
| 蒸发效率系数 | 0.1 × area × dt（沸腾转汽上限） | `planet.zig:967, 983-984` |
| 径流份额 | `min(0.00002*dt/(6*iter), 1/7)` | `planet.zig:963` |
| 冷凝速率 | `min(mass, 0.5*dt*mass/100000)`，RH>0.95 且 T<373.15K | `planet.zig:1072-1076` |
| 降水衰减 | `rainfall *= 1 - dt/86400` | `planet.zig:1041` |
| 风阻系数 / 黏度 | Cd=1.55；`2.791e-7 * (293.15)^0.7355 ≈ 1.81e-5 Pa·s` | `planet.zig:1092, 1114` |
| 自转/科氏尺度 | `spinRate = 2π/T * radius/500000` | `planet.zig:1094` |
| 单点最大风速位移 | `meanDistanceKm`（每步最多跨一个网格间距） | `planet.zig:1123-1125` |
| 植被衰减/扩散 | 深水 −1e-4·dt；扩散 +1e-6·dt·veg；过热 −1e-5·dt | `planet.zig:1430-1447` |
| CO₂→O₂ 光合 | `gasMass = veg*dt*0.1/area` | `planet.zig:1440-1444` |

## 4. 实体、AI 与任务系统

### 4.1 表示与字段

`Lifeform` 是 AoS 结构体存在 `std.ArrayListUnmanaged(Lifeform)` 中，分配自 `Planet.simulationArena`（`planet.zig:168-170, 1631-1636`）。没有 ID 池、句柄、组件或空间索引；唯一物种 Rabbit，网格为 `assets/rabbit/rabbit.obj`（`life.zig:52-66`）。

| 字段 | 类型 / 初值 | 语义 / 锚点 |
|---|---|---|
| `position` / `velocity` | `Vec3` 世界坐标 / 零向量 | 球面外的欧氏位置与速度；`life.zig:17-18` |
| `kind` | `enum { Rabbit }` | 物种枚举，仅兔子；`life.zig:19, 35` |
| `state` | `union(enum){ wander, go_to_point: Vec3, gestation: {since: f64} }` | 有限状态机；`life.zig:20, 37-50` |
| `timeBorn` | `f64` | 出生时的 `gameTime`（游戏秒）；`life.zig:22` |
| `prng` | `std.rand.DefaultPrng` | 每只独立 PRNG，按毫秒时间戳播种（同毫秒个体同种子）；`life.zig:23, 59` |
| `sexualCriteria` | `f32 = 0.1` | 求偶门槛，随被拒 +0.05、自然衰减到下限 0.3、生育后置 25；`life.zig:28, 89-93, 153, 197` |
| `reproductionCooldown` | `f32 = 0` | 交配冷却（秒），触发后 3600；`life.zig:29, 156` |
| `genome` | `Genome{ gender: Gender = .Male }` | 仅占位，未被任何逻辑读取；`life.zig:10-14, 30` |
| `satiety` | `f32 = 100` | 饱食度，每秒 −0.001；<10 饿死；`life.zig:33, 78, 85` |

**布局评价**：`Lifeform` 内含 `DefaultPrng`（Xoshiro256++ 状态约 32B）与 union，AoS 下逐只遍历会拉入大量与热循环无关的字节；与行星的 SoA 设计形成割裂。`.gestation` 中 `since` 用 `f64` 游戏秒，`GESTATION_DURATION = 86400`、`SEXUAL_MATURITY_AGE = 43200`（`life.zig:69-70`）。

### 4.2 AI 规则（`Lifeform.aiStep`，`life.zig:72-231`）

纯有限状态机 + 硬阈值，无需求/目标/计划/行为树/效用函数/GOAP：

- 每步先 `getNearestPointTo(position)`（**O(N) 线性扫全网格**，`planet.zig:667-679`，注释 TODO "add a BSP"）；`satiety -= dt*0.001`、`reproductionCooldown -= dt`，其中 `dt = options.dt * options.timeScale`（`life.zig:73-78`）。
- `wander`：饿（`satiety < 80`）时若所在点 `vegetation > 0.2` 就吃，`eaten = min(veg, (100-satiety)/100)`，`vegetation -= eaten`、`satiety += eaten*100`（`life.zig:97-104`）；否则仅打日志 `"OH NO! THERE'S NO FOOD"`（TODO 找食物，`105-108`）。太热（`T > 303.15K`）去邻居中最冷且非水点，太冷（`T < 278.15K`）去最热非水点，带 `random*1` 抖动（`109-132`）。适中时遍历整张 `lifeforms` 找 100 距离内成熟异性，`sexualAttractivity = 0.4 + rand*0.1 >= other.sexualCriteria` 后 1/100 概率使对方怀孕（`other.state = .gestation`），失败则对方 `sexualCriteria += 0.05`，自身冷却 3600s；若在 400 内且对方标准 <0.45 则前往该对象；都没找到就在 6 个邻居里随机挑非水点走（`134-177`）。
- `go_to_point`：以 `direction.norm().scale(0.02)` 给速度（注释 "3km/frame"），距离平方 `<1000` 时切回 `wander`（`life.zig:180-187`）。
- `gestation`：满 1 游戏日生产 1 只幼体，1/6 概率母体死亡；`addLifeform` 后**立即 return**，因为 ArrayList 扩容会让 `self` 指针失效（`life.zig:188-206`）。
- 运动积分：位置被拉回球面（`|pos| < |point|` 时归位并清速度），否则加重力 `-pos.norm()*0.015`，`position += velocity*dt`（`life.zig:209-217`）。
- 死亡：线性查找自身索引后 `orderedRemove`（O(L) 移动，注释解释为避免遍历中 swapRemove，`life.zig:219-230`）。

**AI 阈值与常量表**

| 条件 | 阈值 / 值 | 行为 / 锚点 |
|---|---|---|
| 进食触发 | `satiety < 80` 且 `vegetation > 0.2` | 吃植被；`life.zig:97-104` |
| 饥饿死亡 | `satiety < 10` | `shouldDie`；`life.zig:85, 87` |
| 中暑死亡 | `T > 273.15 + 60`（333.15K） | `isFrying`；`life.zig:84` |
| 深水死亡 | `waterMass > 1` 且 `T > 273.15` | `isInDeepWater`；`life.zig:83`（≈0.5mm 水深，见下） |
| 寿终 | `age > 10 * 86400` 游戏秒 | `isTooOld`；`life.zig:86` |
| 避热 / 避冷 | `T > 303.15K` 找最冷邻点；`T < 278.15K` 找最热邻点 | `life.zig:109-132` |
| 性成熟 | `age >= 43200` | `SEXUAL_MATURITY_AGE`；`life.zig:70, 139` |
| 交配距离 | `<100` 直接尝试；`<400` 主动接近（`criteria < 0.45`） | `life.zig:139, 157` |
| 受孕概率 | 1/100；失败拒者 `criteria += 0.05` | `life.zig:143-154` |
| 产后冷却 | 3600 游戏秒 | `life.zig:156` |
| 妊娠期 | 86400 游戏秒；难产 1/6 | `life.zig:69, 189-195` |
| 移动速度 / 到达判定 | 0.02×方向单位向量；距离² < 1000 | `life.zig:182-185` |
| 重力 / 饱食衰减 | 每步 −0.015·poŝ；每秒 −0.001 | `life.zig:78, 214` |
| 标准衰减 | 每秒 −1e-6×timeScale，下限 0.3 | `life.zig:89-93` |

**单位事故（推导）**：`waterMass > 1` 表达"深水"，但 1 单位 = 10⁹kg；在 n=7、半径 5000km 下平摊到 1917km² 仅 ≈0.52mm 水深。因此 `isInDeepWater` 实际含义接近"只要有一点液态水就淹死"，与 `simulateVegetation` 的"深水"阈值 `1e6`（≈520m）相差 6 个数量级（`planet.zig:1430`）。这是单位直觉缺失导致的行为偏差实锤。

## 5. 宏观系统

- 现有"宏观"只有**全局大气标量**（N2/O2/CO2 每点均值，`average*Mass`）与由太阳常数推导的**行星尺度植被颜色**；CO2/O2 与植被的光合耦合是最小的宏观-微观闭环（`planet.zig:1440-1444`）。
- **完全没有**：国家、文明、文化、宗教、经济、贸易、人口、政治、战斗、科技、情绪、健康系统；没有"可解锁神迹能力"的实现（仅有 7 个编辑器式工具与太阳能常数滑条）。HUD 只显示平均温度（每帧随机采样 1000 点做 0.9/0.1 平滑）、UPS、`Year = gameTime/86400/365`（`play.zig:854-880`）。
- "宏观更新频率"与微观同步（每 tick），没有分层 LOD；`timeScale ≥ 100000` 时生命被直接跳过（TODO 用全局化模型）、`dt ≥ 15000` 时水体被跳过（TODO 用全球水位），代码里预留了但没实现抽象层（`planet.zig:1525-1527, 1580-1582`）。

### 5.2 神迹工具表（`GameTool`，`play.zig:87-99`；处理逻辑 `play.zig:616-653, 760-771`）

| 工具 | 触发方式 | 效果 / 上限 | 锚点 |
|---|---|---|---|
| `None` | 左键按下 | 打开"点详情"面板并锁存 `clickedPoint` | `play.zig:773-776` |
| `EmitWater` | 左键按住 | 选中点水 +`0.00005*timeScale/kmPerWaterMass` 深（默认 timeScale 下 ≈1.08km/次更新，上限 25km 深）；约 23 tick 填满，可能并非作者本意 [推导] | `play.zig:616-621` |
| `DrainWater` | 左键按住 | 选中点及 6 邻居 `waterMass = 0` | `play.zig:626-631` |
| `PlaceVegetation` | 左键按住 | 选中点 `vegetation = 1` | `play.zig:622-624` |
| `PlaceLife` | 左键单击（仅 `mousePressed`） | 在 `transformedPoints[selectedPoint]` 生成一只 Rabbit；UI 按钮复用 `place-vegetation` 名称键与贴图 | `play.zig:981-983, 763-771` |
| `RaiseTerrain` | 左键按住 | 选中点 `elevation += 0.4`、邻居 `+= 0.2`，上限 `radius + 20` | `play.zig:633-642` |
| `LowerTerrain` | 左键按住 | 选中点 `elevation -= 0.4`、邻居 `-= 0.2`，下限 `radius - 20` | `play.zig:644-653` |

另有面板/调试开关：`Clear all water`（`waterMass`、`waterVaporMass` 清零）、`Deluge`（`waterVaporMass` 全量 5,000,000）、调试键 F3 的 `Spawn rabbits`（随机 10 只）与 `Reload shaders`（`play.zig:655-677, 986-990`）。

### 5.3 数据视图（`Planet.DisplayMode`，`planet.zig:182-188`；F5 循环切换 `play.zig:734-737`）

| 枚举值 | 上传到顶点属性的数据 | 着色器映射 | 锚点 |
|---|---|---|---|
| `Normal=0` | `temperature` → location2；`waterMass` → location3；`vegetation` → location4 | 岩石/植被混色、水深透明与冰盖、镜面高光、选中高亮 | `planet.zig:568-577`；`terrain.fs:76-129` |
| `Temperature=1` | `temperature` → location2 | `hsv2rgb` 蓝→红，默认映射 −50..50°C | `terrain.fs:131-136` |
| `WaterVapor=2` | `waterVaporMass` → location2 | 黑→黄，`interpData*kmPerWaterMass/0.001` | `terrain.fs:137-142` |
| `WindMagnitude=3` | `airVelocity.x` → location2、`airVelocity.y` → location3 | RG 编码两个分量（0..200 km/h） | `planet.zig:558-567`；`terrain.fs:143-148` |
| `Rainfall=4` | `rainfall` → location2 | 青→蓝 HSV，`/0.03` | `terrain.fs:149-153` |

## 6. 关键数据模型与数据结构

### 6.1 `Planet`（`planet.zig:96-180`）——SoA + Arena + 双缓冲

| 字段 | 类型 / 单位 | 内存布局与语义 |
|---|---|---|
| `mesh`, `atmosphereMesh` | `IcosphereMesh` | 地形网格（8 卦限 VAO）与水面/云网格；`mesh.vertices/indices` 保留 CPU 侧副本 |
| `vertices` | `[]Vec3`（12B/点） | 单位球面顶点方向（不随地形变形） |
| `transformedPoints` | `[]Vec3`（12B/点） | 按高程 ×10 夸张并旋转后的世界坐标，供拾取、上传与 `computeNormal` 定位 |
| `normals` | `[]Vec3`（12B/点） | 每 10 次上传后台重算的法线 |
| `verticesNeighbours` | `[][6]u32`（24B/点） | 测地邻接表，空槽自指 |
| `elevation` | `[]f32` km（对齐） | 基准地形高程（不含水） |
| `waterMass` / `newWaterMass` | `[]f32` 10⁹kg（对齐） | 液态水质量 / 双缓冲 |
| `waterVaporMass` / `newWaterVaporMass` | `[]f32` 10⁹kg（对齐） | 对流层水汽 / 双缓冲 |
| `temperature` / `newTemperature` | `[]f32` K（对齐） | 地表温度 / 双缓冲 |
| `heatCapacityCache` | `[]f32` J/K（普通分配） | 每步预计算热容 |
| `airVelocity` | `[]Vec2` km/s（8B/点） | 球面切向二维风 |
| `airPositionError` | `[]Vec2` km | 风平流半拉格朗日位置误差补偿 |
| `rainfall` | `[]f32` 任意 | 近期降水强度（可衰减显示量） |
| `vegetation` | `[]f32` [0,1]（对齐） | 植被覆盖度，同时驱动渲染 |
| `averageNitrogenMass` 等 | `f64` 10⁹kg/点 | 全局大气成分均值（字段 f64，赋值时从 f32 转回，`planet.zig:131-137, 333-335`） |
| `lifeforms` + `lifeformsLock` | `ArrayListUnmanaged(Lifeform)` | 实体列表（AoS、arena） |
| `simulationArena` | `ArenaAllocator` | 承载上述全部模拟切片与实体，`deinit` 一次性释放（`planet.zig:1638-1653`） |
| `bufData` | `[]f32` 9N+1 | GPU 暂存：pos3+normal3+temp+water+veg |
| `clContext` | `?CLContext` | OpenCL 设备/缓冲（`USE_OPENCL=false`，实际总为 null） |
| `uploadNo`, `normalComputeJob`, `plantColorWavelength`, `nextMeteorite`, `seed`, `radius`, `numSubdivisions` | — | 运行状态 |

分配细节（`planet.zig:258-276`）：温度、水、水汽、新水/新汽、植被、高程用 `alignedAlloc(f32, VECTOR_ALIGN, numPoints)`（`VECTOR_ALIGN = @alignOf(SimdVector)`），其余普通 `alloc`——为 `@Vector` 对齐读写做准备。注意 `airVelocity` 与 `airPositionError` 未对齐分配，也没有向量化。

**每点内存估算（n=7，163,842 点，[推导]）**：模拟 f32 数组 10 个（elevation、water、newWater、vapor、newVapor、rainfall、temperature、newTemp、vegetation、heatCapacity）≈40B；Vec3×3（vertices、transformedPoints、normals）≈36B；neighbours 24B；airVelocity/airPositionError ≈16B；上传 `bufData` 保留 9 f32/点 ≈36B → 约 152B/点 ≈ 24.9MB，另有 mesh CPU 副本（顶点 12B + 索引 12B/顶点 ≈4MB）。全部来自 arena，无碎片、无逐帧分配。

### 6.2 `SimulationOptions`（`planet.zig:681-690`）

| 字段（按内存顺序） | 类型 | 语义 |
|---|---|---|
| `dt` | `f32` | 真实帧间隔（秒） |
| `solarConstant` | `f32` | 太阳常数 W/m² |
| `planetRotationTime` | `f32` | 自转周期（游戏秒） |
| `gameTime` | `f64` | 游戏累计时间（秒） |
| `timeScale` | `f32 = 1` | 游戏秒/现实秒 |
| `solarVector` | `Vec3`（12B） | 指向太阳的单位向量（由 `sunPhi` 决定） |

声明为 `extern struct` 以匹配 `src/simulation/simulation.cl:7-15` 的 C 结构体供 OpenCL 传参；但 OpenCL 侧字段是 `solarConstant, conductivity, gameTime_bits, timeScale, solarVector`，与 Zig 侧并不一致（`conductivity` 在 Zig 侧不存在），印证内核已过期。

### 6.3 `IcosphereMesh`（`utils.zig:28-35`）与顶点属性布局

| 成员 | 类型 | 说明 |
|---|---|---|
| `vao` | `[8]gl.GLuint` | 8 卦限各一（octants=true），或仅 `vao[0]` |
| `vbo` | `gl.GLuint` | 所有顶点属性交错/顺序放在同一 VBO |
| `num_points` | `usize` | `vertices.len / 3` |
| `num_elements` | `[8]c_int` | 每卦限索引数 |
| `vertices` | `[]const f32` | CPU 侧 xyz 交错（地形另拷贝为 `[]Vec3`） |
| `indices` | `[]const gl.GLuint` | CPU 侧三角形索引，同时是 `computeNeighbours` 的输入 |

`Planet.generate` 对 `mesh.vao` 的每个 VAO 设置同一套属性（`planet.zig:384-395`）：

| location | 分量数 | 类型 | 步长 / 偏移 | 来源 |
|---|---|---|---|---|
| 0 | 3 | FLOAT | 6×f32 / 0 | `bufData` 位置 |
| 1 | 3 | FLOAT | 6×f32 / 3×f32 | `bufData` 法线 |
| 2 | 1 | FLOAT | f32 / `6N×4B` | `temperature` 等（视图可换） |
| 3 | 1 | FLOAT | f32 / `7N×4B` | `waterMass`（风视图时 `velocity.y`） |
| 4 | 1 | FLOAT | f32 / `8N×4B` | `vegetation` |

### 6.4 `UiComponentState`（`ui.zig:10-30`）与 `Game`（`main.zig:29-50`）

`UiComponentState` 是按名称键控的 `std.StringHashMap` 值（`main.zig:38, 60`），union 四态：`Button{color, pressed}`、`ToolButton{color, pressed, underlineWidth}`、`Label{color}`、`Window{x, y, moving, moveRelX, moveRelY}`；状态切换时 `clearRetainingCapacity()` 保留哈希表容量（`main.zig:70`）。这是不引入 Dear ImGui 的轻量方案，但每次控件调用都查一次字符串键并回写（`ui.zig:43-44`），每帧数百次哈希分配/查找。

## 7. 架构范式与解耦机制

- **范式**：极简 OOP/过程式混合 + 编译期反射调度，**不是 ECS/Actor**。`Planet` 是巨型 struct，`PlayState` 也是；状态切换靠 `Game.setState(comptime NewState)` 用 `inline for (std.meta.fields(GameState))` 在编译期按类型匹配 union 字段（`main.zig:64-80`）：

```zig
pub fn setState(self: *Game, comptime NewState: type) void {
    const new_state = NewState.init(self);          // 先构造新状态
    if (self.state_init) self.deinitState();        // 再销毁旧状态
    self.imgui_state.clearRetainingCapacity();
    inline for (std.meta.fields(GameState)) |field| {
        if (field.type == NewState) {
            self.state = @unionInit(GameState, field.name, new_state);
            self.state_init = true;
            return;
        }
    }
    @compileError(@typeName(NewState) ++ " is not in the GameState union");
}
```

  由于先 `NewState.init` 再 `deinitState`，切换期间两份行星/资源同时驻留（主菜单 Release n=8 与 `PlayState` n=7 同时存在，峰值内存约翻倍 [归纳]）。
- **事件分发**：鼠标/键盘/滚动回调同样用 `inline for` + `@hasDecl` 做鸭子类型编译期分发（`main.zig:110-186`），每个状态只要声明同名方法即可接收事件，省掉虚表/接口样板；`render` 里 `renderUI` 也同理（`main.zig:208-216`）。代价是每个状态类型都进入编译期分支，且 `@hasDecl` 检查在编译期展开。
- **状态切换安全**：`deinitJob` 字段注释解释了 `setState → deinit → 栈失效` 的自噬问题（`main.zig:40-48, 98-105`）：从状态内部切状态时，不能在旧状态的调用栈里立刻 `deinit` 掉自己，于是把销毁推迟到 `Game.deinit`。
- **数据驱动/配置**：几乎为零。所有物理常数（σ、发射率、热容、蒸发系数、兔子寿命等）硬编码在 Zig 中；没有 JSON 规则表、脚本、Mod 加载或插件钩子。`assets/` 仅图片/音频/OBJ/字体/着色器（并给 `vex/` 提供额外 `.pdf` 等素材）；唯一"数据文件"是 `assets/big-earth.png`。UI 路径全部为字面量（"assets/..."）。
- **解耦程度**：模拟与状态层耦合（`PlayState` 直接改 `planet.elevation[i]` 等）；模拟与渲染层耦合（`Planet` 拥有 GL 资源与 `upload()`，`generate()` 内含 `gl.vertexAttribPointer`，`deinit` 释放 VAO 而 `utils.IcosphereMesh.deinit` 只释放 CPU 内存——`utils.zig:197-200` 的 `deinit` 未删 GL 对象，GPU 资源泄漏 [推断]）；UI 用即时模式 + 外部状态表弱解耦。若移植到自己的引擎，需要把"网格/物理切片"与"GPU 缓冲/绘制"拆开。
- **平台/编译期配置**：`build.zig` 可选 Tracy（Debug 默认开，`build.zig:39, 50`）、`builtin.mode == .Debug` 控制细分级别/跳过开场/主菜单地球贴图；`USE_OPENCL` 编译期开关；`src/vendor/tracy.zig:5-33` 用 `build_options.tracy_enabled` 在编译期决定全功能或空桩（`usingnamespace if (enabled) tracy_full else tracy_stub`），所有 `tracy.ZoneN` 调用在 Release 无 Tracy 时被内联成空操作——这是可迁移的零开销剖析模式。`@embedFile` 内嵌所有着色器（`renderer.zig:343-349`），同时 F3 支持热重载磁盘着色器（`renderer.zig:80-96`）。

## 8. 性能优化、并发与 GPU

**Zig 高性能手法（真实且值得学）**

1. **显式分配器分层**：主程序 `GeneralPurposeAllocator`（`main.zig:295-302`），行星全部模拟数据用 `ArenaAllocator` 一次性分配/释放；加载器/临时解析各自用 arena 或短命 list。另提供 `TracyAllocator` 包装（`tracy_allocator.zig:5-50`，main 中默认注释掉，`main.zig:298-301`）。
2. **SoA + 对齐切片 + `@Vector`**：`VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4`（`planet.zig:25-31`），对齐分配，水模拟主循环以 `VECTOR_SIZE` 步进，用 `@splat`、`@select`、`@reduce`、`std.simd.iota` 写无分支向量代码（`planet.zig:970-1020`），并用 `loadSimdVector/saveSimdVector` 做指针重解释读写（`planet.zig:943-949`）。`getNeighbourSimd` 用 `comptime var` + `inline while` 展开标量收集邻居索引（`planet.zig:643-654`）；`getPartialPressures` 因 `@floatCast` 不支持向量，手工 `inline while` 逐 lane 转 f64（`planet.zig:1196-1223`，注释留 TODO 测试是否得不偿失）。
3. **comptime 计算**：Tetens 蒸气压查找表在编译期用 `blk` 生成 1000 项数组（`planet.zig:1249-1266`，`@setEvalBranchQuota`）；`@embedFile` 着色器；`comptime name` 拼着色器路径（`renderer.zig:339-358`）；`inline for` 做类型分发。
4. **快速数学**：`@setFloatMode(.optimized)` 与 `@setRuntimeSafety(false)` 标注热循环（`planet.zig:441, 498-499, 509-510, 717-718`）；`approxExp` 替代 `exp`；线性插值查表替代 `exp`。
5. **双缓冲 + 指针交换**：`temperature/newTemperature`、`waterMass/newWaterMass` 每步 `std.mem.swap`（O(1)），避免整数组拷贝（虽然水汽/水仍先 memcpy 一次，`planet.zig:1499-1500`）。
6. **自研线程池 + 分块并行**：`simulateTemperature/Water/Vegetation` 按点数均分最多 32 块提交任务（`planet.zig:1472-1487, 1503-1518, 1587-1602`）；线程数取 `floorPowerOfTwo(cpuCount)`（`loop.zig:153`）；空闲退避睡眠 8→50ms（`loop.zig:165-178`）。
7. **增量/降频**：法线只在每 10 次 `upload` 且上一任务完成时后台重算（`planet.zig:517-527`）；CPU 侧 transformedPoints 每帧全量重算（TODO 只更新脏块，`planet.zig:534-536`）；每帧整块 VBO `bufferSubData` 重传，作者自注缓存局部性差。
8. **手写 OpenGL 绑定与 Tracy 帧/区域标注**：`deps/gl3v3.zig` 不依赖外部加载库（生成器命令见 `deps/gl3v3.zig:15-22`）；`tracy.ZoneN` 遍布生成/模拟/上传/渲染阶段（Tracy 实现 `src/vendor/tracy.zig`，Debug 默认连线，`build.zig:4-37`），可做真实瓶颈定位。

**每帧主要开销估算（n=7，[推导]）**

| 项目 | 每帧量 | 复杂度来源 |
|---|---|---|
| 地形 VBO 上传 | `6×N×4B`(3.93MB) + 3×`N×4B`(1.97MB) ≈ 5.9MB | `planet.zig:538-577`，每帧全量 |
| 水面网格上传 | `4×N×4B` ≈ 2.62MB（`bufferData` 整块重传） | `planet.zig:580-601, 600` |
| `bufferSubData` 调用 | 5 次地形 + 1 次水面 | `planet.zig:555-577, 600` |
| 任务堆分配 | 最多 3×min(核数,32) 个 `Job` + 同数 wrapper（约百次/帧） | `planet.zig:1472-1518, 1587-1602`；`loop.zig:25-29, 64-65` |
| 绘制调用 | 地形 8（卦限，未剔除）+ 水面 1 + 天空盒 1 + 太阳 1 + 每兔 1 + 后处理 6 | `planet.zig:609-620`；`play.zig:492, 509, 593-602, 336-427` |
| 牛/实体 | O(L·N) 最近点 + O(L²) 交配扫描 + O(L) 删除 | `life.zig:73, 135-163, 220-229` |
| 鼠标移动拾取 | O(N)（每次鼠标事件） | `play.zig:826-835` |
| 相机近点裁剪 | O(N)（每帧） | `play.zig:268, 291` |
| 渲染线程/更新线程共享数组 | 无锁读写 | `planet.zig:468-470, 538-577` 与 `play.zig:593-602` |

**渲染侧 GPU**：OpenGL 4.0 core（回退 3.3），全部在顶点/片元着色器。地形 shader 用噪声立方体贴图 + 抛物线视差 + 三平面（triplanar）法线混合（`terrain.fs:28-62`）弥补无高分辨率纹理；水面另用独立 icosphere 网格按水深位移并走 `cloudsProgram`（半透明 + 法线滚动，`clouds.vs:1-18`、`clouds.fs:1-39`、`planet.zig:580-601`）；后处理 2 个 RGB16F 目标做高光提取 + 4 次乒乓高斯模糊 Bloom（`play.zig:336-392`, `renderer.zig:434-483`）；再叠加顶点/片元内的大气散射（10 点光线步进 opticalDepth/inscattering，Rayleigh 近似，`postprocess.fs:64-104`），并做曝光色调映射（`postprocess.fs:239-241`）；太阳用远处 icosphere 网格、片元固定输出 `(10,9,8)`（`play.zig:497-510`；`sun.fs:9-11`）；天空盒为立方体贴图（`skybox.fs:1-10`）。
**OpenCL 路线**：`simulateTemperature_OpenCL` + `simulation.cl` 已写好但 `USE_OPENCL = false`（`planet.zig:12`），且 Windows 上显式跳过（`planet.zig:308-317`），内核代码已过时（`const int temp = temperature[idx]` 把浮点数赋给 int、`waterLevel = 0`、无温室项，`simulation.cl:35-38, 75-84`）。

**并发正确性短板（推断，详见第 12 章）**：双缓冲只解耦"读旧写新"，未避免多个分块写同一个 `newTemperature[neighbour]` / `newWaterMass[target]` / `newWaterVaporMass[rightmostNeighbour]` / `vegetation[neighbour]` 的写-写竞争；温度传导读 `temperature` 写 `newTemperature[邻居]`，跨块邻居会相互覆盖。因为没有任何原子或分区着色，结果会随线程调度波动，且与"确定性沙盒"的期望相悖。另 `EventLoop.events` 非原子（`loop.zig:139`）、`Job.get` 以 1µs 自旋轮询、`Game.state` 在 main 线程 `setState` 时后台 `updateLoop` 正读取同一 union（`main.zig:227-232` 与 `main.zig:64-80`），状态切换存在窗口期竞争 [推断]。

## 9. 存档、序列化、数据驱动与 Mod

- **保存**（`play.zig:1073-1137`）：路径写死 `saves/abc/`；`metadata.json`（`format_version: u32 = 0`、`game_time`、`axial_tilt`、`solar_constant`、`planet_rotation_time`、`time_scale`、`radius`、`subdivisions`、`seed`）用 `std.json.stringify`（带缩进）；`planet.dat` 依次小端写 `elevation`、`temperature`、`vegetation`、`waterMass`、`waterVaporMass`、`airVelocity`(xy) 的 f32 位模式；注释说明顶点/索引可由 icosphere+seed 重建，**生命体未保存**（TODO `1134`），`rainfall`、`airPositionError`、`new*` 也未保存。保存由 Esc 菜单按钮置 `defer_saveGame` 后在 `update` 末尾执行（`play.zig:713-719, 941-943`）。

**`metadata.json` 字段表**（`play.zig:1078-1099`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `format_version` | `u32 = 0` | 预留版本号，无迁移逻辑 |
| `game_time` | `f64` | 游戏累计秒 |
| `axial_tilt` | `f32` | 转轴倾角（默认 0） |
| `solar_constant` | `f32` | W/m² |
| `planet_rotation_time` | `f32` | 自转周期 |
| `time_scale` | `f32` | 时间倍率 |
| `radius` | `f32` | 行星半径 km |
| `subdivisions` | `u64` | 用于重建 icosphere |
| `seed` | `u64` | 用于重建噪声/地形 |

**`planet.dat` 布局表**（按顺序，每元素小端 f32 位模式）

| 段 | 元素 | 字节数（N=163842） |
|---|---|---|
| 1 | `elevation[N]` | 655,368 |
| 2 | `temperature[N]` | 655,368 |
| 3 | `vegetation[N]` | 655,368 |
| 4 | `waterMass[N]` | 655,368 |
| 5 | `waterVaporMass[N]` | 655,368 |
| 6 | `airVelocity[N].x, .y` | 1,310,736 |
| 合计 | 6 段 | ≈4.59MB [推导] |

- **读取**：无 `loadGame`，主菜单 "Load Planet" 是空回调（`main_menu.zig:189-193`），"Settings" 也是装饰（`195-199`）。存档在游戏内不可恢复；`format_version` 预留但无分支。
- **确定性/回放**：均无；RNG 播种混入毫秒时间戳（`life.zig:59`、`play.zig:182, 667`），且并行写竞争使同 seed 也无法复现。
- **Mod/数据驱动**：无。物理参数、UI 文案、工具清单、资源路径全部硬编码；仅纹理/模型/音乐/字体可替换文件，且 `assets/` 缺失时 `TextureCache.getExt` 直接 `@panic("TODO: placeholder texture")`（`renderer.zig:271-277`）。

## 10. 表现层与交互/网络

**每帧渲染管线（pass 顺序，`play.zig:242-433` + `main.zig:188-217`）**

| # | Pass | 绑定目标 / 动作 | 着色器 | 锚点 |
|---|---|---|---|---|
| 1 | 相机拖动/缩放插值 | `targetCameraPos` 0.9/0.1 平滑，滚轮改 `targetCameraDistance` | — | `play.zig:274-311, 784-793` |
| 2 | 场景渲染到 HDR FBO | `framebuffer.bind()`，开深度测试，清屏；天空盒（关深度写入）→ 太阳 → 地形（CW 绕序）→ 水面（云 pass，仅 Normal 模式）→ 逐兔实体（CCW） | skybox/sun/terrain/clouds/entity | `play.zig:324-333, 457-603` |
| 3 | 高光提取 | 同 FBO 写 `COLOR_ATTACHMENT1`，全屏 Quad | postprocess(`doBrightTexture`) | `play.zig:336-356` |
| 4 | Bloom 模糊 | 4 次乒乓 `framebuffer.colorTextures[1]` ↔ `blurFramebuffer.colorTextures[0]` | postprocess(`doBlurring`) | `play.zig:359-392` |
| 5 | 后处理到默认帧缓冲 | 清屏，绑定 color/bloom/depth 三纹理，做大气散射 + 加 Bloom + `1-exp(-x)` 色调映射 | postprocess | `play.zig:394-428`；`postprocess.fs:164-241` |
| 6 | UI | `renderer.startUI()` → NanoVG `beginFrame` → `renderUI` → `endUI` | nanovg GL | `main.zig:206-216`；`renderer.zig:99-110` |

- **窗口与输入**：GLFW 1280×720，`F11` 全屏切换（`main.zig:164-173`）；鼠标拖动右键绕球旋转相机（`play.zig:274-288`），滚轮缩放（`784-793`）；左键点选通过把鼠标 NDC 反投影成世界射线，再取射线在球面上一点与所有 `transformedPoints` 的最近点（O(N)，`play.zig:795-836`）；选中点高亮在 `terrain.fs:125-129` 按世界距离做蓝色混合。自由相机 F6 固定鼠标（`play.zig:738-747`）。
- **相机**：始终看向球心，相机位用"方向×距离"表示；目标点做 0.9/0.1 线性插值平滑（`play.zig:298-310`），距离限制 [radius+zNear, radius×5]；`getViewTarget` 依据距地高度把视线向行星切线偏移（`play.zig:435-455`）。
- **UI**：NanoVG 矢量渲染（Zig 移植，`deps/nanovg`），`ui.button` 以"悬停 + 抬起沿"判定点击（`ui.zig:32-71`），`ui.window` 可拖动标题栏，`ui.coloredLabel` 做文字悬停高亮；顶部工具栏 6 个图标按钮 + 1 个复用 `place-vegetation` 贴图/名称的 "PlaceLife"（`play.zig:963-983`，重复的组件状态键是 bug 隐患）；底部状态栏显示平均温度、UPS、年份、时间、速度、暂停；F3 调试面板显示单点 17 项物理量（湿度、水汽 cm、气压 bar、CO2/O2 kg/m² 等，`play.zig:986-1046`）；Esc 暂停菜单有 Save/Exit。窗口尺寸变化时重建 HDR/blur 帧缓冲（`play.zig:316-322`），但 `PlayState.deinit` 只释放 `framebuffer` 不释放 `blurFramebuffer`、也不删 `noiseCubemap`/`skyboxCubemap` 纹理（`play.zig:1139-1143`；`renderer.zig:243-246` 的 `Texture.deinit` 为空 TODO）。
- **快捷键**：Esc 菜单、F3 信息/重载着色器、F5 显示模式、F6 自由相机、Space 暂停、小键盘 ± 调速度（`play.zig:722-757`）。
- **音频**：miniaudio C 单文件（`deps/miniaudio.c`），`MusicManager` 随机选曲、播完 15–30s 静音后再播、暂停时压低音量（`audio.zig:86-169`, `play.zig:702-711`）。
- **网络/多人**：无任何网络代码；确定性也未实现。固定 `saves/abc` 与无版本迁移暗示这是单人原型。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

| 级别 | 机制 | 为什么 | 落地要点（数据结构/伪代码） | 来源锚点 | 适配代价 |
|---|---|---|---|---|---|
| Must | 测地二十面体网格 + 6 邻居表 | 绕开球面经纬格极点畸变，邻接规则、近似等面积 | `IcosphereMesh.subdivide` + `[6]u32` 自哨兵邻接 + 6 方向枚举；遍历跳过 `nb==i` | `utils.zig:66-103`；`planet.zig:204-232, 622-665` | 中：需处理 5 邻居顶点、球面显示坐标换算 |
| Must | SoA + 对齐切片 + 双缓冲交换 | 缓存友好、便于 SIMD、无整数组拷贝 | 每类量一个 `[]f32` 切片 `alignedAlloc(alignOf(@Vector))`；`new*` 缓冲每步 `std.mem.swap` | `planet.zig:258-276, 1490-1522` | 低：注意每步防写-写竞争 |
| Must | 最小气候公式包 | 约 600 行就让行星"活"：热传导、日照、辐射+温室、RH 蒸发、径流、降水、风、植被 | 固定顺序：温度→水→植被；参数可缩放（导热×10）；显式稳定性限幅 `shareFactor` | `planet.zig:702-1184, 1402-1452` | 中：需重调参、补单位统一与能量守恒校验 |
| Must | 宏观—微观最小耦合 | 低成本"你影响整颗星球"反馈 | 每点植被与全局 `averageCO2Mass/averageO2Mass` 互换；全局太阳参数驱动植被色 | `planet.zig:1411-1418, 1440-1444` | 低 |
| Must | 数据视图模式 + 单点调试面板 | 体验自查与玩家理解模拟的利器 | 顶点属性附加通道 + shader 按 `displayMode` 换色；面板显示单点全物理量 | `planet.zig:182-188`；`play.zig:527, 986-1046`；`terrain.fs:131-153` | 低 |
| Must | `seed+网格参数重建几何、只存动态数组` 的紧凑存档 | 体积小、重建快 | JSON 元数据 + 小端 float 数组 + `format_version`；实体与派生场补齐 | `play.zig:1073-1137` | 低；需补读档、版本迁移、原子快照 |
| Should | 自研线程池 + 按点分块任务 | 把 O(N) 物理并行化 | 泛型 `Job` + 固定大小分块 + 屏障；边界写冲突用 owner-computes/私有累加器 | `loop.zig:12-204`；`planet.zig:1472-1518` | 中：若换 Rayon 等需重写边界 |
| Should | 8 卦限 EBO 拆分 + 分块 VBO 更新 | 为视锥剔除/LOD/脏块上传留接口 | 按重心符号把三角形分到 8 个索引缓冲；记录每块范围 | `utils.zig:137-179`；`planet.zig:534-536` | 中：当前未剔除，只是数据切分 |
| Should | 编译期反射状态机/事件分发 | 省接口样板，适合中小游戏 | `union(enum)` + `inline for(std.meta.fields)` + `@hasDecl` | `main.zig:64-80, 110-186` | 低；状态过多时拖慢编译 |
| Should | 即时模式 UI + 名称键控状态表 | 不引第三方 UI 也能做平滑动画 | `StringHashMap(UiComponentState)`；按钮沿检测 | `ui.zig:10-208`；`main.zig:38, 60` | 低；正式项目建议换 Dear ImGui（输入拦截/滚动/文本） |
| Should | 低优先级任务降频后台算 | 视觉不敏感数据无需每帧同步 | 每 10 帧提交、非阻塞查 `isCompleted`、结果双缓冲 | `planet.zig:517-527` | 低 |
| Should | Tracy 零开销区域剖析 + 分配器包装 | 可定位热点的真实耗时 | `build_options.tracy_enabled` 编译期切换 stub/full；`@src()` 传区域名 | `vendor/tracy.zig:5-33`；`tracy_allocator.zig:5-50`；`build.zig:4-50` | 低 |
| Nice | 视差+三平面+噪声立方体贴图地表 | 无高清贴图也能出细节 | worldPosition 三轴投影采样法线贴图 + 白化混合 | `terrain.fs:28-62` | 低 |
| Nice | 大气散射 / Bloom 后处理 | 提升球面行星观感 | 10 点步进 opticalDepth+inscattering；两目标乒乓模糊 | `postprocess.fs:64-104, 122-162`；`play.zig:336-392` | 中：移动端需降采样/降步数 |
| Nice | Tetens 表 comptime 生成 | 任何纯函数查表零运行时成本 | `const tbl = blk: { … @setEvalBranchQuota … }` | `planet.zig:1249-1266` | 低 |
| Nice | 维恩位移→植被色 | 不同恒星下生态差异的叙事细节 | 由 `solarConstant` 推恒星温与吸收波长→RGB | `planet.zig:1411-1418`；`utils.zig:271-306` | 低 |
| Nice | "被搭讪后标准提高"的个体记忆 | 极简行为记忆模拟"挑剔度" | 每次失败 `criteria += 0.05`，自然衰减到下限；成功后大幅跳升 | `life.zig:89-93, 143-156, 197` | 低 |

**不建议照搬**（详见第 12 章）：跨线程写共享 `new*` 数组的并行方式、O(N) 最近点/拾取、持锁重入调用、模拟层内嵌 GL、硬编码存档路径、无输入拦截的即时 UI 命中测试、每帧整块 VBO 上传。

## 12. 避坑、失败教训与未竟之处

源码含 107 处 `TODO/FIXME/XXX` 类标记（`planet.zig` 39、`play.zig` 11、`life.zig` 5、`renderer.zig` 5、`ObjLoader.zig` 4、`ui.zig` 2、`loop.zig` 2、`utils.zig` 1、`game_intro.zig` 1）。以下每条均带触发条件与证据锚点：

1. **`TODO` 当设计提交 / 死代码开关**：温度、水汽、降水、地质、生命全局化、气象、产业均未实现；`simulate` 里空壳与 `if (false)` 并存（`planet.zig:1043-1065` 气压梯度风、`1531` 地质、`1533` 陨石）。触发：任何以为这些系统已工作的假设。**不要照抄**：先做特性开关/数据驱动再上。
2. **并行写-写竞争**：分块任务中 `newTemp[neighbourIndex] += temperatureGain`（`planet.zig:791`）、`newWaterMass[target[i]] += transmitted[i]`（`planet.zig:1373`）、`newWaterVaporMass[rightmostNeighbour] += share`（`planet.zig:1165`）、`vegetation[neighbourIndex] += …`（`planet.zig:1434`）在邻块之间无同步；触发条件：线程数 ≥2 且邻居/目标索引落在其他分块（几乎每帧）。同时 `Planet.upload`（主线程）与模拟（工作线程）并发读写 `elevation/temperature/waterMass/vegetation` 被注释合理化为"几乎看不出"（`planet.zig:468-470`）。自研应 owner-computes + halo 或每块私有累加器归约。
3. **O(N) 最近点**：`getNearestPointTo` 线性扫描（`planet.zig:667-679`）被每只兔子每 tick 调用（`life.zig:73`）、相机每帧两次（`play.zig:268, 291`）、每次鼠标移动（`play.zig:826-835`）；触发条件：点数×实体数增大即线性爆炸。应建球面网格哈希/四叉树或从网格索引反查。
4. **持锁重入死锁 [推断]**：`Planet.simulate` 在 `lifeformsLock` 内调用 `aiStep`（`planet.zig:1570-1578`），`aiStep` 妊娠生产时调用 `addLifeform` 再次 `lock()`（`life.zig:199-202`；`planet.zig:1632`）；触发条件：任意一只兔子完成妊娠且未因 1/6 概率死亡。`std.Thread.Mutex` 非递归 → 自锁。应让 `aiStep` 返回"待生成列表"由外层统一加入，或延迟队列。
5. **遍历中修改容器 + 指针失效**：`life.zig:199-205` 因 ArrayList 扩容会让 `self` 悬挂而提前 return；`planet.zig:1572-1577` 用 `if (i >= len) break` 掩盖 `orderedRemove` 造成的索引错位；触发条件：一次生命周期内有出生/死亡。应使用稳定 ID + 槽位/swapRemove + 延迟删除列表。
6. **任务池自等待与分配**：`updateLoop` 本身占用 worker 又派发与线程数相同的分块任务再忙等（`main.zig:368-376`；`planet.zig:1472-1487`；`loop.zig:81-87`）；每帧为每分块堆分配 `Job` 与 wrapper（`loop.zig:64-65`；TODO `planet.zig:1471`）；`events` 非原子（`loop.zig:139`）。
7. **无头不可模拟**：`Planet.generate` 内直接调用 OpenGL（`planet.zig:243-248, 381-397`），`simulate` 也调用 `tracy`/`Job`；触发条件：想把模拟跑在服务器/离线演化/单元测试。应彻底拆分"纯数据模拟核"与"GPU 适配器"。
8. **工具枚举/UI 错位与双击穿透**：`GameTool` 注释与枚举名错位（`play.zig:87-99`）；UI 中 "PlaceLife" 复用 `place-vegetation` 名称键与贴图（`play.zig:981-983`）→ 两个按钮共享 `UiComponentState`；`ui.button`/`toolButton` 只用原始鼠标坐标判断悬停，不消费事件（`ui.zig:40-42, 74-76`），点面板时 `update` 仍按左键按下执行工具（`play.zig:616-653`），触发条件：鼠标位于面板上且选中工具。
9. **存档玩具化**：硬编码 `saves/abc`、无读档、无实体/风场/降水保存、`format_version` 无迁移（`play.zig:1073-1137`）；主菜单 Load/Settings 是空壳（`main_menu.zig:189-199`）。
10. **尺度与数值隐患**：`dt*timeScale` 默认约 350–720s/步，温度显式传热和 `shareFactor` 稳定性靠经验值；`timeScale > 40000` 作者自认有大量 bug（`planet.zig:687`）；把秒与 `ns_per_day` 比较的地质分支恒假（`planet.zig:1531`）；`life.zig:83` 的 `waterMass > 1`（≈0.5mm 水膜）与 `planet.zig:1430` 的 `>= 1_000_000`（≈520m）阈值差 6 个数量级，触发：兔子踏入任何湿润格即判"深水"。
11. **OpenCL 内核过期**：`simulation.cl` 与 CPU 实现已分叉（`const int temp = temperature[idx]`、`waterLevel = 0`、无温室项，`simulation.cl:35-38, 75-84`），且 `SimulationOptions` 两侧字段不同（`planet.zig:681-690` vs `simulation.cl:7-15`）；触发条件：打开 `USE_OPENCL` 或非 Windows 运行。双后端要同源生成或共用测试。
12. **资源与内存泄漏**：`PlayState.deinit` 未释放 `blurFramebuffer`、`noiseCubemap`、`skyboxCubemap`（`play.zig:1139-1143`）；`Texture.deinit` 为空 TODO（`renderer.zig:243-246`）；`IcosphereMesh.deinit` 不删除 VAO/VBO/EBO（`utils.zig:197-200`）；`gl3v3` 的 GL 对象在状态切换（主菜单↔游戏）反复创建。触发：多次切换状态。
13. **旧构建系统残留**：`deps.zig`（131 行）、`zigmod.yml`、`zigmod.lock` 与 `build.zig.zon` 并存（`build.zig` 只用后者，`build.zig:73-79`），对后来者是噪声；README clone 地址仍是 `PixelGuys/Stella-Dei`。
14. **测试失效**：唯一 `test "main menu state"`（`main.zig:398-404`）用 0 参数调用 `Game.init()`，且 `Game.init` 需要窗口/渲染器/事件循环（`main.zig:52`），无法编译通过 [推断]；意味着任何重构无回归保护。
15. **README 与现实的落差**：README 宣传 "civilizations"、可解锁神迹能力，实际仅有兔子 + 6 工具 + 一个太阳能滑条；引用 README 时须以源码为准。
16. **不要照抄的物理细节**：温室项 `(h2o*4 + co2*40)*ln(E)*64000`（量纲不齐）、传导用邻居热容、`approxExp` 在 `x>25` 偏差大（`planet.zig:692-699, 787-791, 817-822`）——可作原型起点，不可当作可信气候模型。

## 13. 关键源码导读路径

1. `src/main.zig:274-394` — `main_wrap`：GLFW/GL 4.0→3.3 回退、EventLoop 启动、`updateLoop` 作业、渲染循环与 FPS。
2. `src/main.zig:22-106` — `GameState` tagged union、`Game.setState` 编译期反射切换（先 init 后 deinit）、`deinitJob` 自噬问题注释。
3. `src/main.zig:219-239` — `updateLoop`：30Hz 预算与 `dt` 平滑（`fullLoopTime` 含 sleep）。
4. `src/main.zig:398-404` — 唯一且已失效的测试。
5. `src/loop.zig:12-131, 152-204` — `Job(ResultType)` 闭包包装/轮询等待 + `EventLoop` 工作线程、退避睡眠、`getParallelCount`。
6. `src/utils.zig:66-195` — `IcosphereMesh.subdivide/generate`：二十面体细分、边中点去重、8 卦限 EBO 拆分。
7. `src/simulation/planet.zig:96-188` — `Planet` 字段总览（SoA、单位、双缓冲、`DisplayMode`）。
8. `src/simulation/planet.zig:238-405` — `generate`：arena 分配、大气总量、Perlin 生成地形/海水/初始温度、VBO 属性布局。
9. `src/simulation/planet.zig:682-880` — `SimulationOptions`、`approxExp`、`computeHeatCapacity`、`simulateTemperature`（传导/太阳/辐射/温室/粗路径）。
10. `src/simulation/planet.zig:943-1184` — `@Vector` 水模拟：沸腾、RH 蒸发、`sendWater` 径流、降水、科里奥利/阻力/水汽平流。
11. `src/simulation/planet.zig:1186-1377` — 理想气体/RH/Tetens comptime LUT、`getSubstanceDivider`、`sendWater` 细节。
12. `src/simulation/planet.zig:1402-1629` — 植被/CO2-O2、`simulate` 阶段顺序、任务分块、交换双缓冲、死代码（地质/陨石）。
13. `src/simulation/life.zig:10-50, 72-231` — 兔子字段、FSM AI：饥饿/温度趋避/求偶/妊娠/运动/死亡与 `addLifeform` 隐患。
14. `src/states/play.zig:101-240` — `PlayState` 默认参数（半径、太阳常数、timeScale）与初始化、`init` 重设温度。
15. `src/states/play.zig:242-603` — 相机、HDR 帧缓冲、Bloom、大气后处理、天空盒/太阳/地形/云/实体渲染。
16. `src/states/play.zig:607-720` — `update`：工具修改、调试开关、调用 `simulate`、按实测耗时推进 `gameTime`。
17. `src/states/play.zig:795-836, 838-1071` — 鼠标拾取（O(N)）、NanoVG UI 工具栏/面板/调试信息/速度控制。
18. `src/states/play.zig:1073-1137` — `saveGame` 存档格式（JSON+原始 f32 数组）与 TODO。
19. `src/shaders/terrain.fs:1-158` — 地形渲染：视差/三平面法线、水/冰着色、选中高亮、5 种数据视图。
20. `src/shaders/postprocess.fs:32-104, 164-243` — 大气散射光线步进、Bloom 合成、色调映射。
21. `src/ui.zig:32-105, 140-208` — 即时光标 UI 控件与名称键控状态表。
22. `src/states/main_menu.zig:35-64, 66-162` — 主菜单生成行星（n=7/8）与旋转渲染。
23. `src/states/game_intro.zig:42-85` — 开场字幕状态机与进入 `PlayState` 的切换。
24. `src/simulation/simulation.cl:21-87` — 过期的 OpenCL 温度内核（用于对比 CPU 实现）。

## 14. 局限与未验证项

- 未通读：`deps/` 下第三方/内嵌库（`gl3v3.zig` 5053 行、nanovg 全部、Tracy、miniaudio）、`skybox/sun/entity` 的 vs 全部、`build.zig` 依赖包源码；结论仅针对 `src/` 自研代码与 `deps` 使用方式。
- 未运行、未编译仓库（按纪律禁运行），因此"死锁""写-写竞争""`fullLoopTime` 含睡眠""测试无法编译""内存泄漏"等并发/时序/资源结论属于基于代码的 [推断]，未做复现；`simulation.cl` 过期、内存估算（约 25MB）、每点 1917 km²、0.52mm/质量单位、存档约 4.59MB 均为 [推导]。
- 本地 git 只有 1 个 squash 提交，无法验证历史演进、旧版本是否曾实现文明/更多物种；GitHub 上 7 个 open issues 未逐个查看（仅取 API 元数据）；`pushed_at=2024-11-09`，itch demo 可能由同一源码构建，但未下载比对。
- `README` 所述 "unlockable divine abilities / civilizations" 与源码状态不符，报告以源码为准；itch 页面抓取到的 "Create / Make life / Destroy" 仅为宣传文案，未作为功能结论。
- 量纲与物理保真度问题（如 `waterMass > 1` 阈值、温室项量纲）指出的是代码事实与 [推断] 的可用性风险，未做数值仿真验证其是否影响实际可玩性。
- 配套材料：结构化速查与伪代码见 `reports/05-stella-dei/APPENDIX.md`；由本轮深读提炼的决策笔记见 `reports/05-stella-dei/notes/`（3 篇 implemented + 1 篇 rejected）；逐文件台账见 `reports/05-stella-dei/READING_LOG.md`；精华提炼卡见 `reports/05-stella-dei/ESSENCE.md`；额外文档索引见 `reports/05-stella-dei/EXTRA_INDEX.md`。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`main.main_wrap`（`main.zig:294`）→ GPA/GLFW/窗口（`main.zig:295-332`，GL 4.0 失败回退 3.3）→ `gl.load`（`main.zig:342`）→ `Renderer.init`（`renderer.zig:32-78`）→ `EventLoop.start`（`loop.zig:152-161`）→ `game = Game.init`（`main.zig:354`）→ `setState(MainMenuState)`（Debug 跳过 Splash，`main.zig:358-364`）→ `updateLoopJob.call(updateLoop, …)`（`main.zig:368-376`）→ worker 上 `updateLoop`（`main.zig:219-239`）调 `state.update` → `PlayState.update`（`play.zig:607`）→ `planet.simulate`（`play.zig:684-692`）。渲染线程独立进入 `while (!window.shouldClose()) { render; swapBuffers; pollEvents; }`（`main.zig:381-393`），首帧 `render` → `PlayState.render` → `renderScene`（`play.zig:242, 457`）→ `planet.render`（`play.zig:552`）。主菜单→游戏的切换由 `game_intro.zig:82-84` 或 `main_menu.zig:183` 的 `setState(GameIntroState|PlayState)` 触发。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
`Planet.simulate`（`planet.zig:1454-1629`）：① `newTemp[i] = max(0, temperature[i])`（`1461-1463`）→ 温度阶段（读 `temperature`、写 `newTemperature`，含邻居热容）→ `swap`（`1491`）；② 若 `dt < 15000`：`newWaterMass/newWaterVaporMass ← memcpy(当前)`（`1499-1500`）→ 液态流动（读 `temperature`、`elevation`、旧水，写 `newWaterMass` 与 `newWaterVaporMass`；块内读 `newWaterMass`）→ 水汽蒸发/降水/风（读 `temperature`、`waterVaporMass`，写 `newWaterVaporMass/newWaterMass/rainfall/airVelocity/airPositionError`）→ `swap`（`1521-1522`）；③ 陨石被禁用（`1533`）；④ `timeScale<100000` 时在锁内顺序执行 `aiStep`（读 `temperature/waterMass/vegetation/transformedPoints`，写 `vegetation/position/velocity/state`，可增删 `lifeforms`，`1566-1582`）；⑤ 分块 `simulateVegetation`（读 `temperature/waterMass/vegetation`，写 `vegetation` 与全局 `averageCO2/O2`，`1584-1603`）。依赖方向：温度 → 水/汽 → 生命 → 植被；植被结果供下一 tick 生命与渲染使用。游戏时间在 `play.zig:696` 按实测耗时推进。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
没有注册表、没有数据文件：全部靠枚举 + `switch`。新增物种：`Lifeform.Kind`（`life.zig:35`）、`initMeshes` 加载网格（`life.zig:52-56`）、`getMesh`（`life.zig:62-66`）与 `aiStep` 内的行为分支（`life.zig:95-208`，当前无 `kind` 分支，只有单一逻辑）；新增工具：`GameTool` 枚举（`play.zig:87-99`）+ 工具栏 `ui.toolButton` 块（`play.zig:963-983`）+ `update` 的 `if selectedTool == …` 块（`play.zig:616-653`）；新增数据视图：`Planet.DisplayMode`（`planet.zig:182-188`）+ `upload` 的 `displayedSlice` `switch`（`planet.zig:568-573`）+ `terrain.fs` 的 `if (displayMode == …)` 分支（`terrain.fs:76-153`）。事件/规则只能改代码并重编译；`switch` 在 Zig 中穷尽检查，漏改分支会编译报错（这是唯一的结构性保护）。

**(4) 典型智能体从感知到行动的完整决策链？**
以兔子为例（`Lifeform.aiStep`，`life.zig:72-231`）：定位所在格 `getNearestPointTo(position)`（`73`，O(N)）→ 读 `temperature[pointIdx]`、`waterMass`、`vegetation`、`satiety/age/reproductionCooldown`（`76-93`）→ 在 `wander` 中按优先级判定：饿且植被足→就地进食（`97-104`）；过冷/过热→扫描 6 邻居选最温和非水格并设 `state = go_to_point`（`109-132`）；否则扫描全部 `lifeforms` 找 100 内成熟异性尝试交配/400 内接近（`134-163`）；都无→随机选非水邻居设 `go_to_point`（`165-177`）→ 下一 tick 在 `.go_to_point` 中以 `direction.norm()*0.02` 设速度、距离²<1000 切回 `wander`（`180-187`）→ `.gestation` 到期生产（`188-206`）→ 统一施重力/贴回球面/积分位置（`209-217`）→ 满足死亡条件则 `orderedRemove`（`219-230`）。无计划队列、无寻路、无任务分配；感知即当前格 + 6 邻居 + 全局实体列表。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`Planet.lifeforms: std.ArrayListUnmanaged(Lifeform)`，AoS，分配自 `simulationArena`（`planet.zig:168-170, 1631-1636`），无 ID/句柄/世代；索引：无空间索引；查找：自身索引靠线性扫描指针比较 `if (lifeform == self)`（`life.zig:220-226`），最近格靠全网格线性扫描（`planet.zig:667-679`），交配对象靠全列表线性扫描（`life.zig:135-163`）；销毁：遍历中 `orderedRemove(index)`（`life.zig:219-230`），`Planet.simulate` 用 `if (i >= len) break` 兜底（`planet.zig:1572-1577`）；并发：`aiStep` 遍历期间持有 `lifeformsLock`（`planet.zig:1570-1579`），`addLifeform` 再锁同一锁（`planet.zig:1632`）→ 生育时自锁 [推断]；渲染线程无锁遍历 `items`（`play.zig:593-602`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
无寻路：移动目标是邻居之一或另一实体位置，直接朝欧氏方向给速度（`life.zig:180-185, 168-176`），到达即重选；球面约束用“位置拉回球面 + 向心重力”近似（`life.zig:209-217`），没有测地路径或障碍。空间查询：`getNearestPointTo` 遍历 `transformedPoints` 取最小距离，O(N)（`planet.zig:667-679`，TODO 注释 "add a BSP" `668`）；鼠标拾取同样 O(N)（`play.zig:826-835`）；相机夹取每帧两次 O(N)（`play.zig:268, 291`）；总代价每 tick 约 O(L·N + L²) [推导]，n=7 时仅单只兔子最近点就 16 万次距离计算。缓存：`transformedPoints` 每帧重算（`planet.zig:538-552`），无空间局部性优化；`airPositionError` 与 SIMD 向量均为线性扫。

**(7) 世界如何生成、随机性/种子如何管理？**
种子来自毫秒时间戳（`play.zig:182, 207-208`），传入 `Planet.generate`：`std.rand.DefaultPrng.init(seed)` 选海平面 ±5km（`planet.zig:339-344`），`perlin.setSeed(random.int(u64))` 重写 512 项置换表（`planet.zig:350`；`perlin.zig:84-92`）；地形 `perlin.noise(3p+5)*min(radius/2,15)`（`planet.zig:352-356`）；初始温度纬向型后被重置为 293.15（`play.zig:219-221`）。主菜单若存在 `assets/big-earth.png` 则改用贴图高度（`main_menu.zig:45-54`；`planet.zig:407-436`）。实体/调试随机全部另起 `DefaultPrng.init(毫秒时间)`（`life.zig:59`；`play.zig:667`；`planet.zig:1534` 陨石），没有集中 `world.seed` 派生随机流；因此只有地形本身可复现，生命/陨石不可复现。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
只写不读：`saveGame` 写 `saves/abc/metadata.json`（`game_time`、`axial_tilt`、`solar_constant`、`planet_rotation_time`、`time_scale`、`radius`、`subdivisions`、`seed`、`format_version=0`）与 `saves/abc/planet.dat`（`elevation/temperature/vegetation/waterMass/waterVaporMass/airVelocity` 小端 f32）（`play.zig:1073-1137`）。未覆盖：`lifeforms`（TODO `1134`）、`rainfall`、`airPositionError`、`new*` 缓冲、`nextMeteorite`、`plantColorWavelength`。一致性：无校验和、无临时文件原子替换、无读档校验；写盘在更新线程，与渲染线程读同一数组并发 [推断]；`format_version` 无迁移分支；主菜单无加载入口（`main_menu.zig:189-193`）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
瓶颈候选（按影响）：① 每帧 GPU 全量重传与绘制：地形 `bufferSubData` 约 5.9MB + 水面 `bufferData` 约 2.6MB，8 卦限全画不剔除（`planet.zig:537-601, 609-614`；作者注释 "really bad cache locality" 与 "TODO: only update for parts of the world that changed"，`534-536`）；② 实体：`getNearestPointTo` O(N)/只/秒 + 全列表求偶 O(L²) + 单线程生命循环（`planet.zig:667-679`；`life.zig:73, 135-163`；`planet.zig:1566-1582`）；③ 每 tick 约 3×min(核数,32) 次 `Job` 堆分配（`loop.zig:25-29, 64-65`；`planet.zig:1472-1487`，TODO 改 FixedBufferAllocator `1471`）；④ 鼠标移动/相机 O(N) 扫描。作者已用手段：温度/水/植被 SoA+`@Vector` SIMD（`planet.zig:943-1020`）、双缓冲 swap（`1490-1522`）、comptime 蒸气压 LUT（`1249-1266`）、`approxExp`（`694-699`）、`@setFloatMode(.optimized)`/`@setRuntimeSafety(false)`（`717-718`）、法线每 10 帧后台重算（`517-527`）、30Hz 更新限速（`main.zig:237`）、Tracy 区域（`vendor/tracy.zig`）。未做：脏块上传、视锥剔除、空间索引、任务池预分配、风/植被向量化。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
最小改动三处：① 在 `GameTool` 增加枚举值（`play.zig:87-99`），在 `renderUI` 工具栏增加一个 `ui.toolButton` 并绑定到新枚举（`play.zig:963-983`），在 `update` 的 `selectedTool` 分支写效果（`play.zig:616-653`）——可直接读写 `planet.elevation/waterMass/waterVaporMass/temperature/vegetation` 切片或调用 `addLifeform`（`planet.zig:1631`）。② 新全局规则/力量（如改变太阳常数、全局降雨、撒陨石）最自然的落点是 `Planet.simulate` 对应阶段前（`planet.zig:1454-1629`）或 `PlayState.update` 的调试块（`play.zig:655-677`，已示范 clear water / deluge / spawn rabbits）。③ 新可视化在 `DisplayMode` + `upload` + `terrain.fs` 三处各加一个分支（`planet.zig:182-188, 568-573`；`terrain.fs:131-153`）。注意事项：新增“持续生效”的权力若依赖新字段，需同步 arena 分配（`planet.zig:258-276`）、存档（`play.zig:1073-1137`）与并行写规则；若做“可解锁技能树”，当前没有任何数据驱动/解锁状态，需要在 `PlayState` 新增状态结构并从头设计持久化。
