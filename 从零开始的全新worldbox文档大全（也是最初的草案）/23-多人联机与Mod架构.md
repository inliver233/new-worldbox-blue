# 23 多人联机与Mod架构

> 文档版本: v0.2（R1 初融 + R2 早期审校 + R2 C 组修订） | 最近修订: 2026-12-17 R1（R1-CH23）；2026-12-18 R2 早期审校就地修订（v0.1r2）；2026-12-18 R2 C 组（C-10/R-9：net-loopback、快照 lane、重连目标）；2026-12-18 R2 A 组修复（fix-r2-a：契约/接口一致性）；2026-12-17 I-09 裁决回填（apply-ideas-verdicts-i09：§4.7 可编程竞技场 V2 候选注记） | 主责: R1-CH23 | 上游: 00 §2 铁律、01 §5 X8/S4、02 §2/§4/§5（crate/`wb_api`/`SystemId`）、12 §5/§6/§8/§10（命令/段表/`world_hash`/NWRP）、13 §1.3/§5/§13（预算/分频/门禁）、20（`CreatureDef`/规则 DSL）、21（`PowerOp`）、24（`NarrativeRecord`/`ExternalInput`）、CONTRACTS-R0 v0.3（含〔R0:C-03/NET-01〕） | 下游: 11（Mod 工具栏与调试面）、14/26（测试 ID 与用例登记）、16（C6 可选后置）、27（术语/D-T 台账）
> 落点：`wb_api`（`Issuer`/`Command`/`CommandBatch`/`HookHost`/`HookId`/`PeerId` 等纯类型）、`wb_mod`（清单/依赖求解/overlay 五阶段/补丁/`mod_data` 编解码/`SystemId` 分配）、`wb_net`（传输抽象/会话/`CommandSequencer`/`SnapshotService`/Epoch 门控/重连）、`wb_sim` 的 `HookDispatch` 注入点与 `CommandOutbox` 裁决、`wb_headless`（`net-loopback`/`serve`/`--validate-mods`）。`wb_script` 为保留名、**不创建**（〔R0:C-03/CRATE-06〕；I-01 裁决 B adopted）。
> 一句话结论（2026-12-17 R1 初融）：**联机 = 把单机的命令日志搬上网——P0–P1 单机确定性由 12 章承担，P2 默认“主机排序的确定性合作锁步”（客户端只发意图 → 排序者赋 `seq`/`commit_tick = host_tick + D` → `CommandBatch` 广播 → 各端同一 `step_world` 重算）+ `wb_save` 快照 cut-over 重连；Mod = 把单机的内容加载变成可叠加、可校验、可哈希的 overlay——RON 五阶段 + 闭集补丁 + H01–H19 钩子，脚本化 Mod 运行时 deferred。两者按 01 X8 定位为 SHOULD/可选架构扩展，不进 MUST 主线，不开新预算行。**
> 原稿状态：本文件为 R1 新增章节（19 份 v0 草案中无 23 章）；v0.1 于 2026-12-17 新建，2026-12-18 按 R2 早期审校（`synthesis/qa/r2-early-review-wave34.md`：V-19/V-20/V-29/V-30、X-28/X-33/X-35、N-17/N-20/N-21/N-23）与 R0 v0.3 修订为 v0.1r2；配套长表见同目录 `23-多人联机与Mod架构.fusion-notes.md`。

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

**阶段定位（01 X8；不进 MUST 主线，[依据: 01 §5 X8；裁决 D-04；I-01 裁决 B；SHARED_CONTEXT §9 M-05]）**：

| 阶段 | 范围 | 承担章 | 当前状态/门禁 |
|---|---|---|---|
| P0–P1 | 单机确定性：`step_world` 八阶段、`stream()`、`world_hash`、NWRP 回放、双实例对拍 | 12 章（**必做**） | 01 S4；`DA-01…05`；`C-04/GATE-03/15` |
| P2（**本章可选项**） | 主机排序确定性合作锁步 + `wb_save` 快照 cut-over 重连 + RON overlay 五阶段 + 闭集规则 DSL + H01–H19 钩子 | 本章 + `wb_net`/`wb_mod` | 16 C6（Mod/编辑器，可选后置）；01 R-25（非门禁）；feature `net`/`mod`；用例 `MP-T*`/`MOD-T*`/`HK-T*` |
| P3（可选/后置） | 专用服 `wb_headless serve`、观战/权威主机状态镜像、主机迁移、资产按哈希分发、工坊治理 | 本章设计，不在本期范围 | 触发条件见 §9.2；不写进 16 主线里程碑 |
| 脚本化 Mod 运行时 | WASM / 受限 Lua / Rhai | **deferred**（远期可选，不在蓝图书范围） | I-01 裁决 B adopted；重访条件 §4.3 |
| 可编程竞技场（I-09） | A-lite 可视化规则积木/卡牌 + B 数据 DSL 竞技场（共享 Arena IR） | §4.7（I-09 裁决回填）；独立 `wb_arena` 仅 V2 候选 | **V2 候选·门控未过不启动**（不进 V1 主线；P0 离线 spike 不排主线；P1 五道门控；C wasm 延后；D 仅离线解说 P2；在线/赛季/云排行驳回） |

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
- **P2 默认路线＝“主机排序的确定性合作锁步”（host-sequenced lockstep）**[依据: 裁决 D-04；R-MM §0/§2.1.4；专题 14 K1]：
  1. 房主（或可选的 `wb_headless serve` 无头进程）是**排序者**：收集各端 `IntentEnvelope`，做认证/权限/去重/限速/合法性校验，赋 `seq` 与 `commit_tick = max(host.tick + D, min_commit_tick)`（`D` 可配 1–4、默认 `2` tick；〔R0:C-03/NET-01〕），写命令日志并广播 `CommandBatch`；
  2. 所有端（含房主）在 `commit_tick` 执行同一批命令、跑同一套确定性 `step_world`；
  3. 每 `50` tick（5 s@1×）上报轻量 `StateHash`（`HashReport`；`C-04/GATE-03` 周期）；全图 `world_hash` 只在低频点计算（默认每 `400` tick 或命令驱动：入房/存档/回放检查点/失步取证；1024²≈23.2 ms、2048²≈93.7 ms，禁止每 50 tick 全图造成帧尖峰；M-08-2）；失步**只重同步失步端**；
  4. 人数默认 `2–8`（`net.max_peers=8`，上限 16），定位为合作/共同上帝，延迟可忍 100–300 ms `[待验证]`。
- **准入门控（R0 v0.3 冻结）**：P2 锁步必须全部满足〔R0:C-03/NET-01〕五条门控（同 `build_hash`+同平台或 `DetL2`；`data_hash`/`rule_hash` 一致；周期 `StateHash`（每 50 tick）一致；失步输出 `.wbd`；Mod 不一致/非确定房间自动回退 `AuthoritativeHost/StateSync` + `Authority` 可切换）；详见 §2.0。
- **正方（锁步）最强论据**：① 12 章已为回放/撤销付过确定性成本，锁步的边际成本最低；② 上帝模拟是低频、全局、可等待的操作（放灾难、画地形、调时间），不像动作游戏需要预测；③ 1024²+、数万实体的状态同步带宽与兴趣管理是 SS14/Veloren 级大工程，而命令带宽与实体数几乎无关（专题 14 C3）；④ 命令日志天然就是回放/录像/观战/调试素材（13-widelands `.wry`、17-project-alice 命令总线）；⑤ 主机是“排序者”而非“唯一模拟者”，各端同态，迁移只需选一个 hash 一致的端接任。
- **反方（服务端权威状态同步/权威主机镜像）最强论据**：① 若 Mod 生态大量依赖非确定性脚本，锁步的“全端必须确定”会变成硬伤（专题 14 K1 反方）；② 公开服防作弊强、慢端不影响他人（SS14/Veloren/Mindustry 均专用服权威）；③ 对观战/大观众/“玩家离开世界继续演化”天然友好；④ 34-worldbox-multiplayer 证明在闭源/非确定宿主上“单权威模拟端 + 事件镜像 + 按需增量快照”更稳（34 SUMMARY 五大精华 1–5）。**处置**：保留为**协议层可切换的角色**（`Authority` 抽象 + 中立数据 `Command`/`Fact`/`BatchHeader`），不进入 P0–P2 主线；若 P2 后 Mod 生态或观战需求成立再立项（重访触发见 §9）。
- **明确不采用**：
  - **去中心化 P2P 锁步**：NAT 穿透、主机分配 `cmdserial`/`seq` 没省掉，还多出迁移与作弊面；自建 P2P 不是 P2 目标（专题 14 K1；R-MM §2.1.4）。
  - **客户端预测写入/回滚**：SS14 级复杂度（`_pendingInputs` 重放 + `ResetPredictedEntities` 回滚被预测改过的组件 + `ComponentHandleState` 幂等恢复，`ClientGameStateManager.cs:637,704`；预测指南），要求所有可预测状态可序列化且回滚幂等；上帝操作不做本地预测写入，只做**本地笔刷/光标预览**（仅表现，不改 `World`）（专题 14 C11）。
  - **默认状态同步**：`net.interest_mode` 默认 `none`；状态同步不做默认路线，但按〔R0:C-03/NET-01〕（D-04r）是**合法回退路线**：跨平台/跨构建未过 `DetL2`/`DetL3` 夹具、Mod 不一致/非确定性房间、观战时，`Authority` 可从 `Lockstep` 切换到 `AuthoritativeHost/StateSync`（自动回退）；`Authority` 可切换是契约强制项（P2 至少实现门控拒绝 + `Authority` 切换接口；完整状态同步实现随回退路线排期）；不做周期全量快照（34 把 `PeriodicSnapshotSeconds` 设为 0，注释 “far too disruptive”，`MirrorManager.cs:155-159`）。
- **先例边界必须写清**：
  - 34-worldbox-multiplayer **不是确定性帧同步**：King 客户端跑唯一真实模拟、Server 只路由（King 消息 fan-out、非 King 只转 King，`GameServer.cs:327-350`）；Follower 用约 51–94 处 Harmony 补丁（口径不同）逐写入口拦截 AI/伤害/死亡/地形/火/建造/统计（`GameHooks.cs:618-702`）并只跑视觉子集；三层同步＝事件 + 100 ms 动画/500 ms 年龄结构/1 s 体征与每秒 ≤60 个 actor 轮转补丁 + 30 s 对账（`MirrorManager.cs:2240-2448,2453-2528`）。它的价值在**快照 cut-over 四件套、Epoch 门控、意图/事件分离、晋升自愈清单**；其教训（周期快照破坏性、只关 AI 不够、JSON 补丁合并与 `string.GetHashCode()` 不可靠、`byte` epoch 主机继承不迁移、无服务端防作弊/限流）分别落进 D-23-03/04/05、§2.2/§2.4/§2.6 与 §9。
  - 12-mindustry 是**服务端权威状态同步**（`NetServer.sync()` 按 `snapshotInterval` 发 `stateSnapshot`/`entitySnapshot`，单包 ≤800 B 切片走不可靠 UDP，客户端按 id 查表新建/`readSync` 并 `lerp/slerp` 插值，`NetServer.java:1130-1176,1310-1423`；`EntityIO.java:131-231`），**不是锁步**（`EntityGroup.fixedUpdate` 无调用；`Logic.update` 变步长，`DEEP_DIVE_netcode_entityc.md` §3.7）；其“同步随机种子”被作者自认不可靠（`NetClient.java:630-633`）。
  - 13-widelands 是锁步先例：三层命令契约（`Command`→`GameLogicCommand`→`PlayerCommand` 带 `sender_`/`cmdserial_`，`command.h:37-122`）、`CmdQueue` 时间轮（65536 桶，`cmd_queue.h:28-46`）、`logic_rand()` 写入同步流（`game.cc:1027-1032`）、`SyncWrapper` 32 段 MD5（`game.h:67-107,477-509`）、`SYNCREPORT_INTERVAL=1000` ms（`network_protocol.h:38`）、`.wse` 失步取证、回放 `.wry` = 初始存档 + RNG 状态 + 命令流 + 每 200 ms MD5；同时它是“全房暂停/断连”旧范式（`gamehost.cc:2136-2180`），我们改为默认只重同步失步端（D-23-03）。

### 1.3 代价、上限与适用条件（必须写进实现与验收）

1. **操作延迟**：≈ RTT + `D` tick；100× 倍速下 1 tick＝10 ms，2 tick 仅 20 ms，可能小于 RTT——因此命令**按 tick 而非墙钟定时**，高倍速下令仍可能晚到若干 tick 后才执行（上帝操作非实时，可接受）；本地仅做笔刷/光标预览 `[待验证]` 体感。
2. **确定性成为 Mod 硬约束**：数据 Mod（纯 RON + 闭集补丁）天然确定；若某 Mod 引入非确定源（脚本墙钟/浮点/哈希遍历），该房按〔R0:C-03/NET-01〕门控⑤**自动回退 `AuthoritativeHost/StateSync`**（`Authority` 可切换；状态同步是其合法回退路线），或按 `net.mod_policy` 拒绝加入（strict）；联机严格房要求所有端 `content_hash`（含 Mod 最终 overlay）与 `rule_hash` 一致（**D11** 测试名 `content_mismatch_rejected`；12 §1/§10.4）。
3. **中途加入必须走快照 + 缓冲重放**（不能像状态同步那样随时增量接纳）；快照上限**按档** `max_snapshot_bytes`：512² ≤2 MiB / 1024² ≤8 MiB / 2048² ≤32 MiB / 压力档 ≤64 MiB（与 `C-04/MEM-06` 对齐；**不使用 512 MiB 总上限**；〔R0:C-03/NET-01〕）；重连超时同档 30/30/90/180 s；1024² 默认档分块 48 KiB×≤2 块/tick≈0.96 MiB/s@10 Hz ≈8.3–13.7 s（存档 13.13 MiB，EV-P48；`【推算】[依据: 〔R0:C-03/NET-01〕]`）；**R-9 重估**：快照 lane 改按**字节预算/帧**（`net.snapshot_bytes_per_tick`）或独立流控；`net.snapshot_chunks_per_tick=2` 固定 2 块/tick 与 8 MiB 上限不相容须修正；复用最近 `wb_save` 字节省编码（RLE+zstd/lz4）；**重连总时长目标：一阶段 20–30 s、优化目标 <10 s（实测前不写达标）**。
4. **反作弊只到“意图合法性”级**：各端都有完整世界，无法防客户端改内存看全图；合作向可接受；公开服需专用服 + 意图校验 + 每玩家限速 + payload 上限 + 内容哈希握手，且不做无反作弊说明的公网服务承诺。
5. **失步排查负担**：任何非确定性都是线上事故；每 50 tick 的 `StateHash` 负责检出（轻量增量，≠ `world_hash`），取证时再算全图 `world_hash` 与 12 §8 的 `PartsHash`（默认每 400 tick 或命令驱动，禁止 50 tick 全图，M-08-2）；配合本章 `SyncRing`（64 tick 事件环）+ `.wbd` 证据包 + `wb_headless replay --compare` 离线复现兜底。
6. **人数**：默认 `net.max_peers=8`（范围 2–16，`[本稿推断，待验证]`，R-MM §2.11）；超过 8–16 人不在 P2 承诺内。

### 1.4 权威/排序者是“角色”不是代码路径

```rust
// wb_api（与 Issuer 同层；跨章纯类型，登记进 02 类型登记簿）
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct PeerId(pub u32);          // 0 = 单机/本地排序者；1..=N 为联机对端（[本稿推断，待验证]）
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Role { Host, Player, Spectator }
pub enum SyncMode { Lockstep, AuthoritativeHost, StateSync }   // 可切换：Lockstep ↔ AuthoritativeHost/StateSync（〔R0:C-03/NET-01〕）
pub struct Authority { pub local: PeerId, pub role: Role, pub mode: SyncMode }
impl Authority {
    pub fn is_sequencer(&self) -> bool { self.role == Role::Host && self.mode == SyncMode::Lockstep }
    pub fn is_solo(&self) -> bool { self.role == Role::Host && self.local.0 == 0 && self.mode == SyncMode::Lockstep }
}
```

- 单机与联机走**同一条** `step_world` 与同一条命令路径：单机 `Authority::is_solo()`，`commit_tick = 当前 tick`，`issuer = Issuer::Local`；联机 `commit_tick = host_tick + D`，`issuer = Issuer::Player(peer)`/`Issuer::Mod(..)`/`Issuer::Narrative(..)`。**禁止**在单机分支之外再写一套“联机专用模拟”（专题 14 C2；R-MM §2.1.4/§2.13）。
- 排序者是角色：`wb_app`（房主）或 `wb_headless serve`（专用无头排序者，P3 可选）都实现同一 `CommandSequencer`；`wb_net` 不被 `wb_sim` 依赖（〔R0:C-03/CRATE-11/15〕）。
- 权威迁移要做成“换一个 `Host`”，不是换一套代码；协议里所有消息都是中立的 `NetMsg`，切换状态同步时只换执行端（备选，不在 P2 实现）。

---

## 2. 同步状态、命令模型、校验与重连

### 2.0 P2 锁步准入门控（〔R0:C-03/NET-01〕；D-04r；全部满足才可启用 Lockstep）

> 本节照引 R0 v0.3 冻结口径（不改数、不自定）；`Authority` 角色与协议细节归本章，门控/快照/超时口径以〔R0:C-03/NET-01〕为唯一权威；门禁检查并入 `C-04/GATE-15`。

| # | 门控（全部满足才可启用 Lockstep） | 本章落点/测试 |
|---:|---|---|
| ① | 各端同 `build_hash` + 同平台/架构，或确定性 `DetL2` 已通过（跨平台/跨构建必须 `DetL2`/`DetL3` 夹具通过，否则不得锁步） | `Hello{proto, build_hash, platform, content_hash, rule_hash, mods}` 握手（§2.7）；`MP-T11/T17`；`DetL2` 夹具 |
| ② | `data_hash`/`rule_hash` 一致（内容/Mod 锁定；不一致房间拒绝加入） | `Reject{ContentMismatch}`；`content_mismatch_rejected`；§6.1 |
| ③ | 周期 `StateHash`（每 50 tick，`C-04/GATE-03`）一致 | `HashReport{sync_hash: StateHash}`；§2.3；`MP-T01/T06` |
| ④ | 失步时输出 `.wbd` 取证包（含 tick/StateHash/首差异部位） | §2.3 与 12 §10.3；`MP-T06` |
| ⑤ | Mod 不一致/非确定性房间**自动回退权威主机状态同步**；`Authority` 可切换 `Lockstep ↔ AuthoritativeHost/StateSync`（状态同步/权威主机镜像是跨平台、非确定、Mod 房与观战的**合法回退路线**） | `Authority` 枚举 + 会话控制切换（§1.4/§7.4）；`MP-T16/T17`；回退实现未就绪时只能拒绝加入（`Reject{ContentMismatch}` 等），**不得绕过门控以锁步运行** |

- `D`（`commit_tick = host_tick + D`）**可配 1–4，默认 2**（10 Hz 下默认 200 ms 输入前瞻）；由主机在会话参数中声明并随 `CommandBatch` 校验（`Welcome.command_delay`）。
- 按档 `max_snapshot_bytes` 与重连超时（与 `C-04/MEM-06` 对齐；分块 48 KiB、每 tick ≤2 块＝960 KiB/s@10 Hz；〔R0:C-03/NET-01〕）：小档 512² **2 MiB / 30 s**；默认 1024² **8 MiB / 30 s**；大档 2048² **32 MiB / 90 s**；压力档 2048² **64 MiB / 180 s**。`total_bytes ≤ max_snapshot_bytes`（**不再使用 512 MiB 总上限**）。`50,000 缓冲 / 120 s` 来自 34，标 `[参考 34/待实测]`，不作为冻结常数。**R-9②：快照 lane 按字节预算/帧或独立流控**（见 §2.4 表①）；固定 `net.snapshot_chunks_per_tick=2`（960 KiB/s）与 8 MiB 上限不相容已修正。
- **RTO / D 耦合与 net-loopback 实测（EV-P68–P70，`【原型实测·开发机】`[原型未迁移]）**：`RTO > 最大 RTT = 2×(L+J)`；`D ≥ k×RTO + L + J`；`D ≥ 单向延迟 + 抖动`（D=0 带输入必失步）。实测：RTO 4/5/6/7 → 重传 2,436/763/0/0；2% 丢包 D=12 重同步 0；失步检出延迟 47 tick；`world_hash` 2.28 µs（1024 格+64 单位；2,161 单位 40.6 µs）；4 peer×10,000 tick 328 ms、354.6 B/tick；快照 8.3–13.7 s 与 MP-T04 <10 s 冲突 → **重连目标：一阶段 20–30 s、优化 <10 s**（R-9④）。
- 快照**必含**五项：RNG 根/子流（段 5 `clock_rng_root`）、`chunks_state`（段 10，含 `SimMode/last_tick/active/elem_active`）、暖层/元素层稀疏位图（段 18B/18C）、`ScheduledOp`（段 16C）、`mod_data`（段 20）；恢复后 `world_hash` 与主机一致（测试 `save_load_hash_equiv`）。
- 门禁：`C-04/GATE-15` 增加“锁步门控检查”（build/平台或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`max_snapshot_bytes`/重连超时、`D∈1..4`）；未过门控不得默认锁步。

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

> **已登记偏差（D45 C-09/Q-06，2026-12-18）**：`wb_net` 的时间控制现状走 `PlayerOp::Time` + `TimeCtrl`/`TimeControlChannel`（见 `synthesis/qa/impl-review-i3-wbnet.md` P1-3），而非 `CommandKind::{Pause,Step,Speed}`；主进程裁定其作为**已登记偏差**保留于本章 §2.2/§2.5（迁移到 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞 V0/v0.4 发布）；`wb_net` 运行期以该偏差路径为准。

字段与判别码以〔R0:C-03/TYPE-15/16〕与 12 §5.3 为准（本章不复制 `Command`/`Issuer` 字段定义，只给 23 章新增的负载类与语义）[依据: CONTRACTS-R0 §3.2；12 确定性存档与重放 §5.3]。**注意**：来源（Local/Player/Mod/Narrative/Replay）由 `Issuer` 承载；`CommandKind` 只表示动作/负载种类，`Player(..)`/`Mod(..)`/`Narrative(..)`/`Net(..)` 是**负载类**而非第二套来源（〔R0:C-03/TYPE-15〕注；02 O-02-03；CH-02 D-02-08）。任务卡旧写法 `CommandKind{Player,Mod,Narrative,Net}` 按 R0 v0.2 执行（D-23-02）。

```rust
// CommandKind 权威定义在 12 §5.3（〔R0:C-03/TYPE-15〕）；本章只追加联机/Mod/叙事负载类，不重写全枚举（A2-28；判别码 #[repr(u16)] 追加不重排）
pub enum CommandKind {
    /* … 既有（见 12 §5.3）：Pause/Step/Speed/Undo/Load/SwitchWorld/Export/Power(PowerOp)/AutoSave/RecordReplay/SetReplayMarker … */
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
// NarrativeCmd 由 24 章定义（白名单闭集枚举：展示性/效果性变体；默认 effects_enabled=false 仅展示性）；
// 本章只约定：Issuer::Narrative 仅排序者端点产生、非排序者端丢弃、字段以 24 章与 12 §5.3 为准。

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

- `Issuer::Player(PeerId)` 允许 `PlayerCmd` 白名单（神力/刷怪/外交白名单/`Ping`）；**联机下排序者的会话控制命令（`Pause/Step/Speed/SetReplayMarker`）也由排序者以 `Issuer::Player(host_peer)` 产生并广播**（对端以 `issuer_rank(host_peer)=0` 识别；非排序者发同类命令 → `RejectIntent{NotSequencer}`）；`Issuer::Local` 保留给单机 `is_solo()`；`Issuer::Mod` 只允许 `ModCmd`；`Issuer::Narrative` 只允许 `NarrativeCmd` 白名单（24 章）；`Issuer::Replay` 由回放按原 `seq/commit_tick` 喂入（12 §10.2）。
- **锁步下 Mod/Narrative 的世界写入只能由排序者端点产生**：数据规则（`RuleDef`，20 章）的确定性求值是每端同跑的模拟步骤（不经钩子出箱也可发生）；而钩子/出箱产生的 `ModCmd`/`NarrativeCmd` 在非排序者端一律丢弃（仅本地表现层的 UI/渲染钩子例外，见 §5.1）。非排序者端不得自行把 Mod/Narrative 命令并入批次（R-MM §2.3；34 的 `WbmpApi` 单向通道路由 `WbmpApi.cs:23-122`）。
- `NetCmd` 不是世界写入：`RequestResync`/`Handover` 在阶段 1 只触发 `invalidate(InvalidateReason::Resync|Handover)`（12 §5.3），不改变 `world_hash`，但写入命令日志/NWRP 以便离线复现。
- **LLM/叙事在联机中的权威**：由排序者/主机统一调用 LLM 并广播 `NarrativeRecord`（`NetMsg::Narrative`，仅展示；字段/录制/回放见 24 章）；客户端可本地关闭显示或本地化渲染，但不回写规则、不各自计费；`NarrativeCmd` 仅由排序者产生并纳入 `CommandBatch`（`Issuer::Narrative(id)`），与 `Command` 共用 `seq` 命名空间；非排序者端上的 `Narrative` 出箱与脚本/Mod 出箱一律丢弃（对齐 24 章 O-24-02）。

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

**两级哈希口径（M-08-2；〔R0:C-03/NET-01〕③；12 §8 `HashCadence`）**：`StateHash`（轻量增量哈希，每 50 tick 由 `HASH` 系统〔R0:C-02/SYS-0086〕计算，12 章 `HashCadence` 细化；**≠ `world_hash`**）与 `world_hash`（全图事实哈希，覆盖事实、排除叙事/派生/诊断）是两种东西；**禁止每 50 tick 计算全图 `world_hash`**（1024²≈23.2 ms、2048²≈93.7 ms 会造成帧尖峰；M-08-2、12 §8 `【代码事实】[依据: SHARED_CONTEXT §11 M-08-2；12 §8]`）。

- **周期校验（默认）**：每 `net.sync_hash_every_ticks = 50`（5 s@1×；`C-04/GATE-03` 周期；`〔R0:C-02/SYS-0086〕` 的 `HASH` 周期同为 50 tick）广播 `HashReport { epoch, tick, sync_hash: StateHash, keyframe: Option<KeyframeHash> }`；`StateHash` 的结构/算法归 12 章（`HashCadence`/`HASH`），本章只携带/比对。
- **低频关键帧**：全图 `world_hash` + `PartsHash` 只在**默认每 `net.keyframe_hash_every_ticks = 400` tick（1 世界年）或命令驱动**（入房/快照 tick、存档点、回放检查点、手动/失步取证）计算，作为 `HashReport.keyframe: Option<KeyframeHash { world_hash: [u8;32], parts: PartsHash }>` 发送；两跑/各端关键帧须一致（`C-04/GATE-15`）。
- **检出用 `StateHash`，取证对 `world_hash`/`PartsHash`**：`HashMismatch` 默认按 `sync_hash`；进入 `Desynced` 后双方在 `.wbd` 补记 `world_hash`/`PartsHash`（`PartsHash` 分部件 `roster/fauna/custody/jobs/realms/terrain/weather/elem/facts` + 调试 `rng`，16 B 截断；12 §8；本章不重定义，只消费其做 `first_diff` 定位）。
- `net.hash_each_batch=false`（调试/高安全，仅对轻量 `StateHash` 可选）；读档/重同步后立即一次 `StateHash`，并在快照 tick 算一次 `world_hash` 关键帧（`save_load_hash_equiv`）。

**事件环（`SyncRing`）**：每端本地保留最近 **64 tick**（R-MM §2.4 建议值，[待验证]）的 `SyncRingEntry { tick: Tick, cmd_seqs: SmallVec<[u64; 8]>, fact_digest: u64 }`（`fact_digest` = 本 tick 发布事实的 `(kind, id)` 摘要）；不参与裁决、不影响 `world_hash`；失步时随报告上传。思路来自 13-widelands `SyncWrapper` 32 段环形缓冲（`game.h:67-107,477-509`），但用结构化条目便于直接 diff。

**失步状态机**：

```text
Synced ──HashMismatch / seq 缺口 / LoadError──▶ Desynced（冻结本地表现与命令应用，不中断其他端）
   ▲                                                  │
   │ Ack + 重放完成 & 首次哈希一致                       ▼
