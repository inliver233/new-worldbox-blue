# 35-dfhack 深度调研报告：DFHack（矮人要塞内存访问库与插件工具集）

> 说明：本报告只读分析 `repos/35-dfhack` 及其只读子模块 `library/xml`（df-structures）与 `scripts`（DFHack/scripts）。行号基于当前工作树，标注 [推断]/[归纳]/[观察] 的段落为分析判断而非源码自述。简要结论见 `reports/35-dfhack/SUMMARY.md`，字段表/常量表/伪代码/锚点索引见 `reports/35-dfhack/APPENDIX.md`。

## 0. 元信息与仓库速览

- 项目：DFHack（项目 ID `35-dfhack`），来源 `https://github.com/DFHack/dfhack`，本地路径 `repos/35-dfhack`。
- commit：`1f5f5ba112b2c5ef218a3d62c789adb16f88541e`，提交时间 `2026-12-16T13:19:52-06:00`（`git log -1`）。
- 许可证：Zlib 为主，部分 MIT/BSD 组件（`LICENSE.rst:10-16`）；部分图形资源来自原版 DF 素材（`LICENSE.rst:17-18`）。
- 规模（实测 `find`/`du`，含只读子模块工作树）：2389 个文件；扩展名统计为 Lua 681、reStructuredText 498、C++ 源码 232、头文件 212、XML 130（另有 100 个 `.dfstock` 等数据文件）。目录体积：`library/` 8.6MB、`scripts/` 7.3MB、`plugins/` 4.8MB、`depends/` 4.0MB、`docs/` 2.8MB、`data/` 0.97MB。不含子模块的基底仓库约 1372 文件、14MB（与任务书给定规模一致）。
- 语言与形态：C++17 风格核心库（`library/`，约 3.4 万行）+ 53 个 C++ 插件（`plugins/*.cpp` 合计约 5.4 万行）+ 442 个 Lua 脚本（`scripts/**/*.lua`）+ 53 个 Lua 插件包装（`plugins/lua/*.lua`）；文档 498 个 rst，具独立 Sphinx 站（`conf.py`、`docs/`）。
- 维护状态：活跃。最近提交为 2026-12，文档与 XML 已覆盖 DF v50/v53 的 `g_src` 开源部分（`docs/dev/g_src-notes.rst:1-15`），并含 2026-01 的 VTune 性能计划（`docs/dev/performance-plan.rst:3-7`）。仓库根 `AGENTS.md:1-4` 明示“仓库内有未维护插件，不要直接当范例”，提示其历史包袱。
- 一句话定位：DFHack 是 Dwarf Fortress 的**进程内**内存访问、结构化反射与修改框架：借助 DF 官方开放的 `dfhooks` 加载钩子、vtable 方法拦截、XML 描述的数据结构代码生成与嵌入式 Lua 5.3，向脚本、插件与远程客户端暴露“读取/修改游戏内部状态”的统一接口（`README.md:8-9`，`docs/dev/Dev-intro.rst:36-50`）。

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标

原版 DF 是闭源单机模拟游戏，没有 Mod API 可以访问实体、地图、工作队列等运行时对象。DFHack 的目标是把“黑盒模拟器的内部数据与虚拟方法”变成可编程表面，同时让工具开发者尽量不碰裸地址：

1. **直接进程内访问**：DFHack 作为动态库加载进 DF 进程，按 DF 的内存布局直接读写对象，而不是像 Dwarf Therapist 那样跨进程读内存或像调试器那样暴力搜索（`docs/dev/Structures-intro.rst:5-14`；`library/xml/README.md` 同段说明）。
2. **结构描述与代码生成**：用 XML（df-structures）描述全部已知 C++ 结构布局，构建时生成 C++ 头文件与 Lua 反射元数据，运行时只保留“全局变量地址/虚表地址”表（`symbols.xml`），从而在 DF 小版本变化时尽量少重编（`docs/dev/Structures-intro.rst:5-22`）。
3. **双形态扩展**：C++ 插件（可注册命令、启用/禁用、onupdate、状态回调、RPC 方法、Lua 函数/事件、vmethod 拦截）与 Lua 脚本（在核心 `lua_State` 上以“命令”形态运行），两者共享同一套 `df.*` 反射树和 `dfhack.*` 模块 API（`docs/dev/Lua API.rst:1-25`，`library/LuaApi.cpp:4793-4824`）。
4. **协作式线程安全**：DF 本身是“模拟线程 + 渲染线程”双线程结构，DFHack 用 `CoreSuspender` 把模拟线程每帧停在固定点，让控制台线程、RPC 线程与插件线程安全进入（`docs/dev/CoreSuspender.rst:15-40`，`library/include/Core.h:385-520`）。
5. **最小侵入的钩子面**：优先用 DF 官方 `dfhooks` 导出点 + vtable 方法替换（interpose）来注入，而不是改二进制；二进制补丁 `binpatch` 被标注为遗留手段（`docs/dev/Binpatches.rst:12-16`）。

### 1.2 顶层模块图与目录职责

下面是根据 `library/Hooks.cpp`、`library/Core.cpp`、`docs/dev/Dev-intro.rst:36-100` 与 `docs/dev/g_src-notes.rst:260-320` 归纳的运行时结构：

```
┌──────────────────────────── Dwarf Fortress 进程 ────────────────────────────┐
│ 主/渲染线程 (SDL 事件、display)          模拟线程 (enablerst::async_loop)      │
│   eventLoop_SDL → do_frame()              mainloop() [闭源模拟+UI]            │
│      │  dfhooks_sdl_event / sdl_loop          │ 每轮迭代调用 hooks_update()     │
│      │  dfhooks_init / shutdown               ▼                               │
│      └──────────────► libdfhooks (链加载器，按 dfhooks_priority 分发) ◄──┐    │
│                                   │                                      │    │
│                         dfhooks_dfhack.dll (library/Hooks.cpp)           │    │
│                           dfhooks_init / preinit / update / prerender    │    │
│                                   ▼                                      │    │
│   ┌─────────────────────── DFHack::Core（单例，Core.h:149） ────────────┐  │    │
│   │ 状态机循环：Update() → doUpdate() → [状态变化检测/保存触发]          │  │    │
│   │           → onUpdate() → EventManager→Buildings→Plugins→Lua 定时器   │  │    │
│   │           → CoreWakeup.wait(toolCount == 0) 让出给 CoreSuspender    │  │    │
│   │ 子部件：Console（IO 线程）、HotkeyManager、PerfCounters、Lua State  │  │    │
│   └───────┬───────────────┬───────────────┬────────────────┬───────────┘  │    │
│           ▼               ▼               ▼                ▼              │    │
│   PluginManager     Lua 核心上下文      RemoteServer      EventManager      │    │
│   (dlopen 插件,     (dfhack.* + df.*    (protobuf/TCP,    (15 类事件轮询)   │    │
│    onupdate/RPC)     反射/超时/onState)  dfhack-run)                        │    │
│           │               │               │                │              │    │
│           └──────┬────────┴───────┬───────┴────────────────┘              │    │
│                  ▼                ▼                                       │    │
│      Modules（Maps/Units/Buildings/Items/Job/Gui/Screen/MapCache/         │    │
│      Persistence/World/Materials/Translation/…）—— 无状态门面 + 缓存         │    │
│                  ▼                                                        │    │
│      df::* 结构体与 df::global::*（由 library/xml/*.xml 经 codegen.pl 生成）  │    │
│                  ▼                                                        │    │
│      VersionInfo（symbols.xml 的 Addresses/VTables，运行时按 MD5/PE 匹配）    │    │
└───────────────────────────────────────────────────────────────────────────┘
   plugins/*.cpp + plugins/lua/*.lua（工具）   scripts/**/*.lua（命令）   docs（工具文档）
```

目录职责表（均可在仓库根直接验证）：

| 目录/文件 | 职责 | 关键证据 |
|---|---|---|
| `library/` | C++ 核心库：Core、插件管理、Lua 绑定、事件、模块 | `library/Core.cpp`（2218 行）、`library/LuaApi.cpp`（4824 行）、`library/PluginManager.cpp`（1229 行） |
| `library/modules/` | 30 个功能模块：地图、单位、建筑、物品、工作、GUI、屏幕、持久化、远程等 | `library/modules/Gui.cpp` 3058 行、`Units.cpp` 2570、`Items.cpp` 2095、`Maps.cpp` 1928、`Buildings.cpp` 1742、`EventManager.cpp` 1560、`MapCache.cpp` 1466、`Screen.cpp` 1262 |
| `library/lua/` | 随核心分发的 Lua 支撑库：`dfhack.lua`、`gui.lua`、`helpdb.lua`、`script-manager.lua`、`repeat-util.lua`、JSON、argparse 等 | `library/lua/dfhack.lua` 1280+ 行；`library/lua/gui.lua` 1400 行 |
| `library/xml/`（子模块 df-structures） | 130 个 XML（约 6.5 万行）描述 DF 类型与全局符号；Perl `codegen.pl` 生成 C++/Lua 元数据 | `library/xml/codegen.pl:1-90`、`library/xml/df.block.xml`、`df.world.xml`、`df.unit.xml` |
| `library/proto/`、`plugins/proto/` | Google protobuf 远程协议（`CoreProtocol.proto`、示例） | `library/proto/CoreProtocol.proto:1-92` |
| `plugins/` | C++ 插件与部分 Lua 包装（工具本体）；约 100 个 `.cpp` | `plugins/eventful.cpp`、`overlay.cpp`、`timestream.cpp`、`remotefortressreader/` |
| `plugins/lua/` | 与 C++ 插件同名的 Lua 模块/事件桥接 | `plugins/lua/eventful.lua`、`plugins/lua/overlay.lua` |
| `scripts/`（子模块 DFHack/scripts） | 442 个用户级 Lua 命令（`gui/`71 个、`modtools/`30 个、`internal/` 等） | `scripts/gui/`, `scripts/modtools/`, `scripts/AGENTS.md` |
| `data/` | 默认配置模板与数据：`dfhack-config/`、默认 `.init` 脚本、蓝图、命令统计 | `data/dfhack-config/init/default.dfhack.init`、`data/init/dfhack.default.init` |
| `docs/` | Sphinx 文档源：工具文档、Lua API、开发指南、NEWS | `docs/dev/Lua API.rst`、`docs/dev/g_src-notes.rst`、`docs/Tools.rst` |

### 1.3 模块依赖方向与入口

- **入口点**是 `Hooks.cpp` 导出的 8 个 C 符号：`dfhooks_preinit`、`dfhooks_init`、`dfhooks_shutdown`、`dfhooks_update`、`dfhooks_prerender`、`dfhooks_sdl_event`、`dfhooks_sdl_loop`、`dfhooks_ncurses_key`（`library/include/Hooks.h:29-36`，实现见 `library/Hooks.cpp:43-129`），并声明优先级 `dfhooks_priority = 100`（`library/Hooks.cpp:19`）。它们只做转发：`dfhooks_init` 构造全局唯一 `DFHack::Core` 并调用 `InitMainThread`（`Hooks.cpp:50-77`），`dfhooks_update` 调用 `core_instance->Update()`（`Hooks.cpp:88-93`）。
- **Core 生命周期分两段**：`InitMainThread(path)` 运行在主/渲染线程，记录 `df_render_thread`、绑定 SDL、加载 `symbols.xml` 识别 DF 版本、校验关键全局结构体大小（`Core.cpp:1089-1263`）；`InitSimulationThread()` 首次在模拟线程的 `Update()` 里执行，初始化控制台、配置目录、Lua 核心状态、纹理、插件管理器、TCP 监听与 IO 线程（`Core.cpp:1265-1507`）。
- **依赖方向**：`plugins` → `library` 头文件与 `df/*` 生成头；`library` 不依赖任何具体插件（通过 `PluginManager` 的符号查找与函数指针表解耦，`library/include/PluginManager.h:244-262`）；`scripts` 只依赖 `dfhack.*` Lua API；`library/xml` 只作为构建期输入。模块（`library/modules/*`）一律是无单例的命名空间函数，直接读写 `df::global::world` 等全局对象，状态以文件级 static 缓存存在（如 `Buildings.cpp:415-417` 的 `corner1/corner2/locationToBuilding`）。
- **一次典型运行的数据流**：DF 模拟线程完成一帧 `mainloop()` → `enablerst::async_loop` 调 `hooks_update()` → `Core::Update()` → `doUpdate()` 做状态迁移（读 `world->world_data`、`world->map.block_index`、顶层 `viewscreen`、`pause_state`）并触发 `onStateChange` → `onUpdate()` 依次跑 `EventManager::manageEvents`（轮询生成单位死亡/工作完成等事件）、插件 `plugin_onupdate`、Lua 定时器回调 → 之后模拟线程在 `CoreWakeup.wait` 让出，等待控制台线程/RPC 线程通过 `CoreSuspender` 执行命令 → 玩家在控制台敲入 `autolabor` 等命令时 `Core::runCommand` 经别名/插件/Lua 脚本分派执行，写入 DF 内存 → 下一帧 DF 自身模拟与渲染读取这些改动（`Core.cpp:1519-1703`、`Core.cpp:715-867`、`docs/dev/g_src-notes.rst:196-320`）。

### 1.4 本章关键发现

1. **不是 Mod API，而是“进程内 ABI 劫持 + 官方钩子”的混合体**：DFHack 依赖 DF Linux 包附带的 `g_src` 开源部分提供的 `dfhooks` 分发点（`docs/dev/g_src-notes.rst:260-290`），再用 vtable 替换拿到闭源侧对象上的虚方法入口；`binpatch` 只是遗留能力。
2. **符号地址与结构布局分离**：布局在编译期固化进 `df::world` 等 C++ 类型，绝对地址/虚表地址放在运行时 `symbols.xml`（`VersionInfo::Addresses/VTables`，`library/include/VersionInfo.h:31-40`），因此新增/修复全局地址无需重编 DFHack（`docs/dev/Structures-intro.rst:15-22`）。
3. **单例 Core 是有意设计**：`Core.h:146-148` 注释说明 Core 与 SDL 调用强绑定、跟踪 DF 全局状态，不应有多实例。

## 2. 核心模拟循环与时间调度

DFHack 不拥有主循环，它寄生在 DF 的双线程循环上；因此本章先还原 DF 的循环（依据 `docs/dev/g_src-notes.rst` 对 `g_src/enabler.cpp` 的逐行梳理，并由 `library/Core.cpp` 的调用点交叉验证），再说明 DFHack 在循环中的插入点、调度器与时间常量。

### 2.1 DF 侧主循环：双线程 + 三个通道

`docs/dev/g_src-notes.rst:118-168` 记录（参考 DF 53.16 Linux Classic 的 `g_src`）：

- `main()`（`enabler.cpp:1270`）在**主线程**执行 `SDL_Init(SDL_INIT_TIMER)`，把自己登记为 `renderer_threadid`，再用 `SDL_CreateThread(call_loop, ...)` 创建**模拟线程**运行 `enablerst::async_loop()`（`enabler.cpp:1265-1268`、`746`）。
- 两个线程通过 `enablerst` 成员通道通信：`async_tobox : Chan<async_cmd>`（主→模拟：`pause`/`start`/`render`/`inc`/`set_fps`）、`async_frombox : Chan<async_msg>`（模拟→主：`quit`/`complete`/`set_fps`/`set_gfps`/`push_resize`/`pop_resize`/`reset_textures`/`show_message`）、`async_zoom : Chan<zoom_commands>`，外加 `async_fromcomplete` 二值信号量做确认（`g_src-notes.rst:146-167`）。
- 模拟线程每轮：先排空 `async_tobox`（暂停或没有帧预算时阻塞 `read`）；若未暂停且预算 `async_frames > 0`（`inc` 时累加并钳制到 `fps*3`），调用闭源的 `mainloop()`；随后**每一轮都调用 `hooks_update()`**（`g_src-notes.rst:169-195`）。
- 渲染线程每帧：`SDL_PollEvent` 循环（收到第一个事件会先把模拟线程 `pause_async_loop`，事件处理期间模拟线程停住），写鼠标状态，再 `unpause_async_loop()`，调用 `hooks_sdl_loop_fn()`，最后 `do_frame()` 把墙钟时间折算为 `outstanding_frames` 与 `outstanding_gframes`（后者上限 3），通过 `inc` 和 `render` 命令驱动模拟线程产生帧并等 `complete`，再 `display()`/`SDL_RenderPresent`（`g_src-notes.rst:196-229`）。
- 帧缓冲采用**双缓冲指针交换 + 协议同步**而非互斥锁：模拟线程在 `render` 命令里先 `renderer->swap_arrays()`，再 `render_things()` 写 `gps.screen`/`screentexpos`，发 `complete` 后主线程才 `display()` 读另一组缓冲（`g_src-notes.rst:230-249`）。文档同时列出若干“按协议不安全”的字段（`enabler.flag`、`simticks`、`gps.mouse_*` 等非原子跨线程读）。

**结论（对自研引擎的可见线索）**：DF 的帧节律是“墙钟累积 → 按目标 fps 发放模拟帧预算（上限 3 帧）→ 模拟线程按预算跑固定步长 `mainloop()` → 渲染线程按显示刷新取最新帧”。暂停不是停止一切，而是停 `mainloop()` 与 `render_things()`；渲染线程继续运行。渲染内容（屏幕缓冲区、viewport 数组）由模拟线程生成后通过双缓冲交给渲染线程，这解释了为什么 DFHack 的拦截点能按 `render`/`logic`/`feed` 三个虚方法切分。

### 2.2 DFHack 在循环中的插入点与每帧顺序

`dfhooks` 各回调在 `g_src` 中的位置与线程归属（`g_src-notes.rst:280-320`）与 `Hooks.cpp` 的实现一一对应：

| DF 调用点 | 导出符号 | 线程 | DFHack 端点 |
|---|---|---|---|
| `enabler.loop`，渲染器创建后、事件循环前 | `dfhooks_init` | 主/渲染 | `Core::InitMainThread`（`Hooks.cpp:50-77`） |
| `eventLoop_SDL` 退出后 | `dfhooks_shutdown` | 主/渲染 | `Core::Shutdown`（`Hooks.cpp:79-86`） |
| `async_loop` 每轮迭代（每次 `mainloop()` 后） | `dfhooks_update` | **模拟** | `Core::Update`（`Hooks.cpp:88-93`） |
| `render_things`，顶层 viewscreen `render()` 之前 | `dfhooks_prerender` | **模拟** | 目前仅 `Textures::flushDeleted()`（`Hooks.cpp:96-104`） |
| 每个 SDL 事件 | `dfhooks_sdl_event` | 主/渲染 | `Core::DFH_SDL_Event`，返回 true 可吞掉事件（`Hooks.cpp:106-112`） |
| 事件循环每轮、`do_frame` 之前 | `dfhooks_sdl_loop` | 主/渲染 | `Core::DFH_SDL_Loop`（`Hooks.cpp:114-122`） |

逐帧执行顺序（`library/Core.cpp`）：

1. `Core::Update()`（`Core.cpp:1631-1667`）：若未初始化则先 `InitSimulationThread()`；累计 `unpaused_ms`（`perf_counters.registerTick(start_ms)`，`1656-1657`），然后 `doUpdate(out)`，并用 `PerfCounters::incCounter` 记录 `total_update_ms`。
2. `doUpdate()`（`Core.cpp:1519-1629`）：
   - `Lua::Core::Reset(out, "DF code execution")` 检查共享 Lua 栈是否干净（`1533`）；
   - 沿 `df::global::gview->view.child` 找最顶层 viewscreen（`1536-1542`）；
   - 判断当前是否存档/读档界面（`strict_virtual_cast<viewscreen_savegamest>`、`viewscreen_export_regionst`、`viewscreen_game_cleanerst`、`viewscreen_loadgamest`，`1552-1556`）；
   - 若检测到手动保存、自动保存请求或进入保存界面，则触发插件保存回调 `plug_mgr->doSaveData(out)` 与 `Persistence::Internal::save(out)`（`1558-1565`）；
   - 读取 `world->world_data`（且 `regions` 非空才视作世界存在）与 `world->map.block_index` 指针，与上次记录比较，按“先卸载地图→世界卸载/加载→加载地图”的顺序派发 `SC_MAP_UNLOADED/SC_WORLD_UNLOADED/SC_WORLD_LOADED/SC_MAP_LOADED`（`1568-1606`）；
   - 顶层 viewscreen 变化派发 `SC_VIEWSCREEN_CHANGED`（`1608-1609`）；`World::ReadPauseState()` 变化派发 `SC_UNPAUSED/SC_PAUSED`（`1611-1615`）；
   - 调用 `onUpdate(out)`（`1619`），最后记录自动/手动保存请求与 `was_load_save` 防止重复触发（`1621-1626`）。
3. `onUpdate()`（`Core.cpp:1675-1703`）的固定顺序：
   - `Gui::clearFocusStringCache()`（`1677`，清空上一帧按 viewscreen 指针缓存的 focus 字符串）；
   - `EventManager::manageEvents(out)`（`1680`，轮询事件分发）；
   - 若 `buildings_do_onupdate` 为真，**每两帧一次**（`(++buildings_timer & 1)`）调用 `buildings_onUpdate`（`1684-1685`）；
   - `plug_mgr->OnUpdate(out)`（`1689`，按插件名遍历调用 `plugin_onupdate`）；
   - `Lua::Core::onUpdate(out)`（`1694`，推进 `frames`/`ticks` 两类 Lua 定时器）；
   - 若 `maxfps_override` 被设置（例如 `fastsaveload`），在尾部把 `enabler->flag.bits.maxfps` 强制置真（`1701-1702`）。
   每个阶段都用 `perf_counters.incCounter(...)` 单独计时（`1679-1695`）。
4. `Update()` 末尾执行 `CoreWakeup.wait(MainThread::suspend(), [this]{ return toolCount.load() == 0; })`（`Core.cpp:1662-1664`）：这是整个协作式锁协议的让出点。

### 2.3 时间基准、日历常量与“按 tick 取模”的分频更新

- **tick 与帧**：`world->frame_counter`（`temp_check_time`）是“tick 计数”，XML 注释写“每次按下 . 时加 1”（`library/xml/df.world.xml:717`），实际为每个未暂停模拟帧加 1；`cur_year_tick`（`season_count`）与 `cur_year_tick_advmode`（`precise_phase`）是游戏内时间（`df.game_v.xml:63-64`）。`PerfCounters::registerTick` 以真实毫秒计，只有未暂停时才累计到 `unpaused_ms`（`Core.h:120-124`、`Core.cpp:1656-1657`）。
- **日历换算**（`library/modules/World.cpp:115-156`）：
  - `ReadCurrentYear()` 读全局 `cur_year`；
  - `ReadCurrentTick()` 读 `cur_year_tick`（钳到 ≥0）；
  - `ReadCurrentMonth() = cur_year_tick / 1200 / 28`；`ReadCurrentDay() = (cur_year_tick / 1200) % 28 + 1`；
  - 即 **1200 tick = 1 天、28 天 = 1 月、12 月 = 403200 tick = 1 年**。该常量在 `EventManager.cpp:72`（`ticksPerYear = 403200`）、`timestream.cpp:135`（`TICKS_PER_YEAR = 403200`）、`Units.cpp:1451`（`year_ticks = 403200.0`）多处重复出现，说明 DF 内部该值尚未暴露为单一结构体常量。
- **Lua 定时器**（`library/LuaTools.cpp:1966-2166`）：
  - `dfhack.timeout(time, mode, callback)` 支持 `frames`、`ticks`、`days`、`months`、`years`（`timeout_modes`，`LuaTools.cpp:1976-1978`），换算系数为 days×1200、months×33600、years×403200（`2010-2020`）；
  - `frames` 模式入 `frame_timers`（按键 `frame_idx+delta`），其余入 `tick_timers`（按键 `world->frame_counter+delta`），两者都是 `std::multimap<int,int>`，回调存于 Lua registry 表中按自增 `id` 索引（`2022-2037`）；
  - 世界或地图卸载时 `cancel_timers(tick_timers)`（`LuaTools.cpp:2105-2127`），所以世界卸载后未触发的 ticks 级定时器被丢弃，且世界未加载时不能用这些模式创建定时器（`1997-2001`）；
  - `dfhack.timeout_until(tick, callback)` 直接以绝对 tick 入队（`2039-2069`）；`dfhack.timeout_active(id[, cb])` 可查询/替换/取消（`2071-2103`）；
  - 推进发生在 `Lua::Core::onUpdate`：先用 `++frame_idx` 跑 `frame_timers`，再用 `world->frame_counter` 跑 `tick_timers`（`2151-2166`）。
- **Lua 周期任务库** `repeat-util.lua`（58 行）在 `dfhack.timeout` 上封装 `scheduleEvery(name, time, timeUnits, func)`：回调执行后重排下一次，并用 `dfhack.internal.recordRepeatRuntime(name, now_ms)` 记入性能计数器；`SC_WORLD_UNLOADED` 时清空 `repeating` 表（`library/lua/repeat-util.lua:8-57`）。
- **客户端插件周期任务约定**：`plugins/examples/persistent_per_save_example.cpp:68-78` 建议周期插件用 `world->frame_counter - cycle_timestamp >= CYCLE_TICKS` 自检触发，并**挑选质数 tick 间隔（示例 1217，约一天）且避免与其他插件雷同**，以防多个工具在同一 tick 集中运行造成可感知掉帧。这是从真实项目经验沉淀的调度约定。

### 2.4 暂停、加速与“时间跳跃”

