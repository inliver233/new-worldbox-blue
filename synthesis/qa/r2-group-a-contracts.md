# R2 全量审校 · A 组：契约 / 接口一致性（只读）

> **审校范围**：R1 全部 **28 章**（`从零开始的全新worldbox文档大全（也是最初的草案）/` `00–27`；19/20 为嵌套目录路径 `19-元素与网格物理(CA/气压/热/化学).md`、`20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`）+ **7 分册**（`synthesis/volumes/01…07` + `04.appendix` + `EXTRA_INDEX`）+ `CONTRACTS-R0.md` **v0.3.1**（2026-12-18，唯一权威）。
> **输入基线**：`synthesis/qa/R2_REVIEW_PLAN.md` §2 A 组、`R1-interface-diff.md`（18 项：11 偏离/7 待核对）、`R1_CHANGES_CONSOLIDATED.md`、`SHARED_CONTEXT.md` §9–§14（M-01…M-11）、`synthesis/qa/r2-group-b-flow.md`（跨组引用 B-xx / D-Bx）。
> **方法**：只读脚本全量扫描（`〔R0:…〕` 2534 处括号引用逐 token 解析；类型 `struct/enum/trait/type` 定义处；`SYS-xxxx`/`SystemId::*`；存档段号；旧口径逐章 grep；测试 ID 族与 14/26/27 对表；D-xx 与 T 编号去重；`audit_blueprint.mjs --strict --json`）。所有"章:行"为 **2026-12-17T12:28Z 盘上快照**（章节头含 12-18 修订记录）；未改任何章节/分册/契约。
> **快照**：git HEAD `e00182f`（R1 wave-5 consolidation / R2 group A dispatched）。
> **严重度口径**（按 `R2_REVIEW_PLAN` §4.2）：**P0** 契约/事实错误（伪引用、错段号、错预算、错字段）；**P1** 重要不一致/缺口（影响 R2 出口或 I1–I6）；**P2** 表述/格式/优化。

---

## §0 统计与结论

### 0.1 问题计数

| 严重度 | 数量 | 编号 |
|---|---:|---|
| **P0** | **3** | A2-01（伪引用 `C-03/TYPE-59`）、A2-02（12/04 存档子区未落 R0 v0.3.1 T-03/T-12）、A2-03（13 仍写 96 B/chunk） |
| **P1** | **19** | A2-04 … A2-22（见 §2/§3 与 §7） |
| **P2** | **8** | A2-23 … A2-30 |
| 合计 | 30 | — |

> 计数口径：一条问题可跨多章合并；与 B 组重叠项在 `refs` 标 B-xx（不重复统计严重度）。`A2-xx` 为 A 组问题号，**不使用** `R2-A-xxx`（留给 R2 协调汇总时归并）。

### 0.2 结论（最严重 3 条）

1. **A2-01（P0，伪引用）**：20/22/25 三章共 **9 处**把 `ArtDef` 写成 `〔R0:C-03/TYPE-59〕`，但 R0 v0.3.1 的 `C-03/TYPE-*` 只到 **TYPE-35**（`ArtDef` 只登记在 02 附录类型登记簿**行 59**，R0 §3.2.1 无此类型行）。这是把"02 登记簿行 59"误当 R0 表行号；`ArtDef` 目前**没有 R0 可解析行号**。
2. **A2-02（P0，错段号）**：R0 v0.3.1 已冻结 `Ledger/corpses/meals/detritus_pool` → **16B `ecology_state`**、18D 增 `resources`/`gen_meta`（T-03/T-12），但 **12 章（存档 owner）** §6 表与开放问题（12:338/340/348/492/720）仍写"16E 可选世界规则或 18B 子区、待 R0 v0.3 确认"，04:1317/1341 亦同（DIF-12 未关闭；与 B 组 B-01 同源）。
3. **A2-03（P0，错预算数字）**：13 章（性能 owner）13:89 与 13:473 仍把 `BlockPresence` 写作"6 层×1024 bit = **96 B/chunk** → 1024² 约 96 KiB"，与 R0 v0.3.1 `C-04/MEM-05`（**768 B/chunk**、1024² 768 KiB、2048² 3 MiB，T-02）冲突（09 已改并注明作废，13 遗漏 2 处）。

### 0.3 总评

- **契约引用面**：28 章中 27 章以 `〔R0:…〕` 引用（2534 处括号引用、约 5,300 个 ID token，**98%+ 可解析**）；**仅 10 章 0 处括号引用**（用 `CONTRACTS-R0 C-0x/…` 明文写法，A2-16）。真实不可解析的 R0 行引用：**章内 12 处（9 处 TYPE-59 + 3 处错前缀）+ 卷册 5 处错前缀**，其余解析失败均为范围/章节级/描述性引用（见 §1.2）。
- **旧口径残留**：`1024 桶`、`0.30+0.70`/`planning 1.00`、`3×2048²`、`wb_engine/wb_replay/wb_testkit`、`9 阶段/9 步`、`BATTLE`/`WORLD_GEN` 旧名、`salt 计数器`、`wb_script` active 全部**仅出现在 deprecated/否定语境**（逐章 grep 与抽样复核通过）；**唯一实质残留是 96 B/chunk（A2-03）与 `world_hash@50 tick`（A2-04）**。
- **类型 owner 面**：`TerrainBase`/`ChunkHot`/`EcoDynamic`/`ElemChunk`/`Ledger`/`HealthState`/`MoodState`/`Persona`/`MemorySlots`/`RelGraph`/`Roster`/`HistoryEvent`/`StoryCard`/`NarrativeLog`/`NarrativeRecord`/`NarrativeCmd`/`ExternalInput`/`ModManifest`/`ModEnablePlan`/`WeatherState`/`WeatherCell`/`Hazard`/`WeatherKind`/`HazardKind`/`Where`/`Presence`/`Location`/`LayerId` 等均**单一定义且字段一致**；不一致集中在 **12/02/03/09/13** 的少数类型与命名（`ChunkMode` vs `SimMode`、`PathReq` vs `PathRequest`、`Chunk.owner` vs `TerrainBase.owner`、`Chunk` 156 B、`MemorySlots` 双写、`Command` 再写）。
- **编号族**：`SystemId` 74 行全表 **0 未知/0 错配/74 行全被引用**；`FD-01…FD-73` 73 行覆盖 0x0001–0x0094 全部核心号；存档段 0–22 唯一（旧 23–28/段 26 仅作废语境）；`V0–V4` 唯一、`I0–I6` 映射在 16 §1.6；`T01–T280` 未重排、`D-xx-yy` 00–26 共 341 条无重复。
- **audit 现状**：`node workspace/scripts/audit_blueprint.mjs --strict --json` → **exit=0；errors=0 / warnings=246**（基线 3 个 error 已全部修复：18:317、21:902×2）；`invalid_anchors=0`、`terms_forbidden=0`、`crossrefs_broken=0`、`links_broken=0`、`cgap 174/174`、锚点校验 414/414 通过。246 警告构成：`term_review` 185、`not_found_mention` 33、`unstamped_numbers` 28（每章 1 条）（详见 §5）。
- **DIF 关闭进度**：18 项中 **已修/可关闭 4 项**（DIF-03 大部分、DIF-09 主体、DIF-10 字段、DIF-14）、**部分修复 6 项**（DIF-01 章内已统一/R0 未改；DIF-06 06/00/22 已统一、02 未改；DIF-12 章内未改；DIF-15 未改；DIF-16 未回填；DIF-17 待裁）、**仍偏离 4 项**（DIF-02、DIF-04、DIF-05、DIF-07）、**待 R2 裁决 4 项**（DIF-08、DIF-11、DIF-13、DIF-18）。
- **量级判断**：A 组未发现需要重写架构的冲突；3 个 P0 与 P1 均为可由 owner 章局部修订 / R0 v0.4 一次登记关闭的接口收口问题。

---

## §1 契约引用合规

### 1.1 `〔R0:…〕` 引用覆盖（每章）

| 章 | 括号引用 | 可解析 ID | 章节级/通配 | 解析失败 | 备注 |
|---|---:|---:|---:|---:|---|
| 00 | 117 | 187 | 10 | 4 | 失败=1 处错前缀（`C-02/SAVE-04`）+ 组合写法；A2-20 |
| 01 | 14 | 18 | 1 | 1 | `C-02/TIME-01` 错前缀（A2-20） |
| 02 | 359 | 358 | 0 | 0 | 引用最多；但 Event/Item/FreqSpec 登记内容滞后（A2-07/08/15） |
| 03 | 146 | 161 | 0 | 0 | — |
| 04 | 94 | 123 | 0 | 3 | `D-07`/`A-01` 等非 R0 行混入括号（P2） |
| 05 | 35 | 37 | 0 | 0 | — |
| 06 | 42 | 50 | 0 | 4 | `C-02/SYS-0030/FREQ` 复合写法（FREQ 为 R0 节标签，可解） |
| 07 | 19 | 23 | 0 | 0 | — |
| 08 | 77 | 91 | 0 | 1 | 同 06 `SYS/FREQ` 写法 |
| 09 | 58 | 56 | 7 | 0 | — |
| **10** | **0** | 0 | 0 | 0 | **全章无 `〔R0:…〕` 括号引用**，25 行用 `CONTRACTS-R0 C-0x/…` 明文（A2-16） |
| 11 | 10 | 16 | 0 | 0 | — |
| 12 | 72 | 97 | 0 | 0 | 引用形式合规；内容滞后见 A2-02/04/05 |
| 13 | 94 | 98 | 9 | 1 | `C-02/SYS-xxxx` 为模板占位（P2）；预算行一致 |
| 14 | 22 | 21 | 0 | 0 | — |
| 15 | 11 | 21 | 0 | 1 | `C-02/TIME-01`（A2-20） |
| 16 | 50 | 59 | 1 | 5 | `C-01/C-03`、`C-01/C-02/C-03/C-04` 表级写法（P2）；`STAGE-01…08/STAGE-IO` 为有效范围 |
| 17 | 9 | 6 | 0 | 0 | — |
| 18 | 25 | 16 | 1 | 0 | — |
| 19 | 80 | 102 | 0 | 0 | — |
| **20** | 27 | 24 | 0 | 5 | **5 处 `C-03/TYPE-59` 伪引用**（A2-01）+ 明文 1 处 |
| 21 | 37 | 51 | 0 | 0 | — |
| 22 | 61 | 63 | 2 | 0 | 明文引用 `C-03/TYPE-59` 1 处（A2-01） |
| 23 | 108 | 119 | 0 | 1 | `R0-OPEN-08` 混入括号（P2） |
| 24 | 40 | 61 | 1 | 0 | — |
| 25 | 17 | 16 | 0 | 1 | `C-03/TYPE-59`（A2-01）+ 明文 1 处 |
| 26 | 17 | 15 | 2 | 0 | — |
| 27 | 28 | 21 | 2 | 0 | — |
| **章合计** | **1669** | ~1910 | 36 | 27 | — |
| **卷册合计** | **865** | ~1220 | 61 | 38 | 见 §2.3 跨册一致性 |
| **总** | **2534** | ~3130+ | 98 | 65 | `resolveBody` 区间只计端点，实际解析 ID token ≈5,300 |

### 1.2 不可解析的 `〔R0:…〕` 清单（真实错引 + 归类）

**A. 真实错引（需修）**

| # | 位置 | 原文（节选） | 问题 | 级 |
|---|---|---|---|---|
| 1 | 20:100,133,207,356,1109,1185；22:1322；25:232,1025 | `〔R0:C-03/TYPE-59〕`（及明文引用） | R0 无 TYPE-59（只到 TYPE-35）；`ArtDef` 仅在 02 登记簿行 59 | **P0**（A2-01） |
| 2 | 00:112 | `〔R0:C-02/SAVE-04〕` | 表前缀错：SAVE-04 属 C-03 | P1（A2-20） |
| 3 | 01:139；15:43 | `〔R0:C-02/TIME-01〕` | 表前缀错：TIME-01 属 C-04（`C-04/TIME-01`） | P1（A2-20） |
| 4 | vol01:166 | `〔R0:C-01/W-01…W-06、SAVE-18〕` | SAVE-18 应为 `C-03/SAVE-18` | P2（A2-23） |
| 5 | vol01:167 | `〔R0:C-02/WHEEL-01、SAVE-16、R0-DEC-11〕` | SAVE-16 应为 `C-03/SAVE-16` | P2（A2-23） |
| 6 | vol03:512、919 | `〔R0:C-03/CRATE-06、GATE-02/13〕` | GATE-* 属 C-04 | P2（A2-23） |
| 7 | vol05:463 | `〔R0:C-02/SYS-0018、C-04/GATE-04、HASH-01⑦、R0-DEC-15〕` | `HASH-01` 属 C-02（此处沿用 C-04 前缀） | P2（A2-23） |

**B. 非行号/描述性写法（不阻塞，建议规范化，P2）**

