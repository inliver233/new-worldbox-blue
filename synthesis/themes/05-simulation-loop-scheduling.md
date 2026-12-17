# 专题 05：模拟循环、系统调度与时间抽象

> 专题定位：回答“世界怎样随时间推进、各系统何时运行、如何暂停/加速/跳期/离屏演化”，并给出《新世界盒》可直接落地的分层时间轴与分频注册表 | 核心相关项目：01-ashfolk、02-gaia-maker、03-worlds、04-songs-of-foss、06-rim-rs、07-keeperrl、08-dwarfcorp、09-goblin-camp、10-project-porcupine、11-porcupine-fork、12-mindustry、13-widelands、14-space-station-14、16-veloren、17-project-alice、18-cataclysm-dda、19-citybound、20-powder-toy、23-thrive、24-alien、27-neighborly、28-cultivation-world-sim、33-zhulu-rebuild、35-dfhack | 置信度：高（核心结论均有 REPORT 与源码行双重核验；未运行的性能数字与推荐周期标注为推断）

## 一句话结论

《新世界盒》用“单线程固定步长内核（10 刻/秒、400 刻/年）+ 双时钟 + 哈希错峰分频注册表 + 时间轮命令队列 + 帧预算跨帧续跑 + 离屏聚合层”的分层时间轴；倍速只增加每帧逻辑刻数，绝不放缩步长。

## 执行摘要（≤600 字）

24 个相关项目里不存在“唯一正确的主循环”，只存在六类时间模型：固定步长 + 多跑刻（`06-rim-rs` 60Hz 内跑 1/3/6/15 刻、`01-ashfolk` 10Hz 五档倍速、`14-space-station-14` 30Hz 累加器上限 5 刻）、随帧放缩 dt（`12-mindustry` 把 delta 钳到 4 帧、`23-thrive` 以 `WorldTimeScale` 放大每次固定逻辑的 delta、`16-veloren` 用 `TimeScale` 缩放 DeltaTime、`08-dwarfcorp`/`13-widelands` 同样按帧时间推进）、行动点回合（`18-cataclysm-dda` 1 回合=100 移动力）、事件驱动跳日期（`03-worlds` 无事件直接跳到下一个事件日，单格更新跨度 5 年～约 16 万年）、月步进管线（`27-neighborly`、`28-cultivation-world-sim` 的 29 相位）与“全部延迟工作收敛到时间轮”（`13-widelands` 65536 桶命令队列、`07-keeperrl` 按行动时刻分桶）。

高置信共识是：模拟与表现分离；外部输入一律走命令；规则层用固定 dt；慢系统一律“分频 + 错峰 + 预算 + 活跃集”；延迟行为进时间轮/定时器而非 `sleep` 协程；周期定时器用绝对时间戳 `NextUpdate += Interval` 而非累加 frameTime（`15-ss14-docs`）；重系统用毫秒预算 + 游标续跑（`14-space-station-14` 大气 15TPS/3ms 预算、`33-zhulu-rebuild` 每帧 4ms + 8 国双停止）；离屏世界用持久表 + 规则事件 + 稳定 ID 的提升/降级（`16-veloren`）。

最大分歧有四：一是倍速实现（多跑刻 vs 放大 dt），二是 LOD 判定（镜头 vs 模拟状态；蓝图铁律“镜头不改变模拟”要求后者），三是全量 tick vs 事件驱动/跳期，四是确定性单线程 vs 多线程并行。裁决建议：核心固定 10Hz 单线程确定性；倍速只多跑刻；LOD 由持久分区/重要度决定；宏观层可月/年批量或跳期但必须补偿计数器；并行只做“只读计算→私有缓冲→串行提交”。

首要行动：冻结 `TimeConfig` 与全项目分频注册表（解决基线 C-11），实现固定步时钟 + 带序列号命令队列 + 时间轮 + 定期状态哈希/无头回放测试，再把重系统改为预算续跑。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 01-ashfolk | Worker 内 `advance`、双时钟、5 档倍速、地表 32 行切片 | 强 | `01-ashfolk:src/simulation/simulation.ts:45-46`、`:578-659`、`src/simulation/tick.ts:1-3` | tick=0.1s；墙钟预算 0.25s、每批最多 40 刻；笔刷/水位/延时任务走墙钟，世界演化走游戏钟 |
| 02-gaia-maker | `Planet::advance` 12 阶段、真实时间门控、预热 150 周期 | 强 | `02-gaia-maker:src/planet/mod.rs:135-151`、`src/manage_planet.rs:171-217` | 固定顺序 12 阶段；但 `FixedUpdate` 里读 `Time<Real>` 自门控，步长不固定（反例） |
| 03-worlds | 事件驱动离散时间、跳日期、自适应更新跨度、每帧 0.02s 预算 | 强 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`、`Assets/Scripts/2D/GuiManagerScript.cs:24,685-747` | 无固定 tick，事件排入 `BinaryTree<long, WorldEvent>`；无事跳日；单元格 5 年～~16 万年自更新 |
| 04-songs-of-foss | 120 刻/时、86,400 刻/月、经度错峰槽、`4^speed` 帧预算 | 强 | `04-songs-of-foss:sote/game/entities/world.lua:137-148,772-773`、`sote/game/scenes/game.lua:421-491` | 月结按经度摊到整月每个 tick；单帧最多 1/120 秒，超时中止 |
| 06-rim-rs | 60Hz 固定步、哈希错峰 60~2000 周期、相机更新率 1–15、固定系统顺序 | 强 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882,1356-1460`、`hash.rs:8-39`、`camera.rs:16,72-89` | 哈希相位把周期任务摊到不同刻；系统顺序写死；倍速=同一步内多跑 tick |
| 07-keeperrl | `TimeQueue` 分桶、`Model::tick` 五阶段、3ms Intervalometer、暂停 0.99 | 强 | `07-keeperrl:time_queue.h:49-74`、`time_queue.cpp:195-216`、`model.cpp:143-163`、`main_loop.cpp:291-320` | 按行动时刻分桶，玩家优先，`extraTurn` 半回合加速；每帧 20ms 预算 |
| 08-dwarfcorp | 可变 dt、`WorldTime` 用 `.Milliseconds`、`WorldManager.Update` 固定顺序 | 强 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`、`DwarfCorp/World/WorldManager.cs:190-343` | 无逻辑 tick；变速=缩放 dt；物理是唯一固定步（1/60，最多 5 步）；世界钟只取毫秒余数（实锤 bug） |
| 09-goblin-camp | 25Hz 主循环、40ms 对齐、月度 6000 刻、分层更新 | 强 | `09-goblin-camp:Include/Goblin/Util/GCamp.hpp:18`、`Include/Goblin/Util/Game.hpp:43`、`Source/Util/Game.cpp:1079-1347` | 每 tick/1Hz/月度分档；水 1/50 抽样；NPC 思考 5Hz；无变速只暂停 |
| 10-project-porcupine | `TimeManager` 5 相位、5 tick/s、10 桶慢更新、6 档倍速 | 强 | `10-project-porcupine:Assets/Scripts/Models/Time/TimeManager.cs:19-37,175-250` | 慢更新桶轮转并累计 dt；暂停只跳过 Unpaused 相位；世界秒=游戏秒×90 |
| 11-porcupine-fork | 同 `TimeManager` + `UtilityGrid` 1 秒 Tick | 中 | `11-porcupine-fork:Assets/Scripts/Models/Time/TimeManager.cs:17,223-250,306-312` | 快/慢更新轮转模式相同；延迟执行 `RunNextFrame` |
| 12-mindustry | 变步长主循环、delta 钳 4 帧、`EntityGroup.fixedUpdate` 未用、流场预算 | 强 | `12-mindustry:core/src/mindustry/core/Logic.java:464-549`、`ClientLauncher.java:84-87`、`ai/Pathfinder.java:26,537-545`、`entities/EntityGroup.java:101-145` | 逻辑挂在渲染帧上；`state.tick` 只是显示计数；有固定步基础设施却未启用；流场预算源码为 8ms |
| 13-widelands | 65536 桶时间轮、50ms 逻辑线程、自动保存时机 TODO | 强 | `13-widelands:src/commands/cmd_queue.h:28-73`、`cmd_queue.cc:73-129`、`ui/basic/panel.cc:200-238,427-432`、`logic/game.cc:883-886` | 唯一推进器是毫秒步进命令队列；逻辑线程只“尝试”20Hz，帧时间可变；自承自动保存依赖 fps |
| 14-space-station-14 | 30Hz 累加器、四阶段 tick、声明式拓扑、大气 15TPS/3ms、HTN 4ms | 强 | `14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91,140,162-243`、`GameObjects/EntityManager.cs:272-297`、`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:24,620-700`、`Content.Shared/CCVar/CCVars.Atmos.cs:123,129` | 每 tick 四段：系统→排队事件→延迟删除→组件回收；预算超时存游标续跑 |
| 16-veloren | 30TPS、`rtsim` 错峰跳帧+累计 dt、`TimeScale`、`SlowJobPool` | 强 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,111-190`、`rtsim/src/lib.rs:298-336`、`common/src/clock.rs:48-53`、`server/src/sys/terrain.rs:329-352` | 离屏 NPC `(seed+tick)%10`、累计 10 tick dt、并行；补员 32、清理 30/100、卸载 16 分频 |
| 17-project-alice | 日步固定阶段表、5 档速度、月更摊日、32 块交错、预模拟 730 天 | 强 | `17-project-alice:src/gamestate/system_state.cpp:4937-5570,5274-5413`、`src/economy/demographics.cpp:2113-2137` | 每天一次 `single_game_tick`；月更按日号 1–31 分摊；并行评估与串行执行分离 |
| 18-cataclysm-dda | 回合=100 移动力、`once_every` 分散分频、每回合/每日/5 分钟离屏 | 强 | `18-cataclysm-dda:src/do_turn.cpp:537-885`、`src/calendar.h:165-290`、`src/active_item_cache.h:53-100` | 玩家输入驱动回合；每个系统自记上次执行时间；活动物品分桶轮转 |
| 19-citybound | 3 tick/模拟秒、`Time` Actor 睡眠者有序表、按实例取模错峰 | 强 | `19-citybound:cb_time/src/units.rs:1-2`、`cb_time/src/actors/mod.rs:17-67`、`cb_simulation/src/transport/microtraffic/mod.rs:151-152,254-255` | 模拟速度=每帧推进 tick 数；`sleepers` 二分插入；车辆每 10 tick 错峰 |
| 20-powder-toy | 两条独立节拍、固定步无 dt、BeforeSim→UpdateParticles→AfterSim | 强 | `20-powder-toy:src/simulation/Simulation.cpp:2292-2409,3727-3926`、`src/simulation/Air.cpp:260-497` | 固定顺序单线程；无可变 dt；场先于粒子；`debug_nextToUpdate` 分片调试 |
| 23-thrive | 固定 1/60 逻辑步、`WorldTimeScale` 放大 delta、属性生成时间槽、AutoEvo 后台 | 强 | `23-thrive:src/general/base_stage/WorldSimulation.cs:36,183-233`、`simulation_parameters/Constants.cs:20`、`src/auto-evo/AutoEvoRun.cs:72-89,449-503,587-702` | “加速”靠提高 WorldTimeScale 而非多跑 tick；一次 ProcessLogic 只跑一次固定逻辑；物理 5 档降级 |
| 24-alien | 固定 timestep、`tick%3/%6/%100`、CUDA Graph 配置键、约 50 内核固定序 | 强 | `24-alien:source/Engine/Impl/SimulationKernelsService.cu:68-81,83-174,198-233`、`source/Data/EngineConstants.h:21,30` | 分频表写死；整步图按 `{mod3, cellFn, layers, rigidity, blocks}` 缓存；GC 在格外 |
| 27-neighborly | 月为唯一粒度、13 个系统固定顺序、概率门代替分频 | 强 | `27-neighborly:src/neighborly/simulation.py:148-225,511-514`、`src/neighborly/ecs.py:1537-1540`、`src/neighborly/datetime.py:16-82` | 先清死对象→跑全部系统→日期+1 月；无暂停/倍速；无延迟事件队列 |
| 28-cultivation-world-sim | 月步进、29 相位管线、LLM 并发在相位内 | 中 | `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135-165` | 显式相位表 + 单步快照 + 锁内串行提交；真实时间 1 秒尝试推进 1 月 |
| 33-zhulu-rebuild | 年度分帧队列（4ms+8 国双停止）、全局 5 阶段/3 秒 | 中 | `33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149` | 年度结算按同 key 合并入队，分帧补完，不丢不重 |
| 35-dfhack | DF 双线程循环、1200 刻/日、403200 刻/年、`timestream` 跳刻补偿 | 强 | `35-dfhack:plugins/timestream.cpp:81,100-135,286-289,731-755`、`library/Core.cpp:1631-1680` | 跳刻必须避开质数触发点并补偿所有倒计时计数器 |
| 05-stella-dei | 约 30Hz 更新循环、`dt*timeScale`、分块线程池 | 中 | `05-stella-dei:src/simulation/planet.zig:1454-1629`、`src/loop.zig:12-60` | 时间尺度分档近似（大 dt 走粗路径）；分块并行写回 |
| 13-widelands / 15-ss14-docs | `NextUpdate += Interval`、`AutoPausedField`、时间偏移序列化 | 中 | `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-505` | 绝对时间戳定时 + 暂停自动平移 + 相对时间序列化 |
| 21-sandspiel | rAF 驱动、无固定步、写戳防重入 | 弱（本专题旁证） | `21-sandspiel:crate/src/lib.rs:104-107,180-231` | 刷新率即模拟速度；仅作“无固定步长反例” |
| 32-worldbox-mcp / 34-worldbox-multiplayer | 主线程调度器、单权威 + 事件镜像 | 弱（外围） | `32-worldbox-mcp` REPORT §2、`34-worldbox-multiplayer` REPORT §2 | 外部控制面要把写入收敛到主线程/单权威的确定点 |

