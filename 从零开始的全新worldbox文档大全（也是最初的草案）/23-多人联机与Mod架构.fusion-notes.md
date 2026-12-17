# 23 多人联机与Mod架构 · R1 融合长表（fusion-notes）

> 配套主文件：`23-多人联机与Mod架构.md`（v0.1r2，R1-CH23，2026-12-17 新建；2026-12-18 按 R2 早期审校与 R0 v0.3 修订）。本文件承载主文件放不下的长表、字段表、RON 样例、协议时序、测试全表、锚点台账与改动清单；**所有结论以主文件为准**，本文件不改写任何契约。契约行号一律引 `synthesis/blueprint/CONTRACTS-R0.md`（`〔R0:C-0x/…〕`），不复制第二份定义；原型数字一律 `【代码事实】` + `[原型未迁移]`。
> 上游：R-MM（`research-multiplayer-mod-llm.md`）、专题 14/13、项目 34/31/12/13/14/16/19/33/35/36/32/06、`ext-research-oss-game-mods.md`、`ext-research-pixelfx.md`、`synthesis/blueprint/prototype-results.md`、`CONTRACTS-R0.md` v0.3（含〔R0:C-03/NET-01〕）、`CONFLICT_ADJUDICATION.md`（D-04、C-04、C-06、C-08、I-01、M-05、DR-07）、`SHARED_CONTEXT.md` §11（M-08-1…M-08-8）、`evidence-ledger.md` v1.2（EV-P17…EV-P35）。

## A. 同步状态清单（完整 12 行；主文件 §2.1 摘要）

> 口径：锁步下“同步的只有命令与外部输入”；“状态同步形态”仅作备选/观战/非确定 Mod 房预留（P2 不实现）。存档段号引〔R0:C-03/SAVE-*〕与 12 §6.2。

| # | 状态类别 | 存档段（R0 行） | 锁步下是否传输 | 锁步下谁写入/谁重算 | 状态同步形态（备选） | 备注 |
|---:|---|---|---|---|---|---|
| 1 | 时钟 `tick/epoch/seq`、`Speed/Pause/Step` | 段 5（`SAVE-05`）；时间轮/自动存档在段 16C `ScheduledOp` | 仅 `SetSpeed/Pause/Step` 命令 + 每批 `commit_tick` | 各端同 tick 推进；`Speed` 仅改墙钟节奏 | 头部 + 事件 | 倍速不改变规则；不进 `world_hash`（12 D10） |
| 2 | 随机根 `world_seed`（无 salt 计数器） | 段 5（`SAVE-05`） | 否 | 各端同 seed；`stream(seed, sys, entity, tick, salt)` 无状态 | 快照带 seed | 〔R0:C-02/HASH-01〕 |
| 3 | 地形热层 16 B/格、暖层（`EcoDynamic`/`TerritoryChunk`）、元素层 `ElemChunk` | 段 18A/18B/18C（`SAVE-18`）；块状态段 10（`SAVE-10`） | 仅命令（神力/灾害/编辑改地形在命令里） | `WorldMap::edit` / 各系统；确定性重算 | 块级哈希 + 脏块 RLE/元素增量 | 锁步下 0 带宽；`shadow`/`dist` 派生不传 |
| 4 | 名册热列（`Roster`、`Fauna`） | 段 7（`SAVE-07`） | 否 | 各端同一 `step_world` 重算 | 实体 delta/patch（id + 字段） | 位置/血量由客户端插值（备选） |
| 5 | 传记冷页、`BeliefStore`、`Fact`/编年史索引 | 段 7 冷页/12（`SAVE-12`）/14（`SAVE-14`） | 否 | 各端重算；事实按 `EventId` 升序 | 按需/不传（面板按需拉） | 单机也是冷段按页读 |
| 6 | 亲属/关系边、容器/预留、工单/`ops`、出站消息、交通、政权/聚落/经济/天气/信仰 | 段 8–11、13、15、16（`SAVE-08..16`） | 否 | 各端同一 `step_world` | 变更事件 + 低频对账（34 的 30 s 对账仅作参照） | 状态同步需 `SyncObject` 式白名单（备选） |
| 7 | 玩家意图 → 命令 | 命令日志（NWRP，12 §10.2；不占存档段） | **是（唯一必需项）** | 客户端 `IntentEnvelope` → 排序者 `Command` → `CommandBatch` | 客户端输入 → 权威端校验 | 排序键 `(commit_tick, issuer_rank, client_seq, kind_tag)` |
| 8 | 外部输入（控制台/脚本/LLM 提案） | 段 22 `external_inputs`（`SAVE-22`）+ `--llm-replay` | 是（仅排序者产生后广播/入日志） | 仅排序者产生；各端重放同一条 | 权威端产生后广播 | `kind: Llm/Manual/Patch`；12 §10.4；24 章 |
| 9 | Mod 状态（`mod_data` 登记槽） | 段 20（`SAVE-20`） | 命令驱动（确定性） | `ModCmd`/`ModDataProvider`；登记槽经 `wb_sim` 入哈希 | 命名空间 patch | 展示键不进 `world_hash`；未知命名空间保留（§6.2.1） |
| 10 | 叙事日志 | 段 21（`SAVE-21`） | 否（展示层；可收权威广播 `NetMsg::Narrative`） | 排序者（若启用 LLM）产生并广播；不进模拟 | 权威端广播 `NarrativeRecord` | 不进 `world_hash`，进 `file_hash`（24 章） |
| 11 | 设置/偏好/镜头/选中/UI/音量 | 不入档 | 否（本地） | 各端本地 | 否（本地） | 镜头/帧率/UI 不进内核（12 §5） |
| 12 | 寻路缓存、空间桶、插值缓冲、渲染缓存、`dirty` 位图 | 派生不入档 | 否 | 各端读档/每 tick 重建 | 否（各自重建） | 不为外部工具把派生缓存当状态同步（32 教训） |

**结论**：锁步下网络层只搬运 `IntentEnvelope`、`CommandBatch`、`HashReport`/`HashMismatch`、会话控制（含快照 cut-over 分块）；没有任何世界状态字段走线协议。若将来切状态同步，表第 3–6、9 行需按 `SyncObject` 白名单 + 兴趣管理实现（SS14 PVS `net.pvs_range=25`/Veloren 距离 7 档），不在 P2 范围。

---

## B. 命令模型字段表（主文件 §2.2 的类型与约束）

### B.1 字段表

| 类型（owner） | 字段 | 类型 | 约束/语义 | 入档/入哈希 |
|---|---|---|---|---|
| `Command`（〔R0:C-03/TYPE-15〕；12 §5.3） | `seq` | `u64` | 排序者分配全局单调；单机本地 | 命令日志/回放；不进 `world_hash` |
| | `commit_tick` | `Tick` | 单机=当前 tick；联机=`max(host.tick + D, min_commit_tick)`（`D` 可配 1–4、默认 2；〔R0:C-03/NET-01〕） | 同上 |
| | `issuer` | `Issuer` | `Local｜Player(PeerId)｜Mod(ModId)｜Narrative(NarrativeId)｜Replay`（来源唯一载体） | 同上 |
| | `kind` | `CommandKind` | 动作/负载类（见 B.2）；`#[repr(u16)]` 追加不重排 | 同上 |
| `CommandBatch`（TYPE-16） | `head` | `BatchHeader` | `{ world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash }` | 广播/回放；`data_hash` 可填本批应用后 `world_hash`（可选，`[待验证]`） |
| | `commit_tick` | `Tick` | 批内命令共同生效 tick | — |
| | `cmds` | `Vec<Command>` | `seq` 连续；手写二进制编码 | — |
| `IntentEnvelope`（23 owner） | `client` | `PeerId` | `0`=本地/单机；`1..=N` 对端 | 不直接入档（进 `Intent` 日志可选） |
| | `client_seq` | `u64` | 每客户端单调；去重键 | — |
| | `sent_tick` | `Tick` | 仅诊断/延迟估计；**不参与定序** | — |
| | `epoch` | `u64` | 客户端已应用 epoch；不匹配拒绝 | — |
| | `op` | `PlayerOp` | 白名单校验 | — |
| `PlayerCmd`（23） | `player` | `PeerId` | 必须等于 `Issuer::Player(peer)` 的 peer | 命令日志 |
| | `client_seq` | `u64` | 同上 | — |
| | `op` | `PlayerOp` | 见下 | — |
| `PlayerOp`（23） | `Power(PowerOp)` | 〔R0:C-03/TYPE-04〕 | 神力与地形笔刷共用；`preview`/`apply` 共用纯 `resolve`（21 章） | 命令 payload |
| | `Spawn(SpawnCmd)` | `{ asset: AssetId, cell: Cell, count: u16 }` | `Adjudicate` 白名单校验；实体新增走 `DeferredOps`〔R0:C-02/SYS-008D〕 | — |
| | `Realm(RealmOp)` | 字段由 08 章定义 | 外交/政令白名单操作（只携带） | — |
| | `Ping { cell: Cell }` | `Cell` | 非世界写入；仅回执/延迟测量；**不进 `world_hash`** | 不回放或记作无副作用 |
| `ModCmd`（23） | `mod_id` | `ModId` | 必须与 `Issuer::Mod(mod_id)` 一致；已启用 | 命令日志 |
| | `op` | `u16` | 该 Mod `capabilities` 声明；`Adjudicate` 二次校验 | — |
| | `payload` | `SmallVec<[u8;16]>` | 总长 ≤ `net.max_cmd_bytes`（默认 4096，`[本稿推断，待验证]`）；确定性字节 | — |
| `NarrativeCmd`（24 owner） | 以 24 章为准 | 闭集枚举 | 24 章定义（展示性/效果性白名单；默认 `effects_enabled=false` 仅展示性）；本章只定 `Issuer::Narrative` 仅排序者产生、非排序者丢弃与裁决边界 | 命令日志 |
| `NetCmd`（23） | `RequestResync { last_good_tick }` | `Tick` | 阶段 1 触发 `invalidate(Resync)`；不改 `world_hash` | 命令日志（NWRP `Cmd`，Phase 1 只作废） |
| | `Handover { new_epoch, from_tick, new_host }` | `u64`/`Tick`/`PeerId` | 阶段 1 触发 `invalidate(Handover)`；仅排序者广播 `Takeover` 后接受 | 同上 |
| `RejectReason`（23；wb_api/wb_net） | 变体见 B.3 | 封闭枚举 | `NetMsg::RejectIntent { client_seq, reason }` 或 `Reject { reason }`；新增原因须升 `WB_API_VERSION` | 不入档、不入哈希 |

### B.2 `CommandKind` 负载类与来源合法性（引用 12 §5.3，不重抄整表）

