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

**全模块覆盖表（模板 §7.3 要求；每个顶层目录/模块一行）。**

| 模块/目录 | 职责 | 关键文件/符号 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `src/ai` | 电脑玩家 | `computer_player.h`、`defaultai.h/.cc`、`defaultai_warfare.cc`、`defaultai_seafaring.cc`、`ai_help_structs.h/.cc`、`ai_hints.h/.cc` | 精读核心头与 `think()`/任务表（全文：`computer_player.h`、`ai_hints.h`；分段：`defaultai.cc` 232-580 等） | 500 ms 节流 + 任务池（`SchedulerTaskId`、`kMaxJobs=4`、`sqrt(delay/400)`）+ 观察者 + `aihints` + 场景评分 + 遗留 `.wai` 基因组 | 分片任务池、数据化 AI 提示、离线参数框架 |
| `src/base` | 基础设施 | `mutex.h`、`multithreading.h/.cc`、`log.cc`、`random.*`、`crypto.*`、`times.*`、`string.*` | 全文：`mutex.h`、`multithreading.h/.cc`；检索其余 | 自定义 `MutexLock`（try_lock 轮询/锁借用/死锁检测）、`THREADSAFE` 跨线程调用、日志 | 可诊断锁与 `stay_responsive` 设计 |
| `src/chat` | 聊天消息结构 | `chat.h/.cc` | 检索 | `ChatMessage`（玩家号、发送者、文本、类型/接收者） | 低 |
| `src/commands` | 命令与队列 | `cmd_queue.h/.cc`、`command.h`、`cmd_*.cc`（建造/攻击/拆除/贸易/同步/脚本…） | 全文：`cmd_queue.h/.cc`、`command.h`；其余检索/抽样 | 三类命令、65536 桶时间轮、`CmdQueue` 存档/同步 | 延迟任务时间轮 + 命令模式 |
| `src/economy` | 物流与经济 | `economy.h/.cc`、`flag.h/.cc`、`road*`、`request*`、`transfer*`、`supply*`、`router*`、`routeastar.h`、`routing_node.h`、`ware_priority.*`、`input_queue*`、`shipping_schedule*`、`ship_fleet*`、`ferry_fleet*`、`portdock*` | 全文：`economy.h`、`flag.h`、`request.h`、`supply.h`、`supply_list.h`、`routeastar.h`、`router.h/.cc`、`routing_node.h`、`ware_priority.h/.cc`；分段：`economy.cc`、`flag.cc`、`road.cc`、`request.cc`、`shipping_schedule.h`、`ship_fleet.h` | `Economy`（合并/延迟分裂/区/目标库存）、`Request/Supply/Transfer`、旗图 A*、旗容量/拥堵、道路钱包、航运计划 | 需求-供给匹配、旗图路由、经济区与目标库存 |
| `src/editor` | 地图编辑器与生成器 | `map_generator.h/.cc`、`editorinteractive.*`、工具 | 分段：`map_generator.cc`；其余检索 | 中点位移噪声 + 直方图均衡 + 地形/资源/造物生成 + 起点选择 | 确定性随机地图生成框架 |
| `src/game_io` | 存档 packet | `game_saver.h/.cc`、`game_loader.h/.cc`、`game_*_packet.*` | 分段：`game_saver.cc`、`game_loader.cc`；检索 packet 文件名 | 6 步 packet 顺序、preload/addon 恢复、cmd_queue/AI 持久化 | 版本化 packet 存档 |
| `src/graphic` | 渲染 | `render_queue.h`、`game_renderer.cc`、`rendertarget.*`、`gl/*`、`minimap_renderer.*`、`animation/*`、`text/*`、`image_cache.*` | 全文：`render_queue.h`；分段：`game_renderer.cc`、`minimap_renderer.h` | 延迟渲染队列（program/z/不透明排序 + 批处理）、地形三角渲染、小地图分层增量 | 渲染批处理与逻辑解耦 |
| `src/io` | 文件/流 | `filesystem/*`（RealFS/ZipFS/LayeredFS）、`fileread.*`、`filewrite.*` | 检索/抽样 | 虚拟文件系统（目录/zip/多层叠加）、`FileRead/FileWrite` 小端读写 | 统一 FS 抽象 + 目录/zip 双形态 |
| `src/logic` | 模拟核心 | `game.h/.cc`、`editor_game_base.*`、`map.h/.cc`、`field.h`、`pathfield.h`、`nodecaps.h`、`player.h`、`vision.h`、`message_queue.h`、`replay.*`、`game_controller.h`、`single_player_game_controller.*`、`replay_game_controller.*`、`map_objects/*`（`bob.h`、`tribes/*`、`world/*`）、`save_handler.*`、`description_manager.h/.cc`、`descriptions.h/.cc` | 全文：`field.h`、`nodecaps.h`、`pathfield.h`、`vision.h`、`message_queue.h`、`filesystem_constants.h`、`trade_agreement.h`、`bob.h`、`game_controller.h`、`single_player_game_controller.cc`、`replay_game_controller.cc`、`replay.h/.cc`、`description_manager.h`、`pathfield.h`；分段：`game.cc`、`map.cc`、`economy` 等 | 双线程逻辑帧、命令队列驱动、`Field` 能力缓存、逐单位 A*、Bob 任务栈、生产程序、存档/同步流 | 模拟时间/命令/状态机/地形缓存 |
| `src/map_io` | 地图序列化 | `map_saver.cc`、`widelands_map_loader.cc`、`map_*_packet.*`、`map_object_saver/loader.*` | 分段：`map_saver.cc`、`map_scripting_packet.cc`、`widelands_map_loader.cc` 局部；检索 | 20+ 个 map packet、`binary/bob` 旧格式兼容、Lua `globals.dump`、对象序号重映射 | 分 packet 版本化与懒加载兼容 |
| `src/network` | 多人 | `network.h`（`NetworkTime`）、`gamehost.*`、`gameclient.*`、`nethost/netclient*`、`bufferedconnection.*`、`network_protocol.h`、`internet_gaming.*` | 分段：`gamehost.cc`（同步报告）、`gameclient.cc`、`network.h`、`network_protocol.h`；其余检索 | Asio 线程、主机权威命令广播、弹性 `NetworkTime`、周期同步哈希、desync 诊断、中继/大厅 | 主机中继 lockstep + MD5 同步校验 |
| `src/notifications` | 通知总线 | `notifications.h`、`notifications_impl.h`、`note_ids.h` | 检索/抽样 | `CAN_BE_SENT_AS_NOTE` 类型化 Note、订阅/发布、线程安全函数投递 | 类型化事件总线 |
| `src/scripting` | Lua 绑定/持久化 | `lua.h`、`lua_interface.*`、`luna*`、`lua_root.cc`、`lua_game.cc`、`lua_map.cc`、`lua_coroutine.*`、`persistence.*`、`eris.h`、`lua_ui.cc` | 分段/全文：`lua_coroutine.cc` 部分、`persistence.cc` 片段、`lua_root.cc` 描述 API；`coroutine.lua` 全文 | `new_*_type` 描述入口、Luna 绑定、Lua 全局 Eris 持久化、协程定时命令 | 脚本驱动的数据/对象/事件 API |
| `src/sound` | 音频 | `sound_handler.*`、`music.*` 等 | 未读（仅清单） | SDL_mixer 封装、音乐/音效 set | 低 |
| `src/third_party` | 内置库 | `eris`、`tinygettext`、`libmd`、`minizip` 等 | 未读（仅清单） | Lua 持久化、gettext 解析、MD5、zip | 可替换为系统库 |
| `src/ui` | UI/事件循环/视图 | `basic/panel.h/.cc`、`wui/mapview.*`、`wui/interactive_base.cc`、`wui/interactive_player.cc`、`game/*`、`editor/*`、`fsmenu/*` | 分段：`panel.cc`、`mapview.cc/h`、`interactive_base.cc`；其余仅清单/检索 | `Panel` 树事件循环、`logic_thread`、30 FPS 绘制、模态/`pf_logic_think`、`stay_responsive`、窗口/控件体系 | 双线程帧锁与可响应等待 UI |
| `src/website` | 维基/图集工具 | `website_common.cc`、`create_spritesheet.cc` 等 | 未读（仅清单） | 复用 `EditorGameBase`/`Descriptions` 离线生成资源 | 低 |
| `data/` | 游戏数据 | `tribes/`（5 部落）、`world/`、`scripting/`、`maps/`、`campaigns/`、`templates/`、`i18n/`、`txts/` | 全文：`tribes/initialization/barbarians/init.lua`、`buildings/.../lumberjacks_hut/init.lua+register.lua`、`world/terrains/desert/beach/init.lua`、`scripting/coroutine.lua`；分段：`units.lua`、`map_generation.lua`、`brewery/init.lua`、`economy_profiles` | 部落= Lua 表+程序 DSL；世界=地形/资源/造物/地图生成配置；脚本库=协程/目标/胜利条件 | 完全数据驱动的内容体系 |
| `cmake/` | 构建规则/代码检查 | `CMakeLists.txt`、`cmake/` | 检索 | CMake 选项（ASAN/TSAN/tests/codecheck）、`-std=c++17` | 常规 |
| `doc/` | 文档 | `doc/sphinx/source/{geometry,implementation,...}.rst` | 读 `geometry.rst`、`implementation.rst` | 几何/脚本实现说明、自动生成 Lua API | 文档与代码内 RST 同步 |
| `test/` | 脚本测试地图/夹具 | `maps/*.wmf`、`scripting/*.lua`、`templates/test_*` | 全文 `stable_save.lua`；部分 `lua_testsuite.wmf/scripting` 清单与 `test_headquarters-defeat_all.lua` | 场景地图 + `lunit` + `stable_save` + 模板测试 | 以“游戏内脚本”为测试的语言一致测试法 |
| `utils/` | 工具脚本 | `syncstream/*`、格式/翻译/打包脚本 | 仅清单 | 同步流解码、格式化、打包 | 同步流可观测性工具 |
| `xdg/`、`debian/`、`.github/`、`.tx/` | 桌面集成/打包/CI/翻译平台 | 工作流 yaml、deb 规则 | 检索 | GitHub Actions 12 个 workflow（build/codecheck/clang-tidy/testsuite/平台构建）；Transifex 配置 | CI 分 job 与 `paths-filter` 触发 |
| 根文件 | `CMakeLists.txt`、`compile.sh`、`regression_test.py`、`README.md`、`COPYING`、`ChangeLog` 等 | 见各文件 | 分段 `regression_test.py`；检索构建/许可 | CMake + Python 回归（`--fail-on-errors`、ASAN/LSAN、多 worker、超时） | 可复用的无头回归测试框架 |

## 2. 核心模拟循环与时间调度

**主循环位置与结构。** Widelands 有两条主循环，而不是一条：

1. **UI/渲染主循环**位于 `UI::Panel::do_run()`（`src/ui/basic/panel.cc:363-490`）。它在初始化线程中运行：进入时先把 `logic_thread_locked_` 置为 `kEndingConfirmed` 以阻止逻辑线程抢跑，`start()` 初始化完成后改为 `kFree` 通知逻辑线程可工作（`panel.cc:385-410`）；循环体中每轮：`handle_notes()`（处理跨线程投递的函数）→ `app.handle_input()` → 到达节拍时 `do_think()`（持 `kObjects` 锁）与 `do_redraw_now()`；绘制周期 `kMaxFPS = 30`，`kDrawDelay = 1000 / kMaxFPS ≈ 33 ms`（`panel.cc:372-375, 406-447`）。
2. **逻辑线程**入口是 `Panel::logic_thread()`（`src/ui/basic/panel.cc:203-240`），由 `WLApplication::run()` 中栈对象 `GameLogicThread` 构造的 `std::thread(&UI::Panel::logic_thread)` 启动（`src/wlapplication.cc:239-256, 946`）。线程函数第一件事 `set_logic_thread()`（`panel.cc:204`），随后 `while (!app.should_die())`：拷贝当前 `modal_`，若它有 `pf_logic_think` 且 `logic_thread_locked_` 经 CAS 从 `kFree` 变 `kLocked`，则持 `MutexLock(kLogicFrame)` 调 `m->game_logic_think()`，完成后 CAS 回 `kFree`，并可响应 `kEndingRequested → kEndingConfirmed`；每次循环末尾无条件 `SDL_Delay(kGameLogicDelay)`，`kGameLogicDelay = 50` ms（`panel.cc:200, 238`）。也就是说逻辑帧的**尝试频率约 20 Hz**，一帧能推进多少模拟时间由控制器决定，而不是固定 20 tick/s。

**一次逻辑帧推进多少游戏时间（可变步长）。** `InteractiveBase::game_logic_think()`（`src/ui/wui/interactive_base.cc:902-945`）先记录 `last_frame_realtime_ = SDL_GetTicks()` 与 `last_frame_gametime_ = egbase().get_gametime()`，用过去约 1 秒的滑动平均 `avg_actual_gamespeed_` 统计“真实游戏速度百分比”，再调用 `egbase().think()`。`Game::think()`（`src/logic/game.cc:871-889`）依次：
- 排空 UI 线程投递的 `pending_player_commands_`，每条在 `MutexLock(kCommands)` 下 `do_send_player_command()`；
- `ctrl_->think()`：单机控制器 `SinglePlayerGameController::think()`（`src/logic/single_player_game_controller.cc:49-79`）用真实时间差 `frametime = curtime - lastframe_`，负值归零、超过 1000 ms 截断为 1000 ms（防止卡顿时模拟雪崩），再乘 `real_speed() / 1000`（`speed_` 来自配置 `speed_of_new_game`，默认 1000），得到目标时间 `time_ = game_.get_gametime() + Duration(frametime)`；若启用 AI 且游戏已加载，则对每个非本地玩家 `instantiate`（若尚未创建）并调用 `computerplayers_[p-1]->think()`；
- 若 `state_ == gs_running`，`cmdqueue().run_queue(Duration(ctrl_->get_frametime()), get_gametime_pointer())` 即 `time_ - gametime`；然后 `savehandler_.think(*this)` 检查自动保存/待处理保存请求。
因此单机“1 倍速”下模拟时间≈真实时间；2 倍速/暂停通过 `speed_` 与 `paused_` 改变 `real_speed()`（`single_player_game_controller.cc:94-112`）。回放控制器 `ReplayGameController::think()`（`src/logic/replay_game_controller.cc:36-63`）用同样的限幅与倍速公式推进 `time_`，但它的输入来自 `ReplayReader::get_next_command(time_)` 循环读取命令日志并 `game_.enqueue_command(cmd)`；日志读尽时排 `CmdReplayEnd`。`ReplayGameController::send_player_command()` 直接抛 `wexception`（`replay_game_controller.cc:65-67`），即回放中玩家不能下发命令。

**命令队列：65536 桶时间轮 + 桶内小顶堆。** `CmdQueue`（`src/commands/cmd_queue.h:28-96`）是模拟内唯一“延迟任务/事件队列”。结构：`kCommandQueueBucketSize = 65536`；`std::vector<std::priority_queue<CmdItem>> cmds_`；`CmdItem{Command* cmd; int32_t category; uint32_t serial;}`，比较器先比 `duetime` 再比 `category` 再比 `serial`（`cmd_queue.h:53-73`），其中 `category = cat_nongamelogic(0) | cat_gamelogic(1) | cat_playercommand(2)`；`enqueue()` 时：`PlayerCommand` 用其 `cmdserial()`、其他 `GameLogicCommand` 用自增 `nextserial_++`、非游戏逻辑命令 serial 恒为 0（`cmd_queue.cc:73-95`）。`run_queue(interval, game_time_var)`（`cmd_queue.cc:97-129`）：
```
final_time = game_time_var + interval
while (game_time_var < final_time):
    bucket = cmds_[game_time_var.get() % 65536]
    while bucket 非空且 bucket.top().cmd.duetime() <= game_time_var:
        pop; --ncmds_; assert(game_time_var == c.duetime())
        if c 是 GameLogicCommand: 写 syncstream(kRunQueue, duetime, c.id())
        c.execute(game_); delete c
    game_time_var.increment()   // 每次 +1 ms
```
它**以 1 毫秒为步长**前进游戏时间，所以 `get_gametime()` 是毫秒整数 `Time`。`CmdQueue` 文件头注释记录了这个结构是被性能逼出来的：旧实现是单一 `priority_queue` 按 execution_time/serial/type 排序，“在大游戏里被证明是性能瓶颈”，改成定长分桶后“对时间近乎 O(1) 访问，且实践上几乎所有桶都被用到，内存开销不大”；先试 `unordered_map` 却“按 gametime 访问时无限膨胀”，遂回退到简单 vector；代价是存档时要遍历到找不到新命令为止（`cmd_queue.h:30-46`）。
队列中的命令带 `QueueCommandTypes id()`（`commands/queue_cmd_ids.h`），执行前写入同步流的只有 `duetime + id`（不含参数），配合各命令自己写入的细节（如 `CmdAct` 写对象 serial 与类型）构成确定性核验依据。

**场景中的“定时器”如何实现。** 三层机制统一落到命令队列：
1. 实体级：`MapObject::schedule_act(game, tdelta, data)` 构造 `CmdAct(game.get_gametime() + tdelta, *this, data)` 入队，返回绝对时间（`src/logic/map_objects/map_object.cc:540-551`）。`CmdAct::execute()` 写同步流 `SyncEntry::kCmdAct + obj_serial + 对象类型` 后调用 `obj->act(game, arg)`（`src/commands/cmd_act.cc:37-50`）；如找不到对象则写 `MapObjectType::MAPOBJECT` 占位，注释说明“the object must queue the next CMD_ACT itself if necessary”。
2. Bob 任务级：`Bob::schedule_act(game, tdelta)` 用当前 `actid_` 作为 data（`src/logic/map_objects/bob.cc:221-225`），`Bob::act()` 一进来先比较 `data != actid_` 丢弃“旧一次 act 期间重复排的/过期的”唤醒（`bob.cc:153-166`）；`do_act()` 调当前栈顶 `task.update(game, state)`，并断言该次 update 内至少调用过 `schedule_act/skip_act/pop_task/send_signal` 之一，否则抛 `wexception("MO(%u): update[%s] failed to act")`（`bob.cc:184-217`）。
3. 经济级：`Economy::start_request_timer(delta = 200 ms)` 若 `flags_` 非空则取任意旗，向队列压 `CmdCallEconomyBalance(game->get_gametime() + delta, flag, type, request_timerid_)`（`src/economy/economy.cc:723-736`）；`CmdCallEconomyBalance::execute()` 找旗后调 `flag->get_economy(type_)->balance(timerid_)`（`src/commands/cmd_call_economy_balance.cc:48-52`）；`Economy::balance(timerid)` 首先 `if (request_timerid_ != timerid) return; ++request_timerid_;`（`src/economy/economy.cc:1370-1375`）——即同一经济多次 rebalance 请求只会让最新一个代号生效，天然合并重复定时器，并且该定时器本身是 `GameLogicCommand`（随存档保存、随回放重放、进同步流）。
4. AI 级并非纯定时命令，而是挂在 `ctrl_->think()` 里每帧被调、内部自节流 `DefaultAI::think()`（见下）；它的“到期任务”由内存中的 `taskPool` 的 `due_time` 比较决定（`src/ai/defaultai.cc:232-331`）。
5. Lua 脚本级：`CmdLuaScript`（地图 init/win condition 等初始脚本）与 `CmdLuaCoroutine`（协程唤醒）；协程 `sleep(ms)` 返回 `wl.Game().time + ms` 作为 yield 值（`data/scripting/coroutine.lua:36-77`），C++ 侧把 yiled 值转成下一次 `CmdLuaCoroutine` 的 duetime。`CmdLuaCoroutine::execute` 在 `kObjects`+`kLua` 锁内 `resume()`（`src/scripting/lua_coroutine.cc:70-90`），从而 Lua 计时也完全走命令队列并写入同步流。

**系统/阶段执行顺序及其原因。**
- 逻辑帧内顺序固定为：**投递的玩家命令 → 控制器（AI/时间推进）→ 命令队列按毫秒执行 → 自动保存检查**。`Game::think()` 先排空 `pending_player_commands_` 再 `ctrl_->think()`：单机 AI 在同一帧看到的是上一帧队列尚未执行的命令结果，而玩家命令可在本帧的 `run_queue` 中以 `duetime = get_gametime()` 立即执行；若因跨线程延迟导致 `duetime <= gametime`，`do_send_player_command()` 会把 duetime 顺延为 `gametime + 1` 并打日志（`src/logic/game.cc:850-868`），这解释为何 UI 输入永远不会“回到过去”。
- 队列内同毫秒顺序由 `(category, serial)` 决定：非游戏逻辑命令 < 游戏逻辑命令 < 玩家命令；同类玩家命令按 `cmdserial`（主机制定，主机/客户端一致）。注释明确目的：“命令在所有系统上以同样顺序执行，独立于 priority_queue 实现细节”（`cmd_queue.h:56-60`）——这是确定性 lockstep 的基础。
- 帧间顺序：`can_start_working()` 等条件在 `ProductionSite::act()` 的 `program_time_` 到期时才检查；`Bob::act()` 内 `init_auto_task()` 只在栈空时跑；所有跨实体的通知（`Notifications::publish<Note...>`）同步分发，但 `Panel`/`InteractiveBase` 依赖的 `NoteThreadSafeFunction` 是投递到主线程 `notes_` 队列延后处理（`panel.cc:242-256`）。原因在于避免逻辑线程直接触碰 UI 状态与 OpenGL。

**暂停、加速与退出。**
- 暂停：`GameController::real_speed()` 在 `paused_` 为真时返回 0（`single_player_game_controller.cc:94-96`；`replay_game_controller.cc:77-79`），`frametime` 变 0，`run_queue` 空转，`get_sync_hash` 不变；AI 的 `next_ai_think_` 同样因 gametime 不前进而暂停。
- 加速：`desired_speed`/`real_speed` 单位为“毫秒模拟时间/秒真实时间”，上限来自 UI 与选项层；`DefaultAI::think()` 在 `auto_speed` 模式下会按 AI 任务延迟自动加/减 `desired_speed`（`delay_time > 4500` → −200，`< 2000` → +100，且仅当 `desired_speed` 在 (950,30000) 内才调整，`defaultai.cc:262-275`）。
- 退出：`WLApplication::run()` 结束时把 `should_die_ = true`；`GameLogicThread` 析构器先置 `*should_die_ = true` 再 `thread_.join()`（`wlapplication.cc:245-256`），保证逻辑线程异常时也能被捕获打印而非 `std::terminate`。主线程 `Panel::do_run()` 退出时若逻辑线程仍在跑，会把 `logic_thread_locked_` 设为 `kEndingRequested`，在绘制“Game ending – please wait…”的同时等待 `logic_thread_locked_ == kEndingConfirmed`（`panel.cc:456-478`），避免半帧状态被析构。
- 跨线程互等：逻辑线程内抛出的 `WException`/`std::exception` 被捕获后通过 `NoteThreadSafeFunction::instantiate([&e]{ throw ...; }, true, false)` 转交初始化线程（`panel.cc:221-231`）；初始化线程的 `handle_notes()` 执行这些函数时异常会从 `do_run()` 冒出，由上层 `WLApplication` 做 `emergency_save`（`wlapplication.cc` 中 `run_single_player` 等 catch 块，见 `wlapplication.cc:928-940` 附近）。

**帧率与存档时机的问题（真实注释）。** `Game::think()` 内 `savehandler_.think(*this)` 的注释直言：“TODO(sirver): This is not good. Here, it depends on the speed of the computer and the fps if and when the game is saved - this is very bad for scenarios and even worse for the regression suite (which relies on the timings of savings.)”（`src/logic/game.cc:878-881`）。这解释了回归测试里 `test/scripting/stable_save.lua` 的做法：脚本主动 `game:save(savename)`，先设 `desired_speed = 1000` 并 `sleep(1000)`，保存后 `wake_me(initial_gametime + wait)` 再轮询 `game.last_save_gametime` 直到变化且不相等，才恢复速度（`stable_save.lua:6-38`）。

## 3. 世界生成与环境模拟

**地图几何模型（六边形 + 三角形双网格 + 环面）。** Widelands 的地图本质上是“顶点（节点/Field）数组 + 每个顶点下挂两个三角形（d、r）”。`Field::Terrains { DescriptionIndex d, r; }`（`src/logic/field.h:78-82`）与 `Field` 只存三个正向边 `road_east/road_southeast/road_southwest`（`field.h:283-285`）共同定义了这个结构：每个节点有 6 个邻居（`WALK_NW, WALK_NE, WALK_E, WALK_SE, WALK_SW, WALK_W`，`get_neighbour` 在 `src/logic/map.cc` 处理正反向），地图 x、y 双向环绕（`normalize_coords`，`map.cc:2254+`）。`Coords{int16_t x, y}` 大小 4 字节（`src/logic/widelands_geometry.h:66-80` 的 `static_assert(sizeof(Coords)==4)`），`Area<Coords>{x,y,radius}`、`HollowArea`、`FCoords{Coords, Field*}` 构成范围与带字段指针的坐标类型；半径 `r` 的顶点区域大小公式 `3*r*(r+1)+1`（`calc_area_size`，`widelands_geometry.h:86-88`）。坐标体系与渲染细节见 `doc/sphinx/source/geometry.rst`（该文档明确：“地图由三角形组成……整体形成环面；一个顶点有 6 个相邻三角形，因此每个顶点 2 个三角形；顶点还有 3 条边”）。高度范围 `MAX_FIELD_HEIGHT = 60`（`field.h:33`），`Field::set_height` 把值夹在 `[0,60]`（`field.h:246-248`）。

**地形与“能力”是数据。** `TerrainDescription::Is` 是位标志（`src/logic/map_objects/world/terrain_description.h:41-48`）：
`kArable = 0, kWalkable = 1, kWater = 2, kUnreachable = 4, kMineable = 8, kUnwalkable = 16`（注意 `kArable=0` 意味着 arable 是其他位都不含时的“默认可建”类型，代码里 `get_types()` 用 `(Is & ~...)` 判断，见同名文件）。地形的完整定义在 `data/world/terrains/**/init.lua` 的 `wl.Descriptions():new_terrain_type{...}`（文档式注释与样例见 `data/world/terrains/desert/beach/init.lua:1-192`）：`name, descname, is, valid_resources, default_resource, default_resource_amount, textures, dither_layer, temperature, humidity, fertility, enhancement`。例如沙滩 `is="walkable"`、`valid_resources={}`、`dither_layer=61`、`temperature=179`、`humidity=500`、`fertility=100`、`enhancement={diking="desert4"}`（`beach/init.lua:177-190`）。`new_terrain_type` 在 C++ 侧只是 `new_map_object_description(L, MapObjectType::TERRAIN)`（`src/scripting/lua_root.cc:831-834`）→ `Descriptions::add_object_description()` 构造 `TerrainDescription`（`src/logic/map_objects/world/terrain_description.cc`，接受 `LuaTable` 与 `dither_layer_disambiguator`，后者用于给不同 add-on 的 dither 层乘 `kMaxDitherLayerDisambiguator=100` 错开，`terrain_description.h:59-65`）。

