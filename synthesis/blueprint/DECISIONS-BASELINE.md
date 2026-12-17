# 蓝图基线冲突裁决总表（DECISIONS-BASELINE）

> 文档版本：v1.0（R0 定稿，2026-12-17）｜owner：主进程（裁决子进程起草，待主进程确认“待裁决”项）｜上游依据：`00-baseline-review.md` §3.2（C-01…C-27）、`synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08）、`SHARED_CONTEXT.md` §5–§8、`R1_CHAPTER_BRIEFS.md` §1.7/§5、`research-worldgen-climate-gridphysics.md`（下称 R-WG）、`research-sim-ai-pathfinding-perf.md`（R-SA）、`research-humans-labor-civ-economy.md`（R-HL）、`research-weather-disaster-powers.md`（R-WX）、`research-prior-lessons.md`（R-PL）、`PERF_BUDGET.md`（PB）、`evidence-ledger.md`（EV 台账）。
> 配套：`DECISIONS-BASELINE-SUMMARY.md`（≤1200 字导航）。本文件不修改任何草案正文；与 `CONFLICT_ADJUDICATION.md` 互为引用，若两处表述冲突，以编号更晚、更具体者为准（统一口径见 §3）。
> 行号约定：文中 `NN Lxxx` 指 `从零开始的全新worldbox文档大全（也是最初的草案）/NN-*.md` 的行号（2026-12-17 17:02 前后的 R1 前基线快照）；`§N` 指该文件的小节；`R-WG §x` 等指研究稿小节。

---

## 0. 怎么用这份文件（效力、编号、状态）

- **编号**：`BL-C-xx` 一一对应基线 `C-xx`，本文件唯一覆盖 C-01…C-27，不增不删；后续新冲突由主进程续编 `BL-C-28+`。
- **每条固定七栏**：议题｜冲突各方（草案文件:行号）｜既有裁决（或建议裁决）｜适用章节（R1 章节号）｜执行要求｜重访触发｜状态。
- **状态二值**：**已裁决** = `CONFLICT_ADJUDICATION.md` 已有裁决或已被更晚裁决覆盖，本文件直接引用并落成可执行文本；**待裁决** = 无既有裁决，本文件依据研究证据给出**建议裁决**并标“待主进程确认”。
- **R1 期间怎么执行**：`R1_CHAPTER_BRIEFS.md` §1.7 已写明“未在 [裁决] 中被覆盖的仍按 [基线] §3.2 的建议执行”。因此**待裁决项在 R1 中按本文件“执行要求”先写**，不阻塞波 1–4；主进程确认后由本文件 owner 把状态改为“已裁决”并在 §7 变更记录留一行。若主进程否决建议，以主进程结论为准，受影响章按 §6 流程修订。
- **严重度口径**：基线 §3.2 表内标“严重”的是 C-01/02/03/04/07/15 共 6 条，而 §0 摘要与 §8 把 C-16、C-23 并入“8 条严重”并要求一并关闭。本文件把 **C-01、C-02、C-03、C-04、C-07、C-15、C-16、C-23 八条列为优先关闭项**（下文严重度标“严重”或“严重*”），每条给明确结论；其余 19 条（中/轻）同样逐条裁决，不留空。
- **优先级**：本条“执行要求”与该章 R1 任务卡（R1_CHAPTER_BRIEFS §2.x）不一致时，以本文件为准（本文件更晚）；与 `CONFLICT_ADJUDICATION.md` 原文不一致时，以裁决原文为准，并在 §3 按“更晚/更具体”规则统一口径。
- **不读全量报告也能用**：每条已尽量写全“裁决文本 + 锚点”；需追溯时按 §4 冻结契约索引与各研究稿小节号回查。

---

## 1. 裁决总览（27 条）

| 编号 | 主题 | 严重度 | 状态 | 一句话裁决 | 主要依据 | 落实章 |
|---|---|---|---|---|---|---|
| BL-C-01 | 每格字节预算 | 严重 | 已裁决 | 热层 16 B 唯一注册表（12 字段）；`grazed/recover` 入暖层、`shadow` 派生、删 `river_flow`、`settlement_owner/dist` 入领土稀疏层 | A-01、D-01、R-WG §1.1 | 00/03/04/08/12/13 |
| BL-C-02 | 确定性 vs 浮点 | 严重 | 已裁决 | L1 同构建×同平台×同线程×同 data_hash 逐字节一致为硬门禁；裁决只许整数/Q12/千分比/查表；全定点列 M13 | D-02、R-WG §1.2、A-03 | 02/04/05/06/12/14 |
| BL-C-03 | 水文/气候双语义 | 严重 | 已裁决（核心） | `flow_dir` 唯一真源 + 派生 `RiverClass`；删“400 tick 水位 −1”与 `flow` 0–4；`wind.dir` 入档驱动唯一 `sweep_line` 与湿度公式 | D-01、D-07、D-08、R-WG §1.3 | 03/04/08/09/19/21 |
| BL-C-04 | 领土两层语义 | 严重 | 待裁决 | `Chunk.owner`(RealmId 实际控制) 入热层；`settlement_owner` 入 08 暖层稀疏、`dist` 不落盘；11 拆图层 | 建议（A-01、R-WG §1.1.3、R-HL） | 00/08/10/11/12/22 |
| BL-C-05 | `Where/Presence` 命名与位置 | 中 | 待裁决 | 06 为 owner；02 改 `where_` 并只引用；`Layer` 枚举归 `wb_core`；05 的 `altitude` 归 `Where::Air` | 建议 | 00/02/05/06/09 |
| BL-C-06 | “后台切片”与单线程确定性 | 中 | 待裁决 | 同模拟线程跨 tick 固定工作量分帧；墙钟只作遥测；rayon 仅阶段 2/3/4 | 建议（D-02/D-06/INBOX） | 02/09/13/23 |
| BL-C-07 | 类型字段各文自声明 | 严重 | 待裁决 | 02 增设类型登记簿：每类型唯一 owner 章，字段先登记后引用 | 建议（R-SA SA-04、D-03） | 00/02/03/04/05/06/07/08/09/12/20 |
| BL-C-08 | `SystemId` 枚举不全 | 中 | 待裁决 | `wb_core::sys` 一处登记、全大写、追加不复用；编号表见 §4.2；Wind 走 `stream(WIND,…)` | 建议（R-SA SA-04、R-WX WX-33） | 02/03/04/05/06/08/12/21 |
| BL-C-09 | 随机流 salt 计数器 | 中 | 待裁决 | `stream(seed,sys,entity,tick,salt_tag)` 调用点常量；多次调用用局部流或 `stream_ctr(...,ctr)`；删“计数器入档” | 建议（R-SA SA-07） | 02/04/05/06/08/12 |
| BL-C-10 | 需求尺度不一致 | 中 | 待裁决 | 需求统一 Q12 `u16`[0,4096]；`safety` 派生不存；`Roster`/`Fauna` 同语义 | 建议（R-WG §1.2、R-HL §2） | 02/05/06/07/08 |
| BL-C-11 | 分频周期散落 | 中 | 待裁决 | 13 §5 升格“全项目分频注册表”（系统/周期/相位/范围/来源），周期入 `data_hash` | 建议（R-WG §3.9） | 04/06/08/12/13/19/21 |
| BL-C-12 | 面板字段超出模型 | 中 | 已裁决 | 08 补 T3 税—国库—稳定度与信仰结算，11 保留字段并标数据源章（不删字段） | D-05 | 08/11/21/22 |
| BL-C-13 | 图层数量三套 | 轻 | 待裁决 | 11 出“图层总表”：01 U4 七项 + 08 五套；疆域拆三档；删“关闭” | 建议 | 01/08/10/11 |
| BL-C-14 | `Consumed` 命名/位置 | 轻 | 待裁决 | 统一 `Location::Consumed`；06 的 `BuildId::CONSUMED` 全文改 | 建议（00 §2.1 已有） | 00/02/06/07 |
| BL-C-15 | 死亡入口与三套 `DeathCause` | 严重 | 待裁决 | `wb_core` 统一 `DeathCause` 并集；`kill` 唯一死亡入口；04 `Ledger` 13 列映射表（不增列） | 建议（R-HL D-06-06/HC-15、R-WX） | 04/05/06/08/12/14/21/22 |
| BL-C-16 | 生成/冷启动/性能指标打架 | 严重* | 已裁决 | 13 §1.3（按 PB §3.7 修订）为唯一预算来源；生成/冷启动/单步三指标分名；16 M1 旧数删 | D-10、DR-02、PB | 01/03/13/16 |
| BL-C-17 | LOD 阈值三套 | 轻 | 待裁决 | 10 §4 唯一（<4 / 4–16 / ≥16 px/格；滞回 4.0/3.2、16.0/12.8）；13 §7、10 §9.3 改引用 | 建议 | 10/13/14/25 |
| BL-C-18 | “不做 3D” vs 画质愿景 | 轻 | 待裁决 | 不做 3D 几何/透视/深度图；2D 法线光照、视差、体积光（high 档）属 2D；01 §4 加注 | 建议 | 00/01/10/15/25 |
| BL-C-19 | 前作基线陈旧＋抽象乡民 | 中 | 已裁决 | 13/14 前作基线只引 EV-05（V2 数）并带戳；抽象乡民仅压力档（细则见 §5 P0-2） | DR-02、DR-05 | 13/14/15 |
| BL-C-20 | 两套撤销设计 | 中 | 待裁决 | 统一 12 §9 内容寻址页 `History`；11 §7.5 只引用，“8 槽”改“最近 N 个命令检查点” | 建议 | 02/11/12/21 |
| BL-C-21 | 数字笔误（生境/调色板） | 轻 | 待裁决 | 生境 26 条 = 16 陆 + 10 水/冰；01 W2 18 项做映射；P60 改 `#2f7d8c`[待定]，脚本断言 64 色唯一 | 建议 + R-WG 衍生 D-05 | 01/03/04/10/25 |
| BL-C-22 | 地精/神话生物清单 | 轻 | 待裁决 | 16 M10 改为 05 的 6 种；地精不进 M10，另纳入 GAP-05 可选 | 建议 | 05/16/20/21 |
| BL-C-23 | `ops` 去重表上限 | 严重* | 待裁决 | `ops` 窗口化入档为段 26 `ops_receipts`；窗口 = 在途区间 + 最近 W(4096)，硬顶 65536；12 增段与估算 | 建议（R-HL HC-34 邻近） | 07/08/12/13 |
| BL-C-24 | 外部事实时效（Bevy/API） | 轻 | 已裁决 | 新仓库 Bevy 0.20.1；已按 0.18 动工则精确锁 `=0.18.1`；`bevy_ui` 以实读为准；17 留“未核对”标记 | D-03、R-SA SA-01 | 02/10/11/17/25 |
| BL-C-25 | 单位与双密度 | 轻 | 待裁决 | 00 §2 登记地表 4 px/m、竖立物 10 px/m；§7.3 公式口径写清并逐行核对出入 | 建议 | 00/10/13/25 |
| BL-C-26 | 存档段与 `WorldMap` 字段 | 中 | 待裁决 | 段表按登记簿自动生成；段 20–28 分配表（§4.6）；段 17 改；段 18 含 `gen_t` 与暖层 | 建议 | 04/07/12/13/19/21/23/24 |
| BL-C-27 | 里程碑编号与并行约束 | 轻 | 待裁决 | 00 §6 唯一 owner：实现期 ≤3 子进程；调研/融合期按主进程（20–32） | 建议 | 00/16/18 |

> 统计：已裁决 7 条（BL-C-01/02/03/12/16/19/24），待裁决 20 条（均由本文件给出建议裁决，待主进程确认）。八条优先关闭项（01/02/03/04/07/15/16/23）全部有明确结论。

---

## 2. 逐条裁决

### BL-C-01 每格字节预算（对应 C-01｜严重｜已裁决）

- **议题**：同一张地图的每格字段被 02/03/04/08 四份文档各自叠加，预算从 13 B 涨到 25 B/格，且 03 与 04 都写“合计 16 B 正好触顶”。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L121–137 §3.4：`Chunk` 已含 8 字段 12 B + `flags`（L130）= 13 B/格；L138 目标“≤16 B/格”。
  - `03-世界生成与地形.md` L59–70 §2.1：12 B + `flags`(L64) + `flow_dir`(L65) + `resource`(L66) + `rsv`(L67) = 16 B，L70 写“任何再新增字段必须挤掉 `rsv`”；L456–463 §6 的 `Chunk` 结构仍含 `rsv`、无 04 的字段。
  - `04-气候与生态.md` L35–46 §1.2：称 02 为 12 B，自己新增 `state`(L41)/`recover`(L42)/`grazed`(L43)/`shadow`(L44) 并写“合计 16 B，正好触顶”(L37)；L46 另设 `WorldMap.river_flow` 稀疏表。
  - `08-文明经济与政权.md` L489–512 §10：`Field { dist: Vec<u8>, settlement_owner: Vec<u32> }`，L512 自认“每格新增 5 B”（`dist` 1 B + `settlement_owner` 4 B），合计 25 B/格。
  - `09-寻路与空间索引.md` L183、L210 直接读 `flow_dir` 低 5 位与 `flags`。
- **既有裁决**：
  - **A-01**（2026-12-17）：热层 16 B/格权威注册表，`state`（位 0–1 火、位 2–3 冰）为火/冰唯一权威，`flags` 移除火/冰位；`grazed/recover` 移入暖层（按需稀疏/每块侧表）；`shadow` 派生不入热层；删独立 `river_flow`；`rsv → state`；总计 16 B（1024²=16 MiB、2048²=64 MiB）。
  - **D-01**（更晚、更具体，细化 A-01）：热层 `TerrainBase` 固定 16 B：`biome u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, owner u32, state u8, flags u8, flow_dir u8`（按 R1 重排后凑 16 B，`rsv` 删除/并入）；`flow_dir` 低 5 位为河流等级（level=0 表示无下游、方向位清零；禁止 `8<<5` 溢出写法）；`recover/grazed` 放入按 64×64 块懒分配的 `EcoDynamic`（2–3 B/格，仅发生块）；`shadow`、`river_flow` 派生不入热层；新增字段须改注册表与 `size_of::<CellFields>()` 断言。
  - **A-01 与 D-01 字段数不一致的统一口径**（本文件 §3.1）：A-01 列的 10 个字段实为 14 B（漏列 `flow_dir` 与 `resource`，只保留“16 B”数值结论）；D-01 的 11 个字段为 15 B（含 `flow_dir`，写“凑 16 B”）。以 **D-01 为准**并补回 03 既有、D-01 未删除的 `resource u8`（高 4 位矿种、低 4 位丰度），得到 12 字段 = 16 B 的终稿注册表（见 §4.1）。
- **适用章节**：00（§2.1 注册表发布）、02、03、04、08、09、12、13、19、25。
- **执行要求**：
  1. 00 §2.1 发布 §4.1 的 12 字段注册表（偏移/字段/类型/位宽/语义/入档/入哈希/owner 章）；其它章只引用，不得复制成第二份表。
  2. 03 §2.1 表改为引用注册表并标注 `resource` 保留、`rsv → state`；03 §6 的 `Chunk` 结构按注册表重写（含 `state`、`flow_dir`、`resource`，删 `rsv`），块级元数据 `revision: u64 / dirty: [u64;16] / active / last_tick`（每块 156 B）保留。
  3. 02 §3.4 的 `Chunk` 改为引用注册表（删 L130 的 `flags` 旧位注释“冰/火”，改为 §4.1 位表）。
  4. 04 §1.2 删除“新增 4 B、合计 16 B 正好触顶”整段与 `recover/grazed/shadow` 的每格声明：`recover/grazed` 改述为 `EcoDynamic`（按 64×64 块懒分配、只存发生块、入档稀疏/RLE、`recover` 单位季度、上限 20 季度按 R-WG 衍生 D-02 仍可放 `u8`）；`shadow` 为派生 `Vec<i8>`（不存档、读档由 `sweep_line` 重建）；`river_flow` 删除，流量等级一律读 `flow_dir` 低 5 位 + `RiverClass`（见 BL-C-03）。
  5. 08 §10 的 `Field` 改名 `TerritoryField` 并改述为暖层稀疏块 `TerritoryChunk`：`settlement_owner: SettlementId(u32)` 入档（仅聚落块分配），`dist: u8` 仅作传播缓存不落盘、读档/`rehydro` 后重算；每格预算表不再计入 `Chunk`（见 BL-C-04）。
  6. 09/05/10/19 不得再向 `Chunk` 加字段；只能读注册表字段或派生缓存。
  7. CI 断言：`const _: () = assert!(core::mem::size_of::<CellFields>() == 16)`；扩热层顺序固定为“删派生 → 入暖层 → 拆冷热 → 才扩到 20 B（须 00 注册表评审 + 基准报告批准）”。
  8. 引用内存口径时写全：热层 1024²=16 MiB、2048²=64 MiB；典型稳态 2048² 约 72–90 MiB、最坏约 101 MiB（PB §3.1）；不得把 16 B/格写成“地形总内存”。
- **重访触发**：2048² 实测内存/带宽成为瓶颈；`state`/`flags` 位耗尽；`EcoDynamic` 分配块比例过高（>50% 块）；需要新增第 17 B 字段时。
- **状态**：**已裁决**（A-01、D-01；字段清单统一口径见 §3.1）。

---

### BL-C-02 确定性 vs 浮点（对应 C-02｜严重｜已裁决）

- **议题**：多份文档宣称“裁决用整数/定点、禁止浮点”，但 04 火蔓延用 `powf(1.5)`、05 转向用 `cos/sin/normalized`、06 的需求与坐标是 `f32` 并进入裁决与 `world_hash`；“逐字节一致”与“运行期浮点”自相矛盾。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L189–194 §5：随机来自 `stream(seed, SystemId, EntityId, tick, salt)`；“禁止浮点随机进入裁决”；“浮点只用于显示与连续量（位置插值）；裁决用整数/定点”；L194 CI `replay` 同种子 2000 tick、1 线程与 8 线程存档哈希必须相同。
  - `03-世界生成与地形.md` L324 §4.8：生成期用 `f64`、`lapse = 0.35`；§3.1 限制生成期只用四则运算/floor/round/sqrt。
  - `04-气候与生态.md` L220–223 §4.3：`p = 0.08 * (f/255).powf(1.5) * wind_f * (1−moist/255) * (1−grazed/512)`，`f32` 与 `u01` 比较。
  - `05-生物与神话生物AI.md` L153 §3.1“全部 Q12 定点，裁决不碰浮点”；但 L285–302 §5.5 `steer()` 用 `a.cos()/sin()`（L292–293）、`normalized()`（L301–302），`Vec2` 为 `f32`。
  - `06-人类个体与家庭.md` L42–45 §1.2：`x/y: Vec<f32>`、`hunger/energy/health/social: Vec<f32>`；L140–141 浮点累加与比较。
  - `12-确定性存档与重放.md` L20 D1“同种子同命令 `world_hash` 逐字节相同（`replay_threads_1_vs_8`）”；L4“与线程数、帧率无关”。
- **既有裁决**：
  - **D-02**：确定性分级——`L1` 同构建×同平台×同种子×同命令 → 逐字节一致（首版硬门禁）；`L2` 跨平台/跨构建一致（自研 `sqrt/acos/sin/cos` 查表或 libm 与双实例夹具）；`L3` 全定点（仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认）。LOD 档位由持久模拟状态分区决定，不由镜头决定。
  - **A-03**：瓦片级 CA/流体/火/植被扩散必须用概率门或冷却把速度换算为 `p = v(m/s)/40`；04 火蔓延公式作为范本。
  - **D-07**：随机统一 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生 + 入档 PRNG 子流。
  - **R-WG §1.2**：裁决白名单与浮点替换表（A 为基线、B 列 M13）。
- **适用章节**：00、02、03、04、05、06、12、13、14。
- **执行要求**：
  1. 02 §5 第 1–6 条改写为：L1 硬门禁（同构建×同平台×同线程数×同 `data_hash`×同命令序列 → `world_hash` 逐字节一致）；跨平台只承诺 L2“逻辑一致”；并在 00 铁律 5 加子条注“浮点白名单”。
  2. 裁决白名单（写进 02 §5 与 12 §2）：阶段 2–8 的裁决/提交/周期只许 `u8/u16/u32/u64/i16/i32`、Q12/Q16 定点、`u32` 千分比概率 `chance_permille`、查表（`&'static [u16]` 或 RON LUT）；禁止 `f32/f64` 进入 `stream()` 门限与 `world_hash`；`world_hash` 只吃热层字段、暖层稀疏数组、实体表稳定 ID 与定点化字段（`f32` 先量化再入哈希）。
  3. 唯一浮点白名单（生成期）：`+ − × ÷ floor round sqrt`；禁止 `sin cos tan pow exp log`；显示/渲染/音频不受限。生成期承诺 `content_hash` 跨平台一致（CI 在 Linux+Windows 双跑验证）。
  4. 04 §4.3 火蔓延改为：`SPREAD_LUT[256]: u16 = round(1000 * 0.08 * (f/255)^1.5)`（上限 80），`wind_f` 整数权重（顺风 ×3、侧风 ×1、逆风 ×3/10，即 ×30/×10/×3 再 /10），`moist/grazed` 用线性整数 `(255−moist)`、`(512−grazed)` 截断，最终 `chance_permille(SPREAD_LUT[f] * … )`；`Burns` 迭代与风向读取波次/盐值保持整数。
  5. 05 §5.5 转向改为 `DIR8` 8 方向整数表 `(i8,i8)` + Q12 权重插值表（与 09 的 `DIR8` 同表同 owner），删除 `cos/sin/normalized`；`Vec2` 仅用于渲染插值。
  6. 06 的 `hunger/energy/health/social` 改 `u16` Q12（见 BL-C-10），坐标改 `cell: u32 + sub: u8`（或 Q16.16 定点）；所有阈值/曲线查表。
  7. 04 承载力（§7.2 五因子乘 `ceil`）、04 季节 `flow`（L146 `(base as f32 * flow).round()`）改整数：承载力用 Q8/u16（0–1024）整数乘积 + 查表；季节系数用千分比 `1200/800/1000/600`、`(base * permille + 500)/1000`。
  8. 12 D1 测试改名为条件式：`replay_threads_1_vs_8_same_build`（同构建同线程数）；新增 `hash_quantized_f32_forbidden` 静态/单测门禁与“f32 白名单清单”审计；12 §10 `world_hash` 补全清单（见 BL-C-26）。
  9. 全定点化（案 B）只写入 13 章 M13 可选项与 02 §5 的“被否方案（最强论据：跨平台逐字节存档/云存档校验；重访触发：联机锁步或 L1 门禁在 CI 失败）”。
