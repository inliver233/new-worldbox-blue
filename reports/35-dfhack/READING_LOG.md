# READING_LOG：35-dfhack 逐文件精读台账

> 说明：本台账记录本次调研实际读取的文件与覆盖程度。“全文”= 未跳段读完；“分段”= 用 Read/sed 覆盖核心逻辑的大段（通常超过一半）；“检索”= 通过 `rg -n`/`sed` 定位符号后只读命中周边。“行数”为 `wc -l` 实测（含空行）。所有文件均位于 `repos/35-dfhack/`（子模块 `library/xml`、`scripts` 同）。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点 | 关键锚点 |
|---|---|---|---|---|---|
| `library/Core.cpp` | 2218 | 分段（InitMainThread/InitSimulationThread/doUpdate/Update/onUpdate/onStateChange/runCommand/loadScriptFile 全覆盖） | 核心循环、命令分发、状态机 | 每帧状态迁移顺序；保存触发；`CoreWakeup.wait` 让出点；四级命令分发；`handleLoadAndUnloadScripts` 映射 | `Core.cpp:1089,1265,1519,1631,1675,1776,1817,715` |
| `library/include/Core.h` | 555 | 全文 | 核心接口、锁协议、性能计数 | `PerfCounters` 字段；`CoreSuspender`/`ConditionalCoreSuspender` 实现；`Core` 私有状态与 `script_paths[3]` | `Core.h:83-131,149,242,329,361-520` |
| `library/include/CoreDefs.h` | 36 | 全文 | 错误码与状态枚举 | `command_result` 7 值；`state_change_event` 9 值 | `CoreDefs.h:11-34` |
| `library/include/Hooks.h` | 36 | 全文 | dfhooks 导出契约 | 8 个 `dfhooks_*` 导出符号 | `Hooks.h:29-36` |
| `library/Hooks.cpp` | 129 | 全文 | 钩子桥、插件入口 | `dfhooks_priority=100`；preinit/init/update/prerender/sdl_event/sdl_loop/ncurses_key 转发；`DFHACK_DISABLE`、`--disable-dfhack` | `Hooks.cpp:19,43-130` |
| `library/include/PluginManager.h` | 330 | 分段 | 插件契约与导出宏 | `PluginCommand` 字段（interactive/unlocked/guard）；`Plugin` 导出的插件回调函数指针；`DFHACK_PLUGIN/IS_ENABLED/REQUIRE_GLOBAL` 宏 | `PluginManager.h:74-84,110-180,244-262,290-330` |
| `library/PluginManager.cpp` | 1229 | 分段 | 插件加载、调用、Lua 索引 | 加载期 ABI/版本/全局量三项校验；异常捕获；`index_lua` 三张表；`OnUpdate/OnStateChange` 遍历；保存/加载钩子 | `PluginManager.cpp:244-400,533-622,743-797,934-956,1112-1204` |
| `library/modules/EventManager.cpp` | 1560 | 分段（1-60、316-560、557-900、986-1560 已读，基本覆盖全文） | 事件推导 | 15 类事件；`freq` 节流；高水位+二分；`seenJobs` 快照与动作计时器；`fletcher` 无关；交互文本解析；`reportStr.find` bug | `EventManager.cpp:66,316-460,492-780,795-1033,1035-1560` |
| `library/include/modules/EventManager.h` | 189 | 全文 | 事件类型与数据结构 | `EventType` 15 类及与 eventful 同步警告；`EventHandler`、`SyndromeData`、`InventoryItem`（保留 itemId 的原因） | `EventManager.h:27-47,55-135` |
| `library/include/modules/MapCache.h` | 628 | 全文 | 地图缓存 API | `Block` 脏标志与延迟解析；`TileInfo/IceInfo/ConInfo/BasematInfo`；`MapCache` 读/写/标签/垂直位传播接口 | `MapCache.h:115-410,410-628` |
| `library/modules/MapCache.cpp` | 1466 | 分段（Block 构造/解析/写回、MapCache 构造/WriteAll/垂直传播均已读） | 地图缓存实现 | 构造时邻域 `BiomeInfo`；5 脏位；`setDesignationAt` 默认优先级 4000；`WriteVeins` 位图合并；`WriteAll` 清失效设计任务 | `MapCache.cpp:99-138,172-193,247-434,581-810,1248-1466` |
| `library/include/modules/Maps.h` | 564 | 分段（30-564 已读） | 地图模块 API | 16×16 数组类型别名；`cuboid`；`forCoord`；`SortBlockEvents`；`TileFilter/TileActions/TileScanResult/forEachTile` | `Maps.h:127-250,260-564` |
| `library/include/modules/Units.h` | 373 | 分段 | 单位谓词与操作 API | 90+ 语义谓词（isActive/isCitizen/isDead/isUndead/...）；`cuboid` 查询；传送/名字/引用辅助 | `Units.h:58-200` |
| `library/modules/Units.cpp` | 2570 | 分段 | 单位谓词实现、传送 | `isActive = !flags1.bits.inactive`；`teleport` 瓦片/建筑/门/隐藏/马车规则；`getPosition` 处理笼中单位 | `Units.cpp:144-147,697,777-785,786-900+` |
| `library/include/modules/Buildings.h` | 275 | 全文 | 建筑模块 API | 空间查询/尺寸/构造/拆除；`StockpileIterator`；`getCageOccupants` | `Buildings.h:55-275` |
| `library/modules/Buildings.cpp` | 1742 | 分段 | 建筑缓存与刷新 | `locationToBuilding/corner1/corner2`；`cacheBuilding`；`updateBuildings` 增量刷新；`buildings_do_onupdate` | `Buildings.cpp:117,368-434,1473-1510` |
| `library/include/modules/Job.h` | 135 | 全文 | 工作模块 API | `addWorker/removeWorker/setJobCooldown`；`assignToWorkshop` 上限 10；`removeJob` 清理反向引用；`check*Now` | `Job.h:44-95` |
| `library/include/modules/World.h` | 132 | 全文 | 世界模块 API | 暂停/时间读写；模式判定；持久化 `AddPersistent*Data` 三粒度；`getPersistentTilemask` | `World.h:55-128` |
| `library/modules/World.cpp` | 360 | 分段 | 世界时间与持久化包装 | `ReadPauseState` 复杂判定；月/日换算（1200/28）；持久化包装与 TileMask | `World.cpp:59-107,115-156,250-340` |
| `library/include/modules/Persistence.h` | 219 | 全文 | 持久化接口 | `PersistentDataItem` 7 int + string + fake_df_id；`WORLD_ENTITY_ID=-30000`；已弃用 int7/int28 二进制技巧 | `Persistence.h:44-171` |
| `library/modules/Persistence.cpp` | 437 | 分段 | 持久化实现 | 旁路 JSON 文件 `dfhack-*.dat`；status 版本信息；`store` multimap；`load_file`；`getUnsavedSeconds` | `Persistence.cpp:51-57,171-254,271-333,339-437` |
| `library/include/modules/Screen.h` | 427 | 分段 | 屏幕绘制 API | `Pen` 字段与模式；`PenArray`；`ViewRect`；`paintTile/readTile/paintString`；`show/dismiss`；`Screen::Hide`；`dfhack_viewscreen/dfhack_lua_viewscreen` | `Screen.h:71-147,192-337,339-427` |
| `library/modules/Screen.cpp` | 1262 | 分段 | 绘制与 Lua 视屏实现 | `doSetTile_map/char/default` 与 `GUI_HOOK set_tile`；`paintTile`；`dfhack_lua_viewscreen` 回调桥 | `Screen.cpp:119-255,375,440-457,882-1100` |
| `library/include/modules/Gui.h` | 238 | 全文 | GUI 模块 API | focus 字符串；选中对象系列；公告/战斗报告；`DwarfmodeDims`；GUI 钩子 | `Gui.h:45-236` |
| `library/modules/Gui.cpp` | 3058 | 分段 | focus 与视屏遍历 | 每屏 `getFocusStringsHandler` 映射；`cached_focus_strings` 按指针缓存；`matchFocusString` 前缀匹配；v50 TODO 块 | `Gui.cpp:130,153-170,919-1000` |
| `library/include/VTableInterpose.h` | 216 | 全文 | vtable 拦截 API | 用法宏、优先级链、子类传播、非虚调用无法拦截的 caveat | `VTableInterpose.h:40-216` |
| `library/VTableInterpose.cpp` | 603 | 分段 | 拦截实现 | `apply()` 链入/链出；`find_child_hosts`；`remove()` 恢复；`set_vmethod_ptr` 经 `MemoryPatcher` | `VTableInterpose.cpp:219-225,343-600` |
| `library/include/MemoryPatcher.h` | 39 | 全文 | 内存页权限与写入 | `verifyAccess/write/close`，失败回滚保存区 | `MemoryPatcher.h:12-38` |
| `library/include/VersionInfo.h` | 193 | 分段 | 版本与符号表 | `md5_list/PE_list/Addresses/VTables/base`；`rebaseTo`；`getAddress/hasMD5` | `VersionInfo.h:31-140` |
| `library/DataStatics.cpp` | 32 | 全文 | 全局量初始化 | 通过 `df/static.inc` 把 `VersionInfo` 地址写入 `df::global::*` | `DataStatics.cpp:22-32` |
| `library/include/DataDefs.h` | 1020 | 分段 | 类型身份与反射 | `identity_type` 16 种；`type_identity` 虚接口；`struct_identity`/`virtual_identity`；`virtual_cast/strict_virtual_cast` | `DataDefs.h:53-70,82-135,300,386-493` |
| `library/LuaTools.cpp` | 2243 | 分段 | Lua 运行时、定时器、查询循环 | `Lua::Open` 沙箱与事件元表；`dfhack.timeout` 5 种单位与队列；`interrupt_init` 16384；`RunCoreQueryLoop` 让出锁；`Lua::Core::onUpdate/onStateChange` | `LuaTools.cpp:507-558,1241-1310,1836-1965,1966-2185` |
| `library/LuaApi.cpp` | 4824 | 分段 | `dfhack.*` 模块注册 | `OpenDFHackApi` 模块表（maps/units/buildings/gui/screen/world/...）；`getPerfCounters`；`Screen::show` 桥 | `LuaApi.cpp:1440-1480,1879-1930,2499-2560,3124-3220,3342-3400,3538-3562,4714-4824` |
| `library/LuaTypes.cpp` | 1801 | 分段 | Lua 结构反射 | `find_field/lookup_field`；`meta_struct_index/newindex/next`；`push_object_ref`；容器索引与位域迭代 | `LuaTypes.cpp:345-380,466-531,558-660` |
| `library/LuaWrapper.cpp` | 2207 | 检索 | C++ 函数包装 | `WRAPM/WRAPN` 的运行时基础；`LookupTypeInfo`；`SetFunctionWrappers` | `LuaWrapper.cpp:100-130` |
| `library/Commands.cpp` | 589 | 检索 | 内建命令实现 | `load/unload/reload/enable/disable/plug/type/keybinding/alias/sc-script/script` 等 | `Commands.cpp:1-120` |
| `library/RemoteServer.cpp` | 561 | 分段 | RPC 服务端 | `RPCService::finalize` 分配 id；`remote-server.json` 配置；默认只绑 `127.0.0.1`；连接线程 | `RemoteServer.cpp:123-158,470-531` |
| `library/include/RemoteClient.h` | 275 | 分段 | RPC 协议与客户端 | 握手 magic/version；`RPCMessageHeader{int16 id; int32 size}`；回复码；`MAX_MESSAGE_SIZE=64MB` | `RemoteClient.h:41-95` |
| `library/include/RemoteServer.h` | 263 | 分段 | RPC 服务接口 | `SF_CALLED_ONCE/SF_DONT_SUSPEND/SF_ALLOW_REMOTE`；`ServerFunction/VoidServerFunction/ServerMethod` | `RemoteServer.h:44-140` |
| `library/dfhack-run.cpp` | 143 | 分段（60-143） | 外部命令行客户端 | `--lua <module> <function>` 绑 `RunLua`；否则 `client.run_command` | `dfhack-run.cpp:60-143` |
| `library/lua/dfhack.lua` | 1265 | 分段 | Lua 运行环境与脚本模型 | `safecall/pcall/with_temp_object`；`mkmodule/defclass/mkinstance`；`printall/copyall`；坐标/字符串工具；`dfhack.interpreter` 协程解释器；`dfhack.persistent.*Data`；`Script:get_flags` 解析 `--@`；`run_script/script_environment`；`DFHACK_PER_SAVE` | `dfhack.lua:988-1010,1012-1135,1171-1205,1228-1265` |
| `library/lua/script-manager.lua` | 399 | 分段（1-100） | 启用脚本管理与 mod 路径 | 遍历脚本路径加载模块脚本；`isEnabled()` 收集；Steam/`mods/`/`installed_mods` 搜索根与覆盖顺序 | `script-manager.lua:15-75,88-110` |
| `library/lua/repeat-util.lua` | 58 | 全文 | 周期任务库 | `scheduleEvery/scheduleUnlessAlreadyScheduled`；世界卸载清空；重复耗时记录 | `repeat-util.lua:27-50` |
| `library/lua/helpdb.lua` | 841 | 分段 | 帮助与标签数据库 | 帮助来源（rendered/plugin/script/stub）；内建命令映射；`tags` | `helpdb.lua:5-90` |
| `library/proto/CoreProtocol.proto` | 92 | 全文 | 核心 RPC 消息 | `CoreTextNotification`、`CoreBindRequest/Reply`、`CoreRunCommandRequest`、`CoreRunLuaRequest`、`CoreSuspend/Resume` | `CoreProtocol.proto:1-92` |
| `docs/dev/g_src-notes.rst` | 804 | 全文 | DF 开源部分分析 | 双线程+通道；dfhooks 钩子位置；gps/screen 布局；输入管线；视屏栈；问题代码清单 | `g_src-notes.rst:118-320,391-568,599-768` |
| `docs/dev/CoreSuspender.rst` | 379 | 全文 | 锁协议文档 | 线程模型；`toolCount` 协议；不能持锁的场景；vmethod 注意；RPC batching；Caveats | `CoreSuspender.rst:15-40,100-180,204-230,250-270,301-360` |
| `docs/dev/performance-plan.rst` | 291 | 全文（1-170 + 目录） | 性能分析与计划 | VTune 基线；L3 冲刷假设；被否路线；字段缓存/预取/堆分区行动项；与代码不一致的 `LUA_MASKCOUNT` | `performance-plan.rst:13-70,99-170` |
| `docs/dev/Structures-intro.rst` | 50 | 全文 | 结构描述介绍 | XML→C++/Lua 流程；为何放弃偏移表；地址表运行时加载 | `Structures-intro.rst:5-22` |
| `docs/dev/Dev-intro.rst` | ~110 | 分段 | 开发总览 | dfhooks 加载机制；插件/脚本目录；文档指引 | `Dev-intro.rst:36-100` |
| `docs/dev/Binpatches.rst` | ~150 | 分段 | 二进制补丁 | 不建议 raw patch；仅 0.34.11 前补丁；磁盘补丁弃用 | `Binpatches.rst:12-16` |
| `docs/dev/overlay-dev-guide.rst` | ~450 | 分段 | 覆盖层开发指南 | OverlayWidget 生命周期回调；触发/热点；尺寸与自动保存 | `overlay-dev-guide.rst:20-110` |
| `docs/guides/modding-guide.rst` | ~450 | 分段 | Mod 指南 | mod 目录结构；`scripts_modactive` vs `scripts_modinstalled`；`info.txt` | `modding-guide.rst:42-90` |
| `plugins/overlay.cpp` | 240 | 分段（42-230） | 覆盖层插件 | `viewscreen_overlay<T>` 拦 logic/feed/render；18 个视图 `IMPLEMENT_HOOKS`；每控件计时 | `overlay.cpp:77-190,220-240` |
| `plugins/lua/overlay.lua` | 695 | 分段 | 覆盖层 Lua 侧 | 配置 `overlay.json`；`rescan`；`_update/feed/render_viewscreen_widgets`；`OverlayWidget` 基类 | `overlay.lua:10-13,257-345,437-640` |
| `plugins/timestream.cpp` | 795 | 分段 | 时钟跳跃 | `TICK_TRIGGERS`；`birthday_triggers`；`tick_coverage`；`timeskip` 公式与计数器补偿 | `timestream.cpp:100-158,249-253,286-340,713-757` |
| `plugins/eventful.cpp` | 521 | 分段（前 120 行） | 事件 Lua 桥 | `DEFINE_LUA_EVENT_NH_*`；`DFHACK_PLUGIN_LUA_EVENTS`；与 EventManager.h 枚举顺序同步 | `eventful.cpp:80-120` |
| `plugins/lua/eventful.lua` | 171 | 全文 | 事件与商店/反应 Lua 桥 | `registerReaction/registerSidebar/addReactionToShop`；`eventType` 数组 | `eventful.lua:93-170` |
| `plugins/remotefortressreader/remotefortressreader.cpp` | 2988 | 分段 | 远程可视化 | `plugin_rpcconnect` 约 40 方法；`fletcher16` 增量哈希；`GetMapInfo/GetBlockList/GetUnitList`；调用 DF 函数地址取艺术图 | `remotefortressreader.cpp:248-289,621-771,1378-1420,1636-1680,1837-1990` |
| `plugins/examples/skeleton.cpp` | 227 | 分段（1-120） | 插件模板 | 所有回调与注释；`DFHACK_PLUGIN`/`IS_ENABLED`/`REQUIRE_GLOBAL`；`DBG_DECLARE` | `skeleton.cpp:1-120` |
| `plugins/examples/persistent_per_save_example.cpp` | 196 | 分段（1-80） | 持久化周期插件模板 | `PersistentDataItem` 枚举配置；质数 `CYCLE_TICKS` 建议；周期触发 | `persistent_per_save_example.cpp:50-80,164-170` |
| `plugins/devel/eventExample.cpp` | ~250 | 分段（前 50） | 事件示例 | `plugin_init` 注册事件示例命令；各事件回调签名 | `eventExample.cpp:1-50` |
| `library/xml/df.block.xml` | ~1000 | 分段 | 区块与方块事件 | `block_flags`；`block_square_event` 虚类及子类；`map_block` 全字段与注释（16×16 热数据） | `df.block.xml:2-21,38-226,228-340` |
| `library/xml/df.world.xml` | ~900 | 分段 | 全局世界状态 | `world` 处理器总表；raws；`feature_map` 动态加载警示；`pathfinder`；`history_rng`；`frame_counter` | `df.world.xml:517-760,642-682,699-735` |
| `library/xml/df.region.xml` | ~1000 | 分段 | 世界数据、生成参数 | `worldgen_parms` 全字段；`region_map_entry` 数值范围；`world_region`；`world_geo_layer/biome`；`world_data`；`world_generatorst` 阶段与拒绝字段 | `df.region.xml:45-160,278-323,328-430,758-900` |
| `library/xml/df.region_midmap.xml` | ~400 | 分段 | 中观地形 | `world_region_details` 17×17 网格与边缘插值规则注释；河流数组 | `df.region_midmap.xml:107-230` |
| `library/xml/df.unit.xml` | 3188 | 分段 | 单位与动作 | `unit_action` 联合体 29 类；`unit` 关键字段；`unit_handlerst` 三向量；`syndromes.active` | `df.unit.xml:1166-1205,2606-2660,2775-2890,3168-3178` |
| `library/xml/df.job.xml` | 1814 | 分段 | 工作系统 | `job` 全字段；`job_postingst`；申请二叉堆 2000；`job_handler` 链表+postings+cancel_job 虚方法 | `df.job.xml:1462-1475,1726-1807` |
| `library/xml/df.activity.xml` | 989 | 分段 | 活动系统 | `activity_entry`；`activity_event` 30+ 子类；`dungeon_contextst` 感知/冲突字段 | `df.activity.xml:101-995` |
| `library/xml/df.history.xml` | ~350 | 分段 | 世界历史 | `world_history` 事件/人物/集合[18]/时代/阴谋/角色缓存向量/知识标志 | `df.history.xml:233-320` |
| `library/xml/df.history_figure.xml` | 1095 | 分段 | 历史人物 | `histfig_entity_link` 十余子类；`histfig_site_link`；`historical_figure` 声望/关系档案 | `df.history_figure.xml:813-902,1021` |
| `library/xml/df.game_v.xml` | ~250 | 检索 | 全局符号清单 | `enabler/gview/cur_year/cur_year_tick/cur_year_tick_advmode/pause_state/...` | `df.game_v.xml:1-190` |
| `library/xml/df.d_basics.xml` | 12178 | 检索 | 基础枚举与 tiletype | `tiletype` 枚举及属性；`tiletype_shape` 属性表；`map_reject_type`；大量枚举 | `df.d_basics.xml:3164-3205,5855-5910,6146` |
| `library/xml/codegen.pl` | ~? | 分段（前 90 行） | 代码生成入口 | 读入 `df.*.xml`、XSLT 规范化、类型预处理器、输出目录 | `codegen.pl:1-90` |
| `library/xml/StructType.pm` | ~? | 检索 | 结构代码生成 | `key-field`/`instance-vector` → `binsearch_index`/`find` 生成 | `StructType.pm:52-100` |
| `library/xml/SYNTAX.rst` | ~500 | 分段（前 80） | XML 语法 | 为何用字段顺序描述布局；布局变化需重编的权衡 | `SYNTAX.rst:1-80` |
| `library/include/TileTypes.h` | 354 | 分段 | 瓦片属性解码 | `TileDirection`；`tileShape/Special/Variant/Material`；`isWallTerrain` 等谓词 | `TileTypes.h:150-301` |
| `library/lua/gui.lua` | 1400 | 检索 | Lua GUI 框架 | `Painter/View/Screen/ZScreen` 类与方法清单 | `gui.lua:1-1085` |
| `scripts/autolabor-artisans.lua` | ~80 | 全文 | 脚本范例 | 脚本头部帮助块；`dfhack.run_command_silent`；`{...}` 参数传递；返回布尔 | `scripts/autolabor-artisans.lua:1-80` |
| `data/dfhack-config/init/*.init`、`data/init/*.init` | 数个 | 全文 | 默认配置 | 默认脚本间接加载 `hack/init/*.default.init`；`quickfix.set_entity_race_references()` | `data/init/dfhack.default.init` |
| `README.md`、`AGENTS.md`、`LICENSE.rst`、`.gitmodules` | 数十 | 全文 | 项目元信息 | Zlib 许可；未维护插件警告；保留热键；子模块清单 | `README.md:8-9`、`AGENTS.md:1-8`、`LICENSE.rst:10-18` |

