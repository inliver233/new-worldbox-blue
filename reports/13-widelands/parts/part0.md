# 13-widelands 深度调研报告：Widelands

> 口径说明：本报告所有源码路径均相对 `repos/13-widelands/`；行号以本仓库快照 commit `c8a9ea134ba99eda297cc38be7ef50e5a807e761` 为准。精读对象为源码正文、数据脚本与构建/测试脚本；不采信 README 营销语作结论。推断处标 `[推断]`/`[归纳]`。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径 / commit：Widelands；https://github.com/widelands/widelands ；本地 `repos/13-widelands`；`git log -1` 得 `c8a9ea134ba99eda297cc38be7ef50e5a807e761 2026-12-17T08:08:10Z`（提交信息 "Fetched translations and updated data."）。`NEXT_STABLE_VERSION` 文件内容为 `1.4`；`Release_Notes.md` 已记录 1.4、1.3.1（2026-02-22）、1.3（2025-12-21，含市场贸易、经济区 districts、Add-on 地图下载）、1.2/1.1 等。
- 许可证：GPL v2+（`COPYING` 为 GPL v2 正文；README 称部分素材为 CC 许可，按各自目录标注）。
- 规模：`src/` 下 725 个 `.h` 与 695 个 `.cc`，合计约 302,434 行（去空行不计，含注释与 test/third_party）；按子目录 `cc+h` 行数：`src/ui` 83,170、`src/logic` 65,889、`src/scripting` 33,217、`src/graphic` 20,009、`src/economy` 15,881、`src/ai` 15,145、`src/network` 12,726、`src/third_party` 10,221、`src/map_io` 9,328、`src/commands` 8,449、`src/base` 5,885、`src/io` 5,169、`src/editor` 5,108、`src/game_io` 2,366、`src/website` 1,698、`src/sound` 1,681、`src/notifications` 498、`src/chat` 126。`data/` 下有 2,314 个 `.lua` 共 113,493 行（campaigns 27,241、tribes/buildings 22,566、tribes/initialization 16,877、tribes/workers 11,295、world 9,897、scripting 6,223、tribes/immovables 5,864、maps 3,570、tribes/wares 2,911、tribes/scripting 2,290、tribes/ships 1,144、templates 1,141）；另有 17,593 个 `.png`、1,664 个 `.po`、148 个 `.ogg`（按要求忽略图片与翻译正文，按子系统抽样 Lua/C++）。
- 语言/栈：C++17（`CMakeLists.txt:389` `-std=c++17`）、SDL2（SDL_image/SDL_mixer/SDL_ttf）、OpenGL（GLEW 或 glbinding）、Asio 网络、Lua（内嵌 `third_party/eris` 持久化与自研 `luna` 绑定）、gettext、zlib/libpng、minizip。CMake 构建 + `compile.sh`；Python 回归脚本 `regression_test.py`。
- 一句话定位：受《The Settlers II》启发的开源即时战略游戏（RTS），单机战役 + 多人对战；玩法核心是在“旗—路—搬运工”运输网络之上运转的部落经济、生产链、建造与军事扩张。
- 成熟度：活跃。1.3/1.3.1 已发布、1.4 在开发；仓库有 GitHub Actions（`.github/workflows/` 下 build、build_codecheck、build_clang_tidy、build_testsuite、build_macos/windows 等 12 个 workflow）、AppVeyor；README 称 master 在 Codeberg 与 GitHub 间由 bunnybot 双向镜像并自动格式化（C++/Lua/Python）。README 另含“AI 生成内容政策”禁止纯 AI 生成提交，属社区流程而非技术机制。
- 调研口径：本报告全部路径相对 `repos/13-widelands/`。第 4、9、10 章与附录 D 给出端到端调用链；附录 A/B/C/E/F/G 提供字段表、常量表、伪代码、锚点索引、术语与未验证项。

## 1. 项目定位与架构总览

