# R1 接口差异扫描（R1-interface-diff）

> **生成**：R1 波 5 文档收口子进程，2026-12-17（盘上快照）。
> **输入**：28 章正文（`从零开始的全新worldbox文档大全（也是最初的草案）/00–27`，含 19/20 嵌套路径）的 `## 决策记录`、`## 调研依据`、`## 开放问题`、正文代码块/接口表；`synthesis/blueprint/r1-changes/CH-00…CH-27.md`；对照基准 `synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（下称 R0，行号为盘上行号）。
> **方法**：只读 Node 脚本抽取 + 人工抽样核对（未改任何章节）。抽取项：`struct/enum/type/trait` 定义处、`SystemId::*` 与 `SYS-XXXX`、`SAVE-NN`/「段 N」/子区号、预算数字（ms/µs/MiB）、`StateHash`/`world_hash`/`HashCadence`、`V0–V4`/`M0–M14`/`C1–C6`/`A1–A3`、测试 ID 族。行号为扫描时盘上行号，R2 引用前请按当时文件复核。
> **状态口径**：**一致** = 与 R0 v0.3.1 不冲突；**偏离** = 与 R0 现行条文冲突或仍用已废弃口径（给章:行）；**待 R2 核对** = 两可/缺结构/开放问题未关闭，需 R2 裁决或 R0 v0.4 更新。

---

## 0. 结论速览

| 类别 | 一致 | 偏离 | 待 R2 核对 |
|---|---:|---:|---:|
| 类型名（R0 TYPE-01…35 + 关键章内类型） | 21 | 4（DIF-01/06/07/10） | 4（DIF-08/09/11 + `Chunk` 156 B 断言） |
| `SystemId` 命名 | 74 行全表无未知核心名（`SystemId::*` 0 个未知、`SYS-XXXX` 0 个越表；`SYS-8000` 为 Mod 区间合法） | 0 | 0 |
| 存档段号（0–22 + 子区） | 0–22 唯一口径；旧 23–28/段 26 仅出现在 deprecated 语境 | 1（DIF-12：04 仍写 16E/18B） | 3（DIF-11/18 + 19 的 `HeatSources`/`PendingBridge` 归属） |
| 预算数字引用 | 2.32/4.00、0.55/1.10、0.80=0.30+0.50、0.50=0.20+0.30、PathQueue 1.0 峰值/0.20–0.40 摊销、`BUD-GEN` 300/100 等均与 R0 C-04 一致 | 0 | 4 组残留（DIF-17：O-13-13/O-13-14/O-20-04/O-26-08） |
| `StateHash`/`world_hash`/`HashCadence` | M-08-2 两级口径在 00/14/16/23/24/26/27 一致 | 1（DIF-05：12:617 每 50 tick 比 `world_hash`）+ R0:747 字面残留 | 2（12 未落 `HashCadence` 结构；O-26-03/O-16-14） |
| V0–V4 / 里程碑 ID | `V0–V4` 唯一（16 owner，26 旧 V1–V6 仅映射表） | 2（DIF-04：旧 `M10–M14` 仍被 24 章操作引用；DIF-15：16 仍写「26 V5/V6 子集」） | 0 |
| 测试 ID 族 | 主族齐全（`T-WG/T-ECO/T-HS/T-WX/T-HZ/T-PW/T-MY/T-CV/T-PF/T-PERF/T-REF/T-ELEM/ART-T/LLM-T/CN/FT/DA/AP/PF`） | 1（DIF-16，含 3 子项：`M25-*`、`MUST-<NN>-xx` 别名未回填；`T-MILE-*` 未入 14 命名空间表） | 1（`WX-xx` 研究号与 `T-WX-xx` 测试号并存） |

> **偏离合计 11 条（DIF-01…07、10、12、15、16）**；**待 R2 核对 7 条（DIF-08、09、11、13、14、17、18）**；共 18 条。其中影响跨章实现契约的优先项：DIF-01（Wake owner）、DIF-02（DetL 命名，12 为 owner 章仍写 L1/L2/L3）、DIF-05（12:617）、DIF-06（Event/EventKind owner）、DIF-07（`Item` 字段副本）、DIF-04（旧里程碑 ID）。

---

## 1. 类型名对照

### 1.1 指定必查类型（12 个）

| 类型 | R0 位置 / owner | 章:行（定义处） | 状态 | 备注 |
|---|---|---|---|---|
| `TerrainBase` | R0:36–58（C-01/H-01…H-12，`wb_world::chunk`，owner 03） | 03:153–169（12 字段、`#[repr(C)]`、`size_of==16`、`offset_of(owner)==12`） | **一致** | 字段/偏移与 R0 §1.2 逐项一致；`state` 火/冰权威、`flags` 无火/冰位；03:205 访问器门控 |
| `Chunk` / `ChunkHot` | R0:110–119（C-01/W-06/INV-02）；02:261 登记 156 B/块 | 03:875（`ChunkHot`）、03:882–891（`Chunk{hot, elem, territory, revision, dirty, active, last_tick, mode}`） | **一致（附待核对）** | 02:261 与 03:271 写「156 B/块」；`Chunk` 含 `Option<Box<ElemChunk>>`/`Option<Box<TerritoryChunk>>` 指针（16 B）+ 字段（8+128+1+8+1），未见 `size_of::<Chunk>()` 断言 → 待 R2 以断言核定（DIF-18） |
| `EcoDynamic` | R0:112（C-01/W-01，64×64，2 B/格） | 04:66–81（`EcoDynamic{grazed:[u8;ECO_CELLS], recover:[u8;ECO_CELLS]}` + `EcoBlock{core,aux}`） | **一致** | 2 B/格基础 + 可选 aux；`core=None≡全零`；写入口 `set_grazed/set_recover` |
| `ElemChunk` | R0:113（C-01/W-02，4 B/格，32×32） | 19:116–126（`kind/aux/temp_cx10` 各 1024；`size_of==4096`；瞬态 `ElemMoved` 128 B 19:127–129） | **一致** | 持久 4096 B + 瞬态 128 B 与 R0 `K-03`/`INV-07` 一致；`moved` 不入档/不入 `world_hash` |
| `Wake` | R0:574「`Wake` 由 09 权威定义」 | 07:61（`enum Wake{At,FreeAt,SupplyAt,Path,Vessel,Worker}`）；02:311 登记 owner=07；09:82/1217 让位 07；27:313 T215 | **偏离（R0 未更新）** | DIF-01：R2 early X-04 已裁 owner=07、02 登记簿行 63 已改；R0:574 仍写 09 → 待 R0 v0.4 改「07」 |
| `PassGrid` / `Reach` | 02:299（owner 09，R0 未单列 TYPE） | 09:291 `pub trait PassGrid`；`Reach{Found,No,Unknown}`（09:436/1170，旧 `Reach::Yes` 已改名） | **一致** | 旧名 `Reach::Yes` 仅见 09:436/1170/1227、27:313/775 的改名/开放项语境 |
| `Ledger` | R0:612（C-03/SAVE-16，16B `ecology_state`，T-03）；C-15 | 04:748–762（13 列：opening/births/released/immigrated/closing + harvested/predated/starved/aged/environment/culled/accident/emigrated；`Ledger::check`） | **一致** | 13 列与 `kill` 唯一入口一致；04 的段归属说明过时见 DIF-12 |
| `HealthState` / `MoodState` / `Persona` | 02 登记簿（06 owner；R0 TYPE-01…35 未单列） | 06:575（HealthState）、06:189（MoodState）、06:175（Persona）；06:186–192（SkillSet/RelGraph/Thought/MemorySlots/Memory） | **一致（附待核对）** | 均只在 06 定义一次；02 登记簿登记 06 稀疏组件；待 R2 确认是否在 R0 §3.2.1 补登记行（DIF-18） |
| `HistoryEvent` / `StoryCard` | R0:617（SAVE-21 叙事段引用 `NarrativeRecord`）；22 owner | 22:68–83（HistoryEvent）、22:727–737（StoryCard）；22:194（`EventLog`） | **一致** | `HistoryEvent.event_id: EventId`、`facts_hash` 入 `world_hash`、`narrative_ref` 不入；`StoryCard` 不入 `world_hash`（22:740） |
| `NarrativeLog` / `NarrativeRecord` | R0:617（C-03/SAVE-21：`Vec<NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}>`） | 24:199–213（`NarrativeLog{schema_version, records: Vec<NarrativeRecord>, briefs: Vec<ChronicleBrief>, meta: NarrativeMeta}`）；24:159 `NarrativeRecord` | **待 R2 核对** | DIF-11：R0 SAVE-21 只列 `Vec<NarrativeRecord>`，未含 `briefs`/`meta` 侧车；CH-24 已记「段 21/22 侧车待 R2」；22:1039 已对齐 24 |
| `PatchOp` | 02 登记簿行 57（owner 23）；R0 TYPE 表无单行 | 23:588–590（8 类闭集补丁）；20 已用 `overlay_ops`（20:108/115/168） | **待 R2 核对** | DIF-09：M-08-6 已裁 `PatchOp` 专指 23、20 改名 `overlay_ops`（20 已改）；23:590 注仍写「20 章 R2 改名」→ 措辞过时；建议 R0/02 补一行登记 `PatchOp`/`OverlayOp` |
| `ArtDef` | 02 登记簿行 59（owner 25/20）；R0 TYPE 表无单行 | 25:11/221/1023（`ArtDef{template, palette_series, parts, scale, anims, hit_body}`）；20 样例 `art:(template,tier,size_cells)` | **偏离** | DIF-10：20 样例与 25 `ArtDef` 字段不一致（25:1138 Q-25-04 已列）；20:107 写 `art` 片段待对齐 |

