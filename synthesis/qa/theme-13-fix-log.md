# 专题 13 修订日志（theme-13-fix-log）

> 依据：`synthesis/qa/theme-review-round2.md` R2-04（P1）、R2-03（P1，段号待复核）、R2-05（过时引用）；主进程裁决：`synthesis/CONFLICT_ADJUDICATION.md` §E I-01（B adopted；C-lite/D deferred）、§C-04/D-09；`synthesis/blueprint/CONTRACTS-R0.md` v0.1〔R0:C-03/SAVE-17/19/20〕；`synthesis/blueprint/prototype-results.md` §sim-core / §script-bench。日期：2026-12-17。

## 改动清单

1. **P1 R2-04：WASM/脚本化 mod 运行时改标 deferred（`synthesis/themes/13-data-driven-modding-reverse.md`）**
   - 头注追加“修订（R2-04，2026-12-17）：WASM/脚本化 mod 运行时按 I-01 裁决标 **deferred**（不建 `wb_script`、不在蓝图书范围，见 §F1、§P8）；存档段 20 对齐 `CONTRACTS-R0` v0.1〔R0:C-03/SAVE-20〕”。
   - 一句话结论：由“脚本与热重载分级开放”改为“脚本运行时 deferred，热重载分级开放”（仍 ≤80 字符）。
   - 执行摘要（≤600 字符，实测 597）：裁决句改为“P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集规则 DSL（I-01 B），WASM/脚本化 mod 运行时标 deferred（不建 `wb_script`、不在蓝图书范围）”。
   - C5：结论改为“蓝图阶段不设脚本层”，适用范围改为“P0–P2 仅数据驱动 + 闭集行为 DSL；WASM/脚本化 mod 运行时 deferred（远期可选，不在蓝图书范围；重访触发条件：P2 完成后有明确性能/安全需求实测）”；代价条补 `prototype/script-bench` 实测数据（wasmi ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs/调用）。
   - F1③：由“脚本 = P3 可选 WASM（WIT host imports、fuel、内存上限、禁 WASI fs/net/env）”改为“脚本 = **deferred（远期可选，不在蓝图书范围）**：不建 `wb_script` crate、不公开 ABI、不引入 WASM 脚本运行时，仅在 `wb_api` 预留 `AgentFacts/Observation/Intent/Effect` 与 H01–H19 端口；重访触发条件 = P2 完成后有明确性能/安全需求实测 + I-01 verdict 四项条件；若重访须遵守 C-04 五条硬约束”；WASM 设计（WIT host imports、fuel、内存上限、禁 WASI fs/net/env）降为“deferred 设计草案（§P8）”。保留反方 B 的全部调研证据。
   - P8：标题改“【deferred，不在蓝图书范围】脚本契约草案（若重访时适用）”，加 deferred 声明与 `prototype/script-bench` 实测数字（含 wasmi 首调惰性翻译 2905 fuel 坑）。
   - 数据格式与脚本方案对比表：标题加“脚本方案为 deferred/调研参考，不进入蓝图实施范围”；WASM 行结论改 **deferred**，Lua 行结论改“不推荐；deferred 范畴”；表后加说明。
   - 决策树：删去“受限 Lua 子集（仅单机）”与“WASM（P3…）”两条分支，改为“蓝图阶段不支持脚本：先提需求到引擎内建动作/条件表，或登记为 deferred 重访记录（不建 `wb_script`、不公开 ABI、不引入 WASM 运行时；重访触发条件：P2 完成后有明确性能/安全需求实测）”。
   - 决策矩阵：列头改“受限 Lua（deferred）/WASM（deferred）”，WASM 列全部改 `⏸ deferred`（保留“若重访：模块哈希+fuel”备注），表下加 `⏸ deferred` 定义与重访触发条件。
   - 按维度推荐表“脚本”行：首选改“蓝图阶段无脚本：P0–P2 数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集 `ActionSpec` 规则 DSL（I-01 B）”，备选改“WASM/Rhai/Luau 沙箱脚本（deferred；重访触发条件见 F1）”，明确不做列补“蓝图阶段不建 `wb_script` crate、不公开 ABI”。
   - 行动项：Nice 标题注明“其中脚本项为 deferred，不进入蓝图实施范围”；N1 改为“【deferred】WASM 脚本沙箱（远期可选，不在蓝图书范围；不建 `wb_script` crate、不公开 ABI）”，补 `prototype/script-bench` 数字与重访条件；N2 改为“【deferred 参考】受限 Lua 子集（不推荐；仅重访时评估）”。
   - 其他同步：P3 钩子伪代码注释“默认 2 ms 等效（脚本层 deferred；重访时用 WASM fuel）”；P6 `rule_hash` 去掉脚本字节码项并注“脚本层 deferred：仅重访时追加”；M3 `rule_hash` 表述同步；避坑 14 规避句加“（脚本层已 deferred，若重访适用）”；覆盖缺口新增“**deferred 事项**”段（列出 §P8/N1/N2/对比表与决策矩阵 WASM/Lua 行仅作调研证据与重访草案保留，重访触发条件统一表述）；附录索引 P8 标注 deferred，并补 `I-01 verdict`、`CONFLICT_ADJUDICATION` §C-04/D-09、`CONTRACTS-R0` v0.1、`prototype-results.md`、`theme-review-round2.md` R2-04、本 fix-log 索引。