- **暂停判定**不只是 `pause_state` 全局：`World::ReadPauseState()`（`library/modules/World.cpp:59-107`）把多种 UI 模式都算作暂停——要塞模式下 `viewscreen_dwarfmodest::keyRepeat`（单步）、侧栏不在 `Default`/`Squads` 或处于 squad 指令模式、底部选材界面、多个弹窗/面板打开、`world->status.popups` 非空等。因此 DFHack 的“暂停”定义是“游戏时间不推进”而非“线程停转”。
- **绕过帧率限制**：`Core::setMaxfpsOverride(bool)` 配合 `onUpdate` 末尾强制 `enabler->flag.bits.maxfps = true`（`Core.h:180-183`、`Core.cpp:1697-1702`），用于 `fastsaveload` 等分阶段非交互界面在 `logic()` 里清掉该位后重新置位。
- **“加速”不是调高帧循环频率，而是改写 tick 计数与计数器**：`plugins/timestream.cpp` 在 `plugin_onupdate` 里每 tick 检查（`CYCLE_TICKS=1`，`timestream.cpp:81`、`249-253`），按 `unpaused_fps` 与目标 fps 计算应跳过的 tick 数：
  - `get_desired_timeskip(real_fps, target_fps) = target_fps/real_fps - 1`（`timestream.cpp:286-289`）；
  - 累加未消化的 `timeskip_deficit`，用 `clamp_timeskip` 限幅，再经 `clamp_coverage` 保证最近 `cur_year_tick % 50` 的 50 个槽位每 1000 tick 至少被扫到一次（`timestream.cpp:126-137`、`326-340`、`731-744`）；
  - 维护 `TICK_TRIGGERS` 表，确保不跳过 DF 有副作用的时间点（`timestream.cpp:100-116`）：`mod 10 == 0`（季节 tick；注释另记 0 mod 100 作物生长/怪诞情绪/小地图/腐烂，20 mod 100 建筑更新，40 mod 100 墓穴分配，80 mod 100 监禁更新，40 mod 1000 清理多余种子）、`mod 50 ∈ {25,35,45}`（25 与 45 为库存更新，35 为背包检查、35 mod 100 工作拍卖）、`mod 100 == 99`（新工作创建）；
  - 还维护 `birthday_triggers`（单位 `birth_time` 到下一个生日 tick 的密集序列）避免跳过生日（`timestream.cpp:120-158`）；
  - 真正“跳过”时执行：`*cur_year_tick += timeskip; *cur_year_tick_advmode += timeskip * 144;` 并调用 `adjust_units`、`adjust_activities`、`adjust_buildings`、`adjust_items` 按 `timeskip` 批量减/加各类倒计时（`timestream.cpp:749-755`，`adjust_units` 见 `490+`，`adjust_buildings` 见 `708-722`）。文档解释其思想是“所有动作都带计数器，每 tick 减 1，归零时动作生效”（`docs/plugins/timestream.rst` “Technical details” 段）。

这条证据链直接暴露了 DF 模拟循环的组织方式：**离散 tick + 每个实体/任务上的计数器（counters）递减 + 以 `cur_year_tick` 取模实现的分频全局扫描**。DFHack 的 `timestream` 能在不修改 DF 代码的情况下模拟“更快时钟”，前提正是它把全部可见的计数器都枚举出来做了补偿；它也反过来证明 DF 的调度不是中央事件队列，而是“每 tick 全局轮询 + 取模分片”。

### 2.5 本章关键发现

1. **协作式让出点每帧仅一个**：`Core::Update` 末尾的 `CoreWakeup.wait(...)`（`Core.cpp:1662-1664`）是模拟线程唯一主动让出核心锁的地方；任何外部线程的 `CoreSuspender` 最多等待一整帧，并在获取锁时停住模拟（`docs/dev/CoreSuspender.rst:320-340`）。
2. **事件检测是轮询而非回调**：`EventManager::manageEvents` 在每帧 `onUpdate` 的第一步运行（`Core.cpp:1680`）。`handlers[a]` 为空直接跳过；非 TICK 事件取所有监听者 `freq` 的**最小值**作为检查周期，用 `tick - eventLastTick[a] < eventFrequency` 节流（`EventManager.cpp:427-460`）。TICK 事件用 `multimap<int32_t, EventHandler> tickQueue` 按绝对帧号排序触发（`EventManager.cpp:66`、`82-100`、`463-490`）。
3. **时钟常量硬编码且分散**：1200/天、33600/月、403200/年分别出现在 `World.cpp:148-156`、`LuaTools.cpp:2010-2020`、`EventManager.cpp:72`、`timestream.cpp:135`；`cur_year_tick_advmode` 与 `cur_year_tick` 的比例 144（`timestream.cpp:750`）说明冒险模式另有更细的时间相。
4. **暂停语义复杂**：`ReadPauseState` 把大量 UI 弹窗状态纳入暂停（`World.cpp:59-107`），任何“在弹窗期间修改世界”的工具都必须以真实暂停判定为准。

## 3. 世界生成与环境模拟

DFHack 不执行世界生成，也不运行环境物理；它把 DF 的生成参数、地形/气候字段、区块数据结构和地图缓存以强类型方式暴露出来。理解这些字段的语义，等于从侧面读到 DF 世界生成的产物结构与数值范围。

### 3.1 世界生成的阶段机与拒绝采样

`df.region.xml:863-880` 的 `world_generatorst` 保存生成器运行状态：

- `state` 枚举（`df.region.xml:864-876`）按顺序列出阶段：`Initializing → PreparingElevation → SettingTemperature → RunningRivers → FormingLakesAndMinerals → GrowingVegetation → VerifyingTerrain → ImportingWildlife → RecountingLegends → Finalizing → Done`。这说明 DF 世界生成是**多阶段流水线 + 地形验收**：先生成高程与温度，再跑河流、湖泊与矿藏、植被，然后验证地形（`VerifyingTerrain`），不通过则记录拒绝原因并重试。
- 拒绝采样字段：`num_rejects`（重试次数）、`static-array skip_reject / reject_type`（按 `map_reject_type` 索引的跳过与上次拒绝原因，`df.region.xml:878-880`）。`map_reject_type` 枚举（`df.d_basics.xml:3164-3205`）给出验收规则类别：缺山峰/中高/低/高海拔、边缘海洋、降雨计数、地质计数、野蛮度计数、火山活动计数、各地类（沼泽、沙漠、森林、山脉、海洋、冰川、苔原、草原、丘陵）区域数量不足、无火山、河流不足、子区域过多、各海拔侵蚀不足等。
- `Finalizing` 阶段计数器：`finalized_civ_mats`、`finalized_art`、`finalized_uniforms`、`finalized_sites`（`df.region.xml:892-895`）——文明材料、艺术图像、制服、地点分步收尾，配合 `rampage_num` 等字段，说明宏观历史生成与站点生成是穿插推进而非单次完成。

### 3.2 生成参数（worldgen_parms）与地形网格

`worldgen_parms`（`df.region.xml:45-160`）是全球生成的输入参数，字段极多，可归为几类：

| 类别 | 字段（节选） | 语义/证据 |
|---|---|---|
| 尺寸与种子 | `dim_x/dim_y`、`seed/history_seed/name_seed/creature_seed`、`has_*_seed` | 宽高与四类独立随机种子；`worldgen_parms_ps` 存预设（`df.region.xml:37-43`） |
| 地表与海洋 | `peak_number_min`、`partial_ocean_edge_min`、`complete_ocean_edge_min`、`volcano_min`、`elevation_ranges_0/1/2`、`elevation_frequency[6]` | 山峰/火山/海洋边缘数量下限；地形值分低/中/高三档阈值与频率分布 |
| 气候与地质 | `rain_ranges_0/1/2`、`drainage_ranges_0/1/2`、`savagery_ranges_0/1/2`、`volcanism_ranges_0/1/2`、`*_frequency[6]`、`mineral_scarcity` | 降雨/排水/野蛮度/火山活动阈值与分布；矿产稀缺度 |
| 洞穴层 | `cavern_layer_count`、`cavern_layer_openness_min/max`、`cavern_layer_passage_density_min/max`、`cavern_layer_water_min/max`、`cave_min_size/cave_max_size`、`levels_above_ground`、`levels_above_layer_1..5`、`levels_at_bottom` | 地下洞穴层的数量、开放度、通道密度、含水量与各层高度分层 |
| 文明与历史 | `total_civ_number`、`site_cap`、`end_year`、`beast_end_year`、`beast_end_year_percent`、`total_civ_population`、`megabeast_cap`、`semimegabeast_cap`、`titan_number`、`demon_number`、`vampire_number`、`werebeast_number`、`titan_attack_trigger[3]`、`werebeast_attack_trigger[3]` | 文明数量上限、历史年数、巨兽/半巨兽/泰坦/恶魔/吸血鬼/狼人数量；攻击触发阈值注释为人口、输出财富、创造财富三元组 |
| 其他 | `embark_points`、`subregion_max`、`mythical_site_num`、`allow_*` 开关（`v0.47.01`、`v0.51.01` 起） | 出发点数、子区域上限、神话地点数、各类实验/治疗/占卜开关 |

世界地图是二维网格，每个世界格由 `region_map_entry`（`df.region.xml:278-323`）表示，字段与数值范围在注释中直接给出：

- `elevation`：0–99 为海洋，150+ 为山脉，100–149 为其他生物群系（注释：PSV 高程对普通群系用 100–299，稍后裁到 1/4、山脉下移，`df.region.xml:288-290`）；
- `rainfall` 0–100、`vegetation` 0–100、`drainage` 0–100、`volcanism` 0–100、`salinity` 0–100；
- `temperature`：单位为 Urists，`10000 Urists = 0°C`，步长与华氏度相同（`df.region.xml:292`）；
- `evilness`：0–32 Good、33–65 Neutral、66–100 Evil；`savagery` 同样三分（`293-297`）；
- `snowfall` 0–5000（注释怀疑是湿度）；`clouds`/`wind` 位域；`air_temp/air_x/air_y` 描述气团；
- 关联外键：`sites: stl-vector<world_site*>`、`region_id → world_region`、`landmass_id → world_landmass`、`geo_index → world_geo_biome`、`flags: df-flagarray<region_map_entry_flags>`（`df.region.xml:280-322`）。

**中观网格（mid-level）**：`world_region_details`（`df.region_midmap.xml:107-260+`）为每个世界格保存 **17×17** 的 `biome`（int8，注释：低 4 位为 biome 1..9，`|=0x30` 表示要塞）与 `elevation`（int16）网格、16×16 的 `seed`，以及边缘插值规则所需的 `split_x/split_y/biome_corner/biome_x/biome_y`。注释（`df.region_midmap.xml:132-170`）描述了生物群系如何跨出发格边缘：四角与四条边段按数组分别归属相邻 4 或 2 个格，再按规则在格内半随机插值，并规定海洋/湖泊把边缘让给山脉、山脉让给其他等优先级。河流以 `rivers_vertical`（x_min/x_max/active 16×17 数组）等结构记录穿越格边的位置与流量（`df.region_midmap.xml:201-230`）。这些注释是理解 DF 地形连续性与“生物群系拼接”的少有一手材料。

**区域与地质**：`world_region`（`df.region.xml:328-380`）记录区域名、类型、`region_coords`（`coord2d_path`，格子集合）、面积 `size`、人口 `population`、按 `biome_type` 索引的 `biome_tile_counts`、五类树种矩阵（`tree_biomes` + `tree_tiles_1/2/good/evil/savage`，引用 `plant_raw`）、植被死亡比例 `dead_percentage`、`evil/good` 标志、`forces`（神祇历史人物 ID）与包围盒。`world_geo_biome`（`df.region.xml:408+`）通过 `instance-vector='$global.world.world_data.geo_biomes'` 可全局索引，其 `layers` 中的 `world_geo_layer`（`df.region.xml:388-406`）描述每层：`mat_index`（主岩种，引用 `inorganic_raw`）、`vein_mat/vein_nested_in/vein_type/vein_freq`（矿脉种类、嵌套父脉索引、`inclusion_type`、频率）、`top_height/bottom_height`（相对高度上下界）。

### 3.3 局部地图：16×16×16 区块与位域瓦片

局部可玩地图由三层整数网格空间组织：`block_index[blockx][blocky][blockz] → df::map_block*`（`df.world.xml:627-638`），每个 `map_block` 是 16×16 的瓦片层（`z` 在区块坐标中保留）。`df.block.xml:228-340` 的 `map_block` 字段表（完整表见 APPENDIX）：

- `tiletype[16][16]`（`uint16_t`，默认 `OpenSpace`，`df.block.xml:256-261`）——核心地形码；
- `designation[16][16]`（32 位位域 `tile_designation`，`262-266`）与 `occupancy[16][16]`（32 位位域 `tile_occupancy`，`267-271`）；
- `fog_of_war[16][16]`（uint8，冒险模式）、`path_cost[16][16]`（int32，注释：洪泛距离，`256*cost` 为直行、`362*cost` 为对角，`276-281`；256/362 恰是 256 与 256·√2 的取整）、`path_tag[16][16]`（uint16，与 `path_distance` 同步的洪泛标记，`282-287`）、`walkable[16][16]`（int32，`levelmap`：0 不可走，A/B 同非零值表示 A↔B 可走，`288-293`）、`map_edge_distance[16][16]`（int16，可走地图边缘为 1，向内每 10 格加 1，挖通隧道为 0，`294-299`）；
- `temperature_1[16][16]`（当前温度）、`temperature_2[16][16]`（常态温度）、`lighting[16][16]`（uint16）、`liquid_flow[16][16]`（位域 `tile_liquid_flow`）、`region_offset[9]`（int8，对应 9 个邻接生物群系参考，与 `BiomeOffset` 枚举一致，`306-330`）；
- 动态层：`block_events: stl-vector<block_square_event*>`（多态方块级事件，见下）；`block_burrows` 侵入式链表；`items: stl-vector<int32_t>`（地面物品 ID，引用 `item`）；`flows: stl-vector<flow_info*>`；`flags: block_flags`（`designated`、`update_temperature`、`update_liquid`/`update_liquid_twice`、`repath_on_freeze/melt`、`has_aquifer`/`check_aquifer`、`may_have_*_spatter`、`has_magma_close/far`、`has_river_high/medium/low` 等，`df.block.xml:2-21`）。

**块级事件（`block_square_event` 多态体系）**：`df.block.xml:38-227` 定义了带虚方法的基类 `block_square_event`（`getType()`、`write_file/read_file`、`isEmpty()`、`checkTemperature(x,y,ct)`、析构），子类用 16×16 位掩码或 16×16 数组承载局部附加信息：

| 子类 | 数据 | 证据 |
|---|---|---|
| `block_square_event_mineralst` | `inorganic_mat`（矿物原料）、`tile_bitmask`（16×16 掩码）、`flags`（discovered/cluster/vein/cluster_small/cluster_one） | `df.block.xml:53-77` |
| `block_square_event_frozen_liquidst` | `tiles[16][16]` 冻结前的 tiletype | `df.block.xml:79-84` |
| `block_square_event_grassst` | 草种与 16×16 数量数组 | `df.block.xml`（`SortBlockEvents` 参数，`Maps.h:436-446`） |
| `block_square_event_material_spatterst` / `item_spatterst` | 材质/物品泼溅与 16×16 数量 | `MapCache.cpp:485-580` 的解析与 `Maps.h:448-452` |
| `block_square_event_spoorst` | 16×16 的 `flags/type/id1/race/caste/age` 与基准年/季节 tick | `df.block.xml:165-217` |
| `block_square_event_world_constructionst` | `construction_id → world_construction` 与 `tile_bitmask` | `df.block.xml:219-222` |
| `block_square_event_designation_priorityst` | 16×16 优先级数组 | `df.block.xml:224-226` |

**tiletype 的语义解码**：`tiletype` 是 uint16 枚举（`df.d_basics.xml:6146`），其属性并非位运算拆出，而是通过枚举属性表给出：`tiletype_shape` 带 `basic_shape`、`passable_low`（缺地板）、`walkable`（可站立）、`walkable_up` 等属性（`df.d_basics.xml:5855-5910`），`tiletype` 自身带 `shape/special/material/variant/caption` 属性；DFHack 用 `ENUM_ATTR(tiletype, shape, tt)` 等访问（`library/include/TileTypes.h:150-183`），并据此派生 `isWallTerrain/isFloorTerrain/isStepTerrain/isOpenTerrain/isStairTerrain`、`isPassable` 系列、`isAquifer` 等谓词（`TileTypes.h:237-301`）。这与自研引擎里“tile 用一个整数编码属性位”不同：DF 用一张巨大的稠密枚举 + 属性表，好处是每种特殊状态（如 RIVER_SOURCE、WET、DEAD、WORN_1..3、SMOOTH_DEAD、TRACK）都是独立的枚举值，工具无需理解组合逻辑。

### 3.4 环境模拟状态的读取与缓存重写（MapCache）

DFHack 的 `MapExtras::MapCache`（`library/include/modules/MapCache.h:410-628`，`library/modules/MapCache.cpp` 1466 行）是“在一次工具操作内把 DF 区块聚合为易读视图、改完再回写”的写时缓存层：

- `MapCache` 构造（`MapCache.cpp:1248-1343`）读取地图尺寸 `x_bmax/y_bmax/z_max`（区块数），并从 `world->world_data->midmap_data.region_details` 建立 `region_details[pos] → world_region_details*` 映射；为覆盖出发地跨多个中观格的情况，按所有 `block->region_pos ±1` 求包围盒，为每个邻接世界格构造 `BiomeInfo`（`biome`、`details`、`geo_biome`、`lava_stone`、`default_soil/default_stone`、最多 16 层的 `layer_stone[MAX_LAYERS]`，`MapCache.h:56-74`，`MapCache.cpp:1265-1343`）。
- `Block` 是单个 16×16 区块的惰性视图（`MapCache.cpp:99-138`）：构造时复制 `designation/occupancy/temp1/temp2` 四张表到本地数组（`Block::init`，`116-138`），并把 `dirty_designations/dirty_tiles/dirty_veins/dirty_temperatures/dirty_occupancies` 五个 1 位脏标记清零（`99-115`，`MapCache.h:332-336`）。`tiles/basemats` 在首次需要时由 `init_tiles` 从 `block_events`“压平”（`SquashVeins/SquashFrozenLiquids/SquashRocks/SquashGrass`，`MapCache.h:96-101`）得到 16×16 的 `base_tiles` 与材质数组。
- 读接口直接查表：`tiletypeAt` 先看 `tiles` 缓存否则读 `block->tiletype`（`MapCache.cpp:477-483`）；`temperature1At/2At`、`designationAt`、`occupancyAt`、`priorityAt`、`tagAt`、`veinMaterialAt`、`layerMaterialAt` 等均按 block 坐标定位（`MapCache.h:440-580`）。
- 写接口只改内存副本并置脏位：例如 `setDesignationAt`（`MapCache.h:539-549`）会同时维护 16×16 的 `designated_tiles` 位集与 `block_square_event_designation_priorityst`（`MapCache.cpp:300-312`），以便 `WriteAll()` 清理 DF 已失效的 designation 工作并回写所有脏块（`MapCache.cpp:1354-1384`：遍历 `world->jobs.list`，若工作位置落在被改动的 designated 瓦片上且 `job_type` 是 designation 类，则 `Job::removeJob(job)`，让 DF 下一 tick 重建任务）。
- `Block::Write()`（`MapCache.cpp:782-810`）按脏位分别写回 `designation/occupancy/temp`、`WriteTiles`（tiletype 与基础材质，`581-684`）、`WriteVeins`（矿脉/冰块/草地等 block events 重建，`685-765`）与 `BlockFlags`（`766-780`）。
- `propagateVerticalFlags(pos)`（`MapCache.cpp:1415-1457`）在瓦片由实心变通透（或相反）后，沿 z 轴向下把 `light/outside/subterranean` 位传播到第一个非空形状为止，体现 DF 中“光照/露天/地下”是每瓦片 designation 位域而非独立光照引擎。

**评价**：MapCache 的“压平到 16×16 数组 + 脏标记回写 + 同步清理失效任务”是 DFHack 处理黑盒游戏数据结构的典型范式——既避免每次读写都跟 DF 的内部多态容器打交���，又保证回写时 DF 的派生状态（设计任务）不产生悬挂。

### 3.5 本章关键发现

1. **世界生成是“参数化分布 + 拒绝采样 + 分段状态机”**：`worldgen_parms` 用极多阈值与频率数组控制高程/降雨/排水/野蛮度/火山/洞穴层分布（`df.region.xml:45-160`），`world_generatorst.state` 显示 11 个阶段，失败由 `map_reject_type` 分类重试（`df.region.xml:863-880`、`df.d_basics.xml:3164-3205`）。
2. **数值范围有明确语义**：高程 0–99 海洋/100–149 其他/150+ 山脉；温度以 10000 Urists = 0°C；邪恶/野蛮度按 0–32/33–65/66–100 三档（`df.region.xml:288-297`）。这类阈值对自研 WorldBox-like 的群系判定可直接借鉴。
3. **中观 17×17 网格 + 边缘优先级规则**用于解决“出发格内生物群系如何由世界格插值得到”（`df.region_midmap.xml:107-175`），且需读取相邻格（东南角缺失需从邻居补）。
4. **区块是 16×16 的 AoS，tiletype 为全局稠密枚举 + 属性表**；寻路/可达性由每区块的 `path_cost`（256/362 系数）、`walkable`、`map_edge_distance` 独立缓存，表明 DF 在区块里做了“地图变更时重建下层寻路表示”的分层缓存（`df.block.xml:276-299`）。
5. **块级附加物是多态事件列表**（矿脉、冰、草地、泼溅、足迹、世界建筑、designation 优先级），读写必须按 `getType()` 分流（`df.block.xml:38-226`，`Maps.h:436-446`）。

## 4. 实体、AI 与任务系统

### 4.1 实体的内存表示：ID 索引的 AoS + 多索引向量

DF 的实体不是 ECS，而是典型的 C++ 面向对象结构体配“全局容器 + 整型 ID”：

- `unit` 是 `class-type`（带虚方法），声明了 `key-field='id' instance-vector='$global.world.units.all'`（`df.unit.xml:2606`）。代码生成器（`library/xml/StructType.pm:52-100`）据此生成 `static unit *find(int id)`（对 `instance-vector` 做二分搜索）与 `binsearch_index(...)`。同文件还生成 `unit::_identity` 供 `virtual_cast/strict_virtual_cast` 做运行时类型判定。
- 全局容器 `unit_handlerst`（`df.unit.xml:3168-3178`）：
  - `all: stl-vector<unit*>`（原名 `global`）：所有单位，按 `id` 升序（由 `binsearch_in_vector` 依赖的 `find` 可知）；
  - `active: stl-vector<unit*>`（原名 `play`）：**未排序**，注释明确“entry 0 is adventurer”（`3171`）；
  - `other`：`df-other-vectors-type` 按 `units_other_id`（`ANY_RIDER`、`ANY_BABY`）额外索引；
  - `adv_unit`：当前冒险者指针；`temp_save` 标注 `has-bad-pointers='true'`；`unit_context_block`（`v0.44.06` 起）。
- `Units::isActive` 的判定简单到只读一位：`return !unit->flags1.bits.inactive;`（`library/modules/Units.cpp:144-147`）。`isCitizen`（`154+`）、`isAlive`（`226`）、`isDead`（`231`）等 90 余个语义谓词全部是对位域/枚举/引用图的封装（`library/include/modules/Units.h:58-200`）。
- `unit` 自身字段规模巨大（`df.unit.xml:2606-3150+`，3000 余行 XML），核心分组包括：`id`、`name: language_name`、`race/caste/sex`、`profession/profession2`、`pos: coord`、`idle_area/idle_area_threshold/idle_area_type`（注释称站岗/闲置点）、`path { dest, goal: unit_path_goal, path: coord_path }`、`flags1..flags4` 位域、`meeting: unitplotst`、`body`（身体部位/伤口/血液/感染/体型派生值）、`counters`（`job_counter`、`swap_counter`、`death_cause/death_id`、`winded/stunned/unconscious/suffocation/webbed` 等）、`actions: stl-vector<unit_action*>`、`job.current_job`、`syndromes.active`、`inventory`、`relations`、`personality`、`needs`、`thoughts` 等（`df.unit.xml:2606-3150`）。
- **多态与类型判定**：`unit_action` 是 `struct-type`（非多态类），用 `enum unit_action_type type` + `union data`（带 `union-tag-attr='tag'`）表示 29 种动作数据（`move`、`job`、`attack`、`jump`、`climb`、`talk`、`parry`、`block`、`dodge`、`mount`、`shootrangedweapon`、`throwitem` 等，`df.unit.xml:1166-1205`）。这与 `building`/`activity_event`/`block_square_event` 用的虚表多态形成两种并存的“变体”机制。

### 4.2 单位 AI 与动作调度：动作队列 + 计数器 + 活动（activity）

从数据结构可见 DF 的“个体行为”至少由四层叠加：

