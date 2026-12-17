# Agent Note: IDEAS LAB I-01/I-02/I-03 的外围层定位、冻结边界与晋升门槛

Status: implemented

## Problem

IDEAS LAB 的首批三个设想——I-01 生物行为脚本/可编程 API、I-02 极小快速决策模型、I-03 完备的内容 API 体系——都可能显著增强可扩展性与玩法外延（`synthesis/ideas/IDEAS_REGISTRY.md:5-7`），也都可能伤害本作的立身之本：确定性（D-02）、4 ms 级热路径（D-10）、“每个生物都有可解释理由”（`00-总纲要.md` 铁律 4/10）。项目群提供了正反两面证据：Screeps/Robocode/Halite/microRTS/Lux AI 等编程对抗游戏证明“只读视图 → 每刻意图 → 刻末裁决 → 硬预算 → 回放”的骨架成立，但也证明无案例允许脚本直写世界；`13-widelands` 的 Lua + 生产 DSL 与 `12-mindustry` 的逻辑块计费 VM 是正面样本，而 `10-project-porcupine` 的 MoonSharp + 运行时 C# 编译、`31-neomodloader` 的 Roslyn + Harmony 补丁路线说明“脚本/反射直接驱动世界”的无法卸载与无 ABI 代价；`23-thrive` 的非确定随机与 `24-alien` 的主机 `rand()` 说明模型/演化类能力不能默认进权威内核。已有一份 I-01 探索报告（约 1.8 万汉字，`synthesis/ideas/I-01-scriptable-creature-api/exploration.md`）但尚无辩论与主进程裁决，I-02/I-03 仍为 `open`。需要一篇决策笔记把“已冻结的边界、尚未裁决的通往哪条路”写清楚，避免各章各自承诺脚本/模型能力。

## Decision

三项设想一律定位为**可选外围层、默认关闭、不得进入 `wb_sim` 的每 tick 核心循环**；主游戏内核不依赖脚本 VM 或任何模型权重。具体事实边界如下。

### 共同边界（已冻结，来自 C-04 / D-09 / theme-17 / D-02 / D-10）

1. **写权归规则**：脚本、模型、Mod、LLM 只能产出白名单 `Intent`、数据化权重/参数或提案；合法性校验与裁决由与原生的 AI 相同的 `can_*` 与 `OrderKey` 完成；失败/超时/超预算回退原生规则 AI。任何外围层不得直接改世界列、持有实体引用或直接派发内部事件。
2. **只读观察**：外围层只拿到 `Observation`（自身组件视图、半径内感知摘要、所属聚落聚合、订阅事件）或只读 `EventLog`，视野经 `ViewSource` 过滤；不得读未探索区域、他脚本私有状态或宿主秘密（世界种子等）。
3. **确定性可复现**：随机只能由 `derive_seed(entity, feature, time_bucket)` / `hash(world_seed, script_id, entity_id, tick, purpose)` 派生；裁决链路禁用墙钟与未定义浮点；脚本 ABI/内容哈希/状态版本入档；脚本/模型的输出要么进 `world_hash` 的权威层，要么显式排除并录制进回放日志。
4. **固定工作量预算**：脚本以 op fuel/内存/每 tick 总预算封顶，模型以固定推理调用次数/算子上限封顶；墙钟只作熔断并记 `Fact`（与专题 11 冲突 5 一致）。预算起始值尚未实测：专题 04 §7.5 写每 tick 脚本总预算“≤0.1–0.2 ms 或固定 op 总量”，I-01 探索摘要写“0.2–0.4 ms/4 ms”，本笔记不擅自定值，仅记录为待主进程裁决（vol-01 §11 第 3 项）。
5. **默认关闭 + 显式启用**：`wb_script`、`wb_narrative` 等为独立 crate + feature（默认关）；P0–P2 不启用；`wb_net` 在 P0–P1 恒为 `false`（D-04）。
6. **可解释性不降级**：可见个体（≤约 2000）的决策仍由“效用/权重选择 + 纯数据 `Job` 阶段枚举 + 分桶 driver + 声明式预留”支撑，并保留“思考轨迹/任务账目”调试面；外围层只能替换/增强 `DecisionProvider` 槽，不能取消原生回退。

