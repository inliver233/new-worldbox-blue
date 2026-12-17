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
  - `05-生物与神话生物AI.md` L153 §4.2“全部 Q12 定点，裁决不碰浮点”；但 L285–302 §5.5 `steer()` 用 `a.cos()/sin()`（L292–293）、`normalized()`（L301–302），`Vec2` 为 `f32`。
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
- **状态**：**已裁决（核心：D-01/D-07/D-08）**；风场/雨影/湿度细则与 `lapse` 统一为建议裁决，**待主进程追认**。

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

<!-- PART2 -->
