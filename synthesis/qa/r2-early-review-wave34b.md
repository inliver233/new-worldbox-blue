# R2 早期一致性审校 · 波次 3/4 第三批（18 / 19 / 22 章，只读）

> 审校对象：R1 波次 3/4 已完成 3 章——
> - `从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md`（321 行，9,170 中文字）
> - `从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md`（1,214 行，18,070 中文字；**实际落盘为嵌套目录链**：`19-元素与网格物理(CA/`→`气压/`→`热/`→文件 `化学).md`，即 draft 目录下相对路径字面为 `19-元素与网格物理(CA/气压/热/化学).md`；同目录另有平铺的 `19-元素与网格物理.fusion-notes.md`）
> - `从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md`（1,402 行，19,136 中文字）
>
> 口径同 `synthesis/qa/r2-early-review.md`（前 14 章，V/X/N 编号接续）。权威：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3（2026-12-17 19:36 盘上版，已含 R0-DEC-14…21；`r0-v03-changes.md` 19:38）**、`SHARED_CONTEXT.md` §9–§11（M-01…M-08，19:33 盘上版）；另核对 `prototype-results-weather-elem.md`（19:33）、`prototype-results.md`、`evidence-ledger.md` v1.2（19:26）、13 章 R2 修订稿（已吸收 weather-elem，O-13-13）、21 章、04/06/08/12/02/05/20/24 章、`COLLAB_WORKFLOW.md`、`IMPLEMENTATION_PHASE_PLAN.md`、`game/` 现状（只读）。逐章复跑 `node workspace/scripts/audit_blueprint.mjs --doc 18|19|22`。本报告只读产出，未改任何章节稿/契约。

---

## §0 结论与统计

- **总体**：3 章结构全部达标（头信息/骨架/字数/C-GAP 覆盖均过；audit 共 1 error，且经核为误报，见 §4）。R0 v0.3 的**预算两列、SystemId（ELEM/AIR/HEAT=0x0012–0x0014 等）、段 18C/14/21、时间轮 4096、crate 13+1、工具链 1.100.1** 在 19/22/18 中基本一致。**无 P0**。
- **主要问题集中在四处**：
  1. **19 未吸收已落盘的 weather-elem-bench 实测**（4.956/5.987 ms @1024² dense 64k vs 2b 预算常规 0.25/峰值 0.50 ms；16k=1.487/1.731 ms；粗格 16k=0.260/0.321 ms），仍写“所有 2b 数字均为设计估算/推算，不是实测（GAP-P15）”，而 13 章（§2.4 + O-13-13）与 21 章（21:1213）均已如实引用并标“不达标/待裁”——**同一数字三章口径不一致**（V-20）。
  2. **跨章同名/同主类型冲突**：`IgniteCause`/`ExtCause`（19 定义 5 变体 vs 04 使用 Lightning/Meteor/Dragon/Human vs 21 `IgniteCause::Lightning`）；`Reaction`/`ReactionTable`（19 元素反应 vs 05/20 生物关系表）；`ScheduledOp`（22 自建字段集 vs 21 拥有/16C）；`DoomStart`/`DoomEnd`（22）vs 21 的 `DoomStarted`/`DoomEnded`。
  3. **19 内部数据自洽问题**：§2.4 元素表 vs §2.3 validate 规则 5（Solid 必须 STATIC）vs §6.1 速度表（Snow/Ash）互相矛盾；`SALT_ELEM_OP` 被 19/21 使用但 §4.3 未定义；`CoarsePersist` 字段和 18 B 却写 24 B/1,536 B；`ElemOp.temp_cx10: i16` 注释却写 None。
  4. **18 的占位/出处略滞后**：18:81 仍称 13 为“性能预算总表/分频注册表唯一来源”（R0 v0.3 已改三层分工；13 自身旧文待主进程同步）；18:61 把“实现期 ≤3 / 融合期 20–32”说成“00 §6 当前建议口径”，而 00:140 现文为“最多 9 个子进程”；§3.1 的 `impl_tasks.csv` 状态快照早于盘上现状。
- **计数**：
  - 跨章接口冲突 **X×16**（X-19…X-34；P1 **9** / P2 **7**）
  - 契约/裁决违反 **V×12**（V-19…V-30；**P0 0 / P1 2 / P2 10**）
  - 数字与状态戳问题 **N×10**（N-11…N-20）
  - audit：error **1**（18:317 `not_found_as_fact`，为问句引用误报）；warning **13**（18:2、19:10、22:1）
- **最严重 3 条**：V-20（19 未吸收 4.96 ms 实测、写“不是实测”）；X-28（`IgniteCause`/`ExtCause` 三章归属与变体冲突）；X-27/X-29（`ScheduledOp` 与 `ReactionTable` 同名/同主重复定义）。
- **结论**：无 P0，**不阻塞进入 R2 全量**；建议 19、22 各做一轮 P1 就地修订（含跨章会签），18 仅刷新占位/现状表；类型/段归属/预算重裁交主进程（§6）。

---

## §1 跨章接口冲突表（X-19…X-34）

