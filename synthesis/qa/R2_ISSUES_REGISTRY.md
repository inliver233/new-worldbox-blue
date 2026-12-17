# R2 问题总台账（归一化）

> 生成：2026-12-17 快照（盘上 20:46）｜更新：2026-12-18 M-13（apply-master-rulings-r2；11 条 NEEDS-MASTER→FIXED：R2I-0059/0060/0094/0112/0141/0143/0158/0171/0172/0175/0189，见 `master-rulings-m13-log.md`）｜性质：只读汇总，不改章节｜全量 JSON：`synthesis/qa/R2_ISSUES_REGISTRY.json`｜摘要：`R2_ISSUES_REGISTRY-SUMMARY.md`

- 输入：`synthesis/qa/r2-early-review.md`；`synthesis/qa/r2-early-review-wave34.md`；`synthesis/qa/r2-early-review-wave34b.md`；`synthesis/qa/r2-early-review-0026.md`；`synthesis/qa/volumes-review-round2.md`；`synthesis/qa/volumes-final-signoff.md`；`synthesis/qa/r0-v02-verification.md`；`synthesis/qa/decisions-redteam-review.md`；`synthesis/qa/theme-review-round2.md`；`synthesis/qa/r1-open-items-triage.md`；`synthesis/qa/fix-r2-batch-log.md`；`synthesis/qa/fix-r2-batch2-log.md`；`synthesis/qa/fix-wave34-batch-log.md`；`synthesis/qa/fix-r0v03-residuals-log.md`；`synthesis/qa/impl-review-*-SUMMARY.md`；`synthesis/blueprint/INBOX.md (tail)`
- **未落盘输入**：r2-group-a/b/c/d/e/f-*.md；themes-final-signoff*；triage-closure-verification*；r2-early-review-wave34*.md 已被 0026 取代（r2-group A/B/C/D 已在 git log 派发但报告未落盘）

## 1. 统计

| 维度 | 计数 |
|---|---|
| 条目总数 | **259** |
| 级别 | P0=22 / P1=105 / P2=132 |
| 状态 | OPEN=49 / FIXED=185 / WONTFIX=3 / DEFERRED=6 / NEEDS-MASTER=16（2026-12-18 M-13 后 11 条 + fix-r2-residuals 15 条 →FIXED，见 `master-rulings-m13-log.md`/`fix-r2-residuals-log.md`） |
| 未关闭 P0/P1（OPEN+NEEDS-MASTER） | **22** |
| FIXED 需复核（verify） | 64 |
| 类别 | 契约=61 / 接口=49 / 流程=29 / 数字=24 / 内容=47 / 美术=8 / 音频=0 / 测试=9 / 索引=32 |

**级别×状态**：
| 级别 | OPEN | FIXED | WONTFIX | DEFERRED | NEEDS-MASTER |
|---|---:|---:|---:|---:|---:|
| P0 | 0 | 22 | 0 | 0 | 0 |
| P1 | 20 | 83 | 0 | 0 | 2 |
| P2 | 29 | 80 | 3 | 6 | 14 |

**owner 分布（Top 25）**：
| owner | 计数 |
|---|---:|
| 主进程/R0契约 | 13 |
| 02章 | 7 |
| vol-05 | 7 |
| 13章 | 6 |
| 19章 | 6 |
| 22章 | 6 |
| 26章 | 6 |
| 16章 | 5 |
| 20章 | 5 |
| 00章 | 5 |
| vol-04 | 5 |
| 06章 | 4 |
| 08章 | 4 |
| 23章 | 4 |
| vol-01 | 4 |
| 11章 | 4 |
| 主进程 | 4 |
| 12章 | 3 |
| vol-02 | 3 |
| 02/13/20/23章 | 2 |
| 04章 | 2 |
| 12章/主进程 | 2 |
| vol-06 | 2 |
| vol-07 | 2 |
| R0契约/12章 | 2 |

## 2. 当前未关闭 P0/P1 清单（共 22 条；按级别/编号排序，前 20 为 TOP 20）

| 编号 | 级 | 类别 | owner | 状态 | 问题 | 来源 | 证据 |
|---|---|---|---|---|---|---|---|
| R2I-0038 | P1 | 接口 | 13/04/12章 | FIXED | SimMode 枚举名三套（13 Precise/Integrated/Rtsim vs 04 Loaded/Settled/Periphery/Background vs 12 Active/Integrated） | r2-early-review X-09 | synthesis/qa/r2-early-review.md:26；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0039 | P1 | 契约 | 13章 | FIXED | 槽位删除策略冲突：02 延迟压实 vs 13 §6.2 末槽填洞并同步 id_to_slot | r2-early-review X-10 | synthesis/qa/r2-early-review.md:27；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0053 | P1 | 内容 | 07/08章 | OPEN | pelt_white 在内容表归 good: Luxury，与 M-07-3“战利品默认不进 Luxury 槽”冲突（20 仅引用 drops.rare） | wave34 V-28 | synthesis/qa/r2-early-review-wave34.md:63; CONTENT_BUILDINGS_ITEMS_TECH.md:375 |
| R2I-0056 | P1 | 流程 | 10/25章 | OPEN | 25/10 美术阶段 M0–M6 撞 16 章 M0–M9 里程碑 ID（应 ART-P0…ART-P6） | wave34 X-26 | synthesis/qa/r2-early-review-wave34.md:31; 10章 L1042 仍 M0–M6 |
| R2I-0059 | P1 | 契约 | 12章/主进程 | FIXED | HeatSources 存档段未定（02 写 18B/16C，19 建议 18C/16C，12/R0 未单列） | wave34b X-20 | synthesis/qa/r2-early-review-wave34b.md:35 |
| R2I-0060 | P1 | 契约 | 12章/主进程 | FIXED | 18C 子块（ElemChunkRec/FieldBlockRec/BridgeRec）与 chunks_state.elem_backlog_cursor 未入 R0 SAVE-18C/10 | wave34b X-21 | synthesis/qa/r2-early-review-wave34b.md:36 |
| R2I-0061 | P1 | 内容 | 08章 | OPEN | 22↔08 ChronicleEntry/ChronKind：08 未合入 4 字段（calendar/faith/deity/era）与 ChronKind 追加；§9.3 仍写 Story Sifting 预留 | wave34b X-23 | synthesis/qa/r2-early-review-wave34b.md:38; fix-wave34-batch-log.md:96（遗留） |
| R2I-0063 | P1 | 接口 | 12/22章 | OPEN | 12 段 14 未列 14A/14B/14C 子块；14C 派生区待 12 确认（O-22-03） | wave34b X-26 | synthesis/qa/r2-early-review-wave34b.md:41 |
| R2I-0064 | P1 | 接口 | 21/22章 | OPEN | ScheduledOp 归属：22 自建字段集 vs 21 owner；22 需新增 cause_event_id/salt_tag（CONTRACT-CHANGE） | wave34b X-27 | synthesis/qa/r2-early-review-wave34b.md:42; fix-wave34-batch-log.md:62（已引用 21 型，字段提案待合入） |
| R2I-0065 | P1 | 接口 | 04章/主进程 | OPEN | IgniteCause/ExtCause 归属与变体集三章冲突（19 定义 5 变体、04 用 8 种、21 用 IgniteCause::Lightning） | wave34b X-28 | synthesis/qa/r2-early-review-wave34b.md:43; fix-wave34-batch-log.md:51（21 已引 04 owner；04 枚举待落） |
| R2I-0076 | P1 | 契约 | vol-05 | OPEN | 05:679/376 仍写每 50 tick（或 20 tick）取一次全图 world_hash（应 StateHash@50 / world_hash@400 或命令驱动） | volumes-final-signoff F-05 | synthesis/qa/volumes-final-signoff.md:102 |
| R2I-0077 | P1 | 契约 | vol-04 | OPEN | 04:567 price_q12/ema_price_q12 用 i32（R0 TYPE-35 为 Price(i64)） | volumes-final-signoff F-04; volumes-review-round2 R2-04c | synthesis/qa/volumes-final-signoff.md:101 |
| R2I-0078 | P1 | 契约 | vol-02 | OPEN | 02:170/612 INTEGRATE 未标默认关/回退 DeferredSettlement | volumes-final-signoff F-02; volumes-review-round2 R2-04b | synthesis/qa/volumes-final-signoff.md:99 |
| R2I-0079 | P1 | 契约 | vol-03 | OPEN | 03:138 INTEGRATE 未标默认关/回退 | volumes-final-signoff F-03; volumes-review-round2 R2-04b | synthesis/qa/volumes-final-signoff.md:100 |
| R2I-0080 | P1 | 契约 | vol-06 | OPEN | 06:271 SAVE-08 owner 仍写 06/16（R0 为 06/22） | volumes-final-signoff F-06; volumes-review-round2 R2-04a | synthesis/qa/volumes-final-signoff.md:103 |
| R2I-0081 | P1 | 契约 | vol-06 | OPEN | 06:169–200 world_hash 覆盖表未提 INV-09 全零规范化与 SPARE4/SPARE7 恒 0 | volumes-final-signoff F-07; volumes-review-round2 R2-04d | synthesis/qa/volumes-final-signoff.md:104 |
| R2I-0082 | P1 | 数字 | vol-01 | OPEN | 01:39/170/620/1039/1076/1144 仍写 PB v1.0 / ledger v1.1、render-demo/script-bench 待实测/预留 EV-P17…P28 | volumes-final-signoff F-01; volumes-review-round2 R2-04e | synthesis/qa/volumes-final-signoff.md:98 |
| R2I-0083 | P1 | 数字 | vol-07 | OPEN | 07:405/1050/1065/1125/1221 仍称 render-demo 未出数/结果为空、script-bench 不存在 | volumes-final-signoff F-08; volumes-review-round2 R2-04e | synthesis/qa/volumes-final-signoff.md:105 |
| R2I-0084 | P1 | 流程 | vol-01…07 | OPEN | R2-04 跨册 R0 v0.3/v0.3.1 同步伞条目（子项 a–i，拆见 F-01…F-08；未清前七册暂缓冻结） | volumes-review-round2 R2-04; volumes-final-signoff §4.2 | synthesis/qa/volumes-final-signoff.md:206-208 |
| R2I-0088 | P1 | 契约 | 主进程/08/09/15章 | OPEN | R0V-P1-04：RT-14 残留——Q12 位宽（Price i32，R0 v0.3 已 TYPE-35 Price(i64)）；T3 稳定度单写者、09/15 共享账本、16 商品 v1 未裁 | r0-v02-verification R0V-P1-04; decisions-redteam-review RT-14; decisions-redteam-review RT-26; r1-open-items-triage T-07 | synthesis/qa/r0-v02-verification.md:228 |
| R2I-0093 | P1 | 流程 | 13章/PB/R0契约 | OPEN | R0V-P1-09：RT-23——三层数字来源措辞未统一（13 仍自称预算总表/分频唯一来源，PB v1.1 头同） | r0-v02-verification R0V-P1-09; decisions-redteam-review RT-23; r1-open-items-triage T-23 | synthesis/qa/r0-v02-verification.md:233; 13章 L5（盘上仍存） |
| R2I-0094 | P1 | 美术 | 主进程/10/15章 | FIXED | R0V-P1-10：R2-07/R2-08 残留——渲染 LOD 唯一表/截图基线 3.5/14/48/2000 阈值与 10/15 “视野内/镜头内”定 LOD 未裁 | r0-v02-verification R0V-P1-10; theme-review-round2 R2-07; theme-review-round2 R2-08 | synthesis/qa/r0-v02-verification.md:234 |
| R2I-0100 | P1 | 契约 | 主进程/08/09/15章 | OPEN | RT-14：D-05 价格 Q12 i32 溢出（R0 v0.3 已 Price(i64)）；T3 稳定度双 owner、09/15 共享账本条 v1 未裁 | decisions-redteam-review RT-14; decisions-redteam-review RT-26 | synthesis/qa/decisions-redteam-review.md:256 |
| R2I-0112 | P1 | 美术 | 主进程/10/19章 | FIXED | theme R2-07：19 LOD 表/截图基线/2000 阈值与蓝图 10、art-baseline 冲突（跨文档 LOD 唯一表未裁） | theme-review-round2 R2-07 | synthesis/qa/theme-review-round2.md:256 |
| R2I-0116 | P1 | 契约 | 04/12/13章 | FIXED | T-03 Ledger/corpses/meals/detritus_pool 存档子区归属（R0-OPEN-10；v0.3.1 已裁 16B ecology_state） | r1-open-items-triage T-03 | synthesis/qa/r1-open-items-triage.md:397; R0 v0.3.1; fix-r0v03-residuals-log.md:94（12 登记未落）；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0118 | P1 | 接口 | 06/08/12章 | NEEDS-MASTER | T-05 GroupAgent 归属、expand() 与统计群体抽样（建议 owner=06） | r1-open-items-triage T-05 | synthesis/qa/r1-open-items-triage.md:399 |
| R2I-0119 | P1 | 接口 | 06/12/13/22章 | OPEN | T-06 06 扩展组件/NameRecord 存档段与 world_hash | r1-open-items-triage T-06 | synthesis/qa/r1-open-items-triage.md:400 |
| R2I-0120 | P1 | 内容 | 08/16/01章 | NEEDS-MASTER | T-07 货币入主线与 T3 财政落点（建议 T3 财政入主线、Coin 仅 T2 商品） | r1-open-items-triage T-07 | synthesis/qa/r1-open-items-triage.md:401 |
| R2I-0122 | P1 | 接口 | 03/12/13章 | FIXED | T-12 18D 子区名与入档/哈希（OreVein 侧表、WorldHeader、pending_hydro） | r1-open-items-triage T-12 | synthesis/qa/r1-open-items-triage.md:406; R0 v0.3.1 T-12（12 登记待落）；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0127 | P1 | 接口 | 20章 | OPEN | impl-review-i2-wbdata P1-1：20 章 schema 原子集与 wb_data 实现不一致（HasFlag/HasTrait/InShade/EventArg 比较与 7 个效果原子缺失未披露；事件 key 未规范化） | impl-review-i2-wbdata P1-1 | synthesis/qa/impl-review-i2-wbdata-SUMMARY.md:7 |

> 注：R2I-0084 为分册 R2-04 跨册伞条目，其子项即 F-01…F-08（R2I-0076…R2I-0083）。完整字段见 JSON。

## 3. FIXED 但需复核（供 verify 任务，共 53 条）