### 1.2 其余 R0 TYPE / 章内关键类型

| 类型 | R0 | 定义/登记处 | 状态 | 备注 |
|---|---|---|---|---|
| `Command` / `Issuer` / `CommandBatch` / `BatchHeader` | R0:543–544（TYPE-15/16） | 12:255–266；02:387–390 | **一致（附待核对）** | `CommandKind` 在 12:258–266 追加 `Player/Mod/Narrative/Net`；R0 TYPE-15 注「12 章扩展的动作类 `CommandKind` 归 12 章，R2 复核」→ 待 R2 核对（DIF-18） |
| `Receipt`（命令回执） | R0:534（TYPE-06，`Applied/Refused/Duplicate/Undone`） | 未在章内重定义（02/12 引用）；07:55 定义保管回执 `Receipt{op, lot, accepted, blocked, wake}` | **待 R2 核对** | DIF-08：同名不同义（07 保管回执 vs `wb_api::Receipt`）；02:310、27:314 T214 已注明；建议 R2 改名 `CustodyReceipt` 或强制限定名 |
| `StateHash` / `PartsHash` | R0:545（TYPE-17）；R0:253（SYS-0086） | 02:296 登记；12:503/712 描述；无 `struct` 定义（wb_api 权威） | **一致（附待核对）** | 12 未给 `HashCadence` 结构（DIF-05） |
| `PowerOp` / `RefuseReason` / `FxEvent` / `Observation` / `Intent` / `HookHost` / `HookId` / `SaveSectionProvider` / `EntityView` / `Cue` / `TargetRef` / `Aabb` / `Cell` | R0:532–551（TYPE-04…22） | 不在章内重定义（符合 C-07）；`HookId` 在 23 定义；`Cell`/`Layer` 在 02:167–168；`OrderKey` 02:172 与 12:162 同字段 | **一致（附待核对）** | `OrderKey` 双处定义（02/12 字段相同）→ 待 R2 标引用/去重；`Tool` 在 07 为业务类型（≠ `wb_api::Tool` TYPE-10），属同名风险，待 R2 确认 |
| `Location` / `Item` / `ItemTrack` / `ToolItem` / `EquipSlot` | R0:563–573（TYPE-23…26、35） | 07:27（Location 7 变体）、07:39（Item 含 `track/quality/durability/max_durability/spoil_at`）；02:219（Location 一致）、02:228（Item 缺 `track` 等字段） | **偏离（02 副本）** | DIF-07：02:228 的 `Item` 是过时副本（缺 5 字段）；02 自己声明「字段细节由 owner 章定义」 |
| `BlueprintDef` / `RecipeDef` / `Stockpile` / `AcceptFilter` / `WorkOrderDef` / `JobStep` / `Reservation` | R0:566–570（TYPE-27…31） | 07:624/690/235/317/388 等 | **一致** | 07 单一定义；02 登记 |
| `TerritoryField` / `ProminenceCell` / `Price(i64)` / `GoodMap` | R0:571–572（TYPE-34/35，v0.3 `Price(i64)`） | 08:1067/1104/272/267 | **一致** | 08 单一定义；`GoodMap` 16 商品冻结/扩展上限 24 |
| `WeatherState` / `Hazard` / `WeatherKind` / `HazardKind` | R0:212–215（SYS-0015/0016）；R0:812 | 21:156（WeatherState）、21:316（Hazard）、21:86–92（WeatherKind 13 / HazardKind 14 判别值） | **一致（附待核对）** | `HazardKind` 14 值与「9/10 类」计数口径不一致（DIF-13） |
| `Event` / `EventKind` | R0 未单列；00:102 定 owner=06 §5.1（`HistoryEvent`/`EventCategory` 归 22） | 06:853–854 定义 `Event`；06:874 扩充 `EventKind`；22:21/71 不重定义 06 `Event/EventKind`；02:287/397 写「`Event`/`EventKind` 由 22 章定义」 | **偏离（02 过时）** | DIF-06：02:287、02:397 与 00:102/06/22 冲突；另 27:1354 O-22-06 `EventKind` 缺 story-visible 词汇待 R2 |
| `GroupAgent` | R0 未列；02:317 行 69「待主进程裁决（06 自建；建议 06）」 | 06:280 待 02/12 确认登记 | **待 R2 核对** | 06/13/08 已消费；R2 定 owner 并写 02 登记簿 |
| `FaithState` / `FaithWorld` | R0:881（R0-DEC-06：FAITH 结算 owner=21） | 08 §4.2 定义 `FaithState`；21:1275 O-21-03 新增 `FaithWorld` 为世界级 `favor` 权威 | **待 R2 核对** | 08/02/27 注释统一（R2 对照 08 §4.2 与 21 §5.3） |

