# R2 全量审校 · B 组：跨章流程闭环（链路 × 数据流 · 只读）

> 审校范围：R1 全部 29 章（草案文件夹 `从零开始的全新worldbox文档大全（也是最初的草案）/` 00–27；19/20 为嵌套目录路径）。
> 审校方法：按六条链路逐环核对「数据从哪来 → 写到哪去 → 谁拥有 → 周期/分频 → 确定性流 → 存档段 → `world_hash` 是否覆盖 → 事件/回执 → 失败/降级」；只读 + 写报告，未改任何章节。
> 权威：`synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（2026-12-18，行号以表行编号 `〔R0:C-0x/...〕` 为准）、`SHARED_CONTEXT.md` §11 M-08 / §12 M-09、各章 owner 章。
> 结构门禁：`node workspace/scripts/audit_blueprint.mjs --strict` → 章节 28/28 存在、缺失 0；**错误 0 / 警告 246**；锚点 1379（失效 0）；C/GAP 174/174；跨章引用 24（失效 0）；无戳数字 7341。结构面全部通过，故本轮只报**流程闭环**问题。
> 快照：2026-12-17 20:4x（盘上章行号）。与 `r2-early-review*.md` 已报项重复之处只在“仍开放”时引用并给出当前行号。

---

## §0 统计与结论

- **计数**：问题 **B-01…B-20** 共 **20** 条：**P0 = 0 / P1 = 6 / P2 = 14**。
- **结论**：
  1. **六条链路中 1 条全闭环（链 3：AI/寻路/劳动/经济），其余 5 条为 PARTIAL**——每链都能走通，但各有 1–3 个「owner 侧定义/落档/命名未收口」的缺口；**无孤儿 MUST / 无孤儿 GAP**（链 6 覆盖矩阵完整，B 组未发现 01 MUST 或 GAP-01…24 的漏登）。
  2. **最严重 3 条**：**B-01**（R0 v0.3.1 T-03/T-12 的存档子区 `16B ecology_state`、`18D resources/gen_meta` 未落到 12/03/04，`Ledger`/`OreVein`/`WorldHeader` 的“写到哪去”仍写“待 v0.3”）、**B-02**（`IgniteCause`/`ExtinguishReason` 在 04 是 owner 但 04 无枚举定义；19/21/27 三章引用，交付定义悬空）、**B-03**（`ChronicleEntry` 4 内容字段与 `ChronKind` 扩展未合入 08；22 §3.2/§10.3/S3 已按合入后断言，08 与 22 的 kind 词表不同名）。
  3. **大量 R0 v0.3.1 灰区已处理妥当**：预算两列/`STG-4P` 0.50/路径固定工作量（09 `PATH-01`+`SparseJob`）、时间轮 4096、13 `FD-01…FD-73`（含 10 个补登号，脚本核对 0 缺号/0 period·phase 冲突）、`Price(i64)`/`GoodMap` 16 槽无 `Potion`/`learn_cycle` 40 tick、`effects_enabled` 默认关/`Narrative` 不进 `world_hash`、`HashCadence` 50/400、`overlay_ops` vs `PatchOp` 消歧、`DeathCause` 15 变体/`kill` 唯一入口、`SPREAD_LUT`/`p=v/40`/群系后者覆盖、`weather-elem` 实测（4.956/5.987 ms vs 0.25/0.50）在 13/19/21/26 四章一致标注 `[原型未迁移]`。
  4. **处理建议**：6 条 P1 全部可由 owner 章在 R2 就地修订（无需改 R0 已冻结数字/编号）；14 条 P2 中 6 条是“待主进程裁决/变更登记”（B-10/B-12/B-13/B-17/B-18/B-19），其余 8 条为机械对齐或关闭过期 open 项（见 §4）。

---

## §1 各链路闭环表（环节 × 状态）

> 状态口径：**PASS** = 字段/owner/周期/存档/哈希/回执/失败路径在两侧章一致且可解析；**PARTIAL** = 链路可达但存在本组 B 项缺口；**FAIL** = 断链（本组无 FAIL）。

### 链路 1：个体 → 家庭 → 聚落 → 政权 → 观察/编年史（06 ↔ 08 ↔ 21 ↔ 22）

| 环节 | 状态 | 依据（核对点） | 缺口 |
|---|---|---|---|
| `PersonId`/`Roster`/`Where`/`Presence`（06 §1）→ 02/08/09/21/22 引用 | PASS | 06:40-75；02:239-242；21:122；`Where=Ground/Air/Aboard/Inside`、`Presence={Settled,InTransit,Homeless}` 全项目一致；`where_` 命名 02/06 统一 | — |
| `LifeEvent` 引擎（06 §5.3）→ `Event`（06 §5.1）→ 22 `HistoryEvent` | PASS | 06:853-874/880-893；22:68-83 字段映射表一一对应；`event_id` 阶段 8 提交分配一致 | 06 未把 24 项 LifeEvent 按 T-17 标 P0 12（B-14） |
| `DeathCause` 15 变体 / `death::kill` 唯一入口 / `Ledger` 13 列映射 | PASS | 06:144-171；04:681-699/1202/1215；00:105；27:309；4 章一致 | — |
| 关系边：06 `RelGraph`/`RelEdge`/`RelKind`（§1.6.2）↔ 05 §4 物种关系表 | **PARTIAL** | 06:222-244；05:309；20:500；22:537；06:244/1139 声称“共用 `RelKind` 与求值器” | **B-05** `RelKind` 同名异义（05/20 物种级 Fear/Hunt/Pack vs 06 人级 Kin/Parent/Spouse/Enemy） |
| `Household`/继承（06 §2.6，`death::kill` ④b `inherit.settle`）/分户/难民（`Presence`→08 §1.3→21 §6.3） | PASS | 06:301-306/384-396/446-459；08:149-160；21:992-1000；`MIGRATION` 100 tick 三章一致 | — |
| `Settlement`/`Realm`/`Culture`/`Faith`（08 §1/§4/§5）→ 21 `FAITH` 结算 owner | **PARTIAL** | 08:82/541-550；21:57/796/905/1094；R0-DEC-06 全章一致；`FAITH` 40t/`IdMod(faith_id)` 一致 | **B-10** `FaithState.favor`（08）与 `FaithWorld.favor`（21）双份同入 16D/world_hash；02 登记 owner=21 vs 08 定义 |
| 21/08/06 写入边界（`WorldMap::edit` / `kill` / `custody::transfer` / `Cue`） | PASS | 21:62-66；04/07/09/19 一致 | — |
| `ObserverView`/`HistoryEvent`/`EventLog`（22 §1/§4/§10）↔ 06 `Event` ↔ 08 `ChronicleEntry` | **PARTIAL** | 22:60-83/543-551/1137-1145；06:853-874；08:1021-1043 | **B-03** `ChronicleEntry` 4 字段（`calendar/faith/deity/era`）与 `ChronKind` 扩展未并入 08；kind 词表异名；22:403 清单 `DoomStart/DoomEnd` 与 21/22 正文 `DoomStarted/DoomEnded` 不一致 |
| `Chronicle` 晋升/裁剪/因果链 → 段 14 与 `world_hash`（22 §10.1/§10.3） | PARTIAL | 22:1125-1145 已写 14A/14B/14C 与覆盖清单；依赖 B-03 的 4 字段 | 随 B-03 |

### 链路 2：生态 / 气候 / 元素 / 天气 / 灾害（03 ↔ 04 ↔ 05 ↔ 19 ↔ 21 ↔ 13）

| 环节 | 状态 | 依据 | 缺口 |
|---|---|---|---|
| `TerrainBase` 16 B/12 字段、`ChunkHot`、`EcoDynamic`（64×64,2 B）、`ElemChunk`（32×32,4 B）在 03/04/19 定义、02 登记 | PASS | 03:141-160；04:86；19:105-148；02:259-267；`size_of` 断言一致（R0 INV-01/02/07） | — |
| 暖层/生态稀疏态落档：`Ledger/corpses/meals/detritus_pool` → 16B `ecology_state`；`Burns` → 18B（W-04）；`OreVein` → 18D `resources`；`WorldHeader` → 18D `gen_meta`；`pending_hydro` 不入档 | **PARTIAL** | 12:338/340/348/359/492；03:134/782/896/1238；04:1317/1341；R0 v0.3.1 T-03/T-12 已裁 | **B-01** 三章仍写“待 v0.3 / 16E 或 18B”，12 §6.2/§8 未列 16B `ecology_state`、18D `resources`/`gen_meta` |
| 三桥接 `HeatSources`/`water`/`Burns` 与 `ElemOp` 队列（19 §8.1 ↔ 04 ↔ 21） | **PARTIAL** | 19:782-834/866-876；21:130/1175；04:681-699；`ElemOp` 归 19、`HeatSources` 经 `heat_add` | **B-19** `HeatSources` 存档子区未定（02:267 写 18B/16C；12 未列）；**B-02** `IgniteCause`/`ExtinguishReason` 04 无定义；**B-11** 04↔21 写接口名不一致（`apply_weather_moist` vs `set_moist`/`set_snow`） |
| 火：`SPREAD_LUT`/千分比/无浮点 + 点火来源表 | PARTIAL | 04:470-532；19:787-801；21:366-375；13:361（`FD-04`） | 随 **B-02**（枚举定义缺口） |
| 天气/灾害：`WeatherState`/`WeatherCell≤24`/`SnowPack`/`GroundMods`/`Hazards`（21 §1/§2/§3）↔ 04 季节/湿度/雪位 ↔ 12 16C ↔ 10/25 只读投影 | PASS | 21:155-235/318-327；04:30/240/310；12:338；10/25 引用；`WIND`=0x008B 独立流一致 | 小项：21 两处 `FD-31` 误引（B-08）；`FaithState` 双份（B-10，跨链） |
| `WorldMap::edit` 唯一外部写入口 + 字段 owner `set_*`（D-03-09） | PASS | 03:901-1090；04:30/86；19:82-97；21:62-64/130；09 只读 | — |
| 群系“后者覆盖”+ `priority=0` 兜底（D-07/M-02） | PASS | 03:310；04:272-304/1012-1028；27 T-38 | — |
| 尺度换算 `p=v/40`、2b 预算与 `weather-elem` 实测 | PASS | 19:711-741；21:500-511；13:146-163/939；19:960-966；21:1025-1037；四处数字一致（4.956/5.987 ms；0.1352 ms；0.260/0.321；20 灾害 0.191/0.296）且均标 `[原型未迁移]`、`elem_backlog` 不静默丢 | — |
| 存档/哈希：18A/18B/18C 入 `world_hash`；`shadow`/`dist`/NPP 不入 | PARTIAL | 12:490-505；19:1022-1041；03:866-900；`C-01/INV-09` 规范化一致 | 随 **B-01**（18D `resources` 入哈希、`gen_meta` 入 data_hash 未写入 12 §8） |

### 链路 3：AI / 寻路 / 劳动 / 经济（05 ↔ 06 ↔ 07 ↔ 08 ↔ 09 ↔ 13）

| 环节 | 状态 | 依据 | 缺口 |
|---|---|---|---|
| `Needs` 四维 Q12 `[u16;4]`（0..4096）、效用、`Job`/`Reservation`/`JobClaim`（0x0034，周期 4 `IdMod`） | PASS | 06:55/816-820；05:93/834-839；07:389-408/479/1017/1080；02:197/272；X-06/X-12/X-13 已消 | — |
| `PassGrid`/`Wake`(07)/`Reach`/`PathRequest`/`PathQueue`/`SparseJob`/`PATH_EXPANSIONS` | PASS | 09:25-51/722-805/1085-1086；07:60；05:37；13:139-143/309-330；`SLICE=64`、`PATH_REQUESTS_PER_TICK=256`、`MAX_PENDING=4096`、`FLOW_NODES=4096`、`FLOW_CACHE=8`、`RETRY 5/60`、`BLACKLIST 180` 与 R0 `PATH-01` 一致；`Unknown≠No` | 09 把总量 `PATH_EXPANSIONS_PER_TICK=2048` 记为新常量，待 R0 变更登记（**B-18**） |
| 库存池/配方（07 `RecipeDef`）/`GoodMap` 16 槽/`Price(i64)`/40 tick `ECONOMY`/`desired` 合意库存/`TAX` | PASS | 08:261-300/345/1268-1307；07:662-745/1016-1021；09/15 共享 `RecipeDef`/`Stock` 一致（R0-DEC-20）；`TAX` 单写者 08（`SYS-0071` 40t） | — |
| `learn_tick`→40 tick 周期结算；16 商品无 `Potion` | PASS | 08:431-451/1299；27:571（M-07）；`GoodId` 枚举 08:268-269 无 Potion、ext 槽 ≤24 | — |
| 预算：规划 0.50/0.80＝4u 0.20/0.30＋4p 0.30/0.50；阶段 3/6/7/8 两列 | PASS | 05:831-852；06:816-842；07:1016-1021；09:800-805/1085；13:94-120 | 无 |
| 路径/寻路→存档/哈希（`PathQueue` 不入档读档重建；`BlockPresence` 768 B/chunk） | PASS | 09:73/965/253；12 §8“派生不入哈希”；13:89 | — |

### 链路 4：叙事 / LLM / 联机 / Mod（22 ↔ 23 ↔ 24 ↔ 12 ↔ 13）

| 环节 | 状态 | 依据 | 缺口 |
|---|---|---|---|
| `HistoryEvent`/`StoryPattern`/`StoryCard`/`ObserverView`（22）↔ 24 `ChronicleBrief`/`NarrativeMeta` | PASS | 22:660-740/1039；24:175-215/810；22 §8.5 已对齐 24 侧车 | 24 侧车未在 R0 SAVE-21 登记（**B-17**） |
| `NarrativeProposal`→`NarrativeCmd`→`NarrativeLog`/`NarrativeRecord`/`ExternalInput`；`effects_enabled` 默认关 | PASS | 24:34-48/159-169/210/487-496/596；22:34/1137；23:155/217；12 §10 | 22 其余类型未入 02（**B-07**） |
| `Narrative` 不进 `world_hash`、进 `file_hash`；读档不重算 | PASS | 12:498-500；22:1139-1145；24:8/34；26:383/442；13/14 引用一致 | — |
| `Command`/`Intent`/`Issuer`/`CommandBatch`/`epoch`/`invalidate`/`SyncRing`/`PartsHash`/`.wbd` | PARTIAL | 12:254-290/370-400；23:163-220/239-265/371-382；26:383；`InvalidateReason` 6 类、`epoch` 递增、`SyncRing` 64 tick、`.wbd` 三方一致 | **B-12** `CommandKind::{Player,Mod,Narrative,Net}` 与 `Issuer` 复制来源（R0 TYPE-15 注记待 R2 复核） |
| `ModManifest`/`PatchOp`/`overlay_ops`/last-wins/`mod_data` 注册槽/段 17·19·20 | PASS | 23:478/585/590/943-975；20:108-127/168 已改名 `overlay_ops`（M-08-6 已落）；12:338-342；02:305 | 23 新类型未入 02（**B-07**） |
| 段 17/19/20/21/22 与 16/18 子区 | **PARTIAL** | 12:291-372；21:1094；22:1125-1145；23:943-965 | **B-01**（16B/18D 子区）；16C `ScheduledOp` 一致；`mods/patches` 一致 |
| `StateHash`（50 tick 轻量）≠ `world_hash`（400 tick/命令驱动 `HashCadence`） | PASS | 12:503；23:76/239-244/371；26:383/442；13 FD-51；06/09/21 引用一致 | — |
| 24 预算窗口/`NarrativeMeta.budget` 入档 | PARTIAL | 24:1009（O-24-10）；24:665（O-24-03） | **B-17** 待裁 |

### 链路 5：世界生成与初值（03 ↔ 04 ↔ 06/08/20 ↔ 13）

| 环节 | 状态 | 依据 | 缺口 |
|---|---|---|---|
| 17 步管线（步骤 0–16）、每步固定子种子可单测、`GEN_VERSION`/`gen_t` | PASS | 03:288-344；03:326-344；03:1207-1218（`gen_golden.json`）；13 `FD-01` 等；`erosion=none` 默认（T-14） | — |
| `StageSeeds[0..31]`（0–15 冻结，16–31 预留）与 `GEN_HISTORY` | **PARTIAL** | 03:326-344；12:150；22:900/911；R0 §2.4 | **B-13** 22 用 `StageSeeds[16]` 作 Genesis 尝试种子但未冻结（O-22-01/X-34）；22 的 8 次 Genesis 重试与 03 §3.4 `reject_attempt` 0..3 两套 DF 重试先后/交互未定义 |
| `WorldHeader`/`OreVein` 生成参数落档与哈希 | **PARTIAL** | 03:65/129-134/782/896/1238；12:340/348；R0 v0.3.1 T-12 | **B-01** 03 仍写“待 v0.3/未单列 `resources`”（Q-03-16） |
| 初值/开局：火种开局（06 §2.9）↔ 03 步骤 16 `SiteCandidate` ↔ 08 `colony_score`/`site_score` | **PARTIAL** | 06:463-496；03:104/318/823-824；08:121-133 | **B-04** 火种 2–4 处（01 P1）vs 硬编码 3 处（06/15/22）；**B-20** `SiteCandidate` 无具名消费者、`site_score` 签名 06:466（3 参）vs 08:122 `world.site_score(c)`（1 参）且丢 `season` |
| `presim_ticks=800`（20 经济周期）/`spin_up_cycles=150`（6,000 tick）/独立随机流/入 `gen_meta` | PASS | 08:178；16:138/253/260；27 T-25；00 引用一致 | 未在 03/12 写入“入 `gen_meta`”（随 B-01 一并） |
| `evolve_from` 权威 `assets/species/_lineage.ron` 双向校验；Auto-Evo 默认关 | PASS | 04:905/1045/1076；20（`_lineage.ron`）；27:969；D-20-07 | — |
| 生成期→历史 Genesis（22 §7）与 03 管线的衔接点 | PARTIAL | 22:895/911；03 管线末段无“Genesis/开局聚落”步骤；22 说“开局聚落/文化/宗教/价格生成之后” | 随 **B-13**（衔接/调用顺序未写） |

### 链路 6：测试与验收衔接（01 MUST ↔ 14 T-ID ↔ 26 用例族 ↔ 16 V0–V4）

| 环节 | 状态 | 依据 | 缺口 |
|---|---|---|---|
| 01 MUST → 26 覆盖矩阵（W/P/H/C/E/PW/U/S/X 共 63 行） | PASS | 01 MUST 表 id 集 = 26 §3.1/3.2 行 id 集（X8 在 26 §3.2 注为“非 MUST 不进覆盖矩阵”，合规） | — |
| GAP-01…24 → 26 §3.3 验收用例 | PASS | 26:217-244 全 24 行已登记 | — |
| `R-01…R-25` ↔ 26 索引 ↔ 01 测试 ID | PASS | 01 与 26 双向 R-01…R-25 全集一致；26 §2 登记 | — |
| 新章 19–25 三组测试登记（26 §3.4） | PASS | 26:246-257；各 owner 章 MUST/测试表齐全 | — |
| 14 `T-14-*`/`T-26-*` 交叉引用 | PASS | 抽查 T-14-17/25/28/30/31、T-26-01…12 均在 14/26 可解析 | — |
| 16 V0–V4 唯一编号（M-08-1）与 01 §8.2/14 §10.2/26 §1.2 对齐 | **PARTIAL** | 16:60-65；26:23-36 已按 16 折中并注明差异；01:236-240；14:670-674 | **B-15** 01/14 的 V3（“生态/天气/灾害回归”）、V4（“美术/截图/性能/跨平台”）名称仍与 16 §1.4 不同（V3 已含性能、V4 不含性能） |
| 验收门与数值一致性（火种数量、HashCadence、天气 13 种、死亡 15 变体） | **PARTIAL** | 26:158 写“2–4 处×3–6 户〔01 §2.2〕”；06:T26/MUST-06-13 写 3 处；15:439 写 3×6×2 | **B-04** 需求→测试门矛盾（01 P1 vs 06 实现/用例） |

---

## §2 问题清单（B-01…B-20）

> 每条给：两边章:行 → 权威归属 → 修法一句话。行号为 2026-12-17 20:4x 快照。

### P1（6 条，R2 全量前必须由 owner 修订）

| 编号 | 链路 | 问题 | 两边章:行 | 权威归属 | 修法（一句话） | 级 |
|---|---|---|---|---|---|---|
| B-01 | 链 2/4/5 | **R0 v0.3.1 T-03/T-12 的存档子区未落到 12/03/04**：12 §6.2 段 16 缺 `16B ecology_state`、段 18D 缺 `resources`/`gen_meta`，12:348 仍写“待 R0 v0.3 确认并给子区名”（`Ledger` 等“16E 或 18B”）、18 段缺 `resources`/`gen_meta`、§8 覆盖表缺 `resources`；03 Q-03-16 仍写“待 v0.3”且未写 `pending_hydro` 不入档；04 D/M 仍写“入 16E/18B 待 12 登记”；另 12:330 段 8 owner 写 `06/16`（应 `06/22`）、12:338 段 16 owner 写 `08/21`（R0 为 `08/21/12`） | 12:330/338/340/348/359/720；03:134/782/896/1238；04:1317/1341；R0 v0.3.1 T-03/T-12（`C-03/SAVE-16/18`） | R0 v0.3.1 已裁；12 为段表 owner，03/04 引用 | 12 按 T-03/T-12 落字（16B `ecology_state`（稀疏、入哈希）；18D `resources`（入哈希）、`gen_meta`（入 data_hash）；`pending_hydro` 不入档；修 owner 字段）并关 12:348/720 待定条；03/04 同步删“待 v0.3/16E”表述，改引 `〔R0:C-03/SAVE-16/18〕` | P1 |
| B-02 | 链 2 | **`IgniteCause`/`ExtinguishReason` 在 owner 章 04 无枚举定义**：19/21/27 均写明 owner=04，但 04 只有点火来源表（`Power/Lightning/Lava/Meteor/Ember/Dragon/Human`）与散用 `ExtinguishReason::{Fuel,Rain,Water,Ice,Manual,Element}`（04:532），无 `pub enum` 块；19:787-789/801 还提“若需 Spark/Hazard 变体由 04 扩展（X-28 已报 INBOX）”；27 O-27-09 仍用旧名 `ExtCause` | 04:425-458/510/532（缺枚举块）；19:787-789/801/1166；21:120/268；27:1515；21 §1.5（变体全集） | 04（owner；X-28 后续结论）；19/21/27 只引用；27 术语改名 | 04 §4.1/§4.4 补 `#[repr(u8)] pub enum IgniteCause { Power, Lightning, Lava, Meteor, Ember, Dragon, Human, … }`（含 X-28 待裁的 Spark/Hazard 取舍）与 `ExtinguishReason` 块并写明判别码只追加；27 把 `ExtCause` 统一为 `ExtinguishReason`；02 §3 登记两行 | P1 |
| B-03 | 链 1/4 | **`ChronicleEntry` 4 字段与 `ChronKind` 扩展未并入 08**：22 §3.2 明言“由 08 R2 合入 `ChronicleEntry`”（`calendar/faith/deity/era`），22 §10.3 `world_hash` 覆盖清单与 S3 断言（22:1257）已按含 4 字段写；08 §9.3 的 `ChronicleEntry`/`ChronKind` 仍是旧版，且 08 `ChronKind` 缺 `DoomOmen/DoomStart(ed)/DoomEnd(ed)/DoomAverted/Prophesy/KinSlain/DragonSlain/Usurped/DynastyFounded/HeroFell/MandateGranted/RealmFell/Schism/Miracle/RelicFound/…`，并存在同义异名（`Heresy`↔`Schism`、`EraEntered`↔`EraAdvanced`、`Plague`↔`PlagueStarted/Ended`、`Disaster`↔`DisasterStruck/GreatDisaster`、`Founding`↔`SettlementFounded`）；22:403 追加清单写 `DoomStart/DoomEnd` 而 21/22 正文统一为 `DoomStarted/DoomEnded`；22 §3.2 仍要求 08 §9.3 把“Story Sifting 预留（不实现）”改口 | 08:1021-1043；22:377-407/1137-1145/1255-1257；21:692/799/932；27 O-22-04 | 08（`ChronicleEntry`/`ChronKind` owner）+ 22（映射表） | 08 §9.3 合入 4 字段（可选、默认值、向后兼容）、把 22:403 清单按 21/22 正文统一（`DoomStarted/DoomEnded`）落为 `ChronKind` 变体并消异名（旧名保留别名注）、把“Story Sifting 预留（不实现）”改为“实现归 22 `STORY_SIFT`”；22 关 O-22-04 | P1 |
| B-04 | 链 5/6 | **火种开局数量口径矛盾**：01 P1/R-03、14 §6.1、26 P1 要求“**2–4 处**、每处 3–6 户、每户 2 成人、面积独立”；06 §2.9 伪代码与 06 T26/MUST-06-13 写死“**3 处**（`pick_ignition_sites(3,24)`）”；15:439 `founders == 3 处 × 6 户 × 2`；22:1255 S0“3 处 × 3–6 户；约 24 成人” | 01:35/295；14:465；26:158；06:479/1118/1221；15:439；22:1255 | 01 P1（需求 owner；14/15 规则：阈值从 01 读） | 06 §2.9 改 `pick_ignition_sites(n, 24)`，`n ∈ 2..=4` 由 `seeds.ron`/合格地数决定（≥2 合格地取 2–4，受 01 P1 约束），T26/MUST-06-13 断言区间与面积独立；15:439 改“founders ∈ [2,4]×[3,6]×2”；22:1255 改“2–4 处（对照种子 3 处）”，成人区间 12–48 | P1 |
| B-05 | 链 1/3 | **`RelKind` 同名异义且 06 声称与 05 共用**：05:309 / 20:500 的 `RelRow{kind: RelKind}` 是**物种级反应种类**（RON 值 `Fear/Hunt/Pack/Raid/Scavenge/Symbiosis/Parasite/Domesticate/FearIfArmed`，行结构 `RelRow{kind, range, weight_q, when, priority, cooldown, source, rule}`）；06:206/231 的 `RelKind` 是**人级关系边位集**（`Kin/Parent/Child/Sibling/Spouse/Friend/Rival/Enemy/Mentor/Student/Colleague/Liege/Vassal`），06:244/1139 还写“关系表与 05 §4 物种级关系表共用 `RelKind` 与 `when` 求值器”；22:537 `ObservationRow.relation: Option<RelKind>` owner=06；02 登记簿与 27 术语均无 `RelKind` 条目 | 05:309/280-310；20:500/559-566；06:206/231-244/1139；22:537；02（无）；27（无） | 06（人级 `RelKind`）+ 05/20（物种级改名为 `ReactionKind`） | 05/20 物种级改为 `ReactionKind`（`RelRow.kind: ReactionKind`），06 保留 `RelKind`；删改 06:244/1139 的“共用 `RelKind`”（只共用 `Condition`/`when` 求值器，不共用 kind 枚举）；02 登记两行、27 增两条术语 | P1 |
| B-06 | 链 4 | **12 章确定性分级命名与 `SaveHeader` 滞后**：12:9（“确定性分级（L1/L2/L3）”）、12:46（§1.1 标题 `L1 / L2 / L3`）、12:52/57/568/628/666/683/725/738 仍用 `L1/L2/L3`；全章无 `DetL1–3`、无 `SaveHeader` 字样（15:52/344 与 27 T192/K2-79 已引 `SaveHeader`；R0-DEC-19 统一 `DetL1–3`；27 V-21 点名 12 R2 必补） | 12:9/46/52/666/683/738；15:52；27:285/1384（T192/V-21）；R0-DEC-19 | R0-DEC-19；12 为 owner；14/16/23/24 已改用 `DetL1–3` | 12 全章 `L1/L2/L3`（指确定性分级处）→`DetL1/DetL2/DetL3`（测试层 L0–L9、模拟档位 LOD0–L3 保留），§1.1 标题同步；§6.1 增 `SaveHeader { save_version, data_hash, gen_version, schema_version, world_seed, format_major/minor, … }` 映射到 `〔R0:C-03/SAVE-01..05〕`；27 V-21 标关闭 | P1 |