### I-01 生物行为脚本 / 可编程 API（状态：exploring，未裁决）

- **采纳路线建议（B → C-lite → D）**：B（现在）把数据规则层（RON 关系表 + `when` 条件 + 效用 + 小 FSM + 神话状态表）做扎实并为脚本预留 trait/阶段/预算端口；C-lite（核心稳定后，1–2 人周原型）新增 `wb_script`（feature 默认关），以 Rhai 或 mlua+Luau 二选一，只接 `OnThink(interval)`/`OnEvent`/`OnSpawn`/`OnDeath` 等少量决策点，只对英雄/神话生物/派系领袖/Mod 生效；D（后置）若需求被验证，再以 WASM ABI（wasmi 2.0.6 或 wasmtime 51.0.1，fuel + NaN 规范化）+ `wb_headless arena` + 回放/ELO/幽灵异步独立成“竞技场”模式，不进主游戏。
- **分层落地**：L0 数据 DSL（`LifeEvent`/`Effect`/`Trait`/条件表，`wb_data` 解释，覆盖约 80% 行为定制，`[推断]`）→ L1 沙箱脚本（`wb_script`，仅 `OnThink`/`OnEvent` 起步）→ L2 原生扩展（新规则原语/新系统，走 `wb_api` 版本化，需重编译内核与测试）。L0 与 L1 输出同一种 `Intent`，L2 由内核开发者实现为原生 `DecisionProvider`。
- **接口要点**：`BehaviorHost(on_spawn/think/on_event/on_cycle/save_state/load_state)`；`WorldView{tick, self_view, visible, cells, events, faction, rng}`；manifest 声明 `runtime/abi/hooks/apply_to/budget/capabilities/content_hash`；WASM ABI 导出 `wb_init/wb_tick/wb_state_export`、导入仅 `wb_rng_next/wb_log/wb_emit_intent`；脚本状态以 `<script_id, version, blob>` 独立分区进快照。
- **明确不做**：脚本直写 World；tick 内 LLM/网络/墙钟；用 Node `vm`/裸 Lua 当安全边界；全员脚本；破坏零依赖与 4 ms P95；静默吞错/假迁移；先建平台后找需求（I-01 exploration-SUMMARY“不做”节）。

### I-02 极小快速决策模型（状态：open，未探索，暂缓）

- 只可能落在**离屏/背景代理的可选直觉层**或**离线训练、固定权重嵌入的行为参数生成器**，不得替代可见个体的可解释效用，不得在裁决链路引入非确定浮点或动态内存分配。
- 立项探索须先给出三张量级表（每实体每决策 µs/内存、批量推理吞吐、权重大小）与确定性方案（定点/量化推理、固定归约顺序、权重进 `data_hash`）；本笔记给出的采纳门槛（`[推断]` 起始值）：离线训练可复现、推理可确定性复现、对默认档 4 ms 预算占用 ≤0.1 ms、失败可回退规则 AI、模型权重与 ABI/版本入档。
- 建议主进程在 P0–P2 期间把 I-02 标为 `deferred`；不与 I-01 同时立项，除非 I-01 的 C-lite 原型已给出脚本预算与确定性实测。

### I-03 完备的内容 API 体系（状态：open，部分由 content-creature-rules 覆盖）

- 先以“最小可信内容管线”落地：RON 强类型原型 + `deny_unknown_fields` + 加载期校验（必填/引用/枚举处理器/图标/未读字段/死配置）+ 内容指纹 `data_hash` + 文档生成检查（`gen-docs --check`）+ 类型登记簿，即本册 §6.5 的六阶段加载管线与 D-03/专题 13 已定边界。
- 版本化内容 API、代码生成、热重载留到 P3 评估；热重载仅限开发构建/数据层：原型只读、实例用稳定 ID/句柄间接引用、热重载时原子切换 `PrototypeDB` 并重建引用（规避 `w06-modloader-wiki` 的 `AssetLibrary<T>::Add` 不更新既有引用与 `28-cultivation-world-sim` 原地改全局原型的反例）；不承诺运行期卸载。
- 主要风险是过度设计、schema 演进成本与热重载复杂度（`IDEAS_REGISTRY.md:7`）；因此在 V0 前只允许做最小管线，禁止先建平台后找需求。

