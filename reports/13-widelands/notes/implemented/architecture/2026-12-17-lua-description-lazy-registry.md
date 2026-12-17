# Agent Note: Lua 描述的两阶段懒加载注册表与生产程序 DSL

Status: implemented

## Problem

Widelands 的内容量很大：5 个部落（amazons / atlanteans / barbarians / empire / frisians）各有工人、建筑、船只、物资与初始化脚本；世界对象（地形、资源、生物、矿石）同样由 Lua 描述；Add-on 还能以目录方式叠加新的世界/部落内容。如果启动时执行并解析全部 Lua 脚本，加载时间过长；如果完全不建立全局名字表，UI、AI、存档与场景脚本又无法引用“尚未加载的对象类型”。同时，玩家与 Mod 作者需要以数据定义生产配方、工人行为与建筑属性，而不想改 C++。

需要同时满足：

1. **启动成本可控**：只加载游戏真正用到的描述；
2. **全局可枚举**：注册名字先于描述存在，索引稳定，供存档与存档兼容使用；
3. **可扩展与可覆盖**：Add-on 能在固定钩子点替换/跳过既有定义，且可声明多人安全性（`sync_safe`）；
4. **类型安全**：Lua 表的字段由 C++ 侧强类型绑定读取，错误早暴露；
5. **行为可数据化**：生产配方、条件跳转、工人动作能用简洁的 Lua 指令表达并由 C++ 解释执行，避免运行期热点落在 Lua 虚拟机上。

## Decision

**注册与加载分离（两阶段）**：每个对象目录有一个只包含几行元数据的 `register.lua`（如 `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/register.lua:1-3`），仅提供类型/目录/名称/属性；`DescriptionManager::register_directory` 与 `register_description` 负责扫描与登记（`src/logic/map_objects/description_manager.cc:74-210`），但此时不执行真正的 `init.lua`。`Descriptions::ensure_tribes_are_registered` 先把 5 个部落登记好（`src/logic/map_objects/descriptions.cc:551-572`）；真正需要某描述时（加载建筑/单位/地形，或查询其属性）才触发 `load_description` / `load_description_on_demand`（`src/logic/map_objects/description_manager.h:51-101`，`description_manager.cc:246-280`），把对应脚本交给 `LuaDescriptions::new_*_type`（`src/scripting/lua_root.cc:831-935`）构造 C++ 描述对象。

**注册记录结构**：`DescriptionManager::RegisteredObject{script_path, attributes, caller}` 保存脚本路径、属性与调用者（`src/logic/map_objects/description_manager.h:50-115`）；`registered_descriptions_` / `registered_scenario_descriptions_` / `registered_attributes_` / `descriptions_being_loaded_` / `loaded_descriptions_` / `load_order_` 跟踪生命周期，并防循环依赖。

**覆盖策略**：Add-on 的注册可带 `__skip_if_exists`（已有则跳过）或 `__replace_if_exists`（已有则替换），二者互斥且仅 Add-on 可用（`src/logic/map_objects/description_manager.cc:132-180`）。Add-on 的 `preload.lua` 在所有注册前运行（`descriptions.cc:77-95`），`postload.lua` 在全部描述加载后由 `EditorGameBase::postload_addons` 运行（`src/logic/editor_game_base.cc:300-330`），后者可调用 `wl.Descriptions():modify_unit(type, name, property…, value…)` 修改既有描述（`src/scripting/lua_root.cc:943-960` 的 RST 文档明确它仅限 tribes/world 类 Add-on 的 postload 使用）。

**生产程序 DSL**：生产建筑 `init.lua` 的 `programs` 块写形如 `"consume=log 2"`、`"callworker=carrier"`、`"produce=planks:2"`、`"return=skipped"` 的指令（样例见 `data/tribes/buildings/productionsites/barbarians/lumberjacks_hut/init.lua:5-67`）；`ProductionProgram` 解析为 `Action` 向量（`src/logic/map_objects/tribes/production_program.cc:447-450,746-800,1231-1410`），`ProductionSite::act()` / `program_act()` 逐条执行（`productionsite.cc:851-923`），动作可返回 fail/skip/complete，失败时 `program_end` 并做 10 s 退避（`productionsite.cc:1106-1185`）。工人的 `WorkerProgram` 是同类机制（`src/logic/map_objects/tribes/worker_program.h:31-135`）。

