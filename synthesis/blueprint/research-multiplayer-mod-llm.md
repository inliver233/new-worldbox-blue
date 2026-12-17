# 联机、Mod 架构与 LLM 叙述层研究报告

> 落点：蓝图新增章 `23-多人联机与Mod架构.md`（上半联机、下半 Mod）与 `24-LLM叙述层可选架构.md`，并补充草案 `12-确定性存档与重放.md`、`02-技术栈与架构.md` 的接口衔接（MM 清单见 §5.4）。本文不改蓝图正文。
> 证据约定：文中 `project_id:路径:行号` 形式的锚点**转引**自对应 `reports/<id>/ESSENCE.md`、`SUMMARY.md`、`DEEP_DIVE_*.md` 等已核实报告（本轮未重新打开 `repos/` 源码逐行复核，引用时保留原报告行号；下游融合前建议抽检 `[待验证]` 项）；`[推断]`/`[归纳]` 为本报告的设计推论；`[待验证]` 为原型阶段必须实测的事项。
> 基线约束：遵守 `SHARED_CONTEXT.md`（Rust 内核 + Bevy 仅视图层、SoA+generational index、单线程独占 World、无状态 RNG 流、`OrderKey`、命令 `seq` 去重 + `epoch` 作废、`wb_save` 二进制存档 + blake3、读档九步）与 `00-baseline-review` 的融合规范（修改三件套、锚点格式、`SystemId` 总表、字段登记簿、骨架四节）。

---

## 0. 结论先行（一页纸）

| 决策项 | 推荐（v0） | 备选 / 演进 | 明确不采用 | 一句话理由 |
|---|---|---|---|---|
| 联机总路线 | **P0–P1 单机确定性必做；P2 上线"主机排序的确定性合作锁步"（host-sequenced lockstep）+ 存档快照重同步** | 权威主机状态镜像（34 的 King-Authoritative，适合非确定性 Mod/观战/大观众量） | 去中心化 P2P 锁步；客户端预测回滚（SS14 级） | 上帝模拟操作低频、可等待、玩家少；12 已为确定性/回放付过成本，锁步几乎白拿；状态同步在大世界带宽线性增长 |
| 权威归属 | "排序者（sequencer）"是**角色**不是代码路径：单机时 = 本地，P2 时 = 房主/专用服，协议不区分 | 未来可平滑把权威迁到无头服务器 | 让每个端自行改世界 | 与 34 的 `IsAuthority` 语义一致，34 已证明"意图/事件分离"可行 |
| 命令模型 | 复用 12 的 `Command{seq,kind}`，增加 `Issuer` 与 `commit_tick`，扩展 `CommandKind::{Player,Mod,Narrative}`；客户端只发 `IntentEnvelope`，由排序者定序广播 `CommandBatch` | 状态同步时同一批命令由权威端执行后广播事件/增量 | 客户端直接改状态；把 UI 状态混进命令 | 12 的 `seq` 去重、`epoch` 作废、重放日志直接复用 |
| 重连/中途加入 | 复用 `wb_save` 全量快照 + cut-over（`SnapshotBegin`→分块→缓冲实时命令→加载后重放）+ `epoch` 门控 | 分片/增量快照（大世界优化） | 周期性全量快照；不等快照加载完就应用事件 | 34 的 `SnapshotMark`/缓冲/重放三件套是正确性关键；34 也证明了周期性快照破坏性大（`MirrorManager.cs:155-159`） |
| 失步诊断 | 周期 `world_hash` + 分部件哈希 + `SyncRing` 事件环 + `.wbd` 证据包；**只重同步失步端**，不冻结全房间 | 调试模式全房间暂停取证（Widelands `.wse` 式） | 靠 `string.GetHashCode()`/反射指纹；失步后静默继续 | 12 §10 的 `world_hash` 与 `diverge` 格式已具备；Widelands 证明"先取证再处理"最省排查成本 |
| Mod 数据层 | RON 内容 overlay：`register → load(inherit + deferred) → patch(Replace/Merge/Append/Remove/Relative) → finalize(校验) → hash`；目录分层 `base / mods/<id> / mods/<id>/interactions` | YAML（SS14 式）或 JSON+Lint（若 Q3 改格式） | 反射读私有成员；运行时改宿主字节码；实例直持资产引用 | CDDA `generic_factory`、SS14 原型继承+Linter、Widelands 两阶段懒加载三案互证 |
| 脚本扩展 | P0–P1 无脚本；P2 先上"字符串指令→强类型 Action 向量"的**数据行为 DSL**；P3 可选 WASM（wasmtime + WIT + fuel）沙箱 | Lua 受限子集（若社区呼声高）；Rhai | DLL 动态库；任意反射；每帧全量 Lua 回调 | Veloren 用 WASM+WIT 约束 Mod 能力；Widelands 热点不进 VM；Porcupine 每慢帧 Lua 回调是性能陷阱 |
| 钩子机制 | 引擎内建稳定订阅点 + "单注入点 + 有序处理器"事件枢纽；处理器只读视图 + 命令出箱；异常隔离 + 预算 | 将来给外部工具的事件镜像 | WorldBox 式 Harmony/反射补丁（31 有 64 处补丁面） | NML 的 Listener/Handler、SS14 定向事件、DFHack init/插件 ABI、Zhulu 补丁登记回查：都指向"引擎提供一等事件" |
| 内建扩展/调试面 | 从 M0 起内建：命令+来源、资产注册与 `list_*`/capabilities、只读 `WorldView`、`Fact` 事件流、钩子注册表、数据 overlay、分阶段 PerfCounter、有界本地调试桥 | 外部 MCP/AI 控制面、UI 扩展 API 到 P2 | 开放私有字段；无界反射桥；跨线程直接触 World | 32 的 3 原语+发现+能力自省、34 的 `IsAuthority`/命名通道、35 的 PerfCounters，全部是"事后补救反射"的正向替代 |
| LLM 定位 | **可选 crate `wb_narrative`**，仅做叙述扩写/编年史/外交角色与独立裁判/传说命名/低频提案；提案→确定性裁决→事件日志；默认关闭 | 本地模型/OpenAI 兼容端点；无 Key 模板兜底 | LLM 直接写状态；LLM 决定战斗/经济/坐标/拓扑/生死；每 tick/每路人调 LLM | 28/29/30 三项目谱系共同底线：LLM 输出不可信、规则独享写权；28 的背景板 NPC 证明氛围可零 LLM |
| 离线可复现 | 录制/回放 LLM 原始响应（blake3 键控）；LLM 输出作为 `ExternalInput` 进输入日志；重放 = seed + 命令 + 外部输入；`test_mode` 失败封闭 | 严格 CI 回放（miss 即失败） | 把 LLM 当随机源；读档后重算评语导致历史翻变 | 三个 LLM 项目的共同空白正是录制回放/超时/预算/schemaVersion；33 的"AI 史官必进快照"是正向样本 |

