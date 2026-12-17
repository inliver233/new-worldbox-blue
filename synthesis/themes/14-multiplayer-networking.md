# 专题 14：多人、联机与网络同步

> 专题定位：为《新世界盒》在“确定性单机内核”之上选择联机同步范式（锁步 vs 状态同步 vs 权威主机镜像 vs 预测回滚）、定死命令/意图/快照/校验和/断线重连协议，并给出 P0–P3 分级落地路线与接口草案。 | 核心相关项目：12-mindustry、14-space-station-14、13-widelands、16-veloren、34-worldbox-multiplayer、19-citybound、17-project-alice、05-stella-dei、21-sandspiel、01-ashfolk、15-ss14-docs | 置信度：高（回查 20+ 份 REPORT/DEEP_DIVE；50 余条源码锚点回读 `repos/` 核验）

## 一句话结论

单机先做固定步长 + 命令日志 + 状态校验和的确定性内核；联机首选主机排序确定性锁步；断线/中途加入用存档快照 + 切换标记 + 缓冲重放 + Epoch 门控；状态同步与预测回滚仅作备选。

## 执行摘要（≤600 字）

项目群在“多人/联机”上给出四类成熟范式：① **确定性锁步**——`13-widelands`（主机给玩家命令赋 `duetime = committed+1` 广播并本地入队、`logic_rand()` 写同步流、`SyncWrapper` 32 段 MD5、每 1000 ms 同步报告、失配写 `.wse` 并暂停、回放 `.wry` = 初始存档+RNG+命令流+200 ms 哈希）与 `17-project-alice`（命令总线 lockstep、`get_mp_state_checksum` blake2b、失配写 OOS dump、滞后 30 天减速/90 天踢出）；② **服务端权威状态同步**——`12-mindustry`（200 ms 实体快照 ≤800 字节 UDP、`@SyncField` 生成 `_TARGET_/_LAST_` 与 `alpha=min(dt/spacing,2)` 插值、客户端 66 ms 上报位置并按 `maxMove=elapsed/1000*60*maxSpeed*1.1` 校验）、`14-space-station-14`（`Dirty` 脏组件 + PVS 25×25/16 瓦片/50-200-250 预算 + 预测回滚）、`16-veloren`（QUIC + 512×512 Region + 7 档距离降频 + `InterpBuffer` 插值）；③ **权威主机镜像**——`34-worldbox-multiplayer`（King 单写者、Server 只路由、Follower 逐入口拦截写操作、事件+分档差分+30 s 对账、`SnapshotMark`+独立通道 48 KiB 分块+50,000 条缓冲+120 s 超时+`Epoch` 门控、晋升自愈）；④ **回合式 Actor 网络**——`19-citybound`（kay 回合/批消息，无预测与权威纠正）。

共识：**单机确定性（固定步长、无状态/命名随机流、命令对象、状态校验和、命令日志回放）是联机地基**；锁步只同步“命令与外部输入”，带宽与实体数解耦；状态同步必须配脏标记、字段增量、PVS/距离降频与插值；任何快照切换都必须“切换标记 + 缓冲 + 加载后重放 + epoch 门控”。最大分歧是 **G03：锁步 vs 状态同步 vs 权威主机镜像 vs 预测回滚**（以及随机同步方式、失步处置、重连是否整世界重载、权威放在哪一端）。