Resyncing ◀── 收到快照 cut-over（§2.4）──────── 发 ResyncRequest{last_good_tick} + 落 .wbd
```

**失步处理流程**（默认只重同步失步端；R-MM §2.4；专题 14 C6/K3）：

1. 接收端发现 `HashMismatch { tick, kind, expected, got, keyframe }`（`sync_hash` 不一致；或 `seq` 缺口）→ 立即停止应用该 tick 之后的 `CommandBatch`，进入 `Desynced`；仅表现层冻结/提示，**不影响其他端**。
2. 向排序者发 `ResyncRequest { last_good_tick }`；两端各自计算当前 tick 的 `world_hash` 与 `PartsHash`（低频关键帧规则之外的取证例外），连同 `SyncRing` 写入各自 `.wbd`（不需要新增 `DesyncInfo` 消息）。
3. 两端各自落 `.wbd` 证据包（格式、目录与 `a.state/b.state`、`sync_ring.jsonl`、`commands.bin`、`hash_reports.jsonl`、`perf.json` 均见 12 §10.3；落盘 `saves/desync/`，文件名 `desync-<world_id>-<tick>.zip`）。
4. 排序者启动**仅对失步端**的快照 cut-over（§2.4）；失步端读档九步（12 §7.1）全部通过后从快照 tick 继续。
5. 调试/赛事可设 `net.pause_on_desync=true` 全房暂停取证（对应 13-widelands `INFO_DESYNC` + 写 `.wse` 暂停的旧范式，`gamehost.cc:2106-2180`）——但**默认不这样做**（34 的教训：任何整世界重载都破坏性大）。

**分歧定位**：先用 `PartsHash` 指出“哪一栏”，再在栏内按稳定 ID 二分定位首个不同行（`first_diff` 前缀哈希 + 二分，`O(log n)` 次行哈希；12 §8/§10）；输出沿用 12 §10 的 `diverge tick=1234 phase=Adjudicate part=roster entity=Person(8821) a=… b=…`。

**离线复现**：`.wbd` 交给 `wb_headless replay --compare`（12 §10.1/§10.3 命令族，见 fusion-notes §E）。

### 2.4 断线重连与中途加入（快照 cut-over 四件套）

**总原则**：快照 = `wb_save` 全量存档字节（12 §6 容器 WBSV）；**只在入房 / 重连 / 换世界 / 手动 Resync 时发送**，不做周期全量；快照走独立 lane（避免队头阻塞），期间实时命令进缓冲并在加载完成后重放，`epoch` 门控拒绝旧世代。四件套（专题 14 C7/C8；R-MM §2.5；34 `MirrorManager.cs:812-910,2657-2801`、`NetProtocol.cs:25-35`、`Packets.cs:267-279`）：

| 件 | 内容 | 默认参数（来源戳） |
|---|---|---|
| ① 切换标记 | `SnapshotBegin { transfer_id, epoch, tick, seq, total_bytes, blake3, chunk_count }` 发在可靠有序的 `Control` lane（同一 epoch 门控） | 分块 `net.snapshot_chunk_bytes=49152`（48 KiB）；**R-9②**：快照 lane 改按**字节预算/帧**（`net.snapshot_bytes_per_tick`，参考 96 KiB/tick）或独立流控（固定「每 tick ≤2 块＝960 KiB/s」已修正，因其与 8 MiB 上限/13.13 MiB 实测（EV-P48）不相容，8–14 s 冲突见 §2.0）；复用 `wb_save` 字节省编码（RLE+zstd/lz4）；`total_bytes ≤ max_snapshot_bytes`（按档 2/8/32/64 MiB，§2.0/§7.4）；34 的独立快照通道（channel 1）在本章统一命名为独立 `Lane::Snapshot`（避免两名）【代码事实】[依据: 34-worldbox-multiplayer ESSENCE 精华 4；〔R0:C-03/NET-01〕] |
| ② 缓冲 | 等待快照期间只缓冲不应用；`SnapshotBuffer` 上限 `50_000` 条与超时 `120 s` 为 34 的参考值（**非冻结**，`[参考 34/待实测]`；按 10 Hz、2–8 人、命令率在 23 章重算） | 重连/快照超时按档 30/30/90/180 s（〔R0:C-03/NET-01〕，§2.0/§7.4 `net.reconnect_timeout_s`）；`net.snapshot_buffer_max=50000` `[参考 34/待实测]`；超限处置见 I-NET-2 |
| ③ 加载后重放 | 读档九步在临时 `World` 上完成全部校验才 `mem::swap`（12 §7.1）；按 `commit_tick` 顺序重放 buffer，丢弃 `commit_tick < snap.tick` 的重复命令（`snap.tick` 取 tick 末 T+1；或按 `<` 口径，见 I-NET-7；EV-P68–70）；`seq` 必须连续 | 无新参数 |
| ④ Epoch 门控 | 所有消息带 `epoch: u64`；`epoch` 不匹配即丢弃；未加载完成前不应用任何批次；`epoch` 用 `u64` 且随段 5 持久化（修正 34 的 `byte` epoch 与主机继承不迁移缺口，专题 14 避坑 7；34 `MirrorManager.cs:168-171,2806-2827`） | `epoch: u64`（段 5 `clock_rng_root` 已有） |

**协议时序（cut-over）**：

```text
client                                   host(sequencer)
  |-- Hello{proto, content_hash, rule_hash, mods, player, want_role} --->|
  |<-- Welcome{peer, role, epoch, tick, world_hash, command_delay, sync_hash_every, keyframe_every, max_snapshot_bytes, reconnect_timeout_s} --|   （或 Reject{VersionMismatch|ContentMismatch|Full|Banned}）
  |<-- SnapshotBegin{tid, epoch, tick, seq, total_bytes, blake3, chunk_count} --|
  |<-- SnapshotChunk{tid, idx, data} × N  (Lane::Snapshot, ≤2/tick) ------------|
  |    … 期间 host 仍广播 CommandBatch；client 把 commit_tick > snap.tick 的命令存入 buffer
  |<-- SnapshotEnd{tid, blake3} ------------------------------------------------|
  |  校验 total_bytes/blake3 → wb_save::load 九步(到临时 World) → 全部通过才 mem::swap
  |-- Ack{tid, applied_tick=snap.tick, seq} --------------------------------->|  host 记录 applied_tick，开始纳入该 peer 的 hash 报告
  |  按 commit_tick 顺序重放 buffer（丢弃 < snap.tick；seq 必须连续）
```

**关键不变量（I-NET）**：

- **I-NET-1**：快照字节 = 某一 tick 末的完整 `wb_save` 存档；不为网络另养一套序列化（专题 14 C8）。**必含五项**（〔R0:C-03/NET-01〕④）：RNG 根/子流（段 5 `clock_rng_root`）、`chunks_state`（段 10，含 `SimMode/last_tick/active/elem_active`）、暖层/元素层稀疏位图（段 18B/18C）、`ScheduledOp`（段 16C）、`mod_data`（段 20）；恢复后 `world_hash` 与主机一致（`save_load_hash_equiv`）。
- **I-NET-2**：`SnapshotBegin` 与之后的 `CommandBatch` 在同一可靠有序流（或 `SnapshotBegin` 带 `epoch` 且旧 epoch 被丢弃）；接收端 `awaiting_tid` 非空期间只缓冲不应用；缓冲上限 `net.snapshot_buffer_max=50_000`（`[参考 34/待实测]`）或重连超时（按档 30/30/90/180 s）触发重新 `ResyncRequest`。
- **I-NET-3**：接收端拒绝 `total_bytes > max_snapshot_bytes`（**按档**：512² 2 MiB / 1024² 8 MiB / 2048² 32 MiB / 压力档 64 MiB；**不再使用 512 MiB 总上限**；〔R0:C-03/NET-01〕/`C-04/MEM-06`）、`chunk_count != ceil(total_bytes / chunk_bytes)` 或 `chunk idx` 越界/重复；恶意值不分配内存。
- **I-NET-4**：`wb_save::load` 任一步失败（8 种 `LoadError`）→ 不 swap、不覆盖当前世界与原档，回 `ResyncRequest`；坏档进 `quarantine`（12 §7）。
- **I-NET-5**：`SnapshotEnd` 的 `blake3` 与分块重组结果不符 → 丢弃整次传输并重试，不进入加载。
- **I-NET-6**：`Ack` 之后排序者才把该 peer 的 `HashReport`（`sync_hash` 每 50 tick；`keyframe` 每 400 tick/命令驱动）纳入一致性判定；此前不发 `HashMismatch`。
- **I-NET-7**：`commit_tick < snap.tick` 的命令不重放（已在快照中；`snap.tick` 取 tick 末 T+1）；`commit_tick == snap.tick` 按 `<` 口径应重放（或明确快照取 T+1）；`commit_tick > snap.tick` 的命令不丢；无重复执行（`seq` 连续校验）。

**主机迁移（`net.allow_host_migration` 默认 `false`；P2 协议预留，默认不启用）**：

1. 房主离开 → 剩余端按 `(applied_tick 最高, peer rank 最小)` 选新排序者；若任何端 hash 不一致先对其重同步；
2. 新排序者广播 `Takeover { new_epoch: epoch+1, from_tick, new_host }`（`NetMsg`）；
3. 所有端 `invalidate(InvalidateReason::Handover)`：清在途、`epoch += 1`、插值归零、写 `Fact::CommandsInvalidated { reason: Handover, tick }`（12 §5.3）；
4. `seq` 从 `last_seq + 1` 续接；`commit_tick` 以新排序者的 `tick + D` 重算；
5. 新排序者的 `epoch` 取 `applied_epoch + 1`（修正 34 继承只改 Role 不迁移 epoch 的实锤缺口，专题 14 K8/避坑 7）；ID 高水位在段 6 各端天然一致（锁步同态），无需 34 式 `RaiseIdCounters` 清理（那仅状态同步备选需要）。

**专用服（可选，P3）**：`wb_headless serve` 作为排序者 + 快照源（同一 `wb_sim` + `wb_net::Server`，无渲染）；锁步下成本低（不额外模拟）；P2 不要求，但协议不为“房主客户端”开小灶。

### 2.5 时间控制、变速与流控

> **已登记偏差（D45 C-09/Q-06，2026-12-18）**：`wb_net` 现行时间控制由 `TimeCtrl`/`TimeControlChannel` 承载（暂停/倍速/逐步广播，见 §2.2 注与 `impl-review-i3-wbnet` P1-3）；本表 `Pause`/`Speed`/`Step` 命令路径为 v0.4 目标口径，`wb_net` 迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞发布。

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyframeHash { pub world_hash: [u8; 32], pub parts: PartsHash }   // 低频关键帧（每 400 tick 或命令驱动；M-08-2）
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum HashKind { Sync, Keyframe }

pub enum NetMsg {
    Hello { proto: u16, build_hash: [u8; 32], platform: u16, content_hash: [u8; 32], rule_hash: [u8; 32], mods: Vec<ModPin>, player: PlayerInfo, want_role: Option<Role> },
    Welcome { peer: PeerId, role: Role, epoch: u64, tick: Tick, world_hash: [u8; 32], command_delay: u8, sync_hash_every: u16, keyframe_every: u16, max_snapshot_bytes: u64, reconnect_timeout_s: u16 },
    Reject { reason: RejectReason },
    Intent(IntentEnvelope),
    CommandBatch { head: BatchHeader, commit_tick: Tick, cmds: Vec<Command> },
    RejectIntent { client_seq: u64, reason: RejectReason },
    HashReport { epoch: u64, tick: Tick, sync_hash: StateHash, keyframe: Option<KeyframeHash> },
    HashMismatch { tick: Tick, kind: HashKind, expected: [u8; 32], got: [u8; 32], keyframe: Option<KeyframeHash> },
    ResyncRequest { last_good_tick: Tick },
    SnapshotBegin { transfer_id: u32, epoch: u64, tick: Tick, seq: u64, total_bytes: u64, blake3: [u8; 32], chunk_count: u32 },
    SnapshotChunk { transfer_id: u32, index: u32, data: Vec<u8> },   // Lane::Snapshot
    SnapshotEnd { transfer_id: u32 },
    Ack { transfer_id: u32, tick: Tick, seq: u64 },
    FlowControl { backlog_ticks: i16, suggest_speed: Option<u8> },
    Takeover { new_epoch: u64, from_tick: Tick, new_host: PeerId },
    SetAuthority { new_mode: SyncMode, from_tick: Tick },   // Authority 可切换（Lockstep ↔ AuthoritativeHost/StateSync；〔R0:C-03/NET-01〕）
    ModChannel { channel: ModChannelId, payload: Vec<u8>, from_authority: bool }, // 仅权威端执行（H17）
    Narrative(SharedNarrative),   // 权威端广播的叙事记录（展示用；24 章）
    PlayerEvent(PlayerEvent),     // 光标/选中/聊天等非世界状态
    Bye { reason: RejectReason },
}
```

**边界**：`HashMismatch` 仅用于调试/取证模式（生产路径各端自行比对 `HashReport.sync_hash` 与本地 `StateHash`；失步端落 `.wbd` 并只发 `ResyncRequest`；`kind: Sync` 默认、`kind: Keyframe` 仅关键帧/取证）；`ModChannel` 只允许 `from_authority=true` 时触发 H17（Follower → 权威端请求走 `ModChannel` 但由权威端 H17 裁决后再广播，加 schema/大小/频率上限；34 的 `WbmpApi` 命名通道只做单向路由，缺 schema/上限，见 34 ESSENCE 精华 12 的不足）；`PlayerEvent` 不进 `world_hash`、不进命令日志。

### 2.8 联机半章禁止清单（并入 §9 总表）

- 不在 P0–P2 做客户端预测写入/回滚；不让 Follower/客户端跑任何能写权威状态的模拟入口；
- 不做周期性全量快照；不把 JSON 当线协议；不用 `string.GetHashCode()` 当指纹；
- 不让网络线程直接持有 `World`（只通过命令通道与 `SnapshotSource`）；
- 不在单机分支之外再写一套“联机专用模拟”（同一 `step_world`）；
- 不在未做快照校验/`epoch` 门控前宣称“支持中途加入”；
- 不把状态同步当默认；不做 P2P；不做无反作弊说明的公网服务承诺；
- 不把 `NetCmd`/`Pause`/`Speed` 写进 `world_hash`；不用到达时间/墙钟决定裁决顺序。

### 2.9 I-06 时间机器（P0 回放观看/时间轴只读；P1 分支命名空间提案，未冻结；2026-12-18 裁决回填）

> 依据：`synthesis/ideas/I-06-world-time-machine/verdict.md`（采纳路线 B 分阶段：P0 只读回放观看 + 时间轴；P1 If-世界分支需 R0 v0.4；P2 延后；驳回实时倒带与内嵌编码器）；接口草案见 12 章 §10.5；UI 入口见 11 §4.7。

- **P0（回放观看 + 时间轴，只读）**：单机/回放/观战共用 12 章 NWRP v1 + `ReplayCheckpoint`/`KeyframeRef` + 22 事件史/编年史；`TimelineCursor.cursor_tick`、书签、镜头为 UI 会话状态（不入档、不进 `world_hash`、不进命令日志）；拖动只改观看位置，松手从最近关键帧重放到精确 tick 并做 `StateHash`@50 / `world_hash`@400 校验（M-08-2）；**不修改原存档**。联机下回放/观战只读消费同一命令日志，**不新增网络消息**；`Speed`/`Pause` 仅观众节奏（12 §10.2）；`StateHash` 每 50 tick 上报（§2.3）不变。
- **P1（If-世界分支，需 R0 v0.4 登记后才可实施；未冻结）**：从任意 keyframe 分叉为独立存档文件（`saves/branches/<branch_id>.wbsv`），新分支命名空间 `BranchId`/`branch_id` + 派生元数据 `{parent_world_id, parent_tick, parent_world_hash, label}`（段 1 meta 或 12 §10.5 提案的新 TOC 字段，**未冻结**）；`world_seed`/`rule_hash`/`data_hash`/`generator_fp` 原样保留以保持确定性；原分支文件字节不变；分支独立命令日志与 `seq`/`epoch` 命名空间；分支对照（diff：人口/疆域/事件/指标）为只读派生展示、不入 `world_hash`；联机仅在单机/私房使用，**不引入跨分支锁步**，不做联机协作回放标注（P2 延后）。
- **P2/驳回**：编年史影片/相册导出、世界见证者自动导览、集锦、失败博物馆、时间胶囊、联机回放标注延后；**实时倒带（rewind buffer）与内嵌编码器驳回**（导出走外部离线工具/脚本）。分支增量门控：`prototype/time-machine-branch` 实测单分支增量 ≥ 全量 50% 或恢复 >200 ms 时回退为「仅 P0 + 导出快照文件」。
- **用例**：`DA-25…DA-28`/`AR-23` 见 14 §5.6 与 26 §2.2（全部 `[未运行]`；`DA-28` 待 R0 v0.4）。

---

## 3. Mod 分层与 RON overlay 五阶段

### 3.1 分层总览与四条设计铁律

```text
                       ┌─────────────────────────── 安装/信任层 ───────────────────────────┐
  mods/<id>/mod.ron ──▶│ 清单解析 → 依赖闭包(三色 DFS/Kahn) → 环/不兼容/版本范围检测 → 事务式启用(commit/rollback) │
  content/*.ron        └───────────────┬───────────────────────────────────────────────────┘
  patches/*.ron                        ▼
  rules/*.ron            ┌──────────── wb_mod 加载管线（overlay 五阶段）────────────┐
  interactions/*.ron     │ 0 Register → 1 Load(inherit/deferred)                         │──▶ DataPack(Arc, 不可变)
  lang/*.ftl, ui/*.ron   │ → 2 Patch(mods 拓扑序; interactions 最后)                     │      ├─ data_hash / content_hash
  assets/*               │ → 3 Finalize(校验 + 未读字段审计 + 来源可查)                  │      └─ 对 02 §7.2 的 validate()
                         │ → 4 Hash/Publish（DataRevision += 1）                         │
                         └───────────────┬───────────────────────────────────────────────┘
                                         ▼
   wb_script（保留名，不创建；P0–P2 无脚本）──(若重访) 钩子回调 ──▶ HookDispatch（有序、预算、只读视图 + 命令出箱）
                                                                       │
                                                                       ▼
   wb_sim 八阶段：1 Command → 2 Environment → 3 Perception → 4 Planning → 5 Adjudicate → 6 Move → 7 Cycle → 8 Event
                                                                       │                                   │
                                                                       ▼                                   ▼
                                                             Mod/Narrative 命令（经裁决）            Fact 事件流 ──▶ 11/14/22/24/调试
```

**四条设计铁律（写入评审清单）**：

1. **数据 Mod 不含代码**：纯 RON 的物种/群系/物品/建筑/科技/神力/规则/事件文案/UI 布局；可被完全校验、完全哈希（`content_hash`）。
2. **脚本/钩子只能提议不能写入**：任何扩展拿到的是只读 `&WorldView` 与 `CommandOutbox`；写世界必须走 `Command`（`Issuer::Mod`/`Issuer::Narrative`），与玩家同一裁决路径（28 的 `can_start` 二次校验思想；C-04 硬约束③）。
3. **实例只存 ID 不存引用**：实体/UI/缓存只保存 `AssetId`（或 `(mod_id, local_id)` 稳定字符串 ID + `DataRevision`），不保存 `&Asset`/对象引用（Porcupine `AssetLibrary<T>::Add` 覆写不更新既有引用、NML `AssetLinker` 直引是反例；专题 13 C10）。
4. **加载顺序与哈希确定**：所有遍历按稳定键排序 `(topo_layer, mod_id, path)`；`content_hash` 进联机握手；热重载不得影响已开始的世界除非显式 `SafeFields`（§3.5）。

**分层与 crate 归属（〔R0:C-03/CRATE-03/06/07〕）**：

| 层 | 内容 | 阶段（01 X8 / 16） | crate/owner | 说明 |
|---|---|---|---|---|
| 数据层 | `content/*.ron`、`patches/*.ron`、`interactions/*.ron`、`lang/*.ftl`、`ui/*.ron`、`assets/*` | **P0–P2 主线**（可选扩展） | `wb_data`（类型/校验/data_hash）+ `wb_mod`（overlay/依赖/mod_data） | 本章 owner overlay 语义与 `PatchOp`；`CreatureDef`/`RuleDef` 字段归 20 章 |
| 行为 DSL 层 | `rules/*.ron` 闭集 `ActionSpec` 规则（加载期编译为强类型动作向量） | P2（随 20 章规则 DSL） | `wb_data`（解析/编译/求值） | 与 LLM 合法动作清单同源（24 章）；不引入 VM |
| 钩子层 | `HookId` H01–H19 + `HookDispatch` + `CommandOutbox` + `Fuel` | P1 建表/引擎内建；P2 对 Mod 开放 | `wb_api`（纯类型）+ `wb_sim`（`HookDispatch` 注入点） | 单注入点、有序、预算、异常隔离 |
| 调试/治理面 | `capabilities`、`list_*`、`origin_of`、`--validate-mods`、信任分级、Mod 目录 | P1–P2 | `wb_mod`/`wb_headless`/`wb_app` | 见 §5.6/§6.4 |
| 脚本层 | WASM/受限 Lua/Rhai 运行时 | **deferred（不在蓝图书范围）** | `wb_script` **保留名、不创建** | 仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/H01–H19）；§4 |

### 3.2 目录、清单与命名空间

**目录约定（建议；文件名不强制=ID，ID 以文件内 `id` 为准；同一 Mod 可自由拆文件）**：

```text
assets/base/                     # 官方内容（只读基准，命名空间 base:）
  species/*.ron  biomes/*.ron  items/*.ron  buildings/*.ron  tech/*.ron  powers/*.ron
  rules/*.ron    events/*.ron  ui/*.ron     lang/zh-CN.ftl  assets/…
mods/<mod_id>/                   # 第三方 Mod（按 manifest 启用；mod_id 形如 author.name）
  mod.ron                        # 清单（见下）
  content/<type>/*.ron           # 新定义（可 inherit 官方或其它 Mod）
  patches/*.ron                  # 对既有定义的补丁（PatchList）
  interactions/*.ron             # 最后应用的“对他人内容的交互补丁”（CDDA mod_interactions 思想）
  rules/*.ron                    # 闭集行为 DSL（RuleDef；字段归 20 章）
  ui/*.ron  lang/*.ftl           # 可选表现层
  assets/…                       # 贴图/音频（VFS 覆盖，§6.3）
  scripts/*.wasm                 # 仅保留路径；P0–P2 不加载（§4）
saves/<world_id>/*.wbsv          # 存档；Mod 状态在段 20 mod_data（§6.2）
```

**`ModManifest`（crate `wb_mod`；登记进 02 类型登记簿 57 号）**：

```rust
pub struct ModManifest {
    pub id: ModId,                         // 稳定 ID：author.name（[a-z0-9_.-]，≤64 B）；全局唯一
    pub name: String,
    pub version: SemVer,                   // 1.2.0
    pub api_version: RangeExpr,            // 宿主内容/脚本 API 的 SemVer 范围（^1.0）
    pub game_version: RangeExpr,           // 目标游戏版本（^0.1）
    pub data_schema: u32,                  // 内容 schema 版本（可迁移）
    pub save_schema: u32,                  // Mod 自身存档数据版本（写入 ModData.schema_version）
    pub depends: Vec<ModDep>,              // 硬依赖（带版本范围）
    pub optional_depends: Vec<ModDep>,
    pub incompatible_with: Vec<ModId>,
    pub load_after: Vec<ModId>,            // 仅排序提示（不构成依赖）
    pub capabilities: Vec<CapabilityId>,   // 自省：提供哪些 hook/命令/资产/事件（H19）
    pub content_hash: Option<[u8; 32]>,    // 安装时由加载器回填/校验（blake3）
    pub signature: Option<Signature>,      // 可选（P3）
    pub trust: Trust,                      // Verified | Unverified（NML 信任分级思想）
}
pub struct ModDep { pub id: ModId, pub range: RangeExpr }
pub enum Trust { Verified, Unverified }
```

```ron
// mods/alice.more_beasts/mod.ron
ModManifest(
    id: "alice.more_beasts",
    name: "更多异兽",
    version: "1.2.0",
    api_version: "^1.0",
    game_version: "^0.1",
    data_schema: 1,
    save_schema: 1,
    depends: [ModDep(id: "base.core", range: "^1.0")],
    optional_depends: [ModDep(id: "bob.seasons", range: ">=0.3")],
    incompatible_with: [],
    load_after: ["alice.flora"],
    capabilities: ["hook:H13", "ui:toolbar"],
    content_hash: None,
    signature: None,
    trust: Unverified,
)
```

- **RON 格式约定（与 `wb_data` 一致）**：启用 RON `Extensions::IMPLICIT_SOME`（或全量写 `Some(...)`），否则 `Option` 字段必须显式 `Some`（【代码事实】[依据: `prototype/content-schema` 原型结论；`synthesis/blueprint/prototype-results.md` §content-schema；INBOX 2026-12-18T00:45]）；解析/语义错误带 `(mod_id, file, path/loc, 期望/实际)`；`#[serde(deny_unknown_fields)]` + 未读字段审计（§3.4 Finalize）。**不选 YAML**（解析歧义、无 schema 直连），JSON 仅作导出/工具格式（专题 13 维度推荐表）。
- **命名空间与 ID**：官方内容命名空间 `base:`；Mod 内容强制 `mod_id:local_id`（`SpeciesId`/`ItemId`/`AssetId` 等均为稳定字符串 `namespace:id` 的强类型包装；`AssetId = (ModId, local_id)`）；模板/抽象原型可用 `$` 或 `_` 前缀，**不可被实例化也不可被 UI 枚举**（32-worldbox-mcp `AssetCatalog` 的模板过滤思想）；`base:` 仅官方使用；重复 `(namespace, local)` 在 Register 阶段即报错。
- **版本四层**在 §6.1；`content_hash` 与 `rule_hash`、`data_hash` 三分见 12 §1/§8。

### 3.3 依赖求解与事务式启用（GAP-24）

参考 31-neomodloader 的 `ModEnablePlan` Commit/Rollback 与三色 DFS（`ModDepenSolveService.cs:84-109,144-172`；`ModEnablePlan.cs:5-20`），并补上 31 缺的两件事：**依赖带 SemVer 范围**（31 只有 UID，`ParseVersion` 全仓无调用者）与**停用/卸载也做成计划**（31 无法卸载已加载 Mod，禁用只下次启动生效，`InstalledMod.cs:76-85`）。

```rust
pub struct ModEnablePlan {
    pub requested_roots: Vec<ModId>,
    pub auto_enabled: Vec<ModId>,          // 被硬依赖拉入者
    pub planned_enabled: Vec<ModId>,       // 闭包
    pub load_order: Vec<ModId>,            // 拓扑层 → 同层按 mod_id 字典序
    pub desired_snapshot: Vec<ModId>,      // 用于 rollback 的旧启用集合
    pub system_ids: Vec<(ModId, u16)>,     // 0x8000..=0xFFFF 分配表（入段 17 + content_hash 元数据）
}
pub enum EnableError {
    MissingDep { of: ModId, need: ModId, range: RangeExpr },
    VersionMismatch { mod_: ModId, need: RangeExpr, got: SemVer },
    Cycle(Vec<ModId>), Incompatible { a: ModId, b: ModId }, ApiMismatch { mod_: ModId },
    TooManyMods, SystemIdExhausted, StrictValidation { mod_: ModId, first: String },
}
```

**启用计划算法（纯图计算；成功才提交，失败整体回滚）**：

