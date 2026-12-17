# 专题 04：架构范式对比：ECS vs Actor vs 数据驱动 vs OOP

> 专题定位：为《新世界盒》回答“模拟内核用什么骨架、模块怎么切、层间怎么解耦、系统爆炸怎么治、何时才该混入 ECS/Actor/脚本”这五个选型问题，并给出可直接落盘的 crate 划分、数据流与 I-01 脚本 API 边界。 | 核心相关项目：14-space-station-14、06-rim-rs、02-gaia-maker、16-veloren、19-citybound、12-mindustry、18-cataclysm-dda、13-widelands、23-thrive、27-neighborly、10-project-porcupine、07-keeperrl、08-dwarfcorp、17-project-alice、01-ashfolk、03-worlds（旁证：04-songs-of-foss、05-stella-dei、09-goblin-camp、11-porcupine-fork、15-ss14-docs、20-powder-toy、21-sandspiel、22-sands-of-rust、24-alien、25-fantasy-map-generator、26-worldengine、28-cultivation-world-sim、31-neomodloader、32-worldbox-mcp、33-zhulu-rebuild、34-worldbox-multiplayer、35-dfhack、36-df-structures、w01/w02/w06） | 置信度：高（回查 30 份 `REPORT.md` §7/§1、14 份 `DEEP_DIVE_*` 与摘要、9 篇 `notes/` 决策与被否记录、43 份 `SUMMARY.md` 的范式行；160 条源码锚点已回读 `repos/` 逐条核验行内容，完整台账见附录 A）

## 一句话结论

内核用显式 SoA 列 + 世代槽位 + 固定阶段管线 + 定向事件/命令队列；ECS 只做视图，Actor 只做外围服务，脚本只读观察、只发意图。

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

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 中分给本专题的 G01、G04（并联动 G02、G09、G10、G13、G14、G16），另补 5 组新冲突；每条给出“正方最强论据 / 反方最强论据 / 适用边界 / 裁决建议 / 核验状态”。

### 冲突 1（G01）：ECS 当数据库 vs 显式 SoA + 阶段函数
- **正方（ECS 派）最强论据**：`14-space-station-14` 在同一世界里跑大气、电力、化学、器官、伤害、建造、机械与 NPC，靠“句柄实体 + 纯数据组件 + 单例系统 + 定向事件按构件型缓存分发表”撑到 316+776+79 个系统、11,537 个原型，且处理器可在分发中安全增删组件（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`、`:562`）；`23-thrive` 用属性声明 + 代码生成的时间表让纯模拟 ECS 在 150 细胞/10 物种 60 FPS 基准上跑通，并支持同一定义驱动完整/仅视觉/空壳三种模拟（`23-thrive:src/general/base_stage/WorldSimulation.cs:36`、`:183`；`MicrobeVisualOnlySimulation.cs:12`）；`16-veloren` 的在场地牢/城市实体也用 specs ECS。最强的一点是**组合表达力**：新能力 = 新组件 + 新系统，不改既有类层级。
- **反方（SoA/阶段派）最强论据**：`02-gaia-maker` 明确否决“逐格 ECS 实体 + 个体智能体”（被否记录逐条列出序列化映射、借用协调、动物存量与个体双写、8,192 格 wasm 单线程帧率、与“只存 `Planet`、`Sim` 重建”存档不兼容五条风险），改用单 `Planet` 资源 + 28 个模块阶段函数 + SoA 双缓冲（`02-gaia-maker:src/planet/mod.rs:135`、`src/planet/heat_transfer.rs:54`）；`01-ashfolk` 明确写 “All of them model entities; Ashfolk's heavy data is a grid of up to millions of cells, already in typed arrays... we keep our stores”（`reports/01-ashfolk/notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md`）；`06-rim-rs` 被否“模拟搬进 Bevy ECS”，因为查询迭代顺序与并行执行器会破坏逐 tick 顺序与抽签语义（`reports/06-rim-rs/notes/rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md`）；`16-veloren` 自己把全图 NPC 移出 ECS，理由包含“ECS 组件没有统一序列化路径”。此外 SS14 的查询仍是字典枚举（`EntityManager.Components.cs:2698`），说明 ECS 不自动带来性能。
- **适用边界**：ECS 收益兑现需要三条件同时成立——组件组合数爆炸（> 30 种组件、任意组合）、需要大量第三方/Mod 动态挂接组件与系统、在场实体增删极频繁且需组件级回滚/预测；当实体种类是封闭枚举、以列更新与全量持久化为主、确定性要求全序裁决时，SoA + 阶段函数成本更低、序列化更直接。
- **裁决建议**：**《新世界盒》内核采用显式 SoA + 世代槽位 + 稳定 u64 ID + 固定阶段管线，不用 ECS 当数据库；ECS 只存在于 `wb_app` 的可见精灵/UI 插值层**。与 `ext-research-sim-foundations.md` 结论 SF-03 一致；重访触发条件照抄其 §2.6：① 单步 > 4 ms 且 profiler 显示 ≥30% 耗在“多列满载 SoA 的无效读写”；② 出现必须由内容包动态增删组件种类的需求（Mod 新实体类型 > 50 种且字段各异）；③ 需要第三方 AI 模块以内核系统方式挂接。任一命中先做 2 周 hecs 0.11.4 “在场实体子域”对照原型，不命中不摇摆。
- **核验状态**：已核验（双方被否记录与源码锚点均回读）。

### 冲突 2（G04）：Actor vs ECS vs 数据驱动 OOP，谁做骨架
- **正方（Actor）最强论据**：`19-citybound` 证明纯 Actor + 纯函数规划 + 服务端权威 + `KnownState` 增量可以支撑“城市规划 + 交通 + 家庭市场”的完整玩法，`kay` 的 “Actor 可位于任意节点、ID 全局可寻址”让浏览器 WASM 节点与服务器共享同一套类型注册；`Temporal`/`Sleeper` 时间系统短到可逐行讲清（`19-citybound:cb_time/src/actors/mod.rs:9`），且“一个 `Lane`/`Building`/`Household` 的字段只被自己的 handler 改”提供了天然事务边界。
- **反方（Actor 不可扩）最强论据**：同项目自身证据——单线程（`cb_server/main.rs:79` 的 `process_all_messages` 回合循环）、`static mut MEMOIZED_BANDS_OUTLINES`/`OCC_VEG_CELLS`/`SYSTEM`（`cb_browser_ui/src/lib.rs:37` 注释 “not thread safe for now”）、`global_broadcast` 无空间过滤、`add_car` 线性插入、`SwitchLane` O(n²)、`TripCreator::wake` 用 `thread_rng`；连它自己都把车塞回 `Lane.microtraffic.cars` 值数组，并否掉“每车道一线程分片”（`reports/19-citybound/notes/rejected/architecture/2026-12-17-per-lane-thread-sharding.md`）。`06-rim-rs` 被否“中央工作队列”则说明：把 Agent 间竞争集中到中央派工会改变“谁先看到目标/谁被预留挡住”的语义，破坏差分对拍。
- **中间派证据**：`16-veloren` 的 rtsim 用全图表 + 规则/事件而非每实体 Actor；`23-thrive` 的 Auto-Evo 是普通 OOP 类跑在后台 Task；`06-rim-rs` 用“每个 Pawn 在 interval tick 独立思考 + 预留表互斥”而非中央队列。
- **适用边界**：Actor 适合“低速、强一致、可持久化的外部交互面”（规划、家庭、市场、区域代理、联机会话/跨进程）；不适合“每实体一邮箱”的海量个体；ECS 适合组件组合爆炸的在场实体；数据驱动 OOP/阶段函数适合同构网格与宏观聚合。
- **裁决建议**：**单机内核既不用 Actor 也不强制 ECS 当数据库**：内核用固定阶段 + SoA 列 + 定向事件；把 Actor 思想降级为“事务边界/领域服务接口”（未来联机或 Lua 侧进程时再启用）；把 ECS 限制在视图层。引用 `19-citybound` 时只借“车道聚合 + 相位错峰 + 纯函数计划 diff”，不借 kay 运行时。
- **核验状态**：已核验。

### 冲突 3（G13）：模拟内嵌渲染/引擎节点 vs 引擎无关核心 + 只读投影 vs 语义下行
- **正方（引擎无关核心）最强论据**：`06-rim-rs` 的 `rimworld_sim` 无 Bevy 依赖（`crates/rimworld_sim/Cargo.toml:9-14`）、可纯 Rust 构造 `Sim` 与 `GameDefs` 做无窗口测试与差分回放；`23-thrive` 纯模拟 ECS + `MicrobeVisualOnlySimulation` 让编辑器预览/图鉴/照片复用同一物种定义，作者明确“GUI 用 Godot，玩法自己模拟”（`reports/23-thrive/notes/rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md`）；`02-gaia-maker` 的 Bevy 只是壳；`01-ashfolk` Worker 内模拟 + `WorldMirror` 镜像；`20-powder-toy` 渲染线程只读 `RenderableSimulation` 副本。反例是 `05-stella-dei` 模拟代码内嵌 GL 无法无头、`10-project-porcupine` 模型层泄漏 Unity 类型。
- **反方（内嵌/引擎节点）最强论据**：原型速度与生态——物理、碰撞、动画、场景切换、UI 信号开箱即用，小规模（几十个实体）确实够用；`08-dwarfcorp` 靠 Unity/MonoGame 组件 + 协程行为树快速交付完整殖民地玩法；`19-citybound` 的“语义下行 + 浏览器本地生成几何”也证明表现侧可以很重。
- **适用边界**：≤几十个实体、以表现/交互为主、不要求无头/回放/联机的小原型可内嵌；一旦需要“同一种定义复用预览/图鉴/服务器/回放”或实体上百，就必须拆。
- **裁决建议**：**硬规则：模拟核心可无头、可单测、可回放；表现层只消费快照/增量/语义。**《新世界盒》选 `wb_sim` 零 Bevy 依赖 + `wb_app` 读 `PublishedFrame`；表现层可学 Citybound/SS14 的“语义下行”（服务端/内核只出 `SpriteKey/外观键`，客户端本地拼几何），至少做到“帧增量 + 镜像”。
- **核验状态**：已核验。

### 冲突 4（G02 + G10）：固定 tick 全量推进 vs 事件驱动/月步进；个体代理 vs 格级聚合
- **正方（固定 tick + 个体/在场）最强论据**：`06-rim-rs` 60 Hz 固定步 + 逐 Pawn 思考、`14-space-station-14` `GameLoop.cs:140` 固定步、`23-thrive` 1/60、`01-ashfolk` 0.1 s、`20-powder-toy`/`13-widelands`/`09-goblin-camp` 定频；WorldBox 式“点开个体查一生”需要具名个体持续存在。
- **反方（事件驱动/月步进 + 聚合）最强论据**：`03-worlds` 只存 `CurrentDate`，所有未来工作排入 `BinaryTree<long, WorldEvent>`（`World.cs:290`、`:1347`），无事件跳日期，`CalculateNextUpdateDate` 跨度 5 年～约 16 万年（`CellGroup.cs:2265`）；`27-neighborly` 月度步进、无坐标、无日程；`04-songs-of-foss` 省份月度弛豫；`02-gaia-maker` 动物存量 `n∈[0,1]`；`16-veloren` rtsim 表；`18-cataclysm-dda` 离屏 `horde_entity` 代理。反方也不是“不做个体”，而是“个体只在被观察时才物化”。
- **适用边界**：可见/在场地带用固定 tick 个体模拟；不可见的人口、文化、经济、历史用月/年粒度事件驱动或聚合；二者用稳定 ID 连接，在“进入/离开视野”与“跨层转移”处设提升/降级闸门。
- **裁决建议**：**双轨而非二选一**：内核主循环是固定 10 tick/s 的逻辑刻（与 01 章既定一致），其中每刻只跑“在场 + 活跃”子集；宏观层按游戏日/月/年用调度事件（带到期时间的数据入队，不建 timer 线程），在逻辑刻边界到期触发；具名个体（WorldBox 的“可查一生”层）常驻轻量表，其余用聚合代理。`03-worlds` 的“事件生成器按状态变化挂接”与 `16-veloren` 的 `Simulated/Loaded` 双态可直接借用。
- **核验状态**：已核验（`Q1` 的“1000 年/秒”未实测仍为推断，见覆盖缺口）。

### 冲突 5（G14 + G16）：每 tick 全量 vs 分频/预算；单线程确定性 vs 多线程/GPU
- **正方（全量 + 单线程）最强论据**：`20-powder-toy`、`21-sandspiel`、`06-rim-rs`、`03-worlds`、`13-widelands` 全部单线程/逻辑线程固定顺序；`17-project-alice` 也是单线程固定 tick；确定性、可回放、可撤销、无锁竞态。`14-space-station-14` 的答案是“不是多线程模拟，而是每系统预算分帧”。
- **反方（多线程/GPU）最强论据**：`02-gaia-maker` 用 SoA 双缓冲 + rayon 让热/水扩散并行；`17-project-alice` 在“只读→块内并行→串行提交”两阶段用 `parallel_invoke`（`system_state.cpp:5135`）；`16-veloren` `par_iter_mut` 错峰；`12-mindustry` `AsyncCore` 固定线程池 + 四层碰撞并行 + 流场 12 ms 后台预算；`24-alien` 全 GPU + CUDA Graph。吞吐量差距是数量级的。
- **风险实锤**：`12-mindustry` `ControlPathfinder` 寻路线程写、主线程读同一 Map（`ControlPathfinder.java:126-130,1205-1210`，见 `CONFLICT_PRESCAN.md` 避坑 #4），`05-stella-dei` 双缓冲但 `newTemperature[邻居]` 读改写无同步；`13-widelands` 双线程粗锁 `kObjects` 过宽自认；`08-dwarfcorp` 后台线程建 GPU 资源；`24-alien` 随机来自主机 `rand()` 不可复现。
- **裁决建议**：**模拟主线程单线程 + 固定阶段顺序是《新世界盒》硬约束**；允许的并行只有三种：① 阶段内“只读列 → 私有/双缓冲写 → 串行提交”（结果与线程数无关，写目标按固定分区）；② 后台预算线程产出**只读发布副本**（流场类，主线程只读已发布版本）；③ 与模拟无关的视图/资源加载。GPU 只做渲染与独立视觉层。预算切片必须以“固定工作量/节点数”而不是墙钟定义完成 tick（否则不同机器行为分叉），CI 加“单线程 vs 8 线程 StateHash 一致”门禁。回应 G16 与 `Q2`：`05-stella-dei` 竞争为代码级静态确证，未运行复现。
- **核验状态**：已核验（静态）。

### 冲突 6（G09）：声明式数据 + 编译/校验 vs 运行时脚本/反射 API
- **正方（声明式数据）最强论据**：`14-space-station-14` YAML + `Content.YAMLLinter` 门禁；`06-rim-rs` XML Def 继承 + `DefId<T>` 句柄；`18-cataclysm-dda` `generic_factory` + 未读字段审计；`11-porcupine-fork` JSON 组件 + `[BuildableComponentName]` 反射注册；`12-mindustry` revision JSON 自动迁移；`27-neighborly` Pydantic 定义编译器。数据可 diff、可校验、可被工具消费。
- **反方（运行时脚本/反射）最强论据**：`13-widelands` Lua 两阶段懒加载 + 生产 DSL + Add-on `preload/postload` 让内容作者不碰 C++；`10/11-porcupine` MoonSharp + Mono.CSharp 运行时编译让 Mod 可写逻辑；`12-mindustry` Rhino 沙箱 JS + `LExecutor` 单块 VM 让玩家造“程序化工厂”；`31-neomodloader` Roslyn 运行时编译 + Harmony 让闭源 WorldBox 生态繁荣；`35-dfhack` Lua 5.3 + C++ 插件 + XML IDL；`32/34` 纯反射驱动闭源对象。
- **适用边界**：自研（Rust）：首版 = 强类型 schema 原型 + 加载期校验 + 少量数据化条件/效果；脚本 VM 放低频逻辑与内容扩展，热点留原生（`13` 的“DSL 编译成本地动作”是最佳折中）；反射 API 只适合闭源宿主移植，不做长期契约。
- **裁决建议**：**分层**：`wb_data` 原型/RON（含继承、校验、内容哈希）→ `wb_api` 稳定契约（Observation/Intent/Event）→ `wb_script` 可选沙箱（只挂决策点、带燃料/内存/指令预算、确定性随机、只发 Intent）。禁止“字符串函数名找不到就运行时 null”的形态（Porcupine 坑）；所有脚本入口要有加载期/启动期存在性校验。
- **核验状态**：已核验。

### 冲突 7（新）：编译期组件拼装（Mindustry）vs 运行时 ECS（SS14/Thrive）
- **正方（编译期拼装）最强论据**：`12-mindustry` 48 个 `@Component` 经 `@EntityDef` 拼装，`EntityProcess`（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60`）生成实体类、池化 `create/reset`、`Groups`、`EntityMapping`，并把 `@SyncField` 的 `_TARGET_/_LAST_` 插值（`EntityIO.java:131`）与 revision 迁移（`:47`）一并生成；运行时是 AoS 实体，内存/序列化/网络最简单，没有构件型迁移的债。
- **反方（运行时 ECS）最强论据**：SS14/Thrive 需要运行时按数据组合组件（YAML 原型声明组件集合、Mod 新增组件），且“查询组合”本身就是玩法（Thrive 的系统时间表按组件读写声明生成并行槽）；编译期拼装无法表达“YAML 里声明新组合”或“Mod 带自己的组件类”。
- **适用边界**：实体种类封闭、由核心团队定义、Mod 只改数值/内容时，编译期拼装（或 Rust 的宏/`build.rs` 生成）更省；需要数据侧自由组合组件、第三方系统挂接时用运行时 ECS。
- **裁决建议**：**《新世界盒》处于前者与 SoA 之间**：内核列式 SoA 已享受“编译期确定布局”的好处；若未来需要“内容原型声明可选能力”，优先用“标签位 + 可选列/稀疏层 + 一个小注册表”而非引入运行时 ECS；只有重访触发命中才上 hecs。
- **核验状态**：已核验。