**节点能力（NodeCaps）的两遍计算。** `NodeCaps` 枚举（`src/logic/nodecaps.h:24-60`）：
`CAPS_NONE=0, BUILDCAPS_SMALL=1, BUILDCAPS_MEDIUM=2, BUILDCAPS_BIG=3, BUILDCAPS_SIZEMASK=3, BUILDCAPS_FLAG=4, BUILDCAPS_MINE=8, BUILDCAPS_PORT=16, BUILDCAPS_BUILDINGMASK=3|8|16, MOVECAPS_WALK=32, MOVECAPS_SWIM=64`。
`Map` 保存 `caps`（考虑现有地图对象后的当前值）与 `max_caps`（忽略地图对象、理论最大值）。`recalc_for_field_area(egbase, Area<FCoords>)`（`src/logic/map.cc:178-201`）分两遍：
- **Pass 1**：`recalc_brightness(f)`（取 6 个邻居高度差，更新 `brightness`，`map.cc:1438-1483`）；`recalc_border(f)`；`recalc_nodecaps_pass1(egbase, f)` 即 `f.field->caps = calc_nodecaps_pass1(egbase, f, true); max_caps = calc_nodecaps_pass1(..., false)`（`map.cc:1486-1489`）。
- **Pass 2**：`recalc_nodecaps_pass2(egbase, f)` 以 `caps` 为初值，再考虑右下邻居 `br` 是否可建旗、调用 `calc_buildsize()` 并应用坡度/高差/连通性约束后写回（`map.cc:1635-1725`）。
Pass 1 细节（`map.cc:1491-1632`）：统计 6 个相邻三角形（`tr.d, tl.r, tl.d, l.r, f.d, f.r`）的 `kUnwalkable/kWater/kUnreachable` 数量；`cnt_unwalkable < 6` → 可走；`cnt_water == 6` → 可游；`cnt_unreachable != 0` → 清除 WALK 与 SWIM；`consider_mobs` 时若节点上有非 RoadBase 且 `get_size() >= SMALL` 的 immovable，则按该物是否可通行决定是否再清移动能力，并直接返回（不建旗/不建楼）；若可走且（考虑对象时）半径 1 内无旗，则 `caps |= BUILDCAPS_FLAG`。Pass 2 细节（`map.cc:1650-1725`）：若 `br`（考虑对象时）没有 `BUILDCAPS_FLAG` 且其 immovable 不是旗 → 直接返回（没有“东南紧邻旗”就不能起楼）；`calc_buildsize()` 得 SMALL/MEDIUM/BIG/NONE 与是否 `mine`；若 BIG 还需 `l(f), tl(f), tr(f)` 的 `calc_buildsize` 也都是 BIG，否则降为 MEDIUM；BIG 若破坏连通性（`is_cycle_connected(br, {WALK_NE, WALK_NE, WALK_NW, WALK_W, WALK_W, WALK_SW, WALK_SW, WALK_SE, WALK_E, WALK_E})` 为假）降 MEDIUM；非 BIG 若 `is_cycle_connected(br, {WALK_NE, WALK_NW, WALK_W, WALK_SW, WALK_SE, WALK_E})` 为假则拒绝；矿点条件 `br.height - f.height >= 4`；对非矿建筑：一环邻居高差 `>= 4` 拒绝、`>= 3` 降 SMALL；`|br.height - f.height| >= 2` 拒绝；二环高差 `>= 3` 且当前 ≥ MEDIUM 时降 SMALL；BIG 且 `is_port_space(f)` 且 `find_portdock` 非空才加 `BUILDCAPS_PORT`。这些阈值是“地形起伏决定建筑选址”的全部规则，局部变化只重算受影响区域（`radius` 2 环内，注释 `map.cc:1398-1425` 说明高度/地形/robust MapObject 变化只需重算两跳内节点）。
渲染光照的 `brightness` 也只来自高度差：`recalc_brightness` 读 `height - neighbour.height` 对 6 个邻居（左、右、左上、右上、左下、右下）后 `set_brightness(...)`（`map.cc:1438-1483`），没有光照贴图/昼夜循环。

**地形行走代价公式（整数化）。** 常量 `#define BASE_COST_PER_FIELD 1800`、`#define SLOPE_COST_DIVISOR 50`、`#define SLOPE_COST_STEPS 8`（`src/logic/map.cc:2027-2029`）。注释给出的公式：
```
f = 1.0 + d(Slope) - d(0)
d(Slope) = (Slope + S) * (Slope + S - 1) / (2 * D),  S = SLOPE_COST_STEPS = 8, D = SLOPE_COST_DIVISOR = 50
cost = BASE_COST_PER_FIELD * f  （单位：毫秒）
```
实际实现为避免浮点：`calc_cost_d(slope) = ((slope+8)*(slope+7))`，`slope` 先夹到不小于 `-8`；`calc_cost(slope) = BASE * (2*50 + calc_cost_d(slope) - calc_cost_d(0)) / (2*50)`（`map.cc:2066-2079`）。方向步代价 `calc_cost(coords, dir)` 取 `neighbour.height - coords.height` 作为 slope（上坡正、下坡负）；`calc_bidi_cost` 为往返平均（`map.cc:2087-2124`）；整条路径代价 `calc_cost(Path&, forward*, backward*)` 逐边累加并同时算反向代价（`map.cc:2129-2147`），`RoadBase::set_path()` 用它填 `cost_[2]`（`src/economy/roadbase.cc:109-124`），因此同一条路两个方向价格不同。启发式：`calc_cost_estimate(a,b) = calc_distance(a,b) * 1800`；下界 `calc_cost_lowerbound = calc_distance * calc_cost(-8)`（`map.cc:2037-2046`）。

**逐单位 A*（`Map::findpath`）。** 签名（`src/logic/map.cc:2254-2262`）：
`int32_t Map::findpath(Coords instart, Coords inend, int32_t persist, Path& path, const CheckStep& checkstep, uint32_t flags, uint32_t caps_sensitivity, WareWorker type) const`。
- 起终点相同返回 0；`checkstep.reachable_dest(end)` 为假返回 -1；`persist != 0` 时 `upper_cost_limit = persist * calc_cost_estimate(start, end)`（`persist` 即“最多允许多少倍直线代价”，0 表示不设上限），超过上限仍有未展开节点则放弃，并把已找到的部分路径写回 `path`（`map.cc:2278-2410`）。
- 入口 `MutexLock m(MutexLock::ID::kPathfinding)`（`map.cc:2294`）；`std::shared_ptr<Pathfields> pathfields = pathfieldmgr_->allocate()` 取得一块 `Pathfield[]`，用 `pathfields->cycle` 作为本轮“时间戳”；起点 `real_cost=0; estim_cost=calc_cost_lowerbound(start,end); backlink=IDLE` 入堆。
- 主循环取堆顶（`Pathfield::Queue = CookiePriorityQueue<Pathfield, LessCost>`，按 `real_cost + estim_cost` 小顶），用 `curpf - pathfields->fields.get()` 反算 `Field*`；`cur == end` 结束。邻居遍历用棋盘奇偶交替的方向序 `order1={NW,NE,E,SE,SW,W}` / `order2={NW,W,SW,SE,E,NE}`，注释“avoid bias by using different orders when pathfinding”（`map.cc:2334-2339`）；`checkstep.allowed(...)` 决定可走性；代价加 `calc_cost(cur, dir)`（若 `flags & fpBidiCost` 用 `calc_bidi_cost`）；若 `caps_sensitivity > 0`，按邻居 `get_caps() & BUILDCAPS_SIZEMASK` + mine(+1) + port(+9) 乘 `caps_sensitivity` 加到代价上（让工人绕开宜建地，`map.cc:2358-2365`）；未访问（`cycle != 本轮`）则入堆，已访问且 `cost < neighbpf.cost(type)` 则 `decrease_key`。结束沿 `backlink` 回卷生成 `Path`。
- `Pathfields` 池化：`PathfieldManager::allocate()` 复用空闲缓冲，`Pathfields::fields` 为 `std::unique_ptr<Pathfield[]>`，`Pathfield` 注释说明尺寸按 16 字节对齐（`src/logic/pathfield.h:38-88`）。这使寻路可重入（UI 预览路径与逻辑线程同时查图）且避免每次 `O(地图节点数)` 清零；`MutexLock(kPathfinding)` 则把并发查询串行化。

**随机地图生成管线（`src/editor/map_generator.cc`）。** `UniqueRandomMapInfo` 字段：`mapNumber, w, h, resource_amount ∈ {raLow, raMedium, raHigh}, world_name, waterRatio, landRatio, wastelandRatio, numPlayers, islandMode`，并支持 `generate_id_string/set_from_id_string` 把整组参数编码成可分享的 map ID（`src/editor/map_generator.h:43-69`）。`MapGenerator` 构造时 `egbase.lua().run_script("world/map_generation.lua")` 读取各“世界/主题”（如 `greenland`）的 `heights`（ocean/shelf/shallow/coast/upperland/mountainfoot/mountain/snow/summit 的阈值）、`areas`（water/land/wasteland/mountains 的权重、各地形列表）、`bob_categories`（trees/bushes/grasses/standing_stones/rocks/wasteland_doodads 的 immovables 与 critters）、`land_resources`（`data/world/map_generation.lua:1-120+`）。`create_random_map()`（`map_generator.cc:591-845`）步骤：
1. 独立 `RNG rng; rng.seed(map_info_.mapNumber)`——不消耗游戏 RNG，因此同一 mapNumber 生成完全相同地图。
2. 生成 1 张 `elevations` + `random2/random3`（陆地地形选择）+ `random4`（荒地）+ `random_rsrc_1..4`（资源）+ 每个 `land_resource` 一张 `random_bobs[ix]`，全部调用 `generate_random_value_map(w,h,rng)`。
3. `generate_random_value_map`（`map_generator.cc:255-425`）：先用 16×16 间隔的随机种子（部分与平均值混合）初始化，再迭代“菱形-方形/中点位移”式插值：每轮对 `(x,y)` 与右、下、右下邻居的已知值做 1/2、1/2 或 1/4 加权平均，再加扰动 `ele_fac * rng.rand() - ele_fac * kAverageElevation`（`ele_fac` 初始 0.15，每轮 `*= 0.9`；`step_x/step_y` 每轮减半，下限 2）；值在 blob 网格上环绕（`right_x >= w` 回绕）。随后用 1024 桶直方图对 `[min,max]` 归一化到 `[0, kMaxElevation=0xffffffff]`，再按直方图累积分布 `minVals[value >> 22] * kMaxElevation` 做**直方图均衡**，目的是让高度分布均匀、从而 `waterRatio/landRatio` 可靠（注释明确）。
4. `make_node_elevation(elevation, c)`（`map_generator.cc:201-224`）：`water_h = get_water_shallow_height`, `mount_h = mountain_foot_height`, `summit_h = summit_height`；`elevation < water_fac` → `water_h`；`water_fac <= e < water_fac+land_fac` → `water_h + 1 + ((e-water_fac)/land_fac)*(mount_h-water_h)`；否则 `mount_h + ((e-water_fac-land_fac)/(1-water_fac-land_fac))*(summit_h-mount_h)`。`islandMode` 时距边界 `<= kIslandBorder=10` 的节点高度乘 `border_dist/10` 并被水浅高度夹底（形成环海岛屿）。
5. 设高度后遍历所有 `FCoords`：对每节点的 d、r 两个三角形分别调用 `figure_out_terrain(...)`（`map_generator.cc:430-590`），传入三角形三顶点坐标与高度：用 `rand2/rand3/rand4`（三顶点均值/3 之和）判断荒地（`wastelandRatio` 阈值）与陆地子区域（按权重比较 `rand2/rand3/randomX` 选 0/1/2），再按三顶点高度“全 ≤ 或全 ≥”对应阈值判定 ocean / shelf / shallow / coast / upper / mountainfoot / mountain / snow，最后在命中的 area 对应的 `TerrainType` 地形列表里用 `rng.rand() % num_terrains` 随机取一个地形。
6. `generate_resources(random1..4, fc)`（`map_generator.cc:112-189`）：取 `fc` 的 d 三角形地形，看它的 `get_num_valid_resources()`（1–4）；在对应数量的噪声值中取最大者对应 `valid_resource_index`；`max_amount = resource_descr.max_amount()`；`res_val = random_value / (kMaxElevation / max_amount)`，再乘 `(resource_amount + 1)` 后除以 3（`raLow→1/3, raMedium→2/3, raHigh→1` 的卡方缩放近似）；若 `map_.is_resource_valid(descriptions, fc, res_idx)` 则 `initialize_resources(fc, res_idx, res_val)`。
7. `generate_bobs`（`map_generator.cc:52-110`）：在 `land_resources` 中按 `(noise/sum_weight)*weight` 找最大项得到 `landResource` 与 `max_val`；取该地形对应的 `bobCategory`；`immovDens/movDens` 分别乘 `max_val/100`（且若结果 ≥ `kMaxElevationHalf=0x80000000` 则直接取 `kMaxElevation`，否则乘 2）；两次 `rng.rand()` 比较决定是否生成 immovable 与 critter，并从 `bobCategory` 列表中随机选一个。
8. 最后 `map_.recalc_whole_map(egbase_)`；按人数把玩家起点分配到近似蛇形理想位置，然后在 `playerstart` 半径 20 内用 `FindNodeSize::sizeBig` 找最近可建大建筑点作为真实起点（`map_generator.cc:707-845`）；`set_waterway_max_length(RNG::static_rand(4) * (3 + RNG::static_rand(4)))`（同函数 750 行附近，范围 0/3/6/9/12/15/18/21）。

**环境/生态模拟的边界。** 源码中不存在气候/流体/热量/气压等连续场模拟：`Field` 只有高度、两个三角形地形、资源类型与储量、caps、brightness、所有权；`TerrainDescription` 的 `temperature/humidity/fertility` 是静态亲和参数，用于造物（树等）分布/生长判定（`data/world/terrains/**/init.lua` 的 RST 注释：“How well which type of tree will grow on a map node”），`enhancement` 表示某些建筑（如 Amazon gardening center）可把地形改成另一种（同上注释）。资源可被矿场等消耗（`Field::res_amount` 由 `Map::set_resources/consume_resources` 维护，加载/保存见 `binary/resource` packet），这是少数“环境随时间变化”的机制。[归纳] 与 WorldBox 式连续环境物理相比，Widelands 的环境层是“静态地形+资源层+派生能力缓存”；可迁移的是数据化地形属性、两遍派生能力算法和确定性生成器，而不是模拟生物群系/天气。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：OOP 继承 + 序列号句柄 + 节点链表

- Widelands 没有 ECS、没有组件数组；实体是 `MapObject` 派生类树，靠 `Serial`（uint32）识别，运行期对象由 `EditorGameBase::objects()` 的 `MapObjectManager` 池管理，跨对象引用使用 `OPtr<T>`（对象序列号 + 查表，可感知对象销毁）或裸指针（对象生命周期受架构约束处）。
- 顶层：`MapObject`（`serial_`, `owner_`, 调度 `CmdAct`/`schedule_destroy`，`act()` 虚函数，`save/load` 重载，`init/cleanup` 生命周期）→ 两大分支：
  - `BaseImmovable`：占据节点、不可自行移动，挂在 `Field::immovable` 上（每个节点至多一个）。代表：`Flag`（`src/economy/flag.h:67` 同时继承 `PlayerImmovable` 与 `RoutingNode`）、`RoadBase/Road/Waterway`、`Building`（`ProductionSite`、`Warehouse`、`MilitarySite`、`TrainingSite`、`ConstructionSite`、`DismantleSite`、`Market`）。`BaseImmovable` 定义 `get_size()`（NONE/SMALL/MEDIUM/BIG）、`get_passable()`、`get_positions()` 等供地形能力判定使用。
  - `Bob`：可在节点间移动/行动的对象，挂在 `Field::bobs` 单链表上（`Bob::linknext_`、`linkpprev_`，`src/logic/map_objects/bob.h:363-365`）。`BobDescr::create()` 负责构造。代表：`Worker`、`Soldier`、`Carrier`、`Ferry`、`Critter`、`Ship`、`Battle`（`Battle` 继承 `MapObject` 而非 Bob，但同样通过 `act` 推进），以及 `ShipFleet`/`FerryFleet` 等管理对象。
- `MapObjectType` 枚举（`src/logic/map_objects/map_object_type.h`）用于序列化时区分对象种类、Lua 绑定、`find_immovables` 过滤条件（如 `FindImmovableType(MapObjectType::FLAG)`）。销毁走 `schedule_destroy()` → `CmdDestroyMapObject` → `cleanup()` → 从 field 链表/objects 表移除，并触发 `removed` 信号（消息系统用它把关联消息置失效，`src/game_io/game_loader.cc` 读档后重建连接）。

### 4.2 任务栈状态机：`Bob::Task` / `Bob::State`（精读 `src/logic/map_objects/bob.h:77-211`）

`Bob` 的类注释把机制说得很清楚：每个 Bob 有一个任务调用栈，栈顶任务正在执行；`Task` 是“函数”（`update`、`signal_immediate`、`pop` 三个成员函数指针 + `unique` 标志），`State` 是“栈帧”。`push_task()` 压栈并默认 10 ms 后唤醒；`pop_task()` 只能从任务自己的 `update()` 里调用（因为 `pop_task()` 断言 `in_act_`），弹出时调 `Task::pop` 做簿记并调度父任务 10 ms 后继续。`update()` 有四种触发来源：`schedule_act` 超时、`push_task` 刚压入、子任务 `pop_task` 返回、`send_signal`。每次 `update()` 必须以四选一收尾：`schedule_act()`（约下一步）、`skip_act()`（等信号）、`pop_task()`（结束本任务）、`send_signal()`（发信号后重入），否则 `do_act()` 抛异常（`bob.cc:184-217`）。

信号语义（`bob.h:130-140`；实现 `bob.cc:332-343`）：`send_signal(game, sig)` 先对所有栈帧调用其 `signal_immediate`（只许做簿记，例如清空悬空指针），把 `signal_` 覆盖为最新信号并 `schedule_act(10ms)`；顶层 `update()` 负责用 `get_signal()` 读并决定“自己处理（`signal_handled()`）还是弹栈让父任务处理”。信号是字符串而非枚举，常用值：`"fail"`, `"road"`, `"ware"`, `"transfer"`, `"wakeup"`, `"blocked"`, `"cancel"`, `"location"`。`reset_tasks()` 清空栈、清信号并 `++actid_` 后重新调度，使 `init_auto_task()` 重新选择默认任务（`bob.cc:351-360`）。`Bob::State` 字段（`bob.h:195-211`）：`const Task* task`、`ivar1/2/3`、`ObjectPointer objvar1`、`std::string svar1`、`Coords coords`、`DirAnimations diranims`、`Path* path`、`Route* route`、`const MapObjectProgram* program`；`Worker::State` 再追加 `ivar4..7`、`iparam1..7`、`sparam1/2`、`sparamv`（`src/logic/map_objects/tribes/worker.h:50-68` 的 `Worker::Action` 是 worker 程序动作而非任务）。每次 `push_task` 时 `stack_.reserve(cap+1)` 预分配一个槽位，保证 `update()` 里持有的 `State&` 引用在压栈后不失效（`bob.cc:190-194`）。
把 `State` 做成可序列化的 POD-ish 结构（`Bob::Loader` 用 `LoadState{objvar1, route}` 列表 + `get_task(name)`/`get_program(name)` 反查，`bob.h:395-416`）意味着**正在行走/搬运/战斗/执行的每个栈帧都能存档恢复**；这是 Widelands 能“随时保存复杂 AI 中间状态”的关键设计。

### 4.3 工人任务与生产程序

`Worker` 继承 `Bob`，新增字段/接口（`src/logic/map_objects/tribes/worker.h:74-210`）：`location_`（所在 `PlayerImmovable`，OPtr）、`carried_ware_`（OPtr<WareInstance>）、`ware_economy_/worker_economy_`、`transfer_`（Transfer*）、`current_exp_`（经验值）、`ship_serial_` 等；任务集合以静态 `Task` 常量声明：`taskTransfer, taskShipping, taskBuildingwork, taskReturn, taskProgram, taskGowarehouse, taskDropoff, taskReleaserecruit, taskFetchfromflag, taskWaitforcapacity, taskLeavebuilding, taskFugitive, taskGeologist, taskScout, taskCarryTradeItem`（`worker.h:183-201`），实现分散在 `src/logic/map_objects/tribes/worker_tasks/*.cc`。典型实现：
- `taskDropoff`（`worker_tasks/dropoff.cc:25-107`）：`start_task_dropoff()` 设 `carried_ware_` 并 `push_task(taskDropoff)`；`dropoff_update()` 若在建筑内先 `start_task_waitforcapacity(game, building->base_flag())`（旗满则挂到旗的 `capacity_wait_` 队列），否则 `start_task_leavebuilding(game, false)` 走出建筑；在旗上若 `flag->has_capacity()` 则 `flag->add_ware(game, *fetch_carried_ware(game))` 并 50 ms 后继续，否则往西北走回建筑；空手回到仓库则 `schedule_incorporate(game)`。
- `taskTransfer`（`worker_tasks/transfer.cc:32-231`）：`start_task_transfer()` 若栈里已有 `taskGowarehouse` 或 `taskTransfer`（读档/仓库中接收搬运的情况）则不发新任务、只设 `transfer_` 并 `send_signal("transfer")`，否则 `push_task(taskTransfer)`；`transfer_update()` 处理信号、校正 `location`（建筑/旗/路不一致时转移或 `set_location(nullptr)`）、调 `transfer_->get_next_step(location, success)`。`nextstep == nullptr` 表示完成/失败：`success` 时 `pop_task()` 并 `t->has_finished()`，否则 `send_signal("fail")`、`pop_task()`、`t->has_failed()`。否则按所在位置分派：建筑→`leavebuilding`；旗→建筑则走 `WALK_NW` 进楼，旗→旗则取 `flag->get_road(*nextflag)->get_path()`（必要时 `path.reverse()`）`start_task_movepath` 并把 `location` 设为该 `Road`；旗→路直接 `set_location(road)` 等 10 ms；路→旗用 `start_task_movepath(path, index)` 走到端点并把 `location` 设为旗。`transfer_pop()` 若还有 `transfer_` 则 `has_failed()`。
- 携带货物的 WareInstance 本身是纯被动对象：`WareInstance` 只记录 `location`、`transfer`、`next_moving_step` 等；被工人/搬运工携带时 `carried_ware_` 指向它，落地时 `flag->add_ware()` / `building->receive_ware()`。