| 编号 | 级 | owner | 问题 | 修复依据 | 来源 |
|---|---|---|---|---|---|
| R2I-0005 | P0 | 13章 | 13 §5.1 FD 分频表缺 10 个 v0.2 新系统（FD-64…FD-73）与必守周期；FD-03 SCRIPT 未注保留未启用 | 13 owner 自修 | r2-early-review V-05 |
| R2I-0006 | P0 | 05/06/07/08/09章 | 05/09/06/07/08 成片残留 v0.1 预算数字（0.70/0.75/1.00/0.40/0.35/0.60/0.20）与 GAP-P17 旧口径 | fix-r2-batch-log.md; fix-r2-batch2-log.md | r2-early-review V-06; r2-early-review N-01 |
| R2I-0010 | P0 | 主进程/R0契约 | R0V-P0-04：RT-07 未闭合——D-07 未改写（离屏/随机 step/排序归约/区域子种子/句③矛盾） | R0 v0.3 / §F-16 | r0-v02-verification R0V-P0-04; decisions-redteam-review RT-07; r1-open-items-triage T-03 |
| R2I-0012 | P0 | 主进程/R0契约 | RT-02：16 B 热层注册表多口径并存（A-01 10 字段 / D-01 11 字段 / R-WG 12 字段；flags.FIRE/ICE 争用） | R0 v0.3 C-01 12 字段; §F-13 | decisions-redteam-review RT-02 |
| R2I-0017 | P0 | 主进程/R0契约 | RT-07：D-07 内部自相矛盾、Auto-Evo 随机/调度未闭合、离屏违背镜头无关、grazed 10 vs 4 tick | §F-16 D-07r | decisions-redteam-review RT-07 |
| R2I-0023 | P1 | 02/05/16/20章 | “九阶段循环/9 段循环”措辞残留（应写 8 阶段 + Publish I/O 子步） | fix-r2-batch-log.md; fix-r2-batch2-log.md; fix-wave34-batch-log.md | r2-early-review V-07; wave34 V-25; wave34 X-32 |
| R2I-0024 | P1 | 06章 | 06 仍用旧十进制 SystemId（LIFE_EVENT(28)/IGNITE(24)/RUMOR(29)/候选 31–34） | fix-r2-batch-log.md | r2-early-review V-08 |
| R2I-0025 | P1 | 12章 | 12 仍称 IGNITE/SPAWN/BATTLE/PATH_TIE/RUMOR/CONTENT_GEN 在 R0 v0.1 不存在，SystemId 真源范围写 SYS-0001…008A；open #1 未关 | fix-r2-batch2-log.md | r2-early-review V-09 |
| R2I-0026 | P1 | 03/04章 | 03 称 WIND 尚未单列（Q-03-12 未关）；04 §1.1 系统表无 WIND 行且用 hash 非 stream | fix-r2-batch2-log.md | r2-early-review V-10; r2-early-review X-16; r2-early-review V-16 |
| R2I-0027 | P1 | 07/17章 | 07/17 仍写 ops 入“段 26”独立段（应并入段 11 jobs_ops） | fix-r2-batch-log.md; fix-r2-batch2-log.md | r2-early-review V-11; r1-open-items-triage T-35 |
| R2I-0028 | P1 | 01/06/07/08/11/15/17章 | 01/06/07/08/11/15/17 零 `〔R0:…〕` 引用（仅散文式引用，audit 无法解析） | fix-r2-batch-log.md; fix-r2-batch2-log.md | r2-early-review V-12 |
| R2I-0029 | P1 | 13/01/15章 | M-01 内容规模未落到 13 §1.4 / 01 OQ-01-03 / 15 章（C2 仍 10,000+，缺 20k–50k 口径） | fix-r2-batch2-log.md（01/15）; 13 owner | r2-early-review V-13; r2-early-review N-02; r1-open-items-triage T-36 |
| R2I-0030 | P1 | 13/11章 | 纹理预算缺 low≤16 / medium≤64 / high≤128 MiB 三档表（M-03③；high 主图集 4096²） | fix-r2-batch-log.md（11/10/25）; 13 owner | r2-early-review V-14 |
| R2I-0031 | P1 | 02章 | 02 `Ledger` 写 11 项（应 13 列，BL-C-15 并集） | 02/16 owner 自修（盘上核验） | r2-early-review X-01; wave34 X-20; wave34 V-22 |
| R2I-0033 | P1 | 02章 | 02 类型登记簿缺 TYPE-23..34 与 06 稀疏组件/Persona 等；07 要求 Location::Container | 02 owner 自修（盘上核验） | r2-early-review X-03 |
| R2I-0034 | P1 | 02/07/09章 | 02 行 51 把 Wake 列 owner=09（07 定义 enum Wake；09 只约定 Wake::Path 触发） | fix-r2-batch-log.md（07/09/02） | r2-early-review X-04 |
| R2I-0035 | P1 | 02章 | 02:232 Receipt{accepted,blocked,wake} 与 07 保管 Receipt 五字段及 wb_api::Receipt 未区分 | fix-r2-batch-log.md; 02/16 自修 | r2-early-review X-05; wave34 X-22 |
| R2I-0041 | P1 | 06章 | 06 用 hash(seed,SystemId,id)%period 错峰（R0 为 IdMod 连续发放） | fix-r2-batch-log.md（06 服从 R0） | r2-early-review X-12 |
| R2I-0042 | P1 | 06章 | MOOD 周期：R0 SYS-0093 为 8，06 写 40 | fix-r2-batch-log.md | r2-early-review X-13 |
| R2I-0051 | P1 | 16/14/01/00章 | V0–V4 五门语义在 16 §1.4、14 §10.2、01 §8.2、00 §5.4 与 M-08-1 不一致（V3/V4 缺项） | 14/16 自修; fix-r2-0026（00） | wave34 V-27; wave34 X-19; 0026 X-42 |
| R2I-0054 | P1 | 14/23/25/20章 | 仍按“EV-P 未分配”口径写 render-demo/script-bench（ledger v1.2 已分配 EV-P17…P35） | fix-wave34-batch-log.md 等 | wave34 V-29; wave34 N-11 |
| R2I-0055 | P1 | 14/24/23章 | 11 项 open 已被 M-08/M-01/落盘关闭但仍标待裁/待验证 | 14/24/23 owner 自修 | wave34 V-30 |
| R2I-0062 | P1 | 02/22章 | 02 行 39 owner 错挂 22 且缺 22 新类型（HistoryEvent/EventLog/ObserverView 等） | 02 owner 自修 | wave34b X-24 |
| R2I-0066 | P1 | 19/20章 | Reaction/ReactionTable 同名异义（19 元素反应 vs 05/20 生物关系表） | 19 owner 自修（盘上核验） | wave34b X-29 |
| R2I-0068 | P1 | 26章/主进程 | 26 §4.2/§8/FN 引用未登记原型（EV-P36+）数字，与 R0-OPEN-11 及自身“只列名不引数”自述冲突，M-26-07 仍判通过 | fix-r2-0026（26 盘上修订） | 0026 V-31 |
| R2I-0071 | P1 | 26章 | FN-26:71 T-WG-17 期望列仍写 Ledger 11 项（应 13 列） | fix-r2-0026（盘上修订） | 0026 V-33 |
| R2I-0085 | P1 | R0契约/13章 | R0V-P1-01：RT-05 残留——墙钟硬门禁 vs 固定工作量配额未冻结、A* 384/2048 适用域未写、GAP-P15 仍开 | R0 v0.3 PATH-01 | r0-v02-verification R0V-P1-01; decisions-redteam-review RT-05; decisions-redteam-review RT-21 |
| R2I-0086 | P1 | R0契约/19章 | R0V-P1-02：RT-11/RT-17 残留——粗格 CELL=4 vs 16×16 未裁；A-02 仍称 wb_world::elem 独立 crate | R0 v0.3 / §F-13 | r0-v02-verification R0V-P1-02; decisions-redteam-review RT-11; decisions-redteam-review RT-17 |
| R2I-0090 | P1 | 主进程/R0契约 | R0V-P1-06：RT-16 未闭合——D-08 边界（12 功能类型/无风带洋流季节/轻物理非复现/EBM 条件/lapse 单源） | §F-19 D-08r | r0-v02-verification R0V-P1-06; decisions-redteam-review RT-16 |
| R2I-0091 | P1 | 主进程/I-01 | R0V-P1-07：RT-19——I-01 verdict 未更新；脚本预算三套（R0 §3.1.1 0.2–0.4 / M-05 0.4 / BUD-SCRIPT 0.10–0.20） | R0 v0.3 + fix-r0v03-residuals-log.md | r0-v02-verification R0V-P1-07; decisions-redteam-review RT-19 |
| R2I-0092 | P1 | 主进程/theme-12 | R0V-P1-08：RT-03/RT-10 残留——GATE-13 仍列 OnThink 未注超 C-04；23 任务卡旧；theme-12 旧段表/salt 计数器段 17 | fix-r0v03-residuals-log.md | r0-v02-verification R0V-P1-08; decisions-redteam-review RT-10 |
| R2I-0096 | P1 | 主进程/themes | RT-10：专题稿旧口径回填未完成（theme-02/18/01/03/R-WX/R-WG） | theme fix logs; fix-r0v03-residuals-log.md | decisions-redteam-review RT-10 |
| R2I-0102 | P1 | 主进程/02/04章 | RT-16：D-08 物理宣称与 02/04 章影响边界需写清 | §F-19 D-08r | decisions-redteam-review RT-16 |
| R2I-0103 | P1 | 04/19/12/13章 | RT-17：D-01/A-02 暖层/元素层接口与 C-01/C-03 未对齐（elem 独立 crate 措辞） | §F-13; R0 v0.3 C-01/W-* | decisions-redteam-review RT-17 |
| R2I-0105 | P1 | 主进程/I-01 | RT-19：I-01 重访条件可操作性不足、阈值与辩论不一致、script-bench 状态过时 | script-bench 已实测 EV-P25…P28; verdict 更新 | decisions-redteam-review RT-19 |
| R2I-0113 | P1 | theme-10/15 | theme R2-08：10/15 仍以“视野内/镜头内”定 LOD，违背 C-03/D-02 | theme-10-fix-log.md:7; theme-15-fix-log.md:7 | theme-review-round2 R2-08 |
| R2I-0121 | P1 | 01/16/14/26章 | T-08 demo/里程碑编号三套归口（M0–M9/C/A/V0–V4 为唯一轴） | M-08-1 已裁 | r1-open-items-triage T-08 |
| R2I-0131 | P2 | 13/17/02章 | I-02/I-03 状态仍写“探索在飞/待裁决”（R0-DEC-04/12 已裁） | fix-r2-batch2-log.md（17）; 02/13 自修 | r2-early-review V-18 |
| R2I-0132 | P2 | 02章 | 02:197 need: Vec<[u16;5]> 含 safety（应 4 维 hunger/energy/health/social） | 02 owner 自修 | r2-early-review X-06 |
| R2I-0147 | P2 | 23章 | 23 BUD-CMD 未分常规/峰值；MM-23-12 段号表述自相矛盾 | 23 owner 自修 | wave34 N-17 |
| R2I-0148 | P2 | 24/23章 | R0 行号锚点随 v0.3 移位失效（24:916 七处、23:1283） | 24/23 owner 自修 | wave34 X-35; wave34 N-20 |
| R2I-0154 | P2 | 14/26章 | 14 §1.3 命名空间未收新测试族（MP-T*/MOD-T*/HK-T*/LLM-T*/T-MILE-*/T-HS-*）与 MUST 命名风格不一 | 14/20/25 自修 | wave34 X-29; wave34 X-30 |
| R2I-0163 | P2 | 22章 | 22 Genesis 派生式与 R0 §2.4 槽公式不一致（attempt 当 tick、salt 新名） | fix-wave34-batch-log.md | wave34b V-25; wave34b X-34 |
| R2I-0167 | P2 | 18/19/22章 | 18/19/22 仍引 R0 v0.2；19 未吸收 v0.3 INV-09 懒层哈希规范化 | 18/19/22 owner 自修 | wave34b V-29 |
| R2I-0177 | P2 | 00/26/27章 | 三章 R0 版次仍写 v0.3（盘上 v0.3.1；R0-DEC 01…23） | fix-r2-0026（盘上修订） | 0026 V-34 |
| R2I-0179 | P2 | 27章 | 27 版次/计数滞后（M-01…M-09、58 项→60 项、R0-DEC-01…21→23、字数、§7.2 清单） | fix-r2-0026（盘上修订） | 0026 V-37; 0026 N-23 |
| R2I-0186 | P2 | 26章 | 26 §5 “缩放 3.5/14 不在滞回区间”陈述有误（落在滞回带 [3.2,4.0]/[12.8,16.0]，须 set_lod_tier 固定） | fix-r2-0026（盘上修订） | 0026 X-43 |
| R2I-0212 | P2 | 主进程/05/06/13/15/21章 | RT-22：常量与历法冲突：DAY_TICKS=240 vs 400 tick/年、种子写法、L01–L40、grazed 衰减、时间轮桶数 | M-01 历法口径; 4096 冻结 | decisions-redteam-review RT-22 |
| R2I-0214 | P2 | 27章 | RT-25：术语/命名一致性清单（glossary 计数、缺新术语、L1/LOD/帧同步/离屏/wb_data 等） | 27 章 T159–T280 已落盘 | decisions-redteam-review RT-25 |
| R2I-0218 | P2 | theme-11 | theme R2-11：11 压力档 200,000 抽象乡民 vs DR-05 | theme-11-fix-log.md | theme-review-round2 R2-11 |
| R2I-0244 | P2 | 16章 | T-24 实现仓库 I0–I6 ↔ M/C/A/V 映射 | M-09 T-24 | r1-open-items-triage T-24 |
| R2I-0248 | P2 | 17/25章 | T-28 许可红线（GPL/CC-BY-SA 仅学设计不入主线；AI 素材比例） | 25 已回填 | r1-open-items-triage T-28 |
| R2I-0255 | P2 | 12章 | impl-review-i4-wbsave：wb_save 暂无 HashCadence 类型（O-26-03 称 12 §8 写结构） | 12 已写; 实现侧跟进 | wbsave review / 0026 §6-6 |

## 4. 重复/冲突归并

**归并簇**：
- **Ledger 11→13 列** ← r2-early X-01、wave34 X-20、wave34 V-22、0026 V-33（02/16/26 各章同源，已归并为独立条目）
- **九阶段循环措辞** ← r2-early V-07、wave34 V-25、wave34 X-32（02/05/16/20 同源）
- **V0–V4 五门语义** ← wave34 X-19、wave34 V-27、0026 X-42（16/14/01/00 同题）
- **DetL 命名** ← wave34 V-21、R0V-P1-05、RT-15（14/16 已修；12 与分册 F-21 仍开）
- **EV-DEMO-06** ← wave34 X-27、0026 X-37（主进程裁决项（M-08-1 未裁 06））
- **R0 三层数字来源措辞** ← R0V-P1-09、RT-23（13:5 仍开）
- **INTEGRATE 默认关** ← RT-04、R0V-P0-02、T-01（R0 已裁；分册 02/03 仍开）
- **EV-P36+ 未登记原型** ← 0026 V-31、0026 X-44（26 已按 R0-OPEN-11 删数字；EV-P36+ 分配仍待主进程）
- **分册 R2-04 子项与 F-01…F-08、R2-05..12** ← volumes-review-round2 R2-04、volumes-review-round2 R2-05..R2-12（R2-06/07/13/14 已关闭，其余并入 F 编号）
- **GroupAgent owner** ← r2-early X-18、T-05（待主进程裁决）
- **IGNITE/CELL/16B 等 RT-R0V 重叠** ← R0V-P1-02、RT-11、RT-17（同一 CELL=4/模块措辞簇）
- **3D/多余：theme R2-02=07/11** ← theme R2-02、r2-early V-06、T-34（GAP-P17 簇）
- **A* 384/2048 适用域** ← RT-21、R0V-P1-01（同簇）
- **Price(i64)** ← volumes R2-04c、F-04、RT-14、R0V-P1-04（R0 已 Price(i64)；分册 04 与 T3/共享账本仍开）

**冲突项（需主进程裁决）**：
- **EV-DEMO 06 口径**：26：01–05=V0–V4、06=六主题 / 14 §10.1：01–06=旧 V1–V6 / 16 §1.4：六主题=01–06 / 01 X7：01–05 → 待主进程裁定（建议按 26）
- **IgniteCause owner**：19 定义 5 变体 / 04 使用 8 种裸名 / 21 引用 IgniteCause::Lightning → 待主进程裁定（建议 04 owner，19/21 只引用）
- **13 是否“唯一来源”**：13:5 自称预算/分频唯一来源 / R0 v0.3 三层分工（C-04 为唯一权威） → 13 R2 改措辞（O-00-03/R0-OPEN-13）
- **渲染 LOD 唯一表/截图基线**：**已裁（M-13）**：以 10 章 §4.3/§9.3 为渲染 LOD/截图基线/可见实体与阈值唯一来源（远<4/中 4–16/近 ≥16，滞回 4.0/3.2、16.0/12.8，截图 3.5/14/48，D-10-07 实测阈值）；19/15 章改为引用 10 章；模拟 LOD 由持久状态决定、渲染 LOD 由 px_per_cell 派生

## 5. R2 收口门槛建议

- **门槛**：R2 收口门槛建议：P0=0 且 P1 全部为 FIXED/WONTFIX/DEFERRED（附理由），OPEN/NEEDS-MASTER 的 P0/P1 清零；FIXED 项须经 verify 任务复核（重跑 audit + 关键行抽查）；分册 F-01…F-08 清完或主进程明示豁免（05:679 必改）
- **当前是否满足**：**否**（未关闭 P0/P1 共 22 条；分册 F-01…F-08 未清；2026-12-18 M-13 已将 11 条 NEEDS-MASTER 改 FIXED；fix-r2-residuals 已将 15 条 OPEN/NEEDS-MASTER 改 FIXED）。
- **建议顺序**：① 分册 ~30 行机械同步（F-01…F-08 中 05:679/F-04/F-02/F-03/F-06/F-07/F-01/F-08，0.5–1h）→ 冻结七册；② 主进程批量裁 NEEDS-MASTER（GroupAgent、EV-P36+、EV-DEMO-06、IgniteCause、HeatSources/18C、GEN_HISTORY 槽、13 版本号/唯一来源措辞、渲染 LOD 唯一表、19/20 文件名）；③ 章级 OPEN 清单（12 L1 命名、08 ChronKind、13 唯一来源、21 灾害 9/10、26 CLI/Diverge、00 O-26 归类、02 新类型）由各 owner 一次性提交；④ verify 任务复核所有 FIXED+verify 与全部 P0 修复（重跑 audit + 行号抽查）；⑤ 出 `triage-closure-verification` 与 `themes-final-signoff` 后回填本台账并重算。

## 6. 主表（前 200 行）

