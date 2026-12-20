# I-12 探索报告：「Logic Swap / 可替换系统模块与隔离边界」——在确定性、预算与 R0 分层不变前提下的逻辑整体替换与 A/B 回归

> - 议题：I-12（天马行空实验室）｜阶段：exploration｜日期：2026-12-21
> - 范围：在《新世界盒》既有确定性内核（DetL1）、单步预算（1024² 默认档 P95 ≤4 ms / P99 ≤8 ms，`C-04/TIER-02`、`C-04/GATE-09`）、R0 分层（`C-03/CRATE-01..14`）与 I-01「数据 DSL、不建 `wb_script`」裁决不变的**前提下**，回答四件事：① 哪些逻辑模块（AI 决策、寻路、生态、经济、天气、神力 handler、叙事筛选等）值得设端口 trait、让一个独立实现**整体替换**同一模块；② 每个端口的 trait 草案（对象安全签名）；③ 替换后如何做可回归的 A/B 对比（同一 seed / 命令序列 → `state_hash`/`world_hash` 或行为指标）；④ V0/V1 只做哪些、哪些留到 V2 门控。目标不是给玩家做 Mod 脚本，而是给「更强的模型/后来的维护者审出某块不好 → 只改那一块、可验证地换掉」提供工程骨架（用户原话目的；D38/U38/U40、NFR-07）。
> - 本地锚点：`synthesis/blueprint/CONTRACTS-R0.md`（v0.3.2，下称 R0；§3.1 `:465-524`、§4.2 `:643-670`、§4.2.3 降级 `:674-685`、§4.2.4 `PATH-01` `:687-691`、§8.5 D44 `:1036-1057`）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（§6.1 NFR-05..08 `:861-864`、§6.2 ARCH `:905-912`、§7.4/§7.5）；`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`（§2 G2–G5 `:35-50`、§4 G9–G10 `:62-65`、§6 `:80-93`、§9 替换演练 `:128-134`）；`synthesis/blueprint/SHARED_CONTEXT.md`（M-08 `:101-110`、M-14 `:170-176`、§17 2026-12-21 `:184-196`）；`synthesis/blueprint/V1_SCOPE_PLAN.md`（V1-P14 `:68`）；`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`（12 端口/B-08 `:373`）；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`I-03-content-api-system/verdict.md`、`I-05-living-world-director/verdict.md`、`I-06-world-time-machine/verdict.md`、`I-08-evolution-lab/verdict.md`、`I-09-arena-programming/verdict.md`；`reports/34-worldbox-multiplayer/SUMMARY.md:4-5,29`、`reports/32-worldbox-mcp/SUMMARY.md:29`（WorldBox 本体 Mod 形态的本地调研锚点）。
> - 游戏代码锚点（`E:/新worldbox项目调查/game`，只读）：`crates/wb_sim/src/session/systems.rs`（`SimSystem` `:74-154`、6 个内置适配器 `:157-647`、`sort_systems` `:650-654`）、`crates/wb_sim/src/session/tick.rs`（`step` `:49`、`run_phase_systems` `:375-406`、`SystemExecutor::run` `:409-424`）、`crates/wb_sim/src/session/host.rs`（`SimSession` 字段 `:379-417`、`register_system`/`remove_system` `:935-960`、`compute_state_hash` `:1151-1195`、`save_bytes` `:1201-1240`、`restore_from_bytes` `:1254` 起）、`crates/wb_sim/src/session/ports.rs`（`GameSession for SimSession` `:109-228`、类型下钻访问器 `:57-106`）、`crates/wb_api/src/session.rs`（`GameSession` `:326-396`、`SessionDriver` `:402-437`）、`crates/wb_api/src/power.rs`（`PowerHandler` `:798-814`）、`crates/wb_sim/src/powers/registry.rs`（`PowerRegistry` `:1520-1552`、`set_meta` `:1616-1624`、`from_wb_data_defs` `:1629-1663`）、`crates/wb_sim/src/fauna/system.rs`（`FaunaSystem` + `impl SimSystem` `:84` 起）、`crates/wb_path/`（astar/flow/grid/queue/region/spatial/types）、`crates/wb_sim/src/path_bridge.rs:1-50`、`crates/wb_world/src/ecol/mod.rs:177`、`crates/wb_save/src/replay.rs:756-780`（`ReplaySim`）、`crates/wb_headless/src/cli.rs:76,118`（`--dual`）、`crates/wb_headless/src/report.rs:140-176,490-580`（`MetricsReport`）、`crates/wb_mod/src/{lib.rs,overlay.rs:1-14,reload.rs,sysid.rs:18-25,manager.rs:20-47}`、`crates/wb_sim/src/observatory/mod.rs:369`、`crates/wb_narrative/src/provider.rs:136-142`。
> - 资料快照：2026-12-21 经本机 WebFetch 直接抓取（WebSearch 工具当轮不稳定，多数结论以原文抓取为准；未 clone 任何仓库、未运行被调研项目）。成功抓取 24 条（W01–W24）、失败/被拒 8 条均记录在 §11；网页结论写 URL＋抓取日期。推断与归纳分别标 `[推断]`/`[归纳]`，项目/文档自述标 `[自述]`，未核验处标 `[待验证]`，成本数字标 `[估算]`。
> - 术语：沿用《新世界盒》统一口径——逻辑刻 tick、命令 Command、`StateHash@50`、`world_hash@400`、`PartsHash`、`Seed`/`world_seed`、`data_hash`/`content_hash`/`rule_hash`、`SystemId`、8 阶段（1 Command … 8 Event + `Publish` 子步）、槽位（slot）、端口（port）、模块清单（`ModuleManifest`）、替换演练、影子对比（A/B 双跑）。

---

## 0. 结论速览（先给判断，后文给证据）

**一句话结论**：I-12 不是要造一个插件框架或脚本引擎，而是把项目里**已经长出来一半**的东西——`SimSystem` 注册表、`PowerHandler`、`GameSession`/`SessionDriver`、`NarratorProvider`、`PassGrid`、`wb_mod` 之外的各子系统步进函数——收口成一张**「逻辑模块槽位表 + 对象安全端口 trait + 模块清单指纹 + A/B 双跑验收」**的约定：**替换的是编译进二进制的 Rust 实现（源码/PR 级、启动装配期选定），不是运行期热插拔的 DLL 或脚本**；用「同一 seed + 同一命令序列 → 逐检查点 `StateHash`/`world_hash` + 行为指标 + 不变量 + 预算」把替换的正确性变成可回归的门禁。V0 只做**约定 + 3 个零/低侵入改动 + 1 个替换演练样例（神力 handler 或 AI 决策）**；V1 才给 AI/寻路/天气/动物生态 4 个高频重写模块提取端口并落 `wb_headless ab` 对比命令；**运行期热切换、动态库/WASM 第三方逻辑、Mod 代码模块、经济/政治/生命周期端口**全部留到 V2 门控或直接驳回。

### 0.1 五条关键判断

1. **「整体替换」的正确形态是「装配期替换 + 离线 A/B」，不是运行期中途热插拔**：`SimSession` 的状态哈希把每个系统的 `name + state_hash` 混进 `world_hash`（`host.rs:1167-1182`），存档是「配置 + 命令日志重放」型（`host.rs:1201-1240`），读档会 `SimSession::new(config)` 重建全部内置系统再重放（`host.rs:1254-1267`）。中途换实现会同时破坏哈希连续性、回放等式与（未来的）P2 锁步准入；而「从检查点分叉两条世界各装配一种实现」正好可由 I-06 的时间机器分支承担。所以本议题只做**启动时选定实现、进程内同一构建对比、跨构建用 NWRP 回放校验**三件事。
2. **眼下最大的问题不是「没有 trait」，而是「端口后面的状态与装配被内置实现写死」**：`sim_as`/`ai_state()`/`econ_state()` 等访问器按具体类型 `downcast`（`ports.rs:57-106`）；`from_bootstrapped` 与 `restore_from_bytes` 只装配内置 6 系统（`host.rs:523-547, 682-698, 1259`）；`PowerRegistry::builtin()` 的 handler 是 `match meta.id` 硬编码（`registry.rs:1533-1547`），没有 `replace_handler`；`FaunaSystem` 甚至默认不注册。**不修这三处，任何「替换」都会静默退回内置实现或让宿主拿不到状态**——这比新增 trait 更优先、成本也低得多。
3. **替换后的验收在模拟游戏里就能做到「游戏级」的确定性**，不需要 FoundationDB 那种 hypervisor：因为内核已有 DetL1（同构建/同平台/同种子/同命令/同线程逐字节一致）、`--dual` 双实例逐 tick 对照（`wb_headless/src/cli.rs:76,118`）、`ReplaySim` 与 NWRP、`MetricsReport`（`report.rs:490+`）与观察台（`observatory`）。把「T0 合同等价（要求 `StateHash` 逐字节相同）/ T1 行为可接受（指标向量 + 不变量 + 阈值）/ T2 性能与预算（P95 ≤4 ms、阶段子预算、零分配、退化 ≤10%）」三档立起来，就是本项目的「differential testing + parallel run + golden replay」。
4. **靠「注入实现让算法可被替换」不等于把每个循环都变成 `dyn`**：G5 的原则是「热路径静态分发、跨层/进程边界对象安全 `dyn`」（`ARCHITECTURE_LAYERING_GUIDELINES.md:50`）。因此端口必须设计成**每 tick 一次（或每批一次）的批量调用**，模块内部保持单态内联；每次 `step()` 多出 6–8 次虚调用对 1024²/4 ms 预算可忽略（[推断]，未实测），但若把 `decide()` 做成逐个体虚调用 + 每实体堆分配，就会同时撞上 `GATE-07`（`alloc_per_step.p95 == 0`）与 `STG-4U ≤0.30 ms`。
5. **Logic Swap 与「Mod / 脚本」是三条互不重叠的扩展通道**：数据（RON + `wb_mod` overlay 五阶段 + 闭集 `PatchOp`）→ 内容作者；逻辑模块（本议题的端口 trait + 编译期注册表 + A/B 验收）→ 开发者/审校后局部重写（更强的模型也走 PR + 审校 + 门禁）；脚本 VM（`wb_script` 不创建、WASM deferred）→ 仍按 I-01/I-09 重访条件走新裁决。**不复活 `wb_script`、不公开 ABI、不承诺第三方二进制兼容**。

### 0.2 采纳建议速览

| 阶段 | 做什么 | 契约影响 | 预估成本 | 建议 |
|---|---|---|---|---|
| **V0（现在）** | ① 冻结「逻辑模块槽位表 + 端口约定」文档（本报告 §5.9 十条合同 + ARCH 指南补一节）；② 3 个低侵入改动：`PowerRegistry::replace_handler`、`SimSystem::impl_id()`/`SimSession::module_manifest()`、替换后 `system_as` 行为修正；③ `wb_headless scenario --module <slot>=<impl>` 仅测试驱动的装配开关 + 报告写 `module_manifest`；④ 1 个替换演练样例（**神力 handler** 优先，AI 决策随 V0b/V1 接线） | **零 R0 改动**；不改存档格式；不改 `wb_api` 公开类型（`PowerRegistry` 在 `wb_sim`） | 2–4 人日（[估算]，不含 harness 完整版） | **采纳** |
| **V1（V1-P14 门控内）** | ① 提取 4 个端口：`DecisionPolicy`（AI）、`PathPlanner`（寻路）、`WeatherModel`（天气/灾害）、`FaunaModel`（动物生态），默认实现=现有内置，行为零变化；② `ModuleManifest` 指纹进 `wb_headless` 报告与读档校验（模块不符**拒绝**，不静默回退）；③ `wb_headless ab` 对比命令 + 3 个 golden 场景（v0_slice 1000 tick / 10 年 4000 tick / 路径压力）；④ 替换演练制度化（HB-025 扩展：每里程碑 ≥1 个逻辑模块演练）；⑤ 存档 meta 的 `module_hash` 作为 R0 v0.4 候选登记（发布前不做） | 无新增 crate、无新依赖；R0 v0.4 仅 1 条候选（`V04-LS-01`：存档/报告记录模块清单指纹） | 首批 4 端口 4–7 人日 + harness 2–3 人日（[估算]） | **采纳（分阶段）** |
| **V2 门控** | 运行期同档热切换、动态库（`abi_stable`/`hot-lib-reloader`）/WASM（Extism/wasmi）第三方逻辑、Mod 代码模块、经济/政治/生命周期/生成管线端口、跨构建模块等价（DetL2） | 需新裁决 + R0 变更 | — | **延后/驳回**（见 §9.3） |

---

## 1. 问题定义：什么叫「逻辑模块可整体替换」

### 1.1 用户原意与工程翻译

用户对分层/模块化的核心目的原话是：**「之后更强的模型来审核时，万一哪一块做得不好，只要把那一块改掉就好了……或者哪一个逻辑不好，可以把这一块相对隔离出来」**（D38/U38/U40 背景；`GAME_DEV_REQUIREMENTS.md:863` NFR-07「接口 trait/适配层隔离易变实现」；`:911` 审校门禁要求检查「可替换性」）。把它翻译成可执行的工程目标，就是四件事：

- **一个模块 = 一个槽位（slot）**：例如 `ai.decision`、`path.planner`、`weather.model`、`eco.fauna`、`power.handler[<id>]`、`story.selector`。槽位有稳定名、所属阶段、状态哈希域、预算配额、状态编码契约。
- **同一槽位可换实现**：默认内置实现（builtin）之外，存在一个「独立实现」（可以是重写版、实验版、Mock/Null、或更强模型审校后提交的新算法），二者满足同一端口 trait + 同一合同（确定性、预算、不变量），装配时二选一。
- **替换不牵动别人**：换 AI 决策不碰寻路/天气/存档段；换天气不碰神力与 UI；替换的差异面（改动文件清单）可以写进审校记录。
- **换完能证明没坏事**：同一 seed + 命令序列下能与旧实现做 A/B：要么逐字节一致（合同等价的重构），要么在预先声明的行为指标与不变量阈值内（行为升级），且性能在预算内。