### P2（14 条：机械对齐 / 待裁 / 关闭过期 open）

| 编号 | 链路 | 问题 | 两边章:行 | 权威归属 | 修法（一句话） | 级 |
|---|---|---|---|---|---|---|
| B-07 | 链 1/4 | **02 类型登记簿缺 21/22/23/24 新类型**（02:245 自称“唯一登记处”）：无 `SnowPack`/`GroundMods`/`FloodCell`/`LavaCell`/`Hazards`/`FaithWorld`/`Modifier`/`RelicInstance`/`Ruin`（21，`Hazards` 与 `FaithWorld` 均入 16C/16D 与 `world_hash`）；无 `HistoryEvent`/`EventCategory`/`EventLog`/`ObserverView`/`ImportanceScore`/`StoryPatternDef`/`StoryCard`（22）；无 `NarrativeLog`/`ChronicleBrief`/`NarrativeMeta`/`NarrativeCmd`/`LlmTaskKind`（24，行 56 仅一括 `NarrativeRecord/Proposal/ExternalInput/TaskSpec`）；无 `overlay_ops`/`PeerId`/`Role`/`Authority`/`NetMsg`/`SyncRing`（23）；且行 39 owner 写“22（`Event` 见 12/06）”未拆 | 02:245/287/301-305；21 §1.4/§7；22:68-83；24:159-215/1002；23:102/371；27:1122（C-07）/1346（O-21-05）/1362（O-23-09） | 02（登记簿 owner）；各章提供清单 | 02 §3.6 追加行（照抄各章 owner/段/哈希列，21 至少含 `Hazards/SnowPack/GroundMods/FaithWorld/Modifier/RelicInstance/Ruin/DoomRun`，24 拆行含 `NarrativeLog/ChronicleBrief/NarrativeMeta/NarrativeCmd/LlmTaskKind`，22 含 `HistoryEvent/EventCategory/ObserverView/ImportanceScore/StoryPatternDef/StoryCard`，23 含 `overlay_ops/PeerId/Role/Authority/NetMsg`）；关 O-21-05/O-23-09/O-24 登记项 | P2 |
| B-08 | 链 2 | **21 把 `WIND` 误引为 `FD-31`**：21:298 写“`FD-31 WIND`（8）”，21:1046 表行写“`FD-31`（13 表 `0x008B WIND`）”；13 表 `FD-31 = 0x0064 FAMILY`、`WIND = FD-64`（13:403/436） | 21:298/1046；13:403/436 | 13（FD 唯一表） | 21 两处 `FD-31`→`FD-64` | P2 |
| B-09 | 链 2/3 | **16 引用的 FD 区间与 13 表不符**：16:256 写“经济与政权 40 tick（`FD-32…FD-39`）”，但 13 表 `FD-32..34`＝SETTLEMENT/JOB_CYCLE/TRADE（16 tick），`FD-35..44` 才是 40 tick 的 ECONOMY…TAX | 16:256；13:404-416 | 13（FD 表） | 16:256 改“`FD-35…FD-44`（40 tick）；聚落 16 tick 为 `FD-32…FD-34` / `FD-39`” | P2 |
| B-10 | 链 1/2 | **信仰日/投影双份**：08:541 `FaithState { favor: BTreeMap<FaithId,i16>, majority, last_ritual, faiths_alive }` 为聚落/政权侧结构；21:905/1094 又设世界级 `FaithWorld { favor, last_ritual_season, last_miracle_season, alive }`，两者**都**入 16D 与 `world_hash`，并写 `FaithState.favor` 为投影；02 行 37/54 把 `FaithState` 登记为 owner 21 而 08 定义；21:1279 O-21-03 待裁 | 08:541-550；21:57/796/905/1094/1228/1279；02:285/302 | 待主进程裁决（R0-DEC-06 只裁结算 owner=21，未裁两份 favor 的权威/哈希口径） | 裁“`FaithWorld.favor` 为唯一权威、`FaithState.favor` 不独立入哈希（读档由 FaithWorld 投影重算）”或“只留 `FaithState`”；02 登记 owner 统一；21/08 同步 | P2 |
| B-11 | 链 2 | **04↔21 写接口名/签名不一致**：04:240/408 定义“天气 → 04 湿度 `apply_weather_moist(ci, ticks)`”，雪位写“`CLIMATE` 唯一写入口”；21:31/53/218-219/288/289 用 `w.climate.set_moist(ci, li, delta)`、`set_snow(cell, bool)`/`apply_snow_cover`（21:120 又称“经 04 owner 的 `set_moist`/`set_snow`”） | 04:240/310/408；21:31/120/218-219/288-289 | 04（字段/写入口 owner） | 04 §3.5 明确 `set_moist(cell, delta)`（唯一写入口）与 `set_snow(cell, bool)`（CLIMATE 内部调）签名，`apply_weather_moist` 改为 `WEATHER` 调 `set_moist` 的批量封装名；21 同步为同一签名 | P2 |
| B-12 | 链 4 | **`CommandKind` 变体复制来源**：12:262 `CommandKind::{Player(PlayerCmd), Mod(ModCmd), Narrative(NarrativeCmd), Net(NetCmd)}` 与 12:254 `Issuer` 同名类重复；23:169 同表；R0 `TYPE-15` 注：“`CommandKind` 仅表示动作类型，不得用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源（12 章扩展的动作类归 12 章，R2 复核）” | 12:254-262；23:163-169；R0 `C-03/TYPE-15` 注 | 待主进程复核（R0 TYPE-15 明示交 R2）；12 为 `CommandKind` owner | 二选一裁决：① 认可为“按来源信封的负载变体”并写入 R0 §6.1 登记；② 改名去来源语义（如 `PlayerAction(PlayerCmd)`/`ModPatch(ModCmd)`/`NarrativeAction(NarrativeCmd)`/`NetControl(NetCmd)`）并以 `Issuer` 判来源；12/23 同步 | P2 |
| B-13 | 链 5 | **Genesis 的 `StageSeeds[16]` 未冻结 + 两套 DF 重试无衔接**：22:900/911 用 `StageSeeds[16]` 派生尝试种子（`stream(seed, WORLDGEN, 16, Tick(attempt), GEN_HISTORY_SALT)`，`attempt < MAX_ATTEMPTS=8`），R0 §2.4 只冻结 0–15、16–31 预留（03:337-344 同），O-22-01/X-34 待裁；03 §3.4 地形后验验收有独立 `reject_attempt` 0..=3（03:385 `derive_seed(seed, WORLDGEN, 0, Tick(0), REJECT_SALT ^ attempt)`）；22 §7.2 的 Genesis 重试发生在“世界生成管线末段之后”但 03 管线（步骤 0–16）未写该步、两套重试的先后/失败是否联动/`reject_attempt` 与 `attempt` 是否分别入档未定义 | 22:895/900/911/1362；03:326-344/382-387；R0 §2.4；27:1351 | 主进程/R0 登记槽 16=`GEN_HISTORY`；03/22 会签调用顺序 | 主进程裁槽 16 登记及派生式（与 03 的 `REJECT_SALT^attempt` 是否统一）；03 §3.1 管线表加注“步骤 16 后可选 `GENESIS` 子步（slot 16，默认关；在 03 管线通过后运行，失败不回滚地形）”；22 §7.2 写明与 `reject_attempt` 相互独立、两者均入 `gen_meta`/`data_hash` | P2 |
| B-14 | 链 1/5 | **已裁 M-09 项在 owner 章仍标 `[待裁决]`**：06:1240 O-06-07 `GroupAgent` 归属仍待裁（T-05 已裁 owner=06）；02:317 登记行 69 与 O-02-06 仍“待主进程裁决”；06:1246 O-06-13 24 个 LifeEvent 首版 P0 范围仍待裁（T-17 已裁首版 12 个：marry/have_child/apprentice/migrate/move_out/inherit/start_job/quit_job/promote/convert_faith/befriend/feud），06 §5.4 表未标 P0 | 06:1240/1246/944-971；02:317/889；27:1284（T-05）/1296（T-17） | M-09 裁决 T-05/T-17 | 06 关 O-06-07/O-06-13 并在 §5.4 表加“首版 P0”列（12 个 P0、其余 P1/P2）；02 行 69 改 owner=06 并关 O-02-06 | P2 |
| B-15 | 链 6 | **V3/V4 名称三章不一致**：16 §1.4 V3＝“性能 / 生态 / 灾害回归”、V4＝“美术 / 截图 / 跨平台”；01:239-240 与 14:673-674 仍 V3＝“生态 / 天气 / 灾害回归”、V4＝“美术 / 截图 / 性能 / 跨平台”（14:674 含“性能压测”）；M-08-1 以 16 为唯一编号；26 §1.2 已按 16 名称并注明合并口径 | 16:64-65；01:239-240；14:673-674；26:23-36 | 16（唯一编号，M-08-1） | 01 §8.2 与 14 §10.2 的 V3/V4 名称照 16 §1.4 改写（性能归 V3、V4 去掉“性能”），关 26 §1.2 合并口径注 | P2 |
| B-16 | 链 2/3 | **13 表两处小滞后**：`FD-12 INTEGRATE`（13:384）周期/阶段正确但未标“默认 `enabled=false`（D-02r，DA-11 严格等价通过才启，fallback=DeferredSettlement）”，与 `FD-49 EVO` 的标注不对称（13:336-340 伪代码有 `integrated=false` 安全分支，可作依据）；`FD-71 RELATION`（13:443）owner 仍写“06/16”（R0 v0.3 已改 06/22） | 13:384/443；R0 `C-02/SYS-0018`/`SYS-0092` | R0 | FD-12 说明补“默认关（D-02r）”；FD-71 owner 改“06/22” | P2 |
| B-17 | 链 4 | **24 段 21 侧车不在 R0**：`ChronicleBrief[]`/`NarrativeMeta{test_mode, effects_enabled, budget, notices}` 写入段 21 侧车，但 R0 `SAVE-21` 仅列 `Vec<NarrativeRecord>`（24:496/665 自标 O-24-03 待 R2）；`NarrativeMeta.budget` 是否入档与预算窗口口径（每游戏年 400 tick 滚动 vs UTC 日）待裁（24:1009 O-24-10） | 24:175-215/487-496/665/952/1009；12:342（段 21 定义）；R0 `SAVE-21` | 主进程/R0 变更 + 24 | 主进程裁：`SAVE-21` 扩为 `NarrativeLog { records: Vec<NarrativeRecord>, briefs: Vec<ChronicleBrief>, meta: NarrativeMeta }`（仍不进 `world_hash`，入 `file_hash`）并走 R0 变更；裁预算窗口口径；24 关 O-24-03/O-24-10 | P2 |
| B-18 | 链 3 | **09 `PATH_EXPANSIONS_PER_TICK=2048` 不在 R0 `PATH-01`**：R0 `C-04/PATH-01` 列 `PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE=8`、退避 5/60、`BLACKLIST=180`，无“每 tick 总扩展预算”；09:42/733/777/800/1086 与 D-09-14（09:1176）新增 `PATH_EXPANSIONS_PER_TICK=2048`（32×64，建议 2000–2500；O-09-07），13:139/580/D-13-11 写 2000–2500 | 09:42/800/1176/1223；13 D-13-11；R0 `C-04/PATH-01` | 主进程/R0 变更（09 提议，13 引用） | 走 `[CONTRACT-CHANGE]` 在 R0 `PATH-01` 增行登记 2048（或按 09 O-09-07 裁 1250/2048）并同步 `GATE-08`/`DEG-03`；09 关 O-09-07 | P2 |
| B-19 | 链 2 | **`HeatSources` 存档子区未定**：R0 `C-01/W-05` 只说“稀疏入档”；02:267 行 19 写“`Burns`/`HeatSources` → 18B / 16C”；12:340/490 两处均未列 `HeatSources`；19:990/1182 建议随 18C 并入 `elem` 部件（O-19-05/X-20）；21:1094 16C 清单无它 | 02:267；12:340/490；19:990/1182；21:1094；27 O-19-05 | R0 `SAVE-16/18`+`W-05`；12/19 会签后主进程登记 | 裁 `HeatSources` 归 **18C `elem` 子区**（与 `ElemChunk` 同生命周期/同部件哈希）或 **16C**（与 `WeatherState/Ember` 同）；12 §6.2/§8、02 行 19、19 §10、21 §7 四处同步；关 O-19-05/X-20 | P2 |
| B-20 | 链 5 | **03 步骤 16 `SiteCandidate` 无具名消费者 + `site_score` 签名不一**：03:318/823-824 输出 `SiteCandidate{cell, habitability, river_score, coast_score, ore_score, water_ok}`（默认关、不写热层），03:104 `WorldMap.sites: Vec<SiteCandidate>` 却列在 `WorldMap` 结构内（03:130 称 `WorldMap` 入 18D）；全项目无章消费 `SiteCandidate`——06 §2.9 `pick_ignition_sites(3,24)` 与 `site_score(w, c, season)`（06:466）不读 `habitability`；08:122 调 `world.site_score(c)` 只传 1 参、丢 `season`（08:134 又把 `site_score` 定义为“06 §9.1 六项”） | 03:104/130/318/823-824；06:466-479；08:121-133；`SiteCandidate` 无其他章命中 | 03（WorldMap/步骤 16 owner）+ 06（`site_score`/`pick_ignition_sites` owner） | 二选一：① 06 `pick_ignition_sites` 在步骤 16 开启时消费 `SiteCandidate.habitability`（预筛），关闭时现场 `site_score`（并给出 O(n) 扫描上限）；② 03 注明 `SiteCandidate` 仅调试/预览不入 `WorldMap` 存档。另统一 `site_score` 签名为 `site_score(w, c, season)`，08:122 改传 `season` | P2 |

