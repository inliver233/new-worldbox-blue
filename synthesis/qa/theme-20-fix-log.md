# 专题 20 修订日志（theme-20-fix-log）

> 依据：`synthesis/qa/theme-review-round2.md`（R2-04、R2-05、R2-13、R2-16、R2-17、R2-20、R2-22）；主进程最新口径 `synthesis/blueprint/SHARED_CONTEXT.md`（D-02、D-06、D-10）、`synthesis/blueprint/CONTRACTS-R0.md`（C-03 硬规则⑥ LOD 由持久状态分区、⑧ L1/L2/L3；C-04/GATE-03；C-03/SAVE-10）、`synthesis/blueprint/PERF_BUDGET.md`（v1.0）、`synthesis/blueprint/evidence-ledger.md`（v1.1）、`synthesis/blueprint/prototype-results.md`（2026-12-17）、`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`。日期：2026-12-17。

## 改动清单

1. **R2-22 Mindustry 流场预算 12 ms/30 FPS → 8 ms/60 Hz（主文冲突 5 反方 L183）**
   - 改为“后台寻路流场预算 `maxUpdate = 8 ms`、`updateFPS = 60`（`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26-28` 源码核验；旧报告写 12 ms/30 FPS 已按 D-06 纠偏）”，与 `07-pathfinding-spatial-index` 参数表、`11-performance-parallel-gpu` 表 B 一致。
   - 已回读 `repos/12-mindustry/core/src/mindustry/ai/Pathfinder.java:26-28`：`maxUpdate = Time.millisToNanos(8)`、`updateFPS = 60`。
   - 主文/附录/Note 中其余“12 ms”仅保留在上述“旧报告写 12 ms/30 FPS 已纠偏”的说明里；不再有旧口径断言。