| 负载类 | 判别码（建议起点，`#[repr(u16)]` 追加不重排） | 允许的 `Issuer` | 说明 |
|---|---:|---|---|
| `Pause` / `Step(u32)` / `Speed(u8)` / `Undo(u32)` / `Load` / `SwitchWorld` / `Export` / `AutoSave` / `RecordReplay(bool)` / `SetReplayMarker` / `Power(PowerOp)` | 由 12 §5.3 的既有判别号 | 单机 `Local`（`is_solo()`）；**联机仅排序者**：会话控制（`Pause/Step/Speed/SetReplayMarker`）以 `Issuer::Player(host_peer)` 广播（对端按 `issuer_rank(host_peer)=0` 识别；非排序者同类 → `RejectIntent{NotSequencer}`）；`Undo/Load/SwitchWorld/Export/AutoSave/RecordReplay` 在联机为排序者本地会话操作，不入 `CommandBatch`（或按 `NetCmd` 通道由排序者执行） | 不新增 `Issuer::Host`；`Player(PeerId)` 对会话控制类的放行是对 12 §5.3 表的加法说明（O-23-09 请 12 确认） |
| `Player(PlayerCmd)` | 追加 | `Local`（单机）、`Player(PeerId)`（联机） | 联机下 `PlayerCmd.player == issuer peer` 必检 |
| `Mod(ModCmd)` | 追加 | `Mod(ModId)`（仅排序者端点产生并广播；非排序者端丢弃） | 数据规则 `RuleDef` 求值不经此负载（属确定性模拟） |
| `Narrative(NarrativeCmd)` | 追加 | `Narrative(NarrativeId)`（仅排序者端点产生；24 章白名单） | 同上 |
| `Net(NetCmd)` | 追加 | `Local`（排序者）/`Replay` | 非世界写入；只触发 `invalidate`；不进 `world_hash` |

> 注：R0 TYPE-15 的 `Issuer` 封闭为 `{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`，没有 `Host`。本章约定：**不新增 `Issuer` 变体**；联机下排序者（房主/专用服）自身既是排序者又是 player，其会话控制命令与自身世界写入都以 `Issuer::Player(host_peer)` 产生；`Issuer::Local` 仅用于单机 `is_solo()`（与 NWRP 回放中的本地命令）。对端校验 `commit_tick/seq` 连续性与 `issuer_rank(host_peer)=0` 的排序不变量；非排序者发控制类 → `RejectIntent{NotSequencer}`。该加法说明已列主文件 O-23-09 交 12/02 确认。

### B.3 `RejectReason` 与 `RefuseReason` 的分工

| 层 | 枚举 | 位置 | 例子 |
|---|---|---|---|
| 排序者/会话层（命令产生前） | `RejectReason` | `wb_api`/`wb_net`（O-23-09 登记） | `StaleEpoch, Duplicate, Denied, RateLimited, TooLarge, InvalidPayload, StaleCommit, NotSequencer, UnknownPeer, VersionMismatch, ContentMismatch, Banned, ServerShutdown, WorldFull` |
| 规则/裁决层（命令已被接受） | `RefuseReason`（〔R0:C-03/TYPE-07〕；封闭） | `wb_api` | `OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown, TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges, InvalidParams, NotAllowedInState` |

- 排序者拒绝 → `NetMsg::RejectIntent{client_seq, reason: RejectReason}`（不产生 `Command`，不产生 `Receipt`）。
- 规则拒绝 → `Receipt::Refused{reason: RefuseReason}`（保持 R0 封闭枚举不变；D-23-14）。

### B.4 排序键与状态机（摘要）

```text
同一 commit_tick 内全序键： (issuer_rank: u32, client_seq: u64, kind_tag: u16)
  issuer_rank: Host/Local=0；Player(peer) 按加入序 1..；Mod=0x8000；Narrative=0xFF00（预留；[本稿推断，待验证]）
  说明：OrderKey(tick, phase, priority, id) 用于模拟内裁决〔R0:C-03/ID-04〕；本键仅用于排序者把同 tick 的意图/命令排成全序，
        不替代 OrderKey。
对端接收状态机：
  Synced ──(HashMismatch / seq 缺口 / prev_seq 不接 / seq 重复不符 / LoadError)──▶ Desynced
  Desynced ──(发 ResyncRequest + 落 .wbd)──▶ Resyncing ──(SnapshotBegin..End + 九步 + mem::swap + Ack + 缓冲重放 + 首次哈希一致)──▶ Synced
  （任意状态收到 epoch != local.epoch 的消息：丢弃，不改状态）
```

---

## C. H01–H19 钩子完整表（载荷 / 顺序 / 预算 / v0）

> 「权限」统一：`RO`＝只读 `&dyn WorldViewRead`；`OB`＝可写 `CommandOutbox`（产出 `Intent`/`CommandDraft`，经 `Adjudicate` 二次校验）；`DATA`＝内容层数据操作（仅 `wb_mod`，不执行第三方代码）；`LOCAL`＝仅客户端本地（UI/渲染，不改世界、不进 `world_hash`）。
> 「顺序键」统一为 `(phase_rank, priority, mod_load_rank, handler_id)`；`priority` 为 Mod 在 `capabilities`/清单声明的 u16（默认 100），`mod_load_rank` 为 `load_order` 下标。`Fuel` 默认 `mods.hook_fuel=2000`（`[本稿推断，待验证]`）。

| ID | 订阅点（事件名） | 触发时机 / 阶段 | 权限 | 载荷（只读） | 顺序补充 | v0 | 级别 | 先例/备注 |
|---|---|---|---|---|---|---:|---|---|
| H01 | `content.pre_register` / `content.post_register` | Register 阶段前/后（启动期） | DATA | `StageCtx { stage: u8, mods: &[ModId] }` | 阶段序 | 是 | Must | Widelands `preload.lua`/`postload.lua`（`lua_root.cc:831-935,943-960`） |
| H02 | `content.finalize` | Finalize 前（只读）/后（事实） | RO + DATA（追加校验项） | `&DataPackDraft`、`diagnostics: &mut Vec<ContentDiagnostic>` | 阶段序 | 是 | Must | 校验前只读；Mod 只能追加校验规则 |
| H03 | `world.gen_stage(stage)` | 17 步生成各阶段（生成期，非 tick） | RO + OB（生成器贡献走确定性 `stream`） | `GenStageCtx { stage: u8, seeds: &StageSeeds }` | stage 序（0–16） | 否 | Should | 加群系/物种投放；`WORLDGEN` 槽 0–15（〔R0:C-02/SYS-0001〕） |
| H04 | `sim.tick_begin(tick)` | 八阶段前（阶段 1 之前；每 tick） | RO + OB（只产出下一 tick 起的命令） | `TickCtx { tick, paused: bool, speed: u8 }` | 每 tick | 是 | Must | 宿主内建/低频；guest 不在每 tick 调用 |
| H05 | `sim.phase_begin(phase)` / `sim.phase_end(phase)` | 每阶段前后（阶段 1–8） | RO + OB（仅串行阶段 1/5/6/7/8；3/4 只读） | `PhaseCtx { phase: Phase }` | 阶段序 | 是 | Must | SS14 `UpdatesAfter/Before` 拓扑显式化（`EntitySystemManager.cs:244`） |
| H06 | `cmd.received(cmd)` | 命令进入 `Phase::Command`（阶段 1） | RO + 拒绝/改写白名单 | `&Command`、`&mut CmdVerdict` | `seq` 升序 | 是 | Must | 排序者与各端可拦截/审计；改写仅白名单字段（`Ping`→拒绝等） |
| H07 | `cmd.applied(cmd, receipt)` | 命令应用后（阶段 1） | RO | `&Command`, `&Receipt` | `seq` 升序 | 是 | Must | 审计/日志/成就；拒绝带 `RefuseReason` |
| H08 | `terrain.pre_change(cell, old)` / `terrain.changed(cell, old, new)` | `WorldMap::edit` 事务前后（阶段 2/6/编辑命令） | RO + OB | `{ cell, old: TerrainView, new: Option<TerrainView> }` | 格序/块序 | 是 | Must | Mindustry `TilePreChange/TileChange`（`Tile.java:240-299,609-705`） |
| H09 | `entity.spawned(key, kind)` / `entity.died(key, cause)` / `entity.removed(key)` | `DeferredOps` 生效后（阶段 6 末/8） | RO + OB | `{ id: PermId, kind: EntityKind, cause: Option<DeathCause> }` | `PermId` 升序 | 是 | Must | 由 `Fact` 派生；`DeathCause` 统一（C-15） |
| H10 | `item.transferred(receipt)` | `custody::transfer` 回执（阶段 6） | RO | `&TransferReceipt`（07 章 `Receipt`） | `op` 升序 | 否 | Should | 物流/任务 Mod |
| H11 | `job.created/claimed/completed/failed(job)` | 工单状态机迁移（阶段 4/6/7） | RO + OB | `{ job_id: JobId, from: JobPhase, to: JobPhase }` | `JobId` 升序 | 否 | Should | 与 07 章一致 |
| H12 | `realm.founded/destroyed/ruler_changed`、`war.declared/ended`、`treaty.signed`、`settlement.founded/abandoned`、`disaster.started/ended` | 阶段 7/8 产生事实时 | RO + OB | `Fact`（`kind`, `subjects`, `place`, `caused_by`） | `(tick, EventId)` | 是 | Must | 全部来自 `Fact`；不另造事件 |
| H13 | `fact.published(fact)` | 阶段 8 事实归档后 | RO | `&Fact` | `EventId` 升序 | 是 | Must | 叙事/UI/回放/成就入口；替代 DFHack 式轮询（`EventManager.cpp:316-460`） |
| H14 | `save.before(world)` / `save.after(bytes)` / `load.after(world)` / `world.unload` | 存读档/卸载边界（阶段 8 `SAVE` 前后） | RO + `ModData` 读写（仅键值） | `SaveCtx { tick, world_id, mod_data: &mut ModDataMap }` | Mod 序 | 是 | Must | `mod_data` 唯一写入口；`world.unload` 清定时器（`Core.cpp:1817-1933`） |
| H15 | `ui.toolbar(tab)` / `ui.panel` / `ui.overlay` / `ui.command_palette` | 客户端 UI 构建/每帧 | LOCAL | `UiCtx { tab, locale, action_id }` | 客户端帧 | 否 | Should | NML 三级布局 + locale 键派生（w06 精华 5）；缺键加载期报错 |
| H16 | `render.overlay(cell)` / `render.sprite_override` | 渲染查询（每帧/每块） | LOCAL | `RenderCtx { cell, zoom_bucket, layer }` | 按块 | 否 | Should | 须缓存 + 预算；Porcupine 覆盖层 5 秒重烘焙（`OverlayMap.cs:253-305`）；pixelfx `FxAct` 仅表现层（M-06） |
| H17 | `net.mod_channel(channel, payload, from_authority)` | 收到 `NetMsg::ModChannel`（仅权威端执行） | RO + OB（权威端）；Follower 只读 | `ModChannelCtx { channel, payload, from_authority }` | 通道序 | 否 | Should | 34 `WbmpApi.cs:23-122`；加 schema/大小/频率上限；`ModChannelRejected` |
| H18 | `narrative.before_task` / `narrative.after_adjudicate` | LLM 任务入队前/裁决后（任务边界） | RO（脱敏/替换模板/审计） | `NarrativeBoundaryCtx { task, locale }` | 任务序 | 否 | Nice | 24 章；只提供内容，不写规则 |
| H19 | `capabilities.query` | 启动/连接握手/工具发现 | RO | `CapQuery { mods: &[ModId] }` → `Vec<Capability>` | — | 是 | Must | 32 的 `capabilities` 思想；H15/11/调试面板/工具自动发现 |

