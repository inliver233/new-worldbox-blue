# R0 契约 v0.3 修订清单（r0-v03-changes）

> 日期：2026-12-17｜修订者：R0 契约 v0.3 子进程｜依据：独立核验 `synthesis/qa/r0-v02-verification.md`（残留 P0×4、P1×10）＋主进程 v0.3 要求＋perf-sync v02 遗留。
> 目标：`synthesis/blueprint/CONTRACTS-R0.md`（v0.2 → **v0.3**，最小修订；数字/编号不回退：1024² 常规 2.32/峰值 4.00 ms、规划峰值 0.80＝4u 0.30＋4p 0.50、PathQueue 1.0 ms 峰值上限、时间轮 4096、SystemId 74 行、存档段 0–22、`RELATION/MOOD/REPRO` 0x0092–0x0094）。
> 同步：`CONTRACTS-R0-SUMMARY.md`（v0.3）、`CONFLICT_ADJUDICATION.md` §F（F-13…F-19 追加＋A-01/A-02/D-01/02/04/07/08/09 同步注）、`r0-v02-changes.md` §6（过时项标注）、`INBOX.md`（1 条）。未改草案章节、CHANGES-R1.md、其他研究文件。

## 1. 残留 P0×4 闭合

| 核验编号 | 问题 | v0.3 修订（落点） | 状态 |
|---|---|---|---|
| R0V-P0-01（RT-02） | D-01r/A-01r 未落裁决文本；C-01“与 D-01 完全一致”与“D-01 11 字段作废”矛盾；WX-02 占用未写拒绝 | `CONTRACTS-R0.md` §1 引言改“语义与 D-01 一致；字段/位域/偏移以本节为唯一权威（D-01r/A-01r 见 §F-13）”；冻结说明补 `TerritoryChunk`、拒/延 WX-02 `state[7:4]`/`flags` bit7（`FLOOD`）；`CONFLICT_ADJUDICATION.md` 追加 **F-13** 并在 A-01/A-02/D-01 加同步注；`INBOX` 请主进程同步 `SHARED_CONTEXT.md` §5/§8 | 闭合 |
| R0V-P0-02（RT-04） | `INTEGRATE` 未默认关、无 DA-11 严格等价门控/fallback/删误差界替代 | `SYS-0018` 标“默认关闭（`enabled=false`）；仅 DA-11 严格等价通过后启用；fallback=`DeferredSettlement`；误差界只作观测”；`freq.ron` INTEGRATE `enabled: false`；§2.4⑦ 重写；`GATE-04` 加“未通过则禁用、fallback=DeferredSettlement”；§F **F-14**；`R0-DEC-15` | 闭合 |
| R0V-P0-03（RT-06） | D-04 锁步缺门控、按档 `max_snapshot_bytes`/超时、`D` 可配 | 新增 **`C-03/NET-01`**（P2 锁步门控：同 `build_hash`+同平台/架构或 DetL2、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`Authority` 可切换；按档 2/8/32/64 MiB、超时 30/30/90/180 s；`D` 1–4 默认 2；快照必含清单）；`GATE-15` 增锁步门控检查；§F **F-15**；`R0-DEC-16` | 闭合 |
| R0V-P0-04（RT-07） | D-07 未改写；“离屏”措辞、随机缺 step/排序归约/区域子种子 | `SYS-0076 EVO` 改为默认关、`Background/Periphery` 持久分区、400 tick 固定工作量、随机含 generation/regionId/speciesId/step/salt＋`(speciesId,variantId)` 稳定排序归约＋区域独立子种子；`W-01` `grazed` 统一 10 tick（theme-02 4 tick 作废）；§F **F-16**；`R0-DEC-17` | 闭合 |

## 2. 残留 P1×10 闭合

