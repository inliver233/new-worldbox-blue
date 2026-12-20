# Agent Note: Logic Swap —— 逻辑模块槽位、端口 trait 与 A/B 验收约定（I-12 探索）

Status: implemented

## Problem

《新世界盒》的分层/模块化有一个明确的用户目的（D38/U38/U40）：**「之后更强的模型来审核时，万一哪一块做得不好，只要把那一块改掉就好了……或者哪一个逻辑不好，可以把这一块相对隔离出来」**。现状离这句话还有四道缝：

- `wb_sim::session::SimSession` 虽然已经用 `Vec<Box<dyn SimSystem>>` 按 `(phase, order, name)` 装配子系统，但装配入口（`SimSession::new`/`from_gen_output`/`from_bootstrapped`/`restore_from_bytes`）只推入六个内置适配器，没有任何地方能「登记一个替代实现并由读档/回放路径重新装配」；一旦替换，读档会静默变回内置实现。
- `world_hash` 把每个系统的 `name ‖ state_hash()` 混进哈希流（`wb_sim/src/session/host.rs` `compute_state_hash`），`PartsHash` 只认六个内置名；替换后哈希口径由实现自由发挥，等价重写无法证明等价。
- 宿主用 `system_as::<AiSystem>()` 之类按具体类型下钻（`wb_sim/src/session/ports.rs`），换掉槽位后这些访问器返回 `None`，调用方要么退化要么跳过。
- 神力 handler 虽已有 `PowerHandler` trait 与 `PowerRegistry`，但 `builtin()` 以 `match meta.id` 硬编码 12 个 handler + 40 个占位，没有替换 API；寻路算法、天气/灾害步进、动物生态、故事筛选都只有函数边界，没有对象安全端口。

同时，业界经验与项目既有裁决都反对「运行期热插拔」：Factorio 运行期脚本的确定性 desync 教训、`hot-lib-reloader` 对签名/布局/`TypeId`/状态迁移的限制、`abi_stable` 明言不做卸载、Harmony/DFHack 对闭源宿主的侵入式补丁成本，都说明**在源码可控的确定性模拟内核里，替换的正确形态是「编译期 Rust 实现 + 启动装配期选定 + 离线 A/B 验收」**；脚本层（`wb_script`）已按 I-01 裁决 B 冻结不建。

## Decision

I-12 探索确立以下约定（详见 `synthesis/ideas/I-12-logic-swap/exploration.md`；本文只记录决定与理由，不复制报告全文）：

