# w02-stella-dei-itch 深度调研报告：Stella Dei（Zig 3D 行星生态沙盒）

> 证据约定：`[自述]` 表示 itch.io 主页/devlog/README/issue 中作者或项目方的公开表述；`[源码核实]` 表示在 GitHub 官方源码只读快照（`master@006940ad`，2024-11-08）中直接核对；`[推断]` 表示由页面或源码进一步推导、尚未运行验证的判断。所有锚点均为相对工作根目录的路径与行号。

## 0. 元信息与仓库速览

- 项目/来源：**Stella Dei**，itch.io 主页 `https://zenith391.itch.io/stella-dei`（`web_refs/w02-stella-dei-itch/page-1.txt:1-70`）；源码仓库 `https://github.com/zenith391/Stella-Dei`，默认分支 `master`（`page-9.json`，`page-8b.md` 返回 404 可佐证默认分支不是 `main`）。
- 本地状态：工作区内没有该项目的本地 git 克隆；本报告使用的是 2026-12-17 抓取的网页快照与 GitHub raw 只读源码快照，源码对应 `master@006940ad6bf31d7d7dac9188d3bd8f26521268c2`（2024-11-08，`page-12-commits.json`）。itch 最新版本为 **0.2.0（2023-02-18）**（`page-1.txt:54-59`，`page-6.txt:39-42`），因此“页面版本”和“master 快照”之间存在 2023-02 之后的提交差异，后文会分别标注。
- 规模：Git tree 共 619 项（527 个 blob、92 个 tree）；`src/` 下 29 个文件、约 275 KB；仓库体积主要被 `deps/`（Tracy、NanoVG、OpenCL 头文件、miniaudio 等）和 `assets/` 音乐/图片占据（`page-11-tree.json`）。本报告精读的 17 个 Zig/构建文件共 5,746 行，另加 5 个着色器 499 行；核心逻辑集中在 `src/simulation/planet.zig`（1,654 行）与 `src/states/play.zig`（1,144 行）。
- 许可证/维护状态：GPL-3.0（`page-1.txt:44`，`page-9.json`）；仓库创建于 2021-10-26，最近 push 为 2024-11-09，48 star、1 fork、7 个 open issue（`page-9.json`）。itch 状态标为 “In development”，主页警告称其为 “highly experimental prototype”“far from done”（`page-1.txt:12`、`page-1.txt:39`）。综合判断为**活跃度很低的实验性原型**，而非完成品。
- 一句话定位：受 SimEarth 启发的 3D 上帝模拟/行星沙盒——玩家调节太阳常数、地形、水、植被与生命，观察气候、水循环和简单生态如何响应；作者长期愿景还包括“文明与向太空扩张”，但当前代码尚未实现（`page-8.md:5-9`，`page-1.txt:14-36`）。
- 重要失败记录：itch 主页列出的 Homepage `https://bwsecondary.ddns.net/stella-dei` 已 404（`page-10.html`，0 字节）；GitHub Wiki 无内容（`page-16-wiki.html` 重定向到仓库页，wiki git 无 ref）；Reddit 帖被 403/欢迎页拦截，未采信（`page-19-reddit.json`、`page-21-reddit-old.json`）。

## 1. 项目定位与架构总览

### 1.1 设计目标（作者自述）

- 作者在首篇 devlog 中说明：多年来一直想做 “a sort of successor to SimEarth”，着迷于“大量简单系统相互作用，最终形成地球”的感觉，并希望把这种对生命存在条件的敬畏（提到 Fine-tuned universe）延续到 Stella Dei（`page-3.txt:14`）[自述]。
- README 的定位更宏大：用可解锁的神力创造并影响行星，“create and maintain life, civilizations, and maybe help them expand beyond”，并提醒 “At some point you’re just playing god.”（`page-8.md:5-9`）[自述]。itch 页面则把当前可玩内容压缩为 Create / Make life / Destroy 三段：每局生成一颗荒芜且条件不稳定的独特行星；在宜居行星上“投流星来 beta 测试生命”；或用 CO2、升温 2°C 做破坏实验（`page-1.txt:18-31`）[自述]。
- 关键落差：0.2.0 日志中作者说画面已“足够好”，接下来才真正开始做 gameplay，并预告下一版会有“something that’s actually funny”（`page-6.txt:22`）[自述]。这与源码中只有一种生命体（兔子）、文明/科技/可解锁神力均未出现的事实一致（见 §4、§5）。

### 1.2 顶层模块与依赖方向

```text
src/main.zig
  ├─ GameState = SplashScreen | MainMenu | GameIntro | Playing
  ├─ EventLoop/Job (src/loop.zig) ── 工作线程池
  ├─ Renderer (src/renderer.zig) ── OpenGL 4.0/3.3、6 套 shader、Framebuffer
  └─ states/play.zig
       ├─ Planet (simulation/planet.zig) ── 球面场模拟、渲染上传
       │    ├─ perlin.zig（地形噪声）
       │    ├─ utils.zig（IcosphereMesh）
       │    ├─ simulation/life.zig（Lifeform）
       │    └─ simulation.cl（OpenCL 温度内核，当前禁用）
       ├─ ui.zig + NanoVG（即时 UI 状态缓存）
       └─ audio.zig（miniaudio）
```

- 入口与状态机：`src/main.zig:22-27` 用 tagged union 定义四个状态；`Game.setState` 通过编译期遍历 union 字段完成状态切换（`page-src-src_main.zig:64-80`）[源码核实]。`main` 创建 GLFW 窗口，先请求 OpenGL 4.0 core，失败则回退 3.3 core，并给出驱动错误提示（`page-src-src_main.zig:310-332`）[源码核实]。
- 依赖方向总体是 `states → simulation` 与 `states → renderer`；但 `Planet` 自己直接调用 `gl.bufferSubData`、持有 VAO/VBO 数据并负责 `upload/render`（`page-src-src_simulation_planet.zig:507-620`），所以“模拟层”和“渲染层”并非严格分离，这是本项目的实际边界（[源码核实]）。

### 1.3 一次典型运行的数据流

