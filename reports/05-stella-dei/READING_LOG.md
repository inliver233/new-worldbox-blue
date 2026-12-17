# 05-stella-dei 逐文件精读台账（READING_LOG）

> 项目：Stella Dei（`repos/05-stella-dei`，commit `006940ad`）。阅读方式：`全文` = 用 Read/cat 完整读完；`分段` = 用 Read 按 offset/limit 覆盖全文；`检索` = 仅针对关键符号 rg/head/sed 取样。行数为 `wc -l` 实测。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/main.zig` | 404 | 全文 | 入口/状态机/主循环 | ① 渲染循环在主线程、`updateLoop` 作为 Job 跑在工作线程，33.3ms 预算；② `GameState` tagged union + `inline for` 编译期分发；③ 唯一测试 `Game.init()` 参数不匹配 | `main.zig:64-80, 219-239, 274-394, 398-404` |
| `src/loop.zig` | 204 | 全文 | 任务调度/并发 | ① `Job(ResultType)` 闭包包装 + 1µs 轮询 `get()`；② 线程数 `floorPowerOfTwo(CPU)`、8→50ms 退避；③ `events` 非原子、每任务堆分配 | `loop.zig:12-130, 139, 152-204` |
| `src/simulation/planet.zig` | 1654 | 分段（1-600/600-1160/1160-1654） | 行星数据/气候/水体/风/植被/并行/上传/存档辅助 | ① 测地 icosphere + `[6]u32` 邻居表；② 温度/水/水汽/风/植被完整公式链与双缓冲 swap；③ `@Vector` SIMD、comptime Tetens LUT、分块 Job、跨块写竞争、OpenCL 死代码 | `planet.zig:96-188, 204-232, 258-276, 702-1184, 1249-1282, 1454-1629` |
| `src/simulation/life.zig` | 232 | 全文 | 实体/AI | ① 单物种兔子 FSM（wander/go_to_point/gestation）；② 阈值表（饥饿/温度/求偶/妊娠/死亡）；③ 持锁重入与 `orderedRemove` 隐患 | `life.zig:16-50, 72-231` |
| `src/simulation/simulation.cl` | 87 | 全文 | OpenCL 后端（关闭） | ① 内核已过期：`const int temp`、`waterLevel = 0`、无温室项；② 结构与 Zig 侧 `SimulationOptions` 不一致 | `simulation.cl:7-15, 35-38, 75-84` |
| `src/states/play.zig` | 1144 | 全文 | 主玩法/渲染/工具/UI/存档 | ① 7 工具 + 5 数据视图；② HDR FBO→高光→4 次 Bloom→大气后处理→NanoVG UI；③ `saveGame` 写 `saves/abc` JSON+原始 f32、无读档、`deinit` 漏释放 | `play.zig:87-99, 242-603, 607-720, 838-1071, 1073-1137, 1139-1143` |
| `src/states/main_menu.zig` | 227 | 全文 | 主菜单 | ① n=7/8 生成 + `big-earth.png` 贴图；② 按鼠标视差与时间旋转；③ Load/Settings 空回调 | `main_menu.zig:35-64, 66-162, 189-199` |
| `src/states/game_intro.zig` | 91 | 全文 | 开场演出 | ① 3 秒淡入 + 点击淡出→`PlayState`；② 纯 NanoVG 文本状态机 | `game_intro.zig:42-85` |
| `src/states/splash_screen.zig` | 63 | 全文 | 启动画面 | ① 14 秒 Logo 淡入淡出；② Debug 模式跳过 | `splash_screen.zig:10-33`；`main.zig:358-364` |
| `src/renderer.zig` | 498 | 全文 | 渲染基础设施 | ① 6 组 `@embedFile` 着色器 + F3 热重载；② RGB16F×2 + FLOAT 深度 FBO；③ `Texture.deinit` 为空 TODO | `renderer.zig:32-116, 249-290, 331-432, 434-498` |
| `src/ui.zig` | 208 | 全文 | 即时 UI | ① 名称键控 `UiComponentState`；② 按钮“悬停+抬起”判定；③ 不消费输入、哈希查表回写 | `ui.zig:10-30, 32-105, 140-208` |
| `src/utils.zig` | 306 | 全文 | 网格/数学 | ① 二十面体细分与边中点去重；② 8 卦限 EBO 拆分；③ `deinit` 不删 GL 对象 | `utils.zig:7-24, 66-195, 197-200, 271-306` |
| `src/perlin.zig` | 92 | 全文 | 噪声 | ① 经典 Improved Perlin 3D 移植；② 3 层域扭曲 `noise()`；③ `setSeed` 重排置换表 | `perlin.zig:14-67, 84-92` |
| `src/ObjLoader.zig` | 161 | 全文 | 资产加载 | ① 手写 OBJ 解析（仅三角形）；② 满载顶点进 VBO，属性 3+3+2 | `ObjLoader.zig:43-161` |
| `src/audio.zig` | 170 | 全文 | 音频 | ① miniaudio 引擎；② 随机曲目 + 15–30s 静音间隔 + 淡出 | `audio.zig:9-170` |
| `src/tracy_allocator.zig` | 50 | 全文 | 剖析 | ① Zig Allocator vtable 包装 Tracy alloc/free | `tracy_allocator.zig:5-50` |
| `src/vendor/tracy.zig` | 529 | 检索（head 40 行） | 剖析 | ① 编译期 `tracy_enabled` 切换 full/stub；② `usingnamespace` 零开销桩 | `vendor/tracy.zig:5-33` |
| `src/shaders/terrain.vs` | 41 | 全文 | 地形顶点 | ① 属性 0–4：pos/normal/extra/water/veg；② 切线基硬编码 | `terrain.vs:1-41` |
| `src/shaders/terrain.fs` | 158 | 全文 | 地形片元 | ① 视差+三平面法线+白化混合；② 冰盖/水深高光/选中高亮；③ 5 种显示模式 | `terrain.fs:28-62, 76-153` |
| `src/shaders/clouds.fs` | 39 | 全文 | 水面/云 | ① 用 `waterNormalMap` 滚动法线；② `alpha = 1-exp(-waterElevation*4)` | `clouds.fs:1-39` |
| `src/shaders/clouds.vs` | 18 | 全文 | 水面顶点 | ① 仅 `aPos`+`aWaterElevation` 两属性；② 法线取归一化位置 | `clouds.vs:1-18` |
| `src/shaders/postprocess.fs` | 243 | 全文 | 后处理/大气 | ① 高光提取与 5 抽头模糊；② 10 点光学深度+入射散射；③ 曝光色调映射 | `postprocess.fs:32-104, 112-162, 164-243` |
| `src/shaders/entity.fs` | 17 | 全文 | 实体 | ① 白模环境+漫反射，无贴图 | `entity.fs:1-17` |
| `src/shaders/sun.fs` | 13 | 全文 | 太阳 | ① 固定输出 `(10,9,8)`，TODO 按温度上色 | `sun.fs:9-11` |
| `src/shaders/skybox.fs` | 10 | 全文 | 天空盒 | ① 直接采样立方体贴图 | `skybox.fs:1-10` |
| `build.zig` | 118 | 全文 | 构建 | ① 模块化 GL/nanovg/zalgebra/zigimg/mach_glfw；② Tracy 可选（Debug 默认）；③ 测试步骤链接同一套依赖 | `build.zig:4-50, 53-88, 101-117` |
| `build.zig.zon` / `zigmod.yml` / `zigmod.lock` | 22 / 30 / 12 | 全文 | 依赖/构建 | ① zon 声明 zalgebra/zigimg/mach_glfw 固定 commit；② zigmod 旧系统残留 | `build.zig.zon:1-22`；`zigmod.yml:1-30` |
| `deps.zig` | 131 | 检索（head 40 行） | 旧构建 | ① zigmod 生成器产物，`build.zig` 未引用 | `deps.zig:1-40` |
| `deps/gl3v3.zig` | 5053 | 检索（head 30 行） | OpenGL 绑定 | ① 由 zig-opengl 对 `gl.xml` 生成，Public Domain/WTFPL/CC0；② GL 3.3 core | `deps/gl3v3.zig:1-22` |
| `README.md` / `assets/CREDITS.txt` | 7KB / 546B | 全文 | 文档/资产 | ① 宣称 SimEarth 启发与 civilizations（源码未实现）；② 音乐为 CC-BY 曲目 | `README.md:1-27`；`assets/CREDITS.txt:1-12` |

## 覆盖小结

- 全文精读核心文件：`main.zig`、`loop.zig`、`planet.zig`（分段覆盖全文）、`life.zig`、`play.zig`、`utils.zig`、`perlin.zig`、`renderer.zig`、`ui.zig`、`audio.zig`、`main_menu.zig`、`game_intro.zig`、`splash_screen.zig`、`ObjLoader.zig`、`simulation.cl`、`tracy_allocator.zig`、`build.zig`、全部 6 组着色器主要片段 → 共 **20+ 个核心文件全文**，超过 tier-2 ≥12 要求。
- 检索/局部读取：`vendor/tracy.zig`（head 40）、`deps.zig`（head 40）、`deps/gl3v3.zig`（head 30）、`deps/nanovg`（初始化函数签名）。

## 未读文件与原因

- `deps/nanovg/**`（约 5000 行 Zig + C）：第三方 NanoVG 移植与示例，属通用 UI 库，与项目模拟逻辑无关；只确认了 `nvg.gl.init` 与 `vg.init` 入口。
- `deps/tracy-0.8.2/**`（大量 `.h/.hpp/.cpp`，仓库 C/C++ 文件主要来源）：第三方性能剖析器源码；只读了 `src/vendor/tracy.zig` 的 Zig 封装层。
- `deps/miniaudio.c/.h`（约 10 万行单文件音频库）：第三方库，仅通过 `src/audio.zig` 的 `@cImport` 使用。
- `deps/CL/*` 与 `deps/OpenCL.def`：OpenCL 头文件/导入库，且 `USE_OPENCL = false`。
- `deps/gl3v3.zig` 其余 5000 余行：生成式 GL 绑定，只核对生成头与调用方式。
- `assets-src/*.svg`、`.vscode/`、`*.png/mp3/ttf/obj` 等二进制或素材文件：非代码，未逐个打开。
- 未运行/编译仓库（纪律禁止），因此测试可编译性、死锁、竞态等为静态 [推断]。
