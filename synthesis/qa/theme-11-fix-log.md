# 专题 11 修订日志（theme-11-fix-log）

> 依据：`synthesis/qa/theme-review-round2.md` R2-02（P1，路径/规划预算冲突）、R2-05（P1，`prototype-results.md`/`PERF_BUDGET.md`/`evidence-ledger.md` 过时陈述与回链）；主进程审校修订要求（R2-02/R2-05/R2-06）；`synthesis/blueprint/CONTRACTS-R0.md` **v0.2** §4.2.1 与 `C-04/STG-4`、`STG-4P`、`STG-2`、`STG-2A`、`STG-2B`、`STG-SUM`、`GATE-08`；`synthesis/blueprint/PERF_BUDGET.md` v1.0；`synthesis/blueprint/prototype-results.md`（§sim-core，2026-12-17）；`synthesis/blueprint/evidence-ledger.md` v1.1（EV-P01…P16）；`synthesis/CONFLICT_ADJUDICATION.md` D-06/D-10。日期：2026-12-17。

## 改动清单

1. **P1 R2-02：planning / PathQueue / 2b 预算口径改引 R0 v0.2（`synthesis/themes/11-performance-parallel-gpu.md`）**
   - 头注（第 3 行“专题定位”）：增补“自研实测数字引自 `prototype-results.md` §sim-core 与 `evidence-ledger.md` v1.1（EV-P01…P16），预算口径引自 `CONTRACTS-R0.md` v0.2〔R0:C-04/STG-1…STG-SUM、STG-4、STG-4P、STG-2A、STG-2B、GATE-08〕｜修订：R2-02/R2-05”。
   - 冲突 5“预算按墙钟 vs 按固定工作量”的裁决建议：删去旧引用 `research-sim-ai-pathfinding-perf.md:677` 的“路径 ≤0.50 ms、效用 ≤0.30 ms”；改为 R0 v0.2 权威口径——〔R0:C-04/STG-4〕规划 1.00 ms@1024² = 4u 效用 0.30 + 4p 路径 0.70〔STG-4U、STG-4P〕；`PathQueue` 1.0 ms/tick 为 P95 硬守卫（典型 0.70 ms；〔R0:C-04/GATE-08〕`path_ms_p95 ≤ 1.0 ms`），超限走 `path_backlog` 欠账并丢弃/降级闲逛请求；〔R0:C-04/STG-2〕环境 0.80 ms = 2a 0.30 + 2b `grid_physics` 0.50〔STG-2A、STG-2B〕；1024² 阶段合计仍 4.00 ms〔STG-SUM〕。
   - P4 伪代码后的“参数建议”段：原“阶段 2 环境 0.30 ms、阶段 3 感知 1.00 ms、阶段 4 规划 0.80 ms（其中路径 ≤0.50 ms、效用 ≤0.30 ms）”，改为按 R0 v0.2 的八阶段预算：命令 0.05；2a 0.30 + 2b 0.50 = 环境 0.80；感知 0.75〔STG-3〕；规划 1.00 = 4u 0.30 + 4p 0.70（`PathQueue` 1.0 ms/tick P95 硬守卫、典型 0.70 ms、`GATE-08`）；裁决 0.25；移动 0.40；周期 0.35；事件 0.15；发布子步 0.25；合计 4.00 ms；同时把单请求 A* 节点预算由 512 改为与 R-SA §4.9/R0 一致的 384（硬上限 2,048），`PATH_REQ_PER_TICK=256` 注明 PathQueue `MAX_PENDING=4096` 限流；并补“设计冻结、非已达标；`wb_headless bench`/`GATE-09` 实测验收（GAP-P18）”。
   - P8 表 A：标题改为“唯一权威 `CONTRACTS-R0.md` v0.2〔R0:C-04/TIER-01…04、TIME-01/02、STG-SUM〕”；压力档标为“压力（基准）”（DR-05 澄清：仅本档显式标注，非产品验收阈值）；表 A 下新增“1024² 默认档八阶段预算（R0 v0.2 权威）”要点（含 2b `grid_physics` 0.50、planning 1.00=0.30+0.70、PathQueue 1.0 ms 硬守卫、GATE-08、合计 4.00 ms、512²/2048² 2.00/8.00 ms、`【设计冻结】` 与 `[待实测 GAP-P18]` 状态戳）；倍率换算补引〔R0:C-04/TIME-02/03〕。
   - C13“内存预算”段：四档预算处补引〔R0:C-04/TIER-01…04、TIME-01/02〕并注明压力档为压力基准（非验收阈值）。
   - Agent Note 同步：Decision 第 7 条、Consequences 收益预算行与 Amdahl 代价行改为 R0 v0.2 八阶段数字（可并行阶段合计 ≈2.55 ms = 0.80 + 0.75 + 1.00）。