**生产建筑是通用“Lua DSL 程序”解释器。** `ProductionSite` 的字段（`src/logic/map_objects/tribes/productionsite.h`）：`working_positions_`（每槽 `{worker OPtr, worker_request*}`）、`input_queues_`（`std::vector<InputQueue*>`，ware 用 `WaresQueue`、worker 用 `WorkersQueue`）、`stack_`（`std::vector<State>`，`State{program, ip, phase, objvar, flags}`）、`main_worker_`（主工人槽索引）、`program_timer_`/`program_time_`、`produced_wares_`/`recruited_workers_`（`BillOfMaterials` 待搬出）、`failed_skipped_programs_`（`map<name, Time>` 用于 10 s 退避）、`fetchfromflag_`、`is_stopped_`、`infinite_production_`、`last_program_end_time`、统计字段。核心循环：
- `act()`（`productionsite.cc:851-881`）：先 `Building::act()`；若 `program_timer_ && gametime >= program_time_`，清标志；若 `!can_start_working()`（任一槽有 `worker_request` 即缺工人）则播 unoccupied 动画并把栈内程序全部 `program_end(kFailed)`；否则若栈空则让主工人 `update_task_buildingwork(game)`，否则若 `ip >= program->size()` 调 `program_end(kCompleted)`，否则确保 idle 动画并 `program_act(game)`。
- `program_act()`（`productionsite.cc:906-923`）：若 `is_stopped_` 且是第 0 步且非 `kStateFlagIgnoreStopped`，则 `program_end(kFailed)` 并安排 20 s 后再试（停止只在程序起点生效，避免消费了原料却不产出）；否则执行 `(*state.program)[state.ip].execute(game, *this)`。
- `program_start(program_name, force, extra_data)`（`productionsite.cc:1106-1135`）：压 `State{program=descr().get_program(name), ip=0, phase=kNone, objvar=extra_data}`；`force` 加 `kStateFlagIgnoreStopped`；查 `failed_skipped_programs_[program_name]`，若 `gametime + 10ms < last_fail + 10s` 则把 `tdelta` 拉长到 `earliest_allowed_start_time - gametime`，再 `schedule_act(tdelta)`（即失败/跳过程序至少冷却 10 s）。
- `program_end(result)`（`productionsite.cc:1145-1185`）：弹栈，把结果写入新栈顶 `phase`；按结果：Failed/Skipped 记 `failed_skipped_programs_[name] = now`、`update_actual_statistics(dur, false)`；Completed 清除失败记录并 `train_workers(game)`（每个在岗工人 `gain_experience`）、`update_actual_statistics(dur, true)`；`format_statistics_string()` 刷新 UI 文本；最后 `program_timer_=true; program_time_=schedule_act(post_timer_)`。
- 工人联动：`get_building_work(game, worker, success)`（`productionsite.cc:989-1092`）是主工人在建筑内被唤醒时的总入口：先处理失败回调；然后按优先级：① 手上有货→`start_task_dropoff`；② `fetchfromflag_ != 0`→`start_task_fetchfromflag`；③ `produced_wares_` 非空→创建 `WareInstance`、`ware.init(game)`、`start_task_dropoff`、`owner.ware_produced(index)`、计数减一（这是 `produce=` 真正“造出”货物的时刻，`ActProduce::execute` 只登记清单并唤醒主工人，`production_program.cc:1389-1410`）；④ `recruited_workers_` 非空→创建新工人并 `start_task_leavebuilding` + `start_task_releaserecruit`；⑤ 输入队列超 `max_fill`→把多余货物 `dropoff` 到旗上；⑥ 缺工人→`start_task_idle(..., 3000)`；⑦ 否则若栈空 `find_and_start_next_program(game)`，有程序则转给当前动作的 `get_building_work()`。
- `ActReturn::execute()`（`production_program.cc:746-800`）：`is_when_` 时要求所有条件为真，`unless` 时要求所有条件为假才继续执行下一步（`program_step`）；否则把条件描述写入 `production_result` 并 `program_end(result_)`。条件类型含 `EconomyNeedsWare/Worker`（`ps.infinite_production() || ps.get_economy(wwWARE)->needs_ware_or_worker(ware_type, &ps.base_flag())`，`production_program.cc:447-450`）、`SiteHas`（检查输入队列/仓库库存）、`WorkersNeedExperience`、`Not`。`data/tribes/buildings/productionsites/barbarians/brewery/init.lua` 的 `"return=skipped unless economy needs beer_strong"` 即走这条。
- `ActConsume::execute()`（`production_program.cc:1231-1370`）：把 `consumed_wares_workers_` 复制为 `Groups l_groups`（每组是 `set<(DescriptionIndex, WareWorker)> + count`）；遍历每个 `InputQueue`，若其 `index+type` 属于某组且库存够则扣减并删组、不够则部分扣减并更新剩余；遍历完若 `l_groups` 非空则拼“Did not start … because … are missing”消息写入 `production_result` 并 `program_end(kFailed)`；否则对各队列 `set_filled(filled - q)`，ware 还调用 `owner.ware_consumed(index, q)`，最后 `program_step(game)`。
- `ActCallWorker::execute()`（`production_program.cc:1079-1081`）只是 `main_worker->update_task_buildingwork(game)`；实际是让主工人进入 `ProductionSite::get_building_work()`，查当前动作是否重写了 `Action::get_building_work`（例如 `ActConstruct`/`ActCallWorker` 对应 `callworker=<worker_program_name>` 的逻辑），从而执行工人程序（如 `harvest`、`work`）；`ActSleep/ActAnimate` 设置 `program_timer_ = true; program_time_ = schedule_act(duration)`（`production_program.cc:1139-1180`）。
- 数据示例（`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua:5-67`）：`size = "small"`、`buildcost={log=3}`、`return_on_dismantle={log=2}`、`working_positions={barbarians_lumberjack=1}`、`aihints={basic_amount=1}`、`programs.main.actions = { "callworker=harvest", "sleep=duration:20s" }`、`out_of_resource_notification{title,heading,message,productivity_threshold=60}`。`programs` 的每个动作字符串在 `ProductionProgram` 构造时被解析为 C++ `Action` 子类对象并校验（构造器检查 `parse_bill_of_materials` 等）。
- 建造：`ConstructionSite::get_building_work()`（`constructionsite.cc:602-700`）中 builder 每步 `kConstructionsiteStepTime=30000 ms`（`constructionsite.h:139`）：若 `work_steps_==0`（无 buildcost）立即 `schedule_destroy` 完成；若 `working_` 且未到 `workstep_completiontime_` 则 `start_task_idle(work_anim, 剩余时间)`；到点 `++work_completed_`，完成则 `schedule_destroy`；否则处理 `fetchfromflag_` → `start_task_fetchfromflag`；把 `dropout_wares_`/超出 `max_fill` 的物资 `start_task_dropoff`；从 `consume_wares_` 里有货的队列扣 1（`owner.ware_consumed`）并置 `working_=true; workstep_completiontime_=now+30s`，`start_task_idle("work", 30s)`；都没有则 idle 2 s。`wares_queue_callback` 在到货且未在工作时唤醒 builder。

### 4.4 军事与战斗

- `Soldier`：`SoldierDescr` 定义四维战斗属性及 `max_level/base/maximum/increase`（`src/logic/map_objects/tribes/soldier.h:80-205`）；`Soldier` 实例保存 `health_level_/attack_level_/defense_level_/evade_level_`、`current_health_`、`retreat_health_` 及战斗动画状态；`set_health_level()` 等按比例缩放当前血量并 `owner->remove_soldier/add_soldier` 更新玩家统计（`soldier.cc:372-390`）。战斗动画/命中由 `SoldierLevelRange{min/max_health/attack/defense/evade}` 选择（`soldier.h:35-66`）。
- `Battle`：创建时断言双方不同主并写同步流 `kBattle + 两 serial`（`battle.cc:45-65`）；`Battle::calculate_round()`（`battle.cc:295-320`）：
```
first_strikes_ = !first_strikes_
hit = game.logic_rand() % 100
if hit >= defender->get_evade():
    last_attack_hits_ = true
    attack = attacker->get_min_attack() + game.logic_rand() % (1 + max_attack - min_attack)
    damage_ = attack - (attack * defender->get_defense()) / 100
else: last_attack_hits_ = false
```
所有随机都走 `game.logic_rand()`，因此战斗在回放/联机中逐位可复现。`damage_` 在回合动画结束时统一应用（`Battle::get_pending_damage`/`readyflags_`），以便“先播动画再扣血”。
- `MilitarySite`：`SoldierControl` 接口抽象出 `present_soldiers/stationed_soldiers/associated_soldiers`、`min/max/soldier_capacity`、`set_soldier_capacity`、`drop_soldier`、`incorporate_soldier`（`src/logic/map_objects/tribes/soldiercontrol.h:44-119`），由 `MilitarySite`、`Warehouse`、`TrainingSite` 各自实现；`MilitarySite::act()` 在容量不足时更新 `worker_request` 向经济请求士兵（`update_soldier_request`），`send_attacker(soldier, target)` 派兵。`CmdAttack` 是 PlayerCommand：序列化含目标旗 serial、士兵 serial 列表、`allow_conquer`（`src/commands/cmd_attack.cc:30-100`）；执行时校验目标建筑可见且敌对后调用 `player->attack(*flag, sender(), result, allow_conquer_)`。玩家通过 `CmdSetSoldierCapacity/CmdSetSoldierPreference/CmdDropSoldier` 调整驻军。
- 领土：每个 `Player::Field` 有 `MilitaryInfluence military_influence{0}`（`src/logic/player.h:222-233` 注释），建筑内第一个士兵进入时向 `conquer` 半径内节点加影响值，最后一个离开时减；节点归属由影响值与规则决定（`Player::update_ownership`/`Field::owner`）。[推断] 该机制相当于“离散势能场重算边界”，比逐个士兵做态势判定便宜得多。

### 4.5 部落 AI：`DefaultAI`

- 接口：`ComputerPlayer` 只有一个 `virtual void think() = 0` 与 `game()/player_number()`（`src/ai/computer_player.h:48-104`）；实现通过 `Implementation{name, descname, icon_filename, type, instantiate()}` 暴露，`DefaultAI` 注册 `normal/weak/very_weak` 三个实现（`src/ai/defaultai.h:86-125`；`AiType{kVeryWeak,kWeak,kNormal}` 在 `src/ai/ai_hints.h:30`）。`SinglePlayerGameController::think()` 每逻辑帧对每个非本地玩家调用 `think()`（`single_player_game_controller.cc:65-78`）。
- 节流：`DefaultAI::think()`（`defaultai.cc:232-580`）开头 `if (next_ai_think_ > gametime) return;`，每 500 ms 才真正思考一次；`tribe_ == nullptr` 时 `late_initialization()`；随后按 `delay_time = gametime - taskPool.front()->due_time` 决定本轮到期的 `SchedulerTask` 数：`delay_time < 0` 返回；`jobs_to_run_count` 初始 1，`delay_time > 2000` 时 `sqrt(delay_time / 400)`，封顶 `kMaxJobs = 4`（`defaultai.h:158`；`defaultai.cc:286-315`）。`auto_speed` 时根据 `delay_time` 调 `ctrl->set_desired_speed`（262-275）。`sort_task_pool()` 按优先级/id 排 `taskPool`，取前若干个 `due_time <= gametime` 的 `SchedulerTask*` 进 `current_task_queue` 并按 id 排序执行（318-352）。
- 任务池（`SchedulerTaskId` 见 `ai_help_structs.h:90`；周期常量见 `defaultai.h:158-196`）：
  - `kBbuildableFieldsCheck`：`update_all_buildable_fields(gametime)`，周期 ≥ `kMinBFCheckInterval = 5 s`；对每个已拥有/可见节点算/缓存 `BuildableField`（`update_buildable_field`，1566-2263）——综合周围资源数量、地形、已有建筑影响 `consider_productionsite_influence`、敌友军事建筑 `consider_enemy_sites/consider_ally_sites`、土地大小等打分。
  - `kMineableFieldsCheck`：`update_all_mineable_fields`（1455），周期 19 s。
  - `kRoadCheck`：先 `check_economies()`（必须一致，否则 return）；每 1 s 检查 `roads.size()/30 + 1` 条路，调 `improve_roads()`（3890）==`create_shortcut_road()`（4190）/`dispensable_road_test()`（4029）/`dismantle_dead_ends()`（3868）；有显著变化则提前结束本轮抽查。
  - `kUnbuildableFCheck`：4 s，更新不可建地缓存。
  - `kCheckEconomies`：8 s，`check_economies()` 同步 AI 自己维护的 `EconomyObserver` 与经济对象。
  - `kProductionsitesStats`：10 s，`update_productionsite_stats()`。
  - `kConstructBuilding`：前 15 s 每 2 s、之后每 6 s，`construct_building(gametime)`（2424）为候选建筑打分选址下单。
  - `kCheckProductionsites`：15 s，每轮最多检查 5 个生产建筑（`check_productionsites`，4597，包括停/开、输入上限、拆建低效建筑等）。
  - `kCheckMines`：15 s，每轮最多 5 个矿（`check_mines_`，5163）；`kCheckMilitarysites`：4 或 15 s（`check_militarysites`，defaultai_warfare.cc）；`kCheckTrainingsites`：15 s；`kCountMilitaryVacant`：25 s；`kCheckEnemySites`：19 s（扫描视野内敌军事建筑/仓库，维护 `enemy_sites`）。
  - `kWareReview`：15 min，`review_wares_targets()` 根据库存/产能调整经济目标库存；`kPrintStats`：10 min（调试）；`kUpdateStats`：15 s（`update_player_stat`，7259，维护 `player_statistics`：土地、战力、敌人等）。
  - `kManagementUpdate`：10 min，仅训练用（the comment: “used for training the AI, so it should be usually disabled”，518-538）；`kDiplomacy`/`kTrading`：90 s + 随机 0–30 s（`diplomacy_actions` 3630、`trading_actions` 3416）。
  - 航海任务：`kCheckShips`（5 s）、`KMarineDecisions`（20 s），实现在 `defaultai_seafaring.cc`。
- 建筑必要性判定：`check_building_necessity(bo, purpose, gametime)`（5445）与 `check_warehouse_necessity`（5351）基于 `BuildingObserver`（`ai_help_structs.h:471`）的统计：已有数量、在建数量、生产建筑是否缺料/缺工人、库存水平、目标数量、`BuildingHints`（`basic_amount`、`prohibited_till`、`forced_after`、`needs_water`、`is_space_consumer`、`is_expansion_type`、`is_fighting_type`、`is_mountain_conqueror`、`requires_supporters`、`is_shipyard`、`supports_seafaring`、`get_ai_limit(AiType)`、`trainingsites_max_percent`，`src/ai/ai_hints.h:35-104`）——这些提示直接来自建筑 `init.lua` 的 `aihints` 表（如 `barbarians_lumberjacks_hut` 的 `basic_amount = 1`）。`check_supply`、`calculate_stocklevel`（6473）、`pre_calculating_needness_of_buildings`（8283）等配合。
- 军事 AI：`defaultai_warfare.cc` 的 `check_militarysites/check_trainingsites/check_enemy_sites` 与 `attack_decisions` 等以 `player_statistics` 与 `ManagementData` 的 `magic_numbers` 作为阈值系数（如 `uint32_t treshold_ratio = 90 + management_data.get_military_number_at(5) / 5;`，普通 AI 再 −15、极弱 AI +20，`defaultai_warfare.cc:30-45`）；每轮扫描军事建筑周围视野找敌军事建筑/仓库并更新 `enemy_sites`，按分数选攻击目标（同文件 50-140）。
- 进化/神经参数遗留：`Player::AiPersistentState`（`src/logic/player.h:170-205`）保存 `magic_numbers[200]`、`neuron_weights[80]`、`neuron_functs[80]`、`f_neurons[60]` 与远征常量；`ManagementData::review()`（`ai_help_structs.cc:540-600`）按土地/增长/战力/攻击次数/生产建筑数/船数/矿种等算适应度 `score`；`ai_help_structs.cc:600-800` 含 crossover/mutate 逻辑与 `neuron_curves` 激活函数；`AiDnaHandler::fetch_dna/dump_output` 读写 `ai/ai_input_N.wai` 与 `<timestamp>_ai_player_N.wai`（`src/logic/ai_dna_handler.cc:25-127`）。`AiType` 通过 `get_ai_limit` 等影响建筑上限，但“神经”部分并非现代神经网络，而是离线遗传调参的阈值向量[推断]。

## 5. 宏观系统

### 5.1 经济系统：`Economy`、`Flag`、`Road`、`Request`、`Supply`、`Transfer`

（实体定义与字段表见 §6；此处讲规则与算法，数据流与公式见附录 C。）

**经济是什么。** `Economy` 是“同一道路/水路网络中所有旗与建筑”的物流域；每个拥有经济的对象同时持有 ware 经济与 worker 经济两个指针（`PlayerImmovable` 内 `economy_[2]`；`Flag::set_economy(Economy*, WareWorker)`）。`Economy` 头注释解释这样设计的原因（`economy.h:84-87`）：“仅由渡船连接的两段路网在货物视角是同一经济，在工人视角是两段经济——每个对象两个经济是改动代码最少、重复最少的方案”。`Economy` 生命周期：**合并** 在 `Economy::check_merge(f1, f2, type)`（`economy.cc:127-139`）：若两旗经济不同，把 `nrflags` 小者并入大者（`std::swap(e1,e2)` 后 `e1->merge(*e2)`）；`merge()` 按 `last_modified` 较新合并每类 `TargetQuantity`、发布 `NoteEconomy{kMerged}`、循环把 `e.flags_` 逐旗 `do_remove_flag` 后 `add_flag`、合并 `split_checks_`、`owner_.remove_economy(e.serial())`（`economy.cc:663-691`）。**分裂** 是延迟的：`check_split(f1, f2, type)` 只把 `(OPtr<Flag>&f1, OPtr<Flag>&f2)` 追加到 `split_checks_` 并 `rebalance_supply()`（即启动 200 ms 定时器）（`economy.cc:142-154`）。`balance()` 每轮先 `check_splits()`（156-220）：弹出一对，若两端仍在则从 `f1` 起跑 `RouteAStar<AStarEstimator>(*router_, type_, AStarEstimator(*map, *f2))`，步进直到到达 `f2`（仍连通，不处理）或堆空（把 `reachable` 集合调 `split(reachable)`）；若一端已不存在，则从另一旗跑 `RouteAStar<AStarZeroEstimator>`（Dijkstra）收集可达旗，与 `flags_.size()` 比较，不足则 `split(reachable)`。`split()` 新建经济、复制 `target_quantities_`、逐旗迁移并 `recalc_districts()`，再对双方 `start_request_timer()`（693-721）。注释提醒“同一经济内两旗不总是由路连通”，因此所有依赖连通性的代码都要有 fallback。

**目标库存与 `needs_ware_or_worker`。** `TargetQuantity{Quantity permanent; Time last_modified;}`（`economy.h:107-110`），每经济每 ware/worker 一项，初值来自 `tribe.get_ware_descr(i)->default_target_quantity(tribe.name())` 或工人 `default_target_quantity()`（`economy.cc:54-83`）。`set_target_quantity(WareWorker economy_type, DescriptionIndex, Quantity, Time)` 由 `CmdSetTargetQuantity`/`CmdResetTargetQuantity`（继承 `CmdChangeTargetQuantity`，`command.h:145-171`）调用，并记录修改时间用于合并时取胜者。`needs_ware_or_worker(index, flag)`（`economy.cc:513-591`）：
- 若 `target_global > 0 && !warehouses_.empty()`：`is_soldier = type_==wwWORKER && index == tribe.soldier()`；`target_district = ceil(target_global / nr_districts_)`（当 `flag != nullptr && nr_districts_ > 0`）；遍历每个仓库：`stock = wh->get_wares()/get_workers().stock(index)`，士兵时先扣 `desired_soldier_count`（`if (garrison >= stock) continue; stock -= garrison;` 即驻军占用不计入可用库存）；累加 `quantity_global`；若 `flag` 非空，按仓库旗的 `get_district_center(type_) == flag->get_district_center(type_)` 判断本区，累加 `quantity_district` 并记录本区是否有 `kNormal/kPrefer`、外区是否有 `kPrefer`；一旦 `quantity_district >= target_district && quantity_global >= target_global` 返回 false。循环后：若 `flag` 非空且 `quantity_global >= target_global`：本区既无 Normal 也无 Prefer → false（存不进去就不需要）；外区有 Prefer 而本区无 Prefer → false（会被别区抢走）；否则 true。若 `quantity_global < target_global` 则 true（全局缺）。
- 若 `target_global == 0`：返回是否存在 `type_ == type_ && index 相同 && is_open()` 的 request，且士兵请求还需 `requirements.check(soldier_prototype)`（防止为“只要英雄”的请求训练新兵）。
`find_closest_occupied_productionsite(flag, building_index, check_inputqueues)`（`economy.cc:629-660`）遍历 `owner.get_building_statistics(di)` 用 `map.calc_distance` 找最近且 `can_start_working()`（可选要求至少一个输入队列有货）的生产建筑——供旗任务（如侦察、借工人）使用。

**仓储策略。** `StockPolicy{kNormal=0, kPrefer=1, kDontStock=2, kRemove=3}`（`warehouse.h:100-128`）：“只要存在某仓库对某货物是 kPrefer，所有无主的可用散货都会优先送往设了 kPrefer 的仓库”；`kDontStock` 不再入仓；`kRemove` 还会把已有库存逐渐运出（`Warehouse::check_remove_stock`，`warehouse.cc:1614+`，`WarehouseSettings::ware_preferences/worker_preferences` 存档于 `building_settings.h:107-122`）。新建/合并经济时 `recalc_districts()`（`economy.cc:1252-1283`）把所有仓库旗设为多源起点跑一次 `RouteAStar<AStarZeroEstimator>`：`wh->base_flag().set_district_center(type(), wh)` 并 `astar.push`，然后不断 `step()`，每步把当前旗的区中心设为“路径起点旗的区中心”；`nr_districts_ = warehouses_.size()`（无仓库则全设 nullptr、`nr_districts_=0`）。

**经济平衡一轮 `Economy::balance(timerid)` 的五个阶段**（`economy.cc:1370-1390`）：
1. `check_splits()` —— 处理延迟分裂（见上）。
2. `recalc_districts()` —— 重算区中心（注意其注释“Do not call this function when pending road network splits and merges may exist!”，因此必须在 `check_splits()` 之后、且合并已即时发生）。
3. `create_requested_workers(game)` —— 对每个工人类型（`is_worker_type_allowed` 且 `is_buildable`）调 `create_requested_worker(game, index)`（`economy.cc:991-1133`）：统计该类型所有 `is_open()` 且 `supplies_.have_supplies()` 为假的请求的 `open_count` 总和 `total_demand`（士兵需 `requirements.check(soldier_prototype())`，否则“请求英雄却造新兵”）；遍历本经济的仓库：`total_planned += wh->get_planned_workers(game, index)`，并 `while (wh->can_create_worker(game, index))` 直接 `wh->create_worker(game, index)` 并扣相应请求的 open 数，直到 `total_demand==0` 返回；同时按 `wh->get_economy(wwWARE)` 的视角统计该 ware 经济中可用 ware（`available_wares[eco][di] += eco->get_wares_or_workers().stock(di)`）。若当前材料不够，则计算每个 ware 经济可支撑的工人数 `min_workers_createable = min(stock / cost)`（工人成本里有 worker 时取 `max(...)`，并附 TODO：目前假设工人 buildcost 只含 ware 与 carrier，`economy.cc:1094`），再对每个仓库调整 `nr_to_plan`：`total_planned > total_demand` 时取消多余计划，`<` 时按可造数量新增计划；若某目标库存为 0 且能至少造 1 个则计划 1 个以触发工具生产；最后 `wh->plan_workers(game, index, nr_to_plan)` 并更新 `total_planned`。`Warehouse::can_create_worker` 检查 `w_desc.is_buildable()` 与 buildcost 中每项在 `supply_` 的库存（`warehouse.cc:1338-1374`）；`create_worker` 扣材料、记录 `ware_consumed`、`w_desc.create(game, owner, this, position_)` 生成工人并 `incorporate_worker`（1376-1408）。
4. `balance_requestsupply(game)`（`economy.cc:949-989`）：先 `process_requests(game, &rsps)` 填 `priority_queue<RequestSupplyPair>`，再弹出配对执行 `request->start_transfer(game, *supply)`。细节：`process_requests`（894-947）对每个 open request 先写同步流 `kProcessRequests + type + index + target.serial()`（注释：“我们有时会得到不会触发 desync 告警的 desync request 列表，所以在这里加信息”），再 `find_best_supply(game, req, cost)`；若找到的 supply `!is_active()`（还在仓库/正入库）则算 `idletime = gametime + 15000 + 2*cost - req.get_required_time()`，若 `idletime < -200`（即现在送也来不及，不急着占车）则把 `nexttimer` 设为最小 `-idletime` 并跳过；否则 `priority = req.get_priority(cost)` 入堆（`RequestSupplyPair{TrackPtr<Request>, TrackPtr<Supply>, priority, pairid}`，`Compare` 先比 priority 再比 pairid；`pairid` 注释说明显式 tie-break 防止系统相关顺序导致 desync）。执行阶段：`first_priority_is_0 = 队首 priority == 0`；循环取堆顶，跳过已失效的 request/supply 或“非 0 优先场景下的 0 优先请求”（留到无事可做时），否则 `start_transfer`、`set_last_request_time`；多件需求的 request 成功后设 `nexttimer=200` 重新排定时器。
5. `handle_active_supplies(game)`（`economy.cc:1162-1244`）：对每个 `supplies_` 中 `has_storage()==false`（散落在旗/路上、未指定去向）的 supply，按该 ware/worker 的库存策略选目标仓：`haveprefer`/`havenormal` 扫描 `warehouses_`，对 `kPrefer` 选当前库存最低者 `preferred_wh`；`!havenormal && !haveprefer` 的 ware 跳过；有 `preferred_wh` 用之，否则 `find_closest_warehouse(supply_flag, nullptr, 0, havenormal ? 只接受 kNormal : 任意)`；找不到则告警并 return。第二轮写同步流 `kHandleActiveSupplies + assignments.size()` 以及每个 `(supply 位置 serial, warehouse serial)` 后调用 `supply->send_to_storage(game, wh)`。
6. `check_imports(game)`（`economy.cc:1298-1367`）：对每个已有 transfer 的 request，找到目标区 `target_district = target_flag.get_district_center(type_)`；逐个 transfer（最多 `get_num_transfers()`）取货物当前所在 `immovable` 的 supply 区，若 `steps_left <= kTryOtherSupplyThreshold=12` 或为 `UINT32_MAX`（空路线回绕）则跳过；否则以 `supply_distance/2` 为搜索半径调 `find_best_supply`，若找到且 `saving = old_cost - cost >= kSupplyReplacementMinSaving (10800)` 且 `>= old_cost / 4`，则 `cancel_transfer(i)` + `start_transfer(game, *near_supply)` 并跳出（每个 request 每轮最多换一次）。

**为什么这些阈值重要。** `kTryImportThreshold = 8`（`economy.cc:42`）：本区无供给或最近本区供给直线距离 ≥ 8 节点时才考虑跨区 import；`dist / 2 < dist_min` 是“跨区路可能绕，给一半直线距离的宽容”。`kTryOtherSupplyThreshold=12`、`kSupplyReplacementMinSaving=10800`、`kSupplyReplacementRatio=4`（`economy.cc:1289-1295`）决定“已有跨区调货何时被本地供给替换”。这些数把“本地优先、进口兜底、避免频繁改派”编码成简单整数比较；TODO 承认应改为基于真实路线代价的动态阈值（`economy.cc:1285-1288`）。

**寻路与派单：`Router` / `RouteAStar` / `Flag::get_neighbours`。** `Router`（`src/economy/router.h:36-57`, `router.cc:31-137`）持有 `mpf_cycle{0}` 与 `ResetCycleFn`（在 `Economy` 里 lambda 调用 `reset_all_pathfinding_cycles()`，把所有旗的 `mpf_cycle_*` 清零，`economy.cc:329-340`）。`assign_cycle()` 自增，`uint32_t` 回绕为 0 时调 reset 再 ++（`router.cc:34-42`），因此每条经济最多 2^32 次寻路后复位一次。`find_route(start, end, route, type, cost_cutoff, calc)` 用 `RouteAStar<AStarEstimator>`，`cost_cutoff >= 0` 且当前节点实际代价超过则返回 false；`find_nearest(start_nodes, end, route, type, calc)` 把所有候选起点一次性 `push`，一次多源 A* 找最近。`RouteAStar::push()`/`step()`（`routeastar.h:102-169`）：节点 `mpf_cycle_{ware,worker}` 不等于本轮 `mpf_cycle` 视为未访问，设 `backlink/realcost/estimate` 入队；等于且 `cookie` 仍 active 且新代价不高于旧代价则 `decrease_key`；`step()` 取 `open_.top()` 后弹出，调 `current->get_neighbours(type_, neighbours_)`，对每个邻居若 `cycle == 本轮 && !cookie.is_active()` 则跳过（closed），否则 `realcost = current.realcost + edge.cost` 后 `push()`。`AStarEstimator` 调 `calc_cost_estimate(current.pos, dest)`；`AStarZeroEstimator` 恒 0 即 Dijkstra。警告：“It is currently impossible to have two RouteAStar instances running concurrently”（`routeastar.h:66-67`）——因为寻路状态写在节点自身字段上，同一经济的两次寻路必须串行（实际也都在逻辑线程串行执行）。
`Flag::get_neighbours(type, neighbours)`（`src/economy/flag.cc:282-320`）：遍历 `roads_` 的 6 个槽，跳过空；若为水路且 `type == wwWORKER` 跳过（“Only wares, workers cannot use ferries”）；取另一端旗 `f` 与 `road->get_cost(FlagStart 或 FlagEnd)`；若 `type == wwWARE` 则 `nb_cost += nb_cost * (get_waitcost() + f->get_waitcost()) / 2`（拥堵惩罚，`get_waitcost()` 即 `ware_filled_`）；`neighbours.push_back(RoutingNodeNeighbour(f, nb_cost))`；最后若本旗上建筑是港口，则 `PortDock::add_neighbours(neighbours)` 把航线接进同一张图。可见边缘代价 = 道路行走时间 + 旗拥堵放大，节点状态字段让 A* 无需额外哈希表/邻接表（邻接在运行期由旗的 `roads_` + 建筑/港口生成）。

