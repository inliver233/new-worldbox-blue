# Agent Note: 专题 14 推荐技术路线：主机排序的确定性锁步 + 快照 cut-over 重连 + Epoch 门控

Status: implemented

## Problem

《新世界盒》已锁定 Rust 独立模拟内核、固定步长逻辑刻（10 tick/s）、确定性存档/回放/撤销与“模拟-表现分离”（`synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/blueprint/research-multiplayer-mod-llm.md`）。但项目群在“多人/联机”上存在多条互斥路线：`13-widelands`/`17-project-alice` 的确定性锁步、`12-mindustry`/`14-space-station-14`/`16-veloren` 的服务端权威状态同步（含预测回滚）、`34-worldbox-multiplayer` 的权威主机镜像、`19-citybound` 的回合式 Actor 网络（`synthesis/CONFLICT_PRESCAN.md` G03、G01、G04）。若不在 P0–P1 就把“命令/意图、状态校验和、快照切换、世界代际、确定性纪律”定死，P2 联机会迫使内核返工（`12-mindustry:NetClient.java:630-633` 的“同步全局随机种子不可靠”、`05-stella-dei:src/simulation/planet.zig:789-793` 的并行写-写竞争、`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160` 的“周期全量快照破坏性过大”都是前车之鉴）。本决策要回答：联机走哪条路线、断线重连与中途加入如何正确、哪些东西明确不做。

## Decision

**P0–P1 只做单机确定性（不叫“联机”）；P2 默认上线“主机排序的确定性合作锁步”（2–8 人，`commit_tick = host_tick + D`，`D=2` tick）；断线重连/中途加入走“`wb_save` 存档即快照 + 切换标记 + 缓冲重放 + 世界代际 Epoch 门控”；状态同步与权威主机镜像只作 `state-sync only`/观战/闭源宿主的备选路线；不做去中心化 P2P 与客户端预测回滚。** 具体决策如下：

