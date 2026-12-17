# I-01 议题辩论记录：可编程生物行为 API、可选沙箱脚本层与编程竞技场

> - 议题：I-01（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-17｜主持与裁判：I-01 辩论主持子进程（中立）
> - 主要依据：`synthesis/ideas/I-01-scriptable-creature-api/exploration.md`（约 1.8 万汉字，下称“探索报告”，引用写作 `探索 §x.y`）与 `exploration-SUMMARY.md`；`synthesis/CONFLICT_ADJUDICATION.md`（C-04 五条硬约束、A-01…A-03、DR-01…DR-08）；`synthesis/blueprint/SHARED_CONTEXT.md`；`synthesis/blueprint/research-multiplayer-mod-llm.md`（§3 Mod 架构）；`synthesis/blueprint/research-content-creature-rules.md`（§3 规则 DSL、§7 性能）；`synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（§0、§1.2–§1.3、§3.2、§3.6、§5.1）；`synthesis/themes/06-agent-ai-jobs.md`（K7、S6、避坑清单）；`synthesis/themes/13-data-driven-modding-reverse.md`（C5/C6/C12/C15/C16）；`synthesis/blueprint/prototype-results.md`；`synthesis/blueprint/INBOX.md`（theme-04/theme-06/proto-sim-core 条目）。
> - 口径：只使用有来源锚点的论据；推断标 `[推断]`、归纳标 `[归纳]`、设计建议标 `[设计]`、待核验标 `[待验证]`；外部网页均以探索报告 §9 的 2026-12-17 抓取快照为准（`web_refs/idea-01/`）。
> - 立场安排：正反两方均为“最强论据”陈述，不代表裁判结论；裁判结论见 §6。

---

## 0. 裁判速览

1. **推荐路线**：**现在采纳“B（数据 DSL + Mod 数据覆盖）+ 类型/文档级端口预留”**；**C-lite 不进入主线、不设为承诺**，仅作为“触发条件命中后的 1–2 人周离线原型”（`wb_script` 独立 crate、默认关闭）；**D（编程竞技场）严格后置**，由玩法需求验证单独触发。
2. **最强正方论据**：数据 DSL 有明确表达力天花板（跨刻记忆、Mod 改写决策、玩家 AI 对抗），编程对抗品类有成熟骨架与先例，且《新世界盒》的“只读视图 + 意图 + 刻末裁决 + 确定性随机 + 回放”与这类骨架同构。
3. **最强反方论据**：C-04 五条硬约束已把脚本压到“决策边界的四类扩展”，能力上限与数据 DSL 高度重叠；而 4 ms 默认预算已被 CA（1024² 动态期 1.79 ms，约占 45%，`prototype-results.md:20`）与规则求值（估算 0.35–0.7 ms、P99 ≤1.5 ms，`research-content-creature-rules.md` §7.2）大幅占用；确定性、API 稳定性、沙箱治理与调试的长尾成本远高于“1–2 人周原型”。
4. **核心冲突已识别**：探索报告 §3.2/§4.4 的实体级 `think` 钩子（“替代内置效用评分”）与 `on_spawn/on_cycle` 外延**超出 C-04 四类扩展**；C-04 是主进程冻结约束，I-01 不得自行放宽。裁判认定：若做 C-lite，范围必须收窄到“C-04 四类 + 决策边界调用”，不得承诺“整实体替换 think”（留给 D 独立模式）。
5. **预算口径裁决**：探索报告 §5.3 的“0.2–0.4 ms / 4 ms”应表述为**硬上限**；运行起点取探索报告与 theme-04 INBOX 的交集 **0.1–0.2 ms**，且仅在启用脚本时计入；关闭时预算为零。
6. **给主进程的建议裁决**：I-01 登记状态改为 `deferred`（其中“B + 边界约束”部分可标 `adopted`）；不拒绝、不承诺 C/D；把 §6.2 的 12 条硬约束写入蓝图，暂不写任何运行时实现。

---

## 1. 议题重述与范围

### 1.1 原始设想

I-01 在 `synthesis/ideas/IDEAS_REGISTRY.md:5` 的登记包含三层：① 为生物/聚落/国家提供脚本化行为接口（数据 DSL + 沙箱脚本 + 可选可视化）；② 允许玩家/Mod 编写 AI；③ 进而做“算法对抗”式玩法（参考 Screeps、Robocode、Gladiabots、WarriorJS、Halite 等）。登记同时写明风险（API 设计复杂度、沙箱安全、性能与确定性、调试门槛）与关联蓝图章节（02、05、20、23）。

### 1.2 在《新世界盒》语境下拆成三个可分别裁决的子问题

由于三层的成本、风险与收益量级完全不同，本辩论把它们拆开裁决，避免“一揽子采纳/一揽子否决”：

- **Q1（数据层）**：把现有 RON 规则层（`05` 关系表 + `when`、效用评分、小 FSM、神话状态表；`research-content-creature-rules.md` §3 的 `RuleDef/Effect` 闭集 DSL）做扎实，并加入校验、模板/标签展开、Mod 数据覆盖——**这属于“内置数据 DSL”，本议题记为方案 B**。
- **Q2（脚本层）**：是否引入可选的沙箱脚本运行时（`wb_script`，opt-in，只读 `WorldView` + 输出 `Intent`/`Proposal`，不进每 tick 核心循环）——记为方案 C-lite。
- **Q3（竞技场）**：是否做独立于主世界的“无上帝编程对抗”模式（WASM ABI + 无头对局 + ELO/幽灵回放 + ModHub 治理）——记为方案 D。

裁判在 §6 给出的建议是：**Q1 广告采纳（B 现在做）；Q2 暂不承诺、只保留条件性离线原型；Q3 后置**。

### 1.3 议题边界与不在本辩论范围的事项

- 本辩论**不讨论**脚本直接写世界、`set_hp()` 式写 API、tick 内 LLM/网络/墙钟/文件系统、把 `node:vm`/裸 Lua/运行时 C# 编译或反射补丁当作安全边界、把全部 2000+ 具名个体交给脚本、首版做节点图编辑器/可视化编程 IDE（这些在探索报告 §6“WON'T”清单中已被明确排除，正反双方均无异议）。
- **LLM 每 tick 个体决策**不在本议题范围：`06-agent-ai-jobs.md` K7 已裁决“每 tick 个体循环绝不调 LLM”，LLM 只做低频、决策边界处的提案源；“LLM 离线生成脚本/规则再校验”作为可选工具链放在 Q2 的远端子项中讨论（探索 §4.5 第 5 条）。
- **可视化节点图**（Gladiabots 式）只作为 Q2/Q3 的可能前端形态被提及，不作为独立争议点。

### 1.4 已冻结的硬约束（C-04）与关键前提

主进程在 `CONFLICT_ADJUDICATION.md` §C 冻结的 C-04（`SHARED_CONTEXT.md` §7 同文）是本次辩论的裁判基准，摘录如下：

1. 脚本**只扩展四类**——考虑项/条件纯函数（只读 `AgentFacts`/事件）、权重/效用曲线（数据）、`Effect`/任务完成回调（宿主事务内、可按 source 回滚）、自定义工作/事件/节点元数据（注册到宿主类型表 + schema 校验）；
2. **每 tick 核心循环不调脚本**，脚本只在决策边界/事件/任务完成被调用；
3. 不得直接改世界或持有实体引用；
4. 宿主提供只读快照、派生 RNG `derive_seed(entity, feature, time_bucket)`、限时/限调用沙箱、错误告警与降级；
5. 脚本 VM（Rhai/Lua/WASM）**蓝图阶段只做离线评估不承诺**。LLM 同理。

此外还有三条前提贯穿全文：

- **性能基线**：默认档 1024²、2,000 具名个体 + 20,000 抽象乡民，单步 P95 ≤ 4 ms，阶段预算为 environment 0.30 / perception 1.00 / planning 0.80 / adjudicate 0.25 / commit 0.60 / cycles 0.40 ms 等（`13-性能工程与基准.md:50-60`；`research-sim-ai-pathfinding-perf.md` §5.1 增补内容档与规则求值指标）；原型实测 1024² 全量 CA 动态期 1.79 ms/tick、2048² 7.74 ms/tick（`prototype-results.md:20,25`）。
- **确定性口径**：基线为“同构建 × 同平台 × 同线程数 × 同数据哈希逐字节一致”，M13 可选升级到“裁决链路全整数/定点”（`research-sim-ai-pathfinding-perf.md` §0 确定性口径行；`02-技术栈与架构.md:187-194` 六条）。
- **原则**：SHARED_CONTEXT §0“合理最优：优先保证整体架构、核心循环、可玩闭环、性能基线……不为小部件牺牲整体”；`ideas/README.md:13`“不为‘新奇’而采纳”。

---

## 2. 正方陈述：采纳“内置数据 DSL + 可选沙箱脚本层 + 可选编程竞技场”

**正方立场**：三层一起接受，分步落地——**B 现在做，C-lite 作为核心稳定后的可选扩展原型，D 作为需求验证后的独立模式**。理由如下。

### P1 数据 DSL 存在真实表达力天花板，脚本补的是“跨刻任意策略”而非“替代效用 AI”

- 探索报告 §4.2 的能力对照表给出的结论是：现有 RON 规则层已覆盖感知/需求/关系/追赶/逃离/捕猎/避雨（`05:143-206`、`05:208-247`）与神话生物固定状态机（`05:310-419`），但**个体跨刻记忆、记仇、计划、欺骗、学习**（现有仅 Belief TTL/置信度）、**Mod 对特定物种/英雄决策的改写**、**玩家编写的 AI 对抗**三项确实缺位。
- `research-content-creature-rules.md` §3.1–3.6 证明规则 DSL 是**闭集**：`cond`/`effect` 均为预定义变体组合（“全部为闭合变体组合，不含任意脚本”，§3.4 末），24 条示例规则覆盖捕食、战斗克制、疾病传播、驯化、共生/寄生、神话、天气、领地、元素反应、文化传播；编译后可求值规则约 16,000–33,000 条（§3.5）。闭集的代价是：出现新行为维度时仍需改 Rust 执行层——该报告自引 CDDA 教训“数据只驱动了目标选择，`mon::plan/move` 里仍是硬编码”（§3.1 三层边界第 3 条）。脚本的不可替代价值正是：**在不改引擎的前提下，为少量关键个体/Mod 表达跨刻状态机与任意策略**。
- `06-agent-ai-jobs.md` S6 已经把“脚本只提供四类扩展”写成硬约定，并给出“每 tick 核心循环不调脚本”的边界；这说明脚本层即便被压缩到 C-04 范围内，依然是数据层之外的一种合法扩展形态（考虑项/条件纯函数可以编码“记仇/谈判”这类跨刻逻辑）。
- 探索报告 §3.1 的结论：I-01 落为脚本层的价值不是替代效用 AI，而是提供现有 RON 难表达的三类东西——① 跨刻自定义记忆与策略（“会记仇、会伪装、会谈判”的派系领袖）；② Mod 作者对特定生物决策的改写/叠加；③ 外部竞技 bot 的统一入口。

### P2 可拓展性与 UGC：Mod 生态从“改数据”升级到“改行为”，并与 23 章钩子体系天然衔接

- `research-multiplayer-mod-llm.md` §3.1 已规划 Mod 架构的四条铁律（数据 Mod 不含代码、脚本只能提议不能写入、实例只存 ID 不存引用、加载顺序与哈希确定），并列出 §3.4 的 H01–H19 订阅点与“有序处理器 + fuel 预算 + `CommandOutbox`”的钩子分发伪代码；§3.6.2 内建扩展点清单明确包含“只读世界视图（P0–P1）”“钩子注册表（P1）”“事实事件流（P1）”。也就是说，**Mod 生态的基础设施（清单/依赖/事务启用/哈希/信任分级/沙箱清单）本来就在蓝图规划内**，I-01 的脚本层只是在其上增加一种“可执行扩展”的载体（探索 §4.6 冲突消解表逐项对应）。
- 先例侧：`31-neomodloader` 显示 WorldBox 社区在“闭源宿主 + 反射/运行时编译”的极端条件下仍维持了活跃 Mod 生态（`ModEnablePlan.cs:5-20`、`ModDownloadService.cs:204-226` 新下载默认禁用）；`13-widelands` Add-on 两阶段钩子（`description_manager.cc:74-100`）、`14-space-station-14` 11,537 个实体原型（`EntityPrototype.cs:140-157`）、`16-veloren` WASM component 插件（`common/state/src/plugin/module.rs:33-41`）都说明“数据 + 受控钩子”是内容驱动游戏的长尾来源。`theme 13` C15 更把“内建扩展面：命令 + 只读视图 + 事实流 + 能力自省”列为自研从 M0 就应具备的能力。
- 对《新世界盒》而言，Mod 作者能为“英雄/神话生物/派系领袖”写策略，意味着长尾剧本与变体不必全部由官方内容团队手写，这是“数百物种 × 数万条规则”内容量产压力之外的一条补充路径。

### P3 玩家创造力与“编程对抗”外延玩法有成熟先例与可迁移骨架

- 探索报告 §2 拆解了 9 个主案例 + 2 个补充（Screeps、Robocode/Tank Royale、Gladiabots、WarriorJS、Halite III、Lux AI S2、microRTS、Neural MMO 2.0、CodeCombat/Aether、CheckiO；Voyager、Mindustry 逻辑块），并归纳出 12 条规律（§2.11）。核心结论是**共同骨架已经高度收敛**：只读/受限状态视图 → 每刻（或回合）产出意图/命令 → 刻末统一裁决、下一拍生效 → 显式 `Memory`/实例状态 → 每刻硬预算（CPU ms、API 调用数、动作数、燃料、操作数）→ 超限中止/禁用 → 回放靠确定性；**无案例允许脚本直写世界**（§0 第 1–2 条）。
- 外部证据（均 2026-12-17 抓取，快照见 `web_refs/idea-01/`）：
  - Screeps Arena：1v1 快速异步 PvP、分赛季/评分；商店页自述“Other languages are supported via WebAssembly: C/C++, Rust, TypeScript, Go, C#, F#, Kotlin, Swift, D, Pascal, Zig”（`https://screeps.com/arena/`，`screeps-arena.html`）；Screeps 主站 CPU 20 ms/tick 基准、bucket 上限 10,000、单 tick 透支 ≤500（`https://docs.screeps.com/cpu-limit.html`）。
  - Robocode / Tank Royale：每回合 10,000 次 `getXXX()` 上限、异常即禁用（`https://robowiki.net/wiki/Robocode/FAQ`）；Tank Royale 改为 WebSocket 协议、四种官方 Bot API、无头 Battle Runner 与 Rumble 天梯（`https://github.com/robocode-dev/tank-royale`）。
  - Gladiabots：可视化节点图 + 幽灵异步 PvP + Elo（起始 3000、K 从 50 递减到 20、匹配近 200 幽灵 ±100 分）（`https://wiki.gladiabots.com/index.php?title=Matchmaking_rules`）。
  - Halite III：任意语言独立子进程 + 行协议，每回合 2 s 超时（`repos/idea-01/halite3/game_engine/config/NetworkingConfig.hpp:12-14`）；Lux AI S2：动作队列 + `remainingOverageTime` 透支池，Kaggle/NeurIPS 2023 竞赛（`kits/README.md`）；microRTS：`AIWithComputationBudget` 的 `TIME_BUDGET=100 ms` 与 `ITERATIONS_BUDGET=100`（`src/ai/core/AIWithComputationBudget.java:16-31`），IEEE CoG 年度竞赛；CodeCombat：530 关卡、AI League 电竞与 Aether 的“sandboxing、instrumentation、time-travel debugging”（`https://github.com/codecombat/aether` README）；CheckiO：通过后公开解法的社区学习闭环（`https://checkio.org/`）；Voyager：GPT-4 用“ever-growing skill library of executable code”在 Minecraft 中学习（arXiv:2305.16291v2）；Mindustry 逻辑块：实时循环内按块计费的单步 VM（`LogicBlock.java:45-48` 的 `ipt=1`、`maxInstructionScale=5`）。