裁决建议：**P0–P1 只做单机确定性；P2 上线“主机排序的确定性合作锁步”（2–8 人，`commit_tick=host_tick+D`，D=2 tick），断线/中途加入走 `wb_save` 快照 cut-over；状态同步与权威主机镜像作为 Mod 非确定性/观战/大观众时的备选；不做 P2P 与预测回滚。** 对《新世界盒》的首要行动：给 `Command` 增加 `seq/commit_tick/issuer` 与 `IntentEnvelope`、实现分部件 `world_hash` + `SyncRing` + `.wbd` 证据包、把快照协议建在现有存档九步读档之上，并让 `net.enabled` 在 P0–P1 恒为 `false`。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 12-mindustry | 服务端权威快照、输入校验、字段插值、revision 迁移、流式握手 | 强 | `12-mindustry:core/src/mindustry/core/NetServer.java:40,849-851,1130-1151`；`NetClient.java:523-557,630-633`；`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231` | 200 ms 实体快照 ≤800 B 切片走 UDP；`maxMove=elapsed/1000*60*maxSpeed*1.1`；作者注释承认种子同步“far from a guarantee”——不是锁步 |
| 13-widelands | 主机定序、时间轮、syncstream/MD5、回放 `.wry`、弹性时间 | 强 | `13-widelands:src/network/gamehost.cc:706-721,2105-2180`；`src/logic/game.h:67-107,475-508`；`src/commands/cmd_queue.h:28-46`；`src/network/network_protocol.h:30,38,48,55` | 主机 `duetime=committed+1` 广播并本地入队；`logic_rand()` 每消耗写 `kRandom`；32 段摘要 MD5；`SYNCREPORT_INTERVAL=1000`；失配 `.wse`+暂停+断连；回放=初始存档+RNG+命令流+200 ms 哈希 |
| 14-space-station-14 | 脏组件、预测/回滚、PVS、输入队列 | 强 | `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`；`RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-448`；`RobustToolbox/Robust.Shared/CVars.cs:287-300`；`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:200-206` | `Dirty(uid,comp)` 驱动增量；`PredictTicks`/`ResetPredictedEntities` 回滚被预测改过的组件；PVS 视野 25/优先 32.5/16 瓦片/50-200-250 预算/20 tick 脏缓冲 |
| 15-ss14-docs | 预测规范与陷阱、时间戳周期更新、网络事件权限 | 强（文档） | `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:15-40,433,543`；15-ss14-docs:src/en/robust-toolbox/ecs.md:313-439 | 预测=“回卷-应用状态-重放输入”；`IsFirstTimePredicted`/`ApplyingState` 守卫；每 tick `Dirty` 会毁性能；共享随机必须按 `NetEntity+tick` 预测 |
| 16-veloren | 服务端权威、Region 订阅、距离分档降频、插值 | 强 | `16-veloren:server/src/sys/entity_sync.rs:246-298`；`common/src/region.rs:51-80`；`common/net/src/sync/interpolation.rs:11-71` | 512×512 Region；距离 24/64/120/200/300/500 分 1/2/3/6/8/16/32 帧；`(tick+entity.id())` 错峰；`InterpBuffer` 4 槽插值 |
| 34-worldbox-multiplayer | 权威主机镜像、三层同步、快照 cut-over、Epoch、晋升自愈 | 强 | `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`；`src/Client/Mirror/MirrorManager.cs:155-160,812-830,930-938,2240-2246,2310-2322,2429-2448`；`src/Shared/Protocol/Packets.cs:267-280`；`NetProtocol.cs:15-36`；`GameHooks.cs:680-704,786-800` | 服务端只路由：King→全员、非 King→仅 King；事件+100/500/1000 ms 分档+30 s 对账；快照独立 channel 1、48 KiB/块、缓冲 50,000、超时 120 s；`Epoch` 不匹配丢弃；`PeriodicSnapshotSeconds=0` |
| 17-project-alice | 命令总线 lockstep、三套校验和、OOS dump、无头仿真 | 强 | `17-project-alice:src/gamestate/commands.cpp:6118-6166`；`src/gamestate/system_state.cpp:5592-5628`；`src/network/network_containers.hpp:50-70` | `advance_tick`/`execute_advance_tick` 后比对 `get_mp_state_checksum()`（blake2b）；失配 `debug_save_oos_dump`；滞后 30 天减速/90 天踢出、掉线 AI 接管 |
| 19-citybound | kay 回合网络、KnownState 增量、内容哈希原型 ID | 中 | `19-citybound:cb_planning/src/lib.rs:146-160,489-500,632-644`；`cb_browser_ui/src/lib.rs:40-70` | kay 以 turn 为单位收发/批消息；无预测回滚/权威纠正；`KnownHistoryState`/`update_for` 只做前缀 diff；`PrototypeID::from_influences` 内容哈希 |
| 05-stella-dei | 分块并行写-写竞争、时间尺度与实际耗时耦合 | 中（反例） | `05-stella-dei:src/simulation/planet.zig:789-793,1371-1375,1432-1436`；`src/states/play.zig:694-698` | `newTemp[邻居] +=` 等读改写无同步→非确定；`gameTime += updateTime * timeScale` 与实际耗时耦合 |
| 21-sandspiel | 无种子随机、写戳、存档不存 RNG/风 | 中（反例） | `21-sandspiel:crate/src/lib.rs:28-44,104-107,180-186,201-208` | `Cell::new` 调 `Math::random()` 破坏固定种子；存档/撤销不保存 `winds/burns/rng/generation` |
| 01-ashfolk | Worker 命令批、确定性边界、路线图锁步设想 | 中 | `01-ashfolk:src/workers/simulation-worker-api.ts:20-25`；`src/simulation/simulation.ts:45-46`；`docs/plan.md:126-148` | 确定性仅“同一 V8 内”；按系统命名流 + `hash(seed,tick,cell,rule)`；联机仅在 roadmap 的“Later: lockstep”设想 |
| 02-gaia-maker | 非固定步长反例、双缓冲并行 | 中（反例） | `02-gaia-maker:src/manage_planet.rs:75-85,158-168` | `FixedUpdate` 里用 `Time<Real>` 自门控，步长不固定，不可作为联机内核 |
| 03-worlds | 局部确定性 RNG、事件驱动时间 | 中 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-975`；`RngOffsets.cs:1-48` | `GetLocalRandomInt(date, queryOffset, max)` 用 `hash(Seed, lon, lat, dateFactor, offset)`，与遍历顺序无关 |
| 04-songs-of-foss | README 声称多人/失步检测但代码不存在 | 弱（反例） | `04-songs-of-foss:README.md:24-30`；`sote/game/entities/world.lua:137-150,770-775` | 多人已放弃（ENet 不再维护）；“多人校验/失步检测”查无实现；存档不含 RNG 状态 |
| 06-rim-rs | 单线程确定性约束、哈希错峰、存档指纹 | 中 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:654,729`；`src/sim/save.rs:40-46`；`src/hash.rs:1-20` | 单逻辑线程、`BTreeMap` 防迭代序影响、唯一 `Rand`；哈希错峰 `hash_offset(id)`；`SAVE_VERSION` 无迁移 |
| 07-keeperrl | 全局随机按 `time(nullptr)` 播种 | 中（反例） | `07-keeperrl:main.cpp:352-356`；`util.h:885-890` | 全局 `RandomGen Random` 不入档、不可复现；时间队列整数分桶可借鉴 |
| 08-dwarfcorp | 用 `ElapsedGameTime.Milliseconds` 推进世界钟 | 中（反例） | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:65-76` | 只取毫秒余数、按帧推进，联机/回放不可用 |
| 09-goblin-camp | `srand(time(0))`、抽样随机 | 中（反例） | `09-goblin-camp:Source/Util/Game.cpp:690-700` | 全局 C `rand()` 播种时间；水 1/50 抽样、火 1/10 概率，不可复现 |
| 20-powder-toy | 快照含 RNG、差分撤销、OPS1 存档 | 强（单机基准） | `20-powder-toy:src/simulation/Snapshot.h:13-50`；`src/simulation/SnapshotDelta.cpp:5-30`；`src/common/tpt-rand.cpp:10-24` | `Snapshot` 含 `FrameCount/RngState`；`SnapshotDelta` 双向差分；确定性单线程 + RNG 入快照是可回放基准 |
| 22-sands-of-rust | GPU 块 CA 与 CPU 参考实现漂移 | 弱（旁证） | `22-sands-of-rust:shaders/compute.frag:46-70`；`src/field.rs:40-61` | GPU 4 相位 vs CPU 2 相位（`time_step % 2`）已漂移——状态难存档/难确定 |
| 23-thrive | 双时钟固定步长、Auto-Evo 非确定 | 中 | `23-thrive:src/general/base_stage/WorldSimulation.cs:183-200`；`src/auto-evo/AutoEvoRun.cs:57-62` | 固定逻辑步 + 可变表现帧；Auto-Evo 明确“显式种子不保证整体结果一致” |
| 24-alien | 主机 `rand()` 随机表、稳定 ID | 中（反例） | `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-132` | 随机表来自主机 `rand()` + GPU 原子游标，两次运行不同；`Object::id` 原子单调 |
| 28-cultivation-world-sim | 无种子/无回放、SQLite 事件 | 弱（反例） | `reports/28-cultivation-world-sim/REPORT.md:500`（`world.py:66`） | 无确定性回放：全局 `random` 未固定、LLM 非确定；`playthrough_id` 只区分单局 |
| 29-phos | 延迟后果队列、无测试 | 弱（旁证） | `29-phos:backend/app/services/game_engine.py:745-772` | `PendingConsequence` 到期转世界事件——可迁移到“延迟后果”，但无网络层 |
| 33-zhulu-rebuild | 无状态确定性骰、快照 v5 原子写 | 中 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`；`Scripts/Persistence/ZhuluSaveCore.cs:55-242` | FNV-1a + 年份 + 盐的确定性骰（不可 SL 重掷）；快照分区+`world_id`+`.tmp`/`File.Replace`+3 代备份 |
| 35-dfhack | 协作式暂停点、轮询事件、增量哈希 | 中（旁证） | `35-dfhack:library/include/Core.h:468-500`；`library/Core.cpp:1660-1666` | 模拟线程帧末 `CoreWakeup.wait(toolCount==0)` 让路，外部线程 `CoreSuspender` 批量进入——可作“网络/编辑器请求在固定暂停点串行化”的类比 |
| 36-df-structures | 每类单调 `*_next_id`、16×16 块 | 中（旁证） | `36-df-structures:df.game_v.xml:284-292` | 每类全局单调 ID 供跨端/跨存档稳定引用；`region_headerst.last_id` 读档 max+1 |
| 32-worldbox-mcp | 主线程有界调度器、阻塞 I/O 离帧 | 中（旁证） | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40` | 排队 deadline 不是看门狗；主线程阻塞 I/O 会冻结游戏，网络/文件 I/O 必须留在池线程 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。

**C1（单机确定性是联机地基）** 结论：先有“固定步长 + 显式/无状态随机 + 命令对象 + 状态校验和 + 命令日志回放”，才谈联机。
- 机制：`13-widelands` 逻辑线程 50 ms + 唯一时间轮 `CmdQueue`（65536 桶，按 `duetime/category/serial` 排序），所有玩家命令入队并写同步流（`13-widelands:src/commands/cmd_queue.h:28-46`）；`17-project-alice` 单线程固定顺序 `single_game_tick()` + 三套 checksum（`17-project-alice:src/gamestate/system_state.cpp:5592-5628`）；`20-powder-toy` 单线程固定顺序且 `Snapshot` 含 `FrameCount/RngState`（`20-powder-toy:src/simulation/Snapshot.h:13-50`）；`01-ashfolk` 固定 10 Hz tick + 带时间戳命令批（`01-ashfolk:src/simulation/simulation.ts:45-46`、`src/workers/simulation-worker-api.ts:20-25`）。
- 为什么：锁步、回放、撤销、双实例对拍共用同一套“同输入同输出”契约；任何墙钟、全局 RNG、无序容器、浮点不一致都会在联机时变成线上失步。
- 代价：单线程/固定顺序限制并行与吞吐；要放弃一部分“随手调用 `rand()`/`time()`”的便利（`07-keeperrl:main.cpp:352-356`、`09-goblin-camp:Source/Util/Game.cpp:690-700` 是反面）。
- 适用条件：所有要回放、撤销、联机、可复现 Bug 的模拟内核；纯表现层（粒子、动画、音效）不受此约束。

**C2（外部输入先成为命令/意图，由唯一排序者定序）** 结论：客户端只发“意图（Intent）”，排序者（主机/专用服）校验后赋全局 `seq` 与 `commit_tick` 并广播“命令（Command）”。
- 机制：`13-widelands` `GameHost::do_send_player_command` 取 `duetime = committed_networktime + 1`，广播 `NETCMD_PLAYERCOMMAND` 同时本地 `enqueue_command`，客户端只等回显不入本地队（`13-widelands:src/network/gamehost.cc:706-721`）；`34-worldbox-multiplayer` 服务端 `OnMirror`：King 的消息 fan-out 给其他人，非 King 的消息只转给 King（`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`），Follower 的上帝能力只发意图（`MirrorManager.cs:313-353,951-954`）。
- 为什么：单写者全序消解冲突，各端命令序列逐字节一致；防止多客户端各自改世界分叉。
- 代价：操作延迟 ≈ RTT + `D` tick；排序者成为单点与作弊面（需权限/限速/合法性校验）。
- 适用条件：所有合作/对抗联机；单机可把排序者设为本地 `Local`（同一代码路径）。

**C3（锁步只同步命令与外部输入，状态靠重算）** 结论：锁步下世界状态（地形、名册、经济、历史）不传输，带宽与实体数解耦；只传命令、会话控制与哈希报告。
- 机制：Widelands 的同步流只记录 `kRunQueue/kRandom/kCmdAct/kBattle/...` 等确定性事件（`13-widelands:src/logic/game.h:67-107`）；回放 `.wry` = 初始存档 + RNG 状态 + 玩家命令流（`reports/13-widelands/REPORT.md:495-525`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.2 明确“锁步下同步的只有命令与外部输入”。
- 为什么：1024² 世界 + 数万实体的状态同步需要 PVS/分档/预算（SS14/Veloren 级工程），而命令带宽与实体数几乎无关。
- 代价：确定性成为 Mod/脚本硬约束；中途加入必须快照；各端都有完整世界，无法防“改内存看全图”。
- 适用条件：输入少、模拟确定、对带宽敏感、单机回放同构（上帝模拟的放灾难/画地形/调时间正属此类）。

**C4（主机排序锁步的 `commit_tick` 与稳定排序键）** 结论：同一 `commit_tick` 内的命令按固定键 `(issuer_rank, client_seq, kind_tag)` 稳定排序；`commit_tick = max(host_tick + D, min_commit_tick)`。
- 机制：Widelands 以 `duetime` 排序且主机赋 `cmdserial`（`13-widelands:src/network/gamehost.cc:710-721`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.3/§2.6 给出 `IntentEnvelope{client, client_seq, sent_tick, epoch, op}` 与 `Command{seq, commit_tick, issuer, kind}`，`D` 默认 2 tick。
- 为什么：客户端本地时钟/到达顺序不可信，只有排序者赋予的 `(commit_tick, seq)` 能在各端复现；`client_seq` 去重、`epoch` 拒绝旧连接。
- 代价：`D` 带来固定延迟；高倍速下 `D` tick 的墙钟时间变短（100× 时 2 tick=20 ms），命令按 tick 而非墙钟定时。
- 适用条件：2–8 人合作向、延迟 100–300 ms 可接受；竞技向需另加预测或改状态同步。

**C5（周期状态校验和 + 分部件哈希 + 事件环 + 证据包）** 结论：周期哈希比对 + 分部件定位 + 最近 N tick 事件环 + 落盘证据包，是失步可诊断的最低配置。
- 机制：Widelands `SyncWrapper` 32 段摘要环形缓冲求 MD5（`kExcerptSize=32`），主机每 `SYNCREPORT_INTERVAL=1000 ms` 发 `NETCMD_SYNCREQUEST`，各端回 `NETCMD_SYNCREPORT`，失配写 `.wss`/`.wse`（`13-widelands:src/network/gamehost.cc:2105-2180`、`src/network/network_protocol.h:38`）；Project Alice 失配写 OOS dump（`17-project-alice:src/gamestate/commands.cpp:6118-6166`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.4 给出 `PartsHash{tick, roster, fauna, custody, jobs, realms, terrain, rng}`、`SyncRing` 64 tick、`.wbd` 包与 `first_diff` 二分。
- 为什么：只报“不一致”无法定位；分部件先指出哪一栏，再按稳定 ID 二分首个不同行；事件环让离线回放复现事故现场。
- 代价：每 50 tick 只做轻量 `StateHash`/`PartsHash`（Δ 型/分部件增量）；全图 `world_hash` 仅在存档、回放检查点、失步诊断等低频点计算（默认每 400 tick 或命令驱动 `HashCadence`）——**禁止每 50 tick 全图 `world_hash`**（save-bench 实测 1024²≈23.2 ms、2048²≈93.7 ms，会致帧尖峰；R0 v0.3.1 `C-02/SYS-0086`、`C-03/TYPE-17`、M-08-2）；证据包体积与落盘时机需限制。
- 适用条件：所有锁步/回放；状态同步可用“分块内容哈希清单 + 实体 id 集 + 关键标量哈希”替代。

**C6（失步处置：默认只重同步失步端，全房暂停仅作调试）** 结论：失步端冻结并请求重同步，其他端继续；调试/赛事可配置全房暂停取证。
- 机制：Widelands 失配即广播 `INFO_DESYNC`、断连该客户端并 `networkspeed=0` 暂停（`13-widelands:src/network/gamehost.cc:2136-2180`）——这是“全房停”的旧范式；`34-worldbox-multiplayer` 的教训是任何整世界重载都破坏性大，作者把 `PeriodicSnapshotSeconds` 设为 0（`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.4 裁决默认只重同步失步端、`net.pause_on_desync=false`。
- 为什么：一次网络抖动不应中断全房；但取证模式下全停能保留一致的现场。
- 代价：需实现“单端快照 cut-over”；失步端恢复期间错过命令要缓冲。
- 适用条件：合作向默认；公开赛事/调试可开全停。

**C7（快照 cut-over 四件套：切换标记 + 缓冲 + 加载后重放 + Epoch 门控）** 结论：入房/重连/换世界时，先在同一可靠有序流发 `SnapshotMark{transferId, epoch}`，实时消息暂存；快照加载完成后按序重放，期间丢弃旧 epoch 消息。
- 机制：`34-worldbox-multiplayer` `_awaitTransferId` 非空期间只缓冲 `_postSnapshotBuffer`（上限 50,000），加载完重放（`MirrorManager.cs:812-830,878-910,2668-2693`）；`Epoch` 不匹配即丢弃、未加载前 `_appliedEpoch=0`（`Packets.cs:267-280`、`MirrorManager.cs:930-938`）；快照走独立 channel 1、48 KiB 分块、每帧最多 2 块（`NetProtocol.cs:15-36`）；超时 120 s（`MirrorManager.cs:812-830`）。
- 为什么：快照是“某一 tick 的世界”，快照期间仍在发生的变更不能丢也不能覆盖快照；独立通道避免大块阻塞实时流。
- 代价：需要两套 lane/流控与异步加载状态机；内存峰值（整快照字节 + 缓冲）。
- 适用条件：任何“中途加入/断线重连/换世界”；锁步与状态同步都需要。