### 1.2 四种替换层级（LS-L1…LS-L4）与取舍

| 层级 | 名称 | 含义 | 例子 | 对确定性/预算的影响 | 本议题建议 |
|---|---|---|---|---|---|
| **LS-L1** | 源码级替换 | 直接改/换某模块的 Rust 文件或 crate 内子模块，重新编译 | 把 `wb_sim::ai::utility` 的评分函数重写 | 无额外开销；差异面靠文件边界 + 测试；无需 trait | **始终允许**（默认路径；不需要为它造 trait） |
| **LS-L2** | 装配期端口替换（进程内） | 槽位持有 `Box<dyn Port>`；启动/测试装配时选 builtin 或替代实现；同一构建可同时装两套做 A/B | `SimSession` 装配 `MockDecisionPolicy` 或 `UtilityRulePolicy` | 每 tick 每槽位 1 次虚调用（[推断] 可忽略）；零堆分配可保持；回放/联机要求装配一致（用清单指纹校验） | **本议题主推** |
| **LS-L3** | 编译期 feature 替换 | `#[cfg(feature = "alt_ai_gnn")]` 之类在编译期换实现 | 实验算法只在 `--features alt_modules` 构建中编入 | 发布构建零膨胀；但组合爆炸、CI 要覆盖多套构建 | **仅限实验/对照构建**，默认 feature 永远 builtin |
| **LS-L4** | 运行期热切换 / 动态加载 | 运行中从 `.dll/.so` 或 WASM 装入新实现并替换 | `hot-lib-reloader`、`abi_stable`、Extism/wasmi、Harmony 式补丁 | 破坏哈希连续性与回放等式；ABI/类型布局/`TypeId` 风险；沙箱需新门控 | **驳回（运行期）；动态加载延后 V2 门控**（§9.3） |

[归纳] 业界「可替换」的主流落点是 LS-L1/L2/L3：Bevy 的插件是**编译期装配**（`App::add_plugins`，`Plugin::build`），Unity Entities 的系统是**启动时自动发现 + 分组排序**，Factorio 的运行期脚本是唯一的 L4 形态、代价是严格的确定性锁步约束与一整类 desync 规则（§2）。本项目是确定性模拟内核，L4 的收益（不重启换逻辑）远小于其破坏面（回放、存档、锁步、状态迁移）。

### 1.3 不可动的硬约束（任何端口设计都要逐条过）

| 约束 | 口径（锚点） | 对端口设计的含义 |
|---|---|---|
| 确定性 DetL1 | 同构建×同平台×同种子×同命令×同线程逐字节一致；1 vs 8 线程、读档续跑一致（NFR-20，`GAME_DEV_REQUIREMENTS.md:876`） | 端口实现禁止墙钟/环境随机/浮点入裁决/`HashMap` 迭代序；随机只走 `stream(seed, sys, entity, tick, salt)`（NFR-23）；`state_hash()` 必须纯函数且廉价 |
| 随机与哈希 | `wb_core::blake3` 单源；`StateHash@50`、`world_hash@400`（M-14、M-08-2，`SHARED_CONTEXT.md:170-176,104`） | 模块状态哈希进入 `world_hash` 的 `name‖state_hash` 流（`host.rs:1167-1182`）；替换实现必须自带 `state_hash()`，并声明是否「哈希兼容」（T0）还是「哈希新域」（T1） |
| 单步预算 | 1024² P95 ≤4.00 ms、P99 ≤8 ms；阶段：2 Environment 0.55/1.10、3 Perception 0.40/0.70、4 Planning 0.50/0.80（4u 0.20/0.30 + 4p 0.30/0.50）、7 Cycle 0.20/0.30（`R0:648-663`） | 端口必须接收调用方给的 `BudgetGuard`/固定工作量配额，超额走 `deferred` 计数（不得静默丢）；`PathQueue` 硬守卫 1.0 ms（`R0:668`）、`PATH-01` 配额（`R0:687-691`）属于端口合同而非实现细节 |
| 零堆分配 | 核心 crate 热路径 `alloc_per_step.p95 == 0`（NFR-03、`GATE-07`） | 端口用**调用方提供的 scratch 缓冲**（`&mut DecisionScratch` 等）而不是返回 `Vec`；`encode_state()` 允许分配（仅存档/检查点调用） |
| R0 分层 | `wb_sim` 不依赖 `wb_mod/wb_net/wb_narrative/bevy_*`；`wb_api` 纯类型；`wb_path` 不依赖 `wb_world`；`wb_world` 不依赖 `wb_path`（`R0:471-484,518`） | 端口 trait 若需跨 crate 共享，只放 `wb_api`（纯类型、对象安全、无泛型方法）；`PathPlanner` 放 `wb_api::path` 才能让 `wb_path` 实现而不反向依赖 `wb_sim` |
| 脚本边界 | `wb_script` 保留名不创建；I-01 B（数据 DSL）；`PowerHandler` 无 `apply(&mut World)`（`wb_api/src/power.rs:793-796`） | 端口是**编译期 Rust trait**，不是脚本 ABI；不新增 `SystemId`（槽位复用既有 `SystemId`/阶段） |
| 8 阶段与排序 | 系统按 `(phase.number(), order, name)` 全序执行（`systems.rs:650-654`） | 替换实现必须声明同一 `phase()`/`order()`/`name()`；不得借替换改阶段顺序 |
| 存档/回放 | 当前 `save_bytes` 为「配置 + 命令日志重放」型（`host.rs:1201-1240`）；读档重建内置再重放 | 替代实现必须在读档/回放路径被**同样装配**；否则读档静默退化——需要 `ModuleManifest`/工厂注入 |
| 安全 | Mod 仅数据 overlay（无反射补丁/DLL/全量脚本）（NFR-40，`GAME_DEV_REQUIREMENTS.md:896`） | 替代实现只能来自通过审校合并进仓库的代码；`wb_mod` 不能加载它们 |
| 范围纪律 | I-01 B、I-03 B 分阶段、I-09 不进 V1；V1-P14「12 端口替换演练」（`V1_SCOPE_PLAN.md:68`） | 本议题是 V1-P14 的**逻辑侧延伸**，不另起门户、不挤占 V0 关键路径 |

---

## 2. 联网调研：成熟项目怎么做、怎么验

> 所有网页均在 2026-12-21 经 WebFetch 抓取原文后归纳；括号内为抓取日期。失败的抓取（RimWorld Wiki、Dwarf Fortress Wiki、WorldBox Fandom、Godot 文档、OpenTTD Wiki）记录在 §11.2，正文不引用其未核实内容，必要处用本地调研报告锚点并标 `[待验证]`。

### 2.1 实例调研表

| 来源（URL，2026-12-21） | 机制要点 | 可借鉴 | 不可照搬/边界 |
|---|---|---|---|
| Bevy `Plugin` trait（docs.rs/bevy/latest/bevy/app/trait.Plugin.html） | `build(&self, &mut App)` 必选；`ready/finish/cleanup/name/is_unique` 可选；按 `name()` 去重；可用函数当插件；`dyn Plugin` 支持 `downcast` | 「每个功能是一个插件，可增删替换」；同名即重复、可用 `is_unique=false` 允许重复注册；`cleanup` 在调度开始前清临时资源 | 我们的 `SimSession` 不是 ECS 调度器；`SimSystem` 已有 `name()` 唯一约束与全序排序，映射自然 |
| Bevy「Plugins」快速入门（bevy.org/learn/quick-start/getting-started/plugins/） | 引擎功能皆插件；`PluginGroup`（`DefaultPlugins`/`MinimalPlugins`）打包；第三方插件以 crate 依赖 + `add_plugins` 接入；例：无头服务器不装 `RenderPlugin` | 「组合根只做装配」；「同一套代码按需选不同插件集合」（无头 vs 图形、A/B） | 其插件在编译期链接；与 LS-L2 同层 |
| Unity Entities 系统与系统组（docs.unity3d.com/Packages/com.unity.entities@1.3/manual/concepts-systems.html） | 托管 `SystemBase`/非托管 `ISystem`，`OnCreate/OnUpdate/OnDestroy`；默认组 `Initialization/Simulation/Presentation`；`[UpdateInGroup]`、嵌套组、组内排序；`EntityCommandBufferSystem` 集中结构变更；Systems 窗口可查看更新顺序 | 阶段/组/排序的显式化；「结构变更走命令缓冲」与本项目 `Command`/`DeferredOps` 同构；「Systems 窗口」= 我们的调试面板/`module_manifest` | 自动 bootstrap 按类型发现系统；我们是显式 `Vec<Box<dyn SimSystem>>`，更适合确定性审计 |
| Factorio Lua API（lua-api.factorio.com/latest/） | 三阶段：Settings、Prototype（data）、Runtime（control，事件驱动）；Lua 5.2 子集；Mod 分发 | **数据阶段（定义原型）与运行阶段（事件逻辑）分离**——正是 `wb_data`（RON/overlay）与 `wb_sim`（Rust 逻辑）的分工；Mod 只能挂事件，不能替换引擎阶段本身 | 其运行期脚本是 L4 热逻辑，确定性代价见下条 |
| Factorio Wiki「Desynchronization」（wiki.factorio.com/Desynchronization） | 确定性锁步下 desync 是 bug 不是网络问题；Mod 侧原因：变量作用域错误、API 生命周期/事件处理不当、`on_load` 重算不一致；建议守数据生命周期、持久状态放 storage、用 heavy mode 自检 | 「替换/扩展逻辑后必须逐 tick 一致」；「状态必须可重建」（对应我们的重放型存档）；「自检模式」= 我们的 `--dual` | 不发生 L4 脚本，就没有一整类「运行期脚本破坏确定性」的风险 |
| Factorio Wiki「Modding」（wiki.factorio.com/Modding） | Mod 依赖/可选/不兼容声明；多人进房自动同步 Mod 精确版本；读档提示同步 | 「装配集合必须版本化、可核对」→ `ModuleManifest` + 清单指纹，存档/回放/联机校验 | Mod 是数据+脚本包；我们 Mod 仅数据 |
| Harmony（harmony.pardeike.net；github.com/pardeike/Harmony） | 运行期 monkey patch .NET 方法：原方法保留、可在前后执行、可改 IL；多 Mod 补丁可共存；起源于 RimWorld 社区 | 反例价值：L4 的「方法级打补丁」看起来最灵活 | 版本耦合、行为不可见、冲突难审计；RimWorld 的 XML 数据补丁（`PatchOperation*`）与本项目 `wb_mod::PatchOp` 同类；**我们只用显式端口 + 数据补丁** |
| WorldBox 本体 Mod 形态（本地：`reports/34-worldbox-multiplayer/SUMMARY.md:4-5,29`、`reports/32-worldbox-mcp/SUMMARY.md:29`） | 闭源 Unity 游戏，Mod 靠 NeoModLoader 编译型 .NET 程序集 + Harmony 约 94 处 patch + 反射注册表；非 ECS、非确定性帧同步；HarmonyX 传递依赖不匹配曾导致 DLL 不加载且只在 `Player.log` 报错 `[自述，来自本地调研]` | 说明「对闭源游戏做逻辑扩展」只能走侵入式 L4，脆且不可复现；反衬本项目有源码时用 L1–L3 端口更可控 | 不把 Harmony 式反射/补丁引入本项目（违背 R0 与 NFR-40） |
| DFHack（docs.dfhack.org/en/stable/） | 对 Dwarf Fortress 的「内存编辑库」：跨平台扩展环境，含 bugfix、自动化、modding 工具、Lua API、DFHack remote 接口 | 「官方不给口子 → 社区自建侵入层」的高维护成本样本 | 与游戏版本强耦合；我们是源码可控的确定性模拟，不需要也不允许内存层介入 |
| Extism（extism.org/docs/overview） | 面向多语言的 WASM 插件系统：宿主决定插件能拿到什么数据、返回什么 | 「宿主定义能力面」的沙箱插件思路 | 属 I-01 C-lite / I-09 C 的 WASM 路线，已 deferred；本议题不引入 |
| hot-lib-reloader（github.com/rksm/hot-lib-reloader-rs） | `#[hot_module]` + `libloading` 热重载 dylib；限制：函数签名/结构体布局不可变（否则 UB/崩溃）、不能泛型、全局态重初始化、ECS `TypeId` 类库跨重载失效、状态需 serde 迁移；macOS 需重签名 | 开发期「live programming」可用；**状态迁移**思路（序列化后重装）与我们的「检查点分叉」一致 | 生产不用 dylib 热重载；ABI/布局耦合与 `#![forbid(unsafe_code)]` 冲突 |
| abi_stable（docs.rs/abi_stable/latest/abi_stable/） | Rust↔Rust 动态库的稳定 ABI：`StableAbi` 派生、前缀类型/vtable、`sabi_trait`/`DynTrait`、加载期布局与版本检查；**不支持卸载**，面向启动期加载插件 | 若 V2 真要做第三方二进制插件，这是 Rust 侧最现实的积木（而非 C ABI/手写 vtable） | 加载期而非运行期；引入 `unsafe` 与第三方 ABI 治理；不在 V0/V1 |
| FoundationDB「Simulation and Testing」（apple.github.io/foundationdb/testing.html） | 单线程进程内确定性模拟整个集群；模拟网络/磁盘/机器/时间；注入连接失败、机器变慢/重启、网络分区等；`UNIT_TEST_SEED`/`--seed` 复现单个失败；Nightly 海量跑 | 「确定性模拟 → 完美可重复 → 种子复现失败」是本项目 DetL1 + 回放的同构物；「故障注入」启发我们给替代实现注入边界场景（缺内容、空世界、满载预算） | 我们不是分布式数据库，不建 hypervisor；不需要模拟网络（P2 锁步前） |
| TigerBeetle VOPR（github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md） | 把时钟/网络/磁盘桩化；一个 seed + git commit 可精确复现；检查器校验副本逐字节一致；断言在模拟中保持开启 | 「seed + 版本号即可复现」→ A/B 报告必须写 `git_sha` + `module_manifest` 指纹 + `seed` + `data_hash`/`rule_hash`；「逐字节一致检查器」→ T0 档 | 同上 |
| Antithesis「Deterministic Simulation Testing」（antithesis.com/resources/deterministic_simulation_testing/） | 控制时钟、线程交错、随机性；可回滚/重放/检查多点状态；故障注入与 fuzz 结合；两条路：①把非确定组件做成可插拔 ②在确定性 hypervisor 里跑普通软件 | ① 正是本项目架构（确定性内核、RNG 可派生、I/O 在宿主）；「可回滚并检查」对应检查点与第一处分歧 | 我们是游戏模拟，不引入商业 hypervisor |
| Marc Brooker「Invariants: A Better Debugger?」（brooker.co.za/blog/2023/07/28/ds-testing.html） | 用不变量替代断点/printf；确定性模拟器可暂停、检查全局状态、再推进；失败可重复 | 验收不只比哈希，还要**每步检查不变量**（四本账/守恒/无幽灵人口，NFR-25）；T1 档的核心 | — |
| Marc Brooker「Simple Simulations for System Builders」（brooker.co.za/blog/2022/04/11/simulation.html） | 简单模型常揭示反直觉行为；难点在建模取舍；「至少要做一些验证」 | 行为指标不必复杂到统计检验；几条曲线（人口/聚落/事件数）就能看出替换是否「跑偏」 | — |
| Marc Brooker「Building Correct Systems Software」（brooker.co.za/blog/2026/11/30/correctness.html） | 用规格定义正确；证明+模型检验+确定性模拟（turmoil）+ **变异测试**（「改动后测试必须失败」）；显式「未覆盖」清单 | **变异检验**纳入替换验收：造一个故意错的实现（改平局规则/少算一条规则），T0/T1 必须判失败，否则测试是摆设 | 形式化证明不在范围 |
| Wikipedia「Differential testing」（en.wikipedia.org/wiki/Differential_testing） | 同一输入跑多个实现对比，差异即疑似 bug；差异测试/背靠背测试；需可比较的多实现；无引导随机输入效率低 | A/B 双实现同一场景是标准的 differential testing；场景要覆盖边界（空/满载/灾变/迁都等） | 我们要的是「行为差异可解释」而非无脑 fuzz |
| Fowler「BranchByAbstraction」（martinfowler.com/bliki/BranchByAbstraction.html） | 引入抽象层 → 迁移调用方 → 新实现同一抽象 → 逐步切换 → 删旧；用 feature flag 在测试环境并行跑新旧对比 | 提端口、默认实现包旧逻辑、切换后删旧——正是本议题 V1 的迁移路径；「并行对比」= A/B | 它面向多年期大替换；我们每模块是小步 |
| Fowler「ParallelChange」（expand-migrate-contract）（martinfowler.com/bliki/ParallelChange.html） | 接口变更三阶段：扩展（新旧并存）→ 迁移 → 收缩（删旧） | 改端口签名时先加新方法（默认实现转调）再迁调用方最后删旧；`PowerRegistry::replace_handler` 这类只加不改 | — |
| Fowler「StranglerFigApplication」（martinfowler.com/bliki/StranglerFigApplication.html） | 找「接缝（seam）」、分批替换、过渡架构让新旧共存 | 「接缝」= 槽位；过渡架构 = 适配器把旧函数包成 `dyn Port` | — |
| Fowler「Feature Toggles」（martinfowler.com/articles/feature-toggles.html） | 发布/实验/运维/权限四类开关；**toggle point 与决策逻辑解耦**；优先静态配置入库；测试开/关两态；开关有「携带成本」，要清理 | A/B 开关应是**静态配置（CLI/测试装配）**而非常驻运行期开关；实验开关用完即删，避免「双实现腐烂」 | 不要为每个端口留一堆永久 flag |
| 本地：ARCH 指南 §9 替换演练（`ARCHITECTURE_LAYERING_GUIDELINES.md:128-134`）、V1-P14（`V1_SCOPE_PLAN.md:68`）、B-08 12 端口（`V0_ACCEPTANCE_CHECKLIST.md:373`） | 已有 UI/音频/内容/存档/无头五类替换演练要求；12 端口（Session/View/Tick/Command/Content/Save/Renderer/Ui/Audio/Input/Chronicle/Asset） | 本议题把「模拟逻辑槽位」补成第 13 类，沿用同一「演练 + 记录 + 验收」制度 | 不替代现有 12 端口演练 |

