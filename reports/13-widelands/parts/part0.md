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