1. **替换层级只认 LS-L1/L2/L3**：LS-L1 源码级替换（默认路径，不需要 trait）；LS-L2 装配期端口替换（`Box<dyn Port>`，同一构建可双装配做 A/B，本议题主推）；LS-L3 编译期 feature 替换（仅实验/对照构建，发布默认只含 builtin）。**LS-L4（运行期热切换/动态库/WASM 第三方逻辑）驳回或延后 V2 门控**，脚本层不复活。
2. **替换对象是「槽位」**：每个逻辑模块有一个稳定槽位名（复用 `SimSystem::name()` 或 `PowerId`），替换实现**必须复用槽位名、阶段、排序键**，另以 `impl_id`/`impl_version` 区分实现；`ModuleManifest`（按 slot 排序 + blake3 指纹）写入报告，V1 作为读档/回放前置校验（不符即拒，不静默回退），不进入 `world_hash` 计算。
3. **模块清单与隔离度**（按 `exploration.md` §4.2）：S 类（已隔离：神力 handler、`GameSession`/`SessionDriver`、`NarratorProvider`、`ContentSource`、`SaveCodec`/`SaveStore`）→ A 类（可加端口：**AI 决策 `DecisionPolicy`、寻路 `PathPlanner`、天气/灾害 `WeatherModel`、动物生态 `FaunaModel`、故事筛选 `StorySelector`**）→ B 类（需重构状态边界，V2 评估：经济、政治、生命周期）→ C 类（不设端口，只走源码级：元素/CA/生成管线、哈希/存档段/RNG、调度）。
4. **V0 只做零 R0 改动的三件小事 + 一个演练**：`PowerRegistry::replace_handler`/`with_handlers`；`SimSystem::impl_id()/impl_version()` 默认方法 + `SimSession::module_manifest()`/`replace_system()`；`wb_headless scenario --module <slot>=<impl>` 测试驱动装配开关 + 报告 `module_manifest` 字段；演练样例为**神力 handler 替换**（`meteor` 或 `rain` 的替代实现 + T0/T1 两档对比）。V0 不新增 crate、不新增 `SystemId`、不改 R0、不改存档格式、不碰 `wb_mod` 代码路径。
5. **V1 首批 4 端口**（默认实现即现有内置、行为零变化，先过 T0）：`DecisionPolicy`（`wb_sim::ai`，批量调用 + `DecisionScratch` 零分配）、`PathPlanner`（`wb_api::path`，`wb_path` 实现，只经 `PassGrid`）、`WeatherModel`（`wb_sim::wx`，复用 `WeatherSink`/`HazardSink`）、`FaunaModel`（`wb_sim::fauna`，复用 `FaunaHabitat`）；`StorySelector`（只读纯函数、不进哈希）与 `EcologyModel`（`wb_world::ecol`，端口归属需分层裁决）作为 V1b 低成本追加。配 `wb_headless ab` 对比命令 + 3 个 golden 场景 + `ModuleManifest` 读档校验；R0 v0.4 只登记 1 条候选（`V04-LS-01`：存档 meta/检查点记录模块清单指纹 `module_hash`，不参与 `world_hash`）。
6. **A/B 三档验收**：**T0 合同等价**（纯重构/端口提取：每 50 tick `StateHash`、每 400 tick `world_hash`、`PartsHash`、事件/回执序列逐字节相同，`audit_violations == 0`，双方 `--dual` 通过）；**T1 行为可接受**（有意改行为：不变量全过 + 场景声明的指标阈值在 ≥5 种子上满足——人口/聚落/政权/事件直方图/物种种群曲线/性状轨迹/路径与 AI 过程指标——且 B 自身 `--dual` 一致）；**T2 性能与预算**（1024² P95 ≤4.00 ms、P99 ≤8.00 ms；阶段子预算 `STG-4U ≤0.30`/`STG-4P ≤0.50`/PathQueue 1.0 ms 硬守卫/天气子帽 ≤0.13；`alloc_per_step.p95 == 0`；相对 A 退化 ≤10% 或不超过槽位余量）。失败时用 `FirstDivergence` + `PartsHash` + `system_state_hash(name)` + `TraceEvent` 序列定位到「某槽位在某 tick 的某条决策」。
7. **变异检验必做**：每个端口至少 3 个 Mutant（确定性变异、语义变异、预算/分配变异），T0/T1/T2 必须抓出，否则该端口验收视为无效（对齐 ARCH 指南审校第 ⑨ 项「测试能区分错误实现」）。
8. **每个端口十条合同**（`exploration.md` §5.9）：槽位身份；确定性（无墙钟/环境随机/HashMap 序/浮点入裁决，随机只经 `stream(seed, sys, entity, tick, salt)`）；状态哈希纯函数且等价重写逐位一致；预算与固定工作量配额（超额记 `deferred`，不因墙钟判逻辑失败）；热路径零分配；写世界只经 sink/命令；`encode_state/decode_state` 规范且带版本；不 panic 不吞错；正/反/边界测试 + golden + Mutant；一槽位一 README 的审计面。
9. **三层扩展分工钉死**：数据层（RON + `wb_mod` overlay 五阶段 + 闭集 `PatchOp` + `ReloadTier::{T0None,T1Data,T2Restart}`）归内容作者/Mod；逻辑模块层（本约定，编译期 Rust trait + 审校合并 + A/B）归开发者/审校后重写；脚本层（`wb_script` 保留名不创建、WASM deferred）按 I-01/I-09 重访条件走新裁决。`wb_mod` 不加载代码（R0 `CRATE-07`/NFR-40），`wb_sim` 不依赖 `wb_mod`。
10. **被采纳的替代实现替换内置实现，不长期并存**；未被选中的替代/实验实现只留在 `#[cfg(test)]` 或 feature/测试代码里（Fowler「开关静态、用完删旧」；避免双实现腐烂与二进制膨胀）。

