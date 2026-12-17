# 专题 07 修订日志（theme-07-fix-log）

> 依据：主进程审校修订要求 R2-02/R2-05/R2-06；`synthesis/blueprint/CONTRACTS-R0.md` v0.2（§4.2 阶段表、§4.2.1 GAP-P17 关闭口径、§4.2.3 降级触发、§4.6 `GATE-08`、`R0-DEC-09`）；`synthesis/blueprint/prototype-results.md` §sim-core；`synthesis/blueprint/evidence-ledger.md` v1.1 §7.2（EV-P01…P16）；`synthesis/blueprint/PERF_BUDGET.md` §2.1/§2.4/§3.3/§3.4/§3.6。日期：2026-12-17。

## 改动清单

1. **P0 预算口径改引 R0 v0.2 编号（主文抬头、执行摘要、§算法速查引言、§5 PathQueue 伪代码与说明、§9 参数总表、决策树、M5、S1、N2、Agent Note 第 5 条）**
   - 删除旧写法 `PATH_TICK_BUDGET_US=1000`（“每 tick 1 ms 预算轮转、P95 ≤1.0 ms”）与“PathQueue（1 ms/tick）”“每 tick 1 ms 预算轮转”等表述。
   - 统一为：`C-04/STG-4` 1024² 峰值 0.80 ms＝4u 0.30＋4p 0.50（常规 0.50＝0.20＋0.30）；`C-04/STG-4P` 常规 0.20–0.40 ms 摊销（常规取 0.30）、规划内峰值子预算 0.50 ms、512² 0.35 / 2048² 1.40；`C-04/GATE-08` 的 `path_ms_p95 ≤ 1.0 ms` 为峰值上限/硬守卫；超限按 `C-04/DEG-03`/`C-04/DEG-04` 节流/分帧/记 `path_backlog`；整步门禁 `C-04/GATE-09`（P95≤4.0 / P99≤8.0 ms）。
   - §5 伪代码由 `fn tick_path_budget(budget_us=1000)` 改为 `PATH_TYPICAL_US=300 / PATH_PEAK_US=500 / PATH_GUARD_US=1000` + `tick_path_budget()`（常规/峰值/守卫三级），并注明“若 R0 行号数值再修订，以 R0 行号为准”。
   - §9 参数总表新增“阶段 4 规划（4u+4p）”“PathQueue 预算”两行，替换原 `PATH_TICK_BUDGET_US` 行；注明 GAP-P17 已关闭、不再写“规划 0.80 vs 路径 0.50 待裁决”。
   - **口径说明**：主进程派发消息引述的 R0 v0.2 为“planning 1.00＝0.30＋0.70、PathQueue 典型 0.70”；修订时盘上 `CONTRACTS-R0.md` v0.2 已更新为现文（`STG-4` 0.80＝0.30＋0.50、`STG-4P` 常规 0.20–0.40 摊销 / 峰值子预算 0.50、`GATE-08` 1.0 ms 为峰值上限/硬守卫、`R0-DEC-09`；并明言“R1 的 13 章 v0.2 曾按 v0.1 写 planning 1.00＝0.30+0.70，R2 须回改为本口径”）。本专题按盘上 R0 现文行号与数值统一；`CONTRACTS-R0-SUMMARY.md` 仍写旧 1.00/0.70，以 R0 主表为准。