1. `main` 初始化 GLFW、OpenGL、`Renderer`、`EventLoop`（工作线程数为不超过 CPU 数的最大 2 的幂，`page-src-src_loop.zig:152-161`）。
2. 非 Debug 模式进入 `SplashScreen → MainMenu`；主菜单用 8 次细分（Debug 为 7 次）生成展示行星，若 `assets/big-earth.png` 存在则加载地球高度图（`page-src-src_states_main_menu.zig:42-54`）。
3. 点击 “New Planet” 进入 `GameIntro`，文字 “A long time ago in a galaxy far far away lived a planet...” 淡入，点击后淡出并切到 `PlayState`（`page-src-src_states_game_intro.zig:54-84`）。
4. `PlayState.init` 以半径 5000 km、随机 seed、Release 7 次细分生成新行星；随后把初始温度统一重置为 293.15 K，因为“初始温差会破坏开局”（`page-src-src_states_play.zig:205-221`）[源码核实]。
5. `updateLoop` 每约 33.3 ms 调一次 `PlayState.update`；后者按玩家工具修改场，再调用 `Planet.simulate`（`page-src-src_main.zig:219-240`，`page-src-src_states_play.zig:679-700`）。
6. 渲染线程每帧 `PlayState.render → renderScene → Planet.render → upload`，把高度/温度/水/植被等属性写入 VBO，最后经 HDR 帧缓冲、泛光、大气后处理合成到屏幕（`page-src-src_states_play.zig:242-433`、`page-src-src_simulation_planet.zig:507-602`）。

## 2. 核心模拟循环与时间调度

- 更新循环：`updateLoop` 作为 `Job` 跑在事件循环线程上，循环体先调用当前状态的 `update`，再 `sleep(16666666*2 -| elapsed)`，即目标约 30 次/秒；`dt` 不是固定步长，而是 `dt = dt*0.9 + fullLoopTime*0.1` 的平滑帧间隔（`page-src-src_main.zig:219-240`）[源码核实]。渲染循环独立运行，开启垂直同步（`swapInterval(1)`，`page-src-src_main.zig:340`、`381-393`）。
- 时间倍率：`timeScale` 的单位是“每个真实秒对应的游戏秒”，默认 `6*3600 = 21600`（6 小时/秒）；`gameTime` 为游戏内秒，`renderGameTime` 单独用于渲染太阳位置以在模拟变慢时保持平滑（`page-src-src_states_play.zig:136-152`）。HUD 的加减按钮每次改变 `3600*3` 秒/秒，最小 1、最大 200,000,000（`page-src-src_states_play.zig:1057-1070`）；空格暂停，小键盘 +/- 也可调（`page-src-src_states_play.zig:748-756`）。作者在注释里承认希望最终只暴露 normal/fast/super fast 三档（`page-src-src_states_play.zig:146-149`）[源码核实]。
- **计时基准不一致（重要）**：`Planet.simulate` 内部用 `dt = options.dt * options.timeScale` 作为本 tick 的物理时间步（`page-src-src_simulation_planet.zig:730`）；但 `PlayState.update` 推进 `gameTime` 时用的是 `updateTime * timeScale`，而 `updateTime` 是本次 `planet.simulate` 实际消耗的墙钟时间（秒），不是传入的 `dt`（`page-src-src_states_play.zig:684-699`）。也就是说，模拟一步积分的游戏时长与 `gameTime` 前进量不相等；当模拟耗时波动时，游戏日历与物理演化会漂移[源码核实+推断]。
- 每 tick 的系统顺序固定：温度（多线程）→ 交换 `temperature/newTemperature` → 水与风（`dt<15000` 时）→ 地质占位分支 → 流星（条件为 `and false`，永不执行）→ 生命 AI（`timeScale<100000`）→ 植被（多线程）（`page-src-src_simulation_planet.zig:1454-1629`）。没有子步累加器，`numIterations` 恒为 1（`page-src-src_simulation_planet.zig:1496-1498`）。
- 调度/并行：`EventLoop` 是所有 `Job` 共享的任务栈，工作线程持锁 pop 任务，空闲时按 8 ms 起、每次 +0.1 ms、上限 50 ms 退避睡眠（`page-src-src_loop.zig:163-181`）[源码核实]。`Planet.simulate` 把点集切成最多 32 段，每个温度/水/植被阶段各创建 `min(线程数,32)` 个 Job 并全部 `wait`（`page-src-src_simulation_planet.zig:1471-1488`、`1502-1519`、`1586-1603`）；法线重算则每 10 次 upload 在后台 Job 做一次（`page-src-src_simulation_planet.zig:517-527`）。生命体更新是单线程且加 `lifeformsLock`（`page-src-src_simulation_planet.zig:1566-1579`）。

## 3. 世界生成与环境模拟

### 3.1 球面离散化与地形

- 作者自述：UV 球两极顶点过密，Fibonacci 格点均匀但点不连通、不便三角化，最终采纳 QuantumDeveloper 的建议使用 **ico-sphere**；icosahedron 每细分一次三角形数 ×4，且（几乎）每个点有 6 个六边形邻居，正好服务扩散模拟（`page-3.txt:18-29`）[自述]。源码中 `IcosphereMesh.subdivide` 用 `AutoHashMap(IndexPair)` 去重边中点并归一化到球面（`page-src-src_utils.zig:37-103`），`computeNeighbours` 扫描三角形索引建立每个顶点最多 6 个邻居的 `[6]u32` 表（`page-src-src_simulation_planet.zig:190-232`）。
- 地形：`generate` 中半径 5000 km，海平面在 `radius ± 5 km` 随机（`(random-0.5)*10`）；高度 `radius + perlin.noise(x*3+5, y*3+5, z*3+5) * min(radius/2, 15)`；`perlin.noise` 是 4 层 fBm 加域扭曲的复合噪声（`page-src-src_simulation_planet.zig:338-367`，`page-src-src_perlin.zig:45-67`）[源码核实]。0.2.0 日志称地形函数改为 Fractional Brownian Motion（`page-6.txt:26`）[自述]，与源码的 fBm 实现吻合。
- 大气初始量：总大气质量取 `5.15×10^18 kg` 并按 N2 78.084%、O2 20.946%、CO2 0.6%（“前生物时代估计值”）均分到每个点（`page-src-src_simulation_planet.zig:329-335`）[源码核实]；其中 CO2 比例明显不是现代地球值，作者用“前生物时代”解释。
- 视觉夸张：真实高度在渲染时乘 `HEIGHT_EXAGGERATION_FACTOR = 10`，作者解释“3 km 看起来像 30 km，否则太扁”（`page-src-src_simulation_planet.zig:438`、`page-4.txt:54`）[自述+源码核实]。