**C8（快照 = 存档字节；读档校验通过后原子切换）** 结论：复用 `wb_save` 全量存档作为快照，经九步读档到临时世界，全部通过再 `mem::swap`；接收端校验 `total_bytes` 上限。
- 机制：`34-worldbox-multiplayer` 用游戏存档管线 `toZip()` 生成世界快照，Follower 整世界重载（`MirrorManager.cs:2657-2801`、`reports/34-worldbox-multiplayer/REPORT.md:127-134`）；`12-mindustry` 进服/`/sync` 都重发整份 `WorldStream`（`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §2.5-2.7）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.5 把 `wb_save::load` 九步与 `mem::swap` 作为快照加载，并补上 `total_bytes ≤ 512 MiB` 校验（34 未校验 `TotalBytes`）。
- 为什么：不为网络另养一套序列化；存档的版本迁移/内容指纹/校验逻辑直接复用。
- 代价：整世界重载有卡顿与内存峰值（34 的 `WorldSync.Load` 一次性分配 `TotalBytes`）；大世界需分块/增量或后台加载。
- 适用条件：P2 合作向的入房/重连；不做周期全量。

**C9（时间加速/暂停同步：倍速只改每实时秒 tick 数；控制权归排序者）** 结论：`Tick(u64)` 是世界唯一时钟；倍速/暂停/单步只有排序者（或主机）能发；慢端用弹性追赶或流控降速，不改变规则与哈希。
- 机制：Widelands `NetworkTime::think` 按 `latency/3` 或 `delta/8` 加速追赶、`receive` 一阶低通 `(7*latency+behind)/8`，`check_hung_clients` 对落后 >5×`CLIENT_TIMESTAMP_INTERVAL` 的端广播 `real_speed(0)` + `NETCMD_WAIT` 等齐（`13-widelands:src/network/network.cc`、`gamehost.cc:1952-2015`、`network_protocol.h:48,55`）；Project Alice 滞后 30 天减速、90 天踢出（`17-project-alice:src/network/network_containers.hpp:53-65`）；Mindustry 服务端权威、慢端本地插值（`NetClient.java` 的 `alpha` 上限 2）。
- 为什么：若各端各自倍速/暂停，`commit_tick` 对不齐；把“时间控制”做成命令即可在锁步下天然一致。
- 代价：弹性追赶会让慢端“跑得比实时快”，但必须不超过已确认的 `networktime`；高倍速时延迟手感变差。
- 适用条件：所有联机；单机本地为排序者时等价于现有暂停/倍速。

**C10（状态同步备选：脏组件 + 字段增量 + PVS/距离降频 + 插值）** 结论：一旦走状态同步（备选/观战/大观众/Mod 非确定），必须同时上脏标记、字段级增量、兴趣管理与客户端插值，否则带宽随实体数爆炸。
- 机制：SS14 `Dirty(uid,comp)` + `LastModifiedTick` + PVS 25×25/优先 32.5/16 瓦片/50-200-250 预算/20 tick 脏缓冲/ZSTD 3（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-448`、`CVars.cs:287-300`、`PvsSystem.cs:200-206`、`reports/14-space-station-14/REPORT.md:503-530,575-600`）；Mindustry 200 ms 实体快照 ≤800 B 切片 + `@SyncField` 生成 `_TARGET_/_LAST_` 与 `alpha=min(timeSinceUpdate/updateSpacing,2)` 的 lerp/slerp（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231`、`NetServer.java:40`）；Veloren 512×512 Region + 7 档距离分频 + `(tick+entity.id())` 错峰 + `InterpBuffer` 4 槽插值（`16-veloren:server/src/sys/entity_sync.rs:246-298`、`common/src/region.rs:51-80`、`common/net/src/sync/interpolation.rs:11-71`）。
- 为什么：上帝模拟的绝大多数时刻只有少量实体变化；变化量驱动成本，插值把 5–15 Hz 的更新抹平为连续运动。
- 代价：实体/组件必须可序列化；每 tick 无条件 `Dirty` 会毁掉性能（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433`）；兴趣管理是 SS14/Veloren 级大工程。
- 适用条件：仅当放弃确定性或 Mod 大量依赖非确定性时；或只做观战/回放投影。

**C11（预测回滚是动作游戏级复杂度，上帝模拟不采用）** 结论：P0–P2 不做客户端预测写入/回滚；本地只做笔刷/光标预览（不改 `World`）。
- 机制：SS14 预测 = 共享逻辑两端跑 + `_pendingInputs` 重放 + `ResetPredictedEntities` 回滚被预测改过的组件 + `ComponentHandleState` 幂等恢复；`predictionTarget = LastProcessedTick + TargetBufferSize + lagTickCount + PredictTickBias`（`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`、`reports/14-space-station-14/REPORT.md:517-560`、`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:15-40`）。
- 为什么：上帝操作是低频、全局、可等待的（放灾难、画地形、调时间），不需要逐帧预测；预测要求所有可预测状态可序列化且回滚幂等，成本与收益不成比例。
- 代价：放弃“零延迟本地执行”，操作体感延迟 ≈ RTT + D tick；用本地笔刷/光标预览缓解。
- 适用条件：P2 锁步；若未来做动作向子玩法，再单独立项。

**C12（权威主机镜像：单写者 + 意图/事件分离 + 逐写入口拦截 + 晋升自愈）** 结论：当模拟无法保证确定性（闭源/复杂/非确定脚本）时，用“一名玩家机跑唯一真实模拟 + 无状态中继 + 镜像端只读应用”。
- 机制：`34-worldbox-multiplayer` King 单权威、Server 只路由（`GameServer.cs:327-350`）；Follower 用 Prefix 逐一拦截 AI/伤害/死亡/地形/火/建造/统计等写入口（`GameHooks.cs:680-704`）；被动模拟只跑视觉子集（`GameHooks.cs:786-800`）；三层同步：事件 + 100 ms 动画/500 ms 年龄结构/1 s 体征+每 1 s 至多 60 个 actor 轮转补丁（`MirrorManager.cs:2240-2246,2310-2322,2429-2448`）+ 30 s 对账；晋升时 `RaiseIdCounters`、清脏 zone、重置 AI、清销毁队列（`reports/34-worldbox-multiplayer/SUMMARY.md`）。
- 为什么：绕开确定性难题，对闭源游戏“外挂式”可行；对自研的 Mod 非确定场景是兜底路线。
- 代价：带宽中–高；无服务端防作弊；Follower 只发意图等往返；晋升/主机迁移需完整清理清单。
- 适用条件：Mod 非确定房间（`state-sync only`）、观战/大观众、闭源宿主；自研默认不选。

**C13（存档/回放/联机共用同一条命令日志与快照）** 结论：回放 = 初始存档 + RNG 状态 + 命令日志；联机 = 同一命令日志 + 周期哈希；重连 = 同一存档字节。
- 机制：Widelands `.wry` v4 = 初始 `.wgf` 存档 + `rng().write_state` + `pkt_playercommand/pkt_syncreport/pkt_end`，每 200 ms 写同步哈希（`reports/13-widelands/REPORT.md:495-525`）；Project Alice `advance_tick` 命令与 checksum 共用命令队列（`17-project-alice:src/gamestate/commands.cpp:6118-6166`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.7 的复用矩阵。
- 为什么：一份日志三种用途，调试/观战/回放/失步取证全免费。
- 代价：命令必须可序列化且确定；外部输入（控制台/脚本/LLM 提案）也要进日志。
- 适用条件：自研全部路线；状态同步也建议录命令日志以支持回放。

## 分歧、冲突与裁决建议

**K1（对应预扫描 G03）多人路线：锁步确定性 vs 服务端权威状态同步 vs 权威主机镜像 vs 预测回滚。**
- 正方 A（锁步）：`13-widelands` 用主机定序 + `logic_rand` 同步流 + 每秒 MD5 + 回放 `.wry` 完整跑通；`17-project-alice` 用命令总线 + 三套 checksum + 30/90 天滞后策略；带宽与实体数解耦，回放/单机复用同构（`13-widelands:src/network/gamehost.cc:706-721,2105-2180`；`17-project-alice:src/gamestate/commands.cpp:6118-6166`）。
- 反方（状态同步/权威主机）：`12-mindustry` 明确放弃“同步随机种子”，用服务端权威快照 + 输入校验 + 插值（`NetClient.java:630-633`）；`34-worldbox-multiplayer` 明确“不是确定性帧同步”，King 单权威 + 事件镜像（`docs/ARCHITECTURE.md:23-32`、`GameServer.cs:327-350`）；`16-veloren`、`14-space-station-14` 均服务端权威 + 兴趣管理；`19-citybound` 服务端权威 + 语义下行。
- 反方最强论据：上帝模拟世界大（1024²、数万实体），状态同步带宽/兴趣管理成本高；且 Mod/脚本很难保证确定性。正方最强论据：自研内核已为回放/撤销付了确定性成本，锁步是顺带收益；命令带宽与实体数无关；合作向可接受延迟。
- 适用边界：锁步适合“输入少、模拟确定、单机回放同构、合作向 2–8 人”；状态同步/权威主机适合“闭源/非确定脚本、公开服防作弊、观战/大观众”。
- 裁决建议：**P0–P1 单机确定性；P2 默认主机排序锁步；状态同步与权威主机镜像保留为协议层可切换的角色（`Authority`），不进入 P0–P2 主线；不做去中心化 P2P 与预测回滚。** 置信度：高。

**K2（新发现）随机同步：广播全局种子 vs 每系统命名流/无状态哈希。**
- 正方（全局种子同步）：Mindustry 在 `stateSnapshot` 里携带 `rand.seed0/seed1` 并覆盖客户端（`12-mindustry:core/src/mindustry/core/NetServer.java:1130-1151`、`NetClient.java:630-633`）；实现成本低。
- 反方（命名流/无状态哈希）：Mindustry 源码注释自认“tiny changes in delta and ping can throw everything off again…only make much of a difference when rand() is called infrequently”（`NetClient.java:630-633`）；`01-ashfolk` 用按系统命名流 + `hash(seed,tick,cell,rule)` 且明确“确定性仅同一 V8 内”（`01-ashfolk:docs/plan.md:126-148`）；`03-worlds` 用 `GetLocalRandomInt(date, offset, max)` 位置哈希（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-975`）；`17-project-alice` 用 `hash(seed,key)`；`33-zhulu-rebuild` 用 FNV-1a+年份+盐（`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`）；Widelands 把每次 `logic_rand` 写入同步流（`13-widelands:src/logic/game.cc:1027-1032`）。
- 适用边界：全局单 PRNG 只在“所有端调用次数完全一致”时可用，任何新增/删除一次调用都失步；命名流/无状态哈希允许局部重算与顺序无关。
- 裁决建议：**禁止把“同步全局种子”当同步机制；采用 `hash(world_seed, SystemId, entity_id, tick, salt)` 无状态随机 + 每系统独立流；逻辑层随机统一入口并（调试模式）写同步流。** 置信度：高。

**K3（新发现）失步处置：全房暂停/断连 vs 只重同步失步端。**
- 正方（全房停）：Widelands 失配即广播 `INFO_DESYNC`、断连该端、`networkspeed=0` 暂停（`13-widelands:src/network/gamehost.cc:2136-2180`）；现场一致，取证简单。
- 反方（只重同步）：`34-worldbox-multiplayer` 把周期快照设为 0 因“整世界重载破坏性太大”（`MirrorManager.cs:155-160`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.4 默认只重同步失步端、仅调试开全停。
- 适用边界：合作向容忍单端短暂卡顿；赛事/公开服需要一致现场。
- 裁决建议：**默认只重同步失步端 + 落 `.wbd` 证据包；`net.pause_on_desync=true` 仅调试/赛事；主机迁移前若 hash 不一致先重同步。** 置信度：中高（34 未实测，依据其注释与经验）。

**K4（新发现）重连/中途加入：整世界快照重载 vs 增量/状态流。**
- 正方（快照）：`34-worldbox-multiplayer` 用 `toZip()` 整世界快照 + 分块 + 缓冲重放（`MirrorManager.cs:2657-2801`）；`12-mindustry` 进服与 `/sync` 重发整份 `WorldStream`（5 s 冷却）（`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §2.5-2.7）；实现简单且与存档同源。
- 反方（增量/状态流）：SS14 预测回滚 + 增量状态、Veloren 订阅 Region 增量、Citybound `KnownState` 增量（`19-citybound:cb_planning/src/lib.rs:146-160`）——加入/重连无需整世界重载，但需持续状态同步基础设施。
- 适用边界：锁步下没有持续状态流，只能快照；状态同步下天然增量。
- 裁决建议：**P2 锁步用“低频快照 cut-over”（仅入房/重连/换世界/手动 Resync），不做周期全量；快照按 32×32 块分片传输并校验 `total_bytes`；大世界（>2048²）再评估分块增量快照。** 置信度：高。

