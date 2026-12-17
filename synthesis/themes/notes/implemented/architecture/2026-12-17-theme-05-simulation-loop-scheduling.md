# Agent Note: 专题 05 推荐技术路线：固定步长分层时间轴、分频注册表与时间轮命令队列

Status: implemented

## Problem

《新世界盒》已锁定 1024² 瓦片默认图、1 格 = 4 米、10 tick/s、400 tick/年、`DAY_TICKS=240`、单步 P95 ≤ 4 ms、单线程确定性模拟内核与无引擎依赖的 Rust crate（`00-总纲要.md:44,51`、`02-技术栈与架构.md:160-200`、`13-性能工程与基准.md:18-25`、`synthesis/blueprint/SHARED_CONTEXT.md` §1）。但调研项目群在时间模型上高度分裂：`06-rim-rs` 用 60Hz 固定步 + 哈希错峰；`01-ashfolk` 用 10Hz + 双时钟 + 多跑刻；`14-space-station-14` 用 30Hz 累加器 + 毫秒预算 + 跨帧状态机；`13-widelands` 把全部延迟工作收敛到 65536 桶时间轮；`03-worlds` 完全事件驱动、无事件跳日期；`27-neighborly`/`28-cultivation-world-sim` 月步进；`23-thrive`/`16-veloren`/`12-mindustry`/`08-dwarfcorp` 用放大 dt 的方式变速。基线审查同时指出两个悬而未决的问题：分频周期散落在 04/06/08/13 章、没有唯一“分频注册表”（C-11）；13 章要求“远区积分推进 + 激活补结”，但缺形式化定义（GAP-13）。需要一套能同时满足“可回放/确定、能撑 1024²–2048²、可 Mod 插入系统、可暂停/加速/离屏”的调度架构。

## Decision

**采用“单线程固定步长分层时间轴”：微层 10Hz 逐刻、中层 tick 边界分频、宏层 40/400 刻批量或受控跳期；倍速只多跑逻辑刻、绝不放缩 dt；所有延迟工作进时间轮；重系统用毫秒预算跨帧续跑；离屏层用聚合代理与稳定 ID 提升/降级，LOD 只由持久模拟状态决定。** 具体决策：

