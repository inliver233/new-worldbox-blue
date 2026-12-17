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
