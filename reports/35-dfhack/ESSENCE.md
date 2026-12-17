# ESSENCE：35-dfhack 精华提炼卡

> 每条包含：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式 → 适用边界与代价 → 对自研 WorldBox-like 的落点。

### 精华 1：结构 IDL 作为单一事实源，编译期生成 C++ 与 Lua 反射，运行时只保留地址表

- **机制**：`library/xml/df.*.xml`（130 文件、约 6.5 万行）按 C++ 字段顺序描述全部已知结构，构建期 `codegen.pl` + Perl 模块生成 C++ 头与 Lua 元数据；绝对地址放进运行时 `symbols.xml`，由 `VersionInfo` 按二进制指纹匹配（`library/xml/codegen.pl:1-90`、`library/xml/StructType.pm:52-100`、`docs/dev/Structures-intro.rst:5-22`、`library/Core.cpp:1138-1247`）。XML 元数据含 `ref-target`、`since`、`instance-vector`+`key-field`、`union-tag-attr`。
- **洞察**：把“布局知识”集中成可读、可审、可生成的描述，换来 C++、Lua、文档与工具对字段语义的一致理解；代价是布局变化必须重编，因此用启动 `sizeof` 自检和插件 `REQUIRE_GLOBAL` 把不兼容变成显式失败。
- **可迁移模式**：IDL（如 YAML/自定义 schema）→ 生成 `struct`/绑定/序列化；`instance-vector` + `key-field` 自动生成 `find(id)`（二分）；`since` 字段驱动存档迁移清单。
- **边界与代价**：无源码黑盒才需要“符号表 + 编译期布局”两段式；自研可直接从源码生成，省掉符号指纹层；但 `since` 与引用元数据仍值得保留。
- **落点**：WorldBox 式游戏的所有实体/组件/枚举（地形、建筑、单位、作物、历史事件）都应从一份 IDL 生成运行时结构与脚本绑定，避免 C#/Lua/JSON 三处手写不同步。

### 精华 2：协作式核心锁——模拟线程每帧固定在一点让出

- **机制**：模拟线程长期持有递归锁 `CoreSuspendMutex`，`Core::Update` 末尾 `CoreWakeup.wait(..., toolCount==0)` 让出；外部线程用 `CoreSuspender` 先 `toolCount++` 再抢锁，最外层释放时 `Lua::Core::Reset` 清栈并 `notify_one`（`library/include/Core.h:361-520`、`library/Core.cpp:1662-1664`、`docs/dev/CoreSuspender.rst:15-40`）。渲染线程禁止取锁（构造断言 `Core.h:392-400`）。
- **洞察**：不是“停线程”而是“在帧边界停下等待”，既保证世界一致又让渲染持续；先计数后阻塞关闭了“工具刚要来、模拟线程已继续”的竞态窗口；条件化的 `ConditionalCoreSuspender` 用 `try_lock_for(100ms)` 避免无限等待。
- **可迁移模式**：伪代码——`while running { begin_frame(); simulate(); wait_until(tool_count==0); }`；所有外部访问通过 RAII guard；最外层释放统一做共享脚本状态清理。
- **边界与代价**：持锁做 I/O/等待输入会冻结模拟；每帧只有一个让出点，外部最多等一帧；渲染线程仍可能读到外部修改中的对象（非强一致）。
- **落点**：自研若有多线程（后台寻路/存档线程），用“模拟线程拥有状态 + 帧边界让出/命令队列”替代随时暂停；命令队列若需要同步返回值，再加协作锁。

### 精华 3：对黑盒模拟器用“高水位 + 快照差分”推导事件

