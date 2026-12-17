# R1 已完成章节开放问题/跨章待裁决项 · 总台账（r1-open-items-triage）

> 性质：只读审查 + 总台账；**未修改**任何章节稿/契约/分册。
> 审查范围：R1 已完成 16 章（`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 01、02、03、04、05、06、07、08、09、10、11、12、13、15、16、17）的 `## 开放问题` 表、`*.fusion-notes.md` 与 `r1-changes/CH-01…17.md`（未决/移交节）。
> 对照权威（2026-12-17 19:2x 盘上快照）：
> - `synthesis/blueprint/CONTRACTS-R0.md` **v0.2**（19:14 盘上版，880 行；SystemId 74 行，含 `SYS-0092 RELATION`/`0093 MOOD`/`0094 REPRO`，见 L264–266、L286–288、L269；`WHEEL-01`=4096 见 L427；`BEVY-01` 见 L486；`R0-OPEN-09/10` 见 L875–876；`R0-DEC-01..13` 见 L847–859）；
> - `synthesis/blueprint/SHARED_CONTEXT.md` §5–§8（A/DR/C/D）、§9（**M-01…M-06**）、§10（**M-07-1…M-07-5**，2026-12-18 初）；
> - `synthesis/qa/decisions-redteam-review.md`（28 项，18:48 快照）、`synthesis/qa/volumes-review-round1.md`（VR-01…25）、`synthesis/qa/theme-review-round2.md`（R2-01…22）；
> - `synthesis/qa/r2-early-review.md`（19:24；覆盖 14 章，不含 10/16）、`synthesis/qa/r0-v02-verification.md`（19:26，PARTIAL：残留 P0×4/P1×10）、`synthesis/qa/perf-sync-v02-log.md`（19:27）；
> - `synthesis/blueprint/INBOX.md` 的 `r1-ch01`（L585）、`r1-ch04`（L615）、`r1-ch03`（L628）、`r1-ch06`（L652/L721）、`r1-doc-10`（L691/L727）、`r1-ch16`（L753）等条目；`synthesis/blueprint/r0-v02-changes.md` §6「待 R2 裁决清单」（P1–P20）。
> - 辅助状态：`DECISIONS-BASELINE.md` §4 已改为 R0 v0.2 索引（L731–790；无旧偏移/十进制 SystemId/段 0–28 表；残余仅 §4.10 Q5 措辞含「九步/八阶段」）；`evidence-ledger.md` **v1.2**（EV-P01…P35 已登记）、`PERF_BUDGET.md` **v1.1** 已由 perf-sync 同步（19:26；见 §5）。

## 判定码约定

| 码 | 含义 |
|---|---|
| `CLOSED-BY-R0` | 已由 CONTRACTS-R0 v0.2（`R0-DEC-*` / 行号 / §4.2.1 等）裁决关闭；owner 章需删/改写该 open 项 |
| `CLOSED-BY-M` | 已由 SHARED_CONTEXT §9–§10 `M-01…M-07` 裁决关闭（含 19:26 台账/PERF_BUDGET 同步：`EV-P17…P35` 已登记，记 `CLOSED-BY-M(台账同步)`） |
| `NEEDS-CHAPTER-FIX` | 无需新裁决，owner 章按 R0 v0.2 / 既有裁决就地改（指定章 § + 修法一句话）；可并入 R2 必改清单 |
| `NEEDS-MASTER-RULING` | 需主进程裁决或补 R0 变更/裁决留痕；给出建议裁决 1–2 句，并归并到 §2 的 `T-xx` |
| `DEFERRED` | 本期不裁/不可关：明确等实测（GAP-P/M13/R4/R3）、等未落盘章（20/21/22/23/24/25/26/27、00/18）、或明确不做 |

---

## §0 统计（总条数 / 分类计数 / TOP20 高优先）

### 0.1 总览

- **总 open 条数：213 条**（16 章 open 表内；`CH-*.md` 的「未决与交接」与章内 open 表 1:1 对应，无额外独立编号；章外上报见 INBOX `r1-ch01/03/04/06/16`、`r1-doc-10`）。
- **分类计数**：
  - `CLOSED-BY-R0` **32** 条（含 R0 v0.2 补登的 `RELATION/MOOD/REPRO` 三行——盘上 §2.2 已确认存在，见 §5.1）
  - `CLOSED-BY-M` **18** 条（M-01 ×7 族、M-02、M-03、M-06 ×5、M-07-4、台账同步 ×2 等）
  - `NEEDS-CHAPTER-FIX` **19** 条
  - `NEEDS-MASTER-RULING` **41** 条 → 归并为 **32 个主题 `T-01…T-32`**（§2.1）
  - `DEFERRED` **103** 条（其中绝大多数等 GAP-P/M13 实测或未落盘章合稿）
  - 校验：32+18+19+41+103 = 213 ✓
- **跨章重复项归并**：另列 8 个「已由 R0/M 关闭但多章重复上报」的簇 `T-33…T-40`（§2.2），供 owner 一次性关项。
- **已关闭项合计 50 条**（CLOSED-BY-R0 32 + CLOSED-BY-M 18），清单见 §4；其中若干条虽「已关闭」但章内正文仍带 v0.1 口径（13 预算/时间轮、02 `wb_script`/SystemId 表、05/09/06/07/08 旧预算数字、01/06/07/08/11/15/17 零 `〔R0:〕` 引用等），已在 §3 R2 必改清单列出，与 r2-early-review V-01…V-18 交叉引用、不重复。

### 0.2 逐章计数

| 章 | open 数 | CLOSED-BY-R0 | CLOSED-BY-M | NEEDS-CHAPTER-FIX | NEEDS-MASTER-RULING | DEFERRED |
|---|---:|---:|---:|---:|---:|---:|
| 01 需求与约束 | 12 | 1 | 3 | 1 | 5 | 2 |
| 02 技术栈与架构 | 16 | 11 | 0 | 1 | 0 | 4 |
| 03 世界生成与地形 | 18 | 1 | 1 | 2 | 5 | 9 |
| 04 气候与生态 | 15 | 2 | 1 | 2 | 3 | 7 |
| 05 生物与神话生物 AI | 12 | 3 | 2 | 0 | 2 | 5 |
| 06 人类个体与家庭 | 16 | 1 | 1 | 2 | 4 | 8 |
| 07 劳动建造与物流 | 9 | 2 | 0 | 0 | 0 | 7 |
| 08 文明经济与政权 | 14 | 3 | 0 | 1 | 1 | 9 |
| 09 寻路与空间索引 | 13 | 0 | 0 | 3 | 3 | 7 |
| 10 渲染与像素美术 | 20 | 0 | 7 | 1 | 2 | 10 |
| 11 UI 与图标设计规范 | 13 | 1 | 0 | 1 | 3 | 8 |
| 12 确定性存档与重放 | 11 | 2 | 0 | 0 | 3 | 6 |
| 13 性能工程与基准 | 12 | 4 | 1 | 1 | 1 | 5 |
| 15 经验教训清单 | 10 | 0 | 0 | 2 | 1 | 7 |
| 16 里程碑路线图 | 12 | 0 | 1 | 1 | 6 | 4 |
| 17 参考资料与学习清单 | 10 | 1 | 1 | 1 | 2 | 5 |
| **合计** | **213** | **32** | **18** | **19** | **41** | **103** |

### 0.3 TOP20 高优先（R2 阻断 / 需主进程先裁）

| # | 条目 | 涉及章 | 判定 | 一句话 |
|---:|---|---|---|---|
| 1 | T-33 时间轮 **4096**（`C-02/WHEEL-01`） | 13、02 | CLOSED-BY-R0 | 13:382/386 仍 `WHEEL_BUCKETS=1024` 并称 4096「可选」→ 必改；O-13-02/O-02-09 关项（r2-early V-02） |
| 2 | T-34 GAP-P17 / PathQueue / planning 0.80 | 13、09、05、06、07、08、01、02 | CLOSED-BY-R0 | 13:99–120 仍 v0.1（planning 1.00=0.30+0.70、否掉 0.50）；09 §6.1/D-09-05/MUST-09-11 同旧口径；05/06/07/08 旧预算成片残留（r2-early V-01/V-05/V-06） |
| 3 | T-37 SystemId 补登（含 **RELATION/MOOD/REPRO = SYS-0092..0094**） | 02、13、06、03、12 | CLOSED-BY-R0 | 盘上 R0 §2.2 L264–266 **确含**三名称（74 行）；02 §5.4 缺 10 行、13 FD 表缺 FD-64…FD-73、06 仍写旧十进制；06 MOOD 周期 40→8、hash 错峰→IdMod 须服从（V-04/V-05/V-08、X-12/X-13） |
| 4 | T-36 内容规模 M-01（C0/C1/C2 容量 vs 里程碑门槛 vs 规则 20k–50k） | 13、01、15、16、20、26 | CLOSED-BY-M | 13 §1.4 未加注、C2 仍 10,000+；01 OQ-01-03 未关；15 未提内容规模（V-13） |
| 5 | **M-07 内容数据第二批（open 表外新增必改）** | 08、07、09、20 | CLOSED-BY-M（R2 改） | M-07-2：08 `learn_tick`（08:409）逐 tick 累加 → **40 tick 周期结算**；M-07-1：16 Good 不含 `Potion`（8 ext 槽，08/09 统一）；M-07-4 口粮锚；M-07-5 名册 271/105/87/55/52 |
| 6 | T-40 crate/脚本/Bevy/数据口径 | 02、05、13、17、23 | CLOSED-BY-R0 | 02 仍把 `wb_script` 当 L2 active（依赖图/feature/门禁/共 14 个）→ 保留名不创建、13 active+1 reserved（V-03）；`wb_data` 不改名、I-02 B0（V-18） |
| 7 | T-38 群系语义（后者覆盖、`rocky_wasteland` priority=0 置首） | 04、03、01 | CLOSED-BY-M（M-02） | 03 §4.10 已改；04 §10.2 示例仍写 `Biome(id:\"meadow\", priority:0)`、`biome.ron` 待补 `rocky_wasteland`；04 open #1 关项 |
| 8 | T-39 信仰结算 owner=21 / 置信度 +410 Q12/周期 | 08、11、21、12 | CLOSED-BY-R0 | R0-DEC-05/06；08:522 仍自相矛盾写「归 08 §4」→ 删；11 关 §13-1、§2C→§2D（X-14/X-17） |
| 9 | T-01 积分层默认关/严格等价 | 12、13、06、04 | NEEDS-MASTER-RULING | R0-DEC-09/RT-04 残留：`INTEGRATE` 未标默认关、无 DeferredSettlement fallback；建议无缝通过等价测试才启用，否则 P1 只开脏块跳过+分频 |
| 10 | T-02 BlockPresence 内存口径（96 B vs **768 B/chunk**） | 09、13、R0 | NEEDS-MASTER-RULING | R0 C-04/MEM-05 的「6 层×1024 bit=96 B/chunk」算术错（应为 768 B/chunk、CSR 6 层 384 KiB@1024²）；建议走 R0 变更改数不改行号 |
| 11 | T-03 `corpses/meals/detritus_pool`/`Ledger` 存档子区 | 04、12、13 | NEEDS-MASTER-RULING | R0-OPEN-10/r0-v02-changes P1；建议入 16B 子区 `ecology_state`（或 18B 暖层），不改段号只加子区，12 章登记并入哈希 |
| 12 | T-04 过绘分档与可见上限（RENDER-04） | 10、13、25 | NEEDS-MASTER-RULING | 10 §9.4：low/medium ≤2.5×、high ≤10×（2.5×≈800 满尺寸精灵）；R0 RENDER-04 仍单一 ≤2.5×；建议采纳分档并留名「high 仅桌面独显」 |
| 13 | T-05 `GroupAgent`/`expand()` 归属 | 06、01、08、12、02、13 | NEEDS-MASTER-RULING | 默认档 20,000 统计群体；建议 owner=06（`GroupAgent`+`expand(seed,group_id,tick)`），02 附录 A 登记；06/08/12 只读引用；抽样由 12 观察者一致性测试保证 |
| 14 | T-06 06 扩展组件/NameRecord 存档段与 `world_hash` | 06、12、13、22 | NEEDS-MASTER-RULING | 建议 `Persona/SkillSet/MoodState/MemorySlots/HealthState` 入段 7 `roster` 分页热列，`RelGraph/RelEdge` 入段 8 `kin_edges`，`taken`/冷页入段 7 冷页；全部模拟相关字段入 `world_hash` |
| 15 | T-07 货币/T3 财政是否入主线 | 01、08、16 | NEEDS-MASTER-RULING | 建议：T3 税-国库-稳定度按 D-05 入主线（owner 08 `TAX`/`SYS-0071`）；`Coin` 仅 T2 普通商品，铸币/汇率/货币工资不进主线；01 X5 改写 |
| 16 | T-08 demo/里程碑编号归口（V0–V4 vs V1–V6 vs EV-DEMO） | 01、16、14、26 | NEEDS-MASTER-RULING | 建议以 16 R1 的 `M0–M9/C1–C6/A1–A3/V0–V4` 为唯一蓝图轴；26 的 V1–V6 做可执行别名映射表，14 的测试 ID 不改号 |
| 17 | T-09 生物位移「格/tick」vs A-03 尺度换算 | 05、04、09、10 | NEEDS-MASTER-RULING | 建议 A-03 `p=v/40` 仅约束环境扩散/概率门；具名实体位移为逻辑格/tick 的 3 档步速，不入 04 扩散换算表；04/05/09 各加一句口径分界 |
| 18 | T-25 730 天经济预演 / 150 周期预热换算 | 16、03、04、08、12、13 | NEEDS-MASTER-RULING | 建议 `presim_days=730` 按 2 年=800 tick（20 个经济周期）入 `gen_params.presim_ticks`；`spin_up_cycles=150` 按 150 经济周期=6,000 tick≈15 年，M1 生成末期预热，独立随机流、耗时入冷启动；`=0` 对照可运行 |
| 19 | T-10 3 风带 vs 单风向（P1） | 03、04、21 | NEEDS-MASTER-RULING | 建议 v1 保持单一 `wind.dir`（默认 West），3 风带（`wind_belt_mode=1`）列 P1 重访；不阻塞 C-02 `WIND` 落地 |
| 20 | T-12 18D 子区命名与入档/哈希（`OreVein` 侧表、`WorldHeader`、`pending_hydro`） | 03、12、13 | NEEDS-MASTER-RULING | 建议 18D 增子区 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档、读档由 `edit_log` 重建 |

---

## §1 逐章 open 台账（大表）

> 列说明：`编号` 沿用各章原文；04/11/12 章原表无编号，按行序记 `04-01…04-15`、`11-01…11-13`、`12-01…12-11`。`依据/修法·建议` 中 `→Tn` 指向 §2 的归并主题；R0 行号未特别说明时均为 `CONTRACTS-R0.md` v0.2。

