# 23 多人联机与Mod架构

> 文档版本: v0.1（R1 初融） | 最近修订: 2026-12-17 R1（R1-CH23） | 主责: R1-CH23 | 上游: 00 §2 铁律、01 §5 X8/S4、02 §2/§4/§5（crate/`wb_api`/`SystemId`）、12 §5/§6/§8/§10（命令/段表/`world_hash`/NWRP）、13 §1.3/§5/§13（预算/分频/门禁）、20（`CreatureDef`/规则 DSL）、21（`PowerOp`）、24（`NarrativeRecord`/`ExternalInput`）、CONTRACTS-R0 v0.2 | 下游: 11（Mod 工具栏与调试面）、14/26（测试 ID 与用例登记）、16（C6 可选后置）、27（术语/D-T 台账）
> 落点：`wb_api`（`Issuer`/`Command`/`CommandBatch`/`HookHost`/`HookId`/`PeerId` 等纯类型）、`wb_mod`（清单/依赖求解/overlay 五阶段/补丁/`mod_data` 编解码/`SystemId` 分配）、`wb_net`（传输抽象/会话/`CommandSequencer`/`SnapshotService`/Epoch 门控/重连）、`wb_sim` 的 `HookDispatch` 注入点与 `CommandOutbox` 裁决、`wb_headless`（`net-loopback`/`serve`/`--validate-mods`）。`wb_script` 为保留名、**不创建**（〔R0:C-03/CRATE-06〕；I-01 裁决 B adopted）。
> 一句话结论（2026-12-17 R1 初融）：**联机 = 把单机的命令日志搬上网——P0–P1 单机确定性由 12 章承担，P2 默认“主机排序的确定性合作锁步”（客户端只发意图 → 排序者赋 `seq`/`commit_tick = host_tick + D` → `CommandBatch` 广播 → 各端同一 `step_world` 重算）+ `wb_save` 快照 cut-over 重连；Mod = 把单机的内容加载变成可叠加、可校验、可哈希的 overlay——RON 五阶段 + 闭集补丁 + H01–H19 钩子，脚本化 Mod 运行时 deferred。两者按 01 X8 定位为 SHOULD/可选架构扩展，不进 MUST 主线，不开新预算行。**
> 原稿状态：本文件为 R1 新增章节（19 份 v0 草案中无 23 章）；v0.1 于 2026-12-17 新建，配套长表见同目录 `23-多人联机与Mod架构.fusion-notes.md`。

## 0. 一句话结论与范围

**一句话**：本章是**联机协议（P2 主机排序锁步 + 快照 cut-over + 失步诊断）、Mod 数据 overlay（五阶段 + 闭集 `PatchOp` + 热重载三档）、扩展钩子（H01–H19 + 只读视图 + 命令出箱 + 预算/隔离）与脚本扩展边界（五条硬约束 + deferred）**的唯一 owner 章；字段偏移、`SystemId` 数值、存档段号、性能预算数字一律引 `CONTRACTS-R0.md`（写作 `〔R0:C-0x/…〕`）与 02/12/13 章，不复制第二份定义。

**目标**（每项都落到可施工对象）：

| # | 目标 | 落点 |
|---:|---|---|
| G1 | 给出联机三条路线 + 预测回滚的对照与裁决（P2 默认锁步；其余只作备选/不做），写明最强论据与重访条件 | §1 |
| G2 | 命令模型（意图/命令分离、`commit_tick`/`issuer`、排序键、去重/限速/拒绝）、周期哈希与失步诊断、快照 cut-over 重连、时间/流控、配置 | §2、§7.4 |
| G3 | 数据 Mod：目录与清单、依赖求解与事务式启用、overlay 五阶段、继承与闭集 `PatchOp`、校验、哈希与来源追踪、热重载三档、命名空间 | §3 |
| G4 | 脚本边界：五条硬约束、deferred 口径与重访触发条件、若重访的 WASM 草案与 M-05 后端口径；`prototype/script-bench` 证据归档 | §4 |
| G5 | 钩子：H01–H19 清单与 v0 必建子集、`HookDispatch` 排序/冻结/异常隔离/`Fuel`、`WorldView` 只读视图、`CommandOutbox`、沙箱表、内建扩展与调试面 | §5 |
| G6 | 版本四层、存档段 17/19/20（及 3/4/5/6）归属、`mod_data` 与 `world_hash` 注册槽、`content_hash` 握手、资源覆盖 VFS、信任与治理 | §6 |
| G7 | 架构图、线程与 I/O 归属、伪代码、配置项全表、错误与事实 | §7 |
| G8 | 测试（`MP-T`/`MOD-T`/`HK-T` 三组 + 不变量 + 基准引用 + 回归种子）、验收条目、MM 条目落点、风险与不做 | §8、§9、§12 |

**非目标（明确不做）**：

- 不定义 `TerrainBase` 字段/偏移（03/〔R0:C-01〕）、`SystemId` 数值（〔R0:C-02/SYS〕）、存档段号（〔R0:C-03/SAVE〕）、性能预算数字（13/〔R0:C-04〕）；不复制 `CreatureDef`/`RuleDef`（20 章）、`PowerOp`（21 章）、`NarrativeRecord`/`ExternalInput`（24 章）、`PartsHash` 字段表（12 §8）的定义，只引用。
- 不做 LLM 叙述层（24 章）；本章只规定 `Narrative` 作为 `Issuer`/命令负载类/权威广播的接口边界。
- 不做去中心化 P2P、客户端预测写入/回滚、默认状态同步、周期全量快照、主机迁移默认开启。
- 不做脚本化 Mod 运行时：不建 `wb_script` crate、不公开 ABI、蓝图阶段不引入 WASM/Lua/Rhai 运行时；**不把 Lua 写成首选 VM**；不做运行时字节码补丁/Harmony 式拦截/反射读私有成员；**不把 WorldBox 反射 API 当长期契约**。
- 不做联机大厅/账号/中继/工坊下载实现（P3 可选，只列治理原则与重访触发）。

**阶段定位（01 X8；不进 MUST 主线，〔依据: 01 §5 X8；裁决 D-04；I-01 裁决 B；SHARED_CONTEXT §9 M-05〕）**：

| 阶段 | 范围 | 承担章 | 当前状态/门禁 |
|---|---|---|---|
| P0–P1 | 单机确定性：`step_world` 八阶段、`stream()`、`world_hash`、NWRP 回放、双实例对拍 | 12 章（**必做**） | 01 S4；`DA-01…05`；`C-04/GATE-03/15` |
| P2（**本章可选项**） | 主机排序确定性合作锁步 + `wb_save` 快照 cut-over 重连 + RON overlay 五阶段 + 闭集规则 DSL + H01–H19 钩子 | 本章 + `wb_net`/`wb_mod` | 16 C6（Mod/编辑器，可选后置）；01 R-25（非门禁）；feature `net`/`mod`；用例 `MP-T*`/`MOD-T*`/`HK-T*` |
| P3（可选/后置） | 专用服 `wb_headless serve`、观战/权威主机状态镜像、主机迁移、资产按哈希分发、工坊治理 | 本章设计，不在本期范围 | 触发条件见 §9.2；不写进 16 主线里程碑 |
| 脚本化 Mod 运行时 | WASM / 受限 Lua / Rhai | **deferred**（远期可选，不在蓝图书范围） | I-01 裁决 B adopted；重访条件 §4.3 |