1. **命令与意图分离**：`Command{seq, commit_tick, issuer, kind}` 由排序者分配全局 `seq` 与 `commit_tick`；客户端只发 `IntentEnvelope{client, client_seq, sent_tick, epoch, op}`。`Phase::Command` 只接受 `commit_tick == 当前 tick && seq == last_seq + 1`，缺口请求补发；同一 `commit_tick` 内按 `(issuer_rank, client_seq, kind_tag)` 稳定排序。单机 `Authority::is_solo()` 走同一代码路径，`net.enabled` 在 P0–P1 恒为 `false`。依据：`13-widelands:src/network/gamehost.cc:706-721`（`duetime = committed+1` 广播并本地入队）、`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`（King 权威路由、Follower 只发意图）、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.3。
2. **锁步只同步命令与外部输入**：世界状态（地形、名册、经济、历史）不传输，由各端确定性重算；外部输入（控制台/脚本/LLM 提案）由排序者产生后广播并写入命令日志；`Narrative` 不进 `world_hash` 但进存档/回放包。依据：`13-widelands:src/logic/game.h:67-107`、`reports/13-widelands/REPORT.md:495-525`。
3. **确定性纪律（硬约束）**：固定步长；逻辑随机统一走 `hash(world_seed, SystemId, entity_id, tick, salt)` 无状态哈希或每系统命名流；禁止墙钟、全局 `rand()`/`Math.random`/`thread_rng`、依赖无序容器迭代、依赖浮点舍入；并行只允许“只读计算→私有缓冲→串行提交”。依据：`01-ashfolk:docs/plan.md:126-148`、`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-975`、`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`、`13-widelands:src/logic/game.cc:1027-1032`；反面：`07-keeperrl:main.cpp:352-356`、`09-goblin-camp:Source/Util/Game.cpp:690-700`、`21-sandspiel:crate/src/lib.rs:42`、`02-gaia-maker:src/manage_planet.rs:75-85`、`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:65-76`。
4. **校验与 desync 诊断**：每 `state_hash_ticks=50`（`H=50`）tick 只上报轻量 **`StateHash`/`PartsHash`**（`StateHash{tick, world_hash(轻量增量状态哈希), parts}`，`PartsHash{tick, roster, fauna, custody, jobs, realms, terrain, rng}`）；全图 `world_hash = blake3(全图事实)` 仅在存档/回放检查点/失步诊断等低频点计算（默认每 `world_hash_ticks=400` tick 或命令驱动 `HashCadence`），**禁止每 50 tick 全图 `world_hash`**（save-bench 1024² 23.2 ms / 2048² 93.7 ms；R0 v0.3.1 `C-02/SYS-0086`、`C-03/TYPE-17`、M-08-2）；每端保留 64 tick `SyncRing`；失步端冻结、写 `.wbd` 证据包（meta/save_prev/commands/hash_reports/sync_ring/perf）、发 `ResyncRequest`；默认只重同步失步端，`net.pause_on_desync` 仅调试/赛事。依据：`13-widelands:src/logic/game.h:67-107,475-508`（32 段摘要 MD5、`.wss/.wse`）、`17-project-alice:src/gamestate/system_state.cpp:5592-5628`（blake2b 校验和）、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.4。
5. **快照 cut-over 四件套**：`SnapshotBegin{tid, epoch, tick, seq, total_bytes, sha, chunk_count}` → `SnapshotChunk`（独立 lane，48 KiB/块，≤2 块/tick）→ `SnapshotEnd` → `wb_save::load` 九步校验于临时世界、全部通过才 `mem::swap` → `Ack` → 按 `commit_tick` 重放缓冲；`Epoch` 不匹配即丢弃、未加载前 `_appliedEpoch=0` 不应用任何镜像；缓冲上限 50,000 条或 120 s 超时则重新请求；接收端校验 `total_bytes ≤ 512 MiB`。快照就是 `wb_save` 全量存档字节，不做周期性全量快照。依据：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-160,812-830,878-910,930-938,2668-2693`、`src/Shared/Protocol/Packets.cs:267-280`、`src/Shared/Protocol/NetProtocol.cs:15-36`、`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.5。
6. **时间与流控**：`Tick(u64)` 是唯一世界时钟；倍速只改变每实时秒 tick 数，不改规则与哈希；暂停/单步/变速仅排序者可发（带 `commit_tick`）；慢端发 `FlowControl{backlog_ticks}`，排序者按 `net.elastic=true` 小步加速或 `max_lag_ticks=10` 后暂停等齐；`commit_tick` 按 tick 而非墙钟定时。依据：`reports/13-widelands/DEEP_DIVE_economy_lua_network.md` §3.4（`NetworkTime`）、`17-project-alice:src/network/network_containers.hpp:50-70`（30 天减速/90 天踢出）。
7. **角色与迁移**：`Role{Host, Player, Spectator}` + `Authority` 抽象；主机迁移（P2 默认关闭、协议预留）按 `(applied_tick 最高, peer rank 最小)` 选新排序者，广播 `Takeover{new_epoch, from_tick, new_host}`，`seq` 续接；epoch 用 `u64` 并持久化，晋升时继承当前 epoch（修正 34 的 `byte` epoch 未继承缺口，`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:168-171,2806-2827`、`src/Server/Rooms/RoomManager.cs:147-181`）。
8. **明确不做**：不在 P0–P2 做客户端预测写入/回滚（SS14 级，`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`）；不做周期性全量快照；不把 JSON 当线协议、不用 `string.GetHashCode()` 当指纹（`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:731-734,1871-1893`）；不让网络线程直接持有 `World`；不在单机分支之外另写“联机专用模拟”；不做去中心化 P2P；不把状态同步当默认。

**适用边界**：2–8 人合作/共同上帝、延迟 100–300 ms、数据 Mod 为主、要求回放/撤销/调试同构的 P2 房间；不适用于“公开服防作弊”“百万实体大观众”“Mod 大量依赖非确定性脚本”——这些场景走备选路线 1/2。