1. **动作队列**：`unit.actions: stl-vector<unit_action*>`（`df.unit.xml:2873`）+ `next_action_id`。每个动作有 `type`、`id`、`data`（联合体）。其中 `unit_action_data_job` 带 `timer`（`EventManager.cpp:597-603` 读取 `action->data.job.timer`），说明许多工作由“动作计时器”推进，而不是任务自身的 `completion_timer`。
2. **计数器**：`counters.job_counter`（原名 `movewait`，`df.unit.xml:2877`）；job 的 `completion_timer` 注释为“当 `unit.counters.job_counter < 0` 时每次置 -1”（`df.job.xml:1737`），即两者互相配合控制工作进度；`mood_timeout` 注释“从 50000 倒数，到 0 发疯”（`df.unit.xml:2780`）。`timestream` 的“所有动作带计数器、每 tick 减 1”文档描述（`docs/plugins/timestream.rst`）与这些字段一致。
3. **寻路与站点**：`unit.path { dest, goal, path }`；`idle_area` 三字段；`building`/区域/`burrow` 通过 `general_ref`/`specific_ref` 挂到单位；`unit->current_job` 指向 `df::job`。
4. **社会活动（activity）**：`world->activities`（`activity_handlerst`）持有 `activity_entry`（`df.activity.xml:944-952`，`key-field='id' instance-vector`），每项有 `type`、`events: stl-vector<activity_event*>`、`next_event_id`、`army_controller`。`activity_event` 是虚方法类（`df.activity.xml:101+`），派生出训练、陪练、战斗训练、技能演示、闲谈、冲突、祈祷、研究、演奏、写作、教学、捉迷藏等 30 余种子类（`df.activity.xml:185-930`）。`activity_event_*` 内带时间字段（如 `timestream.cpp:652-665` 会按 `timeskip` 递减 `activity_event_play_with_toyst::time_left` 等），说明活动也是 tick 驱动的状态机。

**工作（job）系统**（`df.job.xml`）是理解“任务分配、优先级、抢占”的关键：

- `job`（`df.job.xml:1726-1775`）字段：`id`、`list_link`（侵入式 `df-linked-list` 链接，`df-linked-list-type job_list_link` 于 `1725`）、`posting_index`（主任务列表中的招工条目索引，`-1` 表示未被发布）、`job_type`、`pos`、`completion_timer`（`-1` 表示未在倒计时）、`maxdur`、`flags: job_flags`（含 `repeat`、`suspend`、`working`（注释：不用于食物/入库）、`item_lost` 等，`1462-1475`）、`mat_type/mat_index`、`items: stl-vector<job_item_ref*>`、`specific_refs`、`general_refs`（通用引用，例如指向工作坊/物品/单位/区域）、`job_items: job_reqst`（所需材料/物品过滤器）、`guide_path + cur_path_index`、`spec_loc`、`art_spec`、`order_id → manager_order`。
- `job_handler`（`df.job.xml:1797-1807`）：`list` 是 `df-linked-list<job_list_link>`（全局工作链）；`postings: stl-vector<job_postingst*>`（注释：条目永不删除，`job_postingst` 含 `idx/job/flags.dead/rough_number_of_applications`，`1779-1787`）；`job_application_heap` 是 `job_application_binary_heapst`：`node[2000]` 静态数组 + `size`（`1792-1796`），注释“this appears to be a priority queue of some sort”；另有虚方法 `cancel_job(ptr)`（原名 `remove_job`）。换言之，DF 的工作分派是“**发布招工（posting）→ 工人申请入堆（按价值优先）→ 分配 worker → 执行**”的两段式，且 posting 槽位复用/累积不回收。
- DFHack 的 `Job` 模块封装了这些操作（`library/include/modules/Job.h:44-95`）：`addWorker/removeWorker`（设置 `job.worker` 并清掉 posting，附 `setJobCooldown(workshop, worker, cooldown=100)`）、`assignToWorkshop`（工作坊最多 10 个任务）、`linkIntoWorld(job, new_id=true)`、`createLinked()`、`removeJob`（删除对象并清理所有反向引用）、`removePostings`、`listNewlyCreated`、`attachJobItem`、`isSuitableItem/isSuitableMaterial`、`checkBuildingsNow/checkDesignationsNow`（“通知游戏立刻检查分配”，`Job.h:70-71`）。
- 反向引用与悬挂风险：`EventManager.h:87-95` 的 `InventoryItem` 注释写明“必须保留 item 的 id，因为 item 对象本身可能已被释放”，并用 `itemId + 值拷贝` 的方式规避；`Persistence.h` 的 `fake_df_id` 用负 ID 复用 `block_square_event_world_constructionst` 等。可见 DF 的对象生命周期由 DF 自由管理，外部指针极易悬挂。

### 4.3 空间索引、建筑缓存与传送

- **地图块定位**：`Maps::getBlock(x,y,z)` 直接查 `world->map.block_index[blockx][blocky][blockz]`（3 层指针数组，`df.world.xml:629-635`），`getTileBlock` 把瓦片坐标 `>>4`，`getTileBlockOffset` 用 `&15`（`Maps.h:370-395`）；`cuboid` 提供包围盒裁剪/迭代/`forBlock`（`Maps.h:159-250`）。`Maps::forEachTile(cuboid, TileFilter, TileActions)` 是较新的块主序扫描+过滤+批量写接口（`Maps.h:470-560`，`LuaApi.cpp:3100-3123` 的 `dfhack.maps.forEachTile`），返回 `tiles_scanned/tiles_matched/tiletypes_changed/constructions_added/aborted`。
- **建筑空间缓存**：`Buildings` 模块维护三个文件级哈希：`locationToBuilding: unordered_map<coord,int32_t>`、`corner1/corner2: unordered_map<int32_t,coord>`（`Buildings.cpp:117`、`415-416`）。`cacheBuilding`（`417-434`）对建筑包围盒内每个 `containsTile` 成立的瓦片写 `locationToBuilding[pt]=id`；`findAtTile`（`368-413`）先查缓存，未命中再看瓦片占用标记。缓存更新不靠通知，而靠 `EventManager` 注册一个 `freq=100` 的 `BUILDING` 监听（`EventManager.cpp:321-324`）调用 `Buildings::updateBuildings(id)`（`Buildings.cpp:1479-1510`）：若 `df::building::find(id)` 存在且未缓存则 `cacheBuilding`；若对象已消失则按 `corner1/corner2` 擦除映射。`buildings_do_onupdate` 还驱动 `Core::onUpdate` 每两帧调用一次 `buildings_onUpdate`（`Core.cpp:1684-1685`）。
- **单位空间查询与传送**：`Units::getUnitsInBox(units, cuboid, filter)`（`Units.cpp:697+`）；`Units::teleport`（`Units.cpp:786-900+`）展示了空间规则：先取源/目标瓦片 `occupancy` 与 `designation`；目标不可通行（墙 `tileShapeBasic == Wall`）拒绝；有建筑占用时按 `tile_building_occ` 分类处理（`Obstacle/Impassable/Dynamic`，门要看 `door_flags.closed`，`Dynamic` 调虚方法 `isImpassableTile`，雕像例外）；源或目标瓦片 `hidden` 位为真则拒绝；`EQUIPMENT_WAGON` 单位按 3×3 足迹处理（`is_wagon` 检查 `creature_raw_flags::EQUIPMENT_WAGON`），其余 1×1；最后修改占用位。

### 4.4 在没有事件回调的情况下“推导”事件：EventManager 的轮询状态机

DF 不向 DFHack 推送“单位死亡/工作完成”之类的通知，所以 `library/modules/EventManager.cpp` 用**每帧对比快照**重建 15 类事件（`EventManager.h:27-47` 的 `EventType`：`TICK, JOB_INITIATED, JOB_STARTED, JOB_COMPLETED, UNIT_NEW_ACTIVE, UNIT_DEATH, ITEM_CREATED, BUILDING, CONSTRUCTION, SYNDROME, INVASION, INVENTORY_CHANGE, REPORT, UNIT_ATTACK, UNLOAD, INTERACTION`）。典型算法（完整伪代码见 APPENDIX）：

- **地图加载时建立基线**（`EventManager.cpp:316-426`）：`SC_MAP_LOADED` 时读取 `*item_next_id`、`*building_next_id`、`*job_next_id`、`plotinfo->invasions.next_id` 作为高水位；`job_next_id - 1` 作为 `lastJobId`；记录所有 `construction` 集合、所有建筑调用 `updateBuildings` 入缓存、所有活跃单位的 `id` 入 `activeUnits` 并扫描已有 `syndrome` 计算 `lastSyndromeTime`、`reports` 末条 id 入 `lastReport`、并修正历史人物名字语言（`unit->id < 0 && unit->name.language < 0` 置 0）。`SC_MAP_UNLOADED` 时清空全部集合与 `tickQueue`（`334-362`）。
- **工作发起**（`492-520`）：若 `*job_next_id` 比 `lastJobId+1` 大，遍历 `world->jobs.list`，对所有 `id > lastJobId` 的任务触发 `JOB_INITIATED`。
- **工作开始**（`521-555`）：遍历工作链表，`job.posting_index == -1` 意味着“已有工人”因而算刚开始；与上一帧 `startedJobs` 有序向量二分比较，新出现的触发 `JOB_STARTED`。代码注释解释为何用 `vector<int32_t>` 而不用哈希表：集合大小上界约为可工作公民数（例 200 工人 × 4 字节 = 800 字节），能留在 CPU 缓存、局部性更好（`527-535`）。
- **工作完成**（`557-780`）最复杂：
  - 维护 `seenJobs: unordered_map<job_id, JobUniquePtr>`（对已开始任务的克隆快照），当任务的 `flags.whole`、`items.size()`、`general_refs.size()` 变化时重新克隆（`575-587`）；只有 `completion_timer != -1 || flags.bits.working` 的任务才进入 `seenJobs`（`588-592`）；
  - 维护 `prevJobs: vector<JobCompleteData{id, completion_timer, flags}>` 与当前 `nowJobs`，二者按 id 归并：只在 `prevJobs` 出现而 `nowJobs` 消失的任务即“最近完成或取消”；若 `prevJob.completion_timer == 0` 视为完成；否则检查 `actionDrivenJobs`（记录工人 `unit->actions` 中 `unit_action_type::Job` 的 `timer`）：若该计时器在两次轮询间隔 `tick - eventLastTick[JOB_COMPLETED]` 内可能归零，也判为完成（`721-741`）。注释解释 **HarvestPlants 等工作由工人动作计时器驱动，`job.completion_timer` 终生为 -1，且 DF 在动作到期同一 tick 直接删除任务**，所以必须靠动作计时器推断（`228-239`）。完成且非 `repeat` 的任务才触发事件；`repeat` 任务通过“`completion_timer` 从 0 回到 -1”识别重复完成（`746-762`）；
  - 最后做垃圾清理：若 `seenJobs.size() > nowJobs.size()*2`，重建映射丢弃过期快照（`776-787`）。
- **单位死亡/新活跃**（`795-844`）：`UNIT_NEW_ACTIVE` 对 `world->units.active` 中 `isActive` 且不在 `activeUnits` 的 id 触发；`UNIT_DEATH` 遍历 `units.all`：仍 active 的加入 `livingUnits`；非 active 但 `isDead` 且之前 `livingUnits` 有记录的判定为刚死亡，触发后从 `livingUnits` 移除。
- **物品创建**（`846-889`）：以 `*item_next_id` 为高水位，用 `df::item::binsearch_index(world->items.all, nextItem, false)` 定位起点，过滤 `foreign/trader/owned/spider_web` 标志（外敌、商人带回、移民、蜘蛛网不算“新物品”）。
- **Syndrome / Invasion**（`986-1033`）：以 `year * ticksPerYear + year_time` 与 `lastSyndromeTime` 比较发现新病症；以 `plotinfo->invasions.next_id` 高水位发现入侵。
- 其他：`BUILDING`（`891`）、`CONSTRUCTION`（`941`）、`INVENTORY_CHANGE`（`1035+`：逐单位对比 `equipmentLog` 与当前 `unit->inventory` 的 `mode/body_part_id/wound_id` 差异，分拣拾取/掉落/变更）、`REPORT`、`UNIT_ATTACK`、`INTERACTION` 同理。
- Lua 侧通过 `eventful` 插件注册为 `dfhack.onStateChange`/Lua 事件（见 4.5 与第 7 章）。

### 4.5 以插件实现的自动化调度示例

DFHack 自带大量把“轮询 + 状态判断 + 写回”用于托管玩家的插件，其模式在 `plugins/lua/eventful.lua`（事件桥）、`plugins/timestream.cpp`（周期调速）、`plugins/examples/persistent_per_save_example.cpp`（周期插件骨架）中清晰可见：示例插件在 `plugin_onupdate` 中检查 `world->frame_counter - cycle_timestamp >= CYCLE_TICKS`，到达才扫描（`persistent_per_save_example.cpp:164-170`），并示范用 `PersistentDataItem + enum` 把配置写进存档（`50-62`）。`scripts/gui/` 与 `scripts/modtools/` 则提供 442 个 Lua 命令层工具（如 `autolabor*`、`workflow`、`gui/manipulator`），它们最终都落到 `dfhack.*` 模块与 `df.*` 反射树。

### 4.6 本章关键发现

1. **实体是“结构体 + 整型 ID + 全局向量”，无 generational handle**：`unit` 以 `id` 为键、`units.all` 为实例向量，`find(id)` 靠二分查找（`StructType.pm:72-100`）；`units.active` 是未排序的“当前地图活跃”列表（`df.unit.xml:3168-3178`）。生命周期完全由 DF 管理，外部保存的指针可能失效（`EventManager.h:87-95`），工程上必须以 ID 为主。
2. **任务分派是 posting + 申请堆 + 两套进度计时器**：`job_postingst`/`job_application_binary_heapst[2000]`（`df.job.xml:1779-1796`）、`completion_timer` 与 `unit_action_data_job.timer` 并存（`df.job.xml:1737`，`EventManager.cpp:228-239`、`593-608`）。这解释了为什么工作类插件必须同时处理“计时器归零”和“任务消失”两种完成路径。
3. **事件管理器的“完成判定”带启发式与误报边界**：`manageJobCompletedEvent` 注释承认重复任务在“恰好被取消”时可能误报（“still false positive if cancelled at EXACTLY the right time, but experiments show this doesn't happen”，`EventManager.cpp:755-757`）。这是黑盒事件推导的固有限制。
4. **空间规则集中在瓦片位域与建筑占位**：`teleport` 对墙/工事/建筑占位/门开关/隐藏位/马车 3×3 足迹都做了检查（`Units.cpp:786-900+`）；建造物查找依赖 `locationToBuilding` 缓存并由 `BUILDING` 事件以 `freq=100` tick 刷新（`EventManager.cpp:321-324`，`Buildings.cpp:415-434`）。


### 1.5 全模块覆盖表

下表中“精读”指本报告作者阅读了全文或覆盖核心逻辑的大段分段阅读（“检索”指按符号定位取段）；行数为 `wc -l` 实测。

| 顶层目录/模块 | 职责 | 关键文件（行数） | 精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `library/`（核心根） | Core 单例、钩子桥、命令分发、插件加载、Lua 绑定、vtable 拦截、版本识别、崩溃日志 | `Core.cpp`(2218)、`LuaApi.cpp`(4824)、`LuaTools.cpp`(2243)、`LuaWrapper.cpp`(2207)、`LuaTypes.cpp`(1801)、`PluginManager.cpp`(1229)、`VTableInterpose.cpp`(603)、`Commands.cpp`(589)、`RemoteServer.cpp`(561)、`RemoteClient.cpp`(467)、`RemoteTools.cpp`(831)、`DataDefs.cpp`(698)、`Hooks.cpp`(129)、`dfhack-run.cpp`(143) | 是（核心段精读，部分辅助文件检索） | `dfhooks_*` 入口；`Core::Update/doUpdate/onUpdate`；`CoreSuspender` 协作锁；四级命令分发；插件 ABI 校验；`df.*` 反射、`dfhack.*` 模块；`VMethodInterpose` | 阶段化 Update；锁协议；命令/脚本/插件统一入口；XML 反射桥 |
| `library/modules/` | 30 个功能门面：地图、单位、物品、建筑、工作、地图缓存、GUI/屏幕、事件、持久化、世界、材料、军事、设计、交通等 | `Gui.cpp`(3058)、`Units.cpp`(2570)、`Items.cpp`(2095)、`Maps.cpp`(1928)、`Buildings.cpp`(1742)、`EventManager.cpp`(1560)、`MapCache.cpp`(1466)、`Screen.cpp`(1262)、`Job.cpp`(710)、`Translation.cpp`(694)、`Materials.cpp`(662)、`Textures.cpp`(565)、`Military.cpp`(534)、`Persistence.cpp`(437)、`Hotkey.cpp`(404)、`World.cpp`(360)、`DFSDL.cpp`(339)、`DFSteam.cpp`(282)、`Burrows.cpp`(281)、`Filesystem.cpp`(264)、`References.cpp`(225)、`Designations.cpp`(153)、`Renderers`(160)、`Random.cpp`(155)、`Constructions.cpp`(161)、`Kitchen.cpp`(168) | 是（EventManager/MapCache/World/Persistence/Buildings/Units/Screen/Gui/Job/References 精读；Maps/Items/Materials 检索+核心段） | 无状态命名空间 + 文件级 static 缓存；`EventManager` 轮询事件；`MapCache` 脏位写时缓存；`Buildings` 空间缓存；`Persistence` 旁路 JSON；`Screen` Pen 绘制；`Gui` focus 字符串 | 事件推导器；地图缓存回写；空间索引；旁路存档；focus 字符串协议 |
| `library/include/` | 公共头：Core/PluginManager/DataDefs/DataIdentity/VTableInterpose、模块头 | `Core.h`(555)、`DataIdentity.h`(1140)、`DataDefs.h`(1020)、`LuaTools.h`(783)、`BitArray.h`(622)、`MiscUtils.h`(610) | 是（Core/PluginManager/模块头精读） | 模板化类型身份、接口声明、`CoreSuspender` RAII | 稳定接口分层 |
| `library/lua/` | 核心随附 Lua 库：`dfhack.lua`、GUI 框架、帮助库、脚本管理、JSON/argparse、第 3 方库 | `dfhack.lua`(1265)、`gui.lua`(1400)、`helpdb.lua`(841)、`script-manager.lua`(399)、`repeat-util.lua`(58)、`gui/*.lua`（~2200 行） | 是（dfhack.lua、script-manager、repeat-util、gui.lua 检索） | 脚本环境与热重载；`--@` 元数据；超时/周期任务；`Painter/View/Screen/ZScreen` UI 框架；mod 路径管理；帮助数据库 | 脚本沙箱、UI 控件树、mod 发现 |
| `library/xml/`（子模块 df-structures） | 130 个 XML 定义全部已知 DF 类型与全局符号；Perl 代码生成器与 XSLT | `df.d_basics.xml`(12178)、`df.d_interface.xml`(7334)、`df.unit.xml`(3188)、`df.building.xml`(3017)、`df.item.xml`(2514)、`df.job.xml`(1814)、`df.block.xml`、`df.world.xml`、`df.region.xml`、`df.history*.xml`、`codegen.pl`、`StructType.pm`、`SYNTAX.rst` | 是（关键 XML 结构；codegen 入口与 find 生成） | 字段顺序=布局；`ref-target/since/instance-vector/key-field/union-tag-attr`；生成 C++/Lua 元数据 | IDL 单一事实源、版本化字段、引用元数据 |
| `library/proto/` | 核心 RPC 协议（protobuf2, LITE_RUNTIME） | `CoreProtocol.proto`、`Basic.proto`、`BasicApi.proto` | 是（CoreProtocol 前 100 行） | 消息/绑定/回复码/内置 `RunCommand`、`RunLua` | 长度前缀 + 方法 ID 绑定 |
| `plugins/`（根） | ~100 个 C++ 工具插件：自动化、挖掘、建造、物流、UI、可视化等 | `dig.cpp`(2525)、`manipulator.cpp`(2339)、`zone.cpp`(2191)、`workflow.cpp`(1836)、`dwarfmonitor.cpp`(1824)、`autolabor/`、`buildingplan/`、`stockpiles/`、`tweak/`、`overlay.cpp`(240)、`timestream.cpp`(795)、`eventful.cpp`(521)、`export-world-map.cpp`(878)、`liquids.cpp`(733) 等 | 部分精读（overlay、timestream、eventful、examples；其余按文档与清单） | 插件生命周期回调、命令、Lua 桥、周期扫描、vmethod 拦截 | 用插件承载可选玩法，核心保持精简 |
| `plugins/lua/` | 53 个与外层插件同名的 Lua 模块（配置解析、事件回调、控件逻辑） | `overlay.lua`(695)、`eventful.lua`(171)、`autolabor.lua` 等 | 部分（overlay/eventful 精读） | `mkmodule('plugins.x')` 模块环境；事件回调表；`plugin_onupdate` 调 Lua 做配置/决策 | C++ 做钩子与数据访问，Lua 做策略与 UI |
| `plugins/remotefortressreader/` | 远程可视化后端（Armok Vision 等） | `remotefortressreader.cpp`(2988)、`building_reader.cpp`(928)、`item_reader.cpp`(743)、`dwarf_control.cpp`(498)、`adventure_control.cpp`(324)、`proto/*.proto`(1510 行) | 是（RPC 注册、哈希、GetBlockList 等关键段） | ~40 个 RPC 方法；`fletcher16` 增量块同步；世界/区域/单位/物品/屏幕/控制命令 | 增量哈希同步、只读观察者协议、可注入按键 |
| `plugins/examples/` | 官方插件模板与示例 | `skeleton.cpp`(227)、`persistent_per_save_example.cpp`(196)、`rpc_example.cpp`、`simple_command_example.cpp`、`ui_addition_example.cpp` | 是 | 全部回调/持久化/周期/ RPC 范例 | 新手扩展点文档化 |
| `plugins/devel/` | 开发/内存研究插件（默认不编） | `check-structures-sanity/`、`memview.cpp`、`vectors` 等 | 检索 | 结构体健全性检查、内存十六进制视图、vector 识别 | 调试工具内置化 |
| `plugins/proto/` | 插件 RPC 示例 proto | `example.proto` | 检索 | 插件自定义消息 | — |
| `plugins/raw/` | 供 Steam 引擎/喷溅等插件使用的 raw 片段 | `*_spatter.txt`、`*.diff` | 未读 | 模组数据片段 | — |
| `plugins/stonesense/` | 等距 3D 可视化（子模块） | 本次检出为空；仅有 `docs/plugins/stonesense.rst` | 未读（缺源码） | 文档：只读跟随、独立窗口、配置 `keybinds.txt` | 可视化作为独立进程/窗口 |
| `plugins/external/` | 外部插件占位（空） | — | 未读 | — | — |
| `scripts/`（子模块 DFHack/scripts） | 442 个 Lua 脚本：`gui/`(71)、`modtools/`(30)、`devel/`、`fix/`、`internal/`、`test/` | `gui/launcher.lua`、`gui/control-panel.lua`、`gui/mod-manager.lua`、`modtools/*.lua`、`fix/*.lua` | 抽样（`autolabor-artisans.lua`、目录清单、AGENTS.md） | 脚本即命令；mod 用 `scripts_modactive/internal` 共享私有模块；`modtools/` 通过 `eventful` 反应/产物触发器实现 raw 级模组扩展 | 工具脚本库化、mod 双目录、触发式模组 |
| `data/` | 默认配置与数据 | `dfhack-config/init/default.*.init`、`dfhack-config/script-paths.txt`、`data/init/dfhack.default.init`、`base_command_counts.json`、`blueprints/`、`professions/`、`stockpiles/` | 是（init/config 文件） | 首次运行拷贝默认配置；默认初始化脚本；蓝图/职业/库存预设 | 配置与数据分离，升级不覆盖用户改动 |
| `docs/` | Sphinx 文档源与工具文档 | `docs/dev/g_src-notes.rst`(804)、`docs/dev/CoreSuspender.rst`(379)、`docs/dev/performance-plan.rst`(291)、`docs/dev/Lua API.rst`、`docs/Tools.rst`、`docs/plugins/*.rst` | 是（关键开发文档） | 文档与 `dfhack-tool` 指令、Tags 生成工具索引；开发内幕（g_src 分析、锁、性能计划） | 把架构决策/性能分析写入文档仓库 |
| `depends/` | 第三方依赖与链加载器（多数子模块未克隆） | `dfhooks/`（空）、`clsocket/`、`jsoncpp-sub/`、`lua/`、`protobuf/`、`googletest/`、`luacov/`、`xlsxio/`、`sizecheck/`、`md5/` | 未读（空或第三方） | dfhooks 链加载器、Lua 5.3 补丁版、protobuf、socket | 自研少依赖，无需照搬 |
| `test/` | Lua/C++ 测试夹具与结构测试 | `test/test.lua`、`core.lua`、`gui.lua`、`structures/`、`modules/`、`plugins/`、`quickfort/` | 未读 | 测试脚本与结构快照 | 结构/脚本回归 |
| `ci/` | CI 辅助脚本 | `lint.py`、`run-tests.py`、`script-docs.py`、`check-rpc.py`、`authors-rst.py` | 未读 | 文档/RPC/测试检查 | 文档与协议一致性校验 |
| `CMake/`、`CMakeLists.txt`、`build/`、`package/` | 构建、打包、平台脚本 | `CMakeLists.txt`(26KB)、`package/darwin/linux`、`build/win64` | 检索 | 跨平台构建与插件列表（`plugins/CMakeLists.txt`） | — |
## 5. 宏观系统

DF 的宏观层是“世界数据（world_data）+ 世界历史（world_history）+ 历史人物/文明/军队/协议”的集合。DFHack 本身不推进宏观演化，但它把这些容器、链接类型与时间戳全部暴露出来，使模组可在世界历史之上追加/修改事件、给历史人物加关系、生成军队与地点等。

### 5.1 `world` 与 `world_data`：全局状态容器

