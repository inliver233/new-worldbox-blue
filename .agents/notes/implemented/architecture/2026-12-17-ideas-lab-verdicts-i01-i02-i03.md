# Agent Note: IDEAS LAB 三项裁决（I-01 数据 DSL、I-02 离线调参权重表、I-03 分阶段内容 API）

Status: implemented

## Problem

用户提出三个可能大幅扩展游戏可拓展性与生物智能的设想：① 为生物/聚落/国家提供可编程行为脚本 API，甚至支持编程对抗玩法；② 接入极小快速决策模型作为生物“直觉”层；③ 建立完备的内容 API 体系。三者分别触及 AI 分层、Mod/脚本沙箱、性能预算、内容规模化与确定性边界，若不经过调研、正反辩论与正式裁决，R1 的 05/13/20/23/24 章会出现“各章按自己理解写脚本层/神经推理/内容平台”的漂移——事实上 D-09、CONTRACTS-R0 v0.1 的 `SYS-0004`/`CRATE-06`/`GATE-13` 与 R1 简报已按“`wb_script` 在建脚本层”书写，与 C-04 的五条硬约束和 4 ms 单步预算冲突，被红队列为 P0。

## Decision

主进程设立 `synthesis/ideas/`（IDEAS LAB），按“立项登记 → 探索 → 正反辩论 → 主进程裁决 → 决策笔记与蓝图回填”流程处理，三项裁决（2026-12-17，`CONFLICT_ADJUDICATION.md` §E）均已落地并回填 `CONTRACTS-R0` v0.2 §3.1.1 与 R1 章节口径：

### I-01 生物行为脚本 / 可编程 API：方案 B adopted，C-lite 与 D deferred

- **立即执行（B）**：生物/规则行为以内置**数据 DSL**（RON `RuleDef`：`trigger → when → then`，条件/权重/效果/元数据 schema 化）与 **Mod 数据 overlay**（追加/覆盖/继承，校验 + 版本化）承载；在 `wb_api` 预留 `AgentFacts/Observation/Intent/Effect` 纯类型与事件订阅点 H01–H19。所有规则求值遵守 C-04 五条硬约束：脚本只扩展四类（条件纯函数/权重数据/事务 Effect 回调/元数据注册）、不进每 tick 核心热路径、不直接改世界不持实体引用（只读快照 + `derive_seed` 派生 RNG + 事务 Effect 可回滚 + 限时限调用沙箱与降级）、VM 选型蓝图阶段只做离线评估。
- **保留不创建（C-lite）**：不建 `wb_script` crate、不公开 ABI、不承诺兼容；蓝图只保留附录草案与触发条件。重访条件（全部满足才评估）：核心玩法闭环（P1）稳定且数据 DSL schema v1 冻结；出现 ≥5 个 DSL 无法表达的真实用例清单；`prototype/script-bench` 证明脚本调用可控制在 0.2–0.4 ms/4 ms 预算内且确定性/回放可验证；具备 6–9 人周独立排期。
- **后置（D）**：编程对抗竞技场（WASM ABI + ELO + 幽灵回放）仅在 C-lite 落地验证后作为独立外围模式，不与核心模拟耦合。
- **WASM 后备口径（M-05）**：若 P3 可选 WASM mod 运行时启用，`wasmi` 为确定性默认后端（可禁浮点、fuel 计量），`wasmtime` 仅离线/竞技场加速；Rhai 仅点缀（≤~20 次/tick）；脚本子预算 0.4 ms 仅作 P3 条件性预留，不进 13/23 主线预算。
- **回填**：05 章明确“脚本不作为核心机制”；13 章写清数据 DSL、Mod overlay、H01–H19 与 `wb_api` 端口，附录保留 C-lite 草案；23 章 Mod 走数据 overlay + 钩子。

### I-02 极小快速决策模型：B0 adopted，B1/C deferred，D rejected

- **立即执行（B0，作为数据/调参机制而非新运行时）**：行为权重、效用曲线与参数系数由**离线工具**（数据表/脚本/可选回归或进化调参）优化后，固化为可读 RON 数据表（5–32 维线性权重/参数向量，归 `wb_data` 的 `weights.ron`/`RuleDef` 扩展）；运行时由纯 Rust 确定性函数求值（整数/Q12 或受控浮点 + 派生种子），**不引入任何推理框架/神经网络运行时**，不建 `wb_intuition` crate；每条权重对应命名考虑项，可输出“理由”以服务“每个生物都有理由”的卖点；失败/缺省回退规则 AI；与数据 DSL 共用加载/校验/`content_hash`。
- **暂缓（B1 小 MLP 手写内核 / C 可选 tract/ONNX 模块）**：蓝图只留“可选直觉层”端口与触发条件（全部满足再评估 2 周 spike）：核心闭环稳定、DSL 冻结、出现规则/线性权重无法覆盖的真实需求 ≥5 例、`prototype/script-bench` 显示推理/调用开销 ≤0.1–0.2 ms/tick 总量级、有 5–12 人周独立排期。
- **否决（D：GPU 批量每生物推理/Transformer/世界模型）**：与“GPU 仅视觉层”的裁决冲突，且 10 Hz 生物循环吞吐瓶颈与收益不匹配。
- **回填**：05 章写“B0 权重数据表 + 确定性求值”与直觉层端口；10 章不改用神经控制器；13/20 章写权重表 schema 与可解释理由输出；24 章 LLM 边界不变。