---

## §3 待主进程裁决项（供 `INBOX.md` / `CONFLICT_ADJUDICATION.md`）

| # | 事项 | 选项 | 本组建议 | 关联 |
|---|---|---|---|---|
| D-B1 | `IgniteCause`/`ExtinguishReason` 变体全集（含 19 提的 `Spark`/`Hazard` 与 04 表的 `Power/Lightning/Lava/Meteor/Ember/Dragon/Human`） | A 仅现表 7+6；B 加 `Spark`/`Hazard` | **B**（一次性定全集，判别码只追加；04 落枚举，19/21 只引用） | B-02 |
| D-B2 | `FaithWorld.favor` 与 `FaithState.favor` 的权威/哈希 | A `FaithWorld` 唯一权威、`FaithState.favor` 只是投影不入哈希；B 保留 `FaithState` 唯一 | **A**（避免两份同入 `world_hash` 的投影一致性问题；08 只读投影） | B-10 |
| D-B3 | `CommandKind::{Player,Mod,Narrative,Net}` 是否算“复制来源” | A 认可为信封变体并写入 R0；B 改名去来源语义 | **B**（与 `Issuer` 正交，避免 12/23 两处来源真源） | B-12 |
| D-B4 | `StageSeeds[16]`=`GEN_HISTORY` 槽登记与派生式；与 03 `reject_attempt` 的关系 | A 登记槽 16 并保留两套独立；B 统一为一条重试链 | **A**（地形重试与历史 Genesis 独立，分别入 `gen_meta`）；03 加注 GENESIS 子步顺序 | B-13 |
| D-B5 | 24 段 21 侧车（`ChronicleBrief[]`/`NarrativeMeta`）进入 R0 `SAVE-21`；预算窗口口径 | A 扩 `SAVE-21`（仍不进 `world_hash`）；B 单独新子区号 | **A**（走 R0 变更，12/24 会签） | B-17 |
| D-B6 | 09 `PATH_EXPANSIONS_PER_TICK` 取值（2048 vs 1250 vs 按区域） | A 2048；B 1250；C 分区 | **A（2048，记 O-09-07 待 M13 复核）**，补入 R0 `PATH-01` | B-18 |
| D-B7 | `HeatSources` 存档子区（18C vs 16C） | A 18C `elem` 部件；B 16C | **A**（与 `ElemChunk` 同生命周期与部件哈希） | B-19 |
| D-B8 | `SiteCandidate` 的消费者与 `WorldMap.sites` 是否入档 | A 06 消费（步骤 16 开启时）；B 仅调试不入档 | **A**（默认关时现场评分，开启时预筛） | B-20 |