`world` 结构体（`library/xml/df.world.xml:517-760+`）是运行时全部模拟状态的根，字段按“处理器（handler）+ 内嵌子系统”组织，前 50 余个字段几乎全是 `*_handlerst` 复合体：

- 实体与物品：`units`、`unit_chunks`、`nemesis`、`items`、`artifacts`、`itemdefs（raws）`、`projectiles`；
- 地点与建筑：`buildings`、`machines`、`flow_guides`、`storage`、`plants`、`vehicles`、`world_data.sites`；
- 工作与活动：`jobs`、`schedules`、`squads`、`formations`、`activities`、`workquota (manager_orders)`、`mandates`、`unit_reaction`（敌意缓存）；
- 社会与事件：`entities`、`identities`、`incidents`、`crimes`、`agreements`、`armies`、`army_controllers`、`army_tracking_info`、`cultural_identities`、`belief_systems`、`poetic_forms`/`musical_forms`/`dance_forms`/`scales`/`rhythms`、`occupations`、`image_sets`、`divination_sets`、`status`（`announcement_handlerst`，保存 `reports` 列表）；
- 表意与创作：`written_contents`、`art_image_chunks`、`coin_batches`、`wilderpop`、`effects`、`event`（事件处理器）；
- 地图：`map` 复合体含 `map_blocks`、`block_index`（三维指针数组）、`map_block_columns`/`column_index`、`x_count_block/y_count_block/z_count_block`、`x_count/y_count/z_count`、`region_x/y/z`、`distance_lookup[53][53]`（注释：预计算的取整距离，`df.world.xml` 内 `distance_lookup` 字段）；
- 预计算表：`math.approx[40]`（注释：10×cos/sin 以 1/40 圆为单位取整）、`math.cos[181]`（100×cos，单位度）、`math.hypot[11][11]`、`profession_skills`（按职业索引的职业技能表）；
- 原始定义：`raws` 复合体包含材料模板、无机物、植物、组织模板、体型、变种、生物、物品定义、实体定义、语言、描述、反应、建筑定义、交互、文本集、音乐、声音、随机对象与 `special_mat_table`；
- 有限动态加载：`world_data.feature_map` 注释说明世界被划分为 16×16 世界格的“feature shells”，**按焦点动态加载/卸载**，访问未加载 shell 会导致 DF 崩溃（`df.region.xml:832-848`）——这是宏观世界“分块惰性加载”的直接证据。

`world_data`（原名 `regionst`，`df.region.xml:758-861`）是“世界地图级”容器：

- 标识与计数器：`name`、`world_width/world_height`、`next_site_id`、`next_resource_pile_id`、`next_resource_allotment_id`、`next_breed_id`、`next_battlefield_id`、`next_region_weather_id`；
- 天文与气候：`moon_angle/moon_phase`、`flip_latitude`（极点类型）、`flip_longitude`（日出类型）、`incoming_temp[3]`、`front_count[3]`；
- 网格数据：`edge_data`、`midmap_data`（含 `region_details` 列表）、`constructions`、`region_map[dimx][dimy] → region_map_entry`、`variant_flag[dimx*dimy]`、`corner_variant_flag[(dimx+1)*(dimy+1)]`、`feature_map_seed[((dimx+15)>>4)*((dimy+15)>>4)]`；
- 宏观实体：`sites`（`world_site`）、`landmasses`、`regions`（`world_region`）、`underground_regions`、`geo_biomes`、`mountain_peaks`、`rivers`、`battlefields`、`region_weather`、`breeds`、`resource_piles`、`object_data`（`world_object_data`/creation_zone）、`entity_influence`、`entity_territory`、`active_site`（当前游玩地点）；
- 其他：`embark_notes`、`region_block[6]` 二维数组、`smm_pathing_data`、`old_sites/old_site_x/y`（可回收地点）、`land_rgns`、路径缓存的 `path_start/path_clear` 与温度缓存的 `temp_value_*`、世界生成期才有的 `world_gen_wandering_group`、`open_list_binary_heap_2Dst` 寻路堆。

### 5.2 `world_history`：历史事件 + 历史人物 + 关系 + 阴谋

`world_history`（`df.history.xml:233-320+`）的组织方式非常“事件溯源（event sourcing）”：

- `events: stl-vector<history_event*>` 与 `events_death`（死亡相关事件子集）；`relationship_events`、`relationship_event_supplements`（`v0.47.01` 起把关系事件拆成块与补充信息）；
- `figures: stl-vector<historical_figure*>`（所有历史人物，含死者与活着的巨兽）；
- `event_collections`：`all` 与按 `history_event_collection_type` 索引的 18 个附加向量——把零散事件按“战争/冲突/时代/艺术运动”等聚合；
- `eras`（历史纪元 `history_era`）、`intrigues`（阴谋，`v0.47.01`）、`live_megabeasts/live_semimegabeasts/hf_allbeasts`、按角色缓存的索引向量 `hf_beast_actors/hf_civ_actors/hf_plotters`、`hf_teachers`（按 `goal_type` 索引）、`hf_artists/hf_poets/hf_bards/hf_dancers/hf_scholars/hf_heros/hf_underbelly/hf_religious/hf_merchant`；
- 统计与发现：`total_art`、`total_powers`（初始超级力量总和，含巨兽）、`total_megabeasts`、`total_semimegabeasts`、`secret_heid`、以及 `knowledge_scholar_flags_0..13` 一长串“首次发现某学科”的标志位（哲学、数学、历史、天文、自然主义、化学、地理、医学、工程）；
- 事件条目本身是多态类层次：`histfig_entity_link`（`df.history_figure.xml:813-900`）派生 `member/former_member/mercenary/slave/prisoner/enemy/criminal/position/former_position/position_claim/occupation/former_occupation/squad` 等，`histfig_site_link`（`902+`）派生巢穴/驻地等；`historical_figure`（`df.history_figure.xml:1021+`）含个人声望、职业、关系档案等大量子结构（`personal_reputationst`、`reputation_profilest`、`journey_profilest`、`scholar_knowledgest`、`relationship_profile_hf_visual/historical/identity` 等）。

**对自研的启示**：DF 的宏观历史不是“年度结算表”，而是**事件对象流 + 按类型的索引向量 + 按需聚合的 collection**。历史人物（HF）与地点、文明之间的关联也是独立的多态链接对象（link），而非嵌入字段，这使得同一个体可以同时拥有“文明成员/军队/职业/仇敌”多重关系且易于按类型过滤。其代价是对象数量大、遍历贵（`world->history.figures` 在 `EventManager::onStateChange` 的世界加载分支里会被整体扫描并修正 `name.language < 0`，`EventManager.cpp:417-420`）。

### 5.3 宏观与微观的耦合点

- **时间耦合**：宏观时间就是 `cur_year_tick`（1200/天、403200/年）。`timestream.cpp:103-116` 的注释列出的取模触发点表明，DF 把大量周期性全局更新挂在 `cur_year_tick` 的余数上（如 `% 100 == 0` 作物生长/怪诞情绪/小地图/腐烂，`% 50` 的 1/50 分片扫描，`% 100 == 99` 新工作创建）。换言之，**宏观更新不是独立循环，而是按余数分片混在每 tick 的模拟里**，既避免“年度结算”的长卡顿，又保证不同实体错峰。
- **状态耦合**：`unit->syndromes.active` 中每个病症带 `year*ticksPerYear + year_time` 起始时刻（`EventManager.cpp:1000-1008`），用于事件判定；`status.reports`（公告）由战斗/事件生成，`EventManager` 通过 `df::report::binsearch_index(reports, lastReport, false)` 增量读取（`EventManager.cpp:1165-1185`）并解析文本推断攻击者/防御者（`getVerb` 用单位名或职业名做前缀匹配，`EventManager.cpp:1315-1345`）。
- **战争与入侵**：`plotinfo->invasions.next_id` 作为入侵高水位（`EventManager.cpp:1020-1033`）；`armies` 处理器与 `activity_entry.army_controller` 关联（`df.activity.xml:944-952`）；`world->armies.all` 也可用于无地图时推断队伍中心（`remotefortressreader.cpp` 的 `GetMapCenter`）。
- **灵与身体/关系/知识**：`historical_figure` 的 `soul`、`personality`、`belief_system`、`knowledge` 等子结构（`df.history_figure.xml`、`df.soul.xml`、`df.personality.xml`、`df.knowledge.xml`）说明 DF 的“个体”在微观（`unit`）与宏观（`historical_figure`）各有投影，通过 `nemesis`、`histfig_entity_link`、`identity` 等互指。

### 5.4 本章关键发现

1. **世界历史是事件+多态链接+多索引向量**：`world_history.events/figures/event_collections[18]`、`hf_*` 角色缓存向量、`histfig_entity_link` 的十余种子类（`df.history.xml:233-320`，`df.history_figure.xml:813-900`）。
2. **分块惰性加载**：世界 feature 按 16×16 世界格的 shell 动态装载/卸载，未加载时访问会崩（`df.region.xml:832-848` 注释）；DFHack 的 `MapCache` 因此只为已加载区域构造 `BiomeInfo`（`MapCache.cpp:1265-1343`）。
3. **分片式周期更新**：`timestream.cpp:103-116` 注释给出的余数表（10/50/100/1000）是 DF 宏观/中观系统调度频率的一手线索，适合作为自研“错峰调度表”的原型。
4. **公告文本是半结构化的信息源**：`EventManager` 必须用 `COMBAT_STRIKE_DETAILS`/`INTERACTION_ACTOR/TARGET` 等报告类型拼接 `text`，再从名字前缀推断角色（`EventManager.cpp:1210-1345`），说明 DF 内部并没有给所有交互都保留结构化发起者字段。

## 6. 关键数据模型与数据结构

本章给出三个核心结构字段表与容器/布局分析。更完整的表格、常量表和伪代码见 `APPENDIX.md`。

### 6.1 地图区块 `map_block`（16×16 AoS，热数据连续）

来源：`library/xml/df.block.xml:228-340`。该结构体是每帧被大量访问的“热”结构，采用**结构体数组（AoS）+ 固定大小内嵌 2D 数组**，避免额外指针追逐；只有多态事件、地面物品与流体另用 `std::vector`/链表。

| 字段 | 类型 | 语义 / 取值 | 布局与说明 |
|---|---|---|---|
| `flags` | `block_flags`（uint32 位域） | `designated`、`update_temperature`、`update_liquid`、`update_liquid_twice`、`repath_on_freeze/melt`、`has_aquifer`、`check_aquifer`、`may_have_item/material_spatter`、`has_magma_close/far`、`has_river_high/medium/low` | 标量，`df.block.xml:2-21`、`230` |
| `block_events` | `stl-vector<block_square_event*>` | 矿脉/冰/草/泼溅/足迹/世界建筑/设计优先级 | 多态指针容器，`231-232` |
| `block_burrows` | `df-linked-list<block_burrow_link>` | 该块关联的 burrow 位掩码 | 侵入式链表，`234` |
| `local_feature` / `global_feature` / `global_feature_sq` | int32 | 局部/全局地物索引 | `236-238` |
| `dsgn_check_cooldown` / `default_liquid` | int32 / `tile_designation` 位域 | 设计检查冷却、边缘液体类型 | `241-242` |
| `items` | `stl-vector<int32_t>` | 地面物品 ID 列表（`ref-target='item'`） | `244` |
| `flows` | `stl-vector<flow_info*>` | 液体/气体/雾等流动对象 | `245` |
| `flow_pool` | `flow_reuse_pool` | 内嵌（注释确认为 inline） | `247` |
| `map_pos` / `region_pos` | `coord` / `coord2d` | 区块瓦片坐标、所属中观区域坐标 | `249-250` |
| `tiletype[16][16]` | `tiletype`（uint16） | 地形码，默认 `OpenSpace` | 内嵌 2D 数组，`256-261` |
| `designation[16][16]` | `tile_designation`（uint32 位域） | 挖掘/平滑/隐藏/光照/露天/地下/含水层/生物群系/地层次序等 | `262-266` |
| `occupancy[16][16]` | `tile_occupancy`（uint32 位域） | 建筑占位、单位/物品占位等 | `267-271` |
| `fog_of_war[16][16]` | uint8 | 冒险模式迷雾 | `273-277` |
| `path_cost[16][16]` | int32 | 洪泛寻路代价：`256*cost`（直行）、`362*cost`（对角） | `276-281` |
| `path_tag[16][16]` | uint16 | 洪泛同步标记，每轮自增，回绕清 0 | `282-287` |
| `walkable[16][16]` | int32 | `levelmap`：0 不可走；A、B 同非零值表示可互达 | `288-293` |
| `map_edge_distance[16][16]` | int16 | 距可走地图边缘的距离（边缘=1，向内每 10 格 +1，隧道 0） | `294-299` |
| `temperature_1/2[16][16]` | uint16 | 当前/常态温度 | `301-310` |
| `lighting[16][16]` | uint16 | 光照 | `312-316` |
| `liquid_flow[16][16]` | `tile_liquid_flow`（uint16 位域） | 液流方向 | `317-321` |
| `region_offset[9]` | int8[9] | 9 个邻接生物群系参考（对应 `BiomeOffset`） | `323-326` |

**容器选型分析**：`designation`/`occupancy` 用位域而非独立布尔数组，使单瓦片语义检查是一次 `whole & mask`；`items` 用 ID 而非指针，避免 DF 内存重分配导致指针失效；`block_events` 用多态指针但只在需要时遍历，且 DFHack 总是先 `SortBlockEvents` 按类型分流再处理（`Maps.h:436-446`）；`path_cost/path_tag/walkable/map_edge_distance` 是寻路缓存层，注释明确它们由地图变化后重建。

### 6.2 单位与单位容器

来源：`library/xml/df.unit.xml:1166-1205`、`2606-2890`、`3168-3178`；`library/modules/Units.cpp:144-147`、`check_missing`。

| 字段 | 类型 | 语义 | 说明 |
|---|---|---|---|
| `id` | int32 | 全局唯一 ID（`global_id`） | `key-field`，`unit::find(id)` 二分 `units.all` |
| `name` | `language_name` | 组合名（词、语言、部件） | 名字生成/翻译走 `Translation` |
| `race` / `caste` / `sex` | int32 / int16 / enum | 物种、亚种（`caste_raw`）、性别 | `caste` 用 `aux-value='$$.race'` 约束 |
| `pos` | `coord` | 位置（笼中单位需 `Units::getPosition` 解析容器） | `Units.cpp:777-785` |
| `profession/profession2` | enum int16 | 当前/原职业 | 默认 `STANDARD` |
| `flags1..4` | 四个位域 | `inactive` 等；`isActive` 仅看 `flags1.bits.inactive`（`Units.cpp:144-147`） | `df.unit.xml` |
| `path {dest, goal, path}` | `coord` / `unit_path_goal` / `coord_path` | 当前寻路目的地、目标类型、路径点序列 | `df.unit.xml:2637-2642` |
| `actions` | `stl-vector<unit_action*>` | 动作队列（移动/工作/攻击/攀爬/交谈等 29 种联合体数据） | `2873`、`1166-1205` |
| `job.current_job` | `job*` | 当前工作指针 | `2782` |
| `counters.job_counter` | int32 | 工作等待/进度计数器 | `2877`；job 注释引用它 |
| `counters.death_cause/death_id` | enum / int32 | 死亡原因与事件 ID | `2880-2881` |
| `counters.{winded,stunned,unconscious,suffocation,webbed}` | int16 | 身体状态计时 | `2883-2887` |
| `body.wounds` / `blood_count` / `infection_level` | 容器/标量 | 伤口、血液、感染（注释：≥300 导致流血） | `2798-2830` |
| `emit`/`soul`/`personality`/`needs`/`thoughts` 等 | 复合体 | 人格、需求、情绪、心理（与 `historical_figure` 交互） | 同文件后段 |
| `syndromes.active` | `stl-vector<unit_syndrome*>` | 生效中的病征（带起始年/季节 tick） | `3030`；`EventManager.cpp:1000-1008` |
| `inventory` | `stl-vector<unit_inventory_item*>` | 携带/穿戴物品（`mode/body_part_id/wound_id`） | `EventManager.cpp:1069-1115` |

**容器**：`unit_handlerst`（`df.unit.xml:3168-3178`）的 `all` 是有序 ID 向量（`find` 依赖 `binsearch_in_vector`，`StructType.pm:88-96`），`active` 未排序（注释：entry 0 是冒险者），`other` 是 `df-other-vectors-type` 按枚举索引；`temp_save` 带 `has-bad-pointers='true'`（提示交互器不要盲目解引用）。`unit` 是虚方法类（`class-type`，有虚表，`virtual_cast` 可做严格类型判断），但它本身不继承子类；多态主要靠 `building`/`item`/`activity_event` 等类层次。

### 6.3 工作与工作容器

来源：`library/xml/df.job.xml:1462-1475`、`1726-1807`。

| 字段 | 类型 | 语义 | 说明 |
|---|---|---|---|
| `id` | int32 | 全局工作 ID（`key-field`，初始 -1） | `1727` |
| `list_link` | `job_list_link*` | 侵入式链表节点（`df-linked-list`） | `1728`、`1725` |
| `posting_index` | int32 | 在 `world.jobs.postings` 的招工条目索引；`-1` 表示未发布/已分配 | `1731`；`EventManager.cpp:521-554` 用它判断“已开始” |
| `job_type` / `job_subtype` | enum | 工作类型（挖掘、建造、搬运、锻造、收获等）与手术子类 | `1733-1734` |
| `pos` | `coord` | 工作位置 | `1736` |
| `completion_timer` | int32 | 完成倒计时；`-1` 表示未在计时（注释：`unit.counters.job_counter < 0` 时置 -1） | `1737` |
| `maxdur` | int32 | 最大时长（注释：未初始化） | `1738` |
| `flags` | `job_flags` 位域 | `repeat`、`suspend`、`working`（注释：不用于食物/入库）、`item_lost` 等 | `1723`、`1462-1475` |
| `mat_type/mat_index` | int16/int32 | 所需材料（`mat_index` 注释：联合体，可存染料颜色） | `1740-1742` |
| `reaction_name` / `order_id` | string / int32 | 定制反应名 / 管理订单（`manager_order`）引用 | `1747`、`1774` |
| `items` | `stl-vector<job_item_ref*>` | 已附加的物品引用（含角色） | `1752` |
| `specific_refs` / `general_refs` | `stl-vector<specific_ref*>` / `stl-vector<general_ref*>` | 指向建筑/单位/区域/物品/清单等的通用/特定反向引用 | `1754-1755` |
| `job_items` | `job_reqst` | 工作的物品/材料过滤器集合 | `1757` |
| `guide_path` / `cur_path_index` | `coord_path` / int32 | 工人前往工作的路径与进度 | `1759-1760` |
| `spec_loc` / `art_spec` | `coord` / 复合体 | 特定位置、艺术规格（类型/ID/子 ID） | `1762-1772` |

**`job_handler` 与招工/申请机制**：`list` 为侵入式链表（O(1) 插入删除、迭代不快）；`postings` 为值向量且注释“条目永不删除”（`1797-1799`），`job_postingst.idx` 等于自身在向量中的位置（`1780-1781`）——这意味着 **posting 索引是稳定的槽位号**，可被外部与任务互相引用；`job_application_binary_heapst` 是一个静态容量 2000 的二叉堆（`1792-1796`），注释承认其用途“看起来像某种优先队列”。从 `job_applicationst` 的 `{applicant: unit*, posting_index, value}`（`1789-1789`）可推断：工人申请按 `value` 入堆，由 DF 取最优者分配；堆满 2000 即上限 [推断，依据字段名与注释]。

**分布式反向引用**：DF 用 `general_ref`/`specific_ref` 让任务、单位、建筑、物品互相指向而不持有所有权；`References::createGeneralRef(type)`（`library/include/modules/References.h:8`）可动态构造引用对象。`Job::disconnectJobGeneralRef` 的注释警告“若返回 false，说明遇到了该方法不认识的引用类型，恭喜你，请报告并修复”（`Job.h:67-68`）——这揭示引用类型是开放集合，工具必须显式处理未知类型。

### 6.4 布局与反射：从 XML 到 C++ 与 Lua

- **两种指针策略并存**：DF 结构内大量裸指针（`pointer`/`pointer is-array`）、STL 容器（`stl-vector`、`stl-string`、`stl-vector pointer-type`）、`df-linked-list`、`df-flagarray`、固定数组（`static-array count=N`）、位域（`bitfield-type`）与带 `union-tag-attr` 的联合体。XML 同步记录两类元数据用于代码生成与工具：`ref-target`（ID 指向的目标类型）、`aux-value`（联合外键）、`instance-vector` + `key-field`（生成 `find(id)`）、`since='vX.Y.Z'`（字段引入版本，用于跨版本兼容与代码生成裁剪/注释）、`has-bad-pointers='true'`（提示字段可能含非法指针）。
- **编译期/运行时分离**：`codegen.pl`（`library/xml/codegen.pl:1-90`）读取全部 `df.*.xml`，先做 `lower-1.xslt/lower-2.xslt` 归一化，再由 `StructType.pm/Enum.pm/Bitfield.pm/StructFields.pm` 生成 C++ 头文件、`static.inc`、`static.enums.inc` 与 Lua 反射元数据；全局对象地址表 `symbols.xml` 单独在运行时由 `VersionInfoFactory` 按 OS、MD5/PE 哈希匹配加载（`library/include/VersionInfo.h:31-40`、`getAddress`，`106-140`）；`DataStatics.cpp:22-32` 通过 `#include "df/static.inc"` 与 `INIT_GLOBAL_FUNCTION_ITEM` 把地址写入 `df::global::*` 指针，缺失的全局量检查由 `REQUIRE_GLOBAL` 宏在插件加载期完成（`PluginManager.h:324-330`，`PluginManager.cpp:351-365`）。
- **运行时类型身份（DataIdentity）**：`identity_type` 枚举列出 16 种类型（GLOBAL/FUNCTION/PRIMITIVE/POINTER/CONTAINER/BITFIELD/ENUM/STRUCT/CLASS/BUFFER/STL_PTR_VECTOR/OPAQUE/UNION 等，`DataDefs.h:53-70`）；`type_identity` 提供 `lua_read/lua_write/build_metatable/allocate/copy/destroy` 虚接口（`DataDefs.h:82-135`）；`struct_identity` 保存字段数组与偏移；`virtual_identity`（`DataDefs.h:386-480`）额外绑定 vtable 指针、子类关系与 vtable 拦截表，并用 `static unordered_map<void*, const virtual_identity*> known` 与 `name_lookup` 做“对象→类型”“名字→类型”双向索引。`strict_virtual_cast<T>` / `virtual_cast<T>` 即通过 vtable 身份在运行时校验转换（`DataDefs.h:482-493`）。
- **Lua 反射**：`LuaTypes.cpp` 为每个结构体建元表，`meta_struct_index`（`LuaTypes.cpp:558-588`）→ `find_field`（`361-380`）→ `lookup_field`（`345-354`）；`meta_struct_newindex` 写字段（`631-643`）；迭代 `pairs` 走 `meta_struct_next`（`644`）。每次读取子结构或容器元素都会 `push_object_ref` 新建一个 userdata（`LuaTypes.cpp:466/504/575` 等）。`LuaWrapper.cpp` 提供把 C++ 成员函数/自由函数包装成 Lua 函数的机制（`WRAPM/WRAPN` 宏与 `FunctionReg` 表，`LuaApi.cpp:3753+`），`LuaTools.h` 提供 `CheckDFObject`/`Push`/`CheckDFAssign` 等类型转换。`docs/dev/performance-plan.rst:150-170` 明确指出这套代理对象每 tick 产生大量 userdata 分配与双层字段查找，是性能瓶颈之一。

### 6.5 本章关键发现

1. **热数据 AoS + 内嵌定长数组，外围多态与 ID 容器**：`map_block` 把 16×16 的 tiletype/designation/occupancy/temperature/path 等全部内嵌（`df.block.xml:256-330`）；动态内容才用 `stl-vector`/多态指针/链表。
2. **ID 查找=二分有序向量，无哈希索引**：`find(id)` 由 `StructType.pm:52-100` 生成，默认对 `instance-vector` 做 `binsearch_in_vector`；对 `world->items.all`、`world->status.reports` 的增量读取也靠 `binsearch_index`（`EventManager.cpp:854-855`、`1170`）。因此外部若破坏 `all` 的顺序会破坏查找 [观察：代码注释未声明排序约束，但算法依赖]。
3. **posting 槽位永久 + 申请二叉堆**：`job_handler.postings`“条目永不删除”（`df.job.xml:1799`）、`job_application_binary_heapst` 容量 2000（`1792-1796`）是任务分配/排队模型的直接证据。
4. **反射层是全功能但高开销的类型系统**：`type_identity`/`struct_identity`/`virtual_identity` 三层层级（`DataDefs.h:82-480`）同时服务 C++ 类型判断、Lua 字段读写与 vtable 挂钩。

## 7. 架构范式与解耦机制

### 7.1 范式画像

DFHack 不是 ECS，也不是纯 OOP 工具集，而是“**对既有 OOP 游戏引擎的反射式外挂框架**”。按占比大致可归为：