**术语（本章使用；T 编号由 27 章统一登记）**：**排序者（sequencer）**＝给意图定序并分配 `seq`/`commit_tick` 的角色（单机＝本地，联机＝房主或 `wb_headless serve`）；**意图（`IntentEnvelope`）**＝客户端 → 排序者的未定序请求；**命令（`Command`）**＝排序者 → 全体的已定序写入，唯一世界写入口；**`commit_tick`**＝命令生效的逻辑刻；**`epoch`**＝批次世代号，失步/重连/交接时递增，旧世代消息一律丢弃；**cut-over**＝快照传输期间缓冲实时命令、加载完成后按序重放的切换协议；**overlay**＝在只读 `base` 内容之上按阶段叠加 Mod 定义与补丁得到的最终内容层；**补丁（`PatchOp`）**＝对已有定义的闭集操作；**钩子（`HookId` H01–H19）**＝引擎内建的单注入点订阅位；**`WorldView`**＝只读、分页、按稳定 ID 排序的世界查询接口；**`CommandOutbox`**＝钩子/扩展唯一的写入出口（产出命令/意图，不直接改世界）；**`Fuel`**＝钩子的确定性工作量预算；**`DataRevision`**＝内容包换包后的修订号，用于派生缓存失效；**`ModData`**＝存档段 20 中按 `ModId` 命名空间化的 Mod 自有状态。

**与相邻章的引用关系（只引不重定义）**：`Issuer`/`Command`/`CommandBatch`/`StateHash`/`SnapshotSource`/`HookHost`/`HookId`/`Observation`/`Intent` 的冻结语义见〔R0:C-03/TYPE-13…19〕；命令/回执/作废/片段表/`.wbd` 取证包/`--llm-replay` 的完整定义见 12 §5.3/§8/§10；crate 依赖与 `SystemId` 总表见 02 §2.1/§5.4；预算与门禁见 13 §1.3/§13 与〔R0:C-04〕；规则 DSL 与 `CreatureDef` 见 20 章；`PowerOp` 见 21 章；`Narrative` 见 24 章。

**任务卡硬要求处置速查**：C-06（所有“分帧/切片”只在同一模拟线程内；网络线程只收发字节、不持 `World`；钩子在模拟线程帧边界同步调用）→ §5.1/§7.2；C-08（`SystemId` 只引〔R0:C-02/SYS〕，本章不新增：`SCRIPT 0x0004` 保留未启用、`MOD(id) 0x8000–0xFFFF`）→ §3.3/§4.4/§6.2；GAP-24（Mod 加载器产品化：清单/依赖/事务启用/本地化/信任分级/调试面；下载站与工坊后置）→ §3.2/§3.3/§5.6/§6.4/§9.2；GAP-04 的 overlay/补丁语义部分（继承、延迟引用、未读字段审计，与 20 章/`wb_data` 对齐）→ §3.4。

---

## 1. 联机路线选型与最强论据

### 1.1 四条路线对照（A 锁步 / B 状态同步 / C 权威主机镜像 / 预测回滚）

| 维度 | A 主机排序确定性锁步（**P2 默认**） | B 服务端权威状态同步（备选） | C 权威主机镜像（备选/观战/非确定房） | 预测回滚（**不采用**） |
|---|---|---|---|---|
| 稳态带宽 | 极低：只传意图/命令/哈希（与实体数几乎无关） | 中–高：实体/字段/快照随实体与视野线性增长 | 中–高：同 B，另加元对象与轮转全量 | 中：输入 + 状态 + 回滚重放 |
| 操作延迟 | ≈ RTT + `D` tick（`D=2`，1× 下 200 ms） | 本地预测可即时反馈（需实现预测/回滚） | Follower 只能发意图等往返 | 本地即时 |
| 对确定性依赖 | **强**（任何非确定 → 失步） | 弱（只需权威端自洽） | 弱 | 需共享逻辑一致 + 幂等回滚 |
| 中途加入/重连 | 需快照 cut-over（存档字节 + 缓冲重放） | 天然（快照/增量） | 天然但实现重（cut-over 四件套） | 天然 |
| 回放/撤销/单机复用 | **完全同构**（同一条命令日志 + NWRP） | 需另录状态流 | 靠 King 存档 + 事件，不通用 | 不适用 |
| 大世界（1024²/2048²、数万实体） | 友好：状态留在各端内存 | 困难：需 PVS/分区/预算/插值 | 同 B 量级 | 同 B 量级 |
| 防作弊 | 弱–中：仅意图合法性 + 限流 | 强：服务端权威 | 弱：权威在玩家机 | 强 |
| 非确定 Mod/脚本 | 必须全部确定性（数据 Mod 天然满足） | 可容纳（只跑在权威端） | 可容纳（只跑在 King 端） | 需权威端一致 |
| 主机迁移 | 天然：各端同态，hash 一致即可接管 | 需状态转移/清理清单 | 同 B，34 已给出清理清单 | 不适用 |
| 实现成本（相对 12 章增量） | **低**：定序 + 广播 + 哈希报告 + 快照重伸 | 高：实体/组件同步、兴趣管理、插值、权限 | 高 + 反射/被动模拟清单 | 很高（动作游戏级） |
| 上帝模拟适配 | **首选** | 备选/观战/公开服 | 备选/兜底/闭源外挂先例 | 不采用 |

**依据**：对照表综合 R-MM §2.1.4、专题 14 K1/路线矩阵、D-04 裁决；C 列证据来自 34-worldbox-multiplayer（闭源 WorldBox 外挂先例，不是确定性帧同步：`docs/ARCHITECTURE.md:23-32`、`GameServer.cs:327-349`、`GameHooks.cs:680-702`、`MirrorManager.cs:2657-2801`）；B 列证据来自 12-mindustry（服务端权威状态同步；`NetClient.java:630-633` 自认同步随机种子 “far from a guarantee”）、14-space-station-14（`Dirty`/预测回滚/`PvsSystem`）、16-veloren（`RegionMap` + 距离分档 `entity_sync`）；A 列证据来自 13-widelands（`CmdQueue` 时间轮 + `logic_rand` 同步流 + `SyncWrapper` 32 段 MD5 + `.wry` 回放）与 17-project-alice（命令总线 + 每 tick checksum）。

### 1.2 裁决与双方最强论据

