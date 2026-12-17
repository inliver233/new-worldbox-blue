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
#       --cutover-at 4000（在指定 tick 触发失步端快照 cut-over） --hash-every 50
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
- **断言接口**：每 50 tick 比对各端 `world_hash`/`PartsHash`；与单机同 seed+脚本的 `wb_headless replay` 哈希比对；比对结束时 `Ack` 计数、`.wbd` 文件存在性、`Resync` 次数（应仅失步端 1 次、其他端 0 次）。

### E.2 协议时序（cut-over，含错误分支）

```text
client                                         host(sequencer)
  |-- Hello{proto=1, content_hash, rule_hash, mods, player} ----------->|
  |<-- Reject{ContentMismatch{missing,extra,hash_diff}} ----------------|  （分支 A：握手不一致 → 不进世界）
  |<-- Welcome{peer, role, epoch=E, tick=T, world_hash, command_delay=2, hash_every=50} --|
  |    （此时 client 进入 Synced 之前的等待态；若 host 已在跑，直接触发快照）
  |<-- SnapshotBegin{tid=7, epoch=E, tick=T, seq=S, total_bytes, blake3, chunk_count=K} --|  （Lane::Control）
  |<-- SnapshotChunk{tid=7, idx=0..K-1} ----------------------------------------------|  （Lane::Snapshot，≤2/tick）
  |    host 期间照常广播 CommandBatch{head.epoch=E, commit_tick>T, …} -----------------|
  |       client: awaiting_snapshot=true → 只 push 进 buffer（≤50,000 条 / 120 s）
  |<-- SnapshotEnd{tid=7} --------------------------------------------------------------|
  |    client: 校验 total_bytes ≤ net.snapshot_max_bytes、chunk_count 一致、blake3 一致
  |            → wb_save::load（九步）到临时 World → 全部通过才 mem::swap（失败：不 swap，发 ResyncRequest）
  |-- Ack{tid=7, tick=T, seq=S} -------------------------------------------------->|
  |    client: 按 commit_tick 顺序重放 buffer（丢弃 ≤T；seq 必须连续）；host 开始把该 peer 纳入哈希报告
  |<-- HashReport{tick=T+50, world_hash, parts} ----------------------------------|
  |    client: 首次比对一致 → Synced
```

```text
错误分支：
  (a) 快照期间 buffer 溢出（>50,000 条或 >120 s）：client 丢弃旧 buffer，发 ResyncRequest，重新 Begin。
  (b) SnapshotEnd 的 blake3 不符 / chunk idx 越界或重复：client 丢弃整次传输，发 ResyncRequest（不写临时 World）。
  (c) 读档失败（LoadError）：client 不 swap、保留原世界与原档，发 ResyncRequest；坏档进 saves/quarantine/。
  (d) 重放后首个哈希仍不一致：进入 Desynced，落 .wbd，再 ResyncRequest（防止无限循环：max 3 次后 Bye/人工处理）。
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
                       # a_hash, b_hash, proto, epoch, local_peer, seq, host_peer, net_hash_every
  a.state / b.state    # wb_save 格式（全量或分歧实体邻域，按开关）
  sync_ring.jsonl      # 最近 64 tick：(tick, cmd_seqs[], fact_digest)
  commands.bin         # 两 tick 间 CommandBatch 原文（WBN1 编码）
  hash_reports.jsonl   # 收到的 HashReport/HashMismatch 序列
  perf.json            # 各 phase/钩子/快照传输计时（仅诊断）
```

离线复现：`wb_headless replay --verify <file>.nwrp --diff`（单机 NWRP）或 `wb_headless replay --compare a.state b.state`（双状态对拍）；`.wbd` 中 `commands.bin` 可转为 `ReplayFile` 记录喂入 `verify_replay`（12 §10.2）。

### E.4 网络测试全表 `MP-T01…MP-T24`（前提/步骤/断言/自动化）

