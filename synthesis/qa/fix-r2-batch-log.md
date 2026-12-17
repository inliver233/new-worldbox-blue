# fix-r2-batch 修订日志：R2 早期小修（05/06/07/08/09/10/25）

> 任务：`fix-r2-batch`｜日期：2026-12-17｜依据：`synthesis/qa/r2-early-review.md`（§1 X、§2 V、§3 N、§4 audit、§5 处置）＋`synthesis/blueprint/CONTRACTS-R0.md` **v0.2（19:11，唯一权威）**＋`SHARED_CONTEXT.md` §9 M-01/M-03/M-05。
> 范围：仅就地小批修 7 章（05/06/07/08/09/10/25）＋对应 `*.fusion-notes.md` 同步行＋`r1-changes/CH-*.md` 追加「R2 早期小修」节；未改 01/02/03/04/11/12/13/15/17，未改 R0/SHARED_CONTEXT/INBOX，未访问 `repos/`。未自造预算数字，旧数保留处一律标 `deprecated (R0 v0.2)`。

## 1. 逐章改动清单（章 / 节 / 旧 → 新 / 依据行号）

### 05-生物与神话生物AI.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| §0 一句话、§3.1 标题+注、§3.4 L0 行、文末问答 | 「九阶段循环/九个阶段/九个阶段与八阶段映射」→「八阶段循环（+ `Publish` I/O 子步）」；§3.1 注明 9 类记录是记录生命周期、不是 9 个模拟阶段 | r2-early-review L56（V-07）；R0 L172（`C-02/STAGE`）、L15 |
| §9.1 标题+预算表 | 标题「唯一来源：13 章 / PB / 〔R0:C-04〕」→「唯一来源〔R0:C-04〕」；1024² 单列旧值（感知 0.75 / 规划 1.00 / 4u 0.30 / 4p 0.70 / 裁决 0.25 / 移动 0.40 / 周期 0.35 / 事件 0.15）→ **常规 / 峰值两列**（0.40/0.70、0.50/0.80、0.20/0.30、0.30/0.50、0.15/0.25、0.25/0.40、0.20/0.30、0.10/0.15）；4p 注改「常规摊销 0.20–0.40、规划内峰值子预算 0.50、PathQueue 1.0 ms 峰值上限/硬守卫、>0.40/0.50 节流分帧、>1.0 熔断」；表下加旧九行 deprecated (R0 v0.2) 注；逐行补 `〔R0:C-04/STG-*〕` | r2-early-review L50（V-06）、L78（N-01）；R0 L633–654（§4.2/§4.2.1） |
| §9.3 冲突事实、处置 5 | 「`C-04 §4.2.1` 临时借用只给 4p、不给 4u」→「规划共享预算 4u 0.30 + 4p 0.50 = 0.80 峰值 / 0.20+0.30 = 0.50 常规，达峰按 `DEG-05` 降级分帧」；验收 阶段 4 P95 ≤1.00→**≤0.80（峰值；常规 0.50）**、4u ≤0.30（常规 0.20） | r2-early-review L50（V-06）；R0 L640–654、L667（DEG-05） |
| §9.5 验收 | 阶段 3 ≤0.75→**≤0.70（常规 0.40）**、阶段 4 ≤1.00→**≤0.80（常规 0.50）**、4u ≤0.30（常规 0.20）；补 `〔R0:C-04/STG-3/STG-4/STG-4U〕` | r2-early-review L50；R0 L639–642、L648 |
| §13 Q-05-06 | 关闭：M-01（C0/C1/C2 容量 40/150/300+；里程碑 40→≥120→300–500；规则 20,000–50,000，C2 至少 10k） | r2-early-review L62（V-13）、L146；SHARED_CONTEXT L84（M-01） |
| §13 Q-05-11 | 关闭：R0-DEC-03 / I-01 B adopted / M-05（`wb_script` 保留名不创建，仅 `wb_api` 端口预留） | r2-early-review L72（V-18 同类）、L146；R0 L849（R0-DEC-03）、L508 |
| R0 引用计数 | 〔R0:〕18 → 35 处 | R0 L760–766（§5.1） |