- 对《新世界盒》的可迁移玩法（探索 §4.5）：AI 竞技场（`wb_headless arena`）、无上帝观战/脚本领主、脚本竞赛/种子挑战（复用 `12` 的回放与 `world_hash`）、AI 模组分享。正方承认这些都是**外延**，但认为它们与“每个生物都有自己的理由、可点开查一生”的主卖点互补：脚本/规则产出的 `reason code` 与 intent 列表可以进入现有的观察器与事件流，反而为“可解释 AI”提供更多可展示的“设计者意图”。

### P4 技术骨架与《新世界盒》内核同构，迁移有现成抓手

- 探索报告 §3.2 给出与蓝图八阶段（`12:29-60`）完全同构的调用约定：`host 组装只读 WorldView（按感知/权限过滤）→ 调用 guest 钩子（计量燃料/操作数与调用数）→ guest 只通过 host 导入读取视图、取随机、写日志、输出 Intent → host 校验 Intent → 合并进既有 Intent 缓冲 → 裁决阶段统一裁决；失败/非法记 reason code、投递 Fact::ScriptRejected，永不 panic、不改世界`——与 Screeps（命令刻末统一执行，`screeps-docs-game-loop.html`）、microRTS（`issueSafe`）、Lux（环境侧判定动作合法性）以及《12》“阶段 3/4 只读共享状态、只写分区 Intent 缓冲；阶段 5 串行裁决”一致。
- “意图排队 + 刻末统一裁决、下一 tick 生效”正是 Screeps `simultaneous-actions` 与 `game-loop` 文档的核心语义（`https://docs.screeps.com/game-loop.html`），与本项目 `OrderKey { tick, phase, priority, id }` 与三条不变性测试（`12:119-155`）天然对齐；`WorldView` 的感知过滤（H2，`01:36`）与 microRTS `PartiallyObservableGameState`、Lux/Neural MMO 的 per-player obs 方向完全一致（探索 §2.11 第 8 条）。
- 确定性十条（探索 §3.4）不是空谈，有运行时层面的现成工具支撑：wasmtime 51.0.1 的 `Config::consume_fuel`、`cranelift_nan_canonicalization`、`epoch_interruption`、`StoreLimitsBuilder`（`wasmtime-config.html`）；wasmi 2.0.6 的确定性解释器、燃料计量、`Config::floats(false)`、两次审计、`no_std`（`wasmi-README.md`、`wasmi-config.html`）；mlua 0.12.3 的 Luau `Lua::sandbox(true)`、`set_memory_limit`、`set_interrupt` 与 Luau 官方沙箱页（移除 `io/package/dofile/loadfile`、`os` 仅留 `clock/date/difftime/time`、`debug` 仅留 `traceback/info`）；Rhai 1.27.0 的纯 Rust 引擎、不可变 `Engine`、`set_max_operations` 等一整套上限与“不 panic/Miri”（`rhai-README.md`、`rhai-book-safety-max-operations.html`）。
- 存储与版本侧：存档新增神秘脚本分区只是 12/23 章既有段表的一条可选段；`31-neomodloader` 的 `SerializedCustomData{ModId,DataVersion,Data}`（`DataExtension.cs:18-40`）、DFHack 插件 ABI 三重校验（`PluginManager.cpp:283-300`）、Mindustry revision JSON 字段迁移（`EntityIO.java:47-80`）提供了正反两类先例，探索 §4.4 E 已给出 `script_section` 草案（`abi_version/content_hash/runtime/state_bytes` 参与 `world_hash`，缺脚本拒绝载入而不是静默降级）。

### P5 依赖倒置 + 默认关闭：对默认构建与核心性能“零影响”是可工程化的承诺

- 探索报告 §4.3/§5.1 给出 `wb_script` 独立 crate、Cargo feature 默认关闭、依赖倒置（`wb_sim` 只定义 `BehaviorHost` trait 与只读视图/输出类型，具体运行时在 `wb_script` 实现并在 `wb_app`/`wb_headless` 装配）的方案；theme-04 的 INBOX 建议进一步收紧为“`wb_script` 只依赖 `wb_core + wb_api`，经与原生 AI 相同的 `can_*` 校验与 OrderKey 裁决”（`INBOX.md` 2026-12-17T21:10 theme-04 finding）。这样即便将来换 Rhai→Luau→WASM，也不动内核与存档格式（manifest 抽象 `ScriptRuntime`）。
- 性能侧：默认档“点缀”场景（40 个英雄+神话+领袖挂脚本、`think_rate=5` 错峰、每刻实际调用 8 次）粗估 16–80 µs（按 2–10 µs/调用 `[推断]`）；预算建议 0.20–0.40 ms（整步 5–10%），脚本关闭时预算归零（探索 §5.3）；并给出明确的降级顺序：减少挂脚本实体 → 增大 `think_rate` → 降低单实体燃料 → 关闭脚本 feature（不改内核）。
- 触发频率约束：非每刻都调脚本；默认可配 `think_rate` 并哈希错峰，事件钩子只在定向事件到达时调用；“每刻脚本”只在竞技场模式开放（探索 §4.3）。按探索报告的例子，2000 具名个体中即便 2% 挂脚本（40 个），`think_rate=5` 时每刻也只有 8 个实体真正进入脚本。

### P6 与 I-02 小模型、I-03 内容 API 及 LLM 层协同，而非争夺同一位置

- **I-03**：探索 §8 第 12 条自认“若 I-03（完备内容 API）落地，manifest/校验/热重载/版本化应由 I-03 统一提供（I-01 只定义脚本专属字段）”；`IDEAS_REGISTRY.md:7` 对 I-03 的描述本身就包含“沙箱脚本钩子 + 调试工具”。正方的意思是：I-01 不是另起炉灶，而是为 I-03 提供一组已经想清楚的约束与字段。
- **I-02**：`Neural MMO 2.0` 的经验是“规则/脚本/小模型三类提供者共用同一动作空间/输出同一 Intent”（探索 §2.8 启示③，`neuralmmo-docs-api.html`：`nmmo.Agent.__call__(obs)` 供脚本化智能体使用）；若 I-02 落地，其推理与脚本输出同一 `Intent` 类型时，可以在 `WorldView`/`Intent`/预算归属上完全复用。
- **LLM 层**：Voyager 说明 LLM 可以**离线**写“可执行代码技能库”而不是每步直接决策（arXiv:2305.16291v2，探索 §2.10）；`06:170` 裁决“每 tick 个体循环绝不调 LLM”；因此“LLM 生成 Rhai/Luau/RON → 编译/校验/沙箱试跑 → 本地保存”是符合现有 LLM 定位（`06` K7、`17`）的可选工具链，绝不进入 tick。

### P7 成本可控、可分期、可退出

- 探索 §5.4 的估算：B 方案在既有里程碑内吸收；C-lite 原型约 1–2 人周（单运行时 + 钩子 + 确定性测试 + 调试面板最小版）`[推断]`；完整 D 约数周到数月，需单独立项。
- 分期与回退：B（现在）→ C-lite（核心稳定后、离线原型）→ D（验证需求后）；每一步都有“关闭 feature 即回到现状”的退出路径，且探索 §6 的 WON'T 清单与风险缓解（默认关、少量实体、双重燃料上限、按 ID 截断回退、墙钟只做熔断并记 Fact、CI 带脚本 replay）给出了工程化的防线。

### 正方让步（供交叉）

正方承认：① 脚本层不是 MVP 刚需，`01:98-113` 只把 Mod 脚本接口列为 MAY；② 若严格遵守 C-04，“整实体替换 think”的承诺必须收回，探索 §4.4 的钩子集合需收窄；③ D 的玩家需求尚无证据；④ 1–2 人周只是原型，生产化成本高于此；⑤ 默认构建零影响不等于“启用后零风险”，跨平台确定性、Lua GC/`pairs`、浮点、API 迁移都是真实长尾。

---

## 3. 反方陈述：暂不采纳（只保留最小接口，走方案 B）

**反方立场**：现在只做方案 B（数据 DSL + 校验/编辑器/Mod 数据覆盖 + 在 `wb_api` 中先把 `Observation/Intent/Event` 类型定下来），**对脚本层只保留最小接口与文档约束，不做运行时、不承诺 C-lite、不做 D**。理由如下。

### N1 确定性/回放/性能是核心资产；脚本引入的是“长尾 × 高频热路径”叠加风险