> 注：D-B1 的 `IgniteCause` 变体归属（X-28）与 B-05 `RelKind` 改名属于同一类“同名/悬空类型定名”，建议主进程一次打包裁决。

---

## §4 建议 R2 修订分派（owner 章 × 问题）

| owner 章 | 需修问题 | 动作摘要 | 预估 |
|---|---|---|---|
| **12 确定性存档与重放** | B-01（主）、B-06 | §6.2 落 16B `ecology_state`/18D `resources`/`gen_meta`、`pending_hydro` 不入档；修 08/16 owner 字段；§8 覆盖表加 `resources`；关 12:348/720；全章 `DetL1–3` + 补 `SaveHeader` | 1 轮 |
| **08 文明经济与政权** | B-03（主）、B-10、B-20 | §9.3 `ChronicleEntry` +4 字段、`ChronKind` 扩/消异名、Sifting 改口；`site_score` 传 `season`；随 D-B2 调 `FaithState` | 1 轮 |
| **04 气候与生态** | B-02（主）、B-01、B-11 | §4.1/§4.4 定义 `IgniteCause`/`ExtinguishReason` 枚举；D/M 行改 16B `ecology_state`；§3.5 统一 `set_moist`/`set_snow` 签名 | 1 轮 |
| **03 世界生成与地形** | B-01、B-13、B-20 | 关 Q-03-16（`resources`/`gen_meta`/`pending_hydro`）；管线表加 GENESIS 子步注；`WorldMap.sites`/`SiteCandidate` 归属 | 0.5 轮 |
| **06 人类个体与家庭** | B-04（主）、B-05、B-14 | 火种 `2..=4` 可配 + T26/MUST 断言区间；`RelKind` 只归 06（物种级改 `ReactionKind` 由 05/20）；关 O-06-07/O-06-13、§5.4 标 P0 12 | 1 轮 |
| **05 生物与神话生物 AI** | B-05 | `RelRow.kind` 改 `ReactionKind`；删“共用 `RelKind`” | 0.5 轮 |
| **20 内容数据大全** | B-05、B-07 | 同步 `ReactionKind`；补 `_lineage.ron` 等 02 登记清单（配合 02） | 0.25 轮 |
| **21 天气灾害与神话神力** | B-08、B-10、B-11、B-19 | `FD-31`→`FD-64`（2 处）；随 D-B2 调 `FaithWorld`/`FaithState`；随 B-11 调接口；随 B-19 定 `HeatSources` 段 | 0.5 轮 |
| **13 性能工程与基准** | B-16（+ B-18 引用） | FD-12 标默认关；FD-71 owner `06/22`；随 D-B6 同步 `PATH-01` | 0.25 轮 |
| **16 里程碑路线图** | B-09、B-15 | 16:256 改 `FD-35…FD-44`；与 01/14 统一 V3/V4 名（以 16 为准） | 0.25 轮 |
| **01 需求与约束** | B-15（+ B-04 权威） | §8.2 V3/V4 名照 16 改；确认 P1 “2–4 处”为唯一门槛 | 0.25 轮 |
| **14 测试与验证策略** | B-15 | §10.2 V3/V4 名照 16 改；确认 14:465 与 06 新火种口径一致 | 0.25 轮 |
| **15 经验教训清单** | B-04 | 15:439 `founders == 3×6×2` 改区间（3 处×6 户仅为对照种子） | 0.1 轮 |
| **22 宏观历史与涌现叙事** | B-03、B-13 | 22:403 统一 `DoomStarted/DoomEnded` 并关 O-22-04（08 合入后）；§7.2 写与 03 重试关系、关 O-22-01（随 D-B4） | 0.25 轮 |
| **24 LLM 叙述层** | B-17 | 随 D-B5 写 R0 `SAVE-21` 侧车；关 O-24-03/O-24-10 | 0.25 轮 |
| **02 技术栈与架构** | B-07、B-14 | §3.6 补登记 21/22/23/24 新类型；行 69 owner=06 并关 O-02-06；行 39 拆 owner | 0.5 轮 |
| **27 术语表与决策记录索引** | B-02、B-05、B-06、B-10 | 增 `RelKind`/`ReactionKind`/`IgniteCause`/`ExtinguishReason`/`SaveHeader` 条目；`ExtCause`→`ExtinguishReason`；关 V-21（12 改后） | 0.25 轮 |
| **09 寻路与空间索引** | B-18 | 等 D-B6 后改 `PATH_EXPANSIONS_PER_TICK` 注释与 O-09-07 | 0.1 轮 |
| **26 Demo 与逻辑验证用例集** | B-04、B-15 | P1 行引 06 新口径；删 §1.2 的 V3/V4 合并口径注（三章统一后） | 0.1 轮 |