**`HookId` 与 H 编号映射**：主文件 §5.2 的 `HookId` 枚举是内部判别码（27 项），H01–H19 是表级契约编号（19 项）；对外清单/`capabilities`/文档一律写 `"hook:H13"` 形式。映射：H01→`ContentPreRegister/ContentPostRegister`；H02→`ContentFinalize`；H03→`WorldGenStage`；H04→`SimTickBegin`；H05→`SimPhaseBegin/SimPhaseEnd`；H06→`CmdReceived`；H07→`CmdApplied`；H08→`TerrainPreChange/TerrainChanged`；H09→`EntitySpawned/EntityDied/EntityRemoved`；H10→`ItemTransferred`；H11→`JobChanged`；H12→`RealmEvent`；H13→`FactPublished`；H14→`SaveBefore/SaveAfter/LoadAfter/WorldUnload`；H15→`UiBuild`；H16→`RenderQuery`；H17→`ModChannel`；H18→`NarrativeBoundary`；H19→`CapabilitiesQuery`。

**调用骨架（伪代码）**：见主文件 §5.4 `emit()`；补充两点：

```text
- 注册冻结：HookDispatch::freeze() 后 register() 返回 Err(HookFrozen)；热重载 = 新建 HookDispatch + ArcSwap 替换。
- 并行阶段（3/4）：emit() 只遍历权限不含 OB 的处理器；OB 类出箱被丢弃并 debug_assert（防止并行阶段写世界）。
- Fact 限频：ModFault / ModBudgetExceeded / ModChannelRejected / DataHotReloaded 每 Mod 每 tick 最多 1 条；
  写入段 14 facts 且标 #[mp_checksum_excluded]（不进 world_hash，进 file_hash；D-23-15）。
```

---

## D. 补丁操作样例（8 类 `PatchOp` + 继承 + interactions + 来源）

> 以下 RON 为 schema 示意（字段命名以 `wb_data`/20 章最终 schema 为准；RON 启用 `implicit_some`；数值为示意，不发明种子/阈值）。顺序规则：外层 `load_order`（拓扑层 → `mod_id` 字典序）→ 文件路径字典序 → 文件内声明序；`interactions/*.ron` 恒在全部 Mod 的 `patches/*.ron` 之后应用。每步记录 `FieldOrigin { mod_id, file, op_kind, ordinal }`。

### D.1 继承（单父默认 / 多父显式 last-wins / abstract / 延迟）

```ron
// content/species/snow_wolf.ron（Mod: alice.more_beasts）
Species(
    id: "alice.more_beasts:snow_wolf",
    inherit: ["base:species/wolf", "alice.more_beasts:archetype/pack_hunter"], // 后者覆盖前者
    abstract: false,
    name_key: "species.alice.more_beasts.snow_wolf.name",
    tags: ["pack_hunter", "cold_adapted"],       // 列表整体替换（不是合并）
    art: ( palette_series: "snow", … ),
)

// content/species/_abstract.ron（模板/抽象原型：不可实例化，UI 不枚举）
Species(id: "alice.more_beasts:archetype/pack_hunter", abstract: true, tags: ["pack_hunter"], …)

// 前向引用/延迟：子定义出现在父之前仍可解析
Species(id: "alice.more_beasts:ice_bear", inherit: "alice.more_beasts:archetype/pack_hunter", …)
```

语义要点：① 多父按声明顺序合并、后者覆盖前者；② 列表字段整体替换，要追加必须写 `Append`；③ `abstract: true` 不可实例化；④ 未知基进 `deferred` 队列，最多重试 N 轮到稳定或判环；⑤ 父/子同字段冲突不报错（last-wins）但记 `FieldOrigin`；环 → 报环路径。

### D.2 `PatchList` 与 8 类操作

```ron
// patches/*.ron（每个文件一个有序 PatchList）
PatchList(
    version: 1,
    ops: [
        // 1) Replace：整字段替换（含数组；默认禁跨类型）
        Replace(target: "base:species/wolf", path: "diet", value: [Prey("boar"), Prey("deer")]),

        // 2) Merge：结构字段递归合并（同名字段后者胜；字段必须存在于目标 schema）
        Merge(target: "base:species/wolf", fields: ( moves: ( walk: 1600 ), speed_q: 1800 )),

        // 3) Append / Prepend：数组尾/头追加（按主键 id 或全等去重；标量报错）
        Append(target: "base:species/wolf", path: "tags", value: ["pack_hunter"]),
        Prepend(target: "base:species/wolf", path: "tags", value: ["canid"]),

        // 4) Remove：删除数组中匹配项（match 按主键/全等）；RemoveList 清整表
        Remove(target: "base:species/wolf", path: "relations", match: ( kind: "FearIfArmed" )),
        RemoveList(target: "base:species/wolf", path: "relations", when_kind: "FearIfArmed"),

        // 5) Relative：数值相对修改，固定顺序 (base + add) * mul
        Relative(target: "base:species/wolf", fields: (
            moves: ( walk: ( add: 0, mul: 1200 ) ),      // ×1.2（Q12 示意）
            body:  ( mass_kg: ( add: 5, mul: 1000 ) ),   // (m + 5) × 1.0
        )),

        // 6) When：条件补丁（加载期求值；结果进 data_hash）
        When(
            cond: HasMod("bob.seasons"),
            then: Box(Merge(target: "base:species/wolf", fields: ( moves: ( walk: 1700 ) ))),
        ),
        When(
            cond: GameVersion("^0.1"),
            then: Box(Append(target: "base:species/wolf", path: "tags", value: ["core_0_1"])),
        ),

        // 7) New：新增定义（顶级 `Species(...)` / `Item(...)` 等；命名空间强制 mod_id:local）
        //    —— 不作为 PatchOp 出现，由 content/ 下的顶级定义完成；此处仅示意目标 ID 形态
        // New(target: "alice.more_beasts:snow_wolf", …)

        // 8) Replace + convert（仅显式允许时做类型转换；默认禁止）
        // Replace(target: "base:biomes/tundra", path: "color", value: "#e8f4ff", convert: true)
    ],
)
```

`When` 条件集合（闭集）：`HasMod(ModId)`、`CapabilityExists(CapabilityId)`、`FieldEq(path, value)`、`GameVersion(RangeExpr)`。`When` 的嵌套用 `Box` 表示递归。

### D.3 `interactions/*.ron`（跨 Mod 交互补丁，最后应用）

```ron
// mods/carol.biome_bridge/interactions/bob_seasons_wolf.ron
PatchList(
    version: 1,
    ops: [
        // 仅当 bob.seasons 存在时，给 alice 的 wolf 增加冬季行为标签
        When(
            cond: All([HasMod("bob.seasons"), HasMod("alice.more_beasts")]),
            then: Box(Append(target: "alice.more_beasts:snow_wolf", path: "tags", value: ["winter_coat"])),
        ),
    ],
)
```

执行顺序：所有 Mod 的 `patches/*.ron` → 所有 Mod 的 `interactions/*.ron`（同层内仍按 `load_order` → 路径 → 声明序）。因此交互补丁恒为最后写者，不依赖 Mod 排序。

### D.4 来源追踪示例（`origin_of`）

| 字段最终值 | 来源链（按应用顺序） | `origin_of("species","base:species/wolf","moves.walk")` 返回 |
|---|---|---|
| 1700 | `base` 1200 → `alice.more_beasts/patches/wolf_fix.ron` `Merge(walk=1600)` → `Relative(×1200)` 得 1920? 否——注意顺序：Merge 在前、Relative 在后，故 1600×1.2=1920，再被 `When(HasMod bob.seasons)` 的 Merge(1700) 覆盖 | 最后写者：`{ mod_id: "alice.more_beasts", file: "patches/wolf_fix.ron", op_kind: Merge, ordinal: 3 }`（本例示意；实际值以应用顺序计算） |

> 说明：上表示意“后写者胜 + 来源可查”；实际数值须由 `wb_data` 的定点规则计算，不在文档中写死。

---

## E. `net-loopback`、desync 注入与协议时序（用例全表）

### E.1 `wb_headless net-loopback` 夹具（进程内双实例）

```sh
cargo run -p wb_headless -- net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt
# 可选：--record rec/mp.nwrp  --verify  --inject delay=0..300ms,reorder --inject desync=peer1@tick=5000
#       --cutover-at 4000（在指定 tick 触发失步端快照 cut-over） --sync-hash-every 50 --keyframe-every 400
```

- **Harness 设计**：同一进程内跑 `peers` 个 `wb_sim::World` 实例（同 seed/data_hash/rule_hash）+ 一个进程内 `Transport`（`Lane::{Control, Snapshot, State}` 内存队列）；排序者逻辑跑在 host 实例侧；所有 `NetMsg` 编码为 `WBN1` 字节后再解码（不走 JSON 旁路）。
- **命令脚本格式**（文本，每行一条；与 12 §10.1 命令一致）：`<tick> <peer> <op>`，例如：
  ```text
  100 peer0 Power(id=rain, x=512, y=512, radius=20, strength=500)
  200 peer1 Power(id=fire, x=520, y=510, radius=8, strength=300)
  2000 * Pause
  2010 * Speed(2)
  2050 * Step(1)
  4000 peer0 ResyncRequest
  ```
- **注入器**：`--inject delay=<min>..<max>ms`（对 Control lane 消息随机延迟）、`--inject reorder`（可控乱序）、`--inject desync=peerN@tick=T`（在指定 peer 的模拟状态改一个计数/替换一个 RNG 调用，制造分叉）、`--inject kill=peerN@tick=T,down=5s`（断线/重连）、`--inject badbytes=...`（越界/超大/重复 chunk）、`--inject mixed_mods=...`（内容握手差异）。
- **断言接口**：每 50 tick 比对各端 `StateHash`（`HashReport.sync_hash`；轻量增量，≠ `world_hash`；M-08-2）；每 400 tick（或脚本触发的关键帧）比对 `world_hash`+`PartsHash`（`HashReport.keyframe`）；与单机同 seed+脚本的 `wb_headless replay` 的关键帧/终态 `world_hash` 比对；比对结束时 `Ack` 计数、`.wbd` 文件存在性、`Resync` 次数（应仅失步端 1 次、其他端 0 次）。

### E.2 协议时序（cut-over，含错误分支）