- 《02》确定性六条（`02:187-194`）与《12》的 `OrderKey`/三条不变性测试（`12:119-155`）是“同种子 → 逐字节一致”的根基；`research-sim-ai-pathfinding-perf.md` §0 还把口径收紧为“同构建 × 同平台 × 同线程数 × 同数据哈希”。而探索报告 §3.4 自己列出了脚本层必须同时满足的 10 条约束：固定步长/哈希错峰、无墙钟、受控 RNG、确定性中止（燃料/操作数而非毫秒）、固定合并顺序、无 I/O、定点化、显式状态、内容哈希+ABI 版本、带脚本 replay——每一条都是独立的长尾 bug 来源。探索 §3.3 已点名具体反例：Lua 的 `pairs` 遍历序/`math.random`/`os.clock`/GC 终结器可能破坏确定性；`mlua::sandbox()` 只对 Luau 有效，裸 Lua 5.4 默认带 `io/os/debug/load`；Rhai 的 `max_operations` **默认 0 不限**且外部 Rust 函数调用只计 1 个操作、必须另行限额；wasmtime 的 JIT+SIMD 跨平台逐位一致需额外验证，`cranelift_nan_canonicalization` 只为“entirely deterministic WebAssembly computation”提供选项而非默认事实。
- 性能侧：探索 §5.3 的“2–10 µs/调用”是 `[推断]`，且自认“关键成本可能不在解释器本身，而在视图构造与跨边界编码（尤其 WASM）以及 Lua 的分配/GC”。而实测预算已经紧张：1024² 全量 CA 动态期 1.79 ms/tick 占默认 4 ms 的 45%（`prototype-results.md:20`），2048² 7.74 ms/tick 几乎吃满大档 8 ms（`:25`）；规划阶段 0.80 ms 要同时承担效用评估与路径请求（`13:50-60`；`research-sim-ai-pathfinding-perf.md` §5.1 子预算：路径 ≤0.50 ms、效用/规则 ≤0.30 ms）；规则求值自身估算典型 0.35–0.7 ms、P99 ≤1.5 ms（`research-content-creature-rules.md` §7.2）。在这样的盘子上再切 0.2–0.4 ms 给一个解释器，是“为小部件牺牲整体”。
- 探索报告 §5.4 的“默认关闭时零影响”只对 feature 关闭成立；一旦玩家启用（Mod 推荐脚本、竞技场），`wb_headless --threads 1` 的回放与 CI 就必须全部覆盖带脚本路径，测试矩阵与基准矩阵翻倍。

### N2 C-04 五条硬约束下“脚本其实做不了什么”：能力被压到与数据 DSL 高度重叠

- C-04 只允许四类扩展（考虑项/条件纯函数、权重/效用曲线（数据）、`Effect`/任务完成回调（事务内、可回滚）、自定义工作/事件/节点元数据（注册到类型表 + schema 校验）），且“每 tick 核心循环不调脚本，脚本只在决策边界/事件/任务完成被调用”“不得直接改世界或持有实体引用”“蓝图阶段 VM 选型只做离线评估不承诺”。
- 对照 `research-content-creature-rules.md` §3：`RuleDef(on, when, then, priority, weight, cooldown, tags, source)` 本身就是“条件纯函数 + 权重数据 + Effect + 元数据注册”；§3.2 的 DSL 已内置 `Chance/Math/If/ForEach/Once/WithCooldown` 等组合子与 `GiveBelief/ApplyEffect/PushIntent` 等 Effect 枚举；`05` 的效用评分是数据化权重表。**也就是说，C-04 允许脚本做的四类事情里，三类在数据 DSL 里已有对应物，剩下一类（任意控制流的条件/考虑项函数）才是脚本的净增量**——而它又被“不进每 tick 循环”“只能产出 Intent/权重”“无世界引用”限制在一个很窄的决策边界内。
- 探索报告 §4.2 自己的结论是“就生物/神话生物/聚落行为本身，现有数据规则层 + 效用 AI + 小 FSM + 状态表已覆盖绝大部分需求；脚本层不是补全 AI 的必需品”；§4.1 也承认“不缺什么”。探索报告 §3.2 的实体级 `think` 钩子（“**替代**（而非叠加）内置效用评分时使用”）、`on_spawn`、“`on_cycle` 派系提案”已越过 C-04 的四类扩展与“核心循环不调脚本”的边界——**若遵守 C-04，探索报告的卖点（会记仇会谈判的领袖、整实体改写）无法全额交付；若不遵守 C-04，就是架构级放宽，必须由主进程重裁，而不是在 I-01 里偷偷落地**。反方认为这正是“蓝图阶段不做、只做离线评估”的最好理由：在约束还没对齐前，任何原型都会在“合规但无用”与“有用但越界”之间摇摆。
- `research-content-creature-rules.md` §7 的反例也说明：即便纯数据规则，在 2,500 个 LOD2+ 实体、M=30,000 规则时“朴素做法”就要 15–35 ms/tick（§7.2 表首行）；优化后才 0.35–0.7 ms。规则引擎本身的预算已经不宽裕，复杂度更高的通用脚本解释器只会更难证明“值这个钱”。
- `06-agent-ai-jobs.md` S6 的表述也印证这一点：“脚本只提供四类扩展……脚本失败按 `None`/默认权重降级”。S6 的工作量估算只有“接口定义 2 人日（依赖 M1/M5 定稿）”，说明主进程体系里对脚本的期待本来就是“接口约定”，而非运行时实现。

### N3 API 稳定性与版本迁移成本：脚本 ABI 是永久负债

- 探索 §5.4 承认：每次不兼容变更必须升主版本并提供迁移/拒绝策略；`research-multiplayer-mod-llm.md` §3.5.1 的四层版本（协议 `proto` / 宿主内容脚本 API `api_version` / 内容 schema `data_schema` / Mod 存档 `save_schema`）与 `theme 13` C12 的四层兼容要求同样适用于脚本；`31-neomodloader` 的教训是“已加载 Mod 无法卸载”（`InstalledMod.cs:80-84`）、闭源宿主靠反射做 ABI 一更新即碎（`NeoModLoader.csproj:73-75`、`ModCompileLoadService.cs:1051-1071`）；DFHack 的 `PluginManager.cpp:283-300` 显示 ABI 不一致只能整包拒绝。
- 数据 schema 变更的代价是“加载期报错 + `validate()` 定位（`mod_id, file, path, 期望/实际`）”；脚本 API 变更的代价是“所有已发布脚本失效（或静默跑错）”。`research-sim-ai-pathfinding-perf.md` §3.6 正在把 `Species/Relations/When` 扩展为模板+标签展开，`research-multiplayer-mod-llm.md` §3.2.2 的 `ModManifest` 还在成形——**核心 schema 在 M0–M4 会高频变动**，此时冻结一个面向第三方的 `WorldView/Intent` 脚本 ABI，等于把内部重构变成对外破坏性变更。`16-veloren` 的作者结论是“早期用数据 + 事件脚本即可，WASM 等核心 API 稳定后再上”（`research-multiplayer-mod-llm.md` §3.3.1），`theme 13` C5 的适用条件同样写“P3 在核心 API 稳定后再上 WASM”。
- 更麻烦的是“回放可移植性”：探索 §4.4 E 规定脚本 `content_hash` 不符或缺失时“默认拒绝载入该存档的脚本分区”或“禁用脚本继续但标记世界为非原样”。玩家换机/一年后回档/分享存档都可能踩中；这对一个“可点开查一生”的存档向游戏是产品级摩擦。

### N4 调试、安全与治理成本被正方低估

- **安全不是只有“VM 逃逸”**：探索 §5.4 的测试矩阵已列出沙箱（越权读、死循环、递归、内存炸弹、非法 UTF-8/超长字符串、随机调用风暴、panic 于 host 回调）、存档（缺脚本/哈希不符/ABI 旧版/状态截断）、性能、确定性四类；`research-multiplayer-mod-llm.md` §3.5.3 的沙箱清单覆盖 7 类威胁；`theme 13` C16 的治理（新下载默认禁用、串行队列、信任分级、AI 内容披露、依赖版本范围）从 31 的先例看是“下载 → 显式确认 → 启用”的完整产品面。Node 官方明确“`node:vm` 不是安全机制”（`https://nodejs.org/api/vm.html`），Screeps 不得不用独立 fork + 杀进程重建上下文（`screeps-docs-architecture.html`），而探索 §2.1 已指出 fork-per-player 的延迟不适合本项目“2000 具名个体同刻”的场景；Luau 的 C++ 实现无形式化证明（探索 §5.4），Rhai 的 Rust host 回调若用 `unsafe`/FFI 需单独审查。脚本供应链 + AI 生成内容审核 + AI 披露是长期运营成本，不是一次性研发。
- **调试与黑箱**：探索 §7 的“反方最强论据①”自己写道：脚本层会稀释“每个生物都有自己的理由、可点开查一生”的核心卖点——黑箱脚本人物反而破坏可解释性。要让脚本人物可解释，就必须强制 `reason code`、把脚本 id/版本/钩子/燃料/intent 列表并入观察器、做脚本检查器页签、决策轨迹环形缓冲、单步回放、竞技场观看器（探索 §3.5 列了 5 项调试 UI）。这些与“WarriorJS 式递进教学关”“Gladiabots 式调试窗口”一样，是真实的 UI 与文档工时；而且 `research-multiplayer-mod-llm.md` §3.4 的 `Fact::ModFault` 限频日志与“每钩子点每 Mod 最多 1 条”的设计表明错误面本身就要治理。

### N5 与“合理最优/不为小部件牺牲整体”冲突，且《01》只把 Mod 脚本列为 MAY

- `SHARED_CONTEXT.md` §0：优先保证整体架构、核心循环、可玩闭环、性能基线、美术一致性；小部件不钻牛角尖。`01-需求与约束.md:98-113` 的 WON'T 清单包含“防御性编程：静默吞错”“在模拟内核里依赖渲染/UI 库”等，SHOULD 清单是音效、节气、酒馆、冒险、司法、宠物、渔获、更细地形……**“Mod 脚本接口（Lua/RON 回调）”只在 MAY 里**（`01:113`）。H1–H6（需求驱动、感知受限、决策可解释、动作表现、劳动真实、家庭）才是 MUST（`01:30-40`）。
- `ideas/README.md:13` 的原则：“不为‘新奇’而采纳；必须回答‘它让游戏更好玩/更可扩展/更好维护吗？成本上限是什么？不损害核心性能与确定性吗？’”。反方认为脚本层在 MVP 阶段对“更好玩”的贡献接近 0（默认关闭，玩家看不到），对“更可扩展”的贡献存在但需要 I-03 与 23 章先到位，对“更好维护”则是负贡献（多一套 ABI/运行时/测试/治理）。排期是零和的：把 6–9 人周投给脚本原型，就是从内容量产、玩法闭环、性能基线里拿走的 6–9 人周。

### N6 已有数据 DSL 覆盖 80% 以上需求，且是“错位竞争”的正确工具

- `research-content-creature-rules.md` 给出的规则体系（§3.1–§3.6）已用 24 条手写示例覆盖捕食(01/02/03)、移动群聚(04)、防御(05)、恐惧(06/07)、战斗克制(08/09/10/17)、疾病传播(11/12/16/24)、驯化(13)、共生/寄生(14/15)、神话(07/18/19)、天气/地形(10/12/17/20/21)、领地(22)、元素反应(09/23)、文化传播(24)，并给出“1,000 条手写 → 16,000–33,000 条编译后规则”的量产路径（§3.5）与三组测试自动骨架、未读字段审计等加载期门禁（§3.6）；`research-sim-ai-pathfinding-perf.md` §3.6 给出“模板/继承 + 标签 + 片段组合 + 某物种行为模板”的 RON 示例与校验门；`05` 的效用评分 + 小 FSM + 神话状态转换表；`06` K1–K6 的效用/考虑式/工作分配裁决。**对“行为多样性”这个目标，数据 DSL 是当前唯一经验证、可校验、可热重载、确定性天然、性能可预算的方案。**
- 探索 §4.2 的能力表里，标“是（需要脚本层）”的三项中，“Mod 对某物种/英雄的决策改写”其实可以先用“数据覆盖 + 条件/权重扩展 + 注册新 `WorkGiverKind/NodeKind` 枚举（S5）+ 预训练/预编排的有限状态表”覆盖大部分场景；“个体跨刻记忆”在 `research-sim-ai-pathfinding-perf.md` §3.3 已有 `Memory` 环（短期 8 + 长期 8 + TTL）与 `BeliefStore`，泛化为“记忆驱动的考虑项”仍可走数据+枚举路线；只有“玩家编写 AI 对抗”是数据 DSL 真正做不到的，而它属于 Q3（D），不属于主世界。
- 反方同意“规则 DSL 不是万能”：`research-content-creature-rules.md` §3.1 也说“新行为维度出现时不要假定只改 JSON”，需要改 Rust 枚举/执行器。但这属于“引擎扩展”，应当按 S5 的方式（稳定枚举 + 别名 + 加载期校验 + 覆盖率体检）由官方按需推进，而不是先引入一个通用解释器来给未知需求兜底。