## 共识与最佳实践

1. **固定步长逻辑刻与渲染帧解耦（T01/T02/T03）**。机制：规则只在恒定 `dt` 的逻辑刻中推进，渲染帧只读插值/快照。代表：`06-rim-rs` 用 Bevy `Time::<Fixed>::from_hz(60)`（`06-rim-rs:crates/rimworld_app/src/main.rs:116`），`20-powder-toy` 固定步无 dt（`20-powder-toy:src/simulation/Simulation.cpp:2292-2409`），`14-space-station-14` 固定累加器（`14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:140,213`）。为什么：行为速率、回放、校验和都依赖“相同输入→相同状态序列”。代价：需要插值与输入缓冲，视觉延迟半个到一个 tick。适用：所有需要确定性、存档、回放或联机预留的规则层；表现层可任意可变 dt。

2. **双时钟（T05）：世界钟与墙钟分离，倍速只影响世界钟**。机制：`01-ashfolk` 的 `advance(realSeconds, commands, commandTimes)` 把一帧切成命令时刻前后的区间，墙钟秒驱动笔刷/降水/水位重算/延迟任务，游戏钟秒经倍速累积成 tickBacklog 再 `step()`（`01-ashfolk:src/simulation/simulation.ts:578-659`）；`23-thrive` 固定逻辑步 + 可表现帧。为什么：暂停时仍可塑形、16× 时一笔不会刷成 16 份、改倍速能落在正确时刻。代价：两套时间语义、两条任务通道，需明确每件事归哪一钟。适用：带实时笔刷/上帝工具的沙盒；纯殖民/回合类可只用世界钟。

3. **倍速 = 整数倍多跑逻辑刻，不改 dt，并设批上限与“欠账可见”（T06）**。机制：`06-rim-rs` 在一个固定步内按 `ticks_per_step` 连跑 1/3/6/15 次 `tick()`（`06-rim-rs:crates/rimworld_app/src/main.rs:147-152,235-241`）；`01-ashfolk` 每批最多 40 刻且把余量钳到 1 tick 防卡顿堆积（`01-ashfolk:src/simulation/simulation.ts:46,652`）；`04-songs-of-foss` 以 `4^speed` 尝试但单帧超 1/120 秒即中止（`04-songs-of-foss:sote/game/scenes/game.lua:479-485`）。为什么：dt 一旦随倍速放大，寻路阈值、概率门、离散事件都会失真；上限保证不雪崩。代价：高倍速实际达不到标称倍率时需如实显示。适用：除“纯连续/无离散事件”的玩具模拟外一律采用；反对路线见冲突 05-4。

4. **所有外部输入走命令队列并经校验后由模拟执行（T10/T33）**。机制：`01-ashfolk` 带时间戳命令批 + zod 判别联合；`06-rim-rs` `Sim::apply(Command)` 先校验 pawn/可达再强制工作（`06-rim-rs:crates/rimworld_sim/src/sim.rs:654-682`）；`13-widelands` 玩家命令与 `GameLogicCommand` 同队并按 `(category, serial)` 定序（`13-widelands:src/commands/cmd_queue.h:53-73`）。为什么：可回放、可回滚、联机只需同步命令、UI 永不直接改状态。代价：命令 schema 与校验层要维护。适用：全部；输入侧的“暂停/改倍速”也应作为带时间戳命令。

5. **系统阶段顺序固定、显式且启动期可校验（T12）**。机制：`06-rim-rs` `Sim::tick` 把 pawn→地图系统的顺序写死（`06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882`）；`02-gaia-maker` `Planet::advance` 固定 12 阶段（`02-gaia-maker:src/planet/mod.rs:135-151`）；`14-space-station-14` 用 `UpdatesAfter/Before` 拓扑排序（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244,283`）；`23-thrive` 用属性源码生成时间槽。为什么：跨系统读写依赖必须可审查；隐式“碰巧的顺序”是长期维护风险。代价：声明式拓扑对少量阶段是过度设计；本项目采用“单一有序阶段表 + DEBUG 依赖断言”即可。适用：≤30 个手写阶段；只有 Mod 可插入系统时才需要声明式相对顺序。

6. **分频 + 哈希错峰：周期和相位是 `(id, tick)` 的纯函数（T07/T08/T100）**。机制：`06-rim-rs` 用稳定 `id_number` 经 `hash_offset` 把 60/150/200/250/600 tick 任务摊到不同刻（`06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`、`sim.rs:1356-1460`）；`16-veloren` 离屏 NPC 按 `(seed+tick)%10`、区块卸载按 `k.x%4+(k.y%4)*4==tick%16`（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,129`、`server/src/sys/terrain.rs:329-352`）；`19-citybound` 车道按 `ticks%10==instance_id%10`（`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254-255`）；`24-alien` `tick%3/%6/%100`（`24-alien:source/Data/EngineConstants.h:21,30`）。为什么：避免同刻尖峰、保证存读档相位一致、与线程/批大小无关。代价：错峰会让“本 tick 读到的邻值”略有陈旧（`19-citybound` 自承）。适用：一切周期 >1 的慢系统；相位必须用稳定 ID 的哈希而非运行时随机。

7. **只遍历活跃集/脏区，禁止每 tick 全图全表扫描（T77）**。机制：`01-ashfolk` 火/热只用 `CellSet` 紧凑索引、地表每 tick 只算 32 行（`01-ashfolk:src/world/cell-set.ts:1-87`、`src/simulation/nature/surface.ts:8-24`）；`14-space-station-14` 大气只处理 `ActiveTiles`；`12-mindustry` 空闲建筑 `sleep()`（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:655-672`）。为什么：成本与“变化量”而非“地图面积”绑定，是 1024²/2048² 世界可跑的前提。代价：必须维护活跃集正确性（加入/移除/读档重建）。适用：全部网格与实体系统。

8. **重系统用毫秒预算 + 跨帧状态机 + 游标续跑（T13）**。机制：`14-space-station-14` 大气 15TPS、`atmos.max_process_time=3ms`、每 30 瓦片查一次耗时、超时保存进度下帧续跑（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:24,620-700`、`Content.Shared/CCVar/CCVars.Atmos.cs:123,129`）；HTN 用 4ms `JobQueue`（`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26`、`RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs:55-63`）；`33-zhulu-rebuild` 每帧 4ms 或 8 国双停止（`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:73,99-100`）；`12-mindustry` 流场后台预算。为什么：单系统耗时随地图线性时，只有分片才能守住单步预算。代价：状态可序列化、顺序与游标语义、跨帧结果延迟。适用：大气/扩散/流场/AI 规划/年度结算等重系统；简单分频不够时升级。

9. **延迟工作用时间轮/分桶队列，绝对到期刻、同刻确定排序、可合并/取消（T09/T11）**。机制：`13-widelands` 65536 桶 `vector<priority_queue>`，`duetime % 65536`，同刻按 `(category, serial)`，每毫秒推进并写同步流（`13-widelands:src/commands/cmd_queue.h:28-73`、`cmd_queue.cc:73-129`）；`07-keeperrl` `map<ExtendedTime, Queue>` 玩家优先（`07-keeperrl:time_queue.h:49-74`）；`19-citybound` 睡眠者有序表二分插入（`19-citybound:cb_time/src/actors/mod.rs:58-67`）。为什么：把“所有延迟行为/自动存档/经济平衡/协程唤醒”收敛为可序列化数据，回放/存档/联机共用。代价：桶宽/回绕进存档；同刻排序必须稳定。适用：所有延迟与周期事件；`sleep` 协程只可在视图层。

10. **周期定时用绝对时间戳 `NextUpdate += Interval`，暂停自动平移，时间按相对量序列化**。机制：`15-ss14-docs` 明确反对 `Accumulator += frameTime`，要求 `TimeSpan NextUpdate` + `[AutoPausedField]` + `TimeOffsetSerializer`，且初始化 `NextUpdate = CurTime + Interval`（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-505`）；`14-space-station-14` 引擎为此生成 `EntityUnpausedEvent` 处理器。为什么：不丢余量、长期不漂移、暂停/读档一致。代价：绝对时间字段需要暂停偏移机制。适用：实体级周期行为（呼吸、需求、生产）。注意：`13-widelands` 自动保存依赖帧率的 TODO（`13-widelands:src/logic/game.cc:883-886`）是反面教材——自动保存必须排成固定世界刻的命令。

11. **离屏与宏观层：持久表 + 事件规则 + 显式提升/降级 + 稳定 ID（T58/T60/T61）**。机制：`16-veloren` 全图 NPC/站点/流言存 `rtsim::Data`，区块加载时提升为 ECS 实体、卸载时回表，`ActorId` 跨模式不变（`16-veloren:server/src/rtsim/tick.rs:521-537,653-670`、`server/src/lib.rs:979-1042`）；`03-worlds` 每格一个 `CellGroup` 聚合并自适应更新周期；`18-cataclysm-dda` 尸潮代理进入现实气泡才物化。为什么：全量常驻完整对象内存/过滤成本不可控，且 ECS 没有统一序列化路径。代价：跨层转移需流入/流出/补算三闸门与身份保持。适用：大地图、多聚落、月/年级宏观演化。宏观更新频率可选“每 tick 固定相位 + 错峰”“月/年批量”“无事件跳期”，裁决见冲突 05-1/05-3。

12. **日历与季节用整数 tick 派生，不用浮点时间累加**。机制：`06-rim-rs` `TICKS_PER_HOUR=2500`、`TICKS_PER_DAY=60000`（`06-rim-rs:crates/rimworld_sim/src/sim.rs:82-84`）；`09-goblin-camp` `MONTH_LENGTH=25×60×4=6000`、12 季/年（`09-goblin-camp:Include/Goblin/Util/Game.hpp:43-61`）；`04-songs-of-foss` 120 刻/时、86,400 刻/月（`04-songs-of-foss:sote/game/entities/world.lua:772-773`）；`35-dfhack` 1200 刻/日、403200 刻/年；`19-citybound` 1 模拟秒=3 tick。为什么：整数派生可存档、可比较、可回放；浮点秒累加会漂移。代价：日/年/月不整除时事件相位要独立定义。适用：全部；`05-stella-dei` 用 `dt*timeScale` 且混比秒/纳秒是反例。

13. **确定性 = 固定顺序 + 显式 RNG 子流 + 周期状态哈希 + 命令日志；并行只做只读/私有缓冲/串行提交（T36/T45/T46）**。机制：`17-project-alice` 单线程阶段表 + 每日 checksum（`17-project-alice:src/gamestate/system_state.cpp:4937-5570,5592`）；`13-widelands` 随机写同步流、MD5 比对失步写 `.wse`；`14-space-station-14` 每 tick 四阶段固定（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272-297`）；`23-thrive` 并行时间槽用 `SimpleBarrier(2)` + 更新期禁增删。为什么：可回放/可回归/可联机预留；并行只在基线稳定后做。代价：性能上限受单线程；需设计块内并行。适用：核心规则层；表现/寻路/流场/AI 规划可后台。