- **表级简写**：16:9 `〔R0:C-01/C-03〕`、16:95 `〔R0:C-01/C-02/C-03/C-04〕`（建议 `C-01…C-04`）。
- **章节级/通配引用（98 处）**：`C-04/§4.2`、`C-04/§4.2.1`、`C-04/§4.7`、`C-01 §1.7`、`C-02 引言`、`C-04/*`、`C-02/SYS-*`、`C-03/SAVE-*` 等——R0 中 §/节标题确实存在（§4.2/§4.2.1/§4.7/§1.7/引言），但**不能按行号解析**；建议 R0 审校工具容忍"节引用"白名单，正文优先写行号。
- **括号内混入描述/裁决号**（约 20 处）：如 04:117/898 `C-02/SYS-0076、D-07`、04:1276 `C-01/W-01、D-01、D-02；A-01 重访信号`（**歧义**：`D-01` 在 `C-01/` 前缀下会被解析为派生层 `C-01/D-01` shadow，但作者意指裁决 D-01/D-02）、23:1358 `…；R0-OPEN-08`、vol04:137/289/1207/1325 `…、F-07`、vol04:296/323/736/1326/1330（括号内夹带中文短语与 `、`）、vol02:599 `SEASON 0x0074`、vol02:695 `STAGE-2B 语义见…`、vol05:499 `…；CH-09 §2`、vol03:229 `…、D12-08`、vol01:156 `C-04/TIME/TIER`。建议把非 R0 编号移出 `〔R0:…〕` 括号。
- **占位写法**：`C-0x/ROW`（10 处）、`C-0x/行号`（2 处）、`C-0x/…`（4 处）、`C-02/SYS-xxxx`（13:354）、`C-03/CRATE-xx`（vol01:266）、`…`/`*`（44 处）——属"格式说明"语境，非错引。
- **解析器误报（实际有效）**：16:161/vol06:123 `STAGE-01…08/STAGE-IO`、vol06:86 `GATE-03…06/15`、vol07:1056 `STG-2A/2B/4/4P`、vol04:103/109/110/282 连续数字缩写（`0010/0011/0012` 等）、vol02:831 `STG-1…STG-SUM`。

### 1.3 旧口径残留逐章 grep（全量）

> 口径：`命中总数` 为 28 章 + 7 册全文；`有效残留` 为**非 deprecated/否定语境**的命中；逐条抽样已人工复核。

| 旧口径/禁用写法 | 命中 | 分布 | 有效残留 | 结论 |
|---|---:|---|---:|---|
| `96 B/chunk` | 11 | 13×2、09×5、27×1、vol05×3 | **2（13:89、13:473）** | **A2-03（P0）**；09 为更正说明、27/vol05 为台账/作废语境 |
| `ctr`（salt 计数器旧写法） | 5 | 12:134-136/668、27:834 | 0（但引出 `stream_ctr` 未入 R0 → A2-24） | 12 明确"局部循环下标、不入档" |
| `0.30+0.70` / `planning 1.00` | 8+ | 13:126/856、27:772/849、09:804/1167、vol03:903、vol04:131、vol05:167/923 | 0 | 全部 deprecated/被否语境 |
| `0.30+0.50`/`0.80=4u0.30+4p0.50` 正确口径 | 6+ | 13/02/vol05 | — | 一致 |
| `1024 桶` | 6 | 13:443/857、26:496、27:279、vol02:39/1078 | 0 | vol02:1078 为 25-FMG 直方图，无关；其余均为作废说明 |
| 旧段号 `20–28`/`段 23–28`/`段 26` | 21 | 12:720、17:596、27:285/586/739/1138/1314、07:106/1065/1076/1134、vol04:137/289、vol06:259/274 | 0 | 全部作废/已关闭语境（`SAVE-23..28` 0 命中） |
| `3×2048²` | 11 | 10:1010/1090、25:912/1049/1141、27:567/797/1069 | 0 | 全部旧案 deprecated（M-03③ 统一 high 仅 `atlas_entities` 4096²） |
| `wb_engine` / `wb_replay` / `wb_testkit` | 17 / 14 / 15 | 02、vol01/05/06/07 等 | 0 | 全部"无/不设/删除"语境 |
| `wb_script` active / 成员 | 233 / 0 | 全 28 章 + 7 册 | 0 | 全部"保留名、不创建；13 active + 1 reserved"；无 script-bench 入主线 |
| `9 阶段` / `9 步` | 43 | 00/02/03/08/12/13/15/26/27/vol01-07 | 0 | 全部"不是第 9 阶段/旧 9 步 deprecated"（08:849/1205 的"第 480 步"为前作世界步数，非阶段） |
| `BATTLE` | 22 | 00/02/12/27/vol01/03/04/05/07 | 0 | 全部"已拆 COMBAT+WAR/不存在" |
| `WORLD_GEN` | 1 | 02 | 0 | 别名说明 |
| `salt 计数器` | 71 | 全章 | 0 | 全部"删除/无 salt 计数器" |
| `未加 Det 的 L1/L2/L3` | 832 | 全章+卷册 | 见 §3/§2 | 大数为 `L0–L9` 测试层、`LOD`、`L1–L3` 渲染/子项；**确定性分级旧名集中在 12 与卷册**（A2-05） |
| `DetL1–3` | 187 | 00/14/16/18/23/24/27/vol05 | — | 新名已广泛落地（00/14/16/23/24/27/vol05 一致） |
| `LOD0–LOD3` | 184 | 00/01/04/05/06/10/14/16/20/25/27/vol01/03/05 | — | 新名已落地；12:191 与 02:381 仍写 `L0–L3` 模拟档（A2-05） |
| 旧里程碑 `M10–M14` | 221 | 00×9、01×1、02×7、03×2、04×4、05×2、06×6、07×2、08×33、09×12、10×1、11×7、12×6、13×16、14×3、15×7、16×21、17×2、21×6、22×5、24×1、27×21、vol01×16、vol02×3、vol03×4、vol04×8、vol05×8、vol06×1、vol07×8 | **操作引用仍多**（见 §2 DIF-04） | A2-06 |
| `V1–V6`（16 引用旧集） | 16:268/360/421/508/529 | `26 V5 子集`、`26 V3/V5 子集`、`26 V6 子集` | **5 处** | A2-09（DIF-15 未修） |
| `M25-*` | 34（25×27、26×7） | 25、26 | 未回填 `M-25-xx` | A2-10 |
| `MUST-<NN>-xx` | 118 | 00×14、06×16、09×16、13×8、15×21、16×17、18×10、20×12、25×1、26×1、27×2 | 主编号未统一（14 §1.3 已定别名） | A2-10 |
| `T-MILE` | 33 | 14×1、16×17、18×6、26×3、27×5、00×1 | 14 §1.3 缺 09 | A2-10（P2 子项） |
| `每 50 tick … world_hash` | 63 | 12/14/16/23/24/26/27/00/vol* | **1（12:617）** + 14:404 歧义 + 26:467 不一致 | A2-04 |
| `HashCadence` | 41 | 12×6/14×3/16×3/18/23×5/24×5/26×7/27×11 | 无结构定义（12 仅内联枚举写法） | A2-04 |
| `StateHash` | 211 | 全章 + 卷册 | — | — |
| `wb_content`/`wb_intuition` | 17 / 2 | 全章 + 卷册 | 0 | 均为"不改名/不新建"语境 |
| `EV-DEMO` | 59 | 14×10、16×4、26×33、27×4、01×8 | 0 | M-08-1 归口：26 登记、14 引用 |
| 存档段/预算/分频/SystemId 数值 | — | — | **0 私造** | 13 预算表与 R0 C-04 两列逐项一致（2.32/4.00；0.55/1.10；0.80=0.30+0.50；0.50=0.20+0.30；PathQueue 1.0 峰值/0.20–0.40；BUD-GEN≤300/100；BUD-CMD 0.02/0.05；BUD-SCRIPT=0；ENV-01≤0.13） |

**结论**：旧口径 grep 的"命中"绝大多数是**合规的 deprecated 标注**（这是 R0 §5.1 要求的留痕）；真正需要修的只有 A2-03（13 两处）与 A2-04（12:617 等）。

---

## §2 逐项关闭 R1-interface-diff（11 偏离 + 7 待核对）

> `状态`：**已修** = 盘上已改且一致；**仍偏离** = 未改/部分未改；**需裁决/登记** = 需 R0 v0.4 或主进程裁决。