2. **P1 R2-05：过时陈述更新为 prototype-results / PERF_BUDGET / evidence-ledger v1.1（EV-P01…P16）**
   - 执行摘要（≤600 字）：末句“把 `prototype/sim-core` 的微基准结果回填 `prototype-results.md`（当前缺失…）”改为“以 `prototype-results.md` 实测（CA 1024² 1.79 ms/2048² 7.74 ms、脏块跳过 0.408/0.982 ms、8T 并行 0.404/1.38 ms、调度 100 万条 0.103 ms 等，EV-P01…P16）校准 `PERF_BUDGET.md` 与 `evidence-ledger.md` v1.1 的预算口径；未迁移到生产内核的实测一律标 `[原型未迁移]`”。
   - 表 B 的“原型 `sim-core`”行：由“已落地 7 模块 3,146 行；`prototype-results.md` 尚未产出，实测数字待回填”改为完整实测行：CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick；脏块跳过 0.408/0.982 ms（静止 2.1/8.1 µs、笔刷 0.080/0.124 ms）；并行 2/4/8/20T 1024² 1.19/0.696/0.404/0.295 ms、2048² 4.42/2.40/1.38/1.03 ms（逐字节一致）；空间哈希查询 1.03–1.11 µs/次、动态 46.6 ns/op；A* 短 median 8.6 µs（p95 27.8 µs）/长 median 381 µs（p95 1.38 ms）；流场 256² 建场 median 1.96 ms（p95 2.40 ms）；调度 100 万条相位分组 0.103 ms；存档纯编/解 1.22/1.38 ms（10 万实体 5.34 MiB）；11 单测全过（EV-P16）。来源标 `synthesis/blueprint/prototype-results.md:20-55`、`evidence-ledger.md:399-420`（§7.2 EV-P01…P16）、`PERF_BUDGET.md` §2.1；状态 `【原型实测·开发机】（i7-12700H/20T·Win11）[原型未迁移]`。
   - 避坑 20：删去“`research-sim-ai-pathfinding-perf.md:7`（`prototype-results.md` 尚未产出）”；改为“自研原型 `prototype-results.md` §sim-core（EV-P01…P16）已产出实测，但未迁移生产内核、不得写成验收阈值 `[原型未迁移]`；区分自述/估算/实测（DR-04），预算一律引 `CONTRACTS-R0.md` v0.2 与 `PERF_BUDGET.md`/`evidence-ledger.md` v1.1”。
   - 覆盖缺口第 1 条“实测缺口（最重要）”：整条重写为“实测来源与缺口”——列 EV-P01…P16 关键数字，说明 `PERF_BUDGET.md` 为性能数字唯一来源、`CONTRACTS-R0.md` v0.2 C-04 为阶段/档位预算唯一权威；差距在迁移（简化 3 B/格 CA 与 256² A*、未绑定 fixture/test，DR-06 一律 `[原型未迁移]`；`wb_headless bench`/`GATE-09` 尚未存在，GAP-P18；生产 16 B 热层/真实 AI 成本 `[待实测 GAP-P09/P15]`）。
   - 覆盖缺口末条“跨专题裁决建议”：由“`prototype-results.md` 缺失会影响 13 章预算验收——建议主进程在 R1 前合入”等改为“已同步/后续跟踪”（三份文件已落盘时间、EV-P 回链、R0 v0.2 裁决同步状态、PERF_BUDGET §3.3 旧值待 owner 同步）。
   - Agent Note 同步：Problem 末句、Decision 第 7 条、Consequences 收益/代价与重访信号全部改为引用 prototype-results/EV-P、`[原型未迁移]` 与 `wb_headless bench`/GATE-08/09 验收。