### 2.2 插件与系统热插拔的经验（六条）

1. **装配即组合（composition root）**：Bevy「功能=插件、`main` 只装配」与 Unity「系统按组排序、集中命令缓冲」都说明——可替换性的第一前提是**组合根不含领域逻辑**。本项目 `SimSession` 已把子系统收成 `Vec<Box<dyn SimSystem>>` 并按 `(phase, order, name)` 排序（`systems.rs:1-20, 650-654`），这一半已经对了；剩下的问题是「装配入口被写死成 `SimSession::new`」。
2. **名字就是身份**：Bevy 以 `Plugin::name()` 去重；本项目以 `SimSystem::name()` 去重、排序、作为哈希域标签与 `PartsHash` 分派键（`host.rs:1167-1182`）。替换实现**必须复用槽位名**（`"ai"`、`"weather"`…），另用 `impl_id` 区分实现——否则改名就会改变 `world_hash` 域，等于换了宇宙。
3. **数据阶段与运行阶段分离**：Factorio 三阶段把「定义/参数」与「运行逻辑」切开；本项目的对应物是 `wb_data`（RON/overlay/`content_hash`）↔ `wb_sim`（Rust 逻辑）。**能被数据表达的一律不进端口**（权重表、规则表、参数），端口只留给「算法/状态机结构」。
4. **在源码可控时，显式端口 &gt; 运行期打补丁**：Harmony/DFHack/WorldBox NeoModLoader 都是「闭源宿主 → 侵入式扩展」的产物，代价是版本耦合、冲突、不可审计（WorldBox 的 HarmonyX 依赖事故即例）。本项目有完整源码与分层契约，没有任何理由引入反射/IL 补丁/运行期热替换。
5. **动态库热重载是开发工具不是运行时架构**：`hot-lib-reloader` 自己列出的限制（签名/布局/泛型/`TypeId`/全局态/状态迁移）说明它适合 live-coding，不适合作为「存档兼容 + 确定性回放 + 锁步」系统的逻辑替换机制；`abi_stable` 也明确「不做卸载、面向启动加载」。
6. **开关要静态、要短命**：Fowler 的 feature toggle 经验——实验开关优先放源码/启动配置、开与关两态都测、用完删除。对我们即：`--module`（CLI/测试装配）而不是运行期 JSON 热切；替代实现若未被选中（或已被选为默认），旧实现应删除而不是常驻。

### 2.3 确定性模拟中「替换模块」的验证经验（六条）

1. **种子 + 版本 = 可复现失败**（FoundationDB `UNIT_TEST_SEED`、TigerBeetle「seed + git commit」）：A/B 报告必须固定 `git_sha`、`module_manifest` 指纹、`seed`、`data_hash`/`content_hash`/`rule_hash`、主机与线程数——项目 `MetricsReport` 已有这些字段（`report.rs:490-580`），补 `module_manifest` 即可。
2. **逐字节等价检查器**（TigerBeetle 副本逐字节一致）：对「不改语义的替换/重构」设 T0 档——检查点 `StateHash`/`world_hash` 逐字节一致，这是最强、最便宜的门禁。
3. **不变量 + 每步检查**（Brooker 2023）：对「有意改行为」的替换设 T1 档——四本账（人口/物料/物种/营养）、守恒、无幽灵人口、`audit_violations=0`（NFR-25），外加行为指标向量。
4. **差分测试要有可解释的差异**（Differential testing）：A/B 输出的不是「不同」，而是「从第几 tick 起、哪个 `PartsHash` 部件、哪个系统状态哈希、哪条事件先分叉」——项目已有 `FirstDivergence`/`DivergenceReport` 与 `system_state_hash(name)` 可复用（`host.rs:928-933`；`report.rs:391-490`）。
5. **变异检验：确认测试能抓错**（Brooker 2026「we check that the tests fail if things are changed」）：每个端口配一个 `Mutant` 实现（改平局、少算一条规则、忽略预算），T0/T1 必须判 FAIL，否则该端口的验收是形式主义。
6. **时间压缩与长跑**：VOPR/Antithesis 用种子探索大量状态；我们的对应物是 `wb_headless longrun`、3 种子 × 20,000 tick（V1-P12）与 `observatory` 的种群/性状曲线。A/B 不只要「100 tick 一眼对」，要跑至少 1 世界年（400 tick）到 10 年（4,000 tick）。

### 2.4 对《新世界盒》的适用边界

- **要学的**：组装根 + 同名槽位 + `impl_id`；数据/逻辑分离；A/B 三档（逐字节 / 不变量+指标 / 预算+退化）；差异定位；变异检验；静态开关、用完删旧；清单指纹随报告/存档/回放。
- **不学的**：运行期热重载 dylib、IL/内存补丁、WASM 沙箱脚本（已被 I-01/I-09 冻结）、ECS 自动发现（我们要显式注册以便确定性审计）、分布式 hypervisor。
- **一句话**：本项目的问题不是「缺一个插件系统」，而是「把已有的组装点、状态路径与哈希口径整理成可替换合同」。

---

## 3. 本项目现状盘点（`game` main 代码锚点）

### 3.1 已经具备的端口与注册表（事实）

1. **`SimSystem` 可插拔注册表（最接近 Logic Swap 的现有物）**：`wb_sim::session::SimSystem: Send`（`systems.rs:74-154`）——`name() -> &'static str`（哈希域/去重/排序键）、`phase()`、`order()`、`step(&mut SimContext)`、`state_hash() -> u64`、`encode_state()/decode_state()`（默认空/拒非空载荷）、若干只读投影（`snapshot_entities`/`snapshot_settlements`/`population`/`settlement_count`/`realm_count`/`event_count`）与 `as_any()/as_any_mut()`。`SimSession` 持有 `systems: Vec<Box<dyn SimSystem>>`（`host.rs:392`），提供 `register_system`（同名拒绝、重排、重算哈希缓存）与 `remove_system`（`host.rs:935-960`）。内置适配器 6 个：`EconSystem`（Cycle,10）、`LifeSystem`（Cycle,20）、`PoliSystem`（Cycle,30）、`AiSystem`（Planning,10）、`StorySystem`（Event,10）、`WeatherSystem`（Environment,10）（`systems.rs:157-647`）。另有未默认注册的 `FaunaSystem`（Cycle,40；`fauna/system.rs:84` 起，文档注明「默认不自动注册本系统；由宿主/测试经 `register_system` 显式注册」）。
2. **会话/工厂端口**：`GameSession: Send`（`wb_api/src/session.rs:326-396`）与 `SessionDriver`（`:402-437`）；`SimSession` 全部实现（`ports.rs:109-228`），`SimSessionDriver` 为生产工厂（`ports.rs:290-360`）。这是 wb_app / wb_headless 的共同宿主端口（12 端口之 Session）。
3. **神力端口**：`PowerHandler { preview(&self, &dyn WorldView, &PowerOp) -> PowerPreview; resolve(&self, &dyn WorldView, &PowerOp, Tick) -> Result<Resolution, RefuseReason> }`（`wb_api/src/power.rs:798-814`），无 `apply(&mut World)`；`PowerRegistry`（`registry.rs:1520-1552`）持有 52 条 `PowerEntry { meta, handler: Arc<dyn PowerHandler> }`，`builtin()` 以 `match meta.id` 挂 12 个示范 handler + 40 个占位（`:1533-1547`），`from_wb_data_defs` 只覆盖元数据（`:1629-1663`）。**没有** `replace_handler`/`with_handler`。
4. **叙事端口**：`NarratorProvider { propose(&mut self, &NarrativeRequest) -> Result<RawOutput, ProviderError> }`（`wb_narrative/src/provider.rs:136-142`），已有 `TemplateNarrator`（`:256`）与 `StubNarrator`（`:544`）——事实上已是「默认实现 + 测试替身」的可替换形态，但默认关闭、不进 `world_hash`（I-05 边界）。
5. **寻路数据端口**：`PassGrid`（`wb_api/src/path.rs:164`），`WorldMap` 在 `wb_world::passgrid` 实现；`wb_sim::path_bridge` 是生产桥（`path_bridge.rs:1-50`）。**寻路算法本身没有端口**：`wb_path` 的 `astar`/`flow`/`queue` 是具体函数/结构。
6. **天气/灾害「写入口」已窄化**：`WeatherSink`（`wx/weather.rs:1795`）与 `HazardSink`（`wx/hazard.rs:431`）只允许天气/灾害改写 `moist`/雪位等受限字段；`WeatherSystem::step` 依次调用 `step_weather(&mut self.weather, ctx.world, tick, &mut self.budget)` 与 `step_hazards(&mut self.hazards, ctx.world, tick)`（`systems.rs:632-640`）。
7. **动物生态可行性端口**：`FaunaHabitat`（`fauna/habitat.rs:36`）由 `WorldMapHabitat` 适配；`FaunaSystem::step` 只经 `FaunaHabitat` 读世界（`fauna/system.rs:91-100`）。
8. **其它既有 trait（12 端口/周边）**：`ContentSource`（`wb_api/src/content.rs:191`）、`WorldView`/`ViewSource`（`view.rs:512/80`）、`SaveCodec`（`save.rs:214`）、`ChronicleView`（`chronicle.rs:156`）、`HookHost`/`SectionWriter`/`SnapshotSource`/`SaveSectionProvider`（`command.rs:878-1036`）、`ReplaySim`（`wb_save/src/replay.rs:756-780`）、`SystemExecutor`/`PhaseObserver`（`wb_sim/src/schedule.rs:20-35`）。
9. **wb_mod 只有数据**：清单/依赖图、overlay 五阶段（Register→Load→Patch→Finalize→Hash/Publish，`overlay.rs:1-14`）、8 类闭集 `PatchOp`、分层哈希、`mod_data` 编解码、Mod `SystemId` 分配表（`0x8000..=0xFFFF`，按 `(topo_layer, mod_id)` 连续分配，`sysid.rs:18-25`）、热重载三档 `ReloadTier::{T0None,T1Data,T2Restart}`（`reload.rs:35` 起）、`ModManager` 事务启用（`manager.rs:20-47`）。无代码加载。