| 核验编号 | 问题 | v0.3 修订（落点） | 状态 |
|---|---|---|---|
| R0V-P1-01（RT-05） | 墙钟硬判据与 R0-DEC-13 张力；路径固定工作量配额未入契约；GAP-P15；Move 0.40 vs 0.47 | 新增 **`C-04/PATH-01`**（`PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`；长距流场/32×32 Portal；`Unknown≠No`）；`GATE-08`/`DEG-03/04`/`BUD-PATH` 改为“固定工作量为逻辑判据、墙钟仅验收/降级触发”；Move 峰值 0.40 ms 覆盖 ≤~8,500 具名移动/tick、10k≈0.47 ms 仅压力档极限（不上调；GAP-P21 关闭）；GAP-P15 保留 `R0-OPEN-02`；§F **F-18**；`R0-DEC-18` | 闭合（GAP-P15 仍待实测） |
| R0V-P1-02（RT-11/RT-17） | `CELL=4` vs 16×16 未裁；A-02“独立 crate”措辞 | `SYS-0013` 冻结 **`CELL=4`**（16×16 列 Phase 2 重访，须走变更流程）；`W-02` v1 24 种保持；`CONFLICT_ADJUDICATION.md` A-02 同步注（`wb_world::elem` 为模块、三接口＋`WorldMap::edit`）；§F **F-13** | 闭合 |
| R0V-P1-03（RT-12） | `world_hash` 懒分配层规范化缺失 | 新增 **`C-01/INV-09`**（全零已分配≡未分配或阶段 8 压实；`SPARE4/SPARE7`/保留位恒 0 断言；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`）；`W-06`、存档口径同步；`R0-DEC-19` | 闭合 |
| R0V-P1-04（RT-14） | Q12 价格位宽、T3 单写者、09/15 共享账本、16 商品 v1 | 新增 **`TYPE-35` `Price(i64)`/`GoodMap`**（`i64 Q12`，[1,2^24] 不溢出；16 商品 v1/上限 24；09/15 共享 `RecipeDef`/`Stock`/账本）；`SYS-0068`/`SYS-0071` 注明；`TYPE-29` 注明共享；`R0-DEC-20` | 闭合 |
| R0V-P1-05（RT-15） | LOD 档位与确定性 L1 重名 | §2.4⑥/⑧ 改“模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）；确定性分级 `DetL1/DetL2/DetL3`；测试层 `T0–T9`”；`GATE-03` 改“确定性 DetL1”；§0 第 5 条、§5.2 12 章行同步；`R0-DEC-19` | 闭合 |
| R0V-P1-06（RT-16） | D-08 边界未写 | `C-01/D-03` 补 `lapse=0.35` 单源 `worldgen.ron`＋轻物理边界；§F **F-19**（D-08r 补全）；`R0-DEC-20` | 闭合 |
| R0V-P1-07（RT-19/脚本预算） | I-01 0.2–0.4 vs M-05 0.4 vs BUD-SCRIPT 0.10–0.20 三不一致 | `BUD-SCRIPT` 改“当前 0；若 P3 重访通过按 M-05 条件预留 ≤0.4 ms（wasmi 默认/wasmtime 离线/Rhai ≤~20 次/tick）；不进 13/23 主线预算”；§3.1.1 I-01 重访条件同步（script-bench 已实测 EV-P25–P28）；`GATE-13` 同步；§F **F-17**；`R0-DEC-21` | 闭合（I-01 verdict 文件更新归主进程） |
| R0V-P1-08（RT-03/RT-10） | GATE-13 `OnThink…` 未注超 C-04 四类；D-09 原文；23 章任务卡；theme-12 旧段表 | `GATE-13` 注“`OnThink/OnEvent/OnSpawn/OnDeath` 超出 C-04 四类扩展，重访需新裁决”；§F **F-17**；`R0-OPEN-09/13` 登记跨文件回改（23 章任务卡、theme-12 旧段表、12/24 行号引用） | R0 侧闭合；跨文件归 R2/主进程 |
| R0V-P1-09（RT-23） | 三层数字来源措辞未统一 | §4 引言改“预算数字与分配唯一权威＝本表 C-04；实测数字与口径唯一来源＝`PERF_BUDGET.md`；13 章为基准执行/引用 owner”；`R0-OPEN-13` 登记 PB 头部/BL-C-16 旧措辞待主进程同步 | R0 侧闭合 |
| R0V-P1-10（R2-07/08） | 渲染 LOD 唯一表/截图基线/2000 实例/10/15 章“视野内/镜头内” | `RENDER-05/06` 明确仅渲染 LOD 可随镜头、模拟 LOD 由持久状态决定；可见上限/过绘分档归 10 §9.4/25；`R0-OPEN-12` 列 10/15 章 R2 回改 | R0 侧闭合；章节回改归 R2 |

## 3. 其他 v0.3 修订（核验扫描 + perf-sync 遗留）

- **C-01**：`INV-03` “v0.1 为 26”→“v1 为 26”；`W-01` 注明 `grazed` 10 tick 统一；`W-06`/存档口径补哈希规范化；`D-03` 补 `lapse` 单源。
- **C-02**：`FreqSpec` 补 `sym: &'static str` 与 `enabled: bool`（RON 键 `sym/phase/budget` 对应 `sym/phase_in_step/budget_key`；`EVO`/`INTEGRATE` `enabled=false`）；`freq.ron` 升 `version: 3`；`SYS-0092` owner 06/16→06/22；`SAVE-08` owner 06/16→06/22；`SYS-0032` 注明长距流场/Portal、`Unknown≠No`；`SYS-0013` `CELL=4` 冻结；`SYS-0018` 默认关；`SYS-0068/0071/0076` 更新。
- **C-03**：新增 `C-03/NET-01`（锁步门控/重连）；新增 `TYPE-35`；`TYPE-29` 共享账本注；`GATE-15` 增门禁；§3.1.1 I-01 同步 M-05。
- **C-04**：引言三层数字来源＋预算语义；`STG-2` 依据措辞修正；`STG-6`/`BUD-MOVE` Move 口径（GAP-P21 关闭）；§4.2.1 加“PB §3.3 v1.0 旧九步数已废弃、只引 EV-P 与 v1.1”；新增 §4.2.4 `PATH-01`；`DEG-01/03/04/05/06` 墙钟语义；`BUD-PATH`/`BUD-SCRIPT`；`RENDER-05/06`；`GATE-03/04/08/12/13/15`。
- **§6/§6.1/§7**：新增 v0.3 变更行、v0.3 关键修正、`R0-DEC-14..21`；`R0-OPEN-01..14` 更新/新增。
- **perf-sync 遗留吸收**：
  1. `GATE-12` 更新为 render-demo 已实测（EV-P17–P24，`[原型未迁移]`），B10/B11/集显/端到端/UI 中文/真实阴影仍 `[待实测 GAP-P02]`；`GATE-13` 更新为 script-bench 已实测（EV-P25–P28）、0.4 ms 为 M-05 条件预留。
  2. Move 0.40 vs 0.47 ms：裁为“0.40 ms 峰值覆盖 ≤~8,500 具名移动/tick；10k/tick≈0.47 ms 仅压力档极限，按具名/可见上限与分帧处理，不上调 0.40”（`STG-6`/`BUD-MOVE`；GAP-P21 关闭，待 PB 标关闭）。
  3. mini-sim-demo 合同冲突（未登记原型）：可裁部分写入 `R0-OPEN-11`（禁全图 FNV 作 `HASH`；活跃块占比为触发阈值非正确性门禁；`CHUNK=32×32`/`ECO_BLOCK=64×64` 分层；阶段序/2b/PUB 归属以 C-02/C-04 为准；全零≡未分配由 `INV-09`；固定工作量预算须带轮转/欠载计数；`resource` 读路径归 07/08/20；季节以 `STATE-03`/`SYS-0017` 为准）；**mini-sim-demo 未登记 EV-P（预留 EV-P36+），登记前不得引用其数字**。
