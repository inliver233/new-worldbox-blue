# 专题 17 修订日志（theme-17-fix-log）

> 依据：主进程审校修订要求 R2-05/R2-06（专题审校第 2 轮）；核对材料：`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,debate.md,verdict.md}`、`synthesis/CONFLICT_ADJUDICATION.md` §E/C-04、`synthesis/blueprint/prototype-results.md:80-171`（§script-bench）、`synthesis/blueprint/PERF_BUDGET.md`、`synthesis/blueprint/evidence-ledger.md`、`synthesis/blueprint/CONTRACTS-R0.md`。日期：2026-12-17。

## 改动清单

1. **P0 过时表述“I-01 目录为空/未产出”已更新（`17-llm-agent-world-sim.md` 覆盖缺口第 7 条）**
   - 改为：I-01 已产出并裁决——`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,debate.md,verdict.md}`；方案 B：数据 DSL + Mod 数据 overlay + 类型/文档级端口预留，**不建 `wb_script`、不公开 ABI**；C-lite deferred、D deferred；见 `CONFLICT_ADJUDICATION.md` §E/C-04 与 `verdict.md`。脚本 API 边界以该 verdict 与专题 06 S6 为准。
   - 同条补入 `prototype/script-bench` 现状：结果已在 `prototype-results.md:80-171`；`PERF_BUDGET.md:78` 仍写“不存在”、`evidence-ledger.md:392` 仍记“尚未分配 EV-P 号”（`PERF_BUDGET.md:115` 预留 EV-P25…P28）；`CONTRACTS-R0.md` 仍列 `wb_script` CRATE-06、GATE-13“待激活（script-bench 不存在）”与 `R0-OPEN-05`，建议 R0/PERF/ledger owner 同步。
2. **P0 补入 script-bench 实测与成本含义（`17-llm-agent-world-sim.md` 共识 10 末尾新增“补充实测”段）**
   - 数字：单次 `think` Rhai 1.27 16.17 µs / wasmi 2.0.6 0.418 µs / wasmtime 51 0.149 µs；N=4,000 次/tick 73.50 / 1.474 / 0.573 ms（4 ms 预算的 1837% / 36.9% / 14.3%）；wasm 每实体实例常驻 69.6–79.2 KiB（按每实体实例不可行）。锚点：`synthesis/blueprint/prototype-results.md:80-171`、`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`。
   - 结论：连“决策边界脚本”都需错峰/预算/共享实例，LLM 更不应进入每 tick 热路径；引用时保留原型口径并注明 EV-P 尚未登记。
3. **P0 与 CONTRACTS-R0 的 LLM 条款对齐核验（`17-llm-agent-world-sim.md` 共识 1 末尾新增“与 CONTRACTS-R0 对齐核验”段）**
   - 逐条核对一致：`C-02/SYS-0084`（`NARRATIVE`：LLM 提案只经 `Command`/裁决、输出进段 21、不进 `world_hash`、无 LLM 时模板 fallback）；`C-03/CRATE-12`（`wb_narrative` 依赖 `wb_core/wb_api/wb_save`、不依赖 `wb_sim` 内部、不持世界锁、默认 feature 关闭）；`C-03/TYPE-15`（`Issuer::Narrative(NarrativeId)`；`Command` 为唯一世界写入口）；`C-03/SAVE-14`（`Fact` 进哈希、`Narrative` 文本不在此）；`C-03/SAVE-21`（`narrative_log` 字段与 `NarrativeRecord` 完全一致，不进 `world_hash` 但进整档校验）；`C-03/SAVE-22`（`external_inputs {seq,tick,kind:Llm/Manual/Patch,prompt_hash,body}`；本专题 `ExternalInput` 的 `task` 可并入 `body` 或作为元数据）；`C-04/GATE-15`（D9 回放等式与 `world_hash`/`NarrativeLog` 哈希一致）。
   - 不一致/待更新点（非 LLM 条款）：R0 仍保留 `wb_script` CRATE-06（VM 仅 P3 可选）、`C-04/GATE-13`“待激活（script-bench 不存在）”、`R0-OPEN-05` 仍称脚本实测依赖 `script-bench`；与 I-01 方案 B（不建 `wb_script`）及 script-bench 已出数不一致，建议 R0 owner 同步。本专题 LLM 裁决不受影响。
4. **P1 附录索引更新（`17-llm-agent-world-sim.md` 详实附录索引）**
   - 删除“`synthesis/ideas/I-01-scriptable-creature-api/`（当前为空目录，未采到内容）”表述；改为列出 I-01 的 `exploration.md/debate.md/verdict.md`（方案 B）与 `I-02-tiny-decision-models/verdict.md`（另一项，不在本专题范围）。
   - 新增蓝图材料行：`prototype-results.md`（§sim-core、§script-bench）、`PERF_BUDGET.md`（EV-P01…P16；EV-P25…P28 预留）、`evidence-ledger.md`（v1.1）、`CONTRACTS-R0.md`（C-02/SYS-0084、C-03/CRATE-12、TYPE-15、SAVE-14/21/22、C-04/GATE-15）。
5. **Agent Note 核查（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-17-llm-agent-world-sim.md`）**
   - 全文 grep 无 I-01/“为空/未产出”/script-bench 过时表述，无需改动；重跑 verify 通过。

## 核对中发现的材料不一致（供主进程裁决/转交 owner）

- 协调消息所指 `synthesis/ideas/I-01-tiny-decision-models/verdict.md` 实际不存在；I-01 目录为 `synthesis/ideas/I-01-scriptable-creature-api/`，`I-02-tiny-decision-models` 是另一个 Ideas Lab 条目。本专题按实际路径引用。
- 协调消息称 `PERF_BUDGET.md`/`evidence-ledger.md` 已有 script-bench 正式数字；截至本次核对（文件 mtime 18:30/19:04）：`PERF_BUDGET.md:78` 仍写 `prototype/script-bench` “不存在”、`:241` GAP-P03 仍为“原型不存在”；`evidence-ledger.md:392/425` 明确“script-bench 尚未分配 EV-P 号”，`PERF_BUDGET.md:115` 仅预留 EV-P25…P28。故正文按 `prototype-results.md:80-171` 引用，并注明 EV-P 待登记。
- `CONTRACTS-R0.md` 的 LLM 条款与本专题一致；其 `wb_script` CRATE-06/GATE-13/R0-OPEN-05 未随 I-01 方案 B 与 script-bench 结果更新（非本专题修订范围）。

## 验证

- 残余过时表述检索：主文与 Note 中 `为空目录|未采到|当前为空|未产出|I-01 目录当前为空` 0 命中（`不存在` 仅用于“目标不存在/发明不存在的实体”等非过时语义）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → 通过（`ok: ... note(s) tree and relative links verified`）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → 通过（`ok: ... note(s) verified`）。