## 端口签名要点

- **通用**：`ModuleSlot { slot, phase, order, part }`、`ModuleEntry { slot, impl_id, impl_version, contract_version }`、`ModuleManifest::canonicalize()/fingerprint()`；`SimSystem` 增 `impl_id() -> &'static str`（默认 `"builtin"`）与 `impl_version() -> u32`（默认 1）；`SimSession::{module_manifest, replace_system}`；V1 的 `ModuleFactory { slot, impl_id, build(&ModuleEnv) }` 供读档/回放重新装配。
- **神力**：复用 `wb_api::PowerHandler`（`preview`/`resolve`，无 `apply(&mut World)`）；新增 `PowerRegistry::replace_handler(id, Arc<dyn PowerHandler>) -> Option<Arc<dyn PowerHandler>>` 与 `with_handlers(&BTreeMap<&'static str, Arc<dyn PowerHandler>>)`。
- **AI**：`trait DecisionPolicy: Send { fn decide(&mut self, &DecisionRequest, &mut PolicyRng, &mut DecisionScratch, &mut DecisionOut) -> DecisionStats; fn state_hash(&self) -> u64; fn impl_id(&self) -> &'static str; }`；批量请求含 `ActorFactsView`/`RuleQueryView`/`Weights`/`think_due`；默认实现 `UtilityRulePolicy` 原样包 `UtilityScorer` + `rules::select_job` + `claim` 仲裁。
- **寻路**：`trait PathPlanner: Send { fn request(&mut self, PathRequest) -> Result<(), PathRequestError>; fn cancel(&mut self, PathTicket); fn poll(&mut self, PathWorkBudget, Tick, &mut PathPollOut) ; fn state_fingerprint(&self) -> u64; fn impl_id(&self) -> &'static str; }`；`PathOutcome::{Found(Box<[Cell]>), No, Unknown, Failed(FailKind)}`，`Unknown ≠ No`；只经 `PassGrid` 读地形；`PathWorkBudget` 为固定工作量配额（256 请求/64 扩展片/4096 流场节点，按 `C-04/PATH-01`）。
- **天气/灾害**：`trait WeatherModel: Send { fn step(&mut self, Tick, u64, &mut dyn WeatherWorld, &mut BudgetGuard) -> WeatherStep; fn state_hash(&self) -> u64; fn encode_state(&self) -> Vec<u8>; fn decode_state(&mut self, &[u8]) -> Result<(), ModuleError>; fn impl_id(&self) -> &'static str; }`；`WeatherWorld: WeatherSink + HazardSink`；默认 `BuiltinWeatherModel { weather, hazards }`。
- **动物生态**：`trait FaunaModel: Send { fn step(&mut self, Tick, &mut dyn FaunaHabitat) -> FaunaStepStats; fn state_hash(&self) -> u64; fn encode_state(&self) -> Vec<u8>; fn decode_state(&mut self, &[u8]) -> Result<(), ModuleError>; fn entities(&self) -> Vec<EntityView>; fn pop_count(&self) -> u32; fn drain_events(&mut self, &mut Vec<FaunaEvent>); fn impl_id(&self) -> &'static str; }`。
- **故事筛选**：`trait StorySelector: Send + Sync { fn select(&self, Tick, &[StoryCandidate], usize, &mut Vec<StoryPick>) -> SelectStats; fn impl_id(&self) -> &'static str; }`；纯函数、无状态、不写世界、不进 `world_hash`（I-05 B-lite 边界）。
- **V2 占位（不采纳入库）**：`EconomyModel`/`PolityModel`/`LifeModel`，前提是 `roster_bytes`/`facts_bytes` 编码单源对齐与 `encode_state/decode_state` 真正落地。