```text
client                                         host(sequencer)
  |-- Hello{proto=1, build_hash, platform, content_hash, rule_hash, mods, player} ----------->|
  |<-- Reject{ContentMismatch{missing,extra,hash_diff}} ----------------|  （分支 A：握手不一致 → 不进世界）
  |<-- Welcome{peer, role, epoch=E, tick=T, world_hash, command_delay=2, sync_hash_every=50, keyframe_every=400, max_snapshot_bytes, reconnect_timeout_s} --|
  |    （此时 client 进入 Synced 之前的等待态；若 host 已在跑，直接触发快照）
  |<-- SnapshotBegin{tid=7, epoch=E, tick=T, seq=S, total_bytes, blake3, chunk_count=K} --|  （Lane::Control）
  |<-- SnapshotChunk{tid=7, idx=0..K-1} ----------------------------------------------|  （Lane::Snapshot，≤2/tick）
  |    host 期间照常广播 CommandBatch{head.epoch=E, commit_tick>T, …} -----------------|
  |       client: awaiting_snapshot=true → 只 push 进 buffer（≤50,000 条 `[参考 34/待实测]`；超时按档 30/30/90/180 s）
  |<-- SnapshotEnd{tid=7} --------------------------------------------------------------|
  |    client: 校验 total_bytes ≤ net.max_snapshot_bytes（按档 2/8/32/64 MiB）、chunk_count 一致、blake3 一致
  |            → wb_save::load（九步）到临时 World → 全部通过才 mem::swap（失败：不 swap，发 ResyncRequest）
  |-- Ack{tid=7, tick=T, seq=S} -------------------------------------------------->|
  |    client: 按 commit_tick 顺序重放 buffer（丢弃 ≤T；seq 必须连续）；host 开始把该 peer 纳入哈希报告
  |<-- HashReport{tick=T+50, sync_hash: StateHash, keyframe: None} ----------------|
  |<-- HashReport{tick=T+400, sync_hash: StateHash, keyframe: Some(world_hash, parts)} --|
  |    client: 首次比对一致 → Synced
```

```text
错误分支：
  (a) 快照期间 buffer 溢出（>50,000 条 `[参考 34/待实测]`）或超时（按档 30/30/90/180 s）：client 丢弃旧 buffer，发 ResyncRequest，重新 Begin。
  (b) SnapshotEnd 的 blake3 不符 / chunk idx 越界或重复：client 丢弃整次传输，发 ResyncRequest（不写临时 World）。
  (c) 读档失败（LoadError）：client 不 swap、保留原世界与原档，发 ResyncRequest；坏档进 saves/quarantine/。
  (d) 重放后首个 `StateHash` 仍不一致：进入 Desynced，落 `.wbd`（含取证用 `world_hash`/`PartsHash`），再 ResyncRequest（防止无限循环：max 3 次后 Bye/人工处理）。
  (f) 门控失败：`build_hash`/平台不匹配且无 `DetL2` 资格、`data_hash`/`rule_hash` 不一致 → `Reject`；Mod 不一致/非确定房间 → `SetAuthority{AuthoritativeHost/StateSync}` 自动回退（〔R0:C-03/NET-01〕①⑤）。
  (e) 收到 epoch != local.epoch：丢弃该消息（Epoch 门控）；旧 epoch 的 CommandBatch/Intent 不改世界。
```

**cut-over 状态机（客户端）**：

```text
Idle ──Welcome──▶ AwaitSnapshot{tid} ──SnapshotEnd+校验+九步+swap──▶ Replaying{tid} ──buffer 清空+首次哈希一致──▶ Synced
                     │ 失败/溢出/超时                                               │ 重放后哈希仍不符
                     ▼                                                              ▼
              RequestResync（回 AwaitSnapshot）                               Desynced ──ResyncRequest──▶ AwaitSnapshot
```

### E.3 `.wbd` 证据包目录（消费 12 §10.3，本章加联机字段）

```text
saves/desync/desync-<world_id>-<tick>.zip
  meta.json            # world_id, seed, rule_hash, content_hash, build_hash, tick, phase, part, entity,
                       # a_hash, b_hash, proto, epoch, local_peer, seq, host_peer, sync_hash_every, keyframe_every
                       # 另含取证快照：state_hash_sync、world_hash_a/b、parts_a/b（12 §10.3）
  a.state / b.state    # wb_save 格式（全量或分歧实体邻域，按开关）
  sync_ring.jsonl      # 最近 64 tick：(tick, cmd_seqs[], fact_digest)
  commands.bin         # 两 tick 间 CommandBatch 原文（WBN1 编码）
  hash_reports.jsonl   # 收到的 HashReport（sync_hash/keyframe）与 HashMismatch 序列
  perf.json            # 各 phase/钩子/快照传输计时（仅诊断）
```

离线复现：`wb_headless replay --verify <file>.nwrp --diff`（单机 NWRP）或 `wb_headless replay --compare a.state b.state`（双状态对拍）；`.wbd` 中 `commands.bin` 可转为 `ReplayFile` 记录喂入 `verify_replay`（12 §10.2）。

### E.4 网络测试全表 `MP-T01…MP-T24`（前提/步骤/断言/自动化）

| ID | 类 | 前提/步骤 | 断言 | 自动化命令（示意） | CI(P2) |
|---|---|---|---|---|---|
| MP-T01 | 正 | `net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt`（脚本含 Power/Pause/Speed/Step） | 两端每 50 tick `StateHash` 相同（`HashReport.sync_hash`）；每 400 tick/脚本触发关键帧 `world_hash`+`PartsHash` 相同；与 `wb_headless replay --seed 3271 --ticks 10000`（同脚本转 NWRP）的关键帧/终态 `world_hash` 相同；`net_two_instance_equal` | `wb_headless net-loopback …` + `replay --verify` | 是 |
| MP-T02 | 正 | `--inject delay=0..300ms,reorder` 跑 10,000 tick | 排序后命令序列一致（按 `(commit_tick, issuer_rank, client_seq, kind_tag)`）；无重复执行；最终哈希一致 | 同上 | 否 |
| MP-T03 | 正 | 运行至 3000 tick 时 `--inject kill=peer1@3000,down=5s` 再重连 | 重连走 cut-over + 缓冲重放；从 `snap.tick` 起哈希一致；无重复/丢失命令；`Ack` 后纳入哈希报告 | 同上 | 是 |
| MP-T04 | 边界 | `--peers 2 --world 1024 --persons 2000`，世界跑 10,000 tick 并铺 5,000 物品后 `--join-at 10000 peer1`（1024² 默认档 `max_snapshot_bytes=8 MiB`/超时 30 s） | 快照必含五项（`clock_rng_root`/`chunks_state`/暖层与元素层稀疏位图/`ScheduledOp`/`mod_data`）；九步全过；`save_load_hash_equiv`（恢复后 `world_hash` 与主机一致）；`Ack` 后纳入哈希报告；加入耗时 <10 s @10 MiB LAN `[待验证]`；记录 `snapshot_bytes`/`snapshot_ms` | 同上 | 否 |
| MP-T05 | 边界 | 快照传输期间持续 `Power`/`Pause`/`Speed`（脚本在 `SnapshotBegin` tick 后注入） | 无丢失/乱序；`commit_tick <= snap.tick` 命令丢弃不重放；`>` 的命令按序重放；哈希一致 | 同上 | 是 |
| MP-T06 | 反 | `--inject desync=peer1@5000`（改计数/换 RNG 流） | ≤50 tick 检出（`StateHash` 不一致 → `HashMismatch{kind: Sync}`）；peer1 落 `.wbd`（含 tick/StateHash/首差异部位与取证 `world_hash`/`PartsHash`）；仅 peer1 重同步（`Resync` 计数=1，peer0=0）；peer0 继续；`.wbd` 可离线复现 | 同上 + `replay --compare` | 是 |
| MP-T07 | 反 | 发送 `epoch=E-1` 的 `CommandBatch`/`Intent`（注入器） | 被丢弃/`RejectIntent{StaleEpoch}`；世界哈希不变 | 同上 | 是 |
| MP-T08 | 反 | peer1 脚本发 `Pause`/`Speed`/`Step` | `RejectIntent{NotSequencer}`；世界不变 | 同上 | 否 |
| MP-T09 | 反 | 注入重复 `client_seq`（同 peer 同 seq 两条不同 op） | 只执行第一条；第二条被去重；回执/日志无第二条命令 | 同上 | 否 |
| MP-T10 | 边界 | 100× 倍速、6 peers、`--inject slow=peer3`（限 CPU） | peer3 `FlowControl{backlog_ticks}` 上升 → 主机 `elastic` 降速或 `max_lag_ticks=10` 暂停等齐；无哈希分歧；恢复后追上 | 同上 | 否 |
| MP-T11 | 反 | peer1 少一个 Mod / 多一个 Mod / 版本不同 | `Reject{ContentMismatch{missing,extra,hash_diff}}` 列明差异；peer1 不进入世界；`content_mismatch_rejected` | 同上 | 是 |
| MP-T12 | 边界 | `--allow-host-migration`，host 在 6000 tick 退出 | 剩余端选出新排序者；`epoch+1`（继承 `applied_epoch+1`）；`seq` 续接；各端哈希一致（P3 默认关） | 同上 | 否 |
| MP-T13 | 正 | `--record rec/mp.nwrp` 录 3000 tick 后退出；`wb_headless replay --verify rec/mp.nwrp --strict` | 末尾/检查点 `world_hash` 与实机一致；周期 `StateHash` 一致；`Speed`/`Pause` 仅观众节奏 | `replay --verify` | 是 |
| MP-T14 | 反 | 注入 `total_bytes=2^40`、超长 payload（>256 KiB 非分块）、超频 Intent（>20/s） | 被 `TooLarge`/`RateLimited`/`InvalidPayload` 拒绝；不预分配；不崩溃；日志限频 | 同上 | 否 |
| MP-T15 | 反 | 快照传至一半 `--inject kill=peer1`（或 `--inject corrupt=chunk`）后重连 | 接收端不 swap 半成品；原世界保留；重连重新快照；`LoadError`/blake3 失败走错误分支 (b)(c) | 同上 | 否 |
| MP-T16 | 反 | 含非确定性脚本 Mod 的房间加入 strict 房 | 按〔R0:C-03/NET-01〕门控⑤自动回退 `AuthoritativeHost/StateSync`（`SetAuthority`；回退未实现时拒绝加入并给可读原因；`mod_policy=strict` 可拒绝）（`[未运行 · deferred]`） | 同上 | 否 |
| MP-T17 | 边界 | 两端 `data_hash/rule_hash` 同但 `content_hash` 不同（仅展示 Mod）；`net.mod_policy=display_only` | 允许并记录差异（段 1 meta/段 17 `ModPin.mode`）；strict 下拒绝 | 同上 | 否 |
| MP-T18 | 正 | 注入 `ResyncRequest`/`Handover`（`invalidate` 触发） | 在途命令清空、`epoch+1`、插值重置、`Fact::CommandsInvalidated{reason}`；之后哈希一致 | 同上 | 是 |
| MP-T19 | 正 | 同 `commit_tick` 构造多 peer 命令（同 `issuer_rank` 不同 `client_seq`，不同 `kind_tag`） | 3 次独立运行排序结果一致；排序键全序 | 同上 | 否 |
| MP-T20 | 反 | 注入 `seq` 缺口（丢一条 CommandBatch）或 `prev_seq` 不接 | 接收端不应用该 tick 之后批次，进入 `Desynced` 发 `ResyncRequest`；不静默跳过 | 同上 | 否 |
| MP-T21 | 边界 | 快照期间持续发命令直到 buffer >`net.snapshot_buffer_max=50_000`（`[参考 34/待实测]`）或等待超过 `net.reconnect_timeout_s`（按档 30/30/90/180 s） | 丢弃旧缓冲并重新 `ResyncRequest`；内存不无限增长 | 同上 | 否 |
| MP-T22 | 边界 | 注入 `chunk_count` 不符 / `chunk idx` 越界或重复 / `SnapshotEnd.blake3` 不符 | 整次传输被拒绝重试；不进入加载；不 swap | 同上 | 否 |
| MP-T23 | 正 | 同命令流配不同 `Speed/Pause` 序列 | `world_hash` 不变（12 D10 `speed_invariance` 联机侧） | 同上 | 否 |
| MP-T24 | 正 | `net-loopback --peers 1`（单 peer，`is_solo` 路径）与单机 `replay` 同命令流 | 哈希/命令日志一致（同一 `step_world`）；`Local` 与 `Player(host)` 转换不改状态 | 同上 | 否 |