- **重访触发**：需要跨平台联机/云存档逐字节校验 → 评估升 L3（对概率、坐标热点优先）；Linux CI 上 L1 失败 → 先查白名单泄漏，再评估 L2 自研数学库；Bevy/编译器升级导致浮点代码生成变化。
- **状态**：**已裁决**（D-02；A-03、D-07 联动）。

---

### BL-C-03 水文/气候双语义（对应 C-03｜严重｜已裁决（核心），细则建议待主进程追认）

- **议题**：03 与 04 是两套水文/气候语义——03 有 `rehydro` 局部重算与 `flow_dir` 低 5 位 `ilog2(flux)` 等级；04 说编辑切断河道“不按旧排水路径恢复、下游每 400 tick 水位减 1”，流量等级写 `0–4`，风与雨影是另一套算法；09 又硬编码 `flow_dir & 0x1F >= 12` 判内河。
- **冲突各方（草案文件:行号）**：
  - `03-世界生成与地形.md` L98：`flow_dir`“方向码 8=无下游”、低 5 位 `min(31, ilog2(flux))`；L267 阈值 `T = (land/300).clamp(64,4096)` 记入 `WorldMap.gen_t`；L339–351 §4.9 西风逐行雨影（亏缺累加）；L537–550 §7.4 `rehydro`（稳态保留 `flow_dir`，编辑触发有界局部重算）；L592 拆桥/修桥 ≤3 tick 更新。
  - `04-气候与生态.md` L76–97 §2.3 `Wind { dir: W/E/N/S, … }` 与 `sweep_line`；L120 §2.4 主风向由 `hash(world_seed, "wind")` 四选一；L155 §3.2“创世算出 `flow: 0 无河/1 溪/2 支流/3 主干/4 大河`”“编辑切断河道时不按旧排水路径强行恢复；被切断的下游每 400 tick 把河格 `water` 减 1”；L162 结冰用 `flow ≥ 1`；L56 温度“每 100 m 降 6.5 °C”；L69 湿度 `biome.base_moist + shadow + …`（`shadow` 为加项）。
  - `09-寻路与空间索引.md` L183、L210：帆船判定 `flow_dir & 0x1F >= 12` 判内河。
  - `04-气候与生态.md` L37–44 与 03 L59–70 的字段冲突见 BL-C-01。
- **既有裁决**：
  - **D-01**：`flow_dir` 低 5 位为河流等级（level=0 表示无下游、方向位清零；禁止 `8<<5` 溢出写法）；`flow_dir` 为热层字段（偏移 13）。
  - **D-07**：群系为“后者覆盖”有序表（`rocky-wasteland` 必须首位；04 草案“第一匹配”写法须改）；随机统一 hash 派生。
  - **D-08**：采用轻物理 + 数据表群系为主；`flow_dir` 编码与群系语义按 D-01/D-07 修正。
  - 细则（建议追认，来自 **R-WG §1.3**）：以 03 的 `flow_dir` + `rehydro` 为唯一水文；派生 `RiverClass`（None/Creek/Trunk/Great/Mega，阈值 `T/3T/9T/27T`，`flux_est = 1 << (flow_dir & 0x1F)`，`T = (land/300).clamp(64,4096)` 写入 `WorldMap.gen_t`）；删除 04 的“400 tick 水位 −1”与 `flow 0–4`；风场由 `climate.ron` 的 `wind.dir`（默认 West）驱动，写入 `WorldHeader.wind_dir`；生成期与编辑期共用唯一 `sweep_line`；湿度统一 `moist = clamp(moist_base + coast_bonus + river_bonus − shadow_s, 0, 255)`，`biome.base_moist` 不再参与 `moist` 计算；09 改 `RiverClass` 判定。
- **适用章节**：03、04、08、09、19、21。
- **执行要求**：
  1. 03 为水文唯一 owner：保留 `flow_dir` + `rehydro` 骨架；§2.3 的 `flow_dir` 位定义按 D-01 改写（高 3 位方向 0–7；低 5 位 level；level=0 → 整字节 `0x00`，方向位清零；删除“方向码 8=无下游”及任何 `8<<5` 写法）；§4.6 的 `T` 写入 `WorldMap.gen_t` 并在 `WorldHeader` 记录生成参数（`gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode`）。
  2. 新增/登记派生函数 `river_class(flow_dir_or_flux, gen_t) -> RiverClass`（不落盘），放 `wb_world::hydro`；04 的 `flow 0–4` 语义映射为 0=None、1=Creek、2=Trunk、3=Great、4=Mega。
  3. 04 §3.2 删除“切断河道不恢复、下游每 400 tick 水位 −1”整段：改为“编辑触发 `rehydro`（自适应半径 24→48→96→128→全图、溢出检测、分帧 `HydroJob`，小编辑 ≤2 ms、大编辑 ≤3 tick 可见）；未触发 `rehydro` 的纯视觉改动不改流量；运行时只读 `RiverClass` 做游泳/航行速度修正（None 0 / Creek −1 / Trunk −2 / Great −3 或百分比）与结冰阈值（`level ≥ 1` 时 `river_freeze_c = −4 °C`，静水 `≤ −2 °C`）”。
  4. 04 §2.4 删除“由 `hash(world_seed, "wind")` 四选一”：主风向唯一来源 `climate.ron: wind.dir`（默认 `West`），入 `WorldHeader.wind_dir`；每 64×64 块 ±30° 摆动保留但只影响火蔓延/气味偏置，用 `stream(seed, WIND, bx, by, tick>>7, salt)` 派生（见 BL-C-08），不得改变雨影扫描方向。3 风带（`wind_belts.ron`）列 P1 可选，v1 不做。
  5. 03 §4.9 与 04 §2.3 雨影合并为唯一实现 `wb_world::climate::sweep::sweep_line`：生成期每行扫一次输出 `shadow`（`i8`），3 行 `(1,2,1)/4` 平滑仅生成期做；编辑期只对 `dirty_lines` 从 `max(0, x0−1)` 扫到收敛（`CONVERGE_RUNS = 8`），`moist += new_shadow − old_shadow`；运行时不另做平滑（除非实测条纹，预留第二步）。
  6. 湿度公式按 R-WG §1.3.4 统一：`moist_base = 110 + 90*n_m`；`biome.base_moist` 从 `moist` 计算中删除（只可作生态查询参考）；天气/火的 `rain_offset/dry_offset` 直接加减到 `moist`、不另存。
  7. 09 L183/L210 改为 `is_inland_river(cell)`（`FRESH` 且 `river_class ≥ Trunk`），删除 `>= 12` 硬编码；航行/结冰阈值统一引 `RiverClass`。
  8. 温度统一为一个 `temperature()` 函数（陆地用 `lapse = 0.35 °C/m`，水格用 `water_moderation`，`sea_dist` 仅做陆地近海缓冲，默认 8 格）；删除 04 L56 的“每 100 m 降 6.5 °C”并改为引用 `worldgen.ron: lapse_c_per_m`（R-WG 衍生 D-01，建议主进程一并追认）。
  9. 群系有序表按 D-07“后者覆盖”，`rocky-wasteland` 置首（04 现写“第一匹配”处改）。
- **重访触发**：实现 3 风带/随机风向风格时；`rehydro` 实测超出 ≤2 ms/≤3 tick 预算；跨平台 `content_hash` 因超越函数不一致；`gen_t` 随陆地面积波动的分级出现边界抖动（需复核 `T/3T/9T/27T` 阈值表）。
- **状态**：**已裁决**（核心：D-01/D-07/D-08）；风场/雨影/湿度细则与 `lapse` 统一为建议裁决，待主进程追认。

---

### BL-C-04 领土两层语义（对应 C-04｜严重｜待裁决·建议裁决）

- **议题**：08 用 `Chunk.owner`（RealmId，实际控制）+ `Field.settlement_owner`（SettlementId，行政边界，另加 `dist`）两层；02/03 的 `Chunk` 只有 `owner`；11 的图层只有单一“疆域”。
- **冲突各方（草案文件:行号）**：
  - `08-文明经济与政权.md` L483–512 §10：`struct Field { dist: Vec<u8>, settlement_owner: Vec<u32>, stats }`（L489）；L512“`Chunk.owner: [u32]` 存 RealmId，0 表示无主，是实际控制；`Field.settlement_owner` 存 SettlementId，是行政边界粒度；两者可以不一致；每格成本 `dist` 1 B + `settlement_owner` 4 B，加上 `Chunk` 已有 `owner` 4 B 共 9 B/格；新增 5 B 必须在架构笔记登记”。
  - `02-技术栈与架构.md` L121–137：`owner: [u32; CHUNK*CHUNK]` 已存在（L129）。
  - `03-世界生成与地形.md` L456–463：`Chunk` 无 `Field`、无 `settlement_owner`、无 `dist`。
  - `11-UI与图标设计规范.md` L89–102 §1.4：左侧图层 8 项含“关闭”→ 仅 7 个图层，其中只有一项 `icon_layer_realm`“疆域”。
  - `00-总纲要.md` L66 §2.1 已写“疆域字段：领土归属复用 `Chunk.owner: u32`（RealmId，0 无主）；传播距离 `dist` 是重算缓存，不落盘、不占每格预算”。
- **既有裁决**：无直接裁决；A-01 已写“`settlement_owner`/`dist` 入领土稀疏层”；R-WG §1.1.3 已给暖层 `territory (u32 + u8)`（仅 `settlement_owner` 入档、`dist` 重算，仅有聚落的块分配）；R-HL §08 给“疆域保留硬归属 Dijkstra + 稀疏 `ProminenceCell`（仅多政体/边疆格，成对 delta，≥500‰ 改写 owner）”；R1_CHAPTER_BRIEFS §1.7 将该条列为“按基线建议执行”。
- **建议裁决（待主进程确认）**：
  1. `Chunk.owner: u32`（RealmId，0 无主）为**实际控制**的唯一权威，位于热层偏移 8–11，入档、入 `world_hash`、归 03 注册表（逻辑 owner 为 08 的疆域算法、存储归 03）。
  2. **行政边界**用暖层稀疏 `TerritoryChunk`（仅含聚落/声索的块按块分配）：`settlement_owner: SettlementId(u32)` 入档；`dist: u8` 为 Dijkstra 传播缓存，不落盘、读档与 `rehydro` 后重算；每格暖层成本 5 B 只计入暖层预算，不计入热层 16 B。
  3. 08 §10 的 `Field` 更名 `TerritoryField`（与 09/19 的 `*Field` 热/气流场区分），Dijkstra 结果写入 `TerritoryChunk`；聚落被占但政权未建立时允许 `settlement_owner ≠ 0` 且 `owner == 0`（保留现语义）。
  4. 11 图层总表拆出三项（或在“疆域”层设三档）：**实际控制**（`Chunk.owner`）、**行政边界**（`TerritoryChunk.settlement_owner` + 条约）、**无主地**（`Chunk.owner == 0` 着色，08 §11 已有“实际控制 / 行政边界 / 无主地三套”）；“声索”若单列，只能由外交/条数据驱动（08），不得引入新每格字段。
  5. `ProminenceCell`（普罗米能斯/多政体边疆格稀疏层，成对 delta）列为 M12+ 可选扩展，首版不进热层也不进首版存档；其数值阈值（≥500‰ 改写 owner）以 R-HL 为准并标 `[待验证]`。
- **适用章节**：00、08、10、11、12、13、22。
- **执行要求**：00 §2.1 增行“`Chunk.owner` 热层（偏移 8–11，RealmId 实际控制）；`TerritoryChunk.settlement_owner` 暖层稀疏（入档）、`dist` 派生不落盘”；08 §10 重写为“两层语义 + 暖层 `TerritoryChunk` + 不占每格热预算”；11 §1.4 与 §3.2 增/拆图层与面板数据源；10 只说“读图层数据源，不自建数组”；12 段 18/暖层说明与 08 对齐（见 §4.6）；R1 08 章写“不得新增每格字段”。
- **重访触发**：需要按省/宗教/文化分层的行政图（省份为 M12+ 可选扩展）；暖层 `TerritoryChunk` 实测分配率过高；`owner` 需支持多政权声索并存（→ 才评估 `ProminenceCell`）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认；R1 先按本建议执行）。

---

### BL-C-05 `Where/Presence` 命名与位置（对应 C-05｜中｜待裁决·建议裁决）

- **议题**：02 写字段 `where: Where`，06 写 `where_: Vec<Where>` 并定义 `Presence`，05 用 `layer/altitude` 另立一套；`Presence` 同形但未写清与 `Where` 的关系。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L163 §3.5.2：“`where: Where { Ground(Cell, Layer), Aboard(VesselId), Inside(BuildId) }`；`presence: Presence { Settled, InTransit, Homeless }`；09 空间桶永远按物理位置（where 解析出的 x/y/layer）建索引”。
  - `06-人类个体与家庭.md` L42–45 §1.2：`where_: Vec<Where>`、`presence: Vec<Presence>`；L51 `pub enum Presence { Settled, InTransit, Homeless }`；L54“`Where` 与 `Presence` 正交……`where_` 是唯一位置来源”；L58 不变量 I3/I4。
  - `05-生物与神话生物AI.md` L54：`Fauna` 列含 `x, y, layer, … altitude, heading …`；L276–280 §5.4：Air/Sky 层规则、`altitude: u16`（米）、`altitude ≥ 150` 为 Sky；未出现 `Where/Presence`。
  - `00-总纲要.md` L60 §2.1：定义处写“`Where / Presence` | 02 §3.5.2 / 06”。
- **既有裁决**：无；R1_CHAPTER_BRIEFS §1.7 列为按建议执行。
- **建议裁决（待主进程确认）**：
  1. `where_` 字段名与 `Where`/`Presence` 两个枚举由 **06 §1.2 唯一 owner**（Rust 保留字 `where` 不能作字段名，统一用 `where_` 并加注）；02 §3.5.2 把 `where: Where` 改为 `where_: Where`，只保留“空间桶按 `where_` 解析出的 `x/y/layer` 建索引”的引用句，删本地的 `Presence` 定义，改为“见 06 §1.2”。
  2. `Layer`（地面/水中/水底/空中/洞穴/浮岛，00 L46 坐标系行）枚举归 `wb_core`（与 `Cell`、`Where` 同 crate 的纯类型），`Where::Ground(Cell, Layer)` 引用它。
  3. 05 的飞行高度归入 `Where::Air { cell: Cell, altitude: u16 }` 语义：`Where` 增 `Air` 变体（供 05/09/21 解析空中目标的物理位置）；`Fauna` 可保留 `altitude` 派生列但位置解析以 `Where` 为准；`Presence` 仅用于人（`Roster`），`Fauna` 不设 `Presence`（动物无“归属账”）。
  4. 00 §2.1 该行“定义处”改为“06 §1.2（02 §3.5.2 引用）”；06/09 的不变量 I3（`where_[s].to_cell() == (x[s], y[s])`）在 L1 门禁中保留。
- **适用章节**：00、02、05、06、09、25（观察器显示位置）。
- **执行要求**：06 §1.2 在 `Where` 定义处增 `Air { cell, altitude }` 与 owner 注记；02/00 按上改；05 §1.2/§5.4 注明“空中位置经 `Where::Air` 解析”；09 §1 只用 `where_.to_cell()/layer`，不得自建第二套位置表。
- **重访触发**：05 出现类似“归属/迁徙”状态字段；多 Z 层（洞穴/浮岛，R-SA Q-09）需要 `Where` 扩展时；若 `Where` 需序列化为存档热列，评估位宽。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-06 “后台切片”与单线程确定性（对应 C-06｜中｜待裁决·建议裁决）

- **议题**：09 写“超过 1 ms 的切片放后台、下一 tick 继续”，13 写“模拟独占一个线程”，02 写“并行阶段只产生 Intent”；后台切片是否在工作线程、是否延迟到下一 tick、如何保证与线程数无关均未定义。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L171–172 §4：`3 perception（rayon，按分区）`、`4 planning（rayon）`；L185–189：并行阶段只写分区 `Intent` 缓冲、不修改共享状态；合并顺序固定。
  - `09-寻路与空间索引.md` L364 §6：“分帧：256² 区域的 Dijkstra 最多 65 k 格，单次 ≤8 ms；超过 1 ms 的工作切片放后台、下一 tick 继续，期间个体用上一次有效流场或短程 A*。”
  - `13-性能工程与基准.md` L18 §1.2：“模拟独占一个线程（02 §4），所以单步预算直接决定倍率上限”；L115 每帧只在预算内跑整数步。
  - `12-确定性存档与重放.md` L44：阶段 3、4 可并行；阶段 1、2、5、6、7、8 串行；阶段 2 的并行仅限“按空间块各写各的脏格”。
- **既有裁决**：D-06（寻路默认“同模拟线程跨 tick 分帧 + 发布式只读”；`A* poll(384/2048)`；`1 ms/tick` PathQueue）；D-02（活跃块积分须等价测试）；INBOX theme-11 冲突（2026-12-17T19:10）：**预算按墙钟还是按固定工作量必须统一——影响裁决/回放的预算必须是固定工作量（节点数/条数/瓦片数），墙钟预算只作遥测/展示层守卫**；PB §6.3 禁止清单第 6 条（不得写成“后台线程写世界”）。
- **建议裁决（待主进程确认）**：
  1. 术语统一：删除“后台切片”措辞，全部改为“**同模拟线程内的跨 tick 分帧状态机**（固定工作量预算：如 A* 384/2048 扩展、每 tick 256 请求、`SLICE_EXPANSIONS=64`、`MAX_PENDING_REQUESTS=4096`、每实体在途 ≤1、退避 5–60 tick、黑名单 180 tick、`FLOW_CACHE_MAX=8`），下一 tick 从上次游标续跑；期间使用上一次有效发布结果或短程降级”。
  2. **不得另开线程写世界**；rayon 只允许在阶段 2（按空间块各写各的脏格、双缓冲 `cur→next`）、阶段 3、4（只读输入 → 各自分区 `Intent` 缓冲）内部使用；阶段 1/5/6/7/8/9 串行；并行结果须与串行逐字节一致（原型 EV-P16 已证 CA 并行与串行一致）。
  3. **墙钟预算只作两类用途**：UI/主线程响应守卫（每帧 8 ms 内跑整数步、欠账显示）、基准/遥测阈值；不得决定某 tick 完成多少工作量（完成度只由固定工作量决定）。
  4. 迭代中禁止增删实体/列，统一走 `DeferredOps`（R-SA SA-03），在阶段 6/8 统一应用。
  5. 13 §2/§4 与 09 §6 的“1 ms”“8 ms”改写为“工作量预算 + 目标墙钟 P95（仅遥测）”。
- **适用章节**：02、09、13、23（联机的命令预算同口径）。
- **执行要求**：02 §4 增一段“并行边界与后台切片口径”；09 §6 把“放后台”改“同线程跨 tick 状态机（固定工作量）”；13 §2/§5 增“固定工作量预算表”与墙钟遥测说明；PB §3.6 降级顺序保留；R1 13 章引用 PB §3.3 的 PathQueue 与 planning 预算冲突（GAP-P17）仍列为开放问题。
- **重访触发**：整机基准显示单线程仍无法在预算内完成（→ 评估新增只读并行阶段，但不得改变结果）；联机锁步落地（D-04 P2）后复核；若未来引入专用 I/O 线程（存档异步写），须限定只写独立副本、写前快照，不共享模拟状态。
- **状态**：**待裁决**（建议裁决如上，待主进程确认；与 D-02/D-06 及 INBOX theme-11 一致，建议追认）。

---

### BL-C-07 类型与字段在各文“各自声明”（对应 C-07｜严重｜待裁决·建议裁决）

- **议题**：核心结构在 02 只有一份简表或根本没有，04/05/08 各自给 `Chunk`/`Fauna`/`Field`/`Battle` 等加字段或新类型，跨文档无单一登记处。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L121–137：`WorldMap { w, h, chunks, seed, revision }` 无 `log/gen_t/river_flow`；L157–159 §3.5.1：`Fauna` 字段 `ids/gen/alive/x/y/layer/kind/hunger/energy/health/action/intent/target/home_den`（16 个）。
  - `03-世界生成与地形.md` L456–463 §6 `Chunk` 无 04 的 `state/recover/grazed/shadow`；L267 `WorldMap.gen_t` 未进 02 的 `WorldMap`。
  - `04-气候与生态.md` L41–44 直接给 `Chunk` 加 4 字段；L46 `WorldMap.river_flow`。
  - `05-生物与神话生物AI.md` L54：`Fauna` 要 `wound/altitude/heading/belief/goal` 并提 `MythState`；L316 `altitude: u16`；L321 `Event::Myth`。
  - `06-人类个体与家庭.md` L42–51：`Roster`/`Where`/`Presence`；L107 `CompactArchive`。
  - `07-劳动建造与物流.md` L20–31 `Location`/`Receipt`；L36 `Receipt`；L49 `transfer`。
  - `08-文明经济与政权.md` L21 新 ID 清单（`SettlementId/RealmId/MotionId/ArmyId/BattleId/TreatyId/CultureId/FaithId/SkillId/TechId`）；L390 `Battle`；L489 `Field`；未登记 `BuildSite/MaterialLedger/Vessel/Treaty/Motion/Army`。
  - `09-寻路与空间索引.md`：`PassGrid/Reach/Wake` 等未在 02 登记。
