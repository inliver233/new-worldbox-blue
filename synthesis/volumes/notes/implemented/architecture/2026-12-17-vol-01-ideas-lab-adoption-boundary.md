# Agent Note: IDEAS LAB I-01/I-02/I-03 的裁决结论、外围层边界与重访门槛

Status: implemented

## Problem

IDEAS LAB 的首批三个设想——I-01 生物行为脚本/可编程 API、I-02 极小快速决策模型、I-03 完备的内容 API 体系——都可能显著增强可扩展性与玩法外延（`synthesis/ideas/IDEAS_REGISTRY.md:5-7`），也都可能伤害本作的立身之本：确定性（D-02）、4 ms 级热路径（D-10）、可解释性（“每个生物都有理由”）与零依赖内核。项目群给出正反两面证据：Screeps/Robocode/Halite/microRTS/Lux AI 证明“只读视图 → 每刻意图 → 刻末裁决 → 硬预算 → 回放”的骨架成立，但无案例允许脚本直写世界；`13-widelands` 的 Lua + 生产 DSL 与 `12-mindustry` 的逻辑块计费 VM 是正面样本；`10-project-porcupine` 的 MoonSharp + 运行时 C# 编译、`31-neomodloader` 的 Roslyn + Harmony 补丁说明“脚本/反射直接驱动世界”的无法卸载与无 ABI 代价；`23-thrive` 的非确定随机与 `24-alien` 的主机 `rand()` 说明模型/演化类能力不能默认进权威内核。需要把三项议题的探索、辩论与主进程裁决固化为工程决定，并声明“以后什么条件下可以重新讨论（C-lite/D、B1/C、P3）”的量化门槛，防止各章继续把脚本/推理运行时当作“可选实现”。

## Decision

三项议题均已由主进程裁决（`CONFLICT_ADJUDICATION.md` §E、各议题 `verdict.md`、`R0-DEC-03/04/05/12`、`〔R0:§3.1.1〕`）：**I-01 方案 B adopted（C-lite/D deferred）；I-02 方案 B0 adopted（B1/C deferred、D rejected）；I-03 方案 B 分阶段 adopted（C rejected、D 仅吸收编辑体验、P3 后置）**。核心模拟内核不依赖脚本 VM 或推理框架；外围能力默认关闭、只读观察、只产 `Intent`/数据表、失败回退规则 AI。

### 共同边界（已冻结，来自 C-04 / D-09 / C-01 / D-02 / D-10 / R0）

1. **写权归规则**：脚本端口、Mod、LLM 提案、权重表只能产出白名单 `Intent`、数据化权重/参数或提案；合法性校验与裁决由与原生 AI 相同的 `can_*` 与 `OrderKey(tick, phase, priority, id)` 完成；失败/超时/超预算回退原生规则 AI。任何外围层不得直接改世界列、持有实体引用或直接派发内部事件。
2. **只读观察**：外围层只拿到 `Observation { self_view, cues, settlement, events, tick }`（`〔R0:C-03/TYPE-13〕`）或只读 `EventLog`/`WorldView`，视野经 `ViewSource` 过滤；不得读未探索区域、他脚本私有状态或宿主秘密（世界种子等）。
3. **确定性可复现**：随机只能由 `derive_seed(seed, sys, entity, tick, salt: u64)`/`stream(...)` 派生（`salt` 为固定 `SaltTag` 而非计数器；`〔R0:C-02/HASH-01〕`）；裁决链路禁墙钟与未定义浮点；状态/ABI/内容哈希入档；输出要么进 `world_hash` 的权威层，要么显式排除并录制进回放日志（段 21/22，`〔R0:C-03/SAVE-21/22〕`）。
4. **固定工作量预算**：`BUD-SCRIPT` 是保留键，当前恒为 0；若 I-01 重访通过，起点为 0.10–0.20 ms 全脚本合计、硬上限 0.4 ms（`〔R0:C-04/BUD-SCRIPT〕`）；墙钟只作熔断并记 `Fact`（与专题 11 冲突 5 一致）。
5. **默认关闭 + 显式启用**：`wb_narrative` 默认 feature 关闭；`wb_script` **保留名、不创建**（`〔R0:C-03/CRATE-06〕`）；`wb_net` 在 P0–P1 恒 `false`（D-04）；`wb_api` 仅预留端口（`Observation`/`Intent`/`HookHost`/H01–H19）。
6. **可解释性不降级**：可见个体（≤约 2,000）的决策仍由“效用/权重选择 + 纯数据 `Job` 阶段枚举 + 分桶 driver + 声明式预留”支撑；权重表每条权重对应命名考虑项并可输出“理由”（I-02 B0）；外围能力只能增强数据与端口，不能取消原生回退。

