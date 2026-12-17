# R0 契约 v0.3.1 勘误清单（r0-v031-changes）

> 日期：2026-12-18｜修订者：R0 契约 v0.3.1 子进程｜依据：`SHARED_CONTEXT.md` §12（M-09 批量采纳 T-01…T-32）、§11（M-08-2 附带）、`synthesis/qa/r1-open-items-triage.md` §2、`synthesis/qa/fix-r0v03-residuals-log.md` §7、`synthesis/qa/impl-review-i1-wbapi.md`（`FreqSpec` 已实现 `sym/enabled`，无需再改）。
> 性质：**最小勘误，不改已冻结数字/编号**（1024² 常规 2.32/峰值 4.00 ms、规划峰值 0.80＝4u 0.30＋4p 0.50、PathQueue 1.0 峰值上限、时间轮 4096、SystemId 74 行、存档段 0–22、`RELATION/MOOD/REPRO` 0x0092–0x0094 均未变）。
> 同步：`CONTRACTS-R0.md`（v0.3 → v0.3.1）、`CONTRACTS-R0-SUMMARY.md`、`INBOX.md`（1 条）。未改草案章节、CHANGES-R1.md、其他研究文件。

## 1. M-09 闭合项（T-01…T-32 中落在 R0 表的项）

| T-ID | 裁决要点 | v0.3.1 落点 | 状态 |
|---|---|---|---|
| T-01 | `INTEGRATE`/`SimMode::Integrated` 默认关；默认档 P1 只启用脏块跳过＋分频；`integrate_equals_stepwise`（D9 严格逐字节相等）通过才启用；fallback=`DeferredSettlement`；不引入误差界 | `C-02/SYS-0018` 补“默认档 P1 仅启用脏块跳过+分频”；§2.4⑦/`GATE-04`/`freq.ron` 已于 v0.3 落位 | 闭合 |
| T-02 | `BlockPresence`＝**768 B/chunk**（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB）；CSR 6 层 `starts` 384 KiB@1024²；改数不改行号 | `C-04/MEM-05` 勘误（原 96 B/chunk 算术错） | 闭合 |
| T-03 | `Ledger`/`corpses`/`meals`/`detritus_pool` 入 16B 子区 `ecology_state`（稀疏，入 `world_hash`）；`Burns` 按 `C-01/W-04` 稀疏入档；12 章登记、04 引用 | `C-03/SAVE-16` 16B 增 `ecology_state`；`SAVE-18` 18B 注 `Burns` 稀疏/其余归 16B；§3.4 引言；关闭 R0-OPEN-10 该项 | 闭合 |
| T-04 | 过绘分档：low/medium ≤2.5×、high（仅桌面独显）≤10×；起步可见实体 ≤5,000 保留；20k 仅 B4/B5 压测 | `C-04/RENDER-04`、`C-04/MEM-08` 加注；`R0-OPEN-12` 更新 | 闭合 |
| T-10 | v1 单一 `wind.dir`（默认 West）；3 风带（`wind_belt_mode=1`）P1 重访 | `C-02/SYS-008B` 加注 | 闭合 |
| T-11 | `lapse_c_per_m=0.35` 保持 `climate.ron` 可配（`[设计]`）；高程量程以 03 `i16`/`elev_range_dm` 为准 | `C-01/D-03` 校正（v0.3 误写 `worldgen.ron`）；`R0-DEC-20` 的 D-08r 口径以本条为准 | 闭合 |
| T-12 | 18D 增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档 | `C-03/SAVE-18` 18D 增子区；§3.4 引言 | 闭合 |
| T-14 | 水力侵蚀首版 `erosion=none`（保留参数/预算）；开启须升 `GEN_VERSION` 并重录生成金值 | `C-02/SYS-0001` 加注 | 闭合 |
| T-22/T-23/T-24 | 索引性说明：DetL3 热点定点化按 M13 压测后走 R0 变更（首版 DetL1 硬门禁＋DetL2 生成金值双平台；联机按 DetL2 内容哈希门控）；L37–L40 命名；I0–I6 ↔ M/C/A/V 以 16 §1.6 为权威、I 轴不合并 | §6.1 `R0-DEC-23`、§6.2 索引表 | 闭合（索引） |

## 2. 其他 v0.3.1 勘误

- **M-08-2 附带（R0 与 M-08 一致性）**：`C-02/SYS-0086 HASH` 与 `C-03/TYPE-17` 区分轻量 `StateHash`（每 50 tick/批次后，预算 `BUD-EVT`）与全图 `world_hash`（低频：默认 400 tick 或命令驱动 `HashCadence`；实测 1024²≈23.2 ms、2048²≈93.7 ms；**禁止每 50 tick 全图**，不计入 `GATE-09` P99）；改变世界事实的 `Fact` 才进 `world_hash`，叙事/诊断类不进；禁全图 FNV。依据 `SHARED_CONTEXT.md` §11 M-08-2、`fix-r0v03-residuals-log`。
- **版本/索引**：文件头 v0.3.1（2026-12-18）；四表标题 v0.3.1；§6 增 v0.3.1 变更行；§6.1 增 `R0-DEC-22/23`；新增 **§6.2 M-09 批量采纳索引（T-01…T-32）**；§7 `R0-OPEN-01/10/12/13` 更新，新增 `R0-OPEN-15`（4096² 大档评估，M-10-2）、`R0-OPEN-16`（多尺度/连续缩放方向性提案，M-11）。
- **未改**：`FreqSpec` `sym/enabled`（v0.3 已落，impl-review-i1 确认已实现）；`C-03/NET-01`、`C-04/PATH-01`、`INV-09`、`TYPE-35` 等 v0.3 行；全部冻结数字/编号。