## 分歧、冲突与裁决建议

### 冲突 05-1（预扫描 G02）：固定步长全量 tick vs 事件驱动/月步进/日期跳跃

- **正方（固定 tick）**：`06-rim-rs` 60Hz 固定步 + 写死顺序；`14-space-station-14` 固定累加器；`01-ashfolk` 10Hz；`13-widelands` 毫秒级时间轮。论据：在场实体、物理/CA、回放与多人同步要求逐刻一致。
- **反方（事件驱动/跳期/月步进）**：`03-worlds` 只存 `CurrentDate`，未来工作全排 `BinaryTree<long, WorldEvent>`，无事件直接跳到下一事件日，单格更新跨度 5 年～~16 万年（`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`、`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-18,2265-2391`）；`27-neighborly` 月步进、无坐标无日程；`28-cultivation-world-sim` 月度 29 相位。论据：玩家不可见的宏观层若也逐刻全量推进，成本与信息量完全不匹配；`03-worlds` 据称可到 1000 年/秒（Q1，未实测 `[推断]`）。
- **适用边界与裁决**：**不是二选一，而是三层时间轴**。微层（在场/活跃格/个体）固定 10Hz 逐刻；中层（家庭/聚落/生态/政权）挂在 tick 边界按周期分频（40 刻=0.1 年）；宏层（远区聚合/历史/经济）允许“每 40/400 刻批量”或“无事件跳期”，但跳期只允许作用于玩家不可见的聚合层，且必须满足两条硬条件：① 跳过期间所有“有副作用的时间点”不得遗漏；② 所有倒计时/计数器按跳过量补偿。`35-dfhack` 的 `timestream` 给出范本：维护 `TICK_TRIGGERS` 质数/取模保护表、`birthday_triggers`，用 `deficit` 误差补偿，并调用 `adjust_units/activities/buildings/items` 按 `timeskip` 批量调整（`35-dfhack:plugins/timestream.cpp:100-135,731-755`）。`03-worlds` 的 `CalculateNextUpdateDate` 把 `updateSpan` 夹在 `[QuarterGenSpan, MaxUpdateSpan]`（1825 天～58.4M 天），是“自适应周期”的可复用公式，但其 1000 年/秒未实测（Q1 仍为推断）。`16-veloren` 的离屏总量/`wanted_population` 未实测（Q9），其错峰结构已验证：`SIMULATED_TICK_SKIP=10`、`ARCHITECT_TICK_SKIP=32`（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97`、`rtsim/src/rule/architect.rs:27`）。**对《新世界盒》：微层绝不跳期；宏层跳期作为 Phase 2 可选，且先有“跳过 vs 逐刻”等价性测试。**

### 冲突 05-2（新发现，联动 GAP-08）：LOD 由镜头决定还是由模拟状态决定

- **正方（镜头/关注度）**：`06-rim-rs` 由相机缩放决定 pawn `update_rate`（视野内 1–5 tick、视野外 15 tick，`06-rim-rs:crates/rimworld_sim/src/camera.rs:16,30-42,72-89`），渲染焦点即算力分配依据；`16-veloren` 按距离 1/2/3/6/8/16/32 tick 降频同步（`16-veloren:server/src/sys/entity_sync.rs:276-296`，同步层而非规则层）。
- **反方（模拟状态）**：蓝图铁律“镜头不改变模拟”、`00-baseline-review.md` GAP-08 明确指出镜头 LOD 与该铁律冲突；前作证据“单帧仅约 10% 单位执行 AI、按模拟状态分频，不按镜头”（`13-性能工程与基准.md:189`）。`16-veloren` 的规则层 LOD 依据是 `Loaded/Simulated` 状态，而不是镜头；`03-worlds` 依据人口偏差与 prominence；`19-citybound` 按 `instance_id` 相位。
- **适用边界与裁决**：**规则 LOD 只能由持久模拟状态决定**：`Loaded`（有玩家在场/附近 → 逐刻）、`Settled/Core`（聚落核心/高重要度 → 高频）、`Periphery`（边缘 → 中频）、`Aggregated`（远区聚合 → 月/年级）。“玩家靠近”若改变规则精度，必须是显式的“提升/降级”事件并写进存档与回放（提升时补算、降级时聚合），不能靠相机每帧临时决定。渲染/网络同步可以用镜头，但不得反向改规则频率。`06-rim-rs` 的相机驱动仅作“殖民地小队规模、玩家始终在场”的特定场景参考。

### 冲突 05-3（预扫描 G10）：个体代理 vs 格级聚合 vs 混合离屏

- **正方（个体）**：`01-ashfolk` 10 部落 × 个体 Job；`08-dwarfcorp` 矮人需求/心情；`06-rim-rs` pawn；`13-widelands` 工人。论据：可追溯个体、可点开查一生（本作核心卖点）。
- **反方（聚合）**：`03-worlds` `CellGroup` 每格人口群 + 闭式增长，无个体对象；`02-gaia-maker` 每格动物存量 n∈0..1；`04-songs-of-foss` 省份承载力；`27-neighborly` 月步进聚落；`17-project-alice` POP 量化字段。论据：百万级个体成本不可控，宏观叙事 80% 密度可由聚合给出。
- **中间派**：`16-veloren` rtsim 表 + ECS 提升/降级；`18-cataclysm-dda` 尸潮代理；`06-rim-rs` 视野 LOD；`27-neighborly` 启示的“离屏月步进 + 近场高保真”双层 LOD。
- **适用边界与裁决**：按“是否在玩家可交互/可观察的模拟分区内”划界：在场/近场 = 个体（Job 状态机 + 需求 + 关系）；远区 = 聚合代理（每聚落/区域若干统计量：人口、粮食、财富、兵力、倾向、名字表种子）；过渡用稳定 ID 做提升/降级，降级时把个体摘要回写聚合，提升时按聚合参数生成个体并补算“缺失的个体差异”。聚合层不保存几十万个体对象，而是“区域摘要 + 少量突出个体（英雄/君主/事件角色）”。`02-gaia-maker` 被否方案“逐格 ECS 实体 + 个体 AI”与 `03-worlds` 无个体对象分别代表两端，本作取中间，且需在蓝图 08 文明章明确“哪些角色必须有可追溯一生”（仅突出个体）。

### 冲突 05-4（新发现）：倍速实现——多跑 tick vs 放大 dt vs 跳时间

- **正方 A（多跑 tick）**：`06-rim-rs`、`01-ashfolk`、`14-space-station-14`（`TICKS_PER_SECOND` 固定、每步多跑）。论据：离散事件/概率门/寻路阈值保持逐刻语义；回放只需命令日志。
- **正方 B（放大 dt/TimeScale）**：`23-thrive` `accumulatedLogicTime += delta * WorldTimeScale`、一次固定逻辑后清零，实际是“每帧最多一步、步长变大”（`23-thrive:src/general/base_stage/WorldSimulation.cs:194-217,319`）；`16-veloren` `DeltaTime=(dt*time_scale).min(MAX_DELTA_TIME)`；`12-mindustry` 用帧 delta；`05-stella-dei` `dt*timeScale` 并做分档近似。论据：实现最简单、连续物理自然、无需追帧。
- **正方 C（跳时间）**：`03-worlds` 日期跳跃、`35-dfhack` `timestream`。论据：宏层时间跨度大，逐刻无意义。
- **适用边界与裁决**：规则层 **A 唯一**；B 只允许用于纯表现（动画/粒子/相机/背景），或“整个模拟都是连续量且无离散事件”的独立玩具项目（`23-thrive`/`16-veloren` 的既有实现记录为“可理解但有代价”，其明确代价见 §2.2/§2.1：`23-thrive` 报告承认高速时 `missedUpdates`、`16-veloren` 的 `tick%N` 分频不受 TimeScale 影响，见 `16-veloren:common/state/src/state.rs:876-877` 与报告 §2.1）；C 仅宏层并按 05-1 的补偿规则。另：`12-mindustry` 把 `delta` 钳到 `maxDeltaClient=4f`（`12-mindustry:core/src/mindustry/Vars.java:181`），低于 `maxDeltaClient` 的 `EntityGroup.fixedUpdate` 却全仓未调用（`12-mindustry:core/src/mindustry/entities/EntityGroup.java:101-145`）——说明“用可变 delta + 事后补固定步工具”不如第一天就固定步。

### 冲突 05-5（新发现）：tick 频率选型（60 / 30 / 25 / 10 / 3 / 月）

- **主张**：`06-rim-rs` 60Hz、`23-thrive` 1/60；`14-space-station-14`/`16-veloren` 30Hz；`09-goblin-camp` 25Hz；`01-ashfolk` 10Hz（tick=0.1s）；`19-citybound` 3 tick/模拟秒；`27-neighborly` 月；`33-zhulu-rebuild` 年。
- **适用边界与裁决**：频率由“最小规则的离散时间尺度”决定：60Hz 给殖民地个体（移动/近战/需求）且地图小；30Hz 给多人 ECS；10Hz 给“网格 + 元素 + 大量具名单位”的上帝模拟（本作锁定：`00-总纲要.md:44` 10 tick/秒、`13-性能工程与基准.md:18,23-25` 单步 4ms 预算）。60fps 渲染与 10Hz 规则之间用插值/外推。若物理需要更细，用引擎内子步（如 `14-space-station-14` 目标 60/30=2 子步），而不是提高规则 tick。月/年只作宏观层，不作主循环。

### 冲突 05-6（新发现）：定时原语——累加器 vs 绝对时间戳 vs 时间轮 vs 取模/哈希

- **正方**：累加器（`01` `#tickBacklog`、`14` `GameLoop` accumulator）实现简单，适合“全局节奏”；绝对时间戳 `NextUpdate += Interval`（`15-ss14-docs`）适合实体周期且可暂停平移；时间轮（`13-widelands`、`07-keeperrl`）适合延迟工作/命令；取模/哈希（`06-rim-rs`、`16-veloren`、`24-alien`）适合系统级分频。
- **反例**：`13-widelands` 全局 `priority_queue` 曾在大对局成瓶颈（`cmd_queue.h:30-46`），后改 65536 桶；`01-ashfolk` 帧字段三处手工同步（`01-ashfolk:docs/plan.md:67-68`）说明“单一数据源”比原语本身更重要。
- **裁决**：四者并存但职责固定：① 主循环累加器只负责“现实帧→本次可跑几个逻辑刻”，带 `MaxQueuedTicks`/批上限；② 全局延迟事件/命令/自动存档进时间轮（绝对到期 tick）；③ 实体周期行为用时间戳（或由时间轮统一驱动“到期唤醒”）；④ 系统级周期用分频注册表的 `(id, tick)` 哈希相位。禁止同一件事同时由两套机制计时。

