# 主进程裁决 · R2 C 组（性能/确定性/内存/预算）R-1…R-9

- **裁决日期**：2026-12-17
- **来源**：`synthesis/qa/r2-group-c-perf.md` §5（待主进程裁决 R-1…R-9）
- **状态口径**：R0 当前权威仍为 v0.3.1 + v0.3.2 errata；本裁决全部条目作为 **R0 v0.4 候选增量**写入 `CONTRACTS-R0.md` 的“v0.4 候选增量”节（标注“主进程已裁决通过·待 v0.4 发布”），并同步 02/03/04/09/10/11/12/13/14/19/21/23/25/26/27 章、`PERF_BUDGET.md`、`evidence-ledger.md` 及 `R2_ISSUES_REGISTRY`。原型数字（开发机、32 并发负载）仍只作量级对照，不得写成验收达标。

## R-1 · 2b 预算与 ENV-02/ENV-04 重裁 —— **采纳 A**
- `ENV-02`：1024² 活跃元素上限 64k → **8k–12k/tick**；超出走 `elem_backlog` 确定性轮转（目标 0.5–1.0 ms 量级；轮转顺序必须确定、可回放、有测试）。
- 粗格：16k → **~6k**；或 `ENV-04` 放宽到 **0.25–0.30 ms**（二选一由 19/21 章 owner 依实测取舍，取 6k 时须给 backlog 轮转语义）。
- `STG-2B` 峰值不再上调（保持 0.25/0.50 ms 口径），差额以 `elem_backlog` 轮转 + 如实 gap 记账处理；同步 13/19/21/DEG-02（及 `i6-eco-fix`/elem 后续优化任务）。
- 注：`i6-eco-fix` 已在处理 EcoBudget 慢层尖峰，预算口径以本裁决为准。

## R-2 · BUD-GEN —— **采纳：上调预算 + 要求优化**
- 预算改为 **1024² 1T ≤550 ms / 8T ≤250 ms**；512²/2048² 按实测 2.15–2.42× 同调并在 03 §3.1 给表；`rehydro` 预算 ≤60 → **≤250 ms**。
- 同步要求 8T 串行段优化（flood 桶队列、并行 erosion、sites 可选、write/hash 并行）作为后续优化任务；完成前以 gap 记账。
- 同步 03 §3.1 与 `R-WG`、`PERF_BUDGET`、evidence-ledger（EV-P61 等）。

## R-3 · 生态（STG-7）预算与切片 —— **采纳：独立子预算 + 慢层切片**
- ① 月度慢层（气候+NPP+PFT+汇总）改按 tick 切片（40 tick 分 8 片，~0.6 ms/片）或后台 Job 提交；不得留 18–19 ms 整块尖峰。
- ② NPP 预算改为 **2.5–3 ms/季**。
- ③ 生态不塞 STG-7 0.30：给独立子预算 **1024²/32 种：ECOLOGY ≤0.35 ms、VEG(+GRAZE) ≤0.25 ms、CLIMATE/NPP ≤0.30 ms、合计 0.9–1.0 ms**；同时保留 LOD 降频选项（ECOLOGY 4→10/20 tick）作为超限时的降级手段（确定性、可回放）。
- ④ 04/13 章必须落地实测段（C-03：1024² 外推 1.8–2.5 ms vs STG-7 0.30；慢层尖峰 ≈18–19 ms）。
- 与 `i6-eco-fix` 任务对齐（同一预算口径）。

## R-4 · 4u（效用/规则/JobClaim）与规则查询上限 —— **采纳**
- ① 13 §2.2 明确 4u 子项配额：**效用 ≤0.06 ms + 规则 ≤0.08 ms + JobClaim ≤0.16 ms**（合计 ≤0.30 ms 视 4u 原预算对齐）；或按 `DEG-05` 对 JobClaim 门控（仅开放工单提交 + 聚落 16 tick 周期）。
- ② `rules_evaluated_per_tick` 守卫按规则表规模：**4096 条规则 ≤~1600 查询/tick**。
- ③ 05/06/07 章落地 ai-bench 实测与建议（C-09）。

## R-5 · PATH-01 参数修订 —— **采纳**
- ① `ASTAR_SHORT_BUDGET` 384 → **512**（512–768 区间内取 512；以实测复核）。
- ② 正式登记 **`PATH_EXPANSIONS_PER_TICK=2048`**、**`PATH_SLICES_PER_TICK=32`** 进 R0 v0.4 候选与 09/13 章。
- ③ `FLOW_NODES_PER_TICK=4096` 保持 = 默认 **1 片/tick**；13:174 的“4 片/tick”须改（C-13）。
- ④ 长距分流（>48 格）与 Portal 粗图保留；固定工作量 4096 扩展/tick 实测 1.522/1.900 ms 为超预算 gap，如实记账并在 13 §2 给 PATH 预算重裁候选（下一步以 2048/tick 实测为准，未测不写达标）。