3. **P1 R2-06（仅涉本专题的“Mindustry 8 ms/60 Hz 统一”，R2-06 主责为专题 17）**
   - 证据地图 `12-mindustry` 行：改为“源码实读 `maxUpdate = 8 ms`、`updateFPS = 60`（8 ms/60 Hz；旧报告 12 ms/30 FPS 已按 D-06 纠偏）”。
   - C5 机制句：补“`updateFPS = 60`（8 ms/60 Hz）”。
   - 表 B `12-mindustry` 行、锚点表第 23 行：统一写 8 ms/60 Hz（`Pathfinder.java:26-28` 源码实读）。
   - 覆盖缺口“版本漂移与纠偏”第 ① 条：改为“源码实读 8 ms/60 Hz；本专题统一按 8 ms/60 Hz 书写，旧报告 12 ms/30 FPS 已按 D-06 纠偏，不再引用”。
   - 全文不再以“报告写 12 ms/30”作为并行口径（仅保留句注明“旧报告 12 ms/30 FPS 已按 D-06 纠偏”）。

4. **关联登记（仅追加，不改他人行）**
   - `synthesis/blueprint/INBOX.md` 追加 2 条（`from=theme-11-performance-parallel-gpu type=correction`）：① R2-02/R2-05/R2-06 修订完成（R0 v0.2 planning 1.00=4u 0.30+4p 0.70、PathQueue 1.0 ms 硬守卫、GATE-08、2b 0.50 归入环境 0.80、合计 4.00 ms；EV-P01…P16 回链；Mindustry 8 ms/60 Hz）；② `PERF_BUDGET §3.3` 旧值（0.80/≤0.50/2b 0.5–0.6/总 4.5–4.6 ms）仍待其 owner 按 R0 v0.2 同步（与 `evidence-ledger.md` §9.2 #4 一致）。
   - `synthesis/themes/EXTRA_INDEX.md`：未新增独立 part/appendix 文件，原专题 11 两行登记（主文约 16,600 中文字；Note 约 2,900 中文字）不变、无需追加。
   - 未修改 `CONTRACTS-R0.md`、`PERF_BUDGET.md`、`prototype-results.md`、`evidence-ledger.md`（他人 owner 文件）。

## 验证

