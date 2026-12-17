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