```text
fn build_enable_plan(requested, installed) -> Result<ModEnablePlan, EnableError>:
    # 1) 硬依赖闭包：三色 DFS（白=未访/灰=在栈/黑=完成）；缺失硬依赖→MissingDep；灰遇灰→Cycle
    # 2) 版本范围校验：dep.range 满足 installed[dep].version，否则 VersionMismatch
    # 3) 互斥校验：planned ∩ incompatible_with != ∅ → Incompatible
    # 4) 可选依赖：若已安装且范围匹配→启用并记录 capability；否则仅禁用相关能力（不阻断）
    # 5) 拓扑分层：Kahn；同层按 mod_id 字节序；load_after 仅作同层/相邻层提示（不得违反 depends）
    # 6) API/game 版本：api_version 不含当前 WB_API_VERSION 主版本 → ApiMismatch；game_version 不含当前版本 → 严格房拒绝、单机警告
    # 7) SystemId 分配：按 (topo_layer, mod_id) 升序从 0x8000 起连续分配，≤0xFFFF；不得占 0x0001..=0x7FFF
    # 8) 返回计划；UI 显示闭包与新增启用项，用户确认后 commit
fn commit_enable_plan(plan) -> Result<(), ModError>:
    写 enabled 集合 + 清编译/校验缓存；启动加载时按 load_order 执行 overlay 五阶段
    任一阶段失败 → rollback_enable_plan(plan.desired_snapshot)（不注册半成品）
```

- **事务式启用**：`CommitEnablePlan` 落盘启用集合，`RollbackEnablePlan` 按 `desired_snapshot` 复原（NML 同款）；**新安装的 Mod 默认禁用**，首次启用需显式确认（`ModDownloadService.Install` 对新电脑上的 Mod 一律 `setModDisabled(uid,true)`，`ModDownloadService.cs:204-226`）；未验证 Mod 首次启用弹安全提示。
- **阶段化生命周期（两段/三段栅栏）**：`content`（登记/加载/补丁/校验）→ `hooks`（注册处理器并 `freeze()`）→ `runtime`（世界挂载）；全部 `content` 先于全部 `hooks`，全部 `hooks` 先于 `runtime`（NML `OnLoad→Init→PostInit` 两段栅栏教训：>5 个插件时单段初始化几乎必出顺序 bug）。
- **停用/卸载**：只做“下次启动生效”的计划（`desired_snapshot` 不含该 Mod）；运行期不卸载代码 Mod；热重载只做 `SafeFields`（§3.5）。`order_override` 仅可在不违反 `depends` 的前提下调整同层顺序；若覆盖结果改变拓扑，严格模式报错。
- **确定性排序**：`topo_layer`/`mod_id` 均为字节序；`load_order` 与 `system_ids` 入段 17 `mods`（〔R0:C-03/SAVE-17〕）与 `content_hash` 元数据；读档时按同一分配表恢复，**分配表不一致 = `data_hash` 不一致**（R0-OPEN-08 的 23 章细化；〔R0:C-02/SYS-8000〕）。
- **SystemId 分配规则**：`MOD(id)` 的十六进制号 = `0x8000 + rank`，`rank` 为启用计划 `(topo_layer, mod_id)` 排序后的下标；Mod 的随机只能用 `derive_seed(world_seed, MOD(sys), entity, tick, purpose)`（`purpose` 为 Mod 声明的固定标签，不是计数器；〔R0:C-02/HASH-01〕）；未登记/未在 `freq.ron` overlay 声明者不得调用模拟随机，不得使用 0x0001–0x7FFF。
- **`freq.ron` overlay**：Mod 可声明自己的周期系统（`FreqSpec` overlay；`sys ∈ 0x8000..=0xFFFF`、`phase ∈ 1..=8`、`period ∈ 冻结允许表`、`budget` 指向既有 `BUD-*`），加载期与核心表同样校验（同 `freq.ron` 规则：`(sys,variant)` 唯一、`phase ∈ 1..=8`、`period` ∈ 允许表、`budget` 指向 `〔R0:C-04/BUD-*〕`；引用〔R0:C-02/SYS-8000〕）；**Mod 不得新增阶段或改变八阶段顺序**（R-MM §3.7 禁止清单）。

### 3.4 数据 overlay 五阶段（`OverlayStage`）

与 02 §7 的“Mod overlay 五阶段（Register → Load → Patch → Finalize 校验 → Hash，23 章 owner）”及 I-03 P0 的 `wb_data` 加载阶段 0–5 对齐；`wb_data` 拥有类型/schema/`validate()`，`wb_mod` 拥有 overlay/补丁/依赖/哈希组装。`Patch` 阶段内部按**两段**执行：先 `PatchMods`（Mod 拓扑序），再 `Interactions`（对他人内容的交互补丁，最后应用；CDDA `mod_interactions` 思想）。

| 阶段 | 目标 | 输入 | 输出 | 失败处置 | 确定性 |
|---|---|---|---|---|---|
| **0 Register** | 只登记 `(id, type, source_path, owner_mod)`，不解析交叉引用 | `base` + 已启用 Mod 的 `content/`、`patches/`、`interactions/`、`rules/` | 登记表（按 `(type, id)` 索引） | 重复 `(namespace, local)` → 启动失败；非法命名空间 → 失败 | 按 `(mod_id, path)` 字典序扫描 |
| **1 Load** | 解析定义；处理 `inherit`/多父/延迟引用 | 登记表 + RON 文本 | 原型表（未定型） | 解析错带 `file:line:col`；未知基 → 进 `deferred` 队列，最多重试 N 轮直到稳定；环 → 终止报环路径 | 严格按登记序；`deferred` 重试按 id 排序 |
| **2 Patch** | 2a `PatchMods`：按 `load_order` 拓扑序应用 `patches/*.ron`（外层 = Mod 序；内层 = 文件路径字典序 → 文件内声明序）；2b `Interactions`：最后应用 `interactions/*.ron` | 原型表 + `PatchList` | 最终原型表 + 每字段来源 `FieldOrigin` | 目标 ID 不存在/类型不符/未知字段 → 错误（严格）或警告（`--mods.lax`）；删除不存在项 → 警告不报错 | 顺序全序；`When` 条件在加载期求值并计入 `data_hash` |
| **3 Finalize** | 全面校验 + 未读字段审计 + 来源可查 | 最终原型表 | 校验报告 `ContentDiagnostic[]` | 默认**启动失败**（严格模式）；`--mods.lax` 降级为警告但禁止进入联机严格房 | 校验顺序按 `(type, id)` |
| **4 Hash/Publish** | 每文件 blake3 → 排序汇总；`DataPack(Arc)` 换包；`DataRevision += 1` | 最终字节 + 顺序 + 来源表 | `data_hash`/`content_hash`、不可变 `DataPack` | 哈希失败即中止（不发布半成品） | 哈希输入 `(mod_id, path, bytes)` 排序后拼接 |

- **继承展开时机**：`Load` 只解析 `inherit` 链（多父顺序、`abstract`、环检测、前向/未知名进 `deferred`）；字段从父链的最终拷贝发生在 `Patch` 之后、`Finalize` 校验之前，按 `(topo_layer, id)` 拓扑序求值（`Inherited(parent_id, field)` 延迟绑定到父的补丁后最终值）。因此**对父定义的 Patch 会传播到未显式覆盖该字段的子定义**；子显式字段/补丁覆盖父值。

**继承（`inherit`）语义（本章 owner；§11 D-23-08）**[依据: R-MM §3.2.3；专题 13 C2]：

- 单父默认；多父显式：`inherit: ["base:human", "archetype:warrior"]`，**按声明顺序依次合并，后者覆盖前者（last-wins）**；列表字段**整体替换**（要追加用显式 `Append`）；`abstract: true` 原型不可实例化、不进图鉴/UI 枚举；继承环检测（灰遇灰报错并给出环路径）；跨类型字段报错（除非显式 `convert`）；父字段与子字段的最终来源记录在 `FieldOrigin`。
- 未知基/前向引用进 `deferred`（CDDA `generic_factory` 的 `deferred` 延迟重试，`generic_factory.h:245-286`；Widelands 两阶段注册/懒加载，`description_manager.cc:74-210`）；`finalize` 清空 `abstracts` 并检查所有 `deferred` 已解析。

**闭集补丁操作 `PatchOp`（本章 owner；RON 示例见 fusion-notes §D）**：

> 命名边界（已裁决·M-08-6）：本章 `PatchOp` 专指 **Mod overlay 补丁**（`patches/*.ron`/`interactions/*.ron`，8 类；02 登记簿 57 号 owner=23）；20 章 `CreatureDef` 内的补丁字段已定名 `overlay_ops`（`OverlayOp`，6 类，owner 20；`mod_ops` 未采用，不再叫 `PatchOp`）；O-23-17 已关闭。R0 `C-03/TYPE-*` 尚未为 `PatchOp`/`OverlayOp` 单列行，待 R0 v0.4 补登记（A2-25）。


| 操作 | 语义 | 示例（要点） | 备注 |
|---|---|---|---|
| `Replace` | 整字段替换（含数组） | `Replace(target:"base:species/wolf", path:"diet", value:[…])` | 默认禁止跨类型（整数→数组报错，除非 `convert`） |
| `Merge` | 结构字段递归合并（同名字段后者胜，undefined 路径报错） | `Merge(target:…, fields:( moves:( walk:1600 ) ))` | 字段必须已存在于目标 schema（未知键 → 未读字段审计报错） |
| `Append` / `Prepend` | 数组尾部/头部追加；按全等或主键 `id` 去重 | `Append(target:…, path:"tags", value:["pack_hunter"])` | 仅对列表/集合；标量报错；避免 34 的“列表翻倍”陷阱 |
| `Remove` / `RemoveList` | 删除数组元素（`match`）或清空整表 | `Remove(target:…, path:"relations", match:( kind:"FearIfArmed" ))` | 删除不存在项 → 警告（数据友好），不报错；目标不存在 → 错误 |
| `Relative` | 数值相对修改：`add` / `mul` 可组合，固定顺序 **`(base + add) × mul`**（与逐鹿 `ModifierPipeline` 的 `(base+ΣAdd)×ΠMult` 同构，`33-zhulu-rebuild` 精华 3） | `Relative(target:…, fields:( moves:( walk:( mul:1200 ) ) ))` | 定点/整数；比例用 Q12（如 1200＝×1.2 若由 schema 定义；`wb_data` 决定表示，见 20 章） |
| `When` | 条件补丁：仅当条件成立时应用 `then` | `When(cond: HasMod("bob.seasons"), then: Box(Merge(…)))` | 条件集合：`HasMod(id)`、`CapabilityExists(cap)`、`FieldEq(path, value)`、`GameVersion(range)`；在 Patch 阶段求值，**结果进 `data_hash`** |
| `New`（顶级定义） | 新增定义：`Species(id:"alice.more_beasts:snow_wolf", …)` | — | 命名空间强制 `mod_id:local` |

**`PatchList` RON 样例（主文件最小样例；完整 8 类样例在 fusion-notes §D）**：

```ron
// mods/alice.more_beasts/patches/wolf_fix.ron
PatchList(
    version: 1,
    ops: [
        Replace(target: "base:species/wolf", path: "diet", value: [Prey("boar"), Prey("deer")]),
        Merge(target: "base:species/wolf", fields: ( moves: ( walk: 1600 ) )),
        Append(target: "base:species/wolf", path: "tags", value: ["pack_hunter"]),
        Relative(target: "base:species/wolf", fields: ( moves: ( walk: ( add: 0, mul: 1200 ) ) )),
        Remove(target: "base:species/wolf", path: "relations", match: ( kind: "FearIfArmed" )),
        When(cond: HasMod("bob.seasons"), then: Box(Merge(target: "base:species/wolf", fields: ( … )))),
    ],
)
```

**Finalize 校验清单（与 02 §7.2 `wb_data::validate()`、20 章内容门禁合并；不死守第二套）**：① 引用可达（species→item→building→规则条件引用的 tag/状态/事件/资产）；② 数值范围/单位（如 0–100 vs 0–1 的易错点，年龄/质量/速度用 schema 单位）；③ 科技 DAG 无环；④ 关系表对称性（有向关系不要求反向）；⑤ 枚举/闭集 `ActionSpec`/属性名合法（`wb_data::dsl::atoms` 为单一真源，20 章）；⑥ 标识符无歧义、命名空间合法；⑦ 继承环/`deferred` 残留 = 0；⑧ 未读字段审计（未知键报告 `(mod_id, file, path)`）；⑨ `data_schema`/`api_version`/`game_version` 校验（§6.1）；⑩ 本地化缺键（严格模式加载期报错；H15 的 locale 键派生）；⑪ `save_schema` 与已存在的 `mod_data` 段兼容（读档时走 Mod 的 `migrate` 钩子，§6.2）。

**哈希与 `DataRevision`（`Hash/Publish`）**：

```text
data_hash = blake3( "WBDH1"
    || sorted_for (mod_id, path, bytes) in 所有已加载文件（base 的 mod_id 记为 "base"）:
         u32(len(mod_id)) || mod_id || u32(len(path)) || path || u64(len(bytes)) || bytes
    || overlay_meta （load_order、system_ids、When 求值结果、data_schema） )
content_hash = data_hash（握手用；覆盖影响模拟的字段值，不只文件名；〔R0:C-03/SAVE-04〕）
rule_hash    = blake3( "WBRH1" || 模拟/构建版本 || 核心常量 || 规则 DSL 编译版本 || （若重访脚本层）模块字节码哈希 )
```

- **`DataPack` 不可变**：`Arc<DataPack>`；换包走 `ArcSwap<DataPack>`；`DataRevision: u64` 每次换包 +1；所有派生缓存（AI 观察者、图标/文本缓存、寻路/规则索引、UI 模板）必须按 `DataRevision` 失效（SS14 `PrototypesReloadedEventArgs` 要求各系统订阅，漏订即读旧数据；Widelands `modify_unit` 不重算依赖是反例；专题 13 C11）。
- **来源可查（可解释性）**：`origin_of(type, id, field_path) -> Option<FieldOrigin { mod_id, file, op_kind, ordinal }>`；`FieldOrigin` 不进 `world_hash`，供排错/UI/日志（逐鹿 `Reason` 进 UI 的思想，33 精华 3）。

### 3.5 热重载（三档，默认最保守）

| 档 | 触发 | 允许变化 | 进行中世界 | 多人 |
|---|---|---|---|---|
| `Off` | — | 无 | — | — |
| **`NewWorldOnly`（默认）** | 文件变化后手动“应用”或重启 | 任意内容（新增/删除/改字段） | 环境记录 `data_hash`，不一致时提示“数据已变，仅新世界生效”（02 §7.2 已有） | 只影响新房间 |
| `SafeFields`（可选） | 显式 `#[hot]` 白名单字段 | 名称/描述/图标/音效/纯调参（不改变规则拓扑的数值） | `ArcSwap<DataPack>` 原子换包 + `DataRevision += 1` 失效派生缓存 + `Fact::DataHotReloaded { hash }`；必要时 `epoch += 1` | 排序者广播新 `content_hash`；未同步端被要求刷新或踢出（不允许“半新半旧”） |
| `RestartRequired` | schema 变更/增删定义/脚本字节码变化 | — | 禁止 | 禁止 |

- **实施要点**：① 实例只存 `AssetId`，查表读新 `DataPack`；② `DataRevision` 变化使 UI 图标/文本缓存、AI 观察者缓存、规则索引失效（注册缓存所有者清单）；③ 热重载是本地编辑行为，**不得在多人中静默生效**；④ 热重载事件进 `Fact`（`Fact::DataHotReloaded`）以便回放解释；**回放时 `data_hash` 固定，热重载在回放中视为外部输入（`ExternalInput` 的 `Patch` 类）或禁用**（24 章/12 §10.4）；⑤ 不承诺运行期卸载/替换代码 Mod（31 不能卸载；14 热重载需全系统订阅；专题 13 F4）。

### 3.6 跨 Mod 条件补丁、冲突策略与内容治理

- **跨 Mod 条件补丁是一等需求**（CDDA `mod_interactions/<mod_id>/`、RimWorld `PatchOperationFindMod`/`LoadFolders.xml` 的 `IfModActive` 都说明必须由加载器原生支持，而不是让作者写脚本猜；ext-research-oss-game-mods §0 第 2 条）：本项目的 `When` 覆盖“某 Mod 存在 / 能力存在 / 字段等值 / 游戏版本范围”，`interactions/*.ron` 覆盖“对他人内容的交互补丁”。
- **确定性冲突策略**：顺序 = `load_order`（拓扑层→字典序）→ 文件路径字典序 → 文件内声明序；同字段多次修改后者胜，但每步记录 `FieldOrigin`，`origin_of` 可查；core 命名空间 `base:` 禁止 Mod 定义（只能 Patch）；`incompatible_with` 在启用计划期拒绝；两个 Mod 提供同名 `mod_id` 不可能（安装期唯一）。
- **未知/未加载 Mod 的引用**：存档引用了未安装 Mod 的内容 ID → 读档时**不得静默替换为默认值**；按 12 §7.5 的指纹三档处置：`content_hash`/`rule_hash` 不一致 → 仅提示 / 禁回放 / 拒绝（`--allow-missing-mods` 仅单机只看不写，严格房拒绝）；缺失内容清单进段 1 meta JSON 与 `LoadError`。
- **治理（GAP-24 的产品化边界）**：本地目录默认禁用 + 显式启用 + 首次安全提示 + 失败回滚（P1–P2 必做）；下载队列/工坊/目录拉取/信任分级/签名/资产按哈希分发为 **P3 可选**（§9.2 列为不做+重访触发）；所有分发形态都遵守“下载→显式确认→启用”，禁止下载即执行（NML 自动下载/提权解压是反例，专题 13 C16）。

---

## 4. 脚本扩展：五条硬约束与 deferred 口径

### 4.1 结论与方案对照

**结论（I-01 裁决 B adopted；R0 v0.3 C-03/CRATE-06；SHARED_CONTEXT M-05；专题 13 C5/F1）**：蓝图阶段（P0–P2）**不设脚本层**——行为用数据 DSL + Mod overlay 承载；**`wb_script` 为保留名、不创建**；不公开 ABI、不实现脚本 VM；仅在 `wb_api` 预留 `Observation`/`Intent`/`HookHost`/`H01–H19` 端口。`SCRIPT`（`0x0004`）在〔R0:C-02/SYS-0004〕为“保留未启用”（owner 23/20），重访通过前不得调用。**脚本化 Mod 运行时 deferred（远期可选，不在蓝图书范围）**；VM 选型只做离线评估——`prototype/script-bench` 即该离线评估（§4.5），其结论归档，不改变 I-01 裁决。

| 维度 | 数据行为 DSL（**P2 主线**） | WASM（**deferred**，若重访） | Lua（不推荐；deferred 范畴） | Rhai（点缀；deferred） |
|---|---|---|---|---|
| 确定性 | 天然（闭集强类型 `ActionSpec`，无浮点/墙钟/GC 时序） | 可保证（整数/定点 API、禁 libm、fuel 计量） | 难（浮点、GC、`pairs` 顺序、元表、库函数） | 中（纯 Rust、可限操作；浮点仍在） |
| 沙箱/安全 | 最高（无代码执行） | 高（白名单 host imports；无 fs/net/env；内存+fuel） | 低–中（逃逸面大） | 中–高（可禁 I/O、限步数） |
| 性能 | 最高（加载期解析/编译为强类型动作） | 中（wasmi ≈0.42 µs、wasmtime ≈0.13 µs/调用，见 §4.5） | 低–中（解释执行，热路径不可用） | 中（≈16.2 µs/调用） |
| 热重载 | 易（重解析） | 中（重实例化，状态需显式导出/导入） | 易 | 易 |
| 与 Rust 集成 | 原生 | 好（WIT，多语言作者） | 好（mlua） | 最好（纯 Rust 类型） |
| 表达力 | 有限（闭集动作/条件） | 高（任意逻辑） | 高 | 高 |
| 联机/回放 | 完美 | 好（模块哈希进 `rule_hash` + fuel 确定） | 差 | 中 |
| 代表先例 | Widelands production program（`production_program.cc:1231-1255`）、28 动作注册表 | 16-veloren WIT 插件（`plugin/module.rs:31-66`） | Porcupine 每慢帧 Lua 回调是性能陷阱 | — |
| 本项目结论 | **首版主路线** | **deferred** | **不首选；deferred 仅重访评估** | **仅点缀（≤~20 次/tick）** |

**明确禁止用于自研**：运行时 C# 编译 + 公共化私有成员 + Harmony（31 NML 的 283 文件/约 31 MB 加载器、`ModCompileLoadService.cs:1051-1071`；每次宿主更新必重建引用，且无沙箱）；纯反射/补丁桥（32 MCP 的 11 条 gotcha、34 的约 51–94 处 Harmonic 写入口拦截）——它们是闭源宿主的移植期手段，不是自研架构。

### 4.2 脚本五条硬约束（裁决 C-04；命中任一条即否决）

| # | 约束 | 在 23 章的落点与强制方式 |
|---:|---|---|
| ① | 只扩展四类：考虑项/条件纯函数（只读 `AgentFacts`/事件）、权重/效用曲线（数据）、Effect/任务完成回调（宿主事务内、可按 `source` 回滚）、自定义工作/事件/节点元数据（注册到宿主类型表 + schema 校验） | 数据侧：`RuleDef`/`weights.ron`（`wb_data`，I-02 B0）；若重访脚本：host imports 只暴露只读查询 + `emit_intent`（§4.4） |
| ② | 每 tick 核心循环不调脚本；脚本只在决策边界/事件/任务完成被调用 | `SCRIPT` 仅在 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 决策边界；`C-04/GATE-13` 断言核心每 tick 循环脚本调用计数 == 0；`SCRIPT` 为事件驱动例外项（`period=0`，不生成周期条目；〔R0:C-02/SYS-0004〕） |
| ③ | 不得直接改世界或持有实体引用 | 类型上只给 `&WorldView`（只读、分页、按稳定 ID）+ `CommandOutbox`；写世界只能 `emit_command`/`emit_intent` 经 `Adjudicate` 二次校验；`wb_script`（若建）不依赖 `wb_sim`/`wb_world`/`wb_data`（〔R0:C-03/CRATE-06/15〕） |
| ④ | 宿主提供只读快照、派生 RNG、限时/限调用沙箱、错误告警与降级 | `Observation`/`WorldView`；`derive_seed(world_seed, SCRIPT, script_id, tick, purpose)` 或 `MOD(id)`；fuel/内存/`epoch_interruption` 超时；失败 → `Fact::ModFault` → 回退原生 AI/默认行为（§5.4） |
| ⑤ | 脚本 VM（Rhai/Lua/WASM）蓝图阶段只做离线评估不承诺 | 本章 §4.1/§4.5 仅归档评估；不建 crate、不公开 ABI；`BUD-SCRIPT` 为保留键，未启用为 0（〔R0:C-04/BUD-SCRIPT〕） |

**注（I-09 竞技场裁决，2026-12-17）**：可编程竞技场的**数据 IR**（A-lite 可视化规则积木/卡牌 + B 数据 DSL 竞技场，共享 Arena IR）属“闭集动作/条件 + 权重数据 + 元数据注册”，**不触发脚本重访、不建 `wb_script`、不启用 `SCRIPT`（`0x0004` 保持保留未启用）**；WASM 竞技场（C，wasmi）**延后**，若启用需新裁决 + R0 v0.4；详见 §4.7。

### 4.3 重访触发条件（与 I-01 verdict 四项条件一致，全部满足才重访）

1. **核心玩法闭环 P1 稳定、数据 DSL schema v1 冻结**（`RuleDef`/`ActionSpec` 已稳定运行一个里程碑）；
2. 内容/Mod 作者出现 **≥5 个 DSL 无法表达的具体用例**（记录在案，而非泛泛“想写代码”）；
3. `prototype/script-bench`（EV-P25…EV-P28）显示脚本调用可控制在 **≤0.4 ms/4 ms（P3 条件预留；M-05）** 且**确定性/回放可验证**（同输入逐位一致；跨平台 `[待验证]`）；
4. 具备 **6–9 人周独立排期**（不挤占主线）；且若建 `wb_script`，只依赖 `wb_core + wb_api`（〔R0:C-03/CRATE-06〕）。

重访被否/延后的理由（如实记录）：与数据 DSL 能力重叠；`BUD-SCRIPT` 当前恒为 0（保留键；P3 重访通过时按 M-05 条件预留 ≤0.4 ms，〔R0:C-04/BUD-SCRIPT〕）；WASM 工具链/确定性/状态序列化成本；C-lite 6–9 人周、D 竞技场 8–16 人周（I-01 verdict）。

### 4.4 若重访的 WASM 设计草案（deferred；不在蓝图书范围）

- **crate/依赖**：若创建 `wb_script`，仅依赖 `wb_core` + `wb_api`（+ 可选 VM 运行时，feature-gate），由 `wb_app`/`wb_headless` 以 feature 注入，`wb_sim` 不依赖（〔R0:C-03/CRATE-06〕）。
- **后端口径（M-05，2026-12-17 主进程裁决）**：**wasmi 为确定性默认后端；wasmtime 仅离线/竞技场加速；Rhai 仅点缀（≤~20 次/tick）**。脚本子预算 **≤0.4 ms 仅作 P3 条件性预留，不进 13/23 主线预算**；主线预算键 `BUD-SCRIPT` **当前恒为 0**（保留键；P3 重访通过时按 M-05 条件预留 ≤0.4 ms，〔R0:C-04/BUD-SCRIPT〕；`C-04/GATE-13` `[待实测 GAP-P03]`）。
- **接口（WIT component，草案；仅重访时定型）**：

```wit
package worldbox:mod@1.0.0;
interface host {
    record cell { x: s32, y: s32 }
    get-tick: func() -> u64;                               // 只读模拟时间
    view-roster-len: func() -> u32;                        // 只读快照查询（分页）
    view-roster-row: func(idx: u32) -> list<u8>;           // 序列化行（稳定 ID、整数/定点）
    rng-stream: func(sys: u16, entity: u64, tick: u64, salt: u64) -> u64; // 确定性随机：只返回一个 u64
    emit-intent: func(op: u16, payload: list<u8>);         // 唯一写入口（经 Adjudicate）
    log: func(level: u8, msg: string);                     // 限频；写 Fact（限流）
}
interface guest {
    on-hook: func(hook: u16, payload: list<u8>) -> u32;    // 0=Continue,1=SkipRest,2=Error
}
```

- **沙箱**：禁止 WASI fs/net/env；只导出上述 host imports；每次调用计 `fuel`（默认 `100_000`/tick/模块 `[本稿推断，待验证]`；R-MM §3.3.2/§3.7 的起点）；内存上限 `16 MiB`/实例 `[本稿推断，待验证]`；`epoch_interruption` 硬超时；模块字节码 `blake3` 进 `rule_hash`；`api_version` 不匹配拒绝加载；模块状态由 Mod 自己 `export_state()/import_state()` 进 `mod_data`（段 20，§6.2）；宿主只提供整数/定点 API 与 `rng_stream`，**不提供**浮点 libm（sin/pow/exp 跨平台不保证）；guest 输出只当“意图集合”，宿主按 `OrderKey` 排序后裁决。
- **确定性契约（脚本版，与 12 §1 对齐）**：禁墙钟/随机源；禁浮点进裁决；禁顺序依赖（宿主传数组按稳定 ID 排序）；超 fuel/超时 → 中断本次调用 → `Fact::ModFault`（限频）→ 回退默认行为，不拖垮 tick；联机房要求所有端 `content_hash`（含脚本哈希）一致，Follower 不执行“权威脚本”，只按权威命令/事件镜像；**脚本存档/回放须记录运行时名 + 版本 + 配置**（wasmi 的 `compilation_mode`/`floats`/fuel 默认单价等；换运行时版本后 fuel/ops 上限不得静默沿用，prototype 结论 5）。
- **与任务卡/R-MM 的差异（已按 M-05 裁决改口径）**：R-MM §3.3.2 写 “wasmtime + WIT + fuel”，本章按 M-05 改为 wasmi 默认、wasmtime 仅离线/竞技场；R-MM 的 P3 可选 WASM 改为 deferred（不在蓝图书范围；重访条件 §4.3）。