## 未读文件与原因

- **空子模块**：`plugins/stonesense/`、`depends/dfhooks/`、`depends/clsocket/`、`depends/jsoncpp-sub/`、`depends/lua/`、`depends/protobuf/` 等在本次检出中为空或仅第三方源码，未读（stonesense 仅据 `docs/plugins/stonesense.rst` 记录）。
- **大型模块的剩余部分**：`library/modules/Gui.cpp`（3058 行，仅读 focus/视屏关键段）、`Items.cpp`（2095）、`Maps.cpp`（1928，仅读头文件与关键符号）、`Materials.cpp`（662）、`Textures.cpp`（565）、`Military.cpp`（534）、`Translation.cpp`（694）、`Screen.cpp` 的 Lua 视屏之后部分、`Hotkey.cpp`、`DFSDL.cpp`、`DFSteam.cpp`、`Filesystem.cpp`、`Constructions.cpp`、`Kitchen.cpp`、`Designations.cpp`、`Burrows.cpp`、`Random.cpp`、`References.cpp`、`Renderer.cpp` 未逐段精读（按头文件与调用点了解职责）。
- **未读的 C++ 插件**：约 90 个 `plugins/*.cpp`（`dig.cpp`、`manipulator.cpp`、`zone.cpp`、`workflow.cpp`、`dwarfmonitor.cpp`、`blueprint.cpp`、`3dveins.cpp`、`tiletypes.cpp`、`tailor.cpp`、`stocks.cpp`、`strangemood.cpp`、`debug.cpp`、`suspendmanager.cpp`、`dig-now.cpp`、`orders.cpp`、`autobutcher.cpp` 等）仅按文件名、`docs/plugins/*.rst` 与插件清单归类，未读其实现；`plugins/building-hacks.cpp` 仅读关键符号（vmethod 列表）。
- **未读的 Lua 脚本**：`scripts/` 下 442 个脚本中只抽样 `autolabor-artisans.lua`，其余按目录清单、`scripts/AGENTS.md` 与帮助索引理解，未逐个打开。
- **未读的文档页面**：`docs/dev/Lua API.rst` 只读约前 120 行与 `timeout/onStateChange/Event` 段落（约 200 行）；`docs/NEWS.rst`、`docs/changelog.txt`、`docs/plugins/*.rst` 大部分、`docs/builtins/*.rst`、`docs/Tags.rst`、`docs/guides/quickfort-*.rst` 等未通读。
- **未读的测试与构建脚本**：`test/`、`ci/`、`CMakeLists.txt` 细节、`build/`、`package/` 未读。
- **DF 闭源部分**：`mainloop()`、世界生成算法、工作分派价值公式、AI 决策逻辑不可见，相关描述均为基于数据结构与文档的推断，已在正文标注。