### I-03 完备内容 API 体系：方案 B 分阶段 adopted，C rejected，D 仅吸收编辑体验

- **P0（立即，I2 实现阶段首个 `wb_data` 里程碑）**：Rust 类型 SSOT（`CreatureDef`/`RuleDef`/`BiomeDef`/`PowerDef`/`ItemDef` 等强类型定义 + RON 序列化）；加载期校验 + `ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）+ 未读字段审计（未知字段拒绝/告警分级）+ 稳定内容 ID + `schema_version` + `content_hash` 分层（source/data/rule_hash）+ 闭集 Patch（append/override/remove）+ 内容加载阶段 0–5（读入→解析→校验→继承/补丁解析→索引构建→冻结哈希）。
- **P1**：生成派生物（ID 常量、JSON Schema、文档/图鉴 Markdown、测试注册表）；Mod overlay 校验与存档段 `mod_data`（段 20）；H01–H19 钩子点与 `wb_api` 四件套；未读字段/版本兼容诊断。
- **P2**：内容 lint、单向 CSV 导入/导出、AST 迁移链（schema/内容/存档/规则四轴版本化）、`SafeFields` 热重载离线原型（仅编辑器模式，回放/联机禁用）。
- **P3**：可视化编辑器后置（借鉴 LDtk/Tiled/Aseprite/JSON Schema 表单体验）；WASM 运行时 deferred。
- **硬约束**：schema 版本号必填；稳定内容 ID 不得复用/改名；确定性 `content_hash`；运行期不执行任意代码；校验错误统一 `ContentDiagnostic`；热重载默认关闭（`NewWorldOnly`）；source/data/rule_hash 三者分离并进存档/回放校验；“600 物种 × 2–5 万规则”须给出索引与求值预算（与 `PERF_BUDGET` / GAP-P17 对齐）。
- **边界**：`wb_data` 不改名 `wb_content`；不使用 `bevy_asset` 作内容主加载器；D 方案（现成工具链/编辑器框架）仅吸收 LDtk/Tiled/Aseprite 与 JSON Schema 的编辑体验；不实现脚本层。

## Alternatives considered

- **I-01 立即实现 C-lite（可选沙箱脚本层 Rhai/Luau/WASM，独立 `wb_script` crate）** — 最强论据是编程对抗品类（Screeps/Robocode/Gladiabots/Halite/Neural MMO）已验证“只读视图 → Intent → 刻末裁决 → 硬预算 → 确定性回放”的骨架，且与本项目架构同构，能给 Mod 作者最大表达力与 UGC 生态。但 C-04 把脚本限制在决策边界四类扩展，与 RuleDef 数据 DSL 能力高度重叠、边际收益有限；预算紧张（CA 1.79 ms + 规则 0.35–0.7 ms，4 ms 步内只余约 1.5 ms，脚本起点 0.1–0.2 ms、硬上限 0.4 ms）；生产级 C-lite 成本 6–9 人周、D 8–16 人周起，外加 ABI/治理/调试黑盒长尾；按“合理最优、不为小部件牺牲整体”先做内容与玩法闭环，故 deferred 并写明四项重访条件。
- **I-01 直接做 D（开放编程竞技场，WASM ABI + ELO + 幽灵回放）** — 最强论据是玩法外延与社区 UGC 潜力最大。但它依赖脚本运行时与 ABI，成本 8–16 人周起且与核心模拟解耦，在 C-lite 验证前立项属于先建平台后找需求，故后置。
- **I-02 立即采用 B1/C（小 MLP 权重表 + 手写内核，或可选 tract/ONNX 模块）** — 最强论据是探索自测 808–6,768 参数 MLP 单次仅 0.10–0.70 µs，非线性可能带来更自然的行为差异。但默认 4 ms 预算已由 CA 与规则求值占满，框架固定调用开销（5 µs/次 × 400 次/刻 ≈ 2 ms）风险远大于计算本身；与数据 DSL 重叠、MLP 非线性收益未验证（E5/E6/E12 未做）；黑箱权重与“每个生物都有理由”卖点冲突；成本与 I-01 C-lite 同量级（5–12 人周+长期维护）。故只采纳可读线性权重表/参数表（B0），B1/C 列触发条件 deferred。
- **I-02 采纳 D（GPU 批量推理 / Decision Transformer / JEPA 世界模型）** — 最强论据是吞吐最高且可支撑海量生物。但 A-02 已裁决 GPU 仅做视觉层；2,000 具名 + 20,000 抽象仅约 400 次决策/tick，GPU 对 tiny MLP 不划算；在线学习/不可复现与确定性门禁冲突；故 rejected。
- **I-03 采纳 C（一步到位完整内容平台：P0–P3 同时建编辑器、热重载、迁移链、Mod 市场）** — 最强论据是“一次建完省得以后反复改 schema/工具链”。但早期 schema 高频变动，过早冻结 `api_version` 与平台层是永久负债；P1 之后的能力并非 MVP 刚需；已有 RON overlay + DSL + 校验研究覆盖约 80% 需求；应按 P0 最小强类型 RON + 诊断 + 稳定 ID/hash 直接支撑 I2 实现，P1/P2/P3 按触发条件逐级叠加，故 rejected。
- **I-03 采纳 D（把 `bevy_asset` 或现成编辑器/资产框架作为内容主加载器与内容 API）** — 最强论据是成熟资产管线、热重载与可视化编辑体验开箱即用。但 `wb_data` 要求确定性 `content_hash`、可追溯 `ContentDiagnostic`、稳定 ID 命名空间、四轴版本化迁移与运行期零任意代码，通用资产框架无法同时满足且会把引擎依赖引入 L1 内容层（`wb_data` 只允许依赖 `wb_core`/`wb_api`）；故只吸收其编辑体验与格式，不用作主加载器。

## Consequences

- **收益**：三项设想都收敛为可实施、可验证的最小路径——数据 DSL + 线性权重表 + 分阶段内容 API，与 C-04 硬约束、4 ms 预算和“每个生物都有理由”卖点一致；`wb_script` 明确“保留不创建”，`CONTRACTS-R0` v0.2 的 crate 表、`SYS-0004` 与 GATE-13 由此与 I-01 对齐，关闭红队 P0；I-03 P0 为 I2 实现阶段的 `wb_data` 任务书提供直接输入；每项 deferred/rejected 都附触发条件，未来重评有据可依。
- **代价与已知上限**：数据 DSL 存在表达力天花板（跨刻记忆、Mod 改写决策、玩家 AI 对抗暂不可表达），C-lite/D 的探索与原型产物（`prototype/script-bench` 等）只作重访证据，不进入首版蓝图正文；I-02 B0 无法提供非线性行为差异，只靠线性权重/参数表；I-03 P0 暂不提供可视化编辑器与全量热重载，内容制作仍面向程序/数据作者；蓝图相关章节需按裁决回填（05/10/13/20/23/24）并接受 R2 复核。
- **触发重访的信号**：I-01 —— P1 闭环稳定、DSL v1 冻结、≥5 个 DSL 无法表达的真实用例、script-bench 在 0.2–0.4 ms/4 ms 内且确定性可验证、有 6–9 人周独立排期；I-02 —— 出现非线性刚需且 planning 余量 ≥0.20 ms、E12 显示 MLP 较线性提升 ≥10%；I-03 —— 内容规模超出 RON+代码生成能力或需要非程序人员实时编辑时评估 P3 编辑器，需要运行期动态脚本则回到 I-01 C-lite 条件。

## Verification

- 裁决原文：`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`synthesis/ideas/I-02-tiny-decision-models/verdict.md`、`synthesis/ideas/I-03-content-api-system/verdict.md`；汇总见 `synthesis/CONFLICT_ADJUDICATION.md` §E（含更新段）。
- 契约落地：`synthesis/blueprint/CONTRACTS-R0.md` v0.2 §0.6（`wb_script` 保留不创建、`wb_data` 名称不变）、§2.2 `C-02/SYS-0004`（保留未启用）、§3.1 `C-03/CRATE-03/06`、§3.1.1（I-01/I-02/I-03 裁决落实）。
- 关联笔记：[R0 四表契约](2026-12-17-r0-contracts-v02-cross-chapter-registry.md)、[R1 主进程裁决 M-01…M-06](2026-12-17-r1-master-rulings-content-biome-art-script.md)、[IDEAS LAB 立项原提案（已互链）](../../proposed/architecture/2026-12-17-creature-intelligence-api-ideas.md)；`npm run verify-notes` 全绿。
