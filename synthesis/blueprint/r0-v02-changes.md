# R0 契约 v0.2 修订清单（r0-v02-changes）

> 日期：2026-12-17｜修订者：R0 契约 v0.2 子进程｜目标：`synthesis/blueprint/CONTRACTS-R0.md`（v0.1 → **v0.2**，原地更新，编号稳定、仅追加与数值口径修订）
> 同步文件：`CONTRACTS-R0-SUMMARY.md`（更新）、`DECISIONS-BASELINE.md`（仅 §4.x 改为 R0 索引 + §3.2.3/7/8 与 BL-C-08/11/23/26 加“v0.2 同步注”，不改 BL-C 裁决本身）、`CONFLICT_ADJUDICATION.md`（追加 §F）、`INBOX.md`（追加 1 条 deliverable）、本文件（新建）。
> 未修改：草案章节、`CHANGES-R1.md`、其他研究文件。

## 1. 改动清单（改了什么 / 为什么 / 依据 / 影响章节）

| # | 位置（CONTRACTS-R0.md） | 改了什么 | 为什么 | 依据 | 影响章节 |
|---:|---|---|---|---|---|
| 1 | 文件头 + §0 | 版本 v0.1→**v0.2（2026-12-17）**；新增“权威优先级”声明（本文件唯一权威；DECISIONS-BASELINE §4 仅索引）；§0 增第 6 条“v0.2 关键口径速查”；冲突优先级更新 | 解决 R0 与 DECISIONS-BASELINE 两套契约冲突；主进程裁决 #1 | 主进程裁决 #1；QA 红队 P0①；CH-02 open 1 | 全部 28 章 |
| 2 | §1 C-01 标题 + 冻结说明 | 标题 v0.1→v0.2；声明布局/偏移/位域与 v0.1 逐字节一致、编号稳定；12 字段（含 `resource`）、`state[7:4]=stage`、`flags.SNOW` 为唯一口径，旧 10/11 字段与 `flags.FIRE/ICE/rsv` 作废 | 关闭 16 B 注册表多口径争议 | QA 红队 P0②；vol-01 open 4/5 | 02/03/04/08/12/13/19/20/21 |
| 3 | §2.1 | 新增“8 阶段 vs 9 步统一”：固定 8 阶段（`Phase` 1..=8）＋`Publish` I/O 子步；9 行只是子步/预算映射，不得写“9 阶段/9 步” | 统一阶段数口径 | 主进程裁决 #6；BL-C-26 相关；vol-05 open 2；QA 红队 P0① | 02/12/13/26 |
| 4 | §2.2 既有行注记 | `SYS-0001` 加 `WORLD_GEN/WorldGen` 别名；`SYS-0004 SCRIPT` 标“保留未启用（`wb_script` 不建）”；`SYS-0052 COMBAT`/`SYS-006B WAR` 标 `BATTLE` 拆分部分；`SYS-006E FAITH` 标“信仰结算 owner＝21 章（08 引用）” | 落实 `wb_script` 保留、`BATTLE` 拆分、信仰结算 owner | 主进程裁决 #3/#6/#9；I-01；CH-08 Q-08-02 | 04/05/06/08/12/21/23 |
| 5 | §2.2 `SystemId` 总表 | 追加 7 行：`0x008B WIND`、`0x008C IGNITE`、`0x008D SPAWN`、`0x008E PATH_TIE`、`0x008F RUMOR`、`0x0090 CONTENT_GEN`、`0x0091 DOOM`；按主进程补充再追加 3 行（来源 r1-ch06）：`0x0092 RELATION`、`0x0093 MOOD`、`0x0094 REPRO`；保留区更新为 `0x0095–0x009F`；总计 **74 行**（核心 73＋Mod 区间 1）；已用编号全部不变 | 补登 R1 报告缺失的 SystemId；原 R0 无等价系统故新增（`BATTLE` 已由 `COMBAT`+`WAR` 等价覆盖，用别名表说明） | 主进程裁决 #6＋补充（r1-ch06）；CH-02 open 4；CH-12 open 1；BL-C-08 | 04/05/06/08/09/20/21 |
| 6 | §2.2.1（新增） | 别名映射表：`BATTLE→COMBAT+WAR`、`WORLD_GEN/WorldGen→WORLDGEN`、`Fire→FIRE`、`Wind→WIND`、`Steer→STEER`、`Ignite→IGNITE`、`Spawn→SPAWN`、`PathTie→PATH_TIE`、`Rumor→RUMOR`、`ContentGen→CONTENT_GEN`、`Doom→DOOM`、`Relation→RELATION`、`Mood→MOOD`、`Repro→REPRO`；DECISIONS-BASELINE §4.2 十进制 1–30 编号全部作废 | 消除并行编号 | 主进程裁决 #1/#6＋r1-ch06 | 02/03/04/05/06/08/12/21/23 |
| 7 | §2.2.2（新增） | `SystemId` 总表 ↔ `freq.ron` 一致性检查：校验规则 7 条＋按阶段映射表（62 周期系统＋11 例外＋Mod 区间＝74）＋CI `check_contracts.py` 断言 | 主进程裁决 #6 要求的一致性检查；防止 `freq.ron` 与总表漂移 | 主进程裁决 #6；C-11 裁决 | 02/12/13 |
| 8 | §2.3 `freq.ron` + 时间轮 | `freq.ron` 草案升 `version: 2`，补齐全部周期系统条目（含新 7 个中的周期项、`STORY_SIFT` 双 variant、`EVO` 默认关说明）；新增 **`C-02/WHEEL-01` 时间轮 4096 桶**（1 桶=1 tick，覆盖 4096 tick=10.24 年，溢出表，阶段 1 `pop_due`，由段 16C `ScheduledOp` 重建）；必守周期补 `WIND/IGNITE/RUMOR/DOOM` 等 | 时间轮桶数 1024→4096 裁决；freq.ron 与总表一致 | 主进程裁决 #9；vol-01 S2；CH-02 open 5；13 章 O-13-02 | 02/12/13 |
| 9 | §3 标题 + §3.1 | 标题 v0.2；crate 计数口径 **13 active（CRATE-01..05、07..14）＋1 reserved（CRATE-06）＝14 编号**；`wb_script` 行改为“保留名，不创建；仅 `wb_api` 端口预留（I-01 B adopted，C-lite/D deferred）”；`wb_app`/`wb_headless` 依赖与依赖图/关键边/CRATE-15 去掉 `wb_script`；`wb_data` 职责补 I-02/I-03 并冻结名称（不改名 `wb_content`）；注明 `wb_ui` 非独立 crate | 主进程裁决 #3/#4/#5；I-01/I-02/I-03 | 主进程裁决 #3/#4/#5；I-01/I-02/I-03 verdict；CH-02 open 3/5 | 02/13/20/23/24/26 |
| 10 | §3.1 版本与环境契约（新增） | `C-03/BEVY-01`：**Bevy 0.20.1**（精确 `=0.20.1`；新仓库未动工、视觉层 crate 占位；触发条件：已有 0.18 动工代码或 0.20.1 阻塞→精确锁 `=0.18.1`）；`C-03/ENV-01`：Rust 1.100.1/edition 2024/resolver 3、release profile、`forbid(unsafe_code)`、禁 `bincode`/`rand` 等 | 主进程裁决 #2；写入 crate 契约/env 说明 | 主进程裁决 #2；D-03/BL-C-24；CH-02 §1.2/§1.3 | 02/10/11/17/25 |
| 11 | §3.1.1（新增） | 数据与调参约定：I-01（数据 DSL＋Mod overlay＋端口；不建脚本）；I-02（B0：离线调参→可读 RON 权重表→纯 Rust 确定性求值＋可解释理由；无新 crate；AI 主路径规则/效用；B1/C deferred、D rejected）；I-03（B 分阶段 P0/P1/P2/P3；`wb_data` 不改名；不用 `bevy_asset` 主加载） | 主进程裁决 #4/#5；I-01/I-02/I-03 | 主进程裁决 #4/#5；三 verdict | 02/05/10/13/20/23/24/26/27 |
| 12 | §3.2 版本规则注 + §3.2.1（新增） | 注：`wb_script` 保留、`Observation/Intent/HookHost` 端口预留；`Command` 来源由 `Issuer` 承载（不得用 `CommandKind{Player,Mod,Narrative,Net}` 复制）。新增 `C-03/TYPE-23..34`：`Location::Container(ItemId)`、`ItemTrack`、`ToolItem`（别名）、`EquipSlot`、`BlueprintDef`、`Stockpile/AcceptFilter`、`RecipeDef`、`WorkOrderDef`、`JobStep/Reservation`、`Change`、`ChunkDelta/EntityDelta`、`TerritoryField/ProminenceCell`；注明 owner/入档段 | 主进程裁决 #9 要求新类型登记到 C-03；CH-02/07/08/12 上报 | 主进程裁决 #9；CH-02 open 2；CH-07 open 3；CH-08 | 02/07/08/10/12/20 |
| 13 | §3.4 段号统一口径 + SAVE-11 | 新增 v0.2 段号统一声明：段 0–22 唯一权威；`jobs_ops` 归 **段 11**（含 `ops` 窗口 W=4096/硬顶 65536/按 op 升序）；`edit_history`→18D `edit_log`；`weather_hazard`→16C、`faith_myth`→16D、`elem_layer`→18C；**BL-C-26 的 23–28 与 BL-C-23 的段 26 作废**；`ScheduledOp` 随 16C；SAVE-11 行补 ops 窗口与段 26 作废说明 | 主进程裁决 #7；统一存档段号 | 主进程裁决 #7；CH-07 open 2；CH-12 open 2；vol-06 O-06-1 | 04/07/12/13/19/21/23/24 |
| 14 | §4 标题/引言 | 标题 v0.2；新增预算语义：墙钟毫秒仅验收目标/降级触发/遥测，逻辑调度用固定工作量 | QA 红队 P0④；PB §0.3 规则 5 | PB §0.3 规则 5；QA 红队 | 02/09/11/13/14 |
| 15 | §4.2 阶段预算表 | 改为 **512² 峰值 / 1024² 常规 / 1024² 峰值 / 2048² 峰值** 列；1024² 常规合计 **2.32 ms**、峰值合计 **4.00 ms**；数值调整：2a 0.30/0.60（原 0.30）、2b 0.25/0.50、2 合计 0.55/1.10、感知 0.40/0.70（原 0.75）、规划 0.50/0.80（原 1.00）、4u 0.20/0.30、4p 0.30/0.50（原 0.70，硬守卫 1.00）、裁决 0.15/0.25、移动 0.25/0.40、周期 0.20/0.30、事件 0.10/0.15、发布 0.15/0.25；512²/2048² 保持 2.00/8.00 | 主进程裁决 #8：给出“常规负载/峰值负载”两列与自洽口径 | 主进程裁决 #8；PB §3.3/§3.4；EV-P01/P03/P05 | 02/09/13/16/26 |
| 16 | §4.2.1 | 重写为 GAP-P17 关闭口径（替代 v0.1）：CA 全图 1.79 ms 禁常态、常规活跃块 0.3–0.6 ms；AI/规则/规划共享预算（rules ≤0.30、规划峰值 0.80＝0.30+0.50）；PathQueue 1.0 ms 为峰值上限/硬守卫、常规 0.20–0.40 ms 摊销、超出节流/分帧；与 PB 编号引用一致；注明 13 章 R1 稿需回改 | 主进程裁决 #8；关闭 GAP-P17 | 主进程裁决 #8；PB §3.3/§3.4/§3.6；R-SA §4.9 | 09/13/16/26 |
| 17 | §4.2.3（新增） | `C-04/DEG-01..07` 降级触发条件表（2a/2b/路径/路径硬守卫/规则规划/感知/整步质量档）＋铁律（不静默丢步、backlog 可见、墙钟不决定结果） | 主进程裁决 #8 要求降级触发条件 | 主进程裁决 #8；PB §3.6 | 04/09/13/19 |
| 18 | §4.3 BUD 表 | 1024² 列改为“常规 / 峰值”；同步 2a/2b/感知/规划/路径/裁决/移动/周期/事件/发布数值；`BUD-SCRIPT` 改保留键（当前 0，重访通过后 0.10–0.20 ms 起点） | 与 §4.2 两列口径一致；脚本层 deferred | 主进程裁决 #8/#3 | 09/13/19/20 |
| 19 | §4.6 门禁 + §4.7 | `GATE-02` 加“13 active＋1 reserved（wb_script 不出现于依赖）”；`GATE-08` 改峰值上限/常规摊销/节流口径；`GATE-13` 改“保留门禁”（wb_script 未建，仅校验无脚本依赖/零调用/端口预留；C-lite 重访后再激活完整门禁）；§4.7 第 4 条同步 PathQueue 口径 | 与 wb_script 保留、GAP-P17 新口径一致 | 主进程裁决 #3/#8；I-01 | 09/13/20/23 |
| 20 | §5.1/§5.2 | 禁止事项补 v0.2 旧口径清单（planning 1.00、1024 桶、段 23–28、9 阶段、wb_script active、BATTLE 单号、DECISIONS-BASELINE §4 旧编号）；§5.2 更新 04/06/08/09/12/13/20/21/23 行 | 让 R2 审校能抓回退 | 主进程裁决 #1–#9 | 全部章 |
| 21 | §6 变更记录 + §6.1（新增） | 增 v0.2 变更行与“v0.2 相对 v0.1 关键修正”；新增 `R0-DEC-01..13` 裁决登记（权威优先级、Bevy、wb_script、wb_data、置信度折算、信仰 owner、SystemId、存档段、GAP-P17、类型、时间轮、I-02、预算语义） | 留痕与可追溯 | 主进程裁决 #1–#9；PB；I 系列 | 00/27/R2 |
| 22 | §7 开放问题 + 页脚 | `R0-OPEN-01` 改为已生效；新增 `R0-OPEN-09`（13/09 章 R2 必改）与 `R0-OPEN-10`（其余 open 项见本文件 §6）；页脚改 v0.2 | 状态更新 | 主进程裁决 | 主进程/R2 |
| 23 | `CONTRACTS-R0-SUMMARY.md` | 重写为 v0.2 摘要（规模、关键改动、R2 必改） | 导航同步 | — | 全部章 |
| 24 | `DECISIONS-BASELINE.md` §4.0–4.10 | 整节替换为“主题 → CONTRACTS-R0 v0.2 §C-0x”索引（删除旧的偏移表、十进制 SystemId 表、crate 表、九行预算、段 0–28 表、类型登记表、分频表）；§3.2.3/3.2.7/3.2.8 加“R0 v0.2 覆盖”注；BL-C-08/11/23/26 加“v0.2 同步注”（BL-C 裁决正文未改） | 主进程裁决 #1/#7：不得再并列另一套编号/偏移 | 主进程裁决 #1/#7 | 全部章/R2 |
| 25 | `CONFLICT_ADJUDICATION.md` | 追加 §F（F-01..F-12 裁决记录 + 待裁决队列关闭说明） | 裁决留痕（仅追加） | 主进程裁决 | 全部章 |
| 26 | `INBOX.md` | 追加 1 条 `from=r0-contracts-v02 type=deliverable` | 通告 | — | 主进程 |
| 27 | `r0-v02-changes.md` | 新建本文件 | 修订清单/映射/待 R2 裁决 | — | 主进程/R2 |