- **既有裁决**：D-03（内核显式 SoA + 世代槽位 + 稳定 u64 ID + 固定阶段管线；`wb_api` 为纯类型契约 crate）；R-SA SA-04/Q-05 建议 02 增设“类型登记簿”附录；R1_CHAPTER_BRIEFS §2.3 要求 02 新增类型登记簿附录。
- **建议裁决（待主进程确认）**：
  1. 02 新增附录 **《类型登记簿（Type Registry）》**，为唯一真源；表列固定为：`类型 | owner 章 | 定义位置 | 字段/关键列 | 位宽/定点 | 是否入档（段号）| 是否入 world_hash | 引入版本`。
  2. **每个核心结构只在一处定义（owner），其它章只引用**；冲突时以 owner 章为准。建议 owner 表见 §4.7（要点：`Chunk/CellFields/WorldMap/Where/Layer` → 03/06/02；`Roster/Where/Presence/DeathCause 说明` → 06；`Fauna/MythState/CreatureDef` → 05/20；`Location/Item/Receipt/Transfer/Reservation` → 07/02；`TerritoryField/Realm/Treaty/Motion/Army/Battle/Market` → 08；`PassGrid/Reach/Wake` → 09；`WeatherState/WeatherCell/Hazard/PowerOp` → 21；`ElemChunk` → 19；`SystemId` → `wb_core::sys`（12 发布总表）；纯跨库类型 `FrameDelta/PowerOp/Receipt/RefuseReason` → `wb_api`）。
  3. 融合纪律：先改登记簿再改正文；任何字段新增/改名/改位宽须在同一次修改里更新登记簿对应行并全文本章搜索替换；R2/R3 用脚本比对（搜索 `struct Chunk`、`Fauna`、`Field`、`Where`、`DeathCause`、`SystemId::`）发现第二定义即判 FAIL。
  4. 02 `WorldMap` 增 `gen_t: u32`（记录 `T`，见 BL-C-03）；不增 `river_flow`；`edit_log` 不设（编辑历史见 BL-C-20/12 §9）；`Fauna` 字段以 05 与登记簿为准并补齐 `wound/altitude/heading/goal/dest/nest` 等列（与 05 L54 对齐）；`MythState` 由 05 owner。
  5. 未在 02 露面的类型（`BuildSite/MaterialLedger/Vessel/Treaty/Motion/Army/Battle/PassGrid/Reach/Wake/WeatherState/Hazard/ElemChunk` 等）由各 owner 章补一行进登记簿即可，不再各自造第二个定义。
- **适用章节**：00、02、03、04、05、06、07、08、09、12、20。
- **执行要求**：02 R1 稿必须含该附录（≥30 行，覆盖上述类型）；各章新增结构体首行注明 `owner: NN`；R1 回执报告 `types_registered=<n>`；R2 检查项按 R1_CHAPTER_BRIEFS §4.1 的“唯一 owner”脚本执行。
- **重访触发**：新增跨章类型或字段；类型登记簿出现两处定义；`wb_api` 与 `wb_sim` 类型归属争议（按 D-09：纯类型放 `wb_api`）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-08 `SystemId` 枚举不全（对应 C-08｜中｜待裁决·建议裁决）

- **议题**：12 §2 只登记 11 个 `SystemId`，但 03/04/05/06/08 用了更多名字与大小写不一致的常量；04 的风场不走 `stream()` 而走 `hash(world_seed,"wind")`。
- **冲突各方（草案文件:行号）**：
  - `12-确定性存档与重放.md` L87–99 §2：`SystemId(pub u16)` 常量 1–11：`PERCEPTION/PLANNING/ADJUDICATE/MOVE/ECONOMY/REALM/BATTLE/TERRITORY/FIRE/CLIMATE/ECOLOGY`；L36–41 阶段表用 `sys::FIRE/CLIMATE/PERCEPTION/PLANNING/ADJUDICATE/MOVE/ECONOMY/REALM`。
  - `03-世界生成与地形.md` L134：`stream(seed, SystemId::WorldGen, 0, 0, step)`。
  - `04-气候与生态.md` L222：`SystemId::Fire`（大小写与 12 的 `FIRE` 不一致）；L120：`hash(world_seed, "wind")`、`hash(seed, Wind, bx, by, tick >> 7)`。
  - `05-生物与神话生物AI.md` L292：`SystemId::Steer`。
  - `06-人类个体与家庭.md` L540：`w.rng.draw(SystemId::Ignite, c.to_u64(), 0, 0)`。
  - `08-文明经济与政权.md` L185：`SystemId::CULTURE`；L220 `SystemId::REALM`；L243 `SystemId::REALM_JOIN`；L394 `SystemId::BATTLE`。
  - 基线还点名 `TREATY`（08）与 `Wind`（04 §2.4）。
- **既有裁决**：无直接裁决；D-03 定“固定阶段管线 + 定向事件”；R-SA SA-04/SA-07 建议 `SystemId` 总表由 `wb_core::sys` 一处登记、追加不复用；R-WX WX-33/WX-42 建议 `SystemId` 预留 12–16：`WEATHER/HAZARD/POWER/FAITH/DOOM`；R1_CHAPTER_BRIEFS §1.7 “C-08 `SystemId` 全大写总表由 `wb_core::sys` 登记”。
- **建议裁决（待主进程确认）**：见 §4.2 完整编号表（1–11 沿用 12 §2 不重排；12–16 按 R-WX 预留；17–30 为追加；31–63 预留）。关键点：
  1. 12 §2 改为“`SystemId` 总表由 `wb_core::sys` 一处登记、常量名全大写、清单随字段增长；新增只能追加、不得复用编号；其它章只引用，不在文档中另定义第二份表”。
  2. `SystemId::Fire` → `FIRE`（9）；`hash(world_seed, "wind")` 与 `hash(seed, Wind, bx, by, tick>>7)` 改走 `stream(seed, WIND, 0, 0, wind_dir_tag)` 与 `stream(seed, WIND, bx, by, tick>>7, salt)`（`WIND` = 19）；`Wind` 也登记（不另立名字）。
  3. `WorldGen`=17、`STEER`=18、`CULTURE`=20、`REALM_JOIN`=21、`TREATY`=22、`SPAWN`=23、`IGNITE`=24（06 §4.4 火种户抽样，保留现名；如需更名须在 06 章全文替换并更新登记表）、`COMBAT`=25、`PATH_TIE`=26、`RTSIM`=27、`LIFE_EVENT`=28、`RUMOR`=29、`CONTENT_GEN`=30。
  4. 00 §2.1 增“`SystemId` 总表（见 §4.2 / 12 §2）”；R1 02/12 稿必须包含完整表。
- **适用章节**：02、03、04、05、06、08、12、21、23。
- **执行要求**：12 §2 替换 11 常量块为总表并加“追加规则”一句；03 L134、04 L222/L120、05 L292、06 L540、08 L185/L220/L243/L394 全部改用总表常量；任何新调用点先查表再引用；`wb_core::sys` 单元测试断言编号唯一且连续（`1..=30`）。
- **重访触发**：新增系统需要独立随机流；R1.5/新增章出现未登记常量；联机/哈希排查需要细分流（可追加但不得改旧号）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-09 随机流 salt 计数器（对应 C-09｜中｜待裁决·建议裁决）

- **议题**：12 §2 第 3 条要求“同一 `(system, entity, tick)` 多次调用用单调计数器作 `salt`，计数器入档”，但 `stream(seed, sys, entity, tick, salt: u64)` 的签名没有计数器，用同一 `salt` 两次会得到同一串随机数；“入档”也与无状态流设计相冲突。
- **冲突各方（草案文件:行号）**：
  - `12-确定性存档与重放.md` L101–105 §2：`pub fn stream(seed, sys, entity, tick, salt: u64) -> Rng`（`splitmix64(z ^ salt*… )` 派生）；L111“禁止浮点随机进入裁决”；L113 规则 3“每个调用点一个固定 `salt`；同一 `(system, entity, tick)` 在同一步被调用多次时用单调计数器作 `salt`，**计数器本身入档（§6 第 17 段）**”；L279 段 17“随机状态（`world_seed`、各系统 `salt` 计数器）”。
  - `05-生物与神话生物AI.md` L12、`02-技术栈与架构.md` L189、`00-总纲要.md` L50 均写 `stream(seed, SystemId, EntityId, tick, salt)` 五参数签名。
  - `04-气候与生态.md` L222：`rng::u01(seed, SystemId::Fire, hash3(x,y,k), tick, 0)` 以 `hash3` 入 `entity`、`salt=0`；`08-文明经济与政权.md` L220/L243 `salt=0`；L394 `salt=round`。
- **既有裁决**：无直接裁决；R-SA SA-07 建议 `stream_ctr(seed, sys, entity, tick, salt, ctr)` 或 `RngCursor { ctr: u32 }`；D-07 已定“随机统一 hash 派生 + 入档 PRNG 子流”；R1_CHAPTER_BRIEFS §1.7 写“C-09 `stream(seed,sys,entity,tick,salt_tag)` 内部局部计数”。
- **建议裁决（待主进程确认）**：
  1. 签名统一为 `stream(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt_tag: u16) -> Rng`；`salt_tag` 是该**调用点的固定常量**（同一步同一实体同一语义只用一个 tag；不同语义用不同 tag，可登记在各章常量表，如 `TAG_HIT=1, TAG_BITE=2, TAG_CRIT=3`），不是运行期递增计数器。
  2. 同一 `(sys, entity, tick, salt_tag)` 需要连续多个随机数时，**直接在同一 `Rng` 值上顺序消费**（无状态流返回的 `Rng` 内部状态 `s` 本身就是局部流，天然与遍历顺序解耦）；需要“按循环下标独立取样”时用 `stream_ctr(seed, sys, entity, tick, salt_tag, ctr: u16)`，`ctr` 是循环下标/局部序数（由数据决定，纯函数派生，**不入档**）。
  3. 删除 12 L113 的“计数器本身入档”与 L279 段 17 的“各系统 salt 计数器”；段 17 改为“`world_seed` + 入档 PRNG 子流状态（仅 D-07 的入档顺序抽样子流，如 `rng_streams: Vec<RngState>`）+ 可选 `RngCursor` 表（若某系统采用，必须写清楚键与上限）”。
  4. `entity` 仍用稳定 ID（不用槽位）；消耗次数必须与分支无关（12 L115 现有规则保留）。
  5. 04/05/06/08 的调用点逐个核查：`salt=0` 或 `salt=round` 的写法改为 `salt_tag`/局部流；`hash3(x,y,k)` 这类“位置+邻格”可保持入 `entity` 或新增 `CELL` 用途流（见 §4.2 预留）。
- **适用章节**：02、04、05、06、08、12。
- **执行要求**：12 §2 L101–113 按上改写并给出 `stream`/`stream_ctr` 两个签名；12 §6 段 17 改写（并与 BL-C-26 段表联动）；05/06/08 的 `salt` 参数改 `salt_tag`，新增 tag 常量须登记；`wb_core::rng` 提供冻结测试向量（前 4 个输出 + `below` 边界 + 同键一致）。
- **重访触发**：某系统需要“跨 tick 持久的顺序 PRNG”时（→ 归入段 17 入档子流）；联机/回放发现 salt 冲突导致同流；`Rng` 算法或版本升级需冻结向量重测。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-10 需求尺度不一致（对应 C-10｜中｜待裁决·建议裁决）

- **议题**：人的 `hunger/energy/health/social` 是 0–100 `f32`，动物的 `hunger/energy` 是 0–1 Q12（4096=1.0），`safety` 是派生 float 不入 SoA——同一循环里两套单位、两种类型。
- **冲突各方（草案文件:行号）**：
  - `06-人类个体与家庭.md` L45 §1.2：`hunger/energy/health/social: Vec<f32>`；L128–131 §3.1：`hunger` 0 饱–100 饿极、`safety` 0 危险–100 安全（派生不存储，L134）；L140–141 `hunger = (hunger + rate).min(100.0)`、`if hunger >= 100.0 { health -= 1.0 }`；L146 查表（0–100 分桶：100/80/60/40/20/5）；L176 阈值 `hunger < 40.0 && energy > 50.0`；L204 数据表阈值 `eat_threshold: 55.0`；L259 `hunger < 60.0`。
  - `05-生物与神话生物AI.md` L153–163 §3.1：`hunger/energy/safety/social` 为 Q12 `i32`（4096 = 1.0），`[0, 4096]`；L170–171 阈值 `hunger ≥ 0.35/0.20/0.30/0.10`；`safety` 是需求向量成员（与 06 的“派生不存”不同）。
  - `02-技术栈与架构.md` §3.3：`Roster` 用 `f32`。
- **既有裁决**：无直接裁决；R-WG §1.2 浮点替换表建议 `hunger/energy/health: u16`（0–1000 或 0–100）；R-HL §06 建议“需求 0–100 f32 → Q12 `u16`，查表、整数裁决”；D-02 与 BL-C-02 已定“裁决只许整数/定点/查表”。
- **建议裁决（待主进程确认）**：
  1. 存量需求（`hunger/energy/health/social`）统一为 **Q12 `u16`**（0–4096，4096 = 1.0 = 满/极），`Roster` 与 `Fauna` 共用同一语义与类型；`health` 0 = 死亡、4096 = 满。
  2. `safety` 保持**派生不存储**（06 L134 口径）：它是感知层每步计算的流量，不占列；05 的需求向量改用“派生标量入效用公式”，不写回 SoA。
  3. 06 的 0–100 阈值/表换算为 Q12 常量（四舍五入 `×4096/100`）：饿极 100→4096；表断点 80/60/40/20/5→3277/2458/1638/819/205；`eat_threshold 55→2253`；`health > 60→2458`；`energy > 50→2048`；`d -= 1.0` 改 Q12 步长（如每 tick 41 ≈ 1%）；饱和曲线与 `urgency_*` 全部查 LUT（`&'static [u16; …]` 或 RON 表）。
  4. 05 的阈值小数（0.35/0.20/0.30/0.10 等）写成千分比或 Q12 常量（0.35→1434、0.20→819、0.30→1229、0.10→410），两章共用 `needs.ron` 数据表。
  5. 00 §2.1 登记“需求字段：Q12 `u16`[0,4096]，`Roster`/`Fauna` 同语义；`safety` 派生不存”。
  6. 07 派工/08 家庭与税收消费对 `hunger` 的读取一律引用 Q12 类型，不再出现 `f32`。
- **适用章节**：02、05、06、07、08。
- **执行要求**：06 §1.2/§3 全列改 `u16` 并换常量表；05 §3.1 类型由 `i32` 改 `u16`（或保留 `i32` 但值域 [0,4096]，二选一必须在 02 登记簿统一——本裁决取 `u16`）；两章阈值表互相引用 `needs.ron`；R2 脚本搜索 `hunger.*f32` 应为 0。
- **重访触发**：需要更高精度（如 Q16）或负数需求（如 `morale` 可负）；若 MOD/脚本需要浮点视图，由 `wb_api` 只读视图换算，不改内核类型。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-11 分频周期散落（对应 C-11｜中｜待裁决·建议裁决）

- **议题**：同一系统的更新周期在 04/06/08/12/13 多处各自定义（生态 4 vs 植被 10；家庭 8 vs 生育 `h%4` 与 40 tick；经济 40 一致），没有“分频注册表”。
- **冲突各方（草案文件:行号）**：
  - `04-气候与生态.md` L29–32 §1.1：年 400 tick；季节每 100 tick 切换（块轮询 32/64 tick）；植被再生每 10 tick 仅活跃块；L126 §2.5 活跃块判定；L259 “每 10 tick”植被再生、`grazed` 每 10 tick 减 1。
  - `06-人类个体与家庭.md` L269 §4.4：生育 `base_rate` 每 40 tick，结算分频 `h % 4 == (tick / 40) % 4`。
  - `08-文明经济与政权.md` L54 §2：经济周期固定 40 tick，阶段 7 执行；L310 议案每 120 tick、最多六项；L261 征服密谋每 40 tick；L176–177 文化传播每周期。
  - `13-性能工程与基准.md` L194–201 §5：移动/火/水/战斗 1；感知 2–4（按物种）；生态（进食、繁殖、生长）4（`chunk_index % 4`）；家庭 8（`household_id % 8`）；聚落 16（`settlement_id % 16`）；政权 40（`realm_id % 40`）；统计面板 25 帧（仅视图）。
  - `12-确定性存档与重放.md` L29–43 §1：每 tick 固定八阶段；L52–57 截止点（经济/议案/战斗/疆域每 40 tick）。
  - `R-WG §3.9`：火 1、元素层 1、植被再生 10、采食衰减 10、水深/枯水/冰态 10+季节、温度/季节 100、`ClimateGrid` 100、雨影事件驱动、承载力缓存季节、生态事件检查 100/400、账本结算 400、远区积分 8（按块错相）。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 “C-11 分频注册表唯一来源 13 章”；D-05 定经济 40 tick；R-HL 建议“全项目分频与预算注册表（C-11，以 13 §5 为唯一来源并扩表）”。
- **建议裁决（待主进程确认）**：
  1. 13 §5 升级为 **《全项目分频注册表》**，列固定为：`系统（owner 章/SystemId）| 周期（tick）| 相位/错峰函数 | 范围（活跃块/全图/区域）| 来源·修订`；其它章只引用，不再写“每 N tick”为第二来源；周期与相位常量入 `wb_data` 并计入 `data_hash`。
  2. 初始统一值（合并 13 §5 与 R-WG §3.9，冲突项按此表）：移动/火/水/战斗 1；元素层 CA 1（活跃块）；空气/热粗格 1（活跃块）/4（低频）；植被再生 10；采食衰减 10；水深/枯水/冰态 10 + 季节切换；温度/季节 100（块轮询 32/64 tick）；`ClimateGrid` 100；雨影/湿度编辑事件驱动；`rehydro` 事件驱动；承载力缓存季节/脏块；生态事件检查 100（季）/400（年）；账本结算 400；感知 2–4（按物种 `entity_id % period`，相位由 `hash(seed, PLANNING, entity)` 派生，见 R-SA）；家庭/需求结算 8（`household_id % 8`）；**生育 40 tick**（相位 `household_id % 8`，与 06 L269 的“每 40 tick 基准概率”一致，06 的 `h % 4 == (tick/40) % 4` 改写为注册表相位）；聚落 16（`settlement_id % 16`）；经济 40；议案复核 40 / 发起每 120 tick（08）；政权 40（`realm_id % 40`）；天气体平流 8、全球天气态 8（21 章）；信仰 100、末日 40（21 章）；远区积分 8（按块错相）；统计面板 25 帧仅视图。
  3. 12 §1 的八阶段是“每 tick 必走”的阶段序列；周期系统在阶段 7 `Cycle`（以及阶段 2 环境）内按注册表的 `due(sys, tick)` 执行；`due()` 为 `(SystemId, tick)` 纯函数。
  4. 分频/错峰必须配“累计 dt 或 `discrete_chance`”语义以免改变每秒事件率（C-03 裁决），并写入 05/13 注释。
- **适用章节**：04、06、08、12、13、19、21、22。
- **执行要求**：13 §5 替换为注册表（含上表）；04 §1.1、06 §4.4、08 §2 中周期句改为“引 13 §5 注册表第 N 行”；12 §1 加一句“阶段 7 内按注册表分频”；R2 脚本核对“每 N tick”表述与注册表一致。
- **重访触发**：M1/M13 实测显示某周期过密或过疏；新增系统（元素/天气/信仰/LLM）；联机锁步需要统一 tick 预算时。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-12 面板字段超出模型（对应 C-12｜中｜已裁决）

- **议题**：11 要显示“财政：税率、国库、年收支；稳定：稳定度、不满来源、最近叛乱；文化：主信仰”，08 只有忠诚/饥荒/科技/外交与文化传播，没有税率/国库/稳定度/信仰结算。
- **冲突各方（草案文件:行号）**：
  - `11-UI与图标设计规范.md` L215–239 §3.1/§3.2：聚落面板“所属政权、关系、税率”（L225）；政权面板“财政：税率、国库、年收支”（L237）、“稳定：稳定度、不满来源、最近叛乱”（L238）、“文化：主信仰、主流技艺、传播来源”（L239）。
  - `08-文明经济与政权.md` 全文：L168–198 §4 只有文化/信仰/技艺的传播路径（L170 每人携带 `culture/faith/skills`，无 `FaithState/Favor` 结算）；L460 rollback 表出现 `TaxLedger`/`final_treasury` 但正文无税收/国库/稳定度章节；L54 经济仅补货与分口粮。
- **既有裁决**：**D-05**（经济模型）：T0 库存池 + 数据配方 + 最低库存派单（40 tick，`floor/target/ceiling/custody`）→ T1 每聚落 `Market`（16 商品定长 `GoodMap`）+ 供需反馈价格（Q12，alice speed 0.02、smoothing 0.0075、置信度 +1/365、期望/实际双概率）→ T2 Coin 普通商品 + 价差商队 → **T3 税—国库—稳定度**；不做一般均衡；运行期经济必须 tick。D-05 隐含“08 必须补 T3（税/国库/稳定度）”，本裁决据此落到 08 而非删 11 字段。
- **适用章节**：08、11、21、22、26。
- **执行要求**：
  1. 08 新增 §2C/§2D（或按 08 R1 任务卡的 §2A–§2D 结构）：T3 财政（税种：人头/土地/贸易/关税；税率 0–30% 由政权设定；每 400 tick 征收，走 `transfer` 入国库；`TaxLedger` 记录未征 `written_off` 与 `final_treasury`）；`Treasury`（国库余额与年收支）；`Stability`（目标 + 惯性 0.8/0.2 + 软饱和，不满来源列表，最近叛乱事件 ID）；数据表待 R-HL 的 `TaxLedger` 设计（R-HL §08）。
  2. 信仰：08 §4 保留传播路径；补 `FaithState { favor: BTreeMap<FaithId, i16>, last_ritual, faiths_alive }` 与信仰结算（归 08 §4 或 21 章，二者择一作 owner；建议主信仰/崇拜归 08 §4，神力/天谴/末日归 21 章，字段名统一）。11 面板“主信仰”引用该 owner。
  3. 11 §3.2 不删字段，改为给每项标注“数据源 owner 章”（财政→08 T3；稳定→08 T3；主信仰→08 §4/21；税率→08）；在 08 补齐前写 `[待 08 补]` 并在 11 开放问题登记。
  4. 时间线：T1–T3 按 D-05 分层，T3 属 M12+ 目标（R-HL Q-HC-01），但 08 R1 必须给出结构与字段（不得写成“已实现”）。