**需求优先级与传输优先级。** `Request::get_priority(cost)`（`request.cc:282-326`）：若目标建筑对 `(type, index, disambiguator)` 的 `WarePriority` 为 `kVeryHigh`（`UINT32_MAX`）则直接返回 `UINT32_MAX`；`<= kVeryLow`（0）返回 0；若目标是工人请求且该建筑在 `kBlacklistDurationAfterEvict=18 s` 内驱逐过工人，则返回 0（避免被逐出者立刻被重新请回，bug #4809 注释）；否则 `priority = weighting_factor * max(1, cur_time - req_time) * max(1, 30000 - cost)`，其中 `req_time` 对 ConstructionSite 取 `get_required_time()`，对其余取 `last_request_time_`（`cost` 为预估毫秒，超过 30 s 封顶为 1，以不让远距离供给被过度惩罚）。`WarePriority` 常量在 `ware_priority.cc:27-32`：`kVeryLow=0, kLow=1, kNormal=64, kHigh=4096, kVeryHigh=UINT32_MAX`；`get_normalized_transfer_priority()`（`request.cc:329-350`）把优先级压成旗上的 0–16 搬运顺序权重：`VeryHigh → Flag::kMaxTransferPriority(16)`、`VeryLow → 0`，否则 `factor = log2(weighting_factor); return factor + 2 - factor/6;`（注释给出结果表：Low→2、Normal→7、High→12、VeryHigh→16）。`Flag::add_ware` 在货物带 transfer 时按剩余步数（`<3` 加 2、`==3` 加 1）再加这个归一化优先级，写入 `PendingWare::priority`（`flag.cc:443-479`），搬运工据此优先拿高优先级货物（FIFO 到达上限 16 后按原顺序，`flag.h:178-182` 注释）。

**旗容量、搬运与道路钱包。** 旗默认 8 格（`ware_capacity_=8`，`flag.h:227`）；`has_capacity()` 见 `flag.cc:418`；满旗时 `Worker::dropoff_update` 走 `wait_for_capacity` 把工人挂到 `capacity_wait_`（`std::deque<OPtr<Worker>>`），`Flag::remove_ware()`/`wake_up_capacity_queue()` 唤醒（`flag.cc:570,678`）。搬运工任务 `taskRoad`（`carrier_road.cc:30-121`）：`road_update()` 读信号（`"road"`/`"ware"` 处理、`"blocked"` 暂停 250 ms、其他弹栈），若无 `promised_pickup_to_` 则 `find_pending_ware(game)`（`carrier.cc:260`），找到后先 50 ms 再 `start_task_transport(game, promised_pickup_to_)`；无货时 `start_task_movepath(road.get_path(), road.get_idle_index())` 走回路中点 idle（`idle_index_ = path.get_nsteps()/2`，`roadbase.cc:115-124`），然后 `r.charge_wallet(game)` 扣维护费，busy 时安排 `(wallet+2)*500 ms` 后再次检查，否则 `skip_act()` 等信号（不再空转）。`Carrier::pickup_from_flag()`/`drop_ware()`（`carrier.cc:83-160`）负责从旗取货、把货放上旗，并在每次成功搬运时调用 `Road::pay_for_road(game, flag.count_wares_in_queue(otherflag))`（`worker_tasks/carrier_road.cc:62-160` 用到；`road.cc:505-524`）：
```
wallet_ += 2 * (carriers_count() + 1) * (4*queue_length + path_.get_nsteps())
charge_wallet(game):  // 每过 1 秒扣 carriers_count()：wallet_ -= ((now-last)/1000 * carriers_count())
if (!busy_ && wallet_ > 1.5*kRoadAnimalPrice(=900)):   // 升级：请第二搬运工（驴/牛）
    wallet_ -= kRoadAnimalPrice(=600); busy_ = true; 通知两端旗 mark_map; 为第二槽 request_carrier()
wallet_ = min(wallet_, kRoadMaxWallet(=1500))
```
`charge_wallet` 中 `wallet_ < 0` 且 `busy_` 时撤销第二搬运工（向 `taskRoad` 发 `"cancel"` 信号）并把 `busy_=false`（`road.cc:457-493`）。`Road::request_carrier(slot)` 新建一个 `Request(*this, carriers()[slot.carrier_type_id], request_carrier_callback, wwWORKER)`（`road.cc:155-161`），即搬运工是通过普通经济请求雇佣的，回调 `request_carrier_callback` 把工人放进 `carrier_slots_` 并 `start_task_road`（163-190）。

**工人/士兵招募与仓库体积。** `Warehouse` 由 `Building` 派生，其 `supply_` 是 `WarehouseSupply`（把仓库库存包装成 `Supply` 加入经济，实现 `nr_supplies/launch_ware/launch_worker`）。仓库在 `init()` 时为每个 ware/worker 建 `idle_request`（`warehouse.h` 中 `init` 注释），并在 `act()` 中周期性检查 `update_all_planned_workers(game)`、`check_remove_stock(game)`、士兵请求（`update_soldier_request`）。`Warehouse::act()`（`warehouse.cc:815-894`）还处理“仓库无成本工人（如 carriers）定时生成”（`enable_spawn`，`worker_types_without_cost`）与驻军。`SoldierRequest`（`src/economy/soldier_request.h`）专门为军事建筑/仓库招募驻军，可按英雄/新人偏好筛选 `Soldier` 等级。
**工人经验与升级。** 生产程序完成后 `train_workers()` → 每个在岗工人 `gain_experience(game)`（`productionsite.cc:1187-1192`）；`gain_experience()` 增加 `current_exp_`，当达到工人 `needed_experience` 时可能升级为更高阶描述并返回旧 `DescriptionIndex`，通知建筑为旧岗位新发 `Request`（`worker.h` 注释，`worker.cc` 实现）。这是“把工人从新手培养成大师”的机制，也让生产链依赖工人品质。

### 5.2 其他宏观系统

- **航运与渡船。** 港口（`Warehouse` 且 `descr().get_isport()`）在 `Flag::get_neighbours` 里通过 `PortDock::add_neighbours(neighbours)` 把海路并入旗图（`flag.cc:312-318`）。`ShipFleet`（`src/economy/ship_fleet.h:75-145`）是“同一玩家、彼此可通航的港口与船”的集合，文档说明两港同舰队当且仅当船可在其间航行，`ShipFleet` 随 `Ship`/`PortDock` 动态合并/分裂，空时自毁；字段/结构含 `CargoList = map<OPtr<PortDock>, uint32_t>`、`PortPath{cost, shared_ptr<Path>}`、`ShippingSchedule`。`ShippingSchedule`（`src/economy/shipping_schedule.h:33-119`）维护 `std::map<OPtr<Ship>, ShipPlan> plans_`；`ShipPlan = std::list<SchedulingState>`，`SchedulingState = {dock(OPtr<PortDock>), expedition(bool), load_there(CargoList), duration_from_previous_location}`；`update(Game&)` 返回下次调用间隔（`kFleetInterval=4000 ms`，`ship_fleet.h:73`），负责 ship_added/port_added/ship_removed/port_removed、`ship_arrived` 装卸、`get_free_capacity_between` 估算能力并重新规划、`start_expedition`；`ShipFleet::get_path(start,end,path)` 在港口图上寻路（`PortDock` 作为交通节点），`Ship` 本身是 `Bob` 走 `ship_update_transport` 任务。`FerryFleet`（`ferry_fleet.h/.cc` 727 行）管理河道上的渡船与渡口，机制类似但作用于 `Waterway`（只在同一水系的岸边渡口间）。
- **贸易与市场（1.3 新特性）。** `data/tribes/buildings/markets/<tribe>/<market>/init.lua` 定义 `new_market_type`；`TradeInstance`（`trade_agreement.h:38-64`）记录 `state ∈ {kProposed, kRunning}`、`sending_player/receiving_player`、`initiator/receiver(OPtr<Market>)`、`items_to_send/items_to_receive(BillOfMaterials)`、`num_batches`（`kMaxBatches=100`、`kMaxWaresPerBatch=100`、`kInfiniteTrade=-1`）；`TradeAction{kCancel,kAccept,kReject,kRetract,kPause,kResume,kMove,kExtend}`（`trade_agreement.h:75-84`）与 `NoteTradeChanged` 通知 UI 与 AI。命令：`CmdProposeTrade/CmdAcceptTrade/CmdExtendTrade` 等（`src/commands/`），通过 `CmdSetWarePriority`、`CmdCallEconomyBalance` 与常规 `Request/Transfer` 实现“市场按批次把货物从一方送另一方”。AI 在 `trading_actions()`（`defaultai.cc:3416`）中周期性评估 `evaluate_trade(offer, economy, batches)`（3535）与 `trade_preciousness()`（3572）——用目标库存、`preciousness` 与批次成本决定接受/拒绝/还价。
- **外交与胜利条件。** 外交关系存在 `Player`（敌/友/联盟状态）与 `CmdDiplomacy`（PlayerCommand）；AI `diplomacy_actions()` 每 90 s + 随机评估；`diplomacy_actions` 的具体规则在 `defaultai.cc:3630+`。胜负/目标由 Lua 脚本 `data/scripting/win_conditions/*.lua` 实现（`game_settings.h:128` 从 `scripting/win_conditions/init.lua` 拉取列表），场景脚本可调用 `game:player_defeated` 等；`GameSettings::win_condition_duration` 默认 `kDefaultWinConditionDuration = 4*60`（`src/logic/widelands.h:32`）。测试夹具 `test/templates/test_*.lua`（如 `test_headquarters-defeat_all.lua` 用 `check_win_condition`、`assert_equal`）直接验证胜利条件。
- **视野与战争迷雾。** 每个玩家拥有一份与地图同尺寸的 `Player::Field` 数组（`std::unique_ptr<Field[]> fields_`，`src/logic/player.h:678`）：包含 `military_influence`、`Vision vision`（`value_:14` + `override_:2` 位域，`vision.h:169-174`）、`terrains`（`std::atomic<Field::Terrains>`）、`r_e/r_se/r_sw` 道路、`owned_by`、`is_border`、建筑/物体描述缓存等（`player.h:210-360`）。`Vision` 的值语义（`vision.h:38-46`）：0 从未见、1 曾见、2 仅队友可见、`2+n` 当前有 n 个观察者可见；`increment_seers()/decrement_seers()` 维护计数，`is_visible() = value_ > 1`，`is_seen_by_us() = seers() > 0 || is_revealed()`；`set_revealed(true)/set_hidden(true)` 设 override（`kReveal/kHide` 供脚本/场景使用）。只有“人”（工人/士兵等）才提供视野，但人进入建筑后建筑也按其 `vision_range` 视物（仓库永远看见），并在建筑清空时停止（`player.h:243-260` 注释）。`see_area()/unsee_area()` 在工人/建筑移动或销毁时增减计数；资源知识则是“地质勘探完成瞬间已知、随时间淡化”（同样的注释）。
- **消息系统。** `MessageQueue`（`src/logic/message_queue.h:32-182`）是 `std::map<MessageId, std::unique_ptr<Message>>`，所有读写都持 `MutexLock(kMessages)`（因 UI 线程读、逻辑线程写）并维护 `counts_[3]`（New/Read/Archived），`assert_counts()` 仅在非 NDEBUG 下校验总数一致；`Message::Type` 包含 `kEconomy, kEconomySiteOccupied, kGeologist, kWarfare*, kDiplomacy/kTrading, kSeafaring, kEconomyLoadGame` 等（`src/logic/message.h:40-110`），`Message` 保存 `sent_time, title, icon, heading, body, position, serial`（关联对象销毁时由 `removed` 信号自动删消息，`message_queue.h:119-122` 注释）、`status`、`sub_type`。消息由 `Player::add_message`/`add_message_with_timeout` 去重（相同 `sub_type` 在超时内不重复），存档写入 `binary/player_messages` packet。
- **统计与玩家间比较。** `CmdCalculateStatistics` 由 `Game::run()` 入队（`game.cc:718`），`Player::update_statistics` 维护各类统计向量；UI `GeneralStatisticsMenu/WatchWindow` 展示；AI 的 `PlayerStatistics`（`ai_help_structs.h`）基于各玩家统计与已知敌情计算 land/power 等，供 `strong_enough()` 与攻击决策使用。

## 6. 关键数据模型与数据结构

以下字段表均直接对照本仓库源码（类型、语义、布局、容器选型及原因一并给出）。内存大小为推导值（按 LP64、`DescriptionIndex`/`Serial` 为 uint32 计）[推断]；源码自带 `static_assert(sizeof(...))` 的地方以源码为准。

### 表 6-1 `Field`（`src/logic/field.h:55-303`，`#pragma pack(push, 1)`，每节点约 40 字节[推断]）

| 字段 | 类型（源码） | 语义 | 布局/备注 |
|---|---|---|---|
| `bobs` | `Bob*` | 该节点 Bob 单链表头 | `Bob::linknext_` 链接；`get_first_bob()` |
| `immovable` | `BaseImmovable*` | 节点上唯一 immovable（旗/路/建筑/岩石/树等） | 与 Bob 链分开 |
| `caps` / `max_caps` | `uint8_t` | 当前/理论 `NodeCaps` 位图 | 见 `nodecaps.h`，由两遍算法维护 |
| `road_east`, `road_southeast`, `road_southwest` | `RoadSegment`（枚举底层字节） | 三条正向边的道路渲染类型 | 仅存 E/SE/SW 三向；反向由邻节点给出 |
| `height` | `uint8_t`（`Height`） | 0–60 | `set_height` 夹取 |
| `brightness` | `std::atomic<int8_t>` | 6 邻域高差算出的明暗 | 渲染着色用；`atomic` 供渲染线程读 |
| `owner_info_and_selections` | `std::atomic<PlayerNumber>`（uint32） | 低 23 位归属玩家、bit23 border、高 2 位两个选择态 | `set_owned_by/get_owned_by/is_border/is_interior`；`static_assert(kMaxPlayers <= 23 位)` |
| `resources` | `DescriptionIndex` | 资源类型（`INVALID_INDEX` 表示无） | |
| `initial_res_amount` | `ResourceAmount`（uint8） | 初始储量 | |
| `res_amount` | `ResourceAmount`（uint8） | 当前储量 | 采矿/采集递减 |
| `terrains` | `Terrains{DescriptionIndex d, r}` | 下、右两个三角形的地形索引 | `sizeof == 8` |

容器/布局理由：全图是 `std::unique_ptr<Field[]>` 连续数组（`Map::fields_`，`src/logic/map.h`；`Map::set_size` 在 `map.cc:840` 起分配），按 `MapIndex = y*width + x` 直接下标访问；`Field` 注释明确“Field is used so often, make sure it is as small as possible”，末尾有 `static_assert(sizeof(Field) == sizeof(void*)*2 + sizeof(RoadSegment)*3 + sizeof(DescriptionIndex)*3 + sizeof(uint8_t)*7)` 防膨胀。代价：手工 `operator=`（原子成员不能默认拷贝）、`#pragma pack(1)` 非对齐访问、友元 `Map/Bob/BaseImmovable` 破坏封装、`TODO(unknown): This is all one evil hack :(`（`field.h:58`）。

### 表 6-2 `Economy`（`src/economy/economy.h:89-311`）

| 字段 | 类型 | 语义 | 容器/布局理由 |
|---|---|---|---|
| `serial_` | `const Serial` | 全局经济 ID（`Game::generate_economy_serial()` 递增，`game.cc:1754`） | 存档/通知/`CmdCallEconomyBalance` 用 |
| `owner_` | `Player&` | 所属玩家 | |
| `type_` | `WareWorker` | `wwWARE`/`wwWORKER` | 一对象两经济（§5.1） |
| `flags_` | `std::vector<Flag*>` | 经济内所有旗 | 末尾交换删除（`do_remove_flag`），O(1) 删、无序遍历 |
| `wares_or_workers_` | `WareList` | 经济内虚拟总库存（按 `DescriptionIndex` 计数） | `set_nrwares` 定长数组（`warelist.h`） |
| `warehouses_` | `std::vector<Warehouse*>` | 区内仓库 | 小规模线性扫描（区=仓库数） |
| `nr_districts_` | `uint32_t` | 区数（=仓库数） | 由 `recalc_districts()` 维护 |
| `requests_` | `std::vector<Request*>` | 需求表 | `add_request/remove_request` 末尾交换删 |
| `supplies_` | `SupplyList`（内部 `std::vector<Supply*>`） | 供给表 | 头文件 TODO：考虑用 map/set，但“迭代顺序必须平台无关” |
| `possible_imports_`, `possible_supplies_`, `possible_flags_`, `seen_flags_` | `vector<Supply*>`, `vector<Supply*>`, `vector<RoutingNode*>`, `set<Flag*>` | `find_best_supply` 的复用缓冲 | 注释：仅为避免每次分配；每轮先 `clear()` |
| `target_quantities_` | `TargetQuantity*`（`new[]`） | 每 ware/worker 的 `{permanent, last_modified}` | 按 `DescriptionIndex` 下标，O(1) |
| `router_` | `std::unique_ptr<Router>` | 旗图 A* 与 `mpf_cycle` | 每经济独立 cycle，合并后旧 router 销毁 |
| `split_checks_` | `std::vector<std::pair<OPtr<Flag>, OPtr<Flag>>>` | 延迟分裂候选对 | 栈式弹出 |
| `request_timerid_` | `uint32_t` | 定时器代号（防重复定时） | `balance(timerid)` 校验 |
| `soldier_prototype_` | `static std::unique_ptr<Worker>` | 复用“假士兵”用于检查招募需求 | 避免每次 new `Soldier` |
| `options_window_` | `void*` | UI 经济设置窗口指针（避免 economy 依赖 wui） | 合并时 serial 变化，窗口自行跟踪 |
| 禁用拷贝 | `DISALLOW_COPY_AND_ASSIGN(Economy)` | 仅堆上 `unique_ptr` 管理 | `Player::economies_` 为 `std::map<Serial, unique_ptr<Economy>>`（`player.h:698`） |

### 表 6-3 `Flag`（`src/economy/flag.h:67-242`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `position_` | `Coords` | 节点坐标 | |
| `district_center_[2]` | `Warehouse*` | 按 `wwWARE/wwWORKER` 的区中心 | `static_assert((wwWARE|wwWORKER)==1)` 保证可作数组下标 |
| `building_` | `Building*` | 附属建筑（取代 NW 方向道路槽） | 一个旗至多一栋建筑 |
| `roads_[WalkingDir::LAST_DIRECTION]` | `RoadBase*` | 6 方向道路/水路 | 生成邻接表（`get_neighbours`） |
| `ware_capacity_` / `ware_filled_` | `int32_t` | 容量默认 8、已存货数 | `get_waitcost()` 返回 `ware_filled_`（拥堵权重） |
| `wares_` | `PendingWare*`（`new PendingWare[8]`） | 每件货 `{WareInstance* ware; bool pending; int32_t priority; OPtr<PlayerImmovable> nextstep;}` | 固定小数组，priority 上限 16（`kMaxTransferPriority`） |
| `always_call_for_flag_` | `Flag*` | 临时优化：`update_wares` 期间对某目标旗强制叫搬运工 | `Flag::update_wares` 设置/清除 |
| `capacity_wait_` | `std::deque<OPtr<Worker>>` | 等旗空位的工人 | FIFO |
| `flag_jobs_` | `std::list<FlagJob>` | 旗任务（如 `kScout`） | `Flag::act` 周期处理，失败 1000 ms 重试 |
| `act_pending_` | `bool` | 是否已排 `CmdAct` | `do_schedule_act` 防重复 |
| 继承 | `PlayerImmovable` + `RoutingNode` | 前者给经济/所有权，后者给寻路状态字段 | 多重继承直接当路由节点 |

### 表 6-4 `Request` / `Transfer`（`src/economy/request.h:54-164`；`transfer.h:36-120`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `type_` / `index_` / `count_` | `WareWorker` / `DescriptionIndex` / `Quantity` | 需求类型、货物/工人索引、总需求数 |
| `exact_match_` | `bool` | 工人请求是否要求精确匹配（否则可比 `can_act_as()`） |
| `target_` | `PlayerImmovable&` | 需求方（建筑/工地/路） |
| `target_building_`, `target_productionsite_`, `target_warehouse_`, `target_constructionsite_` | 指针缓存 | “避免运行期昂贵 dynamic_cast”，不匹配类型为 null |
| `economy_` | `Economy*` | 当前所属经济 |
| `required_time_`, `required_interval_`, `last_request_time_` | `Time`, `Duration`, `Time` | 首件/间隔/最近一次请求时间 |
| `transfers_` | `TransferList`（`std::vector<Transfer*>`） | 已发起传输，最多 `count_` 个 |
| `callbackfn_` | `void(*)(Game&, Request&, DescriptionIndex, Worker*, PlayerImmovable&)` | 成功后回调（如道路收搬运工、工地唤醒 builder） |
| `requirements_` | `Requirements` | 士兵等级要求等 |
| `Transfer::request_`, `destination_`(OPtr), `ware_`/`worker_`(二选一非空), `route_` | 指针/`Route` | 一次具体运输；`get_next_step()` 推进，`has_finished()/has_failed()` 结束；`get_steps_left()/get_cost_left()` 查剩余 |

### 表 6-5 命令、同步与 AI 持久状态

| 结构 | 关键字段 | 说明/布局 |
|---|---|---|
| `Command`（`command.h:47-64`） | `duetime_`(Time) | 抽象命令；`execute(Game&)`、`id()` |
| `GameLogicCommand` | 继承 `Command` | 可存档；`write/read` 带 `unsigned_16` 版本（`cmd_queue.cc:131-172`） |
| `PlayerCommand` | `sender_`(PlayerNumber), `cmdserial_`(uint32) | 可过网；`serialize/deserialize`；`cmdserial` 需“每 duetime 内唯一且各端一致”（`command.h:86-89`） |
| `CmdItem`（`cmd_queue.h:53-73`） | `Command* cmd; int32_t category; uint32_t serial` | 按 `(duetime, category, serial)` 排序 |
| `SyncWrapper`（`game.h:477-509`） | `game_`, `target_`(MD5), `counter_`, `dump_`, `dumpfname_`, `syncstreamsave_`, `current_excerpt_id_`, `excerpts_buffer_[32]` | 同步流写入时同时喂 MD5 与 `.wss`；环形 32 段缓存供 desync 报告 `.wse` |
| `AiPersistentState`（`player.h:170-205`） | `magic_numbers[200]`(int16), `neuron_weights[80]`(int8), `neuron_functs[80]`(int8), `f_neurons[60]`(uint32), 远征常量 | AI 的“基因组”，随存档保存（`GamePlayerAiPersistentPacket`） |
| `Economy::TargetQuantity` | `permanent`(Quantity), `last_modified`(Time) | 合并经济时取更新者 |
| `WarePriority`（`ware_priority.h:30-71`, `.cc:27-32`） | `uint32_t value_` | `kVeryLow=0,kLow=1,kNormal=64,kHigh=4096,kVeryHigh=UINT32_MAX` |

### 表 6-6 寻路结构

| 结构 | 字段 | 说明 |
|---|---|---|
| `Pathfield`（`pathfield.h:38-59`） | `Queue::Cookie heap_cookie`; `int32_t real_cost; int32_t estim_cost; uint16_t cycle; uint8_t backlink;` | 注释“成员大小选得正好 16 字节对齐”；`Queue = CookiePriorityQueue<Pathfield, LessCost>` |
| `Pathfields` / `PathfieldManager` | `unique_ptr<Pathfield[]> fields; uint16_t cycle`；`nrfields_`, `list_`(vector<shared_ptr<Pathfields>>) | 池化复用与可重入（`allocate()`） |
| `RoutingNode`（`routing_node.h:58-105`） | 每组 `WareWorker` 一个：`mpf_cycle_*`(uint32), `mpf_cookie_*`(Queue::Cookie), `mpf_realcost_*`, `mpf_backlink_*`, `mpf_estimate_*` | 寻路状态内嵌节点；`Queue = CookiePriorityQueue<RoutingNode, LessCost>`；`cost(type)=realcost+estimate` |
| `RouteAStar<Estimator>`（`routeastar.h:75-197`） | `estimator_`, 继承 `BaseRouteAStar{Queue open_; WareWorker type_; RoutingNodeNeighbours neighbours_; uint32_t mpf_cycle;}` | 模板 estimator：`AStarEstimator` 或 `AStarZeroEstimator` |

### 表 6-7 Bob / Worker 任务栈（`src/logic/map_objects/bob.h:159-211, 359-393`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `Task{name, update, signal_immediate, pop, unique}` | 字符串 + 3 个成员函数指针 + bool | “函数”；`unique` 限制同任务唯一 |
| `State{task*, ivar1..3, objvar1, svar1, coords, diranims, path*, route*, program*}` | 栈帧 | `stack_` 为 `std::vector<State>`；`Worker::Action` 另有 `iparam1..7, sparam1/2, sparamv` |
| `Bob::stack_` | `std::vector<State>` | 每次 action 前 `reserve(cap+1)` 保持引用有效 |
| `actid_` | `uint32_t` | 已排 `CmdAct` 的 data；旧 id 的 act 被丢弃 |
| `actscheduled_` | `bool` | 本次 update 是否已调度（防挂起） |
| `in_act_` | `bool` | 是否正在 `do_act()`（`pop_task()` 断言） |
| `signal_` | `std::string` | 最新待处理信号 |
| `linknext_`, `linkpprev_` | `Bob*`, `Bob**` | 节点 Bob 链表 |
| `walking_`, `walkstart_`, `walkend_`, `anim_`, `animstart_` | 状态与时间 | 行走插值 + 动画 |

### 表 6-8 存档 packet 与文件常量（`src/logic/filesystem_constants.h:22-106`）