| 编号 | 级别 | 类别 | owner | 状态 | 描述 | 来源 | 证据 |
|---|---|---|---|---|---|---|---|
| R2I-0001 | P0 | 数字 | 13章 | FIXED | 13 §2.1/§2.2 预算仍为 v0.1 峰值单列（planning 1.00=0.30+0.70、2A 0.30、感知 0.75、周期 0.35）且明文否掉路径 0.50，缺常规/峰值两列 | r2-early-review V-01; r2-early-review N-01; r1-open-items-triage T-34 | synthesis/qa/r2-early-review.md:45; 13章 §2.1 L100-127（盘上已两列） |
| R2I-0002 | P0 | 契约 | 13章 | FIXED | 13:382/386 `WHEEL_BUCKETS=1024` 作基线、4096 仅作可选替代（R0 WHEEL-01 冻结 4096） | r2-early-review V-02; r1-open-items-triage T-33 | synthesis/qa/r2-early-review.md:46; 13章 L458-462（4096） |
| R2I-0003 | P0 | 契约 | 02章 | FIXED | 02 仍把 `wb_script` 当 L2 active crate（依赖图/feature/门禁/共 14 个；R0：保留名不创建，13 active+1 reserved） | r2-early-review V-03; r1-open-items-triage T-40 | synthesis/qa/r2-early-review.md:47; 02章 L77/87/101/104（保留名不创建） |
| R2I-0004 | P0 | 接口 | 02章 | FIXED | 02 §5.4 SystemId 表缺 v0.2 新增 10 行（0x008B–0x0094），保留区仍写 0x008B–0x008F；O-02-16 未关 | r2-early-review V-04; r1-open-items-triage T-37 | synthesis/qa/r2-early-review.md:48; 02章 L521-533（74 行/保留区 0x0095–0x009F） |
| R2I-0005 | P0 | 接口 | 13章 | FIXED | 13 §5.1 FD 分频表缺 10 个 v0.2 新系统（FD-64…FD-73）与必守周期；FD-03 SCRIPT 未注保留未启用 | r2-early-review V-05 | synthesis/qa/r2-early-review.md:49; 16章 L161 引 FD-01…FD-73 |
| R2I-0006 | P0 | 数字 | 05/06/07/08/09章 | FIXED | 05/09/06/07/08 成片残留 v0.1 预算数字（0.70/0.75/1.00/0.40/0.35/0.60/0.20）与 GAP-P17 旧口径 | r2-early-review V-06; r2-early-review N-01 | synthesis/qa/r2-early-review.md:50 |
| R2I-0007 | P0 | 契约 | 主进程/R0契约 | FIXED | R0V-P0-01：D-01r/A-01r 未落裁决文本（12 字段/resource/stage/SNOW/TerritoryChunk 仅 R0 单方面宣布；R0:21 与 :22 矛盾） | r0-v02-verification R0V-P0-01; decisions-redteam-review RT-02 | synthesis/qa/r0-v02-verification.md:216; CONFLICT_ADJUDICATION.md:7,106（§F-13 已落） |
| R2I-0008 | P0 | 契约 | 主进程/R0契约 | FIXED | R0V-P0-02：RT-04 未闭合——INTEGRATE 未默认关、无 DA-11 严格等价门控、无 DeferredSettlement fallback | r0-v02-verification R0V-P0-02; decisions-redteam-review RT-04; r1-open-items-triage T-01 | synthesis/qa/r0-v02-verification.md:217; R0 v0.3 SYS-0018（enabled=false） |
| R2I-0009 | P0 | 契约 | 主进程/R0契约 | FIXED | R0V-P0-03：RT-06 未闭合——P2 锁步门控与按档 max_snapshot_bytes/超时/D 可配未裁未记 | r0-v02-verification R0V-P0-03; decisions-redteam-review RT-06 | synthesis/qa/r0-v02-verification.md:218; R0 v0.3 C-03/NET-01 |
| R2I-0010 | P0 | 契约 | 主进程/R0契约 | FIXED | R0V-P0-04：RT-07 未闭合——D-07 未改写（离屏/随机 step/排序归约/区域子种子/句③矛盾） | r0-v02-verification R0V-P0-04; decisions-redteam-review RT-07; r1-open-items-triage T-03 | synthesis/qa/r0-v02-verification.md:219; CONFLICT_ADJUDICATION.md:69（§F-16 D-07r） |
| R2I-0011 | P0 | 契约 | 主进程/R0契约 | FIXED | RT-01：CONTRACTS-R0 与 DECISIONS-BASELINE 双契约冲突（TerrainBase/SystemId/crate/段/阶段） | decisions-redteam-review RT-01 | synthesis/qa/decisions-redteam-review.md:176 |
| R2I-0012 | P0 | 接口 | 主进程/R0契约 | FIXED | RT-02：16 B 热层注册表多口径并存（A-01 10 字段 / D-01 11 字段 / R-WG 12 字段；flags.FIRE/ICE 争用） | decisions-redteam-review RT-02 | synthesis/qa/decisions-redteam-review.md:182 |
| R2I-0013 | P0 | 契约 | 02/13/20/23章 | FIXED | RT-03：wb_script 与 I-01 裁决冲突（D-09/C-04 仍按在建；OnThink→Intent 超 C-04 四类） | decisions-redteam-review RT-03 | synthesis/qa/decisions-redteam-review.md:188 |
| R2I-0014 | P0 | 契约 | 主进程/R0契约 | FIXED | RT-04：D-02 积分等价条件与 D-10/PB/R0/DEMO 冲突、无 fallback/默认关闭 | decisions-redteam-review RT-04 | synthesis/qa/decisions-redteam-review.md:194 |
| R2I-0015 | P0 | 契约 | 主进程/R0契约 | FIXED | RT-05：D-06/D-10 路径预算 GAP-P17 未闭合、墙钟预算违反固定工作量、C-04 擅改 PB 预算 | decisions-redteam-review RT-05 | synthesis/qa/decisions-redteam-review.md:200 |
| R2I-0016 | P0 | 契约 | 主进程/R0契约 | FIXED | RT-06：D-04 锁步缺 L2/内容哈希门控，照搬 34 常数且与 theme-12 D12-05 路线冲突 | decisions-redteam-review RT-06 | synthesis/qa/decisions-redteam-review.md:206 |
| R2I-0017 | P0 | 契约 | 主进程/R0契约 | FIXED | RT-07：D-07 内部自相矛盾、Auto-Evo 随机/调度未闭合、离屏违背镜头无关、grazed 10 vs 4 tick | decisions-redteam-review RT-07 | synthesis/qa/decisions-redteam-review.md:212 |
| R2I-0018 | P0 | 内容 | 主进程/04章 | FIXED | RT-08：群系匹配语义冲突（D-07 后者覆盖 vs theme-02/volume-02 显式 priority+命中即 break） | decisions-redteam-review RT-08; r1-open-items-triage T-38 | synthesis/qa/decisions-redteam-review.md:218 |
| R2I-0019 | P0 | 内容 | theme-02 | FIXED | theme R2-01：专题 02 TerrainBaseCell 仍以 flags bit2/bit4 承载火/冰、无 state、留 rsv、resource 在热层、flow_dir 8=无下游 | theme-review-round2 R2-01 | synthesis/qa/theme-review-round2.md:250; theme-02-fix-log.md:7 |
| R2I-0020 | P0 | 数字 | 01–09/13章 | FIXED | T-34 预算 GAP-P17 / PathQueue / planning 1.00 vs 0.80 / 2b 0.50 | r1-open-items-triage T-34 | synthesis/qa/r1-open-items-triage.md:435 |
| R2I-0021 | P0 | 接口 | 02/03/06/12/13章 | FIXED | T-37 SystemId 缺失/旧名（10 新行、旧十进制、MOOD 周期、hash 错峰） | r1-open-items-triage T-37 | synthesis/qa/r1-open-items-triage.md:438 |
| R2I-0022 | P0 | 契约 | 02/05/13/17/23章 | FIXED | T-40 crate/脚本/Bevy/数据口径（wb_script、wb_data、I-02/I-03、Bevy 0.20.1） | r1-open-items-triage T-40 | synthesis/qa/r1-open-items-triage.md:441 |
| R2I-0023 | P1 | 内容 | 02/05/16/20章 | FIXED | “九阶段循环/9 段循环”措辞残留（应写 8 阶段 + Publish I/O 子步） | r2-early-review V-07; wave34 V-25; wave34 X-32 | synthesis/qa/r2-early-review.md:56; r2-early-review-wave34.md:60 |
| R2I-0024 | P1 | 接口 | 06章 | FIXED | 06 仍用旧十进制 SystemId（LIFE_EVENT(28)/IGNITE(24)/RUMOR(29)/候选 31–34） | r2-early-review V-08 | synthesis/qa/r2-early-review.md:57 |
| R2I-0025 | P1 | 接口 | 12章 | FIXED | 12 仍称 IGNITE/SPAWN/BATTLE/PATH_TIE/RUMOR/CONTENT_GEN 在 R0 v0.1 不存在，SystemId 真源范围写 SYS-0001…008A；open #1 未关 | r2-early-review V-09 | synthesis/qa/r2-early-review.md:58 |
| R2I-0026 | P1 | 接口 | 03/04章 | FIXED | 03 称 WIND 尚未单列（Q-03-12 未关）；04 §1.1 系统表无 WIND 行且用 hash 非 stream | r2-early-review V-10; r2-early-review X-16; r2-early-review V-16 | synthesis/qa/r2-early-review.md:59,70 |
| R2I-0027 | P1 | 接口 | 07/17章 | FIXED | 07/17 仍写 ops 入“段 26”独立段（应并入段 11 jobs_ops） | r2-early-review V-11; r1-open-items-triage T-35 | synthesis/qa/r2-early-review.md:60 |
| R2I-0028 | P1 | 索引 | 01/06/07/08/11/15/17章 | FIXED | 01/06/07/08/11/15/17 零 `〔R0:…〕` 引用（仅散文式引用，audit 无法解析） | r2-early-review V-12 | synthesis/qa/r2-early-review.md:61 |
| R2I-0029 | P1 | 内容 | 13/01/15章 | FIXED | M-01 内容规模未落到 13 §1.4 / 01 OQ-01-03 / 15 章（C2 仍 10,000+，缺 20k–50k 口径） | r2-early-review V-13; r2-early-review N-02; r1-open-items-triage T-36 | synthesis/qa/r2-early-review.md:62 |
| R2I-0030 | P1 | 美术 | 13/11章 | FIXED | 纹理预算缺 low≤16 / medium≤64 / high≤128 MiB 三档表（M-03③；high 主图集 4096²） | r2-early-review V-14 | synthesis/qa/r2-early-review.md:63 |
| R2I-0031 | P1 | 内容 | 02章 | FIXED | 02 `Ledger` 写 11 项（应 13 列，BL-C-15 并集） | r2-early-review X-01; wave34 X-20; wave34 V-22 | synthesis/qa/r2-early-review.md:18; 02章 L271 |
| R2I-0032 | P1 | 内容 | 04章 | FIXED | 04 `DeathCause` 写 14 变体（枚举块实为 15；06 为 15） | r2-early-review X-02 | synthesis/qa/r2-early-review.md:19 |
| R2I-0033 | P1 | 接口 | 02章 | FIXED | 02 类型登记簿缺 TYPE-23..34 与 06 稀疏组件/Persona 等；07 要求 Location::Container | r2-early-review X-03 | synthesis/qa/r2-early-review.md:20; 02章 L245-320 |
| R2I-0034 | P1 | 接口 | 02/07/09章 | FIXED | 02 行 51 把 Wake 列 owner=09（07 定义 enum Wake；09 只约定 Wake::Path 触发） | r2-early-review X-04 | synthesis/qa/r2-early-review.md:21; 02章 L233/310 |
| R2I-0035 | P1 | 接口 | 02章 | FIXED | 02:232 Receipt{accepted,blocked,wake} 与 07 保管 Receipt 五字段及 wb_api::Receipt 未区分 | r2-early-review X-05; wave34 X-22 | synthesis/qa/r2-early-review.md:22 |
| R2I-0036 | P1 | 数字 | 08/07章 | FIXED | health 量纲混用：08:853 >50（0–100 口径）、07:616 每步 −0.1（06 为 Q12 0..=4096） | r2-early-review X-07 | synthesis/qa/r2-early-review.md:24 |
| R2I-0037 | P1 | 接口 | 08章 | FIXED | 08 写 Health{body_parts,conditions,wounds}（06 为 HealthState） | r2-early-review X-08 | synthesis/qa/r2-early-review.md:25 |
| R2I-0038 | P1 | 接口 | 13/04/12章 | FIXED | SimMode 枚举名三套（13 Precise/Integrated/Rtsim vs 04 Loaded/Settled/Periphery/Background vs 12 Active/Integrated） | r2-early-review X-09 | synthesis/qa/r2-early-review.md:26；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0039 | P1 | 契约 | 13章 | FIXED | 槽位删除策略冲突：02 延迟压实 vs 13 §6.2 末槽填洞并同步 id_to_slot | r2-early-review X-10 | synthesis/qa/r2-early-review.md:27；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0040 | P1 | 接口 | 07章 | FIXED | 07:889 audit_material 用 `&Ledger`（应 `&MaterialLedger`，Ledger 属 04） | r2-early-review X-11 | synthesis/qa/r2-early-review.md:28 |
| R2I-0041 | P1 | 契约 | 06章 | FIXED | 06 用 hash(seed,SystemId,id)%period 错峰（R0 为 IdMod 连续发放） | r2-early-review X-12 | synthesis/qa/r2-early-review.md:29 |
| R2I-0042 | P1 | 契约 | 06章 | FIXED | MOOD 周期：R0 SYS-0093 为 8，06 写 40 | r2-early-review X-13 | synthesis/qa/r2-early-review.md:30 |
| R2I-0043 | P1 | 内容 | 08章 | FIXED | 08:522 自相矛盾写“信仰结算归 08 §4”（R0-DEC-06 owner=21 FAITH） | r2-early-review X-17 | synthesis/qa/r2-early-review.md:34 |
| R2I-0044 | P1 | 契约 | 23章 | FIXED | 23 快照上限 512 MiB / 50,000 缓冲 / 120 s / D 0–10、缺锁步门控，与 R0 v0.3 NET-01 冲突 | wave34 V-19 | synthesis/qa/r2-early-review-wave34.md:54; 23章 L78-131 |
| R2I-0045 | P1 | 契约 | 23章 | FIXED | 23 每 50 tick 上报全图 world_hash+PartsHash（违 M-08-2；50 tick 应 StateHash，全图 400 tick/命令驱动） | wave34 V-20; wave34 X-28 | synthesis/qa/r2-early-review-wave34.md:33,55; 23章 L76/L1166 |
| R2I-0046 | P1 | 契约 | 14/16章 | FIXED | 14/16 用 L1/L2/L3 表确定性分级（R0-DEC-19 统一 DetL1–3 / LOD0–3 / T0–T9） | wave34 V-21 | synthesis/qa/r2-early-review-wave34.md:56; 14章 L7/381-385 |
| R2I-0047 | P1 | 内容 | 16章 | FIXED | 16:205 写 Ledger 11 项（应 13 列） | wave34 V-22; wave34 X-20 | synthesis/qa/r2-early-review-wave34.md:57; 16章 L26 已改 13 列 |
| R2I-0048 | P1 | 接口 | 20章 | FIXED | 20 `CreatureDef.patch: Vec<PatchOp>` 与 23 的 PatchOp 同名异义（M-08-6 应改 overlay_ops） | wave34 V-23; wave34 X-23 | synthesis/qa/r2-early-review-wave34.md:58 |
| R2I-0049 | P1 | 接口 | 16章 | FIXED | 16:183 Health / 16:228 Receipt 字段与 owner 章（06 HealthState、07 五字段 Receipt）不一致 | wave34 V-24; wave34 X-21; wave34 X-22 | synthesis/qa/r2-early-review-wave34.md:59; 16章 L183/228 |
| R2I-0050 | P1 | 美术 | 20/25章 | FIXED | 20 `art: ArtRef` + 3 个 RON 样例含结构体缺失的 sprite/palette（deny_unknown_fields 下不可解析），与 25/02 ArtDef 不一致；Q-25-04 双源未决 | wave34 V-26; wave34 X-24 | synthesis/qa/r2-early-review-wave34.md:61 |
| R2I-0051 | P1 | 流程 | 16/14/01/00章 | FIXED | V0–V4 五门语义在 16 §1.4、14 §10.2、01 §8.2、00 §5.4 与 M-08-1 不一致（V3/V4 缺项） | wave34 V-27; wave34 X-19; 0026 X-42 | synthesis/qa/r2-early-review-wave34.md:62; 00章 L32 摘要（已按合并口径） |
| R2I-0052 | P1 | 内容 | 20章 | FIXED | 20 样板 tool_req 写 "knife"（M-07-1 应 flint_knife 或注别名归一） | wave34 V-28 | synthesis/qa/r2-early-review-wave34.md:63 |
| R2I-0053 | P1 | 内容 | 07/08章 | OPEN | pelt_white 在内容表归 good: Luxury，与 M-07-3“战利品默认不进 Luxury 槽”冲突（20 仅引用 drops.rare） | wave34 V-28 | synthesis/qa/r2-early-review-wave34.md:63; CONTENT_BUILDINGS_ITEMS_TECH.md:375 |
| R2I-0054 | P1 | 数字 | 14/23/25/20章 | FIXED | 仍按“EV-P 未分配”口径写 render-demo/script-bench（ledger v1.2 已分配 EV-P17…P35） | wave34 V-29; wave34 N-11 | synthesis/qa/r2-early-review-wave34.md:69 |
| R2I-0055 | P1 | 流程 | 14/24/23章 | FIXED | 11 项 open 已被 M-08/M-01/落盘关闭但仍标待裁/待验证 | wave34 V-30 | synthesis/qa/r2-early-review-wave34.md:70 |
| R2I-0056 | P1 | 流程 | 10/25章 | OPEN | 25/10 美术阶段 M0–M6 撞 16 章 M0–M9 里程碑 ID（应 ART-P0…ART-P6） | wave34 X-26 | synthesis/qa/r2-early-review-wave34.md:31; 10章 L1042 仍 M0–M6 |
| R2I-0057 | P1 | 契约 | 19章 | FIXED | 19 允许 2048² field_cell=8（R0 v0.3 CELL=4 冻结） | wave34b V-19 | synthesis/qa/r2-early-review-wave34b.md:63; 19章 L563-567 |
| R2I-0058 | P1 | 数字 | 19章 | FIXED | 19 未吸 weather-elem-bench 实测（4.956/5.987 ms@1024² 超峰值 ~9–10×），仍写“不是实测” | wave34b V-20; wave34b N-12 | synthesis/qa/r2-early-review-wave34b.md:64; 19章 §9.3/§9.4b（已引实测） |
| R2I-0059 | P1 | 契约 | 12章/主进程 | FIXED | HeatSources 存档段未定（02 写 18B/16C，19 建议 18C/16C，12/R0 未单列） | wave34b X-20 | synthesis/qa/r2-early-review-wave34b.md:35 |
| R2I-0060 | P1 | 契约 | 12章/主进程 | FIXED | 18C 子块（ElemChunkRec/FieldBlockRec/BridgeRec）与 chunks_state.elem_backlog_cursor 未入 R0 SAVE-18C/10 | wave34b X-21 | synthesis/qa/r2-early-review-wave34b.md:36 |
| R2I-0061 | P1 | 内容 | 08章 | OPEN | 22↔08 ChronicleEntry/ChronKind：08 未合入 4 字段（calendar/faith/deity/era）与 ChronKind 追加；§9.3 仍写 Story Sifting 预留 | wave34b X-23 | synthesis/qa/r2-early-review-wave34b.md:38; fix-wave34-batch-log.md:96（遗留） |
| R2I-0062 | P1 | 接口 | 02/22章 | FIXED | 02 行 39 owner 错挂 22 且缺 22 新类型（HistoryEvent/EventLog/ObserverView 等） | wave34b X-24 | synthesis/qa/r2-early-review-wave34b.md:39; 02章 L246-320 |
| R2I-0063 | P1 | 接口 | 12/22章 | OPEN | 12 段 14 未列 14A/14B/14C 子块；14C 派生区待 12 确认（O-22-03） | wave34b X-26 | synthesis/qa/r2-early-review-wave34b.md:41 |
| R2I-0064 | P1 | 接口 | 21/22章 | OPEN | ScheduledOp 归属：22 自建字段集 vs 21 owner；22 需新增 cause_event_id/salt_tag（CONTRACT-CHANGE） | wave34b X-27 | synthesis/qa/r2-early-review-wave34b.md:42; fix-wave34-batch-log.md:62（已引用 21 型，字段提案待合入） |
| R2I-0065 | P1 | 接口 | 04章/主进程 | OPEN | IgniteCause/ExtCause 归属与变体集三章冲突（19 定义 5 变体、04 用 8 种、21 用 IgniteCause::Lightning） | wave34b X-28 | synthesis/qa/r2-early-review-wave34b.md:43; fix-wave34-batch-log.md:51（21 已引 04 owner；04 枚举待落） |
| R2I-0066 | P1 | 接口 | 19/20章 | FIXED | Reaction/ReactionTable 同名异义（19 元素反应 vs 05/20 生物关系表） | wave34b X-29 | synthesis/qa/r2-early-review-wave34b.md:44; 19章 L408（改 ElemReactionTable） |
| R2I-0067 | P1 | 内容 | 22章 | FIXED | 22 用 DoomStart/DoomEnd，21 owner 名为 DoomStarted/DoomEnded（22 内部亦不一致） | wave34b X-30 | synthesis/qa/r2-early-review-wave34b.md:45 |
| R2I-0068 | P1 | 数字 | 26章/主进程 | FIXED | 26 §4.2/§8/FN 引用未登记原型（EV-P36+）数字，与 R0-OPEN-11 及自身“只列名不引数”自述冲突，M-26-07 仍判通过 | 0026 V-31 | synthesis/qa/r2-early-review-0026.md:58; 26章（20:43 修订：已删数字、改 EV-P 待分配） |
| R2I-0069 | P1 | 索引 | 26章 | FIXED | 26 §1.6/§4.2/FN §3.3 未列 19:50–20:07 落盘的 6 个新原型批次（worldgen/artqa/render-ext/lod/net/ecosystem） | 0026 X-44 | synthesis/qa/r2-early-review-0026.md:43; 26章 L97（共 12 批） |
| R2I-0070 | P1 | 流程 | 00章 | FIXED | 00 未随 27 落盘刷新（仍写 27 在飞、O-00-01/06/09 未关、缺 M-10/M-11 与 R0 v0.3.1） | 0026 V-32 | synthesis/qa/r2-early-review-0026.md:59; 00章 L3/32 |
| R2I-0071 | P1 | 内容 | 26章 | FIXED | FN-26:71 T-WG-17 期望列仍写 Ledger 11 项（应 13 列） | 0026 V-33 | synthesis/qa/r2-early-review-0026.md:60; 26章 L64 引用 |
| R2I-0072 | P1 | 流程 | 00章 | FIXED | 00 未吸收 M-10（观感/缩放/4096² 评估）与 M-11（多尺度方向性提案）、R0-OPEN-15/16；O-00-05 未关 | 0026 V-36 | synthesis/qa/r2-early-review-0026.md:68; 00章 L32/207 |
| R2I-0073 | P1 | 数字 | vol-01 | FIXED | 01:506 仍为旧九行预算（2b 0.50–0.60、总 4.5–4.6、感知 1.00 等），与同册 §3.3 及 R0 C-04 矛盾 | volumes-review-round2 R2-01; volumes-review-round2 VR-02 | synthesis/qa/volumes-review-round2.md:97; volumes-final-signoff.md:40（PASS） |
| R2I-0074 | P1 | 接口 | vol-05 | FIXED | 05:172–181 旧 Command/Intent 与 CommandKind{Player,Mod,Narrative,Net}，与同册 305/747 及 R0 TYPE-14/15 矛盾 | volumes-review-round2 R2-02; volumes-review-round2 VR-06 | synthesis/qa/volumes-review-round2.md:109; volumes-final-signoff.md:41（PASS） |
| R2I-0075 | P1 | 契约 | vol-05 | FIXED | 05:201/659 stream(…, ctr) 且称 ctr 随实体入档（违 R0 HASH-01 salt 固定标签） | volumes-review-round2 R2-03; volumes-review-round2 VR-08 | synthesis/qa/volumes-review-round2.md:110; volumes-final-signoff.md:42（PASS） |
| R2I-0076 | P1 | 契约 | vol-05 | OPEN | 05:679/376 仍写每 50 tick（或 20 tick）取一次全图 world_hash（应 StateHash@50 / world_hash@400 或命令驱动） | volumes-final-signoff F-05 | synthesis/qa/volumes-final-signoff.md:102 |
| R2I-0077 | P1 | 契约 | vol-04 | OPEN | 04:567 price_q12/ema_price_q12 用 i32（R0 TYPE-35 为 Price(i64)） | volumes-final-signoff F-04; volumes-review-round2 R2-04c | synthesis/qa/volumes-final-signoff.md:101 |
| R2I-0078 | P1 | 契约 | vol-02 | OPEN | 02:170/612 INTEGRATE 未标默认关/回退 DeferredSettlement | volumes-final-signoff F-02; volumes-review-round2 R2-04b | synthesis/qa/volumes-final-signoff.md:99 |
| R2I-0079 | P1 | 契约 | vol-03 | OPEN | 03:138 INTEGRATE 未标默认关/回退 | volumes-final-signoff F-03; volumes-review-round2 R2-04b | synthesis/qa/volumes-final-signoff.md:100 |
| R2I-0080 | P1 | 契约 | vol-06 | OPEN | 06:271 SAVE-08 owner 仍写 06/16（R0 为 06/22） | volumes-final-signoff F-06; volumes-review-round2 R2-04a | synthesis/qa/volumes-final-signoff.md:103 |
| R2I-0081 | P1 | 契约 | vol-06 | OPEN | 06:169–200 world_hash 覆盖表未提 INV-09 全零规范化与 SPARE4/SPARE7 恒 0 | volumes-final-signoff F-07; volumes-review-round2 R2-04d | synthesis/qa/volumes-final-signoff.md:104 |
| R2I-0082 | P1 | 数字 | vol-01 | OPEN | 01:39/170/620/1039/1076/1144 仍写 PB v1.0 / ledger v1.1、render-demo/script-bench 待实测/预留 EV-P17…P28 | volumes-final-signoff F-01; volumes-review-round2 R2-04e | synthesis/qa/volumes-final-signoff.md:98 |
| R2I-0083 | P1 | 数字 | vol-07 | OPEN | 07:405/1050/1065/1125/1221 仍称 render-demo 未出数/结果为空、script-bench 不存在 | volumes-final-signoff F-08; volumes-review-round2 R2-04e | synthesis/qa/volumes-final-signoff.md:105 |
| R2I-0084 | P1 | 流程 | vol-01…07 | OPEN | R2-04 跨册 R0 v0.3/v0.3.1 同步伞条目（子项 a–i，拆见 F-01…F-08；未清前七册暂缓冻结） | volumes-review-round2 R2-04; volumes-final-signoff §4.2 | synthesis/qa/volumes-final-signoff.md:206-208 |
| R2I-0085 | P1 | 契约 | R0契约/13章 | FIXED | R0V-P1-01：RT-05 残留——墙钟硬门禁 vs 固定工作量配额未冻结、A* 384/2048 适用域未写、GAP-P15 仍开 | r0-v02-verification R0V-P1-01; decisions-redteam-review RT-05; decisions-redteam-review RT-21 | synthesis/qa/r0-v02-verification.md:225; R0 v0.3 C-04/PATH-01 |
| R2I-0086 | P1 | 契约 | R0契约/19章 | FIXED | R0V-P1-02：RT-11/RT-17 残留——粗格 CELL=4 vs 16×16 未裁；A-02 仍称 wb_world::elem 独立 crate | r0-v02-verification R0V-P1-02; decisions-redteam-review RT-11; decisions-redteam-review RT-17 | synthesis/qa/r0-v02-verification.md:226; R0-DEC-20（CELL=4 冻结） |
| R2I-0087 | P1 | 契约 | R0契约/12章 | FIXED | R0V-P1-03：RT-12 未闭合——world_hash 懒分配层规范化缺失（INV-09/测试） | r0-v02-verification R0V-P1-03; decisions-redteam-review RT-12 | synthesis/qa/r0-v02-verification.md:227; R0 v0.3 C-01/INV-09 |
| R2I-0088 | P1 | 契约 | 主进程/08/09/15章 | OPEN | R0V-P1-04：RT-14 残留——Q12 位宽（Price i32，R0 v0.3 已 TYPE-35 Price(i64)）；T3 稳定度单写者、09/15 共享账本、16 商品 v1 未裁 | r0-v02-verification R0V-P1-04; decisions-redteam-review RT-14; decisions-redteam-review RT-26; r1-open-items-triage T-07 | synthesis/qa/r0-v02-verification.md:228 |
| R2I-0089 | P1 | 契约 | R0契约/12章 | FIXED | R0V-P1-05：RT-15 未闭合——LOD 档位仍写 L1 与确定性 L1 重名，未统一 DetL1–3 / LOD0–3 / T0–T9 | r0-v02-verification R0V-P1-05; decisions-redteam-review RT-15 | synthesis/qa/r0-v02-verification.md:229; R0-DEC-19 |
| R2I-0090 | P1 | 契约 | 主进程/R0契约 | FIXED | R0V-P1-06：RT-16 未闭合——D-08 边界（12 功能类型/无风带洋流季节/轻物理非复现/EBM 条件/lapse 单源） | r0-v02-verification R0V-P1-06; decisions-redteam-review RT-16 | synthesis/qa/r0-v02-verification.md:230; CONFLICT_ADJUDICATION.md:70,112（§F-19 D-08r） |
| R2I-0091 | P1 | 数字 | 主进程/I-01 | FIXED | R0V-P1-07：RT-19——I-01 verdict 未更新；脚本预算三套（R0 §3.1.1 0.2–0.4 / M-05 0.4 / BUD-SCRIPT 0.10–0.20） | r0-v02-verification R0V-P1-07; decisions-redteam-review RT-19 | synthesis/qa/r0-v02-verification.md:231; R0 v0.3 BUD-SCRIPT 当前 0 |
| R2I-0092 | P1 | 流程 | 主进程/theme-12 | FIXED | R0V-P1-08：RT-03/RT-10 残留——GATE-13 仍列 OnThink 未注超 C-04；23 任务卡旧；theme-12 旧段表/salt 计数器段 17 | r0-v02-verification R0V-P1-08; decisions-redteam-review RT-10 | synthesis/qa/r0-v02-verification.md:232; fix-r0v03-residuals-log.md:35-54 |
| R2I-0093 | P1 | 流程 | 13章/PB/R0契约 | OPEN | R0V-P1-09：RT-23——三层数字来源措辞未统一（13 仍自称预算总表/分频唯一来源，PB v1.1 头同） | r0-v02-verification R0V-P1-09; decisions-redteam-review RT-23; r1-open-items-triage T-23 | synthesis/qa/r0-v02-verification.md:233; 13章 L5（盘上仍存） |
| R2I-0094 | P1 | 美术 | 主进程/10/15章 | FIXED | R0V-P1-10：R2-07/R2-08 残留——渲染 LOD 唯一表/截图基线 3.5/14/48/2000 阈值与 10/15 “视野内/镜头内”定 LOD 未裁 | r0-v02-verification R0V-P1-10; theme-review-round2 R2-07; theme-review-round2 R2-08 | synthesis/qa/r0-v02-verification.md:234 |
| R2I-0095 | P1 | 数字 | 主进程/台账 | FIXED | RT-09：DR-02/04/06 数字治理未落地（EV-P 未入台账、原型戳三套、缺 fixture/test 字段） | decisions-redteam-review RT-09 | synthesis/qa/decisions-redteam-review.md:226 |
| R2I-0096 | P1 | 流程 | 主进程/themes | FIXED | RT-10：专题稿旧口径回填未完成（theme-02/18/01/03/R-WX/R-WG） | decisions-redteam-review RT-10 | synthesis/qa/decisions-redteam-review.md:232 |
| R2I-0097 | P1 | 接口 | 19/13章 | FIXED | RT-11：ElemChunk 字段/内存/v1 数量与粗格空气场分辨率冲突 | decisions-redteam-review RT-11 | synthesis/qa/decisions-redteam-review.md:238 |
| R2I-0098 | P1 | 契约 | 12/13/19章 | FIXED | RT-12：world_hash 对懒分配层（EcoDynamic/ElemChunk/TerritoryChunk）规范化未定义 | decisions-redteam-review RT-12 | synthesis/qa/decisions-redteam-review.md:244 |
| R2I-0099 | P1 | 契约 | 02/13/20/23章 | FIXED | RT-13：crate 依赖表双稿 + Bevy 版本规则 + I-03 旧单链/wb_content | decisions-redteam-review RT-13 | synthesis/qa/decisions-redteam-review.md:250 |
| R2I-0100 | P1 | 契约 | 主进程/08/09/15章 | OPEN | RT-14：D-05 价格 Q12 i32 溢出（R0 v0.3 已 Price(i64)）；T3 稳定度双 owner、09/15 共享账本条 v1 未裁 | decisions-redteam-review RT-14; decisions-redteam-review RT-26 | synthesis/qa/decisions-redteam-review.md:256 |
| R2I-0101 | P1 | 契约 | 02/05/12/13/14/27章 | FIXED | RT-15：确定性等级命名与 L2/L3 映射混乱且与 LOD/测试层重名 | decisions-redteam-review RT-15 | synthesis/qa/decisions-redteam-review.md:262 |
| R2I-0102 | P1 | 内容 | 主进程/02/04章 | FIXED | RT-16：D-08 物理宣称与 02/04 章影响边界需写清 | decisions-redteam-review RT-16 | synthesis/qa/decisions-redteam-review.md:268 |
| R2I-0103 | P1 | 接口 | 04/19/12/13章 | FIXED | RT-17：D-01/A-02 暖层/元素层接口与 C-01/C-03 未对齐（elem 独立 crate 措辞） | decisions-redteam-review RT-17 | synthesis/qa/decisions-redteam-review.md:274 |
| R2I-0104 | P1 | 流程 | 主进程/I-02/I-03 | FIXED | RT-18：I-02/I-03 状态与边界治理（状态在飞、预算口径、crate 命名、脚本段） | decisions-redteam-review RT-18 | synthesis/qa/decisions-redteam-review.md:280 |
| R2I-0105 | P1 | 流程 | 主进程/I-01 | FIXED | RT-19：I-01 重访条件可操作性不足、阈值与辩论不一致、script-bench 状态过时 | decisions-redteam-review RT-19 | synthesis/qa/decisions-redteam-review.md:286 |
| R2I-0106 | P1 | 契约 | 主进程/02/05/12/13/26章 | FIXED | RT-20：阶段数 8 vs 9 与 Publish 归属未统一 | decisions-redteam-review RT-20 | synthesis/qa/decisions-redteam-review.md:292 |
| R2I-0107 | P1 | 数字 | theme-07/11 | FIXED | theme R2-02：07 PathQueue 1.0 ms vs 11 规划 0.80 ms（GAP-P17） | theme-review-round2 R2-02 | synthesis/qa/theme-review-round2.md:251; theme-07-fix-log.md; theme-11-fix-log.md |
| R2I-0108 | P1 | 接口 | theme-13 | FIXED | theme R2-03：13 “段 20 mod_data” vs 12 “段 12 mods” | theme-review-round2 R2-03 | synthesis/qa/theme-review-round2.md:252; theme-13-fix-log.md:26-28 |
| R2I-0109 | P1 | 流程 | theme-13/20 | FIXED | theme R2-04：13/20 “P3 WASM”未按 I-01 标 deferred | theme-review-round2 R2-04 | synthesis/qa/theme-review-round2.md:253 |
| R2I-0110 | P1 | 流程 | theme-07/11 | FIXED | theme R2-05：07/11 称 prototype-results 未产出（已过时） | theme-review-round2 R2-05 | synthesis/qa/theme-review-round2.md:254 |
| R2I-0111 | P1 | 流程 | theme-17 | FIXED | theme R2-06：17 称 I-01 目录为空（已过时） | theme-review-round2 R2-06 | synthesis/qa/theme-review-round2.md:255 |
| R2I-0112 | P1 | 美术 | 主进程/10/19章 | FIXED | theme R2-07：19 LOD 表/截图基线/2000 阈值与蓝图 10、art-baseline 冲突（跨文档 LOD 唯一表未裁） | theme-review-round2 R2-07 | synthesis/qa/theme-review-round2.md:256 |
| R2I-0113 | P1 | 内容 | theme-10/15 | FIXED | theme R2-08：10/15 仍以“视野内/镜头内”定 LOD，违背 C-03/D-02 | theme-review-round2 R2-08 | synthesis/qa/theme-review-round2.md:257 |
| R2I-0114 | P1 | 契约 | 12/13/06/04章 | FIXED | T-01 积分层 INTEGRATE 默认关与严格等价（DA-11） | r1-open-items-triage T-01 | synthesis/qa/r1-open-items-triage.md:395; R0 v0.3 SYS-0018 |
| R2I-0115 | P1 | 数字 | 13章/R0契约/PB | FIXED | T-02 BlockPresence 内存口径 96 B/chunk 算术错（应 768 B/chunk） | r1-open-items-triage T-02 | synthesis/qa/r1-open-items-triage.md:396; R0 v0.3.1 MEM-05 |
| R2I-0116 | P1 | 契约 | 04/12/13章 | FIXED | T-03 Ledger/corpses/meals/detritus_pool 存档子区归属（R0-OPEN-10；v0.3.1 已裁 16B ecology_state） | r1-open-items-triage T-03 | synthesis/qa/r1-open-items-triage.md:397; R0 v0.3.1; fix-r0v03-residuals-log.md:94（12 登记未落）；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0117 | P1 | 美术 | 10/13/25章 | FIXED | T-04 过绘分档与可见实体上限（RENDER-04 分档） | r1-open-items-triage T-04 | synthesis/qa/r1-open-items-triage.md:398; R0 v0.3.1 RENDER-04/MEM-08 |
| R2I-0118 | P1 | 接口 | 06/08/12章 | NEEDS-MASTER | T-05 GroupAgent 归属、expand() 与统计群体抽样（建议 owner=06） | r1-open-items-triage T-05 | synthesis/qa/r1-open-items-triage.md:399 |
| R2I-0119 | P1 | 接口 | 06/12/13/22章 | OPEN | T-06 06 扩展组件/NameRecord 存档段与 world_hash | r1-open-items-triage T-06 | synthesis/qa/r1-open-items-triage.md:400 |
| R2I-0120 | P1 | 内容 | 08/16/01章 | NEEDS-MASTER | T-07 货币入主线与 T3 财政落点（建议 T3 财政入主线、Coin 仅 T2 商品） | r1-open-items-triage T-07 | synthesis/qa/r1-open-items-triage.md:401 |
| R2I-0121 | P1 | 测试 | 01/16/14/26章 | FIXED | T-08 demo/里程碑编号三套归口（M0–M9/C/A/V0–V4 为唯一轴） | r1-open-items-triage T-08 | synthesis/qa/r1-open-items-triage.md:402; M-08-1 |
| R2I-0122 | P1 | 接口 | 03/12/13章 | FIXED | T-12 18D 子区名与入档/哈希（OreVein 侧表、WorldHeader、pending_hydro） | r1-open-items-triage T-12 | synthesis/qa/r1-open-items-triage.md:406; R0 v0.3.1 T-12（12 登记待落）；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0123 | P1 | 接口 | 07/17/12章 | FIXED | T-35 存档段 0–22 vs 23–28 / 段 26 ops_receipts | r1-open-items-triage T-35 | synthesis/qa/r1-open-items-triage.md:436 |
| R2I-0124 | P1 | 内容 | 01/05/13/16/15章 | FIXED | T-36 内容规模 C0/C1/C2、规则 10k vs 20k–50k、二批 120 vs 150 | r1-open-items-triage T-36 | synthesis/qa/r1-open-items-triage.md:437 |
| R2I-0125 | P1 | 内容 | 03/04/01章 | FIXED | T-38 群系语义（后者覆盖 / priority 升序 / rocky_wasteland 置首） | r1-open-items-triage T-38 | synthesis/qa/r1-open-items-triage.md:439 |
| R2I-0126 | P1 | 内容 | 08/11/21/12章 | FIXED | T-39 信仰结算 owner=21 FAITH；置信度 +410 Q12/周期；08 §2C→§2D | r1-open-items-triage T-39 | synthesis/qa/r1-open-items-triage.md:440 |
| R2I-0127 | P1 | 接口 | 20章 | OPEN | impl-review-i2-wbdata P1-1：20 章 schema 原子集与 wb_data 实现不一致（HasFlag/HasTrait/InShade/EventArg 比较与 7 个效果原子缺失未披露；事件 key 未规范化） | impl-review-i2-wbdata P1-1 | synthesis/qa/impl-review-i2-wbdata-SUMMARY.md:7 |
| R2I-0128 | P2 | 美术 | 01章 | FIXED | 01:143 写“2D 法线光照（手绘高度→法线）”，未按 M-03① 以自动法线为默认 | r2-early-review V-15 | synthesis/qa/r2-early-review.md:69 |
| R2I-0129 | P2 | 契约 | 04章 | FIXED | 04:172 用 wobble(hash(...)) 非 stream() 唯一派生入口 | r2-early-review V-16 | synthesis/qa/r2-early-review.md:70 |
| R2I-0130 | P2 | 内容 | 11章 | FIXED | 11:1188 开项仍写信仰结算 owner 待定（R0-DEC-06 已裁 owner=21 FAITH） | r2-early-review V-17 | synthesis/qa/r2-early-review.md:71 |
| R2I-0131 | P2 | 流程 | 13/17/02章 | FIXED | I-02/I-03 状态仍写“探索在飞/待裁决”（R0-DEC-04/12 已裁） | r2-early-review V-18 | synthesis/qa/r2-early-review.md:72 |
| R2I-0132 | P2 | 接口 | 02章 | FIXED | 02:197 need: Vec<[u16;5]> 含 safety（应 4 维 hunger/energy/health/social） | r2-early-review X-06 | synthesis/qa/r2-early-review.md:23 |
| R2I-0133 | P2 | 内容 | 11章 | FIXED | 11 全章引 08 “§2C” 财政（应为 §2D，7 处） | r2-early-review X-14 | synthesis/qa/r2-early-review.md:31 |
| R2I-0134 | P2 | 索引 | 02/12章 | FIXED | 02/12 用 `frequencies.ron`（R0 为 `freq.ron`） | r2-early-review X-15 | synthesis/qa/r2-early-review.md:32 |
| R2I-0135 | P2 | 接口 | 主进程（06/08/02/12） | FIXED | GroupAgent 归属与 expand() owner 未定、02 登记簿仅占位 | r2-early-review X-18; r1-open-items-triage T-05 | synthesis/qa/r2-early-review.md:35; 02章 L317/O-02-06；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0136 | P2 | 数字 | 13章 | FIXED | 13:120 06/07/08 预算为 R-HL 参考初值且并入旧的 0.35/0.30 表述 | r2-early-review N-03 | synthesis/qa/r2-early-review.md:80; 13章 L128 |
| R2I-0137 | P2 | 数字 | 各章 | WONTFIX | [设计估算] 使用合规、EV 编号无悬空、合法戳引用、生成步耗时、脏块超限口径（N-04…N-09 核对/小疵） | r2-early-review N-04; r2-early-review N-05; r2-early-review N-06; r2-early-review N-07; r2-early-review N-09 | synthesis/qa/r2-early-review.md:81-86 |
| R2I-0138 | P2 | 数字 | 各章 | WONTFIX | audit unstamped_numbers 汇总（1,203+ 处启发式，多为表内设计初值）不逐格补戳 | r2-early-review N-10; wave34 N-25; wave34b N-20; 0026 N-25 | synthesis/qa/r2-early-review.md:87 |
| R2I-0139 | P2 | 索引 | 03/07/08/11/15章 | FIXED | 22 处失效锚点路径（缺目录前缀/省略号） | r2-early-review §4 V-12 连带; r2-early-review §4 | synthesis/qa/r2-early-review.md:109 |
| R2I-0140 | P2 | 索引 | 08/12章 | FIXED | 08/12 共 27 处旧相对链接（../research/*、../industry.md 等）断链 | r2-early-review §4 | synthesis/qa/r2-early-review.md:102,111 |
| R2I-0141 | P2 | 契约 | 主进程/R0契约 | FIXED | R0 §3.2.1 L560 仍写“Wake 由 09 权威定义”，与 X-04 裁决（07 为 owner）冲突 | fix-r2-batch-log §3-1 | synthesis/qa/fix-r2-batch-log.md:111 |
| R2I-0142 | P2 | 索引 | 16章 | FIXED | 16:26/212 把 20,000 tick 长跑标【代码事实】且误引 14 §6.2（应 §6.1） | wave34 N-12 | synthesis/qa/r2-early-review-wave34.md:77; 16章 L26 |
| R2I-0143 | P2 | 契约 | 13章/主进程 | FIXED | FD 计数口径：13 为 FD-01…FD-73，R0-OPEN-09 写 FD-01..FD-74 差 1（74 SystemId − 1 非周期 WORLDGEN） | wave34 N-13 | synthesis/qa/r2-early-review-wave34.md:78 |
| R2I-0144 | P2 | 接口 | 14章 | FIXED | 14:25 `CellFields` 旧名（应 TerrainBase） | wave34 N-14 | synthesis/qa/r2-early-review-wave34.md:79; 14章 L7 |
| R2I-0145 | P2 | 索引 | 20章 | FIXED | 20:1129 占位链接 `../20-....fusion-notes.md` | wave34 N-15 | synthesis/qa/r2-early-review-wave34.md:80 |
| R2I-0146 | P2 | 内容 | 20章 | FIXED | 20 内部三处自洽缺口：reproduce.mode 取值、red_dragon mode:None 与 lint 冲突、extends 语义自相矛盾 | wave34 N-16 | synthesis/qa/r2-early-review-wave34.md:81 |
| R2I-0147 | P2 | 数字 | 23章 | FIXED | 23 BUD-CMD 未分常规/峰值；MM-23-12 段号表述自相矛盾 | wave34 N-17 | synthesis/qa/r2-early-review-wave34.md:82 |
| R2I-0148 | P2 | 索引 | 24/23章 | FIXED | R0 行号锚点随 v0.3 移位失效（24:916 七处、23:1283） | wave34 X-35; wave34 N-20 | synthesis/qa/r2-early-review-wave34.md:40,85 |
| R2I-0149 | P2 | 索引 | 14/16/20/23章 | FIXED | 引用语法：嵌套/缺分号 R0 引用与 6 处节级伪行号（C-02/FREQ、C-04/§4.7 等） | wave34 N-21 | synthesis/qa/r2-early-review-wave34.md:86 |
| R2I-0150 | P2 | 索引 | 25章 | FIXED | 25 章锚点数=0（audit anchors 0/0），建议补 ≥10 条路径:行号 | wave34 N-22 | synthesis/qa/r2-early-review-wave34.md:87; fix-wave34-batch-log.md:16（26 条锚点） |
| R2I-0151 | P2 | 内容 | 16章 | OPEN | 16 §4.1 “验收五问”为释义改写且称引 00 §6，与 14 §10.6 差异大 | wave34 N-24 | synthesis/qa/r2-early-review-wave34.md:89 |
| R2I-0152 | P2 | 索引 | 10章 | OPEN | 10 引用 25 章节号错位（§2–§3、§3.4、§6.5/6.6、§10.2 等） | wave34 X-25 | synthesis/qa/r2-early-review-wave34.md:30 |
| R2I-0153 | P2 | 测试 | 主进程/14/26章 | FIXED | EV-DEMO-01…06 口径五处冲突（14 §10.1/§10.2、16、01、26）；O-26-01 | wave34 X-27; 0026 X-37 | synthesis/qa/r2-early-review-wave34.md:32; r2-early-review-0026.md:36；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0154 | P2 | 测试 | 14/26章 | FIXED | 14 §1.3 命名空间未收新测试族（MP-T*/MOD-T*/HK-T*/LLM-T*/T-MILE-*/T-HS-*）与 MUST 命名风格不一 | wave34 X-29; wave34 X-30 | synthesis/qa/r2-early-review-wave34.md:34,35; 14章 L47-72 |
| R2I-0155 | P2 | 索引 | 24章 | FIXED | 24 引 23 章节号错位 7 处（§2.5→2.2、§2.8→2.7、§5.1→5.2、§2.6→2.2） | wave34 X-31 | synthesis/qa/r2-early-review-wave34.md:36 |
| R2I-0156 | P2 | 测试 | 23章 | FIXED | 23:92 写“D10 测试 content_mismatch_rejected”（实为 D11，D-12-10） | wave34 X-33; wave34 N-23 | synthesis/qa/r2-early-review-wave34.md:38 |
| R2I-0157 | P2 | 接口 | 25章 | FIXED | 25:551 写 StateMachineDef（05 为 StateTableDef） | wave34 X-34 | synthesis/qa/r2-early-review-wave34.md:39 |
| R2I-0158 | P2 | 流程 | 主进程 | FIXED | 19/20 章文件名含 `/` 实际落盘为嵌套子目录（O-18-04/O-00-02） | wave34 §4 末; wave34b §4 末; 0026 §5 | synthesis/qa/r2-early-review-wave34.md:106-107 |
| R2I-0159 | P2 | 内容 | 19章 | FIXED | 19 元素表 vs validate 规则5 vs §6.1 速度表三处互斥（snow/leaves/ash） | wave34b V-21 | synthesis/qa/r2-early-review-wave34b.md:70; 19章 L269/288/732-733 |
| R2I-0160 | P2 | 契约 | 19章 | FIXED | SALT_ELEM_OP 被 19/21 使用但 §4.3 未定义 | wave34b V-22 | synthesis/qa/r2-early-review-wave34b.md:71; 19章 L554 |
| R2I-0161 | P2 | 内容 | 22章 | FIXED | 22 晋升伪代码 tier 规则（40/70）与 §5.1 分档表/§5.4 阈值矛盾 | wave34b V-23 | synthesis/qa/r2-early-review-wave34b.md:72 |
| R2I-0162 | P2 | 接口 | 22章 | FIXED | 22 HistoryEvent derive Copy（含 SmallVec 不可 Copy） | wave34b V-24 | synthesis/qa/r2-early-review-wave34b.md:73 |
| R2I-0163 | P2 | 契约 | 22章 | FIXED | 22 Genesis 派生式与 R0 §2.4 槽公式不一致（attempt 当 tick、salt 新名） | wave34b V-25; wave34b X-34 | synthesis/qa/r2-early-review-wave34b.md:74 |
| R2I-0164 | P2 | 内容 | 22章 | FIXED | 22 称 13 §5 仍写 WHEEL_BUCKETS=1024 已过时（O-22-02/O-22-16） | wave34b V-26 | synthesis/qa/r2-early-review-wave34b.md:75 |
| R2I-0165 | P2 | 数字 | 19章 | FIXED | 19 CoarsePersist 字段和 18 B 却写 24 B / 64×24=1,536 B/块 | wave34b V-27 | synthesis/qa/r2-early-review-wave34b.md:76; 19章 L1006-1014（补 reserved[12] 断言 24 B） |
| R2I-0166 | P2 | 接口 | 19章 | FIXED | 19 ElemOp.temp_cx10 注释写 None 但类型为 i16 | wave34b V-28 | synthesis/qa/r2-early-review-wave34b.md:77; 19章 L826（Option<i16>） |
| R2I-0167 | P2 | 契约 | 18/19/22章 | FIXED | 18/19/22 仍引 R0 v0.2；19 未吸收 v0.3 INV-09 懒层哈希规范化 | wave34b V-29 | synthesis/qa/r2-early-review-wave34b.md:78; 19章 L1030（INV-09 已引） |
| R2I-0168 | P2 | 流程 | 18章 | FIXED | 18 §3.1 impl_tasks.csv 快照滞后；O-18-08 称 13 §1.4 待同步 M-01 | wave34b V-30 | synthesis/qa/r2-early-review-wave34b.md:79 |
| R2I-0169 | P2 | 接口 | 19/02章 | FIXED | ElemKind/ElemId 等 19 类型未在 02 登记簿登记（O-19-04；kind 存储形态） | wave34b X-19 | synthesis/qa/r2-early-review-wave34b.md:34；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0170 | P2 | 内容 | 21/19章 | OPEN | 21:409 称元素层 Lava/Smoke/Steam 为“交互/表现副本”，与 19 元素格自身权威措辞冲突 | wave34b X-22 | synthesis/qa/r2-early-review-wave34b.md:37 |
| R2I-0171 | P2 | 接口 | 06/22章 | FIXED | 22↔06 Event 字段映射（tags 位集 vs SmallVec、participants/actors、data+amounts→payload；O-06-06） | wave34b X-25 | synthesis/qa/r2-early-review-wave34b.md:40 |
| R2I-0172 | P2 | 流程 | 主进程 | FIXED | COLLAB_WORKFLOW §一/§二/§五、IMPLEMENTATION_PHASE_PLAN §一与 game/Cargo.toml repository 仍指 new-worldbox-blue game 分支 | wave34b X-31 | synthesis/qa/r2-early-review-wave34b.md:46 |
| R2I-0173 | P2 | 流程 | 13章 | OPEN | 13:5/350/855 仍自称预算/分频“唯一来源”且引 PB v1.0，与 R0 v0.3 三层分工冲突（R0-OPEN-13） | wave34b X-32; volumes-final-signoff R2-04 注 | synthesis/qa/r2-early-review-wave34b.md:47; 13章 L5（盘上仍存） |
| R2I-0174 | P2 | 流程 | 18章 | FIXED | 18 并行上限占位把 ≤3/20–32 说成 00 §6 当前口径（现文已改） | wave34b X-33 | synthesis/qa/r2-early-review-wave34b.md:48 |
| R2I-0175 | P2 | 契约 | 主进程/R0契约 | FIXED | StageSeeds[16]=GEN_HISTORY 槽未登记、派生式待 R0 统一 | wave34b X-34 | synthesis/qa/r2-early-review-wave34b.md:49 |
| R2I-0176 | P2 | 内容 | 22章 | FIXED | 22 内部小疵（salience_q12 权重和 4097、year u32/i32、42 份材料口径、T-HS-28 措辞） | wave34b N-13; wave34b N-14; wave34b N-15; wave34b N-16 | synthesis/qa/r2-early-review-wave34b.md:87-90 |
| R2I-0177 | P2 | 索引 | 00/26/27章 | FIXED | 三章 R0 版次仍写 v0.3（盘上 v0.3.1；R0-DEC 01…23） | 0026 V-34 | synthesis/qa/r2-early-review-0026.md:66; 00章 L3/5（v0.3.1）; 27章 L3 |
| R2I-0178 | P2 | 索引 | 00章 | FIXED | 00:112 引用 `C-02/SAVE-04` 前缀错（应 C-03）；〔R0:R0-DEC-xx〕语法不合规范 | 0026 V-35 | synthesis/qa/r2-early-review-0026.md:67; 00章 L32 摘要 |
| R2I-0179 | P2 | 索引 | 27章 | FIXED | 27 版次/计数滞后（M-01…M-09、58 项→60 项、R0-DEC-01…21→23、字数、§7.2 清单） | 0026 V-37; 0026 N-23 | synthesis/qa/r2-early-review-0026.md:69; 27章 L3 |
| R2I-0180 | P2 | 接口 | 26章 | FIXED | 26 Diverge 结构含 field/expected/actual，与 12 §10.3 `.wbd` 字段（a_hash/b_hash）不符 | 0026 X-35 | synthesis/qa/r2-early-review-0026.md:34；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0181 | P2 | 接口 | 26章 | FIXED | 26 CLI 名称/选项（bench-gen、--elem/--weather/--save、--size 可选）未见于 13 §8 / 14 §10.1 | 0026 X-36 | synthesis/qa/r2-early-review-0026.md:35; 26章 L274/279（已注明）；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0182 | P2 | 索引 | 00章 | FIXED | 00 §2.1 写 StoryPattern（22 为 StoryPatternDef） | 0026 X-38 | synthesis/qa/r2-early-review-0026.md:37; 00章 L121 |
| R2I-0183 | P2 | 接口 | 00章 | FIXED | 00:109 Layer 枚举顺序与定义处错（应 wb_core/02 §3.2，09 只引用） | 0026 X-39 | synthesis/qa/r2-early-review-0026.md:38; 00章 L71/111 |
| R2I-0184 | P2 | 契约 | 主进程/12章 | FIXED | DetL1 是否含 rule_hash：00 独写 data_hash/rule_hash，12/14/16/R0 GATE-03 只写 data_hash | 0026 X-40 | synthesis/qa/r2-early-review-0026.md:39; 00章 L32（已去 rule_hash） |
| R2I-0185 | P2 | 测试 | 14/26章 | FIXED | 26 未登记 16 T-MILE-09、09 P-25…P-27、14 DA-16…DA-20 | 0026 X-41 | synthesis/qa/r2-early-review-0026.md:40；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0186 | P2 | 测试 | 26章 | FIXED | 26 §5 “缩放 3.5/14 不在滞回区间”陈述有误（落在滞回带 [3.2,4.0]/[12.8,16.0]，须 set_lod_tier 固定） | 0026 X-43 | synthesis/qa/r2-early-review-0026.md:42; 26章 L77 相关 |
| R2I-0187 | P2 | 内容 | 21章 | OPEN | 灾害类别计数 9 类 vs 10 类（21 §0 写 10 类 FSM，§4/M-21-04 写 9 类） | 0026 X-45 | synthesis/qa/r2-early-review-0026.md:44 |
| R2I-0188 | P2 | 索引 | 26章 | FIXED | 26 主文件 anchors=0/0（锚点全在 FN），建议补 3–5 条路径锚点 | 0026 N-24 | synthesis/qa/r2-early-review-0026.md:78；R2 残差复核（fix-r2-residuals-log.md）|
| R2I-0189 | P2 | 流程 | 主进程/13章 | FIXED | 13 版本号不一（盘上 v0.4、CH-13 §7 记 v0.5、27 称 v0.5；O-00-03） | 0026 N-27 | synthesis/qa/r2-early-review-0026.md:81; 13章 L3; 27章 L1128 |
| R2I-0190 | P2 | 接口 | vol-01 | OPEN | 01:365 OrderKey.priority: i16（R0 ID-04 为 u16） | volumes-final-signoff F-09; volumes-review-round2 R2-08 | synthesis/qa/volumes-final-signoff.md:111 |
| R2I-0191 | P2 | 索引 | vol-01 | OPEN | 01:432/434 `〔R0:TYPE-14〕` 缺 C-03/ 前缀；01:9/266 占位写法 | volumes-final-signoff F-10; volumes-review-round2 R2-08 | synthesis/qa/volumes-final-signoff.md:112 |
| R2I-0192 | P2 | 内容 | vol-01/02/03 | OPEN | 01:1076、02:929、03:894 未并注 M-01 门槛（40→≥120→300–500；规则 20k–50k） | volumes-final-signoff F-11; volumes-final-signoff F-25; volumes-review-round2 R2-09 | synthesis/qa/volumes-final-signoff.md:113,127 |
| R2I-0193 | P2 | 索引 | vol-02 | OPEN | 02:695 `STAGE-2B` 非 R0 行号（应 C-04/STG-2B） | volumes-final-signoff F-12; volumes-review-round2 R2-05 | synthesis/qa/volumes-final-signoff.md:114 |
| R2I-0194 | P2 | 索引 | vol-02/03 | OPEN | 02:26/1010、03 共 12 处 `〔R0-DEC-…〕` 缺 `R0:` 前缀 | volumes-final-signoff F-13; volumes-review-round2 R2-11 | synthesis/qa/volumes-final-signoff.md:115 |
| R2I-0195 | P2 | 索引 | vol-04 | OPEN | 04:137/289/296/1207/1325/1326、附录:296/323 在 〔R0:…〕 括号内混入 F-06/F-07 | volumes-final-signoff F-14; volumes-review-round2 R2-10 | synthesis/qa/volumes-final-signoff.md:116 |
| R2I-0196 | P2 | 数字 | vol-04 | OPEN | 04 附录:333 标题“合计约 100 条”，实际 155 条 | volumes-final-signoff F-15; volumes-review-round2 R2-10 | synthesis/qa/volumes-final-signoff.md:117 |
| R2I-0197 | P2 | 内容 | vol-04 | OPEN | 04:637 “抽象乡民的迁徙”与统一口径（默认档统计群体/仅压力档抽象人口）不一致 | volumes-final-signoff F-16 | synthesis/qa/volumes-final-signoff.md:118 |
| R2I-0198 | P2 | 索引 | vol-02/03/04/06/07 | OPEN | 旧版本引用：R0 v0.2、PB v1.0、ledger v1.1（盘上 v0.3.1/v1.1/v1.2） | volumes-final-signoff F-17; volumes-final-signoff F-18 | synthesis/qa/volumes-final-signoff.md:119-120 |
| R2I-0199 | P2 | 索引 | vol-05 | OPEN | 05:5/918/922/1085 版本标签仍写 R0 v0.3（盘上 v0.3.1） | volumes-final-signoff F-19 | synthesis/qa/volumes-final-signoff.md:121 |
| R2I-0200 | P2 | 契约 | vol-02/06 | OPEN | 02:853、06:205/211/215 HASH 50 tick 表述未区分 StateHash（50 tick）/world_hash（400 tick/HashCadence） | volumes-final-signoff F-20 | synthesis/qa/volumes-final-signoff.md:122 |