- **机制**：`EventManager::manageEvents` 每帧轮询，`SC_MAP_LOADED` 记录 `*item_next_id`、`*building_next_id`、`*job_next_id`、`invasions.next_id` 等高水位与活跃集合，之后按类型用集合差、二分起扫、快照归并推断新任务/开始/完成/死亡/物品创建/病症/入侵等（`library/modules/EventManager.cpp:316-460`、`492-1033`）。TICK 事件用 `multimap<frame, handler>` 定时队列；事件按监听者 `freq` 最小值节流（`427-460`）。
- **洞察**：在无事件回调的系统里，顺序 ID 是天然的增量游标；对“对象在完成同 tick 被删”的情况，用克隆快照 + 工人动作计时器 (`unit_action_type::Job`) 推断完成（`228-239`、`590-606`）。作者也诚实记录启发式误报边界（`760`）与文本解析歧义（`1431-1449`）。
- **可迁移模式**：高水位 ID + `binsearch_index` 起扫；`seenJobs` 快照最小字段集（flags/items.size/general_refs.size）；集合大小超过 2× 时重建清理；小集合用有序 `vector` 二分以驻留 CPU 缓存（`527-538`）。
- **边界与代价**：有 1 个 `freq` 的延迟；快照占内存；启发式有误报；文本解析脆弱（真实 bug：`reportStr.find("severed part")` 未与 `npos` 比较，`EventManager.cpp:1306`）。
- **落点**：自研应直接出版结构化事件（带类型、实体 ID、变更前后值），仅当对接外部不可改黑盒时才用此模式。

### 精华 4：写时缓存 + 脏位 + 位图掩码回写（MapCache）

- **机制**：`Block` 首次访问时把 `tiletype/designation/occupancy/temp` 与 `block_events`（矿脉/冰/草/溅斑）“压平”为 16×16 数组；修改只置 `dirty_tiles/dirty_veins/...` 与 16×16 位掩码（`dirty_raw`、`vein_dirty`）；`Write()` 按脏位回写 tiletype、矿脉位图（合并同材质事件、空了就删）与温度/设计；`WriteAll()` 回写全部脏块并删除落在被改动 designated 瓦片上的 DF 设计任务，让 DF 下一 tick 重建（`library/modules/MapCache.cpp:99-138,172-193,247-434,581-810,1354-1384`、`library/include/modules/MapCache.h:115-410`）。
- **洞察**：与黑盒对象的多态容器打交道时，先“解包到本地纯数据”可把随机访问变成缓存友好的连续数组；写回时按位图做差异合并，并用“删派生任务”保证外部修改不产生悬挂。
- **可迁移模式**：`struct BlockCache { Tile tiles[16][16]; Bitmask dirty; bool flags...; void writeBack(); }`；回写后通知派生系统（工作/寻路）失效。
- **边界与代价**：一份数据两份状态，必须严格在工具边界 `WriteAll`；构造邻域 `BiomeInfo` 与地层缓存成本随地图增大；`priorityAt` 在无 block 时返回 `false` 等小瑕疵。
- **落点**：自研若用区块分块地图，工具/Mod 的批量编辑应走同样的“区块 shadow + 脏位 + 回写 + 失效传播”，而不是逐瓦片写 API。

### 精华 5：招工 posting + 申请二叉堆 + 双计时器的任务模型

- **机制**：`job_handler` 持有侵入式链表 `list`、`postings: vector<job_postingst*>`（注释“条目永不删除”，`idx` 即向量下标）、`job_application_binary_heapst`（静态数组 2000 + size，字段 `{applicant, posting_index, value}`），并有虚方法 `cancel_job`（`library/xml/df.job.xml:1779-1807`）。`job` 有 `posting_index`、`completion_timer`（`-1` 当 `unit.counters.job_counter < 0`）、`flags.working/suspend/repeat/item_lost`、`general_refs/specific_refs`、`guide_path`（`df.job.xml:1462-1475,1726-1775`）。完成可能由 `completion_timer` 归零，也可能由工人 `unit_action_data_job.timer` 在删除任务前到期（`EventManager.cpp:228-239`）。
- **洞察**：将“发布需求的槽位”与“任务对象”解耦，槽位永久以便稳定引用；申请用优先堆选人；任务引用采用通用/特定引用对象而非裸指针，便于反向清理（`Job::removeJob` 清理所有反向引用，`Job.h:66`）。
- **可迁移模式**：`Posting{idx, job*, dead}` + `ApplicationHeap[{unitId, postingIdx, value}]`；任务状态机 `Initiated → Started(worker) → Working → Completed/Cancelled`；双计时器兼容不同工作类型。
- **边界与代价**：闭源侧价值公式不可见；posting 永不删除需要定期清理/压缩；两类计时器让外部观察者必须做启发式判定。
- **落点**：WorldBox 式游戏的“建造/采集/搬运/研究”任务可复用 posting/申请堆/双计时器结构，并把完成事件显式广播。