## 2. 关键裁决摘要（对应 CONTRACTS-R0 §6.1 `R0-DEC-01..13`）

- **DEC-01 权威**：CONTRACTS-R0 为字段/SystemId/阶段/分频/crate/存档段号/预算唯一权威；DECISIONS-BASELINE §4 改为索引。
- **DEC-02 Bevy**：0.20.1（`=0.20.1`）；新仓库未动工、视觉层 crate 占位；触发条件（已有 0.18 动工/0.20.1 阻塞）→ `=0.18.1`。
- **DEC-03 wb_script**：保留名、不创建；仅 `wb_api` 端口预留；I-01 B adopted，C-lite/D deferred；active 13＋reserved 1。
- **DEC-04 wb_data**：名称冻结（不采用 `wb_content`）；I-03 B 分阶段。
- **DEC-05 置信度**：+1/365 每日→**+410 Q12/经济周期**（40 tick/周期，10 周期/年回满 4096）。
- **DEC-06 信仰结算 owner**：21 章 `FAITH` 系统（`SYS-006E`，阶段 7，40 tick，IdMod(faith_id)，`BUD-CYC`）；08 引用。
- **DEC-07 SystemId**：补登 10 个（7＋`RELATION/MOOD/REPRO`，后者来源 r1-ch06）＋别名＋`BATTLE→COMBAT+WAR`；74 行；`freq.ron` 一致性检查；8 阶段＋`Publish` 子步。
- **DEC-08 存档段**：0–22 唯一；`jobs_ops` 段 11；BL-C-26 23–28 与 BL-C-23 段 26 作废；R-MM D9–D11 统一（见 §4）。
- **DEC-09 预算 GAP-P17**：1024² 4.00 ms 上限；常规 2.32 / 峰值 4.00；CA 1.79 ms 全图最坏禁常态（常规活跃块 0.3–0.6 ms）；PathQueue 1.0 ms 峰值上限、常规 0.2–0.4 ms 摊销；rules ≤0.30、规划峰值 0.80；`DEG-01..07`。
- **DEC-10 类型**：`TYPE-23..34` 登记（`Location::Container`、`ToolItem` 等）。
- **DEC-11 时间轮**：4096 桶（10.24 年）＋溢出表；阶段 1 `pop_due`；段 16C 重建。
- **DEC-12 I-02**：B0 权重表为数据机制（离线调参→RON 表→确定性求值＋可解释理由），无新 crate；AI 主路径规则/效用。
- **DEC-13 预算语义**：墙钟仅验收/降级触发/遥测；逻辑调度用固定工作量。