### 3.2 组合根、哈希与存档对替换的四个硬约束（关键发现）

**发现 A：替换会改变 `world_hash`，除非新实现刻意保持 `state_hash` 兼容。** `compute_state_hash()` 对每个系统 `h.update(name.as_bytes()); h.update_u64(sys.state_hash());`，并只把 6 个内置名映射到 `PartsHash` 部件（`host.rs:1167-1182`）；`register_system/remove_system` 会 `rehash_now()`（`host.rs:947,956,1078-1084`）。含义：① 槽位名必须复用（否则哈希域变了）；② 一个「语义等价的重写」只有在 `state_hash()` 与原实现逐位一致时才能过 T0——这要求端口把**状态哈希口径**写成合同（例如 `state_hash = mix64(规范字段…)`，或由共享的 `hash_state_fields()` 辅助统一），而不是让实现自由发挥；③ 非内置名（如 `fauna`）目前只进总 `world_hash` 不进 `PartsHash`——A/B 定位时应以 `system_state_hash(name)` 为准。

**发现 B：读档/回放路径只装配内置实现。** `save_bytes` 存 `config + 命令日志 + pending + expected_world_hash`（`host.rs:1210-1240`）；`restore_from_bytes` 先 `SimSession::new(payload.config)`（内置 6 系统）再逐 tick 重放命令并校验哈希（`host.rs:1254-1267`）。`from_gen_output/from_bootstrapped` 同样硬编码推入内置适配器（`host.rs:523-547, 682-698`），且 `SimConfig` 本身被序列化进存档载荷。含义：替代实现没有「登记入口」，读档后会**静默**变回内置实现（然后哈希校验失败或行为漂移）。V1 必须二选一或都做：把模块工厂接进 `SimSessionDriver`/`restore` 路径；或在载荷/存档 meta 写 `module_manifest` 指纹，不符即拒绝（`RestoreError::ModuleMismatch`），绝不静默回退。

**发现 C：宿主按具体类型下钻，替换后状态「消失」。** `ports.rs:57-106` 的 `system_as<T>()` 依赖 `as_any()` downcast；`econ_state()/life_state()/ai_state()/story_state()/poli_world()/weather()/hazards()` 全部 `system_as::<XSystem>()`。用自定义 `impl SimSystem` 删掉 `"ai"` 后，`ai_state()` 返回 `None`；凡依赖它的宿主路径（bootstrap 注入、观察台、存档段、测试）都会退化或跳过。含义：替换一个槽位时，调用方必须改为**面向端口 trait 取只读视图**（例如 `DecisionPolicy::stats()` / `AiPort::read()`），而不是面向内置类型。

**发现 D：隔离是「合同级」的，不是「能力级」的。** `SimContext` 直接给 `&mut WorldMap`、`&mut EditState`、`&mut CommandQueue`、`&mut BudgetGuard`（`systems.rs:47-68`），`run_phase_systems` 每系统只做 `budget.try_consume(1)` 的粗粒度记账（`tick.rs:378-403`）。一个替代实现理论上可以绕过 `CommandQueue` 直改世界、或忽略预算。内置天气/灾害/动物已把写入口窄化成 `WeatherSink/HazardSink/FaunaHabitat`——**新端口应继承这种「窄上下文」传统**（端口只拿它需要的 sink/只读视图/预算/scratch），而不是都拿整个 `SimContext`；同时合同里写明「只能经 ctx.commands 或 sink 写」。

### 3.3 缺口与隐患清单（按优先级）

| 编号 | 缺口 | 锚点 | 影响 | 建议处置 |
|---|---|---|---|---|
| G-1 | `PowerRegistry` 不能替换 handler | `registry.rs:1520-1552` 无 `set_handler` | 12 个示范神力无法做「替换演练」；新 handler 只能改 `match` 源码 | V0：加 `replace_handler`/`with_handler`（`Arc<dyn PowerHandler>`） |
| G-2 | `SimSystem` 无实现标识 | `systems.rs:74-154` | 报告/存档无法区分 builtin 与替代实现 | V0：加 `impl_id() -> &'static str`（默认 `"builtin"`）+ `module_manifest()` |
| G-3 | 读档/回放硬编码内置装配 | `host.rs:523-547,682-698,1254-1267` | 替代实现读档后静默丢失 | V1：工厂/清单注入 + 不符即拒 |
| G-4 | 宿主用具体类型下钻 | `ports.rs:57-106` | 替换后状态访问失效 | V1：端口只读视图 + 保留内置下钻给 builtin |
| G-5 | 哈希只映射 6 个内置部件名 | `host.rs:1173-1181` | 新槽位无法进入 `PartsHash` 定位 | V1：`PartsHash` 增可选扩展槽或维持 `system_state_hash(name)` 通道（推荐后者，零 R0 改动） |
| G-6 | `SimSystem::encode_state/decode_state` 默认为空/拒绝，`FaunaSystem::encode_state` 为空 | `systems.rs:95-112`；`fauna/system.rs` 文档 | 若 V0-03 从「重放型存档」切到「分段型」，替代实现的状态无段可落 | V1 端口合同要求 `encode/decode`（或显式标 `ReplayOnly`） |
| G-7 | 预算只有每系统 1 单位的粗记账；阶段子预算靠模块自觉 | `tick.rs:382`；`R0:650-663` | 重实现超 `STG-4U ≤0.30 ms` 不会被框架拦截 | V1：端口提供 `budget_hint`/固定工作量配额 + bench 门禁；不靠墙钟判逻辑失败 |
| G-8 | `wb_path` 算法无端口、`PathQueue` 墙钟遥测混在队列内 | `wb_path/*`；ARCH 指南 `:126` 提到 `wb_path::queue` 的 `Instant::now()` 仅遥测需隔离 | 换寻路算法要么改 `wb_sim` 调用点要么改 crate | V1：`wb_api::path::PathPlanner` 端口（`wb_path::queue` 实现，默认内置） |
| G-9 | 无 A/B 对比命令 | `wb_headless/src/cli.rs` 仅 `scenario/bench/longrun`；`--dual` 只做同实现双实例 | 替换验收只能手写测试 | V0/V1：`--module` + `ab` 子命令（§6.6） |
| G-10 | 替换演练只覆盖表现层/存档等 12 端口 | `V0_ACCEPTANCE_CHECKLIST.md:373`；`V1_SCOPE_PLAN.md:68` | 逻辑模块（AI/生态/天气/寻路/神力）无演练样例 | V0：神力 handler 演练；V1：AI/天气演练 |

---

## 4. 可替换模块清单（按隔离度分级）

### 4.1 分级口径

- **S（已隔离）**：已有跨层 trait + 可注入装配 + 测试替身；替换零结构改动（只差「装配入口/注册 API」）。
- **A（可加端口，低改动）**：已有明确函数边界/窄 sink，加一个对象安全 trait + 默认适配器即可，不改状态布局与哈希口径。
- **B（需重构状态边界）**：状态与组合根/其他系统/存档段耦合，提端口要先拆状态读写与哈希口径。
- **C（不应设端口 / 暂不值）**：内核不变量极强（哈希金值、寸格热路径），替换只会以源码级 LS-L1 进行。

### 4.2 总表

| # | 模块 | 现有承载 | 现有端口/入口 | 隔离度 | 重写收益（为何想换） | 主要风险/成本 | 建议阶段 |
|---|---|---|---|---|---|---|---|
| 1 | 单条神力 handler | `wb_sim::powers::handlers`（12 个） | `PowerHandler`（`wb_api:798`）；`PowerRegistry`（缺 replace API） | **S** | 单个神力行为最容易被审出问题（范围/衰减/回执）；换一个不影响其余 51 个 | 极低；需在注册表加 `replace_handler` | **V0 演练样例** |
| 2 | 会话/会话工厂 | `SimSession`/`SimSessionDriver` | `GameSession`/`SessionDriver`（`wb_api/src/session.rs:326-437`） | **S** | 宿主测试/回放/无头已可换 | 低（已有 Mock 测试） | 已完成（12 端口） |
| 3 | 叙事 provider（LLM/模板/录制） | `wb_narrative::provider` | `NarratorProvider`（`provider.rs:136`） | **S** | 模型/提示/模板可换；默认关、不入哈希 | 低 | 已完成；不在本议题范围 |
| 4 | 内容源 | 宿主 `ContentSource` | `wb_api::content::ContentSource`（`:191`） | **S** | Fs/Memory/Pack 替换 | 低 | 已完成 |
| 5 | 存档编解码/存储 | `wb_save` + 宿主 `SaveStore` | `SaveCodec`、`SaveStore` | **S** | 压缩/格式演进 | 低 | 已完成 |
| 6 | **AI 决策策略**（效用评分 + 规则选择 + job 选择） | `wb_sim::ai::{utility,rules,claim}`；`AiSystem` 调 `planning_phase_step` | 无（函数直调） | **A** | 最强重写收益：{算法、权重、规则求值} 最可能被更强模型整体重写；便于实验（I-02、I-08）与定位 | 须保 `4U ≤0.30 ms`、零分配、平局全序、`AiState` 哈希口径；批量调用 | **V1（首批）** |
| 7 | **寻路规划器**（A*/流场/队列/预算） | `wb_path::{astar,flow,queue,region,spatial}` + `path_bridge` | `PassGrid`（数据面）；算法无端口 | **A** | 原型流场 9.3–10.3 ms 曾超预算；换算法/分区/预算策略收益大；便于对比 A* vs 流场 vs Portal | 硬守卫 1.0 ms、`PATH-01` 配额、`Unknown≠No`、无墙钟；`PathPlanner` 须放 `wb_api::path` | **V1（首批）** |
| 8 | **天气/灾害模型** | `wb_sim::wx::{Weather,HazardTable}` + `WeatherSystem` | `WeatherSink`/`HazardSink`（已窄化） | **A** | 13 天气 + 14 灾害 FSM 规则多；换模型不改世界其他部分；易做对照实验 | 天气子帽 ≤0.13 ms、`moist`/雪位写入口、`PartsHash.weather` | **V1（首批）** |
| 9 | **动物/生态步进** | `wb_sim::fauna::{FaunaState,FaunaSystem}`；`wb_world::ecol::step_ecology` | `FaunaHabitat`（已窄化）；`FaunaSystem` 未默认注册 | **A** | 生态平衡/食性/繁殖参数最容易「调坏」；可替换步进器做 A/B；生态尖峰 5.3 ms 需切片 | `wb_world::ecol` 在 `wb_world`（不依赖 `wb_sim`），端口位置需选 `wb_world` 或 `wb_api`；循环预算 0.20/0.30 ms；`encode_state` 未实现 | **V1（首批，Fauna 优先；Eco 步进 V1b）** |
| 10 | **故事筛选/导演选择** | `wb_sim::story::{sift,importance,observer}`；I-05 B-lite Director | 无（函数） | **A** | 筛选规则/重要性评分可换；只读、不进哈希、无状态 → 最低风险的「纯函数 A/B」 | 必须保持只读、不写世界、不入 `world_hash`（I-05 边界） | **V1（低成本，可作第 5 个端口）** |
| 11 | 经济子系统 | `wb_sim::econ::{state,market,recipe,settlement}`；`EconSystem` | `SimSystem` 槽位 `"econ"` | **B** | T0–T3 经济规则重写 | 状态大、与 `PartsHash.items`/存档耦合；测试面大 | V2 评估 |
| 12 | 政治/聚落/外交 | `wb_sim::poli::*`；`PoliSystem` | `SimSystem` 槽位 `"poli"` | **B** | 战争/外交/tick 40 周期重写 | 同上（`PartsHash.realms`） | V2 评估 |
| 13 | 生命周期/人口 | `wb_sim::life::*`；`LifeSystem` | `SimSystem` 槽位 `"life"` | **B** | 生老病死/关系/情绪重写 | 名册编码是存档/`world_hash` 核心（`roster_bytes`） | V2 评估 |
| 14 | 调度/频率表 | `wb_sim::freq/schedule` | 数据 `freq.ron` | **B/C** | 一般不改 | 改调度=改确定性骨架 | 不设端口（数据调整即可） |
| 15 | 元素/CA/网格物理/生成管线 | `wb_world::{terrain,elem,gen,ecol,edit}` | `BridgeSink`/`TileRead`/`HotSource`（局部） | **C** | 重写只会是源码级 | 金值（`gen_golden`/`GEN_VERSION`）、16 B 热层、全图哈希 | 不设端口（LS-L1） |
| 16 | 哈希/存档段/存档格式 | `wb_world::hash`、`wb_save` | — | **C** | 不可替换 | R0 冻结 | 不设端口 |
| 17 | RNG/`mix64` | `wb_core::rng` | — | **C** | 不可替换 | 全部确定性之源 | 不设端口 |
| 18 | 渲染/UI/音频/输入 | `wb_render`/`wb_app` | `Renderer`/`UiBackend`/`AudioBackend`/`InputBackend` | **S** | 已有 12 端口与演练 | — | 不在本议题 |