### 精华 6：16×16 区块 + 位域 + 稠密枚举属性表的热数据布局

- **机制**：`map_block` 为 16×16 AoS：`tiletype[16][16]` (uint16)、`designation[16][16]` 与 `occupancy[16][16]`（uint32 位域）、`path_cost/path_tag/walkable/map_edge_distance[16][16]` 寻路缓存、`temperature_1/2`、`lighting`、`liquid_flow`、`region_offset[9]`；动态内容（`block_events`、`items` 为 ID 向量、`flows`）另置（`library/xml/df.block.xml:228-340`）。`tiletype` 是稠密枚举，形状/材质/变体/特殊状态由枚举属性表给出（`df.d_basics.xml:5855-5910,6146`、`library/include/TileTypes.h:150-301`）。
- **洞察**：热字段全部内嵌定长数组避免指针追逐；布尔语义压缩进位域（一次 `whole & mask`）；用枚举属性表而非位运算编码特殊状态，工具无需理解组合逻辑；寻路缓存（直行 256×cost、对角 362×cost）把 Dijkstra/A* 的代价预计算到块内。
- **可迁移模式**：区块 16×16 或 32×32 AoS；`Tile { tiletype: u16; designation_bits: u32; occupancy_bits: u32 }`；属性表/枚举查表函数；`dirty flags + bitmask`。
- **边界与代价**：区域多样性受限于枚举基数；寻路缓存需随地形变更重建；AoS 对“只读某一属性”的全图扫描不如 SoA。
- **落点**：WorldBox 式瓦片地图直接借鉴 `designation/occupancy` 位域与“块内寻路缓存 + 湿/温/流”平行数组；若需大量动态属性再引入 SoA 组件。

### 精华 7：统一的多时间单位定时器 + 周期任务库

- **机制**：`dfhack.timeout(time, mode, cb)` 支持 `frames/ticks/days/months/years`（×1200/×33600/×403200），分别入 `frame_timers`（按 `frame_idx`）与 `tick_timers`（按 `world->frame_counter`）两个 `multimap<int,int>`，回调存 Lua registry 数组；世界/地图卸载取消 tick 定时器；`timeout_until` 用绝对 tick；`timeout_active` 可查/换/取消（`library/LuaTools.cpp:1966-2166`）。`repeat-util.scheduleEvery` 在回调后重排自身并记录耗时（`library/lua/repeat-util.lua:27-50`）。
- **洞察**：把“时间”统一成 tick 与帧两种时钟，Mod 不需要自己维护计数器；世界卸载自动清理避免跨存档泄漏；按单位换算的常量集中在实现里。
- **可迁移模式**：`TimerQueue { multimap<tick, id> game; multimap<frame, id> real; Map<id, callback>; }`；`scheduleEvery(name, period, unit, fn)`。
- **边界与代价**：`ticks` 级定时器在暂停时不推进（符合游戏时间语义）；世界未加载时不能创建；`multimap` 插入 O(log n)；定时回调在模拟线程顺序执行，长回调会拖慢帧。
- **落点**：自研内置 `GameTime` 与 `RealTime` 两套时钟和统一调度器，脚本/Mod 只声明周期与回调。

### 精华 8：状态机事件 + 分层 `.init` 脚本（配置即代码）

