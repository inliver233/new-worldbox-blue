# 专题 04：架构范式对比：ECS vs Actor vs 数据驱动 vs OOP

> 专题定位：为《新世界盒》回答“模拟内核用什么骨架、模块怎么切、层间怎么解耦、系统爆炸怎么治、何时才该混入 ECS/Actor/脚本”这五个选型问题，并给出可直接落盘的 crate 划分、数据流与 I-01 脚本 API 边界。 | 核心相关项目：14-space-station-14、06-rim-rs、02-gaia-maker、16-veloren、19-citybound、12-mindustry、18-cataclysm-dda、13-widelands、23-thrive、27-neighborly、10-project-porcupine、07-keeperrl、08-dwarfcorp、17-project-alice、01-ashfolk、03-worlds（旁证：04-songs-of-foss、05-stella-dei、09-goblin-camp、11-porcupine-fork、15-ss14-docs、20-powder-toy、21-sandspiel、22-sands-of-rust、24-alien、25-fantasy-map-generator、26-worldengine、28-cultivation-world-sim、31-neomodloader、32-worldbox-mcp、33-zhulu-rebuild、34-worldbox-multiplayer、35-dfhack、36-df-structures、w01/w02/w06） | 置信度：高（回查 30 份 `REPORT.md` §7/§1、14 份 `DEEP_DIVE_*` 与摘要、9 篇 `notes/` 决策与被否记录、43 份 `SUMMARY.md` 的范式行；110 余条源码锚点已回读 `repos/` 逐条核验行内容）

## 一句话结论

内核用“**显式 SoA 列 + 世代槽位 + 固定阶段管线 + 定向事件/命令队列**”的数据导向混合范式；ECS 只做视图层与在场表现，Actor 只做外围服务，脚本层只读观察并发意图。

## 执行摘要（≤600 字）

项目群给出的第一条共识是“**没有纯范式赢家，只有分层配比**”：`14-space-station-14`（SS14）以 ECS + 定向事件 + YAML 原型撑起 316 个 Server 系统与 11,537 个原型；`23-thrive` 用纯模拟 ECS + 属性生成时间表 + 表现投影；`16-veloren` 把在场实体交给 specs ECS、把全图 NPC 交给非 ECS 的 `rtsim` 表；`06-rim-rs` 的内核是“大 `Sim` + 固定阶段 + XML Def/ThinkTree”，Bevy ECS 只做前端；`02-gaia-maker` 用单个 `Planet` 资源 + 28 个阶段函数 + SoA 双缓冲，明确否决“逐格 ECS”；`01-ashfolk` 明确“No ECS、worker 内无事件总线”；`19-citybound` 是唯一纯 Actor 项目，但车流仍聚合为车道内的值数组，且被否“每车道一线程”；`18-cataclysm-dda`、`07-keeperrl`、`08-dwarfcorp`、`13-widelands` 证明 OOP 对象图 + 数据工厂 + 固定 tick 边界足以支撑多年内容规模，代价是全局单例与巨类。

共识：① 模拟核心引擎无关、可无头；② 内容数据驱动 + 继承 + 加载期校验；③ 顺序必须显式（写死阶段表或声明式拓扑并启动期校验）；④ 跨模块通信优先定向事件/命令队列而非直接互调；⑤ 重系统一律“分频 + 错峰 + 预算 + 可续状态机”，不是另开线程；⑥ 更新期禁结构修改，走缓冲/延迟队列；⑦ 代码生成替代样板；⑧ 热点用原生代码，脚本只放边缘。