### 冲突 8（新）：Actor 粒度——每车/每出行一个 Actor vs 车道内值数组
- **正方（细粒度 Actor）最强论据**：每个 `Trip` 有独立生命周期与目的回调，`Fate::Die` 回收天然；`SwitchLane` 作为独立 Actor 连接左右车道，横向变道可独立积分；泛型 trait 让 `Lane` 同时扮演 `Actor/LaneLike/Temporal/Link/RoughLocation/Constructable`（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:248`；`lane/mod.rs:11`）。
- **反方（聚合值数组）最强论据**：同项目自己的实锤：车是 `Lane.microtraffic.cars: CVec<LaneCar>` 值数组，一维弧长排序，`TripID` 只是随消息搬运的身份；插入是线性扫描（作者 TODO “optimize using BinaryHeap?”），`SwitchLane` 每车找下一辆是 O(n)；若每车一个 Actor，一次规划生成的海量 `Lane`/`SwitchLane` 再叠加每家庭、每 Trip 一个 Actor 会放大消息与调度成本（被否记录第 3 条）。
- **适用边界**：低频、有独立事务语义的对象（家庭、企业、区域、建筑、行程）做 Actor；高频、同构、只在一维/局部相互作用的个体（车、人群、粒子）做容器内值数组 + 相位错峰。
- **裁决建议**：内核不引入 Actor；但在数据结构上沿用这条粒度原则：**大规模同构个体放紧凑值数组（列式 SoA），异步事务用命令/事件表达**。
- **核验状态**：已核验。

### 冲突 9（新）：代码生成 vs 手写可读/可调试
- **正方（代码生成）最强论据**：`12-mindustry` 的实体/IO/revision 生成消除“加字段忘同步、改字段忘兼容、新实体忘分组”四类漂移；`14-space-station-14` 三个 Roslyn 生成器 + 30 余个分析器让 3,000 余个系统/组件不失控；`19-citybound` 靠 `kay_codegen` 用 29% 生成代码换掉手写消息样板；`17-project-alice` 生成解析器/FIF 接口/Lua 绑定/OOS 报告器，并用 JIT vs 解释器对拍。
- **反方（手写）最强论据**：`06-rim-rs` 手写约 50 个 `sim/*.rs` driver + `Sim` 列，换来可单测、可逐 tick 对照 trace、零运行时/构建期魔法；Citybound 的 44 个 `kay_auto.rs` 让 rust-analyzer 跳转与错误信息受损 `[推断]`；`10-project-porcupine` 的反射注册 + 字符串回调让失败点后移。生成器本身也是代码，会漂移（`26-worldengine` 的 `is_applicable()` 从未被调用即“接口在、机制不在”）。
- **适用边界**：重复度不足 8–10 个变体、或逻辑本身是需要精细调试的规则（AI 决策、经济公式、寻路）时手写；跨切面样板多到必然漂移时生成。
- **裁决建议**：Rust 侧首版不写独立生成器：用 serde 派生 + 少量 `#[derive(Validate)]` / `#[derive(ContentHash)]` 宏 + 类型登记簿宏；只有当“内容/状态/网络/存档四份表示”出现第 3 个以上同步点或实体类型 > 50 时，再为 IO/迁移/调度引入 `build.rs` 或 proc-macro 生成，并强制“生成物可被 `cargo expand` 审阅 + 金样测试”。
- **核验状态**：已核验（IDE 影响为 `[推断]`）。

### 冲突 10（新）：全局单例/服务定位 vs 显式上下文注入
- **正方（全局单例）最强论据**：`09-goblin-camp`（7 个 `Inst()`）、`07-keeperrl`（`Game::getContentFactory()`）、`17-project-alice`（`gamerule`/全局状态容器）、`12-mindustry`（`Vars` 静态字段 + `import static mindustry.Vars.*`）都证明它让原型期开发快、样板少、存档集中；`08-dwarfcorp` 的 `WorldManager` partial 服务定位让每个子系统一个文件。
- **反方（显式注入）最强论据**：`01-ashfolk` 构造函数注入 `WorldState/IdentifierSource/Chronicle/EffectLog` 后有 Worker 隔离与 370 个测试文件；`14-space-station-14` 用 IoC 容器 + `[Dependency]` 至少保证依赖可见、可替换；`28-cultivation-world-sim` 用 `HostDependencies/GameCommandDependencies` dataclass 传参（尽管领域层仍有模块级注册表）；`09-goblin-camp` 自己“唯一单测只测 `Coordinate`”就是全局单例的账单。
- **适用边界**：单人原型可短期用单例，但一旦要并行、多局并存、无头测试或热重载，单例立刻变成阻塞；DI 容器只是把依赖显式化，不解决系统间耦合（SS14 的 2,233 个 `[Dependency]` 是上限警告）。
- **裁决建议**：**《新世界盒》从第一天禁止进程级可变全局**：`World`/`Sim` 作为显式参数或 `&mut` 上下文；`wb_core` 只允许不可变常量与线程局部临时缓冲；测试并发跑 4 个不同种子世界证明无串扰。跨领域依赖用“注册到 `wb_api` 的服务 trait + 构造注入”，不引入运行时 IoC 容器。
- **核验状态**：已核验。

### 冲突 11（新）：数据驱动“参数化” vs 代码枚举分支
- **正方（参数化）最强论据**：`02-gaia-maker` 气候、群系、肥力、能源效率都用同一 `linear_interpolation(&[(f32,f32)], x)`（`02-gaia-maker:src/planet/misc.rs:4`），改平衡不必改代码；`27-neighborly` 把属性、关系倾向、地点偏好做成数据规则；`07-keeperrl` 80+ `Effect` 变体组合。
- **反方（枚举需改码）最强论据**：`02-gaia-maker` 自己——`Structure`/`BuildingEffect` 在新行为加入时要在 `advance` 与四个文件的 `match` 里各改一处（`reports/02-gaia-maker/REPORT.md:670-720`）；`33-zhulu-rebuild` 的职官表同时存在 `Offices.json` 与代码里的 `GetExpectedSeats/GetOfficeTitle` 双重来源；`26-worldengine` 的元类注册仍需同步颜色表/测试索引表。**数据化不彻底等于双轨**。
- **适用边界**：数值、阈值、权重、配方、效果列表用数据；控制流/新机制类型（新系统、新求解器、新拓扑）用代码 + 统一的“效果/处理器注册表”；不要让数据文件宣称能表达代码才能做的新行为。
- **裁决建议**：数据文件只描述“**已注册的效果/条件/反应原语**”（SS14 的 EntityEffects/ChemicalReaction 模式、07 的 `Effect` 变体），并配套加载期引用校验；新增机制必须加原语 + 文档 + 测试，禁止在数据里出现“隐式按名字分支”的开关。`02-gaia-maker` 的查表和 `EnumDiscriminants` 去重可照抄其形式、不要照抄多处 `match` 的散落。
- **核验状态**：已核验。

## 算法与数据结构速查

> 以下 12 段可直接转成 Rust 代码。标注来源项目；每段给出复杂度、参数/单位与数值/确定性注意点。

### P1 固定阶段逻辑刻骨架（综合 06/02/17/19 的骨架，伪代码）

```rust
// wb_sim::step —— 单线程、固定 dt = 1/TICK_RATE（建议 10 Hz，1 刻 = 0.1 s）
pub fn step(w: &mut World, scratch: &mut Scratch, rules: &Rules, cmds: &mut CommandQueue) {
    let tick = w.tick;
    // 0) 外部命令：先校验（can_*）再入 Intent 队列；非法只记账不崩世界（13/17/01）
    for c in cmds.drain_for_tick(tick) {
        if let Ok(intent) = w.api.validate_command(&c, rules) { w.intents.push(intent); }
        else { w.diag.reject(c, "invalid"); }
    }
    // 1) 感知/只读准备：从已发布列读取，不写共享列（02 的“读旧写新”）
    perception::run(w, scratch);
    // 2) 决策/规划：只产出私有 Intent 缓冲；可并行（只读输入→分区私有缓冲）
    //    rayon::scope(|s| partitions.iter().for_each(|p| s.spawn(|| plan::run_part(w, scratch, p))));
    plan::run(w, scratch, rules);
    // 3) 串行裁决：按 OrderKey 全序合并 Intent，写回列；此处禁浮点归约并行（17/06）
    adjudicate::commit(w, scratch, rules);   // 内部按 (phase, OrderKey) 稳定排序
    // 4) 固定顺序领域阶段：每阶段只读已提交列、写自己的列或发 Intent
    for phase in PHASES {                    // SystemId 总表一处登记（baseline C-08）
        if phase.due(tick, rules) { phase.run(w, scratch, rules); }  // 阶段内自判分频
    }
    // 5) 延迟结构修改与队列派发（23 CommandBuffer / SS14 QueueLocalEvent）
    w.apply_destroy_queue();
    w.apply_spawn_queue();
    w.events.dispatch_due(tick);             // 定向事件按实体构件型分发表；广播最后
    // 6) 帧末：更新脏列、写 EventLog、发布快照增量（第 7 步由 wb_save / wb_app 读锁外完成）
    w.commit_dirty(tick);
    w.tick += 1;
}
```

- 来源：`06-rim-rs:crates/rimworld_sim/src/sim.rs:729`（固定顺序 `tick`）、`02-gaia-maker:src/planet/mod.rs:135`（唯一编排点）、`17-project-alice:src/gamestate/system_state.cpp:4937`（`single_game_tick`）、`23-thrive:src/general/base_stage/WorldSimulation.cs:447`、`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156`。
- 复杂度：`O(Σ_p (N_p·c_p) + I·log I)`，`N_p` 为阶段 p 遍历规模，`I` 为本刻 Intent 数（排序 `I log I`）；预算约束见 P9。
- 注意：步骤 2 的并行只写“分区私有缓冲”，步骤 3 串行提交；阶段顺序写死或由拓扑生成，但**发布到 `wb_app` 的快照必须在 tick 边界**（与 `SimState` 一样一个 Resource）。

### P2 四类队列的类型边界（06/13/17/01 共有做法）

```rust
pub struct Command { pub client: ClientId, pub seq: u32, pub at_tick: u64, pub body: CommandBody } // 外部输入：可校验/可回放
pub struct Intent  { pub entity: EntityId, pub phase: PhaseId, pub order_key: OrderKey, pub body: IntentBody } // 模拟内部提案
pub struct Job     { pub id: JobId, pub actor: EntityId, pub kind: JobKind, pub stage: Stage, pub reserves: SmallVec<[ResId; 4]> }
pub struct ScheduledEvent { pub due_tick: u64, pub seq: u64, pub payload: ScheduledPayload } // 延迟后果（TimerWheel 装）
// 约束：Command 只能由 wb_sim 入口消费；Intent 只在 adjudicate 阶段提交；Job 由调度员发布给 NPC；
//        ScheduledEvent 只表达“到期触发”，不是事件总线；四者各自有独立 ID 命名空间。
```

- 来源：`13-widelands:src/logic/game.cc:850`（UI→PlayerCommand）、`17-project-alice:src/gamestate/commands_containers.hpp:11`（命令头+载荷）、`01-ashfolk:src/workers/simulation-worker-api.ts:131`（带时间戳命令批）、`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`（`Sim::apply(Command)`）、`13-widelands:src/commands/cmd_queue.h:28`（时间轮）。
- 注意：`at_tick` 在双时钟下归属世界钟；墙钟到世界钟的换算由 `wb_app` 做一次（`01-ashfolk` 用墙钟时间戳切批，`13-widelands` 跨线程过期命令顺延到 `gametime+1`）。

### P3 定向事件分发表（SS14 式，伪代码 + 复杂度）

```
// 注册期（启动）：subs[(comp_idx, event_idx)] = vec<Handler>，按 Order 稳定排序并拓扑校验（冲突抛错）
// 构型缓存：archetype_dispatch[archetype_id][event_idx] = Option<Vec<Entry>>
fn dispatch(entity, event):
    arch = entity.archetype()                 # 组件组合位掩码/构件型 id
    entries = arch_cache[arch].get(event.id)
    if entries is None:
        entries = []
        for comp_idx in arch.components:      # 只在首次对该 (arch, event) 触发时构建
            for h in subs.get((comp_idx, event.id), []):
                entries.push(Entry{h, comp_idx, order: h.order})
        entries = stable_sort_by_order(entries)
        arch_cache[arch][event.id] = entries   # 冻结后不可变，可在分发中安全执行
    for e in entries:
        if let Some(comp) = entity.try_get(e.comp_idx):   # 现取，已删除则跳过
            if event.is_cancelled() and !e.handles_cancelled: continue
            e.handler(comp, by_ref(event))
```

- 来源：`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533`（`BuildArchetypeEntries`）、`:562`（`EntDispatch`）、`EntityEventBus.Ordering.cs:14`、`EntitySystemManager.cs:244`。
- 复杂度：首次 `O(|comp|·k·log k)`，之后每次 `O(k')`（`k'`=该构件型上该事件的处理器数），对比“遍历全部系统”的 `O(S)` 或“全表广播”的 `O(S·E)`；内存 `O(A·Et)` 随构件型数 `A` 与事件种类 `Et` 稀疏增长。
- 注意：SS14 的教训是“分发表解决按组合分发，不解决遍历性能”；自研若系统数 < 30、组合少，直接按阶段调函数或 `match` 更简单，待“处理器 × 组合”变大再引入位掩码缓存。

### P4 声明式顺序的拓扑排序与冲突校验（SS14/Thrive 式，伪代码）

```
fn resolve_order(systems):
    edges = []                                  # a -> b 表示 b after a
    for s in systems:
        for x in s.after:  edges.push((x, s))
        for x in s.before: edges.push((s, x))
    # 双向约束一致性检查：同一系统对同一目标不能既 before 又 after（SS14 Ordering 校验）
    if conflict(edges): return Err(OrderConflict{...})     # 启动期抛错，不静默
    order = kahn_toposort(systems, edges)                  # 无依赖的并列节点按 SystemId 升序，确定性
    if has_cycle(order): return Err(OrderCycle{...})
    return Ok(order)
```

- 来源：`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244`（`CalculateUpdateOrder`）、`EntityEventBus.Ordering.cs:14`；`23-thrive:src/tools/SystemToSchedule.cs:75`（属性→时间槽）。
- 复杂度：`O(V + E + V log V)`（并列按 ID 排序），V=系统数，E=约束数；启动一次即可。
- 注意：拓扑只给偏序；为了确定性，并列节点必须用稳定次序（SystemId 升序或注册表顺序），否则重排/平台差异会改变语义。Thrive 的并行槽位还要求声明 `Reads/Writes` 才能判冲突。

### P5 哈希分频与相位错峰（06/16/19/04 共有公式）

```
// 目标：每条记录同一周期 period 只触发一次，且全图均匀摊开
offset(seed, entity_id, purpose) = hash64(seed ^ salt(purpose) ^ entity_id) % period
due(entity, tick, purpose, period) = (tick % period) == offset(seed, entity, purpose)
// 变体（Veloren/Citybound）：按实例 id 取相位而非随机
due_v2(entity, tick, period) = (tick % period) == (entity_id % period)
```

- 来源：`06-rim-rs:crates/rimworld_sim/src/sim.rs:1356`（`interval_part` 哈希偏移）、`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`（`SIMULATED_TICK_SKIP=10`，`(seed+tick)%10`）、`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254`（`ticks % 10 == instance_id % 10`）、`04-songs-of-foss` 经度错峰槽（见术语 T08）。
- 复杂度：`O(1)` 判定；均匀性由 hash 保证（不要用 `rand()%N`，会破坏存档一致性与确定性；不要用 `entity_id % period` 且实体 id 连续时，小 id 段会挤在同相）。
- 注意：跳帧触发时必须配“累计 dt”：`dt_acc = (tick - last_tick) * BASE_DT`（Veloren 累计 10 tick 的 dt），否则行为速率随分频改变；若周期不是 2 的幂，用乘法取模或 `hash % period` 的整数余数即可。

### P6 帧预算 + 跨帧可续状态机（SS14 式，伪代码）

```
states = [Revalidate, TileEqualize, ActiveTiles, ... , AtmosDevices]     # 枚举化，可存档游标
fn update_processing(dt, budget_ms = 3.0):
    t0 = now()
    while (now() - t0) < budget_ms and state != Done:
        for _ in 0..CHECK_EVERY:                      # 每 30 个对象查一次时钟（SS14）
            if cursor >= len(work[state]): state = next(state); cursor = 0; break
            work[state][cursor].step(); cursor += 1
        if state == Done: break
    save_cursor({state, cursor})                      # 下一 tick 从游标续跑
```

- 来源：`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620`、`:682`、`:700`（`Revalidate→...` 状态机）、`:620` 每 30 瓦片查时钟。
- 参数：`budget_ms` 取单 tick 预算的 10–30%（若 tick=10 Hz、单步 4 ms 预算，则预算 1–2 ms 更合理；SS14 是 15 TPS 下 3 ms）；`CHECK_EVERY=30` 是检查粒度（过小则计时开销高，过大则超支）。
- 复杂度：均摊 `O(work_total)`，单帧上界由 `budget_ms` 钉住；**确定性注意**：若“完成于哪一 tick”影响行为，则不得按墙钟切片——改为“每 tick 固定处理 W 个工作项”（`ext-research-sim-foundations.md` §3.3），或像 SS14 一样只影响“刷新延迟”而不影响规则结果。

### P7 时间轮命令桶（Widelands 式，公式与顺延）

```
BUCKET_SIZE = 65536                       # 2 的幂，duetime % BUCKET_SIZE 做位与
fn enqueue(cmd): buckets[cmd.duetime & (BUCKET_SIZE-1)].push(cmd)      # 每桶内 priority_queue 按 duetime 升序
fn run_until(now):
    while true:
        q = buckets[now & (BUCKET_SIZE-1)]
        if q.empty() or q.top().duetime > now: break
        cmd = q.pop()
        if cmd.duetime < now:              # 跨线程迟到/过期：顺延到 now+1（Widelands game.cc:850-868）
            cmd.duetime = now + 1; enqueue(cmd); continue
        execute(cmd); write_sync_stream(cmd)       # 与回放日志同点写入
```

- 来源：`13-widelands:src/commands/cmd_queue.h:28`（`kCommandQueueBucketSize = 65536`）、`13-widelands:src/logic/game.cc:850`、`:1039`、`:1056`。
- 复杂度：入队 `O(log n_b)`（桶内堆），出队均摊 `O(1)` 桶定位；回绕周期 65,536 个 duetime 单位必须进存档（否则读档后桶归属错）。
- 注意：注释记录早期全局 `priority_queue` 在大对局成瓶颈才改定长桶；桶数要覆盖“最大延迟 > 一帧”的世界；过期命令要顺延而不是丢弃。

### P8 睡眠者有序表（Citybound 式，注意 k+1 语义）

```rust
// sleepers 按 —t 升序（即 t 降序），末尾是最早到期；pop() 取 O(1)
fn wake_up_in(&mut self, k: Ticks, id: SleeperId) {
    let at = self.current_instant + k;
    let idx = self.sleepers.binary_search_by_key(&at.iticks(), |&(t, _)| -(t.iticks()))
                 .unwrap_or_else(|i| i);
    self.sleepers.insert(idx, (at, id));             // O(n) 插入，适合休眠者数百量级
}
fn progress(&mut self) {
    for _ in 0..self.speed {                          // speed 是每帧 tick 数，不是倍率
        TemporalID::global_broadcast(world).tick(1.0/TICKS_PER_SIM_SECOND as f32, self.current_instant, world);
        while self.sleepers.last().map(|&(end, _)| end < self.current_instant).unwrap_or(false) {
            let (_, s) = self.sleepers.pop().unwrap(); s.wake(self.current_instant, world);
        }
        self.current_instant += Ticks(1);
    }
}
```

- 来源：`19-citybound:cb_time/src/actors/mod.rs:9-68`（`Temporal`/`Sleeper`/`wake_up_in`）；`TICKS_PER_SIM_SECOND=3`（`units.rs:1-2`，见 DEEP_DIVE §3.3）。
- 注意：严格 `<` + “先广播后检查 + 末尾自增”使 `wake_up_in(Ticks(k))` 实际在 k+1 个 tick 后唤醒（Ticks(0) = 下一个 tick）；无取消接口（需反查时另建有 `deschedule` 的调度器，如 `TaskEndScheduler`）；插入 `O(n)`，休眠者上万应改时间轮或 BTreeMap。

### P9 tick 成本模型与预算不等式（用于定分频/预算参数）

```
单步耗时:  T_step = Σ_{p∈phases} ( f_p · Σ_{q∈queries(p)} N_q · c_q ) + C_fixed
预算约束:  T_step ≤ B_step(ms)     （例：10 Hz → B_step = 100 ms 墙钟，但设计目标应 ≤ 4 ms 以留 25× 余量）
分频设计:  对超过 10% B_step 的阶段 p，取 f_p = 1/period_p，并让 phase_p = hash(p, id) % period_p 错峰
          → 均摊贡献 ≈ (1/period_p)·T_p；最坏单 tick 上界 = Σ_p f_p·T_p（同相全撞时）
并行上限:  在“只读→私有写→串行提交”模型下加速比 ≤ min(N_threads, 可分区数)；串行裁决部分(阶段3/4)不可并行
```

- 来源：综合 `14-space-station-14` 预算体系（大气 3 ms、HTN 4 ms、寻路 256 请求/3 ms）、`06-rim-rs` 分频、`ext-research-sim-foundations.md` §3.3。
- 单位：`T_p` 为该阶段每 tick 全量耗时（ms），`f_p∈(0,1]` 为频率（每 tick 触发概率/占比），`B_step` 为单逻辑刻墙钟预算（ms）。
- 数值稳定性：并行部分的耗时与线程数相关，不能作为存档/回放依据；预算参数应走数据表（`cvar` 式可调）并进“配置版本”，不进裁决哈希。

### P10 SoA 列 + 世代槽位 `Table<T>` 与 ECS 构件型的结构对比

```
// 自研（wb_core::Table<T> + 并列 SoA 列）：
PersonId(u64 stable)  --slot-->  SlotIdx{index: u32, gen: u32} --index--> col.hunger[index], col.mood[index] ...
// 每列 Vec<T> 连续；迭代按 sorted_ids（按稳定 ID 升序）或按分区索引；删除=swap_remove+gen+=1（需同步所有列）
// ECS 构件型（hecs/bevy_ecs）：按组件组合分组，每组每组件一列；查询遍历 archetype 顺序 + 组内稠密数组顺序
内存公式:  SoA 总字节 ≈ Σ_col (N · size_of::<T_col>()) + N · 8(stable id 映射) + 槽位表 N_slots · 8
          ECS 总字节 ≈ Σ_archetype Σ_col (N_arch · size_of::<T_col>()) + 构件型元数据 + 每实体 sparse/表映射
```

- 来源：`ext-research-sim-foundations.md` §2.3（hecs 列式/迭代顺序/`serialize` 半手工）、§2.2（bevy_ecs `Entity` 64 位与 generation 回绕、不能当存档 ID）；`17-project-alice` 的 DataContainer 四层容器（见 `reports/17-project-alice/DEEP_DIVE_pop_economy_threads.md:13-178`）；`02-gaia-maker` 的 `Planet` AoS + `Sim` SoA 双缓冲（`src/planet/sim.rs:11`）。
- 注意：SoA 的删除必须“同步所有列”（用 swap_remove 时逐列搬同一 index，并记录被搬实体的槽位）；稳定 u64 ID 不能直接当数组下标；`generation: u32` 理论会回绕（ext-research §2.3 已注明），需在文档写明或在 slab 层做 64 位。

### P11 原型继承解析 + 延迟重试（CDDA/SS14 式，伪代码）

```
fn resolve_prototypes(defs):
    pending = queue(sort_by(defs, key=load_order))      # 目录广度优先 + 已注册顺序（CDDA）
    while pending not empty:
        progress = false
        for d in pending.copy():
            if any(parent(p) not in db for p in d.parents):
                continue                                  # 留在 pending 等父定义（延迟队列）
            if has_cycle(d): error_and_drop(d)
            merged = merge_parents(d.parents, d.overrides)  # 多父：首父优先；列表字段整体替换（SS14 语义）
            validate(merged): fail => record_error(d)        # 类型/枚举/引用检查；不静默
            db.insert(d.id, precompile(merged))              # 预编译 spawn plan / 哈希
            pending.remove(d); progress = true
        if not progress: error("unresolved parents: ..."); break
    audit_unread_fields()                                # 启动期报告未被任何代码读取的字段（CDDA）
```

- 来源：`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145`（`Parents`）、`:255`（`GetLoadPlan`）、`Content.YAMLLinter/Program.cs:81`；`18-cataclysm-dda:src/generic_factory.h:139`、`:245`；`27-neighborly` 定义编译器（`reports/27-neighborly/REPORT.md:526-575`）。
- 复杂度：`O(D·P)` 最坏（D 定义数、P 父链深度），可用 Kahn 拓扑 + 邻接表降到 `O(D+P)`；重试只对“有待解析父定义”的集合做。
- 注意：多父继承必须写明“首父优先、列表整体替换、不能删父组件”语义（术语 T26）；`partial` 覆盖（`!Remove/!Clear/!Index`）是 SS14 增量机制，不是 Mod 加载顺序；未知字段应报错或告警（`02-gaia-maker` 静默忽略是反例）。

### P12 `KnownState` 增量差分 + 内容哈希（Citybound 式，伪代码）

```
// 计划/状态增量：已知状态与当前状态都是有序数组，先对公共前缀求首个分歧点，再发尾部
fn update_for(known: &KnownState, current: &State) -> Delta {
    let common = known.items.iter().zip(current.items.iter()).take_while(|(a,b)| a == b).count(); // O(k)
    if common == known.items.len() && common == current.items.len() { return Delta::Empty }
    Delta { prefix_len: common, tail: current.items[common..].to_vec() }   // 只发尾部
}
// 空间网格内容哈希：按固定网格（如 100 m）对每格内容求哈希，比较哈希再归并，只重建变更格
fn diff_grid(a: &Grid, b: &Grid) -> Vec<GridCell> {
    a.cells.iter().zip(b.cells.iter()).filter_map(|(x,y)| (hash(x)!=hash(y)).then(|| y.clone())).collect()
}
// 原型身份：PrototypeID = content_hash(influences) —— 内容相同则身份相同（内容寻址），改内容即改身份
```

- 来源：`19-citybound:cb_planning/src/lib.rs:152`（`update_for` 用 `zip().take_while().count()` 求首个分歧点）、`:489`（`actions_to`）、DEEP_DIVE §2.5（增量重建只在“推导结果 vs 客户端已知”与“动作生成”两层）；`19-citybound` 的 `PrototypeID::from_influences` 内容哈希。
- 复杂度：前缀 diff `O(k)`；网格 diff `O(格数)` 但哈希可比、传输只发变更格。
- 注意：内容寻址 ID 的代价是“改内容 = 改身份”，必须存 `schema_version`/`rules_hash`；与单调分配 ID（`24-alien`）不可混用（术语 T51 禁止混用）。

## 选型决策树 / 决策矩阵

### 决策树（按问题顺序回答）

```
Q1 你的实体/内容类型是否封闭（核心团队枚举：人/动物/物品/建筑/船…）？
├─ 是 → 继续 Q2
└─ 否（希望 Mod 以“新组件 + 新系统”方式任意组合、且不重编译内核）
   └─ 运行时 ECS（Rust 选 hecs 0.11.4 库；不要用 bevy_ecs 绑内核），并配 YAML/RON 原型 + 构件型分发表

Q2 规模与主成本是什么？
├─ 同构网格 / 宏观场为主（如 128×64～1024²，每格一值）→ 单大 Resource + SoA 双缓冲 + 固定阶段函数（02/01/17）
├─ 封闭实体 + 大量内容原型 + 每 tick 列更新为主 → 显式 SoA 列 + 世代槽位 + 固定阶段 + 定向事件（本专题首选）
└─ 低频强一致对象 + 跨进程/可编辑会话（规划/家庭/区域/联机）→ Actor 思想作外围服务层（不做每实体邮箱）

Q3 是否要求确定性/回放/联机？
├─ 是 → 单线程固定阶段 + 稳定 ID + OrderKey + 纯函数 RNG；并行只做“只读→私有写→串行提交”；
│       切片用固定工作量而非墙钟；命令日志 + 周期 StateHash（联动专题 12/14）
└─ 否（纯视觉演示）→ 可 GPU/多线程放宽，但仍不把权威状态放 GPU（03 冲突 1）

Q4 内容/Mod/脚本要到什么程度？
├─ 仅改数值与内容 → RON/数据原型 + 继承 + 加载校验 + 效果/条件原语（wb_data）
├─ 要新规则组合但不写代码 → 数据化效果/条件/反应表 + 校验型 DSL（编译成本地动作，13 式）
├─ 要玩家写 AI/算法对抗（I-01）→ 可选 wb_script 沙箱：只读 Observation + 发 Intent + fuel 预算 + 确定性 RNG
└─ 要运行时改引擎/加系统 → 不开放；仅闭源宿主移植期用反射/补丁，长期走版本化公开 API（31/33 教训）

Q5 性能预算吃紧时先做什么？
① 活跃集/脏标记（10×）→ ② 分频 + 哈希错峰（5–10×）→ ③ 帧预算可续状态机（钉住 spike）→
④ 只读→私有缓冲→串行提交的并行（2–4×）→ ⑤ 后台预算线程发布只读副本（流场）→ ⑥ 才考虑 GPU 视觉层
```

### 决策矩阵（✓ 首选 / ⚠️ 可用但需约束 / ✗ 不推荐）

| 范式 | 小规模原型（<100 实体/20 系统） | 中等单机（WorldBox-like，1024²/数千具名） | 大规模/多人（万级在场/多端） | Web/GPU（WASM/浏览器） | 内容爆炸+Mod 任意组合 | 离线世界生成 |
|---|---|---|---|---|---|---|
| 显式 SoA 列 + 固定阶段 | ⚠️ 略重但可直接长成正式内核 | ✓ 首选 | ✓（配分频/并行提交） | ✓（WASM 线性内存友好，01/21 同构） | ⚠️ 需类型登记簿/宏 | ✓（配合 numpy/rayon 阶段） |
| 运行时 ECS（hecs/bevy_ecs） | ✓ 上手快 | ⚠️ 仅在场实体的可选子域；内核不用 | ✓（若组件组合爆炸；注意序列化/顺序） | ⚠️ 包体与迭代顺序 | ✓ 首选 | ✗ 不必要 |
| Actor（消息邮箱） | ⚠️ 概念先行 | ✗（每实体 Actor 成本不可控） | ✓ 仅外围服务/联机会话 | ⚠️ 浏览器单线程可用（19） | ⚠️ 需 trait 插件化 | ✗ |
| OOP 对象图 + 工厂 | ✓ 最快 | ⚠️ 需无全局单例 + 显式 World 上下文 | ⚠️ 并行与测试是债 | ✗ 引擎类型泄漏（10/05 反例） | ⚠️ 靠数据工厂，系统仍要改码 | ⚠️ 可 |
| 组件组合树（DwarfCorp/DF 式） | ✓ | ⚠️ 查找靠遍历、序列化图复杂 | ✗ | ⚠️ | ⚠️ | ✗ |
| 编译期组件拼装 + 代码生成（12 式） | ⚠️ 构建复杂度高 | ✓（封闭实体种类 + 多横切表示时很划算） | ✓（协议/IO/迁移自动生成） | ⚠️ 构建链 | ✗（Mod 不能运行时加组件） | ⚠️ |
| 数据驱动管线（content + 查表） | ✓ 首选 | ✓ 必配 | ✓ 必配 | ✓ | ✓ 必配 | ✓ 必配 |
| 沙箱脚本 VM（Lua/WASM） | ✗ 过早 | ⚠️ 可选，仅低频决策点/Mod | ⚠️ 需 fuel/确定性/版本 | ⚠️ WASM-in-WASM 成本高 | ✓ 作为数据之上的一层 | ✗ 生成期用本地代码 |

## 对《新世界盒》的架构推荐（Rust 独立模拟内核 + Bevy 视图层 + 可选脚本层）

> 本推荐与 `synthesis/blueprint/SHARED_CONTEXT.md` 已锁定的技术栈、`ext-research-sim-foundations.md` 的选型结论以及 baseline 的 `wb_*` crate 命名对齐；对 baseline review 提的“依赖方向箭头是否精确（C-06/C-07）”给出明确表，而不是画单线箭头。

### 7.1 五条总原则

1. **一个写入口、两个世界钟、三类数据流**：所有外部输入只能作为 `Command` 进入 `wb_sim`；世界钟（固定步 `tick: u64`，10 Hz）与墙钟（仅 `wb_app` 插值/动画）分离；内核向外只发三种只读数据：`Snapshot`（全量基准）、`Delta`（自上一帧的增量）、`EventLog/Events`（语义事件）。
2. **内核零引擎**：`wb_core / wb_data / wb_world / wb_path / wb_api / wb_sim / wb_save / wb_headless` 不得依赖 Bevy；CI 用 `cargo tree -p wb_sim -e normal` 做禁止依赖门禁，等价于 `06-rim-rs` 的 `rimworld_sim` 边界。
3. **显式 SoA + 世代槽位 + 稳定 ID + OrderKey**：不用 ECS 当数据库（理由见冲突 1）；`generation: u32` 回绕写进类型文档，需要时用 `u64` 槽位代。
4. **顺序即契约**：`SystemId` 在 `wb_core::sys` 一处登记（回应 baseline C-08）；阶段顺序写死或启动期拓扑 + 冲突抛错；每个阶段声明 `reads/writes/budget/due()`，跨阶段写列在 debug 构建里断言失败。
5. **脚本是外设**：`wb_script` 只依赖 `wb_api` + `wb_core`；它看到的是只读 `Observation`，产出的是 `Intent`；内核不知道脚本 VM 的存在，只调用 `ScriptHost` trait。

### 7.2 crate 划分与依赖边界

| crate | 职责 | 允许依赖 | 禁止依赖 | 关键契约/内容 |
|---|---|---|---|---|
| `wb_core` | 基础类型：`EntityId(u64)`、`Table<T>` 世代槽位、`OrderKey`、`RngStream`（SplitMix64/无状态 hash）、`Time`、定点/查表数学、`Validate`/`ContentHash` 派生宏、错误 | `std`、`smallvec`、`thiserror`、`blake3`（可选） | 任何引擎、任何业务 crate | 无全局可变状态；`SystemId` 总表；`hash64(seed, purpose)` |
| `wb_data` | 内容原型（RON）、继承/抽象/变体、延迟解析、加载期校验、未读字段审计、内容指纹、规则 DSL（条件/效果/反应原语） | `wb_core`、`serde`、`ron` | `wb_sim`、`wb_world`、Bevy | `PrototypeId`（字符串/内容哈希）；`validate()`；`SchemaVersion` |
| `wb_world` | 地形/气候/群系/水文场（列式数组）、世界生成管线、子种子表、分块（Chunk）与 LOD 场 | `wb_core`、`wb_data` | `wb_sim`、Bevy | `WorldMap`（生成期只读 + 运行期可改层）；每阶段子种子 |
| `wb_path` | 空间索引（8×8 桶 CSR + delta/gone）、路径（A* 预算/流场/分区粗图）、`PassGrid` trait | `wb_core` | `wb_world`、`wb_sim`、Bevy | `PassGrid` 契约解耦世界；`RouteCache`；`Reach::{Unknown,Blocked,Reached}` |
| `wb_api` | **对外契约层（纯类型 + 校验函数）**：`Command`/`Intent`/`Event`/`Observation`/`SnapshotView`/`Delta`/`ContentQuery`/`ScriptDescriptor`/`ApiVersion` | `wb_core`、`wb_data`、`serde` | `wb_sim`、`wb_world`、`wb_script`、Bevy | `API_VERSION: u32`；只增不改；serde schema；`Observation` 由内核填充 |
| `wb_sim` | 内核：名册列、阶段管线、Intent 裁决、工作/预留、定向事件总线（按标签/构件型缓存）、规则求值、AI 效用/状态机、事件史、`ScriptHost` trait 调用点 | `wb_core`、`wb_data`、`wb_world`、`wb_path`、`wb_api` | Bevy、`wb_render`、`wb_app`、`wb_save`、`wb_script`（具体 VM）、`wb_net`、`std::fs`/网络 | `World`/`Sim` 显式参数；`step(&mut World, &SnapshotIn, &mut CommandSink)`；`SnapshotFrame`（定义在 `wb_api`） |
| `wb_save` | 分区快照/增量序列化、版本迁移链、内容/生成指纹、原子写 + 多代备份、压缩（zstd/lz4） | `wb_core`、`wb_data`、`wb_api`、`postcard`/`rmp-serde`、`zstd` | `wb_sim`（只消费 `SnapshotFrame` 视图）、Bevy | `saveVersion` + `migrate()`；`manifest` 段表；SHA-256/Blake3 |
| `wb_headless` | 无头运行器：场景脚本、金种子回放、StateHash、性能基准、差分对拍、截图(可选) | `wb_core`、`wb_data`、`wb_world`、`wb_path`、`wb_api`、`wb_sim`、`wb_save` | Bevy、`wb_render`、`wb_app` | `scenario.toml` + `--years N --dump DIR`；与 `wb_app` 共用 `wb_sim` |
| `wb_script`（可选） | 沙箱 VM（WASM 组件或带 fuel 的 Lua）、`ScriptHost` 实现、脚本包加载、脚本状态分区序列化、op/内存预算、确定性适配 | `wb_core`、`wb_api` | `wb_sim`、`wb_world`、Bevy、任何文件/网络 API（除加载期宿主读包） | `Engine::decide(&ObservationView, &mut Fuel) -> Option<Intent>`；每 tick 总脚本预算；超限降级原生 AI |
| `wb_mod`（可选） | 资源覆盖（VFS）、包依赖求解、特征 DAG、Mod 数据命名空间；脚本 Mod 委托 `wb_script` | `wb_core`、`wb_data`、`wb_api`（可选 `wb_script`） | `wb_sim` 内部类型、Bevy | 事务式启用计划；数据版本；冲突报告 |
| `wb_net`（可选） | 联机会话：命令上行、意图/增量下行、epoch 门控、快照切换；锁步或状态同步按专题 14 裁决 | `wb_core`、`wb_api` | `wb_sim` 内部、Bevy | 只传 `Command`/`Delta`/`Event`；`Epoch`；不直接读 `World` |
| `wb_narrative`（可选） | 事件史导出、模板/LLM 叙事、LLM 网关；只读 `EventLog` | `wb_core`、`wb_api` | `wb_sim`、Bevy | 永不回写世界；保留模板兜底 |
| `wb_render` | Bevy 渲染：瓦片、精灵、光照/着色器、UI widget 绑定；只读 `wb_api` 帧类型 | `wb_api`、`wb_core`、Bevy 渲染子 crate | `wb_sim`、`wb_world`、`wb_save` | 无游戏逻辑；只消费 `SnapshotView`/`Delta` |
| `wb_app` | Bevy 应用装配：输入→`Command`、帧同步（可见实体才 spawn 为 Bevy 实体）、插值、相机、音频、暂停/倍速（暂停只停 `step`，不丢输入）、自动存档触发 | `wb_render`、`wb_api`、`wb_core`、`wb_data`；可选 `wb_script`/`wb_net`/`wb_mod` | 直接依赖 `wb_sim` 内部类型（可经 feature 调 `wb_headless` 共用内核，但只走 `wb_api`） | `FixedUpdate` 驱动 `step`（累积固定步）；`Update` 只做表现；SnapshotSync 实体映射表 |

**对 baseline “箭头”问题的修法**：不要写成 `wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path` 的单链（它暗示 `wb_render` 依赖 `wb_save`、`wb_save` 依赖 `wb_sim`）。正确的依赖是**分层表 + 一个契约 crate `wb_api`**：`wb_sim` 依赖 `wb_core/wb_data/wb_world/wb_path/wb_api`；`wb_save` 与 `wb_render` 都只依赖 `wb_api`（不互相依赖、不依赖 `wb_sim`）；`wb_app` 同时依赖 `wb_render/wb_api`，通过 `wb_sim` 的门面（或与 `wb_headless` 共用的 `wb_engine` 装配函数）拿 `SnapshotFrame`。若希望 `wb_app` 不直接依赖 `wb_sim`，可把“调用 `step` 并发布帧”的薄封装放 `wb_api::runner` 或新增 `wb_engine`（只做装配，不含规则）。

### 7.3 数据流图

```
                        ┌──────────────────────────── wb_app (Bevy, 表现线程) ───────────────────────────┐
 玩家输入/神力/快捷键 ─▶│ Input → CommandBuilder ──(Command, wall_tick)──▶ CommandQueue                 │
 相机/UI/暂停/倍速     │        ▲                                                      │              │
                        │        └──────────── SnapshotSync: 只把“可见/近景”稳定 ID 映射为 Bevy 实体 ─┤
                        └────────┬───────────────────────────────────────────────────────│──────────────┘
                                 │ 读 PublishedFrame（ArcSwap 三缓冲，锁外）               │ 写命令（有界队列）
                                 ▼                                                         ▼
 ┌──────────────────────────────────── wb_sim（模拟线程，单线程，固定 tick = 0.1 s）────────────────────────────────────┐
 │ CommandQueue.drain(tick) → 校验(can_*) → IntentQueue                                                                  │
 │ Phase 0  Perception   : 读“已发布列/上刻快照”，产只读感知视图                                                         │
 │ Phase 1  Planning     : 原生效用/状态机/HTN + [wb_script: Observation → Intent]，分区并行写私有缓冲                   │
 │ Phase 2  Adjudicate   : 按 (phase, OrderKey, EntityId) 全序合并 Intent，写回列（禁浮点归约并行）                     │
 │ Phase 3..N 领域阶段   : Move/Economy/Realm/Battle/Territory/Fire/Climate/Ecology/AI(宏观) … 各自声明 reads/writes/due  │
 │   · 定向事件总线（按标签/构件型缓存处理器数组；tick 末 QueueLocalEvent 派发）                                          │
 │   · Job/Reservation（专题 06）与 TimeWheel（专题 05）                                                                │
 │ Phase N+1 CommandBuffer : apply_spawn / apply_destroy（更新期禁结构修改）                                             │
 │ Phase N+2 Dirty/EventLog: 收集脏列、写事件史（append-only）、更新 StateHash                                            │
 └───────────────┬──────────────────────────────────────────────┬───────────────────────────────────────────────────────┘
                 │ 发布 PublishedFrame{tick, Snapshot(基准), Delta, Events}（只读、不可变）  │ 事件史/只读快照
                 ▼                                                              ▼
   wb_app::SnapshotSync → wb_render（插值 dt/墙钟，渲染）         wb_narrative / 调试面板 / 统计
                 │
 自动存档/手动存档 ▼（tick 边界，复制帧句柄）
   wb_save：分区序列化 → 迁移链 → 内容/生成指纹 → 临时文件 + 原子替换 + 3 代备份

 可选外围：wb_script（由 wb_sim 的 Planning 阶段经 ScriptHost trait 调用；只读 Observation，只出 Intent）
           wb_net（命令上行 / 帧下行；Epoch 门控）；wb_mod（启动期叠加数据，不触内核状态）
```

### 7.4 `wb_sim` 内部的模块边界

- **列所有权（Column Ownership）**：每个 SoA 列（如 `pos.x/pos.y`、`hunger`、`health`、`civ_id`、`ai_state`）在类型系统/注册表里声明唯一 `owner: SystemId`；非 owner 阶段只能读；debug 构建用“写版本号 + 阶段断言”捕获越权（等价于 SS14 `[Access]` 的 Rust 版，简单实现：`World` 暴露 `read::<Col>()` / `write_owned::<Col>(SystemId)`）。
- **事件目录**：`wb_sim::events` 一处登记全部事件（定向 `RaiseLocal<T>` / 广播 `Publish<T>` / 延迟 `QueueLocal<T>`），带 `order`、`cancel` 语义、`ByRef` 风格借用；与 `wb_api::Event`（对外事件史）分开，避免内部事件泄漏为公共 API。
- **规则求值**：条件/效果/反应表由 `wb_data` 加载、`wb_sim::rules` 解释（SS14 EntityEffects / ChemicalReaction 式）；新机制 = 新原语（Rust enum/struct + 校验 + 测试），数据只引用已注册原语。
- **AI 槽位**：每个决策实体有 `DecisionProvider` 槽：`Native(Utility | Fsm | HtnSpec)` 或 `Script(Handle)`；天然 AI 与脚本走同一个 `Intent` 接口，天然 AI 是脚本的 fallback（超时/异常/超预算）。
- **预算表**：每个阶段/系统的 `budget_ms`、`period`、`offset_salt` 由 `wb_data` 的 `tick_schedule.ron` 加载（回应 Gaia 的“硬编码 `% N` 与 RON 参数混杂”）；预算超限写诊断事件（限频），不静默。

### 7.5 与 I-01“生物行为脚本/可编程 API”的边界

`synthesis/ideas/IDEAS_REGISTRY.md:5` 把 I-01 定义为“生物/聚落/国家脚本化行为接口（数据 DSL + 沙箱脚本 + 可选可视化），允许玩家/Mod 写 AI 参与算法对抗（Screeps/Robocode/Gladiabots 式）”。它对架构的要求是“**可编程但不破坏确定性、性能与公平**”，边界如下：

| 维度 | 允许 | 禁止 | 依据/对照 |
|---|---|---|---|
| 输入 | 每决策点拿只读 `Observation`：自身组件视图、半径内感知实体摘要、所属聚落/政体聚合值、订阅的事件；可用 `RngHandle::fork("scout")` | 任何 `&mut World`/实体句柄写权限；读未探索区域（战争迷雾）；读其他脚本实例的私有状态 | Veloren `ActorSystemData` 只给 rtsim 最小 ECS 读权限；SS14 `[Access]`；Citybound `Observation` 式语义下行 |
| 输出 | 白名单 `Intent`：`Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal`（带目标、参数、请求优先级）；所有 Intent 经与原生 AI 相同的 `can_*` 校验与 OrderKey 裁决 | 直接改字段、直接生成/销毁实体、直接发内部事件、直接调用其他系统 | Widelands `PlayerCommand`、Alice `can_*/execute_*`、Rim-rs `Sim::apply(Command)`、Ashfolk 命令校验 |
| 随机 | `rng = hash(world_seed, script_id, entity_id, tick, purpose)` 派生；或内核给的确定性流句柄（每 tick 重置） | `thread_rng`/时间/系统熵/浮点未定义行为 | 术语 T43/T44；`06-rim-rs` 独立流 `push_state_seeded(hash(...))`；`16-veloren` 错峰用 `(seed+tick)` |
| 时间与并发 | 只在决策点被内核调用（`OnThink(interval)`、`OnEvent`、`OnSpawn/OnDeath`）；脚本内不得 sleep/等待/自行起线程 | 在移动积分、裁决、事件分发中间插队；阻塞调用；跨 tick 持锁 | Thrive `[RunsOnMainThread]`；SS14 事件分发安全迭代；`28` 的“LLM IO 不持世界锁”同理 |
| 预算 | 每脚本每决策 op/指令数上限（如 2,000–10,000 op）+ 每实体每 tick 内存上限 + 全局“每 tick 脚本总预算”（如 ≤ 0.1–0.2 ms 或固定 op 总量） | 无上限循环/递归/分配；依赖墙钟切片决定完成 tick | Mindustry `LExecutor` 逻辑块计费；`14` 预算体系；ext-research §3.3“固定工作量而非墙钟” |
| 状态 | 脚本实例状态序列化为 `<script_id, version, blob>` 独立分区进快照；脚本升级走迁移/丢弃策略 | 序列化宿主对象图；把脚本状态塞进实体列 | 术语 T130（插件数据分区）；Widelands Lua 持久化白名单的教训；`33` 快照分区 |
| 失败 | 异常/超时/超预算 → 该实体本次回退原生效用 AI + 限频诊断 + 计数；死循环由 fuel 中止 | 脚本错误崩 tick、静默吞异常 | `28` 未知任务失败封闭 + test_mode fallback；`09` 空桥反例；`08` 空 catch 反例 |
| 安全与公平 | WASM 组件（wasmi/wasmtime）或带 fuel 的 Lua 沙箱；能力白名单；排行榜按统一 op/内存预算比较 | 文件/网络/系统调用；把宿主秘密（种子/其他玩家状态）暴露给脚本 | `13`/`12` 沙箱；`31` publicized 私有成员是反例；I-01 的“算法对抗”需要可比较的预算 |
| 内容注册 | 脚本包在 `wb_data` 注册（`ScriptDescriptor` + 版本 + 适用决策点），启动期校验引用；脚本提供者与内容 ID 分离 | 脚本按字符串函数名隐式挂在任意事件上（Porcupine 教训） | `14` 原型 + YAML linter；`10` `functionName` 运行时才报错的反例 |

**分层落地顺序（I-01）**：L0 数据 DSL（`LifeEvent`/`Effect`/`Trait`/条件表，`wb_data` 解释；覆盖 80% 行为定制）→ L1 沙箱脚本（`wb_script`；仅 `OnThink`/`OnEvent` 两个决策点起步；算法对抗与高级 Mod）→ L2 原生扩展（新原语/新系统，走 `wb_api` 版本化，需重编译内核与测试）。L0 与 L1 输出同一种 `Intent`，L2 由内核开发者实现为原生 `DecisionProvider`。

### 7.6 迁移路径与重访触发

| 阶段 | 内容 | 验收（可自动化） | 重访/回退信号 |
|---|---|---|---|
| P0（1–2 周） | 工作区 + `wb_core/wb_data/wb_world/wb_path/wb_api/wb_sim/wb_headless` 骨架；固定 `step` 骨架（P1 伪代码）；`Table<T>` + 列 + `OrderKey`；`CommandQueue`；`SnapshotFrame` 三缓冲；headless 场景 runner | `cargo tree` 禁止依赖通过；同种子同命令 → StateHash 一致；1 万格 + 2,000 具名个体 10 Hz ≤ 单步 4 ms（目标） | 单步 > 4 ms 且 profiler 显示多列空读 → 评估 hecs 对照 |
| P1 | `wb_render/wb_app`（Bevy）只读快照 + 可见实体映射 + 插值 + 相机 + UI 输入→Command；Tilemap/精灵/autotile 按专题 19 | 无头与带窗口 StateHash 一致；暂停/倍速/读档重放的 tick 一致；帧时间不随模拟倍速波动 | render 侧帧耗时 > 8 ms → 优化可见性/批处理，不动模拟 |
| P2 | 数据原型继承 + 校验 + 未读字段审计 + 规则原语；定向事件总线（先按标签/`match` 分发，处理器 > 30 引入缓存分发表）；系统顺序声明式拓扑 + 冲突抛错 | 内容 lint（引用/范围/循环）；事件顺序冲突启动失败；坏原型拒绝加载并给行号 | 若数据结构承载不了某类内容 → 先加原语/列，再评估 ECS 子域 |
| P3 | 活跃集 + 脏标记 + 分频/错峰表 + 帧预算可续状态机（天气/生态/AI 重活）；只读→私有缓冲→串行提交并行；StateHash 门禁 | 单线程 vs 8 线程 StateHash 一致；预算超限有诊断且不改变规则完成 tick（固定工作量） | 若出现必须由内容包动态加组件 → 触发 hecs 2 周对照原型 |
| P4 | `wb_save` 迁移链 + 原子写 + 3 代备份；`wb_script` L0→L1；`wb_mod` 数据覆盖；`wb_net` 按专题 14 决策 | 旧档金样升级通过；脚本超时/超预算回退原生且 StateHash 可复现；Mod 冲突启动失败 | L1 脚本影响 StateHash 或单步超预算 → 收缩到仅宏观决策点 |

## 避坑清单

1. **坑：每 tick 全量查询/遍历所有实体或组件。** 现象/后果：`O(系统数 × 实体数)` 热循环，帧预算被吃光后只能砍玩法。证据：`14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` 的 TODO“别每 tick 查询所有电力组件”；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698` 的字典枚举查询；`02-gaia-maker` 每周期全图串行扫描；`06-rim-rs` `work.rs:486` 对候选逐个 `can_reach` A*。规避：活跃集 + 脏列表 + 分桶索引 + 查询缓存，阶段入口先看 `due()` 与 `dirty.is_empty()`。
2. **坑：把“系统—系统依赖”当解耦，或用事件总线口号掩盖直接互调。** 证据：`Content.Server` 2,233 个 `[Dependency] XxxSystem` 字段（如 `14-space-station-14:Content.Server/Body/Systems/RespiratorSystem.cs:35`、`Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36`）。规避：明确写清“哪层解耦”；跨领域调用收敛到门面（`wb_api`），领域内允许直接函数调用；用依赖清单做 CI 检查（禁止 `wb_sim` 依赖 `wb_render`）。
3. **坑：组件/数据类里写逻辑，或用“方法式事件”做请求—响应。** 证据：`reports/15-ss14-docs/notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md`（SS14 明令禁止 Method Event，只允许系统方法内部包装）；`23-thrive` 组件无方法、多步操作走同文件 `Helpers`。规避：数据纯化 + 系统/Helper 单一写入口；需要返回值用系统方法，不借事件。
4. **坑：用字符串函数名/类名做唯一契约，缺失时运行时才失败。** 证据：`10-project-porcupine` XML 的 `functionName`/`onFire` 缺函数时返回 null（`Furniture.IsEnterable` 直接 `(Enterability)ret.Number`）；`11-porcupine-fork` 的 `Trigger` 用首参类型名选域；`27-neighborly` `"type"` 类名字符串拼错运行时才报。规避：字符串 ID 配加载期/启动期存在性校验，或用宏/代码生成常量（如 `classids.properties` 只追加）。
5. **坑：全局可变单例/静态服务定位。** 证据：`09-goblin-camp` 7 个 `Inst()` 单例（`Game.cpp` 3,004 行、`NPC.cpp` 3,650 行，唯一单测只测 `Coordinate`）；`12-mindustry` `Vars` 静态字段 + `import static`；`19-citybound` `static mut SYSTEM`（`cb_browser_ui/src/lib.rs:37` 自注 not thread safe）；`17-project-alice` 全局 `g->`。规避：`World/Sim` 显式参数或上下文注入；`wb_core` 禁止可变全局；测试并行跑多种子世界。
6. **坑：系统顺序靠“碰巧的注册顺序/代码位置”，冲突不报错。** 证据：`27-neighborly` 插件系统默认 `priority=0` 无法插入组内；`17-project-alice` 依赖写在 `single_game_tick` 注释；`14-space-station-14` 之所以做拓扑校验正因为隐式顺序会引入难复现时序 bug。规避：阶段顺序写死或声明式拓扑 + 启动期冲突/环抛错；并列按 `SystemId` 升序保证确定性。
7. **坑：更新/遍历期间直接增删实体或重排容器。** 证据：`23-thrive` 强制 `CommandBuffer`/删除队列（`WorldSimulation.cs:447`、`:822`）；`14-space-station-14` 事件分发安全迭代的前提是遍历不可变表并跳过已删组件（`EntityEventBus.Directed.cs:562`）。规避：所有结构修改进 `spawn_queue`/`destroy_queue`，阶段末按稳定 ID 排序应用；禁止迭代中 `swap_remove` 当前集合。
8. **坑：分频相位用运行时 `rand()%N`，或全部实体同刻触发尖峰。** 证据：`06-rim-rs` 用 `hash_offset(id, period)`（`sim.rs:1356`）；`16-veloren` 用 `(seed+tick)%10`；`19-citybound` 用 `ticks%10==instance_id%10`；反例：`16-veloren` 若不用累计 dt 会让跳帧改变行为速率。规避：相位 = `hash(seed, id, purpose) % period`；跳帧用累计 dt 或离散概率；把 `(period, offset_salt)` 写进 `tick_schedule.ron`。
9. **坑：用帧间隔/墙钟/引擎 `ElapsedGameTime.Milliseconds` 驱动规则或自动保存。** 证据：`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`（`ElapsedGameTime.Milliseconds` 只取余数）；`02-gaia-maker:src/manage_planet.rs:79` 把模拟挂 `FixedUpdate` 却用 `Time<Real>` 自门控；`13-widelands` 自动保存受帧率影响（`src/logic/game.cc:878-881` TODO）。规避：固定步 `tick: u64` 驱动规则；自动保存排入固定 `gametime` 事件；墙钟只在 `wb_app` 用于插值。
10. **坑：原型加载失败仍注册 / 未知字段静默忽略 / 用 `serde(default)` 当迁移。** 证据：`10-project-porcupine` 失败仅打日志仍 `Set(prototype)`；`02-gaia-maker` RON 有 `SimParams` 无对应字段的冗余项被忽略；`06-rim-rs` `serde(default)` 不是迁移。规避：加载期校验（类型/枚举/引用/循环）+ 未读字段审计 + `saveVersion` 显式迁移链（专题 12）。
11. **坑：代码生成占比重、生成物不可读，IDE 跳转/错误信息受损；或生成器与手写两套并存漂移。** 证据：`19-citybound` `kay_auto.rs` 44 个 6,378 行 ≈ 手写 29%；`26-worldengine` `is_applicable()` 从未被调用。规避：只在重复 ≥ 8–10 变体时生成；生成物要能用 `cargo expand` 审阅 + 金样测试；生成器与手写共用同一 schema 源。
12. **坑：把 ECS 当数据库后查询慢、序列化难、迭代顺序破坏确定性。** 证据：`16-veloren` 被否“未加载 NPC 常驻 ECS”（组件无统一序列化路径）；`06-rim-rs` 被否“模拟搬进 Bevy ECS”；`14-space-station-14` 查询仍是字典枚举并注释“将来用 Arch”。规避：内核列式 SoA；ECS 只在视图层；可重访条件见冲突 1。
13. **坑：Actor 粒度过细（每车/每出行/每个小对象一个邮箱）。** 证据：`19-citybound` 自己把车放 `Lane.microtraffic.cars` 值数组，并否“每车道一线程分片”；`add_car` 线性插入、`SwitchLane` O(n²)、`global_broadcast` 无空间过滤。规避：高频同构个体用容器内值数组 + 相位错峰；Actor 只给低频事务对象/服务。
14. **坑：跨层手工同步多份字段表（帧字段、协议字段、存档字段）。** 证据：`01-ashfolk` `frame.ts`/`FrameBuilder`/`frameBuffers` 三处手工同步（`docs/plan.md:67-68`）；`11-porcupine-fork` `Parameter.ToJson` 只写首键。规避：字段表单一数据源 + 代码生成/宏 + 契约测试；帧结构用 `#[repr(C)]`/serde 同一结构。
15. **坑：后台线程写、主线程读同一结构；或并行归约浮点。** 证据：`12-mindustry` `ControlPathfinder` 寻路线程写、主线程读（`ControlPathfinder.java:126-130,1205-1210`）；`05-stella-dei` 双缓冲但 `newTemperature[邻居]` 读改写无同步；`02-gaia-maker` 并行闭包内 `get_rng()`。规避：只读→私有/双缓冲写→串行提交；后台线程只发布只读副本；账本求和用整数或按 ID 串行累加。
16. **坑：用墙钟切“可续任务”的完成 tick。** 证据：`ext-research-sim-foundations.md` §3.3 指出按毫秒切片会使不同机器在不同 tick 完成 → 行为分叉；`14-space-station-14` 的预算只影响刷新延迟时才安全。规避：固定工作量/节点数每 tick；或把预算切片限定在与规则结果无关的系统（大气刷新、AI 候选扫描）。
17. **坑：运行时编译 Mod 代码/反射私有成员无 ABI、无沙箱。** 证据：`10-project-porcupine` Mono.CSharp 运行时编译；`31-neomodloader` publicized 程序集 + 私有成员 + 无法卸载已加载 Mod；`33-zhulu-rebuild` 字符串类型名 `HarmonyPatch("Docks", ...)` 解析到 0Harmony 使 5 个守卫空枪。规避：长期契约走版本化公开 `wb_api`；Mod 代码只进沙箱脚本或独立进程；补丁必须登记 + 启动回查 + 二分屏蔽清单。
18. **坑：数据驱动半途而废——数据参数化但新增行为仍要改多处 `match`/枚举。** 证据：`02-gaia-maker` `BuildingEffect` 在 `buildings.rs/heat_transfer.rs/water.rs/biome.rs` 各自匹配、新增行为改 `advance` 与枚举；`33-zhulu-rebuild` 职官 JSON 与代码 `GetExpectedSeats/GetOfficeTitle` 双重来源。规避：数据只引用“已注册原语”；新增机制 = 新原语 + 单点注册 + 测试，不在多处散落 `match`。
19. **坑：死代码/双轨/接口在而调度不在。** 证据：`12-mindustry` `EntityGroup.fixedUpdate` 定义但全仓未调用（报告静态结论，Q7 仍待重跑核验）；`26-worldengine` `is_applicable()` 从未被调用；`06-rim-rs` 308 处 `COMPATIBILITY TODO`；`09-goblin-camp` Python 桥调用全注释。规避：功能要么接入并测，要么删；接口存在性由测试/CI 断言调用。
20. **坑：空 catch/静默失败吞异常。** 证据：`08-dwarfcorp` 570 处空 catch、`09`/`12`/`24` 的静默分支；`12-mindustry` 的 `ValidateException` 可静默的前提是有统一捕获与日志。规避：限频告警 + 关键路径守护 + 失败计数进诊断面板；失败要带实体/命令/原型上下文。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