| 名称 | 值 | 语义 |
|---|---|---|
| `kSavegameExtension` | `.wgf` | 存档（zip/目录） |
| `kWidelandsMapExtension` | `.wmf` | Widelands 地图（zip/目录） |
| `kS2MapExtension1/2` | `.swd` / `.wld` | Settlers II 地图导入 |
| `kReplayExtension` | `.wry` | 回放 |
| `kSyncstreamExtension` / `kSyncstreamExcerptExtension` | `.wss` / `.wse` | 同步流文件 / desync 摘要 |
| `kAddOnExtension` | `.wad` | Add-on 包 |
| `kAiExtension` | `.wai` | AI DNA 参数 |
| `kTempFileDir` / `kTempFileExtension` / `kTempBackupExtension` | `temp` / `.tmp` / `.tmp` | 临时/备份；保存备份保留 24 h、临时文件保留 7 天、崩溃报告保留 8 周、AI 文件保留 1 周 |
| `kMinimumDiskSpace` | `256 * 1024 * 1024` | 剩余空间低于 256 MB 停止写截图/同步流 |
| `kDefaultAutosaveInterval` | `15` 分钟 | 自动保存间隔（`kAutosavePrefix = "wl_autosave"`） |
| `kEconomyProfilesDir` | `tribes/economy_profiles` | 经济目标预设目录 |

**容器选型总结（对照表）**：(1) 全图与每玩家视角用连续数组（`Field[]`、`Player::Field[]`），访问最热、缓存友好；(2) 经济内部用 `std::vector` 快删、`std::priority_queue` 堆、`std::set` 去重、`std::map<Serial, unique_ptr<Economy>>` 按序列号索引；(3) 命令队列用定长桶数组 + 桶内小顶堆，避开全局堆的 O(log n) 与 `unordered_map` 膨胀（§12）；(4) 任务栈用 `std::vector<State>` 预留容量以保持引用在 `update()` 内有效；(5) 寻路状态内嵌节点对象（`Pathfield` 数组池 + `RoutingNode` 字段），用 `cycle` 时间戳模拟 closed/visited，避免哈希表分配；(6) 多处 `std::map`/`std::set` 按键/序列号排序以保跨平台确定性（`SupplyList` 的 TODO 明确“迭代顺序需平台无关”）。

### 示例代码片段（≤30 行）

`src/logic/map_objects/bob.cc:184-217`（任务 check，说明“必须重新调度”这一不变量）：
```cpp
void Bob::do_act(Game& game) {
    if (cap == stack_.size()) {
        stack_.reserve(cap + 1); // 保持 State/task 引用在 update 内有效
    }
    in_act_ = true;
    const Task& task = *top_state().task;
    (this->*task.update)(game, top_state());
    if (!actscheduled_) {
        throw wexception("MO(%u): update[%s] failed to act", serial(), task.name);
    }
    in_act_ = false;
}
```
`src/economy/economy.cc:1370-1390`（经济定时器的“单次生效”守卫 + 五阶段）：
```cpp
void Economy::balance(uint32_t const timerid) {
    if (request_timerid_ != timerid) { return; }  // 旧定时器作废
    ++request_timerid_;
    Game& game = dynamic_cast<Game&>(owner_.egbase());
    check_splits();               // 延迟分裂
    recalc_districts();           // 多源 Dijkstra 重算经济区
    create_requested_workers(game);
    balance_requestsupply(game);  // 分配 request->supply + start_transfer
    handle_active_supplies(game); // 散货归仓
    check_imports(game);          // 本地替代远距跨区调货
}
```

## 7. 架构范式与解耦机制

- **范式配比**：[归纳] OOP 继承实体（`MapObject`/`BaseImmovable`/`Bob` 树）+ 命令模式（`Command`/`CmdQueue`）+ 显式状态机（`Bob::Task/State` 栈 + 信号）+ 数据驱动 DSL（Lua `Descriptions` 与 `programs`）+ 发布/订阅通知（`Notifications::publish` + `CAN_BE_SENT_AS_NOTE`；`NoteEdge` 如 `NoteEconomy/NoteBuilding/NoteTradeChanged/NoteThreadSafeFunction`）+ 渲染侧准数据导向（`RenderQueue::Item` 以 `program_id/key` 排序而非 OOP 虚调用）。没有 ECS、没有脚本虚拟机之外的通用插件 ABI、没有实体组件数据库。
- **解耦点 1：UI → 模拟只走 PlayerCommand。** UI 层从不直接改模拟对象：`InteractiveBase::finish_build_road()` 等只调用 `Game::send_player_*()` 构造 `PlayerCommand`（如 `send_player_build_road`，`game.cc:1086-1088`）→ `Game::send_player_command(PlayerCommand*)`：加 `kCommands` 锁，若 `is_logic_thread()` 直接 `do_send_player_command`，否则推入 `pending_player_commands_`（`game.cc:1039-1048`）；逻辑线程在 `Game::think()` 开头排空（`game.cc:873-879`）。`do_send_player_command` 若 duetime 因跨线程延迟已过期，则顺延到 `gametime+1`（`game.cc:850-868`），再 `ctrl_->send_player_command(pc)`。`SinglePlayerGameController::send_player_command` 赋 `cmdserial = ++player_cmdserial_` 后 `game_.enqueue_command(pc)`（`single_player_game_controller.cc:81-84`）；`Game::enqueue_command` 在 `writereplay_ && replaywriter_` 时先 `replaywriter_->send_player_command(plcmd)` 再 `cmdqueue().enqueue(cmd)`（`game.cc:1056-1064`）——回放日志与命令队列同步写入。网络客户端则把 `PlayerCommand` 序列化发给主机（由主机确定 duetime/cmdserial 后广播），回放控制器直接抛异常禁止玩家命令。
- **解耦点 2：`GameController` 策略接口。** `GameController`（`game_controller.h:41-108`）抽象 `think()`、`send_player_command()`、`get_frametime()`、`get_game_type()`、`real_speed/desired_speed/set_desired_speed`、`is_paused/set_paused`、`set_write_replay`、`report_result`。实现四类：`SinglePlayerGameController`、`ReplayGameController`、网络 `NetHost`/`NetClient` 侧控制器（`network/` 下）与 undefined。`Game` 不判断自己是否联机，只持有 `std::shared_ptr<GameController> ctrl_` 并调用接口；`GameController::think()` 在单机实现中同时负责推进时间与调度 AI。
- **解耦点 3：`DescriptionManager` 的懒加载注册表。** `register_directory(dirname, filesystem, caller)`（`description_manager.cc:74-130`）递归遍历目录，只执行名为 `register.lua` 的文件（不是 `init.lua`）；`register.lua` 返回 `{ object_name = {attribute,...}, ... }`（如 `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua` 仅 `return { barbarians_lumberjacks_hut = {} }`），据此把 `name → {script_path=同目录 init.lua, attributes, caller}` 记入 `registered_descriptions_` 并把 attributes 反向索引到 `registered_attributes_`。`load_description(name)` 才 `lua_->run_script(init.lua)`，用 `descriptions_being_loaded_` 检测循环依赖，`loaded_descriptions_` 防重复；(2) `register_description` 处理 add-on 覆盖语义：`__skip_if_exists` / `__replace_if_exists` 属性；`kDefault/kScenario` 调用者不许用这两个属性；`kTribeAddon/kWorldAddon` 若两个属性都没设则默认 replace 并打 warning；同名重复时按“现有注册项属性反转”判 skip/replace（`description_manager.cc:132-210`）。`Descriptions` 构造时只注册 world 与启用的 world/tribes add-on；tribes 目录延迟到 `ensure_tribes_are_registered()` 才扫描（第一次 `load_tribe` 时，`descriptions.cc:551-560`）；`load_tribe(name)` 走 `DescriptionManager::load_description` 而 `load_building/load_ware/load_worker/load_terrain/...` 按名加载对应描述（`descriptions.cc:562-650`）。这让“主菜单/编辑器只需读地图 header 与部落基本信息”时不用解析几百个 init.lua，也支撑场景内嵌 tribes（`register_scenario_tribes` 从地图 `scripting/tribes` 读取）与 add-on 的 preload/postload 钩子。
- **解耦点 4：Lua 绑定与持久化。** `LuaInterface` 封装 `lua_State*`（`scripting/lua_interface.h:42-60`）；`LunaClass`/`MethodType`/`PropertyType` 表 + `LUNA_CLASS_HEAD` 宏（`scripting/luna.h`、`luna_impl.h`；说明见 `doc/sphinx/source/implementation.rst` 的 “Lua Classes”）；`LuaDescriptions::new_*_type` 把 Lua 表交给 `Descriptions::add_object_description(table, type)`（`lua_root.cc:820-935`）。Lua 全局环境与协程状态随存档：`persist_object()/unpersist_object()`（`scripting/persistence.cc:212-300`）用 Eris `eris_dump/eris_undump`，序列化前把 `pairs/ipairs`、`wl`、C 函数白名单 `kPersistentGlobals`（`persistence.cc:151-210`）登记为“不可持久化对象”；Luna 类通过 `__persist/__unpersist` 与 `PERS_*/UNPERS_*` 宏自描述（`persistence.cc` 内有 `luna_unpersisting_closure`）。Lua 协程用 `CmdLuaCoroutine` 进入命令队列，`LuaCoroutine::resume()` 在 `kObjects`+`kLua` 锁内恢复（`scripting/lua_coroutine.cc:70-90`），`yield` 返回绝对 gametime 作为下次唤醒时间（`data/scripting/coroutine.lua`）。
- **解耦点 5：数据驱动的“程序 DSL”。** 生产建筑 `programs` 的每个动作串由 `ProductionProgram` 解析为 `Action` 子类（`ProductionProgram::Action` 有 `execute/get_building_work/building_work_failed` 虚函数，`production_program.h:48-100`），支持 `callworker=`, `sleep=duration:`, `animate=`, `consume=`, `produce=`, `return=...`, `construct=`, `train=`, `set_description=`, `playsound=` 等；工人程序由 `WorkerProgram::ParseMap parsemap_[]` 分派到 `parse_mine/breed/createware/findobject/findspace/walk/animate/return/callobject/plant/createbob/removeobject/repeatsearch/findresources/scout/playsound/construct/terraform/script` 等（`worker_program.h:105-140`）。解析器在加载时静态校验：如 `ProductionProgram::parse_bill_of_materials` 检查产出是否在 `outputs` 声明中（`production_program.h:110-125` 注释），`WorkerProgram` 收集一个程序需要的属性/资源/造物集合（`needed_attributes/collected_resources/created_bobs` 等，`worker_program.h:46-99`）供 AI/百科使用。新增一个建筑/工人/货物通常只需新增数据目录（`init.lua` + `register.lua` + 图片）并在 `units.lua` 的 `wares_order`/列表里登记，C++ 只在需要新动作/新对象类型时才改——`Descriptions` 加载流程与 `LuaDescriptions` 的 `new_*_type` 系列（`lua_root.cc:825-935`）列出全部扩展点。
- **防“系统爆炸”的手段**：没有每帧遍历所有实体的 `System`；所有定时行为用 `CmdAct`/`Cmd*` 进队列，未到期对象 CPU 零成本；派生状态（caps、brightness、district、经济成员集合、AI BuildableField）用“事件点调 `recalc_*`/`start_request_timer()` + 固定周期命令”维护。代价是隐式不变量散落：例如 `Flag::set_economy`、`Economy::add_flag/remove_flag` 注释“Only call from Flag init and split/merger code!”（`economy.cc:279-293`）；`recalc_districts()` 注释“Do not call when pending splits/merges may exist”；`Economy::balance` 必须在 `check_splits()` 后 `recalc_districts()`。新维护者若绕过这些入口（如直接改 `flags_`/`economies_`）会破坏一致性。

## 8. 性能优化、并发与 GPU

**线程模型。** 实际线程只有：主/初始化线程（输入 + UI + OpenGL 绘制）、逻辑线程（`GameLogicThread` → `UI::Panel::logic_thread`，`wlapplication.cc:239-256, 946`）、网络 Asio 线程（`NetHost::asio_thread_` 在 `network/nethost.cc:199`；`BufferedConnection::asio_thread_` 在 `network/bufferedconnection.cc:353, 379`）。没有线程池、没有并行寻路、没有 GPU 计算；AI、经济、寻路、Lua、存档同步逻辑都在逻辑线程串行跑。这种“单模拟线程”是确定性与“锁需求最小化”的基础。

**自定义 `MutexLock`：可诊断的粗粒度帧锁。** 类定义见 `src/base/mutex.h:39-72`，实现在 `src/base/multithreading.cc:220-478`。`ID` 枚举共 10 个命名锁：`kMutexInternal, kLogicFrame, kObjects, kCommands, kMessages, kPathfinding, kIBaseVisualizations, kI18N, kLua, kLog`（+ `create_custom_mutex()` 动态追加）。核心实现要点（精读 `multithreading.cc`）：
1. 每锁是 `std::recursive_mutex` + `MutexRecord{waiting_threads:set<thread::id>, current_owner, ownership_count}`，全局表 `g_all_mutex_records` 由 `s_mutex_` 保护。
2. `try_lock` 轮询 + `SDL_Delay` 而非阻塞 `lock()`：因为初始化线程在等锁时必须能执行 `stay_responsive_` 回调重绘 UI（`combat` 主线程卡死）。睡眠间隔 `kMutexPriorityLockInterval = 2` ms（有优先权：等待队列空或调用者是初始化线程）、`kMutexNormalLockInterval = 30` ms、`kMutexLogicFrameLockInterval = 400` ms（逻辑帧锁持有久，降低重试频率）（`multithreading.cc:204-207, 329-334`）。
3. “锁借用”（lock borrowing）：`NoteThreadSafeFunction::instantiate(fn, wait=true)` 从逻辑线程发布 note 让初始化线程执行 `fn`，执行期间在 `acting_as_another_thread` 里登记 `{inner=初始化线程, outer=逻辑线程}`（`multithreading.cc:129-146`）；若 `fn` 内要锁的 mutex 已被 `outer` 持有，`MutexLock` 构造时检测到 `pair.first==self && pair.second==record.current_owner` 就直接把 `id_=kNone` 返回，不重复锁也不死锁（`multithreading.cc:286-303`）。注释：“for the duration of the note handling, all resources (especially mutexes) owned by Y are also owned by X”。借用时若 verbose 由 `MutexBorrowLogger` 每秒最多打一条 debug 日志（236-264）。
4. 死锁检测：拿不到锁时每 `sleeptime` 检查一次，扫描 `g_all_mutex_records`：若“自己持有的某锁的等待队列里有当前锁的 owner”，判定两线程死锁，拼出双方持有的锁列表并 `throw wexception("Deadlock! ...")`（`multithreading.cc:381-424`；注释承认“不处理超过两个线程的情况”）。
5. 1 秒仍未拿到锁打 `WARNING: ... already waiting for %u ms`（350-360）；`kObjects`/`kLua` 等持有时间可通过 `MUTEX_LOCK_DEBUG` 宏打开计数日志（273-280, 444-452）。
代价与问题：锁粒度极大（`kObjects` 覆盖整个 `do_think()` 与 `do_draw()`，`kLogicFrame` 覆盖整帧模拟，`kLua` 覆盖脚本调用），且必须遵守固定加锁顺序（`kObjects` → `kLua`；`Panel::do_run` 的 TODO 明说“overbroad locking. Should be refined”，并指出 Lua 插件定时器在 UI 线程运行后，所有 Lua 入口必须先是 kObjects 再是 kLua，否则死锁，`src/ui/basic/panel.cc:425-435`；`lua_coroutine.cc:70-74` 与 `generic_save_handler.cc:117-120` 同样按此顺序）。轮询 + `SDL_Delay` 也引入毫秒级延迟；`kPathfinding`、`kMessages` 是少数为跨线程并发查询设计的细锁（`map.cc:2294`, `message_queue.h` 每个方法都加锁）。

**逻辑帧内的性能手段（有注释/代码证据）。**
- 命令队列分桶时间轮：将旧全局 `priority_queue` 的 O(log N) 插入/弹出换成 O(1) 桶访问 + 桶内小堆（`cmd_queue.h:30-46` 明确说“移除了大游戏的瓶颈”）；1 ms 步进只在有命令到期时才做实际工作。
- 整数化寻路代价：`calc_cost` 用 `BASE*(2D + d(slope)-d(0))/(2D)` 避免浮点（`map.cc:2049-2079`）。
- 寻路内存复用：`PathfieldManager::allocate()` 返回 `shared_ptr<Pathfields>` 池；`cycle` 时间戳代替 memset；`CookiePriorityQueue` 以 cookie 实现 decrease-key；`RouteAStar` 的 `neighbours_` 成员跨 `step()` 复用（`routeastar.h:141-145` 注释“keep the neighbours vector around to avoid excessive allocations”）；`Economy` 复用 `possible_*` 缓冲与 `seen_flags_` 去重（`economy.h:280-285`、`economy.cc:758-771`）。
- 经济匹配两段筛选：先本地后跨区（`kTryImportThreshold=8`），每旗只留一个 supply（`seen_flags_`），单候选直接 `find_route`、多候选 `find_nearest` 一次多源 A*（`economy.cc:739-890`）。
- AI 时间分片与抽查：每 500 ms 才 `think()`；每任务 `kMaxJobs=4` 上限；生产建筑/矿/路每轮只查 5/5/1/30；落后时 `sqrt(delay/400)` 补跑（`defaultai.cc:232-580`）。但 `update_buildable_field` 仍会在每次建设/修路后重扫整片可建区域（TODO 见 `defaultai.h:61-70`），大地图上是主要 AI 热点[推断]。
- 渲染：`RenderQueue` 延迟提交，`Item{program_id, z_value, key, blend_mode, blit/terrain/rect/line args}` 按 `key` 排序后先不透明项按程序批处理（注释称资产打包进 texture atlas 时“可把每帧 OpenGL 调用减少一个数量级”，`render_queue.h:40-66`），再透明项严格 z 序；小地图增量按行绘制（`minimap_renderer.h:85-100`）；地图视图最大缩放 `kMaxZoom=4.f`（`src/ui/wui/mapview.cc:27-43`）。没有 GPU 计算，OpenGL 只做绘制（地形/道路/网格/线/文本/精灵）。
- 日志/国际化：`kLog`/`kI18N` 独立锁，且 `MutexLock` 在等 `kLog/kI18N` 时不运行 stay_responsive 以避免递归（`multithreading.cc:339-346`）。

**已废弃/未竟的性能尝试（真实证据）。** `RenderQueue` 注释：“Non overlapping rectangles can be drawn in parallel, ignoring z-order. I experimented with a linear algorithm to find all overlapping rectangle pairs (see bzr history), but it did not buy the performance I was hoping it would. So I abandoned this idea again.”（`render_queue.h:63-66`）；TODO 指出若 UI/建筑/旗等按统一 z-layer 绘制可进一步批处理并解决 z-layer 问题（72-77）。`CmdQueue` 注释记录了从全局堆 → `unordered_map`（膨胀）→ 定长 vector 的三步迭代（`cmd_queue.h:33-46`）。`SupplyList` 的 TODO：“try to use a Map or Set (-> keep in mind that the iteration order needs to be platform-independent though)”（`supply_list.h:51-52`）。`MutexLock` 注释：“Use MutexLocks sparingly. They are there to safeguard bottlenecks in the code where concurrency must not be allowed, at the cost of performance.”（`mutex.h:36-37`）。`Game::think()` 的保存时机 TODO（§2/§12）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式与写入/读取顺序

- **容器与写保护。** 存档 `.wgf`、地图 `.wmf`、回放 `.wry` 均通过 `FileSystem` 抽象以 zip 或目录子文件系统读写（`GenericSaveHandler::save_file()` 中 `g_fs->create_sub_file_system(complete_filename_, type_)`，`src/logic/generic_save_handler.cc:82-90`；存档默认 `FileSystem::ZIP`，见 `ReplayWriter` 处 `save_handler.save_game(game_, temp_savegame, FileSystem::ZIP, &error)`，`src/logic/replay.cc:201`）。`GenericSaveHandler::save()` 全程持 `MutexLock(kObjects)` 再 `MutexLock(kLua)`（`generic_save_handler.cc:117-120`），并把“备份-.tmp → 写新 → 成功删备份 / 失败恢复备份”（`generic_save_handler.cc:28-82, 120-190`）做成标准流程；`kMinimumDiskSpace = 256MB` 保护同步流/截图不写爆盘（`filesystem_constants.h:24-25`）。
- **GameSaver 的 packet 顺序**（`src/game_io/game_saver.cc:44-108`，精读全文）：`fs_.ensure_directory_exists("binary")` → `GamePreloadPacket`（元素摘要，含 `GamePreloadPacket::write`，读侧先读这包再根据其 `required_addons()` 决定加载哪些 add-on）→ `GameClassPacket`（玩家/游戏类设置）→ `GamePlayerInfoPacket` → `GameMapPacket`（内部调用 `MapSaver::save()`，并持有 `MapObjectSaver`）→ `GamePlayerEconomiesPacket` → `GamePlayerTradesPacket` → `GamePlayerAiPersistentPacket` → `GameCmdQueuePacket` → `GameInteractivePlayerPacket`。每一步发布 `UI::NoteLoadingMessage(_("Saving game: %1$s (%2$d/%3$d)"), text, step, 6)` 驱动进度窗口（6 步）。`GameLoader::load_game()`（`src/game_io/game_loader.cc:64-180`）严格按对应顺序读取：`GamePreloadPacket` → 清空并应用 `required_addons()`（版本不一致仅 `log_warn`；缺失则 `GameDataError`）→ `GameMapPacket::read` → `GameClassPacket` → `GamePlayerInfoPacket` → `map_packet.read_complete(game_)` → economies/trades/ai_persistent/cmd_queue/messages/interactive；读档后为消息重建与对象的 `removed` 信号连接（`game_loader.cc:150-180`），并 `load_complete()`。
- **MapSaver 的 packet 顺序**（`src/map_io/map_saver.cc:74-300`，精读）：`binary` 目录下依次 `MapElementalPacket`（地图尺寸/作者/世界名/背景/战役）+ `MapPlayerNamesAndTribesPacket`（二者为 PRELOAD 数据）→ `MapPortSpacesPacket` → `MapHeightsPacket` → `MapTerrainPacket` → `MapPlayerPositionPacket` → `MapPlayersMessagesPacket`（非编辑器）→ `MapResourcesPacket` → `MapVersionPacket` → 地图限制（`MapAllowedWorkerTypesPacket`, `MapAllowedBuildingTypesPacket`）→ 注释强调“This packet must be written before any building or road packet”（`MapFlagPacket`）→ `MapRoadPacket` → `MapWaterwayPacket` → `MapBuildingPacket` → `MapObjectPacket`（bobs、battles 等）→ `MapWinconditionPacket` → data 包：`MapFlagdataPacket`、`MapRoaddataPacket`、`MapWaterwaydataPacket`、`MapBuildingdataPacket` → `MapNodeOwnershipPacket` → `MapPlayersViewPacket` → `MapScriptingPacket`。加载侧 `WidelandsMapLoader::load_map_complete()`（`src/map_io/widelands_map_loader.cc:238-340`）同序读取，并保留对旧格式 `binary/bob` 的兼容读取（2010 年前把 critters 存为 bob；注释说“most of the maps we ship are still old in that sense”，`widelands_map_loader.cc:266-273`）。每个 packet 文件读写用 `FileRead/FileWrite`（`binary/flag_data`、`binary/road_data`、`binary/building_data`、`binary/mapobjects`、`binary/heights`、`binary/terrain`、`binary/resource`、`binary/node_ownership`、`binary/view`、`binary/player_economies`、`binary/player_ai`、`binary/cmd_queue` 等；由 `rg "binary/" src/game_io src/map_io` 可核对）。
- **对象引用重编号。** `MapObjectSaver`（`src/map_io/map_object_saver.h:30-90`）维护 `std::map<const MapObject*, MapObjectRec>`（`fileserial, registered, saved`）以及各类计数 `nr_roads/waterways/flags/buildings/bobs/wares/immovables/battles/ship_fleets/ferry_fleets/portdocks`；`MapObject::save()` 通过 `mos.get_object_file_index_or_zero(obj)` 把指针换成当前存档内的文件序号写出，`MapObjectLoader` 在读档时先建空对象表再 `load_pointers` 阶段用序号回填 `OPtr`/指针。这样存档不依赖内存地址，且对象删除/重排不影响兼容性；`MapObjectSaver::detect_unsaved_objects()`（仅 NDEBUG 外）帮助发现漏存对象。

### 9.2 确定性同步流、`SyncEntry`、回放与 desync 诊断

- **`SyncEntry` 枚举**（`src/logic/game.h:67-107`，精读）：高 4 位为类型、低 4 位为参数字节长度（注释：“The IDs are a number in the higher 4 bits and the length in bytes in the lower 4 bits. Keep this synchronized with utils/syncstream/syncexcerpt-to-text.py”）：
  `kDesync=0x14`（`game.cc Game::report_desync`，s32 玩家号）、`kDestroyObject=0x24`（`CmdDestroyMapObject::execute`，u32 对象 serial）、`kProcessRequests=0x36`（`Economy::process_requests`，u8 request type + u8 index + u32 target serial）、`kHandleActiveSupplies=0x44`（`Economy::handle_active_supplies`，u32 assignments size）、`kStartTransfer=0x58`（`Request::start_transfer`，u32 target serial + u32 source serial + u32 新对象 serial）、`kRunQueue=0x68`（`CmdQueue::run_queue`，u32 duetime + u32 command id）、`kRandomSeed=0x74`（`Game::logic_rand_seed`，u32 seed）、`kRandom=0x84`（`Game::logic_rand`，u32 value）、`kCmdAct=0x95`（`CmdAct::execute`，u32 object serial + u8 object type）、`kBattle=0xA8`（`Battle::Battle`，u32 两方 soldier serial）、`kBobSetPosition=0xB8`（`Bob::set_position`，u32 bob serial + s16 x + s16 y）。