[归纳] 上表把「隔离度 A」集中在 5 个位置：**AI 决策、寻路规划、天气/灾害、动物生态、故事筛选**——它们的共同点是「已有一个相对独立的步进函数 + 窄数据面（`WorldView`/`PassGrid`/`FaunaHabitat`/`WeatherSink`/只读事件）」，且都是「规则/算法多、易被审出问题、重写收益高」的部位。这也与 V1 范围（生态/气候/元素/神力/AI/寻路）天然重合。

### 4.3 A 类之外：为什么经济/政治/生命放 V2

三者虽已是 `SimSystem` 槽位（技术上今天就能 `remove_system("econ")` + `register_system(...)` 换掉），但：① 它们的状态编码/名册/事实是 `world_hash` 与存档（`roster_bytes`/`facts_bytes`）的组成（`wb_api/src/session.rs:356-372` 注释）；② `EconState`/`LifeState`/`PoliWorld` 的内部字段被观察台、bootstrap、多系统交叉引用（`from_bootstrapped` 直接注入三者）；③ 替换它们的收益目前没有具体重写需求。因此**现在不提取专门端口**，保留 `SimSystem` 槽位作为「已知但未演练」的粗粒度替换口；待 V2 出现真实重写需求再按 §5.9 合同提端口（`ParallelChange` 式：先加端口默认包旧状态机，再迁移）。

### 4.4 C 类的理由

- 元素/CA/生成：`gen` 有金值哈希与 `GEN_VERSION`（M-14 已把 `GEN_VERSION` 2→3），CA 受 `STG-2A/2B`、活跃块与全图最坏 1.79 ms 约束；任何「换实现」都应走源码 PR + `gen_golden` 重录，而不是端口。
- 哈希/存档段/RNG：R0 冻结的契约面，是 A/B 的「尺子」，不能变成被替换的对象。

---

## 5. 端口 trait 草案（签名）

> 设计原则（对齐 G5、`wb_api` 纯类型、`#![forbid(unsafe_code)]`、对象安全、无泛型方法）：① trait 放 `wb_api`（跨 crate 共享）或 `wb_sim` 内部模块（仅 `wb_sim` 自用）；② 只读输入用 `&dyn Trait`/`&[...]`/结构体视图，不用 `&mut WorldMap`（除非沿用 `SimSystem`）；③ 输出写进调用方提供的 `&mut` 缓冲/scratch，避免每 tick 分配；④ 每个端口都带 `state_fingerprint()`（或 `state_hash()`）与可选的 `encode/decode`；⑤ 错误穷举而非 panic（库路径禁 `unwrap/expect`）。
>
> 以下为**草案**（非最终 R0 文本）；`Phase`/`Tick`/`Cell`/`Layer`/`PowerOp`/`WorldView`/`RefuseReason`/`Receipt` 等均引用既有类型，不新造。

### 5.1 通用：模块槽位、实现标识与清单指纹（`wb_api::module` 或 `wb_api::session`）

```rust
/// 模块槽位契约版本（合同变更时递增；与 `WB_API_VERSION` 独立）。[草案]
pub const MODULE_CONTRACT_VERSION: u16 = 1;

/// 一个可替换槽位的稳定描述（纯数据；`no_std` 风格，无分配，可拷贝）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModuleSlot {
    /// 槽位名（= `SimSystem::name()`；同时是 `world_hash` 域标签；替换实现**必须复用**）。
    pub slot: &'static str,
    /// 所属逻辑阶段（`wb_sim::phase::Phase` 的公开枚举；不在 `wb_api` 的话放 `wb_sim` 版）。
    pub phase: u8,
    /// 同阶段排序键（与内置实现相同）。
    pub order: u32,
    /// 该槽位的状态哈希域（`PartsHash` 部件名或 `None` = 仅进总 `world_hash`）。
    pub part: Option<&'static str>,
}

/// 一个已装配槽位的「实现清单条目」：确定性、可序列化、可比较。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleEntry {
    pub slot: &'static str,
    /// 实现标识：内置实现恒为 `"builtin"`；替代实现用稳定短名（如 `"utility-rule-v1"`）。
    pub impl_id: String,
    /// 实现版本（语义/行为变更时递增）。
    pub impl_version: u32,
    /// 槽位合同版本（`MODULE_CONTRACT_VERSION` 或端口级版本）。
    pub contract_version: u16,
}

/// 模块清单：按 `slot` 升序规范排序；`fingerprint()` = blake3（长度前缀规范编码）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleManifest {
    pub entries: Vec<ModuleEntry>,
}
impl ModuleManifest {
    pub fn canonicalize(&mut self);                 // 按 slot 排序、去重（重复 → 诊断）
    pub fn fingerprint(&self) -> [u8; 32];          // 写入报告/存档/回放头（不直接进 world_hash）
}
```

对现有 `SimSystem` 的最小增量（不改既有方法签名）：

```rust
pub trait SimSystem: Send {
    // …既有 name/phase/order/step/state_hash/encode_state/decode_state/快照投影…
    /// 实现标识（默认 `"builtin"`；替代实现必须覆盖为稳定短名，用于 ModuleManifest/读档校验）。
    fn impl_id(&self) -> &'static str { "builtin" }
    /// 实现版本（行为/状态布局变更时递增；默认 1）。
    fn impl_version(&self) -> u32 { 1 }
}
```

组合根增量（`wb_sim::session`）：

```rust
impl SimSession {
    /// 当前已装配模块清单（按 slot 升序）。
    pub fn module_manifest(&self) -> ModuleManifest;
    /// 以清单校验替代同槽位系统（先 `remove_system(slot)` 再 `register_system`；
    /// 若存在按具体类型的宿主访问器依赖则拒绝或记录诊断——见 §3.2 发现 C）。
    pub fn replace_system(&mut self, system: Box<dyn SimSystem>) -> Result<(), SimError>;
}
```

装配/恢复路径（V1，解决发现 B）：

```rust
/// 槽位工厂：读档/回放/新建时按 `ModuleManifest` 重新装配（在 `wb_sim`，由宿主注入）。
pub trait ModuleFactory: Send + Sync {
    fn slot(&self) -> &'static str;
    fn impl_id(&self) -> &'static str;
    fn build(&self, env: &ModuleEnv<'_>) -> Result<Box<dyn SimSystem>, ModuleError>;
}
pub struct ModuleEnv<'a> { pub seed: u64, pub width: u32, pub height: u32,
                           pub builtin: &'a dyn BuiltinStates } // 从存档段/重放恢复的内置初态
```

> 注：`SimConfig` 被序列化进当前重放型存档载荷（`host.rs:1223-1238`），**V0/V1 不往 `SimConfig` 加模块字段**（避免存档兼容变更）；模块选择走宿主装配/测试参数，指纹只进报告与（V1 后期、R0 v0.4 候选）存档 meta。

### 5.2 神力 handler：复用 `PowerHandler` + 注册表替换 API

```rust
// wb_sim::powers::registry —— V0 新增（只加不改）
impl PowerRegistry {
    /// 以替代 handler 覆盖某条神力的实现；返回被替换的旧 handler（`None` = id 越界）。
    /// 元数据（半径/冷却/成本/参数表）保持不变；`PowerStatus` 由调用方经 `set_meta` 决定。
    pub fn replace_handler(&mut self, id: PowerId, handler: Arc<dyn PowerHandler>)
        -> Option<Arc<dyn PowerHandler>>;
    /// 以「handler 名 → 工厂」的编译期表构建注册表（内容 `PowerDef.handler` 字段选择实现）。
    /// 未登记的名字保留 `UnimplementedHandler`（占位），不 panic。
    pub fn with_handlers(handlers: &BTreeMap<&'static str, Arc<dyn PowerHandler>>) -> Self;
}
```

合同要点：`preview` 与 `resolve` 必须同源（同一 `Resolution` 推导）；`resolve` 纯函数、无墙钟/全局随机（随机只用 `mix64(tick, power, center, salt)` 或调用方传入的派生种子）；不改世界（写世界由 `PowerRuntime` 经 `EditState` 执行）；`PowerHandler` 本身无 `state_hash`（handler 应无状态；若替代实现持有冷却等状态，必须外置到 `PowerState` 而不是 handler 内）。

演练样例（V0）：`MockMeteorHandler`（同一 `resolve` 结果但实现独立，或刻意改范围）替换 `meteor`，跑 `wb_headless scenario` 的 `Power(Meteor)` 用例对比回执/`world_hash` 变化。

### 5.3 AI 决策：`DecisionPolicy`（`wb_sim::ai::policy`）

```rust
/// 一次 tick 内该策略需要评估的全部请求（批量；避免逐个体虚调用与分配）。
pub struct DecisionRequest {
    pub tick: Tick,
    /// 只读事实视图（由调用方从 `WorldView`/`AiState` 组装；不含 `&mut`）。
    pub actors: ActorFactsView,          // 稳定 id/needs/位置/可见格/事件标签的只读切片
    pub rules: RuleQueryView,            // wb_data DSL 编译后的规则索引只读视图（I-01 B）
    pub weights: &'static Weights,       // I-02 B0 权重表（数据）
    pub think_due: &[u32],               // 本 tick 到期思考的 actor 下标（分频错峰后）
}
pub struct DecisionOut {
    pub choices: Vec<JobChoice>,         // 复用 wb_sim::ai::rules::JobChoice
    pub explanations: Vec<Explanation>,  // 可解释理由（"可点开查一生"）
}
pub struct DecisionScratch { /* 调用方持有并复用：score 缓冲、候选表、规则命中位集 */ }

/// AI 决策端口（对象安全；每 tick 每槽位调用 1 次）。
pub trait DecisionPolicy: Send {
    /// 处理本 tick 的一批请求；写入 `out`（`out` 已被调用方 `clear()`，容量可复用）。
    /// 必须确定性：无墙钟/环境随机/HashMap 迭代序；随机只经 `rng`（派生流）。
    /// 必须遵守预算：写满 `scratch` 后余量记入 `deferred` 并返回。
    fn decide(
        &mut self,
        req: &DecisionRequest<'_>,
        rng: &mut PolicyRng<'_>,
        scratch: &mut DecisionScratch,
        out: &mut DecisionOut,
    ) -> DecisionStats;                  // { evaluated, deferred, rule_hits, … }
    /// 状态指纹（进入 `AiSystem::state_hash()` 的规范字段；见 §3.2 发现 A）。
    fn state_hash(&self) -> u64;
    fn impl_id(&self) -> &'static str { "utility-rule-v1" }
}
```

默认实现 `UtilityRulePolicy`：把现有 `UtilityScorer::score_all/choose` + `rules::select_job` + `claim` 仲裁原样包进来，**首版行为逐字节不变**（过 T0）。`AiSystem` 内部改为持 `Box<dyn DecisionPolicy>`（默认 `UtilityRulePolicy`），`AiState` 的哈希口径不变——即「端口提取不改哈希」。

### 5.4 寻路：`PathPlanner`（`wb_api::path`，由 `wb_path::queue` 实现）

```rust
/// 寻路请求（纯数据；`priority` 数值小者先；`max_expansions` 来自 `C-04/PATH-01` 档位）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathRequest {
    pub ticket: PathTicket,          // 稳定票据（按请求序分配；队列内全序）
    pub from: Cell, pub to: Cell, pub layer: Layer, pub profile: u8,
    pub priority: u8, pub max_expansions: u32,
    pub blacklist_until: u64,        // 冷却/黑名单（tick）
}
/// 结果三态 + 挂起；`Unknown` 永不等同 `No`（R0/SYS-0032）。
pub enum PathOutcome {
    Found(Box<[Cell]>),              // 含起终点；长度受配额约束
    No,                              // 真不可达/端点不可站
    Unknown,                         // 预算耗尽（调用方提高预算或降级）
    Failed(FailKind),                // 队列拒绝/取消/超限
}
/// 固定工作量预算（由调用方给出，逻辑配额而非墙钟）。
#[derive(Clone, Copy, Debug)]
pub struct PathWorkBudget { pub max_requests: u16, pub max_expansions: u32, pub max_flow_nodes: u32 }
pub struct PathPollOut<'a> { pub results: &'a mut Vec<(PathTicket, PathOutcome)>, pub stats: PathStats }

/// 寻路服务端口（对象安全；`wb_sim` 每 tick 在阶段 4 调 1 次 `poll`，请求按需入队）。
pub trait PathPlanner: Send {
    fn request(&mut self, req: PathRequest) -> Result<(), PathRequestError>;
    fn cancel(&mut self, ticket: PathTicket);
    /// 在固定工作量预算内推进；写结果与统计（`pending/completed/unknown/flow_built`）。
    fn poll(&mut self, budget: PathWorkBudget, tick: Tick, out: &mut PathPollOut<'_>);
    fn state_fingerprint(&self) -> u64;   // 缓存/流场的规范哈希（空缓存=常量）
    fn impl_id(&self) -> &'static str { "astar-flow-v1" }
}
```

合同要点：**只能经 `PassGrid` 读地形**（不持 `&mut WorldMap`）；`Found` 路径必须逐步合法（相邻步 `step_cost` 有值）；同输入同 tick 结果全序确定（tie-break 用 `PATH_TIE` 派生种子而非 `HashMap`）；`poll` 不得读墙钟（`wb_path::queue` 现有 `Instant` 仅遥测需移出或 feature 隔离，ARCH 指南 `:126` 已点名）。默认实现 `wb_path::queue::PathQueue` 加一层 `impl PathPlanner`；A* 与流场两种后端可各为一实现做 A/B（短距/长距分档指标）。

### 5.5 天气/灾害：`WeatherModel`（`wb_sim::wx::model`）