### 3.2 温度模型

- 作者自述从“不基于物理的邻居扩散”起步，后来按 Fourier 定律改写为 `q=-kΔT/Δx`，再依次乘面积、时间、除以热容得到开尔文变化；太阳辐照和 Stefan-Boltzmann 热辐射同理实现（`page-4.txt:18-48`）[自述]。
- 源码实现（`simulateTemperature`）：热容按地表/水混合，`groundCp=700 J/K/kg`，`waterCp=4184`（液态）或 `2093`（冰），混合权重 `exp(-waterLevel/2e6)`；每点质量按 `area * 0.1 m * 5513 kg/m³` 估算（`page-src-src_simulation_planet.zig:701-714`）[源码核实]。热导率取 `ground=1*10`、`water=0.6089*10`，注释明确写“现实热导率对游戏来说太低”，故整体乘 10（`page-src-src_simulation_planet.zig:754-757`）。
- 热传导只从高温点向低温邻居传热，1D 梯度用 `meanDistance = sqrt(meanPointArea)` 近似；同时叠加太阳辐照（`solarConstant * max(0, normal·solarVector)`）和 Stefan-Boltzmann 辐射（发射率 0.93）；温室效应是一个极简拟合：`min(radiant*0.9, (h2o*4 + co2*40) * ln(radiant) * 64000)`，其中 h2o、co2 是单位面积质量（`page-src-src_simulation_planet.zig:796-825`）[源码核实]。注释还留有 TODO：反照率、冰面更高反照率、Direct Normal Irradiance（`page-src-src_simulation_planet.zig:799-805`）。
- 两档精度：当 `dt < planetRotationTime/4`（默认自转 86400 s，即阈值 21600 游戏秒）时走逐邻居精确传导；否则走“平均化”分支：太阳系数改为 `1-|z|`，热损失除以 1.75，以规避大时间步下的不稳定（`page-src-src_simulation_planet.zig:750-752`、`828-879`）[源码核实]。作者在 commit 中先加入近似温度模拟（`page-12-commits.json` 2023-03-26 `e58f994d add approximate temperature simulation`），说明这是 0.2.0 之后的改动。

### 3.3 水循环、风与大气

- 作者自述第一版水是“假水”（仅着色器按海拔涂蓝），真实版是每个点对 6 个邻居调用 `sendWater`，水多则向邻居送水；当时明确没有 Navier-Stokes，留待“未来的我”（`page-3.txt:38-46`）[自述]。0.2 之后的日志又说曾尝试把水模拟换成 Navier-Stokes，但“post-poned this one”（`page-4.txt:58`）[自述]；提交记录也显示 2022-05-29 开始切换、2022-06-04 “Switch back from Navier-Stokes”（`page-17-commits2.json`），与自述一致。
- 源码水量单位是 `10^9 kg`（`page-src-src_simulation_planet.zig:123-128`）。液态水只在 `dt < 86400/4` 时流动（`page-src-src_simulation_planet.zig:972`）；每点按 `shareFactor = min(0.00002*dt/(6*numIterations), 1/7)` 把水量分给 6 个邻居，仅当自身“海拔+水高”高于邻居时传输，且跳过同一 SIMD 向量内互相传输以防丢水（`page-src-src_simulation_planet.zig:963`、`1007-1019`、`1337-1377`）。
- 蒸发/凝结：使用 Tetens 公式计算饱和水汽压并预计算 0–1000 K 查找表（`page-src-src_simulation_planet.zig:1240-1304`）；相对湿度 `RH = 实际水汽分压 / 饱和水汽压`。液态水（>273.15 K）且 RH<1 时蒸发到平衡含湿量；>373.15 K 时按固定量沸腾蒸发（`page-src-src_simulation_planet.zig:982-1005`）。当 `RH>0.95`、温度低于沸点且云下高度小于 15 km 时降雨，雨量 `min(mass, 0.5*dt*mass/100000)`，同时 `rainfall` 记录按日衰减（`page-src-src_simulation_planet.zig:1035-1084`）[源码核实]。
- 气压：用理想气体分压形式 `P = m k T / substanceDivider`，`substanceDivider` 把 12 km 对流层体积、水的摩尔质量 18.015、`10^9 kg` 单位与阿伏伽德罗常数折算在一起（`page-src-src_simulation_planet.zig:1186-1238`、`1323-1335`）。这是“每点一柱大气”的 0 维近似，不是多层大气环流。
- 风：当前实际运行的是 Coriolis 项（按纬度 `sin(latitude)`）、阻力项、水汽随最近邻居平流和位置误差修正；基于气压梯度力的风场代码被 `if (false)` 整段禁用（`page-src-src_simulation_planet.zig:1043-1065`、`1086-1182`）。这解释了 0.1.1 日志“Added winds (still needs to be reworked)”（`page-5.txt:16`）[自述+源码核实]。GitHub issue #7 还提出“每 6 个 tile 只存 1 个空气速度/水汽压数据点，可把空气模拟成本降 6 倍”（`page-15-issues.json` #7）[自述]。

### 3.4 植被与气体耦合

- 0.1.1 自述“Vegetation now needs rain to live”（`page-5.txt:17`）；当前 master 的 `simulateVegetation` 并未直接读取 `rainfall`，而是：水量过大（≥1,000,000）时衰减、向植被更低的邻居扩散、在日照下消耗全局 CO2 并生成 O2、超过 80°C 时枯死（`page-src-src_simulation_planet.zig:1402-1452`）[源码核实]。这可能是版本差异或后续简化，不能把“需要雨水”当作当前代码规则。
- 植被颜色：按太阳辐照推一个太阳温度，再用 Wien 位移定律算峰值波长，经 `getWavelengthColor` 转成 RGB（`page-src-src_simulation_planet.zig:1411-1418`，`page-src-src_utils.zig:268-306`）；0.2.0 日志称“Vegetation now changes color depending on sun power”，并说明是为未来“植物进化”做准备（`page-6.txt:32`）[自述]。
- 可选显示模式共 5 种：Normal、Temperature、WaterVapor、WindMagnitude、Rainfall，F5 循环（`page-src-src_simulation_planet.zig:182-188`，`page-src-src_states_play.zig:734-737`）。温度模式把 -50°C~50°C 映射为蓝→红，水汽/降雨/风分别有独立着色（`page-src-src_shaders_terrain.fs:131-156`），这是玩家理解“看不见的场”的核心教学工具[源码核实]。