- **P0–P1：单机确定性（12 章，必做）**：把 12 章的 D1–D11、`world_hash`、NWRP 回放、`epoch`、命令 `seq` 去重、外部输入录制做扎实；这些是联机的地基，不叫“联机”。
- **P2 默认路线＝“主机排序的确定性合作锁步”（host-sequenced lockstep）**〔依据: 裁决 D-04；R-MM §0/§2.1.4；专题 14 K1〕：
  1. 房主（或可选的 `wb_headless serve` 无头进程）是**排序者**：收集各端 `IntentEnvelope`，做认证/权限/去重/限速/合法性校验，赋 `seq` 与 `commit_tick = max(host.tick + D, min_commit_tick)`（`D` 默认 `2` tick），写命令日志并广播 `CommandBatch`；
  2. 所有端（含房主）在 `commit_tick` 执行同一批命令、跑同一套确定性 `step_world`；
  3. 每 `H` tick（默认 `50`＝5 s@1×）上报 `world_hash` 与 `PartsHash`；失步**只重同步失步端**；
  4. 人数默认 `2–8`（`net.max_peers=8`，上限 16），定位为合作/共同上帝，延迟可忍 100–300 ms `[待验证]`。
- **正方（锁步）最强论据**：① 12 章已为回放/撤销付过确定性成本，锁步的边际成本最低；② 上帝模拟是低频、全局、可等待的操作（放灾难、画地形、调时间），不像动作游戏需要预测；③ 1024²+、数万实体的状态同步带宽与兴趣管理是 SS14/Veloren 级大工程，而命令带宽与实体数几乎无关（专题 14 C3）；④ 命令日志天然就是回放/录像/观战/调试素材（13-widelands `.wry`、17-project-alice 命令总线）；⑤ 主机是“排序者”而非“唯一模拟者”，各端同态，迁移只需选一个 hash 一致的端接任。
- **反方（服务端权威状态同步/权威主机镜像）最强论据**：① 若 Mod 生态大量依赖非确定性脚本，锁步的“全端必须确定”会变成硬伤（专题 14 K1 反方）；② 公开服防作弊强、慢端不影响他人（SS14/Veloren/Mindustry 均专用服权威）；③ 对观战/大观众/“玩家离开世界继续演化”天然友好；④ 34-worldbox-multiplayer 证明在闭源/非确定宿主上“单权威模拟端 + 事件镜像 + 按需增量快照”更稳（34 SUMMARY 五大精华 1–5）。**处置**：保留为**协议层可切换的角色**（`Authority` 抽象 + 中立数据 `Command`/`Fact`/`BatchHeader`），不进入 P0–P2 主线；若 P2 后 Mod 生态或观战需求成立再立项（重访触发见 §9）。
- **明确不采用**：
  - **去中心化 P2P 锁步**：NAT 穿透、主机分配 `cmdserial`/`seq` 没省掉，还多出迁移与作弊面；自建 P2P 不是 P2 目标（专题 14 K1；R-MM §2.1.4）。
  - **客户端预测写入/回滚**：SS14 级复杂度（`_pendingInputs` 重放 + `ResetPredictedEntities` 回滚被预测改过的组件 + `ComponentHandleState` 幂等恢复，`ClientGameStateManager.cs:637,704`；预测指南），要求所有可预测状态可序列化且回滚幂等；上帝操作不做本地预测写入，只做**本地笔刷/光标预览**（仅表现，不改 `World`）（专题 14 C11）。
  - **默认状态同步**：`net.interest_mode` 默认 `none`；状态同步/观战只作备选接口预留；不做周期全量快照（34 把 `PeriodicSnapshotSeconds` 设为 0，注释 “far too disruptive”，`MirrorManager.cs:155-159`）。
- **先例边界必须写清**：
  - 34-worldbox-multiplayer **不是确定性帧同步**：King 客户端跑唯一真实模拟、Server 只路由（King 消息 fan-out、非 King 只转 King，`GameServer.cs:327-350`）；Follower 用约 51–94 处 Harmony 补丁（口径不同）逐写入口拦截 AI/伤害/死亡/地形/火/建造/统计（`GameHooks.cs:618-702`）并只跑视觉子集；三层同步＝事件 + 100 ms 动画/500 ms 年龄结构/1 s 体征与每秒 ≤60 个 actor 轮转补丁 + 30 s 对账（`MirrorManager.cs:2240-2448,2453-2528`）。它的价值在**快照 cut-over 四件套、Epoch 门控、意图/事件分离、晋升自愈清单**；其教训（周期快照破坏性、只关 AI 不够、JSON 补丁合并与 `string.GetHashCode()` 不可靠、`byte` epoch 主机继承不迁移、无服务端防作弊/限流）分别落进 D-23-03/04/05、§2.2/§2.4/§2.7 与 §9。
  - 12-mindustry 是**服务端权威状态同步**（`NetServer.sync()` 按 `snapshotInterval` 发 `stateSnapshot`/`entitySnapshot`，单包 ≤800 B 切片走不可靠 UDP，客户端按 id 查表新建/`readSync` 并 `lerp/slerp` 插值，`NetServer.java:1130-1176,1310-1423`；`EntityIO.java:131-231`），**不是锁步**（`EntityGroup.fixedUpdate` 无调用；`Logic.update` 变步长，`DEEP_DIVE_netcode_entityc.md` §3.7）；其“同步随机种子”被作者自认不可靠（`NetClient.java:630-633`）。
  - 13-widelands 是锁步先例：三层命令契约（`Command`→`GameLogicCommand`→`PlayerCommand` 带 `sender_`/`cmdserial_`，`command.h:37-122`）、`CmdQueue` 时间轮（65536 桶，`cmd_queue.h:28-46`）、`logic_rand()` 写入同步流（`game.cc:1027-1032`）、`SyncWrapper` 32 段 MD5（`game.h:67-107,477-509`）、`SYNCREPORT_INTERVAL=1000` ms（`network_protocol.h:38`）、`.wse` 失步取证、回放 `.wry` = 初始存档 + RNG 状态 + 命令流 + 每 200 ms MD5；同时它是“全房暂停/断连”旧范式（`gamehost.cc:2136-2180`），我们改为默认只重同步失步端（D-23-03）。

### 1.3 代价、上限与适用条件（必须写进实现与验收）