- **写入即哈希。** `SyncWrapper::data()`（`src/logic/game.cc:147-182`）每次写同步流：若 `dump_` 打开则先检查磁盘空间（`kMinimumDiskSpace`，不足则停写并警告）写入 `.wss` 文件；同时把数据追加到 `excerpts_buffer_[current_excerpt_id_]`（32 个缓冲循环使用，`kExcerptSize = 32`，注释称网络客户端约每游戏秒请求一次同步报告，32 段足够存“导致 desync 之前的最近 32 秒动作”），并 `target_.data(sync_data, size)` 喂 MD5 累积器 `synchash_`；`counter_ += size`。`Game::sync_reset()` 重置 `counter_` 与 MD5（`game.cc:198-203`；在 `Game::run()` 设 `state_ = gs_running` 前调用，`game.cc:765`）。`stream()`（`game.cc:958-961`）按 `writesyncstream_` 决定返回真正的 `syncwrapper_` 还是空写流。
- **随机数唯一入口。** `Game::logic_rand()`（`game.cc:1027-1032`）`result = rng().rand(); syncstream().unsigned_8(SyncEntry::kRandom); syncstream().unsigned_32(result); return result;`；`logic_rand_seed(seed)`（`game.h:258-262`）写 `kRandomSeed + seed`。需要随机的地方（战斗命中/伤害、路径生成 `ActConstruct` 选目标、地图对象散点 `random_location` 等）都走 `logic_rand`；禁止直接 `RNG::rand` 于逻辑层（`RNG::static_rand` 仅用于非逻辑必需或回放不敏感的领域，如 AI 调度随机抖动 `kDiplomacyInterval + RNG::static_rand(30)*1000`，`defaultai.cc:552`）。
- **同步哈希。** `get_sync_hash()`（`game.cc:1020-1024`）拷贝 `synchash_` 后 `finish_checksum_raw()` 得 16 字节 MD5；`report_desync(playernumber)`（`game.cc:976-1015`）把 `.wss` 文件名换为 `.wse`，写入 `build_id`、`build_type`、`signed_32(playernumber)`、从最旧到最新的环形 excerpt 缓冲内容与 `SyncEntry::kDesync + playernumber`，重置缓冲。`utils/syncstream/syncexcerpt-to-text.py` 与 `binary-to-text.sh` 是配套离线解码工具。
- **回放 `.wry` 格式**（`src/logic/replay.cc:53-56, 61-108, 124-180, 191-268`，精读全文）：文件头 `kReplayMagic = 0x2E21A102`（u32）、版本 `kCurrentPacketVersion = 4`（u8）；随后是“初始存档”：u32 长度 + 原始 `.wgf` 字节；存档后紧跟 `game.rng().write_state(*cmdlog_)`（RNG 内部状态）；之后是日志包：`pkt_playercommand = 3`（u32 日志时间“在此时间前不会再有 due 更早的玩家命令” + u32 duetime + u32 cmdserial + `PlayerCommand::serialize` 数据）、`pkt_syncreport = 4`（u32 duetime + 16 字节 MD5）、`pkt_end = 2`（u32 gametime）。`ReplayWriter` 构造时先 `SaveHandler::save_game(game_, temp_savegame, FileSystem::ZIP, &error)` 生成初始存档，把字节写入日志头，然后**立刻从该存档重载游戏**（`game.cleanup_for_load(); GameLoader gl(temp_savegame, game); gl.load_game();`，`replay.cc:220-225`）——“Starting a replay” 本质是“重新从刚保存的初始存档开局，然后把之后的命令重放一遍”，从而消除构造 `ReplayWriter` 时的启动状态差异（如地图初始化过程）对确定性的影响。写完 RNG 状态后 `game.enqueue_command(new CmdReplaySyncWrite(game.get_gametime() + kReplaySyncInterval))`（`kReplaySyncInterval = 200 ms`，`src/commands/cmd_replay_sync_write.h:26`）；`CmdReplaySyncWrite::execute()` 调 `rw->send_sync(game.get_sync_hash())` 并自续约 200 ms（`cmd_replay_sync_write.cc:27-32`）。`ReplayReader` 构造时反向：读 header → 把内嵌存档写临时文件 → `GameLoader::preload_game/load_game` → `postload_addons` → 读 RNG 状态；`get_next_command(time)` 按包类型返回反序列化的 `PlayerCommand`（设置 duetime/cmdserial）或 `CmdReplaySyncRead(duetime, hash)` 或结束；`CmdReplaySyncRead::execute()` 用 `game.get_sync_hash()` 与记录值比较，不一致就置 `reported_desync_for_` 并弹 “Desync — The replay has desynced and the game was paused.” 对话框（`src/commands/cmd_replay_sync_read.cc:33-57`）。`ReplayGameController::think()` 循环 `while (Command* cmd = replayreader_->get_next_command(time_)) game_.enqueue_command(cmd);`（`replay_game_controller.cc:52-55`），于是回放命令按日志时间进入与实机相同的命令队列，逐位重演。
- **网络同步（lockstep + 周期哈希，详见 §10）。** 回放/同步流/网络共用 `PlayerCommand` 序列化与 `get_sync_hash()`，同步流记录的事件扩展到 `Economy::process_requests/handle_active_supplies/Request::start_transfer` 等“未走命令队列但影响状态”的批量操作——这是 Widelands 针对自身架构的补丁：只要某段逻辑不在 `CmdQueue` 上、又会影响确定性状态，就必须手写 `SyncEntry`。

### 9.3 Lua 状态持久化与存档版本

- **`MapScriptingPacket`**（`src/map_io/map_scripting_packet.cc:90-147`，精读）：`write()` 先把地图/存档中 `scripting/` 下的 Lua 脚本和 `scripting/tribes` 下只允许的 `init.lua/register.lua/*.png` 复制进存档（`write_lua_dir`/`write_tribes_dir`，54-75）；若是 Game 且非编辑器，则写 `scripting/globals.dump`：`u32 kCurrentPacketVersion`（当前 >= 5，读到 `version >= 5 && <= kCurrentPacketVersion` 才接受）→ `lgi->write_textdomain_stack(fw)`（gettext 文本域栈）→ 预留 u32 长度 → `lgi->write_global_env(fw, mos)` 写 Lua 全局环境（Eris dump，含 Luna 对象、协程注册表 `__coroutine_registry` 等）→ 回填长度。`read()` 同样先读版本、textdomain 栈、`read_global_env(fr, mol, size)`；读期间临时安装 `SIGABRT` 处理器 `abort_handler`，把损坏存档导致的 SIGABRT 转成可读的 `wexception`（注释说明“No solution for this bug has been implemented yet”，`map_scripting_packet.cc:78-88, 100-110`）。
- **Eris 白名单机制**（`src/scripting/persistence.cc:151-300`，精读）：`kPersistentGlobals[]` 列出不可直接持久化、需按名字剔除的全局：`assert, collectgarbage, coroutine, dofile, error, gcinfo, getfenv, getmetatable, ipairs, load, loadfile, loadstring, module, newproxy, next, pairs, pcall, print, rawequal, rawget, rawset, require, select, setfenv, setmetatable, tonumber, tostring, type, unpack, wl, xpcall, string, _, set_textdomain, get_build_id, coroutine.yield, ngettext, include, path, pgettext, ticks, push_textdomain, pop_textdomain, npgettext, styles, play_sound`。`persist_object(L, fw, mos)` 把 `luna_unpersisting_closure`、`pairs/ipairs` 迭代器与这些全局放进“不触碰表”，把 `MapObjectSaver*` 以 lightuserdata 存进 `REGISTRY["mos"]`，再 `eris_dump(L, &LuaWriter, &fw)`；`unpersist_object()` 相反地把 `MapObjectLoader*` 存 `REGISTRY["mol"]`、构造“不恢复表”、`eris_undump` 后移除全局表。Luna 类实现 `__persist/__unpersist`（宏 `PERS_STRING/PERS_UINT32/...` 与 `UNPERS_*`）；文档 `doc/sphinx/source/implementation.rst` 的 Persistence 节说明“Lua 的全局环境持久化到 `map/globals.dump`，除内建函数与 `wl` 表及 C 函数外全部保存，所以存档只依赖 Widelands 内定义的 API；协程持久化在 `Cmd_LuaCoroutine` 包中”。`LuaCoroutine::write/read`（`lua_coroutine.cc:137+`）用 `kCoroutineDataPacketVersion = 5` 保存输入/返回个数、线程状态与持久化对象引用（`persist_object`）。
- **版本迁移**：全库没有统一“存档迁移器”，而是每个 packet 自己读旧版本并兼容或抛 `UnhandledVersionError`：例如 `GameLogicCommand` 只接受版本 1（`cmd_queue.cc:131-172`）；`CmdAttack` 接受 `5 <= packet_version <= 5`（`cmd_attack.cc:104-120`）；`LuaCoroutine` 版本 5；`ReplayReader` 只接受版本 4（`replay.cc:76-79`）；`MapScriptingPacket` 接受 `>=5`；`CmdBuildRoad` 版本 1。`GameClassPacket`/`GamePlayerInfoPacket` 等各自带版本号。旧地图通过 `PostOneWorldLegacyLookupTable`（`Descriptions::compatibility_table_`）把旧名称映射到新名称（`descriptions.cc:562-650` 的 `load_building` 等先 `compatibility_table_->lookup_*`）。

### 9.4 数据驱动部落与 Mod/Add-on

- **数据驱动示例（精读）**：`data/tribes/initialization/barbarians/init.lua`（29 行）只返回部落基本信息 `{name="barbarians", descname, tooltip, icon, script=修改后的 units.lua, starting_conditions={8 个起始条件脚本路径}}`；真正的描述在 `units.lua`（2,702 行）通过 `wl.Descriptions():new_tribe{...}` 定义动画/精灵表、`bridge_height`、`collectors_points_table`、`roads` 贴图、`resource_indicators`、`wares_order`（每列一个子表，每项 `{name, default_target_quantity, preciousness, helptexts}`，既声明该部落使用了哪些货物，也给出 AI 与 UI 用的珍贵度/目标库存）、工人/建筑列表等。建筑 `init.lua` 示例（`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua:5-67`）调用 `wl.Descriptions():new_productionsite_type{name, descname, icon, size, buildcost, return_on_dismantle, animation_directory, animations, spritesheets, aihints, working_positions={barbarians_lumberjack=1}, programs={main={descname, actions={...}}}, out_of_resource_notification={title,heading,message,productivity_threshold=60}}`，`register.lua` 仅一行 `return { barbarians_lumberjacks_hut = {} }`。地形示例见 §3（`data/world/terrains/desert/beach/init.lua`）。工人同理：`data/tribes/workers/barbarians/<name>/init.lua` 定义 `new_worker_type`/`new_carrier_type`/`new_soldier_type` 等，含 `programs`、`buildcost`、`experience`、`animation_directory` 等；`LuaDescriptions` 的 `new_worker_type` 等入口在 `src/scripting/lua_root.cc:831-935`。
- **资源/造物数据**：`data/world/resources/<res>/init.lua` 调 `new_resource_type`（`lua_root.cc:823-826` 注释指向该目录），字段含 `max_amount`、`is` 等；`data/world/critters/<name>/init.lua` 调 `new_critter_type`，含 `programs`（`walk` 等）、`bob` 动画；`data/world/immovables/<kind>/.../init.lua` 调 `new_immovable_type`，含 `programs`（树木的 `grow` 等）与 `attributes_needed/collected/created`（`TerrainDescription`、`ImmovableDescr` 中的属性集合驱动工人/生产建筑能否采集/种植）。`data/world/init.lua`（601 行）是**编辑器专用**的世界实体加载入口：头部注释写明“World initialization for the editor. All world entities are loaded via this file. In a game, world entities are loaded on demand using their register.lua files”，它返回 `{critters, immovables, resources, terrains}` 四个表，为编辑器“放置地形/不可动物/动物”工具定义分类（每个分类 `{name, descname, picture, items_per_row, items}`）；游戏内世界实体仍走 `register.lua` 按需加载。`data/world/map_generation.lua`（725 行）为随机地图生成器提供 `greenland` 等主题的重量/地形/造物/资源配置（§3）。
- **Add-on / Mod 系统**（`src/logic/addons.h`、`addons.cc`、`mutable_addon.cc`，以及 `doc/sphinx/source/add-ons.rst`）：`AddOnCategory` 包括 `kWorld, kTribes, kScript, kMaps, kCampaign, kUI, kUIPlugin`（精确列表见 `addons.h:37-58`；`kAddOnCategories` 表在 `addons.cc:46+` 给出每类 `internal_name/descname/icon/network_relevant`）；`AddOnInfo` 字段含 `internal_name, name, description, author, version, category, sync_safe`（默认 false，`addons.h:117`）、`requires`、`min_game_version` 等。生命周期：
  1. 发现/启用：add-on 目录下读 `addon` 元数据与 `icon.png`（`kAddOnMainFile/kAddOnIconFile`）；`AddOns::g_addons` 是全局已启用列表。
  2. `preload.lua`：`Descriptions` 构造时最先对所有 World/Tribes add-on 跑 `preload.lua`（可在 `descriptions.cc:81-95` 确认），用于在注册目录前修改 Lua 环境/定义辅助函数。
  3. `register_directory`：`Descriptions` 构造时对每个启用的 World/Tribes add-on 调 `register_directory(kAddOnDir/<name>, g_fs, {kWorldAddon/kTribeAddon, internal_name})`（`descriptions.cc:96-110`），覆盖规则 `__skip_if_exists/__replace_if_exists`（§7）。
  4. `postload.lua`：`EditorGameBase::postload_addons()` 对每个启用的 World/Tribes add-on 执行 `addons/<name>/postload.lua`（`src/logic/editor_game_base.cc:305-328`），其中可调 `wl.Descriptions():modify_unit(type, name, property..., value...)` 修改已有描述（`lua_root.cc:942+` RST 文档明确仅限 tribes/world add-on 的 postload.lua）。
  5. 其他类别：`kScript` add-on 在非场景开局时，`Game::run()` 为每个启用的 script add-on 入队 `CmdLuaScript(gametime+1, "addons/<name>/init.lua")`（`game.cc:707-716`）；`kUI`/`kUIPlugin` 的 `init.lua` 在 `EditorGameBase::set_ibase()` 时通过 `lua().run_script(kAddOnDir + "/" + name + "/init.lua")` 加载（`editor_game_base.cc:208-215`）；`kMaps` 提供额外地图（`AddOn_Maps`）。
  6. 网络/回放安全：`Game::run()` 遍历 `enabled_addons()` 与 `AddOns::g_addons`，若任一启用的 add-on `!sync_safe` 则 `set_write_replay(false)`（注释：因为 `enabled_addons()` 不包含某些 starting condition/win condition 类 add-on，故还要查全局表，`game.cc:620-640`）；场景本身也 `set_write_replay(false)`（647-649）。读档时 `GamePreloadPacket` 记录 `required_addons`（名+版本），`GameLoader::load_game()` 只启用这些并校验是否安装（`game_loader.cc:78-105`）；版本不符仅警告“可能兼容但不保证”。
  7. 作弊/网络说明：`kAddOnCategories.at(category).network_relevant` 用于“未启用的非网络相关 add-on”提示（`gameclient.cc:1180-1205` 附近，`addons.cc:307`）。测试用 `src/logic/mutable_addon.cc`/`MutableAddOn` 可临时改写 metadata（`force_sync_safe_`、`category` 等）。
- **`utils/` 与外部管线**：`utils/syncstream/` 提供同步流文本化；`utils/` 还有代码格式、翻译、打包、代码检查脚本（大量 `.py`/`.sh`，未逐一精读）；CI 见 `.github/workflows/build*.yaml`。`.tx/` 为 Transifex 配置，`data/i18n/` 存放 `.po` 与 `tribes.pot` 等（本报告忽略翻译正文）。

## 10. 表现层与交互/网络

### 10.1 渲染与模拟解耦

- 模拟对象只暴露 `draw(const EditorGameBase&, const InfoToDraw&, const Vector2f& field_on_dst, const Coords& coords, float scale, RenderTarget* dst)`（`Bob::draw`，`bob.h:252-257`；`Flag::draw`、`ConstructionSite::draw` 等），不直接接触 OpenGL；`MapView` 在 UI 线程的 `do_draw()` 中调用 `game_renderer.cc` 的 `draw_terrain()`（`src/graphic/game_renderer.cc:53-105`），把地形、dither/高度热力图、工作区、网格、道路分别构造 `RenderQueue::Item` 入队：`i.program_id = kTerrainBase / kTerrainDitherOrHeightHeatMap / kTerrainWorkarea / kTerrainGrid / kTerrainRoad`，`RenderQueue::instance().enqueue(i)`；`Graphic::refresh()` 时 `RenderQueue::draw()` 统一提交 GL。`RenderQueue` 字段：`Program` 枚举（`kTerrainBase, kTerrainDitherOrHeightHeatMap, kTerrainWorkarea, kTerrainGrid, kTerrainRoad, kBlit, kRect, kLine, kHighestProgramId`）、`Item{int program_id; float z_value; uint64_t key; BlendMode blend_mode; BlitArguments/ TerrainArguments/ RectArguments/ LineArguments}`（逻辑 union，非真 union 因含非 POD 类型，注释“on purpose not done with OOP so that the queue is more cache friendly”，`render_queue.h:129-160`）、两个 vector `opaque_items_`/`blended_items_`、各 GL program 成员 `terrain_program_/dither_program_/workarea_program_/grid_program_/road_program_`（`render_queue.h:180-195`）。`enqueue()` 给每项分配递增 `next_z_`；`draw()` 排序后先不透明（front-to-back，忽略 z，可合并 draw call）再透明（严格 z 序 back-to-front）。小地图 `minimap_renderer.h` 提供 `MiniMapLayer` 位掩码（`Terrain=1<<0, Owner=1<<1, Flag=1<<2, Road=1<<3, Building=1<<4, Zoom2=1<<5, ViewWindow=1<<6, StartingPositions=1<<7, Ship=1<<8, Traffic=1<<9, Artifacts=1<<10, Attack=1<<11`）、`draw_minimap/draw_minimap_static(rows_drawn)/draw_minimap_final` 增量绘制。
- 动画按真实时间：`MapView` 注释说明“Animations always happen in real-time, not in gametime. Therefore they are also not affected by pause.”（`src/ui/wui/mapview.h:100-103` 附近）；地图滚动/缩放用 `SmoothstepInterpolator` 与 102 个关键帧的 `Plan`（`kNumKeyFrames=102`, `kShortAnimationMs=500.f`, `kLongAnimationMs=1500.f`，`src/ui/wui/mapview.cc:24-44`）。
- UI 体系：`Panel`（位置/标志/子面板 `child_`/兄弟 `next_`/`parent_`/`modal_`；`pf_logic_think` 等标志）→ `Window`/`UniqueWindow`（窗口注册与复用）、按钮/下拉/滚动条/列表/文本框等 `src/ui/basic/*`；游戏内 `InteractiveBase` → `InteractivePlayer`/`InteractiveSpectator`/`InteractiveGameBase`，`src/ui/wui/*`（`mapview`, `minimap`, `info_panel`, `toolbar`, `encyclopedia_window`, `debugconsole`）；`src/ui/game/*` 是建筑窗口/仓库面板/训练/士兵/经济选项/市场/舰队/统计/贸易等；`src/ui/editor/*` 编辑器工具；`src/ui/fsmenu/*` 主菜单与多人游戏大厅。建筑窗口/EconomyOptionsWindow 等通过 Notifications 订阅模型变化按需刷新（如 `EconomyOptionsWindow` 订阅 `NoteEconomyProfile`，`economy_options_window.cc:150`），不在每帧重读全模型。
- 交互→模拟的入口：`InteractiveBase::finish_build_road()` 把 `road_building_mode_->path` 包装为 `Path` 交给 `g->send_player_build_road(player, path)`（`interactive_base.cc:1376-1445`）；建筑放置由 `InteractivePlayer`/`fieldaction.cc` 调 `game->send_player_build_building(...)`（`src/ui/game/fieldaction.cc:1029`）；拆除/开工/输入上限等均对应 `Game::send_player_*` → `PlayerCommand`。这些 `send_player_*` 只做参数校验与构造命令，不碰模拟世界。
- 调试工具：`DebugConsole`（`src/ui/wui/debugconsole.cc`）可直接在 Lua 中执行字符串——文档 `implementation.rst` 警告这只在本地执行、可能改变游戏状态因而造成网络 desync；`website/` 工具链（如 `create_spritesheet.cc`、`syncstream` 解码脚本）和 `src/website/website_common.cc` 利用同一 `Game`/`Descriptions` 代码离线生成维基/图集。

### 10.2 网络架构与同步协议

- **传输层**：`NetHost`/`NetClient` 基于 Asio 异步 socket，收发各在独立 `asio_thread_`（`src/network/nethost.cc:199`、`bufferedconnection.cc:353-380`）；`BufferedConnection` 做分包/缓冲；`NetHostProxy/NetClientProxy` 把网络对象与 `GameHost/GameClient` 解耦（`nethostproxy.cc`、`netclientproxy.cc`）；`internet_gaming.cc` 处理游戏大厅（用户注册/登录、房间、地图/模组同步、中继）；`network_lan_promotion.cc` 做局域网广播发现。协议常量与逐包注释在 `src/network/network_protocol.h`（`NETCMD_PLAYERCOMMAND=3`、`NETCMD_SYNCREQUEST=15`、`NETCMD_SYNCREPORT=20`、`NETCMD_INFO_DESYNC=22`、`NETCMD_TIME`、`NETCMD_WAIT` 等）。
- **时间与锁步**：主机用 `pseudo_networktime`（本地提前推进的“拟提交时间”）与 `committed_networktime`（已广播给客户端的网络时间）（`gamehost.cc:294-313`）。每帧/定时：按 `networkspeed` 增量推进 pseudo；若 pseudo != committed 则广播 `NETCMD_TIME(pseudo)` 并把 committed 设到 pseudo 附近；收到客户端时间报告后通过 `committed_network_time(time)` 协调（`gamehost.cc:617-720, 1914-1925`）。玩家命令到达主机后：`pc->set_duetime(d->committed_networktime + Duration(1))`，打包 `NETCMD_PLAYERCOMMAND` 广播（含时间与序列化命令），并 `committed_network_time(committed + 1)`（`gamehost.cc:705-725`）。客户端 `handle_playercommand(packet)`：读 time、`PlayerCommand::deserialize(packet)`、`plcmd.set_duetime(time)`、`game->enqueue_command(&plcmd)`、`d->time.receive(time)`（`gameclient.cc:1123-1136`）。客户端本地时间由 `NetworkTime::think(speed)` 推进，但 `receive(ntime)` 更新 `networktime_` 并保证 `time_` 不超过收到的网络时间（“we never advance simulation past the received network time”；`network.h:96-113`），带有 `latency_` 估计与弹性追赶；这样客户端在主机广播新时间前可以稍等（由 `NETCMD_WAIT/TIME` 握手处理背压）。
- **同步报告流程（精读 `gamehost.cc:2105-2189` 与 `gameclient.cc:1138-1147, 1218-1228`）**：
  1. 主机 `request_sync_reports()`：设 `syncreport_pending=true; syncreport_arrived=false; syncreport_time = committed_networktime + Duration(1)`；对本地 `game->report_sync_request()` 与 `game->enqueue_command(new CmdNetCheckSync(syncreport_time, [this]{ sync_report_callback(); }))`；向所有客户端广播 `NETCMD_SYNCREQUEST(syncreport_time)` 并 `committed_network_time(syncreport_time)`。`report_sync_request()` 使同步流记录“请求点”标记（`Game::report_sync_request()` 的实现位于 `game.cc`，写入 `.wss`/excerpt，供离线对照）。
  2. 客户端 `handle_syncrequest(packet)`：读 `time`、`d->time.receive(time)`、`game->enqueue_command(new CmdNetCheckSync(time, [this]{ sync_report_callback(); }))`、`game->report_sync_request()`。
  3. 到 `syncreport_time` 时，`CmdNetCheckSync::execute()` 仅调 `callback_()`（`src/commands/cmd_net_check_sync.cc:27-29`）。主机 `sync_report_callback()` 断言 `game.get_gametime() == syncreport_time`，取 `d->syncreport = game->get_sync_hash()`，`syncreport_arrived = true`，调用 `check_sync_reports()`；客户端回调则把 MD5 装 `NETCMD_SYNCREPORT(time, hash)` 发给主机。
  4. 主机 `check_sync_reports()`：若 `!syncreport_arrived` 或还有已连接客户端未报告则返回；全部到齐后逐个比较 `client.syncreport != d->syncreport`：不等则 `log_err("[Host]: lost synchronization with client %u at time %u! ...")`、`d->game->save_syncstream(true)`、`d->game->report_desync(i)`（写 `.wse` 摘要）、广播 `NETCMD_INFO_DESYNC`、`disconnect_client(i, "CLIENT_DESYNCED")`、置 `d->networkspeed=0` 并广播实际速度 0 暂停游戏（`gamehost.cc:2136-2180`）。客户端 `handle_desync()`：`save_syncstream(true)` 并 `report_desync(-1)` 保存诊断数据，但不主动断开（`gameclient.cc:1218-1228`；`network_protocol.h:342-350` 说明这是为了收集调试数据，是否继续由主机决定）。
- **确定性要求与边界**：所有影响模拟的输入都必须经由 `PlayerCommand` 广播/排序、经 `CmdQueue` 执行并写同步流；`MapObjectSaver` 序列化命令参数时对象引用在存档内重编号，而网络 `PlayerCommand::serialize` 使用对象 `Serial`（世界内全局序列号，各端一致）。`sync_safe=false` 的 add-on、场景、调试控制台直接执行 Lua、以及任何非命令副作用（如 UI 直接调 `player->build_flag` 的编辑器路径）都会破坏该前提。日志中 `[sync] Reset` 表示 `sync_reset()`（读档或新局）。
- **多人设置的“主机权威”**：主机接收客户端命令后统一赋 duetime/cmdserial 并广播（`gamehost.cc:705-725` 附近 `NETCMD_PLAYERCOMMAND` 的广播逻辑；客户端 `SinglePlayer` 的 `send_player_command` 不直接入队而是发给主机）；客户端的 `GameClient` 作为 `GameController`（`GameType::kNetClient`）在 `think()` 中驱动 `NetworkTime` 并接收命令；主机侧也运行 `GameHost` 控制器。`NetHost/NetClient` 与 `GameHost/GameClient` 通过 proxy 与参与者列表（`participantlist.cc`）管理连接/掉线/重连/踢人/聊天（`network_gaming_messages.cc` 是错误码本地化文案表）。
- **回放与网络的关系**：回放不是“录屏”，而是“初始存档 + 玩家命令日志 + 周期 MD5”（§9.2）；网络时如果主机开了 `writesyncstream_`，还会写 `.wss` 同步流文件，desync 时转为 `.wse`，用 `utils/syncstream/*.py` 对比两端事件流即可定位第一个分歧事件（例如某条 `kProcessRequests` 的 target serial 不同）。这是 Widelands 相比纯 lockstep 游戏额外做的诊断工程。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 分组：Must（决定“像不像 Settlers 式/世界模拟的经济与调度”）、Should（显著提升工程性）、Nice（按需）。每条：机制 — 为什么 — 落地要点（数据结构/伪代码）— 来源锚点 — 适配代价。若自研目标是 WorldBox 式“上帝视角世界模拟”而非 RTS，请优先读每条的“可裁剪部分”。