1. **唯一时间配置（`wb_core::time` / `TimeConfig`）**：`TICK_HZ=10`、`TICK_MS=100`、`DAY_TICKS=240`（仅光照/HUD 日）、`YEAR_TICKS=400`（季节/生日/收成）、月 = 40 刻（0.1 年，共 10 月/年）、速度档 `[1,2,4,8,16]`（可扩）、`MAX_TICKS_PER_ADVANCE=40`、`MAX_WALL_MS_PER_ADVANCE=250`、`BACKLOG_CLAMP=1` 刻。对齐 `00-总纲要.md:44,51`；参考 `01-ashfolk:src/simulation/simulation.ts:45-46`、`06-rim-rs:crates/rimworld_app/src/main.rs:147-152`。
2. **固定步双时钟主推进**：世界钟步长恒为 100 ms；`speed` 只乘进 `tick_backlog`，每批最多 40 刻并把余量钳到 1 刻，返回 `achieved_speed` 如实显示（`01-ashfolk:src/simulation/simulation.ts:578-659`、`04-songs-of-foss:sote/game/scenes/game.lua:479-485`）。墙钟任务（笔刷、水位重算、观察性延时）与游戏钟任务（火、生态、部落、经济、灾害）分通道；暂停时世界钟停、墙钟按显式标志决定（`01-ashfolk:docs/plan.md` Determinism 节；`23-thrive` 固定逻辑步 + 可变表现帧）。
3. **命令队列 + 时间戳**：视图只发 `Command{seq, tick, kind}`，经 mpsc 进入模拟线程；模拟侧按 seq 去重并校验，非法命令只告警；暂停/改倍速/放神力也是带时间戳命令，按命令时刻切分区间后应用（`01-ashfolk:src/simulation/simulation.ts:578-614`、`06-rim-rs:crates/rimworld_sim/src/sim.rs:654-682`、`13-widelands:src/commands/cmd_queue.h:53-73`）。
4. **系统阶段表**：沿用蓝图 02 §4 的九阶段顺序（命令→环境→感知→规划→裁决→移动/保管→周期结算→事件→发布）；阶段在单一有序表中声明 `reads/writes` 与显式 before/after，DEBUG 构建启动期断言冲突即报错，发布构建零成本；不引入运行时拓扑调度器（`02-gaia-maker:src/planet/mod.rs:135-151`、`17-project-alice:src/gamestate/system_state.cpp:4937-5570` 为正面范式；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244,283` 仅在 Mod 插入系统时启用）。
5. **分频注册表（解决 C-11）**：新建 `data/freq.ron`（`wb_data`），每条 `{id, period_ticks, phase_fn, stage, source, notes}`；相位 = `hash(world_seed, system_id, stable_id) % period`，改动即改 `data_hash`。基线表：移动/火/水/战斗 1；感知 2–4；生态 4；家庭 8；聚落 16；政权/经济 40（0.1 年）；季节 100；年 400。相位禁止运行时 `rand()`，禁止直接 `entity_id % period` 以防连续 ID 成批同刻触发；参考 `06-rim-rs:crates/rimworld_sim/src/hash.rs:8-39`、`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,129`、`19-citybound:cb_simulation/src/transport/microtraffic/mod.rs:254-255`、`24-alien:source/Data/EngineConstants.h:21,30` 与 `13-性能工程与基准.md:185-203`。
6. **时间轮**：4096 桶（2^12，400 刻/年下覆盖 10.24 年）+ 溢出最小堆；绝对到期 tick；同刻按 `(category, serial)` 排序（非逻辑 < 逻辑 < 玩家命令）；`CmdId{due_tick, serial}` 做取消/合并；自动存档、经济再平衡、延迟后果、Buff 到期、定时事件全都入轮；桶宽/回绕/序列号进存档（`13-widelands:src/commands/cmd_queue.h:28-73`、`cmd_queue.cc:73-129`、`07-keeperrl:time_queue.h:49-74`、`time_queue.cpp:195-232`、`13-widelands:src/economy/economy.cc:1370-1375` 的代号合并）。
7. **周期定时器**：实体级周期用绝对时间戳 `NextUpdate += Interval`，初始化 `CurTime + Interval`，暂停/读档用自动平移与相对时间序列化；禁止 `Accumulator += frameTime`（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-505`、`14-space-station-14` 的 `[AutoPausedField]`/`TimeOffsetSerializer`）。自动保存排为固定世界刻的时间轮命令，不按帧触发（反面：`13-widelands:src/logic/game.cc:883-886`）。
8. **活跃集 + 预算续跑**：一切慢系统先分频与错峰；只遍历活跃/脏项（`01-ashfolk:src/world/cell-set.ts:1-87`、`src/simulation/nature/surface.ts:8-24`）。地图线性重系统（大气扩散、年度结算、流场）用毫秒预算状态机与游标续跑：单步 4 ms 上限，每 30 项查一次耗时，超时存游标下 tick 继续（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:24,620-700`、`Content.Shared/CCVar/CCVars.Atmos.cs:123,129`、`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:73,99-100`）。预算只保护模拟线程，I/O 必须离帧。
9. **离屏/宏观层**：持久表 `rtsim` 存聚合代理（区域/聚落摘要 + 突出个体），四态 `Loaded/Settled/Periphery/Aggregated`；区块/分区加载时提升为个体、卸载时降级回聚合，稳定 ID 跨模式不变；提升/降级只由持久状态触发，**不由镜头触发**（蓝图铁律 1；`16-veloren:server/src/rtsim/tick.rs:521-537,653-670`、`server/src/lib.rs:979-1042`、`03-worlds` `CellGroup` 聚合、`18-cataclysm-dda` 尸潮代理）。宏观层可按 40/400 刻分频相位错峰（月结 `slot=hash(region_id)%40`）或对 `Aggregated` 区域做受控跳期；跳期必须满足 `TICK_TRIGGERS` 保护表 + 全计数器补偿 + “跳过 vs 逐刻”等价性测试（`35-dfhack:plugins/timestream.cpp:100-135,731-755`、`03-worlds:Assets/Scripts/WorldEngine/World.cs:1347-1496`、`04-songs-of-foss:sote/game/entities/world.lua:137-148`）。默认首版关闭跳期。
10. **确定性纪律**：固定阶段顺序；随机只来自 `hash(world_seed, SystemId, EntityId, tick, salt)`；浮点只用于表现/连续量，裁决用整数/定点；平局按稳定 ID 排序；每 40/400 刻计算状态哈希，命令日志 + 固定种子 2000 刻双跑（`--threads 1/8`）必须一致（蓝图 02 §5、`17-project-alice` `get_save_checksum`、`13-widelands` MD5/`.wse`、`14-space-station-14` 四阶段 tick）。
11. **并行边界**：核心规则单线程；仅感知/规划等“只读计算→私有缓冲”阶段可 rayon；所有写回在串行裁决/提交阶段按 `(tick, phase, priority, 稳定ID)` 合并；后台作业（寻路/流场/AI 规划）用独立限流池，完成后发布只读副本，主线程在提交阶段应用（`16-veloren:common/src/slowjob.rs:10,48,129-137`、`12-mindustry:core/src/mindustry/ai/Pathfinder.java:500-548` 的 `completeWeights` 正确部分、`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:26` 的 `JobQueue(0.004)`）。
12. **开局预热/双账本**：`Prewarm` 固定 N 刻（参考 `02-gaia-maker:src/planet/new.rs:81-117`、`17-project-alice` `presimulate` 730 天），必须用同一确定性 RNG、不依赖渲染/墙钟，预热参数入档；后台演化与局内玩法分两本账（`gameplay` + `external_effects`），下一轮合并，避免玩家行为直接打乱后台计算（`23-thrive` AutoEvo 双账本思路）。

**适用边界**：适用于 512²–2048² 瓦片、10–40 个手写系统、10Hz 规则刻、单机与“单权威主机 + 镜像”多人预留的上帝沙盒；不适用于 60Hz 殖民地微模拟（`06-rim-rs` 场景）、百万粒子的 GPU 模拟（`24-alien`）或纯离线生成器（`25`/`26`）。若未来规则需要 20Hz，只需改 `TimeConfig` 并重跑基准，不改架构。

**与相邻专题的接口**：元素/流体层（专题 03）吃“每 tick 或活跃块分频”的预算；AI/工作（专题 06）吃“分频注册表 + 时间轮 + 后台 JobQueue”；存档（专题 12）存 `TimeConfig`、时间轮桶/序列号、`NextUpdate` 相对时间、跳期补偿账本；联机（专题 14）把“命令队列 + 确定性哈希”升级为锁步，或退化为单权威状态同步。

## Alternatives considered

**备选 1：随帧放大 dt / TimeScale（`23-thrive`、`16-veloren`、`12-mindustry`、`08-dwarfcorp`、`13-widelands` 的帧时间推进）。**
最强论据：实现最省事，连续物理天然按 dt 积分，无需追帧与批上限；`23-thrive` 固定 1/60 下限并以 0.2 s 截断，实际表现稳定；`16-veloren` 一个 `TimeScale` 资源让所有系统无感；`12-mindustry` 直接挂在渲染帧上，代码最短。否定理由：① 离散语义失真——概率门、寻路阈值、`tick%N` 分频都会随倍速/帧率改变速率（`16-veloren` 源码注释明确指出 `tick%N` 分频不受 `TimeScale` 影响）；② `23-thrive` 自承高倍速时 `missedUpdates` 并打印“World time scale is higher than we have processing power for”；③ `12-mindustry` 的 `EntityGroup.fixedUpdate` 全仓未调用，说明可变 delta 下补固定步只是权宜；④ `08-dwarfcorp` 的 `WorldTime.cs:71` 用 `.Milliseconds` 取 0–999 毫秒余数，导致世界时钟几乎不前进（已核验源码行）；⑤ 无法支撑回放/联机预留。因此只允许用于纯表现（动画/粒子/相机/背景），规则层禁止。

**备选 2：全事件驱动 + 无事件跳日期（`03-worlds` 式）。**
最强论据：`03-worlds` 只存 `CurrentDate`，未来工作排入 `BinaryTree<long, WorldEvent>`，无事件直接跳到下一事件日；`CellGroup.CalculateNextUpdateDate` 让单格更新跨度在 5 年～约 16 万年自适应（`03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:13-18,2265-2391`、`World.cs:1347-1496`），CPU 成本与时间跨度解耦，据称可到 1000 年/秒。否定理由：① 只适用于每格一个聚合格、无个体对象、无逐刻网格规则的纯历史模拟；本作有 1024² 网格 + 元素 + 数百具名个体，玩家会观察逐刻变化；② 1000 年/秒未实测（Q1 仍为推断）；③ 跳期会跳过“有副作用的时间点”，`35-dfhack` 的 `timestream` 必须维护质数触发表、生日触发器并逐个调整单位/活动/建筑/物品计数器才能不丢事件（`plugins/timestream.cpp:100-135,731-755`），在自研中若没有完整计数器清单就会漏结算；④ 回放/联机同步困难。故只把“自适应更新跨度 + 受控跳期”保留为宏层可选优化（Nice），默认关闭。

**备选 3：每 tick 全量扫描 + 单一全局 `priority_queue` 做时间队列（朴素实现 / `13-widelands` 旧实现）。**
最强论据：无需活跃集、分频表、相位哈希与时间轮，逻辑最直观、绝不会漏结算；全局堆天然按到期时刻精确排序。否定理由：① `13-widelands` 源码注释记录旧全局堆“在大游戏里被证明是性能瓶颈”，改为 65536 分桶后对时间近乎 O(1) 访问（`src/commands/cmd_queue.h:30-46`）；② `01-ashfolk` 作者自述 10Hz 下全图扫 40 万格不可行（`docs/plan.md:48-79`）；③ 本作单步预算 4 ms、默认 1024²，若每刻全量扫网格/实体/待办，10× 以上倍速不可能。故必须“活跃集 + 分频 + 错峰 + 时间轮”。

**备选 4：60Hz 固定步 + 相机/关注度 LOD（`06-rim-rs` 式）或每实体一 Actor（`19-citybound` 式）。**
最强论据：60Hz 让移动/近战/需求最顺滑；`06-rim-rs` 用稳定 `id_number` 哈希错峰把 60/150/200/250/600/2000 周期摊平（`hash.rs:8-39`、`sim.rs:1356-1460`），并由相机 `update_rate` 在视野内 1–5、视野外 15 刻（`camera.rs:16,72-89`），在殖民地小队规模下简单有效；`19-citybound` 的 Actor + 睡眠者有序表把家庭/出行/车辆的异步关系表达得很干净（`cb_time/src/actors/mod.rs:17-67`）。否定理由：① 60Hz × 1024² 网格 + 元素不划算，蓝图锁定 10Hz/4ms；② 相机 LOD 与“镜头不改变模拟”铁律冲突（`00-baseline-review.md` GAP-08），规则 LOD 必须由持久分区状态决定；③ Citybound 自承单线程、无并行、`global_broadcast` 无空间过滤、每车道一 Actor 被否，车辆实际用值数组聚合（`19` SUMMARY 避坑）；④ 每格 ECS 已被 `02-gaia-maker` 否决方案与共享上下文冷层注册表否定。故取 10Hz 内核 + 状态 LOD + 聚合，不采用 60Hz 全量或每实体 Actor。

## Consequences

**收益**
- 一套 `TimeConfig` + 分频注册表统一 00/02/04/06/08/13 各章的时间口径，消除 C-11 的周期冲突；周期/相位进 `data_hash`，旧档与新规则不会混跑。
- 倍速=多跑刻 + 批上限 + 欠账钳制，保证 16×/100× 下离散语义不变、卡顿不雪崩，HUD 可如实显示实测倍率。
- 命令队列 + 时间轮 + 固定阶段 + 哈希 + 命令日志，使“回放、调试、联机预留、Mod 插入系统”共用同一条时间线；启动期依赖断言把隐式顺序风险降到最低。
- 活跃集 + 预算续跑 + 离屏聚合给出 1024²→2048² 的扩展路径，且不违背“镜头不改变模拟”。
- 明确禁止 5 类反模式（用帧间隔驱动规则/存读档、放大 dt 当倍速、每 tick 全量扫描、`sleep` 协程、定时器累加 frameTime），可直接作为评审检查表。

**代价与已知上限**
- 单线程固定步内核的性能上限受“活跃块数 × 系统数”约束：在 1024²/2000 具名/P95 ≤ 4 ms 目标下可达成，但 2048² 或全图 AOE/年度全量结算必须依赖分频、预算续跑与聚合层；`[推断]` 未实测前不承诺 100× 稳定。
- 错峰相位让“本 tick 读到的邻值”最多陈旧 `period-1` 刻（`19-citybound` 同样代价），需要规则作者接受近似或用事件唤醒。
- 时间轮 4096 桶若最大延迟超过 10.24 年要走溢出堆；回绕与溢出状态必须进存档（专题 12）。
- 预算续跑引入跨帧游标与可序列化状态，调试复杂度上升；游标错位会造成重复/漏处理，必须用 golden 测试。
- 离屏聚合必然丢个体差异，英雄/君主等“可查一生”的角色须显式列为突出个体并单独模拟；提升/降级需要守恒断言，否则会出现人口/资源凭空增减。
- 跳期与预热均为不透明时间操作：若不做“逐刻等价性测试”和版本入档，会重复 `03-worlds` 的“1000 年/秒未验证”和 `16-veloren` 的“版本不符清空 rtsim”问题。

**触发重访的信号**
- 基准显示 1024² 默认档单步 P95 > 4 ms 或活跃块/系统占比 > 30% → 加码分频、预算续跑或把某系统迁到后台只读作业（Nice）。
- 需要 20Hz 以上规则（如即时战斗细节）→ 评估 `TimeConfig` 升频或引入局部子步，不改变“倍速=多跑刻”。
- 多人立项且要求锁步 → 复核命令队列/序列号/时间轮存档是否已完整；否则转“单权威模拟端 + 事件镜像 + 按需增量快照”。
- 玩家反馈“离开视野后世界变化不合理/回来时突变” → 先检查提升/降级闸门与聚合守恒；再考虑把某区域改为持续逐刻。
- 若出现“同一事件被两条机制计时”（如年结既在阶段表又在时间轮） → 立即收敛到时间轮/分频注册表二选一，并在阶段表注释登记唯一归属。
