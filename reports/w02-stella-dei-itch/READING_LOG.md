# w02-stella-dei-itch 阅读日志（READING_LOG）

> 逐页登记：所有抓取到的页面/API 快照与源码只读快照均已阅读。路径相对 `web_refs/w02-stella-dei-itch/`（页面）与本目录（报告）。抓取时间 2026-12-17。

## 一、itch.io 页面（全部 6 页，均 200）

| 文件 | 标题/内容 | 阅读结论（1–2 句） |
|---|---|---|
| `page-1.html/.txt` | Stella Dei 主页：简介、Create/Make life/Destroy、元信息、下载、devlog 列表 | 定位 SimEarth 启发的 3D 上帝沙盒；GPL-3.0；0.2.0 包 65 MB（Win）/67 MB（Linux）；标签 3D/Evolution/God Game/planet/Sandbox/Singleplayer/Space；作者自述 “highly experimental prototype” |
| `page-2.html/.txt` | Devlog 索引（4 篇） | 确认全部日志即 4 篇：Mechanics Pt.1/Pt.2（2022-06-11）、0.1.1（2022-06-28）、0.2.0（2023-02-18） |
| `page-3.html/.txt` | Mechanics of the World, Pt. 1 | 关键设计自述：SimEarth 情结、ico-sphere 选型、UV 球/斐波那契格点取舍、六邻域扩散、`sendWater`、假水→真水、无 Navier-Stokes、任意单位→SI |
| `page-4.html/.txt` | Mechanics of the World, Pt. 2 | 关键公式：Fourier 定律 1D 化与逐步量纲推导、Stefan-Boltzmann、km 单位、半径可调 5000 km、3D Perlin、法线、高度 ×10、7 steps 约 41,000 点（与源码计数口径冲突）、Navier-Stokes 推迟、9 steps 幻灯片 |
| `page-5.html/.txt` | Stella Dei 0.1.1 更新日志 | 工具图标、水汽、风（待重做）、植被需雨、法线贴图、海平面随机 ±5 km、湿度着色图 |
| `page-6.html/.txt` | Stella Dei 0.2.0 更新日志 | UI 从 Nuklear 换 NanoVG、大气/HDR/bloom/F11、O2/CO2/N2、植被随日照变色、fBm 地形、删 1000 km 水塔 bug、修自转 bug |

## 二、GitHub 官方仓库与 API 快照

| 文件 | 内容 | 阅读结论 |
|---|---|---|
| `page-7.html` | GitHub 仓库主页 HTML（234 KB） | 仅作存在性/默认分支确认，正文信息以 README 与 API 为准；未发现额外文档 |
| `page-8.md` | README（master） | 定位“create and maintain life, civilizations”；依赖 Zig `2024.5.0-mach`（0.13.0-dev.351+64ef45eb0）；`zig build`、`-Dtarget=native-windows -Dcpu=x86_64_v2 -Doptimize=ReleaseSafe`；clone 地址误写 PixelGuys |
| `page-8b.md` | README（main）404 | 佐证默认分支为 `master` |
| `page-9.json` | Repo API | Zig、GPL-3.0、created 2021-10-26、pushed 2024-11-09、48 star、1 fork、7 open issues、has_wiki=true、size 102909 KB |
| `page-10.html` | Homepage（bwsecondary.ddns.net/stella-dei）404 | 0 字节，已失效；如实记录 |
| `page-11-tree.json` | 递归 Git tree | 619 项（527 blob、92 tree）；`src/` 29 文件 275 KB；列出 `src/simulation/planet.zig` 78,983 B、`play.zig` 51,652 B 等；assets 含音乐 6 个 mp3、big-earth.png、兔子 obj |
| `page-12-commits.json` | 最近 30 次提交 | HEAD `006940ad` 2024-11-08 “update zalgebra”；0.2.0 后提交：温室效应（2023-03-20）、近似温度模拟（2023-03-26）、CPU 优化、修蒸发/沸腾/雪、加窗口/音乐、Zig 升级 |
| `page-13-releases.json` | Releases | 仅 1 个 release：`0.2.0`，2023-02-18，无附件（下载走 itch） |
| `page-14-branches.json` | 分支 | `master` 与 `rewrite` 指向同一 commit `006940ad6b`；无活跃并行开发分支 |
| `page-15-issues.json` | 全部 7 条 open issue | #1 Add life（原核/真核、营养物、蓝藻产氧）；#2 Atmosphere varied gases（O2/CO2/H2O 分层球壳、气压可视化、Clouds?）；#3 Actually agree with physics（清单，水物理未勾）；#4 history button；#5 Planet.upload 移 geometry shader；#6 陨石（撞击坑、硫、厚大气拦截）；#7 每 6 tile 共享 1 个空气数据点省 6 倍 |
| `page-16-wiki.html` | Wiki | 重定向到仓库主页，无 wiki 内容；`git ls-remote *.wiki.git` 无 ref |
| `page-17-commits2.json` | 更早 100 条提交（2022） | 2022-04-10 改名 Stella Dei 并重构；4-12 邻居预计算约 1 ms；5-08 替换 `std.math.exp`；5-21 OpenCL 温度内核；5-29 切 Navier-Stokes→6-04 回退；6-11..15 海平面/水汽/蒸发/deluge/风 |