## 3. SystemId 新增与别名映射

### 3.1 新增（保持已用编号不变，递增分配）

| 新编号 | 十六进制 | 常量 | 阶段 | 默认周期/错峰 | 预算键 | owner |
|---|---:|---|---|---|---|---|
| `C-02/SYS-008B` | 0x008B | `WIND` | 2 Environment（2a） | 8 / Hash | `BUD-ENV-A` | 04/21 |
| `C-02/SYS-008C` | 0x008C | `IGNITE` | 7 Cycle（事件/季节） | 40 / IdMod | `BUD-CYC` | 06 |
| `C-02/SYS-008D` | 0x008D | `SPAWN` | 6 Move（DeferredOps） | 事件驱动 | `BUD-MOVE` | 05/07/21 |
| `C-02/SYS-008E` | 0x008E | `PATH_TIE` | 4 Planning | 1 / — | `BUD-PATH` | 09 |
| `C-02/SYS-008F` | 0x008F | `RUMOR` | 7 Cycle | 10 / Hash | `BUD-CYC` | 05/08 |
| `C-02/SYS-0090` | 0x0090 | `CONTENT_GEN` | 非 tick（内容/变体生成期） | 一次/事件驱动 | `BUD-GEN` | 20/03 |
| `C-02/SYS-0091` | 0x0091 | `DOOM` | 7 Cycle | 40 / IdMod | `BUD-CYC` | 21 |
| `C-02/SYS-0092` | 0x0092 | `RELATION` | 7 Cycle | 40 / IdMod | `BUD-CYC` | 06/16（r1-ch06） |
| `C-02/SYS-0093` | 0x0093 | `MOOD` | 7 Cycle | 8 / IdMod | `BUD-CYC` | 06（r1-ch06） |
| `C-02/SYS-0094` | 0x0094 | `REPRO` | 7 Cycle | 40 / IdMod | `BUD-CYC` | 06（r1-ch06） |