---

## 附：本组核对通过的关键闭环（不再列问题）

- 链 2：`TerrainBase` 12 字段偏移/`state`/`flags` 位域在 03/04/19/02 逐字段一致；`EcoDynamic` `grazed` 衰减 10 tick 统一；`flow_dir` 编码与 `RiverClass` 派生一致；`SPREAD_LUT[255]=80`/顺风上界 240‰ 与 `slope_k_x10=0` 默认在 04/13/16 一致；`p=v/40` 在 19/21/13/16 一致；`weather-elem-bench` 数字在 13/19/21/26 一致且未写成达标。
- 链 3：`WHEEL_BUCKETS=4096`（13:454）与 02/12/21 一致；`JobClaim` 周期 4（07:D-07-09 关闭 OQ-07-01）与 13 `FD-22` 一致；`Price(i64)`/16 `GoodMap`/`Coin` T2/`TAX` 单写者一致；`learn_cycle` 40 tick（08:436-451）与 M-07 一致。
- 链 4：`StateHash` 50 tick 轻量 / `world_hash` 400 tick 或命令驱动在 12/23/26 一致；`InvalidateReason` 6 类在 12:286 与 23:216/309 一致；`SyncRing` 64 tick、`HashReport` 在 23 自洽；`overlay_ops` 已由 20 改名落地；段 17/19/20/21/22 在 12/23/24 一致。
- 链 1：`Where`/`Presence` 在 02/06/09/21 一致；`DeathCause` 15 变体在 04/06/00/14/27 一致；`kill` 五段 + ④b 继承顺序一致；`LifeEvent` 24 项与 22 `Event` 字段映射表一致。
- 链 6：01 MUST（W/P/H/C/E/PW/U/S/X）= 26 §3.1/3.2 行 id 集（X8 注为非 MUST）；`R-01…R-25` 01↔26 双向一致；GAP-01…24 全有 26 验收用例。