2. **P0 原型实测由“未产出/待回填”改为引用实测（抬头、执行摘要、证据地图原型行、§1 A*、§4 流场、§6 空间索引、§9 参数总表、M8、S1、N2、证据锚点 50/54–57、覆盖缺口 1/14/15、附录、Agent Note 第 1/2/4/8 条与后果⑧）**
   - 引用 `synthesis/blueprint/prototype-results.md` §sim-core（L16–L76，3 次完整运行、i7-12700H/20T、约 50% 背景负载）、`evidence-ledger.md` v1.1 §7.2（EV-P07…P12，`【原型实测·开发机】`）、`PERF_BUDGET.md` §2.1/§2.4/§3.3/§3.4/§3.6。
   - 数字：空间哈希 10 万点构建 3.29 ms（32.9 ns/点）、半径查询 1.03–1.11 µs/次（朴素 81.4 µs/次，约 74×）、动态 46.6 ns/op（EV-P07/P08/P09）；A* 短距 median 8.6 µs / p95 27.8 µs、扩展 P50/P95 72/220、超 384 仅 0.5%（EV-P10）；A* 长距 median 381 µs / p95 1.38 ms、扩展中位 2525、超 384 为 944/1000（EV-P11）→ 384 预算只适用短距；流场 256² BFS 建场 median 1.96 ms / p95 2.40 ms、回溯 0.5–0.8 µs、盈亏平衡 ≈5 次长距 A* 或 ≈230 次短 A*、1 ms/tick 分片 2–3 帧（EV-P12）。
   - 保留并强化 `[待验证]`：8×8 CSR 计数排序 vs `FxHashMap`、10/14 代价 Dijkstra 流场、32×32 分层长途、生产 1024²/2,000 具名的 `path_ms_p95`；原型数字只回答量级、不是验收阈值（DR-06 `[原型未迁移]`）。
   - M8 由“基准与指标回填 prototype-results.md”改为“生产基准与 GAP 回填（`wb_headless bench`）”，锚点 `prototype-results.md:35-42,57-76`、`evidence-ledger.md:411-416`、`PERF_BUDGET.md` §2.1/§2.4/§3.3/§3.4/§5、`CONTRACTS-R0.md` §4.2/§4.6。
3. **P1 覆盖缺口更新**
   - 缺口 1 由“`prototype-results.md` 不存在”改为“原型实测已落盘，但只覆盖 256² 原型口径”，列出 EV-P07…P12 与仍待验证项。
   - 缺口 14 明确 EV-P07–P09 是 `FxHashMap` 口径、非 CSR，并引 `prototype-results.md` 结论 4。
   - 新增缺口 15：预算口径已由 R0 v0.2 关闭（GAP-P17），`PERF_BUDGET.md` §3.3 与 `CONTRACTS-R0-SUMMARY.md` 仍有旧口径，以 R0 主表行号为准。
   - 总置信度更新为“性能量级中–高（EV-P07…P12 原型实测，256²/开发机口径）；CSR/分层/Dijkstra 流场待验证”。
4. **P1 证据锚点补登（`07-pathfinding-spatial-index.md` §证据锚点汇总条目 50、54–57 与统计行；附录索引）**
   - 条目 50 去掉“尚未产出实测报告”；新增 54 `prototype-results.md:35-42,57-76`、55 `evidence-ledger.md:411-416`、56 `PERF_BUDGET.md:61-66,149-176,194`、57 `CONTRACTS-R0.md` v0.2 §4.2/§4.2.1/§4.2.3/§4.6（按行号 ID 引用，不写行号以免随版本漂移）。
   - 附录“蓝图研究与约束”新增 `CONTRACTS-R0.md`、`PERF_BUDGET.md`、`prototype-results.md`、`evidence-ledger.md` 四条；末条“原型源码（未产出实测结果）”改为“原型源码与实测”。
5. **Agent Note 同步（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-07-pathfinding-spatial-index.md`）**
   - 第 1 条补 EV-P07/P08/P09 实测对照；第 2 条补 EV-P10/P11（384 只适用短距）；第 4 条补 EV-P12（1.96 ms → 2–3 帧，≥5 查询走流场）；第 5 条预算改为 R0 v0.2 引用；备选“后台线程”条③改为常规 0.20–0.40 ms 摊销/峰值 0.50/守卫 1.0 ms；后果⑧由“未产出、不是实测”改为“已产出 EV-P07…P12，仍待验证 CSR/Dijkstra/分层/生产 `path_ms_p95`”。

## 验证

- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`（exit 0）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`（exit 0）。
- 主文检索：`PATH_TICK_BUDGET`、`1000 µs`、`每 tick 1 ms`、`prototype-results.md 尚不存在`、`未产出实测`、`待实测回填` 命中 0；`〔R0:C-04/STG-4P〕`、`〔R0:C-04/GATE-08〕`、`EV-P07`…`EV-P12` 命中见正文。
- 执行摘要中文字数 546（≤600）；一句话结论 54 字。