- **重访触发**：税制/稳定度公式需实测平衡；若信仰结算划给 21 章导致 11 面板读两章，需在 00 §2.1 明确 owner。
- **状态**：**已裁决**（D-05；信仰结算落点为建议，待主进程在 08/21 之间确认 owner）。

---

### BL-C-13 图层数量三套（对应 C-13｜轻｜待裁决·建议裁决）

- **议题**：11 的左侧图层（8 项含“关闭”→7 个）、08 §11 的“六套”（疆域/忠诚/战争/贸易/科技/饥荒）、01 U4 的 7 个（地形/温度/湿度/资源/疆域/威胁/物种分布）三处清单互不相同。
- **冲突各方（草案文件:行号）**：
  - `11-UI与图标设计规范.md` L89–102 §1.4：图层 8 项，含 `关闭 | icon_layer_none | 自然地貌 | 否`（L100）；L333 图标清单只列了 `biome/temperature/moisture/resource/realm/threat/species/none` 八个；L102 图层是 `wb_app` 的 `Resource`，不改模拟；L241–243 §3.3 图层切换不改变模拟。
  - `08-文明经济与政权.md` L516–520 §10：无主地/行政边界/实际控制三行；L537 §11“图层共六套：疆域（实际控制/行政边界/无主地三套）、忠诚热度、战争、贸易、科技、饥荒”。
  - `01-需求与约束.md` L77 U4：图层：地形、温度、湿度、资源、疆域、威胁、物种分布；切换图层不改变模拟。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 “C-13 图层总表”；基线建议“以 01 U4 为准并补 08 的 6 套”。
- **建议裁决（待主进程确认）**：
  1. **11 为《图层总表》唯一 owner**（列：图层 ID | 中文名 | 数据源 owner 章 | 默认开/关 | 对应面板 | 视觉档位/成本备注 | 引入里程碑）；其它章只引用。
  2. 以 01 U4 的 7 项为基干：地形（生物群系）、温度、湿度、资源、疆域、威胁、物种分布；并入 08 的增量项：忠诚热度、战争、贸易、科技、饥荒（5 项）；疆域层内设 3 档子模式：实际控制（`Chunk.owner`）/ 行政边界（`TerritoryChunk.settlement_owner` + 条约）/ 无主地着色（`Chunk.owner == 0`）；`关闭` 不是图层（删出总表，只保留为 UI 状态）。
  3. 若总表过长，分两组标签页（“环境”7 项 + “文明”5 项 + 疆域 3 档），但 ID 唯一、脚本可枚举；11 L333 的图标清单按总表补齐。
  4. 图层状态只存 `wb_app::LayerState`（11 L102/L243），不产生 `Command`、不写存档、不改模拟；11 §3.3 的测试保留。
- **适用章节**：01、08、10、11、22。
- **执行要求**：11 §1.4 替换为总表并加分组；08 §11 的“六套”改为“引 11 图层总表”；01 U4 不改条目（与总表一致）；10 的渲染只消费图层材质参数，不得硬编码图层数量；R2 脚本核对 01 U4/08 §11/11 §1.4 三处名称一致。
- **重访触发**：新增数据可视图层（如宗教/文化/语言/污染/元素）；M12+ 省份/宗教地图落地时。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-14 `Consumed` 命名/位置（对应 C-14｜轻｜待裁决·建议裁决）

- **议题**：06 写 `BuildId::CONSUMED`（把“已消耗”当成建筑 ID），07 与 00 写 `Location::Consumed`，同一概念两套路径。
- **冲突各方（草案文件:行号）**：
  - `06-人类个体与家庭.md` L269 §4.4：“受孕后扣 2 粮到 `BuildId::CONSUMED`（07 守恒账本的‘食用’项）”；L322 §5.3：“按成员数从 caravan 粮堆 `transfer` 到 `BuildId::CONSUMED`”。
  - `07-劳动建造与物流.md` L20–31 §1.1：`enum Location { Cell(Cell, Layer), Person(PersonId), Site(BuildId), Vessel(VesselId), Ground(PileId), Consumed }`（L25）；L31“`Consumed` 是 06 引入的虚拟位置，专供‘吃掉、加工掉’的实物落脚”；L49 `transfer`。
  - `02-技术栈与架构.md` L142–150 §3.5：`Location::Consumed`（L148）。
  - `00-总纲要.md` L61 §2.1：`Location::Consumed | 02 §3.5 / 07 | 已消耗实物的虚拟去向，进入守恒右端 | 06 口粮、07 加工`。
- **既有裁决**：无直接裁决；00 §2.1 与 07 §1.1 已取 `Location::Consumed`，06 为孤例。
- **建议裁决（待主进程确认）**：统一为 **`Location::Consumed`**（owner：07 §1.1 / 02 §3.5；06 只引用）。06 L269 与 L322 的 `BuildId::CONSUMED` 全文改为 `Location::Consumed`，并在 06 该处注明“`Location`/`transfer` 定义见 07 §1.1 / 02 §3.5”；07 L31 的“06 引入”改为“06 使用（`Location` 定义见 02 §3.5）”；术语表登记 `Location::Consumed`（T 编号候选已在 R1_CHAPTER_BRIEFS §2.28 列出）。
- **适用章节**：00、02、06、07。
- **执行要求**：06 章全文搜索 `BuildId::CONSUMED` 应为 0（改 `Location::Consumed`）；07 与 02 保持现有 `Location` 枚举；若 06 需要“已消耗”在口粮账的语义，引 07 守恒账本条目。
- **重访触发**：若“消耗”需区分“吃掉/加工/损毁/烧掉”子类（→ 在 `Receipt`/`Ledger` 分因，不改 `Location` 名）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-15 死亡入口与 `DeathCause` 三套（对应 C-15｜严重｜待裁决·建议裁决）

- **议题**：同一项目三套 `DeathCause` 枚举（04 动物 7 项、06 人 8 项、08 `Battle(bid)`）、两套死亡入口（`roster::kill` 与 `fauna::kill`，04 的 `kill()` 只接 `AgentId`）、两套账本口径（04 `Ledger` 13 列 vs 14 物种账简化式）。
- **冲突各方（草案文件:行号）**：
  - `04-气候与生态.md` L298 §6.2：`pub enum DeathCause { Predated, Harvested, Starved, Aged, Environment, Culled, Accident }`；L308 `pub fn kill(world: &mut World, victim: AgentId, cause: DeathCause, by: Option<AgentId>, tick: Tick) -> CorpseId`；L315–318 按 7 项累加 `Ledger`；L353–368 §6.3 `Ledger { opening, births, released, immigrated, closing, harvested, predated, starved, aged, environment, culled, accident, emigrated }` 与 `check()`；L311–342 `corpses/meals/detritus_pool`；L549 年度账本列。
  - `06-人类个体与家庭.md` L94 §1.5：`pub enum DeathCause { Starvation, OldAge, Disease, Violence, Disaster, Drowning, Exposure, Unknown }`；L76 `pub fn kill(&mut self, p: PersonId, cause: DeathCause, tick: Tick)`；L178 `kill(p, DeathCause::from_flags(..), tick)`。
  - `08-文明经济与政权.md` L402 §8：`world.kill(victim, DeathCause::Battle(bid))`。
  - `14-测试与验证策略.md` L122 §3.1：物种账“`现存 = 初始 + 繁殖 − 捕获 − 病死 − 意外`”；L121 物料账。
  - `05-生物与神话生物AI.md` L319 §6.1：神话生物进食“与普通捕食者一样走 04 的 `kill/feed`，一次死亡一具尸体”。
  - `21` 章（新增）将引入 `Disaster(HazardKind)` 等死因（R-WX）。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 已把“C-15 统一 `DeathCause` 与 `kill` 唯一入口”列入按建议执行清单；R-HL D-06-06/HC-15 建议总枚举；R-HL Q-HC-13 建议“动物用轻量 `CreatureArchive`（id/种/生卒/死因），与 06 共 `DeathCause` 枚举”。
- **建议裁决（待主进程确认）**：
  1. **唯一枚举**定义在 `wb_core::death`（纯类型 crate；`wb_world` 与 `wb_sim` 都依赖 `wb_core`，04 的动物与 06 的人共用；由 06 §1.5 写说明、04 §6.2 写映射表、00 §2.1 登记 owner）：
     ```rust
     pub enum DeathCause {
         // 生态/动物
         Predated { by: Option<AgentId> }, Harvested { by: Option<PersonId> },
         Starved, Aged, Environment(EnvKind), Culled, Accident,
         // 人/文明
         Disease, Violence { by: Option<PersonId> }, Battle(BattleId),
         Disaster(HazardKind), Drowning, Exposure, Execution, Unknown,
     }
     ```
     `EnvKind`/`HazardKind` 分别归 04/21 章；`by` 字段可空。
  2. **06 的 8 项映射**：`Starvation→Starved`、`OldAge→Aged`、`Disease→Disease`、`Violence→Violence{by}`、`Disaster→Disaster(kind)`、`Drowning→Drowning`、`Exposure→Exposure`、`Unknown→Unknown`；06 的 `from_flags(..)` 改为显式构造（禁止 `Unknown` 兜底掩盖分支）。
  3. **04 `Ledger` 13 列映射（不增列，保持 `check()` 恒等式）**：

     | 04 `Ledger` 列 | ← `DeathCause` 变体 |
     |---|---|
     | `harvested` | `Harvested{..}` |
     | `predated` | `Predated{..}` |
     | `starved` | `Starved` |
     | `aged` | `Aged` |
     | `environment` | `Environment(_)`、`Disaster(_)`、`Drowning`、`Exposure`、`Disease`（注：疾病/灾害/溺水/暴露归环境类） |
     | `culled` | `Culled`、`Execution`、`Violence{..}`、`Battle(_)`（注：人为致死归“移除”类） |
     | `accident` | `Accident`、`Unknown` |
     | `emigrated` | 非死亡（迁徙，不入 `DeathCause`） |

     14 L122 物种账公式改为引用 04 `Ledger::check` 的完整恒等式（`opening+births+released+immigrated = closing+harvested+predated+starved+aged+environment+culled+accident+emigrated` 且 `closing == live`），不得另写简化式；14 的“捕获/病死/意外”措辞映射为 `harvested / environment / accident`。
  4. **唯一死亡入口**：`wb_sim::death::kill(world, victim: PermId, cause: DeathCause, by: Option<PermId>, tick) -> Option<CorpseId>`（人或动物同一入口；先判已死则幂等返回 `None`，保证“一具尸体一次”）；06 的 `roster.kill` 五段顺序（L89：①释工单 ②落货 ③移出索引 ④死亡/家属事件 ⑤归档允许复用）与 04 的 `fauna::kill`/`Ledger` 累加、`Burns`/`meals` 更新都成为该入口的内部步骤（可拆私有函数，但不得对外再暴露第二个 `kill`）。08 L402 改为 `death::kill(world, victim, DeathCause::Battle(bid), None, tick)`。
  5. 动物档案按 R-HL Q-HC-13 取 A：具名动物用轻量 `CreatureArchive { id, species, born, died, cause: DeathCause }`；06 人的 `LifeArchive` 不变；两者都写 `DeathCause`，`CompactArchive` 与 `CreatureArchive` 分离。
  6. 21 章灾害直接产 `DeathCause::Disaster(HazardKind)`；05 神话进食走 `death::kill(..., Predated{..})` 再写 `meals`。
- **适用章节**：04、05、06、08、12、14、21、22。
- **执行要求**：`wb_core::death::DeathCause` 为唯一定义（02 登记簿新增一行，owner `wb_core`/06 说明）；04 §6.2 替换枚举块并附映射表、`kill` 签名改新入口；06 §1.5 替换枚举块与 `kill` 说明、五段顺序保留；08 §8 改调用；14 §3.1 物种账改引 `Ledger::check`；12 `world_hash`/存档包含死因枚举编码（`u8` 判别码，映射表锁定、只追加）；R2 脚本搜索 `enum DeathCause` 应恰好 1 处（在 02 的引用说明外）。
- **重访触发**：26 用例需要按更细死因统计（→ 追加变体但不得改旧判别码）；引入伤/毒/病细分（归 `Disease` 或新增 `Poisoned`）；`Ledger` 需要按因拆分列（届时升 04 `Ledger` 版本并加 `disease`/`killed` 列，须同步 14 公式）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-16 生成/冷启动/性能指标打架（对应 C-16｜严重*｜已裁决）

- **议题**：同一个 1024² 指标有三四套数字（01、03、16、13），生成预算与冷启动混写。
- **冲突各方（草案文件:行号）**：
  - `01-需求与约束.md` L90–94 §3：单步 P95 ≤4 ms（1024²、2000 具名 + 2 万抽象乡民）；10× 稳定；冷启动“1024² 生成 + 首帧 ≤3 s”。
  - `03-世界生成与地形.md` L16 §1.1：“冷启动：1024² 生成 ≤300 ms（8 线程 ≤100 ms），计入 3 s 预算”；L592 §9.1：生成 ≤300 ms（8 线程 ≤100 ms）、`content_hash` 跨线程一致。
  - `16-里程碑路线图.md` L55 M1 验收：“生成 1024² ≤1.5 s，2048² ≤6 s”。
  - `13-性能工程与基准.md` L30–37 §1.3 四档表：小 512² ≤2 ms / 冷启动 ≤1 s；默认 1024² ≤4 ms / ≤3 s；大 2048² ≤8 ms / ≤8 s；压力 2048² ≤12 ms（尽力）/ ≤15 s。
  - `13-性能工程与基准.md` L14 §1：引《01》§3 的硬目标。
- **既有裁决**：**D-10**：以 `PERF_BUDGET.md` 为唯一性能数字来源；所有蓝图性能数字须引 `PERF_BUDGET`/`EV-P` 条目并带状态戳。**DR-02**：前作数字唯一来源 `evidence-ledger.md`。**PB §6.1**：蓝图正文引用实测数字统一写 `（见 PERF_BUDGET.md §2.1 / EV-P01，【原型实测·开发机】）`。**PB §3.7**：建议 R1 采用的预算表（在 13 §1.3 基础上补口径，标注“建议修订”）。R1_CHAPTER_BRIEFS §1.7 “C-16 性能预算总表唯一来源 13 章”。
- **适用章节**：01、03、13、16、26。
- **执行要求**：
  1. **13 §1.3 为性能预算总表唯一来源（owner 13）**，按 PB §3.7 修订：列 = 档 | 地图 | 具名个体 | 统计群体/抽象人口 | 单步 P95 | 单步 P99 | 1× 帧 | 稳态内存（含热+暖+冷层） | 冷启动 | 存档峰值 | 存档大小（需地形压缩，GAP-P13） | 内容档 C0/C1/C2；数值上限沿用 13 §1.3（2/4/8/12 ms；冷启动 1/3/8/15 s；内存 192 MiB/512 MiB/1 GiB/2 GiB；存档峰值 256 MiB/1 GiB/2 GiB/4 GiB；存档大小 2/8/32/64 MiB）。01/03/16/26 只引用 13 §1.3（或 PB §3.7）不复制数字。
  2. **三指标分名**：① 生成耗时（03 owner：512² ≤60 ms、1024² ≤300 ms、2048² ≤1200 ms；8 线程 ≤25/100/450 ms；`GenStats.ms_by_step` 逐段记录，[初始预算，M1 实测修订]）；② 冷启动（= 生成 + 首帧，13 §1.3：≤1/3/8/15 s）；③ 单步 P95（13 §1.3）。16 M1 的“生成 1024² ≤1.5 s、2048² ≤6 s”删除，改为“生成 1024² ≤300 ms（8 线程 ≤100 ms）、2048² ≤1200 ms（8 线程 ≤450 ms）；冷启动 1024² ≤3 s（引 13 §1.3）”；01 §3 的“≤3 s”改注“冷启动，引 13 §1.3”。
  3. 03 §1.1 的“冷启动”行名改“生成耗时”，删“计入 3 s 预算”的混写或写“计入 13 §1.3 冷启动预算”。
  4. 阶段预算（13 §1.4）按 PB §3.3：1 apply_commands 0.05、2a environment 0.30、2b grid_physics 0.50–0.60（待裁 GAP-P15）、3 perception 1.00、4 planning 0.80、5 adjudicate 0.25、6 commit 0.60、7 cycles 0.40、8 events 0.20、9 publish 0.40 = 4.00 ms；叠加 2b 后 4.5–4.6 ms 的取舍、PathQueue 1.0 ms 与 planning 0.80 ms 冲突（GAP-P17）列入 13 开放问题由主进程/M13 裁决，不得在 13 正文各自选边。
  5. 引用格式按 PB §6.1；原型数字（EV-P01…P16）带 `【原型实测·开发机】`、口径（i7-12700H、默认单线程、3 次中位、约 50% 背景负载）与 `[原型未迁移]`；不得当验收阈值（DR-06）。
- **重访触发**：M1/M13 实测发布（`wb_headless bench` 四档报告）；2048² 内容档 C2（300 物种/10k 规则）需要新预算行；PathQueue/planning 预算冲突裁决。
- **状态**：**已裁决**（D-10、DR-02、PB；16 M1 旧数按上删除改写）。

---

### BL-C-17 LOD 阈值三套（对应 C-17｜轻｜待裁决·建议裁决）

- **议题**：10 §4、13 §7、10 §9.3 三套 LOD 阈值互不一致。
- **冲突各方（草案文件:行号）**：
  - `10-渲染与像素美术.md` L234–244 §4：远景 `< 4` px/格、中景 `4–16`、近景 `≥ 16`；滞回“远↔中 4.0 进入 / 3.2 退出；中↔近 16.0 进入 / 12.8 退出”（L242）；L48 “1 chunk = 32×32 格，地表密度 16 px/格（4 px/m）”。
  - `13-性能工程与基准.md` L283 §7：“LOD 按缩放分三档：≥ 1.0（1 格 ≥ 8 px）显示全部个体与动画；0.25–1.0 显示单帧简化精灵；< 0.25 显示可展开的聚合标记（铁律 2）”。
  - `10-渲染与像素美术.md` L600–606 §9.3：画质档位表最后一列“LOD 阈值（px/格）”：low 4 / 20 / 32、medium 4 / 16 / 16、high 3.2 / 12 / 12（与 §4 的 4/16 及滞回 4.0/3.2、16.0/12.8 不同）。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 “C-17 LOD 阈值以 10 章为准”；art 基线（`art-baseline-research.md` ART-24，见 INBOX 2026-12-17T19:10 那批）建议截图回归基线避开滞回门槛（4/16），改 3.5/14/48 并固定档位。
- **建议裁决（待主进程确认）**：
  1. **10 §4 为唯一 LOD 阈值来源**：远景 `< 4`、中景 `4–16`、近景 `≥ 16` px/格；滞回 4.0/3.2 与 16.0/12.8；不得在其它章另写数值。
  2. 13 §7 删除“≥1.0 格即 ≥8 px 全细节 / 0.25–1.0 / <0.25”三档的独立数值，改为“引 10 §4 三档；实体绘制聚合规则见 10 §4（远景聚合方块可展开为真实成员 ID，铁律 2）”；13 §7 仅保留性能相关约束（批次上限、可见实体上限 ≤5,000 起步、快照同步 ≤1.5 ms、过绘 ≤2.5× 等）。
  3. 10 §9.3 画质档位表的“LOD 阈值”列删除或统一为“见 §4（全部档位共用）”；如确需每档不同（如 low 档更早降档），只在 §4 表内加“档位覆盖”列并注明，不得在 §9.3 再写一套。
  4. 截图回归/基准固定档位、避开滞回门槛（取 3.5/14/48 等间隔值并固定缩放档，ART-24）。
- **适用章节**：10、13、14、25。
- **执行要求**：10 §4 保留并加“唯一来源”注；10 §9.3 改列；13 §7 改引用；14 的渲染测试与 25 的素材规格引用 10 §4；R2 脚本核对全文“px/格”阈值只出现在 10 §4。
- **重访触发**：HD 画质档/2× 像素密度（32 px 瓦片）落地时重标阈值；render-demo B1–B12 实测后；若低端档需独立阈值。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-18 “不做 3D” vs 画质愿景（对应 C-18｜轻｜待裁决·建议裁决）

- **议题**：01 §4 WON'T 写“3D、2.5D、深度图”，15 L30 记载 3D 分层版代价，与“高精度素材/星之海式画质”的字面张力。
- **冲突各方（草案文件:行号）**：
  - `01-需求与约束.md` L98–100 §4：“明确不做（WON'T）—— 3D、2.5D、深度图”；L117 美术参照《八方旅人》《星之海》《风来之国》《Hades》的“风格原则”。
  - `15-经验教训清单.md` L298–301 L30：“3D 分层版的代价：面数、后处理、31 draw call、SwiftShader 掉帧、美术成本，回到 2D”；L383 自检“引入了 3D、2.5D 或深度图？”
  - `10-渲染与像素美术.md` L272–274 §5.1 法线贴图光照（手绘灰度高度图烘法线）；L559–560 标杆表“星之海：自研管线带来统一光照语言；风来之国：黄昏加体积光束（仅 high 档）”；L600–606 档位（法线光照/阴影/点光/粒子）。
  - `00-总纲要.md` §0 三个参照系为 WorldBox/矮人要塞/雨世界（**未出现“星之海”字样**；基线 §3.2 C-18 所述“00 §0 参照星之海”不落在 00 正文，以 01 L117 与 10 L559 为准）。