### Must

1. **统一延迟任务时间轮 + 命令模式（`CmdQueue` + `Command` 层次）**
   - 为什么：把生产步骤、搬运、AI、经济平衡、Lua 脚本定时全部收敛到一个按 gametime 排序的可存档队列，天然得到“确定性顺序 + 可回放 + 可暂停/变速 + 无每帧全量遍历”。
   - 落地要点：`vector<priority_queue<Item>> buckets(65536)`，`idx = due % 65536`；`Item{due, category, serial, cmd*}` 全序；`run_queue(interval, gametime)` 逐毫秒弹出到期项；`Command`/`GameLogicCommand`（可存档/进同步流）/`PlayerCommand`（可网络/回放，带 `sender, cmdserial`）三层；实体用 `schedule_act(tdelta)` 入队。
   - 来源：`src/commands/cmd_queue.h:28-96`、`cmd_queue.cc:73-129`、`command.h:43-122`、`src/logic/map_objects/map_object.cc:540-551`。
   - 适配代价：低（~300 行 C++/C#/Rust/Go 即可）；注意：时间轮槽数须 ≥ 最大延迟或做二级轮；1 ms 步进在超长延迟下也可改为按“下一到期事件”跳步（WorldBox 式慢节奏可改为 100 ms 粒度）。

2. **需求/供给/传输三段式物流（`Economy`/`Request`/`Supply`/`Transfer`）**
   - 为什么：把“谁缺什么、谁有、怎么送”从个体行为中剥离，个体只执行一条 `Transfer` 路线；新建筑只需声明 `Request` 或 `Supply` 即可接入全图物流，经济算法可独立优化/测试。
   - 落地要点：`Request{target, type, index, count, priority, transfers[]}`；`Supply` 接口 `get_position/is_active/has_storage/nr_supplies/launch_*`；每 200 ms 定时命令：`process_requests`（对每个 open request 找最佳 supply，算 priority 入堆）→ 弹出 `start_transfer` → `handle_active_supplies`（散货归仓）→ `check_imports`（本地替代）。`Transfer{request, destination, ware|worker, Route}` 随携带者推进 `get_next_step()`。
   - 来源：`src/economy/economy.cc:739-989,1162-1367`、`request.h:54-164`、`supply.h:35-112`、`transfer.h:36-120`。
   - 适配代价：中（主要工作是设计“节点图”和“运输者执行 Transfer”）。

3. **旗-路图路由 + 节点内嵌寻路状态（`RoutingNode`/`Router`/`RouteAStar`）**
   - 为什么：物流寻路只发生在稀疏的旗/港口图上，节点数远小于地图格；状态内嵌节点 + `cycle` 时间戳 + `CookiePriorityQueue` decrease-key 几乎零分配，适合每 200 ms 一次的大批量匹配。
   - 落地要点：`RoutingNode{cycle[2], cookie[2], realcost[2], backlink[2], estimate[2]}`；`Router{cycle, reset}`；`RouteAStar<Estimator>` 模板（`AStarEstimator` 用直线距离×单位代价，`AStarZeroEstimator` 为 Dijkstra）；`Flag::get_neighbours` 边权 = 道路时间 × (1 + 两端旗拥堵/2)；港口通过 `PortDock::add_neighbours` 接入。
   - 来源：`src/economy/routing_node.h:58-106`、`routeastar.h:102-197`、`router.cc:31-137`、`flag.cc:282-320`。
   - 适配代价：低-中；注意“一个经济同时只能跑一个 RouteAStar”（状态内嵌），多线程需拷贝状态或改为外部表。

4. **数据驱动的实体/建筑/程序 DSL + 懒加载注册表**
   - 为什么：内容增长不拖垮引擎；Widelands 用 5 个部落、数百建筑/工人/货物全靠 Lua 表+动作字符串，C++ 只认“动作类型”集合；懒加载让菜单/编辑器秒开。
   - 落地要点：`register.lua` 返回 `{name -> attributes}`；`DescriptionManager` 只登记 `(name, init.lua 路径, attributes, caller)`；首次用到才执行 `init.lua`（检测循环依赖、防重复）；`new_*_type` 统一入口；生产/工人 `programs` 解析成动作对象并进行静态校验（产出必须在 outputs 中）；Mod 用 `preload.lua/postload.lua` + `__replace_if_exists`。
   - 来源：`src/logic/map_objects/description_manager.h:37-141`、`description_manager.cc:74-200`、`src/scripting/lua_root.cc:820-940`、`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua`、`production_program.cc:447-450,746-800,1231-1410`。
   - 适配代价：中-高（需同时做校验器、热重载/存档兼容策略）；WorldBox-like 可先用 JSON + 数据校验脚本实现 80%。

5. **目标库存 + 仓储策略 + 经济区（districts）驱动的宏观决策**
   - 为什么：玩家/上帝只需设置少量旋钮（目标库存、优先/不存/清空、区划），复杂生产链自动按库存缺口与距离调整；同一 `needs_ware_or_worker` 同时服务生产程序与 AI。
   - 落地要点：每经济每物资 `TargetQuantity{permanent, last_modified}`；每仓库每物资 `StockPolicy`；多源 Dijkstra 把每个节点归到最近仓库区；`needs_ware_or_worker(id, flag)` 按 `target_district = ceil(target_global / nr_districts)` 同时看本区与全局库存；跨区 import 门限 `kTryImportThreshold=8`；已有跨区 transfer 仅节省 ≥10800 且 ≥旧成本 1/4 才替换。
   - 来源：`src/economy/economy.cc:513-591,1252-1367`、`economy.h:96-110`、`warehouse.h:100-128`。
   - 适配代价：中。

6. **确定性基础设施：逻辑 RNG + SyncEntry 同步流 + 命令日志回放 + 周期 MD5**
   - 为什么：回放、多人、回归测试三用一体；不需要预测/回滚，只要所有状态变化可重放且有一致性校验。Widelands 把“非命令路径的状态变化”（如 `process_requests` 批量匹配）也写入同步流，这对排查 desync 极有价值。
   - 落地要点：`logic_rand()` 唯一随机入口并写 `kRandom + 值`；种子写 `kRandomSeed`；为每类批量/非队列副作用定义一个 `SyncEntry`（类型+参数）；同步流滚动 32 段摘要；每 200 ms/按需记 MD5；回放文件 = 初始快照 + RNG 状态 + 命令日志（含 duetime/cmdserial）+ 周期 MD5。
   - 来源：`src/logic/game.h:67-107,477-509`、`game.cc:147-203,976-1032`、`replay.cc:53-268`。
   - 适配代价：中（需要长期纪律与 code review 清单）。

### Should

7. **双线程（UI/渲染 vs 逻辑）+ 粗粒度帧锁 + 可重入锁借用 + 死锁自检**
   - 为什么：逻辑长帧不冻结 UI，UI 重绘/输入不阻塞模拟；`MutexLock` 的 `try_lock` 轮询 + `stay_responsive` 回调 + 借用表 + 双线程死锁检测，是 C++ 手写并发里少见的“可运维”设计。
   - 落地要点：命名锁枚举；每锁 `recursive_mutex` + owner/waiters 元数据；初始化线程等锁时执行 `stay_responsive_`（重绘“请稍候”）；`NoteThreadSafeFunction(fn, wait)` 跨线程调用并登记 `{inner, outer}` 借用；固定加锁顺序（如 `kObjects → kLua`）写入文档与 debug 断言；逻辑线程每帧 `kLogicFrame`。
   - 来源：`src/base/mutex.h:34-72`、`multithreading.h:40-101`、`multithreading.cc:107-162,220-478`、`src/ui/basic/panel.cc:200-240,363-490`。
   - 适配代价：高（不建议小团队在首个原型阶段照搬；可先单线程 + 帧预算，等确有卡顿再上）。

8. **Bob 任务栈 + 异步信号状态机（可存档的实体行为）**
   - 为什么：比行为树更贴合“可被抢占的物理动作”，而且每层 `State` 可序列化、每步由 `CmdAct` 驱动（无需每帧 update）；信号“立即簿记 + 异步顶层处理”让“路被拆/建筑被毁/位置改变”等外部事件安全打断任务。
   - 落地要点：`Task{update, signal_immediate, pop, unique}`；`stack_` 为 `vector<State>` 并预留；`update` 必须重新调度/弹栈/发信号；`send_signal` 两段式；`actid_` 过滤过期 `CmdAct`；`schedule_act` 用 10/50 ms 等短延迟控制响应速度。
   - 来源：`src/logic/map_objects/bob.h:77-211`、`bob.cc:153-360`、`worker_tasks/dropoff.cc`、`worker_tasks/carrier_road.cc`。
   - 适配代价：中；WorldBox-like 的生物/工人可只保留“idle/move/gather/build/flee”几个任务，子任务用 push/pop 组合。

9. **两遍派生地形能力缓存 + 局部重算（`NodeCaps`/`Field.caps`）**
   - 为什么：把“可走/可建/可挖/港口/是否阻塞连通”的昂贵判定预计算成每节点 1–2 字节，仅地形/高度/建筑变化时重算两跳范围；适合 WorldBox 式高频放置/破坏。
   - 落地要点：`Field.caps/max_caps`；Pass 1 看 6 个三角形与节点上的 immovable；Pass 2 看右下邻居可建旗、`calc_buildsize`、BIG 邻接检查、`is_cycle_connected`、坡度/高差阈值、矿/港规则；`recalc_for_field_area(radius 2)`。
   - 来源：`src/logic/map.cc:178-201,1438-1725`、`nodecaps.h:24-60`。
   - 适配代价：低（规则可换成自己的世界规则）。

10. **AI 固定任务池 + 分片抽查 + 数据化提示 + 离线参数**
    - 为什么：避免每帧全图思考；用 `aihints` 把“这栋楼需要水/是扩张型/是船厂/基础数量”写成数据，AI 规则不硬编码建筑名；最近 20 年积累的调参使用独立参数文件（.wai）与适应度评估，可离线进化。
    - 落地要点：`SchedulerTask{id, due_time, priority, call_count, total_exec_time_ms, max_exec_time_ms}`；`taskPool` 按到期排序；每帧最多 `kMaxJobs=4`；延迟大时 `sqrt(delay/400)` 补跑；每任务只抽查 N 个实体；`BuildingHints` 字段（`basic_amount, prohibited_till, forced_after, needs_water, is_space_consumer, is_expansion_type, is_fighting_type, is_mountain_conqueror, requires_supporters, is_shipyard, supports_seafaring, ai_limit[3]`）；`AiPersistentState` 存 `magic_numbers[]` 等，`ManagementData::review()` 产出标量 score。
    - 来源：`src/ai/defaultai.cc:232-580`、`defaultai.h:158-190`、`ai_hints.h:30-104`、`ai_help_structs.cc:540-600`、`ai_dna_handler.cc`。
    - 适配代价：低-中；离线遗传调参只建议作为“参数搜索框架”，不要依赖其旧神经实现。

11. **zip 归档 + 分 packet 版本化存档 + 对象序号重映射**
    - 为什么：每子系统独立读写/升级，问题可定位到具体 packet；对象引用用“文件序号”而非地址/全局 serial，读档时两阶段（建空对象 → `load_pointers`）恢复引用。
    - 落地要点：每个 packet 写 `u16 version`；加载器按固定顺序读并校验版本；`MapObjectSaver` 的 `map<MapObject*, {fileserial, registered, saved}>`；读侧 `MapObjectLoader` 提供 `mol.get<T>(serial)`；保存前写备份，失败恢复。
    - 来源：`src/game_io/game_saver.cc:44-108`、`game_loader.cc:64-180`、`map_io/map_saver.cc:74-300`、`map_object_saver.h:30-90`、`generic_save_handler.cc:28-205`。
    - 适配代价：低-中。

12. **渲染侧延迟队列（`RenderQueue`）+ 分层小地图**
    - 为什么：大规模精灵/地形场景下，把绘制按 `program/z/不透明` 排序批处理能极大减少 draw call 与状态切换；逻辑与渲染完全解耦（只传位置/动画时间/可见区域）。
    - 落地要点：`Item{program_id, z, key, blend, args}`；`opaque_items_`/`blended_items_` 两个向量；`enqueue` 递增 z；`draw()` 排序后按程序合并；地形按三角形（d/r）与 64px 贴图；小地图用位掩码图层 + 增量行绘制。
    - 来源：`src/graphic/render_queue.h:40-197`、`game_renderer.cc:53-105`、`minimap_renderer.h:30-100`。
    - 适配代价：中（GPU 2D 批处理可用引擎现成 renderer 替代，保留“排序+批处理”思想即可）。

### Nice

13. **旗拥堵权重 + 道路钱包升降级**：用很小状态模拟“运输投资与维护”——`wallet += 2*(carriers+1)*(4*queue+steps)`，超 900 升级（扣 600）、每秒扣 `carriers`、负值降级（`flag.cc:282-320`；`road.cc:457-524`）。
14. **经济区 + 军事影响场**：`district_center_` 与 `Player::Field::military_influence` 提供“局部经济/边界推进”的低成本抽象（`economy.cc:1252-1283`；`player.h:222-233`）。
15. **建筑设置对象（`BuildingSettings` 子类）**：`ProductionsiteSettings/MilitarysiteSettings/TrainingsiteSettings/WarehouseSettings/MarketSettings` 统一承载输入上限、优先级、停开、驻军、库存策略，并可 `save/read`（`building_settings.h:42-131`）；UI/存档/AI 共用。
16. **Lua 协程定时脚本（`run/sleep/wake_me`）**：脚本能像同步顺序代码一样写“等 3 秒再检查”，由 `CmdLuaCoroutine` 进入命令队列并随存档保存（`data/scripting/coroutine.lua`；`lua_coroutine.cc`）；适合战役、任务、随机事件导演。
17. **离线 AI 参数进化框架（`AiDnaHandler` + `ManagementData::review`）**：只把“阈值参数外置 + 批量自对弈 + 适应度分数”思想拿去用，不要照搬其旧神经/曲线（`ai_help_structs.cc:540-800`；`ai_dna_handler.cc`）。
18. **Add-on 覆盖策略（`__skip_if_exists/__replace_if_exists` + `modify_unit`）**：允许 Mod 只改一个属性而不复制整个文件；代价是加载时需做依赖与冲突检测（`description_manager.cc:132-210`；`lua_root.cc:942+`）。

## 12. 避坑、失败教训与未竟之处

> 以下每条均来自源码中的真实注释/TODO/半成品或可直接验证的设计事实，给出锚点与触发条件。