**一句话给实现者**：联机是"把单机的命令日志搬上网"，Mod 是"把单机的内容加载变成可叠加、可校验、可哈希的 overlay"，LLM 是"在命令日志之外再录一条外部输入"，三者都挂在 `wb_sim` 的命令/事实边界上，而不是各自长出第二套世界模型。

---

## 1. 证据来源、口径与边界

### 1.1 本轮使用的材料

| 主题 | 主要来源（报告工件） | 关键锚点所在 |
|---|---|---|
| 锁步/确定性联机 | `reports/13-widelands/{ESSENCE,SUMMARY,APPENDIX}.md`、`reports/12-mindustry/ESSENCE.md`（警示 B/C） | Widelands `src/commands/cmd_queue.*`、`src/logic/game.*`、`src/network/gamehost.cc`、`src/game_io/replay.cc`；Mindustry `NetServer.java`/`NetClient.java`/`EntityGroup.java` |
| 服务端权威状态同步/预测回滚 | `reports/14-space-station-14/{ESSENCE,DEEP_DIVE_content_subsystems_SUMMARY}.md`、`reports/12-mindustry/ESSENCE.md`（精华 5/6）、`reports/16-veloren/{SUMMARY,ESSENCE}.md`、`reports/19-citybound/SUMMARY.md` | SS14 `ClientGameStateManager.cs`、`CVars.cs`、`PvsSystem.cs`；Mindustry `NetServer.java:1310-1423`；Veloren `entity_sync.rs`、`region.rs`、`interpolation.rs`；Citybound `cb_browser_ui/src/lib.rs` |
| 权威主机镜像（真实先例） | `reports/34-worldbox-multiplayer/{SUMMARY,ESSENCE}.md` | `docs/ARCHITECTURE.md`、`src/Shared/Protocol/*`、`src/Client/Mirror/MirrorManager.cs`、`GameHooks.cs`、`WbmpApi.cs`、`GameServer.cs` |
| 数据驱动 Mod | `reports/18-cataclysm-dda/ESSENCE.md`（精华 9/10/17）、`reports/14-space-station-14/{ESSENCE,SUMMARY,DEEP_DIVE_content_subsystems_SUMMARY}.md`（精华 14/15）、`reports/13-widelands/ESSENCE.md`（精华 7/10）、`reports/10-project-porcupine/ESSENCE.md`（精华 3/4/13/16） | CDDA `generic_factory.h`、`filesystem.cpp`、`init.cpp`；SS14 `EntityPrototype.cs`、`EntitySerializer.cs`、`Content.YAMLLinter`；Widelands `description_manager.cc`、`lua_root.cc`、`production_program.cc`；Porcupine `Parameter.cs`、`PrototypeMap.cs` |
| 脚本/沙箱/插件 | `reports/16-veloren/ESSENCE.md`（精华 19）、`reports/12-mindustry/ESSENCE.md`（精华 16）、`reports/31-neomodloader/ESSENCE.md`、`reports/35-dfhack/ESSENCE.md`、`reports/w06-modloader-wiki/ESSENCE.md`、`reports/33-zhulu-rebuild/ESSENCE.md`（精华 1/8） | Veloren `plugin/module.rs`、`plugin/wit/veloren.wit`；Mindustry `LogicBlock.java`/`LExecutor.java`；NML `ModCompileLoadService.cs`、`ModDepenSolveService.cs`、`ResourcesPatch.cs`、`DataExtension.cs`；DFHack `PluginManager.cpp`、`Core.cpp`、`LuaTools.cpp`；w06 `Mod进阶教程2/6/8`；Zhulu `ZhuluPatchRegistry.cs`、`LlmEmperorService.cs` |
| 被迫反射的教训 | `reports/32-worldbox-mcp/ESSENCE.md`、`reports/31-neomodloader/ESSENCE.md`、`reports/34-worldbox-multiplayer/ESSENCE.md` | MCP `InvokePowerCommand.cs`、`MainThreadDispatcher.cs`、`ConcurrencyGate.cs`、`Permission.cs`、`SaveFileReader.cs`；NML `NeoModLoader.csproj:73-75`；MP `WbmpApi.cs` |
| LLM 世界模拟 | `reports/28-cultivation-world-sim/{ESSENCE,DEEP_DIVE_llm_worldsim_patterns}.md`、`reports/29-phos/ESSENCE.md`、`reports/30-worldbox-llm/{ESSENCE,DEEP_DIVE_lineage_28_29_30}.md`、`reports/33-zhulu-rebuild/ESSENCE.md`（精华 8） | 28 `ai.py`、`actions.py`、`param_options.py`、`action_mixin.py`、`event_storage.py`、`event_renderer.py`、`single_choice/engine.py`、`utils/llm/client.py`、`test_mode_fallbacks.py`、`runtime_mode.py`；29 `ai_service.py`、`game_engine.py`、`routers/game.py`；30 `server.js`、`public/index.html`；33 `LlmEmperorService.cs`、`LlmPromptBuilder.cs` |
| 蓝图基底 | `从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md`、`12-确定性存档与重放.md`、`17-参考资料与学习清单.md`、`synthesis/blueprint/SHARED_CONTEXT.md`、`00-baseline-review.md`、`synthesis/CONFLICT_PRESCAN.md`（G03/G09/G11/G12）、`synthesis/TERMINOLOGY_GLOSSARY.md`（T36–T51） | 见 §5 的接口衔接 |

