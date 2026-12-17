# ext-research-proc-narrative-text 摘要（阶段存档·暂停待续，2026-12-18）

> **状态**：⏸ 暂停（主进程「收尾」通知）。已完成约 25%：本地材料（22 §1–§7、24 §0–§8、21 §5.2/§5.7、CONTENT_WORLD_LORE §4.5/§5.3/§5.4/§6、LN 摘要、I-05/I-06 debate、CONTENT_ONBOARDING 要点）已读；第一批 Rust 生态外部来源已核实（crates.io/GitHub API，`[实证]`）；范围 1–7 外部核验未完成；TX 8 条（目标 ≥15）、Q-TX 5 条；正文约 3,000 汉字（目标 ≥5,000）。文件均为完整可读的阶段稿，非半写。

**已核实要点（2026-12-18 `[实证]`）**
- Tracery：`galaxykate/tracery` ★2,226，Apache-2.0，2024-11-03 更新；Rust `tracery` 0.2.1（2021-04-24，停更）→ 只借语法思想，展开器自研并注入 `stream(seed, sys, entity, tick, salt)`，深度/长度/次数熔断。
- Yarn Spinner：核心 ★2,897（MIT，2026-12-15），有 `YarnSpinner-Rust` ★300（Apache-2.0，2026-11-18）；ink ★5,148（MIT），仅 `inkling` Rust 实现（★43，2021 停更）→ 均为对话脚本 VM，与 I-01 裁决 B（不建 `wb_script`）冲突，不采纳为运行时。
- Rust 模板/本地化：`fluent` 0.17.0（2025-05-23）、`fluent-bundle` 0.16.0、`unic-langid` 0.9.6 → 预留为多语言复数/性别子集首选；`minijinja` 3.1.0 只作构建期工装；运行期用自研 `{arg}` 渲染并与 22 章 `RenderedText` 对齐。
- 确定性随机：`rand_chacha` 0.10.0（2026-02-02）、`rand_pcg` 0.10.3（2026-11-18）作为 `stream(seed,…)` 底层。

**初步结构**：`barks.ron` 最小 schema（trigger/conditions/weight/cooldown 主体+全局/variants≤4/priority/channel/speaker/tone）；Tracery 风格语法子集用于童谣谶语；7 个闭集口传失真操作符（Exaggerate/SwapRole/Apotheosize/DropDetail/Conflate/ShiftEra/AddOmens）。

**初步 TX**：TX-01 `tone` 视角模板族统一 `render_event`；TX-02 编年史占位子集校验（`{arg}`/`{arg:plural}`/`{arg:gender}`，禁逻辑）；TX-03 变体环防短期重复；TX-04 新增 `barks.ron`（视图层）；TX-05 童谣语法子集自研展开器；TX-06 `legend_distortion.ron` 闭集操作符+水印；TX-07 21 章末日预言改 `omen_text_key+args` 与四态模板；TX-08 回放字幕模板优先、LLM 旁白只消费已录制 `NarrativeRecord`。

**下一步**：按正文 §5 待续清单补 Valve ResponseRules/Elan Ruskin、Hades/Bastion、RimWorld 语法、DF Legends、CK chronicle、Wildermyth、Caves of Qud、Versu、TTS 合规、谣言/失真模型、LLM 事实保持校验；TX→≥15、正文→≥5,000 字、SOURCES 全量、INBOX 追加 1 条。

文件：`synthesis/blueprint/ext-research-proc-narrative-text.md`、`-SUMMARY.md`、`web_refs/ext-text/SOURCES.md`。