**脚本状态存档**：场景/战役的 Lua 全局变量由 `MapScriptingPacket` 使用 Eris 的 `globals.dump/undump` 整块保存与恢复（`src/map_io/map_scripting_packet.cc:90-147`）；允许持久化的 C++ 对象需经 `persist_object/unpersist_object` 白名单序列化（`src/scripting/persistence.cc:151-300`）；Lua 协程/定时器通过 `data/scripting/coroutine.lua:36-77` 与 `LuaCoroutine::resume`（`src/scripting/lua_coroutine.cc:70-90`）在引擎内调度，且 `LuaCoroutine::resume` 先持 `kLua` 再持 `kObjects` 以保证锁序。

## Alternatives considered

- **启动时全量 `require` 所有 Lua 描述**：实现最简单（一个循环加载全部文件），但 2,314 个 Lua 文件、11 万+行数据在每次启动（含测试/编辑器/联机客户端）都跑一遍显然不可接受，且 Mod 覆盖与按需加载难以协同。
- **纯 C++ 硬编码全部内容表**：性能最好、类型安全，但 5 个部落的每种建筑/工人/生产链都进代码，数据工作者无法参与平衡；Add-on 也无法实现。数据驱动是这个项目社区内容生态的基础。
- **把 `init.lua` 全量加载进 Lua 表，运行期直接调用 Lua 函数执行生产逻辑**：最灵活，但生产动作每 30 s/每次消耗都在 Lua 虚拟机里跑，性能与确定性（GC、表遍历顺序）都不可控；Widelands 选择“Lua 只做声明，解析成 C++ `Action` 对象”。
- **单一注册表 + 后加载覆盖（无 skip/replace 属性）**：无法区分“Add-on 有意替换”与“重复注册错误”；显式属性让冲突在加载期报错并记录调用者。
- **Add-on 只能改数值表（YAML/JSON 配置）**：表达力不足以新增单位或重写生产程序；Widelands 选择“在固定钩子点执行任意 Lua”，并用 `sync_safe` 与启动前提示控制多人风险。

## Consequences

**收益**：

- 启动/读档仅加载用到的描述，地图与编辑器的打开速度可接受；5 个部落与 Add-on 共享同一注册机制。
- 注册索引先分配、描述后填充，使存档里可以稳定引用类型索引；`load_order_` 与循环检测避免相互依赖导致的部分初始化。
- Add-on 的 `preload.lua` / `postload.lua` / `modify_unit` 构成清晰的扩展点，无需改 C++；`__skip_if_exists` / `__replace_if_exists` 在加载期就能发现冲突。
- 生产 DSL 让内容作者只写数据；执行在 C++ 的 Action 对象里，性能可预期、行为可存档（`Program` 与栈帧状态随建筑保存）。
- Lua 全局环境 + 白名单对象的持久化让场景/战役脚本的任意状态可存档，而不是只保存引擎对象。

**代价与边界**：

- 两阶段注册要求脚本作者把“元数据（register.lua）”与“定义（init.lua）”分开，漏写/路径错误可能延迟到运行期才发现；注册顺序与覆盖规则需要文档与报错信息支持。
- `modify_unit` 目前只支持“有限属性集”（RST 文档自述），新增可修改属性要改 C++ 与绑定；修改后依赖缓存/校验和可能不自动失效[推断]。
- 描述对象在 C++ 中有大量交叉引用（地形 `is` 与 `valid_resources`、AI hints、生产链），任意一个描述替换后需重新校验引用；`description_manager` 的 `check` 回调只覆盖部分。
- 生产程序是“线性指令+固定谓词”的能力集，复杂条件仍需新增 C++ Action；`WorkerProgram` 与 `ProductionProgram` 的解析器存在重复模式。
- `init.lua` 的 Lua 表字段校验集中在 `LuaDescriptions` 绑定里，少写或写错类型可能在加载该对象时才崩溃；Lua 错误定位依赖堆栈与调用者信息。

**对其他决定的关系**：本决定与 [命令队列时间轮](../../implemented/architecture/2026-12-17-command-queue-time-wheel.md)（生产/工地调度依赖 `CmdAct`）及 [双线程帧锁](../../implemented/architecture/2026-12-17-two-thread-gross-lock-borrowing.md)（Lua 锁序）相接。对自研 WorldBox-like 的落点：把数据分为“注册元数据（轻、可枚举）”与“定义脚本（重、懒加载）”两阶段；Mod 钩子只设两个固定点；行为定义用少量强类型动作而非通用脚本。