### 1.2 口径

1. **锚点**：一律写作 `project_id:相对路径:行号`（如 `13-widelands:src/logic/game.cc:1027-1032`），与各报告保持同源；不把 README 宣传语当结论。
2. **术语**：`tick`/阶段/`OrderKey`/`epoch`/`Snapshot`/`Delta`/`BatchHeader` 沿用 12 的定义；`锁步 (lockstep)`、`状态同步 (state sync)`、`单权威镜像`、`预测回滚`、`校验和/失步检测`、`兴趣管理/PVS` 沿用 `TERMINOLOGY_GLOSSARY.md` T36–T51。
3. **不重复造轮子**：凡 12/02 已有的结构（`Command`、`BatchHeader`、`WorldHash`、`load` 九步、`validate()`、`data_hash`）优先扩展而非另起炉灶。
4. **本轮未做**：未编译/运行任何项目；未重读 `repos/` 源码；未做带宽/延迟实测。凡性能/体积数字标 `[待验证]`。

---

## 2. 多人联机（对应 23 章上半）

### 2.1 路线选型：三条路线与对"上帝模拟"的适配

#### 2.1.1 路线 A：确定性帧同步（锁步，lockstep）

**它是什么**：各端只交换"命令"，各自用同一套确定性规则 + 同一随机流重算世界；周期性比对状态哈希；一旦分叉即失步（desync）。