**K5（新发现）权威放哪：专用服务器 vs 玩家机权威主机 vs 角色可切换。**
- 正方（专用服）：SS14/Veloren/Mindustry 均专用服权威，防作弊强、慢端不影响他人（`14-space-station-14`、`16-veloren`、`12-mindustry`）。
- 反方（玩家机权威主机）：`34-worldbox-multiplayer` 证明“单权威模拟端 + 事件镜像 + 按需增量快照”对上帝模拟更稳，服务器只路由（`GameServer.cs:327-350`）；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.1.4 推荐锁步下“主机是排序者而非唯一模拟者”。
- 适用边界：合作向/自托管用主机；公开服/防作弊用专用服；Mod 非确定房用权威主机状态同步。
- 裁决建议：**协议层把“权威/排序者”做成 `Role{Host,Player,Spectator}` + `Authority` 抽象；P2 默认房主排序（或 `wb_headless serve` 无头排序者）；公开服再加意图校验与限流。** 置信度：高。

**K6（新发现）流控与时间：弹性追赶 vs 主机降速 vs 慢端自行降级。**
- 正方（弹性追赶）：Widelands `NetworkTime` 小步加速 + 等齐（`13-widelands:src/network/network.cc`、`gamehost.cc:1952-2015`）；Project Alice 滞后 30 天减速/90 天踢出（`17-project-alice:src/network/network_containers.hpp:53-65`）。
- 反方（慢端自行降级）：状态同步下慢客户端不影响服务端，可降帧/缩兴趣集（Veloren 距离降频、SS14 PVS 预算）。
- 适用边界：锁步要求各端同一 tick 节奏，必须由排序者统一限速/等齐；状态同步可让慢端降级。
- 裁决建议：**锁步默认 `net.elastic=true` + `FlowControl{backlog_ticks}` + `max_lag_ticks=10` 后暂停等齐；`commit_tick` 按 tick 而非墙钟定时。** 置信度：中高（弹性参数来自 Widelands，未在自研实测）。

**K7（新发现）回放载体：命令回放 vs 状态流录制。**
- 正方（命令回放）：Widelands `.wry`（初始存档+RNG+命令流+200 ms 哈希）；Project Alice 每 10 年存档回放；`20-powder-toy` 快照含 RNG；`06-rim-rs` `--play` 脚本化 UI 回放（`reports/06-rim-rs/SUMMARY.md`）。
- 反方（状态流）：状态同步下回放只能录状态流（SS14 回放文件是否为消息重放而非确定性重算未验证，`reports/14-space-station-14/SUMMARY.md` 局限）；`34` 回放靠 King 存档+事件。
- 适用边界：锁步/确定性内核用命令回放（体积小、可 diff）；状态同步/含 LLM 外部输入时需额外录制 `ExternalInput`。
- 裁决建议：**自研回放一律“初始存档 + RNG/种子 + 命令日志 + 外部输入录制”；LLM 提案与叙事不进 `world_hash` 但进回放包。** 置信度：高。

**K8（对应预扫描 Q7/Q8/Q23 回查）三条疑点核验结果。**
- Q7（Mindustry 是否锁步）：**已核验为状态同步，不是锁步。** 证据：`NetClient.java:630-633` 注释自认种子同步不可靠；`EntityGroup.fixedUpdate` 在仓库中无调用（DEEP_DIVE §3.7）；`Logic.update` 用 `Core.graphics.getDeltaTime()` 变步长（`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §3.7）。
- Q8（Widelands `SyncEntry` 打包格式/`SYNCREPORT_INTERVAL`）：**部分已核验。** `game.h:67-70` 注释“IDs are a number in the higher 4 bits and the length in bytes in the lower 4 bits”，枚举 `kDesync=0x14 … kBobSetPosition=0xB8` 已回读；`network_protocol.h:38` `SYNCREPORT_INTERVAL = 1000`、`:48` `CLIENT_TIMESTAMP_INTERVAL = 500`、`:55` `SERVER_TIMESTAMP_INTERVAL = 100`、`:30` `NETWORK_PROTOCOL_VERSION = 33` 已回读；`RNG::write_state` 的二进制格式与 `MapObjectSaver` 序号分配**仍为未逐行核验**。
- Q23（34 房主继承后 `_epoch` 未继承 `_appliedEpoch`）：**代码路径已核验，运行时后果仍为 `[推断]`。** `MirrorManager.cs:168-171` 定义 `_epoch=1`、`_appliedEpoch`、`CurrentEpoch => IsKing ? _epoch : _appliedEpoch`；`RoomManager.cs:147-181` 继承只改 `Role=King` 与 `KingId4`，全仓无 `_epoch = _appliedEpoch` 赋值；`PumpWorldChange` 仅在 King 换世界时 `_epoch++`（`:2806-2827`）。若原 King 换过世界（epoch≥2），新 King 仍从 1 发消息，其他 Follower 会被 epoch 门控丢弃——列为 34 的实锤设计缺口。

**K9（对应预扫描 G01/G04/G16）内核范式与并行对网络的影响。**
- 正方（ECS/Actor）：`14-space-station-14` ECS + 脏组件天然服务状态同步与预测；`19-citybound` kay Actor 以 turn 为网络单位（`cb_browser_ui/src/lib.rs:40-70`）。
- 反方（单线程确定性 + 数据导向）：`17-project-alice` 单线程固定顺序 + 块内并行 + 命令总线；`06-rim-rs` 单逻辑线程、`BTreeMap` 防迭代序影响（`reports/06-rim-rs/REPORT.md:525-560`）；`05-stella-dei` 分块并行读改写共享数组导致写-写竞争（`05-stella-dei:src/simulation/planet.zig:789-793,1371-1375,1432-1436`）；`12-mindustry` `ControlPathfinder.fields` 主线程读、寻路线程写（`reports/12-mindustry/SUMMARY.md` 避坑 1）。
- 适用边界：锁步只要求“确定性 + 命令可序列化”，与 ECS/Actor/OOP 范式解耦；Actor 模型网络以回合为单位、无权威纠正（`reports/19-citybound/REPORT.md:569-578`），不适合直接做海量个体同步。
- 裁决建议：**内核保持单线程固定阶段（或“只读并行→串行提交”）；网络层只交换命令/快照，不把 Actor/ECS 语义带入协议；任何并行必须证明顺序无关或固定归约。** 置信度：高。

**K10（对应预扫描 G12）存档策略对重连快照的影响。**
- 正方（种子+差分）：`01-ashfolk` 种子+稀疏差分+生成指纹（`01-ashfolk:src/simulation/world-state.ts:150-331`）；体积小。
- 反方（全量分区快照）：`33-zhulu-rebuild` 快照 v5 + 25 分区 + `world_id` + 原子写 + 3 代备份（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-242`）；`12-mindustry` 分区段存档 + content header 名字重映射。
- 适用边界：重连快照要求“可独立重建完整世界”；种子+差分依赖生成器不变（01 自己承认改河道算法坏旧档）。
- 裁决建议：**重连快照用 `wb_save` 全量分区快照（权威）；地形层可内部用种子+RLE 压缩，但必须带生成指纹/内容哈希与版本迁移；快照传输按 32×32 块分片。** 置信度：高。

## 算法与数据结构速查

**P1. 命令/意图与批次类型（Rust 草案，可直接落 `wb_api`）**

```rust
#[derive(Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, Debug)]
pub struct PeerId(pub u32);

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Role { Host, Player, Spectator }

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum Issuer { Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay }

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Command {
    pub seq: u64,          // 排序者分配的全局单调序号；单机 = 本地
    pub commit_tick: u64,  // 生效 tick；单机 = 当前 tick；联机 = host_tick + D
    pub issuer: Issuer,
    pub kind: CommandKind,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct IntentEnvelope {
    pub client: PeerId,
    pub client_seq: u64,   // 每客户端单调，用于去重与公平排序
    pub sent_tick: u64,    // 客户端观察到的最近已确认 tick
    pub epoch: u64,        // 客户端已应用的 epoch；不匹配直接拒绝
    pub op: PlayerOp,
}

pub struct CommandBatch {
    pub epoch: u64,
    pub from_seq: u64, pub to_seq: u64,
    pub commit_tick: u64,
    pub cmds: Vec<Command>,
}
```

排序键：`(commit_tick, issuer_rank, client_seq, kind_tag)`；`issuer_rank` 固定（Host=0，Player 按加入序，Mod=中，Narrative=后）。`commit_tick = max(host.tick + D, min_commit_tick)`，`D` 默认 2 tick。来源：`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.3/§2.6；Widelands `duetime=committed+1`（`13-widelands:src/network/gamehost.cc:710-721`）；34 的 King/Follower 路由（`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`）。

**P2. 排序者（主机）tick 循环伪代码**

```text
fn host_tick(host, net, world):
    // 1) 收割意图（可跨 tick 累积）
    for env in net.drain_intents():
        if env.epoch != host.epoch:            send(RejectIntent(env.client_seq, StaleEpoch)); continue
        if !dedupe.accept(env.client, env.client_seq): continue
        if !permits(env):                      send(RejectIntent(env.client_seq, Denied)); continue
        host.pending.push((env, commit_tick = max(host.tick + D, host.min_commit_tick)))
    // 2) 定序：同一 commit_tick 内稳定排序
    host.pending.sort_by_key(|(e,_)| (e.commit_tick, issuer_rank(e.client), e.client_seq, tag(e.op)))
    batch = host.pending.take_while(commit_tick == host.tick)
    cmds = [Command{ seq: next_seq(), commit_tick: host.tick, issuer: Player(e.client), kind: Player(e.op) } for (e,_) in batch]
    // 3) Phase::Command：只接受 commit_tick==当前 tick 且 seq 连续的命令
    if !cmds.is_empty():
        world.apply_commands(cmds)
        log.append(cmds)                       // 回放/证据/观战共用
        net.broadcast(CommandBatch{ epoch: host.epoch, from_seq, to_seq, commit_tick: host.tick, cmds })
    // 4) 与单机同一 step_world（Phase 2..8）
    step_world(world)
    // 5) 周期哈希（R0 v0.3.1 C-02/SYS-0086、C-03/TYPE-17、M-08-2）
    //    每 50 tick 只上报轻量 StateHash/PartsHash；不重算全图 world_hash
    if host.tick % H == 0:                     // H = net.state_hash_ticks（默认 50）
        net.broadcast(HashReport{ epoch: host.epoch, state: StateHash{ tick: host.tick, world_hash: state_hash(world), parts: parts_hash(world) } })
    if host.tick % W == 0:                     // W = net.world_hash_ticks（默认 400）或命令驱动 HashCadence
        net.broadcast(WorldHashReport{ epoch: host.epoch, tick: host.tick, world_hash: world_hash(world) })   // 全图低频；禁止每 50 tick 全图