---

## 2. `SystemId` 命名

- **R0 全表**：`C-02/SYS-0001…SYS-0094` 核心 73 行 + `SYS-8000`（`MOD(id)`，`0x8000–0xFFFF`）= 74 行（R0:189–270）。保留区 `0x0005–0x000F、0x001A–0x001F、0x0022–0x002F、0x0035–0x003F、0x0041–0x004F、0x0055–0x005F、0x0079–0x007F、0x0095–0x009F`。
- **扫描结果**：
  - 28 章 + 28 份 CH 中 `SYS-XXXX` 引用全部落在 R0 总表或 `SYS-8000` Mod 区间；**0 个未知编号**。
  - `SystemId::NAME` 形式出现的名字中，不在 R0 全大写表者仅：`SystemId::Fire`（12:143，旧名说明语境）、`SystemId::BATTLE`（27:326 术语「Army/Battle」非 SystemId 枚举，属误匹配）、`SystemId::Rule`（27:972 D-20-10「不另造 `SystemId::Rule`」、27:1338 O-20-05「`SystemId::Rule` 无此号 → `PLANNING`+`SALT_RULE`」——否定语境）。
  - 旧别名 `WORLD_GEN/WorldGen/Fire/Wind/Steer/Ignite/Spawn/PathTie/Rumor/ContentGen/Doom/Relation/Mood/Repro/BATTLE` 仅出现在 12:143、12:719、27:326、27:585、02:482/496 的别名/废弃说明语境，**无章内当作现行 `SystemId` 使用**。
  - `SYS-008B..0094`（WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM/RELATION/MOOD/REPRO）在 02 总表、13 `FD-*`、21/19/06/20 等引用一致。
  - `MOD(id)` 分配规则（`(topo_layer, mod_id)` → `0x8000..`，入段 17 `mods` 与 `content_hash` 元数据）：23:565/1358、02:531、R0:192 一致。