```rust
/// 天气/灾害可写世界的窄面：复用既有 `WeatherSink`/`HazardSink`（不暴露整张 `WorldMap`）。
pub trait WeatherWorld: WeatherSink + HazardSink {}
impl<T: WeatherSink + HazardSink> WeatherWorld for T {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeatherStep { pub deferred_units: u32, pub cells_updated: u32, pub hazards_stepped: u32 }

/// 天气 + 灾害模型端口（对象安全；`WeatherSystem::step` 每 tick 调 1 次）。
pub trait WeatherModel: Send {
    /// `seed` 为 `world_seed`；随机只经 `stream(seed, SystemId::WEATHER, 0, tick, salt)`。
    fn step(&mut self, tick: Tick, seed: u64, world: &mut dyn WeatherWorld,
            budget: &mut BudgetGuard) -> WeatherStep;
    fn state_hash(&self) -> u64;                     // 与现有 `hash_weather ⊕ hash_hazards` 同口径
    fn encode_state(&self) -> Vec<u8>;               // 规范编码（存档/检查点）
    fn decode_state(&mut self, bytes: &[u8]) -> Result<(), ModuleError>;
    fn impl_id(&self) -> &'static str { "weather-hazard-v1" }
}
```

默认实现 `BuiltinWeatherModel { weather: Weather, hazards: HazardTable }` 原样包 `step_weather` + `step_hazards`；`WeatherSystem` 保留 `weather()`/`hazards()` 只读访问（内置调试/测试用），但宿主不再依赖它们判逻辑。预算：天气子帽 ≤0.13 ms（`C-04/ENV-01`）与 `budget.begin_tick()` 语义保留。

### 5.6 动物/生态：`FaunaModel`（复用 `FaunaHabitat`）

```rust
/// 动物群落步进端口（对象安全；`FaunaSystem::step` 调 1 次）。
pub trait FaunaModel: Send {
    fn step(&mut self, tick: Tick, habitat: &mut dyn FaunaHabitat) -> FaunaStepStats;
    fn state_hash(&self) -> u64;                        // 现 `FaunaState::state_hash()` 口径
    fn encode_state(&self) -> Vec<u8>;                  // 现为空 → V1 补（或标 ReplayOnly）
    fn decode_state(&mut self, bytes: &[u8]) -> Result<(), ModuleError>;
    /// 只读实体投影（供 `SimSystem::snapshot_entities`；沿用 `FaunaState::iter`）。
    fn entities(&self) -> Vec<EntityView>;
    fn pop_count(&self) -> u32;
    fn drain_events(&mut self, out: &mut Vec<FaunaEvent>);
    fn impl_id(&self) -> &'static str { "fauna-v1" }
}
```

默认实现 `FaunaStateModel` 包装 `FaunaState`；两栖「陆生 `wb_world::ecol` 生态步进」在其后按同法提 `EcologyModel`（签名接 `&mut WorldMap` 的受控视图或 `EcoSink`；因 `ecol` 在 `wb_world`，端口 trait 需放 `wb_api` 或 `wb_world`，由 `wb_sim` 装配——**这是 V1b 的取舍点，见 Q-12-05**）。

### 5.7 故事筛选/导演选择：`StorySelector`（只读，不进哈希）

```rust
/// 一世界年/一事件窗口内的候选事件（只读切片；`HistoryEvent` 的稳定 id/kind/tick/importance）。
pub struct StoryCandidate { pub event: HistoryEventView, pub kind_tag: u16, pub importance_hint: u16 }
pub struct StoryPick { pub event_id: u64, pub score: u16, pub reason: ReasonTag }

/// 故事筛选端口（I-05 B-lite 只读导演）：纯函数、无状态、不写世界、不进 `world_hash`。
pub trait StorySelector: Send + Sync {
    fn select(&self, tick: Tick, candidates: &[StoryCandidate], cap: usize,
              out: &mut Vec<StoryPick>) -> SelectStats;
    fn impl_id(&self) -> &'static str { "importance-sift-v1" }
}
```

用途：A/B 极简（输入事件切片 → 输出 `Vec<StoryPick>` 的文本对拍，无需跑世界）；也是「纯函数替换」的示范端口。若未来 LLM 导演回归，须遵守 I-05 裁决（只读、可选、默认关）。

### 5.8 V2 草案（仅占位，不采纳入库）

- `EconomyModel`（`step_economy` 的端口化：输入 `EconState` 受控视图 + `tick` + 种子；输出 `EconStepStats`；保留 T0–T3 记账不变量）。
- `PolityModel`（`PoliWorld::step` 端口化）。
- `LifeModel`（`tick_life` 端口化；名册编码必须与存档段 7 一致）。
- 三者共同前提：`roster_bytes`/`facts_bytes` 编码单源已对齐（`wb_api/src/session.rs:367-372` 注释要求 V0-02/V0-03/V0-08 对齐）、`encode_state/decode_state` 真正落地（G-6）。

### 5.9 每个端口的「十条合同」（写入模块 README + trait 文档注释）

1. **槽位身份**：`slot`/`phase`/`order` 与内置一致；`impl_id`/`impl_version` 稳定且唯一（进入 `ModuleManifest`）。
2. **确定性**：无墙钟、无环境随机、无 `HashMap` 迭代序、无浮点入裁决（或仅用白名单）；随机只经 `stream(seed, sys, entity, tick, salt)`；平局用稳定 id 升序或 `*_TIE` 派生种子。
3. **状态哈希**：`state_hash()` 纯函数、无分配、O(状态规模) 但只在 `StateHash@50`/`world_hash@400`/`rehash_now` 调用；语义等价重写必须逐位一致（T0）。
4. **预算**：接收 `BudgetGuard`/固定工作量配额；超额记 `deferred`（可见、不静默丢）；不因墙钟判逻辑失败；阶段子预算见 `R0 C-04/STG-*`。
5. **零分配热路径**：逐步调用不分配（scratch 由调用方提供）；`alloc_per_step.p95 == 0`（GATE-07）。
6. **写世界**：只经允许的 sink/`CommandQueue`/`EditState`；不得持实体引用跨 tick；不得改 `shadow`/视图状态。
7. **状态编码**：`encode_state/decode_state` 规范、带版本；暂不支持的显式标 `ReplayOnly` 并在清单注明。
8. **错误**：不 panic、不吞错；错误进 `system_errors` 或 `Result`，附上下文。
9. **测试**：正/反/边界单测 + 固定场景 golden + 变异实现（Mutant）必须被验收抓出。
10. **审计面**：一个槽位一个模块目录/README（职责、状态、哈希口径、预算、合同版本、替换方法）；替换实现的差异面 = 该目录 + 注册一行。

---

## 6. A/B 对比与回归验收方法

### 6.1 总体结构：同一场景、两种装配

```text
seed + ScenarioFile（命令序列）+ content pack（data/content/rule_hash）
        │
        ├─ A：模块清单 = builtin（默认）
        └─ B：模块清单 = builtin 但替换 1 个槽位（如 ai.decision = alt）
        ▼
两者各自跑 N tick：逐检查点记录 StateHash / PartsHash / 各 system_state_hash
  + 事件与回执流 + 行为指标向量 + 不变量审计 + 预算/分配遥测
        ▼
对比器：T0 逐字节 / T1 指标与不变量 / T2 预算与退化 → 报告（JSON）+ 首处分歧
```

实现途径二选一（推荐同时具备）：
- **同进程双装配**（V0 起）：`wb_headless scenario --module <slot>=<impl> --module-ab` 在进程内建 A/B 两个 `SimSession`（各自 `register/replace`），逐 tick 步进并比哈希——同构建、同平台，天然满足 DetL1 的对照条件。
- **同构建双进程 / 跨构建回放**（V1）：A、B 各跑一次输出 NWRP + 指标；`replay --verify --strict` 校验各自确定性；跨构建对比只做 T1/T2（行为与预算），T0 需同构建。

### 6.2 三档验收

| 档 | 适用 | 判据（全部满足才 PASS） | 工具/字段 |
|---|---|---|---|
| **T0 合同等价（Contract-equivalent）** | 纯重构/端口提取/不打算改行为的替换（如 `UtilityRulePolicy` 包旧逻辑） | ① 逐检查点（每 50 tick `StateHash`、每 400 tick `world_hash`、末 tick 全量）A 与 B **逐字节相同**；② `PartialHash` 各部件相同；③ `TickReport.events`/`receipts` 序列相同；④ `audit_violations == 0`；⑤ 双方各自 `--dual` 通过 | `state_hash`/`world_hash`/`PartsHash`/`system_state_hash(name)`；`FirstDivergence` |
| **T1 行为可接受（Behavior-acceptable）** | 有意改行为的替换（新算法、新平衡、实验实现） | ① 不变量全过（四本账/守恒/无幽灵人口/`audit_violations=0`、`system_errors=0`）；② **场景声明**的指标阈值在 ≥5 个种子上满足：指标向量 = {人口/聚落/政权/事件数(分 kind)/物种存活与种群曲线/性状均值与趋势/天气覆盖与灾害次数/路径 completed·unknown·pending/`ai_evals_per_tick`/`rules_evaluated_per_tick`/`deferred_evals`}，阈值形如「10 年人口 ∈ A×(0.85..1.15)」「T0 物种无一灭绝」「事件总数 ≥ A×0.8」；③ 确定性：B 自己 `--dual` 一致；④ 报告写 `module_manifest` 指纹 + `git_sha` | `MetricsReport` + `observatory`（`PopulationCurve`/`TraitTrajectory`/`NicheRelation`/快照）+ 场景 `Assertion/CheckSpec` |
| **T2 性能与预算（Budget-safe）** | 所有替换 | ① 1024² `step_ms.p95 ≤ 4.00`、`p99 ≤ 8.00`（`C-04/TIER-02`）；② 阶段 P95 在 `STG-*` 内（如 AI `4U ≤0.30`、路径 `4P ≤0.50` 且 `path_ms_p95 ≤1.00` 硬守卫、天气子帽 ≤0.13）；③ `alloc_per_step.p95 == 0`；④ 相对 A 的 P95 退化 ≤10%（NFR-19）或不超过该槽位分配的预算余量；⑤ 3 次取 P95 中位并报波动；⑥ 降级计数（`deferred_evals`/`path_backlog`/`weather_cover_blocked`）不高于 A 的 1.25× 或场景阈值 | `wb_headless bench`/`scenario`；`StepStats`/`ProcessMetrics`（`report.rs:78-176`） |

> 对「AI 重写」的默认推荐：**先 T0 后 T1**。把旧逻辑包成默认实现并过 T0（证明端口提取无损）→ 再写替代实现过 T1/T2（证明行为升级在界内）。两档分开报告，避免「既改结构又改行为」时无法归因。

### 6.3 行为指标向量的最小集合（T1 用）

1. **宏观量**：`population`（`SimSession::population`）、`settlement_count`、`realm_count`、`event_count`（`host.rs:882-904`）。
2. **过程指标**（`report.rs:140-176`）：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`flow_fields_built`、`deferred_evals`、`active_chunks`、`weather_cover_blocked`、`hazard_budget_exceeded`、`alloc_per_step_max`。
3. **观察台派生**（`observatory`）：物种 `PopulationCurve`（峰值/灭绝 tick/趋势）、`TraitTrajectory`（均值/中位/变化率）、`NicheRelation`（食性边）。
4. **事件直方图**：按 `EventKind` 计数（`story::event`）与编年史 `ChronicleEntry` 分档计数。
5. **系统自述**：`DecisionStats`/`PathStats`/`WeatherStep`/`FaunaStepStats`（端口返回的统计；uint/int，可序列化）。

### 6.4 差异定位：首处分歧（复用现有设施）

- 引擎内已有 `FirstDivergence`/`DivergenceReport`（`report.rs:391-490`；`wb_api` 有 `FirstDivergence` 类型，见 ARCH 指南 `:100`）。
- A/B 对比器在 T0 失败时报告：首个不同的 tick → 该 tick 首个不同的 `PartsHash` 部件 → 对应 `system_state_hash(name)` → 该 tick 的 `TraceEvent` 序列首个不同项（`actor/target/kind/reason/detail`，`driver.rs` 的 `TraceEvent` 字段）。这把「换了一块后哪坏了」从「整个模拟不匹配」缩到「某槽位在某 tick 的某条决策」——正是隔离边界的回报。

### 6.5 变异检验（测试能抓错）

每个端口在测试里配至少 3 个 **Mutant**（不发布）：
- M1 确定性变异：把平局规则改成 `reverse` 或改用未登记随机 → T0/T1 必须失败（或 `--dual` 失败）。
- M2 语义变异：少评估一条规则/把优先级写反/把 `Unknown` 当作 `No` → T1 场景断言必须失败。
- M3 预算变异：忽略 `BudgetGuard` 或每 tick 分配 `Vec` → T2 必须失败（`alloc_per_step_max > 0` / P95 超限）。
[归纳] 来自 Brooker 2026「we check that the tests fail if things are changed」与项目审校第 ⑨ 项「测试能区分错误实现」（ARCH 指南 `:92`）。

### 6.6 命令与产物草案

```text
# V0（仅测试驱动；默认 feature 不含替代实现）
wb_headless scenario <name> --module power.handler.meteor=mock --dual --json out/meteor_ab.json
# V1
wb_headless ab --scenario v0_slice --ticks 1000 --seeds 3271,1,7 \
    --a builtin --b ai.decision=alt-utility \
    --profile t0|t1|t2 --report out/ab-ai-year10.json
# 跨构建 / 复现
wb_headless replay --verify --strict --nwrp out/a.nwrp   # 各自确定性；报告含 module_manifest
```

报告新增字段（`MetricsReport` 扩展，不改既有字段语义）：`module_manifest: [{slot, impl_id, impl_version, contract_version}]`、`module_fingerprint`（32B 十六进制）、`ab`（仅 `ab` 子命令：`a`/`b` 两份摘要、`first_divergence`、`verdicts: {t0, t1, t2}`）。

### 6.7 测试成本估算（[估算]，人日，含审校）