- **机制**：`Core::onStateChange` 顺序扇出到 EventManager、建筑缓存、插件、Lua、`handleLoadAndUnloadScripts`（`library/Core.cpp:1817-1933`）；后者把 `SC_WORLD_LOADED/UNLOADED/MAP_LOADED/UNLOADED` 映射到 `onLoad/onUnload/onMapLoad/onMapUnload` 等别名，按排序执行 `dfhack-config/init/default.<name>.init`、用户 `<name>.init` 与存档 `init/` 目录；`SC_CORE_INITIALIZED` 执行 `dfhack.init` 与 `dfhack.default.init`（`Core.cpp:1776-1815`、`data/init/dfhack.default.init`）；存档内 `init.lua`/`init.d/*.lua` 由 `dfhack.lua` 的 `DFHACK_PER_SAVE` 监听（`library/lua/dfhack.lua:1228-1265`）。
- **洞察**：把生命周期钩子从“写代码注册”变成“放文件即可”，默认层与用户层分离，升级不覆盖用户配置；状态事件只在一处被检测和扇出。
- **可迁移模式**：`enum EngineState { WorldLoaded, Unloaded, MapLoaded, ... }`；目录优先级 `default → user → save`；文件名排序决定执行顺序。
- **边界与代价**：脚本执行错误需 `safecall` 隔离；多文件执行顺序隐式依赖文件名；重载逻辑与 mod 激活状态耦合（`loadModScriptPaths` 在世界事件时重算）。
- **落点**：自研提供 `init/`、`world/init/` 与事件别名机制，让 Mod 作者以脚本文件接入“世界加载/存档切换”。

### 精华 9：插件 ABI/版本/全局量三重校验 + 热插拔状态机

- **机制**：`Plugin::load` 检查 `plugin_name/plugin_version/plugin_abi_version/plugin_self/plugin_init/plugin_globals`，ABI 与版本字符串必须一致，`plugin_globals` 每个名字都要在 `VersionInfo` 存在；通过后 `index_lua` 绑定命令/函数/事件表，调用 `plugin_init`；支持 `PS_UNLOADED/LOADING/LOADED/UNLOADING/BROKEN/DELETED` 状态与 `Plugin::reload`（`library/PluginManager.cpp:244-400,522-578,743-797`）。`invoke` 用 try/catch 拦截插件异常并支持 `guard/interactive/unlocked` 标志。
- **洞察**：把“能否加载”与“加载后行为”分阶段，失败在加载期显式报告（缺失符号、ABI 不匹配）；Lua 能力以静态表 `{name, fn}` 导出，C++ 与 Lua 双向桥接成本低。
- **可迁移模式**：`manifest { api_version, name, version, requires }`；`Plugin { init, enable, update, on_state, save/load, rpc }` + 命令表；加载失败回滚到 `PS_UNLOADED`。
- **边界与代价**：版本字符串强绑定意味着每次 DFHack 更新都要重编插件；`loadAll` 在启动时全量加载，未启用插件仍占用映射内存；`plugin_onupdate` 仅看 `plugin_is_enabled`，插件需自行维护启停。
- **落点**：自研的 Mod/插件 manifest 应声明 API 版本与所需能力（组件/事件），版本不匹配时给出可读错误而非崩溃；提供热重载状态机。

### 精华 10：VTableInterpose 的优先级链与子类传播

- **机制**：`DEFINE_VMETHOD_INTERPOSE/IMPLEMENT_VMETHOD_INTERPOSE/INTERPOSE_NEXT/INTERPOSE_HOOK` 宏封装虚表项替换；链接对象按优先级排序，支持多插件叠加与自动摘链，并把钩子传播到继承该虚表项的子类（`library/include/VTableInterpose.h:40-216`、`library/VTableInterpose.cpp:343-600`）。`MemoryPatcher` 负责页权限与回滚（`library/include/MemoryPatcher.h:11-33`）。
- **洞察**：对“只能改虚表、不能改函数体”的场景，链式替换让每个钩子都能选择调用原实现（前后增强）；卸载清理与子类传播解决组合爆炸。
- **可迁移模式**：`HookChain { priority; next; orig; fn_ptr; apply(); remove(); }`；AOP 风格 `before/after/around` 拦截。
- **边界与代价**：无法拦截非虚调用（`VTableInterpose.h:70-84`）；部分方法在工作/渲染线程调用，钩子内不能取锁；虚表索引随版本变化。
- **落点**：自研拥有源码，可直接把修改点设计成显式 `HookPoint`/事件；若需要兼容外部插件，可提供“方法拦截器注册表”，但应带优先级与继承传播语义。