### 冲突 05-7（新发现）：系统顺序治理——写死顺序 vs 声明式拓扑 vs 代码生成

- **正方（写死顺序）**：`06-rim-rs` `Sim::tick` 顺序写死、`02-gaia-maker` 12 阶段固定、`17-project-alice` 硬编码阶段表、`01-ashfolk` 固定顺序。论据：可读、确定、易回放；阶段间依赖写在注释里（`02-gaia-maker` REPORT §2.3 给出因果解释）。
- **正方（声明式）**：`14-space-station-14` `UpdatesAfter/Before` 拓扑排序，冲突启动期抛错（`EntitySystemManager.cs:244,283`），内容侧仅 30 处声明；`23-thrive` 属性源码生成时间槽（`23-thrive` REPORT §2.2）；`27-neighborly` 系统按注册顺序稳定排序（`ecs.py:844-887`）。
- **裁决**：本作阶段数 <30，采用“**单一有序阶段表 + 启动期依赖断言**”：每阶段声明 `reads/writes`（宏或 const 表），DEBUG 构建检查读写冲突与显式 before/after 违例并 panic/报错，发布构建零成本。不引入运行时拓扑调度器；仅当 Mod 需要插入系统时，在阶段内接受 `before/after` 声明并做一次启动期拓扑排序缓存。系统顺序的“为什么”写进阶段表旁注释（如环境→感知→规划→裁决→提交），并在 `data_hash` 中记录阶段版本。

### 冲突 05-8（新发现，联动 G16）：确定性单线程 vs 多线程/后台并行

- **正方（单线程确定性）**：`20-powder-toy` 单线程固定顺序 + RNG 入快照；`17-project-alice` 单线程固定阶段表 + 块内并行；`06-rim-rs`/`03-worlds` 模拟单线程；`14-space-station-14` 的并行在其引擎/寻路/HTN，不是把世界切成多线程写。
- **反方（并行提速）**：`02-gaia-maker` rayon 双缓冲扩散；`16-veloren` `par_iter_mut` + Rayon；`24-alien` 全 GPU；`23-thrive` 2 线程时间槽；`05-stella-dei` 分块线程池（但写共享数组有竞争，反例）。
- **裁决**：核心规则 **单线程固定阶段** 为基线（与蓝图 02 §4 线程模型一致：模拟线程独占 `World`，阶段 3/4 可 rayon 只读/私有缓冲，裁决/提交串行）。后台只做“只读计算→私有缓冲→主线程/提交阶段应用”：寻路/流场（`12-mindustry` Pathfinder 发布 `completeWeights`，但主线程读/写同 Map 是反例）、AI 规划（`14-space-station-14` 4ms JobQueue）、慢作业池（`16-veloren` `SlowJobPool` 独立池防工作窃取）。验收：`--threads 1` 与 `--threads 8` 跑同种子 2000 刻哈希一致（蓝图 02 §5 已有此门禁）。

### 冲突 05-9（新发现）：开局预热/世界上限冻结 vs 在线持续演化

- **正方（预热/冻结）**：`02-gaia-maker` 新星球预热 150 周期（`02-gaia-maker:src/planet/new.rs:81-117`）；`17-project-alice` `presimulate` 730 天找均衡（REPORT §5.1）；`16-veloren` 世界生成期 2000 步×3 月=500 年算站点经济，在线路径不 tick；`25-fantasy-map-generator` 一日冻结经济。
- **反方（在线演化）**：`27-neighborly`/`04-songs-of-foss`/`03-worlds` 在线持续月/年更新；`16-veloren` 自身被列为“经济不随玩家交易变化”的局限。
- **裁决**：开局可用 `Prewarm/Presimulate`（同一确定性 RNG、无渲染/墙钟依赖）；运行期宏观层必须“在线可 tick”，否则玩家行为无法影响世界。采用“双账本”：局内玩法事实与后台代际/演化效果分开记账、下一轮合并（`23-thrive` `gameplayPopulations`+`ExternalEffects` 思路）。预热次数与版本写入存档，读档不重算。

### 冲突 05-10（新发现，方法论）：单一时间单位（“移动力/回合”）vs 多尺度时钟

- **主张**：`18-cataclysm-dda` 以移动力（1 回合=100 点）作为唯一时间货币，所有系统（活动、体温、怪物、腐烂）统一结算（`18-cataclysm-dda:src/do_turn.cpp:537-885`、`src/calendar.h:165-290`）；`07-keeperrl` 用 `LocalTime/GlobalTime` 双标签 + `ExtendedTime` 半回合；`04-songs-of-foss`/`06-rim-rs` 用 tick 单一货币 + 分频。
- **裁决**：本作采用“**tick 为唯一世界钟货币 + 分频表表达多尺度**”，不引入第二套移动力时间；需要“行动耗时”时用整数 tick 或“到期 tick”（如建造 30 tick）。`18` 的行动点适合回合制 roguelike，不适用于 10Hz 实时世界；但其“所有系统同一时间货币、每系统自记频率”的思想可借鉴到分频表。

## 算法与数据结构速查

### P1 固定步双时钟主推进（融合 `01-ashfolk` 与 `06-rim-rs`）

```rust
pub const TICK_HZ: u32 = 10;
pub const TICK_MS: u32 = 1000 / TICK_HZ;       // 100 ms
pub const MAX_WALL_MS_PER_ADVANCE: u32 = 250;  // 01: 0.25 s 上限
pub const MAX_TICKS_PER_ADVANCE: u32 = 40;     // 01: 40 刻上限
pub const BACKLOG_CLAMP: u32 = 1;              // 余量最多留 1 刻

pub struct TimeConfig {
    pub tick_hz: u32,           // 10
    pub day_ticks: u32,         // 240（仅光照/HUD 日）
    pub year_ticks: u32,        // 400（季节/生日/收成）
    pub speeds: &'static [u32], // &[1, 2, 4, 8, 16]
}

pub fn advance(sim: &mut Sim, wall_ms: u32, cmds: &[TimedCmd]) -> AdvanceReport {
    let mut wall_left = wall_ms.min(MAX_WALL_MS_PER_ADVANCE);
    let mut game_left = wall_left;              // 暂停时为 0
    let mut ran = 0u32;
    // 按命令时间戳切区间：先推进到命令时刻，再执行命令（放神力/暂停/变速）
    for seg in split_by_command_times(cmds, sim.wall_clock_ms, wall_left) {
        for c in seg.cmds { sim.apply_command(c); }   // 校验失败仅入日志
        if sim.paused { game_left = 0; }
        let w = seg.ms.min(wall_left);
        let g = if sim.paused { 0 } else { seg.ms.min(game_left) };
        sim.wall_tasks.run(w);                       // 墙钟：笔刷/水位/延时任务
        sim.tick_backlog_ns += g as u64 * TICK_MS as u64 * 1_000_000 * sim.speed as u64;
        while sim.tick_backlog_ns >= TICK_MS as u64 * 1_000_000
              && ran < MAX_TICKS_PER_ADVANCE
              && sim.wall_spent_ms() < MAX_WALL_MS_PER_ADVANCE {
            sim.step(); ran += 1;
            sim.tick_backlog_ns -= TICK_MS as u64 * 1_000_000;
        }
        wall_left -= w; game_left -= g;
    }
    sim.tick_backlog_ns = sim.tick_backlog_ns.min(
        TICK_MS as u64 * 1_000_000 * BACKLOG_CLAMP as u64); // 防雪崩：丢弃多余欠账
    AdvanceReport { ticks: ran, achieved_speed: ran as f32 / (wall_ms as f32 / 1000.0) }
}
```

要点：`speed` 只乘进 `tick_backlog`；`dt` 永远等于 `TICK_MS`。`achieved_speed` 显示“实测倍率”（蓝图 13 要求如实显示）。

### P2 哈希错峰判定（`06-rim-rs` 范式）

```rust
// hash.rs:8-39：hash_combine_int 生成稳定相位；同一 id 每 period 刻触发一次
pub fn hash_offset(id: u32, period: u32) -> u32 {
    let h = hash_combine_int(0x9E37_79B9u32 as i32, id as i32) as u32;
    h % period
}
pub fn is_periodic(tick: u64, id: u32, period: u32) -> bool {
    (tick as u32).wrapping_add(hash_offset(id, period)) % period == 0
}
// 推荐：相位 = hash(world_seed, system_id, stable_id) % period，写入注册表并参与 data_hash
// 反例：低 ID 连续分配（家庭/聚落成批发放）若直接用 id % period 会成批同刻触发
```

### P3 时间轮命令队列（`13-widelands` / `07-keeperrl`）

```rust
const WHEEL_BUCKETS: usize = 4096;            // 2^12；400 tick/年 → 10.24 年跨度
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CmdKey { due_tick: u64, category: u8, serial: u64 } // 同刻：非逻辑<逻辑<玩家命令
use std::cmp::Reverse;
type MinHeap<T> = BinaryHeap<Reverse<T>>;     // 最小堆：due 最小者先出
struct TimeWheel {
    buckets: Vec<MinHeap<CmdKey>>,            // 或 Vec<SmallVec<[CmdKey;4]>> + 插入排序
    now: u64,
    next_serial: u64,
    overflow: MinHeap<CmdKey>,                // due-now >= WHEEL_BUCKETS 时暂存，now 推进到 due-N 再落桶
}
impl TimeWheel {
    fn schedule(&mut self, due_tick: u64, category: u8, serial: Option<u64>) -> CmdId {
        let key = CmdKey { due_tick, category, serial: serial.unwrap_or(self.next_serial) };
        self.next_serial += 1;
        if due_tick < self.now + WHEEL_BUCKETS as u64 {
            self.buckets[(due_tick % WHEEL_BUCKETS as u64) as usize].push(Reverse(key));
        } else { self.overflow.push(Reverse(key)); }
        CmdId { due_tick, serial: key.serial }       // 世代/代号用于取消或合并
    }
    fn run_until(&mut self, target: u64, f: &mut impl FnMut(CmdKey)) {
        while self.now < target {
            self.now += 1;
            while self.overflow.peek().is_some_and(|Reverse(k)| k.due_tick <= self.now + WHEEL_BUCKETS as u64) {
                let Reverse(k) = self.overflow.pop().unwrap();
                self.buckets[(k.due_tick % WHEEL_BUCKETS as u64) as usize].push(Reverse(k));
            }
            let b = &mut self.buckets[(self.now % WHEEL_BUCKETS as u64) as usize];
            while let Some(&Reverse(k)) = b.peek() {
                if k.due_tick > self.now { break; }      // 桶内按 due 排序，防止同槽未来项
                b.pop(); f(k);
            }
        }
    }
}
```

复杂度：入队/出队平均 O(log n_bucket)（每桶通常很小）；回绕/桶宽必须进存档与 `data_hash`。Widelands 以 1ms 步进并写同步流（`13-widelands:src/commands/cmd_queue.cc:97-129`）；本作以 tick 步进。取消/合并用 `CmdId` 代号：经济再平衡的 `request_timerid_ != timerid → return`（`13-widelands:src/economy/economy.cc:1370-1375`）是“同键合并”的正例。

### P4 跨帧预算状态机（`14-space-station-14` 大气 / 爆炸）

```text
状态机: Revalidate → TileEqualize → ActiveTiles → ExcitedGroups → HighPressureDelta
        → DeltaPressure → Hotspots → Superconductivity → PipeNet → AtmosDevices → Revalidate
每 tick:
  timer += frame_dt
  if timer < 1/15: return                     // atmos.tickrate = 15
  timer -= 1/15
  start = now_ns; processed = 0
  while state != DONE and now_ns - start < budget_ns (3ms):
      step(state) 保存游标 (index, substate)   // 每 30 项查一次耗时
      if cursor == end: advance(state)
  if elapsed >= budget: mark ProcessingPaused = true; 下 tick 从游标续跑
  // 全局轮转 _simulationPaused / _currentRunAtmosphereIndex 让多张网格公平分享预算
```