## 4. 实体、AI 与任务系统

- 当前唯一实体是 `Lifeform`，且 `Kind = enum { Rabbit }`；`Genome` 里只有一个 `gender` 字段（`page-src-src_simulation_life.zig:10-35`）[源码核实]。README 里的“文明”“可解锁神力”在代码中没有对应实体或系统。
- 生命体数据（AoS）：位置、速度、kind、状态、出生时间、每只独立的 `DefaultPrng`、求偶阈值 `sexualCriteria`、繁殖冷却、基因组、饱食度 `satiety`（`page-src-src_simulation_life.zig:16-35`）。状态是 `union(enum){ wander, go_to_point, gestation }`（`page-src-src_simulation_life.zig:37-50`）。
- 行为规则（`aiStep`，按顺序）：
  1. 用 `getNearestPointTo` 暴力找最近球面点（O(点数)），读取该点温度/水量/植被（`page-src-src_simulation_life.zig:72-86`，`page-src-src_simulation_planet.zig:667-679`）。
  2. 死亡条件：在深水（`waterMass>1` 且温度>273.15 K）、被“煎熟”（>333.15 K，即 60°C）、饥饿（`satiety<10`）、或年龄超过 10 天；饱食度每秒下降 0.001，繁殖冷却每秒递减（`page-src-src_simulation_life.zig:77-87`）。
  3. 饥饿时吃所在点的植被（`vegetation>0.2`），把植被转成饱食度；无食物只打日志并留 TODO 搜索食物（`page-src-src_simulation_life.zig:96-108`）。
  4. 温度 >30°C 时在邻居中找更冷且非水的点，<5°C 时找更热的点（`page-src-src_simulation_life.zig:109-132`）。
  5. 求偶：距离 <100、年龄 ≥12 小时、冷却为 0 时，以 0.4–0.5 的随机吸引度对比对方 `sexualCriteria`；通过后 1/100 概率使对方怀孕，否则对方阈值 +0.05 且自己进入 3600 秒冷却；距离 <400 且阈值 <0.45 时前往对方位置；找不到就随机去一个非水邻居（`page-src-src_simulation_life.zig:133-178`）。
  6. 妊娠 86400 游戏秒（1 天）后生产；1/6 概率母体死亡；幼体直接加入 `planet.lifeforms`，母体阈值设为 25，并因 `ArrayList` 可能扩容而立即返回（`page-src-src_simulation_life.zig:188-207`）。
  7. 移动是朝目标直线速度 0.02，靠近到距离平方 <1000 时回到 wander；用指向球心的 0.015 加速度模拟重力，脚注承认“TODO: accurate gravity”（`page-src-src_simulation_life.zig:180-187`、`209-217`）。
- 任务/寻路：没有寻路、空间索引或工作队列；兔子只在相邻球面点之间跳转，伙伴搜索是对 `lifeforms` 的 O(n) 扫描。死亡用 `orderedRemove` 以兼容遍历（`page-src-src_simulation_life.zig:219-230`）[源码核实]。
- 任务系统的“任务”实际上是玩家神力工具（`GameTool` 枚举：None、EmitWater、DrainWater、PlaceVegetation、PlaceLife、RaiseTerrain、LowerTerrain，`page-src-src_states_play.zig:87-99`）。左键按住时：EmitWater 每次加 `0.00005*timeScale/kmPerWaterMass`（上限 25 km 等效水量）；PlaceVegetation 直接置 1；DrainWater 清零所选点及 6 邻居；Raise/LowerTerrain 对所选点 ±0.4 km、邻居 ±0.2 km，并限制在 `radius±20 km`；PlaceLife 在点击时生成一只兔子（`page-src-src_states_play.zig:616-653`、`760-771`）。无冷却、无神力消耗，也没有“可解锁”逻辑。

## 5. 宏观系统

- **文明/国家/经济/宗教/战斗/文化：不适用（未实现）**。itch 与 README 只把它们作为愿景提及（`page-1.txt:14-36`、`page-8.md:5`），源码中没有对应模块、数据结构或规则；GitHub 唯一与“历史”相关的 issue #4 也只是提议加一个“生命与地质简史按钮”，尚未实现（`page-15-issues.json` #4）。
- 现有宏观系统只有三类，且都是“每点一柱”的全局近似：
  1. **全球气体平均量**：`averageNitrogenMass`、`averageOxygenMass`、`averageCarbonDioxideMass` 是 `Planet` 上的单个标量，均分到每点（`page-src-src_simulation_planet.zig:129-137`）；没有按点变化的大气成分。
  2. **水圈**：每点 `waterMass`/`waterVaporMass` 组成全球水循环，海平面随机 ±5 km，总水量不守恒地受工具与降雨影响。
  3. **生物圈**：`vegetation[]` 加兔子列表；植被在日照下把 CO2 转成 O2（`page-src-src_simulation_planet.zig:1440-1444`），兔子吃植被、受温度/水/年龄限制。这是唯一的“宏观—微观耦合”链路。
- 长时间尺度：源码为地质模拟留了 `if (dt > 365 * ns_per_day) {}` 空分支（`page-src-src_simulation_planet.zig:1530-1531`），高倍率下生命模拟会被跳过并留 TODO “switch down to much simplified and globalized life simulation”（`page-src-src_simulation_planet.zig:1580-1582`）。也就是说，作者设想的地质/文明时间尺度目前只是占位。

## 6. 关键数据模型与数据结构

- `Planet` 是典型的“结构数组（SoA）+ 双缓冲”布局：每类场单独一个切片，按 SIMD 对齐分配；`verticesNeighbours` 是 `[][6]u32`；`lifeforms` 是 AoS 的 `ArrayListUnmanaged`（`page-src-src_simulation_planet.zig:96-180`、`256-276`）[源码核实]。