### N7 反面案例与先例衰减：热路径/字符串契约/运行时编译/沙箱/弃更的教训密集

- **Porcupine（10-project-porcupine / 11-porcupine-fork）**：作者自警仓储类家具在大量家具下 Lua 回调开销过大（`Assets/StreamingAssets/LUA/Furniture.lua:166-172`，`research-multiplayer-mod-llm.md` §3.3.1 与 `theme 13` C5）；XML 里以字符串 `functionName` 指函数、缺函数时运行时才报错/返回 null（`04-architecture-paradigms.md` D13/坑 17；`research-content-creature-rules.md` E-56）；MoonSharp 自动映射 + Mono.CSharp 运行时编译（无 ABI、无沙箱）；`Parameter.ToJson` 只写首个子键导致多参数家具丢失（`Parameter.cs:242-255`）。这是“把行为塞进脚本 VM + 字符串契约”的完整反面样本。
- **NML（31-neomodloader）**：Roslyn 运行时编译 + Harmony + publicized 私有成员让闭源宿主可扩，但把宿主内部实现当 ABI、宿主每次更新必重建引用，且无法卸载已加载 Mod（`InstalledMod.cs:80-84`）；`theme 04` 坑 17 明确把“运行时编译 Mod 代码/反射私有成员无 ABI、无沙箱”列为禁抄路线。探索 §5.1 据此建议脚本层应优先“预编译产物 + 加载校验”，不在启动时现场编译重型代码。
- **其他先例的边界**：`node:vm` 非安全边界（Node 官方）；Screeps 的 `vm.runInContext` 超时无法优雅结束就杀 fork 重建（`screeps-docs-architecture.html`）；WarriorJS 的 `vm` `timeout: 3000` 只包住加载与对象构造，**每回合 `playTurn` 调用本身没有单独超时**（`libs/core/src/loadPlayer.ts:10-72`，探索 §2.4）；Halite 的 2000 ms 墙钟超时意味着对局并非严格可重放（探索 §2.5）；Robocode 1.10.1 因 Java 24 移除 SecurityManager 而重构安全层（`robocode-readme.html`）；microRTS 于 2025-08-11 因社区使用不足弃更（`microrts-readme.md`）；Neural MMO 官方文档停在 2.0（`neuralmmo-docs-landing.html`，2026-12-17 `Metta-AI/metta` 404）。这些说明：**编程对抗品类的用户规模与持续维护都脆弱**，其成功（Screeps Arena/Halite/Lux）高度依赖竞赛运营与平台投入，不能直接外推到上帝沙盒玩家（探索 §7 反方④）。
- **Mindustry 逻辑块的正反两面**：它证明了实时模拟内可以嵌入单步 VM，但代价是极度受限——`instructionsPerTick=1`、上限 40、`maxInstructionScale=5`（`LogicBlock.java:45-48,256-263,556-571`）。这恰恰说明“在实时内核里跑脚本，就必须把脚本限制到几乎做不了复杂事情”，与 N2 的结论同向；`theme 13` C5 也把结论写成“数据定义与行为执行分离、热点不进 VM”。
- **Gladiabots 的启发与代价**：节点图对非程序员友好、可当“编译为 RON 规则或执行期树”的前端（探索 §2.3 启示①），但探索 §2.3 自己说“节点图编辑器本身是一笔不小的 UI 投入，前期不如数据规则划算”。

### N8 成本估算被低估：1–2 人周只是原型

反方依据探索 §5.4 与常见工程实践给出细化估算（均 `[推断]`，供评审上限）：

| 工作项 | 估算（人周） | 说明 |
|---|---:|---|
| 运行时选型 benchmark（Rhai vs Luau vs wasmi/wasmtime） | 0.5–1.0 | 含视图编码、死循环、内存炸弹、确定性对拍 |
| manifest / 校验 / `content_hash` / 存档分区 / 拒绝与迁移 | 1.5–2.0 | 涉及 12/23/02/27 章与 `wb_save` |
| 确定性 CI 矩阵（带脚本 replay 线程 1/8、双实例、缺脚本、越权、燃料耗尽） | 1.5–2.0 | 探索 §5.4 测试矩阵 |
| 调试面板/检查器/时间线最小版 | 1.5–2.0 | 探索 §3.5 的 5 项里取最小集 |
| 沙箱/异常/资源炸弹/panic 隔离审计 | 0.5–1.0 | host 回调 `catch_unwind`、白名单导入、上限 |
| 文档/模板/示例/教学（作者上手） | 0.5–1.0 | 无文档则无 UGC |
| **生产级 C-lite 合计（不含节点图编辑器）** | **6–9 人周** | 之后每年约 0.5–1 人周做版本迁移/支持 `[推断]` |
| D（WASM ABI + arena + 回放/观看器 + ELO/幽灵 + ModHub 治理） | 数周–数月（探索 §5.4）；`[推断]` 8–16 人周起 | 需单独立项 |

反方让步：端口预留（`wb_api` 中的 `Observation/Intent/Event` 类型、OrderKey phase 枚举留扩展位、预算常量命名）几乎零成本且有独立价值（`theme 04` 已建议 P0 先定三类型）；数据 DSL 必须继续做；若未来出现具体需求证据，C-lite 的离线原型可以再议。

---

## 4. 逐项交锋（12 项）

> 每项格式：**争议 → 正方 → 反方 → 裁判判定**。裁判判定只描述“哪方占优/最小共识/采纳门槛”，不替代 §6 的结论建议。

### 交锋 1：每 tick 热路径性能

- **正方**：默认关闭；只挂少量实体（英雄/神话/领袖/Mod 指定）；`think_rate` 哈希错峰；退出玩法绝不进入每 tick 核心循环；预算 0.2–0.4 ms/4 ms 可配；降级顺序明确（减实体 → 增 `think_rate` → 降单实体燃料 → 关 feature）。探索 §5.3 粗估点缀场景每刻 8 次调用共 16–80 µs。
- **反方**：16–80 µs 建立在“2–10 µs/调用”这一 `[推断]` 上，探索 §5.3 自认关键成本在视图构造与跨边界编码/Lua 分配 GC，未经实测不能当承诺；而原型实测 CA 已占 1.79 ms/4 ms（`prototype-results.md:20`），规则求值路径规划子预算只有 0.30 ms（`research-sim-ai-pathfinding-perf.md` §5.1），再加脚本预算是在刀尖上分蛋糕；且 C-04 明确“每 tick 核心循环不调脚本”，探索的“阶段 4b 单线程 ScriptPlanning”若每 tick 都进入调度顺序，仍是在核心管线里插入一个外部调用，与 C-04 的字面要求存在解释张力；theme-04 INBOX 给的是 0.1–0.2 ms，比探索的 0.2–0.4 ms 更保守。
- **裁判判定**：反方在“未测之前不得当承诺”上占优。最小共识：**关闭时零预算、零依赖、零阶段**；若做原型，预算取 0.1–0.2 ms 为运行起点、0.4 ms 为硬上限（探索与 theme-04 的交集），且必须由 benchmark 门禁证明 8 次/刻的调用 ≤0.1 ms 才允许进入任何主线讨论；脚本调用必须实现为“决策边界回调”，不作为每个 tick 都遍历的固定阶段（见 §6.2 第 4 条）。

### 交锋 2：确定性 / 回放

- **正方**：十条约束可工程化；`WorldView` 只给整数/定点，脚本 RNG 只能是 `hash(seed, SystemId::Script, script_id, entity_id, tick, salt)`；wasmi 可 `floats(false)`、wasmtime 可 `cranelift_nan_canonicalization`；Rhai 可整数 API；脚本作为 `OrderKey` 子阶段；`world_hash` 纳入脚本状态；`wb_headless replay` 增加“带脚本”用例（同种子跑两遍、线程 1/8、批次 1/2/5）。
- **反方**：即便十条全部落地，跨平台/跨版本/跨运行时漂移仍是长期风险：Lua 的 `pairs`、GC 终结器、浮点数学库；Rhai 浮点与 Map 遍历；wasmtime JIT+SIMD 的跨平台逐位一致需额外验证；“内容哈希不符 → 拒绝回放/拒绝读档”会伤存档可移植性；探索 §8 第 3 条自认“墙钟熔断策略（如何保证回放一致）”仍是未决产品问题。而且一旦插件脚本启用，多人房间必须各端 `content_hash` 一致（`research-multiplayer-mod-llm.md` §3.3.2 确定性契约“跨端一致”），否则拒绝——这把一个可选功能变成了联机兼容性约束。
- **裁判判定**：技术可行，但代价与边界被反方说清。最小共识：确定性目标采用 `research-sim-ai-pathfinding-perf.md` §0 的基线口径（同构建×同平台×同线程数×同数据哈希），**不承诺**跨平台逐字节一致；若做原型，必须一次性通过三条 CI 门（带脚本 replay 双跑 `world_hash` 相同、线程 1/8 一致、缺脚本/哈希不符拒绝载入）才可继续；在“墙钟熔断策略”产品裁决之前不得进入主线。总体平手偏反方。

### 交锋 3：沙箱 / 安全

- **正方**：wasmi 线性内存 + `consume_fuel` + `enforce_limits` + 两次审计 + `floats(false)`；wasmtime `consume_fuel` + `epoch_interruption` + `StoreLimitsBuilder` + NaN 规范化；Luau `sandbox(true)` + `set_memory_limit` + `set_interrupt` + 官方沙箱页的库裁剪；Rhai 无宿主 I/O、`Engine` 不可变、`max_operations`/`max_call_levels`/`max_string_size` 等一整套上限、“不 panic 保证”与 Miri。探索 §6 把 `node:vm`/`eval`/裸 Lua/未计量宿主函数列为 WON'T。安全能力层面这些工具足以承载“半可信 Mod”。
- **反方**：安全不只是 VM 逃逸。① 治理链：新下载默认禁用、显式启用、信任分级、AI 内容披露（`theme 13` C16；`31-neomodloader:ModDownloadService.cs:204-226`）——这些是运营成本；② 宿主回调面：Rhai 外部函数只计 1 个操作、必须另行限额（探索 §3.3）；Rust host 回调 panic/unwind 跨 FFI 边界需 `catch_unwind` 最后兜底；③ 探索 §5.4 自认 Luau C++ 实现无形式化证明；④ 测试矩阵（越权读、死循环、递归、内存炸弹、非法 UTF-8/超长字符串、随机调用风暴、panic 于 host 回调）每一项都要写；⑤ 回放/读档需要信任脚本来源，损坏或恶意脚本可在读档时触发（需“读档时脚本状态按不可信输入校验”）。结论：能防住，但成本应计入 C-lite 预算而不是只算解释器调用开销。
- **裁判判定**：正方在“有可行沙箱工具”上占优；反方在“安全=VM+治理+审计的总成本”上占优。最小共识：任何脚本能力都必须同时配套“下载默认禁用 + 显式启用 + 白名单导入 + 上限 + 错误即 Fact + 不 panic 宿主”；只做沙箱不做治理的方案不成立。

### 交锋 4：C-04 四类扩展 vs 探索报告的钩子集合（“脚本其实做不了什么”）