---

## F. Overlay 场景（5 个；预期结果与 `data_hash` 步骤）

> 场景全部用 `wb_data validate --mods mods/`（或 `wb_headless --validate-mods`）在加载期验证；`data_hash` 计算步骤按主文件 §3.4 的公式。以下 mod_id/文件名为虚构示例。

### 场景 A：继承 + Merge + Relative（正）

- **Mod**：`base`（官方 wolf）；`alice.more_beasts`（依赖 `base.core`）定义 `snow_wolf` 继承 `base:species/wolf`，`patches/wolf_fix.ron` 对 `base:species/wolf` 做 `Merge(moves.walk=1600)` 与 `Relative(moves.walk ×1.2)`。
- **预期**：`base:species/wolf.moves.walk = 1920`（`Merge` 1600 → `Relative` ×1.2）；`alice.more_beasts:snow_wolf` 未显式覆盖 `moves.walk`，继承展开在 `Patch` 之后、`Finalize` 前按父链求值，故读到 `base:species/wolf` 的补丁后最终值 **1920**。`FieldOrigin` 对子字段记录完整链（`base → 父补丁 → 子 Inherited`）。
- **实现约定**：`Load` 只建 `inherit` 链、处理 `deferred` 与环检测，不立即拷贝字段；`Inherited(parent_id, field)` 延迟绑定到父的补丁后最终值，`Finalize` 前按 `(topo_layer, id)` 拓扑解析（避免“先拷贝后补丁父”导致子读旧值）；两跑确定。测试 MOD-T01 覆盖“Patch 父 → 子读到 1920”。
- **`data_hash`**：两跑同字节 → 相同；改动 `alice` 任一字节 → 变。

### 场景 B：两 Mod 改同一字段（边界：补丁冲突与来源）

- **Mod**：`bob.tweaks`（无依赖）`patches/wolf.ron` 改 `base:species/wolf.moves.walk = 1500`；`alice.more_beasts`（`load_after: ["bob.tweaks"]`，且按 `mod_id` 字典序 `alice` < `bob`）`patches/wolf_fix.ron` 改 1600。
- **排序**：`load_after` 表达同层偏序；Kahn 同层按 `mod_id` 字典序取最小可入队者。`alice.more_beasts` 声明 `load_after: ["bob.tweaks"]`，故同层顺序为 `bob.tweaks`（1500）→ `alice.more_beasts`（1600）；`load_order` 显式体现并进 `data_hash`。
- **预期**：最终 `moves.walk = 1600`（`alice` 后写）；`origin_of = { mod_id: "alice.more_beasts", file: "patches/wolf_fix.ron", op_kind: Merge, ordinal }`；两跑一致；把 `alice` 的补丁 `Remove` 掉后 `origin_of` 回到 `bob.tweaks`。
- **测试**：MOD-T19。

### 场景 C：`When` 条件补丁与 `data_hash`（正/边界）

- **Mod**：`alice.more_beasts` 的 `When(HasMod("bob.seasons"), then: Merge(moves.walk=1700))`。
- **预期**：仅启用 `alice`（无 `bob.seasons`）→ 字段 1600，`data_hash = H1`；同时启用 `bob.seasons` → 字段 1700，`data_hash = H2 ≠ H1`（条件求值结果进 overlay_meta）；`bob.seasons` 未安装时 `When` 不报错（条件假）；`HasMod` 指向的 Mod 被禁用时同样为假并记录。
- **测试**：MOD-T22。

### 场景 D：`interactions` 最后应用（正）

- **Mod**：`bob.seasons` 的 `patches/wolf.ron` 设 1500；`alice.more_beasts` 的 `patches/wolf_fix.ron` 设 1600；`carol.bridge` 的 `interactions/all.ron` 设 1800（依赖 `bob.seasons`/`alice.more_beasts` 或仅 `When All([HasMod(...)])`）。
- **预期**：无论 `carol.bridge` 的 `load_order` 是否在其他 Mod 之前/之后，`interactions` 恒在全部 `patches` 之后 → 最终 1800；`origin_of` 指向 `carol.bridge/interactions/all.ron`。
- **测试**：MOD-T21。

### 场景 E：严格模式失败与事务回滚（反）

- **Mod**：`dave.broken` 含未知字段 `moves.walkk`、`inherit` 环或依赖缺失。
- **预期**：`bob.tweaks` 先启用成功；`dave.broken` 启用时 `EnableError`（或 Finalize 错误 `(mod_id, file, path)`），启用集合回滚为 `{bob.tweaks}` 不变；`--mods.lax` 下仅警告但标记“不可进严格房”；任何半成品原型不注册。
- **测试**：MOD-T03/04/05/28/29。

### 场景 F：`SafeFields` 热重载 + 多人（边界）

- **前提**：`alice.more_beasts` 的某描述文本/图标路径字段标记 `#[hot]`。
- **步骤**：单机热重载 → `ArcSwap<DataPack>` 换包，`DataRevision += 1`，`Fact::DataHotReloaded{hash}`，AI 观察缓存/UI 缓存失效；联机房间：排序者广播新 `content_hash`，未同步 peer 被要求刷新或踢出；回放中热重载视为 `ExternalInput{kind: Patch}`（24 章）或禁用。
- **预期**：默认 `NewWorldOnly` 档对进行中世界拒绝并提示；`SafeFields` 仅白名单字段生效；非白名单字段变动触发 `RestartRequired`。
- **测试**：MOD-T06/23。

---

## G. 配置项全表与兼容表

### G.1 `NetConfig` / `ModConfig` / `HookConfig`

（主文件 §7.4 已给主表；此处只补**完整默认值/来源戳/变更影响**列，便于 R2 核对“新数字有戳”。）

| 键 | 默认 | 范围 | 来源戳 | 变更影响 |
|---|---|---|---|---|
| `net.enabled` | `false` | bool | `[本稿推断，待验证]`（P0–P1 恒 false；P2 启用） | 开启后进入联机分支 |
| `net.transport` | `loopback` | loopback/udp/quic/tcp | `[待验证]`（O-23-01） | 传输实现切换 |
| `net.bind`/`net.port` | `0.0.0.0:40441` | — | `[本稿推断，待验证]`（对齐 34 默认端口习惯） | 网络配置 |
| `net.max_peers` | `8` | 2–16 | `[本稿推断，待验证]`（R-MM §2.11） | 房间规模 |
| `net.command_delay_ticks`（D） | `2` | 1–4 | `【代码事实】[依据: 〔R0:C-03/NET-01〕（D-04r）：可配 1–4、默认 2]` | 命令延迟/手感 |
| `net.sync_hash_every_ticks` | `50` | 10–600（默认 50） | `【代码事实】[依据: 〔R0:C-02/SYS-0086〕HASH 周期 50；〔R0:C-03/NET-01〕③；C-04/GATE-03]` | `StateHash` 周期（失步检出时延） |
| `net.keyframe_hash_every_ticks` | `400` | 100–4000 | `【代码事实】[依据: SHARED_CONTEXT §11 M-08-2（默认每 400 tick 或命令驱动）；范围为设计默认]` | 全图 `world_hash` 关键帧周期（**禁止 50 tick 全图**） |
| `net.hash_each_batch` | `false` | bool | `[本稿推断，待验证]`（仅对轻量 `StateHash`；不做全图 `world_hash`） | CPU/带宽 |
| `net.max_lag_ticks` | `10` | 2–60 | `[本稿推断，待验证]`（R-MM §2.11） | 流控暂停阈值 |
| `net.elastic` | `true` | bool | `[本稿推断，待验证]`（Widelands `NetworkTime` 对照） | 追赶策略 |
| `net.snapshot_chunk_bytes` | `49152`（48 KiB） | 固定口径 | `【代码事实】[依据: 〔R0:C-03/NET-01〕（分块 48 KiB、每 tick ≤2 块＝960 KiB/s@10 Hz）；34 `NetProtocol.cs:25-35` 同值]` | 快照传输分块 |
| `net.snapshot_chunks_per_tick` | `2` | 1–2 | `【代码事实】[依据: 〔R0:C-03/NET-01〕]` | 重连时长 |
| `net.snapshot_buffer_max` | `50000` | 1000–200000 | `[参考 34/待实测]`（非冻结；按 10 Hz、2–8 人、命令率重算；R0 NET-01 明示） | 内存峰值/溢出重试 |
| `net.max_snapshot_bytes` | 按档 `2097152`/`8388608`/`33554432`/`67108864` | 512²/1024²/2048²/压力档（2/8/32/64 MiB） | `【代码事实】[依据: 〔R0:C-03/NET-01〕；与 C-04/MEM-06 对齐；**不再使用 512 MiB 总上限**]` | 接收上限 |
| `net.reconnect_timeout_s` | 按档 `30`/`30`/`90`/`180` s | 512²/1024²/2048²/压力档 | `【代码事实】[依据: 〔R0:C-03/NET-01〕]` | 快照/重连超时 |
| `net.max_cmds_per_sec` | `20` | 1–200 | `[本稿推断，待验证]` | 限速 |
| `net.max_cmd_bytes` | `4096` | 64–65536 | `[本稿推断，待验证]` | payload 上限 |
| `net.max_net_msg_bytes` | `262144` | — | `[本稿推断，待验证]` | 单帧消息上限 |
| `net.pause_on_desync` | `false` | bool | `【代码事实】[依据: R-MM §2.4/§2.11；专题 14 K3]` | 取证模式 |
| `net.allow_host_migration` | `false` | bool | `【代码事实】[依据: R-MM §2.11]` | P3 迁移 |
| `net.mod_policy` | `strict` | strict/display_only | `【代码事实】[依据: R-MM §2.11]` | 握手严格度 |
| `net.interest_mode` | `none` | none/view | `【代码事实】[依据: R-MM §2.11]` | 仅状态同步备选 |
| `net.wire_format` | `wb_bin_v1`（WBN1） | — | `【代码事实】[依据: R-MM §2.7]` | 线协议 |
| `mods.dir` | `mods/` | path | `[本稿推断，待验证]` | 目录 |
| `mods.enabled` | `[]` | ModId 列表 | `【代码事实】[依据: R-MM §3.7]`（新安装默认不启用） | 启用集合 |
| `mods.strict_validation` | `true` | bool | `【代码事实】[依据: R-MM §3.7；专题 13 F2]` | 校验门禁 |
| `mods.order_override` | `[]` | ModId 列表 | `【代码事实】[依据: R-MM §3.7]` | 同层顺序 |
| `mods.hot_reload` | `new_world_only` | off/new_world_only/safe_fields | `【代码事实】[依据: R-MM §3.7；专题 13 F4]` | 热重载 |
| `mods.allow_scripts` | `false` | bool | `【代码事实】[依据: R-MM §3.7]`（P0–P2 恒 false） | 仅重访后 |
| `mods.hook_fuel` | `2000` | 100–100000 | `[本稿推断，待验证]` | 钩子预算 |
| `mods.view_rows_per_call` | `64` | 1–1024 | `[本稿推断，待验证]` | 只读视图分页 |
| `mods.max_data_bytes` | `67108864` | — | `[本稿推断，待验证]`（R-MM §3.7） | `mod_data` 上限 |
| `mods.max_files` | `4096` | — | `[本稿推断，待验证]` | IO 上限 |
| `mods.trust_policy` | `ask` | ask/official_only/any | `【代码事实】[依据: R-MM §3.7]` | 首次启用 |
| `mods.lang_fallback` | `zh-CN` | locale | `【代码事实】[依据: R-MM §3.7]` | 缺键回退 |
| `mods.script_fuel_per_tick` | `100000` | — | `[本稿推断，待验证]`（deferred 草案，不生效） | 仅重访后 |
| `mods.script_memory_mib` | `16` | — | `[本稿推断，待验证]`（deferred 草案，不生效） | 仅重访后 |