| 字段 | 类型/单位 | 语义 | 锚点 |
|---|---|---|---|
| `radius` | f32，km | 行星半径，默认 5000 | `page-src-src_simulation_planet.zig:103`、`page-src-src_states_play.zig:206` |
| `elevation` | `[]f32`，km | 固体地表海拔（含半径） | `page-src-src_simulation_planet.zig:148-150` |
| `waterMass` | `[]f32`，10⁹ kg | 每点液态水质量 | `page-src-src_simulation_planet.zig:123-125` |
| `waterVaporMass` | `[]f32`，10⁹ kg | 对流层水汽质量 | `page-src-src_simulation_planet.zig:126-128` |
| `average*Mass` | f64，10⁹ kg/点 | N2/O2/CO2 全球平均每点质量 | `page-src-src_simulation_planet.zig:129-137` |
| `rainfall` | `[]f32`，任意 | 历史降雨（按日衰减） | `page-src-src_simulation_planet.zig:138-140` |
| `airVelocity` | `[]Vec2`，km/s | 球面切平面风速 | `page-src-src_simulation_planet.zig:141-144` |
| `temperature` | `[]f32`，K | 每点温度 | `page-src-src_simulation_planet.zig:151-153` |
| `heatCapacityCache` | `[]f32`，J/K | 每点热容缓存 | `page-src-src_simulation_planet.zig:157-160` |
| `vegetation` | `[]f32`，0–1 | 每点植被覆盖 | `page-src-src_simulation_planet.zig:161` |
| `verticesNeighbours` | `[][6]u32` | 六邻域索引表 | `page-src-src_simulation_planet.zig:173-177` |

- 模拟参数 `SimulationOptions` 是 `extern struct`，含 `dt`、`solarConstant`、`planetRotationTime`、`gameTime`、`timeScale`、`solarVector`（`page-src-src_simulation_planet.zig:681-690`）：

```zig
pub const SimulationOptions = extern struct {
    /// The real time elapsed between two updates
    dt: f32,
    solarConstant: f32,
    planetRotationTime: f32,
    gameTime: f64,
    /// Currently, time scale greater than 40000 may result in lots of bugs
    timeScale: f32 = 1,
    solarVector: Vec3,
};
```

- 生命体状态用带负载的 union 表示，位置/速度是三维向量，`prng` 内嵌在结构体中（`page-src-src_simulation_life.zig:16-50`）。`Lifeform.init` 用 `std.time.milliTimestamp()` 给每只兔子做 PRNG 种子（`page-src-src_simulation_life.zig:58-60`），这意味着同一存档无法复现相同繁殖序列[源码核实+推断]。
- 内存管理：`simulationArena` 统一持有所有模拟切片，`deinit` 时一次性释放；网格生命周期由 `Planet` 手动管理（`page-src-src_simulation_planet.zig:104-106`、`1638-1653`）。

## 7. 架构范式与解耦机制

- 范式混合度：**以过程式/数据导向为主，状态机组织游戏流程，没有 ECS、没有 Actor、没有数据驱动规则**。`Planet` 把数据与所有系统方法放在一个 struct 中；`PlayState` 把输入、工具、HUD、存档、渲染编排放在一个 struct 中。
- 解耦做得较好的部分：`GameState` 的编译期分发（`page-src-src_main.zig:64-80`、`110-217`）；`Renderer` 用 `ShaderProgram.createFromName` 统一加载 6 个 shader（`page-src-src_renderer.zig:23-42`）；UI 用字符串 key 的 `UiComponentState` 哈希表保存悬停/按下状态，实现无框架即时控件（`page-src-src_ui.zig:10-44`）。
- 耦合较重、导致“系统爆炸”风险的部分：`Planet.upload` 同时负责高度夸张、旋转矩阵、法线、VBO 上传、显示模式切换、海面壳网格生成（`page-src-src_simulation_planet.zig:507-602`）；`Planet.render` 直接调用 `upload`（`page-src-src_simulation_planet.zig:604-607`）。模拟逻辑依赖 GPU 上传后的 `transformedPoints` 来做最近点查询（`page-src-src_states_play.zig:268`、`page-src-src_simulation_planet.zig:667-679`），因此模拟与渲染实际上通过 `transformedPoints` 耦合。
- 数据驱动/Mod：没有配置文件、脚本或规则表；所有常数硬编码在 Zig 源码或 shader 中。唯一的外部数据是 `assets/big-earth.png` 高度图和模型/贴图。`deps.zig` 是早期 zigmod 依赖清单，与现行 `build.zig.zon` 并存，属于历史残留（`page-src-deps.zig`、`page-src-build.zig.zon`）。

## 8. 性能优化、并发与 GPU

- CPU 侧：
  - `VECTOR_SIZE = std.simd.suggestVectorLength(f32) orelse 4`，温度/水/植被核心数组按 `VECTOR_ALIGN` 对齐（`page-src-src_simulation_planet.zig:25-31`、`260-271`）。
  - 水循环的蒸发/流动用 `@Vector` 手写 SIMD，邻居索引向量化（`page-src-src_simulation_planet.zig:970-1019`、`643-654`）；温度主循环仍是标量按点计算（`page-src-src_simulation_planet.zig:759-827`）。
  - 用 `approxExp(x)=1/(-x+1)` 代替 `exp`，并预计算 Tetens 饱和水汽压查找表（`page-src-src_simulation_planet.zig:692-699`、`1249-1266`）。
  - 法线每 10 次 upload 在后台 Job 重算一次，注释称“轻微数据竞争只会造成几乎注意不到的 glitch”（`page-src-src_simulation_planet.zig:463-474`、`517-527`）。
  - 邻接表预计算 commit 声称把邻居计算优化到约 1 ms（`page-17-commits2.json` 2022-04-12 `b08aca2e`）[自述]。