### 06-人类个体与家庭.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| §0 owner 速查、§1.1、§1.2、§1.6.2 | 零 `〔R0:〕` → 补 `C-02/SYS-*`、`C-03/ID-01`、`C-03/SAVE-07`（`roster`）、`C-03/SAVE-08`（`kin_edges`）；〔R0:〕0→42 处 | r2-early-review L61（V-12）；R0 L566–590、L772–782 |
| §2.4 频率 | 「每 40 tick 检查，相位按 13 §5（`hash(seed, sys, household_id)%40`）」→ `REPRO` 0x0094 阶段 7 周期 40 `Stagger::IdMod(household_id)`，`due()` 判定 | r2-early-review L29–30（X-12/X-13）；R0 L266（`SYS-0094`）、L327–336（`due`） |
| §3.3 疾病流 | `stream(seed, HAZARD/待登记, …)` → `stream(seed, HAZARD, …)`（0x0016） | R0 L204（`SYS-0016`） |
| §3.5 注释 | 「每 40 tick 执行」→ `MOOD` 0x0093 周期 8 维护情绪脉冲/衰减；seek 与想法老化按 40 tick 子步（每 5 次） | r2-early-review L30（X-13）；R0 L265（`SYS-0093`） |
| §4.4 L1 行、切换协议、GroupAgent | L1 频率改 `NEEDS` 4 / `FAMILY` 8 / `MOOD` 8 / 健康 40 子步 / LifeEvent 100；切换协议 `hash(seed,PLANNING,person_id)%8` → `PLANNING` 0x0030 周期 4 档每 2 次计 1 次（`due()`，`Stagger::Hash`）；`GroupAgent` 注「06/08 共引，owner 与 02 登记待主进程裁决（X-18）」 | r2-early-review L29–30（X-12/X-13）、L35（X-18）；R0 L210（`SYS-0030`）、L327–336 |
| §4.5 阶段/周期/预算 | 表头「周期（13 §5）/ 预算（PB §3.3）」→〔R0:C-02/SYS/FREQ〕＋〔R0:C-04/STG-*〕常规/峰值：2a 0.30/0.60、感知 0.40/0.70（旧 1.00）、规划 4u 0.20/0.30、规划 0.50/0.80、裁决 0.15/0.25、移动 0.25/0.40（旧 0.60）、周期 0.20/0.30（旧 0.40）、事件 0.10/0.15（旧 0.20）；「提请 13 登记新增行」表→R0 v0.2 已登记系统表（`NEEDS` 0x0063、`FAMILY` 0x0064、`MOOD` 0x0093、`RELATION` 0x0092、`REPRO` 0x0094、`LIFE_EVENT` 0x0073、`IGNITE` 0x008C、`NAMING` 0x0083、`YEAR_LEDGER` 0x0075）；健康/体温/疾病 40 子步随 `MOOD` 每 5 次；断代 4000 为 `YEAR_LEDGER` 子节拍；LOD 检查随 `PLANNING`；旧十进制 `LIFE_EVENT(28)`/`IGNITE(24)`/`RUMOR(29)`/候选 31–34 标作废；预算口径段 0.55 ms 标「R-HL 参考、非 R0 冻结行」，旧 PB 九行 deprecated (R0 v0.2) | r2-early-review L50（V-06）、L57（V-08）、L84（N-07）、L29–30（X-12/X-13）；R0 L224–266、L293–308、L327–336、L633–648、L650–654、L274–289 |
| §5.3 冷却/互斥、调度 | 月度 40 tick 错相改归 `RELATION`/`REPRO` 等 40 tick 系统 `due()`（`IdMod`）；季事件 `LIFE_EVENT` 0x0073 周期 100 `Stagger::None`；删 `hash(seed, LIFE_EVENT, person_id)%100` | r2-early-review L57（V-08）、L29–30；R0 L240、L403 |
| §8 基准、确定性 | 验收阈值来源「13 §1.3 / PB §3.7」→「〔R0:C-04〕（§4.2/§4.3）与 PB §3.7」；随机流列表改 R0 十六进制（0x0073/0083/008C/008F/0092/0093/0094）并标旧号作废 | r2-early-review L57（V-08）、L84（N-07）；R0 L240–266、L273–289 |
| §11 被否旧写法 | 生育 `h%4` 行改「R0 `REPRO` 0x0094 `IdMod(household_id)`」 | R0 L266 |
| §12 性能门槛 | 0.55 ms 标「R-HL 参考、非 R0 冻结行」；阈值来源改〔R0:C-04〕 | r2-early-review L80（N-03）；R0 L613 |
| §13 O-06-04 / O-06-07 | O-06-04 关闭（R0 v0.2 已登记，仅留 13 FD 表合入动作）；O-06-07 注 X-18（06/08 共引、owner 待主进程/02） | r2-early-review L57（V-08）、L35（X-18）、L146；R0 L264–266 |
| 同步 | `06-人类个体与家庭.fusion-notes.md` 跨章待办：候选 31–34 → R0 已登记说明 | — |