### 01 需求与约束（12 条；open 表 §12）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| OQ-01-01 | 里程碑/V 系列编号：16 旧 M0–M14；V0–V4 vs 26 V1–V6 vs R-SA V1–V6 映射 | 16 / 26 | NEEDS-MASTER-RULING | →T-08。16 R1 已采用 M0–M9/C1–C6/A1–A3/V0–V4；建议以此唯一轴，26 做别名表 |
| OQ-01-02 | 内容规模终审（X1 300–500/图鉴至 600、X2 20k–50k、X3 12–20、148 候选是否二批基线） | 主进程 / 20 | CLOSED-BY-M | **M-01**：C0/C1/C2 为档位容量（40/150/300+；≈1k/5k/10k），门槛 40→≥120→300–500，规则 20k–50k、C2≥10k/20k 达标；148 候选已被 20 章总表 189 条取代。01 §7.1 关项 |
| OQ-01-03 | 跨章不一致：13 §1.4（C1=150、C2 规则 10,000+）vs 01 X1/X2（二批 120、规则 20k–50k） | 13 / 16 / 20 | CLOSED-BY-M | **M-01**；13 §1.4 加注「X 系列门槛见 01 §7.1 / 20 章」并改 O-13-10；01 关项（r2-early V-13） |
| OQ-01-04 | §7.2 可扩展性上限（≤0.5 人日/≤1 小时/≤1 人日/文件数）为【推算】 | 20 / 14 | DEFERRED | 待 C0/C1 批次实测回填 EV-P/EV-R（M13）；非本期 |
| OQ-01-05 | X5 货币是否入主线（R-HL Q-HC-01）、T3 税率/国库/稳定度公式与里程碑落点 | 08 / 16 | NEEDS-MASTER-RULING | →T-07。建议 T3 财政入主线（D-05、`SYS-0071 TAX`）、Coin 仅 T2 商品；01 X5 改注 |
| OQ-01-06 | GAP-12 天气/灾害与 2b 元素层的环境预算重分配 | 13 / 19 / 主进程 | CLOSED-BY-R0 | `C-04/STG-2A` 0.30/0.60 + `STG-2B` 0.25/0.50＝`STG-2` 0.55/1.10；`§4.2.1`/`DEG-01..07`/`ENV-01`（≤0.13 ms 天气子帽）。01 关项、不复制数字 |
| OQ-01-07 | 统计群体 `expand(seed, group_id, tick)`、人数面板口径与压力档抽象人口账本归属（C-19 细则） | 06 / 11 / 13 | NEEDS-MASTER-RULING | →T-05。建议 owner=06，`GroupAgent` 登记 02 附录 A；01 §3 口径随 T-05 统一 |
| OQ-01-08 | X8（联机/Mod/LLM）若升主线需改 01/16 与 R0 裁决；当前 SHOULD/可选 | 主进程 | NEEDS-MASTER-RULING | →T-30。建议维持 SHOULD/可选：联机 P2 主机排序锁步为可选扩展（D-04）；Mod 数据驱动按 I-01/I-03 进主线；LLM 默认关可选；不改 01 MUST/R0 |
| OQ-01-09 | W2 18 项 → 26 生境 id 映射以 03 §4.10 为准 | 03 | CLOSED-BY-M | **M-02**（后者覆盖/`priority=0` 兜底置首）；03 §4.10 已按 M-02（含 16 陆+10 水/冰、`estuary`=BRACKISH+浅海）。01 关项；04 §10.2/biome.ron 补 `rocky_wasteland` 归 §3 |
| OQ-01-10 | PW ≥41 项神力清单、`nuclear` 等默认 `enabled=false`、`powers.ron`/图标/11 面板与 WX-32 对齐 | 21 / 11 | DEFERRED | 21 章未列入本轮 R1 已完成清单（文件 19:23 已落盘待 R2）；待 21/11 合稿 R2 核对（另见 T-19） |
| OQ-01-11 | 01 自有测试族 `R-01…R-25` 在 14/26 收口时收录与命名是否保留 | 14 / 26 | NEEDS-MASTER-RULING | →T-31。建议保留 `R-*` 族编号，26 章用例总索引登记 R-01…R-25 与 `T-*` 映射，不改号 |
| OQ-01-12 | X6 画面标杆 8 维度量化阈值（M-01…M-28）未回填 | 25 / 10 | NEEDS-CHAPTER-FIX | 25 R1 §1.3 已给 M-01…M-28 全表（CH-25 上报）；01 §8 回填/引 25 §1.3，并注 render-demo EV-P17…P24 已登记（`[原型未迁移]`） |

### 02 技术栈与架构（16 条；open 表 §13）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| O-02-01 | DECISIONS-BASELINE §4 与 R0 v0.1 不一致（偏移/SystemId/crate/段号/类型） | 主进程 / R0 | CLOSED-BY-R0 | **R0-DEC-01**：R0 为唯一权威；`DECISIONS-BASELINE §4` 已改为索引（L731–790）。02 关项 |
| O-02-02 | Bevy 版本二选一（0.20.1 vs `=0.18.1`）待拍板；`bevy_ui` API 实读 | 主进程 / 10,11,25 | CLOSED-BY-R0 | **R0-DEC-02** / `C-03/BEVY-01`（L486）：Bevy 0.20.1，精确 `=0.20.1`，触发条件 `=0.18.1`。API 实读留 §3（11-02 DEFERRED） |
| O-02-03 | `CommandKind{Player,Mod,…}` vs `Issuer` + 负载 | 主进程 / 12,23 | CLOSED-BY-R0 | `C-03/TYPE-15` 由 `Issuer` 承载来源，不得用 `CommandKind{Player,Mod,…}` 复制（r0-v02-changes #12）。02 关项 |
| O-02-04 | 差量 `Change{Upsert,…}` 在 R0 只列 `ChunkDelta`/`EntityDelta` | 10 / 12 | CLOSED-BY-R0 | `C-03/TYPE-31/32`（ChunkDelta/EntityDelta）+ `TYPE-33 Change`（R0-DEC-10，r0-v02-changes #12）。02/10/12 回链登记 |
| O-02-05 | 视图层是否拆 `wb_ui` crate | 主进程 / 10,11 | CLOSED-BY-R0 | **R0-DEC-10**：`wb_ui` 非独立 crate；玩家 UI 在 `wb_render::ui`（`C-03/CRATE-08`）+ `wb_app` 插件。02 关项 |
| O-02-06 | `wb_script`：R0 v0.1 登记可选 crate vs I-01 C-lite deferred | 主进程 / 23 | CLOSED-BY-R0 | **R0-DEC-03** / `C-03/CRATE-06`：保留名、不创建；仅 `wb_api` 端口预留；active 13+reserved 1；`GATE-02/13`。02 须改 CRATE-06/依赖图/feature/门禁/计数（§3） |
| O-02-07 | `wb_render` 子 crate 拆分可行性 `[待验证]` | 10 / 原型 | DEFERRED | 待 R4 `cargo tree -p wb_render` 验证（render-demo 已建 wgpu 48B 批，非 Bevy 集成） |
| O-02-08 | render-demo 未出数（20k Sprite 阈值/光照/阴影/UI/纹理/48B 批） | 渲染原型 owner | NEEDS-CHAPTER-FIX | 已出数：EV-P17…P24 登记于台账 v1.2 / PB v1.1（B4 不达标：20k 21.19 ms P95 / 41.9 FPS 1% low；5k 7.78 ms P95；EV-P23）。02 改 O-02-08 为「B4 已测不达标→20k 走 48B 实例批；B5/B3/B9/B10 待 R4」 |
| O-02-09 | 时间轮桶数 1024 vs 4096 | 13 | CLOSED-BY-R0 | **R0-DEC-11** / `C-02/WHEEL-01`（L427）：4096 桶＋溢出表、阶段 1 `pop_due`、段 16C 重建。02 关项；13 改（§3） |
| O-02-10 | 分频/路径/感知预算冲突（GAP-P15/P17） | 13 / 09 | CLOSED-BY-R0 | **R0-DEC-09** / `§4.2`/`§4.2.1`/`STG-4P`/`GATE-08`。02 关项（02 不复写预算） |
| O-02-11 | `overflow-checks=true` 对 release 基准影响是否 <2% | 13 / 内核 | DEFERRED | 待 `wb_headless bench` 对比开关差异（GAP-P18） |
| O-02-12 | wasm32 目标是否纳入 M 系列验收 | 16 / 14 | DEFERRED | 16 R1 未列 wasm 验收项；待 16/14 定稿与 wasm 回放冒烟；非本期 |
| O-02-13 | `wb_data` 是否升级/改名 `wb_content`（I-03） | 主进程 / 20,23 | CLOSED-BY-R0 | **R0-DEC-04** / `C-03/CRATE-03`：`wb_data` 名称冻结；I-03 B 分阶段。02 关项 |
| O-02-14 | I-02 模型/`wb_intuition` 是否进主线 | 主进程 / 05,13 | CLOSED-BY-R0 | **R0-DEC-12**：I-02 B0 权重表为数据机制、无新 crate；AI 主路径规则/效用；B1/C deferred、D rejected。02 关项 |
| O-02-15 | 待专题补：专题 04 完整版、专题 11/12/14 落盘后回填锚点 | R1.5 / 主进程 | DEFERRED | 待专题完成回填（R1.5/R2 机械修） |
| O-02-16 | 新增 SystemId 申请（WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN） | 主进程 / R0 | CLOSED-BY-R0 | **R0-DEC-07** / §2.2 `SYS-008B..0094`（+DOOM/RELATION/MOOD/REPRO，共 74 行）；02 §5.4 补 10 行并改保留区 0x0095–0x009F（§3） |

### 03 世界生成与地形（18 条；open 表 §12）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| Q-03-01 | 26 生境组成（`rocky_wasteland` 第 26、`estuary` 不单列、`swamp` 归水体组）待主进程/04 追认 | 主进程 / 04 | CLOSED-BY-M | **M-02** 接受 `rocky-wasteland` 类 priority=0 兜底与后者覆盖；03 §4.10 已改；04 §10.2 示例/biome.ron 补 `rocky_wasteland`（§3） |
| Q-03-02 | 跨平台 `content_hash`（L2）是否要求 Win/Linux 逐字节一致 | 14/03 | DEFERRED | 待 CI 双平台金值（同 12-6） |
| Q-03-03 | 2048² 粗格气候 256² vs 512² | 04/13 | DEFERRED | 待 `bench-climate-grid` + T-WG-14（同 04-03） |
| Q-03-04 | `stage` 1–7/8–15 语义是否够用 | 04 | DEFERRED | 待 T-ECO-08 演进用例/长跑（同 04-02） |
| Q-03-05 | `rehydro` 预算（同步 ≤2 ms、分帧、`RH_SYNC_LIMIT`） | 03/13 | DEFERRED | 待 `bench-rehydro`（GAP-P16） |
| Q-03-06 | 17 步管线各步耗时（仅 EV-P13 fBm 40.5 ms 实测） | 03/13 | DEFERRED | 待 `bench-gen` + `ms_by_step`（GAP-P16） |
| Q-03-07 | 可选水力侵蚀是否 M6 开启；开启是否升 `GEN_VERSION` | 03/16 | NEEDS-MASTER-RULING | →T-14。建议首版不开（默认 `erosion=none`），保留参数与重访触发；开启须升 `GEN_VERSION` 并重录生成金值 |
| Q-03-08 | 3 风带或随机风向是否 P1；v1 单一 `wind.dir` | 04/21 | NEEDS-MASTER-RULING | →T-10。建议 v1 单风向，3 风带列 P1 |
| Q-03-09 | 高度图导入 `elev_range_dm=[-2550,3000]`/`sea_level_px=94` 与 04 的 ±8000 m/`i16` 钳制统一 | 03/11 | NEEDS-CHAPTER-FIX | 03 §7.6/§1.x 与 04 §2.1 统一高程量程与海平面协议（建议以 03 导入量程为准，04 `lapse` 参数随之校准，见 T-11） |
| Q-03-10 | `Mega` 档河深/宽（18 dm/4 格）与 `gen_t` 边界抖动 | 03/04/09 | DEFERRED | 待标准种子集统计 |
| Q-03-11 | 地形热层 RLE/分块压缩体积与耗时（1024² 16 MiB vs 8 MiB 上限） | 12/13 | DEFERRED | 待 GAP-P13；save-bench 实测 1024² 13.13 MiB 仍超 8 MiB（INBOX `save-bench`），待 zstd 复测 |
| Q-03-12 | `WIND` 的 SystemId 未单列（0x001A–0x001F 保留区） | 主进程/04 | CLOSED-BY-R0 | **R0-DEC-07** / `C-02/SYS-008B`（0x008B，阶段 2a、周期 8、Hash、`BUD-ENV-A`）。03:87 改引并关项（r2-early V-10） |
| Q-03-13 | `Chunk.mode`（Loaded/Settled/Periphery/Background）与 `last_tick` 写入者/owner 及段 10 字段 | 02/13 | NEEDS-CHAPTER-FIX | 统一引 `C-03/SAVE-10` 主写法 `Loaded/Settled/Periphery/Background`（r2-early X-09）；02/03/13 改表，04/12 同步引行号 |
| Q-03-14 | 手工块蓝图 DSL（`BlockMapSpec`）是否另立地图工具章/11 编辑器规格 | 主进程/11/18 | NEEDS-MASTER-RULING | →T-15。建议归 11 编辑器/工具规格，03 只 owner 数据结构与导入校验；不另立章 |
| Q-03-15 | 雨影 1024² 粗格 vs 全分辨率容差（≤2 °C/≤8） | 04/03 | DEFERRED | 待 T-WG-14 容差测试 |
| Q-03-16 | `OreVein` 侧表与 `WorldHeader` 生成参数在段 18D 的子区命名与 `world_hash` 覆盖 | 12/03 | NEEDS-MASTER-RULING | →T-12。建议 18D 子区 `resources`（入 `world_hash`）+ `gen_meta`（入 `data_hash`） |
| Q-03-17 | `pending_hydro: Option<HydroJob>` 是否入档 | 12/03 | NEEDS-MASTER-RULING | →T-12。建议不入档、读档由 `edit_log` 重建 `rehydro`（固定工作量分帧） |
| Q-03-18 | 生成「后验验收 + 拒绝重试」失败阈值是否全 style/尺寸通用（Atoll 放宽） | 03/14 | DEFERRED | 待标准种子集统计表（Atoll 放宽清单） |

### 04 气候与生态（15 条；open 表无编号，按行序 04-01…04-15）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| 04-01 | 群系判定语义冲突（D-07 后者覆盖 vs R-WG/专题 02 priority+break） | 主进程 / R2；03 | CLOSED-BY-M | **M-02** 最终口径：D-07 不变（priority 升序；无条件兜底 `meadow`/`rocky-wasteland` 置首 `priority=0`；命中继续；可达性/唯一 priority/遮蔽报告）。04 §2.6 为 owner；关 open #1、删 D-04-01 反对意见 |
| 04-02 | `state[7:4]` 演替 stage 1–7/8–15 是否够用 | 03/04 | DEFERRED | 待 T-ECO-08 状态机单测与演进用例（同 Q-03-04） |
| 04-03 | 2048² 粗格 256² vs 512²；1024² 的 256² 是否够 | 03/04/13 | DEFERRED | 待 T-WG-14 容差 + `bench-climate-grid`（同 Q-03-03） |
| 04-04 | `lapse_c_per_m=0.35`「压缩高程」表述与雪线校准（真实 0.065 + 放大高程量程？） | 03/04 | NEEDS-MASTER-RULING | →T-11。建议保持 `lapse` 为 `climate.ron` 可配参数（0.35 °C/100 m，标[设计]）、高程量程沿用 03 的 `i16` 协议；验收以 T-ECO-02「雪线在最高峰 60–80%」为准，不改量程 |
| 04-05 | 3 风带是否 P1 | 03/04/21 | NEEDS-MASTER-RULING | →T-10（与 Q-03-08 合并） |
| 04-06 | 生态事件阈值初始值（drought_moist/fire_danger/locust/grazed_add/bite）与 `npp_lut` | 04/21 | DEFERRED | 待 M6 长跑调参（只改 RON 不改代码） |
| 04-07 | Auto-Evo-lite 是否进主线（默认关）；存档分区（16E 或新子区）与 `data_hash` | 主进程 / 12 / 04 | CLOSED-BY-R0 | `C-02/SYS-0076 EVO`（400，可选默认关；开启须入档 PRNG 子流与 `data_hash`）+ `C-03/SAVE-16` 16E「可选世界规则」。04 关项（分区=16E）；实测/调参留 DEFERRED |
| 04-08 | `EcoDynamic.aux` 第三字节语义未分配（默认不分配） | 04/13 | CLOSED-BY-R0 | `C-01/W-01` + **R0-OPEN-03**：默认不分配；启用须走变更流程登记子编号并 +1 B/格。04 关项 |
| 04-09 | 存档段归属：`Burns`/`Ledger`/`corpses`/`meals`/`detritus_pool` 在段 0–22 无独立段 | 12 / 04 | NEEDS-MASTER-RULING | →T-03。`Burns` 已按 `C-01/W-04` 稀疏入档；`Ledger`/`corpses`/`meals`/`detritus_pool` 建议入 16B 子区 `ecology_state`（稀疏、入 `world_hash`），不改段号 |
| 04-10 | 火 `slope_f` 增量是否启用（`slope_k=0` 默认）；`p≤240‰` 上限 | 04/13/21 | DEFERRED | 待 M6 火锋观感校准（D-04-02） |
| 04-11 | `Region`/容量缓存/`RegionSnapshot` 粒度 64×64 vs 32×32 | 04/13 | DEFERRED | 待缓存重算耗时基准（`npp` 重算 <2 ms） |
| 04-12 | 21 的 `air_temp_c` 计入 `temp_at` 是否双方确认（不回写 `temp` 基准） | 04/21 | NEEDS-CHAPTER-FIX | 04/21 会签：`temp_at()`（`C-01/H-06`、`C-01/D-03`）只读合成 `air_temp_c`，不回写 `temp`；04 §2.1 与 21 § 接口各加一句并互引 |
| 04-13 | 06/08 只读 `RegionSnapshot` 与 `food_yield(cell, season)` 是否满足口粮/采集经济 | 06/08/04 | NEEDS-CHAPTER-FIX | 04 §5.4 暴露 `RegionSnapshot`/`food_yield` 接口签名，06/08 R2 对照会签（GAP-06 切片） |
| 04-14 | 群落「草→兔→狼」最小 fixture 与 25 年 12 图回归判定口径 | 14/26/04 | DEFERRED | 待 `eco-run` smoke 进 CI（只记不设阈值，R3） |
| 04-15 | 待专题 01/04/10 完成回填（rehydro 接口、`VariantBands`、内核阶段细节） | 04 | DEFERRED | 待专题完成后 R1.5 回填 |
| （表外） | 04 缺历法口径注（季=100；**月=40 仅账期月**不与季嵌套；日=240 仅昼夜相位） | 04 | NEEDS-CHAPTER-FIX | 04 §1.1 增一句引 `CONTENT_WORLD_LORE §5.1` / 06 §4.5 / 22 §5.1（见 §3） |

