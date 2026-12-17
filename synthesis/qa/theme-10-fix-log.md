# 专题 10 修订日志（theme-10-fix-log）

> 依据：`synthesis/CONFLICT_ADJUDICATION.md` §C C-03（LOD 与确定性）、§D D-02（确定性分级与持久状态分区）、D-06（Mindustry 流场预算 8ms/60Hz 纠偏）、D-10/`synthesis/blueprint/PERF_BUDGET.md`（性能数字唯一来源）；`synthesis/qa/theme-review-round2.md` R2-08（P1）、R2-22（P2）、R2-05（prototype-results/PERF_BUDGET 过时陈述）；主进程 R2-08/R2-22 修订要求。日期：2026-12-17。

## 改动清单

1. **P1 R2-08：去相机 LOD，改为持久模拟状态分区（引用 §C-03 / D-02）**
   - `synthesis/themes/10-evolution-artificial-life.md`
     - L7 一句话结论：“离屏区域年度批处理”→ “Background 档区域年度批处理”（仍 ≤80 中文字：75→74）。
     - L32 证据地图 16-veloren 行：“rtsim 离屏表…离屏生态/补员的 LOD 与错峰范式” → “rtsim 离线模拟表…离线/聚合角色的状态分区（Loaded/Simulated）与错峰范式（可对齐 §C-03）”。
     - L40 证据地图 06-rim-rs 行：删去“逻辑 LOD 与关注度分频的简洁实现”，改标 **反例**：由渲染相机缩放决定更新率，违反 §C-03/D-02；自研改用持久状态分区 `Loaded/Settled/Periphery/Background`。
     - L102：“离屏‘深度时间’模式” → “独立‘深度时间’模式”。
     - L111 共识 10 标题：加“持久状态分区 LOD…（§C-03/D-02）”。
     - L113 共识 10 机制：06-rim-rs `update_rate` 改述为“按相机缩放取 1–5 tick / 视野外 15 tick——**反例**”，并写明自研按 §C-03/D-02 用持久状态分区 `Loaded/Settled/Periphery/Background`（逻辑规则/存档决定、回放锁定）+ 被点选/编队/英雄持久标记 + 派生种子错峰 + 累计 dt；16-veloren 改称“离线模拟（Simulated）”。
     - L116 共识 10 适用条件：补“LOD 档位一律由持久模拟状态分区决定并随存档/回放锁定（§C-03/D-02），相机只影响渲染”。
     - L165 冲突 4 裁决建议：“**双层 LOD**：离屏/历史层…玩家视野内…” → “**持久模拟状态分区 + 聚合/个体双层**”：分区固定 `Loaded / Settled / Periphery / Background`（逻辑规则/存档，不得由渲染相机临时决定；回放/联机锁定同档位；引 `CONFLICT_ADJUDICATION.md` §C-03、D-02）；`Background` 用聚合存量，`Loaded`/`Settled` 及被点选/编队/英雄持久标记的精英个体用轻量个体；AI 频率 = 档位基础周期 × 派生种子相位 + 累计 dt/discrete_chance；相机/视口只影响渲染 LOD 与表现。
     - L430 参数表行：“视野内/外 AI 更新间隔…逻辑 LOD” → “相机分频 `update_rate`（反例，不可照搬）…由相机缩放决定，违反 §C-03/D-02；自研改为持久状态分区”。
     - L431/L432：参数表“离屏 NPC AI 跳帧 / 离屏补员频率” → “离线模拟（Simulated）…”。
     - L470：频率表“逻辑刻”行“AI 可按 LOD 每 2–10 刻” → “AI 按持久状态分区档位每 2–10 刻，§C-03”。
     - L477（§10.10 频率表后新增）：**LOD 档位规则（§C-03 / D-02）** 注记——档位由持久状态分区决定、入档、回放/联机锁定；相机/视口只决定渲染 LOD 与插值；错峰用派生种子相位，概率门配累计 dt/离散概率；06-rim-rs `camera.rs:84-90` 为反例。
     - L502 决策树：≥2048² 或 Web 分支“视口 LOD” → “持久状态分区 LOD（Loaded/Settled/Periphery/Background，§C-03）；视口只影响渲染 LOD”。
     - L552 M7 行：删去“按关注度分频（视野内 1–5 tick、视野外 15 tick）”，改为按持久状态分区（入档、回放锁定；§C-03、D-02）+ 被点选/编队/英雄持久标记 + 派生种子相位/累计 dt；06-rim-rs `camera.rs:84-90` 移入“反例”，参考锚点改为 16-veloren + 14-ss14 + `CONFLICT_ADJUDICATION.md` §C-03/D-02。
     - L572 N2：“离屏 GPU 对象/细胞” → “独立模式 GPU 对象/细胞”。
     - L695 锚点 88：补“（相机分频**反例**：由相机缩放决定，违反 §C-03/D-02，自研不照搬）”。
   - `synthesis/themes/10-evolution-artificial-life.appendix.md` §C 表新增“LOD 与相机”一行：06-rim-rs 相机分频为反例，自研用持久状态分区、入档、回放锁定、相机只影响渲染 LOD 与插值。
   - Agent Note `synthesis/themes/notes/implemented/architecture/2026-12-17-theme-10-evolution-artificial-life.md` L25 第 6 条“粒度与 LOD”：改为 §C-03/D-02 持久状态分区 `Loaded/Settled/Periphery/Background` + 持久标记 + 派生种子相位；06-rim-rs 相机分频仅作反例。

