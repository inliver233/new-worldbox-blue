# 35-dfhack 精炼摘要

- 项目：DFHack | 来源：https://github.com/DFHack/dfhack | commit：1f5f5ba112b2c5ef218a3d62c789adb16f88541e | 许可证：Zlib 为主，部分 MIT/BSD（`LICENSE.rst:10-18`）
- 技术栈：C++17 核心库 + 53 个 C++ 插件 + Lua 5.3 脚本 + XML 结构 IDL 代码生成 + DF 官方 `dfhooks` 钩子 | 规模：2389 个文件（含只读子模块），`library/` 约 3.4 万行、`plugins/*.cpp` 约 5.4 万行、442 个 `scripts/**/*.lua`、130 个结构 XML 约 6.5 万行
- 架构范式：进程内钩子 + 声明式结构 IDL 生成反射 + 协作式暂停锁 + 轮询差分事件总线 + C++ 插件/Lua 脚本双扩展面
- 一句话定位：DFHack 是《矮人要塞》的进程内内存访问与修改框架，用 XML 描述游戏结构并生成 C++/Lua 反射，通过 `dfhooks` 与 vtable 拦截把闭源模拟器的内部状态变成脚本、插件与远程客户端可编程的表面（`README.md:8-9`、`docs/dev/Dev-intro.rst:36-50`）。
- 成熟度：活跃（最近提交 2026-12-16；文档与 XML 已覆盖 v50/v53 `g_src` 开源部分，`docs/dev/g_src-notes.rst:1-15`；仓库根 `AGENTS.md:1-4` 自述存在未维护插件）

## 五大精华
1. **结构 IDL 单一事实源**：`library/xml/df.*.xml` 描述全部已知结构（含 `since`/`ref-target`/`instance-vector`/`key-field`），`codegen.pl`/`StructType.pm` 生成 C++ 头与 Lua 元数据，运行时只留 `symbols.xml` 的地址与虚表；`find(id)` 由 `instance-vector` 自动生成二分查找（`library/xml/StructType.pm:72-100`、`library/xml/df.block.xml:228`、`library/include/DataDefs.h:82-135`）。
2. **协作式核心锁**：模拟线程每帧末 `CoreWakeup.wait(toolCount == 0)` 让路，外部线程用 `CoreSuspender` 先登记 `toolCount` 再取递归锁，最外层释放清 Lua 栈；`ConditionalCoreSuspender` 尝试 100ms 拿不到就放弃，渲染线程被断言禁止取锁（`library/Core.cpp:1663-1664`、`library/include/Core.h:412,468-545`、`docs/dev/CoreSuspender.rst:26-40`）。
3. **VTableInterpose 优先级链**：不改二进制，通过替换虚表槽拦截原版方法，`IMPLEMENT_VMETHOD_INTERPOSE_PRIO` 支持多拦截器按优先级串成链，并按类层次自动传播到子类；`overlay` 以优先级 100 拦截 18 类 viewscreen 的 `logic/feed/render`（`library/VTableInterpose.cpp:418`、`library/include/VTableInterpose.h`、`plugins/overlay.cpp:115-119`）。
4. **轮询式事件管理器**：不侵入模拟循环，用高水位 ID、快照差分与 `freq` 节流推导 15 类事件（TICK/工作/单位/物品/建筑/病症/入侵/报告等），工作完成判定同时看 `completion_timer` 与工人 `unit_action` 的动作计时器，每种事件用 `eventLastTick` 记住上次触发时间（`library/modules/EventManager.cpp:427,557`、`library/include/modules/EventManager.h:22-40`）。
5. **写时缓存 + 旁路持久化**：`MapExtras::MapCache` 以区块脏位/位图缓存修改，`WriteTiles`/`WriteVeins`/`Write` 分级落盘，`WriteAll()` 统一回写并清理失效设计任务（`library/modules/MapCache.cpp:581,685,782,1354`）；存档时另写 `save/current/dfhack-*.dat` JSON，并用 `WORLD_ENTITY_ID=-30000` 与 `-101` 起的负数伪 ID 借位（`library/modules/Persistence.cpp:57,202`、`library/include/modules/Persistence.h:194`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **结构 IDL 生成反射**：同一份 XML 同时喂给 C++ 布局、Lua 元表与 `find()` 索引，版本差异用 `since` 字段标注（`library/xml/StructType.pm:72-100`）。
- [Must] **固定暂停点 + 批量进入**：模拟线程只在帧末一个确定点让出，外部工具通过 RAII 锁批量进入，避免到处加锁（`library/Core.cpp:1631,1663-1664`）。
- [Must] **写时缓存与统一回写**：工具只改内存副本，脏位决定回写范围，并在回写前使派生任务失效（`library/modules/MapCache.cpp:782,1354`）。
- [Should] **轮询差分事件总线**：对没有回调接口的闭源循环，用“高水位 ID + 快照差分 + 每类事件最小 `freq`”推导事件，并公开已知启发式边界（`library/modules/EventManager.cpp:557`）。
- [Should] **存档旁路数据**：不碰原生存档格式，按世界/实体分文件写 JSON，用负数 ID 扩展位图空间（`library/modules/Persistence.cpp:202`、`library/modules/Persistence.cpp:57`）。