| ID | 类 | 前提/步骤 | 断言 | 自动化命令（示意） | CI(P2) |
|---|---|---|---|---|---|
| MP-T01 | 正 | `net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt`（脚本含 Power/Pause/Speed/Step） | 两端每 50 tick `world_hash` 相同；与 `wb_headless replay --seed 3271 --ticks 10000`（同脚本转 NWRP）最终哈希相同；`net_two_instance_equal` | `wb_headless net-loopback …` + `replay --verify` | 是 |
| MP-T02 | 正 | `--inject delay=0..300ms,reorder` 跑 10,000 tick | 排序后命令序列一致（按 `(commit_tick, issuer_rank, client_seq, kind_tag)`）；无重复执行；最终哈希一致 | 同上 | 否 |
| MP-T03 | 正 | 运行至 3000 tick 时 `--inject kill=peer1@3000,down=5s` 再重连 | 重连走 cut-over + 缓冲重放；从 `snap.tick` 起哈希一致；无重复/丢失命令；`Ack` 后纳入哈希报告 | 同上 | 是 |
| MP-T04 | 边界 | `--peers 2 --world 1024 --persons 2000`，世界跑 10,000 tick 并铺 5,000 物品后 `--join-at 10000 peer1` | 九步全过；`Ack` 后纳入哈希报告；加入耗时 <10 s @10 MiB LAN `[待验证]`；记录 `snapshot_bytes`/`snapshot_ms` | 同上 | 否 |
| MP-T05 | 边界 | 快照传输期间持续 `Power`/`Pause`/`Speed`（脚本在 `SnapshotBegin` tick 后注入） | 无丢失/乱序；`commit_tick <= snap.tick` 命令丢弃不重放；`>` 的命令按序重放；哈希一致 | 同上 | 是 |
| MP-T06 | 反 | `--inject desync=peer1@5000`（改计数/换 RNG 流） | ≤50 tick 检出（`HashMismatch`/哈希报告不一致）；peer1 落 `.wbd`；仅 peer1 重同步（`Resync` 计数=1，peer0=0）；peer0 继续；`.wbd` 可离线复现 | 同上 + `replay --compare` | 是 |
| MP-T07 | 反 | 发送 `epoch=E-1` 的 `CommandBatch`/`Intent`（注入器） | 被丢弃/`RejectIntent{StaleEpoch}`；世界哈希不变 | 同上 | 是 |
| MP-T08 | 反 | peer1 脚本发 `Pause`/`Speed`/`Step` | `RejectIntent{NotSequencer}`；世界不变 | 同上 | 否 |
| MP-T09 | 反 | 注入重复 `client_seq`（同 peer 同 seq 两条不同 op） | 只执行第一条；第二条被去重；回执/日志无第二条命令 | 同上 | 否 |
| MP-T10 | 边界 | 100× 倍速、6 peers、`--inject slow=peer3`（限 CPU） | peer3 `FlowControl{backlog_ticks}` 上升 → 主机 `elastic` 降速或 `max_lag_ticks=10` 暂停等齐；无哈希分歧；恢复后追上 | 同上 | 否 |
| MP-T11 | 反 | peer1 少一个 Mod / 多一个 Mod / 版本不同 | `Reject{ContentMismatch{missing,extra,hash_diff}}` 列明差异；peer1 不进入世界；`content_mismatch_rejected` | 同上 | 是 |
| MP-T12 | 边界 | `--allow-host-migration`，host 在 6000 tick 退出 | 剩余端选出新排序者；`epoch+1`（继承 `applied_epoch+1`）；`seq` 续接；各端哈希一致（P3 默认关） | 同上 | 否 |
| MP-T13 | 正 | `--record rec/mp.nwrp` 录 3000 tick 后退出；`wb_headless replay --verify rec/mp.nwrp --strict` | 末尾 `world_hash` 与实机一致；`Speed`/`Pause` 仅观众节奏 | `replay --verify` | 是 |
| MP-T14 | 反 | 注入 `total_bytes=2^40`、超长 payload（>256 KiB 非分块）、超频 Intent（>20/s） | 被 `TooLarge`/`RateLimited`/`InvalidPayload` 拒绝；不预分配；不崩溃；日志限频 | 同上 | 否 |
| MP-T15 | 反 | 快照传至一半 `--inject kill=peer1`（或 `--inject corrupt=chunk`）后重连 | 接收端不 swap 半成品；原世界保留；重连重新快照；`LoadError`/blake3 失败走错误分支 (b)(c) | 同上 | 否 |
| MP-T16 | 反 | 含非确定性脚本 Mod 的房间加入 strict 房 | 被拒绝或标记 `state-sync only`（按 `mod_policy`），给可读原因（`[未运行 · deferred]`） | 同上 | 否 |
| MP-T17 | 边界 | 两端 `data_hash/rule_hash` 同但 `content_hash` 不同（仅展示 Mod）；`net.mod_policy=display_only` | 允许并记录差异（段 1 meta/段 17 `ModPin.mode`）；strict 下拒绝 | 同上 | 否 |
| MP-T18 | 正 | 注入 `ResyncRequest`/`Handover`（`invalidate` 触发） | 在途命令清空、`epoch+1`、插值重置、`Fact::CommandsInvalidated{reason}`；之后哈希一致 | 同上 | 是 |
| MP-T19 | 正 | 同 `commit_tick` 构造多 peer 命令（同 `issuer_rank` 不同 `client_seq`，不同 `kind_tag`） | 3 次独立运行排序结果一致；排序键全序 | 同上 | 否 |
| MP-T20 | 反 | 注入 `seq` 缺口（丢一条 CommandBatch）或 `prev_seq` 不接 | 接收端不应用该 tick 之后批次，进入 `Desynced` 发 `ResyncRequest`；不静默跳过 | 同上 | 否 |
| MP-T21 | 边界 | 快照期间持续发命令直到 buffer >50,000 或等待 >120 s | 丢弃旧缓冲并重新 `ResyncRequest`；内存不无限增长 | 同上 | 否 |
| MP-T22 | 边界 | 注入 `chunk_count` 不符 / `chunk idx` 越界或重复 / `SnapshotEnd.blake3` 不符 | 整次传输被拒绝重试；不进入加载；不 swap | 同上 | 否 |
| MP-T23 | 正 | 同命令流配不同 `Speed/Pause` 序列 | `world_hash` 不变（12 D10 `speed_invariance` 联机侧） | 同上 | 否 |
| MP-T24 | 正 | `net-loopback --peers 1`（单 peer，`is_solo` 路径）与单机 `replay` 同命令流 | 哈希/命令日志一致（同一 `step_world`）；`Local` 与 `Player(host)` 转换不改状态 | 同上 | 否 |