- **结论：一致（偏离 0，待核对 0）**。唯一提醒：21:1259 `M-21-14` 声明「`SystemId` 全部取 R0 v0.2」，R0 已到 v0.3.1，语义未变（仍为 74 行）→ R2 可顺手改引用版本号。

---

## 3. 存档段号（0–22 + 子区）

- **R0 现行**：段 0–22 唯一（R0:589–624）；`16B ecology_state`（`Ledger`/`corpses`/`meals`/`detritus_pool`，v0.3.1 T-03）、`16C` 天气/灾害/`ScheduledOp`/`PowerState`、`16D` 信仰/神话、`18B` 暖层（`Burns` 稀疏）、`18C` 元素层、`18D` `edit_log`/`resources`/`gen_meta`、段 11 `jobs_ops`（`ops` 窗口）、段 17 `mods`、段 19 `patches`、段 20 `mod_data`、段 21 `narrative_log`、段 22 `external_inputs`、段 14 `facts`、段 12 `beliefs`、段 8 `kin_edges`。
- **扫描结果**：
  - 00/02/03/04/07/12/13/16/19/21/22/23/24/26/27 均按 0–22 引用；`16C/16D`、`18C`、`18D`、`11`、`16B` 引用一致（12:336 段 14、12:274 段 21、13:413 段 21、22:239 段 21/240 段 22、23:565 段 17、24:673 段 21/22 等）。
  - 旧段 23–28 / 段 26 仅出现在 deprecated/作废语境（12:720、27:285/586/739/1138/1314、07:106/1065/1076/1134、04:1341 提及旧「段 27 ecology」已作废）→ **一致**。
  - **DIF-12（偏离）**：`04:1317`（`M-04-28`）与 `04:1341`（开放问题 9）仍写 `Burns/Ledger/corpses/meals/detritus_pool` 入 **16E/18B** 子区并注「R0 v0.2 未定 / 待 12 owner 登记」；R0 v0.3.1 `SAVE-16`（R0:612）已定 `Ledger/corpses/meals/detritus_pool` → **16B `ecology_state`**、`Burns` → 18B。→ 04 待 R2 更新并关闭该开放问题。
  - **DIF-11（待 R2）**：R0:617 `SAVE-21` 写 `Vec<NarrativeRecord{…}>`；24:199 `NarrativeLog` 多出 `briefs`/`meta` 侧车（CH-24 自记待 R2）；22:1039 已注明侧车对齐待 R2。
  - **待 R2**：19 章 `HeatSources`/`FieldBlockRec`/`PendingBridge` 未单列 12 章段（19 CH 汇总行与 O-19-05/O-19-06：建议 18C 子块或 16C，均入 `world_hash`）→ 需 12/R0 定；21 章 `ScheduledOp` 随 16C（22:1062/23 与 R0 `SAVE-16` 一致）。
  - `04:1341` 另提「16E 可选世界规则」——R0 `SAVE-16` 确有 `16E 可选世界规则`，但 `Ledger` 等不归 16E（同 DIF-12）。
  - `06`/`08` 的 `kin_edges` 段 8、`Market/GoodMap` 段 16B、`BeliefStore` 段 12 引用一致（R0:599–612）。
- **结论**：1 条偏离（DIF-12）、3 条待 R2（DIF-11 + 19 段归属 + 21 `FaithState` 子区注释见 DIF-18）。

---

## 4. 预算数字引用

- **R0 C-04 v0.3.1 基准**：1024² 默认档单步常规 **2.32 ms** / 峰值 **4.00 ms**（P95≤4、P99≤8，R0:642–662）；阶段：1 Command 0.02/0.05、2a 0.30/0.60、2b 0.25/0.50、2 合计 0.55/1.10、3 Perception 0.40/0.70、4 Planning 0.50/0.80（4u 0.20/0.30 + 4p 0.30/0.50）、5 Adjudicate 0.15/0.25、6 Move 0.25/0.40、7 Cycle 0.20/0.30、8 Event 0.10/0.15、Publish 0.15/0.25；512² 峰值 2.00、2048² 峰值 8.00；PathQueue 1.0 ms 峰值上限/硬守卫、常规 0.20–0.40 摊销；天气子帽 ≤0.13 ms（`ENV-01`）；2b 活跃元素格 ≤64,000/tick、粗格 ≤16,000/tick（`ENV-02`）；`BUD-GEN` 300/100 ms（8T）、512² 60/25、2048² 1200/450；`BUD-SCRIPT` 0（条件预留 ≤0.4 ms）；`BUD-CMD` 0.02/0.05。
- **扫描结果（一致）**：
  - 00:83（2.32/4.00、0.80=0.30+0.50、PathQueue 1.0/0.20–0.40）、01:（2.32/4.00 只引 13）、13:58/100/106/107/124/856（全表与 R0 逐项一致，含 2b 0.25/0.50、2 合计 0.55/1.10、4u 0.20/0.30、4p 0.30/0.50）、21:1010/1258（2.32/4.00、2a 0.30/0.60、天气子帽 0.13）、22:1059、23:1257（`BUD-CMD` 0.02/0.05、`BUD-SCRIPT` 0）、26:260/268（`BUD-GEN` 300/100 等）、05:882、06:842、07:1012、09:1085、08:1306（0.35/0.40 旧数已作废）、19、20（0.35–0.7 标 `[设计估算]`）等。
  - 13:128 明确 06 0.55 / 07 0.45 / 08 0.40 为「R-HL 参考初值，非 R0 冻结行」；07:1012/1127、06/08 引用一致。
  - 时间轮 `WHEEL_BUCKETS=4096`：13:447/857、22:1062、27:279 一致（R0:430 `WHEEL-01`）。**DIF-14（待 R2，非偏离）**：22:1062/1363 `O-22-02` 仍称「13 §5 写 1024 桶」——盘上 13 已是 4096，该开放项过时，R2 关闭即可。