### 精华 11：Overlay 控件框架 + focus 字符串路由

- **机制**：`overlay` 插件用 `viewscreen_overlay<T>` 拦截 18 类 DF 视屏的 `logic/feed/render`（优先级 100），在无弹窗时把输入先给 Lua 控件，消费则吞掉，否则交还原方法（`plugins/overlay.cpp:77-190`）。Lua `OverlayWidget`（继承 `widgets.Panel`）提供 `overlay_onupdate/overlay_trigger/overlay_onenable/overlay_ondisable` 回调；配置存 `overlay.json`；支持 CLI `overlay trigger`（`plugins/lua/overlay.lua:437-640`、`docs/dev/overlay-dev-guide.rst:20-110`）。控件按 `focus` 字符串（如 `dwarfmode/Info/JOBS`）与视图匹配；`Gui::matchFocusString` 按 viewscreen 指针缓存每帧结果（`library/modules/Gui.cpp:919-1000`、`Core.cpp:1677`）。
- **洞察**：焦点字符串形成“界面语义路径”，让插件无需知道具体对象就能在正确界面显示；控件默认不改原有交互，而是“先抢输入、再回退”，对玩家体验破坏小。
- **可迁移模式**：`Widget { onInput(keys): bool; onRender(dc); onUpdate(dt); }` + `FocusPath` 匹配；每帧缓存按对象指针索引并统一失效。
- **边界与代价**：每个 viewscreen 类型需单独 hook；每次 `render` 都进 Lua 有成本；`overlay_onupdate` 每 tick 默认触发需节流；UI 状态每帧变化导致缓存每帧清空。
- **落点**：自研 UI 可把“焦点路径 + 控件树 + 输入先占后回退”做成官方能力，Mod 通过注册控件挂到任意界面。

### 精华 12：旁路持久化（存档旁 JSON）+ 稳定负 ID 的局部借用

- **机制**：DFHack 数据存 `save/current/dfhack-{status,world,entity-N,perf-counters}.dat`：JSON 数组、键 + 7 int + 字符串 + `fake_df_id`，世界实体 ID `-30000`；`multimap<string,...>` 支持前缀/范围查询；保存由 `doUpdate` 检测手动/自动保存触发（`library/modules/Persistence.cpp:202-254,400-432`、`Persistence.h:44-171`、`Core.cpp:1552-1565`）。每瓦片位图借 `block_square_event_world_constructionst` 与负 `fake_df_id` 存放（`library/modules/World.cpp:306-336`）。
- **洞察**：不碰主存档格式，随 DF 版本升级零成本；用（实体 ID，key）分区天然隔离世界/站点/实体；借用 DF 未用的事件类型存放密集位图，避免外部大文件。
- **可迁移模式**：侧车存储 `save/<id>/mods/<mod_domain>/<entity>.json`；`PersistentStore { multimap<key, Entry> }`；`fake_df_id` 仅作局部借用需可重建。
- **边界与代价**：备份/迁移需同时带上侧车文件；无 schema 版本/迁移；二进制打包旧接口已弃用；负 ID 与 DF 对象耦合。
- **落点**：自研应在主存档中内置“按命名空间分区的扩展数据表”并带 schema 版本，比完全旁路更省心；若允许侧车，则提供统一打包与校验。

### 精华 13：PerfCounters 阶段计时 + 外部可读的性能数据

- **机制**：`PerfCounters` 记录 `total_update_ms/update_event_manager_ms/update_plugin_ms/update_lua_ms/total_overlay_ms/total_keybinding_ms`、按事件/插件/重复任务/控件/焦点屏幕的映射与 1000 帧环形历史（`library/include/Core.h:83-131`）；`onUpdate` 各阶段 `incCounter`（`Core.cpp:1679-1695`）；Lua `dfhack.internal.getPerfCounters()` 返回 8 张表（`LuaApi.cpp:4714-4743`）；保存时写 `dfhack-perf-counters.dat`（`Persistence.cpp:245-251`）。
- **洞察**：性能数据与启用/暂停状态一致（暂停时不累计，除非 `ignorePauseState`）；只读暴露给脚本，Mod 可在游戏内定位慢回调。
- **可迁移模式**：`Profiler { stage_timers; per_plugin; per_event; ring_buffer(1000); }` + `getSnapshot()` 脚本 API。
- **边界与代价**：`getTickCount` 毫秒粒度；每 tick 多次计时有小开销；环形历史与映射内存随插件数增长。
- **落点**：自研模拟循环一开始就内置分阶段计时与脚本可读快照，为 Mod 生态与性能治理提供统一口径。