参数表（核验值）：`atmos.tickrate=15`、`atmos.max_process_time=3ms`、`LagCheckIterations=30`（`AtmosphereSystem.Processing.cs:24`、`CCVars.Atmos.cs:123,129`）；HTN `JobQueue(0.004)` + 单计划 20ms 挂起；爆炸 `tiles_per_tick=100`、`max_tick_time=7ms`、`single_tick_area_limit=400`。注意“预算只保护模拟线程”：`32-worldbox-mcp` 的主线程阻塞 I/O 仍会冻结游戏（其 `MainThreadDispatcher` 的 deadline 只在动作开始前检查）；I/O 必须离帧。

### P5 离屏错峰 + 累计 dt + 离散概率（`16-veloren`）

```rust
const SIMULATED_TICK_SKIP: u64 = 10;
// 保存最近 10 个 tick 的 dt，求和得到 simulated_dt
last_ticks.push_back(dt); if last_ticks.len() > 10 { last_ticks.pop_front(); }
let simulated_dt: f32 = last_ticks.iter().sum();
for (id, actor) in actors.iter_mut() {
    let due = matches!(actor.mode, Loaded)
        || (actor.seed as u64 + tick).is_multiple_of(SIMULATED_TICK_SKIP);
    if !due || actor.dead || actor.is_vehicle { continue; }
    actor.ai(simulated_dt);                 // AI 必须对 dt 无关或按 dt 缩放
}
// 概率门：把“每秒概率”换算为“每步概率”，避免跳帧改变速率
fn discrete_chance(dt: f64, chance_per_second: f64) -> f64 {
    if dt <= 1.0 { 1.0 - (1.0 - chance_per_second).powf(dt) }
    else { 1.0 - (-chance_per_second * dt).exp() }
}
```

`16-veloren` 以 `VecDeque` 保存最近 10 个 `dt`、`par_iter_mut` 并行、`discrete_chance` 处理概率（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:109-190`、`rtsim/src/ai/mod.rs:89-96`）。适用：离屏 NPC/站点/流言；若行为含离散事件（如“第 N 次触发任务”），必须保留 `tick` 判断，不能只看 `simulated_dt`。

### P6 月度交错摊日 / 经度错峰槽（`17-project-alice`、`04-songs-of-foss`）

```text
Alice（17）: 月更按 (day + offset) % days_in_month 分摊到每天
  for sub in 0..7:  // 意识形态/议题/类型变化/同化/国内迁徙/殖民迁徙/国际移民
      for pop in pops:
          if (day + sub_offset) % days_in_month == sub_offset % days_in_month { update_sub(pop) }
  // 规则依据 rules.md:341：按连续 id 块分组、不取低 N 位；executions_per_block = 16 / vector_size

SotE（04）: 每个省有一个“月内 tick 槽”：
  slot(province) = ceil(lon_norm * ticks_per_month)   // lon_norm=(lon+π)/(2π), ticks_per_month=86,400
  // 每 tick 仅处理 settled_provinces_by_identifier[current_tick_in_month]
  // 语义仍是“每月一次”，却把全月工作量均摊到 86,400 个 tick
```

`17-project-alice:src/gamestate/system_state.cpp:5274-5413`、`src/economy/demographics.cpp:2113-2137`；`04-songs-of-foss:sote/game/entities/world.lua:137-148,399-579`。对《新世界盒》：年 400 tick、月 40 tick，月结可用 `slot = hash(region_id) % 40` 平摊到 40 个 tick，避免月初尖峰；同一结算内部仍需“读旧→应用→提交”分相。

### P7 自适应更新跨度与日期跳跃（`03-worlds`）

```text
// CellGroup.cs:2265-2391 简化转写：跨度以天计，夹在 [QuarterGenSpan, MaxUpdateSpan]
QuarterGenSpan   = 5 * 365 = 1825
GenerationSpan   = QuarterGenSpan * 4 = 7300
MaxUpdateSpan    = GenerationSpan * 8000 = 58,400,000 天（约 16 万年）
randomFactor     = 1 - pow(rand01, 4)                       // 偏向 1
migrationFactor  = pow(1 - overallMigrationPressure, 4)
circumstances    = min(migrationFactor, minSkillAdaptation, minKnowledgeProgress)
populationFactor = min(OptimalPopulation / (0.0001 + abs(OptimalPopulation - Population)), 8000)
prominenceFactor = min(1 - totalProminenceValue, min_prominence.value).max(1e-5)
mixFactor        = 100 * GenerationSpan * randomFactor * circumstances * populationFactor * prominenceFactor
updateSpan       = clamp(QuarterGenSpan + ceil(mixFactor), QuarterGenSpan, MaxUpdateSpan)

// 每帧（03-worlds GuiManagerScript.cs:685-747）
if accDelta > 1.0: accDelta = 0; simulationDateSpan = 0      // 防卡顿补偿
maxSpanThisFrame = ceil(selectedSpeed * MaxDeltaTimeIterations)  // 0.02s
while lastUpdateDate + maxSpanThisFrame > world.CurrentDate:
    lastUpdateDate += maxSpanThisFrame
    world.Update()                                         // 内含“无事跳到最近事件日”
    if realElapsed > 0.02s: break
```

注意：这是“可选的宏层优化”，不是主循环模板；`03-worlds` 的 1000 年/秒未实测（Q1）。补偿性跳刻的范本见 `35-dfhack:plugins/timestream.cpp:286-289,731-755`：`desired_timeskip = target_fps / real_fps - 1`，累加 `deficit`、`clamp_timeskip`，再按 `TICK_TRIGGERS` 保护必扫 tick，并批量调整所有倒计时。

### P8 双停止帧预算队列（`33-zhulu-rebuild` / 通用）

```rust
pub fn drain_budgeted<T>(queue: &mut VecDeque<T>, max_ms: f32, max_items: usize,
                         mut work: impl FnMut(T)) -> DrainStats {
    let start = Instant::now();
    let mut n = 0;
    while n < max_items {
        if start.elapsed().as_secs_f32() * 1000.0 >= max_ms { break; }
        let Some(item) = queue.pop_front() else { break; };
        work(item);
        n += 1;
        // 处理中可能幂等重入队（跨年补完）；同 key 用 HashMap 合并防重复结算
    }
    DrainStats { processed: n, elapsed_ms: start.elapsed().as_secs_f32() * 1000.0 }
}
// 年度全局系统：每 3 秒 tick 只推进 1 个阶段、共 5 阶段（Scripts/Adapters/ZhuluYearDriverPatch.cs:27,211-275）
```

### 关键参数对照表（均来自核验源码或蓝图基线）

| 项目/基线 | tick 率 | 倍速实现 | 定时/分频原语 | 预算/上限 | 日历 |
|---|---|---|---|---|---|
| 06-rim-rs | 60Hz | 同一步内多跑 1/3/6/15 刻 | 哈希错峰 60~2000 | 相机 1–15 更新率 | 2500 刻/时，60000 刻/日 |
| 14-space-station-14 | 30Hz（可配） | 引擎 TimeScale/暂停 | 累加器 + 阈值时间戳 | `MaxQueuedTicks=5`；大气 15TPS/3ms；HTN 4ms | 30 tick/s |
| 16-veloren | 30 TPS | `TimeScale` 缩放 DeltaTime | `(seed+tick)%10`、`%16`、`%32`、`%30/100` | `MAX_GAME_DT=0.2`；SlowJobPool 限流 | Clock/TOD 由 TimeScale 缩放 |
| 01-ashfolk | 10Hz | 5 档，多跑刻 | 每 tick 权重抽取；50 tick 导航检查 | 批 40 刻 / 墙钟 0.25s；地表 32 行 | 默认 240 游戏秒/日（2400 刻） |
| 12-mindustry | 变步长（渲染帧） | delta 钳 4 帧 | `tick%`/状态计数；`Time.run` | 流场 8ms（源码） | 2 分钟/战役回合 |
| 13-widelands | UI 30fps；逻辑线程约 20Hz 尝试 | `real_speed` 控制每帧游戏毫秒 | 65536 桶时间轮，1ms 步进 | 逻辑帧 50ms 延迟 | 游戏毫秒时间 |
| 07-keeperrl | 30fps 主循环、`Intervalometer` 3ms | 4 档 0.015–0.06 | 按行动时刻分桶，玩家优先 | 每帧 20ms 预算 | `LocalTime/GlobalTime` |
| 03-worlds | 无固定 tick | 速度档=天/秒；每帧 0.02s 迭代 | 事件树 + 自适应 updateSpan | 每帧 0.02s；acc 上限 1s | `CurrentDate` 天 |
| 04-songs-of-foss | 30 步/s 门控 | `4^speed` 尝试 | 经度槽 + 日/月 tick | 单帧最多 1/120s | 120 刻/时，86400 刻/月 |
| 17-project-alice | 日步 | 5 档（2000/750/250/125ms/不限） | 月更按日号摊 1–31；32 块交错 | 并行块+串行提交 | 日/周/月/年 |
| 19-citybound | 3 tick/模拟秒 | `Time.speed`=每帧 tick 数 | 睡眠者有序表 + 每实例取模 | 帧率 120 FPS 上限 | `Ticks/Instant/TimeOfDay` |
| 09-goblin-camp | 25Hz（40ms） | 无（仅暂停） | 每 tick/1Hz/月 6000 刻；1/50 抽样 | 洪水/思考 5Hz | 12 季/年，6000 刻/月 |
| 23-thrive | 1/60 固定逻辑 | 提高 `WorldTimeScale`（非多跑） | 属性生成时间槽；后台物理 5 档 | `SIMULATION_MAX_DELTA_TIME=0.2` | 编辑器一次 5000 万年 |
| 24-alien | 固定 timestep=1.0 | 无（GPU 步进） | `tick%3/%6/%100`；CUDA Graph 键 | GC 因主机同步不入图 | 设备端 timestep 计数 |
| **新世界盒（锁定基线）** | **10Hz** | **多跑刻，上限 40/批 + 0.25s 墙钟；如实显示实测倍率** | **时间轮 + 分频注册表 + 哈希相位** | **单步 P95 ≤ 4ms；活跃集 + 预算续跑** | **DAY_TICKS=240（仅光照/HUD），YEAR_TICKS=400（季节/生日/收成）** |

## 选型决策树 / 决策矩阵

### 按场景选型

```text
① 需要逐刻回放/联机预留/玩家可塑形？
   ├─ 是 → 固定步长 + 命令队列 + 双时钟（本作必选）
   └─ 否 → 纯连续玩具/生成器：可随帧 dt 或离线管线（25/26/27/21）
② 主规则粒度？
   ├─ 个体殖民地（3–10 具名）：60Hz + 哈希错峰 + 时间戳周期（06/14）
   ├─ 上帝沙盒（网格 + 元素 + 大量具名）：10Hz + 分频注册表 + 活跃集 + 时间轮（本作）
   ├─ 城市交通/宏观人口：低频 tick（3–10Hz）+ 聚合容器 + 每实例取模（19）
   └─ 回合/大战略：回合=移动力/行动点或日步阶段表（18/17）
③ 有离屏世界吗？
   ├─ 是 → 持久表 + 规则事件 + Loaded/Simulated 提升/降级 + 月/年或跳期（16/03）
   └─ 否 → 单层固定 tick
④ 单步超预算？
   ├─ 地图线性系统（大气/扩散/年度结算）→ 跨帧状态机 + 游标 + 毫秒预算（14/33）
   ├─ 查询/寻路/流场 → 后台只读计算 + 发布完成副本（12/16）
   └─ 单纯尖峰 → 哈希错峰/分频，先降频再加预算