### 05 生物与神话生物 AI（12 条；open 表 §13）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| Q-05-01 | 规则求值预算与 4u 0.30 ms 最终分配（`AI_WORK_UNITS_PER_TICK=14,000` 为推算；R-CR 0.35–0.7 张力） | 13/20 | CLOSED-BY-R0 | **R0-DEC-09** / `C-04/STG-4U`（规则/效用 ≤0.30 目标）+ `§4.2.1`（同 tick 达峰降级分帧）+ `DEG-05`。05 关项；`ai_budget.ron` 实测校准留 DEFERRED（GAP-P09） |
| Q-05-02 | 「规则条数」验收口径：顶层 RuleDef 800–1,200 vs 编译展开 20,000–50,000 | 01/20 | CLOSED-BY-M | **M-01**：编译后可求值规则 20,000–50,000（模板×标签展开，非手写）；基准 C2 至少 10k、最终 20k 达标。05 关项、改引 M-01/01 §7.1 |
| Q-05-03 | 生物位移「格/tick」步速与 A-03（1 格/tick=40 m/s）量纲关系 | 13/04 | NEEDS-MASTER-RULING | →T-09。建议 A-03 `p=v/40` 仅约束环境扩散/概率门，实体步速按逻辑格/tick 3 档 |
| Q-05-04 | 智慧种族（精灵/矮人/兽人/地精）归属：06 `Person` 还是 05 `CreatureDef`+简化 AI | 06/20 | NEEDS-MASTER-RULING | →T-16。建议 sapient 种族复用 06 `Person`（个体/家庭/聚落/人生事件），05 只保留 `sapience` 标签与神话状态机；地精走 06/08/20 |
| Q-05-05 | 热重载边界：进行中世界能否替换 `CreatureDef`/`StateTableDef`/`ReactionTable` | 20/23 | DEFERRED | 待 20/23 R1 合稿：建议仅新世界或显式「应用」生效（旧世界记 `data_hash` + `migration.ron` 改名映射） |
| Q-05-06 | 内容档 C0/C1/C2 规则/物种上限未在 13 冻结；`M=50,000` 全到期可能破 4u | 13/20 | CLOSED-BY-M | **M-01**（C0/C1/C2 容量与 20k–50k 口径；13 §1.4 加注）；`--content C2` 实测留 DEFERRED（GAP-P18） |
| Q-05-07 | 影响图/势场是否用于 `danger` 槽 | 09/13 | CLOSED-BY-R0 | `C-02/SYS-0031`（影响图只作打分、不进路径代价）+ D-06；05 已定 `danger` 仅障碍/危险格/可见威胁。关项 |
| Q-05-08 | `DIR8` 转向对 30°/15° 需求量化误差的观感 | 10/25 | DEFERRED | 待 10/25 截图/动画审看与手感测试（R4） |
| Q-05-09 | 前作复盘条目（龙 42 秒饥饿等）未逐条回填 EV 号 | 15/00 | DEFERRED | 待 15/00 按 L-xx 回填 `evidence-ledger` |
| Q-05-10 | 状态表表达力边界（多实体协同/神祇领域/末日） | 21/08 | DEFERRED | M4 后评估（D-05-06 重访）；末日走 `DoomRun`/`SYS-0091` |
| Q-05-11 | 脚本 C-lite 重访条件 | 主进程/23 | CLOSED-BY-R0 | `C-02/SYS-0004`（保留未启用）+ **R0-DEC-03**（I-01 B adopted，C-lite/D deferred，`GATE-13` 保留门禁）。关项 |
| Q-05-12 | `Cue::Weather` 变更广播与 `WeatherCell ≤24` 覆盖/性能 | 21/13 | DEFERRED | 待 GAP-P15/P18 基准与 21 章合稿对照 |

### 06 人类个体与家庭（16 条；open 表 §13）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| O-06-01 | 孕期 300 tick 数值校准（显示已定「3 季」） | 06/14 | DEFERRED | 待 M13 出生率校准（数据字段可改） |
| O-06-02 | MTB 200/320/1600、seek 0.6、崩溃阈值 350/200/50、突破冷却 400 为设计值 | 06/14 | DEFERRED | 待 80 年长跑 T14 + 崩溃频次统计（M13） |
| O-06-03 | 健康/体温阈值、疾病潜伏 40–100、病程 200–400、healer 倍率 | 06/21/14 | DEFERRED | 待 T28 回归 + M3 模拟校准 |
| O-06-04 | 分频行新增 + SystemId `RELATION/MOOD/REPRO`（候选 31–33）、`NAMING`（候选 34）待登记 | 13/02 | CLOSED-BY-R0 | **R0-DEC-07**：`SYS-0092 RELATION`（周期 40/IdMod，段 8 `kin_edges`）、`SYS-0093 MOOD`（**周期 8**/IdMod）、`SYS-0094 REPRO`（周期 40/IdMod）、`NAMING=0x0083`（L264–266/286–288）。06 关项并改旧十进制/周期 8/IdMod（§3）；13 FD 表补行 |
| O-06-05 | 扩展组件（Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState/GroupAgent）存档段归属与 `world_hash`；8 MiB 体积 | 12/13 | NEEDS-MASTER-RULING | →T-06。建议入段 7 `roster` 分页热列 + 段 8 `kin_edges`（关系边）；`GroupAgent` 见 T-05；12 章段表登记并入哈希 |
| O-06-06 | `Event` 字段命名与 22 统一（`event_id` vs `seq`、`parent_event_id` vs `parent_seq`） | 22 | DEFERRED | 待 22 章 R1（已落盘 19:22，未列入本轮清单）R2 字段对照；建议采 06 命名 `event_id/parent_event_id/text_key/args` |
| O-06-07 | `GroupAgent` 归属（06 还是 02/08/12）与 `expand(seed, group_id, tick)` 公式 | 02/08/12 | NEEDS-MASTER-RULING | →T-05 |
| O-06-08 | LOD `catch_up` 与逐步精算等价/误差界未实测；未过测试禁用集成积分 | 13/14 | DEFERRED | 待 `bench_lod_roundtrip` + D9（GAP）；策略归 T-01 |
| O-06-09 | 口粮 5–6 单位/成人/年与 08 税收/市场单位、工资校准 | 06/08 | CLOSED-BY-M | **M-07-4**：1 农夫≈养 5–6 人，与「成人 5–6 营养单位/年」一致，作为 T0 经济/人口平衡锚。06/08 关项并互引 |
| O-06-10 | 关系漂移 100‰/季、冲击值、`compat` 初值、边上限 32 | 06/22 | DEFERRED | 待 80 年关系分布统计（T27） |
| O-06-11 | `CONTENT_WORLD_LORE` 已落盘；`NameRecord.meaning_id`/`taken` 入档归属与 08 §4 文化/21 §5.3 信仰逐字段对照 | 08/22/25 | NEEDS-CHAPTER-FIX | 06 §10/§13 回填已落盘 LORE 字段；`meaning_id/taken` 入档与 T-06 同批由 12 登记；06/08/21 R2 逐字段对照表（06 已按 LORE §2.6/§5.1/§6 回填） |
| O-06-12 | Veloren TTL「天」≠ `DAY_TICKS=240`；`belief_ttl` 3600/1200/360 | 06 | DEFERRED | 待流言扩散/过期统计校准（数据值） |
| O-06-13 | 24 个 LifeEvent 首版 P0 范围（建议首版 12 个：marry/have_child/apprentice/migrate/move_out/inherit/start_job/quit_job/promote/convert_faith/befriend/feud） | 16/26/主进程 | NEEDS-MASTER-RULING | →T-17。建议采纳首版 12 个为 P0，其余 12 个列 P1/P2；16 章里程碑/26 章 V4 剧本按此映射 |
| O-06-14 | `DECISIONS-BASELINE §3.2.9` 写 DeathCause 14 变体，枚举块实为 15；请 27 勘误 | 27/主进程 | NEEDS-CHAPTER-FIX | 04 章 §（14 处）统一 14→15；06:154 已写 15；27 台账登记勘误（r2-early X-02） |
| O-06-15 | 统计群体事件「按期望落地为具名」抽样公式与确定性（expand + 事件抽取） | 12/13 | NEEDS-MASTER-RULING | →T-05。随 `expand()` 归 06，由 12 观察者一致性测试（一直观察 vs 从未观察）钉住 |
| O-06-16 | `bench_life_event_10k/bench_mood_2000/bench_health_2000` 未实测 | 13/14 | DEFERRED | 待 M13 整机基准回填 PERF_BUDGET |

### 07 劳动建造与物流（9 条；open 表 §17）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| OQ-07-01 | `JOB_CLAIM` 周期 4（冻结契约）vs R-HL §3.7 周期 1 | 13/12 | CLOSED-BY-R0 | `C-02/SYS-0034`：阶段 4、**周期 4**、IdMod、`BUD-PLAN`（R0 v0.2 冻结）。07 关项；13 FD 表引用 `SYS-0034`（周期 4） |
| OQ-07-02 | `ops` 窗口存档段号：段 11 `jobs_ops` vs BL-C-23 段 26 `ops_receipts` | 12 | CLOSED-BY-R0 | `C-03/SAVE-11`（`ops` 窗口 W=4096/硬顶 65536/按 op 升序）+ **R0-DEC-08**（段 26 作废）。07 改 07:105/1064/1075/1133 并关项（r2-early V-11） |
| OQ-07-03 | 匹配预算 0.10 ms/次、07 合计 0.45 ms/tick 无实测（GAP-P09） | 13/14 | DEFERRED | 待 `bench_match_20x20` + 整机基准；预算数字改引 `C-04/STG-4U/BUD-PLAN`（不另写 0.45） |
| OQ-07-04 | 旗路网切换阈值（workforce>200 或 ≥3 路线）为推断 | 07/13 | DEFERRED | 待大城市搬运工单量原型 |
| OQ-07-05 | 食物腐败速率、容器/气候 `spoil_mult`、`spoil_ticks` 首批数值 | 07/08/04 | DEFERRED | 待 40 tick 经济周期平衡实验 |
| OQ-07-06 | Widelands 船队/航线 `shipping_schedule` 细节未逐行核验 | 07 | DEFERRED | 待 R3 回读 `repos/13-widelands/src/economy/shipping_schedule.cc` |
| OQ-07-07 | 容器 2 层上限是否覆盖箭袋/背包/车厢 | 07/20 | DEFERRED | 待首批物品清单评审（20/内容） |
| OQ-07-08 | 物品双轨 Bulk↔Entity 兑换规则成本与 UI 呈现 | 07/11 | DEFERRED | 待原型 + 11 面板走查 |
| OQ-07-09 | `attempts` 上限 3、TTL 400 tick、60 tick 重复抢占禁制为设计初值 | 07 | DEFERRED | 待长跑故事回归 S1–S3 调参 |

### 08 文明经济与政权（14 条；open 表 §18）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| Q-08-01 | 置信度周期折算：+1/365 → +410 Q12/周期；是否接受一年回满 | 主进程 | CLOSED-BY-R0 | **R0-DEC-05** / `C-02/SYS-0068`：+410 Q12/经济周期（40 tick，10 周期/年回满 4096），参数入 `wb_data` 并计入 `data_hash`。08 关项 |
| Q-08-02 | 信仰结算 owner：08 §4 与 21 章（`FAITH`）边界 | 主进程/21 | CLOSED-BY-R0 | **R0-DEC-06** / `C-02/SYS-006E`：信仰结算 owner＝21 章 `FAITH`（阶段 7、周期 40、IdMod(faith_id)、`BUD-CYC`）；`FaithState` 入段 16D；08 §4 只引用/读结算事实。08:522 删「归 08 §4」 |
| Q-08-03 | `ProminenceCell` 阈值（≥2 政体且 ≥50‰；改写 owner ≥500‰）与内存 <0.1 B/格 | 08 | DEFERRED | 待 1024² 边疆场景实测 |
| Q-08-04 | 首版活跃商品 8 种、`POLL_UNIT_Q12`、朝贡 250‰ 等默认值未实测 | 08 | DEFERRED | 待 M13 基准 + S3/S4 回归；**16 Good 口径已由 M-07-1 冻结**（不含 Potion，8 ext 槽），R2 须统一表述（§3） |
| Q-08-05 | `bench_price_200x8`<0.08 ms、阶段 7 内部 0.40→0.35 ms 切分、`recompute` 0.05 ms | 08 | CLOSED-BY-R0 | 预算口径 `C-04/STG-7`（1024² 常规 0.20/峰值 0.30）已冻结；0.35 作废（r2-early V-06）。08 关项；bench 实测留 DEFERRED |
| Q-08-06 | 省份/城邦联盟/党派/政策为 M12+ 可选；是否进首版主线 | 主进程 | NEEDS-MASTER-RULING | →T-18。建议首版不做（M12+ 可选），重访触发同 BL-C-04/P0-5 |
| Q-08-07 | 文化 `SmoothAcc` 整数化与 Worlds 浮点等价对拍 | 08 | DEFERRED | 待 08 单测 `smooth_acc_equiv` |
| Q-08-08 | `NameBase` 首批仅 2 个（中文/拉丁），是否需更多语系与音变 | 08 | DEFERRED | 待 22/内容批次 |
| Q-08-09 | 出征者计入 `members` 但 `workforce` 不含，影响 06 家庭需求/人头税基数 | 08 | DEFERRED | 待 06/08 联调 + S4 断言 |
| Q-08-10 | 离屏战斗「每轮每方 2 人」近似与逐人路径的统计等价界 | 08 | DEFERRED | 待 `lod_offscreen_equals_onscreen` 扩展 |
| Q-08-11 | `TerritoryChunk` 暖层 1024² +5 MiB / 2048² +20 MiB 并入 PERF_BUDGET §3.1 内存表 | 13 | NEEDS-CHAPTER-FIX | R0 §4.4 已声明「领土 5 B/格仅聚落块」；13 §7 / PB v1.1 `mem_mib` 分项补 `TerritoryChunk`（典型 0，最坏按聚落块估算） |
| Q-08-12 | 信仰 `Favor` 数值范围（-100..100）与 21 章神力修正换算 | 08/21 | DEFERRED | 待 21/08 联调（21 未列入本轮 R1 清单） |
| Q-08-13 | 价格截断泰勒 `x=±1` 误差约 3%；是否 `expm1_lut[2048]` | 08 | DEFERRED | 待 08 实现时误差测试 |
| Q-08-14 | 未实测性能/平衡数字须在 `prototype-results`/`PERF_BUDGET` 产出后升级戳记 | 主进程 | DEFERRED | 台账 v1.2 / PB v1.1 已同步；本章数字待 13 回改后统一升级戳 |

### 09 寻路与空间索引（13 条；open 表 §14）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| O-09-01 | `Wake` owner 冲突：02 登记簿行 51 列 09，07 §1 已定义 `enum Wake` | 主进程/02/07 | NEEDS-CHAPTER-FIX | 07 为 owner（07/09 已会签）；02 登记簿行 51 拆行 `Wake→07`（r2-early X-04）；09 关项、保留 `Wake::Path(Cell)` 触发约定 |
| O-09-02 | `BlockPresence` 内存口径：PB/13 写 96 B/chunk，按 6 层×1024 bit 应为 **768 B/chunk（768 KiB@1024²、3 MiB@2048²）**；CSR 6 层 `starts` 384 KiB | 13 | NEEDS-MASTER-RULING | →T-02。R0 `C-04/MEM-05` 自身写「6 层×1024 bit＝96 B/chunk」算术有误；建议走 R0 变更改数不改行号（768 B/chunk、6 层 CSR 384 KiB@1024²），13/PB 同步 |
| O-09-03 | 派生内存未入账：`AStar` scratch（12/48 MiB）、`Occupancy` 非 Ground 层懒分配、`PartComps`、`RouteCache` | 13/PB | NEEDS-CHAPTER-FIX | 13 §7 / PB v1.1 `mem_mib` 分项补列（标【推算】）；2048² 上限评估随 GAP-P18 |
| O-09-04 | `CACHE_COMPS=1024` 在 2048² 只覆盖单 (profile,layer) 1/4 分区 | 09/13 | DEFERRED | 待 GAP-P10 基准（建议 2048² 用 4096≈9.2 MiB 或字节预算 LRU） |
| O-09-05 | GAP-P10：生产 10/14 代价 Dijkstra 流场建场/32×32 分层未实测；`FLOW_POPS_PER_TICK=16384`、粗搜+细化 ≤0.5 ms 为设计 | 09/13/14 | DEFERRED | 待 `wb_path/benches` 生产版回填（criterion/`wb_headless bench --path-bench`） |
| O-09-06 | GAP-P11/P12：堆选型未定；短距 P50 目标 ≤60（原型 72）；CSR 重建 10k ≤0.3 ms 与零分配未测 | 09/13 | DEFERRED | 待 `wb_path/benches/{astar,spatial}.rs` + `Counting` 分配器 |
| O-09-07 | 调度/预算初值（`PATH_EXPANSIONS_PER_TICK=4096`、`PATH_REQ_ADMIT_PER_TICK=256`、`ASTAR_SHORT_HOP_MAX=48`、命中率 ≥70%）需 M13 实测；GAP-P17 复核同 13 O-13-01 | 13/09 | DEFERRED | 待 `wb_headless bench` 四档×C0/C1/C2；预算口径已由 R0 `§4.2.1` 关闭（见 T-34），实测调参 DEFERRED |
| O-09-08 | 影响图设计（粗格 4/8、i16、DECAY 0.995/tick）低置信；是否入 `world_hash` | 05/09/10/13 | DEFERRED | 首版 `[设计]`：只做打分与 steering、不进寻路代价、不入哈希；待原型调参（P-24） |
| O-09-09 | 个人知识/退避/黑名单入档位置与格式（段 12 `beliefs` 冷页、`(cell,flag,version)`、`KnownFlag`、`RouteKnowledge` 0.5–2 KiB/人） | 05/09/12 | NEEDS-MASTER-RULING | →T-13。建议知识/退避/黑名单元数据入段 12 `beliefs`（owner 05/09），影响未来行为的纯数据入 `world_hash`；05 R1 补同步字段、12 定分页 |
| O-09-10 | `Profile` 数值与内容 schema（`Moves`/`Perception`、`climb_dm/wade_dm/swim_max_dm/clearance/fly_min_alt`、`KnownFlag` 与 `CreatureDef` 对应） | 20、`wb_data`、09 | DEFERRED | 待 20 章 R1 落盘定 schema 与 `validate()`；09 只 owner 结构/默认值（P-06/P-22） |
| O-09-11 | `Reach::Yes→Found` 更名全项目同步；旧 `struct Cell` 残留 | 05/07/12 | NEEDS-CHAPTER-FIX | R2 脚本 `rg "Reach::Yes\|struct Cell"` 各章应为 0；09 已替换，05/07/12 核查 |
| O-09-12 | 前作参数（5–8 步重试、640 格→128、2048/524288/1024 缓存）仅历史参照未回读源码 | 09/13/14 | DEFERRED | 不入验收阈值；如需入台账由 13/14 登记 |
| O-09-13 | 流场/路线/缓存的 `world_hash` 边界：退避/黑名单、`BlockedReason` 是否入哈希 | 12 | NEEDS-MASTER-RULING | →T-13（与 O-09-09 合并）。建议知识/retries/黑名单入档入哈希；流场/缓存索引/`BlockedReason` 派生不入哈希 |