### I-01 生物行为脚本 / 可编程 API（B adopted；C-lite/D deferred）

- **采纳的 B（立即执行）**：① 生物/规则行为以内置**数据 DSL**（RON `RuleDef`：`trigger → when → then`，条件/权重/效果/元数据 schema 化）与 **Mod 数据 overlay**（追加/覆盖/继承/闭集 Patch，校验＋版本化）承载；② 类型与文档层面**预留扩展端口**（`wb_api` 的 `AgentFacts/Observation/Intent/Effect` 与事件订阅点 H01–H19；`HookHost`/`HookId`），R1 蓝图 05/13/23 章写明端口但**不实现脚本 VM**；③ 规则求值遵循 C-04 五条硬约束（只扩展考虑项/条件纯函数、权重/效用曲线数据、事务内可按 `source` 回滚的 Effect/完成回调、自定义工作/事件/节点元数据；不进每 tick 核心循环；不直接改世界/不持实体引用；只读快照＋派生 RNG＋限时/限调用沙箱＋错误告警降级；VM 选型只做离线评估）。
- **暂缓的 C-lite（可选沙箱脚本层 Rhai/Luau/WASM）**：只写“触发条件＋设计草案（附录）”，**不创建 `wb_script` crate、不公开 ABI、不承诺兼容**；`SYS-0004 SCRIPT`、`BUD-SCRIPT`（当前 0）、`GATE-13` 为保留项。**重访条件（全部满足才评估，见 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`）**：核心玩法闭环（P1）稳定、数据 DSL schema v1 冻结；内容/Mod 作者出现 DSL 无法表达的真实需求清单（≥5 个具体用例）；原型 `prototype/script-bench` 已实测登记 EV-P25–P28（`[原型未迁移]`，GAP-P03 关闭；0.4 ms 仅 M-05 P3 条件预留，当前 `BUD-SCRIPT=0`）显示脚本调用可控制在 0.2–0.4 ms/4 ms 预算内且确定性/回放可验证；具备 6–9 人周的独立排期。
- **后置的 D（开放编程竞技场：WASM ABI＋ELO＋幽灵回放）**：仅在 C-lite 落地并验证后作为独立外围模式，不与核心模拟耦合。
- **探索与辩论要点留档**（`exploration.md`/`debate.md`）：共同骨架＝只读视图→每刻意图/命令→刻末统一裁决、下一拍生效→显式 Memory/实例状态→每刻硬预算→超限中止/禁用→回放靠确定性；无案例允许脚本直写世界；确定性十约束（固定步长、无墙钟、受控 RNG、燃料/操作数中止、固定合并顺序、无 I/O、浮点定点化、显式状态、content hash+ABI 版本、带脚本 replay）。否决立即 C/D 的量化理由：4 ms 步内 CA 全图 1.79 ms、规则/效用 ≤0.30 ms 子预算、脚本运行起点 0.1–0.2 ms 与硬上限 0.4 ms 紧张；C-lite 6–9 人周、D 8–16 人周成本被低估；与数据 DSL 能力高度重叠。

### I-02 极小快速决策模型（B0 adopted；B1/C deferred；D rejected）

- **采纳的 B0（立即执行，作为数据/调参机制，不是新运行时）**：行为权重、效用曲线、参数系数可由**离线工具**（数据表/脚本/可选回归或进化调参）优化后，固化为**可读 RON 数据表**（5–32 维线性权重/参数向量，归 `wb_data` 的 `weights.ron`/`RuleDef` 扩展）；运行时由**纯 Rust 确定性函数**求值（整数/Q12 或受控浮点＋派生种子）；**可解释**：每条权重对应命名考虑项并可输出“理由”；失败/缺省回退规则 AI；与 I-01 数据 DSL 共用加载/校验/`content_hash`。AI 主路径仍为规则/效用（C-01），**不建 `wb_intuition` crate、不引入推理框架/神经网络运行时**。
- **暂缓的 B1（小 MLP 权重表＋手写内核）与 C（可选 tract/ONNX 模块）**：只保留“可选直觉层”端口与重访触发条件，不建 crate、不承诺 ONNX 兼容。**重访条件（全部满足再评估 2 周 spike）**：核心闭环稳定、数据 DSL 冻结、出现规则/线性权重无法覆盖的真实行为需求 ≥5 例、`prototype/script-bench` 实测显示推理/调用开销可控（≤0.1–0.2 ms/tick 总量级）、有独立排期（5–12 人周）。
- **拒绝的 D（GPU 批量每生物推理）**：与“GPU 仅视觉层、不承载权威”的裁决冲突（A-02/专题 11），且吞吐瓶颈与收益不匹配；同时违反可解释性卖点。

### I-03 完备的内容 API 体系（B 分阶段 adopted；C rejected；P3 后置）

- **P0（立即，I2 实现阶段首个 `wb_data` 里程碑）**：① Rust 类型 SSOT（`CreatureDef`、`RuleDef`、`BiomeDef`、`PowerDef`、`ItemDef` 等）+ RON 序列化；② 加载期校验 + `ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）+ 未读字段审计（未知字段拒绝/告警分级）+ 稳定内容 ID + `schema_version` + `content_hash`（source/data/rule_hash 分层）+ 闭集 Patch（append/override/remove）；③ 内容加载阶段 0–5（读入→解析→校验→继承/补丁解析→索引构建→冻结哈希），确定性内容哈希，热重载默认关闭。
- **P1**：生成派生物（ID 常量、JSON Schema、文档/图鉴 Markdown、测试注册表）；Mod overlay 校验与 `mod_data`（R0 段 20，`〔R0:C-03/SAVE-20〕`）；H01–H19 钩子点与 `wb_api` 端口；未读字段/版本兼容诊断。
- **P2**：内容 lint、单向 CSV 导入/导出、AST 迁移链（四轴版本化：schema/内容/存档/规则）、`SafeFields` 热重载离线原型（仅编辑器模式）。
- **P3**：可视化编辑器后置（仅吸收 LDtk/Tiled/Aseprite/JSON Schema 的编辑体验）；**C（一步到位完整内容平台）rejected**；不把 `bevy_asset` 当内容主加载器；不实现脚本层。
- **硬约束**：schema 版本号必填；稳定内容 ID 不得复用/改名；确定性 `content_hash`；运行期不执行任意代码；校验错误统一 `ContentDiagnostic`；热重载默认关闭且在非确定性编辑模式；source/data/rule_hash 三者分离并进存档/回放校验；“600 物种 × 2–5 万规则”须给出索引与求值预算。