最大分歧四组：ECS 是否当数据库（G01）、ECS/Actor/数据驱动 OOP 谁做骨架（G04）、模拟内嵌渲染 vs 引擎无关核心（G13）、单线程确定性 vs 并行（G16）；另有“声明式数据 vs 运行时脚本”（G09）与“代码生成 vs 手写”。裁决：**《新世界盒》内核不用 ECS 当数据库**，采用与 ext-research-sim-foundations 一致的显式 SoA + 世代槽位；ECS 只在 `wb_app` 管可见精灵；Actor 只留作未来联机/多节点可选外层；脚本层独立为 `wb_script`，只消费只读 `Observation`、发出带预算的 `Intent`，不回写世界。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 14-space-station-14 | 句柄实体 + 纯数据组件 + 单例系统；定向/广播事件总线；构件型分发表；IoC；YAML 原型；预测回滚 | 强 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` | 316 Server/776 Shared/79 Client 个 `EntitySystem`、11,537 个实体原型、4,179 处 `SubscribeLocalEvent<`；事件按 `(CompIdx,EventIdx)` 建表、首次在某构件型触发时缓存处理器数组；系统间仍有 2,233 个 `[Dependency]` 字段 |
| 15-ss14-docs | SS14/Robust 官方文档：ECS 红线、IoC、原型、沙箱 | 强 | `15-ss14-docs:SUMMARY.md:3`；`reports/15-ss14-docs/REPORT.md:271-300` | “E/C 架构不再接受”；组件无逻辑、Method Event 被禁（被否记录）；Shared 只依赖 Shared；客户端可下载程序集须 IL 验证 + 白名单 |
| 06-rim-rs | 无引擎依赖的 `Sim` + `sim/*.rs` 过程式 driver + XML Def/ThinkTree；Bevy 0.19 仅前端 | 强 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:654`、`:729`、`:1356`；`06-rim-rs:crates/rimworld_app/src/main.rs:116`、`:152` | 模拟单线程、零 Bevy/零 rayon；Bevy 侧一个 `SimState` Resource + `FixedUpdate` 循环 `sim.tick()`；被否“模拟搬进 Bevy ECS + 中央工作队列” |
| 02-gaia-maker | 单 `Planet` Resource + `Sim` SoA 双缓冲 + 阶段函数 + RON 查表；Bevy 外壳 | 强 | `02-gaia-maker:src/planet/mod.rs:135`、`:154`；`02-gaia-maker:src/manage_planet.rs:79`；`02-gaia-maker:src/planet/heat_transfer.rs:54` | 128×64=8,192 格同构网格；没有一个 tile 是 ECS Entity；被否“逐格 ECS 实体 + 个体智能体”；并行闭包内 `get_rng()` 破坏可复现 |
| 16-veloren | 在场 specs ECS + 离屏 `rtsim` 表（`Rule` trait + 事件绑定）+ AI 组合子 + RON 资产 | 强 | `16-veloren:rtsim/src/lib.rs:56`、`:162`、`:236`；`16-veloren:rtsim/src/rule/mod.rs:28`；`16-veloren:rtsim/src/data/mod.rs:37` | rtsim 明确拒绝 ECS；被否“未加载 NPC 常驻休眠 ECS 实体”（全图 1024×1024 chunk、组件无统一序列化）；`CURRENT_VERSION=11` 不符即重建 |
| 19-citybound | 纯 Actor（kay）：`Temporal`/`Sleeper`/消息广播；纯函数规划 + `KnownState` 差分；`Lane.microtraffic.cars` 值数组 | 强 | `19-citybound:cb_time/src/actors/mod.rs:9`、`:37`；`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:248`、`:254`；`19-citybound:cb_planning/src/lib.rs:152`、`:489`、`:753` | 单线程事件循环；`kay_auto.rs` 44 个 6,378 行≈手写代码 29%；被否“每车道一线程分片”；`wake_up_in(Ticks(k))` 实际 k+1 tick 唤醒 |
| 12-mindustry | OOP 内容对象 + 编译期 `@Component` 拼装（48 个）+ 事件总线 + 注解生成 RPC/IO + `Tile` 双事件 | 强 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60`、`:346`；`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47`、`:131`；`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950` | 不是运行时 ECS；`@EntityDef` 拼实体、`@SyncField` 生成 `_TARGET_/_LAST_` 与插值、revision JSON 字段迁移（43 目录 205 份）、`Consume` 组合消耗、`BlockIndexer` 标志位索引 |
| 18-cataclysm-dda | OOP 实体 + 全局单例 + `generic_factory` 数据工厂 + 多态长动作 + 行为树 oracle；三层空间切片 | 强 | `18-cataclysm-dda:src/generic_factory.h:139`、`:245`；`18-cataclysm-dda:src/activity_actor.h:18`；`18-cataclysm-dda:src/map_scale_constants.h:11`；`18-cataclysm-dda:src/level_cache.h:135` | 12×12 submap、132×132×21 现实气泡、180×180 OMT；逐层 `level_cache` 约 1.5 MiB×21 层；`copy-from` + 延迟队列；全局 `g->`/`MAPBUFFER` 是耦合代价 |
| 13-widelands | OOP 对象图 + 时间轮命令队列（65536 桶）+ `GameController` 策略 + Lua 两阶段懒加载 + 生产 DSL；双线程粗锁 | 强 | `13-widelands:src/commands/cmd_queue.h:28`；`13-widelands:src/logic/game.cc:850`、`:1039`、`:1056`；`13-widelands:src/logic/game_controller.h:41`；`13-widelands:src/logic/map_objects/description_manager.cc:74` | UI 只发 `PlayerCommand` 入队，逻辑线程 `Game::think` 开头排空；`register.lua` 只登记、`init.lua` 首次用时加载；热点不进 Lua VM（DSL 编译成 C++ `Action`） |
| 23-thrive | 纯模拟 ECS + 属性声明生成系统时间表 + `CommandBuffer`；物种/生态 OOP；Godot 仅投影 | 强 | `23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`:183`、`:374`、`:447`；`23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`；`23-thrive:src/tools/SystemToSchedule.cs:75` | `[RunsAfter]/[ReadsComponent]/[WritesToComponent]` 生成 `SimpleBarrier(2)` 时间槽；更新期禁 `Create`；同一物种定义可驱动完整/仅视觉/空壳三种模拟；被否“Godot 场景树当玩法模拟” |
| 27-neighborly | Python 自研 ECS + 固定 13 系统 + `LifeEvent` 子类 + 可逆 Trait/Effect/Precondition + 插件 | 强 | `27-neighborly:src/neighborly/ecs.py:902`、`:1102`；`27-neighborly:src/neighborly/systems.py:782`；`27-neighborly:src/neighborly/life_event.py:223`；`27-neighborly:src/neighborly/components/traits.py:87` | 新玩法尽量写成 `LifeEvent` 子类而非新 System；每系统仅 `get_components` 过滤，无数据局部性；系统顺序靠注册次序、插件只能拿 `priority=0` |
| 10-project-porcupine | OOP 管理器 + XML 原型 + 家具级 `BuildableComponent` 迷你组件 + Lua/C# 字符串函数钩子 | 强 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306`；`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114` | 13 个函数命名空间、MoonSharp 自动映射 + Mono.CSharp 运行时编译；XML 里 `functionName` 缺函数时运行时才报错/返回 null；模型层泄漏 Unity 类型，难无头测试 |
| 11-porcupine-fork | 同上分叉：JSON 原型 + 反射发现组件/订单动作 + `ModsManager` 同名覆盖 | 中 | `reports/11-porcupine-fork/REPORT.md:375-420`；`11-porcupine-fork:SUMMARY.md:10-15` | `oxygen_generator`/`fission_reactor` 零 C# 组合出行为；但 `Trigger` 用首参类型名选域，脆弱 |
| 07-keeperrl | OOP 对象图 ~70% + 数据表 ~20% + variant/回调 ~10%；`TimeQueue` 分桶；效用行为栈 | 强 | `07-keeperrl:monster_ai.cpp:1224`；`07-keeperrl:task_map.cpp:64`；`07-keeperrl:time_queue.h:35`；`07-keeperrl:content_factory.cpp:329` | 无 ECS；`TimeQueue` 用 `map<ExtendedTime, Queue>`、玩家队列优先；`Controller`/`CollectiveControl`/`CreatureView` 是真实解耦口；`Level` 直接调 `PlayerControl` 是漏抽象 |
| 08-dwarfcorp | OOP + `GameComponent` 组合树 + `Act` 协程行为树 + `Task` 全局队列 + 数据 `Library` + `Service<TReq,TRes>` | 强 | `08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:14`；`08-dwarfcorp:DwarfCorp/World/Voxels/ChunkUpdate.cs:32`；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` | `WorldManager` 是 partial 服务定位中心；实体靠 `EnumerateAll().OfType<T>()` 查找；`WorldTime` 用 `ElapsedGameTime.Milliseconds`（只取余数）是时间坑 |
| 17-project-alice | SoA `DataContainer`（schema 生成）+ 命名空间阶段函数 + 命令总线 + FIF 字节码/LLVM JIT | 强 | `17-project-alice:src/gamestate/system_state.cpp:4352`、`:4937`、`:5135`；`17-project-alice:src/gamestate/commands_containers.hpp:11` | 单线程固定 tick，只在“只读→块并行→串行提交”两阶段并行；命令拆 `can_*`/`execute_*`；无 ECS/组件注册表，新增系统须改 `single_game_tick` |
| 01-ashfolk | SoA typed-array 网格 + 普通对象实体 + 固定顺序系统 + Worker 单向帧契约 | 强 | `01-ashfolk:src/simulation/simulation.ts:186`；`01-ashfolk:docs/plan.md:48`、`:685`；`01-ashfolk:src/workers/simulation-worker-api.ts:131`；`01-ashfolk:src/game/world-mirror.ts:114` | 明确“No ECS library and no full rewrite”“worker 内无事件总线”；新增火山要改 35 个文件、神力要注册 4 处；帧字段三处手工同步 |
| 03-worlds | OOP 继承树 + 事件驱动 `BinaryTree<long, WorldEvent>` + JSON 表达式 DSL + 静态事件生成器挂接 | 强 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:290`、`:618`、`:1347`、`:1701`；`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:35`、`:2265` | `CalculateNextUpdateDate` 把更新跨度自适应到 5 年～约 16 万年；事件生成器只在相关状态变化时测试而非全量轮询；单线程无并行 |
| 04-songs-of-foss | 生成期 FFI SoA + `xxx.run(world)` 阶段；运行期 Lua 表 OOP + RAWS 注册表 + 决策链 + 协程分帧 | 中 | `reports/04-songs-of-foss/REPORT.md:532-570`；`04-songs-of-foss:SUMMARY.md:6-9` | `RAWS_MANAGER` 加载顺序即优先级；约 1.5 万行数据表；生成期一次性求解、运行期只读；无独立 mod 扫描 |
| 05-stella-dei | 过程式/数据导向 + Zig 编译期反射（tagged union、`inline for`）；模拟与 GL 耦合 | 中 | `reports/05-stella-dei/REPORT.md:386-402`；`05-stella-dei:SUMMARY.md:5-12` | 非 ECS/Actor；状态切换 `setState(comptime NewState)` 先建新后毁旧，峰值内存翻倍；模拟内嵌 GL 导致无法无头 |
| 09-goblin-camp | 旧式 OOP ~90% + 7 个全局单例 + libtcod `.dat` 预设 + 函数指针策略 + 访问者渲染；Python 2.7 桥全注释 | 中 | `reports/09-goblin-camp/REPORT.md:350-372`；`09-goblin-camp:SUMMARY.md:5-8` | `Game.cpp` 3,004 行、`NPC.cpp` 3,650 行；数据只覆盖静态定义、规则全硬编码；全局单例是无单测/无并行根因 |
| 20/21/22-powder-toy/sandspiel/sands-of-rust | 单线程顺序 CA / CPU+GPU 定长缓冲 / 极小函数式 | 中（旁证） | `reports/20-powder-toy/REPORT.md:573-600`；`reports/21-sandspiel/REPORT.md:615-650`；`reports/22-sands-of-rust/REPORT.md:515-540` | 网格类项目无一使用 ECS；用 SoA/定长值数组 + 固定阶段即可；`21` 用 WASM 线性内存三个定长数组做三方零拷贝契约 |
| 24-alien | GPU 数据并行 + 标签联合 `Object` + 各 `XxxProcessor.cuh` + `*Facade` 分层 | 中 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83`；`reports/24-alien/REPORT.md:451-490` | 无 ECS 框架；新增细胞类型 = 加枚举 + 新建 Processor + 在 launch 序列加一行；无 Mod 钩子，扩展为源码级 |
| 25-fantasy-map-generator | 全局 `pack/grid/options/styles` + 过程式生成器 + 45 步声明式管线 + 图层注册表 | 中（旁证） | `reports/25-fantasy-map-generator/REPORT.md:449-480`；`25-fantasy-map-generator:SUMMARY.md:5-9` | 无实时循环；用 `generationPipelineSteps` 数组把顺序变成数据；环境全局对象是主要耦合源 |
| 26-worldengine | 离线顺序管线 + `World.layers` numpy 字典 + 元类注册 | 弱（旁证） | `reports/26-worldengine/REPORT.md:437-470`；`26-worldengine:SUMMARY.md:5-8` | `is_applicable()` 从未被调度器调用，新增阶段要改 6 处；接口存在不等于插件化 |
| 28-cultivation-world-sim | 数据驱动 OOP + Mixin + 注册表 + 月度相位管线 + `run_mutation` 单一写入口 | 中 | `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135`；`28-cultivation-world-sim:src/sim/simulator_engine/simulator.py:10`；`reports/28-cultivation-world-sim/REPORT.md:426-450` | `SimulationStepContext` 共享状态，`Simulator` 只编排；LLM 只提案、规则层裁决（对架构的边界启示） |
| 31-neomodloader | 插件宿主 + 特征 DAG + 资源覆盖 + Harmony 补丁 + 运行时 Roslyn 编译 | 中 | `31-neomodloader:services/ModEnablePlan.cs:5`；`reports/31-neomodloader/REPORT.md:316-370` | 事务式启用计划、`IModFeature` 依赖拓扑、两段式加载；无法卸载已加载 Mod；补丁治理靠登记表 |
| 32-worldbox-mcp | 外部控制面：命令注册表 + 反射适配 + 纯函数策略层 + 会话 | 中 | `reports/32-worldbox-mcp/REPORT.md:475-510` | “三原语 + 发现”而非 200 个专用命令；策略纯函数可脱离游戏在 CI 测是值得抄的解耦 |
| 33-zhulu-rebuild | Manager 单例 + Harmony 适配层 + `ModifierPipeline` 单一数值出口 + 补丁登记表 + 跨 Mod 契约门面 | 中 | `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19`、`:48`；`reports/33-zhulu-rebuild/REPORT.md:445-500` | 通道名唯一权威、补丁必须登记并有测试；快照 25 分区 + `world_id` 防串档；`ZhuluInterop` 只增不改 |
| 34-worldbox-multiplayer | Harmony AOP 采集 + 中心 `MirrorManager` + 信封协议 + 权威主机 | 中 | `reports/34-worldbox-multiplayer/REPORT.md:316-360` | 不是 ECS 也不是锁步；`Epoch` 门控 + 快照标记重放；回环标志数组区分“本地变化/远端回放” |
| 35-dfhack / 36-df-structures | 结构 IDL → C++/Lua 反射；协作式暂停锁；轮询差分事件 | 中 | `36-df-structures:StructFields.pm:667`；`reports/36-df-structures/REPORT.md:436-470`；`reports/35-dfhack/REPORT.md:510-540` | 元数据编译（XML→XSLT→Perl）让外部工具遍历任意 DF 对象；DF 本体仍是 OOP + 位域/平行向量 |
| w01-gleba-itch / w02-stella-dei-itch / w06-modloader-wiki | 一次性管线 + define 容错 / SoA 双缓冲 / 资产-实例分离 + Listener/Handler 单注入点 | 弱（旁证） | `reports/w01-gleba-itch/REPORT.md:210-230`；`reports/w02-stella-dei-itch/REPORT.md:149-165`；`reports/w06-modloader-wiki/REPORT.md:253-290` | `w06` 的 `Asset/Instance` 分离与“单注入点多处理器”是迷你事件总线的良好形态 |

## 范式落地形态解剖：六种骨架在真实模拟游戏里的样子

> 先厘清两个中文都叫“数据驱动”的概念：本专题把“内容由外部数据声明、代码只解释”叫**数据驱动（content/data-driven）**，把“内存按列连续、循环按列批处理”叫**数据导向（data-oriented / SoA）**。二者正交：`14-space-station-14` 是高数据驱动 + 运行时 ECS；`02-gaia-maker` 是高数据驱动 + 数据导向；`06-rim-rs` 是高数据驱动 + 过程式对象列；`19-citybound` 是中数据驱动 + 纯 Actor。

### 1.1 ECS 派：句柄 + 纯数据组件 + 单例系统，以及它的三个变体

**（1）SS14：把 ECS 当“事件路由骨架”而不是“内存布局”。**
实体是 `EntityUid` 句柄；组件是带 `[DataField]` 的可序列化数据类，官方文档的红线是“组件是数据，最好没有方法”（`15-ss14-docs` 的 ECS 规范；被否的 E/C 风格与 Method Event 记录在 `reports/15-ss14-docs/notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md`）。系统是 `EntitySystem` 单例，经反射自动发现并全部走 IoC 构造。真正的骨架是**定向事件总线**：系统在 `Initialize` 里声明“当实体有 `TComp` 时处理 `TEvent`”，事件以 `(CompIdx, EventIdx)` 索引；第一次在某构件型（`Archetype`，按组件位掩码分组）的实体上触发时，`BuildArchetypeEntries` 收集该原型的处理器并按 `Order` 稳定排序写入缓存（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`），之后每次触发只做一次数组索引加线性遍历（`EntityEventBus.Directed.cs:562`）。分发时条目现取组件并跳过已删除者，因此处理器在回调中增删组件不会破坏迭代（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9`、`:11` 的注释说明这个轻量构件型只是过渡，“将来用 Arch”）。

但 SS14 的**查询并不快**：`EntityQueryEnumerator<TComp1>` 仍是按组件字典枚举（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698`），`PowerNetSystem` 还留着“别每 tick 查询所有电力组件”的 TODO（`14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:292`）。这说明：**ECS 的收益在“解耦”与“按组合分发事件”，不在自动带来缓存友好**。社区贡献能撑到 316 Server/776 Shared/79 Client 个系统、11,537 个实体原型、4,179 处 `SubscribeLocalEvent<`，靠的是配套制度而不是 ECS 本身：partial class 按领域拆文件、`[Access]` 编译期收窄字段读写面、`MapInitEvent` 统一初始化、`UpdatesAfter/Before` 拓扑排序（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244`）、事件级 `orderType+before/after`（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14`）、`QueueLocalEvent` 延迟派发（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156`）、`Dirty(uid, comp)` 字段增量（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`）、`MapInit`/`LifeAddToEntity` 生命周期（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16`），以及 `[AutoGenerateComponentState]`（覆盖 778 个文件）与 YAML 校验门禁（`14-space-station-14:Content.YAMLLinter/Program.cs:81`）。

值得警惕的是系统—系统层的反身证据：`Content.Server` 仍有 2,233 个 `[Dependency] private XxxSystem` 字段（如 `14-space-station-14:Content.Server/Body/Systems/RespiratorSystem.cs:35`、`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36`）。作者把它当作有意的务实妥协——**实体/组件/行为用事件解耦，系统—系统允许显式依赖但必须经 DI 可见**。这给《新世界盒》的启示是：解耦边界要写清楚是哪一层解耦，不能宣称“用了事件总线就全解耦”。

**（2）Thrive：纯模拟 ECS + 编译期求解的时间表。**
`WorldSimulation` 以固定步长推进（`23-thrive:src/general/base_stage/WorldSimulation.cs:36` 的 `minimumTimeBetweenLogicUpdates = 1/60`，`:183` 的 `ProcessLogic`），组件是纯数据，多步操作放在同文件 `static class XxxHelpers`；系统用 `[RunsAfter]/[RunsBefore]/[ReadsComponent]/[WritesToComponent]/[RunsOnMainThread]/[RuntimeCost]` 声明元数据，由 `SystemToSchedule.ParseSystemAttributes`（`23-thrive:src/tools/SystemToSchedule.cs:75`）生成 `SimpleBarrier(2)` 时间槽。结构修改在第 1 节纪律下克制：更新期不直接 `Create/Destroy`，走 `StartRecordingEntityCommands`（`WorldSimulation.cs:447`）与 `ProcessDestroyQueue`（`:822`），`CreateEmptyEntity`/`DestroyEntity`（`:358`、`:374`）是唯一入口。它同时证明“同一套物种定义可以驱动三种模拟”：完整模拟、只挂视觉系统的 `MicrobeVisualOnlySimulation`（`23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`，不可存档）、108 行空壳 `DummyWorldSimulation`。代价是同文件自认“系统清单双份维护”的 TODO。

**（3）Veloren：ECS 只负责在场实体，离屏世界拒绝 ECS。**
在场实体用 specs 的 `Component + System + Dispatcher` 并靠 Rayon 并行；玩家不在场时，全图 NPC/站点/资源存在 `rtsim` 的 `DenseSlotMap` 表里——rtsim 在模块文档里明说“deliberately designed with an almost aggressively simplistic data [model]”（`16-veloren:rtsim/src/lib.rs:56`），以 `Rule` trait（`16-veloren:rtsim/src/rule/mod.rs:28`）与事件绑定 `RtState::bind<R: Rule, E: Event>`（`16-veloren:rtsim/src/lib.rs:236`）组织，`tick` 入口在 `:314`。被否的“把未加载 NPC 保留为休眠 ECS 实体”记录给了三条最硬的理由：全图 1024×1024 chunk 常驻的内存量不可控；每个 ECS 系统都要过滤休眠实体；ECS 组件没有统一序列化路径。两层之间只走窄消息：`NpcActivity`（`16-veloren:common/src/rtsim.rs:235`）与 `NpcInput/Report/OnDeath/...`；`rtsim` 只保存相对 `world` 的修改量（`16-veloren:rtsim/src/data/nature.rs:7`）。存档版本命门也在这里：`CURRENT_VERSION=11`（`16-veloren:rtsim/src/data/mod.rs:37`）不符即清空重建——这是“表 + 提升/降级”架构的代价，必须在自研设计存档迁移时正面解决。

**（4）Neighborly：学院派 Python ECS，用“把行为变成数据”压住系统数。**
13 个固定系统通过 `world.get_components((A, B, Active))` 查询（`27-neighborly:src/neighborly/systems.py:782` 的 `LifeEventSystem` 即其中之一），`EventManager` 只做发布—订阅（`27-neighborly:src/neighborly/ecs.py:1102`），`LifeEvent` 是带时间戳、角色绑定、考虑函数与历史记录的业务事件（`27-neighborly:src/neighborly/life_event.py:223`）。它的“避免系统爆炸”办法不是加系统，而是让新玩法写成 `LifeEvent` 子类 + 可逆 Trait/Effect（`27-neighborly:src/neighborly/components/traits.py:87`）。弱点也很清楚：没有数据局部性；系统顺序靠注册次序，`SystemManager.add_system`（`27-neighborly:src/neighborly/ecs.py:902`）给插件系统的默认 `priority=0`，无法插到组内任意位置；字符串 stat id 与 `"type"` 类名把拼写错误推迟到运行时。

**（5）Mindustry：不是运行时 ECS，而是“编译期组件拼装”。**
48 个 `@Component` 抽象类经 `@EntityDef({Unitc.class, ...})` 拼成实体类；`EntityProcess.process`（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60`）三轮生成 `mindustry.gen.*` 实体类、`Groups` 与 `EntityMapping`，同名字段冲突直接报错（`EntityProcess.java:346`），`EntityMapping/nameMap` 生成在 `:792`。`@SyncField` 生成 `_TARGET_/_LAST_` 与 `interpolate()`（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131`），字段布局变化时构建期追加 `revisions/<Entity>/<n>.json`（`EntityIO.java:47`，共 43 个目录 205 份 JSON）。它是“封闭实体种类 + 强横切代码生成”的极致：既享受到组件组合的表达力，又保留 AoS 对象的内存与序列化简单性，代价是**运行时不能动态增删组件**、新增实体类型要重新编译。它的另一个解耦阀是“契约方法 + 组合子”：`BuildingComp.acceptItem`（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:869`）和 `updateConsumption`（`:1950`）让传送带、路由器、核心只依赖最小接口；`sleep()`（`:655`）让空闲建筑退出热循环；`Tile.setBlock/preChanged`（`12-mindustry:core/src/mindustry/world/Tile.java:240`、`:609`）用双事件做瓦片派生索引。全局 `Vars` 静态服务定位是其测试与隔离代价。

**ECS 派小结**：ECS 真正兑现收益的三个前提是——① 组件组合数多到“类爆炸”（SS14 的 1,100+ 内容系统）；② 需要大量第三方/Mod 以“新组件 + 新系统”方式挂接且不重编译内核；③ 多人在场实体增删频繁、需要组件级回滚。三者都不满足时（封闭枚举实体、单机、以列更新为主），ECS 只是把 SoA 的显式内存布局换成黑盒，顺带引入迭代顺序、序列化与版本耦合问题（ext-research-sim-foundations §1.3 与 §2.2 对 `bevy_ecs 0.20` 的 `MultiThreadedExecutor` 乱序执行与组件列无统一迁移路径的核对）。

### 1.2 Actor 派：Citybound 的 kay 运行时与“Actor 粒度”教训

`19-citybound` 是 43 个项目中唯一全量 Actor 的模拟：每个子系统状态住在 Actor 里，交互全部是 `world.send(msg)`；`Temporal` trait 定义 `tick(dt, current_instant, world)`（`19-citybound:cb_time/src/actors/mod.rs:9`），`Time::progress` 每帧对全部 `Temporal` 做 `TemporalID::global_broadcast(world).tick(...)`（`cb_time/src/actors/mod.rs:37`）并按 `speed` 循环跑多个 tick。kay 的代码生成把每个 trait 方法展开成消息 struct、handler 注册与发送方法，全仓 44 个 `kay_auto.rs` 共 6,378 行，约占手写模拟代码 15,626 行的 29%；ID 由“类型号 + 实例序号 + 版本 + 机器号”组成，版本位用于跨节点/重用时区分同槽位新旧实例。它提供四种寻址原语：`global_broadcast`（跨节点所有实例）、`global_first`（跨节点单例）、`local_first`（本节点单例）、`local_broadcast`（本节点所有实例）；`spawn` 本身也是一条普通消息。

关键设计不在“Actor 很酷”，而在它如何限定 Actor 粒度：
- **车不是 Actor**。一条 `Lane` 是 Actor，车是 `Lane.microtraffic.cars: CVec<LaneCar>` 值数组（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:248` 的 `impl Temporal for Lane`），唯一身份是 `TripID`，到达/失败时回调 `trip.finish(...)` 后 `Fate::Die`。车道按 `current_instant.ticks() % TRAFFIC_LOGIC_THROTTLING` 做 10 tick 错峰（`microtraffic/mod.rs:254`），一维弧长坐标 + 按位置升序的 `CVec` 替代空间索引。
- **计划是纯函数 + 差分**，不是 Actor 状态机：`PlanningLogic` trait（`19-citybound:cb_planning/src/lib.rs:753`）把不可变 `PlanHistory` 逐步叠加成 `PlanResult`，`update_for` 求首个分歧点产出最小增量（`:152`），`actions_to` 输出 `[Destruct, Morph, Construct]` 动作组（`:489`）。Actor 在这里只做“事务边界”：一个 `Lane`/`Building`/`Household` 的字段只被自己的 handler 改。
- **时间系统极简**：`Time` 只有一个 `sleepers: CVec<(Instant, SleeperID)>`，按 `-t` 升序维护、`pop()` 取最早；仓库内比 `tasks/mod.rs` 自建了 `TaskEndScheduler` 是因为需要反查取消，而 `Time` 没有取消接口。读源码可证：`wake_up_in(Ticks(k))` 实际在 k+1 个 tick 后唤醒（严格 `<` 比较 + 先广播后检查），这是重实现时最容易抄错的语义。
- **单线程约束是明写的**：`cb_server/main.rs:79` 的 `process_all_messages()` 与 `:100` 的 `networking_finish_turn()` 组成锁步回合循环；浏览器侧 `static mut SYSTEM` 带着 `// TODO: not thread safe for now`（`19-citybound:cb_browser_ui/src/lib.rs:37`）。被否记录 `per-lane-thread-sharding` 列出了五条重提前必须满足的前提：移除 `static mut`、把 `(ticks % N) == (instance_id % N)` 节流改成显式分片调度、把车辆/家庭从 Actor 降级为分块数组、统一 RNG、去掉面向低频 UI 同步的回合模型。另有 `TripCreator::wake` 用 `thread_rng().shuffle`、`uuid()` 用 `thread_rng`——随机源未收口是并行前必须先解决的债。

**Actor 派小结**：Actor 模型适合“**低速、强一致、可持久化的外部交互面**”（规划、家庭、市场、区域代理、联机会话层），不适合“每个个体一个邮箱”的海量模拟。Citybound 自己把车辆塞回值数组，等于承认了这条边界。对《新世界盒》，Actor 只作为未来联机/多进程时的可选外层，不进入单机内核。

### 1.3 OOP 对象图与组件树：五个“没有 ECS 也活了很多年”的项目

- **`07-keeperrl`（约 70% OOP + 20% 数据表 + 10% variant/回调）**：`Creature/Level/Model/Collective/Game/Task/Controller` 继承很浅，靠组合与工厂；约 40 个 `ContentFactory` 表把生物/法术/家具/触发器/Buff/布局放进 `.txt`；`MonsterAI::makeMove`（`07-keeperrl:monster_ai.cpp:1224`）是效用行为栈 + 权重降序支配剪枝；`TaskMap::getClosestTask`（`task_map.cpp:64`）是懒惰任务黑板；`TimeQueue` 用 `map<ExtendedTime, Queue>`（`time_queue.h:35` 附近）并优先玩家队列。真实解耦口是 `Controller`/`CollectiveControl`/`CreatureView`/`EventListener<T>`；真实耦合口是 `Level` 直接调 `PlayerControl::addToMemory`、`VillageControl::update` 硬编码 `EnemyId("DEMON_DEN")`。结果是 `creature.cpp` 3,061 行、`player_control.cpp` 4,033 行、`collective.cpp` 1,861 行。
- **`08-dwarfcorp`（OOP + 组件组合树 + 协程行为树）**：实体靠 `GameComponent`/`ComponentManager` 组合，父对象用 `Parent.EnumerateAll().OfType<T>()` 查找组件（无位掩码）；`Act` 用 C# 迭代器实现协程行为树（`08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:14` 的注释原文“A behavior is a coroutine which can either be running, succeed, or fail”）；`WorldManager` 是 partial 服务定位中心（`-Zones/-Resources/-OctTree/-Employees/-Saving/-Loading` 分文件）；`Service<TReq,TRes>` + `PlanService` 是唯一的主要后台服务。代价：`WorldManager` 无接口隔离难单测、后台线程建 GPU 网格、`WorldTime` 用 `ElapsedGameTime.Milliseconds` 只取毫秒余数（`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`）。
- **`09-goblin-camp`（约 90% OOP + 7 个全局单例）**：`Game::Inst()/Map::Inst()/JobManager::Inst()/Camp::Inst()/...` 全部懒初始化单例；数据驱动只覆盖 `.dat` 里七类静态定义，规则仍硬编码；`Game.cpp` 3,004 行、`NPC.cpp` 3,650 行（`Think()` 约 1,000 行），作者自留 `// XXX: This really needs serious refactoring.`。Python 2.7 脚本桥有完整的 `apiVersion == Script::version` 校验，但所有调用点全部注释、`CMakeLists` 也不编译——这是“桥接设计完整但死掉”的反例。
- **`18-cataclysm-dda`（OOP 实体 + 全局单例服务 + 原型工厂 + 多态策略）**：没有统一组件数组；不同实体用不同继承层级与不同容器（submap 的 SoA 平面 `maptile_soa`，`18-cataclysm-dda:src/submap.h:62`；mapbuffer 的 `map`；overmap 的 vector/set）。解耦靠“把变化最多的外置、变化最少的固化”：`generic_factory`（`18-cataclysm-dda:src/generic_factory.h:139`）统一加载/缓存/延迟/校验，`handle_inheritance`（`:245`）支持 `copy-from/abstract/extend/delete/relative/proportional`；长动作是多态 `activity_actor` 子类（`18-cataclysm-dda:src/activity_actor.h:18`）；AI 谓词是 `behavior_oracle` 的函数表（`18-cataclysm-dda:src/behavior_oracle.cpp:40`）；地图缓存集中在 `level_cache` 并用多代 revision（`18-cataclysm-dda:src/level_cache.h:135`）判脏，光/视野只重算脏 submap（`18-cataclysm-dda:src/lightmap.cpp:166`）。代价是 `g->`、`get_map()`、`MAPBUFFER`、`overmap_buffer` 全局单例让并行与测试都困难。
- **`10-project-porcupine` / `11-porcupine-fork`（OOP 管理器 + XML/JSON 原型 + 家具级迷你组件 + 字符串函数钩子）**：`World` 聚合各 `XxxManager`，对象互持引用，靠 C# 事件通知视图；`BuildableComponent` 子类用 `[BuildableComponentName]` 反射注册（`10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306`），家具持 `HashSet<BuildableComponent>`，只作用于家具，是“ECS-lite”；行为大量下沉到 Lua 函数名，`FunctionsManager` 注册 13 个命名空间；原型加载失败仍 `Set(prototype)`；模型层仍依赖 Unity 类型，无法脱离引擎无头测试。分叉 `11-porcupine-fork` 把原型换成 JSON，并把 `oxygen_generator` 等做到零 C# 组合（`reports/11-porcupine-fork/REPORT.md:375-420`）。

**OOP 派小结**：这五项的共性处方是“**固定 tick 边界 + 数据工厂 + 惰性/事件钩子**”，在内容量中等、单线程、团队小的条件下交付效率极高；共同的债是全局单例、巨类、字符串/类型泄漏与弱测试。对《新世界盒》的启示不是“照抄对象图”，而是：保留其“短调用链 + 内容外置 + 固定 tick 边界”的优点，同时从第一天就把 `World` 作为显式参数注入、不开全局单例，把规则判定下沉为纯函数或数据表。

### 1.4 数据驱动阶段管线：当“世界”是一个大资源 + 一串阶段函数

- **`02-gaia-maker`**：`Planet` 是单个 `Resource`（派生 serde），`advance`（`02-gaia-maker:src/planet/mod.rs:135`）固定串联阶段，`update`（`:154`）在暂停/玩家操作后立即重算派生；瞬态派生场在 `Sim`（`02-gaia-maker:src/planet/sim.rs:11`）里用 `atemp/atemp_new` 双缓冲供 rayon 并行（`heat_transfer.rs:54`）；规则是一张 `linear_interpolation` 查表（`misc.rs:4`）。Bevy 侧用 `State + SystemSet` 编排“输入→UI→悬停→点击→动作→绘制→清脏”（`manage_planet.rs:79` 把模拟挂在 `FixedUpdate`），并用 `UpdateDraw` 脏标记只在变化时重建可见区精灵。其代价在 REPORT §7.2 写得很直白：新增行为常需改 `Planet::advance`、多个 `enum` 与数处 `match`（`BuildingEffect` 在四个文件各自匹配），没有统一效果分发器；并行闭包里 `misc::get_rng()`（`biome.rs:196`）导致逐格随机不可复现；`civ.rs:176` 的 `OnceLock` 双 `get_or_init` + 反向选表是实测缺陷。
- **`01-ashfolk`**：重数据是 640×640 网格的 SoA typed array，实体是普通对象（约 20 个系统对象经构造函数注入 `WorldState/IdentifierSource/Chronicle/EffectLog`）；`Simulation` 是 969 行的协调者（`01-ashfolk:src/simulation/simulation.ts:186`）；外部输入是带墙钟时间戳的 zod 判别联合命令批，经 `createSimulationWorkerApi`（`01-ashfolk:src/workers/simulation-worker-api.ts:131`）四个方法进出 Worker；表现读 `WorldMirror`（`01-ashfolk:src/game/world-mirror.ts:114`）。作者在 `docs/plan.md:48` 的 “What hurts” 自述“新增火山改 35 个文件、神力注册 4 处、帧字段三处同步”，并在 `:685` 明确写下 “No ECS library and no full rewrite... We take the ideas and keep our stores”，worker 内拒绝事件总线（“No event bus inside the worker. Interactions go through fields and rules in a known order”）。被否提案的 `Alternatives considered` 与“重访条件”写得极规范，可直接作为自研 ADR 的范本。
- **`03-worlds`**：OOP 继承树 + 事件驱动调度。所有随时间发生的事是 `WorldEvent` 子类，排入 `BinaryTree<long, WorldEvent>`（`03-worlds:Assets/Scripts/WorldEngine/World.cs:290`、`:1347`、`:1701`），无事件时可跳日期；`CellGroup.CalculateNextUpdateDate`（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265`）把更新跨度自适应到 5 年～约 16 万年。最妙的是“**静态事件生成器列表 + 按需挂接**”：`OnSpawnEventGenerators` 等静态列表（`CellGroup.cs:35`）由 `EventGenerator.Initialize` 按 JSON `assignOn` 挂上，状态变化时才把生成器加入 `_generatorsToTestAssignmentFor` 一次性测试，而不是每次世界更新遍历全部 Mod 规则——这是内容可无限膨胀而不拖垮模拟的关键。
- **`17-project-alice`**：数据导向的另一极。世界状态是 schema 表 + id，热路径（POP 月更、市场日更、价格、交易）写成连续 id 块 + 向量；子系统是 `namespace economy/military/...` 下的自由函数，在 `single_game_tick`（`17-project-alice:src/gamestate/system_state.cpp:4937`）里按依赖顺序显式调用；并行只在 `concurrency::parallel_invoke`（`:5135`）包住的只读/块内阶段；规则由 Vic2 风格脚本编译为 16 位字节码，重函数再经 LLVM JIT 生成指针（`:4352`，开发版用 `CHECK_LLVM_RESULTS` 对照解释器）。命令总线：UI 只能构造 `command_data`（定长头 + 载荷，`commands_containers.hpp:11`），每条命令拆 `can_*`（校验、供 UI 禁用按钮）与 `execute_*`。
- **`04-songs-of-foss`**：生成期是 FFI SoA 定长数组 + `xxx.run(world)` 固定顺序阶段，运行期是 Lua 表 OOP + `RAWS_MANAGER` 注册表（加载顺序即优先级）+ 概率式决策链 + 协程分帧；`RAWS_MANAGER` 只是 18 张 `*_by_name/*_by_color` 哈希表 + 3 个特殊表。无 ECS/线程/网络，数据表约 1.5 万行。
- **`25-fantasy-map-generator` / `26-worldengine`**：离线管线对照。前者把生成顺序变成 `generationPipelineSteps` 数组、用 zod schema 作为样式单一真源、图层注册顺序即 z 序；后者所有 simulation 都有 `execute(world, seed)` 与 `is_applicable(world)` 接口，但 `rg is_applicable` 只命中定义处——**接口存在不等于被调度器调用**，新增阶段仍要改 6 处。

### 1.5 混合与分层：成熟项目的共同答案

没有一个大项目是“纯”的。按层拆开看，最稳定的分工是：

| 层 | 职责 | 常见范式 | 代表 |
|---|---|---|---|
| 离线生成层 | 世界生成、预模拟 | 阶段管线 + SoA/数组 + 子种子 | 02、04、16、25、26、17（presimulate 730 天） |
| 宏观/离屏层 | 人口群、文化、经济、历史 | 聚合代理 + 事件驱动/月步进 + 表 | 03、16 rtsim、27、12 宏观回合、02 文明能量 |
| 在场模拟层 | 个体、移动、战斗、需求 | 固定阶段/SoA 列，或 ECS（若组合爆炸） | 06、14、23、19、01 |
| 表现投影层 | 渲染、动画、UI | 引擎 ECS/节点只读快照 | 02、06、23、19 的浏览器端、01 的镜像 |
| 外部扩展层 | Mod、脚本、工具 | 数据原型 → DSL → 沙箱脚本 → 反射/补丁 | 13、14、12、31、36 |

`06-rim-rs` 是最贴《新世界盒》的混合样本：`rimworld_sim` 的 Cargo.toml 只依赖 `rimworld_defs/thiserror/serde/serde_json`（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`），无 Bevy、无 rayon、无 `unsafe`；`Sim` 是协调者，`sim/*.rs` 约 50 个过程式 driver，`JobKind + stage` 枚举是状态机；`Sim::apply(Command)`（`sim.rs:654`）是外部唯一写入口，`Sim::tick`（`sim.rs:729`）是固定顺序；`interval_part`（`sim.rs:1356`）做相机分频与哈希错峰。Bevy 0.19 只在 `rimworld_app`：`Time::<Fixed>::from_hz(60)`（`main.rs:116`）、`FixedUpdate` 的 `tick_sim`（`:152`、`:235`），UI 自绘 `UiFrame` 对象池，**全仓未用 Event/Observer/States**。被否的“模拟搬进 Bevy ECS + 中央工作队列”给出的三条理由（查询迭代/并行执行器破坏固定顺序与抽签语义；中央派工改变“谁先看到目标/谁被预留挡住”的时序；测试需启动引擎）值得逐字读。

`23-thrive` 则是“四层各用最合适范式”的样本：局内实体 ECS、物种/生态/历史 OOP 领域对象、场景/UI Godot 节点、编辑器 Command 模式；`Auto-Evo` 虽是 OOP，但可在无场景后台线程与纯 XUnit 测试中运行。`19-citybound` 在纯 Actor 里仍把“规划”做成纯函数、把“车流”做成值数组，说明**范式选择是按子系统而不是按项目**。

### 1.6 脚本与扩展层：四种绑定形态与它们的失效点

| 形态 | 代表 | 机制 | 强处 | 失效点（实录） |
|---|---|---|---|---|
| 内容数据 + 懒加载注册表 | 13-widelands | `register.lua` 只登记名字/属性，`init.lua` 首次用时加载（`13-widelands:src/logic/map_objects/description_manager.cc:74`、`:132`）；增删 add-on 用 `__skip_if_exists/__replace_if_exists` | 启动快；Mod 可覆盖/追加；循环依赖有检测 | 数据仍是 Lua 执行，解析失败在运行期才知；Add-on 语义靠约定 |
| 数据驱动的“程序 DSL”编译成本地动作 | 13-widelands | 生产建筑 `consume=/produce=/callworker=/return=` 解析为 C++ `Action` 子类（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231`）；解析期做静态校验（如产出必须在 `outputs` 声明） | 热路径零脚本开销；可校验、可被 AI/百科查询 | 只覆盖设计好的动作集，新动作仍需 C++ |
| 内嵌脚本 VM + 宿主对象自动映射 | 10/11-porcupine、12-mindustry、13 | MoonSharp 自动映射 + Mono.CSharp 运行时编译（10/11）；Rhino 沙箱 JS（12）；Lua + Eris 持久化全局与协程（13） | 扩展性最强；12 的 `LExecutor` 逻辑块每块计费 | 10/11 的 XML `functionName` 缺函数运行时才报错或返回 null；`Trigger` 用首参类型名选域；运行时编译 C# 是安全/兼容风险；Lua 全局状态入档导致迁移复杂 |
| 反射/补丁/外部控制 | 31/32/34/35/36 | Harmony/MonoMod 补丁（31/33/34）；外部 MCP 命令注册表（32）；结构 IDL 生成反射（35/36） | 不改闭源/大宿主即可扩展 | 私有成员无 ABI、`GetMethod(name)` 遇重载抛异常、补丁字符串类型名解析失败静默空枪（33）；只适合移植期，不做长期契约 |

`12-mindustry` 的 `LExecutor` 是“脚本按块计费”的好例子：逻辑块单步 VM（`core/src/mindustry/logic/LExecutor.java`，见 `reports/12-mindustry/DEEP_DIVE_netcode_entityc.md:1-40` 的精读清单）把脚本执行成本限制在可控范围；`17-project-alice` 的 FIF 字节码 + LLVM JIT 对照解释器（`CHECK_LLVM_RESULTS`）则是“快路径与慢路径同语义对拍”的范本。`09-goblin-camp` 的 Python 桥有 `apiVersion == Script::version` 门禁却全部注释，说明脚本桥必须从第一天就有真实用例与测试，否则很快腐烂。

## 解耦机制谱系：从定向事件到代码生成

> 把 30 份 REPORT 的“解耦机制”小节归并后，实际被反复使用的只有 13 种机制。它们不是互斥选项，而是按“通信—顺序—数据—安全”四个问题各管一段。

| # | 机制 | 代表实现与锚点 | 解决的问题 | 代价 / 失效条件 |
|---|---|---|---|---|
| D1 | **定向事件 + 构件型分发表** | SS14：`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`；`EntityEventBus.Ordering.cs:14`；`[ByRefEvent]` 零分配 | 调用方不知道谁处理；处理器可按组件组合缓存；回调中增删组件安全 | 需要构件型/组件索引基础设施；事件链隐式，调试靠指标与日志；热循环“到处抛事件”会放大成本 |
| D2 | **广播/订阅总线** | SS14 广播事件、Mindustry `Events.on/fire`（约 181 处）、Neighborly `EventManager`（`27-neighborly:src/neighborly/ecs.py:1102`）、Widelands `Notifications::publish` | 一对多通知（统计、成就、UI、日志） | 订阅顺序与重复订阅风险；SS14 规则是“定向优先于广播”；不能拿它替代请求—响应 |
| D3 | **声明式顺序 + 启动期校验** | SS14 `UpdatesAfter/Before` 拓扑排序（`EntitySystemManager.cs:244`）、事件 `orderType+before/after`（`EntityEventBus.Ordering.cs:14`），冲突启动即抛错；Thrive 属性生成时间表（`23-thrive:src/tools/SystemToSchedule.cs:75`） | 顺序可见、可重排、不靠“碰巧的代码位置” | 需要写约束；`01-ashfolk`/`17-project-alice` 用固定表或注释法，规模大后维护风险高 |
| D4 | **延迟事件 / 事件队列** | SS14 `QueueLocalEvent` 在 tick 末统一处理（`EntitySystem.cs:156`）；Worlds `BinaryTree<long, WorldEvent>`（`03-worlds:.../World.cs:290`）；Widelands `CmdQueue` 65536 桶（`13-widelands:src/commands/cmd_queue.h:28`） | 避免重入、保证顺序、可存档定时 | 队列膨胀要限流；Widelands 注释记录早期全局 `priority_queue` 在大对局成瓶颈，改定长桶 |
| D5 | **命令 / 意图队列** | Widelands UI 只发 `PlayerCommand`（`13-widelands:src/logic/game.cc:850`、`:1039`），逻辑线程 `Game::think` 开头排空；Alice `command_data` + `can_*/execute_*`（`commands_containers.hpp:11`）；Ashfolk zod 命令批（`simulation-worker-api.ts:131`）；Rim-rs `Sim::apply(Command)`（`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`）；Mindustry `@Remote` 校验抛 `ValidateException` | 所有外部输入（玩家/网络/脚本/UI）单一入口，可校验、可回放、可限速 | 每个动作要写 `can_*` 与 `execute_*` 两份；命令格式版本化；别与 JobQueue 混（见术语 T10） |
| D6 | **显式上下文 / 依赖注入** | SS14 IoC + `[Dependency]`（2,233 处）；Ashfolk 构造函数注入 `WorldState/IdentifierSource/Chronicle/EffectLog`；Cultivation `GameCommandDependencies` 等 dataclass；反面：Goblin Camp 7 单例、Alice/Mindustry 全局静态 | 依赖可见、可替换测试替身 | DI 容器本身不制造边界：SS14 系统间仍互依；全局单例让并行与单测不可能（`09-goblin-camp` 整章证据） |
| D7 | **数据原型继承 + 延迟解析 + 工厂** | SS14 `parent/abstract` + `EntityPrototype.cs:145`（`Parents`）、`:255`（`GetLoadPlan` 预编译生成计划）、`migration.yml`；CDDA `generic_factory.h:139/245` 的 `copy-from` + 延迟队列 + 未读字段审计；Neighborly Pydantic `ContentDefinition` + 定义编译器；Widelands 两阶段懒加载（`description_manager.cc:74`、`:132`） | 内容复用、变体微调、Mod 覆盖、加载期报错 | 列表继承是“整体替换”不是深合并；加载顺序/目录顺序影响结果；失败仍注册/静默未知字段是常见实锤坑（`10`/`02`） |
| D8 | **代码生成替代样板** | SS14 组件状态/网络生成器 + `[SubscribeLocalEvent]` 生成 `AutoSubscriptions`；Thrive 时间表（`SystemToSchedule.cs:75`）；Mindustry `EntityProcess.java:60`、`EntityIO.java:131`；Alice `ParserGenerator`/`FifInterfaceGenerator`；Citybound `kay_codegen`；DF 结构 IDL（`36-df-structures:StructFields.pm:667`） | 状态同步/序列化/池化/分组/调度等横切代码不再手写漂移 | 生成物不可读、IDE 跳转受损（Citybound `kay_auto` 占 29%）；生成器本身要维护；构建期需自动追加 revision（Mindustry 43 目录 205 份 JSON） |
| D9 | **脏标记 / 版本号缓存** | SS14 `Dirty(uid, comp)`（`EntityManager.cs:441`）；Thrive 组件内脏标志；CDDA `level_cache` 多代 revision（`level_cache.h:135`）；Gaia `UpdateDraw`；Ashfolk `RegionChangeTracker` | 只重算/只同步变化项 | 无条件每 tick 标脏会毁掉预测与增量同步；版本号要集中管理、可平凡清空（CDDA 的 21 层缓存约 32 MiB 靠 generation 判脏） |
| D10 | **窄契约 / 帧契约** | Veloren `NpcActivity`/`NpcInput`（`16-veloren:common/src/rtsim.rs:235`）；Rim-rs 白名单 API（`apply/tick/save/load`）；Ashfolk `createSimulationWorkerApi` 四方法 + typed frame；Gaia `Planet/Sim/Params` 三资源 | 层间只传固定字段，测试可替换、可无头 | 帧字段多份手工同步是反例（Ashfolk `frame.ts`/`FrameBuilder`/`frameBuffers` 三处）；字段表与 transfer 清单必须单一数据源 |
| D11 | **纯函数推导 + 差分** | Citybound `PlanningLogic`/`actions_to`（`19-citybound:cb_planning/src/lib.rs:489`、`:753`）与 `KnownState` 差分（`:152`） | 计划可预览、可 diff、可撤销；网络只发最小增量 | 纯函数需不可变输入；原型用内容哈希做身份（`PrototypeID::from_influences`）会让“改内容=改身份”，要配版本 |
| D12 | **单一写入入口 / 访问面收窄** | SS14 系统方法 + `[Access]` 编译期拦截；Thrive `XxxHelpers`；CDDA 长动作对象；Cultivation `runtime.run_mutation`；ZhuLu `ModifierPipeline` + `ModifierChannels` 唯一通道名（`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19`、`:48`） | 副作用集中（dirty、appearance、事件）不遗漏；通道名一致 | 写入口太少会变回“上帝方法”；历史教训：ZhuLu 曾因手写通道字符串对不上导致整场 Buff 失效 |
| D13 | **脚本/DSL 钩子** | Widelands 生产 DSL 编译为 C++ 动作（`production_program.cc:1231`）；SS14 YAML 效果/条件；Porcupine Lua 函数名；Mindustry Rhino + LExecutor；NML Harmony；DFHack IDL | 内容作者不改引擎；Mod 生态 | 字符串函数名无加载期校验；运行时编译/反射无 ABI；脚本全局状态入档复杂；热点绝不能进 VM |

**三条解耦纪律（从反例提炼）**：
1. **区分“解耦哪一层”**。SS14 在实体/组件/行为层用事件完全解耦，但系统—系统层保留 2,233 个 `[Dependency]` 字段；这不是失败，而是明确边界。自研应把“跨领域调用”收敛到少数门面（`wb_api` + 事件队列），领域内允许直接函数调用。
2. **不让字符串成为唯一契约**。Porcupine 的 XML `functionName`、Goblin Camp 的硬编码消息、Citybound 的 `"type"` 字符串都有运行时才暴露的失败；字符串 ID 必须配加载期/启动期校验（`KeyVerifier` 式）或代码生成常量（Mindustry `classids.properties` 只追加）。
3. **事件链要可观测**。SS14 的代价一段写得很清楚：事件链隐式，调试靠 `EntitySystemManager` 指标、HTN/节点可视化、`ToPrettyString` 与日志；所以自研从第一天就该有事件计数器、阶段耗时直方图与每 tick 预算超限告警。

## 系统爆炸治理：八个项目的处方与失效点

| 项目 | 规模事实 | 治理处方 | 失效点 / 代价 |
|---|---|---|---|
| 14-space-station-14 | 316 Server + 776 Shared + 79 Client 个 `EntitySystem`；254 个 Server 子系统目录；11,537 实体原型；35.2 万行 YAML | ① 一个机制一个系统，但一个领域可拆多个 partial 文件（`AtmosphereSystem` 17 个 partial）；② 状态进组件、跨实体关系进容器/节点图（身体=器官实体容器、电网=`NodeContainerComponent` 的 Node 图）；③ 通信优先定向事件、按引用结构体、`QueueLocalEvent`；④ `[Access]` 收窄字段；⑤ 逻辑放 Shared、两端差异同名前缀覆写；⑥ 初始化放 `MapInitEvent`、分配/释放成对 `ComponentInit/Shutdown`；⑦ 能写进数据就别写代码；⑧ 顺序声明式、冲突启动期抛错；⑨ 源码生成替代模板、分析器替代码评；⑩ 预算/暂停/校验是一等公民 | 查询仍是字典枚举（`EntityManager.Components.cs:2698`）；系统—系统 2,233 个 `[Dependency]`；事件链调试成本；`Content.Server` 仍有每 tick 全量查询 TODO（`PowerNetSystem.cs:292`） |
| 23-thrive | 150 细胞/10 物种 60 FPS 基准、压测到 2,500 实体；`SimpleBarrier(2)` 时间槽 | 属性声明（`RunsAfter/Reads/Writes/RunsOnMainThread/RuntimeCost`）由工具求解时间表并生成；组件纯数据 + 同文件 `Helpers` 做多步操作；脏标志/缓存标志；数据注册表 `Check(name)` 完整性校验；更新期 `CommandBuffer`/删除队列；Auto-Evo 后台任务 5–20 ms/步 | “系统清单双份维护”（完整模拟与仅视觉模拟）；时间表依赖构建期代码生成，调试需看生成物；Auto-Evo 仍非确定（`new XoShiRo256starstar()`） |
| 02-gaia-maker | 128×64=8,192 格；28 个模拟模块；`advance` 固定流水线；17.5k 行 | ① `Planet::advance` 是唯一显式编排点；② 分频写在模块首行 `cycles % N`；③ 查表 `linear_interpolation` 代替分支；④ `EnumDiscriminants` 生成 `*Kind` 纯标签枚举用于计数/去重；⑤ Bevy `SystemSet` 粗粒度分层避免 `.before(具体系统)` 成网 | 新增行为要改 `advance`、多个 enum 与数处 `match`（`BuildingEffect` 四处匹配）；`Structure` 枚举决定代码分支，数据加新结构仍需改码；源码 0 测试 |
| 27-neighborly | 13 个固定系统；Python ECS；`tests` 1,020 行 | 固定 13 系统只覆盖“必须每 tick 的机制”；新增行为写成 `LifeEvent` 子类；Trait=可撤销效果束（`StatBuff/AddSocialRule/...`）；社会规则/地点偏好规则数据化并可 `source` 撤销；扩展点注册（`add_effect_type/add_precondition_type/add_consideration/add_system`） | 系统顺序隐式、插件 `priority=0`；字符串 stat/类名；组件反向 import 抽象层；`remove_social_rule` 误调 `add_rule` 等未测实锤 |
| 12-mindustry | 48 个 `@Component`；约 166 个 `@Remote`；约 181 处 `Events.on/fire`；43 目录 205 份 revision | 五道收缩阀：① 统一建造/拆除入口 + `acceptItem/updateConsumption` 最小契约；② `Consume` 组合式消耗（约 30 个子类）把“投入/效率/扣料”集中；③ `BlockIndexer` 标志位索引替代全图扫描；④ `@EntityDef` 编译期复用组件；⑤ `@Remote` 注解生成协议，校验失败 `ValidateException` 静默忽略 | 方块类 1,000–2,000 行内聚逻辑；`Vars` 全局静态服务定位；运行时不能增删组件；`fixedUpdate` 定义未调用（Q7 待核） |
| 19-citybound | 44 个 `kay_auto.rs` 6,378 行 ≈ 手写 15,626 行 29%；单线程 | trait 即接口、实现即插件（20 余个 trait，如 `Temporal/Sleeper/Constructable/Link/Household/...`）；`kay_codegen` 为每个 `pub fn` 生成消息 struct 与 handler；组合式规划管线（道路/分区/植被三个 `PlanningStepFn` 叠加）；Actor 作事务边界；`Known*State` 最小 diff | 单线程 + `static mut`；`global_broadcast` 无空间过滤；每车道/每出行一个 Actor 的粒度在百万个体下会放大消息量（被否记录五条前提）；代码生成影响 IDE 体验 |
| 13-widelands | 50 ms 逻辑帧、30 FPS 渲染；65536 桶时间轮；13 个 CI | UI→`GameController`→`PlayerCommand`→`CmdQueue` 单线；`GameController` 策略接口统一单机/回放/主机/客户端；`DescriptionManager` 懒加载 + Add-on 覆盖语义；生产程序 DSL 编译为 `Action`；`regression_test.py` 无头跑地图 + 存档-重启-读档循环 | 双线程粗锁 `kObjects` 过宽（`panel.cc:427-432` 自认）；`SyncWrapper`/MD5 周期 200 ms；旧全局队列教训；场景/热路径不能进 Lua VM |
| 06-rim-rs | `rimworld_sim` 约 50 个 `sim/*.rs`；308 处 `COMPATIBILITY TODO`；单线程零 `unsafe` | `Sim` 固定 tick 顺序 + 每 job 阶段枚举 driver；XML Def 类型化视图；ThinkTree 解释器（`think.rs:222`）未知节点安全降级返 None；`WorkGiver` 按 `giver_class` 字符串工厂匹配（`think.rs:820` 起）；`SubtreesByTag` 数据级树插入挂点（`think.rs:327`）；声明式 `ReservationManager`/`DestinationManager` 互斥，无中央队列 | 逐位复刻原游戏的代价：顺序/抽签/Python 排序细节大量 `COMPATIBILITY TODO`；`work.rs:486` 的 `closest_thing_reachable` 对候选逐个 `can_reach` A*；`serde(default)` 不是迁移 |

**治理的元规律**：所有可持续的系统拆分都做了同一件事——**把“变化频率”当作切分依据**：变化最快的（内容、数值、行为树、配方）外置成数据；变化中等的（系统逻辑）按领域切成小模块、用声明式顺序粘合；几乎不变的（主循环、坐标系、序列化格式）固化并配迁移。反过来，失败的系统通常把“变化快”的东西硬编码进“变化慢”的代码里（`09-goblin-camp` 规则全硬编码、`02` 的 `BuildingEffect` 四处 `match`、`10` 的原型失败仍注册）。

## 规模与性能证据

> 以下数字**均为源码常量、作者注释或结构统计**，项目方未运行基准（只读调研纪律）；引用时不要写成实测。

| 项目 | 规模/性能事实 | 锚点/来源 | 对架构的含义 |
|---|---|---|---|
| 14-space-station-14 | 10,642 个 C# 文件（Shared 28.1 万行、Server 19.5 万行、Client 14.5 万行、RobustToolbox 37.4 万行）；11,537 个实体原型；4,179 处 `SubscribeLocalEvent<`；778 文件 `[AutoGenerateComponentState]`；310 个集成测试文件 | `reports/14-space-station-14/SUMMARY.md:3-7,31-35`；`REPORT.md:407-439` | ECS+事件能撑“千级系统、万级原型、社区并行贡献”，但靠 analyzer/生成器/校验门禁配套 |
| 14-space-station-14 | 大气 15 TPS、3 ms/帧预算、每 30 瓦片查时钟、超时存游标；LINDA `Archive` 每瓦片 `new GasMixture` 约占其 1/5 耗时；HTN `JobQueue(0.004)` 4 ms + 128 NPC 配额；PVS 50/200/250 实体预算 | `AtmosphereSystem.Processing.cs:620`、`:682`；`AtmosphereSystem.LINDA.cs:117`、`:121`；`HTNSystem.cs:26`、`:178`；`reports/14-space-station-14/SUMMARY.md:12,35` | 重模拟的成本必须“按领域时间片 + 预算 + 活跃集 + 可续状态机”压住，单靠 ECS 不够 |
| 06-rim-rs | 模拟 crate 依赖仅 `rimworld_defs/thiserror/serde/serde_json`；`Time::<Fixed>::from_hz(60)`；`interval_part` 哈希错峰；308 处 `COMPATIBILITY TODO` | `crates/rimworld_sim/Cargo.toml:9-14`；`crates/rimworld_app/src/main.rs:116`；`crates/rimworld_sim/src/sim.rs:1356` | 引擎无关内核可用极小依赖实现；代价是行为复刻的兼容债 |
| 02-gaia-maker | 8,192 格；`Planet::advance` 固定阶段；热/水双缓冲 6/4 次子迭代 + `par_iter_mut`；约 17.5k 行；CI 跑 `cargo test` 但源码 0 测试 | `src/planet/mod.rs:135`；`src/planet/heat_transfer.rs:54`；`reports/02-gaia-maker/DEEP_DIVE_bevy_ecs_patterns.md:5-9`；`reports/02-gaia-maker/SUMMARY.md:49-53` | 小规模同构网格上“单资源 + 阶段函数”开发成本最低；无测试是最大风险 |
| 19-citybound | 44 个 `kay_auto.rs` 共 6,378 行；4 类发送原语使用次数 29/18/18/1；`TICKS_PER_SIM_SECOND=3`；速度 `2^(slider-1)` 上限 32；10 tick 交通分频；单线程 | `reports/19-citybound/DEEP_DIVE_traffic_planning_actor.md:276-397`；`cb_time/src/actors/mod.rs:9-68`；`microtraffic/mod.rs:254` | Actor 方案开发速度快，但代码生成占 ~29%、单线程上限明确、`wake_up_in` 有 k+1 语义坑 |
| 12-mindustry | 48 个 `@Component`；约 166 个 `@Remote`；约 181 处事件注册；流场 12 ms/场后台预算；30×30 渲染分块；43 目录 205 份 revision；`classids.properties` 50 条 | `reports/12-mindustry/REPORT.md:370-440`；`reports/12-mindustry/SUMMARY.md:9-26`；`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md:28-40` | 编译期组件+代码生成把“横切样板”清零；后台预算与“发布只读副本”是并发纪律 |
| 13-widelands | 50 ms 逻辑帧、30 FPS 渲染；65536 桶时间轮；经济 200 ms 后 `balance`；同步校验周期 200 ms、32 段 MD5 | `src/commands/cmd_queue.h:28`；`reports/13-widelands/SUMMARY.md:9-27`；`src/network/gamehost.cc:2105` | 定长桶时间轮 + 单线命令流是确定性多人/回放的基础设施 |
| 18-cataclysm-dda | submap 12×12；现实气泡 11×11×21 = 132×132×21 格；overmap 180×180 OMT；`level_cache` 约 1.5 MiB/层 × 21 层 ≈ 32 MiB；光场五张网格，射线量化 92,160→7,680；EOC 约 1,130 | `src/map_scale_constants.h:11`；`src/submap.h:62`；`src/level_cache.h:135`；`reports/18-cataclysm-dda/DEEP_DIVE_map_perf_data_SUMMARY.md:1-25` | 多层空间切片 + 版本号缓存是 OOP 大世界撑性能的正面样本 |
| 23-thrive | 基准 150 细胞/10 物种 60 FPS、压测到 2,500 实体；Auto-Evo 单步 5–20 ms、`FullSpeed` 并发 ≤1,000 步；`SIMULATION_MAX_DELTA_TIME=0.2` 截断 | `reports/23-thrive/notes/rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md:1-20`；`reports/23-thrive/SUMMARY.md:9-26`；`src/general/base_stage/WorldSimulation.cs:36` | 纯模拟 ECS 的可行规模量级 + “慢动作而非丢步”的时间纪律 |
| 17-project-alice | 单线程固定 tick；块内 `parallel_invoke`；`economy.cpp` 约 6,913 行；POP 量化字段压缩；`presimulate` 730 天 | `system_state.cpp:4937`、`:5135`；`reports/17-project-alice/SUMMARY.md:9-26`；`DEEP_DIVE_pop_economy_threads.md:221-260` | 数据导向 + 固定顺序可支撑超高复杂度宏观模拟，但单文件复杂度是维护代价 |
| 01-ashfolk | 640×640 网格 SoA；约 20 个系统对象；`Simulation` 969 行；370 个测试文件、2,089 个 `it`；新增火山改 35 文件 | `docs/plan.md:48`、`:685`；`src/simulation/simulation.ts:186`；`reports/01-ashfolk/SUMMARY.md:3-7` | 测试与 Chrome 表现好，但“注册点分散 + 两两硬编码”会随内容量线性放大（作者自述） |
| 27-neighborly | 13 个系统；Python ECS；测试 1,020 行 | `reports/27-neighborly/REPORT.md:526-575`；`SUMMARY.md:3-7` | 月步进 + 考虑式事件的宏观社会模拟不需要 ECS 性能，但需要强定义校验 |

## 共识与最佳实践

> 每条按“**结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件**”写全。编号 C04-1…C04-15 为本专题内部编号，与 `CONFLICT_PRESCAN` 的全局 C01–C31 对应关系写在括号里。

**C04-1（模拟-表现分离；对应全局 C01/C31）** 结论：模拟内核必须引擎无关、可无头运行，表现层只读快照/增量或接收语义下行。
- 机制：`06-rim-rs` 的 `rimworld_sim` 编译期不依赖 Bevy，前端只经 `Sim::apply/tick/save/load` 白名单读写（`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`sim.rs:654`、`:729`）；`23-thrive` 的 `WorldSimulation` 用固定 1/60 步长，`ProcessFrameLogic` 只允许颜色/着色器类系统，Godot 节点、物理体、膜网格由 `SpatialAttachSystem` 与 `PhysicsBodyCreationSystem` 以“标记-清扫”挂接（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`:183`；`doc/architecture.md:108-120`）；`02-gaia-maker` 的 Bevy 只是 `State + SystemSet` 外壳，模拟函数签名是 `(&mut Planet, &mut Sim, &Params)`（`02-gaia-maker:src/planet/mod.rs:135`）；`19-citybound` 服务端只广播 `Lot + BuildingStyle + 住户 ID` 等语义，浏览器端用共享规则树现场生成几何；`20-powder-toy` 渲染线程只基于只读 `RenderableSimulation` 副本。
- 为什么：无头是测试、回放、确定性对拍、服务器运行与编辑器预览复用的前提；也是把“渲染帧率”与“逻辑刻”彻底分开的前提（全局 C02/C03）。反例：`05-stella-dei` 模拟代码内嵌 GL 调用无法无头；`10-project-porcupine` 模型层泄漏 Unity `Vector2/3`、`Time.realtimeSinceStartup`；`08-dwarfcorp` 后台线程直接建 GPU 网格；`23-thrive` 被否“Godot 场景树当玩法模拟”。
- 代价：投影要对齐（Thrive 自记“系统清单双份维护”TODO）；帧契约字段表要单一数据源（Ashfolk 的 `frame.ts`/`FrameBuilder`/`frameBuffers` 三处手工同步是实锤）；表现会滞后 1 个快照周期，需插值/外推。
- 适用条件：所有规模都适用，属于硬规则；只有“纯视觉粒子层”（`24-alien` 的渲染缓冲、`22-sands-of-rust` 的 GPU 可视化）可不受此限，但不得回写权威状态。

**C04-2（数据驱动内容 + 原型继承 + 加载期校验；对应全局 C18）** 结论：内容用外部数据声明，支持继承/抽象/变体，加载期强校验并报告未读字段；代码只解释机制。
- 机制：`14-space-station-14` 用 YAML `parent`/`abstract` 多父继承（首父优先、列表整体替换）并预编译 `EntitySpawnPlan`（`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145`、`:255`），`Content.YAMLLinter` 起真实 server/client 校验全部原型（`14-space-station-14:Content.YAMLLinter/Program.cs:81`）；`18-cataclysm-dda` 的 `generic_factory` 统一对象表、字符串→整数映射、`copy-from/abstract/extend/delete`，继承来源缺失进延迟队列，启动期报告未读字段（`18-cataclysm-dda:src/generic_factory.h:139`、`:245`）；`27-neighborly` 用 Pydantic `ContentDefinition` + 定义编译器 + 默认抽象工厂；`13-widelands` 两阶段懒加载让“主菜单只读地图头”不解析几百个 `init.lua`；`12-mindustry` 构建期自动追加 revision JSON 做字段级迁移。
- 为什么：把变化最快的内容移出代码，社区/Mod 才敢加内容；继承消除重复；加载期报错比运行时 `null` 便宜一个数量级。反例：`02-gaia-maker` RON 未知冗余项被 serde 静默忽略；`10-project-porcupine` 原型失败仅打日志仍 `Set(prototype)`；`06-rim-rs` 用 `serde(default)` 当迁移。
- 代价：加载器复杂度（继承解析、循环检测、延迟重试、审计）；列表继承是替换不是合并，语义要写进文档；Mod 组合爆炸难复现。
- 适用条件：内容条目 > 数十种，或计划开放 Mod 时必须；MVP 可先“单层原型 + 校验”，但要预留 `[derive(Validate)]` 与 `schema_version`，不要等爆炸再改。

**C04-3（固定阶段顺序或声明式拓扑，启动期校验；对应 T12/T35）** 结论：每刻系统顺序必须显式、可审计；能用声明式依赖拓扑就不要靠注释或代码位置。
- 机制：`06-rim-rs` 的 `Sim::tick` 顺序写死（`06-rim-rs:crates/rimworld_sim/src/sim.rs:729`），以逐位复刻为目标；`02-gaia-maker` 的 `Planet::advance` 是唯一显式编排点（`src/planet/mod.rs:135`）；`17-project-alice` 在 `single_game_tick` 按命名空间自由函数调用（`system_state.cpp:4937`）；`14-space-station-14` 的系统级 `UpdatesAfter/Before` 拓扑排序（`EntitySystemManager.cs:244`）与事件级 `orderType+before/after`（`EntityEventBus.Ordering.cs:14`）在启动期解析，冲突直接抛错；`23-thrive` 用属性 + 代码生成把系统排进 `SimpleBarrier(2)` 时间槽（`SystemToSchedule.cs:75`）。
- 为什么：隐式顺序是长期维护风险（Alice 只能写注释；Neighborly 插件默认 `priority=0`；`01-ashfolk` 靠固定表）；显式顺序让“插入新系统会不会改变语义”变成可检查问题，也让并行槽位有据可依。
- 代价：写固定表时新增系统要改主流程（Alice/Gaia 的扩展成本）；声明式拓扑要维护 `SystemId` 单一登记表（baseline review C-08 指出的多文档枚举不一致必须一处登记）。
- 适用条件：阶段数 > 10 或预计会持续加系统时用声明式；行为复刻/确定性对拍项目用固定表并在单测里钉住顺序。

**C04-4（所有外部输入进命令/意图队列；跨模块通信定向事件优先；对应全局 C04/C17）** 结论：玩家、UI、网络、脚本只发命令/意图；模块间离散变化用定向事件，不要直接互调或全量广播。
- 机制：`13-widelands` UI 只调 `Game::send_player_*` 构造 `PlayerCommand`（`13-widelands:src/logic/game.cc:850`、`:1086`），跨线程推入 `pending_player_commands_`，逻辑线程在 `Game::think()` 开头排空（`:1039` 附近），回放日志与入队同点写入（`:1056` 的 `Game::enqueue_command`）；`17-project-alice` 每条命令拆 `can_*`/`execute_*`（`commands_containers.hpp:11`）；`01-ashfolk` 21 种 zod 判别联合命令带墙钟时间戳；`06-rim-rs` `Sim::apply(Command)`；`12-mindustry` 服务端 `@Remote` 校验失败抛 `ValidateException`；`14-space-station-14` 的定向事件 `RaiseLocalEvent` + 构件型分发表（`EntityEventBus.Directed.cs:533`、`:562`）是“离散变化点”解耦的标杆。`01-ashfolk` 明令 worker 内无事件总线、交互走字段与已知顺序规则——说明事件总线不是无条件正确。
- 为什么：单一入口带来可校验、可回放、可限速、可鉴权；定向事件让“谁处理”与调用方无关，且处理器可在分发中安全增删组件。
- 代价：`can_*`/`execute_*` 双份维护；事件链隐式难调试（SS14 专门配指标与可视化）；热循环中到处抛事件会放大成本；事件总线在确定性要求高且交互简单的场景（Ashfolk worker）反而引入顺序不确定。
- 适用条件：有 UI/网络/脚本/Mod 任一外部输入源时必须；系统数量 > 20 且跨领域交互多时用定向事件；单线内部交互（如 worker 内的场更新）用固定顺序字段即可。

**C04-5（组件/数据纯化 + 单一写入口 + 脏标记；对应全局 C17）** 结论：数据组件不带行为；修改必须经拥有者系统/Helper；变化用脏标记/版本号驱动下游，禁止每 tick 无条件标脏。
- 机制：`14-space-station-14` 组件是数据类，文档明禁组件内逻辑与 Method Event（被否记录 `reports/15-ss14-docs/notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md`），系统方法统一负责 dirty/appearance/事件，并用 `[Access]` 在编译期限制字段读写系统；`23-thrive` 组件 struct 内无业务方法，多步操作放同文件 `static class XxxHelpers`，脏标志如 `AllOrganellesDivided`/`ShapeCreated` 让系统跳过无变化工作；`18-cataclysm-dda` 用多代 revision + 输入快照 `memcmp` 判脏；`02-gaia-maker` 用 `UpdateDraw` 脏标记门控渲染重建；`33-zhulu-rebuild` 用 `ModifierPipeline` 做唯一数值出口、`ModifierChannels` 做唯一通道名。
- 为什么：副作用集中才不遗漏（dirty、外观、事件、存档增量）；脏驱动让“只重算变化项”可落地（C12）；`15-ss14-docs` 反例：每 tick 无条件 `Dirty` 会毁掉预测性能。
- 代价：写入口集中后单系统可能变大，需要 partial/Helper 拆分；脏传播链要可观测，漏标脏会造成难复现的显示/同步 bug。
- 适用条件：所有实体/格/场状态；但纯函数派生量（可由其他列即时算出）不必存脏，避免“缓存与真值双写”。

**C04-6（分频 + 错峰 + 帧预算 + 可续状态机；对应全局 C11/C12/C13 与 G14）** 结论：重系统一律“慢频 + 哈希错峰 + 每 tick 毫秒/工作量上限 + 跨帧游标”；“切片”是同一模拟线程内的分帧状态机，不是另开线程写世界。
- 机制：`14-space-station-14` 大气 15 TPS、3 ms/帧预算、每 30 瓦片查时钟、超时保存游标（`AtmosphereSystem.Processing.cs:620`、`:682`、`:700`）；同一治理模式复用于爆炸、寻路、HTN（4 ms 队列 + 128 NPC 配额，`HTNSystem.cs:26`、`:178`）；`06-rim-rs` 的 `interval_part` 用相机分频 + 哈希偏移决定谁在哪个 tick 思考（`sim.rs:1356`）；`16-veloren` 离屏 NPC `SIMULATED_TICK_SKIP=10`（`rtsim/src/rule/npc_ai/mod.rs:97`）、按 `(seed+tick)%10` 分十批并累计 10 tick dt；`19-citybound` 车道按 `ticks%10==instance_id%10` 错峰（`microtraffic/mod.rs:254`）；`12-mindustry` 流场后台 12 ms 预算、完成后发布只读副本；`23-thrive` `SIMULATION_MAX_DELTA_TIME=0.2` 截断——慢于阈值进入慢动作而不是丢步。
- 为什么：单系统耗时随地图/实体数线性增长，而帧预算固定；活跃集 + 预算 + 可续游标把最坏单帧成本钉住。`ext-research-sim-foundations.md` §3.3 更点明：**按墙钟切片的完成 tick 随机器变化，会破坏确定性**，应改为“每 tick 固定扩展节点数”或“每 tick 固定毫秒预算但结果与完成 tick 解耦”。
- 代价：分频期间读到的可能是旧值（Gaia `advance` 最前端的文明能源用上周期环境、末尾读本周期生物量，形成半周期滞后）；跳帧必须配累计 dt 或离散概率，否则改变行为速率；预算边界状态要进存档。
- 适用条件：单系统单步耗时超过总预算 10% 时必须；小型原型（< 100 实体）可先每 tick 全量，但接口要预留 `phase/offset/period` 三元组与 `due(tick)`。

**C04-7（更新期禁结构修改；对应全局 C13）** 结论：遍历/更新期间不直接增删实体、不重排容器；用 `CommandBuffer`/删除队列/延迟池在阶段末统一应用。
- 机制：`23-thrive` 的 `StartRecordingEntityCommands`（`WorldSimulation.cs:447`）与 `ProcessDestroyQueue`（`:822`）是唯一结构修改入口；`14-space-station-14` 事件分发遍历不可变表、逐条现取组件并跳过已删除者（`EntityEventBus.Directed.cs:562`），`QueueLocalEvent` 把本 tick 暂不派发的副作用推到 tick 末（`EntitySystem.cs:156`）；`12-mindustry` 空闲建筑 `sleep()` 后进入延迟池回收（`BuildingComp.java:655`）；`02-gaia-maker` 把“模拟推进 `advance`”与“玩家操作后立即重算 `update`”分开（`src/planet/mod.rs:135`、`:154`）。
- 为什么：减少重入与迭代器失效；让“顺序确定性”不被结构修改时机污染；对 ECS 而言更是数组/缓存局部性前提。
- 代价：新生成/删除的对象至少晚一个阶段生效；延迟队列的结算顺序要固定（按稳定 ID 排序，而非插入序随调度变化）。
- 适用条件：所有多阶段模拟内核；单对象脚本（如某建筑 Lua 回调）若只改自身字段可放宽，但增删周围对象仍须走队列。

**C04-8（稳定 ID + 确定性随机流 + 全序排序；对应全局 C14/C16）** 结论：跨 tick/跨层/跨存档引用一律用稳定 ID（u64 或内容 ID），随机按 `hash(seed, id, tick, purpose)` 或显式流；所有裁决用 `OrderKey` 全序。
- 机制：`16-veloren` 的 `ActorId` 跨 Loaded/Simulated 两态保持身份；`24-alien` 用设备原子计数器发 u64 稳定 ID 经 GC 不变；`06-rim-rs` 用 `BTreeMap` 而非 `HashMap` 迭代，独立随机流用 `push_state_seeded(hash(...))` 后 `pop_state`；`12-mindustry` 的 `classids.properties` 只追加新 ID；`19-citybound` 的 ID 含版本位区分槽位复用；`03-worlds` 用位置+日期+偏移哈希做局部确定性随机。
- 为什么：数组下标/枚举序会被插入与删除挪位；`HashMap` 迭代顺序与平台哈希会让状态哈希分叉；随机抽签次数与顺序本身就是行为语义（`06-rim-rs` 甚至有“无直接作用但为对齐抽签”的调用）。
- 代价：稳定 ID 与世代槽位双轨（`u64` 稳定 ID + `(index, generation)` 槽位）要维护映射；ID 回收策略影响存档体积。
- 适用条件：确定性与回放是硬要求时无条件成立；即使首版不做多人，也应从第一天这样做，否则后期改 ID 会波及存档与所有引用。

**C04-9（代码生成/元数据驱动，按重复度启用）** 结论：横切样板（网络状态、序列化版本、池化、分组、系统时间表、协议包）在“变体数 × 字段数”足够大时用代码生成；一次性逻辑不要上生成器。
- 机制：`14-space-station-14` 三个 Roslyn 生成器 + 30 余个分析器把订阅、组件状态、网络 delta 变编译期产物（`[AutoGenerateComponentState]` 覆盖 778 文件）；`23-thrive` 属性→时间表；`12-mindustry` `EntityProcess.java:60` / `EntityIO.java:131` 生成实体、组、同步、revision 读取；`17-project-alice` 从 `parser_defs.txt`/dcon schema 生成解析器、FIF 接口、Lua 绑定与 OOS 报告器，并用 `CHECK_LLVM_RESULTS` 对拍 JIT 与解释器；`19-citybound` `kay_codegen` 占 29% 代码；`36-df-structures` XML→XSLT→Perl 生成结构/虚表包装/反射字段表；`31-neomodloader` 用 Roslyn 做 Mod 运行时编译。
- 为什么：这些地方手写必然漂移（加字段忘同步、改字段忘兼容、新实体忘分组）；生成器把漂移变成构建期错误。
- 代价：生成物不可读、IDE 跳转与错误信息变差（Citybound `[推断]`）；生成器自身要测试与维护；构建变慢；对 Rust 而言，proc-macro/`build.rs` 的收益只在“多类型重复”时成立，单类型直接手写更清晰。
- 适用条件：重复 ≥ 8–10 个实体类型或 ≥ 3 份必须同步的表示（数据/序列化/网络/校验）时启用；MVP 先用 serde 派生 + 少量 `#[derive(Validate)]` 宏即可。

**C04-10（数据 / DSL / 脚本 / 本地代码四层分工）** 结论：内容与数值是数据；包内规则组合用可校验 DSL 编译成本地动作；通用脚本 VM 只放低频、边缘、可预算的逻辑；热点与裁决永远在原生代码里。
- 机制：`13-widelands` 生产程序 DSL 在加载期解析为 C++ `Action` 子类并做静态校验（`production_program.cc:1231`），Lua 负责内容描述与事件钩子，热点不进 VM；`12-mindustry` 的 Rhino 沙箱 Mod 与 `LExecutor` 逻辑块按块计费；`14-space-station-14` 用 YAML 效果/条件组合“造成伤害/治疗/生成”等原语；`17-project-alice` 脚本编译成 16 位字节码，重函数 JIT；`10-project-porcupine` 的 Lua/C# 字符串函数钩子是反面：缺函数运行时才失败。
- 为什么：脚本带来表达力但引入性能、确定性、沙箱与存档迁移四个问题；把它限制在边缘，既保住 Mod 生态，又不污染内核。
- 代价：DSL 设计成本；脚本全局状态入档难（Widelands 用 Eris 序列化 Lua 全局，需白名单 `kPersistentGlobals` 与 Luna `__persist`）；版本协商要设计（Goblin Camp 的 `apiVersion` 思路正确但实现死掉）。
- 适用条件：开放 Mod 或 I-01 这类可编程玩法时必做；闭源/小团队原型可先只做“数据 + 数据化效果/条件 DSL”，脚本层放到 v0.5 之后。

**C04-11（内核存储：封闭实体种类用列式 SoA；组合爆炸/动态挂载才 ECS；对应本专题 G01 裁决）** 结论：《新世界盒》内核用“显式 SoA 列 + 世代槽位 + 稳定 u64 ID”，不用 `bevy_ecs`/`hecs` 当数据库；ECS 只用于视图层在场精灵；若出现“第三方以新组件 + 新系统挂接内核”或“实体种类与字段动态爆炸”再评估 hecs 的在场实体子域。
- 机制：见 §1.1/§1.4 与 `ext-research-sim-foundations.md` §1.1、§1.3、§2.6：`02-gaia-maker` 单资源 + SoA 双缓冲、`01-ashfolk` typed array、`17-project-alice` schema 生成 SoA、`06-rim-rs` 手写 `Sim` 列、`19-citybound` 车辆值数组；反面对照是 `14-space-station-14` 的构件型分发表 + 事件解耦（它的查询仍是字典枚举）。
- 为什么：WorldBox-like 的实体种类是封闭枚举（人、动物、物品、建筑、船…），核心成本在“每 tick 列更新 + 全量持久化”，不是“任意组件组合查询”；确定性要求全序裁决，而 `bevy_ecs` 的 `MultiThreadedExecutor` 明确允许乱序执行、archetype 迭代顺序不按稳定 ID；ECS 组件列没有统一序列化/迁移路径（Veloren 被否记录的硬理由）；内核绑 `bevy_ecs 0.20.x` 会被 Bevy 的 ~4 个月破坏性节奏与 MSRV 抬升拖住。
- 代价：放弃“组件组合”的即兴表达力；跨领域共享状态要显式设计（列/标记/事件），新实体类型要改列定义与注册表（可用一个类型登记簿 + 宏缓解）。
- 适用条件与重访触发：见 §分歧冲突 1 与 §行动项；三条触发任一命中先做 2 周 hecs 对照原型，不命中不摇摆。

**C04-12（失败面治理：校验、登记、可观测；对应全局 C26/避坑）** 结论：把“失败”设计成加载期/启动期可见；补丁、规则通道、协议、内容 ID 必须有唯一登记表与启动回查；运行期失败要带上下文与限频告警。
- 机制：`14-space-station-14` YAML Linter + 启动期依赖拓扑冲突抛错 + 分析器；`18-cataclysm-dda` 启动期报告未读字段；`33-zhulu-rebuild` `ZhuluPatchRegistry` 唯一安装入口 + 测试强制每补丁登记 + `ZhuluCompatibilityReport` 用 `Harmony.GetPatchInfo` 回查是否真挂上；`32-worldbox-mcp` 错误附 `did_you_mean`；`28-cultivation-world-sim` 未知任务失败封闭 + `test_mode` 确定性 fallback。
- 为什么：`33` 的实锤是字符串类型名补丁解析到 0Harmony 使 5 个守卫空枪；`08-dwarfcorp` 570 处空 catch；`12-mindustry` 的 `ValidateException` 静默说明“静默”可接受的前提是有统一捕获点与日志。
- 代价：登记表/回查/审计都是前期成本；对 Mod 作者要提供清晰错误信息而非堆栈。
- 适用条件：从 P0 就有“内容 lint + 金种子回放 + 周期 StateHash”；Mod/补丁/脚本扩展接入时再加登记表与兼容报告。

**C04-13（宏观/离屏用表与聚合，在场用个体，双轨用稳定 ID 连接；对应全局 C23/C24）** 结论：玩家可见性决定抽象层级：可见个体用个体模拟，不可见人口/文明用表或聚合格；两轨之间用稳定 ID 与“提升/降级”边界转换。
- 机制：`16-veloren` rtsim 表 + `Actor.mode::{Simulated, Loaded}` 提升/降级；`18-cataclysm-dda` `horde_entity` 离屏代理 + 进入气泡才物化；`03-worlds` `CellGroup` 格级人口群 + `ExactPopulation` 闭式增长；`02-gaia-maker` 动物存量 `n∈[0,1]`；`23-thrive` Auto-Evo 对 Patch 物种做能量守恒式人口评估；`19-citybound` 车道聚合车流值数组。
- 为什么：百万级个体的逐个体对象与寻路成本不可控（`02-gaia-maker` 被否记录、`19-citybound` 被否分片记录都证明）；聚合的叙事密度可通过“突出个体（具名角色）”补足（WorldBox 的“可点开查一生”应挂在具名个体层）。
- 代价：边界一致性（进出气泡/区域时的状态换算）；两条账本的合并规则（Thrive 的 `gameplayPopulations` + `ExternalEffects` 双账本）；代理丢失个体差异。
- 适用条件：地图 > 256² 或个体 > 数千时必用；代理粒度随玩法选（月步进表 / 格级存量 / 区域统计）。