```

复杂度：每 tick O(|pending| log |pending|)；广播体积与命令数成正比、与实体数无关。参数：`D=2`、`state_hash_ticks=50`（`H=50` 仅承载 `StateHash`/`PartsHash`，不承载全图 `world_hash`）、`world_hash_ticks=400`、`max_peers=8`、`max_lag_ticks=10`。**禁止每 50 tick 全图 `world_hash`**（save-bench 1024² 23.2 ms / 2048² 93.7 ms；`C-02/SYS-0086`、`C-03/TYPE-17`）。来源：`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.10；Widelands `run_queue`（`13-widelands:src/commands/cmd_queue.h:28-46`）。

**P3. 客户端收批、Epoch 门控与快照缓冲重放伪代码**

```text
fn client_on_message(msg, client, world):
    if msg.epoch != client.epoch: return              // epoch 门控（34 Packets.cs:267-280 / MirrorManager.cs:930-938）
    match msg:
      CommandBatch(b):
        if client.awaiting_snapshot: client.buffer.push(b); return   // 缓冲（上限 50,000 条 / 120 s）
        if client.desynced: return
        for cmd in b.cmds:
            if cmd.commit_tick < world.tick: continue                // 已重放，丢弃
            client.inbox.push(cmd)                                   // 到 commit_tick 的 Phase::Command 才应用
        if b.from_seq != client.last_seq + 1: client.request_resync()
      SnapshotBegin(s):
        client.awaiting_snapshot = true; client.await_tid = s.transfer_id
        client.rx = SnapshotRx{ tick: s.tick, seq: s.seq, total: s.total_bytes, sha: s.blake3 }
        // 接收端校验 total_bytes <= net.snapshot_max_bytes（512 MiB）
      SnapshotChunk(c): client.rx.write(c.index, c.data)
      SnapshotEnd(e):
        w2 = wb_save::load(client.rx.bytes)            // 九步校验；失败 -> ResyncRequest，不覆盖当前世界
        if verify(client.rx.sha, client.rx.bytes) { mem::swap(world, w2); client.epoch = snapshot_epoch; client.last_seq = client.rx.seq }
        client.replay_buffer_in_commit_tick_order()     // 丢弃 commit_tick <= snap.tick 的重复命令
        send(Ack{ transfer_id, tick: world.tick, seq: client.last_seq })
```

不变量：`SnapshotBegin` 与之后的 `CommandBatch` 在同一可靠有序流；`_await_tid` 非空期间只缓冲不应用；缓冲上限 50,000 或 120 s 超时则 `ResyncRequest`；快照加载失败不半成品覆盖。来源：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:812-830,878-910,930-938,2668-2693`；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.5。

**P4. 状态校验和与分部件定位**

```text
// StateHash（轻量增量，每 50 tick）：覆盖分部件；world_hash（全图事实哈希）低频：默认 400 tick 或命令驱动 HashCadence
StateHash { tick, world_hash: [u8; 32] /* 轻量增量状态哈希（C-03/TYPE-17 字段名） */, parts: PartsHash }
parts_hash = blake3(tick || roster || fauna || custody || jobs || realms || terrain)
world_hash = blake3(全图事实：热层/已分配暖层/元素层/实体/事实事件；不含叙事/派生/诊断)   // 存档/回放检查点/失步诊断时计算

fn on_hash_report(r, local):
    if r.tick == local.tick && r.state_hash != state_hash(local):
        save_wbd_bundle()                 // meta.json + save_prev.bin + commands.bin + hash_reports.jsonl + sync_ring.jsonl
        local.desynced = true
        send(ResyncRequest{ last_good_tick: local.last_good_tick })
    else:
        local.last_good_tick = r.tick

// 分部件先指出“哪一栏”，再按稳定 ID 升序二分首个不同行：O(log n) 次行哈希
fn first_diff<T: HashRow>(a: &[T], b: &[T]) -> Option<usize> {
    if a.len() != b.len() { return Some(a.len().min(b.len())); }
    let mut lo = 0; let mut hi = a.len();
    while lo < hi { let mid = (lo + hi) / 2;
        if hash_rows(&a[..mid]) == hash_rows(&b[..mid]) { lo = mid + 1 } else { hi = mid } }
    if lo < a.len() { Some(lo) } else { None }
}
```

Widelands 对应实现：`SyncWrapper` 32 段摘要环形缓冲（`kExcerptSize=32`）+ MD5，`get_sync_hash()` 16 字节；`report_desync` 写 `.wse`（`13-widelands:src/logic/game.h:67-107,475-508`、`reports/13-widelands/REPORT.md:495-525`）。Project Alice 用 blake2b 对 `sizeof_entire_mp_state` 求 `checksum_key`（`17-project-alice:src/gamestate/system_state.cpp:5592-5628`）。

**P5. 快照 cut-over 时序（消息序）**

```text
client                          host(sequencer)
  |-- Hello{proto, content_hash, rule_hash, mods, player} -->|
  |<-- Welcome{peer, role, epoch, tick, state_hash, D, H} ---|   (或 Reject{ContentMismatch})
  |<-- SnapshotBegin{tid, epoch, tick, seq, total_bytes, sha, chunk_count} ---|
  |<-- SnapshotChunk{tid, idx, data}  (lane=Snapshot, 48 KiB/块, ≤2 块/tick) ---|
  |    … 期间 host 仍广播 CommandBatch；client 把 commit_tick > snap.tick 的命令存入 buffer（≤50,000）…
  |<-- SnapshotEnd{tid} ---|
  |  wb_save::load 九步校验于临时 World；全部通过才 mem::swap
  |-- Ack{tid, tick=snap.tick, seq} -->|   host 记录该 peer 的 applied_tick，开始纳入 hash 报告
  |  按 commit_tick 顺序重放 buffer（丢弃 <= snap.tick 的重复命令；seq 必须连续）
```

参数表（默认值，均可配）：`snapshot_chunk_bytes=49152`、`snapshot_chunks_per_tick=2`、`snapshot_buffer_max=50000`、`snapshot_timeout_s=120`、`snapshot_max_bytes=536870912`、`command_delay_ticks=2`、`state_hash_ticks=50`、`world_hash_ticks=400`、`max_lag_ticks=10`、`max_peers=8`、`pause_on_desync=false`、`allow_host_migration=false`。来源：`34-worldbox-multiplayer:src/Shared/Protocol/NetProtocol.cs:15-36`、`MirrorManager.cs:812-830,2725-2751`；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.11。

**P6. 状态同步备选：脏组件 → PVS 预算 → 序列化 → 客户端插值**

```text
// 服务端（每 tick）
for comp in dirty_components_this_tick:           // Dirty(uid, comp) 置 LastModifiedTick（SS14 EntityManager.cs:436-448）
    pvs.ring_buffer[tick % 20].push((uid, comp))
for client in in_game_sessions:
    visible = pvs.collect(client.pos, range=25, priority_range=32.5, chunk=16)
    new_entities = min(visible.new, budget=50)    // 重入 200、未确认重入 250、客户端离开 75
    send_state(client, serialize(new_entities + dirty_in_visible))   // ZSTD 3

// 客户端（每帧）
alpha = min(timeSinceUpdate / updateSpacing, 2.0)     // Mindustry EntityIO.java:215-231
field = lerp(field_LAST, field_TARGET, alpha)          // 角度用 slerp；clamped 时 clamp 0..1
```

Veloren 距离分档：`dist² > 500²→每 32 tick；>300²→16；>200²→8；>120²→6；>64²→3；>24²→2；否则每 tick`，并用 `tick + entity.id()` 错峰（`16-veloren:server/src/sys/entity_sync.rs:246-298`）；插值用 4 槽 `InterpBuffer`（`16-veloren:common/net/src/sync/interpolation.rs:11-71`）。Mindustry 实体快照上限 `maxSnapshotSize=800` 字节、`clientSnapshot` 每 66 ms、`entitySnapshot` 每 200 ms、`blockSyncTime=6 s`、`healthSyncTime=0.5 s`（`12-mindustry:core/src/mindustry/core/NetServer.java:38-44`）。

**P7. 随机与确定性约束（可直接转 lint/CI 规则）**

```text
// 逻辑随机：位置/实体哈希，顺序无关
fn rng_u32(seed: u64, sys: SystemId, entity: u64, tick: u64, salt: u32) -> u32 {
    let h = fnv1a64(seed) ^ mix64(sys as u64) ^ mix64(entity) ^ mix64(tick) ^ mix64(salt as u64);
    mix64(h) as u32
}
// 每系统命名流（01-ashfolk）：createRandom(mix32(worldSeed, fnv1a32(system.id)))
// 禁止：std::time / SystemTime / clock() / rand() / Math.random / thread_rng / 无序遍历 HashMap / 依赖浮点舍入
```

来源：`01-ashfolk:docs/plan.md:126-148`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-975`、`RngOffsets.cs:1-48`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`；`13-widelands:src/logic/game.cc:1027-1032`；反面：`21-sandspiel:crate/src/lib.rs:28-44`、`07-keeperrl:main.cpp:352-356`、`09-goblin-camp:Source/Util/Game.cpp:690-700`、`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-132`。

**P8. 弹性时间（Widelands `NetworkTime`，可选复用）**

```text
// think(delta): delta 钳 <=1000ms 再按 speed/1000 缩放
behind = networktime - time
if latency > 10*delta: speedup = latency / 3
else if latency > delta: speedup = delta / 8
else: speedup = 0
speedup = min(speedup, behind); delta += speedup; latency -= speedup; delta = min(delta, behind)
time += delta
// receive(ntime): 若 ntime < networktime 抛 "Time appears to be running backwards"
behind = networktime - time; latency = min(behind, (7*latency + behind)/8); networktime = ntime
```

来源：`reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §3.4（`network.cc:99-164`）；掉线判定：`delta > 5 * CLIENT_TIMESTAMP_INTERVAL * networkspeed / 1000` → 广播 `real_speed(0)` + `NETCMD_WAIT`（`gamehost.cc:1952-2015`）。

**P9. 预测回滚（仅参考，不采用）：SS14 目标 tick 公式**

```text
predictionTarget = LastProcessedTick + TargetBufferSize + lagTickCount + PredictTickBias
lagTickCount     = ceil(TickRate * ping / TimeScale)      // ping = RTT/2 + PredictLagBias
// 回滚：删除 PredictedSpawn 实体；对 LastModifiedTick > LastRealTick 的组件用 ComponentHandleState 填回服务器状态；
//       重放 _pendingInputs 中 Tick <= CurTick 的输入
```

来源：`reports/14-space-station-14/REPORT.md:517-560`；`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:15-40`。

**P10. 关键参数对照表**