**要解决的问题与设计目标。** Widelands 要同时满足四件事：(1) 复刻并扩展 Settlers II 的“间接控制”经济：玩家不能直接命令单个工人，只能通过建筑、旗、路、仓储策略和优先级间接操控物流；(2) 用数据驱动容纳多个部落、战役、场景与 Mod，而不让 C++ 引擎随内容膨胀（当前 5 个部落：amazons/atlanteans/barbarians/empire/frisians）；(3) 单机、局域网/互联网多人、回放共用同一套确定性模拟；(4) 运行中可随时保存/读取，并支持地图编辑器与随机地图生成。

**顶层目录职责表。**

| 目录 | 行数(cc+h) | 职责与代表符号 |
|---|---:|---|
| `src/logic` | 65,889 | 模拟核心：`Game`(`src/logic/game.h`)、`EditorGameBase`、`Map`/`Field`(`src/logic/map.h`,`field.h`)、`Player`(`player.h`)、`MapObject`/`Bob`(`map_objects/bob.h:68`)、`map_objects/tribes/*`、`world/*`、`game_controller.h`、`replay.*`、`save_handler.*` |
| `src/economy` | 15,881 | 物流与经济：`Economy`(`economy.h:57`)、`Flag`(`flag.h`)、`Road/RoadBase/Waterway`、`Request`、`Transfer`、`Supply/SupplyList`、`Router/RouteAStar`、`InputQueue/WaresQueue/WorkersQueue`、`ShippingSchedule`/`ShipFleet`/`FerryFleet`、`WarePriority` |
| `src/commands` | 8,449 | 命令模式与队列：`Command/GameLogicCommand/PlayerCommand`(`command.h:43-119`)、`CmdQueue`(`cmd_queue.h:28`)、约 60+ 个 `cmd_*.cc`（建造/拆除/攻击/贸易/军事/Lua 协程/同步检查） |
| `src/scripting` | 33,217 | Lua 绑定（`luna.h`/`luna_impl.h`、`lua_root/lua_game/lua_map/lua_ui` 等）、`LuaCoroutine`、`LuaTable`、ERIS 持久化 `persistence.cc`；大量 RST 文档内嵌 C++ |
| `src/ai` | 15,145 | `ComputerPlayer`(`computer_player.h:50`)、`DefaultAI`(`defaultai.cc` 8,408 行；`defaultai_warfare.cc` 1,551 行、`defaultai_seafaring.cc` 998 行)、`ai_help_structs`、`ai_hints` |
| `src/network` | 12,726 | Asio 异步 socket 线程、`GameHost`/`GameClient`、`NetworkTime`、`bufferedconnection`、同步报告/desync、internet gaming |
| `src/map_io` | 9,328 | `.wmf`/地图 packet 序列化与加载：`MapSaver`、`WidelandsMapLoader`、`MapObjectSaver/Loader`、`MapFlag/Road/Building/Resources/ScriptingPacket` 等 |
| `src/game_io` | 2,366 | `.wgf` 存档 packet：`GameSaver`/`GameLoader`、preload/class/player_info/economies/ai_persistent/cmd_queue/interactive_player packet |
| `src/graphic` | 20,009 | 延迟渲染 `RenderQueue`(`render_queue.h:78`)、OpenGL shader 程序（`gl/`）、`game_renderer.cc`、地形/道路/字体/动画/纹理图集、`minimap_renderer` |
| `src/ui` | 83,170 | `Panel` 事件循环与逻辑线程（`basic/panel.cc`）、`MapView`、`InteractiveBase/Player/Spectator`、各游戏窗口、编辑器 UI、主菜单（`fsmenu/`）、调试控制台 |
| `src/editor` | 5,108 | `EditorInteractive` 与 `MapGenerator`（`map_generator.cc` 随机地图） |
| `src/base`/`io`/`notifications`/`sound`/`chat`/`third_party` | 25,399 | 日志/异常/时间/加密/随机数/文本、文件系统（RealFS/ZipFS/LayeredFS）、通知总线、声音、聊天、内置第三方库 |
| `data/` | 113,493 Lua | `tribes/`（`initialization/*/init.lua+units.lua`、`buildings/{productionsites,militarysites,trainingsites,warehouses,...}/<tribe>/<b>/init.lua+register.lua`、`workers`、`wares`、`immovables`、`ships`、`economy_profiles`）、`world/terraform/resources/critters/immovables/init.lua/map_generation.lua`、`scripting/`（coroutine/objective/win_conditions/ui）、`maps/`、`campaigns/`、`templates/`、`txts/` |