- **未改数字/编号**：1024² 常规 2.32/峰值 4.00 ms；规划峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 ms 峰值上限、常规 0.20–0.40 ms 摊销；时间轮 4096；SystemId 74 行（含 0x0092–0x0094）；存档段 0–22。

## 4. 待 R2 裁决/回改清单（v0.3 未裁或跨文件）

| # | 事项 | 来源 | 建议 owner |
|---:|---|---|---|
| Q1 | `corpses`/`meals`/`detritus_pool`/`Ledger` 段归属（18D 或 16B 子区） | R0-OPEN-10；CH-12 open 5 | 04/12/13；R2 |
| Q2 | `JOB_CLAIM` 周期 4（R0）vs R-HL 周期 1；07 章预算 0.45 ms 待实测 | CH-07 OQ-07-01；GAP-P09 | 07/13/12 |
| Q3 | `CommandKind` 动作集合与 `Issuer` 边界；`Change` 标签完整集 | CH-02 open 2；CH-12 §5 | 10/12 |
| Q4 | GAP-P15（2b 0.50 ms 是否成立/拆 2a/2b）；`CELL=4` 重访（16×16 Phase 2） | R0-OPEN-02；RT-11 | 19/04/13 |
| Q5 | 压力档 2048² 逐阶段分配；GAP-P18/P20 整机基准；`wb_headless bench` | R0-OPEN-04；GAP-P18 | 13/16 |
| Q6 | 13 章 R1 稿回改（planning 0.80/路径 0.50、`FD-01..FD-74`、时间轮 4096）；09 章路径口径；12 章 `SYS-0001..0094`；24 章按行编号引用 | R0-OPEN-09；S-06/S-07/S-08/S-09 | 09/12/13/24；R2 |
| Q7 | 10/15 章“视野内/镜头内”LOD 措辞、截图基线 3.5/14/48、2000 实例阈值、过绘分档 | R0-OPEN-12；R2-07/08 | 10/15/19/25；R2 |
| Q8 | 跨文件旧文同步：`SHARED_CONTEXT.md` §5/§8、A-01/A-02/D-01/02/04/07/08/09 原文注、`R1_CHAPTER_BRIEFS.md` 23 章任务卡、theme-12 旧段表、`PERF_BUDGET.md` 头部/BL-C-16 旧措辞、I-01 verdict、PB GAP-P21 关闭 | R0-OPEN-13/14；核验 §4 | 主进程/02/12/13/23；R2 |
| Q9 | 内容/经济：`ProminenceCell` 阈值、首版 8 活跃商品、朝贡 250‰、`bench_price_200x8`、`TerritoryChunk` 暖层内存入 PB §3.1、省份/城邦联盟/党派/政策是否首版 | CH-08 open 3/4/5；vol-04 | 08/13 |
| Q10 | 12/23/24：`ExternalInput` 双落点与体积口径、多父继承顺序、`mod_data` 严格边界、非脚本 Mod 规则拓扑、迁移框架时点、`--llm-replay strict` CI 预算 | vol-06 O-06-2/5/6/7/8/10 | 12/20/23/24 |
| Q11 | 01/04 术语与内容：`AbstractCitizen` vs 统计群体、`Culture` 对象、Auto-Evo 默认、首版科技 DAG、`OpinionDelta` 压缩、出征士兵计入 `members`、Story Sifting 在线相位与“一状态一写者” | vol-04；CH-01 | 01/04/06/08/10/22 |
| Q12 | `wb_render` 是否拆 Bevy 子 crate `[待验证]`；`bevy_ui` API 实读；GAP-P01/P08；GAP-P13 存档压缩；GAP-P10/P11/P12/P14/P16；GAP-P02 剩余渲染项 | CH-02 open 5；vol-05；PB GAP | 10/11/13/17/25 |
| Q13 | 13 章 v0.4 按 M-01 内容档口径加注；01/13/16/20/26 里程碑编号映射（M0–M14 / M0–M9 / V1–V6 / M0–M6） | CH-01 OQ-01-01/03；vol-07 | 01/13/16/20/26 |
| Q14 | 已由 M-01/M-02 裁决、仅余落地核对：内容规模口径（M-01）、群系语义后者覆盖（M-02） | SHARED_CONTEXT §9 | 01/03/04/13/20/26 |
| Q15 | mini-sim-demo 未登记原型：登记 EV-P36+（含合同冲突修正）；登记前不得引用其数字 | R0-OPEN-11；perf-sync #19 | 主进程/13/02 |

## 5. 自检（脚本/人工）

- 编号/表：`C-02/SYS-*` 74 行无重复、连续；`C-03/CRATE-01..14`、`TYPE-01..35`、`SAVE-00..22` 无重复；`C-04/STG-*`/`BUD-*`/`GATE-*`/`DEG-*` 无重复；`INV-01..09` 无重复。
- 预算加总：512² 2.00 / 1024² 常规 2.32、峰值 4.00 / 2048² 8.00（与 v0.2 一致，未回退）。
- `freq.ron` 与总表：69 条 FreqSpec / 62 周期系统 0 失配；`INTEGRATE`/`EVO` `enabled=false`；`FreqSpec` 字段与 RON 键一致。
- 存档段 0–22 连续；`R0-DEC-01..21`、`R0-OPEN-01..14`、`§F F-01..F-19` 连续。
- 核验 P0×4 全部在 R0/§F 有落点；P1×10 在 R0/§F 或 §7 有落点；跨文件项已入 §4 与 INBOX。