### 3.2 别名/拆分（旧 → 新）

| 旧名/旧号 | 规范 SystemId | 备注 |
|---|---|---|
| `BATTLE`（12 §2 旧 #7） | `COMBAT` 0x0052（阶段 6）＋`WAR` 0x006B（阶段 7） | 拆分；不再有 `BATTLE` 单号 |
| `WORLD_GEN` / `WorldGen` | `WORLDGEN` 0x0001 | 别名 |
| `Fire` | `FIRE` 0x0010 | 大小写 |
| `Wind` | `WIND` 0x008B | 取代 `hash(world_seed,"wind")` |
| `Steer` | `STEER` 0x0031 | 大小写 |
| `Ignite` | `IGNITE` 0x008C | 保留现名 |
| `Spawn` / `PathTie` / `Rumor` / `ContentGen` / `Doom` | `SPAWN` 0x008D / `PATH_TIE` 0x008E / `RUMOR` 0x008F / `CONTENT_GEN` 0x0090 / `DOOM` 0x0091 | 新增 |
| DECISIONS-BASELINE §4.2 十进制 1–30 | 全部作废（历史） | 一律按 R0 v0.2 §2.2 十六进制 |

## 4. 存档段号统一与 R-MM D9–D11 编号映射

### 4.1 段号映射（旧 BL-C-26 §4.6 / BL-C-23 → R0 v0.2）