- **正方**：C-04 四类是实质扩展：考虑项/条件纯函数能写“记仇/谈判”这类跨刻逻辑；`Effect`/任务完成回调能在宿主事务内按 source 回滚；自定义工作/事件/节点元数据可注册新条件/新节点类型。`06-agent-ai-jobs.md` K1/K5/K7 的考虑式模型与“决策边界调用”是对齐的；`research-content-creature-rules.md` §3.2 的 `Math(expr)` 与条件组合子也说明“数据里也要算函数”。探索 §3.2 的 `think` 是“每 N 刻的决策边界”，不是每 tick 核心循环；`on_cycle` 提案对应 Effect/metadata 的派系级用法。
- **反方**：请逐条对照 C-04 与探索 §4.4：`BehaviorHost::think` 的注释是“**替代**（而非叠加）内置效用评分时使用”；`attach(script, entity)` 让脚本成为实体的行为主体；`on_spawn` 允许初始化状态/意图；`on_cycle` 输出派系 `Proposal`；`on_death` 更新残留影响。这与 C-04 第 1 条“只扩展四类”和第 2 条“每 tick 核心循环不调脚本，只在决策边界/事件/任务完成被调用”并不一一对应——尤其“整实体替换 think”“派系提案”超出了“考虑项/权重/Effect/元数据”。若严格按 C-04 收窄，脚本就只剩“在既有 RuleDef 的字段上算值/写条件函数”，而这类需求在规则 DSL（`RuleDef` + 条件组合子）里已有大量覆盖；为它引入一个完整 VM、ABI、状态序列化、存档分区、调试面板与沙箱治理，投入产出比很低。探索 §3.2 也自认“现有数据规则层已覆盖绝大部分需求，脚本层不是补全 AI 的必需品”。
- **裁判判定**：**这是本议题的核心冲突，反方“能力受限”判断成立**。C-04 是主进程已冻结的约束，I-01 不得自行放宽；探索报告的钩子集合是“若放宽 C-04 后的理想形态”，不能当作 C-lite 的规格。若主进程日后要保留“整实体替换”卖给脚本，那是 C-04 的修订议题，需单独裁决。按现行 C-04，C-lite 的正确定位只能是“验证四类扩展的离线原型”，而不是“主世界可编程行为层”。

### 交锋 5：API 稳定性 / 版本迁移

- **正方**：manifest 含 `abi/version/content_hash/hooks/apply_to/budget/capabilities`；脚本是“内容”不是“存档状态”，运行时状态显式导出；四层版本先例成熟（`research-multiplayer-mod-llm.md` §3.5.1、`theme 13` C12）；加载期拒绝不匹配、提供显式迁移函数、不做 `serde(default)` 式静默兼容（`06` 避坑/术语表 T47 禁令）；内容热重载沿用“只对新世界或显式应用生效”（`02` §7）。
- **反方**：每个 `WorldView` 字段、每个 `IntentKind`、每个钩子签名都是对外 ABI；游戏在 M0–M4 期间 02/05/12 的 schema、`05` 的 `When` 枚举（`research-sim-ai-pathfinding-perf.md` §3.6 正建议扩展 `Tag/SizeClass/SameGroup/HealthBelow/...`）、`Species` 继承模型（`research-content-creature-rules.md` §2）都会变；提前暴露脚本 API 等于把内部迭代成本外化。`16-veloren` 作者结论“等核心 API 稳定后再上”（`research-multiplayer-mod-llm.md` §3.3.1）、`theme 13` C5“P3 在核心 API 稳定后再上 WASM”、探索 §5.2“D 后置——不要先建平台后找需求”都指向同一时间窗：**脚本 API 只能在核心 schema 冻结之后公开**。而且 `31-neomodloader` 的经验是已加载 Mod 无法卸载，ABI 升级只能靠拒绝/重启。
- **裁判判定**：反方占优。这是“现在只做 B + 类型预留、不做公开 ABI”的最强理由之一。最小共识：`wb_api` 先定 `Observation/Intent/Event` 三个内部类型（theme-04 INBOX 建议），但**不**对外发布脚本 ABI、不做 `abi_version` 承诺；`WorldView/Intent` 等类型在 12/02/05 稳定（约 M4 之后）再谈公开。

### 交锋 6：上手门槛 / 可视化 / 调试

- **正方**：Gladiabots 节点图对非程序员友好；CodeCombat Aether 的 lint/插桩/时间旅行调试是留存关键；WarriorJS 的关卡阶梯可用于教学；Screeps console、Halite/Lux replay、Tank Royale Viewer 都说明“可回放、可解释”是留存关键；本项目已有 H3 观察器与 `EventLog/LifeEvent`，脚本的 `reason code` 可接入现有“可点开查一生”的 UI；探索 §3.5 的调试 UI 五项最小集可做。
- **反方**：节点图编辑器是大笔 UI 投入（探索 §2.3 自认“前期不如数据规则划算”）；通用脚本语言对绝大多数上帝沙盒玩家门槛过高（探索 §7 反方④“脚本玩家是极小众”）；调试检查器、决策轨迹环形缓冲、单步回放、竞技场观看器、教学关每一项都是产品面；更关键的是：脚本英雄若无强制 `reason` 就是黑箱，直接削弱“每个生物都有自己的理由”这一核心卖点（探索 §7 反方①）。数据 DSL + 可视化属性编辑器（N2：权重/曲线调参工作台，`06` S5/N2）才是低门槛的正解。
- **裁判判定**：反方占优。最小共识：**默认产品面是数据 DSL + 可视化调参/编辑器**；脚本/节点图/编程竞技属于“面向程序员的外延”，只在 D 独立模式中出现；C-lite 原型若做，调试面板只做开发者最小检查器，不计入主线 UI 承诺。

### 交锋 7：Mod 生态协同

- **正方**：23 章已有 Mod 架构（清单/依赖/事务启用/`mod_data`/信任分级/沙箱清单）与 H01–H19 钩子清单；脚本包随 Mod 分发可复用全部治理；`theme 13` C15 内建扩展面（命令 + 只读视图 + 事实流 + capabilities）本来就是自研 M0 应建的；`research-multiplayer-mod-llm.md` §3.3.2 推荐路线“P0–P1 无脚本 → P2 数据行为 DSL → P3 可选 WASM”与 I-01 的 B→C-lite→D 同构；脚本让 Mod 从“改数值/加物种”升级到“改策略”。
- **反方**：协同论据恰好说明**时间顺序应是 23 章与 I-03 先行**：23 章的 P2“字符串指令 → 强类型 Action 向量”的数据行为 DSL 才是覆盖 80% 需求的那一层；脚本属于其 P3，且 23 章已把 `mods.allow_scripts` 默认 `false`、WASM 仅在核心 API 稳定后、`script_fuel_per_tick=100000`/`memory_mib=16`/`hook_budget` 等配置写进规划。I-01 若抢先定义自己的 manifest/hook/预算字段，会与 23 章和 I-03 产生“两套清单、两套钩子、两套哈希”的重复建设风险；探索 §8 第 12 条自己也说“manifest/校验/热重载/版本化应由 I-03 统一提供”，即 I-01 只该产出约束而不是实现。
- **裁判判定**：双方在结论上一致（由 I-03/23 统一承载，I-01 只定义脚本专属字段与约束），分歧只在时机。裁判支持反方时序：**现在做的是 B（数据 DSL）+ 把约束写进 23/I-03，而不是做 `wb_script`**。

### 交锋 8：玩家竞技场外延玩法（D）

- **正方**：幽灵异步 + Elo 适合单机/弱联网（Gladiabots 起始 3000、K 50→20、最近 200 幽灵 ±100，`gladiabots-wiki-Matchmaking_rules.html`）；种子挑战可零平台成本验证（固定种子 + 固定初始世界 + 统一预算，比较 1000 刻后的存活/繁荣/事件分数，复用 `12` 回放与 `world_hash`）；编程对抗是成熟品类（Screeps Arena 赛季/评分/异步 PvP、Halite 天梯、Lux/Kaggle、Tank Royale Rumble、CodeCombat AI League、IEEE CoG microRTS）；WASM 路线有 `wasmi` 确定性解释器与 wasmtime 燃料/epoch，Screeps: World 已用 WASM 支持十多种语言；`wb_headless` 天然适合无头 arena。
- **反方**：品类的“成熟”不等于“大众”：microRTS 2025-08-11 因社区使用不足弃更；Neural MMO 2.0 文档停更；Gladiabots 闭源且是 PvP 竞技产品而非世界模拟；Robocode/WarriorJS/CodeCombat/CheckiO 面向编程教育或竞赛；这些项目的留存依赖于天梯/赛季/赛事/教学运营。上帝沙盒玩家是否愿意“写代码对抗”没有任何证据（探索 §7 反方④、§8 第 10 条）。D 是数月级工程（WASM ABI、arena、回放/观看器、ELO/幽灵、治理、教学），且与“每个生物都有自己的理由、可点开查一生”不在同一价值轴；先建平台后找玩家正是探索 §6 风险 8。正确做法是先用零成本形式（本地脚本包加载 + 回放/种子挑战）验证需求，再另立议题。
- **裁判判定**：反方占优。D 严格后置，且**需求验证不计入 I-01 实施范围**；若主进程想低成本试探，可另立一个“种子挑战/回放分享”的小议题（不含 WASM ABI、不含脚本运行时）。

### 交锋 9：与 I-02 小模型的关系

- **正方**：二者共享同一 `Intent` 输出形态与“决策提供者”插槽（探索 §2.8 Neural MMO 启示）；I-02 的训练/评估需要可复现环境、确定性内核与回放，脚本可作为离线策略生成/蒸馏/对拍工具；Voyager 式 LLM 生成脚本与小模型权重都是“产物进沙箱”的同构问题；先定 `WorldView/Intent` 类型对 I-02 也有利。
- **反方**：I-02 自身未裁决，其推理吞吐/确定性/可解释性/训练成本风险与脚本同构甚至更大；两条线若同时上会争抢 planning 阶段 0.80 ms（路径 ≤0.50 ms + 效用/规则 ≤0.30 ms，`research-sim-ai-pathfinding-perf.md` §5.1）的预算与“决策提供者”抽象的设计权；小模型（权重）与脚本（代码）的审计、回放、版本契约不同，不能捆绑论证。谁先落地应由证据决定，`06` S6 的接口定义（2 人日，依赖 M1/M5 定稿）已经足够同时容纳两者。
- **裁判判定**：二者应解耦但共享契约类型；I-02 不能成为 C-lite 的理由，C-lite 也不能成为 I-02 的理由。建议主进程在 `wb_api` 中统一“决策提供者”输出为 `Intent`（已有），预算归属分别记账（`I-02 推理预算` / `脚本预算`），互不挪用。

### 交锋 10：与 I-03 内容 API 的关系

- **正方**：I-03 定义是“把生物/地形/物品/天气/规则/事件/UI 图标全部收拢为稳定、版本化、可校验、可热重载、带 schema 与文档生成的内容 API（数据驱动 + 代码生成 + 沙箱脚本钩子 + 调试工具）”（`IDEAS_REGISTRY.md:7`）——I-01 的脚本 manifest 字段（runtime/abi/hooks/apply_to/budget/capabilities/content_hash）可以成为 I-03 的一个内容类型；I-01 的结论就是给 I-03 的一组约束。
- **反方**：在 I-03 未定稿前实现任何 `wb_script` 都会迫使 I-03 追认既成事实，或让 I-03 schema 返工两次；探索 §8 第 12 条已明确边界；因此 I-01 的输出应是“约束清单 + 数据模型建议”，由 I-03 统一实现。
- **裁判判定**：双方一致。I-01 不产实现，只产约束（本文 §6.2）和“脚本专属字段”的离线设计（探索 §4.4 保留为参考，不进入蓝图正文的实现承诺）。

### 交锋 11：实现成本估算（人周）

- **正方**：探索 §5.4：B 在既有里程碑内吸收；C-lite 原型 1–2 人周；完整 D 数周到数月。B→C-lite→D 每步可退出；`wb_script` 若不做 D 可保持 < 2–3k 行 `[推断]` 的可维护规模。
- **反方**：1–2 人周是“单运行时 + 钩子 + 确定性测试 + 调试面板最小版”的原型估算，且不含双方案 benchmark、manifest/存档/迁移、调试 UI 完整度、文档/模板、治理与每年维护；反方给出 6–9 人周生产级 C-lite（§3 N8 表）与 8–16 人周起的 D（均 `[推断]`），并指出 `theme 04` 对 S6 的估算是“接口定义 2 人日”，与 C-lite 的规模差两个数量级。
- **裁判判定**：以反方的细化估算作为评审上限（原型 1–2 人周 / 生产级 6–9 人周 / D 8–16 人周起，均 `[推断]`）。任何 C-lite 立项申请必须同时列出生产化估算，不能只报原型数。