### 精华 14：Protobuf RPC——方法绑定、权限标志与增量哈希同步

- **机制**：TCP + 8 字节 magic 握手 + `{int16 id, int32 size}` 头 + protobuf；id 0 `BindMethod`、id 1 `RunCommand`；回复码 RESULT/FAIL/TEXT/QUIT；服务端 `remote-server.json` 默认 `allow_remote=false` 仅绑 `127.0.0.1`；函数标志 `SF_ALLOW_REMOTE/SF_DONT_SUSPEND/SF_CALLED_ONCE`（`library/include/RemoteClient.h:41-95`、`library/proto/CoreProtocol.proto`、`library/RemoteServer.cpp:470-518`、`RemoteServer.h:44-52`）。RFR 用约 40 个方法 + `fletcher16` 对 tiletype/designation/building/spatter/item 哈希，只发变化块（`plugins/remotefortressreader/remotefortressreader.cpp:248-289,621-767`）。
- **洞察**：用方法名换稳定 id 的绑定协议，让核心与插件都能追加方法而无需全局重编号；增量哈希把“每帧推全图”降为“只推变化”，并有 `ResetMapHashes` 处理客户端重连。
- **可迁移模式**：`BindMethod(name, in_type, out_type) -> id`；`ServerFunction { flags; execute(stream, in, out) }`；按块/实体 hash 缓存上次发送值。
- **边界与代价**：64MB 单消息上限；FAIL 复用 size 字段放错误码；远程方法安全性靠作者声明；哈希计算本身有成本且需按需调用。
- **落点**：自研若做 Web/外部地图可视化或机器人接口，采用“绑定 + 权限标志 + 增量校验和”三件套；内部 Mod API 则不必走 TCP。

### 精华 15：宏观历史模型——事件流 + 多态链接 + 多索引向量 + 事件集合

- **机制**：`world_history` 存 `events`、`events_death`、`relationship_events(+supplements)`、`figures`、`event_collections.all` + 18 种类型向量、`eras`、`intrigues`、按角色缓存 `hf_megabeasts/hf_artists/hf_poets/...`、知识首次发现位 `knowledge_scholar_flags_0..13`（`library/xml/df.history.xml:233-320`）。历史人物与实体/地点的关系是多态链接对象：`histfig_entity_link` 派生 member/mercenary/slave/prisoner/enemy/criminal/position/occupation/squad 等，`histfig_site_link` 类似（`df.history_figure.xml:813-902`）。
- **洞察**：用“不可变事件 + 链接对象 + 派生索引”表达演化史，查询某类关系只需遍历对应向量；关系独立成对象可带起止时间与元数据，不污染主体字段。
- **可迁移模式**：`HistoryEvent { id, type, year_tick, actors[] }`；`Collection { type, event_ids[] }`；`Link { kind, subject, target, role, since, until }`；按角色缓存的 ID 向量（索引在写入时维护）。
- **边界与代价**：对象数量大、全量扫描贵（`EventManager.cpp:417-420` 在加载时扫全部 figures）；多索引需保证与主体同步；文本/关系版本迁移复杂（`relationship_events` v0.47.01 拆分）。
- **落点**：WorldBox 式“文明演化/战争/名人”可用事件溯源 + 关系链接模型，再按常用查询建缓存向量；避免在实体上堆几十个关系字段。

### 精华 16：世界生成——参数化分布 + 拒绝采样 + 阶段机 + 中观边缘插值