2. **P2 R2-22：Mindustry 流场预算 12ms/30FPS → 8ms/60Hz（按源码 `Pathfinder.java:26-28`）**
   - 核验：`repos/12-mindustry/core/src/mindustry/ai/Pathfinder.java:26` `maxUpdate = Time.millisToNanos(8)`、`:28` `updateFPS = 60`、`:29` `updateInterval = 1000 / updateFPS`；D-06 已纠偏。
   - 主文 L37 证据地图 12-mindustry 行：“流场后台 12ms 预算” → “流场后台 8ms/60Hz 预算”，锚点补 `Pathfinder.java:26-28,78-95`，备注“旧报告 12ms/30FPS 已按源码纠偏（D-06/R2-22）”。
   - 主文 L155 冲突 3 正方：“流场每场 12ms 后台预算” → “流场每场 8ms 后台预算（`Pathfinder.java:26-28`：`maxUpdate = Time.millisToNanos(8)`、`updateFPS = 60`；D-06 已纠偏，旧报告 12ms/30FPS 不再引用）”。
   - 主文 S6 行（L564）锚点同步为 `Pathfinder.java:26-28,78-95`；Agent Note L64 关键核验示例补 Mindustry 8ms/60Hz 与 06-rim-rs 相机反例。

3. **R2-05/D-10：`prototype-results.md` / `PERF_BUDGET.md` 已产出，更新过时表述并回链**
   - 核对结果：专题 10 三份文件中**没有**字面“prototype-results 未产出/不存在/尚未产出”的句子（该过时表述在 07/11 等专题）；但原“覆盖缺口与置信度”首条“未运行任何项目…本专题未构建、未运行”与附录 D.3“需原型实测”未引用已落盘的 `prototype-results.md`（18:25，含 sim-core 与 script-bench）与 `PERF_BUDGET.md`（18:30，EV-P01…P16 / GAP-P01…P20）。已按 D-10 更新：
     - 主文 L705 覆盖缺口首条：改为“未运行任何参考项目；自研原型已出数”，保留“参考项目性能数字为自述”的结论，同时引用 `prototype-results.md`、`PERF_BUDGET.md`、`evidence-ledger.md` 的【原型实测·开发机】数据（CA 1024² 1.79 ms/tick、2048² 7.74 ms/tick 占 8 ms 预算 97%、脏块跳过动态 0.408 ms/静止 2.1 µs、流场 256² 建场 median 1.96 ms、调度 100 万条 0.103 ms（相位分组 D，较全量 0.705 ms 约 6.3×）、存档 10 万实体 5.34 MiB 编/解 1.22/1.38 ms；script-bench Rhai/wasmi/wasmtime ≈16–18/0.42/0.13–0.15 µs，200 实体 rate=10 时 Rhai 0.33 ms），并注明“只用于校准自研频率表/Job 预算与附录 D.3 的成本估算”。
     - 主文 L548 M3 行：补“预算按 `prototype-results.md`/`PERF_BUDGET.md` 实测校准（EV-P01/P02：CA 1024² 1.79 ms、2048² 7.74 ms/tick）”。
     - 主文 L564 S6 行：补 `synthesis/blueprint/prototype-results.md` 与 `synthesis/blueprint/PERF_BUDGET.md` EV-P01…P16、EV-P29…P39（wb_headless 号段预留）。
     - 主文 L729 附录索引：新增“性能基线与原型实测”文件行（`prototype-results.md`/`-SUMMARY.md`、`PERF_BUDGET.md`/`-SUMMARY.md`、`evidence-ledger.md`）。
     - 附录 D.3（L124–130）：标题加“以 `prototype-results.md` / `PERF_BUDGET.md` 原型实测校准”；新增“原型实测校准”条（含 EV-P12 流场 1.96 ms、EV-P14 存档 1.22/1.38 ms、EV-P15 调度 0.705→0.103 ms 等）、新增“脚本扩展参考（script-bench）”条（Rhai/wasmi/wasmtime 单次与批量、0.4 ms 容量、200 实体 rate=10 时 Rhai 0.33 ms）与“未验证边界”条（生态位树/Auto-Evo-lite 耗时仍为 `[综合推断]`，需按 PERF_BUDGET EV-P29…P39 在 `wb_headless bench` 补测；render-demo 未出数）。
     - Agent Note L65“未验证”：改为“所有参考项目未构建/未运行；参考项目性能数字为自述；成本估算中生态位树/Auto-Evo-lite 本身仍为综合推断，需 `wb_headless bench` 补测；自研原型已出数（引用 `prototype-results.md`/`PERF_BUDGET.md`），附录 D.3 已据此校准”。
   - 发现（未改他人文件）：`PERF_BUDGET.md` 状态声明（L5）与 §3 表（L78）/GAP-P03 仍写“`prototype/script-bench` 不存在/尚未产出”，与 `prototype-results.md` §script-bench（L80–120，原型目录 `prototype/script-bench/` 已存在）不一致；本专题以 `prototype-results.md` 的 script-bench 实测为准，并在附录 D.3 注明“PERF_BUDGET 成稿早于 script-bench 出数，EV-P25…P28 预留，待其下次更新回填”。

## 验证

- 残留检查：主文/附录/Note 中 “12ms/30FPS”“逻辑 LOD”“关注度分频”“视野内/外 AI 更新间隔” 作为自研规则的出现 = 0；其余 “视野内/视野外/相机分频/离屏” 均出现在“反例/纠偏/离线模拟（Simulated）”语境。
- 一句话结论 CJK 字数：74（≤80）；执行摘要 CJK 字数：438（≤600）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → 通过（见下）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → 通过（见下）。
- 说明：R2-19（DR-04 六档状态戳与 `[依据: EV-Pxx]` 行内引用）按第二轮审校结论“专题阶段可接受，R1 融合时统一批处理”，本专题仅在新增原型数据处标注【原型实测·开发机】与 EV-P 号段，未对全文补戳。