**模块依赖方向与分层边界。** 依赖整体自上而下：`logic` 不依赖 `ui`/`ai`/`network`（`ui` 通过 `InteractiveBase` 持有 `EditorGameBase&`，`Game` 只持有抽象 `GameController`，见 `src/logic/game.h:520` 的 `std::shared_ptr<GameController> ctrl_`）；`economy` 依赖 `logic` 并反向被 `logic` 的建筑/工人使用（`PlayerImmovable` 内嵌经济指针，`src/economy/economy.h:57-89`）；`commands` 依赖 `logic`+`economy`；`ai`/`scripting`/`network`/`game_io`/`map_io`/`graphic`/`ui` 为上层。两处“反向”值得注意：(a) `Economy` 通过 `owner_.egbase()` 调 `Game::generate_economy_serial()` / `cmdqueue()`（`src/economy/economy.cc:42-50,723-736`）；(b) `graphic` 中 `game_renderer.cc` 引用 `logic/map_objects` 的描述类型做绘制，但逻辑层不引用图形层（`Field::brightness` 只是 6 邻域高度差的整数缓存，见 `src/logic/map.cc:1438-1483`）。

**入口与一次典型运行的控制流。**
1. `main`（`src/main.cc`）在初始化图形前设置线程身份；`WLApplication::run()`（`src/wlapplication.cc:945`）在栈上构造 `GameLogicThread`，其构造函数启动 `std::thread(&UI::Panel::logic_thread)`（`src/wlapplication.cc:239-256, 946`）。
2. 主线程（initializer 线程，即输入/绘制/UI 线程）进入对应模态界面的 `Panel::do_run()`（`src/ui/basic/panel.cc:363`）：订阅 `NoteThreadSafeFunction` 通知、循环 `handle_input → do_think(kObjects 锁) → do_redraw_now()`，绘制节拍 `kMaxFPS = 30`（`panel.cc:374-375`）。
3. 逻辑线程 `Panel::logic_thread()`（`src/ui/basic/panel.cc:203`）每 `kGameLogicDelay = 50 ms`（`panel.cc:200`）检查一次：若当前 `modal_` 面板带 `pf_logic_think` 标志且 `logic_thread_locked_` 是 `kFree`，则 CAS 成 `kLocked`，持 `MutexLock(kLogicFrame)` 调 `m->game_logic_think()`，结束后 CAS 回 `kFree`；异常经 `NoteThreadSafeFunction::instantiate` 转交主线程（`panel.cc:216-236`）。
4. `InteractiveBase::game_logic_think()`（`src/ui/wui/interactive_base.cc:902`）先计算“实际游戏速度”滑动平均，再调 `egbase().think()`。对 `Game` 即 `Game::think()`（`src/logic/game.cc:871`）：排空 `pending_player_commands_` → `ctrl_->think()`（单机时驱动所有电脑玩家 `DefaultAI::think()`）→ 若 `state_ == gs_running`，调用 `cmdqueue().run_queue(Duration(ctrl_->get_frametime()), get_gametime_pointer())` 并按需 `savehandler_.think(*this)`。
5. 模拟内实体通过 `schedule_act()` 入队 `CmdAct`（`src/logic/map_objects/map_object.cc:540-551`），由 `CmdQueue::run_queue()` 逐毫秒执行；每个 `GameLogicCommand` 执行前写同步流，`SyncWrapper` 同步维护 MD5（§9）。
6. 主线程下一次 `do_redraw_now()` 在 `kObjects` 锁内调用 `do_draw(rt)`，把可见地图字段提交 `RenderQueue`；渲染读取的是上一完整逻辑帧后的状态（`src/ui/basic/panel.cc:276-300`）。