- **既有裁决**：无直接裁决；01 §6（WON'T）与 10 §5.1/§8 已形成“2D 内做光照”的事实口径。
- **建议裁决（待主进程确认）**：
  1. 明确口径：**不做 3D 几何、透视投影、2.5D 深度图与 3D 渲染管线**；**允许** 2D 法线光照（§5.1 手绘高度→法线）、2D 阴影、视差、体积光束（high 档）、昼夜/季节光照叠加——它们属于 2D 范畴，不违反“不做 3D”。
  2. 01 §4 WON'T 条目补一句“（不做 3D 几何/透视/深度图；2D 法线光照、视差、体积光不在禁止之列，见 10 §5.1/§8）”；15 L301 的规则句同步加同口径说明；10 §9.3 的“high 档”注明“仍为 2D”。
  3. 00 §0 不新增“星之海”参照；如需补画质标杆，只在 10 的标杆表以“只学风格原则、全部原创”写法保留（01 L117 已有“全部原创”）。
  4. 画质愿景的高精度档与 HD 素材规格归 10/25（GAP-14），与“不做 3D”不冲突。
- **适用章节**：00、01、10、15、25。
- **执行要求**：01 §4 加注；15 L301 加注；10 §5.1/§9.3 加“2D 范畴”注；25 的素材规格不得引入 3D 渲染/深度图；R2 检查“3D”表述不与 WON'T 冲突。
- **重访触发**：若产品方向改为 2.5D/HD-2D 渲染（需用户裁决，不得由子进程扩大范围）；若体积光/法线在低端档性能不可接受（降级到 high 档）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-19 前作基线陈旧＋抽象乡民（对应 C-19｜中｜已裁决）

- **议题**：13 §1.5 与 14 §4.1 引用的前作数字来自 JS 旧版火种规则之前/不同口径；易被误读为“新项目也应产出万人”；“抽象乡民”与铁律 2 的冲突需写清。
- **冲突各方（草案文件:行号）**：
  - `13-性能工程与基准.md` L61–69 §1.5：前作基线（JS 版，2026-12-14，无头 Chromium 158，种子 3271，速度 5×）；1024² 50,000 乡民、2048² 200,000 乡民；L69 自注“前作乡民是抽象单位……只能作为模拟步耗时的下限参照，不能作为新项目人口档的依据”。
  - `14-测试与验证策略.md` L146–150 §4.1：种子 135 一行“十年：9,958 + 3,153 人、13 聚落、3 文明；20,000 步 founders-bench”；L3 提到测试要求初始乡民超五万的教训。
  - `13-性能工程与基准.md` L30–37 §1.3：默认档“抽象乡民 20,000”，压力档“200,000”；`01-需求与约束.md` L27 P2：压力模式“大量抽象乡民，显式标注”。
  - `00-总纲要.md` 铁律 2（禁止假数量）；`15-经验教训清单.md` L413（20 万乡民 4 字节/人）。
- **既有裁决**：**DR-02**：前作数字唯一来源 `evidence-ledger.md`（EV-xx）；旧 V1 数字保留在台账但标 `【旧构建】/【旧规则】`；蓝图 13/14 的“前作基线”只引 V2 20,000 步（EV-05）；两套 bench 表以 `E:/worldbox/docs/bench.md` 那套为唯一历史参照。**DR-05**：沿用 1 格=4 米、10 tick/s、400 tick/年、`DAY_TICKS=240`、对照种子 135/136/3271/1024²（仅复现命名，不作验收阈值）；不沿用 50,000–200,000 抽象乡民、`MAX_TOWNS=48` 等上限、6 texel/格纹理、16×16 营地锁区。**DR-08**：旧脚本只进 `tools/legacy/` 或 `docs/evidence/legacy/`。
- **适用章节**：13、14、15。
- **执行要求**：
  1. 13 §1.5：表头与列改为“前作旧基线（JS 版 2026-12-14，种子 3271，5×，抽象乡民）”，每行数字带 `【旧构建·旧规则】` 戳与 `EV-xx`（只引 `evidence-ledger.md` 已登记号）；删/改与 EV 不一致的行；保留 L69 的“仅作模拟步耗时下限参照”说明并加“不入验收阈值、不设新项目人口档”。
  2. 14 §4.1 种子 135 的“前作基线”列改引 `E:/worldbox/docs/research/verification.md` 最新三图期末人数（224/146/174）并注明口径（V2 火种名册、20,000 步、三图）与 `EV-xx`；V1 十年数（9,958+3,153）标 `【旧构建·旧规则】` 或移入台账备注；对照种子 135/136/3271 只作复现命名（DR-05）。
  3. 13 §1.3 的“抽象乡民”列名改为“统计群体/抽象人口（仅压力档）”（按 §5 P0-2 的最终口径与 PB §3.7）；默认档列写“统计群体 20,000（可展开，非逐人档案）”；压力档写“抽象人口 200,000（HUD 显式标注‘抽象’）”。
  4. 15 中引用前作人口的条目（如 L413）统一加 `【旧构建·旧规则】` 戳与 EV 号。
- **重访触发**：DR-02/DR-05 被新证据推翻；`evidence-ledger.md` 的 EV-05 被新 V2 复测替换；前作验证文档口径更新。
- **状态**：**已裁决**（DR-02、DR-05；抽象乡民口径细则见 §5 P0-2，待主进程确认）。

---

### BL-C-20 两套撤销设计（对应 C-20｜中｜待裁决·建议裁决）

- **议题**：11 §7.5（8 槽检查点环 + 回滚到检查点 + 作废在途 + 重置插值）与 12 §9（内容寻址 8 KiB 页 + `History` + `snaps` + 分叉清理 cap 4096 页）不是同一机制。
- **冲突各方（草案文件:行号）**：
  - `11-UI与图标设计规范.md` L513–518 §7.5：“只撤销玩家命令（投放、神力、拆除），不撤销模拟自身演化”；L516“每次玩家命令前写入检查点环（8 槽，含 `tick` 与差量）；撤销 = 回滚到检查点 + 作废在途命令 + 重置插值（02 §4）”；L517“重做 = 重放被撤销的命令（按原 `seq` 重新入队，模拟侧去重后按新 seq 执行）”；L504 `Ctrl+Z/Ctrl+Y`。
  - `12-确定性存档与重放.md` L383–418 §9：`Page { hash, bytes: Arc<[u8]> }`（8 KiB 不可变页）；`History { pages, snaps: BTreeMap<Tick, SnapshotRef>, cap_pages: usize /* 默认 4096 页 = 32 MiB */ }`；L416 “每次编辑只写变更页，未变页按 `hash` 共享；`undo` 只改根指针，不复制数据”；L396–397 `split_off` 丢弃分叉。
  - `02-技术栈与架构.md` L178–183 §4：视图侧暂停/撤销/读档时作废在途并重置插值。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 “C-20 撤销统一到 12 章内容寻址页历史”。
- **建议裁决（待主进程确认）**：
  1. **12 §9 内容寻址页 `History` 为唯一撤销机制（owner 12）**；11 §7.5 只写 UI 交互，引用 12 §9，不再描述第二套机制。
  2. 11 L516 的“8 槽检查点环”改为“最近 N 个命令检查点（映射到 `History.snaps` 的 `SnapshotRef` 根指针，N 初值 8、可配）”；撤销 = 把根指针回退到目标检查点 + 作废在途命令 + 重置插值（02 §4）；重做 = 重放被撤销命令（按新 `seq` 入队，模拟侧去重）。
  3. 撤销范围保持“仅玩家命令（投放、神力、拆除）”；`cap_pages = 4096`（32 MiB）、超出丢最旧且未引用的页（12 L416）；分叉丢弃用 `snaps.split_off`（12 L396–397）。
  4. 神力（21 章 `PowerOp`）的撤销复用本机制，不另立设计；`History` 是否入档与段号见 §4.6（段 28 `edit_history` 可选）。
- **适用章节**：02、11、12、21。
- **执行要求**：12 §9 保留为 owner 文本（可补“与 UI 检查点环的关系”一句）；11 §7.5 重写为引用 + N 个检查点 + UI 交互；11/12 互链；21 章 `PowerOp` 写“可预览/回滚走 12 §9”。
- **重访触发**：撤销栈需要跨读档持久化（→ 段 28 启用的裁剪策略）；`cap_pages` 实测过大/过小；世界编辑历史（非玩家命令）需要回滚时。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-21 数字笔误（生境计数/调色板重复）（对应 C-21｜轻｜待裁决·建议裁决）

- **议题**：03 宣称“23 种”与规则表 26 条不符；01 W2 列 18 项；10 称“64 色，去重”但 `#318a99` 出现两次（P22、P60）。
- **冲突各方（草案文件:行号）**：
  - `03-世界生成与地形.md` L13 §1.1“生境：覆盖 01 W2 的 23 种，另加沼泽、冰面”；L592 §9.1“23 种生境占比达标”；L359–386 §4.10 生境判定表实际 **26 条规则**（优先 10…130：deep_sea/shallow_sea/reef/lake/pond/falls/river/stream/estuary/ice + swamp/volcano/alpine/mountain/plateau/beach/tundra/pine/rainforest/forest/grove/desert/badlands/savanna/grassland/meadow）；L412 渔场读 `flow_level ≥ 12`。
  - `01-需求与约束.md` L16 W2 列 18 项：深海/浅海/珊瑚礁、沙滩、草甸、阔叶林、雨林、针叶林、疏林、草原/稀树草原、沙漠、荒漠、苔原、高原、山地、高山、火山、河/溪/湖/塘/瀑布。
  - `10-渲染与像素美术.md` L458–468 §7.4：“调色板（64 色，去重）”；P22 `#318a99`（L463）与 P60 `#318a99`（L468）重复；L531 检查清单“全图 ≤ 64 色，全部落在 P01–P64”。
  - 基线另提“00 §2 表 7 行含河/溪/湖/塘/瀑布”（00 §2 常量表未含生境清单，以 01 W2 与 03 §4.10 为准）。
- **既有裁决**：无直接裁决；R-WG §1.4 衍生 D-05 建议“以 03 表为准：26 条 = 16 条陆地 + 10 条水体/冰；`estuary` 归入浅海保留 `BRACKISH`；01 W2 的 18 项做映射表；`GenStats.biome_cells` 按 26 个 id 统计”；R1_CHAPTER_BRIEFS §1.7 “C-21 生境计数与调色板去重”。
- **建议裁决（待主进程确认）**：
  1. **生境计数以 03 §4.10 表为准：26 条规则 = 16 条陆地 + 10 条水体/冰**（水体/冰：deep_sea, shallow_sea, reef, lake, pond, falls, river, stream, estuary, ice；陆地：swamp, volcano, alpine, mountain, plateau, beach, tundra, pine, rainforest, forest, grove, desert, badlands, savanna, grassland, meadow）。`estuary` 归“浅海”保留 `BRACKISH` 标记；`BiomeId` 0–25 共 26 个 id；`GenStats.biome_cells` 按 26 个 id 统计。
  2. 03 L13 改“26 条生境规则（16 陆 + 10 水/冰），覆盖 01 W2 全部项（映射表见 §4.10 附注）”；L592 改“26 条生境占比达标”；删除“另加沼泽、冰面”的重复表述（已在 26 条内）。
  3. 01 W2 的 18 项做“W2 项 → 03 生境 id”映射表（附在 03 §4.10 或 01 附录）：如“河/溪/湖/塘/瀑布”→ river/stream/lake/pond/falls；沙滩→beach；深海/浅海/珊瑚礁→deep_sea/shallow_sea/reef；草原/稀树草原→grassland+savanna；其余一一对应；W2 未列的沼泽/冰面/塘/等由 03 表补充并在映射表标“新增”。
  4. 10 §7.4：把 P60 改为不重复色 `#2f7d8c`（[待定，须 10/25 目视验收]；或改 P22 保留 P60，二选一；建议改 P60 以保留 P22 现有资产引用）；L526–531 检查清单加一条“P01–P64 十六进制值两两唯一（脚本断言）”；改色后同步 25 素材规格。
  5. 03 L412 渔场条件的 `flow_level ≥ 12` 改为 `river_class ≥ Trunk`（与 BL-C-03 同一口径，见 R-WG D-07）。
- **适用章节**：01、03、04、10、25。
- **执行要求**：03 §1.1/§9.1/§4.10 按上改；01 不改 W2 条目，映射表放 03 附注并在 01 加链；10 §7.4 改 P60 并加断言；04 §5(?) 生境相关引用 26 条口径；R2 脚本检索“23 种”应为 0。
- **重访触发**：若内容扩容到 40 生境（GAP-02/Q-04），注册表与计数口径重定；调色板需 >64 色（HD 档）时另立规则（见 25/10 HD 规格）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-22 地精/神话生物清单（对应 C-22｜轻｜待裁决·建议裁决）

- **议题**：16 M10 验收写“龙、海怪、独眼巨人、鹏、蛟龙、地精（05 文档状态机）”，但 05 §6 只有 6 种：dragon/kraken/cyclops/vulture/jiao/roc；地精不在 05；05 的峰巅鹫 `vulture` 不在 16。
- **冲突各方（草案文件:行号）**：
  - `16-里程碑路线图.md` L238–245 M10 神力与灾害：L245“龙、海怪、独眼巨人、鹏、蛟龙、地精（05 文档状态机）”；L173 M6“禁止提前做：神话生物（M10 再加，先留表位）”。
  - `05-生物与神话生物AI.md` §6：L323 §6.2 恶龙 `dragon`、L346 §6.3 海怪 `kraken`、L361 §6.4 独眼巨人 `cyclops`、L374 §6.5 峰巅鹫 `vulture`、L388 §6.6 蛟龙 `jiao`、L399 §6.7 鹏 `roc`；无地精。
  - `01-需求与约束.md` L59 E1：物种 ≥ 30 种（陆地/水中/水底/空中/洞穴）；神话生物扩容属 GAP-05（R1 新增 20 章与 21 章）。
- **既有裁决**：无直接裁决；基线建议“16 改为 05 的 6 个；若要地精另在 05 立状态机（纳入 GAP-05）”；R1_CHAPTER_BRIEFS §1.7 “C-22 地精不在 05”。
- **建议裁决（待主进程确认）**：
  1. 16 M10 的验收清单改为 05 §6 的 6 种：**dragon（恶龙）、kraken（海怪）、cyclops（独眼巨人）、vulture（峰巅鹫）、jiao（蛟龙）、roc（鹏）**；删除“地精（05 文档状态机）”字样。
  2. 地精不进 M10 验收；若后续要做，归 GAP-05（神话生物扩容）由 05/20 章另立状态机 + RON 定义（注明“新增设计，非现有 05 内容”），排 M12+ 或内容批次 C1/C2。
  3. 05 §6 的 6 种作为 20 章 `CreatureDef`/神话条目的首批；21 章的神力召唤复用这 6 种（R-WX 已有此口径），不自行新增物种。
- **适用章节**：05、16、20、21、26。
- **执行要求**：16 L245 改 6 种名单；05 §6 保持 6 种并可加“地精为候选扩展（GAP-05）”；20 章首批神话条目与 05 一一对应；26 章的 M10 验收用例同步改。
- **重访触发**：GAP-05 扩容落地；若用户明确要求地精进 M10（需主进程改 01/16 与 16 验收）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-23 `ops` 去重表上限（对应 C-23｜严重*｜待裁决·建议裁决）

- **议题**：07 规定 `ops` 上限 65536、超出淘汰 `op` 最小者、读档随档恢复；12 §6 存档段表没有 `ops` 段；65536 条 `Receipt` 入档体积与淘汰后重放不确定性未评估。
- **冲突各方（草案文件:行号）**：
  - `07-劳动建造与物流.md` L49–66 §1.2：`transfer` 先查 `w.custody.ops.get(&t.op)`，同 `op` 只结算一次；L83–85 §1.5：“`ops` 是 `BTreeMap<u64, Receipt>`，上限 65536 条；超出时淘汰 `op` 最小的那批（`op` 单调递增，最旧即最小）；读档时 `ops` 随存档恢复，因此‘存档→读档→再走一步’与‘不读档连走一步’结果一致”；L36–48 `Receipt` 字段。
  - `12-确定性存档与重放.md` L258–280 §6 存档段表：段 9“容器（`custody` 全量 `Item` 与 `Location`）”，段 10“预留（`reserved` 额度表）”，段 11 工序，段 15 交通（在途 `Transfer`），无 `ops` 段；段 20–22 已被 mod/LLM 占用（见 §4.6）。
  - `07-劳动建造与物流.md` L119：已消耗 `Location::Consumed` 无上限。
- **既有裁决**：无直接裁决；R1_CHAPTER_BRIEFS §1.7 “C-23 `ops` 窗口化入档”；基线建议“07 明确 `ops` 是否入档（建议入档为独立段）；淘汰策略改为‘窗口 = 当前在途 op 区间’；12 §6 增加 `ops` 段与大小估算”。
- **建议裁决（待主进程确认）**：
  1. `ops` **入档，作为独立段 26 `ops_receipts`**（见 §4.6；版本 `minor` 追加，旧档无此段视为空）。
  2. **淘汰策略**改为“**窗口 = 当前在途 op 区间 + 最近 W 条回执**”：保留所有仍在途（`inbound` 未完成/`Wake` 未到期）的 `op`，再加最近 `W` 条已结算 `Receipt`；`W` 初值 **4096**（M13 实测调，硬顶 65536 保留为安全上限）。窗口外的 `op` 被淘汰后若再次提交同一 `op`，视为新 `op`（协议上 `op` 由稳定 ID 单调发放，旧 `op` 不会复活）；回放时由命令日志重新结算（12 重放机制），不依赖窗口。
  3. `ops` 仅存 `Receipt` 的对外字段（`op/lot/from/to/accepted/blocked/wake`），不存中间态；按 `op` 升序写入保证确定性。
  4. 大小估算（[推算]，须 M13 实测）：每条 `Receipt` 约 48–64 B → `W=4096` 约 0.2–0.25 MiB；硬顶 65536 约 3–4 MiB，超过 13 §1.3 默认档存档 8 MiB 的 1/3，故默认只写窗口。
  5. 07 §1.5 与 12 §6 双向互链：07 写“窗口化入档段 26；淘汰规则”；12 写“段 26 见 07 §1.5”。
- **适用章节**：07、08、12、13。
- **执行要求**：07 §1.5 改写淘汰规则与入档句；12 §6 增段 26（列：段 | 内容 | 编码）并给大小估算与版本说明；PB/13 §1.3 存档大小列注“含 ops 窗口 ~0.25 MiB”；12 迁移函数为旧档补空表。
- **重访触发**：M13 实测 `Receipt` 体积或 `W` 需调整；联机锁步（D-04 P2）重放窗口要求更长；若 `ops` 需要持久化“已结算”跨读档而窗口外重放不一致（→ 扩大 W 或改为按 tick 分段落盘）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-24 外部事实时效（Bevy/API）（对应 C-24｜轻｜已裁决）

- **议题**：02 引 Bevy 0.18“2026-03”，11 用 `bevy_ui` v2 API 名，`bevy_eca_tilemap/leafwing/kira/egui` 未核对；选型基于单一博客，且 rim-rs 已用 0.19。
- **冲突各方（草案文件:行号）**：
  - `02-技术栈与架构.md` L17–19 §1.2：“Bevy 0.18（2026 年 3 月）……`bevy_ui` v2、wgpu 后端”；L41 `wb_app/ # Bevy 0.18`。
  - `11-UI与图标设计规范.md` L568 §8.3 `bevy_ui v2 结构`；L599 自注“Bevy 0.18 的 `bevy_ui` v2 字段名以实际 API 为准；（结构 `Node` + `BackgroundColor` + `BorderColor` + `BorderRadius` + `BoxShadow`）是本项目统一写法”。
  - `17-参考资料与学习清单.md` L115 等：外部资料核对状态表。
  - 外部实核：X-RA/X-SF（ext-research-sim-foundations §1.3，2026-12-17）最新稳定 **Bevy 0.20.1（2026-10-28）**；rim-rs 用 0.19；`bevy_render/bevy_sprite` 仍传递依赖 `bevy_ecs/bevy_app`。
- **既有裁决**：**D-03**：“表现层：Bevy 0.20.1（或锁 `=0.18.1`）+ 自研像素相机（~150 行）/分块瓦片/单 pass 光照/2D 光照（内置 Sprite 20k 阈值待原型实测）；玩家 UI 用 `bevy_ui`，调试用 `egui`；`wb_app` 只把当前档位可见实体映射为 Bevy 实体；工作线程只产 CPU 顶点数组、主线程创建/上传 GPU 资源；神力 `PowerOp` 命令化可预览回滚。”
- **适用章节**：02、10、11、17、25。
- **执行要求**：
  1. 02 §1.2/§2 写明版本策略：**新仓库未动工 → Bevy 0.20.1；若已有按 0.18 动工的代码 → 精确锁 `=0.18.1`**；“以锁定为准”，`Cargo.toml` 用 `=x.y.z` 精确版本，提交 `Cargo.lock`，升级独立 PR 并重跑截图回归（ART-24 基线）。
  2. `bevy_ui` 以锁定版本实读 API 为准：11 §8.3 的 `Node/BackgroundColor/BorderColor/BorderRadius/BoxShadow` 保留为语义写法并加“（以锁定版本 API 实读为准；R1 不改组件名）”；egui 仅 debug（D-03）。
  3. 02 补“被否方案最强论据 + 重访触发”（ECS 当数据库、自研 wgpu、C#/Godot、Go）；补充 `wb_render` 依赖策略：“可依赖 `bevy` 子 crate（内部不直接用总门面）；拆分失败即并入 `wb_app`，不把拆分子 crate 当硬约束”（R-SA Q-04）。
  4. `bevy_eca_tilemap`、`leafwing-input-manager`、`kira` 等第三方 crate 在 17 资料表保持“未核对”标记，直到实读/实测；不得把 `bevy_ui v2` 之类博客口径写成无条件事实。
  5. 10/25 的渲染/素材规格按 0.20.1（或锁定的 0.18.1）的官方能力写，涉及未实测数字标 `[待实测]`（render-demo 未出数）。