| 范式 | 在 DFHack 中的体现 | 证据 |
|---|---|---|
| 原始 OOP + AoS（被观测对象） | DF 的虚方法类层次（`viewscreen_*`、`building_*`、`activity_event_*`、`block_square_event`）、侵入式链表、位域 | `df.unit.xml`、`df.building.xml`、`df.block.xml:38-226` |
| 数据驱动 / 模式编译 | df-structures XML 是唯一事实源，编译期生成 C++ 与 Lua 元数据；文档、工具标签与帮助也由 rst + Lua `--@` 元数据驱动 | `library/xml/codegen.pl`、`library/lua/helpdb.lua:5-90`、`docs/dev/Structures-intro.rst` |
| 外观/门面（Modules） | 30 个无状态命名空间，把裸结构操作封装为 `Maps::getTileType`、`Units::teleport`、`Buildings::findAtTile` 等语义 API | `library/modules/*.h` |
| 插件注册表 + 能力表 | `PluginManager` 以 `dlopen` 加载 `.plug` 动态库，按约定导出 `plugin_name/plugin_init/plugin_onupdate/plugin_onstatechange/plugin_enable/plugin_rpcconnect/...`，再登记命令表、Lua 命令/函数/事件表、RPC 方法 | `PluginManager.h:244-262`、`PluginManager.cpp:244-400`、`743-797` |
| 事件总线（两层） | C++ 层 `EventManager`（轮询式 15 类事件 + TICK 定时队列）；状态机事件 `onStateChange` 扇出到插件/EventManager/建筑缓存/Lua；Lua 层 `dfhack.onStateChange` 事件对象 + `dfhack.timeout` | `EventManager.h`、`Core.cpp:1817-1933`、`LuaTools.cpp:2111-2185` |
| 解释器内嵌 + 命令分发 | 单一核心 `lua_State`；控制台命令先查硬编码内建命令（`help/load/enable/ls/plug/alias/keybinding/script/...`），再查别名，再查插件命令，最后按名找 `scripts/<name>.lua` 执行 | `Core.cpp:715-867`、`Core.cpp:321-342` |
| 钩子式 AOP（拦截器） | `VTableInterpose` 替换虚表项并按优先级链式调用；`GUI_HOOK_DECLARE/DEFINE`（如 `Screen::Hooks::set_tile`、`Gui::Hooks::depth_at`）提供可插拔钩子 | `VTableInterpose.h:40-216`、`Screen.cpp:241`、`Gui.h:229-236` |
| 覆盖层 UI 框架（Lua OOP） | `gui.lua` 用 `defclass` 实现的 View/Screen/ZScreen/Painter 与 `gui/widgets` 控件树，`overlay` 插件通过 vmethod 拦截把 Lua 控件注入 DF viewscreen 的 `logic/feed/render` | `library/lua/gui.lua`、`plugins/overlay.cpp:42-240`、`plugins/lua/overlay.lua` |

### 7.2 插件契约与加载流程

`Plugin::load`（`PluginManager.cpp:244-400`）的检查顺序本身是重要的工程约束：

1. 状态机 `PS_UNLOADED → PS_LOADING → PS_LOADED/PS_UNLOADED/PS_DELETED`，在 `CoreSuspender` 保护下打开动态库；
2. 强制符号检查：`plugin_name`、`plugin_version`、`plugin_abi_version`、`plugin_self`、`plugin_init`、`plugin_globals`（`PluginManager.cpp:285-299`）；
3. 校验 ABI 版本与 `plugin_version == DFHack::Version::dfhack_version()`（`310-326`），不匹配直接拒绝；`plugin_git_description` 不一致只警告（`327-338`）；
4. 校验 `plugin_globals` 中每个全局名都存在于 `VersionInfo`（`351-365`），缺失则拒绝加载——这让插件对 DF 版本差异的依赖在加载期就暴露；
5. 查找可选回调并 `index_lua`（`369-374`）；调用 `plugin_init` 注册命令，成功后登记命令表；若已加载世界/地点则立即调用 `plugin_load_world_data/plugin_load_site_data`（`377-396`）。
6. 可选 `DFHACK_PLUGIN_LUA_EVENTS`/`DFHACK_PLUGIN_LUA_FUNCTIONS`/`DFHACK_PLUGIN_LUA_COMMANDS` 通过 `CommandReg/FunctionReg/EventReg` 数组导出（`PluginManager.h:74-84`，`index_lua` 在 `PluginManager.cpp:743-760` 逐个绑定）。`eventful.cpp` 用 `DEFINE_LUA_EVENT_NH_*` 宏定义事件签名（`plugins/eventful.cpp:80-115`）并导出一个事件表（`DFHACK_PLUGIN_LUA_EVENTS {...}`）。
7. `Plugin::invoke`（`PluginManager.cpp:533-578`）：命令可声明 `guard`（热键守卫，如 `Gui::anywhere_hotkey`）、`interactive`（需要交互控制台，否则返回 `CR_NEEDS_CONSOLE`）、`unlocked`（调用者自行管理锁）；否则默认构造 `CoreSuspender` 后再调用，并用 try/catch 捕获 C++ 异常避免游戏崩溃（`543-553`）。
8. `Plugin::on_update`（`605-622`）在 `plugin_is_enabled` 为假时直接跳过，在 `plugin_onupdate` 返回后执行 `Lua::Core::Reset(out, "plugin_onupdate")` 校验 Lua 栈未泄漏。

### 7.3 状态机事件扇出与“状态变更即脚本”

`Core::onStateChange`（`Core.cpp:1817-1933`）对每个事件依次执行：事件特定准备（如 `SC_WORLD_LOADED` 时 `Persistence::Internal::load`、`plug_mgr->doLoadWorldData`、`loadModScriptPaths`、`script-manager.reload(true)`、写 `save/<dir>/events-dfhack.log`；`SC_MAP_LOADED` 时若 `World::IsSiteLoaded()` 调 `doLoadSiteData`）→ `EventManager::onStateChange` → `buildings_onStateChange` → `plug_mgr->OnStateChange` → `Lua::Core::onStateChange` → `handleLoadAndUnloadScripts`。后者（`Core.cpp:1776-1815`）把 `SC_WORLD_LOADED/UNLOADED/MAP_LOADED/UNLOADED` 映射到别名表 `onLoad/onLoadWorld/onWorldLoaded` 等，到 `dfhack-config/init/` 与存档 `init/` 目录按排序加载 `*.init` 文件（并先加载 `default.<name>.init`）。`SC_CORE_INITIALIZED` 时加载 mod 脚本路径、刷新 `helpdb` 与 `script-manager`（`1853-1859`）。这条链路使“重载配置/脚本”不需要重启游戏。

### 7.4 Lua 脚本的模块化与“环境隔离”

- **脚本即命令**：`runLuaScript` 调用 Lua 全局 `dfhack.run_script(name, args...)`（`Core.cpp:321-342`）；`dfhack.lua` 的 `run_script_with_env`（`library/lua/dfhack.lua:1078-1135`）为每个脚本维护独立环境表 `Script`（`env`、`mtime`、`run` 编译结果、`flags`），`env` 的 `__index` 指向 `BASE_G`（初始全局），文件变更时按 mtime 重新 `loadfile`；`Script:get_flags()`（`library/lua/dfhack.lua:988-1010`）解析脚本头部 `--@` 行（如 `--@ enable = true`、`--@ module = true`、`--@ alias = ...`），支持“模块”“可启用”“别名”等元数据；`dfhack.script_environment(name, strict)`（`1061-1076`）返回已加载模块环境，用于脚本间共享代码；`dfhack.enable_script/disable`（`1048-1056`）以 `enable=true` 标志重跑脚本，由 `script-manager` 扫描所有带 `isEnabled()` 的模块脚本维护启用表（`library/lua/script-manager.lua:15-75`）。
- **Lua 沙箱与安全硬化**：`Lua::Open` 在打开标准库后，把 `io.popen` 与 `os.execute` 置为 `nil`（`LuaTools.cpp:1934-1945`），并替换 `print`、`coroutine` 部分函数与 `os` 表；`dfhack.lua` 再把全局环境拆成 `BASE_G` 只读基础与可写当前环境（`1947-1963`），脚本环境以 `BASE_G` 为 `__index`。这与远程接口默认只监听 `127.0.0.1`（`RemoteServer.cpp:479-508`）共同构成安全基线。
- **错误与中断**：Lua 以 `LUA_MASKCOUNT` 计数钩子 `interrupt_hook` 周期性检查 `lstop`（`LuaTools.cpp:506-526`），`Lua::Interrupt(force)` 可强制中断失控脚本（`548-558`）；`lua_api` 中 `dfhack.pcall/safecall/qerror` 等（`dfhack.lua:127-190`）提供统一错误语义；`RunCoreQueryLoop`（`LuaTools.cpp:1241-1310`）让交互式命令（如 `lua` 解释器、`dfhack.lineedit`）在协程中可让出并在释放 `CoreSuspender` 后等待控制台输入，再重新加锁恢复——这是“持锁等待输入会死锁”的正确解法（`docs/dev/CoreSuspender.rst:330-350`）。

### 7.5 本章关键发现

1. **命令分发是四级链**：内建命令（硬编码 switch，`Core.cpp:737-800`）→ 别名（`RunAlias`）→ 插件命令（`PluginManager::InvokeCommand`）→ Lua 脚本（`findScript(first + ".lua")`）；找不到时还会给出“是未加载的插件/实现了多少命令/是不是拼错”的提示（`Core.cpp:811-862`）。
2. **插件加载是强校验门**：ABI/版本字符串必须完全一致，必需全局量缺失即拒载（`PluginManager.cpp:310-365`）；可选回调通过 `LookupPlugin` 逐个解析，缺省即退化功能（`369-374`）。
3. **状态事件是跨语言、跨子系统的单一扇出点**：`onStateChange` 顺序固定（`Core.cpp:1917-1928`），而“状态变化→自动执行脚本”通过 `handleLoadAndUnloadScripts` 与 `dfhack-config/init/*.init` 实现配置即代码（`1776-1815`）。
4. **Lua 环境隔离支持热重载**：脚本按 mtime 缓存编译结果与环境表，并支持 `--@` 元数据声明启停/模块/别名（`dfhack.lua:988-1135`）。

## 8. 性能优化、并发与 GPU

### 8.1 线程模型与锁协议

- **线程**：DF 自身模拟线程（`dfhooks_update` 在此调用）+ 渲染/SDL 线程（`dfhooks_sdl_event/sdl_loop/init/shutdown` 在此）；DFHack 再创建控制台 IO 线程（`fIOthread` 或非交互模式的 `fInitthread`，`Core.cpp:1437-1458`）、RPC 监听线程与每连接服务线程（`ServerMain::listen`，`RemoteServer.cpp:520-531`）、热键管理线程（`HotkeyManager::hotkey_thread`，`Hotkey.h:73`）、插件自建线程。
- **协作式核心锁**：`CoreSuspendMutex`（`std::recursive_timed_mutex`）、`CoreWakeup`（`condition_variable_any`）、`ownerThread`（原子 thread::id）、`toolCount`（原子计数）（`Core.h:361-366`）。模拟线程在 `InitSimulationThread` 通过线程局部 `MainThread::suspend().lock()` 长期持有锁；`Core::Update` 末尾 `CoreWakeup.wait(MainThread::suspend(), [this]{ return toolCount.load()==0; })` 在无工具等待时只做一次原子 load 立即返回（`Core.cpp:1662-1664`）；`CoreSuspender` 构造时先 `toolCount++` 再 `lock()`，析构时恢复 `ownerThread`、若为最外层则 `Lua::Core::Reset` 清栈、解锁并 `toolCount--`，归零时 `notify_one`（`Core.h:478-520`）。`Core::getLuaState()` 断言调用线程持有锁（`Core.h:242-245`）。
- **不可持锁的线程**：`CoreSuspenderBase` 构造断言 `df_render_thread != this_thread`（`Core.h:392-400`）；文档明确渲染线程从不取锁（`docs/dev/CoreSuspender.rst:40-60`）。`ConditionalCoreSuspender` 用 `try_lock_for(100ms)`（`Core.h:493-505`）。
- **并发代价**：持锁期间模拟线程停摆，长临界区表现为掉帧/冻结；每帧只有一个让出点；`toolCount` 在条件锁失败时也会短暂让模拟线程误以为有工具等待（`docs/dev/CoreSuspender.rst:180-230`）。RPC 可用 `CoreSuspend/CoreResume` 跨多次调用钉住锁实现批量原子操作（同文档“RPC batching”）。

### 8.2 性能测量设施

- `PerfCounters`（`Core.h:83-131`）记录：`elapsed_ms`、`total_update_ms`、`update_event_manager_ms`、`update_plugin_ms`、`update_lua_ms`、`total_keybinding_ms`、`total_overlay_ms`、按事件类型与插件的耗时映射、`update_lua_per_repeat`、`overlay_per_widget`、`zscreen_per_focus`，以及 1000 帧环形 `recent_ticks` 计算未暂停 FPS（`getUnpausedFps`，`Core.h:120-131`）。`onUpdate` 三个阶段分别 `incCounter`（`Core.cpp:1679-1695`）；`incCounter` 在暂停且非 `ignorePauseState` 时不累计（`Core.h:108-113`）。
- Lua 通过 `dfhack.internal.getPerfCounters()` 暴露 8 张表（`LuaApi.cpp:4714-4743`）；`script-manager` 有 `print_timers` 并在每次保存时写到 `save/current/dfhack-perf-counters.dat`（`Persistence.cpp:245-251`）。`repeat-util.scheduleEvery` 调 `dfhack.internal.recordRepeatRuntime(name, now_ms)` 把定时回调耗时记入 `update_lua_per_repeat`（`repeat-util.lua:39-44`）。

### 8.3 已知性能瓶颈与作者结论（来自 `docs/dev/performance-plan.rst`）

该文档给出 2026-01 的 Intel VTune（`r120ue`，约 2.4 万个 `CPU_CLK_UNHALTED.THREAD` 采样）分析：

- DFHack 侧代码约占采样 CPU 的 21%：`lua53.dll` 3322、`dfhooks_dfhack.dll` 1750、插件合计约 110（`performance-plan.rst:13-16`）；DFHack 占约 11% 的 `STALLS_L3_MISS` 与 11% 的 DTLB `WALK_ACTIVE`（`17-18`）。
- 最大 Lua 停顿来自数据结构布局而非解释器分派：`luaH_getshortstr`（哈希链遍历）、`luaD_precall`、`lua_geti`、`luaH_next`（`pairs` 迭代）、`lua_getmetatable`、`luaC_checkfinalizer`（`19-23`）。
- C++ 侧：MSVC `std::_Hash`/`std::_Tree` 内部、`std::string` 构造析构、`matchFocusString`、`Units::isActive`（`32-34`）。
- 工作假设：DF 自身每 tick 的内存流量把 DFHack 工作集几乎全部逐出 L3，每 tick 从“冷”开始，每次指针追逐付满缺失延迟；目标是让每 tick 的冷遍历**顺序化**（可被预取器跟踪）并缩短依赖加载链（`36-43`）。文档承认“覆盖层（overlay）处理是每 tick 预算的主导”尚未被直接证明（`43-44`）。
- 明确否定的方向：**PGO/LTO**（会改变代码生成假设，破坏 vtable interpose/binpatch 机制，需专门验证，暂缓）；**大页**（仅作可选路径，需 `SeLockMemoryPrivilege`/THP，必须可回退）；**LLVM/自定义 Lua JIT（如 Ravi）**（停顿在 `ltable/lgc/ldo` 数据布局与状态迁移，不在 `lvm` 分派，且需复刻 `lua_lock` 线程补丁、`LUA_MASKCOUNT` 中断钩子、可让出的 pcall 与调试钩子）；**LuaJIT**（数据布局最佳但语义为 Lua 5.1，与 5.3 语料不兼容）（`52-70`）。
- 具体行动项：在 tick 入口软件预取 `G(State)`/registry/协程栈与 `ci`（`139-142`）；对 `meta_struct_index → find_field → lookup_field` 做 `(fieldtable, TString*)` 直接映射缓存或按类型为字段名分配稠密索引（`150-160`）；减少每次嵌套访问的 userdata 分配（`162-170`）；提升中断钩子间隔、调 Lua GC 参数、审计每帧字符串与哈希表迭代（`99-113`）。

**文档与代码不一致 [观察]**：`performance-plan.rst:100` 称 `interrupt_init` 无条件安装 `LUA_MASKCOUNT, 256`（引用 `LuaTools.cpp:508`），而当前源码 `LuaTools.cpp:507-510` 安装的是 `LUA_MASKCOUNT, 16384`。文档中的行号/参数已滞后，引用时以代码为准。

### 8.4 面向数据的设计取舍（已在代码中落地的“防卡”手段）

1. **事件轮询节流**：`EventManager::manageEvents` 只对有空闲处理器的类型执行，非 TICK 事件按监听者 `freq` 最小值的间隔跳过（`EventManager.cpp:440-456`）；像 `BUILDING` 默认 `freq=100`（`EventManager.cpp:321-324`），`timestream` 覆盖 `CYCLE_TICKS` 注释建议用互不相同的质数周期避免同 tick 撞车（`persistent_per_save_example.cpp:68-78`）。
2. **小集合用连续内存**：`manageJobStartedEvent` 用有序 `vector<int32_t>` + 二分而不是 unordered_set，注释明确以 200 工人 × 4 字节 ≈ 800 字节驻留缓存为例（`EventManager.cpp:527-538`）。
3. **增量定位而非全扫**：`manageItemCreationEvent` 用 `*item_next_id` 高水位 + `binsearch_index` 从上次位置起扫（`EventManager.cpp:846-889`）；`manageReportEvent`/`manageInteractionEvent` 同理用 report id 二分起扫（`1165-1185`、`1487-1505`）。
4. **写时缓存与脏位回写**：`MapCache` 的 5 个脏位（`MapCache.h:332-336`、`MapCache.cpp:766-810`），只回写改动过的块与瓦片；`Block` 延迟解析 `tiles/basemats/ice/con`（`MapCache.cpp:172-237`）。
5. **远程增量同步**：`RemoteFortressReader` 用 `fletcher16` 对每块 `tiletype`（16×16×sizeof(tiletype)）、`designation`、`building` 占位、`spatter` block events 与 `item` 做校验，只有哈希变化才重发（`remotefortressreader.cpp:651-767`，`ResetMapHashes` 清表）。对物品与刻画的同步同样有哈希表（`itemHashes`、`engravingHashes`，`735-765`）。
6. **渲染侧**：DF 自身使用 `renderer_2d_base` 的 `texture_fullid → SDL_Texture*` 缓存与按格 diff（`g_src-notes.rst:440-470`、`480-512`）；DFHack overlay 只在 `Screen::paintTile` 写入 `gps` 缓冲（`Screen.cpp:119-255`），由 DF 的渲染线程批量合成。

### 8.5 本章关键发现

1. **协作式锁而非挂起线程**：模拟线程长期持有 `CoreSuspendMutex`，每帧末尾在 `CoreWakeup.wait` 处按 `toolCount==0` 条件让出；外部线程 `CoreSuspender` 最多等一帧（`Core.h:361-366`、`Core.cpp:1662-1664`、`docs/dev/CoreSuspender.rst:15-40`）。
2. **性能归因基础设施先于优化**：`PerfCounters` 12 类计时与 1000 帧环形历史 + `getPerfCounters` Lua 暴露 + 保存时落盘（`Core.h:83-131`、`LuaApi.cpp:4714-4743`、`Persistence.cpp:245-251`）。
3. **标注的瓶颈是 C↔Lua 代理层的分配与指针追逐，而非 Lua 计算本身**；VTune 数据（21% CPU、11% L3 miss）与“DF 冲刷 L3”假设见 `performance-plan.rst:13-44`。
4. **PGO/LTO、LuaJIT、JIT、大页均被有理由地推迟或限制**（`performance-plan.rst:52-70`），反映“二进制/虚表挂钩机制对代码生成高度敏感”的架构代价。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 DF 存档与 DFHack 的“旁路持久化”

DFHack 不解析也不改写 DF 的 `world.dat`/存档主体；它沿两条路径持久化自己的状态：

1. **每个存档目录下的旁路 JSON 文件**：`Persistence::Internal::save`（`Persistence.cpp:202-251`）在世界已加载时写 `save/current/dfhack-<name>.dat`：
   - `dfhack-status.dat`：DF 版本、DFHack 版本/提交、是否正式版/预发布、构建 URL、世界名（本地名与英文名）、世界生成时版本 `world->original_save_version`、上次保存版本 `world->save_version`、当前加载版本 `*df::global::version`（`214-242`）；
   - `dfhack-world.dat`（`WORLD_ENTITY_ID = -30000`）与 `dfhack-entity-<id>.dat`：每个实体/世界的持久条目序列化为 JSON 数组，每条含 key、7 个整数槽、字符串与 `fake_df_id`（`244-254`）；
   - `dfhack-perf-counters.dat`：调用 `script-manager.print_timers` 写入性能统计（`245-251`）。
   文件名经 `filterSaveFileName` 只保留字母数字与 `- _`（`Persistence.cpp:180-186`）。加载发生在世界加载事件 `SC_WORLD_LOADED` → `Persistence::Internal::load`（`Core.cpp:1857`、`Persistence.cpp:296-333`），`SC_WORLD_UNLOADED` 时 `clear`（`Core.cpp:1927-1934`、`Persistence.cpp:171-178`）。`getUnsavedSeconds()` 记录距上次保存/加载的真实秒数（`Persistence.cpp:434-437`）。
2. **写回 DF 对象的“伪 ID”**：`PersistentDataItem::fake_df_id()` 分配负 ID（从 -101 起递减，`Persistence.cpp:57`、`World.cpp:306-336`），用于在 `map_block.block_events` 里创建 `block_square_event_world_constructionst` 成员来存 TileMask（`World.cpp:306-336`）。这是 DFHack 借 DF 自身结构存放“每瓦片位图”的技巧，但条目本身仍落在 JSON 文件，而非 DF 存档对象里 [观察：由 `Persistence.cpp:244-254` 与 `World.cpp:306-336` 对照得出]。

`PersistentDataItem` 对外接口（`Persistence.h:44-160`）：`isValid()`、`entity_id()`、`key()`、`val()`（string）、`ival(i)`（`NumInts = 7`）、`get_int/set_int/get_bool/set_bool/get_str/set_str`（`66-87`），另有已废弃的二进制打包接口（`pdata<N>`、`get_uint7/set_int7`、`get_uint28/set_int28`），注释说明 DF 序列化不能含 NUL 字节，故用“每字节最低位置 1”的位技巧（`91-160`）。`World::Add/GetPersistent{Entity,World,Site}Data` 以实体 ID、`WORLD_ENTITY_ID`、当前站点 ID 为命名空间（`World.h:95-125`，`World.cpp:254-304`）；按 key 范围/前缀查询利用 `std::multimap<std::string, ...>` 的 `lower_bound` 做区间扫描（`Persistence.cpp:400-432`，`World.cpp:279-296`）。

**对自研的启示**：这是“**外部工具数据不进主存档，而存旁路 JSON 并以 (entity_id, key) 索引**”的干净方案：不碰 DF 的序列化格式，不会因 DF 存档版本升级而破坏；代价是文件和 DF 存档分属两处，玩家手动备份/迁移存档时必须一并带上 `dfhack-*.dat`，且 `fake_df_id` 与 DF 对象的耦合只在内存中重建 [推断]。

### 9.2 配置与启动脚本的数据驱动

- **配置目录**：`getConfigPath() = <install>/dfhack-config`（`Core.h:272-280`），首次初始化时 `InitSimulationThread` 若 `dfhack-config` 不存在则从 `data/dfhack-config` 递归拷贝（`Core.cpp:1329-1372`；默认文件样例见 `data/dfhack-config/`）。默认 `.init` 文件（`default.dfhack.init`、`default.onLoad.init`、`default.onMapLoad.init`、`default.onMapUnload.init`、`default.onUnload.init`）各自 `script hack/init/*.default.init`，真正的默认命令在 `data/init/dfhack.default.init`（加载 `dfhack.keybindings.init` 与 `dfhack.tools.init`）与 `data/init/onLoad.default.init`（`require('quickfix').set_entity_race_references()`）。
- **初始化/状态脚本**：`dfhack.init`（启动后）、`onLoad`/`onUnload`/`onMapLoad`/`onMapUnload`（状态变化）按文件名排序执行，支持用户覆盖（`Core.cpp:1776-1815`、`run_dfhack_init` `Core.cpp:922-952`）；存档内还可放 `init.lua` 与 `init.d/*.lua`，由 `dfhack.lua` 的 `DFHACK_PER_SAVE` 监听器在世界加载时执行并保存环境以便卸载时调用 `onUnload`（`dfhack.lua:1225-1265`）。
- **脚本搜索路径**：`script_paths[3]`（`Core.h:329`）分类存放内置、用户与 mod 路径；`script-paths.txt` 允许用户追加路径（`data/dfhack-config/script-paths.txt`）；`loadScriptPaths` 调 `script-manager.get_mod_script_paths` 把 mod 脚本加入第三类（`Core.cpp:535-590`）。
- **Mod 结构**：`docs/guides/modding-guide.rst:42-90` 规定 mod 目录布局：`info.txt`、`graphics/`、`objects/`（raw 与图形）、`blueprints/`、`scripts_modactive/`（仅当前存档激活时可见的脚本与 `internal/` 私有模块）、`scripts_modinstalled/`（任意世界可用的脚本）、`README.md`。`script-manager.lua:88-100` 定义 mod 目录搜索根：Steam 创意工坊 `../../workshop/content/975370/`、`<DF>/mods/`、`<DF>/data/installed_mods/`，按“后出现的同名同版本优先”的顺序遍历；“激活 mod”的脚本路径在 `SC_WORLD_LOADED` 与 `SC_WORLD_UNLOADED` 时重新计算（`Core.cpp:1859`、`1929-1933`、`loadModScriptPaths` `Core.cpp:569-590`），使同一套全局脚本可随存档切换生效的 mod 集 [归纳]。
- **帮助与文档生成**：工具文档写在 `docs/plugins/<name>.rst` 与脚本头部的 `[====[ ... ]====]` 长帮助，配 `--@` 元数据；`helpdb.lua` 从 `hack/docs/docs/tools/`（渲染后的 txt）与脚本源加载，`entry_types` 区分 builtin/plugin/command，`HELP_SOURCES` 区分 rendered/plugin/script/stub（`helpdb.lua:5-90`）；`data/base_command_counts.json` 记录命令使用频次的基数（如 `manipulator: 75`、`autolabor: 59`、`reveal: 51`），看起来用于遥测/统计或文档排序 [推断]。