2. **P1 R2-05：过时引用更新（`prototype-results.md` 已产出 sim-core / script-bench）**
   - 覆盖缺口第 4 条：原“WASM 跨平台浮点确定性与 fuel 计量未实测”改为：`prototype/script-bench`（`synthesis/blueprint/prototype-results.md` §script-bench，2026-12-17）已实测 wasmi/wasmtime/Rhai 调用延迟、fuel/ops 限额与单机同进程/跨进程逐位一致（wasmi ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs/调用；wasmi 首调惰性翻译额外 2905 fuel）；wasmtime JIT 跨 CPU/跨平台逐位一致、WASI 沙箱边界与真实 `WorldView` 编码成本仍 `[待验证]`；`prototype/sim-core` 微基准已产出（CA 1024² 1.79 ms/tick、空间哈希 ≈1 µs/查询、存档编解码 6.7/6.9 ms per 10 万实体）。
   - 覆盖缺口第 7 条：改为“被调研项目均未编译/运行……自研仅 `prototype/sim-core` 与 `prototype/script-bench` 有实测（`synthesis/blueprint/prototype-results.md`，2026-12-17）”。
   - C5 / F1 / P8 / N1 引用脚本基准数字均标注来源 `synthesis/blueprint/prototype-results.md` §script-bench。

3. **P1 R2-03：存档段号/`mod_data` 对齐 `CONTRACTS-R0`（当前 v0.1）**
   - F3 裁决建议：对齐 〔R0:C-03/SAVE-20〕，结构写为 `BTreeMap<ModId, ModData{schema_version: u32, state: BTreeMap<String, Vec<u8>>}>`；按 R0 表约束④ 改为“`mod_data` 不直接混入 `world_hash`、全部进入 `file_hash`（整档校验）；仅登记为‘影响模拟’的键经注册槽进哈希、展示类不进”；补引〔R0:C-03/SAVE-17〕`mods`、〔R0:C-03/SAVE-19〕`patches`。
   - 决策矩阵“存档内 Mod 状态”行与 M6 行动项同步（M6 标题加“对齐 `CONTRACTS-R0` v0.1〔R0:C-03/SAVE-20〕”）；Agent Note 第 6 条同步。
   - **段号待 v0.2 复核**：`CONTRACTS-R0.md` 当前仍为 v0.1（已含段 20 `mod_data`、段 17 `mods`、段 19 `patches`），本次仅按 v0.1 引用对齐；若 v0.2 调整段号/字段结构，以新版为准再复核。