### 交锋 12：时机与排期（何时做 / 先做什么）

- **正方**：现在就做 B 的端口预留（trait/只读视图类型/预算常量/阶段 4b 注释），成本近零且让数据层更清晰（探索 §7 推荐 1）；C-lite 在核心稳定后（约 M4+）做原型；D 在需求验证后。与 `research-multiplayer-mod-llm.md` §3.3.2 的 P0–P1 无脚本 → P2 数据行为 DSL → P3 WASM 一致。
- **反方**：连“空 trait/空阶段”都不要写进内核——未验证的抽象会锁死阶段编号与类型签名（探索 §8 第 6 条也自问“阶段 4b 的并行化是否保持 `intent_reverse_invariant`”）；正确的最小预留是：`OrderKey` 的 phase 保留扩展位、`wb_api` 先定 `Observation/Intent/Event` 三类型（theme-04 INBOX）、在 05/13/23 章写“脚本为可选扩展，不进入默认构建”的文字约束。这样即使永远不做 C，也没有任何设计债。
- **裁判判定**：采纳反方折中——**B 只做“类型预留 + 文档约束 + 数据 DSL 完善”，不做空 trait、不做空阶段、不开 feature 占位**；C-lite 原型在 M4 后由触发条件决定；D 由玩法验证触发。

---

## 5. 折中方案与分期

### 5.1 A / B / C-lite / D 对比矩阵

| 维度 | A：不做（维持现状） | B：仅数据 DSL + Mod 数据 + 类型预留（**推荐现在做**） | C-lite：B + 可选沙箱脚本原型（`wb_script`，条件触发、离线） | D：开放编程竞技场（后置、独立模式） |
|---|---|---|---|---|
| 内容 | 维持 05 现有 RON 关系/`when`/状态表 | 完善 `RuleDef/Effect` 闭集 DSL、模板+标签展开、加载期校验/未读字段审计、可视化调参、Mod 覆盖；`wb_api` 定 `Observation/Intent/Event`；文档写清脚本边界 | 新增独立 crate `wb_script`（feature 默认关）；阶段 4b 决策边界只读 `WorldView` + 输出 `Intent`；Rhai 或 mlua+Luau 单方案原型；C-04 四类扩展；不改世界 | WASM ABI（wasmi 优先，wasmtime 可选）；`wb_headless arena`；回放/观看器；ELO/OpenSkill、幽灵异步、种子挑战；ModHub 脚本包治理；教学与模板；不进入主世界 |
| 成本 | 0 | 中低（编辑器 + 校验 + 文档 + `wb_api` 类型；在既有里程碑内吸收） | 原型 1–2 人周 `[推断]`；生产化 6–9 人周 `[推断]` + 每年 0.5–1 人周维护 | 数周到数月（`[推断]` 8–16 人周起）+ 长期运营 |
| 收益 | 零风险零成本；但失去 UGC/竞技外延，Mod 只能改数据 | 覆盖 80%–90% 行为与 Mod 数值需求；确定性/性能零新增运行时；对 I-02/I-03/23 都是正资产 | 打开“跨刻任意策略/Mod 改写决策”的表达力上限；验证运行时可行性与作者上手成本；为 D 打地基 | 可能形成“无上帝/AI 对抗”外延玩法与创作者生态；复用确定性/回放基础设施；长尾内容 |
| 风险 | 表达力天花板；`research-content-creature-rules.md` §3.1 已提示新行为维度仍需改 Rust | 数据量膨胀后的校验/性能（需 §7 优化七件套：分频错峰、空间索引、事件驱动、位集、缓存、预算时间片）；编辑器 UI 投入；标签展开后规则数膨胀到 16k–33k 要守住求值预算 | 沙箱/确定性/ABI/调试/治理长尾；C-04 能力受限导致“做不了什么”；可能越界（整实体 think）与 C-04 冲突；存档可移植性摩擦；热路径预算被挤占 | 需求不确定（玩家是否愿写代码）；安全/审核/供应链；多语言 ABI 维护；分散主线资源；先建平台后找玩家 |
| 对核心的影响 | 无 | 无运行时影响；并让数据层更清晰（`When`/条件类型可被将来复用） | 关闭时零影响；开启时只对少量实体、决策边界、0.1–0.2 ms 起点/0.4 ms 硬上限；不改世界、不持引用、不进每 tick 核心循环 | 独立模式可放宽预算；主世界仍按 C 限制；不改八阶段顺序 |
| 时机 | 基线对照 | **现在（M0–M3）** | 核心 schema 稳定后（约 M4+），且触发条件命中；只做离线原型 | 需求被验证后单独立项；不阻塞主线 |
| 裁判判定 | 不推荐（B 几乎零风险且必要） | **推荐现在采纳** | **不承诺；保留条件性离线原型** | **后置** |

### 5.2 分期路线（裁判建议）

1. **阶段 0（现在，M0–M3）——B**：
   - 把 `research-content-creature-rules.md` §3 的 `RuleDef/Effect/Condition` 闭集 DSL、模板+标签展开、三组测试骨架、未读字段审计写入 05/20 章，与 `research-sim-ai-pathfinding-perf.md` §3.6 的 `Species/Relations/When` 扩展合并落地（这是 `theme 06` S5 已有的 3–5 人日工作项）。
   - `wb_api` 先定 `Observation/Intent/Event` 三类型（theme-04 INBOX 建议），`OrderKey` 的 phase 枚举保留“扩展 phase”位，但**不建空阶段、不建空 trait、不建 `wb_script` crate**。
   - 在 02/05/12/13/14/20/23/24/27 章写入 §6.2 的边界约束（文字级，不承诺运行时）。
2. **阶段 1（条件触发）——C-lite 离线原型**：仅在 §5.3 的触发条件命中时，用 1–2 人周做一个 `feature 默认关`、不合并主线的离线原型 + §6.5 的 benchmark；产出 `experiment.md` 后再由主进程裁决是否进入 M4 后的主线评估。
3. **阶段 2（后置）——D**：由独立的“玩法需求验证”议题触发；先用零成本形式（本地脚本包加载 + 回放/种子挑战分享）验证，再决定是否立项。

### 5.3 升级触发条件（写进蓝图 23 章的“重访信号”）

**B → C-lite 原型（满足以下任一即触发，且须同时满足“核心 schema 稳定”前提）**：

- ① 内容/Mod 作者侧出现**重复的具体需求**：至少有 2–3 个独立的 Mod/玩家请求，表达“数据 DSL + 模板 + 枚举扩展”无法覆盖的跨刻策略（例如“会记仇/会谈判/会设伏的派系领袖”“在特定条件下改写某物种决策”），且用 RON 规则实现需要改引擎；
- ② I-03 内容 API 的 schema 与 `wb_api` 的 `Observation/Intent/Event` 已定稿（不早于 M4），且 `research-content-creature-rules.md` §7 的规则求值基准（P99 ≤ 1.5 ms）已在 CI 稳定通过；
- ③ 性能基线留有余量：默认档 4 ms 的 planning（0.80 ms）实测 P95 中规则/效用/路径占用 ≤0.50 ms（即至少 0.20 ms 的可分配余量）`[设计]`；
- ④ `research-sim-ai-pathfinding-perf.md` §5.1 的 `rules_evaluated_per_tick/ai_evals_per_tick` 基准已就位（能证明新增预算的边际影响）；
- ⑤ 主进程确认 C-04 不变（或不修订），且原型严格遵守 C-04 四类扩展（不得做整实体 `think` 替换）。

**C-lite → 进入主线（更严格，须全满足）**：

- §6.5 的 benchmark 通过（8 次/刻调用 ≤0.1 ms、死循环 100% 在确定性燃料上限内中止、同种子两跑 `world_hash` 相同、线程 1/8 一致）；
- 2–3 名非核心作者用脚本实现“狼群包抄+首领撤退”或“派系领袖议和”的上手时间显著优于数据 DSL 扩展（探索 §8 第 7 条）；
- 生产化 6–9 人周 `[推断]` 能在既有里程碑内安排，且不挤占内容量产与性能基线；
- 存档/回放拒绝策略与墙钟熔断策略（探索 §8 第 3/11 条）已有产品裁决。

**D 的触发条件**：

- 用零成本形式（本地脚本包加载 + 回放/种子挑战）验证到**真实的玩家参与证据**（例如一定规模的分享/复玩/反馈 `[待验证]`，具体阈值由主进程定）；
- 主世界与 C-lite 的契约（WASM ABI、`script_state` 分区、Mod 治理）已稳定，D 作为独立 `wb_headless arena` + 独立模式，不进入默认构建。

**降级/退出条件**：任何阶段若触发以下任一项，回到 B：默认档 P95 退化 >10% 或 `alloc_per_step.p95` 由 0 变非 0（沿用 13 章回归门槛）；确定性回归失败；安全审计发现沙箱逃逸级问题；作者上手成本高于数据 DSL；D 的需求验证无信号。

---

## 6. 裁判结论建议

### 6.1 推荐路线（给主进程的裁决建议）

**建议裁决：`deferred`（其中“B + 边界约束”部分 `adopted`）**。具体措辞建议：

> 采纳 I-01 的**方案 B（内置数据 DSL + Mod 数据覆盖 + 类型/文档级端口预留）**并把 §6.2 的 12 条硬约束写入蓝图；**暂不采纳**方案 C-lite 的运行时实现（不建 `wb_script` crate、不承诺 Rhai/Luau/WASM 选型、不向脚本公开 `WorldView/Intent` ABI），仅在 §5.3 触发条件命中后允许 1–2 人周的离线原型评估；**后置**方案 D（编程竞技场），由独立玩法需求验证触发。I-01 登记状态改为 `deferred`（B 部分标 `adopted`）。

理由浓缩：正方在“长期表达力/UGC/外延玩法”上的论据成立且有成熟先例；反方在“C-04 能力受限 + 性能预算紧张 + ABI/治理/调试成本 + 时机”上的论据在当下更强。B 零风险且是 I-03/23 的正资产；C/D 的收益在未来、成本在现在、约束未对齐（C-04 与探索钩子冲突），因此“现在不做、保留可验证的门”是合理最优。

### 6.2 必须遵守的硬约束清单（结合 C-04，写入蓝图）