- 并发：工作线程池是全局任务栈 + 互斥锁 + 退避睡眠（`page-src-src_loop.zig:152-181`）；没有任务窃取、没有线程本地队列；`EventLoop.start` 注释写 “TODO: launch new threads if none available”（`page-src-src_loop.zig:132`）。
- GPU/渲染：
  - OpenGL 4.0 core，回退 3.3（`page-src-src_main.zig:310-326`）；`Planet` 将地表按 8 个卦限拆成 8 个 VAO/EBO（`page-src-src_utils.zig:136-179`），但 `renderNoUpload` 当前仍无条件绘制全部 8 个（`page-src-src_simulation_planet.zig:609-614`），尚未做视锥裁剪[源码核实+推断]。
  - 0.2.0 引入 HDR 帧缓冲、亮部提取、4 次水平/垂直模糊的 bloom，以及后处理中的大气散射：10 个光学深度采样 × 10 个 in-scatter 采样，`pow(400/wavelength,4)` 近似 Rayleigh 散射（`page-src-src_states_play.zig:335-392`，`page-src-src_shaders_postprocess.fs:52-105`）[源码核实]。
  - 地表 shader 使用三平面法线贴图 + 视差、白化混合、程序化噪声立方体贴图；海水是单独壳网格，由 `clouds` shader 渲染，随 `gameTime` 滚动法线（`page-src-src_shaders_terrain.fs:36-66`、`page-src-src_shaders_clouds.fs:16-38`）。
- 已知性能瓶颈（作者自述）：issue #5 称 7/8 次细分时渲染线程的主瓶颈是 `Planet.upload`，建议移到 geometry shader 以减轻 CPU（`page-15-issues.json` #5）[自述]；devlog 称 9 “steps” 时“lag so much that simulation runs like a slideshow”，但没有给出具体帧率或硬件（`page-4.txt:60`）[自述]。
- OpenCL：`USE_OPENCL = false`（`page-src-src_simulation_planet.zig:12`），注释解释 OpenCL 在 Windows 上表现不好（`page-src-src_simulation_planet.zig:308-317`）。`simulation.cl` 内核仍保留，但存在明显未维护迹象：`const int temp = temperature[idx];` 把温度截断成整数、`waterLevel = 0` 写死、没有温室项（`page-src-src_simulation_simulation.cl:35-39`、`75-84`）；即便启用也不能与 CPU 版本等价[源码核实+推断]。

## 9. 存档、序列化、数据驱动与 Mod

- 存档路径硬编码为 `saves/abc`，写入两个文件（`page-src-src_states_play.zig:1073-1137`）[源码核实]：
  - `metadata.json`：`format_version = 0`、`game_time`、`axial_tilt`、`solar_constant`、`planet_rotation_time`、`time_scale`、`radius`、`subdivisions`、`seed`。
  - `planet.dat`：按小端 f32 依次写 `elevation`、`temperature`、`vegetation`、`waterMass`、`waterVaporMass`、`airVelocity(x,y)`；`// TODO: save lifeforms`（`page-src-src_states_play.zig:1134`）。
- 读档/设置：主菜单的 “Load Planet” 和 “Settings” 只改变文字透明度，点击分支为空（`page-src-src_states_main_menu.zig:189-199`）；源码中没有 `loadGame`，所以 0.2.0 实际只能写不能读[源码核实]。`axial_tilt` 被保存但运行中固定为 0，注释写 `//23.4, // TODO: fix axial tilt with wind and solar vector`（`page-src-src_states_play.zig:130-131`）。
- 确定性：地形由 seed 决定，但生命 PRNG 用毫秒时间戳，且 `PlayState.init` 的行星 seed 来自时间戳（`page-src-src_states_play.zig:182`、`207`）；没有保存 PRNG 状态，所以读档后也无法重放同一演化。回放/快照/版本迁移均未实现。
- 数据驱动/Mod：不适用（无规则表、无脚本、无 Mod 加载器）。`build.zig.zon` 只有包依赖，没有游戏内容配置（`page-src-build.zig.zon`）。

## 10. 表现层与交互/网络

- 窗口/输入：GLFW，1280×720，OpenGL 4.0 core→3.3 回退；F11 全屏（`page-src-src_main.zig:165-173`、`310-326`）。相机：右键拖拽绕行星旋转、滚轮缩放（限制在 `radius+zNear` 到 `5*radius`），F6 进入自由相机（WASD + 鼠标视角，鼠标隐藏）（`page-src-src_states_play.zig:246-311`、`784-801`）。
- 选点：鼠标坐标反投影成世界射线，再在 `transformedPoints` 中 O(N) 找最近点（`page-src-src_states_play.zig:803-836`）；无工具时左键打开点详情，显示海拔、温度、湿度（`page-src-src_states_play.zig:911-923`）。
- HUD/调试：底部栏显示平均温度（随机抽 1000 点估计）、UPS、`Year`；F3 打开扩展调试信息（点编号、面积、温度、湿度、水/汽质量、汽压、风速、位置误差、气压、CO2/O2 质量）并显示 “Reload shaders” 按钮（`page-src-src_states_play.zig:854-880`、`986-1046`）。F5 切换显示模式，F6 自由相机，空格暂停（`page-src-src_states_play.zig:731-757`）。
- 星球控制面板：点击底部平均温度标签打开，可 ±100 调太阳常数（范围 0–5000 W/m²）、清空全部水、Deluge 注水（`page-src-src_states_play.zig:882-909`）。工具条有 7 个图标按钮（无工具、注水、排水、植被、抬升、降低、放置生命），但面板宽 400 而最后一个按钮 x 偏移 420，会超出面板；且“PlaceLife”复用了 `place-vegetation` 的纹理与控件 id（`page-src-src_states_play.zig:949-984`），是明显的 UI 原型痕迹[源码核实]。
- 音频：miniaudio 播放三首主音乐，暂停时目标音量从 0.4 平滑降到 0.1（`page-src-src_states_play.zig:168-173`、`702-711`）；`audio.zig` 封装播放列表。
- 多人/网络：不适用（Singleplayer 标签，无网络代码；`page-1.txt:43`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must（先做，收益高且落地清晰）