### 10 渲染与像素美术（20 条；open 表 §14）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| Q10-01 | 640×360 主画布 vs 480×270 正式 B8 对照（含集显） | R4 渲染/原型 | DEFERRED | 待正式 B8（≥3 次×60 s，报 host/驱动） |
| Q10-02 | Bevy 内置 `Sprite` B4 已出数不达标；B5 自研 48 B 实例批尚未在 `wb_render` 集成 | R4/原型 | DEFERRED | EV-P23：20k 21.19 ms P95 / 41.9 FPS 1% low；5k 7.78 ms P95；待 R4 在 `wb_render` 实现 48 B 批（单页实体图集+16-bit 基数排序）复测 B5；D-10-07 已改 |
| Q10-03 | render-demo 已入 prototype-results，但 PERF_BUDGET §2.2/§5 与 13 §7 仍写 results 为空；EV-P17…P24 未登记 | 主进程/台账 owner | CLOSED-BY-M | **台账同步（19:26）**：`evidence-ledger` v1.2 §7.2.2 已登记 EV-P17…P24（并扩至 P35）；`PERF_BUDGET` v1.1 已同步；`perf-sync-v02-log.md`。10 关项；13 §7 回改归 §3；残余 B3/B9/B10 完整项留 R4 |
| Q10-04 | 过绘分档（low/medium ≤2.5×、high ≤10×）与可见实体 ≤5,000 需 13 §7 / R0 `C-04/RENDER-04` 同步 | 13/主进程 | NEEDS-MASTER-RULING | →T-04。建议采纳 10 §9.4 分档（2.5×≈800 满尺寸 16×24 精灵；high 仅桌面独显；20k 仅压测）；走 R0 变更给 `RENDER-04` 加注并同步 13 §7 |
| Q10-05 | 四时段色值、季节色偏、点光色/半径/强度未经美术实测 | R4 美术/渲染 | DEFERRED | 待美术评审 + 截图对照（只改参数表） |
| Q10-06 | 跨 GPU/驱动截图容差（暂定 MAD ≤2/255、变化像素 ≤0.5%） | 14/R4 | DEFERRED | 待多机多驱动复测 |
| Q10-07 | Fusion Pixel 12/24 px 字体图集张数/体积/首次加载（B9） | 11/R4 | DEFERRED | 待 B9 实测 + 字形覆盖测试 |
| Q10-08 | 25 种子 §4.2 天气视觉表漏列 `Gale`（13 种） | 25/21 | NEEDS-CHAPTER-FIX | 25 R1 §4.2 已补 `Gale`（r1-ch25 ⑥）；21 章 R2 补 Gale 天气视觉；10 关项 |
| Q10-09 | WebGL2 与「128 点光+4096² 图集+法线」不可同时默认 | 02/13 | DEFERRED | 当前无 Web 发布目标（D-03 原生 Bevy 0.20.1）；若 R4 扩 Web 再单列 low/Web 档 |
| Q10-10 | `*_hd`（32 px/格）高精度素材档是否投入 | 25/M5 | DEFERRED | M5 可行性评估（D-ART-09） |
| Q10-11 | 长影剪影预烘工作量（8 方位×4 长度） | 美术/R4 | DEFERRED | 待工时估算；可先 4 方位×2 长度降级 |
| Q10-12 | `AnimState` 全量枚举与神话状态 tag 最终清单 | 05/25 | DEFERRED | 待 05 §6 / 20 物种表 / 25 §2.2 对齐（20 在飞）；另见 r1-ch25 Q-25-03（`AnimEventKind` 缺 `Death`，10 §6.3 R2 增补或统一 `Hurt`+`Corpse`） |
| Q10-13 | 2D 法线自动生成观感与材质高度表取值（草 0/林+1/石+2/水−1） | R4 美术 | CLOSED-BY-M | **M-03①** / AP-01/ART-14：自动法线为默认、手绘仅崖/山/建筑/巨兽等关键资产；高度表取值留 M5 标定（DEFERRED） |
| Q10-14 | 软件渲染（Minimal 档）是否纳入发布范围 | 02/16 | NEEDS-MASTER-RULING | →T-32。建议不纳入正式发布支持矩阵，仅作无 GPU 兜底（≤5k 可见精灵，EV-P22）与测试基准；发布说明注明 20k 无 GPU 不可玩 |
| Q10-15 | 首批 5 个 WGSL 特效 shader 选哪 5 个（Q-PX-01） | 10/19/21 | DEFERRED | 待 render-demo 增测 GPU 时间与过绘（建议：天气合并 1 pass/火熔岩/水波/雷击/转场） |
| Q10-16 | 烘焙特效准入阈值（>2 MiB/>32 帧/全屏不烘焙）是否采纳 | 25/13 | CLOSED-BY-M | **M-06**：采纳 pixelfx PF-01…PF-24（含 PF-18 准入；全屏天气/核爆大表不入库走 WGSL/小 one-shot 烘焙）；EV-P35 支撑（2.94 GB 不可整库入库）。T0 清单核算留 R4/13 |
| Q10-17 | hit-stop 表现时钟冻结是否影响回放/联机 | 05/15 | CLOSED-BY-M | **M-06**：`FxAct` 仅表现层，hit-stop 不冻结 10 Hz tick；回放由事件时间戳重放。05/15 确认表现层 |
| Q10-18 | 特效 emissive 与单 pass 光照/昼夜接线方式 | 10 | CLOSED-BY-M | **M-06** / PF-01：`albedo+emissive` 双通道进同一 pass（单 pass 光照）；A/B 观感留 R4 DEFERRED |
| Q10-19 | AI 供应商与 `human_edit_ratio ≥50%` 是否可测/合理 | 25/01 | CLOSED-BY-M | **M-06**：总 AI 像素 ≤30%、T0 关键轮廓 0% AI；`tools/artgen`/`tools/artqa`（AP-13…AP-18）；50% 口径被 ≤30% 取代 |
| Q10-20 | 中国《标识办法》（2025-09-01）对纯离线预生成资产的适用性 | 01/法务 | CLOSED-BY-M | **M-06** 已列合规登记口径（人类修改/Steam 申报/《标识办法》）；离线预生成不触发服务提供者义务，残余法务确认 DEFERRED（Q-AP-08） |

### 11 UI 与图标设计规范（13 条；open 表无编号，按行序 11-01…11-13）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| 11-01 | 08 §2C T3 字段名（Treasury/TaxLedger/Stability）与信仰结算 owner（08 §4 或 21） | 08/21/11 | CLOSED-BY-R0 | **R0-DEC-06**：信仰结算 owner=21 `FAITH`；字段名以 08 §2D 为准（08:360 已注 §2C/§2D）；11 全章 §2C→§2D（7 处，X-14）并关 §13-1 |
| 11-02 | `bevy_ui` 0.20.1 具体类型/字段名（`ChildSpawnerCommands`/`TextFont`/`UiAntiAlias`/`ComputedNode`）未实读 | 02/11 | DEFERRED | 待 M0 `cargo doc`/锁定版本（`BEVY-01` 0.20.1）实读回填 §8 |
| 11-03 | 扩展 7 项神力图标 + `nuclear` 是否随首版 M4 交付 | 21/11 | NEEDS-MASTER-RULING | →T-19。建议 E 组 7 项随 21 章 `powers.ron` enabled 条目按 `every_power_has_icon` 强制；`nuclear` 默认 `enabled=false` 不进首版必装图标集；里程碑落点由 21/16 R2 确认 |
| 11-04 | UI ≤1.0 ms、字体图集 ≤4 张、纹理总预算、高分辨率字体图集内存（B9 未跑） | 11/25/13 | DEFERRED | 待 `render-demo` B9 / `wb_headless bench ui`（GAP-P02） |
| 11-05 | 色盲模拟门 CI 判定阈值与 24/16 px 最小特征口径 | 11/25 | DEFERRED | 待 20 样本人工+CVD 试验锁定阈值 |
| 11-06 | 调试控制台/外部控制面（MCP 式）是否纳入愿景与发布面（GAP-12） | 主进程/23/24 | NEEDS-MASTER-RULING | →T-20。建议不纳入玩家发布面；保留为 debug feature/开发者工具（`DIAGNOSTIC`/`SYS-008A`、Command 面、默认关），愿景不提 |
| 11-07 | 资源 5 类/建筑 10 类图标清单为示例，需以 07 资源/建筑表冻结为准 | 07/11 | NEEDS-CHAPTER-FIX | M-07-5 内容名册已落盘（物品 271/建筑 105/配方 87/科技 55/职业 52）；11 §5.4 与 07/20 R2 对照更新清单与 `icon_registry_union_size` |
| 11-08 | 「声索」是否单列为疆域第 4 子模式 | 08/11 | DEFERRED | 待 08 R2 合稿确认；建议不新增每格字段（仅外交/条约派生） |
| 11-09 | 文字缩放 100/125/150% 与字号档固定 12·24/13·16 的冲突 | 11/25 | DEFERRED | 待六视口×字号缩放测试（必要时用 `UiScale`） |
| 11-10 | 六视口测试用逻辑尺寸还是物理尺寸（`UiScale` 0.75–1.25） | 11/14 | DEFERRED | 待 B9/CI 固定 `scale_factor=1`/`UiScale=1.0` + 1.25/1.5 冒烟 |
| 11-11 | 「冲突」调试视图派生指数公式（WarScore/Stability/Hazard 归一 0..63） | 08/11 | DEFERRED | 待原型 fixture 目测 + 数值表评审 |
| 11-12 | `LayerId`/`LayerState` 是否进 `wb_api`（H15 `ui.overlay` 共享） | 02/23/11 | NEEDS-MASTER-RULING | →T-21。建议首版留 `wb_app`/`wb_render`，不进 `wb_api`；若 23 章 Mod UI 钩子 H15 明确需要注册图层，再走 R0 变更增 `TYPE-*` 行 |
| 11-13 | `--play` 输入脚本格式与 14/26 截图回归清单（72 张）合并细节 | 14/26/11 | DEFERRED | 待 14/26 合稿冻结 schema 与基线命名（14 R1 已落盘，26 未） |

### 12 确定性存档与重放（11 条；open 表无编号，按行序 12-01…12-11）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| 12-01 | `WIND/IGNITE/SPAWN/BATTLE/PATH_TIE/RUMOR/CONTENT_GEN` 不在 R0 v0.1 总表；04/05/06/08 旧调用点 | 主进程/R0 | CLOSED-BY-R0 | **R0-DEC-07** / §2.2 `SYS-008B..0094`（WIND 独立 0x008B，不归 WEATHER；BATTLE→COMBAT+WAR）；12:143/149 改引 v0.2 并关 open #1（r2-early V-09） |
| 12-02 | BL-C-26 23–28 段号 vs R0 0–22；`corpses/meals/detritus_pool` 未单列 | 主进程/各 owner | NEEDS-MASTER-RULING | 段号部分 **CLOSED-BY-R0**（R0-DEC-08 / `C-03/SAVE-00..22`、`SAVE-11`）；残余 `corpses/meals/detritus_pool` 归 →T-03（建议 16B 子区 `ecology_state`）；12 按 R0 更新段表并关「段号」侧 |
| 12-03 | 地形 18A 压缩体积/耗时、存档峰值 RSS、读档 ≤3 s 冷启动（GAP-P13） | 12/13 | DEFERRED | 待 GAP-P13；save-bench 实测 1024² 整档 13.13 MiB 超 8 MiB（INBOX `save-bench`），待 zstd 复测 |
| 12-04 | D12-08 活跃块积分与逐步精算是否严格等价；不通过则降级分帧延迟结算 | 04/13 | NEEDS-MASTER-RULING | →T-01。建议 `INTEGRATE`/`SimMode::Integrated` 默认关（P1 只启脏块跳过+分频），仅当 `integrate_equals_stepwise`/D9 严格相等通过才启用；否则保持分帧延迟结算（DeferredSettlement），不引入误差界（r0-v02-verification 残留 P0 RT-04） |
| 12-05 | `world_hash` 在 1024²+2,000 具名耗时（估 1–3 ms） | 12/14 | DEFERRED | 待 `wb_headless bench --hash-every 1`；save-bench 实测 23.2 ms@1024²/20k（全图）待 R3 复测 |
| 12-06 | 生成期 `content_hash` 跨平台一致（Win MSVC vs Linux glibc） | 03/12 | DEFERRED | 待 CI Linux+Windows 双跑生成金值 |
| 12-07 | L3 热点定点化范围（概率/坐标/弹道）与 M13 取舍 | 主进程/13 | NEEDS-MASTER-RULING | →T-22。建议首版 L1 为硬门禁、L2 生成金值双平台对齐；L3 热点定点化范围按 M13 压测后走 R0 变更列出（概率/坐标/弹道）；联机锁步按 L2 内容哈希门控（r0-v02-changes P7） |
| 12-08 | NWRP v1 记录 kind 7（ExternalInput）/kind 6（Keyframe）schema 与 24 录制格式冻结 | 23/24 | DEFERRED | 待 23/24 合稿（r1-ch23/r1-doc-24 已上报格式）；`--llm-replay strict` CI 用例 |
| 12-09 | 旧草案 12 编号存档（`v0-draft12`）金样夹具 | 12 | DEFERRED | 待 GAP-P19；`migrate_all_samples` 覆盖 v0 样本 |
| 12-10 | `wb_save` 依赖边界（不依赖 `wb_sim`）下 `world_hash` 与 `SaveSectionProvider` 落点 | 02/12 | CLOSED-BY-R0 | `C-03/CRATE-10`、`TYPE-18/20`（`SaveSectionProvider`/`world_hash` 归属）已在 R0 v0.2 定界；12/02 在 M0 架构笔记落文并引行号 |
| 12-11 | `Rng` 严格无偏 `below()` 是否加 rejection（当前偏差 <2^-32） | 12 | DEFERRED | 待抽卡/掉落语义评审；必要时改 rejection 并重测向量 |