### 07-劳动建造与物流.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| 头部、§1.2 | `Wake` owner 09 → **owner=07**；§1.2 新增 `pub enum Wake { At(Tick), FreeAt(Location), SupplyAt(Location), Path(Cell), Vessel(VesselId), Worker(PersonId) }`；注 09 只约定 `Wake::Path(Cell)` 触发；补 `〔R0:C-03/TYPE-23/24/25〕` | r2-early-review L21（X-04）；R0 L547–549、L560（注：R0 L560 仍写「Wake 由 09 权威定义」，与报告 X-04/07-09 会签冲突，按任务指示取 07 为 owner，已在 §8 遗留项记 INBOX 提示） |
| §1.5 | 「存档独立段恢复 / BL-C-23 曾建议段 26 `ops_receipts`」→「并入段 11 `jobs_ops`（`〔R0:C-03/SAVE-11〕`）；BL-C-23 段 26 作废（R0-DEC-08）」 | r2-early-review L60（V-11）；R0 L578、L593、L838、L854 |
| §5.5 部件失效表 | `health` 每步 −0.1 → 每 tick −410 Q12（=0.1×4096，Q12 口径见 06 §3.3；0.1 为显示值） | r2-early-review L24（X-07）；06 §3.3 |
| §9 `audit_material` | `prev: &Ledger` → `prev: &MaterialLedger` | r2-early-review L28（X-11）；07 §6.1（`MaterialLedger`） |
| §12 预算表/口径、§16 | `BUD-MOVE` 0.40 → 常规 0.25/峰值 0.40；`BUD-CYC` 0.35 → 常规 0.20/峰值 0.30；4u 0.30 → 常规 0.20/峰值 0.30；补 `〔R0:C-02/SYS-0051/0053/0034/0065/0066〕`、`〔R0:C-04/BUD-MOVE/STG-6/STG-4U/STG-7〕`；07 自身 0.45 ms 标「R-HL 参考、非 R0 冻结行」 | r2-early-review L50（V-06）、L80（N-03）；R0 L214–227、L640–645、L676–685 |
| §13 表锚点 | `10-project-porcupine JobQueue.cs:114-153` → `10-project-porcupine Assets/Scripts/Models/Job/JobQueue.cs:114-153` | r2-early-review L109；audit `invalid_anchor` |
| §14 依据表、D-07-05 | 「存档段 9/11/26」→「9/11（`ops` 归 11，段 26 作废）」；D-07-05「入档独立段」→「并入段 11 `jobs_ops`（`〔R0:C-03/SAVE-11〕`）」 | r2-early-review L60（V-11）；R0 L578、L593 |
| §17 OQ-07-01 / OQ-07-02 | 均关闭：`JOB_CLAIM` 0x0034 冻结周期 4（R-HL 周期 1 不采用）；`ops` 归段 11、BL-C-23 段 26 作废（R0-DEC-08） | r2-early-review L144、L60、L146；R0 L214、L593、L854 |
| R0 引用计数 | 〔R0:〕0 → 19 处 | r2-early-review L61（V-12）；R0 L781 |
| 同步 | `07-劳动建造与物流.fusion-notes.md`：阶段预算行改 R0 两列；段 26 / `JOB_CLAIM` 待办标已定 | — |