4. **Agent Note 同步（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-13-data-driven-modding-reverse.md`）**
   - 首段总述：由“WASM 沙箱列 P3”改为“P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子），WASM/脚本化 mod 运行时 deferred（远期可选，不在蓝图书范围，不建 `wb_script`、不公开 ABI；重访触发条件：P2 完成后有明确性能/安全需求实测）”。
   - 第 3 条 `rule_hash` 去脚本字节码项并注 deferred；第 6 条对齐 R0 v0.1 段 20/17/19 与哈希规则；第 7 条改写为“脚本边界（deferred）”，保留原调研依据作重访草案并补 `prototype/script-bench` 证据；适用边界句同步。
   - 备选 2 标题加“裁决：不采纳——脚本层 deferred（I-01 verdict：B adopted、C-lite/D deferred）”，否定理由末句改 deferred；收益/代价/重访信号同步（重访条件改为 P2 完成后有明确性能/安全需求实测 + I-01 四项条件）。

5. **关联登记（仅追加，不改他人行）**
   - `synthesis/blueprint/INBOX.md` 追加 1 条 `from=theme-13 type=correction`（R2-04 修订与 R0 v0.1 对齐结果）。
   - `synthesis/themes/EXTRA_INDEX.md` 的专题 13 两行描述更新（注明 R2-04 修订；正文约 18,000 中文字、Note 约 3,000 中文字）。

## 验证

- 一句话结论：80 字符（≤80）；执行摘要：597 字符（≤600）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 报告结构自检：代码围栏偶数（16）；锚点行 108（A26+B18+C19+D13+E32，无重复）；共识 C1–C16、冲突 F1–F6、伪代码 P1–P8、坑 19 条、行动项 M1–M7/S1–S6/N1–N5 完整。
- 残余 `P3` 提法核对：仅保留“分发治理（P3）”等阶段编号，不再出现“P3 可选 WASM / P3 WASM / P3 脚本试点”；残余 `WASM` 字样均位于 deferred 声明、调研证据或闭源宿主参考语境。
- `grep -c "wb_script" synthesis/themes/13-data-driven-modding-reverse.md`：均处于“不建 `wb_script`”或 deferred 语境；`CONTRACTS-R0.md` 版本确认：v0.1（头部）。

## v0.2 对齐完成（2026-12-17 晚，主进程补充指示）

> `synthesis/blueprint/CONTRACTS-R0.md` 已更新为 **v0.2**（2026-12-17 19:07，§3.4 `C-03/SAVE-*` 段 0–22 最终表）；`synthesis/blueprint/SHARED_CONTEXT.md` §9 新增 M-01…M-06。下列修改替代上文第 3 条中“按 v0.1 引用”的口径。

1. **存档段号改为引用 R0 v0.2 SAVE 表行号，不写死数字**（`synthesis/themes/13-data-driven-modding-reverse.md`）
   - 头注：改为“存档段号一律引 `CONTRACTS-R0` v0.2 SAVE 表行号〔R0:C-03/SAVE-17/19/20〕、不写死数字；并采纳 `SHARED_CONTEXT.md` §9 M-04（规则原子以 `wb_data::dsl::atoms` 为单一真源）与 M-05（WASM 若启用 wasmi 为确定性默认后端）”。
   - C13 适用条件：“固定预留 `mod_data` 段并进 `world_hash`”改为“固定预留 `mod_data` 段（〔R0:C-03/SAVE-20〕；不直接混入 `world_hash`、全部进入 `file_hash`，仅登记为影响模拟的注册槽键进哈希）”。
   - F3 裁决建议：删除“段 20/段 17/段 19”硬编码，改为“固定 **`mod_data` 段**，对齐 `CONTRACTS-R0` v0.2 SAVE 表〔R0:C-03/SAVE-20〕（段号以 R0 `C-03/SAVE-*` 表行为准，不写死数字）”；Mod pin/SystemId 归 `mods` 行〔R0:C-03/SAVE-17〕、补丁来源/摘要归 `patches` 行〔R0:C-03/SAVE-19〕。
   - 执行摘要、决策矩阵“存档内 Mod 状态”行、M6 行动项、附录索引：统一为 R0 v0.2 SAVE 表行号（`〔R0:C-03/SAVE-20〕`、`〔R0:C-03/SAVE-17/19/20〕`），不再写“段 20”；M6 标题改为“`mod_data` 存档段 + 未知保留”。
   - Agent Note：首段、第 6 条、备选 4 结语同步（`mod_data` 段 + 〔R0:C-03/SAVE-20〕/17/19；段号不写死）。
2. **采纳 `SHARED_CONTEXT.md` §9 新增裁决**
   - **M-04**：C5 结论与 F1② 补“规则原子以 `wb_data::dsl::atoms` 为单一真源（`SHARED_CONTEXT.md` §9 M-04）”；Agent Note 首段与第 7 条同步。
   - **M-05**：覆盖缺口“deferred 事项”段与 P8 补“若 P3 可选 WASM mod 运行时启用：wasmi 为确定性默认后端，wasmtime 仅离线/竞技场加速，Rhai 仅点缀（≤~20 次/tick），0.4 ms 子预算仅作 P3 条件性预留、不进 13/23 主线预算”；Agent Note 第 7 条同步。主线仍为数据 DSL（不建 `wb_script`；脚本化 mod 运行时 deferred），verdict B 不变。
3. **复核状态**：段号以 R0 v0.2 §3.4 `C-03/SAVE-*`（0–22）为最终；本报告/Note 内已无硬编码存档段号（仅保留“阶段 0–5 加载管线”“P2/P3 里程碑”等非段号表述）。`wb_data` 名称不变、`wb_script` 保留不创建。

## 验证（v0.2 对齐后）

- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 一句话结论 80 字符（≤80）；执行摘要 595 字符（≤600）；代码围栏 16（偶数）；锚点行 108（无重复）；`CONTRACTS-R0` v0.1 残留引用 0（报告/Note 均已改引 v0.2）。