- **残留冲突（DIF-17，待 R0 v0.4 / R2）**：
  1. `O-13-13`（13:939–940；13:161）：2b 活跃元素 64k/tick 与 `weather-elem-bench` 实测（dense 64k 4.96 ms 等）不达 `STG-2B` 0.25/0.50 ms；候选下调活跃上限或上调 `STG-2B`；R0 未改前按 `ENV-02`/`DEG-02` 执行。
  2. `O-13-14` / `O-09-07`（13:940；09:1223）：`ASTAR_BUDGET_DEFAULT=384` 与 path-bench 建议 512–768、`PATH_EXPANSIONS_PER_TICK` 2000–2500 不一致；R0 `PATH-01` 现行仍为 384/512/2048。
  3. `O-20-04`（27:1337）：20 规则求值 0.35–0.7 ms（`[设计估算]`）与 `STG-4U` 0.20/0.30、`DEG-05` 20k 阈值不一致。
  4. `O-26-08`（26:508）：未登记原型预算冲突（2b 0.50 vs 4.96 ms；PathQueue 固定工作量 4096 扩展/tick 1.35–1.63 ms）待 R0 v0.3 变更裁决；`O-00-04` 汇总。
- **结论**：核心预算引用一致；无章内私造第二套预算（13 为执行 owner、R0 C-04 为权威的口径已在 00/13 写清）。

---

## 5. `StateHash` / `world_hash` / `HashCadence`

- **R0 现行**：R0:253（SYS-0086：`StateHash` 轻量 50 tick / 批次后；全图 `world_hash` 低频默认 400 tick 或命令驱动 `HashCadence`；禁止每 50 tick 全图）；R0:545（TYPE-17）；R0:747（GATE-03 字面仍写「每 50 tick `world_hash`/`StateHash`」——**R0 残留**）。
- **一致**：00:236/390、14:385/394/446/925、16:278/281/812/836、23:76/96/239/1104/1157/1361、24:673/940、26:381/440、27:283/298/490/1037/1084、12:503/627/712/723（正文口径正确）。
- **偏离（DIF-05）**：
  - `12:617` `net-loopback`：「每 50 tick 比 `world_hash`」→ 与 M-08-2 冲突（应为每 50 tick 比 `StateHash`；`world_hash` 仅 400 tick/命令驱动关键帧）。同类表述 `14:404`「loopback 双实例每 50 tick 一致」语义模糊，建议 R2 一并改为「每 50 tick `StateHash` 一致」。
  - `13:891`「GATE-03 L1 确定性」→ 命名（见 DIF-02）且应引「`DetL1`」。
- **待 R2 核对**：
  - `12` 章未落 `HashCadence` 结构（12 仅 503/627/712/723 文字提及；26:503 O-26-03、27:298/1103 明确「12 章 R2 须写入 `HashCadence` 配置与测试」）。
  - R0:253/747 字面残留由 16:878 `O-16-14`、14:925 `O-14-11` 记录，待 R0 v0.4 统一为「50 tick `StateHash`；`world_hash` 低频」。
  - `26:461` `M-26-05` 写「`StateHash` 每 tick + `world_hash` 每 400 tick cadence」与 26:381「周期 `StateHash` 每 50 tick」措辞需统一（R2）。
- **结论**：1 条偏离（12:617，含 14:404 联动）+ R0 字面残留 + `HashCadence` 结构未落。

---

## 6. V0–V4 / 里程碑 ID