### G.2 `WB_API_VERSION` 兼容表（Mod 清单 `api_version` 对照）

| `WB_API_VERSION` | 变更 | 兼容性 | 说明 |
|---|---|---|---|
| 1.0（起点） | `Command{seq,commit_tick,issuer,kind}`、`CommandBatch`、`HookHost`/`HookId`/H01–H19、`WorldView`、`Observation`/`Intent`、`ModManifest`/`PatchOp`/`ModData`（本章草案） | 新类型按 minor 加法 | 若 R0 后续升版，按 R0 行号对齐 |
| 1.x（加法） | 新增 `HookId` 项、`RejectReason` 变体、`PatchOp` 变体、`ModManifest` 字段 | minor 兼容（旧 Mod 忽略新字段；严格模式未读字段审计对官方字段放行） | 必须升 `WB_API_VERSION` minor |
| 2.0（破坏） | 删除/改义公共字段、`CommandKind` 判别码重排、`HookId` 语义变更 | **不允许**：必须升 major 并在本章登记 Mod 兼容表 | `wb_api` 版本规则（R0 §3.2） |

> 注意：R0 是四表唯一权威；上表只是“若新增类型”的流程示意，本章不预先冻结 `WB_API_VERSION=1.0` 的最终字段集（交 02/R0 统一登记，O-23-09）。

### G.3 `config.ron` 片段（示意）

```ron
// config.ron（玩家/服务器配置；[net.*] 默认关闭）
NetConfig( enabled: false, transport: "loopback", bind: "0.0.0.0:40441", max_peers: 8,
           command_delay_ticks: 2, sync_hash_every_ticks: 50, keyframe_hash_every_ticks: 400,
           hash_each_batch: false, max_lag_ticks: 10, elastic: true, snapshot_chunk_bytes: 49152,
           snapshot_chunks_per_tick: 2, snapshot_buffer_max: 50000, /* [参考 34/待实测] */
           max_snapshot_bytes: 8388608, reconnect_timeout_s: 30, /* 按档 2/8/32/64 MiB、30/30/90/180 s（R0 NET-01） */
           max_cmds_per_sec: 20, max_cmd_bytes: 4096,
           max_net_msg_bytes: 262144, pause_on_desync: false, allow_host_migration: false,
           mod_policy: "strict", interest_mode: "none", wire_format: "wb_bin_v1" )
ModConfig( dir: "mods/", enabled: [], strict_validation: true, order_override: [],
           hot_reload: "new_world_only", allow_scripts: false, hook_fuel: 2000,
           view_rows_per_call: 64, max_data_bytes: 67108864, max_files: 4096,
           trust_policy: "ask", lang_fallback: "zh-CN" )
```

---

## H. Mod / 钩子测试完整表

### H.1 `MOD-T01…MOD-T32`（完整列：前提/步骤/预期/自动化）

| ID | 类 | 前提/步骤 | 预期/断言 | 自动化 |
|---|---|---|---|---|
| MOD-T01 | 正 | base + `bob.tweaks` + `alice.more_beasts`（A 依赖 B；inherit+Merge+Relative） | 加载序 B→A（拓扑）；字段符合 `(base+add)×mul`；`data_hash` 稳定；两跑一致 | `wb_data validate --mods`；overlay 单测 `overlay_deterministic` |
| MOD-T02 | 正 | `inherit` 指向尚未加载/声明在后的 ID | 进 `deferred` 后解析成功；不因声明顺序失败 | 单测 `deferred_forward_ref` |
| MOD-T03 | 反 | 继承环 / 依赖环 / `incompatible_with` | 报错带环路径/冲突列表；已启用集合回滚不变 | 单测 `cycle_and_rollback` |
| MOD-T04 | 反 | 补丁路径不存在/类型不符（整数→数组）/删除不存在项 | 严格：前两类报错、删除不存在项仅警告；`--mods.lax` 全部降级警告并跳过；不崩溃 | 单测 `patch_errors` |
| MOD-T05 | 反 | 未读字段/拼写错误字段（如 `walkk`） | Finalize 报告 `(mod_id, file, path, 期望/实际)`；严格模式失败 | 单测 `unread_field_audit` |
| MOD-T06 | 边界 | 进行中世界热重载（NewWorldOnly 默认 / SafeFields / RestartRequired） | 默认拒绝并提示“仅新世界生效”；SafeFields 仅白名单 + `Fact::DataHotReloaded` + `DataRevision+1`；schema/增删定义/字节码 → RestartRequired | 单测 `hot_reload_tiers` |
| MOD-T07 | 正 | 加载含未知命名空间 `mod_data` 的存档 | 未知数据原样保留；再保存逐字节不丢 | 存档往返测试 `unknown_mod_data_roundtrip` |
| MOD-T08 | 正 | 双实例加载同一 Mod 集合（含依赖闭包） | `content_hash` 相同；缺/多一个 Mod → `Reject{ContentMismatch}`（与 MP-T11 共用 `content_mismatch_rejected`） | 双实例测试 |
| MOD-T09 | 反 | 钩子 panic / 超 `Fuel` | `Fact::ModFault`/`ModBudgetExceeded`（每 Mod 每 tick ≤1 条）；其余处理器与 tick 正常；`world_hash` 不因诊断事实变化（D-23-15） | `hk_fault_isolated`；哈希断言 |
| MOD-T10 | 正 | 同优先级两 Mod 处理器 | 按 `mod_load_rank, handler_id` 稳定；多次运行一致 | `hook_order_deterministic` |
| MOD-T11 | 反 | 脚本 Mod 尝试读文件/网络/取墙钟 | 编译期无此 import；运行期被拒；加载失败给可读原因（`[未运行 · deferred]`） | 待重访后 |
| MOD-T12 | 反 | 脚本 Mod 输出意图顺序打乱 | 宿主 `OrderKey` 排序；`world_hash` 与顺序无关（`[未运行 · deferred]`） | 待重访后 |
| MOD-T13 | 反 | 两个脚本 Mod 带 WASM 回放同一日志 | `rule_hash` 含两模块哈希；回放哈希一致（`[未运行 · deferred]`） | 待重访后 |
| MOD-T14 | 反 | `api_version` 不匹配 / 模块哈希变化 | 拒绝加载并报版本；哈希变化要求重新握手/重同步（脚本部分 `[未运行 · deferred]`） | 清单加载测试 |
| MOD-T15 | 反 | 调试桥：路径穿越 `..`、>256 MiB 存档、符号链接、慢读 | 路径沙箱/限量读拒绝；主线程不阻塞；返回可重试/参数错误区分（仅 debug 构建） | `debug_bridge_bounds` |
| MOD-T16 | 正 | 新安装 Mod 默认状态 | 禁用；首次启用弹安全提示（`trust=Unverified` 确认） | 启用计划测试 |
| MOD-T17 | 正 | Finalize 未读字段审计报告 | 报告含 `(mod_id, file, path, 期望/实际)`；不静默忽略；与 02 §7 的 `validate()` 合并 | `unread_field_audit` |
| MOD-T18 | 正 | 同字节两跑 overlay 五阶段 | 阶段顺序 Register→Load→Patch(Mods→Interactions)→Finalize→Hash；`data_hash` 逐字节相同 | `overlay_deterministic` |
| MOD-T19 | 边界 | 两个 Mod 改同一字段（同层/异层；`load_after` 偏序） | 顺序 = `load_order` → 路径序 → 声明序；后写者胜；`origin_of` 返回最后写者；删除后者补丁后回退前者 | `patch_conflict_order` |
| MOD-T20 | 正 | `Relative(add, mul)` 组合 | 恒为 `(base + add) × mul`；与 base 类型/单位一致；Q12/定点 | `relative_formula` |
| MOD-T21 | 正 | `interactions/*.ron` 与 `patches/*.ron` 同目标（改变 Mod 顺序） | Interactions 恒在全部 Patch 之后（后者胜，不依赖 Mod 序） | `interactions_last` |
| MOD-T22 | 正 | `When(HasMod("bob.seasons"))` 增删/禁用 `bob.seasons` | 加载期求值；结果进 `data_hash`（增删 → 哈希变）；条件假不报错 | `when_condition_hash` |
| MOD-T23 | 边界 | `safe_fields` 热重载 + 多人广播新 `content_hash` | `DataRevision+1`；派生缓存失效；未同步端刷新或踢出；无“半新半旧” | `hot_reload_tiers` + 联机 |
| MOD-T24 | 正 | 禁用/未知 Mod 的 pin 与命名空间 | 段 17 pin 保留（`enabled=false`）；段 20 未知命名空间原样保留 | 存档往返 |
| MOD-T25 | 正 | 两个启用集合的 `SystemId` 分配 | 从 `0x8000` 按 `(topo_layer, mod_id)` 连续分配；入段 17 与 `content_hash` 元数据；读档恢复一致，否则 `data_hash` 不一致 | `mod_systemid_alloc` |
| MOD-T26 | 正 | `mod_data` 登记槽 vs 展示键 | 登记为“影响模拟”的键改变 `world_hash`；`display.*` 键不改变；未知键保留 | `mod_data_hashed_slot` |
| MOD-T27 | 反 | 某 Mod 的 `mod_data` 损坏/迁移失败 | 仅该 Mod 丢数据并记诊断；其他 Mod 与整档可加载；原档不覆盖 | `mod_data_isolated` |
| MOD-T28 | 反 | 依赖版本范围不满足 / 依赖环 / 不兼容 | `EnableError` 定位；启用集合回滚到 `desired_snapshot`；半成品不注册 | `enable_plan_rollback` |
| MOD-T29 | 反 | 重复 ID / 占用 `base:` / 非法命名空间 | Register 阶段失败；报 `(mod_id, file, id)`；无半注册 | `namespace_guard` |
| MOD-T30 | 反 | 本地化缺键 | 严格模式加载期报错（H15 键派生）；`--mods.lax` 回退 `zh-CN` 并告警 | `locale_missing_key` |
| MOD-T31 | 正 | 资产 VFS 覆盖（base < 依赖 < Mod）与 `origin_of` | 解析顺序正确；来源可查；`..`/绝对路径被拒 | `vfs_resolve` |
| MOD-T32 | 边界 | 超过 `mods.max_data_bytes`/`mods.max_files` | 该 Mod 被拒/隔离；其他 Mod 不受影响；不预分配恶意长度 | `mod_limits` |