## R-6 · EV-P 编号分配与 PB/台账同步 —— **采纳**
- 确认 evidence-ledger v1.3 与 PERF_BUDGET v1.2 为 R2 现行引用源；核对 PB §5 GAP-P13/P15/P16/P18/P20 状态。
- 各章按映射替换约 93 处 `[EV-P 待分配]` 占位（09:44、26:18、19:12、13:9、21:3、00:2、27:3、15:1）。
- 13 §3.3 补分原型索引表；27/17/00 索引补齐 EV-P36–P87；核验 `multiscale-pyramid`（EV-P85–87）原型报告落盘（若 `prototype-results` 未见独立分卷，补一份；`evidence-ledger` 内已有 EV-P 行则指向原始 results 与 `prototype-results-*.md`）。
- `EV-P88+` 留给 `wb_headless bench`/空闲机复测（GAP-P01/P18）。

## R-7 · R0 v0.4 残留收口 —— **采纳批量勘误；B 编号冻结如下**
- ① `GATE-03` 的 “50 tick world_hash” 按 M-14 `HashCadence` 口径改（与 12/13 一致；以 12 章现行 cadence 为准：world_hash 400 tick / StateHash 50 tick，执行时核对 12 章原句后精确改）。
- ② **B 编号冻结**：以 `R0 GATE-12` + `X-RA §9.4` 的 B1–B12 为规范口径（B10 = 截图逐像素一致/跨 GPU 容差；B11 = 像素吸附；B12 = 纹理≤128 MiB）。`render-ext` 新增 pass（光照/天气/特效/全场景合成）改用新编号 **B13 光照、B14 天气/粒子/水面 FX、B15 全场景合成（含多后端 B8 场景）**（B9 字体/UI 文本若 X-RA 未占用则保留，执行前核对 X-RA §9.4 原文；若占用则改为 B16 并给出映射表）。回写 10/13/14/26/25/PERF_BUDGET/evidence-ledger 的旧称与映射表，不得覆盖 B1–B12 原定义。
- ③ 02/12/13 仍用 L1/L2/L3 → 统一为 12 章/R0 现行确定性层级命名（执行时以 12 章权威命名精确替换）。
- ④ T-03/T-12 补进 12 章。
- ⑤ `stream_ctr` 登记进 R0 v0.4 候选（存档/回放流计数器语义）。
- ⑥ PERF_BUDGET/13 的 96 B/chunk → **768 B/chunk**（R0 T-02；768 KiB@1024²；CSR starts 384 KiB），含 09/27 已改的一致性复核。
- ⑦ 13 §2.5 流场 4 片/tick → 1 片/tick（R-5）。
- ⑧ 13 §7 过绘旧口径 → `RENDER-05` 分档：low/medium ≤2.5×、high（仅桌面独显）≤10×、20k 仅压测；起步可见实体上限 ≤5,000。
- ⑨ 18B/18D 的 11 sub-zone 由 12 章权威改。

## R-8 · 渲染：集显与过绘分档验证 —— **采纳**
- ① 接受 14 附录的容差三档与 `(GPU, 后端, 驱动)` 三维基线目录。
- ② `RENDER-05` 过绘分档写入 13 §7。
- ③ 在 Intel/AMD 集显机实测（GAP-P02）完成前，**集显 ≥30 FPS 不得写成已达标**（仍 `[未能验证]`）。
- ④ 10/11 章采纳 EV-P74–78（C-04/C-05/C-06/C-14）；跨后端 FX 超差（1.21% > 0.5%）按分阶段容差（14 已采纳）记录。

## R-9 · 存档 8 MiB 上限与联机快照时长 —— **采纳**
- ① 12/13 章明确“8 MiB 上限以 RLE+zstd（或 lz4）”为前提，并排期实测（GAP-P13）；当前 RLE 后 10.58 MiB（1024²/20k，1.51×）如实记账。
- ② 23 章快照 lane 改按字节预算/帧或独立流控；`net.snapshot_chunks_per_tick=2` 与 8 MiB 上限不相容须修正并重估。
- ③ 复用最近 `wb_save` 的字节省编码（RLE/zstd/lz4）。
- ④ 重连总时长目标重估（`<10 s` 或 `20–30 s`）并写入 `NET-01`（取 20–30 s 为一阶段目标，<10 s 作为优化目标，实测前不写达标）。

## 执行要求
- 由 `fix-r2-c` 子进程按本裁决逐条应用到文档（精确字符串替换；与在跑的 `apply-master-rulings-r2`/`fix-r2-a`/`fix-r2-e`/`fix-r2-residuals`/`apply-ideas-verdicts-i07-i08` 并发编辑冲突时以最新内容为准，跳过并记录）。
- 更新 `R2_ISSUES_REGISTRY` 中 C 组条目状态；写 `synthesis/qa/fix-r2-c-log.md`；受影响章节追加修订记录；运行 docs 校验并 commit（不 push）。
- C 组 P0×4（C-01…C-04）优先闭合：BlockPresence 96 B→768 B/chunk（13:89、PERF_BUDGET v1.2:227）、03 吸收 worldgen-bench（1024² 1T 526.6 ms = 1.76×、8T 234.3 = 2.34×、rehydro 4–6×、G1–G12，去掉 `[待实测 GAP-P16]` 旧标）、04/13 吸收 ecosystem-bench（R-3 口径）、10 §3.4 “48 B” 实为 52 B 改指 render-ext `WbInstance` 48 B。