### 状态总表与统一治理门槛

| 编号 | 裁决状态 | 当前工程动作 | 重访条件摘要 |
|---|---|---|---|
| I-01 | **B adopted；C-lite deferred；D deferred（后置）** | RON `RuleDef` 数据 DSL + Mod overlay + `wb_api` 端口预留；不建 `wb_script` | P1 闭环稳定、DSL v1 冻结、≥5 真实用例、`script-bench` 证明 0.2–0.4 ms/4 ms 内且可验证、6–9 人周独立排期 |
| I-02 | **B0 adopted；B1/C deferred；D rejected** | `weights.ron` 可读权重表（5–32 维）+ 纯 Rust 确定性求值 + 可解释理由；无新 crate | 核心闭环稳定、DSL 冻结、≥5 例规则/线性权重不可覆盖、`script-bench` ≤0.1–0.2 ms/tick、5–12 人周独立排期 |
| I-03 | **B 分阶段 adopted；C rejected；P3 后置** | P0：`wb_data` 类型 SSOT + RON + `ContentDiagnostic` + 未读字段 + `schema_version` + `content_hash` + Patch + 阶段 0–5；P1/P2 逐步叠加 | 内容规模超出 RON+代码生成能力（非程序人员实时编辑/复杂图形化编排）→ 评估 P3 编辑器；需动态脚本 → 回到 I-01 C-lite 条件 |