### 状态总表与统一晋升门槛

| 编号 | 现状 | 边界 | 建议下一步 |
|---|---|---|---|
| I-01 | `exploring`（registry 记 `open`；探索报告已出，无 `debate.md`/裁决） | C-04 五条硬约束、D-09、默认关、只读 → 白名单 `Intent` | 维持 B 方案；P3 做 C-lite 1–2 人周原型；D 独立 arena 后置 |
| I-02 | `open`（无探索） | 仅可选直觉层/离线参数生成；确定性推理；失败回退 | 先补量级表；建议 `deferred` |
| I-03 | `open`（部分由 content-creature-rules 覆盖） | RON + 校验 + 指纹 + 文档生成为先；热重载仅数据层/开发期 | P0 起最小版；完整版 P3 评估 |

统一晋升门槛（建议写入 00/02/13 章）：① 有探索报告与正反辩论记录；② 不破坏零依赖内核与 4 ms P95（有原型实测或有界预算）；③ 确定性可复现（进 `world_hash` 或显式排除并录制回放）；④ 失败可回退原生规则 AI；⑤ 有明确成本上限与退出条件；⑥ 裁决写入决策笔记并回填相关章节。

## Alternatives considered

1. **把 I-01 直接采纳为内核一等能力（每实体可挂脚本、每 tick 回调）** — *最强论据*：可扩展性最大，玩家/Mod 可自定义任意生物行为，接近 Screeps 式玩法外延；`13-widelands` 的 Lua + 生产 DSL 与 `12-mindustry` 的 `LExecutor` 计费 VM 证明“数据描述 + 受限执行”可行。*为何不选*：违反 C-04 第 2 条（每 tick 核心循环不调脚本）与 D-10 的性能预算；`13-widelands` 热点不进 VM（生产程序编译成 C++ 动作）、`12-mindustry` 逻辑块只跑单块 VM；`10-project-porcupine` 运行时 C# 编译是安全与兼容风险；`31-neomodloader` 的 publicized 程序集无 ABI、不可卸载。凡“每实体每 tick 调脚本”都会把确定性与 P95 变成不可控变量（专题 04 §7.5；D-09）。
2. **把 I-02 小模型作为可见个体默认决策器** — *最强论据*：数百物种的差异化行为与自然度可能远胜手工效用；离线训练 + 在线推理可绕开 LLM 成本与延迟。*为何不选*：可解释性（“点开查一生”“为什么”）、确定性（浮点推理与归约）、调试成本与 4 ms 预算均不可控；C-01 已裁决可见个体用效用 + Job、宏观用考虑式人生事件；D-07 已裁决数百物种靠“预设物种目录 + 可遗传表型变异”承载。模型若来，只能是可回退的外围直觉层。
3. **直接跳到 D 阶段：先建独立 `wb_headless arena` + WASM ABI + ELO/幽灵异步平台** — *最强论据*：一旦做成，Mod 与算法对抗生态最完整，WASM 隔离与燃料计量最干净（wasmtime/wasmi 的 fuel、NaN 规范化；Screeps: World 已用 WASM 支持多语言）。*为何不选*：I-01 探索自身结论是“先建平台后找需求”风险最高，且主游戏尚无 V0 垂直切片；平台应等 B/C-lite 验证需求与预算后再做（“不建议直接跳到 D”）。
4. **三项全拒（I-01/I-02/I-03 一律不做）** — *最强论据*：最省心，内核完全不受影响；蓝图 05 的 RON 关系表 + 效用 + 小 FSM 已覆盖大部分行为定制。*为何不选*：I-03 的最小内容管线（RON + 校验 + 指纹 + 文档生成）本来就是 P0–P2 必做项，拒绝它等于放弃内容爆炸下的可维护性；I-01 的 L0 数据 DSL 也是蓝图既有方向；正确做法是“默认外围、分级落地”而不是全拒（`MASTER_OUTLINE.md` §七）。
5. **把 I-03 做成大而全的版本化内容 API 平台后再做任何内容** — *最强论据*：一次把 schema、代码生成、热重载、编辑器、文档做全，避免后期迁移。*为何不选*：过度设计、schema 演进成本与热重载复杂度是登记表明确列出的主要风险；V0 前禁扩内容（专题 20 R-03），内容 API 应先以最小可信管线在真实内容上迭代出来。