2. **R2-05 D-10 对齐：回链 `prototype-results.md` / `PERF_BUDGET.md` / EV-P，删除过时缺口（主文 C13、MUST-4、SHOULD-3、NICE-4、覆盖缺口、附录索引；附录 D2；Note Problem/Decision）**
   - `C13` 机制新增“自研数字口径（D-10）”：唯一来源 `PERF_BUDGET.md`（v1.0，EV-P01…P16、GAP-P01…P20）与 `evidence-ledger.md`（v1.1 §7.2）；底稿 `prototype-results.md` 已产出 `sim-core`、`script-bench`，`render-demo` 未出数、`wb_headless bench` 未建，不得引用渲染数字。新增 `【原型实测·开发机】`（i7-12700H/20T、Win11、rustc 1.100.1 release、3 次中位、约 50% 后台负载，`[波动]` 仅按量级）与 `[原型未迁移]`（DR-06，不作验收阈值）限定语。
   - `C13` 为什么补入实测：EV-P01 CA 1024² 1.79 ms/tick（占 4 ms 单步预算 44.8%）、EV-P02 2048² 7.74 ms/tick（占 8 ms 整步预算 96.8%）、EV-P03 脏块跳过 0.408/0.080/0.773 ms、EV-P14 存档 10 万实体 5.34 MiB 编/解 1.22/1.38 ms（FNV-1a 另 5.52 ms，应改 CRC32/blake3）、EV-P15 相位分组 0.103 ms vs 全量 0.705 ms、EV-P10/P11 A* 8.6 µs/381 µs、EV-P12 流场 256² 1.96 ms、EV-P05 8T 4.65–5.25×、EV-P16 正确性汇总；`script-bench` 尚未分配 EV-P 号（预留 EV-P25…P28）。
   - `MUST-4` 增引 `EV-P16`（跳过==全量、并行 1/2/4/8/20==串行、调度 B==C==D 逐字节一致，`【原型实测·开发机】` `[原型未迁移]`）；`SHOULD-3` 增“数字回链 `PERF_BUDGET.md`/`evidence-ledger.md` §7.2 并带状态戳；`prototype-results.md` 已产出 sim-core/script-bench，render-demo 未出数”。
   - `覆盖缺口` 新增“原型实测与数字口径（R2-05 修订）”条目：明确此前“仅引 evidence-ledger 历史 EV 行、未回链原型实测”属过时缺口，现统一按 D-10 口径；另修正“未运行任何项目”为“未运行任何被调研的参考项目”，并补“R2 修订后仍存的核验边界”（GAP-P01…P20、render-demo/EV-P17…P24 预留、script-bench/EV-P25…P28 预留、EV-P01/P02 为简化 CA 非生产 16 B 热层、须带 `[原型未迁移]`）；“需后续核验”补入 ⑥ 渲染/整机基线。
   - `附录索引` 增加 `prototype-results.md`、`PERF_BUDGET.md`、`evidence-ledger.md` v1.1、`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`I-01 verdict.md` 与 `CONFLICT_ADJUDICATION.md`；附录 D2 增加“性能数字回链 PERF_BUDGET/EV-P 并带状态戳”检查项。
   - Agent Note 的 Problem 增补原型实测（EV-P01/P02 等）与 D-10 口径；Decision 第 2 条补“基准回链 `PERF_BUDGET.md`/EV-P；`prototype-results.md` 已产出 sim-core/script-bench，render-demo 未出数”。
   - 注：原文并无“prototype-results 未产出/为空”的明文句子；本轮按 R2-05 把该文件与 PERF_BUDGET/EV-P 正式回链，并改写“未运行任何项目”等易被读成过时陈述的措辞。

3. **C-03/D-02 LOD 由持久模拟状态分区决定，不得由渲染相机决定（主文 P3 T3、坑 46、测试策略 3、R-04）**
   - P3 `T3 确定性` 行：改为“双实例逐 tick、线程数/批大小无关；相机/镜头/UI 不改变模型状态（LOD 档位由持久模拟状态分区决定，C-03 硬规则⑥；禁止渲染相机决定 LOD）”。
   - 坑 46 标题补“以及把 LOD 交给渲染镜头”，规避补“LOD 档位由持久模拟状态分区（`Loaded/Settled/Periphery/Background`，C-03/SAVE-10 与场景档）固定或随存档保存，不得由渲染相机临时决定（C-03 硬规则⑥、D-02）”，并注 `10/15` 的旧“视野内/镜头内”口径已被 R2-08/R2-22 修订。
   - 测试策略 3 增“LOD 档位由持久模拟状态分区（`Loaded/Settled/Periphery/Background`）固定或随存档保存并带迟滞（C-03 硬规则⑥、D-02/SAVE-10）”；风险 R-04 缓解改为“冻结 D-02 确定性分级（L1 硬门禁/L2 跨平台/L3 全定点）与浮点白名单；LOD 档位由持久状态分区决定（C-03 硬规则⑥）”。
   - 已检索主文/附录/Note：不存在“按渲染镜头/视野内定 LOD”的肯定表述；坑 46 仅以“曾…违背 C-03”的反例方式出现。

4. **R2-04 I-01 §E 对齐：NICE-4 脚本沙箱改 deferred（主文 NICE-4、决策树、C8；Note Decision 7）**
   - `NICE-4` 改写为“脚本沙箱（deferred，不在蓝图阶段动工）”：B（数据 DSL + Mod overlay + 类型/文档级端口预留）adopted；C-lite（Rhai/Luau/WASM 等可选沙箱脚本层）deferred——不创建 `wb_script` crate、不公开 ABI、不承诺兼容，仅保留 `wb_api` 的 `Observation/Intent/Effect` 纯类型与 H01–H19 订阅点及重访触发条件（P1 闭环稳定 + 数据 DSL schema v1 冻结 + ≥5 个真实用例 + `script-bench` 显示 0.2–0.4 ms/4 ms 预算内可验证 + 6–9 人周独立排期），重访须遵守 C-04 五条硬约束；引 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 与 `prototype-results.md` 的 script-bench 量级（Rhai ≈16–18 µs/次、wasmi 0.42 µs、wasmtime 0.13–0.15 µs；1000 单位/刻 Rhai 16.8 ms vs wasmi 0.445 ms，`【原型实测·开发机】` `[原型未迁移]`）。
   - 决策树脚本分支改为“数据 DSL + Mod overlay + 类型/文档级端口预留（I-01 §E：B adopted；脚本 VM 为 C-lite deferred，不建 `wb_script`、不公开 ABI）”；C8 代价/适用条件同步为“脚本 VM 若未来重访有安全与性能代价”“首版 deferred，仅保留类型/文档级端口预留与重访触发条件”；Note Decision 7 同步为 deferred 措辞。

5. **R2-16 术语命名：测试层 L0–L9 → T0–T9；确定性承诺统一 D-02 的 L1/L2/L3（主文 P3、决策矩阵、测试策略 1、R-04；MUST-4；Note）**
   - `P3 测试金字塔 T0–T9 矩阵（T=测试层；确定性分级另用 D-02 的 L1/L2/L3，避免命名冲突）`，表内 10 行全部改为 `T0…T9`；决策矩阵“L0–L6 + 确定性”改“T0–T6 + 确定性（L1 硬门禁）”；测试策略 1 改“T0–T9…verify 跑 T0–T4 + T6…夜跑 T5/T7/T8…发布门 T9。确定性分级统一用 D-02 的 L1/L2/L3”。
   - R-04 的“冻结 Tier 0/1 确定性承诺”改为“冻结 D-02 确定性分级承诺（L1 硬门禁 / L2 跨平台 / L3 全定点）与浮点白名单”。
   - MUST-4 的“（C-02 基线 A）”改为 D-02 口径“L1 同构建×同平台×同种子×同线程数逐字节一致（硬门禁）+ L2 跨平台一致（目标，需查表/自研 sqrt 夹具）+ L3 全定点（仅联机锁步/哈希失败时对热点启用）”（引 `CONTRACTS-R0.md` C-03 硬规则⑧与 C-04/GATE-03）。Note Consequences 与重访信号中的“M13 选项”“C-02 方案 B”同步改为“D-02 的 L3 全定点（仅联机锁步/哈希失败时对热点启用；CONTRACTS-R0 C-03 硬规则⑧）”。
   - “前作 `14` L7”改为“前作 L-07”，避免与测试层/确定性分级混淆。

6. **R2-17 术语纠偏：“确定性帧同步”→“锁步（Lockstep）”（主文坑 35）**
   - 改写为“**同步随机种子当锁步（Lockstep）** — `12-mindustry` 作者注释‘far from a guarantee’（状态同步，非锁步）；`34` 明确不是确定性锁步（主机权威状态同步）。规避：要么锁步（Lockstep）+ 确定性三件套，要么服务端权威状态同步；不混用。”与 SHARED_CONTEXT D-04/专题 14 一致。

7. **R2-13 非规范锚点回填（主文、附录、Note）**
   - 主文数字前缀 3 处：`31:InstalledMod.cs:80-84` → `31-neomodloader:services/InstalledMod.cs:80-84`；`33:DegenerateCityGuardPatch.cs:9-16` → `33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`；`33:ZhuluSnapshot.cs:13-16` → `33-zhulu-rebuild:Scripts/Persistence/ZhuluSnapshot.cs:13-16`。
   - 主文省略路径 2 处（P7 来源与 MUST-6）：`12-mindustry:annotations/.../EntityIO.java:47-60` → `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60`；附录 B 第 41 条同一路径同步回填。
   - Note 数字前缀 3 处（备选 3）：`31:services/InstalledMod.cs:80-84`、`33:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`、`32:docs/game-api-notes.md:326-336` → 补全为 `31-neomodloader:…`、`33-zhulu-rebuild:…`、`32-worldbox-mcp:…`。
   - 回读确认：`repos/33-zhulu-rebuild/Scripts/Persistence/ZhuluSnapshot.cs:13-16`、`repos/12-mindustry/annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60` 均存在。

8. **R2-20 附录锚点格式说明（可选，附录 B 头部）**
   - 附录 B 头部加“格式说明（R2-20）：本表沿用 `id/path:line` 写法，与主文 `project_id:path:line` 等价（`id` 即 `project_id`、路径相对 `repos/<id>/`；同项目后续条目省略 `id/` 前缀）”。

## 验证

- 重跑 Agent Note 门禁：
  - `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
  - `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 残留扫描（主文/附录/Note）：`Tier`、`L0–L9`、`帧同步`、`C-02 基线`、`C-02 方案`、`M13`、`.../` 省略路径、`NN:` 数字前缀 均为 0 处。
- 关键口径确认：主文引用 `PERF_BUDGET` 9 处、`EV-P` 系列 42 处（覆盖 EV-P01/02/03/05/10/12/14/15/16/17/25/28，含预留说明）；Mindustry 8 ms/60 Hz 已带源码锚点；LOD 相关表述统一为“由持久模拟状态分区固定或随存档保存，不得由渲染相机决定”。
- 文件计数（修订后）：主文约 19,495 中文字（83,880 字符，760 行）；附录约 4,153 中文字（22,082 字符，191 行）；Note 约 3,537 中文字（11,290 字符，68 行）。

## 残余与待主进程

- `script-bench` 结果尚未分配 EV-P 号（`evidence-ledger.md` §7.2 标“尚未登记”，预留 EV-P25…P28）；`render-demo` 未出数（EV-P17…EV-P24 预留）——凡未分配/未出数处本专题均未引用具体数字为阈值。
- `PERF_BUDGET.md` 的 GAP-P01…P20 仍待生产实现实测；本专题只引 EV-P01…P16 与 `prototype-results.md` 已列入的实测数字，并全部带状态戳/限定语。
- 术语表若统一登记测试层命名（建议 T0–T9），可由主进程在 `synthesis/TERMINOLOGY_GLOSSARY.md` 同步；本专题已按 T0–T9 与 D-02 的 L1/L2/L3 分开书写。