**与已有蓝图的接口**：命令类型落 `wb_api`，会话/传输落 `wb_net`，`wb_sim` 不依赖 `wb_net`；`wb_save::encode_full` 即快照源；`wb_headless replay --compare` 作为失步复现工具；`net.*` 配置项默认值见 `synthesis/blueprint/research-multiplayer-mod-llm.md` §2.11。

## Alternatives considered

**备选 1：服务端权威状态同步（`12-mindustry`、`14-space-station-14`、`16-veloren`）。**
最强论据：不依赖确定性，允许非确定 Mod/脚本；客户端可即时反馈；`12-mindustry` 用 200 ms 实体快照（≤800 B 切片）+ `@SyncField` 插值（`alpha=min(dt/spacing,2)`）+ 输入校验 `maxMove=elapsed/1000*60*maxSpeed*1.1` 在真实多人 RTS 中跑通（`12-mindustry:core/src/mindustry/core/NetServer.java:40,848-851`、`annotations/.../entity/EntityIO.java:215-231`）；`14-space-station-14` 用 `Dirty` + PVS（25/32.5、16 瓦片、50-200-250 预算）+ 预测回滚支撑数百子系统与上百玩家（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:436-448`、`CVars.cs:287-300`）；`16-veloren` 用 Region 订阅 + 7 档距离降频 + `InterpBuffer` 支撑开放世界（`16-veloren:server/src/sys/entity_sync.rs:246-298`）。否定理由：① 对 1024²、数万实体的上帝模拟，状态同步需要 PVS/分区/预算/插值/预测回滚等 SS14/Veloren 级工程，成本远高于锁步；② 自研内核已为回放/撤销/确定性付了成本，锁步是顺带收益，且命令带宽与实体数无关；③ 上帝操作是低频、全局、可等待的，不需要逐帧预测。故列为备选/观战路线（协议层保留 `Authority` 与 `Delta`/`SyncObject` 接口，不提前实现）。

**备选 2：权威主机镜像（`34-worldbox-multiplayer` 的 King/Follower）。**
最强论据：不要求任何确定性，闭源 WorldBox 也能“外挂式”联机；单写者全序消解冲突（King 消息 fan-out、非 King 只转 King，`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-350`）；快照四件套（`SnapshotMark` + 缓冲 50,000 + 重放 + Epoch）与晋升自愈（`RaiseIdCounters`、清脏 zone、重置 AI，`GameHooks.cs:786-861`）已在真实产品验证思路；`synthesis/blueprint/research-multiplayer-mod-llm.md` §2.1.4 也承认它是“更稳的第一阶段路线”。否定理由：① 自研拥有模拟源码，不必靠逐写入口拦截（34 的 94 处 Harmony 补丁与“只关 AI 不够”的血泪，`GameHooks.cs:680-704`）；② 镜像端只发意图等完整往返，且无服务端防作弊；③ 晋升/迁移需要完整清理清单，34 自身还留有 epoch 继承缺口（`MirrorManager.cs:168-171`、`RoomManager.cs:147-181`）；④ 对自研它只对“非确定 Mod 房间/观战/闭源宿主”有优势。故仅作为 `state-sync only` 房间与观战兜底。

**备选 3：客户端预测 + 回滚（`14-space-station-14`/`15-ss14-docs`）。**
最强论据：把操作延迟隐藏到零，交互手感最好；SS14 把“可预测性”做成一等约束，`PlayPredicted/PopupPredicted/PredictedSpawn*/PredictedDelete*`、`ApplyingState` 守卫、预测随机按 `NetEntity+tick` 播种、`IRobustCloneable` 深拷贝形成完整方法论（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:15-40,543`、`14-space-station-14:.../ClientGameStateManager.cs:637,704`）。否定理由：① 要求所有可预测状态可完整序列化且 `ComponentHandleState` 幂等，所有依赖先 Shared 化；② 每 tick 无条件 `Dirty` 会毁掉性能（`prediction-guide.md:433`）；③ 上帝模拟无需毫秒级反馈，成本与收益不成比例。故不采用；仅保留本地笔刷/光标预览（不改 `World`）。