⑤ 要加速到 ≥10×？
   ├─ 已固定步 → 多跑 tick + 批上限 + 欠账钳制（01/06）
   └─ 未固定步 → 先改固定步；不要用 dt 乘倍率
```

### 决策矩阵（✓ 推荐 / ⚠️ 可接受但有限制 / ✗ 不适用）

| 方案 | 小规模原型 <10k 格 | 中等单机 1024²（本作） | 大规模 2048²/多聚落 | 多人/联机预留 | Web/GPU |
|---|---|---|---|---|---|
| 10Hz 固定步 + 分频 + 时间轮 + 活跃集 | ✓ 简单够用 | ✓ 首选 | ✓ 需叠加离屏聚合/预算续跑 | ✓ 可做锁步/单权威 | ✓ WASM 可行（01） |
| 60Hz 殖民地 + 相机/状态 LOD（rim-rs 式） | ⚠️ 过度 | ⚠️ 10Hz 规则足够 | ✗ 成本高 | ✓ | ✗ |
| 变步长 + 渲染帧 delta（Mindustry/Thrive 式） | ✓ 最快出原型 | ✗ 与确定性冲突 | ✗ | ✗ 难回放 | ⚠️ 仅纯表现 |
| 事件驱动 + 跳日期（Worlds 式） | ⚠️ 适合纯历史 | ⚠️ 仅宏层 | ✓ 宏层首选 | ⚠️ 跳期难同步 | ✓ |
| 月步进管线（Neighborly/LLM 式） | ✓ 研究原型 | ⚠️ 仅宏观/LLM 层 | ✓ 离线 | ⚠️ | ✓ |
| 时间轮 + 1ms 步进 + 同步流（Widelands 式） | ⚠️ 过重 | ✓ 适合延迟事件 | ✓ | ✓ 锁步 | ⚠️ |
| 每实例取模错峰（Citybound 式） | ✓ | ✓ 与哈希相位二选一 | ✓ | ✓ | ✓ |
| GPU 计算/整步内核（ALIEN 式） | ✗ | ⚠️ 仅视觉层 | ⚠️ 仅视觉/独立模式 | ✗ 不可复现 | ✓ 独立小游戏 |

## 避坑清单

1. **用帧间隔/实际耗时驱动规则或自动保存**。现象：同一存档在不同帧率下推进行数与保存时刻不同。证据：`13-widelands:src/logic/game.cc:883-886` 自承保存时机依赖 fps/机器；`15-ss14-docs` 点名 `Accumulator += frameTime` 反模式（`prediction-guide.md:433-507`）；`08-dwarfcorp` 用 `ElapsedGameTime.Milliseconds` 只取 0–999ms 余数（`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`，已核验源码行，Q20 实锤）。规避：固定 tick + 世界钟；自动保存排为固定世界刻的时间轮命令。

2. **`FixedUpdate` 里用 `Time<Real>` 自门控**（`02-gaia-maker`）。现象：名义固定步，实际步长由真实时间决定，非确定。证据：`02-gaia-maker:src/manage_planet.rs:79,171-217`。规避：用 `Time<Fixed>` 或自建固定步累加器，渲染节流放表现层。

3. **倍速=放大 dt**。现象：概率门、寻路阈值、计时器速率失真，高倍速下实体穿过墙、事件跳过。证据：`23-thrive` 的 `WorldTimeScale` 方案与 `12-mindustry` 的可变 delta（见冲突 05-4）；`w02-stella-dei-itch` 两钟脱节。规避：倍速只多跑 tick，上限 + 欠账钳制（01 P1）。

4. **每 tick 全量扫描/全图分配**。现象：10Hz 下 40 万～100 万格 × 每系统遍历不可行；`01-ashfolk` 作者自述全图扫描痛点（`docs/plan.md:48-79`）；`20-powder-toy` 热路径全图 `new char[235KB]`（默认关）。规避：活跃集 + 脏区 + 分频 + 复用缓冲（P1/P2）。

5. **同时刻全实体触发（无相位错峰）**。现象：每 10 tick 或每月初尖峰，帧时间抖动。证据：`16-veloren` 错峰、`06-rim-rs` 哈希错峰、`04-songs-of-foss` 经度槽、`17-project-alice` 按月日号摊日。规避：相位必须 `(stable_id, tick)` 纯函数，并进存档/`data_hash`；禁止运行时 `rand()%N` 定相位。

6. **时间轮桶宽/回绕不进存档；`sleep` 协程做延迟**。现象：读档后定时器错位、无法倍速/跳期；跨月任务不取消。证据：`13-widelands` 桶与同步流；`28-cultivation-world-sim` 跨月 Task 反例（SUMMARY）。规避：定时事件/延迟后果是可序列化数据，带到期 tick 与代号；协程仅视图层。

7. **用全局 `priority_queue` 做唯一时间队列或界面/规则共享可变队列**。现象：大对局成瓶颈（`13-widelands:src/commands/cmd_queue.h:30-46` 注释）；`13` 的 `kObjects` 粗锁 TODO（`panel.cc:427-432`）。规避：分桶时间轮 + 每 tick 一次性取世界快照/命令入队；逻辑帧只拿一次锁。

8. **后台线程写共享 Map/数组，主线程直接读**。现象：偶发崩溃、结果非确定。证据：`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126-130,1205-1210`（主线程读、寻路线程写 + 吞异常，REPORT 引）；`05-stella-dei:src/simulation/planet.zig:1458-1528` 分块写回与 `loop.zig` 线程池；`02-gaia-maker` 双缓冲并行是对的。规避：发布式只读副本（Pathfinder `completeWeights` 是正确部分）或双缓冲；主线程只应用完成结果。

9. **跨层转移不设补偿闸门**（离屏→加载、聚合→个体）。现象：数值凭空变化/丢失。证据：`18-cataclysm-dda` 启示“流入/流出/补算三闸门”；`16-veloren` 提升/降级与 `ActorId` 跨模式保持。规避：聚合摘要与个体字段双向映射表 + 转移时守恒断言 + 稳定 ID。

10. **周期参数散落多处、改一处漏一处**。证据：蓝图基线 C-11（04/06/08/13 周期 10/40/8/16 互不引用）；`35-dfhack` `TICKS_PER_YEAR=403200` 在 4 处硬编码；`27-neighborly` 系统顺序靠注册顺序、priority 被忽略。规避：唯一“分频注册表” `data/freq.ron`（或 `wb_data`），系统只引用条目；改动即改 `data_hash`。

11. **UI/存档/日志/LLM I/O 在帧内同步阻塞**。现象：模拟线程停摆，deadline 检查失效。证据：`32-worldbox-mcp` 主线程阻塞 I/O（REPORT §2/§8）；`13-widelands` 逻辑线程投递 note 到 UI 队列。规避：I/O 离帧或后台队列，结果下一 tick 主线程应用；外部工具走“暂停点”批量进入（`35-dfhack` `CoreWakeup.wait`/`CoreSuspender`）。

12. **自动演化/Auto-Evo 类后台计算混入主状态且不保证确定性**。证据：`23-thrive` `CalculatePopulation` 仍 `new XoShiRo256starstar()`；`24-alien` 随机来自主机 `rand()`。规避：后台演化每代用显式种子并写回“外部效果账本”；关键结算随机用 `hash(seed, key)`，并让它不阻塞主循环（预算 5–20ms/步）。

13. **暂停语义不统一**。现象：动画冻结在任意帧、恢复瞬间所有定时器齐发、弹窗期间世界照跑。证据：`07-keeperrl` 暂停把局部分数钳到 0.99 保留动画（`main_loop.cpp:313-319`）；`14-space-station-14` `[AutoPausedField]` 自动平移；`35-dfhack` `ReadPauseState` 把大量 UI 弹窗算作暂停；`01-ashfolk` 暂停时墙钟任务仍跑。规避：分层暂停位（全局/模式/实体）+ 墙钟任务明确是否暂停 + 时间戳自动平移。

14. **一次加载/一次预热依赖渲染或墙钟**。证据：`02-gaia-maker` 预热 150 周期；`17-project-alice` `presimulate` 730 天；`16-veloren` 生成期 500 年站点经济。规避：Prewarm 使用同一确定性 RNG、无渲染依赖、结果入档（种子+版本），不在读档时重算。

15. **轨迹/倍速只显示名义值不做“实测倍率”与降级提示**。证据：`01-ashfolk` 返回 `secondsSinceTick`；`04-songs-of-foss` 慢机自动降速；`13-性能工程与基准.md:25` 100× 需活跃块/分频配合。规避：`AdvanceReport.achieved_speed` 如实上报，HUD 显示“已降档/实测倍率”。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

| 级别 | 动作 | 技术方案与锚点 | 预估工作量 / 风险 |
|---|---|---|---|
| Must P0 | 冻结 `TimeConfig` 与常量表 | 10 tick/s、`DAY_TICKS=240`、`YEAR_TICKS=400`、速度档 `[1,2,4,8,16]`、`MAX_TICKS 40`、墙钟 0.25s、单步 P95≤4ms（对齐 `00-总纲要.md:44,51`、`13-性能工程与基准.md:18-25`；参考 `01-ashfolk:src/simulation/simulation.ts:45-46`、`06-rim-rs:crates/rimworld_app/src/main.rs:147-152`） | 0.5 人日 / 低 |
| Must P0 | 固定步双时钟主推进 | 实现 P1；`speed` 只乘 tickBacklog；返回实测倍率；墙钟任务独立（参考 `01` `advance`、`06` `tick_sim`、`14` `GameLoop`） | 2 人日 / 中（命令时刻切分与暂停/变速交界是测试重点） |
| Must P0 | 命令队列（带 seq/时间戳，去重、校验） | `Command{seq, tick, kind}`；视图→模拟 mpsc；模拟按 seq 去重；非法命令仅告警（参考 `01` `simulation/commands.ts`、`17` `commands_containers.hpp`、`13` `cmd_queue.h`） | 2 人日 / 低 |
| Must P0 | 分频注册表 + 哈希相位 | 新建 `data/freq.ron`（系统/周期/相位/依赖阶段/来源），加载期校验；相位 `hash(seed,system,id)%period`（参考 `06` `hash.rs:8-39`、`16` `npc_ai/mod.rs:97,129`、`19` `microtraffic/mod.rs:254-255`；解决 C-11） | 1.5 人日 / 中（需与 04/06/08 章对齐周期并写入 `data_hash`） |
| Must P0 | 时间轮 + 定时事件/延迟后果 | P3；4096 桶（覆盖 10.24 年）或两级轮；`due_tick` 对齐；同刻 `(category, serial)`；代号取消/合并；自动存档作为命令（参考 `13` `cmd_queue.cc:73-129`、`07` `time_queue.h:49-74`、`07` `time_queue.cpp:195-232`） | 2 人日 / 中（溢出/回绕/存档兼容） |
| Must P0 | 定期状态哈希 + 命令日志 + 无头回放测试 | 每 40 刻（0.1 年）或每 400 刻哈希；固定种子跑 2000 刻两次、`--threads 1/8` 对照；参考 `17` `system_state.cpp:5592`、`13` `game.h:67-107`、蓝图 02 §5 | 2 人日 / 中（先定义哈希字段白名单；浮点量化） |
| Must P0 | 暂停/倍速/单步语义表 | `PauseMask{global, modal, world}`；暂停暂停世界钟、保留墙钟任务；时间戳平移；倍速=多跑刻；参考 `14` `[AutoPausedField]`、`15` `prediction-guide.md:433-505`、`07` `main_loop.cpp:313-319` | 1.5 人日 / 低 |
| Should P1 | 活跃集 + 分频改造所有慢系统 | 以 P2 表替换“每 tick 全图”：环境/火/水/元素/感知/家庭/聚落/政权按注册表；`chunk_index`/`entity_id` 哈希相位（参考 `01` `cell-set.ts`、`14` `AtmosphereSystem.Processing.cs:620`、`16` 分频表） | 4–6 人日 / 中（迁移期双跑对照） |
| Should P1 | 帧预算 + 跨帧状态机基础设施 | `BudgetedTask` trait（`step(&mut self, budget_ms) -> Progress`）+ 全局 `FrameBudget`；接入最重 1–2 个系统（年度结算先做，参考 `14` 大气状态机、`33` `ZhuluYearDriverPatch.cs:73-100`） | 3 人日 / 中（可重入与存档游标） |
| Should P1 | 离屏聚合层（最小版） | 每区域/聚落摘要（人口/粮/钱/兵/倾向/种子），`Loaded/Settled/Periphery/Aggregated` 四态；提升/降级与稳定 ID；月 40 tick 相位错峰（参考 `16` `server/src/rtsim/tick.rs:521-537,653-670`、`03` `CellGroup.cs:2265-2391`、`17` 摊日） | 5–8 人日 / 高（与 08 文明章耦合，先定义字段与守恒） |
| Should P1 | 性能剖析计数与降档提示 | 每阶段 `PerfCounter`（`12` `Logic.java:486-492`）；`achieved_speed` HUD；预算告警限频（参考 `12` `PerfCounter`、`01` `secondsSinceTick`） | 1 人日 / 低 |
| Should P1 | 宏层“无事件跳期”原型（可选开关） | 仅对 `Aggregated` 区域；带 `TICK_TRIGGERS` 保护 + 计数器补偿（参考 `35` `timestream.cpp:100-135,731-755`、`03` `World.cs:1347-1496`）；先写“跳过 vs 逐刻”等价性测试 | 4 人日 / 高（等价性难保证，默认关） |
| Nice P2 | 双账本 + 开局预热 | `Prewarm` 固定 N 刻（参考 `02` `new.rs:81-117`）；`gameplay` 与 `external_effects` 两本账合并（`23` `Patch.cs` 思路）；预热参数入档 | 3 人日 / 中 |
| Nice P2 | 后台只读作业池（寻路/流场/AI 规划） | `SlowJobPool` 独立限流 + 完成副本发布；主线程提交阶段应用（参考 `16` `slowjob.rs:10,48,129-137`、`12` `Pathfinder.java:500-548`、`14` `JobQueue.cs:49-63`） | 4 人日 / 中高 |
| Nice P2 | 外部工具暂停点 / 批处理入口 | 每帧末固定让路点 + RAII 锁（参考 `35` `Core.cpp:1662-1664`） | 2 人日 / 中（并发正确性） |
| Nice P2 | 平台/联机时间偏移与重同步 | 服务器权威时刻 + 客户端插值；预测随机按 `NetEntity+tick` 播种（参考 `15` `prediction-guide.md`、`19` `Time` Actor） | 视联机立项 / 高 |

## 证据锚点汇总

> 以下锚点均已回读 `repos/<id>/` 对应文件行确认存在（2026-12-17）；行号随上游版本可能漂移，检索时优先用“路径+符号名”。

**01-ashfolk**
- `01-ashfolk:src/simulation/tick.ts:1-3` — `TICK_SECONDS=0.1`、`SIMULATION_SPEEDS=[1,2,4,8,16]`
- `01-ashfolk:src/simulation/simulation.ts:45-46` — `MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40`
- `01-ashfolk:src/simulation/simulation.ts:578-659` — `advance` 命令切分、双时钟、`#advanceClocks`、tickBacklog 循环
- `01-ashfolk:src/simulation/simulation.ts:622-638` — `step()` 系统顺序与 `#tick % 50` 导航重建
- `01-ashfolk:src/simulation/simulation.ts:661-685` — `#schedule` 墙钟延迟任务
- `01-ashfolk:src/simulation/nature/surface.ts:8-24` — `ROWS_PER_TICK=32` 地表切片
- `01-ashfolk:src/game/game-session.ts:147-154,214-229` — 单一在途 `advance` 背压与 `#isAdvanceDue`
- `01-ashfolk:src/world/cell-set.ts:1-87` — 活跃集 `CellSet`
- `01-ashfolk:src/simulation/nature/succession.ts:31,72,185-193` — `LONGEST_RECOVERY_DAYS=72`、`climaxOf`
- `01-ashfolk:docs/plan.md:48-79,67-68,685-694` — 自述痛点、帧字段三处同步、不做清单