| 级别 | 动作 | 技术方案 | 参考项目与锚点 | 预估工作量 / 风险 |
|---|---|---|---|---|
| Must | M1 冻结内核边界与禁止依赖 | 建 workspace 分层表（§7.2）；`wb_sim` 不依赖 Bevy/IO/脚本/网络；CI `cargo tree` 门禁 + 禁止 `unsafe` 于 `wb_sim`（或集中白名单） | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`；`02-gaia-maker:src/planet/mod.rs:135` | 0.5–1 人日；风险低 |
| Must | M2 固定阶段管线 + `SystemId` 单一总表 + 启动期校验 | `PHASES` 写死顺序或声明式拓扑；`due()` 分频三元组；并列按 `SystemId` 降序稳定；CI 钉住阶段顺序快照 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:729`；`14-space-station-14:.../EntitySystemManager.cs:244`；`17-project-alice:.../system_state.cpp:4937` | 1–2 人日；风险低 |
| Must | M3 显式 SoA 列 + 世代槽位 `Table<T>` + 稳定 u64 ID + `OrderKey` | 按列 `Vec<T>`；`Table<T>` idx+gen；稳定 ID 映射；删除 swap_remove 同步所有列；`OrderKey` 全序；单元测试覆盖 gen 回绕假设 | `ext-research-sim-foundations.md` §1.2/§2.3；`17-project-alice:.../commands_containers.hpp:11`；`02-gaia-maker:src/planet/sim.rs:11` | 2–3 人日；风险中（列同步易错，靠测试） |
| Must | M4 命令队列 + Intent 提交（只读→私有缓冲→串行裁决） | `Command`（外部）→ `Intent`（内部）；规划阶段可 rayon 分区写私有缓冲；裁决按 `(phase, OrderKey, EntityId)` 稳定排序；禁浮点归约并行 | `13-widelands:src/logic/game.cc:850`、`:1039`；`17-project-alice:.../system_state.cpp:5135`；`06-rim-rs:.../sim.rs:654` | 2 人日；风险低–中 |
| Must | M5 三缓冲只读帧（Snapshot/Delta/Events）+ 版本号 | `ArcSwap<PublishedFrame>` 或三缓冲；`tick/epoch` 单调；`wb_app` 只读；`StateHash` 按帧算 | `01-ashfolk:src/workers/simulation-worker-api.ts:131`、`src/game/world-mirror.ts:114`；`02-gaia-maker:src/saveload.rs:57` | 2 人日；风险低 |
| Must | M6 定向事件总线（先 `match` 分发，处理器 > 30 再引入按标签/构件型缓存） | 事件目录一处登记；`order` 启动校验；`QueueLocal` 延迟；处理器遍历不可变表、现取组件 | `14-space-station-14:.../EntityEventBus.Directed.cs:533`、`:562`；`EntitySystem.cs:156` | 2–3 人日；风险中（顺序语义） |
| Must | M7 数据原型继承/延迟解析/加载期校验/未读字段告警 | `wb_data` 加载器按 §P11；`#[derive(Validate)]`；内容哈希；`schema_version`；错误带行号 | `14-space-station-14:.../EntityPrototype.cs:145`、`:255`；`Content.YAMLLinter/Program.cs:81`；`18-cataclysm-dda:src/generic_factory.h:139`、`:245` | 2–3 人日；风险中（继承语义要写死） |
| Must | M8 无头 runner + 金种子回放 + 周期 StateHash + 单/多线程一致门禁 | `wb_headless scenario.toml --tick N --dump DIR`；固定种子 + 命令日志重放；每 100 tick 哈希；`--threads 1 vs 8` 对比 | `17-project-alice` 确定性测试矩阵；`13-widelands` 无头回归；`06-rim-rs` 差分 trace | 2–3 人日；风险低（越早做越省） |
| Must | M9 活跃集/脏标记 + 分频/错峰表 + 预算可续状态机 | 活跃块位图 + `dirty` 区；`tick_schedule.ron` 管 `period/offset`；大气/火/生态/流场先接入；预算超限诊断 | `01-ashfolk:src/simulation/simulation.ts:186`（活跃集）；`14-space-station-14:.../AtmosphereSystem.Processing.cs:620`；`12-mindustry:.../BuildingComp.java:655` | 3–5 人日；风险中 |
| Must | M10 先立 I-01 契约类型：`Observation`/`Intent`/`Event`/`ApiVersion` | `wb_api` 纯类型 + serde schema + 版本；内核先只用 Observation/Intent；脚本 VM 后接；写契约测试 | `19-citybound` 语义下行思路；`16-veloren:common/src/rtsim.rs:235`；`synthesis/ideas/IDEAS_REGISTRY.md:5` | 1–2 人日设计；风险低 |
| Should | S1 Bevy 视图层只做“可见实体映射 + 插值”，不做游戏逻辑 | `wb_app` 维护 `EntityId → bevy::Entity` 映射表；不可见即 despawn；相机驱动 LOD；暂停只停 `step` | `23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12`；`02-gaia-maker:src/manage_planet.rs:79`；`06-rim-rs:crates/rimworld_app/src/main.rs:152` | 2–3 人日；风险中 |
| Should | S2 规则原语化（效果/条件/反应表）+ 单一数值管道 | 枚举/结构体原语 + 注册表；`ModifierPipeline` 式 `result=(base+ΣAdd)×ΠMult`；数据只引用原语 | `14-space-station-14` EntityEffects；`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19`、`:48`；`02-gaia-maker:src/planet/misc.rs:4` | 2–4 人日；风险中 |
| Should | S3 类型登记簿 + `#[derive(ContentHash)]`/`Validate` 宏 | 一处登记所有内容类型/列 owner/事件；生成文档；加载期检查字段读取覆盖 | `36-df-structures:StructFields.pm:667`（元数据编译思路）；baseline 的“类型登记簿”建议 | 1–2 人日；风险低 |
| Should | S4 流场/寻路后台预算：只发布只读副本 | 后台线程算流场/分区粗图，完成后 `ArcSwap` 发布；主线程读 `complete_weights`；未就绪用旧副本 | `reports/12-mindustry/REPORT.md:370-440`（`Pathfinder.java:82,284-355`，报告锚点）；`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md`（流场/发布副本）；`16-veloren` 错峰 | 2–3 人日；风险中（跨线程） |
| Should | S5 脚本层 L0（数据 DSL）先行，L1（沙箱）后置 | L0：`LifeEvent`/`Effect`/Trait 数据表；L1：wasmi/wasmtime 或带 fuel 的 Lua，只挂 `OnThink`/`OnEvent`；每 tick 总预算；失败回退原生 AI | 对照 §7.5；`27-neighborly:src/neighborly/life_event.py:223`；`12-mindustry` LExecutor 计费；`13-widelands` 生产 DSL | L0 1–2 人日；L1 5–10 人日；风险高（沙箱/确定性） |
| Should | S6 诊断可观测性：阶段耗时直方图、事件/队列深度、预算超限、拒绝命令原因 | `metrics` 模块；限频告警；`/diag` 快照；与 `wb_narrative`/调试面板共用事件史 | `14-space-station-14` 指标/`ToPrettyString`；`33-zhulu-rebuild` 兼容报告；`28` 失败封闭+告警 | 1–2 人日；风险低 |
| Nice | N1 编译期/宏生成“实体类型 × 能力”的 SoA 列与序列化 | 用 proc-macro/`build.rs` 按类型登记簿生成列访问器、序列化、默认值、校验；保留 `cargo expand` 可读 | `12-mindustry:annotations/.../EntityProcess.java:60`、`EntityIO.java:131`；`23-thrive` 生成时间表 | 3–6 人日；风险中（过早引入会拖慢迭代） |
| Nice | N2 原型热重载（仅开发构建） | 文件监视 + 解析入新 `PrototypeDB` → 原子切换 `ArcSwap`；游戏内实例直引旧原型的问题用内容 ID 间接引用规避 | `19-citybound` `config_manager` 热重载；`13-widelands` 懒加载；`31` 热重载教训 | 2–4 人日；风险中 |
| Nice | N3 回放/时间倒流/编辑器预览 | 基于“只读帧 + 命令日志 + Dirty 增量”实现；预览用“仅视觉模拟”子集 | `23-thrive` 三态模拟；`20-powder-toy` `SnapshotDelta`；`01-ashfolk` 镜像 | 5+ 人日；风险中高 |
| Nice | N4 多节点/Actor 外围服务 | 若做联机或跨进程编辑器，再把“规划/会话/市场”包成 Actor 式服务，内核消息化边界 | `19-citybound` `cb_time/src/actors/mod.rs:9`；被否记录 `per-lane-thread-sharding` | 视需求；风险高 |