- 残留旧口径扫描：`0.80 ms` 仅作为 R0 环境合计/旧值说明出现；`≤0.50`/`路径 ≤0.50` 0 处；`prototype-results.md 尚未产出`/`当前缺失` 0 处。
- 锚点/引文：`CONTRACTS-R0.md` v0.2 行号 `:625-642`（STG-1…STG-SUM、§4.2.1）、`:704`（GATE-08）；`evidence-ledger.md` v1.1 `:399-420`（EV-P01…P16）均已回读核对；[R0:C-04/…] 编号与 R0 表行一一对应。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`

## 补记（2026-12-17，R0 v0.2 终稿 19:11 回改；取代本日志第 1 节所引 19:07 版 planning 数值）

> 依据：主进程更正“R0 v0.2 终稿（19:11 盘上版）”；盘上 `synthesis/blueprint/CONTRACTS-R0.md` v0.2 现行口径 `R0-DEC-09`（`:846`）/`R0-OPEN-09`（`:866`）/`R0-DEC-11`（`:848`）、§4.2 表（`:621-639`）、§4.2.1（`:642-650`）、`C-04/WHEEL-01`（`:424`）、`GATE-08`（`:723`）。

1. **planning 改为终稿 0.80/0.50（常规 0.50=0.20+0.30）**（`synthesis/themes/11-performance-parallel-gpu.md`）
   - 头注：写明“R0 v0.2 终稿回改：planning 峰值 0.80=4u 0.30+4p 0.50、常规 0.50=0.20+0.30；PathQueue 1.0 ms 峰值上限/常规 0.20–0.40 摊销；1024² 常规 2.32 ms/峰值 4.00 ms；时间轮 4096 桶”，并引 `R0-DEC-09`/`R0-OPEN-09`/`R0-DEC-11`。
   - 冲突 5 裁决建议：删去 19:07 版“规划 1.00 ms = 0.30 + 0.70 / 典型 0.70”；改为终稿——〔R0:C-04/STG-4〕Planning 峰值 0.80 ms = 4u 0.30 + 4p 0.50（常规 0.50 = 0.20 + 0.30）；`PathQueue` 1.0 ms/tick 为**峰值上限/硬守卫**（常规 0.20–0.40 ms 摊销；`GATE-08` `path_ms_p95 ≤ 1.0 ms`），超限即节流/分帧（64 扩展/片、`MAX_PENDING_REQUESTS=4096`、`path_backlog`；>1.0 ms 熔断本 tick 新请求）；〔R0:C-04/STG-2〕环境峰值 1.10 = 2a 0.60 + 2b 0.50（常规 0.55 = 0.30 + 0.25）；时间轮 4096 桶＋溢出表〔R0:C-02/WHEEL-01、R0-DEC-11〕。
   - P4 参数建议：改为“常规/峰值”两列（1024² 合计 2.32/4.00 ms；命令 0.02/0.05；2a 0.30/0.60 + 2b 0.25/0.50 = 环境 0.55/1.10；感知 0.40/0.70；规划 0.50/0.80 = 4u 0.20/0.30 + 4p 0.30/0.50；裁决 0.15/0.25；移动 0.25/0.40；周期 0.20/0.30；事件 0.10/0.15；发布子步 0.15/0.25；512²/2048² 峰值 2.00/8.00 ms）；补 `SLICE=64`、`MAX_PENDING_REQUESTS=4096`、`>0.40/0.50 ms 节流、>1.0 ms 熔断`、2a 全图 1.79 ms 禁止常态（EV-P01）、时间轮 4096 桶。
   - P8 表 A 下的八阶段预算要点：改为终稿“常规/峰值”两列与上述全部数字（合计 2.32/4.00 ms），补 `R0-DEC-09`/`R0-OPEN-09` 与 2a 全图扫描 1.79 ms 禁止常态、时间轮 4096 桶。
   - C13/覆盖缺口/场景表/决策树：同步 4096 桶与 `R0-DEC-09`/`R0-OPEN-09` 引用；覆盖缺口第 3 条改为“终稿已裁定…本专题已按终稿回改；R1 13 章曾按 19:07 版写 planning 1.00=0.30+0.70，须按 `R0-OPEN-09` 回改”。

2. **时间轮统一 4096 桶（`R0-DEC-11` / `R0:C-02/WHEEL-01`）**
   - P7 伪代码重写：`WHEEL_BUCKETS = 4096`、溢出表 `BTreeMap<u64, Vec<ScheduledOp>>`、桶内 `(due_tick, category, serial)` 全序、阶段 1 `pop_due` 取出、读档由 16C `ScheduledOp` 按 `due_tick % 4096` 重建；13-widelands 65536 桶仅作参考先例并明确“1024/65536 桶不得写进蓝图”。
   - 冲突 2 适用边界、冲突 7 裁决建议、场景表“中等规模单机”行：均补“本作按 R0 v0.2 为 4096 桶＋溢出表〔R0:C-02/WHEEL-01、R0-DEC-11〕”。

3. **Agent Note 同步（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-11-performance-parallel-gpu.md`）**
   - Problem 末句、Decision 第 7 条、Consequences 收益预算行、Amdahl 代价行（可并行阶段峰值 ≈2.60 ms / 常规 ≈1.45 ms）、代价“性能预算”行全部回改为终稿常规/峰值两列、4096 桶与 `R0-DEC-09`/`R0-OPEN-09`/`R0-DEC-11`；删除 19:07 版 1.00/0.70 与“PERF_BUDGET §3.3 旧值待同步”表述。

4. **关联登记**
   - `synthesis/blueprint/INBOX.md` 追加 1 条 `from=theme-11-performance-parallel-gpu type=correction`（R0 v0.2 终稿回改完成，`R0-DEC-09`/`R0-OPEN-09`）。
   - `synthesis/themes/EXTRA_INDEX.md` 不变（未新增文件）。

## 补记验证

- 残留旧口径扫描（专题 11 主文 + Note）：`规划 1.00`、`4p 路径 0.70`、`典型 0.70` 0 处（仅剩“R1 13 章曾按 19:07 版…须回改”的历史说明 1 处）；`WHEEL_BUCKETS = 4096` 与 `R0-DEC-09`/`R0-OPEN-09`/`R0-DEC-11` 均已出现。
- 数字核对：常规合计 0.02+0.55+0.40+0.50+0.15+0.25+0.20+0.10+0.15=2.32 ms；峰值合计 0.05+1.10+0.70+0.80+0.25+0.40+0.30+0.15+0.25=4.00 ms（与 `CONTRACTS-R0.md:633-639` 一致）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