**一手证据（13-widelands）**：
- 唯一延迟调度器是时间轮 `CmdQueue`：按 `(duetime, category, serial)` 排序、65536 桶、逐毫秒步进，每执行一条命令前向同步流写 `kRunQueue(duetime, cmd.id())`（`13-widelands:src/commands/cmd_queue.h:28-46,51-96`、`src/commands/cmd_queue.cc:73-129`）。
- 随机统一走 `Game::logic_rand()` 并写入同步流 `kRandom`（`13-widelands:src/logic/game.cc:1027-1032`）；`SyncWrapper` 以 32 段环形缓冲算 MD5，覆盖 `kRunQueue/kProcessRequests/kStartTransfer/.../kRandom/kCmdAct/kBattle`（`13-widelands:src/logic/game.h:67-107,477-509`）。
- 主机每 `SYNCREPORT_INTERVAL` 发 `NETCMD_SYNCREQUEST`，各端定时回 `NETCMD_SYNCREPORT`；不一致即写 `.wse` 同步流、广播 `INFO_DESYNC` 并暂停（`13-widelands:src/network/gamehost.cc:2105-2180`、`src/network/gameclient.cc:1138-1147`）。
- 三层命令契约：`Command`（可带 `duetime`）→ `GameLogicCommand`（必须可存档、确定）→ `PlayerCommand`（带 `sender_` 与 `cmdserial_`，由主机分配并广播）（`13-widelands:src/commands/command.h:37-122`）。
- 回放 = 内嵌初始存档 + 命令日志 + 每 200 ms 写一次 MD5（`13-widelands:src/game_io/replay.cc:53-268`、`cmd_replay_sync_write.cc:27-32`）；`NetworkTime` 做弹性时间（落后加速、超前等待）；不支持中途加入。
- **同路佐证**：`17-project-alice` 命令总线 lockstep + 每 tick checksum（`CONFLICT_PRESCAN.md` G03）；`12-mindustry` 早期尝试"同步随机种子"失败并被作者否决——注释自认 "far from a guarantee"，`Team.java:49-59` 还得手动调 3 次 `Mathf.random()` 抵消偏移（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`、`ESSENCE.md` 警示 B）。

**适用边界**：输入少、模拟确定、带宽敏感、回放同构；对"任何一处非确定性"零容忍（容器迭代顺序、浮点、本地时钟、全局 RNG 调用次数）。**对自研的意义**：12 的无状态 `stream(seed, sys, entity, tick, salt)`、`OrderKey`、八阶段固定顺序、`world_hash`、`--replay` 测试正是锁步的全部前置条件——**我们已经为单机回放/撤销付了这笔钱，锁步是顺带收益**。

#### 2.1.2 路线 B：服务端权威状态同步（state sync）

**它是什么**：唯一权威端跑模拟，把状态（快照/增量/字段补丁）发给客户端；客户端不（或只做表现层）重算。

**一手证据**：
- **Mindustry**：服务端 `NetServer.sync()` 按 `snapshotInterval` 发 `stateSnapshot`（带 `wave/wavetime/enemies/paused/gameOver/seconds()/tps/rand.seed0/seed1/每队核心物品`）与 `entitySnapshot`（`id(int)+classId&0xFF(byte)+beforeWrite()+writeSync(...)`，累计 > `maxSnapshotSize=800` 字节即切包，走**不可靠 UDP**）（`12-mindustry:core/src/mindustry/core/NetServer.java:1130-1176,1254-1259,1310-1423`）；客户端按 `Groups.sync.getByID(id)` 找实体、无则新建并 `readSync/snapSync/add`（`NetClient.java:523-557`）；生成代码把同步字段写进 `_TARGET_` 并保留 `_LAST_`，`alpha = min(timeSinceUpdate/updateSpacing, 2f)` 做 `lerp/slerp`（`EntityIO.java:131-231`、`SyncComp.java:34-41`）。客户端每 66 ms 发 `clientSnapshot`（输入+预测位置+建造计划+视野），服务端做 `snapshotID` 去旧、NaN 归零、`allowAction` 校验、移动限速 `maxMove = elapsed/1000*60*maxSpeed*1.1`、偏离过大 `Call.setPosition` 纠偏（`NetServer.java:755-903`）。作者把方块同步降到 6 秒、血量 0.5 秒批量（`NetServer.java:41-44,1103-1128,1351-1377`）。
- **SS14（预测回滚）**：任何组件修改调 `Dirty(uid, comp)` 记 `LastModifiedTick`（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441`）；客户端收到权威状态后 `ResetPredictedEntities` 只回滚"被预测改过的组件"并重放未确认输入（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`）；PVS 做兴趣管理（`net.pvs_range=25`、区块 16、预算 50/200/250/75、ZSTD 3、20 tick 脏缓冲，`RobustToolbox/Robust.Shared/CVars.cs:287-348`、`RobustToolbox/Robust.Server/GameStates/PvsSystem.cs:202`）；寻路每 tick 256 请求、3 ms 预算（`Content.Server/NPC/Pathfinding/PathfindingSystem.cs:71,78,118`）。代价是每个可预测状态都要可序列化、`ComponentHandleState` 幂等、跨 PVS 延迟同步——**动作游戏级复杂度**。
- **Veloren**：服务器权威 + QUIC；`RegionMap` 以 512×512 方块分区域，`entity_sync` 按距离分 7 档降频（>500² 每 32 tick、>300² 16、>200² 8、>120² 6、>64² 3、>24² 2、否则每 tick）并用 `tick + entity.id()` 错峰（`16-veloren:common/src/region.rs:51-115`、`server/src/sys/entity_sync.rs:246-297`）；客户端 `InterpBuffer<Pos/Vel/Ori>` 插值（`common/src/net/src/sync/interpolation.rs:11-71`）；WASM/WIT 插件（`common/state/src/plugin/module.rs:31-66`）。
- **Citybound**：服务端权威 + `KnownState` 最小增量 + 浏览器 WASM 节点本地程序化几何（`19-citybound:cb_browser_ui/src/lib.rs:66-160`、`cb_planning/src/lib.rs:146-228`）。

#### 2.1.3 路线 C：权威主机镜像（主机制 / King-Authoritative）

**它是什么**：某一名玩家（King/Owner）的客户端跑唯一真实模拟；服务器只是中继/房间管理；其他玩家（Follower）镜像表现并禁用一切本地写入口。是路线 B 的"权威在玩家机上"的特例。

**一手证据（34-worldbox-multiplayer，闭源 WorldBox 的真实外挂先例）**：
- 服务端 `OnMirror` 不解析世界：`room.KingId4 == s.Id4` 的消息广播给其余成员，非 King 的消息只转发给 King（`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-349`、`docs/ARCHITECTURE.md:23-32`）。
- Follower 把 AI/伤害/死亡/地形/火/建造/统计等写入口逐一 Prefix 切断，仅保留移动插值/动画/掉落/弹道/特效视觉子集（`src/Client/Mirror/GameHooks.cs:618-702,786-861`）。
- **三层同步节奏**：离散事件（钩子即时发）+ 分档差分（100 ms 动画、500 ms 年龄/结构、1 s 体征与 60 个 actor 轮转 patch）+ 30 秒对账（清基线、发存活 id 名单，Follower 删多余、`ActorRequest` 补缺）（`src/Client/Mirror/MirrorManager.cs:2240-2245,2310-2448,2453-2528`）。
- **快照 cut-over**：先在同一可靠有序流发 `SnapshotMark{transferId,target}`，再在独立 channel 1 以 48 KiB 分块发送（每帧最多 2 块），期间把实时消息拷贝进 `_postSnapshotBuffer`（上限 50,000），加载完成后按序重放；超时 120 s 或满则 `RequestResync`（`MirrorManager.cs:846-928,2657-2801`、`src/Shared/Protocol/NetProtocol.cs:25-35`、`Packets.cs:336-355`）。
- **信封与 epoch**：`MirrorMessage{Kind:u8, SenderId4, Epoch:u8, Payload}`（`Packets.cs:267-279`），`Epoch` 不匹配即丢弃，未加载快照前 `_appliedEpoch=0` 不应用任何镜像（`MirrorManager.cs:930-937`）。
- **晋升自愈**：Follower 升为 King 时 `RaiseIdCounters()` 把各管理器 `id_*` 推到最大 id+1、清脏 zone 建筑、`ResetActorAi`、清销毁队列与悬空引用（`GameHooks.cs:786-861`、`MirrorManager.cs:1994-2154`）。
- **启示与教训**（SUMMARY 摘录）：① 上帝模拟"单权威模拟端 + 事件镜像 + 按需增量快照"是更稳的第一阶段路线；② 不要把周期性全量快照当兜底（作者把 `PeriodicSnapshotSeconds` 设为 0，`MirrorManager.cs:155-159`）；③ 不要"只关 AI"——必须逐入口；④ 不要用 JSON 设置做补丁合并或 `string.GetHashCode()` 当指纹（`MirrorManager.cs:1871-1893,731-734`）。

#### 2.1.4 决策矩阵与推荐

| 维度 | A 锁步（host 排序） | B 服务端权威状态同步 | C 权威主机镜像 |
|---|---|---|---|
| 稳态带宽 | 极低（只发命令，几十~几百 B/s） | 中–高（实体/字段/快照；随实体数与视野线性） | 中–高（同 B，另加元对象与轮转全量） |
| 对延迟的敏感 | 操作延迟 ≈ RTT + 命令延迟（可容忍，上帝操作非动作向） | 客户端可即时反馈（本地预测） | 同 B；Follower 只能发意图等往返 |
| 对确定性的依赖 | **强**（任何不确定 → 失步） | 弱（只需权威端自洽） | 弱 |
| 中途加入/重连 | 需快照（存档传输 + 缓冲重放） | 天然（快照/增量） | 天然但实现重（cut-over） |
| 回放/撤销/单机复用 | **完全同构**（回放=同一条命令日志） | 回放需录制状态流；撤销需另行实现 | 回放靠 King 的存档+事件，不通用 |
| 大世界（1024²+、数万实体） | 友好（状态留在各自内存） | 困难（需 PVS + 分区 + 预算，SS14/Veloren 级工程） | 困难（同一量级） |
| 防作弊 | 弱–中（排序者可校验意图，但各端有完整模拟） | 强（服务端权威） | 弱（权威在玩家机上） |
| Mod/脚本 | 必须全部确定性（脚本受限） | 可容纳非确定性 Mod（只跑在权威端） | 同 B |
| 主机迁移 | 天然（各端同态，hash 一致即可接管） | 需状态转移/自愈清单 | 同 B，34 已给出清理清单 |
| 实现成本（相对 12 的增量） | **低**：命令定序 + 广播 + hash 报告 + 快照重同步 | 高：实体/组件同步、兴趣管理、插值、预测回滚、权限校验 | 高 + 反射/被动模拟清单 |

**推荐（给 `SHARED_CONTEXT` Q4 的答复口径）**：

1. **P0–P1：单机确定性（必做，不叫"联机"）**。把 12 的 D1–D8、`world_hash`、`--replay`、`epoch`、命令 `seq` 去重、输入日志做扎实；这些是后面一切的地基。
2. **P2：预留并上线"确定性合作联机"**，默认协议 = **主机排序的锁步**（host-sequenced lockstep）：
   - 房主（或 `wb_headless serve`）是排序者：收集各端 `IntentEnvelope`，做合法性/权限/限速校验，赋 `seq` 与 `commit_tick = host_tick + D`（`D` 默认 2 tick = 200 ms），写命令日志并广播 `CommandBatch`；
   - 所有端（含房主）在 `commit_tick` 执行同一批命令、跑同一套确定性 sim；
   - 每 `H` tick（默认 50 = 5 s）上报 `world_hash`，失步只重同步失步端；
   - 人数目标 2–8（合作/共同上帝），延迟可忍 100–300 ms。
   - **理由**：① 12 已确立确定性契约，锁步实现的边际成本最低；② 上帝模拟是"低频、全局、可等待"的操作（放灾难、画地形、调时间），不像 FPS 需要预测；③ 1024² 世界 + 数万至 20 万实体的状态同步带宽/兴趣管理是 SS14/Veloren 级大工程，而命令带宽与实体数几乎无关；④ 命令日志天然就是回放/录像/观战/调试素材；⑤ 主机是"排序者"而非"唯一模拟者"，迁移只需选一个 hash 一致的端接任。
3. **代价与上限（必须写进 23 章）**：
   - 确定性成为 Mod/脚本的硬约束：脚本不得引入墙钟、浮点随机、哈希随机、无序遍历；数据 Mod 必须纯数据；非确定性 Mod 的房间标记 `state-sync only`（走备选路线）。
   - 操作延迟 = 网络往返 + `D` tick；100× 倍速下命令延迟换算成 tick 需按步长缩放 `[待验证]`。
   - 中途加入必须走快照 + 缓冲重放（不能像状态同步那样随时接纳）。
   - 反作弊只到"意图合法性"级；各端都有完整世界，无法防客户端改内存看全图（合作向游戏可接受）。
   - 失步排查负担：任何非确定性都是线上事故；用分部件哈希 + `.wbd` 证据包兜底（§2.4）。
4. **备选（不废弃）**：若 P2 后发现 Mod 生态大量依赖非确定性脚本，或要支持观战/大观众/专用服，可切到**权威主机状态同步**。协议层因此把"权威/排序者"做成角色，把 `Command`/`Fact`/`BatchHeader` 做成中立数据，切换只换传输执行端（§2.8 的 `Authority` 枚举与消息草案已预留）。
5. **明确不采用**：去中心化 P2P 锁步（NAT 与主机分配 `cmdserial` 没省掉，还多出迁移问题）；SS14 级预测回滚（上帝模拟不需要逐帧预测，且要求所有可预测状态可序列化+幂等回滚，成本与收益不成比例）。

### 2.2 需要同步的状态清单与分层

原则：**锁步下"同步的只有命令与外部输入"**，状态由确定性重算得到；但下表同时标注"若走状态同步（备选/观战/LLM 投影）需要同步什么"，防止将来切换时无据可依。

| # | 状态类别 | 12 存档段 | 锁步下是否需要传输 | 状态同步下形态 | 备注 |
|---|---|---|---|---|---|
| 1 | 时钟 `tick/epoch/seq`、`Speed/Pause` | 段 5 | 仅命令（`SetSpeed/Pause/Step`）+ 每批 `commit_tick` | 头部 + 事件 | 倍速不改变规则，只改每实时秒的 tick 数（§2.6） |
| 2 | 随机状态（`world_seed`） | 段 17 | 否（各端同 seed 重算；salt 计数器由调用顺序决定） | 快照带 seed（供迁移后继续） | 12 的无状态流 `stream(seed,sys,entity,tick,salt)` 是锁步友好的关键 |
| 3 | 地形（32×32 块 RLE） | 段 18 | 仅命令（神力/灾害的地形改写在命令里） | 块级哈希 + 脏块 RLE 增量 | 大世界最大的数据；锁步下 0 带宽 |
| 4 | 名册热列（`Roster`） | 段 7 | 否（命令驱动） | 实体 delta/patch（Mindustry `entitySnapshot`、34 的 actor patch） | 位置/血量/动画由客户端插值 |
| 5 | 传记冷页、BeliefStore、Fact | 段 7/12/14 | 否 | 按需/不传（观战面板按需拉） | 单机也是冷段按页读 |
| 6 | 亲属、容器（`custody`）、预留、工序、出站消息、交通、政权 | 段 8–11、13、15、16 | 否 | 变更事件 + 低频对账 | 34 的"结构对象注册表 `ObjReg`"可编译期为 `SyncObject` trait（`MirrorManager.cs:578-632`） |
| 7 | 玩家意图命令 | 命令日志（重放用） | **是**（唯一必需项） | 是（客户端输入→权威端校验） | `IntentEnvelope` |
| 8 | 外部输入：控制台/脚本/LLM 提案 | 输入日志（新增，§5.1） | 是（只有排序者能产生） | 是（权威端产生后广播） | 详见 §4.5；锁步下各端重放同一条 |
| 9 | Mod 状态（`mod_data`） | 新增段 20 | 命令驱动（确定性） | 命名空间 patch | §3.5；写入 `content_hash` 校验 |
| 10 | 叙事日志（LLM 生成文本） | 新增段 21 | **否**（展示层；各端可各自展示或收权威广播） | 权威端广播 `NarrativeRecord` | 不进 `world_hash`，但进存档与回放包（§4.4） |
| 11 | 设置/偏好/镜头/选中/UI/快捷键/音量 | 不入档 | 否（本地） | 否（本地） | 12 §5 规则 5：镜头、帧率、UI 不进入内核 |
| 12 | 寻路缓存、空间桶、插值缓冲、渲染缓存 | 不入档（派生） | 否 | 否（各自重建） | 32 的教训：不要为了外部工具把派生缓存当状态同步 |

**兴趣管理（仅状态同步/观战需要）**：上帝视角的"可视集合"由镜头矩形 + 图层决定；可参考 SS14 PVS（区块 + 优先级 + 每 tick 进入配额 50/200/250，`CVars.cs:287-348`）与 Veloren 距离分档降频（`entity_sync.rs:246-297`）。锁步不需要它，但**快照传输**可按 32×32 块分片（`wb_save` 地形已是分块 RLE），便于进度显示与断点续传。

### 2.3 命令模型

**12 的现状**：`Command { seq: u64, kind: CommandKind }`，`CommandKind { Pause, Step(u32), Speed(u8), Undo(u32), Load, SwitchWorld, Power(PowerOp), Export }`；模拟侧 `last_seq` 去重，`seq <= last_seq` 丢弃并回执 `Duplicate`；暂停/撤销/读档/换世界作废在途并 `epoch += 1`（`12-确定性存档与重放.md` §5）。缺口：没有"谁发的"、没有"在哪一 tick 生效"、玩家/Mod/叙述三类来源混在 `Power` 里、没有拒绝回执。

**扩展设计（向后兼容的加法）**：

```rust
// 建议放 wb_api（§5.2），12 的 wb_core/wb_sim 引用它
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
pub enum Issuer {
    Local,                 // 单机本地玩家/UI
    Player(PeerId),        // 联机玩家
    Mod(ModId),            // Mod 钩子/脚本（经裁决）
    Narrative(NarrativeId),// LLM 叙述层提案（经裁决）
    Replay,                // 回放注入
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Command {
    pub seq: u64,          // 权威（排序者）分配的全局单调序号；单机 = 本地
    pub commit_tick: Tick, // 生效 tick；单机 = 当前 tick；联机 = host_tick + D
    pub issuer: Issuer,
    pub kind: CommandKind,
}

pub enum CommandKind {
    // —— 12 已有 ——
    Pause, Step(u32), Speed(u8), Undo(u32),
    Load(PathBuf), SwitchWorld(WorldId), Export(PathBuf),
    Power(PowerOp),
    // —— 新增 ——
    Player(PlayerCmd),     // 玩家世界写入（神力/地形/刷怪/外交/Mod 面板操作…）
    Mod(ModCmd),           // Mod 命令，命名空间化
    Narrative(NarrativeCmd), // 叙述层经裁决后的动作（通常只是写叙事事实或极小的白名单效果）
    Net(NetCmd),           // 会话控制：RequestResync / Handover / Hello 等（不进 world_hash）
}

pub struct PlayerCmd {
    pub player: PeerId,
    pub client_seq: u64,   // 客户端本地单调，用于幂等去重
    pub op: PlayerOp,
}
pub enum PlayerOp {
    Power { power: PowerId, x: i32, y: i32, radius: u16, pulses: u16, x2: Option<i32>, y2: Option<i32> },
    Brush(BrushOp),        // 地形笔刷（与 12 的 PowerOp 对齐）
    Spawn { asset: AssetId, x: i32, y: i32, count: u16 },
    SetRealmOp(RealmOp),   // 外交/政令（白名单操作）
    Ping { x: i32, y: i32 },
}

pub struct ModCmd { pub mod_id: ModId, pub op: u16, pub payload: SmallVec<[u8; 16]> }
pub struct NarrativeCmd { pub task: NarrativeTaskId, pub action: NarrativeAction } // 白名单
```

**意图（客户端→排序者）与命令（排序者→全体）分离**：

```rust
pub struct IntentEnvelope {
    pub client: PeerId,
    pub client_seq: u64,   // 每客户端单调；用于去重与公平排序
    pub sent_tick: Tick,   // 客户端观察到的最近已确认 tick（用于延迟换算/防 replay）
    pub epoch: u64,        // 客户端已应用的 epoch；不匹配直接拒绝
    pub op: PlayerOp,
}
```

**排序者（`CommandSequencer`）的职责**：
1. 认证/权限（`Role ∈ {Host, Player, Spectator}`；参考 32 的 `Permission` 位掩码，`Session/Permission.cs:5-60`；34 的 King/Admin/Player，`Rooms/RoomManager.cs:147-181`）；
2. 去重（每 `client_seq` 只收一次；`epoch` 不匹配丢弃）；
3. 合法性与限速（目标格可写、成本/冷却、每玩家每秒命令数上限、payload 大小上限）→ 失败回 `Reject { client_seq, reason }`（新增回执变体，不产生 `Command`）；
4. 赋 `seq = next_seq++`、`commit_tick = max(host.tick + D, min_commit_tick)`；同一 `commit_tick` 内按 `(issuer_rank, client_seq, kind_tag)` 稳定排序（`OrderKey` 的 `priority` 位可复用）；
5. 写命令日志（= 回放日志）并广播 `CommandBatch { epoch, from_seq, to_seq, commit_tick, cmds }`；
6. 在 `Phase::Command` 只应用 `commit_tick == current_tick && seq == last_seq + 1` 的命令；`seq` 缺口 → 请求补发/回退到快照（`prev_seq` 思想，同 12 §6 的 `BatchHeader`）。

**为什么不让客户端直接发 `Command`**：34 证明 Follower 只发意图（`GodPower` 意图→King 执行→广播结果，`MirrorManager.cs:313-353,951-954`）；排序者统一赋 `seq` 才能保证各端命令顺序逐字节一致（Widelands `cmdserial` 由主机分配，`13-widelands:src/logic/game.cc:850-868,1039-1064`）。

**Mod 与叙述层的写入**：Mod 钩子/脚本与 LLM 提案都不直接改 `World`，只把 `ModCmd`/`NarrativeCmd` 投进 `CommandOutbox`，由模拟线程在 `Adjudicate` 阶段按 `Issuer` 权限与预算裁决后并入下一 `Command`（单机等同于本地命令；联机时必须由排序者端点产生——**远端客户端的 Mod 不得直接写入**，与 34 的 `WbmpApi` 通道路由一致，`WbmpApi.cs:23-122`）。Mod 的跨端通道用命名空间 `ModChannel`：权威端→全体为权威事件，Follower→权威端为请求（34 `PLUGINS.md:76-84` 的路由语义，但需加 schema/大小/频率限制，34 的不足见 `ESSENCE.md` 精华 12）。

<!-- PART2 -->