- **重访触发**：Bevy 新稳定版发布（升级走独立 PR + 截图回归）；`bevy_ui` API 在锁定版本与 11 §8.3 不一致（以实读为准改 11）；`wb_render` 子 crate 依赖实测失败。
- **状态**：**已裁决**（D-03；第三方 crate 逐项核对留 17 章标记）。

---

### BL-C-25 单位与双密度（对应 C-25｜轻｜待裁决·建议裁决）

- **议题**：00 §2“1 格=4 米”；10 §7.1“地表 16×16 px（4 px/m）；竖立物 10 px/m”；13 §7“1 格 ≥8 px 即全细节”；10 §7.3“民居 2×2 格 → 32×92 px”的“占地深+檐高×10”公式是否自洽 [待验证]。
- **冲突各方（草案文件:行号）**：
  - `00-总纲要.md` L43 §2：空间单位“1 格 = 4 米”；L46 坐标系（无 z，层用枚举）。
  - `10-渲染与像素美术.md` L415–423 §7.1：“地表瓦片 16×16 px（4 px/m，1 px = 25 cm）”（L420）；“竖立物密度 10 px/m（地表的 2.5 倍），人/动物/树/建筑立面统一”（L422）；“建筑精灵高 = 占地深 + 檐高 × 10；例：民居 2×2 格 → 32×92 px”（L423）；L443–455 §7.3 建筑尺寸表（民居 2×2 → 32×92，立面高 6 m；仓库 3×2 → 48×112，7 m；工坊 3×2 → 48×112，8 m；港口 3×1 → 48×24；城心 4×4 → 64×184，12 m；营火 1×1 → 16×24，1 m；帐篷 2×2 → 32×56，2.5 m；桥 1×4 → 16×72；船 2×1 → 32×80，6 m）。
  - `13-性能工程与基准.md` L283：以 `px/格` 表述 LOD（“≥1.0 格即 ≥8 px”）。
- **既有裁决**：无直接裁决；DR-05 沿用 1 格=4 米；BL-C-17 已定缩放以 10 §4 的 px/格 表述。
- **建议裁决（待主进程确认）**：
  1. 00 §2 常量表增两行：“渲染密度：地表 4 px/m（16 px/格 @1×）；竖立物 10 px/m（2.5×，人/动物/树/建筑立面统一）”；“缩放口径：镜头以 px/格 表述（10 §4 三档），美术规格以 px/m 表述，互换按 1 格 = 4 m”。
  2. 10 §7.1 L423 的公式口径写清为：**精灵高 px = 占地深 px（按 16 px/格，即 4 px/m × 4 m/格）+ 立面高(m) × 10 px/m**；实例：民居 2×2 格 → 宽 32 px、深 32 px + 立面高 6 m × 10 = 32 + 60 = 92 px ✓；工坊 3×2 深 2 格 = 32 + 8×10 = 112 ✓；城心 4×4 深 64 + 12×10 = 184 ✓。
  3. **本稿核算发现的表内出入（R1 10 章必须逐行核对修正，不得只改公式不列差异）**：按同公式，仓库 3×2（深 32 + 7×10 = **102**，表写 112）、船 2×1（按深 1 格 16 + 6×10 = **76**，表写 80；若按长边 32 + 60 = 92 亦非 80）、桥 1×4（深 64 + 0 = **64**，表写 72）、营火 1×1（16 + 1×10 = **26**，表写 24）、帐篷 2×2（32 + 2.5×10 = **57**，表写 56）不一致；R1 10 章须统一为“改数”或“公式加基座/余量项”并给出一行说明，结果同步 25 章素材规格与自动化检查。
  4. 13 §7 改引 10 §4 的 px/格 三档（见 BL-C-17），不再用“1 格 ≥8 px”独立阈值。
- **适用章节**：00、10、13、25。
- **执行要求**：00 §2 增两行；10 L423 明确公式为“占地深(px@16 px/格) + 立面高(m)×10 px/m”并附 3 个 ✓ 实例；10 §7.3 逐行核对（R1 10 章在开放问题/决策记录写明修正项）；10 §7.1 增“两套口径互换说明”；25 章的动画/图集规格同口径。
- **重访触发**：HD 档 2× 像素密度（32 px 瓦片）落地时重标；若实测 10 px/m 竖立物比例不协调（→ 调竖立物密度，需 00 与 10/25 同步）；建筑尺寸表经美术验证后锁定。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-26 存档段与 `WorldMap` 字段（对应 C-26｜中｜待裁决·建议裁决）

- **议题**：12 §6 段 17 引用的“各系统 salt 计数器”随 C-09 去掉；段 18 未含 `WorldMap` 的 `edit_log`/`river_flow`/`gen_t`；段 7–14 未列 `corpses`/`meals`/`detritus_pool`（04 引入）；新增章（19/21/23/24）的段号 20–22 撞号。
- **冲突各方（草案文件:行号）**：
  - `12-确定性存档与重放.md` L258–280 §6 段表：段 0–19（段 7 名册、8 亲属、9 容器、10 预留、11 工序、12 个人所知、13 待送消息、14 事实、15 交通、16 政权、**17 随机状态（`world_seed`、各系统 `salt` 计数器）**、18 地形（分块 RLE）、19 全文 blake3）。
  - `04-气候与生态.md` L311–342：`world.corpses`、`world.meals`、`world.detritus_pool`；L353–368 `Ledger`；L46 `WorldMap.river_flow`。
  - `03-世界生成与地形.md` L267 `WorldMap.gen_t`；L456–463 `Chunk` 块级字段；`02-技术栈与架构.md` L136 `WorldMap`（无 `gen_t`）。
  - 新增章节的段号主张（冲突）：R-WX §7.1 L1334–1337 提“段 20 天气与灾害 / 21 信仰与神话 / 22 世界规则（可选）”；`research-multiplayer-mod-llm.md` L1310–1311 与 L141–142、theme-13/17 提“段 20 `mod_data` / 21 `narrative_log` / 22 `external_inputs`”；R1_CHAPTER_BRIEFS §5 #10 建议主进程给统一段号分配表。
- **既有裁决**：无直接裁决（C-09 相关去 `salt` 计数器见 BL-C-09；A-02 定元素层“独立存档分区”）；R1_CHAPTER_BRIEFS §5 #10 要求主进程在 R0 给段号分配表。
- **建议裁决（待主进程确认）**：
  1. **保留 12 段 0–19 编号与内容**（仅按 BL-C-09 改段 17 名称/内容）；**新增段从 20 起、只在末尾追加、不复用**；分配表见 §4.6：
     - 20 `mod_data`（Mod 状态；theme-13、rmm）
     - 21 `narrative_log`（LLM 叙事记录；rmm、theme-17；不进 `world_hash`）
     - 22 `external_inputs`（LLM 外部输入索引；rmm）
     - 23 `weather_hazard`（`WeatherState` + `WeatherCell[]` + `Hazards` + `Embers` + `ScheduledOp` + `PowerState` + `WeatherId/HazardId` 高水位；R-WX §7.1）
     - 24 `faith_myth`（`FaithState`、`Modifiers`、`Relics`、`Ruins`、`DoomRun`；R-WX §7.1）
     - 25 `elem_layer`（`ElemChunk` 稀疏元素层；A-02 独立存档分区；R-WG WG-35j）
     - 26 `ops_receipts`（`custody.ops` 窗口；BL-C-23）
     - 27 `ecology`（`Burns` 火场、`Ledger`、`corpses`、`meals`、`detritus_pool`；04 引入）
     - 28 `edit_history`（`History.pages/snaps`，可选裁剪；BL-C-20）
     - 29–31 预留（如 provinces/culture/religion 扩展）；32–63 预留。
  2. **段 17 改为**“随机状态：`world_seed`（u64）+ 入档 PRNG 子流状态（D-07 的顺序抽样子流）+ 可选 `RngCursor` 表（若采用）”；删“各系统 `salt` 计数器”。
  3. **段 18 改为**“地形与地图”：① `WorldHeader`（`gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode`；`data_hash`/`content_hash` 在段 3/4）；② 热层 12 数组（按 §4.1；分块 RLE，按字节平面）；③ 暖层稀疏：`EcoDynamic`（`grazed/recover`）、`TerritoryChunk`（仅 `settlement_owner`，不存 `dist`）；④ `gen_t: u32`（`T` 阈值，可重算但入段以免读档重算）；⑤ 块级元数据 `revision/dirty/active/last_tick`。`ElemChunk` 在段 25（不混入 18）；`river_flow` 已删；`edit_log` 不新设——编辑历史即 12 §9 `History`（段 28）。
  4. 04 的 `Burns/Ledger/corpses/meals/detritus_pool` 归段 27；段 7–14 不重复列它们。
  5. 12 §6 段表加注“段表由 §4.7 类型登记簿的 `入档段` 列自动汇总生成；新增段必须升 `minor` 并在迁移中把缺段视为空表 + `Assumption::MissingField` 记录”。
  6. `world_hash` 覆盖：热层 12 数组 + 暖层（`grazed/recover`、`elem`、`settlement_owner`）+ 实体表定点字段；不含派生缓存（`shadow`、`dist`）、槽位/容器顺序、`narrative_log`（R-WG WG-42、rmm）。
- **适用章节**：04、07、12、13、19、21、23、24。
- **执行要求**：12 §6 替换段表并加“自动汇总”说明与迁移规则；12 §10 补 `world_hash` 清单；07 §1.5 引段 26；19 章引段 25；21 章引段 23/24；23/24 章引段 20/21/22；04 章引段 27 与暖层；段号表同时写入 00 §2.1/§9 索引或由 12 章 owner 发布（R1 波 1 先做）。
- **重访触发**：新增持久子系统（省份/文化/语言/宗教）；存档体积实测超 13 §1.3 上限（→ 压缩/分页）；联机快照 cut-over（D-04）需要段级哈希（`PartsHash`）。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

### BL-C-27 里程碑编号与并行约束（对应 C-27｜轻｜待裁决·建议裁决）

- **议题**：00 §6 写“最多 9 个子进程”，16 每里程碑写“最多 3 个子进程”，18 写“最多 3 个子进程”，三处并行上限不同；本轮调研用 20–32 并发。
- **冲突各方（草案文件:行号）**：
  - `00-总纲要.md` L136–140 §6：L140“可开最多 9 个子进程，但写作用域必须不重叠（按 crate 或按文件前缀划分，登记在共享任务上）”。
  - `16-里程碑路线图.md` L3：每个里程碑“可并行的子任务划分（最多 3 个子进程，写作用域不重叠）”。
  - `18-启动提示词.md` L20：“你可以开最多 3 个子进程并行，但写作用域必须不重叠”；L37 以 3 个子进程派 M0 任务。
  - 本轮调研/融合并发 20–32（主进程任务书，不属蓝图范围）。
- **既有裁决**：无直接裁决；基线建议“00 §6 写成‘实现期并行上限由 00 决定；调研/融合期引用主进程规则’，并统一数字（建议实现期 ≤3，融合期按主进程 20–32）”；R1_CHAPTER_BRIEFS §1.7 “C-27 并发上限以 00 为准”。
- **建议裁决（待主进程确认）**：
  1. **00 §6 为唯一 owner**：改为“实现期并行上限：最多 **3 个**子进程（与 16/18 一致；写作用域不重叠是硬约束，3 个已覆盖一个里程碑的可分工作，降低合并冲突与上下文耗尽风险）；调研/融合期的并发按主进程任务书（可 20–32 并发），不受本条约束”。
  2. 16 L3 与 18 L20 保留“最多 3 个子进程”，各加“（引 00 §6）”；不再出现“9 个子进程”。
  3. 16 的里程碑编号（M0–M14）由 16 章 owner 按 GAP-03 重排（M0–M9 + C1–C6 + A1–A3 + V1–V4，见 R1_CHAPTER_BRIEFS §2.17），本裁决不代改；00 §2.1/§9 的里程碑概览只引 16 章。
  4. 18 章 R4 定稿时按 00 §6 口径重写，不保留 9 的口径。
- **适用章节**：00、16、18。
- **执行要求**：00 L140 改写；16 L3、18 L20 加注引 00 §6；R2 脚本检索“9 个子进程”应为 0（除历史决策记录中的被否方案）；18 章在 R1 仅做占位，R4 重写。
- **重访触发**：实现期任务拆分需要更多并行（改 00 §6 并由主进程批准）；若引入自动化并行 agent 编排改变写作用域模型。
- **状态**：**待裁决**（建议裁决如上，待主进程确认）。

---

## 3. 裁决之间的冲突与统一口径（以更晚、更具体者为准）

> 本节回应“此前裁决之间有冲突”的排查结果：A/D/DR 系列之间、裁决与研究稿之间、研究稿与草案之间存在若干口径不一致，按“更晚/更具体优先 + 语义结论保留”统一如下；所有 R1 子进程只认这里的最终口径。

### 3.1 A-01 与 D-01 的字段数冲突（重点）

- **事实**：A-01 写“热层 16 B/格”，其列举的 10 个字段 `biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + state u8 + flags u8` 实际合计 **14 B**（漏列 `flow_dir` 与 `resource`）；D-01 更晚、更具体，列出 11 个字段（补 `flow_dir u8`）= **15 B**，并写“按 R1 重排后凑 16 B，`rsv` 删除/并入”。
- **统一口径（最终）**：**以 D-01 为准**——字段语义、`state` 位布局、`flags` 位布局、`flow_dir` 编码、暖层 `EcoDynamic` 全部按 D-01；第 16 B 补回 03 L63 既有、D-01 未删除的 **`resource u8`**（高 4 位矿种、低 4 位丰度；与 R-WG §1.1.2 的 12 字段注册表逐字节一致，且 PB §3.1 已按此 12 字段核算内存）。A-01 的数值结论（16 B/格、1024²=16 MiB、2048²=64 MiB）与全部语义结论保留；A-01 的 10 字段清单作“被 D-01 取代”处理，不再引用。
- **最终 12 字段**：`biome, elev, water, moist, temp, veg, tree, owner, flags, flow_dir, resource, state`（偏移见 §4.1）。

### 3.2 其余口径统一（逐项）

| # | 冲突点 | 各方说法 | 统一口径 |
|---|---|---|---|
| 3.2.1 | `flow_dir` 的“无下游”编码 | 03 L98 与 R-WG §1.1.2 写“方向码 8=无下游”（3 位装不下 8，`8<<5` 溢出 u8）；D-01 写“低 5 位为河流等级，level=0 表示无下游、方向位清零；禁止 `8<<5`” | **D-01 优先**：高 3 位方向 0–7，低 5 位 level；无下游 = 整字节 `0x00`；`RiverClass` 由 `flux_est = 1 << level` 与 `gen_t` 阈值 `T/3T/9T/27T` 派生（level=0 → `flux_est=1` → None） |
| 3.2.2 | 群系匹配 | 04 草案“第一匹配” vs D-07“后者覆盖” | **D-07**：有序表最后匹配者生效，`rocky-wasteland` 必须首位；04 改写 |
| 3.2.3 | 段号 20/21/22 | R-WX §7.1 要 20 天气/21 信仰/22 世界规则；mod/LLM（rmm、theme-13/17）要 20 `mod_data`/21 `narrative_log`/22 `external_inputs` | **统一见 §4.6**：20 `mod_data`、21 `narrative_log`、22 `external_inputs`、23 `weather_hazard`、24 `faith_myth`、25 `elem_layer`、26 `ops_receipts`、27 `ecology`、28 `edit_history`；R-WX 的“22 世界规则”不设段（规则参数进 `rule_hash`/`data_hash`） |
| 3.2.4 | 每格预算 16 B vs 20 B | R-WX 摘要/正文提“实为 20 B/格”；A-01/D-01 定 16 B | **16 B 热层为准**（R-WX 的 20 B 指 04 草案叠加后的实际错误值，不是目标）；R1 20/21 章按 §4.1 引用 |
| 3.2.5 | `wb_save` 是否依赖 `wb_sim` | R-SA §1.2 依赖表 `wb_save → wb_sim`；D-03 更晚：“`wb_save` 不依赖 `wb_sim` 实现” | **D-03 优先**：`wb_save` 只依赖 `wb_core`/`wb_data`/`wb_api`（经 `wb_api` 的只读快照类型/trait）；R-SA 表作被 D-03 取代 |
| 3.2.6 | 13 §1.3 与 PB §3.7 | 13 §1.3 四档表用“抽象乡民”、无内容档；PB §3.7 建议修订列名（统计群体/抽象人口、内容档 C0–C2、实际地形内存） | 13 §1.3 为 owner，**数值上限沿用 13 §1.3**，列名/口径按 PB §3.7 修订（BL-C-16/BL-C-19） |
| 3.2.7 | 阶段数 8 vs 9 | 12 §1 八阶段；02 §4 九步；13 §1.4 预算表九行（含 publish） | **主键 = 12 §1 的 8 阶段 `PHASES`**；阶段 9 `publish` 为发布 I/O（02 §4 第 9 步、13 §1.4 第 9 行）；命名映射见 §4.2 |
| 3.2.8 | `SystemId` 编号 | 12 1–11；R-WX 12–16；R-SA 建议名单无编号；06 `Ignite`、05 `Steer`、08 `CULTURE`/`REALM_JOIN` | 统一 **§4.2 表**：1–11 沿用；12–16 按 R-WX；17–30 追加（`IGNITE` 保留现名）；31–63 预留 |
| 3.2.9 | `DeathCause` 三套 | 04 七项；06 八项；R-HL 十一项；08 `Battle(bid)` | **BL-C-15 并集 14 变体**（`wb_core::death`）；`Ledger` 13 列映射表不增列 |
| 3.2.10 | 默认档“抽象乡民” | theme-08 INBOX：“2000 具名 + 2 万有 ID 的抽象乡民”；R-SA C-19：默认档改“具名 + 统计群体”，抽象人口仅压力档；13 §1.3 原名“抽象乡民” | **§5 P0-2**：默认档 = 2,000 具名 + 20,000 统计群体（`GroupAgent`，可确定性展开，非逐人档案、不进 `LifeArchive`）；**抽象人口 200,000** 仅压力档启用并 HUD 标注 |
| 3.2.11 | 00 §2.1 已有条目 | 00 L57–66 已写 `flow_dir` 低 5 位、创世 `temp` 基准、`Where/Presence`、`Location::Consumed`、疆域字段（`Chunk.owner` 复用、`dist` 不落盘） | 与 D-01/BL-C-04/05/14 一致；00 R1 只需补三张表引用（字段注册表、SystemId、预算总表）与 `gen_t`；定义处按 BL-C-05 改为 06 |
| 3.2.12 | 08 的 T1–T3 | 08 草案只有 T0 经济；D-05 给 T0–T3 分层；R-HL 文档 052 条修改建议 | D-05 的 T1–T3 是 08 章的**增量补写**，不得写/暗示为“草案已有”；T3 属 M12+ 目标但结构字段须进 08 R1 |
| 3.2.13 | 05 的 `SystemId::Steer` 与 `Where` | 05 用 `layer/altitude`，06 用 `Where::Ground`；05 已有 `Steer` 常量 | 05 空中位置归 `Where::Air`（BL-C-05），`STEER` 登记为 18（BL-C-08） |

---

## 4. R1 冻结契约索引

### 4.0 索引状态

- `synthesis/blueprint/CONTRACTS-R0.md` **尚不存在**（截至本文件落盘，`synthesis/blueprint/` 下无此文件）；主进程在波 0 可引用本节或将其另存为 `CONTRACTS-R0.md` 并与本文件互链（若另存，内容以本节为准）。
- 已存在的配套契约文件：`evidence-ledger.md`（EV 台账，v1.0）、`PERF_BUDGET.md`（v1.0）、`R1_CHAPTER_BRIEFS.md`、`SHARED_CONTEXT.md`、`synthesis/CONFLICT_ADJUDICATION.md`、`INBOX.md`。
- 尚未见到（R1 子进程不要假设其存在，按本文件与 R1 任务书执行）：`CHANGES-R1.md`、`iteration-log.md`、`synthesis/blueprint/notes/`（见 R1_CHAPTER_BRIEFS §5 #3）。

### 4.1 每格字段注册表（D-01 终稿，owner：03；00 §2.1 发布）

**热层 `CellFields` / `TerrainBase`：固定 16 B/格**（常驻、入裁决、入档段 18、入 `world_hash`；`size_of::<CellFields>() == 16` 进 CI）

| 偏移 | 字段 | 类型 | 位宽 | 语义 | 入档 | 入哈希 |
|---:|---|---|---:|---|---|---|
| 0 | `biome` | `u8` | 8 | `BiomeId`（0–25，26 个，见 §4.9） | ✓ | ✓ |
| 1–2 | `elev` | `i16` | 16 | 床面高程（分米，海平面 0） | ✓ | ✓ |
| 3 | `water` | `u8` | 8 | 基准水深（分米，0 为陆） | ✓ | ✓ |
| 4 | `moist` | `u8` | 8 | 权威湿度 0–255 | ✓ | ✓ |
| 5 | `temp` | `i8` | 8 | **基准温度**（°C，不含季节/局部热源） | ✓ | ✓ |
| 6 | `veg` | `u8` | 8 | 植被量 0–255 | ✓ | ✓ |
| 7 | `tree` | `u8` | 8 | 树高（米） | ✓ | ✓ |
| 8–11 | `owner` | `u32` | 32 | 领土 `RealmId`（0 无主，实际控制；BL-C-04） | ✓ | ✓ |
| 12 | `flags` | `u8` | 8 | 位标志（见下） | ✓ | ✓ |
| 13 | `flow_dir` | `u8` | 8 | 高 3 位下游方向 0–7；低 5 位 `min(31, ilog2(flux))`；level=0=无下游且方向位清零（整字节 0） | ✓ | ✓ |
| 14 | `resource` | `u8` | 8 | 高 4 位矿种、低 4 位丰度 | ✓ | ✓ |
| 15 | `state` | `u8` | 8 | 位 1:0 火（0 无/1 燃烧/2 焦土/3 保留）；位 3:2 冰（0/1 薄/2 厚/3 保留）；位 7:4 `stage` 演替阶段（见下） | ✓ | ✓ |