## 证据锚点汇总

> 共 160 条，逐条回读 `repos/` 行内容核验（commit 以各项目报告标注为准；`14-space-station-14` 为 `e283f8c`、`19-citybound` 为 `817de55`、`12-mindustry` 为 `19a0f40`、`18-cataclysm-dda` 为 `45f787b`）。表中 `…` 为路径缩写，完整路径见附录 A。

| # | 锚点 `project_id:path:line` | 符号/行内容要点 |
|---|---|---|
| 1 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533` | `BuildArchetypeEntries` 构件型事件分发表构建 |
| 2 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:562` | `EntDispatch` 分发循环（现取组件、安全迭代） |
| 3 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9` | `internal sealed class Archetype`（轻量构件型） |
| 4 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:11` | 注释“Will use Arch at some point…” |
| 5 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` | `CalculateUpdateOrder` 系统拓扑排序 |
| 6 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326` | `TickUpdate` 每 tick 调度 |
| 7 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156` | `QueueLocalEvent` 延迟到 tick 末 |
| 8 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272` | `TickUpdate(float frameTime, bool noPredictions, …)` |
| 9 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441` | `DirtyInternal` 脏组件 |
| 10 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698` | `EntityQueryEnumerator<TComp1>`（字典枚举查询） |
| 11 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16` | `LifeAddToEntity` 生命周期 |
| 12 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` | `UpdateOrderSeq` 事件顺序拓扑 |
| 13 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145` | `Parents` 多父继承 |
| 14 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:255` | `GetLoadPlan` 预编译生成计划 |
| 15 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` | `UpdateProcessing` 跨帧状态机入口 |
| 16 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:682` | `ProcessAtmosphere` 状态机 |
| 17 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:700` | `case AtmosphereProcessingState.Revalidate` |
| 18 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11` | `ProcessCell` 归档扩散 |
| 19 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117` | `Archive` 每瓦片归档 |
| 20 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121` | TODO：Archive 占 LINDA 约 1/5 耗时 |
| 21 | `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26` | `_planQueue = new(0.004)` 4 ms 队列 |
| 22 | `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:178` | `UpdateNPC(ref int count, int maxUpdates, …)` 128 NPC 配额 |
| 23 | `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:342` | `Update(HTNComponent, float)` 执行 |
| 24 | `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` | `PredictTicks` 重放未确认输入 |
| 25 | `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704` | `ResetPredictedEntities` 回滚 |
| 26 | `14-space-station-14:Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56` | `PauseUpdating` 单 bool（并发天灾应引用计数） |
| 27 | `14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` | TODO：别每 tick 查询所有电力组件 |
| 28 | `14-space-station-14:Content.Server/Body/Systems/RespiratorSystem.cs:35` | `[Dependency] AlertsSystem`（2,233 个系统依赖之一） |
| 29 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36` | `[Dependency] SharedPhysicsSystem` |
| 30 | `14-space-station-14:Content.Shared/Atmos/TileAtmosphere.cs:154` | `AirArchived` 归档槽（顺序无关前提） |
| 31 | `14-space-station-14:Content.YAMLLinter/Program.cs:81` | `ValidateInstance` 原型校验门禁 |
| 32 | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` | 模拟 crate 仅依赖 defs/thiserror/serde（无 Bevy） |
| 33 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:654` | `Sim::apply(Command)` 唯一命令入口 |
| 34 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:729` | `Sim::tick` 固定顺序 |
| 35 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356` | `interval_part` 哈希错峰 |
| 36 | `06-rim-rs:crates/rimworld_app/src/main.rs:116` | `Time::<Fixed>::from_hz(TICKS_PER_SECOND)` |
| 37 | `06-rim-rs:crates/rimworld_app/src/main.rs:152` | `FixedUpdate` 的 `tick_sim` |
| 38 | `06-rim-rs:crates/rimworld_app/src/main.rs:235` | `fn tick_sim(mut sim: ResMut<SimState>, speed: Res<SimSpeed>)` |
| 39 | `06-rim-rs:crates/rimworld_sim/src/think.rs:222` | `think(tree, ctx)` ThinkTree 解释器 |
| 40 | `06-rim-rs:crates/rimworld_sim/src/think.rs:288` | `"ThinkNode_PrioritySorter"` 分支 |
| 41 | `06-rim-rs:crates/rimworld_sim/src/think.rs:327` | `"ThinkNode_SubtreesByTag"` 数据级挂点 |
| 42 | `06-rim-rs:crates/rimworld_sim/src/think.rs:820` | `GiverEnv`（WorkGiver 按类名字符串分发区） |
| 43 | `06-rim-rs:crates/rimworld_sim/src/work.rs:129` | `giver_lists` 工作优先级公式 |
| 44 | `06-rim-rs:crates/rimworld_sim/src/work.rs:486` | `closest_thing_reachable` 逐候选 A* |
| 45 | `06-rim-rs:crates/rimworld_sim/src/reservation.rs:84` | 预留结构字段 `stack_count` |
| 46 | `06-rim-rs:crates/rimworld_app/src/camera.rs:30` | 相机/LOD 缩放区 |
| 47 | `06-rim-rs:crates/rimworld_sim/src/path.rs:218` | `struct Frontier`（4 叉堆 A*） |
| 48 | `02-gaia-maker:src/planet/mod.rs:135` | `Planet::advance` 唯一阶段编排 |
| 49 | `02-gaia-maker:src/planet/mod.rs:154` | `Planet::update` 暂停/操作后重算 |
| 50 | `02-gaia-maker:src/manage_planet.rs:79` | `.add_systems(FixedUpdate, update.run_if(in_state(Running)))` |
| 51 | `02-gaia-maker:src/manage_planet.rs:160` | `fn update(...)` 模拟入口 |
| 52 | `02-gaia-maker:src/planet/heat_transfer.rs:54` | `atemp_new.par_iter_mut()` 双缓冲并行 |
| 53 | `02-gaia-maker:src/planet/sim.rs:11` | `pub struct Sim` 派生场工作区 |
| 54 | `02-gaia-maker:src/planet/misc.rs:4` | `linear_interpolation(table, x)` 查表 |
| 55 | `02-gaia-maker:src/planet/civ.rs:176` | `CHANGE_WEIGHT: OnceLock<Vec<WeightedIndex<u32>>>`（缺陷点） |
| 56 | `02-gaia-maker:src/saveload.rs:57` | `save_to(planet, save_state, auto)` |
| 57 | `02-gaia-maker:src/planet/animal.rs:44` | `process_each_animal`（聚合存量扫描） |
| 58 | `02-gaia-maker:src/planet/biome.rs:196` | `let mut rng = misc::get_rng();`（并行闭包内非确定） |
| 59 | `19-citybound:cb_time/src/actors/mod.rs:9` | `pub trait Temporal` |
| 60 | `19-citybound:cb_time/src/actors/mod.rs:37` | `TemporalID::global_broadcast(world).tick(...)` |
| 61 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:19` | `Microtraffic` 结构（derive Compact/Clone） |
| 62 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:248` | `impl Temporal for Lane` |
| 63 | `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254` | `do_traffic = current_instant.ticks() % TRAFFIC_LOGIC_THROTTLING` |
| 64 | `19-citybound:cb_simulation/src/transport/lane/mod.rs:11` | `Lane` Actor 定义 |
| 65 | `19-citybound:cb_server/main.rs:79` | `system.process_all_messages()`（回合循环） |
| 66 | `19-citybound:cb_server/main.rs:100` | `networking_finish_turn()` 跳步 |
| 67 | `19-citybound:cb_planning/src/lib.rs:152` | `PlanHistory::update_for` 首个分歧点差分 |
| 68 | `19-citybound:cb_planning/src/lib.rs:489` | `PlanResult::actions_to` 动作组 |
| 69 | `19-citybound:cb_planning/src/lib.rs:753` | `pub trait PlanningLogic` 纯函数规划 |
| 70 | `19-citybound:cb_browser_ui/src/lib.rs:37` | `// TODO: not thread safe for now` |
| 71 | `19-citybound:cb_browser_ui/src/lib.rs:66` | `kay::ActorSystem::new(Networking::new(...))` |
| 72 | `16-veloren:rtsim/src/lib.rs:56` | rtsim “almost aggressively simplistic data…” 文档注释 |
| 73 | `16-veloren:rtsim/src/lib.rs:162` | `pub struct RtState` 三张 AnyMap |
| 74 | `16-veloren:rtsim/src/lib.rs:236` | `pub fn bind<R: Rule, E: Event>` |
| 75 | `16-veloren:rtsim/src/lib.rs:314` | `pub fn tick` |
| 76 | `16-veloren:rtsim/src/rule/mod.rs:28` | `pub trait Rule` |
| 77 | `16-veloren:rtsim/src/ai/mod.rs:150` | `pub trait Action` 组合子 |
| 78 | `16-veloren:rtsim/src/data/nature.rs:7` | 注释：只保存对世界的“modifications” |
| 79 | `16-veloren:common/src/rtsim.rs:235` | `pub enum NpcActivity`（窄消息） |
| 80 | `16-veloren:rtsim/src/data/mod.rs:37` | `CURRENT_VERSION: u32 = 11`（不符即重建） |
| 81 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97` | `SIMULATED_TICK_SKIP: u64 = 10` |
| 82 | `12-mindustry:annotations/.../EntityProcess.java:60` | `process(RoundEnvironment)` 组件拼装生成入口 |
| 83 | `12-mindustry:annotations/.../EntityProcess.java:346` | `if(!usedFields.add(f.name()))` 字段冲突报错 |
| 84 | `12-mindustry:annotations/.../EntityProcess.java:792` | 生成 `nameMap.put(name, constructor)`（EntityMapping） |
| 85 | `12-mindustry:annotations/.../EntityIO.java:47` | `//load old revisions` 版本化读取 |
| 86 | `12-mindustry:annotations/.../EntityIO.java:131` | `writeSync` 生成 `@SyncField` 同步/插值 |
| 87 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:655` | `sleep()` 空闲建筑退出热循环 |
| 88 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:869` | `acceptItem` 统一物品接收契约 |
| 89 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:1950` | `updateConsumption` 组合消耗效率 |
| 90 | `12-mindustry:core/src/mindustry/world/Tile.java:240` | `setBlock` 瓦片变更入口 |
| 91 | `12-mindustry:core/src/mindustry/world/Tile.java:609` | `preChanged()` 变更前事件 |
| 92 | `12-mindustry:core/src/mindustry/entities/EntityGroup.java:46` | `EntityGroup(type, spatial, mapping)` 构造 |
| 93 | `12-mindustry:core/src/mindustry/entities/EntityGroup.java:258` | `add(T)` 分组注册 |
| 94 | `13-widelands:src/commands/cmd_queue.h:28` | `kCommandQueueBucketSize = 65536` |
| 95 | `13-widelands:src/commands/cmd_queue.h:30` | 注释：时间轮替代全局 priority_queue 的原因 |
| 96 | `13-widelands:src/logic/game.cc:850` | `Game::do_send_player_command`（过期顺延 `gametime+1`） |
| 97 | `13-widelands:src/logic/game.cc:1039` | `Game::send_player_command` 跨线程入 `pending_player_commands_` |
| 98 | `13-widelands:src/logic/game.cc:1056` | `Game::enqueue_command` 回放日志与入队同点 |
| 99 | `13-widelands:src/logic/game.cc:1086` | `Game::send_player_build_road`（UI 只发命令） |
| 100 | `13-widelands:src/logic/game_controller.h:41` | `class GameController` 单机/回放/联机策略接口 |
| 101 | `13-widelands:src/logic/map_objects/description_manager.cc:74` | `register_directory` 只执行 `register.lua` |
| 102 | `13-widelands:src/logic/map_objects/description_manager.cc:132` | `register_description` add-on 覆盖语义 |
| 103 | `13-widelands:src/logic/map_objects/tribes/production_program.cc:1231` | `ProductionProgram::ActConsume::execute`（生产 DSL） |
| 104 | `13-widelands:src/logic/game.h:67` | 同步流写入条目类型注释 |
| 105 | `13-widelands:src/network/gamehost.cc:2105` | `GameHost::request_sync_reports` 周期校验和 |
| 106 | `18-cataclysm-dda:src/generic_factory.h:139` | `template<typename T>` 统一数据工厂契约 |
| 107 | `18-cataclysm-dda:src/generic_factory.h:245` | `handle_inheritance` `copy-from/abstract/…` |
| 108 | `18-cataclysm-dda:src/activity_actor.h:18` | `class activity_actor` 多态长动作 |
| 109 | `18-cataclysm-dda:src/behavior_oracle.cpp:40` | `predicate_map = {{…` 行为谓词表 |
| 110 | `18-cataclysm-dda:src/level_cache.h:135` | `uint64_t sight_revision = 0;` 多代版本号 |
| 111 | `18-cataclysm-dda:src/map_scale_constants.h:11` | `constexpr int MAPSIZE = 11;` 现实气泡 |
| 112 | `18-cataclysm-dda:src/submap.h:62` | `struct maptile_soa` 子地图 SoA |
| 113 | `18-cataclysm-dda:src/lightmap.cpp:166` | `mark_changed_submaps_dirty` 脏 submap 重算 |
| 114 | `23-thrive:src/general/base_stage/WorldSimulation.cs:36` | `minimumTimeBetweenLogicUpdates = 1/60.0f` |
| 115 | `23-thrive:src/general/base_stage/WorldSimulation.cs:183` | `ProcessLogic(float delta)` 固定步累积 |
| 116 | `23-thrive:src/general/base_stage/WorldSimulation.cs:358` | `CreateEmptyEntity` 唯一创建入口 |
| 117 | `23-thrive:src/general/base_stage/WorldSimulation.cs:374` | `DestroyEntity` 统一销毁 |
| 118 | `23-thrive:src/general/base_stage/WorldSimulation.cs:447` | `StartRecordingEntityCommands()` CommandBuffer |
| 119 | `23-thrive:src/general/base_stage/WorldSimulation.cs:822` | `ProcessDestroyQueue()` |
| 120 | `23-thrive:src/microbe_stage/MicrobeVisualOnlySimulation.cs:12` | 仅视觉模拟（编辑器/图鉴复用） |
| 121 | `23-thrive:src/tools/SystemToSchedule.cs:75` | `ParseSystemAttributes` 属性→时间表 |
| 122 | `27-neighborly:src/neighborly/ecs.py:902` | `def add_system(...)`（插件默认 priority=0） |
| 123 | `27-neighborly:src/neighborly/ecs.py:1102` | `class EventManager` 发布—订阅 |
| 124 | `27-neighborly:src/neighborly/systems.py:782` | `class LifeEventSystem(System)` |
| 125 | `27-neighborly:src/neighborly/life_event.py:223` | `class LifeEvent(Event)` 业务事件三件套 |
| 126 | `27-neighborly:src/neighborly/components/traits.py:87` | `def apply(self, target)` 可逆 Trait |
| 127 | `01-ashfolk:src/simulation/simulation.ts:186` | `export class Simulation`（约 20 系统协调者） |
| 128 | `01-ashfolk:docs/plan.md:48` | “What hurts” 作者自述（新增火山改 35 文件） |
| 129 | `01-ashfolk:docs/plan.md:685` | “No ECS library and no full rewrite…” |
| 130 | `01-ashfolk:src/workers/simulation-worker-api.ts:131` | `createSimulationWorkerApi` 四方法 Worker 门面 |
| 131 | `01-ashfolk:src/game/world-mirror.ts:114` | `export class WorldMirror` 渲染镜像 |
| 132 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:290` | `BinaryTree<long, WorldEvent> _eventsToHappen` |
| 133 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:618` | `Synchronize()` 读档契约 |
| 134 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347` | `EvaluateEventsToHappen()` 无事件跳日期 |
| 135 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1701` | `InsertEventToHappen` |
| 136 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:35` | `OnSpawnEventGenerators` 静态事件钩子列表 |
| 137 | `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265` | `CalculateNextUpdateDate()` 自适应跨度 |
| 138 | `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12` | `MaxAdminCost`（prominence 行政成本上下文） |
| 139 | `07-keeperrl:monster_ai.cpp:1224` | `MonsterAI::makeMove()` 效用行为栈 |
| 140 | `07-keeperrl:task_map.cpp:64` | `TaskMap::getClosestTask` 懒惰任务黑板 |
| 141 | `07-keeperrl:time_queue.h:35` | `makeExtraMove`（TimeQueue 接口区） |
| 142 | `07-keeperrl:time_queue.h:70` | `ExtendedTime::extraTurn`（分桶键组成） |
| 143 | `07-keeperrl:content_factory.cpp:329` | `ContentFactory::readData` 数据加载入口 |
| 144 | `08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:14` | `class Act` 协程行为树（注释） |
| 145 | `08-dwarfcorp:DwarfCorp/World/Voxels/ChunkUpdate.cs:32` | 按 Y 切片失效循环 |
| 146 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` | `ElapsedGameTime.Milliseconds` 时间坑 |
| 147 | `17-project-alice:src/gamestate/system_state.cpp:4352` | LLVM JIT 编译热函数注释 |
| 148 | `17-project-alice:src/gamestate/system_state.cpp:4937` | `state::single_game_tick()` 固定顺序 |
| 149 | `17-project-alice:src/gamestate/system_state.cpp:5135` | `concurrency::parallel_invoke` 块内并行 |
| 150 | `17-project-alice:src/gamestate/commands_containers.hpp:11` | `command_type type;` 命令头 |
| 151 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306` | `componentTypes = new Dictionary<string, Type>()` 反射注册 |
| 152 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:393` | `[XmlAttribute("capacity")]` 组件数据字段 |
| 153 | `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114` | `Job GetJob(Character)`（先删后判坑） |
| 154 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83` | `launchTimestepKernels` 固定内核序列 |
| 155 | `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135` | `SIMULATION_PHASES` 月度相位表 |
| 156 | `28-cultivation-world-sim:src/sim/simulator_engine/simulator.py:10` | `class Simulator` 相位编排器 |
| 157 | `31-neomodloader:services/ModEnablePlan.cs:5` | `internal sealed class ModEnablePlan` 事务式启用 |
| 158 | `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19` | 单一数值管道注释 |
| 159 | `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:48` | `struct Agg { Add; Mult }` 聚合 |
| 160 | `36-df-structures:StructFields.pm:667` | `emit_struct_fields` 反射字段表生成 |

> 行号以外的“被否记录/实现记录”锚点（均为报告目录下真实文件，参见 §详实附录索引）：`reports/01-ashfolk/notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md`、`reports/02-gaia-maker/notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md`、`reports/06-rim-rs/notes/rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md`、`reports/16-veloren/notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md`、`reports/19-citybound/notes/rejected/architecture/2026-12-17-per-lane-thread-sharding.md`、`reports/23-thrive/notes/rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md`、`reports/15-ss14-docs/notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md`、`reports/14-space-station-14/notes/implemented/architecture/2026-12-17-directed-event-bus-archetype-dispatch.md`、`reports/12-mindustry/notes/implemented/architecture/2026-12-17-compile-time-entity-codegen.md`、`reports/13-widelands/notes/implemented/architecture/2026-12-17-two-thread-gross-lock-borrowing.md`、`reports/23-thrive/notes/implemented/architecture/2026-12-17-simulation-presentation-separation-with-generated-schedules.md`。

## 覆盖缺口与置信度

**置信度总评：高。** 核心结论（不用 ECS 当数据库、数据原型与校验、固定阶段 + 定向事件、分频预算、脚本分层、健康的内核/视图边界）均由 2 个以上独立项目与已核验源码锚点支撑；被否记录（6 篇）提供了反方最强论据，避免了“一边倒”引证。

**覆盖缺口与仍为推断/未核验的点**：
1. **运行时基准全部缺失**：项目群均为只读调研，文中所有毫秒/实体数/内存数字都是源码常量或作者注释（如 `14` 的 3 ms/15 TPS、`12` 的 12 ms、`19` 的 `kay_auto` 29%、`18` 的 1.5 MiB/层），不是实测。`《新世界盒》` 的“10 Hz、4 ms/步、1024²”目标需原型实测确认（回应 Q1 的“1000 年/秒”未运行、Q18 的 `06-rim-rs` 差分未跑）。
2. **`12-mindustry` `EntityGroup.fixedUpdate` 是否为死代码**（Q7）：本专题沿用报告静态结论，未重跑全仓调用检索；“实体组固定更新从未调用”只作为风险提示，不作为架构裁决依据。
3. **`19-citybound` 的 kay 运行时外部 crate**（`kay 0.5.1`、`compact`、`descartes`）源码不在仓库，`global_broadcast` 的跨节点路由、ID 版本位语义、`networking_finish_turn` 内部算法均为 `[推断]`（DEEP_DIVE 已标注）。
4. **`02-gaia-maker` 的 `OnceLock` 双 `get_or_init` 与 `biome.rs:196` 并行内 `get_rng()`** 为静态阅读确证，未运行复现（Q5）。
5. **`05-stella-dei` 并行写-写竞争（Q2）** 为代码级静态确证，未复现；`21-sandspiel` 写戳回绕（Q13）与 `22-sands-of-rust` 相位漂移（Q12）不属本专题核心，仅作旁证。
6. **“单线程 vs 多线程 StateHash 一致”**：`ext-research-sim-foundations.md` 给的是建议与外部证据（`17-project-alice`、`02-gaia-maker` 的局部实践），《新世界盒》里需原型验证（尤其 rayon 分块与 `f32` 场所）。
7. **脚本层性能/安全**：43 个材料中只有 `13`/`12`/`17`/`31`/`35` 对脚本 VM 有规模级证据；`wb_script` 的“每 tick 总预算 0.1–0.2 ms、每决策 2,000–10,000 op”为 `[综合推断]` 的起始值，需原型校准；WASM 组件方案在本项目群无实例（`21` 是宿主自身编译到 WASM，不是沙箱脚本）。
8. **I-01 的“算法对抗/排行榜”**：项目群零实现；公平性预算与确定性 RNG 边界完全来自一般工程推理与术语表，属 `[综合推断]`。
9. **未通读全部 43 份 REPORT 的 §7**：本专题回查了 30 份 REPORT §7 + 14 份 DEEP_DIVE + 9 篇 notes；`29-phos`/`30-worldbox-llm`/`37-procgen-links`/`w03`/`w04`/`w05` 仅通过 SUMMARY/范式行与术语表交叉引用，它们对本专题贡献有限（无实时模拟内核架构）。
10. **`19-citybound` `wake_up_in` 的 k+1 语义** 来自 DEEP_DIVE 逐行推导，本专题用源码复看确认了 `binary_search_by_key` 与 `current_instant += Ticks(1)` 结构，但未运行验证；标注为高置信源码结论而非实测。

## 详实附录索引

**本专题主文件引用的核心证据文件（均在 `reports/<id>/` 下）**：

| 项目 | REPORT.md | DEEP_DIVE / 二次深挖 | NOTES（决策/被否） | 台账（READING_LOG / ESSENCE / APPENDIX） |
|---|---|---|---|---|
| 14-space-station-14 | `reports/14-space-station-14/REPORT.md`（§7 架构范式 407-439；§1/§9/§10） | `DEEP_DIVE_content_subsystems.md` + `_part2.md` + `_SUMMARY.md` | `notes/implemented/architecture/2026-12-17-directed-event-bus-archetype-dispatch.md` | `reports/14-space-station-14/READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 15-ss14-docs | `reports/15-ss14-docs/REPORT.md`（§7 271-300） | — | `notes/rejected/architecture/2026-12-17-fcmp-method-events-and-component-logic.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 06-rim-rs | `reports/06-rim-rs/REPORT.md`（§7 492-520；§12） | `DEEP_DIVE_thinktrees_jobs_bevy.md` + `_SUMMARY.md`、`PART_subsystems_driver_notes.md` | `notes/implemented/architecture/2026-12-17-engine-free-deterministic-sim-core.md`、`notes/rejected/architecture/2026-12-17-ecs-simulation-core-and-central-job-queue.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 02-gaia-maker | `reports/02-gaia-maker/REPORT.md`（§7 670-720） | `DEEP_DIVE_bevy_ecs_patterns.md`、`DEEP_DIVE_climate_civ_engine.md` + `_part2/_part3/_SUMMARY.md` | `notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 16-veloren | `reports/16-veloren/REPORT.md`（§7 328-360） | `DEEP_DIVE_rtsim_worldsim_economy.md` + `_SUMMARY.md` | `notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 19-citybound | `reports/19-citybound/REPORT.md`（§7 420-470） | `DEEP_DIVE_traffic_planning_actor.md`（§1、§3、§4） | `notes/rejected/architecture/2026-12-17-per-lane-thread-sharding.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 12-mindustry | `reports/12-mindustry/REPORT.md`（§7 370-440） | `DEEP_DIVE_netcode_entityc.md`（§0、§3.6、§4） | `notes/implemented/architecture/2026-12-17-compile-time-entity-codegen.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 18-cataclysm-dda | `reports/18-cataclysm-dda/REPORT.md`（§7 262-300） | `DEEP_DIVE_map_perf_data.md` + `_SUMMARY.md` | `notes/rejected/architecture/2026-12-17-resident-monster-objects-on-overmap.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 13-widelands | `reports/13-widelands/REPORT.md`（§7 453-500） | `DEEP_DIVE_economy_lua_network.md` + `_part2.md` + `_SUMMARY.md` | `notes/implemented/architecture/2026-12-17-command-queue-time-wheel.md`、`two-thread-gross-lock-borrowing.md`、`notes/rejected/architecture/2026-12-17-global-priority-queue-command-scheduler.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 23-thrive | `reports/23-thrive/REPORT.md`（§7 458-510） | `DEEP_DIVE_autoevo_ecology.md` | `notes/implemented/architecture/2026-12-17-simulation-presentation-separation-with-generated-schedules.md`、`notes/rejected/architecture/2026-12-17-godot-scene-tree-as-gameplay-simulation.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 27-neighborly | `reports/27-neighborly/REPORT.md`（§7 526-580） | `DEEP_DIVE_social_events_story.md`、`DEEP_DIVE_code_review.md` | `notes/rejected/architecture/2026-12-17-routine-and-position-based-simulation.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 10-project-porcupine | `reports/10-project-porcupine/REPORT.md`（§7 412-460） | `DEEP_DIVE_JOBS_AND_AI.md`、`DEEP_DIVE_gas_temp_power_lua.md`、`BUG_CATALOG.md` | `notes/implemented/architecture/2026-12-17-data-driven-scripted-furniture-components.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 11-porcupine-fork | `reports/11-porcupine-fork/REPORT.md`（§7 375-420） | — | `notes/rejected/architecture/2026-12-17-mutable-prototype-state-and-string-parameter-tree.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 07-keeperrl | `reports/07-keeperrl/REPORT.md`（§7 313-360） | `DEEP_DIVE_ai_ecology_squads.md` + `_part2.md` + `_SUMMARY.md` | `notes/implemented/architecture/2026-12-17-time-queue-two-layer-tick.md`、`utility-ai-task-scheduling.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 08-dwarfcorp | `reports/08-dwarfcorp/REPORT.md`（§7 356-400） | `DEEP_DIVE_voxel_plan_ai.md` + `_SUMMARY.md` | `notes/implemented/architecture/2026-12-17-task-act-layered-colony-ai.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 17-project-alice | `reports/17-project-alice/REPORT.md`（§7 214-270） | `DEEP_DIVE_pop_economy_threads.md` | `notes/rejected/architecture/2026-12-17-sequential-victoria2-economy-design.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 01-ashfolk | `reports/01-ashfolk/REPORT.md`（§7 407-460） | — | `notes/rejected/architecture/2026-12-17-ecs-library-rewrite-for-the-grid.md`、`notes/implemented/architecture/2026-12-17-worker-simulation-contract-with-timestamped-commands.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 03-worlds | `reports/03-worlds/REPORT.md`（§7 537-600） | `DEEP_DIVE_macro_civ_events.md` | `notes/implemented/architecture/2026-12-17-event-driven-lazy-scheduling.md` | `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 04-songs-of-foss / 05-stella-dei / 09-goblin-camp / 24-alien / 25-fantasy-map-generator / 26-worldengine / 28-cultivation-world-sim / 31-neomodloader / 32-worldbox-mcp / 33-zhulu-rebuild / 34-worldbox-multiplayer / 35-dfhack / 36-df-structures | 各 `REPORT.md`（§7：532-570 / 386-402 / 350-372 / 451-490 / 449-480 / 437-470 / 426-450 / 316-370 / 475-510 / 445-500 / 316-360 / 510-540 / 436-470） | 对应 `DEEP_DIVE_*`（见各目录） | 对应 `notes/`（如 `28` 的 `llm-writes-state-directly-and-unwired-war.md`、`33` 的 `custom-data-and-pipe-string-authority.md`） | 各目录 `READING_LOG.md`、`ESSENCE.md`、`APPENDIX.md` |
| 蓝图/外部研究 | `synthesis/blueprint/SHARED_CONTEXT.md`、`00-baseline-review.md`（C-06/07/08、GAP-04）、`ext-research-sim-foundations.md`（§1.2/§1.3/§2.2/§2.3/§2.6/§3.3）、`synthesis/ideas/IDEAS_REGISTRY.md`（I-01、I-03）、`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md` | — | — | — |

**附录 A（独立文件）**：`synthesis/themes/04-architecture-paradigms.appendix.md` — 提供 160 条锚点的完整路径与行内容核验记录、43 个项目“架构范式一句话 + 关键 crate/类”索引、以及被否/实现 Agent Note 摘录与重访条件速查。已登记到 `synthesis/themes/EXTRA_INDEX.md`。