## Consequences

- **收益**：① 内核的确定性、4 ms 预算与可解释性不因 IDEAS 设想被稀释；② 外围层有清晰的接入面（`Intent`/`Observation`/`ScriptHost`/`DecisionProvider` 槽），I-01 C-lite 与将来 I-02 不需要改内核骨架；③ 数据 DSL（L0）先覆盖大多数 Mod 行为，避免把脚本 VM 当作第一解决方案；④ I-03 最小管线与 P0–P2 必做项重合，不增加额外排期；⑤ 晋升门槛把“探索—辩论—裁决—原型—回填”固化为流程，防止重复讨论已被否的方案。
- **代价与已知上限**：① 三项均不进入 P0–P2，若产品早期就依赖“玩家写 AI”作为核心卖点，需要提前重审路线并接受 C-lite 原型成本（1–2 人周 + 沙箱/确定性调试）；② I-01 的脚本每 tick 总预算起始值在专题 04 与 I-01 探索之间存在 0.1–0.2 ms 与 0.2–0.4 ms/4 ms 的差异，本笔记只记录不裁决，原型校准前不得写死进验收阈值；③ I-02 的量级表/确定性方案尚未验证，推理吞吐、内存与跨平台一致性均为 `[待验证]`；④ I-03 的“部分由 content-creature-rules 覆盖”范围未逐条核对；⑤ 统一晋升门槛（§“统一晋升门槛”）为本笔记综合建议（`[设计]`），需主进程确认后写入 00/02/13 章。
- **触发重访的信号**：① I-01 出现正式 `debate.md` 与主进程裁决；② 社区/Mod 需求证明 L0 数据 DSL 覆盖率不足（例如 >50% 请求需要代码级逻辑）；③ C-lite 原型实测脚本 µs/调用、内存与确定性结果导致预算需上调或方案改 WASM；④ I-02 的探索给出确定性推理可行性与 ≤0.1 ms 预算的实测；⑤ 内容规模达到 300+ 物种/万级规则且 RON 校验与加载时间成为瓶颈（触发 I-03 完整版评估）；⑥ 主进程在 `IDEAS_REGISTRY.md` 改变三项状态或采纳新议题。

## Verification

- 登记状态以 `synthesis/ideas/IDEAS_REGISTRY.md` 为准（截至 2026-12-17：I-01/I-02/I-03 均为 `open`；I-01 另有 `exploration.md` 与 `exploration-SUMMARY.md`，无 `debate.md`）。
- 已冻结边界见 `synthesis/CONFLICT_ADJUDICATION.md` C-04、D-02、D-09、D-10 与 `synthesis/themes/04-architecture-paradigms.md` §7.5、`synthesis/themes/06-agent-ai-jobs.md` K7、`synthesis/themes/17-llm-agent-world-sim.md`（INBOX 2026-12-17T20:45 条目）。
- 展开说明与开放项见 `synthesis/volumes/01-overview-reference-architecture.md` §8、§11；配套架构决策见同目录 `2026-12-17-vol-01-reference-architecture.md`。
- 若后续启用 `wb_script`：`cargo tree -p wb_script -e normal` 只应出现 `wb_core`/`wb_api`；`verify` 中应包含“脚本超时/超预算回退原生且 `world_hash` 可复现”的测试（见 vol-01 §10.3）。