### 4.5 `prototype/script-bench` 证据归档（离线评估；不改变裁决）

> 证据登记：`evidence-ledger.md` v1.2 已分配 **EV-P25…EV-P28**；下述数字均为 `【代码事实】`（原型实测·开发机；EV-P25…EV-P28）+ **`[原型未迁移]`**，不是验收阈值（DR-06）。

**fixture/口径**：`prototype/script-bench/`（独立 Cargo 项目）；同一段最小“生物决策 think”逻辑（输入 8 个只读 i32 事实 + 8 邻域 `(kind, dist)`；输出 `(action << 3) | dir`，全程 i32/i64 整数与定点，无浮点；Rhai 2378 B、WAT 703 B）；三引擎输出对 Rust 参考实现在 **131,072 条固定种子输入上逐位一致（mismatches=0）**；依赖 `rhai 1.27.0`（default-features=false，features=`["std"]`）、`wasmi 2.0.6`（`consume_fuel(true)` + `floats(false)`，默认 `LazyTranslation`）、`wasmtime 51.0.1`（`consume_fuel(true)`）；**编译配置** `[profile.release] opt-level=3, lto="thin", codegen-units=1`，rustc 1.100.1 `x86_64-pc-windows-msvc`；**主机** i7-12700H（14 核/20 线程，24 MiB L3）/15.8 GiB/Win11；3 次完整运行取中位；测试期约 50% 背景负载（部分指标波动 20–40%）。所有数字均 `【代码事实】[依据: prototype-results §script-bench；`prototype/script-bench/results/summary.txt`；EV-P25…EV-P28]` + **`[原型未迁移]`**，不是验收阈值（DR-06）。

| 引擎/模式 | 单次调用均值（n=1000，3 次中位） | 每 tick 批量 N=4000（100 tick，中位） | 每实例内存 | 0.4 ms 条件子预算内可服务调用数（推导） | 备注 |
|---|---|---|---|---|---|
| Rhai 1.27，`max_operations=0` | **16.2 µs**（16.17） | **73.50 ms/tick**（1837% of 4 ms） | ≈0.5 KiB（`Scope` 4×i64） | ≈22–25 次/tick | 约 21–22 ns/op，最大路径 ≈744 ops；N=1000 已 16.78 ms/tick；仅点缀档可用 |
| wasmi 2.0.6，fuel reset 20k/次 | **0.42 µs**（0.418） | **1.474 ms/tick**（36.9% of 4 ms） | **69.6 KiB/实例**（1 页 64 KiB + ≈5.5 KiB 开销） | ≈810–1,080（保守 ~800） | 纯 Rust 解释器、可 `floats(false)`；**坑**：默认 `LazyTranslation` 首次调用额外 +2905 fuel（Eager 或预热一次；`probe.txt`） |
| wasmtime 51，fuel reset 20k/次 | **0.13 µs**（表内 n=1000 主口径 0.149；逐次计时被本机 `Instant` 100 ns 粒度量化） | **0.573 ms/tick**（14.3% of 4 ms） | **79.2 KiB/实例**（1 页 64 KiB + ≈15 KiB 开销） | ≈2,800–3,400 | JIT；模块编译 2.58 ms（首次 4.42 ms）、实例创建 10.3 µs、二进制约 17 MB、冷构建约 4 分钟（wasmtime+Cranelift 链接成本） |

- **每实体一实例不可行**：wasm 实例最小 1 页 64 KiB 内存（wasmi 69.6 KiB、wasmtime 79.2 KiB/实例）→ 4,000 实体 ≈272/309 MiB `【推算】[据原型实测·原型未迁移]`；可行方案是“每 worker/分区 1 个 `Store+Instance` + 每实体固定状态区（本逻辑 ≤64 B，4,000 实体 ≈256 KiB `[原型口径·原型未迁移]`）按偏移传入”，或只为少量英雄/神话实体各建实例（40–200 个 ≈2.8–15.8 MiB `【推算】`）；wasmi 实例创建 32.4 µs、wasmtime 10.3 µs，**不可在 tick 热路径新建**，须加载期/池化。Rhai 每实例状态仅 ≈0.5 KiB/创建 200 ns，可行但受解释速度限制。
- **限额机制**：Rhai `max_operations` 忙循环 10k/50k 上限分别在约 0.21/1.08 ms 内确定性中止；wasmi/wasmtime fuel 10k/50k 忙循环在 3.9–26.6 µs 内 `OutOfFuel` trap；正常 think 全部通过（Rhai 最大路径 ≈744 ops；wasmi 稳态 745–883 fuel；wasmtime 658–784 fuel）。**两套 fuel 单价不可直接比较**，运行时升级后单价可能变化。
- **确定性未验证项 `[待验证]`**：wasmtime JIT 跨平台/跨 CPU 逐位一致（无浮点模块未测；浮点需 `cranelift_nan_canonicalization(true)`）；wasmi `Eager` + `deterministic` 特性；跨平台逐位一致；真实 `WorldView` 构造/编码成本与 host imports 每次跨界成本；多线程分区独立 `Store/Instance` + 固定归约下的 `world_hash` 一致与扩展比；更复杂脚本（200–1000 ops）成本曲线与状态序列化耗时。
- **对主线的含义**：即使将来重访，也只能在**决策边界**低频调用（错峰 `think_rate`），并必须由宿主按稳定 ID 累加预算提前截断回退；性能上 wasmi 可覆盖默认档/大档与竞技场（100–1000 单位 0.04–0.44 ms/tick `[原型未迁移]`），但工具链/确定性/状态序列化成本仍在——这是 deferred 而非 P2 的直接原因。

### 4.6 数据行为 DSL（`ActionSpec`，闭环主路线）

- P2 的行为扩展走**闭集规则 DSL**：`rules/*.ron` 的 `RuleDef(on, when, then, priority, weight, cooldown, tags, source)`（字段/语法/EBNF 归 20 章 owner；`wb_data::dsl::atoms` 为条件/效果原子单一真源，M-04）。加载期把 `ActionSpec` 解析/编译为强类型 `Action` 向量（Widelands 生产程序把字符串指令解析为 `Action` 向量，运行期热点不进 VM，`production_program.cc:1231-1255`；专题 13 C5）。
- **闭集**：每个 `Action`/`Condition` 都有宿主定义的 `can_start/step/finish` 或纯求值语义；新增动作类型要改引擎（`wb_data` 类型表 + 版本）；Mod 只能组合闭集内原子，并可在 `Finalize` 校验（⑤）。
- **与 LLM 同源**：同一套“合法动作/条件清单”供 24 章 LLM 提案做候选集约束（候选 ≤20，规则裁决，模板 fallback）；Mod 与 LLM 都不得发明新动作。
- **Mod 叠加**：Mod 可用 `New` 加规则、用 `PatchOp` 改权重/冷却、用 `When(HasMod(...))` 做条件规则；规则求值是确定性模拟的一部分（每端同跑），**不通过钩子出箱**；规则性能预算归 20/13（规则求值 ≤0.5 ms/tick 目标与事件索引选择性列为 20 章验收，不在本章重开预算）。
- **示例（示意；最终以 20 章 schema 为准）**：

```ron
// mods/alice.more_beasts/rules/pack_hunt.ron
RuleDef(
    id: "alice.more_beasts:pack_hunt",
    on: Event(Key("prey_spotted")),
    when: All([Tag(subject, "pack_hunter"), Dist(subject, target, Le(72))]),
    then: [Action("howl"), Action("move_toward", target: Target)],
    priority: 100,
    weight: 1000,
    cooldown: 40,
    source: Mod("alice.more_beasts"),
)
```

### 4.7 可编程竞技场（I-09 裁决：V2 候选·不进 V1·门控后独立 `wb_arena`；2026-12-17 裁决回填）

> 依据：`synthesis/ideas/I-09-arena-programming/verdict.md`（主进程 2026-12-17 裁决；探索/辩论摘要见 `exploration.md`/`debate.md`）。一句话裁决：**可编程竞技场不进 V1 主线**；采纳 P0 离线 spike（A-lite + B，共享 Arena IR，不建 crate/不排主线）；P1 五道门控通过后才进入 V2 候选实现（独立 `wb_arena` crate、8 条硬约束、确定性计数裁决、3 个新哈希角色进 R0 v0.4 候选）；C（wasm 脚本）延后、D 仅离线解说 P2；在线/赛季/云排行驳回。R0 候选登记见 `CONTRACTS-R0.md` §8.3（`V04-11…V04-16`）；需求条目见 `GAME_DEV_REQUIREMENTS.md` F-192…F-196；门控清单见 `workspace/state/queue.md`「V2 评估门控」。

- **定位与范围**：竞技场是独立玩法模式（`Mode::Arena`，提议入口「竞技场/试炼场」），**不进 V0/V1 范围、不阻塞主线**（U37/U40 先做出完整可玩的整体游戏）。P0 只做离线 spike：A-lite（可视化规则积木/卡牌）+ B（数据 DSL 竞技场，共享 Arena IR）的可行性、闭集规则语言、确定性语义（固定 tick、纯函数 + 计数式裁决）、共享脚本包内容哈希、8 条硬约束落法、性能配额；产出 `prototype/arena-spike/` 或设计稿，只读现有 `wb_core`/`wb_api` 概念，**不修改主线 crate**。
- **五道门控（P1，任一不满足即不启动实现）**：① V0/V1 可玩闭环已达成且稳定；② R0 v0.4 已发布且明确竞技场类型/命名空间/哈希角色；③ 闭集规则语言与内容沙箱通过审校（无需 `wb_script` 复活；若需 wasm 则另行裁决）；④ 性能配额/确定性回放/共享包内容哈希（3 个新哈希角色）通过测试；⑤ 主进程批准新裁决 + 架构巡检无 P0。
- **独立 crate `wb_arena`（V2 候选，门控后）**：隔离竞技场、不污染 `wb_sim`/`wb_world` 主路径；依赖方向：仅 `wb_core` + `wb_api` + `wb_data`（纯数据定义）+ optional `wasmi`（feature 默认关），上层只读 `wb_api` 类型与独立 `ArenaWorld`；`wb_app`/`wb_headless` 以 feature `arena` 注入（默认关）；`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL，`wb_arena` 出现 `wb_sim`/`wb_render`/`wb_save`/`wb_net` 即 FAIL；`#![forbid(unsafe_code)]`；**不建 `wb_script`、不启用 `SCRIPT` SystemId**（与 I-01 一致）；`BUD-ARENA`（提议，独立预算键，不进 13/23 主线预算表；`BUD-SCRIPT` 保持 0）与 `GATE-ARENA`（候选门禁：主线 crate 不依赖 `wb_arena`、主线每 tick 调用计数 == 0、arena 双实例逐 tick 哈希一致、金样回放字节一致、不触碰主线存档文件）。
- **A-lite + B 首发**：A-lite 可视化规则积木（卡牌式）+ B 数据 DSL 竞技场，共享同一 **Arena IR**（`Program`/`Rule`/`Cond`/`Selector`/`ArenaOp`，闭集条件/选择器/动作/记忆槽位）；闭集规则 schema 复用 `wb_data` 原子单一真源（M-04 口径）；无脚本引擎。**C（WASM 脚本 / wasmi）延后**（需新裁决：沙箱/计量/确定性/内存/版本）；**D（外部 LLM）仅离线解说可选（P2）**，在线代理玩家驳回、不参与主线模拟。
- **类型/命名空间与哈希角色（R0 v0.4 候选）**：领域类型 `ArenaPack`/`ArenaScenario`/`RulesetDef`/`LevelDef`/`Arena IR` 留 `wb_arena` 内（若需进 `wb_api` 如 `ArenaObservation`/`ArenaReplayHeader` 按“只做加法”登记 `TYPE-xx`）；独立容器 `.wbarena`/`replay.json`/`trace.jsonl` 与独立存档命名空间，**不占主线 0–22 段号、不入主线 `world_hash`/`data_hash`、不写主线存档**；动作枚举映射 `IntentKind` 9 白名单子集，不改 `wb_api` 白名单；**3 个新哈希角色**：竞技场规则包（`arena_ruleset`）、竞技场脚本包（`arena_pack`）、竞技场回放（`arena_replay`），复用 `wb_core::blake3`（M-14 单源）；确定性复用 `wb_core` rng/`derive_seed(arena_seed, ARENA, …)`，不引入新随机源、不做浮点博弈（计数式裁决）。
- **P2 与驳回项**：P1 最小观战 + P2 场地、本地 ELO/幽灵/本地锦标赛、8–10 关；社区数据包（规则包/脚本包）走闭集校验 + `content_hash` + 沙箱，**新下载默认禁用、试跑后允许**；本地 ELO/观战/离线解说为本地派生文件（不入档、不入 `world_hash`）；**在线赛季/云排行驳回**（随联机能力另行评估）。
- **测试与巡检**：提议测试族 `R-26` / 用例 `AR-T01…`（IR 编译/双实例一致/回放一致/预算中止/恶意包/ELO 公式/关卡金样；全部未排期，V2 门控后另计）；每次架构巡检 A 线在 V2 前复查竞技场是否被误带入主线 `wb_sim`/`wb_world`（P0 即冻结）；见 `ARCH_HEALTH_PATROL.md` §1 注。

---

## 5. 钩子 H01–H19、只读视图、命令出箱与沙箱

### 5.1 事件枢纽规范（单注入点 + 有序处理器）

单注入点与排序思路综合专题 13 C6 与 R-MM §3.4；证据来自 w06-modloader-wiki 的 Listener/Handler（NML 用 HarmonyTranspiler 注入“依次调用各处理器”，动机是解决多 Mod 各自 Prefix/Postfix 冲突与性能问题；`Mod进阶教程2-监听与处理.md:3-16`）、SS14 定向事件总线、DFHack 生命周期扇出（`Core::onStateChange`）与逐鹿补丁登记“四件套”（33 精华 1）的教训：

- **单注入点**：引擎在每个钩子点只调用一次 `HookDispatch::emit(hook, ctx)`（`wb_sim` 实现 `wb_api::HookDispatch`；〔R0:C-03/CRATE-09〕），内部按 **`(phase_rank, priority, mod_load_rank, handler_id)`** 升序调用处理器；Mod 不做“抢补丁”，不注册第二注入点。
- **注册冻结**：启动/加载阶段注册，`freeze()` 后不可变；热重载时重建新的 `HookDispatch` 再 `ArcSwap` 替换（避免运行时锁）。
- **处理器类型**：只读观察者（`&WorldView`）、命令出箱（写 `CommandOutbox`）、UI/渲染（仅客户端本地）、内容加载（数据 Mod 阶段 0–4 钩子）。v0 引擎内建的 12 个 Must 钩子由宿主 crate 实现（不执行第三方代码）。
- **异常隔离**：单个处理器 panic/错误被 `catch_unwind` 捕获并记 `Fact::ModFault { mod_id, hook, reason }`（每 Mod 每 tick 最多 1 条，限频），不影响后续处理器与其他 Mod（NML `ModFeatureManager` 异常只影响单特征）。
- **预算**：每钩子点每 Mod `Fuel`（确定性工作量计数，不是墙钟；超限截断并记 `Fact::ModBudgetExceeded`；每钩子点每 Mod 的默认 `mods.hook_fuel` 见 §7.4 `[本稿推断，待验证]`）。
- **只读视图 + 命令出箱从类型上保证“不能直接写世界”**；并行阶段（阶段 3 Perception / 阶段 4 Planning）**不派发可写出箱的钩子**（只允许 H13 类只读事实观察）；所有写意图在串行阶段（1/5/6/8）统一裁决。
- **调用时序约束（C-06）**：钩子在**模拟线程**上同步调用（v0 均为宿主内建）；若未来有 guest 脚本，只在决策边界/事件/任务完成调用，**不在每 tick 核心循环调脚本**（§4.2 ②；`SCRIPT` 例外项）。

### 5.2 订阅点清单 H01–H19（`HookId`；本章 owner，绑定〔R0:C-03/TYPE-19〕）

`v0` 列＝P1 建表时首批启用（**12 个 Must**：H01、H02、H04、H05、H06、H07、H08、H09、H12、H13、H14、H19）；其余 `Should`（H03、H10、H11、H15、H16、H17）按 P2 内容推进；`Nice`（H18）随 24 章。`HookId` 枚举一旦发布只追加、不改语义（编号 H01–H19 冻结）。完整载荷/顺序键/预算表见 fusion-notes §C。

| ID | 订阅点 | 触发时机（阶段） | 权限 | v0 | 级别 | 备注/先例 |
|---|---|---|---|---|---|---|
| H01 | `content.pre_register` / `content.post_register` | 数据加载各阶段边界（Register 前后；启动期） | 数据 Mod：读/改内容 patch | 是 | Must | Widelands `preload.lua`/`postload.lua`（`lua_root.cc:831-935,943-960`）；数据层由 `wb_mod` overlay 承担 |
| H02 | `content.finalize` | Finalize 校验前（只读）/后（事件） | 只读；可追加校验规则（数据） | 是 | Must | 校验前只读、校验后发 `Fact`；不执行代码 |
| H03 | `world.gen_stage(stage)` | 世界生成 17 步各阶段（生成期，非 tick） | 只读视图 + 生成器贡献（确定性，须用 `stream`） | 否 | Should | 加群系/物种投放；受 `WORLDGEN` 子种子槽约束〔R0:C-02/SYS-0001〕 |
| H04 | `sim.tick_begin(tick)` | 八阶段前（阶段 1 之前；每 tick） | 只读 + 出箱（只允许产出下一 tick 起的命令） | 是 | Must | 宿主内建/低频；guest 不在每 tick 调用 |
| H05 | `sim.phase_begin(phase)` / `sim.phase_end(phase)` | 每阶段前后（阶段 1–8） | 只读 + 出箱（**仅串行阶段 1/5/6/7/8**；3/4 只读） | 是 | Must | 对应 SS14 `UpdatesAfter/Before` 拓扑显式化（`EntitySystemManager.cs:244`） |
| H06 | `cmd.received(cmd)` | 命令进入 `Phase::Command`（阶段 1） | 只读 + 可拒绝/改写（白名单） | 是 | Must | 排序者端与各端可拦截/审计；改写仅限白名单字段 |
| H07 | `cmd.applied(cmd, receipt)` | 命令应用后（阶段 1 内） | 只读 | 是 | Must | 审计/日志/成就；拒绝时带 `RefuseReason` |
| H08 | `terrain.pre_change(cell, old)` / `terrain.changed(cell, old, new)` | 地形改写前后（`WorldMap::edit` 事务；阶段 2/6/编辑命令） | 只读 + 出箱 | 是 | Must | Mindustry `TilePreChange/TileChange` 双事件（`Tile.java:240-299,609-705`）；`Pre` 记旧值，`Change` 建新值 |
| H09 | `entity.spawned(key, kind)` / `entity.died(key, cause)` / `entity.removed(key)` | 名册/动物/物品变化（阶段 6/8 `DeferredOps` 生效后） | 只读 + 出箱 | 是 | Must | 由 `Fact` 派生订阅；`died` 带统一 `DeathCause`（C-15） |
| H10 | `item.transferred(receipt)` | `custody::transfer` 回执（阶段 6） | 只读 | 否 | Should | 物流/任务 Mod；与 07 章 `Receipt` 一致 |
| H11 | `job.created/claimed/completed/failed(job)` | 工单状态机迁移（阶段 4/6/7） | 只读 + 出箱 | 否 | Should | 与 07 章一致 |
| H12 | `realm.*`：`founded/destroyed/ruler_changed`、`war.declared/ended`、`treaty.signed`、`settlement.founded/abandoned`、`disaster.started/ended` | `Phase::Cycle/Event` 产生事实时（阶段 7/8） | 只读 + 出箱 | 是 | Must | 对应“联合国/文明扩展”类 Mod；全部来自 `Fact` |
| H13 | `fact.published(fact)` | 阶段 8 事实归档后（按 `EventId` 升序） | 只读 | 是 | Must | 叙事层/UI/回放/成就主入口；先有结构化 `Fact`，才不需要 DFHack 式轮询高水位推导事件（`EventManager.cpp:316-460`） |
| H14 | `save.before(world)` / `save.after(bytes)` / `load.after(world)` / `world.unload` | 存读档/卸载边界（阶段 8 `SAVE` 前后） | 读；Mod 状态读写（`ModData`）；`world.unload` 清理定时器 | 是 | Must | DFHack `SC_WORLD_LOADED/UNLOADED` 生命周期（`Core.cpp:1817-1933`）；`mod_data` 只在此写（§6.2） |
| H15 | `ui.toolbar(tab)` / `ui.panel` / `ui.overlay` / `ui.command_palette` | 客户端 UI 构建/每帧（仅本地） | 仅客户端本地（不改世界、不进 `world_hash`） | 否 | Should | NML 三级布局（页签→栏目→按钮）与本地化键派生（w06 精华 5）；缺 locale 键加载期报错（11 章） |
| H16 | `render.overlay(cell)` / `render.sprite_override` | 渲染查询（每帧/每块，仅本地） | 只读、必须快；`FxEvent` 仅表现层 | 否 | Should | Porcupine 覆盖层 5 秒重烘焙（`OverlayMap.cs:253-305`）；须有缓存与预算；pixelfx 结论：`FxAct` 仅表现层，hit-stop 不冻结 10 Hz tick（M-06） |
| H17 | `net.mod_channel(channel, payload, from_authority)` | 收到 `ModChannel`（**仅权威端执行**） | 只读 + 出箱（权威端裁决后广播；Follower 只读） | 否 | Should | 34 的命名通道 + `IsAuthority`（`WbmpApi.cs:23-122`）；加 schema/大小/频率上限 |
| H18 | `narrative.before_task` / `narrative.after_adjudicate` | LLM 任务入队前/裁决后（任务边界） | 只读（脱敏/替换模板/审计） | 否 | Nice | 24 章；允许 Mod 提供内容，不允许写规则 |
| H19 | `capabilities.query` | 启动/连接握手/工具发现 | 只读 | 是 | Must | 对外宣告提供哪些命令/资产/事件/hook，供 11 UI、调试面、工具自省（32 的 `capabilities` 思想） |

**`HookId` 枚举（`wb_api`；与〔R0:C-03/TYPE-19〕`HookHost`/`HookId` 绑定）**：

```rust
#[repr(u16)]
pub enum HookId {
    ContentPreRegister = 1, ContentPostRegister = 2, ContentFinalize = 3,
    WorldGenStage = 4, SimTickBegin = 5, SimPhaseBegin = 6, SimPhaseEnd = 7,
    CmdReceived = 8, CmdApplied = 9, TerrainPreChange = 10, TerrainChanged = 11,
    EntitySpawned = 12, EntityDied = 13, EntityRemoved = 14, ItemTransferred = 15,
    JobChanged = 16, RealmEvent = 17, FactPublished = 18, SaveBefore = 19, SaveAfter = 20,
    LoadAfter = 21, WorldUnload = 22, UiBuild = 23, RenderQuery = 24, ModChannel = 25,
    NarrativeBoundary = 26, CapabilitiesQuery = 27, // 逻辑编号以 H01–H19 订阅点表为准；一律只追加
}
```

（注：`HookId` 的 `#[repr(u16)]` 数值用于线协议/清单 `capabilities`，与 H 编号（H01–H19，表级契约）分开管理；对外文档与清单只写 `"hook:H13"` 这类表编号。）

### 5.3 `WorldView` 只读视图（跨渲染/UI/调试/Mod/LLM 共用）

〔R0:C-03/TYPE-03〕冻结语义：`tile(cell) -> TerrainView`、`entity(id, kind) -> Option<EntityView>`、`in_rect`/`in_radius`（**分页、按稳定 ID 升序**）、`settlement_summary`、`visible_chunks`；**不返回内部容器引用、不返回 `&mut`、不暴露 SoA 槽位**。

```rust
// wb_api（只读）
pub trait WorldViewRead {
    fn tile(&self, cell: Cell) -> TerrainView;                       // 拷贝出的只读结构
    fn entity(&self, id: PermId, kind: EntityKind) -> Option<EntityView>;
    fn in_rect(&self, rect: CellRect, limit: u32) -> Page<EntityView>;   // 稳定 ID 升序、游标分页
    fn in_radius(&self, center: Cell, r: u16, limit: u32) -> Page<EntityView>;
    fn settlement_summary(&self, id: SettlementId) -> Option<SettlementSummary>;
    fn visible_chunks(&self, rect: CellRect) -> ChunkIter<'_>;
}
```

- **成本与上限**：`in_rect`/`in_radius` 走 8×8 CSR 空间桶（09 章），单次调用页大小受 `view.max_rows_per_call`（默认 64，`[本稿推断，待验证]`）约束；超限返回截断页 + 游标，由调用方分帧循环；H13/H04/H05 的 `WorldView` 每 tick 复用同一只读快照，不重复构造。
- **不返回 `&mut` 的强制**：`wb_api` 不依赖 `wb_sim`/`wb_world` 内部类型（只暴露 `TerrainView`/`EntityView`/`SettlementSummary` 值类型）；`wb_sim` 实现 `ViewSource`；编译期即可阻止钩子写世界。
- `Observation`（〔R0:C-03/TYPE-13〕）是脚本/决策输入的裁剪版：`self_view`、`cues ≤8`、`settlement`、`events ≤4`、`tick`；`Intent`（TYPE-14）白名单 `{Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal}` 与原生 AI 走同一 `can_*` 与 `OrderKey` 裁决。

### 5.4 `HookCtx`、`CommandOutbox`、`Fuel` 与调用伪代码

```rust
// wb_api（TYPE-19 HookHost 的上下文形态；字段可加私有辅助，不改公共含义）
pub struct HookCtx<'a> {
    pub view: &'a dyn WorldViewRead,          // 只读视图
    pub tick: Tick, pub phase: Phase,
    pub hook: HookId,
    pub outbox: &'a mut CommandOutbox,        // 唯一写出口：产出 Intent/Command（经 Adjudicate）
    pub fuel: &'a mut Fuel,                   // 确定性工作量预算（计数，不是墙钟）
}
pub enum HookOutcome { Continue, SkipRest, Error }
pub struct Fuel { used: u32, limit: u32 }     // 默认 limit 由配置 ModConfig.hook_fuel 给定
pub struct CommandOutbox { intents: SmallVec<[Intent; 4]>, cmds: SmallVec<[CommandDraft; 2]> }
```

```rust
fn emit(hook: HookId, w: &World, tick: Tick, phase: Phase) {
    let Some(list) = hooks.get(&hook) else { return };        // 已按 (rank, mod_load_rank, handler_id) 排序
    let view = w.read_only_view();                             // 只读快照，隐藏可变性
    for h in list {                                            // 注册已 freeze；热重载换整张表
        let mut fuel = Fuel::new(h.budget());                  // 每 Mod 每钩子点
        let mut outbox = CommandOutbox::default();
        let mut ctx = HookCtx { view: &view, tick, phase, hook, outbox: &mut outbox, fuel: &mut fuel };
        match std::panic::catch_unwind(AssertUnwindSafe(|| h.on_event(&mut ctx))) {
            Ok(HookOutcome::Continue) => w.defer_commands(outbox.take()),   // 串行阶段并入裁决；并行阶段丢弃可写项
            Ok(HookOutcome::SkipRest) => break,
            Ok(HookOutcome::Error) | Err(_) => {
                w.push_fact_limited(Fact::ModFault { mod_id: h.mod_id(), hook, reason: FaultReason::PanicOrError });
                // 每 Mod 每 tick 最多 1 条（限频）
            }
        }
        if fuel.exhausted() {
            w.push_fact_limited(Fact::ModBudgetExceeded { mod_id: h.mod_id(), hook });
            break;
        }
    }
}
```