| 项 | 一次性 | 每端口追加 | 说明 |
|---|---:|---:|---|
| `replace_handler` + `impl_id`/`module_manifest`（V0） | 1–2 | — | 小步，串行合入 |
| `--module` 装配开关 + 报告字段（V0） | 1–2 | — | 仅测试驱动，无存档影响 |
| 端口提取（trait + 默认适配 + 归档旧函数） | — | 0.5–1.5 | 视状态耦合度（AI/天气/动物 1–1.5；故事筛选 0.5） |
| 替代实现 / Mock / Mutant ×3 | — | 0.5–1.5 | 每端口测试夹具 |
| Golden 场景（声明阈值 + 5 种子） | 2–3 | 0.5–1 | 3 个场景共享 |
| `wb_headless ab` 对比器 + T0/T1/T2 判据 | 2–3 | 0.5 | 首个端口摊薄 |
| Model 侧 bench（1024²，P95/P99，3 次） | 1 | 0.5 | 复用 `wb_headless bench` |

**总计**：V0 约 2–4 人日；V1 首批 4 端口的「端口+默认实现」约 4–6 人日，harness+首批场景+首个替代实现约 4–6 人日（[估算]；不含 V1 其它接线工作）。

---

## 7. 边界：与 `wb_mod` overlay、I-01 DSL、其它裁决的关系

### 7.1 三层扩展的分工（一张表钉死）

| 层 | 机制 | 谁能改 | 生效时机 | 确定性/哈希影响 | 裁决锚点 |
|---|---|---|---|---|---|
| **数据层** | RON 内容 + `wb_mod` overlay 五阶段 + 闭集 `PatchOp` + `SafeFields` T1 数据热重载 | 内容作者 / Mod（玩家可装） | 新世界/新开局（T2 默认 `NewWorldOnly`） | 进 `data_hash`/`content_hash`/`rule_hash`；不进可执行代码 | I-03 B；`wb_mod`（`overlay.rs:1-14`、`reload.rs`） |
| **逻辑模块层（本议题）** | 编译期 Rust trait 端口 + 默认实现 + 替代实现（经审校合并） + `ModuleManifest` 指纹 + A/B 验收 | 开发者 / 审校后的重写（含更强模型提交的 PR） | 构建期 + 启动装配期（同一构建可 A/B 双装配） | 不改 R0 分层；不新增 `SystemId`/crate；`state_hash` 进入哈希（口径见合同） | 本议题；R0 `CRATE-*`；ARCH G2/G5/G10 |
| **脚本层（冻结）** | `wb_script`（保留名不创建）、WASM（wasmi/Extism）、Rhai 等 | 当前无人 | 未来若重访 | 需新裁决 + 新门控 | I-01 B（C-lite/D deferred）；I-09 C deferred；R0 `CRATE-06` |

### 7.2 为什么不在 `wb_mod` 里加载代码

- R0：`wb_mod` 只依赖 `wb_core/wb_api/wb_data`，不依赖 `wb_sim` 内部（`R0:477`）；`wb_sim` 不依赖 `wb_mod`（`R0:479,518`）——分层上 Mod 与模拟内核**无代码通道**。
- NFR-40：Mod 仅数据 overlay，无反射补丁/DLL/全量脚本（`GAME_DEV_REQUIREMENTS.md:896`）。
- `wb_mod` 的 `ReloadTier` 已把「影响模拟的变化」定义为 T2 重启（`reload.rs:35-60`），没有「运行期换逻辑」这一档；Mod 的 `SystemId` 分配表（`sysid.rs:18-25`、`0x8000..=0xFFFF`）是给**数据驱动的 Mod 系统**预留的编号空间，不等于允许加载代码。
- I-01 裁决与 R0 `CRATE-06`：脚本层重访需满足「核心闭环稳定、DSL v1 冻结、≥5 真实用例、script-bench 实测且满足 M-05、6–9 人周独立排期」；本议题不触碰这些条件。

### 7.3 与 I-01（规则 DSL）、I-02（权重表）、I-03（内容 API）的边界

- **能用数据表达的行为 → 留在 DSL/数据**：`RuleDef`（trigger→when→then）与权重表（`weights.ron`，I-02 B0）继续承载「内容级行为差异」；新增物种/规则/神力参数 0 行 Rust（NFR-04、G9）。
- **连数据驱动的「求值器/选择器」本身**也进端口：例如 `DecisionPolicy` 默认实现消费 `RuleQueryView` + `Weights` 数据——**换的是「怎么解释规则」，不是「规则是什么」**。这避免把 I-01 DSL 的语义变更伪装成「换模块」。
- **神力**：`PowerDef`（`wb_data`）提供参数/冷却/成本；handler 是 Rust 实现。V0 的 `replace_handler` 让同一 `PowerId` 可挂不同实现做演练；未来若 `PowerDef` 增 `handler` 名字段（`registry.rs:1648-1650` 的 TODO），用 `with_handlers` 的编译期表选择——**未知名字 → 占位拒绝**，不是脚本。
- **I-03 内容 API**：`content_hash`/`rule_hash` 不变；模块清单指纹是**另一条哈希角色**（执行代码身份），不混入 `content_hash`。

### 7.4 与 I-05 / I-06 / I-08 / I-09 的关系

- **I-05（活世界导演 B-lite）**：`StorySelector` 只读、无状态、不进 `world_hash`——天然符合「Narrative 永不进 `world_hash`」「LLM 不得当导演」。
- **I-06（时间机器）**：运行期换逻辑若真需要，等价于「从检查点分叉并把分支装配成另一种实现」（If-世界分支），不需要运行期热切换；A/B 报告可与分支对比共用 `world_hash` 口径（注意 `world_hash` 含 `world_id`，对拍时按 I-06 结论用同 `world_id` 或专用口径）。
- **I-08（演化实验室 P1 条件实验档）**：A/B 的「profile t1 阈值声明」可作为 `LabProfile` 的一种实验参数形态登记（独立命名空间、闭集、可分享）——V1 之后衔接，不在本议题新增 R0 字段。
- **I-09（竞技场）**：不相关；`wb_arena` 未来若存在，可把 `DecisionPolicy` 当宿主侧策略接口复用，但竞技场规则仍用闭集 DSL（不引入 wasm）。

---

## 8. 风险与代价

| 风险 | 具体表现 | 严重度 | 缓解 |
|---|---|---|---|
| **性能：虚调用与内联损失** | 每 tick 6–8 次 `dyn` 调用的开销可忽略（[推断]，未实测）；但若端口做成逐个体/逐格调用（如 `decide(actor)`），每 tick 数千次虚调用 + 阻碍内联，`STG-4U ≤0.30 ms` 与 `GATE-07` 危险 | 中 | 端口**批量**（每 tick 一次 `decide_batch`/`poll`）；scratch 由调用方持有；端口内部单态循环；bench 列为 T2 必测 |
| **性能：预算被重实现吃穿** | 框架只做每系统 1 单位粗记账（`tick.rs:382`）；替代实现可能忽略 `BudgetGuard` 或墙钟超阶段子帽 | 中 | 合同要求固定工作量配额 + `deferred` 计数；`STG-*` 子帽进 `ab --profile t2`；`PathQueue` 保留 1.0 ms 硬守卫 |
| **确定性：新实现引入非确定源** | 墙钟/环境随机/`HashMap` 迭代序/浮点；平局不稳定；`state_hash` 依赖分配地址 | 高 | 合同 + 静态扫描（`GATE-14` 无浮点/无 HashMap 序）+ `--dual` + Mutant M1；trait 文档明确随机入口 `PolicyRng`（派生流） |
| **确定性：重建/读档静默退化** | 替代实现未在读档/回放路径装配 → 静默变回内置（发现 B） | 高 | V1：`ModuleManifest` 指纹进报告/存档候选；`restore_session` 对不符清单**拒绝**（`ModuleMismatch`），绝不静默；V0 明确「替代实现仅用于新会话测试，不用于读档」 |
| **哈希口径分裂** | 语义等价的重写因 `state_hash` 字段序不同而过不了 T0；或有人为过 T0 直接返回常量 | 中 | 合同 #3：状态哈希由共享辅助函数/规范字段序定义；审校检查 `state_hash` 覆盖全部规范状态；Mutant 检验 |
| **二进制膨胀** | 每个替代实现都编进发布包会线性涨体积（NFR-44） | 低–中 | 替代/实验实现放 `#[cfg(test)]` 或 `--features alt_modules`（LS-L3）；发布默认仅 builtin；被采纳的替代实现**替换**旧实现而非并存（Fowler「用完删旧」） |
| **测试成本与维护** | 每端口要契约测试 + golden + 3 Mutant + bench；长期多套实现会腐烂 | 中 | 只为首批 4+1 槽位设端口；每端口一个 README；开关静态且短命；未选中实现不常驻 main |
| **过度抽象** | 把每个函数都提 trait → `dyn` 海洋、IDE 跳转断裂、审校更难 | 中 | 封闭集合用枚举不用 trait（G5）；C 类明确不设端口；「无真实重写需求不提端口」（经济/政治/生命留 V2） |
| **治理：强模型重写绕过审校** | 「换个实现」被当成绕过既有门禁的捷径 | 中 | 替换实现与普通 PR 同门禁（fmt/clippy/test/分层/审校十项/D38 架构检查）；差异面（槽位目录 + 注册一行）写进审校记录；R0 变更照走 `[CONTRACT-CHANGE]` |
| **存档兼容** | 若把模块字段加进 `SimConfig`（被序列化的重放载荷）会破坏旧档 | 中 | V0/V1 不加 `SimConfig` 字段；`module_manifest` 仅报告侧 + 存档 meta 候选（R0 v0.4，`V04-LS-01`） |

---

## 9. 采纳建议（V0 / V1 / V2 门控）

### 9.1 V0（现在；零 R0 改动；2–4 人日，可并入现有修复/接线波次）

1. **冻结约定**：把本报告 §5.9「十条合同」+ §4.2 槽位表 + §6.2 三档验收写成 `synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md` 的补充小节（或 `synthesis/ops/` 下的「Logic Swap 约定」），并给 `SimSystem`/`PowerHandler`/`GameSession` 的 crate 根 `//!` 注明「可替换槽位」身份。
2. **3 个低侵入改动**（全在 `wb_sim`，不动 `wb_api` 公开类型语义、不动存档）：
   - `PowerRegistry::replace_handler(id, Arc<dyn PowerHandler>) -> Option<Arc<dyn PowerHandler>>`（+ `with_handlers` 可选）；
   - `SimSystem::impl_id()/impl_version()` 默认方法 + `SimSession::module_manifest()` / `replace_system()`；
   - 替换后类型下钻的明确语义：`system_as::<AiSystem>()` 返回 `None` 时（被替换）调用方不得 panic/静默跳过——至少在 `ports.rs` 文档写明，并让 `ai_state()` 等返回 `None` 成为测试断言之一。
3. **测试驱动装配开关**：`wb_headless scenario --module <slot>=<impl>`（仅测试/开发路径；默认无替代实现；`module_manifest` 写入报告 JSON）。
4. **1 个替换演练样例**：**神力 handler**（`meteor` 或 `rain` 的 `Mock`/替代实现替换 → 同一 `PowerOp` 序列，对比 `preview`/`resolve`/回执与 `world_hash` 变化；若语义等价过 T0，若故意改范围过 T1 并记录差异）。样例放在 `wb_sim/tests/` 或 `wb_headless` 场景，不发布。
5. **不做**：不新增 crate、不新增 `SystemId`、不改 R0、不改存档格式、不碰 `wb_mod` 代码路径、不引入 dylib/WASM。

### 9.2 V1（在 V1-P14 / HB-025 门控内；4–7 人日 + harness 4–6 人日 [估算]）

1. **首批 4 端口**（默认实现=现有内置，先过 T0 行为零变化）：
   - `DecisionPolicy`（`wb_sim::ai`）——最大重写收益；
   - `PathPlanner`（`wb_api::path`，`wb_path::queue` 实现）——配合流场/分区重写；
   - `WeatherModel`（`wb_sim::wx`，复用 `WeatherSink`/`HazardSink`）；
   - `FaunaModel`（`wb_sim::fauna`，复用 `FaunaHabitat`；`EcologyModel` 与 `StorySelector` 作为 V1b 低成本追加）。
2. **`ModuleManifest` 落地**：报告字段（V0 已有）+ 读档/回放校验（不符即拒）；**R0 v0.4 候选** 1 条：`V04-LS-01`「存档 meta/检查点记录模块清单指纹（新哈希角色 `module_hash`）；当前逻辑模块不改变 `world_hash` 计算」——只登记候选，随 v0.4 统一发布，不在 V1 中间改 R0。
3. **`wb_headless ab` 对比命令** + 3 个 golden 场景（`v0_slice` 1000 tick、`year10` 4000 tick、`path_stress`），T0/T1/T2 判据进 CI 的夜间阶段（不阻塞提交级）。
4. **替换演练制度化**：把 HB-025 的「替换演练」从表现层/存储层扩到逻辑层——每里程碑至少 1 个逻辑槽位替换演练记录（`synthesis/qa/`），首个 = 神力 handler（V0）与 AI 决策（V1）。
5. **纪律**：每个端口一个 README（合同十条 + 状态/哈希口径 + 预算 + 替换步骤）；替代实现默认 `cfg(test)` 或 feature；实验开关用完即删。

### 9.3 V2 门控（明确延后/驳回）