统一治理门槛（保留给未来议题/重访）：① 有探索报告与正反辩论记录；② 不破坏零依赖内核与单步预算（有原型实测或有界预算）；③ 确定性可复现（进 `world_hash` 或显式排除并录制回放）；④ 失败可回退原生规则 AI；⑤ 有明确成本上限与退出条件；⑥ 裁决写入决策笔记并回填相关章节。

## Alternatives considered

1. **把 I-01 直接采纳为内核一等能力或立即上 C-lite（每实体可挂脚本、每 tick 回调）** — *最强论据*：可扩展性最大，玩家/Mod 可自定义任意生物行为，接近 Screeps 式玩法外延；`13-widelands` 的 Lua + 生产 DSL 与 `12-mindustry` 的 `LExecutor` 计费 VM 证明“数据描述 + 受限执行”可行；编程对抗游戏骨架成熟。*为何不选*：违反 C-04 第 2 条（每 tick 核心循环不调脚本）与 D-10 预算；C-04 把脚本限制在四类扩展，与 `RuleDef` 数据 DSL 能力高度重叠，边际收益有限；预算紧张（CA 全图 1.79/4 ms、规则求值 0.35–0.7 ms、脚本运行起点 0.1–0.2 ms、硬上限 0.4 ms）；生产级 C-lite 6–9 人周、D 8–16 人周成本被低估，另有 ABI/治理/调试黑盒成本；`10-project-porcupine` 运行时编译是安全与兼容风险，`31-neomodloader` publicized 不可卸载。故 B adopted、C-lite/D deferred。
2. **把 I-02 小模型作为可见个体默认决策器或立即上 B1/C** — *最强论据*：数百物种的差异化行为与自然度可能远胜手工效用；离线训练 + 在线推理可绕开 LLM 成本与延迟；`23-thrive`/`24-alien` 证明神经/演化控制器在小规模可行。*为何不选*：可解释性（“点开查一生”“为什么”）、确定性（浮点推理与归约）、调试成本与 4 ms 预算均不可控；C-01 已裁决可见个体用效用 + Job、宏观用考虑式人生事件；D-07 已裁决数百物种靠“预设物种目录 + 可遗传表型变异”承载；B1/C 与 I-01 C-lite 同量级（5–12 人周）且 MLP 非线性收益未验证。故 B0 adopted（只做可读权重表 + 纯 Rust 确定性求值 + 可解释理由），B1/C deferred、D rejected。
3. **把 I-03 做成大而全的版本化内容平台（方案 C）或直接上可视化编辑器** — *最强论据*：一次把 schema、代码生成、热重载、编辑器、文档做全，避免后期迁移；LDtk/Tiled/Aseprite 已证明优秀编辑体验的价值。*为何不选*：过度设计、schema 演进成本与热重载复杂度是登记表明确列出的主要风险；V0 前禁扩内容（专题 20 R-03）；P0 范围（类型 SSOT + RON + 校验 + 指纹 + Patch + 阶段 0–5）成本低且直接支撑 I2 实现；编辑器可在 P3 后置并只吸收现成工具的体验/格式。故 B 分阶段 adopted、C rejected、P3 后置。
4. **三项全拒（I-01/I-02/I-03 一律不做）** — *最强论据*：最省心，内核完全不受影响；蓝图 05 的 RON 关系表 + 效用 + 小 FSM 已覆盖大部分行为定制。*为何不选*：I-03 的最小内容管线本来就是内容爆炸下的可维护性刚需；I-01 的 L0 数据 DSL 与 I-02 的 B0 权重表都是蓝图既有方向的正式化；正确做法是“默认外围、分级落地、量化重访门槛”而不是全拒。
5. **保留旧探索阶段的“I-01 exploring、I-02 open、I-03 open，`wb_script` 作为可选 L1 原型”表述** — *最强论据*：与早期分册/章节文字一致、避免返工。*为何不选*：主进程已裁决并写入 `CONFLICT_ADJUDICATION.md` §E、`R0 v0.3.1 §3.1.1` 与三份 `verdict.md`；继续写“可选/在建”会让 R1 章节与实现阶段（I0–I6）各自承诺脚本能力，违反“单一权威”与“默认外围层”。故本 Note 与分册 01 §8 全面改写为已裁决状态。