| 旧描述（作废） | R0 v0.2 段/子区 | 说明 |
|---|---|---|
| 20 `mod_data` | 段 20 `mod_data` | 保留 |
| 21 `narrative_log` | 段 21 `narrative_log` | 保留；不进 `world_hash` |
| 22 `external_inputs` | 段 22 `external_inputs` | 保留；不进 `world_hash` |
| 23 `weather_hazard` | **16C**（`world_state` 子区） | 天气/灾害/`ScheduledOp`/`PowerState` |
| 24 `faith_myth` | **16D** | 信仰/神话 |
| 25 `elem_layer` | **18C**（`terrain` 子区） | 元素层稀疏 |
| 26 `ops_receipts` | **段 11 `jobs_ops`**（`ops` 窗口） | W=4096，硬顶 65536，按 `op` 升序 |
| 27 `ecology`（`Burns`/`Ledger`/`corpses`/`meals`/`detritus_pool`） | `Burns` 稀疏表按 C-01/W-04 入档；其余归属**待 R2 裁决**（见 §6） | R0 段表未单列 |
| 28 `edit_history` | **18D `edit_log`** | 撤销页/编辑账本 |
| 段 17 随机状态 | 段 5 `clock_rng_root`（仅 `world_seed`） | salt 计数器已删 |
| 段 19 全文 blake3 | 文件尾 `SAVE-FOOTER`（不计段号） | — |