1. **零默认可选**：脚本能力是 `opt-in` 扩展；`wb_core`/`wb_sim`/`wb_data` 不依赖任何脚本引擎；`wb_script`（若将来存在）只依赖 `wb_core + wb_api`、Cargo feature 默认关闭、`cargo tree -p wb_core` 仅 `std` 的门禁不变（探索 §4.3/§5.1；theme-04 INBOX）。
2. **C-04 四类扩展为上限**：脚本只允许做考虑项/条件纯函数（只读事实/事件）、权重/效用曲线（数据）、`Effect`/任务完成回调（宿主事务内、可按 source 回滚）、自定义工作/事件/节点元数据（注册到宿主类型表 + schema 校验）；超出四类的“整实体替换 `think`”“派系提案”等不在主世界承诺内（留给 D 独立模式或另行修订 C-04）。
3. **不进每 tick 核心循环**：脚本只在决策边界（`OnThink(interval)`，哈希错峰/累计 dt）、定向事件到达、任务完成时被调用；不允许每 tick 逐实体回调；调用必须可数、可预算（`fuel`/`max_operations`/`max_host_calls` 三选一为主，墙钟只做熔断）。
4. **不改世界、不持引用、只出不变量安全输入**：脚本拿到的必须是按 H2 感知过滤的只读快照（无任意 ID 查询、派系摘要延迟到阶段 7 快照）；输出只能是白名单 `Intent`/`Effect`/元数据，经与原生 AI 相同的 `can_*` 校验与 `OrderKey` 裁决；稳定 ID 序列化，禁止实体引用。
5. **确定性红线**：固定步长、无墙钟、无外部 I/O、无线程/网络、无浮点进裁决（只给整数/定点；若 guest 内部用浮点，须 NaN 规范化或禁用浮点）、RNG 只能 `hash(world_seed, script_id/system, entity_id, tick, purpose)` 派生、固定合并与执行顺序（`OrderKey { tick, phase, priority, id }`）、跨刻状态显式导出并纳入 `world_hash`。
6. **预算纪律**：脚本关闭时预算为 0；开启时每实体 + 全局双上限；全局耗尽按稳定 ID 顺序截断并回退内置规则；运行起点 0.1–0.2 ms、硬上限 0.4 ms/4 ms（探索 0.2–0.4 ms 视为硬上限；主题 04 的 0.1–0.2 ms 为起点）；超限降级顺序为“减实体 → 增 think_rate → 降单实体燃料 → 关 feature”；超限/异常记 `Fact` 限频。
7. **错误即数据**：编译期/加载期/运行期错误分级（编译失败禁整个脚本并给可读位置；运行期 trap/超限/非法 Intent 记 `Fact::ScriptFault{script_id, entity, tick, code, used_fuel}` 并回退内置）；永不 panic 宿主（FFI 边界 `catch_unwind` 兜底）；禁止静默吞错与 `serde(default)` 式假迁移。
8. **版本与内容指纹**：脚本是内容资产；manifest 至少含 `id/version/runtime/abi/hooks/apply_to/priority/think_rate/budget/capabilities/content_hash`；ABI 主版本 + 视图 schema 版本 + `content_hash` 进入 `rule_hash`/`world_hash`；哈希或版本不符时拒绝载入/拒绝回放，不静默运行；存档 `script_state` 独立分区并带大小上限；显式迁移函数，不做隐式兼容。
9. **安全与治理**：下载默认禁用 + 显式启用 + 信任分级（Verified/Unverified）+ AI 生成披露（沿用 `theme 13` C16 与 `31-neomodloader`）；只导出白名单 host imports、无 WASI/`io`/`os`/`debug`/`package`/`load`；内存/栈/字符串/数组/映射上限；`max_operations` 等必须显式设置且 host 函数调用另行限次；不把 `node:vm`/`eval`/裸 Lua/运行时 C# 编译/反射私有成员作为长期机制。
10. **首版范围**：只对少量实体（英雄/神话生物/派系领袖/Mod 指定）开放，不对全部 2000+ 具名个体与 2 万抽象乡民开放；`think_rate` 错峰；不在首版做节点图编辑器/可视化编程 IDE/在线天梯/账号系统。
11. **可解释性**：脚本实体必须带 `reason code`（无 reason 记 `Unknown` 并告警）；观察器可显示脚本 id/版本/钩子/燃料/输出 Intent/回退次数/错误；脚本决策与 `EventLog/LifeEvent` 对齐；不得让脚本成为无法追溯的黑箱。
12. **边界归属**：脚本专属字段（`runtime/abi/hooks/apply_to/budget/capabilities/content_hash`）由 I-01 定义；manifest 解析、校验、热重载、版本迁移、Mod 治理由 I-03 内容 API 与 23 章 `wb_mod` 统一提供；脚本不是图鉴内容（20 章不引入运行时脚本）。

### 6.3 若采纳需回填的蓝图章节（只用文字与类型约束，不写运行时实现）