### H.2 `HK-T01…HK-T12`（完整列）

| ID | 类 | 前提/步骤 | 预期/断言 | 自动化 |
|---|---|---|---|---|
| HK-T01 | 正 | 多处理器（不同 priority/mod_load_rank）在同一钩子点 | 按 `(phase_rank, priority, mod_load_rank, handler_id)` 全序调用；多次运行一致 | `hook_order_deterministic` |
| HK-T02 | 反 | 处理器 panic / 返回 `Error` | `catch_unwind` 捕获；`Fact::ModFault` 每 Mod 每 tick ≤1 条；后续处理器与 tick 完成 | `hk_fault_isolated` |
| HK-T03 | 反 | 处理器死循环 / 超 `Fuel` | `Fuel` 确定性耗尽后截断；`Fact::ModBudgetExceeded`；tick 正常完成 | `hk_fuel_truncate` |
| HK-T04 | 反 | 静态检查：`wb_api` 只暴露只读视图与 `CommandOutbox` | `cargo tree -p wb_sim` 无 `wb_mod`/`wb_net`/`wb_script`；钩子签名无 `&mut World`；`forbid(unsafe_code)` | `cargo tree` 门禁 + 编译失败用例 |
| HK-T05 | 反 | 阶段 3/4（并行）派发可写出箱的钩子 | 不派发（或出箱被丢弃）；只读事实观察（H13）仍可读；`world_hash` 不变 | `parallel_phase_no_write_hooks` |
| HK-T06 | 正 | H14 `save.before`/`load.after` 写读 `mod_data` | 往返一致；未知命名空间保留；只在 H14 写入 | `mod_data_roundtrip` |
| HK-T07 | 正 | H19 `capabilities.query` | 返回清单与 `ModManifest.capabilities`/注册表一致 | `capabilities_query` |
| HK-T08 | 正 | H12/H13 事实顺序 | 按 `EventId` 升序；H12 只从 `Fact` 派生（不轮询高水位） | `fact_order` |
| HK-T09 | 反 | `freeze()` 之后注册处理器 | 被拒（错误/日志），不改变已冻结表 | `hook_frozen` |
| HK-T10 | 正 | 热重载重建 `HookDispatch` 并以 `ArcSwap` 替换 | 无运行时锁；下一 tick 用新表；旧表 `Arc` 安全释放 | `hook_swap_reload` |
| HK-T11 | 反 | H17 `ModChannel` 超长/非权威/未授权通道 | `ModChannelRejected`（限频）；仅权威端执行；payload 上限与 schema 校验 | `mod_channel_guard` |
| HK-T12 | 正 | H06 拒绝/改写白名单；H07 回执；H08 前/后值 | 拒绝不产生 `Command`；改写字符合白名单；H08 `pre` 旧值/`changed` 新值且编辑事务回滚一致 | `cmd_and_terrain_hooks` |

---

## I. 锚点台账与核验状态

| # | 锚点 | 支撑结论 | 核验状态 |
|---:|---|---|---|
| 1 | `CONTRACTS-R0.md` v0.3（按行编号引用：〔R0:C-03/NET-01〕、〔R0:C-03/TYPE-*〕、〔R0:C-02/SYS-*〕、〔R0:C-03/SAVE-*〕、〔R0:C-04/BUD-*〕、〔R0:C-04/GATE-*〕；不写章节行号锚点，R0-OPEN-09） | 四表权威：`SystemId`、crate、TYPE、段表、预算/门禁；`NET-01` 门控与按档快照/超时/`D` 1–4 | 已读 v0.3 原文 |
| 2 | `CONFLICT_ADJUDICATION.md:51-56,62,70-80` | C-04 五条硬约束、D-04 联机路线、I-01/I-02/I-03 | 已读原文 |
| 3 | `SHARED_CONTEXT.md:69-89,101-108` | D-01…D-10、M-01…M-06（M-05 脚本口径）、§11 M-08-1…M-08-8（M-08-2 两级哈希；M-08-3 last-wins；M-08-4 D-23 系列；M-08-6 PatchOp） | 已读原文 |
| 3b | `synthesis/qa/r2-early-review-wave34.md` | R2 早期审校 V-19/V-20/V-29/V-30、X-28/X-33/X-35、N-17/N-20/N-21/N-23 的修法 | 已读 |
| 3c | `evidence-ledger.md` v1.2 §7.2 | EV-P17…P35：script-bench EV-P25…EV-P28、content-schema EV-P29…EV-P32 | 已读 |
| 4 | `research-multiplayer-mod-llm.md:9-25,53-572,574-928,1289-1449` | R-MM 全部结论与表 | 已读 §0/§2/§3/§5 |
| 5 | `synthesis/themes/14-multiplayer-networking.md:50-193,412-502` | 专题 14 共识/冲突/决策树/避坑/Actions | 已读指定节 |
| 6 | `synthesis/themes/13-data-driven-modding-reverse.md:44-200,383-515` | 专题 13 共识/冲突/脚本 deferred/避坑/Actions | 已读指定节 |
| 7 | `reports/34-worldbox-multiplayer/ESSENCE.md` 五大精华 1–5、避坑 1–3、独特亮点、局限 | King/Follower、逐入口拦截、三层同步、cut-over 四件套、Epoch 门控、epoch 缺口、51–94 处 Harmony、无服务端校验 | 已读 ESSENCE/SUMMARY |
| 8 | `reports/31-neomodloader/ESSENCE.md` 精华 1–3 | Roslyn 编译缓存、Kahn 分层、`ModEnablePlan` 事务启用 | 已读 |
| 9 | `reports/12-mindustry/ESSENCE.md` 精华 2/5/16/17 | revision JSON、服务端权威状态同步（非锁步）、种子同步不可靠、逻辑 VM 预算、资产哈希分发 | 已读（R-MM 交叉） |
| 10 | `reports/13-widelands/ESSENCE.md` Essence 01/03/07 | 时间轮、三层命令契约、`logic_rand` 同步流、Lua 生产程序 DSL | 已读（R-MM/专题 14 交叉） |
| 11 | `reports/14-space-station-14/ESSENCE.md` 精华 1/2/14/15 + `DEEP_DIVE_content_subsystems.md` | 定向事件、多父继承/partial、YAML Linter、预测回滚（对照） | 已读（R-MM/专题 13/14 交叉） |
| 12 | `reports/16-veloren/ESSENCE.md` 精华 1；`DEEP_DIVE_rtsim_worldsim_economy.md` | rtsim 双时间尺度、`RegionMap`、WIT 插件（deferred 参考） | 已读（R-MM 交叉） |
| 13 | `reports/19-citybound/ESSENCE.md` 精华 1；`DEEP_DIVE_traffic_planning_actor.md` | 声明式规划/差分；Actor 网络模型不适合海量个体 | 已读（R-MM/专题 14 交叉） |
| 14 | `reports/33-zhulu-rebuild/ESSENCE.md` 精华 1/3 | 补丁登记四件套、ModifierPlan `(base+ΣAdd)×ΠMult`、`custom_data` 反例 | 已读（R-MM/专题 13 交叉） |
| 15 | `reports/35-dfhack/ESSENCE.md` 精华 1/2/3；`reports/36-df-structures/ESSENCE.md` 精华 1 | IDL 单一事实源、插件 ABI、协作暂停、轮询事件反例 | 已读（R-MM 交叉） |
| 16 | `reports/32-worldbox-mcp/ESSENCE.md` 精华 1–3；`DEEP_DIVE_worldbox_internals_handbook.md` | 主线程调度/并发闸/存档安全读、三原语+发现+capabilities、反射非长期契约 | 已读（ESSENCE/专题 13 交叉） |
| 17 | `reports/06-rim-rs/ESSENCE.md` 精华 1 | 引擎无关确定性核 + `Command` 入口 + 快照；反面 `camera.rs` LOD | 已读 |
| 18 | `synthesis/blueprint/ext-research-oss-game-mods.md:9-24,450-520` | 十个生态横向：目录/补丁/条件补丁/版本四层/save_schema/治理 | 已读 §0/§7 |
| 19 | `synthesis/blueprint/ext-research-pixelfx.md:374-386,455+` | `FxAct` 仅表现层；hit-stop 不冻结 10 Hz tick；表现层 RNG 整数化 | 已读 §4.5/§5.2 |
| 20 | `synthesis/blueprint/prototype-results.md` §script-bench、§content-schema | 脚本 VM 实测（§4.5；**EV-P25…EV-P28**）；内容加载规模参照（§8.6；**EV-P29…EV-P32**）；`[原型未迁移]` | 已读原文；EV-P 编号已由 ledger v1.2 分配（O-23-16 已关闭） |
| 21 | `01-需求与约束.md` §5 X8/R-25、§7、§10 D-01-08 | 联机/Mod/LLM 为 SHOULD/可选，不进 MUST | 已读 |
| 22 | `02-技术栈与架构.md` §2/§4/§5/§7/§9；`12-确定性存档与重放.md` §5/§6/§8/§10；`13-性能工程与基准.md` §1.3/§13 | crate/类型/`SystemId`/线程/容器/段表/哈希/回放/预算/门禁 | 已读指定节 |

**未核验/注意**：34 的 Harmony 数量口径 51 vs 94 已在文内标“口径不同”；34 内部实现（WorldBox 闭源）只引其文档自述，不当作 WorldBox 内部事实；`R-MM §2.7` 的 wire 选型（postcard/bincode 对比）未实测，标 `[待验证]`；`prototype/script-bench` 的跨平台/跨 CPU 一致性未测，标 `[待验证]`。