### 4.2 R-MM §5.1.4 D9–D11 撞号统一（主进程裁决 #7；12 章 D-12-10 已采用）

| 原编号（来源） | 统一后编号/名称 | 说明 |
|---|---|---|
| **D9** 镜头/热块/积分不变性（专题 12 D12-08/附录 B） | **D9**（12 章 §1） | 测试 `camera_hotchunk_invariance`、`integral_equals_stepwise` |
| **D10** 速度/暂停不变性（专题 12） | **D10**（12 章 §1） | 测试 `speed_invariance` |
| **D11** 外部输入回放确定性（12 章新增，合并 R-MM D9） | **D11**（12 章 §1） | 测试 `replay_llm_recorded` |
| R-MM D9：同 seed+命令+录制+内容包 → `world_hash` 与 `NarrativeLog` 哈希一致 | → 并入 **12 章 D11**；测试名 `replay_llm_recorded` | 不再使用“R-MM D9”编号 |
| R-MM D10：`content_hash`/`rule_hash` 不一致拒载/拒加入 | → 测试名 `content_mismatch_rejected`（不再编号） | 23/24 合稿按测试名引用 |
| R-MM D11：两实例 loopback 每 50 tick 哈希一致 | → 测试名 `net_two_instance_equal`（不再编号） | 23/24 合稿按测试名引用 |

## 5. GAP-P17 新口径与影响章节

- 1024² 单步上限 4.00 ms：**常规 2.32 ms / 峰值 4.00 ms**（C-04/STG-*、BUD-*）。
- 2a：全图 CA 1.79 ms（EV-P01）禁常态；常规活跃块 0.3–0.6 ms（EV-P03 0.408、EV-P05 8T 0.404）；2a 常规 0.30/峰值 0.60；>0.60 触发 `DEG-01`。
- AI/规则/规划共享：rules ≤0.30 ms（4U）；规划峰值 0.80（0.30+0.50）；常规 0.50（0.20+0.30）；同 tick 达峰→降级分帧（`DEG-05`）。
- PathQueue：**1.0 ms/tick P95 为峰值上限/硬守卫**；典型 0.20–0.40 ms 摊销；规划内峰值子预算 0.50；>0.40/0.50 节流（`DEG-03`），>1.00 熔断（`DEG-04`）。
- **R2 必改**：13 章 R1 稿按 v0.1 写 planning 1.00（0.30+0.70）与时间轮 1024 桶；须回改为 planning 0.80（0.30+0.50）、PathQueue 1.0 峰值上限、时间轮 4096 桶。09 章路径参数/守卫表述同步为“常规摊销 0.20–0.40、峰值上限 1.0”。`PERF_BUDGET.md` §3.3/§3.4 的 0.80/0.50 与 1.0 守卫表述与本口径一致，无需改号。