- **事件/事实（本章新增 `Fact` 变体，登记进 12 §8 的 `facts` 段 14）**：`Fact::ModFault { mod_id, hook, reason }`、`Fact::ModBudgetExceeded { mod_id, hook }`、`Fact::DataHotReloaded { hash: [u8; 32] }`、`Fact::ModChannelRejected { mod_id, channel, reason }`。全部只进 `facts` 段：本章决定它们标注 `#[mp_checksum_excluded]`——**不进 `world_hash`、进 `file_hash`**（D-23-15；**已裁决·M-08-4**：诊断类 Fact 不进 `world_hash`；O-23-11 已关闭），理由见 §6.2.1 ⑥。
- **确定性**：排序键全序；`Fuel` 计数按确定性工作量（ops/指令数/fuel 单位），不读墙钟；墙钟只作遥测与失控熔断（触发 `Fact::ModFault`）；钩子输出按 `OrderKey` 排序后裁决，`world_hash` 与处理器输出顺序无关。

### 5.5 沙箱清单（威胁 × 层 × 对策）

| 威胁 | 数据 Mod | 行为 DSL（`ActionSpec`） | WASM（P3 deferred） | 对策 |
|---|---|---|---|---|
| 任意代码执行 | 无（不可能） | 无（闭集动作） | 有（受限） | 沙箱 + 显式用户启用 + 来源信任标记（新下载默认禁用）+ 不建运行时（当前） |
| 改宿主状态 | 不可能（只加载数据） | 只能 `emit_intent`/动作白名单 | 只能 `emit_intent` | 类型系统：`&WorldView` + `CommandOutbox`；`Adjudicate` 二次校验 |
| 读文件/网络/环境 | 无 | 无 | 禁止 WASI fs/net/env | 只导出白名单 host imports；资源只经 VFS `load(path)` 沙箱 |
| 资源耗尽 | 加载期大小上限（`mods.max_data_bytes`）、文件数/路径深度上限 | 每 tick 评估上限（20/13 预算）；事件索引选择性 | `fuel` + 内存上限 + `epoch_interruption` 超时 + 加载期池化 | 超限中止并记 `Fact::ModFault/ModBudgetExceeded`；不静默丢（记 `deferred`/欠账） |
| 非确定性 | 无（纯数据；`When` 加载期求值） | 无（闭集 + 整数/定点参数） | host 只给确定性 API | 禁浮点 libm/墙钟/哈希随机；`OrderKey` 排序；`content_hash` 握手 |
| 版本漂移 | `data_schema` + 迁移链 | 规则 DSL 编译版本进 `rule_hash` | `api_version` + 模块哈希 | 清单 + 加载期校验；字节码哈希进 `rule_hash` |
| 热重载破坏进行中世界 | 默认禁止（`NewWorldOnly`） | 默认禁止 | 禁止（除非 `SafeFields` 白名单） | 三档热重载策略（§3.5）；多人广播 `content_hash` |
| 提示注入（内容进 LLM） | 文本字段上限/清洗（24 章） | — | — | Mod/玩家文本只进独立消息，不携带格式契约（24 §7） |
| 路径穿越/恶意存档 | 资源路径规范化包含判定；`SaveFileReader` 式 stat-before-open/大小上限/撕裂读（12 §6.4；32 精华 10） | — | — | `ModId`/文件名黑名单字符；规范化后前缀判断 |
| 补丁冲突/覆盖不明 | `PatchOp` 全序 + `FieldOrigin` + `origin_of` | — | — | 严格模式未知字段/类型不符报错；删除不存在项仅警告并记录 |

### 5.6 内建扩展/调试面清单（自研从 M0/P1 起内建，替代 WorldBox 式反射）

**WorldBox 被迫反射的五个教训（R-MM §3.6.1；32/31/35/w06）**：无公开 API → 插件访问私有成员与 Harmony 补丁面（约 51–94 处，宿主一更新就碎）；外部调试只能靠反射 + 猜委托字段 + 探测能力（32 的 29 工具 3 原语）；多 Mod 抢补丁冲突与 Prefix/Postfix 性能；事件只能靠轮询高水位/集合差推导（DFHack `EventManager`）；模拟与外部调用无协作边界（主线程阻塞 I/O、线程归属不明）。**反向要求**：稳定 `wb_api` + 只读视图 + 结构化 `Fact` + 单注入点钩子 + 命令入队 + 分阶段可观测性。

| 能力 | 接口形态 | 阶段 | 说明 |
|---|---|---|---|
| 命令与来源 | `Command{seq, commit_tick, issuer, kind}` + `IntentEnvelope` + 回执 | P0 | 单机先跑通同一路径；Mod/LLM/网络只是不同 `Issuer` |
| 资产注册表 + 发现 | `AssetRegistry<T>` + `list_*`/`get_*`；模板资产过滤 `$`/`_`；`capabilities` 实时 schema（H19） | P0 | 内容规模与工具规模解耦（32 精华 3） |
| 只读世界视图 | `WorldViewRead`（分页/按 ID/视野裁剪；不暴露内部容器；永不 `&mut`） | P0–P1 | UI/调试/LLM/Mod 共用；避免 32 的 `GetSimpleList` 全量拷贝 |
| 事实事件流 | `Fact { id, tick, kind, subjects, place, source, caused_by, is_major }`（22/12 owner） | P1 | 叙事/成就/统计/回放/测试断言共用 |
| 钩子注册表 | `HookDispatch` + `HookCtx` + `CommandOutbox` + `Fuel` | P1 | §5.1–§5.4；加载期冻结 |
| 内容 overlay 与 lint | `wb_mod` 五阶段 + `patch` + `origin_of` + `--validate-mods` + `mod_data` | P1–P2 | §3；GAP-04/24 |
| 分阶段可观测性 | `PerfCounter`：每 phase/system/Mod/hook 计数/耗时；只读快照供调试面板 | P0–P1 | Mindustry `PerfCounter`（`core/Logic.java:464-500`）、DFHack `PerfCounters`、逐鹿分帧预算 |
| 有效暂停模型 | `PauseSources { user, modal, loading, script, llm_wait } -> effective_paused()`；提供解除阻塞命令 | P1 | 32 精华 12：把用户意图暂停与阻塞源分开，缺失符号不得合并成“未暂停” |
| 主线程/帧边界调度 | 对外 `enqueue(cmd)`；对内 `tick_begin/end` 钩子；任何外部回调只在帧边界 | P1 | 模拟线程独占 World 已天然满足；不再加协作锁（DFHack `CoreSuspender` 是黑盒方案） |
| 有界调试桥（仅 debug 构建） | feature `debug_bridge`：本地 HTTP/pipe，绑 `127.0.0.1`，token 认证，准入闸（并发 ≤8、排队 2 s 超时、60 s 兜底），存档路径沙箱（`canonicalize` 前缀判断），先 `stat` 再限量读（≤256 MiB），逐命令声明线程归属 | P1–P2 | 取自 32 的四件套（`HttpBridge.cs:58-70,515-551,584-645`、`SaveInbox`）；**不是 MUST**，不进发布构建 |
| Mod 工具栏扩展 | H15 页签→栏目→按钮；按钮绑定 `actionId`；本地化键派生；缺键加载期失败（11 章） | P1–P2 | w06 精华 5 |
| 无头回归 | `wb_headless`：`replay`/`bench`/`net-loopback`/`serve`/`scenario`/`--validate-mods` | P0–P2 | 与 12 §10.1/02 §9.2 命令表一致 |

**明确不内建**：私有字段访问、运行时字节码补丁/Harmony 式拦截、跨线程直接调用 `World`、无界反射桥、在模拟线程里做阻塞 I/O、未版本化的“万能”事件对象。**WorldBox 反射 API 只作闭源生态/迁移参考，不是本项目的长期契约**（DR-07；31/32/34 教训）。

### 5.7 与 11/14/24/26 章的钩子边界

- **11 章**：`H15` 仅提供 Mod 工具栏/面板数据（`ui.toolbar`/`ui.panel`），不直接改世界；`H16` 覆盖层数据只读、按块查询、有缓存与预算；调试面板消费 `origin_of`/`capabilities`/`PerfCounter`/`DebugPanel`（〔R0:C-03/TYPE-12〕）。
- **14/26 章**：`MP-T*`/`MOD-T*`/`HK-T*` 测试 ID 族由 26 章登记索引；14 章定策略与门禁，本章 §8 给用例。
- **24 章**：`H18` `narrative.before_task/after_adjudicate` 仅 Nice，且只在任务边界（非 tick 热路径）；`NarrativeCmd` 白名单由 24 定义；`SharedNarrative` 广播仅展示。
- **22 章**：`Fact` 是唯一事实流（〔R0:C-03/TYPE-21/SAVE-14〕）；H12/H13 消费 `Fact`，不另造事件。

---

## 6. 版本兼容、存档归属、哈希与资源覆盖

### 6.1 版本兼容四层（五字段）

| 层 | 字段（清单/握手） | 协商时机 | 不匹配后果 | 来源/先例 |
|---|---|---|---|---|
| 协议版本 | `proto: u16`（`NetMsg::Hello/Welcome`；`WBN1.ver`） | 连接握手 | `Reject{VersionMismatch{local,remote}}`；不连接 | 34 `ConnectKey="WBMP/4"`（`NetProtocol.cs:15-20`）；Widelands `NETWORK_PROTOCOL_VERSION=33` |
| 宿主 API | `api_version: RangeExpr`（SemVer 范围；`WB_API_VERSION`） | Mod 加载（启用计划） | 拒绝加载或降级禁用该 Mod，给可读原因 | DFHack `plugin_abi_version` 强校验（`PluginManager.cpp:244-400`）；`wb_api` 版本规则（R0 §3.2 `wb_api` 版本规则） |
| 内容 schema | `data_schema: u32` | 加载期迁移链 `migrate_vN_to_vN+1` | 可迁移则迁移（产物另存、原文件只读），否则拒绝 | 12 §7.3；Mindustry revision JSON（字段级迁移） |
| Mod 存档数据 | `save_schema: u32`（每 Mod，写入 `ModData.schema_version`） | 读档（段 20） | 调该 Mod 的 `migrate` 钩子；缺失字段记 `Assumption`；未知命名空间原样保留 | 34/31/35 的 `custom_data`/旁路无版本反例（专题 13 C13） |
| 游戏版本 | `game_version: RangeExpr` | 加载 | 警告（`--allow-mismatch` 可放行）；多人严格模式拒绝 | Widelands `AddOnInfo` 的 `min/max_wl_version`/`sync_safe` |

- **`WB_API_VERSION` 兼容规则**（`wb_api` 版本规则，R0 §3.2）：公共字段只做加法；删除/改义必须升 major 并在本章“Mod 兼容表”登记（表放 fusion-notes §G）；`wb_api` 新增类型/字段走 R0 变更流程。
- **`ModPin`（段 17 条目）**：`ModPin { id: ModId, version: SemVer, content_hash: [u8;32], enabled: bool, trust: Trust, mode: ModMode }`，`ModMode::{Strict, DisplayOnly}`（`display_only` 的落段位置见 O-23-10）；**未知/禁用 Mod 的 pin 保留**（〔R0:C-03/SAVE-17〕）。
- **握手流程**：`Hello{proto, build_hash, platform, content_hash, rule_hash, mods: Vec<ModPin>, ...}` → 排序者比对 `proto`（协议层）、`build_hash`+`platform` 或 `DetL2` 夹具资格（〔R0:C-03/NET-01〕①）、`rule_hash`（规则层）、`content_hash`（内容最终态）、`mods` 集合；`Welcome` 回报 `sync_hash_every`/`keyframe_every`/`max_snapshot_bytes`/`reconnect_timeout_s`/`command_delay`；`net.mod_policy=strict` 时任一不一致 → `Reject{ContentMismatch{missing, extra, hash_diff}}` 并列出差异 Mod；`display_only` 仅允许“纯展示 Mod 差异且未改影响模拟字段”的情形（判定依据：`data_hash` 键集合投影，见 O-23-10），并记录差异到段 1 meta / 段 17。对应 **D11** 测试名 `content_mismatch_rejected`（12 §10.4）。

### 6.2 存档段归属与 `world_hash`

段号/入哈希以〔R0:C-03/SAVE-00..22、SAVE-FOOTER〕与 12 §6.2 为准；下表只列与 23 章有关的部分：

| 段（R0 行） | 名称 | 本章相关内容 / owner | 入 `world_hash` | 入 `file_hash` | 说明 |
|---:|---|---|---|---|---|
| 3（SAVE-03） | `rule_hash` | 规则/构建哈希；若重访脚本层则含脚本字节码哈希 | 否 | 是 | 加载前比对 |
| 4（SAVE-04） | `data_hash`/`content_hash` | 最终 overlay 的 `data_hash`（含 `load_order`、`system_ids`、`When` 结果、`data_schema`、`freq.ron` overlay） | 否 | 是 | 握手与读档门禁；owner 12/20/23 |
| 5（SAVE-05） | `clock_rng_root` | `tick/epoch/seq/world_seed`；联机 `epoch: u64` 持久化 | 否（`tick` 进 `StateHash` 头） | 是 | 无 salt 计数器（C-09） |
| 6（SAVE-06） | `id_highwater` | 13 域含 `narrative`、`mod_cmd_seq`（〔R0:C-03/ID-02〕已列） | 否 | 是 | Mod 命令本地序号/高水位 |
| 17（SAVE-17） | `mods` | 已启用 Mod pin（含未知/禁用 pin）、加载拓扑序、依赖图、`SystemId` 分配表（`0x8000–0xFFFF`） | 否（由段 4 门禁） | 是 | owner 23；读档按同一分配表恢复 |
| 19（SAVE-19） | `patches` | 已应用内容 patch 的来源/顺序/操作摘要/校验（`source_mod, patch_id, target_id, op_kind, content_hash`） | 否（最终数据由段 4 覆盖） | 是 | 未知 patch 保留；不替代段 4 |
| 20（SAVE-20） | `mod_data` | `BTreeMap<ModId, ModData { schema_version: u32, state: BTreeMap<String, Vec<u8>> }>` | **仅登记为“影响模拟”的键经 `wb_sim` 注册槽进哈希**；展示类与诊断类不进 | 是 | 未知命名空间原样保留；写只经 H14（§6.2.1）；快照必含（〔R0:C-03/NET-01〕④） |
| 21（SAVE-21） | `narrative_log` | 非本章 owner（24 章） | 否 | 是 | 引用 |
| 22（SAVE-22） | `external_inputs` | `kind: Llm/Manual/Patch`（24/14 owner）；`Patch` 类可用于回放中 SafeFields 热重载 | 否 | 是 | 引用 |

```rust
pub struct ModData { pub schema_version: u32, pub state: BTreeMap<String, Vec<u8>> }
pub type ModDataMap = BTreeMap<ModId, ModData>;
pub enum ModDataError { Oversize { mod_id: ModId, bytes: u64 }, SchemaUnsupported { mod_id: ModId, got: u32 },
                        MigrateFailed { mod_id: ModId, err: String }, Decode { mod_id: ModId } }
```

**6.2.1 `mod_data` 写入与哈希注册槽（约定）**[依据: 〔R0:C-03/SAVE-20〕；专题 13 C13/F3；12 §8]：

1. **键 = `(mod_id, key)`**；所有值自描述（`schema_version` + 字节）；只在 **H14 `save.before` / `load.after`** 钩子或等价的引擎内建 `ModDataProvider` 中写入；**禁止**把 Mod 状态散落到宿主实体字段的未声明位置或宿主 `custom_data`/旁路竖线串（33 旧版 `custom_data` 致天命消失/串档、35 旁路无版本、31 `SerializedCustomData` 版本不随升级迁移——专题 13 C13/F3）。
2. **影响模拟的 Mod 状态必须登记槽**：Mod 清单声明 `capabilities: ["mod_state:<key>"]` 并注册 `HashedModSlot { mod_id, slot_key, write(&self, out: &mut Vec<u8>), read(&mut self, bytes: &[u8]) -> Result<(), ModDataError> }`；`wb_sim` 在 `world_hash` 中按 `(mod_id, slot_key)` 升序写入这些槽的规范化字节（〔R0:C-03/SAVE-20；C-02/HASH-01 ⑤〕；12 §8）。**展示类键（`display.*`）不进 `world_hash`，但进 `file_hash`**（整档防篡改）。
3. **未知命名空间原样保留**：读档时未安装/未启用的 Mod 的 `ModData` 不丢弃、不解码，重新保存时逐字节保留（`BTreeMap` 顺序稳定）；已知 Mod 的 `schema_version` 由该 Mod 的 `migrate` 处理，失败只影响该 Mod（`ModDataError::MigrateFailed` 记 `Assumption`/诊断，不损坏整档；单 Mod 损坏隔离）。
4. **上限与安全**：单 Mod 数据体积上限 `mods.max_data_bytes`（默认 `67,108,864`＝64 MiB，`[本稿推断，待验证]`；R-MM §3.7）；单键长度上限（如 1 MiB `[本稿推断，待验证]`）；解码上界与 `declared_len` 校验（12 §7.1 步 5）；恶意声明长度不预分配。
5. **读档次序（与有 Mod 的存档）**：段 17 pins → 比对本机安装集合/版本/拓扑/`SystemId` 表（未知/禁用 pin 保留）→ 构造 overlay（`mod.ron` 清单 + 已启用 Mod 的五阶段）→ 计算 `data_hash` 与段 4 比对（12 §7.5 三档处置）→ 解码段 20 `mod_data`（调各 Mod `migrate`）→ 调该 Mod 的 `load.after`（H14）→ 其余九步（12 §7.1）→ 核账 → `mem::swap`。
6. **诊断类 `Fact` 与哈希**：`Fact::ModFault`、`Fact::ModBudgetExceeded`、`Fact::ModChannelRejected`、`Fact::DataHotReloaded` 作为诊断事实写入段 14 `facts`（append-only），但**标注 `#[mp_checksum_excluded]`：不进 `world_hash`，进 `file_hash`**；理由：错误日志不应改变回放哈希（MOD-T09），且不承载模拟状态（D-23-15；**已裁决·M-08-4**，并与 M-08-2「叙事/诊断类 Fact 不进 `world_hash`」一致；O-23-11 已关闭；12 §8 清单由 12 owner R2 确认）。

### 6.3 资源覆盖 VFS 与本地化

- **两级分发**：**数据定义**（物种/建筑/物品/规则/科技/神力…）只走 `content/` + `patches/` + `interactions/`，**不支持“同名文件整份覆盖”**（显式 `PatchOp` 合并才可追踪来源；专题 13 C8/避坑 4）；**表现资源**（贴图/音频/字体/`lang/*.ftl`/`ui/*.ron` 的部分模板）走 VFS 覆盖：解析顺序 `base` → 依赖（拓扑序）→ 已启用 Mod（`load_order`），后者覆盖前者（同名路径）；每次 `load(path)` 返回 `(bytes, origin_mod)` 并记入 `origin_of`；越界路径/`..`/绝对路径拒绝（规范化前缀判定，32 `SavePathResolver`/`SaveFileReader` 教训）。
- **本地化**：`lang/<locale>.ftl` 扁平键；键由内容 ID 派生（`species.<id>.name`、`ui.<panel>.<key>`）；**严格模式缺键加载期报错**（H15/w06 精华 5），`--mods.lax` 回退 `mods.lang_fallback`（默认 `zh-CN`）并告警；缺键清单进 Finalize 报告。
- **资产按哈希分发（P3，可选，不做）**：参考 Mindustry `sendAssetRequirements` 哈希列表 → 客户端 `assetCache.has(hash)` → `requestAssets(missing)` → 增量流（`NetServer.java:962-996`、`NetClient.java:156-214`、`NetworkIO.java:120-133`）与 NML 下载默认禁用；本地缓存以 `blake3` 命名、去重、**必须有容量上限与淘汰**（Mindustry 未做淘汰）；只允许内容哈希命中白名单或用户显式信任。

### 6.4 沙箱、信任与治理（与 3.1/5.5 一致）

- **信任分级**：`Verified`（官方/签名/白名单）与 `Unverified`（NML 创意工坊的 verified/unverified 分级思想，w06 精华 11）；未验证 Mod 首次启用须显式确认；联机 `net.mod_policy` 可配 `strict`（默认，要求 `content_hash` 一致）/`display_only`（仅展示差异）/`official_only`（仅官方/已签名，P3）。
- **不“下载即执行”**：新下载默认禁用；启用走 §3.3 的事务式计划；失败回滚；运行期不卸载代码 Mod。
- **AI 内容披露（P3 治理）**：Mod 文本/美术若含生成式 AI，按 25 章与 M-06 的合规登记（清单字段 `ai_disclosure`）披露；本章只留字段位，不展开。
- **失败隔离**：单个 Mod 校验失败（严格模式）→ 启动失败并列出 `(mod_id, file, path)`；`--mods.lax` 只降级该 Mod 的警告、禁止进联机严格房；`mod_data` 单 Mod 损坏只丢该 Mod；运行时 `ModFault` 限频、不拖垮 tick。

---

## 7. 架构图、线程归属、伪代码与配置

### 7.1 架构图（锁步默认；`wb_mod` 加载期在启动阶段）

```text
┌──────────────────────── 客户端 A（wb_app 或 wb_headless）────────────────────────┐
│ UI/输入 ──▶ IntentEnvelope ──▶ wb_net.Client                                     │
│ 本地预览（仅笔刷/光标，不改 World）                                                 │
│ View ◀── 三缓冲 Snapshot/FrameDelta ◀── Publisher（ArcSwap）                     │
│ wb_sim::World（锁步下：与主机同构重算，commit_tick 对齐）                           │
│ wb_mod（启动期）：mod.ron → 启用计划 → overlay 五阶段 → DataPack(Arc) → data_hash  │
│ HookDispatch（wb_api::HookHost 注入；wb_sim 调用；只读 WorldView + CommandOutbox） │
└───────────────┬──────────────────────────────────────────────────────────────────┘
                │ Control lane: Hello/Intent/CommandBatch/HashReport/RejectIntent/SnapshotBegin…
                │ Snapshot lane: ≤48 KiB chunks, ≤2/tick
┌───────────────▼──────────── 主机/专用服（wb_app 房主 或 wb_headless serve）──────────────┐
│ wb_net.Server                                                                     │
│   ├─ Room/Session（role/permission/rate-limit/内容握手/限速/大小上限）                │
│   ├─ CommandSequencer: Intent → 校验 → seq/commit_tick → 命令日志 → 广播 CommandBatch   │
│   └─ SnapshotService: SnapshotSource::encode_snapshot(world@tick) → 分块（≤2/tick）    │
│ wb_sim 线程（唯一写者）：Phase 1 应用 commit_tick 命令（seq 连续校验）→ Phase 2..8 同单机 │
│ wb_save：存档/快照/读档九步/迁移（只经 wb_api trait；wb_sim 不依赖 wb_net）            │
└──────────────────────────────────────────────────────────────────────────────────┘

备选（仅切换后启用，不在 P2 实现）：
  权威端 World ──FrameDelta/Change/字段 patch/EntitySnapshot──▶ 各客户端（表现插值，不跑 wb_sim 写入）
                 ◀──────────── ClientIntent（权威端校验）──────────┘
```

### 7.2 线程与 I/O 归属（C-06；与 02 §4.2 一致，不新增线程）

| 归属 | 允许 | 禁止 |
|---|---|---|
| 主线程/UI | 采集输入 → `IntentEnvelope`；本地笔刷/光标预览（仅表现）；发起热重载 `SafeFields`（`ArcSwap` 换包请求）；启动期 Mod 加载（在模拟线程启动前） | 直接写模拟状态；把镜头/UI 状态送入模拟；在 UI 线程跑模拟步 |
| **模拟线程（唯一写者）** | `step_world` 八阶段；`HookDispatch::emit` 同步调用；`Phase::Command` 多来源收割（本地命令、`CommandBatch`、`NetCmd`、`Mod`/`Narrative` 出箱）；帧边界经 `SnapshotSource::encode_snapshot(tick)` 产 `Vec<u8>`；阶段 2/3/4 的 rayon 只读→分区私有缓冲→固定顺序合并 | 阻塞 I/O（网络/磁盘/LLM）；读墙钟决定模拟；另开线程写世界；脚本每 tick 热路径（未重访前不存在 guest 脚本） |
| `wb_net` 线程 | 只收发字节、传输层可靠性；`NetMsg` 编解码；把 `IntentEnvelope`/`CommandBatch`/`NetCmd` 翻译后送模拟线程命令队列；读 `SnapshotService` 产出的 `Vec<u8>` 分块发送 | **持有 `World`**；直接改模拟状态；做裁决/排序之外的世界操作（排序者是 `wb_net` 的纯逻辑，可跑在房主进程的任意线程，但只处理不可变命令/元数据） |
| 渲染/Bevy 工作线程 | 只产 CPU 顶点/只读视图 | 写世界；建 GPU 资源（02 §4.2） |
| LLM/叙事线程（24） | HTTP/解析/录制；经 channel 送提案 | 持世界锁；在模拟线程阻塞 |
| Mod 加载（启动期） | 解析/校验/哈希/换 `ArcSwap<DataPack>`；`DataRevision += 1` 在下一 tick 边界对模拟生效 | 加载期持世界；运行期卸载/替换代码 |

- **模拟线程的阻塞 I/O 为零**：`wb_save` 存档编码与 `encode_snapshot` 都在模拟线程帧边界内生成为字节（`Vec<u8>`），再由 I/O/网络线程分块/写盘；若实测 `encode_snapshot` 超过 5 ms `[待验证]`，再考虑双缓冲/独立线程，但必须保证快照对应某一确定 tick（R-MM §5.2.2）。
- **C-06 口径**（裁决）：任何“后台切片/分帧”都只能是**同一模拟线程内的跨 tick 固定工作量状态机**（13 §6.5），不允许另开线程写世界；`wb_net` 不依赖 `wb_sim` 内部，`wb_sim` 不依赖 `wb_net`（〔R0:C-03/CRATE-11/15〕）。

### 7.3 关键伪代码（完整版与协议时序见 fusion-notes §E）

```text
// —— 主机/排序者 tick 循环（锁步）——
fn host_tick(host, net, world):
    # Phase 1 Command：收割意图 → 校验/定序 → 赋值 tick 立即广播（EV-P68–P70 差异 1：不得等到 commit_tick 当刻才发）
    for env in net.drain_intents():
        if env.epoch != host.epoch: send(RejectIntent(env.client_seq, StaleEpoch)); continue
        if !dedupe.accept(env.client, env.client_seq): continue
        if !permits(env): send(RejectIntent(env.client_seq, Denied)); continue
        ct = max(host.tick + D, host.min_commit_tick)            // D ≥ k×RTO+L+J 且 ≥ 单向延迟+抖动
        cmds = [Command{ seq: next_seq(), commit_tick: ct, issuer: Player(env.client), kind: Player(env.op) }]
        log.append(cmds)                                         // NWRP/证据
        net.broadcast(CommandBatch{ head: header(), commit_tick: ct, cmds })  // 赋值 tick 广播（对端缓冲至 commit_tick）
        host.pending.push((cmds, ct))                            // 本地到 commit_tick 的 Phase 1 才应用
    host.pending.sort_by_key(|(c,_)| (c.commit_tick, issuer_rank(c.issuer), c.seq, tag(c.kind)))
    due = host.pending.take_while(commit_tick == host.tick)      // 到点批次按 commit_tick 稳定序应用
    for (cmds,_) in due:
        world.phase1_apply(cmds)                                 // 各端仅在 Phase 1：seq == last_seq+1 && commit_tick == tick 才应用
    step_world(world)                                            // Phase 2..8（与单机同一函数）
    if host.tick % sync_hash_every == 0:           // 默认 50（C-04/GATE-03 周期）：轻量 StateHash，≠ world_hash（M-08-2）
        net.broadcast(HashReport{ epoch, tick: host.tick, sync_hash: state_hash(world), keyframe: None })
    if host.tick % keyframe_every == 0:            // 默认 400（1 世界年）或命令驱动：全图 world_hash + PartsHash 关键帧
        net.broadcast(HashReport{ epoch, tick: host.tick, sync_hash: state_hash(world), keyframe: Some(keyframe_hash(world)) })

// —— 客户端/对端：收到批次 ——
fn on_command_batch(b, world, peer):
    if b.head.epoch != peer.epoch: drop(b); return            // Epoch 门控
    if peer.awaiting_snapshot: peer.buffer.push(b); if peer.buffer.over_limit(): peer.request_resync(); return
    if peer.desynced: return
    if b.head.prev_seq + b.cmds.len() as u64 != b.head.seq: peer.enter_desynced(); request_resync(); return
    for cmd in b.cmds:
        if cmd.commit_tick > world.tick: peer.inbox.push(cmd)         // 到 commit_tick 的 Phase 1 才应用
        else if cmd.commit_tick < world.tick: peer.enter_desynced()   // 迟到的命令不静默跳过

// —— 失步检查（每端）——
fn on_hash_report(r, world, peer):
    if r.tick == world.tick && r.world_hash != world_hash(world):
        save_wbd_bundle(world, peer, r); peer.desynced = true; send(ResyncRequest{ last_good_tick: peer.last_good })
    else: peer.last_good = r.tick

// —— 重同步（排序者侧，仅失步端）——
fn serve_resync(peer, world, snap_tick):
    tid = next_transfer_id()
    bytes = SnapshotSource::encode_snapshot(world, snap_tick)      // wb_save 字节；可复用最近存档
    send(peer, SnapshotBegin{ tid, epoch, tick: snap_tick, seq: last_seq, total_bytes: bytes.len(), blake3, chunk_count })
    transfers.insert(tid, Transfer{ bytes, next_chunk: 0, per_tick: 2 })   // 每 tick 发 ≤2 块；期间 CommandBatch 照常广播（对端缓冲）

// —— overlay 五阶段（启动期，wb_mod）——
fn build_datapack(base, enabled: &[ModId]) -> Result<DataPack, ModError>:
    plan = build_enable_plan(enabled, installed)?        // 三色 DFS + 版本范围 + Kahn + system_ids
    reg = register(base, &plan.load_order)?              // 0 Register
    proto = load_defs(reg)?                              // 1 Load（inherit/deferred/环检测）
    proto = apply_patches(proto, &plan.load_order)?      // 2a Patch（拓扑序 → 路径序 → 声明序）
    proto = apply_interactions(proto)?                   // 2b Interactions（最后）
    diagnostics = finalize(&proto)?                      // 3 Finalize（校验+未读字段+来源）
    hash = hash_overlay(&proto, &plan)?                  // 4 Hash/Publish
    Ok(DataPack::new(proto, plan, hash, diagnostics))
```