1. **操作延迟**：≈ RTT + `D` tick；100× 倍速下 1 tick＝10 ms，2 tick 仅 20 ms，可能小于 RTT——因此命令**按 tick 而非墙钟定时**，高倍速下令仍可能晚到若干 tick 后才执行（上帝操作非实时，可接受）；本地仅做笔刷/光标预览 `[待验证]` 体感。
2. **确定性成为 Mod 硬约束**：数据 Mod（纯 RON + 闭集补丁）天然确定；若某 Mod 引入非确定源（脚本墙钟/浮点/哈希遍历），该房标记 `state-sync only`（备选路线，P2 不实现）或按 `net.mod_policy` 拒绝加入（strict）；联机严格房要求所有端 `content_hash`（含 Mod 最终 overlay）与 `rule_hash` 一致（D10 测试 `content_mismatch_rejected`）。
3. **中途加入必须走快照 + 缓冲重放**（不能像状态同步那样随时增量接纳）；快照体积默认档 1024² 以地形 18A 压缩后 ≤8 MiB 为上限（12 §13.3；GAP-P13 `[待实测]`）；1024² + 2,000 具名的 LAN 入房目标 <10 s 为 `[待验证]`（R-MM §2.12 MP-T04）。
4. **反作弊只到“意图合法性”级**：各端都有完整世界，无法防客户端改内存看全图；合作向可接受；公开服需专用服 + 意图校验 + 每玩家限速 + payload 上限 + 内容哈希握手，且不做无反作弊说明的公网服务承诺。
5. **失步排查负担**：任何非确定性都是线上事故；用 12 §8 的 `PartsHash` + 本章 `SyncRing`（64 tick 事件环）+ `.wbd` 证据包 + `wb_headless replay --compare` 离线复现兜底。
6. **人数**：默认 `net.max_peers=8`（范围 2–16，`[本稿推断，待验证]`，R-MM §2.11）；超过 8–16 人不在 P2 承诺内。

### 1.4 权威/排序者是“角色”不是代码路径

```rust
// wb_api（与 Issuer 同层；跨章纯类型，登记进 02 类型登记簿）
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct PeerId(pub u32);          // 0 = 单机/本地排序者；1..=N 为联机对端（[本稿推断，待验证]）
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Role { Host, Player, Spectator }
pub struct Authority { pub local: PeerId, pub role: Role }
impl Authority {
    pub fn is_sequencer(&self) -> bool { self.role == Role::Host }
    pub fn is_solo(&self) -> bool { self.role == Role::Host && self.local.0 == 0 }
}
```

- 单机与联机走**同一条** `step_world` 与同一条命令路径：单机 `Authority::is_solo()`，`commit_tick = 当前 tick`，`issuer = Issuer::Local`；联机 `commit_tick = host_tick + D`，`issuer = Issuer::Player(peer)`/`Issuer::Mod(..)`/`Issuer::Narrative(..)`。**禁止**在单机分支之外再写一套“联机专用模拟”（专题 14 C2；R-MM §2.1.4/§2.13）。
- 排序者是角色：`wb_app`（房主）或 `wb_headless serve`（专用无头排序者，P3 可选）都实现同一 `CommandSequencer`；`wb_net` 不被 `wb_sim` 依赖（〔R0:C-03/CRATE-11/15〕）。
- 权威迁移要做成“换一个 `Host`”，不是换一套代码；协议里所有消息都是中立的 `NetMsg`，切换状态同步时只换执行端（备选，不在 P2 实现）。

---

## 2. 同步状态、命令模型、校验与重连

### 2.1 需要同步的状态清单（锁步只传命令与外部输入）

原则：**锁步下“同步的只有命令与外部输入”**；世界状态由确定性重算得到。下表同时标注“若走状态同步（备选/观战/非确定 Mod 房）需要同步什么”，防止将来切换无据可依；完整 12 行表见 fusion-notes §A。

| # | 状态类别 | 存档段（〔R0:C-03/SAVE-*〕） | 锁步下是否传输 | 状态同步备选下的形态 | 备注 |
|---:|---|---|---|---|---|
| 1 | 时钟 `tick/epoch/seq`、速度/暂停 | 段 5（SAVE-05） | 仅 `SetSpeed/Pause/Step` 命令 + 每批 `commit_tick` | 头部 + 事件 | 倍速不改变规则，只改每实时秒的 tick 数（§2.8） |
| 2 | 随机根 `world_seed` | 段 5（SAVE-05） | 否（各端同 seed 重算） | 快照带 seed | 无状态流 `stream()` 是锁步友好关键〔R0:C-02/HASH-01〕 |
| 3 | 地形热层/暖层/元素层 | 段 18A/18B/18C | 仅命令（神力/灾害改地形在命令里） | 块级哈希 + 脏块 RLE 增量 | 最大数据；锁步下 0 带宽 |
| 4 | 名册热列（`Roster`） | 段 7（SAVE-07） | 否（命令驱动） | 实体 delta/patch | 位置/血量由客户端插值（备选） |
| 5 | 传记冷页、`BeliefStore`、`Fact` | 段 7/12/14 | 否 | 按需/不传 | 单机也是冷段按页读 |
| 6 | 亲属/容器/预留/工单/出站/交通/政权 | 段 8–11、13、15、16 | 否 | 变更事件 + 低频对账 | 34 的 30 s 对账仅作状态同步参照，不作锁步正确性来源 |
| 7 | 玩家意图 → 命令 | 命令日志（NWRP，12 §10.2） | **是（唯一必需项）** | 客户端输入 → 权威端校验 | `IntentEnvelope` → `CommandBatch` |
| 8 | 外部输入（控制台/脚本/LLM 提案） | 段 22 `external_inputs`（SAVE-22）+ `--llm-replay` | 是（仅排序者产生后广播/入日志） | 权威端产生后广播 | 12 §10.4；24 章 |
| 9 | Mod 状态（`mod_data` 登记槽） | 段 20（SAVE-20） | 命令驱动（确定性） | 命名空间 patch | 仅“影响模拟”的注册槽键进 `world_hash`（§6.2） |
| 10 | 叙事日志 | 段 21（SAVE-21） | 否（展示层；可收权威广播） | 权威端广播 `NarrativeRecord` | 不进 `world_hash`，进 `file_hash` |
| 11 | 设置/偏好/镜头/选中/UI/音量 | 不入档 | 否（本地） | 否（本地） | 镜头/帧率/UI 不进内核（12 §5） |
| 12 | 寻路缓存、空间桶、插值缓冲、渲染缓存 | 派生不入档 | 否 | 否（各自重建） | 不为外部工具把派生缓存当状态同步（32 教训） |

**结论**：锁步模式下，网络层只搬运 `IntentEnvelope`、`CommandBatch`、`HashReport`/`HashMismatch`、会话控制与快照分块；**没有任何世界状态字段走线协议**。

### 2.2 命令模型（意图/命令分离；来源由 `Issuer` 承载）

字段与判别码以〔R0:C-03/TYPE-15/16〕与 12 §5.3 为准（本章不复制 `Command`/`Issuer` 字段定义，只给 23 章新增的负载类与语义）。**注意**：来源（Local/Player/Mod/Narrative/Replay）由 `Issuer` 承载；`CommandKind` 只表示动作/负载种类，`Player(..)`/`Mod(..)`/`Narrative(..)`/`Net(..)` 是**负载类**而非第二套来源（〔R0:C-03/TYPE-15〕注；02 O-02-03；CH-02 D-02-08）。任务卡旧写法 `CommandKind{Player,Mod,Narrative,Net}` 按 R0 v0.2 执行（D-23-02）。