- **权威口径**：16 章 `V0–V4` 唯一（16:58；D-16-07；M-08-1/T-08）；M0–M9 闭环 + C1–C6 内容 + A1–A3 美术 + V0–V4 验证 24 卡（16:10/71/801/816）；26 旧 `V1–V6` 仅在 26:37–48 映射表与场景文件名（`v1_grid_ca` 等）保留；实现轴 I0–I6 与 M/C/A/V 不合并（T-24）。
- **一致**：00、14、16、18、26、27、01、25 等的 V0–V4/M0–M9/C1–C6/A1–A3 引用；27:366 T258 汇总。
- **偏离（DIF-04：旧 `M10–M14` 仍被操作引用）**：16:10/71/801/816 已标旧 M0–M14 `deprecated in v0.2-R1` 并只在 16 fusion-notes §1 给映射；但扫描到 **24 章共 150 处** `M10–M14` 字样（含历史/废弃语境与操作引用）：
  - 操作引用为主的章（需 R2 映射/改写）：`02:266,404,408,410,447,700,820`（7）、`03:1146,1148`（2）、`04:1161,1163,1164,1165`（4）、`05:914,935`（2）、`06:280,1192,1197,1234,1249`（5）、`07:115,1076`（2）、`08:5,13,58,61,133,172,173,174,380,381,411,660,777,801,888,…`（30）、`09:327,440,450,578,804,1167,1175,1176,1198,1231`（10）、`11:342–346,356,1129`（7）、`13:59,126,303,504,730,855–857,863,918,930,931,937,942`（14）、`21:731,1108,1171,1238,1262,1284`（6）、`22:302,340,903,1314`（4）、`24:922`（1）。
  - 以历史/废弃/引用说明为主的章（R2 抽查即可）：`00:30,116,250,553,554,594,619,641`（8）、`01:339`（1，已关闭开放项）、`10:1060`（专题 Must M1–M10）、`12:51,52,57,725`（4，L3/M13 备选）、`14:264,920`（2）、`15:696,789,963,976,1047`（5）、`16:15`（15，废弃说明）、`17:634,742`（2）、`27:18`（18，台账/废弃说明）。
  - 注：`M10–M14` 在 02/08/09/13/21 等仍被当作现行里程碑写（如 08:5「§5–§9 属 M12」、09:327「M10 前按 03 的 Layer 规则补」、13:504「M13 修订」、21:1234「M13 后 03 给出…」），与 16 R1 重排后的 M0–M9/C1–C6/A1–A3/V0–V4 不兼容 → **需 R2 批量映射**。
- **偏离（DIF-15，minor）**：`16:268,360,421,508,529` 仍写「26 V5 子集 / 26 V3/V5 子集 / 26 V6 子集」旧编号；26 已按 M-08-1 映射（旧 V5→V2 主、旧 V6→V4 主）→ R2 改为新编号或写「旧 V5（→V2）」。
- **结论**：V 系列一致；旧 M 编号系统性残留（DIF-04）与 16 对旧 V 的引用（DIF-15）待 R2。

---

## 7. 测试 ID 族

### 7.1 章内主族（扫描摘要）

| 章 | 主测试 ID 族（计数） |
|---|---|
| 00 | `MUST-00-xx`(14)、`T-00-xx`(15) |
| 01 | `R-01…R-25`、`CN`/`FT`/`DA`/`WX`/`T-PF`/`T-HZ`/`T-PW`/`T-WX`/`T-MY` 引用 |
| 02 | `T-02-xx`(20)、`A-02-xx`(验收) |
| 03 | `T-WG-xx`(53)、`WX-xx` 引用 |
| 04 | `T-ECO-xx`(48)、`M-04-xx`(29) |
| 05 | `WX-xx`(24)（研究号）、`T-*` 见 05 §14 |
| 06 | `MUST-06-xx`(16) |
| 07 | 无统一测试族前缀（用例名 `bench_match_20x20` 等） |
| 08 | `M-08-xx`(18) |
| 09 | `MUST-09-xx`(16)、`P-xx` 场景表 |
| 10 | `PF-xx`(91)、`AP-xx`(49)、`ART-Txx`(38)、`WX-xx`(6) |
| 11 | `M-11-xx`(16) |
| 12 | `M-12-xx`(13)、`D1–D11` 矩阵、`T-12` 见正文 |
| 13 | `T-PERF-xx`(52)、`MUST-13-xx`(8)、`T-PF-xx`(3) |
| 14 | `T-14-xx`(75)、`FT-xx`(50)、`DA-xx`(42)、`CN-xx`(21)、`T-PERF`(20)、`M-14-xx`(19)、`T-PF`(6)、`T-WG`(3)、`ART-T`(2)、`T-WX`(2)、`T-ECO`(1)、`T-REF`(1)、`LLM-T`(1)、`T-MILE`(1)、`T-HZ`(1) |
| 15 | `MUST-15-xx`(21) |
| 16 | `T-MILE-xx`(17)、`MUST-16-xx`(22)、`ART-T`(13)、`CN`(10)、`FT`(8)、`DA`(7)、`AP`(3)、`T-HZ`(2)、`T-WX`(2) |
| 17 | `T-REF-xx`(12)、`PF`(4)、`AP`(2) |
| 18 | `MUST-18-xx`(10)、`T-18-xx`(13)、`T-MILE`(7) |
| 19 | `T-ELEM` 等见正文/附注 |
| 20 | `CN-*` 用例、`D-20-xx`/`O-20-xx` 见附注 |
| 21 | `T-WX`(16)、`T-HZ`(30)、`T-PW`(31)、`T-MY`(20)、`T-CV`(8)、`T-PF`(16)、`M-21-xx`(15)、`WX-xx`(61 研究号) |
| 22 | `T-HS-xx`(95)、`M-22-xx`(22) |
| 23 | `MP-Txx`、`MOD-Txx`、`HK-Txx`（见正文/附注） |
| 24 | `LLM-Txx`(49)、`M-24-xx`(12) |
| 25 | `ART-Txx`(124)、`PF`(45)、`AP`(40)、`M25-*`(28) |
| 26 | `FT`(61)、`CN`(59)、`DA`(48)、`PF`(34)、`ART-T`(20)、`T-WG`(16)、`T-MY`(15)、`M-26-xx`(15)、`T-PW`(14)、`T-HZ`(14)、`T-WX`(11)、`T-PF`(9)、`T-CV`(8)、`T-HS`(7)、`T-PERF`(6)、`LLM-T`(6)、`T-ELEM`(4)、`T-MILE`(3)、`M25-*`(11) |
| 27 | `M-27-xx`(8)、`T-MILE`(8)、`WX`/`FT`/`PF`/`AP`/`DA` 引用 |

