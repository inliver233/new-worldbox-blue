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
