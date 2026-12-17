# R0 冻结契约摘要（CONTRACTS-R0 v0.3）

- 主文件：`synthesis/blueprint/CONTRACTS-R0.md`（**v0.3，2026-12-17**）。本摘要仅作导航，冲突以主文件为准；修订清单见 `r0-v02-changes.md` 与 `r0-v03-changes.md`，裁决见 `CONFLICT_ADJUDICATION.md` §F（F-01…F-19）。
- **权威优先级**：CONTRACTS-R0 是**字段/`SystemId`/阶段/分频/crate/存档段号/预算数字的唯一权威**；`DECISIONS-BASELINE.md` §4 仅索引；实测数字唯一来源为 `PERF_BUDGET.md`（EV-P/GAP-P）；13 章为基准执行/引用 owner。
- **四表规模（v0.3）**：C-01 每格字段（热层 12 字段/16B、暖/动态 6 项、派生 6 项、不变量 `INV-01..09`）；C-02 调度（8 阶段＋`Publish` I/O 子步、**74 行 `SystemId`**、`freq.ron` 一致性检查、时间轮 4096 桶、`derive_seed`）；C-03 crate/类型（**13 active＋1 reserved**、`TYPE-01..35`、`ID-01..06`、存档段 0–22＋footer、`BEVY-01`/`ENV-01`/`NET-01`）；C-04 预算（4 档、1024² 常规/峰值两列、`PATH-01`、内存/渲染、15 项 CI 门禁、`DEG-01..07`）。
- **v0.2 已定口径（不回退）**：`wb_script` 保留名不创建（active 13＋reserved 1）；`wb_data` 不改名；Bevy 0.20.1（`=0.20.1`；触发条件 `=0.18.1`）；I-02 B0 权重表无新 crate；`SystemId` 74 行（含 `RELATION/MOOD/REPRO` 0x0092–0x0094，`BATTLE→COMBAT+WAR`）；存档段 0–22（`ops` 段 11）；**1024² 常规 2.32 / 峰值 4.00 ms；规划峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 ms 峰值上限、常规 0.20–0.40 ms 摊销；时间轮 4096 桶**；置信度 +410 Q12/周期；信仰结算 owner=21 `FAITH`。
- **v0.3 闭合（核验 P0×4＋P1×10）**：
  1. **D-01r/A-01r**：C-01“语义与 D-01 一致、字段/位域/偏移以本节为唯一权威”；12 字段含 `resource`、`state[7:4]=stage`、`flags.SNOW`、`TerritoryChunk`；拒绝/延后 WX-02 位占用（§F-13）。
  2. **D-02r（RT-04）**：`INTEGRATE` 默认关（`enabled=false`）；仅 DA-11 严格等价（同 tick `world_hash` 相等）通过才启用；fallback=`DeferredSettlement`；误差界仅观测（§F-14）。
  3. **D-04r（RT-06）**：`C-03/NET-01` 锁步门控（同 `build_hash`+同平台或 DetL2；`data_hash`/`rule_hash`；周期 `StateHash`；`.wbd` dump；Mod 回退；`Authority` 可切换）；按档 `max_snapshot_bytes` 2/8/32/64 MiB、超时 30/30/90/180 s；`D` 可配 1–4 默认 2（§F-15）。
  4. **D-07r（RT-07）**：`EVO` 改 `Background/Periphery` 持久分区、400 tick 固定工作量、随机含 generation/regionId/speciesId/step/salt＋排序归约＋区域子种子；`grazed` 10 tick（§F-16）。
  5. **P1**：`C-04/PATH-01` 固定工作量配额（256/64/384/512/2048/4096/8；长距流场/Portal，`Unknown≠No`）＋墙钟仅验收/降级触发；`C-01/INV-09` 懒层哈希规范化＋`SPARE` 恒 0；`DetL1–3`/`LOD0–LOD3`/`T0–T9`；`Price(i64)`/16 商品 v1/24 上限/09-15 共享账本/T3 单写者 08；`CELL=4` 冻结（16×16 Phase 2 重访）；D-08r（`lapse=0.35` 单源）；`BUD-SCRIPT` 对齐 M-05（当前 0；P3 条件预留 ≤0.4 ms）；`GATE-12` 更新 render-demo 实测措辞；`GATE-13` 注 `OnThink…` 超 C-04 四类；Move 0.40 ms 覆盖 ≤~8,500 具名移动/tick（GAP-P21 关闭）；`FreqSpec` 补 `sym/enabled`；`R0-DEC-14..21`。
- **R2 必改**：13 章回改 planning 0.80/路径 0.50、重生成 `FD-01..FD-74`、时间轮 4096；12 章改 `SYS-0001..0094`；24 章改按行编号引用；10/15 章渲染 LOD 措辞；其余见 `r0-v03-changes.md` §4 与主文件 §7 `R0-OPEN-01..14`。
- 数字均带 EV-P/推算/待实测戳；硬门禁与待激活门禁分开；R1 只能按 `〔R0:表/行〕` 引用。