- `flags` 位：0 `FRESH` 内陆淡水；1 `BRACKISH` 河口半咸；2 `SNOW` 冬雪（原 `ICE` 迁出）；3 `BRIDGE` 桥；4 `SPARE4`（码头/栈桥或农田，预留）；5 `ROAD` 道路；6 `LAKE_OUTLET` 湖溢流点；7 `SPARE7`（盐碱/污染，预留）。**火/冰位已移除**，一律读 `state`（访问器 `fire_state()/ice_thickness()/is_frozen()/succ_stage()`）。
- `state.stage`：0 稳定；1–7 退化链深度；8–15 恢复阶段。**单一写入者**：`climate` 写冰/雪，`fire` 写 `state.fire` 与 `Burns`，`ecology` 写 `state.stage` 与暖层 `recover`。
- **暖层（按块/稀疏、入档段 18，不占热层）**：`EcoDynamic`（`grazed u8` + `recover u8`，按 64×64 块懒分配、仅发生块，最坏 2 B/格，入档稀疏/RLE）；`TerritoryChunk`（`settlement_owner u32` 入档，仅聚落/声索块；`dist u8` 不落盘）；`ElemChunk`（`kind u8 + aux u8 + temp i16`，4 B/格、仅活跃 32×32 块，入档段 25，A-02）。
- **冷层/派生（不占每格热预算、不存档）**：`ClimateGrid`（`C = clamp(size/4,128,256)`，9 B/粗格）；`AirField/HeatField`（粗格 `CELL=4`，双缓冲）；`shadow: Vec<i8>`（派生，读档由 `sweep_line` 重建）；`NPP`（可重算）；`corner_elev/corner_mix`（查询派生）。
- **内存口径**：热层 512²=4 MiB、1024²=16 MiB、2048²=64 MiB；典型稳态 512²≈5–6 MiB、1024²≈18–22 MiB、2048²≈72–90 MiB、全暖层最坏≈101 MiB（PB §3.1）。**不得把 16 B/格写成地形总内存。**

### 4.2 `SystemId` 总表与阶段表（owner：`wb_core::sys`，12 §2 发布）

**`SystemId` 总表（`pub struct SystemId(pub u16)`；全大写；追加不复用）**

| 号 | 常量 | 来源/用途 | 号 | 常量 | 来源/用途 |
|---:|---|---|---:|---|---|
| 1 | `PERCEPTION` | 12 §2 原表 | 16 | `DOOM` | R-WX（末日脚本） |
| 2 | `PLANNING` | 12 §2 原表 | 17 | `WORLD_GEN` | 03 L134（`WorldGen` 更名大写） |
| 3 | `ADJUDICATE` | 12 §2 原表 | 18 | `STEER` | 05 L292 |
| 4 | `MOVE` | 12 §2 原表 | 19 | `WIND` | 04 L120（取代 `hash(...,"wind")`/`Wind`） |
| 5 | `ECONOMY` | 12 §2 原表 | 20 | `CULTURE` | 08 L185 |
| 6 | `REALM` | 12 §2 原表 | 21 | `REALM_JOIN` | 08 L243 |
| 7 | `BATTLE` | 12 §2 原表 | 22 | `TREATY` | 基线 C-08（08 外交协议） |
| 8 | `TERRITORY` | 12 §2 原表 | 23 | `SPAWN` | R-SA SA-04（生成/投放） |
| 9 | `FIRE` | 12 §2（04 的 `Fire` 改大写） | 24 | `IGNITE` | 06 L540（火种户抽样，保留现名） |
| 10 | `CLIMATE` | 12 §2 原表 | 25 | `COMBAT` | R-SA SA-04 |
| 11 | `ECOLOGY` | 12 §2 原表 | 26 | `PATH_TIE` | R-SA SA-04 |
| 12 | `WEATHER` | R-WX WX-33/42（预留） | 27 | `RTSIM` | R-SA SA-04 |
| 13 | `HAZARD` | R-WX（预留） | 28 | `LIFE_EVENT` | R-HL 人生事件引擎 |
| 14 | `POWER` | R-WX（神力） | 29 | `RUMOR` | R-SA SA-04 |
| 15 | `FAITH` | R-WX（信仰） | 30 | `CONTENT_GEN` | R-SA SA-04（内容生成/变体） |
| — | 31–63 | 预留（追加，不复用） | — | — | — |

**阶段表（12 §1 八阶段为主键；9=publish 为发布 I/O；周期系统在阶段 7/2 内按分频注册表 §4.8 执行）**

| # | 阶段 | 并行 | 随机流（SystemId） | 输出 |
|---:|---|---|---|---|
| 1 | 命令 `Command`（=02 §4 `apply_commands`） | 否（按 `seq` 串行） | 无 | 已应用命令列表 |
| 2 | 环境 `Environment`（气候/火/水/植被/（新增）元素层/天气） | 是（按空间块，各写各的脏格） | `FIRE`、`CLIMATE`、`WEATHER`、`HAZARD` | 地形变更集 |
| 3 | 感知 `Perception` | 是（分区） | `PERCEPTION` | `Vec<Vec<Intent>>` |
| 4 | 规划 `Planning` | 是（分区） | `PLANNING`、`STEER`、`PATH_TIE`、`LIFE_EVENT`、`RTSIM` | 同上 |
| 5 | 裁决 `Adjudicate` | 否（串行，稳定 ID 序） | `ADJUDICATE` | 已排序裁决列表 |
| 6 | 移动/保管 `Move`（=02 `commit`） | 否（串行） | `MOVE`、`POWER`（神力 apply） | `Receipt` 流 |
| 7 | 周期 `Cycle`（=02 `cycles`；分频） | 否（内部可并行） | `ECONOMY`、`REALM`、`REALM_JOIN`、`TREATY`、`BATTLE`、`TERRITORY`、`ECOLOGY`、`CULTURE`、`FAITH`、`DOOM` | 结算事实 |
| 8 | 事件 `Event`（=02 `events/facts`） | 否（串行） | 无 | `Delta` + `Fact` |
| 9 | 发布 `publish`（02 §4 第 9 步，I/O） | 否 | 无 | 三缓冲差量/快照 |

### 4.3 crate 依赖表（D-03 + D-09 + theme-04/13/14/17/19；`wb_api` 为纯类型契约 crate）

| crate | 职责 | 允许依赖 | 禁止依赖 |
|---|---|---|---|
| `wb_core` | `Id` 族、`Tick`、`Cell`、`Layer`、`OrderKey`、`SystemId`、无状态 RNG/哈希、Q12 定点与查表、`Where`/`DeathCause` 纯类型、错误 | 仅 `std`（可 `smallvec`） | 任何引擎/IO/并行库/业务 crate |
| `wb_api` | 纯类型契约：`FrameDelta`、`ViewSource`、`Observation`、`Intent`、`Command`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、只读快照 trait | `wb_core` | `wb_sim`、`wb_world`、`wb_save`、`bevy_*`、`rayon` |
| `wb_data` | RON schema、继承/标签/变体编译、`validate()`、未读字段审计、`data_hash`、内容注册表、周期/相位常量 | `wb_core`、`serde`、`ron`、`thiserror` | `wb_sim`、`bevy_*` |
| `wb_path` | 空间索引、`PassGrid` 契约、A*/流场/分区/走廊、路径请求队列、`DIR8` | `wb_core` | `wb_world`（不认 `Chunk`）、`wb_sim`、`bevy_*` |
| `wb_world` | `WorldMap`/`Chunk`/`CellFields`、生成管线、`edit`/`revision`、`rehydro`、`sweep_line`、火/水/气候场；`wb_world::elem` 稀疏元素层（A-02） | `wb_core`、`wb_data`、`wb_path`、`wb_api` | `wb_sim`、`bevy_*` |
| `wb_sim` | 名册/动物/物品/工单、感知-决策-裁决-提交、周期结算、事件归档、LOD/调度、`death::kill` | `wb_core`、`wb_data`、`wb_path`、`wb_world`、`wb_api`、`rayon`、`serde`、`thiserror` | `bevy_*`、`winit`、`wgpu`、`wb_save`、`wb_net`、`wb_script` |
| `wb_save` | 快照/差量编码、压缩、校验、迁移、重放日志、段表 | `wb_core`、`wb_data`、`wb_api` | `wb_sim` 实现（D-03）、`bevy_*`、`wb_app` |
| `wb_render` | 2D 渲染：分块瓦片、精灵合批、光照、LOD；只读快照视图 | `wb_core`、`wb_api`、`bevy` 子 crate（拆分失败即并入 `wb_app`） | `wb_save`、`wb_sim` 写接口 |
| `wb_app` | Bevy 0.20.1 应用、输入、UI（`bevy_ui`；调试 `egui`）、`SimBridge`、命令发送、快照接收 | `wb_render`、`wb_api`（+ 装配门面） | — |
| `wb_headless` | CLI：生成/长跑/重放/基准/场景/故障注入 | `wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`、`wb_core`、`wb_api` | `bevy_*` |
| `wb_script` | 可选脚本层（五条硬约束，D-09）：只依赖 `wb_core` + `wb_api` | `wb_core`、`wb_api` | `wb_sim` 内部、`bevy_*` |
| `wb_mod` | Mod 清单/启用/钩子/配置/VFS/闭集 Patch | `wb_core`、`wb_data`、`wb_api` | `wb_sim` 内部、`bevy_*` |
| `wb_narrative`（可选，feature 关） | LLM 叙述层：`Proposal → Adjudication → Fact/NarrativeLog`；段 21/22 | `wb_api`、`wb_core`、`wb_save` | `wb_sim` |
| `wb_net`（P2 可选） | 主机排序锁步、命令批次、快照 cut-over | `wb_api`、`wb_save`、`wb_core` | 默认构建不启用 |

> 禁止依赖列表来自 D-03/D-09、theme-04 §7.2、theme-19；CI 双向 `cargo tree` 门禁。依赖方向统一写作表而非单箭头；`wb_render` 子 crate 拆分不列为硬约束（R-SA Q-04）。

### 4.4 性能预算总表（数字入口 `PERF_BUDGET.md`；蓝图 owner 13 §1.3，C-16/D-10）

- **四档总表**（13 §1.3，按 PB §3.7 修订列名；数值上限不变）：

| 档 | 地图 | 具名个体 | 统计群体/抽象人口 | 单步 P95 | 单步 P99 | 稳态内存上限 | 冷启动 | 存档峰值 | 存档大小（需地形压缩，GAP-P13） | 内容档 |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---|
| 小 | 512² | 500 | 5,000 统计群体 | ≤2 ms | ≤4 ms | ≤192 MiB | ≤1 s | ≤256 MiB | ≤2 MiB | C0 |
| 默认 | 1024² | 2,000 | 20,000 统计群体（抽象人口仅压力档） | ≤4 ms | ≤8 ms | ≤512 MiB | ≤3 s | ≤1 GiB | ≤8 MiB | C1 |
| 大 | 2048² | 8,000 | 80,000 统计群体 | ≤8 ms | ≤16 ms | ≤1 GiB | ≤8 s | ≤2 GiB | ≤32 MiB | C2 |
| 压力 | 2048² | 20,000 | 200,000 抽象人口（HUD 显式标注） | ≤12 ms（尽力） | ≤24 ms | ≤2 GiB | ≤15 s | ≤4 GiB | ≤64 MiB | C2 |

- **倍率—预算换算**（PB §3.2）：1×=10 tick/s（100 ms/步）；10×=10 ms；25×=4 ms（=默认档 P95 设计上限）；50×=2 ms；100×=1 ms（尽力；HUD 报实测倍率）。
- **1024² 默认档阶段预算**（13 §1.4 / PB §3.3）：1 apply_commands 0.05；2a environment 0.30；2b grid_physics 0.50–0.60（待裁，GAP-P15）；3 perception 1.00；4 planning 0.80；5 adjudicate 0.25；6 commit 0.60；7 cycles 0.40；8 events 0.20；9 publish 0.40；合计 4.00 ms（叠 2b 后 4.5–4.6 ms 须借预算或调总预算，R1 列入 13 开放问题）。
- **实测锚点（EV-P，【原型实测·开发机】，i7-12700H/单线程/3 次中位/约 50% 背景负载，[原型未迁移]）**：CA 全图 1024² 1.79 ms、2048² 7.74 ms；脏块 0.08–0.77 ms；并行 4/8 线程 2.8–3.0×/4.7–5.3×；空间查询 1.0–1.1 µs；A* 短 8.6 µs/长 381 µs；流场建场 1.96 ms；存档 100k 1.22/1.38 ms；调度相位分组 0.103 ms（详见 PB §2.1，EV-P01…P16 待台账 owner 合入 `evidence-ledger.md` §8）。
- **降级顺序**（PB §3.6）：脏块 → 远区积分 → LOD → 分帧 → 阶段 2/3/4 并行 → 渲染独立降档；不得静默丢步，不得改模拟精度。
- **引用语法**（PB §6.1）：`（见 PERF_BUDGET.md §2.1 / EV-P01，【原型实测·开发机】）`；预算结论 `（见 PERF_BUDGET.md §3.3 / EV-P01、P03）`；推算标 `[推算]`；未出原型 `[待实测] + GAP-Pxx`。
- **待裁缺口**（不在 R1 自选边，进 13 开放问题）：GAP-P15（2b 元素层 0.5–0.6 ms 是否单列）、GAP-P17（PathQueue 1.0 ms vs planning 0.80 ms）、GAP-P13（地形压缩后存档体积）、render-demo/script-bench 未出数（一律 `[未运行]`，不得引用 FPS）。

### 4.5 数字戳规则与证据台账（DR-04、DR-02、DR-06、DR-07）

- **六档主戳**（必选其一）：`【前作实测·现行】`、`【旧构建】`（可叠 `·旧规则` 写作 `【旧构建·旧规则】`）、`【推算】`、`【代码事实】`、`【复盘记录·待复现】`、`【未找到依据】`；原型专用建议戳 `【原型实测·开发机】`（PB §6.5，等效于“代码事实+实测”，须带口径）。
- **EV 编号**：`EV-01…EV-99` 前作（`evidence-ledger.md`，EV-01…22 与 R-PL §4.2 一一对应，不改号）；`EV-P01…EV-P99` 本项目原型；`EV-X01…` 外部资料（预留）。
- **强制要素**：每个数字 = 数值 + 状态戳 + 行内锚点 `[依据: 项目-id §节 | 专题 TNN | 前作 文件:行 | 推断]`；口径最小字段集（构建、规则版本、种子/地图/步数、测量位置、内存口径、样本数）；无出处写 `[本稿推断，待验证]` 并进 `## 开放问题`。
- **原型迁移门（DR-06）**：引用原型实测须带 fixture + test + 编译配置（release, lto=thin, codegen-units=1）+ 主机 + 差异说明，或标 `[原型未迁移]`；原型数字**不得写成新项目验收阈值**（PB §6.3 禁止清单）。
- **证据等级（DR-07）**：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断；闭源游戏（WorldBox）只写“公开声称/第三方观察”；【摘要】级只能支撑方向性表述。
- **禁用表述**（PB §6.3）：不把 `[推算]` 写成实测；不引用未出数的渲染/脚本数字；不混引 EV-01/EV-02；不把“16 B/格、2048² 64 MiB”写成地形总内存；不把“模拟线程+阶段 2/3/4 并行”写成“全阶段多线程/后台线程写世界”。

### 4.6 存档段号分配表（12 §6 owner；BL-C-26）

| 段 | 内容 | 状态 |
|---:|---|---|
| 0–19 | 12 §6 原段（0 magic、1 版本头、2 world_id、3 rule_hash、4 data_hash、5 时钟、6 ID 高水位、7 名册、8 亲属、9 容器 custody、10 预留 reserved、11 工序、12 个人所知、13 待送消息、14 事实、15 交通、16 政权、17 随机状态、18 地形、19 全文 blake3） | 保留原编号；段 17 按 BL-C-09 改、段 18 按 BL-C-26 扩；19 的 blake3 覆盖 0–28（`narrative_log` 纳入整档校验但不入 `world_hash`） |
| 20 | `mod_data`：`BTreeMap<ModId, ModData { save_schema, state }>`（未知命名空间保留） | 新增（theme-13、rmm） |
| 21 | `narrative_log`：`Vec<NarrativeRecord>`（id, task, tick, text, cited_fact_ids, prompt_hash, model, source） | 新增（rmm、theme-17；不进 `world_hash`） |
| 22 | `external_inputs`：LLM 外部输入索引/内容 `{seq, tick, kind, prompt_hash, body}` | 新增（rmm） |
| 23 | `weather_hazard`：`WeatherState`、`WeatherCell[]`、`Hazards`、`Embers`、`ScheduledOp`、`PowerState`、`WeatherId/HazardId` 高水位 | 新增（R-WX §7.1） |
| 24 | `faith_myth`：`FaithState`、`Modifiers`、`Relics`、`Ruins`、`DoomRun` | 新增（R-WX §7.1） |
| 25 | `elem_layer`：`ElemChunk` 稀疏元素层 | 新增（A-02 独立分区；R-WG WG-35j） |
| 26 | `ops_receipts`：`custody.ops` 窗口（在途区间 + 最近 W=4096 条） | 新增（BL-C-23） |
| 27 | `ecology`：`Burns`、`Ledger`、`corpses`、`meals`、`detritus_pool` | 新增（04） |
| 28 | `edit_history`：`History.pages/snaps`（可选裁剪） | 新增可选（BL-C-20） |
| 29–31 | 预留（如省份/文化/宗教扩展） | 预留 |
| 32–63 | 预留 | 预留 |

规则：旧档缺新段视为空表 + `Assumption::MissingField`；`minor` 追加；`world_hash` 覆盖段 18（热层 12 数组 + 暖层稀疏）+ 段 7/9/11/15/16 等模拟相关 + 段 23/24/25/27；不含段 21/22（展示/外部输入）与派生缓存（`shadow`/`dist`）。

### 4.7 类型登记簿 owner 表（02 附录为唯一真源；BL-C-07）

| 类型 | owner 章 | 定义/备注 | 入档段 |
|---|---|---|---:|
| `CellFields/TerrainBase`、`Chunk`、`WorldMap`、`WorldHeader`、`StageSeeds` | 03（00 §2.1 发布注册表） | `gen_t`、`gen_version` 在 `WorldMap`/`WorldHeader` | 18 |
| `EcoDynamic` | 04 | 暖层 `grazed/recover` | 18 |
| `TerritoryChunk`/`TerritoryField` | 08（存储归 03 暖层） | `settlement_owner` 入档、`dist` 不落盘 | 18 |
| `ElemChunk`、元素表 | 19 | 稀疏元素层（`wb_world::elem`） | 25 |
| `WeatherState`、`WeatherCell`、`WeatherKind`、`Hazard`、`PowerOp` | 21（`PowerOp` 纯类型在 `wb_api`） | 13 种 `WeatherKind` 见 §4.9 | 23/24 |
| `Fauna`、`MythState`、`CreatureDef` | 05（`CreatureDef` 20 章消费） | `Fauna` 字段与 05 L54 对齐 | 7 |
| `Roster`、`Where`、`Presence`、`DeathCause`（说明）、`LifeArchive`、`CompactArchive`、`CreatureArchive`、`Persona/SkillSet/RelGraph/MoodState/MemorySlots` | 06；`DeathCause` 定义在 `wb_core::death` | `Where::Air { cell, altitude }` | 7/8/12/14 |
| `Location`、`Item`、`Transfer`、`Receipt`、`Reservation`、`Job/JobStep`、`BlueprintDef`、`RecipeDef`、`Stockpile`、`Vessel` | 07（`Location` 亦见 02 §3.5） | 统一 `Location::Consumed` | 9/11/15/26 |
| `Realm`、`Settlement`、`Market`、`GoodMap`、`Price`、`TaxLedger`、`Treasury`、`Stability`、`Culture`、`Faith/FaithState`、`Dynasty`、`Treaty`、`Motion`、`Army`、`Battle`、`TradeRoute` | 08（`FaithState` 可与 21 共用字段名） | T1–T3 为 D-05 增量 | 16/27 |
| `PassGrid`、`Reach`、`Wake`、`PathRequest` | 09 | 路径/空间索引 | —（派生） |
| `Event`/`Fact`、`EventLog`、`ChronicleEntry`、`StoryPattern` | 22（`Event` 见 12/06） | 编年史 | 14（Fact） |
| `Command`、`CommandKind`、`NarrativeProposal`、`NarrativeLog`、`ExternalInput` | 23/24（`Command` 基型在 `wb_api`） | `CommandKind::Power(PowerOp)` 在 21 定义 | 20/21/22 |
| `FrameDelta`、`ViewSource`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent` | `wb_api`（D-03/D-09） | 纯类型契约 | — |

### 4.8 分频注册表（owner 13 §5；BL-C-11）

- 位置：13 §5 升级为《全项目分频注册表》，其它章引用；初始行见 BL-C-11 执行要求（火/移动/战斗 1；植被 10；季节 100；`ClimateGrid` 100；感知 2–4；家庭/需求 8；生育 40；聚落 16；经济/政权/议案复核 40；议案发起 120；账本 400；天气体 8；信仰 100；末日 40；远区积分 8；统计面板 25 帧仅视图）。
- 相位函数：`hash(seed, sys, entity_id) % period`（稳定 ID 错峰）；错峰概率必须配累计 dt/`discrete_chance`（C-03 裁决）；周期与相位常量入 `wb_data` 并计入 `data_hash`。
- 参考：R-WG §3.9（气候/生态/元素层切片）、13 L194–201（草案原表）、`themes/05-simulation-loop-scheduling.md`。

### 4.9 其它冻结口径（速查）

- **图层总表**（owner 11；BL-C-13）：01 U4 七项（地形/温度/湿度/资源/疆域/威胁/物种分布）+ 08 五套（忠诚热度/战争/贸易/科技/饥荒）；疆域三层档（实际控制/行政边界/无主地）；删“关闭”；图层只存 `wb_app::LayerState`，不改模拟。
- **`WeatherKind` 13 种**（owner 21；R-WX §2.2）：`Clear, Cloudy, Overcast, Fog, Rain, Snow, Blizzard, Thunderstorm, Gale, Drought, ColdWave, HeatWave, Sandstorm`；05 的 `Cue::Weather` 按 WX-23 改为由 21 章广播（`Cue::Hazard` 单独定义），04/21 定义产生规则，不每 tick 每人对全图天气发 Cue。
- **生境 26 条**（owner 03 §4.10；BL-C-21）：16 陆 + 10 水/冰，`BiomeId` 0–25；`estuary` 归浅海保 `BRACKISH`；01 W2 18 项映射表附 03 §4.10。
- **调色板 64 色**（owner 10 §7.4；BL-C-21）：P01–P64 十六进制两两唯一（改 P60 为 `#2f7d8c` [待定]），脚本断言；HD 档另立规格（25）。
- **需求字段 Q12**（owner 02 登记、05/06 共用；BL-C-10）：`hunger/energy/health/social: u16` [0,4096]；`safety` 派生不存；`needs.ron` 共享阈值。
- **双密度**（owner 00 §2 / 10 §7.1；BL-C-25）：地表 4 px/m（16 px/格 @1×）；竖立物 10 px/m；缩放以 px/格（10 §4），美术以 px/m。
- **LOD 阈值**（owner 10 §4；BL-C-17）：<4 / 4–16 / ≥16 px/格；滞回 4.0/3.2、16.0/12.8；13 §7、10 §9.3 只引用。
- **抽象人口**（§5 P0-2）：默认档 2,000 具名 + 20,000 统计群体；压力档 200,000 抽象人口（HUD 标注，可确定性展开）。
- **Bevy 版本**（D-03；BL-C-24）：0.20.1 或锁 `=0.18.1`；`wb_app` 只映射当前档位可见实体。