## 三、外部搜索与失败抓取（如实登记）

| 文件 | 内容 | 处理 |
|---|---|---|
| `page-18-search.html` | DuckDuckGo “Stella Dei zig zenith391” 结果 | 仅发现官方 itch/GitHub、itch 更新动态（0.1.1 加平台与 2 个上传）、Reddit 帖标题；未 NEW 到其他实质文章 |
| `page-19-reddit.json` | Reddit JSON 403 Blocked | 未采信 |
| `page-20-search2.html` | DuckDuckGo 第二组关键词 | 结果仅官方来源 + Reddit + purchase 页 |
| `page-21-reddit-old.json` | old.reddit 返回欢迎/登录页 | 无帖子正文，未采信 |

## 四、源码只读快照（GitHub raw，master@006940ad）

| 文件 | 阅读程度 | 关键点 |
|---|---|---|
| `page-src-build.zig` | 全文 118 行 | GL 模块 `deps/gl3v3.zig`、NanoVG 模块、zalgebra/zigimg/mach_glfw 依赖、miniaudio C 编译、Tracy 可选、test step |
| `page-src-build.zig.zon` | 全文 19 行 | version 0.2.0；3 个依赖包及 hash |
| `page-src-deps.zig` | 全文 131 行 | 旧 zigmod 清单残留（min Zig 0.10.0-dev） |
| `page-src-src_main.zig` | 全文 404 行 | 四状态 union + 编译期分发；GL 4.0→3.3 回退；F11 全屏；`updateLoop` 33 ms 节流与 `dt` 平滑；Windows 崩溃弹窗；主循环渲染/交换缓冲 |
| `page-src-src_loop.zig` | 全文 204 行 | `Job(T)`、任务栈互斥锁、线程数 floorPowerOfTwo(CPU)、退避睡眠 8→50 ms、`events` 计数结束线程池 |
| `page-src-src_simulation_planet.zig` | 全文 1654 行 | `USE_OPENCL=false`；`Planet` 全部场与单位；`generate`（半径/海平面/噪声/大气质量）；`loadFromImage`；`computeNormal`；`upload`（高度 ×10、水壳、显示模式）；`computeHeatCapacity`；`simulateTemperature`（精确/近似两档、温室拟合）；`simulateWater`（SIMD 蒸发/分水/降雨/Coriolis 风）；分压/饱和水汽压/湿度；`simulateVegetation`；`simulate` 调度；`saveGame` 不在本文件 |
| `page-src-src_simulation_life.zig` | 全文 232 行 | `Lifeform`/`Genome`/`State`；`aiStep` 全部规则与常数；`addLifeform` 加锁追加 |
| `page-src-src_simulation_simulation.cl` | 全文 87 行 | 温度内核：512 点/work-item、`int temp` 截断、`waterLevel=0`、无温室项，与 CPU 版不同步 |
| `page-src-src_states_play.zig` | 全文 1144 行 | `GameTool`；`PlayState` 字段（solarConstant=1361、planetRotationTime=86400、timeScale=6h/s）；工具效果；`simulate` 调用与 `gameTime` 推进；键位 F3/F5/F6/空格/小键盘；相机；点选；HUD/调试信息；太阳常数面板；`saveGame`（saves/abc + metadata.json + planet.dat） |
| `page-src-src_states_main_menu.zig` | 全文 227 行 | 展示行星 8 次细分（Debug 7）；`big-earth.png` 加载；New Planet→GameIntro；Load/Settings 空壳；Exit |
| `page-src-src_states_game_intro.zig` | 全文 91 行 | 开场文字 3 秒淡入、点击淡出、进 PlayState |
| `page-src-src_renderer.zig` | 结构+符号扫描 | 6 个 shader program、Framebuffer、Texture/TextureCache、ShaderProgram uniform 封装、reloadShaders |
| `page-src-src_ui.zig` | 前 80 行 + 符号 | `UiComponentState`（Button/ToolButton/Label/Window）；立即模式 `button` 悬停/按下状态缓存 |
| `page-src-src_perlin.zig` | 全文 92 行 | Ken Perlin Improved Noise 的 Zig 移植；fBm（G=0.5，4 octaves）；`noise` 域扭曲；`setSeed` |
| `page-src-src_utils.zig` | 全文 306 行 | `IcosphereMesh.generate`（细分、八分区 VAO/EBO）；`CubeMesh`；`getWavelengthColor` |
| `page-src-src_audio.zig` | 未精读（170 行） | 仅在 play.zig/main.zig 中确认接口：`AudioSubsystem`、`SoundTrack`、`playSoundTrack`、`setMusicVolume` |
| `page-src-src_ObjLoader.zig` | 未精读（161 行） | 仅在 life.zig 中确认接口：`readObjFromFile` 加载 rabbit.obj |
| `page-src-src_shaders_terrain.fs` | 全文 158 行 | 地表颜色、噪声立方体、三平面法线+视差、水阈值/冰/高光、选中高亮、5 种显示模式着色 |
| `page-src-src_shaders_terrain.vs` | 未精读（41 行） | 与 planet.zig 的顶点属性布局对应 |
| `page-src-src_shaders_postprocess.fs` | 前 110 行 + uniform/main 扫描 | 射线-球求交、密度衰减 4.0、10 步光学深度、10 步 in-scatter、bloom 合成、色调映射 |
| `page-src-src_shaders_clouds.fs` | 全文 39 行 | 海/云壳法线滚动、浅深蓝混合、alpha 随水深 |
| `page-src-src_shaders_clouds.vs` | 未精读（18 行） | 透传 normal/waterElevation/worldPosition |

## 五、未覆盖/未读说明

- 未读源码：`src/audio.zig`、`src/ObjLoader.zig`、`src/tracy_allocator.zig`、`src/vendor/tracy.zig`、`src/states/splash_screen.zig`、`src/shaders/{entity,skybox,sun}.{vs,fs}`、`src/shaders/terrain.vs`、`clouds.vs`，以及 `deps/` 全部第三方代码。原因：与模拟/设计结论无关或为第三方库。
- 未获取：Homepage 404、Wiki 空、Reddit 403/欢迎页、Discord 需登录；未检查 itch 0.2.0 可执行包本体。
- 未运行/编译：`zig build`、`zig build test`、游戏本体均未执行。