### 08-文明经济与政权.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| L150/353/356/379/384/467/540/556/647 锚点（9 处） | 补全仓库相对路径：`03-worlds Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:390-451`；`25-fantasy-map-generator src/model/political/states-generator.ts:733-736`；`08-dwarfcorp DwarfCorp/Components/AI/DwarfAI.cs:458-528`；`33-zhulu-rebuild Scripts/Domain/StabilityManager.cs:20-21 / 173-175 / 173-176`；`03-worlds Assets/Scripts/WorldEngine/Cultures/CellCulture.cs:273-404`；`03-worlds Assets/Scripts/WorldEngine/Languages/Language.cs:265-340`；`33-zhulu-rebuild Scripts/Naming/ZhuluChineseNamePatches.cs:13-123` | r2-early-review L102、L109；audit `invalid_anchor` |
| L178/214/253/426/500/590/822/888/990/1070 旧相对链接（14 处） | `[current-architecture.md]（旧路径 ../research/current-architecture.md）`、`[industry.md]（旧路径 ../industry.md）`、`[politics-research.md]（旧路径 ../research/politics-research.md）`、`[simulation.md]（旧路径 ../simulation.md）`、`[settlement-chains.md]（旧路径 ../research/settlement-chains.md）`、`[realms.md]（旧路径 ../realms.md）` → 行内代码 `` `x.md` ``（去链，保留文字） | r2-early-review L102、L111；audit `broken_link` |
| §0.4 C-12 行、§4.2 段首、D-08-10 | 删「信仰结算（归 08 §4）」自相矛盾措辞 →「08 §4 只做信仰定义/传播/主信仰统计并读 `FaithState`；**结算 owner=21 章 `FAITH`**（`SYS-006E`，0x006E，阶段 7，周期 40，`IdMod(faith_id)`，`BUD-CYC`，R0-DEC-06）；08 挂 `CULTURE` 0x006D」 | r2-early-review L34（X-17）；R0 L235、L852 |
| §1 闭式人口段 | 统计群体 `GroupAgent` 注「06/08 共引；owner 与 02 登记待主进程裁决（X-18）」；补 `〔R0:C-04/TIER-02〕` | r2-early-review L35（X-18）；R0 L623 |
| §5.5 治理能力 | 「健康 > 60」→ `health > 2458`（Q12，60%，06 §3.3） | r2-early-review L24（X-07） |
| §8.1 `is_warrior` | `world.roster.health(p) > 50` → `> 2048`（Q12 50%，X-07） | r2-early-review L24（X-07）；06 §3.3 |
| §8.2 伤害与死亡 | `Health{body_parts, conditions, wounds}` → 06 §3.3 `HealthState { parts: [PartHealth; 4], conditions, wounds, pain, temp_q8, … }` | r2-early-review L25（X-08）；06 §3.3 |
| §13.3 分频注册表 | 表内补 R0 行：`COMBAT` 0x0052、`SETTLEMENT` 0x0065/`TRADE` 0x0067/`TERRITORY` 0x006C、`ECONOMY` 0x0068、`CULTURE` 0x006D/`FAITH` 0x006E（40）、`MIGRATION` 0x0077/`SEASON` 0x0074（100）、`REALM` 0x0069 等 40、`YEAR_LEDGER` 0x0075（400）、`RUMOR` 0x008F（10）；120/4000 标子节拍（不入 `FreqSpec` 允许周期表 1/2/3/4/8/10/16/40/50/100/400） | r2-early-review L57（V-08 同类）；R0 L218–266、L293、L303–304、L338–413 |
| §13.4 预算、M-08-17、Q-08-05 | 阶段 7 0.35 ms → **常规 0.20 / 峰值 0.30 ms**（`〔R0:C-04/STG-7〕`、`BUD-CYC`）；旧 0.35 内部切分 deprecated (R0 v0.2)；M-08-17 门槛 P95 ≤0.30（峰值） | r2-early-review L50（V-06）、L80（N-01）；R0 L645、L684、L855 |
| §18 Q-08-01 / Q-08-02 | 均关闭：R0-DEC-05（+410 Q12/经济周期）；R0-DEC-06（信仰结算 owner=21 `FAITH`） | r2-early-review L146、L128；R0 L851–852 |
| §0.2/§0.3/§2B/§10.3/§10.1 等 | 补 `〔R0:C-03/ID-01/02〕`、`〔R0:C-03/SAVE-16/18〕`、`〔R0:C-02/SYS-0068〕`（`CONF_GAIN_PER_CYCLE_Q12`）、`〔R0:C-03/TYPE-34〕`（`TerritoryField`/`ProminenceCell`）；〔R0:〕0→23 处 | r2-early-review L61（V-12）；R0 L782 |
| 同步 | `08-文明经济与政权.fusion-notes.md`：阶段 7 预算行改 0.20/0.30 | — |