---

## J. 改动清单（R1-CH23 新建章节）

| # | 节 | 改了什么 | 为什么/依据 |
|---:|---|---|---|
| 1 | 头信息 + §0 | 新建统一头信息（版本/修订/主责/上游/下游 5 字段 + 落点/结论/原稿状态）；范围/非目标/目标表/阶段定位 P0–P3/术语/相邻章引用/硬要求处置速查 | 统一骨架 §1.8；任务卡 §2.24；01 X8；D-04；M-05 |
| 2 | §1 | 四条路线对照表；裁决（D-04）与双方最强论据；明确不采用 P2P/预测回滚/默认状态同步；34/Mindustry/Widelands 先例边界；代价与上限；`Authority`/`Role`/`is_solo` | R-MM §2.1；专题 14 K1/K8/C2/C11；D-04；34/12-mindustry/13-widelands 锚点 |
| 3 | §2.1–2.2 | 同步状态 12 行摘要；命令模型（`IntentEnvelope`/`PlayerCmd`/`PlayerOp`/`ModCmd`/`NarrativeCmd`/`NetCmd`）；排序者职责 1–6；来源×合法性；`RejectReason`；拒绝回执不新增 `Receipt::Rejected`（D-23-14） | R-MM §2.2–2.3；〔R0:C-03/TYPE-15/16/06/07〕；12 §5.3；CH-02 O-02-03 |
| 4 | §2.3–2.5 | `PartsHash`（引 12 §8）+ `SyncRing` 64 tick + `.wbd` + 失步状态机/流程 1–5；cut-over 四件套/时序/I-NET-1…7/主机迁移（epoch u64 继承修正）；时间控制与流控表 | R-MM §2.4–2.6；专题 14 C5–C9/K3/K4/C7/C8；34 锚点 |
| 5 | §2.6–2.8 | 复用矩阵；`WBN1` 线格式；`Transport`/`Lane`；`NetMsg` 全集；联机禁止清单 | R-MM §2.7–2.8/§2.13；专题 14 避坑 3/6/7/8 |
| 6 | §3.1–3.3 | 分层图+四条铁律；目录/`ModManifest`/RON 样例/命名空间；`ModEnablePlan` 算法/`EnableError`/事务启用/阶段栅栏/`SystemId` 分配/`freq.ron` overlay | R-MM §3.1–3.2/§3.5.1；专题 13 C1/C7/C10/C13/C16；31 锚点；〔R0:C-02/SYS-8000〕 |
| 7 | §3.4–3.6 | overlay 五阶段表；继承语义（last-wins，D-23-08）；`PatchOp` 8 类表；`PatchList` 样例；Finalize 校验清单 11 项；`data_hash`/`content_hash`/`rule_hash` 公式；`DataPack`/`DataRevision`/`FieldOrigin`；热重载三档；跨 Mod 条件补丁/冲突/未知 Mod/治理 | R-MM §3.2.2–3.2.5/§3.5；专题 13 C2/C3/C11/C12；ext-oss-game-mods §0/§7；GAP-04/GAP-24 |
| 8 | §4 | 脚本对照表与结论（deferred、`wb_script` 不建）；五条硬约束表；重访四项条件；若重访 WASM 草案（WIT/沙箱/确定性/M-05 后端）；script-bench 证据表与结论；闭集 `ActionSpec` DSL 与 LLM 同源 | I-01 裁决；M-05；〔R0:C-03/CRATE-06；C-02/SYS-0004；C-04/BUD-SCRIPT〕；`prototype-results.md` §script-bench |
| 9 | §5 | 事件枢纽规范；H01–H19 表（v0 12 个 Must）；`HookId` 枚举；`WorldViewRead`；`HookCtx`/`HookOutcome`/`Fuel`/`CommandOutbox`；`emit` 伪代码；诊断 Fact；沙箱清单；内建扩展/调试面清单；与 11/14/24/26 边界 | R-MM §3.4/§3.6/§3.5.3；专题 13 C6/C15/F5；〔R0:C-03/TYPE-13/14/19〕 |
| 10 | §6 | 版本四层/`ModPin`/握手；段 3/4/5/6/17/19/20/21/22 归属表；`ModData`/`ModDataError`；`mod_data` 写入/哈希注册槽/未知保留/上限/读档次序；诊断 Fact 不入哈希（D-23-15）；VFS/本地化；信任与治理 | 〔R0:C-03/SAVE-17/19/20〕；12 §6.2/§7/§8；R-MM §3.5；专题 13 C12/C13/F3；GAP-24 |
| 11 | §7 | 架构图（锁步 + 备选）；线程/IO 归属表（C-06）；伪代码（host/client/desync/resync/overlay）；`NetConfig`/`ModConfig`/`HookConfig` 配置全表 | R-MM §2.9–2.11/§5.2.2；专题 14 C4/C9；C-06；〔R0:C-04/BUD-*〕 |
| 12 | §8 | 三组原则/种子；`MP-T01…24`、`MOD-T01…32`、`HK-T01…12` 用例；不变量 I-NET/I-MOD/I-HOOK/I-SCRIPT-DEFERRED；静态门禁；基准（引 13/R0；script-bench/content-schema 原型尺度 `[原型未迁移]`）；`[未运行]` 诚实声明 | R-MM §2.12/§3.7；专题 14 行动项；DR-05/DR-06；GAP-P03 |
| 13 | §9 | 风险登记（10 条）；联机/Mod/脚本禁止清单；不做 + 理由（GAP-24 剩余与 P3） | R-MM §2.13/§3.7/§5.6；专题 13/14 避坑；任务卡禁止项 |
| 14 | §10–§13 + 读完必须能回答 | 调研依据表（+fusion-notes 链接）；决策记录 D-23-01…D-23-15；验收条目 MM-23-01…12、MM 条目落点、C/GAP 处置、性能门槛、R-25 对应；开放问题 O-23-01…17；读后 10 问 | 统一骨架 §1.8；任务卡 §2.24；§1.11 自检 |
| 15 | 全章（R2 早期审校就地修订，2026-12-18，v0.1r2） | ① V-19：新增 §2.0 五条锁步准入门控（引〔R0:C-03/NET-01〕）；按档 `max_snapshot_bytes` 2/8/32/64 MiB、`reconnect_timeout_s` 30/30/90/180 s、`D` 1–4 默认 2；快照必含五项 + `save_load_hash_equiv`；`Authority`/`SyncMode`/`SetAuthority` 可切换回退；缓冲 50,000/120 s 标 `[参考 34/待实测]`；② V-20/X-28：每 50 tick `HashReport{sync_hash: StateHash}`；全图 `world_hash` 只作低频关键帧（400 tick/命令驱动）；`HashMismatch{kind}`；新增 D-23-16；③ V-29：§4.5 标 EV-P25…EV-P28、§8.6 标 EV-P29…EV-P32，关 O-23-16；④ V-30：O-23-08/11/16/17 关闭（M-08-3/M-08-4/ledger v1.2/M-08-6）；⑤ X-33：`content_mismatch_rejected` 改 D11 测试名；⑥ X-35/N-20/N-21：删 R0 章节行号锚点、改按行编号、清 `C-02/SYNC`/`§2.2.2`/`TYPE-* 版本规则` 伪引用；⑦ N-17：`BUD-CMD` 常规 0.02/峰值 0.05 ms，`BUD-SCRIPT` 当前恒为 0、P3 ≤0.4 ms；MM-23-12 改为“本章主张/新增段号”；⑧ N-23：统一 `net.snapshot_chunk_bytes=49152`/`Lane::Snapshot`，去 34 术语 | V-19/V-20/V-29/V-30；X-28/X-33/X-35；N-17/N-20/N-21/N-23；〔R0:C-03/NET-01〕；SHARED_CONTEXT §11 M-08-2/3/4/6；evidence-ledger v1.2 |

---

## K. 未验证/待实测/待裁决清单（汇总，对应主文件 §13）

| # | 项 | 戳 | 验证方式 |
|---:|---|---|---|
| 1 | 传输层选型（loopback 之外的 quic/udp/tcp） | `[待验证]` | 原型对比（O-23-01） |
| 2 | `NetConfig`/`ModConfig` 默认值：`D`/按档快照上限/超时/分块/哈希周期已由〔R0:C-03/NET-01〕/M-08-2 冻结；其余（限速、`hook_fuel`、`view_rows`、`max_data_bytes`、`snapshot_buffer_max`） | `[部分已冻结；其余本稿推断/参考 34 待实测]` | net-loopback 注入 + 负载测试（O-23-05） |
| 3 | 快照体积/重连耗时（1024² 压缩后 ≤8 MiB 前提；LAN <10 s） | `[待实测]`（GAP-P13） | `wb_headless bench` + MP-T04（O-23-06） |
| 4 | `D=2`（可配 1–4）高倍速体感；命令延迟 | `[待验证]` | 原型实测（O-23-07） |
| 5 | 多父继承 last-wins（继承展开在 Patch 后、Finalize 前） | `[已裁决·M-08-3；已关闭]` | 专题 13 C2 标 superseded；本章 §3.4/D-23-08 已按 last-wins（O-23-08 关闭） |
| 6 | 新类型登记（`KeyframeHash`/`HashKind`/`SyncMode`/`SetAuthority` 等）；`Issuer::Player(host)` 与不新增 `Receipt::Rejected` 已由 M-08-4 裁决 | `[部分已裁决·M-08-4；其余待 02 登记]` | 02/R0 确认（O-23-09） |
| 7 | `display_only` 判定与记录位置 | `[待裁决]` | 12/23（O-23-10） |
| 8 | 诊断 Fact 的 `#[mp_checksum_excluded]` | `[已裁决·M-08-4；已关闭]` | 12 §8 清单 R2 确认（O-23-11 关闭） |
| 9 | 脚本重访评分（跨平台确定性、host imports 成本、复杂脚本曲线） | `[待验证]`（deferred） | 重访条件四项（O-23-04） |
| 10 | P2 测试 CI 启用时机与 GATE-13/15 激活 | `[待裁决]` | 14/16/26（O-23-13） |
| 11 | `wb_data validate --mods` vs `wb_headless --validate-mods` 命令名 | `[待确认]` | 02/20/13（O-23-14） |
| 12 | `wb_script` 保留名门禁与 `SCRIPT 0x0004` 不调用 | `[待确认]` | CI 脚本（O-23-15） |
| 13 | script-bench EV-P 编号（EV-P25…EV-P28 已分配）与 `BUD-SCRIPT` 口径 | `[已关闭·ledger v1.2]` | 正文已标 EV-P25…EV-P28；PERF_BUDGET 由 13/ledger owner 维护（O-23-16 关闭） |
| 14 | `PatchOp` 命名冲突 | `[已关闭·M-08-6]` | `PatchOp` 专指 23；20 章 R2 改名 `overlay_ops`/`mod_ops`（O-23-17 关闭） |