> 其余 59 条见 `R2_ISSUES_REGISTRY.json`。

## 10. E 组（E2-01…E2-28）修复状态（fix-r2-e，2026-12-18）

> 来源：`synthesis/qa/r2-group-e-impl-readiness.md`（r2-group-e 报告 2026-12-17T12:48Z 快照，此前未入本台账）；处理日志 `synthesis/qa/fix-r2-e-log.md`。统计：P0 2 CLOSED；P1 11 FIXED / 4 CLOSED / 1 SKIPPED；P2 5 FIXED / 1 CLOSED / 4 SKIPPED。

| 编号 | 级 | 状态 | 处理摘要 | 证据 |
|---|---|---|---|---|
| E2-01 | P0 | CLOSED | M-14 裁决生效（blake3 单源 wb_core::blake3；纯类型 wb_api；实现 wb_world::hash；wb_save 只引用）；12 §8/§10.2、27 §3 M-14 行已对齐 | 12:4,468,503,506,518,519; 27:621; CH-12:102; CH-27:134 |
| E2-02 | P0 | CLOSED | 18C/HeatSources/PendingBridge/FieldBlockRec/chunks_state 由 M-13/R0 v0.3.2 闭合；2b 预算由 M-14 ④ + R-1 裁决（fix-r2-c 落文）；ElemKind/ElemId 命名在 19 §2.4 调和（O-19-04） | 19:1223,1226,1227; CH-19:109; R0 v0.3.2 SAVE-18/10 |
| E2-03 | P1 | FIXED | 16 §1.6 重写为 2026-12-18T13:37Z 观测（game main 390dd67）：六行现状/在飞/缺口 + 覆盖列 + 观测标签 + 结论；O-16-03 关闭 | 16:87-102,881; CH-16:122 |
| E2-04 | P1 | FIXED | impl_tasks.csv 9 列规范表；补 11 个缺失任务行；刷新 i1-wbhash/i2-wbmod/i6-poli/i6-eco/i6-wx/i6-content 状态；总 38 行 | workspace/state/impl_tasks.csv:1-39 |
| E2-05 | P1 | FIXED | 16 §1.6 增「覆盖 M/C/A/V」列 + 观测 tag 清单（impl-i0/…/impl-i6-story-v1）；里程碑汇总 tag impl-i1/i3/i4/i6 尚未打 → 主进程 | 16:91-102 |
| E2-06 | P1 | FIXED | IMPLEMENTATION_PHASE_PLAN §四 登记 i0-verify-entry + M0 出口差异；16 §1.6 注明 M0 缺口（实现待派发） | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:92 |
| E2-07 | P1 | FIXED | §四 登记 i3-m5-custody-jobs；16 §1.6 I3 行标注 M5 无任务（待主进程派发） | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:97 |
| E2-08 | P1 | FIXED | i1-wbedit 已合入（d422a0c，tag impl-i1-wbedit-v1）；§四 登记 i3-m2-climate；16 §1.6 标注 | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:96 |
| E2-09 | P1 | FIXED | §四 登记 i4-simdriver-replay；16 §1.6 标注 wb_headless 仅 scenario/bench+ToyDriver；feat/i6-realdriver 85b060b 在飞 | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:98 |
| E2-10 | P1 | CLOSED | R-2 裁决（BUD-GEN 1024² 1T≤550 ms / 8T≤250 ms、rehydro ≤250 ms；fix-r2-c 落 03/13）；content_hash 切 wb_core::blake3 入 i1-hash-unify | master-rulings-r2-perf.md R-2; IMPLEMENTATION_PHASE_PLAN.md:34-48 |
| E2-11 | P1 | CLOSED | R-1 裁决（ENV-02 1024² 8k–12k/tick；粗格 ~6k 或 ENV-04 0.25–0.30 ms；STG-2B 不变）+ M-14 ④；19 §15 #1 已更新；Snow/Ash 核对无冲突 | 19:1223,288,732-733 |
| E2-12 | P1 | CLOSED | R-5 裁决（PATH-01：ASTAR_SHORT_BUDGET 512、PATH_EXPANSIONS_PER_TICK=2048、PATH_SLICES_PER_TICK=32、FLOW 4096=1 片/tick；fix-r2-c 落 09/13） | master-rulings-r2-perf.md R-5 |
| E2-13 | P1 | CLOSED | 5 分支均修复：i3-wbai→merged a74f142；i6-life→e557e4f；i3-wbnarrative→ec15ce0；i5-wbrender→4122a55；i6-poli 复验通过（impl-review-i6-poli-fix.md）待合 | game git; impl-review-i6-poli-fix.md |
| E2-14 | P1 | FIXED | 审校已补（i6-eco/i6-audio/i6-story/i6-wx/i3-wbnet/i1-wbblake3/i1-wbedit）；i6-content/content-batch2 待审；§四 登记 i2-wbdata-cli 与 batch2 审校 | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:94,100 |
| E2-15 | P1 | FIXED | §四 登记 i6-art-pipeline；feat/i5-atlas 6661e8a 在飞（未审）；16 §1.6 标注美术工具链无任务 | IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:99 |
| E2-16 | P1 | FIXED | 并发口径统一 D34/D41（37 槽位/主进程自限 34）：00 §6.3+D-00-09+M-00-08+C-27、16 §1.5(4)+C-27+M-16-04+O-16-12、AGENTS.md:49、CLAUDE.md:16；双仓地址已由 M-13/R2I-0172 修复 | 00:318-319,599,624,642; 16:85,845,858,890; AGENTS.md:49; CLAUDE.md:16; CH-00:119; CH-16:122 |
| E2-17 | P1 | SKIPPED | 原因：game 仓 CI（仅 fmt/clippy/test/deps+nextest 非阻断 = 2/10）非文档子进程范围；已在 IMPLEMENTATION_PHASE_PLAN §四 登记「CI 阶段 3–10 接入」 | IMPLEMENTATION_PHASE_PLAN.md:34-48 |
| E2-18 | P1 | FIXED | EV-P36–P87 已登记（evidence-ledger v1.3）；O-19-05/06 关闭（M-13/R0 v0.3.2）；O-19-01→R-1；O-19-04 文档侧调和；19 §15 #1/#4/#5/#11 更新；O-21-* 余项归 owner/R0 v0.4 | 19:1223,1226,1227,1233; evp-registration-log.md |
| E2-19 | P2 | SKIPPED | 原因：20/21/22/23 缺独立「接口契约」节，各章已有散见接口节（21 §8、22 §8、23 §2/§5/§6）；补总表需章节结构级重构，超出精确小修范围，交各章 owner R2 收口 |  |
| E2-20 | P2 | FIXED | 20 §2 新增「实现占位与替换计划」块：5 占位 schema + blake3 直依赖/常量占位 + CLI 缺（wb_data 已合入 5e37b6e）；替换待 i1-hash-unify/i2-wbdata-cli | 20:108; CH-20:111 |
| E2-21 | P2 | FIXED | 同上（占位/偏差在 20 章可见）；02 登记簿补登待 02 owner | 20:108; CH-20:111 |
| E2-22 | P2 | SKIPPED | 原因：实现侧残留（运行时表接 step、阈值滞回、bench 60 tick 内存口径）；预算随 E2-11/R-1，其余归 i1-wbelem 后续优化任务 |  |
| E2-23 | P2 | CLOSED | M-13/R0 v0.3.2 已登记 ElemChunkRec/FieldBlockRec/BridgeRec + HeatSources→18C、elem_backlog_cursor/coarse_backlog；12/19 核对一致 | 12:340,360,519; R0 SAVE-18C/10; 19 §10.2 |
| E2-24 | P2 | SKIPPED | 原因：wb_headless 实现侧残留（--batch/--dual、FirstDivergence 字段数、未注册断言 ID、--ticks 上限、build.target）；随 E2-09 i4-simdriver-replay |  |
| E2-25 | P2 | FIXED | COLLAB_WORKFLOW §二 step 4 增「worktree 卫生（E2-25）」规则（合并即 remove+branch -d；WIP 24h 回收；审校锁定 commit）；实际清理归主进程 | COLLAB_WORKFLOW.md:23 |
| E2-26 | P2 | SKIPPED | 原因：license 占位待主进程裁、LICENSE/.gitattributes 属 game 仓；repository 已改 new-worldbox-game（提交 390dd67）；已列入 i0-verify-entry | game/Cargo.toml:35; IMPLEMENTATION_PHASE_PLAN.md:34-48 |
| E2-27 | P2 | FIXED | 10 §10.2 美术阶段 M0–M6 → ART-P0…ART-P6（与 25 §9.4/16 A1–A3 对齐，X-26）；14/26 T-MILE-01…09 与 M-<NN>-xx 规范已核对一致 | 10:1062-1072; CH-10:135 |
| E2-28 | P2 | FIXED | 12 §10.2 新增「预发布说明」（NWRP_VERSION 仍 1 但头含 hash_cadence 5 B；正式冻结前升版本号/注记；state_hash_light 回退/max_tick_gap/OnCommand 归 i4-wbsave 复核） | 12:602; CH-12:102 |