## 6. 待 R2 裁决清单（v0.2 未裁，留 R2/主进程）

> 来源：CH-01/02/07/08/12 open、vol-01/05/06 open items、QA 红队 P0/P1、I-01/I-02/I-03 后续项。以下事项 v0.2 未作新裁决，R2 前由主进程/owner 章处理。**v0.3 状态更新（见 `r0-v03-changes.md`）**：P5（`CELL=4` 冻结/16×16 Phase 2 重访）、P6（D-02r 积分默认关）、P7（D-04r 锁步门控）、P8 中 D-07 部分（D-07r 改写）、P9 中 `world_hash` 规范化/Q12 位宽/LOD 命名已闭合；**P8 群系语义与 P10 内容规模已由 `SHARED_CONTEXT.md` §9 M-02/M-01 裁决（仅余落地核对）**；其余仍见 `r0-v03-changes.md` §4。

| # | 事项 | 来源/依据 | 建议 owner/验证 |
|---:|---|---|---|
| P1 | `corpses`/`meals`/`detritus_pool`、`Ledger` 的存档子区归属（R0 段表未单列；`Burns` 仅按 C-01/W-04 入档） | CH-12 open 5；vol-04 | 04/12/13；R2 |
| P2 | `JOB_CLAIM` 周期 4（R0 `SYS-0034`）vs R-HL §3.7 周期 1；07 章预算 0.45 ms 待实测 | CH-07 OQ-07-01/4；GAP-P09 | 07/13/12 |
| P3 | `CommandKind` 动作类型集合与 `Issuer` 边界（12 章扩展 `AutoSave/RecordReplay/SetReplayMarker/...`）；`Change` 标签完整集合 | CH-02 open 2；CH-12 §5 | 10/12 |
| P4 | GAP-P15：2b 元素层 0.50 ms 是否成立（估算 0.6–1.3 ms）、气候粗格 <2 ms；是否拆 2a/2b 或调数 | R0-OPEN-02；vol-01/05；QA 红队 | 19/04/13；GAP-P15 |
| P5 | 2b 元素层 `ElemChunk` 布局/内存口径（4 B/格 vs 10/24 种）与粗格场 `CELL=4` vs 16×16 | QA 红队 P1；vol-05 | **v0.3 已闭合**：`CELL=4` 冻结、16×16 列 Phase 2 重访；`ElemChunk` 4 B/格/v1 24 种；19/13 |
| P6 | D-02 积分等价：`INTEGRATE` 默认关/严格等价才启用/fallback=DeferredSettlement；误差界与 D9 哈希相等不可兼得 | QA 红队 P0④；vol-05 open 5；CH-12 §4 | **v0.3 已闭合（D-02r，§F-14）** |
| P7 | D-04 锁步门控（L2/内容哈希门控）与按档 `max_snapshot_bytes`/重连超时 | QA 红队 P0④；vol-05 open 10 | **v0.3 已闭合（D-04r，`C-03/NET-01`，§F-15）** |
| P8 | D-07 内部矛盾：Auto-Evo-lite “默认不跑” vs 预热；群系语义“后者覆盖、rocky-wasteland 首位” vs theme-02/vol-02 “priority+命中即 break”；grazed 10 vs 4 tick；随机缺 step/排序归约；“离屏”与镜头无关 | QA 红队 P0⑤/P1；vol-04 | 04/10/02；D-07 重访 **v0.3：D-07 已由 D-07r 改写（§F-16）；群系语义已由 M-02 裁决（后者覆盖、priority 升序），仅余落地核对** |
| P9 | `world_hash` 空块规范化；D-05 Q12 `i32` 溢出；T3 稳定度双写；09/15 共享账本；L1/L2/L3 命名冲突（确定性与 LOD 同名）；`DAY_TICKS` 双历法 | QA 红队 P1 | 12/08/04/06 |
| P10 | 13 §1.4 内容档 C1/C2 vs 01 X 系列 | CH-01 OQ-01-03；INBOX r1-ch01 | **已由 M-01 裁决（SHARED_CONTEXT §9）**；仅余 13 §1.4 加注落地（R2） |
| P11 | 里程碑编号三套（M0–M14 / M0–M9+C/A/V / V1–V6 / M0–M6）与 P0–P3 映射 | CH-01 OQ-01-01；vol-01 open 7；vol-07 | 16/26/主进程 |
| P12 | 08 开放：`ProminenceCell` 阈值、首版 8 活跃商品、朝贡 250‰、`bench_price_200x8`、`TerritoryChunk` 暖层内存并入 PB §3.1、省份/城邦联盟/党派/政策是否首版 | CH-08 open 3/4/5；vol-04 | 08/13 |
| P13 | 12/23/24：`ExternalInput` 双落点与体积口径；多父继承顺序（首父优先 vs 后者覆盖）；`mod_data` 严格校验边界；非脚本 Mod 能否影响规则拓扑；迁移框架时点；`--llm-replay strict` CI 预算 | vol-06 O-06-2/5/6/7/8/10 | 12/20/23/24 |
| P14 | 01/04 术语与内容：`AbstractCitizen` vs 统计群体（LOD2）区分；`Culture` 对象定义；Auto-Evo 默认；首版科技 DAG；`OpinionDelta` 压缩；出征士兵计入 `members`；Story Sifting 在线相位与“一状态一写者”（FamineState/PlagueRun） | vol-04；CH-01 | 01/04/06/08/10/22 |
| P15 | `wb_render` 是否拆 Bevy 子 crate `[待验证]`；`bevy_ui` API 以锁定版本实读；render-demo（GAP-P02）与 script-bench 数字入 EV-P 台账（`evidence-ledger §8`）；原型环境 GAP-P01/P08 | CH-02 open 5；vol-05 open 4/6/7；PB GAP | 10/11/13/17/25 |
| P16 | 压力档 2048² 逐阶段分配；2048² 2b 1.50 ms；`R0-OPEN-02/04` 剩余实测项 | R0 §7；GAP-P18/P20 | 13/16 |
| P17 | 12 章 `ops` 窗口/容器变体编码与大小估算（≈0.2–0.25 MiB）落文；`ScheduledOp` 编码；段迁移器与旧档金样 | CH-07 open 4；CH-12；GAP-P19 | 12/07 |
| P18 | `R0-DEC-05/06` 参数落地（置信度 410 Q12/周期写入 08/数据表；`FaithState` 16D 与 21 章接口） | 本版裁决；CH-08 | 08/21/12 |
| P19 | 06 章 `world_hash` 命名统一（`state_hash` 仅历史别名）与 `narrative_hash` 口径；`O-06-4` | vol-06 | 12/14/24 |
| P20 | 13 章 R1 稿按 v0.2 回改（planning 0.80、时间轮 4096、路径口径）；09 章同步；13 章 O-13-01/O-13-02 关闭 | R0-OPEN-09；本文件 §5 | 09/13；R2 必改 |