| 编号 | 对象 | 章 A 写法（文件:行） | 章 B 写法（文件:行） | 权威/裁决 | owner 与修法 | 级 |
|---|---|---|---|---|---|---|
| X-19 | `ElemKind`/`ElemId` 与 02 类型登记簿 | 19:115-118、152-187（`ElemChunk.kind: [u8;1024]` + `ElemKind` 枚举 + `ElemId(u8)` 并存；O-19-04 待裁） | R0 `C-01/W-02`："`kind`：`ElemKind`（0＝Empty，v1 24 种，u8 上限 255）"；02:265 行 17 只登记 `ElemChunk`，无 `ElemKind/ElemId/ElemProps/ElemLayer/ElemMoved/AirCell/HeatCell/FieldPair/ElemBridge/BridgeOp/ElemOp/ElemView/ReactionTable` | R0 v0.3 `C-01/W-02`；`BL-C-07` 类型只定义一次 | 19 保留 O-19-04；02 附录 A 补登记 19 §8.4 所列类型并在行 17 注明 `kind` 存储形态；主进程确认命名 | P2 |
| X-20 | `HeatSources` 存档段 | 02:267 行 19：`Burns/HeatSources` 存档 **18B / 16C** | 19:990、1182（O-19-05）：建议随 **18C 或 16C** 并入 `world_hash` 的 `elem` 部件；12:340/490 与 R0 `SAVE-18/16` 均**未单列** `HeatSources`（仅 `C-01/W-05` 标“入档✓稀疏”） | R0 未定段 | 12/主进程：在 `SAVE-18C` 或 `SAVE-16C` 明确登记（含 `world_hash` 归属），02:267 同步 | P1 |
| X-21 | 18C 子块与 `chunks_state.elem_backlog_cursor` | 19:955-975 定义 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`（18C 三张稀疏表）；19:134/989 要求 `elem_backlog_cursor` 入 `chunks_state`（段 10） | 12:340/359 仅写“18C 元素层 `ElemChunk` 稀疏”；12:490 `world_hash` 清单未列 `FieldBlockRec`/`PendingBridge`；R0 `SAVE-18C` 只写“元素层 `ElemChunk` 稀疏（独立分区）”；R0 `SAVE-10` 列表只含 `elem_active`/`elem_backlog`，无 `elem_backlog_cursor` | R0 `C-03/SAVE-10/18`（需变更补登） | 12/19/主进程：12 §6.3/§8 与 R0 `SAVE-18C/10` 登记三子块与游标（O-19-05/06 升级为 CONTRACT-CHANGE）；19 现文已标“提案”，可接受但须在 R2 前落定 | P1 |
| X-22 | 元素层 `Lava/Smoke/Steam` 权威措辞 | 19:65-73、828-831：元素格自身权威（`kind/aux/temp_cx10`），21 只经 `ElemOp` 写入；Lava 遇水成岩经 `ElemBridge` 反馈 | 21:409：“元素层的 `Lava`/`Smoke`/`Steam` 只是经 `ElemOp` 队列写入的**交互/表现副本**”；`Hazards.lava`（16C）是 21 的权威记录 | 语义上可并存（21 管灾害地形伤害记录，19 管元素格） | 21/19：21:409 “表现副本”改为“交互副本（元素格自身由 19 权威；灾害伤害/冷却由 `Hazards.lava` 记）”，避免与 19 §1.1 冲突 | P2 |
| X-23 | 22 ↔ 08 `ChronicleEntry`/`ChronKind` | 22:394-407、1022-1023 确认追加 `calendar/faith/deity/era` 4 字段与 `ChronKind` 追加清单，并要求 08 §9.3“Story Sifting 预留（不实现）”改口；O-22-04 | 08:999-1001 `ChronicleEntry` 现无 4 字段；08:996 `ChronKind` 无 `Doom*/Prophesy/KinSlain/DragonSlain/...`；08:1014 仍写“Story Sifting 预留（不实现，仅留接口，22 章 owner）” | 22 已声明“由 08 落枚举/合入”；08 为字段 owner | 08（R2 必改）：合入 4 字段（默认值/向后兼容）、扩 `ChronKind`、改 §9.3 为“`STORY_SIFT` 由 22 章实现”；22 同步关 O-22-04 | P1 |
| X-24 | 22 ↔ 02 类型登记簿 | 22:68-83/513-551/689-737/962 新定义 `HistoryEvent`/`EventCategory`/`EventLog`/`ObserverView`/`ImportanceScore`/`StoryPatternDef`/`StoryThread`/`StoryCard`/`WorldDate` 等（CH-22 §6 移交给 02 登记） | 02:287 行 39 把 `Event`/`EventKind`/`Fact`/`EventLog`/`ChronicleEntry` 的 owner 写为“22（`Event` 见 12/06）”；无上述 22 新类型；06:851 明确 `Event`/`EventKind` 归 06、08:992 明确 `ChronicleEntry` 归 08 | 06/08/22 三方接口；`BL-C-07` | 02/22：行 39 拆分 owner 为 `Event/EventKind`→06、`ChronicleEntry`→08、`EventLog`→12/22；补登记 22 新类型（22 已在 §8.1/CH-22 提交清单） | P1 |
| X-25 | 22 ↔ 06 `Event` 字段映射 | 22:78 `tags: EventTags`（位集 u32 + 可选 `TagId` ≤4）；22:73 `actors: SmallVec<ActorRef,4>`；22:79-81 `payload_ref` 承接 `data/args/amounts` | 06:853-865：`participants: SmallVec<Participant,4>`、`amounts: SmallVec<AmountLine,3>`、`tags: SmallVec<TagId,4>`、`data: SmallVec<(u16,i32),4>`、`args: SmallVec<u32,4>`；06:1239 O-06-06 仍 `[待裁决]` | 06 为字段 owner；22 为账本行/映射 owner | 06/22：会签 `tags` 表示（位集 vs `SmallVec<TagId,4>`）、`participants/actors`、`data+amounts→payload`（O-06-06 关闭）；22:1014 字段表已覆盖大部分 | P2 |
| X-26 | 22 ↔ 12 段 14 子块 | 22:1029、1125-1134：段 14 分 **14A `event_ledger` / 14B `chronicle_index` / 14C `history_view`（派生）**（O-22-03） | 12:336 段 14 仅写“`Fact` 分页、事件账本、编年史索引”；12:490 `world_hash` 写“facts（`Fact`/事件事实、编年史索引）”；未出现 14A/14B/14C 或 14C 派生区 | R0 `C-03/SAVE-14`（子块由 12 定） | 12/22：14A/14B 与 12 现表述语义一致可落字；**14C 需 12 确认**（若否按 22:1134 读档重建）；22 关 O-22-03 | P1 |
| X-27 | `ScheduledOp` 类型归属 | 22:307-314 自建 `ScheduledOp { due_tick, category: ScheduleCategory, cause_event_id: Option<EventId>, op: ScheduledOpKind, serial, salt_tag }` + `schedule_event()` | 21:1235 D-21-15 声明 `ScheduledOp`/`OpPayload` 归 21 定义；21 fusion-notes:103 `ScheduledOp { due_tick: Tick, category: u8, serial: u64, payload: OpPayload }`；21:1089/1094 16C 按 `(due_tick, serial)` 排序；R0 `C-03/SAVE-16` 16C 含 `ScheduledOp` | 21 型（16C）；22 为消费/预约方 | 21/22：22 改为引用 21 的 `ScheduledOp`，不另定义；需新增的 `cause_event_id`/`salt_tag` 由 22 提 CONTRACT-CHANGE 让 21 合入；`op`→`payload` 对齐；`ScheduleCategory` 枚举归 21/08 扩 | P1 |
| X-28 | `IgniteCause`/`ExtCause` 归属与变体集 | 19:784-786 定义 `enum IgniteCause { Elem, Lava, Spark, Hazard, Power }`、`ExtCause { ElemWater, ElemLava, Rain, Hazard }`，§8.4 登记 owner=19，但注释“传入 04 ignite 的 cause（04 定义语义）” | 04:102/492 直接用 `IgniteCause` 但 04 未给枚举定义；04:460-466 列举 cause：`Power/Lightning/Lava/Meteor/Ember/Dragon/Human`，04:509/528 `extinguish(..., Manual)` / `ExtinguishReason::Fuel`；21:266 `IgniteCause::Lightning` | 需主进程裁决 owner（建议 04 owner，因 `BurnState.cause` 存之） | 04/19/21/主进程：定单一 owner + 变体全集（至少覆盖 Lightning/Meteor/Dragon/Human/Power/Lava/Ember/Spark/Hazard/Elem）；19 只引用不另定义；`ExtCause` 与 04 `ExtinguishReason` 合并或对齐 | P1 |
| X-29 | `Reaction`/`ReactionTable` 同名异义 | 19:409-425 定义元素反应 `ReactionTag`/`Reaction{...}`/`ReactionTable{by_a}`；19:866 声明 owner 19 | 05:282-286、20:501 定义生物关系表 `ReactionTable(RelRow{kind, range, weight…})`（20/05 owner）；02:306 行 58 将 `Reaction` 列在 `20/04/21` 的 `wb_data` 内容 schema 名下 | `BL-C-07` 禁止同名异义 | 19/20/02/主进程：改名消歧（如 19 `ElemReaction`/`ElemReactionTable`；20 保留 `ReactionTable`）或在 02 登记簿注明并加静态扫描；19 的 `validate()`/NOR 键同步 | P1 |
| X-30 | 22 ↔ 21 `DoomStart`/`DoomEnd` 命名 | 22:142/277/403/405/990/1006/1043/1365 写 `DoomStart`/`DoomEnd`；但 22:836（§6.6 表 9）与 22:836 RON 序列用 `DoomStarted`/`DoomEnded`（**22 内部也不一致**） | 21:692/799/932/935 全部 `Fact::DoomStarted`/`Fact::DoomEnded`（`DoomOmen`/`DoomStage`/`DoomAverted` 一致） | 21 为 21 章事实名 owner；22 只登记映射 | 22：全章统一为 21 名 `DoomStarted`/`DoomEnded`（§6.6 已对，改 §1.4/§3.2/§7.6/§8.6/O-22-04/§15 与故事模式夹具） | P1 |
| X-31 | 18 ↔ COLLAB/IMPLEMENTATION/game 仓库路径 | 18:13/24/113/209/221：game 仓库 GitHub `inliver233/new-worldbox-game`（与实际 `git remote -v`、`CLAUDE.md` §九、`COLLAB_WORKFLOW.md` §六一致） | `COLLAB_WORKFLOW.md` §一表/§二/§五仍写 game 推 `new-worldbox-blue` 的 `game` 分支；`IMPLEMENTATION_PHASE_PLAN.md` §一写“备份远程 `new-worldbox-blue.git` 的 game 分支”；`game/Cargo.toml` `repository = "https://github.com/inliver233/new-worldbox-blue"` | `CLAUDE.md` §九 + 实际 remote 为准（18 正确） | 主进程：更新 COLLAB §一/§二/§五、IMPLEMENTATION_PHASE_PLAN §一与 `game/Cargo.toml` 的 `repository`（owner 主进程/I0）；18 不改 | P2 |
| X-32 | 18/19/22 ↔ 13/R0 出处口径 | 18:81 称 13 为“性能预算总表 `PB-*` 与分频注册表 `FD-*` 的唯一来源”；18:232 / 19:5/1121 / 22:1300 仍引 `CONTRACTS-R0.md` **v0.2** | R0 v0.3 §4 引言（RT-23）：“**预算数字与分配的唯一权威是本表 C-04**；实测唯一来源 PB 与 prototype-results；13 章是基准执行与引用 owner，**不再自称预算总表唯一来源**”（`R0-DEC-21`、`R0-OPEN-13`）；但 13:5/353/854 `D-13-02` 仍留旧文；13:442/446 已改 4096 | R0 v0.3 为准 | 18/13/主进程：18:81/132/149 改“预算引 `〔R0:C-04/*〕` + 13 §1.3 基准表；分频引 13 §5 + `〔R0:C-02/FREQ〕`”；三章版次引用改 v0.3；13 头部/D-13-02 由主进程同步（R0-OPEN-13） | P2 |
| X-33 | 18 并行上限占位 vs 00 §6 现文 | 18:61/156：并行上限“引 00 §6（当前建议口径：实现期 ≤3、融合/调研期按主进程规则 20–32）”；D-18-04 只给占位；O-18-02 待裁 | 00:140 §6 现文：“**可开最多 9 个子进程**”；16:73/675/798（`D-16-05`）明说“00 §6 现写最多 9 个，本章按建议写 ≤3 / 20–32，若 00 定稿不同以 00 为准”；CLAUDE.md §二 D03 调研/融合期 32 槽位 | 00 §6 为 owner（待 00 R1 定稿） | 18 占位注明“00 §6 v0 现文 ≤9；16 建议实现期 ≤3、融合期 20–32；以 00 R1 定稿为准”；O-18-02 保留；主进程/00 定稿后三方同步 | P2 |
| X-34 | 22 `StageSeeds[16]` GEN_HISTORY 槽与派生式 | 22:900/911：`StageSeeds[16]`（`WORLDGEN` 预留槽 16，待 R0 登记 `GEN_HISTORY` 槽，O-22-01）；尝试子种子 `stream(seed, WORLDGEN, 16, Tick(attempt), GEN_HISTORY_SALT)` | R0 v0.3 §2.4:454：`StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot as u64, Tick(0), GEN_STAGE_SALT)`；0–15 固定、16–31 预留，新增步骤只能取未用槽（须走登记）；`GEN_VERSION` 入档 | 主进程/R0 登记；槽 16 暂用可接受 | 主进程：登记槽 16=`GEN_HISTORY` 并给派生式；22 按 R0 公式对齐（见 V-25），O-22-01 关闭 | P2 |

> 已核对**一致/通过**的跨章项（不再列问题）：19 的 `ELEM/AIR/HEAT=0x0012–0x0014`、阶段 2b、周期 1/1+4（与 R0 C-02/SYS-0012…0014、13 `FD-06/07/08` 逐项一致）；19 与 04 的三桥接阈值（`merge_threshold=32`、`water==0 且陆 min(water+amount,3)`、`heat_add`/`local_heat`、`ignite/extinguish` 入口、`state.fire` 只 `FIRE` 写、19 不写 `state.ice/flags.SNOW`）一致（04:418-420、19:804-807）；19 `ElemOp` 上限 8 条/4096 格与 21:128、21:409 一致；19 引用的 `EditKind`（`SetWater/SetElev/RaiseBy/SetTree/SetVeg/SetBiome/SetState{mask,value}`）与 03:916-944 一致；19 段 18C 独立可恢复与 R0 `SAVE-18` 约束⑤、12:359/691 一致；22 的 `SystemId`（EVENT 0x0080/FACT_ARCHIVE 0x0081/CHRONICLE 0x0082/NAMING 0x0083/NARRATIVE 0x0084/HASH 0x0086/STORY_SIFT 0x0089/RUMOR 0x008F/AUTO_SAVE 0x0078）、`FD-52…61`、`BUD-EVT` 0.10/0.15、`WHEEL_BUCKETS=4096` 与 R0/13:408-417 一致；22 与 24 的 `ChronicleBrief`/`NarrativeMeta`/`NarrativeNotice`/`NarrativeSource` 四值、`cited_fact_ids ⊆` 与 24:149-212/22:1039 一致；22 的 `D11`/`D-12-10` 与 12:42/672 一致。

---

## §2 契约/裁决违反清单（V-19…V-30，含 owner 与修法）

### P0（无）

### P1（就地修订；在 R2 全量前完成）

| 编号 | 章:行 | 违反内容 | 违反的 R0 v0.3 / 裁决 | 修法 |
|---|---|---|---|---|
| V-19 | 19:563、1179（O-19-02） | `field_cell`（`gridphysics.ron`）默认 4、**2048² 允许 8（→256²，性能档选项）**；O-19-02 仍把“2048² 取 4 还是 8”列为 `[待验证]` | R0 v0.3 `C-02/SYS-0013`（`R0-DEC-20`）：**粗格 `CELL=4` 双缓冲（v0.3 冻结：首版/默认采用 `CELL=4`，1024²→256²；16×16 瓦片粗格列为 Phase 2 重访候选，若启用须走变更流程同步 C-01/W-02、C-04/MEM 与 ENV-02 上限）**；`field_cell` 选项不在冻结口径内 | 19:563 改“`CELL=4` 冻结（1024²→256²、2048²→512²=12 MiB 双缓冲）；`field_cell` 不可在首版配置偏离 4”；O-19-02 改为“已冻结 CELL=4；若未来 2048² 性能档要 8 或 16×16 瓦片，走 R0 变更流程” |
| V-20 | 19:899、922-936、1178（O-19-01） | §9.3 写“**所有 2b 数字均为设计估算/推算，不是实测（GAP-P15）**”；O-19-01 仍写“2b 0.50 ms 是否现实 `[待实测 GAP-P15]`”；全章**零引用** `prototype-results-weather-elem.md`（19:33 落盘）实测：1024² dense 64k 4.956/5.987 ms（P50/P95）、16k=1.487/1.731、scattered 64k=8.779/10.423、强制粗格 16k=0.260/0.321、64k=1.055/1.348；无“不达标”字样 | DR-04/DR-06 证据诚实性与“实测不写成估算/达标”；`prototype-results-weather-elem.md` §“对蓝图性能预算的结论”第 1–3 条（明确 `GAP-P15` 改为“已实测：不达标”，建议 ENV-02 64k→~8k–12k 或 STG-2B 2–5 ms）；**13 章已吸收**（13:146-161 §2.4 与 O-13-13：“4.96 ms 超峰值 ≈9–10×”，并申请 R0 v0.3 变更，O-13-13 处置①“R0 变更前仍按 ENV-02 执行，不得把全图 64k 当常态”）；**21 章已引**（21:1213 逐项一致：“2b dense 64k 4.956/5.987 ms（0.5 ms 只够 3k–5k 活跃元素）、16k 1.487/1.731 ms、粗格 16k 0.260/0.321 ms”）；19 未引 | 19 §9.3 补“实测（`【原型实测·开发机】[原型未迁移]`，EV-P 待分配 EV-P36+，来源 prototype-results-weather-elem.md 结果表 1–3）：1024² dense 64k P50/P95 = 4.956/5.987 ms（≈9–10× 超峰值 0.50 ms）、16k = 1.487/1.731 ms、scattered 64k = 8.779/10.423 ms、粗格 16k = 0.260/0.321 ms；0.5 ms 子预算仅约 3k–5k 活跃元素”——**不得写成达标**；把“不是实测”改为“R0 设计目标与实测不符，按 13 O-13-13 在 R0 变更前仍按 ENV-02 + `elem_backlog` 轮转执行，禁止 64k 全图常态”；19:919/930 同步引 13 §2.4/O-13-13 与 21:1213；O-19-01 状态改 `[已实测·待主进程重裁]` 并引用 §6 裁决项 1。另 19:930 的“tick 奇偶 2-tick 保留+3×3 邻块唤醒≈18×”是 EV-P03 备注，保留✓ |

### P2（留 R2 清单 / 机械修或小修）

| 编号 | 章:行 | 问题 | 依据 | 修法 |
|---|---|---|---|---|
| V-21 | 19:253、266-269、728-729、302-311（RON leaves `flags: []`） | 内部数据表 vs 校验规则 vs 速度表三处互斥：§2.3 规则 5“**Solid ⇒ 必须 `STATIC`**（唯一例外 `Snow` 且允许 `move_speed>0`）”；§2.4 表 `snow`(id4) 速度 **0**、flags `COLD`（无 STATIC）；`leaves`(id6) flags `—`（无 STATIC）；`ash`(id7) **Solid**、速度 **0**、flags `—`；而 §6.1 表又写 `Ash | Powder | 4.0 | 4000 (1/10)`、`Snow | Solid | 3.0 | 3000 (3/40)`；RON 样例 leaves `flags: []`。按现表 24 元素过不了 `validate()` 规则 5 | 19 自洽 | 三选一并全链同步：① Ash/Leaves 归 `Powder`（或补 `STATIC` 并删 §6.1 速度）；② Snow §2.4 速度改 3000（并保留规则 5 例外）或 §6.1 改 0；③ 规则 5 的例外名单与 24 行表/RON/§6.1 一致；T-ELEM-01/03/18 夹具同步 |
| V-22 | 19:543-550、819（另 21:409） | `SALT_ELEM_OP` 被 19:819 `ElemOp.density_pm` 与 21:409 使用，但 §4.3 `SALT_*` 清单只有 1–8，**没有 `SALT_ELEM_OP`** | R0 `C-02/HASH-01`（每个调用点固定 SaltTag，不得依赖调用顺序） | §4.3 增 `pub const SALT_ELEM_OP: u64 = 9;`（固定标签）并注明由 21 引用；D-19/§14 M-19-07 清单同步 |
| V-23 | 22:416 vs 595 vs 643 | 晋升伪代码 `else if importance >= 40 → tier = Minor（默认）；importance ≥ 70 → tier = Important`；但 §5.1 分档表“70–84 永久候选 → 编年史 **Permanent**（默认）或 Important（按 08 种类）”，§5.4 参数“永久/世界级阈值 70 / 85” | 22 内部规则自相矛盾 | 统一：伪代码改 `importance ≥ 70 → tier = Permanent（默认；若 kind 按 08 归 Important 则 Important）`，或按 §5.1 明确 70 阈值默认 Permanent；T-HS-06/13 边界同步 |
| V-24 | 22:67-83 | `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct HistoryEvent { actors: SmallVec<ActorRef, 4>, tags: EventTags, … }` —— `SmallVec` 非 `Copy`，伪代码不可编译 | 代码可施工性 | 去掉 `Copy`（或改借用/索引视图）；`EventTags` 若非 Copy 同样处理 |
| V-25 | 22:900、911 | Genesis 派生式与 R0 §2.4 槽公式不一致：R0 `StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot as u64, Tick(0), GEN_STAGE_SALT)`；22 写 `stream(seed, WORLDGEN, 16, Tick(attempt), GEN_HISTORY_SALT)`（tick 用 `attempt` 而非 0、salt 改新名） | R0 v0.3 §2.4:454（`GEN_STAGE_SALT`、槽 0–15/16–31） | 改为 `stage_seed = derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`（登记槽 16 后），再 `attempt_seed = derive_seed(stage_seed 或 stream(seed, WORLDGEN, 16, Tick(0), GEN_HISTORY_SALT + attempt))` 显式定义；O-22-01 随 R0 登记关闭 |
| V-26 | 22:1062、1363（O-22-02）、1377（O-22-16） | “13 §5 仍写 `WHEEL_BUCKETS=1024`”已过时：13:442/446 已按 R0 v0.2 `WHEEL-01` 改为 **4096**（13:939 已关 O-13-02） | R0 `C-02/WHEEL-01`；13 现状 | 删 22:1062 括号注；O-22-02/O-22-16 改为“已关闭：13 §5 已改 4096”；全章检索“1024 桶”仅保留历史说明 |
| V-27 | 19:971-972、1135 | `CoarsePersist` 字段和 ≠ 24 B：`air` vx/vy/p(6)+smoke/hum/flags/pad(4)=10 B；`heat` temp_cx10(2)+pad[6](8)=**18 B**，却写“每粗格 24 B”“64×24=1,536 B/块”并按 1,536 B 估体积 1.5 MiB | 19 内部/数值一致性 | 二选一：把 `CoarsePersist` 补齐到 24 B（显式保留填充/字段，如 `heat: pad[12]` 或 `reserved:[u8;6]` 在 air 侧）并保留 1,536 B；或改 18 B→64×18=1,152 B/块并同步 §10.1/D-19-06 体积估算（最坏 1.125 MiB） |
| V-28 | 19:820 | `ElemOp.temp_cx10: i16` 注释“写入格初温（None → 元素默认温）”——类型非 `Option`，语义矛盾 | 代码可施工性 | 改 `temp_cx10: Option<i16>`（或加哨兵值并删 None 措辞）；`apply_elem_ops` 伪代码同步 |
| V-29 | 18:232、19:5/1121、22:1300；19:953/986、10.2 | 三章仍把 R0 写为 **v0.2**（盘上已是 v0.3，19:36 落盘）；19 未吸收 v0.3 `C-01/INV-09`（**懒层哈希规范化**：已分配全零暖层/元素层块按未分配处理，`elem_empty_hash_equiv`、`SPARE*` 恒 0；19 §10.1/10.2 仅引 `INV-06`/`W-06`） | R0 v0.3 §0/§1.4/§1.7、`R0-DEC-19` | 三章版次引用改“R0 v0.3”；19 §10.1/§10.2/§11 引 `〔R0:C-01/INV-09〕` 并把 `elem_empty_hash_equiv` 纳入 T-ELEM-15/T-ELEM-12 断言；§10.2 说明 `kind=Empty` 全空块≡未分配 |
| V-30 | 18:116（§3.1）、305（O-18-08） | §3.1 的 `impl_tasks.csv` 快照滞后：盘上现为 `i1-wbworld fixed(d795002;67tests)`、`i3-wbsim done_pending_review(284505e)`、另有 `i3-wbpath`/`i1-wbelem`/`i4-wbsave` dispatched；18 仍写“`i1-wbworld`（done_pending_review）… `i3-wbsim` 已派发”；O-18-08 称“13 §1.4 待同步 M-01”，但 13:73 已有 M-01 注（并已改 4096） | `workspace/state/impl_tasks.csv`；13:73/442 现状 | 18 刷新 §3.1 表（或注“快照时点 2026-12-17 19:35，最新以 `impl_tasks.csv` 为准”）；O-18-08 改“13 §1.4 已落 M-01 注；仅剩 01/16/20 正文核对”（如仍有）；O-18-07（rust-toolchain.toml 仍 `channel="stable"`）保留有效 |

---

## §3 数字与状态戳问题（N-11…N-20）

- **N-11（PASS，核对记录）**：19 §9.4 的 EV-P01…P06/P16 逐项与 `evidence-ledger.md` §7.2 一致——EV-P01 1.79 ms（p95 2.47–2.71、max 3.57、1.71 ns/格）；EV-P02 7.74（干净两次 7.45–7.74、1.85 ns/格）；EV-P03 0.408（15.7%、4.3×）/静止 2.1 µs/顶部降雨 0.773（29.3%）/笔刷 0.080（3.8%、24.5×）；EV-P04 0.982（8.3%、8.3×）/8.1 µs/0.124；EV-P05 2T 1.19/4.42、4T 0.696/2.40、8T 0.404/1.38、20T 0.295/1.03；EV-P06 0.405/0.752；EV-P16 11 单测全过。全部带 `【原型实测·开发机】[原型未迁移]` 与 fixture/主机/差异（19:924-936）✓。
- **N-12（P1 并入 V-20）**：weather-elem 源数字（`prototype-results-weather-elem.md` 表 1–4）：dense N=64,000（平均元素 55,283、活跃块 176、粗格 11,544）grid P50/P95 **4.956/5.987**；dense N=16,000（13,714、97 块）**1.487/1.731**；强制粗格 16k **0.260/0.321**；dense 64k+强制粗格 16k **5.126/6.026**；scattered 64k（活跃 1,024 块、backlog 49,536）**8.779/10.423**；天气 P95 **0.1352**@1024²（平均 0.0134；集中执行≈1.3 ms）；灾害 5 类各 1 **0.060/0.120**、20 个 **0.191/0.296**（budget_exceeded 8/tick）；确定性 600 tick 0 不一致、最终哈希 `0xd90cc1b67cbb9f67`。21:1213 引用与源逐项一致 ✓；13 §2.4/O-13-13 一致 ✓；**19 全章未引用**（V-20）。
- **N-13（P2）**：22:623-630 `salience_q12` 权重 Q12 常数 `1434+819+614+410+410+410 = 4097`，比 4096 多 1（由 0.35/0.20/0.15/0.10 四舍五入造成）；外层 `clamp(0,4096)` 兜底不致越界，但建议加一行注“舍入和 4097，按 clamp ≤4096”，并在 T-HS-14 覆盖全权重 1.0 边界。
- **N-14（P2）**：`year` 类型两处不一致：22:962 `WorldDate.year: u32`，08:999 `ChronicleEntry.year: i32`（22:385 复述为 `i32`）；建议统一为 `i32`（或 `u32` 并在 08/22 注释同一类型）。
- **N-15（P2）**：22:659/885 写“**42 份材料**中 Story Sifting 零实现”，项目目标清单为 43 份（`workspace/manifest.json`/`所有需调查的目标.txt`）；若口径是“42 份可检索报告”请在首处注明（如“42/43 份可检索材料”），否则改 43。
- **N-16（P2）**：22:1235（T-HS-28）写“P95 ≤0.10/0.15 ms 目标”，把 R0 `BUD-EVT` 的“常规 0.10 / 峰值 0.15 ms”与 P95 混写；9.1 表已写对（22:1058），测试行改“常规 ≤0.10 ms / 峰值 ≤0.15 ms（`BUD-EVT`）”。
- **N-17（PASS，核对记录）**：18 的代码事实数字与盘上一致——`game` 10 crate（7 内核+2 视图+`wb_headless`）、`wb_core` `393da1a`、CI 三 job（fmt/clippy/test，`game/.github/workflows/ci.yml`）、`game/docs/` 7 份、`rust-toolchain.toml` `channel="stable"`、`impl_tasks.csv` 快照滞后见 V-30。
- **N-18（PASS）**：19 的 `[设计]`/`[设计估算]`/`[推算]`/`[本稿推断，待验证]` 标注完整；9 项基准全 `[未运行]`（19:1050-1062）；未发现把设计估算写成实测/达标（例外是反方向的 V-20：已有实测却仍称“未实测”）。19:1091 引 R-WG/专题 03/项目锚点与 evidence-ledger 口径正常。
- **N-19（PASS）**：22 全部测试/基准/S0–S4/`validate` 标 `[未运行]`（22:1202、1278、1106-1109）；明确引 EV-P14 只作“存档编码/校验参照、非历史子系统实测”（22:1110/1278）；未将原型数字当历史实测。22 §9.3 子分配全 `[设计估算]` ✓；§9.2 容量全 `【推算】`/`[设计估算]` 且明示 100 年账本超 8 MiB 门禁 ✓。
- **N-20（P2，汇总）**：audit 无戳数字每章 1 条汇总——18=24（20 行）、19=220（101 行）、22=238（126 行）；逐条抽查多为表内参数/设计初值（已带表题来源或 §2.4 数值来源注）或“§/条号/编号/年份”被启发式命中，属工具误报为主；建议 R2 全量时由各 owner 在表题补 `[设计初值]`/`〔R0〕` 戳即可，不逐格加戳。

---

## §4 各章 audit 结果（`node workspace/scripts/audit_blueprint.mjs --doc NN`，2026-12-17 复跑）

| 章 | 实际文件（落盘路径） | CJK/下限 | audit E | audit W | 错误归类 | 警告归类 | 备注 |
|---|---|---|---:|---:|---|---|---|
| 18 | `…/18-启动提示词.md`（平铺） | 9,170/2,000 | **1** | 2 | `not_found_as_fact` ×1（L317） | 无戳数字 24（20 行）；`not_found_mention` ×1（L149） | L317 为「读完必须能回答」问句 `【未找到依据】 与 [未运行] 怎么处理？` 的引用，**误报**；L149 是纪律表合法提及 |
| 19 | `…/19-元素与网格物理(CA/气压/热/化学).md`（**嵌套目录**：`19-元素与网格物理(CA` / `气压` / `热` / `化学).md`） | 18,070/6,000 | 0 | 10 | — | 无戳数字 220（101 行）；`term_review [old-16b-manual]` ×9（L17、63×2、65、867、1097、1101、1151、1158） | 9 条 `16 B` 全部是“不占 16 B 热层/与 16 B 注册表一致”的合法表述，人工复核无问题；锚点 68/失效 0；C/GAP 4/4（A-01/A-02/A-03/GAP-12）；headers/sections OK |
| 22 | `…/22-宏观历史与涌现叙事.md`（平铺） | 19,136/5,000 | 0 | 1 | — | 无戳数字 238（126 行） | 锚点 5/失效 0；跨章引用 1（“见 21 章”，OK）；C/GAP 2/2（GAP-06/GAP-20）；headers/sections OK |
| **合计** | — | — | **1** | **13** | 18: 1 条误报 | — | 0 结构 error（误报除外）；0 失效锚点；0 失效跨章引用 |

- **18:317 处理建议**：将问句改为不出现字面量 `【未找到依据】`（如“查无依据的戳记与 `[未运行]` 怎么处理？”），或在 `audit_blueprint.mjs` 的 `not_found_as_fact` 规则中豁免“问句/引用反引号内”语境；**不建议**为此改语义。属机械修（P2，不单列 V）。
- **19/20 嵌套文件名问题的处理建议**（对 19 本章，兼及 20）：
  - 事实：19 章实际为目录链 `19-元素与网格物理(CA/气压/热/化学).md`（即 `19-元素与网格物理(CA` → `气压` → `热` → 文件 `化学).md`）；20 章同形态（`20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`）。两份 `*.fusion-notes.md` 平铺在草案根。`audit_blueprint.mjs` 用 `draftDir + '/' + ch.file`（`ch.file` 来自 `workspace/state/blueprint.json` 的 `planned_new_chapters`）拼接，因此在 Windows 上能穿透嵌套目录读到文件、输出 `relFile` 字面路径，audit 0 error 正常；但目录层级对索引、`ls`、打包与人工查找不友好。
  - 建议（主进程/00 维护者裁决，O-18-04）：① **方案 A（推荐，趁 R1 末改名）**：改为不含 `/` 的平铺文件名，如 `19-元素与网格物理(CA-气压-热-化学).md` / `20-内容数据大全-生物图鉴与交互规则(数百种生物-几万条规则).md`；**同一提交**内更新：`workspace/state/blueprint.json` `planned_new_chapters`、18 §2.2（19/20 行）与 O-18-04、17 §2/§6.2/§9、00 §3 文档地图（R1 落盘时）、26/27（落盘时）与本报告及 `r1-open-items-triage` 等引用；`audit_blueprint.mjs` 无需改（读 `blueprint.json` 驱动）；保留旧嵌套目录一份 `MOVE_NOTE` 或在 00 变更记录留痕。② **方案 B**：R1 期间冻结现状（不动文件），仅在 18/O-18-04 写清“相对路径字面即嵌套目录”，R4 统一重命名；代价是后续所有脚本需继续依赖字面路径。不可只移动文件而不改 `blueprint.json`（否则 audit 报 `missing_file`）。

---

## §5 建议处置（按优先级）

### P1 — 发给 owner 一次性修订（可与 R2 全量并行）
1. **19 章**（owner R1-CH19）：
   - V-19：`field_cell=8`/O-19-02 → `CELL=4` 冻结（R0 v0.3 `SYS-0013`/`R0-DEC-20`）。
   - V-20：§9.3/§9.4/§15/O-19-01 补 weather-elem-bench 实测与“不达标、待裁”，对齐 13 §2.4/O-13-13 与 21:1213；删“不是实测”。
   - 与 04/21 会签 X-28（`IgniteCause`/`ExtCause`）、X-22（21:409 措辞）；与 20/02 会签 X-29（`ReactionTable` 改名）；向 12 提 X-20（`HeatSources` 段）、X-21（18C 子块+`elem_backlog_cursor`）。
2. **22 章**（owner R1-CH22）：
   - 改引 21 的 `ScheduledOp`（X-27，提 CONTRACT-CHANGE 加 `cause_event_id`）；`DoomStart/DoomEnd`→`DoomStarted/DoomEnded`（X-30，含内部 §6.6 对照）；`ChronKind`/4 字段请 08 合入（X-23）；14C 请 12 确认（X-26）；02 登记（X-24）。
3. **主进程/各 owner 会签项**：X-20、X-21、X-23、X-24、X-26、X-27、X-28、X-29、X-30（见 §6 裁决清单 2–7）。

### P2 — 留 R2 清单（机械修/低风险/文字）
- 19：V-21（元素表/规则5/§6.1/RON 统一）、V-22（补 `SALT_ELEM_OP=9`）、V-27（`CoarsePersist` 18 vs 24 B）、V-28（`ElemOp.temp_cx10`）、V-29（R0 v0.3 + `INV-09`/`elem_empty_hash_equiv`）。
- 22：V-23（70–84 tier 规则统一）、V-24（去 `Copy`）、V-25（Genesis 派生式）、V-26（关 O-22-02/O-22-16）、V-29（v0.3 版次）；N-13（salience 4097 舍入注）、N-14（`year` 类型）、N-15（42 份材料口径）、N-16（T-HS-28 措辞）。
- 18：X-32（13“唯一来源”措辞、v0.3 版次）、X-33（并行上限占位写清 00 §6 现文 ≤9）、V-30（§3.1 现状表刷新/O-18-08）、18:317 问句改写（audit 误报）。
- 跨文件（非本章 owner，主进程）：X-31（COLLAB/IMPLEMENTATION_PHASE_PLAN/`game/Cargo.toml` 仓库 URL）、X-32（13 头部/D-13-02 旧文）、X-34（Gen_history 槽登记）。

### 进入 R2 全量结论
- 18 / 19 / 22 **可进入 R2 全量**（无 P0；P1 各 1–2 条就地改，跨章项由主进程在 §6 裁后回写）。

---

## §6 需主进程裁决项

1. **weather-elem 实测 vs R0 `C-04/ENV-02`/`STG-2B`/`ENV-04`**（r1-ch13 19:45 INBOX 同题）：1024² 活跃元素 64k 实测 4.956/5.987 ms（超峰值 ≈9–10×）、16k 1.487/1.731 ms、粗格 16k 0.260/0.321 ms（16k 与 `ENV-04 ≤0.10 ms` 二选一）；建议裁：① 降 1024² 活跃元素上限至 ~8k–12k/tick + `elem_backlog`/`coarse_backlog`，或 ② `STG-2B` 峰值上调 2–5 ms 并重分配（`PB-02` 单步 4 ms 需联动），或 ③ 保留 64k 为欠账轮转上限、预算只作降级触发（与 `DEG-02` 一致）；同步 `R0-OPEN-02`/GAP-P15 状态、19 O-19-01、13 O-13-13、21 O-21-01 与 evidence-ledger EV-P 号（EV-P36+）。
2. **`IgniteCause`/`ExtCause` 归属与变体全集**：19 定义（5 变体）vs 04 使用（Power/Lightning/Lava/Meteor/Ember/Dragon/Human/Manual）vs 21 `IgniteCause::Lightning`；建议 04 为 owner（`BurnState.cause`），19/21 引用；`ExtCause` 并入/对齐 04 `ExtinguishReason`。
3. **类型同名/同主消歧**：`Reaction`/`ReactionTable`（19 元素反应 vs 05/20 生物关系表，02 行 58）；`ScheduledOp`（21 owner vs 22 自建，是否允许 22 新增 `cause_event_id`/`salt_tag`）；建议 21 的 `ScheduledOp` 收编 22 字段并把 `ScheduleCategory` 并入 21/08 枚举。
4. **`HeatSources` 与 18C 子块登记**：`HeatSources` 存 18C 还是 16C/18B（02:267 写 18B/16C，19 建议 18C/16C，12/R0 未列）；`FieldBlockRec`/`BridgeRec`、`chunks_state.elem_backlog_cursor` 是否入 R0 `SAVE-18C/10`（决定 `world_hash` 覆盖面）。
5. **`StageSeeds[16]`=`GEN_HISTORY` 槽**：是否登记（R0 §2.4 仅 0–15 有名字、16–31 预留）；并给统一派生式（`StageSeeds[16]` + attempt 派生）。
6. **02 类型登记簿批量补齐**：19 的 `ElemKind/ElemId/ElemProps/ElemLayer/ElemMoved/ElemBridge/BridgeOp/ElemOp/ElemView/AirCell/HeatCell/FieldPair`；22 的 `HistoryEvent/EventCategory/ObserverView/ImportanceScore/StoryPatternDef/StoryThread/StoryCard/WorldDate`；并修正 02:287 行 39 owner（`Event/EventKind`→06、`ChronicleEntry`→08）。
7. **22↔08/21 事实名**：`DoomStart/DoomEnd`→`DoomStarted/DoomEnded`（21 owner 名）；`ChronicleEntry` 4 字段与 `ChronKind` 追加由 08 R2 合入（`calendar/faith/deity/era`、`DoomOmen/Prophesy/KinSlain/DragonSlain/...`）；08 §9.3 改口。
8. **19/20 嵌套文件名**（O-18-04）：是否 R1 末重命名平铺（方案 A）或冻结到 R4（方案 B）；若 A，主进程在同一提交改 `blueprint.json`/17/18/00/26/27 引用。
9. **`CELL=4` 冻结 vs `field_cell=8`**（V-19）：确认首版只允许 `CELL=4`、2048²→512² 粗格 12 MiB；若仍想保留 2048² `field_cell=8` 选项须走 R0 变更并同步 `C-04/MEM`/`ENV-02`。
10. **18 占位与旧文同步**：O-18-02（00 §6 并行数：现文 ≤9 vs 建议实现期 ≤3/融合期 20–32；O-16-12）；X-31（`COLLAB_WORKFLOW` §一/§二/§五、`IMPLEMENTATION_PHASE_PLAN` §一、`game/Cargo.toml repository` 仍指 `new-worldbox-blue`，需改为 `new-worldbox-game`）；X-32/R0-OPEN-13（13 仍自称预算/分频唯一来源，18 照抄；按 R0 v0.3 三层分工统一）。

---

*审校：r2-early-review-wave34b 子进程（只读）；报告落盘 2026-12-17；未修改任何章节稿、CONTRACTS-R0、SHARED_CONTEXT 或其他文件（仅写本报告 + `-SUMMARY.md` 并追加 INBOX 1 条）。注：任务提到的 `r2-early-review-wave34.md` 在盘上不存在，本次沿用 `r2-early-review.md` 的口径与 X/V/N 编号续接（X-19…、V-19…、N-11…）。*