## Consequences

- **收益**：① 内核的确定性、单步预算与可解释性不因 IDEAS 设想被稀释；② 三项议题都有明确落地物：`RuleDef` 数据 DSL + Mod overlay（I-01 B）、`weights.ron` 权重表 + 可解释理由（I-02 B0）、`wb_data` P0 内容管线（I-03 B）；③ 不新增任何运行时 crate（无 `wb_script`/`wb_intuition`/`wb_content`），crate 表稳定为 13 active + 1 reserved；④ 重访门槛全部量化（用例数、预算、人周、`script-bench` 证据），避免重复讨论已被否的方案；⑤ 与 C-01/D-07/D-09/theme-17 的“规则/效用主路径 + LLM 仅叙事”完全一致。
- **代价与已知上限**：① “玩家写 AI/算法对抗”在 C-lite 重访前不提供运行期脚本，若产品早期就以此为卖点需提前重审并接受 C-lite 6–9 人周原型成本；② I-02 的 B1/C 与 I-03 的 P2/P3 均 deferred，若真实需求超过线性权重/RON 能力需按门槛重新评估；③ `prototype/script-bench` 已实测登记 EV-P25–P28（`[原型未迁移]`，GAP-P03 关闭；当前 `BUD-SCRIPT=0`），C-lite 与 B1/C 的预算论证仍基于文档与探索（0.2–0.4 ms/4 ms、≤0.1–0.2 ms/tick 均为待验证量级）；④ I-02 B0 的“5–32 维线性权重/参数向量”与 `weights.ron` schema 需在 R1 13/20 章与 `wb_data` 落地时细化（如新增跨章类型须走 `[CONTRACT-CHANGE]`）；⑤ I-03 P0 的 `ContentDiagnostic`/`content_hash` 分层/加载阶段 0–5 是实现阶段 I2 的首个 `wb_data` 里程碑，需与 `freq.ron`/权重表共用加载器。
- **触发重访的信号**：① I-01：P1 闭环稳定 + DSL v1 冻结 + ≥5 真实用例 + `script-bench` 达标 + 6–9 人周独立排期（全部满足）；② I-02：核心闭环稳定 + DSL 冻结 + ≥5 例不可覆盖 + `script-bench` ≤0.1–0.2 ms/tick + 5–12 人周独立排期（全部满足，先做 2 周 spike）；③ I-03：内容制作规模超出 RON+代码生成能力（非程序人员实时编辑/复杂图形化编排）；④ 主进程更新 `IDEAS_REGISTRY.md`/新 `verdict.md` 或 `CONFLICT_ADJUDICATION.md` §E/§F。

## Verification

- 裁决依据：`synthesis/CONFLICT_ADJUDICATION.md` §E（含“更新”段）与 §F、`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`synthesis/ideas/I-02-tiny-decision-models/verdict.md`、`synthesis/ideas/I-03-content-api-system/verdict.md`。
- 契约落点：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1 `〔R0:§3.1.1、C-03/CRATE-03/06、C-03/TYPE-13/14/19、C-03/SAVE-20/21/22、C-04/BUD-SCRIPT、C-04/GATE-13、C-02/SYS-0004/0076〕`。
- 分册展开：`synthesis/volumes/01-overview-reference-architecture.md` §8（I-01/I-02/I-03 状态、边界、重访门槛）与 §11（开放项）；配套架构决策见同目录 `2026-12-17-vol-01-reference-architecture.md`。
- 门禁（实现期）：`cargo tree --workspace -e normal | grep wb_script` 为空（`C-04/GATE-02`）；`C-04/GATE-13` 保留门禁校验 `wb_sim`/`wb_app`/`wb_headless` 无脚本依赖、核心每 tick 循环脚本调用计数为 0、`wb_api` 仅保留端口；`wb_data` 加载需输出 `ContentDiagnostic` 且未读字段为 0。