```rust
// 12 §5.3 已登记的 CommandKind 加法（本章给出负载类；判别码 #[repr(u16)] 追加不重排）
pub enum CommandKind {
    /* … 既有：Pause/Step/Speed/Undo/Load/SwitchWorld/Export/Power(PowerOp)/AutoSave/RecordReplay/SetReplayMarker … */
    Player(PlayerCmd), Mod(ModCmd), Narrative(NarrativeCmd), Net(NetCmd),
}

// —— 联机新增（本章 owner；登记进 02 类型登记簿/`wb_api`）——
pub struct IntentEnvelope {
    pub client: PeerId,
    pub client_seq: u64,   // 每客户端单调，用于去重与公平排序
    pub sent_tick: Tick,   // 客户端观察到的最近已确认 tick（仅诊断/延迟估计，不参与定序）
    pub epoch: u64,        // 客户端已应用的 epoch；不匹配直接拒绝
    pub op: PlayerOp,
}

pub struct PlayerCmd { pub player: PeerId, pub client_seq: u64, pub op: PlayerOp }
pub enum PlayerOp {
    Power(PowerOp),          // 神力与地形笔刷共用命令对象〔R0:C-03/TYPE-04〕；参数语义由 PowerDef.params 定义（21 章）
    Spawn(SpawnCmd),         // 投放/刷怪；Adjudicate 白名单校验，实体新增走 DeferredOps〔R0:C-02/SYS-008D〕
    Realm(RealmOp),          // 外交/政令白名单操作（字段由 08 章定义；本命令只携带）
    Ping { cell: Cell },     // 非世界写入；仅回执/延迟测量，不进 world_hash
}
pub struct SpawnCmd { pub asset: AssetId, pub cell: Cell, pub count: u16 }

pub struct ModCmd { pub mod_id: ModId, pub op: u16, pub payload: SmallVec<[u8; 16]> }
pub struct NarrativeCmd { pub narrative_id: NarrativeId, pub task: u16, pub action: NarrativeAction } // 字段由 24 章定义

// —— 会话控制（不进世界状态、不取随机；写入命令日志但 Phase 1 只触发 invalidate）——
pub enum NetCmd {
    RequestResync { last_good_tick: Tick },
    Handover { new_epoch: u64, from_tick: Tick, new_host: PeerId },
}
```

**排序者（`CommandSequencer`，`wb_net`）的职责**（R-MM §2.3；专题 14 C4）：

1. **认证/权限**：`Role ∈ {Host, Player, Spectator}`；Spectator 只读；公开服可加 `Permission` 位掩码（参考 32-worldbox-mcp 的权限位与 34 的 King/Admin/Player，但 34 无服务端校验，不照抄）。
2. **去重**：每 `(client, client_seq)` 只收一次；`epoch != host.epoch` 直接 `RejectIntent{StaleEpoch}`；重复 `client_seq` 静默丢弃（幂等）。
3. **合法性与限速**：目标格可写、`PowerOp` 成本/冷却、`Spawn` 资产存在且白名单、每玩家每秒命令数上限（`net.max_cmds_per_sec`）、单命令 payload 上限（`net.max_cmd_bytes`）→ 失败回 `NetMsg::RejectIntent { client_seq, reason }`（**不产生 `Command`，不产生 `Receipt`**；见下文）。
4. **定序**：`seq = next_seq++`；`commit_tick = max(host.tick + D, min_commit_tick)`（`D` 默认 2）；同一 `commit_tick` 内按 **`(issuer_rank, client_seq, kind_tag)`** 稳定排序：`issuer_rank` 固定 `Host=0 < Player(按加入序) < Mod < Narrative`；`client_seq` 承载公平性；`kind_tag` 为 `CommandKind` 判别码（`OrderKey.priority: u16` 可复用）。
5. **记录与广播**：写命令日志（= NWRP 回放素材），广播 `CommandBatch { head: BatchHeader, commit_tick, cmds }`；`head` 用〔R0:C-03/TYPE-16〕的 `BatchHeader { world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash }`。
6. **生效**：各端只在 `Phase::Command` 应用 `commit_tick == current_tick && seq == last_seq + 1` 的命令；`seq` 缺口、`prev_seq` 不接或 `commit_tick < current_tick`（且不是快照重放）→ 暂停应用该 tick 之后的批次并进入 `Desynced`/`ResyncRequest`（不静默跳过）。

**为什么不让客户端直接发 `Command`**：34 证明 Follower 只发意图（GodPower 意图 → King 执行 → 广播结果，`MirrorManager.cs:313-353,951-954`）；13-widelands 由主机分配 `cmdserial` 并广播 `NETCMD_PLAYERCOMMAND`（`gamehost.cc:706-721`）；只有排序者赋 `(seq, commit_tick)` 才能让各端命令顺序逐字节一致（专题 14 C2）。

**写入边界（与 12 §5.3“命令来源×合法性”一致，不重抄表）**：

- `Issuer::Player(PeerId)` 只允许 `PlayerCmd` 白名单（神力/刷怪/外交白名单/`Ping`）；`Issuer::Local` 单机可用全部本地类；`Issuer::Mod` 只允许 `ModCmd`；`Issuer::Narrative` 只允许 `NarrativeCmd` 白名单（24 章）；`Issuer::Replay` 由回放按原 `seq/commit_tick` 喂入（12 §10.2）。
- **锁步下 Mod/Narrative 的世界写入只能由排序者端点产生**：数据规则（`RuleDef`，20 章）的确定性求值是每端同跑的模拟步骤（不经钩子出箱也可发生）；而钩子/出箱产生的 `ModCmd`/`NarrativeCmd` 在非排序者端一律丢弃（仅本地表现层的 UI/渲染钩子例外，见 §5.1）。非排序者端不得自行把 Mod/Narrative 命令并入批次（R-MM §2.3；34 的 `WbmpApi` 单向通道路由 `WbmpApi.cs:23-122`）。
- `NetCmd` 不是世界写入：`RequestResync`/`Handover` 在阶段 1 只触发 `invalidate(InvalidateReason::Resync|Handover)`（12 §5.3），不改变 `world_hash`，但写入命令日志/NWRP 以便离线复现。

**拒绝回执的位置（与 R0 对齐）**：〔R0:C-03/TYPE-06〕的 `Receipt` 是**封闭枚举**（`Applied`/`Refused`/`Duplicate`/`Undone`）；命令被排序者拒绝时**根本没有 `Command` 被应用**，因此不产生 `Receipt`。本章取：
- 排序者端拒绝 → `NetMsg::RejectIntent { client_seq, reason: RejectReason }`（仅网络消息，不入档、不入 `world_hash`、不进 NWRP 的 `Cmd` 记录）；
- 命令已进入 `Phase::Command` 但被规则拒绝 → 既有 `Receipt::Refused { reason: RefuseReason }`（〔R0:C-03/TYPE-06/07〕，不改枚举）；
- **不新增** `Receipt::Rejected`（D-23-14；R-MM §5.1.1 的“回执加 Rejected”被否：与 R0 封闭枚举冲突，且拒绝发生在命令产生之前）。