### 13 性能工程与基准（12 条；open 表 §14）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| O-13-01 | `PB-05` planning 1.00=0.30+0.70 与 2b 0.50 重分配为 R0 冻结；PB §3.3 0.80/0.50 需同步 | 主进程/M13 | CLOSED-BY-R0 | **R0-DEC-09** / `§4.2`/`§4.2.1`：1024² 常规 2.32/峰值 4.00；`STG-4` 0.50/0.80＝4u 0.20/0.30 + 4p 0.30/0.50；PathQueue 1.0 峰值上限、常规 0.20–0.40 摊销；`DEG-01..07`；**R0-OPEN-09** 点名 13 必改（r2-early V-01）。13 章 §2.1/§2.2/D-13-03/O-13-01 按 §3 回改 |
| O-13-02 | 时间轮桶数 1024 vs 4096 | 02/13 | CLOSED-BY-R0 | **R0-DEC-11** / `C-02/WHEEL-01`（L427）：4096 冻结；13:382/386 改 4096、删「可选替代」、关项（V-02） |
| O-13-03 | 默认档是否 P1 先只启用脏块跳过+分频、积分层 P2 过等价测试后启用 | 主进程/13/14 | NEEDS-MASTER-RULING | →T-01。同 12-04 建议；13 §4 与 O-13-03 按裁定改写 |
| O-13-04 | 压力档 200,000 抽象人口是否保留 | 主进程/13 | CLOSED-BY-R0 | `C-04/TIER-04`（L625）：压力档 2048² 具名 ≤20,000、抽象人口 200,000（仅本档显式标注）；C-19/DR-05 已口径化。13 引 TIER-04 并关项 |
| O-13-05 | EV-22 口径：每人 4 字节可变状态 vs 固定 7 字节记录 | R2/前作复核 | DEFERRED | 待回读 `E:/worldbox/src/population.js` 字段定义（同 OQ-15-03） |
| O-13-06 | EV-01 与 EV-02 两套 bench 不一致原因；`scale.jsonl` 缺失（EV-27） | R2 | DEFERRED | 待找到原始文件或同构建复跑并写差异说明 |
| O-13-07 | EV-30 WorldBox 外部数字无出处，已删 | 17/R2 | DEFERRED | 待回读 WorldBox 调研 REPORT 补依据或永久删除 |
| O-13-08 | 渲染预算/过绘/RT 480×270/draw call 初值；`results/` 为空 | 渲染原型/10/25 | NEEDS-CHAPTER-FIX | 13 §7 重写：引 `C-04/RENDER-01..06`、EV-P17…P24（B4 不达标）、10 §9.4 分档（T-04 裁定），删「results 为空」；B3/B9/B10/集显待 R4 |
| O-13-09 | GAP-P01…P20 待实测 | 内核/寻路/渲染/基准/存档 owner | DEFERRED | 按 PERF_BUDGET v1.1 §5 实现对应原型/整机基准；GAP-P17 已关闭，GAP-P01/02/03 等仍开 |
| O-13-10 | 内容档 C2 规则求值成本与 `rules_evaluated_per_tick` 阈值无实测 | 内核/内容 owner | CLOSED-BY-M | **M-01**：13 O-13-10 改 20k 口径（基准 C2 ≥10k、达标线 20k；规则 20k–50k 见 01 §7.1/20 章）；实测阈值留 DEFERRED（GAP-P09） |
| O-13-11 | `wb_save` 无 bincode；压缩耗时/压缩比与 CRC32/xxhash/blake3 校验实测 | 存档 owner | DEFERRED | 待 GAP-P13（save-bench 已测 RLE 1.51×/BLAKE3 23.2 ms 等，zstd 未测） |
| O-13-12 | 可选 `wb_intuition`/I-02 模型若采纳的耗时与预算 | 主进程/05/13 | CLOSED-BY-R0 | **R0-DEC-12** / §3.1.1：I-02 B0 数据权重表、无新 crate；AI 主路径规则/效用；不进每 tick 全量推理。13 关项 |

### 15 经验教训清单（10 条；open 表 §7）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| OQ-15-01 | L37–L40 命名：任务卡/DR-03 版 vs R-PL PL-04 原拟（本章置 L41–L44） | 主进程/16,14 | NEEDS-MASTER-RULING | →T-23。建议采纳任务卡/DR-03 命名：L37 确定性三件套 / L38 显式迁移与内容生成指纹 / L39 事件史持久化与事实叙事分离 / L40 内容加载期校验门禁；R-PL 原四条保留 L41–L44；全局引用与 27 索引同步 |
| OQ-15-02 | §1.2 仍为【复盘记录·待复现】的 5 项（LR-01…LR-05）最小复现 | 00/R1-CH15/R2 | DEFERRED | 待 M0 结束前按五项补证改出处；否则维持标签并在 27 登记 |
| OQ-15-03 | EV-22 备注口径差：4 字节可变状态 vs 固定 7 字节记录 | 13/15 | DEFERRED | 待回读 `population.js`（同 O-13-05） |
| OQ-15-04 | L17–L19「本会话修复」锚点未确认修复后行为；属 strata 旧第二轮代码 | R2/R3 | DEFERRED | 待回读对应提交/diff，否则维持【代码事实·本会话修复】+`[待验证]` |
| OQ-15-05 | §1.1 里程碑高风险表按 16 R1 的 M0–M9/C1–C6/A1–A3/V0–V4 预填，16 定稿后可能微调 | 16/15 | NEEDS-CHAPTER-FIX | 16 R1 已定稿（19:19）；15 对 16 §1.4 复跑 LS-07 并同步表（旧 M0–M14 对照留 fusion-notes） |
| OQ-15-06 | 「SwiftShader 掉帧」「31 draw call 仍掉帧」维持【未找到依据】（EV-24） | R2/17 | DEFERRED | 待检索前作/第三方；找到则新增 EV 行 |
| OQ-15-07 | L45–L104 部分锚点为 `[报告]`/`[摘要级·方向性]` 未回读 | R2/专题 20 owner | DEFERRED | 待 R2 抽检 `[报告]` 锚点并回读源码 |
| OQ-15-08 | 跨章引用一致性：00/14/16 引用的 L 编号是否落到本章现有条目 | 主进程/00,14,16,27 | DEFERRED | 待 R2 脚本抽取 `L\d{2}`/`L-\d{2}` 校验；27 §3 同步 |
| OQ-15-09 | 规则层 `Lxx` 与根因层 `L-xx` 在纯文本/口语中易混 | 27/14 | DEFERRED | 待 27 落盘在术语与 K2 禁混用词对登记；R2 检查误写 |
| OQ-15-10 | EV-17 的 9.1 ms 等前作推算是否需在 15 章保留示例句 | 13/15 | NEEDS-CHAPTER-FIX | 15 仅引原则不复制数值；若 13 需要按 EV-17 带【推算】引用并互引，15 不新增复制 |

### 16 里程碑路线图（12 条；open 表 §10）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| O-16-01 | 二批物种数 120 vs 150 与规则规模口径——已由 M-01 裁决，保留追踪 | 主进程/01,13,20 | CLOSED-BY-M | **M-01**：C0/C1/C2 为容量 40/150/300+；里程碑门槛 40→≥120→300–500；规则 20k–50k、C2≥10k/20k 达标。本章 C1/C2 已按此对齐；R2 核对 13 §1.4 注与 20 批次表后关追踪行 |
| O-16-02 | 三套 demo/剧本编号（16 V0–V4 门、26 V1–V6 剧本、14 EV-DEMO-01…06+OE-01…03）归口与映射 | 主进程/14,26 | NEEDS-MASTER-RULING | →T-08。建议以 16 门禁别名 V0–V4 为蓝图轴，26 章落盘时给 V1–V6→V0–V4 映射表，14 的测试 ID 不改号（16 已按 DEMO_VALIDATION_PLAN §0.2 挂接） |
| O-16-03 | 实现仓库 I0–I6 与 M/C/A/V 映射（game 仅 I0-scaffold `393da1a` + I0-docs，I1+ queued；I4/I5 与 M7/M9 先后） | 主进程 | NEEDS-MASTER-RULING | →T-24。建议采纳 16 §1.6 映射表为权威对照，I 轴（`impl-i*` tag/worktree 分支）与 M/C/A/V 不合并编号；R2 对齐 `impl_tasks.csv` |
| O-16-04 | 工作量估算均为 `[本稿估算，±50%]`，缺实测速率 | R3/主进程 | DEFERRED | 待 R3 用每里程碑实际人周校准并写 `iteration-log` |
| O-16-05 | 经济预演 730 天：`presim_days=730` 在 400 tick/年、`DAY_TICKS=240` 下映射 tick/年；放生成期还是加载期 | 08/13/12 | NEEDS-MASTER-RULING | →T-25。建议 730 天按 2 年=800 tick（20 个经济周期）入 `gen_params.presim_ticks=800`；放在 M6 生成末期或加载期可配置，独立随机流，耗时入冷启动报告，`=0` 对照可运行 |
| O-16-06 | 开局预热 150 周期的 Gaia Maker 语义换算与归属（M1 生成末期 vs M2 气候循环后） | 03/04/13 | NEEDS-MASTER-RULING | →T-25。建议 150 周期按 150 个经济周期=6,000 tick≈15 年，M1 生成末期一次性预热（`spin_up_ticks=6000`，独立随机流，耗时入生成基线）；`=0` 对照可运行 |
| O-16-07 | 新测试族 `T-MILE-01…08` 需在 14/26 登记；`EV-DEMO-01…06`/`OE-01…03` 挂接 V0–V4 归属表 | 14/26 | NEEDS-CHAPTER-FIX | 14 章 R1 已落盘（19:24）：R2 补测试索引；26 章落盘时登记 `T-MILE-*` 并冻结 V 映射表 |
| O-16-08 | V0 需 `dragon` 示范神话与 V0 神力集作为 M9 交付（不提前做 C3/C5 广度） | 主进程/05/21 | NEEDS-MASTER-RULING | →T-26。建议接受：V0b 交付 1 个示范神话 `dragon`（05 §6.2 RON）+ V0 示范神力集，不计入 C3（18 种）/C5（41 神力）广度；若否，改用 V0a 狼版并调整 V0b |
| O-16-09 | `wb_headless bench` 不存在（GATE-09/10/11 待激活）；M0–M6 性能验收只能引原型/设计目标 | 13/主进程 | DEFERRED | 待实现仓库 I1–I4 落地后激活门禁（GAP-P18）；本章 §9 同步更新 |
| O-16-10 | 2048² 基线是否 M1 即建立（PL-13）与 GATE-10/11 待激活的张力；大档/压力档何时硬验收 | 03/13/主进程 | NEEDS-MASTER-RULING | →T-27。建议 M1 建立 2048² 基线并如实标差距（`[待实测]`，不判失败）；硬验收在 V3；默认验收档 1024² |
| O-16-11 | 旧 16 M12「议案 479/480/720 试验」等前作对照缺最小复现 | 14/15 | DEFERRED | 待 R3 按 15 章复盘记录最小复现清单补锚或删除（不进验收阈值） |
| O-16-12 | C-27 并行上限若 00 §6 最终不等于「实现期 ≤3」 | 主进程/00 | DEFERRED | 待 00 §6 定稿后 R2 同步（改数值不改结构） |

### 17 参考资料与学习清单（10 条；open 表 §11）

| 编号 | 摘要（简） | owner | 判定 | 依据 / 修法·建议 |
|---|---|---|---|---|
| Q-17-01 | 00 §3 文档地图 17 行改「三层学习索引（17 §1–§7）」 | 00 owner | DEFERRED | 待 00 R4 一致性检查（本章 §1.4 已给建议文本） |
| Q-17-02 | 18 启动提示词 R4 重写引用本章 §6.3/§5，删旧「最多 3 个子进程」 | 18 owner/主进程 | DEFERRED | 待 18 R4 重写 |
| Q-17-03 | 27 章登记 D-17-01…08 与 ID 族（R-xx/X-xx/E-xx/T/V/EXT-xx）并映射术语表 | 27 owner | DEFERRED | 待 27 落盘 |
| Q-17-04 | 许可红线：CC-BY-SA/GPL 是否只学设计不入主线；无 LICENSE 项目是否仅阅读引用；AI 素材入仓比例 | 主进程/25 owner | NEEDS-MASTER-RULING | →T-28。建议采纳 17 §6.4 红线：GPL/CC-BY-SA 仅学设计不入主线；无 LICENSE 仅阅读/引用不拷贝；AI 直接像素 ≤30%、T0 关键轮廓 0%（M-06）；写入 §6.4 与 25 章 |
| Q-17-05 | `manifest.json` 中 13-widelands/20-powder-toy/23-thrive `deep.ok=false`（essenceCount=0）是否影响证据等级 | 主进程/证据台账 | NEEDS-MASTER-RULING | →T-29。建议不影响证据等级（报告完整、ESSENCE 为空仅计数口径）；manifest 加表注说明即可 |
| Q-17-06 | 旧稿「未核对」外部链接约 16 条本轮未联网复核 | 后续联网子进程 | DEFERRED | 按 §7.2 逐条升级；升级前保持「未核对」 |
| Q-17-07 | `volumes.json` 04–07 仍 `dispatched`；`volumes/EXTRA_INDEX.md` 仅登记 05 与 8 篇 Note | 主进程/分册 owner | NEEDS-CHAPTER-FIX | 主进程更新 `volumes.json` 与 `volumes/EXTRA_INDEX.md` 登记（17 §3.2 已注「文件已落盘」） |
| Q-17-08 | I-03 无 `verdict.md`、`IDEAS_REGISTRY.md` 仍 open | 主进程/IDEAS LAB | CLOSED-BY-R0 | **R0-DEC-04**：I-03 B 分阶段 adopted（P0/P1/P2，P3 后置）；主进程补记 `IDEAS_REGISTRY.md`/verdict；17 §3.4/§6.1.4 同步（r2-early V-18） |
| Q-17-09 | `render-demo/results/` 与 `script-bench/results/` 为空、pixelfx 非蓝图层实测；17 不引用其数字 | 13/14/25 | CLOSED-BY-M | **台账同步（19:26）**：`evidence-ledger` v1.2 已登记 EV-P17…P35（含 render-demo/script-bench/pixelfx）；17 §2.4 更新「已登记、`[原型未迁移]`」并关项 |
| Q-17-10 | 难度/精读指数为人工判读，是否需为排序/选型给权重 | 主进程 | DEFERRED | 维持只作阅读建议，不用于验收；如需另立口径写 27 |

---

## §2 跨章重复项归并（T-01…T-40；含主进程建议裁决）

### 2.1 需主进程裁决/补留痕的主题（T-01…T-32；覆盖 41 条 NEEDS-MASTER-RULING）