1. **球面六邻域离散层**：用细分二十面体生成等面积近似、每点 ≤6 邻居的球面网格，并预计算邻接表。为什么：统一承载地形、温度、水、风、植被和生命，避免经纬网格的极点畸变。落地要点：`IcosphereMesh.subdivide` 去重边中点 + 归一化；`computeNeighbours` 从三角形索引构造 `[6]u32`；把 `meanPointArea=4πr²/N`、`meanDistance=√area` 作为所有扩散公式的尺度。来源：`page-3.txt:18-29`、`page-src-src_utils.zig:37-103`、`page-src-src_simulation_planet.zig:204-232`。适配代价：低到中（需处理每点邻居数不足 6 的边界）。
2. **双缓冲 + 固定阶段顺序**：温度、水、生命、植被按固定顺序更新，场数据用 `new*` 缓冲后 `swap`，避免读写竞争并保持可重复的 tick 语义。落地要点：`temperature/newTemperature`、`waterMass/newWaterMass` 等成对数组；阶段内只读旧值、写新值；并行按点连续分块。来源：`page-src-src_simulation_planet.zig:1454-1523`。适配代价：低（内存约翻倍）。
3. **最小神权工具闭环**：先把“注水/排水/植被/抬升/降低/放置生命”六个直接改场工具做出来，配合 HUD 显示温度、湿度、海拔和年历。为什么：这是沙盒玩家最早能感知的“我改变了世界”的反馈。落地要点：工具枚举 + 每 tick 按住生效 + 对所选点及邻居的确定性修改；详见 `page-src-src_states_play.zig:616-653`。适配代价：低。
4. **场可视化模式**：提供温度、水汽、风、降雨的叠加着色和点详情，让不可见状态可观察、可调试。来源：`page-src-src_simulation_planet.zig:182-188`、`page-src-src_shaders_terrain.fs:131-156`、`page-src-src_states_play.zig:911-1046`。适配代价：低到中（需要为每种场设计色带与图例）。

### Should（第二优先级）

5. **带量纲的简化物理**：采用“每点一柱”的温度/水汽/气压模型，用 SI 单位（km、K、Pa、W/m²、10⁹ kg）但明确标注哪些常数是游戏化修正（如热导率 ×10、高度 ×10 仅渲染）。为什么：量纲统一后，参数可解释、可调，也便于把 CO2、太阳常数等变成玩家可操作的旋钮。来源：`page-4.txt:14-48`、`page-src-src_simulation_planet.zig:701-825`。适配代价：中。
6. **简单生命状态机 + 环境约束**：用兔子式的 wander/go_to_point/gestation 状态机，把饱食、温度、水、年龄作为生死条件，把植被和 CO2/O2 作为资源反馈。为什么：不需要复杂 AI 就能产生可观察的种群波动，验证生态闭环。来源：`page-src-src_simulation_life.zig:72-231`、`page-src-src_simulation_planet.zig:1402-1452`。适配代价：中。
7. **连续分块并行 Job**：用简单任务队列把场更新按点分块并行，先保证正确性再优化；注意每个阶段 wait 全部任务。来源：`page-src-src_loop.zig:152-203`、`page-src-src_simulation_planet.zig:1471-1488`。适配代价：中（WorldBox-like 若用方形网格可更简单）。
8. **时间倍率 + 暂停 + 独立渲染时钟**：模拟时钟与渲染时钟分离，渲染插值避免卡顿；倍率按数量级分档而不是无限线性增加。来源：`page-src-src_states_play.zig:136-152`、`page-src-src_main.zig:219-240`。适配代价：低。

### Nice（有余力再做）

9. **HDR + bloom + 大气散射后处理**：显著提升“行星感”，但对模拟无影响；可先做简单大气边缘光，再做 10×10 步进散射。来源：`page-src-src_shaders_postprocess.fs:52-105`。适配代价：中到高（GPU 成本与调参）。
10. **从高度图加载真实地球**：`loadFromImage` 把等距圆柱投影图片映射到球面点（`page-src-src_simulation_planet.zig:407-436`），适合做关卡/演示。
11. **按波长决定植被颜色**：用太阳辐照推黑体峰值波长再转 RGB，作为外星植物配色的小彩蛋（`page-src-src_utils.zig:268-306`）；可作为可选装饰。
12. **地质/文明时间尺度预留接口**：源码已留 `dt > 365 天` 的空分支和“globalized life simulation” TODO（`page-src-src_simulation_planet.zig:1530-1531`、`1580-1582`）；迁移时应提前设计“宏观聚合层”，但不必照抄其空实现。

## 12. 避坑、失败教训与未竟之处

- **不要把模拟时间建立在实际计算耗时上**：`gameTime += updateTime * timeScale`（`page-src-src_states_play.zig:696`）会让游戏日历随机器性能/卡顿漂移，并和 `dt*timeScale` 的物理步长脱节；应使用固定的 `dt*timeScale` 或真实经过时间，并保存/恢复。
- **不要保留半死的 OpenCL 路径**：`USE_OPENCL=false` 且内核有 `int temp` 截断、`waterLevel=0` 等未同步改动（`page-src-src_simulation_planet.zig:12`、`page-src-src_simulation_simulation.cl:35-39`）；要么删除，要么用测试保证 CPU/GPU 结果一致。
- **不要把“文档/日志”当成当前实现**：0.1.1 日志说植被需要雨水，master 植被逻辑没有直接读 `rainfall`；devlog 说 7 steps 约 41,000 点，而按源码的细分公式 7 次细分是 163,842 点（10×4⁷+2），主菜单 8 次是 655,362 点（`page-4.txt:54`、`page-src-src_states_play.zig:208`、`page-src-src_states_main_menu.zig:50`、`page-src-src_utils.zig:66-103`）[推断：按标准 icosphere 公式计算，可能与作者对 “steps” 的计数口径不同]。
- **存档只写了一半**：路径硬编码、不存生命体、无读档函数，主菜单 Load/Settings 是空壳（`page-src-src_states_play.zig:1073-1137`、`page-src-src_states_main_menu.zig:189-199`）。对自研项目，至少要在第一个可玩版本就定义存档 schema 与版本迁移。
- **UI 细节会泄露原型状态**：`GameTool` 的注释与枚举顺序错位（DrainWater 注释写“set vegetation level to 1”，PlaceVegetation 注释写“drains all water”，`page-src-src_states_play.zig:87-99`）；工具栏宽度不足、PlaceLife 复用植被图标/id（`page-src-src_states_play.zig:949-984`）。这些不影响模拟，但会让玩家困惑。
- **生命列表的并发与扩容风险**：`addLifeform` 会加锁并可能扩容 `ArrayList`，`aiStep` 生产后立即 return 以避免悬垂指针（`page-src-src_simulation_life.zig:199-206`）；但 `Planet.simulate` 遍历时又持锁调用 `aiStep`，且 `addLifeform` 内部再次加同一把非递归锁（`page-src-src_simulation_planet.zig:1570-1579`、`1631-1636`）。若真触发 `addLifeform`，同一线程二次加锁可能死锁[源码核实+推断]；这是必须避免的“回调中重入锁”反例。
- **物理近似没有校准**：热容用 `area*0.1 m*5513 kg/m³`（注释自己也写 “0.72m thick??”）、热导率 ×10、无 albedo、温室效应是手调公式（`page-src-src_simulation_planet.zig:709-712`、`754-757`、`817-821`）。若照抄这些常数，得到的不是地球而是“手感调过的玩具”；应把它们集中为可调参数并记录基准。
- **作者自己承认的技术债**：首篇日志写 “Technical debt is knocking hard at my door but I'm just ignoring it... Physics is easy. All features will be implemented in a few days. Right? Right?!”（`page-3.txt:36`）；Pt.2 写 Navier-Stokes 被推迟、9 steps 卡成幻灯片（`page-4.txt:58-60`）。这提醒我们：先做可验证的垂直切片，不要把“以后再优化”当默认。
- **不要照抄的部分**：把 `Planet` 与 OpenGL 上传/渲染混在一个 1654 行 struct 中；用 `milliTimestamp` 给生命 PRNG 播种；用硬编码 `saves/abc`；用无限线性时间倍率；把“文明/可解锁神力”写进商店页却没有任何代码对应。
- **仓库卫生**：README 的 clone 地址写的是 `PixelGuys/Stella-Dei`，与实际仓库 `zenith391/Stella-Dei` 不一致（`page-8.md:23`）；`deps.zig` 旧 zigmod 清单与 `build.zig.zon` 并存；`src/main.zig:398-404` 的测试仍调用无参 `Game.init()`，与当前四参签名不符，测试很可能无法编译（未实际运行）[源码核实+推断]。