### 09-寻路与空间索引.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| §0 一句话 | 「每 tick 路径 0.70 ms 典型、1.0 ms P95 硬守卫」→「常规摊销 0.20–0.40 ms（规划内峰值子预算 0.50 ms）、PathQueue 1.0 ms/tick P95 峰值上限/硬守卫」 | r2-early-review L50（V-06）；R0 L15、L642、L653 |
| §1.2 标题、`PATH_TICK_BUDGET_US` | 总预算「以 13 章为准」→「以〔R0:C-04〕为准」；常量注「典型预算 0.70 ms@1024²」→「峰值上限/硬守卫；常规摊销 0.20–0.40、规划内峰值子预算 0.50 ms@1024²」 | r2-early-review L50；R0 L642、L732 |
| §6.2 逻辑预算条 | 「落在 0.70 ms 典型预算内」→「落在常规摊销 0.20–0.40 ms 与规划内峰值子预算 0.50 ms 之内」 | r2-early-review L50；R0 L642 |
| §6.2 GAP-P17 处置 | 「规划 1.00 = 0.30+0.70；1.0 硬守卫；允许临时借用 0.30；512² 典型 0.35、2048² 典型 1.40」→「规划常规 0.50 = 4u 0.20 + 4p 0.30、峰值 0.80 = 4u 0.30 + 4p 0.50；路径常规摊销 0.20–0.40（取 0.30）、规划内峰值子预算 0.50；PathQueue 1.0 ms/tick P95 峰值上限/硬守卫（非常态）；>0.40/0.50 节流/分帧（DEG-03）、>1.00 熔断（DEG-04）；512²/2048² 峰值 0.35/1.40；旧口径 deprecated (R0 v0.2)」 | r2-early-review L50（V-06）；R0 L640–654、L665–666、L681 |
| §11 标题、§11.1 表 | 唯一来源「13 章/PB」→「〔R0:C-04〕；PB 为底层依据」；路径行 1024²「典型 0.70（硬守卫 ≤1.00）」→「常规 0.30（摊销 0.20–0.40）/ 峰值 0.50（峰值上限/硬守卫 ≤1.00 ms P95）」；4u 注 0.20/0.30 | r2-early-review L50；R0 L640–642、L681 |
| D-09-05 | 改写为服从 R0 v0.2 §4.2.1 终稿（0.50/0.80 两列 + 路径 0.20–0.40/0.50/1.0 峰值上限 + DEG-03/04）；旧 1.00=0.30+0.70 与「0.50 被否」标 deprecated | r2-early-review L50、L129；R0 L650–654、L855（R0-DEC-09） |
| MUST-09-11、§12 门槛、§14 问答 7 | 「1024² 典型 0.70」→「常规摊销 0.20–0.40、规划内峰值子预算 0.50、1.0 峰值上限/硬守卫」；问答 7 按 R0 v0.2 重写 | r2-early-review L50；R0 L642、L653、L732 |
| §13 O-09-01 | 关闭：`Wake` owner=07（07 §1.2 定义 `enum Wake`；09 只约定 `Wake::Path(Cell)` 触发；02 登记簿行 51 改 07） | r2-early-review L21（X-04）；报告 §5 已关闭清单 |
| R0 引用 | 补 `〔R0:C-04/STG-4P/GATE-08/GATE-09〕`（48→51 处） | R0 L783 |
| 同步 | `09-寻路与空间索引.fusion-notes.md` 规划/路径预算行改 R0 v0.2 | — |

### 10-渲染与像素美术.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| §9.5「冲突收敛」条 | 明确「**high 主图集 `atlas_entities` 4096²（64 MiB），其余图集 ≤2048²**（terrain 2048² + fx 1024² + ui 1024²）；法线 16 + 字体 ≤4 → ≤108 ≤128；旧 3×2048² 实体 / fx 2048² 表述 **deprecated**；low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体）」；与 25 §9.3 同表 | r2-early-review L63（V-14）；SHARED_CONTEXT L86（M-03③）；R0 L706（`C-04/MEM-08`） |
| 核对 | §4.5 档位表（high entities 4096² + terrain/fx/ui ≤2048²）、§7.4 P60=`#ff3b30`、自动法线默认（AP-01/ART-14）均已齐，无需改 | M-03①② |
| 同步 | `10-渲染与像素美术.fusion-notes.md` RD-17 改「high 主图集 4096²、其余 ≤2048²（≤108）；旧 3×2048²（≤104）deprecated」 | — |