1. **全局单一优先队列做命令调度——已被证明是瓶颈并被替换。** 源码注释：旧实现 `priority_queue` 按 execution_time/serial/type 排序“proved to be a performance bottleneck on big games”，改 65536 桶后“removed the bottleneck”；先试 `unordered_map` 却“grew beyond all limits when accessed with gametime”，退回 vector；代价是存档需遍历直到找不到新命令（`src/commands/cmd_queue.h:30-46`）。触发条件：命令数 O(万)/分钟的大地图或高频定时事件。迁移建议：一开始就用分桶/分层时间轮；不要用 `unordered_map<gametime, ...>`。
2. **粗粒度 `kObjects` 锁与固定锁序是死锁雷区。** `Panel::do_run` TODO：“overbroad locking. Should be refined, but that needs a lot of hunting down problems”，并说明 Lua 插件定时器在 UI 线程运行后，所有 Lua 入口必须先 `kObjects` 后 `kLua`，否则死锁（`src/ui/basic/panel.cc:427-432`）；`LuaCoroutine::resume()` 与 `GenericSaveHandler::save()` 都靠这条隐式顺序（`lua_coroutine.cc:71-73`；`generic_save_handler.cc:117-120`）。触发条件：任何逻辑线程持有 `kLua` 时回调 UI、保存与 Lua 计时并发、新增锁不登记到顺序表。迁移建议：文档化锁层级 + debug 断言；或改为单线程 + 消息泵。
3. **经济分裂是延迟的“最终一致”。** `Economy` 注释：拆路后两旗“always in same economy but not always connected”，因此“most code operates on the assumption that they are, with fallbacks for when they aren't”（`src/economy/economy.h:73-82`）；真正检查在 `balance()` 的 `check_splits()`（`economy.cc:156-220,1370-1380`）。触发条件：大规模拆路/建筑被毁后、下一轮 balance timer 之前调用 `find_route`/`recalc_districts` 之外的连通性假设；`recalc_districts()` 注释明确“Do not call when pending splits/merges may exist”（`economy.cc:1251`）。迁移时要么同步维护连通分量，要么所有查询返回“可能不连通”的 fallback。
4. **魔法阈值硬编码且随玩法漂移。** `kTryImportThreshold=8`、`kTryOtherSupplyThreshold=12`、`kSupplyReplacementMinSaving=12*1800/2=10800`、`kSupplyReplacementRatio=4`、`kRoadAnimalPrice=600`、`kRoadMaxWallet=1500`、`kBlacklistDurationAfterEvict=18000`、`kMaxTransferPriority=16` 等散落各处；TODO：“Should be dynamic and use cost instead. We should store the route cost for each flag in recalc_districts()…”（`economy.cc:1285-1295`）。触发条件：不同移动速度/地图尺度/Mod 单位。迁移建议：集中成可配置表并按地图尺度/速度缩放，最好用真实路线代价而非直线距离。
5. **AI 每次建设/修路后重算整片可建区域。** `defaultai.h:61-70` 的 TODO 列表直言：“currently the whole buildable area owned by defaultAI is rechecked after construction of a building or a road. Instead it would be better to write down the changed coordinates and only check those and surrounding ones”；同段还指出军事建筑检查“checks the whole visible area for enemy area, but it would already be enough, if it checks the outer circle ring”。触发条件：AI 领地大、频繁建设（也是 AI 拖慢逻辑帧的主因[推断]）。迁移建议：脏区块/增量更新 + 抽样。
6. **AI“训练/基因组”是遗留实验，不要当现代 AI 架构。** `MagicNumbersSize=200, kNeuronPoolSize=80, kFNeuronPoolSize=60`（`player.h:170-174`）与 `neuron_curves`、crossover/mutate（`ai_help_structs.cc:428-800`）是早期遗传调参；`kManagementUpdate` 注释“used for training the AI, so it should be usually disabled”（`defaultai.cc:518-538`）；`AiDnaHandler` 的输出注释指向已过时的 wiki 页面（`ai_dna_handler.cc:120`）。触发条件：想复刻“神经网络 AI”时。迁移建议：只借用“参数外置 + 离线评估+选择”的框架，不照搬其网络/曲线实现。
7. **`training_wheels`（新手引导目标）自 v1.0 起被 `#if 0` 整体屏蔽。** `game.cc` 有至少 10 处 `#if 0  // TODO(Nordfriese): Re-add training wheels code after v1.0`（`game.cc:110,274,461,510,548,652,660,727,786` 等），`src/logic/training_wheels.cc:19` 同样 `#if 0`。触发条件：把 `TrainingWheels` 当作现有特性或复用其代码。迁移建议：不要把它当可用子系统；引导/任务系统直接设计成 Lua 协程（Widelands 的 `data/scripting/objective_utils.lua` 与 win_conditions 才是活的路径）。
8. **存档/自动保存时机依赖帧率与机器速度。** `Game::think()` 的 TODO：“it depends on the speed of the computer and the fps if and when the game is saved - this is very bad for scenarios and even worse for the regression suite (which relies on the timings of savings.)”（`src/logic/game.cc:878-881`）。回归测试因此不得不用 `stable_save()` 轮询 `last_save_gametime`（`test/scripting/stable_save.lua:6-38`）。触发条件：回放/测试中触发自动保存；迁移建议：把保存/自动保存做成固定 gametime 的 `GameLogicCommand` 或明确在帧边界检查。
9. **场景不可回放、非 `sync_safe` 的 add-on 禁用回放。** `Game::run()` 对 `StartGameType::kSinglePlayerScenario/kMultiPlayerScenario` 等直接 `set_write_replay(false)`（`game.cc:647-649`），并遍历所有启用 add-on，发现 `!sync_safe` 即关闭回放（`game.cc:620-640`）。触发条件：带场景脚本或 Mod 的对局无法用回放/同步哈希排错。迁移建议：Mod API 应显式要求“确定性边界”（禁止 UI/时间/随机副作用）并提供沙箱校验，而不是一刀切禁回放。
10. **整包 ERIS 持久化 Lua 状态很脆弱。** `MapScriptingPacket::read` 只接受 `packet_version >= 5 && <= kCurrentPacketVersion`，为损坏存档还要临时把 `SIGABRT` 转成异常（`map_scripting_packet.cc:78-110`）；`persistence.cc` 靠手写白名单 `kPersistentGlobals` 剔除 C 函数与 `wl` 模块（151-250）；`ReplayReader` 不接受旧版本（`replay.cc:76-79`）。触发条件：升级 Lua 侧 API/内建、改白名单、读旧档。迁移建议：限制可持久化脚本状态为“数据表 + 显式 `__persist` 白名单”，不要让脚本持有引擎对象引用；或把剧情状态全部放在命令/组件里。
11. **`RenderQueue` 的并行重叠矩形实验被放弃。** 注释：“I experimented with a linear algorithm to find all overlapping rectangle pairs (see bzr history), but it did not buy the performance I was hoping it would. So I abandoned this idea again.”（`render_queue.h:63-66`）；TODO 指出 UI/建筑/旗未按统一 z 层导致批处理机会流失与 z 层问题（72-77）。触发条件：想当然地在 CPU 端做复杂排序/并行批处理。迁移建议：先把资源打包进 atlas 并按 program/z 粗分，再测量。
12. **随机地图生成器的“均匀化”与简化算法。** 直方图均衡强制高度均匀分布（`map_generator.cc:385-423`）会让地图缺少自然的大尺度海拔趋势；“TODO(unknown): Check how the editor handles this…”（`map_generator.cc:118`）；玩家起点分配注释“This is a kinda dump algorithm … if you've got a better idea, feel free to fix it”（733-735）；“The heights can not be lower than water-Shallow — there will never be an ocean yet”（537）。触发条件：直接照搬制作多样地形。迁移建议：保留确定性种子与噪声组合框架，但改用 fBm/域扭曲/生态分区并保留海洋深度。
13. **`Field` 的“手工打包 + 友元大杂烩”与热路径耦合。** 注释：“TODO(unknown): This is all one evil hack :(”（`field.h:58`）、“view Field more as a plain old structure rather than a class”；`Button/Friend Map/Bob/BaseImmovable`、原子成员手动拷贝。触发条件：想加字段或做并发热更新；迁移建议：小地图用 SoA/SIMD 友好的独立数组，或至少把逻辑/渲染字段拆开。
14. **“经济定时器”不是线程——别被“多线程/剥离”误导。** 实测检索 `src/economy`、`src/logic` 内没有 `std::thread`（全库 `std::thread` 仅 `wlapplication.cc` 的逻辑线程与 `network` 的 Asio 线程）；经济、AI、寻路都在逻辑线程经 `CmdCallEconomyBalance`/`CmdAct` 串行执行（`economy.cc:723-736`；`game.cc:871-889`）。为什么会误以为“经济是独立线程”？因为 `Economy` 与 `Flag/Road` 是独立子系统且有定时平衡；但“剥离”是模块边界（economy 目录、`CmdCallEconomyBalance`）而非 OS 线程。迁移时若真要多线程经济，需要先解决“状态共享 + 确定性顺序 + 同步流”的冲突。
15. **`RoutingNode` 共用状态导致同时只能一个 `RouteAStar`。** 注释 `@warning It is currently impossible to have two RouteAStar instances running concurrently.`（`routeastar.h:66-67`）；`Router::mpf_cycle` 每经济一个。触发条件：想并行寻路/在 UI 线程同时调用经济寻路。迁移建议：把寻路状态放外部 map 或加锁/拷贝。
16. **`MapObject::schedule_act` 的断言与“旧 act 丢弃”依赖 `duetime >= gametime`。** `cmd_queue.cc:92` `assert(cmd->duetime() >= game_.get_gametime());`；`Game::do_send_player_command` 专门处理跨线程造成的过期 duetime（`game.cc:850-868`），但其他 `enqueue` 路径没有兜底。触发条件：异步线程直接构造命令入队。迁移建议：所有入队经统一入口检查/顺延。
17. **`TODO/FIXME` 统计：** `src` 非 third_party 的 `.cc/.h` 中 `TODO|FIXME|HACK|XXX` 计约 531 处（无 FIXME，基本为 TODO；最多：`src/ai/defaultai.cc` 25、`src/logic/game.cc` 17、`src/map_io/map_buildingdata_packet.cc` 16、`network/gamehost.cc` 13、`gameclient.cc` 13、`scripting/logic.cc` 12、`wlapplication.cc` 11、`editor/map_generator.cc` 10、`ui/game/buildingwindow.cc` 8）。这说明大中型历史代码中“已知未竟”大量存在，应把它们当作阅读线索而非可依赖特性。

**“不要照抄”清单（取舍对照）：**
- 要抄“命令队列 + 经济定时器”的**确定性串行模型**，不要抄“把经济放到独立线程”的幻想（后者要重做确定性/同步流）。
- 要抄“分桶时间轮”，不要抄“全局优先队列/`unordered_map` 按时间键”。
- 要抄“`register.lua` 懒加载 + 程序 DSL”，不要抄“整包 ERIS 持久化任意 Lua 堆”（版本兼容与安全成本高）。
- 要抄“AI 分片任务池 + aihints 数据化”，不要抄“每次建设全图重算”和“旧神经基因组”。
- 要抄“存档 packet 版本化 + 对象序号重映射 + 保存备份”，不要抄“把保存塞进 `think()` 末尾靠帧率触发”。
- 要抄“`RenderQueue` 按 program/不透明性排序批处理”，不要抄“CPU 端重叠矩形并行算法”。

## 13. 关键源码导读路径

> 每条 `path:line` 给出符号/看点；建议按顺序读；标记【全】表示本报告已用 Read 全文精读。

1. 【全】`src/commands/cmd_queue.h:28-96` 与 `cmd_queue.cc:73-129` — `kCommandQueueBucketSize=65536`、`CmdItem` 全序、`enqueue` 三类 serial、`run_queue` 逐毫秒推进与 `kRunQueue` 同步写入；文件头性能史注释。
2. 【全】`src/commands/command.h:43-122` — `Command`/`GameLogicCommand`/`PlayerCommand` 三层契约与 `cmdserial` 唯一性要求。
3. 【全】`src/economy/economy.h:57-110,261-305` — `Economy` 设计注释（延迟分裂、ware/worker 双经济）、`TargetQuantity`、字段表。
4. `src/economy/economy.cc:513-591,739-989,1162-1390` — `needs_ware_or_worker`、`find_best_supply`、`process_requests/balance_requestsupply`、`handle_active_supplies`、`recalc_districts`、`check_imports`、`balance`。
5. 【全】`src/economy/flag.h:67-242` + `flag.cc:282-320,443-479,711-801` — 旗字段/容量/边权/`add_ware`/`call_carrier`。
6. `src/economy/road.cc:155-245,457-524` + `src/economy/road.h:43-44` — `request_carrier`、`charge_wallet/pay_for_road` 钱包升降级。
7. 【全】`src/economy/request.h:54-164` + `request.cc:282-350,412-450` — `Request` 字段、`get_priority`、`get_normalized_transfer_priority`、`start_transfer`。
8. 【全】`src/economy/routing_node.h:58-106`、`routeastar.h:102-197`、`router.cc:31-137` — 节点内嵌寻路状态、`RouteAStar::push/step`、`AStarEstimator`。
9. 【全】`src/logic/field.h:55-303`、`nodecaps.h:24-60`、`pathfield.h:38-88` — `Field` 布局与 `static_assert`、`NodeCaps` 位、`Pathfield` 16 字节。
10. `src/logic/map.cc:178-201,1438-1725,2027-2148,2254-2410` — 能力两遍重算、`calc_cost` 公式、`findpath`。
11. `src/editor/map_generator.cc:201-425,430-590,591-845` — 噪声/直方图均衡、地形分类、资源/造物、起点。
12. 【全】`src/logic/map_objects/bob.h:77-211` + `bob.cc:153-360` — 任务栈/信号/调度不变量。
13. 【全】`src/logic/map_objects/tribes/worker_tasks/dropoff.cc:25-107`、`transfer.cc:32-231`、`carrier_road.cc:30-121` — 工人/搬运工任务实现。
14. `src/logic/map_objects/tribes/productionsite.cc:851-923,989-1185` + `production_program.cc:447-450,746-800,1231-1410,1998-2100` — 生产程序解释器、`consume/produce/return/construct`。
15. 【全】`src/logic/map_objects/tribes/constructionsite.h:54-164` + `constructionsite.cc:602-717` — 工地与建造步骤。
16. `src/logic/map_objects/tribes/warehouse.cc:1338-1408,1463-1510` — `can_create_worker/create_worker/plan_workers`。
17. `src/logic/map_objects/tribes/battle.cc:45-65,295-320` — 战斗随机公式与 `kBattle` 同步。
18. `src/ai/defaultai.cc:232-580` + `defaultai.h:155-190` + `ai_hints.h:30-104` — AI 节流、任务池、周期常量、`BuildingHints`。
19. 【全】`src/logic/replay.cc:53-268` + `src/logic/game.h:67-107,477-509` + `game.cc:147-203,976-1032` — 回放格式、同步流、MD5、`logic_rand`。
20. `src/network/gamehost.cc:2105-2188` + `gameclient.cc:1123-1228` + `network.h:85-113` — 同步报告、desync、`NetworkTime`。
21. `src/game_io/game_saver.cc:44-108` + `game_loader.cc:64-180` + `map_io/map_saver.cc:74-300` + `map_io/map_scripting_packet.cc:90-147` — 存档 packet 顺序与 Lua 持久化。
22. 【全】`src/logic/map_objects/description_manager.h:37-141` + `description_manager.cc:74-200` + `src/scripting/lua_root.cc:820-940` — 懒加载注册表与 Lua 描述 API。
23. 【全】`src/graphic/render_queue.h:40-197` + `game_renderer.cc:53-105` — 延迟渲染队列。
24. 【全】`src/base/mutex.h:34-72`、`multithreading.h:40-101`、`multithreading.cc:107-162,220-478`、`src/ui/basic/panel.cc:200-240,363-490` — 自定义锁/借用/死锁检测与双线程循环。
25. 【全】`data/scripting/coroutine.lua`、`data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua`、`register.lua`、`data/tribes/initialization/barbarians/init.lua`、`data/world/terrains/desert/beach/init.lua`、`test/scripting/stable_save.lua` — 数据驱动样例与测试夹具。
26. `regression_test.py:120-375,516-575` + `test/maps/lua_testsuite.wmf/scripting/*.lua` + `src/economy/test/test_routing.cc`、`test_road.cc`、`src/ai/test/test_ai.cc`、`test_ga.cc` — 测试与回归。

## 14. 局限与未验证项

- **未逐行精读的子系统**：`src/ui` 的大部分窗口/编辑器工具（83k 行中精读 `panel.cc`、`mapview.cc/h`、`interactive_base.cc` 片段与若干窗口局部）；`src/graphic` 的 OpenGL shader/字体/纹理图集实现（仅读 `render_queue.h`、`game_renderer.cc` 局部、`minimap_renderer.h`）；`src/network` 的完整协议状态机、NAT/代理与 `internet_gaming.cc`；`defaultai_warfare.cc` 与 `defaultai_seafaring.cc` 只读了开头与函数清单；`src/scripting` 多数 `lua_*.cc` 绑定（只精读 `lua_root.cc` 描述 API、`lua_coroutine.cc`、`persistence.cc` 片段）与 `lua_ui.cc`；`src/editor` 除 `map_generator.cc` 外未读；`src/sound`、`src/chat`、`src/notifications` 内部实现未读；`data/tribes` 只精读 barbarians 的初始化与样例建筑/地形，其他 4 个部落仅统计规模；`data/world/init.lua` 未全文读；`doc/sphinx` 只读 `geometry.rst`、`implementation.rst`；`utils/` 脚本未逐行读。相关结论基于结构抽样，需在原文件二次核对。
- **推断项**：§8“AI 是大地图 CPU 主热点”由 TODO 与架构推得，未做实际 profiling；§11 迁移代价评级、§5 领土影响场“离散势能场”类比、§6 内存大小推算、§12“training wheels 放弃原因”等为 [推断]/[归纳]；未构建、未运行、未做基准测试，所有性能数字来自源码注释或常量而非实测。
- **文档与代码不一致**：`doc/sphinx/source/implementation.rst` 仍写 `scripting/scripting.h`、`Cmd_LuaScript/Cmd_LuaCoroutine`（旧名），代码实际为 `src/scripting/lua.h`、`CmdLuaScript/CmdLuaCoroutine`；几何文档称“边目前没有属性”，但 `Field` 已有 `road_east/southeast/southwest` 渲染槽；README 写 “Python >= 1.5.2” 明显是笔误（实为 2.x/3.x 之误[推断]）。`map_generation.lua` 头部注释称“not sourced by world/init.lua, only loaded when random map generator is initialized in the Editor”，但 `src/editor/map_generator.cc:45` 是 `egbase.lua().run_script("world/map_generation.lua")` 确认一致。
- **规模口径**：代码行 302,434 为 `src` 下 `*.cc/*.h` 拼接统计（含注释/空行、含 test 与 third_party）；文件数 725 `.h`、695 `.cc` 含 test/third_party；Lua 2,314 文件 113,493 行为 `data/` 下全部 `.lua`（含 campaigns 27,241、tribes 各子目录、maps 3,570、templates 1,141）；`test/` 473 个文件多为 `.wmf` 地图内部文件。`TODO/FIXME` 计数 531 为 `rg -o "TODO|FIXME|HACK|XXX"` 在 `src` 非 third_party 的 `.cc/.h` 的匹配数。
- **版本细节**：快照日期 2026-12-17，`NEXT_STABLE_VERSION=1.4`，Release_Notes 的 1.4 条目链接尚空；1.3/1.4 新功能（economy districts、market trading、naval warfare preview、garrisons、diplomacy）只在源码/数据/注释层面确认存在，未做玩法级验证。`SYNCREPORT_INTERVAL` 的具体常量值未追到定义行；`MapObjectSaver` 序号分配细节、`utils/` 脚本行为、ERIS 版本号语义、`AI` 全部权重公式未逐条核对。
- **未验证的“可运行性”**：未编译、未运行测试、未验证 CI 通过状态；仓库为只读快照。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`main()`（`src/main.cc`）→ `set_initializer_thread()`（`src/wlapplication.cc:388` 调用，定义在 `src/base/multithreading.cc:59-67`）→ `WLApplication::run()`（`wlapplication.cc:945`）→ 栈上构造 `GameLogicThread` 启动 `std::thread(&UI::Panel::logic_thread)`（`wlapplication.cc:239-249, 946`）→ 逻辑线程 `set_logic_thread()` 后等待 `logic_thread_locked_ == kFree`（`panel.cc:203-214`）→ 主线程进入具体界面：菜单→新建游戏后 `Game::run()`（`game.cc:614`）：`postload()`（加载地图/描述/注册世界与部落）→ `create_default_infrastructure()` 等 → `ReplayWriter`（若 `writereplay_`）→ `sync_reset()` → `state_ = gs_running` → 立即 `think()` 一次（注释“Immediately progress the game by 1 tick before removing the loader UI”，`game.cc:779-785` 附近）→ `get_ibase()->run<Returncodes>()` 进入 `Panel::do_run()`。`do_run()` 把 `logic_thread_locked_` 置 `kFree` 后，逻辑线程下一次 50 ms 轮询发现 `modal_` 有 `pf_logic_think`（由 `InteractiveBase` 构造时设置）即执行 `game_logic_think()` → `egbase().think()` → `Game::think()` → `ctrl_->think()` → `run_queue(...)`，第一帧模拟由此发生。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
一逻辑帧由 `Game::think()` 驱动（`game.cc:871-889`）：① 排空 `pending_player_commands_`：每条 `do_send_player_command()`→ `ctrl_->send_player_command()`（单机赋 `cmdserial`、写回放日志、`cmdqueue.enqueue`；网络发送/主机广播；回放抛异常）；② `ctrl_->think()`：单机更新 `time_`（`get_frametime`）并驱动 AI `DefaultAI::think()`（内部 500 ms 节流、任务池）；③ `cmdqueue.run_queue(Duration(frametime), gametime)`：gametime 逐 1 ms 增加，每毫秒按 `(duetime, category, serial)` 执行到期 `Command`：`GameLogicCommand` 先写同步流 `kRunQueue+duetime+id`；命令内部（如 `CmdAct`→`Bob::act`→`task.update`→`schedule_act` 再入队；`CmdBuildRoad`→`Player::build_road`→建路/旗→`Economy::check_merge`/`start_request_timer`；`CmdCallEconomyBalance`→`Economy::balance`）；④ `savehandler_.think(*this)` 检查自动保存/保存请求。系统间依赖：玩家命令在 AI 之前入队（但 AI 本帧通常看不到它们的执行结果，因为 `run_queue` 在其后）；经济平衡、AI 计划、生产、搬运都通过命令队列“下一帧/下一毫秒”互相看到结果；UI 线程的输入在 `do_think()`/事件回调里只 `send_player_*` 入待发队列，不直接改状态；`kObjects` 大锁确保渲染不会看到半帧。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新地形/资源/生物/不可动物**：在 `data/world/{terrains,resources,critters,immovables}/<name>/` 放 `init.lua`（调 `wl.Descriptions():new_terrain_type/new_resource_type/new_critter_type/new_immovable_type`）与 `register.lua`（`return { name = {} }`）及图片；无需改 C++（除非新机制/动画类型），由 `Descriptions` 扫描 `world` 目录按需加载（`description_manager.cc:74-130`；`lua_root.cc:823-860`）。
- **新建筑**：`data/tribes/buildings/<kind>/<tribe>/<building>/init.lua` 调对应的 `new_productionsite_type/new_militarysite_type/new_trainingsite_type/new_warehouse_type/new_market_type`（`lua_root.cc:848-890`），`register.lua` 登记；在 `units.lua` 的 `wares_order`/建筑列表声明（若是新货物/工人）；生产动作若需要新原语，在 `ProductionProgram`/`WorkerProgram` 添加解析与 `Action` 子类（`production_program.h:48-100`；`worker_program.h:105-140`）。
- **新货物/工人**：`data/tribes/wares/<name>/init.lua`（`new_ware_type`）或 `data/tribes/workers/<tribe>/<name>/init.lua`（`new_worker_type/new_carrier_type/new_ferry_type/new_soldier_type`），并在部落 `units.lua` 的 `wares_order`/worker 列表登记 `default_target_quantity/preciousness`（`data/tribes/initialization/barbarians/units.lua`）；`TribeDescr` 加载后自动进经济索引。
- **新脚本事件/新玩法**：优先用 Lua：场景 `scripting/init.lua`、协程 `run/sleep/wake_me`（`data/scripting/coroutine.lua`）、`wl.Game()` API（`src/scripting/lua_game.cc` 等）；新胜利条件放 `data/scripting/win_conditions/` 并注册到 `init.lua`（`game_settings.h:128`）；Mod 用 `addons/<name>/{addon,preload.lua,postload.lua,init.lua}` + `modify_unit`（`lua_root.cc:942+`）。
- **新命令/新 Player 操作**：在 `src/commands/` 增加 `cmd_xxx.{h,cc}`，继承 `PlayerCommand`（实现 `execute/serialize/read/write/id`），在 `queue_cmd_ids.h` 与 `PlayerCommand::deserialize` 注册；`Game::send_player_xxx` 构造并入队；UI 调 `send_player_xxx`；若影响状态且不在命令队列里则还需在 `SyncEntry` 加条目并写同步流。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以“工人从仓库被派去建楼/搬运”为例：经济侧 `Economy::balance()` 发现工地 `ConstructionSite` 的 `inputqueue` 有 open `Request`（对 `log` 等货物）→ `find_best_supply` 找到仓库/旗上的 `Supply` → `start_transfer` 调 `Supply::launch_ware`（从仓库取货创建/取出 `WareInstance`）或 `launch_worker`（取/造工人）并创建 `Transfer`，记录同步流 `kStartTransfer`；目标/中途旗上的货物由 `Flag::add_ware/call_carrier` → `Road::notify_ware` → `Carrier::notify_ware`（`taskRoad` 内 `find_pending_ware` 找到并 `start_task_transport`）搬运；另一条路线：工地对 `builder` 的 `Request` 由 `request_worker_callback` 在 `ConstructionSite::request_worker_callback`（`productionsite.cc:766` 附近的同类实现）把工人放入 `builder_`，工人被送到工地所在旗，调用 `worker.start_task_buildingwork` → 建筑 `get_building_work` 按程序安排 `start_task_fetchfromflag`（感知：旗上有无所需物资）→ `dropoff`/`consume` → 30 s `idle("work")` → 完成一步；若缺货，`ActConsume`/`get_building_work` 让工人 `idle(3000)` 循环等待。感知全部来自对建筑/旗/路状态的直接查询与信号（`"ware"`, `"road"`, `"fail"`），不是独立感知系统；决策是程序（建筑 `programs` / 工人 `programs`）驱动 + 经济匹配，而非每工人自主规划。AI（`DefaultAI`）在另一层：周期任务扫描地图缓存 `BuildableField`、经济观察者、军队观察者 → 规则评分决定建/拆/开停建筑、修路/拆路、攻击/外交/贸易，并通过 `game.send_player_*` 或直接调用 player 命令接口把意图变成 `PlayerCommand`（AI 命令同样进 `CmdQueue`、写同步流）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：所有 `MapObject` 由 `MapObjectManager`（`EditorGameBase::objects()`）按 `Serial` 数组/表持有，创建时分配递增 serial；地图节点 `Field` 保存 `immovable`（每节点一个）与 `bobs`（单链表头，`Bob::linknext_/linkpprev_` 双向链表）；`Map` 的 `fields_` 连续数组按 `MapIndex = y*width + x` 索引。索引/查找：坐标→`Field` 是 O(1) 下标；范围查询 `Map::find_fields/find_immovables/find_reachable_*` 用 `MapRegion/MapFringeRegion/MapHollowRegion` 迭代器按 `Area<FCoords>{center, radius}` 遍历节点或三角形，无空间哈希/四叉树；按类型查找 immovable 通过 functor 过滤（`FindImmovableType`、`FindImmovableAttackTarget` 等，`map.cc` 中 `find_immovables` 实现）；跨对象引用用 `OPtr<T>`（持 serial，解引用查 `objects().get_object`），裸指针仅用于有生命周期保证处。玩家侧另有 `Player::fields_` 视角数组（视野/所有权/军事影响缓存）与 `Player::building_statistics`（按建筑类型索引的 `BuildingStatsVector`，`player.h:531,647`）供 AI/UI 快速遍历。销毁：`MapObject::schedule_destroy()` → 入队 `CmdDestroyMapObject` → 执行时从所有者/节点链表摘除、`cleanup()`、在管理器中释放 serial 映射、触发 `removed` 信号；`Flag/Road/Building` 的 `cleanup` 还会同步经济成员、路线与消息关联。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
两层：(a) 地形格寻路 `Map::findpath`：A*，状态数组 `Pathfield[nr_fields]`（从 `PathfieldManager` 池分配，16 字节/项），`estim = calc_cost_lowerbound`，open 为 `CookiePriorityQueue`（decrease-key）；每节点 6 邻居，检查 `CheckStep::allowed`；最坏 O(F log F)（F=地图节点数），实际受 `persist` 上界剪枝，`persist=0` 才可能跑满全图；缓存：`Pathfield` 复用时 `cycle` 时间戳免清零，`Pathfields` 池化；`Map::findpath` 入口加 `MutexLock(kPathfinding)`，不是并行搜索。(b) 经济旗图寻路 `Router`：A* on `RoutingNode`（即 Flag，外加港口通过 `get_neighbours` 接入），节点数 = 旗数（远小于 F）；状态内嵌节点 `mpf_*` 字段，`mpf_cycle` 时间戳 + cookie 免分配/免清零；`find_route` O(log V + E 展开)，`find_nearest` 多源；没有显式缓存“两旗间路线”，每次重新算（只有 `Transfer` 持有已算好的 `Route` 直到完成/被 `check_imports` 替换）。(c) 空间查询：`find_immovables/find_fields/find_reachable_fields/find_immovables_nearby`、AI 的 `update_buildable_field` 以半径迭代 `Area<FCoords>`，复杂度 O(πr²) 节点数；缓存：AI 把每个可建地结果存 `BuildableField` 缓存 5 s/事件驱动重算；渲染用视口 `FieldsToDraw` 只收集可见节点。没有 R-tree/空间哈希；范围小（工作区半径多为 2–20）所以线性扫描可接受。

**(7) 世界如何生成、随机性/种子如何管理？**
随机地图（编辑器 `MapGenerator`）：`UniqueRandomMapInfo`（含 `mapNumber` 等）→ `RNG rng; rng.seed(map_number)` 独立于游戏 RNG → `generate_random_value_map` 中点位移 + 直方图均衡生成 elevation 与多张随机场（land/wasteland/资源/造物权重）→ `make_node_elevation` 映射到世界主题高度阈值 → 逐三角形 `figure_out_terrain` + `generate_resources` + `generate_bobs` → `recalc_whole_map` → 玩家起点选择（`src/editor/map_generator.cc:591-845`）。游戏内随机性只有 `Game::rng_`：`logic_rand()`/`logic_rand_seed()` 全部写同步流（`game.cc:1027-1032`；`game.h:258-262`）；种子由 `game.logic_rand_seed(random_seed)` 在创建游戏时设（`wlapplication.cc` 的 `run_direct` 等），存档/回放通过 `RNG::write_state/read_state` 保存内部状态（`replay.cc:103,231`）而不只是种子；`RNG::static_rand` 仅用于与模拟结果无关的抖动/AI 间隔（`defaultai.cc:552`）与随机地图生成之外的 UI 随机（如随机命名）。场景/地图脚本自己的随机需走 `wl.Game():random`（实现应写同步流）。测试/回归依赖固定 seed 与 `--nonrandom` 目录；回放以初始存档+RNG 状态+命令日志重放。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：地图几何（`binary/heights, ter, resource, port_spaces`、`elemental`、`player_position`）、所有权/视野（`node_ownership`、`view`）、地图对象（`flag, road, waterway, building, mapobjects` 及各自 `*data`：旗货物/请求/经济归属、道路搬运工/钱包、建筑输入队列/设置/进度/工人/生产栈、Bob 任务栈与路线、Battle、ShipFleet 等，由各对象 `save/load` 或 `Map*dataPacket` 负责）、玩家（`player_info`：部落/颜色/队伍/外交/允许建筑与工人/目标库存/统计/消息）、经济（`player_economies`：`Economy` 序列号、目标库存、区中心、成员关系；`EconomyDataPacket` 重编号）、贸易（`player_trades`）、AI 持久状态（`player_ai`：`AiPersistentState` 基因组、剩余基础建筑、计划等）、命令队列（`cmd_queue`：所有 pending `Command` 的 duetime + 序列化）、Lua（`scripting/globals.dump` + 场景脚本 + 协程 `CmdLuaCoroutine` 包）、交互状态（`interactive_player`：选中/窗口/建造模式等）。一致性机制：保存时 `kObjects+kLua` 锁阻止逻辑线程修改；对象引用从指针重映射为存档内文件序号；读档两阶段（先空对象/指针占位再 `load_pointers`）；`MapSaver`/`GameSaver` 的固定 packet 顺序；读档后 `map_packet.read_complete()`、重建消息/对象信号、`postload`；版本迁移靠每 packet 的 `u16 version` 分支或兼容读/`UnhandledVersionError`；没有集中式存档迁移脚本。已知问题：读档时 Lua `globals.dump` 版本不兼容直接报错，损坏存档可能触发 SIGABRT（临时捕获转异常）；存档内 `enabled_addons` 记录名+版本，版本不符只警告。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
作者注释与代码显示的主要瓶颈/对策：
- 命令调度：旧全局 `priority_queue` 是大游戏瓶颈 → 改 65536 桶时间轮；`unordered_map` 膨胀 → 固定 vector（`cmd_queue.h:30-46`）。
- 经济平衡/寻路频繁：`find_best_supply` 两段筛选 + 只用直线距离预筛 + 单/多源 A* + 复用缓冲与旗去重；`RouteAStar` 内嵌状态 + cycle + cookie 免分配；`PathfieldManager` 池化 + `cycle`；`Economy` 200 ms 定时器合并重复请求（`request_timerid_`）；`check_imports` 限制替换频率（每 request 每轮最多一次，阈值 12 步/10800 代价）；经济分裂延迟到 balance 时批量做（`economy.h:73-82`）。
- AI：500 ms 节流 + `kMaxJobs=4` + 每轮只抽查 5 个建筑/矿、1/30 条路 + `sqrt(delay/400)` 追赶 + `auto_speed` 自动降速；但 `update_buildable_field` 全量重算仍是已知待改热点（`defaultai.h:61-70`）。
- 渲染：`RenderQueue` 按 program/不透明/z 排序批处理 + atlas（注释称可减少一个数量级 GL 调用，`render_queue.h:46-61`）；小地图增量行绘制；`kMaxZoom=4` 限制范围。
- 并发：粗粒度帧锁把跨线程同步点降到每帧一次；UI 等锁时执行 `stay_responsive` 保持响应（`panel.cc:342-350`、`multithreading.cc:365-379`）。
- 日志/保存：1 s 等锁 WARNING；存档失败回滚备份；同步流 32 段环形缓冲避免无限写盘。
**证据限制**：以上来自注释与结构，没有实测 profile；`TODO` 显示的真实未解热点包括 AI 全区域重算、`kObjects` 过宽锁、`RenderQueue` z 层未统一等。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **纯脚本层（最小侵入）**：地图/场景 `scripting/init.lua` 中用 `wl.Game()` 的 Lua API（`src/scripting/lua_game.cc`、`lua_map.cc`）定时/事件驱动地改地形、放置/销毁对象、生成单位、改玩家资源/目标库存、发消息、控胜利条件；协程 `run/sleep/wake_me` 提供延时剧本（`data/scripting/coroutine.lua`）；可作为 Mod 的 `kScript` add-on（`game.cc:707-716` 自动执行 `addons/<name>/init.lua`）或 `kUI`/`kUIPlugin` 面板。
- **数据层**：新增建筑/工人/货物/地形/资源/生物/不可动物只需 `data/` 下 `init.lua`+`register.lua`（§15(3)），用 `aihints` 让 AI 认识它；Mod 可用 `preload.lua/postload.lua` + `modify_unit()` 改动现有描述而不复制文件（`lua_root.cc:942+`）。
- **C++ 逻辑层**：新天气/灾害/神迹若涉及模拟状态，最小路径是新增 `PlayerCommand`（玩家/上帝操作）与/或 `GameLogicCommand`（定时/周期），在 `CmdQueue` 上执行以保证确定性与存档/回放/网络兼容；新系统状态挂在 `Game`/`Player`/`Map` 上并加入对应 `Game*Packet`/`Map*Packet` 的 `write/read`；若需定时循环，仿照 `CmdCallEconomyBalance` 自续约（`economy.cc:723-736`；`cmd_call_economy_balance.cc`）；若产生跨端可能不一致的批量修改，记得在 `SyncEntry` 增加条目并写同步流（`game.h:70-107`）。
- **AI 感知/响应新玩法**：在 `BuildingHints`/`ware` 定义里添加提示字段（`ai_hints.h:35-104`），在 `DefaultAI` 的 `taskPool` 增加任务或在现有 `update_buildable_field/check_production` 中读新状态；保持“周期+抽查”以不破坏性能。
- **UI 层**：新增 `Panel` 窗口/工具，通过 `X` 与 `InteractiveBase` 的 `field_clicked`/`track_selection` 信号取输入，用 `send_player_*` 或 Lua 驱动模拟；渲染需增加 overlay 时在 `MapView`/`InfoToDraw`/`game_renderer` 加一个绘制层。
- **不推荐的侵入点**：直接在线程外修改 `Map`/`Player`/`Flags`/经济成员、绕过 `CmdQueue` 的定时器、绕过 `PlayerCommand` 的网络同步、在 Lua 中持有/改 C++ 对象引用后持久化；这些都会破坏确定性、存档一致性与 `kObjects` 锁假设（§12）。