### 4.10 R1 子进程开工核对（10 问，均可由本文件回答）

1. 每格热层多少字节、包含哪些字段？（§4.1：16 B、12 字段）
2. `state` 与 `flags` 谁权威？火/冰位在哪？（§4.1：`state`；`flags` 位 2=`SNOW`、位 4/7 预留）
3. `flow_dir` 的位怎么分、无下游怎么写？（§4.1/§3.2.1：高 3 位方向，低 5 位 level；level=0 → `0x00`）
4. 我要用的随机流 `SystemId` 是多少、`salt` 怎么传？（§4.2；BL-C-09：`salt_tag` 调用点常量）
5. 我该在九步/八阶段的哪一步读写？（§4.2：8 阶段主键 + 9 publish；阶段 7 分频）
6. 我的 crate 能依赖谁、不能依赖谁？（§4.3）
7. 性能数字引哪里、怎么写？（§4.4：13 §1.3 + PB §6.1 + EV-P）
8. 新存档字段放哪个段、要不要入 `world_hash`？（§4.6）
9. 这个类型谁 owner、字段该登记到哪？（§4.7；02 类型登记簿）
10. 这个数字要带什么戳？（§4.5：六档戳 + EV 号 + `[依据:…]`）

---

## 5. P0 待裁决清单——最终裁决建议（来自 R1_CHAPTER_BRIEFS §5 #9）

> 以下 6 项是 R1 波 1 前主进程要求统一拍板的 P0 项。每项给出**明确择一**、理由、执行落点与状态。标“已裁决”的引既有裁决并补实现口径；其余为建议裁决，待主进程确认（R1 按此先写）。

### P0-1 确定性 A/B

- **择一**：**案 A 为基线**（L1：同构建×同平台×同线程×同 `data_hash`×同命令序列 → `world_hash` 逐字节一致，首版硬门禁；跨平台只承诺 L2“逻辑一致”；`f32` 只走唯一白名单且不进裁决/`world_hash`；生成期允许 `f64` 的 `+ − × ÷ floor round sqrt` 并承诺 `content_hash` 跨平台一致）。**全定点/查表（案 B）列为 M13 可选项**（仅当跨平台联机/云存档逐字节校验需要时，对概率、坐标热点优先启用）。
- **理由**：① D-02 已裁（Af 级）；② 案 B 需把噪声、三角、指数全部查表，美术/物理调参成本高，且 04/05/06 的四处浮点可被 `SPREAD_LUT`/`DIR8`/Q12 替换表以可控成本消除（R-WG §1.2）；③ 首版目标是单机（D-04 P0–P1），L1 足够支撑回放/长跑/截图回归；④ 联机 P2 锁步用 L1（同构建）即可，跨构建一致由 L2 承担。
- **执行**：见 BL-C-02（02 §5/12 §2 改写、白名单、替换表、`world_hash` 量化、CI 门禁）；R1 02/12/04/05/06 章必须按此落文。
- **状态**：**已裁决**（D-02；本条为追认与写作口径）。

### P0-2 抽象乡民口径

- **择一**：**默认档不启用“抽象乡民”**。默认档（1024²）= **2,000 具名个体 + 20,000 统计群体（`GroupAgent`）**：统计群体持成员永久 ID 列表或可确定性展开 `expand(seed, group_id, tick) -> Vec<PersonId>`，参与聚落账本、派工与迁徙聚合，但**不进 `LifeArchive` 逐人档案、不模拟逐人需求/AI**；**“抽象乡民/抽象人口”仅压力档（2048²、200,000）存在**，HUD 显式标注“抽象”，可确定性展开近似名单、只进聚落账本。野生动物同样用统计群体作为默认背景生态，可见/具名个体单独建档。
- **理由**：① 铁律 2 禁止“一个图标代表两千人”的假数量；② 前作教训（V1 20 万乡民使口径失守）与 WorldBox“数量与画面脱节”反面；③ R-SA C-19 与 PB §3.7 已按此改写 13 §1.3；④ 与 D-05/theme-09（8 经济）不冲突，保留聚落级聚合；⑤ 与 R-HL Q-HC-04 的 B 选项（默认 100% 具名、压力档才抽象）一致。
- **执行**：01 P2 与 13 §1.3/§1.4 列名改“统计群体/抽象人口（仅压力档）”；铁律 2 加注释“统计群体须可确定性展开为永久 ID，不得凭空造数”；13 §4 远区积分用于统计群体；06 的 L3 档只服务统计群体与压力档；14 增加“幽灵人口守卫”测试（可展开、可对账）；DR-05 不沿用 5 万–20 万抽象乡民继续有效。
- **状态**：**待主进程确认**（建议如上；与 R-SA C-19/PB §3.7 一致）。

### P0-3 价格定点类型

- **择一**：价格与供需系数统一用 **Q12 定点 `i32`（4096 = 1.0）**——`Price(i32)`、`Target(i32)`、`Confidence(u16)`；EMA/平滑用整数：`new = (old * (4096 − k) + x * k) >> 12`（`k = 0.02 → 82`、`k = 0.0075 → 31`，四舍五入常数写入 `economy.ron`）；价格比值、置信度、期望/实际概率全为 Q12/千分比整数；**不得用 f32/f64 进裁决或 `world_hash`**；显示层（UI 十进制）在 `wb_app` 换算。分工：05 的效用打分用千分位 `i32`（[0,1000]），价格用 Q12，二者不混用，换算只经数据表。
- **理由**：① D-05 已定“Q12 定点”（alpha speed 0.02、smoothing 0.0075、置信度 +1/365、期望/实际双概率），本条只把类型从“Q12”定型到具体 Rust 类型；② 与 BL-C-02 的整数裁决白名单一致；③ i32 Q12 可表示 ±524,288 倍单位价（[i32::MAX]/4096），远超价格波动范围；④ 避免 f32 EMA 的跨平台末位差异。
- **执行**：08 §2B `Market/Price/Cost` 的字段类型明确为 Q12 `i32`（或 newtype `Price(i32)`，`#[repr(transparent)]`）；`bench_price_200x8` 基准按整数实现；12 `world_hash` 包含 `Price` 定点值；R-HL Q-HC-07 关联项按 08 数据表。
- **状态**：**已裁决**（D-05 定 Q12；本条为实现定型，待主进程确认类型名 `Price(i32)`）。

### P0-4 货币是否主线

- **择一**：**“粮本位起步，货币不进主线”**——主线按 D-05 的 T0（库存池+配方+最低库存派单）→ T1（聚落 `Market`，16 商品 `GoodMap`，Q12 供需反馈价）→ T2（**`Coin` 作为普通商品** `Good` 之一 + 价差触发的贸易路线/商队，抵达回执入账）→ T3（税—国库—稳定度）。**默认计价/工资以粮与实物为准**（粮本位）；**铸币（Mint）、完整货币工资、汇率/央行不做**；`Coin` 的铸币/工资变体列为 **M12+ 可选项**（R-HL Q-HC-01 的 B 案），不进首版验收；08 可先建 `Coin` 的 `GoodId` 枚举项（预留），玩家 UI 显示单位由数据表配置切换。
- **理由**：① R-HL Q-HC-01 推荐 A 起步、B 后置；② 一般均衡/央行/汇率明确不做（D-05），过早引入货币会拉高 08 复杂度、UI 与存档成本（R-HL 影响列）；③ 前作与调研中货币-工资-欠薪（DwarfCorp）是后期内容；④ 粮本位与 06 的“5–6 单位粮/成人/年”口粮单位、08 的税收单位直接衔接（00 §2.1 口粮单位行）。
- **执行**：08 §2D 写“T2 Coin 为普通商品；M12+ 可选铸币/工资”；11 面板“税率/国库/年收支”不出现“汇率/货币供应”；13/16 的 M11 贸易里程碑验收只考 T2 商品与商队，不考铸币。
- **状态**：**待主进程确认**（建议如上；D-05 的 T0–T3 为已裁决框架）。

### P0-5 区划/字段归属

- **择一**：按下表冻结归属（与 §4.1/§4.7 一致）：
  - **每格热层字段**：owner 03，00 §2.1 发布注册表（`Chunk.owner` 热层偏移 8–11，08 定义语义）；
  - **行政边界**：`TerritoryChunk.settlement_owner` 暖层稀疏，owner 08（不占热层）；`dist` 为派生缓存；`ProminenceCell`（仅多政体/边疆格）为 M12+ 可选；
  - **`Where/Presence`**：owner 06；`Layer` 枚举归 `wb_core`；05 的空中位置归 `Where::Air`；
  - **需求 Q12 字段**：定义处 02 登记簿、owner 06（`Roster`）与 05（`Fauna`）共用 `needs.ron`；
  - **省份/宗教/文化/王朝/附庸**：全部列为 **M12+ 可选扩展**（theme-08 建议④；T3 另有 `Stability/Faith` 基础字段），首版不建每格省份层、不建 `CellGroup` 式每格人口群、不建独立离屏表；
  - **`SystemId`/`StageSeeds`/`DeathCause`**：`wb_core`（纯类型）；**类型登记簿** owner 02。
- **理由**：① 热层 16 B 已满，任何新每格字段须走“删派生→暖层→拆冷热→20 B 评审”（A-01/D-01）；② 08 的 `Field` 5 B/格不进热层才能守住 16 B；③ 省份/宗教属 M12+ 内容，提前建模会违反“先让一条关系完整跑通”（铁律 6）并放大 GAP-06 范围；④ 与 R-WG §1.1.3/R-HL 四件横向约定一致。
- **执行**：08 §10 改 `TerritoryChunk`；00 §2.1 增归属行；11 图层按 BL-C-13；12 段表按 §4.6；02 类型登记簿按 §4.7；22 章只消费 `owner/settlement_owner`，不得自建区划字段。
- **状态**：**待主进程确认**（建议如上；与 D-01 一致部分为已裁决）。

### P0-6 原型数据引用规则

- **择一**：**严格执行 DR-06 + PB §6 引用规范**：
  1. 引用原型实测一律写 `（见 PERF_BUDGET.md §x / EV-Pxx，【原型实测·开发机】）`，并带口径（i7-12700H 14C/20T、默认单线程、3 次取中位、约 50% 背景负载、rustc 1.100.1 release lto=thin）；用于验收/阈值语境必须标 `[原型未迁移]` 或附 fixture + test + 差异说明。
  2. **原型数字不得当新项目验收阈值、不得写“新项目已达到”**；验收阈值用 13 §1.3 设计目标（BL-C-16）。
  3. 未出数的 render-demo/script-bench 一律 `[未运行]`/`[待实测]` + GAP-P 编号，不得引用 FPS 或“预计达标”。
  4. 数字只写 `EV-Pxx`/`EV-xx`（由 `evidence-ledger.md` 维护，EV-P01…P16 待 owner 合入 §8）；蓝图正文不另造数字；`[推算]` 必须保留并给公式；`【未找到依据】` 不得当事实。
  5. 原型结论进蓝图前须有 `fixture + test`（sim-core 的 11 项单测/基准校验）与“与蓝图层面的差异”一句（如 CA 为简化沙/水、空间索引为 FxHashMap 非 CSR、流场为 BFS 非 Dijkstra、存档未测磁盘/压缩）。
- **理由**：① DR-06 已裁；② PB §6.3 的 6 条禁止清单直接对应 R1 常见误用；③ 原型是开发机微基准且带 50% 背景负载，直接当阈值会误导 M13；④ 与 DR-02/DR-04/DR-05 的数字纪律一致。
- **执行**：R1 02/03/04/05/09/11/12/13/16/19 引用 PB 时按 PB §6.2 映射表；13 章按 PB §4 的 16 条修订逐条改 13 §1.3/§1.5；R2 审校抽检 EV-P 同源同口径。
- **状态**：**已裁决**（DR-06、DR-04、DR-02、D-10；本条为固化执行口径）。

---

## 6. 给 R1 子进程：遇到未列冲突怎么办（标准流程）

> 原则：**裁决权只在主进程**。子进程可以发现问题、记录问题、提出建议，但不得自行改变跨章裁决或定义第二套口径；先照已冻结契约写，再上报。

1. **先查五处，确认是否真的“未列”**：① 本文件 §2 的 `BL-C-01…27` 与 §3 统一口径；② `synthesis/CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08）；③ `SHARED_CONTEXT.md` §1/§5–§8；④ `R1_CHAPTER_BRIEFS.md` §1.7 与本章任务卡（§2.x）；⑤ `evidence-ledger.md`、`PERF_BUDGET.md` §6、`00-baseline-review.md` §3.2 对应条。若命中任一处 → 按既有裁决写。
2. **不同意既有裁决**：正文仍按裁决写；在本章 `## 决策记录` 写“反对意见 + 依据（锚点）”，回执 `open=` 上报；不得两边都不改，也不得另起定义。
3. **确认未列的新冲突（跨章/跨子进程）**：
   - 若它**会让其他章/其他子进程写错**（字段名、枚举、常量、段号、SystemId、预算、协议），**直接追加 `INBOX.md`**（只追加、不改他人条目，格式：`## [YYYY-MM-DDTHH:MM] from=<task 名> type=conflict 或 decision-request` + `- 摘要：` + `- 证据：` + `- 影响范围：` + `- 建议：`）；
   - 否则**默认走回执 `open=`**（列出编号/一句话/影响章），由主进程代录，减少并发追加。
4. **自己章内部的小冲突（未跨章）**：按“owner 章为准”就地统一——字段/每格看 00/03/02 注册表与 §4.1；枚举看 owner 章与 §4.7；周期看 13 §5；预算看 13 §1.3/PB；数字看 `evidence-ledger.md`；跨章接口看 `wb_api`（D-09）。统一结果写进本章 `## 决策记录`（D-NN：决定｜被否方案及最强论据｜重访触发条件｜来源），并全章搜索替换。
5. **临时处置**：正文可以先用占位（写“见 NN 章 §x（R1 进行中）”或按最接近的裁决写并标 `[待裁决]`），但必须在 `## 开放问题` 写清：问题一句话、涉及章、两/三方论据、建议、验证方式、owner；`[待裁决]` 不得写成已定事实。
6. **冲突裁决顺位（判据优先级）**：`CONFLICT_ADJUDICATION.md` 裁决原文 > 本文件（BL-C 建议与统一口径）> 专题（源码级）> 研究稿（`research-*.md`）> `00-baseline-review.md` 建议 > 旧草案；专题未完成时研究稿为临时裁决并标 `[待复核]`；数字冲突以 `evidence-ledger.md`/`PERF_BUDGET.md` 为准；同层冲突以更晚时间戳/更具体条目为准；仍不能决 → 上报。
7. **禁止事项**：不得修改 `DECISIONS-BASELINE.md`、`DECISIONS-BASELINE-SUMMARY.md`、`CONFLICT_ADJUDICATION.md`、`SHARED_CONTEXT.md`、`INBOX.md` 他人条目、`evidence-ledger.md`、`PERF_BUDGET.md` 或任何其他章正文；不得另起定义/编号/第二套字段表；不得把本文件“待裁决”建议写成“主进程已裁决”；不得把 `[推断]/[待验证]` 写成确定事实。
8. **上报后的闭环**：主进程裁决 → 本文件 owner 更新（修订已有 `BL-C-xx` 或续编 `BL-C-28+`，并在 §7 变更记录留行）→ 进 `CHANGES-R1.md`/`iteration-log.md` → 受影响章在 R1.5 或 R3 回填；子进程在回执 `open=` 中保留编号直到看到修订行。

---

## 7. 变更记录、待主进程确认清单与维护协议

### 7.1 变更记录

| 版本 | 日期 | 变更摘要 | 依据 | 修订者 |
|---|---|---|---|---|
| v1.0 | 2026-12-17 | 首版：27 条 `BL-C-xx` 逐条裁决（已裁决 7、待裁决 20）；§3 统一口径 13 项；§4 冻结契约索引（每格注册表终稿、SystemId 总表、阶段表、crate 表、预算表、数字戳、段号表、类型 owner、分频、其他冻结项）；§5 P0 六项择一；§6 未列冲突流程 | 00-baseline-review §3.2；CONFLICT_ADJUDICATION；R1_CHAPTER_BRIEFS §5 #9；R-WG/R-SA/R-HL/R-WX/R-PL；PERF_BUDGET；evidence-ledger | 裁决子进程（待主进程审定） |

### 7.2 待主进程确认清单（确认后改状态栏并在此留行）

- **BL-C 待裁决 20 条**：C-04、C-05、C-06、C-07、C-08、C-09、C-10、C-11、C-13、C-14、C-15、C-17、C-18、C-20、C-21、C-22、C-23、C-25、C-26、C-27。
- **已裁决项的追认/补充**：C-03 的风场/雨影/湿度细则与 `lapse = 0.35` 统一；C-12 信仰结算 owner（08 §4 或 21 章）；C-16 的 13 §1.3 按 PB §3.7 列名修订；C-19 的抽象乡民口径（P0-2）。
- **P0 项**：P0-2、P0-4、P0-5 待确认；P0-3 类型名 `Price(i32)` 待确认；P0-1、P0-6 为已裁决追认。
- **需主进程建/指定的治理文件**：`CONTRACTS-R0.md`（可由 §4 另存）、`CHANGES-R1.md`、`iteration-log.md`、`synthesis/blueprint/notes/`、`evidence-ledger.md` §8 合入 EV-P01…P16（PB §6.5 已请求）。
- **待主进程裁决的 R1 开放缺口（不属 C 项）**：GAP-P13（地形压缩后存档体积）、GAP-P15（元素层 0.5–0.6 ms 是否单列）、GAP-P17（PathQueue 1.0 ms vs planning 0.80 ms）；Q-04 内容规模数字（01 X 系列/20 章）；Q-06/Q-07 联机/LLM 定位（建议 SHOULD/可选）；Q-08 新增文档清单；Q10 Bevy 版本已由 D-03 回答。

### 7.3 维护协议

- 本文件 owner：主进程（裁决子进程可起草、不得自行改状态）；状态只由主进程从“待裁决”改为“已裁决”。
- 修订规则：已发布条目只做“补充/修订行”（保留原结论并标删除线或写“原判 → 新判”），不删除历史；新增冲突续编 `BL-C-28+`；每次修订升 minor 并在 §7.1 留行；与 `CONFLICT_ADJUDICATION.md` 同步互链（同一裁决两处出现时，以更晚、更具体者为准并在本节记统一口径）。
- 引用方式：R1 各章 `## 决策记录` 引用本文件时写 `（BL-C-xx）`；R2/R4 检查每条 C-xx 有处置结果（本文件 27 条全覆盖）。

---

## 附录 A：主要引用来源（均为绝对路径下的只读文件）

- 基线：`E:\新worldbox项目调查\参考项目\synthesis\blueprint\00-baseline-review.md`（§3.2 C-01…C-27、§6 规范、§7）。
- 既有裁决：`E:\新worldbox项目调查\参考项目\synthesis\CONFLICT_ADJUDICATION.md`（A-01…A-03、C-01…C-04、D-01…D-10、DR-01…DR-08）。
- 共享上下文与任务书：`E:\新worldbox项目调查\参考项目\synthesis\blueprint\SHARED_CONTEXT.md`、`R1_CHAPTER_BRIEFS.md`（§1.7/§5）、`INBOX.md`。
- 研究稿：`research-worldgen-climate-gridphysics.md`、`research-sim-ai-pathfinding-perf.md`、`research-humans-labor-civ-economy.md`、`research-weather-disaster-powers.md`、`research-multiplayer-mod-llm.md`、`research-prior-lessons.md`（均在 `synthesis\blueprint\`）。
- 契约与台账：`synthesis\blueprint\PERF_BUDGET.md`、`evidence-ledger.md`、`prototype-results.md`、`ext-research-sim-foundations.md`、`ext-research-rendering-animation.md`、`art-baseline-research.md`。
- 专题：`synthesis\themes\01…20*.md`（重点 01/03/04/05/07/09/12/13/16/19/20）。
- 草案：`E:\新worldbox项目调查\参考项目\从零开始的全新worldbox文档大全（也是最初的草案）\00-总纲要.md … 18-启动提示词.md`（行号见各条）。
- 模板规范：`E:\新worldbox项目调查\参考项目\workspace\templates\AGENT_BRIEF_PROJECT.md` §5/§7/§8。