---

## 11. A 组（A2-01…A2-30）修复状态（fix-r2-a，2026-12-18）

> 报告：`synthesis/qa/r2-group-a-contracts.md`（§9 修复清单）；口径：`CONTRACTS-R0.md` v0.3.1 + 已应用的 v0.3.2 errata；本组未改 R0 本体。统计：P0 3/3 FIXED；P1 19（FIXED 14 / PARTIAL 2 / CLOSED 1 / DEFERRED 2）；P2 8（FIXED 6 / DEFERRED 2）。

| ID | 级 | 状态 | 改动摘要 | 证据（文件:行） |
|---|---|---|---|---|
| A2-01 | P0 | FIXED | 20/22/25 共 9 处伪引用 TYPE-59 → 02 类型登记簿行 59；R0 v0.4 建议补 TYPE-36（D-A1） | 20:100,133,207,356,1109,1185; 22:1322; 25:232,1025 |
| A2-02 | P0 | FIXED | 12/04（+03）改 16B ecology_state、18B Burns、18D resources/gen_meta（R0 v0.3.1 T-03/T-12） | 12:338,340,348,492,737; 04:1317,1341; 03:896,1239-1240 |
| A2-03 | P0 | FIXED | 13 BlockPresence 96→768 B/chunk（1024² 768 KiB、2048² 3 MiB；T-02） | 13:89,488 |
| A2-04 | P1 | FIXED | 50 tick 比 StateHash；12 §8 落 HashCadence 结构+测试；14/26 同步；O-26-03 关闭 | 12:503-505,617-618,727; 14:404; 26:467,512; 27:1434 |
| A2-05 | P1 | FIXED | 12/02/vol 旧 L1/L2/L3→DetL1–3、LOD0–LOD3 | 12:5,9,46,50-52,57,191,582,659,697,714,756,769; 02:380,403-409,694,697,819; vol06:61; vol02:877 |
| A2-06 | P1 | PARTIAL | 16 §0 增旧 M10–M14 速查表；221 处逐章回填交各章 owner（D-A9） | 16:10-20 |
| A2-07 | P1 | FIXED | 02 Event/EventKind owner→06 §5.1；HistoryEvent/EventCategory→22 | 02:287,397 |
| A2-08 | P1 | FIXED | 02:228 Item 副本删除→引用 07 §1.1 | 02:228 |
| A2-09 | P1 | FIXED | 16 五处旧 V5/V6→旧 V5（→V2）/旧 V6（→V4） | 16:268,360,421,508,529 |
| A2-10 | P1 | FIXED | M25-*→M-25-*；MUST-<NN>-xx→M-<NN>-xx（118 处）；T-MILE 01…09 | 14:71,74; 25 全文; 26:117,121,238,260,426; 00/06/09/13/15/16/18/20 MUST 行; 27:358,514,958,1570 |
| A2-11 | P1 | FIXED | 统一为 HazardKind 14 判别值（12 可生成+Blight 预留+Wildfire 仅 Cue；10 个 FSM 步进分支） | 21:5,1199,1202,1263; 16:43,65,425,434,439,588,593; 27:1223; 26:123; 00:277,295 |
| A2-12 | P1 | CLOSED | R0 v0.3.2 已改 Wake owner=07（apply-master-rulings-r2）；章内一致 | R0:575,847,901; 07:61; 02:311 |
| A2-13 | P1 | DEFERRED | NarrativeLog 侧车写 SAVE-21 需 R0 v0.4（D-A5/D-B5） | 24:496,665,952; R0:617 |
| A2-14 | P1 | DEFERRED | 预算残留待 R0 v0.4（D-A6）；09 D-09-14 措辞已澄清 | 09:1176; 13:161,939-940; 20:1034,1203; 26:513; 00:653 |
| A2-15 | P1 | PARTIAL | GroupAgent owner=06；OrderKey 去重；FreqSpec sym/enabled；night_sight[0,2]；O-21-02/O-20-09 关闭；FaithState/FaithWorld 待裁（D-B2） | 02:172,256,317; 06:653,795; 20:138,338,1208; 21:1296; 22:401-403; 27:1397,1400,1405,1411 |
| A2-16 | P1 | FIXED | 10 章 20 处转 〔R0:…〕；10:19 TYPE-01/02/03 并入括号 | 10:19 及全章 |
| A2-17 | P1 | FIXED | 03 注 156 B 名义/168 B 实际+size_of 断言；Chunk.owner→Chunk.hot.owner；11:353 偏移 12–15；02 156 B 待 R0 v0.4 | 03:271,899; 00:118; 08 全章; 11:289,353; 16:255; 22:1283; 02:209,260 |
| A2-18 | P1 | FIXED | 09 PathReq→PathRequest | 09:729,736,742 |
| A2-19 | P1 | FIXED | 03 ChunkMode→SimMode | 03:108,889 |
| A2-20 | P1 | FIXED | 00:114 已为 C-03/SAVE-04；01:139、15:43 C-02/TIME-01→C-04/TIME-01 | 00:114; 01:139; 15:43 |
| A2-21 | P1 | FIXED | lapse_c_per_m worldgen.ron→climate.ron（T-11） | 03:605,615; 04:148,164; vol02:461,473 |
| A2-22 | P1 | FIXED | vol06 save 表同步 v0.3.1/v0.3.2（SAVE-10/16/18/21、SAVE-08 owner 06/22） | vol06:274,280,282,285 |
| A2-23 | P2 | FIXED | 卷册错前缀修正（vol01/03/05）+ vol05 SimMode 对齐 | vol01:166,167; vol03:512,919; vol05:463 |
| A2-24 | P2 | FIXED | 12:134 stream_ctr 标注为局部 helper（不入档、R0 v0.4 候选） | 12:134-136,703,720; 27:834 |
| A2-25 | P2 | FIXED | 23:599 过时措辞更新；02 行 57 补 OverlayOp；R0 行待 v0.4 | 23:599; 02:305 |
| A2-26 | P2 | DEFERRED | Receipt 同名待主进程裁（D-A4） | 07:55; 02:233; 27:314 |
| A2-27 | P2 | FIXED | 20:356/25:232 已注明样例 art 为旧最小 seed | 20:356; 25:232 |
| A2-28 | P2 | FIXED | 06 MemorySlots 去重；04 rev u32→u64；02 Command 副本改引用；23 CommandKind 注权威在 12 §5.3 | 06:653; 04:77-78; 02:172,393-400; 23:166-171 |
| A2-29 | P2 | FIXED | 20:138 night_sight 0..=2；20:338 eye_height 5.0→4.0；O-20-09 关闭 | 20:138,338,1208; 27:1397 |
| A2-30 | P2 | DEFERRED | R0 编辑项属 R0 owner/v0.4；v0.3.2 已应用部分（Wake/SAVE-18C/StageSeeds/FD-73/HeatSources） | R0:575,847,901 |