### 7.2 发现

- **DIF-16（偏离）**：
  1. `M25-*`（25 章 28 处、26 章 11 处）仍是别名；CH-14 §7（X-30）已定规范名 `M-<NN>-xx`、`M25-*` 为兼容别名须由 26/27 回填——27 无 `M25-*`，26 仍有 11 处，25 仍有 28 处 → 待 R2 回填 `M-25-xx`（或由 25/26 owner 统一）。
  2. `MUST-<NN>-xx`（00 14、06 16、09 16、13 8、15 21、16 22、18 10、20 13、26 1、27 4）与规范 `M-<NN>-xx` 并存；CH-14 §1.3（X-30）定 `MUST-<NN>-xx`（13/16/20）为兼容别名、不得新增 → 00/06/09/15/18 等仍以 `MUST-` 为主编号，待 R2 统一。
  3. `T-MILE-01…`（16:17、18:7、26:4、27:8、14:1）尚未写入 14 §1.3 命名空间表与 26 登记（16:871 O-16-07）→ 待 R2 登记。
- **待 R2（minor）**：
  - `WX-xx` 在 21 章同时作研究条目号（WX-01…42，61 处）与测试族 `T-WX-xx` 前缀（16 处）并存，01/27 也引用 `WX-xx`；易混 → 建议 R2 在 14/26 命名空间表注明「`WX-xx` 为研究号，测试号必须写 `T-WX-xx`」。
  - 数字式章内族 `T-14/T-18/T-20/T-26/T-00/T-02` 与区域式 `T-WG/T-ECO/T-HS/...` 并存；`M-<NN>-xx` 与 `MUST-<NN>-xx` 并存，R2 由 14 §1.3 统一命名空间表。
  - 22 章 `T-HS-01…40`（95 处）与 26 章 `T-HS`(7) 一致；21 章 81 条（`T-WX/T-HZ/T-PW/T-MY/T-CV/T-PF`）已在 26 登记（CH-26 汇总行）。

---

## 8. 偏离与待核对清单（DIF-xx，供 R2 逐项关闭）