## 3. 待 R2 裁决/回改（v0.3.1 后剩余）

| # | 事项 | 来源 | 建议 owner |
|---:|---|---|---|
| Q1 | `JOB_CLAIM` 周期 4 vs 1；07 章预算 0.45 ms 待实测 | CH-07 OQ-07-01；GAP-P09 | 07/13/12 |
| Q2 | `CommandKind` 动作集合与 `Issuer` 边界；`Change` 标签完整集 | CH-02 open 2；CH-12 §5 | 10/12 |
| Q3 | GAP-P15（2b 0.50 ms 是否成立/拆 2a/2b）；`CELL=4` 重访（16×16 Phase 2） | R0-OPEN-02；RT-11 | 19/04/13 |
| Q4 | 压力档 2048² 逐阶段分配；GAP-P18/P20；`wb_headless bench` | R0-OPEN-04；GAP-P18 | 13/16 |
| Q5 | 13 章 R1 稿回改（planning 0.80/路径 0.50、`FD-01..FD-74`、时间轮 4096）；09 章路径口径；12 章 `SYS-0001..0094` 与 T-03/T-12 子区登记 | R0-OPEN-09；fix 日志 §7.5 | 09/12/13/24；R2 |
| Q6 | 10/15 章“视野内/镜头内”LOD 措辞、截图基线 3.5/14/48、2000 实例阈值 | R0-OPEN-12 | 10/15/19/25；R2 |
| Q7 | 剩余跨文件旧文：`SHARED_CONTEXT.md` §5/§8 摘要、`PERF_BUDGET.md` 头部/BL-C-16 旧措辞、I-01 verdict、PB GAP-P21 标关闭 | R0-OPEN-13/14 | 主进程/02/12/13/23 |
| Q8 | 08 开放：`ProminenceCell` 阈值、首版 8 活跃商品、朝贡 250‰、`bench_price_200x8`、`TerritoryChunk` 暖层内存入 PB §3.1（省份/城邦联盟/党派/政策已由 T-18 裁首版不做） | CH-08 open 3/4/5；T-18 | 08/13 |
| Q9 | 12/23/24：`ExternalInput` 双落点与体积口径、`--llm-replay strict` CI 预算、`mod_data` 严格边界、迁移框架时点（多父继承已由 M-08-3 裁 last-wins） | vol-06；M-08-3 | 12/20/23/24 |
| Q10 | 01/04 术语与内容：`AbstractCitizen` vs 统计群体、`Culture` 对象、首版科技 DAG、`OpinionDelta` 压缩、出征士兵计入 `members`、Story Sifting 在线相位（T-17 LifeEvent 12 个 P0 已裁） | vol-04；T-17 | 01/04/06/08/10/22 |
| Q11 | `wb_render` 是否拆 Bevy 子 crate `[待验证]`；`bevy_ui` API 实读；GAP-P01/P08/P13/P10/P11/P12/P14/P16/P02 剩余项 | CH-02 open 5；vol-05；PB GAP | 10/11/13/17/25 |
| Q12 | 13 章 v0.4 按 M-01 加注；01/13/16/20/26 里程碑映射（T-08：16 章 M0–M9/C1–C6/A1–A3/V0–V4 唯一，26 给 V1–V6→V0–V4 映射） | M-01；T-08 | 01/13/16/20/26 |
| Q13 | mini-sim-demo 未登记原型：登记 EV-P36+（含合同冲突修正）；登记前不得引用其数字 | R0-OPEN-11 | 主进程/13/02 |
| Q14 | 4096² 大档评估（M-10-2）与多尺度/连续缩放方向性提案（M-11）待 R3/实测 | R0-OPEN-15/16 | 13/10/03；R3 |
| Q15 | 12 章 `ops` 窗口/容器变体编码与大小估算（≈0.2–0.25 MiB）；`ScheduledOp` 编码；段迁移器与旧档金样 | CH-07 open 4；CH-12；GAP-P19 | 12/07 |

## 4. 自检

- 编号/表未变：SystemId 74 行、CRATE 14、TYPE 35、SAVE 0–22、STG/BUD/GATE/DEG 无重复；预算加总 512² 2.00 / 1024² 常规 2.32、峰值 4.00 / 2048² 8.00；`freq.ron` 69 条/62 系统。
- 本轮改动核对：`MEM-05` 768 B/chunk/768 KiB/3 MiB/384 KiB；`SAVE-16` `ecology_state`；`SAVE-18` `resources`/`gen_meta`；`RENDER-04`/`MEM-08` 过绘分档；`SYS-008B` 单 `wind.dir`；`SYS-0001` `erosion=none`；`SYS-0018` 默认关/P1；`C-01/D-03` `climate.ron`；`SYS-0086`/`TYPE-17` StateHash vs world_hash；`R0-OPEN-15/16`；§6.2 索引表。
- `FreqSpec` v0.3 `sym/enabled` 未改（impl-review-i1 已确认实现）。