| T-ID | 主题 | 涉及章·条目 | 主进程建议裁决（1–2 句） | 优先级 |
|---|---|---|---|---:|
| T-01 | 积分层（`INTEGRATE`/`SimMode::Integrated`）默认关与严格等价 | 12-04、13-03；04-07/06-08 关联；r0-v02-verification 残留 P0 RT-04 | 默认档 P1 只启用「脏块跳过 + 分频」，`INTEGRATE` 默认关；仅当 `integrate_equals_stepwise`（D9）严格逐字节相等通过才启用，否则保持分帧延迟结算（DeferredSettlement），**不引入误差界**。12 §4/§14、13 §4/§14、04 同步改写，并在 `CONFLICT_ADJUDICATION §F` 补 RT-04 落痕 | 高 |
| T-02 | `BlockPresence` 内存口径：R0 `C-04/MEM-05` 96 B/chunk 算术错 | 09-02；13 §7、PB v1.1、R0 C-04/MEM-05 | 6 层×1024 bit＝**768 B/chunk**（1024² 768 KiB、2048² 3 MiB），CSR 6 层 `starts` 384 KiB@1024²；走 R0 变更流程改数不改行号，13 §7/PB `mem_mib` 同步 | 高 |
| T-03 | `Ledger`/`corpses`/`meals`/`detritus_pool` 存档子区归属（R0-OPEN-10） | 04-09、12-02（残余）、CH-12 open 5、r0-v02-changes P1 | `Burns` 按 `C-01/W-04` 稀疏入档不变；`Ledger`/`corpses`/`meals`/`detritus_pool` 入 `C-03/SAVE-16` 16B 子区 `ecology_state`（稀疏，入 `world_hash`），不改段号只加子区；12 章登记、04 引行号 | 高 |
| T-04 | 过绘分档与可见实体上限（`RENDER-04`） | 10-04；13 O-13-08、`C-04/RENDER-04`、PB §3.4 | 采纳 10 §9.4 分档：low/medium 过绘 ≤2.5×、high（仅桌面独显）≤10×；起步可见实体 ≤5,000 保留，20k 仅作 B4/B5 压测；走 R0 变更给 `RENDER-04` 加注并同步 13 §7 | 高 |
| T-05 | `GroupAgent` 归属、`expand()` 与统计群体事件抽样 | 01-07、06-07、06-15；r2-early X-18 | `GroupAgent` 与 `expand(seed, group_id, tick)` **owner=06**（默认档 20,000 统计群体）；02 附录 A 登记类型，08/12/13 只读引用；「按期望落地具名」抽样由 06 给公式、12 观察者一致性测试（一直观察 vs 从未观察）钉住 | 高 |
| T-06 | 06 扩展组件/`NameRecord` 存档段与 `world_hash` | 06-05、06-11（残余） | `Persona/SkillSet/MoodState/MemorySlots/HealthState` 入段 7 `roster` 分页热列；`RelGraph/RelEdge` 入段 8 `kin_edges`；`NameRecord.meaning_id/taken` 与冷页入段 7 冷页或段 22 命名子区（由 12 择一并登记）；全部模拟相关字段入 `world_hash`，8 MiB 体积实测随 GAP-P13 | 高 |
| T-07 | 货币入主线与 T3 财政落点 | 01-05；D-05、redteam D-05 备注 | T3 税—国库—稳定度按 D-05 入主线（owner 08 `TAX`/`SYS-0071`，`C-02` v0.2 已冻结周期 40）；`Coin` 仅作 T2 普通商品，铸币/汇率/货币工资不进主线；01 X5 改写并关项 | 中 |
| T-08 | demo/里程碑编号三套归口 | 01-01、16-02；26 V1–V6、14 EV-DEMO | 以 16 R1 的 `M0–M9/C1–C6/A1–A3/V0–V4` 为唯一蓝图轴（01 §8.2 已一致）；26 章落盘时给 V1–V6→V0–V4 别名映射表，14 的 `EV-DEMO-01…06`/`OE-01…03` 测试 ID 不改号；01/16/14/26 互引 | 中 |
| T-09 | 生物位移「格/tick」与 A-03 尺度换算 | 05-03 | A-03 `p=v/40` 仅约束环境扩散/概率门（`WATER`/`FIRE`/`ELEM` 等）；具名实体位移按逻辑格/tick 的 3 档步速（`MOVE`），不入 04 扩散换算表；04/05/09 各加一句口径分界 | 中 |
| T-10 | 3 风带 vs 单风向（P1） | 03-08、04-05 | v1 保持单一 `wind.dir`（默认 West）；3 风带（`wind_belt_mode=1`）列 P1 重访，不阻塞 `SYS-008B WIND`（周期 8）落地 | 中 |
| T-11 | `lapse_c_per_m=0.35` 与压缩高程量程 | 04-04；03-09 关联 | `lapse` 保持 `climate.ron` 可配参数（0.35 °C/100 m 为压缩高程标定值，标[设计]）；高程量程以 03 的 `i16`/`elev_range_dm` 协议为准（03-09 由 03/04 统一）；验收以 T-ECO-02「雪线在最高峰 60–80%」为准，不改量程 | 中 |
| T-12 | 18D 子区名与入档/哈希：`OreVein` 侧表、`WorldHeader`、`pending_hydro` | 03-16、03-17 | `C-03/SAVE-18` 18D 增子区 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` **不入档**，读档由 `edit_log` 重建 `rehydro`（固定工作量分帧）；12 章定名并登记 | 中 |
| T-13 | 个人知识/退避/黑名单入档与哈希边界 | 09-09、09-13 | 影响未来行为的纯数据（`KnownGrid` 三元组/`(cell,flag,version)`、retries、黑名单、`RouteKnowledge`）入段 12 `beliefs` 冷页（owner 05/09）并入 `world_hash`；派生缓存/流场/`BlockedReason` 索引不入哈希；12 定分页格式，05 补同步字段 | 中 |
| T-14 | 可选水力侵蚀是否 M6 开启 | 03-07 | 首版不开（默认 `erosion=none`），保留参数/预算与重访触发；开启须升 `GEN_VERSION` 并重录生成金值 | 低 |
| T-15 | 手工块蓝图 DSL（`BlockMapSpec`）归属 | 03-14 | 归 11 编辑器/工具规格（与 18 重写对接），03 只 owner 数据结构与导入校验；不另立章 | 低 |
| T-16 | 智慧种族（精灵/矮人/兽人/地精）归属 | 05-04 | sapient 种族复用 06 `Person`（个体/家庭/聚落/人生事件），05 只保留 `sapience` 标签与神话状态机；地精走 06/08/20 内容；20 章 `CreatureDef.sapience` 对齐 | 低 |
| T-17 | 24 个 `LifeEvent` 首版 P0 范围 | 06-13 | 采纳首版 12 个为 P0：marry/have_child/apprentice/migrate/move_out/inherit/start_job/quit_job/promote/convert_faith/befriend/feud；其余 12 个列 P1/P2；16 章里程碑与 26 章 V4 剧本按此映射 | 低 |
| T-18 | 省份/城邦联盟/党派/政策是否首版主线 | 08-06 | 首版不做，列 M12+ 可选；重访触发同 BL-C-04/P0-5 | 低 |
| T-19 | 扩展 7 项神力图标 + `nuclear` 首版交付 | 11-03；01-10 关联 | E 组 7 项（bless/curse/consecrate/relic_grant/ruin_relic/doom/combo）随 21 章 `powers.ron` 的 `enabled=true` 条目按 `every_power_has_icon` 强制；`nuclear` 默认 `enabled=false`，不进首版必装图标集；里程碑落点由 21/16 R2 确认 | 低 |
| T-20 | GAP-12 调试控制台/外部控制面是否进愿景 | 11-06 | 不纳入玩家发布面；保留为 debug feature/开发者工具（`DIAGNOSTIC`/`SYS-008A`、Command 面、默认关），愿景与 01 MUST 不提 | 低 |
| T-21 | `LayerId`/`LayerState` 是否进 `wb_api` | 11-12 | 首版留 `wb_app`/`wb_render`，不进 `wb_api`；若 23 章 Mod UI 钩子 H15 明确需要注册图层，再走 R0 变更增 `TYPE-*` 行 | 低 |
| T-22 | L3 热点定点化范围 | 12-07；r0-v02-changes P7 | 首版 L1 为硬门禁、L2 生成金值双平台对齐；L3 热点定点化（概率/坐标/弹道）按 M13 压测后走 R0 变更列出；联机锁步按 L2 内容哈希门控，不把 L3 写进首版验收 | 中 |
| T-23 | L37–L40 命名 | 15-01 | 采纳任务卡/DR-03 命名：L37 确定性三件套 / L38 显式迁移与内容生成指纹 / L39 事件史持久化与事实叙事分离 / L40 内容加载期校验门禁；R-PL 原四条保留 L41–L44；全局引用/27 索引同步 | 低 |
| T-24 | 实现仓库 I0–I6 ↔ M/C/A/V 映射 | 16-03 | 采纳 16 §1.6 映射表为权威对照；I 轴（`impl-i*` tag/worktree 分支）与 M/C/A/V 不合并编号；R2 对齐 `impl_tasks.csv` | 低 |
| T-25 | 730 天经济预演 / 150 周期预热换算与归属 | 16-05、16-06；03/04/08/12/13 | `presim_days=730` 按 2 年＝800 tick（20 个经济周期）入 `gen_params.presim_ticks`；`spin_up_cycles=150` 按 150 经济周期＝6,000 tick≈15 年，M1 生成末期预热（`spin_up_ticks=6000`）；均独立随机流、耗时入冷启动/生成报告、`=0` 对照可运行；生成末期或加载期可配置 | 中 |
| T-26 | V0 示范神话 `dragon` + V0 神力集作为 M9 交付 | 16-08；05/21 | 接受：V0b 交付 1 个示范神话 `dragon`（05 §6.2 RON）与 V0 示范神力集，不计入 C3（18 种）/C5（41 神力）广度；若否决则 V0b 改 V0a 狼版并调整定义 | 中 |
| T-27 | 2048² 基线 M1 建立 vs GATE-10/11 待激活 | 16-10；03/13 | M1 建立 2048² 基线并如实标差距（`[待实测]`，不判失败，PL-13）；硬验收在 V3；默认验收档 1024²；GATE-10/11 随 `wb_headless bench` 激活 | 中 |
| T-28 | 许可红线（GPL/CC-BY-SA；无 LICENSE；AI 素材比例） | 17-04 | 采纳 17 §6.4 红线：GPL/CC-BY-SA 仅学设计不入主线；无 LICENSE 项目仅阅读/引用不拷贝；AI 直接像素 ≤30%、T0 关键轮廓 0%（M-06）；写入 17 §6.4 与 25 章 | 中 |
| T-29 | manifest `deep.ok=false` 是否影响证据等级 | 17-05 | 不影响证据等级（报告完整、ESSENCE 为空仅计数口径）；在 17 §2.1 表注与 `manifest.json` 备注说明，不降级引用 | 低 |
| T-30 | X8 联机/Mod/LLM 层级（是否升主线） | 01-08 | 维持 SHOULD/可选：联机 P2 主机排序确定性合作锁步为可选扩展（D-04）；Mod 数据驱动（RON 覆盖 + H01–H19）按 I-01/I-03 进主线；LLM 叙述层默认关可选；不改 01 MUST、不改 R0 | 中 |
| T-31 | `R-01…R-25` 测试族在 14/26 收口时是否保留 | 01-11 | 保留 `R-*` 族编号；26 章用例总索引登记 R-01…R-25 与 `T-*` 映射，不改号、不并入 T 族 | 低 |
| T-32 | 软件渲染（Minimal 档）是否纳入发布支持矩阵 | 10-14 | 不纳入正式发布支持矩阵；仅作无 GPU 兜底（可见 ≤5k 精灵，EV-P22，`[原型未迁移]`）与测试基准；发布说明注明「20k 无 GPU 不可玩」 | 低 |

### 2.2 已由 R0 v0.2 / M 裁决关闭但被多章重复上报的簇（T-33…T-40）

> 供 owner 一次性关项；**其中多章正文仍残留旧口径，必须按 §3 回改**（r2-early-review V-01…V-18 已详列行号）。

| T-ID | 跨章重复问题 | 涉及章·条目（含正文残留） | 状态与权威 | 关项动作 |
|---|---|---|---|---|
| T-33 | 时间轮 1024 vs 4096 桶 | 02-09；13-02（13:382/386/784/857 仍 1024）；16 已对齐 4096 | **CLOSED-BY-R0**：`C-02/WHEEL-01`（L427）、**R0-DEC-11** | 13 改 `WHEEL_BUCKETS=4096`＋引 WHEEL-01、删「可选替代」、关 O-13-02；02 关 O-02-09；13 D-13-04 同步 |
| T-34 | 预算 GAP-P17 / PathQueue / planning 1.00 vs 0.80 / 2b 0.50 | 01-06、02-10、05-01、09 O-09-07/D-09-05/MUST-09-11（09:11/41/766/1044/1120/1149/1190）、13-01（13:99–120/783/856）、13-08；06:816–820、07:1018 `BUD-CYC 0.35`、08:1276/1353 `0.35` | **CLOSED-BY-R0**：`C-04/§4.2`（常规 2.32/峰值 4.00）、`§4.2.1`（0.80＝4u 0.30+4p 0.50；PathQueue 1.0 峰值上限/常规 0.20–0.40 摊销）、`§4.2.3 DEG-01..07`、`STG-*`/`BUD-*`/`GATE-08`；**R0-DEC-09**；**R0-OPEN-09** 点名 13/09 必改 | 13 主表换两列并重写 §2.2/D-13-03/O-13-01；09 改「典型 0.70」→常规摊销 0.20–0.40、峰值子预算 0.50、1.0 峰值上限/硬守卫、D-09-05 改服从 R0；05/06/07/08 预算表逐格引 `〔R0:C-04/STG-*〕`；01/02 关项 |
| T-35 | 存档段 0–22 vs 23–28 / 段 26 `ops_receipts` | 07-02（07:105/1064/1075/1133 仍段 26）；12-02 段号侧；17:584 仍「ops 段 26」；04-09 的 `Burns` 侧已闭 | **CLOSED-BY-R0**：`C-03/SAVE-00..22`、`SAVE-11`（`ops` 窗口 W=4096/硬顶 65536）、**R0-DEC-08**（BL-C-26 23–28 与 BL-C-23 段 26 作废） | 07/17/12 删「段 26」改段 11 `jobs_ops`；07 关 OQ-07-02；12 关 open #2 段号侧；残余 `corpses` 子区见 T-03 |
| T-36 | 内容规模 C0/C1/C2、规则条数 10k vs 20k–50k、二批 120 vs 150 | 01-02/03、05-02/06、13-10（13:66–70/865 仍 10,000+）、16-01；05 Q-05-01 的 `M=50k` 张力；15 全章未提 | **CLOSED-BY-M**：**M-01**（C0/C1/C2=档位容量 40/150/300+；门槛 40→≥120→300–500；规则 20k–50k 可求值、C2 至少 10k、最终 20k 达标；13 §1.4 加注「X 系列门槛见 01 §7.1 / 20 章」） | 13 §1.4 加注、O-13-10 改 20k 口径；01 关 OQ-01-02/03；05/16 关项；15 补 1 行内容规模教训（r2-early V-13） |
| T-37 | SystemId 缺失/旧名（WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM/**RELATION/MOOD/REPRO**） | 02-16（02:446–513 缺 10 行、保留区仍 0x008B–0x008F）；03-12；06-04（06:836/1124/1233 旧十进制、MOOD 周期 40、hash 错峰）；12-01（12:143/149/716）；13 §5.1 FD 表缺 FD-64…FD-73；05/08 引用 | **CLOSED-BY-R0**：§2.2 总表 74 行（**盘上已确含 `SYS-0092 RELATION` L264、`SYS-0093 MOOD` 周期 8 L265、`SYS-0094 REPRO` L266**；别名表 L286–288；L269 合计 74 行）、§2.2.1/§2.2.2、`C-02/WHEEL-01`、**R0-DEC-07**；`BATTLE→COMBAT+WAR` | 02 §5.4 补 10 行、保留区 0x0095–0x009F、关 O-02-16；13 补 10 行 FD 与必守周期（wind=8/rumor=10/ignite=40/doom=40/relation=40/mood=8/repro=40）、FD-03 标「保留未启用」；06 改引 `〔R0:C-02/SYS-0073/0083/008C/008F/0092/0093/0094〕`、**MOOD 40→8**、错峰服从 `Stagger::IdMod`/`due()`（若坚持 hash 须改 R0 §2.3）、关 O-06-04；03/12 关项（r2-early V-04/V-05/V-08/X-12/X-13） |
| T-38 | 群系语义（后者覆盖 / priority 升序 / `rocky_wasteland` priority=0 置首 / 26=16 陆+10 水冰湿） | 03-01、04-01、01-09；04 §10.2 示例仍 `Biome(id:"meadow", priority:0)` | **CLOSED-BY-M**：**M-02** / D-07（03 §4.10 已改：`BiomeId=priority/10`、`rocky_wasteland` priority=0 兜底、不 break、可达性/唯一 priority/遮蔽报告） | 04 §2.6 关 open #1、删 D-04-01 反对意见；04 §10.2 示例改 `rocky_wasteland` priority=0、`meadow` priority=10 并补 `biome.ron` 条目；03 关 Q-03-01；01 关 OQ-01-09 |
| T-39 | 信仰结算 owner=21 `FAITH`；置信度 +410 Q12/周期；08 §2C→§2D | 08-01/02（08:522 仍「归 08 §4」）；11-01（11 全章 §2C 7 处） | **CLOSED-BY-R0**：**R0-DEC-05**（`SYS-0068`）、**R0-DEC-06**（`SYS-006E`，16D `faith_myth` 子区） | 08 关 Q-08-01/02、删自相矛盾措辞；11 关 §13-1、§2C→§2D；08 采 §2D 字段名 |
| T-40 | crate/脚本/Bevy/数据口径（`wb_script`、`wb_data`、I-02/I-03、Bevy） | 02-01/02/03/04/05/06/13/14；05-11；13-12；17-08；02:77/84/85/87/98/101/104/693/750/816 仍 `wb_script` active | **CLOSED-BY-R0**：**R0-DEC-01/02/03/04/12**；`C-03/CRATE-06`（保留名不创建、active 13+reserved 1）、`BEVY-01`（0.20.1）、`CRATE-03`（`wb_data` 不改名）、§3.1.1（I-01/I-02/I-03） | 02 改 CRATE-06/依赖图/feature/门禁/计数并关 O-02-06 等；05/13/17 关项；02 补 TYPE-23..34 与 06 稀疏组件登记（r2-early V-03/V-18） |

**其余跨章重复（非裁决类，已并入各章或 §3）**：① `Ledger` 同名/列数（02 11 列 vs 04 13 列；07 `&Ledger`→`&MaterialLedger`）→ X-01/X-11，NEEDS-CHAPTER-FIX（02/07）；② `DeathCause` 14 vs 15 → X-02（04 改 15，27 勘误）；③ `Wake` owner → O-09-01（02 行 51→07）；④ 保管 `Receipt` 字段 → X-05（02 引 07 §1.2）；⑤ 需求列 4 vs 5 → X-06（02 改 `[u16;4]`）；⑥ `health` Q12 → X-07（08 `>2048`、07 `−0.1` 改 Q12）；⑦ `HealthState` 名 → X-08（08 引 06）；⑧ `SimMode` 名 → X-09（统一引 `C-03/SAVE-10`）；⑨ 槽位填洞 vs 延迟压实 → X-10（13 §6.2 改延迟压实）；⑩ `freq.ron` 文件名 → X-15（02/12 改）；⑪ 06 Event 字段 22 对齐 → O-06-06（DEFERRED 待 22）；⑫ 04 `WIND` 行与 `stream()` → V-10/V-16；均见 r2-early-review 与 §3。

---

## §3 R2 必改章清单（每章按 R0 v0.2 / M / QA 的已知回改点）

> 与 `synthesis/qa/r2-early-review.md` V-01…V-18 / X-01…X-18 / N-01…N-10 交叉引用、不重复展开；10 与 16 两章 r2-early 未覆盖，单列核对结果。

| 章 | 必改点（按优先级） |
|---|---|
| **13 性能工程与基准** | **P0** ① 预算主表（13:99–120）换 R0 `C-04/STG-*` 两列：1024² 常规 2.32/峰值 4.00；2A 0.30/0.60、2B 0.25/0.50、STG-2 0.55/1.10、感知 0.40/0.70、规划 0.50/0.80（4u 0.20/0.30＋4p 0.30/0.50）、裁决 0.15/0.25、移动 0.25/0.40、周期 0.20/0.30、事件 0.10/0.15、PUB 0.15/0.25；② §2.2 GAP-P17 段重写（0.80=0.30+0.50、PathQueue 1.0 峰值上限/硬守卫、常规摊销 0.20–0.40、>0.40/0.50 节流、>1.0 熔断）；③ 13:783 D-13-03「被否 A」与 13:118「不得再写 0.50」改为服从 R0 v0.2 §4.2.1；O-13-01 改「已按 R0 v0.2 冻结，M13 复核」；13:120 0.35→0.30；**P0** ④ 时间轮 `WHEEL_BUCKETS=4096`（13:382/386/784）、删「可选替代」、关 O-13-02；**P0** ⑤ §5.1 补 FD-64…FD-73（10 个新系统：阶段/周期/错峰/预算键/owner 照 R0 §2.2）、必守周期补 wind=8/rumor=10/ignite=40/doom=40/relation=40/mood=8/repro=40；FD-03 标「保留键，当前未启用」；⑥ §1.4 加 M-01 注（「X 系列门槛见 01 §7.1 / 20 章」，O-13-10 改 20k 口径）；⑦ §7 补 M-03③ 三档纹理表（low ≤16/medium ≤64/high ≤128 MiB）并引 10/25；⑧ §7 重写：删「results 为空」，引 EV-P17…P24（B4 不达标）、10 §9.4 过绘分档（待 T-04 裁决）；内存 `mem_mib` 补 `TerritoryChunk` 5 B/格、`AStar` scratch、`Occupancy`、`PartComps`、`RouteCache`、`BlockPresence` 768 B/chunk（T-02）；⑨ O-13-04 关（TIER-04）、O-13-10 关（M-01）、O-13-12 关（R0-DEC-12）；⑩ 13 章旧预算数字全清（r2-early V-01/V-02/V-05/V-06/V-13/V-14/N-01/N-03/N-10） |
| **02 技术栈与架构** | **P0** ① `wb_script` 改「保留名，不创建」（CRATE-06 行、依赖图边、两处 feature、门禁、计数「13 active＋1 reserved＝14 编号」），O-02-06 关；② §5.4 SystemId 表补 10 行（0x008B–0x0094 常量/十六进制/行号/阶段/周期/owner 照抄 R0 §2.2）、保留区改 0x0095–0x009F、O-02-16 关；**P1** ③ X-01 `Ledger` 13 列；X-03 补 TYPE-23…34 与 06 稀疏组件（Persona/SkillSet/RelGraph/MoodState/MemorySlots/HealthState/CompactArchive/GroupAgent，待 T-05/T-06 定 owner）；X-04 行 51 拆 `Wake→07`；X-05 区分保管 `Receipt{op,lot,accepted,blocked,wake}` 与 `wb_api::Receipt`；X-06 `need:[u16;4]`；X-15 `frequencies.ron`→`freq.ron`（8 处）；V-07「9 个固定阶段」→「8 阶段＋Publish」；④ 关 O-02-01/02/03/04/05/06/09/10/13/14/16；O-02-08 改引 EV-P17…P24 与 B4 结论；⑤ 补 `〔R0:…〕` 引用语法（§5.1/§5.2 必引行，V-12） |
| **01 需求与约束** | ① 补 `〔R0:〕` 引用（V-12）；② 关 OQ-01-02/03（M-01）、OQ-01-06（C-04/STG-2A/2B）、OQ-01-09（M-02）；③ V-15：01:143「2D 法线光照（手绘高度→法线）」→「自动法线为默认，关键资产手绘高度」（M-03①）；④ OQ-01-12 回填 25 §1.3 的 M-01…M-28 阈值表（引 25，不复制）；⑤ 按 T-08/T-07/T-05/T-30/T-31 裁决改写 OQ-01-01/05/07/08/11 |
| **03 世界生成与地形** | ① 3 处失效锚点路径补全（L824/861/973，缺 `src/model/society/`、`sote/game/climate/` 目录前缀）；② V-10：03:87 改引 `〔R0:C-02/SYS-008B〕`、关 Q-03-12；③ Q-03-13 `Chunk.mode` 统一引 `C-03/SAVE-10` 主写法（X-09）；④ Q-03-09 与 04 统一高程量程；Q-03-16/17 随 T-12；⑤ Q-03-01 已由 M-02 关闭→关项（r2-early V-10/V-12） |
| **04 气候与生态** | ① V-10/X-16：§1.1 系统表补 `WIND` 0x008B 行；04:172 改 `stream(seed, WIND, bx, by, tick>>7, SALT_WIND_WOBBLE)`；② X-02：`DeathCause` 14→15 全章（04:330/1197/1210/1229/1270/1297 等）；③ 关 open #1（M-02）并删 D-04-01 反对意见；§10.2 示例 `meadow priority:0` → `rocky_wasteland priority:0` 兜底 + `meadow priority:10`，`biome.ron` 补 `rocky_wasteland`（T-38）；④ 关 open #7（Auto-Evo 默认关/16E）、#8（aux 预留）、#12 会签（`air_temp_c` 只读合成）；⑤ §1.1 补历法口径注（季=100；月=40 仅账期月、不与季嵌套；日=240 仅昼夜相位；引 CONTENT_WORLD_LORE §5.1/06/22）；⑥ N-09：04:1319 补「常规 0.30/峰值 0.60」；⑦ Q-03-03/04/06…等 DEFERRED 保留并标 owner |
| **05 生物与神话 AI** | ① V-07：05:11/221「九阶段循环」→「八阶段循环（+Publish 子步）」；② V-06：§9.1 表 7 行、§9.3、§9.5 旧预算改 R0 v0.2 两列（感知 0.40/0.70、规划 0.50/0.80、路径 0.30 摊销/0.50 峰值、移动 0.25/0.40、周期 0.20/0.30），验收「阶段 3 ≤0.70、阶段 4 ≤0.80」；③ 关 Q-05-01/02/06/07/11（R0/M-01）；④ Q-05-03 随 T-09、Q-05-04 随 T-16 |
| **06 人类个体与家庭** | ① V-08：旧十进制 SystemId → 引 `〔R0:C-02/SYS-0073/0083/008C/008F/0092/0093/0094〕`；关 O-06-04；② X-13：MOOD 周期 40→**8**（§4.4/§8 表；健康/体温/疾病如保留 40 须单列或复用，不占 `SYS-0093`）；X-12：错峰 `hash(...)%period` → `Stagger::IdMod`/`due()`（服从 R0 §2.3，否则走 R0 变更）；③ V-06：§4.5 表 6 行 + §8 预算口径改引 `C-04/STG-*` 常规/峰值；④ 关 O-06-09（M-07-4 口粮锚）；⑤ O-06-11 回填 CONTENT_WORLD_LORE 字段并交 12/22（T-06）；⑥ 补 `〔R0:〕` 引用（§5.2 必引行，V-12）；⑦ 06 §4.5「1 月=40 tick」口径对齐 CONTENT_WORLD_LORE §5.1（账期月）；⑧ O-06-14 仅留 27 勘误动作 |
| **07 劳动建造与物流** | ① V-11：07:105/1064/1075/1133 删「段 26」改「段 11 `jobs_ops`」，D-07-05 改「并入段 11」，关 OQ-07-02；② 关 OQ-07-01（`SYS-0034` 周期 4）；③ X-11：07:889 `&Ledger`→`&MaterialLedger`；④ X-07：07:616 `health` 每步 −0.1 改 Q12 整数（−410/步或注显示值）；⑤ V-06：07:1018 `BUD-CYC 0.35`→引 `C-04/STG-7`（0.20/0.30）；⑥ 补 `〔R0:〕` 引用（§5.2 必引行）；⑦ 失效锚点 L1044 补 `Assets/Scripts/Models/Job/` 前缀；⑧ M-07-1：`butcher.tool_req="knife"` 映射 `flint_knife`（07/20 注）；M-07-5 物品/建筑/配方/职业名册（271/105/87/55/52）对照 |
| **08 文明经济与政权** | **P0（M-07 新裁决）** ① **M-07-2**：08 §3 `learn_tick`（08:409）改为 **40 tick 经济周期结算**（或点数 ÷40），不得逐 tick 累加；**M-07-1**：`GoodMap` 16 槽固定核心商品**不含 `Potion`**（Grain/Flour/Bread/Meat/Fish/Hide/Wood/Plank/Stone/Ore/Ingot/Tool/Weapon/Cloth/Coin/Luxury），药水/种子/麦酒等走 8 个 ext 槽，与 09 统一表述；**M-07-4** 口粮锚（1 农夫≈养 5–6 人）；**M-07-5** 名册数一致性；**P1** ② X-07：08:853 `health>50`→`>2048`（Q12 50%）；X-08：08:884 `Health{…}`→引 06 §3.3 `HealthState`；X-17：08:522 删「归 08 §4」自相矛盾，明确信仰结算 owner=21 `FAITH`（R0-DEC-06），08 §4 仅传播/统计；③ V-06：08:1276/1353 阶段 7 0.35→引 `C-04/STG-7`；④ 关 Q-08-01（R0-DEC-05）、Q-08-02（R0-DEC-06）、Q-08-05（C-04/STG-7）；⑤ 9 处失效锚点（L150/353/356/379/384/467/540/556/647）与 14 处旧相对链接；⑥ 补 `〔R0:〕` 引用（§5.2 必引行）；⑦ Q-08-11 内存由 13/PB 补（T-02/§3 13） |
| **09 寻路与空间索引** | ① V-06：09:11/41/766/1044/1120(D-09-05)/1149(MUST-09-11)/1157/1190 旧口径改「常规摊销 0.20–0.40、规划内峰值子预算 0.50、PathQueue 1.0 峰值上限/硬守卫、>0.40/0.50 节流、>1.0 熔断」；§1.2 `PATH_TICK_BUDGET_US` 注释去掉「典型 0.70」；D-09-05 改服从 `R0 §4.2.1`；§11.1 表 0.70→0.30 摊销/0.50 峰值；② O-09-01 关项（Wake owner=07，02 改）；O-09-02 按 T-02 裁定更新 §11.2 与常量；③ R2 脚本核查 `Reach::Yes`/`struct Cell` 为 0（05/07/12）；④ O-09-09/13 随 T-13；O-09-03 移交 13 |
| **10 渲染与像素美术** | ① Q10-03 关项（EV-P17…P24 已登记）；Q10-13/16/17/18/19/20 关项（M-06/M-03）；② Q10-04 随 T-04 裁决同步 13 §7 与 `RENDER-04`；③ Q10-08 关项（25 已补 Gale，21 待补）；④ 补 `〔R0:…〕` 引用（TYPE-01/02/08/09、C-04/RENDER/MEM-08、C-01/D）；⑤ 与 25 对齐：`AnimEventKind` 缺 `Death`（Q-25-03，10 §6.3 增补或统一 `Hurt`+`Corpse`）、25 节号映射（25 §1.5/§11）、high 页表（10 §9.5/D-10-10 为 `atlas_entities` 4096²＋terrain 2048²＋fx/ui 1024² ≤108 MiB；r1-ch25 称 25 用 3×2048² 实体，R2 须与 25 定稿一致，见 §5.3）；⑥ Q10-02/Q10-12 等 DEFERRED 保留并标 R4/20 |
| **11 UI 与图标设计规范** | ① X-14：11 全章 §2C→§2D（7 处：11:3/292/293/324/1130/1188/1202）；② V-17：关 §13-1（信仰 owner=21；字段名以 08 §2D 为准）；③ V-14：补三档纹理表（low ≤16/medium ≤64/high ≤128 MiB，引 10/25）；④ V-12：补 `〔R0:〕` 引用（TYPE-09/10/11/12、BUD-VIEW/RENDER-02）；⑤ 4 处失效锚点（L1113/1115/1119 省略号）；⑥ 11-07 按 M-07-5 名册更新图标清单；⑦ 路径与 25 统一（`assets/art/atlas/atlas_ui.*`、`art.lock.json`、`SOURCES.csv`，Q-25-14，R2 与 25 对齐） |
| **12 确定性存档与重放** | ① V-09：12:143/149/716 改「R0 v0.2 已补登 `SYS-008B..0094`；WIND 独立 0x008B；旧 `hash(world_seed,"wind")` 作废」，真源范围改 `0001…0094、8000`；关 open #1；② X-15：12:338 `frequencies.ron`→`freq.ron`；③ 13 处旧相对链接；④ open #2 段号侧关（R0-DEC-08），残余 corpses 随 T-03；open #4 随 T-01；open #10 引 `C-03/CRATE-10`、`TYPE-18/20`；⑤ 12 章 `ops` 窗口/容器变体编码与大小估算落文（约 0.2–0.25 MiB，r0-v02-changes P17）；⑥ D9/D10/D11 编号按 r0-v02-changes §4.2 保持（镜头/速度/外部输入回放） |
| **15 经验教训清单** | ① V-12：补 `〔R0:〕` 引用；② V-13：补内容规模 1 行（物种 40→120→300–500、规则 20k–50k，引 01 §7.1/20 章）；③ 5 处失效锚点（L298/300/309/312/324）；④ OQ-15-05 对 16 R1 §1.4 复跑 LS-07 并同步里程碑表；⑤ OQ-15-01 随 T-23 裁决改写/保留命名 |
| **16 里程碑路线图** | 已按 R0 v0.2 / M-01 对齐（CH-16 §6）；R2 核对项：① O-16-01 关追踪行（M-01；核对 13 §1.4/01/20 同步）；② 按 T-08/T-24/T-25/T-26/T-27 裁决更新 O-16-02/03/05/06/08/10；③ O-16-07 移交 26 章登记 `T-MILE-*`；④ 补 `〔R0:〕` 引用（C-04/TIER/GATE、C-03/SAVE、C-02/WHEEL-01 4096 已引）；⑤ 与 14 R1 的 demo 编号/`EV-DEMO` 挂接表对齐（14 已落盘） |
| **17 参考资料与学习清单** | ① V-11：17:584 `ops` 段 26→段 11 `jobs_ops`；② V-18：Q-17-08 关项（R0-DEC-04；主进程补 IDEAS_REGISTRY）；Q-17-09 关项（EV-P17…P35 已登记；§2.4 更新）；③ V-12：补 `〔R0:〕` 引用；④ Q-17-07 `volumes.json`/EXTRA_INDEX 更新（主进程）；⑤ Q-17-04/05 随 T-28/T-29；⑥ 16 条未核对链接留后续联网；⑦ 17 §3.2/§2.4 状态同步（render-demo/script-bench/pixelfx 已登记、`[原型未迁移]`） |

> **跨章但不在上表 owner 内**：`CONTRACTS-R0-SUMMARY.md` 仍为 v0.1 数字（r0-v02-verification / perf-sync 均指出）→ 主进程更新；`R0 GATE-12/13` 措辞滞后（仍写 results 为空/script-bench 不存在）→ R0 v0.3 措辞修订；`Move 0.40 vs EV-P09 10,000 移动≈0.47 ms`（GAP-P21，perf-sync 新增）→ 主进程裁决（建议：只对具名/可见逐格移动，10k 仅压力档分帧或回写 `STG-6`）；`R1_CHAPTER_BRIEFS` 与 `themes/12` 旧段表/旧 SystemId 引用 → 主进程勘误。

---

## §4 已关闭项清单（50 条；供 owner 直接删/改写 open 项）

### 4.1 CLOSED-BY-R0（32 条）

| 章 | 已关闭项 → 依据 |
|---|---|
| 01 | OQ-01-06 → `C-04/STG-2A/2B`＋`§4.2.1`（GAP-P12/GAP-P17 关闭口径） |
| 02 | O-02-01 → **R0-DEC-01**（R0 唯一权威；DB §4 改索引）；O-02-02 → **R0-DEC-02**/`C-03/BEVY-01`；O-02-03 → `C-03/TYPE-15`（`Issuer` 承载）+r0-v02-changes #12；O-02-04 → `C-03/TYPE-31/32/33`+**R0-DEC-10**；O-02-05 → **R0-DEC-10**（`wb_ui` 非独立 crate，`wb_render::ui`）；O-02-06 → **R0-DEC-03**/`C-03/CRATE-06`；O-02-09 → **R0-DEC-11**/`C-02/WHEEL-01`（4096）；O-02-10 → **R0-DEC-09**/`§4.2`/`§4.2.1`；O-02-13 → **R0-DEC-04**/`C-03/CRATE-03`；O-02-14 → **R0-DEC-12**/§3.1.1；O-02-16 → **R0-DEC-07**/§2.2（`SYS-008B..0094`） |
| 03 | Q-03-12 → **R0-DEC-07**/`C-02/SYS-008B`（WIND 0x008B，阶段 2a，周期 8） |
| 04 | 04-07 → `C-02/SYS-0076`（EVO 默认关）+`C-03/SAVE-16` 16E；04-08 → `C-01/W-01`+**R0-OPEN-03**（aux 预留） |
| 05 | Q-05-01 → **R0-DEC-09**/`C-04/STG-4U`+`§4.2.1`+`DEG-05`；Q-05-07 → `C-02/SYS-0031`+D-06；Q-05-11 → `C-02/SYS-0004`+**R0-DEC-03** |
| 06 | O-06-04 → **R0-DEC-07**/`SYS-0092/0093/0094`+`NAMING=0x0083`（盘上确认，L264–266） |
| 07 | OQ-07-01 → `C-02/SYS-0034`（周期 4）；OQ-07-02 → `C-03/SAVE-11`+**R0-DEC-08** |
| 08 | Q-08-01 → **R0-DEC-05**/`SYS-0068`（+410 Q12/周期）；Q-08-02 → **R0-DEC-06**/`SYS-006E`（owner=21）；Q-08-05 → `C-04/STG-7`（0.20/0.30） |
| 11 | 11-01（信仰 owner 部分） → **R0-DEC-06**（字段名以 08 §2D 为准，见 §3） |
| 12 | 12-01 → **R0-DEC-07**/§2.2 `SYS-008B..0094`；12-10 → `C-03/CRATE-10`、`C-03/TYPE-18/20` |
| 13 | O-13-01 → **R0-DEC-09**/`C-04/§4.2`/`§4.2.1`+**R0-OPEN-09**；O-13-02 → **R0-DEC-11**/`C-02/WHEEL-01`；O-13-04 → `C-04/TIER-04`（压力档 200,000 显式标注）；O-13-12 → **R0-DEC-12** |
| 17 | Q-17-08 → **R0-DEC-04**（I-03 B 分阶段） |

### 4.2 CLOSED-BY-M / 台账同步（18 条）

| 章 | 已关闭项 → 依据 |
|---|---|
| 01 | OQ-01-02 → **M-01**（内容规模；148 候选被 20 章 189 条总表取代）；OQ-01-03 → **M-01**；OQ-01-09 → **M-02**（群系/26 生境） |
| 03 | Q-03-01 → **M-02**（`rocky_wasteland` priority=0 兜底；`estuary`=BRACKISH+浅海；03 §4.10 已改） |
| 04 | 04-01 → **M-02**（D-07 后者覆盖；04 §2.6 为 owner 写法） |
| 05 | Q-05-02 → **M-01**；Q-05-06 → **M-01** |
| 06 | O-06-09 → **M-07-4**（1 农夫≈养 5–6 人；成人 5–6 营养单位/年） |
| 10 | Q10-03 → 台账同步（`evidence-ledger` v1.2 EV-P17…P24、`PERF_BUDGET` v1.1）；Q10-13 → **M-03①**（自动法线默认、关键资产手绘）；Q10-16 → **M-06**/PF-18（2 MiB/32 帧准入；全屏走 WGSL）；Q10-17 → **M-06**（`FxAct` 仅表现层、hit-stop 不冻结 10 Hz tick）；Q10-18 → **M-06**/PF-01（albedo+emissive 同 pass）；Q10-19 → **M-06**（AI ≤30%、T0 关键轮廓 0%、`artgen`/`artqa`）；Q10-20 → **M-06**（合规登记口径） |
| 13 | O-13-10 → **M-01**（C2 ≥10k/20k 达标线；13 §1.4 加注） |
| 16 | O-16-01 → **M-01** |
| 17 | Q-17-09 → 台账同步（EV-P17…P35 已登记，`[原型未迁移]`） |

### 4.3 已关闭但「章内未同步」的特别提示

- **02**：O-02-06/09/10/14/16 已闭但正文仍 v0.1（`wb_script` active、SystemId 表缺 10 行）→ 按 §3 回改后方可在 R2 通过。
- **13**：O-13-01/02/10/12 已闭但正文 13:99–120/382/386/784/865 仍 v0.1 → 按 §3 回改。
- **06**：O-06-04 已闭但需改引十六进制 + `MOOD` 周期 8 + `IdMod`；**09**：`D-09-05`/`MUST-09-11` 仍为旧口径；**05/07/08**：预算表旧数字成片残留（r2-early V-06）。
- **01/06/07/08/11/15/17**：零 `〔R0:〕` 引用（V-12），机械补引后方可被 27 术语索引与分册引用。

---

## §5 输入与现状核对（附注）

### 5.1 R0 v0.2 与 `SystemId RELATION/MOOD/REPRO` 核对结论

- `CONTRACTS-R0.md` 盘上 19:14 版（880 行，md5 a3ea2156，r0-v02-verification 快照）**§2.2 确含三名称**：`C-02/SYS-0092 RELATION`（L264，阶段 7、周期 40、IdMod(person_id 或 household_id)、段 8 `kin_edges`、owner 06/16）、`C-02/SYS-0093 MOOD`（L265，周期 **8**、IdMod(person_id)、与 `NEEDS` 4 tick 分工、owner 06）、`C-02/SYS-0094 REPRO`（L266，周期 40、IdMod(household_id)、产出 `SPAWN`/`DeferredOps`、`NAMING=0x0083`、owner 06）；别名表 L286–288；L269 声明总表 **74 行**（核心 73+Mod 1；v0.2 新增 `SYS-008B..0094` 共 10 行）；保留区 0x0095–0x009F。→ O-06-04/O-02-16/Q-03-12/12-01/O-13-02/O-02-09 均由 R0 v0.2 关闭；**残余动作是 06 改 8 tick/IdMod、02 §5.4 补行、13 §5.1 补 FD-64…FD-73**（r2-early V-04/V-05、X-12/X-13）。
- **R0 v0.2 已冻结而多章仍写旧值的关键三组**：① **时间轮 4096**（`C-02/WHEEL-01` L427；13:382/386 仍 1024）；② **PathQueue 1.0 峰值上限/常规 0.20–0.40 摊销、规划峰值 0.80=0.30+0.50**（§4.2.1；13/09/05/06/07/08 仍旧口径）；③ **存档段 0–22、`ops` 入段 11**（§3.4；07/17 仍「段 26」）。
- **R0 v0.2 自身待修（r0-v02-verification 19:26，PARTIAL）**：残留 P0×4——D-01r/A-01r 未落裁决文本（12 字段/`state[7:4]=stage`/`flags.SNOW`/`TerritoryChunk` 仅在 R0 宣布，`CONFLICT_ADJUDICATION`/`SHARED_CONTEXT §5/§8` 仍 10/11 字段）；RT-04 `INTEGRATE` 仍每 8 tick 活跃、无默认关/`DeferredSettlement`/删误差界（→T-01）；RT-06 D-04 锁步门控/`max_snapshot_bytes` 未裁未记；RT-07 D-07 未改写（`SYS-0076` 仍「离屏」、随机缺 step/排序/区域子种子）。残留 P1×10：墙钟门禁 vs R0-DEC-13、固定工作量配额未冻结、`world_hash` 懒分配规范化、LOD `L1` 重名、`BUD-SCRIPT` 0.10–0.20 vs §3.1 0.2–0.4 vs M-05 0.4 ms、Q12 `i32`/T3 稳定度双写/09-15 共享账本、A-02「`wb_world::elem` 独立 crate」措辞、渲染 LOD 表、SYS-0092/SAVE-08 owner「06/16」疑为 06/22、`r0-v02-changes` P8/P10 stale 等。→ 建议主进程按 r0-v02-verification §6 出 **R0 v0.3 最小修订**（≤10 条），本报告 T-01/T-02/T-03/T-04 与其重叠。

### 5.2 台账/预算同步状态（perf-sync）

- **已同步（19:26，`synthesis/qa/perf-sync-v02-log.md`）**：`evidence-ledger.md` → **v1.2**（§7.2.2–7.2.5 新增 EV-P17…P24 render-demo、P25…P28 script-bench、P29…P32 content-schema、P33…P35 pixelfx；EV-P36+ 预留 `wb_headless` 整机/空闲机复测/mini-sim-demo/path-bench）；`PERF_BUDGET.md` → **v1.1**（§3.3 旧 9 步表全部 `deprecated (R0 v0.2)`，只引 `〔R0:C-04/STG-*〕`；GAP-P17 关闭；新增 GAP-P21/22/23）；`prototype-results.md` 追加 pixelfx 第 5 节（L330–L395，含 render-demo L230–328、mini-sim-demo L399–455 未登记）；三份 SUMMARY 同步。
- **残余/新发现**：① `CONTRACTS-R0-SUMMARY.md` 仍是 v0.1 数字（未在 perf-sync 可写范围）→ 主进程更新；② R0 `GATE-12`（`:736`）仍写 render-demo results 为空、`GATE-13`（`:737`）仍写 script-bench 不存在 → R0 v0.3 措辞；③ `Move 0.40 vs EV-P09 10,000 移动≈0.47 ms`（GAP-P21）→ 主进程裁决；④ 13 章/专题 11/INBOX 19:09 条按旧版 R0 写的 planning 1.00=0.30+0.70 须回改（本报告 T-34）；⑤ `mini-sim-demo`（PR L399–L455）未登记且合同冲突（全图 FNV 哈希 17.44 ms、活跃块 44%>10%、CHUNK 32/64 等）→ 主进程裁决登记 EV-P36+ 前不得引用；⑥ INBOX 19:28 `save-bench` 实测（1024² 整档 13.13 MiB > 8 MiB、world_hash 23.2 ms@1024²/20k 等）尚未入台账（候选 EV-P37+）→ 与 O-13-11/Q-03-11/12-03/12-05 关联。
- **`evidence-ledger`/`PERF_BUDGET` 结论**：**已由 perf-sync 同步落盘**（不再标「同步中」）；上列残余为同步日志自述的「遗留冲突/待裁决」。

### 5.3 QA 裁决/审校文档交叉引用

- `decisions-redteam-review.md`（18:48 快照）：P0「R0 双契约冲突」「16B 多口径」「`wb_script`/I-01」「积分/预算/锁步未闭合」已分别由 R0 v0.2 `R0-DEC-01/03/07/09` 与 M-01…M-06 大部闭合；仍开放的是 **D-02 积分默认关（T-01）**、**D-04 锁步门控/`max_snapshot_bytes`（RT-06，r0-v02-changes P7）**、**D-07 改写（RT-07）**、**D-06 固定工作量 vs 墙钟门禁（R0-DEC-13 已定原则、配额未冻结）**、**D-05 Q12 `i32` 溢出/T3 稳定度双写/09-15 共享账本**（r0-v02-changes P9）。其 P1「EV-P 未入台账/I-02 I-03 状态过时/原型戳三套」已由台账 v1.2、R0-DEC-04/12、§1.2.1 第七类戳闭合。
- `volumes-review-round1.md`（VR-01…25）：P0① 存档段三套（§4.6/06 §3.3 混合表）→ R0-DEC-08 已裁、卷 06 需 R2 回改；P0② 阶段预算旧 PB 九行/GAP-P17 待裁 → R0-DEC-09；P0③ 16 B 注册表多口径 → R0 §1 冻结说明 + D-01r 留痕缺口（r0-v02-verification）；P0④ 七册 0 处 `〔R0〕` 引用 → 卷回改（不在本轮章节范围）。P1 的 SystemId 两套/群系语义/01 季=120 tick/04 缺月=40/人口术语/时间轮 4096 vs 1024/I 状态等：已由 R0 v0.2、M-01/M-02、CONTENT_WORLD_LORE §5.1 与 `SYS-008B..0094` 覆盖；卷侧回改属分册 R2。
- `theme-review-round2.md`（R2-01…22）：P0 R2-01（专题 02 的 `TerrainBaseCell` 结构）属专题侧（R1 章节 02 已按 R0 12 字段写，但仍把 `wb_script` 当 active/Sys 表停 v0.1）；P1 R2-02 GAP-P17 → 已由 R0-DEC-09 关闭；R2-03 Mod 段号 → R0-DEC-08；R2-04 WASM/P3 → R0-DEC-03 / M-05；R2-05/06/07/08 状态过时/LOD 表 → 由 perf-sync、R0 v0.2 与 10/25 对齐处理。
- `r2-early-review.md`（19:24，14 章）：X×18、V×18（P0 6/P1 8/P2 4）、N×10——全部保留有效，本报告 §3 已与之逐章交叉（V-01/02/05/13/14 ↔ T-33/T-34/T-36/T-37；V-03/04 ↔ T-40/T-37；V-06 ↔ T-34；V-07 ↔ 05/02；V-08 ↔ T-37；V-09 ↔ T-37；V-10 ↔ T-37；V-11 ↔ T-35；V-12 ↔ §3 各章；V-15 ↔ M-03；V-16 ↔ 04；V-17 ↔ T-39；V-18 ↔ T-40）。**r2-early 无 X-12/X-13（06 错峰/MOOD 周期）的主进程裁决** → 本报告 T-37 给出建议（06 服从 R0 `SYS-0092/0093/0094` 的 `IdMod` 与周期 8/40/40）。
- **10 与 16 章（r2-early 未覆盖）核对**：10 章已对齐 M-03（自动法线默认、P60 `#ff3b30`、三档纹理 low 16/medium 64/high 128 MiB；D-10-10 为 high 仅 `atlas_entities` 4096²＋terrain 2048²＋fx/ui 1024² + 法线 16 + 字体 4 ≤108 MiB）与 M-06（PF/AP、`FxAct`、`artgen`/`artqa`）；引用了 EV-P17…P24（B4 不达标→D-10-07）。**与 25 的残余分歧**：r1-ch25 上报 25 §9.5 采用「实体 3×2048²（≤104 MiB）」，与 10 §9.5/D-10-10「high 仅 `atlas_entities` 4096²」不一致（两案均 ≤128 MiB）→ 建议主进程/R2 以 M-03③「high 仅 `atlas_entities` 4096²」为准，25 章改页表（或主进程改判并同步 10/25）；另 10 §6.3 缺 `AnimEventKind::Death`（Q-25-03）、25 节号映射（25 §1.5/§11）请 10 R2 更新；11 与 25 的 `assets/art/...` 路径统一（Q-25-14）。16 章已按 R0 v0.2 19:11 终稿、M-01 同步（CH-16 §6）：引 4096 桶/`C-04/STG-*`/段 0–22/`SYS-008B..0094`/M-01；无旧预算数字残留；open 项 12 条见 §1，其中 O-16-01 已闭（M-01），其余 6 条 M-RULING 归 T-08/T-24/T-25/T-26/T-27。