| 方向 | 结论 | 理由/重访条件 |
|---|---|---|
| 运行期同存档热切换（LS-L4） | **驳回** | 破坏 `world_hash` 连续性、回放等式、P2 锁步准入；需求由 I-06 检查点分叉满足 |
| 动态库加载第三方逻辑（`abi_stable`/`hot-lib-reloader`） | **延后 V2 门控** | 引入 `unsafe`/ABI 治理/签名/布局/状态迁移；重访条件：出现「闭源/独立分发逻辑模块」真实需求且通过安全与确定性评审 |
| WASM 逻辑沙箱（Extism/wasmi） | **延后（与 I-01 C-lite / I-09 C 同门控）** | 需新裁决；已有 `script-bench` 证据与五条硬约束，不在此重开 |
| Mod 提供代码模块 | **驳回** | 违背 NFR-40 数据 overlay 安全边界与 R0 `wb_mod` 分层 |
| 经济/政治/生命/生成管线/调度端口 | **延后 V2** | 状态与 `world_hash`/存档段/金值耦合；无具体重写需求；C 类只走源码级 LS-L1 |
| 跨构建/跨平台模块等价（DetL2） | **仅登记** | DetL2 属发布级事项；A/B 只承诺同构建 T0 |
| `wb_data` 内容字段 `handler` 选择 Rust 实现 | **V1 可选（低优先）** | 需 `wb_data::PowerDef` 增字段（I-03 schema 变更）+ `wb_data::power` 校验；收益是「新增神力=数据+一行注册」，可作为 V1-P14「新增神力」演练的一种形态 |

### 9.4 落地任务草案（供后续派发，LS-T01…LS-T08）

| 任务 | 内容 | 落点 | 依赖 | 验收 | 阶段 |
|---|---|---|---|---|---|
| LS-T01 | `PowerRegistry::replace_handler`/`with_handlers` + 单测（替换/越界/旧 handler 归还/占位语义） | `wb_sim/src/powers/registry.rs` | 无 | 单测 + 现有 powers 测试全绿 | V0 |
| LS-T02 | `SimSystem::impl_id/impl_version` + `SimSession::{module_manifest, replace_system}` + `ports.rs` 文档与测试 | `wb_sim/src/session/{systems,host,ports}.rs` | LS-T01 无 | 单测：替换后 `system_names`/`module_manifest`/`system_as` 语义断言；`--dual` 仍过 | V0 |
| LS-T03 | `wb_headless scenario --module slot=impl`（测试驱动）+ 报告 `module_manifest`/`module_fingerprint` | `wb_headless/src/{cli,report,runner,real_driver}.rs` | LS-T02 | 场景 JSON 含清单；默认 builtin 不变 | V0 |
| LS-T04 | 替换演练样例 1：神力 handler（Mock/替代）+ T0/T1 两档测试 + `synthesis/qa/logic-swap-drill-power.md` | `wb_sim/tests/`、`synthesis/qa/` | LS-T01/T03 | 替换后同场景跑通；T0 等价样例逐字节一致；T1 样例差异被报告 | V0 |
| LS-T05 | 端口 1：`DecisionPolicy` + `UtilityRulePolicy` 默认实现（行为零变化）+ Mutant×3 | `wb_sim/src/ai/` | LS-T02 | T0 与内置逐字节一致；Mutant 被 T0/T1 抓出 | V1 |
| LS-T06 | 端口 2：`PathPlanner`（`wb_api::path` + `wb_path` 实现）+ 端口 3：`WeatherModel`（复用 sink） | `wb_api/src/path.rs`、`wb_path/src/queue.rs`、`wb_sim/src/wx/` | LS-T02 | T0 等价；`path_ms_p95 ≤1.0`；`4U/4P` 子预算不退化 | V1 |
| LS-T07 | 端口 4：`FaunaModel`（+ 可选 `StorySelector`）+ `encode_state` 明确化 | `wb_sim/src/fauna/`、`wb_sim/src/story/` | LS-T02 | T0 等价；生态尖峰不恶化（登记基线） | V1 |
| LS-T08 | `wb_headless ab` 对比器 + 3 golden 场景 + `ModuleManifest` 读档校验（不符即拒）+ R0 v0.4 候选登记 `V04-LS-01` | `wb_headless/`、`wb_sim/src/session/save.rs`、R0 候选节 | LS-T05..T07 | `ab` 输出三档 verdict；篡改清单读档返回 `ModuleMismatch` | V1 |

---

## 10. 开放问题与辩论题（Q-12-01…Q-12-10）

- **Q-12-01 端口范围**：首批 4 端口（AI/寻路/天气/动物）是否过多？「故事筛选」是否应替换掉「动物生态」（因只读纯函数成本最低、风险最小）？——待辩论。
- **Q-12-02 V0 时机**：V0 目前「尚不可玩」（`SHARED_CONTEXT.md:193`），LS-T01/T02 是否应等 V0 垂直切片收口后与 V1 一起做，还是作为「低风险小改」立即插队？[倾向：T01/T02 可并入现有修复波次，T03/T04 留 V0b]
- **Q-12-03 清单指纹的位置**：`module_manifest` 只进报告（V0/V1），还是进存档 meta/检查点（R0 v0.4 新哈希角色 `module_hash`）？若进，是否参与 `world_hash`（倾向：**不参与**，仅作读档/回放前置校验，避免把实现身份混入世界事实哈希）。
- **Q-12-04 `world_hash` 是否包含 `impl_id`**：若不包含（现状），等价替换过 T0；若包含，所有替换都会改哈希。倾向不含；用报告/清单校验实现身份。
- **Q-12-05 生态端口归属**：`wb_world::ecol` 的步进（`step_ecology`）端口放 `wb_api`（跨 crate 纯类型）还是 `wb_world`（`wb_sim` 依赖 `wb_world` 可用）？`FaunaModel` 在 `wb_sim` 内即可，但 `EcologyModel` 涉及 `wb_world`，需一次分层裁决。
- **Q-12-06 每 tick 虚调用的实测阈值**：`STG-4U`/`STG-4P` 子预算下，`Box<dyn DecisionPolicy>` 批量调用相对函数直调的开销是否可忽略？需 `wb_headless bench` 对照（本报告未实测，[待验证]）。
- **Q-12-07 替代实现进入发布包的条件**：默认 feature 只含 builtin；被采纳的替代实现是「替换 builtin 源码」还是「并存并由配置选」？（倾向：替换；并存仅限 feature/测试）。
- **Q-12-08 读档语义**：模块清单不符时是「拒绝读档」还是「回退内置并警告」？（倾向：拒绝；除非存档带 `module_compat=permissive` 标记且用户显式确认——需产品裁决）。
- **Q-12-09 与 I-08 实验档的关系**：A/B 的阈值声明是否直接复用 I-08 P1 `LabProfile`（独立命名空间/闭集参数/结果导出），避免造第二套对照运行器？
- **Q-12-10 命名**：对外文档用「Logic Swap / 逻辑模块替换」，代码/类型用 `ModuleSlot`/`ModuleManifest`/`ModuleFactory`（`wb_api::module`）；「槽位」是否易与 ECS 的 system slot 混淆，是否改叫「逻辑端口（LogicPort）」？

---

## 11. 来源清单

### 11.1 成功抓取的网页（24 条；均为 2026-12-21 经 WebFetch 抓取）

| # | 标题 | URL | 用在哪 |
|---|---|---|---|
| W01 | Bevy `Plugin` trait 文档 | https://docs.rs/bevy/latest/bevy/app/trait.Plugin.html | §2.1、§2.2 |
| W02 | Bevy Quick Start：Plugins | https://bevy.org/learn/quick-start/getting-started/plugins/ | §2.1、§2.2 |
| W03 | Unity Entities：Systems and system groups | https://docs.unity3d.com/Packages/com.unity.entities@1.3/manual/concepts-systems.html | §2.1、§2.2 |
| W04 | Factorio Lua API（data/settings/runtime 三阶段） | https://lua-api.factorio.com/latest/ | §2.1、§2.2 |
| W05 | Factorio Wiki：Modding | https://wiki.factorio.com/Modding | §2.1 |
| W06 | Factorio Wiki：Desynchronization | https://wiki.factorio.com/Desynchronization | §2.1、§1.3 |
| W07 | Harmony 文档 | https://harmony.pardeike.net/ | §2.1 |
| W08 | Harmony GitHub README | https://github.com/pardeike/Harmony | §2.1 |
| W09 | DFHack 文档首页 | https://docs.dfhack.org/en/stable/ | §2.1 |
| W10 | Extism 概览 | https://extism.org/docs/overview | §2.1、§9.3 |
| W11 | hot-lib-reloader-rs | https://github.com/rksm/hot-lib-reloader-rs | §2.1、§2.2 |
| W12 | abi_stable 文档 | https://docs.rs/abi_stable/latest/abi_stable/ | §2.1、§2.2 |
| W13 | FoundationDB：Simulation and Testing | https://apple.github.io/foundationdb/testing.html | §2.1、§2.3 |
| W14 | TigerBeetle VOPR | https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/vopr.md | §2.1、§2.3 |
| W15 | Antithesis：Deterministic Simulation Testing | https://antithesis.com/resources/deterministic_simulation_testing/ | §2.1、§2.3 |
| W16 | Marc Brooker：Building Correct Systems Software（2026-11-30，12-04 更新） | https://brooker.co.za/blog/2026/11/30/correctness.html | §2.1、§2.3、§6.5 |
| W17 | Marc Brooker：Invariants: A Better Debugger?（2023-07-28） | https://brooker.co.za/blog/2023/07/28/ds-testing.html | §2.1、§2.3 |
| W18 | Marc Brooker：Simple Simulations for System Builders（2022-04-11） | https://brooker.co.za/blog/2022/04/11/simulation.html | §2.1 |
| W19 | Wikipedia：Differential testing | https://en.wikipedia.org/wiki/Differential_testing | §2.1、§2.3 |
| W20 | Martin Fowler：BranchByAbstraction | https://martinfowler.com/bliki/BranchByAbstraction.html | §2.1、§9.2 |
| W21 | Martin Fowler：ParallelChange | https://martinfowler.com/bliki/ParallelChange.html | §2.1、§4.3 |
| W22 | Martin Fowler：StranglerFigApplication | https://martinfowler.com/bliki/StranglerFigApplication.html | §2.1 |
| W23 | Martin Fowler（Pete Hodgson）：Feature Toggles | https://martinfowler.com/articles/feature-toggles.html | §2.1、§2.2 |
| W24 | Marc Brooker 博客索引（用于核对文章日期与列表） | https://brooker.co.za/blog/ | §11 |

### 11.2 尝试但未取得原文的页面（诚实记录，不引用其未核实内容）

| URL | 结果 | 处置 |
|---|---|---|
| https://rimworldwiki.com/wiki/Modding | HTTP 400（上游拒绝） | RimWorld 只引用 Harmony 官方 README/文档（W07/W08）；XML 补丁与 C# 程序集机制的细节标 `[待验证]`，未写入结论 |
| https://rimworldwiki.com/wiki/XML_PatchOperations | HTTP 404 | 同上 |
| https://worldbox.fandom.com/wiki/Modding | HTTP 402 | WorldBox 本体 Mod 形态只引用本地调研 `reports/34-worldbox-multiplayer/SUMMARY.md`、`reports/32-worldbox-mcp/SUMMARY.md`（标 `[自述]`） |
| https://dwarffortresswiki.org/index.php/Modding | HTTP 429 | DF 只引用 DFHack 官方文档（W09） |
| https://docs.godotengine.org/en/stable/development/cpp/custom_modules_in_cpp.html 等 Godot 页面 | HTTP 404（路径变更） | 未使用 Godot 结论；「引擎模块 vs GDExtension」不写入报告 |
| https://wiki.openttd.org/en/Development/Scripting | HTTP 404 | 未使用 OpenTTD 结论 |
| https://martinfowler.com/bliki/ParallelRun.html | HTTP 404 | 以 W23 Feature Toggles（实验开关/A-B 分桶）与 W20/W21 的「并行对比」表述替代，不改写为 ParallelRun 原文结论 |
| https://antithesis.com/blog/deterministic_simulation_testing/ | HTTP 404 | 改用 W15 资源页 |

### 11.3 本地锚点索引（文档/代码）

- R0：`synthesis/blueprint/CONTRACTS-R0.md:465-524`（CRATE-01..14 与关键边）、`:643-691`（STG/PATH/ENV/DEG）、`:1036-1057`（D44 候选）。
- 需求与分层：`GAME_DEV_REQUIREMENTS.md:861-864`（NFR-05..08）、`:896`（NFR-40）、`:905-912`（ARCH）；`ARCHITECTURE_LAYERING_GUIDELINES.md:35-50, 62-65, 80-93, 128-134`。
- 裁决：`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`、`I-03-content-api-system/verdict.md`、`I-05-living-world-director/verdict.md`、`I-06-world-time-machine/verdict.md`、`I-08-evolution-lab/verdict.md`、`I-09-arena-programming/verdict.md`。
- 上下文：`SHARED_CONTEXT.md:101-110`（M-08）、`:170-176`（M-14）、`:184-196`（§17，2026-12-21）；`V1_SCOPE_PLAN.md:68`（V1-P14）；`V0_ACCEPTANCE_CHECKLIST.md:373`（B-08 12 端口）。
- 游戏代码：见文首「游戏代码锚点」清单（`wb_sim/src/session/{systems,tick,host,ports}.rs`、`wb_api/src/{session,power,path}.rs`、`wb_sim/src/powers/registry.rs`、`wb_sim/src/fauna/system.rs`、`wb_sim/src/wx/{weather,hazard}.rs`、`wb_world/src/ecol/mod.rs`、`wb_save/src/replay.rs`、`wb_headless/src/{cli,report}.rs`、`wb_mod/src/*`、`wb_narrative/src/provider.rs`）。
- 本地调研：`reports/34-worldbox-multiplayer/SUMMARY.md:4-5,29`、`reports/32-worldbox-mcp/SUMMARY.md:29`。

---

> **下一步（供辩论/裁决）**：请正反双方围绕 §10 的 Q-12-01…Q-12-10 交锋，重点：① V0 3 个低侵入改动是否值得立即插队（vs 等 V1）；② 首批端口是 4 个还是 2 个（AI+寻路）；③ `ModuleManifest` 是否进存档/是否进 `world_hash`；④ 「替换实现」的发布策略（替换内置 vs feature 并存）。本报告不含任何 R0 改动；所有 `[估算]`/`[待验证]` 均待实验/原型（`experiment.md`）与原型数据补齐。