**备选 4：去中心化 P2P 锁步 / 回合式 Actor 网络（`19-citybound` 的 kay）。**
最强论据：无需中心服务器，NAT 与主机分配问题看似省掉；`19-citybound` 用 kay 以 turn 为网络单位、批消息（默认 500,000 字节）、落后超 `ok_turn_dist` 跳回合，证明了“服务端权威 + 语义下行 + KnownState 增量”的另一条路（`19-citybound:cb_browser_ui/src/lib.rs:40-70`、`cb_planning/src/lib.rs:146-160`、`reports/19-citybound/REPORT.md:569-578`）。否定理由：① P2P 仍需选排序者并处理迁移与 NAT，复杂度不降反升；② kay 网络无预测/权威纠正/并发编辑合并，且外部 crate 源码不可得，不适合作为海量个体同步模板；③ 自研已有明确排序者角色，单主机即可。故不采用。

## Consequences

**收益**
- 与已锁定的确定性内核/存档/回放/撤销完全对齐：联机只是“命令日志 + 周期哈希 + 快照字节”的外层，`step_world` 唯一，单机与联机同构，回放即多人录像。
- 带宽与实体数几乎无关（只发命令/哈希/快照块），1024² 世界 + 数万实体无需 PVS 级工程即可 P2。
- 失步可诊断：分部件哈希 + 64 tick 事件环 + `.wbd` 证据包 + `wb_headless replay --compare`，把线上事故变成离线可复现用例。
- 重连/中途加入与存档共用 `wb_save` 九步读档与 `mem::swap`，不另养序列化；快照四件套与 Epoch 门控防止旧世界消息污染新世界。
- 协议层把“权威/排序者”做成角色，未来切到状态同步/观战只需换传输执行端，不推翻命令/事件模型。

**代价与已知上限**
- 确定性成为 Mod/脚本硬约束：脚本不得引入墙钟、浮点随机、哈希随机、无序遍历；非确定 Mod 房间必须标记 `state-sync only` 或拒绝（strict 房）。
- 操作延迟 ≈ RTT + `D` tick；高倍速下 `D` tick 的墙钟时间变短（100× 时 2 tick=20 ms），命令可能晚到多次 tick；需本地笔刷预览缓解。
- 中途加入必须走整世界快照重载，有卡顿与内存峰值（34 的 `WorldSync.Load` 一次性分配 `TotalBytes`）；1024² 世界快照体积/耗时未实测。
- 反作弊只到“意图合法性”级；各端都有完整世界，无法防止改内存看全图——仅适合合作向。
- 失步排查是长期线上负担；新系统/新脚本一旦引入不确定调用即线上事故，必须靠 CI 双实例对拍、`deny` lint、`replay --compare` 兜底。
- 主机迁移默认关闭；`net.elastic`/`max_lag_ticks=10` 在 10 Hz 内核下的手感未验证；`content_hash` 握手与 Mod 策略（strict/display_only）为设计裁决，无项目直接实现。

**触发重访的信号**
- 出现大量依赖非确定性脚本的 Mod，或需要公开服防作弊/大观众 → 启动备选 1（服务端权威状态同步 + PVS + 插值），并把该房间标记 `state-sync only`。
- 玩家反馈操作延迟明显或高倍速下命令错位 → 先调 `D` 与 `net.elastic`；仍不够再评估本地预测（仅表现层）或改状态同步。
- 1024² 世界快照 > 数十 MiB 或重连 > 10 s → 启动分块/增量快照（32×32 块分片、后台加载、断点续传）。
- CI 中 `replay --compare` 出现无法解释的哈希漂移 → 暂停联机发布，按分部件哈希定位并补 `.wbd` 回归用例。
- 需要主机迁移 → 先补 epoch 继承（`u64` 持久化）与清理清单（id 高水位、AI、销毁队列、脏引用、随机计数），再开 `allow_host_migration`。