| 参数 | 值 | 来源/含义 |
|---|---|---|
| 主机排序步长 `D` | 2 tick（默认） | `synthesis/blueprint/research-multiplayer-mod-llm.md` §2.11；Widelands 为 `committed+1` |
| 哈希周期 `H` | 50 tick（5 s @10 Hz） | blueprint §2.4；Widelands 1000 ms；Alice 每日/每月可配 |
| 命令队列桶 | 65536（2^16） | Widelands `cmd_queue.h:28`（回绕 65.536 s，桶内按完整 `duetime` 排序） |
| 同步报告间隔 | 1000 ms | Widelands `network_protocol.h:38` |
| 客户端时间戳 | 500 ms；服务端时间戳 100 ms | Widelands `network_protocol.h:48,55` |
| 协议版本 | Widelands 33；34 为 `WBMP/4` | `network_protocol.h:30`、`NetProtocol.cs:15-20` |
| 快照块 / 每 tick 块数 | 48 KiB / ≤2 | 34 `NetProtocol.cs:31-35`、`MirrorManager.cs:2725-2751` |
| 快照缓冲 / 超时 | 50,000 条 / 120 s | 34 `MirrorManager.cs:812-830` |
| Mindustry 快照切片 | ≤800 字节；实体 200 ms；输入 66 ms；方块 6 s；血量 0.5 s | `NetServer.java:38-44` |
| Mindustry 移动校验 | `elapsed/1000*60*maxSpeed*1.1`，`elapsed≤1500 ms`，纠偏 `correctDist=14*tilesize` | `NetServer.java:53,848-851,877-879` |
| Mindustry 插值上限 | `alpha = min(dt/updateSpacing, 2)` | `EntityIO.java:215-231` |
| SS14 PVS | 视野 25、优先 32.5、区块 16、预算 50/200/250/75、脏缓冲 20 tick、ZSTD 3、强制 Ack 60 tick | `CVars.cs:287-348`、`reports/14-space-station-14/REPORT.md:575-600` |
| Veloren 分档 | 24/64/120/200/300/500 → 1/2/3/6/8/16/32 tick；Region 512×512 | `entity_sync.rs:246-298`、`region.rs:51-80` |
| Alice 滞后策略 | 30 天减速、90 天踢出、掉线 AI 接管 | `network_containers.hpp:53-65` |
| 34 对账/轮转 | 30 s roster；每 1 s 至多 60 actor；每 actor 全量周期 `max(30 s, units/10)`；快照冷却 8 s | `MirrorManager.cs:2310-2322,2429-2448`、`reports/34-worldbox-multiplayer/REPORT.md:430` |

## 选型决策树 / 决策矩阵

**决策树（按场景）**

```text
Q1 是否需要“玩家离开后世界继续演化”或“任意观察者随时加入”？
 ├─ 否（纯单机/合作小房间）→ 走确定性锁步（P2），状态留在各端内存
 └─ 是（观战/大观众/专用服/Mod 非确定）
      ├─ 模拟可保证确定性？→ 锁步 + 周期快照/命令流观战
      └─ 否 → 状态同步（PVS + 脏组件 + 字段增量 + 插值）；权威放专用服（公开）或 King（合作）
Q2 玩家延迟敏感度？
 ├─ 低频上帝操作（放灾难/画地形/调时间）→ 锁步 + D=2 tick，无需预测
 └─ 毫秒级动作 → 才考虑预测回滚（SS14 级），本作不采用
Q3 中途加入/断线重连频率？
 ├─ 低（合作开一局）→ 低频快照 cut-over（存档即快照，分块 48 KiB）
 └─ 高（公开服）→ 状态同步天然增量；或锁步下提高快照分片/后台加载
Q4 Mod 是否允许非确定性脚本？
 ├─ 否（数据 Mod 为主）→ strict：content_hash 必须一致，锁步
 └─ 是 → 非确定房间标记 state-sync only，或 display_only（仅展示 Mod 差异）
```

**路线矩阵（✓ 推荐 / ⚠️ 可用但有前提 / ✗ 不推荐）**

| 维度 | 主机排序锁步 | 服务端权威状态同步 | 权威主机镜像（King） | 预测回滚 |
|---|---|---|---|---|
| 稳态带宽 | ✓ 极低（只发命令） | ⚠️ 中–高（随实体/视野） | ⚠️ 中–高（另加元对象/轮转全量） | ⚠️ 中（输入+状态） |
| 对确定性依赖 | ✗ 强（任何不确定→失步） | ✓ 弱 | ✓ 弱 | ⚠️ 需共享逻辑一致 |
| 中途加入/重连 | ⚠️ 需快照 cut-over | ✓ 天然增量 | ⚠️ 需 cut-over | ✓ 天然 |
| 回放/撤销/单机复用 | ✓ 完全同构 | ✗ 需另录状态流 | ✗ 靠 King 存档+事件 | ✗ |
| 大世界（1024²+、数万实体） | ✓ 友好 | ✗ 需 PVS/分区/预算 | ✗ 同左 | ✗ |
| 防作弊 | ⚠️ 仅意图合法性 | ✓ 强 | ✗ 弱（权威在玩家机） | ✓ 强 |
| 非确定 Mod/脚本 | ✗ 必须确定 | ✓ 可容纳 | ✓ 可容纳 | ⚠️ 仅权威端 |
| 主机迁移 | ✓ 天然（同态） | ⚠️ 需状态转移/清理清单 | ⚠️ 需清理清单 | ✗ |
| 实现成本（相对确定性内核） | ✓ 低 | ✗ 高 | ✗ 高 | ✗ 很高 |
| 对上帝模拟适配 | ✓ 首选 | ⚠️ 备选/观战 | ⚠️ 备选/兜底 | ✗ 不采用 |

**按规模/阶段推荐**

| 场景 | 推荐 | 理由与锚点 |
|---|---|---|
| 小规模原型（单机） | 只做确定性内核（P0） | 固定步长 + 命令 + 哈希 + 回放；`17-project-alice`、`20-powder-toy`、`01-ashfolk` |
| 中等规模单机（P1） | 确定性内核 + 无头回放/双实例对拍 | `17-project-alice:src/headless_run.hpp`；`13-widelands:regression_test.py`；`06-rim-rs` `--play` |
| 大规模/合作多人（P2） | 主机排序锁步 + 快照 cut-over + `.wbd` | `13-widelands`、`17-project-alice`、`34-worldbox-multiplayer` 的快照四件套 |
| 公开服/观战（P3） | 服务端权威状态同步 + PVS + 插值 | `14-space-station-14`、`16-veloren`、`12-mindustry` |
| Web/GPU 客户端 | 锁步 + 仅表现层插值；GPU 不做权威 | `05-stella-dei`、`21-sandspiel`、`22-sands-of-rust` 的教训 |

## 避坑清单

1. **只关 AI 不封写入口** — 现象：Follower 本地溺水/饿死/爆炸/火/地形让世界分叉。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-704`（`SuppressAi`/`SuppressFollowerDie`/`SuppressFollowerGetHit` 逐入口拦截）、`reports/34-worldbox-multiplayer/SUMMARY.md` 避坑 2。规避：写权限表 + 逐写入口 Prefix/守卫，或干脆走锁步/状态同步不跑镜像端模拟。
2. **把周期性全量快照当兜底** — 现象：每次快照是整世界重载，卡顿/内存峰值/落后数分钟。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160`（`PeriodicSnapshotSeconds = 0f` 注释“far too disruptive”）；Mindustry `/sync` 整份 `WorldStream` 需 5 s 冷却。规避：快照只在入房/重连/换世界/手动 Resync；常规靠事件/命令/差分。
3. **用 JSON/整世界序列化做线协议、用 `string.GetHashCode()` 当指纹** — 现象：通道打满、缺省字段重置、列表翻倍、指纹跨进程不稳定。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:1871-1893,731-734`（SUMMARY 避坑 3）。规避：与存档同源的手写二进制（小端 + varint + tag + 长度前缀 + blake3），指纹用 FNV/xxHash 或比较序列化字节。
4. **同步全局随机种子当确定性** — 现象：微小 delta/ping 变化即分叉，源码自认“far from a guarantee”。代表证据：`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`；`Team.setSeed(8)+3 次 random` 的脆弱契约（DEEP_DIVE §3.7）。规避：无状态哈希/每系统命名流（C/P7）。
5. **全局 RNG/墙钟/无序容器混入模拟** — 现象：同 seed 不同结果、无法回放/联机。代表证据：`07-keeperrl:main.cpp:352-356`（`Random.init(int(time(nullptr)))`）；`09-goblin-camp:Source/Util/Game.cpp:690-700`（`srand(time(0))`）；`21-sandspiel:crate/src/lib.rs:42`（`js_sys::Math::random()`）；`05-stella-dei:src/simulation/planet.zig:789-793`（并行读改写共享数组）；`02-gaia-maker:src/manage_planet.rs:75-85`（`FixedUpdate` + `Time<Real>` 自门控）；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:65-76`（`ElapsedGameTime.Milliseconds` 只取余数）。规避：单一逻辑线程 + 固定 dt + 命名流 + 有序容器；CI 跑双实例哈希对拍。
6. **快照期间不缓冲/不做 Epoch 门控** — 现象：快照加载期间的实时消息丢失或旧世界消息污染新世界。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:812-830,930-938`；`Packets.cs:267-280`。规避：四件套（C7）+ 未加载前 `_appliedEpoch=0` 不应用任何镜像。
7. **Epoch 用 `byte` 且主机继承不迁移** — 现象：换世界后 epoch 回绕/新 King 仍发旧 epoch，其他 Follower 全部丢弃。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:168-171,2806-2827`、`src/Server/Rooms/RoomManager.cs:147-181`（已核验无 `_epoch = _appliedEpoch`）。规避：epoch 用 `u64` 并持久化；晋升时继承当前 epoch；广播前全量快照对齐。
8. **关键状态走不可靠通道/不做长度与总大小校验** — 现象：丢包/乱序/恶意 `total_bytes=2^40` 导致崩溃或内存峰值。代表证据：Mindustry `entitySnapshot` 走不可靠 UDP 但靠 `removed` 墓碑与幂等 `readSync` 兜底（`NetClient.java:523-557`）；34 未校验 `TotalBytes`（`reports/34-worldbox-multiplayer/REPORT.md:531`）；Project Alice 有 `check_variable_size_payload`/`min/max` 长度校验（`reports/17-project-alice/REPORT.md:408-420`）。规避：命令/快照走可靠有序流；每类消息声明 min/max 长度；接收端校验 `total_bytes`/`chunk_count`。
9. **晋升/迁移只改角色不清状态** — 现象：id 撞车、脏 zone、AI 残留、悬空引用导致世界冻结。代表证据：`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-861`、`MirrorManager.cs:1994-2154`（`RaiseIdCounters`、清脏 zone、`ResetActorAi`、清销毁队列）。规避：主机迁移清理清单 + `invalidate(Handover)` + 插值/预测缓冲重置（blueprint §2.5）。
10. **失步后全房暂停或全房重载** — 现象：一次抖动中断全房；或反复重载。代表证据：`13-widelands:src/network/gamehost.cc:2136-2180`（断连+暂停）；`34` 的整世界重载教训。规避：默认只重同步失步端 + `.wbd` 取证；全停仅调试开关。
11. **时间依赖帧率/自动保存依赖 fps** — 现象：不同机器结果不同、保存时机漂移。代表证据：`13-widelands:src/logic/game.cc:878-881`（自动保存受 fps/机器影响 TODO）；`02-gaia-maker`/`08-dwarfcorp` 反例。规避：自动保存排成固定世界钟的 `ScheduledEvent`/命令；固定 dt + 倍速多跑 tick。
12. **共享可变缓存跨线程读/写** — 现象：偶发崩溃/读到半成品/非确定。代表证据：`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:126-130,1205-1210`（主线程读、寻路线程写、`catch(Exception ignored)`）；`05-stella-dei` 写-写竞争。规避：发布式只读副本/双缓冲；网络/文件阻塞 I/O 离主线程（`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40` 的教训）。
13. **预测随机不共享/每 tick 无条件 Dirty**（若未来做预测/状态同步）— 现象：mispredict、随机位置跳动、网络流量爆炸。代表证据：`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:543,433`；`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-448`。规避：共享随机按 `NetEntity+tick` 播种；值变才 `Dirty`、字段级 `DirtyField`。
14. **把“同步全局种子/全量状态”当默认，不写反作弊与限流说明** — 现象：公开房被改内存看全图/刷包。代表证据：Mindustry 握手校验链（封禁/IP/UUID/版本/Mod/白名单，`reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §2.2）；34 无服务端防作弊/无登录限流（SUMMARY 局限）。规避：明确合作向定位；公开服加意图校验、每玩家限速、payload 上限、内容哈希握手。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

**Must（P0–P1 必须完成，否则 P2 返工）**

- **M1 命令模型扩展（加法、向后兼容）** — 技术方案：`Command` 增 `seq/commit_tick/issuer`；新增 `IntentEnvelope`、`CommandKind::{Player, Mod, Narrative, Net}`、`RejectIntent{client_seq, reason}`；`Phase::Command` 只接受 `commit_tick==当前 tick && seq==last_seq+1`，缺口请求补发；单机 `Authority::is_solo()` 走同一分支。参考：`13-widelands:src/network/gamehost.cc:706-721`、`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.3。工作量：中（2–3 人周）；风险：改动 `Command` 序列化需同步回放/存档格式（版本迁移）。
- **M2 分部件 `world_hash` + `SyncRing` + `.wbd` 证据包 + `wb_headless replay --compare`** — 技术方案：`PartsHash{tick, roster, fauna, custody, jobs, realms, terrain, rng}`；64 tick 事件环（命令 seq 列表 + 事实类型/ID 摘要）；失步写 `.wbd` zip（meta/save_prev/commands/hash_reports/sync_ring/perf）；二分 `first_diff`。参考：`13-widelands:src/logic/game.h:67-107,475-508`、`17-project-alice:src/gamestate/system_state.cpp:5592-5628`、`reports/13-widelands/REPORT.md:495-525`。工作量：中（2 周）；风险：哈希覆盖字段遗漏→误报/漏报，需在测试里加字段清单断言。
- **M3 确定性纪律与 CI 门禁** — 技术方案：固定步长；`hash(world_seed, sys, entity, tick, salt)` 无状态随机 + 每系统命名流；逻辑层禁墙钟/全局 RNG/无序容器（lint + `deny`）；CI 跑进程内双实例 10,000 tick 每 50 tick 哈希一致（MP-T01）、`wb_headless replay --compare`、单线程 vs 8 线程一致。参考：`17-project-alice` 双实例对拍、`01-ashfolk:docs/plan.md:126-148`、`03-worlds:TerrainCell.cs:960-975`、`33-zhulu-rebuild:DeterministicRandom.cs:16-56`、`reports/13-widelands/REPORT.md` 的 `regression_test.py`。工作量：小–中（1–2 周）；风险：新系统引入不确定调用（用 CI 兜底）。
- **M4 快照 cut-over 协议与存档复用** — 技术方案：`SnapshotBegin/Chunk/End/Ack` + `epoch` + 独立快照 lane + 48 KiB 分块 ≤2/tick + 缓冲 50,000/120 s + 接收端 `total_bytes≤512 MiB` 校验 + `wb_save::load` 九步后 `mem::swap`；快照 = `wb_save` 全量存档字节。参考：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:812-830,878-910,2668-2693`、`src/Shared/Protocol/NetProtocol.cs:15-36`、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.5。工作量：中（3 周）；风险：整世界重载卡顿与内存峰值，需后台加载/进度 UI。
- **M5 会话层与握手** — 技术方案：`Role{Host, Player, Spectator}`、`Hello/Welcome/Reject{VersionMismatch|ContentMismatch|Full}`、`content_hash`/`rule_hash` 握手、每玩家命令限速与 payload 上限、`RejectIntent` 原因可读；`net.enabled=false` 在 P0–P1 恒关。参考：Mindustry 握手校验链（DEEP_DIVE §2.2）、34 `ConnectKey="WBMP/4"`（`NetProtocol.cs:15-20`）、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.8。工作量：中（2 周）；风险：协议版本漂移（proto 版本 + 内容哈希）。
- **M6 单机分支不另写“联机专用模拟”** — 技术方案：`step_world` 唯一；网络只通过命令通道与快照源接触 `World`；网络线程不持有 `World`。参考：blueprint §2.13 禁止清单；`34-worldbox-multiplayer` 的镜像层与模拟层分离。工作量：小；风险：架构纪律需 review 守护。

**Should（P2 上线前/后）**

- **S1 主机迁移协议** — `Takeover{new_epoch, from_tick, new_host}`；按 `(applied_tick 最高, peer rank 最小)` 选新排序者；`seq` 续接；若未来状态同步则执行清理清单（id 高水位、AI、销毁队列、脏引用、随机计数）。参考：`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.5；`34-worldbox-multiplayer:GameHooks.cs:786-861`。工作量：中；风险：epoch/seq 不一致（34 的实锤缺口）。
- **S2 弹性时间与流控** — `FlowControl{backlog_ticks}`、`net.elastic=true`、`max_lag_ticks=10` 后暂停等齐；`commit_tick` 按 tick 定时。参考：Widelands `NetworkTime`（`reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §3.4）、Alice 30/90 天。工作量：小–中；风险：高倍速下令延迟体感差（用本地笔刷预览缓解）。
- **S3 状态同步/观战接口预留（不实现预测回滚）** — `Delta`/`Change`、`SyncObject` trait、PVS 接口、`InterpBuffer` 式插值；仅当 `state-sync only` 房间或观战启用。参考：`14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:287-300`、`16-veloren:server/src/sys/entity_sync.rs:246-298`、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231`。工作量：大（P3）；风险：不要提前做，避免拖累 P2。
- **S4 回放含外部输入/LLM 录制** — `ExternalInput` 段 + 录制键 `blake3(task+schema+模板+规范化上下文+模型+参数)`；`Narrative` 不进 `world_hash` 但进存档/回放包。参考：`synthesis/blueprint/research-multiplayer-mod-llm.md` §4.5、§5.1。工作量：中；风险：录制与重放漂移。
- **S5 观战/分享** — 只读快照 + 命令流 + 叙事记录；分享码/房间列表可后置。参考：`34-worldbox-multiplayer` 房间/4 位码（`RoomManager.cs:69-77`）、`21-sandspiel` 内容寻址分享（`functions/src/index.ts:138-139`，仅思路）。工作量：小–中；风险：隐私/内容审核。