## 避坑与不要照抄 Top 3
- **轮询启发式会误报且可能藏静态 bug**：工作完成靠 `completion_timer` 与动作计时器双来源推断（`library/modules/EventManager.cpp:557`）；报告事件里 `reportStr.find("severed part")` 未与 `npos` 比较，条件大概率恒真（`library/modules/EventManager.cpp:1306`）。自研应优先在模拟侧提供显式事件点。
- **文档会与实现漂移**：性能计划写 `LUA_MASKCOUNT, 256`（`docs/dev/performance-plan.rst:101-102`），代码实际是 `16384`（`library/LuaTools.cpp:509`）；`CoreSuspender.rst` 也自承 Lua API 文档有过时建议。引用文档结论前必须回代码核对。
- **不要照抄“进程内改闭源内存”的脆弱面**：临时 assert（`library/modules/Maps.cpp:690`）、依赖未维护插件与手工虚表布局的代码，版本升级即碎；自研应把可扩展点做成显式接口而非内存布局依赖。

## 独特亮点（其他项目没有的）
- `dfhooks` 官方 8 个导出钩子（preinit/init/shutdown/update/prerender/sdl_event/sdl_loop/ncurses_key）与 `dfhooks_priority` 链加载，使 DFHack 能在 Linux 开源 DF 构建中与其它钩子库共存（`library/Hooks.cpp:19,43-114`、`docs/dev/g_src-notes.rst:260-320`）。
- `timestream` 用质数触发表 `TICK_TRIGGERS` 与 `%50` 扫描覆盖钳制，加 `deficit` 误差补偿安全加速时间（`plugins/timestream.cpp:103,743`）。
- RemoteFortressReader 用 fletcher16 增量哈希只推变化区块（`plugins/remotefortressreader/remotefortressreader.cpp:651`）。
- `overlay` 用 Lua 控件叠加原版界面并给出 `overlay.json` 声明式配置，`focus` 字符串（如 `dwarfmode/Info/JOBS`）按帧缓存匹配，避免每帧重新计算层级路径（`plugins/overlay.cpp:77,153`、`library/modules/Gui.cpp:919-949`）。
- 世界生成参数、`region_map_entry` 数值分档（0–99 海洋、100–149 其他、150+ 山脉；10000 Urists=0°C）与 `world_generatorst` 11 阶段均被 XML 注释固化，成为可查询的逆向知识库（`library/xml/df.region.xml:45,278,863`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 给模拟器预留“每帧固定暂停点 + 批处理入口”，所有编辑器/模组/网络请求都在该点串行化，比散落锁好验证；让写入方声明“修改意图”而不是直接改数组。
- 用一份 IDL 同时生成运行时反射、存档序列化、调试面板与模组 API 元数据，版本差异用字段标注表达。
- 事件用“轮询差分 + 节流”作为兜底，但核心玩法事件应显式派发，避免把启发式误报带给上层；差分要有快照清理与伸缩处理（对照 `seenJobs` 在任务数收缩时重建，`library/modules/EventManager.cpp:557`）。
- 所有世界修改收敛到写时缓存层，由它负责使派生缓存（寻路可达性 `walkable`、光照、设计任务）失效，禁止模组直接改底层数组；把“脏位 + 统一回写”做成唯一出口。
- 旁路存档带 schema 版本与迁移函数，避免像 DFHack 旁路数据那样无版本字段；跨版本字段靠 IDL 的 `since` 注解与运行时 `sizeof` 自检兜底（`library/DataStatics.cpp:1-32` [推断]）。

## 局限与未验证项
- 子模块 `depends/dfhooks`、`plugins/stonesense`、`depends/clsocket`、`depends/lua` 为空或未读，相关结论依据文档与调用点 [推断]；53 个 C++ 插件中仅精读了 overlay/timestream/eventful/RFR 等代表，其余仅做概览。
- 生成的 C++ 头（`library/include/df/*.h`、`df/static.inc`）不在仓库，`find()` 生成结果只对照了 `StructType.pm` 模板段。
- DF 闭源算法（世界生成、工作申请排序、单位 AI）不可见；未编译或运行 DFHack，锁延迟、事件误报率、拦截成功率均未实测。
- 报告与笔记中的行号基于 commit `1f5f5ba` 的当前工作树，子模块 `library/xml` 与 `scripts` 为只读参照，若更新需重跑锚点校验。
- 生成的 C++ 头与 Lua 元数据不在仓库；性能数字来自单次 VTune 采样（`docs/dev/performance-plan.rst:14-44`），不可外推。

## 关键源码路径
- `library/Core.cpp:1519,1631` — `doUpdate`/`Update` 主循环与让路点
- `library/include/Core.h:468` — `CoreSuspender` 与 `ConditionalCoreSuspender`
- `library/modules/EventManager.cpp:427` — 事件调度入口；`:557` 工作完成启发式
- `library/modules/MapCache.cpp:1354` — `WriteAll` 统一回写
- `library/VTableInterpose.cpp:418` — 虚表拦截应用与优先级
- `library/modules/Persistence.cpp:202` — 旁路存档写入
- `library/LuaTools.cpp:1836` — `Lua::Open` 沙箱与 API 注册
- `library/xml/df.block.xml:228` — `map_block` 结构定义
- `plugins/timestream.cpp:103` — 时间跳跃触发表
- `plugins/remotefortressreader/remotefortressreader.cpp:651` — 增量哈希

## 置信度与推荐精读指数
- 置信度：高（核心路径精读 70+ 文件、REPORT 与 APPENDIX 锚点经脚本校验 0 越界；闭源与未运行部分已列局限） | 精读指数：★★★★★ | 原文报告：`reports/35-dfhack/REPORT.md`（约 22658 中文字）