### 7.4 配置项全表（默认值均为设计默认；标 `[本稿推断，待验证]` 者进开放问题，可由 `config.ron` 覆盖）

**`NetConfig`（`net.*`；`net.enabled=false` 为 P0–P1 恒值）**：

| 键 | 默认 | 范围/枚举 | 含义/来源戳 |
|---|---|---|---|
| `net.enabled` | `false` | bool | P0–P1 恒 false；P2 启用（`[本稿推断，待验证]`） |
| `net.transport` | `loopback` | `loopback｜udp｜quic｜tcp` | 原型先 loopback；正式层 `[待验证]`（O-23-01） |
| `net.bind` / `net.port` | `0.0.0.0:40441` | — | 与 34 默认端口习惯对齐（34 文档有 40441/50001 漂移，取 40441；`[本稿推断，待验证]`） |
| `net.max_peers` | `8` | 2–16 | 合作向（`[本稿推断，待验证]`；R-MM §2.11） |
| `net.command_delay_ticks` (`D`) | `2` | 1–4 | `commit_tick = host_tick + D`；**可配 1–4、默认 2**（〔R0:C-03/NET-01〕；D-04r）【代码事实】 |
| `net.sync_hash_every_ticks` | `50` | 10–600（默认 50 见 `C-04/GATE-03`） | **StateHash 周期**（`HashReport.sync_hash`；5 s@1×；与 `HASH` 周期一致〔R0:C-02/SYS-0086〕；〔R0:C-03/NET-01〕③） |
| `net.keyframe_hash_every_ticks` | `400` | 100–4000 | **全图 `world_hash` 关键帧周期**（1 世界年；或命令驱动：入房/存档/回放检查点/失步取证；M-08-2；**禁止每 50 tick 全图**；`[本稿推断，待验证]` 仅范围为设计默认） |
| `net.hash_each_batch` | `false` | bool | 每批 `CommandBatch` 后对轻量 `StateHash` 的可选校验（调试/高安全；不做全图 `world_hash`；`[待验证]`） |
| `net.max_lag_ticks` | `10` | 2–60 | 超过则暂停等齐/请求降速（R-MM §2.11 `[本稿推断，待验证]`） |
| `net.elastic` | `true` | bool | Widelands 式弹性时间（`NetworkTime` 对照；`[本稿推断，待验证]`） |
| `net.snapshot_chunk_bytes` | `49152`（48 KiB） | 固定口径（〔R0:C-03/NET-01〕） | 分块大小；每 tick ≤2 块＝960 KiB/s@10 Hz（〔R0:C-03/NET-01〕；34 `NetProtocol.cs:25-35` 同值）【代码事实】 |
| `net.snapshot_chunks_per_tick` | ~~2~~ → **按字节预算/帧**（`net.snapshot_bytes_per_tick`，参考 96 KiB/tick） | 字节预算/帧或独立流控 | **R-9② 修正**：固定 2 块/tick（960 KiB/s@10 Hz）与 8 MiB 上限/13.13 MiB 实测（EV-P48）不相容（8.3–13.7 s vs MP-T04 <10 s）；复用 `wb_save` 字节省编码（RLE+zstd/lz4）；重连一阶段 20–30 s、优化 <10 s（实测前不写达标） |
| `net.snapshot_buffer_max` | `50000` | 1000–200000 | 等待快照期间实时命令缓冲上限；**`[参考 34/待实测]`（非冻结；按 10 Hz/2–8 人/命令率重算）** |
| `net.max_snapshot_bytes` | 按档：`2097152`/`8388608`/`33554432`/`67108864`（2/8/32/64 MiB） | 512² / 1024² / 2048² / 压力档 | 接收端 `total_bytes` 上限；与 `C-04/MEM-06` 对齐；**不再使用 512 MiB 总上限**（〔R0:C-03/NET-01〕） |
| `net.reconnect_timeout_s` | 按档：`30`/`30`/`90`/`180` s | 512² / 1024² / 2048² / 压力档 | 快照/重连超时（〔R0:C-03/NET-01〕）；超时丢弃传输并发 `ResyncRequest` |
| `net.max_cmds_per_sec` | `20` | 1–200 | 每玩家命令限速（`[本稿推断，待验证]`） |
| `net.max_cmd_bytes` | `4096` | 64–65536 | 单命令 payload 上限（`[本稿推断，待验证]`） |
| `net.max_net_msg_bytes` | `262144`（256 KiB） | — | 单帧消息上限（大块只走 `SnapshotChunk`；`[本稿推断，待验证]`） |
| `net.pause_on_desync` | `false` | bool | 仅调试/赛事全房暂停取证 |
| `net.allow_host_migration` | `false` | bool | P2 协议预留、默认关闭 |
| `net.mod_policy` | `strict` | `strict｜display_only` | strict 要求 `content_hash` 一致（§6.1） |
| `net.interest_mode` | `none` | `none｜view` | 仅状态同步/观战备选用 |
| `net.wire_format` | `wb_bin_v1`（`WBN1`） | — | 与 `wb_save` 同源手写二进制（§2.6） |

**`ModConfig`（`mods.*`）**：

| 键 | 默认 | 范围/枚举 | 含义/来源戳 |
|---|---|---|---|
| `mods.dir` | `mods/` | path | Mod 根目录 |
| `mods.enabled` | `[]` | ModId 列表 | 显式启用的 Mod；新安装默认不启用 |
| `mods.strict_validation` | `true` | bool | 校验失败即启动失败；`--mods.lax` 降为警告但禁入严格房 |
| `mods.order_override` | `[]` | ModId 列表 | 人工覆盖同层顺序（仍须满足依赖） |
| `mods.hot_reload` | `new_world_only` | `off｜new_world_only｜safe_fields` | 热重载三档（§3.5） |
| `mods.allow_scripts` | `false` | bool | P0–P2 恒 false；仅重访后（§4.3）才可设为 true（`[本稿推断，待验证]`） |
| `mods.hook_fuel` | `2000`（等效 ops） | 100–100000 | 每钩子点每 Mod 的 `Fuel` 上限；确定性计数（`[本稿推断，待验证]`） |
| `mods.view_rows_per_call` | `64` | 1–1024 | `WorldView` 单次分页上限（`[本稿推断，待验证]`） |
| `mods.max_data_bytes` | `67108864`（64 MiB） | — | 单 Mod 数据体积上限（R-MM §3.7；`[本稿推断，待验证]`） |
| `mods.max_files` | `4096` | — | 单 Mod 文件数上限（防 IO 放大；`[本稿推断，待验证]`） |
| `mods.trust_policy` | `ask` | `ask｜official_only｜any` | 未验证 Mod 需确认 |
| `mods.lang_fallback` | `zh-CN` | locale | 缺键回退；严格模式缺键报错 |
| `mods.script_fuel_per_tick` / `mods.script_memory_mib` | `100000` / `16` | — | 仅 deferred 设计草案（§4.4），当前不生效（`[本稿推断，待验证]`） |

**`HookConfig`/预算**：不新增预算行；钩子调度计入所属阶段预算（阶段 1 `BUD-CMD` **常规 0.02 / 峰值 0.05 ms@1024²** `〔R0:C-04/BUD-CMD〕`、阶段 8 `BUD-EVT`、阶段 6 `BUD-MOVE`）；`BUD-SCRIPT` 为保留键、**当前恒为 0**（〔R0:C-04/BUD-SCRIPT〕；若 P3 重访通过：按 M-05 条件预留 ≤0.4 ms，wasmi 确定性默认/wasmtime 仅离线加速/Rhai ≤~20 次/tick；**不进 13/23 主线预算**）；所有钩子/overlay 耗时 `[待实测 GAP-P03]`。

---

## 8. 测试（三组 + 不变量 + 基准 + 回归种子）

### 8.1 总则

- **三组**：正（正常路径）、反（拒绝/失败/攻击/失步）、边界（极限/时序/隔离）。每条用例标 `类` 列。
- **回归种子**：沿用 DR-05 的对照种子 `135/136/3271`（仅复现命名，不作验收阈值）；`net-loopback` 默认 `--seed 3271 --ticks 10000`（与 12 §10.1 命令一致）。`net-loopback` 命令族：`wb_headless net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt`（12 §10.1）。
- **状态诚实**：联机/Mod 为可选扩展，**当前全部 `[未运行]`**（feature-gated：`--features net,mod`；在 16 C6/P2 启用时转为 CI 门禁）；脚本相关用例 `[未运行 · deferred]`。测试 ID 族由 26 章登记索引，14 章定策略。
- 完整表（前提/步骤/断言/证据）见 fusion-notes §E（网络）、§H（Mod/钩子）。

### 8.2 网络用例 `MP-T01…MP-T24`

| ID | 类 | 前提/步骤 | 断言 | CI(P2) |
|---|---|---|---|---|
| MP-T01 | 正 | 进程内 loopback 双实例，同 seed 3271、同一命令脚本 10,000 tick | 两端每 50 tick `StateHash` 相同（`HashReport.sync_hash`）；每 400 tick（或脚本触发的关键帧）`world_hash`+`PartsHash` 相同（`HashReport.keyframe`）；与单机同 seed+命令 `wb_headless replay` 的对应关键帧/终态 `world_hash` 相同（扩展 D1/D11 `net_two_instance_equal`） | 是 |
| MP-T02 | 正 | 注入随机延迟 0–300 ms、乱序到达（Intent） | 命令按 `(commit_tick, issuer_rank, client_seq, kind_tag)` 全序一致；无重复执行 | 否 |
| MP-T03 | 正 | 客户端断线 5 s 后重连 | 经快照 cut-over + 缓冲重放后从 `snap.tick` 起哈希一致；期间无重复/丢失命令 | 是 |
| MP-T04 | 边界 | 中途加入（世界已跑 10,000 tick、含 5,000 物品；1024² 默认档 `max_snapshot_bytes=8 MiB`/超时 30 s） | 快照必含五项齐全；读档九步全过；`save_load_hash_equiv`（恢复后 `world_hash` 与主机一致）；`Ack` 后纳入哈希报告；加入耗时 <10 s @10 MiB LAN `[待验证]` | 否 |
| MP-T05 | 边界 | 快照传输期间持续施放神力/暂停/变速 | 无丢失/乱序；`commit_tick <= snap.tick` 的命令被丢弃不重放；> 的命令按序重放 | 是 |
| MP-T06 | 反 | 人为注入失步（客户端改一个计数/换 RNG） | ≤50 tick 内检出（`StateHash` 不一致 → `HashMismatch{kind: Sync}`）；落 `.wbd`（含 tick/StateHash/首差异部位与 `world_hash`/`PartsHash`）；仅该端重同步；其他端继续；证据包可离线 `replay --compare` 复现 | 是 |
| MP-T07 | 反 | 发送旧 `epoch` 的 `CommandBatch`/`Intent` | 被丢弃/`RejectIntent{StaleEpoch}`；不改变世界 | 是 |
| MP-T08 | 反 | 非排序者发 `Speed/Pause/Step` | 被拒（`RejectIntent{NotSequencer 或 Denied}`），世界不变 | 否 |
| MP-T09 | 反 | 同一客户端重复 `client_seq` | 只执行一次（幂等）；无第二份 `Command` | 否 |
| MP-T10 | 边界 | 100× 倍速 6 人，其中 1 人 CPU 受限 | 慢端 `backlog_ticks` 上升 → 主机降速或暂停（`max_lag_ticks=10`）；无哈希分歧；恢复后追上 | 否 |
| MP-T11 | 反 | 客户端缺/多一个 Mod 或版本不同 | `Reject{ContentMismatch}` 并列出 missing/extra/hash_diff；不进入世界（`content_mismatch_rejected`） | 是 |
| MP-T12 | 边界 | `allow_host_migration=true`，主机退出 | 新主机 `epoch+1`（继承 `applied_epoch+1`）、`seq` 续接；各端一致；无重复/丢失命令 | 否(P3) |
| MP-T13 | 正 | 录制多人对局命令日志后 `wb_headless replay` | 末尾 `world_hash` 与实机一致（NWRP v1） | 是 |
| MP-T14 | 反 | 恶意客户端：`total_bytes=2^40`、超长 payload、超频 Intent | 被上限拒绝/限流（`TooLarge`/`RateLimited`）；不分配、不崩溃；日志限频 | 否 |
| MP-T15 | 反 | 快照传输中断电/断网 | 接收端不 swap 半成品；下次重连重新快照；原世界保留 | 否 |
| MP-T16 | 反 | 含非确定性脚本 Mod 的房间尝试加入 strict 房 | 被拒绝或标记 `state-sync only`（按配置），给可读原因 `[未运行 · deferred]` | 否 |
| MP-T17 | 边界 | 两端 `data_hash`/`rule_hash` 相同但 `content_hash` 不同（仅展示 Mod） | `display_only` 策略下允许且差异被记录（段 1 meta/段 17）；`strict` 下拒绝 | 否 |
| MP-T18 | 正 | `invalidate(Resync/Handover)` | 在途命令清空、`epoch+1`、插值重置、`Fact::CommandsInvalidated` 带正确原因 | 是 |
| MP-T19 | 正 | 同一 `commit_tick` 多客户端命令（构造同 `issuer_rank` 不同 `client_seq`/`kind_tag`） | 不同运行次数排序结果一致（全序） | 否 |
| MP-T20 | 反 | 注入 `seq` 缺口 / `prev_seq` 不接 | 暂停应用并 `ResyncRequest`（进入 `Desynced`），不静默跳过 | 否 |
| MP-T21 | 边界 | 快照期间实时命令超过 `net.snapshot_buffer_max=50_000`（`[参考 34/待实测]`）或等待超过 `net.reconnect_timeout_s`（按档 30/30/90/180 s） | 丢弃旧缓冲并重新 `ResyncRequest`；不无限增长 | 否 |
| MP-T22 | 边界 | `SnapshotChunk` 越界/重复、`chunk_count` 不符、`SnapshotEnd` 的 blake3 不符 | 整次传输被拒绝重试；不进入加载 | 否 |
| MP-T23 | 正 | 不同 `Speed/Pause` 序列下同命令流 | `world_hash` 不变（12 D10 `speed_invariance` 的联机侧） | 否 |
| MP-T24 | 正 | 单机 `is_solo()` 与 `net.enabled=false` | 与 `net-loopback` 单 peer 同命令流哈希/日志一致（同一 `step_world` 路径） | 否 |

**DoD（P2 启用时）**：MP-T01/T03/T05/T06/T07/T11/T13/T18 进 CI；任一失败不得宣称“P2 联机可用”（R-MM §2.12）。

### 8.3 Mod 用例 `MOD-T01…MOD-T32`（摘要；完整步骤见 fusion-notes §H）

| ID | 类 | 场景/步骤 | 断言 |
|---|---|---|---|
| MOD-T01 | 正 | base + 两 Mod（A 依赖 B；B 定义物种，A 用 `inherit` + `Merge` 改字段） | 加载序 B→A；字段符合 `(base+add)×mul`；`data_hash` 稳定可复现 |
| MOD-T02 | 正 | `inherit` 指向尚未加载的 ID（声明顺序颠倒） | 进 `deferred` 后解析成功；不因声明顺序失败 |
| MOD-T03 | 反 | 继承环 / 依赖环 / `incompatible_with` | 报错带环路径/冲突 Mod 列表；已启用集合回滚不变 |
| MOD-T04 | 反 | 补丁路径不存在 / 类型不符 / 删除不存在项 | 严格模式报错，宽松模式警告跳过；删除不存在项仅警告；不崩溃 |
| MOD-T05 | 反 | 未读字段/拼写错误字段 | Finalize 报告 `(mod_id, file, path)`；严格模式失败 |
| MOD-T06 | 边界 | 修改 `data_hash` 的进行中世界热重载 | 默认档拒绝并提示“仅新世界生效”；`safe_fields` 仅白名单生效 + `Fact::DataHotReloaded` |
| MOD-T07 | 正 | 加载含未知命名空间 `mod_data` 的存档 | 未知数据原样保留，再次保存不丢失 |
| MOD-T08 | 正 | 双实例加载同一 Mod 集合 | `content_hash` 相同；缺一个 Mod 的实例被 `Reject{ContentMismatch}` |
| MOD-T09 | 反 | 钩子 panic / 超 `Fuel` | 记 `Fact::ModFault`/`ModBudgetExceeded`（限频）；其余处理器与 tick 正常完成；`world_hash` 不因诊断事实变化（§6.2.1 ⑥） |
| MOD-T10 | 正 | 同优先级两 Mod 处理器 | 按 `mod_load_rank, handler_id` 稳定；多次运行结果一致 |
| MOD-T11 | 反 | 脚本 Mod 尝试读文件/网络/取墙钟 | 编译期无此 import；运行期被拒；加载失败给出可读原因（`[未运行 · deferred]`） |
| MOD-T12 | 反 | 脚本 Mod 输出意图顺序打乱 | 宿主按 `OrderKey` 排序裁决；`world_hash` 与顺序无关（`[未运行 · deferred]`） |
| MOD-T13 | 反 | 两个脚本 Mod 带 WASM 回放同一命令日志 | `rule_hash` 含两模块哈希；回放哈希一致（`[未运行 · deferred]`） |
| MOD-T14 | 反 | `api_version` 不匹配 / 模块哈希变化 | 拒绝加载并报版本；哈希变化要求重新握手/重同步（`[未运行 · deferred]` 部分） |
| MOD-T15 | 反 | 调试桥：路径穿越 `..`、超 256 MiB 存档、符号链接、慢读 | 被路径沙箱/限量读拒绝；主线程不阻塞；返回可重试/参数错误区分（仅 debug 构建） |
| MOD-T16 | 正 | 新安装 Mod 默认状态 | 禁用且首次启用弹安全提示（信任确认） |
| MOD-T17 | 正 | Finalize 未读字段审计报告 | 报告含 `(mod_id, file, path, 期望/实际)`；不静默忽略 |
| MOD-T18 | 正 | 同字节两跑 overlay 五阶段 | 阶段顺序一致（Register→Load→Patch(Mods→Interactions)→Finalize→Hash）；`data_hash` 逐字节相同 |
| MOD-T19 | 边界 | 两个 Mod 改同一字段 | 顺序 = `load_order`（拓扑层→字典序）→ 路径序 → 声明序；后写者胜；`origin_of` 返回最后写者与来源 |
| MOD-T20 | 正 | `Relative(add, mul)` | 结果恒为 `(base + add) × mul`；与 `base` 类型/单位一致 |
| MOD-T21 | 正 | `interactions/*.ron` 与 `patches/*.ron` 同目标 | Interactions 恒在全部 Mod Patch 之后应用（后者胜，不依赖 Mod 序） |
| MOD-T22 | 正 | `When(HasMod("x"))` 增删 Mod x | 加载期求值；结果进 `data_hash`（增删 x → `data_hash` 变） |
| MOD-T23 | 边界 | `safe_fields` 热重载 + 多人广播新 `content_hash` | `DataRevision += 1`；派生缓存失效；未同步端被要求刷新或踢出（无“半新半旧”） |
| MOD-T24 | 正 | 禁用/未知 Mod 的 pin 与命名空间 | 段 17 pin 保留（`enabled=false`）；段 20 未知命名空间原样保留 |
| MOD-T25 | 正 | 两个启用集合的 `SystemId` 分配 | 按 `(topo_layer, mod_id)` 从 `0x8000` 连续分配；入段 17 与 `content_hash` 元数据；读档恢复一致，否则 `data_hash` 不一致 |
| MOD-T26 | 正 | `mod_data` 登记槽 vs 展示键 | 登记为“影响模拟”的键改变 `world_hash`；`display.*` 键不改变；未知键保留 |
| MOD-T27 | 反 | 某 Mod 的 `mod_data` 损坏/迁移失败 | 仅该 Mod 丢数据并记诊断；其他 Mod 与整档可加载；原档不覆盖 |
| MOD-T28 | 反 | 依赖版本范围不满足 / 依赖环 / 不兼容 | `EnableError` 定位；启用集合回滚到 `desired_snapshot`；半成品不注册 |
| MOD-T29 | 反 | 重复 ID / 占用 `base:` / 非法命名空间 | Register 阶段失败；报 `(mod_id, file, id)`；无半注册 |
| MOD-T30 | 反 | 本地化缺键 | 严格模式加载期报错（H15 键派生）；`--mods.lax` 回退 `zh-CN` 并告警 |
| MOD-T31 | 正 | 资产 VFS 覆盖（base < 依赖 < Mod）与 `origin_of` | 解析顺序正确；来源可查；`..`/绝对路径被拒 |
| MOD-T32 | 边界 | 超过 `mods.max_data_bytes`/`mods.max_files` | 该 Mod 被拒/隔离；其他 Mod 不受影响；不预分配恶意长度 |

### 8.4 钩子用例 `HK-T01…HK-T12`

| ID | 类 | 场景/步骤 | 断言 |
|---|---|---|---|
| HK-T01 | 正 | 多处理器（不同 priority/mod_load_rank）在同一钩子点 | 按 `(phase_rank, priority, mod_load_rank, handler_id)` 全序调用；多次运行一致 |
| HK-T02 | 反 | 处理器 panic / 返回 `Error` | `catch_unwind` 捕获；`Fact::ModFault` 每 Mod 每 tick ≤1 条；后续处理器与 tick 完成 |
| HK-T03 | 反 | 处理器死循环/超 `Fuel` | `Fuel` 确定性耗尽后截断；`Fact::ModBudgetExceeded`；tick 正常完成 |
| HK-T04 | 反 | 静态检查：`wb_api` 只暴露只读视图与 `CommandOutbox` | `wb_sim` 不依赖 `wb_mod`/`wb_net`/`wb_script`（`cargo tree` C-03/CRATE-15）；无 `&mut World` 出现在钩子签名 |
| HK-T05 | 反 | 阶段 3/4（并行）派发可写出箱的钩子 | 不派发（或出箱被丢弃）；只读事实观察（H13）仍可读；`world_hash` 不变 |
| HK-T06 | 正 | H14 `save.before`/`load.after` 写读 `mod_data` | 往返一致；未知命名空间保留；只在 H14 写入 |
| HK-T07 | 正 | H19 `capabilities.query` | 返回清单与 `ModManifest.capabilities`/注册表一致；供 UI/工具发现 |
| HK-T08 | 正 | H12/H13 事实顺序 | 按 `EventId` 升序；H12 只从 `Fact` 派生（不轮询高水位） |
| HK-T09 | 反 | `freeze()` 之后注册处理器 | 被拒（错误/日志），不改变已冻结表 |
| HK-T10 | 正 | 热重载重建 `HookDispatch` 并以 `ArcSwap` 替换 | 无运行时锁；下一 tick 用新表；旧表 `Arc` 安全释放 |
| HK-T11 | 反 | H17 `ModChannel` 超长/非权威/未授权通道 | `ModChannelRejected`（限频）；仅权威端执行；payload 上限与 schema 校验 |
| HK-T12 | 正 | H06 `cmd.received` 拒绝/改写白名单；H07 回执；H08 地形前后值 | 拒绝不产生 `Command`；改写字符合白名单；H08 `pre` 记旧值、`changed` 记新值且编辑事务回滚一致 |

### 8.5 不变量与静态门禁（本章补充；通用门禁见 12 §1/§13 与〔R0:C-04/GATE〕）

| 编号 | 不变量/门禁 | 验证方式 |
|---|---|---|
| I-NET-1…7 | §2.4 的 cut-over 七条不变量（快照=存档字节、同流/epoch、长度上限、失败不 swap、blake3、Ack 后纳入哈希、重放不重不漏） | `MP-T03/04/05/15/21/22` |
| I-NET-8 | 命令顺序只由 `(commit_tick, issuer_rank, client_seq, kind_tag)` 决定；到达时间/墙钟/随机不进排序 | `MP-T02/19`；代码审查 |
| I-NET-9 | 网络线程不持有 `World`；`wb_sim` 不依赖 `wb_net`（`cargo tree`） | 静态门禁 `C-03/CRATE-15` |
| I-MOD-1 | overlay 输出只取决于 `(base bytes, enabled 集合, load_order, 声明顺序)`；两跑 `data_hash` 相同 | `MOD-T18` |
| I-MOD-2 | `origin_of` 对每个被修改字段可回答最后写者；`base:` 只读 | `MOD-T19/29` |
| I-MOD-3 | 未知 `mod_data` 命名空间与未知/禁用 `ModPin` 往返不丢 | `MOD-T07/24` |
| I-MOD-4 | 只有登记为“影响模拟”的 `mod_data` 槽进 `world_hash`；展示键不进 | `MOD-T26`；12 §8 `#[hashed]` |
| I-MOD-5 | 被拒绝/失败的操作不改变启用集合与现有 `DataPack`（回滚） | `MOD-T03/28/32` |
| I-HOOK-1 | 钩子顺序全序且与运行次数无关；`Fuel` 用确定性计数 | `HK-T01/03` |
| I-HOOK-2 | 钩子处理器只能经 `&WorldView` + `CommandOutbox` 接触世界 | `HK-T04`；编译期 + 审查 |
| I-HOOK-3 | 脚本扩展位未启用：`wb_script` 不在任何 crate 依赖、`SCRIPT` 不调用 | `cargo tree`；`rg "wb_script"` 仅文档/保留名；`C-04/GATE-13` 待激活 |
| I-SCRIPT-DEFERRED | 脚本相关用例保持 `[未运行 · deferred]`；不得宣称脚本 Mod 已支持 | 文档/评审 |

### 8.6 基准与预算（只引 13 与 R0，不复制数字）