**Nice（P3 或按需）**

- **N1 预测回滚** — 不采用；若未来动作向子玩法再立项（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md`）。
- **N2 兴趣管理 PVS** — 仅状态同步/观战（SS14/Veloren 参数）。
- **N3 分块增量快照** — 大世界（>2048²）或频繁重连时，把快照按 32×32 块分片并支持断点续传（Mindustry `WorldStream`/34 分块思路）。
- **N4 房间/大厅/分享码** — `34-worldbox-multiplayer` 的 4 位码（非全数字避开大厅）、SHA-256 房密、角色 King>Admin>Player。
- **N5 调试桥与带宽统计** — `TxBytesByKind/TxCountByKind`（34）、`/traffic`、双开实例自动对比（`32-worldbox-mcp` 主线程有界调度器）。
- **N6 确定性测试的“无头服务端”** — `wb_headless serve` 作为排序者，便于 CI 与专用服复用（blueprint §2.9）。

## 证据锚点汇总

> 全部锚点均已回读 `repos/<id>/` 对应位置（行号基于各报告 commit；`[DEEP_DIVE]`/`[REPORT]` 标记者为回查报告工件）。

1. `12-mindustry:core/src/mindustry/core/NetServer.java:40` — `maxSnapshotSize = 800`
2. `12-mindustry:core/src/mindustry/core/NetServer.java:848-851` — `elapsed = min(timeSinceMillis(lastReceivedClientTime), 1500)`；`maxMove = elapsed/1000f*60f*maxSpeed*1.1f`
3. `12-mindustry:core/src/mindustry/core/NetServer.java:1130-1151` — `writeStateSnapshot()` 写 tps/activeTeams/核心物品
4. `12-mindustry:core/src/mindustry/core/NetClient.java:523-530` — `readSyncEntity` 按 id 查 `Groups.sync`
5. `12-mindustry:core/src/mindustry/core/NetClient.java:630-633` — 种子同步注释“far from a guarantee”
6. `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-140` — `writeSync` 用最新 revision
7. `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:215-231` — `interpolate()` lerp/slerp
8. `12-mindustry:core/src/mindustry/core/NetServer.java:38-44` — `blockSyncTime=6s`、`healthSyncTime=0.5s`、`planPreviewSyncTime=0.5s`
9. `13-widelands:src/network/gamehost.cc:706-721` — `do_send_player_command`：`duetime=committed+1`、广播、本地入队
10. `13-widelands:src/network/gamehost.cc:2105-2120` — `request_sync_reports()`
11. `13-widelands:src/network/gamehost.cc:2136-2150` — `check_sync_reports()`
12. `13-widelands:src/network/network_protocol.h:30,38,48,55` — `NETWORK_PROTOCOL_VERSION=33`、`SYNCREPORT_INTERVAL=1000`、`CLIENT_TIMESTAMP_INTERVAL=500`、`SERVER_TIMESTAMP_INTERVAL=100`
13. `13-widelands:src/logic/game.h:67-107` — `SyncEntry` 枚举（高 4 位类型、低 4 位长度）
14. `13-widelands:src/logic/game.h:475-485` — `SyncWrapper`（`kExcerptSize=32`）
15. `13-widelands:src/commands/cmd_queue.h:28-46` — `kCommandQueueBucketSize=65536` 与旧全局堆性能注释
16. `13-widelands:src/logic/game.cc:1027-1032` — `logic_rand()` 写 `kRandom`
17. `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` — `PredictTicks`
18. `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704` — `ResetPredictedEntities`
19. `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-448` — `Dirty(uid, component)` / `DirtyInternal`
20. `14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:287-300` — `net.pvs_range=25`、`net.pvs_priority_range=32.5`
21. `14-space-station-14:RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:200-206` — `SendGameStates`
22. `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:15-40` — 预测=回卷-应用-重放；Dirty/预测 API 清单
23. `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433,543` — 时间戳周期更新；共享随机须预测
24. `16-veloren:server/src/sys/entity_sync.rs:246-298` — 距离分档 32/16/8/6/3/2/1 与 `(tick+entity.id())`
25. `16-veloren:common/src/region.rs:51-80` — `REGION_LOG2=9`、`REGION_SIZE=512`
26. `16-veloren:common/net/src/sync/interpolation.rs:11-71` — `InterpBuffer` 4 槽
27. `17-project-alice:src/gamestate/commands.cpp:6118-6166` — `advance_tick`/`execute_advance_tick` 与 OOS 检查
28. `17-project-alice:src/gamestate/system_state.cpp:5592-5628` — `get_save_checksum`/`get_mp_state_checksum`
29. `17-project-alice:src/network/network_containers.hpp:50-70` — 滞后 30 天减速/90 天踢出/掉线 AI 接管
30. `19-citybound:cb_planning/src/lib.rs:146-160` — `as_known_state`/`update_for` 前缀 diff
31. `19-citybound:cb_planning/src/lib.rs:489-500` — `actions_to` 差分动作组
32. `19-citybound:cb_planning/src/lib.rs:632-644` — `PrototypeID::from_influences`
33. `19-citybound:cb_browser_ui/src/lib.rs:40-70` — kay `ActorSystem`/`Networking` 初始化
34. `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350` — `OnMirror` King 路由
35. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160` — `PeriodicSnapshotSeconds = 0f` 与注释
36. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:812-830` — 快照缓冲 50,000、超时 120 s
37. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:930-938` — Epoch 门控
38. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2240-2246` — 100 ms/500 ms/1 s 分档计时器
39. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2322,2429-2448` — 轮转 60 actor/秒与 `max(30 s, units/10)`
40. `34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-280` — `MirrorMessage{Kind,SenderId4,Epoch,Payload}`
41. `34-worldbox-multiplayer:src/Shared/Protocol/NetProtocol.cs:15-36` — `ConnectKey="WBMP/4"`、`ChannelCount=2`、`SnapshotChannel=1`、`SnapshotChunkSize=48*1024`
42. `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-704` — 逐写入口拦截（AI/死亡/受伤）
43. `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:786-800` — `PassiveSim_Prefix` 只跑视觉子集
44. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:168-171,2806-2827` — `_epoch/_appliedEpoch/CurrentEpoch` 与 `PumpWorldChange`
45. `34-worldbox-multiplayer:src/Server/Rooms/RoomManager.cs:147-181` — 房主继承只改 Role/KingId4
46. `05-stella-dei:src/simulation/planet.zig:789-793,1371-1375,1432-1436` — 并行读改写共享数组
47. `05-stella-dei:src/states/play.zig:694-698` — `gameTime += updateTime * timeScale`
48. `21-sandspiel:crate/src/lib.rs:28-44` — `Cell{species,ra,rb,clock}` 与 `Math::random()`
49. `21-sandspiel:crate/src/lib.rs:104-107,180-186,201-208` — 写戳 `clock=gen+1`、tick、奇偶扫描
50. `01-ashfolk:src/workers/simulation-worker-api.ts:20-25` — `advance(realSeconds, commands, commandTimes)`
51. `01-ashfolk:src/simulation/simulation.ts:45-46` — `MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40`
52. `01-ashfolk:docs/plan.md:126-148` — 确定性仅“within V8”、命名流、`hashToUnit`
53. `02-gaia-maker:src/manage_planet.rs:75-85,158-168` — `FixedUpdate` + `Time<Real>` 自门控
54. `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-975` — `GetLocalRandomInt(date, queryOffset, maxValue)`
55. `03-worlds:Assets/Scripts/WorldEngine/RngOffsets.cs:1-48` — 用途偏移常量表
56. `04-songs-of-foss:sote/game/entities/world.lua:137-150,770-775` — 经度错峰槽与 `ticks_per_hour=120`
57. `06-rim-rs:crates/rimworld_sim/src/sim.rs:654,729` — `Sim::apply(Command)`、`Sim::tick`
58. `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:40-46` — `SaveGame{version, defs_fingerprint, tick, ...}`
59. `06-rim-rs:crates/rimworld_sim/src/hash.rs:1-20` — `hash_offset(id)` 哈希错峰
60. `07-keeperrl:main.cpp:352-356` — `Random.init(int(time(nullptr)))`
61. `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:65-76` — `ElapsedGameTime.Milliseconds * Speed`
62. `09-goblin-camp:Source/Util/Game.cpp:690-700` — `srand((unsigned)time(0))`
63. `20-powder-toy:src/simulation/Snapshot.h:13-50` — `Snapshot` 含 `FrameCount/RngState`
64. `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-30` — `SnapshotDelta` 双向差分注释
65. `20-powder-toy:src/common/tpt-rand.cpp:10-24` — `RNG::next()` xorshift 状态
66. `22-sands-of-rust:shaders/compute.frag:46-70` — GPU `gridIndex`；`src/field.rs:40-61` — CPU `grid_idx`（`time_step % 2`）
67. `23-thrive:src/general/base_stage/WorldSimulation.cs:183-200` — `ProcessLogic` 累计逻辑时间
68. `23-thrive:src/auto-evo/AutoEvoRun.cs:57-62` — 显式种子不保证整体确定
69. `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:104-132` — 原子 ID 与主机 `rand()` 随机表
70. `29-phos:backend/app/services/game_engine.py:745-772` — `_fire_pending_consequences`
71. `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` — FNV-1a 确定性骰
72. `35-dfhack:library/include/Core.h:468-500` — `CoreSuspender` 先 `inc_tool_count` 再锁
73. `35-dfhack:library/Core.cpp:1660-1666` — `CoreWakeup.wait(toolCount==0)`
74. `36-df-structures:df.game_v.xml:284-292` — 每类全局 `*_next_id`
75. `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40` — 排队 deadline 不是看门狗；每帧 32 动作/32 job
76. `[DEEP_DIVE] 12-mindustry:reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` §1.3-1.6、§2.2、§3.1-3.8 — 帧格式/握手链/快照/插值/非锁步证据
77. `[DEEP_DIVE] 13-widelands:reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §3.1-3.7 — 命令队列、主机权威、协议、NetworkTime、同步报告、RNG、回放
78. `[REPORT] 14-space-station-14:reports/14-space-station-14/REPORT.md:503-600` — 状态同步/预测/PVS
79. `[REPORT] 17-project-alice:reports/17-project-alice/REPORT.md:408-420` — 网络层数据结构与 OOS
80. `[REPORT] 34-worldbox-multiplayer:reports/34-worldbox-multiplayer/REPORT.md:435-500` — 传输/大厅/延迟/冲突
81. `[REPORT] 16-veloren:reports/16-veloren/REPORT.md:403-450` — 服务器权威同步模型
82. `[REPORT] 19-citybound:reports/19-citybound/REPORT.md:569-600` — kay 回合网络与 KnownState 增量
83. `[REPORT] 01-ashfolk:reports/01-ashfolk/REPORT.md:501-545` — 单机网络“不适用”与 roadmap 锁步设想
84. `[REPORT] 21-sandspiel:reports/21-sandspiel/REPORT.md:881-910` — 无实时同步、仅异步 HTTP
85. `[REPORT] 04-songs-of-foss:reports/04-songs-of-foss/REPORT.md:643,711` — 多人已放弃、README 声明未实现
86. `[REPORT] 06-rim-rs:reports/06-rim-rs/REPORT.md:525-560` — 确定性约束清单
87. `[REPORT] 20-powder-toy:reports/20-powder-toy/REPORT.md:716-750` — 快照/差分撤销
88. `[REPORT] 35-dfhack:reports/35-dfhack/REPORT.md:559-598` — 协作式锁与事件节流