### 9.3 版本适配策略

这是 DFHack 最核心的工程问题，策略分为四层：

1. **结构布局（编译期）**：字段顺序、大小、位域由 XML 描述，`since='v0.47.01'` 标注版本引入点（全 XML 广泛使用，如 `df.region.xml:845`、`df.job.xml:1731`）；DF 更新后需更新 XML 并重编 DFHack。`docs/dev/Structures-intro.rst` 明确“任何依赖这些布局的已编译代码都会在 DF 布局变化时失效，需要为每个新 DF 版本重编”。
2. **全局地址与虚表（运行时）**：`symbols.xml` 按 `symbol-table` 记录各版本/各平台/各发行渠道（Classic/Steam/Itch）的二进制时间戳、MD5/PE 哈希与 `global-address`/`vtable-address`（`library/xml/symbols.xml` 为模板，实际随安装提供），`VersionInfoFactory::loadFile` 读入，`Process` 按当前进程 MD5/PE 或内存特征匹配（`Core.cpp:1138-1154`）。匹配失败且 XML 版本与 git 不一致时 `InitMainThread` 打印“BIG, UGLY ERROR MESSAGE”提示 `git submodule update`（`Core.cpp:1156-1178`）。
3. **启动自检**：识别版本后执行全局结构体大小校验：`world`、`game`、`plotinfo`、`gps` 的 `sizeof` 必须等于 `global_table` 登记的大小，否则致命退出（可用 `--skip-size-check` 跳过，主要给 Linux 符号发现流程用）（`Core.cpp:1204-1247`）。这是“布局编译期固化”的保险丝。
4. **插件 ABI**：`dfhack_abi_version()` 与 `dfhack_version()` 双重校验；每个插件用 `REQUIRE_GLOBAL(world)` 声明所依赖的全局量，加载时逐一验证存在（`PluginManager.cpp:310-365`）。插件可在不重启 DF 的情况下 `load/unload/reload`（`Commands.cpp` 的 `load/unload/reload` 命令，`PluginManager.cpp:1009-1098`）。

### 9.4 本章关键发现

1. **DFHack 自身状态不进 DF 存档**：写在 `save/current/dfhack-{status,world,entity-N,perf-counters}.dat` 的 JSON 文件里（`Persistence.cpp:202-254`），以 `(entity_id,key)` + `std::multimap` 索引；TileMask 借 `block_square_event_world_constructionst` 与负伪 ID 存放（`World.cpp:306-336`）。
2. **配置即分层 .init/.lua 脚本**：`dfhack-config/init/default.*.init`（不可改的默认）→ 用户 `*.init`（按名排序）→ 存档 `init/init.lua` 与 `init.d/*.lua`；状态变化时由 `handleLoadAndUnloadScripts` 与 Lua `DFHACK_PER_SAVE` 自动重放（`Core.cpp:1776-1815`、`dfhack.lua:1225-1265`）。
3. **版本适配四层防线**：XML 布局（编译期）→ 符号表（运行时按哈希匹配）→ 关键结构体大小自检 → 插件 ABI/版本/全局量检查（`Core.cpp:1138-1247`、`PluginManager.cpp:310-365`）。
4. **Mod 双目录约定**：`scripts_modinstalled`（始终可见）与 `scripts_modactive`（仅激活存档可见），搜索根含 Steam 创意工坊/`mods/`/`data/installed_mods/`（`docs/guides/modding-guide.rst:42-90`、`script-manager.lua:88-100`）。

## 10. 表现层与交互/网络

### 10.1 DF 的渲染/输入管线（DFHack 所依附的底座）

依据 `docs/dev/g_src-notes.rst:391-568` 对 `graphics.h/graphics.cpp`、`renderer_2d.hpp`、`enabler_input.cpp`、`ViewBase.h` 的梳理：

- **屏幕缓冲**：`gps`（`graphicst`）持有 `screen` 字符缓冲，**列主序**索引 `x*dimy + y`，每格 8 字节（字符 1B + 前景 RGB 3B + 背景 RGB 3B + 类型 1B），并配同形状的 `long` 型 `texpos` 图层：`screentexpos`（图形瓦片）、`_lower`（垫底）、`_anchored`（跨多格的锚定瓦片，附属格带 6 位偏移与 `ANCHOR_SUBORDINATE` 标志）、`_flag`（`GRAYSCALE/ADDCOLOR/TOP_OF_TEXT/BOTTOM_OF_TEXT/ANCHOR_USE_SCREEN_COLOR` 等），以及同样一套 `screen_top`/`screentexpos_top*` 顶层缓冲（`g_src-notes.rst:398-442`）。
- **纹理缓存键**：`texture_fullid = {texpos, r,g,b, br,bg,bb, flag}`，作为 `renderer_2d_base` 的 `SDL_Texture*` 缓存键；`update_all` 全量遍历，`tidy_tile_cache` 类 LRU 驱逐（`g_src-notes.rst:443-468`、`480-512`）。
- **视口**：`graphic_viewportst` 用约 23 组平行 int32 数组表示地图层（`screentexpos`、`_background`、`_background_two`、`_floor_flag`、`_liquid_flag`、`_spatter_flag`、`_spatter`、`_ramp_flag`、`_shadow_flag`、`_building_one/two`、`_top_shadow`、`_item`、`_vehicle`、`_projectile`、`_high_flow`、`_vermin`、`_signpost`、按五方向分的 `*_creature`、`_designation`、`_interface` 等）及其 `*_old` 对照；`gps.main_viewport` + 8 个 `lower_viewport` 实现多 z 层透视；世界地图视口是 `graphic_map_portst`（`g_src-notes.rst:469-492`）。渲染线程用 `*_old` 与当前数组按格 diff，只重绘变化格（`g_src-notes.rst:450-460`、`493-512`）。
- **每帧渲染生命周期**：主线程 `do_frame` 发 `render` → 模拟线程 `swap_arrays()` → `render_things()`：沿 `gview.view.child` 链到顶层 viewscreen → `hooks_prerender()` → `currentscreen->render(curtick)` → `currentscreen->widgets.render(curtick)`（注释：widgets 故意最后渲染，因为“大多是 DFHack 的”）→ 附属指示器 → 发 `complete`；主线程随后 `display()` → diff + `SDL_RenderPresent`（`g_src-notes.rst:493-512`）。
- **输入管线**：SDL 事件在主线程转成 `KeyEvent`，经 `keymap` 翻译为 `InterfaceKey`（约 1800 个枚举）进入按 `(time, serial)` 排序的 `timeline`，模拟线程用 `enabler_inputst::get_input(now)` 取一次物理按键对应的输入集合，重复按键按 `repeatmap` 重排（`g_src-notes.rst:514-540`）。
- **视屏栈**：`viewscreenst`（`ViewBase.h:1050`）通过 `child/parent` 构成栈，核心虚方法为 `feed(set<interface_key>)`、`logic()`、`render(curtick)`；`interfacest::loop` 驱动三者。`viewscreenst::widgets` 是每屏的控件树（`g_src-notes.rst:542-566`）。

DFHack 的表现层策略因此非常清晰：**不改 DF 渲染器，只往 `gps` 缓冲写“Pen”，或往视屏栈压入自己的 `viewscreen`，或拦截现有 viewscreen 的 `logic/feed/render` 插入覆盖层**。

### 10.2 Screen / Gui 模块：像素级绘制与视屏遍历

- `Screen::Pen`（`library/include/modules/Screen.h:71-124`）是唯一绘制单元：`ch`、`fg/bg`、`bold`、`tile`（图形瓦片 id）、`tile_mode`（`AsIs/CharColor/TileColor`）、`tile_fg/tile_bg`、`write_to_lower/keep_lower/top_of_text/bottom_of_text`；提供 `color()/chtile()` 等值语义构造器。`PenArray`（`127-147`）是带 `draw(x,y,w,h,bufx,bufy)` 的矩形 Pen 缓冲。
- 绘制原语：`paintTile`（`Screen.cpp:247-252`，转发到 `doSetTile`，后者是 `GUI_HOOK_DEFINE(Screen::Hooks::set_tile, doSetTile_default)` 的钩子点，`Screen.cpp:241-245`）、`readTile`（`375`）、`paintString`（`440-457`，逐字符 `paintTile`）、`fillRect`，以及 `Screen.h:229-237` 的屏幕栈管理 `show(unique_ptr<viewscreen>, before, Plugin*)`、`dismiss(screen, to_first)`、`raise`、`hasActiveScreens`、`normalize_text_keys`、`getKeyDisplay`。`Screen.h:324-337` 的 `Screen::Hide` 可在 RAII 作用域内隐藏某个 viewscreen；`339-377` 的 `dfhack_viewscreen` 派生自 `df::viewscreen`（带每屏 focus 字符串与 `isDismissed` 等）。
- Lua 互操作：`dfhack_lua_viewscreen`（`Screen.h:378-427`，实现 `Screen.cpp:899-1100+`）把 Lua 表包装成 `df::viewscreen`：`safe_call_lua/pcall` 调用 Lua 的 `render/feed/logic` 回调（`Screen.cpp:933-1046`），`markInputAsHandled()` 通知 feed 已被消费（`1048`）；Lua API `dfhack.screen.show/dismiss/raise` 在 `LuaApi.cpp:3538-3562`、`3647-3670` 暴露。Lua 侧的 `gui.lua`（1400 行）构建 `Painter`（带裁剪矩形 `ViewRect` 的画笔，`gui.lua:266-610`）、`View`（控件树与焦点管理，`649-880+`）、`Screen`（`882-982`）、`ZScreen`（可被人为抬升的 Z 次序屏幕，`1019-1085`），`gui/widgets` 提供面板/按钮/文本/标签页等；这些是 `scripts/gui/*`（71 个界面脚本）和 `overlay` 控件的基础。
- 交互逻辑层 `Gui` 模块（`Gui.h:45-236`，`Gui.cpp` 3058 行）：
  - 视屏定位：`getCurViewscreen(skip_dismissed)` 从 `gview` 顶端沿 `child` 找；`getDFViewscreen()` 找最上层“非 DFHack 自有”的 DF 视屏（`Gui.h:196-201`）。
  - **focus 字符串**：每个 viewscreen 类型通过 `Gui.cpp:153-170` 的宏注册一个 `getFocusStringsHandler`，在 `baseFocus` 前缀上附加屏幕相关后缀（例如 `dwarfmode/Info/JOBS`、`dwarfmode/Info/CREATURES/CITIZEN`），`getFocusStrings(top)` 取最顶层及其下层直到第一个 DF 视屏（`Gui.cpp:949-1000`）；`matchFocusString(focus, top)` 先按 `top` 指针缓存结果（`cached_focus_strings`，`Gui.cpp:919-936`），缓存每帧在 `Core::onUpdate` 开头被 `Gui::clearFocusStringCache()` 清空（`Core.cpp:1677`）——因为焦点每帧可能变化且指针会被复用。
  - 选中对象提取：`getSelectedUnit/Item/Building/CivZone/Stockpile/Plant/Job/WorkshopJob`（`Gui.h:63-113`）统一从当前焦点+界面字段取对象；`makeAnnouncement/show*Announcement/addCombatReport/writeToGamelog`（`Gui.h:118-145`）往公告与报告写入；`getMousePos/getCursorPos/getViewportPos/setViewCoords/setCursorCoords` 与 `DwarfmodeDims`（`Gui.h:155-190`）读写视图坐标；`Gui::Hooks::depth_at`、`dwarfmode_view_dims` 允许插件覆写深度计算与视图尺寸（`Gui.h:229-235`）。

### 10.3 Overlay：不新开视屏的 UI 注入

`plugins/overlay.cpp`（240 行）把 Lua 控件挂到现有 DF 视屏上：

- 模板 `viewscreen_overlay<T>` 继承 `T`，用 `DEFINE_VMETHOD_INTERPOSE` 拦截 `logic()`、`feed(std::set<interface_key>*)`、`render(uint32_t)`（`overlay.cpp:77-115`）：`logic` 先调原方法再调 Lua `update_viewscreen_widgets(vs_name, this)`；`feed` 在无弹窗（`world->status.popups.empty()`）时先让 Lua `feed_viewscreen_widgets` 处理，若返回 true 则吞掉输入并 `markInputAsHandled()`，否则继续原方法；`render` 先调原方法再调 `render_viewscreen_widgets`。
- 通过 `IMPLEMENT_HOOKS(screen)` 宏对 `adopt_region、choose_game_type、choose_start_site、dungeonmode、dwarfmode、export_region、game_cleaner、initial_prep、legends、loadgame、new_arena、new_region、savegame、setupadventure、setupdwarfgame、title、update_region、world` 等视图注册优先级 100 的拦截（`overlay.cpp:117-140`）；`plugin_enable` 逐个 `INTERPOSE_HOOK(...).apply(enable)`（`153-190`）；`plugin_onupdate` 检查窗口尺寸/界面比例变化后调 Lua `reposition_widgets`，每帧调 `update_hotspot_widgets`（`220-230`），并把每个控件耗时记入 `overlay_per_widget`（`232-240`）。
- Lua 侧 `plugins/lua/overlay.lua`（695 行）：`widget_db/widget_index/overlay_config` 管理已注册控件，配置持久化到 `dfhack-config/overlay.json`（`overlay.lua:10-13`、`69-75`）；`rescan()` 遍历各脚本环境找注册的控件类（`269-345`）；`_update_viewscreen_widgets/_feed_viewscreen_widgets/_render_viewscreen_widgets` 按 focus 字符串匹配与 `overlay_onupdate_max_freq_seconds` 节流（`449-595`）；基类 `OverlayWidget = defclass(OverlayWidget, widgets.Panel)`（`606-640`）。`docs/dev/overlay-dev-guide.rst:20-110` 说明其优点：可直接画在原视屏上、不打断原按键、自带启用/禁用与位置 UI、状态自动保存与恢复，并支持 `overlay_onupdate/overlay_trigger/overlay_onenable/overlay_ondisable` 回调与 CLI `overlay trigger <name>` 触发。
- **代价 [归纳]**：overlay 需要对每个目标视屏类型 apply 三个 vmethod hook，DF 新增/改名视屏时需补 `IMPLEMENT_HOOKS`；`summary` 的 `render` 回调在每个视屏每次重绘都会进 Lua，`performance-plan.rst:43-44` 认为 overlay 处理可能占每 tick 预算大头；`overlay_onupdate` 默认每 tick 触发，需要节流参数。

### 10.4 控制台、热键与命令交互

- **控制台 IO 线程**：`fIOthread`（`Core.cpp:953-1004`）读取 `dfhack.history`，启动时执行 `run_dfhack_init`（加载 `dfhack.init` 并视 `dfhack.getHideConsoleOnStartup()` 决定是否隐藏控制台），然后循环 `con.lineedit("[DFHack]# ", command, main_history)` → `core->runCommand(con, command)`；`DFHACK_DISABLE_CONSOLE` 环境变量可跳过循环；非图形/文本模式用 `fInitthread` 执行 init 后退出。`DFHACK_HEADLESS`（仅 Linux）与 `PRINT_MODE:TEXT` 下有专门处理（`Core.cpp:1063-1086`、`1276-1300`）。控制台实现分平台 `Console-windows.cpp`/`Console-posix.cpp`；`dfhooks_ncurses_key` 在文本模式捕获按键。
- **热键**：`HotkeyManager`（`library/include/modules/Hotkey.h:35-77`）维护 `std::map<int, std::vector<KeyBinding>>`（按键码到 {spec, command, cmdline} 列表），提供 `addKeybind/removeKeybind/listKeybinds/handleKeybind` 与请求/读取下一次按键输入（供图形化改键）；`Core::doSdlInputEvent`（`Core.cpp:2078-2154`）在渲染线程处理 SDL 事件时把按键交给热键管理器并执行对应命令；`Commands::keybinding` 提供 `keybinding` 内建命令。`AGENTS.md:6-8` 明确禁止把 Ctrl-S/L/R/P/U 用作热键（被 DF 保留）。
- **交互式 Lua**：`Commands::script`/`dfhack.interpreter` 走 `Lua::InterpreterLoop` → `RunCoreQueryLoop`（`LuaTools.cpp:1310-1350`），支持在协程中调用 `dfhack.lineedit` 让出锁（`LuaTools.cpp:458-502`）。

### 10.5 远程接口（RPC）与外部可视化

- **协议**：`docs/dev/Remote.rst` 描述 Google protobuf 消息经 TCP 传输；`RemoteClient.h:41-95` 注释给出线格式：
  - 握手：客户端发 `RPCHandshakeHeader{char magic[8]; int version}`，服务端回响应 magic，双方版本必须为 1；
  - 消息：`RPCMessageHeader{int16_t id; int32_t size;}` + `size` 字节 protobuf（`MAX_MESSAGE_SIZE = 64MB`）；
  - 回复码：`RPC_REPLY_RESULT=-1`、`RPC_REPLY_FAIL=-2`（此时 `size` 字段直接放错误码）、`RPC_REPLY_TEXT=-3`（`CoreTextNotification` 彩色文本，可 0 或多条）、`RPC_REQUEST_QUIT=-4`；
  - 方法编号：0 保留给 `BindMethod`（按名字+输入输出消息类型向服务端申请 id），1 为 `RunCommand`（`CoreProtocol.proto:64-78`）。
  - 内置消息：`CoreRunLuaRequest{module, function, arguments}` 用于 `dfhack-run --lua`（`CoreProtocol.proto:85-91`、`dfhack-run.cpp:92-125`）；`CoreSuspend/CoreResume` 供客户端跨调用钉住核心锁（`RemoteFields` 注释 `CoreProtocol.proto:80-82`）。
- **服务端**：`ServerMain::listen(RemoteClient::GetDefaultPort())` 在 `InitSimulationThread` 启动（`Core.cpp:1416`）；`ServerMainImpl` 读取/写回 `dfhack-config/remote-server.json` 的 `allow_remote`（默认 false）与 `port`（默认 `RemoteClient::DEFAULT_PORT`），`allow_remote=false` 时 `socket.Listen("127.0.0.1", port)`（`RemoteServer.cpp:470-518`）。`RPCService::finalize` 为每个函数分配 id 并填入查找表（`RemoteServer.cpp:145-158`）；`ServerFunctionBase` 带标志 `SF_CALLED_ONCE`、`SF_DONT_SUSPEND`、`SF_ALLOW_REMOTE`（`RemoteServer.h:44-52`）——非 `SF_ALLOW_REMOTE` 的函数拒绝远程主机调用，未声明 `SF_DONT_SUSPEND` 的函数在 `CoreSuspender` 内执行 [归纳]。
- **外部客户端**：`docs/dev/Remote.rst:55-66` 列出 C#/Go/JS/C++ Qt/Python/Java/Rust 客户端库，以及使用 RPC 的 `stonesense` 与第三方 `Armok Vision`。`dfhack-run`（`library/dfhack-run.cpp:60-143`）是命令行客户端：无参打印用法；有 `--lua <module> <function> [args...]` 时绑定 `RunLua` 并打印返回字符串表，否则 `client.run_command(argv[1], args)`。
- **RemoteFortressReader（RFR）**：`plugins/remotefortressreader/`（核心 `remotefortressreader.cpp` 2988 行 + `building_reader.cpp` 928、`item_reader.cpp` 743、`adventure_control.cpp` 324、`dwarf_control.cpp` 498，proto 1131 行）通过 `plugin_rpcconnect` 注册约 40 个方法（`GetMaterialList/GetBlockList/GetUnitList/GetViewInfo/GetMapInfo/GetWorldMap/GetRegionMaps/GetCreatureRaws/CopyScreen/PassKeyboardEvent/SendDigCommand/SetPauseState/GetReports/MoveCommand/MenuQuery/GetSideMenu/...`，均带 `SF_ALLOW_REMOTE`，`remotefortressreader.cpp:248-289`）。`GetBlockList(BlockRequest{min_x..max_z, blocks_needed})` 按范围取块，使用 `MapExtras::MapCache` 读取并转换 `tiletype/designation/occupancy/items/flows/grass/...`（`1378+`）；为降低带宽，用 `fletcher16` 对 tiletype/designation/building/spatter/item 计算哈希，只发送变化块（`651-767`），并提供 `ResetMapHashes` 让客户端失效缓存（`763-771`）。RFR 还读取 `Core::getInstance().vinfo->getAddress("get_art_image_chunk")` 调 DF 函数读取艺术图像块（`211-217`）——这是直接按 `symbols.xml` 中的函数地址调用 DF 内部函数的例子。
- **其他可视化**：`plugins/stonesense` 在本次检出中为空（未克隆子模块），仓库仅有文档 `docs/plugins/stonesense.rst`（描述等距 3D 可视化器、只读跟随、`dfhack-config/stonesense/keybinds.txt`）；`Isoworld` 在仓库内无任何代码/文档命中 [观察：`grep -rni isoworld` 无结果]。`plugins/export-world-map.cpp` 与 `scripts/gui/export-world-map.lua` 提供世界地图导出（SVG 等，见 `docs/plugins/export-world-map.rst`）。

### 10.6 本章关键发现

1. **渲染解耦靠“缓冲 + 视屏虚方法”而非渲染 API**：DF 双缓冲 `gps`/`renderer` 与 `render/logic/feed` 三虚方法是全部 UI 注入点（`g_src-notes.rst:493-512`、`overlay.cpp:77-115`）。
2. **focus 字符串是跨插件/脚本的通用“当前界面”协议**：`getFocusStrings` 生成层级字符串，`matchFocusString` 带每帧指针缓存（`Gui.cpp:919-1000`、`Core.cpp:1677`），overlay 与 71 个 `scripts/gui/*` 都依赖它判断是否显示。
3. **RPC 是通用外部控制平面**：protobuf + 长度前缀 + 方法绑定（id 0/1 内置），插件可追加方法并用 `SF_ALLOW_REMOTE` 控制暴露面（`RemoteClient.h:41-95`、`RemoteServer.h:44-52`、`CoreProtocol.proto`）；RFR 展示“读状态 + 注入按键/命令 + 复制屏幕”的完整远控可视化路径（`remotefortressreader.cpp:248-289`、`651-767`）。
4. **交互层安全与状态**：`Lua::Open` 移除 `io.popen/os.execute`（`LuaTools.cpp:1934-1945`）；RPC 默认仅本地回环（`RemoteServer.cpp:507-508`）；热键保留键在 `AGENTS.md:6-8`。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

下面按 Must / Should / Nice 分组，每条给出“机制—为什么—落地要点—来源锚点—适配代价”。自研项目具备源码主权，因此不必照搬 DFHack 的“内存劫持”部分，但其**可观测性/扩展性/热更新/数据描述**范式可直接内化。

### Must（强烈建议内置）

1. **单一数据描述源生成代码 + 反射（XML/IDL → C++/Lua/文档）**
   - 为什么：DF 用 130 个 XML（6.5 万行）覆盖全部类型，一处改动同时生成 C++ 结构、Lua `df.*` 反射与元数据，避免手写布局与脚本绑定漂移（`library/xml/codegen.pl:1-90`、`docs/dev/Structures-intro.rst:5-22`）。
   - 落地要点：用 JSON/YAML/TOML 或自定义 IDL 描述 enum、bitfield、struct 字段（含 `ref-target`、`since`、默认值、容器类型）；构建期生成 C++ 头 + Python/Lua/C# 绑定 + 存档 schema 版本；把“版本引入字段”作为元数据保留以支持存档迁移 [归纳]。
   - 锚点：`library/xml/df.block.xml:228-340`、`library/xml/StructType.pm:52-100`、`library/include/DataDefs.h:82-480`。
   - 适配代价：需自建代码生成器与测试（DFHack 用 Perl + XML::LibXML + XSLT；自研可用 Python/TS），并接受“改布局必须重编译”的约束。
2. **每帧固定顺序的 Update 管线 + 阶段计时器**
   - 为什么：`Core::onUpdate` 以 EventManager → Buildings → Plugins → Lua timers 的固定顺序执行并分别计时（`Core.cpp:1675-1703`），调试/定位性能问题有统一口径。
   - 落地要点：`Engine::update(dt)` 分阶段（输入→事件→AI/任务→物理/环境→脚本钩子→渲染提交），每阶段可选 profiler 计数；为脚本/Mod 暴露只读的帧内性能表。
   - 锚点：`Core.cpp:1675-1703`、`Core.h:83-131`。
   - 适配代价：低；需定义“阶段内禁止重入”约定。
3. **状态变更事件 + 配置即代码的初始化脚本**
   - 为什么：DFHack 把 `WORLD_LOADED/MAP_LOADED/PAUSED...` 映射到 `onLoad/onMapLoad/*.init` 与 `dfhack.onStateChange`，让玩家/Mod 通过文件即可挂载逻辑（`Core.cpp:1776-1933`、`dfhack.lua:1228-1265`）。
   - 落地要点：定义有限状态机事件枚举；启动时依次执行“默认配置→用户配置→存档内配置”；Lua/Python 脚本环境隔离、按 mtime 热重载。
   - 锚点：`CoreDefs.h:23-34`、`Core.cpp:1776-1815`。
   - 适配代价：中；需处理脚本错误隔离（`safecall`）。