```rust
// wb_api（或 wb_net，若 R0 归属为网络消息；建议放 wb_api 供 UI/回放共用；登记进 02 类型登记簿）
pub enum RejectReason {
    StaleEpoch, Duplicate, Denied, RateLimited, TooLarge, InvalidPayload, StaleCommit,
    NotSequencer, UnknownPeer, WorldFull, // 世界/角色级
    VersionMismatch { local: u16, remote: u16 },
    ContentMismatch { missing: Vec<ModId>, extra: Vec<ModId>, hash_diff: Vec<ModId> },
    Banned, ServerShutdown,
}
```

`RejectReason` 为 `wb_net`/`wb_api` 的封闭枚举；新增原因须升 `WB_API_VERSION`（〔R0:C-03/TYPE-07〕注；`RefuseReason` 仍归 `wb_api` 不动）。

### 2.3 周期校验、`PartsHash` 与 desync 诊断

**校验频率**（默认，可配）：每 `hash_every_ticks = 50`（5 s@1×）一次 `HashReport { epoch, tick, world_hash, parts: Some(PartsHash) }`；`〔R0:C-02/SYS-0086〕` 的 `HASH` 周期即 50 tick；每批 `CommandBatch` 应用后可开 `net.hash_each_batch=false`（调试/高安全）；读档/重同步后立即一次；失步后进入取证模式。**变更**：12 §8 已定义 `PartsHash` 的分部件（`roster/fauna/custody/jobs/realms/terrain/weather/elem/facts` + 调试 `rng`，16 B 截断）；本章不重定义，只消费它做定位。

**事件环（`SyncRing`）**：每端本地保留最近 **64 tick** 的 `SyncRingEntry { tick: Tick, cmd_seqs: SmallVec<[u64; 8]>, fact_digest: u64 }`（`fact_digest` = 本 tick 发布事实的 `(kind, id)` 摘要）；不参与裁决、不影响 `world_hash`；失步时随报告上传。思路来自 13-widelands `SyncWrapper` 32 段环形缓冲（`game.h:67-107,477-509`），但用结构化条目便于直接 diff。

**失步状态机**：

```text
Synced ──HashMismatch / seq 缺口 / LoadError──▶ Desynced（冻结本地表现与命令应用，不中断其他端）
   ▲                                                  │
   │ Ack + 重放完成 & 首次哈希一致                       ▼
Resyncing ◀── 收到快照 cut-over（§2.4）──────── 发 ResyncRequest{last_good_tick} + 落 .wbd
```

**失步处理流程**（默认只重同步失步端；R-MM §2.4；专题 14 C6/K3）：

1. 接收端发现 `HashMismatch { tick, expected, got, parts }`（或 `seq` 缺口）→ 立即停止应用该 tick 之后的 `CommandBatch`，进入 `Desynced`；仅表现层冻结/提示，**不影响其他端**。
2. 向排序者发 `ResyncRequest { last_good_tick }`；排序者收集本端与失步端的 `PartsHash`/`SyncRing`，回 `DesyncInfo`（若实现为独立消息可并入 `HashMismatch` 的 parts——最小集不需要新消息，直接把双方 `PartsHash` 写进各自的 `.wbd` 即可）。
3. 两端各自落 `.wbd` 证据包（格式、目录与 `a.state/b.state`、`sync_ring.jsonl`、`commands.bin`、`hash_reports.jsonl`、`perf.json` 均见 12 §10.3；落盘 `saves/desync/`，文件名 `desync-<world_id>-<tick>.zip`）。
4. 排序者启动**仅对失步端**的快照 cut-over（§2.4）；失步端读档九步（12 §7.1）全部通过后从快照 tick 继续。
5. 调试/赛事可设 `net.pause_on_desync=true` 全房暂停取证（对应 13-widelands `INFO_DESYNC` + 写 `.wse` 暂停的旧范式，`gamehost.cc:2106-2180`）——但**默认不这样做**（34 的教训：任何整世界重载都破坏性大）。

**分歧定位**：先用 `PartsHash` 指出“哪一栏”，再在栏内按稳定 ID 二分定位首个不同行（`first_diff` 前缀哈希 + 二分，`O(log n)` 次行哈希；12 §8/§10）；输出沿用 12 §10 的 `diverge tick=1234 phase=Adjudicate part=roster entity=Person(8821) a=… b=…`。

**离线复现**：`.wbd` 交给 `wb_headless replay --compare`（12 §10.1/§10.3 命令族，见 fusion-notes §E）。

### 2.4 断线重连与中途加入（快照 cut-over 四件套）

**总原则**：快照 = `wb_save` 全量存档字节（12 §6 容器 WBSV）；**只在入房 / 重连 / 换世界 / 手动 Resync 时发送**，不做周期全量；快照走独立 lane（避免队头阻塞），期间实时命令进缓冲并在加载完成后重放，`epoch` 门控拒绝旧世代。四件套（专题 14 C7/C8；R-MM §2.5；34 `MirrorManager.cs:812-910,2657-2801`、`NetProtocol.cs:25-35`、`Packets.cs:267-279`）：

| 件 | 内容 | 默认参数（来源戳） |
|---|---|---|
| ① 切换标记 | `SnapshotBegin { transfer_id, epoch, tick, seq, total_bytes, blake3, chunk_count }` 发在可靠有序的 `Control` lane（同一 epoch 门控） | `SnapshotChannel=1`、`SnapshotChunkSize=48*1024`、每帧 ≤2 块为 34 的取值【代码事实】[依据: 34-worldbox-multiplayer ESSENCE 精华 4；R-MM §2.5]；我们按 tick 限 2 块/tick（10 Hz，即 20 块/s ≈ 0.96 MiB/s；`net.snapshot_chunks_per_tick=2` 为 `[本稿推断，待验证]`） |
| ② 缓冲 | 等待快照期间只缓冲不应用；`SnapshotBuffer` 上限 `50_000` 条或 `120 s` 超时（34 值【代码事实】[依据: 34-worldbox-multiplayer ESSENCE 精华 4；`MirrorManager.cs:878-893,2668-2693`]） | `net.snapshot_buffer_max=50000`（范围 1000–200000，`[本稿推断，待验证]`）；`net.snapshot_timeout_s=120` |
| ③ 加载后重放 | 读档九步在临时 `World` 上完成全部校验才 `mem::swap`（12 §7.1）；按 `commit_tick` 顺序重放 buffer，丢弃 `commit_tick <= snap.tick` 的重复命令；`seq` 必须连续 | 无新参数 |
| ④ Epoch 门控 | 所有消息带 `epoch: u64`；`epoch` 不匹配即丢弃；未加载完成前不应用任何批次；`epoch` 用 `u64` 且随段 5 持久化（修正 34 的 `byte` epoch 与主机继承不迁移缺口，专题 14 避坑 7；34 `MirrorManager.cs:168-171,2806-2827`） | `epoch: u64`（段 5 `clock_rng_root` 已有） |