## 成本与落点

- V0：2–4 人日（[估算]；`wb_sim` 两个文件 + `wb_headless` 报告字段 + 1 个测试样例 + 1 篇演练记录 `synthesis/qa/logic-swap-drill-power.md`）。
- V1：首批 4 端口 4–6 人日 + `ab` 对比器/golden 场景/首个替代实现 4–6 人日（[估算]）；任务草案 LS-T01…LS-T08 见 `exploration.md` §9.4。
- 约定落地：`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md` 补一节「逻辑模块替换约定」（十条合同 + 槽位表 + 三档验收）；HB-025 替换演练制度化扩到逻辑层；V1-P14 演练清单增补「逻辑槽位替换演练」。

## Alternatives considered

- **运行期热切换（dylib / `hot-lib-reloader` / `abi_stable`）** — 最强理由：不重启即可换逻辑，开发迭代快。被否：破坏 `world_hash` 连续性与重放型存档等式（`save_bytes` 存配置 + 命令日志，`restore_from_bytes` 重建后重放）；`hot-lib-reloader` 明确列出签名/结构体布局/泛型/`TypeId`/全局态与状态迁移限制，`abi_stable` 也只在启动期加载；还会引入 `unsafe` 与第三方 ABI 治理。需求可由 I-06 的检查点分叉满足。
- **WASM 沙箱逻辑模块（Extism / wasmi）** — 最强理由：第三方或 Mod 可写「真逻辑」，沙箱隔离、可热换。被否：与 I-01 裁决 B（数据 DSL、不建 `wb_script`）和 I-09 C（wasm 延后）冲突；进热路径有燃料计量/确定性/内存上限三重门控；本议题的读者是「更强模型/维护者经审校合并的 Rust 实现」，不是不受信任的第三方代码。若未来要开放，走 I-01 的五条重访条件与新裁决。
- **在 `wb_mod` 里加载代码模块（仿 Harmony/WorldBox NeoModLoader 的侵入式补丁）** — 最强理由：闭源宿主也能扩展，社区生态成熟。被否：R0 `CRATE-07` 规定 `wb_mod` 只依赖 `wb_core/wb_api/wb_data` 且不改世界，NFR-40 规定 Mod 仅数据 overlay；本项目的宿主源码可控，没有理由承担版本耦合、冲突与不可审计（WorldBox 的 HarmonyX 传递依赖事故即例）。
- **把 `SimSystem` 整体保留为唯一端口、为经济/政治/生命也立即提取细端口** — 最强理由：概念统一，一个端口管所有子系统。被否：三者的状态/名册/事实是 `world_hash` 与存档段的核心组成，且没有具体重写需求；立即端口化会扩大测试面与哈希口径风险。V2 出现真实需求再按 `ParallelChange`（先加端口包旧状态机→迁移→收缩）处理。
- **把每个热路径函数都提 trait（逐个体 `decide(actor)` 虚调用）** — 最强理由：细粒度可替换、便于单测替身。被否：违背 G5「热路径静态分发、跨层/进程边界才用 `dyn`」；每 tick 数千次虚调用阻碍内联，且易引入每实体分配，撞 `GATE-07`（`alloc_per_step.p95 == 0`）与 `STG-4U ≤0.30 ms`。端口一律做成每 tick 一次的批量调用。
- **`ModuleManifest` 指纹写进 `world_hash`** — 最强理由：实现身份随世界哈希强绑定，读档天然区分。被否：会让任何「语义等价重写」都改变 `world_hash`，T0 失去意义；实现身份属于「校验前置条件」而非「世界事实」，只进报告与读档/回放校验。
- **保持现状（只靠源码级替换，不提端口）** — 最强理由：零成本、零风险，审校后直接改文件也能替换。被否：无法用同一套验收自动对比新旧行为（T0 逐字节等价没有装配点可跑），读档/回放无法发现「块被换了」，且 V1-P14/HB-025 已要求替换演练制度化——逻辑侧无演练样例。