| ID | 类别 | 状态 | 位置（章:行 / R0 行） | 问题 | 建议修法 | 建议 owner |
|---|---|---|---|---|---|---|
| DIF-01 | 类型 owner | **偏离** | R0:574；07:61；02:311；09:82/1217；27:313 | R0 仍写「`Wake` 由 09 权威定义」，实际已裁 owner=07 且 07 定义 | R0 v0.4 改 574 行为 07；09 保持引用 | R0 owner / 02 |
| DIF-02 | 确定性命名 | **偏离** | R0:456/894/921；12:9,46,50–52；01:138；02:408,410,698,820,842；13:891；17:543；27:651；03:1146；05:914 | 确定性分级仍写 `L1/L2/L3`，R0 v0.3 要求 `DetL1–3`（12 为 owner 章） | R2 全量替换为 `DetL1/DetL2/DetL3`（历史决策记录可保留原文+注） | 12 / 01 / 02 / 13 / 17 / 27 |
| DIF-03 | LOD 命名 | **偏离** | R0:456；02:317,381,695；04:137,1131；05:12,14,105,165,219,223–225；06:14,660,787–790,807；07:654,660；08:150,912；09:1066；12:191；13:253,261,302,373,694；22:350；27:702 | 模拟档位写 `L0–L3`，R0 要求 `LOD0–LOD3` | R2 统一为 `LOD0–LOD3`（保留 `tier 0..=3` 字段语义） | 13 / 05 / 06 / 04 / 08 |
| DIF-04 | 里程碑 ID | **偏离** | 16:10,71,801,816；24 章 150 处（操作引用见 §6） | 旧 `M10–M14` 已废弃但 02/04/05/06/07/08/09/11/13/21/22/24 等仍操作引用 | R2 按 16 fusion-notes §1 映射到 `M0–M9/C1–C6/A1–A3/V0–V4` 或标「旧编号」 | 16 owner 出映射表；各章执行 |
| DIF-05 | 哈希节奏 | **偏离** | 12:617；14:404；R0:253/747；26:503；27:298/1103；16:878 | 12:617 每 50 tick 比 `world_hash`（应 `StateHash`）；12 未落 `HashCadence` 结构；R0 GATE-03/SYS-0086 字面残留 | 12 R2 写 `HashCadence` 结构 + 改 617；R0 v0.4 统一措辞 | 12 / R0 owner |
| DIF-06 | 类型 owner | **偏离** | 02:287,397；00:102；06:853–854；22:21,71 | 02 写「`Event`/`EventKind` 由 22 定义」，实际 06 定义 `Event`/`EventKind`、22 定义 `HistoryEvent`/`EventCategory` | R2 改 02:287/397 为 06（Event/EventKind）+ 22（HistoryEvent/EventCategory） | 02 |
| DIF-07 | 类型字段 | **偏离** | 02:228 vs 07:39 | 02 的 `Item` 副本缺 `track/quality/durability/max_durability/spoil_at` | R2 删副本或改为引用 07 §1.1 | 02 / 07 |
| DIF-08 | 同名类型 | 待 R2 | 07:55；R0:534（TYPE-06）；02:310；27:314 | 保管 `Receipt` 与 `wb_api::Receipt` 同名不同义 | 建议改名 `CustodyReceipt` 或文档强制限定；R2 裁决 | 07 / 02 |
| DIF-09 | 类型登记 | 待 R2 | 23:588–590；20:108,115,168；02 登记簿 57 | `PatchOp`/`overlay_ops` 已按 M-08-6 分工；23:590 注「20 章 R2 改名」过时；R0 TYPE 表无登记行 | 23 改注；R0/02 补登记行（`PatchOp` owner 23、`OverlayOp` owner 20） | 23 / 02 / R0 |
| DIF-10 | 类型字段 | **偏离** | 20 样例 `art:(template,tier,size_cells)`；25:11/221/1023/1138；02:307 | 20 `art` 片段与 25 `ArtDef` 字段不一致 | R2 按 25 `ArtDef` 对齐 20 样例（Q-25-04） | 20 / 25 |
| DIF-11 | 存档段内容 | 待 R2 | R0:617（SAVE-21）；24:199；22:1039；CH-24 | `NarrativeLog` 的 `briefs`/`meta` 侧车未写入 R0 SAVE-21 | R0 v0.4 在 SAVE-21 注明侧车；或 24 改为 records-only + 侧车另登记 | 24 / R0 |
| DIF-12 | 存档段号 | **偏离** | 04:1317（M-04-28）、04:1341（开放问题 9）vs R0:612（SAVE-16 T-03） | 04 仍写 `Ledger/corpses/meals/detritus_pool` 入 16E/18B；R0 v0.3.1 定 16B `ecology_state`（Burns 18B） | R2 改 04 两处并关闭该开放问题 | 04 / 12 |
| DIF-13 | 计数口径 | 待 R2 | 21:5,90–92,1185,1249；CH-21 汇总行 | 「10 类 FSM」「9 类灾害」（列 13 项）「10 类灾害」与 `HazardKind` 14 值不一致 | R2 统一为：可生成 12 类 + 1 预留 + 1 仅 Cue；或写明「9 类 FSM 算法族」定义 | 21 |
| DIF-14 | 开放项过时 | 待 R2 | 22:1062,1363（O-22-02）；13:447,857；27:279 | O-22-02 称 13 写 1024 桶，盘上 13 已是 4096 | R2 关闭 O-22-02（无需改 13） | 22 / 27 |
| DIF-15 | V 编号残留 | **偏离** | 16:268,360,421,508,529；26:37–48 | 16 仍写「26 V5/V6/V3 子集」旧编号 | R2 改为新 V0–V4 编号或注「旧 V5（→V2）」 | 16 |
| DIF-16 | 测试 ID 族 | **偏离** | 25（`M25-*` 28）、26（`M25-*` 11）；00/06/09/13/15/16/18/20/27（`MUST-NN`）；16:871（O-16-07） | `M25-*`/`MUST-<NN>-xx` 别名未回填规范名 `M-<NN>-xx`；`T-MILE-*` 未入 14 §1.3/26 登记 | R2 回填/登记；14 §1.3 命名空间表加 `T-MILE` | 14 / 25 / 26 / 27 |
| DIF-17 | 预算残留 | 待 R2 | 13:161,939–940；09:1223；27:1337；26:508；00:653–654 | O-13-13（2b 64k vs 4.96 ms）、O-13-14/O-09-07（ASTAR 384 vs 512–768）、O-20-04、O-26-08 | 走 R0 v0.4 变更流程裁决；未裁前按 R0 现行行号 | 主进程 / R0 / 13 / 19 / 09 / 20 |
| DIF-18 | 杂项契约 | 待 R2 | 02:261 & 03:271（`Chunk` 156 B 无断言）；02:317 & 06:280（`GroupAgent` owner）；21:1275（`FaithState`）；27:1340（`night_sight` 范围）；27:1348（`DoomOmen` 命名）；27:1354（`EventKind` 词表）；21:96/1259（`HazardId`/`WeatherId` 宽度）；02:172 & 12:162（`OrderKey` 双处）；02:256（`FreqSpec` 未列 `sym/enabled`）；27:1338（`SystemId::Rule` 无此号） | 9 项小契约待统一 | R2 逐项裁决并回写 02 登记簿/R0 | 02 / 06 / 08 / 21 / 22 / 12 / 27 |

> **统计**：DIF 共 18 项；其中 **偏离 11 项**（01、02、03、04、05、06、07、10、12、15、16）；**待 R2 核对 7 项**（08、09、11、13、14、17、18）。