| DIF | 类别 | 当前位置（盘上） | 状态 | 证据 / 剩余缺口 | 关联 |
|---|---|---|---|---|---|
| **DIF-01** | `Wake` owner | R0:574；07:61；09:80-82/836/1172/1217；02:311 | **章内已修；R0 未改（需 R0 v0.4）** | 07 定义 `enum Wake{At(Tick),FreeAt(Location),SupplyAt(Location),Path(Cell),Vessel(VesselId),Worker(PersonId)}`；09 只约定 `Wake::Path(Cell)`；02 行 63 owner=07、行 51 标注拆出；**R0:574 仍写"`Wake` 由 09 权威定义"** | A2-12 |
| **DIF-02** | 确定性命名 `DetL1–3` | 12:5/9/46/50-52/57/568/628/666/683/725/738；12:191 模拟 LOD `L0–L3`；02:381 `L0–L3`；vol01:785、vol02:183、vol03:199、vol04:57、vol06:61/82、vol07:301 | **仍偏离** | 12（owner）仍用 `L1/L2/L3` 作确定性分级（0 处 `DetL1–3`），并继续用 `L0–L3` 写模拟档位（应 `LOD0–LOD3`）；02:404/408/410/820 同；卷册 6 册旧名；已改：00/14/16/18/23/24/27/05:659/vol05:659-669 | A2-05 |
| **DIF-03** | LOD 命名 `LOD0–LOD3` | 02:317/381；04/05/06/07/08/09/12/13/22 | **大部分已修；残留 12:191、02:381** | `LOD0–LOD3` 已 184 处落地（00/05/06/10/14/16/20/25/27）；旧 `L0–L3` 指模拟档位的仅在 12:191（"L0 完整个体 / L1 简化代理 / L2 统计群体 / L3 rtsim 表"）与 02:381（"或 L0–L3 四档"） | A2-05 |
| **DIF-04** | 旧里程碑 `M10–M14` | 221 处（24 章）；操作引用重点：08（33）、13（16）、09（12）、02（7）、11（7）、21（6）、22（5）、04（4）、06（5）、03/05/07（各 2）、24（1） | **仍偏离（未映射）** | 例：08:5「§5–§9 属 M12」、08:172-174「M9–M12/M12」、08:888/898「M12 最小版」、13:126「M13 `wb_headless bench`」、13:730、09:327/440/450「M10 前」、02:404/408/410/447「M13 备选/M0–M12」、21:1234、22:302; 16 已废弃旧号并给映射（fusion-notes §1），但未回填各章。**需 16 出"旧→新"速查表并按章改写/标注「旧编号」** | A2-06 |
| **DIF-05** | 哈希节奏 (`StateHash` 50 tick ≠ `world_hash` 400/命令驱动) | 12:617；14:404；12:503/627/712/723；26:383/467/505；R0:253/747；23:239/1361；16:278/812/878；27:298/1103 | **部分修（仍偏离）** | **12:617 仍写"每 50 tick 比 `world_hash`"**；14:404 写"loopback 双实例每 50 tick 一致"（未写明 `StateHash`）；**12 未落 `HashCadence` 结构**（仅 12:503 内联 `HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 字样，无 struct/config/test ID；O-26-03 要求 12 §8/§13 写入）；26:467 `M-26-05` 写"`StateHash` 每 tick + `world_hash` 每 400 tick" 与 26:383"周期 `StateHash` 每 50 tick"不一致；R0:253/747 仍写 50 tick `world_hash`（`GATE-03` 字面）；**已修**：14:385/394/446/925、16、23、24、26:383/442/505、27:298/490/1037/1084 | A2-04 + R0 v0.4 |
| **DIF-06** | `Event`/`EventKind` owner | 02:287、02:397；00:101-102；06:853/874；22:21/71/106/122 | **仍偏离（仅 02）** | 00:102 定 06 §5.1 定义 `Event`/`EventKind`、22 定义 `HistoryEvent`/`EventCategory`；06 定义 `Event`；22 声明不重定义；**02:287 仍写"22（`Event` 见 12/06）"、02:397 仍写"`Event`/`EventKind` 由 22 章定义"** | A2-07 |
| **DIF-07** | `Item` 字段副本 | 02:228 vs 07:39 | **仍偏离** | 02:228 仍 `pub struct Item { id, kind, amount, loc, reserved }`（缺 `track/quality/durability/max_durability/spoil_at`）；07:39 含全部字段；02:230 自称"字段由 07 定义、02 只登记"与自身代码块矛盾。修：删 02:228 副本或改 `类型见 07 §1.1` | A2-08 |
| **DIF-08** | 同名 `Receipt` | 07:55；R0:534（TYPE-06）；02:233；00:105；27:314；02:310 | **待裁决（已文档化、未改名）** | 07:55 保管回执 `Receipt{op, lot, accepted, blocked, wake}` vs `wb_api::Receipt`（TYPE-06）；00:105/02:233/27:314 已注明"两个同名类型须区分"；是否改名 `CustodyReceipt` 待主进程裁（建议：**保留 07 名 + 文档强制限定 + 在 02 登记簿行 62 已注**，或统一改名） | A2-26 |
| **DIF-09** | `PatchOp`/`overlay_ops` 登记 | 23:588-590；20:108/115/168/224；02 行 57；R0 TYPE 表 | **主体已修；登记未补（P2）** | 20 已改名 `overlay_ops`（`OverlayOp`，与 `PatchOp` 不同名，20:224）；23:588 闭集 `PatchOp`（表中 7 行 = 8 类含 `Remove/RemoveList`、`New`）；23:590 注仍写"20 章…**在 R2 改名** `overlay_ops`/`mod_ops`"（措辞过时，且 20 实际只用 `overlay_ops` 未用 `mod_ops`）；R0 `C-03/TYPE-*` 仍无 `PatchOp`/`OverlayOp` 行；02 行 57 有 `PatchOp`、无 `OverlayOp` 行 | A2-25 |
| **DIF-10** | `ArtDef` 字段 | 20:100/133/207/264/308/351；25:221-232/1025/1144；02 行 59 | **字段已修；引用造假（P0）** | 20 正式 Schema 的 `art: ArtDef{template, palette_series, parts, scale, anims, hit_body}` 与 25 一致；Q-25-04 已标"已对齐"；样本文件 `data/creatures.sample.ron` 仍是最小 seed `art:(template,tier,size_cells)`（20:356、25:232 已注明）；**但 20/22/25 引用的 `〔R0:C-03/TYPE-59〕` 不存在**（A2-01） | A2-01 |
| **DIF-11** | `NarrativeLog` 侧车 vs SAVE-21 | R0:617；24:159/197-213/496/665/952；22:1036；27:1103 | **待裁决（需 R0 v0.4）** | 24 `NarrativeLog{schema_version, records, briefs, meta}`（briefs=`ChronicleBrief[]`、meta=`NarrativeMeta`）；records 行严格等于 R0 SAVE-21；24:496/665/952 自标"侧车未登记、待 R2"；22:1036 已对齐不消费 meta；建议主进程按 B 组 D-B5（A：扩 `SAVE-21` 注侧车，不进 `world_hash`） | A2-13 |
| **DIF-12** | 04 存档段 16E/18B | 04:1317（M-04-28）、04:1341（开放问题 9）；另 **12:338/340/348/492/720** | **仍偏离（未改）** | R0 v0.3.1：`Ledger/corpses/meals/detritus_pool` → **16B `ecology_state`**（稀疏、入 `world_hash`）；`Burns` → 18B（W-04）；18D 增 `resources`/`gen_meta`。04:1317 仍写"入 16E/18B 子区"；04:1341 仍写"R0 v0.2 未定…按入 16E/18B 子区"；**12（owner）12:348 仍写"16E 可选世界规则或 18B 子区…待 R0 v0.3 确认"、12:720 仍写"已登记入 16E/18B 子区（待 v0.3）"、12:338 缺 16B `ecology_state`、12:340 缺 18D `resources`/`gen_meta`**（B-01） | **A2-02（P0）** |
| **DIF-13** | 灾害计数口径 | 21:5/1189/1192/1227/1253；16:65/593；27:1178；26:123 | **仍偏离** | `HazardKind` 14 判别值（D-21-03：12 可入表 + `Blight` 预留 + `Wildfire` 仅 Cue）；21:1227 正确；但 21:5「10 类 FSM」、21:1189「10 类灾害」、21:1192「`hazards.ron` 10 类」、21:1253「**9 类灾害**（…共 13 项）」自相矛盾；16:65/593 与 27:1178/1205 沿抄"9 类灾害"；26:123 写"9 类灾害"。建议统一句式：「**可生成 12 类 + 1 预留（Blight）+ 1 仅 Cue（Wildfire）= 14 判别值；9 个 FSM 算法族**（如保留 9 类说法须给出族定义）」 | A2-11 |
| **DIF-14** | O-22-02 过时（1024 桶） | 22:1059/1084/1385；13:443/857；27:279 | **已修（可关）** | 22:1385 `O-22-02` 已标 `[已关闭]`，13 已 4096；无剩余 | 关闭 |
| **DIF-15** | 16 旧 V5/V6 引用 | 16:268、360、421、508、529；26:37-48 映射表 | **仍偏离** | 16:268「26 V5 子集」、16:360「26 V3/V5 子集」、16:421「26 V5 子集」、16:508/529「26 V6 子集」；26 已按 M-08-1 映射（旧 V5→V2 主、旧 V6→V4 主）→ 16 应改新号或注「旧 V5（→V2）」 | A2-09 |
| **DIF-16** | 测试 ID 族 | 25:1064-1101（`M25-*` 27 处）；26:117/236/258（`M25-*` 7 处）；00/06/09/13/15/16/18/20/27（`MUST-<NN>-xx` 118 处）；26:121（`T-MILE-01…09`）vs 14:71（`T-MILE-01…08`） | **仍偏离（未回填）** | 14 §1.3 已定规范名 `M-<NN>-xx`（行 72）并把 `T-MILE-01…08` 入表（行 71），但：① 25/26 仍 `M25-*`，无 `M-25-xx`；② `MUST-<NN>-xx` 仍为 00/06/09/15/18 等主编号（14 只列 13/16/20 为兼容别名）；③ 14:71 写 `T-MILE-01…08`，而 16:815/824/871、26:121/227 为 `01…09`（16 有 `T-MILE-09`，对应 `MUST-16-09`）。注：`WX-xx` 研究号 vs `T-WX-xx` 测试号已在 14:47 规则②与 26:123 注明（**可关**） | A2-10 |
| **DIF-17** | 预算残留 | 13:161/939-940；09:578/802/1176/1223；20:1034/1203；26:513；00:653 | **待裁决（R0 v0.4）** | O-13-13（2b 64k vs 4.96 ms）、O-13-14/O-09-07（`ASTAR 384` vs 512–768；`PATH_EXPANSIONS_PER_TICK=2048`/`PATH_SLICES_PER_TICK=32` 未入 R0 `PATH-01`）、O-20-04（0.35–0.7 ms 设计估算 vs `STG-4U` 0.20/0.30）、O-26-08（未登记原型：`[EV-P 待分配]`，预留 EV-P36+）均为 `[待裁决]/[待实测]` 且未冒充达标；09:1176 D-09-14 把"固定工作量 4096"写成"降至 2048"，与 R0 `FLOW_NODES_PER_TICK=4096` 是不同量（扩展/tick vs 流场节点/tick），措辞易混 | A2-14（+ B D-B6） |
| **DIF-18** | 杂项契约（9 项） | — | **部分已修；6 项待统一** | 见下表 | A2-15/17/19 |

### 2.1 DIF-18 九项细目

| # | 子项 | 现状 | 状态 |
|---|---|---|---|
| 1 | `Chunk` 156 B 断言 | 02:210/261、03:271 仍写 "156 B/块"；03:882-891 结构实为 `hot`(16 KiB) + `elem`(8)+`territory`(8)+`revision`(8)+`dirty`(128)+`active`(1)+`last_tick`(8)+`mode`(1) → 元数据 **162 B→对齐 168 B**（不含 `hot`）；**无 `size_of::<Chunk>()` 断言**；03:899 只断言 `ChunkHot`/`TerrainBase` | **未修**（A2-17，P1） |
| 2 | `GroupAgent` owner | 06:798 已定义；T-05/M-09 已裁 owner=06；02:317 行 69 仍"待主进程裁决"、O-02-06 仍 `[待裁决]`；06:795 仍"交主进程裁决" | **待回写**（A2-15） |
| 3 | `FaithState`/`FaithWorld` | 08:534/541 定义 `Faith`/`FaithState`；21:853 定义 `FaithWorld`；21:796/905 已写"`Faith` 与 `FaithState` 定义在 08 §4.2 / `FaithState.favor/...` 由 08 所有权落 16D"；但 02 行 37 与行 54 对 `FaithState` 双登记（owner 08/21 vs 21）；27:1344 `O-21-03` 仍开；`FaithState.favor` 与 `FaithWorld.favor` 双份同入 16D/哈希（B 组 D-B2） | **需裁决**（A2-15） |
| 4 | `night_sight` 范围 | 20:138 校验 `night_sight 0..=1`；20:338 样例 `night_sight: 1.2`；20:1208 `O-20-09` 仍开（建议 `[0,2]`）；27:1366 仍开；另 20:338 `eye_height: 5.0` 超 20:138 的 `0..=4` | **未修**（A2-15/A2-29） |
| 5 | `DoomOmen` 命名 | 22:403 清单写 `DoomStart/DoomEnd`；21 与 22:399 正文用 `DoomStarted/DoomEnded`；27 T265 记 X-30 待统一；`O-21-13` 开 | **未修**（A2-15） |
| 6 | `EventKind` 词表 | 27:1354 `O-22-06` 开；22:399 追加词表已列；06:874 扩充仍有缺口 | **未修**（A2-15） |
| 7 | `HazardId`/`WeatherId` 宽度 | **02:163 与 21:96 一致**（`HazardId(u32)`、`WeatherId(u16)`）；27:1343 `O-21-02` 仍 `[待确认]` | **可关**（建议 27 关闭） |
| 8 | `OrderKey` 双处 | 02:172 与 12:162 同字段 `{tick: Tick, phase: Phase, priority: u16, id: u64}`；仍两处 `struct OrderKey` 定义（02 称 §3.1 草案，12 为 owner） | **未去重**（A2-15） |
| 9 | `FreqSpec` 缺 `sym/enabled` | 02:256 registry 描述仅 `period/stagger/phase_in_step/budget_key`；R0 v0.3.1 `C-02/FREQ`（R0:317-326）含 `sym`/`enabled`（02 表未同步；vol03:112 的 FreqSpec 草案待核） | **未同步**（A2-15） |
| 10 | `SystemId::Rule` | 27:1338 写"无此号 → `PLANNING`+`SALT_RULE`"；20:456/1145/1204 否定语境；R0 无 `Rule` | **一致（可关）** |

### 2.2 跨册一致性（7 册 vs 章节/R0）

| 册 | 结论 | 问题 |
|---|---|---|
| vol01 | **PARTIAL** | ① vol01:785 用 `L1/L2/L3` 确定性旧名 + "每 50 tick `world_hash`/`StateHash` 一致"；② vol01:166 `〔R0:C-01/…、SAVE-18〕`、167 `〔R0:C-02/…、SAVE-16〕` 错前缀；③ 头部版本仍写 "v0.2"；④ 其余 13 active/74 行/16 B/4096 桶/13+1 crate 一致 |
| vol02 | **PARTIAL** | ① vol02:473 写 `worldgen.ron: lapse_c_per_m = 0.35`（R0 v0.3.1 T-11 已校正为 `climate.ron`）；② vol02:183 用 L1/L2/L3 旧名；③ vol02:599/695 括号内描述性文字；④ 头部 "v0.2" |
| vol03 | **PARTIAL** | ① vol03:199 用 L1 旧名；② vol03:512/919 `GATE-02/13` 误挂 `C-03/` 前缀；③ 头部 "v0.2"；④ 其余 8 阶段+`Publish`、4096 时间轮、预算两列一致 |
| vol04（+appendix） | **PARTIAL** | ① vol04:57 用 L1/L2/L3 旧名；② vol04:137/289/296/323/736/1207/1325/1326/1330 括号内混入描述/裁决号（`F-07`、`F-06`、中文说明）；③ 头部 "v0.2"；④ 与 R0 v0.3.1 数字/段号/`FaithWorld` 一致 |
| vol05 | **GOOD（小项）** | 已按 v0.3.1 对齐（DetL1–3/LOD0–LOD3/768 B/chunk/NET-01/过绘分档）；小项：vol05:463 `HASH-01⑦` 误挂 C-04 前缀 + `SimMode::{Precise, Integrated{last_tick}}` 与 13 的 `Loaded/Settled/Periphery/Background`+`integrated: bool` 写法不一致；vol05:499 `CH-09 §2` 在括号内 |
| vol06 | **PARTIAL（save 表滞后）** | ① vol06:279/281 `SAVE-16`/`SAVE-18` 行仍缺 v0.3.1 的 `16B ecology_state`、`18D resources/gen_meta`；② vol06:270 `SAVE-08` owner 写 `06/16`（R0 已校正 `06/22`）；③ vol06:283 `SAVE-21` 仍只写 `Vec<NarrativeRecord>`（侧车待 R0）；④ vol06:61/82 用 L1/L2/L3 旧名；⑤ 头部 "v0.2" |
| vol07 | **PARTIAL** | ① vol07:301 用 L1 旧名；② 其余 13 active/8 阶段/存档 0–22/预算/DetL 一致 |

---

## §3 接口全名单核对（大表）

> 定义位置：`struct/enum/trait/type` 实际代码块位置；"一致"= 名称/字段/enum 变体/位域/ID/常量与 R0 v0.3.1 及 owner 章逐字一致；"注释"列给出偏差。

| 接口/类型 | R0 行 / owner | 定义处（章:行） | 字段/变体要点（核对结果） | 结论 |
|---|---|---|---|---|
| `TerrainBase` | C-01/H-01…H-12、INV-01；owner 03 | 03:153-169；vol02:83 | 12 字段 `biome(0),resource(1),elev(2..3),water(4),moist(5),temp(6),veg(7),tree(8),flags(9),flow_dir(10),state(11),owner(12..15)`；`size_of==16`、`align==4`、`offset_of(owner)==12` 断言齐；`state` 1:0 火/3:2 冰/7:4 stage；`flags` bit0 FRESH…bit7 SPARE7 | **PASS** |
| `ChunkHot` | C-01/INV-02；owner 03 | 03:875-881；vol02:102 | 12 个 SoA 数组各 1024；16 KiB/块 | **PASS** |
| `Chunk` / `ChunkMeta` | C-01/INV-02/C-03/SAVE-10；owner 03 | 03:882-891 | `{hot, elem: Option<Box<ElemChunk>>, territory: Option<Box<TerritoryChunk>>, revision: u64, dirty: [u64;16], active: bool, last_tick: u64, mode: ChunkMode}`；**`ChunkMeta` 名称全项目未使用**；元数据实际 162→168 B vs 156 B；无 `size_of::<Chunk>` 断言 | **PARTIAL**（A2-17/19） |
| `EcoDynamic` | C-01/W-01；owner 04 | 04:66-81 | `grazed:[u8;4096]`、`recover:[u8;4096]`（2 B/格）；`EcoBlock{core, aux}`（`aux` 默认 None）；`set_grazed/set_recover/try_free`；注：setter 形参 `rev: &mut u32` 与 `Chunk.revision: u64` 不一致（A2-28） | **PASS**（小注） |
| `ElemChunk` | C-01/W-02、INV-07；owner 19 | 19:116-129 | `kind/aux:[u8;1024]`、`temp_cx10:[i16;1024]`；`size_of==4096`、`align==2`；瞬态 `ElemMoved{bits:[u64;16]}` 128 B 不入档/不入哈希 | **PASS** |
| `Wake` | 归属见 A2-12；owner 07 | 07:61（`enum Wake{At(Tick),FreeAt(Location),SupplyAt(Location),Path(Cell),Vessel(VesselId),Worker(PersonId)}`）；09:80-82/836 引用 | 09 不重定义；02 行 63 owner=07；R0:574 仍写 09（A2-12） | **PASS（章）/R0 未改** |
| `PassGrid` / `Reach` | 02 行 51；owner 09 | 09:291 `trait PassGrid`；09:417 `enum Reach{Found,No,Unknown}` | `Unknown≠No`；旧 `Reach::Yes` 仅改名语境 | **PASS** |
| `PathRequest` / `PathQueue` | 02 行 51；owner 09 | 09:728 `struct PathQueue{buckets:[VecDeque<PathReq>;4], in_flight:BTreeMap<PermId,JobSlot>, pending, admit_this_tick, expansions_this_tick, slices_this_tick}`；09:735 `struct PathReq{id,entity,from,to,layer,profile,kind,priority,issued,deadline,retries,allow_extend}` | **名称冲突**：09 定义 `PathReq`，02:299/05:37/07:60/27:316 及 09:25/73 写 `PathRequest`；`PATH_EXPANSIONS_PER_TICK=2048`/`PATH_SLICES_PER_TICK=32` 未入 R0 PATH-01（DIF-17） | **PARTIAL**（A2-18） |
| `Ledger` | C-03/SAVE-16 16B；owner 04/12 | 04:748-762 | **13 列**：`opening, births, released, immigrated, closing`（5 存）＋`harvested, predated, starved, aged, environment, culled, accident, emigrated`（8 流）；`check(sp, live)` 恒等式：`opening+births+released+immigrated == closing+harvested+predated+starved+aged+environment+culled+accident+emigrated` 且 `closing==live`；"11 项"为旧数（04:696/26:502 已记更正） | **PASS**（最终口径=13 列） |
| `HealthState` | 02 行 66；owner 06 | 06:575 | `{parts:[PartHealth;4], conditions, wounds}` | **PASS** |
| `MoodState` | 02 行 65；owner 06 | 06:189 | 情绪/心情；`MOOD` 周期 8 | **PASS** |
| `Persona` / `SkillSet` / `RelGraph` | 02 行 64；owner 06 | 06:175 / 06:186-192 | 稀疏旁表；`RelGraph` 有向边表（`RelKind` 见下） | **PASS** |
| `MemorySlots` | 02 行 65；owner 06 | **06:191 与 06:653 两处** | `{short: SmallVec<Memory,8>, long: SmallVec<Memory,8>}`（两处相同） | **PARTIAL**：同章重复定义（A2-28） |
| `Roster` | 02 行 24；C-03/SAVE-07；owner 06 | 06:43；vol03:310 | 热列 SoA + 冷页 `LifeArchive`；`need:[u16;4]` Q12 | **PASS** |
| `GroupAgent` | 02 行 69（待裁）；T-05 owner=06 | 06:798 | `struct GroupAgent`；计数+质心+组成+成员 ID 可展开；02:317/889 仍待裁 | **PARTIAL**（A2-15） |
| `HistoryEvent` | R0 SAVE-14；owner 22 | 22:68-83 | `{event_id: EventId, tick, kind: EventKind, category: EventCategory, place, parent_event_id, cause_ids, importance, tags, text_key, ...}`；`facts_hash` 入 `world_hash`、`narrative_ref` 不入 | **PASS** |
| `ChronicleEntry` | 08 §9.3 owner；22 引用 | 08:1026；22:380；vol04:970 | 22 要求合入 4 字段 `calendar/faith/deity/era`（B-03，跨组） | **PASS（A 组）**（跨组 B-03） |
| `StoryCard` | 22 owner | 22:724-737 | `{card_id, thread_id, pattern_id, subject, event_ids, text_key, args, text_source: Template|Narrative(NarrativeId), salience_q12, created_tick}`；不入 `world_hash` | **PASS** |
| `StoryThread` | 22 owner | 22:713；vol04:1095 | 线程聚合 | **PASS** |
| `StoryPattern` / `StoryPatternDef` | 22 owner | 22:686 `struct StoryPatternDef`；08:1041 `trait StoryPattern`（08 仅预留接口、注明 22 owner） | **轻微命名分叉**：08 预留 `trait StoryPattern`，22 正式为 `StoryPatternDef`（00:120 写 `StoryPattern`）；建议 08 改引 `StoryPatternDef` 或注明旧名（P2） | **PASS（P2 注）** |
| `NarrativeLog` / `NarrativeRecord` | R0 SAVE-21（records）；owner 24 | 24:199-213 / 24:159 | `NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}` 严格等于 R0；`NarrativeLog{schema_version, records, briefs, meta}` | **PARTIAL**（侧车待 R0，A2-13） |
| `ChronicleBrief` / `NarrativeMeta` | 24 新增；02 行 56 未列 | 24:175 / 24:207 | `ChronicleBrief{...}`；`NarrativeMeta{schema_version, test_mode, effects_enabled, budget, notices}`；均标"侧车，待 R2/R0" | **PARTIAL**（A2-13） |
| `NarrativeCmd` / `NarrativeProposal` / `NarrativeNotice` / `AdjudicationResult` | 24 owner；M-08-4 | 24:287 / 229 / 187 / 245 | `NarrativeCmd` 归 24，主机调用并广播 `NarrativeRecord`；`effects_enabled` 默认 false（M-08-5）；`LlmTaskKind` 24:128、`ReplayPolicy` 24:155 | **PASS** |
| `ExternalInput` | R0 SAVE-22；owner 24 | 24:308 | `{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；双落点/体积口径列 R0-OPEN-10（待裁） | **PASS（口径待裁）** |
| `ModManifest` / `ModEnablePlan` / `ModData` | 23 owner；R0 SAVE-17/20 | 23:478 / 529 / 960 | `ModManifest`/`ModEnablePlan{...}`/`ModData{schema_version, state}`；02 行 57 | **PASS** |
| `PatchOp` / `overlay_ops` / `OverlayOp` | 23 owner（PatchOp）；20 owner（OverlayOp） | 23:588-590（表：Replace/Merge/Append/Prepend/Remove/RemoveList/Relative/When/New 共 8 类）；20:108/115/168/224（`OverlayOp` 六类：ReplaceNum/ReplaceStr/Relative/Proportional/Append/Delete） | 闭集表而非 Rust `enum` 代码块（建议 23 补 `enum PatchOp` 签名）；23:590 措辞"20 章 R2 改名"过时（20 已改）；R0/02 无 `OverlayOp` 行（A2-25） | **PASS（注）** |
| `ArtDef` / `SpeciesArt` | 02 行 59；owner 25/20 | 25:221-232/1025；20:207/264/308/351（`ArtDef(template, palette_series, parts, scale, anims, hit_body)`）；25:161 `SpeciesArt` | 字段与 20/25 一致；**R0 无行号（`TYPE-59` 伪引用）**；样例 `creatures.sample.ron` 仍为旧最小 seed（A2-01/A2-27） | **PARTIAL**（A2-01） |
| `WeatherState` / `WeatherCell` | C-02/SYS-0015；SAVE-16C；owner 21 | 21:158 / 21:191 | `WeatherState` 全局态；`WeatherCell ≤24`；只改 `moist`/`SNOW`；`seed_salt` 取消改 `epoch` | **PASS** |
| `WeatherKind` / `HazardKind` | 21 owner；`wb_core::{weather,hazard}` | 21:87（13 值：Clear…Sandstorm）/ 21:90（14 值：Earthquake…Drought, Blight 预留, Wildfire 仅 Cue） | 与 00:120、26、10/25 13 天气一致；灾害计数文字矛盾（A2-11） | **PASS（计数 prose 见 A2-11）** |
| `Hazard` | C-02/SYS-0016；SAVE-16C；owner 21 | 21:318 | `{id: HazardId, kind: HazardKind, phase: HazardPhase, ...}`；统一稀疏 `Hazards`；`flood_depth` 代 `flags.FLOOD` | **PASS** |
| `PowerOp` / `PowerHandler` / `RefuseReason` | C-03/TYPE-04…07；wb_api | R0:532-535（21 不重定义，引用）；vol01:402/vol05:293 为分册摘录 | `PowerOp{power, center, radius, target, strength, aim, params}`；`Aim::{Point, Drag{to}}`；`PowerHandler::preview/resolve/apply`；`RefuseReason` 封闭枚举 | **PASS** |
| `PowerDef` | 21/20；wb_data | 21:700/706（RON `PowerDef(category, handler, icon, ...)`）；20 引用 | 41 项必装 + E 组 10 项；无 Rust `struct PowerDef`（内容 schema 以 RON 描述——可接受，若要求可编码建议 21 补 Rust 形状） | **PASS（注）** |
| `GodPower` | 非项目类型；WorldBox 术语 | 00:438 作为同义别名；21:727/731、11:1111、27:213 为 WorldBox 引用；27:267 T179 说明 | 项目正式类型是 `PowerOp`/`PowerDef`；`GodPower` 仅在"借鉴 WorldBox/别名"语境；建议 00:438 注明 `GodPower` 为 WorldBox 术语（P2） | **PASS（注）** |
| `Faith` / `FaithState` | 08 owner；R0-DEC-06 | 08:534 / 08:541 | `Faith{id,name,type_,origin,culture,deity,forms,tenets,holy_sites,scope,fervor,founded,parent_faith,center,locked}`；`FaithState{favor: BTreeMap<FaithId,i16>, majority, last_ritual, faiths_alive}` | **PASS（归属重裁见 A2-15）** |
| `FaithWorld` / `Favor` / `Deity` / `DoomRun` | 21 owner | 21:853 `struct FaithWorld`（favor/last_ritual/last_miracle/alive）；21:881 Favor 模型；21:874 `DoomRun` | `Favor` 为 `FaithWorld.favor` 字段（无独立 struct）；`Deity` 为内容表 `deities.ron`（无 Rust struct）；`FaithState` vs `FaithWorld` 双份 favor（D-B2） | **PASS（待裁 A2-15）** |
| `Command` / `CommandKind` / `Issuer` / `CommandBatch` / `BatchHeader` | C-03/TYPE-15/16；owner 12（`CommandKind` 扩展归 12） | 12:254-266；**02:387-390 再写一份**；23:166-171 部分重写 `CommandKind` 加法 | `Command{seq, commit_tick, issuer, kind}`；`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`；`CommandKind::{Pause, Step, Speed, Undo, Load, SwitchWorld, Export, Power(PowerOp), AutoSave, RecordReplay, SetReplayMarker, Player, Mod, Narrative, Net}`；`CommandBatch{head, commit_tick, cmds}`；`BatchHeader{world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash}` | **PASS（02/23 重复草写 → A2-28，B D-B3）** |
| `Intent` / `IntentKind` | C-03/TYPE-14；wb_api | 02:395（引用）；21/05 引用 | 白名单 `Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal` | **PASS** |
| `invalidate` / `epoch` | 12 §5.3；C-03/TYPE-15/16 | 12:281-289（`fn invalidate(reason)` → `self.epoch += 1`）；12:537 `InvalidateReason::Undo` | `epoch` 入 `BatchHeader`、`clock_rng_root` 段 5；旧批次作废 | **PASS** |
| `StateHash` / `PartsHash` / `world_hash` / `HashCadence` | C-03/TYPE-17；SYS-0086；owner 12 | 12:500-505/712；vol05:310 摘录 | `StateHash{tick, world_hash:[u8;32], parts: PartsHash}`；`PartsHash` 10 分部件；**`HashCadence` 无 struct/常量定义，仅内联 `HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}`**；12:617 残留 | **PARTIAL**（A2-04） |
| `Event` / `EventKind` | owner 06 §5.1（00:102） | 06:853 `struct Event`；06:874 `EventKind` 扩充（原枚举保留 + R1 追加） | 22 不重定义；02:287/397 误写 owner 22（A2-07）；27 O-22-06 词汇缺口（A2-15） | **PASS（02 注）** |
| `EventCategory` | 22 owner | 22:120-159（32 类闭合 `u8`，`event_categories.ron` 映射） | 与 00:102/24 对齐 | **PASS** |
| `RelKind` | 06 owner（人级）；05/20 物种级同名（B-05） | 06:231（人级表）；05:309/20:500（物种级 `RelRow{kind: RelKind}`） | 同名异义（B 组 B-05）；A 组确认：06 `RelKind` 与 05/20 不是同一枚举 | **PARTIAL**（跨组 B-05） |
| `DeathCause`（15 变体） | C-15；`wb_core::death`；owner 04 §6.2 + 06 §1.5 | 04:685-695 与 06:143-152 各摘录同一枚举块 | 15 变体 = 生态 7（`Predated{by}`, `Harvested{by}`, `Starved`, `Aged`, `Environment(EnvKind)`, `Culled`, `Accident`）+ 人/文明 8（`Disease`, `Violence{by}`, `Battle(BattleId)`, `Disaster(HazardKind)`, `Drowning`, `Exposure`, `Execution`, `Unknown`）；`EnvKind` 8 值 04:696；`Ledger` 13 列映射 04:698/06:155 一致；06:1247 O-06-14 请 27 台账把"14 变体"勘误为 15（DECISIONS-BASELINE 旧文） | **PASS** |
| `Where` / `Presence` | C-05；owner 06 §1.2 | 06:68 `enum Where{Ground(Cell,Layer), Air{cell,altitude}, Aboard(VesselId), Inside(BuildId)}`；06:74 `enum Presence{Settled, InTransit, Homeless}` | 字段名 `where_`；02:241 一致；00:87 一致 | **PASS** |
| `Location` | C-03/TYPE-23；owner 07 | 07:27（7 变体 `Cell(Cell,Layer) | Person(PersonId) | Site(BuildId) | Vessel(VesselId) | Ground(PileId) | Container(ItemId) | Consumed`）；02:219 一致 | 无 `BuildId::CONSUMED` | **PASS** |
| `Item` / `ItemTrack` / `Transfer` / `Receipt`（07） | TYPE-24/25；owner 07 | 07:37/39/47/55；**02:228-229 旧副本** | 07: `Item{id,kind,track,amount,loc,reserved,quality,durability,max_durability,spoil_at}`；02:228 缺 5 字段（A2-08）；07 `Receipt{op,lot,accepted,blocked,wake}` 与 `wb_api::Receipt` 同名（A2-26） | **PARTIAL**（A2-08/A2-26） |
| `BlueprintDef` / `RecipeDef` / `Stockpile` / `AcceptFilter` / `Job` / `JobStep` / `Reservation` | TYPE-27…31；owner 07 | 07:624 / 690 / 235 / 239 / 296 / 317 / 388 | 单一定义；02 仅登记 | **PASS** |
| `TerritoryField` / `ProminenceCell` / `Price` / `GoodMap` | TYPE-34/35；owner 08 | 08:1067 / 1104 / 272 / 267 | `Price(i64)` Q12 [1, 2^24]；`GoodMap` 16 商品（扩展上限 24）；`ProminenceCell` 稀疏可选（M12+ 旧称，映射待 A2-06） | **PASS** |
| `LayerId` / `RealmMode` / `LayerState` | 11 owner（T-21：留 wb_app/wb_render，不进 wb_api） | 11:361-370 | 12 项：`Biome, Temperature, Moisture, Resource, Realm, Threat, Species`（环境 7）+`Loyalty, War, Trade, Tech, Famine`（文明 5）；`RealmMode::{Control, Admin, Unowned}`；`LayerState::{None, Active{layer, realm_mode}}` | **PASS** |
| `OrderKey` / `Phase` / `FreqSpec` / `Stagger` | C-02/FREQ、C-03/ID-04；owner 12/02 | `OrderKey` 02:172 & 12:162（重复）；`Phase` 12:158；`FreqSpec`/`Stagger` R0:317-327（02:256 registry 缺 `sym`/`enabled`；vol03:112 草案） | `OrderKey{tick, phase, priority:u16, id:u64}`；`Phase` 判别 1..=8；`FreqSpec{sym, sys, variant, period, stagger, phase_in_step, budget_key, enabled}`；`Stagger::{None, IdMod, Hash(u32)}` | **PARTIAL**（A2-15） |

---

## §4 编号族核对

### 4.1 `SystemId`（74 行）

- R0 `C-02/SYS-0001…SYS-8000`：**74 行**（核心 73 + `SYS-8000 MOD(id)`）；`RELATION=0x0092`、`MOOD=0x0093`、`REPRO=0x0094` 在表（R0:265-267）；`BATTLE` 仅别名表（拆 `COMBAT` 0x0052 + `WAR` 0x006B）。
- 全量扫描 28 章 + 7 册：`SYS-XXXX` 出现 **74/74 行全部被引用**，**0 未知编号**；`SystemId::NAME` 未知名仅 3 个且全在历史/否定语境：`SystemId::Fire`（12:143/719 旧名说明）、`SystemId::Rule`（20:456/1145/1204、27:972/1204/1338 "无此号"）、`SystemId::BATTLE`（27:326 术语表非枚举）。
- 章内表 `| NAME | 0x00XX |` 与 R0 名称/数值**逐行比对 0 错配**；02 §5.4 总表、13 `FD-01…FD-73`（73 行、73 唯一 hex、含 `0x008B–0x0094` 全部 10 个新号、0 重号、0 缺号）一致。
- `freq.ron` 草案与 §2.2.2 汇总（R0）未见与 `SYS-*` 表冲突；`C-02/SYNC` 校验规则保留。
- 结论：**PASS**（13 补号已完成，R0-OPEN-09 该项可关）。

### 4.2 存档段（0–22 + 子区）

- 现行唯一口径 0–22 + `SAVE-FOOTER`；子区：`16A 政权 / 16B 聚落经济+ecology_state / 16C 天气灾害+ScheduledOp / 16D 信仰神话 / 16E 可选世界规则`；`18A 热层 / 18B 暖层+Burns / 18C 元素层 / 18D gen_version/gen_t/edit_log/warm_alloc/resources/gen_meta`。
- 全量扫描：`SAVE-23..28` 0 命中；旧"段 23–28 / 段 26"仅见于 12:720、17:596、27:285/586/739/1138/1314、07:106/1065/1076/1134、vol04/vol06 的 deprecated/关闭语境；段 11/14/17/19/20/21/22 引用一致（23:565 段 17、24:673 段 21/22、22:239 段 21/240 段 22、13:413 段 21）。
- **不一致**：A2-02（12/04 未更新 16B/18D 子区）+ A2-22（vol06 save 表滞后 + `SAVE-08` owner `06/16` 应为 `06/22`）。
- `HeatSources` 子区未定（02:267 写 18B/16C，12 未列；归 B 组 B-19/D-B7）；`PendingBridge` 未单列（19 附件 O-19-05/06；建议随 `HeatSources` 同裁）。

### 4.3 里程碑 / 实现轴

| 族 | 唯一 owner/映射 | 现状 |
|---|---|---|
| `V0–V4` | 16（16:58；M-08-1/T-08）；26 只留旧 `V1–V6 → V0–V4` 映射表 | `V0–V4` 唯一；**16 自身仍 5 处引用旧 V5/V6（A2-09）** |
| `M0–M9`（闭环）+ `C1–C6`（内容）+ `A1–A3`（美术） | 16（16:10/71 等）；旧 `M0–M14` 标 deprecated in v0.2-R1，映射在 16 fusion-notes §1 | **旧 `M10–M14` 仍 221 处，其中 13 章仍当现行里程碑使用（A2-06，DIF-04）**；`M12+ 可选`、`M13 压测` 大量残留在 08/13/09/02/11/21/22 |
| `I0–I6`（工程轴） | 16 §1.6（16:75-89，T-24 权威）；与 M/C/A/V 不合并（D-16-08） | 16 §1.6 表在；与 `impl_tasks.csv` 的同步属 E 组；16:892 写"截至 2026-12-17 只完成 I0"与 16:81 的 I1 合并状态略旧（P2，非 A 组） |
| `T0–T9` 测试层 / `DetL1–3` / `LOD0–LOD3` | R0 HASH-01⑥ 规则⑥、14 §1.1 | 已落地多数章；12/02/6 册残留旧名（A2-05） |

### 4.4 测试 ID 族（14 / 26 / 27 登记一致）

- 14 §1.3（14:45-72）为唯一命名空间表：已含 `T-WG/T-ECO/T-HS/T-WX/T-HZ/T-PW/T-MY/T-CV/T-PF/T-PERF/T-REF/T-ELEM/ART-T/LLM-T/CN/FT/DA/AP/PF/MP-T*/MOD-T*/HK-T*/LLM-T01…24/T-MILE-01…08/T-HS-*`，并规定 `M-<NN>-xx` 规范名与别名上限（14:72）；14:47 已明确 `WX-xx`/`SA-xx` 等研究建议号**不是**测试 ID（**DIF-16 的 WX 区分项已修**）。
- 26 章登记：用例族表（26:112-126）以**区间**登记（`T-WG-01…40`、`T-ECO-01…29`、`T-ELEM-01…26`、`T-PERF-01…32`、`T-HS-01…40`（含 `05b/16a–l`）、`T-WX-01…08`、`T-HZ-01…20 + A/D/L/P 子族`、`T-PW-01…14`、`T-MY-01…14`、`T-CV-01…06`、`T-PF-01…08`、`ART-T01…26`、`LLM-T01…24`、`CN-01…14`、`FT-01…16`、`DA-01…20`、`AP`、`PF`、`T-MILE-01…09`、`T-REF-01…12`、`T-18-01…10`、`MP-T*/MOD-T*/HK-T*`、`R-01…R-25`）；21 章 81 条（`WX-xx` 族）逐行登记于 26 FN（26:146）。
- 扫描结果：各章出现的族内 ID 数量均落在 26 登记区间内（如 `T-WG` 35 distinct ⊂ 01…40、`T-ECO` 29 = 01…29、`T-PERF` 30 ⊂ 01…32、`T-HS` 40、`T-ELEM` 26、`T-WX` 8、`T-PW` 14、`T-MY` 14、`T-CV` 6、`T-PF` 8、`ART-T` 27 distinct（含边界用 `ART-T26`）等）；`CN` 14/14、`FT` 17/17 在 26 全找到。
- **不一致（A2-10）**：`M25-*`（25 27 处 + 26 7 处）未回填 `M-25-xx`；`MUST-<NN>-xx` 仍为 00/06/09/15/18 等主编号；`T-MILE-01…08`（14:71）vs `01…09`（16:815/824/871、26:121/227；16 有 `T-MILE-09`）；`EV-DEMO-*` 仅作用例前缀由 26 登记（14×10、16×4、26×33、27×4）一致。

### 4.5 术语 T 编号 & D-xx

- 27 章：`T01–T99`（两位 99 条）+ `T100–T280`（三位 181 条）= **280 条**、无重复；`T01–T158` 存续未重排（T01 时间/帧…），新增 `T159…T280`；00 §7 引用的 45 个唯一 T 号在 27 全部可解析。
- `D-xx-yy`：00–26 共 **341 条**定义，**0 重复**（脚本初报 `D-21-17` 重复为 21:1288 开放问题表引用第三格所致，非定义）；跨章编号错位 0；27 索引 361 行覆盖全部 341 + `D-27-01…08`（27 自身决策）+ `D-20-01…12`（20 以粗体定义）。
- 00 §7 标注"精选 83 条"与 27 的 T 总数（280）关系已注明；§7 表行 112 行（含小标题/分隔行）——"83 条"口径属 D 组术语核对，A 组仅确认引用可解析。

---

## §5 audit 现状（`audit_blueprint.mjs --strict`）

### 5.1 当前结果（2026-12-17T12:28:57Z 运行，`--json` 输出到临时目录，未改仓内文件）

| 指标 | 当前 | 基线（R2 计划 §7，12:13Z） | 门禁 |
|---|---:|---:|---|
| exit code | **0** | 1 | 0 |
| chapters | 28/28（missing 0） | 28/28 | 28/28 |
| words_below_min | 0 | 0 | 0 |
| header_ok / sections_ok | 28/28 / 28/28 | 28/28 / 28/28 | 28/28 |
| **errors** | **0** | **3** | 0 |
| **warnings** | **246** | 246 | ≤246（P0/P1 类清零） |
| `term_review` | 185 | 185 | 逐条确认 |
| `not_found_mention` | 33 | 33 | 消解/登记 |
| `unstamped_numbers` | 28（每章 1 条；无戳总数 7,327 / 3,200 行） | 28（7,332） | 消解/登记 |
| `terms_forbidden` | **0** | 0 | 0 |
| `invalid_anchors` | **0**（anchors_total 1398；checked 414；valid 414） | 2（21:902） | 0 |
| `crossrefs_broken` | **0**（crossrefs_total 24） | 0 | 0 |
| `links_broken` | **0** | 0 | 0 |
| `cgap` | 174/174 | 174/174 | 174/174 |
| `not_found_as_fact` | **0** | 1（18:317） | 0 或豁免 |

**结论：基线 3 个 error 已在 R1 收口后修复，当前 errors=0。** `unauthorized_files` 仍报 2 条（`19-元素与网格物理(CA`、`20-内容数据大全…(数百种生物` 的嵌套路径字符串）——这是工具对嵌套路径的字符串截断提示，不是内容违规；建议 R2.2 主进程改名或给工具加白名单（见 §6）。

### 5.2 原 3 个 error 定位与现状

| 基线 error | 位置 | 原因 | 当前盘上证据 | 状态 |
|---|---|---|---|---|
| `not_found_as_fact` ×1 | 原 `18:317` | 「读完必须能回答」提问句含字面 `【未找到依据】`，被工具当"把未找到依据当事实" | 18:317 已改写为"「查无依据」类戳记与 `[未运行]` 怎么处理？"（18:310-321 复查）；audit `not_found_as_fact=0` | **已修**（owner 18；无需再改） |
| `invalid_anchor` ×2（`file_missing`） | 原 `21:902`：`reports/25-fantasy-map-generator/REPORT.md:216-232`、`reports/01-ashfolk/REPORT.md:301` | 目标报告文件不存在 | 21:902 现为"传播四路径 + 使节/朝圣"正文；21 章只保留有效 `01-ashfolk` 源码锚点（21:144/149/177/370 等）与 `25-fantasy-map-generator` 的文本/专题引用（不再引缺失的 `reports/…/REPORT.md`）；audit `invalid_anchors=0`（anchors_valid 414/414） | **已修**（owner 21；建议复核是否需补回可定位替代锚点） |

> 工具 `meta.blueprint_status` 仍为 `phase2_research_in_progress` / `r1_phase_status: in_progress`（R2.0 不改）；`unauthorized_files` 2 条为嵌套路径字符串提示，待主进程在 `blueprint.json`/文件名统一后消除。

### 5.3 246 warnings 分类统计（自动生成，附注）

| 类别 | 总数 | 逐章分布 |
|---|---:|---|
| `term_review`（禁用/旧词人工复核，规则 13 条） | 185 | 00:18、02:13、03:13、04:15、05:6、06:4、08:5、09:2、10:4、11:1、12:6、13:10、14:4、15:19、16:4、17:9、19:11、20:3、21:3、23:1、26:4、27:28、01:2 |
| `not_found_mention`（`【未找到依据】` 仅在非事实语境提及） | 33 | 15:14、13:6、00:4、26:2、27:2、10:1、14:1、16:1、18:1、25:1 |
| `unstamped_numbers`（含无戳数字的行，各章取首条告警） | 28 | 每章 1 条（00–27） |

**`term_review` 规则分布**：`old-16b-manual` 108、`old-term-behavior-tree` 20、`camera-lod-mention` 15、`9600w` 11、`old-river_flow` 10、`serde-default-migrate` 6、`3d-geometry` 4、`old-MAX_TOWNS` 3、`old-6-texel` 3、`old-abstract-villagers` 2、`old-17b` 1、`old-12ms-flowfield` 1、`biome-23` 1（合计 185）。抽样核对：均为"旧稿写法保留/被否/边界声明"语境，未发现把旧口径当现行的事实陈述（详见 §1.3 逐章 grep 复核）；`old-16b-manual` 集中在 02/03/04/12/19/27 的"历史 16 B 字段清单被否"说明。建议 R2.3 由 27 台账统一登记为"合规留痕"并豁免，而非逐条改文。

**失效锚点/禁用词/跨章引用失效**：当前均 **0**（`invalid_anchors=0`、`terms_forbidden=0`、`crossrefs_broken=0`、`links_broken=0`）；唯一 `unauthorized_files` 2 条为嵌套路径字符串（见上）。

---

## §6 需主进程裁决项

| # | 事项 | 选项/建议 | 关联问题 |
|---|---|---|---|
| **D-A1** | **`ArtDef` 的 R0 登记**：`〔R0:C-03/TYPE-59〕` 无此表行 | A. R0 v0.4 新增 `C-03/TYPE-36`（`ArtDef` / `SpeciesArt`，owner 25/20）并让 20/22/25 改引新号；**B. 不加行，改为引用 02 附录类型登记簿行 59 + 25 §2.3（把 9 处 TYPE-59 改为 `〔02 行 59〕`/纯文本）**。建议 **A**（R0 是唯一权威且需机器可解析；与 DIF-09 的 `OverlayOp` 一并补登记） | A2-01 |
| **D-A2** | **DIF-12/T-03/T-12 子区落地**：`Ledger` 等 → 16B `ecology_state`、18D `resources`/`gen_meta`；`HeatSources` 归 18C（B 组 D-B7）还是 16C；`PendingBridge` 归属 | 建议：**按 R0 v0.3.1 原样**（16B/18D），12/04 就地改；`HeatSources` 采 B 组 D-B7 建议 A（18C）；`PendingBridge` 随 19 的 `ElemOp` 队列归 18C/瞬态（不入档）或 16C 子区——请主进程一次裁清 | A2-02（B-01/B-19） |
| **D-A3** | **`BlockPresence` 768 B/chunk 回改范围**：13:89/473 仍 96 B；PB §3.1/13 §PB-06d 同步 | 建议：13 按 R0 `C-04/MEM-05` 改 768 B/chunk（1024² 768 KiB、2048² 3 MiB）；PB/13 同表（C 组负责 PB 侧核验） | A2-03 |
| **D-A4** | **DIF-08 保管 `Receipt` 同名**：保留 `Receipt`（文档强制限定"07 保管回执"）vs 改名 `CustodyReceipt` | 建议 **B：07 改名 `CustodyReceipt`**（一次性消歧，需同步 07 全章/02 行 62/27 T214/12 引用动画；R0 不涉）；若选 A，则 02 登记簿与 27 已注明可接受 | A2-26 |
| **D-A5** | **DIF-11 / `NarrativeLog` 侧车**：`ChronicleBrief[]`/`NarrativeMeta` 是否写入 R0 `SAVE-21`；预算/通知是否随档 | 建议采 B 组 **D-B5 选项 A**：R0 v0.4 在 `SAVE-21` 注"records + 侧车（`briefs`/`meta`），不进 `world_hash`、进 `file_hash`"；24/12/26 同步 | A2-13（D-B5） |
| **D-A6** | **DIF-17 预算残留 4 组**：O-13-13（2b 64k vs 4.96 ms）、O-13-14/O-09-07（A* 512–768、`PATH_EXPANSIONS_PER_TICK` 取 2048 入 `PATH-01`）、O-20-04（规则 0.35–0.7 设计估算 vs STG-4U）、O-26-08（未登记原型 EV-P36+ 编号授权） | 建议：**先按 R0 现行行号执行**；`PATH_EXPANSIONS_PER_TICK` 采 B 组 D-B6 选项 A（2048，记 O-09-07 待 M13 复核并补入 `C-04/PATH-01`）；`EV-P36+` 授权给未登记原型（mini-sim/save-bench/ai-bench/economy-bench/worldgen-bench/artqa/path-bench/weather-elem 等按 `evidence-ledger` 顺序分配），登记前不得引用为阈值；O-20-04 保持 `[设计估算]`、不改 13 数字 | A2-14（D-B6） |
| **D-A7** | **DIF-18 子项并入 R0 v0.4**：① `GroupAgent` owner=06 回写 02/06（T-05 已裁，可主进程直接确认）；② `FaithState`（08）vs `FaithWorld`（21）favor 权威（B 组 D-B2 建议 A：`FaithWorld` 唯一权威、`FaithState.favor` 投影不入哈希，R0-DEC-06 补一句）；③ `OrderKey` 去重（保留 12 §4 / `wb_core` 定义，02:172 改引用）；④ `FreqSpec` `sym`/`enabled` 同步到 02:256；⑤ `HazardId(u32)`/`WeatherId(u16)` 确认并关闭 27 `O-21-02`（02:163 与 21:96 已一致）；⑥ `night_sight` 范围 `[0,2]` 与 20 样例/校验器同步（`eye_height` 0..=4 同步）；⑦ `DoomOmen/DoomAverted` vs `DoomStarted/DoomEnded` 命名统一（22:403 与 21/22 正文）；⑧ `EventKind` story-visible 词表（06/08/22）；⑨ `Chunk` 156 B → 168 B 或压紧到 156 B + 加 `size_of::<Chunk>()` 断言；⑩ R0 编辑项（R0:574、R0:617、R0:747、§3.2.1 标题 TYPE-23…TYPE-35） | 建议打包进 **R0 v0.4**（新增 `TYPE-36 ArtDef`、`TYPE-37 OverlayOp`/`PatchOp` 登记行、`SAVE-21` 侧车注、`PATH-01` 补 `PATH_EXPANSIONS_PER_TICK`、`GATE-03`/`SYS-0086` 措辞）；`GroupAgent`/`HazardId`/`layer` 等纯章内项直接关项 | A2-12/13/14/15/17/19/24/25/29 |
| **D-A8** | **`lapse_c_per_m` 所在配置文件**：R0 v0.3.1 T-11 已写 `climate.ron`，但 03/04/27/vol02 共 5 处仍写 `worldgen.ron` | 建议：**以 R0 为准统一为 `climate.ron`**，03/04/27/vol02 改字；若主进程认为物理气候参数仍在 `worldgen.ron`，则反向走 R0 v0.4 勘误——**不要两处并存** | A2-21 |
| **D-A9** | **旧里程碑 `M10–M14` 的映射口径与工作量**：221 处；16 fusion-notes §1 有映射表但未进正文；`M12+ 可选`、`M13 压测` 是高频操作引用 | 建议：16 正文补"旧 M→新 M/C/A/V"速查表（供 grep 替换），各章按表改写；**工作量估计：08/13/09/02/11/21/22 约 1 轮批量改写（各 0.3–0.5 轮）**，其他章只改注明 | A2-06 |
| **D-A10** | **嵌套路径文件名**（`19-…(CA/气压/热/化学).md`、`20-…(数百种生物/几万条规则).md`） | 建议：**改为全角 `／` 或 `-`**（如 `19-元素与网格物理(CA、气压、热、化学).md`），同步 `blueprint.json`、26/27/00 引用与 audit 工具；或留给 audit 工具加 `resolve()` 支持（§1.1 已说明）。改名会让旧引用失效，**须主进程统一做并更新引用** | audit `unauthorized_files` 2 条 |
| **D-A11** | **`stream_ctr` 是否纳入 R0 随机契约** | 12:134-136 定义 `stream_ctr(seed, sys, entity, tick, salt, ctr: u16)`（循环下标纯函数派生、不入档）；R0 C-02/HASH-01 仅 `derive_seed/stream`。建议：R0 v0.4 注明"`ctr` 为调用内循环下标，等价于 `salt ^ (ctr<<48)`，不入档"或由 12 改名为本地 helper 并回引 `stream` | A2-24 |
| **D-A12** | **`Chunk.owner` 写法统一**：00/03/08/11 用 `Chunk.owner` 指热层 `owner` 列；R0 `C-01/H-12` 是 `TerrainBase.owner`，`Chunk` 结构无 `owner` 字段 | 建议：全项目统一写"热层 `owner`（`TerrainBase` 偏移 12–15，`C-01/H-12`）"或"`Chunk.hot.owner`"；00:116 接口表必须改（避免实现者给 `Chunk` 加字段） | A2-17 |

> 与 B 组重叠的 D-B1…D-B8 不重复列；A 组建议 D-A2 对应 D-B7、D-A5 对应 D-B5、D-A6 对应 D-B6、D-A7② 对应 D-B2、D-A1 为 A 组新增。`EV-P36+` 授权（D-A6）为 A 组与 C 组交叉项。

---

## §7 建议 R2 修订分派（owner × 问题）

| owner 章 | 问题 | 具体修法（最小改动） | 量 |
|---|---|---|---:|
| **R0 owner** | A2-12（DIF-01）、A2-13（DIF-11）、A2-04（DIF-05 字面）、A2-15（D-xx 子项）、A2-30（编辑项） | v0.4：① 574 行 Wake→07；② 617 行 SAVE-21 注侧车（20/21/24 会签）；③ 253/747 行 `world_hash`/`StateHash` 措辞；④ 新增 `C-03/TYPE-36 ArtDef`、`TYPE-37`/登记 `PatchOp`+`OverlayOp`；⑤ 补 `PATH-01` 的 `PATH_EXPANSIONS_PER_TICK`（2048 或裁值）；⑥ `C-04/MEM-05` 156→168 或注明裁剪；⑦ §3.2.1 标题 TYPE-23…35；⑧ `HASH-01` 注 `stream_ctr` | 0.5 轮 |
| **12 确定性存档与重放**（owner 最重） | **A2-02（主）**、A2-04、A2-05、A2-15、A2-24、A2-28（OrderKey） | ① §6 表：16B 补 `ecology_state`（Ledger/corpses/meals/detritus_pool，稀疏入哈希）、18D 补 `resources`/`gen_meta`；12:348/492/720 改 16B/18D，删"待 v0.3"；② 12:617 改"每 50 tick 比 `StateHash`；`world_hash` 仅 400 tick/命令驱动"；③ §8 落 `HashCadence` struct/config 与测试 ID（关 O-26-03）；④ §1.1 全章 `L1/L2/L3`→`DetL1–3`、12:191 `L0–L3`→`LOD0–LOD3`；⑤ OrderKey 去重（只留 12 §4，02 引用）；⑥ `stream_ctr` 按 D-A11 落定；⑦ 12:5/9/46 标题同步 | 1 轮 |
| **13 性能工程与基准** | **A2-03（主）**、A2-05（LOD 命名检查）、A2-06（M13） | ① 13:89、13:473 96 B→768 B/chunk（1024² 768 KiB）；同步 §PB-06d 表；② 13:244/310 `SimMode` 保留四档并注明 `integrated` 字段（与 03/12 对齐）；③ M13→新里程碑（如 V3/M7，按 16 映射）；④ FD-70…73 与新号无需改 | 0.3 轮 |
| **04 气候与生态** | A2-02（DIF-12 次）、A2-21（`worldgen.ron`）、A2-28（`rev u32`） | ① 04:1317、1341 改 16B `ecology_state`/18B `Burns`，关闭开放问题 9（标"已闭合·R0 v0.3.1 T-03"）；② 04:148/164 `worldgen.ron`→`climate.ron`；③ 04:76 `rev: &mut u32`→`&mut u64`（与 `Chunk.revision` 一致） | 0.25 轮 |
| **02 技术栈与架构** | A2-07（DIF-06）、A2-08（DIF-07）、A2-15（GroupAgent/FreqSpec/Event）、A2-28（重复草写）、A2-25（OverlayOp 行） | ① 02:287/397 改 06（Event/EventKind）+ 22（HistoryEvent/EventCategory）；② 02:228 删除旧 `Item` 副本或改"字段见 07 §1.1"；③ 行 69 owner=06、关 O-02-06；行 8 `FreqSpec` 补 `sym`/`enabled`；行 54 `FaithState` 改"见 08"/随 D-B2；补 `OverlayOp` 登记行；④ 02:387-390 改为引用 12/R0（不复制 struct） | 0.4 轮 |
| **03 世界生成与地形** | A2-17（Chunk 156 B/Chunk.owner）、A2-19（ChunkMode/SimMode）、A2-21（`worldgen.ron`） | ① 03:882-891 补 `size_of::<Chunk>()`/元数据断言；与 R0 对齐 156 B（改字段/裁注释）或 R0 改 168 B；② `ChunkMode`→`SimMode`（或反向统一，仅保留 03/13 之一为定义、另一处引用 `〔R0:C-03/SAVE-10〕`）；③ 03:605/615 `climate.ron`；④ `Chunk.owner`→`TerrainBase.owner` 或 `hot.owner` | 0.3 轮 |
| **09 寻路与空间索引** | A2-18（PathReq/PathRequest）、A2-14（PATH 参数注）、A2-06（M10） | ① 09:728/735 `PathReq` 改名 `PathRequest`（或反之，与 02/05/27 统一）；② 09:1176/O-09-07 措辞澄清 `PATH_EXPANSIONS_PER_TICK=2048`（扩展/tick）与 R0 `FLOW_NODES_PER_TICK=4096`（流场节点/tick）非同一量，待 R0 登记；③ 09:327/440/450 M10→新号 | 0.25 轮 |
| **10 渲染与像素美术** | **A2-16（主）** | 全章 25 行 `CONTRACTS-R0 C-04/RENDER-05` 等改 `〔R0:C-04/RENDER-05〕` 括号语法（25 处逐一转换；引用 ID 全部有效）；顺带 `LOD` 措辞检查 | 0.15 轮 |
| **16 里程碑路线图** | A2-09（DIF-15）、A2-06（映射表） | ① 16:268/360/421/508/529 改新 V 号或注「旧 V5（→V2）」；② 正文补"旧 M0–M14→新 M/C/A/V"速查表（引 fusion-notes §1）供各章替换 | 0.25 轮 |
| **20 内容数据大全** | **A2-01（主）**、A2-15（night_sight）、A2-27（样例 art）、A2-29（eye_height） | ① 6 处 `〔R0:C-03/TYPE-59〕` + 20:1109 明文按 D-A1 裁决改引（新 TYPE 行或 02 行 59）；② 20:138/1208 与 20:338 统一 `night_sight ∈ [0,2]`、`eye_height 0..=4`（样例 5.0→≤4）；③ `creatures.sample.ron` 的 `art` 若仍是旧最小 seed，更新或明确"仅 seed 非 Schema" | 0.3 轮 |
| **25 美术素材规格** | A2-01（次）、A2-10（M25-*） | ① 25:232/1025 `TYPE-59` 改引（D-A1）；② 25 §13 `M25-*`（27 处）回填 `M-25-xx`（或 14 授权保留别名并登记 26）；③ `M25-*` 在 26:117/236/258 同步 | 0.25 轮 |
| **21 天气灾害与神话神力** | A2-11（DIF-13）、A2-15（DoomOmen/EventKind） | 统一灾害计数口径一句（"14 判别值 = 12 可生成 + 1 预留 + 1 仅 Cue；9 个 FSM 算法族"）；21:5/1189/1192/1253 改口；21:1249? 不改；Doom 命名随 22 | 0.2 轮 |
| **22 宏观历史与涌现叙事** | A2-01（次：22:1322 明文）、A2-15（Doom 命名）、A2-29? | 22:1322 改引；22:403 `DoomStart/End` 统一 `DoomStarted/DoomEnded`；关 O-21-13/O-22-06 所需表 | 0.15 轮 |
| **06 人类个体与家庭** | A2-15（GroupAgent）、A2-28（MemorySlots 双写） | 06:795 直接标 owner=06（T-05）；06:653 删除第二个 `MemorySlots` 定义改引用 06:191；MUST-06 编号按 14 §1.3 决议 | 0.15 轮 |
| **00 总纲要** | A2-20（`C-02/SAVE-04`）、A2-17（`Chunk.owner`）、A2-28（`Command` 重复? 00 无） | 00:112 改 `C-03/SAVE-04`；00:116 `Chunk.owner`→热层 `owner`；00:120 `StoryPattern`→`StoryPatternDef`/`GodPower` 注 | 0.1 轮 |
| **14 测试与验证策略** | A2-10（T-MILE）、A2-04（14:404） | 14:71 `T-MILE-01…08`→`01…09`；14:404 D11 改"每 50 tick `StateHash` 一致"；14 §1.3 对 `MUST-<NN>` 主编号章给统一回填规则 | 0.1 轮 |
| **23 多人联机与 Mod** | A2-25（PatchOp 注）、A2-28（CommandKind 半重写） | 23:590 注改"20 已改名 `overlay_ops`（`OverlayOp`），`mod_ops` 未采用"；23:166-171 改引用 12 §5.3 不重写 `CommandKind`（保留新增负载类） | 0.1 轮 |
| **26 Demo 与逻辑验证用例集** | A2-10（M25-*、T-MILE 09）、A2-04（26:467） | ① 26:117/236/258 `M25-*`→`M-25-xx`；② 26:467 `M-25/26-05` 改"周期 `StateHash` 每 50 tick + `world_hash` 每 400 tick"与 26:383 一致；③ 26:123 灾害计数口径随 21 | 0.15 轮 |
| **27 术语表与决策记录索引** | A2-11（灾害计数）、A2-15（O-20-09/O-21-02/O-21-03/O-21-13/O-22-06）、A2-21（T259 `worldgen.ron`）、A2-15（O-06-14） | ① 27:1178/1205 灾害计数改口；② T259 `climate.ron`；③ 已一致项关闭 `O-21-02`；④ 同步 D-A7 裁决结果到台账；⑤ `O-06-14` 的 DECISIONS-BASELINE 14 变体勘误由主进程/27 记 | 0.2 轮 |
| **卷册（vol01/02/03/04/05/06/07）** | A2-23（错前缀/描述性引用）、A2-22（save 表滞后/旧名/版本）、A2-05（L1 旧名）、A2-21（vol02） | ① vol01:166/167、vol03:512/919、vol05:463 改前缀；② vol06:279/281/270/283 同步 R0 v0.3.1（16B/18D/SAVE-08 owner 06/22/SAVE-21 侧车注）；③ vol01:785、vol02:183、vol03:199、vol04:57、vol06:61/82、vol07:301 `L1/L2/L3`→`DetL1–3`（或注旧称）；④ vol02:473 `worldgen.ron`→`climate.ron`；⑤ 各册头部版本 `v0.2`→`v0.3.1`（对齐 vol05）；⑥ vol04 括号内描述移出 | 0.5 轮 |

### 7.1 DIF 关闭矩阵（给 R2 协调汇总）

| DIF | 状态 | 关闭条件 |
|---|---|---|
| 01 | 部分 | R0 v0.4:574 改 07 |
| 02 | 未关 | 12 + 02 + 6 册 `DetL1–3`/`LOD0–3` 替换（A2-05） |
| 03 | 基本已关 | 12:191、02:381 两处改 `LOD` |
| 04 | 未关 | 16 出映射 + 13 章批量改写（A2-06） |
| 05 | 部分 | 12:617/14:404/26:467 + 12 `HashCadence` + R0:253/747（A2-04） |
| 06 | 部分 | 02:287/397 改 06/22 |
| 07 | 未关 | 02:228 删/改引用 |
| 08 | 待裁 | 主进程裁 D-A4 |
| 09 | 主体已关 | 23:590 措辞 + R0/02 补 `PatchOp`/`OverlayOp` 行 |
| 10 | 字段已关 | 改引 `TYPE-59`（D-A1）；sample 同步 |
| 11 | 待裁 | R0 v0.4 SAVE-21 侧车（D-A5） |
| 12 | 未关 | 12/04 改 16B `ecology_state`（A2-02） |
| 13 | 未关 | 21/16/27 计数口径统一（A2-11） |
| 14 | **已关** | O-22-02 已关闭 |
| 15 | 未关 | 16:268/360/421/508/529（A2-09） |
| 16 | 未关 | `M25-*`/`MUST-*` 回填 + `T-MILE` 09（A2-10） |
| 17 | 待裁 | D-A6 / R0 v0.4 |
| 18 | 部分 | D-A7 打包（6 项）+ D-A1/A2 |

---

## §8 局限与未覆盖（A 组）

- 只读审校；未改任何章节/分册/契约。`audit_blueprint.mjs --strict --json` 输出写到临时目录（`E:/新worldbox项目调查/_tmp_r2a/audit.json`），未覆盖仓内 `synthesis/qa/blueprint-audit-r2.{md,json}`（该文件仍是 11:26Z 旧快照，56E/214W），建议 R2.0 协调子进程用最新结果刷新。
- "29 章"任务口径 vs 盘上 28 章（00–27）：本报告按 28 章执行。
- `〔R0:…〕` 解析脚本对"范围/连写/中文描述"采用宽松启发式（约 110 个占位/98 个节级引用）；真实错引清单已逐条人工复核。
- 卷册视为"二线引用面"：列出的 7 处错前缀、6 册旧命名、vol06 save 表滞后为显性项；未逐行核对卷册所有数字与 28 章的完全一致（按 R2 计划属各组分册核对）。
- 与 B/C/D/E 组重叠项（B-01/B-03/B-05/B-06/B-10/B-14/B-19、D-B2/B5/B6/B7）只做引用，不重复计数。
- `audit` 的 185 条 `term_review` 仅做规则分布统计与抽样（~25 条）复核；逐条语境确认仍按 R2 计划由 R2.3 协调子进程登记豁免。

---

## §9 修复清单（fix-r2-a，2026-12-18；条目 ID → 状态 / 改动摘要 / 文件:行）

> 口径：按 `CONTRACTS-R0.md` v0.3.1（+ 已应用的 v0.3.2 errata）为权威；仅精确字符串替换，未重写整章。R0 本体（`CONTRACTS-R0.md`）由 `apply-master-rulings-r2` 并行维护，本组未改 R0 行。行号为 2026-12-18 21:5x 盘上近似行号。状态：FIXED / CLOSED（经 R0 v0.3.2 或其他组已修）/ PARTIAL / DEFERRED（需主进程或 R0 v0.4 裁决）。

### 9.1 P0（3/3 修复）

| ID | 状态 | 改动摘要 | 文件:行 |
|---|---|---|---|
| A2-01 | **FIXED** | 20/22/25 共 9 处 `〔R0:C-03/TYPE-59〕` / 明文 `TYPE-59` 不存在（R0 TYPE 止于 35）→ 改引 `〔02 类型登记簿行 59；25 §2.3〕`；R0 v0.4 是否新增 `C-03/TYPE-36 ArtDef` 见 D-A1（未改 R0） | 20:100,133,207,356,1109,1185（重命名后 `20-内容数据大全-生物图鉴与交互规则.md`）; 22:1322; 25:232,1025 |
| A2-02 | **FIXED** | 12 §6 段表 16B 补 `ecology_state`（`Ledger`/`corpses`/`meals`/`detritus_pool`，稀疏、入 `world_hash`）、18B 补 `Burns`、18D 补 `resources`/`gen_meta`；12 owner 登记段与哈希覆盖表、开放问题 2 同步；04 M-04-28 与开放问题 9 关闭；03 §6/开放问题 Q-03-16/17 同步（R0 v0.3.1 T-03/T-12） | 12:338,340,348,492,737; 04:1317,1341; 03:896,1239-1240 |
| A2-03 | **FIXED** | `BlockPresence` 6 层×1024 bit 96 B/chunk → **768 B/chunk**（1024² 768 KiB、2048² 3 MiB；R0 v0.3.1 T-02）；§6.1 同处同步 | 13:89,488（原报告 13:473 行号已随他人编辑移位） |

### 9.2 P1（19 条：FIXED 14 / PARTIAL 2 / CLOSED 1 / DEFERRED 2）

| ID | 状态 | 改动摘要 | 文件:行 |
|---|---|---|---|
| A2-04 | **FIXED** | 12 net-loopback 每 50 tick 比 `StateHash`（非 `world_hash`）；§8 新增 `HashCadence` 结构/常量（`STATE_HASH_PERIOD=50`、`HASH_CADENCE_DEFAULT=Every(400)`、禁 `Every(50)`）与 §13.2 `hash_cadence_config_valid`；14:404 明示 `StateHash`；26:467 改「`StateHash` 每 50 tick + `world_hash` 每 400 tick」；O-26-03 关闭（26/27） | 12:503-505,617-618,727; 14:404; 26:467,512; 27:1434 |
| A2-05 | **FIXED** | 12 全章确定性分级 `L1/L2/L3` → `DetL1/DetL2/DetL3`（保留「旧称」注）；12:191 模拟 LOD `L0–L3` → `LOD0–LOD3`；02 §5.1/380/694/697/819 同步；vol06:61、vol02:877 同步（其余卷册已由他人改 `DetL1`） | 12:5,9,46,50-52,57,191,582,659,697,714,756,769; 02:380,403-409,694,697,819; vol06:61; vol02:877 |
| A2-06 | **PARTIAL** | 16 §0 增「旧 `M10–M14` 速查表」（M10→M9+C3+C5；M11→M5+M6+C2；M12→M6+M8/C4；M13→M1+M7+V3+C1/C2；M14→A1–A3+V4）；221 处逐章回填按 D-A9 交各章 owner 后续批量改写（报告明确工作量大） | 16:10-20 |
| A2-07 | **FIXED** | 02 登记簿行 39 与 §4.6 事件条：`Event`/`EventKind` owner → 06 §5.1；`HistoryEvent`/`EventCategory` → 22 | 02:287,397 |
| A2-08 | **FIXED** | 02:228 旧 `Item{id,kind,amount,loc,reserved}` 副本删除，改为引用 07 §1.1 全字段（`TYPE-24`） | 02:228 |
| A2-09 | **FIXED** | 16 五处旧 V5/V6 → 「旧 V5（→V2）」「旧 V3/V5 子集 → 现 V3/V2」「旧 V6（→V4）」（26 §1.3 映射） | 16:268,360,421,508,529 |
| A2-10 | **FIXED** | 25 `M25-*` → `M-25-*`（26 处）；26 5 处同步；00/06/09/13/15/16/18/20 `MUST-<NN>-xx` → `M-<NN>-xx`（118 处，无冲突）；14:71 `T-MILE-01…08`→`01…09`；14:74/25:927/26:121,426/27:358,514,958,1570 同步 | 14:71,74; 25 全文; 26:117,121,238,260,426; 00/06/09/13/15/16/18/20 MUST 行; 27:358,514,958,1570 |
| A2-11 | **FIXED** | 统一口径为「`HazardKind` 14 判别值 = 可生成 12 类 + `Blight` 预留 + `Wildfire` 仅 Cue；10 个 FSM 步进分支」（报告建议"9 个 FSM 算法族"，按 21 §3.1 `*_step` 分支实为 10，取 10 并注明） | 21:5,1199,1202,1263; 16:43,65,425,434,439,588,593; 27:1223; 26:123; 00:277,295 |
| A2-12 | **CLOSED** | R0 v0.3.2 已改 `Wake` owner=**07**（09 只约定 `Wake::Path` 触发）；07/09/02 章内早已一致，无需改章 | R0:575,847,901; 07:61; 02:311 |
| A2-13 | **DEFERRED** | `NarrativeLog` 侧车（`briefs`/`meta`）写入 R0 `SAVE-21` 需 R0 v0.4（D-A5/D-B5）；24 章已自标"待 R2/R0"，未擅改契约 | 24:496,665,952; R0:617 |
| A2-14 | **DEFERRED** | 预算残留 4 组（O-13-13/14、O-09-07、O-20-04、O-26-08）待 R0 v0.4 / 主进程裁（D-A6）；已澄清 09 D-09-14：`PATH_EXPANSIONS_PER_TICK=2048` 扩展/tick ≠ `FLOW_NODES_PER_TICK=4096` 流场节点/tick | 09:1176; 13:161,939-940; 20:1034,1203; 26:513; 00:653 |
| A2-15 | **PARTIAL** | 已修：GroupAgent owner=06（02:317、06:795、O-02-06 关闭）；OrderKey 去重（02:172 → 引 12 §4）；FreqSpec 补 `sym/sys/variant/enabled`（02:256）；`night_sight∈[0,2]` + `eye_height` 4.0 + O-20-09 关闭；Doom 命名已一致（22:401/403）；O-21-02 关闭；O-21-13 对齐、O-22-06 部分（`EventKind` 词表归 06 owner 回填）。**待裁**：`FaithState` vs `FaithWorld` favor 权威（D-B2）未改 | 02:172,256,317; 06:653,795; 20:138,338,1208; 21:1296; 22:401-403; 27:1397,1400,1405,1411 |
| A2-16 | **FIXED** | 10 章 20 处已转 `〔R0:…〕` 括号语法（含他人并行改动）；剩余 10:19 的 `TYPE-01/02/03` 并入括号；节级 `§3.1/§3.2/§4.4` 保留 | 10:19 及全章 |
| A2-17 | **FIXED（R0 部分待 v0.4）** | 03:271 注 156 B 为 R0 名义口径、实际结构 162→168 B；03:899 增 `size_of::<Chunk>()`/`offset_of!` 断言；00/08/11/16/22 `Chunk.owner` → `Chunk.hot.owner`（11:353 偏移 8–11 → 12–15）；02:209/260 名义 156 B 保留待 R0 v0.4 对齐（D-A7⑨） | 03:271,899; 00:118; 08 全章; 11:289,353; 16:255; 22:1283; 02:209,260 |
| A2-18 | **FIXED** | 09 `PathReq` → `PathRequest`（与 02/05/07/27 统一） | 09:729,736,742 |
| A2-19 | **FIXED** | 03 `ChunkMode` → `SimMode`（与 02/12/13 统一；旧名注） | 03:108,889 |
| A2-20 | **FIXED** | 00:114 已为 `〔R0:C-03/SAVE-04〕`（他人/0026 已修）；01:139、15:43 `C-02/TIME-01` → `C-04/TIME-01` | 00:114; 01:139; 15:43 |
| A2-21 | **FIXED** | `lapse_c_per_m` 单源 `worldgen.ron` → `climate.ron`（R0 v0.3.1 T-11）；27 T259 已一致 | 03:605,615; 04:148,164; vol02:461,473 |
| A2-22 | **FIXED** | vol06 save 表同步 v0.3.1/v0.3.2：SAVE-10 增 `elem_backlog_cursor`/`coarse_backlog`；SAVE-16 补 16B `ecology_state`；SAVE-18 补 18B `Burns`/18C 三子块+`HeatSources`/18D `resources`+`gen_meta`；SAVE-21 注侧车；SAVE-08 owner 已 06/22 | vol06:274,280,282,285 |

### 9.3 P2（8 条：FIXED 6 / DEFERRED 2）

| ID | 状态 | 改动摘要 | 文件:行 |
|---|---|---|---|
| A2-23 | **FIXED** | 卷册错前缀修正：vol01 `SAVE-18`/`SAVE-16` 补 `C-03/`；vol03 `GATE-02/13` 补 `C-04/`（2 处）；vol05 `HASH-01⑦` 补 `C-02/`；另 vol05:463 `SimMode` 写法对齐 13（四档 + `integrated`/`last_tick`） | vol01:166,167; vol03:512,919; vol05:463 |
| A2-24 | **FIXED（R0 注待 v0.4）** | 12:134 已标 `stream_ctr` 为局部循环下标 helper（`ctr` 纯函数派生、不入档、等价 `salt ^ (ctr<<48)`、R0 v0.4 候选）；27:834 同义 | 12:134-136,703,720; 27:834 |
| A2-25 | **FIXED（R0 行待 v0.4）** | 23:599 过时措辞改「20 已定名 `overlay_ops`（`OverlayOp`，6 类）；`mod_ops` 未采用；R0 `C-03/TYPE-*` 待 v0.4 补登记」；02 登记簿行 57 补 `OverlayOp`（20） | 23:599; 02:305 |
| A2-26 | **DEFERRED** | 同名 `Receipt`（07 保管回执 vs `wb_api::Receipt`）待主进程裁（D-A4）；未改名 | 07:55; 02:233; 27:314 |
| A2-27 | **FIXED（已注明）** | 20:356/25:232 已注明 `creatures.sample.ron` 的 `art` 为旧最小 seed；未改样例文件 | 20:356; 25:232 |
| A2-28 | **FIXED** | 06:653 重复 `MemorySlots` 删除→引用 §3.6；04:77-78 `rev: &mut u32`→`&mut u64`；02:393-400 `Command/CommandBatch/BatchHeader` 副本改注释引用 12 §5.3；23:166-171 `CommandKind` 注明权威在 12 §5.3、只追加负载类 | 06:653; 04:77-78; 02:172,393-400; 23:166-171 |
| A2-29 | **FIXED** | 20:138 校验 `night_sight` 0..=2；20:338 红龙 `eye_height` 5.0→4.0（`0..=4`）；O-20-09 关闭（20/27） | 20:138,338,1208; 27:1397 |
| A2-30 | **DEFERRED** | R0 编辑项（TYPE-36/37、SAVE-21 侧车、PATH-01 补 `PATH_EXPANSIONS_PER_TICK`、MEM-05 156→168、§3.2.1 标题、HASH-01 注 `stream_ctr`）属 R0 owner / v0.4；v0.3.2 已由 `apply-master-rulings-r2` 应用部分（Wake owner=07、SAVE-18C 三子块+`HeatSources`、`StageSeeds[16]=GEN_HISTORY`、`FD-01…73`、`elem_backlog_cursor`） | R0:575,847,901 |

### 9.4 校验与备注

- `node workspace/scripts/audit_blueprint.mjs --strict --json`（2026-12-18 21:51Z）：**exit=0；errors=0；warnings=255**（`term_review` 194、`not_found_mention` 33、`unstamped_numbers` 28；较基线 246 多出的 9 条为本次新增「旧称 L1/L2/L3」「16B ecology_state」等留痕触发的 term_review 复核提示，非错误）；`invalid_anchors=0`（checked 457/457）、`terms_forbidden=0`、`crossrefs_broken=0`、`links_broken=0`、`not_found_as_fact=0`、`cgap=174/174`。
- 受影响章节均在 header「最近修订」行追加「2026-12-18 R2 A 组修复（fix-r2-a：契约/接口一致性）」。
- 19/20 章已由 `apply-master-rulings-r2` 重命名为 `19-元素与网格物理.md` / `20-内容数据大全-生物图鉴与交互规则.md`；本组对 20 的编辑已随内容保留。
- 未改 `CONTRACTS-R0.md` 本体（由 `apply-master-rulings-r2` 并行维护）；`R0 v0.4` 建议项（D-A1/A2/A4/A5/A6/A7/A11）保持为开放裁决。