**协议时序（cut-over）**：

```text
client                                   host(sequencer)
  |-- Hello{proto, content_hash, rule_hash, mods, player, want_role} --->|
  |<-- Welcome{peer, role, epoch, tick, world_hash, command_delay, hash_every} --|   （或 Reject{VersionMismatch|ContentMismatch|Full|Banned}）
  |<-- SnapshotBegin{tid, epoch, tick, seq, total_bytes, blake3, chunk_count} --|
  |<-- SnapshotChunk{tid, idx, data} × N  (Lane::Snapshot, ≤2/tick) ------------|
  |    … 期间 host 仍广播 CommandBatch；client 把 commit_tick > snap.tick 的命令存入 buffer
  |<-- SnapshotEnd{tid, blake3} ------------------------------------------------|
  |  校验 total_bytes/blake3 → wb_save::load 九步(到临时 World) → 全部通过才 mem::swap
  |-- Ack{tid, applied_tick=snap.tick, seq} --------------------------------->|  host 记录 applied_tick，开始纳入该 peer 的 hash 报告
  |  按 commit_tick 顺序重放 buffer（丢弃 ≤ snap.tick；seq 必须连续）
```

**关键不变量（I-NET）**：

- **I-NET-1**：快照字节 = 某一 tick 末的完整 `wb_save` 存档；不为网络另养一套序列化（专题 14 C8）。
- **I-NET-2**：`SnapshotBegin` 与之后的 `CommandBatch` 在同一可靠有序流（或 `SnapshotBegin` 带 `epoch` 且旧 epoch 被丢弃）；接收端 `awaiting_tid` 非空期间只缓冲不应用。
- **I-NET-3**：接收端拒绝 `total_bytes > net.snapshot_max_bytes`（默认 `536,870,912`＝512 MiB，`[本稿推断，待验证]`；对齐 2048² 压力档存档上限 64 MiB 的 8× 余量，并修正 34 未校验 `TotalBytes` 的问题）、`chunk_count != ceil(total_bytes / chunk_bytes)` 或 `chunk idx` 越界/重复；恶意值不分配内存。
- **I-NET-4**：`wb_save::load` 任一步失败（8 种 `LoadError`）→ 不 swap、不覆盖当前世界与原档，回 `ResyncRequest`；坏档进 `quarantine`（12 §7）。
- **I-NET-5**：`SnapshotEnd` 的 `blake3` 与分块重组结果不符 → 丢弃整次传输并重试，不进入加载。
- **I-NET-6**：`Ack` 之后排序者才把该 peer 的 `HashReport` 纳入一致性判定；此前不发 `HashMismatch`。
- **I-NET-7**：`commit_tick <= snap.tick` 的命令不重放（已在快照中）；`commit_tick > snap.tick` 的命令不丢；无重复执行（`seq` 连续校验）。

**主机迁移（`net.allow_host_migration` 默认 `false`；P2 协议预留，默认不启用）**：

1. 房主离开 → 剩余端按 `(applied_tick 最高, peer rank 最小)` 选新排序者；若任何端 hash 不一致先对其重同步；
2. 新排序者广播 `Takeover { new_epoch: epoch+1, from_tick, new_host }`（`NetMsg`）；
3. 所有端 `invalidate(InvalidateReason::Handover)`：清在途、`epoch += 1`、插值归零、写 `Fact::CommandsInvalidated { reason: Handover, tick }`（12 §5.3）；
4. `seq` 从 `last_seq + 1` 续接；`commit_tick` 以新排序者的 `tick + D` 重算；
5. 新排序者的 `epoch` 取 `applied_epoch + 1`（修正 34 继承只改 Role 不迁移 epoch 的实锤缺口，专题 14 K8/避坑 7）；ID 高水位在段 6 各端天然一致（锁步同态），无需 34 式 `RaiseIdCounters` 清理（那仅状态同步备选需要）。

**专用服（可选，P3）**：`wb_headless serve` 作为排序者 + 快照源（同一 `wb_sim` + `wb_net::Server`，无渲染）；锁步下成本低（不额外模拟）；P2 不要求，但协议不为“房主客户端”开小灶。

### 2.5 时间控制、变速与流控

总原则：`Tick(u64)` 是唯一世界时钟；倍速只改变“每实时秒推进多少 tick”（1×＝100 ms/tick、10×＝10 ms、100×＝尽力并记录实际完成数），**不改变任何规则或哈希**；速度/暂停不进 `world_hash`（12 §5.3 D10）。

| 场景 | 锁步（默认） | 状态同步（备选，不实现） |
|---|---|---|
| 暂停/继续 | 仅排序者发 `Pause`/`Resume` 命令（带 `commit_tick`），全体同 tick 生效 | 服务端控制并广播 |
| 单步 `Step(n)` | 仅排序者（或单机本地）；`Pause` 生效后按 tick 逐批广播 | 服务端执行后广播快照/增量 |
| 倍速 `Speed(u8)` | 仅排序者发；所有端按同一 tick 节奏推进；`Speed` 只影响墙钟，不进哈希 | 服务端决定；客户端插值 |
| 某端跟不上 | 该端发 `FlowControl { backlog_ticks, suggest_speed: Option<u8> }`；排序者按 `net.elastic=true` 降速/等待（对照 13-widelands `NetworkTime` 落后加速、超前等待；`gamehost.cc:1952-2015`），或保持在 `net.max_lag_ticks=10` 内；超过则暂停等齐 | 服务端不受慢端影响，慢端降帧/缩兴趣集（Veloren/SS14） |
| 命令延迟 vs 倍速 | `commit_tick = host_tick + D`；命令按 tick 而非墙钟定时；高倍速下延迟换算成 tick 后变长但可接受（上帝操作非实时） | 无此问题 |
| 回放 | 回放记录里的 `Speed` 只是观众倍速；重放按 tick 逐条喂命令（12 §10.2 `kind=3 Speed` 仅影响观众） | 需录状态流 |

**公平性与确定性**：同一 `commit_tick` 内命令按固定键 `(issuer_rank, client_seq, kind_tag)` 排序（`issuer_rank` 固定 Host=0、Player 按加入序、Mod、Narrative 在后）；到达时间/网络抖动/本机时钟一律不进入裁决（专题 14 C4；§2.2 职责 4）。

### 2.6 存档 / 回放 / 联机的复用矩阵