## 13. 关键源码导读路径

以下均为 `web_refs/w02-stella-dei-itch/` 下保存的源码快照（对应仓库路径见 `INDEX.md`）：

1. `page-src-src_simulation_planet.zig:12` — `USE_OPENCL = false`；先看这里，避免误以为 OpenCL 温度内核在跑。
2. `page-src-src_simulation_planet.zig:96-180` — `Planet` 全部场与单位注释，理解“每点一柱”的世界模型。
3. `page-src-src_simulation_planet.zig:238-405` — `generate`：半径 5000、海平面 ±5 km、Perlin 地形、大气初始质量、邻居表。
4. `page-src-src_simulation_planet.zig:681-690` — `SimulationOptions`，时间步与太阳常数的入口。
5. `page-src-src_simulation_planet.zig:716-880` — `simulateTemperature`：Fourier 传导、太阳辐照、Stefan-Boltzmann、温室效应、两档精度。
6. `page-src-src_simulation_planet.zig:951-1184` — `simulateWater`：SIMD 蒸发/流动、降雨、风与 Coriolis。
7. `page-src-src_simulation_planet.zig:1402-1452` — `simulateVegetation`：植被扩散、CO2→O2、高温死亡。
8. `page-src-src_simulation_planet.zig:1454-1629` — `simulate`：阶段顺序、线程分块、生命遍历、空的地质分支。
9. `page-src-src_simulation_life.zig:72-231` — `Lifeform.aiStep`：吃/逃温/求偶/妊娠/死亡完整状态机。
10. `page-src-src_states_play.zig:87-99` 与 `607-720` — `GameTool` 与每 tick 工具效果、`gameTime` 推进。
11. `page-src-src_states_play.zig:1073-1137` — `saveGame`：metadata + planet.dat 格式与 TODO。
12. `page-src-src_loop.zig:132-204` — `EventLoop` 工作线程与 `Job` 任务栈。
13. `page-src-src_main.zig:219-240` — `updateLoop` 的 30 Hz 节流与 `dt` 平滑。
14. `page-src-src_utils.zig:28-195` — `IcosphereMesh` 细分、八分区 VAO、顶点去重。
15. `page-src-src_perlin.zig:45-67` — fBm 与域扭曲 `noise` 的合成方式。
16. `page-src-src_shaders_postprocess.fs:52-105` — 大气密度、光学深度与 in-scattering。
17. `page-src-src_shaders_terrain.fs:75-157` — 地表/水/雪着色与 5 种显示模式。
18. `page-src-src_states_main_menu.zig:42-54` 与 `180-199` — 主菜单行星生成、地球图加载、占位按钮。
19. `page-src-src_states_game_intro.zig:54-84` — 开场文字与点击进入 PlayState。
20. `page-src-build.zig.zon` 与 `page-src-build.zig:52-88` — Zig 依赖、NanoVG/Tracy/gl3v3 链接方式。

## 14. 局限与未验证项

- 未运行游戏可执行文件，也未编译源码；所有关于运行时行为、性能、手感的结论都来自源码阅读，未实测帧率、UPS 或内存占用。
- 未检查 itch 0.2.0 二进制内容；`master@006940ad` 在 0.2.0 发布后还有多次提交（2023-03 的温室/近似温度、2024-07 的 Zig 升级、2024-11 的 zalgebra 更新，见 `page-12-commits.json`），因此部分细节可能只在 master 存在。
- 未读 `assets/` 实际美术、未听音乐；未分析 `audio.zig`、`ObjLoader.zig` 的全部细节；未审计全部着色器。
- Reddit、Discord、Homepage、GitHub Wiki 均未取得可用内容；无法确认社区反馈、作者后续计划或是否存在其他分支/发行包。
- 部分结论依赖推断并已标注：例如 icosphere 点数与 devlog “steps” 的口径差异、`addLifeform` 重入锁可能死锁、植被与雨水关系属于版本差异或简化。若需确认，应在对应 commit/发行版上运行或比对 `0.2.0` tag 源码。
- 作者在 README/itch 中提到的“unlockable divine abilities”“civilizations”“expand beyond”在当前源码中完全没有对应实现，本报告只把它们作为愿景记录，未当作已实现玩法。
- 未能验证测试是否存在/通过：`src/main.zig:398-404` 的测试代码看起来与当前 `Game.init` 签名不匹配，未执行 `zig build test`。