## C 组（R2 全量审校 C 组 · 性能/确定性/内存/预算）修复状态 — `fix-r2-c`（2026-12-18）

> 来源：`synthesis/qa/r2-group-c-perf.md`（C-01…C-24）与主进程裁决 `synthesis/qa/master-rulings-r2-perf.md`（R-1…R-9）。全量 JSON 字段：`c_group_fix_r2_c`；详细日志：`synthesis/qa/fix-r2-c-log.md`。**计数：24 条 = FIXED 23 + CLOSED 1 + SKIPPED 0（P0 4 / P1 11 / P2 9）**，全部闭合。

| 编号 | 级 | 状态 | owner | 问题 | 修复落点 |
|---|---|---|---|---|---|
| C-01 | P0 | FIXED | 13/PB | BlockPresence 96 B/chunk→768 B/chunk（13:89 已由并行修订）；PB §3.1:227 96 B/chunk→768 B/chunk（768 KiB@1024²、2048² 3 MiB、CSR 6 层 starts 384 KiB）；13 §1.5 补 PB-06 索引层 +0.75 MiB 注 | 13-性能工程与基准.md §1.5；PERF_BUDGET.md:227 |
| C-02 | P0 | FIXED | 03 | 03 吸收 worldgen-bench（EV-P61–P64）：§3.1.1 实测表（1024² 1T 526.6/8T 234.3 ms、512² 128.8/60.4、2048² 2160.4/941.3；rehydro 244 ms 4–6×；19 B/格；G1–G12 处置表）+ R-2 新预算（1T ≤550/8T ≤250、rehydro ≤250 ms）；删除 [待实测 GAP-P16] 旧标；D-03-15/Q-03-19 | 03-世界生成与地形.md §1.1/§2.5/§3.1.1/§5.1/§7.5/§11.4/§12 |
| C-03 | P0 | FIXED | 04/13 | 04 §12.4 + 13 §2.6 吸收 ecosystem-bench（EV-P82–P84：1024² 外推 1.8–2.5 ms/tick 超 STG-7 6–8×、慢层 ≈18–19 ms、NPP ≈2.4 ms）；R-3 独立子预算 ECOLOGY ≤0.35 / VEG(+GRAZE) ≤0.25 / CLIMATE/NPP ≤0.30（合计 0.9–1.0 ms）+ 慢层 8 片×~0.6 ms + NPP 2.5–3 ms/季 + LOD 4→10/20 tick | 04-气候与生态.md §8.3/§12.4；13-性能工程与基准.md §2.1/§2.6 |
| C-04 | P0 | FIXED | 10 | 10 §3.4 R1 片段 52 B → render-ext `WbInstance` 48 B（pos/size/uv/palette/page/flags@38/key，`size_of==48`/offset 断言；flags 不得别名 sort_key；单批 4096 拆批） | 10-渲染与像素美术.md §3.4 |
| C-05 | P1 | FIXED | 13 | 13 §7：过绘分档 low/medium ≤2.5×/high 仅桌面独显 ≤10×、20k 仅压测、起步可见 ≤5,000；新增 render-ext 实测表（EV-P74–P78）；B1–B12 按 X-RA §9.4、新 pass B13/B14/B15、位图字体 B16；集显 [未能验证] | 13-性能工程与基准.md §7 |
| C-06 | P1 | FIXED | 11 | 11 删除「B9 未跑；results/ 为空」；UI ≤1 ms/字体图集 ≤4 张注 B9/B16 原型 0.426 ms PASS（ASCII 位图字体，EV-P76）；真实 CJK 待测；M-11-16/§14 状态 [原型通过·未迁移] | 11-UI与图标设计规范.md §2/§14 |
| C-07 | P1 | FIXED | 13 | 13 §3.3 增全原型索引表（EV-P01–P16/P17–24/25–28/29–32/33–35/36–87 分原型）；「EV-P29+」→「EV-P88+」；头部 PB 版本 v1.0→v1.2；§13.3 清单补齐 | 13-性能工程与基准.md 头 §3.3 §8.6 §13.3 |
| C-08 | P1 | FIXED | 09/13/19/21/26/00/27 | EV-P 占位替换（按 ledger v1.3 映射）：09 EV 待登记×44→EV-P36–P40；19 ×12→EV-P41–P45；13 ×9→EV-P36–P40/P41–P45；21 ×1→EV-P43；26 ×18→EV-P36–P87；27 ×3→EV-P41–P45/P56–P60；00 ×2→EV-P01–P87/EV-P88+；15 规则文字注 EV-P88+；13 §3.3 索引表；27/17/00 索引补齐 EV-P36–P87 | 09/13/15/17/19/21/26/27/00 各章 |
| C-09 | P1 | FIXED | 05/06/07/13 | ai-bench（EV-P50–P55）落地：05 §9.3.1、06 §4.5/§7.6、07 §12、13 §2.7；4u 子项配额 效用 ≤0.06 + 规则 ≤0.08 + JobClaim ≤0.16 ms；4096 条规则 ≤~1600 查询/tick | 05 §9.3.1；06 §4.5/§7.6；07 §12；13 §2.2/§2.7 |
| C-10 | P1 | FIXED | 23 | 23 吸收 net-loopback（EV-P68–P70）：RTO/D 耦合（RTO > 2×(L+J)、D ≥ k×RTO+L+J、D ≥ 单向延迟+抖动）；§7.3 赋指令 tick 广播（非 commit_tick==host.tick）；I-NET-7 改 `<` / snap.tick=T+1；快照 8.3–13.7 s 冲突；快照 lane 按字节预算/帧（R-9②）；NET-01 重连 20–30 s 一阶段 / <10 s 优化 | 23-多人联机与Mod架构.md §2.0/§2.4/§2.5/§7.3/§12 |
| C-11 | P1 | CLOSED | 12 | 12:348 owner 登记已含 R0 v0.3.1 T-03 `ecology_state` 16B 与 T-12 18D `resources`/`gen_meta`（盘上已由并行修订同步；本任务核对通过，无“未单列/16E”残留） | 12-确定性存档与重放.md §6.2/§6.3 |
| C-12 | P1 | FIXED | 13 | 02/12 已统一 DetL1–3（旧称 L1/L2/L3 仅别名）；13 §13.2 GATE-03 行「L1 确定性」→「确定性 DetL1（50 tick StateHash / 400 tick 或命令驱动 world_hash）」 | 13-性能工程与基准.md §13.2；02 §5.1；12 §1.1 |
| C-13 | P1 | FIXED | 13/09 | 13 §2.5/§6.3 流场「4096 pops/片×4 片/tick」→ 默认 1 片/tick=13 片/≈13 tick（4 片/tick≈1.94 ms 超峰值 0.50 不采用）；09 默认 1 片/tick 一致 | 13 §2.5/§6.3；09 §1.2 |
| C-14 | P1 | FIXED | 10 | 10 §9.4 增 render-ext 实测表（B5/B8/B13/B14/B16/B10/U24，EV-P74–P78）；WARP 381/410 ms 不达标单列、集显 [未能验证]；Q10-03/Q10-04/Q10-06/Q10-07 更新/关闭；B8 选型 640×360 主/480×270 回退 | 10-渲染与像素美术.md §9.4/§14 |
| C-15 | P1 | FIXED | R0 | CONTRACTS-R0.md 新增 §8.2 R2 C 组候选增量（V04-R1…V04-R9，主进程已裁决·待 v0.4 发布，不改 v0.3.2 冻结行/版本号）：GATE-03 改 50 tick StateHash / 400 tick 或命令驱动 world_hash；GATE-12 B 编号冻结（B13/B14/B15/B16 映射）；DetL；stream_ctr；768 B；流场 1 片；过绘分档；18B/18D | CONTRACTS-R0.md §8.2 |
| C-16 | P2 | FIXED | 13/06 | 13 §4.3 补实现注意（Q12 pop_acc 余量、Q32 LUT、n=1 逐位相等、catch_up 161.6/1078.3 µs、折叠 2.8–4.6×、迟滞 2/4/8、Group=64 B）；§4.4 补观察一致性实测；06 §7.6 补 Background 20k/200k 14.9/194.1 µs、Periphery 200k 1.49 ms 不可行 | 13 §4.3/§4.4；06 §7.6 |
| C-17 | P2 | FIXED | 13 | 13 §2.1 STG-2B/4U/7 行补「实测警示见 §2.4/§2.7/§2.6」与 R-1/R-4/R-3 裁决口径 | 13-性能工程与基准.md §2.1 |
| C-18 | P2 | FIXED | 13/06/07 | 13 §2.2 子预算落点加「各章份额以本章 §2.2 归口为准，非第二来源」；06 §4.5 注 0.10 ms 为 SCCycle 份额；07 §12 同注 | 13 §2.2；06 §4.5；07 §12 |
| C-19 | P2 | FIXED | 04 | 04 §1.1 WEATHER 子帽 ≤0.13 ms 注「错相后 P95/摊销口径」+ 实测 P95 0.135 ms（103–104%，均值 0.013、集中 ≈1.3 ms，EV-P43） | 04-气候与生态.md §1.1 |
| C-20 | P2 | FIXED | 16 | 16 路线图 I5 已合入（盘上并行修订）；R0 版本改 v0.3.2；O-16-14 注 R0 v0.4 候选 V04-R7①（GATE-03 cadence） | 16-里程碑路线图.md 引用表/O-16-14 |
| C-21 | P2 | FIXED | 09 | 09 长距采样数 275.8 µs/2.24 ms → 277.5 µs/2.31 ms（原型表值，C-21 统一） | 09-寻路与空间索引.md §10 |
| C-22 | P2 | FIXED | 13/26 | 13 §8.1 参数表登记 --elem/--weather/--save 专项开关；26 PF-05/06/10 注已登记；PF-18→PF-17；O-26-07 关闭；26 原型清单 13 批 EV-P36–P87 | 13 §8.1；26 §4.1/§4.2 |
| C-23 | P2 | FIXED | R0/12 | stream_ctr 登记入 R0 v0.4 候选（§8.2 V04-R7⑤）；12:135 注「已登记 R0 v0.4 候选（R-7⑤/C-23）」 | CONTRACTS-R0.md §8.2；12 §3 |
| C-24 | P2 | FIXED | 10/11/12/13/19 | 版本头：10 v0.3、11 v0.4、12 v0.3、13 修订注 C 组、19 v0.2（R0 v0.3.2）；10 全章 CONTRACTS-R0 裸写→〔R0:C-0x/…〕21 处（≥6 关键处） | 10/11/12/13/19 头部；10 全文 |