### 25-美术素材规格与像素动画管线.md
| 节/位置 | 旧 → 新 | 依据 |
|---|---|---|
| §9.3 表 high 行 | `3×2048² (48) \| 2048²(16) \| 2048²(16) \| 1024²(4) \| 84 \| 16 \| ≤4 \| ≤104` → `**4096² (64)** \| 2048²(16) \| 1024²(4) \| 1024²(4) \| 88 \| 16 \| ≤4 \| **≤108** \| ≤128 MiB` | r2-early-review L63（V-14）；SHARED_CONTEXT L86；10 §9.5 |
| §9.3 注 | 「与 M-03 表述的差异（已记 INBOX）」→「**M-03 统一口径（R2 已关闭 Q-25-01）**：high 主图集 `atlas_entities` 4096²，其余图集 ≤2048²；旧 3×2048² 表述 **deprecated（M-03③）**」；并补一行 P60=`#ff3b30`、自动法线为默认（AP-01/ART-14）指针 | M-03①②③ |
| §9.1 合计行、D-25-08 | 页注补「high 档 `atlas_entities` 4096² 等效 4 页 2048²，其余图集 ≤2048²」；D-25-08 页分配改「high 主图集 4096²、其余 ≤2048²；旧 3×2048² deprecated」 | M-03③ |
| §14 Q-25-01 | 关闭：M-03③ 与 10 §9.5 统一（≤108 MiB ≤128；旧 3×2048² deprecated） | 报告 §5；M-03③ |
| 文末问答 11 | 「high 104/128」→「high 108/128」；「争议是什么」→「如何关闭」 | — |
| 同步 | `25-美术素材规格与像素动画管线.fusion-notes.md` §9.4 #2 标 R2 已关闭 | — |

## 2. audit 复核（`node workspace/scripts/audit_blueprint.mjs --doc NN`）

| 章 | 修订前 E/W | 修订后 E/W | 说明 |
|---|---|---|---|
| 05 | 0 / 7 | 0 / 7 | 无新增；CJK 16621 |
| 06 | 0 / 5 | 0 / 5 | 无新增；CJK 18068 |
| 07 | **1** / 1 | **0** / 1 | 失效锚点 `JobQueue.cs` 已补全路径 |
| 08 | **9** / 20 | **0** / 6 | 9 失效锚点补全；14 `broken_link` 去链 |
| 09 | 0 / 3 | 0 / 3 | 无新增；CJK 16041 |
| 10 | 0 / 6 | 0 / 6 | 无新增；CJK 26625 |
| 25 | 0 / 2 | 0 / 2 | 无新增；CJK 23588 |

- 合计：error **10 → 0**；warning **44 → 30**（08 旧相对链接 14 处清零）。未改动 01/02/03/04/11/12/13/15/17，未引入新锚点/新链接。

## 3. 遗留项 / 交接
1. **R0 L560 与 X-04 的措辞冲突**：`CONTRACTS-R0.md` §3.2.1「归属说明」仍写「`Wake` 由 09 权威定义」，而 r2-early-review X-04/任务指示/07-09 会签均为「07 为 owner」。本次按任务指示在 07 定义 `enum Wake`、09 只约定触发；建议主进程在 R0 下一 minor 修订把 L560 改为「`Wake` 由 07 权威定义」（并在 02 登记簿行 51 改 07）。
2. **X-18 `GroupAgent`**：06/08 已按「共引、owner 待主进程裁决/02 登记」标注；O-06-07 保留 `[待裁决]`，待主进程定 owner 后 02 登记。
3. **X-12/X-13**：06 已服从 R0 v0.2（`RELATION`/`MOOD`/`REPRO` 用 `IdMod`；`MOOD` 周期 8；健康/体温/疾病 40 tick 作 `MOOD` 子步，未新造 SystemId）；13 章 FD 表合入仍待 13 owner。
4. **08 内部阶段 7 切分**：旧 0.35 内部切分已标 `deprecated (R0 v0.2)`，新 0.20/0.30 两列的细目待 13 实测回填（Q-08-05）。
5. **10/25**：high 主图集 4096² 已统一；B12 实测仍待激活（GAP-P02）；10 的 §4.5「最低 Minimal ≤8 MiB」与 §9.5 minimal ≤16 MiB 为既存表述，未在本批范围内改动（非 M-03 范围）。
6. 02/13 的 P0 项（V-01…V-05、V-09…V-11、V-13…V-18）不在本子进程范围，由对应 owner 处理。