## 覆盖缺口与置信度

- **未运行验证**：所有项目均未编译/运行/实测带宽与延迟；`34-worldbox-multiplayer` 的 30 s 对账、60 actor/s 轮转、快照卡顿均为作者注释/静态推断（`reports/34-worldbox-multiplayer/SUMMARY.md` 局限）；其“房主继承后 epoch 不一致”已核验代码路径但运行时后果仍为 `[推断]`。
- **Widelands 未逐行核验项**：`RNG::write_state` 的二进制格式、`MapObjectSaver` 序号分配、`SyncEntry` 的逐字节打包（仅核验了注释“高 4 位类型/低 4 位长度”与枚举值）；`NetworkTime` 公式来自 DEEP_DIVE 转写（`network.cc:99-164`）未逐行回读。
- **Mindustry 未核验项**：`ConnectPacket` 的 CRC 读写不对称（DEEP_DIVE §2.3 标 `[推断]`，本快照源码读写不对称，需实际构建产物核验）；`ControlPathfinder` 跨线程写为 SUMMARY/REPORT 转述；`EntityGroup.fixedUpdate` 无调用为 grep 结论。
- **SS14 回放文件性质**：是否为消息重放而非确定性重算未验证（`reports/14-space-station-14/SUMMARY.md` 局限），故本专题不把 SS14 回放当命令回放证据。
- **覆盖薄弱项目**：`19-citybound` 的 kay 网络库源码不在仓库（回合/批消息细节来自使用侧归纳，`reports/19-citybound/REPORT.md:569-578`）；`05-stella-dei`、`21-sandspiel`、`22-sands-of-rust`、`24-alien` 仅有“无网络/不可复现”反面证据，未提供联机实现；`28-cultivation-world-sim`、`29-phos`、`30-worldbox-llm` 无网络层；`25-fantasy-map-generator`、`26-worldengine`、`27-neighborly`、`37-procgen-links` 无网络内容；`w04-widelands-site` 的 ClientServerDesign 等官网页面仅作二手佐证。
- **推断项**：`synthesis/blueprint/research-multiplayer-mod-llm.md` 的 `net.*` 默认值（`D=2`、`state_hash_ticks=50`、`world_hash_ticks=400`、`max_lag_ticks=10`、`snapshot_max_bytes=512 MiB`）为设计建议而非实测最优；`net.elastic` 在 10 Hz 自研内核下的手感未验证；`content_hash` 握手与 Mod 策略（strict/display_only）为设计裁决，无项目直接实现。
- **后续核验建议**：在 `wb_headless` 原型里实测 1024² 世界快照体积/传输耗时、`D=2` 在 10×/100× 倍速下的命令延迟、`.wbd` 证据包离线复现成功率；用 `wb_headless replay --compare` 对拍双实例与多线程；补一份 Widelands `RNG::write_state`/`SyncEntry` 的逐字节核对。

## 详实附录索引

- `reports/12-mindustry/DEEP_DIVE_netcode_entityc.md` — Mindustry 网络同步、线协议、握手、快照、插值、非锁步证据（本专题 §1.3-3.8 的主要来源）。
- `reports/13-widelands/DEEP_DIVE_economy_lua_network.md`（§3 多人/确定性/命令队列）与 `DEEP_DIVE_economy_lua_network_part2.md` — Widelands 主机定序、`NetworkTime`、同步报告、RNG、回放 `.wry`。
- `reports/14-space-station-14/DEEP_DIVE_content_subsystems.md` + `_part2.md` — 预测回滚、PVS、脏组件、大气/电力/化学的预算与确定性细节。
- `reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy.md` — rtsim 与服务器/ECS 衔接、区块加载/卸载、错峰；网络分档见 `reports/16-veloren/REPORT.md:403-450`。
- `reports/19-citybound/DEEP_DIVE_traffic_planning_actor.md` §3/§5 — kay Actor 运行时、KnownState 增量、WASM 同构 UI。
- `reports/17-project-alice/REPORT.md` §16.3 — 网络层数据结构、命令载荷、OOS 策略。
- `reports/34-worldbox-multiplayer/REPORT.md` §2.3/§6/§10 — 三层同步、协议信封、传输/大厅/冲突。
- `reports/15-ss14-docs/REPORT.md` §2.2/§2.3 与 `src/en/ss14-by-example/prediction-guide.md` — 预测规范、时间戳周期更新、网络输入全序。
- `reports/13-widelands/REPORT.md:495-525,535-575` — 同步流/回放/网络架构与主机权威。
- `reports/14-space-station-14/REPORT.md:503-600` — 状态同步/预测/PVS/表现层。
- `reports/06-rim-rs/REPORT.md:525-560` — 单线程确定性约束清单（可作 lint 规则来源）。
- `reports/20-powder-toy/REPORT.md:716-750` — 快照/RNG/差分撤销（单机可回放基准）。
- `reports/35-dfhack/REPORT.md:559-598` — 协作式暂停点与事件节流（固定暂停点批量进入的类比）。
- `reports/34-worldbox-multiplayer/SUMMARY.md`、`reports/13-widelands/SUMMARY.md`、`reports/12-mindustry/SUMMARY.md`、`reports/14-space-station-14/SUMMARY.md`、`reports/16-veloren/SUMMARY.md`、`reports/17-project-alice/SUMMARY.md`、`reports/19-citybound/SUMMARY.md` — 导航摘要与避坑 Top。
- `synthesis/blueprint/research-multiplayer-mod-llm.md` §2（多人联机，第 53–573 行）与 `research-multiplayer-mod-llm-SUMMARY.md` — 路线选型、命令模型、校验、快照 cut-over、接口草案、参数表与测试用例（本专题的裁决基线）。
- `synthesis/TERMINOLOGY_GLOSSARY.md` T36–T52 — 确定性/锁步/状态同步/预测/回滚/PVS/快照/校验和/Epoch/权威主机等统一用词。
- `synthesis/CONFLICT_PRESCAN.md` G03、G01、G04、G12、G16、Q7、Q8、Q23 — 本专题回应的预扫描议题。
- Agent Note：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-14-multiplayer-networking.md` — 本专题首选路线、备选与后果（已通过 write-notes-like-deepseek 校验）。