## D 组（R2 全量审校 D 组 · 内容/美术/音频/可测试性/游戏性）修复状态 — `fix-r2-d`（2026-12-18）

> 来源：`synthesis/qa/r2-group-d-content-art-audio.md`（D-C01…D-T07；P1×13 + P2×14 = 27 条；共享 P0 D-A01=C-04 由 `fix-r2-c` 负责不重复）。全量 JSON 字段：`d_group_fix_r2_d`；详细日志：`synthesis/qa/fix-r2-d-log.md`。**计数：27 条 = FIXED 27（P1 13 + P2 14）+ SKIPPED 0。**

| 编号 | 级 | 状态 | owner | 问题与修复摘要 | 修复落点 |
|---|---|---|---|---|---|
| D-C01 | P1 | FIXED | 20/21 | 20 §6.5 增「扩展 id 登记」(`dragonkin` K 类扩展物种、`colossus` H 类扩展神话)+ 21:131 改「已登记」并删 R1 进行中；O-LORE-04 关闭 | 20-内容数据大全-生物图鉴与交互规则.md §6.5 (L744)；21-天气灾害与神话神力.md:131 |
| D-C02 | P1 | FIXED | 20/LORE | 20 §6.5 增「种族 ↔ 物种映射表」（12 LORE 种族 ↔ 20 K 类 12 物种 + human 文化 + dragonkin 扩展；dark_elf/halfling/ratfolk/minotaur 裁决）；LORE §3 头注互引 | 20-内容数据大全-生物图鉴与交互规则.md §6.5 (L751)；CONTENT_WORLD_LORE.md §3 头 |
| D-C03 | P1 | FIXED | 04/20 | 04 §1.3/§9 补 `_lineage.ron` 权威 + 与 `SpeciesPrototype.evolve_from` 双向校验（M-04 Q-20-3/INV-C06）；04:1045/1056 模板根改 `template:canid_base` (300)；20 §7.3 交叉注 | 04-气候与生态.md §1.3/§9/§10.3；20 §7.3 |
| D-C06 | P1 | FIXED | 08/22/27 | 08 §9.3 `ChronicleEntry` 增 `calendar/faith/deity/era` 4 字段 + `ChronKind` 扩展（对齐 22 §3.2）+ `world_hash` 覆盖说明 + Story Sifting 改引 22；O-22-04 关闭；27 T228 更新 | 08-文明经济与政权.md §9.3 (L1023)；22-宏观历史与涌现叙事.md O-22-04；27 T228 |
| D-A03 | P1 | FIXED | 25/20 | 25 §2.3 增 `PartRef{slot,id,offset}`/`ArtDef{...hit_body:Vec<HitRect>}`/`HitRect` 1/16 格定点；§2.2/§8.1 增 4 神话/神祇模板白名单（`mythic_dragon/aquatic/bird/divine`）；species_art.ron 样例 parts 改部件 id `wolf_tail`；20 三份样板 parts/hit_body 同步 | 25-美术素材规格与像素动画管线.md §2.3/§2.2/§8.1；20-内容数据大全-生物图鉴与交互规则.md L266/310/353/358 |
| D-A04 | P1 | FIXED | 10/13/25/26/16/11/14 | 10/13/11/16 已由 C 组等回填 EV-P74–78；本任务补 25 §13.4 引 EV-P71–73/74–78、26 §1.6/§4.2 增 artqa-pipeline/render-ext 量级行与 §5 容差分档、16 M9 风险删「results 为空」、25 GAP-14 Q1–Q17 | 25 §13.4；26 §1.6/§4.2/§5；16:333；14 §1.4 |
| D-U01 | P1 | FIXED | AUDIO_PLAN | AUDIO_PLAN v1.1 吸收 AA-01（Sonniss 等条件白名单）/AA-02（CC-BY 3.0-only 不入白名单）/AA-04（settings_loader `file`→`asset`、kira 0.12.6/cpal 0.18.2）/AA-05（OGG 一律 Vorbis，AUD-T03 增 `codec_name=="vorbis"`）/AA-09（黑/灰名单） | synthesis/blueprint/AUDIO_PLAN.md §1.3/§1.6/§6.1/§6.2/§7.1 |
| D-U02 | P1 | FIXED | 10/11/25/26/14/27 | 10:348 扩音频段引 AUDIO_PLAN/25 §15/AUD-T；11 §7.3 增音频接口段；25 新增 §15 音频素材规格附录；26 §2.1/§2.2/§3.4 与 14 §1.3 登记 `AUD-T01…AUD-T24`；27 O-27-08 关闭（25 附录+24 项 AUD-T） | 10:348；11:715；25 §15；26 §2.1/§2.2/§3.4/§14；14 §1.3；27 O-27-08 |
| D-U03 | P1 | FIXED | 27/17/00 | 27 §6 LN/AA 行更正为两行（`ext-research-llm-narrative-local.md` LN-01…22 / `ext-research-audio-assets.md` AA-01…24）；17 §2.4/§3 索引补 audio-assets/llm-narrative-local/multiscale/bevy-ui-stack；00 §3.2/§13 补索引 ONB/AUDIO_PLAN/ext | 27 §6 (L1271)；17 §2.4/§3.3；00 §3.2/§13 |
| D-T01 | P1 | FIXED | 11/16/26/14 | 11 §7.3 增 `P/I/T/F2`（29 动作 30 键位）+ §5.4.2 `icon_power_cancel_hazard`；16 M9 卡增首小时/教学（ONB-01…12、ONB-T01…22）交付与验收；26 §1.1 `wb_app --play onboarding_full.ron`、§1.4 场景、§2.1/§2.2/§3.4 登记 ONB-T；14 §1.3/§10.4 同步；ONB §9 22 条全 [未运行] | 11 §5.4.2/§7.3；16 §2.1 M9 (L337/343)；26 §1.1/§1.4/§2.1/§2.2/§3.4；14 §1.3/§10.4 |
| D-T02 | P1 | FIXED | 14 | 14 §1.3 命名空间表与 26 对齐：P-01…27/DA-01…28/CN-01…14/AR-01…23/T-MILE-01…09 已补（residuals），本任务补 `ONB-T01…22`/`AUD-T01…24`/`ART-T01…T27`/`artqa Q1–Q17`/`T-14-SHOT-01…07`；14 §14.4 族表与 §9.1 CN-01…14 同步 | 14-测试与验证策略.md §1.3 (L52-75)/§14.4/§9.1 |
| D-T03 | P1 | FIXED | 26/14/00/17/27 | 台账 v1.3 同步：26 §1.6/§4.2/§11/§13.1/§13.3 改 ledger v1.3 + 13 原型 EV-P36–P87、EV-P88+ 预留；14 §1.4/§11.2/§12/§15 O-14-09 改 v1.3；00:209/582、17 §2.4/§3、27 §7.1/§7.2 同步 | 26 §1.6/§4.2/§11/§13；14 §1.4/§11.2/§12/§15；00/17/27 索引 |
| D-T04 | P1 | FIXED | 14/26 | 14 §7.2 并入 render-ext 截图容差分档表（scene+lighting ≤2/0.5%/MAD≤2/maxΔE≤4；含 FX ≤4/2%/MAD≤1/maxΔE≤8；三维目录键；WARP 单列）+ T-14-SHOT-01…07 登记；26 §5 容差同步分档 | 14 §7.2/§14.4；26 §5 (L321) |
| D-C04 | P2 | FIXED | 20/BEST | 20 §7.3 `_lineage.ron` 头注改「11 个 template:* 根（按注释分 9 组）、78 节点=11 模板+67 物种、66 边；bear/whale 无父物种根；其余 134 物种顶端」；BEST §0.1 同步 | 20 §7.3 (L839)；CONTENT_BESTIARY_EXPANDED.md §0.1 |
| D-C05 | P2 | FIXED | BEST | BEST 勘误：新增 41→45（148−4+45=189）；36/60→9 Derived+87 Handwritten（§0.1/§4.3/§12）；§5.1 物种数改 badlands 61/forest 60/mountain 54/swamp 49/grassland 48、最稀 stream 8/ice 9 | CONTENT_BESTIARY_EXPANDED.md §0.1/§4.3/§5.1/§12 |
| D-C07 | P2 | FIXED | LORE | LORE §6.3 标题「十一套」→「十二套语言风格」 | CONTENT_WORLD_LORE.md §6.3 |
| D-C08 | P2 | FIXED | 04/20 | 04 §9 批次注 12 条 `batch1_legacy` + 3 别名（croc/gull/dragon）+「201 正式清单见 20 §6.1」；顶层 CreatureDef ≈150 口径改 201；O-20-08 关闭 | 04-气候与生态.md §9；20 O-20-08 |
| D-C09 | P2 | FIXED | CONTENT_BUILDINGS | CONTENT_BUILDINGS 文末 learn_tick 频率（M-07-2=40 tick）与 Potion（M-07-1 不含）改「已关闭」，余项保留待确认 | CONTENT_BUILDINGS_ITEMS_TECH.md 文末 |
| D-A02 | P2 | FIXED | 25/26 | 25 §6.6 增 Q17（manifest↔files/动画帧数，原型新增硬门）；25 §5.10/§13.4 与 26 §2.1/§2.2/§3.4 `Q1–Q16`→`Q1–Q17`；25 §13.4 引 EV-P71–73 | 25 §6.6 (L691)/§13.4；26 §2.1/§3.4 |
| D-A05 | P2 | FIXED | 25 | 25 Q-25-06 关闭（首版 6 神话+4 神使，其余 M4/C3）；「4 神祇/8 神祇」→「4 神使/8 神使」；§9.2 注首版 10 只/全量 22 两档工时 | 25 §8.2/§8.3/§9.2/§14 Q-25-06 |
| D-A06 | P2 | FIXED | 11 | 11 §5.4 神力图标 52 绘制项（41+E 8 绘制+undo+cursor+nuclear）；§5.4.2 增 `cancel_hazard`；§5.4.2 计数口径与 ONB 51 tooltip+1 nuclear 对账；§12 M-11-07/M-11-12 同步 | 11 §5.4/§5.4.2/§12 |
| D-A07 | P2 | FIXED | 25/26/14 | 25/26/14 `ART-T01…T26`→`ART-T01…T27`；26 §2.1 族表、§2.2 AR 行、§3.4 25 行含 `ART-T27 overview_symbol_contract`；14 §1.3 同步 | 25 全文；26 §2.1/§2.2/§3.4；14 §1.3 |
| D-U04 | P2 | FIXED | 27 | 27 O-27-08「38 项 AUD-T」→「24 项 AUD-T01…T24」并关闭 | 27 §14 O-27-08 |
| D-U05 | P2 | FIXED | AUDIO_PLAN/02/10/26 | 归属措辞统一：数据层 `wb_render::audio` + 真后端 `wb_app::audio::KiraBackend`；AUDIO_PLAN §0.3/§7.1 与 02 CRATE-13、10:348、26 §2.2 注明数据层已测项（T06/07/09/16/22）≠ 整机通过 | AUDIO_PLAN §0.3/§7.1；02:84；10:348；26 §2.2 |
| D-T05 | P2 | FIXED | 26/27 | 26 §1.6/§4.2 与 27 O-26-07/§7.2 的 13 原型清单与台账 v1.3 一致（含 multiscale-pyramid EV-P85–P87；render-ext 5 行 EV-P74–78）；删除「12 批未登记」口径 | 26 §1.6/§4.2/§14；27 §7.2/§8.2 |
| D-T06 | P2 | FIXED | 26 | 26 §4.1 PF-07 `--rules 1000\|5000\|20000` → `1000\|5000\|10000\|20000`（10k=C2 基准抽检档、20k=终验达标线，引 13 O-13-10） | 26 §4.1 PF-07 (L285) |
| D-T07 | P2 | FIXED | 17/14 | 14 §1.4/§12/§15 台账 v1.3 + 18 原型节；17 §2.4/§3 补 render-ext/artqa-pipeline/ecosystem/multiscale 等原型与 ext-research 新稿、CONTRACTS v0.3.1/PB v1.2/ledger v1.3 | 14 §1.4/§12；17 §2.4/§3.3 |