**02-gaia-maker**
- `02-gaia-maker:src/planet/mod.rs:135-151` — `Planet::advance` 固定 12 阶段
- `02-gaia-maker:src/planet/mod.rs:154-167` — `Planet::update` 不推进周期
- `02-gaia-maker:src/manage_planet.rs:79,189-217` — `FixedUpdate` + `Time<Real>` 自门控（反例）
- `02-gaia-maker:src/planet/heat_transfer.rs:53-102` — 6 次子迭代双缓冲 `swap`
- `02-gaia-maker:src/planet/new.rs:81-117` — 开局预热 150 周期

**06-rim-rs**
- `06-rim-rs:crates/rimworld_sim/src/sim.rs:82-88` — `TICKS_PER_SECOND=60`、`TICKS_PER_HOUR=2500`、`TICKS_PER_DAY=60000`、`START_HOUR=6`
- `06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882` — `Sim::tick` 全顺序与地图系统尾段
- `06-rim-rs:crates/rimworld_sim/src/sim.rs:1356-1460` — `interval_part` / `tick_interval`
- `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39` — `hash_combine_int`、`(tick+offset)%period==0`
- `06-rim-rs:crates/rimworld_sim/src/camera.rs:16,30-42,72-89` — `OFFSCREEN_UPDATE_RATE=15`、`in_view`
- `06-rim-rs:crates/rimworld_app/src/main.rs:116,147-152,235-241` — `Time::<Fixed>::from_hz(60)`、`ticks_per_step`、`tick_sim`
- `06-rim-rs:crates/rimworld_sim/src/work.rs:129-173,211-233,562-569` — `giver_lists`、`can_reach`
- `06-rim-rs:crates/rimworld_sim/src/think.rs:222-575` — `ThinkTree` 解释器
- `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10,40-124` — `DefId` 下标与 `defs_fingerprint`

**12-mindustry**
- `12-mindustry:core/src/mindustry/core/Logic.java:464-549` — `updateEntities` 顺序、`state.isPaused()` 整段跳过、`state.tick += delta*60`
- `12-mindustry:core/src/mindustry/ClientLauncher.java:84-87` — delta 提供器与钳制
- `12-mindustry:core/src/mindustry/Vars.java:181` — `maxDeltaClient=4f`
- `12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,500-548` — `maxUpdate=8ms`、时间检查、`completeWeights` 发布
- `12-mindustry:core/src/mindustry/entities/EntityGroup.java:101-145` — 未调用的 `fixedUpdate`
- `12-mindustry:core/src/mindustry/async/PhysicsProcess.java:19-25,52-120` — 4 层并行物理与位移回写
- `12-mindustry:core/src/mindustry/game/Universe.java:151-267` — `runTurn` 宏观回合
- `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:99-100,655-672,1929-1935` — `timeScale`、`sleep`、`edelta`
- `12-mindustry:core/src/mindustry/world/Tile.java:240-299,609-705` — 瓦片变更双事件

**14-space-station-14**
- `14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91,140,162,213,243,298` — `MaxQueuedTicks=5`、`Run()`、accumulator、`Tick/Update/Render`
- `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272-297` — tick 四阶段
- `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244,283,326` — 拓扑排序与 `TickUpdate`
- `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:24,620-700` — 大气跨帧状态机、30 瓦片耗时检查
- `14-space-station-14:Content.Shared/CCVar/CCVars.Atmos.cs:123,129` — `atmos.max_process_time=3ms`、`atmos.tickrate=15`
- `14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26,178,342` — `JobQueue(0.004)`
- `14-space-station-14:RobustToolbox/Robust.Shared/CPUJob/JobQueues/Queues/JobQueue.cs:49-63` — JobQueue 按预算出队

**16-veloren**
- `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,109-190` — `SIMULATED_TICK_SKIP=10`、累计 dt、错峰过滤、并行
- `16-veloren:rtsim/src/lib.rs:298-336` — `emit`、`RtState::tick`、`OnTick`
- `16-veloren:server/src/rtsim/tick.rs:521-537,653-670` — 在线 tick 与 NPC 提升
- `16-veloren:server/src/lib.rs:979-1042` — 卸载时移除 NPC
- `16-veloren:rtsim/src/rule/architect.rs:24-27` — `ARCHITECT_TICK_SKIP=32`
- `16-veloren:rtsim/src/rule/cleanup.rs:5-9,26-72` — 清理 30/100 分频
- `16-veloren:server/src/sys/terrain.rs:329-352` — 卸载 16 分频与 `(x%4+y%4*4)`
- `16-veloren:common/src/slowjob.rs:10,48,129-137` — `SlowJobPool`
- `16-veloren:common/src/clock.rs:48-53` — `SMOOTH_WEIGHT=0.05`、`MAX_GAME_DT=0.2`
- `16-veloren:common/state/src/state.rs:847-877,893-923` — `State::tick`、`DeltaTime` 缩放与上限、`LocalEvent`
- `16-veloren:rtsim/src/ai/mod.rs:89-96` — `discrete_chance`

**13-widelands**
- `13-widelands:src/commands/cmd_queue.h:28-73` — `kCommandQueueBucketSize=65536`、旧堆性能史、`CmdItem` 排序
- `13-widelands:src/commands/cmd_queue.cc:73-129` — `enqueue`、`run_queue` 毫秒步进与同步流
- `13-widelands:src/ui/basic/panel.cc:200-238,427-432` — 逻辑线程 50ms 延迟、`kObjects` 过宽锁 TODO
- `13-widelands:src/logic/game.cc:850-892` — 玩家命令 duetime 顺延、命令队列调用、自动保存时机 TODO
- `13-widelands:src/economy/economy.cc:723-736,1370-1375` — 经济 `start_request_timer` 与 `balance` 代号合并

**03-worlds**
- `03-worlds:Assets/Scripts/WorldEngine/World.cs:290,1271,1347-1496` — `_eventsToHappen`、`Iterate()`、`EvaluateEventsToHappen` 跳日
- `03-worlds:Assets/Scripts/WorldEngine/World.cs:1498-1694` — `Update()` 阶段顺序与日期跳跃
- `03-worlds:Assets/Scripts/2D/GuiManagerScript.cs:24,313,685-747` — `MaxDeltaTimeIterations=0.02f`、每帧预算与速度
- `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-18,2265-2391` — `QuarterGenSpan`/`MaxUpdateSpan`、`CalculateNextUpdateDate`
- `03-worlds:Assets/Scripts/2D/Speed.cs:58-70` — 速度档（1 天/秒～365000 天/秒）

**07-keeperrl**
- `07-keeperrl:time_queue.h:49-74` — `Queue`、`ExtendedTime`、`map<ExtendedTime, Queue>`
- `07-keeperrl:time_queue.cpp:195-232` — `getNextCreature` 玩家优先、`makeExtraMove`、`operator<`
- `07-keeperrl:main_loop.cpp:291-322` — `Intervalometer`、暂停 0.99、20ms 预算
- `07-keeperrl:model.cpp:116-163` — `Model::update`/`Model::tick` 五阶段
- `07-keeperrl:creature.cpp:390-430` — `Creature::spendTime`

**08-dwarfcorp**
- `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` — `t.ElapsedGameTime.Milliseconds * Speed`（反例）
- `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:190-343` — `Update` 顺序、`Paused` 分支、`UpdateSystems` 静默吞异常
- `08-dwarfcorp:DwarfCorp/World/Events/Scheduler.cs:10-63,122-147` — 难度预算事件导演
- `08-dwarfcorp:DwarfCorp/Components/Physics/Physics.cs:35-40,162-176` — `FixedDT=1/60`、`MaxTimesteps=5`
- `08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:98,140-145,232-246` — `ChunkUpdateTimer=0.1s`、后台线程