| 用途 | 复用的既有件（12/02） | 本章新增/差异 | 备注 |
|---|---|---|---|
| 单机运行 | 全部 | 无（`is_solo()` 同路径） | 地面基线 |
| 单机回放/撤销 | `wb_save` + 命令日志 + `epoch` + 哈希 + `History` | 无 | 12 §9/§10 |
| 多人锁步 | 确定性核、`Command`、`world_hash`、`epoch`、8 阶段 `step_world` | `wb_net`：意图/命令定序、`CommandBatch`、`NetMsg`、`SyncRing` | 命令日志就是多人回放素材 |
| 多人重连/中途加入 | `wb_save::load` 九步、`BatchHeader`、`world_id` | `SnapshotBegin/Chunk/End/Ack`、缓冲重放、Epoch 门控 | 快照 = 存档字节 |
| 多人状态同步（备选/观战） | `FrameDelta`/`Change`、三缓冲发布 | 兴趣管理、插值、字段 patch、对账（仅接口预留） | 不在 P2 实现 |
| 内容校验与握手 | `rule_hash`、`data_hash`、`world_id`、`content_hash`（段 4） | `ModPin`、`ModSystemIdTable`、`Reject{ContentMismatch}` | §6.1 |
| 调试/证据 | `world_hash`、`diverge`、`wb_headless replay` | `SyncRing`、`.wbd` 触发与离线对比 | 12 §10.3 |
| 回放含外部输入 | 命令日志 + seed + 段 22 | `ExternalInput` 与 `--llm-replay`（24 章） | 12 §10.4 |

**线协议格式（`WBN1`，与 `wb_save` 同源的手写二进制）**：小端 + varint + 显式 tag + 长度前缀 + 可选 8 B blake3 截断。**不选 JSON**（34 的教训：整世界 JSON 打满通道、字段补丁合并语义易错，`MirrorManager.cs:1871-1893,2310-2407`）；**不用 `string.GetHashCode()` 当指纹**（仅同进程有效）；**不选 `bincode`**（〔R0:C-03/ENV-01〕禁用清单）。线格式头：

```text
WBN1 | ver:u16 | kind:u16 | flags:u16 | epoch:u64 | len:u32 | payload[len] | blake3_8(可选)
```

- `proto` 版本（`Hello.proto`）是独立协商层（§6.1）；`WBN1` 是帧级封装；每类消息声明 min/max 长度（`MAX_NET_MSG_BYTES` 默认 `256 KiB`，大块只走 `SnapshotChunk`，`[本稿推断，待验证]`；R-MM §2.11/专题 14 避坑 8）。
- `SnapshotChunk` 的数据在 `payload` 内；`CommandBatch` 的 `cmds` 手写编码（`CommandKind` 用 `#[repr(u16)]` 判别码，追加不重排）。
- 新协议字段只做加法，旧端遇未知 tag 丢弃并报 `VersionMismatch`/`InvalidPayload`；`ver` 不符在 `Hello/Welcome` 拒绝。

### 2.7 传输抽象与消息全集

```rust
pub trait Transport: Send {
    fn send(&mut self, lane: Lane, msg: &[u8]);        // Control(可靠有序) | Snapshot(可靠有序大块) | State(备选)
    fn poll(&mut self, out: &mut Vec<(PeerId, Lane, Vec<u8>)>);
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Lane { Control, Snapshot, State }
```

- 原型先用 **`loopback`**（进程内双实例、可注入延迟/乱序/丢包），对应 `wb_headless net-loopback`；正式传输 `net.transport` 默认 `loopback`，候选取 QUIC（Veloren 用 wasmtime+quinn 生态，`16-veloren`）或 TCP 中继，`[待验证]`（O-23-01）。
- `wb_net` 线程只收发字节、做传输层可靠性；把 `NetMsg` 翻译为 `IntentEnvelope`/`CommandBatch`/`NetCmd` 入队；**不持有 `World`**，快照编码在模拟线程帧边界经 `SnapshotSource` 完成（〔R0:C-03/TYPE-18〕；§7.2）。

**`NetMsg` 全集（本章 owner；`wb_net`/`wb_api` 落点见 §7.5）**：

```rust
pub enum NetMsg {
    Hello { proto: u16, content_hash: [u8; 32], rule_hash: [u8; 32], mods: Vec<ModPin>, player: PlayerInfo, want_role: Option<Role> },
    Welcome { peer: PeerId, role: Role, epoch: u64, tick: Tick, world_hash: [u8; 32], command_delay: u8, hash_every: u16 },
    Reject { reason: RejectReason },
    Intent(IntentEnvelope),
    CommandBatch { head: BatchHeader, commit_tick: Tick, cmds: Vec<Command> },
    RejectIntent { client_seq: u64, reason: RejectReason },
    HashReport { epoch: u64, tick: Tick, world_hash: [u8; 32], parts: Option<PartsHash> },
    HashMismatch { tick: Tick, expected: [u8; 32], got: [u8; 32], parts: Option<PartsHash> },
    ResyncRequest { last_good_tick: Tick },
    SnapshotBegin { transfer_id: u32, epoch: u64, tick: Tick, seq: u64, total_bytes: u64, blake3: [u8; 32], chunk_count: u32 },
    SnapshotChunk { transfer_id: u32, index: u32, data: Vec<u8> },   // Lane::Snapshot
    SnapshotEnd { transfer_id: u32 },
    Ack { transfer_id: u32, tick: Tick, seq: u64 },
    FlowControl { backlog_ticks: i16, suggest_speed: Option<u8> },
    Takeover { new_epoch: u64, from_tick: Tick, new_host: PeerId },
    ModChannel { channel: ModChannelId, payload: Vec<u8>, from_authority: bool }, // 仅权威端执行（H17）
    Narrative(SharedNarrative),   // 权威端广播的叙事记录（展示用；24 章）
    PlayerEvent(PlayerEvent),     // 光标/选中/聊天等非世界状态
    Bye { reason: RejectReason },
}
```

**边界**：`HashMismatch` 仅用于调试/取证模式（生产路径各端各自落 `.wbd` 并只发 `ResyncRequest`）；`ModChannel` 只允许 `from_authority=true` 时触发 H17（Follower → 权威端请求走 `ModChannel` 但由权威端 H17 裁决后再广播，加 schema/大小/频率上限；34 的 `WbmpApi` 命名通道只做单向路由，缺 schema/上限，见 34 ESSENCE 精华 12 的不足）；`PlayerEvent` 不进 `world_hash`、不进命令日志。

### 2.8 联机半章禁止清单（并入 §9 总表）

- 不在 P0–P2 做客户端预测写入/回滚；不让 Follower/客户端跑任何能写权威状态的模拟入口；
- 不做周期性全量快照；不把 JSON 当线协议；不用 `string.GetHashCode()` 当指纹；
- 不让网络线程直接持有 `World`（只通过命令通道与 `SnapshotSource`）；
- 不在单机分支之外再写一套“联机专用模拟”（同一 `step_world`）；
- 不在未做快照校验/`epoch` 门控前宣称“支持中途加入”；
- 不把状态同步当默认；不做 P2P；不做无反作弊说明的公网服务承诺；
- 不把 `NetCmd`/`Pause`/`Speed` 写进 `world_hash`；不用到达时间/墙钟决定裁决顺序。

<!-- PART2 -->