## Consequences

- **收益**：把「哪一块不好只改那一块」变成可执行骨架——槽位名=哈希域=审校单元；替换实现先过 T0（证明端口提取无损）再过 T1/T2（证明行为升级在界内）；差异面 = 一个模块目录 + 一行注册；`ModuleManifest` 让读档/回放不会静默退化；首批 5 个端口与 V1 的 AI/寻路/天气/生态范围天然重合。
- **代价与已知上限**：每个端口增加一层 trait 与默认适配器（约 0.5–1.5 人日 + 测试夹具）；端口批量调用带来的虚调用开销尚未实测（`exploration.md` Q-12-06 `[待验证]`，需 `wb_headless bench` 对照）；替代实现若忽略 `BudgetGuard` 不会被框架自动拦截（靠 T2 bench + Mutant 抓）；`EcologyModel` 端口归属（`wb_api` vs `wb_world`）待分层裁决（Q-12-05）；`ModuleManifest` 进存档 meta 需 R0 v0.4（`V04-LS-01` 候选），在此之前清单只进报告。
- **必须重访的信号**：① 出现「闭源/独立分发的逻辑模块」真实需求（重新评估 V2 动态加载门控）；② `STG-4U`/`STG-4P` bench 显示批量虚调用使子预算退化 >10%；③ `DecisionPolicy`/`PathPlanner` 等端口出现第二个长期并存的实现且无法收敛（说明「替换而非并存」纪律失效或端口切面不对）；④ 读档/回放路径切换到分段型编码（V0-03）时，所有端口的 `encode_state/decode_state` 需一并复核（当前 `FaunaSystem::encode_state` 为空）。
- **与既有裁决的关系**：不改 R0；不建 `wb_script`；不新增 crate/`SystemId`/存档段；不触碰 `wb_mod` 数据通道；I-06 分支、I-08 实验档、I-05 只读导演均按各自裁决衔接；本笔记置于 `implemented/architecture` 是记录「探索报告已落盘并给出约定」，正式采纳/延后由主进程 `verdict.md` 裁决。

## Verification

- 探索报告：`synthesis/ideas/I-12-logic-swap/exploration.md`（简体中文 ≥6,000 字；含 §4.2 模块清单表、§5 trait 草案、§6 A/B 验收、§9 采纳建议与 LS-T01…LS-T08 任务草案、§11 来源清单：成功抓取 24 条 URL + 失败 8 条诚实记录）。
- 登记：`synthesis/ideas/IDEAS_REGISTRY.md` 已追加 I-12 行（status=exploring）。
- 本笔记通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=synthesis/ideas/I-12-logic-swap/notes`）。
- 代码锚点复核（2026-12-21，`game` main 只读）：`wb_sim/src/session/systems.rs`（`SimSystem`）、`session/host.rs`（`register_system`/`remove_system`/`compute_state_hash`/`save_bytes`/`restore_from_bytes`）、`session/ports.rs`（`system_as`/`ai_state` 等）、`wb_api/src/power.rs`（`PowerHandler`）、`wb_sim/src/powers/registry.rs`（`PowerRegistry::builtin` 无替换 API）、`wb_sim/src/fauna/system.rs`（`FaunaSystem` 默认不注册）、`wb_headless/src/cli.rs`（`--dual`，无 `--module`/`ab`）。