4. **数据驱动的定时器系统（frame/tick/游戏日/月/年）**
   - 为什么：`dfhack.timeout` 用统一队列支持 5 种时间单位并在世界卸载时自动清理（`LuaTools.cpp:1966-2166`），Mod 无需自带 Tick 计数器。
   - 落地要点：`std::multimap<tick_id, timer_id>` + `(period, mode, callback)`；区分真实帧与未暂停 tick；存档切换时取消游戏时间定时器。
   - 锚点：`LuaTools.cpp:1976-2037`、`library/lua/repeat-util.lua:27-50`。
   - 适配代价：低。
5. **扩展注册表与版本/ABI 校验**
   - 为什么：`Plugin::load` 检查 ABI、版本字符串、必需全局量后才调用 `plugin_init`（`PluginManager.cpp:244-400`），把不兼容在加载期挡住。
   - 落地要点：Mod/插件 manifest 声明 `api_version`、依赖与所需能力；加载时校验；可选回调缺省即退化；命令注册表带冲突检测（`registerCommands` 重名报警，`PluginManager.cpp:1138-1153`）。
   - 锚点：`PluginManager.h:244-262`、`PluginManager.cpp:285-365`。
   - 适配代价：中。
6. **旁路持久化（Mod 数据不进主存档）+ 主存档自描述版本**
   - 为什么：DFHack 把自身数据写到 `save/current/dfhack-*.dat` JSON（`Persistence.cpp:202-254`），主存档版本信息写入 status 文件（DF 版本、世界生成/保存/加载版本，`Persistence.cpp:213-242`）。
   - 落地要点：主存档 header 存 `format_version` 与各子模块版本；Mod 数据按 `(entity_id, key)` 存侧车文件（JSON/SQLite），启动时迁移；与存档一起打包/校验。
   - 锚点：`Persistence.h:44-87`、`Persistence.cpp:202-254`。
   - 适配代价：低-中；若用单文件存档需内嵌“命名空间”表。

### Should（值得做的进阶能力）

7. **事件轮询推导层（无侵入给只读主循环加“钩子”）** — 当模拟核心不提供事件回调或不便改时，可像 `EventManager` 一样维护高水位 ID（`item_next_id`/`job_next_id`/`reports.id`）与快照差异，推导“新单位活跃/单位死亡/任务开始/完成/物品创建”等事件（`EventManager.cpp:492-1033`）。落地要点：每个事件类型有独立 `lastXxx` 高水位、集合快照与节流 `freq`；对连续 ID 用二分起扫；对“完成”这类无直接标志的状态准备启发式并记录误报边界。代价：CPU 随快照大小增长、启发式有误差（`EventManager.cpp:228-239`、`760`）；自研引擎若能直接发事件，不应优先用轮询 [归纳]。
8. **写时缓存 + 脏位批量回写（地图层）** — `MapCache` 把 16×16 区块压平为本地数组、只置脏位、`WriteAll()` 时统一回写并同步清理失效的设计任务（`MapCache.h:410-628`、`MapCache.cpp:1354-1384`、`782-810`）。落地要点：区块级 dirty flags + 位图掩码（`tile_bitmask`/`TileInfo::dirty_raw`）+ “写入后通知派生系统重建”（`MapCache.cpp:1354-1384`）。代价：内存复制与“缓存与源不同步”的风险，必须在工具调用边界 `WriteAll`。
9. **空间索引缓存 + 周期性刷新** — `Buildings` 用 `locationToBuilding/corner1/corner2` 缓存并由 `BUILDING` 事件（`freq=100`）刷新（`Buildings.cpp:415-434`、`EventManager.cpp:322-323`）；`Units::getUnitsInBox` 与 `Maps::getBlock` 走三级块索引（`Units.cpp:697`、`Maps.h:370-380`）。落地要点：瓦片→建筑/实体 ID 的哈希/网格索引，写路径让缓存失效或事件驱动重建。代价：多一份状态需维护一致性。
10. **覆盖层/Widget 框架 + 视屏栈**：`gui.lua` 的 `Painter/View/Screen/ZScreen` + `overlay.lua` 的 `OverlayWidget` + `dfhack_lua_viewscreen`（`library/lua/gui.lua`、`plugins/lua/overlay.lua:606+`、`Screen.h:378-427`）。落地要点：UI 只读模型 + 每帧 `logic/input/render` 三钩子；控件树带焦点与 clip 矩形；支持“在原界面之上叠加”而不夺走原输入。代价：UI 脚本热路径进入每帧预算（`performance-plan.rst:43-44`）。
11. **按消息类型分派 + 哈希增量的外部观察接口**：RFR 的 `GetBlockList` + `fletcher16` 哈希 + `ResetMapHashes` 是“给第三方可视化只发变化数据”的实用协议（`remotefortressreader.cpp:651-771`、`1378+`）。落地要点：对每块/每实体算稳定校验和（可换 xxHash/CRC32），服务端缓存上次发送值；提供“失效全部缓存”和“只取元数据”的方法。代价：哈希表内存与每 tick 哈希开销，适合按需调用而非每帧全图。
12. **输入/热键统一路由与命令分发链**：内建命令→别名→插件命令→脚本的四级分派（`Core.cpp:737-862`）+ `HotkeyManager`（`Hotkey.h:35-77`）。落地要点：命令元数据（是否需要控制台、热键守卫、用法）内聚在注册项；控制台/RPC/热键共用同一 `runCommand` 入口。代价：需统一参数转换与错误码（`CR_*`，`CoreDefs.h:11-21`）。

### Nice（有则更好）

13. **Lua 脚本 `--@` 元数据与模块环境**（`dfhack.lua:988-1135`）：用注释即配置的方式声明脚本是否可启用/是否模块/别名，配合 mtime 热重载。落地要点：脚本头部元数据解析 + 每脚本独立环境表。
14. **多态对象 + `general_ref/specific_ref` 反向引用**（`df.job.xml:1752-1755`、`References.h:8`）：用类型标签引用而非强耦合指针，支持工具遍历关系图。自研中可用 ECS 组件或 `{type, id}` 引用对替代。
15. **插件 RPC 批量锁**：`CoreSuspend/CoreResume` 允许远程客户端跨多次调用冻结模拟（`docs/dev/CoreSuspender.rst`“RPC batching”、`CoreProtocol.proto:80-82`）。自研中可等价为“事务/批处理会话”。
16. **命令使用计数与帮助数据库**（`data/base_command_counts.json`、`helpdb.lua`）：用数据文件驱动帮助索引、标签与排序。

### 取舍对照（该做什么 / 不该照抄什么）

| 决策点 | DFHack 做法 | 代价 | 自研建议 |
|---|---|---|---|
| 数据访问方式 | XML → 编译期 C++ 结构体，运行时只解析符号地址（`docs/dev/Structures-intro.rst`） | DF 一改布局就要重编 DFHack；启动需大小自检（`Core.cpp:1204-1247`） | 自研有源码，直接用 IDL 生成**源码与绑定**，无需符号表；保留 `since` 标记服务存档迁移 |
| 扩展形态 | C++ 动态库插件 + Lua 脚本双形态，插件需 ABI/版本强匹配（`PluginManager.cpp:310-326`） | 打包/发布链复杂、跨平台动态库管理难 | 以脚本/数据驱动为主，原生扩展为辅；manifest 声明 API 版本并做兼容层 |
| 事件模型 | 对黑盒游戏轮询推导事件（`EventManager.cpp`） | 高水位/快照内存、启发式误报（`EventManager.cpp:760`） | 自研引擎内核直接发布结构化事件总线（类型化事件 + 优先级/节流），不要照抄轮询层 |
| 线程安全 | 协作式每帧让出锁（`Core.h:361-520`） | 长临界区冻结模拟；渲染线程不能取锁 | 内核单线程或明确分区（模拟线程拥有状态，外部命令通过命令队列注入下一帧）比“随时可停”的锁更简单可控 |
| 渲染注入 | vtable 拦截 + 往字符缓冲写 Pen（`overlay.cpp:77-115`、`Screen.cpp:119-255`） | 依赖 vtable 布局与 DF 版本；每帧进 Lua 有开销 | 自研引擎提供正式的 UI 插件 API（视屏/控件树/绘制命令），无需拦截 |

## 12. 避坑、失败教训与未竟之处

以下均为源码/注释/文档中的真实证据，并给出触发条件。

1. **“仓库里有未维护插件，不能当范例”**（`AGENTS.md:1-4`）：仓库根明确警告许多插件可能过时/错误，必须确认其仍在编译。`scripts/AGENTS.md:1-4` 同样警告脚本仓库有 stale 代码，应以对应 `.rst` 是否标记 `unavailable` 为准；`docs/Tools.rst:45-50` 说明 v50 之后不少旧工具被标为 `unavailable`。**触发条件**：照抄旧插件 API 或旧 `df.*` 字段时。
2. **版本升级留大量待确认 TODO**：`Gui.cpp:130`、`1164`、`1455`、`1649`、`2922` 与 `Screen.cpp:882` 均有 `/* TODO: understand how this changes for v50` 注释块，说明 v50 UI 大改后这些代码路径未经完整确认。**触发条件**：依赖 v50 之后的视图/坐标行为。
3. **`std::string::find` 当布尔用（真实 bug）**：`EventManager.cpp:1306` `if ( reportStr.find("severed part") ) continue;` —— `find` 找不到时返回 `npos`（非零），条件恒真，导致“无伤口”分支的日志/逻辑永远跳过。正确写法应与 `std::string::npos` 比较。**触发条件**：战斗报告既无 wound 又含/不含 "severed part" 时行为都不对。这是典型黑盒文本解析陷阱。
4. **轮询事件启发式的已知误报/漏报**：
   - 重复任务的“完成”判定注释自认“若恰好在正确时刻被取消仍会误报，但实验表明没发生”（`EventManager.cpp:760`）；
   - 动作驱动任务（如 HarvestPlants）必须用工人 `unit_action` 计时器推断完成（`EventManager.cpp:228-239`、`590-606`）；
   - `seenJobs` 清理仅在 `seenJobs.size() > nowJobs.size()*2` 时重建，可能短时保留过期快照（`EventManager.cpp:774-787`）；
   - 交互事件从报告文本解析攻击者/防御者，遇到“ambiguous attacker/defender”只 `Once::doOnce` 打一次日志（`EventManager.cpp:1431-1449`），且 TODO 承认“deduce attacker from latest defend event first”未做（`1558`）。
   **触发条件**：基于 `EventManager` 事件实现奖励/任务类 Mod 时，需对误报幂等、对漏报补偿。
5. **C++ 枚举顺序与 Lua 数组强耦合**：`EventManager.h:27-30` 注释警告 `EventType` 枚举必须与 `plugins/eventful.cpp` 的 `eventHandlers` 数组保持同步，“否则事件会送到错误的处理器”。**触发条件**：新增/重排事件类型时。
6. **`reportStr.find` 同类问题与 `MapCache::priorityAt` 返回 `false`**：`MapCache.cpp:327-336` 中 `if (!block) return false;` 把 bool 转 int32（值为 0，恰好等价默认优先级，但语义上是坏味道）；`Maps.cpp:690` `assert("Unhandled block event type" && false)` 是临时断言（注释：等结构更新后替换）——遇到未处理的 block event 类型会在调试构建触发 assert。**触发条件**：新 DF 版本新增 block event 类型 / 无 block 的瓦片查询。
7. **协作锁的死锁与冻结风险**（`docs/dev/CoreSuspender.rst:204-230`、`313-355`）：持锁期间做 I/O/等待输入/join 线程会冻结模拟甚至死锁；锁顺序必须“core → plugin manager → plugin access”；渲染线程不能取锁（构造函数断言）；`ConditionalCoreSuspender` 的 `try_lock_for(100ms)` 并非真正无阻塞；`Lua::Core::Reset` 在每次释放最外层锁时清栈。**触发条件**：在插件命令里调长阻塞操作、在 vmethod 拦截里取锁、在渲染线程路径进 Lua。
8. **vtable 拦截的局限**：`VTableInterpose.h:70-84` 明确“无法拦截子类虚函数体内对父类虚方法的非虚调用”；必须为每个覆盖该虚方法的子类分别 hook；`docs/dev/CoreSuspender.rst:250-270` 警告某些虚方法由 DF 工作线程或渲染线程调用，拦截实现不能取锁。`plugins/overlay.cpp:122-140` 中也有若干屏幕的 hook 被注释掉（如 `barter`、`adventure_log`、`layer_unit_health`）。
9. **二进制补丁与旧方法已被弃用**：`docs/dev/Binpatches.rst:12-16` 建议不要写原始补丁；`0.34.11` 之后没有现成补丁，磁盘补丁方式标记 deprecated（`Binpatches.rst:67-72`）。`docs/dev/Structures-intro.rst` 说明早期 `Memory.xml` 偏移表已被 XML 布局取代。**触发条件**：想用地址补丁绕过结构改动。
10. **性能陷阱被文档点名**：C↔Lua 代理层每 tick 创建 userdata 与双层字段查找（`performance-plan.rst:150-170`）；`matchFocusString` 在字符串比较上也是热点（`performance-plan.rst:32-34`）；`performance-plan.rst:43-44` 指出 overlay 可能主导每 tick 预算；`timestream` 注释揭示 DF 内部 1/50 分片扫描与 100/1000 周期任务（`timestream.cpp:109-116`），说明 Mod 的周期扫描若集中在同一 tick 会放大卡顿（`persistent_per_save_example.cpp:68-78` 的质数周期建议）。另外文档 `performance-plan.rst:101-102` 与代码 `LuaTools.cpp:509` 的 `LUA_MASKCOUNT` 参数（256 vs 16384）不一致，说明性能文档也会过期。
11. **持久化二进制封装的脆弱与弃用**：`Persistence.h:91-160` 为在 DF 字符串中存二进制而用“每字节最低位置 1”的 int7/int28 编码，现已标注 deprecated，等待替代方案；`fake_df_id` 依赖负数 ID 与 `block_square_event_world_constructionst` 的存在（`World.cpp:306-336`）。**触发条件**：依赖旧二进制接口或假设负 ID 稳定。
12. **g_src 侧已知缺陷（DF 自身的脆弱性会传导给 DFHack）**：`docs/dev/g_src-notes.rst:599-768` 记录了 `addchar_flag` 写错光标格、`addchar(x,y)` 丢弃 bright 位、`uccolor` 越界、gps_locator 无边界检查、`enabler.flag`/`simticks` 等跨线程非原子、`MessageBox` 泄漏、`Stringvectst` 手工管理 STL 容器等。**触发条件**：DFHack 直接调用这些路径或依赖其行为（如 `Screen::paintTile` 间接走 `addchar` 系列）。
13. **热键保留键**：`AGENTS.md:6-8` 明示不要使用 Ctrl-S/Ctrl-L/Ctrl-R/Ctrl-P/Ctrl-U。**触发条件**：注册默认键位时。
14. **Mod 加载次序与去重**：`script-manager.lua:88-100` 注释说明同一 mod 同版本按 `WORKSHOP_MODS_PATH → MODS_PATH → INSTALLED_MODS_PATH` 顺序读取，“后者覆盖前者”，即玩家本地改动优先。**触发条件**：同名脚本/数据文件发生冲突时。

**“不要照抄的部分”清单**：

- 不要照抄“对闭源引擎的轮询事件推导 + 文本解析报告”这一整套脆弱路径；自研应直接提供结构化事件。
- 不要照抄“编译期固化布局 + 运行时符号表”的版本适配复杂度（自研有源码与版本控制，可直接生成代码并以数据迁移处理存档）。
- 不要照抄“随时可被外部线程暂停”的协作锁；改为命令队列/消息传递到模拟线程更安全。
- 不要照抄 CharBuffer + Pen 的屏幕像素级绘制接口；自研若有自己的 UI 框架，应提供场景图/控件 API。
- 不要照抄把二进制数据塞进字符串的 int7/int28 编码（已弃用）。

## 13. 关键源码导读路径

1. `library/Core.cpp:1519` — `Core::doUpdate`：每帧状态迁移（存档触发、世界/地图加载检测、viewscreen/pause 事件）的顺序与判定。
2. `library/Core.cpp:1631` — `Core::Update` + `1663` `CoreWakeup.wait(toolCount==0)`：协作式锁的让出点。
3. `library/Core.cpp:1675` — `Core::onUpdate`：EventManager→Buildings→Plugins→Lua timers 固定顺序与分阶段计时。
4. `library/Core.cpp:715` — `Core::runCommand`：内建命令→别名→插件→Lua 脚本的四级分派与错误提示。
5. `library/include/Core.h:361-520` — `CoreSuspendMutex/CoreWakeup/toolCount/ownerThread` 与 `CoreSuspender/ConditionalCoreSuspender` 实现。
6. `library/Hooks.cpp:19-129` — 8 个 `dfhooks_*` 导出函数与 `Core` 的桥接（优先 `dfhooks_priority=100`）。
7. `library/modules/EventManager.cpp:427-490` — 轮询事件调度与 TICK 队列；`557-780` 工作完成推导（快照/动作计时器/重复任务）。
8. `library/modules/EventManager.cpp:795-1033` — 单位活跃/死亡、物品创建、建筑、病症、入侵的事件推导。
9. `library/modules/MapCache.cpp:1248-1457` — `MapCache` 构造（生物群系邻域/地层缓存）、`WriteAll`（清理失效设计任务）、`propagateVerticalFlags`。
10. `library/modules/MapCache.cpp:99-138, 247-324, 581-810` — `Block` 的惰性解析、脏位写接口、`WriteTiles/WriteVeins/Write` 回写。
11. `library/include/modules/MapCache.h:410-628` — 地图缓存公共 API（tiletype/designation/temperature/tag 等）。
12. `library/modules/Units.cpp:144-250, 697-900` — 单位谓词、范围查询、`teleport` 的瓦片/建筑/门/马车规则。
13. `library/modules/Buildings.cpp:368-434, 1473-1510` — `locationToBuilding` 缓存与 `updateBuildings` 增量刷新。
14. `library/PluginManager.cpp:244-400` — 插件 ABI/版本/全局量校验与加载；`533-622` 命令调用/onupdate 与异常捕获。
15. `library/PluginManager.cpp:743-797` — `index_lua`：从插件导出表登记 Lua 命令/函数/事件。
16. `library/LuaTools.cpp:1836-1965` — `Lua::Open`：Lua 沙箱、`dfhack` 全局、事件元表、禁用 `io.popen/os.execute`。
17. `library/LuaTools.cpp:1966-2185` — `dfhack.timeout/timeout_until/timeout_active`、`Lua::Core::onUpdate/onStateChange/InitCoreContext`。
18. `library/LuaTools.cpp:1241-1310` — `RunCoreQueryLoop`：交互式 Lua 协程让出锁的机制。
19. `library/LuaTypes.cpp:345-380, 558-660` — `find_field/meta_struct_index/meta_struct_newindex/meta_struct_next`（Lua 字段访问热路径）。
20. `library/VTableInterpose.cpp:418-600` — vmethod 拦截的优先级链、子类传播与应用/移除。
21. `plugins/overlay.cpp:77-190, 220-240` — 视屏拦截与 Lua 覆盖层；`plugins/lua/overlay.lua:437-640` 控件调度与配置持久化。
22. `plugins/timestream.cpp:100-158, 713-757` — DF 取模触发表、生日触发与 `timeskip` 时钟跳跃/计数器补偿。
23. `plugins/remotefortressreader/remotefortressreader.cpp:248-289, 621-771, 1378-1420` — RPC 方法表、`fletcher16` 增量哈希、块读取。
24. `library/modules/Persistence.cpp:202-254, 271-333` — 旁路 JSON 存档/读档；`library/include/modules/Persistence.h:44-160` 接口与已弃用位技巧。
25. `library/lua/dfhack.lua:988-1265` — 脚本环境、`--@` 元数据、`run_script/script_environment`、每存档 init 文件。
26. `library/xml/StructType.pm:52-100` — XML 到 C++ `find(id)/binsearch_index` 的代码生成；`library/xml/codegen.pl:1-90` 总入口。
27. `docs/dev/g_src-notes.rst:118-320` — DF 双线程主循环、通道、dfhooks 调用点与线程归属（最详的一手外部分析）。
28. `docs/dev/CoreSuspender.rst:15-40, 100-180` — 协作锁原理、保证与不保证、使用时机。
29. `docs/dev/performance-plan.rst:13-70, 99-113` — VTune 基线、被否路线、性能行动项。
30. `plugins/examples/skeleton.cpp:1-227` — 全部插件回调的最小实现与注释（README 之外的官方范例）。

## 14. 局限与未验证项

- **只读、未构建、未运行**：本报告基于静态源码、文档与 XML，未执行 `dfhack`、未编译插件、未在真实 DF 进程验证行为；所有“运行时效果”均为代码阅读推断。
- **子模块缺失**：`plugins/stonesense`、`depends/dfhooks`、`depends/clsocket`、`depends/jsoncpp-sub` 等子模块在本次检出中为空（`ls` 确认）。因此 stonesense 的实现（渲染、与 RFR/DFHack 的通信）只能引用 `docs/plugins/stonesense.rst` 与 `docs/dev/Remote.rst` 的描述；`dfhooks` 链加载器的优先级分发细节来自 `docs/dev/g_src-notes.rst:260-290` 的二手描述，未见其源码。
- **生成头文件不在仓库中**：`library/include/df/` 仅含 `custom/`，`df::world`、`df::unit` 等 C++ 头由构建期 `codegen.pl` 生成，本报告所引字段全部来自 `library/xml/*.xml` 源定义与手写代码中的使用方式；生成器对某些容器/联合体的具体实现未逐行核对（仅读了 `StructType.pm` 的 `find` 生成段与 `codegen.pl` 入口）。
- **未逐行精读的大型文件**：`library/LuaApi.cpp`（4824 行）仅精读初始化、模块表、单位/地图/建筑/屏幕/GUI 等关键段；`library/modules/Gui.cpp`（3058 行）、`Units.cpp`（2570）、`Maps.cpp`（1928）、`Items.cpp`（2095）、`MapCache.cpp`（1466，读了结构与写入关键段）、`LuaWrapper.cpp`（2207）、`LuaTypes.cpp`（1801，读了字段访问核心段）、`scripts/**` 的 442 个脚本仅抽样（`autolabor-artisans.lua`、`gui/` 列表）未全量阅读。`plugins/` 中仅精读 `overlay.cpp`、`timestream.cpp`、`eventful.cpp`（前 150 行）、`remotefortressreader` 的关键段、`examples/*`；其余约 90 个插件仅按目录清单与文档归类。
- **DF 闭源部分不可见**：`mainloop()`、世界生成的数学算法（噪声函数、侵蚀迭代次数等）、工作分派的具体价值计算、AI 决策树细节均在闭源侧；本报告只能从数据结构字段、注释与 `timestream` 的 TICK_TRIGGERS 反推其调度形态，无法给出公式级还原。
- **文档与代码不一致处（已发现）**：`docs/dev/performance-plan.rst:101-102` 的 `LUA_MASKCOUNT, 256`（引用 `LuaTools.cpp:509`）与当前 `LuaTools.cpp:509` 的 `16384` 不符；`docs/dev/g_src-notes.rst` 基于 DF 53.16 Linux Classic，而仓库 XML/代码可能面向其他版本；`docs/dev/CoreSuspender.rst` 自承 Lua API 文档中“每帧只允许一次 suspend”的建议已过时（“Stale advice”段）。
- **未验证的推断**：`job_application_binary_heapst` 是“按价值取最优工人”的优先级堆（仅由字段名/注释推断）；`data/base_command_counts.json` 用于遥测或文档排序（用途未在源码中找到）[推断]；`MapCache` 写回后 DF 下一 tick 重建失效任务的完整效果依赖 DF 内部 `process_jobs` 行为；`World::getPersistentTilemask` 的负 ID 在 DF 存档保存/加载后的一致性未验证。
- **安全面未评估**：`Lua::Open` 移除了 `io.popen/os.execute`，但 `dfhack.internal` 仍暴露 `patchMemory/patchBytes/memmove` 等底层能力（`LuaApi.cpp:4752-4788`），远程接口 `SF_ALLOW_REMOTE` 的每个方法是否安全仅凭标志位声明，本报告未审计 RFR 各方法的输入校验完整性。
- **跨平台差异**：Windows/Linux/macOS 在 `Console-*.cpp`、`Crashlog-*.cpp`、`DFSteam`、`DFSDL` 绑定与 `symbols.xml` 平台表上差异未逐项对比。

## 15. 架构自测：十个必须能回答的问题

### 问题 1：从进程启动到第一帧模拟的完整调用链？

