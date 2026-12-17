# R0 冻结契约摘要（CONTRACTS-R0 v0.3.2）

- 主文件：`synthesis/blueprint/CONTRACTS-R0.md`（**v0.3.2，2026-12-18**）。本摘要仅作导航，冲突以主文件为准；修订清单见 `r0-v02-changes.md`、`r0-v03-changes.md`、`r0-v031-changes.md`、`r0-v032-changes.md`；裁决见 `CONFLICT_ADJUDICATION.md` §F（F-01…F-19）与 `SHARED_CONTEXT.md` §11（M-08）/§12（M-09）。
- **权威优先级**：CONTRACTS-R0 是**字段/`SystemId`/阶段/分频/crate/存档段号/预算数字的唯一权威**；`DECISIONS-BASELINE.md` §4 仅索引；实测数字唯一来源为 `PERF_BUDGET.md`（EV-P/GAP-P）；13 章为基准执行/引用 owner。
- **四表规模（v0.3.1）**：C-01 每格字段（热层 12 字段/16B、暖/动态 6 项、派生 6 项、`INV-01..09`）；C-02 调度（8 阶段＋`Publish` 子步、**74 行 `SystemId`**、`freq.ron` 一致性检查、时间轮 4096、`derive_seed`）；C-03 crate/类型（**13 active＋1 reserved**、`TYPE-01..35`、`ID-01..06`、存档段 0–22＋footer、`BEVY-01`/`ENV-01`/`NET-01`）；C-04 预算（4 档、1024² 常规/峰值两列、`PATH-01`、内存/渲染、15 项 CI 门禁、`DEG-01..07`）。
- **已冻结口径（不回退）**：`wb_script` 保留名不创建；`wb_data` 不改名；Bevy 0.20.1（`=0.20.1`；触发条件 `=0.18.1`）；I-02 B0 权重表无新 crate；`SystemId` 74 行（含 `RELATION/MOOD/REPRO` 0x0092–0x0094，`BATTLE→COMBAT+WAR`）；存档段 0–22（`ops` 段 11）；**1024² 常规 2.32 / 峰值 4.00 ms；规划峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 ms 峰值上限、常规 0.20–0.40 ms 摊销；时间轮 4096 桶**；置信度 +410 Q12/周期；信仰结算 owner=21 `FAITH`。
- **v0.3 闭合（核验 P0×4＋P1×10）**：D-01r/A-01r；D-02r（`INTEGRATE` 默认关/DA-11 严格等价/fallback=`DeferredSettlement`）；D-04r（`C-03/NET-01` 锁步门控/按档快照 2/8/32/64 MiB、超时 30/30/90/180 s、D 可配 1–4 默认 2）；D-07r（`EVO` 改 `Background/Periphery` 持久分区/随机含 step/排序归约/区域子种子）；`C-04/PATH-01` 固定工作量配额＋墙钟仅验收/降级触发；`C-01/INV-09` 懒层哈希规范化；`DetL1–3`/`LOD0–LOD3`/`T0–T9`；`Price(i64)`/16 商品 v1/24 上限/09-15 共享账本/T3 单写者；`CELL=4` 冻结；D-08r；`BUD-SCRIPT` 对齐 M-05（当前 0，P3 条件预留 ≤0.4 ms）；`GATE-12/13` 措辞；Move 0.40 ms 覆盖 ≤~8,500 具名移动/tick（GAP-P21 关闭）。
- **v0.3.1 勘误（M-09 批量裁决；不改已冻结数字/编号）**：
  1. **T-02**：`C-04/MEM-05` `BlockPresence` 96 B/chunk 算术错 → **768 B/chunk**（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB）；CSR 6 层 `starts` 384 KiB@1024²。
  2. **T-03**：`Ledger`/`corpses`/`meals`/`detritus_pool` 归 **16B 子区 `ecology_state`**（稀疏、入 `world_hash`；`Burns` 按 `C-01/W-04` 稀疏入档；owner 12；04 引用）。
  3. **T-12**：`C-03/SAVE-18` 18D 增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档。
  4. **T-04**：`C-04/RENDER-04`/`MEM-08` 过绘分档 low/medium ≤2.5×、high（仅桌面独显）≤10×；可见实体 ≤5,000 保留、20k 仅 B4/B5 压测。
  5. **T-10/T-14/T-01/T-11**：`WIND` v1 单一 `wind.dir`（默认 West）、3 风带 P1 重访；`erosion=none` 默认（开启升 `GEN_VERSION` 重录金值）；`INTEGRATE` 默认关（默认档 P1 仅脏块跳过+分频）；`lapse_c_per_m=0.35` 在 `climate.ron` 可配。
  6. **M-08-2 附带**：`HASH`/`TYPE-17` 区分轻量 `StateHash`（50 tick）与低频全图 `world_hash`（默认 400 tick/命令驱动 `HashCadence`，禁止每 50 tick 全图）。
  7. **T-22/T-23/T-24 等索引性说明**入 §6.2；`R0-DEC-22/23`；`R0-OPEN-10/12/13` 更新，新增 `R0-OPEN-15/16`（4096² 大档评估、M-11 多尺度方向性提案）。
- **v0.3.2 最小勘误（M-13；不改已冻结数字/编号）**：① X-04/R2I-0141：§3.2.1 `Wake` owner=**07**（09 仅约定 `Wake::Path` 触发）；② R2I-0059/0060：`HeatSources` 归 **18C**（入 `world_hash`）；SAVE-18C 补登 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`；SAVE-10 `chunks_state` 增 `elem_backlog_cursor`/`coarse_backlog`（02 旧写 18B/16C 作废）；③ R2I-0175：§2.1/§2.4 登记 `StageSeeds[16]=GEN_HISTORY` 及两步派生式（`GEN_STAGE_SALT` → `GEN_HISTORY_ATTEMPT_SALT`，槽 17–31 仍预留）；④ R2I-0143：FD 计数唯一口径 `FD-01…FD-73`（74 `SystemId` − 1 非周期 `WORLDGEN`）。
- **R2 必改**：13 章回改 planning 0.80/路径 0.50、重生成 `FD-01…FD-73`（v0.3.2 勘误计数）、时间轮 4096；12 章按 T-03/T-12 登记子区；09 章路径口径；10/15 章渲染 LOD 措辞；其余见 `r0-v031-changes.md` §3 与主文件 §7 `R0-OPEN-01..16`。
- 数字均带 EV-P/推算/待实测戳；硬门禁与待激活门禁分开；R1 只能按 `〔R0:表/行〕` 引用。