- 单步/阶段/内存/渲染预算：**唯一来源 13 §1.3 与〔R0:C-04〕**（1024² 默认档 P95≤4.00 ms / P99≤8 ms `〔R0:C-04/TIER-02〕`；命令阶段 `BUD-CMD` **常规 0.02 / 峰值 0.05 ms**@1024² `〔R0:C-04/BUD-CMD〕`；脚本保留键 `BUD-SCRIPT` **当前恒为 0**，P3 重访通过时按 M-05 条件预留 ≤0.4 ms `〔R0:C-04/BUD-SCRIPT〕`）。本章不新增预算行；钩子调度计入所属阶段预算，overlay 加载属启动期（非 tick），耗时 `[待实测]`。
- 原型参考（非验收阈值，DR-06）：
  - `prototype/script-bench`（§4.5；`evidence-ledger` v1.2 **EV-P25…EV-P28**）：单次 Rhai 16.2 µs / wasmi 0.42 µs / wasmtime 0.13 µs；N=4000/tick 73.50 / 1.474 / 0.573 ms；每实例 69.6–79.2 KiB —— 均 `【代码事实】` + `[原型未迁移]`（fixture/配置/主机见 §4.5）。
  - `prototype/content-schema`（仅作内容加载规模参照；`evidence-ledger` v1.2 **EV-P29…EV-P32**）：500 生物/5,000 规则管线 156.5 ms、1,000/20,000 管线 372.6 ms（其中 IO 109.3/220.1 ms、解析 27.0/94.2 ms、校验 9.5/36.2 ms；常驻堆 8.02/27.31 MiB）——`【代码事实】` + `[原型未迁移]`（fixture：`prototype/content-schema`，i7-12700H/20T·Win11，release lto=thin；**不是** `wb_mod` overlay 的实测：overlay 含继承/补丁/interactions/来源追踪，且 `wb_data` 将合并文件减少 IO；M/R 前的 Mod 加载耗时 `[待实测]`）。
- CI 门禁：`C-04/GATE-13`（脚本隔离，待激活）、`C-04/GATE-15`（确定性回放：`replay`/`content_mismatch_rejected`/`net_two_instance_equal`，待激活）、`C-03/CRATE-15`（`cargo tree`，M0 起）与 02 §9.3 的既有顺序；`wb_data validate --mods`/`wb_headless --validate-mods` 加入内容校验门（P1 起）。

---

## 9. 风险与不做什么

### 9.1 风险登记（跨主题；含 R-MM §5.6 与本稿新增）

| 风险 | 概率 | 影响 | 触发信号 | 缓解 | 重访/升级条件 |
|---|---|---|---|---|---|
| 确定性被 Mod/脚本破坏（HashMap 迭代、浮点、墙钟、全局 RNG 调用次数） | 高 | 联机失步 | MP-T06 频发；`.wbd` 指向某 Mod/规则 | 数据 Mod 无代码；`#![deny(clippy::disallowed_methods)]`；`OrderKey`；MP-T01/T06 进 CI；脚本 deferred | 任一 Mod 引入不确定源 |
| 快照/重连在大世界过慢（1024²/2048²） | 中 | 中途加入体验差 | MP-T04 超 10 s `[待验证]` | 地形 18A 压缩、快照 lane 限流、按 32×32 块分片（`wb_save` 已分块）、未来断点续传 | 世界 ≥1024² 且名册 ≥2 万或重连频繁 |
| 联机/Mod 范围膨胀拖慢主线 | 中 | 进度 | P2 启动过早；MUST 被改写 | 01 X8 定位 SHOULD；16 C6 后置；不新增主线预算 | 用户/主进程书面要求升主线 |
| 补丁顺序难追踪/组合爆炸 | 中 | Mod 排错困难 | 作者问“字段哪来的” | 全序 + `FieldOrigin` + `origin_of` + 未读字段审计 + `When` 显式 | 组合冲突成为生态主要问题 → 引入类型化 mixin/优先级（重访 last-wins） |
| 热重载派生缓存未失效 | 中 | “半新半旧”世界 | 图标/文本/AI 仍读旧数据 | `DataRevision` 集中失效 + 缓存所有者登记 + `Fact::DataHotReloaded` | SafeFields 出现未知缓存读取 |
| 反射/补丁式 Mod 需求回潮（要访问内部字段） | 中 | 宿主脆弱 | 社区要求访问内部 | 扩展 `wb_api`（新钩子点/新命令）而不是开放私有；H 表版本化 | 出现高频需求清单 → 走 `wb_api` 变更，而非反射 |
| `mod_data` 膨胀/损坏 | 中 | 存档体积/读档失败 | 读档慢、段 20 超限 | 版本化 + 上限 + 解码上界 + 未知保留 + 单 Mod 隔离 + 分页 | 段 20 超存档 8 MiB 上限份额 |
| 脚本重访后跨平台逐位一致不成立 | 低（若 deferred 保持） | 联机失步 | wasmtime JIT/浮点差异 | 若重访：wasmi 默认 + `floats(false)` + 定点 API + 记录运行时元数据 + 跨平台夹具 `[待验证]` | 重访条件 §4.3 全部满足 |
| 非确定 Mod 房间（`state-sync only`）无实现 | 低 | 部分 Mod 不能联机 | 需求出现 | P2 明确拒绝并给原因；备选状态同步路线接口预留 | 非确定 Mod 成为主流且用户要求 |
| 主机迁移/作弊面 | 中 | 公开房体验 | 公网房间 | 合作向定位；公开服须专用服 + 意图校验 + 限流；迁移默认关 | 开放公开联机服务前 |

### 9.2 不做什么（本章禁止清单；评审逐条核对）

**联机半章（R-MM §2.13 + 本稿）**：

1. 不在 P0–P2 做客户端预测写入/回滚（SS14 级）；不做去中心化 P2P。
2. 不让 Follower/客户端跑任何能写权威状态的模拟入口——**不写“只关 AI 不封写入口”式方案**（34 的血泪：必须逐写入口/或干脆同态重算；R-MM §2.13）。
3. 不做周期性全量快照；不把 JSON 当线协议；不用 `string.GetHashCode()` 当指纹。
4. 不让网络线程直接持有 `World`（只通过命令通道与 `SnapshotSource`）。
5. 不在单机分支之外再写一套“联机专用模拟”（同一 `step_world`）。
6. 不在未做快照校验/`epoch` 门控前宣称“支持中途加入”。
7. 不把状态同步当默认；不做无反作弊说明的公网服务承诺。
8. 不实现大厅/账号/中继/工坊（P3 可选；仅治理原则）；不做主机迁移默认开启。

**Mod/脚本半章（R-MM §3.7 + 本稿）**：

1. 不做运行时字节码补丁/反射读私有成员/公共化程序集/Harmony 式拦截（31/34/33 教训）。
2. 不提供无版本全局注册表（所有注册表与清单带 `api_version`/`data_schema`/`save_schema`/`game_version`）。
3. 不允许脚本/钩子直写 `World`；不在热路径调用解释器（不写“只关 AI 不封写入口”）。
4. 不把 Mod 配置/状态塞进宿主 `custom_data` 或旁路竖线串/实体未声明字段；不把运行时 `$type` 当存档契约。
5. 不允许 Mod 自定义“新事件/新阶段”打乱八阶段顺序（新订阅点必须进 H01–H19 总表并版本化）。
6. 不做“下载即执行”；不做运行期卸载/替换代码 Mod。
7. 不把 Lua 写成首选 VM；蓝图阶段不建 `wb_script`、不公开 ABI、不引入 WASM 运行时；不把 WorldBox 反射 API 当长期契约。
8. 不引入“同名文件整份覆盖”作为数据定义主扩展（只对表现资产用 VFS；数据走显式 Patch）。
9. 不把 `[原型未迁移]` 的 script-bench 数字写成验收阈值或“已支持脚本”。
10. 不把联机/Mod 写成 MUST 或 P0；不因 23 章新增未登记 `SystemId`/存档段/预算行。

**不做 + 理由（GAP-24 剩余项与 P3 项）**：联机大厅/中继/账号、Steam 创意工坊/目录拉取/串行下载队列、签名与公钥体系、资产按哈希在线分发、AI 内容披露流程落地、专用服持久化与运维——均为 P3 可选/产品化后置，理由：不属于核心玩法闭环、依赖平台/审核/运维、主线 16 已把 C6 设为可选后置；重访触发：出现公开联机/分发需求且核心闭环与性能门禁稳定。

---

## 10. 调研依据

> 配套长表见同目录 `23-多人联机与Mod架构.fusion-notes.md`：§A 同步状态清单；§B 命令模型字段表；§C H01–H19 钩子完整表与载荷；§D 补丁操作 8 类 RON 样例；§E `net-loopback`/desync 用例与协议时序；§F overlay 场景（5 个）；§G 配置项全表与 Mod 兼容表；§H Mod/钩子测试完整表；§I 锚点台账与核验状态；§J 改动清单；§K 未验证/待实测清单。

| 项目 / 专题 / 研究稿 / 契约 | 结论（落点） | 证据等级 | 锚点 |
|---|---|---|---|
| CONTRACTS-R0 v0.3 | 四表唯一权威：`Issuer`/`Command`/`CommandBatch`/`HookHost`/`HookId`/`StateHash`/`SnapshotSource`、crate（`wb_script` 保留不建、`wb_mod`/`wb_net`）、`SystemId`（`SCRIPT 0x0004`、`MOD 0x8000–0xFFFF`）、段 17/19/20、`BUD-CMD`/`BUD-SCRIPT`、`GATE-13/15`；**`C-03/NET-01`（D-04r）：锁步门控、按档 `max_snapshot_bytes` 2/8/32/64 MiB、重连超时 30/30/90/180 s、`D` 1–4 默认 2、快照必含五项、`Authority` 可切换**（全章按行编号引用，不写章节行号锚点；R0-OPEN-09） | 契约冻结 | `CONTRACTS-R0.md`〔R0:C-03/NET-01〕、〔R0:C-03/TYPE-*〕、〔R0:C-02/SYS-*〕、〔R0:C-03/SAVE-*〕、〔R0:C-04/BUD-*〕、〔R0:C-04/GATE-*〕 |
| 裁决 D-04（D-04r）、C-04（专题 06）、C-06、C-08、I-01、M-05、M-08-2/3/4/6 | P2 主机排序锁步（`D` 1–4 默认 2）+ 快照 cut-over + `C-03/NET-01` 五条门控；状态同步/权威主机镜像是合法回退路线（`Authority` 可切换）；两级哈希：`StateHash`@50 tick 检出 + 全图 `world_hash` 低频关键帧（默认 400 tick/命令驱动）；多父继承 last-wins；诊断类 Fact 不进 `world_hash`；`PatchOp` 专指 23；脚本五条硬约束；切片同模拟线程；`SystemId` 总表；`wb_script` 不建；wasmi 默认/wasmtime 离线/Rhai 点缀；≤0.4 ms 仅 P3 条件预留 | 裁决 | `synthesis/CONFLICT_ADJUDICATION.md:51-56,62,70-80`；`SHARED_CONTEXT.md:101-108`；`synthesis/qa/r2-early-review-wave34.md:23-92` |
| R-MM §0/§2 全部/§3 全部/§5.2/§5.4/§5.6 | 路线对比、命令模型、哈希/诊断、cut-over、时间流控、overlay 五阶段、PatchOp、热重载三档、脚本取舍、H01–H19、版本四层、沙箱、架构/配置/伪代码/测试、MM-01…18 | 研究稿（主进程已采纳） | `research-multiplayer-mod-llm.md:9-25,53-572,574-928,1289-1449` |
| 专题 14（含附录） | C1–C13 共识、K1–K10 冲突、路线矩阵、避坑 14 条、行动项 Must/Should/Nice、锚点台账 | 专题（A-） | `synthesis/themes/14-multiplayer-networking.md:50-193,412-502` |
| 专题 13（含笔记） | C1–C16 共识、F1–F6 冲突、P1–P8 算法、热重载/版本表、避坑 19 条、Must–Nice、脚本 deferred 口径 | 专题（A-） | `synthesis/themes/13-data-driven-modding-reverse.md:44-200,383-515` |
| 34-worldbox-multiplayer | King/Follower 单权威、服务端只路由（`GameServer.cs:327-350`）、逐写入口拦截（`GameHooks.cs:680-702`）、三层同步（100 ms/500 ms/1 s + 30 s 对账）、快照 cut-over 四件套（`SnapshotMark`+缓冲 50,000/120 s+独立 channel 48 KiB/≤2 块+重放）、Epoch 门控（`Packets.cs:267-279`）、`PeriodicSnapshotSeconds=0`、`byte` epoch 不迁移、无服务端防作弊/限流、`WbmpApi` 命名通道 | 闭源宿主外挂先例（公开源码；闭源机制只作第三方观察） | `reports/34-worldbox-multiplayer/ESSENCE.md` 五大精华 1–5、避坑 1–3、局限；`R-MM §2.1.3/§2.4/§2.5` |
| 31-neomodloader | 事务式启用 `ModEnablePlan` Commit/Rollback、三色 DFS+Kahn 分层同层按 UID、两段栅栏 `OnLoad→Init→PostInit`、新下载默认禁用、信任分级、`ResourcesPatch` 资源覆盖、`ModConfig.MergeWith` schema/state、`SerializedCustomData`（版本不随升级迁移）、Roslyn 运行时编译、无法卸载 | 源码核验（强） | `reports/31-neomodloader/ESSENCE.md` 精华 1–3；`R-MM §3.2.1/§3.5.1/§3.6.1`；专题 13 C7/C9/C16 |
| 12-mindustry | 服务端权威状态同步（`NetServer.sync`/`entitySnapshot` ≤800 B 切片/`NetClient` 插值/位置限速与纠偏）、种子同步自认不可靠（`NetClient.java:630-633`）、revision JSON 字段级迁移、`DataPatch` POC、资产按 SHA-256 哈希分发、`LogicBlock` 指令预算（默认 1/上限 40/max 1000） | 源码核验（强） | `reports/12-mindustry/ESSENCE.md` 精华 2/5/16/17；`DEEP_DIVE_netcode_entityc.md`；专题 14 K8 |
| 13-widelands | 锁步先例：`CmdQueue` 时间轮、`logic_rand` 写 `kRandom`、`SyncWrapper` 32 段 MD5、`SYNCREPORT_INTERVAL=1000`、`.wse` 失步、`.wry` 回放、`NetworkTime` 弹性、三层命令契约、`preload/postload` Lua、生产程序 DSL→`Action` 向量、`sync_safe`；反面：全房暂停/自动存档受 fps 影响 | 源码核验（强） | `reports/13-widelands/ESSENCE.md` Essence 01/03/07；`DEEP_DIVE_economy_lua_network.md`；专题 14 C1/C9 |
| 14-space-station-14 / 15-ss14-docs | 服务端权威 + 预测回滚（`Dirty`/`ResetPredictedEntities`/PVS）、YAML 多父继承+partial、`migration.yml`、YAML Linter、定向事件；作为“预测回滚成本高/多父继承语义”的对照 | 源码核验（强） | `reports/14-space-station-14/ESSENCE.md` 精华 1/2/14/15；专题 14 C10/C11；专题 13 C2 |
| 16-veloren | 服务端权威+`RegionMap` 512 + `entity_sync` 7 档距离降频、rtsim `Simulated/Loaded`、WASM/WIT 插件（wasmtime `component::bindgen!`）、距离降频对照 | 源码核验（强） | `reports/16-veloren/ESSENCE.md` 精华 1；`DEEP_DIVE_rtsim_worldsim_economy.md`；R-MM §2.1.2/§3.3.1 |
| 19-citybound | 声明式规划→纯函数推导→差分动作；kay Actor 以 turn 为网络单位、无权威纠正，不适合海量个体同步；内容寻址 ID/FNV 思想 | 源码核验（强） | `reports/19-citybound/ESSENCE.md` 精华 1；`DEEP_DIVE_traffic_planning_actor.md`；专题 14 K9 |
| 33-zhulu-rebuild | 补丁登记/隔离/屏蔽/回查“四件套”、字符串补丁静默失败（人口 3000→300）、`ModifierPlan` `(base+ΣAdd)×ΠMult` + `Reason` 进 UI、快照 v5+25 分区+原子写、`custom_data` 曾致天命消失/串档、LLM 评语入档 | 源码核验（强） | `reports/33-zhulu-rebuild/ESSENCE.md` 精华 1/3；`R-MM §3.2.3/§3.5.2` |
| 35-dfhack / 36-df-structures | 插件 ABI/版本/生命周期状态机、`CoreSuspender` 协作暂停、EventManager 轮询高水位（反例）、旁路存档无版本；XML IDL 单一事实源 + codegen + CI 尺寸 diff、`since/original-name` | 源码核验（强） | `reports/35-dfhack/ESSENCE.md` 精华 1/2/3；`reports/36-df-structures/ESSENCE.md` 精华 1；R-MM §3.3.1 |
| 32-worldbox-mcp | 反射/`PlayerLoop` 注入的 29 工具 3 原语 + 发现 + `capabilities`；`MainThreadDispatcher`/`ConcurrencyGate`/`SaveFileReader` 四件套；11 条 gotcha；反射 API 非长期契约 | 源码核验（中–强） | `reports/32-worldbox-mcp/ESSENCE.md` 精华 1–3；`DEEP_DIVE_worldbox_internals_handbook.md`；专题 13 C15/F5 |
| 06-rim-rs | 引擎无关确定性模拟 + `Sim::apply(Command)` + 快照恢复；`--play` 脚本化回放；单逻辑线程；反面：`camera.rs` 的 `update_rate` 决定逻辑 LOD、`DefId` 存表下标 | 源码核验（强，含反例） | `reports/06-rim-rs/ESSENCE.md` 精华 1；`R-MM §2.12`；12 §11 反面 |
| ext-research-oss-game-mods | 十个 Mod 生态横向：目录=类型/文件=ID、补丁语义（CDDA/RimWorld/KeeperRL/DF）、跨 Mod 条件补丁、版本四层、`save_schema`、事务启用、治理；“六件事契约”结论 | 扩展调研（强，部分社区文档 `[社区文档]`） | `synthesis/blueprint/ext-research-oss-game-mods.md:9-24,450-520` |
| ext-research-pixelfx | `FxAct` 仅表现层；hit-stop 只冻结显示时钟不冻结 10 Hz tick；`FxEvent` 不进 `world_hash`；派生态 RNG 整数化 | 扩展调研（强） | `synthesis/blueprint/ext-research-pixelfx.md §4.5,§5.2`；M-06 |
| 02 §2/§4/§5/§7/§9、12 §5/§6/§8/§10、13 §1.3/§5/§13、01 §5 X8/S4 | crate/`wb_api`/`SystemId`；线程与预算状态机；命令/段表/`world_hash`/NWRP/`.wbd`；预算与门禁；X8/R-25 定位（全章引用） | 蓝图 R1 稿 | 对应章节 |
| prototype/script-bench（EV-P25…EV-P28）、prototype/content-schema（EV-P29…EV-P32） | 脚本 VM 离线评估（§4.5）；内容加载规模参照（§8.6）——均 `【代码事实】` + `[原型未迁移]`；`evidence-ledger.md` v1.2 已分配 EV-P17…EV-P35 | 原型实测·开发机 | `synthesis/blueprint/prototype-results.md` §script-bench/§content-schema；`prototype/script-bench/results/summary.txt`；`probe.txt`；`evidence-ledger.md` v1.2 §7.2 |
| `evidence-ledger.md` v1.2；`synthesis/qa/r2-early-review-wave34.md` | EV-P17…P35 已分配（script-bench EV-P25…EV-P28、content-schema EV-P29…EV-P32）；R2 早期审校 V-19/V-20/V-29/V-30、X-28/X-33/X-35、N-17/N-20/N-21/N-23 已在本版修订；O-23-08/11/16/17 已关闭 | 裁决/审校 | `evidence-ledger.md` v1.2 §7.2；`synthesis/qa/r2-early-review-wave34.md:33-92` |
| ext-research-civ-evolution-sim | 文明演进延伸调研（CE-07/25/28；§7.4）：新增 `realm.ron`/`tech.ron`/`tax.ron`/`faith.ron` 等数据表全部走 23 现有 overlay/`ModPin`/`content_hash`，不另造第二套 Mod；联机文明层事件（战争/条约/继承）走命令日志与固定顺序，禁随机打乱回合序（Clashvergence `random.shuffle(turn_order)` 为反例）；确定性思路（每回合摘要/split 续跑）与 lockstep 对齐；不采纳 LLM 生成规则/事件判定、`world_hash` 写叙事、外部 DB 作权威 `[待验证]` | 扩展调研（6 仓只读，`[待验证]`） | `synthesis/blueprint/ext-research-civ-evolution-sim.md:434-455`；§7.4 `synthesis/blueprint/ext-research-civ-evolution-sim.md:518-522` |
| `synthesis/ideas/I-09-arena-programming/verdict.md`（2026-12-17） | 可编程竞技场：**不进 V1 主线**；采纳 P0 离线 spike（A-lite+B，共享 Arena IR，不建 crate/不排主线）；P1 五道门控通过后才进入 V2 候选（独立 `wb_arena` 只读 `wb_api`，不建 `wb_script`/不启用 `SCRIPT`）；3 个新哈希角色（规则包/脚本包/回放）进 R0 v0.4 候选；C wasm 延后；D 仅离线解说 P2；在线/赛季/云排行驳回 | IDEAS LAB 裁决（V2 候选·门控未过不启动） | `synthesis/ideas/I-09-arena-programming/verdict.md` L10–L24；§4.7；`CONTRACTS-R0.md` §8.3 |

---

## 11. 决策记录

| 编号 | 决定 | 被否方案及最强论据 | 重访触发条件 | 来源 |
|---|---|---|---|---|
| D-23-01 | 联机总路线：P0–P1 单机确定性（12 章）→ P2 默认**主机排序确定性合作锁步** + `wb_save` 快照 cut-over；按〔R0:C-03/NET-01〕（D-04r）设五条锁步准入门控（§2.0）；状态同步/权威主机镜像为**合法回退路线**（`Authority` 可切换 `Lockstep ↔ AuthoritativeHost/StateSync`；Mod 不一致/非确定房间自动回退）；不做 P2P/预测回滚 [已裁决·D-04r；M-08-4] | **服务端权威状态同步**：最强论据是天然容纳非确定 Mod、公开服防作弊强、观战/大世界加入增量自然（SS14/Veloren/Mindustry/34 均如此）；但上帝模拟低频可等待、12 已付确定性成本、状态同步带宽/兴趣管理是 SS14 级工程。**P2P**：NAT/迁移/作弊面。**预测回滚**：动作游戏级复杂度，收益不成比例 | P2 后 Mod 生态大量依赖非确定脚本，或观战/大观众/公开服需求成立 → 立项状态同步备选 | 裁决 D-04；R-MM §2.1.4；专题 14 K1/C11 |
| D-23-02 | 命令来源由 `Issuer` 承载；`CommandKind` 只表示动作/负载类（`Player/Mod/Narrative/Net` 为负载类），新增 `PlayerOp` 复用 `PowerOp`〔TYPE-04〕；联机下 `Mod`/`Narrative` 世界写入只能由排序者产生；`RuleDef` 求值不经出箱 | 任务卡/R-MM 旧写法 `CommandKind{Player,Mod,Narrative,Net}` 作为来源、`PlayerOp::Power` 复制 `PowerOp` 字段：最强论据是单枚举自足；但与 R0 v0.3 TYPE-15/04 冲突且来源/负载耦合 | R0 修订 TYPE-15/TYPE-04 | 〔R0:C-03/TYPE-04/15〕注；CH-02 O-02-03/D-02-08；12 §5.3；**已裁决·M-08-4**（会话控制命令用 `Issuer::Player(host_peer)` 广播，不新增 `Issuer::Host`） |
| D-23-03 | 失步默认**只重同步失步端** + 落 `.wbd`；`net.pause_on_desync=false` 默认，全房暂停仅调试/赛事 | **全房暂停/断连**（13-widelands `INFO_DESYNC`+`networkspeed=0`）：最强论据是现场一致、取证简单；但一次抖动中断全房，34 的整世界重载教训（`PeriodicSnapshotSeconds=0`） | 公开赛事/专用服需要全房一致现场 | 专题 14 C6/K3；R-MM §2.4；13-widelands `gamehost.cc:2136-2180` |
| D-23-04 | 快照 = `wb_save` 字节，**只在入房/重连/换世界/手动 Resync**发送；不做周期全量；`total_bytes ≤ max_snapshot_bytes`（按档 2/8/32/64 MiB；重连超时 30/30/90/180 s；必含五项；〔R0:C-03/NET-01〕）接收端校验；缓冲 50,000/120 s 为 `[参考 34/待实测]` | **周期全量快照**：最强论据是简单/兜底；但整世界重载卡顿/内存峰值/落后数分钟；**增量快照**：大世界更优但需持续状态基础设施，P2 不做 | 世界 >2048² 或重连频繁 → 评估分块增量/断点续传 | 专题 14 C8/K4；R-MM §2.5；34 `MirrorManager.cs:155-159` |
| D-23-05 | 权威/排序者做成 `Role`/`Authority` 角色；单机 `is_solo()` 与联机同一 `step_world`/命令路径；`wb_headless serve` 可选专用排序者 | **单机/联机两套模拟分支**：最强论据是联机可特化；但双实现漂移、回放/测试无法复用（L-双真源教训）；**Follower 式镜像模拟**：闭源外挂权宜（34） | 需要专用服/状态同步备选时只换执行端 | 裁决 D-04/D-03；R-MM §2.1.4；34 `WbmpApi.cs:23-41` |
| D-23-06 | Mod 蓝图阶段只做**RON 数据 overlay + 闭集规则 DSL + H01–H19 钩子**；不建 `wb_script`、不公开 ABI、不实现脚本 VM；WASM/受限 Lua/Rhai 为 **deferred** | **P2 即上 WASM 沙箱**（如 R-MM P3 提前）：最强论据是任意逻辑表达力（Veloren WIT 插件）与可覆盖复杂行为；但 I-01 裁决 B adopted——DSL 覆盖 ~80% 需求、`BUD-SCRIPT` 当前恒为 0（P3 重访通过才条件预留 ≤0.4 ms）、工具链/状态序列化/确定性成本高、6–9 人周 | I-01 verdict 四项条件全部满足（§4.3） | I-01 裁决；M-05；〔R0:C-03/CRATE-06〕；专题 13 C5/F1 |
| D-23-07 | 若 P3 重访 WASM：**wasmi 为确定性默认后端，wasmtime 仅离线/竞技场加速，Rhai 仅点缀（≤~20 次/tick）**；0.4 ms 仅 P3 条件预留，不进主线预算 | **wasmtime 默认**（R-MM §3.3.2 原写法）：最快（0.13 µs vs 0.42 µs）且生态成熟；但 JIT 跨平台逐位一致 `[待验证]`、二进制约 17 MB、冷构建约 4 分钟、Cranelift 链接 4.5–5 分钟；wasmi 纯 Rust、可 `floats(false)`、确定性解释器 | wasmtime 跨平台确定性被证实且构建/依赖成本可接受 | M-05；prototype-results §script-bench；R-MM §3.3.2 |
| D-23-08 | 多父继承 `inherit: [a, b]` **按声明序依次合并、后者覆盖前者（last-wins）**；列表整体替换（追加用显式 `Append`）；每字段记 `FieldOrigin` | **首父优先**（SS14 式；专题 13 C2 写“首父优先、列表整体替换”）：最强论据是与 SS14 11,537 原型一致、父顺序即优先级直觉；但本项目补丁/加载全序哲学是“后写者胜”，与 Patch 阶段一致更少心智模型 | Mod 作者实测同名父字段冲突频发，或需要类型化 mixin 优先级 → 评估首父优先或显式 `conflict: error` | R-MM §3.2.3；**已裁决·M-08-3（2026-12-18）：last-wins；专题 13 C2「首父优先」标 superseded；O-23-08 已关闭** |
| D-23-09 | 热重载默认 **`NewWorldOnly`**；`SafeFields` 需显式 `#[hot]` 白名单 + `ArcSwap<DataPack>` + `DataRevision` 失效；**不承诺运行期卸载/替换代码 Mod**；回放中热重载视为外部输入或禁用 | **默认热重载/运行期卸载**：最强论据是迭代体验；但 SS14 需全系统订阅缓存事件（漏订读旧数据）、31 明确无法卸载且热更仅方法体、Porcupine `isInitialized` 守卫让原型不刷新 | SafeFields 白名单稳定运行一个里程碑 → 扩展白名单 | 专题 13 C11/F4；R-MM §3.2.5；31/14/10 反例 |
| D-23-10 | 联机/Mod **不写成 MUST/P0**；不新增 13/23 主线预算行；`BUD-SCRIPT` 保留未启用为 0；16 归入 C6 可选后置 | **把 P2 联机列 MUST**：最强论据是多人上帝模拟常见且 12 的确定性让锁步几乎白拿；但主线范围膨胀、会挤压 M0–M9 闭环；01 X8 与用户指示要求可选项 | 用户/主进程书面要求升主线（须先改 01/16 与 R0 裁决） | 01 X8/D-01-08；Q-06/Q-07；M-05 |
| D-23-11 | 扩展面：闭集 `PatchOp` + 单注入点 `HookDispatch` + 排序/`Fuel`/异常隔离 + 只读视图/命令出箱；不开放私有成员/运行时补丁 | **Harmony 式补丁/反射私有成员**（31/34/32）：最强论据是闭源宿主下“几乎能改一切”、生态成熟；但宿主一更新就碎（约 51–94 处补丁面）、冲突与性能不可控、无沙箱；自研有一等扩展点 | 闭集 `PatchOp`/`ActionSpec`/H 表出现 ≥5 个无法表达的用例 → 走 §4.3 脚本重访，而非放开反射 | 专题 13 C6/C15/F5；R-MM §3.4/§3.6；33 精华 1；32 精华 1–3 |
| D-23-12 | 版本四层（`proto`/`api_version`/`data_schema`/`save_schema`/`game_version`）+ 存档段 17 `mods`/19 `patches`/20 `mod_data`；未知命名空间与未知/禁用 pin 原样保留；`mod_data` 影响模拟的键经注册槽入 `world_hash`、展示键不入 | **宿主 `custom_data`/旁路文件/运行时 `$type`**：最强论据是简单、不动宿主容器；但 33 天命消失/串档、35 旁路无版本、08 禁用 Mod 读档退化、31 版本不迁移——均不可靠 | R0 新增段或 `mod_data` 份额超限 → 走变更流程 | 专题 13 C12/C13/F3；〔R0:C-03/SAVE-17/19/20〕；R-MM §3.5 |
| D-23-13 | SystemId 分配：按 `(topo_layer, mod_id)` 从 `0x8000` 连续分配并入段 17 与 `content_hash` 元数据；Mod 随机只用 `derive_seed(seed, MOD(id), entity, tick, purpose)`（固定标签非计数器）；不得用 0x0001–0x7FFF；`freq.ron` overlay 同校验、不得改阶段 | **按启用顺序/到达顺序分配**：最强论据是简单；但排序不稳定→分配表漂移→`data_hash` 不一致。**Mod 直接用 `world_seed` 裸哈希**：与 C-08/C-09 冲突 | 需要细分 Mod 随机流 | 〔R0:C-02/SYS-8000；C-02/HASH-01；R0-OPEN-08〕；R-MM §5.1.2 |
| D-23-14 | 不新增 `Receipt::Rejected`；排序者拒绝用 `NetMsg::RejectIntent { client_seq, reason: RejectReason }`（仅网络消息）；规则拒绝沿用 `Receipt::Refused { reason: RefuseReason }` | **加 `Receipt::Rejected{reason}`**（R-MM §5.1.1/12 §5.3 提及“23 章可加”）：最强论据是统一回执通道；但 R0 TYPE-06 是封闭枚举且拒绝发生在 `Command` 产生之前，不应有回执；新增原因须升 `WB_API_VERSION` | R0 修订 TYPE-06/07 | 〔R0:C-03/TYPE-06/07〕；12 §5.3；R-MM §5.1.1；**已裁决·M-08-4（不新增 `Receipt::Rejected`）** |
| D-23-15 | 诊断类 `Fact`（`ModFault`/`ModBudgetExceeded`/`ModChannelRejected`/`DataHotReloaded`）入段 14 `facts` 但标 `#[mp_checksum_excluded]`：不进 `world_hash`，进 `file_hash` | **全部 `Fact` 进 `world_hash`**：最强论据是“凡入档皆校验”；但错误日志会改变回放哈希（与 MOD-T09“哈希不因错误日志变化”冲突），且诊断不承载模拟状态 | 需要把某类诊断作为可复现模拟状态时（改走注册槽而非 `Fact`） | 12 §8 `#[hashed]`/`#[mp_checksum_excluded]`；R-MM MOD-T09；**已裁决·M-08-4（诊断类 Fact 不进 `world_hash`）** |
| D-23-16 | 哈希节奏采用两级（M-08-2）：每 50 tick 广播轻量 `StateHash`（`HashReport.sync_hash`；`C-04/GATE-03`）；全图 `world_hash`+`PartsHash` 仅低频关键帧（默认每 400 tick 或命令驱动：入房/存档/回放检查点/失步取证），**禁止每 50 tick 全图**；`HashMismatch` 按 `StateHash` 检出、取证时算 `world_hash`/`PartsHash` | **每 50 tick 上报全图 `world_hash`+`PartsHash`**（R1 v0.1 原写法）：最强论据是“同一时刻同一口径、无需两级”；但 1024²≈23.2 ms、2048²≈93.7 ms 会造成帧尖峰，且 `StateHash`≠`world_hash`（12 §8 `HashCadence`） | 若 `StateHash` 无法在 STG-8 预算内提供足够检出灵敏度（或跨平台 `StateHash` 不稳定）→ 评估提高 `StateHash` 粒度或临时缩短关键帧周期（仍不得 50 tick 全图） | SHARED_CONTEXT §11 M-08-2；〔R0:C-03/NET-01〕③；12 §8 `HashCadence`；R2 早期审校 V-20/X-28 |