1. DF 主线程 `main()`（`enabler.cpp:1270`）→ `SDL_Init(SDL_INIT_TIMER)` → 登记主线程为 `renderer_threadid` → `SDL_CreateThread(call_loop)` 创建模拟线程 `enablerst::async_loop()`（`enabler.cpp:1265-1268`、`746`）→ `init.begin()` 解析 init/prefs/colors → `enabler.loop(cmdline)` → `beginroutine()` 创建渲染器 → `hooks_init()`（`docs/dev/g_src-notes.rst:124-144`）。
2. `hooks_init()` `dlopen` 链加载器 `libdfhooks.so`（或 `dfhooks.dll`），链加载器按 `dfhooks_priority` 找到 DFHack 的 `dfhooks_dfhack` 并调用其 `dfhooks_preinit(dllpath)`（`library/Hooks.cpp:43-48`、`docs/dev/g_src-notes.rst:260-278`）。
3. `dfhooks_init()`（`Hooks.cpp:50-77`）：检查 `DFHACK_DISABLE` 环境变量；`core_instance = make_unique<DFHack::Core>()`；调用 `Core::InitMainThread(canonical(basepath))`（`Core.cpp:1089`）：记录 `df_render_thread`、`Filesystem::init`、崩溃日志、重定向 stdout/stderr、`DFSDL::init` 绑定 SDL、`VersionInfoFactory::loadFile(hack/symbols.xml)`、`Process` 识别 DF 版本（`Core.cpp:1138-1188`）、`df::global::InitGlobals()`、关键结构体大小校验（`Core.cpp:1204-1247`）；再检查命令行 `--disable-dfhack`。
4. 模拟线程进入 `async_loop`：排空 `async_tobox`，此时通常因无帧预算而阻塞等待主线程的 `inc`/`start`；主线程 `eventLoop_SDL` → `do_frame` 发送 `inc`/`render`。
5. 模拟线程第一次获得预算后调用闭源 `mainloop()`（第一帧模拟），随后**每次迭代**都调 `hooks_update()`（`enabler.cpp:812`）→ `dfhooks_update()` → `Core::Update()`（`Core.cpp:1631-1667`）。
6. `Core::Update()` 见 `!started` → `InitSimulationThread()`（`Core.cpp:1265-1507`）：记录模拟线程 ID、`MainThread::suspend().lock()` 长期持锁；初始化控制台（或文本/headless 分支）；`virtual_identity::Init(this)`；创建配置目录并拷贝默认配置（`1329-1372`）；设置 `DFHACK_LUA_PATH`；`loadScriptPaths`；`luaL_newstate()` + `Lua::Open(con, State)`（`1395-1396`，`LuaTools.cpp:1836-1965` 建立 `dfhack` 全局、`df.*` 反射、事件元表、加载 `dfhack.lua`）；`Textures::init`；`plug_mgr = new PluginManager(this); plug_mgr->init()`（`PluginManager.cpp:934-956` 调用 `loadAll()` 加载全部插件）；`ServerMain::listen(默认端口)`；创建 `HotkeyManager`；启动 IO 线程 `std::thread{fIOthread, temp}`（执行 `run_dfhack_init` 载入 `dfhack.init`，然后进入控制台读入循环）；解析 `game->command_line.original` 中 `+命令` 形式的启动命令并执行；最后 `onStateChange(con, SC_CORE_INITIALIZED)`（`Core.cpp:1505`）。
7. 回到 `Update()`：`unpaused_ms += perf_counters.registerTick(start_ms)` → `doUpdate(out)` → 末尾 `CoreWakeup.wait(...)`（`Core.cpp:1656-1664`）。至此第一帧完成；期间 `dfhooks_sdl_event/sdl_loop` 只在主线程被调用。

### 问题 2：一次 tick/step 的状态变化顺序与系统依赖？

顺序固定且可由 `Core.cpp:1519-1703` 逐行读出：

1. 模拟线程：DF `mainloop()` 完成（DF 自身按 `frame_counter`/`cur_year_tick` 做模拟），`hooks_update()` 进入。
2. `Core::Update`：累计未暂停 ms、`doUpdate`。
3. `doUpdate`：`Lua::Core::Reset`（检查 Lua 栈）；从 `gview->view` 沿 `child` 取顶层 viewscreen；判断存档/读档界面；手动/自动保存请求触发 `plug_mgr->doSaveData(out)` → `Persistence::Internal::save(out)`；比较 `world->world_data` 与 `world->map.block_index` 指针派发世界/地图加载或卸载事件（**顺序：先 `SC_MAP_UNLOADED`，再 `SC_WORLD_LOADED/UNLOADED`，再 `SC_MAP_LOADED`**）；viewscreen 变化派发 `SC_VIEWSCREEN_CHANGED`；`World::ReadPauseState()` 变化派发 `SC_PAUSED/SC_UNPAUSED`；`onUpdate`；记录本次保存请求标志与 `was_load_save`。
4. `onUpdate`：`Gui::clearFocusStringCache` → `EventManager::manageEvents`（TICK 队列到点触发 + 各类事件按 `eventLastTick`/`freq` 节流触发，`EventManager.cpp:427-460`）→ 每两帧一次的 `buildings_onUpdate` → 所有插件 `plugin_onupdate`（按名称序遍历，`PluginManager.cpp:1112-1123`，受 `plugin_is_enabled` 门控）→ Lua 定时器（先 frame 后 tick）→ `maxfps` 覆盖。
5. 释放/让出：`CoreWakeup.wait` 允许已排队的 `CoreSuspender` 工具（控制台命令、RPC 调用、插件线程）在模拟线程停驻时读写状态；工具全部完成（`toolCount==0`）后模拟线程继续下一轮 `async_loop`。
6. 依赖方向（AI/任务 → 宏观）：DF 侧模拟内部顺序不可见；从数据结构看，`unit.actions`/`counters`/`job.completion_timer`/`cur_year_tick` 取模任务共同驱动实体行为，`EventManager` 和插件只在主模拟结束后观察/改写结果，影响下一帧。

### 问题 3：新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **DF 原生内容（物种/物品/建筑定义等 raw）**：由 DF 的 raw 文件（`objects/`、`graphics/`）与 `info.txt` 定义，DF 加载进 `world->raws`（`creature`、`itemdef`、`building_def`、`inorganic`、`material_templates`、`plant`、`reaction` 等处理器，`df.world.xml:642-682`）；DFHack 通过生成的 `df::creature_raw`、`df::building_def`、`df::itemdef` 等结构与 `Materials`/`Translation`/`Items` 模块访问（`library/modules/Materials.cpp`、`library/modules/Items.cpp`）。Mod 还可加 `custom-raw-tokens`（`library/lua/custom-raw-tokens.lua`）与 `modtools/` 的 Lua 触发器。
- **在既有建筑体系上扩展新行为**：`plugins/building-hacks.cpp` 演示了用 vmethod 拦截（`getImpassableOccupancy/getPowerInfo/getMachineInfo/isPowerSource/categorize/uncategorize/canConnectToMachine/isUnpowered/canBeRoomSubset/updateAction/drawBuilding`，`plugins/building-hacks.cpp:131-261`、`303-314`）+ Lua API 实现“自定义动力工作坊”；但文档 `docs/plugins/building-hacks.rst:6-9` 把它标为 `unavailable`，提示这是一条强耦合、已不受维护的路线。新建筑类型若在 DF 枚举层面不存在，则需要 DFHack 维护者更新 `df.building_type` 等 XML 并重编，插件无法凭空新增枚举值 [推断，依据结构生成机制]。
- **事件类型**：需同时修改 C++ 枚举与 Lua 桥：`library/include/modules/EventManager.h:27-47` 的 `EventType`；`library/modules/EventManager.cpp:146-217` 的管理函数声明、`getManager/compileManagerArray` 分派数组；在 `manageEvents` 的循环范围内自动生效；桥接插件 `plugins/eventful.cpp:80-120` 的 `DEFINE_LUA_EVENT_NH_*` 与 `DFHACK_PLUGIN_LUA_EVENTS` 表；以及 `plugins/lua/eventful.lua:135-151` 的 `eventType` 数组。`EventManager.h:27-30` 明确警告此枚举必须与 `eventful.cpp` 的数组保持同步。
- **新 Lua 命令**：在 `scripts/`（或 mod 的 `scripts_modinstalled/scripts_modactive`）新增 `<name>.lua` 即可成为控制台命令（`Core::runCommand` 的 `findScript(first + ".lua")`，`Core.cpp:821-830`）；需要 `--@` 元数据声明可启用/模块/别名（`dfhack.lua:1012-1030`）。输出/文档写在 `docs/`（工具文档）与脚本头部 `[====[ ]====]`。
- **新原生插件**：在 `plugins/` 写 `.cpp`，`DFHACK_PLUGIN("name")`、`plugin_init` 注册 `PluginCommand`，并在 `plugins/CMakeLists.txt` 加入构建；重新编译后放入 `hack/plugins`，可 `load/reload` 热加载（`docs/dev/Dev-intro.rst:80-90`、`PluginManager.cpp:244-400`）。若需暴露给 Lua，则导出 `DFHACK_PLUGIN_LUA_FUNCTIONS/EVENTS/COMMANDS` 表（`PluginManager.h:74-84`、`PluginManager.cpp:743-760`）。
- **世界级/存档级数据**：通过 `World::GetPersistentWorldData/GetPersistentSiteData/GetPersistentEntityData`（`World.h:95-125`）写入旁路 JSON；UI 扩展用 `overlay` 注册 `OverlayWidget` 子类（`overlay-dev-guide.rst:20-110`）。

### 问题 4：典型智能体从感知到行动/完成任务的完整决策链？

由于核心 AI 闭源，以下是由数据结构与事件推导出的链路（标注推断）：

1. **感知**：单位通过所在瓦片 `designation/occupancy`、`building`、周围 `units`、`items` 与 `world->visibility`/`fog_of_war` 获取环境 [推断]；可见性/隐藏由 `Units::isVisible/isHidden` 等谓词与 `tile_designation.hidden` 表达（`Units.h:78-108`、`Units.cpp:786-830` 检查 `hidden` 位）。`unit` 带 `idle_area/station`、`meeting: unitplotst`、`path` 等目的性字段。
2. **目标/计划**：单位可持有 `path {dest, goal, path}`；活动（activity）把单位组织到 `activity_entry.events` 中的训练/冲突/交谈等事件（`df.activity.xml:944-952`、`101-930`）；`unit_actions` 是行为执行原语。是否使用效用/行为树无法从数据证实，但“活动事件 + 动作队列 + 工作”三套并存说明是分层混合 [推断]。
3. **找工作**：工作坊/设计任务生成 `job` 并发布 `job_postingst`（`job.posting_index` 指回 `world.jobs.postings`，`df.job.xml:1731`、`1779-1787`）；工人申请进入 `job_application_binary_heapst`（容量 2000、按 `value` 排序，`1792-1796`）；DF 选中工人后设置 `job.worker`（经 `general_ref_unit_workerst` 类型），清除 posting（`Job::removePostings`，`Job.h:82-84`），并置 `job.flags.bits.working`/`completion_timer` 或工人 `actions` 中的 `unit_action_data_job`。
4. **执行**：单位 `counters.job_counter` 递减；若任务由 `completion_timer` 驱动则倒计时到 0；若由动作计时器驱动（如 HarvestPlants）则 `unit_action.data.job.timer` 递减（`EventManager.cpp:228-239`、`593-606`）。`job.guide_path/cur_path_index` 表示前往工作的路径进度（`df.job.xml:1759-1760`）；`unit.path` 表示个体寻路。
5. **完成/取消**：DF 删除任务或置 `completion_timer==0`；`Job::removeJob` 清理所有反向引用（`Job.h:66`）；重复任务则 `completion_timer` 回 -1 并再次进入循环（`EventManager.cpp:752-762`）。
6. **对外观测**：`EventManager` 以 `seenJobs` 快照 + `prevJobs/nowJobs` 归并判定完成（`EventManager.cpp:557-780`），派发 `JOB_STARTED/JOB_COMPLETED` 给 C++ 监听者（如 `plugins/devel/eventExample.cpp`）或经 `eventful` 桥到 Lua 的 `onJobCompleted`（`plugins/eventful.cpp:80-120`、`plugins/lua/eventful.lua`），再由 Mod 脚本对结果做出反应（例如 `modtools/reaction-trigger.lua` 一类）。

### 问题 5：实体如何存储、索引、查找、销毁？

- **存储**：每类实体一个全局容器（`world->units/items/buildings/jobs/...`），多为 `stl-vector<T*>` 的“所有对象”向量 + 若干专用向量（如 `units.active`、`jobs.postings`），外加 `df-other-vectors-type` 按枚举分类（`df.unit.xml:3168-3178`、`df.job.xml:1797-1807`）。对象本体在堆上由 DF 分配，工具用 `df::allocate<T>()` 可新建（如 `World.cpp:329`、`MapCache.cpp:299`、`751`）。
- **索引**：`key-field` + `instance-vector` 在 XML 中声明，生成 `static T *find(key_type id)` 与 `binsearch_index(vec, key, exact)`（`StructType.pm:52-100`）；`units.all` 按 id 有序，`items.all`、`status.reports` 也被 `binsearch_index` 直接使用（`EventManager.cpp:854`、`1170`、`1201`）；`world.history.figures` 同样有 `instance-vector`（`df.history_figure.xml:1021`）。空间索引另用 `map_block.block_index[x][y][z]`（`df.world.xml:627-635`）与 DFHack 的建筑哈希缓存（`Buildings.cpp:415-434`）。
- **查找**：`df::unit::find(id)`（O(log N) 二分）；`df::item::find(id)`；`df::construction::find(coord)`（按坐标在 `world.event.constructions` 中查）；`Buildings::findAtTile`（先哈希后瓦片占位）；`Units::getUnitsInBox`（遍历 `units.all` 再按包围盒与过滤器筛选，`Units.cpp:697+`；复杂度 O(N_units) [归纳]）。
- **销毁**：DF 负责主体删除；DFHack 通过虚方法 `job_handler::cancel_job` 或直接操作链表/引用图（`Job::removeJob` 清反向引用后 `deleteJobStruct`，`Job.h:66-67`）；`PluginManager` 卸载插件时 `unregisterAll` 清事件监听（`EventManager.cpp:132-144`）与 Lua 绑定（`Plugin::reset_lua`，`PluginManager.cpp:781-797`）。没有 GC/世代句柄，外部必须用 ID + 每次 `find` 重新验证存在性（`EventManager.h:87-95` 的 `InventoryItem` 注释）。

### 问题 6：寻路/空间查询怎么做、复杂度与缓存？

- **地图块查找**：`block_index[x][y][z]` 三维指针表 O(1)（`df.world.xml:629-635`、`Maps.h:370-380`）；`cuboid::forCoord/forBlock` 提供矩形/方块遍历（`Maps.h:159-250`）；`Maps::forEachTile` 块主序扫描 + 过滤（`Maps.h:470-560`）。
- **块内寻路缓存**：`map_block.path_cost`（`pmap`：直行 `256*cost`、对角 `362*cost`）、`path_tag`（`dirmap`：洪泛同步标记，每轮自增、回绕清 0）、`walkable`（`levelmap`：0 不可走，A/B 同值可互通）、`map_edge_distance`（到可走边缘距离）在每次地图变化后重建（`df.block.xml:276-299` 注释）。`world->reindex_pathfinding` 标志“强制重算 `map_block.passable`”（`df.world.xml:717`）。
- **全局/跨层寻路**：`world->pathfinder` 含 `open_list_binary_heapst heap`、`pathstart/pathclear/direction_start/direction_clear/next_levelmap/cur_veg_move_stage/preparing_map`（`df.world.xml:723-733`）；`world_data` 还有 `open_list_binary_heap_2Dst open_list`（`df.region.xml:860`）与 `smm_pathing_data`；`open_list_binary_heapst` 定义见 `df.world.xml:183-198`——二叉堆开放列表表明为 A*/Dijkstra 类搜索 [推断]。`unit.path` 为 `coord_path` 结果缓存；`job.guide_path/cur_path_index` 缓存任务领路路径（`df.job.xml:1759-1760`）。
- **DFHack 侧**：`Maps::getWalkableGroup/canWalkBetween/canStepBetween`（`Maps.h:419-421`）封装可达性；`Units::teleport` 逐规则检查（墙、工事、`tile_building_occ`、门、`isImpassableTile` 虚方法、隐藏位、马车 3×3 足迹，`Units.cpp:786-900+`）；`Buildings::hasSupport/checkFreeTiles`（`Buildings.h:118-141`）；`pathable`、`suspendmanager`、`autolabor` 等插件/脚本在此之上做更高层判断。复杂度方面：块内表 O(1) 查询，跨块全图搜索由 DF 的开放列表承担；DFHack 的范围查询多为 O(单位数) 或 O(块数) [归纳]。

### 问题 7：世界如何生成、随机性/种子如何管理？

- **阶段**：`world_generatorst.state` 依次为 Initializing → PreparingElevation → SettingTemperature → RunningRivers → FormingLakesAndMinerals → GrowingVegetation → VerifyingTerrain → ImportingWildlife → RecountingLegends → Finalizing → Done（`df.region.xml:864-876`）；失败则 `num_rejects++` 并按 `map_reject_type` 记原因重试（`df.region.xml:878-880`、`df.d_basics.xml:3164-3205`）。
- **参数**：`worldgen_parms`（宽高、四类种子、高程/降雨/排水/野蛮度/火山活动范围与频率数组、洞穴层 openness/密度/水量、文明与巨兽数量上限、历史年数 `end_year` 等，`df.region.xml:45-160`）；中观细节由 `world_region_details`（17×17 biome/elevation、边缘 split 数组、`local_seed[16][16]`，`df.region_midmap.xml:107-175`）与 `world_region`（树种矩阵、dead_percentage、forces）描述。
- **种子与随机源**：世界中存 `seed/history_seed/name_seed/creature_seed` 四个字符串种子（`df.region.xml:47-51`），以及 `world->history_rng`（`hash_rngst`，`df.world.xml:699`）；`g_src` 的 `random.h` 提供 Mersenne Twister 包装 `trandom` 与种子栈 `push_trandom_uniform_seed/pop_trandom_uniform_seed`、`trandom_twist`（`docs/dev/g_src-notes.rst:581-583`）；DFHack 的 `Random::MersenneRNG`（`library/include/modules/Random.h:34-90`）复刻了 `df_trandom/df_loadtrandom` 两个函数（注释“Two exact replicas of functions in DF code”，`Random.h:85-87`），并可供脚本用 `dfhack.random` 生成可控随机数。DF 自身还在 `data/init/globals.lua` 与 `LuaState` 对闭源侧注册 `trandom`（`g_src-notes.rst:588-592`）。
- **确定性**：多个独立种子（种子/历史/命名/生物）暗示世界生成不同子系统可分别重放；DFHack 没有回放系统，`PersistentDataItem` 与 XML `since` 只解决兼容，不解决确定性验证 [观察]。

### 问题 8：存档/读档/版本迁移覆盖哪些状态、如何一致？

- **DF 状态**：由 DF 自身 `world.sav`/`world.dat` 等负责（DFHack 不改其格式）；`world->original_save_version` 与 `world->save_version` 记录世界生成与上次保存的 DF 版本（`df.world.xml` 字段；写入 `dfhack-status.dat`，`Persistence.cpp:229-238`）。
- **DFHack 侧状态**：`Persistence` 旁路文件 `dfhack-world.dat`、`dfhack-entity-<id>.dat`、`dfhack-status.dat`、`dfhack-perf-counters.dat`（`Persistence.cpp:202-251`）；每条目=键 + 7 个 int + 1 个字符串 + `fake_df_id`（`Persistence.h:44-87`）；TileMask 以 `block_square_event_world_constructionst` 存在地图块内（`World.cpp:306-336`）；插件/脚本也可用 `plugin_save_world_data/plugin_save_site_data` 与 `dfhack-config` 下的 JSON 文件（如 `overlay.json`）持久化。
- **一致性机制**：保存触发在 `doUpdate` 检测到手动保存、`autosave_request` 或进入保存界面时（`Core.cpp:1552-1565`）；读档在 `SC_WORLD_LOADED` 时 `Persistence::Internal::load` + `plug_mgr->doLoadWorldData` + 重载脚本，`SC_MAP_LOADED` 时若 `World::IsSiteLoaded()` 调 `doLoadSiteData`（`Core.cpp:1853-1870`、`1899-1901`）；`SC_MAP_UNLOADED` 清空事件管理器集合、`SC_WORLD_UNLOADED` 清空持久化缓存（`EventManager.cpp:334-362`、`Core.cpp:1927-1934`）。插件可在 `plugin_load_world_data/plugin_load_site_data` 里恢复启用状态（`PluginManager.cpp:1183-1204`）。
- **版本迁移**：XML 字段带 `since='vX.Y.Z'`（如 `df.job.xml:1731`、`df.region.xml:845`、`df.unit.xml:3178`）；全局地址表按二进制指纹匹配（`Core.cpp:1138-1154`）；启动时 `sizeof(world/game/plotinfo/gps)` 与全局表比对（`Core.cpp:1204-1247`）；插件 ABI 与版本强校验（`PluginManager.cpp:310-326`）。未见 DFHack 自身数据文件的 schema 版本字段或迁移代码 [观察：`Persistence.cpp` 读取直接用 `Json::Value` 无版本判断]；旧版持久化键名若变化需插件自行兼容。

### 问题 9：最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **证据（VTune，2026-01）**：DFHack 占采样 CPU ~21%（`lua53.dll` 3322、`dfhooks_dfhack.dll` 1750、插件 ~110）；占 ~11% L3 miss 与 ~11% DTLB walk；最大 Lua 停顿在 `luaH_getshortstr/luaD_precall/lua_geti/luaH_next/lua_getmetatable/luaC_checkfinalizer`；C++ 侧在 MSVC `std::_Hash/_Tree`、`std::string` 构造析构、`matchFocusString`、`Units::isActive`（`docs/dev/performance-plan.rst:13-34`）。
- **成因假设**：DF 自身每 tick 的内存流量把 DFHack 工作集逐出 L3，每 tick 从冷开始，指针追逐付满延迟；overlay 被怀疑主导每 tick 预算（尚未证明）（`performance-plan.rst:36-44`）。
- **已在代码中的手段**：阶段计时 `PerfCounters`（`Core.cpp:1679-1695`、`Core.h:83-131`）；事件频率门控（`EventManager.cpp:440-456`）；增量高水位 + 二分（`EventManager.cpp:854-880`）；小集合连续向量（`EventManager.cpp:527-538`）；`MapCache` 脏位写回与延迟解析（`MapCache.cpp:99-138`、`782-810`）；RFR `fletcher16` 增量哈希（`remotefortressreader.cpp:651-767`）；overlay 控件节流与每控件计时（`plugins/lua/overlay.lua:449-476`、`overlay.cpp:232-240`）；`RepeatUtil` 记录定时回调耗时（`repeat-util.lua:39-44`）；周期插件错开质数 tick（`persistent_per_save_example.cpp:68-78`）。
- **计划中的手段**：字段查找 `(fieldtable, TString*)` 直接缓存/稠密字段索引、减少 userdata 分配（`performance-plan.rst:150-170`）；tick 入口软件预取（`139-142`）；提高中断钩子间隔、GC 调参、审计每帧字符串与哈希表迭代（`99-113`）；Lua 堆分区分配器（`115-138`）。被否：PGO/LTO、LuaJIT、LLVM-JIT、强依赖大页（`52-70`）。

### 问题 10：若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

1. **零构建的 Lua 脚本命令**（首选）：放一个 `.lua` 到 `hack/scripts`（仓库内 `scripts/`），或用 mod 的 `scripts_modactive/`（仅该存档生效，`docs/guides/modding-guide.rst:42-70`）；用 `dfhack.*`（`LuaApi.cpp:4795-4824` 的模块表）与 `df.*` 反射树读写世界，用 `dfhack.timeout`/`repeat-util` 周期触发，用 `World::GetPersistentWorldData` 存状态；例如 `scripts/gui/teleport.lua`、`scripts/modtools/*`。**侵入面**：仅脚本目录；无需重编。
2. **事件驱动 Mod（无需轮询）**：`modtools/reaction-trigger.lua`、`reaction-product-trigger.lua`、`spawn-flow.lua`、`interaction-trigger.lua` 等通过 `eventful.registerReaction` 与事件回调，把 raw 反应/物品/交互映射到 Lua 逻辑（`plugins/lua/eventful.lua:93-102`、`scripts/modtools/`）；UI 用 `overlay` 注册 `OverlayWidget`（`docs/dev/overlay-dev-guide.rst:20-110`）。
3. **C++ 插件**（需要高性能或深度钩子时）：实现 `plugin_init` 注册命令、`plugin_onupdate` 周期逻辑，必要时 `VTableInterpose` 拦截虚方法（如 `plugins/overlay.cpp`、`building-hacks.cpp`）；用 `DFHACK_PLUGIN_LUA_FUNCTIONS` 把能力暴露给 Lua。**侵入面**：`plugins/` + `plugins/CMakeLists.txt`，发布需匹配 DFHack 版本与 ABI。
4. **远程控制**：`dfhack-run` 或自写 RPC 客户端调用 `RunCommand` 或插件 RPC（`dfhack-run.cpp:84-134`、`RemoteServer.h:44-52`）；RFR 模式展示如何新增“GetXxx”只读方法与“SetXxx/命令”写方法。
5. **替换/新增视屏**：`dfhack.screen.show(dfhack_lua_viewscreen)`（`LuaApi.cpp:3538-3552`、`Screen.h:229-237`）或 `Screen::Hide` 隐藏原界面。

**最小侵入排序（归纳）**：Lua 脚本（改文件即生效，可热重载）→ 事件/反应 Mod → overlay 控件 → 独立 C++ 插件 → vmethod 拦截 → 二进制补丁（已不推荐）。对自研 WorldBox-like 而言，应把“脚本 + 事件 + 数据定义”做成第一等公民，把 C++/原生扩展留给性能敏感钩子。