- **机制**：`world_generatorst.state` 11 阶段（Initializing…Finalizing…Done），失败按 `map_reject_type` 分类重试并累计 `num_rejects`（`library/xml/df.region.xml:863-895`、`df.d_basics.xml:3164-3205`）；`worldgen_parms` 定义宽高、四类种子、高程/降雨/排水/野蛮度/火山活动阈值与频率数组、洞穴层参数与文明/巨兽数量上限（`df.region.xml:45-160`）；`region_map_entry` 数值范围：高程 0–99 海洋/150+ 山脉、温度 10000 Urists=0°C、邪恶/野蛮度三档（`df.region.xml:278-323`）；`world_region_details` 以 17×17 网格与边缘优先级规则把世界格插值到出发格（`df.region_midmap.xml:107-175`）。
- **洞察**：生成器先验分布 + 验收函数保证世界“可用”，而不是只追求好看；分阶段保存状态便于失败回退与重试；世界格→中观格→瓦片的三层分辨率统一。
- **可迁移模式**：`for attempt in 1..N { generate(params, seed); if !verify() { record_reject(); continue } }`；`WorldCell { elevation, rainfall, temperature, drainage, savagery, evilness, volcano, geo_index }`；中观 17×17 边缘插值。
- **边界与代价**：生成公式（噪声/侵蚀/河流）在闭源侧，参数名称可读但数学不可见；重试次数受时间限制。
- **落点**：自研世界生成可照搬“参数数组 + 验收拒绝采样 + 阶段状态机 + 三层分辨率”；中观边缘插值思路可用于世界地图→区域地图→局部地块的过渡。

### 精华 17：DF 以 `cur_year_tick` 取模做分片调度，timestream 需逐项补偿计数器

- **机制**：`timestream.cpp:100-116` 的 `TICK_TRIGGERS` 注释列出 DF 挂在 `cur_year_tick` 余数上的全局任务：`%10==0` 季节 tick、`%100==0` 作物/情绪/小地图/腐烂、`20/40/80 mod 100` 建筑/墓穴/监禁更新、`40 mod 1000` 清理种子、`%50 ∈ {25,35,45}` 库存/背包/工作拍卖、`%100==99` 新工作创建；且 DF 每 tick 按 `%50` 扫描 1/50 的物品。`timestream` 计算 `desired_timeskip = target/real - 1`，用 `TICK_TRIGGERS`/`birthday_triggers`/`tick_coverage[50]` 保护触发点，然后 `*cur_year_tick += timeskip; *cur_year_tick_advmode += timeskip*144` 并批量调整单位/活动/建筑/蛋的计数器（`plugins/timestream.cpp:118-158,286-340,708-757`）。
- **洞察**：不设“年度结算”大循环，而是把周期任务分片到不同余数上，减少单 tick 峰值；每个动作带 own counter 递减，天然支持变速与存档（只需存计数器）。
- **可迁移模式**：`tick % N` 分片任务表（把不同系统散到不同余数）；实体行为用 `timer` 计数器而非时间戳判定；时间倍率需同时缩放计数器或改为“真实时间戳 + 速率”。
- **边界与代价**：取模调度表是隐式契约，外部工具必须知道全部余数；变速必须枚举所有计数器，新版本易漏；冒险模式另有 144 倍率。
- **落点**：自研若用“计数器递减”模型，应把调度表集中成数据并暴露给调试/加速系统；或直接采用“事件时间戳 + 全局时间倍率”避免补偿难题。

### 精华 18：Lua 脚本环境隔离、`--@` 元数据、热重载与沙箱