---

## 12. 验收与测试

### 12.1 本章验收条目（SHOULD/可选；P2 启用后转为门禁；当前全部 `[未运行]`）

| ID | 验收条目 | 测试 ID / 验收方式 |
|---|---|---|
| MM-23-01 | 前提：P0–P1 单机确定性由 12 章承担；本章不重开确定性口径；单机 `is_solo` 与联机同路径 | `MP-T01/T13/T24`；12 `replay_*` 门禁保持 |
| MM-23-02 | 命令模型：`Issuer` 承载来源、`CommandKind` 负载类、`commit_tick/seq` 规则、`RejectIntent` 不产生 `Receipt`、同 `commit_tick` 全序排序 | `MP-T02/T07/T08/T09/T19/T20` |
| MM-23-03 | 失步诊断与重同步：每 50 tick `HashReport{sync_hash: StateHash}` 检出；全图 `world_hash`/`PartsHash` 低频关键帧（默认 400 tick/命令驱动）；`SyncRing` 64 tick；`.wbd`；仅重同步失步端；默认不全房暂停 | `MP-T06/T15/T21/T22`；`wb_headless replay --compare` |
| MM-23-04 | cut-over：快照=`wb_save` 字节 + 必含五项、九步 + `mem::swap`、按档 `max_snapshot_bytes` 2/8/32/64 MiB 与 `reconnect_timeout_s` 30/30/90/180 s、缓冲 `[参考 34/待实测]`、blake3、Epoch `u64` 门控、`save_load_hash_equiv` | `MP-T03/T04/T05`；I-NET-1…7 |
| MM-23-05 | 时间控制与流控：`Speed/Pause/Step` 仅排序者；`Speed` 不进哈希；`FlowControl`/`elastic`/`max_lag_ticks` | `MP-T10/T23`；12 D10 |
| MM-23-06 | overlay 五阶段：Register→Load→Patch（Mods→Interactions）→Finalize→Hash；`data_hash` 两跑一致；`PatchOp` 8 类语义（含 `Relative` 公式、`When` 进哈希） | `MOD-T01/T02/T18/T19/T20/T21/T22` |
| MM-23-07 | 依赖求解/事务启用：三色 DFS/环/范围/不兼容/回滚；新安装默认禁用；`SystemId` 分配规则与持久化；`freq.ron` overlay 校验 | `MOD-T03/T16/T25/T28/T29` |
| MM-23-08 | 热重载三档与存档隔离：默认 `NewWorldOnly`；`SafeFields` + `DataRevision` + 广播；`mod_data` 未知保留/登记槽哈希/单 Mod 损坏隔离 | `MOD-T06/T07/T23/T24/T26/T27` |
| MM-23-09 | 钩子：H01–H19 表 + v0 12 个 Must；单注入点/排序/冻结/`Fuel`/异常隔离/只读视图/命令出箱；并行阶段不派发可写钩子 | `HK-T01…T12`；I-HOOK-1/2 |
| MM-23-10 | 脚本边界：五条硬约束写入实现约束；`wb_script` 不建、`SCRIPT` 不调用、`BUD-SCRIPT` 保留未启用；`cargo tree` 门禁 | `cargo tree` C-03/CRATE-15；文档/评审；`[未运行 · deferred]` 用例列而不断言通过 |
| MM-23-11 | 版本/哈希/资源/治理：四层版本校验与 `Reject{ContentMismatch}`；VFS 覆盖与 `origin_of`；本地化缺键严格报错；信任分级与首次启用确认 | `MP-T11/T17`；`MOD-T08/T14/T30/T31/T32` |
| MM-23-12 | 契约不越权：不新增 `SystemId`/存档段/预算行；`PartsHash`/段表/预算只引 12/13/R0；联机/Mod 不进 MUST；`C-03/NET-01` 五条门控与按档快照/超时/`D` 1–4 全部对齐 | 文档/脚本核对：全章 `SystemId::` 仅 `SCRIPT`/`MOD`；**本章主张/新增的段号仅 3/4/5/6/17/19/20（21/22 引 24）；§2.1 表引用的其它段（7/8–11/12/13–16/18）均为引用 owner 章** |

### 12.2 R-MM 的 MM 条目落点（MM-01…09/11/14/15）

| MM | 内容 | 落点/状态 |
|---|---|---|
| MM-01 | 12 §5 命令：`Command{commit_tick, issuer}`、`CommandKind` 加法、`invalidate(Resync/Handover)`、去重 | 已落 12 §5.3 + 本章 §2.2/§2.4（`Receipt::Rejected` 按 D-23-14 改为 `RejectIntent`） |
| MM-02 | 12 §6 存档：段 20–22、段 6 高水位 13 域 | 已落 12 §6.2（段 17/19/20 已按 R0 v0.3 冻结；段 21/22 归 24）+ 本章 §6.2 |
| MM-03 | 12 §10 重放：外部输入、D9–D11 测试名、`net-loopback` | 已落 12 §10.1/§10.4（编号按 D-12-10 改为测试名 `replay_llm_recorded`/`content_mismatch_rejected`/`net_two_instance_equal`）+ 本章 §8 |
| MM-04 | 12 §2 随机流：Mod `SystemId` 分配 0x8000.. 与 `stream` | 已落 12 §3（引 R0）+ 本章 §3.3/D-23-13 |
| MM-05 | 12 §1/§4：`Phase::Command` 联机 `commit_tick` 对齐与叙事输入收割 | 已落 12 §5.3/§2 + 本章 §2.2/§7.3 |
| MM-06 | 02 §2 Workspace：新增 crate 与依赖方向 | 已落 02 §2.1（R0 C-03：`wb_script` 保留不建；13 active + 1 reserved） |
| MM-07 | 02 §4 线程模型：网络/叙事/脚本位置、I/O 不阻塞模拟线程 | 已落 02 §4.2 + 本章 §7.2 |
| MM-08 | 02 §5 确定性清单追加（脚本白名单、SystemId、LLM 不入规则、网络不定序） | 已落 02 §5.2 + 本章 §2.2/§4.2/§3.3 |
| MM-09 | 02 §7 内容数据：加载五阶段、`validate()`=Finalize、热重载三档、`DataPack`/`content_hash` | 已落 02 §7.2/§7.3 + 本章 §3.4/§3.5 |
| MM-11 | 00 §2 常量与接口表：SystemId 两条规则、字段登记、接口表三行 | 交 00（波 4）：本章 §6.2 提供接口清单；00 汇总 |
| MM-14 | 23 章结构（上下半 + 契约 + 配置 + 测试 + 风险 + 读完必须能回答） | 本章结构已按任务卡 §2.24 落位（§0–§13） |
| MM-15 | 24 章结构 | 交 24 章（波 4） |

### 12.3 C / GAP 与禁止项处置对照

| 项 | 处置 | 落点 |
|---|---|---|
| C-06（后台切片 vs 单线程确定性） | 已改：所有切片/分帧在模拟线程内；网络线程只收发字节不持 `World`；钩子同步于模拟线程帧边界；`wb_sim` 不依赖 `wb_net`/`wb_mod`/`wb_script`；`encode_snapshot` 帧边界内完成（>5 ms 才评估双缓冲 `[待验证]`） | §5.1、§7.2、I-NET-9、I-HOOK-2 |
| C-08（`SystemId` 枚举不全） | 已改：全章只引〔R0:C-02/SYS〕；`SCRIPT 0x0004` 保留未启用；`MOD` 区间 `0x8000–0xFFFF` 分配规则细化（R0-OPEN-08）；`derive_seed(seed, MOD/SCRIPT, …)` 固定 purpose；**不新增未登记 SystemId** | §3.3、§4.2、§4.4、§6.2、D-23-13 |
| GAP-24（Mod 加载器产品化） | 已触碰：目录/清单/四层版本/依赖 SemVer 范围与事务启用/信任分级/首次确认/本地化缺键/调试面/`--validate-mods`/VFS 来源可查。**不做 + 理由**：在线目录/工坊/下载队列/签名体系/资产哈希分发/专用服运维 → P3 可选，重访触发见 §9.2 | §3.2、§3.3、§3.6、§6.1、§6.3、§6.4、§9.2 |
| GAP-04（overlay/补丁语义部分） | 已改：继承（单父默认/多父 last-wins/abstract/延迟引用 `deferred`/环）/闭集 `PatchOp` 8 类（含 `When`、`Relative` 公式）/未读字段审计/`FieldOrigin`/`origin_of`/Finalize 清单；`CreatureDef`/`RuleDef` schema 字段归 20 章与 `wb_data`，本章不重定义；RON `implicit_some` 约定 | §3.4、§3.6、§4.6、D-23-08 |
| 禁止项：联机/Mod 写成 MUST 或 P0 | 否：§0 定位表 + 01 X8 + 16 C6；D-23-10 | §0、§9.2、§12.1 |
| 禁止项：P2P/默认预测回滚/默认状态同步 | 否：§1.2/§2.0；不做 P2P/预测回滚；状态同步不作默认，但按〔R0:C-03/NET-01〕为**合法回退路线**（`Authority` 可切换 `Lockstep ↔ AuthoritativeHost/StateSync`）；`net.interest_mode` 默认 `none` | §1.2、§2.0、§7.4、§9.2 |
| R0 v0.3 `C-03/NET-01`（D-04r） | 已对齐：§2.0 五条准入门控；按档 `max_snapshot_bytes` 2/8/32/64 MiB 与重连超时 30/30/90/180 s；`D` 1–4 默认 2；快照必含五项 + `save_load_hash_equiv`；`Authority` 可切换；`GATE-15` 门控检查 | §1.2、§1.3、§2.0、§2.3、§2.4、§7.4、§8.6、§12.1 |
| M-08-2 两级哈希（V-20/X-28） | 已改：50 tick `HashReport{sync_hash: StateHash, keyframe: None}`；全图 `world_hash`/`PartsHash` 仅 400 tick 或命令驱动的关键帧；`HashMismatch` 默认按 `StateHash`，取证时算 `world_hash`/`PartsHash`；D-23-16 | §1.2、§2.3、§2.7、§7.3、§7.4、§8.2、D-23-16 |
| 禁止项：Lua 写成首选 VM；脚本 VM 主线化 | 否：§4.1 表 + D-23-06/07；`wb_script` 不建、deferred | §4.1、§4.3、§4.4、§9.2 |
| 禁止项：WorldBox 反射 API 当长期契约 | 否：§5.6 明确不内建反射、只作闭源参考（DR-07） | §5.6、§9.2 |
| 禁止项：只关 AI 不封写入口 | 否：锁步不跑镜像端模拟；写权限由 `Issuer`+`Adjudicate` 控制；§9.2 第 2 条 | §2.2、§9.2 |
| 禁止项：复制 R-MM 长表而不给接口 | 否：主文件给类型/枚举/伪代码/参数/测试；长表外置 fusion-notes | 全章 + fusion-notes |
| 禁止项：新增未登记 SystemId/存档段 | 否：只引 `SCRIPT`/`MOD` 与段 3/4/5/6/17/19/20；MM-23-12 核对 | §6.2、§12.1 |

### 12.4 性能与内容门槛

- 不新增预算数字；引用 13 §1.3/`〔R0:C-04〕`（`BUD-CMD` **常规 0.02 / 峰值 0.05 ms@1024²**；`BUD-SCRIPT` **当前恒为 0**、P3 重访通过时按 M-05 条件预留 ≤0.4 ms；`GATE-13` 脚本隔离、`GATE-15` 确定性回放 + 锁步门控 `[待激活]`）。
- 原型数字仅作参考（DR-06）：script-bench（EV-P25…EV-P28，§4.5）、content-schema（EV-P29…EV-P32，§8.6），全部 `【代码事实】` + `[原型未迁移]`；不作为验收阈值。
- 待实测项：快照编码耗时（若 >5 ms 触发双缓冲评估）、overlay 加载耗时、hook 调度开销、快照传输/重连耗时、纯 JS/大世界带宽 `[待实测]`。

### 12.5 与 01 R-25 的对应

01 §11.1 `R-25`（联机/Mod/LLM 可选回归，不进 MUST 门禁）：P2 启用时跑 `net-loopback`（→ `MP-T01/T03/T05/T06/T07/T11/T13/T18`）；Mod overlay 样例（→ `MOD-T01/T02/T18/T19/T20/T21/T22`）；`--no-llm`/`--llm-replay` 归 24 章。01 MUST 覆盖矩阵不含 X8（D-01-08）。

---

## 13. 开放问题

| # | 问题 | 状态/戳 | owner | 验证方式 |
|---:|---|---|---|---|
| O-23-01 | 传输层选型：`quinn`（QUIC，Veloren 同款）vs 自研 UDP vs TCP/WebSocket 中继；原型只保证 `loopback` | [待验证] | 02 / 23 | 原型比较延迟/乱序/依赖体积/构建成本；必要时写 17 章 |
| O-23-02 | 专用服 `wb_headless serve` 与中继是否 P2 范围 | [待裁决] | 主进程 / 16 / 23 | 建议：锁步专用服=排序者+快照源成本低，可随 P2；中继另议；不写进本期里程碑 |
| O-23-03 | 主机迁移是否 P2 启用 | [待裁决] | 主进程 / 23 | 默认 `allow_host_migration=false`；协议已预留 `Takeover`/`invalidate(Handover)`；P2 末或 P3 评估 |
| O-23-04 | 脚本重访评分：wasm 跨平台逐位一致、host imports 成本、`Eval`/`Eager`、更复杂脚本曲线 | [待验证]（deferred） | 23 / 实验 | 按 §4.3 四项条件评估；不需要时保持 deferred |
| O-23-05 | `NetConfig`/`ModConfig` 默认值：`D`（1–4 默认 2）、按档 `max_snapshot_bytes`/`reconnect_timeout_s`、分块 48 KiB×2 块/tick、`sync_hash_every=50`/`keyframe_hash_every=400` 已由〔R0:C-03/NET-01〕/**M-08-2** 冻结；其余（`max_cmds_per_sec`、`hook_fuel`、`view_rows_per_call`、`max_data_bytes`、`snapshot_buffer_max` 等）仍为本稿推断/34 参考值 | [部分已冻结；其余本稿推断，待验证] | 23 / 14 / 13 | net-loopback 注入延迟/乱序 + 负载测试后回填；R2 复核 |
| O-23-06 | 快照体积/重连耗时：1024² 默认档压缩后 ≤8 MiB 与 LAN 入房目标（**R-9：一阶段 20–30 s、优化 <10 s**；实测前不写达标） | [待实测]（GAP-P13）；net-loopback：快照 8.3–13.7 s（EV-P70）、`world_hash` 2.28 µs、4 peer 10k tick 328 ms | 12 / 13 / 23 | `wb_headless bench` + net-loopback MP-T04 计时；RLE 10.58 MiB/全档 13.13 MiB（EV-P47/P48） |
| O-23-07 | `D=2` tick 在高倍速（100×）下的操作体感与命令延迟 | [待验证] | 23 / 11 | 原型实测；保留本地笔刷预览；必要时 `D` 可调（`D` 可配 1–4、默认 2，〔R0:C-03/NET-01〕） |
| O-23-08 | 多父继承 **last-wins**（D-23-08）与专题 13 C2 “首父优先”不一致 | [已裁决·M-08-3（2026-12-18）：last-wins；专题 13 C2 标 superseded；已关闭] | 主进程 / R2 / 23 | 本章 §3.4/D-23-08 已按 last-wins；专题 13/20 章同步引用 M-08-3 |
| O-23-09 | 新类型登记：`PeerId`/`Role`/`Authority`/`IntentEnvelope`/`PlayerCmd`/`PlayerOp`/`SpawnCmd`/`ModCmd`/`NarrativeCmd`/`NetCmd`/`RejectReason`/`NetMsg`/`ModData`/`ModDep`/`ModManifest`/`PatchOp`/`PatchList`/`FieldOrigin`/`ModEnablePlan`/`HookId`/`HookCtx`/`HookOutcome`/`Fuel`/`CommandOutbox`/`SyncRingEntry`/`NetConfig`/`ModConfig` 等；；`Receipt::Rejected` 不新增、`Issuer::Player(host_peer)`、`NarrativeCmd` 归 24 已由 M-08-4 裁决（已关闭）；另新增 `KeyframeHash`/`HashKind`/`SyncMode`/`SetAuthority` 需登记 | [部分已裁决·M-08-4；其余待 02 登记] | 02 / R0 | 02 类型登记簿补行（本章只在文内定义领域类型，跨章纯类型以 `wb_api` 为准）；R0 TYPE-06 维持封闭 |
| O-23-10 | `display_only` 策略下“仅展示 Mod 差异”的判定依据与记录位置（段 17 `ModPin.mode`/段 1 meta/段 19） | [待裁决] | 12 / 23 | R2 复核；建议 `ModPin` 加 `mode` 并在 meta JSON 记差异清单 |
| O-23-11 | 诊断类 `Fact`（`ModFault`/`ModBudgetExceeded`/`ModChannelRejected`/`DataHotReloaded`）标 `#[mp_checksum_excluded]` 不进 `world_hash`（D-23-15） | [已裁决·M-08-4：诊断类 Fact 不进 `world_hash`；已关闭] | 12 / 23 | 12 §8 清单由 12 owner R2 确认（与 M-08-2「叙事/诊断类 Fact 不进 world_hash」一致） |
| O-23-12 | GAP-24 剩余项（在线目录/工坊/下载队列/签名/资产哈希分发/专用服运维）作为 P3 不做 | [不做 + 理由] | 主进程 / 16 | 重访：公开联机或分发需求成立且核心闭环稳定；届时另立里程碑 |
| O-23-13 | P2 测试的 CI 启用时机（`--features net,mod`；当前全部 `[未运行]`）；`C-04/GATE-13/15` 待激活 | [待裁决] | 14 / 16 / 26 | 16 C6/P2 门禁表；26 登记用例编号 |
| O-23-14 | `wb_headless --validate-mods` 与 `wb_data validate --mods` 的命令名归一 | [待确认] | 02 / 20 / 13 | 02 §9.2 命令表与 13 `bench` 文档对齐；建议 `wb_data validate --mods` 为准 |
| O-23-15 | `wb_script` 保留名门禁（`cargo tree` 无任何依赖）与 `SCRIPT` `0x0004` 不被调用 | [待确认] | 02 / R0 | CI 脚本 `rg`/`cargo tree`；`C-04/GATE-13` 待激活时一并启用 |
| O-23-16 | script-bench 的 EV-P 编号与 `BUD-SCRIPT` 保留键口径 | [已关闭·`evidence-ledger.md` v1.2：EV-P25…EV-P28 已分配给 script-bench（content-schema EV-P29…EV-P32）；`BUD-SCRIPT` 按 R0 v0.3 当前恒为 0、P3 重访通过时条件预留 ≤0.4 ms] | evidence-ledger / 13 / 23 | 正文 §4.5/§8.6 已标 EV-P25…EV-P28/EV-P29…EV-P32 与 `[原型未迁移]`；PERF_BUDGET 由 13/ledger owner 维护 |
| O-23-17 | 类型名冲突：本章 owner 的 `PatchOp` 与 20 章 `CreatureDef.patch`/`variants[].patch` 的 `[PatchOp]` 同名不同义 | [已关闭·M-08-6：`PatchOp` 专指 23 `wb_mod`；20 章 R2 改名 `overlay_ops`/`mod_ops`] | 02 / 20 / 23 | 20 章 R2 改名 + 02 登记簿同步；本章 §3.4 已注；R2 脚本检索两类定义各恰 1 处且区分 owner |

---

## 读完必须能回答

1. 为什么联机默认是“主机排序的确定性合作锁步”而不是服务端权威状态同步或预测回滚？各自的最强论据与边界是什么？34/Mindustry/Widelands 分别属于哪条路线、哪些教训被采用、哪些被否？
2. 客户端发 `IntentEnvelope` 之后到世界改变之间经过哪些步骤？`seq`/`commit_tick`/`epoch`/`issuer_rank` 各由谁决定、如何保证各端逐字节一致？`CommandKind` 与 `Issuer` 的分工是什么？
3. 失步如何被检出（每 50 tick `StateHash`、每 400 tick/命令驱动的 `world_hash` 关键帧、`PartsHash`、`SyncRing`、`.wbd`）？为什么 `StateHash` 与 `world_hash` 是两种东西、不能每 50 tick 算全图 `world_hash`？为什么默认只重同步失步端而不是全房暂停？离线如何复现？
4. 中途加入/断线重连的 cut-over 四件套是什么？为什么快照必须是 `wb_save` 字节？`total_bytes`/`chunk_count`/`blake3`/`epoch` 各自防什么？主机迁移如何修正 34 的 epoch 缺口？
5. Mod 的 overlay 五阶段各自做什么、失败怎么办？`Patch` 阶段为什么要先 mods 后 interactions？多父继承的 last-wins 与列表整体替换规则是什么？
6. 闭集 `PatchOp` 有哪些操作？`Relative` 的固定公式、`When` 的求值时机与 `data_hash` 的关系、`FieldOrigin`/`origin_of` 解决什么问题？
7. 为什么蓝图阶段不建 `wb_script`、不把 Lua 写成首选 VM？五条硬约束分别是什么？重访触发条件四项是什么？若重访，wasmi/wasmtime/Rhai 的定位与 `prototype/script-bench` 的关键数字（单次、N=4000/tick、每实例内存）是什么（且它们为什么只是 `[原型未迁移]`）？
8. H01–H19 中 v0 必建的 12 个是什么？`HookDispatch` 的顺序键、`Fuel`、异常隔离、`WorldView` 只读、`CommandOutbox` 如何从类型上保证“不能直接写世界”？并行阶段为什么不派发可写钩子？
9. 版本四层分别是什么？`mods`/`patches`/`mod_data` 各在段 17/19/20 存什么、哪些进 `world_hash`、未知命名空间如何处理？诊断类 `Fact` 为什么不进 `world_hash`？
10. 联机/Mod 在 01 X8 与 16 C6 中的定位是什么？哪些是 P0–P1、P2 可选项、P3/不做项？本章如何保证不偷偷新增 `SystemId`/存档段/预算行？
11. P2 锁步的五条准入门控（〔R0:C-03/NET-01〕）是什么？按档 `max_snapshot_bytes` 与重连超时、`D` 的范围是什么？快照必含哪五项、如何验证恢复后 `world_hash` 一致？`Authority` 何时回退到 `AuthoritativeHost/StateSync`？