### 5.4 INBOX `r1-ch*` 上报覆盖核对

| INBOX 条目 | 上报要点 | 本报告映射 |
|---|---|---|
| `r1-ch01`（L585） | 01 X 系列 vs 13 §1.4 物种/规则；里程碑 M0–M14 旧 |
| `r1-ch04`（L615） | 群系语义请 03 同步；26=16+10；反对意见 D-04-01 | T-38 / OQ-01-03 / OQ-01-01 → T-36、T-38、T-08 |
| `r1-ch03`（L628） | 26 生境组成、`estuary`=BRACKISH+浅海、`WIND` 未单列、`OreVein`/`pending_hydro` 18D | T-38（已 M-02）、T-37（已 R0 SYS-008B）、T-12 |
| `r1-ch06`（L652/L721） | 分频行/`RELATION/MOOD/REPRO`/`NAMING`、存档段 7/8/12/14、Event 命名、DeathCause 15、CONTENT_WORLD_LORE 落盘 | T-37（R0 已含 0092–0094，06 须改 8/IdMod）、T-06、O-06-06（DEFERRED）、X-02（FIX） |
| `r1-doc-10`（L691/L727） | render-demo B4 不达标/EV-P17…P24 未登记/过绘分档/Gale/25 页表 | T-04、Q10-03（已台账同步）、Q10-08（25 已改，21 待补）、§5.3 25 分歧 |
| `r1-ch16`（L753） | demo 编号、I 轴映射、730 天/150 周期、13 章 1024→4096、V0 dragon、T-MILE | T-08、T-24、T-25、T-33、T-26、O-16-07（FIX） |
| `r1-ch25`（L759，本轮清单外） | M-03 措辞冲突（10 high 4096² vs 3×2048²）、节号映射、`AnimEventKind::Death`、`art` 字段、11 路径 | §3 10/11 章与 §5.3 |
| `r1-ch23`/`r1-doc-24`（清单外） | D9→D11（22 §8.4）、`NarrativeCmd`、段 17/21 侧车、类型登记 | 属 22/23/24 R2；与本报告 T-06/T-40 类型登记衔接 |

*本报告为只读审查产物；未修改章节稿/契约/分册/台账。所有 R0 行号、草案行号与 19:2x 盘上快照对应；若主进程随即出 R0 v0.3，请以 v0.3 复核 T-01/T-02/T-03/T-04 与 `STG/SAVE/SystemId` 行号后再批量关项。*
