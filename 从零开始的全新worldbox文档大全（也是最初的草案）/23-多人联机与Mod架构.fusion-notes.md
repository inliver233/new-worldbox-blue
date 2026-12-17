# 23 多人联机与Mod架构 · R1 融合长表（fusion-notes）

> 配套主文件：`23-多人联机与Mod架构.md`（v0.1，R1-CH23，2026-12-17）。本文件承载主文件放不下的长表、字段表、RON 样例、协议时序、测试全表、锚点台账与改动清单；**所有结论以主文件为准**，本文件不改写任何契约。契约行号一律引 `synthesis/blueprint/CONTRACTS-R0.md`（`〔R0:C-0x/…〕`），不复制第二份定义；原型数字一律 `【代码事实】` + `[原型未迁移]`。
> 上游：R-MM（`research-multiplayer-mod-llm.md`）、专题 14/13、项目 34/31/12/13/14/16/19/33/35/36/32/06、`ext-research-oss-game-mods.md`、`ext-research-pixelfx.md`、`synthesis/blueprint/prototype-results.md`、`CONTRACTS-R0.md` v0.2、`CONFLICT_ADJUDICATION.md`（D-04、C-04、C-06、C-08、I-01、M-05、DR-07）。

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
| | `commit_tick` | `Tick` | 单机=当前 tick；联机=`max(host.tick + D, min_commit_tick)`（D=2 默认） | 同上 |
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
| `NarrativeCmd`（24 owner 字段） | `narrative_id` / `task` / `action` | — | 字段由 24 章定义；本章只定 `Issuer::Narrative` 与白名单裁决边界 | 命令日志 |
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

<!-- FN2 -->