## 7. 自检（脚本/人工核对）

- 表内编号无重复：`C-02/SYS-*` 十六进制 74 行无重复；`C-03/CRATE-01..14` 无重复；`C-03/TYPE-01..34` 无重复；`C-03/SAVE-00..22` 无重复；`C-04/STG-*`、`BUD-*`、`GATE-*`、`DEG-*` 无重复（见 `check_contracts` 结果，回执报告）。
- SystemId 连续：核心区间 `0x0001..=0x0004`、`0x0010..=0x0019`、`0x0020..=0x0021`、`0x0030..=0x0034`、`0x0040`、`0x0050..=0x0054`、`0x0060..=0x0078`、`0x0080..=0x008A`、`0x008B..=0x0094` 内连续、无重复；保留区为 0x0005–0x000F、0x001A–0x001F、0x0022–0x002F、0x0035–0x003F、0x0041–0x004F、0x0055–0x005F、0x0079–0x007F、0x0095–0x009F。
- 存档段 0–22 无冲突、无缺号；`SAVE-FOOTER` 不计段号。
- 预算加总：1024² 常规 2.32 ms、峰值 4.00 ms；512² 2.00 ms；2048² 8.00 ms（脚本核对）。
- `freq.ron` 与总表：62 周期系统＋11 例外＋Mod 区间＝74；`phase ∈ 1..=8`；无 9 阶段表述（除历史说明）。
- `DECISIONS-BASELINE.md` §4 不再含旧偏移/十进制 SystemId/段 0–28 表；§4 仅指向 R0 v0.2。