| 文件 / 章节 | 回填内容 | 依据 |
|---|---|---|
| `02-技术栈与架构.md`（§2 依赖、§4 线程/阶段、§5 确定性、§7 内容） | 依赖表加注 `wb_script`（若存在）只依赖 `wb_core + wb_api` 且 feature 默认关；`wb_api` 先定 `Observation/Intent/Event` 三类型；不新增阶段，仅在阶段 4 的决策边界处留“可选的脚本扩展回调”文字说明（不建空阶段）；确定性清单补“脚本输出按 OrderKey 归并、RNG 只能派生、无 I/O/墙钟/浮点进裁决” | 探索 §4.3/§4.6；theme-04 INBOX；`CONFLICT_ADJUDICATION.md` C-04；`research-sim-ai-pathfinding-perf.md` §1.2 |
| `05-生物与神话生物AI.md`（§3.5 后新增小节“脚本扩展边界”） | 明写“效用选目标、小 FSM 执行、并发状态机拆维度”不变；脚本不是默认行为层；若未来启用，只在决策边界按 C-04 四类扩展参与（考虑项/条件函数、权重数据、Effect 回调、元数据注册），失败按默认权重/内置规则降级；不替代 `think` | C-04；`06` K7/S6；探索 §4.2 |
| `12-确定性存档与重放.md`（§6 存档段、§10 回放） | 预留可选段 `script_state`：`{abi_version, scripts:[{id, version, content_hash, runtime}], states:[{entity, bytes}]}`，只哈希 `id/content_hash/state_bytes`，不哈希指针/槽位；缺脚本或哈希不符默认拒绝载入并提示；回放 = 初始快照 + 命令日志 + 脚本包（内容哈希）+ 确定性 RNG；`wb_headless replay` 增带脚本用例 | 探索 §4.4 E、§3.4 第 10 条；`12:420-447` |
| `13-性能工程与基准.md`（§1.4 阶段预算、§12 回归门槛） | 新增预算条目“脚本（默认 0；启用时起点 0.1–0.2 ms、硬上限 0.4 ms/4 ms）”；bench JSON 指标 `script_ms_p95`、`script_calls_per_tick`、`script_fuel_used`、`script_faults`；feature 关闭时零影响门禁；回归门槛沿用“P95 退化 >10% 或 `alloc_per_step.p95` 0→非 0 失败”；`research-content-creature-rules.md` §7.2 的规则求值 P99 ≤ 1.5 ms 与路径 ≤0.50 ms/效用 ≤0.30 ms 子预算一并写入 | 探索 §5.3；`13:30-60`；`research-sim-ai-pathfinding-perf.md` §5.1；`prototype-results.md:20,25` |
| `14-测试与验证策略.md` | 增带脚本 replay 门禁（同种子两跑 `world_hash` 相同、线程 1/8 一致、批次 1/2/5）；越权用例（隔山/黑暗/听而不见）；缺脚本/哈希不符/ABI 旧版拒绝；燃料耗尽/递归/内存炸弹/非法 Intent/panic 隔离用例；复用 `research-multiplayer-mod-llm.md` §3.7 的 MOD-T09/T11/T12/T13 | 探索 §3.4 第 10 条、§5.4；`research-multiplayer-mod-llm.md` §3.7 |
| 新增 `20-生物图鉴与交互规则.md`（规则 DSL 章节） | 在“三层边界（决策层可数据 / 条件层可注册变体 / 执行层代码）”处补一句：规则 DSL 是生物行为的默认与唯一承诺层；脚本不是图鉴内容；图鉴的 `when/then` 为闭集，新增行为维度通过稳定枚举 + 别名 + schema 校验由官方扩展（S5） | `research-content-creature-rules.md` §3.1/§3.6；`06` S5/S6 |
| `23-联机与 Mod.md`（下半 Mod 架构、§3.3–§3.7） | 把 I-01 边界并入：脚本为 P3 可选、`mods.allow_scripts` 默认 `false`、脚本只能 `emit_intent`、清单字段/四层版本/`mod_data`/信任分级/沙箱清单沿用；钩子点清单不新增每 tick 热路径钩子；写入 §5.3 的“重访信号”与“B→C-lite→D 升级触发条件”；阶段 4 的决策边界钩子归入现有 `sim.phase_*` / `job.*` / `fact.published` 体系而非新占位 | `research-multiplayer-mod-llm.md` §3.1/§3.3.2/§3.4/§3.5；`theme 13` C15/C16 |
| `24-LLM 叙述层.md`（或 17 章 LLM 定位） | 增“LLM 离线生成脚本/规则（Voyager 式）→ 编译/校验/沙箱试跑 → 本地保存/人工审核”的可选工具链；绝不进入 tick；AI 生成内容披露与提示注入防护沿用 24 章 | 探索 §2.10、§4.5 第 5 条；`06` K7 |
| `27-术语与决策索引.md` + `synthesis/TERMINOLOGY_GLOSSARY.md` | 术语增补：“脚本燃料（ScriptFuel）”“行为脚本层（wb_script，opt-in）”“编程竞技场（Arena，独立可选模式）”；T123 备注补 I-01 结论“默认无脚本，脚本只扩展四类、不进每 tick 循环” | 探索 §10；`TERMINOLOGY_GLOSSARY.md` T123/T124 |
| `synthesis/ideas/IDEAS_REGISTRY.md` | I-01 状态 `deferred`（B 部分 `adopted`）；备注“C-lite 仅条件触发离线原型；D 后置” | `ideas/README.md:11-13` |
| `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（主进程写） | 由主进程按 §6.1 写正式裁决与决策笔记 | `ideas/README.md:11-13` |

> 说明：当前 `synthesis/blueprint/` 下尚无 `23-联机与 Mod`、`20-生物图鉴与交互规则` 等成文章节正文（由主进程 R1 融合时新增）；上表按 `SHARED_CONTEXT.md` §1 的新增章节编号（20/23/24/27）给出。旧草案中对应的是 `05`（生物 AI）、`12`（确定性存档）、`13`（性能）、`02`（架构）。若主进程对编号有调整，以主进程的章节表为准。

### 6.4 待办实验设计（仅当 B→C-lite 触发条件命中后批准；产出应写入 `experiment.md`）

**目的**：用数据回答“C-lite 是否值得继续”，而不是用原型证明“能跑”。

**A. 运行时 benchmark（Rhai vs Luau vs wasmtime/wasmi）**

- 候选与版本（2026-12-17）：`rhai 1.27.0`、`mlua 0.12.3`（`features=["luau","vendored"]`，只测 Luau，不测裸 Lua/`LuaJIT`）、`wasmi 2.0.6`、`wasmtime 51.0.1`（对照，可选）。
- 环境：Windows 11、i7-12700H/20T/15.8 GiB（与 `prototype-results.md` 同机同口径）、rustc 1.100.1 release、关闭 debug 断言、固定种子 135/136；每项取 3 次完整运行中位数，标注背景负载（沿用 `prototype-results.md:14` 口径）。
- fixture（4 个脚本 + 4 个负例）：
  1. 空钩子（测调用开销）；
  2. 50 条简单指令的 `think`（约 5 次算术 + 2 次条件 + 1 次 host 调用）；
  3. 读 `WorldView`（10/50/100 个 `EntityObs` + 5×5/15×15 格）并产出 2 个 `Intent`（测视图构造 + 跨边界编码）；
  4. 带跨刻状态（写 `Memory`/实例变量）的 `think`，测状态导出/导入大小与耗时；
  5. 负例：死循环、深递归、超大字符串/数组、无限 `host.rng` 调用风暴（测燃料/操作数/调用数中止是否 100% 触发且耗时有界）。
- 指标（µs 或 MiB）：空钩子调用；50 指令 `think`；视图构造+编码（三档）；实例创建/恢复；每实例内存；`fuel/operations` 与实际耗时关系（校准 `fuel_per_tick` 使 50 指令 `think` ≈ 0.1–0.4 ms 预算内）；同机 1,000 次重复的逐字节一致；单线程 vs 2/4/8 线程合并 `OrderKey` 一致；跨运行 `world_hash` 一致；确定性差异用例（浮点、Map 遍历、GC）。
- 通过/失败线 `[设计]`：8 次/刻调用总耗时 ≤0.1 ms；单次 50 指令 `think` ≤20 µs（仅作参考上限）；负例 100% 在确定性预算内中止且单次 ≤1 ms；同种子两跑 `world_hash` 相同；MATCH 失败则判 C-lite 原型失败、回退 B。
- 禁止事项：不在游戏启动时现场编译重型代码（探索 §5.1，NML 教训）；不把墙钟作为唯一中止；不引入 WASI/`io`/`os`/`debug`；不测 `LuaJIT`（与确定性/跨平台目标冲突 `[待验证]`）。

**B. 作者上手实验（与 benchmark 同时或独立）**

- 找 2–3 名非核心开发者，分别用“现有 RON 规则 + 模板/标签扩展”“Rhai”“Luau（C-lite 草案）”实现“狼群包抄 + 首领撤退”与“派系领袖议和”两个任务；记录完成时间、卡点类型、是否借助 LLM。
- 判定：若 RON 扩展版与脚本版耗时接近（例如都 ≤2 h 或都 >4 h），说明脚本不解决门槛问题，应把投入转向数据 DSL 编辑器/模板；只有脚本显著更快（且是因为 RON 需要改引擎而不是 RON 编辑器差）时才支持 C-lite `[设计]`。

**C. 其他必须一并测的项（探索 §8 清单）**

- 视图构造耗时与 H2 越权审计（“隔山/黑暗/听而不见”三类测试）；
- 墙钟熔断策略的回放一致性（需产品裁决）；
- 脚本状态大小与 `world_hash` 耗时；缺脚本/哈希不符的读档行为；
- 阶段 4 决策边界回调在并行（按 `entity_id % PARTS`）下是否保持 `intent_reverse_invariant`。

---

## 7. 未决问题与风险

1. **C-04 与探索钩子的解释权**：`BehaviorHost::think` 的“替代内置效用评分”、`on_spawn`、`on_cycle` 派系 `Proposal` 是否属于 C-04 允许范围？建议主进程在 `CONFLICT_ADJUDICATION.md` 补一句解释（“决策边界回调”与“每 tick 核心循环”的界线），否则未来任何原型都会在合规性上摇摆。
2. **墙钟熔断与回放一致性**（探索 §8 第 3 条）：确定性模式下若因墙钟熔断改变了本 tick 输出，回放是否标记“不可保证”/强制从最近快照分叉？属产品决策，尚未裁决。
3. **预算数字的最终口径**：探索 §5.3 的 0.2–0.4 ms 与 theme-04 INBOX 的 0.1–0.2 ms 需统一；本辩论建议“起点 0.1–0.2 ms、硬上限 0.4 ms”，待 `prototype-results` 与 benchmark 校准。
4. **B 方案自身的性能风险**：`research-content-creature-rules.md` §7.2 的规则求值典型 0.35–0.7 ms、P99 ≤1.5 ms 是 `[设计估算]`，尚未实测；若与 `planning 0.80 ms` 冲突，B 也需要像脚本一样设预算与降级（分频/错峰/位集/事件驱动/时间片），否则“反方用 B 替代 C”的前提不成立。这是主进程在 R1 融合 05/13/20 章时要盯住的风险。
5. **I-02 / I-03 的边界与时间表**：I-02 未裁决；若 I-02 先落地，需决定“推理预算/脚本预算/规则预算”在 planning 0.80 ms 内如何分账（建议分别记账）；I-03 需明确是否收录探索 §4.4 的 manifest 字段为内容类型，并在 schema 里预留 `script_state` 段（否则 12 章先写死会返工）。
6. **跨平台确定性范围**：基线口径是“同构建×同平台×同线程×同数据哈希”，若未来要跨平台存档互通/联机，需重新评估脚本（尤其浮点/Lua/GC）是否被允许；当前结论是“脚本不进入联机严格房或要求各端脚本哈希一致”（`research-multiplayer-mod-llm.md` §3.3.2）。
7. **D 的需求验证**：上帝沙盒玩家对“写 AI 对抗/无上帝观战”的兴趣强度无证据（探索 §8 第 10 条）；在验证之前不应有任何投入；验证方法应零成本、可回放、不建平台。
8. **LLM 生成脚本的审核**：若未来允许 LLM 离线生成 Rhai/Luau/RON，需评估成功率、错误类型、成本、提示注入与审核流程（探索 §8 第 8 条）；在 C-lite 未获批前不做。
9. **Mod 治理落地**：本地方案是否默认禁用新脚本包、是否需要签名/信任分级、AI 披露如何实现，需 23 章与 `wb_mod` 给出统一规则；I-01 只引用不另起。
10. **暂停/加载状态归属**（`research-multiplayer-mod-llm.md` §3.6.2 的 `PauseSources { user, modal, loading, script, llm_wait }`）：若脚本进入主线，需要把“脚本超时/熔断”纳入暂停模型并定义解除阻塞命令；当前不涉及。
11. **对 `research-sim-ai-pathfinding-perf.md` §1.2 重访条件 ② 的影响**：“需要运行时热插拔系统/Mod 脚本直接注册系统”是重新评估 ECS 的触发条件之一；若 D 或 C-lite 未来允许脚本注册系统，会触发该重访条件——当前 C-04 明确不允许，因此不触发。
12. **主进程裁决后的同步**：本文仅产出 debate 记录；`verdict.md`、`IDEAS_REGISTRY.md` 状态、蓝图正文回填、`INBOX.md` 上报均由主进程执行，子进程不得越权修改。

---

## 8. 证据锚点索引（精选）

### 8.1 本项目文件

| 锚点 | 用途 |
|---|---|
| `synthesis/ideas/IDEAS_REGISTRY.md:5,7` | I-01 三层设想与 I-03 定义（含“沙箱脚本钩子”） |
| `synthesis/ideas/README.md:7-13` | 流程与“不为新奇而采纳”原则 |
| `synthesis/CONFLICT_ADJUDICATION.md` §C（C-01…C-04） | C-04 五条硬约束（冻结）；A-01…A-03、DR-01…DR-08 |
| `synthesis/blueprint/SHARED_CONTEXT.md` §0–§7 | 合理最优原则、已锁定方向、C-04 摘要、开放问题 |
| 探索报告 `exploration.md` §0、§2.0–§2.11、§3.1–§3.6、§4.1–§4.6、§5.1–§5.4、§6、§7、§8、§9、§10 | 本辩论全部“探索 §x.y”引用 |
| `从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:30-40,98-113` | H1–H6 MUST；WON'T 清单；MAY 清单（Mod 脚本接口） |
| `.../02-技术栈与架构.md:27-60,187-194` | workspace/crate 依赖；确定性六条 |
| `.../05-生物与神话生物AI.md:143-206,208-247,310-419` | 效用评分/FSM；“行为树不用、GOAP 不用”；RON 关系表+`when`；神话状态表 |
| `.../12-确定性存档与重放.md:29-60,119-155,420-447` | 八阶段；`OrderKey` 与不变性测试；replay/`world_hash` |
| `.../13-性能工程与基准.md:30-60` | 四档预算表；阶段预算分解（planning 0.80 ms 等） |
| `synthesis/blueprint/research-multiplayer-mod-llm.md` §3.1–§3.7、§5.2 | Mod 架构、脚本取舍 P0–P3、钩子清单、WASM/WIT 草案、版本四层、沙箱清单、配置项、MOD-T 用例 |
| `synthesis/blueprint/research-content-creature-rules.md` §3.1–§3.6、§7.1–§7.4 | 规则 DSL（`RuleDef`、24 条示例、16k–33k 编译规则、三层边界）；求值性能估算与优化七件套 |
| `synthesis/blueprint/research-sim-ai-pathfinding-perf.md` §0、§1.2–§1.3、§3.2、§3.6–§3.7、§5.1、§5.3 | 三层内核/依赖表/八阶段/分层 AI/数据驱动/预算表/并行划分 |
| `synthesis/themes/06-agent-ai-jobs.md` K1–K7、S5、S6、N2、避坑 4/8/17/18 | AI 分层；脚本/LLM 边界（K7）；Mod 扩展（S5）；I-01 硬约定（S6） |
| `synthesis/themes/13-data-driven-modding-reverse.md` C5/C6/C12/C15/C16 | 数据定义与行为执行分离、钩子枢纽、四层版本、内建扩展面、Mod 治理 |
| `synthesis/themes/04-architecture-paradigms.md` D13、坑 17 | 脚本/DSL 钩子对比；运行时编译/反射无 ABI 禁抄 |
| `synthesis/blueprint/prototype-results.md:14,20,25-29,30-32` | 实测口径；1024² CA 1.79 ms/tick；2048² 7.74 ms/tick；并行逐字节一致 |
| `synthesis/blueprint/INBOX.md`（2026-12-17T18:24 proto-sim-core；T20:20 theme-10；T21:10 theme-04） | CA 预算占比；theme-04 对 `wb_script`/`wb_api` 依赖与 0.1–0.2 ms 预算建议 |
| `synthesis/TERMINOLOGY_GLOSSARY.md` T45/T48/T121–T124 | 回放、内容指纹、Mod、钩子、脚本绑定、规则 DSL |

### 8.2 外部来源（均 2026-12-17 抓取，快照在 `web_refs/idea-01/`）

- Screeps：`https://docs.screeps.com/cpu-limit.html`、`https://docs.screeps.com/game-loop.html`、`https://docs.screeps.com/simultaneous-actions.html`、`https://docs.screeps.com/architecture.html`、`https://docs.screeps.com/global-objects.html`、`https://screeps.com/arena/`
- Robocode / Tank Royale：`https://robocode.sourceforge.io/docs/robocode/robocode/Robot.html`、`https://robowiki.net/wiki/Robocode/FAQ`、`https://book.robocode.dev/appendices/quick-reference.html`、`https://github.com/robocode-dev/tank-royale`
- Gladiabots：`https://wiki.gladiabots.com/index.php?title=BotProgramming_Basics`、`...?title=Conditions_and_actions`、`...?title=Matchmaking_rules`、`...?title=Leagues_and_league_score`
- WarriorJS：`https://github.com/olistic/warriorjs`（`libs/core/src/loadPlayer.ts:10-72`）
- Halite III：`https://github.com/HaliteChallenge/Halite-III`（`game_engine/config/Constants.hpp:19-52`、`config/NetworkingConfig.hpp:12-14`、`networking/common/Networking.cpp:70-166`）
- Lux AI S2：`https://github.com/Lux-AI-Challenge/Lux-Design-S2`（`kits/README.md`、`kits/python/README.md`）
- microRTS：`https://github.com/santiontanon/microrts`（`src/ai/core/AIWithComputationBudget.java:16-31`、`src/rts/UnitAction.java:29-59`、`src/rts/Game.java:126-140`）
- Neural MMO 2.0：`https://neuralmmo.github.io/_build/html/rst/api.html`、`.../rst/landing.html`
- CodeCombat / Aether：`https://codecombat.com/`、`https://github.com/codecombat/aether`；CheckiO：`https://checkio.org/`
- Voyager：`https://arxiv.org/abs/2305.16291`（arXiv:2305.16291v2）
- Node.js：`https://nodejs.org/api/vm.html`（“The node:vm module is not a security mechanism. Do not use it to run untrusted code.”）
- 运行时文档：wasmtime 51.0.1（`wasmtime-config.html`、`wasmtime-store.html`、`wasmtime-limiter.html`）、wasmi 2.0.6（`wasmi-README.md`、`wasmi-config.html`、`wasmi-limits.html`）、mlua 0.12.3（`mlua-README.md`、`mlua-lua.html`、`luau-sandbox.html`）、Rhai 1.27.0（`rhai-README.md`、`rhai-book-safety-max-operations.html`、`rhai-engine-docs.html`）

### 8.3 项目群反例锚点

- `10-project-porcupine:Assets/StreamingAssets/LUA/Furniture.lua:166-172`（大量家具下 Lua 回调开销）；`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`（`ToJson` 只写首键）；`10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114-153`（先 RemoveAt 后判断丢任务）；`10/11-project-porcupine` XML 字符串 `functionName` 无加载期校验、Mono.CSharp 运行时编译
- `31-neomodloader:services/InstalledMod.cs:80-84`（无法卸载）、`services/ModDownloadService.cs:204-226`（新下载默认禁用）、`services/ModCompileLoadService.cs:1051-1071`（运行时编译缓存/环境签名）、`NeoModLoader.csproj:73-75`（publicized）
- `12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48,256-263,556-571`（`ipt=1`、上限 40、`maxInstructionScale=5`；单步 VM 按块计费）
- `16-veloren:common/state/src/plugin/module.rs:31-66`（WASM/WIT 插件 + 收窄 `EcsWorld`；“核心 API 稳定后再上”）
- `13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1410`（生产 DSL 编译为强类型动作，热点不进 VM）
- `06-rim-rs:crates/rimworld_sim/src/work.rs:211-233`（对每候选 A* 的二次瓶颈）；`06-rim-rs:crates/rimworld_sim/src/reservation.rs:84-320`（声明式预留）
- `35-dfhack:library/PluginManager.cpp:283-300`（ABI 不一致拒绝加载）；`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-80`（补丁登记/回查/屏蔽）

---

> 结语：本辩论记录只陈述论据与裁判建议，不替代主进程裁决。建议主进程据 §6.1 给出 `verdict.md`，按 §6.3 回填蓝图、按 §5.3 在 23 章登记重访信号，并将 §6.4 的 benchmark 留作 C-lite 触发后的 `experiment.md` 任务书。