**09-goblin-camp**
- `09-goblin-camp:Include/Goblin/Util/GCamp.hpp:18` — `UPDATES_PER_SECOND=25`
- `09-goblin-camp:Include/Goblin/Util/Game.hpp:43-61` — `MONTH_LENGTH`、12 季
- `09-goblin-camp:Source/Util/GCamp.cpp:144-180` — 40ms 对齐主循环
- `09-goblin-camp:Source/Util/Game.cpp:1079-1347` — `Game::Update` 月度块、1/50 抽样、5Hz 思考、1Hz 慢系统
- `09-goblin-camp:Source/Task/JobManager.cpp:172-249,376-518` — 匈牙利匹配上限 20

**18-cataclysm-dda**
- `18-cataclysm-dda:src/do_turn.cpp:278-428,537-885` — 移动力循环、`do_turn` 顺序与 `once_every/once_every`
- `18-cataclysm-dda:src/calendar.h:165-290` — `time_duration` 与 `to_moves`
- `18-cataclysm-dda:src/active_item_cache.h:53-100` — 活动物品分桶缓存
- `18-cataclysm-dda:src/character_body.cpp:236-390` — 分频身体更新

**19-citybound**
- `19-citybound:cb_time/src/units.rs:1-2` — `TICKS_PER_SIM_SECOND=3`
- `19-citybound:cb_time/src/actors/mod.rs:17-67` — `Time` Actor、`progress`、`wake_up_in` 二分插入
- `19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:151-152,254-255,352-357,444-464,694-734` — 10 取模错峰与每 tick 位置积分
- `19-citybound:cb_simulation/src/economy/households/mod.rs:40-41,745-752` — `DECISION_PAUSE=200`、每 4 模拟秒衰减
- `19-citybound:cb_simulation/src/economy/households/tasks/mod.rs:38-89` — `TaskEndScheduler`

**20-powder-toy**
- `20-powder-toy:src/simulation/Simulation.cpp:2292-2409,2411-2862,2864-3345,3727-3926` — 七阶段/相变/移动、`BeforeSim`/`AfterSim`
- `20-powder-toy:src/simulation/Air.cpp:260-497` — 空气场先于粒子
- `20-powder-toy:src/simulation/gravity/Fft.cpp:102-251` — 工作线程 FFT 延迟一帧

**24-alien**
- `24-alien:source/Engine/Impl/SimulationKernelsService.cu:68-81,83-174,198-233` — `buildGraphConfig`、固定内核序、CUDA Graph
- `24-alien:source/Data/EngineConstants.h:21,30` — `TIMESTEPS_PER_CELL_FUNCTION=6`、`CELL_UPDATE_INTERVAL=100`
- `24-alien:source/Engine/Impl/SimulationKernelsService.cuh:14-24` — `CudaGraphConfig`
- `24-alien:source/Engine/Impl/SimulationCudaFacade.cu:928-1001` — `calcTimestepsInternal`、统计每 10 tick、扩容

**27-neighborly**
- `27-neighborly:src/neighborly/simulation.py:148-225,511-514` — 系统注册顺序、`step()` 先系统后日期+1 月
- `27-neighborly:src/neighborly/ecs.py:844-887,1537-1540` — `add_child` 降序、`on_update`、`World.step`
- `27-neighborly:src/neighborly/datetime.py:16-82` — `SimDate` 月粒度
- `27-neighborly:src/neighborly/systems.py:782-835` — `LifeEventSystem`

**04-songs-of-foss**
- `04-songs-of-foss:sote/game/entities/world.lua:137-148,368-399,406-427,583-586,588-657,658-683,772-773` — 经度槽、tick 流程、日/月/年块、时间常量
- `04-songs-of-foss:sote/game/scenes/game.lua:421-491` — 帧预算、暂停、`4^speed` 尝试与 1/120s 中止

**17-project-alice**
- `17-project-alice:src/gamestate/system_state.cpp:4937-5570` — `single_game_tick` 每日阶段表
- `17-project-alice:src/gamestate/system_state.cpp:4940,4957-5118,5135,5200,5274-5413,5417-5430,5498-5510,5592` — 日/周/月/年、交错摊日、checksum
- `17-project-alice:src/economy/demographics.cpp:2113-2137` — `executions_per_block = 16 / vector_size`

**10-project-porcupine / 11-porcupine-fork**
- `10-project-porcupine:Assets/Scripts/Models/Time/TimeManager.cs:19-37,175-250,306-312` — `FramesInSlowUpdateCycle=10`、`GameTickPerSecond=5`、5 相位、`RegisterSlowUpdate`
- `11-porcupine-fork:Assets/Scripts/Models/Time/TimeManager.cs:17,223-250,306-312` — 同源时间管理器

**23-thrive**
- `23-thrive:src/general/base_stage/WorldSimulation.cs:36,154-174,183-233,319` — 1/60 固定逻辑、`accumulatedLogicTime`、`WorldTimeScale`、清零
- `23-thrive:simulation_parameters/Constants.cs:20` — `SIMULATION_MAX_DELTA_TIME=0.2f`
- `23-thrive:src/auto-evo/AutoEvoRun.cs:72-89,449-503,587-702` — AutoEvo 状态机与后台运行

**28-cultivation-world-sim**
- `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135-165` — 29 相位注册表

**33-zhulu-rebuild**
- `33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149` — 年度队列、4ms+8 国双停止、单国年度顺序

**05-stella-dei / 21-sandspiel / 35-dfhack / 15-ss14-docs**
- `05-stella-dei:src/simulation/planet.zig:1454-1629` — `Planet::simulate` 分块并行阶段
- `05-stella-dei:src/loop.zig:12-60` — `Job`/线程池任务
- `21-sandspiel:crate/src/lib.rs:104-107,180-231` — 写戳与奇偶扫描（反例：无固定步）
- `35-dfhack:plugins/timestream.cpp:81,100-135,286-289,731-755` — 跳刻保护表、deficit 补偿、批量调整
- `35-dfhack:library/Core.cpp:1519,1631-1680` — DFHack 更新入口、`CoreWakeup.wait` 让路点
- `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-505` — `NextUpdate += Interval`、`AutoPausedField`、`TimeOffsetSerializer` 反累加器

## 覆盖缺口与置信度

- **未运行任何项目**：所有时间常量、预算与分频周期均来自源码字面值或项目自述，没有实测帧时/倍率。特别是 `03-worlds` 的 1000 年/秒（Q1 仍为推断）、`16-veloren` 离屏 NPC 实际总量与 `wanted_population`（Q9 仍为推断）、`14-space-station-14` 大气实际耗时都未实测。
- **已核验的勘误**：`12-mindustry` 流场预算源码为 `maxUpdate = Time.millisToNanos(8)`（`core/src/mindustry/ai/Pathfinder.java:26`），而非报告摘要所写 12ms；`12` 的 `EntityGroup.fixedUpdate` 定义于 `EntityGroup.java:101-145` 但未被调用；`08-dwarfcorp` `WorldTime.cs:71` 的确使用 `.Milliseconds`（Q20 实锤）；`24-alien` 的 `EngineConstants.h` 实际位于 `source/Data/EngineConstants.h`（非 `source/Engine/Impl/Kernels/`）；`06-rim-rs` 的 tick 常量在 `sim.rs:82-84`（报告摘要写 88-113 有偏移）；`13-widelands` 自动保存 TODO 在 `game.cc:883-886`（摘要写 878-881）。这些已写入 `synthesis/blueprint/INBOX.md`。
- **仅读 SUMMARY/REPORT 未读源码**：`32-worldbox-mcp`、`34-worldbox-multiplayer`、`05-stella-dei`、`22-sands-of-rust`、`21-sandspiel` 的调度细节多来自 REPORT/SUMMARY；`25-fantasy-map-generator`、`26-worldengine` 是离线生成器，无运行时主循环，仅作对照。`23-thrive` 的 `WorldSimulationWithPhysics` 5 档物理降级与 `AutoEvoRun` 5–20ms/步来自 REPORT（`AutoEvoRun.cs:72-89` 已确认枚举与入口）。
- **蓝图推荐周期**：分频注册表和“月 40 tick”是 `[综合推断]`，依据为蓝图锁定常量（10 tick/s、`YEAR_TICKS=400`、`DAY_TICKS=240`）与 `13-性能工程与基准.md` §5 的既有表；需与专题 04/06/08 联合评审后定稿并入 `wb_data`。
- **未覆盖**：音频/渲染帧同步、联机时钟同步（见专题 14）、存档格式细节（见专题 12）只在接口层提及；`10-project-porcupine` 的 `TimeManager` 与 `11` 同源，后者未逐行复核差异。

## 详实附录索引

- 伪代码/公式/参数表：见本文件 `## 算法与数据结构速查` P1–P8 与“关键参数对照表”（固定步双时钟推进、哈希错峰、时间轮、跨帧预算状态机、离屏错峰+离散概率、月结摊日/经度槽、自适应更新跨度与跳期、双停止预算队列）。
- 逐条锚点：见本文件 `## 证据锚点汇总`（按项目分组，全部经 `repos/<id>/` 回读）。
- 本专题引用的一手调研文件（均位于 `reports/`，本文件未复制其正文）：
  - `reports/01-ashfolk/`：`REPORT.md`（§2 核心循环）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/02-gaia-maker/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_climate_civ_engine.md`
  - `reports/03-worlds/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/04-songs-of-foss/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_geology_climate_pipeline.md`
  - `reports/06-rim-rs/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_thinktrees_jobs_bevy.md`
  - `reports/07-keeperrl/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_ai_ecology_squads.md`
  - `reports/08-dwarfcorp/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_voxel_plan_ai.md`
  - `reports/09-goblin-camp/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_jobs_matching_economy.md`
  - `reports/10-project-porcupine/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_JOBS_AND_AI.md`
  - `reports/11-porcupine-fork/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/12-mindustry/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`（注：无 `DEEP_DIVE_netcode_entityc*.md`，该目录未产出此深挖文件）
  - `reports/13-widelands/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_economy_lua_network.md`
  - `reports/14-space-station-14/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_content_subsystems.md`
  - `reports/15-ss14-docs/`：`REPORT.md`（§2）、`SUMMARY.md`
  - `reports/16-veloren/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_rtsim_worldsim_economy.md`
  - `reports/17-project-alice/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_pop_economy_threads.md`
  - `reports/18-cataclysm-dda/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_map_perf_data.md`
  - `reports/19-citybound/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_traffic_planning_actor.md`
  - `reports/20-powder-toy/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_physics_air_threads.md`
  - `reports/23-thrive/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_autoevo_ecology.md`
  - `reports/24-alien/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_gpu_kernels_evolution.md`
  - `reports/27-neighborly/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_social_events_story.md`、`DEEP_DIVE_code_review.md`
  - `reports/28-cultivation-world-sim/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`DEEP_DIVE_llm_worldsim_patterns.md`
  - `reports/33-zhulu-rebuild/`：`REPORT.md`（§2）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
  - `reports/35-dfhack/`：`REPORT.md`（§2/§4）、`SUMMARY.md`、`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`
- 蓝图基线参考：`从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:44,51`、`02-技术栈与架构.md:160-200`、`13-性能工程与基准.md:18-25,185-203`、`synthesis/blueprint/00-baseline-review.md`（C-11、GAP-08/13）、`synthesis/blueprint/SHARED_CONTEXT.md`（A-03、Q6）。
- 本专题未拆分额外 part/appendix；若后续把 P1–P8 扩为独立 `05-*.appendix.md`，将追加登记至 `synthesis/themes/EXTRA_INDEX.md`。