---

## F. Overlay 场景（5 个；预期结果与 `data_hash` 步骤）

> 场景全部用 `wb_data validate --mods mods/`（或 `wb_headless --validate-mods`）在加载期验证；`data_hash` 计算步骤按主文件 §3.4 的公式。以下 mod_id/文件名为虚构示例。

### 场景 A：继承 + Merge + Relative（正）

- **Mod**：`base`（官方 wolf）；`alice.more_beasts`（依赖 `base.core`）定义 `snow_wolf` 继承 `base:species/wolf`，`patches/wolf_fix.ron` 对 `base:species/wolf` 做 `Merge(moves.walk=1600)` 与 `Relative(moves.walk ×1.2)`。
- **预期**：`base:species/wolf.moves.walk = 1920`（1600×1.2）；`alice.more_beasts:snow_wolf` 继承后的 `moves.walk = 1920`（继承在 Load 阶段解析；注意：若 `snow_wolf` 在 Load 时复制父值，Patch 阶段修改父定义**不会**追溯改变已加载的子——本项目约定：**Patch 先于 `inherit` 快照？** 不——阶段顺序是 Load 先展开 inherit 再 Patch。为保证“Patch 父定义应影响子定义”，`inherit` 只记录父子链接与显式覆盖，字段读取时按“父链 + Patch 后最终值”解析（延迟绑定），或在 Patch 后对继承链拓扑重算一次派生缓存。**实现约定（O-23-08 关联）**：`Load` 只建父链与子自有字段；`Patch` 修改原型后，`Finalize` 前按父链拓扑重算所有子定义的派生字段（确定性顺序 `(topo_layer, id)`），`FieldOrigin` 追到父与补丁双方。若 R2 认为成本高，可改为“继承在 Patch 之后展开”（代价：子不能覆盖父补丁）——列入开放问题。）→ 验收以“Patch 父后子读到 1920”为准，测试 MOD-T01 覆盖。
- **`data_hash`**：两跑同字节 → 相同；改动 `alice` 任一字节 → 变。

### 场景 B：两 Mod 改同一字段（边界：补丁冲突与来源）

- **Mod**：`bob.tweaks`（无依赖）`patches/wolf.ron` 改 `base:species/wolf.moves.walk = 1500`；`alice.more_beasts`（`load_after: ["bob.tweaks"]`，且按 `mod_id` 字典序 `alice` < `bob`）`patches/wolf_fix.ron` 改 1600。
- **排序**：拓扑层相同 → 按 `mod_id` 字典序：`alice.more_beasts` 先、`bob.tweaks` 后（`load_after` 只是提示，不违反字典序时可用；若 `load_after` 与字典序冲突，`load_after` 可在同层内调整顺序，但必须在 `load_order` 中显式体现并进 `data_hash`——**实现约定**：`load_after` 表达为同层偏序，Kahn 同层按 `mod_id` 字典序取最小可入队者；因此 `alice` 声明 `load_after: ["bob.tweaks"]` 后，同层顺序为 `bob` → `alice`）。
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

<!-- FN3 -->