- **机制**：`Lua::Open` 建 `dfhack` 全局、事件元表、移除 `io.popen`/`os.execute`、拆分 `BASE_G` 只读基环境（`library/LuaTools.cpp:1836-1965`）；`dfhack.lua` 为每个脚本维护 `Script {env, mtime, run}`，按 mtime 判断是否重编译；解析头部 `--@` 标志（`enable`、`module`、`alias`、`alias_count` 等，`Script:get_flags`，`dfhack.lua:988-1010`）；`run_script_with_env` 支持模块环境与别名链路（`1078-1135`）；`script_environment` 共享模块；`script-manager` 扫描可启用模块脚本的 `isEnabled()`（`script-manager.lua:15-75`）。
- **洞察**：脚本即命令且按需热重载，开发迭代快；`--@` 元数据让同一份文件既可以是命令、模块或可启用插件；只读基环境防止脚本全局污染。
- **可迁移模式**：`ScriptManager { load(name) -> env; flags; compiled; mtime }`；`--@` 注释头 → 配置字典；命令名到文件路径解析。
- **边界与代价**：mtime 依赖文件系统精度；脚本仍可能通过 `dfhack.internal` 触碰底层内存（沙箱只是防止 spawn 子进程）；`alias` 有最大 10 次限制。
- **落点**：自研 Mod 脚本系统采用“环境表 + 元数据头 + 热重载 + 命令映射”，把脚本能力分级（纯数据 API / 世界读写 / 原生扩展）。

### 精华 19：版本适配四层防线

- **机制**：(1) XML 布局字段带 `since='vX.Y.Z'`（`df.job.xml:1731`、`df.unit.xml:3178` 等）；(2) `symbols.xml` 按 OS/MD5/PE 匹配版本与地址表（`library/include/VersionInfo.h:31-140`）；(3) 启动时 `sizeof(world/game/plotinfo/gps)` 与全局表比对（`Core.cpp:1204-1247`）；(4) 插件 ABI 版本 + 版本字符串 + `REQUIRE_GLOBAL` 全局量校验（`PluginManager.cpp:310-365`）。
- **洞察**：不把“版本兼容”寄望于单一检查，而是编译期（布局）、加载期（符号/ABI）、运行期（结构大小）三层兜底；失败即明确报错并给出修复指引（`git submodule update`）。
- **可迁移模式**：`format_version` + `api_version` + 运行期自检 + `since` 迁移表。
- **边界与代价**：重编依赖强；符号匹配失败时启动失败；`--skip-size-check` 为特殊流程留洞；`symbols.xml` 需随 DF 发布维护。
- **落点**：自研应把版本字段写入所有持久化结构，加载时逐级校验并执行迁移；Mod API 用语义版本与能力声明。

### 精华 20：可插拔 GUI 钩子与 `Pen` 绘制单元

- **机制**：`GuiHooks.h`（`GUI_HOOK_DECLARE/DEFINE`）与 `Screen::Hooks::set_tile`、`Gui::Hooks::depth_at/dwarfmode_view_dims` 允许插件覆写绘制/深度/视图尺寸（`library/modules/Screen.cpp:241-245`、`Gui.h:229-236`）；`Screen::Pen` 统一字符/图形瓦片/颜色/上下层标志，`paintTile/readTile/paintString` 直接写入 `gps` 缓冲（`Screen.h:71-147,229-337`）；`dfhack_lua_viewscreen` 把 Lua 表变为 `df::viewscreen`（`Screen.h:378-427`）。
- **洞察**：把“绘制一个单元格”抽象为值对象 `Pen`，即可用同一接口覆盖文本与图形模式；钩子采用 `DECLARE/DEFINE` 链，让多个插件可以叠加覆写（明确优先级）。
- **可迁移模式**：`CellPen { glyph, fg, bg, tile, tile_mode }`；`HookRegistry<fn_ptr>`；`VirtualScreen { render(cb), feed(keys), logic() }`。
- **边界与代价**：依赖 DF 内部 `gps` 缓冲布局（`g_src-notes.rst` 记录了若干越界/标志位 bug）；每次 `paintTile` 需查屏幕缓冲；高层 UI 仍要靠 Lua 控件框架。
- **落点**：自研 UI 用不可变 `DrawCommand`/`Pen` 与虚拟屏幕接口；为 Mod 提供显式钩子点注册，而不是叫插件改虚表。

---

**自检（quality-gate 摘要）**：精华 1–20 均对应源码可验证机制；每条给出适用边界与代价；被否路线与踩坑见 `notes/rejected/architecture/2026-12-17-pgo-lto-luajit-for-dfhack.md` 及 `REPORT.md §12`。缺口：部分“设计洞察”对闭源算法（生成公式、工作价值）只能推断，已在正文与 `APPENDIX.md §G` 标注。
